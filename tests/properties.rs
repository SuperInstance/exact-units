//! Property tests with fixed-seed SplitMix64: exact roundtrips, factor
//! composition, and a known-bad dimension table. All counts are printed so
//! RESULTS.md can quote measured numbers.

use exact_units::{convert_exact, factor, Rational, Unit};

/// Fixed-seed SplitMix64 (same algorithm as the deterministic-transcendental
/// house style): deterministic across runs and toolchains.
struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        SplitMix64(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// A sample value: numerator in [-1e6, 1e6], denominator in [1, 1e6].
    fn sample(&mut self) -> Rational {
        let n = (self.next_u64() % 2_000_001) as i128 - 1_000_000;
        let d = (self.next_u64() % 1_000_000 + 1) as i128;
        Rational::new(n, d).unwrap()
    }
}

/// Group catalog units by dimension.
fn dimension_groups() -> Vec<Vec<&'static Unit>> {
    let mut map: Vec<(exact_units::Dimension, Vec<&'static Unit>)> = Vec::new();
    for u in Unit::all() {
        match map.iter_mut().find(|(d, _)| *d == u.dimension) {
            Some((_, v)) => v.push(u),
            None => map.push((u.dimension, vec![u])),
        }
    }
    map.into_iter().map(|(_, v)| v).collect()
}

/// convert(a -> b -> a) is the identity, exactly, over all same-dimension
/// catalog pairs x sample values. Typed Err (overflow) is acceptable and
/// counted; a wrong Ok value is a violation and must be 0.
#[test]
fn roundtrip_identity_exact() {
    let seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut rng = SplitMix64::new(seed);
    let fixed = [
        Rational::ONE,
        Rational::new(7, 8).unwrap(),
        Rational::new(-3, 1).unwrap(),
        Rational::new(123_456_789, 100_000_000).unwrap(),
        Rational::ZERO,
        Rational::new(1, 1_000_000).unwrap(),
    ];
    let mut pairs = 0usize;
    let mut checks = 0usize;
    let mut violations = 0usize;
    let mut overflow_skips = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for group in dimension_groups() {
        for (i, a) in group.iter().enumerate() {
            for (j, b) in group.iter().enumerate() {
                if i == j {
                    continue;
                }
                pairs += 1;
                for k in 0..8 {
                    let v = if k < fixed.len() {
                        fixed[k]
                    } else {
                        rng.sample()
                    };
                    checks += 1;
                    match convert_exact(v, a.symbol, b.symbol) {
                        Ok(mid) => match convert_exact(mid, b.symbol, a.symbol) {
                            Ok(back) => {
                                if back != v {
                                    violations += 1;
                                    failures.push(format!(
                                        "roundtrip violation: {} -> {} -> {} gave {} != {}",
                                        a.symbol, b.symbol, a.symbol, back, v
                                    ));
                                }
                            }
                            Err(_) => overflow_skips += 1,
                        },
                        Err(_) => overflow_skips += 1,
                    }
                }
            }
        }
    }
    println!("roundtrip: seed={seed:#x} pairs={pairs} checks={checks} violations={violations} overflow_skips={overflow_skips}");
    for f in &failures {
        eprintln!("{f}");
    }
    assert!(failures.is_empty(), "roundtrip violations present");
    assert_eq!(violations, 0);
    assert!(pairs > 1000, "expected >1000 catalog pairs, got {pairs}");
}

/// Factor composition: factor(a -> c) == factor(a -> b) * factor(b -> c)
/// exactly, over all same-dimension triples. Checked overflow triples are
/// skipped and counted; a mismatch must be 0.
#[test]
fn factor_composition_exact() {
    let mut triples = 0usize;
    let mut mismatches = 0usize;
    let mut overflow_skips = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for group in dimension_groups() {
        for a in group.iter() {
            for b in group.iter() {
                for c in group.iter() {
                    triples += 1;
                    let direct = factor(a.symbol, c.symbol).unwrap();
                    let ab = factor(a.symbol, b.symbol).unwrap();
                    let bc = factor(b.symbol, c.symbol).unwrap();
                    match ab.checked_mul(&bc) {
                        Some(composed) => {
                            if composed != direct {
                                mismatches += 1;
                                failures.push(format!(
                                    "composition mismatch: {} -> {} direct {} != composed {}",
                                    a.symbol, c.symbol, direct, composed
                                ));
                            }
                        }
                        None => overflow_skips += 1,
                    }
                }
            }
        }
    }
    println!(
        "composition: triples={triples} mismatches={mismatches} overflow_skips={overflow_skips}"
    );
    for f in &failures {
        eprintln!("{f}");
    }
    assert!(failures.is_empty(), "composition mismatches present");
    assert_eq!(mismatches, 0);
    assert!(triples > 10_000, "expected >10k triples, got {triples}");
}

/// Known-bad dimension combos: every row must be rejected as a dimension
/// mismatch (100% rejection rate required).
#[test]
fn known_bad_dimension_combos_rejected() {
    const BAD_COMBOS: [(&str, &str); 12] = [
        ("m", "s"),
        ("kg", "m"),
        ("N", "J"),
        ("Hz", "m"),
        ("Pa", "l"),
        ("lb", "m"),
        ("°", "s"),
        ("B", "m"),
        ("Torr", "gal"),
        ("mph", "kg"),
        ("kat", "Hz"),
        ("S", "s"),
    ];
    let mut rejected = 0usize;
    for (a, b) in BAD_COMBOS {
        let e = factor(a, b).expect_err(&format!("{a} -> {b} must not convert"));
        assert!(
            e.is_dimension_mismatch(),
            "{a} -> {b}: expected DimensionMismatch, got {e:?}"
        );
        rejected += 1;
    }
    println!(
        "bad-combos: rows={} rejected={}",
        BAD_COMBOS.len(),
        rejected
    );
    assert_eq!(rejected, BAD_COMBOS.len());
}

/// Catalog shape invariants: every entry has a positive reduced denominator,
/// a non-empty note, and a valid basis label.
#[test]
fn catalog_shape_invariants() {
    let mut exact = 0usize;
    let mut conventional = 0usize;
    for u in Unit::all() {
        assert!(u.den > 0, "{}: den must be positive", u.symbol);
        let r = Rational::new(u.num, u.den).unwrap();
        assert_eq!(r.num(), u.num, "{}: factor not reduced", u.symbol);
        assert!(!u.note.is_empty(), "{}: empty note", u.symbol);
        assert!(
            !u.symbol.is_empty() && !u.name.is_empty(),
            "{}: empty symbol/name",
            u.symbol
        );
        match u.basis {
            exact_units::Basis::ExactByDefinition => exact += 1,
            exact_units::Basis::ConventionalApprox => conventional += 1,
        }
    }
    println!(
        "catalog: entries={} exact_by_definition={} conventional_approx={}",
        Unit::all().len(),
        exact,
        conventional
    );
    assert!(exact > 100);
    assert!(conventional >= 1);
}
