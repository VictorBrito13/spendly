use async_trait::async_trait;
use reqwest::Client;
use rust_decimal::Decimal;

use super::http_support::{decimal_from_json, send_json};
use crate::features::prices::application::{PriceProvider, ProviderError, ProviderQuote};
use crate::features::prices::domain::ProviderId;

pub const DEFAULT_BASE_URL: &str = "https://api.frankfurter.dev";

pub struct FrankfurterProvider {
    client: Client,
    base_url: String,
}

impl FrankfurterProvider {
    pub fn new(client: Client, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    fn endpoint(&self, path: &str) -> String {
        format!("{}/{}", self.base_url, path.trim_start_matches('/'))
    }
}

impl std::fmt::Debug for FrankfurterProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrankfurterProvider")
            .field("base_url", &self.base_url)
            .finish()
    }
}

#[async_trait]
impl PriceProvider for FrankfurterProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Frankfurter
    }

    async fn latest_quotes(&self, symbols: &[String]) -> Result<Vec<ProviderQuote>, ProviderError> {
        let symbol = symbols.first().cloned().unwrap_or_default();
        Err(ProviderError::UnsupportedSymbol(symbol))
    }

    async fn usd_mxn_rate(&self) -> Result<Option<Decimal>, ProviderError> {
        let url = self.endpoint("/v1/latest");
        let body = send_json("frankfurter", || {
            self.client
                .get(&url)
                .header("Accept", "application/json")
                .query(&[("base", "USD"), ("symbols", "MXN")])
        })
        .await?;

        let rate = body
            .get("rates")
            .and_then(|rates| rates.get("MXN"))
            .and_then(decimal_from_json);

        Ok(rate)
    }
}
