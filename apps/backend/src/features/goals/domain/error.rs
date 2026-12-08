/// Business errors for savings goals. The HTTP adapter maps these to `AppError`
/// statuses and stable problem codes; this type has no transport dependencies.
#[derive(Debug, thiserror::Error)]
pub enum GoalError {
    #[error("goal not found")]
    NotFound,

    #[error("contribution not found")]
    ContributionNotFound,

    #[error("goal is archived and accepts no new contributions")]
    GoalArchived,

    #[error("{0}")]
    Validation(String),

    #[error("internal goal error")]
    Internal,
}
