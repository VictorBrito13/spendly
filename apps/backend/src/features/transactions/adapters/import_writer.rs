use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::features::transactions::application::TransactionService;
use crate::features::transactions::domain::{
    ImportTransactionInput, TransactionError, TransactionType,
};
use crate::shared::application::ports::import_writer::{
    ImportWriteError, ImportedTransaction, ImportedTransactionKind, TransactionWriter,
    WrittenRecord,
};

pub struct TransactionImportWriter {
    service: Arc<TransactionService>,
}

impl TransactionImportWriter {
    pub fn new(service: Arc<TransactionService>) -> Self {
        Self { service }
    }
}

fn map_kind(kind: ImportedTransactionKind) -> TransactionType {
    match kind {
        ImportedTransactionKind::Income => TransactionType::Income,
        ImportedTransactionKind::Expense => TransactionType::Expense,
        ImportedTransactionKind::Transfer => TransactionType::Transfer,
    }
}

#[async_trait]
impl TransactionWriter for TransactionImportWriter {
    async fn create_imported(
        &self,
        owner_id: Uuid,
        input: ImportedTransaction,
    ) -> Result<WrittenRecord, ImportWriteError> {
        let input = ImportTransactionInput {
            date: input.date,
            transaction_type: map_kind(input.kind),
            money: input.money,
            category_id: input.category_id,
            note: input.note,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            external_id: Some(input.external_id),
        };

        match self.service.create_from_import(owner_id, input).await {
            Ok(transaction) => Ok(WrittenRecord { id: transaction.id }),
            Err(TransactionError::DuplicateExternalId) => Err(ImportWriteError::Duplicate),
            Err(TransactionError::InvalidReference) => Err(ImportWriteError::InvalidReference(
                "unknown category or custodian".to_string(),
            )),
            Err(TransactionError::InvalidTransfer(message))
            | Err(TransactionError::Validation(message)) => {
                Err(ImportWriteError::Validation(message))
            }
            Err(TransactionError::Locked) => Err(ImportWriteError::Validation(
                "imported transaction is locked".to_string(),
            )),
            Err(TransactionError::NotFound) => Err(ImportWriteError::InvalidReference(
                "target not found".to_string(),
            )),
            Err(TransactionError::Internal) => Err(ImportWriteError::Internal(
                "transaction write failed".to_string(),
            )),
        }
    }
}
