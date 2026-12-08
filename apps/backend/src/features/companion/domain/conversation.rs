use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::domain::money::Money;

pub const MAX_TITLE_CHARS: usize = 120;
pub const MAX_MESSAGE_CHARS: usize = 4000;
pub const MAX_USER_MESSAGE_CHARS: usize = 2000;

#[derive(Debug, Clone)]
pub struct Conversation {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

impl Role {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "assistant" => Some(Self::Assistant),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub conversation_id: Uuid,
    pub role: Role,
    pub content: String,
    pub proposals: Vec<Proposal>,
    pub created_at: DateTime<Utc>,
}

/// A validated, actionable draft. `kind` is serialized as a tagged union:
/// `{"kind":"goal",...}` or `{"kind":"contribution",...}`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Proposal {
    Goal {
        name: String,
        target_amount: Money,
        target_date: Option<chrono::NaiveDate>,
        note: Option<String>,
    },
    Contribution {
        goal_id: Uuid,
        goal_name: String,
        amount: Money,
        date: chrono::NaiveDate,
    },
}

impl Proposal {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Goal { .. } => "goal",
            Self::Contribution { .. } => "contribution",
        }
    }
}

pub fn derive_title(content: &str) -> String {
    let trimmed = content.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 60 {
        return trimmed.to_string();
    }
    let mut title: String = chars.into_iter().take(60).collect();
    title.push('…');
    title
}

pub fn validate_user_content(
    content: &str,
    max_chars: usize,
) -> Result<String, super::error::CompanionError> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(super::error::CompanionError::Validation(
            "message content is required".into(),
        ));
    }
    let max_chars = max_chars.max(1);
    if trimmed.chars().count() > max_chars {
        return Err(super::error::CompanionError::Validation(format!(
            "message must be at most {max_chars} characters"
        )));
    }
    Ok(trimmed.to_string())
}
