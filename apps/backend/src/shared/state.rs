use std::sync::Arc;

use sqlx::MySqlPool;

use crate::features::auth::application::AuthService;
use crate::features::capture::application::CaptureService;
use crate::features::catalogs::application::CatalogService;
use crate::features::companion::application::CompanionService;
use crate::features::dashboards::application::DashboardsService;
use crate::features::goals::application::GoalService;
use crate::features::imports::application::ImportService;
use crate::features::investments::application::InvestmentsService;
use crate::features::prices::application::PricesService;
use crate::features::transactions::application::TransactionService;
use crate::shared::rate_limit::RateLimiter;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub auth: Arc<AuthService>,
    pub catalogs: Arc<CatalogService>,
    pub capture: Arc<CaptureService>,
    pub companion: Arc<CompanionService>,
    pub transactions: Arc<TransactionService>,
    pub investments: Arc<InvestmentsService>,
    pub prices: Arc<PricesService>,
    pub dashboards: Arc<DashboardsService>,
    pub goals: Arc<GoalService>,
    pub imports: Arc<ImportService>,
    pub cookie_secure: bool,
    pub rate_limiter: Arc<RateLimiter>,
}
