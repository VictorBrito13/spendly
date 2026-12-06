use rust_decimal::Decimal;

use super::super::support::{date, dec};
use spendly_backend::features::prices::domain::{
    PriceError, PricedAsset, ProviderId, validate_manual_price, validate_optional_price,
    validate_price,
};

fn asset(symbol: &str) -> PricedAsset {
    PricedAsset {
        id: uuid::Uuid::new_v4(),
        symbol: symbol.to_string(),
    }
}

#[test]
fn given_zero_price_when_validating_then_invalid_manual_price() {
    let result = validate_price(Decimal::ZERO);

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_negative_price_when_validating_then_invalid_manual_price() {
    let result = validate_price(dec("-0.01"));

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_positive_price_when_validating_then_ok() {
    assert!(validate_price(dec("60000.00")).is_ok());
    assert!(validate_optional_price(None).is_ok());
    assert!(validate_optional_price(Some(dec("17.5"))).is_ok());
}

#[test]
fn given_negative_mxn_when_validating_then_invalid_manual_price() {
    let result = validate_optional_price(Some(dec("-1")));

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_future_date_when_manual_validation_then_invalid() {
    let result = validate_manual_price(
        &asset("BTC"),
        date("2026-12-05"),
        date("2026-12-04"),
        dec("60000"),
        None,
    );

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_usd_with_price_not_one_when_manual_validation_then_invalid() {
    let result = validate_manual_price(
        &asset("USD"),
        date("2026-12-04"),
        date("2026-12-04"),
        dec("2"),
        Some(dec("17.5")),
    );

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_usd_without_rate_when_manual_validation_then_invalid() {
    let result = validate_manual_price(
        &asset("USD"),
        date("2026-12-04"),
        date("2026-12-04"),
        Decimal::ONE,
        None,
    );

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_mxn_manual_override_when_validation_then_invalid() {
    let result = validate_manual_price(
        &asset("MXN"),
        date("2026-12-04"),
        date("2026-12-04"),
        dec("0.0571"),
        None,
    );

    assert!(matches!(result, Err(PriceError::InvalidPrice(_))));
}

#[test]
fn given_valid_usd_manual_rate_when_validation_then_ok() {
    let result = validate_manual_price(
        &asset("USD"),
        date("2026-12-04"),
        date("2026-12-04"),
        Decimal::ONE,
        Some(dec("17.50000000")),
    );

    assert!(result.is_ok());
}

#[test]
fn given_provider_names_when_parsing_then_round_trips_and_unknown_is_none() {
    for provider in [
        ProviderId::Manual,
        ProviderId::Cmc,
        ProviderId::CoinGecko,
        ProviderId::Frankfurter,
    ] {
        assert_eq!(ProviderId::parse(provider.as_str()), Some(provider));
    }
    assert_eq!(ProviderId::parse("banxico"), None);
}
