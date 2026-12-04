use chrono::{DateTime, Utc};
use uuid::Uuid;

/// A persisted refresh token. The raw value is never stored; `token_hash` is the
/// SHA-256 hex of the opaque token given to the client.
#[derive(Debug, Clone)]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub family_id: Uuid,
    pub token_hash: String,
    pub expires_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub replaced_by: Option<Uuid>,
}
