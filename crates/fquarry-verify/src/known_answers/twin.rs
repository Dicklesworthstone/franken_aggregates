#![forbid(unsafe_code)]
//! `GATE-TWIN-01` M0 known-answer reference engine and verifier-local domain mirrors
//! (`BD-021.14` / `fq-gwx`).
//!
//! Std-only, zero-float (`BigNat`/`BigRat`/`TwinRatio`), `#![forbid(unsafe_code)]`, with zero
//! `fquarry-core` or `toml` crate edges. Covers all 20 frozen M0 controls in exact §28.8 order:
//! - Base semantic controls (`TWIN-B01..TWIN-B12`, 12 cases)
//! - Adversarial decision & information-cut controls (`TWIN-A1..TWIN-A3`, 3 cases)
//! - `IssuerPropertyDisclosure` (S-K Item 1304) controls (`TWIN-P1..TWIN-P5`, 5 cases)
//!
//! Also includes executable fixture-level mutated controls (`mut-01`, `mut-02`).
//!
//! Disclosure: no production `fquarry-ingest::spine` or `fquarry-market::public` exists on HEAD
//! (M1 packages, `BD-051.01` / `BD-051.02`, `GATE-TWIN-02` / `GATE-TWIN-07`). All §28.4/§29.4/§31.4
//! types in this module are verifier-local mirrors.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

// ============================================================================
// Constants, roster metadata, and registered refusal codes (registries/refusals.toml)
// ============================================================================

pub const GATE_TWIN_01_ID: &str = "GATE-TWIN-01";
pub const GATE_TWIN_01_ROSTER_ID: &str = "gate-twin-01-m0-v1";
pub const GATE_TWIN_01_CUT: &str = "m0-gate-twin-01-cut-001";
pub const TWIN_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_twin_01.fixture.v1";

/// Exact NIST conversion factor: `1 short ton = 0.90718474 metric tonne = 45359237 / 50000000 t`.
pub const EXACT_ST_TO_MT_NUM: i128 = 45_359_237;
pub const EXACT_ST_TO_MT_DEN: u128 = 50_000_000;

pub const FQUARRY_REF_252: &str = "FQUARRY-REF-252";
pub const FQUARRY_REF_252_EXIT: u8 = 7;
pub const FQUARRY_REF_254: &str = "FQUARRY-REF-254";
pub const FQUARRY_REF_254_EXIT: u8 = 3;
pub const FQUARRY_REF_270: &str = "FQUARRY-REF-270";
pub const FQUARRY_REF_270_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_450: &str = "FQUARRY-REF-450";
pub const FQUARRY_REF_450_EXIT: u8 = 4;
pub const FQUARRY_REF_451: &str = "FQUARRY-REF-451";
pub const FQUARRY_REF_451_EXIT: u8 = 6;
pub const FQUARRY_REF_452: &str = "FQUARRY-REF-452";
pub const FQUARRY_REF_452_EXIT: u8 = 4;
pub const FQUARRY_REF_870: &str = "FQUARRY-REF-870";
pub const FQUARRY_REF_870_EXIT: u8 = 3;

/// Registered `(code, exit)` table verified against live `registries/refusals.toml`.
pub const REGISTERED_TWIN_REFUSALS: [(&str, u8); 8] = [
    (FQUARRY_REF_252, FQUARRY_REF_252_EXIT),
    (FQUARRY_REF_254, FQUARRY_REF_254_EXIT),
    (FQUARRY_REF_270, FQUARRY_REF_270_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_450, FQUARRY_REF_450_EXIT),
    (FQUARRY_REF_451, FQUARRY_REF_451_EXIT),
    (FQUARRY_REF_452, FQUARRY_REF_452_EXIT),
    (FQUARRY_REF_870, FQUARRY_REF_870_EXIT),
];

/// Exact 20-case §28.8 roster order (`TWIN-B01..B12`, `TWIN-A1..A3`, `TWIN-P1..P5`).
pub const GATE_TWIN_01_STEP_IDS: [&str; 20] = [
    "twin-b01-id-collision",
    "twin-b02-permit-vs-measurement-group",
    "twin-b03-portable-history",
    "twin-b04-permit-county-rollover",
    "twin-b05-ownership-lookahead",
    "twin-b06-qualification-expiry",
    "twin-b07-omitted-route",
    "twin-b08-unit-mismatch",
    "twin-b09-duplicate-flow",
    "twin-b10-suppression",
    "twin-b11-circular-validation",
    "twin-b12-mass-conservation",
    "twin-a1-opposite-decisions",
    "twin-a2-sold-use-vs-extraction",
    "twin-a3-dispatch-information-cut",
    "twin-p1-property-support",
    "twin-p2-withheld-property",
    "twin-p3-none-individually-material",
    "twin-p4-production-not-capacity",
    "twin-p5-reserves-stay-issuer-claims",
];

pub const GATE_TWIN_01_CASE_IDS: [&str; 20] = [
    "TWIN-B01", "TWIN-B02", "TWIN-B03", "TWIN-B04", "TWIN-B05", "TWIN-B06", "TWIN-B07", "TWIN-B08",
    "TWIN-B09", "TWIN-B10", "TWIN-B11", "TWIN-B12", "TWIN-A1", "TWIN-A2", "TWIN-A3", "TWIN-P1",
    "TWIN-P2", "TWIN-P3", "TWIN-P4", "TWIN-P5",
];

/// Registered executable fixture-level mutation controls replayed by `rerun_gate_twin_01_v1`.
pub const GATE_TWIN_01_MUTATED_CONTROL_IDS: [&str; 2] = [
    "mut-01-a1-breakeven-30000",
    "mut-02-b09-doubled-leg-stale-expectation",
];

pub const PINNED_GATE_TWIN_01_FIXTURES: [(&str, &str); 20] = [
    (
        "twin-b01-id-collision",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b01-id-collision.toml"),
    ),
    (
        "twin-b02-permit-vs-measurement-group",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-b02-permit-vs-measurement-group.toml"
        ),
    ),
    (
        "twin-b03-portable-history",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b03-portable-history.toml"),
    ),
    (
        "twin-b04-permit-county-rollover",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-b04-permit-county-rollover.toml"
        ),
    ),
    (
        "twin-b05-ownership-lookahead",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b05-ownership-lookahead.toml"),
    ),
    (
        "twin-b06-qualification-expiry",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-b06-qualification-expiry.toml"
        ),
    ),
    (
        "twin-b07-omitted-route",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b07-omitted-route.toml"),
    ),
    (
        "twin-b08-unit-mismatch",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b08-unit-mismatch.toml"),
    ),
    (
        "twin-b09-duplicate-flow",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b09-duplicate-flow.toml"),
    ),
    (
        "twin-b10-suppression",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b10-suppression.toml"),
    ),
    (
        "twin-b11-circular-validation",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b11-circular-validation.toml"),
    ),
    (
        "twin-b12-mass-conservation",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-b12-mass-conservation.toml"),
    ),
    (
        "twin-a1-opposite-decisions",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-a1-opposite-decisions.toml"),
    ),
    (
        "twin-a2-sold-use-vs-extraction",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-a2-sold-use-vs-extraction.toml"
        ),
    ),
    (
        "twin-a3-dispatch-information-cut",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-a3-dispatch-information-cut.toml"
        ),
    ),
    (
        "twin-p1-property-support",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-p1-property-support.toml"),
    ),
    (
        "twin-p2-withheld-property",
        include_str!("../../fixtures/known_answers/gate-twin-01/twin-p2-withheld-property.toml"),
    ),
    (
        "twin-p3-none-individually-material",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-p3-none-individually-material.toml"
        ),
    ),
    (
        "twin-p4-production-not-capacity",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-p4-production-not-capacity.toml"
        ),
    ),
    (
        "twin-p5-reserves-stay-issuer-claims",
        include_str!(
            "../../fixtures/known_answers/gate-twin-01/twin-p5-reserves-stay-issuer-claims.toml"
        ),
    ),
];

// ============================================================================
// Typed refusal error (computed by oracle paths, never copied from fixtures)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwinRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl TwinRefusal {
    pub fn new(code: &str, exit_code: u8, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            exit_code,
            detail: detail.into(),
        }
    }

    pub fn confidentiality_diff(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_252, FQUARRY_REF_252_EXIT, detail)
    }

    pub fn suppressed_to_zero(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_254, FQUARRY_REF_254_EXIT, detail)
    }

    pub fn validation_ancestry(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_270, FQUARRY_REF_270_EXIT, detail)
    }

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_439, FQUARRY_REF_439_EXIT, detail)
    }

    pub fn candidate_cannot_certify(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_450, FQUARRY_REF_450_EXIT, detail)
    }

    pub fn unwitnessed_cut(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_451, FQUARRY_REF_451_EXIT, detail)
    }

    pub fn incompatible_basis(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_452, FQUARRY_REF_452_EXIT, detail)
    }

    pub fn approval_expired_or_invalid(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_870, FQUARRY_REF_870_EXIT, detail)
    }
}

impl fmt::Display for TwinRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for TwinRefusal {}

// ============================================================================
// Exact zero-float arithmetic: BigNat, BigRat, and canonical TwinRatio
// ============================================================================

const BASE: u128 = 1_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigNat {
    limbs: Vec<u32>,
}

impl BigNat {
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub fn one() -> Self {
        Self { limbs: vec![1] }
    }

    pub fn from_u128(mut v: u128) -> Self {
        let mut limbs = Vec::new();
        while v > 0 {
            limbs.push((v % BASE) as u32);
            v /= BASE;
        }
        Self { limbs }
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn normalize(&mut self) {
        while matches!(self.limbs.last(), Some(0)) {
            self.limbs.pop();
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        let max_len = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(max_len + 1);
        let mut carry = 0u64;
        for i in 0..max_len {
            let a = self.limbs.get(i).copied().unwrap_or(0) as u64;
            let b = other.limbs.get(i).copied().unwrap_or(0) as u64;
            let sum = a + b + carry;
            out.push((sum % (BASE as u64)) as u32);
            carry = sum / (BASE as u64);
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        Self { limbs: out }
    }

    pub fn sub_checked(&self, other: &Self) -> Option<Self> {
        if self < other {
            return None;
        }
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb_a) in self.limbs.iter().enumerate() {
            let a = limb_a as i64;
            let b = other.limbs.get(i).copied().unwrap_or(0) as i64;
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(diff as u32);
        }
        let mut res = Self { limbs: out };
        res.normalize();
        Some(res)
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u64; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let prod = (a as u64) * (b as u64) + out[i + j] + carry;
                out[i + j] = prod % (BASE as u64);
                carry = prod / (BASE as u64);
            }
            let mut idx = i + other.limbs.len();
            while carry > 0 {
                let sum = out[idx] + carry;
                out[idx] = sum % (BASE as u64);
                carry = sum / (BASE as u64);
                idx += 1;
            }
        }
        let mut res = Self {
            limbs: out.into_iter().map(|v| v as u32).collect(),
        };
        res.normalize();
        res
    }

    pub fn mul_u32(&self, k: u32) -> Self {
        if self.is_zero() || k == 0 {
            return Self::zero();
        }
        let mut out = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry = 0u64;
        for &a in &self.limbs {
            let prod = (a as u64) * (k as u64) + carry;
            out.push((prod % (BASE as u64)) as u32);
            carry = prod / (BASE as u64);
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        Self { limbs: out }
    }

    pub fn div_rem(&self, divisor: &Self) -> Result<(Self, Self), TwinRefusal> {
        if divisor.is_zero() {
            return Err(TwinRefusal::proof_failed("BigNat division by zero"));
        }
        if self < divisor {
            return Ok((Self::zero(), self.clone()));
        }
        let mut q_limbs = vec![0u32; self.limbs.len()];
        let mut rem = Self::zero();
        for i in (0..self.limbs.len()).rev() {
            rem = rem
                .mul_u32(BASE as u32)
                .add(&Self::from_u128(u128::from(self.limbs[i])));
            let mut lo = 0u32;
            let mut hi = (BASE as u32) - 1;
            let mut best = 0u32;
            while lo <= hi {
                let mid = lo + (hi - lo) / 2;
                let trial = divisor.mul_u32(mid);
                if trial <= rem {
                    best = mid;
                    lo = mid + 1;
                } else {
                    if mid == 0 {
                        break;
                    }
                    hi = mid - 1;
                }
            }
            if best > 0 {
                let prod = divisor.mul_u32(best);
                rem = rem.sub_checked(&prod).unwrap_or_else(Self::zero);
            }
            q_limbs[i] = best;
        }
        let mut q = Self { limbs: q_limbs };
        q.normalize();
        Ok((q, rem))
    }

    pub fn gcd(&self, other: &Self) -> Self {
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b).expect("b is non-zero");
            a = b;
            b = r;
        }
        a
    }

    pub fn to_decimal_string(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut s = String::new();
        for (idx, &limb) in self.limbs.iter().rev().enumerate() {
            if idx == 0 {
                s.push_str(&limb.to_string());
            } else {
                s.push_str(&format!("{limb:09}"));
            }
        }
        s
    }

    pub fn to_u128(&self) -> Result<u128, TwinRefusal> {
        let mut acc = 0u128;
        for &limb in self.limbs.iter().rev() {
            acc = acc
                .checked_mul(BASE)
                .and_then(|v| v.checked_add(u128::from(limb)))
                .ok_or_else(|| TwinRefusal::proof_failed("BigNat exceeds u128"))?;
        }
        Ok(acc)
    }

    pub fn is_odd(&self) -> bool {
        self.limbs.first().copied().unwrap_or(0) % 2 == 1
    }
}

impl Ord for BigNat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs.len().cmp(&other.limbs.len()).then_with(|| {
            for i in (0..self.limbs.len()).rev() {
                let ord = self.limbs[i].cmp(&other.limbs[i]);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            Ordering::Equal
        })
    }
}

impl PartialOrd for BigNat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigRat {
    neg: bool,
    num: BigNat,
    den: BigNat,
}

impl BigRat {
    pub fn zero() -> Self {
        Self {
            neg: false,
            num: BigNat::zero(),
            den: BigNat::one(),
        }
    }

    pub fn one() -> Self {
        Self {
            neg: false,
            num: BigNat::one(),
            den: BigNat::one(),
        }
    }

    pub fn new(neg: bool, num: BigNat, den: BigNat) -> Result<Self, TwinRefusal> {
        if den.is_zero() {
            return Err(TwinRefusal::proof_failed("BigRat denominator is zero"));
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let g = num.gcd(&den);
        let (rn, _) = num.div_rem(&g)?;
        let (rd, _) = den.div_rem(&g)?;
        Ok(Self {
            neg,
            num: rn,
            den: rd,
        })
    }

    pub fn from_int(v: i128) -> Self {
        Self {
            neg: v < 0,
            num: BigNat::from_u128(v.unsigned_abs()),
            den: BigNat::one(),
        }
    }

    pub fn from_frac(num: i128, den: u128) -> Result<Self, TwinRefusal> {
        Self::new(
            num < 0,
            BigNat::from_u128(num.unsigned_abs()),
            BigNat::from_u128(den),
        )
    }

    pub fn from_ratio(r: TwinRatio) -> Self {
        Self {
            neg: r.num() < 0,
            num: BigNat::from_u128(r.num().unsigned_abs()),
            den: BigNat::from_u128(r.den()),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.neg && !self.num.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        !self.neg && !self.num.is_zero()
    }

    pub fn neg(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else {
            Self {
                neg: !self.neg,
                num: self.num.clone(),
                den: self.den.clone(),
            }
        }
    }

    pub fn add(&self, other: &Self) -> Result<Self, TwinRefusal> {
        let lhs = self.num.mul(&other.den);
        let rhs = other.num.mul(&self.den);
        let den = self.den.mul(&other.den);
        if self.neg == other.neg {
            Self::new(self.neg, lhs.add(&rhs), den)
        } else if lhs >= rhs {
            let diff = lhs.sub_checked(&rhs).unwrap_or_else(BigNat::zero);
            Self::new(self.neg, diff, den)
        } else {
            let diff = rhs.sub_checked(&lhs).unwrap_or_else(BigNat::zero);
            Self::new(other.neg, diff, den)
        }
    }

    pub fn sub(&self, other: &Self) -> Result<Self, TwinRefusal> {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Result<Self, TwinRefusal> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        Self::new(
            self.neg ^ other.neg,
            self.num.mul(&other.num),
            self.den.mul(&other.den),
        )
    }

    pub fn div(&self, other: &Self) -> Result<Self, TwinRefusal> {
        if other.is_zero() {
            return Err(TwinRefusal::proof_failed("BigRat division by zero"));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        Self::new(
            self.neg ^ other.neg,
            self.num.mul(&other.den),
            self.den.mul(&other.num),
        )
    }

    pub fn to_canonical_json(&self) -> String {
        let sign = if self.is_negative() { "-" } else { "" };
        format!(
            r#"{{"num":"{sign}{}","den":"{}"}}"#,
            self.num.to_decimal_string(),
            self.den.to_decimal_string()
        )
    }

    /// Exact half-even rounding to `10^-scale` minor integer units (e.g. `scale = 2` for cents).
    pub fn round_half_even_scaled(&self, scale: u32) -> Result<i128, TwinRefusal> {
        let mut factor = BigNat::one();
        for _ in 0..scale {
            factor = factor.mul_u32(10);
        }
        let scaled_num = self.num.mul(&factor);
        let (mut q, rem) = scaled_num.div_rem(&self.den)?;
        let twice_rem = rem.mul_u32(2);
        match twice_rem.cmp(&self.den) {
            Ordering::Greater => q = q.add(&BigNat::one()),
            Ordering::Equal if q.is_odd() => q = q.add(&BigNat::one()),
            Ordering::Less | Ordering::Equal => {}
        }
        let mag = q.to_u128()?;
        if self.neg {
            if mag == (i128::MAX as u128) + 1 {
                Ok(i128::MIN)
            } else {
                let signed = i128::try_from(mag)
                    .map_err(|_| TwinRefusal::proof_failed("rounded magnitude exceeds i128"))?;
                Ok(-signed)
            }
        } else {
            i128::try_from(mag)
                .map_err(|_| TwinRefusal::proof_failed("rounded magnitude exceeds i128"))
        }
    }
}

impl Ord for BigRat {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.num.mul(&other.den).cmp(&other.num.mul(&self.den)),
            (true, true) => other.num.mul(&self.den).cmp(&self.num.mul(&other.den)),
        }
    }
}

impl PartialOrd for BigRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Canonical `i128 / u128` exact rational mirroring §12.4 `ExactRatio` wire encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TwinRatio {
    num: i128,
    den: u128,
}

impl TwinRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, TwinRefusal> {
        if den == 0 {
            return Err(TwinRefusal::proof_failed("TwinRatio denominator is zero"));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let g = gcd_u128(num.unsigned_abs(), den);
        let reduced_num = if num < 0 {
            let mag = num.unsigned_abs() / g;
            if mag == (i128::MAX as u128) + 1 {
                i128::MIN
            } else {
                -(mag as i128)
            }
        } else {
            (num.unsigned_abs() / g) as i128
        };
        Ok(Self {
            num: reduced_num,
            den: den / g,
        })
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> u128 {
        self.den
    }

    pub fn to_big(self) -> BigRat {
        BigRat::from_ratio(self)
    }

    pub fn to_canonical_json(self) -> String {
        format!(r#"{{"num":"{}","den":"{}"}}"#, self.num, self.den)
    }

    pub fn parse_canonical_json(s: &str) -> Result<Self, TwinRefusal> {
        let rest = s.strip_prefix(r#"{"num":""#).ok_or_else(|| {
            TwinRefusal::proof_failed(format!("invalid canonical ExactRatio `{s}`"))
        })?;
        let (num_str, rest) = rest.split_once(r#"","den":""#).ok_or_else(|| {
            TwinRefusal::proof_failed(format!("invalid canonical ExactRatio `{s}`"))
        })?;
        let den_str = rest.strip_suffix(r#""}"#).ok_or_else(|| {
            TwinRefusal::proof_failed(format!("invalid canonical ExactRatio `{s}`"))
        })?;
        if num_str.is_empty() || den_str.is_empty() {
            return Err(TwinRefusal::proof_failed(format!(
                "empty numerator or denominator in `{s}`"
            )));
        }
        let num: i128 = num_str.parse().map_err(|_| {
            TwinRefusal::proof_failed(format!("invalid numerator `{num_str}` in `{s}`"))
        })?;
        let den: u128 = den_str.parse().map_err(|_| {
            TwinRefusal::proof_failed(format!("invalid denominator `{den_str}` in `{s}`"))
        })?;
        if den == 0 {
            return Err(TwinRefusal::proof_failed(format!(
                "zero denominator in `{s}`"
            )));
        }
        let canonical = Self::new(num, den)?;
        if canonical.to_canonical_json() != s {
            return Err(TwinRefusal::proof_failed(format!(
                "non-canonical ExactRatio `{s}`; expected `{}`",
                canonical.to_canonical_json()
            )));
        }
        Ok(canonical)
    }
}

impl Ord for TwinRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_big().cmp(&other.to_big())
    }
}

impl PartialOrd for TwinRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ============================================================================
// Verifier-local §28.4, §29.4, §31.4, and §38.4 domain mirrors
// ============================================================================

/// Distinct identifier namespaces (`ADR-TWIN-02`). Colliding raw strings in different namespaces
/// are never equal and never automatically merged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IdNamespace {
    MshaMineId,
    StatePermitId,
    SiteId,
    PlantId,
    EntityId,
    SourceSnapshotId,
    ObservationId,
    IdentityEdgeId,
    CandidateSetId,
    IssuerDisclosureSelectionId,
    CountyFips,
    DivisionId,
}

impl IdNamespace {
    pub fn parse(s: &str) -> Result<Self, TwinRefusal> {
        match s {
            "MshaMineId" => Ok(Self::MshaMineId),
            "StatePermitId" => Ok(Self::StatePermitId),
            "SiteId" => Ok(Self::SiteId),
            "PlantId" => Ok(Self::PlantId),
            "EntityId" => Ok(Self::EntityId),
            "SourceSnapshotId" => Ok(Self::SourceSnapshotId),
            "ObservationId" => Ok(Self::ObservationId),
            "IdentityEdgeId" => Ok(Self::IdentityEdgeId),
            "CandidateSetId" => Ok(Self::CandidateSetId),
            "IssuerDisclosureSelectionId" => Ok(Self::IssuerDisclosureSelectionId),
            "CountyFips" => Ok(Self::CountyFips),
            "DivisionId" => Ok(Self::DivisionId),
            other => Err(TwinRefusal::proof_failed(format!(
                "unknown IdNamespace `{other}`"
            ))),
        }
    }
}

/// Opaque typed element identifier keyed by `(namespace, raw)` (`ADR-TWIN-02`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TypedElementId {
    pub namespace: IdNamespace,
    pub raw: String,
}

impl TypedElementId {
    pub fn new(namespace: IdNamespace, raw: impl Into<String>) -> Self {
        Self {
            namespace,
            raw: raw.into(),
        }
    }
}

/// Relation key family (`§28.4`, `ADR-TWIN-02`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RelationKey {
    SamePhysicalSite,
    LegalParent,
    AdministrativeController,
    PermitCrosswalk,
    MeasurementGroup,
    QualificationApproval,
}

impl RelationKey {
    pub fn parse(s: &str) -> Result<Self, TwinRefusal> {
        match s {
            "SamePhysicalSite" => Ok(Self::SamePhysicalSite),
            "LegalParent" => Ok(Self::LegalParent),
            "AdministrativeController" => Ok(Self::AdministrativeController),
            "PermitCrosswalk" => Ok(Self::PermitCrosswalk),
            "MeasurementGroup" => Ok(Self::MeasurementGroup),
            "QualificationApproval" => Ok(Self::QualificationApproval),
            other => Err(TwinRefusal::proof_failed(format!(
                "unknown RelationKey `{other}`"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationPurpose {
    Rollup,
    Ownership,
    Qualification,
    ValidationBlocking,
    Crosswalk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationGrade {
    A,
    B,
    C,
    U,
}

/// Bitemporal validity, first-availability, and recording stamp (`INV-TWIN-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TemporalStamp {
    pub valid_start: i64,
    pub valid_end: Option<i64>,
    pub first_available: i64,
    pub recorded_at: i64,
}

/// Verifier-local mirror of §28.4 `IdentityEdge`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityEdge {
    pub id: String,
    pub relation: RelationKey,
    pub from: TypedElementId,
    pub to: TypedElementId,
    pub time: TemporalStamp,
    pub purpose: RelationPurpose,
    pub grade: RelationGrade,
    pub evidence: Vec<String>,
    pub alternatives: String,
    pub supersedes: Option<String>,
}

/// Half-open time interval `[start, end)` (`§28.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TimeInterval {
    pub start: i64,
    pub end: i64,
}

impl TimeInterval {
    pub fn new(start: i64, end: i64) -> Result<Self, TwinRefusal> {
        if start >= end {
            return Err(TwinRefusal::incompatible_basis(format!(
                "invalid half-open interval [{start}, {end})"
            )));
        }
        Ok(Self { start, end })
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}

/// Verifier-local mirror of §28.4 `OperationEpisode` (`INV-TWIN-3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationEpisode {
    pub plant: TypedElementId,
    pub possible_hosts: Vec<TypedElementId>,
    pub assigned_host: Option<TypedElementId>,
    pub valid: TimeInterval,
    pub hours: i128,
    pub mass_quanta: i128,
    pub evidence: Vec<String>,
}

/// Verifier-local mirror of §29.4 `ObservationOperator` (all 12 variants verbatim).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObservationOperator {
    RegistryActivity,
    OperatorHours,
    GrossExtraction,
    SaleableOutput,
    SoldOrUsedByProducer,
    Shipments,
    InventoryChange,
    IssuerAsp,
    IssuerPropertyProduction,
    DesignCapacity,
    AvailableCapacity,
    IncrementalAvailableOutput,
}

impl ObservationOperator {
    pub fn parse(s: &str) -> Result<Self, TwinRefusal> {
        match s {
            "RegistryActivity" => Ok(Self::RegistryActivity),
            "OperatorHours" => Ok(Self::OperatorHours),
            "GrossExtraction" => Ok(Self::GrossExtraction),
            "SaleableOutput" => Ok(Self::SaleableOutput),
            "SoldOrUsedByProducer" => Ok(Self::SoldOrUsedByProducer),
            "Shipments" => Ok(Self::Shipments),
            "InventoryChange" => Ok(Self::InventoryChange),
            "IssuerAsp" => Ok(Self::IssuerAsp),
            "IssuerPropertyProduction" => Ok(Self::IssuerPropertyProduction),
            "DesignCapacity" => Ok(Self::DesignCapacity),
            "AvailableCapacity" => Ok(Self::AvailableCapacity),
            "IncrementalAvailableOutput" => Ok(Self::IncrementalAvailableOutput),
            other => Err(TwinRefusal::proof_failed(format!(
                "unknown ObservationOperator `{other}`"
            ))),
        }
    }

    pub fn is_capacity_operator(self) -> bool {
        matches!(
            self,
            Self::DesignCapacity | Self::AvailableCapacity | Self::IncrementalAvailableOutput
        )
    }
}

/// Verifier-local mirror of §38.4 `SourceObservationClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceObservationClass {
    PublisherSeries,
    IssuerCompanyMetric,
    IssuerSummaryReserveTable,
    IssuerPropertyDisclosure,
    IssuerSelectionStatement,
    ContractMeasurand,
}

impl SourceObservationClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PublisherSeries => "PublisherSeries",
            Self::IssuerCompanyMetric => "IssuerCompanyMetric",
            Self::IssuerSummaryReserveTable => "IssuerSummaryReserveTable",
            Self::IssuerPropertyDisclosure => "IssuerPropertyDisclosure",
            Self::IssuerSelectionStatement => "IssuerSelectionStatement",
            Self::ContractMeasurand => "ContractMeasurand",
        }
    }
}

/// Mass unit classification enforcing `source_ton_unverified` and coal exclusion (`TWIN-B08`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TwinMassUnit {
    ShortTon,
    MetricTonne,
    SourceTonUnverified,
    CoalAnnualProduction,
}

/// Typed absence classification (`G-TWIN-1`, `TWIN-B10`, `TWIN-P3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AbsenceKind {
    WithheldW,
    Redacted,
    Uncollected,
    IssuerSelectionStatement,
    Unavailable,
}

