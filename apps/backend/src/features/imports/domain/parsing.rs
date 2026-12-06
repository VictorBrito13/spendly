use std::str::FromStr;

use chrono::{Duration, NaiveDate};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use super::row::ImportRowPayload;

pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_DATA_ROWS: usize = 20_000;
pub const MAX_COLUMNS: usize = 64;
pub const MAX_NOTE_CHARS: usize = 1_000;
pub const MAX_SERIAL_DATE: i64 = 2_958_465;

/// One physical CSV record, bounded to `MAX_COLUMNS`.
#[derive(Debug, Clone)]
pub struct CellRow {
    pub row_number: u32,
    pub cells: Vec<String>,
    pub too_long: bool,
}

/// The bounded staged grid: detected header row plus data rows.
#[derive(Debug, Clone)]
pub struct CellGrid {
    pub header_row: u32,
    pub headers: Vec<String>,
    pub rows: Vec<CellRow>,
}

impl CellGrid {
    /// Staged cells include the header record so mapping corrections can
    /// re-resolve column names from storage.
    pub fn staged_cells(&self) -> Vec<StagedCell> {
        let mut cells = Vec::with_capacity(self.rows.len() + 1);
        cells.push(StagedCell {
            row_number: self.header_row,
            cells: self.headers.clone(),
        });
        cells.extend(self.rows.iter().map(|row| StagedCell {
            row_number: row.row_number,
            cells: row.cells.clone(),
        }));
        cells
    }

