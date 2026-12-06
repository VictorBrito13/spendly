use std::sync::Arc;

use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::ports::{
    AccessToken, AuthContext, Clock, PasswordHasher, RefreshTokenGenerator, RefreshTokenRepository,
    TokenIssuer, UserRepository,
};
use crate::features::auth::domain::{AuthError, RefreshToken, Role, User};

const MIN_PASSWORD_LEN: usize = 12;
const MAX_EMAIL_LEN: usize = 254;

/// A successful login/refresh result. `refresh_token` is the raw value for the
/// client; only its hash is persisted.
#[derive(Debug)]
pub struct AuthSession {
    pub user: User,
    pub access: AccessToken,
    pub refresh_token: String,
    pub refresh_expires_at: DateTime<Utc>,
}

pub struct AuthService {
    users: Arc<dyn UserRepository>,
    refresh_tokens: Arc<dyn RefreshTokenRepository>,
    hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenIssuer>,
    token_generator: Arc<dyn RefreshTokenGenerator>,
    clock: Arc<dyn Clock>,
    refresh_ttl_secs: i64,
}

impl AuthService {
    #[expect(
        clippy::too_many_arguments,
        reason = "explicit dependency injection; a params struct adds noise here"
    )]
    pub fn new(
        users: Arc<dyn UserRepository>,
        refresh_tokens: Arc<dyn RefreshTokenRepository>,
        hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenIssuer>,
        token_generator: Arc<dyn RefreshTokenGenerator>,
        clock: Arc<dyn Clock>,
        _access_ttl_secs: i64,
        refresh_ttl_secs: i64,
    ) -> Self {
        Self {
            users,
            refresh_tokens,
            hasher,
            tokens,
            token_generator,
            clock,
            refresh_ttl_secs,
        }
    }

    pub async fn register(&self, email: &str, password: &str) -> Result<User, AuthError> {
        let email = normalize_email(email)?;
        validate_password(password)?;

        if self.users.find_by_email(&email).await?.is_some() {
            return Err(AuthError::EmailTaken);
        }

        let user = User {
            id: Uuid::new_v4(),
            email,
            password_hash: self.hasher.hash(password)?,
            role: Role::User,
            active: true,
            token_version: 0,
        };
        self.users.create(&user).await?;
        Ok(user)
    }

    pub async fn login(&self, email: &str, password: &str) -> Result<AuthSession, AuthError> {
        let email = normalize_email(email)?;
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        if !self.hasher.verify(&user.password_hash, password)? {
            return Err(AuthError::InvalidCredentials);
        }
        if !user.active {
            return Err(AuthError::AccountInactive);
        }

        self.start_session(user).await
    }

    pub async fn refresh(&self, raw_refresh: &str) -> Result<AuthSession, AuthError> {
        let token_hash = self.token_generator.hash(raw_refresh);
        let existing = self
            .refresh_tokens
            .find_by_hash(&token_hash)
            .await?
            .ok_or(AuthError::InvalidRefreshToken)?;

        let now = self.clock.now();

        // A rotated or revoked token being presented again means the family was
        // compromised or replayed: revoke everything in it.
        if existing.revoked_at.is_some() || existing.replaced_by.is_some() {
            self.refresh_tokens
                .revoke_family(existing.family_id)
                .await?;
            return Err(AuthError::InvalidRefreshToken);
        }
        if existing.expires_at <= now {
            return Err(AuthError::InvalidRefreshToken);
        }

        let user = self
            .users
            .find_by_id(existing.user_id)
            .await?
            .ok_or(AuthError::InvalidRefreshToken)?;
        if !user.active {
            return Err(AuthError::AccountInactive);
        }

        let raw_refresh = self.token_generator.generate();
        let new_token = RefreshToken {
            id: Uuid::new_v4(),
            user_id: user.id,
            family_id: existing.family_id,
            token_hash: self.token_generator.hash(&raw_refresh),
            expires_at: now + Duration::seconds(self.refresh_ttl_secs),
            revoked_at: None,
            replaced_by: None,
        };
        self.refresh_tokens.rotate(existing.id, &new_token).await?;

        let access = self.tokens.issue(&user)?;
        Ok(AuthSession {
            user,
            access,
            refresh_token: raw_refresh,
            refresh_expires_at: new_token.expires_at,
        })
    }

    pub async fn logout(&self, raw_refresh: &str) -> Result<(), AuthError> {
        let token_hash = self.token_generator.hash(raw_refresh);
        if let Some(token) = self.refresh_tokens.find_by_hash(&token_hash).await? {
            self.refresh_tokens.revoke_family(token.family_id).await?;
        }
        Ok(())
    }

    pub async fn me(&self, user_id: Uuid) -> Result<User, AuthError> {
        self.users
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::UserNotFound)
    }

    pub async fn change_password(
        &self,
        user_id: Uuid,
        current: &str,
        new: &str,
    ) -> Result<(), AuthError> {
        validate_password(new)?;
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::UserNotFound)?;

        if !self.hasher.verify(&user.password_hash, current)? {
            return Err(AuthError::InvalidCredentials);
        }

        let next_version = user.token_version + 1;
        let hash = self.hasher.hash(new)?;
        self.users
            .update_password(user.id, &hash, next_version)
            .await?;
        self.refresh_tokens.revoke_all_for_user(user.id).await?;
        Ok(())
    }

    pub async fn authenticate(&self, token: &str) -> Result<AuthContext, AuthError> {
        let claims = self.tokens.verify(token)?;
        let user = self
            .users
            .find_by_id(claims.user_id)
            .await?
            .ok_or(AuthError::InvalidToken)?;

        if !user.active {
            return Err(AuthError::AccountInactive);
        }
        if user.token_version != claims.token_version {
            return Err(AuthError::InvalidToken);
        }

        Ok(AuthContext {
            user_id: user.id,
            role: user.role,
        })
    }

    /// Creates the first `super_admin` when none exists. No-op if one already
    /// exists or credentials are absent.
    pub async fn bootstrap_admin(
        &self,
        email: Option<&str>,
        password: Option<&str>,
    ) -> Result<(), AuthError> {
        if self.users.count_active_super_admins().await? > 0 {
            return Ok(());
        }

        let (Some(email), Some(password)) = (email, password) else {
            tracing::warn!("no super_admin exists and no bootstrap credentials were configured");
            return Ok(());
        };

        let email = normalize_email(email)?;
        validate_password(password)?;

        if let Some(existing) = self.users.find_by_email(&email).await? {
            self.users
                .update_role_active(existing.id, Role::SuperAdmin, true)
                .await?;
            return Ok(());
        }

        let user = User {
            id: Uuid::new_v4(),
            email,
            password_hash: self.hasher.hash(password)?,
            role: Role::SuperAdmin,
            active: true,
            token_version: 0,
        };
        self.users.create(&user).await?;
        Ok(())
    }

    pub async fn list_users(&self) -> Result<Vec<User>, AuthError> {
        self.users.list().await
    }

    pub async fn update_user(
        &self,
        actor_role: Role,
        target_id: Uuid,
        role: Option<Role>,
        active: Option<bool>,
    ) -> Result<User, AuthError> {
        if actor_role != Role::SuperAdmin {
            return Err(AuthError::Forbidden);
        }

        let target = self
            .users
            .find_by_id(target_id)
            .await?
            .ok_or(AuthError::UserNotFound)?;

        let new_role = role.unwrap_or(target.role);
        let new_active = active.unwrap_or(target.active);

        let removes_super_admin =
            target.role == Role::SuperAdmin && (new_role != Role::SuperAdmin || !new_active);
        if removes_super_admin && self.users.count_active_super_admins().await? <= 1 {
            return Err(AuthError::LastSuperAdmin);
        }

        self.users
            .update_role_active(target_id, new_role, new_active)
            .await?;
        self.users
            .find_by_id(target_id)
            .await?
            .ok_or(AuthError::UserNotFound)
    }

    async fn start_session(&self, user: User) -> Result<AuthSession, AuthError> {
        let access = self.tokens.issue(&user)?;
        let now = self.clock.now();
        let raw_refresh = self.token_generator.generate();
        let token = RefreshToken {
            id: Uuid::new_v4(),
            user_id: user.id,
            family_id: Uuid::new_v4(),
            token_hash: self.token_generator.hash(&raw_refresh),
            expires_at: now + Duration::seconds(self.refresh_ttl_secs),
            revoked_at: None,
            replaced_by: None,
        };
        self.refresh_tokens.insert(&token).await?;

        Ok(AuthSession {
            user,
            access,
            refresh_token: raw_refresh,
            refresh_expires_at: token.expires_at,
        })
    }
}

fn normalize_email(raw: &str) -> Result<String, AuthError> {
    let email = raw.trim().to_lowercase();
    let parts: Vec<&str> = email.split('@').collect();
    if email.is_empty()
        || email.len() > MAX_EMAIL_LEN
        || parts.len() != 2
        || parts[0].is_empty()
        || parts[1].is_empty()
    {
        return Err(AuthError::Validation("a valid email is required".into()));
    }
    Ok(email)
}

fn validate_password(password: &str) -> Result<(), AuthError> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(AuthError::Validation(format!(
            "password must be at least {MIN_PASSWORD_LEN} characters"
        )));
    }
    Ok(())
}
