use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::features::dashboards::application::{DashboardView, ForecastParamsView, SavingsReport};
use crate::features::dashboards::domain::{
    DashboardsError, ForecastParams, ForecastResult, Kpi, KpiUnit, Month, MonthRange, MonthSummary,
    NetWorthBasis, ScenarioProjection, WindowSummary, round_money, round_pct,
};
use crate::shared::application::ports::portfolio_reader::PortfolioSnapshot;
use crate::shared::domain::money::Currency;

fn money(value: Decimal) -> String {
    format!("{:.2}", round_money(value))
}

fn percent(value: Decimal) -> String {
    format!("{:.2}", round_pct(value))
}

/// Fraction rates (haircut, annual rates) with up to 8 dp and at least 2.
fn fraction(value: Decimal) -> String {
    let text = format!("{value:.8}");
    let mut parts = text.split('.');
    let integer = parts.next().unwrap_or("0");
    let mut decimals = parts
        .next()
        .unwrap_or("0")
        .trim_end_matches('0')
        .to_string();
    while decimals.len() < 2 {
        decimals.push('0');
    }
    format!("{integer}.{decimals}")
}

fn decimal_string(value: Decimal, unit: KpiUnit) -> String {
    match unit {
        KpiUnit::MoneyMxn => money(value),
        KpiUnit::Percent => percent(value),
        KpiUnit::Count => value.normalize().to_string(),
        KpiUnit::Months => format!("{:.2}", value),
    }
}

pub fn parse_month(field: &str, raw: &str) -> Result<Month, DashboardsError> {
    Month::parse(raw)
        .map_err(|_| DashboardsError::InvalidPeriod(format!("{field} must use YYYY-MM")))
}

