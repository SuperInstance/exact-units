//! Static unit catalog with exact rational factors to the SI base.
//!
//! Every entry stores:
//! - the dimension vector ([`Dimension`]),
//! - the factor to the SI base as a **reduced** i128 rational
//!   (`value_base = value * num / den`),
//! - a [`Basis`] label: `ExactByDefinition` or `ConventionalApprox`,
//! - a short provenance note.
//!
//! Lookup is a linear scan of a static table (no allocation, no hash).
//! Matching is **case-sensitive** and tries symbols first, then names.
//!
//! # Catalog scope (0.1.0)
//!
//! - SI prefixes **femto … tera** (f, p, n, µ/u, m, k, M, G, T) applied to the
//!   seven base-unit symbols (m, g, s, A, K, mol, cd) and to liter (l).
//!   `kg` is kilo+gram, the SI base unit of mass; gram is stored as 1/1000 kg.
//! - Bare SI base units, 19 bare SI derived units (N … kat),
//!   non-SI units accepted for use with the SI (minute/hour/day/week/Julian
//!   year, liter, tonne, bar, atmosphere, angstrom, knot),
//!   exact imperial/US chains (inch/foot/yard/mile, pound/ounce/grain/short
//!   ton/stone, troy ounce/pound, carat, US gallon/quart/pint/cup/fluid ounce/
//!   tablespoon/teaspoon), nautical mile, mph, torr,
//!   exact angle rationals of a turn (turn/degree/arcmin/arcsec),
//!   and the byte/bit family.
//! - **psi is `ConventionalApprox`**: 6894.757 Pa is the conventional rounded
//!   value, not the exact rational value via pound-force. See RESULTS.md.
//!
//! # Known limits (documented, not hidden)
//!
//! - Prefixes attach to base-unit symbols and liter only; e.g. `mS` (milli-
//!   siemens) is NOT in the catalog while `Ms` (megasecond) is.
//! - Radian is absent: its factor against a turn is irrational (2/π), outside
//!   the exact-rational model.
//! - Gy and Sv are dimensionally identical; a Gy↔Sv conversion passes the
//!   dimension check but is physically meaningless.
//! - Dimensionless units (byte, bit, turn, degree, …) share one dimension
//!   class, so e.g. byte↔degree passes the dimension check; the catalog is the
//!   only semantic guard.

use crate::dimension::*;
use crate::error::ConversionError;
use crate::rational::Rational;
use core::fmt;

/// How a catalog entry's factor is grounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// Factor is an exact rational by definition (e.g. inch = 127/5000 m).
    ExactByDefinition,
    /// Factor is a conventional rounded decimal, not exact by definition.
    ConventionalApprox,
}

/// One catalog entry: a unit, its dimension, and its exact factor to the SI
/// base (value_base = value * num / den, stored reduced).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    /// Symbol as typed (case-sensitive), e.g. `"mm"`, `"Ω"`, `"°"`.
    pub symbol: &'static str,
    /// ASCII-friendly name for lookup and display, e.g. `"millimetre"`.
    pub name: &'static str,
    /// Dimension vector over (kg, m, s, A, K, mol, cd).
    pub dimension: Dimension,
    /// Factor numerator to the SI base (reduced).
    pub num: i128,
    /// Factor denominator to the SI base (reduced, > 0).
    pub den: i128,
    /// Exact-by-definition vs conventional-approximate label.
    pub basis: Basis,
    /// Short provenance note.
    pub note: &'static str,
}

impl Unit {
    /// Factor from this unit to `other`: value_in_other = value * factor.
    ///
    /// Returns [`ConversionError::DimensionMismatch`] when the dimensions
    /// differ, [`ConversionError::Overflow`] when the i128 cross products do
    /// not fit.
    ///
    /// ```
    /// use exact_units::Unit;
    /// let inch = Unit::lookup("in").unwrap();
    /// let metre = Unit::lookup("m").unwrap();
    /// let f = inch.factor_to(metre).unwrap();
    /// assert_eq!(f, exact_units::Rational::new(127, 5000).unwrap());
    /// assert!(inch.factor_to(Unit::lookup("s").unwrap()).is_err());
    /// ```
    pub fn factor_to(&self, other: &Unit) -> Result<Rational, ConversionError> {
        if self.dimension != other.dimension {
            return Err(ConversionError::DimensionMismatch {
                from: self.dimension,
                to: other.dimension,
            });
        }
        let num = self
            .num
            .checked_mul(other.den)
            .ok_or(ConversionError::Overflow)?;
        let den = self
            .den
            .checked_mul(other.num)
            .ok_or(ConversionError::Overflow)?;
        Rational::new(num, den).ok_or(ConversionError::InvalidRational)
    }

