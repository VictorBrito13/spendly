use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

use spendly_backend::features::auth::adapters::persistence::{
    MySqlRefreshTokenRepository, MySqlUserRepository,
};
use spendly_backend::features::auth::adapters::security::{
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::prices::adapters::{
    MySqlPriceRepository, SystemClock as PricesClock,
};
use spendly_backend::features::prices::application::PricesService;
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::features::{catalogs, dashboards, imports, investments, transactions};
use spendly_backend::shared::rate_limit::RateLimiter;
use spendly_backend::shared::router;
use spendly_backend::shared::state::AppState;

const PASSWORD: &str = "correct-horse-battery";

fn auth_service(pool: &MySqlPool) -> AuthService {
    AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(SystemClock),
        900,
        604_800,
    )
}

fn build_app(pool: MySqlPool) -> (Router, AppState) {
    let auth = Arc::new(auth_service(&pool));
    let catalogs = catalogs::build(pool.clone());
    let transactions = transactions::build(pool.clone());
    let investments = investments::build(pool.clone());
    let portfolio = investments::build_portfolio_reader(investments.clone(), pool.clone());
    let dashboards = dashboards::build(pool.clone(), portfolio);
    let imports = imports::build_minimal(
        pool.clone(),
        Arc::new(TransactionImportWriter::new(transactions.clone())),
        Arc::new(InvestmentImportWriter::new(investments.clone())),
    );
    let prices = Arc::new(PricesService::new(
        Arc::new(MySqlPriceRepository::new(pool.clone())),
        Vec::new(),
        Vec::new(),
        Arc::new(PricesClock),
        0,
    ));
    let state = AppState {
        goals: spendly_backend::features::goals::build(pool.clone()),
        capture: spendly_backend::features::capture::build_unconfigured(pool.clone()),
        companion: spendly_backend::features::companion::build_unconfigured(pool.clone()),
        pool,
        auth,
        catalogs,
        transactions,
        investments,
        prices,
        dashboards,
        imports,
        cookie_secure: false,
        rate_limiter: Arc::new(RateLimiter::new(1000, Duration::from_secs(60))),
    };
    (router::build(state.clone()), state)
}

async fn user_token(state: &AppState) -> String {
    state
        .auth
        .register("user@example.com", PASSWORD)
        .await
        .unwrap();
    state
        .auth
        .login("user@example.com", PASSWORD)
        .await
        .unwrap()
        .access
        .token
}

async fn admin_token(state: &AppState) -> String {
    state
        .auth
        .bootstrap_admin(Some("admin@example.com"), Some(PASSWORD))
        .await
        .unwrap();
    state
        .auth
        .login("admin@example.com", PASSWORD)
        .await
        .unwrap()
        .access
        .token
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    let body = match body {
        Some(body) => {
            builder = builder.header("content-type", "application/json");
            Body::from(body.to_string())
        }
        None => Body::empty(),
    };

    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };

    (status, body)
}

