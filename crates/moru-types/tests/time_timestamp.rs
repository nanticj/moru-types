//! `time::Timestamp`: unit conversions against closed forms, and the
//! `Date` conversions against the day counts of `tests/time_date.rs`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use moru_types::rounding::Rounding;
use moru_types::time::{Date, DateError, TimeUnit, Timestamp, TimestampError};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Seconds in a day.
const DAY: i64 = 86_400;

/// 2026-12-13 is day 20 800 since the epoch (Verified: GNU coreutils 9.7,
/// `date -u -d '2026-12-13 00:00:00' +%s` divided by 86 400, 2026-12-13;
/// the same reference as `tests/time_date.rs`).
const DAYS_2026_12_13: i64 = 20_800;

fn hash_of(value: Timestamp) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn ms(value: i64) -> Timestamp {
    Timestamp::new(value, TimeUnit::Millis)
}

#[test]
fn test_timestamp_coarser_unit_rounds_with_the_mode() -> TestResult {
    // 1.5 s and −1.5 s: floor and truncation differ below zero.
    let cases: [(i64, Rounding, i64); 8] = [
        (1_500, Rounding::Floor, 1),
        (1_500, Rounding::Ceiling, 2),
        (1_500, Rounding::TowardZero, 1),
        (1_500, Rounding::HalfEven, 2),
        (-1_500, Rounding::Floor, -2),
        (-1_500, Rounding::TowardZero, -1),
        (-1_500, Rounding::Ceiling, -1),
        (2_500, Rounding::HalfEven, 2),
    ];
    for (millis, mode, seconds) in cases {
        let converted = ms(millis).to_unit(TimeUnit::Seconds, mode)?;
        assert_eq!(converted.value(), seconds, "{millis} ms with {mode:?}");
        assert_eq!(converted.unit(), TimeUnit::Seconds);
    }
    let micros = Timestamp::new(1_500, TimeUnit::Micros);
    for (mode, millis) in [(Rounding::Floor, 1), (Rounding::Ceiling, 2)] {
        let converted = micros.to_unit(TimeUnit::Millis, mode)?;
        assert_eq!(converted.value(), millis, "1500 µs with {mode:?}");
    }
    Ok(())
}

#[test]
fn test_timestamp_finer_unit_is_exact_or_an_overflow() -> TestResult {
    let seconds = Timestamp::new(3, TimeUnit::Seconds);
    assert_eq!(
        seconds.to_unit(TimeUnit::Nanos, Rounding::Floor)?.value(),
        3_000_000_000
    );
    assert_eq!(
        seconds.to_unit(TimeUnit::Micros, Rounding::Floor)?.value(),
        3_000_000
    );
    let far = Timestamp::new(i64::MAX / 1_000 + 1, TimeUnit::Seconds);
    assert_eq!(
        far.to_unit(TimeUnit::Millis, Rounding::Floor),
        Err(TimestampError::Overflow {
            unit: TimeUnit::Millis
        })
    );
    let edge = Timestamp::new(i64::MAX / 1_000, TimeUnit::Seconds);
    assert_eq!(
        edge.to_unit(TimeUnit::Millis, Rounding::Floor)?.value(),
        i64::MAX / 1_000 * 1_000
    );
    Ok(())
}

#[test]
fn test_timestamp_compares_and_hashes_the_instant_across_units() {
    let second = Timestamp::new(1, TimeUnit::Seconds);
    assert_eq!(second, ms(1_000));
    assert_eq!(hash_of(second), hash_of(ms(1_000)));
    assert_eq!(second, Timestamp::new(1_000_000_000, TimeUnit::Nanos));
    assert!(ms(999) < second);
    assert!(Timestamp::new(1_000_001, TimeUnit::Micros) > second);
    assert_ne!(hash_of(second), hash_of(ms(1_001)));
    assert_ne!(second, ms(1_001));
}

#[test]
fn test_timestamp_from_nanos_rounds_both_sides_of_the_epoch() -> TestResult {
    let in_seconds =
        |nanos, mode| Timestamp::from_nanos_since_epoch(nanos, TimeUnit::Seconds, mode);
    assert_eq!(in_seconds(1_500_000_000, Rounding::Floor)?.value(), 1);
    assert_eq!(in_seconds(1_500_000_000, Rounding::Ceiling)?.value(), 2);
    assert_eq!(in_seconds(-1_500_000_000, Rounding::Floor)?.value(), -2);
    assert_eq!(
        in_seconds(-1_500_000_000, Rounding::TowardZero)?.value(),
        -1
    );
    let exact =
        Timestamp::from_nanos_since_epoch(-1_500_000_000, TimeUnit::Millis, Rounding::Floor)?;
    assert_eq!(exact.value(), -1_500);
    Ok(())
}

