use chrono::{NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::transactions::domain::{
    Transaction, TransactionError, TransactionSource, TransactionStatus, TransactionType,
    normalize_note,
};
use spendly_backend::shared::domain::money::{Currency, Money};

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn transaction(transaction_type: TransactionType, money: Money) -> Transaction {
    let now = Utc.with_ymd_and_hms(2026, 12, 4, 10, 0, 0).unwrap();
    Transaction {
        id: Uuid::new_v4(),
        owner_id: Uuid::new_v4(),
        date: date("2026-12-04"),
        transaction_type,
        money,
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
        source: TransactionSource::Manual,
        external_id: None,
        status: TransactionStatus::Confirmed,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    }
}

#[test]
fn given_expense_when_created_then_valid_and_counts_as_spending() {
    let expense = transaction(
        TransactionType::Expense,
        Money::new(amount("100.00"), Currency::Mxn),
    );

    assert!(expense.validate().is_ok());
    assert!(expense.counts_as_spending(Some(true)));
    assert!(expense.counts_as_spending(None));
    assert!(!expense.counts_as_spending(Some(false)));
    assert!(!expense.counts_as_income());
    assert!(!expense.is_transfer());
}

#[test]
fn given_zero_or_negative_amount_when_created_then_validation_error() {
    for value in ["0", "0.00", "-1", "-0.01"] {
        let expense = transaction(
            TransactionType::Expense,
            Money::new(amount(value), Currency::Mxn),
        );
        assert!(
            matches!(expense.validate(), Err(TransactionError::Validation(_))),
            "amount {value} should be rejected"
        );
    }
}

#[test]
fn given_more_than_two_decimals_when_created_then_validation_error() {
    let expense = transaction(
        TransactionType::Expense,
        Money::new(amount("100.001"), Currency::Mxn),
    );

    assert!(matches!(
        expense.validate(),
        Err(TransactionError::Validation(_))
    ));
}

#[test]
fn given_money_parsed_from_decimal_string_then_it_round_trips_without_floats() {
    let money = Money::new(amount("145.00"), Currency::Mxn);

    assert_eq!(money.amount.to_string(), "145.00");
    assert_eq!(money.currency, Currency::Mxn);
    assert!(
        money
            .checked_add(&Money::new(amount("5.00"), Currency::Mxn))
            .is_some()
    );
}

#[test]
fn given_transfer_missing_destination_when_validated_then_invalid_transfer() {
    let mut transfer = transaction(
        TransactionType::Transfer,
        Money::new(amount("50.00"), Currency::Mxn),
    );
    transfer.custodian_id = Some(Uuid::new_v4());

    assert!(matches!(
        transfer.validate(),
        Err(TransactionError::InvalidTransfer(_))
    ));
}

#[test]
fn given_transfer_with_same_from_and_to_when_validated_then_invalid_transfer() {
    let custodian = Uuid::new_v4();
    let mut transfer = transaction(
        TransactionType::Transfer,
        Money::new(amount("50.00"), Currency::Mxn),
    );
    transfer.custodian_id = Some(custodian);
    transfer.custodian_to_id = Some(custodian);

    assert!(matches!(
        transfer.validate(),
        Err(TransactionError::InvalidTransfer(_))
    ));
}

#[test]
fn given_transfer_with_category_when_validated_then_invalid_transfer() {
    let mut transfer = transaction(
        TransactionType::Transfer,
        Money::new(amount("50.00"), Currency::Mxn),
    );
    transfer.custodian_id = Some(Uuid::new_v4());
    transfer.custodian_to_id = Some(Uuid::new_v4());
    transfer.category_id = Some(Uuid::new_v4());

    assert!(matches!(
        transfer.validate(),
        Err(TransactionError::InvalidTransfer(_))
    ));
}

#[test]
fn given_income_or_expense_with_destination_when_validated_then_validation_error() {
    for transaction_type in [TransactionType::Income, TransactionType::Expense] {
        let mut entry = transaction(transaction_type, Money::new(amount("10.00"), Currency::Mxn));
        entry.custodian_to_id = Some(Uuid::new_v4());

        assert!(matches!(
            entry.validate(),
            Err(TransactionError::Validation(_))
        ));
    }
}

#[test]
fn given_transfer_when_classifying_then_it_is_neither_income_nor_spending() {
    let mut transfer = transaction(
        TransactionType::Transfer,
        Money::new(amount("250.00"), Currency::Mxn),
    );
    transfer.custodian_id = Some(Uuid::new_v4());
    transfer.custodian_to_id = Some(Uuid::new_v4());

    assert!(transfer.validate().is_ok());
    assert!(transfer.is_transfer());
    assert!(!transfer.counts_as_income());
    assert!(!transfer.counts_as_spending(None));
    assert!(!transfer.counts_as_spending(Some(true)));
}

#[test]
fn given_blank_or_padded_note_then_it_is_normalized() {
    assert_eq!(
        normalize_note(Some("  groceries  ".into())).unwrap(),
        Some("groceries".into())
    );
    assert_eq!(normalize_note(Some("   ".into())).unwrap(), None);
    assert_eq!(normalize_note(None).unwrap(), None);

    let long = "x".repeat(1001);
    assert!(matches!(
        normalize_note(Some(long)),
        Err(TransactionError::Validation(_))
    ));
}

#[test]
fn given_enum_wire_values_when_parsed_then_they_round_trip() {
    for value in [
        TransactionType::Income,
        TransactionType::Expense,
        TransactionType::Transfer,
    ] {
        assert_eq!(TransactionType::parse(value.as_str()), Some(value));
    }
    for value in [
        TransactionSource::Manual,
        TransactionSource::MercadoPago,
        TransactionSource::Bitso,
        TransactionSource::Onchain,
        TransactionSource::Import,
    ] {
        assert_eq!(TransactionSource::parse(value.as_str()), Some(value));
    }
    for value in [TransactionStatus::Pending, TransactionStatus::Confirmed] {
        assert_eq!(TransactionStatus::parse(value.as_str()), Some(value));
    }
}
