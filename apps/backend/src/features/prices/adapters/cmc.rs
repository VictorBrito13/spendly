use std::fmt;

use async_trait::async_trait;
use reqwest::Client;
use rust_decimal::Decimal;
use serde_json::Value;

use super::http_support::{decimal_from_json, send_json};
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
        let url = self.endpoint("/cryptocurrency/quotes/latest");
        let body = send_json("cmc", || {
            self.client
                .get(&url)
                .header("X-CMC_PRO_API_KEY", &self.api_key)
                .header("Accept", "application/json")
                .query(&[("symbol", joined.as_str()), ("convert", "USD,MXN")])
        })
        .await?;

        let data = body
            .get("data")
            .and_then(Value::as_object)
            .ok_or(ProviderError::InvalidResponse)?;

        let mut quotes = Vec::new();
        for symbol in symbols {
            let Some(entry) = find_symbol(data, symbol) else {
                continue;
            };
            let item = if let Some(items) = entry.as_array() {
                items.first().ok_or(ProviderError::InvalidResponse)?
            } else {
                entry
            };
            let quote = item
                .get("quote")
                .and_then(Value::as_object)
                .ok_or(ProviderError::InvalidResponse)?;
            let price_usd = quote
                .get("USD")
                .and_then(|usd| usd.get("price"))
                .and_then(decimal_from_json)
                .ok_or(ProviderError::InvalidResponse)?;
            let price_mxn = quote
                .get("MXN")
                .and_then(|mxn| mxn.get("price"))
                .and_then(decimal_from_json);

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

fn find_symbol<'a>(data: &'a serde_json::Map<String, Value>, symbol: &str) -> Option<&'a Value> {
    data.get(symbol)
        .or_else(|| data.get(&symbol.to_uppercase()))
        .or_else(|| {
            data.iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(symbol))
                .map(|(_, value)| value)
        })
}
