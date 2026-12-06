pub mod adapters;
pub mod application;
pub mod domain;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use reqwest::Client;
use sqlx::MySqlPool;

use crate::shared::config::Config;
use adapters::cmc::CmcProvider;
use adapters::coingecko::CoinGeckoProvider;
use adapters::frankfurter::FrankfurterProvider;
use adapters::{MySqlPriceRepository, SystemClock};
use application::{PriceProvider, PricesService};
use domain::ProviderId;

/// Builds the prices service: SQLx repository, env-configured HTTP providers and
/// the system clock. CMC is only wired when `CMC_API_KEY` is set.
pub fn build(pool: MySqlPool, config: &Config) -> Arc<PricesService> {
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_else(|error| {
            tracing::warn!(error = %error, "failed to build the price HTTP client; using defaults");
            Client::new()
        });

    let mut available: HashMap<ProviderId, Arc<dyn PriceProvider>> = HashMap::new();

    if let Some(api_key) = &config.cmc_api_key {
        available.insert(
            ProviderId::Cmc,
            Arc::new(CmcProvider::new(
                client.clone(),
                api_key.clone(),
                adapters::cmc::DEFAULT_BASE_URL,
            )),
        );
    } else {
        tracing::warn!("CMC_API_KEY is not set; the CoinMarketCap provider is disabled");
    }

    available.insert(
        ProviderId::CoinGecko,
        Arc::new(CoinGeckoProvider::new(
            client.clone(),
            config.coingecko_base_url.clone(),
            config.coingecko_api_key.clone(),
        )),
    );
    available.insert(
        ProviderId::Frankfurter,
        Arc::new(FrankfurterProvider::new(
            client,
            config.frankfurter_base_url.clone(),
        )),
    );

    let providers = ordered_providers(&config.price_provider_order, &available);
    let fx_providers = ordered_providers(&config.price_fx_provider_order, &available);

    Arc::new(PricesService::new(
        Arc::new(MySqlPriceRepository::new(pool)),
        providers,
        fx_providers,
        Arc::new(SystemClock),
        config.price_refresh_hours,
    ))
}

fn ordered_providers(
    order: &str,
    available: &HashMap<ProviderId, Arc<dyn PriceProvider>>,
) -> Vec<Arc<dyn PriceProvider>> {
    let mut providers = Vec::new();
    for token in order.split(',') {
        let token = token.trim();
        if token.is_empty() {
            continue;
        }
        let Some(provider_id) = ProviderId::parse(token) else {
            tracing::warn!(provider = token, "unknown provider in PRICE_PROVIDER_ORDER");
            continue;
        };
        let Some(provider) = available.get(&provider_id) else {
            tracing::warn!(
                provider = token,
                "provider is not configured and will be skipped"
            );
            continue;
        };
        if providers
            .iter()
            .any(|existing: &Arc<dyn PriceProvider>| existing.id() == provider_id)
        {
            continue;
        }
        providers.push(provider.clone());
    }
    providers
}
