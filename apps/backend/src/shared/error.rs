use axum::Json;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::shared::request_id;

/// Single HTTP error type. Every handler returns `Result<_, AppError>`; this type
/// owns the status mapping and renders RFC 9457 `application/problem+json` with a
/// stable, machine-readable `code` (see docs/development-standard.md §3).
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    Validation { code: &'static str, message: String },

    #[error("{message}")]
    NotFound { code: &'static str, message: String },

    #[error("{message}")]
    Unauthorized { code: &'static str, message: String },

    #[error("{message}")]
    Forbidden { code: &'static str, message: String },

    #[error("{message}")]
    Conflict { code: &'static str, message: String },

    #[error("{message}")]
    TooManyRequests { code: &'static str, message: String },

    #[error("{message}")]
    BadGateway { code: &'static str, message: String },

    #[error("{message}")]
    PayloadTooLarge { code: &'static str, message: String },

    #[error("{message}")]
    ServiceUnavailable { code: &'static str, message: String },

    #[error("internal error")]
    Internal,

    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

impl AppError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            code: "validation_error",
            message: message.into(),
        }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFound {
            code,
            message: message.into(),
        }
    }

    pub fn unauthorized(code: &'static str, message: impl Into<String>) -> Self {
        Self::Unauthorized {
            code,
            message: message.into(),
        }
    }

    pub fn forbidden(code: &'static str, message: impl Into<String>) -> Self {
        Self::Forbidden {
            code,
            message: message.into(),
        }
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            message: message.into(),
        }
    }

    pub fn too_many_requests(code: &'static str, message: impl Into<String>) -> Self {
        Self::TooManyRequests {
            code,
            message: message.into(),
        }
    }

    pub fn bad_gateway(code: &'static str, message: impl Into<String>) -> Self {
        Self::BadGateway {
            code,
            message: message.into(),
        }
    }

    pub fn payload_too_large(code: &'static str, message: impl Into<String>) -> Self {
        Self::PayloadTooLarge {
            code,
            message: message.into(),
        }
    }

    pub fn service_unavailable(code: &'static str, message: impl Into<String>) -> Self {
        Self::ServiceUnavailable {
            code,
            message: message.into(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, title, detail) = match &self {
            AppError::Validation { code, message } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                *code,
                "Validation failed",
                message.clone(),
            ),
            AppError::NotFound { code, message } => {
                (StatusCode::NOT_FOUND, *code, "Not found", message.clone())
            }
            AppError::Unauthorized { code, message } => (
                StatusCode::UNAUTHORIZED,
                *code,
                "Unauthorized",
                message.clone(),
            ),
            AppError::Forbidden { code, message } => {
                (StatusCode::FORBIDDEN, *code, "Forbidden", message.clone())
            }
            AppError::Conflict { code, message } => {
                (StatusCode::CONFLICT, *code, "Conflict", message.clone())
            }
            AppError::TooManyRequests { code, message } => (
                StatusCode::TOO_MANY_REQUESTS,
                *code,
                "Too many requests",
                message.clone(),
            ),
            AppError::BadGateway { code, message } => (
                StatusCode::BAD_GATEWAY,
                *code,
                "Upstream provider error",
                message.clone(),
            ),
            AppError::PayloadTooLarge { code, message } => (
                StatusCode::PAYLOAD_TOO_LARGE,
                *code,
                "Payload too large",
                message.clone(),
            ),
            AppError::ServiceUnavailable { code, message } => (
                StatusCode::SERVICE_UNAVAILABLE,
                *code,
                "Service unavailable",
                message.clone(),
            ),
            AppError::Internal => {
                tracing::error!(
                    trace_id = request_id::current().as_deref().unwrap_or("-"),
                    "internal error"
                );
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Internal server error",
                    "An unexpected error occurred.".to_string(),
                )
            }
            AppError::Database(sqlx::Error::RowNotFound) => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Not found",
                "The requested resource does not exist.".to_string(),
            ),
            AppError::Database(err) => {
                tracing::error!(
                    error = %err,
                    trace_id = request_id::current().as_deref().unwrap_or("-"),
                    "database error"
                );
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Internal server error",
                    "An unexpected error occurred.".to_string(),
                )
            }
        };

        let trace_id = request_id::current();
        let mut body = json!({
            "type": format!("https://spendly.local/problems/{code}"),
            "title": title,
            "status": status.as_u16(),
            "detail": detail,
            "code": code,
        });
        if let Some(trace_id) = trace_id {
            body["trace_id"] = json!(trace_id);
        }

        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(body),
        )
            .into_response()
    }
}

#[cfg(test)]
#[expect(
    clippy::unwrap_used,
    reason = "tests assert on concrete error responses"
)]
mod tests {
    use super::*;

    async fn parts(response: Response) -> (StatusCode, String, serde_json::Value) {
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string();
        let body = response.into_body();
        let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
        let json = serde_json::from_slice(&bytes).unwrap();
        (status, content_type, json)
    }

    #[tokio::test]
    async fn validation_maps_to_422_problem_json() {
        let response = AppError::validation("amount must be positive").into_response();
        let (status, content_type, body) = parts(response).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["code"], "validation_error");
        assert_eq!(body["detail"], "amount must be positive");
        assert_eq!(body["status"], 422);
    }

    #[tokio::test]
    async fn conflict_keeps_stable_code() {
        let response =
            AppError::conflict("email_taken", "email already registered").into_response();
        let (status, _, body) = parts(response).await;

        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["code"], "email_taken");
    }

    #[tokio::test]
    async fn row_not_found_maps_to_404() {
        let response = AppError::from(sqlx::Error::RowNotFound).into_response();
        let (status, _, body) = parts(response).await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["code"], "not_found");
    }

    #[tokio::test]
    async fn database_error_is_opaque_500() {
        let response = AppError::from(sqlx::Error::Protocol("boom".to_string())).into_response();
        let (status, _, body) = parts(response).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["code"], "internal_error");
        assert_eq!(body["detail"], "An unexpected error occurred.");
    }
}
