# Changelog## [0.1.3] - 2027-01-01

### Changed
- RESULTS.md: the 0.1.0 gate log no longer says the crate is unpublished.
  The crate was subsequently published on crates.io. The 2026-12-30 HTTP 404
  demand measurement stays, qualified as history. No code change.

## [0.1.1] - 2026-12-30

### Changed
- README: replaced internal-process sections (demand statements, naming notes) with user-facing scope and landscape text. No code changes.



All notable changes to this crate will be documented in this file.

## 0.1.0 — 2026-12-30

- Initial release.
- `Rational`: checked i128 rationals, always reduced/normalized; `to_f64` marked
  approximate.
- `Dimension`: i8 exponent vectors over the seven SI base dimensions, const-comparable,
  checked mul/div/pow.
- Catalog of 147 units (146 `ExactByDefinition`, 1 `ConventionalApprox` = psi):
  SI prefixes femto…tera over base units + liter, bare SI base/derived units,
  time units, exact imperial/US chains, pressure, speed, angle rationals of a turn,
  byte/bit.
- `factor`, `convert_exact` (one application), `Unit::lookup` (case-sensitive,
  symbol-first, no alloc), runtime-checked `Quantity`.
- Typed `ConversionError` (UnknownUnit / DimensionMismatch / Overflow /
  InvalidRational); overflow never silent.
- Exact constants: speed of light, standard gravity.
- Property tests (fixed-seed SplitMix64): roundtrip 0 violations, composition
  0 mismatches, 12/12 bad-combo rejection.
- `#![no_std]`, `#![forbid(unsafe_code)]`, zero dependencies, MSRV 1.79.
