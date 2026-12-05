use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::features::investments::application::{
    CreateConversionInput, CreateOperationInput, CustodianPortfolioView, PortfolioView,
    UpdateOperationInput,
};
use crate::features::investments::domain::{
    AssetPosition, InvestmentOp, InvestmentOpType, PortfolioSummary, normalize_decimal, round_money,
};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::error::AppError;

fn parse_decimal(field: &str, raw: &str) -> Result<Decimal, AppError> {
    raw.trim()
        .parse::<Decimal>()
        .map_err(|_| AppError::validation(format!("{field} must be a decimal string")))
}

fn parse_required_money(field: &str, raw: &str, currency: Currency) -> Result<Money, AppError> {
    Ok(Money::new(parse_decimal(field, raw)?, currency))
}

fn parse_optional_money(
    field: &str,
    raw: Option<&str>,
    currency: Currency,
) -> Result<Option<Money>, AppError> {
    raw.map(|value| parse_required_money(field, value, currency))
        .transpose()
}

fn parse_op_type(raw: &str) -> Result<InvestmentOpType, AppError> {
    InvestmentOpType::parse(raw).ok_or_else(|| AppError::Validation {
        code: "invalid_operation",
        message: "type must be one of buy, sell, transfer, bonus, yield, adjustment, conversion_in, conversion_out".into(),
    })
}

fn parse_fiat_currency(raw: Option<&str>) -> Result<Currency, AppError> {
    let value = raw.unwrap_or("MXN");
    match Currency::parse(value) {
        Some(Currency::Mxn) => Ok(Currency::Mxn),
        _ => Err(AppError::Validation {
            code: "unsupported_currency",
            message: format!("unsupported fiat currency: {value}"),
        }),
    }
}

fn parse_display_currency(raw: Option<&str>) -> Result<Currency, AppError> {
    let value = raw.unwrap_or("MXN");
    Currency::parse(value).ok_or_else(|| AppError::Validation {
        code: "unsupported_currency",
        message: format!("currency must be USD or MXN, got {value}"),
    })
}

fn money_string(value: Decimal) -> String {
    normalize_decimal(value)
}

