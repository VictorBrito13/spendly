use std::time::Duration;

use crate::shared::state::AppState;

/// Spawns the background worker loop. Replace `run_sync` with real sync jobs
/// (Mercado Pago, Bitso, on-chain, prices) as integrations land.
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