impl AbsenceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WithheldW => "WithheldW",
            Self::Redacted => "Redacted",
            Self::Uncollected => "Uncollected",
            Self::IssuerSelectionStatement => "IssuerSelectionStatement",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellValue {
    Observed(i128),
    Suppressed(AbsenceKind),
}

/// Validation lineage role (`INV-TWIN-5`, `TWIN-B11`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LineageRole {
    IndependentTarget,
    EstimatorInput,
    ReconciliationDiagnostic,
    ForecastOfPublishedSeries,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValidationClaimKind {
    IndependentStructuralTest,
    ForecastOfPublishedSeries,
    ReconciliationDiagnostic,
}

/// Registered mass quantum specification identifier (`TWIN-B12`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MassQuantumSpecId(pub String);

// ============================================================================
// §31.4 Orthogonal BoundStatuses and total BoundDisposition derivation table
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeasibilityStatus {
    PairedThroughout,
    ProposedInfeasible,
    BaselineUnavailable,
    AllInfeasible,
    Open,
    Conflict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DirectionStatus {
    Positive,
    Negative,
    ExactZero,
    FeasibleReversal,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialityStatus {
    AbovePositiveMargin,
    BeyondNegativeMargin,
    WithinMargin,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoverageStatus {
    ExactPhysicalScope,
    JointStatisticalScope,
    ConditionalOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NumericalProofStatus {
    VerifiedOuter,
    Unverified,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BoundStatuses {
    pub feasibility: FeasibilityStatus,
    pub direction: DirectionStatus,
    pub materiality: MaterialityStatus,
    pub coverage: CoverageStatus,
    pub proof: NumericalProofStatus,
}

/// Exact §31.4 compact routing summary (`plan lines 9379-9382`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoundDisposition {
    CertifiedSign,
    ExactIndifference,
    FeasibleSignFlip,
    BelowMateriality,
    EnclosureUnresolved,
    ProposedInfeasible,
    AllActionsInfeasible,
    BaselineUnavailable,
    ModelConflict,
}

impl BoundDisposition {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CertifiedSign => "CertifiedSign",
            Self::ExactIndifference => "ExactIndifference",
            Self::FeasibleSignFlip => "FeasibleSignFlip",
            Self::BelowMateriality => "BelowMateriality",
            Self::EnclosureUnresolved => "EnclosureUnresolved",
            Self::ProposedInfeasible => "ProposedInfeasible",
            Self::AllActionsInfeasible => "AllActionsInfeasible",
            Self::BaselineUnavailable => "BaselineUnavailable",
            Self::ModelConflict => "ModelConflict",
        }
    }
}

/// Classify an exact rational enclosure `[lower, upper]` against nonnegative materiality margin `m`
/// into the five orthogonal §31.4 `BoundStatuses` fields (strict `L > m` and `U < -m`, inclusive
/// `[-m, m]` within margin; `[-4, 4]` distinguishes witnessed `FeasibleReversal` from `Unresolved`).
pub fn classify_interval_statuses(
    lower: &BigRat,
    upper: &BigRat,
    margin: &BigRat,
    has_opposite_sign_witnesses: bool,
    feasibility: FeasibilityStatus,
    coverage: CoverageStatus,
    proof: NumericalProofStatus,
) -> Result<BoundStatuses, TwinRefusal> {
    if lower > upper {
        return Err(TwinRefusal::proof_failed(
            "invalid interval: lower bound exceeds upper bound",
        ));
    }
    if margin.is_negative() {
        return Err(TwinRefusal::proof_failed(
            "materiality margin must be non-negative",
        ));
    }
    let zero = BigRat::zero();
    let direction = if *lower == zero && *upper == zero {
        DirectionStatus::ExactZero
    } else if *lower > zero {
        DirectionStatus::Positive
    } else if *upper < zero {
        DirectionStatus::Negative
    } else if has_opposite_sign_witnesses && *lower < zero && *upper > zero {
        DirectionStatus::FeasibleReversal
    } else {
        DirectionStatus::Unresolved
    };

    let neg_margin = margin.neg();
    let materiality = if *lower > *margin {
        MaterialityStatus::AbovePositiveMargin
    } else if *upper < neg_margin {
        MaterialityStatus::BeyondNegativeMargin
    } else if *lower >= neg_margin && *upper <= *margin {
        MaterialityStatus::WithinMargin
    } else {
        MaterialityStatus::Unresolved
    };

    Ok(BoundStatuses {
        feasibility,
        direction,
        materiality,
        coverage,
        proof,
    })
}

/// Exact total derivation of §31.4 `BoundDisposition` from `BoundStatuses` (rows 1-9, first match wins).
pub fn derive_bound_disposition(s: &BoundStatuses) -> BoundDisposition {
    // Row 1: AllInfeasible or Conflict
    match s.feasibility {
        FeasibilityStatus::AllInfeasible => return BoundDisposition::AllActionsInfeasible,
        FeasibilityStatus::Conflict => return BoundDisposition::ModelConflict,
        // Row 2: ProposedInfeasible or BaselineUnavailable
        FeasibilityStatus::ProposedInfeasible => return BoundDisposition::ProposedInfeasible,
        FeasibilityStatus::BaselineUnavailable => return BoundDisposition::BaselineUnavailable,
        // Row 3 (feasibility half): Open
        FeasibilityStatus::Open => return BoundDisposition::EnclosureUnresolved,
        FeasibilityStatus::PairedThroughout => {}
    }
    // Row 3 (proof half): Unverified
    if s.proof == NumericalProofStatus::Unverified {
        return BoundDisposition::EnclosureUnresolved;
    }
    // Row 4: ExactZero
    if s.direction == DirectionStatus::ExactZero {
        return BoundDisposition::ExactIndifference;
    }
    // Row 5: WithinMargin
    if s.materiality == MaterialityStatus::WithinMargin {
        return BoundDisposition::BelowMateriality;
    }
    // Row 6: FeasibleReversal
    if s.direction == DirectionStatus::FeasibleReversal {
        return BoundDisposition::FeasibleSignFlip;
    }
    // Row 7: Unresolved direction or materiality
    if s.direction == DirectionStatus::Unresolved || s.materiality == MaterialityStatus::Unresolved
    {
        return BoundDisposition::EnclosureUnresolved;
    }
    // Row 8 & Row 9: beyond-margin sign with ExactPhysicalScope/JointStatisticalScope vs ConditionalOnly
    let beyond_margin_sign = matches!(
        (s.direction, s.materiality),
        (
            DirectionStatus::Positive,
            MaterialityStatus::AbovePositiveMargin
        ) | (
            DirectionStatus::Negative,
            MaterialityStatus::BeyondNegativeMargin
        )
    );
    if beyond_margin_sign {
        match s.coverage {
            CoverageStatus::ExactPhysicalScope | CoverageStatus::JointStatisticalScope => {
                BoundDisposition::CertifiedSign
            }
            CoverageStatus::ConditionalOnly => BoundDisposition::EnclosureUnresolved,
        }
    } else {
        BoundDisposition::EnclosureUnresolved
    }
}

// ============================================================================
// General semantic evaluators (TWIN-B01..B12, TWIN-A1..A3, TWIN-P1..P5)
// ============================================================================

/// Result of resolving colliding native IDs and a fuzzy candidate chain (`TWIN-B01`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentityGraphResolution {
    pub distinct_typed_ids: usize,
    pub automatic_merges: usize,
    pub chain_merge_authorized: bool,
}

/// Evaluate namespace isolation and fuzzy-chain non-transitivity (`ADR-TWIN-02`, `INV-TWIN-2`).
pub fn evaluate_identity_resolution(
    left: &TypedElementId,
    right: &TypedElementId,
    fuzzy_edges: &[IdentityEdge],
    has_contradiction: bool,
) -> IdentityGraphResolution {
    let mut ids = BTreeSet::new();
    ids.insert(left.clone());
    ids.insert(right.clone());
    // Different namespaces never auto-merge even when raw strings collide; fuzzy edges (grade != A)
    // and contradictions confer zero merge authority (INV-TWIN-2).
    let any_grade_a_direct = fuzzy_edges.iter().any(|e| {
        e.grade == RelationGrade::A
            && e.relation == RelationKey::SamePhysicalSite
            && ((&e.from == left && &e.to == right) || (&e.from == right && &e.to == left))
    });
    let automatic_merges = usize::from(left == right || (any_grade_a_direct && !has_contradiction));
    let chain_merge_authorized = false;
    IdentityGraphResolution {
        distinct_typed_ids: ids.len(),
        automatic_merges,
        chain_merge_authorized,
    }
}

/// Request a certified `SamePhysicalSite` link between `from` and `to`: requires a direct Grade-A
/// non-contradicted edge at `(valid_at, known_at)`; otherwise refuses `FQUARRY-REF-450` (exit 4).
pub fn certify_identity_relation(
    edges: &[IdentityEdge],
    from: &TypedElementId,
    to: &TypedElementId,
    relation: RelationKey,
    has_contradiction: bool,
    valid_at: i64,
    known_at: i64,
) -> Result<IdentityEdge, TwinRefusal> {
    if has_contradiction {
        return Err(TwinRefusal::candidate_cannot_certify(
            "explicit identifier, role, or simultaneous-location contradiction blocks certified union",
        ));
    }
    let found = edges.iter().find(|e| {
        e.relation == relation
            && e.grade == RelationGrade::A
            && e.time.valid_start <= valid_at
            && e.time.valid_end.is_none_or(|end| valid_at < end)
            && e.time.first_available <= known_at
            && ((&e.from == from && &e.to == to) || (&e.from == to && &e.to == from))
    });
    found.cloned().ok_or_else(|| {
        TwinRefusal::candidate_cannot_certify(format!(
            "candidate/fuzzy evidence cannot certify {relation:?} between {:?}:{} and {:?}:{}",
            from.namespace, from.raw, to.namespace, to.raw
        ))
    })
}

/// Permit-level observation carrying an optional candidate `measurement_group` (`TWIN-B02`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermitMeasurementRow {
    pub permit_id: String,
    pub site_name: String,
    pub quantity_source_tons: i128,
    pub hours: i128,
    pub measurement_group: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasurementGroupAlternatives {
    pub retained_unmerged_rows: usize,
    pub independent_sum_source_tons: i128,
    pub shared_sum_source_tons: i128,
    pub unresolved_sensitivity_source_tons: i128,
}

/// Compute exact independent vs shared-measurement roll-up alternatives without merging permits.
pub fn evaluate_measurement_group_alternatives(
    rows: &[PermitMeasurementRow],
) -> Result<MeasurementGroupAlternatives, TwinRefusal> {
    let mut independent = 0i128;
    let mut shared = 0i128;
    let mut seen_groups: BTreeMap<&str, i128> = BTreeMap::new();
    for row in rows {
        independent = independent
            .checked_add(row.quantity_source_tons)
            .ok_or_else(|| TwinRefusal::proof_failed("independent sum overflow"))?;
        match row.measurement_group.as_deref() {
            Some(mg) => {
                if !seen_groups.contains_key(mg) {
                    seen_groups.insert(mg, row.quantity_source_tons);
                    shared = shared
                        .checked_add(row.quantity_source_tons)
                        .ok_or_else(|| TwinRefusal::proof_failed("shared sum overflow"))?;
                }
            }
            None => {
                shared = shared
                    .checked_add(row.quantity_source_tons)
                    .ok_or_else(|| TwinRefusal::proof_failed("shared sum overflow"))?;
            }
        }
    }
    let sensitivity = independent
        .checked_sub(shared)
        .ok_or_else(|| TwinRefusal::proof_failed("sensitivity underflow"))?;
    Ok(MeasurementGroupAlternatives {
        retained_unmerged_rows: rows.len(),
        independent_sum_source_tons: independent,
        shared_sum_source_tons: shared,
        unresolved_sensitivity_source_tons: sensitivity,
    })
}

/// Validate a calibration/holdout split: splitting any shared `measurement_group` across folds
/// refuses with `FQUARRY-REF-270` (exit 3, `SharedSamplingUnit`).
pub fn check_validation_split(
    calibration: &[PermitMeasurementRow],
    holdout: &[PermitMeasurementRow],
) -> Result<(), TwinRefusal> {
    let cal_groups: BTreeSet<&str> = calibration
        .iter()
        .filter_map(|r| r.measurement_group.as_deref())
        .collect();
    for row in holdout {
        if let Some(mg) = row.measurement_group.as_deref()
            && cal_groups.contains(mg)
        {
            return Err(TwinRefusal::validation_ancestry(format!(
                "SharedSamplingUnit: measurement_group `{mg}` appears in both calibration and holdout"
            )));
        }
    }
    Ok(())
}

/// Result of cutting and rolling up portable plant episodes (`INV-TWIN-3`, `TWIN-B03`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortableCutResult {
    pub cut_episode_count: usize,
    pub hours_by_host: BTreeMap<String, i128>,
    pub mass_by_host: BTreeMap<String, i128>,
    pub total_hours: i128,
    pub total_mass_quanta: i128,
    pub unresolved_overlaps: Vec<Vec<TypedElementId>>,
}

/// Enforce `INV-TWIN-3`: one host per concurrent operating interval; cut sequential episodes at
/// transitions before rolling up hours/mass; reject concurrent dual-host allocations (`FQUARRY-REF-452`).
pub fn cut_and_validate_portable_episodes(
    episodes: &[OperationEpisode],
) -> Result<PortableCutResult, TwinRefusal> {
    let mut by_plant: BTreeMap<&TypedElementId, Vec<&OperationEpisode>> = BTreeMap::new();
    for ep in episodes {
        by_plant.entry(&ep.plant).or_default().push(ep);
    }

    let mut hours_by_host: BTreeMap<String, i128> = BTreeMap::new();
    let mut mass_by_host: BTreeMap<String, i128> = BTreeMap::new();
    let mut total_hours = 0i128;
    let mut total_mass = 0i128;
    let mut cut_episode_count = 0usize;
    let mut unresolved_overlaps = Vec::new();

    for eps in by_plant.values() {
        for (i, a) in eps.iter().enumerate() {
            for b in eps.iter().skip(i + 1) {
                if a.valid.overlaps(b.valid)
                    && a.assigned_host.is_some()
                    && b.assigned_host.is_some()
                {
                    return Err(TwinRefusal::incompatible_basis(format!(
                        "INV-TWIN-3 violated: portable plant `{}` allocated to concurrent overlapping intervals [{}, {}) and [{}, {})",
                        a.plant.raw, a.valid.start, a.valid.end, b.valid.start, b.valid.end
                    )));
                }
            }
        }
        for ep in eps {
            match &ep.assigned_host {
                Some(host) => {
                    cut_episode_count += 1;
                    *hours_by_host.entry(host.raw.clone()).or_insert(0) += ep.hours;
                    *mass_by_host.entry(host.raw.clone()).or_insert(0) += ep.mass_quanta;
                    total_hours += ep.hours;
                    total_mass += ep.mass_quanta;
                }
                None => {
                    if ep.possible_hosts.len() > 1 {
                        unresolved_overlaps.push(ep.possible_hosts.clone());
                    } else {
                        return Err(TwinRefusal::incompatible_basis(
                            "unassigned portable episode must retain >1 candidate hosts",
                        ));
                    }
                }
            }
        }
    }

    Ok(PortableCutResult {
        cut_episode_count,
        hours_by_host,
        mass_by_host,
        total_hours,
        total_mass_quanta: total_mass,
        unresolved_overlaps,
    })
}

/// Native permit/county vintage row (`TWIN-B04`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VintageRecord {
    pub permit_id: String,
    pub county_fips: String,
    pub vintage_year: i32,
    pub mass_quanta: i128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatedCrosswalk {
    pub from_permit: String,
    pub to_permit: String,
    pub from_county_fips: String,
    pub to_county_fips: String,
    pub from_vintage: i32,
    pub to_vintage: i32,
    pub effective_date: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VintageRollupResult {
    pub retained_native_rows: usize,
    pub total_quanta: i128,
}

/// Roll up records across permit/county vintages: requires an explicit `DatedCrosswalk` whenever
/// records span distinct vintages; otherwise refuses `FQUARRY-REF-452` (exit 4).
pub fn evaluate_vintage_rollup(
    records: &[VintageRecord],
    crosswalks: &[DatedCrosswalk],
) -> Result<VintageRollupResult, TwinRefusal> {
    if records.is_empty() {
        return Err(TwinRefusal::incompatible_basis("empty vintage record set"));
    }
    let vintages: BTreeSet<i32> = records.iter().map(|r| r.vintage_year).collect();
    if vintages.len() > 1 {
        let mut sorted: Vec<&VintageRecord> = records.iter().collect();
        sorted.sort_by_key(|r| r.vintage_year);
        for pair in sorted.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if a.vintage_year != b.vintage_year {
                let covered = crosswalks.iter().any(|cw| {
                    cw.from_permit == a.permit_id
                        && cw.to_permit == b.permit_id
                        && cw.from_county_fips == a.county_fips
                        && cw.to_county_fips == b.county_fips
                        && cw.from_vintage == a.vintage_year
                        && cw.to_vintage == b.vintage_year
                });
                if !covered {
                    return Err(TwinRefusal::incompatible_basis(format!(
                        "vintage-mismatched roll-up ({} -> {}) lacks explicit dated crosswalk",
                        a.vintage_year, b.vintage_year
                    )));
                }
            }
        }
    }
    let mut total = 0i128;
    for r in records {
        total = total
            .checked_add(r.mass_quanta)
            .ok_or_else(|| TwinRefusal::proof_failed("vintage rollup overflow"))?;
    }
    Ok(VintageRollupResult {
        retained_native_rows: records.len(),
        total_quanta: total,
    })
}

/// Bitemporal relation assertion (`INV-TWIN-1`, `TWIN-B05`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BitemporalAssertion {
    pub id: String,
    pub relation: RelationKey,
    pub subject: TypedElementId,
    pub object: TypedElementId,
    pub valid_start: i64,
    pub valid_end: Option<i64>,
    pub first_available: i64,
    pub recorded_at: i64,
    pub supersedes: Option<String>,
    pub asset_scoped: bool,
}

/// Exact bitemporal `as_of(valid_at, known_at)` selection (`INV-TWIN-1`).
/// Never returns any assertion with `first_available > known_at`. A superseding assertion only
/// takes effect at or after its own `first_available` time.
pub fn select_as_of<'a>(
    assertions: &'a [BitemporalAssertion],
    subject: &TypedElementId,
    relation: RelationKey,
    valid_at: i64,
    known_at: i64,
) -> Option<&'a BitemporalAssertion> {
    let visible: Vec<&BitemporalAssertion> = assertions
        .iter()
        .filter(|a| {
            &a.subject == subject
                && a.relation == relation
                && a.valid_start <= valid_at
                && a.valid_end.is_none_or(|end| valid_at < end)
                && a.first_available <= known_at
        })
        .collect();
    let superseded_ids: BTreeSet<&str> = visible
        .iter()
        .filter_map(|a| a.supersedes.as_deref())
        .collect();
    visible
        .into_iter()
        .filter(|a| !superseded_ids.contains(a.id.as_str()))
        .max_by_key(|a| {
            (
                a.valid_start,
                a.first_available,
                a.recorded_at,
                a.id.as_str(),
            )
        })
}

/// Check a prospective cut requiring assertion `required_id`: if that assertion was not yet
/// available at `known_at` (`first_available > known_at`), refuses with `FQUARRY-REF-451` (exit 6).
pub fn check_prospective_cut<'a>(
    assertions: &'a [BitemporalAssertion],
    subject: &TypedElementId,
    relation: RelationKey,
    required_object: &TypedElementId,
    valid_at: i64,
    known_at: i64,
) -> Result<&'a BitemporalAssertion, TwinRefusal> {
    let selected = select_as_of(assertions, subject, relation, valid_at, known_at);
    if let Some(a) = selected
        && &a.object == required_object
    {
        return Ok(a);
    }
    Err(TwinRefusal::unwitnessed_cut(format!(
        "prospective cut at (valid_at={valid_at}, known_at={known_at}) cannot use relation {relation:?} -> `{}` before availability",
        required_object.raw
    )))
}

/// Program/issuer/material/use/edition-keyed qualification key (`TWIN-B06`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct QualificationKey {
    pub program: String,
    pub issuer: String,
    pub producer_id: String,
    pub material_code: String,
    pub use_class: String,
    pub method_edition: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualificationRecord {
    pub key: QualificationKey,
    pub rating_value: TwinRatio,
    pub valid_start: i64,
    pub valid_end: i64,
    pub active: bool,
    pub covers_yard_lot: bool,
}

/// Lookup an exact program/use/edition qualification at `load_date` (`TWIN-B06`, `X6 §3`).
/// Refuses expired, inactive, wrong-use, wrong-program, or unapproved yard-lot requests with
/// `FQUARRY-REF-870` (exit 3).
pub fn evaluate_qualification_lookup(
    records: &[QualificationRecord],
    query: &QualificationKey,
    load_date: i64,
    is_yard_lot: bool,
) -> Result<TwinRatio, TwinRefusal> {
    let rec = records.iter().find(|r| &r.key == query).ok_or_else(|| {
        TwinRefusal::approval_expired_or_invalid(format!(
            "no approval for program=`{}` producer=`{}` material=`{}` use=`{}` edition=`{}`",
            query.program,
            query.producer_id,
            query.material_code,
            query.use_class,
            query.method_edition
        ))
    })?;
    if !rec.active || load_date < rec.valid_start || load_date > rec.valid_end {
        return Err(TwinRefusal::approval_expired_or_invalid(format!(
            "approval expired or inactive on load_date={load_date} (valid {}..={})",
            rec.valid_start, rec.valid_end
        )));
    }
    if is_yard_lot && !rec.covers_yard_lot {
        return Err(TwinRefusal::approval_expired_or_invalid(
            "source qualification does not qualify a yard lot without explicit yard coverage",
        ));
    }
    Ok(rec.rating_value)
}

/// Route candidate for exact delivered-cost & omitted-route evaluation (`TWIN-B07`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteCandidate {
    pub candidate_id: String,
    pub origin_in_source_county: bool,
    pub qualified: bool,
    pub fob_usd_per_st: BigRat,
    pub road_miles: Option<BigRat>,
    pub road_rate_usd_per_st_mi: Option<BigRat>,
    pub rail_usd_per_st: BigRat,
    pub transfer_handling_usd_per_st: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveredRouteEvaluation {
    pub eligible_costs: BTreeMap<String, BigRat>,
    pub disqualified_ids: Vec<String>,
    pub cheapest_delivered_id: String,
    pub cheapest_delivered_usd_per_st: BigRat,
    pub shortest_eligible_last_mile_id: String,
    pub cost_gap_usd_per_st: BigRat,
    pub clipped_out_qualified_ids: Vec<String>,
}

/// Evaluate delivered costs over `candidates`. Refuses missing or negative edge weights BEFORE
/// search with `FQUARRY-REF-452` (exit 4; no `1.0` default allowed).
pub fn evaluate_delivered_routes(
    candidates: &[RouteCandidate],
    apply_source_county_clip: bool,
) -> Result<DeliveredRouteEvaluation, TwinRefusal> {
    // Validate all weights before search (reject absent/negative weights; never default to 1.0).
    for c in candidates {
        let Some(miles) = &c.road_miles else {
            return Err(TwinRefusal::incompatible_basis(format!(
                "route `{}` has absent road_miles weight (default 1.0 forbidden)",
                c.candidate_id
            )));
        };
        let Some(rate) = &c.road_rate_usd_per_st_mi else {
            return Err(TwinRefusal::incompatible_basis(format!(
                "route `{}` has absent road_rate weight (default 1.0 forbidden)",
                c.candidate_id
            )));
        };
        if miles.is_negative()
            || rate.is_negative()
            || c.fob_usd_per_st.is_negative()
            || c.rail_usd_per_st.is_negative()
            || c.transfer_handling_usd_per_st.is_negative()
        {
            return Err(TwinRefusal::incompatible_basis(format!(
                "route `{}` has negative cost or distance weight",
                c.candidate_id
            )));
        }
    }

    let mut eligible_costs = BTreeMap::new();
    let mut eligible_miles: Vec<(&str, &BigRat)> = Vec::new();
    let mut disqualified_ids = Vec::new();
    let mut clipped_out_qualified_ids = Vec::new();

    for c in candidates {
        if !c.qualified {
            disqualified_ids.push(c.candidate_id.clone());
            continue;
        }
        if apply_source_county_clip && !c.origin_in_source_county {
            clipped_out_qualified_ids.push(c.candidate_id.clone());
            continue;
        }
        let miles = c.road_miles.as_ref().expect("validated above");
        let rate = c.road_rate_usd_per_st_mi.as_ref().expect("validated above");
        let delivered = c
            .fob_usd_per_st
            .add(&rate.mul(miles)?)?
            .add(&c.rail_usd_per_st)?
            .add(&c.transfer_handling_usd_per_st)?;
        eligible_costs.insert(c.candidate_id.clone(), delivered);
        eligible_miles.push((c.candidate_id.as_str(), miles));
    }

    let (cheapest_id, cheapest_cost) = eligible_costs
        .iter()
        .min_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))
        .ok_or_else(|| TwinRefusal::incompatible_basis("no eligible delivered route found"))?;
    let max_cost = eligible_costs
        .values()
        .max()
        .ok_or_else(|| TwinRefusal::incompatible_basis("no eligible delivered route found"))?;
    let gap = max_cost.sub(cheapest_cost)?;
    let (shortest_lm_id, _) = eligible_miles
        .into_iter()
        .min_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))
        .ok_or_else(|| TwinRefusal::incompatible_basis("no eligible last-mile route found"))?;

    Ok(DeliveredRouteEvaluation {
        cheapest_delivered_id: cheapest_id.clone(),
        cheapest_delivered_usd_per_st: cheapest_cost.clone(),
        shortest_eligible_last_mile_id: shortest_lm_id.to_string(),
        cost_gap_usd_per_st: gap,
        eligible_costs,
        disqualified_ids,
        clipped_out_qualified_ids,
    })
}

/// Exact verified mass conversion (`ShortTon <-> MetricTonne` via `0.90718474`). Refuses
/// `SourceTonUnverified` and `CoalAnnualProduction` with `FQUARRY-REF-452` (exit 4).
pub fn convert_verified_mass(
    value: &BigRat,
    from: TwinMassUnit,
    to: TwinMassUnit,
) -> Result<BigRat, TwinRefusal> {
    if matches!(
        from,
        TwinMassUnit::SourceTonUnverified | TwinMassUnit::CoalAnnualProduction
    ) || matches!(
        to,
        TwinMassUnit::SourceTonUnverified | TwinMassUnit::CoalAnnualProduction
    ) {
        return Err(TwinRefusal::incompatible_basis(format!(
            "cannot convert unverified or non-aggregates mass unit ({from:?} -> {to:?})"
        )));
    }
    let factor = BigRat::from_frac(EXACT_ST_TO_MT_NUM, EXACT_ST_TO_MT_DEN)?;
    match (from, to) {
        (TwinMassUnit::ShortTon, TwinMassUnit::ShortTon)
        | (TwinMassUnit::MetricTonne, TwinMassUnit::MetricTonne) => Ok(value.clone()),
        (TwinMassUnit::ShortTon, TwinMassUnit::MetricTonne) => value.mul(&factor),
        (TwinMassUnit::MetricTonne, TwinMassUnit::ShortTon) => value.div(&factor),
        _ => unreachable!(),
    }
}

/// Sum verified mass items into `target_unit`; refuses any unverified or coal item (`FQUARRY-REF-452`).
pub fn sum_verified_masses(
    items: &[(BigRat, TwinMassUnit)],
    target_unit: TwinMassUnit,
) -> Result<BigRat, TwinRefusal> {
    let mut sum = BigRat::zero();
    for (val, unit) in items {
        let converted = convert_verified_mass(val, *unit, target_unit)?;
        sum = sum.add(&converted)?;
    }
    Ok(sum)
}

/// Node/period/product exact integer stock/flow balance (`TWIN-B12`, `TWIN-A2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodePeriodBalance {
    pub node_id: String,
    pub period: String,
    pub product: String,
    pub quantum_spec: MassQuantumSpecId,
    pub opening: i128,
    pub saleable_created: i128,
    pub accepted_receipts: i128,
    pub closing: i128,
    pub outbound: i128,
    pub local_use: i128,
    pub recorded_loss: i128,
}

