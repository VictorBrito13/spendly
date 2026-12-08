pub mod conversation;
pub mod error;

pub use conversation::{
    Conversation, MAX_MESSAGE_CHARS, MAX_TITLE_CHARS, MAX_USER_MESSAGE_CHARS, Message, Proposal,
    Role, derive_title, validate_user_content,
};
pub use error::CompanionError;
