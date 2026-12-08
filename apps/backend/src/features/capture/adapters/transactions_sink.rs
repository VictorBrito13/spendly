use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::features::capture::application::ports::CapturedTransactionSink;
use crate::features::capture::domain::{CaptureError, ConfirmDraft, DraftKind};
use crate::features::transactions::application::TransactionService;
use crate::features::transactions::domain::{
    CaptureTransactionInput, TransactionError, TransactionType,
};

/// Bridges capture drafts into the transactions domain. Capture keeps its own
/// port; this adapter is the only place that knows the transactions service.
pub struct TransactionCaptureSink {
    service: Arc<TransactionService>,
}

impl TransactionCaptureSink {
    pub fn new(service: Arc<TransactionService>) -> Self {
        Self { service }
    }
}

fn map_kind(kind: DraftKind) -> TransactionType {
    match kind {
        DraftKind::Expense => TransactionType::Expense,
        DraftKind::Income => TransactionType::Income,
    }
}

#[async_trait]
impl CapturedTransactionSink for TransactionCaptureSink {
    async fn create_captured(
        &self,
        owner_id: Uuid,
        draft: ConfirmDraft,
    ) -> Result<Uuid, CaptureError> {
        let input = CaptureTransactionInput {
            date: draft.date,
            transaction_type: map_kind(draft.kind),
            money: draft.amount,
            category_id: draft.category_id,
            note: draft.note,
            custodian_id: None,
            custodian_to_id: None,
        };

        match self.service.create_from_capture(owner_id, input).await {
            Ok(transaction) => Ok(transaction.id),
            Err(TransactionError::InvalidReference) => Err(CaptureError::InvalidReference),
            Err(TransactionError::Validation(message))
            | Err(TransactionError::InvalidTransfer(message)) => {
                Err(CaptureError::Validation(message))
            }
            Err(TransactionError::NotFound) => Err(CaptureError::InvalidReference),
            Err(TransactionError::Internal) | Err(TransactionError::Locked) => {
                Err(CaptureError::Internal)
            }
            Err(TransactionError::DuplicateExternalId) => Err(CaptureError::Internal),
        }
    }
}

/// Used by test app states that never exercise capture: reports unavailable.
pub struct UnavailableTransactionSink;

#[async_trait]
impl CapturedTransactionSink for UnavailableTransactionSink {
    async fn create_captured(
        &self,
        _owner_id: Uuid,
        _draft: ConfirmDraft,
    ) -> Result<Uuid, CaptureError> {
        Err(CaptureError::Unavailable)
    }
}
