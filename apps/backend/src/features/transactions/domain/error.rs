/// Business errors for transactions. The HTTP adapter maps these to `AppError`
/// statuses and stable problem codes; this type has no transport dependencies.
#[derive(Debug, thiserror::Error)]
pub enum TransactionError {
    #[error("transaction not found")]
    NotFound,

    #[error("{0}")]
    InvalidTransfer(String),

    #[error("{0}")]
    Validation(String),

    #[error("transaction is locked because it was imported")]
    Locked,

    #[error("duplicate transaction external id")]
    DuplicateExternalId,

    #[error("invalid category or custodian reference")]
    InvalidReference,

    #[error("internal transaction error")]
    Internal,
}
