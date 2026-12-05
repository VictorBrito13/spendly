use rust_decimal::Decimal;

use crate::features::imports::application::ports::RowExtractor;
use crate::features::imports::domain::{
    CellGrid, CellRow, DatasetKind, ExtractedRow, HeaderMapping, ImportRowPayload,
    ImportSourceKind, InvestmentKind, InvestmentPayload, NumberIssue, NumberKind, RowIssue,
    TransactionKind, TransactionPayload, normalize_name, normalize_note, parse_date, parse_number,
    parse_optional_number, parse_transfer_origin, validate_note_length,
};
use crate::shared::domain::money::{Currency, Money};

pub struct DeterministicRowExtractor;

impl RowExtractor for DeterministicRowExtractor {
    fn extract(
        &self,
        dataset: DatasetKind,
        source_kind: ImportSourceKind,
        grid: &CellGrid,
        mapping: &HeaderMapping,
    ) -> Vec<ExtractedRow> {
        let mut rows: Vec<ExtractedRow> = grid
            .rows
            .iter()
            .map(|row| match dataset {
                DatasetKind::Transactions => extract_transaction(row, source_kind, mapping),
                DatasetKind::Investments => extract_investment(row, source_kind, mapping),
            })
            .collect();
        if dataset == DatasetKind::Investments {
            infer_conversion_pairs(&mut rows);
        }
        rows
    }
}

/// The sheet marks only one side of a conversion (the other is a plain buy or
/// sell with an empty note). If a date contains a conversion-marked row, the
/// matching opposite operation on that date is imported as the other side.
fn infer_conversion_pairs(rows: &mut [ExtractedRow]) {
    use std::collections::HashMap;
    let mut by_date: HashMap<chrono::NaiveDate, Vec<usize>> = HashMap::new();
    for (index, row) in rows.iter().enumerate() {
        if let ImportRowPayload::Investment(fields) = &row.payload
            && let Some(date) = fields.date
            && fields.kind.is_some()
        {
            by_date.entry(date).or_default().push(index);
        }
    }
    for indexes in by_date.values() {
        let has_conversion = indexes.iter().any(|index| match &rows[*index].payload {
            ImportRowPayload::Investment(fields) => {
                fields.kind.is_some_and(InvestmentKind::is_conversion)
            }
            ImportRowPayload::Transaction(_) => false,
        });
        if !has_conversion {
            continue;
        }
        let has_out = indexes.iter().any(|index| {
            matches!(
                &rows[*index].payload,
                ImportRowPayload::Investment(fields)
                    if fields.kind == Some(InvestmentKind::ConversionOut)
            )
        });
        let has_in = indexes.iter().any(|index| {
            matches!(
                &rows[*index].payload,
                ImportRowPayload::Investment(fields)
                    if fields.kind == Some(InvestmentKind::ConversionIn)
            )
        });
        for index in indexes {
            if let ImportRowPayload::Investment(fields) = &mut rows[*index].payload {
                match fields.kind {
                    Some(InvestmentKind::Buy) if has_out => {
                        fields.kind = Some(InvestmentKind::ConversionIn);
                    }
                    Some(InvestmentKind::Sell) if has_in => {
                        fields.kind = Some(InvestmentKind::ConversionOut);
                    }
                    _ => {}
                }
            }
        }
    }
}

