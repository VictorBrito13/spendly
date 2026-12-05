use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use uuid::Uuid;

use super::AuthUser;
use super::dto::{
    AssetResponse, CatalogListResponse, CategoryResponse, CreateAssetRequest,
    CreateCategoryRequest, CreateCustodianRequest, CustodianResponse, ListQuery,
    UpdateAssetRequest, UpdateCategoryRequest, UpdateCustodianRequest,
};
use crate::features::auth::domain::Role;
use crate::features::catalogs::application::{CatalogPage, WithUsage};
use crate::features::catalogs::domain::{
    Asset, AssetClass, AssetKind, CatalogError, CatalogKind, Category, Custodian, CustodianType,
};
use crate::shared::error::AppError;
use crate::shared::request_id;
use crate::shared::state::AppState;

pub async fn list_categories(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<CategoryResponse>>, AppError> {
    let page = state.catalogs.list_categories(query.into_filter()).await?;
    Ok(Json(category_page(page)))
}

pub async fn list_custodians(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<CustodianResponse>>, AppError> {
    let page = state.catalogs.list_custodians(query.into_filter()).await?;
    Ok(Json(custodian_page(page)))
}

pub async fn list_assets(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<AssetResponse>>, AppError> {
    let page = state.catalogs.list_assets(query.into_filter()).await?;
    Ok(Json(asset_page(page)))
}

pub async fn admin_list_categories(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<CategoryResponse>>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let page = state
        .catalogs
        .list_categories_admin(query.into_filter())
        .await?;
    Ok(Json(category_admin_page(page)))
}

pub async fn admin_list_custodians(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<CustodianResponse>>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let page = state
        .catalogs
        .list_custodians_admin(query.into_filter())
        .await?;
    Ok(Json(custodian_admin_page(page)))
}

pub async fn admin_list_assets(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListQuery>,
) -> Result<Json<CatalogListResponse<AssetResponse>>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let page = state
        .catalogs
        .list_assets_admin(query.into_filter())
        .await?;
    Ok(Json(asset_admin_page(page)))
}

pub async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateCategoryRequest>,
) -> Result<(StatusCode, Json<CategoryResponse>), AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let category = state
        .catalogs
        .create_category(&body.name, body.counts_as_real_spending)
        .await?;
    audit(
        auth.id,
        "catalog.create",
        CatalogKind::Categories,
        category.id,
        "success",
        None,
    );
    Ok((StatusCode::CREATED, Json(category.into())))
}

pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let category = state
        .catalogs
        .update_category(id, body.name.as_deref(), body.counts_as_real_spending)
        .await?;
    audit(
        auth.id,
        "catalog.update",
        CatalogKind::Categories,
        category.id,
        "success",
        None,
    );
    Ok(Json(category.into()))
}

pub async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    match state.catalogs.delete_category(id).await {
        Ok(()) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Categories,
                id,
                "success",
                None,
            );
            Ok(StatusCode::NO_CONTENT)
        }
        Err(CatalogError::InUse { count }) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Categories,
                id,
                "denied",
                Some(count),
            );
            Err(CatalogError::InUse { count }.into())
        }
        Err(err) => Err(err.into()),
    }
}

pub async fn create_custodian(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateCustodianRequest>,
) -> Result<(StatusCode, Json<CustodianResponse>), AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let custodian_type = parse_custodian_type(&body.custodian_type)?;
    let custodian = state
        .catalogs
        .create_custodian(&body.name, custodian_type, body.active)
        .await?;
    audit(
        auth.id,
        "catalog.create",
        CatalogKind::Custodians,
        custodian.id,
        "success",
        None,
    );
    Ok((StatusCode::CREATED, Json(custodian.into())))
}

pub async fn update_custodian(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateCustodianRequest>,
) -> Result<Json<CustodianResponse>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let custodian_type = match body.custodian_type.as_deref() {
        Some(raw) => Some(parse_custodian_type(raw)?),
        None => None,
    };
    let custodian = state
        .catalogs
        .update_custodian(id, body.name.as_deref(), custodian_type, body.active)
        .await?;
    audit(
        auth.id,
        "catalog.update",
        CatalogKind::Custodians,
        custodian.id,
        "success",
        None,
    );
    Ok(Json(custodian.into()))
}

pub async fn delete_custodian(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    match state.catalogs.delete_custodian(id).await {
        Ok(()) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Custodians,
                id,
                "success",
                None,
            );
            Ok(StatusCode::NO_CONTENT)
        }
        Err(CatalogError::InUse { count }) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Custodians,
                id,
                "denied",
                Some(count),
            );
            Err(CatalogError::InUse { count }.into())
        }
        Err(err) => Err(err.into()),
    }
}

