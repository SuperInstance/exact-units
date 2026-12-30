//! Dimension vectors over the seven SI base dimensions.
//!
//! A [`Dimension`] is seven i8 exponents — kilogram, metre, second, ampere,
//! kelvin, mole, candela — stored in a plain struct so it is const-constructible
//! and const-comparable (`PartialEq`/`Eq`/`Ord` are derived). All algebra
//! is checked: i8 exponent overflow returns `None` instead of wrapping.
//!
//! ```
//! use exact_units::{DIM_M, DIM_KG_M_S2};
//! const LEN: exact_units::Dimension = DIM_M;
//! const FORCE: exact_units::Dimension = DIM_KG_M_S2;
//! assert_eq!(DIM_M.mul(&DIM_M).unwrap(), exact_units::Dimension::new(0, 2, 0, 0, 0, 0, 0));
//! assert!(FORCE.div(&DIM_M).unwrap() != LEN);
//! ```

/// Exponent vector over the SI base dimensions (kg, m, s, A, K, mol, cd).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dimension {
    /// Exponent of kilogram.
    pub kg: i8,
    /// Exponent of metre.
    pub m: i8,
    /// Exponent of second.
    pub s: i8,
    /// Exponent of ampere.
    pub a: i8,
    /// Exponent of kelvin.
    pub k: i8,
    /// Exponent of mole.
    pub mol: i8,
    /// Exponent of candela.
    pub cd: i8,
}

impl Dimension {
    /// Build a dimension vector directly.
    pub const fn new(kg: i8, m: i8, s: i8, a: i8, k: i8, mol: i8, cd: i8) -> Dimension {
        Dimension {
            kg,
            m,
            s,
            a,
            k,
            mol,
            cd,
        }
    }

    /// Dimensionless (all exponents zero). Multiplicative identity.
    pub const ONE: Dimension = Dimension {
        kg: 0,
        m: 0,
        s: 0,
        a: 0,
        k: 0,
        mol: 0,
        cd: 0,
    };

    /// Checked multiplication (exponent addition). `None` on i8 overflow.
    pub fn mul(&self, other: &Dimension) -> Option<Dimension> {
        Some(Dimension {
            kg: self.kg.checked_add(other.kg)?,
            m: self.m.checked_add(other.m)?,
            s: self.s.checked_add(other.s)?,
            a: self.a.checked_add(other.a)?,
            k: self.k.checked_add(other.k)?,
            mol: self.mol.checked_add(other.mol)?,
            cd: self.cd.checked_add(other.cd)?,
        })
    }

    /// Checked division (exponent subtraction). `None` on i8 overflow.
    pub fn div(&self, other: &Dimension) -> Option<Dimension> {
        Some(Dimension {
            kg: self.kg.checked_sub(other.kg)?,
            m: self.m.checked_sub(other.m)?,
            s: self.s.checked_sub(other.s)?,
            a: self.a.checked_sub(other.a)?,
            k: self.k.checked_sub(other.k)?,
            mol: self.mol.checked_sub(other.mol)?,
            cd: self.cd.checked_sub(other.cd)?,
        })
    }

    /// Checked power (exponent multiplication). `None` on i8 overflow.
    pub fn pow(&self, n: i8) -> Option<Dimension> {
        Some(Dimension {
            kg: self.kg.checked_mul(n)?,
            m: self.m.checked_mul(n)?,
            s: self.s.checked_mul(n)?,
            a: self.a.checked_mul(n)?,
            k: self.k.checked_mul(n)?,
            mol: self.mol.checked_mul(n)?,
            cd: self.cd.checked_mul(n)?,
        })
    }

    /// True when all exponents are zero.
    pub const fn is_dimensionless(&self) -> bool {
        self.kg == 0
            && self.m == 0
            && self.s == 0
            && self.a == 0
            && self.k == 0
            && self.mol == 0
            && self.cd == 0
    }
}

/// SI base dimensions as public constants.
pub const DIM_KG: Dimension = Dimension {
    kg: 1,
    m: 0,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_M: Dimension = Dimension {
    kg: 0,
    m: 1,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_S: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 1,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_A: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 0,
    a: 1,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_K: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 0,
    a: 0,
    k: 1,
    mol: 0,
    cd: 0,
};
pub const DIM_MOL: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 0,
    a: 0,
    k: 0,
    mol: 1,
    cd: 0,
};
pub const DIM_CD: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 1,
};

/// Common derived dimensions (kg m^2 s^-2 = J, etc.).
pub const DIM_M2: Dimension = Dimension {
    kg: 0,
    m: 2,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_M3: Dimension = Dimension {
    kg: 0,
    m: 3,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M_S2: Dimension = Dimension {
    kg: 1,
    m: 1,
    s: -2,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M1_S2: Dimension = Dimension {
    kg: 1,
    m: -1,
    s: -2,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S2: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -2,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S3: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -3,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_A_S: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: 1,
    a: 1,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S3_A1: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -3,
    a: -1,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_S1: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: -1,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S3_A2: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -3,
    a: -2,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG1_M2_S3_A2: Dimension = Dimension {
    kg: -1,
    m: -2,
    s: 3,
    a: 2,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG1_M2_S4_A2: Dimension = Dimension {
    kg: -1,
    m: -2,
    s: 4,
    a: 2,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S2_A1: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -2,
    a: -1,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_S2_A1: Dimension = Dimension {
    kg: 1,
    m: 0,
    s: -2,
    a: -1,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_KG_M2_S2_A2: Dimension = Dimension {
    kg: 1,
    m: 2,
    s: -2,
    a: -2,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_CD_M2: Dimension = Dimension {
    kg: 0,
    m: -2,
    s: 0,
    a: 0,
    k: 0,
    mol: 0,
    cd: 1,
};
pub const DIM_M2_S2: Dimension = Dimension {
    kg: 0,
    m: 2,
    s: -2,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
pub const DIM_MOL_S1: Dimension = Dimension {
    kg: 0,
    m: 0,
    s: -1,
    a: 0,
    k: 0,
    mol: 1,
    cd: 0,
};
/// metre per second (speed).
pub const DIM_M_S: Dimension = Dimension {
    kg: 0,
    m: 1,
    s: -1,
    a: 0,
    k: 0,
    mol: 0,
    cd: 0,
};
