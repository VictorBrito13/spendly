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
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock as AuthSystemClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::catalogs;
use spendly_backend::features::investments::adapters::import_writer::InvestmentImportWriter;
use spendly_backend::features::investments::adapters::persistence::{
    MySqlBalanceSnapshotRepository, MySqlInvestmentCatalogReader, MySqlInvestmentOpRepository,
};
use spendly_backend::features::investments::application::{Clock, InvestmentsService};
use spendly_backend::features::prices::adapters::{
    MySqlPriceRepository, SystemClock as PricesClock,
};
use spendly_backend::features::prices::application::PricesService;
use spendly_backend::features::transactions::adapters::import_writer::TransactionImportWriter;
use spendly_backend::features::{dashboards, imports, transactions};
use spendly_backend::shared::rate_limit::RateLimiter;
use spendly_backend::shared::state::AppState;

use super::super::unit::support::FakePriceReader;

pub const PASSWORD: &str = "correct-horse-battery";

fn auth_service(pool: &MySqlPool) -> AuthService {
    AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(AuthSystemClock),
        900,
        604_800,
    )
}

pub fn build_service(
    pool: &MySqlPool,
    prices: Arc<FakePriceReader>,
    clock: Arc<dyn Clock>,
) -> Arc<InvestmentsService> {
    Arc::new(InvestmentsService::new(
        Arc::new(MySqlInvestmentOpRepository::new(pool.clone())),
        Arc::new(MySqlBalanceSnapshotRepository::new(pool.clone())),
        Arc::new(MySqlInvestmentCatalogReader::new(pool.clone())),
        prices,
        clock,
    ))
}

pub fn build_app(pool: &MySqlPool, service: Arc<InvestmentsService>) -> (Router, AppState) {
    let auth = Arc::new(auth_service(pool));
    let catalogs = catalogs::build(pool.clone());
    let transactions = transactions::build(pool.clone());
    let portfolio = spendly_backend::features::investments::build_portfolio_reader(
        service.clone(),
        pool.clone(),
    );
    let dashboards = dashboards::build(pool.clone(), portfolio);
    let imports = imports::build_minimal(
        pool.clone(),
        Arc::new(TransactionImportWriter::new(transactions.clone())),
        Arc::new(InvestmentImportWriter::new(service.clone())),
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
        pool: pool.clone(),
        auth,
        catalogs,
        transactions,
        investments: service.clone(),
        prices,
        dashboards,
        imports,
        cookie_secure: false,
        rate_limiter: Arc::new(RateLimiter::new(1000, Duration::from_secs(60))),
    };
    let app = Router::new()
        .nest(
            "/api/v1",
            spendly_backend::features::investments::adapters::http::router(service),
        )
        .with_state(state.clone());
    (app, state)
}

pub async fn register(state: &AppState, email: &str) -> (String, Uuid) {
    let user = state.auth.register(email, PASSWORD).await.unwrap();
    let session = state.auth.login(email, PASSWORD).await.unwrap();
    (session.access.token, user.id)
}

pub async fn call(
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

pub async fn asset_id(pool: &MySqlPool, symbol: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM assets WHERE symbol = ?")
        .bind(symbol)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub async fn custodian_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM custodians WHERE name = ?")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[allow(clippy::too_many_arguments)]
pub fn operation_body(
    date: &str,
    asset_id: Uuid,
    op_type: &str,
    quantity: &str,
    fiat_amount: Option<&str>,
    price_usd: Option<&str>,
    fee_usd: Option<&str>,
    custodian_id: Option<Uuid>,
) -> Value {
    let mut body = json!({
        "date": date,
        "asset_id": asset_id,
        "type": op_type,
        "quantity": quantity,
    });
    if let Some(fiat_amount) = fiat_amount {
        body["fiat_amount"] = json!(fiat_amount);
    }
    if let Some(price_usd) = price_usd {
        body["price_usd"] = json!(price_usd);
    }
    if let Some(fee_usd) = fee_usd {
        body["fee_usd"] = json!(fee_usd);
    }
    if let Some(custodian_id) = custodian_id {
        body["custodian_id"] = json!(custodian_id);
    }
    body
}

pub async fn count_ops(pool: &MySqlPool, owner_id: Uuid) -> i64 {
    sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM investment_ops WHERE owner_id = ?")
        .bind(owner_id)
        .fetch_one(pool)
        .await
        .unwrap()
}
