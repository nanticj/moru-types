//! A count of seconds, milliseconds, microseconds or nanoseconds since the
//! Unix epoch, with its unit: the form exchange messages carry times in.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

use super::civil::SECONDS_PER_DAY;
use super::{Date, DateError};
use crate::rounding::{Rounding, div_round};

/// Nanoseconds in one second.
const NANOS_PER_SECOND: i128 = 1_000_000_000;

/// The unit of a [`Timestamp`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeUnit {
    /// Seconds.
    Seconds,
    /// Milliseconds.
    Millis,
    /// Microseconds.
    Micros,
    /// Nanoseconds.
    Nanos,
}

impl TimeUnit {
    /// Nanoseconds in one of this unit.
    fn nanos(self) -> i128 {
        match self {
            Self::Seconds => NANOS_PER_SECOND,
            Self::Millis => 1_000_000,
            Self::Micros => 1_000,
            Self::Nanos => 1,
        }
    }
}

/// Why a [`Timestamp`] conversion has no result.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampError {
    /// The value in the target unit is past the `i64` range.
    Overflow {
        /// The unit converted to.
        unit: TimeUnit,
    },
}

impl fmt::Display for TimestampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow {
                unit: TimeUnit::Seconds,
            } => f.write_str(
                "timestamp: the time in Seconds is past the i64 range; \
                 no unit holds it, so check where the value came from",
            ),
            Self::Overflow { unit } => write!(
                f,
                "timestamp: the time in {unit:?} is past the i64 range; use a coarser unit"
            ),
        }
    }
}

impl std::error::Error for TimestampError {}

/// A count of [`TimeUnit`]s since 1970-01-01T00:00:00 UTC in Unix time;
/// negative before it.
///
/// Unix time counts every day as
/// [`SECONDS_PER_DAY`](super::civil::SECONDS_PER_DAY) seconds and leap
/// seconds not at all, as exchange timestamps do: so it is not the number
/// of SI seconds elapsed since the epoch.
///
/// # Invariants
///
/// Equality, ordering and hashing compare the instant, not the unit:
/// 1 s equals 1000 ms and hashes alike, so timestamps in different units
/// order correctly together. Every `i64` value is valid in every unit.
///
/// # Examples
///
/// ```
/// use moru_types::rounding::Rounding;
/// use moru_types::time::{TimeUnit, Timestamp};
///
/// let event = Timestamp::new(1_765_584_000_123, TimeUnit::Millis);
/// let seconds = event.to_unit(TimeUnit::Seconds, Rounding::Floor)?;
/// assert_eq!(seconds.value(), 1_765_584_000);
/// assert!(seconds < event);
/// assert_eq!(event.date()?.to_string(), "2025-12-13");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Timestamp {
    value: i64,
    unit: TimeUnit,
}

impl Timestamp {
    /// `value` units since the Unix epoch.
    pub const fn new(value: i64, unit: TimeUnit) -> Self {
        Self { value, unit }
    }

    /// The count of units.
    pub const fn value(self) -> i64 {
        self.value
    }

    /// The unit of [`value`](Self::value).
    pub const fn unit(self) -> TimeUnit {
        self.unit
    }

    /// Nanoseconds since the epoch: exact, since an `i64` times 10^9 fits
    /// an `i128`.
    pub fn nanos_since_epoch(self) -> i128 {
        i128::from(self.value) * self.unit.nanos()
    }

    /// The instant `nanos` nanoseconds after the epoch (before it when
    /// negative) as a count of `unit`, rounded with `mode` when `unit` is
    /// coarser than a nanosecond.
    ///
    /// # Errors
    ///
    /// [`TimestampError::Overflow`] when the value in `unit` is past the
    /// `i64` range.
    pub fn from_nanos_since_epoch(
        nanos: i128,
        unit: TimeUnit,
        mode: Rounding,
    ) -> Result<Self, TimestampError> {
        div_round(nanos, unit.nanos(), mode)
            .and_then(|value| i64::try_from(value).ok())
            .map(|value| Self { value, unit })
            .ok_or(TimestampError::Overflow { unit })
    }

    /// The same instant in `unit`: exact to a finer unit, rounded with
    /// `mode` to a coarser one.
    ///
    /// # Errors
    ///
    /// [`TimestampError::Overflow`] when the value in `unit` is past the
    /// `i64` range.
    pub fn to_unit(self, unit: TimeUnit, mode: Rounding) -> Result<Self, TimestampError> {
        Self::from_nanos_since_epoch(self.nanos_since_epoch(), unit, mode)
    }

    /// The UTC date the instant falls on; an instant before the epoch
    /// falls on the day it is in, not the day after (`-1 s` is
    /// 1969-12-31).
    ///
    /// # Errors
    ///
    /// [`DateError::DaysOutOfRange`] when the date is outside the years
    /// [`Date`] holds.
    pub fn date(self) -> Result<Date, DateError> {
        let nanos_per_day = i128::from(SECONDS_PER_DAY) * NANOS_PER_SECOND;
        let days = self.nanos_since_epoch().div_euclid(nanos_per_day);
        // A unit is at most a second, so an i64 count of units is at most
        // 2^63 seconds and its day count fits an i64; the bound check is
        // Date's.
        let days = i64::try_from(days).unwrap_or(i64::MAX);
        Date::from_days_since_epoch(days)
    }

    /// Midnight UTC at the start of `date`, in `unit`.
    ///
    /// # Errors
    ///
    /// [`TimestampError::Overflow`] when the value in `unit` is past the
    /// `i64` range: in nanoseconds, a date before 1677-09-22 or after
    /// 2262-04-11 (`i64` nanoseconds span 1677-09-21T00:12:43.145224192Z to
    /// 2262-04-11T23:47:16.854775807Z).
    pub fn from_date(date: Date, unit: TimeUnit) -> Result<Self, TimestampError> {
        let seconds = i128::from(date.days_since_epoch()) * i128::from(SECONDS_PER_DAY);
        // Midnight is a whole second, so no unit up to a second rounds.
        Self::from_nanos_since_epoch(seconds * NANOS_PER_SECOND, unit, Rounding::TowardZero)
    }
}

impl PartialEq for Timestamp {
    fn eq(&self, other: &Self) -> bool {
        self.nanos_since_epoch() == other.nanos_since_epoch()
    }
}

impl Eq for Timestamp {}

impl PartialOrd for Timestamp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Timestamp {
    fn cmp(&self, other: &Self) -> Ordering {
        self.nanos_since_epoch().cmp(&other.nanos_since_epoch())
    }
}

impl Hash for Timestamp {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.nanos_since_epoch().hash(state);
    }
}
