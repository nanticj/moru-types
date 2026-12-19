//! Proleptic Gregorian calendar arithmetic on `i64` values, for
//! [`Date`](super::Date) and for parsers that range-check their own input
//! (an HTTP-date, a year outside what [`Date`](super::Date) holds).
//!
//! Every function checks its arguments and returns `None` outside the
//! range it is defined on, so no step can overflow.

/// Days in a 400-year Gregorian cycle.
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;
const YEARS_PER_CENTURY: i64 = 100;
/// Days from 0000-03-01 to 1970-01-01, so day 0 is the Unix epoch.
const EPOCH_SHIFT: i64 = 719_468;

/// Seconds in a day: Unix time counts every day as 86 400 seconds, with
/// no leap seconds.
pub const SECONDS_PER_DAY: i64 = 86_400;

/// The largest year magnitude [`days_from_civil`] accepts: 10^12. Every
/// intermediate value of the formula then stays below 10^15, far inside
/// `i64`, and every date [`civil_from_days`] returns is accepted back.
pub const MAX_CIVIL_YEAR: i64 = 1_000_000_000_000;

/// The largest day-count magnitude [`civil_from_days`] accepts: 2 × 10^14,
/// above the day of `i64::MAX` seconds (about 1.07 × 10^14), so any `i64`
/// count of seconds has a date, and below the days of [`MAX_CIVIL_YEAR`]
/// years.
pub const MAX_CIVIL_DAYS: i64 = 200_000_000_000_000;

/// Days in `month` (1 to 12) of `year`, or `None` for a month outside 1
/// to 12.
pub fn days_in_month(year: i64, month: i64) -> Option<i64> {
    match month {
        2 if is_leap(year) => Some(29),
        2 => Some(28),
        4 | 6 | 9 | 11 => Some(30),
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        _ => None,
    }
}

/// Gregorian leap year: divisible by 4, except centuries not divisible by
/// 400.
fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % YEARS_PER_CENTURY != 0 || year % YEARS_PER_ERA == 0)
}

/// Days since 1970-01-01 of the proleptic Gregorian date
/// `year`-`month`-`day`: negative before it.
///
/// `days_from_civil` of H. Hinnant, "chrono-Compatible Low-Level Date
/// Algorithms" (<https://howardhinnant.github.io/date_algorithms.html>),
/// counting years from March so the leap day ends the year.
///
/// Returns `None` when the year's magnitude is over [`MAX_CIVIL_YEAR`],
/// the month is outside 1 to 12 or the day does not exist in that month.
pub fn days_from_civil(year: i64, month: i64, day: i64) -> Option<i64> {
    if !(-MAX_CIVIL_YEAR..=MAX_CIVIL_YEAR).contains(&year)
        || !(1..=days_in_month(year, month)?).contains(&day)
    {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(YEARS_PER_ERA);
    let year_of_era = year - era * YEARS_PER_ERA;
    // Months from March: March is 0, February is 11.
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * DAYS_PER_ERA + day_of_era - EPOCH_SHIFT)
}

/// The (year, month, day) of `days` since 1970-01-01: `civil_from_days`
/// of the same source as [`days_from_civil`], its inverse.
///
/// Returns `None` when the magnitude of `days` is over
/// [`MAX_CIVIL_DAYS`].
pub fn civil_from_days(days: i64) -> Option<(i64, i64, i64)> {
    if !(-MAX_CIVIL_DAYS..=MAX_CIVIL_DAYS).contains(&days) {
        return None;
    }
    let shifted = days + EPOCH_SHIFT;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted - era * DAYS_PER_ERA;
    // The source's year-of-era formula: 1460 and 146096 are the last days
    // of the first 4- and 400-year spans, and 36524 is the first day after
    // the first 100-year span.
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * YEARS_PER_ERA;
    Some((if month <= 2 { year + 1 } else { year }, month, day))
}
