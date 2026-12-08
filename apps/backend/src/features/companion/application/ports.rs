use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::features::companion::domain::{CompanionError, Conversation, Message, Role};
use crate::shared::domain::money::Money;

#[derive(Debug, Clone)]
pub struct ChatTurn {
    pub role: Role,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub system: String,
    pub history: Vec<ChatTurn>,
    pub user: String,
}

/// Proposals exactly as the model returns them (unvalidated strings).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RawProposal {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub target_amount: Option<String>,
    #[serde(default)]
    pub target_date: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub goal_id: Option<String>,
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    pub date: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ChatReply {
    pub content: String,
    pub proposals: Vec<RawProposal>,
}

#[async_trait]
pub trait ChatProvider: Send + Sync {
    fn model(&self) -> &str;

    async fn complete(&self, request: ChatRequest) -> Result<ChatReply, CompanionError>;
}

#[async_trait]
pub trait ConversationRepository: Send + Sync {
    async fn create(&self, conversation: &Conversation) -> Result<(), CompanionError>;

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Conversation>, CompanionError>;

    async fn list(&self, owner_id: Uuid) -> Result<Vec<Conversation>, CompanionError>;

    async fn touch(
        &self,
        owner_id: Uuid,
        id: Uuid,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, CompanionError>;

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<bool, CompanionError>;
}

#[async_trait]
pub trait MessageRepository: Send + Sync {
    async fn append(&self, message: &Message) -> Result<(), CompanionError>;

    async fn list_for_conversation(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<Vec<Message>, CompanionError>;

    /// Last `limit` messages, returned in chronological order.
    async fn recent_for_context(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
        limit: usize,
    ) -> Result<Vec<Message>, CompanionError>;

    async fn count_for_conversation(
        &self,
        owner_id: Uuid,
        conversation_id: Uuid,
    ) -> Result<i64, CompanionError>;
}

#[derive(Debug, Clone)]
pub struct GoalContext {
    pub id: Uuid,
    pub name: String,
    pub saved: Money,
    pub target: Money,
    pub achieved: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PlanningContext {
    pub goals: Vec<GoalContext>,
    pub month_label: String,
    pub month_surplus: Option<Money>,
}

#[async_trait]
pub trait PlanningContextReader: Send + Sync {
    async fn context(
        &self,
        owner_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<PlanningContext, CompanionError>;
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
