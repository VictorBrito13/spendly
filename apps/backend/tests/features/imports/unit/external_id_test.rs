use chrono::NaiveDate;
use std::collections::HashSet;

use rust_decimal::Decimal;
use spendly_backend::features::imports::domain::{
    ImportRowStatus, TransactionKind, TransactionPayload, classify_external_id, stable_external_id,
    transaction_base,
};
use spendly_backend::shared::domain::money::{Currency, Money};
use std::str::FromStr;

fn payload(note: &str) -> TransactionPayload {
    TransactionPayload {
        date: Some(NaiveDate::from_ymd_opt(2024, 8, 5).unwrap()),
        kind: Some(TransactionKind::Expense),
        amount: Some(Money::new(
            Decimal::from_str("24.00").unwrap(),
            Currency::Mxn,
        )),
        note: Some(note.to_string()),
        ..TransactionPayload::default()
    }
}

#[test]
fn given_same_semantics_when_hashed_twice_then_same_external_id() {
    let first = transaction_base("source_csv", &payload("Pasajes"));
    let second = transaction_base("source_csv", &payload("Pasajes"));
    assert_eq!(
        stable_external_id(&first, 1),
        stable_external_id(&second, 1)
    );
    assert!(stable_external_id(&first, 1).starts_with("import:v1:"));
}

#[test]
fn given_two_identical_rows_when_hashed_then_occurrence_makes_ids_distinct() {
    let base = transaction_base("source_csv", &payload("Pasajes"));
    assert_ne!(stable_external_id(&base, 1), stable_external_id(&base, 2));
}

#[test]
fn given_note_whitespace_changes_when_hashed_then_id_is_stable() {
    let base_a = transaction_base("source_csv", &payload("  Pasajes   ida  "));
    let base_b = transaction_base("source_csv", &payload("Pasajes ida"));
    assert_eq!(
        stable_external_id(&base_a, 1),
        stable_external_id(&base_b, 1)
    );
}

#[test]
fn given_existing_or_seen_id_when_classified_then_duplicate() {
    let existing: HashSet<String> = ["import:v1:a".to_string()].into_iter().collect();
    let mut seen = HashSet::new();
    assert_eq!(
        classify_external_id("import:v1:a", &existing, &mut seen),
        ImportRowStatus::Duplicate
    );
    assert_eq!(
        classify_external_id("import:v1:b", &existing, &mut seen),
        ImportRowStatus::New
    );
    assert_eq!(
        classify_external_id("import:v1:b", &existing, &mut seen),
        ImportRowStatus::Duplicate
    );
}