fn extract_transaction(
    row: &CellRow,
    source_kind: ImportSourceKind,
    mapping: &HeaderMapping,
) -> ExtractedRow {
    let mut payload = TransactionPayload::default();
    let mut warnings = Vec::new();
    let mut issue = None;
    if row.too_long {
        set_issue(
            &mut issue,
            RowIssue::new("row_too_long", "row has more than 64 columns"),
        );
    }
    let missing = mapping.missing_required(DatasetKind::Transactions);
    if !missing.is_empty() {
        set_issue(
            &mut issue,
            RowIssue::new(
                "missing_mapping",
                format!(
                    "required fields are not mapped: {}",
                    missing
                        .iter()
                        .map(|field| field.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        );
    }

    let date_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Date,
    );
    match parse_date(date_raw, source_kind.month_first_dates()) {
        Ok(parsed) => {
            payload.date = Some(parsed.date);
            if parsed.ambiguous {
                warnings.push(RowIssue::new(
                    "ambiguous_date",
                    "the date is ambiguous between day-first and month-first",
                ));
            }
        }
        Err(_) => set_issue(
            &mut issue,
            RowIssue::new("invalid_date", format!("invalid date: {}", date_raw.trim())),
        ),
    }

    let income = parse_money_field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::IncomeAmount,
        &mut issue,
    );
    let expense = parse_money_field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::ExpenseAmount,
        &mut issue,
    );
    let income = income.filter(|amount| !amount.is_zero());
    let expense = expense.filter(|amount| !amount.is_zero());
    if income.is_some() && expense.is_some() {
        set_issue(
            &mut issue,
            RowIssue::new(
                "ambiguous_amount",
                "both income and expense amounts are present",
            ),
        );
    }

    let type_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::TransactionType,
    )
    .trim()
    .to_string();
    let explicit_kind = if type_raw.is_empty() {
        None
    } else {
        match parse_transaction_kind(&type_raw) {
            Some(kind) => Some(kind),
            None => {
                set_issue(
                    &mut issue,
                    RowIssue::new(
                        "unsupported_type",
                        format!("unsupported transaction type: {type_raw}"),
                    ),
                );
                None
            }
        }
    };

    let amount = match explicit_kind {
        Some(TransactionKind::Transfer) => income.or(expense),
        Some(TransactionKind::Income) => income,
        Some(TransactionKind::Expense) => expense,
        None => income.or(expense),
    };
    let kind = explicit_kind.or_else(|| {
        if income.is_some() {
            Some(TransactionKind::Income)
        } else if expense.is_some() {
            Some(TransactionKind::Expense)
        } else {
            None
        }
    });

    payload.kind = kind;
    payload.amount = amount.map(|amount| Money::new(amount.abs(), Currency::Mxn));
    if kind.is_none() || payload.amount.is_none() {
        set_issue(
            &mut issue,
            RowIssue::new("invalid_row", "transaction has no amount"),
        );
    }

    let note = normalize_note(field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Note,
    ));
    if let Some(note) = &note
        && let Err(error) = validate_note_length(note)
    {
        set_issue(&mut issue, RowIssue::new("invalid_row", error.to_string()));
    }
    payload.note = note;

    let category = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Category,
    )
    .trim();
    if !category.is_empty() {
        payload.category_name = Some(category.to_string());
    }

    let custodian = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Custodian,
    )
    .trim();
    if kind == Some(TransactionKind::Transfer) {
        let from = field(
            row,
            mapping,
            crate::features::imports::domain::CanonicalField::TransferFrom,
        )
        .trim();
        let to = field(
            row,
            mapping,
            crate::features::imports::domain::CanonicalField::TransferTo,
        )
        .trim();
        if from.is_empty() {
            set_issue(
                &mut issue,
                RowIssue::new(
                    "missing_transfer_origin",
                    "transfer is missing its origin custodian",
                ),
            );
        } else if to.is_empty() || normalize_custodian_name(from) == normalize_custodian_name(to) {
            set_issue(
                &mut issue,
                RowIssue::new(
                    "invalid_transfer",
                    "transfer origin and destination must differ",
                ),
            );
        }
        payload.custodian_name = (!from.is_empty()).then(|| from.to_string());
        payload.custodian_to_name = (!to.is_empty()).then(|| to.to_string());
    } else if !custodian.is_empty() {
        payload.custodian_name = Some(custodian.to_string());
    }

    ExtractedRow {
        row_number: row.row_number,
        payload: ImportRowPayload::Transaction(payload),
        issue,
        warnings,
    }
}

