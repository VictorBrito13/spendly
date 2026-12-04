use std::env;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub environment: String,
    pub jwt_secret: String,
    pub access_token_ttl_secs: i64,
    pub refresh_token_ttl_secs: i64,
    pub bootstrap_admin_email: Option<String>,
    pub bootstrap_admin_password: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let database_url = env::var("DATABASE_URL").context("DATABASE_URL must be set")?;

        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .context("PORT must be a valid u16")?;

        let environment = env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string());

        let jwt_secret = env::var("JWT_SECRET").context("JWT_SECRET must be set")?;

        let access_token_ttl_secs = parse_secs("ACCESS_TOKEN_TTL_SECS", 900)?;
        let refresh_token_ttl_secs = parse_secs("REFRESH_TOKEN_TTL_SECS", 604_800)?;

        let bootstrap_admin_email = env::var("SPENDLY_BOOTSTRAP_ADMIN_EMAIL")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let bootstrap_admin_password = env::var("SPENDLY_BOOTSTRAP_ADMIN_PASSWORD")
            .ok()
            .filter(|value| !value.is_empty());

        Ok(Self {
            database_url,
            port,
            environment,
            jwt_secret,
            access_token_ttl_secs,
            refresh_token_ttl_secs,
            bootstrap_admin_email,
            bootstrap_admin_password,
        })
    }

    /// Secure cookies whenever we are not in local development.
    pub fn cookie_secure(&self) -> bool {
        self.environment != "development"
    }
}

fn parse_secs(name: &str, default: i64) -> Result<i64> {
    match env::var(name) {
        Ok(value) => value
            .parse::<i64>()
            .with_context(|| format!("{name} must be an integer number of seconds")),
        Err(_) => Ok(default),
    }
}
