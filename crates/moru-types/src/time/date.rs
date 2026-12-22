//! Civil dates: the proleptic Gregorian calendar, years 1 to 9999.

use std::error::Error;
use std::fmt;

use super::civil::{civil_from_days, days_from_civil, days_in_month};

/// The first year a [`Date`] holds.
pub const MIN_YEAR: i32 = 1;
/// The last year a [`Date`] holds: four digits, as RFC 3339 and HTTP-date
/// write years.
pub const MAX_YEAR: i32 = 9999;
/// Days since 1970-01-01 of 0001-01-01 (Verified: GNU coreutils 9.7,
/// `date -u -d '0001-01-01' +%s` divided by 86 400, 2026-12-13).
const MIN_DAYS: i64 = -719_162;
/// Days since 1970-01-01 of 9999-12-31 (Verified: as `MIN_DAYS`).
const MAX_DAYS: i64 = 2_932_896;
const LAST_MONTH: u8 = 12;
/// Days in a week.
const DAYS_PER_WEEK: i64 = 7;
/// The index in [`WEEKDAYS`] of 1970-01-01, a Thursday (Verified: GNU
/// coreutils 9.7, `date -u -d '1970-01-01' +%A`, 2026-12-13).
const EPOCH_WEEKDAY: i64 = 3;
/// The weekdays from Monday, as ISO 8601 orders the week.
const WEEKDAYS: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

/// A date of the proleptic Gregorian calendar, as UTC uses it: the
/// Gregorian rules applied to every year, before 1582 too.
///
/// Stored as its day count since 1970-01-01, so ordering, equality and
/// day arithmetic are integer operations.
///
/// # Invariants
///
/// Between [`Date::MIN`] (0001-01-01) and [`Date::MAX`] (9999-12-31): the
/// year is within [`MIN_YEAR`]..=[`MAX_YEAR`] and the date exists (no 31
/// April, no 29 February in a common year). Ordering is chronological.
///
/// # Examples
///
/// ```
/// use moru_types::time::{Date, Weekday};
///
/// let date = Date::new(2000, 2, 29)?;
/// assert_eq!(date.days_since_epoch(), 11_016);
/// assert_eq!(Date::from_days_since_epoch(11_016)?, date);
/// assert_eq!(date.to_string(), "2000-02-29");
/// assert_eq!(date.weekday(), Weekday::Tuesday);
/// assert_eq!(date.add_days(1)?.to_string(), "2000-03-01");
/// # Ok::<(), moru_types::time::DateError>(())
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    days: i64,
}

/// A day of the week.
///
/// Not `#[non_exhaustive]`: there are seven, and a `match` over them is
/// meant to be exhaustive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

/// Why a [`Date`] could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DateError {
    /// The year is outside [`MIN_YEAR`]..=[`MAX_YEAR`].
    YearOutOfRange {
        /// The year given.
        year: i32,
    },
    /// The month is outside 1..=12.
    InvalidMonth {
        /// The month given.
        month: u8,
    },
    /// The day does not exist in that month.
    InvalidDay {
        /// The year given.
        year: i32,
        /// The month given.
        month: u8,
        /// The day given.
        day: u8,
    },
    /// The day count names a date outside the years a [`Date`] holds.
    DaysOutOfRange {
        /// The day count given.
        days: i64,
    },
    /// A date plus a number of days is outside the years a [`Date`]
    /// holds.
    AddDaysOutOfRange {
        /// The date added to.
        date: Date,
        /// The days added.
        days: i64,
    },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::YearOutOfRange { year } => write!(
                f,
                "date: year {year} is outside {MIN_YEAR} to {MAX_YEAR}; give a four-digit year"
            ),
            Self::InvalidMonth { month } => {
                write!(f, "date: month {month} is outside 1 to 12")
            }
            Self::InvalidDay { year, month, day } => {
                write!(f, "date: {year:04}-{month:02} has no day {day}")?;
                match days_in_month(i64::from(*year), i64::from(*month)) {
                    Some(last) => write!(f, "; it has days 1 to {last}"),
                    None => Ok(()),
                }
            }
            Self::DaysOutOfRange { days } => write!(
                f,
                "date: {days} days from 1970-01-01 is outside {MIN_DAYS} to {MAX_DAYS} \
                 (years {MIN_YEAR} to {MAX_YEAR})"
            ),
            Self::AddDaysOutOfRange { date, days } => write!(
                f,
                "date: {date} plus {days} days is outside {} to {}; \
                 move by fewer days or start from a nearer date",
                Date::MIN,
                Date::MAX
            ),
        }
    }
}

