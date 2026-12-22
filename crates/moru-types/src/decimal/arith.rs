//! Checked arithmetic on [`Decimal`]: every result is exact, or rounded
//! with a mode the caller names, or an error.

use super::{Decimal, DecimalError, MAX_SCALE, pow10};
use crate::rounding::{Rounding, div_round};

/// `mantissa × 10^shift`, or [`DecimalError::Overflow`].
fn shift_up(mantissa: i128, shift: u32) -> Result<i128, DecimalError> {
    pow10(shift)
        .and_then(|factor| mantissa.checked_mul(factor))
        .ok_or(DecimalError::Overflow)
}

/// Both mantissas at the larger of the two scales, and that scale.
fn align(left: Decimal, right: Decimal) -> Result<(i128, i128, u8), DecimalError> {
    let scale = left.scale.max(right.scale);
    let left_mantissa = shift_up(left.mantissa, u32::from(scale - left.scale))?;
    let right_mantissa = shift_up(right.mantissa, u32::from(scale - right.scale))?;
    Ok((left_mantissa, right_mantissa, scale))
}

/// Refuses a scale over [`MAX_SCALE`].
fn check_scale(scale: u8) -> Result<(), DecimalError> {
    if scale > MAX_SCALE {
        return Err(DecimalError::ScaleTooLarge {
            scale: u32::from(scale),
        });
    }
    Ok(())
}

impl Decimal {
    /// `self + rhs`, exact, at the larger of the two scales.
    ///
    /// # Errors
    ///
    /// [`DecimalError::Overflow`] when an aligned mantissa or the sum is
    /// past the `i128` range.
    pub fn checked_add(self, rhs: Self) -> Result<Self, DecimalError> {
        let (left, right, scale) = align(self, rhs)?;
        let mantissa = left.checked_add(right).ok_or(DecimalError::Overflow)?;
        Ok(Self { mantissa, scale })
    }

    /// `self − rhs`, exact, at the larger of the two scales.
    ///
    /// # Errors
    ///
    /// [`DecimalError::Overflow`] when an aligned mantissa or the
    /// difference is past the `i128` range.
    pub fn checked_sub(self, rhs: Self) -> Result<Self, DecimalError> {
        let (left, right, scale) = align(self, rhs)?;
        let mantissa = left.checked_sub(right).ok_or(DecimalError::Overflow)?;
        Ok(Self { mantissa, scale })
    }

    /// `self × rhs`, exact, at the sum of the two scales.
    ///
    /// # Errors
    ///
    /// [`DecimalError::ScaleTooLarge`] when the sum of the scales is over
    /// [`MAX_SCALE`] (rescale an operand first); otherwise
    /// [`DecimalError::Overflow`] when the product's mantissa is past the
    /// `i128` range. The first that applies is returned, in this order.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, DecimalError> {
        // Two scales of at most 38 sum to at most 76, within a u8.
        let scale = self.scale + rhs.scale;
        check_scale(scale)?;
        let mantissa = self
            .mantissa
            .checked_mul(rhs.mantissa)
            .ok_or(DecimalError::Overflow)?;
        Ok(Self { mantissa, scale })
    }

    /// `self ÷ rhs` at `scale` digits after the point, rounded with `mode`
    /// when the quotient has more; exact otherwise.
    ///
    /// # Errors
    ///
    /// [`DecimalError::ScaleTooLarge`] when `scale` is over [`MAX_SCALE`];
    /// [`DecimalError::DivisionByZero`] when `rhs` is zero;
    /// [`DecimalError::Overflow`] when the quotient, or the dividend or
    /// divisor multiplied by 10^|`scale` + `rhs.scale` − `self.scale`| (the
    /// dividend when that is not negative), is past the `i128` range. The
    /// first that applies is returned, in this order. The overflow can come
    /// from the operands even when the quotient fits: `1e-38 ÷ 10` at scale
    /// 0 multiplies the divisor by 10^38. A zero dividend divided by a
    /// nonzero `rhs` is zero at `scale`, never an overflow.
    pub fn checked_div(self, rhs: Self, scale: u8, mode: Rounding) -> Result<Self, DecimalError> {
        check_scale(scale)?;
        if rhs.mantissa == 0 {
            return Err(DecimalError::DivisionByZero);
        }
        if self.mantissa == 0 {
            // Zero at any scale is exact; shifting it could only overflow
            // the power of ten, not the value.
            return Ok(Self { mantissa: 0, scale });
        }
        // quotient × 10^scale = self.mantissa × 10^(scale + rhs.scale −
        // self.scale) ÷ rhs.mantissa; the power of ten goes on whichever
        // side keeps it a whole number.
        let shift = i32::from(scale) + i32::from(rhs.scale) - i32::from(self.scale);
        let (numerator, denominator) = if shift >= 0 {
            (shift_up(self.mantissa, shift.unsigned_abs())?, rhs.mantissa)
        } else {
            (self.mantissa, shift_up(rhs.mantissa, shift.unsigned_abs())?)
        };
        let mantissa = div_round(numerator, denominator, mode).ok_or(DecimalError::Overflow)?;
        Ok(Self { mantissa, scale })
    }

    /// The same value at `scale` digits after the point: exact when
    /// `scale` is not below the current one, rounded with `mode` otherwise.
    ///
    /// # Errors
    ///
    /// [`DecimalError::ScaleTooLarge`] when `scale` is over [`MAX_SCALE`];
    /// [`DecimalError::Overflow`] when the mantissa at the larger scale is
    /// past the `i128` range. The first that applies is returned, in this
    /// order.
    pub fn rescale(self, scale: u8, mode: Rounding) -> Result<Self, DecimalError> {
        check_scale(scale)?;
        let mantissa = if scale >= self.scale {
            shift_up(self.mantissa, u32::from(scale - self.scale))?
        } else {
            let divisor = shift_up(1, u32::from(self.scale - scale))?;
            div_round(self.mantissa, divisor, mode).ok_or(DecimalError::Overflow)?
        };
        Ok(Self { mantissa, scale })
    }

    /// The multiple of `step` that `self` rounds to with `mode`, at the
    /// scale of `step`: a price rounded to its tick size, a quantity to
    /// its lot step. `mode` rounds the number of steps, so
    /// [`Rounding::HalfEven`] sends a tie to the even multiple of `step`:
    /// 101.25 to step 0.5 is 202.5 steps and gives 101.0.
    ///
    /// # Errors
    ///
    /// [`DecimalError::NonPositiveStep`] when `step` is zero or negative;
    /// [`DecimalError::Overflow`] when the operands at a common scale, or
    /// the result, are past the `i128` range. The first that applies is
    /// returned, in this order.
    pub fn round_to_step(self, step: Self, mode: Rounding) -> Result<Self, DecimalError> {
        if step.mantissa <= 0 {
            return Err(DecimalError::NonPositiveStep);
        }
        let (value, step_at_scale, _) = align(self, step)?;
        let steps = div_round(value, step_at_scale, mode).ok_or(DecimalError::Overflow)?;
        let mantissa = steps
            .checked_mul(step.mantissa)
            .ok_or(DecimalError::Overflow)?;
        Ok(Self {
            mantissa,
            scale: step.scale,
        })
    }
}
