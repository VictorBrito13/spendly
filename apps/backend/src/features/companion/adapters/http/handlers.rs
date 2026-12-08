use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRef, FromRequestParts, Path, State};
use axum::http::StatusCode;

use super::dto::{
    ConversationResponse, ConversationSummaryResponse, CreateConversationRequest,
    ListConversationsResponse, ListMessagesResponse, MessageResponse, SendMessageRequest,
    SendMessageResponse, parse_id,
};
use super::extract::JsonBody;
use crate::features::auth::adapters::http::AuthUser;
use crate::features::companion::application::CompanionService;
use crate::shared::error::AppError;

pub async fn list_conversations<S>(
    State(service): State<Arc<CompanionService>>,
    auth: AuthUser,
) -> Result<Json<ListConversationsResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    let summaries = service.list_conversations(auth.id).await?;
    Ok(Json(ListConversationsResponse {
        items: summaries
            .into_iter()
            .map(ConversationSummaryResponse::from)
            .collect(),
    }))
}

pub async fn create_conversation<S>(
    State(service): State<Arc<CompanionService>>,
    auth: AuthUser,
    JsonBody(body): JsonBody<CreateConversationRequest>,
) -> Result<(StatusCode, Json<ConversationResponse>), AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    let conversation = service.create_conversation(auth.id, body.title).await?;
    Ok((
        StatusCode::CREATED,
        Json(ConversationResponse::from(conversation)),
    ))
}

pub async fn list_messages<S>(
    State(service): State<Arc<CompanionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<Json<ListMessagesResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    let messages = service.messages(auth.id, parse_id(&raw_id)?).await?;
    Ok(Json(ListMessagesResponse {
        items: messages.into_iter().map(MessageResponse::from).collect(),
    }))
}

pub async fn send_message<S>(
    State(service): State<Arc<CompanionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
    JsonBody(body): JsonBody<SendMessageRequest>,
) -> Result<Json<SendMessageResponse>, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    let sent = service
        .send(auth.id, parse_id(&raw_id)?, body.content)
        .await?;
    Ok(Json(SendMessageResponse {
        message: MessageResponse::from(sent.message),
        proposals: sent
            .proposals
            .into_iter()
            .map(super::dto::ProposalResponse::from)
            .collect(),
        warnings: sent.warnings,
    }))
}

pub async fn delete_conversation<S>(
    State(service): State<Arc<CompanionService>>,
    auth: AuthUser,
    Path(raw_id): Path<String>,
) -> Result<StatusCode, AppError>
where
    S: Clone + Send + Sync + 'static,
    AuthUser: FromRequestParts<S>,
    Arc<CompanionService>: FromRef<S>,
{
    service
        .delete_conversation(auth.id, parse_id(&raw_id)?)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
