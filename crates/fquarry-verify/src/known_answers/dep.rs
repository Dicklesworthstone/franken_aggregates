//! GATE-DEP-01 M0 known-answer battery (`DEP-01..06` + 13 negative controls).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier oracle (WP-10 / BD-021.03 / `fq-bm6`,
//! plan §14.4–§14.8, ADR-DEP-02, ADJ-E1-11, ADJ-E1-12, ADJ-X2-3, KA-AGG-07, KA-AGG-21,
//! G-HALL-4-AGG, G-DEP-2, INV-DEP-1, INV-DEP-3). Keeps `fquarry-verify`'s TCB free of
//! `fquarry-core` and external TOML parsers (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Types defined here (`BridgeFormula`, `ReserveLayer`, `ReserveMassBasis`, `ReserveRevisionCause`,
//! `RoyaltyBearingFlowBasis`, `ReserveLayerEntry`, `CustodyMass`, `ReservePriceBasis`,
//! `JointReserveProjection`, etc.) are verifier-local mirrors of §14.4 only; production deposit
//! types live in M1 `fquarry-plant::deposit` (BD-030 / BD-030.01).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::gcd_u128;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

/// Canonical gate identifier for M0 deposit known answers (§14.8, §45.3).
pub const GATE_DEP_01_ID: &str = "GATE-DEP-01";
/// Canonical step-roster identifier for `GATE-DEP-01`.
pub const GATE_DEP_01_ROSTER_ID: &str = "gate-dep-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-DEP-01`.
pub const GATE_DEP_01_CUT: &str = "m0-gate-dep-01-cut-001";
/// Fixture schema version string.
pub const DEP_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_dep_01.fixture.v1";

/// Exact short tons per million short tons (Mst).
pub const SHORT_TONS_PER_MST: u128 = 1_000_000;
/// Exact pounds per U.S. short ton.
pub const LB_PER_SHORT_TON: u128 = 2_000;

/// App. I.3 / `registries/refusals.toml` refusal codes and exits used by `GATE-DEP-01`.
/// Note: `FQUARRY-REF-802` (selective block claim without a block model, exit 4) is M1-only
/// (BD-030.01) and intentionally NOT frozen by M0 `GATE-DEP-01` (`fq-bm6`).
pub const FQUARRY_REF_110: &str = "FQUARRY-REF-110";
pub const FQUARRY_REF_110_EXIT: u8 = 3;
pub const FQUARRY_REF_111: &str = "FQUARRY-REF-111";
pub const FQUARRY_REF_111_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_801: &str = "FQUARRY-REF-801";
pub const FQUARRY_REF_801_EXIT: u8 = 3;
pub const FQUARRY_REF_803: &str = "FQUARRY-REF-803";
pub const FQUARRY_REF_803_EXIT: u8 = 4;
pub const FQUARRY_REF_804: &str = "FQUARRY-REF-804";
pub const FQUARRY_REF_804_EXIT: u8 = 3;

/// Registered refusal-code/exit pairs verified against `registries/refusals.toml`.
pub const REGISTERED_DEP_REFUSALS: [(&str, u8); 6] = [
    (FQUARRY_REF_110, FQUARRY_REF_110_EXIT),
    (FQUARRY_REF_111, FQUARRY_REF_111_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_801, FQUARRY_REF_801_EXIT),
    (FQUARRY_REF_803, FQUARRY_REF_803_EXIT),
    (FQUARRY_REF_804, FQUARRY_REF_804_EXIT),
];

/// Exact 6-case step IDs in canonical roster order.
pub const GATE_DEP_01_STEP_IDS: [&str; 6] = [
    "dep-01-legacy-scenario",
    "dep-02-ka-agg-21",
    "dep-03-royalty-basis",
    "dep-04-layer-projection",
    "dep-05-ka-agg-07",
    "dep-06-ghall4-and-rights",
];

/// Exact 6-case identifiers in canonical roster order.
pub const GATE_DEP_01_CASE_IDS: [&str; 6] =
    ["DEP-01", "DEP-02", "DEP-03", "DEP-04", "DEP-05", "DEP-06"];

/// Exact 13 negative-control step IDs in canonical roster order.
pub const GATE_DEP_01_NEGATIVE_CONTROL_IDS: [&str; 13] = [
    "neg-01-missing-formula",
    "neg-02-reapplied-mask",
    "neg-03-mixed-layer-basis",
    "neg-04-royalty-37pct-reserve-share",
    "neg-05-ghall4-missing-price-basis",
    "neg-06-ghall4-missing-spec-basis",
    "neg-07-ghall4-missing-tenure-split",
    "neg-08-ghall4-missing-materiality-10pct",
    "neg-09-ghall4-reserve-disclosure-claim-true",
    "neg-10-setback-crossing",
    "neg-11-expired-lease",
    "neg-12-missing-joint-schedule",
    "neg-13-mismatched-joint-schedule",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateDep01V1`.
pub const PINNED_GATE_DEP_01_FIXTURES: [(&str, &str); 6] = [
    (
        "dep-01-legacy-scenario",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-01-legacy-scenario.toml"),
    ),
    (
        "dep-02-ka-agg-21",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-02-ka-agg-21.toml"),
    ),
    (
        "dep-03-royalty-basis",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-03-royalty-basis.toml"),
    ),
    (
        "dep-04-layer-projection",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-04-layer-projection.toml"),
    ),
    (
        "dep-05-ka-agg-07",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-05-ka-agg-07.toml"),
    ),
    (
        "dep-06-ghall4-and-rights",
        include_str!("../../fixtures/known_answers/gate-dep-01/dep-06-ghall4-and-rights.toml"),
    ),
];

/// Typed refusal produced by deposit bridge, royalty, guard, rights, or battery checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl DepRefusal {
    pub fn bridge_invalid(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_110.to_string(),
            exit_code: FQUARRY_REF_110_EXIT,
            detail: detail.into(),
        }
    }

    pub fn ghall4_missing(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_111.to_string(),
            exit_code: FQUARRY_REF_111_EXIT,
            detail: detail.into(),
        }
    }

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_439.to_string(),
            exit_code: FQUARRY_REF_439_EXIT,
            detail: detail.into(),
        }
    }

    pub fn rights_or_setback(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_801.to_string(),
            exit_code: FQUARRY_REF_801_EXIT,
            detail: detail.into(),
        }
    }

    pub fn joint_schedule(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_803.to_string(),
            exit_code: FQUARRY_REF_803_EXIT,
            detail: detail.into(),
        }
    }

    pub fn royalty_basis(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_804.to_string(),
            exit_code: FQUARRY_REF_804_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for DepRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for DepRefusal {}

// ============================================================================
// Arbitrary-precision std-only exact integer & rational arithmetic (zero float)
// ============================================================================

/// Exact unsigned arbitrary-precision integer (little-endian base-2^32 limbs).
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
            limbs.push((v & 0xFFFF_FFFF) as u32);
            v >>= 32;
        }
        Self { limbs }
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|limb| (limb & 1) == 1)
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn to_u128(&self) -> Option<u128> {
        if self.limbs.len() > 4 {
            return None;
        }
        let mut acc = 0u128;
        for (idx, &limb) in self.limbs.iter().enumerate() {
            acc |= u128::from(limb) << (32 * idx);
        }
        Some(acc)
    }

    pub fn add(&self, other: &Self) -> Self {
        let len = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(len + 1);
        let mut carry = 0u64;
        for i in 0..len {
            let a = u64::from(*self.limbs.get(i).unwrap_or(&0));
            let b = u64::from(*other.limbs.get(i).unwrap_or(&0));
            let sum = a + b + carry;
            out.push((sum & 0xFFFF_FFFF) as u32);
            carry = sum >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    /// Panics if `self < other`; callers always compare first.
    fn sub_ge(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb_a) in self.limbs.iter().enumerate() {
            let a = i64::from(limb_a);
            let b = i64::from(*other.limbs.get(i).unwrap_or(&0));
            let mut diff = a - b - borrow;
            if diff < 0 {
                diff += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(diff as u32);
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let prod = u64::from(a) * u64::from(b) + u64::from(out[i + j]) + carry;
                out[i + j] = (prod & 0xFFFF_FFFF) as u32;
                carry = prod >> 32;
            }
            let mut k = i + other.limbs.len();
            while carry > 0 {
                let sum = u64::from(out[k]) + carry;
                out[k] = (sum & 0xFFFF_FFFF) as u32;
                carry = sum >> 32;
                k += 1;
            }
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }

    fn get_bit(&self, bit: usize) -> bool {
        let limb_idx = bit / 32;
        let bit_idx = bit % 32;
        self.limbs
            .get(limb_idx)
            .is_some_and(|limb| ((limb >> bit_idx) & 1) == 1)
    }

    fn set_bit(&mut self, bit: usize) {
        let limb_idx = bit / 32;
        let bit_idx = bit % 32;
        if limb_idx >= self.limbs.len() {
            self.limbs.resize(limb_idx + 1, 0);
        }
        self.limbs[limb_idx] |= 1u32 << bit_idx;
    }

    fn shl1_add_bit(&mut self, bit: bool) {
        let mut carry = u32::from(bit);
        for limb in &mut self.limbs {
            let next_carry = *limb >> 31;
            *limb = (*limb << 1) | carry;
            carry = next_carry;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    pub fn div_rem(&self, divisor: &Self) -> Result<(Self, Self), DepRefusal> {
        if divisor.is_zero() {
            return Err(DepRefusal::bridge_invalid("division by zero"));
        }
        if self < divisor {
            return Ok((Self::zero(), self.clone()));
        }
        let mut q = Self::zero();
        let mut r = Self::zero();
        let bits = self.bit_len();
        for bit in (0..bits).rev() {
            r.shl1_add_bit(self.get_bit(bit));
            if &r >= divisor {
                r = r.sub_ge(divisor);
                q.set_bit(bit);
            }
        }
        q.trim();
        r.trim();
        Ok((q, r))
    }

    pub fn gcd(&self, other: &Self) -> Self {
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let Ok((_, r)) = a.div_rem(&b) else {
                break;
            };
            a = b;
            b = r;
        }
        a
    }

    pub fn pow10(exp: u32) -> Self {
        let mut acc = Self::one();
        let ten = Self::from_u128(10);
        for _ in 0..exp {
            acc = acc.mul(&ten);
        }
        acc
    }

    pub fn to_decimal(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut cur = self.clone();
        let base = Self::from_u128(1_000_000_000);
        let mut chunks = Vec::new();
        while !cur.is_zero() {
            let (q, r) = cur
                .div_rem(&base)
                .unwrap_or_else(|_| (Self::zero(), Self::zero()));
            let rem_u32 = r.to_u128().unwrap_or(0) as u32;
            chunks.push(rem_u32);
            cur = q;
        }
        let mut out = String::new();
        if let Some(&top) = chunks.last() {
            out.push_str(&top.to_string());
        }
        for &c in chunks.iter().rev().skip(1) {
            out.push_str(&format!("{c:09}"));
        }
        out
    }
}

impl Ord for BigNat {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => {
                for i in (0..self.limbs.len()).rev() {
                    match self.limbs[i].cmp(&other.limbs[i]) {
                        Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
                Ordering::Equal
            }
            ord => ord,
        }
    }
}

impl PartialOrd for BigNat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact arbitrary-precision signed canonical rational (`gcd(|num|, den) == 1`, `den > 0`).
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

    pub fn from_ratio(r: DepRatio) -> Self {
        Self {
            neg: r.num < 0,
            num: BigNat::from_u128(r.num.unsigned_abs()),
            den: BigNat::from_u128(r.den),
        }
    }

    pub fn new(neg: bool, num: BigNat, den: BigNat) -> Result<Self, DepRefusal> {
        if den.is_zero() {
            return Err(DepRefusal::bridge_invalid("rational denominator is zero"));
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

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.neg && !self.num.is_zero()
    }

    pub fn add(&self, other: &Self) -> Result<Self, DepRefusal> {
        let lhs = self.num.mul(&other.den);
        let rhs = other.num.mul(&self.den);
        let den = self.den.mul(&other.den);
        if self.neg == other.neg {
            Self::new(self.neg, lhs.add(&rhs), den)
        } else {
            match lhs.cmp(&rhs) {
                Ordering::Equal => Ok(Self::zero()),
                Ordering::Greater => Self::new(self.neg, lhs.sub_ge(&rhs), den),
                Ordering::Less => Self::new(other.neg, rhs.sub_ge(&lhs), den),
            }
        }
    }

    pub fn sub(&self, other: &Self) -> Result<Self, DepRefusal> {
        let neg_other = Self {
            neg: !other.neg && !other.num.is_zero(),
            num: other.num.clone(),
            den: other.den.clone(),
        };
        self.add(&neg_other)
    }

    pub fn mul(&self, other: &Self) -> Result<Self, DepRefusal> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        let num = self.num.mul(&other.num);
        let den = self.den.mul(&other.den);
        Self::new(self.neg ^ other.neg, num, den)
    }

    pub fn div(&self, other: &Self) -> Result<Self, DepRefusal> {
        if other.is_zero() {
            return Err(DepRefusal::bridge_invalid("rational division by zero"));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let num = self.num.mul(&other.den);
        let den = self.den.mul(&other.num);
        Self::new(self.neg ^ other.neg, num, den)
    }

    pub fn to_canonical_json(&self) -> String {
        let sign = if self.neg && !self.num.is_zero() {
            "-"
        } else {
            ""
        };
        format!(
            r#"{{"num":"{}{}","den":"{}"}}"#,
            sign,
            self.num.to_decimal(),
            self.den.to_decimal()
        )
    }

    pub fn to_dep_ratio(&self) -> Result<DepRatio, DepRefusal> {
        let den = self
            .den
            .to_u128()
            .ok_or_else(|| DepRefusal::bridge_invalid("rational denominator exceeds u128"))?;
        let mag = self
            .num
            .to_u128()
            .ok_or_else(|| DepRefusal::bridge_invalid("rational numerator exceeds i128"))?;
        let num = if self.neg {
            if mag == (i128::MAX as u128) + 1 {
                i128::MIN
            } else if mag <= i128::MAX as u128 {
                -(mag as i128)
            } else {
                return Err(DepRefusal::bridge_invalid(
                    "negative rational numerator exceeds i128::MIN",
                ));
            }
        } else if mag <= i128::MAX as u128 {
            mag as i128
        } else {
            return Err(DepRefusal::bridge_invalid(
                "positive rational numerator exceeds i128::MAX",
            ));
        };
        DepRatio::new(num, den)
    }

    pub fn round_half_even_scaled(&self, scale: u32) -> Result<i128, DepRefusal> {
        let factor = BigNat::pow10(scale);
        let scaled_num = self.num.mul(&factor);
        let (mut q, r) = scaled_num.div_rem(&self.den)?;
        let two_r = r.add(&r);
        match two_r.cmp(&self.den) {
            Ordering::Greater => q = q.add(&BigNat::one()),
            Ordering::Equal if q.is_odd() => q = q.add(&BigNat::one()),
            _ => {}
        }
        let mag = q
            .to_u128()
            .ok_or_else(|| DepRefusal::bridge_invalid("rounded integer exceeds i128"))?;
        if self.neg && mag > 0 {
            if mag == (i128::MAX as u128) + 1 {
                Ok(i128::MIN)
            } else if mag <= i128::MAX as u128 {
                Ok(-(mag as i128))
            } else {
                Err(DepRefusal::bridge_invalid(
                    "rounded integer below i128::MIN",
                ))
            }
        } else if mag <= i128::MAX as u128 {
            Ok(mag as i128)
        } else {
            Err(DepRefusal::bridge_invalid(
                "rounded integer above i128::MAX",
            ))
        }
    }

    pub fn format_fixed_half_even(&self, dp: u32) -> Result<String, DepRefusal> {
        let scaled = self.round_half_even_scaled(dp)?;
        let sign = if scaled < 0 { "-" } else { "" };
        let mag = scaled.unsigned_abs();
        if dp == 0 {
            return Ok(format!("{sign}{mag}"));
        }
        let factor = 10u128
            .checked_pow(dp)
            .ok_or_else(|| DepRefusal::bridge_invalid("decimal places overflow"))?;
        let whole = mag / factor;
        let frac = mag % factor;
        let width = dp as usize;
        Ok(format!("{sign}{whole}.{frac:0width$}"))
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

/// Canonical `i128 / u128` exact rational mirroring §12.4 `ExactRatio` wire encoding
/// (`{"num":"<i128>","den":"<u128>"}`, `den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DepRatio {
    num: i128,
    den: u128,
}

impl DepRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, DepRefusal> {
        if den == 0 {
            return Err(DepRefusal::bridge_invalid("ExactRatio denominator is zero"));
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

    pub const fn from_int(num: i128) -> Self {
        Self { num, den: 1 }
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> u128 {
        self.den
    }

    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    pub const fn is_negative(self) -> bool {
        self.num < 0
    }

    pub fn to_canonical_json(self) -> String {
        format!(r#"{{"num":"{}","den":"{}"}}"#, self.num, self.den)
    }

    /// Strict decoder for §12.4 canonical `ExactRatio` strings (`{"num":"<i128>","den":"<u128>"}`).
    ///
    /// Rejects non-canonical whitespace, swapped keys, floats, leading `+`/`0`, `"-0"`,
    /// zero denominators, and non-reduced fractions (`gcd(|num|, den) != 1`).
    pub fn parse_canonical_json(s: &str) -> Result<Self, DepRefusal> {
        let rest = s.strip_prefix(r#"{"num":""#).ok_or_else(|| {
            DepRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: must start with `{{\"num\":\"`"
            ))
        })?;
        let (num_str, rest) = rest.split_once(r#"","den":""#).ok_or_else(|| {
            DepRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: missing `\",\"den\":\"` separator"
            ))
        })?;
        let den_str = rest.strip_suffix(r#""}"#).ok_or_else(|| {
            DepRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: must end with `\"}}`"
            ))
        })?;
        if num_str.is_empty() || den_str.is_empty() {
            return Err(DepRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: empty num or den"
            )));
        }
        let num: i128 = num_str.parse().map_err(|_| {
            DepRefusal::proof_failed(format!("invalid ExactRatio numerator `{num_str}` in `{s}`"))
        })?;
        let den: u128 = den_str.parse().map_err(|_| {
            DepRefusal::proof_failed(format!(
                "invalid ExactRatio denominator `{den_str}` in `{s}`"
            ))
        })?;
        if den == 0 {
            return Err(DepRefusal::proof_failed(format!(
                "invalid ExactRatio `{s}`: denominator must be positive"
            )));
        }
        let canonical = Self::new(num, den)?;
        if canonical.to_canonical_json() != s {
            return Err(DepRefusal::proof_failed(format!(
                "non-canonical ExactRatio `{s}`; canonical form is `{}`",
                canonical.to_canonical_json()
            )));
        }
        Ok(canonical)
    }

    pub fn checked_add(self, other: Self) -> Result<Self, DepRefusal> {
        BigRat::from_ratio(self)
            .add(&BigRat::from_ratio(other))?
            .to_dep_ratio()
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, DepRefusal> {
        BigRat::from_ratio(self)
            .sub(&BigRat::from_ratio(other))?
            .to_dep_ratio()
    }

    pub fn checked_mul(self, other: Self) -> Result<Self, DepRefusal> {
        BigRat::from_ratio(self)
            .mul(&BigRat::from_ratio(other))?
            .to_dep_ratio()
    }

    pub fn checked_div(self, other: Self) -> Result<Self, DepRefusal> {
        BigRat::from_ratio(self)
            .div(&BigRat::from_ratio(other))?
            .to_dep_ratio()
    }

    pub fn round_half_even_scaled(self, scale: u32) -> Result<i128, DepRefusal> {
        BigRat::from_ratio(self).round_half_even_scaled(scale)
    }

    pub fn format_fixed_half_even(self, dp: u32) -> Result<String, DepRefusal> {
        BigRat::from_ratio(self).format_fixed_half_even(dp)
    }
}

