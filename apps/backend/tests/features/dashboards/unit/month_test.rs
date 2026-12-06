use chrono::NaiveDate;

use spendly_backend::features::dashboards::domain::{
    DashboardsError, MAX_RANGE_MONTHS, Month, MonthRange,
};

fn date(value: &str) -> NaiveDate {
    value.parse().unwrap()
}

#[test]
fn given_month_2026_08_when_computing_boundaries_then_start_and_end_exclusive() {
    let month = Month::parse("2026-08").unwrap();

    assert_eq!(month.start(), date("2026-08-01"));
    assert_eq!(month.end_exclusive(), date("2026-09-01"));
    assert_eq!(month.last_day(), date("2026-08-31"));
    assert_eq!(month.to_string(), "2026-08");
}

#[test]
fn given_december_when_advancing_then_rolls_to_next_january() {
    let december = Month::parse("2026-12").unwrap();
    assert_eq!(december.next(), Month::parse("2027-01").unwrap());
    assert_eq!(december.previous(), Month::parse("2026-11").unwrap());
}

#[test]
fn given_leap_february_when_computing_boundaries_then_handles_29_days() {
    let february = Month::parse("2024-02").unwrap();
    assert_eq!(february.end_exclusive(), date("2024-03-01"));
    assert_eq!(february.last_day(), date("2024-02-29"));
}

#[test]
fn given_dates_when_checking_contains_then_includes_start_and_last_day_only() {
    let month = Month::parse("2026-08").unwrap();

    assert!(month.contains(date("2026-08-01")));
    assert!(month.contains(date("2026-08-31")));
    assert!(!month.contains(date("2026-09-01")));
    assert!(!month.contains(date("2026-07-31")));
}

#[test]
fn given_malformed_months_when_parsing_then_invalid_period() {
    for raw in ["2026-8", "2026-13", "26-08", "2026/08", "not-a-month", ""] {
        assert!(
            matches!(Month::parse(raw), Err(DashboardsError::InvalidPeriod(_))),
            "{raw} should be rejected"
        );
    }
}

#[test]
fn given_today_when_taking_last_complete_month_then_previous_calendar_month() {
    assert_eq!(
        Month::last_complete(date("2026-12-05")),
        Month::parse("2026-11").unwrap()
    );
    assert_eq!(
        Month::last_complete(date("2026-01-01")),
        Month::parse("2025-12").unwrap()
    );
}

#[test]
fn given_valid_range_when_building_then_iterates_inclusive_months() {
    let range = MonthRange::new(
        Month::parse("2026-01").unwrap(),
        Month::parse("2026-03").unwrap(),
    )
    .unwrap();

    assert_eq!(range.len(), 3);
    assert_eq!(
        range.months(),
        vec![
            Month::parse("2026-01").unwrap(),
            Month::parse("2026-02").unwrap(),
            Month::parse("2026-03").unwrap(),
        ]
    );
}

#[test]
fn given_from_after_to_when_building_range_then_invalid_period() {
    let result = MonthRange::new(
        Month::parse("2026-03").unwrap(),
        Month::parse("2026-01").unwrap(),
    );

    assert!(matches!(result, Err(DashboardsError::InvalidPeriod(_))));
}

#[test]
fn given_more_than_24_months_when_building_range_then_invalid_period() {
    let result = MonthRange::new(
        Month::parse("2024-01").unwrap(),
        Month::parse("2026-01").unwrap(),
    );

    assert!(matches!(result, Err(DashboardsError::InvalidPeriod(_))));
    assert_eq!(MAX_RANGE_MONTHS, 24);
}

#[test]
fn given_anchor_when_taking_last_n_then_range_ends_at_anchor() {
    let range = MonthRange::last_n(Month::parse("2026-11").unwrap(), 6);
    assert_eq!(range.from(), Month::parse("2026-06").unwrap());
    assert_eq!(range.to(), Month::parse("2026-11").unwrap());
    assert_eq!(range.len(), 6);
}

#[test]
fn given_future_month_when_comparing_then_flagged() {
    let current = Month::parse("2026-06").unwrap();
    assert!(Month::parse("2026-07").unwrap().is_future(current));
    assert!(!Month::parse("2026-06").unwrap().is_future(current));
    assert!(!Month::parse("2026-05").unwrap().is_future(current));
}
