use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::ports::{
    AuditEvent, AuditSink, CaptureLogRepository, CapturedTransactionSink, CategoryReader, Clock,
    ExtractionLog, VisionExtractor,
};
use crate::features::capture::domain::{
    ALLOWED_MIME_TYPES, CaptureError, ConfirmDraft, ExtractedDraft, MAX_ITEMS_PER_COMMIT,
    normalize_drafts,
};
use crate::shared::rate_limit::RateLimiter;
use crate::shared::request_id;

pub const DEFAULT_MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct CaptureExtraction {
    pub capture_id: Uuid,
    pub model: String,
    pub elapsed_ms: i64,
    pub drafts: Vec<ExtractedDraft>,
}

#[derive(Debug, Clone)]
pub struct CreatedItem {
    pub index: usize,
    pub transaction_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct RejectedItem {
    pub index: usize,
    pub code: &'static str,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct CommitResult {
    pub created: Vec<CreatedItem>,
    pub rejected: Vec<RejectedItem>,
}

pub struct CaptureService {
    vision: Arc<dyn VisionExtractor>,
    logs: Arc<dyn CaptureLogRepository>,
    sink: Arc<dyn CapturedTransactionSink>,
    categories: Arc<dyn CategoryReader>,
    clock: Arc<dyn Clock>,
    audit: Arc<dyn AuditSink>,
    rate_limiter: Arc<RateLimiter>,
    max_image_bytes: usize,
}

impl CaptureService {
    #[allow(
        clippy::too_many_arguments,
        reason = "explicit ports, built once at startup"
    )]
    pub fn new(
        vision: Arc<dyn VisionExtractor>,
        logs: Arc<dyn CaptureLogRepository>,
        sink: Arc<dyn CapturedTransactionSink>,
        categories: Arc<dyn CategoryReader>,
        clock: Arc<dyn Clock>,
        audit: Arc<dyn AuditSink>,
        rate_limiter: Arc<RateLimiter>,
        max_image_bytes: usize,
    ) -> Self {
        Self {
            vision,
            logs,
            sink,
            categories,
            clock,
            audit,
            rate_limiter,
            max_image_bytes,
        }
    }

    pub fn max_image_bytes(&self) -> usize {
        self.max_image_bytes
    }

    pub fn model(&self) -> &str {
        self.vision.model()
    }

    pub async fn extract(
        &self,
        owner_id: Uuid,
        image: &[u8],
        mime: &str,
    ) -> Result<CaptureExtraction, CaptureError> {
        if !self.rate_limiter.check(&owner_id.to_string()) {
            return Err(CaptureError::RateLimited);
        }
        if image.len() > self.max_image_bytes {
            return Err(CaptureError::TooLarge);
        }
        let mime = normalize_mime(mime);
        if !ALLOWED_MIME_TYPES.contains(&mime.as_str()) {
            return Err(CaptureError::UnsupportedMedia);
        }

        let catalog = self.categories.catalog().await?;
        let category_names: Vec<String> = catalog.iter().map(|entry| entry.name.clone()).collect();

        let started = Instant::now();
        let raw = self.vision.extract(image, &mime, &category_names).await?;
        let elapsed_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);

        let now = self.clock.now();
        let mut drafts = normalize_drafts(raw, now.date_naive());
        resolve_categories(&mut drafts, &catalog);

        let log = ExtractionLog {
            id: Uuid::new_v4(),
            owner_id,
            model: self.vision.model().to_string(),
            elapsed_ms,
            image_bytes: i64::try_from(image.len()).unwrap_or(i64::MAX),
            mime,
            drafts: drafts.clone(),
            accepted_count: 0,
            committed_at: None,
            created_at: now,
        };
        self.logs.record(&log).await?;
        self.record(owner_id, "capture.extracted", log.id, now);

        Ok(CaptureExtraction {
            capture_id: log.id,
            model: log.model,
            elapsed_ms,
            drafts,
        })
    }

    pub async fn get(&self, owner_id: Uuid, id: Uuid) -> Result<ExtractionLog, CaptureError> {
        self.logs
            .find(owner_id, id)
            .await?
            .ok_or(CaptureError::NotFound)
    }

    pub async fn commit(
        &self,
        owner_id: Uuid,
        capture_id: Uuid,
        drafts: Vec<ConfirmDraft>,
    ) -> Result<CommitResult, CaptureError> {
        let log = self
            .logs
            .find(owner_id, capture_id)
            .await?
            .ok_or(CaptureError::NotFound)?;
        if log.committed_at.is_some() {
            return Err(CaptureError::AlreadyCommitted);
        }
        if drafts.is_empty() || drafts.len() > MAX_ITEMS_PER_COMMIT {
            return Err(CaptureError::Validation(format!(
                "drafts must contain between 1 and {MAX_ITEMS_PER_COMMIT} items"
            )));
        }

        let now = self.clock.now();
        let today = now.date_naive();
        let mut created = Vec::with_capacity(drafts.len());
        let mut rejected = Vec::new();

        for (index, draft) in drafts.into_iter().enumerate() {
            match draft.validate(today) {
                Ok(()) => match self.sink.create_captured(owner_id, draft).await {
                    Ok(transaction_id) => created.push(CreatedItem {
                        index,
                        transaction_id,
                    }),
                    Err(error) => rejected.push(RejectedItem {
                        index,
                        code: rejection_code(&error),
                        detail: error.to_string(),
                    }),
                },
                Err(error) => rejected.push(RejectedItem {
                    index,
                    code: rejection_code(&error),
                    detail: error.to_string(),
                }),
            }
        }

        let accepted = i64::try_from(created.len()).unwrap_or(i64::MAX);
        self.logs
            .mark_committed(owner_id, capture_id, accepted, now)
            .await?;
        self.record(owner_id, "capture.committed", capture_id, now);

        Ok(CommitResult { created, rejected })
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

fn normalize_mime(raw: &str) -> String {
    raw.split(';')
        .next()
        .unwrap_or(raw)
        .trim()
        .to_ascii_lowercase()
}

fn resolve_categories(drafts: &mut [ExtractedDraft], catalog: &[super::ports::CategoryEntry]) {
    let by_name: HashMap<String, Uuid> = catalog
        .iter()
        .map(|entry| (entry.name.trim().to_lowercase(), entry.id))
        .collect();
    for draft in drafts {
        if let Some(name) = &draft.category_name {
            draft.category_id = by_name.get(&name.trim().to_lowercase()).copied();
        }
    }
}

fn rejection_code(error: &CaptureError) -> &'static str {
    match error {
        CaptureError::InvalidReference => "invalid_reference",
        CaptureError::Validation(_) => "validation_error",
        _ => "capture_extraction_failed",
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
            actor_id = %event.actor_id,
            action = event.action,
            target_id = %event.target_id,
            result = event.result,
            occurred_at = %event.occurred_at,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "capture audit event"
        );
    }
}