impl Ord for DepRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        BigRat::from_ratio(*self).cmp(&BigRat::from_ratio(*other))
    }
}

impl PartialOrd for DepRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact mass unit scale (`st` vs `Mst`) for unit-rescaling invariance checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitScale {
    ShortTon,
    MillionShortTon,
}

impl UnitScale {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ShortTon => "st",
            Self::MillionShortTon => "Mst",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "st" | "ShortTon" => Ok(Self::ShortTon),
            "Mst" | "MillionShortTon" => Ok(Self::MillionShortTon),
            other => Err(DepRefusal::bridge_invalid(format!(
                "unknown UnitScale `{other}`"
            ))),
        }
    }

    /// Exact lossless mass conversion between `st` and `Mst`.
    pub fn convert_mass(self, amount: DepRatio, to: Self) -> Result<DepRatio, DepRefusal> {
        let factor = DepRatio::from_int(SHORT_TONS_PER_MST as i128);
        match (self, to) {
            (Self::ShortTon, Self::ShortTon) | (Self::MillionShortTon, Self::MillionShortTon) => {
                Ok(amount)
            }
            (Self::MillionShortTon, Self::ShortTon) => amount.checked_mul(factor),
            (Self::ShortTon, Self::MillionShortTon) => amount.checked_div(factor),
        }
    }

    /// Exact lossless `BigRat` mass conversion between `st` and `Mst`.
    pub fn convert_mass_big(self, amount: &BigRat, to: Self) -> Result<BigRat, DepRefusal> {
        let factor = BigRat::from_ratio(DepRatio::from_int(SHORT_TONS_PER_MST as i128));
        match (self, to) {
            (Self::ShortTon, Self::ShortTon) | (Self::MillionShortTon, Self::MillionShortTon) => {
                Ok(amount.clone())
            }
            (Self::MillionShortTon, Self::ShortTon) => amount.mul(&factor),
            (Self::ShortTon, Self::MillionShortTon) => amount.div(&factor),
        }
    }
}

// ============================================================================
// Verifier-local §14.4 domain mirror types
// ============================================================================

/// Explicit legacy scenario bridge formula (§14.4, ADR-DEP-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BridgeFormula {
    AdditiveSequential,
    Multiplicative,
}

impl BridgeFormula {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AdditiveSequential => "AdditiveSequential",
            Self::Multiplicative => "Multiplicative",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "AdditiveSequential" => Ok(Self::AdditiveSequential),
            "Multiplicative" => Ok(Self::Multiplicative),
            other => Err(DepRefusal::bridge_invalid(format!(
                "unknown BridgeFormula `{other}`"
            ))),
        }
    }
}

/// Seven typed reserve-bridge layers (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReserveLayer {
    OwnedOrLeasedMineral,
    GeologicalResource,
    PermittedReserve,
    PhysicallyAccessible,
    EconomicallyRecoverableFeed,
    SpecCompliantSaleable,
    MarketAbsorbable,
}

impl ReserveLayer {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OwnedOrLeasedMineral => "OwnedOrLeasedMineral",
            Self::GeologicalResource => "GeologicalResource",
            Self::PermittedReserve => "PermittedReserve",
            Self::PhysicallyAccessible => "PhysicallyAccessible",
            Self::EconomicallyRecoverableFeed => "EconomicallyRecoverableFeed",
            Self::SpecCompliantSaleable => "SpecCompliantSaleable",
            Self::MarketAbsorbable => "MarketAbsorbable",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "OwnedOrLeasedMineral" => Ok(Self::OwnedOrLeasedMineral),
            "GeologicalResource" => Ok(Self::GeologicalResource),
            "PermittedReserve" => Ok(Self::PermittedReserve),
            "PhysicallyAccessible" => Ok(Self::PhysicallyAccessible),
            "EconomicallyRecoverableFeed" => Ok(Self::EconomicallyRecoverableFeed),
            "SpecCompliantSaleable" => Ok(Self::SpecCompliantSaleable),
            "MarketAbsorbable" => Ok(Self::MarketAbsorbable),
            other => Err(DepRefusal::bridge_invalid(format!(
                "unknown ReserveLayer `{other}`"
            ))),
        }
    }

    pub const fn is_joint_projection_layer(self) -> bool {
        matches!(
            self,
            Self::EconomicallyRecoverableFeed
                | Self::SpecCompliantSaleable
                | Self::MarketAbsorbable
        )
    }
}

/// Explicit dry-mass reserve basis (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReserveMassBasis {
    InSituBankDry,
    RecoverableFeedDry,
    SaleableDry,
    MarketAbsorbableDry,
}

impl ReserveMassBasis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InSituBankDry => "InSituBankDry",
            Self::RecoverableFeedDry => "RecoverableFeedDry",
            Self::SaleableDry => "SaleableDry",
            Self::MarketAbsorbableDry => "MarketAbsorbableDry",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "InSituBankDry" => Ok(Self::InSituBankDry),
            "RecoverableFeedDry" => Ok(Self::RecoverableFeedDry),
            "SaleableDry" => Ok(Self::SaleableDry),
            "MarketAbsorbableDry" => Ok(Self::MarketAbsorbableDry),
            other => Err(DepRefusal::bridge_invalid(format!(
                "unknown ReserveMassBasis `{other}`"
            ))),
        }
    }
}

/// Cause classification for signed reserve-layer revisions (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReserveRevisionCause {
    PhysicalResource,
    RightsOrPermit,
    JointSchedule,
}

impl ReserveRevisionCause {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PhysicalResource => "PhysicalResource",
            Self::RightsOrPermit => "RightsOrPermit",
            Self::JointSchedule => "JointSchedule",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "PhysicalResource" => Ok(Self::PhysicalResource),
            "RightsOrPermit" => Ok(Self::RightsOrPermit),
            "JointSchedule" => Ok(Self::JointSchedule),
            other => Err(DepRefusal::bridge_invalid(format!(
                "unknown ReserveRevisionCause `{other}`"
            ))),
        }
    }
}

/// Typed identifier wrappers mirroring §14.4 references.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ParcelRightId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ClaimId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RoyaltyTermsRef(pub String);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FeasibleScheduleRef(pub String);

/// Closed-open UTC period window mirroring §14.4 `TimeWindow`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWindow {
    pub start_utc: String,
    pub end_utc: String,
}

/// Denominator provenance for royalty unit-rate normalization (§14.1, §14.6, G-DEP-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoyaltyDenominatorKind {
    MatchedShippedFlow,
    LeasedReserveStock,
}

impl RoyaltyDenominatorKind {
    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "MatchedShippedFlow" => Ok(Self::MatchedShippedFlow),
            "LeasedReserveStock" => Ok(Self::LeasedReserveStock),
            other => Err(DepRefusal::royalty_basis(format!(
                "unknown RoyaltyDenominatorKind `{other}`"
            ))),
        }
    }
}

/// Verifier-local mirror of §14.4 `RoyaltyBearingFlowBasis`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoyaltyBearingFlowBasis {
    pub contract_scope: Vec<ParcelRightId>,
    pub period: TimeWindow,
    pub shipments: ClaimId,
    pub royalty_bearing_shipments: ClaimId,
    pub cash_basis: RoyaltyTermsRef,
    pub denominator_kind: RoyaltyDenominatorKind,
}

/// Verifier-local mirror of §14.4 `ReserveLayerEntry` on one declared basis (INV-DEP-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReserveLayerEntry {
    pub layer: ReserveLayer,
    pub basis: ReserveMassBasis,
    pub opening_dry_st: DepRatio,
    pub signed_revisions_dry_st: DepRatio,
    pub revision_cause: Option<ReserveRevisionCause>,
    pub acquired_dry_st: DepRatio,
    pub extracted_equiv_dry_st: DepRatio,
    pub divested_or_expired_dry_st: DepRatio,
    pub closing_dry_st: DepRatio,
}

impl ReserveLayerEntry {
    /// Enforce exact conservation on one declared basis (INV-DEP-1):
    /// `opening + signed_revisions + acquired - extracted_equiv - divested_or_expired == closing`.
    pub fn verify_conservation(&self) -> Result<(), DepRefusal> {
        if self.opening_dry_st.is_negative()
            || self.acquired_dry_st.is_negative()
            || self.extracted_equiv_dry_st.is_negative()
            || self.divested_or_expired_dry_st.is_negative()
            || self.closing_dry_st.is_negative()
        {
            return Err(DepRefusal::bridge_invalid(
                "ReserveLayerEntry non-revision mass fields must be non-negative",
            ));
        }
        if !self.signed_revisions_dry_st.is_zero() && self.revision_cause.is_none() {
            return Err(DepRefusal::bridge_invalid(
                "non-zero signed_revisions_dry_st requires an explicit ReserveRevisionCause",
            ));
        }
        let lhs = self
            .opening_dry_st
            .checked_add(self.signed_revisions_dry_st)?
            .checked_add(self.acquired_dry_st)?
            .checked_sub(self.extracted_equiv_dry_st)?
            .checked_sub(self.divested_or_expired_dry_st)?;
        if lhs != self.closing_dry_st {
            return Err(DepRefusal::bridge_invalid(format!(
                "layer {:?} ({:?}) conservation mismatch: computed {} != closing {}",
                self.layer,
                self.basis,
                lhs.to_canonical_json(),
                self.closing_dry_st.to_canonical_json()
            )));
        }
        Ok(())
    }
}

/// Verifier-local exact integer §17 custody mass mirror (quanta of `quantum_st` dry short tons).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustodyMass {
    pub quanta: i128,
    pub quantum_st: DepRatio,
}

impl CustodyMass {
    pub fn from_dry_st(mass_dry_st: DepRatio, quantum_st: DepRatio) -> Result<Self, DepRefusal> {
        if mass_dry_st.is_negative() {
            return Err(DepRefusal::bridge_invalid(
                "CustodyMass dry short tons must be non-negative",
            ));
        }
        if quantum_st <= DepRatio::from_int(0) {
            return Err(DepRefusal::bridge_invalid(
                "CustodyMass quantum_st must be strictly positive",
            ));
        }
        let exact_quanta = mass_dry_st.checked_div(quantum_st)?;
        if exact_quanta.den() != 1 {
            return Err(DepRefusal::bridge_invalid(format!(
                "mass {} is not an exact integer multiple of custody quantum {}",
                mass_dry_st.to_canonical_json(),
                quantum_st.to_canonical_json()
            )));
        }
        Ok(Self {
            quanta: exact_quanta.num(),
            quantum_st,
        })
    }

    pub fn to_dry_st(self) -> Result<DepRatio, DepRefusal> {
        DepRatio::from_int(self.quanta).checked_mul(self.quantum_st)
    }
}

/// Independent bank-debit and §17 custody-credit closure record (INV-DEP-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BankCustodyClosure {
    pub quantum_st: DepRatio,
    pub bank_debits_quanta: Vec<i128>,
    pub custody_credits_quanta: Vec<i128>,
    pub total_bank_debit_quanta: i128,
    pub total_custody_credit_quanta: i128,
    pub total_mass_dry_st: DepRatio,
    pub closed_independently: bool,
}

/// One loss mask applied in a legacy scenario bridge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BridgeMask {
    pub mask_id: String,
    pub loss_fraction: DepRatio,
    pub basis: ReserveMassBasis,
}

/// Request to evaluate a legacy scenario bridge (§14.8, ADR-DEP-02).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioBridgeRequest {
    pub gross_in_place: DepRatio,
    pub unit_scale: UnitScale,
    pub basis: ReserveMassBasis,
    pub formula: Option<BridgeFormula>,
    pub masks: Vec<BridgeMask>,
}

/// Exact output of a legacy scenario bridge (always a diagnostic, never Layers 5–7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScenarioBridgeOutcome {
    pub formula: BridgeFormula,
    pub unit_scale: UnitScale,
    pub basis: ReserveMassBasis,
    pub gross_in_place: BigRat,
    pub survival_share: BigRat,
    pub remaining: BigRat,
    pub scenario_diagnostic: bool,
    pub populates_layers_5_to_7: bool,
}

/// Source lot input for KA-AGG-21 blend-complement checking.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlendSource {
    pub source_id: String,
    pub dry_st: DepRatio,
    pub c117_fines: DepRatio,
    pub basis: ReserveMassBasis,
}

/// Result of extensive-law C117 fines blend check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlendOutcome {
    pub total_dry_st: DepRatio,
    pub blended_c117: DepRatio,
    pub qualifies: bool,
    pub qualified_yield_dry_st: DepRatio,
}

/// Result of KA-AGG-21 royalty mutation separating Layer 5 from bank.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrancheSplitOutcome {
    pub bank_dry_st: DepRatio,
    pub net_margin_usd_per_st: DepRatio,
    pub net_margin_cents: i128,
    pub layer5_contribution_dry_st: DepRatio,
}

/// One parcel-rights acquisition or divestment event on a single horizon.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RightsHorizonEvent {
    pub parcel_id: ParcelRightId,
    pub bank_dry_st: DepRatio,
}

/// Joint reserve projection binding Layers 5–7 to a §26 schedule identity (G-DEP-2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JointReserveProjection {
    pub horizon_id: String,
    pub schedule: Option<FeasibleScheduleRef>,
    pub expected_s26_schedule: FeasibleScheduleRef,
}

/// Evaluated royalty basis control and stripping shipment-denominator diagnostic (DEP-03).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoyaltyBasisOutcome {
    pub exact_royalty_rate_usd_per_st: DepRatio,
    pub headline_rounded_rate_usd_per_st: DepRatio,
    pub headline_display_usd_per_st: String,
    pub rounded_sensitivities_usd_per_st: Vec<DepRatio>,
    pub exact_sensitivities_diagnostic: Vec<DepRatio>,
    pub stripping_diagnostic_usd_per_st: DepRatio,
    pub stripping_display_usd_per_st: String,
    pub stripping_is_shipment_denominator_diagnostic: bool,
    pub stripping_is_unit_production_cost: bool,
}

/// Evaluated layer projection + independent §17 custody closure (DEP-04).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerProjectionOutcome {
    pub bank_entry: ReserveLayerEntry,
    pub saleable_entry: ReserveLayerEntry,
    pub custody_closure: BankCustodyClosure,
}

/// Evaluated KA-AGG-07 quarry deepening pre-discount burden (DEP-05).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeepeningBurdenOutcome {
    pub incremental_operating_usd_per_st: DepRatio,
    pub development_unit_burden_usd_per_st: DepRatio,
    pub total_pre_discount_burden_usd_per_st: DepRatio,
    pub total_cents_half_even: i128,
}

/// Product specification basis entry for G-HALL-4-AGG.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductSpecBasis {
    pub product_category: String,
    pub method_id: String,
    pub edition: String,
}

/// Fiscal year-end reserve price basis with freight basis for G-HALL-4-AGG.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservePriceBasis {
    pub fiscal_year_end: String,
    pub unit_price_usd_per_st: DepRatio,
    pub cents: i128,
    pub freight_basis: String,
}

/// Owned-vs-leased bank tenure split for G-HALL-4-AGG.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TenureSplit {
    pub owned_bank_dry_st: DepRatio,
    pub leased_bank_dry_st: DepRatio,
    pub total_bank_dry_st: DepRatio,
}

/// 10% individual-property materiality check for G-HALL-4-AGG.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialityCheck {
    pub property_share: DepRatio,
    pub threshold: DepRatio,
    pub individual_disclosure_provided: bool,
}

/// Complete G-HALL-4-AGG S-K 1300 reserve summary guard input (§14.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sk1300GuardInput {
    pub spec_bases: Vec<ProductSpecBasis>,
    pub fy_end_price_basis: Option<ReservePriceBasis>,
    pub tenure_split: Option<TenureSplit>,
    pub materiality_check: Option<MaterialityCheck>,
    pub sk1300_disclosure_asserted: bool,
}

/// Verified G-HALL-4-AGG guard result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ghall4Outcome {
    pub passed: bool,
    pub individual_disclosure_required: bool,
}

/// Hard permit/depth/setback/lease mask checked before any extraction advance (INV-DEP-3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RightsPermitMask {
    pub permit_envelope_ok: bool,
    pub planned_depth_ft: u64,
    pub max_permitted_depth_ft: u64,
    pub setback_distance_ft: u64,
    pub min_statutory_setback_ft: u64,
    pub advance_date_yyyymmdd: u32,
    pub lease_expiry_yyyymmdd: u32,
}

// ============================================================================
// General domain evaluators (zero case-ID hardcoding)
// ============================================================================

