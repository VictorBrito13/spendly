use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::shared::application::ports::portfolio_reader::{
    PortfolioReader, PortfolioReaderError, PortfolioSnapshot,
};
use crate::shared::domain::money::{Currency, Money};
use crate::shared::request_id;

use super::ports::{
    Clock, ForecastParamsRepository, ForecastParamsView, StoredForecastParams,
    TransactionTotalsReader,
};
use crate::features::dashboards::domain::{
    DashboardsError, ForecastBase, ForecastParams, ForecastResult, ForecastScenario, Kpi, KpiInput,
    Month, MonthRange, MonthSummary, MonthTotals, WindowSummary, build_kpis, compute_forecast,
    conservative_monthly_savings, historical_monthly_savings, mxn, summarize_month,
    summarize_window,
};

#[derive(Debug, Clone)]
pub struct DashboardView {
    pub summary: MonthSummary,
    pub portfolio: PortfolioSnapshot,
    pub liquid_balance: Option<Money>,
}

#[derive(Debug, Clone)]
pub struct SavingsReport {
    pub from: Month,
    pub to: Month,
    pub months: Vec<MonthSummary>,
    pub last_6_months: WindowSummary,
    pub last_12_months: WindowSummary,
}

pub struct DashboardsService {
    transactions: Arc<dyn TransactionTotalsReader>,
    portfolio: Arc<dyn PortfolioReader>,
    params: Arc<dyn ForecastParamsRepository>,
    clock: Arc<dyn Clock>,
}