fn extract_investment(
    row: &CellRow,
    source_kind: ImportSourceKind,
    mapping: &HeaderMapping,
) -> ExtractedRow {
    let mut payload = InvestmentPayload::zero_fee();
    let mut warnings = Vec::new();
    let mut issue = None;
    if row.too_long {
        set_issue(
            &mut issue,
            RowIssue::new("row_too_long", "row has more than 64 columns"),
        );
    }
    let missing = mapping.missing_required(DatasetKind::Investments);
    if !missing.is_empty() {
        set_issue(
            &mut issue,
            RowIssue::new(
                "missing_mapping",
                format!(
                    "required fields are not mapped: {}",
                    missing
                        .iter()
                        .map(|field| field.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ),
        );
    }

    let date_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Date,
    );
    match parse_date(date_raw, source_kind.month_first_dates()) {
        Ok(parsed) => {
            payload.date = Some(parsed.date);
            if parsed.ambiguous {
                warnings.push(RowIssue::new(
                    "ambiguous_date",
                    "the date is ambiguous between day-first and month-first",
                ));
            }
        }
        Err(_) => set_issue(
            &mut issue,
            RowIssue::new("invalid_date", format!("invalid date: {}", date_raw.trim())),
        ),
    }

    let asset_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Asset,
    )
    .trim()
    .to_ascii_uppercase();
    if asset_raw.is_empty() {
        set_issue(
            &mut issue,
            RowIssue::new("invalid_row", "investment has no asset symbol"),
        );
    } else {
        payload.asset_symbol = Some(asset_raw);
    }

    let raw_type = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::OpType,
    )
    .trim()
    .to_string();
    let note = normalize_note(field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Note,
    ));
    let conversion_by_note = note
        .as_deref()
        .map(normalize_name)
        .is_some_and(|note| note.contains("conversion") || note.contains("convert"));
    let conversion_by_type = {
        let normalized = normalize_name(&raw_type);
        normalized.contains("conversion")
            || normalized.contains("convert")
            || normalized.contains("swap")
    };
    let conversion_requested = conversion_by_note || conversion_by_type;
    let mut kind = if raw_type.is_empty() {
        None
    } else {
        match parse_investment_kind(&raw_type) {
            Some(kind) => Some(kind),
            None => {
                set_issue(
                    &mut issue,
                    RowIssue::new(
                        "unsupported_type",
                        format!("unsupported investment type: {raw_type}"),
                    ),
                );
                None
            }
        }
    };
    if conversion_requested {
        kind = match kind {
            Some(InvestmentKind::Buy) => Some(InvestmentKind::ConversionIn),
            Some(InvestmentKind::Sell) => Some(InvestmentKind::ConversionOut),
            Some(kind) => Some(kind),
            None => Some(InvestmentKind::ConversionIn),
        };
    }

    let quantity_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Quantity,
    );
    let parsed_quantity = parse_optional_number(quantity_raw, NumberKind::QuantityOrPrice);
    let mut quantity = None;
    match parsed_quantity {
        Ok(Some(value)) => {
            let is_adjustment = kind == Some(InvestmentKind::Adjustment);
            if is_adjustment {
                if value.is_zero() {
                    set_issue(
                        &mut issue,
                        RowIssue::new("invalid_row", "adjustment quantity cannot be zero"),
                    );
                }
                quantity = Some(value);
            } else {
                if value.is_zero() {
                    set_issue(
                        &mut issue,
                        RowIssue::new("invalid_row", "quantity must be greater than zero"),
                    );
                }
                quantity = Some(value.abs());
                if kind == Some(InvestmentKind::ConversionIn) && value.is_sign_negative() {
                    kind = Some(InvestmentKind::ConversionOut);
                }
            }
        }
        Ok(None) => set_issue(
            &mut issue,
            RowIssue::new("invalid_row", "investment has no quantity"),
        ),
        Err(error) => set_issue(
            &mut issue,
            RowIssue::new(error.code(), number_detail(error)),
        ),
    }
    payload.quantity = quantity;
    payload.kind = kind;

    let fiat_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::FiatAmount,
    );
    match parse_optional_number(fiat_raw, NumberKind::QuantityOrPrice) {
        Ok(Some(value)) => {
            if value.is_sign_negative() && kind == Some(InvestmentKind::Buy) {
                set_issue(
                    &mut issue,
                    RowIssue::new("negative_amount", "buy fiat amount cannot be negative"),
                );
            }
            payload.fiat_amount = Some(Money::new(value.abs(), Currency::Mxn));
        }
        Ok(None) => {}
        Err(error) => set_issue(
            &mut issue,
            RowIssue::new(error.code(), number_detail(error)),
        ),
    }

    let price_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::PriceUsd,
    );
    match parse_optional_number(price_raw, NumberKind::QuantityOrPrice) {
        Ok(Some(value)) if value.is_sign_negative() => set_issue(
            &mut issue,
            RowIssue::new("invalid_number", "price cannot be negative"),
        ),
        Ok(Some(value)) => payload.price_usd = Some(Money::new(value, Currency::Usd)),
        Ok(None) => {}
        Err(error) => set_issue(
            &mut issue,
            RowIssue::new(error.code(), number_detail(error)),
        ),
    }

    let fee_raw = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::FeeUsd,
    )
    .trim();
    if !fee_raw.is_empty() && fee_raw != "-" {
        match parse_number(fee_raw, NumberKind::QuantityOrPrice) {
            Ok(value) if value.is_sign_negative() => set_issue(
                &mut issue,
                RowIssue::new("negative_amount", "fee cannot be negative"),
            ),
            Ok(value) => payload.fee_usd = Money::new(value, Currency::Usd),
            Err(error) => {
                set_issue(
                    &mut issue,
                    RowIssue::new(error.code(), number_detail(error)),
                );
            }
        }
    }

    let custodian = field(
        row,
        mapping,
        crate::features::imports::domain::CanonicalField::Custodian,
    )
    .trim()
    .to_string();

    if kind == Some(InvestmentKind::Transfer) {
        let mapped_origin = field(
            row,
            mapping,
            crate::features::imports::domain::CanonicalField::TransferFrom,
        )
        .trim();
        let origin = if mapped_origin.is_empty() {
            note.as_deref().and_then(parse_transfer_origin)
        } else {
            Some(mapped_origin.to_string())
        };
        match origin {
            Some(origin) if !origin.trim().is_empty() => {
                if custodian.is_empty()
                    || normalize_custodian_name(&origin) == normalize_custodian_name(&custodian)
                {
                    set_issue(
                        &mut issue,
                        RowIssue::new(
                            "invalid_transfer",
                            "transfer origin and destination must differ",
                        ),
                    );
                }
                payload.custodian_name = Some(origin);
                payload.custodian_to_name = (!custodian.is_empty()).then(|| custodian.clone());
            }
            _ => set_issue(
                &mut issue,
                RowIssue::new(
                    "missing_transfer_origin",
                    "transfer is missing `Origen:` in its note",
                ),
            ),
        }
        payload.fiat_amount = None;
        payload.price_usd = None;
    } else if !custodian.is_empty() {
        payload.custodian_name = Some(custodian);
    }

    let mut note_value = note;
    if kind == Some(InvestmentKind::Adjustment)
        && note_value.as_deref().unwrap_or_default().trim().is_empty()
    {
        if raw_type.is_empty() {
            set_issue(
                &mut issue,
                RowIssue::new(
                    "missing_adjustment_reason",
                    "adjustment requires a reason in the note",
                ),
            );
        } else {
            note_value = Some(raw_type.clone());
        }
    }
    if let Some(note) = &note_value
        && let Err(error) = validate_note_length(note)
    {
        set_issue(&mut issue, RowIssue::new("invalid_row", error.to_string()));
    }
    payload.note = note_value;

    ExtractedRow {
        row_number: row.row_number,
        payload: ImportRowPayload::Investment(payload),
        issue,
        warnings,
    }
}

