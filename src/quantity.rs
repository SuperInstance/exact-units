//! Runtime-checked quantity wrapper.
//!
//! A [`Quantity`] pairs a value with its catalog [`Unit`]. Dimension checks
//! happen at conversion time and return a typed
//! [`ConversionError::DimensionMismatch`] instead of panicking.
//!
//! # Why no generic `Quantity<D>` layer at 0.1.0
//!
//! A const-generic dimension layer (`Quantity<D: DimensionLike>`) would move
//! mismatches to compile time, but it forces every call site to thread type
//! parameters and to keep the dimension algebra `const`. For an embedded,
//! zero-dep catalog whose main failure mode is *runtime* unit strings coming
//! from input, runtime checks are the honest trade: one typed error variant,
//! no type-level machinery. The generic layer is a documented future option;
//! 0.1.0 keeps the crate usable without generics.

use crate::error::ConversionError;
use crate::rational::Rational;
use crate::unit::Unit;

/// A rational value expressed in a catalog unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quantity {
    unit: &'static Unit,
    value: Rational,
}

impl Quantity {
    /// Build a quantity: `value` expressed in `unit`.
    pub const fn of(unit: &'static Unit, value: Rational) -> Quantity {
        Quantity { unit, value }
    }

    /// The unit the value is expressed in.
    pub const fn unit(&self) -> &'static Unit {
        self.unit
    }

    /// The stored value (in `unit`).
    pub const fn value(&self) -> Rational {
        self.value
    }

    /// The dimension of the unit.
    pub const fn dimension(&self) -> crate::dimension::Dimension {
        self.unit.dimension
    }

    /// **Exact** conversion to `to`: returns the value in `to` as a reduced
    /// rational. Typed error on dimension mismatch, unknown unit (n/a here —
    /// units are references), or i128 overflow.
    ///
    /// ```
    /// use exact_units::{Quantity, Rational, Unit};
    /// let q = Quantity::of(Unit::lookup("mi").unwrap(), Rational::new(1, 1).unwrap());
    /// let km = q.convert_to(Unit::lookup("km").unwrap()).unwrap();
    /// assert_eq!(km, Rational::new(25_146, 15_625).unwrap()); // 1.609344 km
    /// assert!(q.convert_to(Unit::lookup("kg").unwrap()).is_err());
    /// ```
    pub fn convert_to(&self, to: &Unit) -> Result<Rational, ConversionError> {
        let f = self.unit.factor_to(to)?;
        self.value.checked_mul(&f).ok_or(ConversionError::Overflow)
    }

    /// **Approximate.** The stored value in `to` as an f64 (display only).
    pub fn convert_to_f64(&self, to: &Unit) -> Result<f64, ConversionError> {
        Ok(self.convert_to(to)?.to_f64())
    }

    /// **Approximate.** The value expressed in the SI base, as an f64.
    ///
    /// Lossy; never use for exact equality. Use [`Quantity::convert_to`] for
    /// exact work.
    pub fn to_f64(&self) -> f64 {
        self.value
            .checked_mul(&self.unit.factor_to_base())
            .map_or(f64::NAN, |r| r.to_f64())
    }
}
