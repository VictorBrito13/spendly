use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::ports::{
    AuditEvent, AuditSink, Clock, PageRequest, TransactionFilter, TransactionPage,
    TransactionRepository,
};
use crate::features::transactions::domain::{
    CaptureTransactionInput, ImportTransactionInput, NewTransaction, Transaction,
    TransactionChanges, TransactionError, TransactionSource, TransactionStatus,
    normalize_external_id, normalize_note,
};
use crate::shared::request_id;

pub struct TransactionService {
    repository: Arc<dyn TransactionRepository>,
    clock: Arc<dyn Clock>,
    audit: Arc<dyn AuditSink>,
}

impl TransactionService {
    pub fn new(
        repository: Arc<dyn TransactionRepository>,
        clock: Arc<dyn Clock>,
        audit: Arc<dyn AuditSink>,
    ) -> Self {
        Self {
            repository,
            clock,
            audit,
        }
    }

    pub async fn create(
        &self,
        owner_id: Uuid,
        input: NewTransaction,
    ) -> Result<Transaction, TransactionError> {
        let now = self.clock.now();
        let transaction = Transaction {
            id: Uuid::new_v4(),
            owner_id,
            date: input.date,
            transaction_type: input.transaction_type,
            money: input.money,
            category_id: input.category_id,
            note: normalize_note(input.note)?,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            source: TransactionSource::Manual,
            external_id: None,
            status: TransactionStatus::Confirmed,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.persist_new(&transaction).await
    }

    pub async fn create_from_import(
        &self,
        owner_id: Uuid,
        input: ImportTransactionInput,
    ) -> Result<Transaction, TransactionError> {
        let now = self.clock.now();
        let transaction = Transaction {
            id: Uuid::new_v4(),
            owner_id,
            date: input.date,
            transaction_type: input.transaction_type,
            money: input.money,
            category_id: input.category_id,
            note: normalize_note(input.note)?,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            source: TransactionSource::Import,
            external_id: normalize_external_id(input.external_id)?,
            status: TransactionStatus::Confirmed,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.persist_new(&transaction).await
    }

    pub async fn create_from_capture(
        &self,
        owner_id: Uuid,
        input: CaptureTransactionInput,
    ) -> Result<Transaction, TransactionError> {
        let now = self.clock.now();
        let transaction = Transaction {
            id: Uuid::new_v4(),
            owner_id,
            date: input.date,
            transaction_type: input.transaction_type,
            money: input.money,
            category_id: input.category_id,
            note: normalize_note(input.note)?,
            custodian_id: input.custodian_id,
            custodian_to_id: input.custodian_to_id,
            source: TransactionSource::Capture,
            external_id: None,
            status: TransactionStatus::Confirmed,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        self.persist_new(&transaction).await
    }

    async fn persist_new(
        &self,
        transaction: &Transaction,
    ) -> Result<Transaction, TransactionError> {
        transaction.validate()?;
        self.repository.create(transaction).await?;
        self.record(
            transaction.owner_id,
            "transaction.created",
            transaction.id,
            transaction.created_at,
        );
        self.repository
            .find_by_id(transaction.owner_id, transaction.id)
            .await?
            .ok_or(TransactionError::Internal)
    }

    pub async fn get(&self, owner_id: Uuid, id: Uuid) -> Result<Transaction, TransactionError> {
        self.repository
            .find_by_id(owner_id, id)
            .await?
            .ok_or(TransactionError::NotFound)
    }

    pub async fn list(
        &self,
        owner_id: Uuid,
        filter: TransactionFilter,
        page: PageRequest,
    ) -> Result<TransactionPage, TransactionError> {
        let filter = filter.validate()?;
        let total = self.repository.count(owner_id, &filter).await?;
        let items = self.repository.list(owner_id, &filter, page).await?;
        Ok(TransactionPage {
            items,
            page: page.page,
            limit: page.limit,
            total,
        })
    }

    pub async fn update(
        &self,
        owner_id: Uuid,
        id: Uuid,
        changes: TransactionChanges,
    ) -> Result<Transaction, TransactionError> {
        let current = self
            .repository
            .find_by_id(owner_id, id)
            .await?
            .ok_or(TransactionError::NotFound)?;

        if current.is_imported() && changes.touches_locked_fields() {
            return Err(TransactionError::Locked);
        }

        let mut updated = current;
        if let Some(date) = changes.date {
            updated.date = date;
        }
        if let Some(transaction_type) = changes.transaction_type {
            updated.transaction_type = transaction_type;
        }
        if let Some(money) = changes.money {
            updated.money = money;
        }
        if let Some(category_id) = changes.category_id {
            updated.category_id = category_id;
        }
        if let Some(note) = changes.note {
            updated.note = normalize_note(note)?;
        }
        if let Some(custodian_id) = changes.custodian_id {
            updated.custodian_id = custodian_id;
        }
        if let Some(custodian_to_id) = changes.custodian_to_id {
            updated.custodian_to_id = custodian_to_id;
        }

        updated.updated_at = self.clock.now();
        updated.validate()?;
        self.repository.update(owner_id, &updated).await?;
        self.record(
            owner_id,
            "transaction.updated",
            updated.id,
            updated.updated_at,
        );

        self.repository
            .find_by_id(owner_id, id)
            .await?
            .ok_or(TransactionError::Internal)
    }

    pub async fn delete(&self, owner_id: Uuid, id: Uuid) -> Result<(), TransactionError> {
        let now = self.clock.now();
        let deleted = self.repository.soft_delete(owner_id, id, now, now).await?;
        if !deleted {
            return Err(TransactionError::NotFound);
        }
        self.record(owner_id, "transaction.deleted", id, now);
        Ok(())
    }

    fn record(&self, actor_id: Uuid, action: &'static str, target_id: Uuid, at: DateTime<Utc>) {
        self.audit.record(AuditEvent {
            actor_id,
            action,
            target_id,
            result: "success",
            occurred_at: at,
        });
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: AuditEvent) {
        tracing::info!(
            target: "audit",
            actor_id = %event.actor_id,
            action = event.action,
            target_id = %event.target_id,
            result = event.result,
            occurred_at = %event.occurred_at,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "transaction mutation"
        );
    }
}
