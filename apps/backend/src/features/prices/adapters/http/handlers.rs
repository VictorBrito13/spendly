use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::Query;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::http::StatusCode;

use super::PriceApiError;
use super::dto::{
    FxQuery, FxResponse, LatestQuery, LatestResponse, ManualPriceRequest, RefreshReportResponse,
    RefreshRequestDto, SnapshotResponse,
};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::auth::domain::Role;
use crate::features::prices::application::{ManualPriceInput, PricesService, RefreshRequest};
use crate::features::prices::domain::PriceError;
use crate::shared::error::AppError;

pub async fn refresh(
    Extension(prices): Extension<Arc<PricesService>>,
    auth: AuthUser,
    payload: Result<Json<RefreshRequestDto>, JsonRejection>,
) -> Result<Json<RefreshReportResponse>, PriceApiError> {
    auth.require_role(Role::SuperAdmin)?;

    let body = match payload {
        Ok(Json(body)) => body,
        Err(rejection) if rejection.status() == StatusCode::UNSUPPORTED_MEDIA_TYPE => {
            RefreshRequestDto::default()
        }
        Err(rejection) => {
            return Err(PriceApiError::from(AppError::validation(
                rejection.body_text(),
            )));
        }
    };

    let report = prices.refresh(RefreshRequest::from(body)).await?;
    Ok(Json(report.into()))
}

pub async fn create_snapshot(
    Extension(prices): Extension<Arc<PricesService>>,
    auth: AuthUser,
    payload: Result<Json<ManualPriceRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<SnapshotResponse>), PriceApiError> {
    auth.require_role(Role::SuperAdmin)?;
    let body = parse_json(payload)?;
    let snapshot = prices.upsert_manual_price(input_from(body), true).await?;
    Ok((StatusCode::CREATED, Json(snapshot.into())))
}

pub async fn upsert_snapshot(
    Extension(prices): Extension<Arc<PricesService>>,
    auth: AuthUser,
    payload: Result<Json<ManualPriceRequest>, JsonRejection>,
) -> Result<Json<SnapshotResponse>, PriceApiError> {
    auth.require_role(Role::SuperAdmin)?;
    let body = parse_json(payload)?;
    let snapshot = prices.upsert_manual_price(input_from(body), false).await?;
    Ok(Json(snapshot.into()))
}

pub async fn latest(
    Extension(prices): Extension<Arc<PricesService>>,
    _auth: AuthUser,
    query: Result<Query<LatestQuery>, QueryRejection>,
) -> Result<Json<LatestResponse>, PriceApiError> {
    let query = parse_query(query)?;

    if let Some(currency) = &query.currency {
        if !currency.eq_ignore_ascii_case("USD") {
            return Err(PriceApiError::from(AppError::validation(
                "currency must be USD",
            )));
        }
    }

    let as_of = query.as_of.unwrap_or_else(|| prices.today());
    let latest = prices.latest(query.asset_id, as_of).await?;
    Ok(Json(latest.into()))
}

pub async fn fx(
    Extension(prices): Extension<Arc<PricesService>>,
    _auth: AuthUser,
    query: Result<Query<FxQuery>, QueryRejection>,
) -> Result<Json<FxResponse>, PriceApiError> {
    let query = parse_query(query)?;
    let as_of = query.as_of.unwrap_or_else(|| prices.today());
    let (quote, stale) = prices.get_fx_with_stale(as_of).await?;

    Ok(Json(FxResponse {
        date: quote.as_of,
        usd_mxn: quote.usd_mxn,
        provider: quote.provider.as_str().to_string(),
        is_manual: quote.is_manual,
        stale,
    }))
}

fn input_from(body: ManualPriceRequest) -> ManualPriceInput {
    ManualPriceInput {
        date: body.date,
        asset_id: body.asset_id,
        price_usd: body.price_usd,
        price_mxn: body.price_mxn,
    }
}

fn parse_json<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, PriceApiError> {
    match payload {
        Ok(Json(value)) => Ok(value),
        Err(rejection) => Err(PriceApiError::from(AppError::validation(
            rejection.body_text(),
        ))),
    }
}

fn parse_query<T>(query: Result<Query<T>, QueryRejection>) -> Result<T, PriceApiError> {
    match query {
        Ok(Query(value)) => Ok(value),
        Err(rejection) => Err(PriceApiError::from(AppError::validation(
            rejection.body_text(),
        ))),
    }
}

impl From<PriceError> for PriceApiError {
    fn from(error: PriceError) -> Self {
        match error {
            PriceError::InvalidPrice(message) => Self::App(AppError::Validation {
                code: "invalid_manual_price",
                message,
            }),
            PriceError::AssetNotFound => Self::App(AppError::Validation {
                code: "asset_not_found",
                message: "the asset does not exist in the catalog".to_string(),
            }),
            PriceError::ProviderUnavailable { provider } => Self::ServiceUnavailable {
                code: "price_provider_unavailable",
                message: format!("no price provider is available ({provider})"),
            },
            PriceError::RefreshFailed { .. } => Self::ServiceUnavailable {
                code: "price_refresh_failed",
                message: "price refresh failed; the last good snapshots were kept".to_string(),
            },
            PriceError::SnapshotExists => Self::App(AppError::Conflict {
                code: "price_snapshot_exists",
                message: "a manual price already exists for that date and asset".to_string(),
            }),
            PriceError::SnapshotNotFound => Self::App(AppError::NotFound {
                code: "price_not_found",
                message: "no price snapshot exists for the requested date".to_string(),
            }),
            PriceError::Forbidden => Self::App(AppError::Forbidden {
                code: "forbidden",
                message: "insufficient permissions".to_string(),
            }),
            PriceError::Validation(message) => Self::App(AppError::validation(message)),
            PriceError::Internal => Self::App(AppError::Internal),
        }
    }
}
