use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use spendly_backend::shared::application::ports::portfolio_reader::PortfolioSnapshot;

use super::support::{
    FakePortfolioReader, build_app, build_service, call, category_id, count_params_rows,
    create_category, custodian_id, fixed_clock, register, seed_transaction,
};

fn params_body(planned: &str, haircut: &str, volatiles: &str, stables: &str) -> Value {
    json!({
        "planned_monthly_savings": planned,
        "conservative_haircut": haircut,
        "annual_change_volatiles": volatiles,
        "annual_yield_stables": stables,
    })
}

fn find_kpi<'a>(kpis: &'a Value, id: &str) -> &'a Value {
    kpis.as_array()
        .unwrap()
        .iter()
        .find(|kpi| kpi["id"] == id)
        .unwrap_or_else(|| panic!("missing KPI {id}"))
}

fn find_kpi_for_period<'a>(kpis: &'a Value, id: &str, from: &str, to: &str) -> &'a Value {
    kpis.as_array()
        .unwrap()
        .iter()
        .find(|kpi| kpi["id"] == id && kpi["period"]["from"] == from && kpi["period"]["to"] == to)
        .unwrap_or_else(|| panic!("missing KPI {id} for {from}..{to}"))
}

fn find_scenario<'a>(forecast: &'a Value, name: &str) -> &'a Value {
    forecast["scenarios"]
        .as_array()
        .unwrap()
        .iter()
        .find(|scenario| scenario["scenario"] == name)
        .unwrap_or_else(|| panic!("missing scenario {name}"))
}

