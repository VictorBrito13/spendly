use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::Query;
use axum::extract::rejection::{JsonRejection, QueryRejection};

use super::dto::{
    DashboardQuery, ForecastParamsRequest, ForecastParamsResponse, ForecastQuery, ForecastResponse,
    KpiResponse, MonthlySummaryResponse, PeriodQuery, SavingsResponse, optional_month, parse_month,
};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::dashboards::application::DashboardsService;
use crate::features::dashboards::domain::{DashboardsError, MonthRange};
use crate::shared::error::AppError;

fn query_rejection(_: QueryRejection) -> AppError {
    AppError::validation("invalid query parameters")
}

fn resolve_period(
    service: &DashboardsService,
    query: PeriodQuery,
) -> Result<MonthRange, DashboardsError> {
    match (query.from.as_deref(), query.to.as_deref()) {
        (None, None) => Ok(service.default_period()),
        (Some(from), Some(to)) => {
            let from = parse_month("from", from)?;
            let to = parse_month("to", to)?;
            MonthRange::new(from, to)
        }
        _ => Err(DashboardsError::InvalidPeriod(
            "from and to must be provided together".to_string(),
        )),
    }
}

pub async fn get_dashboard(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
    query: Result<Query<DashboardQuery>, QueryRejection>,
) -> Result<Json<MonthlySummaryResponse>, AppError> {
    let Query(query) = query.map_err(query_rejection)?;
    let month =
        optional_month("month", query.month.as_deref())?.unwrap_or_else(|| service.current_month());
    let view = service.get_dashboard(auth.id, month).await?;
    Ok(Json(view.into()))
}

pub async fn get_savings(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
    query: Result<Query<PeriodQuery>, QueryRejection>,
) -> Result<Json<SavingsResponse>, AppError> {
    let Query(query) = query.map_err(query_rejection)?;
    let period = resolve_period(&service, query)?;
    let report = service.get_savings(auth.id, period).await?;
    Ok(Json(report.into()))
}

pub async fn get_kpis(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
    query: Result<Query<PeriodQuery>, QueryRejection>,
) -> Result<Json<Vec<KpiResponse>>, AppError> {
    let Query(query) = query.map_err(query_rejection)?;
    let period = resolve_period(&service, query)?;
    let kpis = service.get_kpis(auth.id, period).await?;
    Ok(Json(kpis.into_iter().map(KpiResponse::from).collect()))
}

pub async fn get_forecast(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
    query: Result<Query<ForecastQuery>, QueryRejection>,
) -> Result<Json<ForecastResponse>, AppError> {
    let Query(query) = query.map_err(query_rejection)?;
    let months = query.months()?;
    let as_of = query.as_of()?;
    let forecast = service.get_forecast(auth.id, as_of, months).await?;
    Ok(Json(forecast.into()))
}

pub async fn get_forecast_params(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
) -> Result<Json<ForecastParamsResponse>, AppError> {
    let view = service.get_forecast_params(auth.id).await?;
    Ok(Json(view.into()))
}

pub async fn save_forecast_params(
    Extension(service): Extension<Arc<DashboardsService>>,
    auth: AuthUser,
    body: Result<Json<ForecastParamsRequest>, JsonRejection>,
) -> Result<Json<ForecastParamsResponse>, AppError> {
    let Json(body) = body.map_err(|_| AppError::Validation {
        code: "invalid_forecast_params",
        message: "invalid forecast parameters body".to_string(),
    })?;
    let params = body.into_params()?;
    let view = service.save_forecast_params(auth.id, params).await?;
    Ok(Json(view.into()))
}
