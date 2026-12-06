#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvestmentError {
    #[error("investment operation not found")]
    NotFound,

    #[error("insufficient position for the requested operation")]
    InsufficientPosition,

    #[error("invalid transfer: {0}")]
    InvalidTransfer(String),

    #[error("invalid operation: {0}")]
    InvalidOperation(String),

    #[error("unsupported currency: {0}")]
    UnsupportedCurrency(String),

    #[error("asset not found")]
    AssetNotFound,

    #[error("custodian not found")]
    CustodianNotFound,

    #[error("operation is read-only")]
    Forbidden,

    #[error("duplicate investment operation")]
    Duplicate,

    #[error("internal investment error")]
    Internal,
}