pub async fn create_asset(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CreateAssetRequest>,
) -> Result<(StatusCode, Json<AssetResponse>), AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let class = parse_asset_class(&body.class)?;
    let kind = match body.kind.as_deref() {
        Some(raw) => Some(parse_asset_kind(raw)?),
        None => None,
    };
    let asset = state
        .catalogs
        .create_asset(&body.symbol, class, kind, body.decimals)
        .await?;
    audit(
        auth.id,
        "catalog.create",
        CatalogKind::Assets,
        asset.id,
        "success",
        None,
    );
    Ok((StatusCode::CREATED, Json(asset.into())))
}

pub async fn update_asset(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAssetRequest>,
) -> Result<Json<AssetResponse>, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    let class = match body.class.as_deref() {
        Some(raw) => Some(parse_asset_class(raw)?),
        None => None,
    };
    let kind = match body.kind {
        Some(Some(raw)) => Some(Some(parse_asset_kind(&raw)?)),
        Some(None) => Some(None),
        None => None,
    };
    let asset = state
        .catalogs
        .update_asset(id, body.symbol.as_deref(), class, kind, body.decimals)
        .await?;
    audit(
        auth.id,
        "catalog.update",
        CatalogKind::Assets,
        asset.id,
        "success",
        None,
    );
    Ok(Json(asset.into()))
}

pub async fn delete_asset(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    auth.require_role(Role::SuperAdmin)?;
    match state.catalogs.delete_asset(id).await {
        Ok(()) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Assets,
                id,
                "success",
                None,
            );
            Ok(StatusCode::NO_CONTENT)
        }
        Err(CatalogError::InUse { count }) => {
            audit(
                auth.id,
                "catalog.delete",
                CatalogKind::Assets,
                id,
                "denied",
                Some(count),
            );
            Err(CatalogError::InUse { count }.into())
        }
        Err(err) => Err(err.into()),
    }
}

fn parse_custodian_type(raw: &str) -> Result<CustodianType, AppError> {
    CustodianType::parse(raw)
        .ok_or_else(|| AppError::validation("type must be one of bank, exchange, wallet, cash"))
}

fn parse_asset_class(raw: &str) -> Result<AssetClass, AppError> {
    AssetClass::parse(raw).ok_or_else(|| {
        AppError::validation("class must be one of fiat, crypto, commodity, security")
    })
}

fn parse_asset_kind(raw: &str) -> Result<AssetKind, AppError> {
    AssetKind::parse(raw).ok_or_else(|| {
        AppError::validation("kind must be one of coin, stablecoin, metal, stock, etf, bond")
    })
}

fn category_page(page: CatalogPage<Category>) -> CatalogListResponse<CategoryResponse> {
    CatalogListResponse {
        items: page.items.into_iter().map(CategoryResponse::from).collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn custodian_page(page: CatalogPage<Custodian>) -> CatalogListResponse<CustodianResponse> {
    CatalogListResponse {
        items: page
            .items
            .into_iter()
            .map(CustodianResponse::from)
            .collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn asset_page(page: CatalogPage<Asset>) -> CatalogListResponse<AssetResponse> {
    CatalogListResponse {
        items: page.items.into_iter().map(AssetResponse::from).collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn category_admin_page(
    page: CatalogPage<WithUsage<Category>>,
) -> CatalogListResponse<CategoryResponse> {
    CatalogListResponse {
        items: page
            .items
            .into_iter()
            .map(|entry| CategoryResponse::from(entry.item).with_usage(entry.usage_count))
            .collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn custodian_admin_page(
    page: CatalogPage<WithUsage<Custodian>>,
) -> CatalogListResponse<CustodianResponse> {
    CatalogListResponse {
        items: page
            .items
            .into_iter()
            .map(|entry| CustodianResponse::from(entry.item).with_usage(entry.usage_count))
            .collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn asset_admin_page(page: CatalogPage<WithUsage<Asset>>) -> CatalogListResponse<AssetResponse> {
    CatalogListResponse {
        items: page
            .items
            .into_iter()
            .map(|entry| AssetResponse::from(entry.item).with_usage(entry.usage_count))
            .collect(),
        total: page.total,
        limit: page.limit,
        offset: page.offset,
    }
}

fn audit(
    actor_id: Uuid,
    action: &str,
    kind: CatalogKind,
    target_id: Uuid,
    result: &str,
    count: Option<i64>,
) {
    tracing::info!(
        target: "audit",
        actor_id = %actor_id,
        action = action,
        target_kind = kind.as_str(),
        target_id = %target_id,
        result = result,
        count = count,
        trace_id = request_id::current().as_deref().unwrap_or("-"),
        "catalog mutation"
    );
}
