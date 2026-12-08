pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;
use std::time::Duration;

use sqlx::MySqlPool;

use crate::features::transactions::application::TransactionService;
use crate::shared::config::Config;
use crate::shared::rate_limit::RateLimiter;
use adapters::persistence::{MySqlCaptureLogRepository, MySqlCategoryReader};
use adapters::transactions_sink::{TransactionCaptureSink, UnavailableTransactionSink};
use adapters::vision::{
    DisabledVisionExtractor, OpenRouterVisionConfig, OpenRouterVisionExtractor,
};
use application::{SystemClock, TracingAuditSink, VisionExtractor};

pub use application::{CaptureExtraction, CaptureService, CommitResult, CreatedItem, RejectedItem};

/// Builds the capture service for the shared `AppState`. Without a provider,
/// key and model the extractor is disabled and the API returns 503.
pub fn build(
    pool: MySqlPool,
    transactions: Arc<TransactionService>,
    config: &Config,
) -> Arc<CaptureService> {
    let vision: Arc<dyn VisionExtractor> = match vision_config(config) {
        Some(vision_config) => Arc::new(OpenRouterVisionExtractor::new(vision_config)),
        None => Arc::new(DisabledVisionExtractor),
    };

    let rate_limiter = Arc::new(RateLimiter::new(
        config.capture_rate_limit_per_hour.max(1),
        Duration::from_secs(3_600),
    ));

    Arc::new(CaptureService::new(
        vision,
        Arc::new(MySqlCaptureLogRepository::new(pool.clone())),
        Arc::new(TransactionCaptureSink::new(transactions)),
        Arc::new(MySqlCategoryReader::new(pool)),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
        rate_limiter,
        config.capture_max_image_bytes,
    ))
}

/// Minimal service for app states that never exercise capture (tests).
pub fn build_unconfigured(pool: MySqlPool) -> Arc<CaptureService> {
    let rate_limiter = Arc::new(RateLimiter::new(30, Duration::from_secs(3_600)));
    Arc::new(CaptureService::new(
        Arc::new(DisabledVisionExtractor),
        Arc::new(MySqlCaptureLogRepository::new(pool.clone())),
        Arc::new(UnavailableTransactionSink),
        Arc::new(MySqlCategoryReader::new(pool)),
        Arc::new(SystemClock),
        Arc::new(TracingAuditSink),
        rate_limiter,
        8 * 1024 * 1024,
    ))
}

fn vision_config(config: &Config) -> Option<OpenRouterVisionConfig> {
    if !config.capture_enabled() {
        return None;
    }
    Some(OpenRouterVisionConfig {
        base_url: config.capture_base_url.clone(),
        api_key: config.capture_api_key.clone()?,
        model: config.capture_model.clone()?,
        timeout_secs: config.capture_timeout_secs,
        http_referer: config.capture_http_referer.clone(),
        app_title: config.capture_app_title.clone(),
    })
}
