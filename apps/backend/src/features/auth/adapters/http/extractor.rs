use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::features::auth::domain::Role;
use crate::shared::error::AppError;
use crate::shared::state::AppState;

/// An authenticated caller resolved from a Bearer JWT.
pub struct AuthUser {
    pub id: Uuid,
    pub role: Role,
}

impl AuthUser {
    pub fn require_role(&self, role: Role) -> Result<(), AppError> {
        if self.role == role {
            Ok(())
        } else {
            Err(AppError::forbidden("forbidden", "insufficient permissions"))
        }
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| {
                AppError::unauthorized("missing_token", "missing Authorization header")
            })?;

        let token = header
            .strip_prefix("Bearer ")
            .filter(|token| !token.is_empty())
            .ok_or_else(|| AppError::unauthorized("invalid_token", "expected a Bearer token"))?;

        let context = state.auth.authenticate(token).await?;

        Ok(Self {
            id: context.user_id,
            role: context.role,
        })
    }
}
