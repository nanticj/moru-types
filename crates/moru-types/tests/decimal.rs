//! `decimal` and `rounding`: parsing against the RFC 8259 §6 number
//! grammar, the rounding modes against Java's published table, and
//! arithmetic against closed forms.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use moru_types::decimal::{Decimal, DecimalError, MAX_SCALE, ParseDecimalError};
use moru_types::rounding::Rounding;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn dec(text: &str) -> Result<Decimal, ParseDecimalError> {
    Decimal::parse(text.as_bytes())
}

fn parts(text: &str) -> Result<(i128, u8), ParseDecimalError> {
    dec(text).map(|value| (value.mantissa(), value.scale()))
}

fn hash_of(value: Decimal) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// The modes, in the order of the columns of `JAVA_TABLE`.
const MODES: [Rounding; 6] = [
    Rounding::AwayFromZero,
    Rounding::TowardZero,
    Rounding::Ceiling,
    Rounding::Floor,
    Rounding::HalfAwayFromZero,
    Rounding::HalfEven,
];

/// Rounding to one digit, columns UP, DOWN, CEILING, FLOOR, HALF_UP and
/// HALF_EVEN (Java SE 21, `java.math.RoundingMode`, "Summary of Rounding
/// Operations Under Different Rounding Modes",
/// <https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/RoundingMode.html>,
/// read 2026-12-13).
const JAVA_TABLE: [(&str, [i128; 6]); 10] = [
    ("5.5", [6, 5, 6, 5, 6, 6]),
    ("2.5", [3, 2, 3, 2, 3, 2]),
    ("1.6", [2, 1, 2, 1, 2, 2]),
    ("1.1", [2, 1, 2, 1, 1, 1]),
    ("1.0", [1, 1, 1, 1, 1, 1]),
    ("-1.0", [-1, -1, -1, -1, -1, -1]),
    ("-1.1", [-2, -1, -1, -2, -1, -1]),
    ("-1.6", [-2, -1, -1, -2, -2, -2]),
    ("-2.5", [-3, -2, -2, -3, -3, -2]),
    ("-5.5", [-6, -5, -5, -6, -6, -6]),
];

#[test]
fn test_rounding_rescale_matches_the_java_table() -> TestResult {
    for (input, expected) in JAVA_TABLE {
        for (mode, want) in MODES.into_iter().zip(expected) {
            let rounded = dec(input)?.rescale(0, mode)?;
            assert_eq!(rounded.mantissa(), want, "{input} with {mode:?}");
            assert_eq!(rounded.scale(), 0);
        }
    }
    Ok(())
}

#[test]
fn test_rounding_divide_matches_the_java_table() -> TestResult {
    // The same table reached through division: input × 2 ÷ 2.
    for (input, expected) in JAVA_TABLE {
        let doubled = dec(input)?.checked_mul(dec("2")?)?;
        for (mode, want) in MODES.into_iter().zip(expected) {
            let quotient = doubled.checked_div(dec("2")?, 0, mode)?;
            assert_eq!(quotient.mantissa(), want, "{input} with {mode:?}");
        }
    }
    Ok(())
}

#[test]
fn test_decimal_zero_is_scale_zero_and_equals_every_zero() -> TestResult {
    assert_eq!((Decimal::ZERO.mantissa(), Decimal::ZERO.scale()), (0, 0));
    assert_eq!(Decimal::ZERO.to_string(), "0");
    for text in ["0", "0.000", "-0", "-0.0"] {
        assert_eq!(Decimal::parse(text.as_bytes())?, Decimal::ZERO, "{text}");
    }
    Ok(())
}

