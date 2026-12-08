use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::features::capture::domain::{CaptureError, ConfirmDraft, ExtractedDraft, RawDraft};

#[derive(Debug, Clone)]
pub struct CategoryEntry {
    pub id: Uuid,
    pub name: String,
}

/// Metadata-only extraction log. The image itself is never part of this record.
#[derive(Debug, Clone)]
pub struct ExtractionLog {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub model: String,
    pub elapsed_ms: i64,
    pub image_bytes: i64,
    pub mime: String,
    pub drafts: Vec<ExtractedDraft>,
    pub accepted_count: i64,
    pub committed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[async_trait]
pub trait VisionExtractor: Send + Sync {
    fn model(&self) -> &str;

    async fn extract(
        &self,
        image: &[u8],
        mime: &str,
        categories: &[String],
    ) -> Result<Vec<RawDraft>, CaptureError>;
}

#[async_trait]
pub trait CaptureLogRepository: Send + Sync {
    async fn record(&self, log: &ExtractionLog) -> Result<(), CaptureError>;

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<ExtractionLog>, CaptureError>;

    async fn mark_committed(
        &self,
        owner_id: Uuid,
        id: Uuid,
        accepted_count: i64,
        committed_at: DateTime<Utc>,
    ) -> Result<bool, CaptureError>;
}

#[async_trait]
pub trait CapturedTransactionSink: Send + Sync {
    async fn create_captured(
        &self,
        owner_id: Uuid,
        draft: ConfirmDraft,
    ) -> Result<Uuid, CaptureError>;
}

#[async_trait]
pub trait CategoryReader: Send + Sync {
    async fn catalog(&self) -> Result<Vec<CategoryEntry>, CaptureError>;
}

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub actor_id: Uuid,
    pub action: &'static str,
    pub target_id: Uuid,
    pub result: &'static str,
    pub occurred_at: DateTime<Utc>,
}

pub trait AuditSink: Send + Sync {
    fn record(&self, event: AuditEvent);
}

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}