/// Enforce exact integer balance: `opening + saleable_created + accepted_receipts == closing + outbound + local_use + recorded_loss`.
pub fn verify_node_balance(bal: &NodePeriodBalance) -> Result<i128, TwinRefusal> {
    let lhs = bal
        .opening
        .checked_add(bal.saleable_created)
        .and_then(|v| v.checked_add(bal.accepted_receipts))
        .ok_or_else(|| TwinRefusal::proof_failed("balance LHS overflow"))?;
    let rhs = bal
        .closing
        .checked_add(bal.outbound)
        .and_then(|v| v.checked_add(bal.local_use))
        .and_then(|v| v.checked_add(bal.recorded_loss))
        .ok_or_else(|| TwinRefusal::proof_failed("balance RHS overflow"))?;
    let residual = lhs
        .checked_sub(rhs)
        .ok_or_else(|| TwinRefusal::proof_failed("balance residual overflow"))?;
    if residual != 0 {
        return Err(TwinRefusal::proof_failed(format!(
            "node `{}` balance open in `{}`: residual={residual} quanta",
            bal.node_id, bal.quantum_spec.0
        )));
    }
    Ok(0)
}

/// Boundary classification for lot movements (`TWIN-B09`, property test (a)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoundaryKind {
    Inbound,
    Outbound,
    InternalTransfer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotMovement {
    pub movement_key: String,
    pub lot_id: String,
    pub from_node: String,
    pub to_node: String,
    pub quanta: i128,
    pub crosses_boundary: BoundaryKind,
    pub is_final_consumption: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LotRollupResult {
    pub gross_inbound_quanta: i128,
    pub gross_outbound_quanta: i128,
    pub net_inward_quanta: i128,
    pub final_consumption_quanta: i128,
    pub internal_transfer_leg_sum: i128,
    pub naive_all_leg_sum: i128,
    pub net_by_node: BTreeMap<String, i128>,
}

/// Roll up lot movements in integer quanta (`TWIN-B09`, property test (a)):
/// - Exact net inward = gross inbound - gross outbound across boundary.
/// - Internal transfer legs cancel at internal nodes (`+q` at `to_node`, `-q` at `from_node`).
/// - Final consumption counts each final-consumption movement once (never summing intermediate transfer legs).
/// - Invariant under reordering of movements and splitting of lots/legs; rejects duplicate `movement_key`
///   with mismatched payload and negative quanta.
pub fn rollup_lot_movements(movements: &[LotMovement]) -> Result<LotRollupResult, TwinRefusal> {
    let mut seen_keys: BTreeMap<&str, &LotMovement> = BTreeMap::new();
    let mut gross_in = 0i128;
    let mut gross_out = 0i128;
    let mut final_cons = 0i128;
    let mut internal_sum = 0i128;
    let mut all_leg_sum = 0i128;
    let mut net_by_node: BTreeMap<String, i128> = BTreeMap::new();

    for mv in movements {
        if mv.quanta < 0 {
            return Err(TwinRefusal::proof_failed(
                "negative movement quanta refused",
            ));
        }
        if let Some(prev) = seen_keys.insert(mv.movement_key.as_str(), mv) {
            if prev != mv {
                return Err(TwinRefusal::proof_failed(format!(
                    "conflicting duplicate movement_key `{}`",
                    mv.movement_key
                )));
            }
            // Exact idempotent retry of identical movement key does not double-count.
            continue;
        }
        all_leg_sum = all_leg_sum
            .checked_add(mv.quanta)
            .ok_or_else(|| TwinRefusal::proof_failed("all_leg_sum overflow"))?;
        match mv.crosses_boundary {
            BoundaryKind::Inbound => {
                gross_in += mv.quanta;
                *net_by_node.entry(mv.to_node.clone()).or_insert(0) += mv.quanta;
            }
            BoundaryKind::Outbound => {
                gross_out += mv.quanta;
                *net_by_node.entry(mv.from_node.clone()).or_insert(0) -= mv.quanta;
            }
            BoundaryKind::InternalTransfer => {
                internal_sum += mv.quanta;
                *net_by_node.entry(mv.from_node.clone()).or_insert(0) -= mv.quanta;
                *net_by_node.entry(mv.to_node.clone()).or_insert(0) += mv.quanta;
            }
        }
        if mv.is_final_consumption {
            final_cons = final_cons
                .checked_add(mv.quanta)
                .ok_or_else(|| TwinRefusal::proof_failed("final_consumption overflow"))?;
        }
    }

    Ok(LotRollupResult {
        gross_inbound_quanta: gross_in,
        gross_outbound_quanta: gross_out,
        net_inward_quanta: gross_in - gross_out,
        final_consumption_quanta: final_cons,
        internal_transfer_leg_sum: internal_sum,
        naive_all_leg_sum: all_leg_sum,
        net_by_node,
    })
}

/// Retained explicit source rollup discrepancy (`TWIN-B12`, PA Potter County anchor).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetainedRollupDiscrepancy {
    pub statewide_delta: i128,
    pub county_delta: i128,
    pub matches_county: bool,
    pub plugged: bool,
}

pub fn evaluate_retained_rollup_discrepancy(
    state_row_sum: i128,
    state_printed: i128,
    county_row_sum: i128,
    county_printed: i128,
) -> RetainedRollupDiscrepancy {
    let statewide_delta = state_row_sum - state_printed;
    let county_delta = county_row_sum - county_printed;
    RetainedRollupDiscrepancy {
        statewide_delta,
        county_delta,
        matches_county: statewide_delta == county_delta,
        plugged: false,
    }
}

/// Evaluate suppression rules on cells (`TWIN-B10`): coercing any suppressed/uncollected cell
/// (`WithheldW`, `Redacted`, `Uncollected`) to numeric `0` refuses `FQUARRY-REF-254` (exit 3).
pub fn evaluate_suppression_cells(
    cells: &[(String, CellValue)],
    coerce_suppressed_to_zero: bool,
) -> Result<(i128, usize), TwinRefusal> {
    let mut observed_sum = 0i128;
    let mut suppressed_count = 0usize;
    for (id, val) in cells {
        match val {
            CellValue::Observed(v) => observed_sum += *v,
            CellValue::Suppressed(kind) => {
                if coerce_suppressed_to_zero {
                    return Err(TwinRefusal::suppressed_to_zero(format!(
                        "cell `{id}` with typed absence `{}` cannot be coerced to numeric zero",
                        kind.as_str()
                    )));
                }
                suppressed_count += 1;
            }
        }
    }
    Ok((observed_sum, suppressed_count))
}

/// Published aggregate release over a set of named cells (`TWIN-B10`, `ADJ-X2-5`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedRelease {
    pub release_id: String,
    pub covered_cell_ids: BTreeSet<String>,
    pub published_total: i128,
}

/// Enforce confidentiality differencing jointly across one or more derived releases (`TWIN-B10`):
/// - If any single release leaves exactly 1 suppressed cell uncovered (`total - observed_sum` reveals it),
///   refuses `FQUARRY-REF-252` (exit 7).
/// - If the set difference between any pair of releases isolates a single suppressed cell (`sym_diff`
///   or subset difference of suppressed sets has cardinality 1), refuses `FQUARRY-REF-252` (exit 7).
pub fn check_joint_release_differencing(
    cells: &BTreeMap<String, CellValue>,
    releases: &[PublishedRelease],
) -> Result<(), TwinRefusal> {
    let mut suppressed_sets: Vec<(&str, BTreeSet<&str>)> = Vec::with_capacity(releases.len());
    for rel in releases {
        let mut hidden: BTreeSet<&str> = BTreeSet::new();
        for cid in &rel.covered_cell_ids {
            match cells.get(cid) {
                Some(CellValue::Suppressed(_)) => {
                    hidden.insert(cid.as_str());
                }
                Some(CellValue::Observed(_)) => {}
                None => {
                    return Err(TwinRefusal::confidentiality_diff(format!(
                        "release `{}` references unknown cell `{cid}`",
                        rel.release_id
                    )));
                }
            }
        }
        if hidden.len() == 1 {
            let exposed = hidden.iter().next().copied().unwrap_or("");
            return Err(TwinRefusal::confidentiality_diff(format!(
                "release `{}` complementary margin reconstructs suppressed cell `{exposed}`",
                rel.release_id
            )));
        }
        suppressed_sets.push((rel.release_id.as_str(), hidden));
    }

    // Joint cross-release differencing audit (ADJ-X2-5): check if R_i \ R_j isolates 1 protected cell.
    for (i, (id_a, set_a)) in suppressed_sets.iter().enumerate() {
        for (id_b, set_b) in suppressed_sets.iter().skip(i + 1) {
            if set_b.is_subset(set_a) {
                let diff: Vec<&str> = set_a.difference(set_b).copied().collect();
                if diff.len() == 1 {
                    return Err(TwinRefusal::confidentiality_diff(format!(
                        "joint differencing of `{id_a}` minus `{id_b}` reconstructs protected cell `{}`",
                        diff[0]
                    )));
                }
            }
            if set_a.is_subset(set_b) {
                let diff: Vec<&str> = set_b.difference(set_a).copied().collect();
                if diff.len() == 1 {
                    return Err(TwinRefusal::confidentiality_diff(format!(
                        "joint differencing of `{id_b}` minus `{id_a}` reconstructs protected cell `{}`",
                        diff[0]
                    )));
                }
            }
        }
    }
    Ok(())
}

/// Check validation ancestry for circularity (`INV-TWIN-5`, `TWIN-B11`).
/// When any predictor ancestor is also a `LineageRole::EstimatorInput` of the target series, an
/// `IndependentStructuralTest` refuses with `FQUARRY-REF-270` (exit 3); diagnostic claims pass.
pub fn check_validation_ancestry(
    predictor_ancestors: &[String],
    target_ancestry: &[(String, LineageRole)],
    claim_kind: ValidationClaimKind,
) -> Result<(), TwinRefusal> {
    let pred_set: BTreeSet<&str> = predictor_ancestors.iter().map(String::as_str).collect();
    let overlapping_estimator_input = target_ancestry.iter().find(|(src, role)| {
        *role == LineageRole::EstimatorInput && pred_set.contains(src.as_str())
    });
    if let Some((src, _)) = overlapping_estimator_input
        && claim_kind == ValidationClaimKind::IndependentStructuralTest
    {
        return Err(TwinRefusal::validation_ancestry(format!(
            "circular validation: predictor ancestor `{src}` is an EstimatorInput of target series"
        )));
    }
    Ok(())
}

/// Enforce operator compatibility (`§29.4`, `TWIN-A2`, `TWIN-P4`): distinct operators never silently
/// merge (`SoldOrUsedByProducer != GrossExtraction`, `IssuerPropertyProduction` never populates capacity).
pub fn join_operator_observations(
    lhs: ObservationOperator,
    rhs: ObservationOperator,
) -> Result<ObservationOperator, TwinRefusal> {
    if lhs != rhs {
        return Err(TwinRefusal::incompatible_basis(format!(
            "cannot join incompatible observation operators {lhs:?} and {rhs:?}"
        )));
    }
    Ok(lhs)
}

/// Exact rational rail-option evaluator (`TWIN-A1`, `B6 §3.1`, `x6_twin_cross_exam.py`).
pub fn evaluate_rail_option_value(
    quarry_output_st: i128,
    prior_committed_st: i128,
    order_demand_st: i128,
    yard_throughput_cap_st: i128,
    displacement_usd_per_st: &BigRat,
    rail_option_cost_usd: &BigRat,
) -> Result<BigRat, TwinRefusal> {
    let available = quarry_output_st - prior_committed_st;
    let shortfall = (order_demand_st - available).max(0);
    let displaced = shortfall.min(yard_throughput_cap_st.max(0));
    let gross_savings = displacement_usd_per_st.mul(&BigRat::from_int(displaced))?;
    gross_savings.sub(rail_option_cost_usd)
}

/// Exact `TWIN-A1` decision analysis, bound disposition, foil checks, and 4 evidence mutations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailOptionRequest {
    pub a_min_st: i128,
    pub a_max_st: i128,
    pub grid_step_st: i128,
    pub order_demand_st: i128,
    pub yard_throughput_sufficient_st: i128,
    pub displacement_usd_per_st: BigRat,
    pub rail_option_cost_usd: BigRat,
    pub materiality_margin_usd: BigRat,
    pub prior_high_low_a: BigRat,
    pub prior_low_low_a: BigRat,
    pub mut_lb_output_st: i128,
    pub mut_committed_st: i128,
    pub mut_ub_output_st: i128,
    pub mut_capped_yard_st: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailOptionEvaluation {
    pub v_min_a: BigRat,
    pub v_mid_a: BigRat,
    pub v_max_a: BigRat,
    pub bound_lower: BigRat,
    pub bound_upper: BigRat,
    pub breakeven_st: BigRat,
    pub grid_positive_count: usize,
    pub grid_tie_count: usize,
    pub grid_negative_count: usize,
    pub statuses: BoundStatuses,
    pub disposition: BoundDisposition,
    pub posterior_90_foil: BigRat,
    pub posterior_10_foil: BigRat,
    pub mut_lb_usd: BigRat,
    pub mut_lb_disposition: BoundDisposition,
    pub mut_committed_usd: BigRat,
    pub mut_ub_sufficient_usd: BigRat,
    pub mut_ub_sufficient_disposition: BoundDisposition,
    pub mut_ub_capped_yard_usd: BigRat,
}

