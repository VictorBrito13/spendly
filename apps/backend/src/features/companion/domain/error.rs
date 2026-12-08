/// Business errors for the planning companion. The HTTP adapter maps these to
/// `AppError` statuses and stable problem codes.
#[derive(Debug, thiserror::Error)]
pub enum CompanionError {
    #[error("conversation not found")]
    NotFound,

    #[error("the companion is not configured")]
    Unavailable,

    #[error("the chat provider failed")]
    ProviderFailed,

    #[error("the provider returned an unusable payload")]
    InvalidOutput,

    #[error("too many companion requests")]
    RateLimited,

    #[error("{0}")]
    Validation(String),

    #[error("internal companion error")]
    Internal,
}
