pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;
use std::time::Duration;

use sqlx::MySqlPool;

use crate::features::dashboards::application::DashboardsService;
use crate::features::goals::application::GoalService;
use crate::shared::config::Config;
use crate::shared::rate_limit::RateLimiter;
use adapters::chat::{DisabledChatProvider, OpenRouterChatConfig, OpenRouterChatProvider};
use adapters::context::{EmptyContextReader, GoalsDashboardsContextReader};
use adapters::persistence::{MySqlConversationRepository, MySqlMessageRepository};
use application::{ChatProvider, SystemClock, TracingAuditSink};

pub use application::{CompanionService, ConversationSummary, SentMessage};

/// Builds the companion service. Without a provider, key and model the chat is
/// disabled and the API returns 503.
pub fn build(
    pool: MySqlPool,
    goals: Arc<GoalService>,
    dashboards: Arc<DashboardsService>,
    config: &Config,
) -> Arc<CompanionService> {
    let provider: Arc<dyn ChatProvider> = match chat_config(config) {
        Some(chat_config) => Arc::new(OpenRouterChatProvider::new(chat_config)),
        None => Arc::new(DisabledChatProvider),
    };

    let rate_limiter = Arc::new(RateLimiter::new(
        config.companion_rate_limit_per_hour.max(1),
        Duration::from_secs(3_600),
    ));

    Arc::new(CompanionService::new(
        provider,
        Arc::new(MySqlConversationRepository::new(pool.clone())),
        Arc::new(MySqlMessageRepository::new(pool.clone())),
        Arc::new(GoalsDashboardsContextReader::new(goals, dashboards)),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
        rate_limiter,
        config.companion_history_turns,
        config.companion_max_message_chars,
    ))
}

/// Minimal service for app states that never exercise the companion (tests).
pub fn build_unconfigured(pool: MySqlPool) -> Arc<CompanionService> {
    let rate_limiter = Arc::new(RateLimiter::new(30, Duration::from_secs(3_600)));
    Arc::new(CompanionService::new(
        Arc::new(DisabledChatProvider),
        Arc::new(MySqlConversationRepository::new(pool.clone())),
        Arc::new(MySqlMessageRepository::new(pool.clone())),
        Arc::new(EmptyContextReader),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
        rate_limiter,
        20,
        2000,
    ))
}

fn chat_config(config: &Config) -> Option<OpenRouterChatConfig> {
    if !config.companion_enabled() {
        return None;
    }
    Some(OpenRouterChatConfig {
        base_url: config.companion_base_url.clone(),
        api_key: config.companion_api_key.clone()?,
        model: config.companion_model.clone()?,
        timeout_secs: config.companion_timeout_secs,
        http_referer: config.companion_http_referer.clone(),
        app_title: config.companion_app_title.clone(),
    })
}
