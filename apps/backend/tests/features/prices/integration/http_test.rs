use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use rust_decimal::Decimal;
use serde_json::json;
use sqlx::MySqlPool;
use uuid::Uuid;

use super::super::support::{
    FakeProvider, FixedClock, admin_token, build_app, build_state, call, date, dec, user_token,
};
use spendly_backend::features::prices::application::{PriceProvider, ProviderError};
use spendly_backend::features::prices::domain::ProviderId;

const NOW: &str = "2026-12-04T18:00:00Z";

async fn asset_id(pool: &MySqlPool, symbol: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM assets WHERE symbol = ?")
        .bind(symbol)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert_snapshot(
    pool: &MySqlPool,
    date_value: &str,
    asset: Uuid,
    price_usd: &str,
    price_mxn: Option<&str>,
    provider: &str,
) {
    sqlx::query(
        "INSERT INTO price_snapshots (id, `date`, asset_id, price_usd, price_mxn, provider)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4())
    .bind(date(date_value))
    .bind(asset)
    .bind(dec(price_usd))
    .bind(price_mxn.map(dec))
    .bind(provider)
    .execute(pool)
    .await
    .unwrap();
}

fn app(
    pool: MySqlPool,
    providers: Vec<Arc<dyn PriceProvider>>,
    fx_providers: Vec<Arc<dyn PriceProvider>>,
) -> (Router, spendly_backend::shared::state::AppState) {
    let state = build_state(pool);
    let (app, _service) = build_app(
        state.clone(),
        providers,
        fx_providers,
        Arc::new(FixedClock::at(NOW)),
        24,
    );
    (app, state)
}

#[sqlx::test(migrations = "./migrations")]
async fn given_user_when_writing_or_forcing_refresh_then_403_but_reads_are_200(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    insert_snapshot(&pool, "2026-12-04", btc, "60000", None, "cmc").await;
    let (app, state) = app(pool, Vec::new(), Vec::new());
    let token = user_token(&state).await;

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/prices/latest?asset_id={btc}&as_of=2026-12-04"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        dec(body["items"][0]["price_usd"].as_str().unwrap()),
        dec("60000")
    );

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/refresh",
        Some(&token),
        Some(json!({ "force": true })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "forbidden");

    let (status, body) = call(
        &app,
        "PUT",
        "/api/v1/prices/snapshots",
        Some(&token),
        Some(json!({
            "date": "2026-12-04",
            "asset_id": btc,
            "price_usd": "60100"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "forbidden");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_manual_and_api_rows_when_getting_latest_then_manual_wins(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    insert_snapshot(&pool, "2026-12-04", btc, "60000", None, "cmc").await;

    let (app, state) = app(pool, Vec::new(), Vec::new());
    let admin = admin_token(&state).await;
    let user = user_token(&state).await;

    let (status, _) = call(
        &app,
        "PUT",
        "/api/v1/prices/snapshots",
        Some(&admin),
        Some(json!({
            "date": "2026-12-04",
            "asset_id": btc,
            "price_usd": "60100"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/prices/latest?asset_id={btc}&as_of=2026-12-04"),
        Some(&user),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["items"][0]["provider"], "manual");
    assert_eq!(body["items"][0]["is_manual"], true);
    assert_eq!(
        dec(body["items"][0]["price_usd"].as_str().unwrap()),
        dec("60100")
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_snapshots_when_listing_all_latest_then_mxn_is_derived_from_fx(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    let usd = asset_id(&pool, "USD").await;
    insert_snapshot(&pool, "2026-12-04", btc, "60000", None, "cmc").await;
    insert_snapshot(&pool, "2026-12-04", usd, "1", Some("17.5"), "cmc").await;

    let (app, state) = app(pool, Vec::new(), Vec::new());
    let user = user_token(&state).await;

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/prices/latest?as_of=2026-12-04",
        Some(&user),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let items = body["items"].as_array().unwrap();
    let symbols: Vec<&str> = items
        .iter()
        .map(|item| item["symbol"].as_str().unwrap())
        .collect();
    assert!(symbols.contains(&"BTC"));
    assert!(symbols.contains(&"USD"));
    assert!(symbols.contains(&"MXN"));
    let mxn = items.iter().find(|item| item["symbol"] == "MXN").unwrap();
    assert_eq!(
        dec(mxn["price_usd"].as_str().unwrap()),
        Decimal::ONE.checked_div(dec("17.5")).unwrap()
    );
    assert_eq!(body["refresh_interval_hours"], 24);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_super_admin_when_refreshing_with_fake_provider_then_rows_and_summary_written(
    pool: MySqlPool,
) {
    let btc = asset_id(&pool, "BTC").await;
    let eth = asset_id(&pool, "ETH").await;
    let fake = Arc::new(
        FakeProvider::new(ProviderId::CoinGecko)
            .with_quote("BTC", dec("60000"), Some(dec("1050000")))
            .with_quote("ETH", dec("3000"), Some(dec("52500")))
            .with_rate(dec("17.5")),
    );
    let (app, state) = app(pool.clone(), vec![fake.clone()], vec![fake.clone()]);
    let admin = admin_token(&state).await;

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/refresh",
        Some(&admin),
        Some(json!({
            "asset_ids": [btc, eth],
            "force": true
        })),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["updated"], 2);
    assert_eq!(body["skipped"], 0);
    assert_eq!(body["provider_attempts"][0]["provider"], "coingecko");
    assert_eq!(body["provider_attempts"][0]["status"], "ok");

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM price_snapshots WHERE provider = 'coingecko'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_today_snapshot_when_refreshing_without_force_then_asset_is_skipped(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    insert_snapshot(&pool, "2026-12-04", btc, "60000", None, "cmc").await;
    let fake =
        Arc::new(FakeProvider::new(ProviderId::CoinGecko).with_quote("BTC", dec("61000"), None));
    let (app, state) = app(pool, vec![fake.clone()], Vec::new());
    let admin = admin_token(&state).await;

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/refresh",
        Some(&admin),
        Some(json!({ "asset_ids": [btc], "force": false })),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["updated"], 0);
    assert_eq!(body["skipped"], 1);
    assert_eq!(fake.quote_calls(), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_post_then_put_when_manual_snapshot_exists_then_409_then_replaced(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    insert_snapshot(&pool, "2026-12-04", btc, "60000", None, "cmc").await;
    let (app, state) = app(pool.clone(), Vec::new(), Vec::new());
    let admin = admin_token(&state).await;
    let payload = json!({
        "date": "2026-12-04",
        "asset_id": btc,
        "price_usd": "60100"
    });

    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/prices/snapshots",
        Some(&admin),
        Some(payload.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/snapshots",
        Some(&admin),
        Some(payload.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "price_snapshot_exists");

    let (status, body) = call(
        &app,
        "PUT",
        "/api/v1/prices/snapshots",
        Some(&admin),
        Some(json!({
            "date": "2026-12-04",
            "asset_id": btc,
            "price_usd": "60200"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["provider"], "manual");
    assert_eq!(dec(body["price_usd"].as_str().unwrap()), dec("60200"));

    let counts: (i64, i64) = sqlx::query_as(
        "SELECT
            CAST(SUM(provider = 'manual') AS SIGNED),
            CAST(SUM(provider = 'cmc') AS SIGNED)
         FROM price_snapshots WHERE asset_id = ? AND `date` = '2026-12-04'",
    )
    .bind(btc)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (1, 1));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_manual_values_when_writing_then_422_codes_are_stable(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    let usd = asset_id(&pool, "USD").await;
    let (app, state) = app(pool, Vec::new(), Vec::new());
    let admin = admin_token(&state).await;

    let cases = vec![
        (
            json!({ "date": "2026-12-04", "asset_id": btc, "price_usd": "0" }),
            "invalid_manual_price",
        ),
        (
            json!({ "date": "2026-12-10", "asset_id": btc, "price_usd": "60000" }),
            "invalid_manual_price",
        ),
        (
            json!({ "date": "2026-12-04", "asset_id": usd, "price_usd": "2", "price_mxn": "17.5" }),
            "invalid_manual_price",
        ),
        (
            json!({ "date": "2026-12-04", "asset_id": Uuid::from_u128(999), "price_usd": "1" }),
            "asset_not_found",
        ),
        (
            json!({ "date": "2026-12-04", "asset_id": btc, "price_usd": "60000", "provider": "manual" }),
            "validation_error",
        ),
    ];

    for (payload, expected_code) in cases {
        let (status, body) = call(
            &app,
            "POST",
            "/api/v1/prices/snapshots",
            Some(&admin),
            Some(payload),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["code"], expected_code, "{body}");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_total_provider_failure_when_refreshing_then_503_and_last_good_row_is_kept(
    pool: MySqlPool,
) {
    let btc = asset_id(&pool, "BTC").await;
    insert_snapshot(&pool, "2026-12-03", btc, "59000", None, "cmc").await;
    let fake = Arc::new(
        FakeProvider::new(ProviderId::Cmc)
            .failing_quotes(ProviderError::Unavailable)
            .failing_fx(ProviderError::Unavailable),
    );
    let (app, state) = app(pool.clone(), vec![fake.clone()], vec![fake]);
    let admin = admin_token(&state).await;

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/refresh",
        Some(&admin),
        Some(json!({ "force": true })),
    )
    .await;

    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "price_refresh_failed");

    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM price_snapshots WHERE provider = 'cmc'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_cmc_and_coingecko_fail_fx_when_refreshing_then_frankfurter_row_is_written(
    pool: MySqlPool,
) {
    let usd = asset_id(&pool, "USD").await;
    let cmc = Arc::new(
        FakeProvider::new(ProviderId::Cmc)
            .failing_quotes(ProviderError::Unavailable)
            .failing_fx(ProviderError::Unavailable),
    );
    let coingecko = Arc::new(
        FakeProvider::new(ProviderId::CoinGecko).failing_quotes(ProviderError::Unavailable),
    );
    let frankfurter = Arc::new(FakeProvider::new(ProviderId::Frankfurter).with_rate(dec("17.5")));
    let (app, state) = app(
        pool.clone(),
        vec![cmc.clone()],
        vec![cmc, coingecko, frankfurter],
    );
    let admin = admin_token(&state).await;

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/prices/refresh",
        Some(&admin),
        Some(json!({ "asset_ids": [usd], "force": true })),
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["updated"], 1);

    let (provider, rate): (String, Decimal) =
        sqlx::query_as("SELECT provider, price_mxn FROM price_snapshots WHERE asset_id = ?")
            .bind(usd)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(provider, "frankfurter");
    assert_eq!(rate, dec("17.5"));
}

#[sqlx::test(migrations = "./migrations")]
async fn given_fx_manual_override_when_reading_fx_then_manual_wins(pool: MySqlPool) {
    let usd = asset_id(&pool, "USD").await;
    insert_snapshot(&pool, "2026-12-04", usd, "1", Some("17.5"), "cmc").await;
    let (app, state) = app(pool, Vec::new(), Vec::new());
    let admin = admin_token(&state).await;
    let user = user_token(&state).await;

    let (status, _) = call(
        &app,
        "PUT",
        "/api/v1/prices/snapshots",
        Some(&admin),
        Some(json!({
            "date": "2026-12-04",
            "asset_id": usd,
            "price_usd": "1",
            "price_mxn": "17.6"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/prices/fx?as_of=2026-12-04",
        Some(&user),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(dec(body["usd_mxn"].as_str().unwrap()), dec("17.6"));
    assert_eq!(body["provider"], "manual");
    assert_eq!(body["is_manual"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unauthenticated_when_reading_prices_then_401(pool: MySqlPool) {
    let (app, _state) = app(pool, Vec::new(), Vec::new());

    let (status, _) = call(&app, "GET", "/api/v1/prices/latest", None, None).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_no_matching_snapshot_when_reading_latest_then_404_price_not_found(pool: MySqlPool) {
    let btc = asset_id(&pool, "BTC").await;
    let (app, state) = app(pool, Vec::new(), Vec::new());
    let user = user_token(&state).await;

    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/prices/latest?asset_id={btc}"),
        Some(&user),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "price_not_found");
}
