use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{FromRequestParts, Request};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use serde_json::{Value, json};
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
use spendly_backend::features::imports;
use spendly_backend::features::imports::application::service::ImportService;
use spendly_backend::shared::error::AppError;

use super::support::{RecordingInvestmentWriter, RecordingTransactionWriter, test_config};

const PASSWORD: &str = "correct-horse-battery";

#[derive(Clone)]
struct TestState {
    auth: Arc<AuthService>,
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

fn build_app(pool: MySqlPool) -> (Router, TestState) {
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
    let service: Arc<ImportService> = imports::build(
        pool,
        Arc::new(RecordingTransactionWriter::default()),
        Arc::new(RecordingInvestmentWriter::default()),
        &test_config(),
    );
    let router = imports::adapters::http::router_with_service::<TestState>(service);
    let state = TestState { auth };
    let app = Router::<TestState>::new()
        .nest("/api/v1", router)
        .with_state(state.clone());
    (app, state)
}

async fn token(state: &TestState, email: &str) -> String {
    state.auth.register(email, PASSWORD).await.unwrap();
    state
        .auth
        .login(email, PASSWORD)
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
    content_type: Option<&str>,
    body: Body,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if let Some(content_type) = content_type {
        builder = builder.header("content-type", content_type);
    }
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

fn multipart_body(csv: &str) -> (String, String) {
    let boundary = "spendly-boundary";
    let body = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"fixture.csv\"\r\n\
         Content-Type: text/csv\r\n\r\n\
         {csv}\r\n\
         --{boundary}\r\n\
         Content-Disposition: form-data; name=\"dataset_kind\"\r\n\r\n\
         transactions\r\n\
         --{boundary}--\r\n"
    );
    (format!("multipart/form-data; boundary={boundary}"), body)
}

#[sqlx::test(migrations = "./migrations")]
async fn given_no_token_when_calling_imports_then_401_problem(pool: MySqlPool) {
    let (app, _state) = build_app(pool);
    let (status, body) = call(&app, "GET", "/api/v1/imports", None, None, Body::empty()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "missing_token");
    assert_eq!(body["status"], 401);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_multipart_upload_when_valid_then_201_preview_and_detail(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = token(&state, "owner@example.com").await;
    let (content_type, body) = multipart_body(
        "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto\n8/5/2024,300,0,x,,\n",
    );
    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&token),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["status"], "pending_review");
    assert_eq!(created["total_rows"], 1);
    assert_eq!(created["mapping_source"], "deterministic");
    let batch_id = created["id"].as_str().unwrap();

    let (status, detail) = call(
        &app,
        "GET",
        &format!("/api/v1/imports/{batch_id}"),
        Some(&token),
        None,
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["rows"].as_array().unwrap().len(), 1);
    assert_eq!(detail["rows"][0]["status"], "new");
    assert_eq!(detail["rows"][0]["amount"], "300");

    let (status, history) = call(
        &app,
        "GET",
        "/api/v1/imports",
        Some(&token),
        None,
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["items"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_foreign_batch_when_getting_over_http_then_404(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let owner = token(&state, "owner@example.com").await;
    let (content_type, body) = multipart_body(
        "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto\n8/5/2024,300,0,x,,\n",
    );
    let (_, created) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&owner),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    let batch_id = created["id"].as_str().unwrap();
    let other = token(&state, "other@example.com").await;
    let (status, body) = call(
        &app,
        "GET",
        &format!("/api/v1/imports/{batch_id}"),
        Some(&other),
        None,
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "import_not_found");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_json_field_when_patching_rows_then_invalid_body(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = token(&state, "owner@example.com").await;
    let (content_type, body) = multipart_body(
        "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto\n8/5/2024,300,0,x,,\n",
    );
    let (_, created) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&token),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    let batch_id = created["id"].as_str().unwrap();
    let (status, body) = call(
        &app,
        "PATCH",
        &format!("/api/v1/imports/{batch_id}/rows"),
        Some(&token),
        Some("application/json"),
        Body::from(
            json!({"row_ids": [Uuid::new_v4()], "include": false, "bogus": true}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "invalid_body");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_user_when_patching_mapping_with_header_names_then_reextracted(
    pool: MySqlPool,
) {
    let (app, state) = build_app(pool.clone());
    let token = token(&state, "owner@example.com").await;
    let (content_type, body) = multipart_body("Fecha,Monto,Concepto\n2024-08-05,145,Comida\n");
    let (status, created) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&token),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["rejected_rows"], 1);
    let batch_id = created["id"].as_str().unwrap();

    let patch = json!({
        "mapping": {
            "date": "Fecha",
            "expense_amount": "Monto",
            "note": "Concepto"
        }
    });
    let (status, updated) = call(
        &app,
        "PATCH",
        &format!("/api/v1/imports/{batch_id}/mapping"),
        Some(&token),
        Some("application/json"),
        Body::from(patch.to_string()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["rejected_rows"], 0);
    assert_eq!(updated["mapping_source"], "manual");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_upload_with_xlsx_magic_then_unsupported_file(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = token(&state, "owner@example.com").await;
    let boundary = "spendly-boundary";
    let content_type = format!("multipart/form-data; boundary={boundary}");
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"book.xlsx\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(b"PK\x03\x04not really a workbook");
    body.extend_from_slice(
        format!(
            "\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"dataset_kind\"\r\n\r\ntransactions\r\n--{boundary}--\r\n"
        )
        .as_bytes(),
    );
    let (status, response) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&token),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(response["code"], "unsupported_file");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_pending_batch_when_deleted_then_204_and_cancelled(pool: MySqlPool) {
    let (app, state) = build_app(pool.clone());
    let token = token(&state, "owner@example.com").await;
    let (content_type, body) = multipart_body(
        "Dia (mm/dd/yyyy),Ingreso,Gasto,Nota,,Categoría del gasto\n8/5/2024,300,0,x,,\n",
    );
    let (_, created) = call(
        &app,
        "POST",
        "/api/v1/imports",
        Some(&token),
        Some(&content_type),
        Body::from(body),
    )
    .await;
    let batch_id = created["id"].as_str().unwrap();
    let (status, _) = call(
        &app,
        "DELETE",
        &format!("/api/v1/imports/{batch_id}"),
        Some(&token),
        None,
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, detail) = call(
        &app,
        "GET",
        &format!("/api/v1/imports/{batch_id}"),
        Some(&token),
        None,
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["batch"]["status"], "cancelled");
}
