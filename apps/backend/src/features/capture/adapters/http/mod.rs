mod dto;
mod extract;
mod handlers;

use std::sync::Arc;

use axum::Router;
use axum::extract::{DefaultBodyLimit, FromRef, FromRequestParts};
use axum::routing::{get, post};

use crate::features::auth::adapters::http::AuthUser;
use crate::features::capture::application::CaptureService;
use crate::features::capture::domain::CaptureError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// Hard cap on the multipart body (the service enforces the configured image
/// limit; this only protects the parser).
const MULTIPART_BODY_LIMIT_BYTES: usize = 16 * 1024 * 1024;

pub fn router() -> Router<AppState> {
    router_with_state::<AppState>()
}

pub fn router_with_state<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CaptureService>: FromRef<S>,
{
    Router::new()
        .route(
            "/captures",
            post(handlers::extract::<S>).layer(DefaultBodyLimit::max(MULTIPART_BODY_LIMIT_BYTES)),
        )
        .route("/captures/{id}", get(handlers::get::<S>))
        .route("/captures/{id}/commit", post(handlers::commit::<S>))
}

impl From<CaptureError> for AppError {
    fn from(err: CaptureError) -> Self {
        match err {
            CaptureError::UnsupportedMedia => AppError::Validation {
                code: "capture_unsupported_media",
                message: "images must be PNG, JPEG or WebP".into(),
            },
            CaptureError::TooLarge => AppError::payload_too_large(
                "capture_image_too_large",
                "the image exceeds the allowed size",
            ),
            CaptureError::Unavailable => AppError::service_unavailable(
                "capture_unavailable",
                "capture is not configured on this server",
            ),
            CaptureError::ProviderFailed | CaptureError::InvalidOutput => AppError::bad_gateway(
                "capture_extraction_failed",
                "the extraction provider could not process the image",
            ),
            CaptureError::NotFound => {
                AppError::not_found("capture_not_found", "capture extraction not found")
            }
            CaptureError::AlreadyCommitted => AppError::conflict(
                "capture_already_committed",
                "this capture was already saved",
            ),
            CaptureError::RateLimited => AppError::too_many_requests(
                "rate_limited",
                "too many capture requests, please try again later",
            ),
            CaptureError::InvalidReference => AppError::Validation {
                code: "invalid_reference",
                message: "unknown category reference".into(),
            },
            CaptureError::Validation(message) => AppError::Validation {
                code: "validation_error",
                message,
            },
            CaptureError::Internal => AppError::Internal,
        }
    }
}

impl FromRef<AppState> for Arc<CaptureService> {
    fn from_ref(state: &AppState) -> Self {
        state.capture.clone()
    }
}
