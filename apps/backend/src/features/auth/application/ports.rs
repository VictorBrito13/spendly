use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::features::auth::domain::{AuthError, RefreshToken, Role, User};

/// A signed access token and its lifetime in seconds.
#[derive(Debug, Clone)]
pub struct AccessToken {
    pub token: String,
    pub expires_in: i64,
}

/// The identity carried by a verified access token.
#[derive(Debug, Clone)]
pub struct AccessClaims {
    pub user_id: Uuid,
    pub jwt_id: String,
    pub token_version: i32,
}

/// The authenticated caller, resolved from a token plus the database.
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: Uuid,
    pub role: Role,
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User) -> Result<(), AuthError>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AuthError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AuthError>;
    async fn update_password(
        &self,
        id: Uuid,
        password_hash: &str,
        token_version: i32,
    ) -> Result<(), AuthError>;
    async fn list(&self) -> Result<Vec<User>, AuthError>;
    async fn update_role_active(&self, id: Uuid, role: Role, active: bool)
    -> Result<(), AuthError>;
    async fn count_active_super_admins(&self) -> Result<i64, AuthError>;
}

#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    async fn insert(&self, token: &RefreshToken) -> Result<(), AuthError>;
    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshToken>, AuthError>;
    async fn rotate(&self, old_id: Uuid, new_token: &RefreshToken) -> Result<(), AuthError>;
    async fn revoke_family(&self, family_id: Uuid) -> Result<(), AuthError>;
    async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<(), AuthError>;
}

pub trait PasswordHasher: Send + Sync {
    fn hash(&self, password: &str) -> Result<String, AuthError>;
    fn verify(&self, hash: &str, password: &str) -> Result<bool, AuthError>;
}

pub trait TokenIssuer: Send + Sync {
    fn issue(&self, user: &User) -> Result<AccessToken, AuthError>;
    fn verify(&self, token: &str) -> Result<AccessClaims, AuthError>;
}

/// Generates opaque refresh tokens and their stored hash.
pub trait RefreshTokenGenerator: Send + Sync {
    fn generate(&self) -> String;
    fn hash(&self, raw: &str) -> String;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}
