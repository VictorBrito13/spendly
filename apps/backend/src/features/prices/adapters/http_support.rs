use std::str::FromStr;
use std::time::Duration;

use reqwest::{RequestBuilder, StatusCode};
use rust_decimal::Decimal;
use serde_json::Value;

use crate::features::prices::application::ProviderError;

/// Sent on every provider request. Some APIs reject keyless/datacenter requests
/// that arrive without a User-Agent (CoinGecko in particular returns 403).
pub(crate) const USER_AGENT: &str = concat!("spendly/", env!("CARGO_PKG_VERSION"));

/// Sends a GET and decodes JSON with one bounded, jittered retry on transient
/// failures (timeouts, connect errors, HTTP 429 and 5xx). Upstream bodies and
/// URLs are never logged; only the provider name and status are.
pub(crate) async fn send_json<F>(provider: &'static str, build: F) -> Result<Value, ProviderError>
where
    F: Fn() -> RequestBuilder,
{
    let mut attempt = 0u8;
    loop {
        let request = build().timeout(Duration::from_secs(10));
        match request.send().await {
            Ok(response) => {
                let status = response.status();
                if status == StatusCode::TOO_MANY_REQUESTS {
                    if attempt == 0 {
                        attempt += 1;
                        sleep_jitter().await;
                        continue;
                    }
                    tracing::warn!(
                        provider,
                        status = status.as_u16(),
                        "price provider rate limited"
                    );
                    return Err(ProviderError::RateLimited);
                }
                if status.is_server_error() {
                    if attempt == 0 {
                        attempt += 1;
                        sleep_jitter().await;
                        continue;
                    }
                    tracing::warn!(
                        provider,
                        status = status.as_u16(),
                        "price provider server error"
                    );
                    return Err(ProviderError::Unavailable);
                }
                if !status.is_success() {
                    tracing::warn!(
                        provider,
                        status = status.as_u16(),
                        "price provider rejected the request"
                    );
                    return Err(ProviderError::Unavailable);
                }
                return response.json::<Value>().await.map_err(|_| {
                    tracing::warn!(provider, "price provider returned invalid JSON");
                    ProviderError::InvalidResponse
                });
            }
            Err(error) => {
                if attempt == 0 && (error.is_timeout() || error.is_connect()) {
                    attempt += 1;
                    sleep_jitter().await;
                    continue;
                }
                tracing::warn!(provider, "price provider request failed");
                return Err(ProviderError::Unavailable);
            }
        }
    }
}

async fn sleep_jitter() {
    let jitter = rand::random::<u64>() % 200;
    tokio::time::sleep(Duration::from_millis(150 + jitter)).await;
}

pub(crate) fn decimal_from_json(value: &Value) -> Option<Decimal> {
    if let Some(text) = value.as_str() {
        return Decimal::from_str(text.trim()).ok();
    }
    value
        .as_number()
        .and_then(|number| Decimal::from_str(&number.to_string()).ok())
}
