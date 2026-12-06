use std::str::FromStr;

use rust_decimal::Decimal;

use spendly_backend::features::imports::adapters::parsing::csv::parse_csv;
use spendly_backend::features::imports::adapters::parsing::extract::DeterministicRowExtractor;
use spendly_backend::features::imports::adapters::parsing::mapping_deterministic::propose_mapping;
use spendly_backend::features::imports::application::ports::RowExtractor;
use spendly_backend::features::imports::domain::{
    CanonicalField, CellGrid, DatasetKind, HeaderMapping, ImportRowPayload, ImportSourceKind,
    InvestmentKind, SourceColumn, TransactionKind,
};

const TX_HEADERS: &str = "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto";
const INVEST_HEADERS: &str = "Fecha,Activo,Tipo,Monto Fiat,Monto (Cantidad),Precio Activo (USD),Custodio,Comisión (USD),Notas";

fn extract_transactions(
    csv: &str,
) -> Vec<spendly_backend::features::imports::domain::ExtractedRow> {
    let bytes = csv.as_bytes();
    let grid = parse_csv(bytes, DatasetKind::Transactions).unwrap();
    let mapping = propose_mapping(DatasetKind::Transactions, grid.header_row, &grid.headers);
    DeterministicRowExtractor.extract(
        DatasetKind::Transactions,
        ImportSourceKind::SheetsExport,
        &grid,
        &mapping.mapping,
    )
}

fn extract_investments(csv: &str) -> Vec<spendly_backend::features::imports::domain::ExtractedRow> {
    let bytes = csv.as_bytes();
    let grid = parse_csv(bytes, DatasetKind::Investments).unwrap();
    let mapping = propose_mapping(DatasetKind::Investments, grid.header_row, &grid.headers);
    DeterministicRowExtractor.extract(
        DatasetKind::Investments,
        ImportSourceKind::SheetsExport,
        &grid,
        &mapping.mapping,
    )
}

fn transaction_fields(
    row: &spendly_backend::features::imports::domain::ExtractedRow,
) -> &spendly_backend::features::imports::domain::TransactionPayload {
    match &row.payload {
        ImportRowPayload::Transaction(fields) => fields,
        ImportRowPayload::Investment(_) => panic!("expected transaction payload"),
    }
}

fn investment_fields(
    row: &spendly_backend::features::imports::domain::ExtractedRow,
) -> &spendly_backend::features::imports::domain::InvestmentPayload {
    match &row.payload {
        ImportRowPayload::Investment(fields) => fields,
        ImportRowPayload::Transaction(_) => panic!("expected investment payload"),
    }
}

fn decimal(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

#[test]
fn given_data_income_row_when_extracted_then_income_300_mxn() {
    let csv = format!("{TX_HEADERS}\n8/5/2024,300,0,x,,\n");
    let rows = extract_transactions(&csv);
    assert_eq!(rows.len(), 1);
    let fields = transaction_fields(&rows[0]);
    assert_eq!(fields.date.unwrap().to_string(), "2024-08-05");
    assert_eq!(fields.kind, Some(TransactionKind::Income));
    assert_eq!(fields.amount.as_ref().unwrap().amount, decimal("300"));
    assert_eq!(fields.note.as_deref(), Some("x"));
    assert!(rows[0].issue.is_none());
}

#[test]
fn given_expense_row_when_extracted_then_expense_with_category_name() {
    let csv = format!("{TX_HEADERS}\n8/5/2024,0,145,Comida,,Necesario\n");
    let rows = extract_transactions(&csv);
    let fields = transaction_fields(&rows[0]);
    assert_eq!(fields.kind, Some(TransactionKind::Expense));
    assert_eq!(fields.amount.as_ref().unwrap().amount, decimal("145"));
    assert_eq!(fields.category_name.as_deref(), Some("Necesario"));
}

#[test]
fn given_summary_columns_when_extracted_then_only_a_to_f_are_transactions() {
    let csv = "\
Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto,Semana Inicio,Semana Fin,Ingreso total,Gasto total,Balance semanal\n\
8/5/2024,300,0,x,,,45509,45516,350,530,-180\n";
    let rows = extract_transactions(csv);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].issue.is_none());
    let fields = transaction_fields(&rows[0]);
    assert_eq!(fields.amount.as_ref().unwrap().amount, decimal("300"));
}

