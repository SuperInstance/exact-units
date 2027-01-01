# RESULTS.md — exact-units 0.1.0 (RND Round-2, WIDE-IDEATION §2 row 7)

- **Worker:** builder subagent (eu-01) · **Date:** 2026-12-30 (AKST)
- **Location:** `.research-cache/breakthroughs/rnd/exact-units/`
- **Toolchain:** stable (cargo 1.99.1) for gates; **MSRV 1.79.0 verified** with
  `cargo +1.79.0 test`; cross-build `thumbv7em-none-eabihf` release (target already
  installed by a sibling lane — no rustup run needed).
- **Constraints honored:** all writes inside this directory (scratch generator scripts
  were moved to /tmp, not shipped); no git commit/push; no publish; no `rm`; zero
  external dependencies; `#![no_std]`; `#![forbid(unsafe_code)]`.
- **Labels:** [proved] definitional/exhaustive or test-exhaustive · [measured] logged
  number · [design] chosen construction · [inferred] reasoned · [unverified] not checked here.

## 0. Bottom line

**Built and validated: a real, tested, 0-dependency, no_std crate.** 147-entry static
unit catalog (146 exact-by-definition, 1 conventional-approximate = psi), i128 reduced
rationals, i8 dimension algebra, typed errors everywhere, exact `convert_exact` (one
application), approximate f64 display path explicitly marked. Property tests over the
catalog: **14,016 roundtrip checks, 0 violations**; **29,967 composition triples,
0 mismatches**; **12/12 known-bad combos rejected (100%)** [measured]. Three real
catalog bugs were caught by golden tests during validation (§5) — the roundtrip
property alone would NOT have caught them, which is itself a finding.

## 1. Measured counts

| Item | Count | Label |
|---|---|---|
| Catalog entries (`Unit::all().len()`) | 147 | [measured] |
| `ExactByDefinition` entries | 146 | [measured] |
| `ConventionalApprox` entries | 1 (psi = 6894.757 Pa rounded) | [measured] |
| SI prefixed entries (femto…tera × 8 bases + µ/u alias) | 80 | [measured] |
| Tests (10 catalog + 4 property + 9 doctests) | 23 | [measured] |
| Roundtrip pairs / checks | 1,752 / 14,016 | [measured] |
| Roundtrip violations | **0** | [measured] |
| Roundtrip typed overflow skips | 3 (see §4) | [measured] |
| Composition triples / mismatches | 29,967 / **0** | [measured] |
| Bad-combo rejection | 12/12 = 100% | [measured] |
| Property seed | 0x9E3779B97F4A7C15 (SplitMix64, fixed) | [design] |
| Package | 16 files, 85.5 KiB (`cargo package` verified) | [measured] |

## 2. Demand statement evidence (crates.io API, fetched 2026-12-30, UA
`superinstance-research-staging`) [measured]

| Crate | Version | Downloads | updated_at | Note |
|---|---|---|---|---|
| exact-units | — | — | — | **HTTP 404** (name free) |

The HTTP 404 row is the 2026-12-30 demand measurement. The crate was
subsequently published on crates.io; max version at this prose correction
is 0.1.2. [verified-by-fetch]
| uom | 0.38.0 | 16,485,394 | 2026-02-14T13:27:32Z | active; float/macro dimensional analysis, no exact-rational factor path found |
| dimensioned | 0.8.0 | 1,298,478 | 2022-04-29T03:49:49Z | **stale ≈ 4.7 years**; compile-time typenum approach |

Wedge (per WIDE-IDEATION §2 row 7): exact rational factors with checked arithmetic and
typed errors, no_std, zero deps — neither incumbent ships that.

## 3. Exactness claims (what is proved vs conventional)

- [proved-by-definition + test] inch = 127/5000 m, foot = 381/1250 m, yard = 1143/1250 m,
  mile = 201168/125 m, nmi = 1852 m, pound = 45359237/10⁸ kg, grain = 1/7000 lb
  (= 64.79891 mg exactly under the 1959 definition — the historical grain value and the
  1959 fraction coincide exactly), troy ounce = 480 gr, carat = 1/5000 kg, US gallon =
  231 in³ = 473176473/1.25×10¹¹ m³, liter = 10⁻³ m³, torr = 101325/760 Pa = 20265/152 Pa,
  knot = 463/900 m/s, mph = 1397/3125 m/s, angle units as exact rationals of a turn
  (arcsec = 1/1,296,000 turn), Julian year = 31,557,600 s. Golden tests assert the reduced
  fractions; property tests assert composition and roundtrips.
