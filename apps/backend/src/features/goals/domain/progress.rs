use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::shared::domain::money::{Currency, Money};

use super::error::GoalError;

pub const BPS_DENOMINATOR: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub saved: Money,
    pub target: Money,
    pub remaining: Money,
    pub ratio_bps: u32,
    pub achieved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pace {
    pub months_left: u32,
    pub required_monthly: Money,
    pub average_monthly: Option<Money>,
    pub on_track: bool,
}

/// Rounds an MXN amount to 2 decimal places, half away from zero (the documented
/// goal rounding strategy). Adapters never round money.
pub fn round_mxn(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
}

pub fn compute_progress(target: &Money, saved: &Money) -> Result<Progress, GoalError> {
    if target.currency != saved.currency {
        return Err(GoalError::Internal);
    }

    let remaining_amount = (target.amount - saved.amount).max(Decimal::ZERO);
    let achieved = saved.amount >= target.amount;
    let ratio_bps = if target.amount.is_zero() {
        0
    } else {
        let ratio = saved.amount / target.amount * Decimal::from(BPS_DENOMINATOR);
        ratio
            .round_dp_with_strategy(0, RoundingStrategy::ToZero)
            .to_u32()
            .unwrap_or(BPS_DENOMINATOR)
            .min(BPS_DENOMINATOR)
    };

    Ok(Progress {
        saved: saved.clone(),
        target: target.clone(),
        remaining: Money::new(round_mxn(remaining_amount), target.currency),
        ratio_bps,
        achieved,
    })
}

/// Required monthly pace toward a deadline, using whole calendar months and an
/// injected `now`. Returns `None` when the goal has no target date.
pub fn compute_pace(
    target: &Money,
    saved: &Money,
    target_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<Option<Pace>, GoalError> {
    let Some(target_date) = target_date else {
        return Ok(None);
    };
    if target.currency != saved.currency {
        return Err(GoalError::Internal);
    }

    let remaining = (target.amount - saved.amount).max(Decimal::ZERO);
    let months_left = month_diff(now.date_naive(), target_date).max(1) as u32;
    let required = if remaining.is_zero() {
        Decimal::ZERO
    } else {
        round_mxn(remaining / Decimal::from(months_left))
    };

    let months_since_created = month_diff(created_at.date_naive(), now.date_naive()).max(1) as u32;
    let average = Money::new(
        round_mxn(saved.amount / Decimal::from(months_since_created)),
        target.currency,
    );
    let on_track = remaining.is_zero() || average.amount >= required;

    Ok(Some(Pace {
        months_left,
        required_monthly: Money::new(required, target.currency),
        average_monthly: Some(average),
        on_track,
    }))
}

fn month_diff(from: NaiveDate, to: NaiveDate) -> i32 {
    (to.year() - from.year()) * 12 + (to.month() as i32 - from.month() as i32)
}

pub fn mxn(amount: Decimal) -> Money {
    Money::new(amount, Currency::Mxn)
}