#[sqlx::test(migrations = "./migrations")]
async fn given_income_real_non_real_and_transfer_when_dashboard_then_classification_matches(
    pool: MySqlPool,
) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    portfolio.set_contribution("2026-08", "20052.12");
    let service = build_service(&pool, portfolio, fixed_clock("2026-09-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "classification@example.com").await;

    let necesario = category_id(&pool, "Necesario").await;
    let non_real = create_category(&pool, "Balanceo de cuenta", false).await;
    let revolut = custodian_id(&pool, "Revolut").await;
    let mercado_pago = custodian_id(&pool, "Mercado Pago").await;

    seed_transaction(
        &pool,
        owner,
        "2026-08-01",
        "income",
        "24831",
        None,
        Some("Salario de agosto"),
        None,
        None,
        "confirmed",
    )
    .await;
    seed_transaction(
        &pool,
        owner,
        "2026-08-31",
        "expense",
        "6950.90",
        Some(necesario),
        Some("renta"),
        None,
        None,
        "confirmed",
    )
    .await;
    seed_transaction(
        &pool,
        owner,
        "2026-08-10",
        "expense",
        "1000",
        Some(non_real),
        Some("balanceo"),
        None,
        None,
        "confirmed",
    )
    .await;
    seed_transaction(
        &pool,
        owner,
        "2026-08-15",
        "transfer",
        "500",
        None,
        None,
        Some(revolut),
        Some(mercado_pago),
        "confirmed",
    )
    .await;
    // Outside the month boundary: must not leak into August.
    seed_transaction(
        &pool,
        owner,
        "2026-09-01",
        "income",
        "100",
        None,
        None,
        None,
        None,
        "confirmed",
    )
    .await;
    // Pending rows are ignored until approved.
    seed_transaction(
        &pool,
        owner,
        "2026-08-20",
        "income",
        "999",
        None,
        None,
        None,
        None,
        "pending",
    )
    .await;

    let (status, dashboard) = call(
        &app,
        "GET",
        "/api/v1/dashboard?month=2026-08",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{dashboard}");
    assert_eq!(dashboard["month"], "2026-08");
    assert_eq!(dashboard["has_data"], true);
    assert_eq!(dashboard["income"], "24831.00");
    assert_eq!(dashboard["real_spending"], "6950.90");
    assert_eq!(dashboard["surplus"], "17880.10");
    assert_eq!(dashboard["savings_rate_pct"], "72.01");
    assert_eq!(dashboard["non_real_spending"], "1000.00");
    assert_eq!(dashboard["net_savings"], "16880.10");
    assert_eq!(dashboard["contributed_to_savings"], "20052.12");
    assert_eq!(dashboard["cumulative_net_worth"], "16880.10");
    assert_eq!(dashboard["net_worth_basis"], "cumulative_net_savings");
    assert_eq!(dashboard["liquid_balance"], Value::Null);
    assert_eq!(dashboard["portfolio"]["total_value_mxn"], "0.00");

    let (status, savings) = call(
        &app,
        "GET",
        "/api/v1/insights/savings?from=2026-08&to=2026-08",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{savings}");
    assert_eq!(savings["from"], "2026-08");
    assert_eq!(savings["to"], "2026-08");
    assert_eq!(savings["months"].as_array().unwrap().len(), 1);
    assert_eq!(savings["months"][0]["income"], "24831.00");
    assert_eq!(savings["months"][0]["portfolio"], Value::Null);
    assert_eq!(savings["summary"]["last_6_months"]["months_used"], 1);
    assert_eq!(savings["summary"]["last_6_months"]["income"], "24831.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_owner_without_transactions_when_dashboard_then_200_empty_not_404(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-09-15"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "empty@example.com").await;

    let (status, dashboard) = call(
        &app,
        "GET",
        "/api/v1/dashboard?month=2026-08",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(dashboard["has_data"], false);
    assert_eq!(dashboard["income"], "0.00");
    assert_eq!(dashboard["real_spending"], "0.00");
    assert_eq!(dashboard["surplus"], "0.00");
    assert_eq!(dashboard["cumulative_net_worth"], "0.00");

    let (status, savings) = call(
        &app,
        "GET",
        "/api/v1/insights/savings?from=2026-08&to=2026-08",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(savings["months"].as_array().unwrap().len(), 1);
    assert_eq!(savings["months"][0]["has_data"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_two_owners_when_dashboard_then_data_is_isolated(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-08-15"));
    let (app, state) = build_app(&pool, service);
    let (token_a, owner_a) = register(&state, "owner-a@example.com").await;
    let (token_b, owner_b) = register(&state, "owner-b@example.com").await;

    seed_transaction(
        &pool,
        owner_a,
        "2026-07-10",
        "income",
        "1000",
        None,
        None,
        None,
        None,
        "confirmed",
    )
    .await;
    seed_transaction(
        &pool,
        owner_b,
        "2026-07-10",
        "income",
        "2000",
        None,
        None,
        None,
        None,
        "confirmed",
    )
    .await;

    let (status, a) = call(
        &app,
        "GET",
        "/api/v1/dashboard?month=2026-07",
        Some(&token_a),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(a["income"], "1000.00");

    let (status, b) = call(
        &app,
        "GET",
        "/api/v1/dashboard?month=2026-07",
        Some(&token_b),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(b["income"], "2000.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_twelve_months_when_kpis_then_rates_categories_fees_and_lifetime_match(
    pool: MySqlPool,
) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    portfolio.set_snapshot(PortfolioSnapshot {
        total_value_mxn: "1000".parse().unwrap(),
        liquid_value_mxn: "500".parse().unwrap(),
        volatile_value_mxn: "500".parse().unwrap(),
        net_invested_mxn: "900".parse().unwrap(),
        realized_pnl_mxn: "10".parse().unwrap(),
        unrealized_pnl_mxn: "20".parse().unwrap(),
        return_pct: Some("3.33".parse().unwrap()),
        fees_usd_total: "2".parse().unwrap(),
        fees_mxn_total: "50".parse().unwrap(),
        priced_at: None,
        stale_prices: Vec::new(),
        unpriced_assets: Vec::new(),
    });
    portfolio.set_volatile("100");
    portfolio.set_fees("10");
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "kpis@example.com").await;
    let necesario = category_id(&pool, "Necesario").await;

    for (year, month) in [
        (2025, 12),
        (2026, 1),
        (2026, 2),
        (2026, 3),
        (2026, 4),
        (2026, 5),
        (2026, 6),
        (2026, 7),
        (2026, 8),
        (2026, 9),
        (2026, 10),
        (2026, 11),
    ] {
        let date = format!("{year:04}-{month:02}-05");
        seed_transaction(
            &pool,
            owner,
            &date,
            "income",
            "1000",
            None,
            Some("SALARIO"),
            None,
            None,
            "confirmed",
        )
        .await;
        seed_transaction(
            &pool,
            owner,
            &date,
            "expense",
            "400",
            Some(necesario),
            None,
            None,
            None,
            "confirmed",
        )
        .await;
    }

    let (status, kpis) = call(
        &app,
        "GET",
        "/api/v1/insights/kpis?from=2025-12&to=2026-11",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{kpis}");

    assert_eq!(find_kpi(&kpis, "period_income")["value"], "12000.00");
    assert_eq!(find_kpi(&kpis, "period_real_spending")["value"], "4800.00");
    assert_eq!(find_kpi(&kpis, "period_surplus")["value"], "7200.00");
    assert_eq!(find_kpi(&kpis, "period_savings_rate")["value"], "60.00");
    assert_eq!(
        find_kpi_for_period(&kpis, "average_surplus", "2026-06", "2026-11")["value"],
        "600.00"
    );
    assert_eq!(
        find_kpi_for_period(&kpis, "average_surplus", "2025-12", "2026-11")["value"],
        "600.00"
    );
    assert_eq!(find_kpi(&kpis, "positive_months")["value"], "12");
    assert_eq!(
        find_kpi(&kpis, "total_income_all_time")["value"],
        "12000.00"
    );
    assert_eq!(
        find_kpi(&kpis, "salary_income_all_time")["value"],
        "12000.00"
    );
    assert_eq!(find_kpi(&kpis, "total_saved_all_time")["value"], "7200.00");
    assert_eq!(find_kpi(&kpis, "savings_rate_all_time")["value"], "60.00");
    assert_eq!(
        find_kpi(&kpis, "spending_by_category_necesario")["value"],
        "4800.00"
    );
    assert_eq!(
        find_kpi(&kpis, "spending_by_category_necesario_all_time")["value"],
        "4800.00"
    );
    assert_eq!(find_kpi(&kpis, "money_into_crypto")["value"], "100.00");
    assert_eq!(find_kpi(&kpis, "portfolio_liquid_pct")["value"], "50.00");
    assert_eq!(find_kpi(&kpis, "period_fees_paid")["value"], "10.00");
    assert_eq!(find_kpi(&kpis, "fees_paid_lifetime")["value"], "50.00");

    let emergency = find_kpi(&kpis, "emergency_coverage_months");
    assert_eq!(emergency["available"], false);
    assert_eq!(emergency["reason"], "not_modeled");
    assert_eq!(emergency["value"], Value::Null);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_salary_note_when_kpis_then_salary_basis_is_case_insensitive(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-08-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "salary@example.com").await;

    seed_transaction(
        &pool,
        owner,
        "2026-07-05",
        "income",
        "1000",
        None,
        Some("salario mensual"),
        None,
        None,
        "confirmed",
    )
    .await;
    seed_transaction(
        &pool,
        owner,
        "2026-07-06",
        "income",
        "500",
        None,
        Some("Freelance"),
        None,
        None,
        "confirmed",
    )
    .await;

    let (status, kpis) = call(
        &app,
        "GET",
        "/api/v1/insights/kpis?from=2026-07&to=2026-07",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK, "{kpis}");
    assert_eq!(find_kpi(&kpis, "total_income_all_time")["value"], "1500.00");
    assert_eq!(
        find_kpi(&kpis, "salary_income_all_time")["value"],
        "1000.00"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_forecast_params_absent_when_get_then_defaults(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "defaults@example.com").await;

    let (status, body) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["planned_monthly_savings"], "0.00");
    assert_eq!(body["conservative_haircut"], "0.10");
    assert_eq!(body["annual_change_volatiles"], "0.00");
    assert_eq!(body["annual_yield_stables"], "0.00");
    assert_eq!(body["is_default"], true);
    assert_eq!(body["updated_at"], Value::Null);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_params_when_put_twice_then_single_row_round_trips(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "params@example.com").await;

    let (status, saved) = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token),
        Some(params_body("7500", "0.1", "0.12", "0.05")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["planned_monthly_savings"], "7500.00");
    assert_eq!(saved["conservative_haircut"], "0.10");
    assert_eq!(saved["annual_change_volatiles"], "0.12");
    assert_eq!(saved["annual_yield_stables"], "0.05");
    assert_eq!(saved["is_default"], false);
    assert!(saved["updated_at"].is_string());
    assert_eq!(count_params_rows(&pool, owner).await, 1);

    let (status, fetched) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["planned_monthly_savings"], "7500.00");
    assert_eq!(fetched["is_default"], false);

    let (status, saved) = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token),
        Some(params_body("8000", "0.2", "0", "0")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (_, fetched) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(fetched["planned_monthly_savings"], "8000.00");
    assert_eq!(fetched["conservative_haircut"], "0.20");
    assert_eq!(count_params_rows(&pool, owner).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_two_owners_when_saving_params_then_rows_are_independent(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token_a, owner_a) = register(&state, "params-a@example.com").await;
    let (token_b, owner_b) = register(&state, "params-b@example.com").await;

    let _ = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token_a),
        Some(params_body("100", "0.1", "0", "0")),
    )
    .await;
    let (status, _) = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token_b),
        Some(params_body("200", "0.2", "0", "0")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (_, a) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token_a),
        None,
    )
    .await;
    let (_, b) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token_b),
        None,
    )
    .await;

    assert_eq!(a["planned_monthly_savings"], "100.00");
    assert_eq!(b["planned_monthly_savings"], "200.00");
    assert_eq!(count_params_rows(&pool, owner_a).await, 1);
    assert_eq!(count_params_rows(&pool, owner_b).await, 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_params_when_put_then_422_and_stored_row_unchanged(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "invalid-params@example.com").await;

    let _ = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token),
        Some(params_body("7500", "0.1", "0", "0")),
    )
    .await;

    let invalid_bodies = [
        params_body("-1", "0.1", "0", "0"),
        params_body("7500", "1.1", "0", "0"),
        params_body("7500", "0.1", "2", "0"),
        params_body("7500", "0.1", "0", "-2"),
        params_body("1.005", "0.1", "0", "0"),
        json!({
            "planned_monthly_savings": "7500",
            "conservative_haircut": "0.1",
            "annual_change_volatiles": "0",
            "annual_yield_stables": "0",
            "owner_id": "00000000-0000-4000-8000-000000000000",
        }),
        json!({"planned_monthly_savings": "7500"}),
    ];

    for body in invalid_bodies {
        let (status, error) = call(
            &app,
            "PUT",
            "/api/v1/insights/forecast-params",
            Some(&token),
            Some(body.clone()),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(error["code"], "invalid_forecast_params");
    }

    let (_, fetched) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast-params",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(fetched["planned_monthly_savings"], "7500.00");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_six_months_when_forecast_then_three_scenarios_match(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    portfolio.set_snapshot_values("1600", "600", "1000");
    let service = build_service(&pool, portfolio, fixed_clock("2026-07-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "forecast@example.com").await;

    for month in 1..=6 {
        let date = format!("2026-{month:02}-05");
        seed_transaction(
            &pool,
            owner,
            &date,
            "income",
            "1000",
            None,
            Some("Salario"),
            None,
            None,
            "confirmed",
        )
        .await;
        seed_transaction(
            &pool,
            owner,
            &date,
            "expense",
            "400",
            Some(category_id(&pool, "Necesario").await),
            None,
            None,
            None,
            "confirmed",
        )
        .await;
    }

    let (status, _) = call(
        &app,
        "PUT",
        "/api/v1/insights/forecast-params",
        Some(&token),
        Some(params_body("500", "0.1", "0", "0")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, forecast) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast?months=6&as_of=2026-06",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{forecast}");
    assert_eq!(forecast["as_of"], "2026-06");
    assert_eq!(forecast["start_month"], "2026-07");
    assert_eq!(forecast["months"], 6);
    assert_eq!(forecast["cumulative_net_worth_base"], "3600.00");
    assert_eq!(forecast["volatile_value"], "1000.00");
    assert_eq!(forecast["stable_value"], "2600.00");
    assert_eq!(forecast["stable_negative"], false);
    assert_eq!(forecast["insufficient_history"], false);
    assert_eq!(forecast["params"]["planned_monthly_savings"], "500.00");

    let plan = find_scenario(&forecast, "plan");
    assert_eq!(plan["monthly_savings"], "500.00");
    assert_eq!(plan["available"], true);
    assert_eq!(plan["summary_6m"]["cumulative_savings"], "3000.00");
    assert_eq!(plan["summary_6m"]["net_worth"], "6600.00");
    assert_eq!(plan["summary_12m"]["cumulative_savings"], "6000.00");
    assert_eq!(plan["summary_12m"]["net_worth"], "9600.00");
    assert_eq!(plan["points"].as_array().unwrap().len(), 6);
    assert_eq!(plan["points"][0]["month"], "2026-07");

    let historical = find_scenario(&forecast, "historical");
    assert_eq!(historical["monthly_savings"], "600.00");
    assert_eq!(historical["summary_6m"]["cumulative_savings"], "3600.00");
    assert_eq!(historical["summary_6m"]["net_worth"], "7200.00");

    let conservative = find_scenario(&forecast, "conservative");
    assert_eq!(conservative["monthly_savings"], "540.00");
    assert_eq!(conservative["summary_6m"]["cumulative_savings"], "3240.00");
    assert_eq!(conservative["summary_6m"]["net_worth"], "6840.00");

    let (status, default_forecast) =
        call(&app, "GET", "/api/v1/insights/forecast", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(default_forecast["as_of"], "2026-06");
    assert_eq!(default_forecast["months"], 12);
    assert_eq!(
        find_scenario(&default_forecast, "plan")["points"]
            .as_array()
            .unwrap()
            .len(),
        12
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn given_short_history_when_forecast_then_insufficient_history_is_200(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-07-15"));
    let (app, state) = build_app(&pool, service);
    let (token, owner) = register(&state, "short@example.com").await;

    seed_transaction(
        &pool,
        owner,
        "2026-06-05",
        "income",
        "1000",
        None,
        None,
        None,
        None,
        "confirmed",
    )
    .await;

    let (status, forecast) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast?months=6",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(forecast["insufficient_history"], true);
    assert_eq!(find_scenario(&forecast, "historical")["available"], false);
    assert_eq!(find_scenario(&forecast, "conservative")["available"], false);
}

#[sqlx::test(migrations = "./migrations")]
async fn given_invalid_periods_when_calling_dashboards_then_422_invalid_period(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "periods@example.com").await;

    let cases = [
        "/api/v1/dashboard?month=2026-13",
        "/api/v1/dashboard?month=26-08",
        "/api/v1/insights/savings?from=2026-06&to=2026-01",
        "/api/v1/insights/savings?from=2024-01&to=2026-03",
        "/api/v1/insights/kpis?from=2026-06",
        "/api/v1/insights/forecast?as_of=2026-13",
        "/api/v1/insights/forecast?months=13",
        "/api/v1/insights/forecast?months=0",
    ];

    for uri in cases {
        let (status, error) = call(&app, "GET", uri, Some(&token), None).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        assert_eq!(error["code"], "invalid_period", "{uri}: {error}");
    }

    let (status, error) = call(
        &app,
        "GET",
        "/api/v1/insights/forecast?as_of=2027-01",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "invalid_period");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_unknown_query_field_when_calling_then_validation_error(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, state) = build_app(&pool, service);
    let (token, _) = register(&state, "query@example.com").await;

    let (status, error) = call(
        &app,
        "GET",
        "/api/v1/insights/savings?unexpected=1",
        Some(&token),
        None,
    )
    .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "validation_error");
}

#[sqlx::test(migrations = "./migrations")]
async fn given_no_token_when_calling_dashboards_then_401(pool: MySqlPool) {
    let portfolio = Arc::new(FakePortfolioReader::default());
    let service = build_service(&pool, portfolio, fixed_clock("2026-12-15"));
    let (app, _) = build_app(&pool, service);

    for uri in [
        "/api/v1/dashboard",
        "/api/v1/insights/savings",
        "/api/v1/insights/kpis",
        "/api/v1/insights/forecast",
        "/api/v1/insights/forecast-params",
    ] {
        let (status, _) = call(&app, "GET", uri, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}