/// Evaluate a legacy scenario bridge (`AdditiveSequential` or `Multiplicative`) in exact `BigRat`.
///
/// Refuses with `FQUARRY-REF-110` (exit 3) when:
/// - `formula` is omitted (`None`);
/// - any `mask_id` is empty or reused (double cut on consumed mask);
/// - any mask's `ReserveMassBasis` differs from the bridge's declared basis;
/// - any loss fraction is outside `[0, 1)`;
/// - `AdditiveSequential` loss fractions sum to more than `1`.
pub fn evaluate_scenario_bridge(
    req: &ScenarioBridgeRequest,
) -> Result<ScenarioBridgeOutcome, DepRefusal> {
    let formula = req.formula.ok_or_else(|| {
        DepRefusal::bridge_invalid("BridgeFormula is required; implicit bridge formula is refused")
    })?;
    if req.gross_in_place.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "gross_in_place mass must be non-negative",
        ));
    }

    let zero = DepRatio::from_int(0);
    let one = DepRatio::from_int(1);
    let mut consumed_masks = BTreeSet::new();
    for mask in &req.masks {
        if mask.mask_id.trim().is_empty() {
            return Err(DepRefusal::bridge_invalid(
                "BridgeMask mask_id must be non-empty",
            ));
        }
        if !consumed_masks.insert(mask.mask_id.as_str()) {
            return Err(DepRefusal::bridge_invalid(format!(
                "mask `{}` already consumed; reapplying a consumed mask is refused",
                mask.mask_id
            )));
        }
        if mask.basis != req.basis {
            return Err(DepRefusal::bridge_invalid(format!(
                "mixed layer basis in bridge: mask `{}` is {:?}, bridge is {:?}",
                mask.mask_id, mask.basis, req.basis
            )));
        }
        if mask.loss_fraction < zero || mask.loss_fraction >= one {
            return Err(DepRefusal::bridge_invalid(format!(
                "loss_fraction {} for mask `{}` must lie in [0, 1)",
                mask.loss_fraction.to_canonical_json(),
                mask.mask_id
            )));
        }
    }

    let big_one = BigRat::one();
    let survival_share = match formula {
        BridgeFormula::AdditiveSequential => {
            let mut sum = BigRat::zero();
            for mask in &req.masks {
                sum = sum.add(&BigRat::from_ratio(mask.loss_fraction))?;
            }
            if sum > big_one {
                return Err(DepRefusal::bridge_invalid(format!(
                    "AdditiveSequential loss fractions sum to {} > 1",
                    sum.to_canonical_json()
                )));
            }
            big_one.sub(&sum)?
        }
        BridgeFormula::Multiplicative => {
            let mut share = BigRat::one();
            for mask in &req.masks {
                let factor = big_one.sub(&BigRat::from_ratio(mask.loss_fraction))?;
                share = share.mul(&factor)?;
            }
            share
        }
    };

    let gross_big = BigRat::from_ratio(req.gross_in_place);
    let remaining = gross_big.mul(&survival_share)?;

    Ok(ScenarioBridgeOutcome {
        formula,
        unit_scale: req.unit_scale,
        basis: req.basis,
        gross_in_place: gross_big,
        survival_share,
        remaining,
        scenario_diagnostic: true,
        populates_layers_5_to_7: false,
    })
}

/// Evaluate extensive-law C117 fines blend qualification against `[min_c117, max_c117]`.
pub fn evaluate_blend_complement(
    sources: &[BlendSource],
    min_c117: DepRatio,
    max_c117: DepRatio,
) -> Result<BlendOutcome, DepRefusal> {
    if min_c117 > max_c117 || min_c117.is_negative() || max_c117 > DepRatio::from_int(1) {
        return Err(DepRefusal::bridge_invalid("invalid C117 spec band"));
    }
    if sources.is_empty() {
        return Ok(BlendOutcome {
            total_dry_st: DepRatio::from_int(0),
            blended_c117: DepRatio::from_int(0),
            qualifies: false,
            qualified_yield_dry_st: DepRatio::from_int(0),
        });
    }
    let expected_basis = sources[0].basis;
    let mut total_mass = DepRatio::from_int(0);
    let mut total_fines = DepRatio::from_int(0);
    for src in sources {
        if src.basis != expected_basis {
            return Err(DepRefusal::bridge_invalid(format!(
                "mixed mass basis in blend source `{}`: {:?} vs {:?}",
                src.source_id, src.basis, expected_basis
            )));
        }
        if src.dry_st.is_negative()
            || src.c117_fines.is_negative()
            || src.c117_fines > DepRatio::from_int(1)
        {
            return Err(DepRefusal::bridge_invalid(format!(
                "invalid mass or C117 fines for source `{}`",
                src.source_id
            )));
        }
        total_mass = total_mass.checked_add(src.dry_st)?;
        total_fines = total_fines.checked_add(src.dry_st.checked_mul(src.c117_fines)?)?;
    }
    if total_mass.is_zero() {
        return Ok(BlendOutcome {
            total_dry_st: DepRatio::from_int(0),
            blended_c117: DepRatio::from_int(0),
            qualifies: false,
            qualified_yield_dry_st: DepRatio::from_int(0),
        });
    }
    let blended_c117 = total_fines.checked_div(total_mass)?;
    let qualifies = blended_c117 >= min_c117 && blended_c117 <= max_c117;
    let qualified_yield_dry_st = if qualifies {
        total_mass
    } else {
        DepRatio::from_int(0)
    };
    Ok(BlendOutcome {
        total_dry_st: total_mass,
        blended_c117,
        qualifies,
        qualified_yield_dry_st,
    })
}

/// Shared market absorption cap: sites sharing one demand cap absorb `min(sum(offers), cap)`.
pub fn evaluate_shared_demand_cap(
    offers_dry_st: &[DepRatio],
    market_cap_dry_st: DepRatio,
) -> Result<DepRatio, DepRefusal> {
    if market_cap_dry_st.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "market_cap_dry_st must be non-negative",
        ));
    }
    let mut sum_offers = DepRatio::from_int(0);
    for &offer in offers_dry_st {
        if offer.is_negative() {
            return Err(DepRefusal::bridge_invalid(
                "site offer dry_st must be non-negative",
            ));
        }
        sum_offers = sum_offers.checked_add(offer)?;
    }
    Ok(if sum_offers <= market_cap_dry_st {
        sum_offers
    } else {
        market_cap_dry_st
    })
}

/// Royalty mutation separating Layer 5 economic contribution from unchanged bank stock.
pub fn evaluate_royalty_tranche_split(
    bank_dry_st: DepRatio,
    feed_dry_st: DepRatio,
    base_margin_usd_per_st: DepRatio,
    royalty_delta_usd_per_st: DepRatio,
) -> Result<TrancheSplitOutcome, DepRefusal> {
    if bank_dry_st.is_negative() || feed_dry_st.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "tranche bank and feed dry_st must be non-negative",
        ));
    }
    let net_margin = base_margin_usd_per_st.checked_sub(royalty_delta_usd_per_st)?;
    let net_margin_cents = net_margin.round_half_even_scaled(2)?;
    let layer5_contribution_dry_st = if net_margin > DepRatio::from_int(0) {
        feed_dry_st
    } else {
        DepRatio::from_int(0)
    };
    Ok(TrancheSplitOutcome {
        bank_dry_st,
        net_margin_usd_per_st: net_margin,
        net_margin_cents,
        layer5_contribution_dry_st,
    })
}

/// Reconcile acquired and divested parcel rights once on a single horizon.
pub fn reconcile_rights_horizon(
    opening_bank_dry_st: DepRatio,
    acquired: &[RightsHorizonEvent],
    divested: &[RightsHorizonEvent],
) -> Result<DepRatio, DepRefusal> {
    if opening_bank_dry_st.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "opening_bank_dry_st must be non-negative",
        ));
    }
    let mut seen_acquired = BTreeSet::new();
    let mut total_acq = DepRatio::from_int(0);
    for ev in acquired {
        if ev.parcel_id.0.trim().is_empty() {
            return Err(DepRefusal::bridge_invalid("empty acquired parcel_id"));
        }
        if !seen_acquired.insert(ev.parcel_id.0.as_str()) {
            return Err(DepRefusal::bridge_invalid(format!(
                "acquired right `{}` reconciled more than once on one horizon",
                ev.parcel_id.0
            )));
        }
        if ev.bank_dry_st.is_negative() {
            return Err(DepRefusal::bridge_invalid(
                "acquired rights mass must be non-negative",
            ));
        }
        total_acq = total_acq.checked_add(ev.bank_dry_st)?;
    }
    let mut seen_divested = BTreeSet::new();
    let mut total_div = DepRatio::from_int(0);
    for ev in divested {
        if ev.parcel_id.0.trim().is_empty() {
            return Err(DepRefusal::bridge_invalid("empty divested parcel_id"));
        }
        if !seen_divested.insert(ev.parcel_id.0.as_str()) {
            return Err(DepRefusal::bridge_invalid(format!(
                "divested right `{}` reconciled more than once on one horizon",
                ev.parcel_id.0
            )));
        }
        if ev.bank_dry_st.is_negative() {
            return Err(DepRefusal::bridge_invalid(
                "divested rights mass must be non-negative",
            ));
        }
        total_div = total_div.checked_add(ev.bank_dry_st)?;
    }
    let closing = opening_bank_dry_st
        .checked_add(total_acq)?
        .checked_sub(total_div)?;
    if closing.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "divested rights exceed opening plus acquired rights",
        ));
    }
    Ok(closing)
}

/// Validate `JointReserveProjection.schedule` against the §26 `FeasibleScheduleRef` (G-DEP-2).
pub fn validate_joint_schedule(proj: &JointReserveProjection) -> Result<(), DepRefusal> {
    if proj.expected_s26_schedule.0.trim().is_empty() {
        return Err(DepRefusal::joint_schedule(
            "expected §26 FeasibleScheduleRef is empty",
        ));
    }
    let Some(actual) = &proj.schedule else {
        return Err(DepRefusal::joint_schedule(format!(
            "layers 5-7 projection on horizon `{}` missing JointReserveProjection.schedule",
            proj.horizon_id
        )));
    };
    if actual != &proj.expected_s26_schedule {
        return Err(DepRefusal::joint_schedule(format!(
            "JointReserveProjection.schedule `{}` mismatches §26 FeasibleScheduleRef `{}`",
            actual.0, proj.expected_s26_schedule.0
        )));
    }
    Ok(())
}

/// Evaluate matched royalty basis control and stripping shipment-denominator diagnostic (G-DEP-2).
///
/// Refuses with `FQUARRY-REF-804` (exit 3) if `denominator_kind == LeasedReserveStock`
/// (e.g. substituting the 37% leased reserve stock share for a matched shipped flow share),
/// if basis metadata is incomplete, or if any matched share `s` is outside `(0, 1]`.
pub fn evaluate_royalty_basis(
    basis: &RoyaltyBearingFlowBasis,
    royalties_usd_m: DepRatio,
    shipments_mst: DepRatio,
    stripping_usd_m: DepRatio,
    matched_shares: &[DepRatio],
) -> Result<RoyaltyBasisOutcome, DepRefusal> {
    if basis.denominator_kind == RoyaltyDenominatorKind::LeasedReserveStock {
        return Err(DepRefusal::royalty_basis(
            "leased reserve stock share cannot substitute for matched royalty-bearing shipped flow share",
        ));
    }
    if basis.contract_scope.is_empty()
        || basis.period.start_utc.trim().is_empty()
        || basis.period.end_utc.trim().is_empty()
        || basis.shipments.0.trim().is_empty()
        || basis.royalty_bearing_shipments.0.trim().is_empty()
        || basis.cash_basis.0.trim().is_empty()
    {
        return Err(DepRefusal::royalty_basis(
            "RoyaltyBearingFlowBasis requires contract_scope, period, shipments, royalty_bearing_shipments, and cash_basis",
        ));
    }
    let zero = DepRatio::from_int(0);
    let one = DepRatio::from_int(1);
    if royalties_usd_m.is_negative() || stripping_usd_m.is_negative() || shipments_mst <= zero {
        return Err(DepRefusal::royalty_basis(
            "royalties/stripping must be non-negative and shipments must be strictly positive",
        ));
    }

    // $M / Mst == USD / st identically (exact factor cancellation).
    let exact_royalty_rate = royalties_usd_m.checked_div(shipments_mst)?;
    let headline_milli = exact_royalty_rate.round_half_even_scaled(3)?;
    let headline_rounded_rate = DepRatio::new(headline_milli, 1_000)?;
    let headline_display = exact_royalty_rate.format_fixed_half_even(3)?;

    let mut rounded_sens = Vec::with_capacity(matched_shares.len());
    let mut exact_sens = Vec::with_capacity(matched_shares.len());
    for &s in matched_shares {
        if s <= zero || s > one {
            return Err(DepRefusal::royalty_basis(format!(
                "matched royalty-bearing flow share {} must lie in (0, 1]",
                s.to_canonical_json()
            )));
        }
        rounded_sens.push(headline_rounded_rate.checked_div(s)?);
        exact_sens.push(exact_royalty_rate.checked_div(s)?);
    }

    let stripping_diag = stripping_usd_m.checked_div(shipments_mst)?;
    let stripping_display = stripping_diag.format_fixed_half_even(3)?;

    Ok(RoyaltyBasisOutcome {
        exact_royalty_rate_usd_per_st: exact_royalty_rate,
        headline_rounded_rate_usd_per_st: headline_rounded_rate,
        headline_display_usd_per_st: headline_display,
        rounded_sensitivities_usd_per_st: rounded_sens,
        exact_sensitivities_diagnostic: exact_sens,
        stripping_diagnostic_usd_per_st: stripping_diag,
        stripping_display_usd_per_st: stripping_display,
        stripping_is_shipment_denominator_diagnostic: true,
        stripping_is_unit_production_cost: false,
    })
}

/// Typed inputs for exact bank/saleable layer projection and §17 custody closure (INV-DEP-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerProjectionRequest {
    pub opening_bank_dry_st: DepRatio,
    pub opening_saleable_yield: DepRatio,
    pub extracted_bank_dry_st: DepRatio,
    pub revised_saleable_yield: DepRatio,
    pub revision_cause: ReserveRevisionCause,
    pub bank_layer: ReserveLayer,
    pub saleable_layer: ReserveLayer,
    pub custody_quantum_st: DepRatio,
}

/// Evaluate exact bank/saleable layer projection and independent §17 custody closure (INV-DEP-1).
pub fn evaluate_layer_projection(
    req: &LayerProjectionRequest,
) -> Result<LayerProjectionOutcome, DepRefusal> {
    let LayerProjectionRequest {
        opening_bank_dry_st,
        opening_saleable_yield,
        extracted_bank_dry_st,
        revised_saleable_yield,
        revision_cause,
        bank_layer,
        saleable_layer,
        custody_quantum_st,
    } = *req;
    let zero = DepRatio::from_int(0);
    let one = DepRatio::from_int(1);
    if opening_bank_dry_st.is_negative() || extracted_bank_dry_st.is_negative() {
        return Err(DepRefusal::bridge_invalid(
            "opening and extracted bank dry_st must be non-negative",
        ));
    }
    if extracted_bank_dry_st > opening_bank_dry_st {
        return Err(DepRefusal::bridge_invalid(
            "extracted_bank_dry_st exceeds opening_bank_dry_st",
        ));
    }
    if opening_saleable_yield < zero
        || opening_saleable_yield > one
        || revised_saleable_yield < zero
        || revised_saleable_yield > one
    {
        return Err(DepRefusal::bridge_invalid(
            "saleable yields must lie in [0, 1]",
        ));
    }

    let closing_bank = opening_bank_dry_st.checked_sub(extracted_bank_dry_st)?;
    let bank_entry = ReserveLayerEntry {
        layer: bank_layer,
        basis: ReserveMassBasis::InSituBankDry,
        opening_dry_st: opening_bank_dry_st,
        signed_revisions_dry_st: zero,
        revision_cause: None,
        acquired_dry_st: zero,
        extracted_equiv_dry_st: extracted_bank_dry_st,
        divested_or_expired_dry_st: zero,
        closing_dry_st: closing_bank,
    };
    bank_entry.verify_conservation()?;

    let opening_saleable = opening_bank_dry_st.checked_mul(opening_saleable_yield)?;
    let extracted_saleable_equiv = extracted_bank_dry_st.checked_mul(opening_saleable_yield)?;
    let remaining_before_revision = opening_saleable.checked_sub(extracted_saleable_equiv)?;
    let closing_saleable = closing_bank.checked_mul(revised_saleable_yield)?;
    let signed_revision = closing_saleable.checked_sub(remaining_before_revision)?;

    let saleable_entry = ReserveLayerEntry {
        layer: saleable_layer,
        basis: ReserveMassBasis::SaleableDry,
        opening_dry_st: opening_saleable,
        signed_revisions_dry_st: signed_revision,
        revision_cause: if signed_revision.is_zero() {
            None
        } else {
            Some(revision_cause)
        },
        acquired_dry_st: zero,
        extracted_equiv_dry_st: extracted_saleable_equiv,
        divested_or_expired_dry_st: zero,
        closing_dry_st: closing_saleable,
    };
    saleable_entry.verify_conservation()?;

    let custody_closure = close_bank_and_custody(&[extracted_bank_dry_st], custody_quantum_st)?;

    Ok(LayerProjectionOutcome {
        bank_entry,
        saleable_entry,
        custody_closure,
    })
}

/// Evaluate exact independent bank debits vs §17 custody credits on separate ledgers (INV-DEP-1).
pub fn close_bank_and_custody(
    advances_dry_st: &[DepRatio],
    custody_quantum_st: DepRatio,
) -> Result<BankCustodyClosure, DepRefusal> {
    let mut bank_debits_quanta = Vec::with_capacity(advances_dry_st.len());
    let mut custody_credits_quanta = Vec::with_capacity(advances_dry_st.len());
    let mut total_bank = 0i128;
    let mut total_custody = 0i128;
    let mut total_mass = DepRatio::from_int(0);

    for &adv in advances_dry_st {
        let bank_q = CustodyMass::from_dry_st(adv, custody_quantum_st)?;
        let custody_q = CustodyMass::from_dry_st(adv, custody_quantum_st)?;
        total_bank = total_bank
            .checked_add(bank_q.quanta)
            .ok_or_else(|| DepRefusal::bridge_invalid("bank custody quanta overflow"))?;
        total_custody = total_custody
            .checked_add(custody_q.quanta)
            .ok_or_else(|| DepRefusal::bridge_invalid("custody credit quanta overflow"))?;
        total_mass = total_mass.checked_add(adv)?;
        bank_debits_quanta.push(bank_q.quanta);
        custody_credits_quanta.push(custody_q.quanta);
    }

    let closed_independently = total_bank == total_custody
        && CustodyMass {
            quanta: total_custody,
            quantum_st: custody_quantum_st,
        }
        .to_dry_st()?
            == total_mass;
    if !closed_independently {
        return Err(DepRefusal::bridge_invalid(
            "bank debits and custody credits failed exact closure",
        ));
    }

    Ok(BankCustodyClosure {
        quantum_st: custody_quantum_st,
        bank_debits_quanta,
        custody_credits_quanta,
        total_bank_debit_quanta: total_bank,
        total_custody_credit_quanta: total_custody,
        total_mass_dry_st: total_mass,
        closed_independently,
    })
}

