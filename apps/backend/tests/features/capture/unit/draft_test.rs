use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde_json::json;

use spendly_backend::features::capture::domain::{
    CaptureError, ConfirmDraft, DraftIssue, DraftKind, RawConfidence, RawDraft, normalize_drafts,
};
use spendly_backend::shared::domain::money::{Currency, Money};

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

#[test]
fn given_amount_with_symbols_when_normalized_then_plain_decimal() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            amount: Some("$ 1,234.50".to_string()),
            date: Some("2026-12-01".to_string()),
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    let draft = &drafts[0];
    assert_eq!(
        draft.amount.as_ref().unwrap().amount,
        Decimal::from_str_exact("1234.50").unwrap()
    );
    assert!(!draft.issues.contains(&DraftIssue::InvalidAmount));
}

#[test]
fn given_missing_amount_when_normalized_then_flagged() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            date: Some("2026-12-01".to_string()),
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    assert!(drafts[0].issues.contains(&DraftIssue::MissingAmount));
    assert!(drafts[0].needs_review());
}

#[test]
fn given_zero_amount_when_normalized_then_invalid() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            amount: Some("0".to_string()),
            date: Some("2026-12-01".to_string()),
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    assert!(drafts[0].issues.contains(&DraftIssue::InvalidAmount));
}

#[test]
fn given_future_date_when_normalized_then_flagged() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            amount: Some("10.00".to_string()),
            date: Some("2027-01-01".to_string()),
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    assert!(drafts[0].issues.contains(&DraftIssue::FutureDate));
}

#[test]
fn given_confidence_above_100_when_normalized_then_clamped() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            amount: Some("10.00".to_string()),
            date: Some("2026-12-01".to_string()),
            confidence: RawConfidence {
                amount: Some(json!(150)),
                date: Some(json!(80)),
                merchant: None,
            },
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    assert_eq!(drafts[0].confidence.amount, 100);
    assert_eq!(drafts[0].confidence.date, 80);
    assert_eq!(drafts[0].confidence.merchant, 50);
}

#[test]
fn given_income_type_when_normalized_then_parsed() {
    let drafts = normalize_drafts(
        vec![RawDraft {
            transaction_type: Some("income".to_string()),
            amount: Some("100.00".to_string()),
            date: Some("2026-12-01".to_string()),
            ..Default::default()
        }],
        date("2026-12-07"),
    );

    assert_eq!(drafts[0].kind, DraftKind::Income);
}

#[test]
fn given_future_confirm_date_when_validated_then_error() {
    let draft = ConfirmDraft {
        kind: DraftKind::Expense,
        amount: Money::new(Decimal::from_str_exact("10.00").unwrap(), Currency::Mxn),
        date: date("2027-01-01"),
        merchant: None,
        note: None,
        category_id: None,
    };
    assert!(matches!(
        draft.validate(date("2026-12-07")),
        Err(CaptureError::Validation(_))
    ));
}
