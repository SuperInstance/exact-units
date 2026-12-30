//! Physical constants that are **exact by definition**.
//!
//! These are not catalog units (they are not convertible quantities in the
//! unit system); they are exposed so callers can compose exact chains.

use crate::rational::Rational;

/// Speed of light in vacuum in m/s: exactly 299792458.
///
/// Exact by definition: the SI metre is defined via c (1983).
///
/// ```
/// use exact_units::constants::C_M_PER_S;
/// assert_eq!(C_M_PER_S, exact_units::Rational::from_i128(299_792_458));
/// ```
pub const C_M_PER_S: Rational = Rational::from_i128(299_792_458);

/// Standard gravity in m/s^2: exactly 9.80665 (196133/20000 reduced).
///
/// Exact by definition (conventional value fixed by the 3rd CGPM, 1901).
pub const STANDARD_GRAVITY_M_S2: Rational = match Rational::new(980_665, 100_000) {
    Some(r) => r,
    None => Rational::ZERO,
};
