mod dto;
mod handlers;

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::routing::get;

use crate::features::dashboards::application::DashboardsService;
use crate::features::dashboards::domain::DashboardsError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub fn router(service: Arc<DashboardsService>) -> Router<AppState> {
    Router::new()
        .route("/dashboard", get(handlers::get_dashboard))
        .route("/insights/savings", get(handlers::get_savings))
        .route("/insights/kpis", get(handlers::get_kpis))
        .route("/insights/forecast", get(handlers::get_forecast))
        .route(
            "/insights/forecast-params",
            get(handlers::get_forecast_params).put(handlers::save_forecast_params),
        )
        .layer(Extension(service))
}

impl From<DashboardsError> for AppError {
    fn from(error: DashboardsError) -> Self {
        match error {
            DashboardsError::InvalidPeriod(message) => AppError::Validation {
                code: "invalid_period",
                message,
            },
            DashboardsError::InvalidForecastParams(message) => AppError::Validation {
                code: "invalid_forecast_params",
                message,
            },
            DashboardsError::InsufficientHistory => AppError::Validation {
                code: "validation_error",
                message: "insufficient history for this indicator".to_string(),
            },
            DashboardsError::Forbidden => {
                AppError::forbidden("forbidden", "insufficient permissions")
            }
            DashboardsError::UpstreamUnavailable(message) => {
                tracing::error!(error = %message, "dashboard upstream unavailable");
                AppError::Internal
            }
            DashboardsError::Internal => AppError::Internal,
        }
    }
}
