use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{FromRef, FromRequestParts};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::http::{Request, StatusCode};
use serde_json::Value;
use sqlx::MySqlPool;
use tower::ServiceExt;
use uuid::Uuid;

use spendly_backend::features::auth::adapters::http::AuthUser;
use spendly_backend::features::auth::adapters::persistence::{
    MySqlRefreshTokenRepository, MySqlUserRepository,
};
use spendly_backend::features::auth::adapters::security::{
    Argon2Hasher, JwtIssuer, Sha256TokenGenerator, SystemClock,
};
use spendly_backend::features::auth::application::AuthService;
use spendly_backend::features::transactions;
use spendly_backend::features::transactions::application::TransactionService;
use spendly_backend::shared::error::AppError;

pub const PASSWORD: &str = "correct-horse-battery";

#[derive(Clone)]
pub struct TestState {
    pub auth: Arc<AuthService>,
    pub transactions: Arc<TransactionService>,
}

impl FromRef<TestState> for Arc<TransactionService> {
    fn from_ref(state: &TestState) -> Self {
        state.transactions.clone()
    }
}

impl FromRequestParts<TestState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &TestState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| {
                AppError::unauthorized("missing_token", "missing Authorization header")
            })?;
        let token = header
            .strip_prefix("Bearer ")
            .filter(|token| !token.is_empty())
            .ok_or_else(|| AppError::unauthorized("invalid_token", "expected a Bearer token"))?;
        let context = state.auth.authenticate(token).await?;
        Ok(Self {
            id: context.user_id,
            role: context.role,
        })
    }
}

pub fn build_app(pool: MySqlPool) -> (Router, TestState) {
    let auth = Arc::new(AuthService::new(
        Arc::new(MySqlUserRepository::new(pool.clone())),
        Arc::new(MySqlRefreshTokenRepository::new(pool.clone())),
        Arc::new(Argon2Hasher),
        Arc::new(JwtIssuer::new("test-secret", 900)),
        Arc::new(Sha256TokenGenerator),
        Arc::new(SystemClock),
        900,
        604_800,
    ));
    let transactions = transactions::build(pool);
    let state = TestState { auth, transactions };
    let router = Router::<TestState>::new()
        .nest(
            "/api/v1",
            transactions::adapters::http::router_with_state::<TestState>(),
        )
        .with_state(state.clone());
    (router, state)
}

pub async fn user_token(state: &TestState, email: &str) -> String {
    state.auth.register(email, PASSWORD).await.unwrap();
    state
        .auth
        .login(email, PASSWORD)
        .await
        .unwrap()
        .access
        .token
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
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };

    (status, body)
}

pub async fn category_id(pool: &MySqlPool, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM categories WHERE name = ?")
        .bind(name)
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

pub async fn user_id(pool: &MySqlPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
        .bind(email)
        .fetch_one(pool)
        .await
        .unwrap()
}
