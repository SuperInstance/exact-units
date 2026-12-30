//! # exact-units
//!
//! **Exact rational unit conversion and dimensional checks — no float drift
//! on exact definitions.** Zero dependencies, `#![no_std]`,
//! `#![forbid(unsafe_code)]`. Conversion factors are reduced i128 rationals;
//! every operation is checked and overflow is a typed error, never silent.
//! The f64 path exists only for display and is marked approximate.
//!
//! This is a Round-2 R&D crate (v0.1.0) built against WIDE-IDEATION.md §2 row 7:
//! the incumbents (uom 0.38.0, dimensioned 0.8.0 last updated 2022-04-29 —
//! staleness measured via the crates.io API) are float/macro-based; this crate
//! is the exact-rational, checked, no_std alternative for the many units whose
//! definitions are exact (inch = 127/5000 m, pound = 473176473/10^9 kg, …).
//!
//! ```toml
//! [dependencies]
//! exact-units = "0.1"
//! ```
//!
//! Docs: <https://docs.rs/exact-units>.
//!
//! ## The one sentence you must not misread
//!
//! **Only the `ExactByDefinition` catalog entries are exact.** `psi` is
//! shipped as `ConventionalApprox` (6894.757 Pa, a rounded conventional
//! value). The float helpers (`to_f64`, `factor_to_base_f64`,
//! `convert_to_f64`) are approximate by construction. Exactness claims apply
//! to the rational path only.
//!
//! ## Quickstart
//!
//! ```
//! use exact_units::{Rational, Unit};
//! let inch = Unit::lookup("in").unwrap();
//! let metre = Unit::lookup("m").unwrap();
//! let factor = inch.factor_to(metre).unwrap(); // 127/5000
//! let twelve = Rational::new(12, 1).unwrap();
//! let metres = exact_units::convert_exact(twelve, "in", "m").unwrap();
//! assert_eq!(metres, Rational::new(381, 1250).unwrap()); // 0.3048 m
//! ```
//!
//! ## Module map
//!
//! | Module | What it holds |
//! |---|---|
//! | [`rational`] | checked i128 rationals (reduced, normalized) |
//! | [`dimension`] | i8 exponent vectors over the 7 SI base dimensions |
//! | [`mod@unit`] | the static catalog, lookup, factors, `convert_exact` |
//! | [`quantity`] | runtime-checked `Quantity` wrapper |
//! | [`constants`] | exact-by-definition physical constants |
//! | [`error`] | typed `ConversionError` |

#![no_std]
#![forbid(unsafe_code)]

pub mod constants;
pub mod dimension;
pub mod error;
pub mod quantity;
pub mod rational;
pub mod unit;

pub use crate::dimension::{
    Dimension, DIM_A, DIM_A_S, DIM_CD, DIM_CD_M2, DIM_K, DIM_KG, DIM_KG1_M2_S3_A2,
    DIM_KG1_M2_S4_A2, DIM_KG_M1_S2, DIM_KG_M2_S2, DIM_KG_M2_S2_A1, DIM_KG_M2_S2_A2, DIM_KG_M2_S3,
    DIM_KG_M2_S3_A1, DIM_KG_M2_S3_A2, DIM_KG_M_S2, DIM_KG_S2_A1, DIM_M, DIM_M2, DIM_M3, DIM_MOL,
    DIM_MOL_S1, DIM_M_S, DIM_S, DIM_S1,
};
pub use crate::error::ConversionError;
pub use crate::quantity::Quantity;
pub use crate::rational::Rational;
pub use crate::unit::{convert_exact, factor, Basis, Unit, UNITS};
