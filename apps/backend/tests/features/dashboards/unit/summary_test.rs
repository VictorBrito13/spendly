use spendly_backend::features::dashboards::domain::{
    MonthTotals, contribution_rate_pct, round_pct, savings_rate_pct, summarize_month,
    summarize_window,
};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{dec, fixture_months, money, month};

#[test]
fn given_aug_2026_fixture_when_summarizing_then_surplus_and_rate_match_workbook() {
    let totals = MonthTotals {
        month: month("2026-08"),
        income: money("24831"),
        real_spending: money("6950.90"),
        non_real_spending: Money::zero(Currency::Mxn),
        has_data: true,
    };

    let summary = summarize_month(totals, money("0"), money("20052.12"));

    assert_eq!(summary.income.amount, dec("24831"));
    assert_eq!(summary.real_spending.amount, dec("6950.90"));
    assert_eq!(summary.surplus.amount, dec("17880.10"));
    assert_eq!(summary.savings_rate_pct, dec("72.01"));
    assert_eq!(summary.non_real_spending.amount, dec("0"));
    assert_eq!(summary.net_savings.amount, dec("17880.10"));
    assert_eq!(summary.contributed_to_savings.amount, dec("20052.12"));
    assert_eq!(summary.cumulative_net_worth.amount, dec("17880.10"));
    assert!(summary.has_data);
    assert!(summary.liquid_balance.is_none());
}

#[test]
fn given_zero_income_when_computing_savings_rate_then_zero_not_divide_by_zero() {
    let rate = savings_rate_pct(Money::zero(Currency::Mxn), money("100"));
    assert_eq!(rate, dec("0"));

    let totals = MonthTotals {
        month: month("2026-08"),
        income: Money::zero(Currency::Mxn),
        real_spending: money("250"),
        non_real_spending: Money::zero(Currency::Mxn),
        has_data: true,
    };
    let summary = summarize_month(totals, money("0"), money("0"));
    assert_eq!(summary.savings_rate_pct, dec("0"));
    assert_eq!(summary.surplus.amount, dec("-250"));
}

#[test]
fn given_non_real_expense_when_summarizing_then_excluded_from_real_but_reduces_net_savings() {
    let totals = MonthTotals {
        month: month("2026-08"),
        income: money("1000"),
        real_spending: money("200"),
        non_real_spending: money("50"),
        has_data: true,
    };

    let summary = summarize_month(totals, money("0"), money("0"));

    assert_eq!(summary.real_spending.amount, dec("200"));
    assert_eq!(summary.surplus.amount, dec("800"));
    assert_eq!(summary.net_savings.amount, dec("750"));
}

#[test]
fn given_non_real_category_and_transfer_semantics_then_transfers_are_zero_by_contract() {
    // The reader never emits transfers as income/spending; the domain keeps the
    // invariant because MonthTotals has no transfer field and adjusts net savings.
    let totals = MonthTotals {
        month: month("2026-08"),
        income: money("0"),
        real_spending: money("0"),
        non_real_spending: money("0"),
        has_data: true,
    };

    let summary = summarize_month(totals, money("100"), money("0"));

    assert_eq!(summary.surplus.amount, dec("0"));
    assert_eq!(summary.net_savings.amount, dec("0"));
    assert_eq!(summary.cumulative_net_worth.amount, dec("100"));
}

#[test]
fn given_six_month_fixture_when_summarizing_window_then_averages_and_rates_match() {
    let summaries = fixture_months();
    let window = summarize_window(&summaries, 6);

    assert_eq!(window.months_used, 6);
    assert_eq!(window.income.amount, dec("88337"));
    assert_eq!(window.real_spending.amount, dec("49080.34"));
    assert_eq!(window.surplus.amount, dec("39256.66"));
    assert_eq!(window.contributed_to_savings.amount, dec("60202.62"));
    assert_eq!(round_pct(window.average_surplus.amount), dec("6542.78"));
    assert_eq!(round_pct(window.average_spending.amount), dec("8180.06"));
    assert_eq!(round_pct(window.average_income.amount), dec("14722.83"));
    assert_eq!(round_pct(window.savings_rate_pct), dec("44.44"));
    assert_eq!(round_pct(window.contribution_rate_pct), dec("68.15"));
    assert_eq!(window.positive_months, 5);
    assert_eq!(round_pct(window.positive_months_pct), dec("83.33"));
}

#[test]
fn given_twelve_month_fixture_when_summarizing_window_then_kpis_match_workbook() {
    let summaries = fixture_months();
    let window = summarize_window(&summaries, 12);

    assert_eq!(window.months_used, 12);
    assert_eq!(window.income.amount, dec("154705"));
    assert_eq!(window.real_spending.amount, dec("92954.12"));
    assert_eq!(window.surplus.amount, dec("61750.88"));
    assert_eq!(window.contributed_to_savings.amount, dec("79848.30"));
    assert_eq!(round_pct(window.savings_rate_pct), dec("39.92"));
    assert_eq!(round_pct(window.contribution_rate_pct), dec("51.61"));
    assert_eq!(window.positive_months, 8);
    assert_eq!(round_pct(window.positive_months_pct), dec("66.67"));

    let best = window.best_month.as_ref().unwrap();
    assert_eq!(best.month, month("2026-08"));
    assert_eq!(best.surplus.amount, dec("17880.10"));

    let worst = window.worst_month.as_ref().unwrap();
    assert_eq!(worst.month, month("2026-06"));
    assert_eq!(worst.surplus.amount, dec("-2614.10"));
}

#[test]
fn given_empty_window_when_summarizing_then_zero_months_used_and_no_division() {
    let window = summarize_window(&[], 12);

    assert_eq!(window.months_used, 0);
    assert_eq!(window.income.amount, dec("0"));
    assert_eq!(window.savings_rate_pct, dec("0"));
    assert!(window.best_month.is_none());
    assert!(window.worst_month.is_none());
}

#[test]
fn given_contribution_rate_when_income_zero_then_zero() {
    assert_eq!(
        contribution_rate_pct(Money::zero(Currency::Mxn), money("100")),
        dec("0")
    );
}

#[test]
fn given_percentage_when_rounding_then_midpoint_away_from_zero() {
    assert_eq!(round_pct(dec("66.66666667")), dec("66.67"));
    assert_eq!(round_pct(dec("39.915")), dec("39.92"));
    assert_eq!(round_pct(dec("1.005")), dec("1.01"));
}
