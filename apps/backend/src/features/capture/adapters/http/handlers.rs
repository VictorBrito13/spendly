use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRef, FromRequestParts, Multipart, Path, State};
use axum::http::StatusCode;

use super::dto::{
    CaptureLogResponse, CaptureResponse, CommitCaptureRequest, CommitCaptureResponse, parse_id,
};
use super::extract::JsonBody;
use crate::features::auth::adapters::http::AuthUser;
use crate::features::capture::application::CaptureService;
use crate::shared::error::AppError;

pub async fn extract<S>(
    State(service): State<Arc<CaptureService>>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<Json<CaptureResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CaptureService>: FromRef<S>,
{
    let mut image: Option<Vec<u8>> = None;
    let mut mime = String::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::validation("invalid multipart body"))?
    {
        if field.name() == Some("image") {
            mime = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| AppError::validation("could not read the image field"))?;
            image = Some(bytes.to_vec());
            break;
        }
    }

    let image = image.ok_or_else(|| AppError::validation("image field is required"))?;
    let extraction = service.extract(auth.id, &image, &mime).await?;
    Ok(Json(CaptureResponse::from(extraction)))
}

pub async fn get<S>(
    State(service): State<Arc<CaptureService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<Json<CaptureLogResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CaptureService>: FromRef<S>,
{
    let log = service.get(auth.id, parse_id(&raw_id)?).await?;
    Ok(Json(CaptureLogResponse::from(log)))
}

pub async fn commit<S>(
    State(service): State<Arc<CaptureService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody<CommitCaptureRequest>,
) -> Result<(StatusCode, Json<CommitCaptureResponse>), AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CaptureService>: FromRef<S>,
{
    let drafts = body.into_drafts()?;
    let result = service.commit(auth.id, parse_id(&raw_id)?, drafts).await?;
    Ok((
        StatusCode::CREATED,
        Json(CommitCaptureResponse::from(result)),
    ))
}
