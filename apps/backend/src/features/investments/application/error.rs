use crate::features::investments::domain::InvestmentError;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InvestmentApplicationError {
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

    #[error("{0}")]
    Validation(String),

    #[error("internal investment error")]
    Internal,
}

impl From<InvestmentError> for InvestmentApplicationError {
    fn from(error: InvestmentError) -> Self {
        match error {
            InvestmentError::NotFound => Self::NotFound,
            InvestmentError::InsufficientPosition => Self::InsufficientPosition,
            InvestmentError::InvalidTransfer(message) => Self::InvalidTransfer(message),
            InvestmentError::InvalidOperation(message) => Self::InvalidOperation(message),
            InvestmentError::UnsupportedCurrency(message) => Self::UnsupportedCurrency(message),
            InvestmentError::AssetNotFound => Self::AssetNotFound,
            InvestmentError::CustodianNotFound => Self::CustodianNotFound,
            InvestmentError::Forbidden => Self::Forbidden,
            InvestmentError::Duplicate => Self::Duplicate,
            InvestmentError::Internal => Self::Internal,
        }
    }
}