#[test]
fn given_header_after_a_title_row_when_detected_then_data_row_two_is_header() {
    let csv = "Mi archivo,,,\nDia (mm/dd/yyyy),Ingreso,Gasto,Nota\n8/5/2024,300,0,x\n";
    let grid = parse_csv(csv.as_bytes(), DatasetKind::Transactions).unwrap();
    assert_eq!(grid.header_row, 2);
    assert_eq!(grid.rows.len(), 1);
}

#[test]
fn given_income_and_expense_both_positive_then_ambiguous_amount() {
    let csv = format!("{TX_HEADERS}\n8/5/2024,300,145,x,,\n");
    let rows = extract_transactions(&csv);
    assert_eq!(rows[0].issue.as_ref().unwrap().code, "ambiguous_amount");
}

#[test]
fn given_negative_expense_then_negative_amount() {
    let csv = format!("{TX_HEADERS}\n8/5/2024,0,-24,x,,\n");
    let rows = extract_transactions(&csv);
    assert_eq!(rows[0].issue.as_ref().unwrap().code, "negative_amount");
}

#[test]
fn given_missing_required_mapping_then_missing_mapping_issue() {
    let csv = "Fecha,Concepto\n8/5/2024,x\n";
    let grid = parse_csv(csv.as_bytes(), DatasetKind::Transactions).unwrap();
    let mapping = HeaderMapping::empty();
    let rows = DeterministicRowExtractor.extract(
        DatasetKind::Transactions,
        ImportSourceKind::SourceCsv,
        &grid,
        &mapping,
    );
    assert_eq!(rows[0].issue.as_ref().unwrap().code, "missing_mapping");
}

#[test]
fn given_investing_compra_without_price_then_buy_with_null_price() {
    let csv = format!("{INVEST_HEADERS}\n46047,BTC,Compra,1000,0.00057,,Phantom wallet,0.44,\n");
    let rows = extract_investments(&csv);
    let fields = investment_fields(&rows[0]);
    assert_eq!(fields.kind, Some(InvestmentKind::Buy));
    assert_eq!(fields.quantity.unwrap(), decimal("0.00057"));
    assert!(fields.price_usd.is_none());
    assert_eq!(fields.fee_usd.amount, decimal("0.44"));
    assert!(rows[0].issue.is_none());
}

#[test]
fn given_venta_negative_values_then_sell_with_absolute_values() {
    let csv = format!("{INVEST_HEADERS}\n46114,USDT,Venta,-873,-50,,MEXC,0,\n");
    let rows = extract_investments(&csv);
    let fields = investment_fields(&rows[0]);
    assert_eq!(fields.kind, Some(InvestmentKind::Sell));
    assert_eq!(fields.quantity.unwrap(), decimal("50"));
    assert_eq!(fields.fiat_amount.as_ref().unwrap().amount, decimal("873"));
}

#[test]
fn given_transfer_with_origen_note_then_one_transfer_with_from_and_to() {
    let csv = format!(
        "{INVEST_HEADERS}\n46112,USDC,Transferencia,,60.7,,MEXC,0,Origen: Phantom wallet\n"
    );
    let rows = extract_investments(&csv);
    let fields = investment_fields(&rows[0]);
    assert_eq!(fields.kind, Some(InvestmentKind::Transfer));
    assert_eq!(fields.custodian_name.as_deref(), Some("Phantom wallet"));
    assert_eq!(fields.custodian_to_name.as_deref(), Some("MEXC"));
    assert_eq!(fields.quantity.unwrap(), decimal("60.7"));
    assert!(fields.fiat_amount.is_none());
    assert!(rows[0].issue.is_none());
}

