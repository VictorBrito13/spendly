use std::str::FromStr;

use chrono::{Days, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

use super::error::CaptureError;

pub const MAX_MERCHANT_CHARS: usize = 120;
pub const MAX_NOTE_CHARS: usize = 1000;
pub const MAX_DRAFTS_PER_EXTRACTION: usize = 20;
pub const MAX_ITEMS_PER_COMMIT: usize = 20;
pub const ALLOWED_MIME_TYPES: [&str; 3] = ["image/jpeg", "image/png", "image/webp"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Confidence {
    pub amount: u8,
    pub date: u8,
    pub merchant: u8,
}

impl Confidence {
    fn from_model(value: Option<&Value>, fallback: u8) -> u8 {
        value
            .and_then(Value::as_u64)
            .map(|raw| raw.min(100) as u8)
            .unwrap_or(fallback)
    }

    pub fn from_raw(raw: &RawConfidence) -> Self {
        Self {
            amount: Self::from_model(raw.amount.as_ref(), 50),
            date: Self::from_model(raw.date.as_ref(), 50),
            merchant: Self::from_model(raw.merchant.as_ref(), 50),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftIssue {
    MissingAmount,
    InvalidAmount,
    MissingDate,
    InvalidDate,
    FutureDate,
    MerchantTooLong,
    NoteTooLong,
}

impl DraftIssue {
    pub const fn code(self) -> &'static str {
        match self {
            Self::MissingAmount => "missing_amount",
            Self::InvalidAmount => "invalid_amount",
            Self::MissingDate => "missing_date",
            Self::InvalidDate => "invalid_date",
            Self::FutureDate => "future_date",
            Self::MerchantTooLong => "merchant_too_long",
            Self::NoteTooLong => "note_too_long",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftKind {
    Expense,
    Income,
}

impl DraftKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Expense => "expense",
            Self::Income => "income",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "expense" | "gasto" => Some(Self::Expense),
            "income" | "ingreso" => Some(Self::Income),
            _ => None,
        }
    }
}

/// A normalized extraction draft. Stored in the metadata-only extraction log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedDraft {
    pub kind: DraftKind,
    pub amount: Option<Money>,
    pub date: Option<NaiveDate>,
    pub merchant: Option<String>,
    pub note: Option<String>,
    pub category_name: Option<String>,
    pub category_id: Option<Uuid>,
    pub confidence: Confidence,
    pub issues: Vec<DraftIssue>,
}

impl ExtractedDraft {
    pub fn needs_review(&self) -> bool {
        self.amount.is_none()
            || self.date.is_none()
            || !self.issues.is_empty()
            || self.confidence.amount < 60
            || self.confidence.date < 60
    }
}

/// What the model returns for a single transaction, unvalidated.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawConfidence {
    pub amount: Option<Value>,
    pub date: Option<Value>,
    pub merchant: Option<Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawDraft {
    #[serde(rename = "type", default)]
    pub transaction_type: Option<String>,
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub date: Option<String>,
    pub merchant: Option<String>,
    pub note: Option<String>,
    pub category: Option<String>,
    #[serde(default)]
    pub confidence: RawConfidence,
}

/// The user-confirmed draft that becomes a transaction.
#[derive(Debug, Clone)]
pub struct ConfirmDraft {
    pub kind: DraftKind,
    pub amount: Money,
    pub date: NaiveDate,
    pub merchant: Option<String>,
    pub note: Option<String>,
    pub category_id: Option<Uuid>,
}

impl ConfirmDraft {
    pub fn validate(&self, today: NaiveDate) -> Result<(), CaptureError> {
        if self.amount.amount <= Decimal::ZERO {
            return Err(CaptureError::Validation(
                "amount must be greater than zero".into(),
            ));
        }
        if self.amount.currency != Currency::Mxn {
            return Err(CaptureError::Validation(
                "only MXN is supported in this version".into(),
            ));
        }
        if self.amount.amount.scale() > 2 {
            return Err(CaptureError::Validation(
                "MXN amounts support at most 2 decimal places".into(),
            ));
        }
        let upper_bound = today.checked_add_days(Days::new(1)).unwrap_or(today);
        if self.date > upper_bound {
            return Err(CaptureError::Validation(
                "date cannot be in the future".into(),
            ));
        }
        if let Some(merchant) = &self.merchant {
            if merchant.chars().count() > MAX_MERCHANT_CHARS {
                return Err(CaptureError::Validation(format!(
                    "merchant must be at most {MAX_MERCHANT_CHARS} characters"
                )));
            }
        }
        if let Some(note) = &self.note {
            if note.chars().count() > MAX_NOTE_CHARS {
                return Err(CaptureError::Validation(format!(
                    "note must be at most {MAX_NOTE_CHARS} characters"
                )));
            }
        }
        Ok(())
    }
}

pub fn normalize_drafts(raw: Vec<RawDraft>, today: NaiveDate) -> Vec<ExtractedDraft> {
    raw.into_iter()
        .take(MAX_DRAFTS_PER_EXTRACTION)
        .map(|raw| normalize_draft(raw, today))
        .collect()
}

fn normalize_draft(raw: RawDraft, today: NaiveDate) -> ExtractedDraft {
    let mut issues = Vec::new();

    let amount = match raw.amount.as_deref() {
        None => {
            issues.push(DraftIssue::MissingAmount);
            None
        }
        Some(value) => match parse_amount(value) {
            Some(amount) if amount > Decimal::ZERO => Some(Money::new(amount, Currency::Mxn)),
            Some(_) => {
                issues.push(DraftIssue::InvalidAmount);
                None
            }
            None => {
                issues.push(DraftIssue::InvalidAmount);
                None
            }
        },
    };

    let date = match raw.date.as_deref() {
        None => {
            issues.push(DraftIssue::MissingDate);
            None
        }
        Some(value) => match parse_date(value) {
            Some(date) => {
                let upper_bound = today.checked_add_days(Days::new(1)).unwrap_or(today);
                if date > upper_bound {
                    issues.push(DraftIssue::FutureDate);
                }
                Some(date)
            }
            None => {
                issues.push(DraftIssue::InvalidDate);
                None
            }
        },
    };

    let (merchant, merchant_too_long) = trim_optional(raw.merchant, MAX_MERCHANT_CHARS);
    if merchant_too_long {
        issues.push(DraftIssue::MerchantTooLong);
    }
    let (note, note_too_long) = trim_optional(raw.note, MAX_NOTE_CHARS);
    if note_too_long {
        issues.push(DraftIssue::NoteTooLong);
    }

    let category_name = raw
        .category
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    let kind = raw
        .transaction_type
        .as_deref()
        .and_then(DraftKind::parse)
        .unwrap_or(DraftKind::Expense);

    ExtractedDraft {
        kind,
        amount,
        date,
        merchant,
        note,
        category_name,
        category_id: None,
        confidence: Confidence::from_raw(&raw.confidence),
        issues,
    }
}

fn trim_optional(raw: Option<String>, max: usize) -> (Option<String>, bool) {
    let Some(raw) = raw else {
        return (None, false);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (None, false);
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() > max {
        let truncated: String = chars.into_iter().take(max).collect();
        (Some(truncated), true)
    } else {
        (Some(trimmed.to_string()), false)
    }
}

/// Parses a decimal amount, tolerating currency symbols, spaces and thousands
/// separators that appear in banking screenshots. Never uses floats.
pub fn parse_amount(raw: &str) -> Option<Decimal> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    Decimal::from_str(&cleaned).ok()
}

pub fn parse_date(raw: &str) -> Option<NaiveDate> {
    let raw = raw.trim();
    NaiveDate::parse_from_str(raw, "%Y-%m-%d")
        .ok()
        .or_else(|| NaiveDate::parse_from_str(raw, "%d/%m/%Y").ok())
        .or_else(|| NaiveDate::parse_from_str(raw, "%m/%d/%Y").ok())
}