pub fn evaluate_twin_a1_rail_option(
    req: &RailOptionRequest,
) -> Result<RailOptionEvaluation, TwinRefusal> {
    if req.a_min_st > req.a_max_st || req.grid_step_st <= 0 {
        return Err(TwinRefusal::proof_failed("invalid TWIN-A1 grid bounds"));
    }
    if !req.displacement_usd_per_st.is_positive() {
        return Err(TwinRefusal::proof_failed(
            "displacement_usd_per_st must be positive",
        ));
    }
    let mid_a = (req.a_min_st + req.a_max_st) / 2;
    let v_min_a = evaluate_rail_option_value(
        req.a_min_st,
        0,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;
    let v_mid_a = evaluate_rail_option_value(
        mid_a,
        0,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;
    let v_max_a = evaluate_rail_option_value(
        req.a_max_st,
        0,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;

    // V(A) is monotone non-increasing in A, so exact enclosure over [a_min, a_max] is [V(a_max), V(a_min)].
    let bound_lower = if v_max_a <= v_min_a {
        v_max_a.clone()
    } else {
        v_min_a.clone()
    };
    let bound_upper = if v_min_a >= v_max_a {
        v_min_a.clone()
    } else {
        v_max_a.clone()
    };
    let breakeven_st = BigRat::from_int(req.order_demand_st)
        .sub(&req.rail_option_cost_usd.div(&req.displacement_usd_per_st)?)?;

    let mut pos_ct = 0usize;
    let mut tie_ct = 0usize;
    let mut neg_ct = 0usize;
    let mut a = req.a_min_st;
    while a <= req.a_max_st {
        let v = evaluate_rail_option_value(
            a,
            0,
            req.order_demand_st,
            req.yard_throughput_sufficient_st,
            &req.displacement_usd_per_st,
            &req.rail_option_cost_usd,
        )?;
        if v.is_positive() {
            pos_ct += 1;
        } else if v.is_zero() {
            tie_ct += 1;
        } else {
            neg_ct += 1;
        }
        a += req.grid_step_st;
    }

    let has_both_witnesses = bound_upper.is_positive() && bound_lower.is_negative();
    let statuses = classify_interval_statuses(
        &bound_lower,
        &bound_upper,
        &req.materiality_margin_usd,
        has_both_witnesses,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )?;
    let disposition = derive_bound_disposition(&statuses);

    // Posterior-only foils (point expectations over opposite priors).
    let one = BigRat::one();
    let posterior_90_foil = req
        .prior_high_low_a
        .mul(&v_min_a)?
        .add(&one.sub(&req.prior_high_low_a)?.mul(&v_max_a)?)?;
    let posterior_10_foil = req
        .prior_low_low_a
        .mul(&v_min_a)?
        .add(&one.sub(&req.prior_low_low_a)?.mul(&v_max_a)?)?;

    // Evidence-value mutations:
    // (1) Verified lower bound A >= 31,000 => V in [V(40k), V(31k)] = [-18k, -6k] -> CertifiedSign decline
    let mut_lb_usd = evaluate_rail_option_value(
        req.mut_lb_output_st,
        0,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;
    let mut_lb_statuses = classify_interval_statuses(
        &v_max_a,
        &mut_lb_usd,
        &req.materiality_margin_usd,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )?;
    let mut_lb_disposition = derive_bound_disposition(&mut_lb_statuses);

    // (2) Output 31,000 with 7,000 committed => 24,000 available -> +$15,000
    let mut_committed_usd = evaluate_rail_option_value(
        req.mut_lb_output_st,
        req.mut_committed_st,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;

    // (3) Verified upper bound A <= 25,000 with sufficient yard => V in [V(25k), V(20k)] = [+12k, +27k] -> CertifiedSign buy
    let mut_ub_sufficient_usd = evaluate_rail_option_value(
        req.mut_ub_output_st,
        0,
        req.order_demand_st,
        req.yard_throughput_sufficient_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;
    let mut_ub_statuses = classify_interval_statuses(
        &mut_ub_sufficient_usd,
        &v_min_a,
        &req.materiality_margin_usd,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )?;
    let mut_ub_sufficient_disposition = derive_bound_disposition(&mut_ub_statuses);

    // (4) Upper bound 25,000 with 5,000 st yard cap => -$3,000
    let mut_ub_capped_yard_usd = evaluate_rail_option_value(
        req.mut_ub_output_st,
        0,
        req.order_demand_st,
        req.mut_capped_yard_st,
        &req.displacement_usd_per_st,
        &req.rail_option_cost_usd,
    )?;

    Ok(RailOptionEvaluation {
        v_min_a,
        v_mid_a,
        v_max_a,
        bound_lower,
        bound_upper,
        breakeven_st,
        grid_positive_count: pos_ct,
        grid_tie_count: tie_ct,
        grid_negative_count: neg_ct,
        statuses,
        disposition,
        posterior_90_foil,
        posterior_10_foil,
        mut_lb_usd,
        mut_lb_disposition,
        mut_committed_usd,
        mut_ub_sufficient_usd,
        mut_ub_sufficient_disposition,
        mut_ub_capped_yard_usd,
    })
}

/// Reject point-rake or posterior-only foils when the universal enclosure has a verified sign flip.
pub fn reject_universal_decision_foil(
    eval: &RailOptionEvaluation,
    claimed_point_value: &BigRat,
) -> Result<(), TwinRefusal> {
    if eval.disposition == BoundDisposition::FeasibleSignFlip {
        return Err(TwinRefusal::proof_failed(format!(
            "foil point decision ({}) rejected: enclosure [{}, {}] has FeasibleSignFlip with both witnesses",
            claimed_point_value.to_canonical_json(),
            eval.bound_lower.to_canonical_json(),
            eval.bound_upper.to_canonical_json()
        )));
    }
    Ok(())
}

/// Dispatch information-cut evaluation (`TWIN-A3`, `X6 §2D`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchCutRequest {
    pub world1_route_losses: [BigRat; 2],
    pub world2_route_losses: [BigRat; 2],
    pub guaranteed_lane_cost: BigRat,
    pub dispatch_cut_time: i64,
    pub outage_reveal_time: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchCutEvaluation {
    pub clairvoyant_foil: BigRat,
    pub fixed_worst_case: BigRat,
    pub randomized_minimax: BigRat,
    pub advantage_vs_randomized: BigRat,
    pub advantage_vs_fixed: BigRat,
}

pub fn evaluate_twin_a3_dispatch_cut(
    req: &DispatchCutRequest,
) -> Result<DispatchCutEvaluation, TwinRefusal> {
    let w1_min = req.world1_route_losses[0]
        .clone()
        .min(req.world1_route_losses[1].clone());
    let w2_min = req.world2_route_losses[0]
        .clone()
        .min(req.world2_route_losses[1].clone());
    let clairvoyant_foil = w1_min.max(w2_min);

    let r0_max = req.world1_route_losses[0]
        .clone()
        .max(req.world2_route_losses[0].clone());
    let r1_max = req.world1_route_losses[1]
        .clone()
        .max(req.world2_route_losses[1].clone());
    let fixed_worst_case = r0_max.clone().min(r1_max.clone());

    // Exact 2x2 zero-sum game minimax expected loss for observable randomized policy p in [0, 1]:
    // Choose p minimizing max(p*a11 + (1-p)*a12, p*a21 + (1-p)*a22).
    let a11 = &req.world1_route_losses[0];
    let a12 = &req.world1_route_losses[1];
    let a21 = &req.world2_route_losses[0];
    let a22 = &req.world2_route_losses[1];
    let denom = a11.sub(a12)?.sub(&a21.sub(a22)?)?;
    let randomized_minimax = if denom.is_zero() {
        fixed_worst_case.clone()
    } else {
        let p_star = a22.sub(a12)?.div(&denom)?;
        let zero = BigRat::zero();
        let one = BigRat::one();
        if p_star >= zero && p_star <= one {
            let one_minus_p = one.sub(&p_star)?;
            let l1 = p_star.mul(a11)?.add(&one_minus_p.mul(a12)?)?;
            let l2 = p_star.mul(a21)?.add(&one_minus_p.mul(a22)?)?;
            l1.max(l2)
        } else {
            fixed_worst_case.clone()
        }
    };

    let advantage_vs_randomized = randomized_minimax.sub(&req.guaranteed_lane_cost)?;
    let advantage_vs_fixed = fixed_worst_case.sub(&req.guaranteed_lane_cost)?;

    Ok(DispatchCutEvaluation {
        clairvoyant_foil,
        fixed_worst_case,
        randomized_minimax,
        advantage_vs_randomized,
        advantage_vs_fixed,
    })
}

/// Check dispatch information cut (`TWIN-A3`): a comparator reading outage state whose reveal time
/// exceeds `dispatch_cut_time` is a future-observation leak -> refuses `FQUARRY-REF-451` (exit 6).
pub fn check_dispatch_information_cut(
    dispatch_cut_time: i64,
    comparator_observation_available_time: i64,
) -> Result<(), TwinRefusal> {
    if comparator_observation_available_time > dispatch_cut_time {
        return Err(TwinRefusal::unwitnessed_cut(format!(
            "KILL-TWIN-1 future-observation leak: comparator reads state available at {comparator_observation_available_time} after dispatch cut {dispatch_cut_time}"
        )));
    }
    Ok(())
}

// ============================================================================
// §28.4 / §38.4 IssuerPropertyDisclosure mirrors and evaluators (TWIN-P1..P5)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PropertyDisclosureKind {
    Item1304PropertyTable,
    TechnicalReportSummary,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PropertySelectionScope {
    MaterialSubset { properties: Vec<TypedElementId> },
    NoneIndividuallyMaterial { statement_locator: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkMaterialClass {
    Measured,
    Indicated,
    Inferred,
    Probable,
    Proven,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VerificationStatus {
    UnverifiedIssuerClaim,
    QualifiedPersonSigned,
    IndependentlyMeasured,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuantityRange {
    pub lower: BigRat,
    pub upper: BigRat,
    pub unit: TwinMassUnit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReservePriceBasisMirror {
    pub fiscal_year_end: String,
    pub price_usd_per_st: BigRat,
    pub freight_basis: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisclosedReserveResourceTable {
    pub as_of: i64,
    pub point_of_reference: String,
    pub price_basis: Vec<ReservePriceBasisMirror>,
    pub rows: Vec<(SkMaterialClass, QuantityRange)>,
    pub royalty_portion_only: bool,
    pub technical_report_summary: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerDisclosureSelection {
    pub id: String,
    pub issuer: TypedElementId,
    pub filing: String,
    pub period: TimeInterval,
    pub scope: PropertySelectionScope,
    pub summary_tables: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerPropertyDisclosure {
    pub issuer: TypedElementId,
    pub property: TypedElementId,
    pub filing: String,
    pub kind: PropertyDisclosureKind,
    pub period: TimeInterval,
    pub operator: ObservationOperator,
    pub basis: String,
    pub reported_production: Option<QuantityRange>,
    pub reported_reserves_resources: Option<DisclosedReserveResourceTable>,
    pub selection: String,
    pub verification: VerificationStatus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteInferenceState {
    pub site_id: TypedElementId,
    pub coverage_count: u64,
    pub interval: QuantityRange,
    pub measured_obs_value: Option<BigRat>,
    pub measured_obs_digest: Option<WireDigest>,
    pub issuer_disclosures: Vec<String>,
}

impl SiteInferenceState {
    pub fn canonical_digest(&self) -> Result<WireDigest, TwinRefusal> {
        let payload = serde_json::json!({
            "coverage_count": self.coverage_count,
            "interval_lower": self.interval.lower.to_canonical_json(),
            "interval_upper": self.interval.upper.to_canonical_json(),
            "measured_obs_digest": self.measured_obs_digest.as_ref().map(WireDigest::as_str),
            "site_id": self.site_id.raw,
        });
        let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
            .map_err(|e| TwinRefusal::proof_failed(format!("site digest JCS error: {e}")))?;
        Ok(blake3_wire_digest(&jcs))
    }
}

/// Canonical digest over a slice of site inference states (used to prove undisclosed sites are
/// byte-identical before and after an `IssuerPropertyDisclosure` ingest).
pub fn sites_state_digest(sites: &[SiteInferenceState]) -> Result<WireDigest, TwinRefusal> {
    let mut rows = Vec::with_capacity(sites.len());
    for s in sites {
        rows.push(serde_json::json!({
            "coverage_count": s.coverage_count,
            "interval_lower": s.interval.lower.to_canonical_json(),
            "interval_upper": s.interval.upper.to_canonical_json(),
            "measured_obs_digest": s.measured_obs_digest.as_ref().map(WireDigest::as_str),
            "site_id": s.site_id.raw,
        }));
    }
    let jcs = to_jcs_bytes(&rows, VERIFY_BUDGET)
        .map_err(|e| TwinRefusal::proof_failed(format!("sites digest JCS error: {e}")))?;
    Ok(blake3_wire_digest(&jcs))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertyDisclosureOutcome {
    pub updated_sites: Vec<SiteInferenceState>,
    pub explicit_discrepancy: Option<BigRat>,
}

/// Apply an `IssuerPropertyDisclosure` strictly at its declared `(property, period)` support
/// (`TWIN-P1`, `TWIN-P2`, property test (b)). Undisclosed sites and measured observation digests
/// are never modified.
pub fn apply_item_1304_disclosure(
    sites: &[SiteInferenceState],
    selection: &IssuerDisclosureSelection,
    disclosure: &IssuerPropertyDisclosure,
) -> Result<PropertyDisclosureOutcome, TwinRefusal> {
    if disclosure.selection != selection.id {
        return Err(TwinRefusal::candidate_cannot_certify(
            "disclosure selection id does not match filing IssuerDisclosureSelection",
        ));
    }
    match &selection.scope {
        PropertySelectionScope::MaterialSubset { properties } => {
            if !properties.contains(&disclosure.property) {
                return Err(TwinRefusal::candidate_cannot_certify(format!(
                    "property `{}` is excluded from MaterialSubset selection",
                    disclosure.property.raw
                )));
            }
        }
        PropertySelectionScope::NoneIndividuallyMaterial { .. } => {
            return Err(TwinRefusal::candidate_cannot_certify(
                "NoneIndividuallyMaterial filing cannot attach an Item 1304 property disclosure",
            ));
        }
    }

    let mut updated = sites.to_vec();
    let mut discrepancy = None;
    for site in &mut updated {
        if site.site_id == disclosure.property {
            // Attach disclosure reference ONLY; never overwrite measured_obs_digest or undisclosed sites.
            site.issuer_disclosures.push(disclosure.filing.clone());
            if let (Some(rep), Some(meas)) = (
                disclosure.reported_production.as_ref(),
                site.measured_obs_value.as_ref(),
            ) {
                let diff = rep.lower.sub(meas)?;
                if !diff.is_zero() {
                    discrepancy = Some(diff);
                }
            }
        }
    }
    Ok(PropertyDisclosureOutcome {
        updated_sites: updated,
        explicit_discrepancy: discrepancy,
    })
}

/// Request a certified site-level value on `site_id`: if `site_id` is excluded from `MaterialSubset`
/// or the filing is `NoneIndividuallyMaterial`, refuses with `FQUARRY-REF-450` (exit 4).
pub fn request_site_certified_from_disclosure(
    selection: &IssuerDisclosureSelection,
    site_id: &TypedElementId,
) -> Result<(), TwinRefusal> {
    match &selection.scope {
        PropertySelectionScope::MaterialSubset { properties } => {
            if properties.contains(site_id) {
                Ok(())
            } else {
                Err(TwinRefusal::candidate_cannot_certify(format!(
                    "site `{}` is withheld from MaterialSubset; cannot certify site-level value",
                    site_id.raw
                )))
            }
        }
        PropertySelectionScope::NoneIndividuallyMaterial { statement_locator } => {
            Err(TwinRefusal::candidate_cannot_certify(format!(
                "NoneIndividuallyMaterial ({statement_locator}) summary stays at division support; cannot certify site `{}`",
                site_id.raw
            )))
        }
    }
}

/// Result of admitting a `NoneIndividuallyMaterial` §229.1303 division summary (`TWIN-P3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoneMaterialOutcome {
    pub summary_class: SourceObservationClass,
    pub selection_class: SourceObservationClass,
    pub selection_absence: AbsenceKind,
    pub division_id: String,
    pub division_total: BigRat,
    pub narrowed_site_count: usize,
    pub sites_after_digest: WireDigest,
}

pub fn apply_none_individually_material_filing(
    sites: &[SiteInferenceState],
    selection: &IssuerDisclosureSelection,
    division_id: &str,
    division_total: &BigRat,
) -> Result<NoneMaterialOutcome, TwinRefusal> {
    match &selection.scope {
        PropertySelectionScope::NoneIndividuallyMaterial { .. } => {
            let after_digest = sites_state_digest(sites)?;
            Ok(NoneMaterialOutcome {
                summary_class: SourceObservationClass::IssuerSummaryReserveTable,
                selection_class: SourceObservationClass::IssuerSelectionStatement,
                selection_absence: AbsenceKind::IssuerSelectionStatement,
                division_id: division_id.to_string(),
                division_total: division_total.clone(),
                narrowed_site_count: 0,
                sites_after_digest: after_digest,
            })
        }
        PropertySelectionScope::MaterialSubset { .. } => {
            Err(TwinRefusal::candidate_cannot_certify(
                "expected NoneIndividuallyMaterial selection scope",
            ))
        }
    }
}

/// Enforce `TWIN-P4`: `IssuerPropertyProduction` never fills any capacity operator (`FQUARRY-REF-452`).
pub fn check_disclosure_production_vs_capacity(
    disclosure: &IssuerPropertyDisclosure,
    target_operator: ObservationOperator,
) -> Result<(), TwinRefusal> {
    if disclosure.operator == ObservationOperator::IssuerPropertyProduction
        && target_operator.is_capacity_operator()
    {
        return Err(TwinRefusal::incompatible_basis(format!(
            "IssuerPropertyProduction cannot populate capacity operator {target_operator:?}"
        )));
    }
    join_operator_observations(disclosure.operator, target_operator).map(|_| ())
}

/// Verifier-local mirror of §14 `ReserveBridgeSnapshot` (`TWIN-P5`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReserveBridgeSnapshotMirror {
    pub snapshot_id: String,
    pub opening_bank_st: BigRat,
    pub digest: WireDigest,
}

impl ReserveBridgeSnapshotMirror {
    pub fn new(
        snapshot_id: impl Into<String>,
        opening_bank_st: BigRat,
    ) -> Result<Self, TwinRefusal> {
        let id = snapshot_id.into();
        let payload = serde_json::json!({
            "opening_bank_st": opening_bank_st.to_canonical_json(),
            "snapshot_id": id,
        });
        let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
            .map_err(|e| TwinRefusal::proof_failed(format!("bridge snapshot JCS error: {e}")))?;
        Ok(Self {
            snapshot_id: id,
            opening_bank_st,
            digest: blake3_wire_digest(&jcs),
        })
    }
}

/// Enforce `TWIN-P5`: a disclosed S-K Item 1304(d) reserve table stays an issuer `Claim` at its own
/// price basis and point of reference; attempting to write into a §14 `ReserveBridgeSnapshot` is
/// always refused (`FQUARRY-REF-450`, exit 4) leaving `snapshot` completely untouched.
pub fn attempt_reserve_disclosure_write_to_bridge(
    _snapshot: &ReserveBridgeSnapshotMirror,
    table: &DisclosedReserveResourceTable,
) -> Result<(), TwinRefusal> {
    Err(TwinRefusal::candidate_cannot_certify(format!(
        "DisclosedReserveResourceTable (as_of={}, ref=`{}`) stays an issuer Claim and cannot populate or overwrite §14 ReserveBridgeSnapshot",
        table.as_of, table.point_of_reference
    )))
}

// ============================================================================
// Frozen fixture model and strict std-only zero-float TOML parser
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TwinCaseKind {
    IdCollision,
    PermitMeasurementGroup,
    PortableHistory,
    PermitCountyRollover,
    OwnershipLookahead,
    QualificationExpiry,
    OmittedRoute,
    UnitMismatch,
    DuplicateFlow,
    Suppression,
    CircularValidation,
    MassConservation,
    OppositeDecisions,
    SoldUseVsExtraction,
    DispatchInformationCut,
    IssuerPropertySupport,
    IssuerWithheldProperty,
    IssuerNoneIndividuallyMaterial,
    IssuerProductionNotCapacity,
    IssuerReservesStayClaims,
}

impl TwinCaseKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IdCollision => "id_collision",
            Self::PermitMeasurementGroup => "permit_measurement_group",
            Self::PortableHistory => "portable_history",
            Self::PermitCountyRollover => "permit_county_rollover",
            Self::OwnershipLookahead => "ownership_lookahead",
            Self::QualificationExpiry => "qualification_expiry",
            Self::OmittedRoute => "omitted_route",
            Self::UnitMismatch => "unit_mismatch",
            Self::DuplicateFlow => "duplicate_flow",
            Self::Suppression => "suppression",
            Self::CircularValidation => "circular_validation",
            Self::MassConservation => "mass_conservation",
            Self::OppositeDecisions => "opposite_decisions",
            Self::SoldUseVsExtraction => "sold_use_vs_extraction",
            Self::DispatchInformationCut => "dispatch_information_cut",
            Self::IssuerPropertySupport => "issuer_property_support",
            Self::IssuerWithheldProperty => "issuer_withheld_property",
            Self::IssuerNoneIndividuallyMaterial => "issuer_none_individually_material",
            Self::IssuerProductionNotCapacity => "issuer_production_not_capacity",
            Self::IssuerReservesStayClaims => "issuer_reserves_stay_claims",
        }
    }

    pub fn parse(s: &str) -> Result<Self, TwinRefusal> {
        match s {
            "id_collision" => Ok(Self::IdCollision),
            "permit_measurement_group" => Ok(Self::PermitMeasurementGroup),
            "portable_history" => Ok(Self::PortableHistory),
            "permit_county_rollover" => Ok(Self::PermitCountyRollover),
            "ownership_lookahead" => Ok(Self::OwnershipLookahead),
            "qualification_expiry" => Ok(Self::QualificationExpiry),
            "omitted_route" => Ok(Self::OmittedRoute),
            "unit_mismatch" => Ok(Self::UnitMismatch),
            "duplicate_flow" => Ok(Self::DuplicateFlow),
            "suppression" => Ok(Self::Suppression),
            "circular_validation" => Ok(Self::CircularValidation),
            "mass_conservation" => Ok(Self::MassConservation),
            "opposite_decisions" => Ok(Self::OppositeDecisions),
            "sold_use_vs_extraction" => Ok(Self::SoldUseVsExtraction),
            "dispatch_information_cut" => Ok(Self::DispatchInformationCut),
            "issuer_property_support" => Ok(Self::IssuerPropertySupport),
            "issuer_withheld_property" => Ok(Self::IssuerWithheldProperty),
            "issuer_none_individually_material" => Ok(Self::IssuerNoneIndividuallyMaterial),
            "issuer_production_not_capacity" => Ok(Self::IssuerProductionNotCapacity),
            "issuer_reserves_stay_claims" => Ok(Self::IssuerReservesStayClaims),
            other => Err(TwinRefusal::proof_failed(format!(
                "unknown TwinCaseKind `{other}`"
            ))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdCollisionData {
    pub colliding_raw_id: String,
    pub left_namespace: IdNamespace,
    pub right_namespace: IdNamespace,
    pub chain_nodes: Vec<String>,
    pub chain_has_contradiction: bool,
    pub requested_relation: RelationKey,
    pub valid_at: i64,
    pub known_at: i64,
    pub expected_distinct_typed_ids: usize,
    pub expected_automatic_merges: usize,
    pub expected_chain_merge_authorized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitMeasurementGroupData {
    pub permit_ids: Vec<String>,
    pub site_names: Vec<String>,
    pub quantities_source_tons: Vec<i128>,
    pub hours: Vec<i128>,
    pub measurement_group: String,
    pub expected_retained_unmerged_rows: usize,
    pub expected_independent_sum: i128,
    pub expected_shared_sum: i128,
    pub expected_unresolved_sensitivity: i128,
    pub expected_blocked_split_passed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortableHistoryData {
    pub plant_id: String,
    pub episode_hosts: Vec<String>,
    pub episode_starts: Vec<i64>,
    pub episode_ends: Vec<i64>,
    pub episode_hours: Vec<i128>,
    pub episode_mass_quanta: Vec<i128>,
    pub overlap_start: i64,
    pub overlap_end: i64,
    pub expected_cut_episode_count: usize,
    pub expected_site_alpha_hours: i128,
    pub expected_site_beta_hours: i128,
    pub expected_site_alpha_mass_quanta: i128,
    pub expected_site_beta_mass_quanta: i128,
    pub expected_total_hours: i128,
    pub expected_total_mass_quanta: i128,
    pub expected_unresolved_overlap_candidates: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermitCountyRolloverData {
    pub from_permit: String,
    pub to_permit: String,
    pub from_county_fips: String,
    pub to_county_fips: String,
    pub from_vintage: i32,
    pub to_vintage: i32,
    pub effective_date: i64,
    pub from_mass_quanta: i128,
    pub to_mass_quanta: i128,
    pub expected_retained_native_rows: usize,
    pub expected_crosswalked_total_quanta: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipLookaheadData {
    pub site_id: String,
    pub pre_closing_parent: String,
    pub post_closing_parent: String,
    pub closing_valid_date: i64,
    pub closing_available_date: i64,
    pub pre_valid_query_date: i64,
    pub early_known_query_date: i64,
    pub late_known_query_date: i64,
    pub msha_snapshot_date: i64,
    pub msha_controller_string: String,
    pub msha_active_intermittent_id_count: usize,
    pub arcosa_entity_id: String,
    pub arcosa_deal_date: i64,
    pub arcosa_new_parent: String,
    pub asset_scoped_operator: String,
    pub expected_parent_before_closing: String,
    pub expected_parent_on_closing_before_availability: String,
    pub expected_parent_on_closing_at_availability: String,
    pub expected_admin_controller_at_msha_snapshot: String,
    pub expected_admin_controller_id_count: usize,
    pub expected_arcosa_entity_parent_after_deal: String,
    pub expected_arcosa_asset_edge_unchanged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualificationExpiryData {
    pub issuer: String,
    pub producer_id: String,
    pub material_code: String,
    pub concrete_program: String,
    pub concrete_edition: String,
    pub concrete_rsla: TwinRatio,
    pub bituminous_program: String,
    pub bituminous_edition: String,
    pub bituminous_rsla: TwinRatio,
    pub valid_start: i64,
    pub valid_end: i64,
    pub valid_load_date: i64,
    pub expired_load_date: i64,
    pub wrong_use_class: String,
    pub expected_concrete_rsla: TwinRatio,
    pub expected_bituminous_rsla: TwinRatio,
    pub expected_distinct_program_ratings: usize,
    pub expected_expired_refused_code: String,
    pub expected_wrong_use_refused_code: String,
    pub expected_yard_lot_refused_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OmittedRouteData {
    pub fob_usd_per_st: BigRat,
    pub road_rate_usd_per_st_mi: BigRat,
    pub yard_rail_usd_per_st: BigRat,
    pub yard_handling_usd_per_st: BigRat,
    pub near_ineligible_miles: BigRat,
    pub direct_local_miles: BigRat,
    pub yard_last_mile_miles: BigRat,
    pub expected_eligible_candidates: Vec<String>,
    pub expected_disqualified_candidate: String,
    pub expected_direct_delivered_usd_per_st: BigRat,
    pub expected_direct_delivered_cents_per_st: i128,
    pub expected_yard_delivered_usd_per_st: BigRat,
    pub expected_yard_delivered_cents_per_st: i128,
    pub expected_cost_gap_usd_per_st: BigRat,
    pub expected_cost_gap_cents_per_st: i128,
    pub expected_cheapest_delivered_id: String,
    pub expected_shortest_eligible_last_mile_id: String,
    pub expected_county_clip_omitted_origin_detected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitMismatchData {
    pub verified_short_tons: BigRat,
    pub st_to_mt_factor: BigRat,
    pub unverified_source_tons: BigRat,
    pub msha_coal_annual_tons: BigRat,
    pub expected_verified_metric_tonnes: BigRat,
    pub expected_roundtrip_short_tons: BigRat,
    pub expected_coal_refused_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateFlowData {
    pub gross_inbound_quanta: i128,
    pub gross_outbound_quanta: i128,
    pub lot_id: String,
    pub leg1_key: String,
    pub leg2_key: String,
    pub leg1_quanta: i128,
    pub leg2_quanta: i128,
    pub expected_net_inward_quanta: i128,
    pub expected_final_consumption_quanta: i128,
    pub expected_naive_doubled_leg_sum_quanta: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuppressionData {
    pub observed_cells: Vec<i128>,
    pub observed_cell_ids: Vec<String>,
    pub suppressed_cell_ids: Vec<String>,
    pub single_suppressed_release_total: i128,
    pub joint_release_1_total: i128,
    pub joint_release_2_total: i128,
    pub expected_co_suppressed_release_safe: bool,
    pub expected_coerce_w_to_zero_code: String,
    pub expected_coerce_w_to_zero_exit: u8,
    pub expected_single_margin_diff_code: String,
    pub expected_single_margin_diff_exit: u8,
    pub expected_joint_release_diff_code: String,
    pub expected_joint_release_diff_exit: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CircularValidationData {
    pub predictor_ancestors: Vec<String>,
    pub target_series_id: String,
    pub target_estimator_inputs: Vec<String>,
    pub expected_independent_test_refused_code: String,
    pub expected_independent_test_refused_exit: u8,
    pub expected_forecast_of_published_admitted: bool,
    pub expected_reconciliation_diagnostic_admitted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MassConservationData {
    pub quantum_spec_id: String,
    pub opening_quanta: i128,
    pub saleable_created_quanta: i128,
    pub accepted_receipts_quanta: i128,
    pub closing_quanta: i128,
    pub outbound_quanta: i128,
    pub local_use_quanta: i128,
    pub recorded_loss_quanta: i128,
    pub pa_row_sum_source_tons: i128,
    pub pa_printed_statewide_source_tons: i128,
    pub potter_county_row_sum_source_tons: i128,
    pub potter_county_printed_source_tons: i128,
    pub expected_balance_residual_quanta: i128,
    pub expected_balance_closed: bool,
    pub expected_pa_statewide_delta: i128,
    pub expected_potter_county_delta: i128,
    pub expected_delta_matches_potter_county: bool,
    pub expected_discrepancy_plugged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OppositeDecisionsData {
    pub req: RailOptionRequest,
    pub expected_v_at_20k_usd: BigRat,
    pub expected_v_at_30k_usd: BigRat,
    pub expected_v_at_40k_usd: BigRat,
    pub expected_bound_lower_usd: BigRat,
    pub expected_bound_upper_usd: BigRat,
    pub expected_breakeven_st: BigRat,
    pub expected_grid_positive_count: usize,
    pub expected_grid_tie_count: usize,
    pub expected_grid_negative_count: usize,
    pub expected_posterior_90_foil_usd: BigRat,
    pub expected_posterior_10_foil_usd: BigRat,
    pub expected_mut_lb_31k_usd: BigRat,
    pub expected_mut_31k_7k_committed_usd: BigRat,
    pub expected_mut_ub_25k_sufficient_yard_usd: BigRat,
    pub expected_mut_ub_25k_5k_yard_usd: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoldUseVsExtractionData {
    pub opening_st: i128,
    pub gross_extraction_st: i128,
    pub receipts_st: i128,
    pub closing_st: i128,
    pub outbound_st: i128,
    pub sold_or_used_st: i128,
    pub loss_st: i128,
    pub sold_operator: ObservationOperator,
    pub extraction_operator: ObservationOperator,
    pub expected_balance_residual_st: i128,
    pub expected_sold_or_used_st: i128,
    pub expected_gross_extraction_st: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchInformationCutData {
    pub req: DispatchCutRequest,
    pub expected_clairvoyant_foil_usd: BigRat,
    pub expected_fixed_worst_case_usd: BigRat,
    pub expected_randomized_minimax_usd: BigRat,
    pub expected_guaranteed_cost_usd: BigRat,
    pub expected_advantage_vs_randomized_usd: BigRat,
    pub expected_advantage_vs_fixed_usd: BigRat,
    pub expected_kill_twin_1_detached_on_leak: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerPropertySupportData {
    pub issuer_id: String,
    pub filing_id: String,
    pub selection_id: String,
    pub disclosed_site_id: String,
    pub undisclosed_site_ids: Vec<String>,
    pub undisclosed_lowers_st: Vec<BigRat>,
    pub undisclosed_uppers_st: Vec<BigRat>,
    pub disclosed_reported_prod_st: BigRat,
    pub measured_obs_st: BigRat,
    pub period_start: i64,
    pub period_end: i64,
    pub expected_undisclosed_digest_unchanged: bool,
    pub expected_measured_obs_digest_unchanged: bool,
    pub expected_discrepancy_st: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerWithheldPropertyData {
    pub issuer_id: String,
    pub filing_id: String,
    pub selection_id: String,
    pub disclosed_site_id: String,
    pub withheld_site_id: String,
    pub disclosed_prod_st: BigRat,
    pub withheld_prior_lower_st: BigRat,
    pub withheld_prior_upper_st: BigRat,
    pub period_start: i64,
    pub period_end: i64,
    pub expected_withheld_interval_unchanged: bool,
    pub expected_withheld_lower_st: BigRat,
    pub expected_withheld_upper_st: BigRat,
    pub expected_withheld_width_st: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerNoneMaterialData {
    pub issuer_id: String,
    pub filing_id: String,
    pub selection_id: String,
    pub statement_locator: String,
    pub division_id: String,
    pub division_summary_reserves_st: BigRat,
    pub site_ids: Vec<String>,
    pub site_lowers_st: Vec<BigRat>,
    pub site_uppers_st: Vec<BigRat>,
    pub period_start: i64,
    pub period_end: i64,
    pub expected_summary_class: String,
    pub expected_selection_absence_kind: String,
    pub expected_stored_as_unavailable: bool,
    pub expected_sites_digest_unchanged: bool,
    pub expected_narrowed_site_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerProductionNotCapacityData {
    pub issuer_id: String,
    pub property_id: String,
    pub filing_id: String,
    pub reported_production_st: BigRat,
    pub source_operator: ObservationOperator,
    pub disallowed_capacity_operators: Vec<ObservationOperator>,
    pub period_start: i64,
    pub period_end: i64,
    pub expected_capacity_operators_refused_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuerReservesStayClaimsData {
    pub issuer_id: String,
    pub property_id: String,
    pub filing_id: String,
    pub as_of_date: i64,
    pub point_of_reference: String,
    pub price_basis_usd_per_st: BigRat,
    pub price_freight_basis: String,
    pub proven_st: BigRat,
    pub probable_st: BigRat,
    pub measured_resource_st: BigRat,
    pub royalty_portion_only: bool,
    pub bridge_snapshot_id: String,
    pub bridge_opening_bank_st: BigRat,
    pub expected_disclosed_reserves_total_st: BigRat,
    pub expected_disclosed_exclusive_resources_st: BigRat,
    pub expected_bridge_snapshot_digest_unchanged: bool,
}

/// Boxed case payloads keep `TwinCaseData` compact (zero `large_enum_variant`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinCaseData {
    IdCollision(Box<IdCollisionData>),
    PermitMeasurementGroup(Box<PermitMeasurementGroupData>),
    PortableHistory(Box<PortableHistoryData>),
    PermitCountyRollover(Box<PermitCountyRolloverData>),
    OwnershipLookahead(Box<OwnershipLookaheadData>),
    QualificationExpiry(Box<QualificationExpiryData>),
    OmittedRoute(Box<OmittedRouteData>),
    UnitMismatch(Box<UnitMismatchData>),
    DuplicateFlow(Box<DuplicateFlowData>),
    Suppression(Box<SuppressionData>),
    CircularValidation(Box<CircularValidationData>),
    MassConservation(Box<MassConservationData>),
    OppositeDecisions(Box<OppositeDecisionsData>),
    SoldUseVsExtraction(Box<SoldUseVsExtractionData>),
    DispatchInformationCut(Box<DispatchInformationCutData>),
    IssuerPropertySupport(Box<IssuerPropertySupportData>),
    IssuerWithheldProperty(Box<IssuerWithheldPropertyData>),
    IssuerNoneIndividuallyMaterial(Box<IssuerNoneMaterialData>),
    IssuerProductionNotCapacity(Box<IssuerProductionNotCapacityData>),
    IssuerReservesStayClaims(Box<IssuerReservesStayClaimsData>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub case_kind: TwinCaseKind,
    pub title: String,
    pub synthetic: bool,
    pub anchor: String,
    pub derivation: String,
    pub fixture_digest: WireDigest,
    pub expected_disposition: String,
    pub expected_refusal_code: String,
    pub expected_exit_code: u8,
    pub data: TwinCaseData,
}

// --- Strict std-only zero-float TOML parser ---

#[derive(Clone, Debug)]
enum TomlVal {
    Str(String),
    Int(i128),
    Bool(bool),
    Arr(Vec<TomlVal>),
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_dq = false;
    let mut in_sq = false;
    let mut esc = false;
    for (idx, ch) in line.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        if in_dq {
            if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_dq = false;
            }
        } else if in_sq {
            if ch == '\'' {
                in_sq = false;
            }
        } else {
            match ch {
                '"' => in_dq = true,
                '\'' => in_sq = true,
                '#' => return &line[..idx],
                _ => {}
            }
        }
    }
    line
}

fn parse_dq_string(s: &str) -> Result<String, TwinRefusal> {
    let inner = s
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .ok_or_else(|| {
            TwinRefusal::proof_failed(format!("malformed double-quoted string `{s}`"))
        })?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    return Err(TwinRefusal::proof_failed(format!(
                        "unsupported escape `\\{other}`"
                    )));
                }
                None => return Err(TwinRefusal::proof_failed("trailing backslash in string")),
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

fn split_array_items(inner: &str) -> Result<Vec<&str>, TwinRefusal> {
    let mut items = Vec::new();
    let mut in_dq = false;
    let mut in_sq = false;
    let mut esc = false;
    let mut start = 0usize;
    for (idx, ch) in inner.char_indices() {
        if esc {
            esc = false;
            continue;
        }
        if in_dq {
            if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_dq = false;
            }
        } else if in_sq {
            if ch == '\'' {
                in_sq = false;
            }
        } else {
            match ch {
                '"' => in_dq = true,
                '\'' => in_sq = true,
                ',' => {
                    let part = inner[start..idx].trim();
                    if !part.is_empty() {
                        items.push(part);
                    }
                    start = idx + 1;
                }
                _ => {}
            }
        }
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        items.push(tail);
    }
    if in_dq || in_sq {
        return Err(TwinRefusal::proof_failed(
            "unterminated string in TOML array",
        ));
    }
    Ok(items)
}

fn parse_toml_value(raw: &str, label: &str) -> Result<TomlVal, TwinRefusal> {
    let v = raw.trim();
    if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
        return Ok(TomlVal::Str(parse_dq_string(v)?));
    }
    if v.starts_with('\'') && v.ends_with('\'') && v.len() >= 2 {
        return Ok(TomlVal::Str(v[1..v.len() - 1].to_string()));
    }
    if v == "true" {
        return Ok(TomlVal::Bool(true));
    }
    if v == "false" {
        return Ok(TomlVal::Bool(false));
    }
    if v.starts_with('[') && v.ends_with(']') {
        let inner = &v[1..v.len() - 1];
        let mut out = Vec::new();
        for item in split_array_items(inner)? {
            out.push(parse_toml_value(item, label)?);
        }
        return Ok(TomlVal::Arr(out));
    }
    // Reject floats strictly (zero-float fixture policy).
    if v.contains('.') || v.contains('e') || v.contains('E') {
        return Err(TwinRefusal::proof_failed(format!(
            "floating-point literal `{v}` rejected in `{label}`"
        )));
    }
    let clean = v.replace('_', "");
    let int_val: i128 = clean.parse().map_err(|_| {
        TwinRefusal::proof_failed(format!("invalid TOML scalar `{v}` in `{label}`"))
    })?;
    Ok(TomlVal::Int(int_val))
}

fn parse_raw_toml_sections(
    raw: &str,
    label: &str,
) -> Result<BTreeMap<String, BTreeMap<String, TomlVal>>, TwinRefusal> {
    let mut sections: BTreeMap<String, BTreeMap<String, TomlVal>> = BTreeMap::new();
    let mut current = String::from("root");
    let lines: Vec<&str> = raw.lines().collect();
    let mut idx = 0usize;
    while idx < lines.len() {
        let trimmed = strip_toml_comment(lines[idx]).trim();
        if trimmed.is_empty() {
            idx += 1;
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') && !trimmed.starts_with("[[") {
            current = trimmed[1..trimmed.len() - 1].trim().to_string();
            idx += 1;
            continue;
        }
        let (k, rhs) = trimmed.split_once('=').ok_or_else(|| {
            TwinRefusal::proof_failed(format!(
                "expected key=value at line {} in `{label}`",
                idx + 1
            ))
        })?;
        let key = k.trim().to_string();
        let val_str = rhs.trim();
        let val = if let Some(rest) = val_str.strip_prefix("\"\"\"") {
            let mut acc = String::new();
            if let Some(end_inline) = rest.strip_suffix("\"\"\"") {
                acc.push_str(end_inline);
            } else {
                if !rest.is_empty() {
                    acc.push_str(rest);
                    acc.push('\n');
                }
                idx += 1;
                let mut closed = false;
                while idx < lines.len() {
                    if let Some(before) = lines[idx].strip_suffix("\"\"\"") {
                        acc.push_str(before);
                        closed = true;
                        break;
                    }
                    acc.push_str(lines[idx]);
                    acc.push('\n');
                    idx += 1;
                }
                if !closed {
                    return Err(TwinRefusal::proof_failed(format!(
                        "unterminated multiline string for `{key}` in `{label}`"
                    )));
                }
            }
            TomlVal::Str(acc)
        } else {
            parse_toml_value(val_str, label)?
        };
        let entry = sections.entry(current.clone()).or_default();
        if entry.insert(key.clone(), val).is_some() {
            return Err(TwinRefusal::proof_failed(format!(
                "duplicate key `{key}` in section `[{current}]` of `{label}`"
            )));
        }
        idx += 1;
    }
    Ok(sections)
}

fn req_str(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<String, TwinRefusal> {
    match sec.get(key) {
        Some(TomlVal::Str(s)) => Ok(s.clone()),
        _ => Err(TwinRefusal::proof_failed(format!(
            "missing or non-string `{key}` in `{label}`"
        ))),
    }
}

fn req_i128(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<i128, TwinRefusal> {
    match sec.get(key) {
        Some(TomlVal::Int(v)) => Ok(*v),
        _ => Err(TwinRefusal::proof_failed(format!(
            "missing or non-integer `{key}` in `{label}`"
        ))),
    }
}

fn req_i64(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<i64, TwinRefusal> {
    i64::try_from(req_i128(sec, key, label)?)
        .map_err(|_| TwinRefusal::proof_failed(format!("`{key}` exceeds i64 in `{label}`")))
}

fn req_i32(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<i32, TwinRefusal> {
    i32::try_from(req_i128(sec, key, label)?)
        .map_err(|_| TwinRefusal::proof_failed(format!("`{key}` exceeds i32 in `{label}`")))
}

fn req_usize(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<usize, TwinRefusal> {
    usize::try_from(req_i128(sec, key, label)?)
        .map_err(|_| TwinRefusal::proof_failed(format!("`{key}` exceeds usize in `{label}`")))
}

fn req_u8(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<u8, TwinRefusal> {
    u8::try_from(req_i128(sec, key, label)?)
        .map_err(|_| TwinRefusal::proof_failed(format!("`{key}` exceeds u8 in `{label}`")))
}

fn req_bool(sec: &BTreeMap<String, TomlVal>, key: &str, label: &str) -> Result<bool, TwinRefusal> {
    match sec.get(key) {
        Some(TomlVal::Bool(b)) => Ok(*b),
        _ => Err(TwinRefusal::proof_failed(format!(
            "missing or non-bool `{key}` in `{label}`"
        ))),
    }
}

fn req_ratio(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<TwinRatio, TwinRefusal> {
    TwinRatio::parse_canonical_json(&req_str(sec, key, label)?)
}

fn req_bigrat(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<BigRat, TwinRefusal> {
    Ok(req_ratio(sec, key, label)?.to_big())
}

fn req_str_vec(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<Vec<String>, TwinRefusal> {
    let Some(TomlVal::Arr(arr)) = sec.get(key) else {
        return Err(TwinRefusal::proof_failed(format!(
            "missing or non-array `{key}` in `{label}`"
        )));
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        match item {
            TomlVal::Str(s) => out.push(s.clone()),
            _ => {
                return Err(TwinRefusal::proof_failed(format!(
                    "non-string element in `{key}` of `{label}`"
                )));
            }
        }
    }
    Ok(out)
}

fn req_i128_vec(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<Vec<i128>, TwinRefusal> {
    let Some(TomlVal::Arr(arr)) = sec.get(key) else {
        return Err(TwinRefusal::proof_failed(format!(
            "missing or non-array `{key}` in `{label}`"
        )));
    };
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        match item {
            TomlVal::Int(v) => out.push(*v),
            _ => {
                return Err(TwinRefusal::proof_failed(format!(
                    "non-integer element in `{key}` of `{label}`"
                )));
            }
        }
    }
    Ok(out)
}

fn req_i64_vec(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<Vec<i64>, TwinRefusal> {
    let raw = req_i128_vec(sec, key, label)?;
    raw.into_iter()
        .map(|v| {
            i64::try_from(v)
                .map_err(|_| TwinRefusal::proof_failed(format!("`{key}` element exceeds i64")))
        })
        .collect()
}

fn req_bigrat_vec(
    sec: &BTreeMap<String, TomlVal>,
    key: &str,
    label: &str,
) -> Result<Vec<BigRat>, TwinRefusal> {
    let strs = req_str_vec(sec, key, label)?;
    strs.into_iter()
        .map(|s| Ok(TwinRatio::parse_canonical_json(&s)?.to_big()))
        .collect()
}

/// Strictly parse one frozen `GATE-TWIN-01` TOML fixture (zero floats, canonical ExactRatios).
pub fn parse_fixture_toml(raw: &str, source_label: &str) -> Result<TwinFixture, TwinRefusal> {
    let sections = parse_raw_toml_sections(raw, source_label)?;
    let root = sections.get("root").ok_or_else(|| {
        TwinRefusal::proof_failed(format!("missing root header in `{source_label}`"))
    })?;
    let inputs = sections.get("inputs").ok_or_else(|| {
        TwinRefusal::proof_failed(format!("missing [inputs] in `{source_label}`"))
    })?;
    let expected = sections.get("expected").ok_or_else(|| {
        TwinRefusal::proof_failed(format!("missing [expected] in `{source_label}`"))
    })?;

    let schema = req_str(root, "schema", source_label)?;
    if schema != TWIN_FIXTURE_SCHEMA_V1 {
        return Err(TwinRefusal::proof_failed(format!(
            "unsupported schema `{schema}` in `{source_label}`; expected `{TWIN_FIXTURE_SCHEMA_V1}`"
        )));
    }
    let case_id = req_str(root, "case_id", source_label)?;
    let step_id = req_str(root, "step_id", source_label)?;
    let case_kind = TwinCaseKind::parse(&req_str(root, "case_kind", source_label)?)?;
    let title = req_str(root, "title", source_label)?;
    let synthetic = req_bool(root, "synthetic", source_label)?;
    if !synthetic {
        return Err(TwinRefusal::proof_failed(format!(
            "M0 GATE-TWIN-01 fixture `{source_label}` must carry synthetic = true"
        )));
    }
    let anchor = req_str(root, "anchor", source_label)?;
    let derivation = req_str(root, "derivation", source_label)?;

    let expected_disposition = req_str(expected, "expected_disposition", source_label)?;
    let expected_refusal_code = req_str(expected, "expected_refusal_code", source_label)?;
    let expected_exit_code = req_u8(expected, "expected_exit_code", source_label)?;

    let data = match case_kind {
        TwinCaseKind::IdCollision => TwinCaseData::IdCollision(Box::new(IdCollisionData {
            colliding_raw_id: req_str(inputs, "colliding_raw_id", source_label)?,
            left_namespace: IdNamespace::parse(&req_str(inputs, "left_namespace", source_label)?)?,
            right_namespace: IdNamespace::parse(&req_str(
                inputs,
                "right_namespace",
                source_label,
            )?)?,
            chain_nodes: req_str_vec(inputs, "chain_nodes", source_label)?,
            chain_has_contradiction: req_bool(inputs, "chain_has_contradiction", source_label)?,
            requested_relation: RelationKey::parse(&req_str(
                inputs,
                "requested_relation",
                source_label,
            )?)?,
            valid_at: req_i64(inputs, "valid_at", source_label)?,
            known_at: req_i64(inputs, "known_at", source_label)?,
            expected_distinct_typed_ids: req_usize(expected, "distinct_typed_ids", source_label)?,
            expected_automatic_merges: req_usize(expected, "automatic_merges", source_label)?,
            expected_chain_merge_authorized: req_bool(
                expected,
                "chain_merge_authorized",
                source_label,
            )?,
        })),
        TwinCaseKind::PermitMeasurementGroup => {
            TwinCaseData::PermitMeasurementGroup(Box::new(PermitMeasurementGroupData {
                permit_ids: req_str_vec(inputs, "permit_ids", source_label)?,
                site_names: req_str_vec(inputs, "site_names", source_label)?,
                quantities_source_tons: req_i128_vec(
                    inputs,
                    "quantities_source_tons",
                    source_label,
                )?,
                hours: req_i128_vec(inputs, "hours", source_label)?,
                measurement_group: req_str(inputs, "measurement_group", source_label)?,
                expected_retained_unmerged_rows: req_usize(
                    expected,
                    "retained_unmerged_rows",
                    source_label,
                )?,
                expected_independent_sum: req_i128(
                    expected,
                    "independent_sum_source_tons",
                    source_label,
                )?,
                expected_shared_sum: req_i128(expected, "shared_sum_source_tons", source_label)?,
                expected_unresolved_sensitivity: req_i128(
                    expected,
                    "unresolved_sensitivity_source_tons",
                    source_label,
                )?,
                expected_blocked_split_passed: req_bool(
                    expected,
                    "blocked_split_passed",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::PortableHistory => {
            TwinCaseData::PortableHistory(Box::new(PortableHistoryData {
                plant_id: req_str(inputs, "plant_id", source_label)?,
                episode_hosts: req_str_vec(inputs, "episode_hosts", source_label)?,
                episode_starts: req_i64_vec(inputs, "episode_starts", source_label)?,
                episode_ends: req_i64_vec(inputs, "episode_ends", source_label)?,
                episode_hours: req_i128_vec(inputs, "episode_hours", source_label)?,
                episode_mass_quanta: req_i128_vec(inputs, "episode_mass_quanta", source_label)?,
                overlap_start: req_i64(inputs, "overlap_start", source_label)?,
                overlap_end: req_i64(inputs, "overlap_end", source_label)?,
                expected_cut_episode_count: req_usize(expected, "cut_episode_count", source_label)?,
                expected_site_alpha_hours: req_i128(expected, "site_alpha_hours", source_label)?,
                expected_site_beta_hours: req_i128(expected, "site_beta_hours", source_label)?,
                expected_site_alpha_mass_quanta: req_i128(
                    expected,
                    "site_alpha_mass_quanta",
                    source_label,
                )?,
                expected_site_beta_mass_quanta: req_i128(
                    expected,
                    "site_beta_mass_quanta",
                    source_label,
                )?,
                expected_total_hours: req_i128(expected, "total_hours", source_label)?,
                expected_total_mass_quanta: req_i128(expected, "total_mass_quanta", source_label)?,
                expected_unresolved_overlap_candidates: req_usize(
                    expected,
                    "unresolved_overlap_candidates",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::PermitCountyRollover => {
            TwinCaseData::PermitCountyRollover(Box::new(PermitCountyRolloverData {
                from_permit: req_str(inputs, "from_permit", source_label)?,
                to_permit: req_str(inputs, "to_permit", source_label)?,
                from_county_fips: req_str(inputs, "from_county_fips", source_label)?,
                to_county_fips: req_str(inputs, "to_county_fips", source_label)?,
                from_vintage: req_i32(inputs, "from_vintage", source_label)?,
                to_vintage: req_i32(inputs, "to_vintage", source_label)?,
                effective_date: req_i64(inputs, "effective_date", source_label)?,
                from_mass_quanta: req_i128(inputs, "from_mass_quanta", source_label)?,
                to_mass_quanta: req_i128(inputs, "to_mass_quanta", source_label)?,
                expected_retained_native_rows: req_usize(
                    expected,
                    "retained_native_rows",
                    source_label,
                )?,
                expected_crosswalked_total_quanta: req_i128(
                    expected,
                    "crosswalked_total_quanta",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::OwnershipLookahead => {
            TwinCaseData::OwnershipLookahead(Box::new(OwnershipLookaheadData {
                site_id: req_str(inputs, "site_id", source_label)?,
                pre_closing_parent: req_str(inputs, "pre_closing_parent", source_label)?,
                post_closing_parent: req_str(inputs, "post_closing_parent", source_label)?,
                closing_valid_date: req_i64(inputs, "closing_valid_date", source_label)?,
                closing_available_date: req_i64(inputs, "closing_available_date", source_label)?,
                pre_valid_query_date: req_i64(inputs, "pre_valid_query_date", source_label)?,
                early_known_query_date: req_i64(inputs, "early_known_query_date", source_label)?,
                late_known_query_date: req_i64(inputs, "late_known_query_date", source_label)?,
                msha_snapshot_date: req_i64(inputs, "msha_snapshot_date", source_label)?,
                msha_controller_string: req_str(inputs, "msha_controller_string", source_label)?,
                msha_active_intermittent_id_count: req_usize(
                    inputs,
                    "msha_active_intermittent_id_count",
                    source_label,
                )?,
                arcosa_entity_id: req_str(inputs, "arcosa_entity_id", source_label)?,
                arcosa_deal_date: req_i64(inputs, "arcosa_deal_date", source_label)?,
                arcosa_new_parent: req_str(inputs, "arcosa_new_parent", source_label)?,
                asset_scoped_operator: req_str(inputs, "asset_scoped_operator", source_label)?,
                expected_parent_before_closing: req_str(
                    expected,
                    "parent_before_closing",
                    source_label,
                )?,
                expected_parent_on_closing_before_availability: req_str(
                    expected,
                    "parent_on_closing_before_availability",
                    source_label,
                )?,
                expected_parent_on_closing_at_availability: req_str(
                    expected,
                    "parent_on_closing_at_availability",
                    source_label,
                )?,
                expected_admin_controller_at_msha_snapshot: req_str(
                    expected,
                    "admin_controller_at_msha_snapshot",
                    source_label,
                )?,
                expected_admin_controller_id_count: req_usize(
                    expected,
                    "admin_controller_id_count",
                    source_label,
                )?,
                expected_arcosa_entity_parent_after_deal: req_str(
                    expected,
                    "arcosa_entity_parent_after_deal",
                    source_label,
                )?,
                expected_arcosa_asset_edge_unchanged: req_bool(
                    expected,
                    "arcosa_asset_edge_unchanged",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::QualificationExpiry => {
            TwinCaseData::QualificationExpiry(Box::new(QualificationExpiryData {
                issuer: req_str(inputs, "issuer", source_label)?,
                producer_id: req_str(inputs, "producer_id", source_label)?,
                material_code: req_str(inputs, "material_code", source_label)?,
                concrete_program: req_str(inputs, "concrete_program", source_label)?,
                concrete_edition: req_str(inputs, "concrete_edition", source_label)?,
                concrete_rsla: req_ratio(inputs, "concrete_rsla", source_label)?,
                bituminous_program: req_str(inputs, "bituminous_program", source_label)?,
                bituminous_edition: req_str(inputs, "bituminous_edition", source_label)?,
                bituminous_rsla: req_ratio(inputs, "bituminous_rsla", source_label)?,
                valid_start: req_i64(inputs, "valid_start", source_label)?,
                valid_end: req_i64(inputs, "valid_end", source_label)?,
                valid_load_date: req_i64(inputs, "valid_load_date", source_label)?,
                expired_load_date: req_i64(inputs, "expired_load_date", source_label)?,
                wrong_use_class: req_str(inputs, "wrong_use_class", source_label)?,
                expected_concrete_rsla: req_ratio(expected, "concrete_rsla", source_label)?,
                expected_bituminous_rsla: req_ratio(expected, "bituminous_rsla", source_label)?,
                expected_distinct_program_ratings: req_usize(
                    expected,
                    "distinct_program_ratings",
                    source_label,
                )?,
                expected_expired_refused_code: req_str(
                    expected,
                    "expired_refused_code",
                    source_label,
                )?,
                expected_wrong_use_refused_code: req_str(
                    expected,
                    "wrong_use_refused_code",
                    source_label,
                )?,
                expected_yard_lot_refused_code: req_str(
                    expected,
                    "yard_lot_refused_code",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::OmittedRoute => TwinCaseData::OmittedRoute(Box::new(OmittedRouteData {
            fob_usd_per_st: req_bigrat(inputs, "fob_usd_per_st", source_label)?,
            road_rate_usd_per_st_mi: req_bigrat(inputs, "road_rate_usd_per_st_mi", source_label)?,
            yard_rail_usd_per_st: req_bigrat(inputs, "yard_rail_usd_per_st", source_label)?,
            yard_handling_usd_per_st: req_bigrat(inputs, "yard_handling_usd_per_st", source_label)?,
            near_ineligible_miles: req_bigrat(inputs, "near_ineligible_miles", source_label)?,
            direct_local_miles: req_bigrat(inputs, "direct_local_miles", source_label)?,
            yard_last_mile_miles: req_bigrat(inputs, "yard_last_mile_miles", source_label)?,
            expected_eligible_candidates: req_str_vec(
                expected,
                "eligible_candidates",
                source_label,
            )?,
            expected_disqualified_candidate: req_str(
                expected,
                "disqualified_candidate",
                source_label,
            )?,
            expected_direct_delivered_usd_per_st: req_bigrat(
                expected,
                "direct_delivered_usd_per_st",
                source_label,
            )?,
            expected_direct_delivered_cents_per_st: req_i128(
                expected,
                "direct_delivered_cents_per_st",
                source_label,
            )?,
            expected_yard_delivered_usd_per_st: req_bigrat(
                expected,
                "yard_delivered_usd_per_st",
                source_label,
            )?,
            expected_yard_delivered_cents_per_st: req_i128(
                expected,
                "yard_delivered_cents_per_st",
                source_label,
            )?,
            expected_cost_gap_usd_per_st: req_bigrat(
                expected,
                "cost_gap_usd_per_st",
                source_label,
            )?,
            expected_cost_gap_cents_per_st: req_i128(
                expected,
                "cost_gap_cents_per_st",
                source_label,
            )?,
            expected_cheapest_delivered_id: req_str(
                expected,
                "cheapest_delivered_id",
                source_label,
            )?,
            expected_shortest_eligible_last_mile_id: req_str(
                expected,
                "shortest_eligible_last_mile_id",
                source_label,
            )?,
            expected_county_clip_omitted_origin_detected: req_bool(
                expected,
                "county_clip_omitted_origin_detected",
                source_label,
            )?,
        })),
        TwinCaseKind::UnitMismatch => TwinCaseData::UnitMismatch(Box::new(UnitMismatchData {
            verified_short_tons: req_bigrat(inputs, "verified_short_tons", source_label)?,
            st_to_mt_factor: req_bigrat(inputs, "st_to_mt_factor", source_label)?,
            unverified_source_tons: req_bigrat(inputs, "unverified_source_tons", source_label)?,
            msha_coal_annual_tons: req_bigrat(inputs, "msha_coal_annual_tons", source_label)?,
            expected_verified_metric_tonnes: req_bigrat(
                expected,
                "verified_metric_tonnes",
                source_label,
            )?,
            expected_roundtrip_short_tons: req_bigrat(
                expected,
                "roundtrip_short_tons",
                source_label,
            )?,
            expected_coal_refused_code: req_str(expected, "coal_refused_code", source_label)?,
        })),
        TwinCaseKind::DuplicateFlow => TwinCaseData::DuplicateFlow(Box::new(DuplicateFlowData {
            gross_inbound_quanta: req_i128(inputs, "gross_inbound_quanta", source_label)?,
            gross_outbound_quanta: req_i128(inputs, "gross_outbound_quanta", source_label)?,
            lot_id: req_str(inputs, "lot_id", source_label)?,
            leg1_key: req_str(inputs, "leg1_key", source_label)?,
            leg2_key: req_str(inputs, "leg2_key", source_label)?,
            leg1_quanta: req_i128(inputs, "leg1_quanta", source_label)?,
            leg2_quanta: req_i128(inputs, "leg2_quanta", source_label)?,
            expected_net_inward_quanta: req_i128(expected, "net_inward_quanta", source_label)?,
            expected_final_consumption_quanta: req_i128(
                expected,
                "final_consumption_quanta",
                source_label,
            )?,
            expected_naive_doubled_leg_sum_quanta: req_i128(
                expected,
                "naive_doubled_leg_sum_quanta",
                source_label,
            )?,
        })),
        TwinCaseKind::Suppression => TwinCaseData::Suppression(Box::new(SuppressionData {
            observed_cells: req_i128_vec(inputs, "observed_cells", source_label)?,
            observed_cell_ids: req_str_vec(inputs, "observed_cell_ids", source_label)?,
            suppressed_cell_ids: req_str_vec(inputs, "suppressed_cell_ids", source_label)?,
            single_suppressed_release_total: req_i128(
                inputs,
                "single_suppressed_release_total",
                source_label,
            )?,
            joint_release_1_total: req_i128(inputs, "joint_release_1_total", source_label)?,
            joint_release_2_total: req_i128(inputs, "joint_release_2_total", source_label)?,
            expected_co_suppressed_release_safe: req_bool(
                expected,
                "co_suppressed_release_safe",
                source_label,
            )?,
            expected_coerce_w_to_zero_code: req_str(
                expected,
                "coerce_w_to_zero_code",
                source_label,
            )?,
            expected_coerce_w_to_zero_exit: req_u8(
                expected,
                "coerce_w_to_zero_exit",
                source_label,
            )?,
            expected_single_margin_diff_code: req_str(
                expected,
                "single_margin_diff_code",
                source_label,
            )?,
            expected_single_margin_diff_exit: req_u8(
                expected,
                "single_margin_diff_exit",
                source_label,
            )?,
            expected_joint_release_diff_code: req_str(
                expected,
                "joint_release_diff_code",
                source_label,
            )?,
            expected_joint_release_diff_exit: req_u8(
                expected,
                "joint_release_diff_exit",
                source_label,
            )?,
        })),
        TwinCaseKind::CircularValidation => {
            TwinCaseData::CircularValidation(Box::new(CircularValidationData {
                predictor_ancestors: req_str_vec(inputs, "predictor_ancestors", source_label)?,
                target_series_id: req_str(inputs, "target_series_id", source_label)?,
                target_estimator_inputs: req_str_vec(
                    inputs,
                    "target_estimator_inputs",
                    source_label,
                )?,
                expected_independent_test_refused_code: req_str(
                    expected,
                    "independent_test_refused_code",
                    source_label,
                )?,
                expected_independent_test_refused_exit: req_u8(
                    expected,
                    "independent_test_refused_exit",
                    source_label,
                )?,
                expected_forecast_of_published_admitted: req_bool(
                    expected,
                    "forecast_of_published_admitted",
                    source_label,
                )?,
                expected_reconciliation_diagnostic_admitted: req_bool(
                    expected,
                    "reconciliation_diagnostic_admitted",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::MassConservation => {
            TwinCaseData::MassConservation(Box::new(MassConservationData {
                quantum_spec_id: req_str(inputs, "quantum_spec_id", source_label)?,
                opening_quanta: req_i128(inputs, "opening_quanta", source_label)?,
                saleable_created_quanta: req_i128(inputs, "saleable_created_quanta", source_label)?,
                accepted_receipts_quanta: req_i128(
                    inputs,
                    "accepted_receipts_quanta",
                    source_label,
                )?,
                closing_quanta: req_i128(inputs, "closing_quanta", source_label)?,
                outbound_quanta: req_i128(inputs, "outbound_quanta", source_label)?,
                local_use_quanta: req_i128(inputs, "local_use_quanta", source_label)?,
                recorded_loss_quanta: req_i128(inputs, "recorded_loss_quanta", source_label)?,
                pa_row_sum_source_tons: req_i128(inputs, "pa_row_sum_source_tons", source_label)?,
                pa_printed_statewide_source_tons: req_i128(
                    inputs,
                    "pa_printed_statewide_source_tons",
                    source_label,
                )?,
                potter_county_row_sum_source_tons: req_i128(
                    inputs,
                    "potter_county_row_sum_source_tons",
                    source_label,
                )?,
                potter_county_printed_source_tons: req_i128(
                    inputs,
                    "potter_county_printed_source_tons",
                    source_label,
                )?,
                expected_balance_residual_quanta: req_i128(
                    expected,
                    "balance_residual_quanta",
                    source_label,
                )?,
                expected_balance_closed: req_bool(expected, "balance_closed", source_label)?,
                expected_pa_statewide_delta: req_i128(
                    expected,
                    "pa_statewide_delta_source_tons",
                    source_label,
                )?,
                expected_potter_county_delta: req_i128(
                    expected,
                    "potter_county_delta_source_tons",
                    source_label,
                )?,
                expected_delta_matches_potter_county: req_bool(
                    expected,
                    "delta_matches_potter_county",
                    source_label,
                )?,
                expected_discrepancy_plugged: req_bool(
                    expected,
                    "discrepancy_plugged",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::OppositeDecisions => {
            TwinCaseData::OppositeDecisions(Box::new(OppositeDecisionsData {
                req: RailOptionRequest {
                    a_min_st: req_i128(inputs, "a_min_st", source_label)?,
                    a_max_st: req_i128(inputs, "a_max_st", source_label)?,
                    grid_step_st: req_i128(inputs, "grid_step_st", source_label)?,
                    order_demand_st: req_i128(inputs, "order_demand_st", source_label)?,
                    yard_throughput_sufficient_st: req_i128(
                        inputs,
                        "yard_throughput_sufficient_st",
                        source_label,
                    )?,
                    displacement_usd_per_st: req_bigrat(
                        inputs,
                        "displacement_usd_per_st",
                        source_label,
                    )?,
                    rail_option_cost_usd: req_bigrat(inputs, "rail_option_cost_usd", source_label)?,
                    materiality_margin_usd: req_bigrat(
                        inputs,
                        "materiality_margin_usd",
                        source_label,
                    )?,
                    prior_high_low_a: req_bigrat(inputs, "prior_high_low_a", source_label)?,
                    prior_low_low_a: req_bigrat(inputs, "prior_low_low_a", source_label)?,
                    mut_lb_output_st: req_i128(inputs, "mut_lb_output_st", source_label)?,
                    mut_committed_st: req_i128(inputs, "mut_committed_st", source_label)?,
                    mut_ub_output_st: req_i128(inputs, "mut_ub_output_st", source_label)?,
                    mut_capped_yard_st: req_i128(inputs, "mut_capped_yard_st", source_label)?,
                },
                expected_v_at_20k_usd: req_bigrat(expected, "v_at_20k_usd", source_label)?,
                expected_v_at_30k_usd: req_bigrat(expected, "v_at_30k_usd", source_label)?,
                expected_v_at_40k_usd: req_bigrat(expected, "v_at_40k_usd", source_label)?,
                expected_bound_lower_usd: req_bigrat(expected, "bound_lower_usd", source_label)?,
                expected_bound_upper_usd: req_bigrat(expected, "bound_upper_usd", source_label)?,
                expected_breakeven_st: req_bigrat(expected, "breakeven_st", source_label)?,
                expected_grid_positive_count: req_usize(
                    expected,
                    "grid_positive_count",
                    source_label,
                )?,
                expected_grid_tie_count: req_usize(expected, "grid_tie_count", source_label)?,
                expected_grid_negative_count: req_usize(
                    expected,
                    "grid_negative_count",
                    source_label,
                )?,
                expected_posterior_90_foil_usd: req_bigrat(
                    expected,
                    "posterior_90_foil_usd",
                    source_label,
                )?,
                expected_posterior_10_foil_usd: req_bigrat(
                    expected,
                    "posterior_10_foil_usd",
                    source_label,
                )?,
                expected_mut_lb_31k_usd: req_bigrat(expected, "mut_lb_31k_usd", source_label)?,
                expected_mut_31k_7k_committed_usd: req_bigrat(
                    expected,
                    "mut_31k_7k_committed_usd",
                    source_label,
                )?,
                expected_mut_ub_25k_sufficient_yard_usd: req_bigrat(
                    expected,
                    "mut_ub_25k_sufficient_yard_usd",
                    source_label,
                )?,
                expected_mut_ub_25k_5k_yard_usd: req_bigrat(
                    expected,
                    "mut_ub_25k_5k_yard_usd",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::SoldUseVsExtraction => {
            TwinCaseData::SoldUseVsExtraction(Box::new(SoldUseVsExtractionData {
                opening_st: req_i128(inputs, "opening_st", source_label)?,
                gross_extraction_st: req_i128(inputs, "gross_extraction_st", source_label)?,
                receipts_st: req_i128(inputs, "receipts_st", source_label)?,
                closing_st: req_i128(inputs, "closing_st", source_label)?,
                outbound_st: req_i128(inputs, "outbound_st", source_label)?,
                sold_or_used_st: req_i128(inputs, "sold_or_used_st", source_label)?,
                loss_st: req_i128(inputs, "loss_st", source_label)?,
                sold_operator: ObservationOperator::parse(&req_str(
                    inputs,
                    "sold_operator",
                    source_label,
                )?)?,
                extraction_operator: ObservationOperator::parse(&req_str(
                    inputs,
                    "extraction_operator",
                    source_label,
                )?)?,
                expected_balance_residual_st: req_i128(
                    expected,
                    "balance_residual_st",
                    source_label,
                )?,
                expected_sold_or_used_st: req_i128(expected, "sold_or_used_st", source_label)?,
                expected_gross_extraction_st: req_i128(
                    expected,
                    "gross_extraction_st",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::DispatchInformationCut => {
            let w1 = req_bigrat_vec(inputs, "world1_route_losses_usd", source_label)?;
            let w2 = req_bigrat_vec(inputs, "world2_route_losses_usd", source_label)?;
            if w1.len() != 2 || w2.len() != 2 {
                return Err(TwinRefusal::proof_failed(
                    "dispatch_information_cut expects 2 routes per world",
                ));
            }
            TwinCaseData::DispatchInformationCut(Box::new(DispatchInformationCutData {
                req: DispatchCutRequest {
                    world1_route_losses: [w1[0].clone(), w1[1].clone()],
                    world2_route_losses: [w2[0].clone(), w2[1].clone()],
                    guaranteed_lane_cost: req_bigrat(
                        inputs,
                        "guaranteed_lane_cost_usd",
                        source_label,
                    )?,
                    dispatch_cut_time: req_i64(inputs, "dispatch_cut_time", source_label)?,
                    outage_reveal_time: req_i64(inputs, "outage_reveal_time", source_label)?,
                },
                expected_clairvoyant_foil_usd: req_bigrat(
                    expected,
                    "clairvoyant_foil_usd",
                    source_label,
                )?,
                expected_fixed_worst_case_usd: req_bigrat(
                    expected,
                    "fixed_worst_case_usd",
                    source_label,
                )?,
                expected_randomized_minimax_usd: req_bigrat(
                    expected,
                    "randomized_minimax_usd",
                    source_label,
                )?,
                expected_guaranteed_cost_usd: req_bigrat(
                    expected,
                    "guaranteed_cost_usd",
                    source_label,
                )?,
                expected_advantage_vs_randomized_usd: req_bigrat(
                    expected,
                    "advantage_vs_randomized_usd",
                    source_label,
                )?,
                expected_advantage_vs_fixed_usd: req_bigrat(
                    expected,
                    "advantage_vs_fixed_usd",
                    source_label,
                )?,
                expected_kill_twin_1_detached_on_leak: req_bool(
                    expected,
                    "kill_twin_1_detached_on_leak",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::IssuerPropertySupport => {
            TwinCaseData::IssuerPropertySupport(Box::new(IssuerPropertySupportData {
                issuer_id: req_str(inputs, "issuer_id", source_label)?,
                filing_id: req_str(inputs, "filing_id", source_label)?,
                selection_id: req_str(inputs, "selection_id", source_label)?,
                disclosed_site_id: req_str(inputs, "disclosed_site_id", source_label)?,
                undisclosed_site_ids: req_str_vec(inputs, "undisclosed_site_ids", source_label)?,
                undisclosed_lowers_st: req_bigrat_vec(
                    inputs,
                    "undisclosed_lowers_st",
                    source_label,
                )?,
                undisclosed_uppers_st: req_bigrat_vec(
                    inputs,
                    "undisclosed_uppers_st",
                    source_label,
                )?,
                disclosed_reported_prod_st: req_bigrat(
                    inputs,
                    "disclosed_reported_prod_st",
                    source_label,
                )?,
                measured_obs_st: req_bigrat(inputs, "measured_obs_st", source_label)?,
                period_start: req_i64(inputs, "period_start", source_label)?,
                period_end: req_i64(inputs, "period_end", source_label)?,
                expected_undisclosed_digest_unchanged: req_bool(
                    expected,
                    "undisclosed_digest_unchanged",
                    source_label,
                )?,
                expected_measured_obs_digest_unchanged: req_bool(
                    expected,
                    "measured_obs_digest_unchanged",
                    source_label,
                )?,
                expected_discrepancy_st: req_bigrat(expected, "discrepancy_st", source_label)?,
            }))
        }
        TwinCaseKind::IssuerWithheldProperty => {
            TwinCaseData::IssuerWithheldProperty(Box::new(IssuerWithheldPropertyData {
                issuer_id: req_str(inputs, "issuer_id", source_label)?,
                filing_id: req_str(inputs, "filing_id", source_label)?,
                selection_id: req_str(inputs, "selection_id", source_label)?,
                disclosed_site_id: req_str(inputs, "disclosed_site_id", source_label)?,
                withheld_site_id: req_str(inputs, "withheld_site_id", source_label)?,
                disclosed_prod_st: req_bigrat(inputs, "disclosed_prod_st", source_label)?,
                withheld_prior_lower_st: req_bigrat(
                    inputs,
                    "withheld_prior_lower_st",
                    source_label,
                )?,
                withheld_prior_upper_st: req_bigrat(
                    inputs,
                    "withheld_prior_upper_st",
                    source_label,
                )?,
                period_start: req_i64(inputs, "period_start", source_label)?,
                period_end: req_i64(inputs, "period_end", source_label)?,
                expected_withheld_interval_unchanged: req_bool(
                    expected,
                    "withheld_interval_unchanged",
                    source_label,
                )?,
                expected_withheld_lower_st: req_bigrat(
                    expected,
                    "withheld_lower_st",
                    source_label,
                )?,
                expected_withheld_upper_st: req_bigrat(
                    expected,
                    "withheld_upper_st",
                    source_label,
                )?,
                expected_withheld_width_st: req_bigrat(
                    expected,
                    "withheld_width_st",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::IssuerNoneIndividuallyMaterial => {
            TwinCaseData::IssuerNoneIndividuallyMaterial(Box::new(IssuerNoneMaterialData {
                issuer_id: req_str(inputs, "issuer_id", source_label)?,
                filing_id: req_str(inputs, "filing_id", source_label)?,
                selection_id: req_str(inputs, "selection_id", source_label)?,
                statement_locator: req_str(inputs, "statement_locator", source_label)?,
                division_id: req_str(inputs, "division_id", source_label)?,
                division_summary_reserves_st: req_bigrat(
                    inputs,
                    "division_summary_reserves_st",
                    source_label,
                )?,
                site_ids: req_str_vec(inputs, "site_ids", source_label)?,
                site_lowers_st: req_bigrat_vec(inputs, "site_lowers_st", source_label)?,
                site_uppers_st: req_bigrat_vec(inputs, "site_uppers_st", source_label)?,
                period_start: req_i64(inputs, "period_start", source_label)?,
                period_end: req_i64(inputs, "period_end", source_label)?,
                expected_summary_class: req_str(expected, "summary_class", source_label)?,
                expected_selection_absence_kind: req_str(
                    expected,
                    "selection_absence_kind",
                    source_label,
                )?,
                expected_stored_as_unavailable: req_bool(
                    expected,
                    "stored_as_unavailable",
                    source_label,
                )?,
                expected_sites_digest_unchanged: req_bool(
                    expected,
                    "sites_digest_unchanged",
                    source_label,
                )?,
                expected_narrowed_site_count: req_usize(
                    expected,
                    "narrowed_site_count",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::IssuerProductionNotCapacity => {
            let ops_raw = req_str_vec(inputs, "disallowed_capacity_operators", source_label)?;
            let mut ops = Vec::with_capacity(ops_raw.len());
            for s in ops_raw {
                ops.push(ObservationOperator::parse(&s)?);
            }
            TwinCaseData::IssuerProductionNotCapacity(Box::new(IssuerProductionNotCapacityData {
                issuer_id: req_str(inputs, "issuer_id", source_label)?,
                property_id: req_str(inputs, "property_id", source_label)?,
                filing_id: req_str(inputs, "filing_id", source_label)?,
                reported_production_st: req_bigrat(inputs, "reported_production_st", source_label)?,
                source_operator: ObservationOperator::parse(&req_str(
                    inputs,
                    "source_operator",
                    source_label,
                )?)?,
                disallowed_capacity_operators: ops,
                period_start: req_i64(inputs, "period_start", source_label)?,
                period_end: req_i64(inputs, "period_end", source_label)?,
                expected_capacity_operators_refused_count: req_usize(
                    expected,
                    "capacity_operators_refused_count",
                    source_label,
                )?,
            }))
        }
        TwinCaseKind::IssuerReservesStayClaims => {
            TwinCaseData::IssuerReservesStayClaims(Box::new(IssuerReservesStayClaimsData {
                issuer_id: req_str(inputs, "issuer_id", source_label)?,
                property_id: req_str(inputs, "property_id", source_label)?,
                filing_id: req_str(inputs, "filing_id", source_label)?,
                as_of_date: req_i64(inputs, "as_of_date", source_label)?,
                point_of_reference: req_str(inputs, "point_of_reference", source_label)?,
                price_basis_usd_per_st: req_bigrat(inputs, "price_basis_usd_per_st", source_label)?,
                price_freight_basis: req_str(inputs, "price_freight_basis", source_label)?,
                proven_st: req_bigrat(inputs, "proven_st", source_label)?,
                probable_st: req_bigrat(inputs, "probable_st", source_label)?,
                measured_resource_st: req_bigrat(inputs, "measured_resource_st", source_label)?,
                royalty_portion_only: req_bool(inputs, "royalty_portion_only", source_label)?,
                bridge_snapshot_id: req_str(inputs, "bridge_snapshot_id", source_label)?,
                bridge_opening_bank_st: req_bigrat(inputs, "bridge_opening_bank_st", source_label)?,
                expected_disclosed_reserves_total_st: req_bigrat(
                    expected,
                    "disclosed_reserves_total_st",
                    source_label,
                )?,
                expected_disclosed_exclusive_resources_st: req_bigrat(
                    expected,
                    "disclosed_exclusive_resources_st",
                    source_label,
                )?,
                expected_bridge_snapshot_digest_unchanged: req_bool(
                    expected,
                    "bridge_snapshot_digest_unchanged",
                    source_label,
                )?,
            }))
        }
    };

    Ok(TwinFixture {
        schema,
        case_id,
        step_id,
        case_kind,
        title,
        synthetic,
        anchor,
        derivation,
        fixture_digest: blake3_wire_digest(raw.as_bytes()),
        expected_disposition,
        expected_refusal_code,
        expected_exit_code,
        data,
    })
}

pub fn load_fixture_from_path(path: &Path) -> Result<TwinFixture, TwinRefusal> {
    let raw = fs::read_to_string(path).map_err(|e| {
        TwinRefusal::proof_failed(format!("cannot read fixture `{}`: {e}", path.display()))
    })?;
    parse_fixture_toml(&raw, &path.display().to_string())
}

pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<TwinFixture>, TwinRefusal> {
    let mut out = Vec::with_capacity(GATE_TWIN_01_STEP_IDS.len());
    for (idx, &step_id) in GATE_TWIN_01_STEP_IDS.iter().enumerate() {
        let p = dir.join(format!("{step_id}.toml"));
        let fix = load_fixture_from_path(&p)?;
        if fix.step_id != step_id || fix.case_id != GATE_TWIN_01_CASE_IDS[idx] {
            return Err(TwinRefusal::proof_failed(format!(
                "fixture `{}` header mismatch: got ({}, {}), expected ({}, {})",
                p.display(),
                fix.step_id,
                fix.case_id,
                step_id,
                GATE_TWIN_01_CASE_IDS[idx]
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

pub fn load_pinned_roster() -> Result<Vec<TwinFixture>, TwinRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_TWIN_01_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_TWIN_01_FIXTURES.iter().enumerate() {
        let fix = parse_fixture_toml(raw, step_id)?;
        if fix.step_id != step_id || fix.case_id != GATE_TWIN_01_CASE_IDS[idx] {
            return Err(TwinRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` header mismatch"
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Cross-check all 8 registered `GATE-TWIN-01` `(code, exit)` rows against live `registries/refusals.toml`.
pub fn verify_refusal_registry_rows(refusals_toml: &str) -> Result<(), TwinRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush =
        |code: &mut Option<String>, exit: &mut Option<u8>, map: &mut BTreeMap<String, u8>| {
            if let (Some(c), Some(e)) = (code.take(), exit.take()) {
                map.insert(c, e);
            } else {
                *code = None;
                *exit = None;
            }
        };

    for raw_line in refusals_toml.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line == "[[refusals]]" {
            flush(&mut cur_code, &mut cur_exit, &mut found);
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim();
            if key == "code" {
                if let Ok(s) = parse_dq_string(val) {
                    cur_code = Some(s);
                }
            } else if key == "exit"
                && let Ok(e) = val.parse::<u8>()
            {
                cur_exit = Some(e);
            }
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found);

    for &(code, expected_exit) in &REGISTERED_TWIN_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(TwinRefusal::proof_failed(format!(
                "registries/refusals.toml missing registered code `{code}`"
            )));
        };
        if actual_exit != expected_exit {
            return Err(TwinRefusal::proof_failed(format!(
                "registries/refusals.toml exit mismatch for `{code}`: actual={actual_exit}, expected={expected_exit}"
            )));
        }
    }
    Ok(())
}

// ============================================================================
// Case execution, mutated controls, and BD-013 registered rerun entry point
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwinCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub case_kind: String,
    pub cut: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub computed_disposition: String,
    pub computed_refusal_code: String,
    pub computed_exit_code: u8,
    pub canonical_payload: String,
    pub output_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwinMutatedControlResult {
    pub control_id: String,
    pub parent_case_id: String,
    pub parent_step_id: String,
    pub mutation: String,
    pub cut: String,
    pub refusal_code: String,
    pub exit_code: u8,
    pub fixture_digest: WireDigest,
    pub canonical_payload: String,
    pub output_digest: WireDigest,
}

fn check_eq<T: PartialEq + fmt::Debug>(
    label: &str,
    actual: &T,
    expected: &T,
) -> Result<(), TwinRefusal> {
    if actual != expected {
        return Err(TwinRefusal::proof_failed(format!(
            "{label} mismatch: actual={actual:?}, expected={expected:?}"
        )));
    }
    Ok(())
}

fn expect_refusal_err<T: fmt::Debug>(
    label: &str,
    res: Result<T, TwinRefusal>,
) -> Result<TwinRefusal, TwinRefusal> {
    match res {
        Err(refusal) => Ok(refusal),
        Ok(val) => Err(TwinRefusal::proof_failed(format!(
            "{label} unexpectedly succeeded with {val:?}"
        ))),
    }
}

/// Run one `GATE-TWIN-01` fixture from first principles. Every emitted numeric value, disposition,
/// refusal code, and exit code is computed by the general oracle and compared to the fixture
/// (never copied from `[expected]`).
pub fn run_case(fixture: &TwinFixture, cut: &str) -> Result<TwinCaseResult, TwinRefusal> {
    let (computed_disposition, computed_refusal, payload_value): (
        String,
        TwinRefusal,
        serde_json::Value,
    ) = match &fixture.data {
        TwinCaseData::IdCollision(d) => {
            let left = TypedElementId::new(d.left_namespace, &d.colliding_raw_id);
            let right = TypedElementId::new(d.right_namespace, &d.colliding_raw_id);
            let stamp = TemporalStamp {
                valid_start: 20250101,
                valid_end: None,
                first_available: 20250101,
                recorded_at: 20250101,
            };
            let mut fuzzy_edges = Vec::new();
            for pair in d.chain_nodes.windows(2) {
                fuzzy_edges.push(IdentityEdge {
                    id: format!("fuzzy:{}->{}", pair[0], pair[1]),
                    relation: d.requested_relation,
                    from: TypedElementId::new(IdNamespace::SiteId, &pair[0]),
                    to: TypedElementId::new(IdNamespace::SiteId, &pair[1]),
                    time: stamp,
                    purpose: RelationPurpose::Rollup,
                    grade: RelationGrade::C,
                    evidence: vec!["obs:fuzzy".to_string()],
                    alternatives: "cand:fuzzy".to_string(),
                    supersedes: None,
                });
            }
            let res = evaluate_identity_resolution(
                &left,
                &right,
                &fuzzy_edges,
                d.chain_has_contradiction,
            );
            let ref_err = expect_refusal_err(
                "certify_identity_relation",
                certify_identity_relation(
                    &fuzzy_edges,
                    &left,
                    &right,
                    d.requested_relation,
                    d.chain_has_contradiction,
                    d.valid_at,
                    d.known_at,
                ),
            )?;
            let disp = if res.automatic_merges == 0 && !res.chain_merge_authorized {
                "RefusedCandidateOnly"
            } else {
                "UnexpectedMerge"
            };
            check_eq(
                "distinct_typed_ids",
                &res.distinct_typed_ids,
                &d.expected_distinct_typed_ids,
            )?;
            check_eq(
                "automatic_merges",
                &res.automatic_merges,
                &d.expected_automatic_merges,
            )?;
            check_eq(
                "chain_merge_authorized",
                &res.chain_merge_authorized,
                &d.expected_chain_merge_authorized,
            )?;
            let val = serde_json::json!({
                "automatic_merges": res.automatic_merges,
                "case_id": fixture.case_id,
                "chain_merge_authorized": res.chain_merge_authorized,
                "cut": cut,
                "disposition": disp,
                "distinct_typed_ids": res.distinct_typed_ids,
                "exit_code": ref_err.exit_code,
                "refusal_code": ref_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), ref_err, val)
        }
        TwinCaseData::PermitMeasurementGroup(d) => {
            let mut rows = Vec::with_capacity(d.permit_ids.len());
            for (i, permit_id) in d.permit_ids.iter().enumerate() {
                rows.push(PermitMeasurementRow {
                    permit_id: permit_id.clone(),
                    site_name: d.site_names[i].clone(),
                    quantity_source_tons: d.quantities_source_tons[i],
                    hours: d.hours[i],
                    measurement_group: Some(d.measurement_group.clone()),
                });
            }
            let alt = evaluate_measurement_group_alternatives(&rows)?;
            let unblocked_err = expect_refusal_err(
                "unblocked_split_across_measurement_group",
                check_validation_split(&rows[0..1], &rows[1..2]),
            )?;
            let blocked_ok = check_validation_split(&rows, &[]).is_ok();
            let disp = if alt.unresolved_sensitivity_source_tons > 0 && blocked_ok {
                "UnresolvedMeasurementGroup"
            } else {
                "UnexpectedMeasurementGroupState"
            };
            check_eq(
                "retained_unmerged_rows",
                &alt.retained_unmerged_rows,
                &d.expected_retained_unmerged_rows,
            )?;
            check_eq(
                "independent_sum",
                &alt.independent_sum_source_tons,
                &d.expected_independent_sum,
            )?;
            check_eq(
                "shared_sum",
                &alt.shared_sum_source_tons,
                &d.expected_shared_sum,
            )?;
            check_eq(
                "unresolved_sensitivity",
                &alt.unresolved_sensitivity_source_tons,
                &d.expected_unresolved_sensitivity,
            )?;
            check_eq(
                "blocked_split_passed",
                &blocked_ok,
                &d.expected_blocked_split_passed,
            )?;
            let val = serde_json::json!({
                "blocked_split_passed": blocked_ok,
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": unblocked_err.exit_code,
                "independent_sum_source_tons": alt.independent_sum_source_tons.to_string(),
                "refusal_code": unblocked_err.code,
                "retained_unmerged_rows": alt.retained_unmerged_rows,
                "shared_sum_source_tons": alt.shared_sum_source_tons.to_string(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "unresolved_sensitivity_source_tons": alt.unresolved_sensitivity_source_tons.to_string(),
            });
            (disp.to_string(), unblocked_err, val)
        }
        TwinCaseData::PortableHistory(d) => {
            let plant = TypedElementId::new(IdNamespace::PlantId, &d.plant_id);
            let mut eps = Vec::with_capacity(d.episode_hosts.len());
            for (i, episode_host) in d.episode_hosts.iter().enumerate() {
                let host = TypedElementId::new(IdNamespace::SiteId, episode_host);
                eps.push(OperationEpisode {
                    plant: plant.clone(),
                    possible_hosts: vec![host.clone()],
                    assigned_host: Some(host),
                    valid: TimeInterval::new(d.episode_starts[i], d.episode_ends[i])?,
                    hours: d.episode_hours[i],
                    mass_quanta: d.episode_mass_quanta[i],
                    evidence: vec![format!("obs:ep-{i}")],
                });
            }
            let cut_res = cut_and_validate_portable_episodes(&eps)?;
            let alpha_h = cut_res
                .hours_by_host
                .get(&d.episode_hosts[0])
                .copied()
                .unwrap_or(0);
            let beta_h = cut_res
                .hours_by_host
                .get(&d.episode_hosts[1])
                .copied()
                .unwrap_or(0);
            let alpha_m = cut_res
                .mass_by_host
                .get(&d.episode_hosts[0])
                .copied()
                .unwrap_or(0);
            let beta_m = cut_res
                .mass_by_host
                .get(&d.episode_hosts[1])
                .copied()
                .unwrap_or(0);

            // Overlapping dual-host allocation must be refused (INV-TWIN-3).
            let mut bad_overlap = eps.clone();
            bad_overlap.push(OperationEpisode {
                plant: plant.clone(),
                possible_hosts: vec![TypedElementId::new(
                    IdNamespace::SiteId,
                    &d.episode_hosts[1],
                )],
                assigned_host: Some(TypedElementId::new(
                    IdNamespace::SiteId,
                    &d.episode_hosts[1],
                )),
                valid: TimeInterval::new(d.overlap_start, d.overlap_end)?,
                hours: 40,
                mass_quanta: 5_000,
                evidence: vec!["obs:dual-overlap".to_string()],
            });
            let overlap_err = expect_refusal_err(
                "concurrent_dual_host_portable_allocation",
                cut_and_validate_portable_episodes(&bad_overlap),
            )?;

            // Unresolved overlap without assigned host stays an alternative candidate set.
            let unresolved_ep = OperationEpisode {
                plant,
                possible_hosts: vec![
                    TypedElementId::new(IdNamespace::SiteId, &d.episode_hosts[0]),
                    TypedElementId::new(IdNamespace::SiteId, &d.episode_hosts[1]),
                ],
                assigned_host: None,
                valid: TimeInterval::new(d.overlap_start, d.overlap_end)?,
                hours: 0,
                mass_quanta: 0,
                evidence: vec!["obs:unresolved-overlap".to_string()],
            };
            let alt_res = cut_and_validate_portable_episodes(&[unresolved_ep])?;
            let unresolved_cand_len = alt_res.unresolved_overlaps.first().map_or(0, Vec::len);

            let disp = "CutSequentialEpisodes";
            check_eq(
                "cut_episode_count",
                &cut_res.cut_episode_count,
                &d.expected_cut_episode_count,
            )?;
            check_eq("site_alpha_hours", &alpha_h, &d.expected_site_alpha_hours)?;
            check_eq("site_beta_hours", &beta_h, &d.expected_site_beta_hours)?;
            check_eq(
                "site_alpha_mass_quanta",
                &alpha_m,
                &d.expected_site_alpha_mass_quanta,
            )?;
            check_eq(
                "site_beta_mass_quanta",
                &beta_m,
                &d.expected_site_beta_mass_quanta,
            )?;
            check_eq("total_hours", &cut_res.total_hours, &d.expected_total_hours)?;
            check_eq(
                "total_mass_quanta",
                &cut_res.total_mass_quanta,
                &d.expected_total_mass_quanta,
            )?;
            check_eq(
                "unresolved_overlap_candidates",
                &unresolved_cand_len,
                &d.expected_unresolved_overlap_candidates,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "cut_episode_count": cut_res.cut_episode_count,
                "disposition": disp,
                "exit_code": overlap_err.exit_code,
                "refusal_code": overlap_err.code,
                "site_alpha_hours": alpha_h.to_string(),
                "site_alpha_mass_quanta": alpha_m.to_string(),
                "site_beta_hours": beta_h.to_string(),
                "site_beta_mass_quanta": beta_m.to_string(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "total_hours": cut_res.total_hours.to_string(),
                "total_mass_quanta": cut_res.total_mass_quanta.to_string(),
                "unresolved_overlap_candidates": unresolved_cand_len,
            });
            (disp.to_string(), overlap_err, val)
        }
        TwinCaseData::PermitCountyRollover(d) => {
            let recs = vec![
                VintageRecord {
                    permit_id: d.from_permit.clone(),
                    county_fips: d.from_county_fips.clone(),
                    vintage_year: d.from_vintage,
                    mass_quanta: d.from_mass_quanta,
                },
                VintageRecord {
                    permit_id: d.to_permit.clone(),
                    county_fips: d.to_county_fips.clone(),
                    vintage_year: d.to_vintage,
                    mass_quanta: d.to_mass_quanta,
                },
            ];
            let cw = vec![DatedCrosswalk {
                from_permit: d.from_permit.clone(),
                to_permit: d.to_permit.clone(),
                from_county_fips: d.from_county_fips.clone(),
                to_county_fips: d.to_county_fips.clone(),
                from_vintage: d.from_vintage,
                to_vintage: d.to_vintage,
                effective_date: d.effective_date,
            }];
            let ok_rollup = evaluate_vintage_rollup(&recs, &cw)?;
            let no_cw_err = expect_refusal_err(
                "vintage_rollup_without_crosswalk",
                evaluate_vintage_rollup(&recs, &[]),
            )?;
            let disp = "ExplicitDatedCrosswalk";
            check_eq(
                "retained_native_rows",
                &ok_rollup.retained_native_rows,
                &d.expected_retained_native_rows,
            )?;
            check_eq(
                "crosswalked_total_quanta",
                &ok_rollup.total_quanta,
                &d.expected_crosswalked_total_quanta,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "crosswalked_total_quanta": ok_rollup.total_quanta.to_string(),
                "cut": cut,
                "disposition": disp,
                "exit_code": no_cw_err.exit_code,
                "refusal_code": no_cw_err.code,
                "retained_native_rows": ok_rollup.retained_native_rows,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), no_cw_err, val)
        }
        TwinCaseData::OwnershipLookahead(d) => {
            let site = TypedElementId::new(IdNamespace::SiteId, &d.site_id);
            let pre_parent = TypedElementId::new(IdNamespace::EntityId, &d.pre_closing_parent);
            let post_parent = TypedElementId::new(IdNamespace::EntityId, &d.post_closing_parent);
            let msha_ctrl = TypedElementId::new(IdNamespace::EntityId, &d.msha_controller_string);
            let arcosa_ent = TypedElementId::new(IdNamespace::EntityId, &d.arcosa_entity_id);
            let arcosa_new = TypedElementId::new(IdNamespace::EntityId, &d.arcosa_new_parent);
            let asset_op = TypedElementId::new(IdNamespace::EntityId, &d.asset_scoped_operator);

            let assertions = vec![
                BitemporalAssertion {
                    id: "edge:legal-pre".to_string(),
                    relation: RelationKey::LegalParent,
                    subject: site.clone(),
                    object: pre_parent.clone(),
                    valid_start: 20200101,
                    valid_end: None,
                    first_available: 20200101,
                    recorded_at: 20200101,
                    supersedes: None,
                    asset_scoped: false,
                },
                BitemporalAssertion {
                    id: "edge:legal-post".to_string(),
                    relation: RelationKey::LegalParent,
                    subject: site.clone(),
                    object: post_parent.clone(),
                    valid_start: d.closing_valid_date,
                    valid_end: None,
                    first_available: d.closing_available_date,
                    recorded_at: d.closing_available_date,
                    supersedes: Some("edge:legal-pre".to_string()),
                    asset_scoped: false,
                },
                BitemporalAssertion {
                    id: "edge:msha-admin".to_string(),
                    relation: RelationKey::AdministrativeController,
                    subject: site.clone(),
                    object: msha_ctrl,
                    valid_start: 20200101,
                    valid_end: None,
                    first_available: d.msha_snapshot_date,
                    recorded_at: d.msha_snapshot_date,
                    supersedes: None,
                    asset_scoped: false,
                },
                BitemporalAssertion {
                    id: "edge:arcosa-share-deal".to_string(),
                    relation: RelationKey::LegalParent,
                    subject: arcosa_ent.clone(),
                    object: arcosa_new,
                    valid_start: d.arcosa_deal_date,
                    valid_end: None,
                    first_available: d.arcosa_deal_date,
                    recorded_at: d.arcosa_deal_date,
                    supersedes: None,
                    asset_scoped: false,
                },
                BitemporalAssertion {
                    id: "edge:asset-op".to_string(),
                    relation: RelationKey::AdministrativeController,
                    subject: site.clone(),
                    object: asset_op.clone(),
                    valid_start: 20200101,
                    valid_end: None,
                    first_available: 20200101,
                    recorded_at: 20200101,
                    supersedes: None,
                    asset_scoped: true,
                },
            ];

            let p_before = select_as_of(
                &assertions,
                &site,
                RelationKey::LegalParent,
                d.pre_valid_query_date,
                d.late_known_query_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing pre-closing parent"))?
            .object
            .raw
            .clone();
            let p_on_before_avail = select_as_of(
                &assertions,
                &site,
                RelationKey::LegalParent,
                d.closing_valid_date,
                d.early_known_query_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing pre-availability parent"))?
            .object
            .raw
            .clone();
            let p_on_at_avail = select_as_of(
                &assertions,
                &site,
                RelationKey::LegalParent,
                d.closing_valid_date,
                d.closing_available_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing post-availability parent"))?
            .object
            .raw
            .clone();
            let admin_ctrl = select_as_of(
                &assertions,
                &site,
                RelationKey::AdministrativeController,
                d.msha_snapshot_date,
                d.msha_snapshot_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing MSHA admin controller"))?
            .object
            .raw
            .clone();
            let lookahead_err = expect_refusal_err(
                "prospective_cut_lookahead",
                check_prospective_cut(
                    &assertions,
                    &site,
                    RelationKey::LegalParent,
                    &post_parent,
                    d.closing_valid_date,
                    d.early_known_query_date,
                ),
            )?;
            let arcosa_after = select_as_of(
                &assertions,
                &arcosa_ent,
                RelationKey::LegalParent,
                d.arcosa_deal_date,
                d.arcosa_deal_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing Arcosa share-deal parent"))?
            .object
            .raw
            .clone();
            // Asset-scoped edge on site is unaffected by entity share deal at arcosa_deal_date.
            let asset_after = select_as_of(
                &assertions,
                &site,
                RelationKey::AdministrativeController,
                d.arcosa_deal_date,
                d.arcosa_deal_date,
            )
            .ok_or_else(|| TwinRefusal::proof_failed("missing asset-scoped edge"))?;
            let asset_unchanged = asset_after.asset_scoped && asset_after.object == asset_op;

            let disp = "BitemporalRelationSeparated";
            check_eq(
                "parent_before_closing",
                &p_before,
                &d.expected_parent_before_closing,
            )?;
            check_eq(
                "parent_on_closing_before_availability",
                &p_on_before_avail,
                &d.expected_parent_on_closing_before_availability,
            )?;
            check_eq(
                "parent_on_closing_at_availability",
                &p_on_at_avail,
                &d.expected_parent_on_closing_at_availability,
            )?;
            check_eq(
                "admin_controller_at_msha_snapshot",
                &admin_ctrl,
                &d.expected_admin_controller_at_msha_snapshot,
            )?;
            check_eq(
                "admin_controller_id_count",
                &d.msha_active_intermittent_id_count,
                &d.expected_admin_controller_id_count,
            )?;
            check_eq(
                "arcosa_entity_parent_after_deal",
                &arcosa_after,
                &d.expected_arcosa_entity_parent_after_deal,
            )?;
            check_eq(
                "arcosa_asset_edge_unchanged",
                &asset_unchanged,
                &d.expected_arcosa_asset_edge_unchanged,
            )?;
            let val = serde_json::json!({
                "admin_controller_at_msha_snapshot": admin_ctrl,
                "admin_controller_id_count": d.msha_active_intermittent_id_count,
                "arcosa_asset_edge_unchanged": asset_unchanged,
                "arcosa_entity_parent_after_deal": arcosa_after,
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": lookahead_err.exit_code,
                "parent_before_closing": p_before,
                "parent_on_closing_at_availability": p_on_at_avail,
                "parent_on_closing_before_availability": p_on_before_avail,
                "refusal_code": lookahead_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), lookahead_err, val)
        }
        TwinCaseData::QualificationExpiry(d) => {
            let conc_key = QualificationKey {
                program: d.concrete_program.clone(),
                issuer: d.issuer.clone(),
                producer_id: d.producer_id.clone(),
                material_code: d.material_code.clone(),
                use_class: "concrete".to_string(),
                method_edition: d.concrete_edition.clone(),
            };
            let bit_key = QualificationKey {
                program: d.bituminous_program.clone(),
                issuer: d.issuer.clone(),
                producer_id: d.producer_id.clone(),
                material_code: d.material_code.clone(),
                use_class: "bituminous".to_string(),
                method_edition: d.bituminous_edition.clone(),
            };
            let records = vec![
                QualificationRecord {
                    key: conc_key.clone(),
                    rating_value: d.concrete_rsla,
                    valid_start: d.valid_start,
                    valid_end: d.valid_end,
                    active: true,
                    covers_yard_lot: false,
                },
                QualificationRecord {
                    key: bit_key.clone(),
                    rating_value: d.bituminous_rsla,
                    valid_start: d.valid_start,
                    valid_end: d.valid_end,
                    active: true,
                    covers_yard_lot: false,
                },
            ];
            let conc_val =
                evaluate_qualification_lookup(&records, &conc_key, d.valid_load_date, false)?;
            let bit_val =
                evaluate_qualification_lookup(&records, &bit_key, d.valid_load_date, false)?;
            let distinct_ratings = usize::from(conc_val != bit_val) + 1;

            let exp_err = expect_refusal_err(
                "expired_qualification_load",
                evaluate_qualification_lookup(&records, &conc_key, d.expired_load_date, false),
            )?;
            let wrong_use_key = QualificationKey {
                use_class: d.wrong_use_class.clone(),
                ..conc_key.clone()
            };
            let wrong_use_err = expect_refusal_err(
                "wrong_use_qualification_load",
                evaluate_qualification_lookup(&records, &wrong_use_key, d.valid_load_date, false),
            )?;
            let yard_err = expect_refusal_err(
                "yard_lot_qualification_load",
                evaluate_qualification_lookup(&records, &conc_key, d.valid_load_date, true),
            )?;

            let disp = "ProgramKeyedQualification";
            check_eq("concrete_rsla", &conc_val, &d.expected_concrete_rsla)?;
            check_eq("bituminous_rsla", &bit_val, &d.expected_bituminous_rsla)?;
            check_eq(
                "distinct_program_ratings",
                &distinct_ratings,
                &d.expected_distinct_program_ratings,
            )?;
            check_eq(
                "expired_refused_code",
                &exp_err.code,
                &d.expected_expired_refused_code,
            )?;
            check_eq(
                "wrong_use_refused_code",
                &wrong_use_err.code,
                &d.expected_wrong_use_refused_code,
            )?;
            check_eq(
                "yard_lot_refused_code",
                &yard_err.code,
                &d.expected_yard_lot_refused_code,
            )?;
            let val = serde_json::json!({
                "bituminous_rsla": bit_val.to_canonical_json(),
                "case_id": fixture.case_id,
                "concrete_rsla": conc_val.to_canonical_json(),
                "cut": cut,
                "disposition": disp,
                "distinct_program_ratings": distinct_ratings,
                "exit_code": exp_err.exit_code,
                "expired_refused_code": exp_err.code,
                "refusal_code": exp_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "wrong_use_refused_code": wrong_use_err.code,
                "yard_lot_refused_code": yard_err.code,
            });
            (disp.to_string(), exp_err, val)
        }
        TwinCaseData::OmittedRoute(d) => {
            let zero = BigRat::zero();
            let candidates = vec![
                RouteCandidate {
                    candidate_id: "near_8mi_ineligible".to_string(),
                    origin_in_source_county: true,
                    qualified: false,
                    fob_usd_per_st: d.fob_usd_per_st.clone(),
                    road_miles: Some(d.near_ineligible_miles.clone()),
                    road_rate_usd_per_st_mi: Some(d.road_rate_usd_per_st_mi.clone()),
                    rail_usd_per_st: zero.clone(),
                    transfer_handling_usd_per_st: zero.clone(),
                },
                RouteCandidate {
                    candidate_id: "direct_24mi_local".to_string(),
                    origin_in_source_county: true,
                    qualified: true,
                    fob_usd_per_st: d.fob_usd_per_st.clone(),
                    road_miles: Some(d.direct_local_miles.clone()),
                    road_rate_usd_per_st_mi: Some(d.road_rate_usd_per_st_mi.clone()),
                    rail_usd_per_st: zero.clone(),
                    transfer_handling_usd_per_st: zero.clone(),
                },
                RouteCandidate {
                    candidate_id: "yard_11mi_outside".to_string(),
                    origin_in_source_county: false,
                    qualified: true,
                    fob_usd_per_st: d.fob_usd_per_st.clone(),
                    road_miles: Some(d.yard_last_mile_miles.clone()),
                    road_rate_usd_per_st_mi: Some(d.road_rate_usd_per_st_mi.clone()),
                    rail_usd_per_st: d.yard_rail_usd_per_st.clone(),
                    transfer_handling_usd_per_st: d.yard_handling_usd_per_st.clone(),
                },
            ];
            let full = evaluate_delivered_routes(&candidates, false)?;
            let clipped = evaluate_delivered_routes(&candidates, true)?;
            let clipped_detected = clipped
                .clipped_out_qualified_ids
                .iter()
                .any(|id| id == "yard_11mi_outside");

            // Absent weight must refuse BEFORE search (no 1.0 default).
            let mut missing_w = candidates.clone();
            missing_w[1].road_miles = None;
            let weight_err = expect_refusal_err(
                "missing_route_weight",
                evaluate_delivered_routes(&missing_w, false),
            )?;

            let direct_cost = full
                .eligible_costs
                .get("direct_24mi_local")
                .ok_or_else(|| TwinRefusal::proof_failed("missing direct_24mi_local"))?;
            let yard_cost = full
                .eligible_costs
                .get("yard_11mi_outside")
                .ok_or_else(|| TwinRefusal::proof_failed("missing yard_11mi_outside"))?;
            let direct_cents = direct_cost.round_half_even_scaled(2)?;
            let yard_cents = yard_cost.round_half_even_scaled(2)?;
            let gap_cents = full.cost_gap_usd_per_st.round_half_even_scaled(2)?;
            let eligible_ids: Vec<String> = full.eligible_costs.keys().cloned().collect();
            let disq = full.disqualified_ids.first().cloned().unwrap_or_default();

            let disp = "DeliveredCostAndRouteEligible";
            check_eq(
                "eligible_candidates",
                &eligible_ids,
                &d.expected_eligible_candidates,
            )?;
            check_eq(
                "disqualified_candidate",
                &disq,
                &d.expected_disqualified_candidate,
            )?;
            check_eq(
                "direct_delivered_usd_per_st",
                direct_cost,
                &d.expected_direct_delivered_usd_per_st,
            )?;
            check_eq(
                "direct_delivered_cents_per_st",
                &direct_cents,
                &d.expected_direct_delivered_cents_per_st,
            )?;
            check_eq(
                "yard_delivered_usd_per_st",
                yard_cost,
                &d.expected_yard_delivered_usd_per_st,
            )?;
            check_eq(
                "yard_delivered_cents_per_st",
                &yard_cents,
                &d.expected_yard_delivered_cents_per_st,
            )?;
            check_eq(
                "cost_gap_usd_per_st",
                &full.cost_gap_usd_per_st,
                &d.expected_cost_gap_usd_per_st,
            )?;
            check_eq(
                "cost_gap_cents_per_st",
                &gap_cents,
                &d.expected_cost_gap_cents_per_st,
            )?;
            check_eq(
                "cheapest_delivered_id",
                &full.cheapest_delivered_id,
                &d.expected_cheapest_delivered_id,
            )?;
            check_eq(
                "shortest_eligible_last_mile_id",
                &full.shortest_eligible_last_mile_id,
                &d.expected_shortest_eligible_last_mile_id,
            )?;
            check_eq(
                "county_clip_omitted_origin_detected",
                &clipped_detected,
                &d.expected_county_clip_omitted_origin_detected,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cheapest_delivered_id": full.cheapest_delivered_id,
                "cost_gap_cents_per_st": gap_cents,
                "cost_gap_usd_per_st": full.cost_gap_usd_per_st.to_canonical_json(),
                "county_clip_omitted_origin_detected": clipped_detected,
                "cut": cut,
                "direct_delivered_cents_per_st": direct_cents,
                "direct_delivered_usd_per_st": direct_cost.to_canonical_json(),
                "disposition": disp,
                "disqualified_candidate": disq,
                "eligible_candidates": eligible_ids,
                "exit_code": weight_err.exit_code,
                "refusal_code": weight_err.code,
                "shortest_eligible_last_mile_id": full.shortest_eligible_last_mile_id,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "yard_delivered_cents_per_st": yard_cents,
                "yard_delivered_usd_per_st": yard_cost.to_canonical_json(),
            });
            (disp.to_string(), weight_err, val)
        }
        TwinCaseData::UnitMismatch(d) => {
            let expected_factor = BigRat::from_frac(EXACT_ST_TO_MT_NUM, EXACT_ST_TO_MT_DEN)?;
            check_eq("st_to_mt_factor", &d.st_to_mt_factor, &expected_factor)?;
            let mt = convert_verified_mass(
                &d.verified_short_tons,
                TwinMassUnit::ShortTon,
                TwinMassUnit::MetricTonne,
            )?;
            let rt_st =
                convert_verified_mass(&mt, TwinMassUnit::MetricTonne, TwinMassUnit::ShortTon)?;
            let unverified_err = expect_refusal_err(
                "sum_source_ton_unverified_with_short_ton",
                sum_verified_masses(
                    &[
                        (d.verified_short_tons.clone(), TwinMassUnit::ShortTon),
                        (
                            d.unverified_source_tons.clone(),
                            TwinMassUnit::SourceTonUnverified,
                        ),
                    ],
                    TwinMassUnit::ShortTon,
                ),
            )?;
            let coal_err = expect_refusal_err(
                "sum_msha_coal_with_aggregates",
                sum_verified_masses(
                    &[
                        (d.verified_short_tons.clone(), TwinMassUnit::ShortTon),
                        (
                            d.msha_coal_annual_tons.clone(),
                            TwinMassUnit::CoalAnnualProduction,
                        ),
                    ],
                    TwinMassUnit::ShortTon,
                ),
            )?;
            let disp = "VerifiedUnitConversionOnly";
            check_eq(
                "verified_metric_tonnes",
                &mt,
                &d.expected_verified_metric_tonnes,
            )?;
            check_eq(
                "roundtrip_short_tons",
                &rt_st,
                &d.expected_roundtrip_short_tons,
            )?;
            check_eq(
                "coal_refused_code",
                &coal_err.code,
                &d.expected_coal_refused_code,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "coal_refused_code": coal_err.code,
                "cut": cut,
                "disposition": disp,
                "exit_code": unverified_err.exit_code,
                "refusal_code": unverified_err.code,
                "roundtrip_short_tons": rt_st.to_canonical_json(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "verified_metric_tonnes": mt.to_canonical_json(),
            });
            (disp.to_string(), unverified_err, val)
        }
        TwinCaseData::DuplicateFlow(d) => {
            let boundary_moves = vec![
                LotMovement {
                    movement_key: "mv:boundary-in".to_string(),
                    lot_id: "LOT-BOUND-IN".to_string(),
                    from_node: "EXTERNAL".to_string(),
                    to_node: "METRO-NODE".to_string(),
                    quanta: d.gross_inbound_quanta,
                    crosses_boundary: BoundaryKind::Inbound,
                    is_final_consumption: false,
                },
                LotMovement {
                    movement_key: "mv:boundary-out".to_string(),
                    lot_id: "LOT-BOUND-OUT".to_string(),
                    from_node: "METRO-NODE".to_string(),
                    to_node: "EXTERNAL".to_string(),
                    quanta: d.gross_outbound_quanta,
                    crosses_boundary: BoundaryKind::Outbound,
                    is_final_consumption: false,
                },
            ];
            let boundary_res = rollup_lot_movements(&boundary_moves)?;

            let lot_moves = vec![
                LotMovement {
                    movement_key: d.leg1_key.clone(),
                    lot_id: d.lot_id.clone(),
                    from_node: "QUARRY".to_string(),
                    to_node: "YARD".to_string(),
                    quanta: d.leg1_quanta,
                    crosses_boundary: BoundaryKind::InternalTransfer,
                    is_final_consumption: false,
                },
                LotMovement {
                    movement_key: d.leg2_key.clone(),
                    lot_id: d.lot_id.clone(),
                    from_node: "YARD".to_string(),
                    to_node: "CUSTOMER".to_string(),
                    quanta: d.leg2_quanta,
                    crosses_boundary: BoundaryKind::Outbound,
                    is_final_consumption: true,
                },
            ];
            let lot_res = rollup_lot_movements(&lot_moves)?;

            // Naive sum of both legs (20 != 10) must fail exact single-count conservation proof.
            let doubled_err = expect_refusal_err(
                "naive_doubled_leg_sum",
                if lot_res.naive_all_leg_sum != lot_res.final_consumption_quanta {
                    Err(TwinRefusal::proof_failed(format!(
                        "duplicated mass: naive leg sum {} != single-counted final consumption {}",
                        lot_res.naive_all_leg_sum, lot_res.final_consumption_quanta
                    )))
                } else {
                    Ok(())
                },
            )?;

            let disp = "SingleCountedFlowClosed";
            check_eq(
                "net_inward_quanta",
                &boundary_res.net_inward_quanta,
                &d.expected_net_inward_quanta,
            )?;
            check_eq(
                "final_consumption_quanta",
                &lot_res.final_consumption_quanta,
                &d.expected_final_consumption_quanta,
            )?;
            check_eq(
                "naive_doubled_leg_sum_quanta",
                &lot_res.naive_all_leg_sum,
                &d.expected_naive_doubled_leg_sum_quanta,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": doubled_err.exit_code,
                "final_consumption_quanta": lot_res.final_consumption_quanta.to_string(),
                "naive_doubled_leg_sum_quanta": lot_res.naive_all_leg_sum.to_string(),
                "net_inward_quanta": boundary_res.net_inward_quanta.to_string(),
                "refusal_code": doubled_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), doubled_err, val)
        }
        TwinCaseData::Suppression(d) => {
            let mut cell_vec = Vec::new();
            let mut cell_map = BTreeMap::new();
            for (cid, &v) in d.observed_cell_ids.iter().zip(d.observed_cells.iter()) {
                cell_vec.push((cid.clone(), CellValue::Observed(v)));
                cell_map.insert(cid.clone(), CellValue::Observed(v));
            }
            for scid in &d.suppressed_cell_ids {
                cell_vec.push((scid.clone(), CellValue::Suppressed(AbsenceKind::WithheldW)));
                cell_map.insert(scid.clone(), CellValue::Suppressed(AbsenceKind::WithheldW));
            }

            let coerce_err = expect_refusal_err(
                "coerce_w_cell_to_zero",
                evaluate_suppression_cells(&cell_vec, true),
            )?;

            // Single release with only 1 suppressed cell -> margin differencing reveals it (REF-252).
            let mut single_cov: BTreeSet<String> = d.observed_cell_ids.iter().cloned().collect();
            single_cov.insert(d.suppressed_cell_ids[0].clone());
            let single_rel = PublishedRelease {
                release_id: "rel:single-margin".to_string(),
                covered_cell_ids: single_cov,
                published_total: d.single_suppressed_release_total,
            };
            let single_diff_err = expect_refusal_err(
                "single_margin_differencing",
                check_joint_release_differencing(&cell_map, &[single_rel]),
            )?;

            // Co-suppressed release hiding >= 2 suppressed cells alone is safe.
            let all_cov: BTreeSet<String> = cell_map.keys().cloned().collect();
            let rel1 = PublishedRelease {
                release_id: "rel:joint-1".to_string(),
                covered_cell_ids: all_cov,
                published_total: d.joint_release_1_total,
            };
            let co_suppressed_safe =
                check_joint_release_differencing(&cell_map, std::slice::from_ref(&rel1)).is_ok();

            // Joint release differencing: adding rel2 covering observed + suppressed[1] isolates suppressed[0] (REF-252).
            let mut rel2_cov: BTreeSet<String> = d.observed_cell_ids.iter().cloned().collect();
            rel2_cov.insert(d.suppressed_cell_ids[1].clone());
            let rel2 = PublishedRelease {
                release_id: "rel:joint-2".to_string(),
                covered_cell_ids: rel2_cov,
                published_total: d.joint_release_2_total,
            };
            let joint_diff_err = expect_refusal_err(
                "joint_release_differencing",
                check_joint_release_differencing(&cell_map, &[rel1, rel2]),
            )?;

            let disp = "SuppressionAndDifferencingProtected";
            check_eq(
                "co_suppressed_release_safe",
                &co_suppressed_safe,
                &d.expected_co_suppressed_release_safe,
            )?;
            check_eq(
                "coerce_w_to_zero_code",
                &coerce_err.code,
                &d.expected_coerce_w_to_zero_code,
            )?;
            check_eq(
                "coerce_w_to_zero_exit",
                &coerce_err.exit_code,
                &d.expected_coerce_w_to_zero_exit,
            )?;
            check_eq(
                "single_margin_diff_code",
                &single_diff_err.code,
                &d.expected_single_margin_diff_code,
            )?;
            check_eq(
                "single_margin_diff_exit",
                &single_diff_err.exit_code,
                &d.expected_single_margin_diff_exit,
            )?;
            check_eq(
                "joint_release_diff_code",
                &joint_diff_err.code,
                &d.expected_joint_release_diff_code,
            )?;
            check_eq(
                "joint_release_diff_exit",
                &joint_diff_err.exit_code,
                &d.expected_joint_release_diff_exit,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "co_suppressed_release_safe": co_suppressed_safe,
                "coerce_w_to_zero_code": coerce_err.code,
                "coerce_w_to_zero_exit": coerce_err.exit_code,
                "cut": cut,
                "disposition": disp,
                "exit_code": joint_diff_err.exit_code,
                "joint_release_diff_code": joint_diff_err.code,
                "joint_release_diff_exit": joint_diff_err.exit_code,
                "refusal_code": joint_diff_err.code,
                "single_margin_diff_code": single_diff_err.code,
                "single_margin_diff_exit": single_diff_err.exit_code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), joint_diff_err, val)
        }
        TwinCaseData::CircularValidation(d) => {
            let target_ancestry: Vec<(String, LineageRole)> = d
                .target_estimator_inputs
                .iter()
                .map(|src| (src.clone(), LineageRole::EstimatorInput))
                .collect();
            let circ_err = expect_refusal_err(
                "circular_independent_structural_test",
                check_validation_ancestry(
                    &d.predictor_ancestors,
                    &target_ancestry,
                    ValidationClaimKind::IndependentStructuralTest,
                ),
            )?;
            let forecast_ok = check_validation_ancestry(
                &d.predictor_ancestors,
                &target_ancestry,
                ValidationClaimKind::ForecastOfPublishedSeries,
            )
            .is_ok();
            let recon_ok = check_validation_ancestry(
                &d.predictor_ancestors,
                &target_ancestry,
                ValidationClaimKind::ReconciliationDiagnostic,
            )
            .is_ok();
            let disp = "SharedAncestryDiagnosticOnly";
            check_eq(
                "independent_test_refused_code",
                &circ_err.code,
                &d.expected_independent_test_refused_code,
            )?;
            check_eq(
                "independent_test_refused_exit",
                &circ_err.exit_code,
                &d.expected_independent_test_refused_exit,
            )?;
            check_eq(
                "forecast_of_published_admitted",
                &forecast_ok,
                &d.expected_forecast_of_published_admitted,
            )?;
            check_eq(
                "reconciliation_diagnostic_admitted",
                &recon_ok,
                &d.expected_reconciliation_diagnostic_admitted,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": circ_err.exit_code,
                "forecast_of_published_admitted": forecast_ok,
                "reconciliation_diagnostic_admitted": recon_ok,
                "refusal_code": circ_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "target_series_id": d.target_series_id,
            });
            (disp.to_string(), circ_err, val)
        }
        TwinCaseData::MassConservation(d) => {
            let bal = NodePeriodBalance {
                node_id: "NODE-PA-01".to_string(),
                period: "2025".to_string(),
                product: "crushed_stone".to_string(),
                quantum_spec: MassQuantumSpecId(d.quantum_spec_id.clone()),
                opening: d.opening_quanta,
                saleable_created: d.saleable_created_quanta,
                accepted_receipts: d.accepted_receipts_quanta,
                closing: d.closing_quanta,
                outbound: d.outbound_quanta,
                local_use: d.local_use_quanta,
                recorded_loss: d.recorded_loss_quanta,
            };
            let residual = verify_node_balance(&bal)?;
            let closed = residual == 0;

            let mut broken_bal = bal.clone();
            broken_bal.closing += 1;
            let open_err =
                expect_refusal_err("open_node_balance", verify_node_balance(&broken_bal))?;

            let disc = evaluate_retained_rollup_discrepancy(
                d.pa_row_sum_source_tons,
                d.pa_printed_statewide_source_tons,
                d.potter_county_row_sum_source_tons,
                d.potter_county_printed_source_tons,
            );
            let disp = "ClosedQuantaWithRetainedDiscrepancy";
            check_eq(
                "balance_residual_quanta",
                &residual,
                &d.expected_balance_residual_quanta,
            )?;
            check_eq("balance_closed", &closed, &d.expected_balance_closed)?;
            check_eq(
                "pa_statewide_delta",
                &disc.statewide_delta,
                &d.expected_pa_statewide_delta,
            )?;
            check_eq(
                "potter_county_delta",
                &disc.county_delta,
                &d.expected_potter_county_delta,
            )?;
            check_eq(
                "delta_matches_potter_county",
                &disc.matches_county,
                &d.expected_delta_matches_potter_county,
            )?;
            check_eq(
                "discrepancy_plugged",
                &disc.plugged,
                &d.expected_discrepancy_plugged,
            )?;
            let val = serde_json::json!({
                "balance_closed": closed,
                "balance_residual_quanta": residual.to_string(),
                "case_id": fixture.case_id,
                "cut": cut,
                "delta_matches_potter_county": disc.matches_county,
                "discrepancy_plugged": disc.plugged,
                "disposition": disp,
                "exit_code": open_err.exit_code,
                "pa_statewide_delta_source_tons": disc.statewide_delta.to_string(),
                "potter_county_delta_source_tons": disc.county_delta.to_string(),
                "refusal_code": open_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), open_err, val)
        }
        TwinCaseData::OppositeDecisions(d) => {
            let eval = evaluate_twin_a1_rail_option(&d.req)?;
            // Reject point-rake foil (30,000 -> -3,000) and both posterior-only foils.
            let foil_err = expect_refusal_err(
                "point_rake_foil",
                reject_universal_decision_foil(&eval, &eval.v_mid_a),
            )?;
            let _ = expect_refusal_err(
                "posterior_90_foil",
                reject_universal_decision_foil(&eval, &eval.posterior_90_foil),
            )?;
            let _ = expect_refusal_err(
                "posterior_10_foil",
                reject_universal_decision_foil(&eval, &eval.posterior_10_foil),
            )?;

            check_eq("v_at_20k_usd", &eval.v_min_a, &d.expected_v_at_20k_usd)?;
            check_eq("v_at_30k_usd", &eval.v_mid_a, &d.expected_v_at_30k_usd)?;
            check_eq("v_at_40k_usd", &eval.v_max_a, &d.expected_v_at_40k_usd)?;
            check_eq(
                "bound_lower_usd",
                &eval.bound_lower,
                &d.expected_bound_lower_usd,
            )?;
            check_eq(
                "bound_upper_usd",
                &eval.bound_upper,
                &d.expected_bound_upper_usd,
            )?;
            check_eq("breakeven_st", &eval.breakeven_st, &d.expected_breakeven_st)?;
            check_eq(
                "grid_positive_count",
                &eval.grid_positive_count,
                &d.expected_grid_positive_count,
            )?;
            check_eq(
                "grid_tie_count",
                &eval.grid_tie_count,
                &d.expected_grid_tie_count,
            )?;
            check_eq(
                "grid_negative_count",
                &eval.grid_negative_count,
                &d.expected_grid_negative_count,
            )?;
            check_eq(
                "posterior_90_foil_usd",
                &eval.posterior_90_foil,
                &d.expected_posterior_90_foil_usd,
            )?;
            check_eq(
                "posterior_10_foil_usd",
                &eval.posterior_10_foil,
                &d.expected_posterior_10_foil_usd,
            )?;
            check_eq(
                "mut_lb_31k_usd",
                &eval.mut_lb_usd,
                &d.expected_mut_lb_31k_usd,
            )?;
            check_eq(
                "mut_lb_disposition",
                &eval.mut_lb_disposition,
                &BoundDisposition::CertifiedSign,
            )?;
            check_eq(
                "mut_31k_7k_committed_usd",
                &eval.mut_committed_usd,
                &d.expected_mut_31k_7k_committed_usd,
            )?;
            check_eq(
                "mut_ub_25k_sufficient_yard_usd",
                &eval.mut_ub_sufficient_usd,
                &d.expected_mut_ub_25k_sufficient_yard_usd,
            )?;
            check_eq(
                "mut_ub_disposition",
                &eval.mut_ub_sufficient_disposition,
                &BoundDisposition::CertifiedSign,
            )?;
            check_eq(
                "mut_ub_25k_5k_yard_usd",
                &eval.mut_ub_capped_yard_usd,
                &d.expected_mut_ub_25k_5k_yard_usd,
            )?;

            let disp = eval.disposition.as_str();
            let val = serde_json::json!({
                "bound_lower_usd": eval.bound_lower.to_canonical_json(),
                "bound_upper_usd": eval.bound_upper.to_canonical_json(),
                "breakeven_st": eval.breakeven_st.to_canonical_json(),
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": foil_err.exit_code,
                "grid_negative_count": eval.grid_negative_count,
                "grid_positive_count": eval.grid_positive_count,
                "grid_tie_count": eval.grid_tie_count,
                "mut_31k_7k_committed_usd": eval.mut_committed_usd.to_canonical_json(),
                "mut_lb_31k_usd": eval.mut_lb_usd.to_canonical_json(),
                "mut_lb_disposition": eval.mut_lb_disposition.as_str(),
                "mut_ub_25k_5k_yard_usd": eval.mut_ub_capped_yard_usd.to_canonical_json(),
                "mut_ub_25k_sufficient_yard_usd": eval.mut_ub_sufficient_usd.to_canonical_json(),
                "mut_ub_disposition": eval.mut_ub_sufficient_disposition.as_str(),
                "posterior_10_foil_usd": eval.posterior_10_foil.to_canonical_json(),
                "posterior_90_foil_usd": eval.posterior_90_foil.to_canonical_json(),
                "refusal_code": foil_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "v_at_20k_usd": eval.v_min_a.to_canonical_json(),
                "v_at_30k_usd": eval.v_mid_a.to_canonical_json(),
                "v_at_40k_usd": eval.v_max_a.to_canonical_json(),
            });
            (disp.to_string(), foil_err, val)
        }
        TwinCaseData::SoldUseVsExtraction(d) => {
            let bal = NodePeriodBalance {
                node_id: "SITE-STOCK-SERVICE".to_string(),
                period: "2026Q2".to_string(),
                product: "crushed_stone".to_string(),
                quantum_spec: MassQuantumSpecId("mqs:short_ton_1_integer".to_string()),
                opening: d.opening_st,
                saleable_created: d.gross_extraction_st,
                accepted_receipts: d.receipts_st,
                closing: d.closing_st,
                outbound: d.outbound_st,
                local_use: d.sold_or_used_st,
                recorded_loss: d.loss_st,
            };
            let residual = verify_node_balance(&bal)?;
            let join_err = expect_refusal_err(
                "join_sold_or_used_with_gross_extraction",
                join_operator_observations(d.sold_operator, d.extraction_operator),
            )?;
            let disp = "OperatorsKeptDistinct";
            check_eq(
                "balance_residual_st",
                &residual,
                &d.expected_balance_residual_st,
            )?;
            check_eq(
                "sold_or_used_st",
                &d.sold_or_used_st,
                &d.expected_sold_or_used_st,
            )?;
            check_eq(
                "gross_extraction_st",
                &d.gross_extraction_st,
                &d.expected_gross_extraction_st,
            )?;
            let val = serde_json::json!({
                "balance_residual_st": residual.to_string(),
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": join_err.exit_code,
                "gross_extraction_st": d.gross_extraction_st.to_string(),
                "refusal_code": join_err.code,
                "sold_or_used_st": d.sold_or_used_st.to_string(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), join_err, val)
        }
        TwinCaseData::DispatchInformationCut(d) => {
            let eval = evaluate_twin_a3_dispatch_cut(&d.req)?;
            let leak_err = expect_refusal_err(
                "post_cut_outage_comparator",
                check_dispatch_information_cut(d.req.dispatch_cut_time, d.req.outage_reveal_time),
            )?;
            let detached = leak_err.code == FQUARRY_REF_451;
            let disp = "ObservableCommitmentsEnforced";
            check_eq(
                "clairvoyant_foil_usd",
                &eval.clairvoyant_foil,
                &d.expected_clairvoyant_foil_usd,
            )?;
            check_eq(
                "fixed_worst_case_usd",
                &eval.fixed_worst_case,
                &d.expected_fixed_worst_case_usd,
            )?;
            check_eq(
                "randomized_minimax_usd",
                &eval.randomized_minimax,
                &d.expected_randomized_minimax_usd,
            )?;
            check_eq(
                "guaranteed_cost_usd",
                &d.req.guaranteed_lane_cost,
                &d.expected_guaranteed_cost_usd,
            )?;
            check_eq(
                "advantage_vs_randomized_usd",
                &eval.advantage_vs_randomized,
                &d.expected_advantage_vs_randomized_usd,
            )?;
            check_eq(
                "advantage_vs_fixed_usd",
                &eval.advantage_vs_fixed,
                &d.expected_advantage_vs_fixed_usd,
            )?;
            check_eq(
                "kill_twin_1_detached_on_leak",
                &detached,
                &d.expected_kill_twin_1_detached_on_leak,
            )?;
            let val = serde_json::json!({
                "advantage_vs_fixed_usd": eval.advantage_vs_fixed.to_canonical_json(),
                "advantage_vs_randomized_usd": eval.advantage_vs_randomized.to_canonical_json(),
                "case_id": fixture.case_id,
                "clairvoyant_foil_usd": eval.clairvoyant_foil.to_canonical_json(),
                "cut": cut,
                "disposition": disp,
                "exit_code": leak_err.exit_code,
                "fixed_worst_case_usd": eval.fixed_worst_case.to_canonical_json(),
                "guaranteed_cost_usd": d.req.guaranteed_lane_cost.to_canonical_json(),
                "kill_twin_1_detached_on_leak": detached,
                "randomized_minimax_usd": eval.randomized_minimax.to_canonical_json(),
                "refusal_code": leak_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), leak_err, val)
        }
        TwinCaseData::IssuerPropertySupport(d) => {
            let issuer = TypedElementId::new(IdNamespace::EntityId, &d.issuer_id);
            let disclosed_site = TypedElementId::new(IdNamespace::SiteId, &d.disclosed_site_id);
            let measured_dig = blake3_wire_digest(
                format!(
                    "measured:{}:{}",
                    d.disclosed_site_id,
                    d.measured_obs_st.to_canonical_json()
                )
                .as_bytes(),
            );
            let mut sites = vec![SiteInferenceState {
                site_id: disclosed_site.clone(),
                coverage_count: 1,
                interval: QuantityRange {
                    lower: d.measured_obs_st.clone(),
                    upper: d.measured_obs_st.clone(),
                    unit: TwinMassUnit::ShortTon,
                },
                measured_obs_value: Some(d.measured_obs_st.clone()),
                measured_obs_digest: Some(measured_dig.clone()),
                issuer_disclosures: Vec::new(),
            }];
            for (i, site_id) in d.undisclosed_site_ids.iter().enumerate() {
                sites.push(SiteInferenceState {
                    site_id: TypedElementId::new(IdNamespace::SiteId, site_id),
                    coverage_count: 0,
                    interval: QuantityRange {
                        lower: d.undisclosed_lowers_st[i].clone(),
                        upper: d.undisclosed_uppers_st[i].clone(),
                        unit: TwinMassUnit::ShortTon,
                    },
                    measured_obs_value: None,
                    measured_obs_digest: None,
                    issuer_disclosures: Vec::new(),
                });
            }
            let undisc_before = sites_state_digest(&sites[1..])?;
            let selection = IssuerDisclosureSelection {
                id: d.selection_id.clone(),
                issuer: issuer.clone(),
                filing: d.filing_id.clone(),
                period: TimeInterval::new(d.period_start, d.period_end)?,
                scope: PropertySelectionScope::MaterialSubset {
                    properties: vec![disclosed_site.clone()],
                },
                summary_tables: Vec::new(),
            };
            let disclosure = IssuerPropertyDisclosure {
                issuer,
                property: disclosed_site,
                filing: d.filing_id.clone(),
                kind: PropertyDisclosureKind::Item1304PropertyTable,
                period: TimeInterval::new(d.period_start, d.period_end)?,
                operator: ObservationOperator::IssuerPropertyProduction,
                basis: "item_1304_property_table".to_string(),
                reported_production: Some(QuantityRange {
                    lower: d.disclosed_reported_prod_st.clone(),
                    upper: d.disclosed_reported_prod_st.clone(),
                    unit: TwinMassUnit::ShortTon,
                }),
                reported_reserves_resources: None,
                selection: d.selection_id.clone(),
                verification: VerificationStatus::UnverifiedIssuerClaim,
            };
            let out = apply_item_1304_disclosure(&sites, &selection, &disclosure)?;
            let undisc_after = sites_state_digest(&out.updated_sites[1..])?;
            let undisc_unchanged = undisc_before == undisc_after;
            let meas_unchanged =
                out.updated_sites[0].measured_obs_digest.as_ref() == Some(&measured_dig);
            let disc = out
                .explicit_discrepancy
                .ok_or_else(|| TwinRefusal::proof_failed("expected explicit discrepancy"))?;

            // Undisclosed sibling site cannot be certified from the disclosure (REF-450).
            let undisc_id = TypedElementId::new(IdNamespace::SiteId, &d.undisclosed_site_ids[0]);
            let undisc_err = expect_refusal_err(
                "certify_undisclosed_site",
                request_site_certified_from_disclosure(&selection, &undisc_id),
            )?;

            let disp = "PropertySupportScopedOnly";
            check_eq(
                "undisclosed_digest_unchanged",
                &undisc_unchanged,
                &d.expected_undisclosed_digest_unchanged,
            )?;
            check_eq(
                "measured_obs_digest_unchanged",
                &meas_unchanged,
                &d.expected_measured_obs_digest_unchanged,
            )?;
            check_eq("discrepancy_st", &disc, &d.expected_discrepancy_st)?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "discrepancy_st": disc.to_canonical_json(),
                "disposition": disp,
                "exit_code": undisc_err.exit_code,
                "measured_obs_digest_unchanged": meas_unchanged,
                "refusal_code": undisc_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "undisclosed_digest_unchanged": undisc_unchanged,
            });
            (disp.to_string(), undisc_err, val)
        }
        TwinCaseData::IssuerWithheldProperty(d) => {
            let issuer = TypedElementId::new(IdNamespace::EntityId, &d.issuer_id);
            let disc_site = TypedElementId::new(IdNamespace::SiteId, &d.disclosed_site_id);
            let withheld_site = TypedElementId::new(IdNamespace::SiteId, &d.withheld_site_id);
            let sites = vec![
                SiteInferenceState {
                    site_id: disc_site.clone(),
                    coverage_count: 1,
                    interval: QuantityRange {
                        lower: d.disclosed_prod_st.clone(),
                        upper: d.disclosed_prod_st.clone(),
                        unit: TwinMassUnit::ShortTon,
                    },
                    measured_obs_value: None,
                    measured_obs_digest: None,
                    issuer_disclosures: Vec::new(),
                },
                SiteInferenceState {
                    site_id: withheld_site.clone(),
                    coverage_count: 0,
                    interval: QuantityRange {
                        lower: d.withheld_prior_lower_st.clone(),
                        upper: d.withheld_prior_upper_st.clone(),
                        unit: TwinMassUnit::ShortTon,
                    },
                    measured_obs_value: None,
                    measured_obs_digest: None,
                    issuer_disclosures: Vec::new(),
                },
            ];
            let before_withheld = sites[1].canonical_digest()?;
            let selection = IssuerDisclosureSelection {
                id: d.selection_id.clone(),
                issuer: issuer.clone(),
                filing: d.filing_id.clone(),
                period: TimeInterval::new(d.period_start, d.period_end)?,
                scope: PropertySelectionScope::MaterialSubset {
                    properties: vec![disc_site.clone()],
                },
                summary_tables: Vec::new(),
            };
            let disclosure = IssuerPropertyDisclosure {
                issuer,
                property: disc_site,
                filing: d.filing_id.clone(),
                kind: PropertyDisclosureKind::Item1304PropertyTable,
                period: TimeInterval::new(d.period_start, d.period_end)?,
                operator: ObservationOperator::IssuerPropertyProduction,
                basis: "material_subset_selection".to_string(),
                reported_production: Some(QuantityRange {
                    lower: d.disclosed_prod_st.clone(),
                    upper: d.disclosed_prod_st.clone(),
                    unit: TwinMassUnit::ShortTon,
                }),
                reported_reserves_resources: None,
                selection: d.selection_id.clone(),
                verification: VerificationStatus::UnverifiedIssuerClaim,
            };
            let out = apply_item_1304_disclosure(&sites, &selection, &disclosure)?;
            let after_withheld = out.updated_sites[1].canonical_digest()?;
            let unchanged = before_withheld == after_withheld;
            let width = out.updated_sites[1]
                .interval
                .upper
                .sub(&out.updated_sites[1].interval.lower)?;
            let cert_err = expect_refusal_err(
                "certify_withheld_site",
                request_site_certified_from_disclosure(&selection, &withheld_site),
            )?;
            let disp = "WithheldSiteIntervalPreserved";
            check_eq(
                "withheld_interval_unchanged",
                &unchanged,
                &d.expected_withheld_interval_unchanged,
            )?;
            check_eq(
                "withheld_lower_st",
                &out.updated_sites[1].interval.lower,
                &d.expected_withheld_lower_st,
            )?;
            check_eq(
                "withheld_upper_st",
                &out.updated_sites[1].interval.upper,
                &d.expected_withheld_upper_st,
            )?;
            check_eq("withheld_width_st", &width, &d.expected_withheld_width_st)?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": cert_err.exit_code,
                "refusal_code": cert_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "withheld_interval_unchanged": unchanged,
                "withheld_lower_st": out.updated_sites[1].interval.lower.to_canonical_json(),
                "withheld_upper_st": out.updated_sites[1].interval.upper.to_canonical_json(),
                "withheld_width_st": width.to_canonical_json(),
            });
            (disp.to_string(), cert_err, val)
        }
        TwinCaseData::IssuerNoneIndividuallyMaterial(d) => {
            let issuer = TypedElementId::new(IdNamespace::EntityId, &d.issuer_id);
            let mut sites = Vec::with_capacity(d.site_ids.len());
            for (i, site_id) in d.site_ids.iter().enumerate() {
                sites.push(SiteInferenceState {
                    site_id: TypedElementId::new(IdNamespace::SiteId, site_id),
                    coverage_count: 0,
                    interval: QuantityRange {
                        lower: d.site_lowers_st[i].clone(),
                        upper: d.site_uppers_st[i].clone(),
                        unit: TwinMassUnit::ShortTon,
                    },
                    measured_obs_value: None,
                    measured_obs_digest: None,
                    issuer_disclosures: Vec::new(),
                });
            }
            let before_dig = sites_state_digest(&sites)?;
            let selection = IssuerDisclosureSelection {
                id: d.selection_id.clone(),
                issuer,
                filing: d.filing_id.clone(),
                period: TimeInterval::new(d.period_start, d.period_end)?,
                scope: PropertySelectionScope::NoneIndividuallyMaterial {
                    statement_locator: d.statement_locator.clone(),
                },
                summary_tables: vec![d.division_id.clone()],
            };
            let out = apply_none_individually_material_filing(
                &sites,
                &selection,
                &d.division_id,
                &d.division_summary_reserves_st,
            )?;
            let unchanged = before_dig == out.sites_after_digest;
            let stored_unavail = out.selection_absence == AbsenceKind::Unavailable;
            let site_err = expect_refusal_err(
                "site_request_from_none_individually_material",
                request_site_certified_from_disclosure(&selection, &sites[0].site_id),
            )?;
            let disp = "DivisionSupportTypedSelectionAbsence";
            check_eq(
                "summary_class",
                &out.summary_class.as_str().to_string(),
                &d.expected_summary_class,
            )?;
            check_eq(
                "selection_absence_kind",
                &out.selection_absence.as_str().to_string(),
                &d.expected_selection_absence_kind,
            )?;
            check_eq(
                "stored_as_unavailable",
                &stored_unavail,
                &d.expected_stored_as_unavailable,
            )?;
            check_eq(
                "sites_digest_unchanged",
                &unchanged,
                &d.expected_sites_digest_unchanged,
            )?;
            check_eq(
                "narrowed_site_count",
                &out.narrowed_site_count,
                &d.expected_narrowed_site_count,
            )?;
            let val = serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": site_err.exit_code,
                "narrowed_site_count": out.narrowed_site_count,
                "refusal_code": site_err.code,
                "selection_absence_kind": out.selection_absence.as_str(),
                "sites_digest_unchanged": unchanged,
                "step_id": fixture.step_id,
                "stored_as_unavailable": stored_unavail,
                "summary_class": out.summary_class.as_str(),
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), site_err, val)
        }
        TwinCaseData::IssuerProductionNotCapacity(d) => {
            let disclosure = IssuerPropertyDisclosure {
                issuer: TypedElementId::new(IdNamespace::EntityId, &d.issuer_id),
                property: TypedElementId::new(IdNamespace::SiteId, &d.property_id),
                filing: d.filing_id.clone(),
                kind: PropertyDisclosureKind::TechnicalReportSummary,
                period: TimeInterval::new(d.period_start, d.period_end)?,
                operator: d.source_operator,
                basis: "issuer_reported_annual_production".to_string(),
                reported_production: Some(QuantityRange {
                    lower: d.reported_production_st.clone(),
                    upper: d.reported_production_st.clone(),
                    unit: TwinMassUnit::ShortTon,
                }),
                reported_reserves_resources: None,
                selection: "sel:p4".to_string(),
                verification: VerificationStatus::QualifiedPersonSigned,
            };
            let mut refused_count = 0usize;
            let mut last_err: Option<TwinRefusal> = None;
            for &cap_op in &d.disallowed_capacity_operators {
                let err = expect_refusal_err(
                    "issuer_production_to_capacity_join",
                    check_disclosure_production_vs_capacity(&disclosure, cap_op),
                )?;
                refused_count += 1;
                last_err = Some(err);
            }
            let cap_err = last_err.ok_or_else(|| {
                TwinRefusal::proof_failed("no disallowed capacity operators given")
            })?;
            let disp = "ProductionOperatorDistinctFromCapacity";
            check_eq(
                "capacity_operators_refused_count",
                &refused_count,
                &d.expected_capacity_operators_refused_count,
            )?;
            let val = serde_json::json!({
                "capacity_operators_refused_count": refused_count,
                "case_id": fixture.case_id,
                "cut": cut,
                "disposition": disp,
                "exit_code": cap_err.exit_code,
                "refusal_code": cap_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), cap_err, val)
        }
        TwinCaseData::IssuerReservesStayClaims(d) => {
            let table = DisclosedReserveResourceTable {
                as_of: d.as_of_date,
                point_of_reference: d.point_of_reference.clone(),
                price_basis: vec![ReservePriceBasisMirror {
                    fiscal_year_end: "2025-12-31".to_string(),
                    price_usd_per_st: d.price_basis_usd_per_st.clone(),
                    freight_basis: d.price_freight_basis.clone(),
                }],
                rows: vec![
                    (
                        SkMaterialClass::Proven,
                        QuantityRange {
                            lower: d.proven_st.clone(),
                            upper: d.proven_st.clone(),
                            unit: TwinMassUnit::ShortTon,
                        },
                    ),
                    (
                        SkMaterialClass::Probable,
                        QuantityRange {
                            lower: d.probable_st.clone(),
                            upper: d.probable_st.clone(),
                            unit: TwinMassUnit::ShortTon,
                        },
                    ),
                    (
                        SkMaterialClass::Measured,
                        QuantityRange {
                            lower: d.measured_resource_st.clone(),
                            upper: d.measured_resource_st.clone(),
                            unit: TwinMassUnit::ShortTon,
                        },
                    ),
                ],
                royalty_portion_only: d.royalty_portion_only,
                technical_report_summary: Some(d.filing_id.clone()),
            };
            let mut reserves_total = BigRat::zero();
            let mut resources_total = BigRat::zero();
            for (cls, qr) in &table.rows {
                match cls {
                    SkMaterialClass::Proven | SkMaterialClass::Probable => {
                        reserves_total = reserves_total.add(&qr.lower)?;
                    }
                    SkMaterialClass::Measured
                    | SkMaterialClass::Indicated
                    | SkMaterialClass::Inferred => {
                        resources_total = resources_total.add(&qr.lower)?;
                    }
                }
            }
            let snap = ReserveBridgeSnapshotMirror::new(
                &d.bridge_snapshot_id,
                d.bridge_opening_bank_st.clone(),
            )?;
            let before_snap_dig = snap.digest.clone();
            let write_err = expect_refusal_err(
                "write_disclosed_reserves_to_s14_bridge",
                attempt_reserve_disclosure_write_to_bridge(&snap, &table),
            )?;
            let unchanged = snap.digest == before_snap_dig;
            let disp = "IssuerClaimNeverWritesReserveBridge";
            check_eq(
                "disclosed_reserves_total_st",
                &reserves_total,
                &d.expected_disclosed_reserves_total_st,
            )?;
            check_eq(
                "disclosed_exclusive_resources_st",
                &resources_total,
                &d.expected_disclosed_exclusive_resources_st,
            )?;
            check_eq(
                "bridge_snapshot_digest_unchanged",
                &unchanged,
                &d.expected_bridge_snapshot_digest_unchanged,
            )?;
            let val = serde_json::json!({
                "bridge_snapshot_digest_unchanged": unchanged,
                "case_id": fixture.case_id,
                "cut": cut,
                "disclosed_exclusive_resources_st": resources_total.to_canonical_json(),
                "disclosed_reserves_total_st": reserves_total.to_canonical_json(),
                "disposition": disp,
                "exit_code": write_err.exit_code,
                "refusal_code": write_err.code,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            });
            (disp.to_string(), write_err, val)
        }
    };

    check_eq(
        "expected_disposition",
        &computed_disposition,
        &fixture.expected_disposition,
    )?;
    check_eq(
        "expected_refusal_code",
        &computed_refusal.code,
        &fixture.expected_refusal_code,
    )?;
    check_eq(
        "expected_exit_code",
        &computed_refusal.exit_code,
        &fixture.expected_exit_code,
    )?;

    let jcs = to_jcs_bytes(&payload_value, VERIFY_BUDGET)
        .map_err(|e| TwinRefusal::proof_failed(format!("case JCS encoding error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| TwinRefusal::proof_failed(format!("UTF-8 JCS error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(TwinCaseResult {
        case_id: fixture.case_id.clone(),
        step_id: fixture.step_id.clone(),
        case_kind: fixture.case_kind.as_str().to_string(),
        cut: cut.to_string(),
        synthetic: fixture.synthetic,
        fixture_digest: fixture.fixture_digest.clone(),
        computed_disposition,
        computed_refusal_code: computed_refusal.code,
        computed_exit_code: computed_refusal.exit_code,
        canonical_payload,
        output_digest,
    })
}

/// Execute one of the registered fixture-level mutation controls (`mut-01`, `mut-02`), asserting
/// that the oracle rejects the tampered fixture with `FQUARRY-REF-439` (exit 8).
pub fn run_mutated_control(
    roster: &[TwinFixture],
    control_id: &str,
    cut: &str,
) -> Result<TwinMutatedControlResult, TwinRefusal> {
    let (parent, mutation, actual_err) = match control_id {
        "mut-01-a1-breakeven-30000" => {
            let parent = roster
                .iter()
                .find(|f| f.case_kind == TwinCaseKind::OppositeDecisions)
                .ok_or_else(|| TwinRefusal::proof_failed("missing TWIN-A1 fixture in roster"))?;
            let mut mutated = parent.clone();
            if let TwinCaseData::OppositeDecisions(ref mut d) = mutated.data {
                d.expected_breakeven_st = BigRat::from_int(30_000);
            }
            let err = expect_refusal_err("mut-01-a1-breakeven-30000", run_case(&mutated, cut))?;
            (parent, "alter_a1_expected_breakeven_to_30000", err)
        }
        "mut-02-b09-doubled-leg-stale-expectation" => {
            let parent = roster
                .iter()
                .find(|f| f.case_kind == TwinCaseKind::DuplicateFlow)
                .ok_or_else(|| TwinRefusal::proof_failed("missing TWIN-B09 fixture in roster"))?;
            let mut mutated = parent.clone();
            if let TwinCaseData::DuplicateFlow(ref mut d) = mutated.data {
                d.leg2_quanta *= 2;
            }
            let err = expect_refusal_err(
                "mut-02-b09-doubled-leg-stale-expectation",
                run_case(&mutated, cut),
            )?;
            (parent, "double_b09_leg2_under_stale_expectation", err)
        }
        other => {
            return Err(TwinRefusal::proof_failed(format!(
                "unknown GATE-TWIN-01 mutated control `{other}`"
            )));
        }
    };

    check_eq(
        "mutated_control_refusal_code",
        &actual_err.code,
        &FQUARRY_REF_439.to_string(),
    )?;
    check_eq(
        "mutated_control_exit_code",
        &actual_err.exit_code,
        &FQUARRY_REF_439_EXIT,
    )?;

    let payload_val = serde_json::json!({
        "control_id": control_id,
        "cut": cut,
        "exit_code": actual_err.exit_code,
        "mutation": mutation,
        "parent_case_id": parent.case_id,
        "parent_step_id": parent.step_id,
        "refusal_code": actual_err.code,
    });
    let jcs = to_jcs_bytes(&payload_val, VERIFY_BUDGET)
        .map_err(|e| TwinRefusal::proof_failed(format!("mutated control JCS error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| TwinRefusal::proof_failed(format!("mutated control UTF-8 error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(TwinMutatedControlResult {
        control_id: control_id.to_string(),
        parent_case_id: parent.case_id.clone(),
        parent_step_id: parent.step_id.clone(),
        mutation: mutation.to_string(),
        cut: cut.to_string(),
        refusal_code: actual_err.code,
        exit_code: actual_err.exit_code,
        fixture_digest: parent.fixture_digest.clone(),
        canonical_payload,
        output_digest,
    })
}

/// Pinned inputs for `GATE-TWIN-01` M0 (20 frozen TOML fixtures in §28.8 order).
pub fn gate_twin_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_TWIN_01_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: format!("fixture:{step_id}"),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Canonical digest over the registered mutated controls bound into
/// `OperatingCharacteristic::Deterministic.mutated_controls`.
pub fn gate_twin_01_mutated_controls_digest() -> WireDigest {
    let jcs = to_jcs_bytes(&GATE_TWIN_01_MUTATED_CONTROL_IDS, VERIFY_BUDGET)
        .expect("static mutated control roster JCS encoding never fails");
    blake3_wire_digest(&jcs)
}

/// Read-only deterministic rerun of `RegisteredEntryPoint::BuiltinGateTwin01V1`.
///
/// Verifies all 20 pinned fixture digests, replays all 20 frozen cases (`TWIN-B01..B12`,
/// `TWIN-A1..A3`, `TWIN-P1..P5`) and both fixture-level mutated controls (`mut-01`, `mut-02`) from
/// scratch, and returns 22 canonical `OutputDigest`s.
pub fn rerun_gate_twin_01_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_string(),
                });
            }
        }
    }
    if mode != Some("deterministic") {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {}", mode.unwrap_or("<missing>")),
        });
    }
    let cut_val = cut.ok_or_else(|| VerifyFailure::DisallowedArgument {
        arg: "--cut <missing>".to_string(),
    })?;

    for &(step_id, raw) in &PINNED_GATE_TWIN_01_FIXTURES {
        let expected_name = format!("fixture:{step_id}");
        let expected_digest = blake3_wire_digest(raw.as_bytes());
        let matched = inputs
            .iter()
            .any(|inp| inp.name == expected_name && inp.digest == expected_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: expected_name,
                detail: "bundle pinned inputs missing or mismatched expected GATE-TWIN-01 fixture digest"
                    .to_string(),
            });
        }
    }

    let roster = load_pinned_roster().map_err(|err| VerifyFailure::RerunExecutionFailed {
        detail: err.to_string(),
    })?;

    let mut outputs =
        Vec::with_capacity(GATE_TWIN_01_STEP_IDS.len() + GATE_TWIN_01_MUTATED_CONTROL_IDS.len());
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|err| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {err}", fix.step_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &control_id in &GATE_TWIN_01_MUTATED_CONTROL_IDS {
        let res = run_mutated_control(&roster, control_id, cut_val).map_err(|err| {
            VerifyFailure::RerunExecutionFailed {
                detail: format!("mutated control `{control_id}` failed: {err}"),
            }
        })?;
        outputs.push(OutputDigest {
            name: res.control_id,
            digest: res.output_digest,
        });
    }

    Ok(outputs)
}
