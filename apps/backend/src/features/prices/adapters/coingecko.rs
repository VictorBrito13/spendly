use std::fmt;

use async_trait::async_trait;
use reqwest::Client;
use rust_decimal::Decimal;

use super::http_support::{USER_AGENT, decimal_from_json, send_json};
use crate::features::prices::application::{PriceProvider, ProviderError, ProviderQuote};
use crate::features::prices::domain::ProviderId;

pub const DEFAULT_BASE_URL: &str = "https://api.coingecko.com/api/v3";

/// Documented static symbol → CoinGecko id map. Unknown symbols are skipped and
/// surfaced as warnings by the refresh report, never as hard failures.
pub fn coingecko_id(symbol: &str) -> Option<&'static str> {
    match symbol {
        "BTC" => Some("bitcoin"),
        "ETH" => Some("ethereum"),
        "USDC" => Some("usd-coin"),
        "USDT" => Some("tether"),
        "PAXG" => Some("pax-gold"),
        "XAUT" => Some("tether-gold"),
        "TRX" => Some("tron"),
        "XLM" => Some("stellar"),
        "LINK" => Some("chainlink"),
        _ => None,
    }
}

pub struct CoinGeckoProvider {
    client: Client,
    base_url: String,
    api_key: Option<String>,
}

impl CoinGeckoProvider {
    pub fn new(client: Client, base_url: impl Into<String>, api_key: Option<String>) -> Self {
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key,
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }
}

impl fmt::Debug for CoinGeckoProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CoinGeckoProvider")
            .field("base_url", &self.base_url)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}

#[async_trait]
impl PriceProvider for CoinGeckoProvider {
    fn id(&self) -> ProviderId {
        ProviderId::CoinGecko
    }

    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError> {
        let mappings: Vec<(&String, &'static str)> = symbols
            .iter()
            .filter_map(|symbol| {
                let id = coingecko_id(symbol);
                if id.is_none() {
                    tracing::warn!(symbol = %symbol, "no CoinGecko mapping; symbol skipped");
                }
                id.map(|id| (symbol, id))
            })
            .collect();

        if mappings.is_empty() {
            return Ok(Vec::new());
        }

        let ids = mappings
            .iter()
            .map(|(_, id)| *id)
            .collect::<Vec<_>>()
            .join(",");
        let url = self.endpoint("/simple/price");
        let body = send_json("coingecko", || {
            let mut request = self
                .client
                .get(&url)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .query(&[("ids", ids.as_str()), ("vs_currencies", "usd,mxn")]);
            if let Some(key) = &self.api_key {
                request = request.header("x-cg-demo-api-key", key);
            }
            request
        })
        .await?;

        let data = body.as_object().ok_or(ProviderError::InvalidResponse)?;
        let mut quotes = Vec::new();
        for (symbol, id) in mappings {
            let Some(entry) = data.get(id) else {
                continue;
            };
            let price_usd = entry
                .get("usd")
                .and_then(decimal_from_json)
                .ok_or(ProviderError::InvalidResponse)?;
            let price_mxn = entry.get("mxn").and_then(decimal_from_json);
            quotes.push(ProviderQuote {
                symbol: symbol.clone(),
                price_usd,
                price_mxn,
            });
        }

        Ok(quotes)
    }

    /// Best-effort USD/MXN proxy through USDC's MXN quote. CMC and Frankfurter
    /// are the accurate sources; this exists only because the plan allows a
    /// CoinGecko fallback "where supported".
    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError> {
        let url = self.endpoint("/simple/price");
        let body = send_json("coingecko", || {
            let mut request = self
                .client
                .get(&url)
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .query(&[("ids", "usd-coin"), ("vs_currencies", "mxn")]);
            if let Some(key) = &self.api_key {
                request = request.header("x-cg-demo-api-key", key);
            }
            request
        })
        .await?;

        let rate = body
            .get("usd-coin")
            .and_then(|entry| entry.get("mxn"))
            .and_then(decimal_from_json);
        Ok(rate)
    }
}
