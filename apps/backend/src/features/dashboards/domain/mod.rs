pub mod error;
pub mod forecast;
pub mod kpi;
pub mod month;
pub mod summary;

pub use error::DashboardsError;
pub use forecast::{
    ForecastBase, ForecastParams, ForecastPoint, ForecastResult, ForecastScenario, ForecastSummary,
    MIN_HISTORY_MONTHS, ScenarioProjection, ScenarioValue, compute_forecast,
    conservative_monthly_savings, historical_monthly_savings,
};
pub use kpi::{
    CategorySpending, Kpi, KpiId, KpiInput, KpiUnavailableReason, KpiUnit, build_kpis,
    rounded_kpi_value,
};
pub use month::{MAX_RANGE_MONTHS, Month, MonthRange};
pub use summary::{
    LifetimeTotals, MonthSummary, MonthSurplus, MonthTotals, NetWorthBasis, WindowSummary,
    contribution_rate_pct, lifetime_savings_rate_pct, mxn, round_money, round_pct,
    savings_rate_pct, summarize_month, summarize_window,
};
