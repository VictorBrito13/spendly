use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::features::prices::domain::{
    PriceError, PriceSnapshot, PricedAsset, ProviderId, SnapshotWithSymbol,
};

/// A quote returned by an upstream provider, keyed by the asset symbol.
#[derive(Debug, Clone)]
pub struct ProviderQuote {
    pub symbol: String,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
}

/// Sanitized provider failure. Upstream bodies and keys never cross this boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    Unavailable,
    RateLimited,
    InvalidResponse,
    UnsupportedSymbol(String),
}

impl ProviderError {
    pub const fn status(&self) -> &'static str {
        match self {
            Self::Unavailable => "unavailable",
            Self::RateLimited => "rate_limited",
            Self::InvalidResponse => "invalid_response",
            Self::UnsupportedSymbol(_) => "unsupported_symbol",
        }
    }
}

#[async_trait]
pub trait PriceProvider: Send + Sync {
    fn id(&self) -> ProviderId;

    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError>;

    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
    fn today(&self) -> NaiveDate;
}

/// An asset eligible for automated price refresh.
#[derive(Debug, Clone)]
pub struct AssetTarget {
    pub id: Uuid,
    pub symbol: String,
}

#[async_trait]
pub trait PriceRepository: Send + Sync {
    async fn list_refresh_targets(&self) -> Result<Vec<AssetTarget>, PriceError>;

    async fn find_asset(&self, id: Uuid) -> Result<Option<PricedAsset>, PriceError>;

    async fn find_asset_by_symbol(&self, symbol: &str) -> Result<Option<PricedAsset>, PriceError>;

    async fn has_snapshot(&self, date: NaiveDate, asset_id: Uuid) -> Result<bool, PriceError>;

    async fn has_manual_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
    ) -> Result<bool, PriceError>;

    async fn find_snapshot(
        &self,
        date: NaiveDate,
        asset_id: Uuid,
        provider: ProviderId,
    ) -> Result<Option<PriceSnapshot>, PriceError>;

    async fn upsert(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError>;

    async fn create(&self, snapshot: &PriceSnapshot) -> Result<(), PriceError>;

    async fn latest(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceSnapshot>, PriceError>;

    async fn latest_all(&self, as_of: NaiveDate) -> Result<Vec<SnapshotWithSymbol>, PriceError>;

    async fn latest_fx(&self, as_of: NaiveDate) -> Result<Option<PriceSnapshot>, PriceError>;
}
