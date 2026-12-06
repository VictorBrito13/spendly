use std::fmt;

use chrono::{Datelike, NaiveDate};

use super::error::DashboardsError;

/// A user-local calendar month (no UTC shifting of `DATE` values).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    year: i32,
    month: u32,
}

impl Month {
    pub fn new(year: i32, month: u32) -> Result<Self, DashboardsError> {
        if !(1..=12).contains(&month) {
            return Err(DashboardsError::InvalidPeriod(format!(
                "month must be between 01 and 12, got {month:02}"
            )));
        }
        if !(1..=9999).contains(&year) {
            return Err(DashboardsError::InvalidPeriod(format!(
                "year must be between 0001 and 9999, got {year:04}"
            )));
        }
        Ok(Self { year, month })
    }

    /// Parses the wire format `YYYY-MM`.
    pub fn parse(raw: &str) -> Result<Self, DashboardsError> {
        let trimmed = raw.trim();
        let (year, month) = trimmed.split_once('-').ok_or_else(|| {
            DashboardsError::InvalidPeriod(format!("month must use YYYY-MM, got {raw}"))
        })?;
        if year.len() != 4 || month.len() != 2 {
            return Err(DashboardsError::InvalidPeriod(format!(
                "month must use YYYY-MM, got {raw}"
            )));
        }
        let year = year.parse::<i32>().map_err(|_| {
            DashboardsError::InvalidPeriod(format!("month must use YYYY-MM, got {raw}"))
        })?;
        let month = month.parse::<u32>().map_err(|_| {
            DashboardsError::InvalidPeriod(format!("month must use YYYY-MM, got {raw}"))
        })?;
        Self::new(year, month)
    }

    pub fn from_date(date: NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
        }
    }

    pub const fn year(self) -> i32 {
        self.year
    }

    pub const fn month(self) -> u32 {
        self.month
    }

    pub fn start(self) -> NaiveDate {
        NaiveDate::from_ymd_opt(self.year, self.month, 1).unwrap_or(NaiveDate::MIN)
    }

    pub fn last_day(self) -> NaiveDate {
        self.end_exclusive().pred_opt().unwrap_or(NaiveDate::MAX)
    }

    pub fn end_exclusive(self) -> NaiveDate {
        self.next().start()
    }

    pub fn next(self) -> Self {
        self.advance(1)
    }

    pub fn previous(self) -> Self {
        self.advance(-1)
    }

    pub fn advance(self, months: i64) -> Self {
        let zero_based = i64::from(self.year) * 12 + i64::from(self.month - 1) + months;
        let year = zero_based.div_euclid(12);
        let month = zero_based.rem_euclid(12) as u32 + 1;
        Self {
            year: year as i32,
            month,
        }
    }

    pub fn contains(self, date: NaiveDate) -> bool {
        date >= self.start() && date < self.end_exclusive()
    }

    pub fn is_future(self, relative_to: Self) -> bool {
        self > relative_to
    }

    /// The most recent month that has fully elapsed relative to `today`.
    pub fn last_complete(today: NaiveDate) -> Self {
        Self::from_date(today).previous()
    }
}

impl fmt::Display for Month {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}", self.year, self.month)
    }
}

/// An inclusive range of calendar months. The API caps report ranges at 24 months.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthRange {
    from: Month,
    to: Month,
}

pub const MAX_RANGE_MONTHS: u32 = 24;

impl MonthRange {
    pub fn new(from: Month, to: Month) -> Result<Self, DashboardsError> {
        if from > to {
            return Err(DashboardsError::InvalidPeriod(
                "from must be on or before to".to_string(),
            ));
        }
        let range = Self { from, to };
        if range.len() > MAX_RANGE_MONTHS {
            return Err(DashboardsError::InvalidPeriod(format!(
                "range must not exceed {MAX_RANGE_MONTHS} months"
            )));
        }
        Ok(range)
    }

    pub fn single(month: Month) -> Self {
        Self {
            from: month,
            to: month,
        }
    }

    pub fn last_n(anchor: Month, months: u32) -> Self {
        let months = months.max(1);
        Self {
            from: anchor.advance(-i64::from(months - 1)),
            to: anchor,
        }
    }

    pub const fn from(self) -> Month {
        self.from
    }

    pub const fn to(self) -> Month {
        self.to
    }

    pub fn len(self) -> u32 {
        let start = i64::from(self.from.year) * 12 + i64::from(self.from.month - 1);
        let end = i64::from(self.to.year) * 12 + i64::from(self.to.month - 1);
        u32::try_from(end - start + 1).unwrap_or(u32::MAX)
    }

    /// A validated range always contains at least one month.
    pub const fn is_empty(self) -> bool {
        false
    }

    pub fn months(self) -> Vec<Month> {
        let mut months = Vec::with_capacity(self.len() as usize);
        let mut current = self.from;
        while current <= self.to {
            months.push(current);
            current = current.next();
        }
        months
    }

    pub fn start_date(self) -> NaiveDate {
        self.from.start()
    }

    pub fn end_exclusive(self) -> NaiveDate {
        self.to.end_exclusive()
    }
}
