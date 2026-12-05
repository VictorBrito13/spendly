use thiserror::Error;
use uuid::Uuid;

/// Stable, transport-free import errors. HTTP maps these to problem codes.
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("import batch not found")]
    NotFound,

    #[error("unsupported file")]
    UnsupportedFile,

    #[error("file is too large")]
    FileTooLarge,

    #[error("too many rows")]
    TooManyRows,

    #[error("parse error ({code}): {detail}")]
    Parse { code: &'static str, detail: String },

    #[error("a pending import with the same file already exists")]
    DuplicateBatch(Uuid),

    #[error("import is not in a valid state for this operation")]
    InvalidState,

    #[error("invalid row: {0}")]
    InvalidRow(String),

    #[error("{0}")]
    Validation(String),

    #[error("invalid reference: {0}")]
    InvalidReference(String),

    #[error("internal import error")]
    Internal,
}
