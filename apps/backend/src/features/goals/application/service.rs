use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::ports::{
    AuditEvent, AuditSink, Clock, ContributionRepository, GoalRepository,
    MAX_CONTRIBUTIONS_RETURNED,
};
use crate::features::goals::domain::{
    Contribution, Goal, GoalChanges, GoalError, GoalStatus, NewContribution, NewGoal, Pace,
    Progress, build_contribution, compute_pace, compute_progress, mxn, normalize_name,
    normalize_note,
};
use crate::shared::request_id;

/// A goal plus its derived progress/pace, as exposed to the API.
#[derive(Debug, Clone)]
pub struct GoalView {
    pub goal: Goal,
    pub progress: Progress,
    pub pace: Option<Pace>,
    pub contributions_count: i64,
}

pub struct GoalService {
    goals: Arc<dyn GoalRepository>,
    contributions: Arc<dyn ContributionRepository>,
    clock: Arc<dyn Clock>,
    audit: Arc<dyn AuditSink>,
}

impl GoalService {
    pub fn new(
        goals: Arc<dyn GoalRepository>,
        contributions: Arc<dyn ContributionRepository>,
        clock: Arc<dyn Clock>,
        audit: Arc<dyn AuditSink>,
    ) -> Self {
        Self {
            goals,
            contributions,
            clock,
            audit,
        }
    }

    pub async fn create(&self, owner_id: Uuid, input: NewGoal) -> Result<GoalView, GoalError> {
        let now = self.clock.now();
        let goal = Goal {
            id: Uuid::new_v4(),
            owner_id,
            name: normalize_name(&input.name)?,
            target: input.target,
            target_date: input.target_date,
            note: normalize_note(input.note)?,
            status: GoalStatus::Active,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        goal.validate()?;
        self.goals.create(&goal).await?;
        self.record(owner_id, "goal.created", goal.id, now);
        self.view(goal).await
    }

    pub async fn list(
        &self,
        owner_id: Uuid,
        include_archived: bool,
    ) -> Result<Vec<GoalView>, GoalError> {
        let goals = self.goals.list(owner_id, include_archived).await?;
        let mut views = Vec::with_capacity(goals.len());
        for goal in goals {
            views.push(self.view(goal).await?);
        }
        Ok(views)
    }

    pub async fn get(&self, owner_id: Uuid, id: Uuid) -> Result<GoalView, GoalError> {
        let goal = self
            .goals
            .find(owner_id, id)
            .await?
            .ok_or(GoalError::NotFound)?;
        self.view(goal).await
    }

    pub async fn update(
        &self,
        owner_id: Uuid,
        id: Uuid,
        changes: GoalChanges,
    ) -> Result<GoalView, GoalError> {
        let current = self
            .goals
            .find(owner_id, id)
            .await?
            .ok_or(GoalError::NotFound)?;

        let mut updated = current;
        if let Some(name) = changes.name {
            updated.name = normalize_name(&name)?;
        }
        if let Some(target) = changes.target {
            updated.target = target;
        }
        if let Some(target_date) = changes.target_date {
            updated.target_date = target_date;
        }
        if let Some(note) = changes.note {
            updated.note = normalize_note(note)?;
        }
        if let Some(status) = changes.status {
            updated.status = status;
        }
        updated.updated_at = self.clock.now();
        updated.validate()?;

        if !self.goals.update(owner_id, &updated).await? {
            return Err(GoalError::NotFound);
        }
        self.record(owner_id, "goal.updated", updated.id, updated.updated_at);
        self.view(updated).await
    }

    pub async fn delete(&self, owner_id: Uuid, id: Uuid) -> Result<(), GoalError> {
        let now = self.clock.now();
        let deleted = self.goals.soft_delete(owner_id, id, now, now).await?;
        if !deleted {
            return Err(GoalError::NotFound);
        }
        self.record(owner_id, "goal.deleted", id, now);
        Ok(())
    }

    pub async fn add_contribution(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        input: NewContribution,
    ) -> Result<Contribution, GoalError> {
        let now = self.clock.now();
        let goal = self
            .goals
            .find(owner_id, goal_id)
            .await?
            .ok_or(GoalError::NotFound)?;
        if !goal.is_active() {
            return Err(GoalError::GoalArchived);
        }

        let contribution = build_contribution(owner_id, goal_id, input, now)?;
        self.contributions.create(&contribution).await?;
        self.record(owner_id, "goal.contribution.added", contribution.id, now);
        Ok(contribution)
    }

    pub async fn list_contributions(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
    ) -> Result<Vec<Contribution>, GoalError> {
        self.goals
            .find(owner_id, goal_id)
            .await?
            .ok_or(GoalError::NotFound)?;
        self.contributions
            .list_for_goal(owner_id, goal_id, MAX_CONTRIBUTIONS_RETURNED)
            .await
    }

    pub async fn delete_contribution(
        &self,
        owner_id: Uuid,
        goal_id: Uuid,
        contribution_id: Uuid,
    ) -> Result<(), GoalError> {
        self.goals
            .find(owner_id, goal_id)
            .await?
            .ok_or(GoalError::NotFound)?;
        let now = self.clock.now();
        let deleted = self
            .contributions
            .soft_delete(owner_id, goal_id, contribution_id, now)
            .await?;
        if !deleted {
            return Err(GoalError::ContributionNotFound);
        }
        self.record(owner_id, "goal.contribution.deleted", contribution_id, now);
        Ok(())
    }

    async fn view(&self, goal: Goal) -> Result<GoalView, GoalError> {
        let saved_amount = self
            .contributions
            .saved_total(goal.owner_id, goal.id)
            .await?;
        let contributions_count = self
            .contributions
            .count_for_goal(goal.owner_id, goal.id)
            .await?;
        let saved = mxn(saved_amount);
        let progress = compute_progress(&goal.target, &saved)?;
        let pace = compute_pace(
            &goal.target,
            &saved,
            goal.target_date,
            goal.created_at,
            self.clock.now(),
        )?;

        Ok(GoalView {
            goal,
            progress,
            pace,
            contributions_count,
        })
    }

    fn record(&self, actor_id: Uuid, action: &'static str, target_id: Uuid, at: DateTime<Utc>) {
        self.audit.record(AuditEvent {
            actor_id,
            action,
            target_id,
            result: "success",
            occurred_at: at,
        });
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: AuditEvent) {
        tracing::info!(
            actor_id = %event.actor_id,
            action = event.action,
            target_id = %event.target_id,
            result = event.result,
            occurred_at = %event.occurred_at,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "goal audit event"
        );
    }
}