    pub fn from_staged(header_row: u32, mut cells: Vec<StagedCell>) -> Option<Self> {
        cells.sort_by_key(|cell| cell.row_number);
        let header_index = cells
            .iter()
            .position(|cell| cell.row_number == header_row)?;
        let headers = cells.remove(header_index).cells;
        Some(Self {
            header_row,
            headers,
            rows: cells
                .into_iter()
                .filter(|cell| cell.row_number > header_row)
                .map(|cell| CellRow {
                    row_number: cell.row_number,
                    too_long: false,
                    cells: cell.cells,
                })
                .collect(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct StagedCell {
    pub row_number: u32,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RowIssue {
    pub code: &'static str,
    pub detail: String,
}

impl RowIssue {
    pub fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExtractedRow {
    pub row_number: u32,
    pub payload: ImportRowPayload,
    pub issue: Option<RowIssue>,
    pub warnings: Vec<RowIssue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberKind {
    Money,
    QuantityOrPrice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberIssue {
    Invalid,
    Ambiguous,
    Scale,
    Negative,
}

impl NumberIssue {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_number",
            Self::Ambiguous => "ambiguous_number",
            Self::Scale => "amount_scale",
            Self::Negative => "negative_amount",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedDate {
    pub date: NaiveDate,
    pub ambiguous: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateIssue {
    Invalid,
}

/// Parses the workbook/source CSV date forms without ever using floats:
/// ISO `YYYY-MM-DD`, Excel serials, `m/d/yyyy`, `dd/MM/yyyy` and `d/m/yyyy`.
pub fn parse_date(raw: &str, prefer_month_first: bool) -> Result<ParsedDate, DateIssue> {
    let value = raw.trim().trim_matches('"').trim();
    if value.is_empty() {
        return Err(DateIssue::Invalid);
    }

    if let Some(serial) = parse_serial(value) {
        return serial_date(serial).map(|date| ParsedDate {
            date,
            ambiguous: false,
        });
    }

    if value.len() >= 10 {
        let iso = value.get(0..10).unwrap_or(value);
        if let Ok(date) = NaiveDate::parse_from_str(iso, "%Y-%m-%d")
            && iso.as_bytes().get(4) == Some(&b'-')
            && iso.as_bytes().get(7) == Some(&b'-')
        {
            return Ok(ParsedDate {
                date,
                ambiguous: false,
            });
        }
    }

    let separator = if value.contains('/') {
        '/'
    } else if value.contains('-') {
        '-'
    } else {
        return Err(DateIssue::Invalid);
    };
    let parts: Vec<&str> = value.split(separator).collect();
    if parts.len() != 3 {
        return Err(DateIssue::Invalid);
    }

    let first = parts[0].trim();
    let second = parts[1].trim();
    let third = parts[2].trim();
    if first.is_empty() || second.is_empty() || third.is_empty() {
        return Err(DateIssue::Invalid);
    }

    let (year, first, second) = if first.len() == 4 {
        (parse_part(first)?, parse_part(second)?, parse_part(third)?)
    } else {
        let year = parse_part(third)?;
        let year = if third.len() == 2 { 2000 + year } else { year };
        (year, parse_part(first)?, parse_part(second)?)
    };

    if !(1..=9999).contains(&year) {
        return Err(DateIssue::Invalid);
    }

    let (month, day, ambiguous) = if first > 12 {
        (second, first, false)
    } else if second > 12 {
        (first, second, false)
    } else {
        let ambiguous = true;
        if prefer_month_first {
            (first, second, ambiguous)
        } else {
            (second, first, ambiguous)
        }
    };

    let month = u32::try_from(month).map_err(|_| DateIssue::Invalid)?;
    let day = u32::try_from(day).map_err(|_| DateIssue::Invalid)?;
    let year = i32::try_from(year).map_err(|_| DateIssue::Invalid)?;
    let date = NaiveDate::from_ymd_opt(year, month, day).ok_or(DateIssue::Invalid)?;
    Ok(ParsedDate { date, ambiguous })
}

fn parse_part(value: &str) -> Result<i64, DateIssue> {
    i64::from_str(value.trim()).map_err(|_| DateIssue::Invalid)
}

fn parse_serial(value: &str) -> Option<i64> {
    let normalized = value.replace(',', ".");
    let decimal = Decimal::from_str(&normalized).ok()?;
    if decimal.is_sign_negative() {
        return None;
    }
    let serial = decimal.trunc().to_i64()?;
    if (1..=MAX_SERIAL_DATE).contains(&serial) && !value.contains('/') && !value.contains('-') {
        Some(serial)
    } else {
        None
    }
}

fn serial_date(serial: i64) -> Result<NaiveDate, DateIssue> {
    // Excel's 1900 date system. Serial 60 is the fictitious 1900-02-29.
    let epoch = if serial < 60 {
        NaiveDate::from_ymd_opt(1899, 12, 31)
    } else {
        NaiveDate::from_ymd_opt(1899, 12, 30)
    }
    .ok_or(DateIssue::Invalid)?;
    epoch
        .checked_add_signed(Duration::days(serial))
        .ok_or(DateIssue::Invalid)
}

/// Exact decimal parser for money and quantity/price cells.
pub fn parse_number(raw: &str, kind: NumberKind) -> Result<Decimal, NumberIssue> {
    let trimmed = raw.trim().trim_matches('"').trim();
    if trimmed.is_empty() || trimmed == "-" {
        return Err(NumberIssue::Invalid);
    }
    if trimmed.starts_with('=') || trimmed.starts_with('@') || trimmed.starts_with('+') {
        return Err(NumberIssue::Invalid);
    }

    let (inner, parenthesized) = if trimmed.starts_with('(') && trimmed.ends_with(')') {
        (&trimmed[1..trimmed.len() - 1], true)
    } else {
        (trimmed, false)
    };

    let upper = inner.to_ascii_uppercase();
    let stripped = upper.replace("MXN", "").replace("USD", "");
    let mut negative = parenthesized;
    let mut digits = String::new();
    let mut separator_count = 0usize;
    let mut last_separator: Option<char> = None;
    for ch in stripped.chars() {
        match ch {
            '0'..='9' => digits.push(ch),
            '.' | ',' => {
                separator_count += 1;
                last_separator = Some(ch);
                digits.push(ch);
            }
            '-' => {
                if negative || !digits.is_empty() {
                    return Err(NumberIssue::Invalid);
                }
                negative = true;
            }
            '$' | '\'' | '"' | ' ' | '\u{a0}' | '\t' => {}
            _ => return Err(NumberIssue::Invalid),
        }
    }
    if digits.is_empty() {
        return Err(NumberIssue::Invalid);
    }

    let normalized = normalize_separators(&digits, kind, separator_count, last_separator)?;
    let amount = Decimal::from_str_exact(&normalized).map_err(|_| NumberIssue::Invalid)?;
    let max_scale = match kind {
        NumberKind::Money => 2,
        NumberKind::QuantityOrPrice => 8,
    };
    if amount.scale() > max_scale {
        return Err(NumberIssue::Scale);
    }
    let amount = if negative { -amount } else { amount };
    Ok(amount.normalize())
}

fn normalize_separators(
    digits: &str,
    kind: NumberKind,
    separator_count: usize,
    last_separator: Option<char>,
) -> Result<String, NumberIssue> {
    if separator_count == 0 {
        return Ok(digits.to_string());
    }
    let sep = last_separator.ok_or(NumberIssue::Invalid)?;
    let position = digits.rfind(sep).ok_or(NumberIssue::Invalid)?;
    let trailing = digits[position + 1..]
        .chars()
        .filter(char::is_ascii_digit)
        .count();
    if trailing == 0 {
        return Err(NumberIssue::Invalid);
    }

    let dot = digits.find('.').is_some();
    let comma = digits.find(',').is_some();
    if dot && comma {
        let decimal_sep = sep;
        let grouping_sep = if decimal_sep == '.' { ',' } else { '.' };
        let mut output = String::with_capacity(digits.len());
        for ch in digits.chars() {
            if ch == grouping_sep {
                continue;
            }
            output.push(if ch == decimal_sep { '.' } else { ch });
        }
        return Ok(output);
    }

    if separator_count == 1 {
        return match kind {
            NumberKind::Money => {
                if trailing <= 2 {
                    Ok(digits.replace(sep, "."))
                } else if trailing == 3 {
                    Ok(digits.replace(sep, ""))
                } else {
                    Err(NumberIssue::Ambiguous)
                }
            }
            NumberKind::QuantityOrPrice => {
                if trailing <= 8 {
                    Ok(digits.replace(sep, "."))
                } else {
                    Err(NumberIssue::Ambiguous)
                }
            }
        };
    }

    // Repeated single-type separators: valid grouping (`1,234,567`) or an
    // ambiguous value. Quantity/price keeps a decimal when only the last group
    // is short.
    let groups: Vec<&str> = digits.split(sep).collect();
    let grouping = groups.iter().skip(1).all(|group| group.len() == 3)
        && groups.first().is_some_and(|group| !group.is_empty());
    if grouping {
        return Ok(digits.replace(sep, ""));
    }
    if trailing <= 2 {
        let mut output = digits.to_string();
        let position = output.rfind(sep).ok_or(NumberIssue::Invalid)?;
        output.replace_range(position..=position, ".");
        return Ok(output.replace(sep, ""));
    }
    Err(NumberIssue::Ambiguous)
}

pub fn parse_optional_number(raw: &str, kind: NumberKind) -> Result<Option<Decimal>, NumberIssue> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return Ok(None);
    }
    parse_number(trimmed, kind).map(Some)
}

/// Transfers carry their origin in the free-text note: `Origen: Phantom wallet`.
pub fn parse_transfer_origin(note: &str) -> Option<String> {
    for line in note.split(['\n', ';', '|']) {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        for prefix in ["origen:", "from:", "desde:"] {
            if let Some(rest) = lower.strip_prefix(prefix) {
                let origin = trimmed[trimmed.len() - rest.len()..].trim();
                if !origin.is_empty() {
                    return Some(origin.to_string());
                }
            }
        }
    }
    None
}

pub fn normalize_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lowercase, accent-insensitive name/header normalisation.
pub fn normalize_name(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for ch in value.trim().chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            other => other,
        };
        if mapped.is_ascii_alphanumeric() {
            output.push(mapped.to_ascii_lowercase());
        }
    }
    output
}

pub fn normalize_note(value: &str) -> Option<String> {
    let trimmed = normalize_whitespace(value);
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}