- [measured, flagged] psi is the only `ConventionalApprox` entry (6894.757 Pa). The exact
  rational value via pound-force (0.45359237 kg × 9.80665 m/s² / 0.0254² m² =
  6894.757293168… Pa) is noted in the entry but NOT shipped at 0.1.0 (task-directed).
- [proved-by-definition] constants: c = 299,792,458 m/s (SI 1983), g₀ = 9.80665 m/s²
  (1901 convention).

## 4. Overflow behavior (honest limits)

- i128 boundary is real: the fixed sample 123456789/10⁸ composed with floz/tbsp/tsp → Tl
  (factor ratio ≈ 10²², reverse ≈ 10²²) exceeds i128 in the intermediate product →
  `ConversionError::Overflow` (typed, 3 skips of 14,016). [measured]
- Dimension i8 exponent overflow returns `None` (checked), never wrapping. [proved]
- Extreme values (near i128::MAX) convert with typed `Overflow`, never silent. [test]

## 5. Kills / bugs found during validation (kept honest)

1. **Generator typo: metre base factor (1, 1000) instead of (1, 1)** — all 10 prefixed
   length entries were off by 10³. Roundtrip/composition properties did NOT catch it
   (self-consistent factors); golden factor tests did. Fixed; golden tests now include
   mm/km/µm/um/Tm↔fm sanity. [measured]
2. **arcsec factor was 1/3600 turn instead of 1/1,296,000** — caught by golden test
   (`factor("arcmin","arcsec")` gave 1/6). Fixed. [measured]
3. **Short ton and stone factors miscomputed during authoring** (90.718474 kg and
   12.69998636 kg instead of 907.18474 kg and 6.35029318 kg) — caught by golden tests.
   Fixed. [measured]

Lesson logged: roundtrip/composition properties verify *consistency*, not *correctness
against the definitions*; golden-value tests are the load-bearing wall for factor
accuracy.

## 6. Gate log (all run in this directory) [measured]

| Gate | Result |
|---|---|
| `cargo test` (debug, stable) | 23/23 pass |
| `cargo test --release` | 23/23 pass |
| `cargo +1.79.0 test` (MSRV) | 23/23 pass |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps` | clean |
| `cargo package` | 16 files, 85.5 KiB, verified |
| `cargo build --release --target thumbv7em-none-eabihf` | builds (target pre-installed) |

The 0.1.0 build session did not publish or commit (per that session's task
gates). The crate was subsequently published on crates.io; max version at
this prose correction is 0.1.2. [verified-by-fetch]

## 7. Design decisions (documented)

- Prefix range: **femto…tera** (9 prefixes, µ with ASCII alias u), applied to the 7 base
  unit symbols + liter; kg = kilo+gram is the SI base unit of mass (gram stored as
  1/1000 kg). [design]
- Names use American spelling ("millimeter"); lookups are symbol-first then name,
  case-sensitive (documented: `Ms` yes, `mS` no; `S` vs `s`; `B` vs `b`; `T` vs `Tm`). [design]
- No const-generic `Quantity<D>` at 0.1.0: runtime dimension checks + typed errors keep
  the crate usable without type-level machinery; tradeoff documented in `quantity.rs`. [design]
- Radian absent (irrational factor vs turn); Gy/Sv dimensionally identical (documented
  semantic limit); dimensionless class mixes data and angle units (dimension checks guard
  physics, not semantics). [design]

## 8. Remaining risks

- Factor correctness beyond the golden-tested pairs rests on chain construction
  (prefix × base, chain ratios); the composition property covers internal consistency,
  and 40+ golden assertions cover the published definitions, but a full NIST/BIPM
  500-pair cross-check (WIDE-IDEATION thesis) is not done at 0.1.0. [unverified]
- `thumbv7em` build is compile-only; no on-target runtime test was run. [unverified]
- Adoption thesis (outside builder pull) unmeasurable at build time. [unverified]
