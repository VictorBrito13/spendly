pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::shared::adapters::prices::SqlPriceReader;
use crate::shared::application::ports::portfolio_reader::PortfolioReader;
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

pub fn build_portfolio_reader(
    service: Arc<InvestmentsService>,
    pool: MySqlPool,
) -> Arc<dyn PortfolioReader> {
    Arc::new(adapters::portfolio_reader::InvestmentsPortfolioReader::new(
        service, pool,
    ))
}
