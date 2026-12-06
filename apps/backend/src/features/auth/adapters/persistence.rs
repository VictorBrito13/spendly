use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, MySqlPool};
use uuid::Uuid;

use crate::features::auth::application::ports::{RefreshTokenRepository, UserRepository};
use crate::features::auth::domain::{AuthError, RefreshToken, Role, User};

fn map_db_error(err: sqlx::Error) -> AuthError {
    if let Some(db_err) = err.as_database_error() {
        if db_err.is_unique_violation() {
            return AuthError::EmailTaken;
        }
    }
    tracing::error!(error = %err, "auth repository error");
    AuthError::Internal
}

pub struct MySqlUserRepository {
    pool: MySqlPool,
}

impl MySqlUserRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    email: String,
    password_hash: String,
    role: String,
    active: bool,
    token_version: i32,
}

impl TryFrom<UserRow> for User {
    type Error = AuthError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let role = Role::parse(&row.role).ok_or(AuthError::Internal)?;
        Ok(Self {
            id: row.id,
            email: row.email,
            password_hash: row.password_hash,
            role,
            active: row.active,
            token_version: row.token_version,
        })
    }
}

#[async_trait]
impl UserRepository for MySqlUserRepository {
    async fn create(&self, user: &User) -> Result<(), AuthError> {
        sqlx::query!(
            "INSERT INTO users (id, email, password_hash, role, active, token_version) \
             VALUES (?, ?, ?, ?, ?, ?)",
            user.id,
            &user.email,
            &user.password_hash,
            user.role.as_str(),
            user.active,
            user.token_version,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, AuthError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"SELECT id as "id!: Uuid", email, password_hash, role,
                      active as "active!: bool", token_version
               FROM users WHERE email = ?"#,
            email,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        row.map(User::try_from).transpose()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, AuthError> {
        let row = sqlx::query_as!(
            UserRow,
            r#"SELECT id as "id!: Uuid", email, password_hash, role,
                      active as "active!: bool", token_version
               FROM users WHERE id = ?"#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        row.map(User::try_from).transpose()
    }

    async fn update_password(
        &self,
        id: Uuid,
        password_hash: &str,
        token_version: i32,
    ) -> Result<(), AuthError> {
        sqlx::query!(
            "UPDATE users SET password_hash = ?, token_version = ? WHERE id = ?",
            password_hash,
            token_version,
            id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn list(&self) -> Result<Vec<User>, AuthError> {
        let rows = sqlx::query_as!(
            UserRow,
            r#"SELECT id as "id!: Uuid", email, password_hash, role,
                      active as "active!: bool", token_version
               FROM users ORDER BY created_at ASC"#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_db_error)?;

        rows.into_iter().map(User::try_from).collect()
    }

    async fn update_role_active(
        &self,
        id: Uuid,
        role: Role,
        active: bool,
    ) -> Result<(), AuthError> {
        sqlx::query!(
            "UPDATE users SET role = ?, active = ? WHERE id = ?",
            role.as_str(),
            active,
            id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn count_active_super_admins(&self) -> Result<i64, AuthError> {
        let count = sqlx::query_scalar!(
            "SELECT CAST(COUNT(*) AS SIGNED) \
             FROM users WHERE role = 'super_admin' AND active = 1",
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(count)
    }
}

pub struct MySqlRefreshTokenRepository {
    pool: MySqlPool,
}

impl MySqlRefreshTokenRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct RefreshTokenRow {
    id: Uuid,
    user_id: Uuid,
    family_id: Uuid,
    token_hash: String,
    expires_at: DateTime<Utc>,
    revoked_at: Option<DateTime<Utc>>,
    replaced_by: Option<Uuid>,
}

impl From<RefreshTokenRow> for RefreshToken {
    fn from(row: RefreshTokenRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            family_id: row.family_id,
            token_hash: row.token_hash,
            expires_at: row.expires_at,
            revoked_at: row.revoked_at,
            replaced_by: row.replaced_by,
        }
    }
}

#[async_trait]
impl RefreshTokenRepository for MySqlRefreshTokenRepository {
    async fn insert(&self, token: &RefreshToken) -> Result<(), AuthError> {
        sqlx::query!(
            "INSERT INTO refresh_tokens (id, user_id, family_id, token_hash, expires_at) \
             VALUES (?, ?, ?, ?, ?)",
            token.id,
            token.user_id,
            token.family_id,
            &token.token_hash,
            token.expires_at,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshToken>, AuthError> {
        let row = sqlx::query_as!(
            RefreshTokenRow,
            r#"SELECT id as "id!: Uuid", user_id as "user_id!: Uuid",
                      family_id as "family_id!: Uuid", token_hash, expires_at,
                      revoked_at, replaced_by as "replaced_by: Uuid"
               FROM refresh_tokens WHERE token_hash = ?"#,
            token_hash,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(map_db_error)?;

        Ok(row.map(Into::into))
    }

    async fn rotate(&self, old_id: Uuid, new_token: &RefreshToken) -> Result<(), AuthError> {
        let mut tx = self.pool.begin().await.map_err(map_db_error)?;

        sqlx::query!(
            "UPDATE refresh_tokens SET revoked_at = CURRENT_TIMESTAMP, replaced_by = ? \
             WHERE id = ?",
            new_token.id,
            old_id,
        )
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        sqlx::query!(
            "INSERT INTO refresh_tokens (id, user_id, family_id, token_hash, expires_at) \
             VALUES (?, ?, ?, ?, ?)",
            new_token.id,
            new_token.user_id,
            new_token.family_id,
            &new_token.token_hash,
            new_token.expires_at,
        )
        .execute(&mut *tx)
        .await
        .map_err(map_db_error)?;

        tx.commit().await.map_err(map_db_error)?;
        Ok(())
    }

    async fn revoke_family(&self, family_id: Uuid) -> Result<(), AuthError> {
        sqlx::query!(
            "UPDATE refresh_tokens SET revoked_at = COALESCE(revoked_at, CURRENT_TIMESTAMP) \
             WHERE family_id = ?",
            family_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }

    async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<(), AuthError> {
        sqlx::query!(
            "UPDATE refresh_tokens SET revoked_at = COALESCE(revoked_at, CURRENT_TIMESTAMP) \
             WHERE user_id = ?",
            user_id,
        )
        .execute(&self.pool)
        .await
        .map_err(map_db_error)?;
        Ok(())
    }
}
