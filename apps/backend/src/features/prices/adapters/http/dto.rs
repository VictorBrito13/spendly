use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::prices::application::{
    LatestPrice, LatestPrices, RefreshFailure, RefreshReport, RefreshRequest,
};
use crate::features::prices::domain::PriceSnapshot;

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RefreshRequestDto {
    #[serde(default)]
    pub asset_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub force: bool,
}

impl From<RefreshRequestDto> for RefreshRequest {
    fn from(dto: RefreshRequestDto) -> Self {
        Self {
            asset_ids: dto.asset_ids,
            force: dto.force,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualPriceRequest {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub price_usd: Decimal,
    #[serde(default)]
    pub price_mxn: Option<Decimal>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct LatestQuery {
    #[serde(default)]
    pub asset_id: Option<Uuid>,
    #[serde(default)]
    pub as_of: Option<NaiveDate>,
    #[serde(default)]
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct FxQuery {
    #[serde(default)]
    pub as_of: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct RefreshFailureResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct ProviderAttemptResponse {
    pub provider: String,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct RefreshReportResponse {
    pub refreshed_at: DateTime<Utc>,
    pub updated: usize,
    pub skipped: usize,
    pub failures: Vec<RefreshFailureResponse>,
    pub provider_attempts: Vec<ProviderAttemptResponse>,
}

impl From<RefreshReport> for RefreshReportResponse {
    fn from(report: RefreshReport) -> Self {
        Self {
            refreshed_at: report.refreshed_at,
            updated: report.updated,
            skipped: report.skipped,
            failures: report
                .failures
                .into_iter()
                .map(RefreshFailureResponse::from)
                .collect(),
            provider_attempts: report
                .provider_attempts
                .into_iter()
                .map(|attempt| ProviderAttemptResponse {
                    provider: attempt.provider.as_str().to_string(),
                    status: attempt.status,
                })
                .collect(),
        }
    }
}

impl From<RefreshFailure> for RefreshFailureResponse {
    fn from(failure: RefreshFailure) -> Self {
        Self {
            asset_id: failure.asset_id,
            symbol: failure.symbol,
            reason: failure.reason,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SnapshotResponse {
    pub id: Uuid,
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
    pub provider: String,
    pub created_at: DateTime<Utc>,
}

impl From<PriceSnapshot> for SnapshotResponse {
    fn from(snapshot: PriceSnapshot) -> Self {
        Self {
            id: snapshot.id,
            date: snapshot.date,
            asset_id: snapshot.asset_id,
            price_usd: snapshot.price_usd,
            price_mxn: snapshot.price_mxn,
            provider: snapshot.provider.as_str().to_string(),
            created_at: snapshot.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct LatestPriceResponse {
    pub asset_id: Uuid,
    pub symbol: String,
    pub date: NaiveDate,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
    pub provider: String,
    pub is_manual: bool,
    pub created_at: DateTime<Utc>,
    pub stale: bool,
}

impl From<LatestPrice> for LatestPriceResponse {
    fn from(price: LatestPrice) -> Self {
        Self {
            asset_id: price.asset_id,
            symbol: price.symbol,
            date: price.date,
            price_usd: price.price_usd,
            price_mxn: price.price_mxn,
            provider: price.provider.as_str().to_string(),
            is_manual: price.is_manual,
            created_at: price.created_at,
            stale: price.stale,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct LatestResponse {
    pub as_of: NaiveDate,
    pub stale: bool,
    pub refresh_interval_hours: u64,
    pub items: Vec<LatestPriceResponse>,
}

impl From<LatestPrices> for LatestResponse {
    fn from(prices: LatestPrices) -> Self {
        Self {
            as_of: prices.as_of,
            stale: prices.stale,
            refresh_interval_hours: prices.refresh_interval_hours,
            items: prices.items.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FxResponse {
    pub date: NaiveDate,
    pub usd_mxn: Decimal,
    pub provider: String,
    pub is_manual: bool,
    pub stale: bool,
}
