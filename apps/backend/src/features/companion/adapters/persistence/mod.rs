use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{MySqlPool, Row};
use uuid::Uuid;

use crate::features::companion::application::ports::{ConversationRepository, MessageRepository};
use crate::features::companion::domain::{CompanionError, Conversation, Message, Proposal, Role};

fn map_error(context: &str, error: sqlx::Error) -> CompanionError {
    tracing::error!(error = %error, context, "companion persistence error");
    CompanionError::Internal
}

fn conversation_from_row(row: sqlx::mysql::MySqlRow) -> Result<Conversation, CompanionError> {
    Ok(Conversation {
        id: row
            .try_get("id")
            .map_err(|e| map_error("conversation.id", e))?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|e| map_error("conversation.owner_id", e))?,
        title: row
            .try_get("title")
            .map_err(|e| map_error("conversation.title", e))?,
        created_at: row
            .try_get("created_at")
            .map_err(|e| map_error("conversation.created_at", e))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|e| map_error("conversation.updated_at", e))?,
        deleted_at: row
            .try_get("deleted_at")
            .map_err(|e| map_error("conversation.deleted_at", e))?,
    })
}

fn message_from_row(row: sqlx::mysql::MySqlRow) -> Result<Message, CompanionError> {
    let role: String = row
        .try_get("role")
        .map_err(|e| map_error("message.role", e))?;
    let proposals_json: Option<String> = row
        .try_get("proposals")
        .map_err(|e| map_error("message.proposals", e))?;
    let proposals: Vec<Proposal> = match proposals_json {
        Some(raw) => serde_json::from_str(&raw).map_err(|error| {
            tracing::error!(%error, "failed to deserialize companion proposals");
            CompanionError::Internal
        })?,
        None => Vec::new(),
    };

    Ok(Message {
        id: row.try_get("id").map_err(|e| map_error("message.id", e))?,
        owner_id: row
            .try_get("owner_id")
            .map_err(|e| map_error("message.owner_id", e))?,
        conversation_id: row
            .try_get("conversation_id")
            .map_err(|e| map_error("message.conversation_id", e))?,
        role: Role::parse(&role).ok_or_else(|| {
            tracing::error!(value = %role, "unknown companion message role");
            CompanionError::Internal
        })?,
        content: row
            .try_get("content")
            .map_err(|e| map_error("message.content", e))?,
        proposals,
        created_at: row
            .try_get("created_at")
            .map_err(|e| map_error("message.created_at", e))?,
    })
}

pub struct MySqlConversationRepository {
    pool: MySqlPool,
}

impl MySqlConversationRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ConversationRepository for MySqlConversationRepository {
    async fn create(&self, conversation: &Conversation) -> Result<(), CompanionError> {
        sqlx::query(
            r#"INSERT INTO planning_conversations
               (id, owner_id, title, created_at, updated_at, deleted_at)
               VALUES (?, ?, ?, ?, ?, NULL)"#,
        )
        .bind(conversation.id)
        .bind(conversation.owner_id)
        .bind(&conversation.title)
        .bind(conversation.created_at)
        .bind(conversation.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("conversation.insert", e))?;
        Ok(())
    }

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Conversation>, CompanionError> {
        let row = sqlx::query(
            r#"SELECT id, owner_id, title, created_at, updated_at, deleted_at
               FROM planning_conversations
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
        )
        .bind(id)
        .bind(owner_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_error("conversation.find", e))?;

        row.map(conversation_from_row).transpose()
    }

    async fn list(&self, owner_id: Uuid) -> Result<Vec<Conversation>, CompanionError> {
        let rows = sqlx::query(
            r#"SELECT id, owner_id, title, created_at, updated_at, deleted_at
               FROM planning_conversations
               WHERE owner_id = ? AND deleted_at IS NULL
               ORDER BY updated_at DESC, id DESC
               LIMIT 50"#,
        )
        .bind(owner_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("conversation.list", e))?;

        rows.into_iter().map(conversation_from_row).collect()
    }

    async fn touch(
        &self,
        owner_id: Uuid,
        id: Uuid,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, CompanionError> {
        let result = sqlx::query(
            r#"UPDATE planning_conversations
               SET updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
        )
        .bind(updated_at)
        .bind(id)
        .bind(owner_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("conversation.touch", e))?;
        Ok(result.rows_affected() > 0)
    }

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<bool, CompanionError> {
        let result = sqlx::query(
            r#"UPDATE planning_conversations
               SET deleted_at = ?, updated_at = ?
               WHERE id = ? AND owner_id = ? AND deleted_at IS NULL"#,
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .bind(owner_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("conversation.soft_delete", e))?;
        Ok(result.rows_affected() > 0)
    }
}

pub struct MySqlMessageRepository {
    pool: MySqlPool,
}

impl MySqlMessageRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MessageRepository for MySqlMessageRepository {
    async fn append(&self, message: &Message) -> Result<(), CompanionError> {
        let proposals = if message.proposals.is_empty() {
            None
        } else {
            Some(serde_json::to_string(&message.proposals).map_err(|error| {
                tracing::error!(%error, "failed to serialize companion proposals");
                CompanionError::Internal
            })?)
        };
        sqlx::query(
            r#"INSERT INTO planning_messages
               (id, owner_id, conversation_id, role, content, proposals, created_at)
               VALUES (?, ?, ?, ?, ?, CAST(? AS JSON), ?)"#,
        )
        .bind(message.id)
        .bind(message.owner_id)
        .bind(message.conversation_id)
        .bind(message.role.as_str())
        .bind(&message.content)
        .bind(proposals)
        .bind(message.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| map_error("message.insert", e))?;
        Ok(())
    }

    async fn list_for_conversation(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Vec<Message>, CompanionError> {
        let rows = sqlx::query(
            r#"SELECT id, owner_id, conversation_id, role, content,
                      CAST(proposals AS CHAR) AS proposals, created_at
               FROM planning_messages
               WHERE owner_id = ? AND conversation_id = ?
               ORDER BY created_at ASC, id ASC"#,
        )
        .bind(owner_id)
        .bind(conversation_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("message.list", e))?;

        rows.into_iter().map(message_from_row).collect()
    }

    async fn recent_for_context(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
        limit: usize,
    ) -> Result<Vec<Message>, CompanionError> {
        let rows = sqlx::query(
            r#"SELECT id, owner_id, conversation_id, role, content,
                      CAST(proposals AS CHAR) AS proposals, created_at
               FROM planning_messages
               WHERE owner_id = ? AND conversation_id = ?
               ORDER BY created_at DESC, id DESC
               LIMIT ?"#,
        )
        .bind(owner_id)
        .bind(conversation_id)
        .bind(i64::try_from(limit).unwrap_or(20))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_error("message.recent", e))?;

        let mut messages: Vec<Message> = rows
            .into_iter()
            .map(message_from_row)
            .collect::<Result<_, _>>()?;
        messages.reverse();
        Ok(messages)
    }

    async fn count_for_conversation(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<i64, CompanionError> {
        let count: i64 = sqlx::query_scalar(
            r#"SELECT CAST(COUNT(*) AS SIGNED)
               FROM planning_messages
               WHERE owner_id = ? AND conversation_id = ?"#,
        )
        .bind(owner_id)
        .bind(conversation_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_error("message.count", e))?;
        Ok(count)
    }
}
