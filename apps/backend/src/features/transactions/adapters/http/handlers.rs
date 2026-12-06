use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRef, FromRequestParts, Path, State};
use axum::http::StatusCode;
use uuid::Uuid;

use super::dto::{
    CreateTransactionRequest, ListTransactionsQuery, TransactionPageResponse, TransactionResponse,
    UpdateTransactionRequest,
};
use super::extract::{JsonBody, QueryParams};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::transactions::application::TransactionService;
use crate::shared::error::AppError;

pub async fn create<S>(
    State(service): State<Arc<TransactionService>>,
    auth: AuthUser,
    JsonBody(body): JsonBody<CreateTransactionRequest>,
) -> Result<(StatusCode, Json<TransactionResponse>), AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    let transaction = service.create(auth.id, body.into_new()?).await?;
    Ok((
        StatusCode::CREATED,
        Json(TransactionResponse::from(transaction)),
    ))
}

pub async fn list<S>(
    State(service): State<Arc<TransactionService>>,
    auth: AuthUser,
    QueryParams(query): QueryParams<ListTransactionsQuery>,
) -> Result<Json<TransactionPageResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    let (filter, page) = query.into_filter_and_page()?;
    let page = service.list(auth.id, filter, page).await?;
    Ok(Json(TransactionPageResponse {
        items: page
            .items
            .into_iter()
            .map(TransactionResponse::from)
            .collect(),
        page: page.page,
        limit: page.limit,
        total: page.total,
    }))
}

pub async fn get<S>(
    State(service): State<Arc<TransactionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<Json<TransactionResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    let id = parse_id(&raw_id)?;
    let transaction = service.get(auth.id, id).await?;
    Ok(Json(TransactionResponse::from(transaction)))
}

pub async fn update<S>(
    State(service): State<Arc<TransactionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody<UpdateTransactionRequest>,
) -> Result<Json<TransactionResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    let id = parse_id(&raw_id)?;
    let transaction = service.update(auth.id, id, body.into_changes()?).await?;
    Ok(Json(TransactionResponse::from(transaction)))
}

pub async fn delete<S>(
    State(service): State<Arc<TransactionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<StatusCode, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<TransactionService>: FromRef<S>,
{
    let id = parse_id(&raw_id)?;
    service.delete(auth.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::validation("id must be a valid UUID"))
}