impl Error for DateError {}

impl Date {
    /// 0001-01-01, the earliest date.
    pub const MIN: Self = Self { days: MIN_DAYS };
    /// 9999-12-31, the latest date.
    pub const MAX: Self = Self { days: MAX_DAYS };

    /// The date `year`-`month`-`day`.
    ///
    /// # Errors
    ///
    /// [`DateError::YearOutOfRange`], [`DateError::InvalidMonth`] or
    /// [`DateError::InvalidDay`]. The first that applies is returned, in
    /// this order.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, DateError> {
        if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
            return Err(DateError::YearOutOfRange { year });
        }
        if !(1..=LAST_MONTH).contains(&month) {
            return Err(DateError::InvalidMonth { month });
        }
        days_from_civil(i64::from(year), i64::from(month), i64::from(day))
            .map(|days| Self { days })
            .ok_or(DateError::InvalidDay { year, month, day })
    }

    /// The date `days` after 1970-01-01 (before it when negative).
    ///
    /// # Errors
    ///
    /// [`DateError::DaysOutOfRange`] outside the years a [`Date`] holds.
    pub fn from_days_since_epoch(days: i64) -> Result<Self, DateError> {
        if !(MIN_DAYS..=MAX_DAYS).contains(&days) {
            return Err(DateError::DaysOutOfRange { days });
        }
        Ok(Self { days })
    }

    /// Days from 1970-01-01 to this date: negative before it.
    ///
    /// # Units
    ///
    /// Days of 86 400 seconds, as Unix time counts them.
    pub fn days_since_epoch(self) -> i64 {
        self.days
    }

    /// The (year, month, day) of the date.
    fn civil(self) -> (i32, u8, u8) {
        // A day count within MIN_DAYS..=MAX_DAYS gives a year of 1 to
        // 9999, a month of 1 to 12 and a day of 1 to 31, so each fits.
        let (year, month, day) = civil_from_days(self.days).unwrap_or((1, 1, 1));
        (
            i32::try_from(year).unwrap_or(MIN_YEAR),
            u8::try_from(month).unwrap_or(1),
            u8::try_from(day).unwrap_or(1),
        )
    }

    /// The year, [`MIN_YEAR`] to [`MAX_YEAR`].
    pub fn year(self) -> i32 {
        self.civil().0
    }

    /// The month, 1 (January) to 12.
    pub fn month(self) -> u8 {
        self.civil().1
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u8 {
        self.civil().2
    }

    /// The day of the week.
    pub fn weekday(self) -> Weekday {
        let index = (self.days + EPOCH_WEEKDAY).rem_euclid(DAYS_PER_WEEK);
        // rem_euclid by 7 is in 0..7, an index of WEEKDAYS.
        usize::try_from(index)
            .ok()
            .and_then(|index| WEEKDAYS.get(index).copied())
            .unwrap_or(Weekday::Monday)
    }

    /// The date `days` days later (earlier when negative).
    ///
    /// # Errors
    ///
    /// [`DateError::AddDaysOutOfRange`] when the result is before
    /// [`Date::MIN`] or after [`Date::MAX`].
    pub fn add_days(self, days: i64) -> Result<Self, DateError> {
        self.days
            .checked_add(days)
            .and_then(|sum| Self::from_days_since_epoch(sum).ok())
            .ok_or(DateError::AddDaysOutOfRange { date: self, days })
    }

    /// The number of days from `earlier` to `self`: negative when `self` is
    /// the earlier date.
    pub fn days_since(self, earlier: Self) -> i64 {
        // Both counts are within MIN_DAYS..=MAX_DAYS, so the difference
        // cannot overflow.
        self.days - earlier.days
    }
}

/// ISO 8601 / RFC 3339 `full-date`: `YYYY-MM-DD`. A width or precision in
/// the format string is ignored.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.civil();
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

/// `Date(YYYY-MM-DD)`: the civil date, not the day count it is stored
/// as.
impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Date({self})")
    }
}
