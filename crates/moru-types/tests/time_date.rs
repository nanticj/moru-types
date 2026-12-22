//! `time::Date`: day counts against a second implementation and a
//! day-by-day count over every date of years 1–9999, weekdays against
//! published examples and a second implementation, and the error paths.

use moru_types::time::{Date, DateError, Weekday};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Days since 1970-01-01 (Verified: GNU coreutils 9.7,
/// `date -u -d '<date> 00:00:00' +%s` divided by 86 400, 2026-12-13).
const REFERENCE_DAYS: [((i32, u8, u8), i64); 7] = [
    ((1970, 1, 1), 0),
    ((1969, 12, 31), -1),
    ((2000, 2, 29), 11_016),
    ((2026, 12, 13), 20_800),
    ((1600, 3, 1), -135_080),
    ((1, 1, 1), -719_162),
    ((9999, 12, 31), 2_932_896),
];

#[test]
fn test_date_day_counts_match_a_second_implementation() -> TestResult {
    for ((year, month, day), days) in REFERENCE_DAYS {
        let date = Date::new(year, month, day)?;
        assert_eq!(date.days_since_epoch(), days, "{date}");
        assert_eq!(Date::from_days_since_epoch(days)?, date, "{days}");
    }
    Ok(())
}

/// Days in each month of a common year, January first.
const COMMON_YEAR: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// Gregorian leap year: divisible by 4, and not by 100 unless by 400.
fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn month_length(year: i32, month: u8) -> u8 {
    let index = usize::from(month - 1);
    COMMON_YEAR[index] + u8::from(month == 2 && is_leap(year))
}

#[test]
fn test_date_matches_a_day_by_day_count_over_every_date() -> TestResult {
    // Every date from 0001-01-01 to 9999-12-31, enumerated by month
    // lengths rather than the day-number formula under test.
    let mut previous: Option<Date> = None;
    let mut count: i64 = 0;
    for year in 1..=9999 {
        for month in 1..=12 {
            for day in 1..=month_length(year, month) {
                let date = Date::new(year, month, day)?;
                assert_eq!(date.days_since(Date::MIN), count, "{year}-{month}-{day}");
                assert_eq!(
                    (date.year(), date.month(), date.day()),
                    (year, month, day),
                    "round trip of {date}"
                );
                if let Some(previous) = previous {
                    assert_eq!(previous.add_days(1)?, date, "{previous} + 1");
                    assert!(previous < date);
                }
                previous = Some(date);
                count += 1;
            }
        }
    }
    assert_eq!(previous, Some(Date::MAX));
    // 9999-12-31 has ordinal 3 652 059, counting 0001-01-01 as 1 (Verified:
    // Python 3.13.5, `datetime.date.toordinal`, 2026-12-19).
    assert_eq!(count, 3_652_059);
    Ok(())
}

#[test]
fn test_date_weekday_matches_references() -> TestResult {
    // Python documentation, `datetime.date.weekday`: "date(2002, 12, 4)
    // .weekday() == 2, a Wednesday"; `date.isocalendar`: 2003-12-29 is the
    // Monday of ISO week 1 of 2004.
    assert_eq!(Date::new(2002, 12, 4)?.weekday(), Weekday::Wednesday);
    assert_eq!(Date::new(2003, 12, 29)?.weekday(), Weekday::Monday);
    // ISO 8601: weeks run Monday to Sunday, so seven days later is the same
    // weekday, and the days in between run through all seven in order.
    let start = Date::new(2002, 12, 4)?;
    let order = [
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
    ];
    for (offset, expected) in (0..).zip(order) {
        assert_eq!(start.add_days(offset)?.weekday(), expected);
        assert_eq!(start.add_days(offset - 7 * 1000)?.weekday(), expected);
    }
    // Before 1970 the day count is negative (Verified: Python 3.13.5,
    // `datetime.date.weekday`, 2026-12-19).
    assert_eq!(Date::new(1969, 12, 28)?.weekday(), Weekday::Sunday);
    assert_eq!(Date::new(1, 1, 2)?.weekday(), Weekday::Tuesday);
    Ok(())
}

#[test]
fn test_date_rejects_what_does_not_exist() {
    for (year, month, day, expected) in [
        (0, 1, 1, DateError::YearOutOfRange { year: 0 }),
        (10_000, 1, 1, DateError::YearOutOfRange { year: 10_000 }),
        // The year is reported before the month, the month before the day.
        (0, 13, 32, DateError::YearOutOfRange { year: 0 }),
        (2026, 13, 32, DateError::InvalidMonth { month: 13 }),
        (2026, 0, 1, DateError::InvalidMonth { month: 0 }),
        (2026, 13, 1, DateError::InvalidMonth { month: 13 }),
        (-1, 1, 1, DateError::YearOutOfRange { year: -1 }),
        (
            2024,
            2,
            30,
            DateError::InvalidDay {
                year: 2024,
                month: 2,
                day: 30,
            },
        ),
        (
            2024,
            1,
            32,
            DateError::InvalidDay {
                year: 2024,
                month: 1,
                day: 32,
            },
        ),
        (
            2026,
            1,
            0,
            DateError::InvalidDay {
                year: 2026,
                month: 1,
                day: 0,
            },
        ),
        (
            2026,
            4,
            31,
            DateError::InvalidDay {
                year: 2026,
                month: 4,
                day: 31,
            },
        ),
        (
            2023,
            2,
            29,
            DateError::InvalidDay {
                year: 2023,
                month: 2,
                day: 29,
            },
        ),
        // 1900 is a century not divisible by 400: no leap day.
        (
            1900,
            2,
            29,
            DateError::InvalidDay {
                year: 1900,
                month: 2,
                day: 29,
            },
        ),
    ] {
        assert_eq!(Date::new(year, month, day), Err(expected));
    }
    for days in [-719_163, 2_932_897, i64::MIN, i64::MAX] {
        assert_eq!(
            Date::from_days_since_epoch(days),
            Err(DateError::DaysOutOfRange { days })
        );
    }
}

#[test]
fn test_date_messages_name_the_values() -> TestResult {
    assert_eq!(Date::new(1, 1, 1)?.to_string(), "0001-01-01");
    let day = DateError::InvalidDay {
        year: 2023,
        month: 2,
        day: 29,
    }
    .to_string();
    assert!(day.contains("2023-02") && day.contains("1 to 28"), "{day}");
    let year = DateError::YearOutOfRange { year: 0 }.to_string();
    assert!(year.contains("1 to 9999"), "{year}");
    assert!(
        DateError::InvalidMonth { month: 13 }
            .to_string()
            .contains("13")
    );
    let days = DateError::DaysOutOfRange { days: 3_000_000 }.to_string();
    assert!(
        days.contains("3000000") && days.contains("2932896"),
        "{days}"
    );
    Ok(())
}

#[test]
fn test_date_add_days_stops_at_the_range() -> TestResult {
    let out = |result: Result<Date, DateError>| {
        matches!(result, Err(DateError::AddDaysOutOfRange { .. }))
    };
    assert!(out(Date::MAX.add_days(1)));
    assert!(out(Date::MIN.add_days(-1)));
    assert!(out(Date::MIN.add_days(i64::MAX)));
    assert!(out(Date::MAX.add_days(i64::MIN)));
    // These sums are past the `i64` range too.
    assert!(out(Date::MIN.add_days(i64::MIN)));
    assert!(out(Date::MAX.add_days(i64::MAX)));
    assert_eq!(
        Date::MIN.add_days(Date::MAX.days_since(Date::MIN))?,
        Date::MAX
    );
    assert_eq!(
        Date::MAX.add_days(-Date::MAX.days_since(Date::MIN))?,
        Date::MIN
    );
    Ok(())
}

#[test]
fn test_date_add_days_error_names_the_date_and_days() {
    let error = Date::MAX.add_days(2);
    assert_eq!(
        error,
        Err(DateError::AddDaysOutOfRange {
            date: Date::MAX,
            days: 2
        })
    );
    let message = error.err().map(|e| e.to_string()).unwrap_or_default();
    assert!(
        message.contains("9999-12-31 plus 2 days") && message.contains("0001-01-01"),
        "{message}"
    );
}

#[test]
fn test_date_displays_as_iso_8601() -> TestResult {
    assert_eq!(Date::MIN.to_string(), "0001-01-01");
    assert_eq!(Date::MAX.to_string(), "9999-12-31");
    assert_eq!(Date::new(2024, 2, 9)?.to_string(), "2024-02-09");
    assert_eq!(format!("{:?}", Date::MIN), "Date(0001-01-01)");
    Ok(())
}
