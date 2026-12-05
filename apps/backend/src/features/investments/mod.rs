pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::shared::adapters::prices::SqlPriceReader;
use adapters::persistence::{
    MySqlBalanceSnapshotRepository, MySqlInvestmentCatalogReader, MySqlInvestmentOpRepository,
};
use application::{InvestmentsService, SystemClock};

/// Builds the investments service from the shared pool. The price adapter is the
/// shared read-only `PriceReader` implementation; the clock is the system clock.
pub fn build(pool: MySqlPool) -> Arc<InvestmentsService> {
    Arc::new(InvestmentsService::new(
        Arc::new(MySqlInvestmentOpRepository::new(pool.clone())),
        Arc::new(MySqlBalanceSnapshotRepository::new(pool.clone())),
        Arc::new(MySqlInvestmentCatalogReader::new(pool.clone())),
        Arc::new(SqlPriceReader::new(pool)),
        Arc::new(SystemClock),
    ))
}
