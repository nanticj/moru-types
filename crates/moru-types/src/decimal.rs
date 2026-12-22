//! Exact decimal numbers: an `i128` mantissa and a scale, parsed from text,
//! with checked arithmetic and step rounding, and no float on the way in or
//! out (repository `docs/design/architecture.md#decimal`).
//!
//! | Item | Purpose |
//! |---|---|
//! | [`Decimal`] | The number: [`Decimal::parse`], [`Decimal::from_parts`], arithmetic |
//! | [`ParseDecimalError`] | Why text is not a decimal, with the byte position |
//! | [`DecimalError`] | Why a construction or an operation has no result |

mod arith;
mod error;
mod parse;

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

pub use error::DecimalError;
pub use parse::ParseDecimalError;

/// The largest scale: digits after the decimal point. An `i128` holds every
/// 38-digit number, so `10^38` and every smaller magnitude fit.
///
/// A scale costs range: at scale `s` the magnitude is at most
/// 2^127 × 10^−s (the magnitude of `i128::MIN`), about 1.7 at scale 38.
/// Trailing zeros are digits of the mantissa too: `2.` followed by 38 zeros
/// (mantissa 2 × 10^38) does not fit, though its value is 2.
pub const MAX_SCALE: u8 = 38;

/// The radix of the scale.
const TEN: i128 = 10;

/// An exact decimal number: `mantissa × 10^−scale`.
///
/// # Invariants
///
/// The scale is at most [`MAX_SCALE`]. Equality, ordering and hashing are
/// numeric: `1.0` and `1.00` are equal and hash alike, though each keeps
/// its scale, which [`fmt::Display`] prints and
/// [`same_representation`](Self::same_representation) compares.
///
/// # Examples
///
/// ```
/// use moru_types::decimal::Decimal;
/// use moru_types::rounding::Rounding;
///
/// let price = Decimal::parse(b"101.25")?;
/// let tick = Decimal::parse(b"0.5")?;
/// assert_eq!(price.round_to_step(tick, Rounding::Floor)?.to_string(), "101.0");
/// assert_eq!(price, Decimal::parse(b"101.250")?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Decimal {
    mantissa: i128,
    scale: u8,
}

impl Decimal {
    /// Zero: mantissa 0, scale 0. Equal to every other zero (`0.00`, `-0`).
    pub const ZERO: Self = Self {
        mantissa: 0,
        scale: 0,
    };

    /// `mantissa × 10^−scale`.
    ///
    /// # Errors
    ///
    /// [`DecimalError::ScaleTooLarge`] when `scale` is over [`MAX_SCALE`].
    pub fn from_parts(mantissa: i128, scale: u8) -> Result<Self, DecimalError> {
        if scale > MAX_SCALE {
            return Err(DecimalError::ScaleTooLarge {
                scale: u32::from(scale),
            });
        }
        Ok(Self { mantissa, scale })
    }

    /// The integer the number holds; its value is `mantissa × 10^−scale`.
    pub fn mantissa(self) -> i128 {
        self.mantissa
    }

    /// The number of digits after the decimal point.
    pub fn scale(self) -> u8 {
        self.scale
    }

    /// Whether both the value and the scale are equal: `1.0` and `1.00`
    /// are equal (`==`) but not the same representation.
    pub fn same_representation(self, other: Self) -> bool {
        self.mantissa == other.mantissa && self.scale == other.scale
    }

    /// The same value with trailing zeros of the fraction removed: the one
    /// representation every equal value shares.
    fn normalized(self) -> Self {
        let mut mantissa = self.mantissa;
        let mut scale = self.scale;
        while scale > 0 && mantissa % TEN == 0 {
            mantissa /= TEN;
            scale -= 1;
        }
        Self { mantissa, scale }
    }
}

/// `10^exponent`, or `None` past the `i128` range.
fn pow10(exponent: u32) -> Option<i128> {
    TEN.checked_pow(exponent)
}

/// Compares `small_mantissa × 10^shift` with `mantissa`, where the first
/// side may not fit an `i128`: then its magnitude is past every `i128`, so
/// its sign decides.
fn cmp_shifted(small_mantissa: i128, shift: u8, mantissa: i128) -> Ordering {
    match pow10(u32::from(shift)).and_then(|factor| small_mantissa.checked_mul(factor)) {
        Some(shifted) => shifted.cmp(&mantissa),
        None if small_mantissa > 0 => Ordering::Greater,
        None => Ordering::Less,
    }
}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.scale.cmp(&other.scale) {
            Ordering::Equal => self.mantissa.cmp(&other.mantissa),
            Ordering::Less => cmp_shifted(self.mantissa, other.scale - self.scale, other.mantissa),
            Ordering::Greater => {
                cmp_shifted(other.mantissa, self.scale - other.scale, self.mantissa).reverse()
            }
        }
    }
}

impl Hash for Decimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let normalized = self.normalized();
        normalized.mantissa.hash(state);
        normalized.scale.hash(state);
    }
}

impl fmt::Display for Decimal {
    /// The number with exactly `scale` digits after the point: `-0.050`
    /// for mantissa −50 and scale 3. A width or precision in the format
    /// string is ignored.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digits = self.mantissa.unsigned_abs().to_string();
        let scale = usize::from(self.scale);
        if self.mantissa < 0 {
            f.write_str("-")?;
        }
        if scale == 0 {
            return f.write_str(&digits);
        }
        let (integer, fraction) = if digits.len() > scale {
            digits.split_at(digits.len() - scale)
        } else {
            ("0", digits.as_str())
        };
        f.write_str(integer)?;
        f.write_str(".")?;
        for _ in fraction.len()..scale {
            f.write_str("0")?;
        }
        f.write_str(fraction)
    }
}