    /// The factor to the SI base as a reduced rational (entries are stored
    /// reduced, so this never fails in practice).
    pub const fn factor_to_base(&self) -> Rational {
        match Rational::new(self.num, self.den) {
            Some(r) => r,
            None => Rational::ZERO,
        }
    }

    /// **Approximate.** The factor to the SI base as an f64 (display only).
    pub fn factor_to_base_f64(&self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }

    /// Look up a unit by symbol first, then by name. Case-sensitive.
    ///
    /// ```
    /// use exact_units::Unit;
    /// assert_eq!(Unit::lookup("mm").unwrap().name, "millimeter");
    /// assert_eq!(Unit::lookup("angstrom").unwrap().symbol, "Å");
    /// assert!(Unit::lookup("MM").is_none()); // case-sensitive
    /// assert!(Unit::lookup("mS").is_none()); // milli-siemens not in catalog
    /// ```
    pub fn lookup(s: &str) -> Option<&'static Unit> {
        UNITS
            .iter()
            .find(|u| u.symbol == s)
            .or_else(|| UNITS.iter().find(|u| u.name == s))
    }

    /// The full static catalog.
    pub fn all() -> &'static [Unit] {
        UNITS
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol)
    }
}

/// Conversion factor between two catalog units, looked up by symbol/name.
///
/// ```
/// use exact_units::{factor, Rational};
/// let f = factor("in", "ft").unwrap();
/// assert_eq!(f, Rational::new(1, 12).unwrap());
/// assert!(factor("m", "kg").unwrap_err().is_dimension_mismatch());
/// assert!(factor("m", "zzz").unwrap_err() == exact_units::ConversionError::UnknownUnit);
/// ```
pub fn factor(from: &str, to: &str) -> Result<Rational, ConversionError> {
    let a = Unit::lookup(from).ok_or(ConversionError::UnknownUnit)?;
    let b = Unit::lookup(to).ok_or(ConversionError::UnknownUnit)?;
    a.factor_to(b)
}

/// **Exact** conversion: `value * factor(from → to)`, reduced once.
///
/// One application — no chained steps, no float drift. Overflow is a typed
/// error, never silent.
///
/// ```
/// use exact_units::{convert_exact, Rational};
/// let twelve_in = Rational::new(12, 1).unwrap();
/// let metres = convert_exact(twelve_in, "in", "m").unwrap();
/// assert_eq!(metres, Rational::new(381, 1250).unwrap()); // 0.3048 m
/// ```
pub fn convert_exact(value: Rational, from: &str, to: &str) -> Result<Rational, ConversionError> {
    let f = factor(from, to)?;
    value.checked_mul(&f).ok_or(ConversionError::Overflow)
}

/// Build a reduced catalog entry at compile time.
const fn mk(
    symbol: &'static str,
    name: &'static str,
    dimension: Dimension,
    num: i128,
    den: i128,
    basis: Basis,
    note: &'static str,
) -> Unit {
    match Rational::new(num, den) {
        Some(r) => Unit {
            symbol,
            name,
            dimension,
            num: r.num(),
            den: r.den(),
            basis,
            note,
        },
        None => Unit {
            symbol,
            name,
            dimension,
            num: 0,
            den: 1,
            basis,
            note: "INVALID ENTRY",
        },
    }
}

