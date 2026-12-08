pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use adapters::persistence::{MySqlContributionRepository, MySqlGoalRepository};
use application::{SystemClock, TracingAuditSink};

pub use application::{GoalService, GoalView};

/// Builds the goals service for the shared `AppState`.
pub fn build(pool: MySqlPool) -> Arc<GoalService> {
    Arc::new(GoalService::new(
        Arc::new(MySqlGoalRepository::new(pool.clone())),
        Arc::new(MySqlContributionRepository::new(pool)),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
    ))
}
