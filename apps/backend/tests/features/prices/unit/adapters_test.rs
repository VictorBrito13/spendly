use reqwest::Client;
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::super::support::dec;
use spendly_backend::features::prices::adapters::cmc::CmcProvider;
use spendly_backend::features::prices::adapters::coingecko::{CoinGeckoProvider, coingecko_id};
use spendly_backend::features::prices::adapters::frankfurter::FrankfurterProvider;
use spendly_backend::features::prices::application::{PriceProvider, ProviderError};
use spendly_backend::features::prices::domain::ProviderId;

fn client() -> Client {
    Client::builder()
        .timeout(std::time::Duration::from_secs(3))
        .build()
        .unwrap()
}

#[tokio::test]
async fn given_cmc_success_when_fetching_quotes_then_returns_positive_decimals_with_key_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .and(query_param("convert", "USD"))
        .and(header("X-CMC_PRO_API_KEY", "cmc-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "BTC": [{
                    "id": 1,
                    "symbol": "BTC",
                    "quote": { "USD": { "price": 60000.5 } }
                }]
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .and(query_param("convert", "MXN"))
        .and(header("X-CMC_PRO_API_KEY", "cmc-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "BTC": [{
                    "id": 1,
                    "symbol": "BTC",
                    "quote": { "MXN": { "price": 1050008.75 } }
                }]
            }
        })))
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "cmc-secret", server.uri());
    let quotes = provider.latest_quotes(&["BTC".to_string()]).await.unwrap();

    assert_eq!(provider.id(), ProviderId::Cmc);
    assert_eq!(quotes.len(), 1);
    assert_eq!(quotes[0].symbol, "BTC");
    assert_eq!(quotes[0].price_usd, dec("60000.5"));
    assert_eq!(quotes[0].price_mxn, Some(dec("1050008.75")));

    let requests = server.received_requests().await.unwrap();
    // Basic-plan safe: one request per convert currency, never `USD,MXN`.
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert!(
            !request
                .url
                .query()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .contains("cmc_api_key")
        );
        let convert = request
            .url
            .query_pairs()
            .find(|(key, _)| key == "convert")
            .map(|(_, value)| value.to_string());
        assert!(
            convert.as_deref().is_some_and(|value| !value.contains(',')),
            "single convert expected, got {convert:?}"
        );
    }
    assert!(!format!("{provider:?}").contains("cmc-secret"));
}

#[tokio::test]
async fn given_cmc_mxn_convert_rejected_when_fetching_quotes_then_keeps_usd_quote() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .and(query_param("convert", "USD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "BTC": [{
                    "id": 1,
                    "symbol": "BTC",
                    "quote": { "USD": { "price": 60000.5 } }
                }]
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .and(query_param("convert", "MXN"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "status": { "error_code": 400, "error_message": "plan limit" }
        })))
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "secret", server.uri());
    let quotes = provider.latest_quotes(&["BTC".to_string()]).await.unwrap();

    assert_eq!(quotes.len(), 1);
    assert_eq!(quotes[0].price_usd, dec("60000.5"));
    assert_eq!(quotes[0].price_mxn, None);
}

#[tokio::test]
async fn given_cmc_rate_limit_when_fetching_quotes_then_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "secret", server.uri());
    let error = provider
        .latest_quotes(&["BTC".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error, ProviderError::RateLimited);
}

#[tokio::test]
async fn given_cmc_server_error_when_fetching_quotes_then_retries_once_then_unavailable() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .respond_with(ResponseTemplate::new(500))
        .expect(2)
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "secret", server.uri());
    let error = provider
        .latest_quotes(&["BTC".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error, ProviderError::Unavailable);
    server.verify().await;
}

#[tokio::test]
async fn given_cmc_invalid_body_when_fetching_quotes_then_invalid_response() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/cryptocurrency/quotes/latest"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "nope": true })))
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "secret", server.uri());
    let error = provider
        .latest_quotes(&["BTC".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error, ProviderError::InvalidResponse);
}

#[tokio::test]
async fn given_cmc_fx_success_when_fetching_rate_then_returns_decimal() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/tools/price-conversion"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "symbol": "USD",
                "quote": { "MXN": { "price": 17.4321 } }
            }
        })))
        .mount(&server)
        .await;

    let provider = CmcProvider::new(client(), "secret", server.uri());
    let rate = provider.usd_mxn_rate().await.unwrap();

    assert_eq!(rate, Some(dec("17.4321")));
}

#[tokio::test]
async fn given_coingecko_success_when_fetching_quotes_then_maps_symbols_to_ids() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/simple/price"))
        .and(header("x-cg-demo-api-key", "cg-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "bitcoin": { "usd": 61000.25, "mxn": 1067504.37 },
            "ethereum": { "usd": 3000.5, "mxn": 52508.75 }
        })))
        .mount(&server)
        .await;

    let provider = CoinGeckoProvider::new(client(), server.uri(), Some("cg-secret".to_string()));
    let quotes = provider
        .latest_quotes(&["BTC".to_string(), "ETH".to_string()])
        .await
        .unwrap();

    assert_eq!(provider.id(), ProviderId::CoinGecko);
    assert_eq!(quotes.len(), 2);
    assert_eq!(quotes[0].symbol, "BTC");
    assert_eq!(quotes[0].price_usd, dec("61000.25"));
    assert_eq!(quotes[1].symbol, "ETH");
    assert_eq!(quotes[1].price_mxn, Some(dec("52508.75")));
    assert!(!format!("{provider:?}").contains("cg-secret"));
}

#[tokio::test]
async fn given_unknown_symbol_when_mapping_coingecko_then_none() {
    assert_eq!(coingecko_id("BTC"), Some("bitcoin"));
    assert_eq!(coingecko_id("XAUT"), Some("tether-gold"));
    assert_eq!(coingecko_id("DOGE"), None);
}

#[tokio::test]
async fn given_only_unknown_symbols_when_fetching_coingecko_then_empty_and_no_request() {
    let server = MockServer::start().await;
    let provider = CoinGeckoProvider::new(client(), server.uri(), None);
    let quotes = provider.latest_quotes(&["DOGE".to_string()]).await.unwrap();

    assert!(quotes.is_empty());
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn given_coingecko_rate_limit_when_fetching_quotes_then_rate_limited() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/simple/price"))
        .respond_with(ResponseTemplate::new(429))
        .mount(&server)
        .await;

    let provider = CoinGeckoProvider::new(client(), server.uri(), None);
    let error = provider
        .latest_quotes(&["BTC".to_string()])
        .await
        .unwrap_err();

    assert_eq!(error, ProviderError::RateLimited);
}

#[tokio::test]
async fn given_frankfurter_success_when_fetching_fx_then_returns_rate() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v1/latest"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "amount": 1.0,
            "base": "USD",
            "date": "2026-12-04",
            "rates": { "MXN": 17.5 }
        })))
        .mount(&server)
        .await;

    let provider = FrankfurterProvider::new(client(), server.uri());
    let rate = provider.usd_mxn_rate().await.unwrap();

    assert_eq!(provider.id(), ProviderId::Frankfurter);
    assert_eq!(rate, Some(dec("17.5")));
}

#[tokio::test]
async fn given_non_fx_symbols_when_fetching_frankfurter_quotes_then_unsupported_symbol() {
    let provider = FrankfurterProvider::new(client(), "http://127.0.0.1:9");
    let error = provider
        .latest_quotes(&["BTC".to_string()])
        .await
        .unwrap_err();

    assert!(matches!(error, ProviderError::UnsupportedSymbol(symbol) if symbol == "BTC"));
}
