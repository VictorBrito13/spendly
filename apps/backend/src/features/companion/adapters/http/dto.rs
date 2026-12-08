use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::companion::application::service::ConversationSummary;
use crate::features::companion::domain::{Conversation, Message, Proposal};
use crate::shared::error::AppError;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateConversationRequest {
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SendMessageRequest {
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ConversationResponse {
    pub id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Conversation> for ConversationResponse {
    fn from(conversation: Conversation) -> Self {
        Self {
            id: conversation.id,
            title: conversation.title,
            created_at: conversation.created_at,
            updated_at: conversation.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ConversationSummaryResponse {
    pub id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub message_count: i64,
}

impl From<ConversationSummary> for ConversationSummaryResponse {
    fn from(summary: ConversationSummary) -> Self {
        Self {
            id: summary.conversation.id,
            title: summary.conversation.title,
            created_at: summary.conversation.created_at,
            updated_at: summary.conversation.updated_at,
            message_count: summary.message_count,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListConversationsResponse {
    pub items: Vec<ConversationSummaryResponse>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProposalResponse {
    Goal {
        name: String,
        target_amount: String,
        target_date: Option<NaiveDate>,
        note: Option<String>,
    },
    Contribution {
        goal_id: Uuid,
        goal_name: String,
        amount: String,
        date: NaiveDate,
    },
}

impl From<Proposal> for ProposalResponse {
    fn from(proposal: Proposal) -> Self {
        match proposal {
            Proposal::Goal {
                name,
                target_amount,
                target_date,
                note,
            } => Self::Goal {
                name,
                target_amount: target_amount.amount.to_string(),
                target_date,
                note,
            },
            Proposal::Contribution {
                goal_id,
                goal_name,
                amount,
                date,
            } => Self::Contribution {
                goal_id,
                goal_name,
                amount: amount.amount.to_string(),
                date,
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub id: Uuid,
    pub role: &'static str,
    pub content: String,
    pub proposals: Vec<ProposalResponse>,
    pub created_at: DateTime<Utc>,
}

impl From<Message> for MessageResponse {
    fn from(message: Message) -> Self {
        Self {
            id: message.id,
            role: message.role.as_str(),
            content: message.content,
            proposals: message
                .proposals
                .into_iter()
                .map(ProposalResponse::from)
                .collect(),
            created_at: message.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListMessagesResponse {
    pub items: Vec<MessageResponse>,
}

#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    pub message: MessageResponse,
    pub proposals: Vec<ProposalResponse>,
    pub warnings: Vec<String>,
}

pub fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id must be a valid UUID"))
}
