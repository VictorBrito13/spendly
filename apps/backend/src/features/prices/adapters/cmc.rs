use std::fmt;

use async_trait::async_trait;
use reqwest::Client;
use rust_decimal::Decimal;
use serde_json::Value;

use super::http_support::{USER_AGENT, decimal_from_json, send_json};
use crate::features::prices::application::{PriceProvider, ProviderError, ProviderQuote};
use crate::features::prices::domain::ProviderId;

pub const DEFAULT_BASE_URL: &str = "https://pro-api.coinmarketcap.com/v1";

pub struct CmcProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl CmcProvider {
    pub fn new(client: Client, api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            client,
            api_key: api_key.into(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }

    /// One quotes call with exactly one `convert` currency (Basic-plan safe).
    async fn fetch_quotes(
        &self,
        joined: &str,
        convert: &str,
    ) -> Result<serde_json::Map<String, Value>, ProviderError> {
        let url = self.endpoint("/cryptocurrency/quotes/latest");
        let body = send_json("cmc", || {
            self.client
                .get(&url)
                .header("X-CMC_PRO_API_KEY", &self.api_key)
                .header("Accept", "application/json")
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .query(&[("symbol", joined), ("convert", convert)])
        })
        .await?;

        body.get("data")
            .and_then(Value::as_object)
            .cloned()
            .ok_or(ProviderError::InvalidResponse)
    }
}

impl fmt::Debug for CmcProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CmcProvider")
            .field("base_url", &self.base_url)
            .field("api_key", &"<redacted>")
            .finish()
    }
}

#[async_trait]
impl PriceProvider for CmcProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Cmc
    }

    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError> {
        if symbols.is_empty() {
            return Ok(Vec::new());
        }

        let joined = symbols.join(",");
        // CMC's Basic plan allows a single `convert` option per request; asking
        // for `USD,MXN` returns 400 and fails the whole batch. Fetch USD first
        // (required), then MXN best-effort (optional) and merge.
        let usd = self.fetch_quotes(&joined, "USD").await?;
        let mxn = match self.fetch_quotes(&joined, "MXN").await {
            Ok(map) => Some(map),
            Err(error) => {
                tracing::warn!(
                    provider = "cmc",
                    error = ?error,
                    "MXN quotes unavailable; continuing with USD only"
                );
                None
            }
        };

        let mut quotes = Vec::new();
        for symbol in symbols {
            let Some(usd_entry) = find_symbol(&usd, symbol) else {
                continue;
            };
            let Some(item) = first_item(usd_entry) else {
                continue;
            };
            let Some(price_usd) = quote_price(item, "USD") else {
                return Err(ProviderError::InvalidResponse);
            };
            let price_mxn = mxn
                .as_ref()
                .and_then(|data| find_symbol(data, symbol))
                .and_then(first_item)
                .and_then(|item| quote_price(item, "MXN"));

            quotes.push(ProviderQuote {
                symbol: symbol.clone(),
                price_usd,
                price_mxn,
            });
        }

        Ok(quotes)
    }

    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError> {
        let url = self.endpoint("/tools/price-conversion");
        let body = send_json("cmc", || {
            self.client
                .get(&url)
                .header("X-CMC_PRO_API_KEY", &self.api_key)
                .header("Accept", "application/json")
                .header(reqwest::header::USER_AGENT, USER_AGENT)
                .query(&[("amount", "1"), ("symbol", "USD"), ("convert", "MXN")])
        })
        .await?;

        let rate = body
            .get("data")
            .and_then(|data| data.get("quote"))
            .and_then(|quote| quote.get("MXN"))
            .and_then(|mxn| mxn.get("price"))
            .and_then(decimal_from_json)
            .ok_or(ProviderError::InvalidResponse)?;

        Ok(Some(rate))
    }
}

fn first_item(entry: &Value) -> Option<&Value> {
    match entry {
        Value::Array(items) => items.first(),
        other => Some(other),
    }
}

fn quote_price(item: &Value, convert: &str) -> Option<Decimal> {
    item.get("quote")
        .and_then(|quote| quote.get(convert))
        .and_then(|entry| entry.get("price"))
        .and_then(decimal_from_json)
}

fn find_symbol<'a>(data: &'a serde_json::Map<String, Value>, symbol: &str) -> Option<&'a Value> {
    data.get(symbol)
        .or_else(|| data.get(&symbol.to_uppercase()))
        .or_else(|| {
            data.iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(symbol))
                .map(|(_, value)| value)
        })
}
