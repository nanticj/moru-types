//! The rounding mode shared by [`decimal`](crate::decimal) and
//! [`time`](crate::time): how a value that falls between two representable
//! ones is resolved.
//!
//! Each mode is named for its direction. Each is a column of the summary
//! table in Java's `java.math.RoundingMode` documentation, which the tests
//! use as their reference, under Java's name: `UP` is
//! [`AwayFromZero`](Rounding::AwayFromZero), `DOWN`
//! [`TowardZero`](Rounding::TowardZero), `CEILING` and `FLOOR` the same,
//! `HALF_UP` [`HalfAwayFromZero`](Rounding::HalfAwayFromZero) and
//! `HALF_EVEN` [`HalfEven`](Rounding::HalfEven).

/// How a value between two representable neighbours is rounded.
///
/// "Ties" are values exactly halfway between the neighbours; the `Half*`
/// modes differ only on them.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rounding {
    /// Toward zero: drops the excess (truncation).
    TowardZero,
    /// Away from zero.
    AwayFromZero,
    /// Toward negative infinity.
    Floor,
    /// Toward positive infinity.
    Ceiling,
    /// To the nearest neighbour; a tie goes to the even one (banker's
    /// rounding).
    HalfEven,
    /// To the nearest neighbour; a tie goes away from zero.
    HalfAwayFromZero,
}

/// `numerator / denominator` rounded to an integer with `mode`, or `None`
/// when the denominator is zero or the quotient overflows (`i128::MIN / -1`).
pub(crate) fn div_round(numerator: i128, denominator: i128, mode: Rounding) -> Option<i128> {
    let quotient = numerator.checked_div(denominator)?;
    let remainder = numerator.checked_rem(denominator)?;
    if remainder == 0 {
        return Some(quotient);
    }
    let negative = (numerator < 0) != (denominator < 0);
    // |remainder| < |denominator| ≤ 2^127, so twice it fits in a u128.
    let twice_remainder = remainder.unsigned_abs() * 2;
    let divisor = denominator.unsigned_abs();
    let away = match mode {
        Rounding::TowardZero => false,
        Rounding::AwayFromZero => true,
        Rounding::Floor => negative,
        Rounding::Ceiling => !negative,
        Rounding::HalfEven => {
            twice_remainder > divisor || (twice_remainder == divisor && quotient % 2 != 0)
        }
        Rounding::HalfAwayFromZero => twice_remainder >= divisor,
    };
    if !away {
        return Some(quotient);
    }
    if negative {
        quotient.checked_sub(1)
    } else {
        quotient.checked_add(1)
    }
}
