pub mod contribution;
pub mod error;
pub mod goal;
pub mod progress;

pub use contribution::{
    Contribution, NewContribution, build_contribution, parse_amount as parse_contribution_amount,
};
pub use error::GoalError;
pub use goal::{
    Goal, GoalChanges, GoalStatus, MAX_NAME_CHARS, MAX_NOTE_CHARS, NewGoal, normalize_name,
    normalize_note, validate_target,
};
pub use progress::{BPS_DENOMINATOR, Pace, Progress, compute_pace, compute_progress, mxn};