#[test]
fn test_decimal_parse_reads_the_grammar() -> TestResult {
    // Closed forms: digits after the point give the scale; an exponent
    // moves the point (RFC 8259 §6).
    let cases: [(&str, (i128, u8)); 13] = [
        ("0", (0, 0)),
        ("-0", (0, 0)),
        ("0.5", (5, 1)),
        ("1.50", (150, 2)),
        ("-0.001", (-1, 3)),
        ("1.5e3", (1500, 0)),
        ("15e-1", (15, 1)),
        ("1E+2", (100, 0)),
        ("1.25E-2", (125, 4)),
        ("0e999", (0, 0)),
        ("1e-38", (1, 38)),
        ("170141183460469231731687303715884105727", (i128::MAX, 0)),
        ("-170141183460469231731687303715884105728", (i128::MIN, 0)),
    ];
    for (text, expected) in cases {
        assert_eq!(parts(text)?, expected, "{text}");
    }
    assert_eq!(parts("0.00000000000000000000000000000000000001")?, (1, 38));
    Ok(())
}

#[test]
fn test_decimal_parse_rejects_text_outside_the_grammar() {
    use ParseDecimalError::{Empty, LeadingZero, UnexpectedByte, UnexpectedEnd};
    let byte = |position, byte| UnexpectedByte { position, byte };
    let cases: [(&str, ParseDecimalError); 18] = [
        ("", Empty),
        ("-", UnexpectedEnd),
        ("+1", byte(0, b'+')),
        ("1.", UnexpectedEnd),
        (".5", byte(0, b'.')),
        ("-.5", byte(1, b'.')),
        ("01", LeadingZero { position: 0 }),
        ("-00.5", LeadingZero { position: 1 }),
        ("1.2.3", byte(3, b'.')),
        ("1e", UnexpectedEnd),
        ("1e+", UnexpectedEnd),
        ("1e-x", byte(3, b'x')),
        ("1e+-5", byte(3, b'-')),
        // Would be past the range too, once the exponent is applied.
        ("2e38x", byte(4, b'x')),
        ("1x", byte(1, b'x')),
        (" 1", byte(0, b' ')),
        ("1 ", byte(1, b' ')),
        ("NaN", byte(0, b'N')),
    ];
    for (text, expected) in cases {
        assert_eq!(dec(text), Err(expected), "{text}");
    }
}

