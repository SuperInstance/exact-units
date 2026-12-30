//! Golden-value, case-sensitivity, overflow, and API-surface tests.

use exact_units::{
    convert_exact, factor, ConversionError, Dimension, Quantity, Rational, Unit, DIM_KG_M_S2, DIM_M,
};

#[test]
fn golden_factors() {
    // length
    assert_eq!(
        factor("in", "m").unwrap(),
        Rational::new(127, 5_000).unwrap()
    );
    assert_eq!(factor("ft", "in").unwrap(), Rational::new(12, 1).unwrap());
    assert_eq!(factor("yd", "ft").unwrap(), Rational::new(3, 1).unwrap());
    assert_eq!(
        factor("mi", "m").unwrap(),
        Rational::new(201_168, 125).unwrap()
    );
    assert_eq!(
        factor("nmi", "m").unwrap(),
        Rational::new(1_852, 1).unwrap()
    );
    assert_eq!(
        factor("Å", "m").unwrap(),
        Rational::new(1, 10_000_000_000).unwrap()
    );
    assert_eq!(
        factor("angstrom", "m").unwrap(),
        Rational::new(1, 10_000_000_000).unwrap()
    );
    // mass
    assert_eq!(
        factor("lb", "kg").unwrap(),
        Rational::new(45_359_237, 100_000_000).unwrap()
    );
    assert_eq!(factor("kg", "g").unwrap(), Rational::new(1_000, 1).unwrap());
    assert_eq!(
        factor("lb", "gr").unwrap(),
        Rational::new(7_000, 1).unwrap()
    );
    assert_eq!(factor("oz", "lb").unwrap(), Rational::new(1, 16).unwrap());
    assert_eq!(factor("ozt", "gr").unwrap(), Rational::new(480, 1).unwrap());
    assert_eq!(factor("lbt", "ozt").unwrap(), Rational::new(12, 1).unwrap());
    assert_eq!(
        factor("ct", "kg").unwrap(),
        Rational::new(1, 5_000).unwrap()
    );
    assert_eq!(factor("t", "kg").unwrap(), Rational::new(1_000, 1).unwrap());
    assert_eq!(
        factor("ton", "lb").unwrap(),
        Rational::new(2_000, 1).unwrap()
    );
    assert_eq!(factor("st", "lb").unwrap(), Rational::new(14, 1).unwrap());
    // volume
    assert_eq!(
        factor("gal", "l").unwrap(),
        Rational::new(473_176_473, 125_000_000).unwrap()
    );
    assert_eq!(
        factor("gal", "floz").unwrap(),
        Rational::new(128, 1).unwrap()
    );
    assert_eq!(factor("tsp", "tbsp").unwrap(), Rational::new(1, 3).unwrap());
    assert_eq!(factor("L", "ml").unwrap(), Rational::new(1_000, 1).unwrap());
    // time
    assert_eq!(factor("h", "min").unwrap(), Rational::new(60, 1).unwrap());
    assert_eq!(factor("d", "h").unwrap(), Rational::new(24, 1).unwrap());
    assert_eq!(factor("a", "d").unwrap(), Rational::new(1_461, 4).unwrap()); // 365.25 days
    assert_eq!(
        factor("a", "wk").unwrap(),
        Rational::new(1_461, 28).unwrap()
    ); // 365.25/7 days
       // prefixed length sanity (guards prefix x base factor composition)
    assert_eq!(factor("mm", "m").unwrap(), Rational::new(1, 1_000).unwrap());
    assert_eq!(factor("km", "m").unwrap(), Rational::new(1_000, 1).unwrap());
    assert_eq!(
        factor("\u{00b5}m", "m").unwrap(),
        Rational::new(1, 1_000_000).unwrap()
    );
    assert_eq!(
        factor("um", "m").unwrap(),
        Rational::new(1, 1_000_000).unwrap()
    );
    assert_eq!(
        factor("Tm", "fm").unwrap(),
        Rational::new(1_000_000_000_000_000_000_000_000_000, 1).unwrap()
    ); // 1e27
    assert_eq!(
        factor("fm", "Tm").unwrap(),
        Rational::new(1, 1_000_000_000_000_000_000_000_000_000).unwrap()
    );
    // pressure / speed / angle / data
    assert_eq!(
        factor("bar", "Pa").unwrap(),
        Rational::new(100_000, 1).unwrap()
    );
    assert_eq!(
        factor("atm", "Pa").unwrap(),
        Rational::new(101_325, 1).unwrap()
    );
    assert_eq!(
        factor("Torr", "Pa").unwrap(),
        Rational::new(20_265, 152).unwrap()
    );
    let psi = Unit::lookup("psi").unwrap();
    assert_eq!(psi.basis, exact_units::Basis::ConventionalApprox);
    assert_eq!(
        factor("psi", "Pa").unwrap(),
        Rational::new(6_894_757, 1_000).unwrap()
    );
    assert_eq!(
        factor("kn", "mph")
            .unwrap()
            .checked_mul(&Rational::new(1, 1).unwrap())
            .unwrap(),
        factor("kn", "mph").unwrap()
    ); // sanity: reflexivity
    assert_eq!(
        factor("turn", "degree").unwrap(),
        Rational::new(360, 1).unwrap()
    );
    assert_eq!(
        factor("degree", "arcmin").unwrap(),
        Rational::new(60, 1).unwrap()
    );
    assert_eq!(
        factor("arcmin", "arcsec").unwrap(),
        Rational::new(60, 1).unwrap()
    );
    assert_eq!(
        factor("turn", "arcsec").unwrap(),
        Rational::new(1_296_000, 1).unwrap()
    );
    assert_eq!(factor("B", "b").unwrap(), Rational::new(8, 1).unwrap());
}

