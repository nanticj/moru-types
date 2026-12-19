//! `time::civil`: the calendar arithmetic past the years `Date` holds, at
//! the limits of its range, and the inputs it refuses.

use moru_types::time::civil::{
    MAX_CIVIL_DAYS, MAX_CIVIL_YEAR, SECONDS_PER_DAY, civil_from_days, days_from_civil,
    days_in_month,
};

/// Days since 1970-01-01 of 9999-12-31 (Verified: GNU coreutils 9.7,
/// `date -u -d '9999-12-31' +%s` divided by 86 400, the reference of
/// `tests/time_date.rs`); the day after is 10000-01-01.
const DAYS_9999_12_31: i64 = 2_932_896;
/// Days since 1970-01-01 of 0001-01-01 (Verified: as `DAYS_9999_12_31`);
/// the day before is 0000-12-31, year 0 being 1 BC in the proleptic
/// calendar.
const DAYS_0001_01_01: i64 = -719_162;

#[test]
fn test_civil_continues_past_the_four_digit_years() {
    assert_eq!(days_from_civil(10_000, 1, 1), Some(DAYS_9999_12_31 + 1));
    assert_eq!(civil_from_days(DAYS_9999_12_31 + 1), Some((10_000, 1, 1)));
    assert_eq!(days_from_civil(0, 12, 31), Some(DAYS_0001_01_01 - 1));
    assert_eq!(civil_from_days(DAYS_0001_01_01 - 1), Some((0, 12, 31)));
    // Year 0 is divisible by 400: a leap year.
    assert_eq!(days_in_month(0, 2), Some(29));
    assert_eq!(days_in_month(-100, 2), Some(28));
}

#[test]
fn test_civil_round_trips_at_the_limits() -> Result<(), String> {
    let last_second_day = i64::MAX.div_euclid(SECONDS_PER_DAY);
    let first_second_day = i64::MIN.div_euclid(SECONDS_PER_DAY);
    for days in [
        MAX_CIVIL_DAYS,
        -MAX_CIVIL_DAYS,
        last_second_day,
        first_second_day,
        0,
    ] {
        let (year, month, day) = civil_from_days(days).ok_or(format!("no date for {days}"))?;
        assert_eq!(days_from_civil(year, month, day), Some(days), "{days}");
    }
    Ok(())
}

/// The Gregorian calendar repeats every 400 years of 146 097 days, so
/// 1970 + 400k years after 1970-01-01 is day 146 097k: a closed form that
/// reaches the year limit, past the days `civil_from_days` accepts.
#[test]
fn test_civil_days_follow_the_400_year_cycle_to_the_year_limit() {
    for cycles in [1_i64, -1, 2_499_999_995, -2_500_000_004] {
        let year = 1970 + 400 * cycles;
        assert!(year.abs() <= MAX_CIVIL_YEAR, "{year}");
        assert_eq!(
            days_from_civil(year, 1, 1),
            Some(146_097 * cycles),
            "{year}"
        );
    }
    // ±10^12 is divisible by 400, so 29 February exists at both limits.
    assert!(days_from_civil(MAX_CIVIL_YEAR, 2, 29).is_some());
    assert!(days_from_civil(-MAX_CIVIL_YEAR, 2, 29).is_some());
}

#[test]
fn test_civil_refuses_out_of_range_input() {
    assert_eq!(civil_from_days(MAX_CIVIL_DAYS + 1), None);
    assert_eq!(civil_from_days(-MAX_CIVIL_DAYS - 1), None);
    assert_eq!(civil_from_days(i64::MIN), None);
    assert_eq!(days_from_civil(MAX_CIVIL_YEAR + 1, 1, 1), None);
    assert_eq!(days_from_civil(-MAX_CIVIL_YEAR - 1, 1, 1), None);
    assert_eq!(days_from_civil(i64::MAX, 1, 1), None);
    for (year, month, day) in [
        (2026, 0, 1),
        (2026, 13, 1),
        (2026, 1, 0),
        (2026, 1, 32),
        (2026, 4, 31),
        (2023, 2, 29),
        (1900, 2, 29),
        (2026, i64::MIN, 1),
        (2026, 1, i64::MAX),
    ] {
        assert_eq!(
            days_from_civil(year, month, day),
            None,
            "{year}-{month}-{day}"
        );
    }
    assert_eq!(days_in_month(2026, 0), None);
    assert_eq!(days_in_month(2026, 13), None);
}
