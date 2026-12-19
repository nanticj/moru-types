//! Why a decimal construction or operation has no result.

use std::fmt;

use super::MAX_SCALE;

/// Why a [`Decimal`](super::Decimal) construction or operation has no
/// result.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecimalError {
    /// A scale over [`MAX_SCALE`].
    ScaleTooLarge {
        /// The scale asked for or reached.
        scale: u32,
    },
    /// The mantissa of the result, or of an operand multiplied by a power of
    /// ten on the way, is past the `i128` range.
    Overflow,
    /// A division by zero.
    DivisionByZero,
    /// A rounding step that is zero or negative.
    NonPositiveStep,
}

impl fmt::Display for DecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ScaleTooLarge { scale } => write!(
                f,
                "decimal: scale {scale} is over the maximum {MAX_SCALE}; \
                 rescale the operands or round the result to fewer digits"
            ),
            Self::Overflow => f.write_str(
                "decimal: a mantissa, of the result or of an operand scaled up on \
                 the way, is past the i128 range; use smaller values or a \
                 smaller scale",
            ),
            Self::DivisionByZero => f.write_str("decimal: division by zero"),
            Self::NonPositiveStep => {
                f.write_str("decimal: the rounding step must be greater than zero")
            }
        }
    }
}

impl std::error::Error for DecimalError {}
