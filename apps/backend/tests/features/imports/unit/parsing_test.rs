use rust_decimal::Decimal;
use std::str::FromStr;

use spendly_backend::features::imports::domain::{
    NumberKind, parse_date, parse_number, parse_transfer_origin,
};

fn decimal(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

#[test]
fn given_excel_serial_when_parsed_then_date() {
    let parsed = parse_date("45509", true).unwrap();
    assert_eq!(parsed.date.to_string(), "2024-08-05");
    assert!(!parsed.ambiguous);
}

#[test]
fn given_impossible_date_when_parsed_then_invalid() {
    assert!(parse_date("2024-02-30", true).is_err());
}

#[test]
fn given_ambiguous_slash_date_when_template_differs_then_template_wins() {
    let sheets = parse_date("05/08/2024", true).unwrap();
    assert_eq!(sheets.date.to_string(), "2024-05-08");
    assert!(sheets.ambiguous);

    let source = parse_date("05/08/2024", false).unwrap();
    assert_eq!(source.date.to_string(), "2024-08-05");
    assert!(source.ambiguous);
}

#[test]
fn given_unambiguous_slash_date_when_template_is_wrong_then_value_resolves() {
    let day_first = parse_date("13/01/2026", true).unwrap();
    assert_eq!(day_first.date.to_string(), "2026-01-13");

    let month_first = parse_date("01/13/2026", false).unwrap();
    assert_eq!(month_first.date.to_string(), "2026-01-13");
}

#[test]
fn given_spanish_money_formats_when_parsed_then_exact_decimals() {
    assert_eq!(
        parse_number("$ 1,000.00", NumberKind::Money).unwrap(),
        decimal("1000.00")
    );
    assert_eq!(
        parse_number("1.234,56", NumberKind::Money).unwrap(),
        decimal("1234.56")
    );
    assert_eq!(
        parse_number("(24.00)", NumberKind::Money).unwrap(),
        decimal("-24.00")
    );
    assert_eq!(
        parse_number("1,234", NumberKind::Money).unwrap(),
        decimal("1234")
    );
    assert_eq!(
        parse_number("1.234", NumberKind::Money).unwrap(),
        decimal("1234")
    );
}

#[test]
fn given_ambiguous_money_separator_when_parsed_then_ambiguous() {
    assert_eq!(
        parse_number("1,2345", NumberKind::Money).unwrap_err(),
        spendly_backend::features::imports::domain::NumberIssue::Ambiguous
    );
}

#[test]
fn given_quantity_with_three_decimals_when_parsed_then_decimal_not_thousands() {
    assert_eq!(
        parse_number("1.234", NumberKind::QuantityOrPrice).unwrap(),
        decimal("1.234")
    );
    assert_eq!(
        parse_number("0.00057", NumberKind::QuantityOrPrice).unwrap(),
        decimal("0.00057")
    );
}

#[test]
fn given_three_decimal_places_in_money_when_parsed_then_scale_error() {
    assert_eq!(
        parse_number("1,234.567", NumberKind::Money).unwrap_err(),
        spendly_backend::features::imports::domain::NumberIssue::Scale
    );
}

#[test]
fn given_formula_cell_in_numeric_field_when_parsed_then_invalid() {
    assert_eq!(
        parse_number("=1+1", NumberKind::Money).unwrap_err(),
        spendly_backend::features::imports::domain::NumberIssue::Invalid
    );
    assert_eq!(
        parse_number("@SUM(A1)", NumberKind::Money).unwrap_err(),
        spendly_backend::features::imports::domain::NumberIssue::Invalid
    );
}

#[test]
fn given_transfer_note_when_parsed_then_origin() {
    assert_eq!(
        parse_transfer_origin("Operacion; Origen: Phantom wallet"),
        Some("Phantom wallet".to_string())
    );
    assert_eq!(parse_transfer_origin("sin origen"), None);
}
