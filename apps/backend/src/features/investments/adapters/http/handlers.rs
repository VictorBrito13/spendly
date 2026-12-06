use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path, Query};
use axum::http::StatusCode;
use uuid::Uuid;

use super::dto::{
    ConversionResponse, CreateConversionRequest, CreateOperationRequest,
    CustodianPortfolioResponse, ListOperationsQuery, OperationListResponse, OperationResponse,
    PortfolioQuery, PortfolioResponse, UpdateOperationRequest,
};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::investments::application::{InvestmentsService, OpFilter};
use crate::features::investments::domain::InvestmentOpType;
use crate::shared::error::AppError;
use crate::shared::request_id;

pub async fn create_operation(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Json(body): Json<CreateOperationRequest>,
) -> Result<(StatusCode, Json<OperationResponse>), AppError> {
    let input = body.into_input()?;
    let op = service.create_operation(auth.id, input).await?;
    audit(auth.id, "investment.create", op.id, "success");
    Ok((StatusCode::CREATED, Json(op.into())))
}

pub async fn list_operations(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Query(query): Query<ListOperationsQuery>,
) -> Result<Json<OperationListResponse>, AppError> {
    let op_type = query
        .op_type
        .as_deref()
        .map(|raw| {
            InvestmentOpType::parse(raw).ok_or_else(|| AppError::Validation {
                code: "invalid_operation",
                message: "unknown investment operation type".into(),
            })
        })
        .transpose()?;
    let filter = OpFilter {
        from: query.from,
        to: query.to,
        asset_id: query.asset_id,
        custodian_id: query.custodian_id,
        op_type,
        cursor: query.cursor,
        limit: query.limit.unwrap_or(0),
    };
    let page = service.list_operations(auth.id, filter).await?;
    Ok(Json(OperationListResponse {
        items: page
            .items
            .into_iter()
            .map(OperationResponse::from)
            .collect(),
        next_cursor: page.next_cursor,
    }))
}

pub async fn get_operation(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<OperationResponse>, AppError> {
    let op = service.get_operation(auth.id, id).await?;
    Ok(Json(op.into()))
}

pub async fn update_operation(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateOperationRequest>,
) -> Result<Json<OperationResponse>, AppError> {
    let input = body.into_input()?;
    let op = service.update_operation(auth.id, id, input).await?;
    audit(auth.id, "investment.update", op.id, "success");
    Ok(Json(op.into()))
}

pub async fn delete_operation(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service.delete_operation(auth.id, id).await?;
    audit(auth.id, "investment.delete", id, "success");
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_conversion(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Json(body): Json<CreateConversionRequest>,
) -> Result<(StatusCode, Json<ConversionResponse>), AppError> {
    let input = body.into_input()?;
    let pair = service.create_conversion(auth.id, input).await?;
    audit(
        auth.id,
        "investment.conversion.create",
        pair.conversion_id,
        "success",
    );
    Ok((
        StatusCode::CREATED,
        Json(ConversionResponse {
            conversion_id: pair.conversion_id,
            out: pair.out.into(),
            in_op: pair.in_op.into(),
        }),
    ))
}

pub async fn get_portfolio(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Query(query): Query<PortfolioQuery>,
) -> Result<Json<PortfolioResponse>, AppError> {
    let currency = query.display_currency()?;
    let portfolio = service
        .get_portfolio(auth.id, query.as_of, currency)
        .await?;
    Ok(Json(PortfolioResponse::from_view(portfolio)))
}

pub async fn get_portfolio_by_custodian(
    Extension(service): Extension<Arc<InvestmentsService>>,
    auth: AuthUser,
    Query(query): Query<PortfolioQuery>,
) -> Result<Json<CustodianPortfolioResponse>, AppError> {
    let _ = query.display_currency()?;
    let portfolio = service
        .get_portfolio_by_custodian(auth.id, query.as_of)
        .await?;
    Ok(Json(CustodianPortfolioResponse::from_view(portfolio)))
}

fn audit(actor_id: Uuid, action: &str, target_id: Uuid, result: &str) {
    tracing::info!(
        target: "audit",
        actor_id = %actor_id,
        action = action,
        target_kind = "investment_op",
        target_id = %target_id,
        result = result,
        trace_id = request_id::current().as_deref().unwrap_or("-"),
        "investment mutation"
    );
}
