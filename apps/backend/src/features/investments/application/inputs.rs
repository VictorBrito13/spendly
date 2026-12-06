use chrono::NaiveDate;
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::features::investments::domain::{InvestmentOp, InvestmentOpType};
use crate::shared::domain::money::{Currency, Money};

#[derive(Debug, Clone)]
pub struct CreateOperationInput {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub op_type: InvestmentOpType,
    pub quantity: Decimal,
    pub fiat_amount: Option<Money>,
    pub fiat_currency: Currency,
    pub price_usd: Option<Money>,
    pub fee_usd: Money,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub conversion_id: Option<Uuid>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateOperationInput {
    pub date: Option<NaiveDate>,
    pub asset_id: Option<Uuid>,
    pub op_type: Option<InvestmentOpType>,
    pub quantity: Option<Decimal>,
    pub fiat_amount: Option<Option<Money>>,
    pub fiat_currency: Option<Currency>,
    pub price_usd: Option<Option<Money>>,
    pub fee_usd: Option<Money>,
    pub custodian_id: Option<Option<Uuid>>,
    pub custodian_to_id: Option<Option<Uuid>>,
    pub conversion_id: Option<Option<Uuid>>,
    pub note: Option<Option<String>>,
}

#[derive(Debug, Clone)]
pub struct CreateConversionInput {
    pub date: NaiveDate,
    pub out_asset_id: Uuid,
    pub out_quantity: Decimal,
    pub in_asset_id: Uuid,
    pub in_quantity: Decimal,
    pub value_usd: Option<Money>,
    pub fee_usd: Money,
    pub custodian_id: Option<Uuid>,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ImportOperationInput {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub op_type: InvestmentOpType,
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

#[derive(Debug, Clone)]
pub struct ConversionPair {
    pub conversion_id: Uuid,
    pub out: InvestmentOp,
    pub in_op: InvestmentOp,
}

#[derive(Debug, Clone)]
pub struct OperationPage {
    pub items: Vec<InvestmentOp>,
    pub next_cursor: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct PortfolioView {
    pub currency: Currency,
    pub summary: crate::features::investments::domain::PortfolioSummary,
}

#[derive(Debug, Clone)]
pub struct CustodianValue {
    pub custodian_id: Option<Uuid>,
    pub custodian_name: Option<String>,
    pub value_usd: Decimal,
    pub value_mxn: Decimal,
    pub share_pct: Decimal,
}

#[derive(Debug, Clone)]
pub struct CustodianPortfolioView {
    pub as_of: NaiveDate,
    pub total_value_usd: Decimal,
    pub total_value_mxn: Decimal,
    pub custodians: Vec<CustodianValue>,
}
