mod dto;
mod handlers;

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::routing::{get, post};

use crate::features::investments::application::{InvestmentApplicationError, InvestmentsService};
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub use crate::features::auth::adapters::http::AuthUser;

pub fn router(service: Arc<InvestmentsService>) -> Router<AppState> {
    Router::new()
        .route(
            "/investments/operations",
            get(handlers::list_operations).post(handlers::create_operation),
        )
        .route(
            "/investments/operations/{id}",
            get(handlers::get_operation)
                .patch(handlers::update_operation)
                .delete(handlers::delete_operation),
        )
        .route(
            "/investments/conversions",
            post(handlers::create_conversion),
        )
        .route("/investments/portfolio", get(handlers::get_portfolio))
        .route(
            "/investments/portfolio/custodians",
            get(handlers::get_portfolio_by_custodian),
        )
        .layer(Extension(service))
}

impl From<InvestmentApplicationError> for AppError {
    fn from(error: InvestmentApplicationError) -> Self {
        match error {
            InvestmentApplicationError::NotFound => {
                AppError::not_found("investment_op_not_found", "investment operation not found")
            }
            InvestmentApplicationError::InsufficientPosition => AppError::conflict(
                "insufficient_position",
                "the operation would leave a negative position",
            ),
            InvestmentApplicationError::InvalidTransfer(message) => AppError::Validation {
                code: "invalid_transfer",
                message,
            },
            InvestmentApplicationError::InvalidOperation(message) => AppError::Validation {
                code: "invalid_operation",
                message,
            },
            InvestmentApplicationError::UnsupportedCurrency(message) => AppError::Validation {
                code: "unsupported_currency",
                message,
            },
            InvestmentApplicationError::AssetNotFound => AppError::Validation {
                code: "asset_not_found",
                message: "asset not found".into(),
            },
            InvestmentApplicationError::CustodianNotFound => AppError::Validation {
                code: "custodian_not_found",
                message: "custodian not found".into(),
            },
            InvestmentApplicationError::Forbidden => {
                AppError::forbidden("forbidden", "imported operations are read-only")
            }
            InvestmentApplicationError::Duplicate => AppError::conflict(
                "duplicate_operation",
                "an operation with that source and external id already exists",
            ),
            InvestmentApplicationError::Validation(message) => AppError::validation(message),
            InvestmentApplicationError::Internal => AppError::Internal,
        }
    }
}
