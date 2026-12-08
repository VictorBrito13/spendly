use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

use crate::features::goals::application::GoalView;
use crate::features::goals::domain::{
    Contribution, GoalChanges, GoalStatus, NewContribution, NewGoal,
};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Patch<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<'de, T> Deserialize<'de> for Patch<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateGoalRequest {
    pub name: String,
    pub target_amount: String,
    #[serde(default)]
    pub target_date: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateGoalRequest {
    pub fn into_new(self) -> Result<NewGoal, AppError> {
        Ok(NewGoal {
            name: self.name,
            target: parse_money(&self.target_amount)?,
            target_date: self
                .target_date
                .as_deref()
                .map(parse_optional_date)
                .transpose()?,
            note: self.note,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateGoalRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub target_amount: Option<String>,
    #[serde(default)]
    pub target_date: Patch<String>,
    #[serde(default)]
    pub note: Patch<String>,
    #[serde(default)]
    pub status: Option<String>,
}

impl UpdateGoalRequest {
    pub fn into_changes(self) -> Result<GoalChanges, AppError> {
        let target = match self.target_amount {
            Some(raw) => Some(parse_money(&raw)?),
            None => None,
        };
        let target_date = match self.target_date {
            Patch::Missing => None,
            Patch::Null => Some(None),
            Patch::Value(raw) => Some(Some(parse_date(&raw)?)),
        };
        let note = match self.note {
            Patch::Missing => None,
            Patch::Null => Some(None),
            Patch::Value(raw) => Some(Some(raw)),
        };
        let status = match self.status {
            Some(raw) => Some(
                GoalStatus::parse(raw.trim())
                    .ok_or_else(|| AppError::validation("status must be 'active' or 'archived'"))?,
            ),
            None => None,
        };
        Ok(GoalChanges {
            name: self.name,
            target,
            target_date,
            note,
            status,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateContributionRequest {
    pub amount: String,
    pub date: String,
    #[serde(default)]
    pub note: Option<String>,
}

impl CreateContributionRequest {
    pub fn into_new(self) -> Result<NewContribution, AppError> {
        Ok(NewContribution {
            amount: parse_money(&self.amount)?,
            date: parse_date(&self.date)?,
            note: self.note,
        })
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct ListGoalsQuery {
    #[serde(default)]
    pub include_archived: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ProgressResponse {
    pub saved: String,
    pub remaining: String,
    pub ratio_bps: u32,
    pub achieved: bool,
}

#[derive(Debug, Serialize)]
pub struct PaceResponse {
    pub months_left: u32,
    pub required_monthly: String,
    pub average_monthly: Option<String>,
    pub on_track: bool,
}

#[derive(Debug, Serialize)]
pub struct GoalResponse {
    pub id: Uuid,
    pub name: String,
    pub target_amount: String,
    pub target_date: Option<NaiveDate>,
    pub note: Option<String>,
    pub status: &'static str,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub progress: ProgressResponse,
    pub pace: Option<PaceResponse>,
    pub contributions_count: i64,
}

impl From<GoalView> for GoalResponse {
    fn from(view: GoalView) -> Self {
        Self {
            id: view.goal.id,
            name: view.goal.name,
            target_amount: view.goal.target.amount.to_string(),
            target_date: view.goal.target_date,
            note: view.goal.note,
            status: view.goal.status.as_str(),
            created_at: view.goal.created_at,
            updated_at: view.goal.updated_at,
            progress: ProgressResponse {
                saved: view.progress.saved.amount.to_string(),
                remaining: view.progress.remaining.amount.to_string(),
                ratio_bps: view.progress.ratio_bps,
                achieved: view.progress.achieved,
            },
            pace: view.pace.map(|pace| PaceResponse {
                months_left: pace.months_left,
                required_monthly: pace.required_monthly.amount.to_string(),
                average_monthly: pace.average_monthly.map(|m| m.amount.to_string()),
                on_track: pace.on_track,
            }),
            contributions_count: view.contributions_count,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListGoalsResponse {
    pub items: Vec<GoalResponse>,
}

#[derive(Debug, Serialize)]
pub struct ContributionResponse {
    pub id: Uuid,
    pub goal_id: Uuid,
    pub amount: String,
    pub date: NaiveDate,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<Contribution> for ContributionResponse {
    fn from(contribution: Contribution) -> Self {
        Self {
            id: contribution.id,
            goal_id: contribution.goal_id,
            amount: contribution.amount.amount.to_string(),
            date: contribution.date,
            note: contribution.note,
            created_at: contribution.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListContributionsResponse {
    pub items: Vec<ContributionResponse>,
}

pub fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id must be a valid UUID"))
}

pub fn parse_date(raw: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::validation("date must be in YYYY-MM-DD format"))
}

fn parse_optional_date(raw: &str) -> Result<NaiveDate, AppError> {
    parse_date(raw)
}

pub fn parse_money(raw: &str) -> Result<Money, AppError> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(AppError::validation("amount is required"));
    }
    let amount = Decimal::from_str(raw)
        .map_err(|_| AppError::validation("amount must be a decimal number"))?;
    Ok(Money::new(amount, Currency::Mxn))
}
