mod dto;
mod extract;
mod handlers;

use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, FromRequestParts};
use axum::routing::{delete, get};

use crate::features::auth::adapters::http::AuthUser;
use crate::features::companion::application::CompanionService;
use crate::features::companion::domain::CompanionError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    router_with_state::<AppState>()
}

pub fn router_with_state<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    Router::new()
        .route(
            "/companion/conversations",
            get(handlers::list_conversations::<S>).post(handlers::create_conversation::<S>),
        )
        .route(
            "/companion/conversations/{id}",
            delete(handlers::delete_conversation::<S>),
        )
        .route(
            "/companion/conversations/{id}/messages",
            get(handlers::list_messages::<S>).post(handlers::send_message::<S>),
        )
}

impl From<CompanionError> for AppError {
    fn from(err: CompanionError) -> Self {
        match err {
            CompanionError::NotFound => {
                AppError::not_found("companion_conversation_not_found", "conversation not found")
            }
            CompanionError::Unavailable => AppError::service_unavailable(
                "companion_unavailable",
                "the companion is not configured on this server",
            ),
            CompanionError::ProviderFailed | CompanionError::InvalidOutput => {
                AppError::bad_gateway(
                    "companion_provider_failed",
                    "the companion provider could not answer",
                )
            }
            CompanionError::RateLimited => AppError::too_many_requests(
                "companion_rate_limited",
                "too many companion messages, please try again later",
            ),
            CompanionError::Validation(message) => AppError::Validation {
                code: "validation_error",
                message,
            },
            CompanionError::Internal => AppError::Internal,
        }
    }
}

impl FromRef<AppState> for Arc<CompanionService> {
    fn from_ref(state: &AppState) -> Self {
        state.companion.clone()
    }
}
