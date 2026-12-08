use std::str::FromStr;

use chrono::{DateTime, Days, NaiveDate, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::shared::domain::money::{Currency, Money};

use super::error::GoalError;
use super::goal::normalize_note;

/// Money the user has allocated toward a goal. This is deliberately **not** a
/// transaction: saving toward a goal usually keeps the money in the same
/// custodian, so a contribution must never count as spending or income.
#[derive(Debug, Clone)]
pub struct Contribution {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub goal_id: Uuid,
    pub amount: Money,
    pub date: NaiveDate,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Contribution {
    pub fn validate(&self, today: NaiveDate) -> Result<(), GoalError> {
        if self.amount.amount <= Decimal::ZERO {
            return Err(GoalError::Validation(
                "amount must be greater than zero".into(),
            ));
        }
        if self.amount.currency != Currency::Mxn {
            return Err(GoalError::Validation(
                "only MXN is supported in this version".into(),
            ));
        }
        if self.amount.amount.scale() > 2 {
            return Err(GoalError::Validation(
                "MXN amounts support at most 2 decimal places".into(),
            ));
        }
        let upper_bound = today.checked_add_days(Days::new(1)).unwrap_or(today);
        if self.date > upper_bound {
            return Err(GoalError::Validation("date cannot be in the future".into()));
        }
        if let Some(note) = &self.note {
            if note.chars().count() > super::goal::MAX_NOTE_CHARS {
                return Err(GoalError::Validation(format!(
                    "note must be at most {} characters",
                    super::goal::MAX_NOTE_CHARS
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct NewContribution {
    pub amount: Money,
    pub date: NaiveDate,
    pub note: Option<String>,
}

pub fn parse_amount(raw: &str) -> Result<Money, GoalError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(GoalError::Validation("amount is required".into()));
    }
    let amount = Decimal::from_str(raw)
        .map_err(|_| GoalError::Validation("amount must be a decimal number".into()))?;
    Ok(Money::new(amount, Currency::Mxn))
}

pub fn build_contribution(
    owner_id: Uuid,
    goal_id: Uuid,
    input: NewContribution,
    now: DateTime<Utc>,
) -> Result<Contribution, GoalError> {
    let contribution = Contribution {
        id: Uuid::new_v4(),
        owner_id,
        goal_id,
        amount: input.amount,
        date: input.date,
        note: normalize_note(input.note)?,
        created_at: now,
        deleted_at: None,
    };
    contribution.validate(now.date_naive())?;
    Ok(contribution)
}
