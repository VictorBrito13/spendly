use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

use spendly_backend::features::auth::adapters::persistence::{
    MySqlRefreshTokenRepository, MySqlUserRepository,
};
use spendly_backend::features::auth::adapters::security::{
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock as AuthClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::catalogs;
use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::prices::adapters::http::router as prices_router;
use spendly_backend::features::prices::adapters::{
    MySqlPriceRepository, SystemClock as PricesClock,
};
use spendly_backend::features::prices::application::{
    AssetTarget, Clock, PriceProvider, PriceRepository, PricesService, ProviderError, ProviderQuote,
};
use spendly_backend::features::prices::domain::{
    PriceError, PriceSnapshot, PricedAsset, ProviderId, SnapshotWithSymbol,
};
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::features::{dashboards, imports, investments, transactions};
use spendly_backend::shared::rate_limit::RateLimiter;
use spendly_backend::shared::state::AppState;

pub const PASSWORD: &str = "correct-horse-battery";

pub fn dec(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

pub fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

pub fn datetime(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .unwrap()
        .with_timezone(&Utc)
}

#[derive(Debug, Clone, Copy)]
pub struct FixedClock {
    pub now: DateTime<Utc>,
}

impl FixedClock {
    pub fn at(value: &str) -> Self {
        Self {
            now: datetime(value),
        }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now
    }

    fn today(&self) -> NaiveDate {
        self.now.date_naive()
    }
}

#[derive(Debug)]
pub struct FakeRepo {
    pub assets: Vec<PricedAsset>,
    pub targets: Vec<AssetTarget>,
    pub snapshots: Mutex<Vec<PriceSnapshot>>,
}

impl FakeRepo {
    pub fn new(assets: Vec<PricedAsset>, targets: Vec<AssetTarget>) -> Self {
        Self {
            assets,
            targets,
            snapshots: Mutex::new(Vec::new()),
        }
    }

    pub fn with_snapshots(self, snapshots: Vec<PriceSnapshot>) -> Self {
        *self.snapshots.lock().unwrap() = snapshots;
        self
    }

    pub fn snapshots(&self) -> Vec<PriceSnapshot> {
        self.snapshots.lock().unwrap().clone()
    }

    fn latest_for(&self, asset_id: Uuid, as_of: NaiveDate) -> Option<PriceSnapshot> {
        let snapshots = self.snapshots.lock().unwrap();
        let mut candidates: Vec<PriceSnapshot> = snapshots
            .iter()
            .filter(|snapshot| snapshot.asset_id == asset_id && snapshot.date <= as_of)
            .cloned()
            .collect();
        candidates.sort_by(|a, b| {
            b.date
                .cmp(&a.date)
                .then_with(|| {
                    (b.provider == ProviderId::Manual).cmp(&(a.provider == ProviderId::Manual))
                })
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        candidates.into_iter().next()
    }
}

#[async_trait]
impl PriceRepository for FakeRepo {
    async fn list_refresh_targets(&self) -> Result<Vec<AssetTarget>, PriceError> {
        Ok(self.targets.clone())
    }

    async fn find_asset(&self, id: Uuid) -> Result<Option<PricedAsset>, PriceError> {
        Ok(self.assets.iter().find(|asset| asset.id == id).cloned())
    }

    async fn find_asset_by_symbol(&self, symbol: &str) -> Result<Option<PricedAsset>, PriceError> {
        Ok(self
            .assets
            .iter()
            .find(|asset| asset.symbol == symbol)
            .cloned())
    }

    async fn has_snapshot(&self, date: NaiveDate, asset_id: Uuid) -> Result<bool, PriceError> {
        Ok(self
            .snapshots
            .lock()
            .unwrap()
            .iter()
            .any(|snapshot| snapshot.date == date && snapshot.asset_id == asset_id))
    }

    async fn has_manual_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
    ) -> Result<bool, PriceError> {
        Ok(self.snapshots.lock().unwrap().iter().any(|snapshot| {
            snapshot.date == date
                && snapshot.asset_id == asset_id
                && snapshot.provider == ProviderId::Manual
        }))
    }

    async fn find_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
        provider: ProviderId,
    ) -> Result<Option<PriceSnapshot>, PriceError> {
        Ok(self
            .snapshots
            .lock()
            .unwrap()
            .iter()
            .find(|snapshot| {
                snapshot.date == date
                    && snapshot.asset_id == asset_id
                    && snapshot.provider == provider
            })
            .cloned())
    }

    async fn upsert(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError> {
        let mut snapshots = self.snapshots.lock().unwrap();
        if let Some(existing) = snapshots.iter_mut().find(|existing| {
            existing.date == snapshot.date
                && existing.asset_id == snapshot.asset_id
                && existing.provider == snapshot.provider
        }) {
            *existing = snapshot.clone();
        } else {
            snapshots.push(snapshot.clone());
        }
        Ok(())
    }

    async fn create(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError> {
        let mut snapshots = self.snapshots.lock().unwrap();
        if snapshots.iter().any(|existing| {
            existing.date == snapshot.date
                && existing.asset_id == snapshot.asset_id
                && existing.provider == snapshot.provider
        }) {
            return Err(PriceError::SnapshotExists);
        }
        snapshots.push(snapshot.clone());
        Ok(())
    }

    async fn latest(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceSnapshot>, PriceError> {
        Ok(self.latest_for(asset_id, as_of))
    }

    async fn latest_all(&self, as_of: NaiveDate) -> Result<Vec<SnapshotWithSymbol>, PriceError> {
        let mut rows = Vec::new();
        for asset in &self.assets {
            if let Some(snapshot) = self.latest_for(asset.id, as_of) {
                rows.push(SnapshotWithSymbol {
                    snapshot,
                    symbol: asset.symbol.clone(),
                });
            }
        }
        Ok(rows)
    }

    async fn latest_fx(&self, as_of: NaiveDate) -> Result<Option<PriceSnapshot>, PriceError> {
        let Some(usd) = self
            .assets
            .iter()
            .find(|asset| asset.symbol.eq_ignore_ascii_case("USD"))
        else {
            return Ok(None);
        };
        let snapshots = self.snapshots.lock().unwrap();
        let mut candidates: Vec<PriceSnapshot> = snapshots
            .iter()
            .filter(|snapshot| {
                snapshot.asset_id == usd.id
                    && snapshot.date <= as_of
                    && snapshot.price_mxn.is_some()
            })
            .cloned()
            .collect();
        candidates.sort_by(|a, b| {
            b.date
                .cmp(&a.date)
                .then_with(|| {
                    (b.provider == ProviderId::Manual).cmp(&(a.provider == ProviderId::Manual))
                })
                .then_with(|| b.created_at.cmp(&a.created_at))
        });
        Ok(candidates.into_iter().next())
    }
}

#[derive(Debug)]
pub struct FakeProvider {
    pub id: ProviderId,
    pub quotes: Mutex<HashMap<String, (Decimal, Option<Decimal>)>>,
    pub rate: Option<Decimal>,
    pub quotes_error: Option<ProviderError>,
    pub fx_error: Option<ProviderError>,
    pub quote_calls: AtomicUsize,
    pub fx_calls: AtomicUsize,
}

impl FakeProvider {
    pub fn new(id: ProviderId) -> Self {
        Self {
            id,
            quotes: Mutex::new(HashMap::new()),
            rate: None,
            quotes_error: None,
            fx_error: None,
            quote_calls: AtomicUsize::new(0),
            fx_calls: AtomicUsize::new(0),
        }
    }

    pub fn with_quote(self, symbol: &str, price_usd: Decimal, price_mxn: Option<Decimal>) -> Self {
        self.quotes
            .lock()
            .unwrap()
            .insert(symbol.to_string(), (price_usd, price_mxn));
        self
    }

    pub fn with_rate(mut self, rate: Decimal) -> Self {
        self.rate = Some(rate);
        self
    }

    pub fn failing_quotes(mut self, error: ProviderError) -> Self {
        self.quotes_error = Some(error);
        self
    }

    pub fn failing_fx(mut self, error: ProviderError) -> Self {
        self.fx_error = Some(error);
        self
    }

    pub fn quote_calls(&self) -> usize {
        self.quote_calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl PriceProvider for FakeProvider {
    fn id(&self) -> ProviderId {
        self.id
    }

    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError> {
        self.quote_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = &self.quotes_error {
            return Err(error.clone());
        }
        let quotes = self.quotes.lock().unwrap();
        Ok(symbols
            .iter()
            .filter_map(|symbol| {
                quotes.get(symbol).map(|(usd, mxn)| ProviderQuote {
                    symbol: symbol.clone(),
                    price_usd: *usd,
                    price_mxn: *mxn,
                })
            })
            .collect())
    }

    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError> {
        self.fx_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = &self.fx_error {
            return Err(error.clone());
        }
        Ok(self.rate)
    }
}

pub fn seed_assets() -> Vec<PricedAsset> {
    vec![
        PricedAsset {
            id: Uuid::nil(),
            symbol: "MXN".to_string(),
        },
        PricedAsset {
            id: Uuid::from_u128(1),
            symbol: "USD".to_string(),
        },
        PricedAsset {
            id: Uuid::from_u128(2),
            symbol: "BTC".to_string(),
        },
        PricedAsset {
            id: Uuid::from_u128(3),
            symbol: "ETH".to_string(),
        },
    ]
}

pub fn seed_targets() -> Vec<AssetTarget> {
    vec![
        AssetTarget {
            id: Uuid::from_u128(1),
            symbol: "USD".to_string(),
        },
        AssetTarget {
            id: Uuid::from_u128(2),
            symbol: "BTC".to_string(),
        },
        AssetTarget {
            id: Uuid::from_u128(3),
            symbol: "ETH".to_string(),
        },
    ]
}

pub fn auth_service(pool: &MySqlPool) -> AuthService {
    AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(AuthClock),
        900,
        604_800,
    )
}

pub fn build_state(pool: MySqlPool) -> AppState {
    let auth = Arc::new(auth_service(&pool));
    let catalogs = catalogs::build(pool.clone());
    let transactions = transactions::build(pool.clone());
    let investments = investments::build(pool.clone());
    let portfolio = investments::build_portfolio_reader(investments.clone(), pool.clone());
    let dashboards = dashboards::build(pool.clone(), portfolio);
    let imports = imports::build_minimal(
        pool.clone(),
        Arc::new(TransactionImportWriter::new(transactions.clone())),
        Arc::new(InvestmentImportWriter::new(investments.clone())),
    );
    let prices = Arc::new(PricesService::new(
        Arc::new(MySqlPriceRepository::new(pool.clone())),
        Vec::new(),
        Vec::new(),
        Arc::new(PricesClock),
        0,
    ));
    AppState {
        goals: spendly_backend::features::goals::build(pool.clone()),
        capture: spendly_backend::features::capture::build_unconfigured(pool.clone()),
        companion: spendly_backend::features::companion::build_unconfigured(pool.clone()),
        pool,
        auth,
        catalogs,
        transactions,
        investments,
        prices,
        dashboards,
        imports,
        cookie_secure: false,
        rate_limiter: Arc::new(RateLimiter::new(1000, Duration::from_secs(60))),
    }
}

pub fn build_app(
    state: AppState,
    providers: Vec<Arc<dyn PriceProvider>>,
    fx_providers: Vec<Arc<dyn PriceProvider>>,
    clock: Arc<dyn Clock>,
    refresh_hours: u64,
) -> (Router, Arc<PricesService>) {
    let service = Arc::new(PricesService::new(
        Arc::new(MySqlPriceRepository::new(state.pool.clone())),
        providers,
        fx_providers,
        clock,
        refresh_hours,
    ));
    let app = Router::new()
        .nest(
            "/api/v1",
            Router::new()
                .merge(spendly_backend::features::auth::adapters::http::router())
                .merge(prices_router(service.clone())),
        )
        .with_state(state);
    (app, service)
}

pub async fn user_token(state: &AppState) -> String {
    state
        .auth
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();
    state
        .auth
        .login("user@example.com", PASSWORD)
        .await
        .unwrap()
        .access
        .token
}

pub async fn admin_token(state: &AppState) -> String {
    state
        .auth
        .bootstrap_admin(Some("admin@example.com"), Some(PASSWORD))
        .await
        .unwrap();
    state
        .auth
        .login("admin@example.com", PASSWORD)
        .await
        .unwrap()
        .access
        .token
}

pub async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = match body {
        Some(body) => {
            builder = builder.header("content-type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };

    (status, body)
}
