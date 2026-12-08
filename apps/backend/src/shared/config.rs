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
    /// Import header-mapper provider: `deterministic` or `openai_compatible`.
    /// Defaults to AI-when-key-present as described by the imports plan.
    pub import_mapper_provider: String,
    /// OpenAI-compatible chat endpoint. Defaults to OpenRouter.
    pub import_mapper_base_url: String,
    /// Env-only secret. Never logged, serialized or returned.
    pub import_mapper_api_key: Option<String>,
    /// Required when the AI mapper is enabled; there is no hardcoded default.
    /// An OpenRouter model id (e.g. `openai/gpt-4o-mini`).
    pub import_mapper_model: Option<String>,
    /// Optional OpenRouter attribution header (`HTTP-Referer`).
    pub import_mapper_http_referer: Option<String>,
    /// Optional OpenRouter attribution header (`X-Title`).
    pub import_mapper_app_title: Option<String>,
    pub import_mapper_timeout_secs: u64,
    /// Capture provider: `openai_compatible` (OpenRouter) or `disabled`.
    pub capture_provider: String,
    pub capture_base_url: String,
    /// Env-only secret. Never logged, serialized or returned.
    pub capture_api_key: Option<String>,
    /// Required when capture is enabled (e.g. `anthropic/claude-haiku-5.5`).
    pub capture_model: Option<String>,
    pub capture_timeout_secs: u64,
    pub capture_max_image_bytes: usize,
    pub capture_http_referer: Option<String>,
    pub capture_app_title: Option<String>,
    pub capture_rate_limit_per_hour: u32,
    /// Planning companion provider: `openai_compatible` (OpenRouter) or `disabled`.
    pub companion_provider: String,
    pub companion_base_url: String,
    /// Env-only secret. Never logged, serialized or returned.
    pub companion_api_key: Option<String>,
    /// Required when the companion is enabled (e.g. `anthropic/claude-haiku-5.5`).
    pub companion_model: Option<String>,
    pub companion_timeout_secs: u64,
    pub companion_history_turns: usize,
    pub companion_max_message_chars: usize,
    pub companion_rate_limit_per_hour: u32,
    pub companion_http_referer: Option<String>,
    pub companion_app_title: Option<String>,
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
            .field("import_mapper_provider", &self.import_mapper_provider)
            .field("import_mapper_base_url", &self.import_mapper_base_url)
            .field(
                "import_mapper_api_key",
                &self.import_mapper_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field("import_mapper_model", &self.import_mapper_model)
            .field(
                "import_mapper_http_referer",
                &self.import_mapper_http_referer,
            )
            .field("import_mapper_app_title", &self.import_mapper_app_title)
            .field(
                "import_mapper_timeout_secs",
                &self.import_mapper_timeout_secs,
            )
            .field("capture_provider", &self.capture_provider)
            .field("capture_base_url", &self.capture_base_url)
            .field(
                "capture_api_key",
                &self.capture_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field("capture_model", &self.capture_model)
            .field("capture_timeout_secs", &self.capture_timeout_secs)
            .field("capture_max_image_bytes", &self.capture_max_image_bytes)
            .field("capture_http_referer", &self.capture_http_referer)
            .field("capture_app_title", &self.capture_app_title)
            .field(
                "capture_rate_limit_per_hour",
                &self.capture_rate_limit_per_hour,
            )
            .field("companion_provider", &self.companion_provider)
            .field("companion_base_url", &self.companion_base_url)
            .field(
                "companion_api_key",
                &self.companion_api_key.as_ref().map(|_| "<redacted>"),
            )
            .field("companion_model", &self.companion_model)
            .field("companion_timeout_secs", &self.companion_timeout_secs)
            .field("companion_history_turns", &self.companion_history_turns)
            .field(
                "companion_max_message_chars",
                &self.companion_max_message_chars,
            )
            .field(
                "companion_rate_limit_per_hour",
                &self.companion_rate_limit_per_hour,
            )
            .field("companion_http_referer", &self.companion_http_referer)
            .field("companion_app_title", &self.companion_app_title)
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

        let import_mapper_api_key = optional_secret("IMPORT_MAPPER_API_KEY");
        let import_mapper_provider = match env::var("IMPORT_MAPPER_PROVIDER")
            .ok()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
        {
            Some(value) if value == "deterministic" || value == "openai_compatible" => value,
            Some(_) => anyhow::bail!(
                "IMPORT_MAPPER_PROVIDER must be `deterministic` or `openai_compatible`"
            ),
            None if import_mapper_api_key.is_some() => "openai_compatible".to_string(),
            None => "deterministic".to_string(),
        };
        let import_mapper_base_url = env::var("IMPORT_MAPPER_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://openrouter.ai/api/v1".to_string());
        let import_mapper_model = optional_value("IMPORT_MAPPER_MODEL");
        let import_mapper_http_referer = optional_value("IMPORT_MAPPER_HTTP_REFERER");
        let import_mapper_app_title = optional_value("IMPORT_MAPPER_APP_TITLE");
        let import_mapper_timeout_secs = parse_u64("IMPORT_MAPPER_TIMEOUT_SECS", 15)?;

        let capture_api_key = optional_secret("CAPTURE_API_KEY");
        let capture_provider = provider_flag("CAPTURE_PROVIDER", capture_api_key.is_some())?;
        let capture_base_url = env::var("CAPTURE_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://openrouter.ai/api/v1".to_string());
        let capture_model = optional_value("CAPTURE_MODEL");
        let capture_timeout_secs = parse_u64("CAPTURE_TIMEOUT_SECS", 60)?;
        let capture_max_image_bytes = parse_usize("CAPTURE_MAX_IMAGE_BYTES", 8 * 1024 * 1024)?;
        let capture_http_referer = optional_value("CAPTURE_HTTP_REFERER");
        let capture_app_title = optional_value("CAPTURE_APP_TITLE");
        let capture_rate_limit_per_hour = parse_u32("CAPTURE_RATE_LIMIT_PER_HOUR", 30)?;

        let companion_api_key = optional_secret("COMPANION_API_KEY");
        let companion_provider = provider_flag("COMPANION_PROVIDER", companion_api_key.is_some())?;
        let companion_base_url = env::var("COMPANION_BASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "https://openrouter.ai/api/v1".to_string());
        let companion_model = optional_value("COMPANION_MODEL");
        let companion_timeout_secs = parse_u64("COMPANION_TIMEOUT_SECS", 60)?;
        let companion_history_turns = parse_usize("COMPANION_HISTORY_TURNS", 20)?;
        let companion_max_message_chars = parse_usize("COMPANION_MAX_MESSAGE_CHARS", 2000)?;
        let companion_rate_limit_per_hour = parse_u32("COMPANION_RATE_LIMIT_PER_HOUR", 30)?;
        let companion_http_referer = optional_value("COMPANION_HTTP_REFERER");
        let companion_app_title = optional_value("COMPANION_APP_TITLE");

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
            import_mapper_provider,
            import_mapper_base_url,
            import_mapper_api_key,
            import_mapper_model,
            import_mapper_http_referer,
            import_mapper_app_title,
            import_mapper_timeout_secs,
            capture_provider,
            capture_base_url,
            capture_api_key,
            capture_model,
            capture_timeout_secs,
            capture_max_image_bytes,
            capture_http_referer,
            capture_app_title,
            capture_rate_limit_per_hour,
            companion_provider,
            companion_base_url,
            companion_api_key,
            companion_model,
            companion_timeout_secs,
            companion_history_turns,
            companion_max_message_chars,
            companion_rate_limit_per_hour,
            companion_http_referer,
            companion_app_title,
        })
    }

    /// Secure cookies whenever we are not in local development.
    pub fn cookie_secure(&self) -> bool {
        self.environment != "development"
    }

    pub fn capture_enabled(&self) -> bool {
        self.capture_provider == "openai_compatible"
    }

    pub fn companion_enabled(&self) -> bool {
        self.companion_provider == "openai_compatible"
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

fn parse_u32(name: &str, default: u32) -> Result<u32> {
    match env::var(name) {
        Ok(value) => value
            .trim()
            .parse::<u32>()
            .with_context(|| format!("{name} must be a non-negative integer")),
        Err(_) => Ok(default),
    }
}

fn parse_usize(name: &str, default: usize) -> Result<usize> {
    match env::var(name) {
        Ok(value) => value
            .trim()
            .parse::<usize>()
            .with_context(|| format!("{name} must be a non-negative integer")),
        Err(_) => Ok(default),
    }
}

fn provider_flag(name: &str, key_present: bool) -> Result<String> {
    match env::var(name)
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
    {
        Some(value) if value == "disabled" || value == "openai_compatible" => Ok(value),
        Some(_) => anyhow::bail!("{name} must be `disabled` or `openai_compatible`"),
        None if key_present => Ok("openai_compatible".to_string()),
        None => Ok("disabled".to_string()),
    }
}

fn parse_u64(name: &str, default: u64) -> Result<u64> {
    match env::var(name) {
        Ok(value) => value
            .trim()
            .parse::<u64>()
            .with_context(|| format!("{name} must be a non-negative integer")),
        Err(_) => Ok(default),
    }
}

fn optional_secret(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn optional_value(name: &str) -> Option<String> {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn provider_order(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_string())
}
