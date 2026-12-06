use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

use crate::shared::domain::money::Money;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioSnapshot {
    pub total_value_mxn: Decimal,
    pub liquid_value_mxn: Decimal,
    pub volatile_value_mxn: Decimal,
    pub net_invested_mxn: Decimal,
    pub realized_pnl_mxn: Decimal,
    pub unrealized_pnl_mxn: Decimal,
    pub return_pct: Option<Decimal>,
    pub fees_usd_total: Decimal,
    pub fees_mxn_total: Decimal,
    pub priced_at: Option<NaiveDate>,
    pub stale_prices: Vec<Uuid>,
    pub unpriced_assets: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthInvestment {
    pub month: NaiveDate,
    pub contributed: Money,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PortfolioReaderError {
    #[error("portfolio data unavailable: {0}")]
    Unavailable(String),
    #[error("portfolio read failed: {0}")]
    Internal(String),
}

#[async_trait]
pub trait PortfolioReader: Send + Sync {
    async fn snapshot(
        &self,
        owner_id: Uuid,
        as_of: NaiveDate,
    ) -> Result<PortfolioSnapshot, PortfolioReaderError>;

    async fn net_invested_by_month(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Vec<MonthInvestment>, PortfolioReaderError>;

    async fn net_invested_volatile(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError>;

    async fn fees_paid(
        &self,
        owner_id: Uuid,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<Money, PortfolioReaderError>;
}
