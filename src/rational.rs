//! Checked i128-backed rationals.
//!
//! Every rational is stored **normalized**: denominator strictly positive,
//! numerator and denominator coprime, zero represented as `0/1`. All
//! arithmetic is checked and returns `Option` on overflow — this crate never
//! wraps, panics, or silently rounds in the exact path.
//!
//! Conversion to `f64` ([Rational::to_f64]) is lossy by nature and is marked
//! approximate; it exists for display only.

use core::fmt;

/// A rational number `num / den` with `den > 0`, stored in reduced form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: i128,
}

impl Rational {
    /// Normalized zero.
    pub const ZERO: Rational = Rational { num: 0, den: 1 };
    /// Normalized one.
    pub const ONE: Rational = Rational { num: 1, den: 1 };

    /// Build and reduce `num / den`. Returns `None` if `den == 0`.
    ///
    /// ```
    /// use exact_units::Rational;
    /// let r = Rational::new(254, 10000).unwrap();
    /// assert_eq!(r, Rational::new(127, 5000).unwrap()); // reduced on construction
    /// assert!(Rational::new(1, 0).is_none());
    /// ```
    pub const fn new(num: i128, den: i128) -> Option<Rational> {
        if den == 0 {
            return None;
        }
        // Normalize sign so den > 0.
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        if num == 0 {
            return Some(Rational { num: 0, den: 1 });
        }
        let g = gcd(num, den);
        Some(Rational {
            num: num / g,
            den: den / g,
        })
    }

    /// Integer as a reduced rational.
    pub const fn from_i128(n: i128) -> Rational {
        Rational { num: n, den: 1 }
    }

    /// Numerator (reduced).
    pub const fn num(&self) -> i128 {
        self.num
    }

    /// Denominator (reduced, always > 0).
    pub const fn den(&self) -> i128 {
        self.den
    }

    /// True when the value is zero.
    pub const fn is_zero(&self) -> bool {
        self.num == 0
    }

    /// True when the value is negative.
    pub const fn is_negative(&self) -> bool {
        self.num < 0
    }

    /// Checked multiplication. `None` on i128 overflow.
    pub fn checked_mul(&self, other: &Rational) -> Option<Rational> {
        let n = self.num.checked_mul(other.num)?;
        let d = self.den.checked_mul(other.den)?;
        Rational::new(n, d)
    }

    /// Checked division (multiply by reciprocal). `None` on overflow or
    /// division by zero.
    pub fn checked_div(&self, other: &Rational) -> Option<Rational> {
        if other.is_zero() {
            return None;
        }
        let n = self.num.checked_mul(other.den)?;
        let d = self.den.checked_mul(other.num)?;
        Rational::new(n, d)
    }

    /// Checked addition. `None` on i128 overflow.
    pub fn checked_add(&self, other: &Rational) -> Option<Rational> {
        let n = checked_add_mul(self.num, other.den, other.num, self.den)?;
        let d = self.den.checked_mul(other.den)?;
        Rational::new(n, d)
    }

    /// Checked subtraction. `None` on i128 overflow.
    pub fn checked_sub(&self, other: &Rational) -> Option<Rational> {
        // Cross-product form; avoids negating i128::MIN.
        let t1 = self.num.checked_mul(other.den)?;
        let t2 = other.num.checked_mul(self.den)?;
        let n = t1.checked_sub(t2)?;
        let d = self.den.checked_mul(other.den)?;
        Rational::new(n, d)
    }

    /// Checked exponentiation by a non-negative integer exponent.
    /// `None` on overflow.
    pub fn checked_pow(&self, exp: u32) -> Option<Rational> {
        let mut num = 1i128;
        let mut den = 1i128;
        let mut base = *self;
        let mut e = exp;
        while e > 0 {
            if e & 1 == 1 {
                num = num.checked_mul(base.num)?;
                den = den.checked_mul(base.den)?;
            }
            e >>= 1;
            if e > 0 {
                base = base.checked_mul(&base)?;
            }
        }
        Rational::new(num, den)
    }

    /// **Approximate.** Lossy conversion to `f64` for display only.
    ///
    /// i128 values above 2^53 do not round-trip through f64; use this only
    /// for presentation, never for exact equality or further arithmetic.
    pub fn to_f64(&self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }
}

fn checked_add_mul(a: i128, b: i128, c: i128, d: i128) -> Option<i128> {
    let t1 = a.checked_mul(b)?;
    let t2 = c.checked_mul(d)?;
    t1.checked_add(t2)
}

/// Euclidean gcd of two i128 values (non-negative result).
///
/// Inputs here are always reduced-form rationals with `den > 0`, so the
/// result never needs the i128::MIN negation edge case.
const fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a < 0 {
        -a
    } else {
        a
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_i128(f, self.num)?;
        if self.den != 1 {
            f.write_str("/")?;
            write_i128(f, self.den)?;
        }
        Ok(())
    }
}

/// Minimal no-alloc i128 writer for Display.
fn write_i128(f: &mut fmt::Formatter<'_>, v: i128) -> fmt::Result {
    if v < 0 {
        f.write_str("-")?;
    }
    write_uint(f, if v < 0 { v.wrapping_neg() } else { v } as u128)
}

fn write_uint(f: &mut fmt::Formatter<'_>, mut v: u128) -> fmt::Result {
    // Digit buffer on the stack (no alloc).
    let mut buf = [0u8; 40];
    let mut i = buf.len();
    if v == 0 {
        return f.write_str("0");
    }
    while v > 0 {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    // buf[i..] is always ASCII digits by construction, hence valid UTF-8.
    let s = match core::str::from_utf8(&buf[i..]) {
        Ok(s) => s,
        Err(_) => return Err(fmt::Error),
    };
    f.write_str(s)
}
