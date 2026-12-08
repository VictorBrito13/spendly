use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::features::goals::domain::{Contribution, Goal, GoalError};

pub const MAX_CONTRIBUTIONS_RETURNED: u32 = 500;

#[async_trait]
pub trait GoalRepository: Send + Sync {
    async fn create(&self, goal: &Goal) -> Result<(), GoalError>;

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Goal>, GoalError>;

    async fn list(&self, owner_id: Uuid, include_archived: bool) -> Result<Vec<Goal>, GoalError>;

    async fn update(&self, owner_id: Uuid, goal: &Goal) -> Result<bool, GoalError>;

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, GoalError>;
}

#[async_trait]
pub trait ContributionRepository: Send + Sync {
    async fn create(&self, contribution: &Contribution) -> Result<(), GoalError>;

    async fn find(&self, owner_id: Uuid, id: Uuid) -> Result<Option<Contribution>, GoalError>;

    async fn list_for_goal(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        limit: u32,
    ) -> Result<Vec<Contribution>, GoalError>;

    async fn saved_total(&self, owner_id: Uuid, goal_id: Uuid) -> Result<Decimal, GoalError>;

    async fn count_for_goal(&self, owner_id: Uuid, goal_id: Uuid) -> Result<i64, GoalError>;

    async fn soft_delete(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        id: Uuid,
        deleted_at: DateTime<Utc>,
    ) -> Result<bool, GoalError>;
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
