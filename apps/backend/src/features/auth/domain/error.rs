/// Business errors for authentication/authorization. The HTTP adapter maps these
/// to `AppError` (status + stable problem code); this type has no transport deps.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("email already registered")]
    EmailTaken,

    #[error("user not found")]
    UserNotFound,

    #[error("account is inactive")]
    AccountInactive,

    #[error("invalid token")]
    InvalidToken,

    #[error("token expired")]
    TokenExpired,

    #[error("invalid refresh token")]
    InvalidRefreshToken,

    #[error("forbidden")]
    Forbidden,

    #[error("cannot remove the last super admin")]
    LastSuperAdmin,

    #[error("{0}")]
    Validation(String),

    #[error("internal auth error")]
    Internal,
}
