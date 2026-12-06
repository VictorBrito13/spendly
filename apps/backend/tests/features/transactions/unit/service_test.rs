use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use spendly_backend::features::transactions::application::TransactionService;
use spendly_backend::features::transactions::application::ports::{
    AuditEvent, AuditSink, Clock, PageRequest, TransactionFilter, TransactionRepository,
};
use spendly_backend::features::transactions::domain::{
    ImportTransactionInput, NewTransaction, Transaction, TransactionChanges, TransactionError,
    TransactionSource, TransactionStatus, TransactionType,
};
use spendly_backend::shared::domain::money::{Currency, Money};

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn fixed_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 4, 10, 0, 0).unwrap()
}

#[derive(Default)]
struct FakeRepo {
    rows: Mutex<Vec<Transaction>>,
}

#[async_trait]
impl TransactionRepository for FakeRepo {
    async fn create(&self, transaction: &Transaction) -> Result<(), TransactionError> {
        self.rows.lock().unwrap().push(transaction.clone());
        Ok(())
    }

    async fn find_by_id(
        &self,
        owner_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Transaction>, TransactionError> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|row| row.owner_id == owner_id && row.id == id && row.deleted_at.is_none())
            .cloned())
    }

    async fn update(
        &self,
        owner_id: Uuid,
        transaction: &Transaction,
    ) -> Result<(), TransactionError> {
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows.iter_mut().find(|row| {
            row.owner_id == owner_id && row.id == transaction.id && row.deleted_at.is_none()
        }) else {
            return Err(TransactionError::NotFound);
        };
        *row = transaction.clone();
        Ok(())
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, TransactionError> {
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows
            .iter_mut()
            .find(|row| row.owner_id == owner_id && row.id == id && row.deleted_at.is_none())
        else {
            return Ok(false);
        };
        row.deleted_at = Some(deleted_at);
        row.updated_at = updated_at;
        Ok(true)
    }

    async fn list(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
        page: PageRequest,
    ) -> Result<Vec<Transaction>, TransactionError> {
        let mut rows: Vec<Transaction> = self
            .rows
            .lock()
            .unwrap()
            .iter()
            .filter(|row| matches(row, owner_id, filter))
            .cloned()
            .collect();
        rows.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        let offset = usize::try_from(page.offset()).unwrap();
        Ok(rows
            .into_iter()
            .skip(offset)
            .take(page.limit as usize)
            .collect())
    }

    async fn count(
        &self,
        owner_id: Uuid,
        filter: &TransactionFilter,
    ) -> Result<i64, TransactionError> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .filter(|row| matches(row, owner_id, filter))
            .count() as i64)
    }
}

fn matches(row: &Transaction, owner_id: Uuid, filter: &TransactionFilter) -> bool {
    if row.owner_id != owner_id || row.deleted_at.is_some() {
        return false;
    }
    if filter.from.is_some_and(|from| row.date < from) {
        return false;
    }
    if filter.to.is_some_and(|to| row.date > to) {
        return false;
    }
    if filter
        .category_id
        .is_some_and(|id| row.category_id != Some(id))
    {
        return false;
    }
    if filter.source.is_some_and(|source| row.source != source) {
        return false;
    }
    if filter
        .transaction_type
        .is_some_and(|kind| row.transaction_type != kind)
    {
        return false;
    }
    if let Some(q) = &filter.q {
        let note = row.note.as_deref().unwrap_or_default().to_lowercase();
        if !note.contains(&q.to_lowercase()) {
            return false;
        }
    }
    true
}

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

#[derive(Default)]
struct CollectingAudit {
    events: Mutex<Vec<AuditEvent>>,
}

impl AuditSink for CollectingAudit {
    fn record(&self, event: AuditEvent) {
        self.events.lock().unwrap().push(event);
    }
}

fn service(repo: &Arc<FakeRepo>, audit: &Arc<CollectingAudit>) -> TransactionService {
    TransactionService::new(
        repo.clone(),
        Arc::new(FixedClock(fixed_now())),
        audit.clone(),
    )
}

fn new_expense(amount_value: &str) -> NewTransaction {
    NewTransaction {
        date: date("2026-12-04"),
        transaction_type: TransactionType::Expense,
        money: Money::new(amount(amount_value), Currency::Mxn),
        category_id: None,
        note: None,
        custodian_id: None,
        custodian_to_id: None,
    }
}

#[tokio::test]
async fn given_expense_when_created_then_server_fields_and_audit_are_set() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();

    let transaction = service.create(owner, new_expense("100.00")).await.unwrap();

    assert_eq!(transaction.owner_id, owner);
    assert_eq!(transaction.source, TransactionSource::Manual);
    assert_eq!(transaction.status, TransactionStatus::Confirmed);
    assert!(transaction.external_id.is_none());
    assert!(transaction.deleted_at.is_none());
    assert_eq!(transaction.created_at, fixed_now());

    let events = audit.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].action, "transaction.created");
    assert_eq!(events[0].actor_id, owner);
    assert_eq!(events[0].target_id, transaction.id);
    assert_eq!(events[0].occurred_at, fixed_now());
}

