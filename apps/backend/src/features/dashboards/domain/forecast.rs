use rust_decimal::Decimal;

use crate::shared::domain::money::{Currency, Money};

use super::error::DashboardsError;
use super::month::Month;
use super::summary::{WindowSummary, mxn, round_money};

pub const MIN_HISTORY_MONTHS: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastParams {
    pub planned_monthly_savings: Money,
    pub conservative_haircut: Decimal,
    pub annual_change_volatiles: Decimal,
    pub annual_yield_stables: Decimal,
}

impl Default for ForecastParams {
    fn default() -> Self {
        Self {
            planned_monthly_savings: Money::zero(Currency::Mxn),
            conservative_haircut: Decimal::new(10, 2),
            annual_change_volatiles: Decimal::ZERO,
            annual_yield_stables: Decimal::ZERO,
        }
    }
}

impl ForecastParams {
    pub fn validate(&self) -> Result<(), DashboardsError> {
        if self.planned_monthly_savings.currency != Currency::Mxn {
            return Err(DashboardsError::InvalidForecastParams(
                "planned_monthly_savings must be MXN".to_string(),
            ));
        }
        if self.planned_monthly_savings.amount < Decimal::ZERO {
            return Err(DashboardsError::InvalidForecastParams(
                "planned_monthly_savings must be >= 0".to_string(),
            ));
        }
        if self.planned_monthly_savings.amount.scale() > 2 {
            return Err(DashboardsError::InvalidForecastParams(
                "planned_monthly_savings supports at most 2 decimal places".to_string(),
            ));
        }
        if !(Decimal::ZERO..=Decimal::ONE).contains(&self.conservative_haircut) {
            return Err(DashboardsError::InvalidForecastParams(
                "conservative_haircut must be between 0 and 1".to_string(),
            ));
        }
        if self.conservative_haircut.scale() > 8 {
            return Err(DashboardsError::InvalidForecastParams(
                "conservative_haircut supports at most 8 decimal places".to_string(),
            ));
        }
        let minus_one = Decimal::NEGATIVE_ONE;
        if !(minus_one..=Decimal::ONE).contains(&self.annual_change_volatiles) {
            return Err(DashboardsError::InvalidForecastParams(
                "annual_change_volatiles must be between -1 and 1".to_string(),
            ));
        }
        if self.annual_change_volatiles.scale() > 8 {
            return Err(DashboardsError::InvalidForecastParams(
                "annual_change_volatiles supports at most 8 decimal places".to_string(),
            ));
        }
        if !(minus_one..=Decimal::ONE).contains(&self.annual_yield_stables) {
            return Err(DashboardsError::InvalidForecastParams(
                "annual_yield_stables must be between -1 and 1".to_string(),
            ));
        }
        if self.annual_yield_stables.scale() > 8 {
            return Err(DashboardsError::InvalidForecastParams(
                "annual_yield_stables supports at most 8 decimal places".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForecastScenario {
    Plan,
    Historical,
    Conservative,
}

impl ForecastScenario {
    pub const fn all() -> [Self; 3] {
        [Self::Plan, Self::Historical, Self::Conservative]
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Historical => "historical",
            Self::Conservative => "conservative",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "plan" => Some(Self::Plan),
            "historical" => Some(Self::Historical),
            "conservative" => Some(Self::Conservative),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioValue {
    pub monthly_savings: Money,
    pub available: bool,
    pub months_used: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastBase {
    /// Cumulative net savings through `as_of` (workbook net-worth basis).
    pub cumulative_net_worth: Money,
    pub volatile_value: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastPoint {
    pub month: Month,
    pub index: u32,
    pub cumulative_savings: Money,
    pub net_worth: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastSummary {
    pub months: u32,
    pub cumulative_savings: Money,
    pub net_worth: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioProjection {
    pub scenario: ForecastScenario,
    pub monthly_savings: Money,
    pub available: bool,
    pub months_used: u32,
    pub points: Vec<ForecastPoint>,
    pub summary_6m: ForecastSummary,
    pub summary_12m: ForecastSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForecastResult {
    pub as_of: Month,
    pub start_month: Month,
    pub months: u32,
    pub params: ForecastParams,
    pub scenarios: Vec<ScenarioProjection>,
    pub insufficient_history: bool,
    pub cumulative_net_worth_base: Money,
    pub volatile_value: Money,
    pub stable_value: Money,
    pub stable_negative: bool,
}

/// F22: average surplus of the last 6 complete months (full precision).
pub fn historical_monthly_savings(window: &WindowSummary) -> ScenarioValue {
    ScenarioValue {
        monthly_savings: window.average_surplus.clone(),
        available: window.months_used >= MIN_HISTORY_MONTHS,
        months_used: window.months_used,
    }
}

/// F23: 12-month average surplus × `(1 − haircut)` (full precision).
pub fn conservative_monthly_savings(window: &WindowSummary, haircut: Decimal) -> ScenarioValue {
    let monthly = mxn(window.average_surplus.amount * (Decimal::ONE - haircut));
    ScenarioValue {
        monthly_savings: monthly,
        available: window.months_used >= MIN_HISTORY_MONTHS,
        months_used: window.months_used,
    }
}

fn monthly_savings_for(
    scenario: ForecastScenario,
    params: &ForecastParams,
    historical: &ScenarioValue,
    conservative: &ScenarioValue,
) -> (Money, bool, u32) {
    match scenario {
        ForecastScenario::Plan => (params.planned_monthly_savings.clone(), true, 0),
        ForecastScenario::Historical => (
            historical.monthly_savings.clone(),
            historical.available,
            historical.months_used,
        ),
        ForecastScenario::Conservative => (
            conservative.monthly_savings.clone(),
            conservative.available,
            conservative.months_used,
        ),
    }
}

fn project_at(
    n: u32,
    monthly_savings: &Money,
    base: &ForecastBase,
    growth_per_year: Decimal,
) -> (Money, Money) {
    let months = Decimal::from(n);
    let cumulative = monthly_savings.amount * months;
    let growth = growth_per_year * months / Decimal::from(12);
    let net_worth = base.cumulative_net_worth.amount + cumulative + growth;
    (mxn(round_money(cumulative)), mxn(round_money(net_worth)))
}

/// F21–F25: the workbook's simple pro-rated growth formula (no monthly compounding).
pub fn compute_forecast(
    base: &ForecastBase,
    params: &ForecastParams,
    historical: ScenarioValue,
    conservative: ScenarioValue,
    scenarios: &[ForecastScenario],
    months: u32,
    as_of: Month,
) -> Result<ForecastResult, DashboardsError> {
    if !(1..=12).contains(&months) {
        return Err(DashboardsError::InvalidPeriod(
            "months must be between 1 and 12".to_string(),
        ));
    }

    let stable_value = mxn(base.cumulative_net_worth.amount - base.volatile_value.amount);
    let stable_negative = stable_value.amount < Decimal::ZERO;
    let growth_per_year = base.volatile_value.amount * params.annual_change_volatiles
        + stable_value.amount * params.annual_yield_stables;

    let mut projections = Vec::with_capacity(scenarios.len());
    for scenario in scenarios {
        let (monthly_savings, available, months_used) =
            monthly_savings_for(*scenario, params, &historical, &conservative);

        let mut points = Vec::with_capacity(months as usize);
        for index in 1..=months {
            let month = as_of.next().advance(i64::from(index) - 1);
            let (cumulative_savings, net_worth) =
                project_at(index, &monthly_savings, base, growth_per_year);
            points.push(ForecastPoint {
                month,
                index,
                cumulative_savings,
                net_worth,
            });
        }

        let (summary_6_cumulative, summary_6_net_worth) =
            project_at(6, &monthly_savings, base, growth_per_year);
        let (summary_12_cumulative, summary_12_net_worth) =
            project_at(12, &monthly_savings, base, growth_per_year);

        projections.push(ScenarioProjection {
            scenario: *scenario,
            monthly_savings: mxn(round_money(monthly_savings.amount)),
            available,
            months_used,
            points,
            summary_6m: ForecastSummary {
                months: 6,
                cumulative_savings: summary_6_cumulative,
                net_worth: summary_6_net_worth,
            },
            summary_12m: ForecastSummary {
                months: 12,
                cumulative_savings: summary_12_cumulative,
                net_worth: summary_12_net_worth,
            },
        });
    }

    Ok(ForecastResult {
        as_of,
        start_month: as_of.next(),
        months,
        params: params.clone(),
        scenarios: projections,
        insufficient_history: !historical.available || !conservative.available,
        cumulative_net_worth_base: mxn(round_money(base.cumulative_net_worth.amount)),
        volatile_value: mxn(round_money(base.volatile_value.amount)),
        stable_value: mxn(round_money(stable_value.amount)),
        stable_negative,
    })
}
