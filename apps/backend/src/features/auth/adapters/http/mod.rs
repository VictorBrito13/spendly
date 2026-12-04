pub mod dto;
mod extractor;
mod handlers;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::features::auth::domain::AuthError;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

pub use extractor::AuthUser;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(handlers::register))
        .route("/auth/login", post(handlers::login))
        .route("/auth/refresh", post(handlers::refresh))
        .route("/auth/logout", post(handlers::logout))
        .route("/auth/me", get(handlers::me))
        .route("/auth/password", post(handlers::change_password))
        .route("/admin/users", get(handlers::list_users))
        .route("/admin/users/{id}", patch(handlers::update_user))
}

impl From<AuthError> for AppError {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::InvalidCredentials => {
                AppError::unauthorized("invalid_credentials", "invalid email or password")
            }
            AuthError::EmailTaken => AppError::conflict("email_taken", "email already registered"),
            AuthError::UserNotFound => AppError::not_found("user_not_found", "user not found"),
            AuthError::AccountInactive => {
                AppError::forbidden("account_inactive", "account is inactive")
            }
            AuthError::InvalidToken => AppError::unauthorized("token_invalid", "invalid token"),
            AuthError::TokenExpired => AppError::unauthorized("token_expired", "token expired"),
            AuthError::InvalidRefreshToken => {
                AppError::unauthorized("refresh_invalid", "invalid refresh token")
            }
            AuthError::Forbidden => AppError::forbidden("forbidden", "insufficient permissions"),
            AuthError::LastSuperAdmin => {
                AppError::conflict("last_super_admin", "cannot remove the last super admin")
            }
            AuthError::Validation(message) => AppError::validation(message),
            AuthError::Internal => AppError::Internal,
        }
    }
}
