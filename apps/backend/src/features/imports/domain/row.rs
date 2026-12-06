use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

use super::batch::DatasetKind;
use super::error::ImportError;
use super::parsing::{MAX_NOTE_CHARS, normalize_whitespace, parse_date};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Transaction,
    Investment,
}

impl RowKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Transaction => "transaction",
            Self::Investment => "investment",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "transaction" => Some(Self::Transaction),
            "investment" => Some(Self::Investment),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportRowStatus {
    New,
    Duplicate,
    Invalid,
    Imported,
    Rejected,
    Skipped,
}

impl ImportRowStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Duplicate => "duplicate",
            Self::Invalid => "invalid",
            Self::Imported => "imported",
            Self::Rejected => "rejected",
            Self::Skipped => "skipped",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "new" => Some(Self::New),
            "duplicate" => Some(Self::Duplicate),
            "invalid" => Some(Self::Invalid),
            "imported" => Some(Self::Imported),
            "rejected" => Some(Self::Rejected),
            "skipped" => Some(Self::Skipped),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    Income,
    Expense,
    Transfer,
}

impl TransactionKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
            Self::Transfer => "transfer",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvestmentKind {
    Buy,
    Sell,
    Transfer,
    Bonus,
    Yield,
    Adjustment,
    ConversionIn,
    ConversionOut,
}

impl InvestmentKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
            Self::Transfer => "transfer",
            Self::Bonus => "bonus",
            Self::Yield => "yield",
            Self::Adjustment => "adjustment",
            Self::ConversionIn => "conversion_in",
            Self::ConversionOut => "conversion_out",
        }
    }

    pub const fn is_conversion(self) -> bool {
        matches!(self, Self::ConversionIn | Self::ConversionOut)
    }
}

#[derive(Debug, Clone, Default)]
pub struct TransactionPayload {
    pub date: Option<NaiveDate>,
    pub kind: Option<TransactionKind>,
    pub amount: Option<Money>,
    pub note: Option<String>,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_name: Option<String>,
    pub custodian_to_id: Option<Uuid>,
    pub custodian_to_name: Option<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct InvestmentPayload {
    pub date: Option<NaiveDate>,
    pub asset_id: Option<Uuid>,
    pub asset_symbol: Option<String>,
    pub kind: Option<InvestmentKind>,
    pub quantity: Option<Decimal>,
    pub fiat_amount: Option<Money>,
    pub price_usd: Option<Money>,
    pub fee_usd: Money,
    pub custodian_id: Option<Uuid>,
    pub custodian_name: Option<String>,
    pub custodian_to_id: Option<Uuid>,
    pub custodian_to_name: Option<String>,
    pub conversion_id: Option<Uuid>,
    pub note: Option<String>,
    pub warnings: Vec<String>,
}

impl Default for InvestmentPayload {
    fn default() -> Self {
        Self {
            date: None,
            asset_id: None,
            asset_symbol: None,
            kind: None,
            quantity: None,
            fiat_amount: None,
            price_usd: None,
            fee_usd: Money::zero(Currency::Usd),
            custodian_id: None,
            custodian_name: None,
            custodian_to_id: None,
            custodian_to_name: None,
            conversion_id: None,
            note: None,
            warnings: Vec::new(),
        }
    }
}

impl InvestmentPayload {
    pub fn zero_fee() -> Self {
        Self {
            fee_usd: Money::zero(Currency::Usd),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone)]
pub enum ImportRowPayload {
    Transaction(TransactionPayload),
    Investment(InvestmentPayload),
}

impl ImportRowPayload {
    pub fn kind(&self) -> RowKind {
        match self {
            Self::Transaction(_) => RowKind::Transaction,
            Self::Investment(_) => RowKind::Investment,
        }
    }

    pub fn date(&self) -> Option<NaiveDate> {
        match self {
            Self::Transaction(payload) => payload.date,
            Self::Investment(payload) => payload.date,
        }
    }

    pub fn note(&self) -> Option<&str> {
        match self {
            Self::Transaction(payload) => payload.note.as_deref(),
            Self::Investment(payload) => payload.note.as_deref(),
        }
    }

