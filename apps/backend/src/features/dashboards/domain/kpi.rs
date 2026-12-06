use rust_decimal::Decimal;
use uuid::Uuid;

use crate::shared::application::ports::portfolio_reader::PortfolioSnapshot;
use crate::shared::domain::money::{Currency, Money};

use super::forecast::MIN_HISTORY_MONTHS;
use super::month::MonthRange;
use super::summary::{
    LifetimeTotals, WindowSummary, lifetime_savings_rate_pct, round_money, round_pct,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KpiUnit {
    MoneyMxn,
    Percent,
    Count,
    Months,
}

impl KpiUnit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MoneyMxn => "money_mxn",
            Self::Percent => "percent",
            Self::Count => "count",
            Self::Months => "months",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KpiUnavailableReason {
    InsufficientHistory,
    NotModeled,
}

impl KpiUnavailableReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InsufficientHistory => "insufficient_history",
            Self::NotModeled => "not_modeled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KpiId {
    PeriodIncome,
    PeriodRealSpending,
    PeriodSurplus,
    PeriodSavingsRate,
    PeriodNonRealSpending,
    PeriodNetSavings,
    CumulativeNetWorth,
    PeriodContribution,
    PeriodContributionRate,
    PeriodFeesPaid,
    AverageSurplus,
    AverageSpending,
    AverageIncome,
    WindowSavingsRate,
    PositiveMonths,
    PositiveMonthsPct,
    BestMonth,
    WorstMonth,
    SpendingByCategory { slug: String },
    MoneyIntoCrypto,
    PortfolioLiquidPct,
    PortfolioVolatilePct,
    EmergencyCoverageMonths,
    TotalIncomeAllTime,
    SalaryIncomeAllTime,
    TotalSavedAllTime,
    SavingsRateAllTime,
    SavingsRateAllTimeAllIncome,
    SpendingByCategoryAllTime { slug: String },
    FeesPaidLifetime,
}

impl KpiId {
    pub fn wire_id(&self) -> String {
        match self {
            Self::PeriodIncome => "period_income".to_string(),
            Self::PeriodRealSpending => "period_real_spending".to_string(),
            Self::PeriodSurplus => "period_surplus".to_string(),
            Self::PeriodSavingsRate => "period_savings_rate".to_string(),
            Self::PeriodNonRealSpending => "period_non_real_spending".to_string(),
            Self::PeriodNetSavings => "period_net_savings".to_string(),
            Self::CumulativeNetWorth => "cumulative_net_worth".to_string(),
            Self::PeriodContribution => "period_contributed_to_savings".to_string(),
            Self::PeriodContributionRate => "period_contribution_rate".to_string(),
            Self::PeriodFeesPaid => "period_fees_paid".to_string(),
            Self::AverageSurplus => "average_surplus".to_string(),
            Self::AverageSpending => "average_spending".to_string(),
            Self::AverageIncome => "average_income".to_string(),
            Self::WindowSavingsRate => "window_savings_rate".to_string(),
            Self::PositiveMonths => "positive_months".to_string(),
            Self::PositiveMonthsPct => "positive_months_pct".to_string(),
            Self::BestMonth => "best_month".to_string(),
            Self::WorstMonth => "worst_month".to_string(),
            Self::SpendingByCategory { slug } => format!("spending_by_category_{slug}"),
            Self::MoneyIntoCrypto => "money_into_crypto".to_string(),
            Self::PortfolioLiquidPct => "portfolio_liquid_pct".to_string(),
            Self::PortfolioVolatilePct => "portfolio_volatile_pct".to_string(),
            Self::EmergencyCoverageMonths => "emergency_coverage_months".to_string(),
            Self::TotalIncomeAllTime => "total_income_all_time".to_string(),
            Self::SalaryIncomeAllTime => "salary_income_all_time".to_string(),
            Self::TotalSavedAllTime => "total_saved_all_time".to_string(),
            Self::SavingsRateAllTime => "savings_rate_all_time".to_string(),
            Self::SavingsRateAllTimeAllIncome => "savings_rate_all_time_all_income".to_string(),
            Self::SpendingByCategoryAllTime { slug } => {
                format!("spending_by_category_{slug}_all_time")
            }
            Self::FeesPaidLifetime => "fees_paid_lifetime".to_string(),
        }
    }

