mod dto;
mod handlers;

use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use serde_json::json;

use crate::features::auth::adapters::http::AuthUser;
use crate::features::imports::application::service::ImportService;
use crate::features::imports::domain::{ImportError, MAX_UPLOAD_BYTES};
use crate::shared::error::AppError;
use crate::shared::request_id;
use crate::shared::state::AppState;

pub use dto::{
    ConfirmImportResponse, ImportBatchResponse, ImportDetailResponse, ImportHistoryResponse,
    ImportRowResponse,
};

pub fn router(service: Arc<ImportService>) -> Router<AppState> {
    router_with_service::<AppState>(service)
}

/// Merged by the shared router with the concrete `AppState`; tests can nest it
/// under their own state as long as `AuthUser` resolves for that state.
pub fn router_with_service<S>(service: Arc<ImportService>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: axum::extract::FromRequestParts<S>,
{
    Router::new()
        .route("/imports", post(handlers::upload).get(handlers::list))
        .route("/imports/{id}", get(handlers::get).delete(handlers::cancel))
        .route("/imports/{id}/mapping", patch(handlers::patch_mapping))
        .route("/imports/{id}/rows", patch(handlers::patch_rows))
        .route("/imports/{id}/confirm", post(handlers::confirm))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES * 2))
        .layer(Extension(service))
}

/// Local HTTP error so the 5 MiB cap maps to `413 file_too_large` while every
/// other import error keeps the shared problem+json mapping.
pub enum ImportHttpError {
    App(AppError),
    TooLarge { code: &'static str, message: String },
}

impl From<AppError> for ImportHttpError {
    fn from(error: AppError) -> Self {
        Self::App(error)
    }
}

impl From<ImportError> for ImportHttpError {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::FileTooLarge => Self::TooLarge {
                code: "file_too_large",
                message: format!(
                    "the file exceeds the {} MiB upload limit",
                    MAX_UPLOAD_BYTES / (1024 * 1024)
                ),
            },
            other => Self::App(AppError::from(other)),
        }
    }
}

impl From<sqlx::Error> for ImportHttpError {
    fn from(error: sqlx::Error) -> Self {
        Self::App(AppError::from(error))
    }
}

impl IntoResponse for ImportHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::App(error) => error.into_response(),
            Self::TooLarge { code, message } => {
                let status = StatusCode::PAYLOAD_TOO_LARGE;
                let mut body = json!({
                    "type": format!("https://spendly.local/problems/{code}"),
                    "title": "Payload too large",
                    "status": status.as_u16(),
                    "detail": message,
                    "code": code,
                });
                if let Some(trace_id) = request_id::current() {
                    body["trace_id"] = json!(trace_id);
                }
                (
                    status,
                    [(header::CONTENT_TYPE, "application/problem+json")],
                    axum::Json(body),
                )
                    .into_response()
            }
        }
    }
}

impl From<ImportError> for AppError {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::NotFound => {
                AppError::not_found("import_not_found", "import batch not found")
            }
            ImportError::UnsupportedFile => AppError::Validation {
                code: "unsupported_file",
                message: "only CSV exports are supported; export the sheet as CSV".into(),
            },
            ImportError::FileTooLarge => AppError::Validation {
                code: "file_too_large",
                message: "the uploaded file is too large".into(),
            },
            ImportError::TooManyRows => AppError::Validation {
                code: "too_many_rows",
                message: "the file has more than 20,000 data rows".into(),
            },
            ImportError::Parse { code, detail } => AppError::Validation {
                code,
                message: detail,
            },
            ImportError::DuplicateBatch(existing) => AppError::Conflict {
                code: "duplicate_batch",
                message: format!("a pending import of this file already exists: {existing}"),
            },
            ImportError::InvalidState => AppError::Conflict {
                code: "invalid_state",
                message: "the import batch is not in a valid state for this operation".into(),
            },
            ImportError::InvalidRow(detail) => AppError::Validation {
                code: "invalid_row",
                message: detail,
            },
            ImportError::Validation(message) => AppError::Validation {
                code: "validation_error",
                message,
            },
            ImportError::InvalidReference(message) => AppError::Validation {
                code: "invalid_reference",
                message,
            },
            ImportError::Internal => AppError::Internal,
        }
    }
}
