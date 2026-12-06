use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use thiserror::Error;
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportedTransactionKind {
    Income,
    Expense,
    Transfer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportedOpKind {
    Buy,
    Sell,
    Transfer,
    Bonus,
    Yield,
    Adjustment,
    ConversionIn,
    ConversionOut,
}

#[derive(Debug, Clone)]
pub struct ImportedTransaction {
    pub date: NaiveDate,
    pub kind: ImportedTransactionKind,
    pub money: Money,
    pub category_id: Option<Uuid>,
    pub note: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub external_id: String,
}

#[derive(Debug, Clone)]
pub struct ImportedInvestmentOp {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub kind: ImportedOpKind,
    pub quantity: Decimal,
    pub fiat_amount: Option<Money>,
    pub fiat_currency: Currency,
    pub price_usd: Option<Money>,
    pub fee_usd: Money,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub conversion_id: Option<Uuid>,
    pub note: Option<String>,
    pub external_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenRecord {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ImportWriteError {
    #[error("duplicate external id")]
    Duplicate,
    #[error("invalid reference: {0}")]
    InvalidReference(String),
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("internal write failure: {0}")]
    Internal(String),
}

#[async_trait]
pub trait TransactionWriter: Send + Sync {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedTransaction,
    ) -> Result<WrittenRecord, ImportWriteError>;
}

#[async_trait]
pub trait InvestmentOpWriter: Send + Sync {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedInvestmentOp,
    ) -> Result<WrittenRecord, ImportWriteError>;
}
