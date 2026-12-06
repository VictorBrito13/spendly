use chrono::NaiveDate;

use spendly_backend::features::dashboards::domain::{
    CategorySpending, Kpi, KpiInput, KpiUnavailableReason, KpiUnit, LifetimeTotals, MonthRange,
    WindowSummary, build_kpis, round_pct, summarize_window,
};
use spendly_backend::shared::application::ports::portfolio_reader::PortfolioSnapshot;

use super::support::{dec, fixture_months, money, month};

fn portfolio() -> PortfolioSnapshot {
    let total = dec("54156.94697");
    PortfolioSnapshot {
        total_value_mxn: total,
        liquid_value_mxn: total * dec("0.5287141007"),
        volatile_value_mxn: total * dec("0.4534279431"),
        net_invested_mxn: dec("50000"),
        realized_pnl_mxn: dec("100"),
        unrealized_pnl_mxn: dec("200"),
        return_pct: Some(dec("0.6")),
        fees_usd_total: dec("25"),
        fees_mxn_total: dec("500"),
        priced_at: Some(NaiveDate::from_ymd_opt(2026, 11, 30).unwrap()),
        stale_prices: Vec::new(),
        unpriced_assets: Vec::new(),
    }
}

fn period_category_spending() -> Vec<CategorySpending> {
    vec![
        CategorySpending {
            category_id: Some(uuid(1)),
            category_name: "Necesario".to_string(),
            amount: money("17380.78"),
        },
        CategorySpending {
            category_id: Some(uuid(2)),
            category_name: "Opcional".to_string(),
            amount: money("17080.46"),
        },
        CategorySpending {
            category_id: Some(uuid(3)),
            category_name: "Cultura".to_string(),
            amount: money("2252.84"),
        },
        CategorySpending {
            category_id: Some(uuid(4)),
            category_name: "Extraordinario".to_string(),
            amount: money("12366.26"),
        },
        CategorySpending {
            category_id: None,
            category_name: "Sin categoría".to_string(),
            amount: money("0"),
        },
    ]
}

fn lifetime_category_spending() -> Vec<CategorySpending> {
    vec![
        CategorySpending {
            category_id: Some(uuid(2)),
            category_name: "Opcional".to_string(),
            amount: money("43033.25"),
        },
        CategorySpending {
            category_id: Some(uuid(4)),
            category_name: "Extraordinario".to_string(),
            amount: money("28656.37"),
        },
        CategorySpending {
            category_id: Some(uuid(3)),
            category_name: "Cultura".to_string(),
            amount: money("90268.86"),
        },
        CategorySpending {
            category_id: Some(uuid(1)),
            category_name: "Necesario".to_string(),
            amount: money("36342.92"),
        },
    ]
}

fn uuid(value: u128) -> uuid::Uuid {
    uuid::Uuid::from_u128(value)
}

fn lifetime() -> LifetimeTotals {
    LifetimeTotals {
        all_income: money("177565"),
        salary_income: money("147780"),
        real_spending: money("119530.91"),
        non_real_spending: money("0"),
    }
}

fn fixture_kpis() -> Vec<Kpi> {
    let summaries = fixture_months();
    let window_6 = summarize_window(&summaries, 6);
    let window_12 = summarize_window(&summaries, 12);
    let anchor = month("2026-11");
    let period = MonthRange::last_n(anchor, 6);
    let period_months: Vec<_> = summaries
        .iter()
        .filter(|summary| summary.month >= period.from())
        .cloned()
        .collect();
    let period_summary = summarize_window(&period_months, period.len());
    let period_spending = period_category_spending();
    let lifetime_spending = lifetime_category_spending();
    let portfolio = portfolio();
    let lifetime = lifetime();

    build_kpis(KpiInput {
        period,
        period_summary: &period_summary,
        cumulative_net_worth: money("54780.35"),
        window_6: &window_6,
        window_6_period: MonthRange::last_n(anchor, 6),
        window_12: &window_12,
        window_12_period: MonthRange::last_n(anchor, 12),
        lifetime: &lifetime,
        period_category_spending: &period_spending,
        lifetime_category_spending: &lifetime_spending,
        portfolio: &portfolio,
        volatile_invested: money("4090.65"),
        period_fees: money("123.45"),
        has_any_data: true,
    })
}

fn kpi<'a>(kpis: &'a [Kpi], id: &str) -> &'a Kpi {
    kpis.iter()
        .find(|kpi| kpi.id.wire_id() == id)
        .unwrap_or_else(|| panic!("missing KPI {id}"))
}