/// The static catalog. 147 entries at 0.1.0 (see RESULTS.md for the measured
/// exact-vs-conventional count).
pub static UNITS: &[Unit] = &[
    // ---- bare SI base units (kg enters as kilo+gram below) ----
    mk("m", "meter", DIM_M, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("g", "gram", DIM_KG, 1, 1_000, Basis::ExactByDefinition, "1/1000 kg; SI prefixes attach to gram (kg = kilo+gram is the SI base unit of mass)"),
    mk("s", "second", DIM_S, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("A", "ampere", DIM_A, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("K", "kelvin", DIM_K, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("mol", "mole", DIM_MOL, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("cd", "candela", DIM_CD, 1, 1, Basis::ExactByDefinition, "SI base unit"),
    mk("L", "liter", DIM_M3, 1, 1_000, Basis::ExactByDefinition, "exactly 1 dm^3; non-SI, accepted for use with SI"),
    mk("l", "litre", DIM_M3, 1, 1_000, Basis::ExactByDefinition, "alias spelling of L (exactly 1 dm^3)"),

    // ---- prefixed base units + prefixed liters (femto .. tera) ----
    mk("fm", "femtometer", DIM_M, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on meter"),
    mk("fg", "femtogram", DIM_KG, 1, 1_000_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on gram"),
    mk("fs", "femtosecond", DIM_S, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on second"),
    mk("fA", "femtoampere", DIM_A, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on ampere"),
    mk("fK", "femtokelvin", DIM_K, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on kelvin"),
    mk("fmol", "femtomole", DIM_MOL, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on mole"),
    mk("fcd", "femtocandela", DIM_CD, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on candela"),
    mk("fl", "femtoliter", DIM_M3, 1, 1_000_000_000_000_000_000, Basis::ExactByDefinition, "femto prefix (exact power of ten) on liter"),
    mk("pm", "picometer", DIM_M, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on meter"),
    mk("pg", "picogram", DIM_KG, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on gram"),
    mk("ps", "picosecond", DIM_S, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on second"),
    mk("pA", "picoampere", DIM_A, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on ampere"),
    mk("pK", "picokelvin", DIM_K, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on kelvin"),
    mk("pmol", "picomole", DIM_MOL, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on mole"),
    mk("pcd", "picocandela", DIM_CD, 1, 1_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on candela"),
    mk("pl", "picoliter", DIM_M3, 1, 1_000_000_000_000_000, Basis::ExactByDefinition, "pico prefix (exact power of ten) on liter"),
    mk("nm", "nanometer", DIM_M, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on meter"),
    mk("ng", "nanogram", DIM_KG, 1, 1_000_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on gram"),
    mk("ns", "nanosecond", DIM_S, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on second"),
    mk("nA", "nanoampere", DIM_A, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on ampere"),
    mk("nK", "nanokelvin", DIM_K, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on kelvin"),
    mk("nmol", "nanomole", DIM_MOL, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on mole"),
    mk("ncd", "nanocandela", DIM_CD, 1, 1_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on candela"),
    mk("nl", "nanoliter", DIM_M3, 1, 1_000_000_000_000, Basis::ExactByDefinition, "nano prefix (exact power of ten) on liter"),
    mk("µm", "micrometer", DIM_M, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on meter"),
    mk("µg", "microgram", DIM_KG, 1, 1_000_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on gram"),
    mk("µs", "microsecond", DIM_S, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on second"),
    mk("µA", "microampere", DIM_A, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on ampere"),
    mk("µK", "microkelvin", DIM_K, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on kelvin"),
    mk("µmol", "micromole", DIM_MOL, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on mole"),
    mk("µcd", "microcandela", DIM_CD, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on candela"),
    mk("µl", "microliter", DIM_M3, 1, 1_000_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on liter"),
    mk("um", "micrometer", DIM_M, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on meter"),
    mk("ug", "microgram", DIM_KG, 1, 1_000_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on gram"),
    mk("us", "microsecond", DIM_S, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on second"),
    mk("uA", "microampere", DIM_A, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on ampere"),
    mk("uK", "microkelvin", DIM_K, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on kelvin"),
    mk("umol", "micromole", DIM_MOL, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on mole"),
    mk("ucd", "microcandela", DIM_CD, 1, 1_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on candela"),
    mk("ul", "microliter", DIM_M3, 1, 1_000_000_000, Basis::ExactByDefinition, "micro prefix (exact power of ten) on liter"),
    mk("mm", "millimeter", DIM_M, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on meter"),
    mk("mg", "milligram", DIM_KG, 1, 1_000_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on gram"),
    mk("ms", "millisecond", DIM_S, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on second"),
    mk("mA", "milliampere", DIM_A, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on ampere"),
    mk("mK", "millikelvin", DIM_K, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on kelvin"),
    mk("mmol", "millimole", DIM_MOL, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on mole"),
    mk("mcd", "millicandela", DIM_CD, 1, 1_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on candela"),
    mk("ml", "milliliter", DIM_M3, 1, 1_000_000, Basis::ExactByDefinition, "milli prefix (exact power of ten) on liter"),
    mk("km", "kilometer", DIM_M, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on meter"),
    mk("kg", "kilogram", DIM_KG, 1_000, 1_000, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on gram"),
    mk("ks", "kilosecond", DIM_S, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on second"),
    mk("kA", "kiloampere", DIM_A, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on ampere"),
    mk("kK", "kilokelvin", DIM_K, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on kelvin"),
    mk("kmol", "kilomole", DIM_MOL, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on mole"),
    mk("kcd", "kilocandela", DIM_CD, 1_000, 1, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on candela"),
    mk("kl", "kiloliter", DIM_M3, 1_000, 1_000, Basis::ExactByDefinition, "kilo prefix (exact power of ten) on liter"),
    mk("Mm", "megameter", DIM_M, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on meter"),
    mk("Mg", "megagram", DIM_KG, 1_000_000, 1_000, Basis::ExactByDefinition, "mega prefix (exact power of ten) on gram"),
    mk("Ms", "megasecond", DIM_S, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on second"),
    mk("MA", "megaampere", DIM_A, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on ampere"),
    mk("MK", "megakelvin", DIM_K, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on kelvin"),
    mk("Mmol", "megamole", DIM_MOL, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on mole"),
    mk("Mcd", "megacandela", DIM_CD, 1_000_000, 1, Basis::ExactByDefinition, "mega prefix (exact power of ten) on candela"),
    mk("Ml", "megaliter", DIM_M3, 1_000_000, 1_000, Basis::ExactByDefinition, "mega prefix (exact power of ten) on liter"),
    mk("Gm", "gigameter", DIM_M, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on meter"),
    mk("Gg", "gigagram", DIM_KG, 1_000_000_000, 1_000, Basis::ExactByDefinition, "giga prefix (exact power of ten) on gram"),
    mk("Gs", "gigasecond", DIM_S, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on second"),
    mk("GA", "gigaampere", DIM_A, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on ampere"),
    mk("GK", "gigakelvin", DIM_K, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on kelvin"),
    mk("Gmol", "gigamole", DIM_MOL, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on mole"),
    mk("Gcd", "gigacandela", DIM_CD, 1_000_000_000, 1, Basis::ExactByDefinition, "giga prefix (exact power of ten) on candela"),
    mk("Gl", "gigaliter", DIM_M3, 1_000_000_000, 1_000, Basis::ExactByDefinition, "giga prefix (exact power of ten) on liter"),
    mk("Tm", "terameter", DIM_M, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on meter"),
    mk("Tg", "teragram", DIM_KG, 1_000_000_000_000, 1_000, Basis::ExactByDefinition, "tera prefix (exact power of ten) on gram"),
    mk("Ts", "terasecond", DIM_S, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on second"),
    mk("TA", "teraampere", DIM_A, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on ampere"),
    mk("TK", "terakelvin", DIM_K, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on kelvin"),
    mk("Tmol", "teramole", DIM_MOL, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on mole"),
    mk("Tcd", "teracandela", DIM_CD, 1_000_000_000_000, 1, Basis::ExactByDefinition, "tera prefix (exact power of ten) on candela"),
    mk("Tl", "teraliter", DIM_M3, 1_000_000_000_000, 1_000, Basis::ExactByDefinition, "tera prefix (exact power of ten) on liter"),

    // ---- bare SI derived units ----
    mk("N", "newton", DIM_KG_M_S2, 1, 1, Basis::ExactByDefinition, "kg m/s^2"),
    mk("Pa", "pascal", DIM_KG_M1_S2, 1, 1, Basis::ExactByDefinition, "N/m^2"),
    mk("J", "joule", DIM_KG_M2_S2, 1, 1, Basis::ExactByDefinition, "N m"),
    mk("W", "watt", DIM_KG_M2_S3, 1, 1, Basis::ExactByDefinition, "J/s"),
    mk("C", "coulomb", DIM_A_S, 1, 1, Basis::ExactByDefinition, "A s"),
    mk("V", "volt", DIM_KG_M2_S3_A1, 1, 1, Basis::ExactByDefinition, "W/A"),
    mk("Hz", "hertz", DIM_S1, 1, 1, Basis::ExactByDefinition, "1/s"),
    mk("Ω", "ohm", DIM_KG_M2_S3_A2, 1, 1, Basis::ExactByDefinition, "V/A; symbol U+03A9, name 'ohm' for ASCII lookup"),
    mk("S", "siemens", DIM_KG1_M2_S3_A2, 1, 1, Basis::ExactByDefinition, "A/V; case-sensitive: 'S' siemens vs 's' second"),
    mk("F", "farad", DIM_KG1_M2_S4_A2, 1, 1, Basis::ExactByDefinition, "C/V"),
    mk("Wb", "weber", DIM_KG_M2_S2_A1, 1, 1, Basis::ExactByDefinition, "V s"),
    mk("T", "tesla", DIM_KG_S2_A1, 1, 1, Basis::ExactByDefinition, "Wb/m^2; bare 'T' is tesla, the tera prefix only appears attached to base-unit symbols (e.g. 'Tm')"),
    mk("H", "henry", DIM_KG_M2_S2_A2, 1, 1, Basis::ExactByDefinition, "Wb/A"),
    mk("lm", "lumen", DIM_CD, 1, 1, Basis::ExactByDefinition, "cd sr"),
    mk("lx", "lux", DIM_CD_M2, 1, 1, Basis::ExactByDefinition, "lm/m^2"),
    mk("Bq", "becquerel", DIM_S1, 1, 1, Basis::ExactByDefinition, "1/s (decay)"),
    mk("Gy", "gray", DIM_M2_S2, 1, 1, Basis::ExactByDefinition, "J/kg absorbed dose; dimensionally identical to Sv"),
    mk("Sv", "sievert", DIM_M2_S2, 1, 1, Basis::ExactByDefinition, "J/kg equivalent dose; dimensionally identical to Gy (documented limit)"),
    mk("kat", "katal", DIM_MOL_S1, 1, 1, Basis::ExactByDefinition, "mol/s catalytic activity"),

    // ---- time (non-SI, accepted for use with SI; exact via SI second) ----
    mk("min", "minute", DIM_S, 60, 1, Basis::ExactByDefinition, "60 s; non-SI, accepted for use with SI"),
    mk("h", "hour", DIM_S, 3_600, 1, Basis::ExactByDefinition, "3600 s; non-SI, accepted for use with SI"),
    mk("d", "day", DIM_S, 86_400, 1, Basis::ExactByDefinition, "86400 s; non-SI, accepted for use with SI"),
    mk("wk", "week", DIM_S, 604_800, 1, Basis::ExactByDefinition, "7 days; non-SI, accepted for use with SI"),
    mk("a", "julian year", DIM_S, 31_557_600, 1, Basis::ExactByDefinition, "exactly 365.25 days of 86400 SI seconds; astronomical convention, exact rational"),

    // ---- length, non-SI exact chains ----
    mk("in", "inch", DIM_M, 127, 5_000, Basis::ExactByDefinition, "exactly 0.0254 m (1959 international inch)"),
    mk("ft", "foot", DIM_M, 381, 1_250, Basis::ExactByDefinition, "12 inches, exact chain"),
    mk("yd", "yard", DIM_M, 1_143, 1_250, Basis::ExactByDefinition, "3 feet, exact chain"),
    mk("mi", "mile", DIM_M, 201_168, 125, Basis::ExactByDefinition, "exactly 1609.344 m (1760 yards, 1959)"),
    mk("nmi", "nautical mile", DIM_M, 1_852, 1, Basis::ExactByDefinition, "exactly 1852 m (defined)"),
    mk("Å", "angstrom", DIM_M, 1, 10_000_000_000, Basis::ExactByDefinition, "exactly 1e-10 m; non-SI but accepted for use; ASCII spelling via name 'angstrom'"),

    // ---- mass, non-SI exact chains ----
    mk("lb", "pound", DIM_KG, 45_359_237, 100_000_000, Basis::ExactByDefinition, "exactly 0.45359237 kg (1959 international avoirdupois pound)"),
    mk("oz", "ounce", DIM_KG, 45_359_237, 1_600_000_000, Basis::ExactByDefinition, "1/16 avoirdupois pound, exact chain"),
    mk("gr", "grain", DIM_KG, 45_359_237, 700_000_000_000, Basis::ExactByDefinition, "1/7000 avoirdupois pound; equals the historical grain value 64.79891 mg exactly under the 1959 definition"),
    mk("ton", "short ton", DIM_KG, 90_718_474, 100_000, Basis::ExactByDefinition, "2000 lb = 907.18474 kg, exact chain"),
    mk("st", "stone", DIM_KG, 635_029_318, 100_000_000, Basis::ExactByDefinition, "14 lb = 6.35029318 kg, exact chain"),
    mk("ozt", "troy ounce", DIM_KG, 21_772_433_760, 700_000_000_000, Basis::ExactByDefinition, "480 grains, exact chain"),
    mk("lbt", "troy pound", DIM_KG, 261_269_205_120, 700_000_000_000, Basis::ExactByDefinition, "12 troy ounces = 5760 grains, exact chain"),
    mk("ct", "carat", DIM_KG, 1, 5_000, Basis::ExactByDefinition, "metric carat, exactly 200 mg"),
    mk("t", "tonne", DIM_KG, 1_000, 1, Basis::ExactByDefinition, "exactly 1000 kg; non-SI, accepted for use with SI"),

    // ---- volume, US customary exact chains (via the exact international inch) ----
    mk("gal", "US gallon", DIM_M3, 473_176_473, 125_000_000_000, Basis::ExactByDefinition, "exactly 231 in^3 = 231 x 0.0254^3 m^3"),
    mk("qt", "US quart", DIM_M3, 473_176_473, 500_000_000_000, Basis::ExactByDefinition, "1/4 US gallon, exact chain"),
    mk("pt", "US pint", DIM_M3, 473_176_473, 1_000_000_000_000, Basis::ExactByDefinition, "1/8 US gallon, exact chain"),
    mk("cup", "US cup", DIM_M3, 473_176_473, 2_000_000_000_000, Basis::ExactByDefinition, "1/16 US gallon (US customary cup), exact chain"),
    mk("floz", "US fluid ounce", DIM_M3, 473_176_473, 16_000_000_000_000, Basis::ExactByDefinition, "1/128 US gallon, exact chain"),
    mk("tbsp", "US tablespoon", DIM_M3, 473_176_473, 32_000_000_000_000, Basis::ExactByDefinition, "1/2 US fluid ounce = 1/256 gallon, exact chain"),
    mk("tsp", "US teaspoon", DIM_M3, 473_176_473, 96_000_000_000_000, Basis::ExactByDefinition, "1/3 US tablespoon = 1/768 gallon, exact chain"),

    // ---- pressure ----
    mk("bar", "bar", DIM_KG_M1_S2, 100_000, 1, Basis::ExactByDefinition, "exactly 1e5 Pa; non-SI, accepted for use with SI"),
    mk("atm", "standard atmosphere", DIM_KG_M1_S2, 101_325, 1, Basis::ExactByDefinition, "exactly 101325 Pa (defined)"),
    mk("Torr", "torr", DIM_KG_M1_S2, 20_265, 152, Basis::ExactByDefinition, "exactly 1/760 standard atmosphere = 101325/760 Pa, reduced"),
    mk("psi", "pound per square inch", DIM_KG_M1_S2, 6_894_757, 1_000, Basis::ConventionalApprox, "conventional rounded 6894.757 Pa; the exact rational value via pound-force (0.45359237 kg x 9.80665 m/s^2 / 0.0254^2 m^2 = 6894.757293168... Pa) is NOT stored at 0.1.0"),

    // ---- speed ----
    mk("kn", "knot", DIM_M_S, 463, 900, Basis::ExactByDefinition, "exactly 1852/3600 m/s (nautical mile per hour, defined)"),
    mk("mph", "miles per hour", DIM_M_S, 1_397, 3_125, Basis::ExactByDefinition, "exactly 1609.344/3600 m/s via the 1959 mile definition"),

    // ---- angle: exact rationals of a turn ----
    mk("turn", "turn", Dimension::ONE, 1, 1, Basis::ExactByDefinition, "reference angle unit; radian NOT included (factor vs turn is irrational)"),
    mk("°", "degree", Dimension::ONE, 1, 360, Basis::ExactByDefinition, "exactly 1/360 turn"),
    mk("′", "arcmin", Dimension::ONE, 1, 21_600, Basis::ExactByDefinition, "exactly 1/60 degree = 1/21600 turn"),
    mk("″", "arcsec", Dimension::ONE, 1, 1_296_000, Basis::ExactByDefinition, "exactly 1/60 arcmin = 1/3600 degree = 1/1296000 turn"),

    // ---- data ----
    mk("b", "bit", Dimension::ONE, 1, 1, Basis::ExactByDefinition, "information unit; dimensionless like angle units (documented limit)"),
    mk("B", "byte", Dimension::ONE, 8, 1, Basis::ExactByDefinition, "exactly 8 bits; case-sensitive vs 'b' (bit)"),
];