#[test]
fn knot_and_mph_base_factors() {
    let kn = Unit::lookup("kn").unwrap();
    assert_eq!(kn.factor_to_base(), Rational::new(463, 900).unwrap()); // 1852/3600 m/s
    let mph = Unit::lookup("mph").unwrap();
    assert_eq!(mph.factor_to_base(), Rational::new(1_397, 3_125).unwrap()); // 1609.344/3600 m/s
}

#[test]
fn case_sensitive_lookup() {
    assert!(Unit::lookup("MM").is_none()); // case-sensitive
    assert!(Unit::lookup("mS").is_none()); // milli-siemens NOT in catalog (prefixes on base units only)
    assert!(Unit::lookup("Ms").is_some()); // megasecond IS in catalog
    assert_eq!(Unit::lookup("Ms").unwrap().name, "megasecond");
    assert_eq!(Unit::lookup("S").unwrap().name, "siemens"); // 'S' vs 's'
    assert_eq!(Unit::lookup("s").unwrap().name, "second");
    assert_eq!(Unit::lookup("B").unwrap().name, "byte"); // 'B' vs 'b'
    assert_eq!(Unit::lookup("b").unwrap().name, "bit");
    assert_eq!(Unit::lookup("T").unwrap().name, "tesla"); // bare 'T' vs tera-prefix symbols
    assert_eq!(Unit::lookup("Tm").unwrap().name, "terameter");
    let um = Unit::lookup("um").unwrap(); // ASCII alias for micro-metre
    let mum = Unit::lookup("µm").unwrap();
    assert_eq!(um.name, mum.name);
    assert_eq!(um.factor_to_base(), mum.factor_to_base());
    assert_eq!(um.symbol, "um");
    assert_eq!(mum.symbol, "µm");
    assert!(Unit::lookup("zzz").is_none());
}

#[test]
fn unknown_unit_is_typed() {
    assert_eq!(
        factor("m", "zzz").unwrap_err(),
        ConversionError::UnknownUnit
    );
    assert_eq!(
        factor("zzz", "m").unwrap_err(),
        ConversionError::UnknownUnit
    );
}

#[test]
fn overflow_is_typed_not_silent() {
    let huge = Rational::new(i128::MAX, 1).unwrap();
    let e = convert_exact(huge, "m", "fm").unwrap_err();
    assert_eq!(e, ConversionError::Overflow);
    // and a value that fits round-trips exactly
    let v = Rational::new(1, 1_000).unwrap();
    let fm = convert_exact(v, "m", "fm").unwrap();
    assert_eq!(fm, Rational::new(1_000_000_000_000_000, 1_000).unwrap());
    let back = convert_exact(fm, "fm", "m").unwrap();
    assert_eq!(back, v);
}