    pub const fn formula_key(&self) -> &'static str {
        match self {
            Self::PeriodIncome => "F0",
            Self::PeriodRealSpending => "F1",
            Self::PeriodSurplus => "F2",
            Self::PeriodSavingsRate => "F3",
            Self::PeriodNonRealSpending => "F4",
            Self::PeriodNetSavings => "F5",
            Self::CumulativeNetWorth => "F6",
            Self::PeriodContribution => "F7",
            Self::PeriodContributionRate => "F11",
            Self::PeriodFeesPaid => "F26",
            Self::AverageSurplus => "F8",
            Self::AverageSpending | Self::AverageIncome => "F9",
            Self::WindowSavingsRate => "F10",
            Self::PositiveMonths | Self::PositiveMonthsPct => "F12",
            Self::BestMonth | Self::WorstMonth => "F13",
            Self::SpendingByCategory { .. } => "F17",
            Self::MoneyIntoCrypto => "F18",
            Self::PortfolioLiquidPct | Self::PortfolioVolatilePct => "F19",
            Self::EmergencyCoverageMonths => "F20",
            Self::TotalIncomeAllTime | Self::SalaryIncomeAllTime => "F14",
            Self::TotalSavedAllTime => "F15",
            Self::SavingsRateAllTime | Self::SavingsRateAllTimeAllIncome => "F16",
            Self::SpendingByCategoryAllTime { .. } => "F17",
            Self::FeesPaidLifetime => "F26",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kpi {
    pub id: KpiId,
    pub value: Option<Decimal>,
    pub unit: KpiUnit,
    pub available: bool,
    pub reason: Option<KpiUnavailableReason>,
    pub formula_key: &'static str,
    pub period: Option<MonthRange>,
}

impl Kpi {
    fn available(id: KpiId, value: Decimal, unit: KpiUnit, period: Option<MonthRange>) -> Self {
        Self {
            formula_key: id.formula_key(),
            id,
            value: Some(value),
            unit,
            available: true,
            reason: None,
            period,
        }
    }

    fn unavailable(
        id: KpiId,
        unit: KpiUnit,
        reason: KpiUnavailableReason,
        period: Option<MonthRange>,
    ) -> Self {
        Self {
            formula_key: id.formula_key(),
            id,
            value: None,
            unit,
            available: false,
            reason: Some(reason),
            period,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySpending {
    pub category_id: Option<Uuid>,
    pub category_name: String,
    pub amount: Money,
}

#[derive(Debug, Clone)]
pub struct KpiInput<'a> {
    pub period: MonthRange,
    pub period_summary: &'a WindowSummary,
    pub cumulative_net_worth: Money,
    pub window_6: &'a WindowSummary,
    pub window_6_period: MonthRange,
    pub window_12: &'a WindowSummary,
    pub window_12_period: MonthRange,
    pub lifetime: &'a LifetimeTotals,
    pub period_category_spending: &'a [CategorySpending],
    pub lifetime_category_spending: &'a [CategorySpending],
    pub portfolio: &'a PortfolioSnapshot,
    pub volatile_invested: Money,
    pub period_fees: Money,
    pub has_any_data: bool,
}

fn slugify(value: &str) -> String {
    let mut slug = String::with_capacity(value.len());
    let mut previous_underscore = false;
    for character in value.chars() {
        let folded = match character {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            other => other,
        };
        if folded.is_ascii_alphanumeric() {
            slug.push(folded.to_ascii_lowercase());
            previous_underscore = false;
        } else if !previous_underscore && !slug.is_empty() {
            slug.push('_');
            previous_underscore = true;
        }
    }
    while slug.ends_with('_') {
        slug.pop();
    }
    if slug.is_empty() {
        "uncategorized".to_string()
    } else {
        slug
    }
}

fn category_kpis(
    spending: &[CategorySpending],
    all_time: bool,
    period: Option<MonthRange>,
) -> Vec<Kpi> {
    spending
        .iter()
        .map(|entry| {
            let slug = slugify(&entry.category_name);
            let id = if all_time {
                KpiId::SpendingByCategoryAllTime { slug }
            } else {
                KpiId::SpendingByCategory { slug }
            };
            Kpi::available(id, entry.amount.amount, KpiUnit::MoneyMxn, period)
        })
        .collect()
}

fn window_kpis(window: &WindowSummary, period: MonthRange) -> Vec<Kpi> {
    let available = window.months_used >= MIN_HISTORY_MONTHS;
    let reason = KpiUnavailableReason::InsufficientHistory;
    let mut kpis = Vec::with_capacity(4);
    let definitions = [
        (
            KpiId::AverageSurplus,
            window.average_surplus.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::AverageSpending,
            window.average_spending.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::AverageIncome,
            window.average_income.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::WindowSavingsRate,
            window.savings_rate_pct,
            KpiUnit::Percent,
        ),
    ];
    for (id, value, unit) in definitions {
        kpis.push(if available {
            Kpi::available(id, value, unit, Some(period))
        } else {
            Kpi::unavailable(id, unit, reason, Some(period))
        });
    }
    kpis
}

/// F0–F26: every workbook KPI plus the new fees indicator.
pub fn build_kpis(input: KpiInput<'_>) -> Vec<Kpi> {
    let mut kpis = Vec::new();
    let period = Some(input.period);
    let period_summary = input.period_summary;

    kpis.push(Kpi::available(
        KpiId::PeriodIncome,
        period_summary.income.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodRealSpending,
        period_summary.real_spending.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodSurplus,
        period_summary.surplus.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodSavingsRate,
        period_summary.savings_rate_pct,
        KpiUnit::Percent,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodNonRealSpending,
        period_summary.non_real_spending.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodNetSavings,
        period_summary.net_savings.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::CumulativeNetWorth,
        input.cumulative_net_worth.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodContribution,
        period_summary.contributed_to_savings.amount,
        KpiUnit::MoneyMxn,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodContributionRate,
        period_summary.contribution_rate_pct,
        KpiUnit::Percent,
        period,
    ));
    kpis.push(Kpi::available(
        KpiId::PeriodFeesPaid,
        input.period_fees.amount,
        KpiUnit::MoneyMxn,
        period,
    ));

    kpis.extend(window_kpis(input.window_6, input.window_6_period));
    kpis.extend(window_kpis(input.window_12, input.window_12_period));

    let window12_available = input.window_12.months_used >= MIN_HISTORY_MONTHS;
    let window12_reason = KpiUnavailableReason::InsufficientHistory;
    let positive_unit = KpiUnit::Count;
    kpis.push(if window12_available {
        Kpi::available(
            KpiId::PositiveMonths,
            Decimal::from(input.window_12.positive_months),
            positive_unit,
            Some(input.window_12_period),
        )
    } else {
        Kpi::unavailable(
            KpiId::PositiveMonths,
            positive_unit,
            window12_reason,
            Some(input.window_12_period),
        )
    });
    kpis.push(if window12_available {
        Kpi::available(
            KpiId::PositiveMonthsPct,
            input.window_12.positive_months_pct,
            KpiUnit::Percent,
            Some(input.window_12_period),
        )
    } else {
        Kpi::unavailable(
            KpiId::PositiveMonthsPct,
            KpiUnit::Percent,
            window12_reason,
            Some(input.window_12_period),
        )
    });

    if let Some(best) = input.window_12.best_month.as_ref() {
        let value = if window12_available {
            Kpi::available(
                KpiId::BestMonth,
                best.surplus.amount,
                KpiUnit::MoneyMxn,
                Some(MonthRange::single(best.month)),
            )
        } else {
            Kpi::unavailable(
                KpiId::BestMonth,
                KpiUnit::MoneyMxn,
                window12_reason,
                Some(MonthRange::single(best.month)),
            )
        };
        kpis.push(value);
    }
    if let Some(worst) = input.window_12.worst_month.as_ref() {
        let value = if window12_available {
            Kpi::available(
                KpiId::WorstMonth,
                worst.surplus.amount,
                KpiUnit::MoneyMxn,
                Some(MonthRange::single(worst.month)),
            )
        } else {
            Kpi::unavailable(
                KpiId::WorstMonth,
                KpiUnit::MoneyMxn,
                window12_reason,
                Some(MonthRange::single(worst.month)),
            )
        };
        kpis.push(value);
    }

    kpis.push(Kpi::available(
        KpiId::MoneyIntoCrypto,
        input.volatile_invested.amount,
        KpiUnit::MoneyMxn,
        period,
    ));

    let total_value = input.portfolio.total_value_mxn;
    let liquid_pct = if total_value.is_zero() {
        Decimal::ZERO
    } else {
        input.portfolio.liquid_value_mxn / total_value * Decimal::from(100)
    };
    let volatile_pct = if total_value.is_zero() {
        Decimal::ZERO
    } else {
        input.portfolio.volatile_value_mxn / total_value * Decimal::from(100)
    };
    kpis.push(Kpi::available(
        KpiId::PortfolioLiquidPct,
        liquid_pct,
        KpiUnit::Percent,
        None,
    ));
    kpis.push(Kpi::available(
        KpiId::PortfolioVolatilePct,
        volatile_pct,
        KpiUnit::Percent,
        None,
    ));

    kpis.push(Kpi::unavailable(
        KpiId::EmergencyCoverageMonths,
        KpiUnit::Months,
        KpiUnavailableReason::NotModeled,
        None,
    ));

    let lifetime_available = input.has_any_data;
    let lifetime_reason = KpiUnavailableReason::InsufficientHistory;
    let net_saved = input.lifetime.net_savings();
    let lifetime_values = [
        (
            KpiId::TotalIncomeAllTime,
            input.lifetime.all_income.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::SalaryIncomeAllTime,
            input.lifetime.salary_income.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::TotalSavedAllTime,
            net_saved.amount,
            KpiUnit::MoneyMxn,
        ),
        (
            KpiId::SavingsRateAllTime,
            lifetime_savings_rate_pct(input.lifetime.salary_income.clone(), net_saved.clone()),
            KpiUnit::Percent,
        ),
        (
            KpiId::SavingsRateAllTimeAllIncome,
            lifetime_savings_rate_pct(input.lifetime.all_income.clone(), net_saved),
            KpiUnit::Percent,
        ),
    ];
    for (id, value, unit) in lifetime_values {
        kpis.push(if lifetime_available {
            Kpi::available(id, value, unit, None)
        } else {
            Kpi::unavailable(id, unit, lifetime_reason, None)
        });
    }

    kpis.extend(category_kpis(input.period_category_spending, false, period));
    kpis.extend(category_kpis(input.lifetime_category_spending, true, None));

    kpis.push(Kpi::available(
        KpiId::FeesPaidLifetime,
        input.portfolio.fees_mxn_total,
        KpiUnit::MoneyMxn,
        None,
    ));

    kpis
}

/// Round a KPI value for the wire (money/percent 2 dp, counts unchanged).
pub fn rounded_kpi_value(kpi: &Kpi) -> Option<Decimal> {
    kpi.value.map(|value| match kpi.unit {
        KpiUnit::MoneyMxn | KpiUnit::Percent => round_pct(value),
        KpiUnit::Count | KpiUnit::Months => value,
    })
}

pub fn money_mxn(value: Decimal) -> Money {
    Money::new(round_money(value), Currency::Mxn)
}
