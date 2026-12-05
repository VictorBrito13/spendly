use std::str::FromStr;

use rust_decimal::Decimal;

use spendly_backend::features::dashboards::domain::{
    Month, MonthSummary, MonthTotals, summarize_month,
};
use spendly_backend::shared::domain::money::{Currency, Money};

pub fn dec(value: &str) -> Decimal {
    Decimal::from_str(value).unwrap()
}

pub fn money(value: &str) -> Money {
    Money::new(dec(value), Currency::Mxn)
}

pub fn month(value: &str) -> Month {
    Month::parse(value).unwrap()
}

struct MonthFixture {
    month: &'static str,
    income: &'static str,
    real_spending: &'static str,
    non_real_spending: &'static str,
    contributed: &'static str,
}

/// Twelve complete months ending Nov 2026. Totals reproduce the workbook
/// fixtures: 6m income 88337.00 / spending 49080.34 / contributed 60202.62;
/// 12m income 154705.00 / spending 92954.12 / contributed 79848.30,
/// 8 positive months, best Aug 17880.10, worst Jun -2614.10.
const FIXTURE_MONTHS: [MonthFixture; 12] = [
    MonthFixture {
        month: "2025-12",
        income: "12000",
        real_spending: "2000",
        non_real_spending: "0",
        contributed: "10000",
    },
    MonthFixture {
        month: "2026-01",
        income: "12000",
        real_spending: "3000",
        non_real_spending: "0",
        contributed: "9645.68",
    },
    MonthFixture {
        month: "2026-02",
        income: "10000",
        real_spending: "12000",
        non_real_spending: "0",
        contributed: "0",
    },
    MonthFixture {
        month: "2026-03",
        income: "12000",
        real_spending: "4000",
        non_real_spending: "0",
        contributed: "0",
    },
    MonthFixture {
        month: "2026-04",
        income: "10000",
        real_spending: "11500",
        non_real_spending: "0",
        contributed: "0",
    },
    MonthFixture {
        month: "2026-05",
        income: "10368",
        real_spending: "11373.78",
        non_real_spending: "0",
        contributed: "0",
    },
    MonthFixture {
        month: "2026-06",
        income: "10000",
        real_spending: "12614.10",
        non_real_spending: "5355.00",
        contributed: "0",
    },
    MonthFixture {
        month: "2026-07",
        income: "12000",
        real_spending: "6000",
        non_real_spending: "0",
        contributed: "10000",
    },
    MonthFixture {
        month: "2026-08",
        income: "24831",
        real_spending: "6950.90",
        non_real_spending: "0",
        contributed: "20052.12",
    },
    MonthFixture {
        month: "2026-09",
        income: "12000",
        real_spending: "5000",
        non_real_spending: "0",
        contributed: "10000",
    },
    MonthFixture {
        month: "2026-10",
        income: "12000",
        real_spending: "4000",
        non_real_spending: "0",
        contributed: "10000",
    },
    MonthFixture {
        month: "2026-11",
        income: "17506",
        real_spending: "14515.34",
        non_real_spending: "1615.53",
        contributed: "10150.50",
    },
];

pub fn fixture_months() -> Vec<MonthSummary> {
    let mut cumulative = Money::zero(Currency::Mxn);
    FIXTURE_MONTHS
        .iter()
        .map(|fixture| {
            let totals = MonthTotals {
                month: month(fixture.month),
                income: money(fixture.income),
                real_spending: money(fixture.real_spending),
                non_real_spending: money(fixture.non_real_spending),
                has_data: true,
            };
            let summary = summarize_month(totals, cumulative.clone(), money(fixture.contributed));
            cumulative = spendly_backend::features::dashboards::domain::mxn(
                summary.cumulative_net_worth.amount,
            );
            summary
        })
        .collect()
}
