/// Domain/application errors for the dashboards feature. No transport deps:
/// the HTTP adapter maps these to stable `AppError` codes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DashboardsError {
    #[error("invalid period: {0}")]
    InvalidPeriod(String),

    #[error("invalid forecast parameters: {0}")]
    InvalidForecastParams(String),

    #[error("insufficient history")]
    InsufficientHistory,

    #[error("upstream data unavailable: {0}")]
    UpstreamUnavailable(String),

    #[error("forbidden")]
    Forbidden,

    #[error("internal dashboards error")]
    Internal,
}
