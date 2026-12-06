mod dto;
mod extract;
mod handlers;

use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRef, FromRequestParts};
use axum::routing::get;

use crate::features::auth::adapters::http::AuthUser;
use crate::features::transactions::application::TransactionService;
use crate::features::transactions::domain::TransactionError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub fn router() -> Router<AppState> {
    router_with_state::<AppState>()
}

pub fn router_with_state<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    Router::new()
        .route(
            "/transactions",
            get(handlers::list::<S>).post(handlers::create::<S>),
        )
        .route(
            "/transactions/{id}",
            get(handlers::get::<S>)
                .patch(handlers::update::<S>)
                .delete(handlers::delete::<S>),
        )
}

impl From<TransactionError> for AppError {
    fn from(err: TransactionError) -> Self {
        match err {
            TransactionError::NotFound => {
                AppError::not_found("transaction_not_found", "transaction not found")
            }
            TransactionError::InvalidTransfer(message) => AppError::Validation {
                code: "invalid_transfer",
                message,
            },
            TransactionError::Validation(message) => AppError::Validation {
                code: "validation_error",
                message,
            },
            TransactionError::Locked => AppError::conflict(
                "transaction_locked",
                "imported transactions only allow category and note edits",
            ),
            TransactionError::DuplicateExternalId => AppError::conflict(
                "duplicate_external_id",
                "a transaction with that source and external id already exists",
            ),
            TransactionError::InvalidReference => AppError::Validation {
                code: "invalid_reference",
                message: "unknown category or custodian reference".into(),
            },
            TransactionError::Internal => AppError::Internal,
        }
    }
}

impl FromRef<AppState> for Arc<TransactionService> {
    fn from_ref(state: &AppState) -> Self {
        state.transactions.clone()
    }
}
