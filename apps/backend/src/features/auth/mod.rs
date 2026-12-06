pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::shared::config::Config;

use adapters::persistence::{MySqlRefreshTokenRepository, MySqlUserRepository};
use adapters::security::{Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock};
use application::AuthService;

/// Builds the auth service from config and the shared pool.
pub fn build(config: &Config, pool: MySqlPool) -> Arc<AuthService> {
    Arc::new(AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool)),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new(
            &config.jwt_secret,
            config.access_token_ttl_secs,
        )),
        Arc::new(Sha256TokenGenerator),
        Arc::new(SystemClock),
        config.access_token_ttl_secs,
        config.refresh_token_ttl_secs,
    ))
}
