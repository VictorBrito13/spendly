use std::sync::Arc;

use sqlx::MySqlPool;

use crate::features::auth::application::AuthService;
use crate::shared::rate_limit::RateLimiter;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub auth: Arc<AuthService>,
    pub cookie_secure: bool,
    pub rate_limiter: Arc<RateLimiter>,
}
