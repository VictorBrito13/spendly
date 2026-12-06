#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("catalog entry not found")]
    NotFound,

    #[error("catalog name already exists")]
    DuplicateName,

    #[error("asset symbol already exists")]
    DuplicateSymbol,

    #[error("catalog entry is in use in {count} records")]
    InUse { count: i64 },

    #[error("{0}")]
    Validation(String),

    #[error("internal catalog error")]
    Internal,
}
