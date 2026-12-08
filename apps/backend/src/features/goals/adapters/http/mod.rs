mod dto;
mod extract;
mod handlers;

use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, FromRequestParts};
use axum::routing::{delete, get};

use crate::features::auth::adapters::http::AuthUser;
use crate::features::goals::application::GoalService;
use crate::features::goals::domain::GoalError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    router_with_state::<AppState>()
}

pub fn router_with_state<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    Router::new()
        .route(
            "/goals",
            get(handlers::list::<S>).post(handlers::create::<S>),
        )
        .route(
            "/goals/{id}",
            get(handlers::get::<S>)
                .patch(handlers::update::<S>)
                .delete(handlers::delete::<S>),
        )
        .route(
            "/goals/{id}/contributions",
            get(handlers::list_contributions::<S>).post(handlers::add_contribution::<S>),
        )
        .route(
            "/goals/{id}/contributions/{contribution_id}",
            delete(handlers::delete_contribution::<S>),
        )
}

impl From<GoalError> for AppError {
    fn from(err: GoalError) -> Self {
        match err {
            GoalError::NotFound => AppError::not_found("goal_not_found", "goal not found"),
            GoalError::ContributionNotFound => {
                AppError::not_found("contribution_not_found", "contribution not found")
            }
            GoalError::GoalArchived => AppError::conflict(
                "goal_archived",
                "archived goals accept no new contributions",
            ),
            GoalError::Validation(message) => AppError::Validation {
                code: "validation_error",
                message,
            },
            GoalError::Internal => AppError::Internal,
        }
    }
}

impl FromRef<AppState> for Arc<GoalService> {
    fn from_ref(state: &AppState) -> Self {
        state.goals.clone()
    }
}
