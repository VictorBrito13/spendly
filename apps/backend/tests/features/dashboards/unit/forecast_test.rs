use spendly_backend::features::dashboards::domain::{
    DashboardsError, ForecastBase, ForecastParams, ForecastScenario, ScenarioValue,
    compute_forecast, conservative_monthly_savings, historical_monthly_savings, round_pct,
    summarize_window,
};
use spendly_backend::shared::domain::money::{Currency, Money};

use super::support::{dec, fixture_months, money, month};

fn workbook_base() -> ForecastBase {
    ForecastBase {
        cumulative_net_worth: money("58034.09"),
        volatile_value: money("24556.27307"),
    }
}

fn workbook_scenarios() -> (ScenarioValue, ScenarioValue) {
    let summaries = fixture_months();
    let window_6 = summarize_window(&summaries, 6);
    let window_12 = summarize_window(&summaries, 12);
    (
        historical_monthly_savings(&window_6),
        conservative_monthly_savings(&window_12, dec("0.10")),
    )
}

fn params() -> ForecastParams {
    ForecastParams {
        planned_monthly_savings: money("7500"),
        conservative_haircut: dec("0.10"),
        annual_change_volatiles: dec("0"),
        annual_yield_stables: dec("0"),
    }
}

fn scenario(
    result: &spendly_backend::features::dashboards::domain::ForecastResult,
    scenario: ForecastScenario,
) -> &spendly_backend::features::dashboards::domain::ScenarioProjection {
    result
        .scenarios
        .iter()
        .find(|projection| projection.scenario == scenario)
        .unwrap()
}

#[test]
fn given_historical_window_when_computing_monthly_savings_then_f22_full_precision() {
    let (historical, conservative) = workbook_scenarios();

    assert!(historical.available);
    assert_eq!(historical.months_used, 6);
    assert_eq!(round_pct(historical.monthly_savings.amount), dec("6542.78"));
    assert_eq!(
        round_pct(conservative.monthly_savings.amount),
        dec("4631.32")
    );
}

#[test]
fn given_workbook_base_when_projecting_then_plan_fixtures_match() {
    let (historical, conservative) = workbook_scenarios();
    let result = compute_forecast(
        &workbook_base(),
        &params(),
        historical,
        conservative,
        &ForecastScenario::all(),
        12,
        month("2026-11"),
    )
    .unwrap();

    let plan = scenario(&result, ForecastScenario::Plan);
    assert_eq!(plan.monthly_savings.amount, dec("7500"));
    assert_eq!(plan.summary_6m.cumulative_savings.amount, dec("45000"));
    assert_eq!(plan.summary_6m.net_worth.amount, dec("103034.09"));
    assert_eq!(plan.summary_12m.cumulative_savings.amount, dec("90000"));
    assert_eq!(plan.summary_12m.net_worth.amount, dec("148034.09"));
    assert_eq!(plan.points.len(), 12);
    assert_eq!(plan.points[0].month, month("2026-12"));
    assert_eq!(result.start_month, month("2026-12"));
    assert!(!result.stable_negative);
    assert_eq!(result.stable_value.amount, dec("33477.82"));
}

#[test]
fn given_workbook_base_when_projecting_then_historical_fixtures_match() {
    let (historical, conservative) = workbook_scenarios();
    let result = compute_forecast(
        &workbook_base(),
        &params(),
        historical,
        conservative,
        &ForecastScenario::all(),
        12,
        month("2026-11"),
    )
    .unwrap();

    let historical = scenario(&result, ForecastScenario::Historical);
    assert!(historical.available);
    assert_eq!(
        historical.summary_6m.cumulative_savings.amount,
        dec("39256.66")
    );
    assert_eq!(historical.summary_6m.net_worth.amount, dec("97290.75"));
    assert_eq!(
        historical.summary_12m.cumulative_savings.amount,
        dec("78513.32")
    );
    assert_eq!(historical.summary_12m.net_worth.amount, dec("136547.41"));
}

#[test]
fn given_conservative_full_precision_monthly_when_projecting_six_months_then_rounds_result() {
    let (historical, conservative) = workbook_scenarios();
    let result = compute_forecast(
        &workbook_base(),
        &params(),
        historical,
        conservative,
        &ForecastScenario::all(),
        6,
        month("2026-11"),
    )
    .unwrap();

    let conservative = scenario(&result, ForecastScenario::Conservative);
    assert_eq!(
        conservative.summary_6m.cumulative_savings.amount,
        dec("27787.90")
    );
    assert_eq!(conservative.summary_6m.net_worth.amount, dec("85821.99"));
    assert_eq!(
        conservative.summary_12m.cumulative_savings.amount,
        dec("55575.79")
    );
    assert_eq!(conservative.summary_12m.net_worth.amount, dec("113609.88"));
}