#[test]
fn test_decimal_parse_rejects_values_out_of_range() {
    use ParseDecimalError::{OutOfRange, ScaleTooLarge};
    let cases: [(&str, ParseDecimalError); 10] = [
        (
            "170141183460469231731687303715884105728",
            OutOfRange { position: 38 },
        ),
        (
            "-170141183460469231731687303715884105729",
            OutOfRange { position: 39 },
        ),
        (
            "1701411834604692317316873037158841057.28",
            OutOfRange { position: 39 },
        ),
        (
            "17014118346046923173168730371588410572.8",
            OutOfRange { position: 39 },
        ),
        // The digits are read before the byte that is not allowed.
        (
            "170141183460469231731687303715884105728x",
            OutOfRange { position: 38 },
        ),
        ("2e38", OutOfRange { position: 1 }),
        (
            "0.000000000000000000000000000000000000001",
            ScaleTooLarge { scale: 39 },
        ),
        ("1e-39", ScaleTooLarge { scale: 39 }),
        ("0e-39", ScaleTooLarge { scale: 39 }),
        (
            "0e-99999999999999999999999",
            ScaleTooLarge { scale: i64::MAX },
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(dec(text), Err(expected), "{text}");
    }
}

#[test]
fn test_decimal_format_round_trips_at_every_scale() -> TestResult {
    let mantissas = [0, 1, -1, 7, -500, 123_456_789, i128::MAX, i128::MIN];
    for scale in 0..=MAX_SCALE {
        for mantissa in mantissas {
            let value = Decimal::from_parts(mantissa, scale)?;
            let text = value.to_string();
            let parsed = dec(&text)?;
            assert!(parsed.same_representation(value), "{text}");
        }
    }
    Ok(())
}

#[test]
fn test_decimal_display_keeps_the_scale() -> TestResult {
    let cases: [((i128, u8), &str); 6] = [
        ((0, 0), "0"),
        ((0, 2), "0.00"),
        ((-50, 3), "-0.050"),
        ((5, 3), "0.005"),
        ((12_345, 2), "123.45"),
        ((-1, 0), "-1"),
    ];
    for ((mantissa, scale), expected) in cases {
        assert_eq!(Decimal::from_parts(mantissa, scale)?.to_string(), expected);
    }
    Ok(())
}

#[test]
fn test_decimal_from_parts_rejects_a_scale_over_the_maximum() {
    assert_eq!(
        Decimal::from_parts(1, MAX_SCALE + 1).map(Decimal::scale),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
}

#[test]
fn test_decimal_equality_is_numeric_across_scales() -> TestResult {
    let one = dec("1.0")?;
    let same = dec("1.000")?;
    assert_eq!(one, same);
    assert!(!one.same_representation(same));
    assert_eq!(hash_of(one), hash_of(same));
    assert_eq!(hash_of(dec("-120")?), hash_of(dec("-120.00")?));
    assert_ne!(dec("1.01")?, one);
    assert_ne!(hash_of(dec("1.01")?), hash_of(one));
    let ten_tenths = Decimal::from_parts(10, 1)?;
    assert!(!ten_tenths.same_representation(Decimal::from_parts(10, 2)?));
    assert!(!ten_tenths.same_representation(Decimal::from_parts(11, 1)?));
    Ok(())
}

#[test]
fn test_decimal_order_is_numeric_and_survives_overflowing_alignment() -> TestResult {
    assert!(dec("0.1")? < dec("0.25")?);
    assert!(dec("-1")? < dec("-0.5")?);
    assert!(dec("2")? > dec("1.99")?);
    assert!(dec("0.25")? > dec("0.1")?);
    assert!(dec("0.25")? < dec("0.3")?);
    // Aligning to scale 38 overflows; the sign decides.
    let tiny = Decimal::from_parts(1, MAX_SCALE)?;
    let max = Decimal::from_parts(i128::MAX, 0)?;
    let min = Decimal::from_parts(i128::MIN, 0)?;
    assert!(max > tiny);
    assert!(tiny < max);
    assert!(min < tiny);
    assert!(tiny > min);
    Ok(())
}

#[test]
fn test_decimal_add_and_sub_align_scales() -> TestResult {
    let sum = dec("1.5")?.checked_add(dec("0.25")?)?;
    assert!(sum.same_representation(dec("1.75")?));
    let difference = dec("0.1")?.checked_sub(dec("0.25")?)?;
    assert!(difference.same_representation(dec("-0.15")?));
    let max = Decimal::from_parts(i128::MAX, 0)?;
    assert_eq!(max.checked_add(dec("1")?), Err(DecimalError::Overflow));
    assert_eq!(max.checked_add(dec("0.1")?), Err(DecimalError::Overflow));
    let min = Decimal::from_parts(i128::MIN, 0)?;
    assert_eq!(min.checked_sub(dec("1")?), Err(DecimalError::Overflow));
    Ok(())
}

#[test]
fn test_decimal_mul_adds_scales() -> TestResult {
    let product = dec("1.5")?.checked_mul(dec("-0.25")?)?;
    assert!(product.same_representation(dec("-0.375")?));
    let wide = Decimal::from_parts(1, 20)?;
    let narrow = Decimal::from_parts(1, 19)?;
    assert_eq!(
        wide.checked_mul(narrow),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
    let max = Decimal::from_parts(i128::MAX, 0)?;
    assert_eq!(max.checked_mul(dec("2")?), Err(DecimalError::Overflow));
    Ok(())
}

#[test]
fn test_decimal_div_rounds_to_the_scale_asked_for() -> TestResult {
    let (one, two, three) = (dec("1")?, dec("2")?, dec("3")?);
    let third = one.checked_div(three, 4, Rounding::HalfEven)?;
    assert!(third.same_representation(dec("0.3333")?));
    let two_thirds = two.checked_div(three, 2, Rounding::HalfAwayFromZero)?;
    assert!(two_thirds.same_representation(dec("0.67")?));
    // 0.333…: an odd divisor and a remainder just under half.
    let nearest = one.checked_div(three, 0, Rounding::HalfAwayFromZero)?;
    assert!(nearest.same_representation(dec("0")?));
    // The scale of the divisor counts: 1 ÷ 0.25.
    let four = one.checked_div(dec("0.25")?, 0, Rounding::TowardZero)?;
    assert!(four.same_representation(dec("4")?));
    let minus = dec("-2")?;
    assert_eq!(minus.checked_div(three, 2, Rounding::Floor)?, dec("-0.67")?);
    assert_eq!(
        minus.checked_div(three, 2, Rounding::Ceiling)?,
        dec("-0.66")?
    );
    // A negative divisor: 1 ÷ −3 = −0.333…
    let minus_three = dec("-3")?;
    assert_eq!(
        one.checked_div(minus_three, 2, Rounding::Floor)?,
        dec("-0.34")?
    );
    assert_eq!(
        one.checked_div(minus_three, 2, Rounding::Ceiling)?,
        dec("-0.33")?
    );
    let exact = dec("1.5")?.checked_div(dec("0.5")?, 0, Rounding::TowardZero)?;
    assert!(exact.same_representation(three));
    // The power of ten goes on the divisor: 1e-10 ÷ 1 at scale 0.
    let small = Decimal::from_parts(1, 10)?;
    assert_eq!(small.checked_div(one, 0, Rounding::TowardZero)?, dec("0")?);
    assert_eq!(small.checked_div(one, 0, Rounding::AwayFromZero)?, one);
    Ok(())
}

#[test]
fn test_decimal_div_reports_errors() -> TestResult {
    let one = dec("1")?;
    // A zero dividend is exact at any scale, even when the power of ten the
    // scale needs (10^39 here) is past the i128 range.
    let zero = dec("0")?.checked_div(dec("0.5")?, MAX_SCALE, Rounding::HalfEven)?;
    assert!(zero.same_representation(Decimal::from_parts(0, MAX_SCALE)?));
    assert_eq!(
        one.checked_div(dec("0.00")?, 2, Rounding::HalfEven),
        Err(DecimalError::DivisionByZero)
    );
    assert_eq!(
        one.checked_div(one, MAX_SCALE + 1, Rounding::HalfEven),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
    let min = Decimal::from_parts(i128::MIN, 0)?;
    assert_eq!(
        min.checked_div(dec("-1")?, 0, Rounding::HalfEven),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        Decimal::from_parts(i128::MAX, 0)?.checked_div(one, 1, Rounding::HalfEven),
        Err(DecimalError::Overflow)
    );
    // The divisor 10 is scaled up by 10^38 here, past the `i128` range.
    assert_eq!(
        Decimal::from_parts(1, MAX_SCALE)?.checked_div(dec("10")?, 0, Rounding::HalfEven),
        Err(DecimalError::Overflow)
    );
    Ok(())
}

#[test]
fn test_decimal_rescale_widens_exactly_narrows_by_mode_and_is_checked() -> TestResult {
    let wider = dec("1.5")?.rescale(3, Rounding::TowardZero)?;
    assert!(wider.same_representation(dec("1.500")?));
    let max = Decimal::from_parts(i128::MAX, 0)?;
    let narrower = dec("1.2345")?.rescale(2, Rounding::HalfEven)?;
    assert!(narrower.same_representation(dec("1.23")?));
    let up = dec("1.2345")?.rescale(2, Rounding::Ceiling)?;
    assert!(up.same_representation(dec("1.24")?));
    // Between −1 and 0 the truncated quotient is 0 and has no sign.
    let below = dec("-0.4")?.rescale(0, Rounding::Floor)?;
    assert!(below.same_representation(dec("-1")?));
    let widest = dec("1")?.rescale(MAX_SCALE, Rounding::TowardZero)?;
    assert_eq!(widest.mantissa(), 10_i128.pow(38));
    assert_eq!(
        max.rescale(1, Rounding::TowardZero),
        Err(DecimalError::Overflow)
    );
    assert_eq!(
        wider.rescale(MAX_SCALE + 1, Rounding::TowardZero),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
    Ok(())
}

#[test]
fn test_decimal_round_to_step_takes_the_step_scale() -> TestResult {
    let price = dec("101.25")?;
    let tick = dec("0.5")?;
    let cases: [(Rounding, &str); 4] = [
        (Rounding::Floor, "101.0"),
        (Rounding::Ceiling, "101.5"),
        // 101.25 is 202.5 ticks: a tie.
        (Rounding::HalfEven, "101.0"),
        (Rounding::HalfAwayFromZero, "101.5"),
    ];
    for (mode, expected) in cases {
        assert_eq!(
            price.round_to_step(tick, mode)?.to_string(),
            expected,
            "{mode:?}"
        );
    }
    let negative = dec("-101.25")?.round_to_step(tick, Rounding::Floor)?;
    assert_eq!(negative.to_string(), "-101.5");
    let quantity = dec("7")?.round_to_step(dec("0.01")?, Rounding::TowardZero)?;
    assert_eq!(quantity.to_string(), "7.00");
    let lot = dec("0.0123")?.round_to_step(dec("0.005")?, Rounding::TowardZero)?;
    assert_eq!(lot.to_string(), "0.010");
    Ok(())
}

#[test]
fn test_decimal_round_to_step_reports_errors() -> TestResult {
    for step in ["0", "0.000", "-0.5"] {
        assert_eq!(
            dec("1")?.round_to_step(dec(step)?, Rounding::Floor),
            Err(DecimalError::NonPositiveStep),
            "{step}"
        );
    }
    let max = Decimal::from_parts(i128::MAX, 0)?;
    assert_eq!(
        max.round_to_step(dec("0.1")?, Rounding::Floor),
        Err(DecimalError::Overflow)
    );
    // `i128::MAX` is odd, so the next multiple of 2 is `i128::MAX + 1`.
    assert_eq!(
        max.round_to_step(dec("2")?, Rounding::Ceiling),
        Err(DecimalError::Overflow)
    );
    // The step is checked first, even when aligning would overflow.
    assert_eq!(
        max.round_to_step(dec("0.0")?, Rounding::Floor),
        Err(DecimalError::NonPositiveStep)
    );
    Ok(())
}

#[test]
fn test_decimal_errors_come_in_the_documented_order() -> TestResult {
    let large = Decimal::from_parts(i128::MAX, 20)?;
    // Scale 40 and a mantissa past i128: the scale is reported.
    assert_eq!(
        large.checked_mul(large),
        Err(DecimalError::ScaleTooLarge { scale: 40 })
    );
    let zero = Decimal::from_parts(0, MAX_SCALE)?;
    // A zero divisor at a scale over the maximum: the scale is reported.
    assert_eq!(
        large.checked_div(zero, MAX_SCALE + 1, Rounding::HalfEven),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
    // A zero divisor whose shift would overflow: the zero is reported.
    let max = Decimal::from_parts(i128::MAX, 0)?;
    assert_eq!(
        max.checked_div(zero, MAX_SCALE, Rounding::HalfEven),
        Err(DecimalError::DivisionByZero)
    );
    // A rescale past the maximum scale that would also overflow: the scale
    // is reported.
    assert_eq!(
        max.rescale(MAX_SCALE + 1, Rounding::HalfEven),
        Err(DecimalError::ScaleTooLarge { scale: 39 })
    );
    Ok(())
}

#[test]
fn test_decimal_errors_name_the_position_and_the_values() {
    let message = ParseDecimalError::LeadingZero { position: 4 }.to_string();
    assert!(message.contains("offset 4"), "{message}");
    let message = DecimalError::ScaleTooLarge { scale: 40 }.to_string();
    assert!(
        message.contains("40") && message.contains("38"),
        "{message}"
    );
}
