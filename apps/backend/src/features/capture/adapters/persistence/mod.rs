use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{MySqlPool, Row};
use uuid::Uuid;

use crate::features::capture::application::ports::{
    CaptureLogRepository, CategoryEntry, CategoryReader, ExtractionLog,
};
use crate::features::capture::domain::{CaptureError, ExtractedDraft};

fn map_error(context: &str, error: sqlx::Error) -> CaptureError {
    tracing::error!(error = %error, context, "capture persistence error");
    CaptureError::Internal
}

pub struct MySqlCaptureLogRepository {
    pool: MySqlPool,
}

impl MySqlCaptureLogRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CaptureLogRepository for MySqlCaptureLogRepository {
    async fn record(&self, log: &ExtractionLog) -> Result<(), CaptureError> {
        let drafts = serde_json::to_string(&log.drafts).map_err(|error| {
            tracing::error!(%error, "failed to serialize capture drafts");
            CaptureError::Internal
        })?;
        sqlx::query(
            r#"INSERT INTO capture_extractions
               (id, owner_id, model, elapsed_ms, image_bytes, mime, drafts,
                accepted_count, committed_at, created_at)
               VALUES (?, ?, ?, ?, ?, ?, CAST(? AS JSON), ?, ?, ?)"#,
        )
        .bind(log.id)
        .bind(log.owner_id)
        .bind(&log.model)
        .bind(log.elapsed_ms)
        .bind(log.image_bytes)
        .bind(&log.mime)
        .bind(drafts)
        .bind(log.accepted_count)
        .bind(log.committed_at)
        .bind(log.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("capture.insert", e))?;
        Ok(())
    }

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<ExtractionLog>, CaptureError> {
        let row = sqlx::query(
            r#"SELECT id, owner_id, model, elapsed_ms, image_bytes, mime,
                      CAST(drafts AS CHAR) AS drafts,
                      accepted_count, committed_at, created_at
               FROM capture_extractions
               WHERE id = ? AND owner_id = ?"#,
        )
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("capture.find", e))?;

        let Some(row) = row else {
            return Ok(None);
        };

        let raw_drafts: String = row
            .try_get("drafts")
            .map_err(|e| map_error("capture.drafts", e))?;
        let drafts: Vec<ExtractedDraft> = serde_json::from_str(&raw_drafts).map_err(|error| {
            tracing::error!(%error, "failed to deserialize capture drafts");
            CaptureError::Internal
        })?;

        Ok(Some(ExtractionLog {
            id: row.try_get("id").map_err(|e| map_error("capture.id", e))?,
            owner_id: row
                .try_get("owner_id")
                .map_err(|e| map_error("capture.owner_id", e))?,
            model: row
                .try_get("model")
                .map_err(|e| map_error("capture.model", e))?,
            elapsed_ms: row
                .try_get("elapsed_ms")
                .map_err(|e| map_error("capture.elapsed_ms", e))?,
            image_bytes: row
                .try_get("image_bytes")
                .map_err(|e| map_error("capture.image_bytes", e))?,
            mime: row
                .try_get("mime")
                .map_err(|e| map_error("capture.mime", e))?,
            drafts,
            accepted_count: row
                .try_get("accepted_count")
                .map_err(|e| map_error("capture.accepted_count", e))?,
            committed_at: row
                .try_get("committed_at")
                .map_err(|e| map_error("capture.committed_at", e))?,
            created_at: row
                .try_get("created_at")
                .map_err(|e| map_error("capture.created_at", e))?,
        }))
    }

    async fn mark_committed(
        &self,
        owner_id: Uuid,
        id: Uuid,
        accepted_count: i64,
        committed_at: DateTime<Utc>,
    ) -> Result<bool, CaptureError> {
        let result = sqlx::query(
            r#"UPDATE capture_extractions
               SET accepted_count = ?, committed_at = ?
               WHERE id = ? AND owner_id = ? AND committed_at IS NULL"#,
        )
        .bind(accepted_count)
        .bind(committed_at)
        .bind(id)
        .bind(owner_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("capture.mark_committed", e))?;

        Ok(result.rows_affected() > 0)
    }
}

pub struct MySqlCategoryReader {
    pool: MySqlPool,
}

impl MySqlCategoryReader {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CategoryReader for MySqlCategoryReader {
    async fn catalog(&self) -> Result<Vec<CategoryEntry>, CaptureError> {
        let rows = sqlx::query("SELECT id, name FROM categories ORDER BY name")
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_error("capture.categories", e))?;

        rows.into_iter()
            .map(|row| {
                Ok(CategoryEntry {
                    id: row.try_get("id").map_err(|e| map_error("category.id", e))?,
                    name: row
                        .try_get("name")
                        .map_err(|e| map_error("category.name", e))?,
                })
            })
            .collect()
    }
}
