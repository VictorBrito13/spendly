pub mod adapters;
pub mod application;
pub mod domain;

use std::sync::Arc;

use sqlx::MySqlPool;

use crate::shared::application::ports::portfolio_reader::PortfolioReader;
use adapters::persistence::{MySqlForecastParamsRepository, SqlTransactionTotalsReader};
use application::{Clock, DashboardsService, SystemClock};

/// Builds the dashboards service. The merge agent injects the investments-backed
/// `PortfolioReader`; everything else is owned by this feature.
pub fn build(pool: MySqlPool, portfolio: Arc<dyn PortfolioReader>) -> Arc<DashboardsService> {
    build_with_clock(pool, portfolio, Arc::new(SystemClock))
}

pub fn build_with_clock(
    pool: MySqlPool,
    portfolio: Arc<dyn PortfolioReader>,
    clock: Arc<dyn Clock>,
) -> Arc<DashboardsService> {
    Arc::new(DashboardsService::new(
        Arc::new(SqlTransactionTotalsReader::new(pool.clone())),
        portfolio,
        Arc::new(MySqlForecastParamsRepository::new(pool)),
        clock,
    ))
}