fn kpi_for_period<'a>(kpis: &'a [Kpi], id: &str, period: MonthRange) -> &'a Kpi {
    kpis.iter()
        .find(|kpi| kpi.id.wire_id() == id && kpi.period == Some(period))
        .unwrap_or_else(|| panic!("missing KPI {id} for period"))
}

#[test]
fn given_fixture_when_building_kpis_then_period_f0_f5_f7_f11_match() {
    let kpis = fixture_kpis();

    let income = kpi(&kpis, "period_income");
    assert_eq!(income.value.unwrap(), dec("88337"));
    assert_eq!(income.unit, KpiUnit::MoneyMxn);

    assert_eq!(
        kpi(&kpis, "period_real_spending").value.unwrap(),
        dec("49080.34")
    );
    assert_eq!(kpi(&kpis, "period_surplus").value.unwrap(), dec("39256.66"));
    assert_eq!(
        round_pct(kpi(&kpis, "period_savings_rate").value.unwrap()),
        dec("44.44")
    );
    assert_eq!(
        kpi(&kpis, "period_contributed_to_savings").value.unwrap(),
        dec("60202.62")
    );
    assert_eq!(
        round_pct(kpi(&kpis, "period_contribution_rate").value.unwrap()),
        dec("68.15")
    );
    assert_eq!(
        kpi(&kpis, "cumulative_net_worth").value.unwrap(),
        dec("54780.35")
    );
}

#[test]
fn given_fixture_when_building_kpis_then_window_averages_and_rates_match() {
    let kpis = fixture_kpis();
    let six = MonthRange::last_n(month("2026-11"), 6);
    let twelve = MonthRange::last_n(month("2026-11"), 12);

    assert_eq!(
        round_pct(kpi_for_period(&kpis, "average_surplus", six).value.unwrap()),
        dec("6542.78")
    );
    assert_eq!(
        round_pct(
            kpi_for_period(&kpis, "average_spending", six)
                .value
                .unwrap()
        ),
        dec("8180.06")
    );
    assert_eq!(
        round_pct(kpi_for_period(&kpis, "average_income", six).value.unwrap()),
        dec("14722.83")
    );
    assert_eq!(
        round_pct(
            kpi_for_period(&kpis, "window_savings_rate", six)
                .value
                .unwrap()
        ),
        dec("44.44")
    );
    assert_eq!(
        round_pct(
            kpi_for_period(&kpis, "average_surplus", twelve)
                .value
                .unwrap()
        ),
        dec("5145.91")
    );
    assert_eq!(
        round_pct(
            kpi_for_period(&kpis, "window_savings_rate", twelve)
                .value
                .unwrap()
        ),
        dec("39.92")
    );
}

#[test]
fn given_fixture_when_building_kpis_then_positive_best_and_worst_match() {
    let kpis = fixture_kpis();

    let positive = kpi(&kpis, "positive_months");
    assert_eq!(positive.value.unwrap(), dec("8"));
    assert_eq!(positive.unit, KpiUnit::Count);

    assert_eq!(
        round_pct(kpi(&kpis, "positive_months_pct").value.unwrap()),
        dec("66.67")
    );

    let best = kpi(&kpis, "best_month");
    assert_eq!(best.value.unwrap(), dec("17880.10"));
    assert_eq!(best.period, Some(MonthRange::single(month("2026-08"))));

    let worst = kpi(&kpis, "worst_month");
    assert_eq!(worst.value.unwrap(), dec("-2614.10"));
    assert_eq!(worst.period, Some(MonthRange::single(month("2026-06"))));
}

#[test]
fn given_lifetime_fixture_when_building_kpis_then_f14_f15_f16_match() {
    let kpis = fixture_kpis();

    assert_eq!(
        kpi(&kpis, "total_income_all_time").value.unwrap(),
        dec("177565")
    );
    assert_eq!(
        kpi(&kpis, "salary_income_all_time").value.unwrap(),
        dec("147780")
    );
    assert_eq!(
        kpi(&kpis, "total_saved_all_time").value.unwrap(),
        dec("58034.09")
    );
    assert_eq!(
        round_pct(kpi(&kpis, "savings_rate_all_time").value.unwrap()),
        dec("39.27")
    );
    assert_eq!(
        round_pct(
            kpi(&kpis, "savings_rate_all_time_all_income")
                .value
                .unwrap()
        ),
        dec("32.68")
    );
}

