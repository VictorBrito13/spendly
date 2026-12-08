use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

use super::error::GoalError;

pub const MAX_NAME_CHARS: usize = 120;
pub const MAX_NOTE_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalStatus {
    Active,
    Archived,
}

impl GoalStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

/// A savings goal. `progress` and `pace` are derived, never stored.
#[derive(Debug, Clone)]
pub struct Goal {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub name: String,
    pub target: Money,
    pub target_date: Option<NaiveDate>,
    pub note: Option<String>,
    pub status: GoalStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Goal {
    pub fn is_active(&self) -> bool {
        self.status == GoalStatus::Active
    }

    pub fn validate(&self) -> Result<(), GoalError> {
        validate_target(&self.target)?;

        let name = self.name.trim();
        if name.is_empty() {
            return Err(GoalError::Validation("name is required".into()));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(GoalError::Validation(format!(
                "name must be at most {MAX_NAME_CHARS} characters"
            )));
        }
        if let Some(note) = &self.note {
            if note.chars().count() > MAX_NOTE_CHARS {
                return Err(GoalError::Validation(format!(
                    "note must be at most {MAX_NOTE_CHARS} characters"
                )));
            }
        }
        if let Some(target_date) = self.target_date {
            // Creating a goal with a deadline in the past is rejected; after the
            // fact the user may keep a passed deadline (it just shows as overdue).
            if target_date < self.created_at.date_naive() {
                return Err(GoalError::Validation(
                    "target_date cannot be before the goal was created".into(),
                ));
            }
        }
        Ok(())
    }
}

pub fn validate_target(target: &Money) -> Result<(), GoalError> {
    if target.amount <= rust_decimal::Decimal::ZERO {
        return Err(GoalError::Validation(
            "target_amount must be greater than zero".into(),
        ));
    }
    if target.currency != Currency::Mxn {
        return Err(GoalError::Validation(
            "only MXN is supported in this version".into(),
        ));
    }
    if target.amount.scale() > 2 {
        return Err(GoalError::Validation(
            "MXN amounts support at most 2 decimal places".into(),
        ));
    }
    Ok(())
}

pub fn normalize_name(raw: &str) -> Result<String, GoalError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(GoalError::Validation("name is required".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(GoalError::Validation(format!(
            "name must be at most {MAX_NAME_CHARS} characters"
        )));
    }
    Ok(name.to_string())
}

pub fn normalize_note(raw: Option<String>) -> Result<Option<String>, GoalError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let note = raw.trim();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(GoalError::Validation(format!(
            "note must be at most {MAX_NOTE_CHARS} characters"
        )));
    }
    Ok(if note.is_empty() {
        None
    } else {
        Some(note.to_string())
    })
}

#[derive(Debug, Clone)]
pub struct NewGoal {
    pub name: String,
    pub target: Money,
    pub target_date: Option<NaiveDate>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct GoalChanges {
    pub name: Option<String>,
    pub target: Option<Money>,
    pub target_date: Option<Option<NaiveDate>>,
    pub note: Option<Option<String>>,
    pub status: Option<GoalStatus>,
}
