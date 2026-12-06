use rust_decimal::{Decimal, RoundingStrategy};

use crate::shared::domain::money::{Currency, Money};

use super::month::Month;

pub fn round_money(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

pub fn round_pct(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

pub fn mxn(amount: Decimal) -> Money {
    Money::new(amount, Currency::Mxn)
}

/// The per-month aggregates the dashboards-owned transaction reader returns.
/// Contributions are deliberately absent: they come from `PortfolioReader`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthTotals {
    pub month: Month,
    pub income: Money,
    pub real_spending: Money,
    pub non_real_spending: Money,
    pub has_data: bool,
}

impl MonthTotals {
    pub fn empty(month: Month) -> Self {
        Self {
            month,
            income: Money::zero(Currency::Mxn),
            real_spending: Money::zero(Currency::Mxn),
            non_real_spending: Money::zero(Currency::Mxn),
            has_data: false,
        }
    }

    pub fn net_savings(&self) -> Money {
        mxn(self.income.amount - self.real_spending.amount - self.non_real_spending.amount)
    }
}

/// Workbook basis for the cumulative figure until reconciliation lands (m2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetWorthBasis {
    CumulativeNetSavings,
}

impl NetWorthBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CumulativeNetSavings => "cumulative_net_savings",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSummary {
    pub month: Month,
    pub income: Money,
    pub real_spending: Money,
    pub surplus: Money,
    pub savings_rate_pct: Decimal,
    pub non_real_spending: Money,
    pub net_savings: Money,
    pub contributed_to_savings: Money,
    pub cumulative_net_worth: Money,
    pub liquid_balance: Option<Money>,
    pub has_data: bool,
    pub net_worth_basis: NetWorthBasis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSurplus {
    pub month: Month,
    pub surplus: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowSummary {
    pub window: u32,
    pub months_used: u32,
    pub income: Money,
    pub real_spending: Money,
    pub non_real_spending: Money,
    pub contributed_to_savings: Money,
    pub net_savings: Money,
    pub surplus: Money,
    /// Full precision; only display/wire values are rounded.
    pub average_surplus: Money,
    pub average_spending: Money,
    pub average_income: Money,
    pub savings_rate_pct: Decimal,
    pub contribution_rate_pct: Decimal,
    pub positive_months: u32,
    pub positive_months_pct: Decimal,
    pub best_month: Option<MonthSurplus>,
    pub worst_month: Option<MonthSurplus>,
}

impl WindowSummary {
    pub fn empty(window: u32) -> Self {
        Self {
            window,
            months_used: 0,
            income: Money::zero(Currency::Mxn),
            real_spending: Money::zero(Currency::Mxn),
            non_real_spending: Money::zero(Currency::Mxn),
            contributed_to_savings: Money::zero(Currency::Mxn),
            net_savings: Money::zero(Currency::Mxn),
            surplus: Money::zero(Currency::Mxn),
            average_surplus: Money::zero(Currency::Mxn),
            average_spending: Money::zero(Currency::Mxn),
            average_income: Money::zero(Currency::Mxn),
            savings_rate_pct: Decimal::ZERO,
            contribution_rate_pct: Decimal::ZERO,
            positive_months: 0,
            positive_months_pct: Decimal::ZERO,
            best_month: None,
            worst_month: None,
        }
    }
}

/// `surplus / income × 100`, with the workbook's divide-by-zero rule.
pub fn savings_rate_pct(income: Money, surplus: Money) -> Decimal {
    if income.amount.is_zero() {
        Decimal::ZERO
    } else {
        (surplus.amount / income.amount) * Decimal::from(100)
    }
}

/// `contributed / income × 100`, with the same zero-income rule.
pub fn contribution_rate_pct(income: Money, contributed: Money) -> Decimal {
    if income.amount.is_zero() {
        Decimal::ZERO
    } else {
        (contributed.amount / income.amount) * Decimal::from(100)
    }
}

/// F0–F6 for a single month, given the cumulative net savings before it.
pub fn summarize_month(
    totals: MonthTotals,
    prior_cumulative: Money,
    contributed: Money,
) -> MonthSummary {
    let surplus = mxn(totals.income.amount - totals.real_spending.amount);
    let net_savings =
        mxn(totals.income.amount - totals.real_spending.amount - totals.non_real_spending.amount);
    let cumulative_net_worth = mxn(prior_cumulative.amount + net_savings.amount);
    let has_data = totals.has_data || !contributed.amount.is_zero();

    MonthSummary {
        month: totals.month,
        income: mxn(round_money(totals.income.amount)),
        real_spending: mxn(round_money(totals.real_spending.amount)),
        surplus: mxn(round_money(surplus.amount)),
        savings_rate_pct: round_pct(savings_rate_pct(totals.income, surplus)),
        non_real_spending: mxn(round_money(totals.non_real_spending.amount)),
        net_savings: mxn(round_money(net_savings.amount)),
        contributed_to_savings: mxn(round_money(contributed.amount)),
        cumulative_net_worth: mxn(round_money(cumulative_net_worth.amount)),
        liquid_balance: None,
        has_data,
        net_worth_basis: NetWorthBasis::CumulativeNetSavings,
    }
}

/// F8–F13 over the last `window` entries of `months` (the slice must end at the
/// anchor month). Averages divide by the available months, capped at `window`.
pub fn summarize_window(months: &[MonthSummary], window: u32) -> WindowSummary {
    let window = window.max(1);
    let used = usize::try_from(window)
        .map(|size| size.min(months.len()))
        .unwrap_or(months.len());
    if used == 0 {
        return WindowSummary::empty(window);
    }
    let slice = &months[months.len() - used..];
    let months_used = used as u32;
    let divisor = Decimal::from(months_used);

    let mut income = Decimal::ZERO;
    let mut real_spending = Decimal::ZERO;
    let mut non_real_spending = Decimal::ZERO;
    let mut contributed = Decimal::ZERO;
    let mut net_savings = Decimal::ZERO;
    let mut positive_months = 0u32;
    let mut best: Option<MonthSurplus> = None;
    let mut worst: Option<MonthSurplus> = None;

    for summary in slice {
        income += summary.income.amount;
        real_spending += summary.real_spending.amount;
        non_real_spending += summary.non_real_spending.amount;
        contributed += summary.contributed_to_savings.amount;
        net_savings += summary.net_savings.amount;
        if summary.surplus.amount > Decimal::ZERO {
            positive_months += 1;
        }
        let candidate = MonthSurplus {
            month: summary.month,
            surplus: summary.surplus.clone(),
        };
        if best
            .as_ref()
            .is_none_or(|current| candidate.surplus.amount > current.surplus.amount)
        {
            best = Some(candidate.clone());
        }
        if worst
            .as_ref()
            .is_none_or(|current| candidate.surplus.amount < current.surplus.amount)
        {
            worst = Some(candidate);
        }
    }

    let income_money = mxn(income);
    let surplus = mxn(income - real_spending);
    let contributed_money = mxn(contributed);
    let positive_months_pct = Decimal::from(positive_months) / divisor * Decimal::from(100);

    WindowSummary {
        window,
        months_used,
        income: mxn(round_money(income)),
        real_spending: mxn(round_money(real_spending)),
        non_real_spending: mxn(round_money(non_real_spending)),
        contributed_to_savings: mxn(round_money(contributed)),
        net_savings: mxn(round_money(net_savings)),
        surplus: mxn(round_money(surplus.amount)),
        average_surplus: mxn(surplus.amount / divisor),
        average_spending: mxn(real_spending / divisor),
        average_income: mxn(income / divisor),
        savings_rate_pct: savings_rate_pct(income_money.clone(), surplus.clone()),
        contribution_rate_pct: contribution_rate_pct(income_money, contributed_money),
        positive_months,
        positive_months_pct,
        best_month: best,
        worst_month: worst,
    }
}

/// Lifetime totals from the transactions ledger (confirmed, non-deleted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifetimeTotals {
    pub all_income: Money,
    pub salary_income: Money,
    pub real_spending: Money,
    pub non_real_spending: Money,
}

impl LifetimeTotals {
    pub fn empty() -> Self {
        Self {
            all_income: Money::zero(Currency::Mxn),
            salary_income: Money::zero(Currency::Mxn),
            real_spending: Money::zero(Currency::Mxn),
            non_real_spending: Money::zero(Currency::Mxn),
        }
    }

    /// F15: `income − real spending − non-real spending` since the first row.
    pub fn net_savings(&self) -> Money {
        mxn(self.all_income.amount - self.real_spending.amount - self.non_real_spending.amount)
    }
}

/// All-time savings rate with the workbook's salary-basis denominator (F16).
pub fn lifetime_savings_rate_pct(income: Money, net_savings: Money) -> Decimal {
    savings_rate_pct(income, net_savings)
}