impl DashboardsService {
    pub fn new(
        transactions: Arc<dyn TransactionTotalsReader>,
        portfolio: Arc<dyn PortfolioReader>,
        params: Arc<dyn ForecastParamsRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            transactions,
            portfolio,
            params,
            clock,
        }
    }

    pub fn current_month(&self) -> Month {
        Month::from_date(self.clock.today())
    }

    pub fn last_complete_month(&self) -> Month {
        Month::last_complete(self.clock.today())
    }

    /// Default report window: the last 12 complete months.
    pub fn default_period(&self) -> MonthRange {
        MonthRange::last_n(self.last_complete_month(), 12)
    }

    pub async fn get_dashboard(
        &self,
        owner_id: Uuid,
        month: Month,
    ) -> Result<DashboardView, DashboardsError> {
        let first_date = self.transactions.first_transaction_date(owner_id).await?;
        let start = first_date
            .map(Month::from_date)
            .map(|first| first.min(month))
            .unwrap_or(month);

        let totals = self
            .transactions
            .monthly_totals(owner_id, start, month)
            .await?;

        let mut current = MonthTotals::empty(month);
        let mut prior_cumulative = Money::zero(Currency::Mxn);
        for total in totals {
            if total.month == month {
                current = total;
            } else if total.month < month {
                prior_cumulative = add_money(prior_cumulative, total.net_savings());
            }
        }

        let contributions = self.month_contributions(owner_id, month, month).await?;
        let contributed = contributions
            .get(&month)
            .cloned()
            .unwrap_or_else(|| Money::zero(Currency::Mxn));
        current.has_data = current.has_data || !contributed.amount.is_zero();

        let summary = summarize_month(current, prior_cumulative, contributed);
        let portfolio = self.snapshot(owner_id, month).await?;

        Ok(DashboardView {
            summary,
            portfolio,
            liquid_balance: None,
        })
    }

    pub async fn get_savings(
        &self,
        owner_id: Uuid,
        period: MonthRange,
    ) -> Result<SavingsReport, DashboardsError> {
        let first_date = self.transactions.first_transaction_date(owner_id).await?;
        let Some(first_month) = first_date.map(Month::from_date) else {
            let months = period
                .months()
                .into_iter()
                .map(zero_month_summary)
                .collect();
            return Ok(SavingsReport {
                from: period.from(),
                to: period.to(),
                months,
                last_6_months: WindowSummary::empty(6),
                last_12_months: WindowSummary::empty(12),
            });
        };

        let history = self.history(owner_id, first_month, period.to()).await?;

        Ok(SavingsReport {
            from: period.from(),
            to: period.to(),
            months: period_slice(&history, period),
            last_6_months: summarize_window(&history, 6),
            last_12_months: summarize_window(&history, 12),
        })
    }

    pub async fn get_kpis(
        &self,
        owner_id: Uuid,
        period: MonthRange,
    ) -> Result<Vec<Kpi>, DashboardsError> {
        let first_date = self.transactions.first_transaction_date(owner_id).await?;
        let first_month = first_date.map(Month::from_date);
        let window_6_period = MonthRange::last_n(period.to(), 6);
        let window_12_period = MonthRange::last_n(period.to(), 12);

        let history = match first_month {
            Some(first_month) => self.history(owner_id, first_month, period.to()).await?,
            None => Vec::new(),
        };
        let period_months = period_slice(&history, period);
        let period_summary = summarize_window(&period_months, period.len());
        let cumulative_net_worth = history
            .last()
            .map(|summary| summary.cumulative_net_worth.clone())
            .unwrap_or_else(|| Money::zero(Currency::Mxn));
        let window_6 = summarize_window(&history, 6);
        let window_12 = summarize_window(&history, 12);

        let lifetime = self
            .transactions
            .lifetime_totals(owner_id, period.to())
            .await?;
        let period_category_spending = self
            .transactions
            .spending_by_category(owner_id, period.from(), period.to())
            .await?;
        let lifetime_category_start = first_month.unwrap_or(period.from()).min(period.to());
        let lifetime_category_spending = self
            .transactions
            .spending_by_category(owner_id, lifetime_category_start, period.to())
            .await?;
        let has_any_data = self.transactions.has_any_data(owner_id).await?;
        let portfolio = self.snapshot(owner_id, period.to()).await?;
        let volatile_invested = self.portfolio_volatile_invested(owner_id, period).await?;
        let period_fees = self.portfolio_fees(owner_id, period).await?;

        Ok(build_kpis(KpiInput {
            period,
            period_summary: &period_summary,
            cumulative_net_worth,
            window_6: &window_6,
            window_6_period,
            window_12: &window_12,
            window_12_period,
            lifetime: &lifetime,
            period_category_spending: &period_category_spending,
            lifetime_category_spending: &lifetime_category_spending,
            portfolio: &portfolio,
            volatile_invested,
            period_fees,
            has_any_data,
        }))
    }

    pub async fn get_forecast(
        &self,
        owner_id: Uuid,
        as_of: Option<Month>,
        months: u32,
    ) -> Result<ForecastResult, DashboardsError> {
        let current = self.current_month();
        let as_of = as_of.unwrap_or_else(|| self.last_complete_month());
        if as_of.is_future(current) {
            return Err(DashboardsError::InvalidPeriod(
                "as_of must not be in the future".to_string(),
            ));
        }
        if !(1..=12).contains(&months) {
            return Err(DashboardsError::InvalidPeriod(
                "months must be between 1 and 12".to_string(),
            ));
        }

        let params = self
            .params
            .find_by_owner(owner_id)
            .await?
            .map(|stored| stored.params)
            .unwrap_or_default();

        let first_date = self.transactions.first_transaction_date(owner_id).await?;
        let history = match first_date.map(Month::from_date) {
            Some(first_month) => self.history(owner_id, first_month, as_of).await?,
            None => Vec::new(),
        };
        let base = history
            .iter()
            .fold(Money::zero(Currency::Mxn), |total, summary| {
                add_money(total, summary.net_savings.clone())
            });

        let window_6 = summarize_window(&history, 6);
        let window_12 = summarize_window(&history, 12);
        let historical = historical_monthly_savings(&window_6);
        let conservative = conservative_monthly_savings(&window_12, params.conservative_haircut);

        let portfolio = self.snapshot(owner_id, as_of).await?;
        let base = ForecastBase {
            cumulative_net_worth: base,
            volatile_value: mxn(portfolio.volatile_value_mxn),
        };

        compute_forecast(
            &base,
            &params,
            historical,
            conservative,
            &ForecastScenario::all(),
            months,
            as_of,
        )
    }

    pub async fn get_forecast_params(
        &self,
        owner_id: Uuid,
    ) -> Result<ForecastParamsView, DashboardsError> {
        match self.params.find_by_owner(owner_id).await? {
            Some(stored) => Ok(ForecastParamsView {
                params: stored.params,
                is_default: false,
                updated_at: Some(stored.updated_at),
            }),
            None => Ok(ForecastParamsView {
                params: ForecastParams::default(),
                is_default: true,
                updated_at: None,
            }),
        }
    }

    pub async fn save_forecast_params(
        &self,
        owner_id: Uuid,
        params: ForecastParams,
    ) -> Result<ForecastParamsView, DashboardsError> {
        params.validate()?;
        let existing = self.params.find_by_owner(owner_id).await?;
        let changed_fields = changed_fields(existing.as_ref(), &params);
        let stored = self.params.upsert(owner_id, &params).await?;

        tracing::info!(
            target: "audit",
            actor_id = %owner_id,
            action = "forecast_params.updated",
            result = "success",
            changed_fields = ?changed_fields,
            trace_id = request_id::current().as_deref().unwrap_or("-"),
            "forecast parameters updated"
        );

        Ok(ForecastParamsView {
            params: stored.params,
            is_default: false,
            updated_at: Some(stored.updated_at),
        })
    }

    async fn history(
        &self,
        owner_id: Uuid,
        start: Month,
        end: Month,
    ) -> Result<Vec<MonthSummary>, DashboardsError> {
        let totals = self
            .transactions
            .monthly_totals(owner_id, start, end)
            .await?;
        let contributions = self.month_contributions(owner_id, start, end).await?;
        let mut by_month: HashMap<Month, MonthTotals> = totals
            .into_iter()
            .map(|total| (total.month, total))
            .collect();

        let mut summaries = Vec::new();
        let mut cumulative = Money::zero(Currency::Mxn);
        let mut month = start;
        while month <= end {
            let mut total = by_month
                .remove(&month)
                .unwrap_or_else(|| MonthTotals::empty(month));
            let contributed = contributions
                .get(&month)
                .cloned()
                .unwrap_or_else(|| Money::zero(Currency::Mxn));
            total.has_data = total.has_data || !contributed.amount.is_zero();
            let summary = summarize_month(total, cumulative, contributed);
            cumulative = mxn(summary.cumulative_net_worth.amount);
            summaries.push(summary);
            month = month.next();
        }
        Ok(summaries)
    }

    async fn month_contributions(
        &self,
        owner_id: Uuid,
        from: Month,
        to: Month,
    ) -> Result<HashMap<Month, Money>, DashboardsError> {
        let rows = self
            .portfolio
            .net_invested_by_month(owner_id, from.start(), to.last_day())
            .await
            .map_err(map_portfolio_error)?;
        Ok(rows
            .into_iter()
            .map(|row| (Month::from_date(row.month), row.contributed))
            .collect())
    }

    async fn portfolio_volatile_invested(
        &self,
        owner_id: Uuid,
        period: MonthRange,
    ) -> Result<Money, DashboardsError> {
        self.portfolio
            .net_invested_volatile(owner_id, period.start_date(), period.to().last_day())
            .await
            .map_err(map_portfolio_error)
    }

    async fn portfolio_fees(
        &self,
        owner_id: Uuid,
        period: MonthRange,
    ) -> Result<Money, DashboardsError> {
        self.portfolio
            .fees_paid(owner_id, period.start_date(), period.to().last_day())
            .await
            .map_err(map_portfolio_error)
    }

    async fn snapshot(
        &self,
        owner_id: Uuid,
        month: Month,
    ) -> Result<PortfolioSnapshot, DashboardsError> {
        self.portfolio
            .snapshot(owner_id, self.snapshot_date(month))
            .await
            .map_err(map_portfolio_error)
    }

    fn snapshot_date(&self, month: Month) -> NaiveDate {
        let today = self.clock.today();
        if month > Month::from_date(today) {
            today
        } else {
            month.last_day()
        }
    }
}

