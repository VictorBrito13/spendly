use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

pub const MAX_NOTE_CHARS: usize = 1000;
pub const MAX_EXTERNAL_ID_CHARS: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionType {
    Income,
    Expense,
    Transfer,
}

impl TransactionType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
            Self::Transfer => "transfer",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "income" => Some(Self::Income),
            "expense" => Some(Self::Expense),
            "transfer" => Some(Self::Transfer),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionSource {
    Manual,
    MercadoPago,
    Bitso,
    Onchain,
    Import,
    Capture,
}

impl TransactionSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::MercadoPago => "mercadopago",
            Self::Bitso => "bitso",
            Self::Onchain => "onchain",
            Self::Import => "import",
            Self::Capture => "capture",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "mercadopago" => Some(Self::MercadoPago),
            "bitso" => Some(Self::Bitso),
            "onchain" => Some(Self::Onchain),
            "import" => Some(Self::Import),
            "capture" => Some(Self::Capture),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionStatus {
    Pending,
    Confirmed,
}

impl TransactionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Confirmed => "confirmed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pending" => Some(Self::Pending),
            "confirmed" => Some(Self::Confirmed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Transaction {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub date: NaiveDate,
    pub transaction_type: TransactionType,
    pub money: Money,
    pub category_id: Option<Uuid>,
    pub note: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub source: TransactionSource,
    pub external_id: Option<String>,
    pub status: TransactionStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Transaction {
    pub fn is_transfer(&self) -> bool {
        self.transaction_type == TransactionType::Transfer
    }

    /// Rows created by imports or provider sync are locked against edits of
    /// their identity/values. `capture` rows are user-confirmed and stay editable.
    pub fn is_imported(&self) -> bool {
        matches!(
            self.source,
            TransactionSource::MercadoPago
                | TransactionSource::Bitso
                | TransactionSource::Onchain
                | TransactionSource::Import
        )
    }

    pub fn counts_as_income(&self) -> bool {
        self.transaction_type == TransactionType::Income
    }

    pub fn counts_as_spending(&self, category_counts_as_real_spending: Option<bool>) -> bool {
        self.transaction_type == TransactionType::Expense
            && !self.is_transfer()
            && category_counts_as_real_spending.unwrap_or(true)
    }

    pub fn validate(&self) -> Result<(), crate::features::transactions::domain::TransactionError> {
        use crate::features::transactions::domain::TransactionError;

        if self.money.amount <= Decimal::ZERO {
            return Err(TransactionError::Validation(
                "amount must be greater than zero".into(),
            ));
        }
        if self.money.currency != Currency::Mxn {
            return Err(TransactionError::Validation(
                "only MXN is supported in this version".into(),
            ));
        }
        if self.money.amount.scale() > 2 {
            return Err(TransactionError::Validation(
                "MXN amounts support at most 2 decimal places".into(),
            ));
        }
        if let Some(note) = &self.note {
            if note.chars().count() > MAX_NOTE_CHARS {
                return Err(TransactionError::Validation(format!(
                    "note must be at most {MAX_NOTE_CHARS} characters"
                )));
            }
        }
        match self.transaction_type {
            TransactionType::Transfer => {
                let Some(from) = self.custodian_id else {
                    return Err(TransactionError::InvalidTransfer(
                        "transfers require a source custodian".into(),
                    ));
                };
                let Some(to) = self.custodian_to_id else {
                    return Err(TransactionError::InvalidTransfer(
                        "transfers require a destination custodian".into(),
                    ));
                };
                if from == to {
                    return Err(TransactionError::InvalidTransfer(
                        "source and destination custodians must differ".into(),
                    ));
                }
                if self.category_id.is_some() {
                    return Err(TransactionError::InvalidTransfer(
                        "transfers cannot have a category".into(),
                    ));
                }
            }
            TransactionType::Income | TransactionType::Expense => {
                if self.custodian_to_id.is_some() {
                    return Err(TransactionError::Validation(
                        "custodian_to_id is only valid for transfers".into(),
                    ));
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct NewTransaction {
    pub date: NaiveDate,
    pub transaction_type: TransactionType,
    pub money: Money,
    pub category_id: Option<Uuid>,
    pub note: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct ImportTransactionInput {
    pub date: NaiveDate,
    pub transaction_type: TransactionType,
    pub money: Money,
    pub category_id: Option<Uuid>,
    pub note: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
    pub external_id: Option<String>,
}

/// Input for transactions confirmed from a capture extraction. Unlike imports,
/// capture rows keep `source = capture`, have no `external_id`, and stay editable.
#[derive(Debug, Clone)]
pub struct CaptureTransactionInput {
    pub date: NaiveDate,
    pub transaction_type: TransactionType,
    pub money: Money,
    pub category_id: Option<Uuid>,
    pub note: Option<String>,
    pub custodian_id: Option<Uuid>,
    pub custodian_to_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default)]
pub struct TransactionChanges {
    pub date: Option<NaiveDate>,
    pub transaction_type: Option<TransactionType>,
    pub money: Option<Money>,
    pub category_id: Option<Option<Uuid>>,
    pub note: Option<Option<String>>,
    pub custodian_id: Option<Option<Uuid>>,
    pub custodian_to_id: Option<Option<Uuid>>,
}

impl TransactionChanges {
    pub fn touches_locked_fields(&self) -> bool {
        self.date.is_some()
            || self.transaction_type.is_some()
            || self.money.is_some()
            || self.custodian_id.is_some()
            || self.custodian_to_id.is_some()
    }
}

pub fn normalize_note(
    raw: Option<String>,
) -> Result<Option<String>, crate::features::transactions::domain::TransactionError> {
    use crate::features::transactions::domain::TransactionError;

    let Some(raw) = raw else {
        return Ok(None);
    };
    let note = raw.trim();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(TransactionError::Validation(format!(
            "note must be at most {MAX_NOTE_CHARS} characters"
        )));
    }
    Ok(if note.is_empty() {
        None
    } else {
        Some(note.to_string())
    })
}

pub fn normalize_external_id(
    raw: Option<String>,
) -> Result<Option<String>, crate::features::transactions::domain::TransactionError> {
    use crate::features::transactions::domain::TransactionError;

    let Some(raw) = raw else {
        return Ok(None);
    };
    let external_id = raw.trim();
    if external_id.is_empty() {
        return Err(TransactionError::Validation(
            "external_id is required for imported transactions".into(),
        ));
    }
    if external_id.chars().count() > MAX_EXTERNAL_ID_CHARS {
        return Err(TransactionError::Validation(format!(
            "external_id must be at most {MAX_EXTERNAL_ID_CHARS} characters"
        )));
    }
    Ok(Some(external_id.to_string()))
}