#[tokio::test]
async fn given_import_input_when_created_then_source_and_status_are_forced() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);

    let transaction = service
        .create_from_import(
            Uuid::new_v4(),
            ImportTransactionInput {
                date: date("2026-12-01"),
                transaction_type: TransactionType::Income,
                money: Money::new(amount("145.00"), Currency::Mxn),
                category_id: None,
                note: None,
                custodian_id: None,
                custodian_to_id: None,
                external_id: Some("  external-1  ".into()),
            },
        )
        .await
        .unwrap();

    assert_eq!(transaction.source, TransactionSource::Import);
    assert_eq!(transaction.status, TransactionStatus::Confirmed);
    assert_eq!(transaction.external_id.as_deref(), Some("external-1"));
}

#[tokio::test]
async fn given_imported_row_when_updating_locked_fields_then_locked() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();
    let transaction = service
        .create_from_import(
            owner,
            ImportTransactionInput {
                date: date("2026-12-01"),
                transaction_type: TransactionType::Expense,
                money: Money::new(amount("10.00"), Currency::Mxn),
                category_id: None,
                note: None,
                custodian_id: None,
                custodian_to_id: None,
                external_id: Some("ext-locked".into()),
            },
        )
        .await
        .unwrap();

    let locked_changes = [
        TransactionChanges {
            money: Some(Money::new(amount("11.00"), Currency::Mxn)),
            ..Default::default()
        },
        TransactionChanges {
            date: Some(date("2026-12-02")),
            ..Default::default()
        },
        TransactionChanges {
            transaction_type: Some(TransactionType::Income),
            ..Default::default()
        },
        TransactionChanges {
            custodian_id: Some(Some(Uuid::new_v4())),
            ..Default::default()
        },
        TransactionChanges {
            custodian_to_id: Some(None),
            ..Default::default()
        },
    ];
    for changes in locked_changes {
        assert!(matches!(
            service.update(owner, transaction.id, changes).await,
            Err(TransactionError::Locked)
        ));
    }

    let category_id = Uuid::new_v4();
    let updated = service
        .update(
            owner,
            transaction.id,
            TransactionChanges {
                category_id: Some(Some(category_id)),
                note: Some(Some("  adjusted  ".into())),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.category_id, Some(category_id));
    assert_eq!(updated.note.as_deref(), Some("adjusted"));
}

#[tokio::test]
async fn given_patch_that_breaks_type_invariant_when_applied_then_rejected() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();
    let transaction = service.create(owner, new_expense("10.00")).await.unwrap();

    let result = service
        .update(
            owner,
            transaction.id,
            TransactionChanges {
                transaction_type: Some(TransactionType::Transfer),
                ..Default::default()
            },
        )
        .await;

    assert!(matches!(result, Err(TransactionError::InvalidTransfer(_))));
    let stored = repo
        .find_by_id(owner, transaction.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.transaction_type, TransactionType::Expense);
}

#[tokio::test]
async fn given_live_row_when_deleted_then_soft_deleted_and_second_delete_is_not_found() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();
    let transaction = service.create(owner, new_expense("10.00")).await.unwrap();

    service.delete(owner, transaction.id).await.unwrap();
    assert!(matches!(
        service.get(owner, transaction.id).await,
        Err(TransactionError::NotFound)
    ));
    assert!(matches!(
        service.delete(owner, transaction.id).await,
        Err(TransactionError::NotFound)
    ));

    let audit = audit.events.lock().unwrap();
    assert!(
        audit
            .iter()
            .any(|event| event.action == "transaction.deleted")
    );
}

#[tokio::test]
async fn given_foreign_owner_when_reading_then_not_found() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();
    let transaction = service.create(owner, new_expense("10.00")).await.unwrap();

    assert!(matches!(
        service.get(Uuid::new_v4(), transaction.id).await,
        Err(TransactionError::NotFound)
    ));
}

#[tokio::test]
async fn given_filters_when_listing_then_only_matching_live_rows_are_returned() {
    let repo = Arc::new(FakeRepo::default());
    let audit = Arc::new(CollectingAudit::default());
    let service = service(&repo, &audit);
    let owner = Uuid::new_v4();
    let other = Uuid::new_v4();

    service.create(owner, new_expense("10.00")).await.unwrap();
    service
        .create(
            owner,
            NewTransaction {
                note: Some("Coffee".into()),
                ..new_expense("20.00")
            },
        )
        .await
        .unwrap();
    service.create(other, new_expense("30.00")).await.unwrap();

    let page = service
        .list(
            owner,
            TransactionFilter {
                q: Some("coffee".into()),
                ..Default::default()
            },
            PageRequest::default(),
        )
        .await
        .unwrap();

    assert_eq!(page.total, 1);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].note.as_deref(), Some("Coffee"));
}
