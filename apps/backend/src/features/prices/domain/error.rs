use thiserror::Error;

use super::ProviderId;

#[derive(Debug, Error)]
pub enum PriceError {
    #[error("invalid price: {0}")]
    InvalidPrice(String),

    #[error("asset not found")]
    AssetNotFound,

    #[error("provider {provider} is unavailable")]
    ProviderUnavailable { provider: ProviderId },

    #[error("price refresh failed")]
    RefreshFailed { failures: Vec<String> },

    #[error("a manual price already exists for that date and asset")]
    SnapshotExists,

    #[error("no price snapshot exists")]
    SnapshotNotFound,

    #[error("forbidden")]
    Forbidden,

    #[error("{0}")]
    Validation(String),

    #[error("internal price error")]
    Internal,
}