fn zero_month_summary(month: Month) -> MonthSummary {
    summarize_month(
        MonthTotals::empty(month),
        Money::zero(Currency::Mxn),
        Money::zero(Currency::Mxn),
    )
}

fn period_slice(history: &[MonthSummary], period: MonthRange) -> Vec<MonthSummary> {
    let by_month: HashMap<Month, &MonthSummary> = history
        .iter()
        .map(|summary| (summary.month, summary))
        .collect();
    period
        .months()
        .into_iter()
        .map(|month| {
            by_month
                .get(&month)
                .map(|summary| (*summary).clone())
                .unwrap_or_else(|| zero_month_summary(month))
        })
        .collect()
}

fn add_money(left: Money, right: Money) -> Money {
    mxn(left.amount + right.amount)
}

fn map_portfolio_error(error: PortfolioReaderError) -> DashboardsError {
    match error {
        PortfolioReaderError::Unavailable(message) => DashboardsError::UpstreamUnavailable(message),
        PortfolioReaderError::Internal(message) => DashboardsError::UpstreamUnavailable(message),
    }
}

fn changed_fields(
    existing: Option<&StoredForecastParams>,
    params: &ForecastParams,
) -> Vec<&'static str> {
    let Some(existing) = existing else {
        return vec![
            "planned_monthly_savings",
            "conservative_haircut",
            "annual_change_volatiles",
            "annual_yield_stables",
        ];
    };
    let mut changed = Vec::new();
    if existing.params.planned_monthly_savings != params.planned_monthly_savings {
        changed.push("planned_monthly_savings");
    }
    if existing.params.conservative_haircut != params.conservative_haircut {
        changed.push("conservative_haircut");
    }
    if existing.params.annual_change_volatiles != params.annual_change_volatiles {
        changed.push("annual_change_volatiles");
    }
    if existing.params.annual_yield_stables != params.annual_yield_stables {
        changed.push("annual_yield_stables");
    }
    changed
}