#[test]
fn test_timestamp_nanos_round_trip_in_every_unit() -> TestResult {
    for unit in [
        TimeUnit::Seconds,
        TimeUnit::Millis,
        TimeUnit::Micros,
        TimeUnit::Nanos,
    ] {
        for value in [0, 7, -7, i64::MAX, i64::MIN] {
            let stamp = Timestamp::new(value, unit);
            let again = Timestamp::from_nanos_since_epoch(
                stamp.nanos_since_epoch(),
                unit,
                Rounding::Floor,
            )?;
            assert_eq!(again.value(), value, "{value} in {unit:?}");
        }
    }
    assert_eq!(
        Timestamp::new(-3, TimeUnit::Micros).nanos_since_epoch(),
        -3_000
    );
    Ok(())
}

#[test]
fn test_timestamp_from_nanos_past_the_unit_range_is_an_overflow() -> TestResult {
    // 300 years: past the i64 nanosecond range (about 292 years).
    let far = i128::from(300 * 365 * DAY) * 1_000_000_000;
    assert_eq!(
        Timestamp::from_nanos_since_epoch(far, TimeUnit::Nanos, Rounding::Floor),
        Err(TimestampError::Overflow {
            unit: TimeUnit::Nanos
        })
    );
    assert!(Timestamp::from_nanos_since_epoch(far, TimeUnit::Micros, Rounding::Floor).is_ok());
    Ok(())
}

#[test]
fn test_timestamp_date_agrees_with_the_reference_day_count() -> TestResult {
    let midnight = Timestamp::new(DAYS_2026_12_13 * DAY, TimeUnit::Seconds);
    assert_eq!(midnight.date()?, Date::new(2026, 12, 13)?);
    let last_second = Timestamp::new(DAYS_2026_12_13 * DAY - 1, TimeUnit::Seconds);
    assert_eq!(last_second.date()?, Date::new(2026, 12, 12)?);
    // Before the epoch the day is the one the instant is in.
    assert_eq!(ms(-1).date()?, Date::new(1969, 12, 31)?);
    assert_eq!(
        Timestamp::new(i64::MAX, TimeUnit::Seconds).date(),
        Err(DateError::DaysOutOfRange {
            days: i64::MAX / DAY
        })
    );
    Ok(())
}

#[test]
fn test_timestamp_from_date_is_midnight_in_the_unit() -> TestResult {
    let date = Date::new(2026, 12, 13)?;
    let stamp = Timestamp::from_date(date, TimeUnit::Millis)?;
    assert_eq!(stamp.value(), DAYS_2026_12_13 * DAY * 1_000);
    assert_eq!(stamp.date()?, date);
    let late = Date::new(9999, 12, 31)?;
    assert_eq!(
        Timestamp::from_date(late, TimeUnit::Nanos),
        Err(TimestampError::Overflow {
            unit: TimeUnit::Nanos
        })
    );
    let early = Timestamp::from_date(Date::new(1969, 12, 31)?, TimeUnit::Seconds)?;
    assert_eq!(early.value(), -DAY);
    Ok(())
}

/// `i64` nanoseconds since the epoch span 1677-09-21T00:12:43.145224192Z to
/// 2262-04-11T23:47:16.854775807Z (Verified: Python 3, `divmod` of −2^63 and
/// 2^63 − 1 by 10^9 added to the epoch with `datetime`, 2026-12-17), so the
/// first and last midnights they hold are those of 1677-09-22 and
/// 2262-04-11.
#[test]
fn test_timestamp_from_date_in_nanos_holds_1677_09_22_to_2262_04_11() -> TestResult {
    let overflow = Err(TimestampError::Overflow {
        unit: TimeUnit::Nanos,
    });
    for (year, month, day) in [(1677, 9, 22), (2262, 4, 11)] {
        let date = Date::new(year, month, day)?;
        assert_eq!(Timestamp::from_date(date, TimeUnit::Nanos)?.date()?, date);
    }
    for (year, month, day) in [(1677, 9, 21), (2262, 4, 12)] {
        let date = Date::new(year, month, day)?;
        assert_eq!(Timestamp::from_date(date, TimeUnit::Nanos), overflow);
    }
    Ok(())
}

#[test]
fn test_timestamp_error_messages_name_the_unit() {
    let message = TimestampError::Overflow {
        unit: TimeUnit::Nanos,
    }
    .to_string();
    assert!(
        message.contains("Nanos") && message.contains("coarser"),
        "{message}"
    );
    // Seconds is the coarsest unit: there is none to suggest.
    let message = TimestampError::Overflow {
        unit: TimeUnit::Seconds,
    }
    .to_string();
    assert!(
        message.contains("Seconds") && !message.contains("coarser"),
        "{message}"
    );
}