fn rounded_string(value: Decimal) -> String {
    format!("{:.2}", round_money(value))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateOperationRequest {
    pub date: NaiveDate,
    pub asset_id: Uuid,
    #[serde(rename = "type")]
    pub op_type: String,
    pub quantity: String,
    #[serde(default)]
    pub fiat_amount: Option<String>,
    #[serde(default)]
    pub fiat_currency: Option<String>,
    #[serde(default)]
    pub price_usd: Option<String>,
    #[serde(default)]
    pub fee_usd: Option<String>,
    #[serde(default)]
    pub custodian_id: Option<Uuid>,
    #[serde(default)]
    pub custodian_to_id: Option<Uuid>,
    #[serde(default)]
    pub conversion_id: Option<Uuid>,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateOperationRequest {
    pub fn into_input(self) -> Result<CreateOperationInput, AppError> {
        let fiat_currency = parse_fiat_currency(self.fiat_currency.as_deref())?;
        Ok(CreateOperationInput {
            date: self.date,
            asset_id: self.asset_id,
            op_type: parse_op_type(&self.op_type)?,
            quantity: parse_decimal("quantity", &self.quantity)?,
            fiat_amount: parse_optional_money(
                "fiat_amount",
                self.fiat_amount.as_deref(),
                fiat_currency,
            )?,
            fiat_currency,
            price_usd: parse_optional_money("price_usd", self.price_usd.as_deref(), Currency::Usd)?,
            fee_usd: match self.fee_usd.as_deref() {
                Some(raw) => parse_required_money("fee_usd", raw, Currency::Usd)?,
                None => Money::zero(Currency::Usd),
            },
            custodian_id: self.custodian_id,
            custodian_to_id: self.custodian_to_id,
            conversion_id: self.conversion_id,
            note: self.note,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateOperationRequest {
    #[serde(default)]
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub asset_id: Option<Uuid>,
    #[serde(default, rename = "type")]
    pub op_type: Option<String>,
    #[serde(default)]
    pub quantity: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub fiat_amount: Option<Option<String>>,
    #[serde(default)]
    pub fiat_currency: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub price_usd: Option<Option<String>>,
    #[serde(default)]
    pub fee_usd: Option<String>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub custodian_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub custodian_to_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub conversion_id: Option<Option<Uuid>>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub note: Option<Option<String>>,
}

fn deserialize_double_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl UpdateOperationRequest {
    pub fn into_input(self) -> Result<UpdateOperationInput, AppError> {
        let fiat_currency = match self.fiat_currency.as_deref() {
            Some(raw) => Some(parse_fiat_currency(Some(raw))?),
            None => None,
        };
        let fiat_amount = match self.fiat_amount {
            Some(Some(raw)) => Some(Some(parse_required_money(
                "fiat_amount",
                &raw,
                fiat_currency.unwrap_or(Currency::Mxn),
            )?)),
            Some(None) => Some(None),
            None => None,
        };
        let price_usd = match self.price_usd {
            Some(Some(raw)) => Some(Some(parse_required_money(
                "price_usd",
                &raw,
                Currency::Usd,
            )?)),
            Some(None) => Some(None),
            None => None,
        };
        Ok(UpdateOperationInput {
            date: self.date,
            asset_id: self.asset_id,
            op_type: self.op_type.as_deref().map(parse_op_type).transpose()?,
            quantity: self
                .quantity
                .as_deref()
                .map(|raw| parse_decimal("quantity", raw))
                .transpose()?,
            fiat_amount,
            fiat_currency,
            price_usd,
            fee_usd: self
                .fee_usd
                .as_deref()
                .map(|raw| parse_required_money("fee_usd", raw, Currency::Usd))
                .transpose()?,
            custodian_id: self.custodian_id,
            custodian_to_id: self.custodian_to_id,
            conversion_id: self.conversion_id,
            note: self.note,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateConversionRequest {
    pub date: NaiveDate,
    pub out_asset_id: Uuid,
    pub out_quantity: String,
    pub in_asset_id: Uuid,
    pub in_quantity: String,
    #[serde(default)]
    pub value_usd: Option<String>,
    /// Optional unit price (USD) of the acquired asset; used to derive the
    /// conversion value when `value_usd` is omitted.
    #[serde(default)]
    pub price_usd: Option<String>,
    #[serde(default)]
    pub fee_usd: Option<String>,
    #[serde(default)]
    pub custodian_id: Option<Uuid>,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateConversionRequest {
    pub fn into_input(self) -> Result<CreateConversionInput, AppError> {
        let in_quantity = parse_decimal("in_quantity", &self.in_quantity)?;
        let mut value_usd =
            parse_optional_money("value_usd", self.value_usd.as_deref(), Currency::Usd)?;
        if value_usd.is_none() {
            if let Some(price_usd) =
                parse_optional_money("price_usd", self.price_usd.as_deref(), Currency::Usd)?
            {
                let amount = price_usd
                    .amount
                    .checked_mul(in_quantity)
                    .ok_or_else(|| AppError::validation("price_usd * in_quantity overflows"))?;
                value_usd = Some(Money::new(amount, Currency::Usd));
            }
        }
        Ok(CreateConversionInput {
            date: self.date,
            out_asset_id: self.out_asset_id,
            out_quantity: parse_decimal("out_quantity", &self.out_quantity)?,
            in_asset_id: self.in_asset_id,
            in_quantity,
            value_usd,
            fee_usd: match self.fee_usd.as_deref() {
                Some(raw) => parse_required_money("fee_usd", raw, Currency::Usd)?,
                None => Money::zero(Currency::Usd),
            },
            custodian_id: self.custodian_id,
            note: self.note,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListOperationsQuery {
    #[serde(default)]
    pub from: Option<NaiveDate>,
    #[serde(default)]
    pub to: Option<NaiveDate>,
    #[serde(default)]
    pub asset_id: Option<Uuid>,
    #[serde(default)]
    pub custodian_id: Option<Uuid>,
    #[serde(default, rename = "type")]
    pub op_type: Option<String>,
    #[serde(default)]
    pub cursor: Option<Uuid>,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioQuery {
    #[serde(default)]
    pub as_of: Option<NaiveDate>,
    #[serde(default)]
    pub currency: Option<String>,
}

impl PortfolioQuery {
    pub fn display_currency(&self) -> Result<Currency, AppError> {
        parse_display_currency(self.currency.as_deref())
    }
}

#[derive(Debug, Serialize)]
pub struct OperationResponse {
    pub id: Uuid,
    pub date: NaiveDate,
    pub asset_id: Uuid,
    #[serde(rename = "type")]
    pub op_type: String,
    pub quantity: String,
    pub fiat_amount: Option<String>,
    pub fiat_currency: String,
    pub price_usd: Option<String>,
    pub fee_usd: String,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub conversion_id: Option<Uuid>,
    pub note: Option<String>,
    pub source: String,
    pub external_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<InvestmentOp> for OperationResponse {
    fn from(op: InvestmentOp) -> Self {
        Self {
            id: op.id,
            date: op.date,
            asset_id: op.asset_id,
            op_type: op.op_type.as_str().to_string(),
            quantity: op.quantity.to_wire_string(),
            fiat_amount: op
                .fiat_amount
                .as_ref()
                .map(|money| money_string(money.amount)),
            fiat_currency: op.fiat_currency.as_str().to_string(),
            price_usd: op
                .price_usd
                .as_ref()
                .map(|money| money_string(money.amount)),
            fee_usd: money_string(op.fee_usd.amount),
            custodian_id: op.custodian_id,
            custodian_to_id: op.custodian_to_id,
            conversion_id: op.conversion_id,
            note: op.note,
            source: op.source.as_str().to_string(),
            external_id: op.external_id,
            created_at: op.created_at,
            updated_at: op.updated_at,
            deleted_at: op.deleted_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OperationListResponse {
    pub items: Vec<OperationResponse>,
    pub next_cursor: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct ConversionResponse {
    pub conversion_id: Uuid,
    pub out: OperationResponse,
    #[serde(rename = "in")]
    pub in_op: OperationResponse,
}

#[derive(Debug, Serialize)]
pub struct AssetPositionResponse {
    pub asset_id: Uuid,
    pub symbol: String,
    pub class: String,
    pub kind: Option<String>,
    pub quantity: String,
    pub price_usd: Option<String>,
    pub price_date: Option<NaiveDate>,
    pub value: String,
    pub value_usd: String,
    pub value_mxn: String,
    pub wac_usd: Option<String>,
    pub net_invested_mxn: String,
    pub pnl_mxn: String,
    pub realized_pnl_mxn: String,
    pub unrealized_pnl_mxn: String,
    pub share_pct: String,
    pub liquid: bool,
    pub unpriced: bool,
}

impl AssetPositionResponse {
    fn from(position: AssetPosition, currency: Currency) -> Self {
        let value = match currency {
            Currency::Mxn => position.value_mxn,
            Currency::Usd => position.value_usd,
        };
        Self {
            asset_id: position.asset_id,
            symbol: position.symbol,
            class: position.class,
            kind: position.kind,
            quantity: normalize_decimal(position.quantity),
            price_usd: position.price_usd.map(rounded_string),
            price_date: position.price_date,
            value: rounded_string(value),
            value_usd: rounded_string(position.value_usd),
            value_mxn: rounded_string(position.value_mxn),
            wac_usd: position.wac_usd.map(rounded_string),
            net_invested_mxn: rounded_string(position.net_invested_mxn),
            pnl_mxn: rounded_string(position.pnl_mxn),
            realized_pnl_mxn: rounded_string(position.realized_pnl_mxn),
            unrealized_pnl_mxn: rounded_string(position.unrealized_pnl_mxn),
            share_pct: rounded_string(position.share_pct),
            liquid: position.liquid,
            unpriced: position.unpriced,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ClassPositionResponse {
    pub class: String,
    pub value_mxn: String,
    pub share_pct: String,
}

#[derive(Debug, Serialize)]
pub struct PortfolioResponse {
    pub as_of: NaiveDate,
    pub currency: String,
    pub priced_at: Option<NaiveDate>,
    pub stale_prices: Vec<Uuid>,
    pub unpriced_assets: Vec<Uuid>,
    pub net_invested_mxn: String,
    pub total_value: String,
    pub total_value_usd: String,
    pub total_value_mxn: String,
    pub pnl_mxn: String,
    pub realized_pnl_mxn: String,
    pub unrealized_pnl_mxn: String,
    pub return_pct: Option<String>,
    pub fees_usd_total: String,
    pub fees_mxn_total: String,
    pub liquid_value_mxn: String,
    pub volatile_value_mxn: String,
    pub liquid_pct: String,
    pub volatile_pct: String,
    pub estimated_fx: bool,
    pub warnings: Vec<String>,
    pub by_asset: Vec<AssetPositionResponse>,
    pub by_class: Vec<ClassPositionResponse>,
}

impl PortfolioResponse {
    pub fn from_view(view: PortfolioView) -> Self {
        let summary: PortfolioSummary = view.summary;
        let currency = view.currency;
        let total_value = match currency {
            Currency::Mxn => summary.total_value_mxn,
            Currency::Usd => summary.total_value_usd,
        };
        Self {
            as_of: summary.as_of,
            currency: currency.as_str().to_string(),
            priced_at: summary.priced_at,
            stale_prices: summary.stale_price_assets,
            unpriced_assets: summary.unpriced_assets,
            net_invested_mxn: rounded_string(summary.net_invested_mxn),
            total_value: rounded_string(total_value),
            total_value_usd: rounded_string(summary.total_value_usd),
            total_value_mxn: rounded_string(summary.total_value_mxn),
            pnl_mxn: rounded_string(summary.pnl_mxn),
            realized_pnl_mxn: rounded_string(summary.realized_pnl_mxn),
            unrealized_pnl_mxn: rounded_string(summary.unrealized_pnl_mxn),
            return_pct: summary.return_pct.map(rounded_string),
            fees_usd_total: rounded_string(summary.fees_usd_total),
            fees_mxn_total: rounded_string(summary.fees_mxn_total),
            liquid_value_mxn: rounded_string(summary.liquid_value_mxn),
            volatile_value_mxn: rounded_string(summary.volatile_value_mxn),
            liquid_pct: rounded_string(summary.liquid_pct),
            volatile_pct: rounded_string(summary.volatile_pct),
            estimated_fx: summary.estimated_fx,
            warnings: summary.warnings,
            by_asset: summary
                .by_asset
                .into_iter()
                .map(|position| AssetPositionResponse::from(position, currency))
                .collect(),
            by_class: summary
                .by_class
                .into_iter()
                .map(|position| ClassPositionResponse {
                    class: position.class,
                    value_mxn: rounded_string(position.value_mxn),
                    share_pct: rounded_string(position.share_pct),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CustodianValueResponse {
    pub custodian_id: Option<Uuid>,
    pub custodian_name: Option<String>,
    pub value_usd: String,
    pub value_mxn: String,
    pub share_pct: String,
}

#[derive(Debug, Serialize)]
pub struct CustodianPortfolioResponse {
    pub as_of: NaiveDate,
    pub total_value_usd: String,
    pub total_value_mxn: String,
    pub custodians: Vec<CustodianValueResponse>,
}

impl CustodianPortfolioResponse {
    pub fn from_view(view: CustodianPortfolioView) -> Self {
        Self {
            as_of: view.as_of,
            total_value_usd: rounded_string(view.total_value_usd),
            total_value_mxn: rounded_string(view.total_value_mxn),
            custodians: view
                .custodians
                .into_iter()
                .map(|custodian| CustodianValueResponse {
                    custodian_id: custodian.custodian_id,
                    custodian_name: custodian.custodian_name,
                    value_usd: rounded_string(custodian.value_usd),
                    value_mxn: rounded_string(custodian.value_mxn),
                    share_pct: rounded_string(custodian.share_pct),
                })
                .collect(),
        }
    }
}
