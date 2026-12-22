//! Exact parsing of decimal text, in the number grammar of RFC 8259 §6
//! (JSON): an optional `-`, an integer part without leading zeros, an
//! optional fraction and an optional exponent.

use std::fmt;

use super::{Decimal, MAX_SCALE, pow10};

/// Why text is not a [`Decimal`]. Positions are byte offsets in the input.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseDecimalError {
    /// The input is empty.
    Empty,
    /// A byte the grammar does not allow at this position (a `+` sign, a
    /// letter, a second `.`, a missing digit).
    UnexpectedByte {
        /// Offset of the byte.
        position: usize,
        /// The byte.
        byte: u8,
    },
    /// The input ends where the grammar needs a digit (after `-`, `.`,
    /// `e` or an exponent sign).
    UnexpectedEnd,
    /// An integer part that starts with `0` and has more digits.
    LeadingZero {
        /// Offset of the zero.
        position: usize,
    },
    /// The mantissa is past the `i128` range.
    OutOfRange {
        /// Offset of the digit, or of the exponent marker, that took it
        /// past the range.
        position: usize,
    },
    /// More digits after the point than [`MAX_SCALE`], once the exponent
    /// is applied.
    ScaleTooLarge {
        /// The scale the text has (saturated for absurd exponents).
        scale: i64,
    },
}

impl fmt::Display for ParseDecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("decimal: the input is empty; expected a number"),
            Self::UnexpectedByte { position, byte } => write!(
                f,
                "decimal: byte 0x{byte:02x} at offset {position} is not allowed there; \
                 expected digits with an optional '-', '.' fraction and exponent"
            ),
            Self::UnexpectedEnd => f.write_str("decimal: the input ends where a digit is required"),
            Self::LeadingZero { position } => write!(
                f,
                "decimal: leading zero at offset {position}; \
                 an integer part other than 0 starts with 1–9"
            ),
            Self::OutOfRange { position } => write!(
                f,
                "decimal: the mantissa is past the i128 range at offset {position}"
            ),
            Self::ScaleTooLarge { scale } => write!(
                f,
                "decimal: {scale} digits after the point is over the maximum {MAX_SCALE}"
            ),
        }
    }
}

impl std::error::Error for ParseDecimalError {}

/// Reads the input one byte at a time.
struct Cursor<'a> {
    input: &'a [u8],
    position: usize,
}

impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.get(self.position).copied()
    }

    /// Consumes `byte` if it is next.
    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.position += 1;
        }
        found
    }

    /// The next byte as a digit, consumed, or `None` if it is not one.
    fn digit(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        if !byte.is_ascii_digit() {
            return None;
        }
        self.position += 1;
        Some(byte - b'0')
    }

    /// The error for a missing digit at the current position.
    fn missing_digit(&self) -> ParseDecimalError {
        match self.peek() {
            Some(byte) => ParseDecimalError::UnexpectedByte {
                position: self.position,
                byte,
            },
            None => ParseDecimalError::UnexpectedEnd,
        }
    }
}

/// Adds one digit to `magnitude`, refusing a value past `limit`.
fn push_digit(
    magnitude: u128,
    digit: u8,
    limit: u128,
    position: usize,
) -> Result<u128, ParseDecimalError> {
    magnitude
        .checked_mul(10)
        .and_then(|shifted| shifted.checked_add(u128::from(digit)))
        .filter(|value| *value <= limit)
        .ok_or(ParseDecimalError::OutOfRange { position })
}