#[test]
fn given_category_fixture_when_building_kpis_then_f17_totals_match() {
    let kpis = fixture_kpis();

    let expected = [
        ("spending_by_category_necesario", "17380.78"),
        ("spending_by_category_opcional", "17080.46"),
        ("spending_by_category_cultura", "2252.84"),
        ("spending_by_category_extraordinario", "12366.26"),
        ("spending_by_category_sin_categoria", "0"),
    ];
    let mut sum = dec("0");
    for (id, expected) in expected {
        let actual = kpi(&kpis, id).value.unwrap();
        assert_eq!(actual, dec(expected));
        sum += actual;
    }
    assert_eq!(sum, dec("49080.34"));

    assert_eq!(
        kpi(&kpis, "spending_by_category_opcional_all_time")
            .value
            .unwrap(),
        dec("43033.25")
    );
    assert_eq!(
        kpi(&kpis, "spending_by_category_extraordinario_all_time")
            .value
            .unwrap(),
        dec("28656.37")
    );
    assert_eq!(
        kpi(&kpis, "spending_by_category_cultura_all_time")
            .value
            .unwrap(),
        dec("90268.86")
    );
    assert_eq!(
        kpi(&kpis, "spending_by_category_necesario_all_time")
            .value
            .unwrap(),
        dec("36342.92")
    );
}

#[test]
fn given_portfolio_when_building_kpis_then_f18_f19_f26_match() {
    let kpis = fixture_kpis();

    assert_eq!(
        kpi(&kpis, "money_into_crypto").value.unwrap(),
        dec("4090.65")
    );
    assert_eq!(
        round_pct(kpi(&kpis, "portfolio_liquid_pct").value.unwrap()),
        dec("52.87")
    );
    assert_eq!(
        round_pct(kpi(&kpis, "portfolio_volatile_pct").value.unwrap()),
        dec("45.34")
    );
    assert_eq!(kpi(&kpis, "period_fees_paid").value.unwrap(), dec("123.45"));
    assert_eq!(kpi(&kpis, "fees_paid_lifetime").value.unwrap(), dec("500"));
}

#[test]
fn given_missing_liquid_data_when_building_kpis_then_emergency_coverage_unavailable() {
    let kpis = fixture_kpis();
    let emergency = kpi(&kpis, "emergency_coverage_months");

    assert!(!emergency.available);
    assert_eq!(emergency.value, None);
    assert_eq!(emergency.reason, Some(KpiUnavailableReason::NotModeled));
    assert_eq!(emergency.unit, KpiUnit::Months);
}

#[test]
fn given_fewer_than_three_months_when_building_kpis_then_window_kpis_unavailable() {
    let summaries = fixture_months();
    let one_month = summarize_window(&summaries[summaries.len() - 1..], 6);
    let lifetime = LifetimeTotals::empty();
    let portfolio = portfolio();
    let anchor = month("2026-11");

    let kpis = build_kpis(KpiInput {
        period: MonthRange::single(anchor),
        period_summary: &one_month,
        cumulative_net_worth: money("0"),
        window_6: &one_month,
        window_6_period: MonthRange::last_n(anchor, 6),
        window_12: &one_month,
        window_12_period: MonthRange::last_n(anchor, 12),
        lifetime: &lifetime,
        period_category_spending: &[],
        lifetime_category_spending: &[],
        portfolio: &portfolio,
        volatile_invested: money("0"),
        period_fees: money("0"),
        has_any_data: false,
    });

    let average = kpi_for_period(&kpis, "average_surplus", MonthRange::last_n(anchor, 6));
    assert!(!average.available);
    assert_eq!(
        average.reason,
        Some(KpiUnavailableReason::InsufficientHistory)
    );

    let total_income = kpi(&kpis, "total_income_all_time");
    assert!(!total_income.available);
    assert_eq!(total_income.value, None);
}

#[test]
fn given_kpis_when_serializing_unit_then_stable_names() {
    let kpis = fixture_kpis();
    let units: Vec<&str> = kpis.iter().map(|kpi| kpi.unit.as_str()).collect();
    assert!(units.contains(&"money_mxn"));
    assert!(units.contains(&"percent"));
    assert!(units.contains(&"count"));
    assert!(units.contains(&"months"));
}

#[test]
fn given_empty_window_type_when_used_as_period_summary_then_zeroed() {
    let empty = WindowSummary::empty(6);
    assert_eq!(empty.months_used, 0);
    assert_eq!(empty.surplus.amount, dec("0"));
}
