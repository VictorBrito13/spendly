use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;

use spendly_backend::features::goals::domain::{
    GoalError, GoalStatus, NewContribution, build_contribution, compute_pace, compute_progress,
    mxn, validate_target,
};
use spendly_backend::shared::domain::money::{Currency, Money};

fn amount(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn date(value: &str) -> NaiveDate {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
}

fn at(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .unwrap()
        .with_timezone(&Utc)
}

#[test]
fn given_contributions_when_progress_computed_then_saved_and_remaining_are_exact() {
    let target = mxn(amount("10000.00"));
    let saved = mxn(amount("3500.00"));

    let progress = compute_progress(&target, &saved).unwrap();

    assert_eq!(progress.saved, saved);
    assert_eq!(progress.remaining, mxn(amount("6500.00")));
    assert_eq!(progress.ratio_bps, 3500);
    assert!(!progress.achieved);
}

#[test]
fn given_saved_at_or_above_target_when_progress_computed_then_achieved() {
    let target = mxn(amount("10000.00"));
    let saved = mxn(amount("12000.00"));

    let progress = compute_progress(&target, &saved).unwrap();

    assert!(progress.achieved);
    assert_eq!(progress.remaining, mxn(Decimal::ZERO));
    assert_eq!(progress.ratio_bps, 10_000);
}

#[test]
fn given_six_months_left_and_6000_remaining_when_pace_computed_then_required_monthly() {
    let target = mxn(amount("10000.00"));
    let saved = mxn(amount("4000.00"));
    let now = at("2026-12-07T12:00:00Z");

    let pace = compute_pace(&target, &saved, Some(date("2027-06-07")), now, now)
        .unwrap()
        .unwrap();

    assert_eq!(pace.months_left, 6);
    assert_eq!(pace.required_monthly, mxn(amount("1000.00")));
    assert!(pace.on_track);
}

#[test]
fn given_average_below_required_when_pace_computed_then_not_on_track() {
    let target = mxn(amount("12000.00"));
    let saved = mxn(amount("1000.00"));
    let created = at("2026-06-07T12:00:00Z");
    let now = at("2026-12-07T12:00:00Z");

    let pace = compute_pace(&target, &saved, Some(date("2027-06-07")), created, now)
        .unwrap()
        .unwrap();

    assert!(!pace.on_track);
    assert_eq!(pace.months_left, 6);
}

#[test]
fn given_no_target_date_when_pace_computed_then_none() {
    let now = at("2026-12-07T12:00:00Z");
    let pace = compute_pace(
        &mxn(amount("1000.00")),
        &mxn(amount("100.00")),
        None,
        now,
        now,
    )
    .unwrap();
    assert!(pace.is_none());
}

#[test]
fn given_zero_or_negative_target_when_validated_then_validation_error() {
    assert!(matches!(
        validate_target(&mxn(Decimal::ZERO)),
        Err(GoalError::Validation(_))
    ));
    assert!(matches!(
        validate_target(&mxn(Decimal::NEGATIVE_ONE)),
        Err(GoalError::Validation(_))
    ));
    assert!(matches!(
        validate_target(&Money::new(amount("10.001"), Currency::Mxn)),
        Err(GoalError::Validation(_))
    ));
}

#[test]
fn given_zero_or_future_contribution_when_built_then_validation_error() {
    let now = at("2026-12-07T12:00:00Z");
    let future = Utc
        .with_ymd_and_hms(2026, 12, 20, 0, 0, 0)
        .unwrap()
        .date_naive();

    let zero = build_contribution(
        uuid::Uuid::nil(),
        uuid::Uuid::nil(),
        NewContribution {
            amount: mxn(Decimal::ZERO),
            date: date("2026-12-01"),
            note: None,
        },
        now,
    );
    assert!(matches!(zero, Err(GoalError::Validation(_))));

    let future_result = build_contribution(
        uuid::Uuid::nil(),
        uuid::Uuid::nil(),
        NewContribution {
            amount: mxn(amount("100.00")),
            date: future,
            note: None,
        },
        now,
    );
    assert!(matches!(future_result, Err(GoalError::Validation(_))));
}

#[test]
fn given_an_archived_goal_entity_when_checked_then_inactive() {
    let now = at("2026-12-07T12:00:00Z");
    let goal = spendly_backend::features::goals::domain::Goal {
        id: uuid::Uuid::nil(),
        owner_id: uuid::Uuid::nil(),
        name: "Viaje".to_string(),
        target: mxn(amount("1000.00")),
        target_date: None,
        note: None,
        status: GoalStatus::Archived,
        created_at: now,
        updated_at: now,
        deleted_at: None,
    };
    assert!(!goal.is_active());
}