fn field<'a>(
    row: &'a CellRow,
    mapping: &HeaderMapping,
    field: crate::features::imports::domain::CanonicalField,
) -> &'a str {
    mapping
        .column_index(field)
        .and_then(|index| row.cells.get(index))
        .map(String::as_str)
        .unwrap_or_default()
}

fn parse_money_field(
    row: &CellRow,
    mapping: &HeaderMapping,
    field: crate::features::imports::domain::CanonicalField,
    issue: &mut Option<RowIssue>,
) -> Option<Decimal> {
    let raw = self::field(row, mapping, field);
    match parse_optional_number(raw, NumberKind::Money) {
        Ok(Some(value)) if value.is_sign_negative() => {
            set_issue(
                issue,
                RowIssue::new("negative_amount", "amount cannot be negative"),
            );
            Some(value.abs())
        }
        Ok(value) => value,
        Err(error) => {
            set_issue(issue, RowIssue::new(error.code(), number_detail(error)));
            None
        }
    }
}

fn number_detail(error: NumberIssue) -> String {
    match error {
        NumberIssue::Invalid => "the value is not a valid decimal".into(),
        NumberIssue::Ambiguous => "the decimal separator is ambiguous".into(),
        NumberIssue::Scale => "the value has too many decimal places".into(),
        NumberIssue::Negative => "the value cannot be negative".into(),
    }
}

fn parse_transaction_kind(raw: &str) -> Option<TransactionKind> {
    match normalize_name(raw).as_str() {
        "income" | "ingreso" | "deposit" | "deposito" | "abono" => Some(TransactionKind::Income),
        "expense" | "gasto" | "withdrawal" | "retiro" | "cargo" => Some(TransactionKind::Expense),
        "transfer" | "transferencia" | "traspaso" => Some(TransactionKind::Transfer),
        _ => None,
    }
}

fn parse_investment_kind(raw: &str) -> Option<InvestmentKind> {
    let normalized = normalize_name(raw);
    let normalized = normalized.as_str();
    if normalized.contains("conversion")
        || normalized.contains("convert")
        || normalized.contains("swap")
    {
        if normalized.contains("out") || normalized.contains("venta") || normalized.contains("sell")
        {
            return Some(InvestmentKind::ConversionOut);
        }
        return Some(InvestmentKind::ConversionIn);
    }
    match normalized {
        "compra" | "buy" | "purchase" => Some(InvestmentKind::Buy),
        "venta" | "sell" | "sale" => Some(InvestmentKind::Sell),
        "transferencia" | "transfer" | "traspaso" => Some(InvestmentKind::Transfer),
        "bonus" | "bono" | "bonificacion" => Some(InvestmentKind::Bonus),
        "rendimiento" | "yield" | "interes" | "intereses" | "stake" => Some(InvestmentKind::Yield),
        "ajuste" | "ajustedecuenta" | "ajustedecuentas" | "adjustment" => {
            Some(InvestmentKind::Adjustment)
        }
        _ => None,
    }
}

fn normalize_custodian_name(value: &str) -> String {
    normalize_name(value)
        .replace("wallet", "")
        .replace("nvio", "")
}

fn set_issue(slot: &mut Option<RowIssue>, issue: RowIssue) {
    if slot.is_none() {
        *slot = Some(issue);
    }
}
