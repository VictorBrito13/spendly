use std::sync::Arc;
use std::time::Duration;

use crate::features::prices::application::PricesService;
use crate::shared::config::Config;
use crate::shared::state::AppState;

/// Spawns the placeholder background worker loop. Kept for the other sync jobs;
/// the prices refresh scheduler is [`spawn_prices`].
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(60 * 60));

        loop {
            interval.tick().await;

            if let Err(err) = run_sync(&state).await {
                tracing::error!(error = %err, "scheduled sync failed");
            }
        }
    });
}

async fn run_sync(_state: &AppState) -> anyhow::Result<()> {
    tracing::debug!("scheduled sync tick");
    Ok(())
}

/// Spawns the daily price refresh. The first provider call happens on boot only
/// when today's rows are missing (the service itself skips assets that already
/// have a snapshot); subsequent calls wait for `PRICE_REFRESH_HOURS`. A value of
/// `0` disables the scheduler entirely.
pub fn spawn_prices(prices: Arc<PricesService>, config: &Config) {
    let hours = config.price_refresh_hours;
    if hours == 0 {
        tracing::info!("PRICE_REFRESH_HOURS=0; scheduled price refresh is disabled");
        return;
    }

    tokio::spawn(async move {
        run_price_refresh(&prices, "boot").await;

        let mut interval =
            tokio::time::interval(Duration::from_secs(hours.saturating_mul(60 * 60)));
        // The first tick is immediate; the boot refresh above already covers it.
        interval.tick().await;

        loop {
            interval.tick().await;
            run_price_refresh(&prices, "scheduled").await;
        }
    });
}

async fn run_price_refresh(prices: &PricesService, trigger: &str) {
    if !prices.has_providers() {
        tracing::warn!(
            trigger,
            "no price providers configured; scheduled refresh skipped"
        );
        return;
    }

    match prices.refresh_scheduled().await {
        Ok(report) => {
            tracing::info!(
                trigger,
                updated = report.updated,
                skipped = report.skipped,
                failures = report.failures.len(),
                "price refresh finished"
            );
        }
        Err(error) => {
            tracing::warn!(trigger, error = %error, "price refresh failed; keeping last good snapshots");
        }
    }
}
