pub mod dto;
mod handlers;

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, http::StatusCode};
use serde_json::json;

use crate::features::prices::application::PricesService;
use crate::shared::error::AppError;
use crate::shared::request_id;
use crate::shared::state::AppState;

/// Feature router. `prices` is injected as an axum `Extension` so the merge agent
/// can mount it without this module touching `shared/state.rs`.
pub fn router(prices: Arc<PricesService>) -> Router<AppState> {
    Router::new()
        .route("/prices/refresh", post(handlers::refresh))
        .route(
            "/prices/snapshots",
            post(handlers::create_snapshot).put(handlers::upsert_snapshot),
        )
        .route("/prices/latest", get(handlers::latest))
        .route("/prices/fx", get(handlers::fx))
        .layer(Extension(prices))
}

#[derive(Debug)]
pub enum PriceApiError {
    App(AppError),
    ServiceUnavailable { code: &'static str, message: String },
}

impl From<AppError> for PriceApiError {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}

impl IntoResponse for PriceApiError {
    fn into_response(self) -> Response {
        match self {
            Self::App(error) => error.into_response(),
            Self::ServiceUnavailable { code, message } => {
                let status = StatusCode::SERVICE_UNAVAILABLE;
                let trace_id = request_id::current();
                let mut body = json!({
                    "type": format!("https://spendly.local/problems/{code}"),
                    "title": "Service unavailable",
                    "status": status.as_u16(),
                    "detail": message,
                    "code": code,
                });
                if let Some(trace_id) = trace_id {
                    body["trace_id"] = json!(trace_id);
                }
                (
                    status,
                    [(axum::http::header::CONTENT_TYPE, "application/problem+json")],
                    Json(body),
                )
                    .into_response()
            }
        }
    }
}
