use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRef, FromRequestParts, Path, State};
use axum::http::StatusCode;

use super::dto::{
    ContributionResponse, CreateContributionRequest, CreateGoalRequest, GoalResponse,
    ListContributionsResponse, ListGoalsQuery, ListGoalsResponse, UpdateGoalRequest, parse_id,
};
use super::extract::{JsonBody, QueryParams};
use crate::features::auth::adapters::http::AuthUser;
use crate::features::goals::application::GoalService;
use crate::shared::error::AppError;

pub async fn create<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    JsonBody(body): JsonBody<CreateGoalRequest>,
) -> Result<(StatusCode, Json<GoalResponse>), AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let view = service.create(auth.id, body.into_new()?).await?;
    Ok((StatusCode::CREATED, Json(GoalResponse::from(view))))
}

pub async fn list<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    QueryParams(query): QueryParams<ListGoalsQuery>,
) -> Result<Json<ListGoalsResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let views = service
        .list(auth.id, query.include_archived.unwrap_or(false))
        .await?;
    Ok(Json(ListGoalsResponse {
        items: views.into_iter().map(GoalResponse::from).collect(),
    }))
}

pub async fn get<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<Json<GoalResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let view = service.get(auth.id, parse_id(&raw_id)?).await?;
    Ok(Json(GoalResponse::from(view)))
}

pub async fn update<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody<UpdateGoalRequest>,
) -> Result<Json<GoalResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let view = service
        .update(auth.id, parse_id(&raw_id)?, body.into_changes()?)
        .await?;
    Ok(Json(GoalResponse::from(view)))
}

pub async fn delete<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<StatusCode, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    service.delete(auth.id, parse_id(&raw_id)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_contribution<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody<CreateContributionRequest>,
) -> Result<(StatusCode, Json<ContributionResponse>), AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let contribution = service
        .add_contribution(auth.id, parse_id(&raw_id)?, body.into_new()?)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(ContributionResponse::from(contribution)),
    ))
}

pub async fn list_contributions<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<Json<ListContributionsResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    let contributions = service
        .list_contributions(auth.id, parse_id(&raw_id)?)
        .await?;
    Ok(Json(ListContributionsResponse {
        items: contributions
            .into_iter()
            .map(ContributionResponse::from)
            .collect(),
    }))
}

pub async fn delete_contribution<S>(
    State(service): State<Arc<GoalService>>,
    auth: AuthUser,
    Path((raw_id, raw_contribution_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<GoalService>: FromRef<S>,
{
    service
        .delete_contribution(auth.id, parse_id(&raw_id)?, parse_id(&raw_contribution_id)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