    pub fn warnings(&self) -> &[String] {
        match self {
            Self::Transaction(payload) => &payload.warnings,
            Self::Investment(payload) => &payload.warnings,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportRow {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub batch_id: Uuid,
    pub row_number: u32,
    pub external_id: String,
    pub payload: ImportRowPayload,
    pub status: ImportRowStatus,
    pub include: bool,
    pub category_id: Option<Uuid>,
    pub error_code: Option<String>,
    pub error_detail: Option<String>,
    pub target_transaction_id: Option<Uuid>,
    pub target_investment_op_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ImportRow {
    pub fn kind(&self) -> RowKind {
        self.payload.kind()
    }

    pub fn validate(&self) -> Result<(), ImportError> {
        if self.external_id.is_empty()
            || self.external_id.len() > 255
            || !self.external_id.is_ascii()
        {
            return Err(ImportError::Validation(
                "external_id must be non-empty ASCII and at most 255 characters".into(),
            ));
        }
        if self.include
            && !matches!(
                self.status,
                ImportRowStatus::New | ImportRowStatus::Duplicate
            )
        {
            return Err(ImportError::InvalidRow(
                "only new or duplicate rows can be included".into(),
            ));
        }
        if self.category_id.is_some() && self.kind() != RowKind::Transaction {
            return Err(ImportError::InvalidRow(
                "category is only valid on transaction rows".into(),
            ));
        }
        Ok(())
    }

    pub fn is_counted_imported(&self) -> bool {
        self.status == ImportRowStatus::Imported
    }

    pub fn is_counted_duplicate(&self) -> bool {
        self.status == ImportRowStatus::Duplicate
            || (self.status == ImportRowStatus::Skipped
                && self.error_code.as_deref() == Some("duplicate_external_id"))
    }

    pub fn is_counted_rejected(&self) -> bool {
        matches!(
            self.status,
            ImportRowStatus::Invalid | ImportRowStatus::Rejected
        )
    }

    pub fn is_editable(&self) -> bool {
        matches!(
            self.status,
            ImportRowStatus::New | ImportRowStatus::Duplicate | ImportRowStatus::Invalid
        )
    }

    pub fn set_issue(&mut self, code: &str, detail: impl Into<String>) {
        self.error_code = Some(code.to_string());
        let detail = detail.into();
        self.error_detail = Some(truncate_chars(&detail, 500));
    }

    pub fn clear_issue(&mut self) {
        self.error_code = None;
        self.error_detail = None;
    }
}

fn truncate_chars(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

/// Marks a row duplicate when the stable id is already in the target table or
/// was already seen earlier in the same batch.
pub fn classify_external_id(
    external_id: &str,
    existing: &HashSet<String>,
    seen: &mut HashSet<String>,
) -> ImportRowStatus {
    if existing.contains(external_id) || !seen.insert(external_id.to_string()) {
        ImportRowStatus::Duplicate
    } else {
        ImportRowStatus::New
    }
}

/// `import:v1:` + sha256(base + occurrence). Excludes row number, category,
/// filename, batch id and timestamps so preview edits never break idempotency.
pub fn stable_external_id(base: &str, occurrence: u32) -> String {
    let mut hasher = Sha256::new();
    hasher.update(base.as_bytes());
    hasher.update(b"|");
    hasher.update(occurrence.to_string().as_bytes());
    format!("import:v1:{}", hex::encode(hasher.finalize()))
}

pub fn transaction_base(source_kind: &str, fields: &TransactionPayload) -> String {
    let date = fields
        .date
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let kind = fields.kind.map(TransactionKind::as_str).unwrap_or_default();
    let amount = fields
        .amount
        .as_ref()
        .map(|money| money.amount.normalize().to_string())
        .unwrap_or_default();
    let note = fields
        .note
        .as_deref()
        .map(normalize_whitespace)
        .map(|note| note.to_ascii_lowercase())
        .unwrap_or_default();
    let custodian = fields
        .custodian_name
        .as_deref()
        .map(normalize_whitespace)
        .map(|name| name.to_ascii_lowercase())
        .unwrap_or_default();
    let custodian_to = fields
        .custodian_to_name
        .as_deref()
        .map(normalize_whitespace)
        .map(|name| name.to_ascii_lowercase())
        .unwrap_or_default();
    [
        source_kind,
        DatasetKind::Transactions.as_str(),
        &date,
        kind,
        &amount,
        &note,
        &custodian,
        &custodian_to,
    ]
    .join("|")
}

pub fn investment_base(source_kind: &str, fields: &InvestmentPayload) -> String {
    let date = fields
        .date
        .map(|date| date.format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let kind = fields.kind.map(InvestmentKind::as_str).unwrap_or_default();
    let quantity = fields
        .quantity
        .map(|quantity| quantity.normalize().to_string())
        .unwrap_or_default();
    let fiat = fields
        .fiat_amount
        .as_ref()
        .map(|money| money.amount.normalize().to_string())
        .unwrap_or_default();
    let price = fields
        .price_usd
        .as_ref()
        .map(|money| money.amount.normalize().to_string())
        .unwrap_or_default();
    let fee = fields.fee_usd.amount.normalize().to_string();
    let asset = fields
        .asset_symbol
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase();
    let custodian = fields
        .custodian_name
        .as_deref()
        .map(|name| name.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let custodian_to = fields
        .custodian_to_name
        .as_deref()
        .map(|name| name.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let note = fields
        .note
        .as_deref()
        .map(normalize_whitespace)
        .map(|note| note.to_ascii_lowercase())
        .unwrap_or_default();
    [
        source_kind,
        DatasetKind::Investments.as_str(),
        &date,
        kind,
        &quantity,
        &fiat,
        &price,
        &fee,
        &asset,
        &custodian,
        &custodian_to,
        &note,
    ]
    .join("|")
}

pub fn validate_note_length(note: &str) -> Result<(), ImportError> {
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(ImportError::InvalidRow(format!(
            "note exceeds {MAX_NOTE_CHARS} characters"
        )));
    }
    Ok(())
}

pub fn ensure_date_warning(payload: &mut ImportRowPayload, ambiguous: bool) {
    if ambiguous {
        let warnings = match payload {
            ImportRowPayload::Transaction(fields) => &mut fields.warnings,
            ImportRowPayload::Investment(fields) => &mut fields.warnings,
        };
        if !warnings.iter().any(|warning| warning == "ambiguous_date") {
            warnings.push("ambiguous_date".to_string());
        }
    }
}

pub fn parse_row_date(raw: &str, month_first: bool) -> Result<(NaiveDate, bool), ImportError> {
    parse_date(raw, month_first)
        .map(|parsed| (parsed.date, parsed.ambiguous))
        .map_err(|_| ImportError::Parse {
            code: "invalid_date",
            detail: format!("invalid date: {}", raw.trim()),
        })
}
