# exact-units

**Exact rational unit conversion and dimensional checks — no float drift on exact
definitions.** Zero dependencies, `#![no_std]`, `#![forbid(unsafe_code)]`. Conversion
factors are reduced i128 rationals; every operation is checked and overflow is a typed
error, never silent. The f64 path exists for display only and is explicitly marked
approximate.

This is a Round-2 R&D crate (v0.1.0), built against `portfolio/WIDE-IDEATION.md` §2
row 7 ("Exact rational unit conversion + dimensional checks; no float drift on exact
definitions").

```toml
[dependencies]
exact-units = "0.1"
```

Docs: <https://docs.rs/exact-units>.

## The one sentence you must not misread

**Only `ExactByDefinition` catalog entries are exact.** One entry (`psi`) ships as
`ConventionalApprox`: 6894.757 Pa is the conventional rounded value, not the exact
rational value via pound-force (documented in the entry's note, not shipped at 0.1.0).
The float helpers (`Rational::to_f64`, `Unit::factor_to_base_f64`, `Quantity::to_f64`,
`Quantity::convert_to_f64`) are approximate by construction. Exactness claims apply to
the rational path only.

## Quickstart

```rust
use exact_units::{Rational, Unit};
let inch = Unit::lookup("in").unwrap();
let metre = Unit::lookup("m").unwrap();
let factor = inch.factor_to(metre).unwrap(); // 127/5000, exact
let twelve = Rational::new(12, 1).unwrap();
let metres = exact_units::convert_exact(twelve, "in", "m").unwrap();
assert_eq!(metres, Rational::new(381, 1250).unwrap()); // 0.3048 m
```

## What is in the catalog (0.1.0: 147 entries)

- **SI prefixes femto … tera** (f, p, n, µ/u, m, k, M, G, T) applied to the seven base
  unit symbols (m, g, s, A, K, mol, cd) and to liter (l). `kg` is kilo+gram — the SI
  base unit of mass; gram is stored as 1/1000 kg. Both `µm` and the ASCII alias `um`
  resolve. Names use American spelling ("millimeter", not "millimetre").
- **Bare SI base units** and **19 bare SI derived units** (N, Pa, J, W, C, V, Hz, Ω,
  S, F, Wb, T, H, lm, lx, Bq, Gy, Sv, kat).
- **Non-SI units accepted for use with the SI**: minute, hour, day, week, Julian year
  (exactly 365.25 days), liter (= dm³), tonne, bar, standard atmosphere, angstrom
  (exactly 10⁻¹⁰ m), knot.
- **Exact imperial/US chains**: inch (exactly 127/5000 m), foot, yard, mile (exactly
  201168/125 m = 1609.344 m), nautical mile (1852 m), pound (exactly 45359237/10⁸ kg),
  ounce, grain (1/7000 lb — equals the historical 64.79891 mg exactly under the 1959
  definition), short ton, stone, troy ounce (480 gr), troy pound (5760 gr), carat
  (exactly 200 mg), US gallon (exactly 231 in³) with quart/pint/cup/fluid ounce/
  tablespoon/teaspoon chains.
- **Pressure**: bar, atm, torr (exactly 101325/760 Pa), psi (conventional — see above).
- **Speed**: knot (1852/3600 m/s), mph (1609.344/3600 m/s).
- **Angle**: turn, degree, arcmin, arcsec as exact rationals of a turn.
- **Data**: byte, bit.
- **Exact constants** (`constants` module): speed of light 299792458 m/s (exact by
  definition, SI 1983), standard gravity 9.80665 m/s² (exact by definition, 1901).

## API

| Item | Role |
|---|---|
| `Rational` | checked i128 rationals, always reduced; `to_f64` approximate |
| `Dimension` | i8 exponents over (kg, m, s, A, K, mol, cd); const-comparable; checked mul/div/pow |
| `Unit` | catalog entry: symbol, name, dimension, reduced factor, `Basis`, note |
| `Unit::lookup` | symbol-first then name, case-sensitive, no alloc |
| `Unit::factor_to` | exact factor between two units; typed `DimensionMismatch` |
| `factor(from, to)` | string lookup convenience |
| `convert_exact(value, from, to)` | exact conversion, ONE application, reduced once |
| `Quantity` | runtime-checked value+unit wrapper; `convert_to` exact, `to_f64` approximate |
| `ConversionError` | `UnknownUnit` / `DimensionMismatch` / `Overflow` / `InvalidRational` |

## Typed errors, never silent

Dimension mismatches, unknown units, and i128/i8 overflow are typed
(`ConversionError`). Nothing wraps, panics, or rounds silently in the exact path.

## Case sensitivity (documented)

Lookup is case-sensitive and symbol-first. Notable distinctions: `Ms` (megasecond)
exists but `mS` (milli-siemens) does not — prefixes attach to base-unit symbols and
liter only; `S` (siemens) vs `s` (second); `B` (byte) vs `b` (bit); `T` (tesla) vs
tera-prefixed symbols like `Tm`.

## Documented limits

- `psi` is `ConventionalApprox` (6894.757 Pa rounded); the exact rational value via
  pound-force (6894.757293168… Pa) is noted but not shipped at 0.1.0.
- **Radian is absent**: its factor against a turn is irrational (2/π), outside the
  exact-rational model. Angle units are exact rationals of a turn instead.
- **Gy and Sv are dimensionally identical**; a Gy↔Sv conversion passes the dimension
  check but is physically meaningless. The catalog is the only semantic guard.
- **Dimensionless units share one dimension class**: byte↔degree passes the dimension
  check. Dimension checks guard physics, not semantics.
- Prefixes attach to base-unit symbols and liter only (no prefixed derived units,
  e.g. `km/h` is not a catalog entry; compose with `Rational` if needed).
- Extreme factor ratios times large values can exceed i128 — that returns
  `ConversionError::Overflow`, typed, never silent.
- No const-generic `Quantity<D>` layer at 0.1.0: runtime checks keep the crate usable
  without type-level machinery. The tradeoff is documented in `quantity.rs`.

## Demand statement (measured)

- crates.io name `exact-units`: **HTTP 404** (free) — fetched 2026-12-30 via
  `curl -A 'superinstance-research-staging' https://crates.io/api/v1/crates/exact-units`
  [measured].
- **uom 0.38.0**: 16,485,394 all-time downloads, `updated_at` 2026-02-14T13:27:32Z
  [measured, crates.io API, same fetch].
- **dimensioned 0.8.0**: 1,298,478 all-time downloads, `updated_at`
  2022-04-29T03:49:49Z — roughly 4.7 years stale at build time [measured].
- Neither incumbent ships exact-rational conversion factors with checked arithmetic
  and typed errors; that staleness/precision gap is the wedge (WIDE-IDEATION.md §2
  row 7, ADOPT P5).

## Validation

- 23 tests (10 catalog + 4 property + 9 doctests) pass in debug **and** release.
- Property tests (fixed-seed SplitMix64): roundtrip identity over 1,752 same-dimension
  catalog pairs × sample values = 14,016 checks, **0 violations** (3 typed overflow
  skips at the i128 boundary); factor composition over 29,967 triples, **0 mismatches**;
  12/12 known-bad dimension combos rejected (100%).
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`,
  `RUSTDOCFLAGS='-D warnings' cargo doc --no-deps`, and `cargo package` all clean.
- MSRV **1.79** verified with `cargo +1.79.0 test`; cross-build for
  `thumbv7em-none-eabihf` (release) verified.

## License

MIT OR Apache-2.0 (see LICENSE-MIT / LICENSE-APACHE).
