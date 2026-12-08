use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::capture::application::ports::ExtractionLog;
use crate::features::capture::application::service::{
    CaptureExtraction, CommitResult, CreatedItem, RejectedItem,
};
use crate::features::capture::domain::{
    Confidence, ConfirmDraft, DraftKind, ExtractedDraft, MAX_ITEMS_PER_COMMIT,
};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::error::AppError;

#[derive(Debug, Serialize)]
pub struct ConfidenceResponse {
    pub amount: u8,
    pub date: u8,
    pub merchant: u8,
}

#[derive(Debug, Serialize)]
pub struct DraftResponse {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub amount: Option<String>,
    pub date: Option<NaiveDate>,
    pub merchant: Option<String>,
    pub note: Option<String>,
    pub category_name: Option<String>,
    pub category_id: Option<Uuid>,
    pub confidence: ConfidenceResponse,
    pub needs_review: bool,
    pub issues: Vec<&'static str>,
}

impl From<ExtractedDraft> for DraftResponse {
    fn from(draft: ExtractedDraft) -> Self {
        let Confidence {
            amount,
            date,
            merchant,
        } = draft.confidence;
        let issues = draft.issues.iter().map(|issue| issue.code()).collect();
        let needs_review = draft.needs_review();
        Self {
            kind: draft.kind.as_str(),
            amount: draft.amount.map(|money| money.amount.to_string()),
            date: draft.date,
            merchant: draft.merchant,
            note: draft.note,
            category_name: draft.category_name,
            category_id: draft.category_id,
            confidence: ConfidenceResponse {
                amount,
                date,
                merchant,
            },
            needs_review,
            issues,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CaptureResponse {
    pub capture_id: Uuid,
    pub model: String,
    pub elapsed_ms: i64,
    pub drafts: Vec<DraftResponse>,
}

impl From<CaptureExtraction> for CaptureResponse {
    fn from(extraction: CaptureExtraction) -> Self {
        Self {
            capture_id: extraction.capture_id,
            model: extraction.model,
            elapsed_ms: extraction.elapsed_ms,
            drafts: extraction
                .drafts
                .into_iter()
                .map(DraftResponse::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CaptureLogResponse {
    pub capture_id: Uuid,
    pub model: String,
    pub elapsed_ms: i64,
    pub created_at: DateTime<Utc>,
    pub committed: bool,
    pub accepted_count: i64,
    pub drafts: Vec<DraftResponse>,
}

impl From<ExtractionLog> for CaptureLogResponse {
    fn from(log: ExtractionLog) -> Self {
        Self {
            capture_id: log.id,
            model: log.model,
            elapsed_ms: log.elapsed_ms,
            created_at: log.created_at,
            committed: log.committed_at.is_some(),
            accepted_count: log.accepted_count,
            drafts: log.drafts.into_iter().map(DraftResponse::from).collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmDraftRequest {
    #[serde(rename = "type", default)]
    pub transaction_type: Option<String>,
    pub amount: String,
    pub date: String,
    #[serde(default)]
    pub merchant: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
}

impl ConfirmDraftRequest {
    pub fn into_confirm(self) -> Result<ConfirmDraft, AppError> {
        let kind = match self.transaction_type.as_deref() {
            Some(raw) => DraftKind::parse(raw)
                .ok_or_else(|| AppError::validation("type must be 'expense' or 'income'"))?,
            None => DraftKind::Expense,
        };
        let amount = Decimal::from_str(self.amount.trim())
            .map_err(|_| AppError::validation("amount must be a decimal number"))?;
        let date = NaiveDate::parse_from_str(self.date.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::validation("date must be in YYYY-MM-DD format"))?;
        let category_id = match self.category_id {
            Some(raw) if !raw.trim().is_empty() => Some(
                Uuid::parse_str(raw.trim())
                    .map_err(|_| AppError::validation("category_id must be a valid UUID"))?,
            ),
            _ => None,
        };
        Ok(ConfirmDraft {
            kind,
            amount: Money::new(amount, Currency::Mxn),
            date,
            merchant: self.merchant,
            note: self.note,
            category_id,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitCaptureRequest {
    pub drafts: Vec<ConfirmDraftRequest>,
}

impl CommitCaptureRequest {
    pub fn into_drafts(self) -> Result<Vec<ConfirmDraft>, AppError> {
        if self.drafts.is_empty() || self.drafts.len() > MAX_ITEMS_PER_COMMIT {
            return Err(AppError::validation(format!(
                "drafts must contain between 1 and {MAX_ITEMS_PER_COMMIT} items"
            )));
        }
        self.drafts
            .into_iter()
            .map(ConfirmDraftRequest::into_confirm)
            .collect()
    }
}

#[derive(Debug, Serialize)]
pub struct CreatedItemResponse {
    pub index: usize,
    pub transaction_id: Uuid,
}

impl From<CreatedItem> for CreatedItemResponse {
    fn from(item: CreatedItem) -> Self {
        Self {
            index: item.index,
            transaction_id: item.transaction_id,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RejectedItemResponse {
    pub index: usize,
    pub code: &'static str,
    pub detail: String,
}

impl From<RejectedItem> for RejectedItemResponse {
    fn from(item: RejectedItem) -> Self {
        Self {
            index: item.index,
            code: item.code,
            detail: item.detail,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CommitCaptureResponse {
    pub created: Vec<CreatedItemResponse>,
    pub rejected: Vec<RejectedItemResponse>,
}

impl From<CommitResult> for CommitCaptureResponse {
    fn from(result: CommitResult) -> Self {
        Self {
            created: result.created.into_iter().map(Into::into).collect(),
            rejected: result.rejected.into_iter().map(Into::into).collect(),
        }
    }
}

pub fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id must be a valid UUID"))
}