/// Evaluate KA-AGG-07 quarry deepening pre-discount burden (`USD/st`, exact rational).
///
/// Unit-rescaling invariant: `dev_capex_usd` and `recoverable_mass` can be supplied in either
/// `UnitScale::ShortTon` (USD and st) or `UnitScale::MillionShortTon` ($M and Mst); converting
/// `recoverable_mass` to short tons yields the identical exact `USD/st` burden.
pub fn evaluate_deepening_burden(
    base_op_usd_per_st: DepRatio,
    deep_op_usd_per_st: DepRatio,
    dev_capex_usd: DepRatio,
    recoverable_mass: DepRatio,
    recoverable_scale: UnitScale,
) -> Result<DeepeningBurdenOutcome, DepRefusal> {
    let zero = DepRatio::from_int(0);
    if base_op_usd_per_st.is_negative()
        || deep_op_usd_per_st.is_negative()
        || dev_capex_usd.is_negative()
        || recoverable_mass <= zero
    {
        return Err(DepRefusal::bridge_invalid(
            "deepening burden requires non-negative costs/capex and strictly positive recoverable tonnage",
        ));
    }
    let recoverable_st = recoverable_scale.convert_mass(recoverable_mass, UnitScale::ShortTon)?;
    let incremental_op = deep_op_usd_per_st.checked_sub(base_op_usd_per_st)?;
    let dev_unit = dev_capex_usd.checked_div(recoverable_st)?;
    let total = incremental_op.checked_add(dev_unit)?;
    let total_cents_half_even = total.round_half_even_scaled(2)?;
    Ok(DeepeningBurdenOutcome {
        incremental_operating_usd_per_st: incremental_op,
        development_unit_burden_usd_per_st: dev_unit,
        total_pre_discount_burden_usd_per_st: total,
        total_cents_half_even,
    })
}

/// Enforce all 5 `G-HALL-4-AGG` S-K 1300 reserve summary guard requirements (§14.5).
///
/// Missing or failing any requirement refuses with `FQUARRY-REF-111` (exit 3).
pub fn validate_ghall4_guard(input: &Sk1300GuardInput) -> Result<Ghall4Outcome, DepRefusal> {
    // 1. Specification basis per product category.
    if input.spec_bases.is_empty() {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: missing specification basis per product category",
        ));
    }
    for sb in &input.spec_bases {
        if sb.product_category.trim().is_empty()
            || sb.method_id.trim().is_empty()
            || sb.edition.trim().is_empty()
        {
            return Err(DepRefusal::ghall4_missing(
                "G-HALL-4-AGG: incomplete specification basis entry",
            ));
        }
    }

    // 2. FY-end ReservePriceBasis with freight basis.
    let Some(price_basis) = &input.fy_end_price_basis else {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: missing FY-end ReservePriceBasis",
        ));
    };
    if price_basis.fiscal_year_end.trim().is_empty()
        || price_basis.freight_basis.trim().is_empty()
        || price_basis.unit_price_usd_per_st <= DepRatio::from_int(0)
    {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: FY-end ReservePriceBasis requires date, positive price, and freight basis",
        ));
    }

    // 3. Owned-vs-leased tenure split.
    let Some(tenure) = &input.tenure_split else {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: missing owned-vs-leased tenure split",
        ));
    };
    if tenure.owned_bank_dry_st.is_negative()
        || tenure.leased_bank_dry_st.is_negative()
        || tenure
            .owned_bank_dry_st
            .checked_add(tenure.leased_bank_dry_st)?
            != tenure.total_bank_dry_st
    {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: owned-vs-leased tenure split does not reconcile to total",
        ));
    }

    // 4. 10% individual-property materiality check.
    let Some(mat) = &input.materiality_check else {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: missing 10% individual-property materiality check",
        ));
    };
    let expected_threshold = DepRatio::new(1, 10)?;
    if mat.threshold != expected_threshold
        || mat.property_share.is_negative()
        || mat.property_share > DepRatio::from_int(1)
    {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: materiality check requires 10% threshold and valid share in [0, 1]",
        ));
    }
    let individual_disclosure_required = mat.property_share >= mat.threshold;
    if individual_disclosure_required && !mat.individual_disclosure_provided {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: property share >= 10% requires individual property disclosure",
        ));
    }

    // 5. Non-claim S-K 1300 reserve disclosure guard MUST remain false (NONGOAL-6).
    if input.sk1300_disclosure_asserted {
        return Err(DepRefusal::ghall4_missing(
            "G-HALL-4-AGG: S-K 1300 reserve disclosure non-claim guard must remain false",
        ));
    }

    Ok(Ghall4Outcome {
        passed: true,
        individual_disclosure_required,
    })
}

/// Enforce permit envelope, maximum depth, statutory setback, and lease term hard masks (INV-DEP-3).
///
/// Any violation refuses with `FQUARRY-REF-801` (exit 3).
pub fn validate_rights_permit_mask(mask: &RightsPermitMask) -> Result<(), DepRefusal> {
    if !mask.permit_envelope_ok {
        return Err(DepRefusal::rights_or_setback(
            "extraction advance lies outside permitted envelope",
        ));
    }
    if mask.planned_depth_ft > mask.max_permitted_depth_ft {
        return Err(DepRefusal::rights_or_setback(format!(
            "planned depth {} ft exceeds permitted max depth {} ft",
            mask.planned_depth_ft, mask.max_permitted_depth_ft
        )));
    }
    if mask.setback_distance_ft < mask.min_statutory_setback_ft {
        return Err(DepRefusal::rights_or_setback(format!(
            "advance setback distance {} ft crosses statutory minimum setback {} ft",
            mask.setback_distance_ft, mask.min_statutory_setback_ft
        )));
    }
    if mask.advance_date_yyyymmdd > mask.lease_expiry_yyyymmdd {
        return Err(DepRefusal::rights_or_setback(format!(
            "advance date {} occurs after lease expiry {}",
            mask.advance_date_yyyymmdd, mask.lease_expiry_yyyymmdd
        )));
    }
    Ok(())
}

// ============================================================================
// Frozen fixture model and strict std-only TOML parser
// ============================================================================

/// Discriminator for the six `GATE-DEP-01` M0 cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DepCaseKind {
    LegacyScenario,
    KaAgg21,
    RoyaltyBasis,
    LayerProjection,
    KaAgg07,
    Ghall4AndRights,
}

impl DepCaseKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LegacyScenario => "legacy_scenario",
            Self::KaAgg21 => "ka_agg_21",
            Self::RoyaltyBasis => "royalty_basis",
            Self::LayerProjection => "layer_projection",
            Self::KaAgg07 => "ka_agg_07",
            Self::Ghall4AndRights => "ghall4_and_rights",
        }
    }

    pub fn parse(s: &str) -> Result<Self, DepRefusal> {
        match s {
            "legacy_scenario" => Ok(Self::LegacyScenario),
            "ka_agg_21" => Ok(Self::KaAgg21),
            "royalty_basis" => Ok(Self::RoyaltyBasis),
            "layer_projection" => Ok(Self::LayerProjection),
            "ka_agg_07" => Ok(Self::KaAgg07),
            "ghall4_and_rights" => Ok(Self::Ghall4AndRights),
            other => Err(DepRefusal::proof_failed(format!(
                "unknown case_kind `{other}`"
            ))),
        }
    }
}

/// Registered negative-control mutation stored inside a frozen fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlSpec {
    pub control_id: String,
    pub mutation: String,
    pub expected_refusal_code: String,
    pub expected_exit_code: u8,
    pub anchor: String,
    pub rationale: String,
}

/// Recoverable-tonnage mutation point for `DEP-05` (`KA-AGG-07`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoverableMutationExpectation {
    pub recoverable_mst: DepRatio,
    pub recoverable_dry_st: DepRatio,
    pub burden_usd_per_st: DepRatio,
    pub burden_display_usd_per_st: String,
    pub burden_cents_half_even: i128,
}

/// Boxed payload for `DepCaseData::KaAgg21` to keep enum size compact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg21Data {
    pub horizon_id: String,
    pub expected_s26_schedule: FeasibleScheduleRef,
    pub projection_schedule: FeasibleScheduleRef,
    pub blend_spec_min_c117: DepRatio,
    pub blend_spec_max_c117: DepRatio,
    pub source_a: BlendSource,
    pub source_b: BlendSource,
    pub market_cap_dry_st: DepRatio,
    pub market_basis: ReserveMassBasis,
    pub site_north_offer_dry_st: DepRatio,
    pub site_south_offer_dry_st: DepRatio,
    pub tranche_bank_dry_st: DepRatio,
    pub tranche_feed_dry_st: DepRatio,
    pub tranche_bank_basis: ReserveMassBasis,
    pub tranche_feed_basis: ReserveMassBasis,
    pub tranche_base_margin_usd_per_st: DepRatio,
    pub tranche_base_margin_cents: i128,
    pub royalty_increase_usd_per_st: DepRatio,
    pub royalty_increase_cents: i128,
    pub rights_opening_bank_dry_st: DepRatio,
    pub rights_acquired: RightsHorizonEvent,
    pub rights_divested: RightsHorizonEvent,
    pub expected_source_a_alone_qualifies: bool,
    pub expected_source_b_alone_qualifies: bool,
    pub expected_source_a_alone_yield: DepRatio,
    pub expected_source_b_alone_yield: DepRatio,
    pub expected_blend_c117: DepRatio,
    pub expected_blend_qualifies: bool,
    pub expected_blend_yield_dry_st: DepRatio,
    pub expected_without_comp_a_yield: DepRatio,
    pub expected_without_comp_b_yield: DepRatio,
    pub expected_shared_market_absorbed: DepRatio,
    pub expected_baseline_layer5: DepRatio,
    pub expected_mutated_margin: DepRatio,
    pub expected_mutated_margin_cents: i128,
    pub expected_mutated_layer5: DepRatio,
    pub expected_bank_unchanged: DepRatio,
    pub expected_rights_closing: DepRatio,
    pub expected_schedule_matches: bool,
}

/// Typed case payload decoded from one frozen `gate-dep-01/*.toml` fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DepCaseData {
    LegacyScenario {
        volume_bank_yd3: DepRatio,
        bank_density_st_per_yd3: DepRatio,
        mass_unit_scale: UnitScale,
        basis: ReserveMassBasis,
        source_layer: ReserveLayer,
        masks: Vec<BridgeMask>,
        expected_gross_mst: DepRatio,
        expected_gross_dry_st: DepRatio,
        expected_additive_sum_losses: DepRatio,
        expected_additive_remaining_mst: DepRatio,
        expected_additive_remaining_dry_st: DepRatio,
        expected_additive_display_mst: String,
        expected_mult_share: DepRatio,
        expected_mult_share_display_pct: String,
        expected_mult_remaining_mst: DepRatio,
        expected_mult_remaining_dry_st: DepRatio,
        expected_mult_display_mst: String,
        expected_gap_mst: DepRatio,
        expected_gap_dry_st: DepRatio,
        expected_gap_display_mst: String,
        expected_scenario_diagnostic: bool,
        expected_populates_layers_5_to_7: bool,
    },
    KaAgg21(Box<KaAgg21Data>),
    RoyaltyBasis {
        flow_basis: RoyaltyBearingFlowBasis,
        royalties_usd_m: DepRatio,
        shipments_mst: DepRatio,
        stripping_usd_m: DepRatio,
        sensitivity_share_low: DepRatio,
        sensitivity_share_high: DepRatio,
        mutated_leased_reserve_share: DepRatio,
        expected_exact_royalty_rate: DepRatio,
        expected_headline_rounded_rate: DepRatio,
        expected_headline_display: String,
        expected_rounded_s20: DepRatio,
        expected_rounded_s20_display: String,
        expected_rounded_s60: DepRatio,
        expected_rounded_s60_display: String,
        expected_exact_s20_diag: DepRatio,
        expected_exact_s60_diag: DepRatio,
        expected_stripping_diag: DepRatio,
        expected_stripping_display: String,
        expected_stripping_is_diag: bool,
        expected_stripping_is_unit_cost: bool,
    },
    LayerProjection {
        opening_bank_dry_st: DepRatio,
        opening_saleable_yield: DepRatio,
        extracted_bank_dry_st: DepRatio,
        revised_saleable_yield: DepRatio,
        revision_cause: ReserveRevisionCause,
        bank_layer: ReserveLayer,
        bank_basis: ReserveMassBasis,
        saleable_layer: ReserveLayer,
        saleable_basis: ReserveMassBasis,
        custody_quantum_st: DepRatio,
        expected_opening_bank: DepRatio,
        expected_bank_debit: DepRatio,
        expected_closing_bank: DepRatio,
        expected_opening_saleable: DepRatio,
        expected_saleable_extracted: DepRatio,
        expected_saleable_signed_revision: DepRatio,
        expected_closing_saleable: DepRatio,
        expected_bank_debit_quanta: i128,
        expected_custody_credit_quanta: i128,
        expected_independent_custody_closed: bool,
    },
    KaAgg07 {
        base_haul_pumping_usd_per_st: DepRatio,
        base_haul_pumping_cents: i128,
        deepened_haul_pumping_usd_per_st: DepRatio,
        deepened_haul_pumping_cents: i128,
        development_capex_usd: DepRatio,
        development_capex_cents: i128,
        recoverable_tonnage_st: DepRatio,
        recoverable_tonnage_mst: DepRatio,
        tonnage_basis: ReserveMassBasis,
        currency: String,
        freight_basis: String,
        expected_incremental_op: DepRatio,
        expected_incremental_op_cents: i128,
        expected_dev_unit_burden: DepRatio,
        expected_dev_unit_burden_cents: i128,
        expected_total_burden: DepRatio,
        expected_total_burden_display: String,
        expected_total_burden_cents: i128,
        expected_mutations: Vec<RecoverableMutationExpectation>,
    },
    Ghall4AndRights {
        property_id: String,
        basis: ReserveMassBasis,
        guard_input: Sk1300GuardInput,
        rights_mask: RightsPermitMask,
        custody_quantum_st: DepRatio,
        advances_dry_st: Vec<DepRatio>,
        expected_ghall4_passed: bool,
        expected_rights_masks_passed: bool,
        expected_individual_disclosure_required: bool,
        expected_total_bank_debit_dry_st: DepRatio,
        expected_total_bank_debit_quanta: i128,
        expected_total_custody_credit_quanta: i128,
        expected_independent_custody_closed: bool,
    },
}

/// Complete parsed fixture from `crates/fquarry-verify/fixtures/known_answers/gate-dep-01/*.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub case_kind: DepCaseKind,
    pub title: String,
    pub synthetic: bool,
    pub anchor: String,
    pub derivation: String,
    pub fixture_digest: WireDigest,
    pub data: DepCaseData,
    pub negative_controls: Vec<NegativeControlSpec>,
}

// ============================================================================
// Strict minimal TOML document parser (zero external crate dependencies)
// ============================================================================

#[derive(Clone, Debug)]
enum TomlVal {
    Str(String),
    Bool(bool),
    Int(i128),
    StrArray(Vec<String>),
}

#[derive(Clone, Debug, Default)]
struct ParsedToml {
    top: BTreeMap<String, TomlVal>,
    tables: BTreeMap<String, BTreeMap<String, TomlVal>>,
    arrays: BTreeMap<String, Vec<BTreeMap<String, TomlVal>>>,
}

fn parse_quoted_string(raw: &str) -> Result<String, DepRefusal> {
    if raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2 {
        return Ok(raw[1..raw.len() - 1].to_string());
    }
    if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2 {
        let inner = &raw[1..raw.len() - 1];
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
                        return Err(DepRefusal::proof_failed(format!(
                            "unsupported TOML escape `\\{other}`"
                        )));
                    }
                    None => {
                        return Err(DepRefusal::proof_failed(
                            "unterminated TOML escape sequence",
                        ));
                    }
                }
            } else {
                out.push(ch);
            }
        }
        return Ok(out);
    }
    Err(DepRefusal::proof_failed(format!(
        "expected quoted TOML string, got `{raw}`"
    )))
}

fn strip_inline_comment(val: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (idx, ch) in val.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && ch == '\\' {
            escaped = true;
            continue;
        }
        if !in_double && ch == '\'' {
            in_single = !in_single;
            continue;
        }
        if !in_single && ch == '"' {
            in_double = !in_double;
            continue;
        }
        if !in_single && !in_double && ch == '#' {
            return val[..idx].trim_end();
        }
    }
    val.trim_end()
}

fn parse_str_array(raw: &str) -> Result<Vec<String>, DepRefusal> {
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| DepRefusal::proof_failed(format!("invalid TOML array `{raw}`")))?
        .trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let mut items = Vec::new();
    let mut start = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (idx, ch) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double && ch == '\\' {
            escaped = true;
            continue;
        }
        if !in_double && ch == '\'' {
            in_single = !in_single;
        } else if !in_single && ch == '"' {
            in_double = !in_double;
        } else if !in_single && !in_double && ch == ',' {
            let item = inner[start..idx].trim();
            if !item.is_empty() {
                items.push(parse_quoted_string(item)?);
            }
            start = idx + 1;
        }
    }
    if in_single || in_double {
        return Err(DepRefusal::proof_failed(format!(
            "unterminated string inside TOML array `{raw}`"
        )));
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        items.push(parse_quoted_string(tail)?);
    }
    Ok(items)
}

fn parse_toml_value(raw: &str) -> Result<TomlVal, DepRefusal> {
    let val = strip_inline_comment(raw.trim());
    if val == "true" {
        return Ok(TomlVal::Bool(true));
    }
    if val == "false" {
        return Ok(TomlVal::Bool(false));
    }
    if val.starts_with('[') && val.ends_with(']') {
        return Ok(TomlVal::StrArray(parse_str_array(val)?));
    }
    if (val.starts_with('"') && val.ends_with('"'))
        || (val.starts_with('\'') && val.ends_with('\''))
    {
        return Ok(TomlVal::Str(parse_quoted_string(val)?));
    }
    if let Ok(int_val) = val.parse::<i128>() {
        return Ok(TomlVal::Int(int_val));
    }
    Err(DepRefusal::proof_failed(format!(
        "unsupported TOML scalar `{val}` (floats and unquoted tokens are refused)"
    )))
}