#[test]
fn given_transfer_without_origin_then_missing_transfer_origin() {
    let csv = format!("{INVEST_HEADERS}\n46112,USDC,Transferencia,,60.7,,MEXC,0,\n");
    let rows = extract_investments(&csv);
    assert_eq!(
        rows[0].issue.as_ref().unwrap().code,
        "missing_transfer_origin"
    );
}

#[test]
fn given_transfer_with_same_origin_and_destination_then_invalid_transfer() {
    let csv = format!(
        "{INVEST_HEADERS}\n46112,USDC,Transferencia,,60.7,,Phantom,0,Origen: Phantom wallet\n"
    );
    let rows = extract_investments(&csv);
    assert_eq!(rows[0].issue.as_ref().unwrap().code, "invalid_transfer");
}

#[test]
fn given_bonus_and_yield_then_kinds_are_not_rewritten_to_buy() {
    let csv = format!(
        "{INVEST_HEADERS}\n46112,BTC,Bonus,0,0.001,,MEXC,0,\n46113,USDC,Rendimiento,0,1.5,,MEXC,0,\n"
    );
    let rows = extract_investments(&csv);
    assert_eq!(
        investment_fields(&rows[0]).kind,
        Some(InvestmentKind::Bonus)
    );
    assert_eq!(
        investment_fields(&rows[1]).kind,
        Some(InvestmentKind::Yield)
    );
}

#[test]
fn given_ajuste_when_extracted_then_signed_adjustment_with_reason() {
    let csv = format!("{INVEST_HEADERS}\n46112,BTC,Ajuste de cuenta,, -0.5,,MEXC,0,\n");
    let rows = extract_investments(&csv);
    let fields = investment_fields(&rows[0]);
    assert_eq!(fields.kind, Some(InvestmentKind::Adjustment));
    assert_eq!(fields.quantity.unwrap(), decimal("-0.5"));
    assert_eq!(fields.note.as_deref(), Some("Ajuste de cuenta"));
    assert!(rows[0].issue.is_none());
}

#[test]
fn given_conversion_note_then_sell_is_conversion_out_and_buy_is_conversion_in() {
    let csv = format!(
        "{INVEST_HEADERS}\n\
46114,USDT,Venta,,-50,,,0,Operacion de conversion USDT/USDC\n\
46114,USDC,Compra,,49.89,0.99,MEXC,0,\n"
    );
    let rows = extract_investments(&csv);
    assert_eq!(
        investment_fields(&rows[0]).kind,
        Some(InvestmentKind::ConversionOut)
    );
    assert_eq!(
        investment_fields(&rows[1]).kind,
        Some(InvestmentKind::ConversionIn)
    );
}

#[test]
fn given_unknown_headers_when_manual_mapping_is_used_then_values_are_programmatic() {
    let csv = "Fecha,Monto,Concepto\n2024-08-05,145,Comida\n";
    let grid = parse_csv(csv.as_bytes(), DatasetKind::Transactions).unwrap();
    let mapping = manual_mapping(
        &grid,
        &[
            (CanonicalField::Date, "Fecha"),
            (CanonicalField::ExpenseAmount, "Monto"),
            (CanonicalField::Note, "Concepto"),
        ],
    );
    let rows = DeterministicRowExtractor.extract(
        DatasetKind::Transactions,
        ImportSourceKind::SourceCsv,
        &grid,
        &mapping,
    );
    let fields = transaction_fields(&rows[0]);
    assert_eq!(fields.date.unwrap().to_string(), "2024-08-05");
    assert_eq!(fields.amount.as_ref().unwrap().amount, decimal("145"));
    assert_eq!(fields.note.as_deref(), Some("Comida"));
}

fn manual_mapping(grid: &CellGrid, pairs: &[(CanonicalField, &str)]) -> HeaderMapping {
    let mut fields = std::collections::BTreeMap::new();
    for (field, header) in pairs {
        let index = grid
            .headers
            .iter()
            .position(|candidate| candidate == header)
            .unwrap();
        fields.insert(
            *field,
            SourceColumn {
                header: (*header).to_string(),
                index: u16::try_from(index).unwrap(),
                confidence: None,
            },
        );
    }
    HeaderMapping {
        fields,
        warnings: Vec::new(),
    }
}
