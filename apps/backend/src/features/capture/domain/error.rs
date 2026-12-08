/// Business errors for capture. The HTTP adapter maps these to `AppError`
/// statuses and stable problem codes; this type has no transport dependencies.
#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("unsupported image media type")]
    UnsupportedMedia,

    #[error("image is too large")]
    TooLarge,

    #[error("capture is not configured")]
    Unavailable,

    #[error("the vision provider failed")]
    ProviderFailed,

    #[error("the provider returned an unusable payload")]
    InvalidOutput,

    #[error("capture extraction not found")]
    NotFound,

    #[error("this capture was already committed")]
    AlreadyCommitted,

    #[error("too many capture requests")]
    RateLimited,

    #[error("invalid category or custodian reference")]
    InvalidReference,

    #[error("{0}")]
    Validation(String),

    #[error("internal capture error")]
    Internal,
}