async fn category_id_by_name(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM categories WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn custodian_id_by_name(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM custodians WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn asset_id_by_symbol(pool: &MySqlPool, symbol: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM assets WHERE symbol = ?")
        .bind(symbol)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn given_user_when_reading_catalogs_then_200_with_seeds_and_no_usage(pool: MySqlPool) {
    let (app, state) = build_app(pool);
    let token = user_token(&state).await;

    let (status, body) = call(&app, "GET", "/api/v1/categories", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);
    assert_eq!(body["limit"], 100);
    assert_eq!(body["offset"], 0);
    assert_eq!(body["items"][0]["name"], "Cultura");
    for item in body["items"].as_array().unwrap() {
        assert!(item.get("usage_count").is_none());
    }

    let (status, body) = call(&app, "GET", "/api/v1/custodians", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 6);
    let bitso = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "Bitso")
        .unwrap();
    assert_eq!(bitso["type"], "exchange");
    for item in body["items"].as_array().unwrap() {
        assert_eq!(item["active"], true);
        assert!(item.get("usage_count").is_none());
    }

    let (status, body) = call(&app, "GET", "/api/v1/assets", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 11);
    let symbols: Vec<&str> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["symbol"].as_str().unwrap())
        .collect();
    let mut sorted = symbols.clone();
    sorted.sort();
    assert_eq!(symbols, sorted);
    let mxn = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["symbol"] == "MXN")
        .unwrap();
    assert_eq!(mxn["class"], "fiat");
    assert!(mxn["kind"].is_null());
    assert_eq!(mxn["decimals"], 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_user_when_calling_admin_catalog_routes_then_forbidden(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = user_token(&state).await;
    let category = category_id_by_name(&pool, "Necesario").await;
    let custodian = custodian_id_by_name(&pool, "Revolut").await;
    let asset = asset_id_by_symbol(&pool, "BTC").await;

    let requests = [
        ("GET", "/api/v1/admin/catalogs/categories".to_string(), None),
        ("GET", "/api/v1/admin/catalogs/custodians".to_string(), None),
        ("GET", "/api/v1/admin/catalogs/assets".to_string(), None),
        (
            "POST",
            "/api/v1/admin/catalogs/categories".to_string(),
            Some(json!({ "name": "Hogar" })),
        ),
        (
            "POST",
            "/api/v1/admin/catalogs/custodians".to_string(),
            Some(json!({ "name": "Nu", "type": "bank" })),
        ),
        (
            "POST",
            "/api/v1/admin/catalogs/assets".to_string(),
            Some(json!({ "symbol": "SOL", "class": "crypto", "kind": "coin" })),
        ),
        (
            "PATCH",
            format!("/api/v1/admin/catalogs/categories/{category}"),
            Some(json!({ "name": "Otro" })),
        ),
        (
            "PATCH",
            format!("/api/v1/admin/catalogs/custodians/{custodian}"),
            Some(json!({ "active": false })),
        ),
        (
            "PATCH",
            format!("/api/v1/admin/catalogs/assets/{asset}"),
            Some(json!({ "decimals": 6 })),
        ),
        (
            "DELETE",
            format!("/api/v1/admin/catalogs/categories/{category}"),
            None,
        ),
        (
            "DELETE",
            format!("/api/v1/admin/catalogs/custodians/{custodian}"),
            None,
        ),
        (
            "DELETE",
            format!("/api/v1/admin/catalogs/assets/{asset}"),
            None,
        ),
    ];

    for (method, uri, body) in requests {
        let (status, response) = call(&app, method, &uri, Some(&token), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");
        assert_eq!(response["code"], "forbidden", "{method} {uri}");
    }

    let (status, _) = call(&app, "GET", "/api/v1/categories", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_super_admin_when_crudding_category_then_defaults_and_partial_patch_hold(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool);
    let token = admin_token(&state).await;

    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/admin/catalogs/categories",
        Some(&token),
        Some(json!({ "name": "  Hogar  " })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["name"], "Hogar");
    assert_eq!(created["counts_as_real_spending"], true);
    assert!(created.get("usage_count").is_none());
    let id = created["id"].as_str().unwrap();

    let (status, listed) = call(
        &app,
        "GET",
        "/api/v1/admin/catalogs/categories?q=hogar",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["total"], 1);
    assert_eq!(listed["items"][0]["usage_count"], 0);

    let (status, updated) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/categories/{id}"),
        Some(&token),
        Some(json!({ "counts_as_real_spending": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Hogar");
    assert_eq!(updated["counts_as_real_spending"], false);

    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/admin/catalogs/categories/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, listed) = call(&app, "GET", "/api/v1/categories", Some(&token), None).await;
    assert_eq!(listed["total"], 4);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_super_admin_when_crudding_custodian_then_defaults_and_partial_patch_hold(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool);
    let token = admin_token(&state).await;

    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/admin/catalogs/custodians",
        Some(&token),
        Some(json!({ "name": "Nu", "type": "bank" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["name"], "Nu");
    assert_eq!(created["type"], "bank");
    assert_eq!(created["active"], true);
    let id = created["id"].as_str().unwrap();

    let (status, updated) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/custodians/{id}"),
        Some(&token),
        Some(json!({ "active": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["name"], "Nu");
    assert_eq!(updated["type"], "bank");
    assert_eq!(updated["active"], false);

    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/admin/catalogs/custodians/{id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_super_admin_when_crudding_asset_then_class_kind_and_decimals_hold(pool: MySqlPool) {
    let (app, state) = build_app(pool);
    let token = admin_token(&state).await;

    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/admin/catalogs/assets",
        Some(&token),
        Some(json!({ "symbol": "  sol  ", "class": "crypto", "kind": "coin" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["symbol"], "SOL");
    assert_eq!(created["class"], "crypto");
    assert_eq!(created["kind"], "coin");
    assert_eq!(created["decimals"], 8);
    let id = created["id"].as_str().unwrap();

    let (status, fiat) = call(
        &app,
        "POST",
        "/api/v1/admin/catalogs/assets",
        Some(&token),
        Some(json!({ "symbol": "ARS", "class": "fiat" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(fiat["kind"], Value::Null);
    assert_eq!(fiat["decimals"], 2);
    let fiat_id = fiat["id"].as_str().unwrap();

    let (status, updated) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/assets/{id}"),
        Some(&token),
        Some(json!({ "kind": "stablecoin", "decimals": 6 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["symbol"], "SOL");
    assert_eq!(updated["kind"], "stablecoin");
    assert_eq!(updated["decimals"], 6);

    let (status, converted) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/assets/{id}"),
        Some(&token),
        Some(json!({ "class": "fiat", "kind": null, "decimals": 2 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(converted["class"], "fiat");
    assert!(converted["kind"].is_null());
    assert_eq!(converted["decimals"], 2);

    for asset_id in [id, fiat_id] {
        let (status, _) = call(
            &app,
            "DELETE",
            &format!("/api/v1/admin/catalogs/assets/{asset_id}"),
            Some(&token),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn given_duplicate_catalog_values_when_creating_or_updating_then_conflict(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = admin_token(&state).await;
    let category = category_id_by_name(&pool, "Necesario").await;
    let btc = asset_id_by_symbol(&pool, "BTC").await;

    let cases = [
        (
            "/api/v1/admin/catalogs/categories",
            json!({ "name": "necesario" }),
            "duplicate_catalog_name",
        ),
        (
            "/api/v1/admin/catalogs/custodians",
            json!({ "name": "revolut", "type": "bank" }),
            "duplicate_catalog_name",
        ),
        (
            "/api/v1/admin/catalogs/assets",
            json!({ "symbol": "btc", "class": "crypto", "kind": "coin" }),
            "duplicate_asset_symbol",
        ),
    ];

    for (uri, body, code) in cases {
        let (status, response) = call(&app, "POST", uri, Some(&token), Some(body)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{uri}");
        assert_eq!(response["code"], code, "{uri}");
    }

    let (status, response) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/categories/{category}"),
        Some(&token),
        Some(json!({ "name": "Opcional" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["code"], "duplicate_catalog_name");

    let (status, response) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/assets/{btc}"),
        Some(&token),
        Some(json!({ "symbol": "ETH" })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(response["code"], "duplicate_asset_symbol");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_catalogs_in_use_when_deleting_then_conflict_and_rows_remain(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = admin_token(&state).await;
    let owner: Uuid = sqlx::query_scalar("select id from users where email = ?")
        .bind("admin@example.com")
        .fetch_one(&pool)
        .await
        .unwrap();
    let category = category_id_by_name(&pool, "Necesario").await;
    let custodian = custodian_id_by_name(&pool, "Revolut").await;
    let btc = asset_id_by_symbol(&pool, "BTC").await;
    let eth = asset_id_by_symbol(&pool, "ETH").await;

    sqlx::query(
        "INSERT INTO transactions (id, owner_id, date, type, amount, category_id) \
         VALUES (?, ?, CURDATE(), 'expense', 10, ?)",
    )
    .bind(Uuid::new_v4())
    .bind(owner)
    .bind(category)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO investment_ops \
         (id, owner_id, date, asset_id, type, quantity, custodian_id) \
         VALUES (?, ?, CURDATE(), ?, 'buy', 1, ?)",
    )
    .bind(Uuid::new_v4())
    .bind(owner)
    .bind(btc)
    .bind(custodian)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO price_snapshots (id, date, asset_id, price_usd, provider) \
         VALUES (?, CURDATE(), ?, 100, 'manual')",
    )
    .bind(Uuid::new_v4())
    .bind(eth)
    .execute(&pool)
    .await
    .unwrap();

    for (kind, id) in [
        ("categories", category),
        ("custodians", custodian),
        ("assets", btc),
        ("assets", eth),
    ] {
        let (status, response) = call(
            &app,
            "DELETE",
            &format!("/api/v1/admin/catalogs/{kind}/{id}"),
            Some(&token),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT, "{kind} {id}");
        assert_eq!(response["code"], "catalog_in_use", "{kind} {id}");
        assert!(
            response["detail"].as_str().unwrap().contains('1'),
            "{kind} {id}"
        );
    }

    let categories: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM categories")
        .fetch_one(&pool)
        .await
        .unwrap();
    let custodians: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM custodians")
        .fetch_one(&pool)
        .await
        .unwrap();
    let assets: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(categories, 4);
    assert_eq!(custodians, 6);
    assert_eq!(assets, 11);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_filters_when_listing_catalogs_then_filtering_ordering_and_envelope_hold(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let admin = admin_token(&state).await;

    let (status, body) = call(&app, "GET", "/api/v1/categories?q=nec", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["name"], "Necesario");

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/categories?limit=2&offset=1",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 4);
    assert_eq!(body["limit"], 2);
    assert_eq!(body["offset"], 1);
    assert_eq!(body["items"].as_array().unwrap().len(), 2);
    assert_eq!(body["items"][0]["name"], "Extraordinario");
    assert_eq!(body["items"][1]["name"], "Necesario");

    let revolut = custodian_id_by_name(&pool, "Revolut").await;
    let (status, _) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/custodians/{revolut}"),
        Some(&admin),
        Some(json!({ "active": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/custodians?active=false",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 1);
    assert_eq!(body["items"][0]["name"], "Revolut");

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/custodians?active=true",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/categories?active=true",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "validation_error");

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/categories?limit=501",
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "validation_error");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_catalog_payloads_when_writing_then_validation_error(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = admin_token(&state).await;
    let category = category_id_by_name(&pool, "Necesario").await;

    let cases = [
        json!({ "symbol": "BAD/SYM", "class": "crypto", "kind": "coin" }),
        json!({ "symbol": "BADDEC", "class": "fiat", "decimals": 8 }),
        json!({ "symbol": "BADKIND", "class": "crypto", "kind": "metal" }),
        json!({ "symbol": "NOKIND", "class": "fiat", "kind": "coin" }),
        json!({ "symbol": "waytoolongsymbolnamethatisover20", "class": "crypto", "kind": "coin" }),
    ];

    for body in cases {
        let (status, response) = call(
            &app,
            "POST",
            "/api/v1/admin/catalogs/assets",
            Some(&token),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response["code"], "validation_error");
    }

    let (status, response) = call(
        &app,
        "PATCH",
        &format!("/api/v1/admin/catalogs/categories/{category}"),
        Some(&token),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "validation_error");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_catalog_ids_when_updating_or_deleting_then_not_found(pool: MySqlPool) {
    let (app, state) = build_app(pool);
    let token = admin_token(&state).await;
    let missing = Uuid::new_v4();

    for (kind, body) in [
        ("categories", json!({ "name": "Otro" })),
        ("custodians", json!({ "active": false })),
        ("assets", json!({ "decimals": 6 })),
    ] {
        let (status, response) = call(
            &app,
            "PATCH",
            &format!("/api/v1/admin/catalogs/{kind}/{missing}"),
            Some(&token),
            Some(body),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{kind}");
        assert_eq!(response["code"], "catalog_not_found", "{kind}");

        let (status, response) = call(
            &app,
            "DELETE",
            &format!("/api/v1/admin/catalogs/{kind}/{missing}"),
            Some(&token),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{kind}");
        assert_eq!(response["code"], "catalog_not_found", "{kind}");
    }
}
