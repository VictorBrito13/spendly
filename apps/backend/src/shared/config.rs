use std::env;
use std::fmt;

use anyhow::{Context, Result};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub environment: String,
    pub jwt_secret: String,
    pub access_token_ttl_secs: i64,
    pub refresh_token_ttl_secs: i64,
    pub bootstrap_admin_email: Option<String>,
    pub bootstrap_admin_password: Option<String>,
    /// CMC API key. Absence disables the CoinMarketCap path entirely.
    pub cmc_api_key: Option<String>,
    /// Optional CoinGecko demo/pro API key.
    pub coingecko_api_key: Option<String>,
    pub coingecko_base_url: String,
    pub frankfurter_base_url: String,
    /// Refresh interval in hours. `0` disables the scheduled job.
    pub price_refresh_hours: u64,
    /// Comma-separated provider order for asset quotes (default `cmc,coingecko`).
    pub price_provider_order: String,
    /// Comma-separated provider order for USD/MXN (default `cmc,coingecko,frankfurter`).
    pub price_fx_provider_order: String,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &self.database_url)
            .field("port", &self.port)
            .field("environment", &self.environment)
            .field("jwt_secret", &"<redacted>")
            .field("access_token_ttl_secs", &self.access_token_ttl_secs)
            .field("refresh_token_ttl_secs", &self.refresh_token_ttl_secs)
            .field("bootstrap_admin_email", &self.bootstrap_admin_email)
            .field("bootstrap_admin_password", &"<redacted>")
            .field(
                "cmc_api_key",
                &self.cmc_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field(
                "coingecko_api_key",
                &self.coingecko_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field("coingecko_base_url", &self.coingecko_base_url)
            .field("frankfurter_base_url", &self.frankfurter_base_url)
            .field("price_refresh_hours", &self.price_refresh_hours)
            .field("price_provider_order", &self.price_provider_order)
            .field("price_fx_provider_order", &self.price_fx_provider_order)
            .finish()
    }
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

        let cmc_api_key = optional_secret("CMC_API_KEY");
        let coingecko_api_key = optional_secret("COINGECKO_API_KEY");
        let coingecko_base_url = env::var("COINGECKO_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://api.coingecko.com/api/v3".to_string());
        let frankfurter_base_url = env::var("FRANKFURTER_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://api.frankfurter.dev".to_string());
        let price_refresh_hours = parse_hours("PRICE_REFRESH_HOURS", 24)?;
        let price_provider_order = provider_order("PRICE_PROVIDER_ORDER", "cmc,coingecko");
        let price_fx_provider_order =
            provider_order("PRICE_FX_PROVIDER_ORDER", "cmc,coingecko,frankfurter");

        Ok(Self {
            database_url,
            port,
            environment,
            jwt_secret,
            access_token_ttl_secs,
            refresh_token_ttl_secs,
            bootstrap_admin_email,
            bootstrap_admin_password,
            cmc_api_key,
            coingecko_api_key,
            coingecko_base_url,
            frankfurter_base_url,
            price_refresh_hours,
            price_provider_order,
            price_fx_provider_order,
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

fn parse_hours(name: &str, default: u64) -> Result<u64> {
    match env::var(name) {
        Ok(value) => value
            .trim()
            .parse::<u64>()
            .with_context(|| format!("{name} must be a non-negative integer number of hours")),
        Err(_) => Ok(default),
    }
}

fn optional_secret(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn provider_order(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}
