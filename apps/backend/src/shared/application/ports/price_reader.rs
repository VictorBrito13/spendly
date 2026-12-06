use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceQuote {
    pub asset_id: Uuid,
    pub date: NaiveDate,
    pub price_usd: Decimal,
    pub provider: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxQuote {
    pub date: NaiveDate,
    pub usd_mxn: Decimal,
    pub provider: String,
}

#[derive(Debug, Error)]
pub enum PriceReaderError {
    #[error("price source unavailable: {0}")]
    Unavailable(String),
    #[error("price source failed: {0}")]
    Internal(String),
}

#[async_trait]
pub trait PriceReader: Send + Sync {
    async fn latest_price_usd(
        &self,
        asset_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<Option<PriceQuote>, PriceReaderError>;

    async fn usd_mxn_rate(&self, as_of: NaiveDate) -> Result<Option<FxQuote>, PriceReaderError>;
}
