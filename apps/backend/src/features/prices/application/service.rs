use std::collections::HashSet;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::{Decimal, RoundingStrategy};
use tokio::sync::Mutex;
use uuid::Uuid;

use super::ports::{AssetTarget, Clock, PriceProvider, PriceRepository};
use crate::features::prices::domain::{
    FxQuote, PriceError, PriceSnapshot, PricedAsset, ProviderId, validate_manual_price,
    validate_optional_price, validate_price,
};
use crate::shared::domain::money::{Currency, Money};

#[derive(Debug, Clone, Default)]
pub struct RefreshRequest {
    pub asset_ids: Option<Vec<Uuid>>,
    pub force: bool,
}

#[derive(Debug, Clone)]
pub struct RefreshFailure {
    pub asset_id: Option<Uuid>,
    pub symbol: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct ProviderAttempt {
    pub provider: ProviderId,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct RefreshReport {
    pub refreshed_at: DateTime<Utc>,
    pub updated: usize,
    pub skipped: usize,
    pub failures: Vec<RefreshFailure>,
    pub provider_attempts: Vec<ProviderAttempt>,
}

#[derive(Debug, Clone)]
pub struct LatestPrice {
    pub asset_id: Uuid,
    pub symbol: String,
    pub date: NaiveDate,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
    pub provider: ProviderId,
    pub is_manual: bool,
    pub created_at: DateTime<Utc>,
    pub stale: bool,
}

#[derive(Debug, Clone)]
pub struct LatestPrices {
    pub as_of: NaiveDate,
    pub stale: bool,
    pub refresh_interval_hours: u64,
    pub items: Vec<LatestPrice>,
}

#[derive(Debug, Clone)]
pub struct ManualPriceInput {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
}

pub struct PricesService {
    repository: Arc<dyn PriceRepository>,
    providers: Vec<Arc<dyn PriceProvider>>,
    fx_providers: Vec<Arc<dyn PriceProvider>>,
    clock: Arc<dyn Clock>,
    refresh_hours: u64,
    refresh_lock: Mutex<()>,
}

impl PricesService {
    pub fn new(
        repository: Arc<dyn PriceRepository>,
        providers: Vec<Arc<dyn PriceProvider>>,
        fx_providers: Vec<Arc<dyn PriceProvider>>,
        clock: Arc<dyn Clock>,
        refresh_hours: u64,
    ) -> Self {
        Self {
            repository,
            providers,
            fx_providers,
            clock,
            refresh_hours,
            refresh_lock: Mutex::new(()),
        }
    }

    pub const fn refresh_hours(&self) -> u64 {
        self.refresh_hours
    }

    pub fn today(&self) -> NaiveDate {
        self.clock.today()
    }

    pub fn has_providers(&self) -> bool {
        !self.providers.is_empty() || !self.fx_providers.is_empty()
    }

    /// Failover-aware refresh. The single-flight lock coalesces job ticks and
    /// manual calls so overlapping refreshes cannot double-spend provider quota.
    pub async fn refresh(&self, request: RefreshRequest) -> Result<RefreshReport, PriceError> {
        let _guard = self.refresh_lock.lock().await;

        let today = self.clock.today();
        let refreshed_at = self.clock.now();
        let mut targets = self.repository.list_refresh_targets().await?;

        if let Some(asset_ids) = &request.asset_ids {
            let wanted: HashSet<Uuid> = asset_ids.iter().copied().collect();
            targets.retain(|target| wanted.contains(&target.id));
        }

        let mut skipped = 0usize;
        let mut pending = Vec::new();
        for target in targets {
            if !request.force && self.repository.has_snapshot(today, target.id).await? {
                skipped += 1;
            } else {
                pending.push(target);
            }
        }

        if !self.has_providers() {
            tracing::warn!(
                skipped = skipped + pending.len(),
                "no price providers configured; refresh is a no-op"
            );
            return Ok(RefreshReport {
                refreshed_at,
                updated: 0,
                skipped: skipped + pending.len(),
                failures: Vec::new(),
                provider_attempts: Vec::new(),
            });
        }

        let mut updated = 0usize;
        let mut failures = Vec::new();
        let mut attempts = Vec::new();

        let mut quote_targets: Vec<AssetTarget> = pending
            .iter()
            .filter(|target| !is_usd(target))
            .cloned()
            .collect();
        let fx_target = pending.iter().find(|target| is_usd(target)).cloned();

        if !quote_targets.is_empty() {
            if self.providers.is_empty() {
                for target in &quote_targets {
                    failures.push(failure(target, "provider_unavailable"));
                }
            } else {
                let mut remaining = std::mem::take(&mut quote_targets);
                let mut saw_provider_error = false;
                let mut invalid_symbols: HashSet<Uuid> = HashSet::new();

                for provider in &self.providers {
                    if remaining.is_empty() {
                        attempts.push(ProviderAttempt {
                            provider: provider.id(),
                            status: "not_needed".to_string(),
                        });
                        continue;
                    }

                    let symbols: Vec<String> = remaining
                        .iter()
                        .map(|target| target.symbol.clone())
                        .collect();
                    match provider.latest_quotes(&symbols).await {
                        Ok(quotes) => {
                            let mut quoted: HashSet<Uuid> = HashSet::new();
                            for quote in quotes {
                                let Some(target) = remaining
                                    .iter()
                                    .find(|target| {
                                        target.symbol.eq_ignore_ascii_case(&quote.symbol)
                                    })
                                    .cloned()
                                else {
                                    tracing::warn!(
                                        provider = provider.id().as_str(),
                                        symbol = %quote.symbol,
                                        "provider returned an unexpected symbol"
                                    );
                                    continue;
                                };

                                if validate_price(quote.price_usd).is_err()
                                    || validate_optional_price(quote.price_mxn).is_err()
                                {
                                    invalid_symbols.insert(target.id);
                                    continue;
                                }

                                let snapshot = PriceSnapshot {
                                    id: Uuid::new_v4(),
                                    date: today,
                                    asset_id: target.id,
                                    price_usd: quote.price_usd,
                                    price_mxn: quote.price_mxn,
                                    provider: provider.id(),
                                    created_at: refreshed_at,
                                };
                                self.repository.upsert(&snapshot).await?;
                                updated += 1;
                                quoted.insert(target.id);
                            }

                            remaining.retain(|target| !quoted.contains(&target.id));
                            attempts.push(ProviderAttempt {
                                provider: provider.id(),
                                status: "ok".to_string(),
                            });

                            if !remaining.is_empty() {
                                tracing::warn!(
                                    provider = provider.id().as_str(),
                                    missing = remaining.len(),
                                    "provider did not quote every requested symbol"
                                );
                            }
                        }
                        Err(error) => {
                            saw_provider_error = true;
                            attempts.push(ProviderAttempt {
                                provider: provider.id(),
                                status: error.status().to_string(),
                            });
                            tracing::warn!(
                                provider = provider.id().as_str(),
                                reason = error.status(),
                                "price provider attempt failed"
                            );
                        }
                    }
                }

                for target in &remaining {
                    let reason = if invalid_symbols.contains(&target.id) {
                        "invalid_response"
                    } else if saw_provider_error {
                        "provider_unavailable"
                    } else {
                        "unsupported_symbol"
                    };
                    failures.push(failure(target, reason));
                }
            }
        }

        if let Some(target) = fx_target {
            if self.fx_providers.is_empty() {
                failures.push(failure(&target, "provider_unavailable"));
            } else {
                let mut refreshed = false;
                for provider in &self.fx_providers {
                    match provider.usd_mxn_rate().await {
                        Ok(Some(rate)) => {
                            if validate_price(rate).is_err() {
                                attempts.push(ProviderAttempt {
                                    provider: provider.id(),
                                    status: "invalid_response".to_string(),
                                });
                                continue;
                            }

                            let snapshot = PriceSnapshot {
                                id: Uuid::new_v4(),
                                date: today,
                                asset_id: target.id,
                                price_usd: Decimal::ONE,
                                price_mxn: Some(rate),
                                provider: provider.id(),
                                created_at: refreshed_at,
                            };
                            self.repository.upsert(&snapshot).await?;
                            updated += 1;
                            refreshed = true;
                            attempts.push(ProviderAttempt {
                                provider: provider.id(),
                                status: "ok".to_string(),
                            });
                            break;
                        }
                        Ok(None) => {
                            attempts.push(ProviderAttempt {
                                provider: provider.id(),
                                status: "unsupported_symbol".to_string(),
                            });
                        }
                        Err(error) => {
                            attempts.push(ProviderAttempt {
                                provider: provider.id(),
                                status: error.status().to_string(),
                            });
                            tracing::warn!(
                                provider = provider.id().as_str(),
                                reason = error.status(),
                                "USD/MXN provider attempt failed"
                            );
                        }
                    }
                }

                if !refreshed {
                    failures.push(failure(&target, "provider_unavailable"));
                }
            }
        }

        if updated == 0 && !failures.is_empty() {
            return Err(PriceError::RefreshFailed {
                failures: failures.into_iter().map(|failure| failure.reason).collect(),
            });
        }

        Ok(RefreshReport {
            refreshed_at,
            updated,
            skipped,
            failures,
            provider_attempts: attempts,
        })
    }

    pub async fn refresh_scheduled(&self) -> Result<RefreshReport, PriceError> {
        self.refresh(RefreshRequest::default()).await
    }

    pub async fn upsert_manual_price(
        &self,
        input: ManualPriceInput,
        create_only: bool,
    ) -> Result<PriceSnapshot, PriceError> {
        let asset = self
            .repository
            .find_asset(input.asset_id)
            .await?
            .ok_or(PriceError::AssetNotFound)?;

        validate_manual_price(
            &asset,
            input.date,
            self.clock.today(),
            input.price_usd,
            input.price_mxn,
        )?;

        if create_only
            && self
                .repository
                .has_manual_snapshot(input.date, input.asset_id)
                .await?
        {
            return Err(PriceError::SnapshotExists);
        }

        let snapshot = PriceSnapshot {
            id: Uuid::new_v4(),
            date: input.date,
            asset_id: input.asset_id,
            price_usd: input.price_usd,
            price_mxn: input.price_mxn,
            provider: ProviderId::Manual,
            created_at: self.clock.now(),
        };

        if create_only {
            self.repository.create(&snapshot).await?;
        } else {
            self.repository.upsert(&snapshot).await?;
        }

        self.repository
            .find_snapshot(input.date, input.asset_id, ProviderId::Manual)
            .await?
            .ok_or(PriceError::Internal)
    }

    pub async fn latest(
        &self,
        asset_id: Option<Uuid>,
        as_of: NaiveDate,
    ) -> Result<LatestPrices, PriceError> {
        let items = match asset_id {
            Some(asset_id) => {
                let asset = self
                    .repository
                    .find_asset(asset_id)
                    .await?
                    .ok_or(PriceError::AssetNotFound)?;

                if asset.is_mxn() {
                    vec![
                        self.derived_mxn(as_of)
                            .await?
                            .ok_or(PriceError::SnapshotNotFound)?,
                    ]
                } else {
                    let snapshot = self
                        .repository
                        .latest(asset_id, as_of)
                        .await?
                        .ok_or(PriceError::SnapshotNotFound)?;
                    vec![self.to_latest(&asset, snapshot, as_of)]
                }
            }
            None => {
                let rows = self.repository.latest_all(as_of).await?;
                let mut items: Vec<LatestPrice> = rows
                    .into_iter()
                    .map(|row| {
                        let asset = PricedAsset {
                            id: row.snapshot.asset_id,
                            symbol: row.symbol,
                        };
                        self.to_latest(&asset, row.snapshot, as_of)
                    })
                    .collect();

                if !items
                    .iter()
                    .any(|item| item.symbol.eq_ignore_ascii_case("MXN"))
                {
                    if let Some(mxn) = self.derived_mxn(as_of).await? {
                        items.push(mxn);
                    }
                }
                items.sort_by(|a, b| a.symbol.cmp(&b.symbol));
                items
            }
        };

        let stale = items.iter().any(|item| item.stale);
        Ok(LatestPrices {
            as_of,
            stale,
            refresh_interval_hours: self.refresh_hours,
            items,
        })
    }

    pub async fn get_fx(&self, as_of: NaiveDate) -> Result<FxQuote, PriceError> {
        self.get_fx_with_stale(as_of).await.map(|(quote, _)| quote)
    }

    pub async fn get_fx_with_stale(&self, as_of: NaiveDate) -> Result<(FxQuote, bool), PriceError> {
        let snapshot = self
            .repository
            .latest_fx(as_of)
            .await?
            .ok_or(PriceError::SnapshotNotFound)?;
        let usd_mxn = snapshot.price_mxn.ok_or(PriceError::SnapshotNotFound)?;
        let stale = self.is_stale(&snapshot, as_of);

        Ok((
            FxQuote {
                usd_mxn,
                as_of: snapshot.date,
                provider: snapshot.provider,
                is_manual: snapshot.provider == ProviderId::Manual,
            },
            stale,
        ))
    }

    /// Internal MXN↔USD conversion used by dashboards. Never exposed on the API.
    pub async fn convert(
        &self,
        amount: Money,
        target: Currency,
        as_of: NaiveDate,
    ) -> Result<Money, PriceError> {
        if amount.currency == target {
            return Ok(amount);
        }

        let rate = self.get_fx(as_of).await?.usd_mxn;
        if rate <= Decimal::ZERO {
            return Err(PriceError::InvalidPrice(
                "USD/MXN rate must be positive".to_string(),
            ));
        }

        let converted = match (amount.currency, target) {
            (Currency::Usd, Currency::Mxn) => amount.amount.checked_mul(rate),
            (Currency::Mxn, Currency::Usd) => amount.amount.checked_div(rate),
            _ => None,
        }
        .ok_or(PriceError::Internal)?
        .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);

        Ok(Money::new(converted, target))
    }

    fn to_latest(
        &self,
        asset: &PricedAsset,
        snapshot: PriceSnapshot,
        as_of: NaiveDate,
    ) -> LatestPrice {
        let stale = self.is_stale(&snapshot, as_of);
        LatestPrice {
            asset_id: asset.id,
            symbol: asset.symbol.clone(),
            date: snapshot.date,
            price_usd: snapshot.price_usd,
            price_mxn: snapshot.price_mxn,
            provider: snapshot.provider,
            is_manual: snapshot.provider == ProviderId::Manual,
            created_at: snapshot.created_at,
            stale,
        }
    }

    async fn derived_mxn(&self, as_of: NaiveDate) -> Result<Option<LatestPrice>, PriceError> {
        let Some(fx) = self.repository.latest_fx(as_of).await? else {
            return Ok(None);
        };
        let Some(rate) = fx.price_mxn else {
            return Ok(None);
        };
        if rate <= Decimal::ZERO {
            return Ok(None);
        }
        let Some(mxn_asset) = self.repository.find_asset_by_symbol("MXN").await? else {
            return Ok(None);
        };
        let Some(price_usd) = Decimal::ONE.checked_div(rate) else {
            return Ok(None);
        };
        let stale = self.is_stale(&fx, as_of);

        Ok(Some(LatestPrice {
            asset_id: mxn_asset.id,
            symbol: mxn_asset.symbol,
            date: fx.date,
            price_usd,
            price_mxn: Some(Decimal::ONE),
            provider: fx.provider,
            is_manual: fx.provider == ProviderId::Manual,
            created_at: fx.created_at,
            stale,
        }))
    }

    fn is_stale(&self, snapshot: &PriceSnapshot, as_of: NaiveDate) -> bool {
        if snapshot.date < as_of {
            return true;
        }
        if self.refresh_hours == 0 {
            return false;
        }
        let age_hours = self
            .clock
            .now()
            .signed_duration_since(snapshot.created_at)
            .num_hours();
        age_hours > self.refresh_hours as i64
    }
}

fn is_usd(target: &AssetTarget) -> bool {
    target.symbol.eq_ignore_ascii_case("USD")
}

fn failure(target: &AssetTarget, reason: &str) -> RefreshFailure {
    RefreshFailure {
        asset_id: Some(target.id),
        symbol: Some(target.symbol.clone()),
        reason: reason.to_string(),
    }
}
