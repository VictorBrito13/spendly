use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::investments::domain::{
    InvestmentError, InvestmentOpType, OpSource, Quantity, validate_timeline,
};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{BTC, OWNER, op};

fn validate(
    op: &spendly_backend::features::investments::domain::InvestmentOp,
) -> Result<(), InvestmentError> {
    op.validate()
}

#[test]
fn given_zero_quantity_buy_when_validated_then_invalid_operation() {
    let buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ZERO,
        "2026-01-01",
    );
    assert!(matches!(
        validate(&buy),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_adjustment_zero_quantity_when_validated_then_invalid_operation() {
    let mut adjustment = op(
        OWNER,
        BTC,
        InvestmentOpType::Adjustment,
        Decimal::ZERO,
        "2026-01-01",
    );
    adjustment.note = Some("correction".into());
    assert!(matches!(
        validate(&adjustment),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_adjustment_without_note_when_validated_then_invalid_operation() {
    let adjustment = op(
        OWNER,
        BTC,
        InvestmentOpType::Adjustment,
        Decimal::from(-2),
        "2026-01-01",
    );
    assert!(matches!(
        validate(&adjustment),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_adjustment_with_blank_note_when_validated_then_invalid_operation() {
    let mut adjustment = op(
        OWNER,
        BTC,
        InvestmentOpType::Adjustment,
        Decimal::from(-2),
        "2026-01-01",
    );
    adjustment.note = Some("   ".into());
    assert!(matches!(
        validate(&adjustment),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_transfer_with_same_custodians_when_validated_then_invalid_transfer() {
    let custodian = Uuid::new_v4();
    let mut transfer = op(
        OWNER,
        BTC,
        InvestmentOpType::Transfer,
        Decimal::ONE,
        "2026-01-01",
    );
    transfer.custodian_id = Some(custodian);
    transfer.custodian_to_id = Some(custodian);
    assert!(matches!(
        validate(&transfer),
        Err(InvestmentError::InvalidTransfer(_))
    ));
}

#[test]
fn given_transfer_without_destination_when_validated_then_invalid_transfer() {
    let mut transfer = op(
        OWNER,
        BTC,
        InvestmentOpType::Transfer,
        Decimal::ONE,
        "2026-01-01",
    );
    transfer.custodian_id = Some(Uuid::new_v4());
    assert!(matches!(
        validate(&transfer),
        Err(InvestmentError::InvalidTransfer(_))
    ));
}

#[test]
fn given_transfer_with_fiat_amount_when_validated_then_invalid_transfer() {
    let mut transfer = op(
        OWNER,
        BTC,
        InvestmentOpType::Transfer,
        Decimal::ONE,
        "2026-01-01",
    );
    transfer.custodian_id = Some(Uuid::new_v4());
    transfer.custodian_to_id = Some(Uuid::new_v4());
    transfer.fiat_amount = Some(Money::new(Decimal::from(10), Currency::Mxn));
    assert!(matches!(
        validate(&transfer),
        Err(InvestmentError::InvalidTransfer(_))
    ));
}

#[test]
fn given_non_mxn_fiat_currency_when_validated_then_unsupported_currency() {
    let mut buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    buy.fiat_currency = Currency::Usd;
    assert!(matches!(
        validate(&buy),
        Err(InvestmentError::UnsupportedCurrency(_))
    ));
}

#[test]
fn given_manual_operation_with_external_id_when_validated_then_invalid() {
    let mut buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    buy.external_id = Some("abc".into());
    assert!(matches!(
        validate(&buy),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_import_without_external_id_when_validated_then_invalid() {
    let mut buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    buy.source = OpSource::Import;
    assert!(matches!(
        validate(&buy),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_bonus_with_cash_cost_when_validated_then_invalid() {
    let mut bonus = op(
        OWNER,
        BTC,
        InvestmentOpType::Bonus,
        Decimal::ONE,
        "2026-01-01",
    );
    bonus.fiat_amount = Some(Money::new(Decimal::from(10), Currency::Mxn));
    assert!(matches!(
        validate(&bonus),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_conversion_with_fiat_amount_when_validated_then_invalid() {
    let mut conversion = op(
        OWNER,
        BTC,
        InvestmentOpType::ConversionOut,
        Decimal::ONE,
        "2026-01-01",
    );
    conversion.fiat_amount = Some(Money::new(Decimal::from(10), Currency::Mxn));
    assert!(matches!(
        validate(&conversion),
        Err(InvestmentError::InvalidOperation(_))
    ));
}

#[test]
fn given_sell_larger_than_position_when_validating_timeline_then_insufficient_position() {
    let buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    let sell = op(
        OWNER,
        BTC,
        InvestmentOpType::Sell,
        Decimal::from(2),
        "2026-01-02",
    );
    assert!(matches!(
        validate_timeline(&[buy, sell]),
        Err(InvestmentError::InsufficientPosition)
    ));
}

#[test]
fn given_backdated_buy_that_fixes_a_later_sell_when_validating_timeline_then_accepted() {
    let sell = op(
        OWNER,
        BTC,
        InvestmentOpType::Sell,
        Decimal::from(2),
        "2026-01-10",
    );
    let late_buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    assert!(matches!(
        validate_timeline(&[sell.clone(), late_buy.clone()]),
        Err(InvestmentError::InsufficientPosition)
    ));
    assert!(
        validate_timeline(&[
            sell,
            late_buy,
            op(
                OWNER,
                BTC,
                InvestmentOpType::Buy,
                Decimal::ONE,
                "2026-01-05"
            )
        ])
        .is_ok()
    );
}

#[test]
fn given_adjustment_that_goes_below_zero_when_validating_timeline_then_insufficient() {
    let buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::ONE,
        "2026-01-01",
    );
    let mut adjustment = op(
        OWNER,
        BTC,
        InvestmentOpType::Adjustment,
        Decimal::from(-2),
        "2026-01-02",
    );
    adjustment.note = Some("correction".into());
    assert!(matches!(
        validate_timeline(&[buy, adjustment]),
        Err(InvestmentError::InsufficientPosition)
    ));
}

#[test]
fn given_transfer_when_validating_timeline_then_asset_total_is_unchanged() {
    let mut buy = op(
        OWNER,
        BTC,
        InvestmentOpType::Buy,
        Decimal::from(2),
        "2026-01-01",
    );
    buy.custodian_id = Some(Uuid::new_v4());
    let mut transfer = op(
        OWNER,
        BTC,
        InvestmentOpType::Transfer,
        Decimal::from(2),
        "2026-01-02",
    );
    transfer.custodian_id = Some(Uuid::new_v4());
    transfer.custodian_to_id = Some(Uuid::new_v4());
    assert!(validate_timeline(&[buy, transfer]).is_ok());
}

#[test]
fn quantity_normalizes_signed_values() {
    let quantity = Quantity::new(Decimal::new(-123450000, 8));
    assert_eq!(quantity.to_wire_string(), "-1.2345");
    assert_eq!(quantity.abs().to_wire_string(), "1.2345");
}