#[test]
fn dimension_algebra_checked() {
    assert_eq!(
        DIM_M.mul(&DIM_M).unwrap(),
        Dimension::new(0, 2, 0, 0, 0, 0, 0)
    );
    assert_eq!(DIM_M.pow(3).unwrap(), Dimension::new(0, 3, 0, 0, 0, 0, 0));
    assert_eq!(
        DIM_KG_M_S2.div(&DIM_M).unwrap(),
        Dimension::new(1, 0, -2, 0, 0, 0, 0)
    );
    assert!(Dimension::ONE.is_dimensionless());
    assert!(!DIM_M.is_dimensionless());
    // i8 overflow is None, never wrapping
    let big = Dimension::new(127, 0, 0, 0, 0, 0, 0);
    assert!(big.pow(2).is_none());
    assert!(big.mul(&big).is_none());
    // const-comparable
    const A: Dimension = DIM_M;
    assert_eq!(A, Dimension::new(0, 1, 0, 0, 0, 0, 0));
    assert!(A < DIM_KG_M_S2); // derived Ord
}

#[test]
fn quantity_runtime_checked() {
    let mi = Unit::lookup("mi").unwrap();
    let q = Quantity::of(mi, Rational::new(1, 1).unwrap());
    let km = q.convert_to(Unit::lookup("km").unwrap()).unwrap();
    assert_eq!(km, Rational::new(25_146, 15_625).unwrap()); // 1.609344 km
    assert!(q
        .convert_to(Unit::lookup("kg").unwrap())
        .unwrap_err()
        .is_dimension_mismatch());
    assert_eq!(q.dimension(), mi.dimension);
    // approximate display path
    let inch = Unit::lookup("in").unwrap();
    let qi = Quantity::of(inch, Rational::ONE);
    assert!((qi.to_f64() - 0.0254).abs() < 1e-15);
    let in_ft = qi.convert_to_f64(Unit::lookup("ft").unwrap()).unwrap();
    assert!((in_ft - 1.0 / 12.0).abs() < 1e-15);
}

#[test]
fn exact_constants() {
    assert_eq!(
        exact_units::constants::C_M_PER_S,
        Rational::from_i128(299_792_458)
    );
    assert_eq!(
        exact_units::constants::STANDARD_GRAVITY_M_S2,
        Rational::new(196_133, 20_000).unwrap()
    );
}

#[test]
fn rational_display_and_arithmetic() {
    assert_eq!(Rational::new(127, 5_000).unwrap().to_string(), "127/5000");
    assert_eq!(Rational::from_i128(-12).to_string(), "-12");
    assert_eq!(Rational::ZERO.to_string(), "0");
    let a = Rational::new(1, 3).unwrap();
    let b = Rational::new(1, 6).unwrap();
    assert_eq!(a.checked_add(&b).unwrap(), Rational::new(1, 2).unwrap());
    assert_eq!(a.checked_sub(&b).unwrap(), b);
    assert_eq!(a.checked_mul(&b).unwrap(), Rational::new(1, 18).unwrap());
    assert_eq!(a.checked_div(&b).unwrap(), Rational::new(2, 1).unwrap());
    assert_eq!(
        Rational::new(2, 3).unwrap().checked_pow(3).unwrap(),
        Rational::new(8, 27).unwrap()
    );
    assert!(a.checked_div(&Rational::ZERO).is_none());
    // i128::MIN negation edge: checked_sub must not panic
    let min = Rational::new(i128::MIN, 1).unwrap();
    assert!(min.checked_sub(&Rational::ONE).is_none()); // overflow, typed None
    assert_eq!(
        min.checked_add(&Rational::ONE).unwrap(),
        Rational::new(i128::MIN + 1, 1).unwrap()
    );
}

#[test]
fn convert_exact_is_one_application() {
    // 12 inches exactly = 381/1250 m; single multiplication, reduced once.
    let v = Rational::new(12, 1).unwrap();
    assert_eq!(
        convert_exact(v, "in", "m").unwrap(),
        Rational::new(381, 1_250).unwrap()
    );
    // grain chain: 7000 grains == 1 pound, exactly
    let gr = Rational::new(7_000, 1).unwrap();
    assert_eq!(convert_exact(gr, "gr", "lb").unwrap(), Rational::ONE);
    // troy ounce == 480 grains, exactly
    assert_eq!(
        convert_exact(Rational::new(480, 1).unwrap(), "gr", "ozt").unwrap(),
        Rational::ONE
    );
}
