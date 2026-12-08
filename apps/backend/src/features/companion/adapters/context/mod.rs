use std::sync::Arc;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::features::companion::application::ports::{
    GoalContext, PlanningContext, PlanningContextReader,
};
use crate::features::companion::domain::CompanionError;
use crate::features::dashboards::application::DashboardsService;
use crate::features::goals::application::GoalService;

/// Composes the read-only planning context from the goals and dashboards services.
/// No formulas are duplicated here.
pub struct GoalsDashboardsContextReader {
    goals: Arc<GoalService>,
    dashboards: Arc<DashboardsService>,
}

impl GoalsDashboardsContextReader {
    pub fn new(goals: Arc<GoalService>, dashboards: Arc<DashboardsService>) -> Self {
        Self { goals, dashboards }
    }
}

#[async_trait]
impl PlanningContextReader for GoalsDashboardsContextReader {
    async fn context(
        &self,
        owner_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<PlanningContext, CompanionError> {
        let views = self.goals.list(owner_id, false).await.map_err(|error| {
            tracing::warn!(%error, "failed to load goals for companion context");
            CompanionError::Internal
        })?;
        let goals = views
            .into_iter()
            .map(|view| GoalContext {
                id: view.goal.id,
                name: view.goal.name,
                saved: view.progress.saved,
                target: view.goal.target,
                achieved: view.progress.achieved,
            })
            .collect();

        let month = self.dashboards.current_month();
        let dashboard = self
            .dashboards
            .get_dashboard(owner_id, month)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "failed to load surplus for companion context");
                CompanionError::Internal
            })?;
        let month_surplus = if dashboard.summary.has_data {
            Some(dashboard.summary.surplus)
        } else {
            None
        };

        Ok(PlanningContext {
            goals,
            month_label: now.format("%Y-%m").to_string(),
            month_surplus,
        })
    }
}

/// Empty context for app states that never exercise the companion (tests).
pub struct EmptyContextReader;

#[async_trait]
impl PlanningContextReader for EmptyContextReader {
    async fn context(
        &self,
        _owner_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<PlanningContext, CompanionError> {
        Ok(PlanningContext {
            goals: Vec::new(),
            month_label: now.format("%Y-%m").to_string(),
            month_surplus: None,
        })
    }
}