pub fn optional_month(field: &str, raw: Option<&str>) -> Result<Option<Month>, DashboardsError> {
    raw.map(|value| parse_month(field, value)).transpose()
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DashboardQuery {
    #[serde(default)]
    pub month: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PeriodQuery {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastQuery {
    #[serde(default)]
    pub months: Option<String>,
    #[serde(default)]
    pub as_of: Option<String>,
}

impl ForecastQuery {
    pub fn months(&self) -> Result<u32, DashboardsError> {
        match self.months.as_deref() {
            None => Ok(12),
            Some(raw) => raw.parse::<u32>().map_err(|_| {
                DashboardsError::InvalidPeriod("months must be an integer".to_string())
            }),
        }
    }

    pub fn as_of(&self) -> Result<Option<Month>, DashboardsError> {
        optional_month("as_of", self.as_of.as_deref())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastParamsRequest {
    pub planned_monthly_savings: String,
    pub conservative_haircut: String,
    pub annual_change_volatiles: String,
    pub annual_yield_stables: String,
}

fn parse_param_decimal(field: &str, raw: &str) -> Result<Decimal, DashboardsError> {
    raw.trim().parse::<Decimal>().map_err(|_| {
        DashboardsError::InvalidForecastParams(format!("{field} must be a decimal string"))
    })
}

impl ForecastParamsRequest {
    pub fn into_params(self) -> Result<ForecastParams, DashboardsError> {
        let params = ForecastParams {
            planned_monthly_savings: crate::shared::domain::money::Money::new(
                parse_param_decimal("planned_monthly_savings", &self.planned_monthly_savings)?,
                Currency::Mxn,
            ),
            conservative_haircut: parse_param_decimal(
                "conservative_haircut",
                &self.conservative_haircut,
            )?,
            annual_change_volatiles: parse_param_decimal(
                "annual_change_volatiles",
                &self.annual_change_volatiles,
            )?,
            annual_yield_stables: parse_param_decimal(
                "annual_yield_stables",
                &self.annual_yield_stables,
            )?,
        };
        params.validate()?;
        Ok(params)
    }
}

#[derive(Debug, Serialize)]
pub struct MonthRangeResponse {
    pub from: String,
    pub to: String,
}

impl From<MonthRange> for MonthRangeResponse {
    fn from(range: MonthRange) -> Self {
        Self {
            from: range.from().to_string(),
            to: range.to().to_string(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PortfolioBriefResponse {
    pub total_value_mxn: String,
    pub net_invested_mxn: String,
    pub pnl_mxn: String,
    pub realized_pnl_mxn: String,
    pub unrealized_pnl_mxn: String,
    pub fees_usd_total: String,
    pub fees_mxn_total: String,
    pub return_pct: Option<String>,
    pub liquid_value_mxn: String,
    pub volatile_value_mxn: String,
    pub liquid_pct: String,
    pub volatile_pct: String,
    pub priced_at: Option<NaiveDate>,
    pub stale_prices: Vec<Uuid>,
    pub unpriced_assets: Vec<Uuid>,
}

impl PortfolioBriefResponse {
    pub fn from_snapshot(snapshot: &PortfolioSnapshot) -> Self {
        let total = snapshot.total_value_mxn;
        let liquid_pct = if total.is_zero() {
            Decimal::ZERO
        } else {
            snapshot.liquid_value_mxn / total * Decimal::from(100)
        };
        let volatile_pct = if total.is_zero() {
            Decimal::ZERO
        } else {
            snapshot.volatile_value_mxn / total * Decimal::from(100)
        };
        Self {
            total_value_mxn: money(snapshot.total_value_mxn),
            net_invested_mxn: money(snapshot.net_invested_mxn),
            pnl_mxn: money(snapshot.realized_pnl_mxn + snapshot.unrealized_pnl_mxn),
            realized_pnl_mxn: money(snapshot.realized_pnl_mxn),
            unrealized_pnl_mxn: money(snapshot.unrealized_pnl_mxn),
            fees_usd_total: money(snapshot.fees_usd_total),
            fees_mxn_total: money(snapshot.fees_mxn_total),
            return_pct: snapshot.return_pct.map(percent),
            liquid_value_mxn: money(snapshot.liquid_value_mxn),
            volatile_value_mxn: money(snapshot.volatile_value_mxn),
            liquid_pct: percent(liquid_pct),
            volatile_pct: percent(volatile_pct),
            priced_at: snapshot.priced_at,
            stale_prices: snapshot.stale_prices.clone(),
            unpriced_assets: snapshot.unpriced_assets.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MonthlySummaryResponse {
    pub month: String,
    pub has_data: bool,
    pub income: String,
    pub real_spending: String,
    pub surplus: String,
    pub savings_rate_pct: String,
    pub non_real_spending: String,
    pub net_savings: String,
    pub contributed_to_savings: String,
    pub cumulative_net_worth: String,
    pub net_worth_basis: String,
    pub liquid_balance: Option<String>,
    pub portfolio: Option<PortfolioBriefResponse>,
}

impl MonthlySummaryResponse {
    pub fn from_summary(summary: &MonthSummary, portfolio: Option<&PortfolioSnapshot>) -> Self {
        Self {
            month: summary.month.to_string(),
            has_data: summary.has_data,
            income: money(summary.income.amount),
            real_spending: money(summary.real_spending.amount),
            surplus: money(summary.surplus.amount),
            savings_rate_pct: percent(summary.savings_rate_pct),
            non_real_spending: money(summary.non_real_spending.amount),
            net_savings: money(summary.net_savings.amount),
            contributed_to_savings: money(summary.contributed_to_savings.amount),
            cumulative_net_worth: money(summary.cumulative_net_worth.amount),
            net_worth_basis: NetWorthBasis::as_str(summary.net_worth_basis).to_string(),
            liquid_balance: summary
                .liquid_balance
                .as_ref()
                .map(|balance| money(balance.amount)),
            portfolio: portfolio.map(PortfolioBriefResponse::from_snapshot),
        }
    }
}

impl From<DashboardView> for MonthlySummaryResponse {
    fn from(view: DashboardView) -> Self {
        let mut response = Self::from_summary(&view.summary, Some(&view.portfolio));
        response.liquid_balance = view
            .liquid_balance
            .as_ref()
            .map(|balance| money(balance.amount));
        response
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MonthSurplusResponse {
    pub month: String,
    pub surplus: String,
}

#[derive(Debug, Serialize)]
pub struct WindowSummaryResponse {
    pub window: u32,
    pub months_used: u32,
    pub income: String,
    pub real_spending: String,
    pub non_real_spending: String,
    pub surplus: String,
    pub contributed_to_savings: String,
    pub net_savings: String,
    pub average_surplus: String,
    pub average_spending: String,
    pub average_income: String,
    pub savings_rate_pct: String,
    pub contribution_rate_pct: String,
    pub positive_months: u32,
    pub positive_months_pct: String,
    pub best_month: Option<MonthSurplusResponse>,
    pub worst_month: Option<MonthSurplusResponse>,
}

impl From<&WindowSummary> for WindowSummaryResponse {
    fn from(window: &WindowSummary) -> Self {
        Self {
            window: window.window,
            months_used: window.months_used,
            income: money(window.income.amount),
            real_spending: money(window.real_spending.amount),
            non_real_spending: money(window.non_real_spending.amount),
            surplus: money(window.surplus.amount),
            contributed_to_savings: money(window.contributed_to_savings.amount),
            net_savings: money(window.net_savings.amount),
            average_surplus: money(window.average_surplus.amount),
            average_spending: money(window.average_spending.amount),
            average_income: money(window.average_income.amount),
            savings_rate_pct: percent(window.savings_rate_pct),
            contribution_rate_pct: percent(window.contribution_rate_pct),
            positive_months: window.positive_months,
            positive_months_pct: percent(window.positive_months_pct),
            best_month: window.best_month.as_ref().map(|best| MonthSurplusResponse {
                month: best.month.to_string(),
                surplus: money(best.surplus.amount),
            }),
            worst_month: window
                .worst_month
                .as_ref()
                .map(|worst| MonthSurplusResponse {
                    month: worst.month.to_string(),
                    surplus: money(worst.surplus.amount),
                }),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct SavingsSummaryResponse {
    pub last_6_months: WindowSummaryResponse,
    pub last_12_months: WindowSummaryResponse,
    pub positive_months: u32,
    pub positive_months_pct: String,
    pub best_month: Option<MonthSurplusResponse>,
    pub worst_month: Option<MonthSurplusResponse>,
}

#[derive(Debug, Serialize)]
pub struct SavingsResponse {
    pub from: String,
    pub to: String,
    pub months: Vec<MonthlySummaryResponse>,
    pub summary: SavingsSummaryResponse,
}

impl From<SavingsReport> for SavingsResponse {
    fn from(report: SavingsReport) -> Self {
        let last_12 = WindowSummaryResponse::from(&report.last_12_months);
        Self {
            from: report.from.to_string(),
            to: report.to.to_string(),
            months: report
                .months
                .iter()
                .map(|summary| MonthlySummaryResponse::from_summary(summary, None))
                .collect(),
            summary: SavingsSummaryResponse {
                last_6_months: WindowSummaryResponse::from(&report.last_6_months),
                positive_months: last_12.positive_months,
                positive_months_pct: last_12.positive_months_pct.clone(),
                best_month: last_12.best_month.clone(),
                worst_month: last_12.worst_month.clone(),
                last_12_months: last_12,
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct KpiResponse {
    pub id: String,
    pub value: Option<String>,
    pub unit: String,
    pub available: bool,
    pub reason: Option<String>,
    pub formula_key: String,
    pub period: Option<MonthRangeResponse>,
}

impl From<Kpi> for KpiResponse {
    fn from(kpi: Kpi) -> Self {
        let value = kpi.value.map(|value| decimal_string(value, kpi.unit));
        Self {
            id: kpi.id.wire_id(),
            value,
            unit: kpi.unit.as_str().to_string(),
            available: kpi.available,
            reason: kpi.reason.map(|reason| reason.as_str().to_string()),
            formula_key: kpi.formula_key.to_string(),
            period: kpi.period.map(MonthRangeResponse::from),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ForecastParamsResponse {
    pub planned_monthly_savings: String,
    pub conservative_haircut: String,
    pub annual_change_volatiles: String,
    pub annual_yield_stables: String,
    pub is_default: bool,
    pub updated_at: Option<DateTime<Utc>>,
}

impl From<ForecastParamsView> for ForecastParamsResponse {
    fn from(view: ForecastParamsView) -> Self {
        Self {
            planned_monthly_savings: money(view.params.planned_monthly_savings.amount),
            conservative_haircut: fraction(view.params.conservative_haircut),
            annual_change_volatiles: fraction(view.params.annual_change_volatiles),
            annual_yield_stables: fraction(view.params.annual_yield_stables),
            is_default: view.is_default,
            updated_at: view.updated_at,
        }
    }
}

impl From<&ForecastParams> for ForecastParamsResponse {
    fn from(params: &ForecastParams) -> Self {
        Self {
            planned_monthly_savings: money(params.planned_monthly_savings.amount),
            conservative_haircut: fraction(params.conservative_haircut),
            annual_change_volatiles: fraction(params.annual_change_volatiles),
            annual_yield_stables: fraction(params.annual_yield_stables),
            is_default: false,
            updated_at: None,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ForecastPointResponse {
    pub month: String,
    pub index: u32,
    pub cumulative_savings: String,
    pub net_worth: String,
}

#[derive(Debug, Serialize)]
pub struct ForecastSummaryResponse {
    pub months: u32,
    pub cumulative_savings: String,
    pub net_worth: String,
}

#[derive(Debug, Serialize)]
pub struct ScenarioProjectionResponse {
    pub scenario: String,
    pub monthly_savings: String,
    pub available: bool,
    pub months_used: u32,
    pub points: Vec<ForecastPointResponse>,
    pub summary_6m: ForecastSummaryResponse,
    pub summary_12m: ForecastSummaryResponse,
}

impl From<ScenarioProjection> for ScenarioProjectionResponse {
    fn from(projection: ScenarioProjection) -> Self {
        Self {
            scenario: projection.scenario.as_str().to_string(),
            monthly_savings: money(projection.monthly_savings.amount),
            available: projection.available,
            months_used: projection.months_used,
            points: projection
                .points
                .into_iter()
                .map(|point| ForecastPointResponse {
                    month: point.month.to_string(),
                    index: point.index,
                    cumulative_savings: money(point.cumulative_savings.amount),
                    net_worth: money(point.net_worth.amount),
                })
                .collect(),
            summary_6m: ForecastSummaryResponse {
                months: projection.summary_6m.months,
                cumulative_savings: money(projection.summary_6m.cumulative_savings.amount),
                net_worth: money(projection.summary_6m.net_worth.amount),
            },
            summary_12m: ForecastSummaryResponse {
                months: projection.summary_12m.months,
                cumulative_savings: money(projection.summary_12m.cumulative_savings.amount),
                net_worth: money(projection.summary_12m.net_worth.amount),
            },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ForecastResponse {
    pub as_of: String,
    pub start_month: String,
    pub months: u32,
    pub params: ForecastParamsResponse,
    pub insufficient_history: bool,
    pub cumulative_net_worth_base: String,
    pub volatile_value: String,
    pub stable_value: String,
    pub stable_negative: bool,
    pub scenarios: Vec<ScenarioProjectionResponse>,
}

impl From<ForecastResult> for ForecastResponse {
    fn from(result: ForecastResult) -> Self {
        Self {
            as_of: result.as_of.to_string(),
            start_month: result.start_month.to_string(),
            months: result.months,
            params: ForecastParamsResponse::from(&result.params),
            insufficient_history: result.insufficient_history,
            cumulative_net_worth_base: money(result.cumulative_net_worth_base.amount),
            volatile_value: money(result.volatile_value.amount),
            stable_value: money(result.stable_value.amount),
            stable_negative: result.stable_negative,
            scenarios: result
                .scenarios
                .into_iter()
                .map(ScenarioProjectionResponse::from)
                .collect(),
        }
    }
}