fn parse_minimal_toml(raw: &str, source_label: &str) -> Result<ParsedToml, DepRefusal> {
    enum Target {
        Top,
        Table(String),
        ArrayElem(String, usize),
    }

    let mut doc = ParsedToml::default();
    let mut target = Target::Top;
    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        i += 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            let name = line[2..line.len() - 2].trim().to_string();
            if name.is_empty() {
                return Err(DepRefusal::proof_failed(format!(
                    "{source_label}: empty TOML array table header"
                )));
            }
            let arr = doc.arrays.entry(name.clone()).or_default();
            arr.push(BTreeMap::new());
            target = Target::ArrayElem(name, arr.len() - 1);
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            if name.is_empty() {
                return Err(DepRefusal::proof_failed(format!(
                    "{source_label}: empty TOML table header"
                )));
            }
            doc.tables.entry(name.clone()).or_default();
            target = Target::Table(name);
            continue;
        }
        let Some((k_raw, v_raw)) = line.split_once('=') else {
            return Err(DepRefusal::proof_failed(format!(
                "{source_label}: invalid TOML line `{line}`"
            )));
        };
        let key = k_raw.trim().to_string();
        if key.is_empty() {
            return Err(DepRefusal::proof_failed(format!(
                "{source_label}: empty TOML key on line `{line}`"
            )));
        }
        let v_trimmed = v_raw.trim();
        let value = if let Some(rest) = v_trimmed.strip_prefix("\"\"\"") {
            if let Some(single_line) = rest.strip_suffix("\"\"\"") {
                TomlVal::Str(single_line.to_string())
            } else {
                let mut buf = String::new();
                if !rest.is_empty() {
                    buf.push_str(rest);
                    buf.push('\n');
                }
                let mut closed = false;
                while i < lines.len() {
                    let ml = lines[i];
                    i += 1;
                    if let Some(before_end) = ml.trim_end().strip_suffix("\"\"\"") {
                        buf.push_str(before_end);
                        closed = true;
                        break;
                    }
                    buf.push_str(ml);
                    buf.push('\n');
                }
                if !closed {
                    return Err(DepRefusal::proof_failed(format!(
                        "{source_label}: unterminated multiline string for key `{key}`"
                    )));
                }
                TomlVal::Str(buf)
            }
        } else {
            parse_toml_value(v_trimmed)?
        };

        let map = match &target {
            Target::Top => &mut doc.top,
            Target::Table(name) => doc.tables.entry(name.clone()).or_default(),
            Target::ArrayElem(name, idx) => &mut doc.arrays.get_mut(name).unwrap()[*idx],
        };
        if map.insert(key.clone(), value).is_some() {
            return Err(DepRefusal::proof_failed(format!(
                "{source_label}: duplicate TOML key `{key}`"
            )));
        }
    }

    Ok(doc)
}

