use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use sqlx::{MySqlPool, Row};
use uuid::Uuid;

use spendly_backend::features::capture::CaptureService;
use spendly_backend::features::capture::adapters::persistence::{
    MySqlCaptureLogRepository, MySqlCategoryReader,
};
use spendly_backend::features::capture::adapters::transactions_sink::TransactionCaptureSink;
use spendly_backend::features::capture::application::ports::{
    AuditEvent, AuditSink, Clock, VisionExtractor,
};
use spendly_backend::features::capture::domain::{CaptureError, ConfirmDraft, DraftKind, RawDraft};
use spendly_backend::features::transactions;
use spendly_backend::shared::domain::money::{Currency, Money};
use spendly_backend::shared::rate_limit::RateLimiter;

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

struct NoopAudit;

impl AuditSink for NoopAudit {
    fn record(&self, _event: AuditEvent) {}
}

struct FakeVision {
    drafts: Vec<RawDraft>,
    calls: AtomicUsize,
}

impl FakeVision {
    fn new(drafts: Vec<RawDraft>) -> Self {
        Self {
            drafts,
            calls: AtomicUsize::new(0),
        }
    }
}

#[async_trait]
impl VisionExtractor for FakeVision {
    fn model(&self) -> &str {
        "fake-model"
    }

    async fn extract(
        &self,
        _image: &[u8],
        _mime: &str,
        _categories: &[String],
    ) -> Result<Vec<RawDraft>, CaptureError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.drafts.clone())
    }
}

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn build_service(
    pool: MySqlPool,
    drafts: Vec<RawDraft>,
    rate_limit: u32,
) -> (Arc<CaptureService>, Arc<FakeVision>) {
    let vision = Arc::new(FakeVision::new(drafts));
    let transactions = transactions::build(pool.clone());
    let service = Arc::new(CaptureService::new(
        vision.clone(),
        Arc::new(MySqlCaptureLogRepository::new(pool.clone())),
        Arc::new(TransactionCaptureSink::new(transactions)),
        Arc::new(MySqlCategoryReader::new(pool)),
        Arc::new(FixedClock(
            Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap(),
        )),
        Arc::new(NoopAudit),
        Arc::new(RateLimiter::new(rate_limit, Duration::from_secs(3_600))),
        8 * 1024 * 1024,
    ));
    (service, vision)
}

async fn create_user(pool: &MySqlPool, email: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, email, password_hash) VALUES (?, ?, 'test-hash')")
        .bind(id)
        .bind(email)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn seed_category(pool: &MySqlPool, name: &str) -> Uuid {
    if let Some(row) = sqlx::query("SELECT id FROM categories WHERE name = ?")
        .bind(name)
        .fetch_optional(pool)
        .await
        .unwrap()
    {
        return row.get::<Uuid, _>("id");
    }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO categories (id, name) VALUES (?, ?)")
        .bind(id)
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    id
}

fn one_draft() -> Vec<RawDraft> {
    vec![RawDraft {
        transaction_type: Some("expense".to_string()),
        amount: Some("145.90".to_string()),
        date: Some("2026-12-06".to_string()),
        merchant: Some("Oxxo".to_string()),
        category: Some("Necesario".to_string()),
        ..Default::default()
    }]
}

