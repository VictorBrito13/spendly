use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use super::{PriceError, ProviderId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceSnapshot {
    pub id: Uuid,
    pub date: NaiveDate,
    pub asset_id: Uuid,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
    pub provider: ProviderId,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct PriceQuote {
    pub asset_id: Uuid,
    pub price_usd: Decimal,
    pub price_mxn: Option<Decimal>,
    pub as_of: NaiveDate,
    pub provider: ProviderId,
    pub is_manual: bool,
}

#[derive(Debug, Clone)]
pub struct FxQuote {
    pub usd_mxn: Decimal,
    pub as_of: NaiveDate,
    pub provider: ProviderId,
    pub is_manual: bool,
}

/// Minimal asset projection used by price workflows.
#[derive(Debug, Clone)]
pub struct PricedAsset {
    pub id: Uuid,
    pub symbol: String,
}

impl PricedAsset {
    pub fn is_usd(&self) -> bool {
        self.symbol.eq_ignore_ascii_case("USD")
    }

    pub fn is_mxn(&self) -> bool {
        self.symbol.eq_ignore_ascii_case("MXN")
    }
}

#[derive(Debug, Clone)]
pub struct SnapshotWithSymbol {
    pub snapshot: PriceSnapshot,
    pub symbol: String,
}

pub fn validate_price(value: Decimal) -> Result<(), PriceError> {
    if value > Decimal::ZERO {
        Ok(())
    } else {
        Err(PriceError::InvalidPrice(
            "price must be greater than zero".to_string(),
        ))
    }
}

pub fn validate_optional_price(value: Option<Decimal>) -> Result<(), PriceError> {
    match value {
        Some(value) => validate_price(value),
        None => Ok(()),
    }
}

/// Manual writes reject future dates and enforce the canonical USD/MXN row:
/// `USD` must have `price_usd = 1` and a positive `price_mxn` rate.
pub fn validate_manual_price(
    asset: &PricedAsset,
    date: NaiveDate,
    today: NaiveDate,
    price_usd: Decimal,
    price_mxn: Option<Decimal>,
) -> Result<(), PriceError> {
    if date > today {
        return Err(PriceError::InvalidPrice(
            "future dates are not allowed".to_string(),
        ));
    }
    validate_price(price_usd)?;
    validate_optional_price(price_mxn)?;

    if asset.is_mxn() {
        return Err(PriceError::InvalidPrice(
            "MXN is derived from the USD/MXN rate; set the USD asset instead".to_string(),
        ));
    }

    if asset.is_usd() {
        if price_usd != Decimal::ONE {
            return Err(PriceError::InvalidPrice(
                "the USD asset price_usd must be exactly 1".to_string(),
            ));
        }
        if price_mxn.is_none() {
            return Err(PriceError::InvalidPrice(
                "the USD asset requires a positive price_mxn rate".to_string(),
            ));
        }
    }

    Ok(())
}