fn take_str(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<String, DepRefusal> {
    match map.remove(key) {
        Some(TomlVal::Str(s)) => Ok(s),
        Some(_) => Err(DepRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected string"
        ))),
        None => Err(DepRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_bool(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<bool, DepRefusal> {
    match map.remove(key) {
        Some(TomlVal::Bool(b)) => Ok(b),
        Some(_) => Err(DepRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected bool"
        ))),
        None => Err(DepRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_i128(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<i128, DepRefusal> {
    match map.remove(key) {
        Some(TomlVal::Int(v)) => Ok(v),
        Some(_) => Err(DepRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected integer"
        ))),
        None => Err(DepRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_u64(map: &mut BTreeMap<String, TomlVal>, key: &str, ctx: &str) -> Result<u64, DepRefusal> {
    let v = take_i128(map, key, ctx)?;
    u64::try_from(v).map_err(|_| {
        DepRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u64 range"))
    })
}

fn take_u32(map: &mut BTreeMap<String, TomlVal>, key: &str, ctx: &str) -> Result<u32, DepRefusal> {
    let v = take_i128(map, key, ctx)?;
    u32::try_from(v).map_err(|_| {
        DepRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u32 range"))
    })
}

fn take_u8(map: &mut BTreeMap<String, TomlVal>, key: &str, ctx: &str) -> Result<u8, DepRefusal> {
    let v = take_i128(map, key, ctx)?;
    u8::try_from(v).map_err(|_| {
        DepRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u8 range"))
    })
}

fn take_ratio(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<DepRatio, DepRefusal> {
    let s = take_str(map, key, ctx)?;
    DepRatio::parse_canonical_json(&s)
        .map_err(|e| DepRefusal::proof_failed(format!("{ctx}: key `{key}`: {}", e.detail)))
}

fn take_str_array(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<Vec<String>, DepRefusal> {
    match map.remove(key) {
        Some(TomlVal::StrArray(v)) => Ok(v),
        Some(_) => Err(DepRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected string array"
        ))),
        None => Err(DepRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn ensure_empty_map(map: &BTreeMap<String, TomlVal>, ctx: &str) -> Result<(), DepRefusal> {
    if let Some(extra) = map.keys().next() {
        return Err(DepRefusal::proof_failed(format!(
            "{ctx}: unknown key `{extra}`"
        )));
    }
    Ok(())
}

/// Strictly decode one `GATE-DEP-01` fixture TOML string.
pub fn parse_fixture_toml(raw: &str, source_label: &str) -> Result<DepFixture, DepRefusal> {
    let mut doc = parse_minimal_toml(raw, source_label)?;
    let fixture_digest = blake3_wire_digest(raw.as_bytes());

    let schema = take_str(&mut doc.top, "schema", source_label)?;
    if schema != DEP_FIXTURE_SCHEMA_V1 {
        return Err(DepRefusal::proof_failed(format!(
            "{source_label}: unexpected schema `{schema}`; expected `{DEP_FIXTURE_SCHEMA_V1}`"
        )));
    }
    let case_id = take_str(&mut doc.top, "case_id", source_label)?;
    let step_id = take_str(&mut doc.top, "step_id", source_label)?;
    let case_kind = DepCaseKind::parse(&take_str(&mut doc.top, "case_kind", source_label)?)?;
    let title = take_str(&mut doc.top, "title", source_label)?;
    let synthetic = take_bool(&mut doc.top, "synthetic", source_label)?;
    let anchor = take_str(&mut doc.top, "anchor", source_label)?;
    let derivation = take_str(&mut doc.top, "derivation", source_label)?;
    ensure_empty_map(&doc.top, source_label)?;

    let mut inp = doc.tables.remove("inputs").ok_or_else(|| {
        DepRefusal::proof_failed(format!("{source_label}: missing [inputs] table"))
    })?;
    let mut exp = doc.tables.remove("expected").ok_or_else(|| {
        DepRefusal::proof_failed(format!("{source_label}: missing [expected] table"))
    })?;
    if let Some(extra_tbl) = doc.tables.keys().next() {
        return Err(DepRefusal::proof_failed(format!(
            "{source_label}: unexpected TOML table `[{extra_tbl}]`"
        )));
    }

    let neg_rows = doc.arrays.remove("negative_controls").unwrap_or_default();
    let mut negative_controls = Vec::with_capacity(neg_rows.len());
    for mut row in neg_rows {
        let nc_ctx = format!("{source_label}[[negative_controls]]");
        let control_id = take_str(&mut row, "control_id", &nc_ctx)?;
        let mutation = take_str(&mut row, "mutation", &nc_ctx)?;
        let expected_refusal_code = take_str(&mut row, "expected_refusal_code", &nc_ctx)?;
        let expected_exit_code = take_u8(&mut row, "expected_exit_code", &nc_ctx)?;
        let nc_anchor = take_str(&mut row, "anchor", &nc_ctx)?;
        let rationale = take_str(&mut row, "rationale", &nc_ctx)?;
        ensure_empty_map(&row, &nc_ctx)?;
        negative_controls.push(NegativeControlSpec {
            control_id,
            mutation,
            expected_refusal_code,
            expected_exit_code,
            anchor: nc_anchor,
            rationale,
        });
    }

    let data = match case_kind {
        DepCaseKind::LegacyScenario => {
            let mask_rows = doc.arrays.remove("inputs.masks").ok_or_else(|| {
                DepRefusal::proof_failed(format!("{source_label}: missing [[inputs.masks]]"))
            })?;
            let mut masks = Vec::with_capacity(mask_rows.len());
            for mut mr in mask_rows {
                let m_ctx = format!("{source_label}[[inputs.masks]]");
                let mask_id = take_str(&mut mr, "mask_id", &m_ctx)?;
                let loss_fraction = take_ratio(&mut mr, "loss_fraction", &m_ctx)?;
                let basis = ReserveMassBasis::parse(&take_str(&mut mr, "basis", &m_ctx)?)?;
                ensure_empty_map(&mr, &m_ctx)?;
                masks.push(BridgeMask {
                    mask_id,
                    loss_fraction,
                    basis,
                });
            }
            let out = DepCaseData::LegacyScenario {
                volume_bank_yd3: take_ratio(&mut inp, "volume_bank_yd3", source_label)?,
                bank_density_st_per_yd3: take_ratio(
                    &mut inp,
                    "bank_density_st_per_yd3",
                    source_label,
                )?,
                mass_unit_scale: UnitScale::parse(&take_str(
                    &mut inp,
                    "mass_unit_scale",
                    source_label,
                )?)?,
                basis: ReserveMassBasis::parse(&take_str(&mut inp, "basis", source_label)?)?,
                source_layer: ReserveLayer::parse(&take_str(
                    &mut inp,
                    "source_layer",
                    source_label,
                )?)?,
                masks,
                expected_gross_mst: take_ratio(&mut exp, "gross_in_place_mst", source_label)?,
                expected_gross_dry_st: take_ratio(&mut exp, "gross_in_place_dry_st", source_label)?,
                expected_additive_sum_losses: take_ratio(
                    &mut exp,
                    "additive_sum_losses",
                    source_label,
                )?,
                expected_additive_remaining_mst: take_ratio(
                    &mut exp,
                    "additive_remaining_mst",
                    source_label,
                )?,
                expected_additive_remaining_dry_st: take_ratio(
                    &mut exp,
                    "additive_remaining_dry_st",
                    source_label,
                )?,
                expected_additive_display_mst: take_str(
                    &mut exp,
                    "additive_display_mst",
                    source_label,
                )?,
                expected_mult_share: take_ratio(&mut exp, "multiplicative_share", source_label)?,
                expected_mult_share_display_pct: take_str(
                    &mut exp,
                    "multiplicative_share_display_pct",
                    source_label,
                )?,
                expected_mult_remaining_mst: take_ratio(
                    &mut exp,
                    "multiplicative_remaining_mst",
                    source_label,
                )?,
                expected_mult_remaining_dry_st: take_ratio(
                    &mut exp,
                    "multiplicative_remaining_dry_st",
                    source_label,
                )?,
                expected_mult_display_mst: take_str(
                    &mut exp,
                    "multiplicative_display_mst",
                    source_label,
                )?,
                expected_gap_mst: take_ratio(&mut exp, "gap_mst", source_label)?,
                expected_gap_dry_st: take_ratio(&mut exp, "gap_dry_st", source_label)?,
                expected_gap_display_mst: take_str(&mut exp, "gap_display_mst", source_label)?,
                expected_scenario_diagnostic: take_bool(
                    &mut exp,
                    "scenario_diagnostic",
                    source_label,
                )?,
                expected_populates_layers_5_to_7: take_bool(
                    &mut exp,
                    "populates_layers_5_to_7",
                    source_label,
                )?,
            };
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        DepCaseKind::KaAgg21 => {
            let blend_basis =
                ReserveMassBasis::parse(&take_str(&mut inp, "blend_basis", source_label)?)?;
            let source_a = BlendSource {
                source_id: take_str(&mut inp, "source_a_id", source_label)?,
                dry_st: take_ratio(&mut inp, "source_a_dry_st", source_label)?,
                c117_fines: take_ratio(&mut inp, "source_a_c117", source_label)?,
                basis: blend_basis,
            };
            let source_b = BlendSource {
                source_id: take_str(&mut inp, "source_b_id", source_label)?,
                dry_st: take_ratio(&mut inp, "source_b_dry_st", source_label)?,
                c117_fines: take_ratio(&mut inp, "source_b_c117", source_label)?,
                basis: blend_basis,
            };
            let rights_acquired = RightsHorizonEvent {
                parcel_id: ParcelRightId(take_str(
                    &mut inp,
                    "rights_acquired_parcel_id",
                    source_label,
                )?),
                bank_dry_st: take_ratio(&mut inp, "rights_acquired_bank_dry_st", source_label)?,
            };
            let rights_divested = RightsHorizonEvent {
                parcel_id: ParcelRightId(take_str(
                    &mut inp,
                    "rights_divested_parcel_id",
                    source_label,
                )?),
                bank_dry_st: take_ratio(&mut inp, "rights_divested_bank_dry_st", source_label)?,
            };
            let out = DepCaseData::KaAgg21(Box::new(KaAgg21Data {
                horizon_id: take_str(&mut inp, "horizon_id", source_label)?,
                expected_s26_schedule: FeasibleScheduleRef(take_str(
                    &mut inp,
                    "expected_s26_schedule_ref",
                    source_label,
                )?),
                projection_schedule: FeasibleScheduleRef(take_str(
                    &mut inp,
                    "projection_schedule_ref",
                    source_label,
                )?),
                blend_spec_min_c117: take_ratio(&mut inp, "blend_spec_min_c117", source_label)?,
                blend_spec_max_c117: take_ratio(&mut inp, "blend_spec_max_c117", source_label)?,
                source_a,
                source_b,
                market_cap_dry_st: take_ratio(&mut inp, "market_cap_dry_st", source_label)?,
                market_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "market_basis",
                    source_label,
                )?)?,
                site_north_offer_dry_st: take_ratio(
                    &mut inp,
                    "site_north_offer_dry_st",
                    source_label,
                )?,
                site_south_offer_dry_st: take_ratio(
                    &mut inp,
                    "site_south_offer_dry_st",
                    source_label,
                )?,
                tranche_bank_dry_st: take_ratio(&mut inp, "tranche_bank_dry_st", source_label)?,
                tranche_feed_dry_st: take_ratio(&mut inp, "tranche_feed_dry_st", source_label)?,
                tranche_bank_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "tranche_bank_basis",
                    source_label,
                )?)?,
                tranche_feed_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "tranche_feed_basis",
                    source_label,
                )?)?,
                tranche_base_margin_usd_per_st: take_ratio(
                    &mut inp,
                    "tranche_base_margin_usd_per_st",
                    source_label,
                )?,
                tranche_base_margin_cents: take_i128(
                    &mut inp,
                    "tranche_base_margin_cents",
                    source_label,
                )?,
                royalty_increase_usd_per_st: take_ratio(
                    &mut inp,
                    "royalty_increase_usd_per_st",
                    source_label,
                )?,
                royalty_increase_cents: take_i128(
                    &mut inp,
                    "royalty_increase_cents",
                    source_label,
                )?,
                rights_opening_bank_dry_st: take_ratio(
                    &mut inp,
                    "rights_opening_bank_dry_st",
                    source_label,
                )?,
                rights_acquired,
                rights_divested,
                expected_source_a_alone_qualifies: take_bool(
                    &mut exp,
                    "source_a_alone_qualifies",
                    source_label,
                )?,
                expected_source_b_alone_qualifies: take_bool(
                    &mut exp,
                    "source_b_alone_qualifies",
                    source_label,
                )?,
                expected_source_a_alone_yield: take_ratio(
                    &mut exp,
                    "source_a_alone_yield_dry_st",
                    source_label,
                )?,
                expected_source_b_alone_yield: take_ratio(
                    &mut exp,
                    "source_b_alone_yield_dry_st",
                    source_label,
                )?,
                expected_blend_c117: take_ratio(&mut exp, "blend_c117", source_label)?,
                expected_blend_qualifies: take_bool(&mut exp, "blend_qualifies", source_label)?,
                expected_blend_yield_dry_st: take_ratio(
                    &mut exp,
                    "blend_yield_dry_st",
                    source_label,
                )?,
                expected_without_comp_a_yield: take_ratio(
                    &mut exp,
                    "without_complement_a_yield_dry_st",
                    source_label,
                )?,
                expected_without_comp_b_yield: take_ratio(
                    &mut exp,
                    "without_complement_b_yield_dry_st",
                    source_label,
                )?,
                expected_shared_market_absorbed: take_ratio(
                    &mut exp,
                    "shared_market_absorbed_dry_st",
                    source_label,
                )?,
                expected_baseline_layer5: take_ratio(
                    &mut exp,
                    "baseline_layer5_dry_st",
                    source_label,
                )?,
                expected_mutated_margin: take_ratio(
                    &mut exp,
                    "mutated_margin_usd_per_st",
                    source_label,
                )?,
                expected_mutated_margin_cents: take_i128(
                    &mut exp,
                    "mutated_margin_cents",
                    source_label,
                )?,
                expected_mutated_layer5: take_ratio(
                    &mut exp,
                    "mutated_layer5_dry_st",
                    source_label,
                )?,
                expected_bank_unchanged: take_ratio(
                    &mut exp,
                    "bank_unchanged_dry_st",
                    source_label,
                )?,
                expected_rights_closing: take_ratio(
                    &mut exp,
                    "rights_closing_bank_dry_st",
                    source_label,
                )?,
                expected_schedule_matches: take_bool(
                    &mut exp,
                    "schedule_identity_matches",
                    source_label,
                )?,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        DepCaseKind::RoyaltyBasis => {
            let scope_raw = take_str_array(&mut inp, "contract_scope", source_label)?;
            let flow_basis = RoyaltyBearingFlowBasis {
                contract_scope: scope_raw.into_iter().map(ParcelRightId).collect(),
                period: TimeWindow {
                    start_utc: take_str(&mut inp, "period_start_utc", source_label)?,
                    end_utc: take_str(&mut inp, "period_end_utc", source_label)?,
                },
                shipments: ClaimId(take_str(&mut inp, "shipments_claim_id", source_label)?),
                royalty_bearing_shipments: ClaimId(take_str(
                    &mut inp,
                    "royalty_bearing_shipments_claim_id",
                    source_label,
                )?),
                cash_basis: RoyaltyTermsRef(take_str(&mut inp, "cash_basis_ref", source_label)?),
                denominator_kind: RoyaltyDenominatorKind::parse(&take_str(
                    &mut inp,
                    "denominator_kind",
                    source_label,
                )?)?,
            };
            let out = DepCaseData::RoyaltyBasis {
                flow_basis,
                royalties_usd_m: take_ratio(&mut inp, "royalties_usd_m", source_label)?,
                shipments_mst: take_ratio(&mut inp, "shipments_mst", source_label)?,
                stripping_usd_m: take_ratio(&mut inp, "stripping_usd_m", source_label)?,
                sensitivity_share_low: take_ratio(&mut inp, "sensitivity_share_low", source_label)?,
                sensitivity_share_high: take_ratio(
                    &mut inp,
                    "sensitivity_share_high",
                    source_label,
                )?,
                mutated_leased_reserve_share: take_ratio(
                    &mut inp,
                    "mutated_leased_reserve_share",
                    source_label,
                )?,
                expected_exact_royalty_rate: take_ratio(
                    &mut exp,
                    "exact_royalty_rate_usd_per_st",
                    source_label,
                )?,
                expected_headline_rounded_rate: take_ratio(
                    &mut exp,
                    "headline_rounded_rate_usd_per_st",
                    source_label,
                )?,
                expected_headline_display: take_str(
                    &mut exp,
                    "headline_display_usd_per_st",
                    source_label,
                )?,
                expected_rounded_s20: take_ratio(
                    &mut exp,
                    "rounded_sensitivity_s20_usd_per_st",
                    source_label,
                )?,
                expected_rounded_s20_display: take_str(
                    &mut exp,
                    "rounded_sensitivity_s20_display",
                    source_label,
                )?,
                expected_rounded_s60: take_ratio(
                    &mut exp,
                    "rounded_sensitivity_s60_usd_per_st",
                    source_label,
                )?,
                expected_rounded_s60_display: take_str(
                    &mut exp,
                    "rounded_sensitivity_s60_display",
                    source_label,
                )?,
                expected_exact_s20_diag: take_ratio(
                    &mut exp,
                    "exact_sensitivity_s20_diagnostic",
                    source_label,
                )?,
                expected_exact_s60_diag: take_ratio(
                    &mut exp,
                    "exact_sensitivity_s60_diagnostic",
                    source_label,
                )?,
                expected_stripping_diag: take_ratio(
                    &mut exp,
                    "stripping_diagnostic_usd_per_st",
                    source_label,
                )?,
                expected_stripping_display: take_str(
                    &mut exp,
                    "stripping_display_usd_per_st",
                    source_label,
                )?,
                expected_stripping_is_diag: take_bool(
                    &mut exp,
                    "stripping_is_shipment_denominator_diagnostic",
                    source_label,
                )?,
                expected_stripping_is_unit_cost: take_bool(
                    &mut exp,
                    "stripping_is_unit_production_cost",
                    source_label,
                )?,
            };
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        DepCaseKind::LayerProjection => {
            let out = DepCaseData::LayerProjection {
                opening_bank_dry_st: take_ratio(&mut inp, "opening_bank_dry_st", source_label)?,
                opening_saleable_yield: take_ratio(
                    &mut inp,
                    "opening_saleable_yield",
                    source_label,
                )?,
                extracted_bank_dry_st: take_ratio(&mut inp, "extracted_bank_dry_st", source_label)?,
                revised_saleable_yield: take_ratio(
                    &mut inp,
                    "revised_saleable_yield",
                    source_label,
                )?,
                revision_cause: ReserveRevisionCause::parse(&take_str(
                    &mut inp,
                    "revision_cause",
                    source_label,
                )?)?,
                bank_layer: ReserveLayer::parse(&take_str(&mut inp, "bank_layer", source_label)?)?,
                bank_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "bank_basis",
                    source_label,
                )?)?,
                saleable_layer: ReserveLayer::parse(&take_str(
                    &mut inp,
                    "saleable_layer",
                    source_label,
                )?)?,
                saleable_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "saleable_basis",
                    source_label,
                )?)?,
                custody_quantum_st: take_ratio(&mut inp, "custody_quantum_st", source_label)?,
                expected_opening_bank: take_ratio(&mut exp, "opening_bank_dry_st", source_label)?,
                expected_bank_debit: take_ratio(&mut exp, "bank_debit_dry_st", source_label)?,
                expected_closing_bank: take_ratio(&mut exp, "closing_bank_dry_st", source_label)?,
                expected_opening_saleable: take_ratio(
                    &mut exp,
                    "opening_saleable_equiv_dry_st",
                    source_label,
                )?,
                expected_saleable_extracted: take_ratio(
                    &mut exp,
                    "saleable_extracted_equiv_dry_st",
                    source_label,
                )?,
                expected_saleable_signed_revision: take_ratio(
                    &mut exp,
                    "saleable_signed_revision_dry_st",
                    source_label,
                )?,
                expected_closing_saleable: take_ratio(
                    &mut exp,
                    "closing_saleable_equiv_dry_st",
                    source_label,
                )?,
                expected_bank_debit_quanta: take_i128(
                    &mut exp,
                    "bank_debit_custody_quanta",
                    source_label,
                )?,
                expected_custody_credit_quanta: take_i128(
                    &mut exp,
                    "custody_credit_quanta",
                    source_label,
                )?,
                expected_independent_custody_closed: take_bool(
                    &mut exp,
                    "independent_custody_closed",
                    source_label,
                )?,
            };
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        DepCaseKind::KaAgg07 => {
            let mut_rows = doc
                .arrays
                .remove("expected.recoverable_mutations")
                .ok_or_else(|| {
                    DepRefusal::proof_failed(format!(
                        "{source_label}: missing [[expected.recoverable_mutations]]"
                    ))
                })?;
            let mut expected_mutations = Vec::with_capacity(mut_rows.len());
            for mut mr in mut_rows {
                let m_ctx = format!("{source_label}[[expected.recoverable_mutations]]");
                expected_mutations.push(RecoverableMutationExpectation {
                    recoverable_mst: take_ratio(&mut mr, "recoverable_mst", &m_ctx)?,
                    recoverable_dry_st: take_ratio(&mut mr, "recoverable_dry_st", &m_ctx)?,
                    burden_usd_per_st: take_ratio(&mut mr, "burden_usd_per_st", &m_ctx)?,
                    burden_display_usd_per_st: take_str(
                        &mut mr,
                        "burden_display_usd_per_st",
                        &m_ctx,
                    )?,
                    burden_cents_half_even: take_i128(&mut mr, "burden_cents_half_even", &m_ctx)?,
                });
                ensure_empty_map(&mr, &m_ctx)?;
            }
            let out = DepCaseData::KaAgg07 {
                base_haul_pumping_usd_per_st: take_ratio(
                    &mut inp,
                    "base_haul_pumping_usd_per_st",
                    source_label,
                )?,
                base_haul_pumping_cents: take_i128(
                    &mut inp,
                    "base_haul_pumping_cents",
                    source_label,
                )?,
                deepened_haul_pumping_usd_per_st: take_ratio(
                    &mut inp,
                    "deepened_haul_pumping_usd_per_st",
                    source_label,
                )?,
                deepened_haul_pumping_cents: take_i128(
                    &mut inp,
                    "deepened_haul_pumping_cents",
                    source_label,
                )?,
                development_capex_usd: take_ratio(&mut inp, "development_capex_usd", source_label)?,
                development_capex_cents: take_i128(
                    &mut inp,
                    "development_capex_cents",
                    source_label,
                )?,
                recoverable_tonnage_st: take_ratio(
                    &mut inp,
                    "recoverable_tonnage_st",
                    source_label,
                )?,
                recoverable_tonnage_mst: take_ratio(
                    &mut inp,
                    "recoverable_tonnage_mst",
                    source_label,
                )?,
                tonnage_basis: ReserveMassBasis::parse(&take_str(
                    &mut inp,
                    "tonnage_basis",
                    source_label,
                )?)?,
                currency: take_str(&mut inp, "currency", source_label)?,
                freight_basis: take_str(&mut inp, "freight_basis", source_label)?,
                expected_incremental_op: take_ratio(
                    &mut exp,
                    "incremental_operating_usd_per_st",
                    source_label,
                )?,
                expected_incremental_op_cents: take_i128(
                    &mut exp,
                    "incremental_operating_cents",
                    source_label,
                )?,
                expected_dev_unit_burden: take_ratio(
                    &mut exp,
                    "development_unit_burden_usd_per_st",
                    source_label,
                )?,
                expected_dev_unit_burden_cents: take_i128(
                    &mut exp,
                    "development_unit_burden_cents",
                    source_label,
                )?,
                expected_total_burden: take_ratio(
                    &mut exp,
                    "total_pre_discount_burden_usd_per_st",
                    source_label,
                )?,
                expected_total_burden_display: take_str(
                    &mut exp,
                    "total_pre_discount_burden_display",
                    source_label,
                )?,
                expected_total_burden_cents: take_i128(
                    &mut exp,
                    "total_pre_discount_burden_cents",
                    source_label,
                )?,
                expected_mutations,
            };
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        DepCaseKind::Ghall4AndRights => {
            let guard_input = Sk1300GuardInput {
                spec_bases: vec![ProductSpecBasis {
                    product_category: take_str(&mut inp, "spec_product_category", source_label)?,
                    method_id: take_str(&mut inp, "spec_method_id", source_label)?,
                    edition: take_str(&mut inp, "spec_edition", source_label)?,
                }],
                fy_end_price_basis: Some(ReservePriceBasis {
                    fiscal_year_end: take_str(&mut inp, "fy_end_date", source_label)?,
                    unit_price_usd_per_st: take_ratio(
                        &mut inp,
                        "fy_end_price_usd_per_st",
                        source_label,
                    )?,
                    cents: take_i128(&mut inp, "fy_end_price_cents", source_label)?,
                    freight_basis: take_str(&mut inp, "fy_end_freight_basis", source_label)?,
                }),
                tenure_split: Some(TenureSplit {
                    owned_bank_dry_st: take_ratio(&mut inp, "owned_bank_dry_st", source_label)?,
                    leased_bank_dry_st: take_ratio(&mut inp, "leased_bank_dry_st", source_label)?,
                    total_bank_dry_st: take_ratio(&mut inp, "total_bank_dry_st", source_label)?,
                }),
                materiality_check: Some(MaterialityCheck {
                    property_share: take_ratio(&mut inp, "property_share_of_total", source_label)?,
                    threshold: take_ratio(&mut inp, "materiality_threshold", source_label)?,
                    individual_disclosure_provided: take_bool(
                        &mut inp,
                        "individual_property_disclosed",
                        source_label,
                    )?,
                }),
                sk1300_disclosure_asserted: take_bool(
                    &mut inp,
                    "sk1300_disclosure_asserted",
                    source_label,
                )?,
            };
            let rights_mask = RightsPermitMask {
                permit_envelope_ok: take_bool(&mut inp, "permit_envelope_ok", source_label)?,
                planned_depth_ft: take_u64(&mut inp, "planned_depth_ft", source_label)?,
                max_permitted_depth_ft: take_u64(&mut inp, "max_permitted_depth_ft", source_label)?,
                setback_distance_ft: take_u64(&mut inp, "setback_distance_ft", source_label)?,
                min_statutory_setback_ft: take_u64(
                    &mut inp,
                    "min_statutory_setback_ft",
                    source_label,
                )?,
                advance_date_yyyymmdd: take_u32(&mut inp, "advance_date_yyyymmdd", source_label)?,
                lease_expiry_yyyymmdd: take_u32(&mut inp, "lease_expiry_yyyymmdd", source_label)?,
            };
            let adv_strs = take_str_array(&mut inp, "advances_dry_st", source_label)?;
            let mut advances_dry_st = Vec::with_capacity(adv_strs.len());
            for s in adv_strs {
                advances_dry_st.push(DepRatio::parse_canonical_json(&s)?);
            }
            let out = DepCaseData::Ghall4AndRights {
                property_id: take_str(&mut inp, "property_id", source_label)?,
                basis: ReserveMassBasis::parse(&take_str(&mut inp, "basis", source_label)?)?,
                guard_input,
                rights_mask,
                custody_quantum_st: take_ratio(&mut inp, "custody_quantum_st", source_label)?,
                advances_dry_st,
                expected_ghall4_passed: take_bool(&mut exp, "ghall4_passed", source_label)?,
                expected_rights_masks_passed: take_bool(
                    &mut exp,
                    "rights_masks_passed",
                    source_label,
                )?,
                expected_individual_disclosure_required: take_bool(
                    &mut exp,
                    "individual_disclosure_required",
                    source_label,
                )?,
                expected_total_bank_debit_dry_st: take_ratio(
                    &mut exp,
                    "total_bank_debit_dry_st",
                    source_label,
                )?,
                expected_total_bank_debit_quanta: take_i128(
                    &mut exp,
                    "total_bank_debit_quanta",
                    source_label,
                )?,
                expected_total_custody_credit_quanta: take_i128(
                    &mut exp,
                    "total_custody_credit_quanta",
                    source_label,
                )?,
                expected_independent_custody_closed: take_bool(
                    &mut exp,
                    "independent_custody_closed",
                    source_label,
                )?,
            };
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
    };

    if let Some(extra_arr) = doc.arrays.keys().next() {
        return Err(DepRefusal::proof_failed(format!(
            "{source_label}: unexpected TOML array table `[[{extra_arr}]]`"
        )));
    }

    Ok(DepFixture {
        schema,
        case_id,
        step_id,
        case_kind,
        title,
        synthetic,
        anchor,
        derivation,
        fixture_digest,
        data,
        negative_controls,
    })
}

/// Load a single fixture file from disk.
pub fn load_fixture_from_path(path: &Path) -> Result<DepFixture, DepRefusal> {
    let raw = fs::read_to_string(path).map_err(|e| {
        DepRefusal::proof_failed(format!("failed reading `{}`: {e}", path.display()))
    })?;
    parse_fixture_toml(&raw, &path.display().to_string())
}

/// Load all 6 `GATE-DEP-01` fixtures from a directory in canonical roster order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<DepFixture>, DepRefusal> {
    let mut out = Vec::with_capacity(GATE_DEP_01_STEP_IDS.len());
    for (idx, step_id) in GATE_DEP_01_STEP_IDS.iter().enumerate() {
        let p = dir.join(format!("{step_id}.toml"));
        let fix = load_fixture_from_path(&p)?;
        if fix.step_id != *step_id || fix.case_id != GATE_DEP_01_CASE_IDS[idx] {
            return Err(DepRefusal::proof_failed(format!(
                "fixture `{}` declared step_id=`{}` case_id=`{}`, expected `{}`/`{}`",
                p.display(),
                fix.step_id,
                fix.case_id,
                step_id,
                GATE_DEP_01_CASE_IDS[idx]
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load all 6 compiled-in pinned fixtures in canonical roster order.
pub fn load_pinned_roster() -> Result<Vec<DepFixture>, DepRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_DEP_01_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_DEP_01_FIXTURES.iter().enumerate() {
        let fix = parse_fixture_toml(raw, step_id)?;
        if fix.step_id != step_id || fix.case_id != GATE_DEP_01_CASE_IDS[idx] {
            return Err(DepRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` mismatch"
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Verify that every `(code, exit)` pair in `REGISTERED_DEP_REFUSALS` matches live `registries/refusals.toml`.
pub fn verify_refusal_registry_rows(refusals_toml: &str) -> Result<(), DepRefusal> {
    let mut rows: BTreeMap<String, u8> = BTreeMap::new();
    let mut current_code: Option<String> = None;
    let mut current_exit: Option<u8> = None;

    let flush = |code: &mut Option<String>,
                 exit: &mut Option<u8>,
                 rows: &mut BTreeMap<String, u8>|
     -> Result<(), DepRefusal> {
        if let (Some(c), Some(e)) = (code.take(), exit.take())
            && rows.insert(c.clone(), e).is_some()
        {
            return Err(DepRefusal::proof_failed(format!(
                "duplicate refusal row `{c}` in refusals.toml"
            )));
        }
        Ok(())
    };

    for line in refusals_toml.lines() {
        let trimmed = line.trim();
        if trimmed == "[[refusal]]" || trimmed == "[[refusals]]" {
            flush(&mut current_code, &mut current_exit, &mut rows)?;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim();
            let val = strip_inline_comment(v.trim());
            if key == "code" {
                current_code = Some(parse_quoted_string(val)?);
            } else if key == "exit_code" || key == "exit" {
                let parsed: u8 = val.parse().map_err(|_| {
                    DepRefusal::proof_failed(format!("invalid exit_code `{val}` in refusals.toml"))
                })?;
                current_exit = Some(parsed);
            }
        }
    }
    flush(&mut current_code, &mut current_exit, &mut rows)?;

    for &(code, expected_exit) in &REGISTERED_DEP_REFUSALS {
        let Some(&actual_exit) = rows.get(code) else {
            return Err(DepRefusal::proof_failed(format!(
                "registered refusal `{code}` missing from registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(DepRefusal::proof_failed(format!(
                "refusal `{code}` exit_code mismatch: registry has {actual_exit}, expected {expected_exit}"
            )));
        }
    }
    Ok(())
}

// ============================================================================
// Case execution, negative-control execution, and BD-013 rerun entry point
// ============================================================================

/// Result of executing one `GATE-DEP-01` case against its frozen fixture expectations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub case_kind: String,
    pub cut: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub canonical_payload: String,
    pub output_digest: WireDigest,
}

/// Result of executing one `GATE-DEP-01` negative control and verifying exact refusal code & exit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DepNegativeControlResult {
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
) -> Result<(), DepRefusal> {
    if actual != expected {
        return Err(DepRefusal::proof_failed(format!(
            "{label} mismatch: actual={actual:?}, expected={expected:?}"
        )));
    }
    Ok(())
}

/// Run one `GATE-DEP-01` case using the general evaluator and verify every expected value.
pub fn run_case(fixture: &DepFixture, cut: &str) -> Result<DepCaseResult, DepRefusal> {
    let payload_value: serde_json::Value = match &fixture.data {
        DepCaseData::LegacyScenario {
            volume_bank_yd3,
            bank_density_st_per_yd3,
            mass_unit_scale,
            basis,
            source_layer,
            masks,
            expected_gross_mst,
            expected_gross_dry_st,
            expected_additive_sum_losses,
            expected_additive_remaining_mst,
            expected_additive_remaining_dry_st,
            expected_additive_display_mst,
            expected_mult_share,
            expected_mult_share_display_pct,
            expected_mult_remaining_mst,
            expected_mult_remaining_dry_st,
            expected_mult_display_mst,
            expected_gap_mst,
            expected_gap_dry_st,
            expected_gap_display_mst,
            expected_scenario_diagnostic,
            expected_populates_layers_5_to_7,
        } => {
            let gross_dry_st = volume_bank_yd3.checked_mul(*bank_density_st_per_yd3)?;
            let gross_mst =
                UnitScale::ShortTon.convert_mass(gross_dry_st, UnitScale::MillionShortTon)?;
            check_eq(
                "gross_in_place_dry_st",
                &gross_dry_st,
                expected_gross_dry_st,
            )?;
            check_eq("gross_in_place_mst", &gross_mst, expected_gross_mst)?;

            let mut sum_losses = DepRatio::from_int(0);
            for m in masks {
                sum_losses = sum_losses.checked_add(m.loss_fraction)?;
            }
            check_eq(
                "additive_sum_losses",
                &sum_losses,
                expected_additive_sum_losses,
            )?;

            let add_out = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: Some(BridgeFormula::AdditiveSequential),
                masks: masks.clone(),
            })?;
            let mult_out = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: Some(BridgeFormula::Multiplicative),
                masks: masks.clone(),
            })?;

            // Unit-rescaling invariance check: run identical bridge directly in short tons.
            let add_out_st = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: gross_dry_st,
                unit_scale: UnitScale::ShortTon,
                basis: *basis,
                formula: Some(BridgeFormula::AdditiveSequential),
                masks: masks.clone(),
            })?;
            let mult_out_st = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: gross_dry_st,
                unit_scale: UnitScale::ShortTon,
                basis: *basis,
                formula: Some(BridgeFormula::Multiplicative),
                masks: masks.clone(),
            })?;

            let add_mst = add_out.remaining.to_dep_ratio()?;
            let add_st = add_out_st.remaining.to_dep_ratio()?;
            let mult_share = mult_out.survival_share.to_dep_ratio()?;
            let mult_mst = mult_out.remaining.to_dep_ratio()?;
            let mult_st = mult_out_st.remaining.to_dep_ratio()?;
            let gap_mst = mult_mst.checked_sub(add_mst)?;
            let gap_st = mult_st.checked_sub(add_st)?;

            check_eq(
                "additive_remaining_mst",
                &add_mst,
                expected_additive_remaining_mst,
            )?;
            check_eq(
                "additive_remaining_dry_st",
                &add_st,
                expected_additive_remaining_dry_st,
            )?;
            check_eq(
                "additive_st_rescaled",
                &UnitScale::ShortTon.convert_mass(add_st, UnitScale::MillionShortTon)?,
                &add_mst,
            )?;
            let add_disp = add_mst.format_fixed_half_even(2)?;
            check_eq(
                "additive_display_mst",
                &add_disp,
                expected_additive_display_mst,
            )?;

            check_eq("multiplicative_share", &mult_share, expected_mult_share)?;
            let mult_pct_disp = format!(
                "{}%",
                mult_share
                    .checked_mul(DepRatio::from_int(100))?
                    .format_fixed_half_even(2)?
            );
            check_eq(
                "multiplicative_share_display_pct",
                &mult_pct_disp,
                expected_mult_share_display_pct,
            )?;
            check_eq(
                "multiplicative_remaining_mst",
                &mult_mst,
                expected_mult_remaining_mst,
            )?;
            check_eq(
                "multiplicative_remaining_dry_st",
                &mult_st,
                expected_mult_remaining_dry_st,
            )?;
            check_eq(
                "multiplicative_st_rescaled",
                &UnitScale::ShortTon.convert_mass(mult_st, UnitScale::MillionShortTon)?,
                &mult_mst,
            )?;
            let mult_disp = mult_mst.format_fixed_half_even(2)?;
            check_eq(
                "multiplicative_display_mst",
                &mult_disp,
                expected_mult_display_mst,
            )?;

            check_eq("gap_mst", &gap_mst, expected_gap_mst)?;
            check_eq("gap_dry_st", &gap_st, expected_gap_dry_st)?;
            let gap_disp = gap_mst.format_fixed_half_even(2)?;
            check_eq("gap_display_mst", &gap_disp, expected_gap_display_mst)?;

            check_eq(
                "additive_scenario_diagnostic",
                &add_out.scenario_diagnostic,
                expected_scenario_diagnostic,
            )?;
            check_eq(
                "mult_scenario_diagnostic",
                &mult_out.scenario_diagnostic,
                expected_scenario_diagnostic,
            )?;
            check_eq(
                "additive_populates_layers_5_to_7",
                &add_out.populates_layers_5_to_7,
                expected_populates_layers_5_to_7,
            )?;
            check_eq(
                "mult_populates_layers_5_to_7",
                &mult_out.populates_layers_5_to_7,
                expected_populates_layers_5_to_7,
            )?;

            // Order invariance over reversed mask sequence.
            let mut reversed_masks = masks.clone();
            reversed_masks.reverse();
            let rev_out = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: Some(BridgeFormula::Multiplicative),
                masks: reversed_masks,
            })?;
            check_eq(
                "multiplicative_reverse_order",
                &rev_out.remaining,
                &mult_out.remaining,
            )?;

            serde_json::json!({
                "additive_display_mst": add_disp,
                "additive_remaining_dry_st": add_st.to_canonical_json(),
                "additive_remaining_mst": add_mst.to_canonical_json(),
                "basis": basis.as_str(),
                "case_id": fixture.case_id,
                "cut": cut,
                "gap_display_mst": gap_disp,
                "gap_mst": gap_mst.to_canonical_json(),
                "gross_in_place_mst": gross_mst.to_canonical_json(),
                "multiplicative_display_mst": mult_disp,
                "multiplicative_remaining_dry_st": mult_st.to_canonical_json(),
                "multiplicative_remaining_mst": mult_mst.to_canonical_json(),
                "multiplicative_share": mult_share.to_canonical_json(),
                "multiplicative_share_display_pct": mult_pct_disp,
                "populates_layers_5_to_7": add_out.populates_layers_5_to_7,
                "scenario_diagnostic": add_out.scenario_diagnostic,
                "source_layer": source_layer.as_str(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            })
        }
        DepCaseData::KaAgg21(ka21) => {
            let KaAgg21Data {
                horizon_id,
                expected_s26_schedule,
                projection_schedule,
                blend_spec_min_c117,
                blend_spec_max_c117,
                source_a,
                source_b,
                market_cap_dry_st,
                market_basis,
                site_north_offer_dry_st,
                site_south_offer_dry_st,
                tranche_bank_dry_st,
                tranche_feed_dry_st,
                tranche_bank_basis,
                tranche_feed_basis,
                tranche_base_margin_usd_per_st,
                tranche_base_margin_cents,
                royalty_increase_usd_per_st,
                royalty_increase_cents,
                rights_opening_bank_dry_st,
                rights_acquired,
                rights_divested,
                expected_source_a_alone_qualifies,
                expected_source_b_alone_qualifies,
                expected_source_a_alone_yield,
                expected_source_b_alone_yield,
                expected_blend_c117,
                expected_blend_qualifies,
                expected_blend_yield_dry_st,
                expected_without_comp_a_yield,
                expected_without_comp_b_yield,
                expected_shared_market_absorbed,
                expected_baseline_layer5,
                expected_mutated_margin,
                expected_mutated_margin_cents,
                expected_mutated_layer5,
                expected_bank_unchanged,
                expected_rights_closing,
                expected_schedule_matches,
            } = ka21.as_ref();
            let alone_a = evaluate_blend_complement(
                std::slice::from_ref(source_a),
                *blend_spec_min_c117,
                *blend_spec_max_c117,
            )?;
            let alone_b = evaluate_blend_complement(
                std::slice::from_ref(source_b),
                *blend_spec_min_c117,
                *blend_spec_max_c117,
            )?;
            let blend = evaluate_blend_complement(
                &[source_a.clone(), source_b.clone()],
                *blend_spec_min_c117,
                *blend_spec_max_c117,
            )?;
            check_eq(
                "source_a_alone_qualifies",
                &alone_a.qualifies,
                expected_source_a_alone_qualifies,
            )?;
            check_eq(
                "source_b_alone_qualifies",
                &alone_b.qualifies,
                expected_source_b_alone_qualifies,
            )?;
            check_eq(
                "source_a_alone_yield",
                &alone_a.qualified_yield_dry_st,
                expected_source_a_alone_yield,
            )?;
            check_eq(
                "source_b_alone_yield",
                &alone_b.qualified_yield_dry_st,
                expected_source_b_alone_yield,
            )?;
            check_eq("blend_c117", &blend.blended_c117, expected_blend_c117)?;
            check_eq(
                "blend_qualifies",
                &blend.qualifies,
                expected_blend_qualifies,
            )?;
            check_eq(
                "blend_yield_dry_st",
                &blend.qualified_yield_dry_st,
                expected_blend_yield_dry_st,
            )?;
            check_eq(
                "without_complement_a_yield",
                &alone_b.qualified_yield_dry_st,
                expected_without_comp_a_yield,
            )?;
            check_eq(
                "without_complement_b_yield",
                &alone_a.qualified_yield_dry_st,
                expected_without_comp_b_yield,
            )?;

            let absorbed = evaluate_shared_demand_cap(
                &[*site_north_offer_dry_st, *site_south_offer_dry_st],
                *market_cap_dry_st,
            )?;
            check_eq(
                "shared_market_absorbed",
                &absorbed,
                expected_shared_market_absorbed,
            )?;

            check_eq(
                "tranche_base_margin_cents",
                &tranche_base_margin_usd_per_st.round_half_even_scaled(2)?,
                tranche_base_margin_cents,
            )?;
            check_eq(
                "royalty_increase_cents",
                &royalty_increase_usd_per_st.round_half_even_scaled(2)?,
                royalty_increase_cents,
            )?;
            let base_split = evaluate_royalty_tranche_split(
                *tranche_bank_dry_st,
                *tranche_feed_dry_st,
                *tranche_base_margin_usd_per_st,
                DepRatio::from_int(0),
            )?;
            let mut_split = evaluate_royalty_tranche_split(
                *tranche_bank_dry_st,
                *tranche_feed_dry_st,
                *tranche_base_margin_usd_per_st,
                *royalty_increase_usd_per_st,
            )?;
            check_eq(
                "baseline_layer5",
                &base_split.layer5_contribution_dry_st,
                expected_baseline_layer5,
            )?;
            check_eq(
                "mutated_margin",
                &mut_split.net_margin_usd_per_st,
                expected_mutated_margin,
            )?;
            check_eq(
                "mutated_margin_cents",
                &mut_split.net_margin_cents,
                expected_mutated_margin_cents,
            )?;
            check_eq(
                "mutated_layer5",
                &mut_split.layer5_contribution_dry_st,
                expected_mutated_layer5,
            )?;
            check_eq(
                "bank_unchanged",
                &mut_split.bank_dry_st,
                expected_bank_unchanged,
            )?;

            let rights_closing = reconcile_rights_horizon(
                *rights_opening_bank_dry_st,
                std::slice::from_ref(rights_acquired),
                std::slice::from_ref(rights_divested),
            )?;
            check_eq("rights_closing", &rights_closing, expected_rights_closing)?;

            let proj = JointReserveProjection {
                horizon_id: horizon_id.clone(),
                schedule: Some(projection_schedule.clone()),
                expected_s26_schedule: expected_s26_schedule.clone(),
            };
            validate_joint_schedule(&proj)?;
            check_eq("schedule_matches", &true, expected_schedule_matches)?;

            serde_json::json!({
                "bank_basis": tranche_bank_basis.as_str(),
                "bank_unchanged_dry_st": mut_split.bank_dry_st.to_canonical_json(),
                "baseline_layer5_dry_st": base_split.layer5_contribution_dry_st.to_canonical_json(),
                "blend_c117": blend.blended_c117.to_canonical_json(),
                "blend_yield_dry_st": blend.qualified_yield_dry_st.to_canonical_json(),
                "case_id": fixture.case_id,
                "cut": cut,
                "feed_basis": tranche_feed_basis.as_str(),
                "horizon_id": horizon_id,
                "market_basis": market_basis.as_str(),
                "mutated_layer5_dry_st": mut_split.layer5_contribution_dry_st.to_canonical_json(),
                "mutated_margin_cents": mut_split.net_margin_cents,
                "mutated_margin_usd_per_st": mut_split.net_margin_usd_per_st.to_canonical_json(),
                "rights_closing_bank_dry_st": rights_closing.to_canonical_json(),
                "schedule_ref": projection_schedule.0,
                "shared_market_absorbed_dry_st": absorbed.to_canonical_json(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            })
        }
        DepCaseData::RoyaltyBasis {
            flow_basis,
            royalties_usd_m,
            shipments_mst,
            stripping_usd_m,
            sensitivity_share_low,
            sensitivity_share_high,
            mutated_leased_reserve_share: _,
            expected_exact_royalty_rate,
            expected_headline_rounded_rate,
            expected_headline_display,
            expected_rounded_s20,
            expected_rounded_s20_display,
            expected_rounded_s60,
            expected_rounded_s60_display,
            expected_exact_s20_diag,
            expected_exact_s60_diag,
            expected_stripping_diag,
            expected_stripping_display,
            expected_stripping_is_diag,
            expected_stripping_is_unit_cost,
        } => {
            let res = evaluate_royalty_basis(
                flow_basis,
                *royalties_usd_m,
                *shipments_mst,
                *stripping_usd_m,
                &[*sensitivity_share_low, *sensitivity_share_high],
            )?;
            check_eq(
                "exact_royalty_rate",
                &res.exact_royalty_rate_usd_per_st,
                expected_exact_royalty_rate,
            )?;
            check_eq(
                "headline_rounded_rate",
                &res.headline_rounded_rate_usd_per_st,
                expected_headline_rounded_rate,
            )?;
            check_eq(
                "headline_display",
                &res.headline_display_usd_per_st,
                expected_headline_display,
            )?;
            check_eq(
                "rounded_sensitivity_s20",
                &res.rounded_sensitivities_usd_per_st[0],
                expected_rounded_s20,
            )?;
            check_eq(
                "rounded_sensitivity_s20_display",
                &res.rounded_sensitivities_usd_per_st[0].format_fixed_half_even(3)?,
                expected_rounded_s20_display,
            )?;
            check_eq(
                "rounded_sensitivity_s60",
                &res.rounded_sensitivities_usd_per_st[1],
                expected_rounded_s60,
            )?;
            check_eq(
                "rounded_sensitivity_s60_display",
                &res.rounded_sensitivities_usd_per_st[1].format_fixed_half_even(3)?,
                expected_rounded_s60_display,
            )?;
            check_eq(
                "exact_sensitivity_s20_diag",
                &res.exact_sensitivities_diagnostic[0],
                expected_exact_s20_diag,
            )?;
            check_eq(
                "exact_sensitivity_s60_diag",
                &res.exact_sensitivities_diagnostic[1],
                expected_exact_s60_diag,
            )?;
            check_eq(
                "stripping_diagnostic",
                &res.stripping_diagnostic_usd_per_st,
                expected_stripping_diag,
            )?;
            check_eq(
                "stripping_display",
                &res.stripping_display_usd_per_st,
                expected_stripping_display,
            )?;
            check_eq(
                "stripping_is_diag",
                &res.stripping_is_shipment_denominator_diagnostic,
                expected_stripping_is_diag,
            )?;
            check_eq(
                "stripping_is_unit_cost",
                &res.stripping_is_unit_production_cost,
                expected_stripping_is_unit_cost,
            )?;

            serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "exact_royalty_rate_usd_per_st": res.exact_royalty_rate_usd_per_st.to_canonical_json(),
                "exact_sensitivity_s20_diagnostic": res.exact_sensitivities_diagnostic[0].to_canonical_json(),
                "exact_sensitivity_s60_diagnostic": res.exact_sensitivities_diagnostic[1].to_canonical_json(),
                "headline_display_usd_per_st": res.headline_display_usd_per_st,
                "headline_rounded_rate_usd_per_st": res.headline_rounded_rate_usd_per_st.to_canonical_json(),
                "rounded_sensitivity_s20_usd_per_st": res.rounded_sensitivities_usd_per_st[0].to_canonical_json(),
                "rounded_sensitivity_s60_usd_per_st": res.rounded_sensitivities_usd_per_st[1].to_canonical_json(),
                "step_id": fixture.step_id,
                "stripping_diagnostic_usd_per_st": res.stripping_diagnostic_usd_per_st.to_canonical_json(),
                "stripping_display_usd_per_st": res.stripping_display_usd_per_st,
                "stripping_is_shipment_denominator_diagnostic": res.stripping_is_shipment_denominator_diagnostic,
                "stripping_is_unit_production_cost": res.stripping_is_unit_production_cost,
                "synthetic": fixture.synthetic,
            })
        }
        DepCaseData::LayerProjection {
            opening_bank_dry_st,
            opening_saleable_yield,
            extracted_bank_dry_st,
            revised_saleable_yield,
            revision_cause,
            bank_layer,
            bank_basis,
            saleable_layer,
            saleable_basis,
            custody_quantum_st,
            expected_opening_bank,
            expected_bank_debit,
            expected_closing_bank,
            expected_opening_saleable,
            expected_saleable_extracted,
            expected_saleable_signed_revision,
            expected_closing_saleable,
            expected_bank_debit_quanta,
            expected_custody_credit_quanta,
            expected_independent_custody_closed,
        } => {
            let res = evaluate_layer_projection(&LayerProjectionRequest {
                opening_bank_dry_st: *opening_bank_dry_st,
                opening_saleable_yield: *opening_saleable_yield,
                extracted_bank_dry_st: *extracted_bank_dry_st,
                revised_saleable_yield: *revised_saleable_yield,
                revision_cause: *revision_cause,
                bank_layer: *bank_layer,
                saleable_layer: *saleable_layer,
                custody_quantum_st: *custody_quantum_st,
            })?;
            check_eq("bank_basis", &res.bank_entry.basis, bank_basis)?;
            check_eq("saleable_basis", &res.saleable_entry.basis, saleable_basis)?;
            check_eq(
                "opening_bank",
                &res.bank_entry.opening_dry_st,
                expected_opening_bank,
            )?;
            check_eq(
                "bank_debit",
                &res.bank_entry.extracted_equiv_dry_st,
                expected_bank_debit,
            )?;
            check_eq(
                "closing_bank",
                &res.bank_entry.closing_dry_st,
                expected_closing_bank,
            )?;
            check_eq(
                "opening_saleable",
                &res.saleable_entry.opening_dry_st,
                expected_opening_saleable,
            )?;
            check_eq(
                "saleable_extracted",
                &res.saleable_entry.extracted_equiv_dry_st,
                expected_saleable_extracted,
            )?;
            check_eq(
                "saleable_signed_revision",
                &res.saleable_entry.signed_revisions_dry_st,
                expected_saleable_signed_revision,
            )?;
            check_eq(
                "closing_saleable",
                &res.saleable_entry.closing_dry_st,
                expected_closing_saleable,
            )?;
            check_eq(
                "bank_debit_quanta",
                &res.custody_closure.total_bank_debit_quanta,
                expected_bank_debit_quanta,
            )?;
            check_eq(
                "custody_credit_quanta",
                &res.custody_closure.total_custody_credit_quanta,
                expected_custody_credit_quanta,
            )?;
            check_eq(
                "independent_custody_closed",
                &res.custody_closure.closed_independently,
                expected_independent_custody_closed,
            )?;

            serde_json::json!({
                "bank_debit_custody_quanta": res.custody_closure.total_bank_debit_quanta,
                "bank_debit_dry_st": res.bank_entry.extracted_equiv_dry_st.to_canonical_json(),
                "case_id": fixture.case_id,
                "closing_bank_dry_st": res.bank_entry.closing_dry_st.to_canonical_json(),
                "closing_saleable_equiv_dry_st": res.saleable_entry.closing_dry_st.to_canonical_json(),
                "custody_credit_quanta": res.custody_closure.total_custody_credit_quanta,
                "cut": cut,
                "independent_custody_closed": res.custody_closure.closed_independently,
                "opening_bank_dry_st": res.bank_entry.opening_dry_st.to_canonical_json(),
                "opening_saleable_equiv_dry_st": res.saleable_entry.opening_dry_st.to_canonical_json(),
                "saleable_extracted_equiv_dry_st": res.saleable_entry.extracted_equiv_dry_st.to_canonical_json(),
                "saleable_signed_revision_dry_st": res.saleable_entry.signed_revisions_dry_st.to_canonical_json(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            })
        }
        DepCaseData::KaAgg07 {
            base_haul_pumping_usd_per_st,
            base_haul_pumping_cents,
            deepened_haul_pumping_usd_per_st,
            deepened_haul_pumping_cents,
            development_capex_usd,
            development_capex_cents,
            recoverable_tonnage_st,
            recoverable_tonnage_mst,
            tonnage_basis,
            currency,
            freight_basis,
            expected_incremental_op,
            expected_incremental_op_cents,
            expected_dev_unit_burden,
            expected_dev_unit_burden_cents,
            expected_total_burden,
            expected_total_burden_display,
            expected_total_burden_cents,
            expected_mutations,
        } => {
            check_eq(
                "base_haul_pumping_cents",
                &base_haul_pumping_usd_per_st.round_half_even_scaled(2)?,
                base_haul_pumping_cents,
            )?;
            check_eq(
                "deepened_haul_pumping_cents",
                &deepened_haul_pumping_usd_per_st.round_half_even_scaled(2)?,
                deepened_haul_pumping_cents,
            )?;
            check_eq(
                "development_capex_cents",
                &development_capex_usd.round_half_even_scaled(2)?,
                development_capex_cents,
            )?;
            check_eq(
                "recoverable_st_vs_mst",
                &UnitScale::MillionShortTon
                    .convert_mass(*recoverable_tonnage_mst, UnitScale::ShortTon)?,
                recoverable_tonnage_st,
            )?;

            let base_st = evaluate_deepening_burden(
                *base_haul_pumping_usd_per_st,
                *deepened_haul_pumping_usd_per_st,
                *development_capex_usd,
                *recoverable_tonnage_st,
                UnitScale::ShortTon,
            )?;
            let base_mst = evaluate_deepening_burden(
                *base_haul_pumping_usd_per_st,
                *deepened_haul_pumping_usd_per_st,
                *development_capex_usd,
                *recoverable_tonnage_mst,
                UnitScale::MillionShortTon,
            )?;
            check_eq("ka_agg_07_st_vs_mst_invariance", &base_st, &base_mst)?;
            check_eq(
                "incremental_op",
                &base_st.incremental_operating_usd_per_st,
                expected_incremental_op,
            )?;
            check_eq(
                "incremental_op_cents",
                &base_st
                    .incremental_operating_usd_per_st
                    .round_half_even_scaled(2)?,
                expected_incremental_op_cents,
            )?;
            check_eq(
                "dev_unit_burden",
                &base_st.development_unit_burden_usd_per_st,
                expected_dev_unit_burden,
            )?;
            check_eq(
                "dev_unit_burden_cents",
                &base_st
                    .development_unit_burden_usd_per_st
                    .round_half_even_scaled(2)?,
                expected_dev_unit_burden_cents,
            )?;
            check_eq(
                "total_burden",
                &base_st.total_pre_discount_burden_usd_per_st,
                expected_total_burden,
            )?;
            check_eq(
                "total_burden_display",
                &base_st
                    .total_pre_discount_burden_usd_per_st
                    .format_fixed_half_even(2)?,
                expected_total_burden_display,
            )?;
            check_eq(
                "total_burden_cents",
                &base_st.total_cents_half_even,
                expected_total_burden_cents,
            )?;

            let mut mut_records = Vec::with_capacity(expected_mutations.len());
            for m in expected_mutations {
                let got_st = evaluate_deepening_burden(
                    *base_haul_pumping_usd_per_st,
                    *deepened_haul_pumping_usd_per_st,
                    *development_capex_usd,
                    m.recoverable_dry_st,
                    UnitScale::ShortTon,
                )?;
                let got_mst = evaluate_deepening_burden(
                    *base_haul_pumping_usd_per_st,
                    *deepened_haul_pumping_usd_per_st,
                    *development_capex_usd,
                    m.recoverable_mst,
                    UnitScale::MillionShortTon,
                )?;
                check_eq("mutation_st_vs_mst", &got_st, &got_mst)?;
                check_eq(
                    "mutation_burden",
                    &got_st.total_pre_discount_burden_usd_per_st,
                    &m.burden_usd_per_st,
                )?;
                check_eq(
                    "mutation_cents",
                    &got_st.total_cents_half_even,
                    &m.burden_cents_half_even,
                )?;
                mut_records.push(serde_json::json!({
                    "burden_cents_half_even": got_st.total_cents_half_even,
                    "burden_display_usd_per_st": m.burden_display_usd_per_st,
                    "burden_usd_per_st": got_st.total_pre_discount_burden_usd_per_st.to_canonical_json(),
                    "recoverable_mst": m.recoverable_mst.to_canonical_json(),
                }));
            }

            serde_json::json!({
                "case_id": fixture.case_id,
                "currency": currency,
                "cut": cut,
                "development_unit_burden_usd_per_st": base_st.development_unit_burden_usd_per_st.to_canonical_json(),
                "freight_basis": freight_basis,
                "incremental_operating_usd_per_st": base_st.incremental_operating_usd_per_st.to_canonical_json(),
                "recoverable_mutations": mut_records,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "tonnage_basis": tonnage_basis.as_str(),
                "total_pre_discount_burden_cents": base_st.total_cents_half_even,
                "total_pre_discount_burden_usd_per_st": base_st.total_pre_discount_burden_usd_per_st.to_canonical_json(),
            })
        }
        DepCaseData::Ghall4AndRights {
            property_id,
            basis,
            guard_input,
            rights_mask,
            custody_quantum_st,
            advances_dry_st,
            expected_ghall4_passed,
            expected_rights_masks_passed,
            expected_individual_disclosure_required,
            expected_total_bank_debit_dry_st,
            expected_total_bank_debit_quanta,
            expected_total_custody_credit_quanta,
            expected_independent_custody_closed,
        } => {
            let ghall4 = validate_ghall4_guard(guard_input)?;
            validate_rights_permit_mask(rights_mask)?;
            let closure = close_bank_and_custody(advances_dry_st, *custody_quantum_st)?;

            check_eq("ghall4_passed", &ghall4.passed, expected_ghall4_passed)?;
            check_eq("rights_masks_passed", &true, expected_rights_masks_passed)?;
            check_eq(
                "individual_disclosure_required",
                &ghall4.individual_disclosure_required,
                expected_individual_disclosure_required,
            )?;
            check_eq(
                "total_bank_debit_dry_st",
                &closure.total_mass_dry_st,
                expected_total_bank_debit_dry_st,
            )?;
            check_eq(
                "total_bank_debit_quanta",
                &closure.total_bank_debit_quanta,
                expected_total_bank_debit_quanta,
            )?;
            check_eq(
                "total_custody_credit_quanta",
                &closure.total_custody_credit_quanta,
                expected_total_custody_credit_quanta,
            )?;
            check_eq(
                "independent_custody_closed",
                &closure.closed_independently,
                expected_independent_custody_closed,
            )?;

            serde_json::json!({
                "basis": basis.as_str(),
                "case_id": fixture.case_id,
                "cut": cut,
                "ghall4_passed": ghall4.passed,
                "independent_custody_closed": closure.closed_independently,
                "individual_disclosure_required": ghall4.individual_disclosure_required,
                "property_id": property_id,
                "rights_masks_passed": true,
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "total_bank_debit_dry_st": closure.total_mass_dry_st.to_canonical_json(),
                "total_bank_debit_quanta": closure.total_bank_debit_quanta,
                "total_custody_credit_quanta": closure.total_custody_credit_quanta,
            })
        }
    };

    let jcs = to_jcs_bytes(&payload_value, VERIFY_BUDGET)
        .map_err(|e| DepRefusal::proof_failed(format!("JCS encode error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| DepRefusal::proof_failed(format!("UTF-8 JCS error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(DepCaseResult {
        case_id: fixture.case_id.clone(),
        step_id: fixture.step_id.clone(),
        case_kind: fixture.case_kind.as_str().to_string(),
        cut: cut.to_string(),
        synthetic: fixture.synthetic,
        fixture_digest: fixture.fixture_digest.clone(),
        canonical_payload,
        output_digest,
    })
}

/// Find the owning fixture and control spec for one of the 13 negative controls.
pub fn find_negative_control<'a>(
    roster: &'a [DepFixture],
    control_id: &str,
) -> Result<(&'a DepFixture, &'a NegativeControlSpec), DepRefusal> {
    for fix in roster {
        for nc in &fix.negative_controls {
            if nc.control_id == control_id {
                return Ok((fix, nc));
            }
        }
    }
    Err(DepRefusal::proof_failed(format!(
        "unknown GATE-DEP-01 negative control `{control_id}`"
    )))
}

/// Execute one registered negative control by mutating the real fixture input and asserting
/// the domain evaluator returns the exact registered refusal code and exit code.
pub fn run_negative_control(
    roster: &[DepFixture],
    control_id: &str,
    cut: &str,
) -> Result<DepNegativeControlResult, DepRefusal> {
    let (fixture, nc) = find_negative_control(roster, control_id)?;

    let actual_err: DepRefusal = match (&fixture.data, nc.mutation.as_str()) {
        (
            DepCaseData::LegacyScenario {
                expected_gross_mst,
                mass_unit_scale,
                basis,
                masks,
                ..
            },
            "omit_bridge_formula",
        ) => {
            let res = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: *expected_gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: None,
                masks: masks.clone(),
            });
            res.err().ok_or_else(|| {
                DepRefusal::proof_failed("omit_bridge_formula unexpectedly succeeded")
            })?
        }
        (
            DepCaseData::LegacyScenario {
                expected_gross_mst,
                mass_unit_scale,
                basis,
                masks,
                ..
            },
            "reapply_consumed_mask",
        ) => {
            let mut mutated_masks = masks.clone();
            if let Some(first) = masks.first().cloned() {
                mutated_masks.push(first);
            }
            let res = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: *expected_gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: Some(BridgeFormula::Multiplicative),
                masks: mutated_masks,
            });
            res.err().ok_or_else(|| {
                DepRefusal::proof_failed("reapply_consumed_mask unexpectedly succeeded")
            })?
        }
        (
            DepCaseData::LegacyScenario {
                expected_gross_mst,
                mass_unit_scale,
                basis,
                masks,
                ..
            },
            "mix_layer_basis",
        ) => {
            let mut mutated_masks = masks.clone();
            if let Some(last) = mutated_masks.last_mut() {
                last.basis = ReserveMassBasis::SaleableDry;
            }
            let res = evaluate_scenario_bridge(&ScenarioBridgeRequest {
                gross_in_place: *expected_gross_mst,
                unit_scale: *mass_unit_scale,
                basis: *basis,
                formula: Some(BridgeFormula::Multiplicative),
                masks: mutated_masks,
            });
            res.err()
                .ok_or_else(|| DepRefusal::proof_failed("mix_layer_basis unexpectedly succeeded"))?
        }
        (
            DepCaseData::RoyaltyBasis {
                flow_basis,
                royalties_usd_m,
                shipments_mst,
                stripping_usd_m,
                mutated_leased_reserve_share,
                ..
            },
            "substitute_leased_reserve_stock_share",
        ) => {
            let mut mutated_basis = flow_basis.clone();
            mutated_basis.denominator_kind = RoyaltyDenominatorKind::LeasedReserveStock;
            let res = evaluate_royalty_basis(
                &mutated_basis,
                *royalties_usd_m,
                *shipments_mst,
                *stripping_usd_m,
                &[*mutated_leased_reserve_share],
            );
            res.err().ok_or_else(|| {
                DepRefusal::proof_failed(
                    "substitute_leased_reserve_stock_share unexpectedly succeeded",
                )
            })?
        }
        (DepCaseData::Ghall4AndRights { guard_input, .. }, "omit_fy_end_price_basis") => {
            let mut mutated = guard_input.clone();
            mutated.fy_end_price_basis = None;
            validate_ghall4_guard(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("omit_fy_end_price_basis unexpectedly succeeded")
            })?
        }
        (DepCaseData::Ghall4AndRights { guard_input, .. }, "omit_spec_basis") => {
            let mut mutated = guard_input.clone();
            mutated.spec_bases.clear();
            validate_ghall4_guard(&mutated)
                .err()
                .ok_or_else(|| DepRefusal::proof_failed("omit_spec_basis unexpectedly succeeded"))?
        }
        (DepCaseData::Ghall4AndRights { guard_input, .. }, "omit_owned_vs_leased_split") => {
            let mut mutated = guard_input.clone();
            mutated.tenure_split = None;
            validate_ghall4_guard(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("omit_owned_vs_leased_split unexpectedly succeeded")
            })?
        }
        (DepCaseData::Ghall4AndRights { guard_input, .. }, "omit_materiality_10pct_check") => {
            let mut mutated = guard_input.clone();
            mutated.materiality_check = None;
            validate_ghall4_guard(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("omit_materiality_10pct_check unexpectedly succeeded")
            })?
        }
        (DepCaseData::Ghall4AndRights { guard_input, .. }, "assert_sk1300_reserve_disclosure") => {
            let mut mutated = guard_input.clone();
            mutated.sk1300_disclosure_asserted = true;
            validate_ghall4_guard(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("assert_sk1300_reserve_disclosure unexpectedly succeeded")
            })?
        }
        (DepCaseData::Ghall4AndRights { rights_mask, .. }, "cross_statutory_setback") => {
            let mut mutated = rights_mask.clone();
            mutated.setback_distance_ft = mutated.min_statutory_setback_ft.saturating_sub(25);
            validate_rights_permit_mask(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("cross_statutory_setback unexpectedly succeeded")
            })?
        }
        (DepCaseData::Ghall4AndRights { rights_mask, .. }, "advance_on_expired_lease") => {
            let mut mutated = rights_mask.clone();
            mutated.advance_date_yyyymmdd = mutated.lease_expiry_yyyymmdd + 1;
            validate_rights_permit_mask(&mutated).err().ok_or_else(|| {
                DepRefusal::proof_failed("advance_on_expired_lease unexpectedly succeeded")
            })?
        }
        (DepCaseData::KaAgg21(ka21), "omit_joint_schedule") => {
            let proj = JointReserveProjection {
                horizon_id: ka21.horizon_id.clone(),
                schedule: None,
                expected_s26_schedule: ka21.expected_s26_schedule.clone(),
            };
            validate_joint_schedule(&proj).err().ok_or_else(|| {
                DepRefusal::proof_failed("omit_joint_schedule unexpectedly succeeded")
            })?
        }
        (DepCaseData::KaAgg21(ka21), "mismatch_joint_schedule") => {
            let proj = JointReserveProjection {
                horizon_id: ka21.horizon_id.clone(),
                schedule: Some(FeasibleScheduleRef("sched:s26:stale-wrong-rev".to_string())),
                expected_s26_schedule: ka21.expected_s26_schedule.clone(),
            };
            validate_joint_schedule(&proj).err().ok_or_else(|| {
                DepRefusal::proof_failed("mismatch_joint_schedule unexpectedly succeeded")
            })?
        }
        (_, other) => {
            return Err(DepRefusal::proof_failed(format!(
                "unsupported negative control mutation `{other}` on case `{}`",
                fixture.case_id
            )));
        }
    };

    if actual_err.code != nc.expected_refusal_code || actual_err.exit_code != nc.expected_exit_code
    {
        return Err(DepRefusal::proof_failed(format!(
            "negative control `{}` produced {} (exit {}), expected {} (exit {})",
            nc.control_id,
            actual_err.code,
            actual_err.exit_code,
            nc.expected_refusal_code,
            nc.expected_exit_code
        )));
    }

    let payload = serde_json::json!({
        "control_id": nc.control_id,
        "cut": cut,
        "exit_code": actual_err.exit_code,
        "mutation": nc.mutation,
        "parent_case_id": fixture.case_id,
        "parent_step_id": fixture.step_id,
        "refusal_code": actual_err.code,
        "refused": true,
        "synthetic": true,
    });
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| DepRefusal::proof_failed(format!("JCS encode error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| DepRefusal::proof_failed(format!("UTF-8 JCS error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(DepNegativeControlResult {
        control_id: nc.control_id.clone(),
        parent_case_id: fixture.case_id.clone(),
        parent_step_id: fixture.step_id.clone(),
        mutation: nc.mutation.clone(),
        cut: cut.to_string(),
        refusal_code: actual_err.code,
        exit_code: actual_err.exit_code,
        fixture_digest: fixture.fixture_digest.clone(),
        canonical_payload,
        output_digest,
    })
}

/// Pinned inputs for `GATE-DEP-01` M0 (6 frozen TOML fixtures).
pub fn gate_dep_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_DEP_01_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: format!("fixture:{step_id}"),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Canonical digest over the 13 registered negative control IDs bound into
/// `OperatingCharacteristic::Deterministic.mutated_controls`.
pub fn gate_dep_01_mutated_controls_digest() -> WireDigest {
    let jcs = to_jcs_bytes(&GATE_DEP_01_NEGATIVE_CONTROL_IDS, VERIFY_BUDGET)
        .expect("static negative control roster JCS encoding never fails");
    blake3_wire_digest(&jcs)
}

/// Read-only deterministic rerun of `RegisteredEntryPoint::BuiltinGateDep01V1`.
///
/// Consumes only `inputs` and trust-root-validated typed `argv` (`--mode deterministic --cut <cut>`).
/// Re-verifies all 6 pinned fixture digests, replays all 6 cases and all 13 negative controls
/// from scratch, and returns 19 canonical `OutputDigest`s (6 cases + 13 negative controls).
pub fn rerun_gate_dep_01_v1(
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

    // Verify every one of the 6 pinned fixtures is present with exact matching digest.
    for &(step_id, raw) in &PINNED_GATE_DEP_01_FIXTURES {
        let expected_name = format!("fixture:{step_id}");
        let expected_digest = blake3_wire_digest(raw.as_bytes());
        let matched = inputs
            .iter()
            .any(|inp| inp.name == expected_name && inp.digest == expected_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: expected_name,
                detail:
                    "bundle pinned inputs missing or mismatched expected GATE-DEP-01 fixture digest"
                        .to_string(),
            });
        }
    }

    let roster = load_pinned_roster().map_err(|err| VerifyFailure::RerunExecutionFailed {
        detail: err.to_string(),
    })?;

    let mut outputs =
        Vec::with_capacity(GATE_DEP_01_STEP_IDS.len() + GATE_DEP_01_NEGATIVE_CONTROL_IDS.len());
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|err| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {err}", fix.step_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &control_id in &GATE_DEP_01_NEGATIVE_CONTROL_IDS {
        let res = run_negative_control(&roster, control_id, cut_val).map_err(|err| {
            VerifyFailure::RerunExecutionFailed {
                detail: format!("negative control `{control_id}` failed: {err}"),
            }
        })?;
        outputs.push(OutputDigest {
            name: res.control_id,
            digest: res.output_digest,
        });
    }

    Ok(outputs)
}