impl Decimal {
    /// Parses decimal text exactly, keeping its scale: `1.50` has mantissa
    /// 150 and scale 2. An exponent is applied exactly: `1.5e3` is 1500
    /// with scale 0, `15e-1` is 1.5 with scale 1. A zero takes any positive
    /// exponent (`0e999` is 0 with scale 0), but a negative one still adds
    /// to its scale, which is checked as for any other value: `0e-39` has
    /// scale 39 and is refused.
    ///
    /// # Errors
    ///
    /// A [`ParseDecimalError`] for text outside the grammar of RFC 8259 §6
    /// (a leading `+`, a leading zero, a `.` not between digits,
    /// trailing bytes), a mantissa past the `i128` range, or a scale over
    /// [`MAX_SCALE`]. Every digit before the exponent counts towards
    /// the mantissa, trailing zeros too: a mantissa past the range is refused
    /// even when a negative exponent would bring the value back within it.
    ///
    /// The text is read from left to right and the first error met is
    /// returned, so digits past the range are reported before a later byte
    /// that is not allowed. The exponent is applied, and the scale checked,
    /// only once the whole text fits the grammar.
    ///
    /// # Complexity
    ///
    /// One pass over the input.
    pub fn parse(input: &[u8]) -> Result<Self, ParseDecimalError> {
        if input.is_empty() {
            return Err(ParseDecimalError::Empty);
        }
        let mut cursor = Cursor { input, position: 0 };
        let negative = cursor.eat(b'-');
        let limit = if negative {
            i128::MIN.unsigned_abs()
        } else {
            i128::MAX.unsigned_abs()
        };

        let integer_start = cursor.position;
        let first = cursor.digit().ok_or_else(|| cursor.missing_digit())?;
        let mut magnitude = u128::from(first);
        if first == 0 && cursor.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Err(ParseDecimalError::LeadingZero {
                position: integer_start,
            });
        }
        while let Some(digit) = cursor.digit() {
            magnitude = push_digit(magnitude, digit, limit, cursor.position - 1)?;
        }

        let mut fraction_digits: i64 = 0;
        if cursor.eat(b'.') {
            let first = cursor.digit().ok_or_else(|| cursor.missing_digit())?;
            magnitude = push_digit(magnitude, first, limit, cursor.position - 1)?;
            fraction_digits = 1;
            while let Some(digit) = cursor.digit() {
                magnitude = push_digit(magnitude, digit, limit, cursor.position - 1)?;
                // Bounded by the input length; leading zeros after the
                // point do not grow the magnitude, so only the scale check
                // below limits them.
                fraction_digits = fraction_digits.saturating_add(1);
            }
        }

        let exponent_position = cursor.position;
        let mut exponent: i64 = 0;
        if cursor.eat(b'e') || cursor.eat(b'E') {
            let exponent_negative = !cursor.eat(b'+') && cursor.eat(b'-');
            let first = cursor.digit().ok_or_else(|| cursor.missing_digit())?;
            let mut value = i64::from(first);
            while let Some(digit) = cursor.digit() {
                // Saturates: any exponent this large puts the scale out of
                // range, which the check below reports.
                value = value.saturating_mul(10).saturating_add(i64::from(digit));
            }
            exponent = if exponent_negative { -value } else { value };
        }
        if let Some(byte) = cursor.peek() {
            return Err(ParseDecimalError::UnexpectedByte {
                position: cursor.position,
                byte,
            });
        }

        // Cannot fail: push_digit capped the magnitude at the sign's limit.
        let mantissa = if negative {
            0_i128.checked_sub_unsigned(magnitude)
        } else {
            i128::try_from(magnitude).ok()
        }
        .ok_or(ParseDecimalError::OutOfRange {
            position: exponent_position,
        })?;
        let scale = fraction_digits.saturating_sub(exponent);
        if scale > i64::from(MAX_SCALE) {
            return Err(ParseDecimalError::ScaleTooLarge { scale });
        }
        match u8::try_from(scale) {
            Ok(scale) => Ok(Self { mantissa, scale }),
            Err(_) => {
                let out_of_range = ParseDecimalError::OutOfRange {
                    position: exponent_position,
                };
                if mantissa == 0 {
                    return Ok(Self { mantissa, scale: 0 });
                }
                let shift = u32::try_from(scale.unsigned_abs()).map_err(|_| out_of_range)?;
                let mantissa = pow10(shift)
                    .and_then(|factor| mantissa.checked_mul(factor))
                    .ok_or(out_of_range)?;
                Ok(Self { mantissa, scale: 0 })
            }
        }
    }
}