#[test]
fn given_growth_rates_when_projecting_twelve_months_then_derived_fixture_matches() {
    let (historical, conservative) = workbook_scenarios();
    let mut params = params();
    params.annual_change_volatiles = dec("0.12");
    params.annual_yield_stables = dec("0.05");

    let result = compute_forecast(
        &workbook_base(),
        &params,
        historical,
        conservative,
        &[ForecastScenario::Plan],
        12,
        month("2026-11"),
    )
    .unwrap();

    let plan = scenario(&result, ForecastScenario::Plan);
    assert_eq!(plan.summary_12m.net_worth.amount, dec("152654.73"));
}

#[test]
fn given_fewer_than_three_months_when_projecting_then_insufficient_history_not_panic() {
    let summaries = fixture_months();
    let short_window = summarize_window(&summaries[summaries.len() - 2..], 6);
    let historical = historical_monthly_savings(&short_window);
    let conservative = conservative_monthly_savings(&short_window, dec("0.10"));

    assert!(!historical.available);
    assert_eq!(historical.months_used, 2);

    let result = compute_forecast(
        &workbook_base(),
        &params(),
        historical,
        conservative,
        &ForecastScenario::all(),
        6,
        month("2026-11"),
    )
    .unwrap();

    assert!(result.insufficient_history);
    assert!(!scenario(&result, ForecastScenario::Historical).available);
    assert!(!scenario(&result, ForecastScenario::Conservative).available);
    assert_eq!(scenario(&result, ForecastScenario::Plan).points.len(), 6);
}

#[test]
fn given_volatile_above_base_when_projecting_then_stable_is_negative_and_flagged() {
    let base = ForecastBase {
        cumulative_net_worth: money("1000"),
        volatile_value: money("2000"),
    };
    let zero = ScenarioValue {
        monthly_savings: money("0"),
        available: true,
        months_used: 6,
    };

    let result = compute_forecast(
        &base,
        &params(),
        zero.clone(),
        zero,
        &[ForecastScenario::Plan],
        6,
        month("2026-11"),
    )
    .unwrap();

    assert!(result.stable_negative);
    assert_eq!(result.stable_value.amount, dec("-1000"));
}

#[test]
fn given_invalid_months_when_projecting_then_invalid_period() {
    let (historical, conservative) = workbook_scenarios();
    for months in [0, 13] {
        let result = compute_forecast(
            &workbook_base(),
            &params(),
            historical.clone(),
            conservative.clone(),
            &ForecastScenario::all(),
            months,
            month("2026-11"),
        );
        assert!(matches!(result, Err(DashboardsError::InvalidPeriod(_))));
    }
}

#[test]
fn given_defaults_then_planned_zero_haircut_ten_percent_rates_zero() {
    let params = ForecastParams::default();
    assert_eq!(params.planned_monthly_savings.amount, dec("0"));
    assert_eq!(params.planned_monthly_savings.currency, Currency::Mxn);
    assert_eq!(params.conservative_haircut, dec("0.10"));
    assert_eq!(params.annual_change_volatiles, dec("0"));
    assert_eq!(params.annual_yield_stables, dec("0"));
    assert!(params.validate().is_ok());
}

#[test]
fn given_invalid_params_when_validating_then_invalid_forecast_params() {
    let mut invalid = params();
    invalid.planned_monthly_savings = money("-1");
    assert!(matches!(
        invalid.validate(),
        Err(DashboardsError::InvalidForecastParams(_))
    ));

    let mut invalid = params();
    invalid.conservative_haircut = dec("1.1");
    assert!(matches!(
        invalid.validate(),
        Err(DashboardsError::InvalidForecastParams(_))
    ));

    let mut invalid = params();
    invalid.annual_change_volatiles = dec("2");
    assert!(matches!(
        invalid.validate(),
        Err(DashboardsError::InvalidForecastParams(_))
    ));

    let mut invalid = params();
    invalid.planned_monthly_savings = money("1.005");
    assert!(matches!(
        invalid.validate(),
        Err(DashboardsError::InvalidForecastParams(_))
    ));

    let mut invalid = params();
    invalid.annual_yield_stables = dec("0.123456789");
    assert!(matches!(
        invalid.validate(),
        Err(DashboardsError::InvalidForecastParams(_))
    ));
}

#[test]
fn given_plan_money_when_projecting_then_monthly_savings_is_rounded_for_wire() {
    let (historical, conservative) = workbook_scenarios();
    let result = compute_forecast(
        &workbook_base(),
        &params(),
        historical,
        conservative,
        &ForecastScenario::all(),
        1,
        month("2026-11"),
    )
    .unwrap();

    let projection = scenario(&result, ForecastScenario::Plan);
    assert_eq!(projection.monthly_savings.currency, Currency::Mxn);
    assert_eq!(projection.monthly_savings.amount, dec("7500.00"));
}

#[test]
fn given_money_zero_helper_then_currency_is_mxn() {
    assert_eq!(
        Money::zero(Currency::Mxn).amount,
        spendly_backend::features::dashboards::domain::mxn(dec("0")).amount
    );
}
