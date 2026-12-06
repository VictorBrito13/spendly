use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use super::enums::{InvestmentOpType, OpSource, SnapshotSource};
use super::error::InvestmentError;
use super::quantity::Quantity;
use crate::shared::domain::money::{Currency, Money};

#[derive(Debug, Clone)]
pub struct AssetInfo {
    pub id: Uuid,
    pub symbol: String,
    pub class: String,
    pub kind: Option<String>,
    pub decimals: u8,
}

impl AssetInfo {
    /// Workbook liquidity taxonomy: fiat or a stablecoin is liquid; everything
    /// else (crypto coin, metal, security) is volatile.
    pub fn is_liquid(&self) -> bool {
        self.class == "fiat" || self.kind.as_deref() == Some("stablecoin")
    }
}

#[derive(Debug, Clone)]
pub struct CustodianInfo {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct InvestmentOp {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub op_type: InvestmentOpType,
    pub quantity: Quantity,
    pub fiat_amount: Option<Money>,
    pub fiat_currency: Currency,
    pub price_usd: Option<Money>,
    pub fee_usd: Money,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub conversion_id: Option<Uuid>,
    pub note: Option<String>,
    pub source: OpSource,
    pub external_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl InvestmentOp {
    pub fn is_live(&self) -> bool {
        self.deleted_at.is_none()
    }

    pub fn validate(&self) -> Result<(), InvestmentError> {
        if self.fiat_currency != Currency::Mxn {
            return Err(InvestmentError::UnsupportedCurrency(
                self.fiat_currency.as_str().to_string(),
            ));
        }

        if let Some(fiat) = &self.fiat_amount {
            if fiat.currency != self.fiat_currency {
                return Err(InvestmentError::InvalidOperation(
                    "fiat_amount currency must match fiat_currency".into(),
                ));
            }
            if fiat.is_negative() {
                return Err(InvestmentError::InvalidOperation(
                    "fiat_amount must be a non-negative magnitude".into(),
                ));
            }
        }

        if let Some(price) = &self.price_usd {
            if price.currency != Currency::Usd {
                return Err(InvestmentError::InvalidOperation(
                    "price_usd must be expressed in USD".into(),
                ));
            }
            if price.is_negative() {
                return Err(InvestmentError::InvalidOperation(
                    "price_usd must be non-negative".into(),
                ));
            }
        }

        if self.fee_usd.currency != Currency::Usd {
            return Err(InvestmentError::InvalidOperation(
                "fee_usd must be expressed in USD".into(),
            ));
        }
        if self.fee_usd.is_negative() {
            return Err(InvestmentError::InvalidOperation(
                "fee_usd must be non-negative".into(),
            ));
        }

        match self.op_type {
            InvestmentOpType::Adjustment => {
                if self.quantity.is_zero() {
                    return Err(InvestmentError::InvalidOperation(
                        "adjustment quantity must be non-zero".into(),
                    ));
                }
                let has_reason = self
                    .note
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|note| !note.is_empty());
                if !has_reason {
                    return Err(InvestmentError::InvalidOperation(
                        "adjustment requires a non-empty note reason".into(),
                    ));
                }
            }
            _ => {
                if !self.quantity.is_positive() {
                    return Err(InvestmentError::InvalidOperation(
                        "quantity must be positive".into(),
                    ));
                }
            }
        }

        match self.op_type {
            InvestmentOpType::Transfer => {
                let (Some(from), Some(to)) = (self.custodian_id, self.custodian_to_id) else {
                    return Err(InvestmentError::InvalidTransfer(
                        "transfer requires both origin and destination custodians".into(),
                    ));
                };
                if from == to {
                    return Err(InvestmentError::InvalidTransfer(
                        "transfer origin and destination must differ".into(),
                    ));
                }
                if self.fiat_amount.is_some() {
                    return Err(InvestmentError::InvalidTransfer(
                        "transfer must not carry a fiat amount".into(),
                    ));
                }
                if self.price_usd.is_some() {
                    return Err(InvestmentError::InvalidTransfer(
                        "transfer must not carry a price".into(),
                    ));
                }
            }
            _ => {
                if self.custodian_to_id.is_some() {
                    return Err(InvestmentError::InvalidOperation(
                        "custodian_to_id is only valid for transfers".into(),
                    ));
                }
            }
        }

        if matches!(
            self.op_type,
            InvestmentOpType::Bonus | InvestmentOpType::Yield
        ) {
            if let Some(fiat) = &self.fiat_amount {
                if !fiat.amount.is_zero() {
                    return Err(InvestmentError::InvalidOperation(
                        "bonus/yield must have zero cash cost".into(),
                    ));
                }
            }
        }

        if self.op_type.is_conversion() && self.fiat_amount.is_some() {
            return Err(InvestmentError::InvalidOperation(
                "conversions must not carry a fiat amount".into(),
            ));
        }

        match self.source {
            OpSource::Manual => {
                if self.external_id.is_some() {
                    return Err(InvestmentError::InvalidOperation(
                        "manual operations must not have an external_id".into(),
                    ));
                }
            }
            _ => {
                let has_external_id = self
                    .external_id
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|value| !value.is_empty());
                if !has_external_id {
                    return Err(InvestmentError::InvalidOperation(
                        "non-manual operations require an external_id".into(),
                    ));
                }
            }
        }

        Ok(())
    }
}

/// Validates the full live timeline using `(date, created_at, id)` ordering.
/// A sell/conversion-out (or a negative adjustment) must never take the running
/// asset quantity below zero.
pub fn validate_timeline(ops: &[InvestmentOp]) -> Result<(), InvestmentError> {
    let mut ordered: Vec<&InvestmentOp> = ops.iter().filter(|op| op.is_live()).collect();
    ordered.sort_by_key(|op| (op.date, op.created_at, op.id));

    let mut running: HashMap<Uuid, Quantity> = HashMap::new();
    for op in ordered {
        let current = running
            .get(&op.asset_id)
            .copied()
            .unwrap_or_else(Quantity::zero);

        let next = match op.op_type {
            InvestmentOpType::Sell | InvestmentOpType::ConversionOut => {
                current.checked_sub(op.quantity)
            }
            InvestmentOpType::Adjustment => current.checked_add(op.quantity),
            _ => current.checked_add(op.quantity.abs()),
        }
        .ok_or_else(|| InvestmentError::InvalidOperation("quantity overflow".into()))?;

        if next.is_negative() {
            return Err(InvestmentError::InsufficientPosition);
        }
        running.insert(op.asset_id, next);
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub struct BalanceSnapshot {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub date: NaiveDate,
    pub custodian_id: Uuid,
    pub asset_id: Uuid,
    pub quantity: Quantity,
    pub source: SnapshotSource,
    pub created_at: DateTime<Utc>,
}

impl BalanceSnapshot {
    pub fn validate(&self) -> Result<(), InvestmentError> {
        if self.quantity.is_negative() {
            return Err(InvestmentError::InvalidOperation(
                "snapshot quantity must be non-negative".into(),
            ));
        }
        Ok(())
    }
}

pub fn decimal_string(value: Decimal) -> String {
    super::quantity::normalize_decimal(value)
}