#[sqlx::test(migrations = "./migrations")]
async fn given_an_image_when_extracted_and_committed_then_capture_transaction(pool: MySqlPool) {
    let (service, vision) = build_service(pool.clone(), one_draft(), 100);
    let owner = create_user(&pool, "owner@example.com").await;
    let category = seed_category(&pool, "Necesario").await;

    let extraction = service
        .extract(owner, b"fake-image", "image/png")
        .await
        .unwrap();
    assert_eq!(vision.calls.load(Ordering::SeqCst), 1);
    assert_eq!(extraction.drafts.len(), 1);
    assert_eq!(extraction.drafts[0].category_id, Some(category));

    let draft = extraction.drafts[0].clone();
    let result = service
        .commit(
            owner,
            extraction.capture_id,
            vec![ConfirmDraft {
                kind: DraftKind::Expense,
                amount: draft.amount.unwrap(),
                date: draft.date.unwrap(),
                merchant: draft.merchant,
                note: draft.note,
                category_id: draft.category_id,
            }],
        )
        .await
        .unwrap();
    assert_eq!(result.created.len(), 1);

    let row = sqlx::query("SELECT source, amount, owner_id FROM transactions WHERE id = ?")
        .bind(result.created[0].transaction_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(row.get::<String, _>("source"), "capture");
    assert_eq!(row.get::<Decimal, _>("amount"), amount("145.90"));
    assert_eq!(row.get::<Uuid, _>("owner_id"), owner);

    assert!(matches!(
        service
            .commit(
                owner,
                extraction.capture_id,
                vec![ConfirmDraft {
                    kind: DraftKind::Expense,
                    amount: Money::new(amount("10.00"), Currency::Mxn),
                    date: date("2026-12-06"),
                    merchant: None,
                    note: None,
                    category_id: None,
                }]
            )
            .await,
        Err(CaptureError::AlreadyCommitted)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_a_capture_when_owner_b_reads_then_not_found(pool: MySqlPool) {
    let (service, _) = build_service(pool.clone(), one_draft(), 100);
    let owner_a = create_user(&pool, "a@example.com").await;
    let owner_b = create_user(&pool, "b@example.com").await;

    let extraction = service
        .extract(owner_a, b"fake-image", "image/jpeg")
        .await
        .unwrap();

    assert!(matches!(
        service.get(owner_b, extraction.capture_id).await,
        Err(CaptureError::NotFound)
    ));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_one_invalid_draft_when_committed_then_partial_success(pool: MySqlPool) {
    let (service, _) = build_service(pool.clone(), one_draft(), 100);
    let owner = create_user(&pool, "owner@example.com").await;
    let extraction = service
        .extract(owner, b"fake-image", "image/png")
        .await
        .unwrap();

    let result = service
        .commit(
            owner,
            extraction.capture_id,
            vec![
                ConfirmDraft {
                    kind: DraftKind::Expense,
                    amount: Money::new(amount("10.00"), Currency::Mxn),
                    date: date("2026-12-06"),
                    merchant: None,
                    note: None,
                    category_id: None,
                },
                ConfirmDraft {
                    kind: DraftKind::Expense,
                    amount: Money::new(Decimal::ZERO, Currency::Mxn),
                    date: date("2026-12-06"),
                    merchant: None,
                    note: None,
                    category_id: None,
                },
            ],
        )
        .await
        .unwrap();

    assert_eq!(result.created.len(), 1);
    assert_eq!(result.rejected.len(), 1);
    assert_eq!(result.rejected[0].code, "validation_error");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unsupported_media_when_extracting_then_error_and_no_provider_call(pool: MySqlPool) {
    let (service, vision) = build_service(pool.clone(), one_draft(), 100);
    let owner = create_user(&pool, "owner@example.com").await;

    let result = service
        .extract(owner, b"fake-image", "application/pdf")
        .await;
    assert!(matches!(result, Err(CaptureError::UnsupportedMedia)));
    assert_eq!(vision.calls.load(Ordering::SeqCst), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_rate_budget_exhausted_when_extracting_then_rate_limited(pool: MySqlPool) {
    let (service, vision) = build_service(pool.clone(), one_draft(), 1);
    let owner = create_user(&pool, "owner@example.com").await;

    service.extract(owner, b"img", "image/png").await.unwrap();
    let second = service.extract(owner, b"img", "image/png").await;
    assert!(matches!(second, Err(CaptureError::RateLimited)));
    assert_eq!(vision.calls.load(Ordering::SeqCst), 1);
}
