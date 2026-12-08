use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use crate::features::companion::application::ports::{
    ChatProvider, ChatReply, ChatRequest, RawProposal,
};
use crate::features::companion::domain::CompanionError;

#[derive(Debug, Clone)]
pub struct OpenRouterChatConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub timeout_secs: u64,
    pub http_referer: Option<String>,
    pub app_title: Option<String>,
}

/// OpenAI-compatible chat client (OpenRouter by default): one call per user
/// message, JSON-mode reply with validated later by the application.
pub struct OpenRouterChatProvider {
    client: reqwest::Client,
    config: OpenRouterChatConfig,
}

impl OpenRouterChatProvider {
    pub fn new(config: OpenRouterChatConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs.max(1)))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { client, config }
    }
}

#[async_trait]
impl ChatProvider for OpenRouterChatProvider {
    fn model(&self) -> &str {
        &self.config.model
    }

    async fn complete(&self, request: ChatRequest) -> Result<ChatReply, CompanionError> {
        let mut messages = Vec::with_capacity(request.history.len() + 2);
        messages.push(json!({"role": "system", "content": request.system}));
        for turn in &request.history {
            messages.push(json!({"role": turn.role.as_str(), "content": turn.content}));
        }
        messages.push(json!({"role": "user", "content": request.user}));

        let body = json!({
            "model": self.config.model,
            "temperature": 0.3,
            "response_format": {"type": "json_object"},
            "messages": messages,
        });

        let mut builder = self
            .client
            .post(format!("{}/chat/completions", self.config.base_url))
            .bearer_auth(&self.config.api_key)
            .json(&body);
        if let Some(referer) = &self.config.http_referer {
            builder = builder.header("HTTP-Referer", referer);
        }
        if let Some(title) = &self.config.app_title {
            builder = builder.header("X-Title", title);
        }

        let response = builder.send().await.map_err(|error| {
            tracing::warn!(%error, "companion provider request failed");
            CompanionError::ProviderFailed
        })?;

        let status = response.status();
        if !status.is_success() {
            tracing::warn!(%status, "companion provider returned a non-success status");
            return Err(CompanionError::ProviderFailed);
        }

        let payload: ChatCompletion = response.json().await.map_err(|error| {
            tracing::warn!(%error, "companion provider response was not a chat completion");
            CompanionError::ProviderFailed
        })?;

        let content = payload
            .choices
            .first()
            .and_then(|choice| choice.message.content.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(CompanionError::InvalidOutput)?;

        let cleaned = strip_code_fences(content);
        match serde_json::from_str::<ModelReply>(cleaned) {
            Ok(reply) => Ok(ChatReply {
                content: reply.reply,
                proposals: reply.proposals,
            }),
            Err(error) => {
                tracing::warn!(
                    %error,
                    "companion provider returned prose instead of JSON; using it as the reply"
                );
                Ok(ChatReply {
                    content: content.to_string(),
                    proposals: Vec::new(),
                })
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct ChatCompletion {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Deserialize)]
struct Message {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ModelReply {
    #[serde(default)]
    reply: String,
    #[serde(default)]
    proposals: Vec<RawProposal>,
}

fn strip_code_fences(content: &str) -> &str {
    let trimmed = content.trim();
    if let Some(rest) = trimmed.strip_prefix("```json") {
        return rest.trim_end().strip_suffix("```").unwrap_or(rest).trim();
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        return rest.trim_end().strip_suffix("```").unwrap_or(rest).trim();
    }
    trimmed
}

/// Used when the companion is not configured: fails fast with `Unavailable`.
pub struct DisabledChatProvider;

#[async_trait]
impl ChatProvider for DisabledChatProvider {
    fn model(&self) -> &str {
        "disabled"
    }

    async fn complete(&self, _request: ChatRequest) -> Result<ChatReply, CompanionError> {
        Err(CompanionError::Unavailable)
    }
}
