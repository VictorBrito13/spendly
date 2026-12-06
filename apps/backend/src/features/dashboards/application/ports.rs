use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::features::dashboards::domain::{
    CategorySpending, DashboardsError, ForecastParams, LifetimeTotals, Month, MonthTotals,
};

/// Injectable clock so ranges/forecast defaults are deterministic in tests.
pub trait Clock: Send + Sync {
    fn today(&self) -> NaiveDate;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> NaiveDate {
        chrono::Local::now().date_naive()
    }
}

/// Dashboard-owned read port over the transactions ledger. It never imports the
/// transactions feature; the adapter reproduces the m1.3 classification predicate
/// with read-only, owner-scoped SQL.
#[async_trait]
pub trait TransactionTotalsReader: Send + Sync {
    async fn monthly_totals(
        &self,
        owner_id: Uuid,
        from: Month,
        to: Month,
    ) -> Result<Vec<MonthTotals>, DashboardsError>;

    async fn spending_by_category(
        &self,
        owner_id: Uuid,
        from: Month,
        to: Month,
    ) -> Result<Vec<CategorySpending>, DashboardsError>;

    async fn lifetime_totals(
        &self,
        owner_id: Uuid,
        until: Month,
    ) -> Result<LifetimeTotals, DashboardsError>;

    async fn first_transaction_date(
        &self,
        owner_id: Uuid,
    ) -> Result<Option<NaiveDate>, DashboardsError>;

    async fn has_any_data(&self, owner_id: Uuid) -> Result<bool, DashboardsError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredForecastParams {
    pub params: ForecastParams,
    pub updated_at: DateTime<Utc>,
}

#[async_trait]
pub trait ForecastParamsRepository: Send + Sync {
    async fn find_by_owner(
        &self,
        owner_id: Uuid,
    ) -> Result<Option<StoredForecastParams>, DashboardsError>;

    async fn upsert(
        &self,
        owner_id: Uuid,
        params: &ForecastParams,
    ) -> Result<StoredForecastParams, DashboardsError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastParamsView {
    pub params: ForecastParams,
    pub is_default: bool,
    pub updated_at: Option<DateTime<Utc>>,
}
