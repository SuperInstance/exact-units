//! Typed conversion errors.
//!
//! Every failure mode in the exact path is a typed value, never a panic or a
//! silent wrap. The error types are `Copy` and carry no heap allocation.

use crate::dimension::Dimension;
use core::fmt;

/// Errors returned by factor lookup, conversion, and rational arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionError {
    /// The symbol/name is not in the catalog.
    UnknownUnit,
    /// The two units have different dimensions; conversion is meaningless.
    DimensionMismatch {
        /// Dimension of the source unit.
        from: Dimension,
        /// Dimension of the target unit.
        to: Dimension,
    },
    /// Checked i128 (or i8 exponent) arithmetic overflowed. Never silent.
    Overflow,
    /// A rational was constructed with denominator zero.
    InvalidRational,
}

impl fmt::Display for ConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConversionError::UnknownUnit => f.write_str("unknown unit"),
            ConversionError::DimensionMismatch { from, to } => {
                write!(f, "dimension mismatch: {:?} vs {:?}", from, to)
            }
            ConversionError::Overflow => f.write_str("arithmetic overflow"),
            ConversionError::InvalidRational => f.write_str("invalid rational (den == 0)"),
        }
    }
}

impl ConversionError {
    /// Convenience predicate: true for [`ConversionError::DimensionMismatch`].
    pub const fn is_dimension_mismatch(&self) -> bool {
        matches!(self, ConversionError::DimensionMismatch { .. })
    }
}
