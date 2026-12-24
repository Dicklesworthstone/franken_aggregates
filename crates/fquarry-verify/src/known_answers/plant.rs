//! GATE-PLANT-01 M0 known-answer battery (fixtures 1, 2, 3, 6, and 7 of §16.8).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier oracle (WP-10 / BD-021.05 / `fq-hbb`,
//! plan §16.4–§16.8, §17.4, ADR-PLANT-01..03, ADJ-E1-01, ADJ-E1-10, ADJ-E1-12, ADJ-X2-3, ADJ-X5-4,
//! KA-AGG-02/04/05/14, PX-AGG-23, G-PLANT-2, INV-PLANT-1, INV-PLANT-3). Keeps `fquarry-verify`'s
//! TCB free of `fquarry-core` and external TOML parsers (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Types defined here (`ExactCampaignLpWitness`, `DirectionalDual`, `CampaignDualScope`,
//! `DualKind`, `WhitenSolveOrder`, `NumericalConservationAccount`, `CustodyMass`, etc.) are
//! verifier-local mirrors of §16.4/§17.4 only; production plant types live in M1 `fquarry-plant`
//! (BD-031) and M2 `whiten` (`GATE-PLANT-03`), and `CustodyMass` lives in M1 `fquarry-tally`
//! (BD-028).
//!
//! Stage split (§16.8, §45.3): M0 runs fixtures 1, 2, 3, 6, and 7 in full (including `KA-AGG-14`
//! and the Whiten bypass closure). Fixtures 4 (`KA-AGG-17`), 5 (equipment & state), and 8
//! (`FA-3` `delta = 0.001` & open-wash negatives refusing `FQUARRY-REF-117`, exit 3) are M1 stages
//! owned by BD-031 and are not claimed here; `KA-AGG-20` stays with `GATE-WASH-02`.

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
use crate::known_answers::{blake3_wire_digest, require_pinned_inputs};

/// Canonical gate identifier for M0 plant known answers (§16.8, §45.3).
pub const GATE_PLANT_01_ID: &str = "GATE-PLANT-01";
/// Canonical step-roster identifier for `GATE-PLANT-01` M0.
pub const GATE_PLANT_01_ROSTER_ID: &str = "gate-plant-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-PLANT-01`.
pub const GATE_PLANT_01_CUT: &str = "m0-gate-plant-01-cut-001";
/// Fixture schema version string.
pub const PLANT_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_plant_01.fixture.v1";

/// Explicit stage-partition metadata (§16.8 Stages, §45.3): records M0 scope vs M1 (BD-031),
/// M2 (GATE-PLANT-03 / WP-23), and GATE-WASH-02 (KA-AGG-20).
pub const GATE_PLANT_01_M0_FIXTURE_GROUPS: [&str; 5] = [
    "fixture-1-lp-cases-a-e",
    "fixture-2-ka-02-04-05-and-refuters-with-whiten-bypass",
    "fixture-3-ka-agg-14-whiten-order",
    "fixture-6-global-conservation-px-agg-23",
    "fixture-7-reported-slate-e273",
];
pub const GATE_PLANT_01_M1_BD031_ONLY_GROUPS: [&str; 3] = [
    "fixture-4-ka-agg-17-m1-bd031",
    "fixture-5-equipment-and-state-m1-bd031",
    "fixture-8-fa3-delta-0p001-and-open-wash-m1-bd031",
];
pub const GATE_PLANT_01_M1_BD031_RERUN_GROUPS: [&str; 4] = [
    "fixture-1-lp-cases-a-e",
    "fixture-2-ka-02-04-05-and-refuters-without-whiten-bypass",
    "fixture-6-global-conservation-px-agg-23",
    "fixture-7-reported-slate-e273",
];
pub const GATE_PLANT_01_M2_GATE_PLANT_03_RECHECK_GROUPS: [&str; 2] = [
    "fixture-3-ka-agg-14-whiten-order",
    "fixture-2-whiten-bypass-closure",
];
pub const GATE_PLANT_01_EXCLUDED_WASH_GATE: &str = "KA-AGG-20:GATE-WASH-02";

/// App. I.3 / `registries/refusals.toml` refusal codes and exits frozen by `GATE-PLANT-01`.
pub const FQUARRY_REF_117: &str = "FQUARRY-REF-117";
pub const FQUARRY_REF_117_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_830: &str = "FQUARRY-REF-830";
pub const FQUARRY_REF_830_EXIT: u8 = 4;
pub const FQUARRY_REF_831: &str = "FQUARRY-REF-831";
pub const FQUARRY_REF_831_EXIT: u8 = 3;
pub const FQUARRY_REF_832: &str = "FQUARRY-REF-832";
pub const FQUARRY_REF_832_EXIT: u8 = 3;
pub const FQUARRY_REF_833: &str = "FQUARRY-REF-833";
pub const FQUARRY_REF_833_EXIT: u8 = 4;
pub const FQUARRY_REF_834: &str = "FQUARRY-REF-834";
pub const FQUARRY_REF_834_EXIT: u8 = 4;
pub const FQUARRY_REF_835: &str = "FQUARRY-REF-835";
pub const FQUARRY_REF_835_EXIT: u8 = 4;

/// Registered refusal-code/exit pairs verified against live `registries/refusals.toml` (`fq-hbb`).
pub const REGISTERED_PLANT_REFUSALS: [(&str, u8); 8] = [
    (FQUARRY_REF_117, FQUARRY_REF_117_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_830, FQUARRY_REF_830_EXIT),
    (FQUARRY_REF_831, FQUARRY_REF_831_EXIT),
    (FQUARRY_REF_832, FQUARRY_REF_832_EXIT),
    (FQUARRY_REF_833, FQUARRY_REF_833_EXIT),
    (FQUARRY_REF_834, FQUARRY_REF_834_EXIT),
    (FQUARRY_REF_835, FQUARRY_REF_835_EXIT),
];

/// Exact 10-case step IDs in canonical roster order.
pub const GATE_PLANT_01_STEP_IDS: [&str; 10] = [
    "lp-case-a",
    "lp-case-b",
    "lp-case-c",
    "lp-case-d",
    "lp-case-e",
    "ka-agg-02-04-05",
    "refuters-b2-b1",
    "ka-agg-14-whiten",
    "conservation-px-agg-23",
    "reported-slate-e273",
];

/// Exact 10-case identifiers in canonical roster order.
pub const GATE_PLANT_01_CASE_IDS: [&str; 10] = [
    "PLANT-LP-A",
    "PLANT-LP-B",
    "PLANT-LP-C",
    "PLANT-LP-D",
    "PLANT-LP-E",
    "PLANT-KA-02-04-05",
    "PLANT-REFUTERS",
    "PLANT-KA-14",
    "PLANT-CONSERVATION",
    "PLANT-SLATE-E273",
];

/// Exact 11 negative-control step IDs in canonical roster order.
pub const GATE_PLANT_01_NEGATIVE_CONTROL_IDS: [&str; 11] = [
    "neg-01-lp-cents-before-cert",
    "neg-02-lp-infeasible-rhs",
    "neg-03-wet-dry-two-world-indeterminate",
    "neg-04-rank1-split-unidentified",
    "neg-05-b1-trapped-oversize",
    "neg-06-ka14-wrong-forward-order",
    "neg-07-ka14-forced-trapped-fine",
    "neg-08-conservation-900kg-drift",
    "neg-09-conservation-opposite-sign-excursion",
    "neg-10-slate-reject-moisture-loss",
    "neg-11-slate-unclosed-water",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGatePlant01V1`.
pub const PINNED_GATE_PLANT_01_FIXTURES: [(&str, &str); 10] = [
    (
        "lp-case-a",
        include_str!("../../fixtures/known_answers/gate-plant-01/lp-case-a.toml"),
    ),
    (
        "lp-case-b",
        include_str!("../../fixtures/known_answers/gate-plant-01/lp-case-b.toml"),
    ),
    (
        "lp-case-c",
        include_str!("../../fixtures/known_answers/gate-plant-01/lp-case-c.toml"),
    ),
    (
        "lp-case-d",
        include_str!("../../fixtures/known_answers/gate-plant-01/lp-case-d.toml"),
    ),
    (
        "lp-case-e",
        include_str!("../../fixtures/known_answers/gate-plant-01/lp-case-e.toml"),
    ),
    (
        "ka-agg-02-04-05",
        include_str!("../../fixtures/known_answers/gate-plant-01/ka-agg-02-04-05.toml"),
    ),
    (
        "refuters-b2-b1",
        include_str!("../../fixtures/known_answers/gate-plant-01/refuters-b2-b1.toml"),
    ),
    (
        "ka-agg-14-whiten",
        include_str!("../../fixtures/known_answers/gate-plant-01/ka-agg-14-whiten.toml"),
    ),
    (
        "conservation-px-agg-23",
        include_str!("../../fixtures/known_answers/gate-plant-01/conservation-px-agg-23.toml"),
    ),
    (
        "reported-slate-e273",
        include_str!("../../fixtures/known_answers/gate-plant-01/reported-slate-e273.toml"),
    ),
];

/// Typed refusal produced by plant LP, Whiten, conservation, slate, or battery proof checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlantRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl PlantRefusal {
    pub fn conservation_or_balance(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_117.to_string(),
            exit_code: FQUARRY_REF_117_EXIT,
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

    pub fn regime_box(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_830.to_string(),
            exit_code: FQUARRY_REF_830_EXIT,
            detail: detail.into(),
        }
    }

    pub fn whiten_trapped_or_cap(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_831.to_string(),
            exit_code: FQUARRY_REF_831_EXIT,
            detail: detail.into(),
        }
    }

    pub fn wash_cap(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_832.to_string(),
            exit_code: FQUARRY_REF_832_EXIT,
            detail: detail.into(),
        }
    }

    pub fn lp_or_indeterminate(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_833.to_string(),
            exit_code: FQUARRY_REF_833_EXIT,
            detail: detail.into(),
        }
    }

    pub fn sequence_witness(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_834.to_string(),
            exit_code: FQUARRY_REF_834_EXIT,
            detail: detail.into(),
        }
    }

    pub fn circular_intake(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_835.to_string(),
            exit_code: FQUARRY_REF_835_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for PlantRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for PlantRefusal {}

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

    pub fn div_rem(&self, divisor: &Self) -> Result<(Self, Self), PlantRefusal> {
        if divisor.is_zero() {
            return Err(PlantRefusal::proof_failed("BigNat division by zero"));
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

    pub fn from_int(v: i128) -> Self {
        Self {
            neg: v < 0,
            num: BigNat::from_u128(v.unsigned_abs()),
            den: BigNat::one(),
        }
    }

    pub fn from_ratio(r: PlantRatio) -> Self {
        Self {
            neg: r.num < 0,
            num: BigNat::from_u128(r.num.unsigned_abs()),
            den: BigNat::from_u128(r.den),
        }
    }

    pub fn new(neg: bool, num: BigNat, den: BigNat) -> Result<Self, PlantRefusal> {
        if den.is_zero() {
            return Err(PlantRefusal::proof_failed("BigRat denominator is zero"));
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

    pub fn from_frac(num: i128, den: u128) -> Result<Self, PlantRefusal> {
        Self::new(
            num < 0,
            BigNat::from_u128(num.unsigned_abs()),
            BigNat::from_u128(den),
        )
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

    pub fn abs(&self) -> Self {
        Self {
            neg: false,
            num: self.num.clone(),
            den: self.den.clone(),
        }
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

    pub fn add(&self, other: &Self) -> Result<Self, PlantRefusal> {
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

    pub fn sub(&self, other: &Self) -> Result<Self, PlantRefusal> {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Result<Self, PlantRefusal> {
        if self.is_zero() || other.is_zero() {
            return Ok(Self::zero());
        }
        Self::new(
            self.neg ^ other.neg,
            self.num.mul(&other.num),
            self.den.mul(&other.den),
        )
    }

    pub fn div(&self, other: &Self) -> Result<Self, PlantRefusal> {
        if other.is_zero() {
            return Err(PlantRefusal::proof_failed("BigRat division by zero"));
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

    pub fn to_plant_ratio(&self) -> Result<PlantRatio, PlantRefusal> {
        let den = self
            .den
            .to_u128()
            .ok_or_else(|| PlantRefusal::proof_failed("BigRat denominator exceeds u128"))?;
        let mag = self
            .num
            .to_u128()
            .ok_or_else(|| PlantRefusal::proof_failed("BigRat numerator exceeds i128"))?;
        let num = if self.neg {
            if mag == (i128::MAX as u128) + 1 {
                i128::MIN
            } else if mag <= i128::MAX as u128 {
                -(mag as i128)
            } else {
                return Err(PlantRefusal::proof_failed(
                    "negative BigRat numerator below i128::MIN",
                ));
            }
        } else if mag <= i128::MAX as u128 {
            mag as i128
        } else {
            return Err(PlantRefusal::proof_failed(
                "positive BigRat numerator above i128::MAX",
            ));
        };
        PlantRatio::new(num, den)
    }

    pub fn round_half_even_scaled(&self, scale: u32) -> Result<i128, PlantRefusal> {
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
            .ok_or_else(|| PlantRefusal::proof_failed("rounded integer exceeds i128"))?;
        if self.neg && mag > 0 {
            if mag == (i128::MAX as u128) + 1 {
                Ok(i128::MIN)
            } else if mag <= i128::MAX as u128 {
                Ok(-(mag as i128))
            } else {
                Err(PlantRefusal::proof_failed(
                    "rounded integer below i128::MIN",
                ))
            }
        } else if mag <= i128::MAX as u128 {
            Ok(mag as i128)
        } else {
            Err(PlantRefusal::proof_failed(
                "rounded integer above i128::MAX",
            ))
        }
    }

    pub fn format_fixed_half_even(&self, dp: u32) -> Result<String, PlantRefusal> {
        let scaled = self.round_half_even_scaled(dp)?;
        let sign = if scaled < 0 { "-" } else { "" };
        let mag = scaled.unsigned_abs();
        if dp == 0 {
            return Ok(format!("{sign}{mag}"));
        }
        let factor = 10u128
            .checked_pow(dp)
            .ok_or_else(|| PlantRefusal::proof_failed("decimal places overflow"))?;
        let whole = mag / factor;
        let frac = mag % factor;
        let width = dp as usize;
        Ok(format!("{sign}{whole}.{frac:0width$}"))
    }

    /// Exact zero-float relative error check: `|self - reference| <= max_rel * max(|reference|, 1)`.
    pub fn within_rel_tol(&self, reference: &Self, max_rel: &Self) -> Result<bool, PlantRefusal> {
        let diff = self.sub(reference)?.abs();
        let ref_abs = reference.abs();
        let one = Self::one();
        let scale = if ref_abs > one { ref_abs } else { one };
        let bound = max_rel.mul(&scale)?;
        Ok(diff <= bound)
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
pub struct PlantRatio {
    num: i128,
    den: u128,
}

impl PlantRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, PlantRefusal> {
        if den == 0 {
            return Err(PlantRefusal::proof_failed("PlantRatio denominator is zero"));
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

    pub fn to_big(self) -> BigRat {
        BigRat::from_ratio(self)
    }

    pub fn to_canonical_json(self) -> String {
        format!(r#"{{"num":"{}","den":"{}"}}"#, self.num, self.den)
    }

    /// Strict decoder for §12.4 canonical `ExactRatio` JSON strings (`{"num":"<i128>","den":"<u128>"}`).
    pub fn parse_canonical_json(s: &str) -> Result<Self, PlantRefusal> {
        let rest = s.strip_prefix(r#"{"num":""#).ok_or_else(|| {
            PlantRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: must start with `{{\"num\":\"`"
            ))
        })?;
        let (num_str, rest) = rest.split_once(r#"","den":""#).ok_or_else(|| {
            PlantRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: missing `\",\"den\":\"` separator"
            ))
        })?;
        let den_str = rest.strip_suffix(r#""}"#).ok_or_else(|| {
            PlantRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: must end with `\"}}`"
            ))
        })?;
        if num_str.is_empty() || den_str.is_empty() {
            return Err(PlantRefusal::proof_failed(format!(
                "invalid canonical ExactRatio `{s}`: empty num or den"
            )));
        }
        let num: i128 = num_str.parse().map_err(|_| {
            PlantRefusal::proof_failed(format!("invalid ExactRatio numerator `{num_str}` in `{s}`"))
        })?;
        let den: u128 = den_str.parse().map_err(|_| {
            PlantRefusal::proof_failed(format!(
                "invalid ExactRatio denominator `{den_str}` in `{s}`"
            ))
        })?;
        if den == 0 {
            return Err(PlantRefusal::proof_failed(format!(
                "invalid ExactRatio `{s}`: denominator must be positive"
            )));
        }
        let canonical = Self::new(num, den)?;
        if canonical.to_canonical_json() != s {
            return Err(PlantRefusal::proof_failed(format!(
                "non-canonical ExactRatio `{s}`; canonical form is `{}`",
                canonical.to_canonical_json()
            )));
        }
        Ok(canonical)
    }
}

impl Ord for PlantRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_big().cmp(&other.to_big())
    }
}

impl PartialOrd for PlantRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ============================================================================
// Verifier-local §16.4 and §17.4 domain mirror types
// ============================================================================

/// Mass unit scale for exact rescaling invariance (`st <-> kst`, property test (e)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlantMassScale {
    ShortTon,
    KiloShortTon,
}

impl PlantMassScale {
    pub fn factor_to_st(self) -> BigRat {
        match self {
            Self::ShortTon => BigRat::one(),
            Self::KiloShortTon => BigRat::from_int(1_000),
        }
    }
}

/// Time unit scale for exact rescaling invariance (`h <-> min`, property test (e)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlantTimeScale {
    Hour,
    Minute,
}

impl PlantTimeScale {
    pub fn factor_to_hours(self) -> Result<BigRat, PlantRefusal> {
        match self {
            Self::Hour => Ok(BigRat::one()),
            Self::Minute => BigRat::from_frac(1, 60),
        }
    }
}

/// Typed constraint key mirror (§16.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ConstraintKey(pub String);

/// Typed feasible schedule reference mirror (§16.4, §26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FeasibleScheduleRef(pub String);

/// Typed mass-component identifier mirror (§17.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MassComponentId(pub String);

/// Typed LP dual family tag (§16.4, INV-PLANT-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DualKind {
    PiH,
    Kappa,
    Mu,
    Water,
    Pond,
}

impl DualKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PiH => "PiH",
            Self::Kappa => "Kappa",
            Self::Mu => "Mu",
            Self::Water => "Water",
            Self::Pond => "Pond",
        }
    }
}

/// Scope of a certified campaign LP directional dual (§16.4, ADR-PLANT-02).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CampaignDualScope {
    Relaxation { lp: WireDigest },
    FixedAdmittedSequence { schedule: FeasibleScheduleRef },
}

/// Exact zero-float rational validity range for a directional dual (`None` = unbounded).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidRange {
    pub lower: Option<BigRat>,
    pub upper: Option<BigRat>,
}

/// Verifier-local mirror of §16.4 `ExactCampaignLpWitness` (unrounded rational primal & objective).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactCampaignLpWitness {
    pub lp_input_digest: WireDigest,
    pub objective_usd: BigRat,
    /// Canonical variable order: `[t1, t2, x0, x1, x2, x3, w0, w1, w2, w3]`.
    pub primal: Vec<BigRat>,
}

/// Verifier-local mirror of §16.4 `DirectionalDual` (zero-float exact rationals).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectionalDual {
    pub constraint_id: ConstraintKey,
    pub basis_kind: DualKind,
    pub scope: CampaignDualScope,
    pub plus_usd_per_unit: BigRat,
    pub minus_usd_per_unit: BigRat,
    pub valid_range: ValidRange,
    pub is_degenerate: bool,
}

/// Source of objectives passed into sensitivity certification (enforces "before cents" rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensitivityObjectiveSource {
    UnroundedExactWitness,
    MoneyCentsQuantized,
}

/// Verifier-local mirror of §16.4 `WhitenSolveOrder` (ADR-PLANT-03).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WhitenSolveOrder {
    AscendingBackSubstitution,
    DecreasingDiameter {
        external_to_solver: Vec<usize>,
        permutation_digest: WireDigest,
    },
}

/// Verifier-local mirror of §16.4 `NumericalConservationAccount` (INV-PLANT-1, PX-AGG-23).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericalConservationAccount {
    pub component: MassComponentId,
    pub path: String,
    pub episode: String,
    pub signed_residual_kg: BigRat,
    pub absolute_residual_sum_kg: BigRat,
    pub episode_bound_kg: BigRat,
    pub steps: u64,
    pub custody_closure: bool,
}

impl NumericalConservationAccount {
    pub fn new(
        component: MassComponentId,
        path: impl Into<String>,
        episode: impl Into<String>,
        episode_bound_kg: BigRat,
    ) -> Result<Self, PlantRefusal> {
        if episode_bound_kg.is_negative() {
            return Err(PlantRefusal::conservation_or_balance(
                "episode_bound_kg must be non-negative",
            ));
        }
        Ok(Self {
            component,
            path: path.into(),
            episode: episode.into(),
            signed_residual_kg: BigRat::zero(),
            absolute_residual_sum_kg: BigRat::zero(),
            episode_bound_kg,
            steps: 0,
            custody_closure: true,
        })
    }

    pub fn record_residual(&mut self, residual_kg: &BigRat) -> Result<(), PlantRefusal> {
        self.signed_residual_kg = self.signed_residual_kg.add(residual_kg)?;
        self.absolute_residual_sum_kg = self.absolute_residual_sum_kg.add(&residual_kg.abs())?;
        self.steps = self.steps.saturating_add(1);
        self.custody_closure = self.signed_residual_kg.abs() <= self.episode_bound_kg
            && self.absolute_residual_sum_kg <= self.episode_bound_kg;
        Ok(())
    }

    /// Record `count` identical residual steps in exact O(1) arithmetic (e.g. 100,000 * 0.009 kg).
    pub fn record_repeated_residual(
        &mut self,
        residual_kg: &BigRat,
        count: u64,
    ) -> Result<(), PlantRefusal> {
        let mult = BigRat::from_int(i128::from(count));
        self.signed_residual_kg = self.signed_residual_kg.add(&residual_kg.mul(&mult)?)?;
        self.absolute_residual_sum_kg = self
            .absolute_residual_sum_kg
            .add(&residual_kg.abs().mul(&mult)?)?;
        self.steps = self.steps.saturating_add(count);
        self.custody_closure = self.signed_residual_kg.abs() <= self.episode_bound_kg
            && self.absolute_residual_sum_kg <= self.episode_bound_kg;
        Ok(())
    }

    /// Enforce global closure before exact custody promotion (INV-PLANT-1, PX-AGG-23).
    pub fn check_global_closure(&self) -> Result<(), PlantRefusal> {
        if self.signed_residual_kg.abs() > self.episode_bound_kg
            || self.absolute_residual_sum_kg > self.episode_bound_kg
        {
            return Err(PlantRefusal::conservation_or_balance(format!(
                "global conservation account `{}` failed: signed={}, abs_sum={}, bound={}",
                self.episode,
                self.signed_residual_kg.to_canonical_json(),
                self.absolute_residual_sum_kg.to_canonical_json(),
                self.episode_bound_kg.to_canonical_json()
            )));
        }
        Ok(())
    }
}

/// Verifier-local mirror of §17.4 `CustodyMass` (integer dry-by-component and water quanta).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustodyMass {
    pub quantum_kg: PlantRatio,
    pub dry_by_component: Vec<(MassComponentId, u128)>,
    pub water: u128,
}

impl CustodyMass {
    pub fn total_dry_quanta(&self) -> Result<u128, PlantRefusal> {
        let mut sum = 0u128;
        for (_, q) in &self.dry_by_component {
            sum = sum.checked_add(*q).ok_or_else(|| {
                PlantRefusal::conservation_or_balance("CustodyMass dry quanta overflow")
            })?;
        }
        Ok(sum)
    }

    /// Subdivide `source` into `(part_a, q_a)` and `(part_b, q_b)` requiring exact conservation.
    pub fn subdivide_component(
        &mut self,
        source: &MassComponentId,
        part_a: MassComponentId,
        q_a: u128,
        part_b: MassComponentId,
        q_b: u128,
    ) -> Result<(), PlantRefusal> {
        let pos = self
            .dry_by_component
            .iter()
            .position(|(id, _)| id == source)
            .ok_or_else(|| {
                PlantRefusal::conservation_or_balance(format!(
                    "component `{}` not found for subdivision",
                    source.0
                ))
            })?;
        let orig = self.dry_by_component[pos].1;
        let sum = q_a
            .checked_add(q_b)
            .ok_or_else(|| PlantRefusal::conservation_or_balance("subdivision quanta overflow"))?;
        if sum != orig {
            return Err(PlantRefusal::conservation_or_balance(format!(
                "subdivision mismatch: {q_a} + {q_b} != {orig}"
            )));
        }
        self.dry_by_component.remove(pos);
        self.add_to_component(part_a, q_a)?;
        self.add_to_component(part_b, q_b)?;
        Ok(())
    }

    /// Merge two components into `target` preserving exact total quanta.
    pub fn merge_components(
        &mut self,
        src_a: &MassComponentId,
        src_b: &MassComponentId,
        target: MassComponentId,
    ) -> Result<(), PlantRefusal> {
        if src_a == src_b {
            return Err(PlantRefusal::conservation_or_balance(
                "cannot merge identical component with itself",
            ));
        }
        let pos_a = self
            .dry_by_component
            .iter()
            .position(|(id, _)| id == src_a)
            .ok_or_else(|| PlantRefusal::conservation_or_balance("merge source A missing"))?;
        let qa = self.dry_by_component.remove(pos_a).1;
        let pos_b = self
            .dry_by_component
            .iter()
            .position(|(id, _)| id == src_b)
            .ok_or_else(|| PlantRefusal::conservation_or_balance("merge source B missing"))?;
        let qb = self.dry_by_component.remove(pos_b).1;
        let sum = qa
            .checked_add(qb)
            .ok_or_else(|| PlantRefusal::conservation_or_balance("merge quanta overflow"))?;
        self.add_to_component(target, sum)
    }

    /// Transfer `quanta` from `src` to `dst` idempotently using `seen_tx_ids` (retries do not double-move).
    pub fn transfer_idempotent(
        &mut self,
        tx_id: &str,
        seen_tx_ids: &mut BTreeSet<String>,
        src: &MassComponentId,
        dst: MassComponentId,
        quanta: u128,
    ) -> Result<(), PlantRefusal> {
        if !seen_tx_ids.insert(tx_id.to_string()) {
            return Ok(());
        }
        let pos = self
            .dry_by_component
            .iter()
            .position(|(id, _)| id == src)
            .ok_or_else(|| PlantRefusal::conservation_or_balance("transfer source missing"))?;
        if self.dry_by_component[pos].1 < quanta {
            return Err(PlantRefusal::conservation_or_balance(
                "transfer exceeds available component quanta (negative stock refused)",
            ));
        }
        self.dry_by_component[pos].1 -= quanta;
        self.add_to_component(dst, quanta)
    }

    fn add_to_component(&mut self, id: MassComponentId, quanta: u128) -> Result<(), PlantRefusal> {
        if let Some((_, existing)) = self.dry_by_component.iter_mut().find(|(k, _)| k == &id) {
            *existing = existing.checked_add(quanta).ok_or_else(|| {
                PlantRefusal::conservation_or_balance("component quanta overflow")
            })?;
        } else {
            self.dry_by_component.push((id, quanta));
        }
        Ok(())
    }
}

// ============================================================================
// Exact rational Campaign LP engine (Two-Phase Simplex + independent 2D vertex)
// ============================================================================

/// Campaign LP problem specification matching R2 §2.17 / X5 Cases A–E.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignLpProblem {
    pub hours_limit: BigRat,
    pub feed_cost_usd_per_st: BigRat,
    pub s1_feed_tph: BigRat,
    pub s2_feed_tph: BigRat,
    pub s1_product_tph: [BigRat; 4],
    pub s2_product_tph: [BigRat; 4],
    pub contributions_usd_per_st: [BigRat; 4],
    pub overflow_costs_usd_per_st: [BigRat; 4],
    pub caps_dry_st: [BigRat; 4],
    pub balance_injections_dry_st: [BigRat; 4],
}

impl CampaignLpProblem {
    pub fn input_digest(&self) -> Result<WireDigest, PlantRefusal> {
        let payload = serde_json::json!({
            "balance_injections_dry_st": self.balance_injections_dry_st.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            "caps_dry_st": self.caps_dry_st.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            "contributions_usd_per_st": self.contributions_usd_per_st.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            "feed_cost_usd_per_st": self.feed_cost_usd_per_st.to_canonical_json(),
            "hours_limit": self.hours_limit.to_canonical_json(),
            "overflow_costs_usd_per_st": self.overflow_costs_usd_per_st.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            "s1_feed_tph": self.s1_feed_tph.to_canonical_json(),
            "s1_product_tph": self.s1_product_tph.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            "s2_feed_tph": self.s2_feed_tph.to_canonical_json(),
            "s2_product_tph": self.s2_product_tph.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
        });
        let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
            .map_err(|e| PlantRefusal::proof_failed(format!("LP digest JCS error: {e}")))?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Rescale mass (`st <-> kst`) and time (`h <-> min`) units identically while keeping USD fixed.
    pub fn rescaled(
        &self,
        mass_scale: PlantMassScale,
        time_scale: PlantTimeScale,
    ) -> Result<Self, PlantRefusal> {
        let mf = mass_scale.factor_to_st();
        let tf = time_scale.factor_to_hours()?;
        let rate_factor = tf.div(&mf)?; // (mass_unit / time_unit) per (st / h)
        let mut s1_p = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        let mut s2_p = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        let mut c = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        let mut d = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        let mut k = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        let mut inj = [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ];
        for j in 0..4 {
            s1_p[j] = self.s1_product_tph[j].mul(&rate_factor)?;
            s2_p[j] = self.s2_product_tph[j].mul(&rate_factor)?;
            c[j] = self.contributions_usd_per_st[j].mul(&mf)?;
            d[j] = self.overflow_costs_usd_per_st[j].mul(&mf)?;
            k[j] = self.caps_dry_st[j].div(&mf)?;
            inj[j] = self.balance_injections_dry_st[j].div(&mf)?;
        }
        Ok(Self {
            hours_limit: self.hours_limit.div(&tf)?,
            feed_cost_usd_per_st: self.feed_cost_usd_per_st.mul(&mf)?,
            s1_feed_tph: self.s1_feed_tph.mul(&rate_factor)?,
            s2_feed_tph: self.s2_feed_tph.mul(&rate_factor)?,
            s1_product_tph: s1_p,
            s2_product_tph: s2_p,
            contributions_usd_per_st: c,
            overflow_costs_usd_per_st: d,
            caps_dry_st: k,
            balance_injections_dry_st: inj,
        })
    }
}

/// Complete exact solution from Two-Phase Simplex + independent vertex cross-check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignLpSolution {
    pub witness: ExactCampaignLpWitness,
    pub t1: BigRat,
    pub t2: BigRat,
    pub idle: BigRat,
    pub produced: [BigRat; 4],
    pub sold: [BigRat; 4],
    pub overflow: [BigRat; 4],
    pub simplex_pi_h: BigRat,
    pub simplex_kappa: [BigRat; 4],
    pub simplex_mu: [BigRat; 4],
    pub dual_objective_usd: BigRat,
    pub primal_residual: BigRat,
    pub dual_residual: BigRat,
    pub complementarity_gap: BigRat,
}

/// Exact certified sensitivity bundle produced strictly from unrounded `ExactCampaignLpWitness`es.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedCampaignSensitivities {
    pub base: CampaignLpSolution,
    pub pi_h: DirectionalDual,
    pub kappas: [DirectionalDual; 4],
    pub mus: [DirectionalDual; 4],
    pub certified_before_cents: bool,
    pub objective_cents_half_even: i128,
}

fn intersect_2d_exact(
    l1: (&BigRat, &BigRat, &BigRat),
    l2: (&BigRat, &BigRat, &BigRat),
) -> Result<Option<(BigRat, BigRat)>, PlantRefusal> {
    let (a1, b1, c1) = l1;
    let (a2, b2, c2) = l2;
    let det = a1.mul(b2)?.sub(&b1.mul(a2)?)?;
    if det.is_zero() {
        return Ok(None);
    }
    let x = c1.mul(b2)?.sub(&b1.mul(c2)?)?.div(&det)?;
    let y = a1.mul(c2)?.sub(&c1.mul(a2)?)?.div(&det)?;
    Ok(Some((x, y)))
}

/// Independent exact rational 2D vertex enumerator over `BigRat` (zero floats).
pub fn solve_campaign_lp_vertices(
    prob: &CampaignLpProblem,
) -> Result<(BigRat, BigRat, BigRat), PlantRefusal> {
    if prob.hours_limit.is_negative() || prob.caps_dry_st.iter().any(BigRat::is_negative) {
        return Err(PlantRefusal::lp_or_indeterminate(
            "campaign LP RHS contains negative hours_limit or negative cap (infeasible)",
        ));
    }
    let zero = BigRat::zero();
    let one = BigRat::one();
    let mut lines: Vec<(BigRat, BigRat, BigRat)> = Vec::with_capacity(11);
    lines.push((one.clone(), one.clone(), prob.hours_limit.clone()));
    for j in 0..4 {
        lines.push((
            prob.s1_product_tph[j].clone(),
            prob.s2_product_tph[j].clone(),
            prob.caps_dry_st[j].sub(&prob.balance_injections_dry_st[j])?,
        ));
        lines.push((
            prob.s1_product_tph[j].clone(),
            prob.s2_product_tph[j].clone(),
            prob.balance_injections_dry_st[j].neg(),
        ));
    }
    lines.push((one.clone(), zero.clone(), zero.clone()));
    lines.push((zero.clone(), one, zero.clone()));

    let mut best: Option<(BigRat, BigRat, BigRat)> = None;
    for i in 0..lines.len() {
        for k in (i + 1)..lines.len() {
            let Some((t1, t2)) = intersect_2d_exact(
                (&lines[i].0, &lines[i].1, &lines[i].2),
                (&lines[k].0, &lines[k].1, &lines[k].2),
            )?
            else {
                continue;
            };
            if t1.is_negative() || t2.is_negative() || t1.add(&t2)? > prob.hours_limit {
                continue;
            }
            let mut feasible = true;
            let mut obj = prob
                .feed_cost_usd_per_st
                .mul(
                    &prob
                        .s1_feed_tph
                        .mul(&t1)?
                        .add(&prob.s2_feed_tph.mul(&t2)?)?,
                )?
                .neg();
            for j in 0..4 {
                let prod_j = prob.s1_product_tph[j]
                    .mul(&t1)?
                    .add(&prob.s2_product_tph[j].mul(&t2)?)?
                    .add(&prob.balance_injections_dry_st[j])?;
                if prod_j.is_negative() {
                    feasible = false;
                    break;
                }
                let cap_j = &prob.caps_dry_st[j];
                let (sold_j, ovf_j) = if &prod_j <= cap_j {
                    (prod_j, zero.clone())
                } else {
                    (cap_j.clone(), prod_j.sub(cap_j)?)
                };
                obj = obj
                    .add(&prob.contributions_usd_per_st[j].mul(&sold_j)?)?
                    .sub(&prob.overflow_costs_usd_per_st[j].mul(&ovf_j)?)?;
            }
            if !feasible {
                continue;
            }
            match &best {
                None => best = Some((obj, t1, t2)),
                Some((b_obj, _, _)) if &obj > b_obj => best = Some((obj, t1, t2)),
                _ => {}
            }
        }
    }
    best.ok_or_else(|| PlantRefusal::lp_or_indeterminate("campaign LP feasible polytope is empty"))
}

/// Pivot a simplex tableau at `(pivot_row, pivot_col)` in exact `BigRat` arithmetic.
fn simplex_pivot(
    tab: &mut [Vec<BigRat>],
    pivot_row: usize,
    pivot_col: usize,
) -> Result<(), PlantRefusal> {
    let piv = tab[pivot_row][pivot_col].clone();
    if piv.is_zero() {
        return Err(PlantRefusal::lp_or_indeterminate("zero simplex pivot"));
    }
    for cell in &mut tab[pivot_row] {
        *cell = cell.div(&piv)?;
    }
    let piv_row_vals = tab[pivot_row].clone();
    for (r, row) in tab.iter_mut().enumerate() {
        if r == pivot_row {
            continue;
        }
        let factor = row[pivot_col].clone();
        if factor.is_zero() {
            continue;
        }
        for (cell, piv_val) in row.iter_mut().zip(piv_row_vals.iter()) {
            let sub = factor.mul(piv_val)?;
            *cell = cell.sub(&sub)?;
        }
    }
    Ok(())
}

/// Run Bland's-rule primal simplex on a feasible tableau whose last row is the reduced-cost row
/// (maximizing objective: enter first column `c < nvars` with `tab[obj_row][c] > 0`).
fn run_bland_simplex(
    tab: &mut [Vec<BigRat>],
    basis: &mut [usize],
    nvars: usize,
    max_iters: usize,
) -> Result<(), PlantRefusal> {
    let m = basis.len();
    let obj_row = m;
    let rhs_col = tab[0].len() - 1;

    for _ in 0..max_iters {
        // Bland's rule: lowest-index variable with strictly positive reduced cost.
        let entering = (0..nvars).find(|&c| tab[obj_row][c].is_positive());
        let Some(enter_col) = entering else {
            return Ok(());
        };

        // Minimum ratio test with Bland's tie-break (lowest basic variable index).
        let mut best_row: Option<(usize, BigRat, usize)> = None;
        for r in 0..m {
            let a_rc = &tab[r][enter_col];
            if !a_rc.is_positive() {
                continue;
            }
            let ratio = tab[r][rhs_col].div(a_rc)?;
            let var_id = basis[r];
            let take = match &best_row {
                None => true,
                Some((_, best_ratio, best_var)) => {
                    ratio < *best_ratio || (ratio == *best_ratio && var_id < *best_var)
                }
            };
            if take {
                best_row = Some((r, ratio, var_id));
            }
        }
        let Some((leave_row, _, _)) = best_row else {
            return Err(PlantRefusal::lp_or_indeterminate(
                "campaign LP is unbounded",
            ));
        };
        simplex_pivot(tab, leave_row, enter_col)?;
        basis[leave_row] = enter_col;
    }
    Err(PlantRefusal::lp_or_indeterminate(
        "exact simplex exceeded iteration bound",
    ))
}

/// Exact Two-Phase Simplex solver for the 10-variable campaign LP over `BigRat`, cross-checked
/// against the independent 2D vertex enumerator (proves primal residual = 0, dual residual = 0,
/// strong duality `primal_obj == dual_obj`, complementarity gap = 0).
pub fn solve_campaign_lp(prob: &CampaignLpProblem) -> Result<CampaignLpSolution, PlantRefusal> {
    if prob.hours_limit.is_negative() || prob.caps_dry_st.iter().any(BigRat::is_negative) {
        return Err(PlantRefusal::lp_or_indeterminate(
            "campaign LP RHS contains negative hours_limit or cap (infeasible)",
        ));
    }

    // Variables:
    //  0: t1, 1: t2, 2..6: x0..3, 6..10: w0..3, 10: s_H, 11..15: s_K0..3
    // Plus artificial variables (15..15+n_art) ONLY for balance rows with balance_injections[j] < 0.
    let base_vars = 15usize;
    let mut neg_bal_rows: Vec<usize> = Vec::new();
    for (j, inj) in prob.balance_injections_dry_st.iter().enumerate() {
        if inj.is_negative() {
            neg_bal_rows.push(j);
        }
    }
    let n_art = neg_bal_rows.len();
    let total_vars = base_vars + n_art;
    let rhs_col = total_vars;
    let m = 9usize; // row 0: H, rows 1..5: K0..3, rows 5..9: bal0..3

    let zero = BigRat::zero();
    let one = BigRat::one();
    let mut tab = vec![vec![zero.clone(); total_vars + 1]; m + 1];
    let mut basis = vec![0usize; m];

    // Row 0: t1 + t2 + s_H = H
    tab[0][0] = one.clone();
    tab[0][1] = one.clone();
    tab[0][10] = one.clone();
    tab[0][rhs_col] = prob.hours_limit.clone();
    basis[0] = 10;

    // Rows 1..5: x_j + s_Kj = K_j
    for j in 0..4 {
        let r = 1 + j;
        tab[r][2 + j] = one.clone();
        tab[r][11 + j] = one.clone();
        tab[r][rhs_col] = prob.caps_dry_st[j].clone();
        basis[r] = 11 + j;
    }

    // Rows 5..9: x_j + w_j - r1_j t1 - r2_j t2 = inj_j
    let mut art_idx = 0usize;
    for j in 0..4 {
        let r = 5 + j;
        if prob.balance_injections_dry_st[j].is_negative() {
            // Negate row so RHS >= 0: -x_j - w_j + r1_j t1 + r2_j t2 + a = -inj_j
            tab[r][0] = prob.s1_product_tph[j].clone();
            tab[r][1] = prob.s2_product_tph[j].clone();
            tab[r][2 + j] = one.neg();
            tab[r][6 + j] = one.neg();
            let a_col = base_vars + art_idx;
            tab[r][a_col] = one.clone();
            tab[r][rhs_col] = prob.balance_injections_dry_st[j].neg();
            basis[r] = a_col;
            art_idx += 1;
        } else {
            tab[r][0] = prob.s1_product_tph[j].neg();
            tab[r][1] = prob.s2_product_tph[j].neg();
            tab[r][2 + j] = one.clone();
            tab[r][6 + j] = one.clone();
            tab[r][rhs_col] = prob.balance_injections_dry_st[j].clone();
            basis[r] = 6 + j;
        }
    }

    // Phase I if any artificial variable exists: maximize -sum(a_k).
    if n_art > 0 {
        for k in 0..n_art {
            tab[m][base_vars + k] = one.neg();
        }
        // Eliminate basic artificial variables from the Phase-I objective row.
        for r in 0..m {
            if basis[r] >= base_vars {
                let row_r = tab[r].clone();
                for (obj_cell, val) in tab[m].iter_mut().zip(row_r.iter()) {
                    *obj_cell = obj_cell.add(val)?;
                }
            }
        }
        run_bland_simplex(&mut tab, &mut basis, total_vars, 200)?;
        // Objective value is -tab[m][rhs_col]; must be 0 for feasibility.
        if !tab[m][rhs_col].is_zero() {
            return Err(PlantRefusal::lp_or_indeterminate(
                "campaign LP infeasible in Phase I exact simplex",
            ));
        }
        // Pivot out any remaining degenerate basic artificial variable.
        for r in 0..m {
            if basis[r] >= base_vars
                && let Some(col) = (0..base_vars).find(|&c| !tab[r][c].is_zero())
            {
                simplex_pivot(&mut tab, r, col)?;
                basis[r] = col;
            }
        }
        // Drop artificial columns before Phase II.
        let mut new_tab = vec![vec![zero.clone(); base_vars + 1]; m + 1];
        for r in 0..m {
            new_tab[r][..base_vars].clone_from_slice(&tab[r][..base_vars]);
            new_tab[r][base_vars] = tab[r][rhs_col].clone();
        }
        tab = new_tab;
    }

    // Phase II: build true objective row c^T y over the 15 structural+slack variables.
    let mut obj_c = vec![zero.clone(); base_vars];
    obj_c[0] = prob.feed_cost_usd_per_st.mul(&prob.s1_feed_tph)?.neg();
    obj_c[1] = prob.feed_cost_usd_per_st.mul(&prob.s2_feed_tph)?.neg();
    for j in 0..4 {
        obj_c[2 + j] = prob.contributions_usd_per_st[j].clone();
        obj_c[6 + j] = prob.overflow_costs_usd_per_st[j].neg();
    }
    let rhs_p2 = base_vars;
    tab[m][..base_vars].clone_from_slice(&obj_c);
    tab[m][rhs_p2] = zero.clone();
    // Eliminate basic variables from Phase-II objective row: rc = c - c_B^T B^-1 A, rhs = -c_B^T x_B.
    for r in 0..m {
        let cb = obj_c[basis[r]].clone();
        if cb.is_zero() {
            continue;
        }
        let row_r = tab[r].clone();
        for (obj_cell, val) in tab[m].iter_mut().zip(row_r.iter()) {
            let sub = cb.mul(val)?;
            *obj_cell = obj_cell.sub(&sub)?;
        }
    }

    run_bland_simplex(&mut tab, &mut basis, base_vars, 200)?;

    // Extract primal vector [t1, t2, x0..3, w0..3].
    let mut vars = vec![zero.clone(); base_vars];
    for r in 0..m {
        vars[basis[r]] = tab[r][rhs_p2].clone();
    }
    let primal = vars[0..10].to_vec();
    let t1 = primal[0].clone();
    let t2 = primal[1].clone();
    let idle = prob.hours_limit.sub(&t1)?.sub(&t2)?;
    let sold = [
        primal[2].clone(),
        primal[3].clone(),
        primal[4].clone(),
        primal[5].clone(),
    ];
    let overflow = [
        primal[6].clone(),
        primal[7].clone(),
        primal[8].clone(),
        primal[9].clone(),
    ];
    let mut produced = [zero.clone(), zero.clone(), zero.clone(), zero.clone()];
    for (j, prod_slot) in produced.iter_mut().enumerate() {
        *prod_slot = prob.s1_product_tph[j]
            .mul(&t1)?
            .add(&prob.s2_product_tph[j].mul(&t2)?)?
            .add(&prob.balance_injections_dry_st[j])?;
    }

    // Recompute objective directly from the exact primal and pinned LP inputs (§16.8).
    let mut recomputed_obj = prob
        .feed_cost_usd_per_st
        .mul(
            &prob
                .s1_feed_tph
                .mul(&t1)?
                .add(&prob.s2_feed_tph.mul(&t2)?)?,
        )?
        .neg();
    for j in 0..4 {
        recomputed_obj = recomputed_obj
            .add(&prob.contributions_usd_per_st[j].mul(&sold[j])?)?
            .sub(&prob.overflow_costs_usd_per_st[j].mul(&overflow[j])?)?;
    }

    // Extract exact dual vector directly from the optimal reduced costs.
    let pi_h = tab[m][10].neg();
    let kappa = [
        tab[m][11].neg(),
        tab[m][12].neg(),
        tab[m][13].neg(),
        tab[m][14].neg(),
    ];
    // For w_j (col 6+j): rc(w_j) = -d_j - mu_j  =>  mu_j = -d_j - rc(w_j).
    let mu = [
        prob.overflow_costs_usd_per_st[0].neg().sub(&tab[m][6])?,
        prob.overflow_costs_usd_per_st[1].neg().sub(&tab[m][7])?,
        prob.overflow_costs_usd_per_st[2].neg().sub(&tab[m][8])?,
        prob.overflow_costs_usd_per_st[3].neg().sub(&tab[m][9])?,
    ];

    // Check primal residual, dual feasibility residual, and strong duality complementarity gap.
    let mut primal_residual = zero.clone();
    if t1.is_negative() {
        primal_residual = primal_residual.max(t1.abs());
    }
    if t2.is_negative() {
        primal_residual = primal_residual.max(t2.abs());
    }
    if idle.is_negative() {
        primal_residual = primal_residual.max(idle.abs());
    }
    for j in 0..4 {
        if sold[j].is_negative() {
            primal_residual = primal_residual.max(sold[j].abs());
        }
        if overflow[j].is_negative() {
            primal_residual = primal_residual.max(overflow[j].abs());
        }
        let cap_viol = sold[j].sub(&prob.caps_dry_st[j])?;
        if cap_viol.is_positive() {
            primal_residual = primal_residual.max(cap_viol);
        }
        let bal_viol = sold[j].add(&overflow[j])?.sub(&produced[j])?.abs();
        primal_residual = primal_residual.max(bal_viol);
    }

    let mut dual_residual = zero.clone();
    if pi_h.is_negative() {
        dual_residual = dual_residual.max(pi_h.abs());
    }
    for j in 0..4 {
        if kappa[j].is_negative() {
            dual_residual = dual_residual.max(kappa[j].abs());
        }
        // x_j dual constraint: kappa_j + mu_j >= c_j
        let x_viol = prob.contributions_usd_per_st[j]
            .sub(&kappa[j])?
            .sub(&mu[j])?;
        if x_viol.is_positive() {
            dual_residual = dual_residual.max(x_viol);
        }
        // w_j dual constraint: mu_j >= -d_j
        let w_viol = prob.overflow_costs_usd_per_st[j].neg().sub(&mu[j])?;
        if w_viol.is_positive() {
            dual_residual = dual_residual.max(w_viol);
        }
    }
    for (f_rate, r_vec) in [
        (&prob.s1_feed_tph, &prob.s1_product_tph),
        (&prob.s2_feed_tph, &prob.s2_product_tph),
    ] {
        let mut lhs = pi_h.clone();
        for j in 0..4 {
            lhs = lhs.sub(&r_vec[j].mul(&mu[j])?)?;
        }
        let rhs = prob.feed_cost_usd_per_st.mul(f_rate)?.neg();
        let viol = rhs.sub(&lhs)?;
        if viol.is_positive() {
            dual_residual = dual_residual.max(viol);
        }
    }

    let mut dual_objective = pi_h.mul(&prob.hours_limit)?;
    for j in 0..4 {
        dual_objective = dual_objective
            .add(&kappa[j].mul(&prob.caps_dry_st[j])?)?
            .add(&mu[j].mul(&prob.balance_injections_dry_st[j])?)?;
    }
    let complementarity_gap = recomputed_obj.sub(&dual_objective)?.abs();

    // Independent cross-check against the 2D vertex enumerator.
    let (vertex_obj, _, _) = solve_campaign_lp_vertices(prob)?;
    if vertex_obj != recomputed_obj
        || !primal_residual.is_zero()
        || !dual_residual.is_zero()
        || !complementarity_gap.is_zero()
    {
        return Err(PlantRefusal::lp_or_indeterminate(format!(
            "exact LP cross-check failed: vertex={} simplex={} dual={} p_res={} d_res={} gap={}",
            vertex_obj.to_canonical_json(),
            recomputed_obj.to_canonical_json(),
            dual_objective.to_canonical_json(),
            primal_residual.to_canonical_json(),
            dual_residual.to_canonical_json(),
            complementarity_gap.to_canonical_json(),
        )));
    }

    let lp_input_digest = prob.input_digest()?;
    Ok(CampaignLpSolution {
        witness: ExactCampaignLpWitness {
            lp_input_digest,
            objective_usd: recomputed_obj,
            primal,
        },
        t1,
        t2,
        idle,
        produced,
        sold,
        overflow,
        simplex_pi_h: pi_h,
        simplex_kappa: kappa,
        simplex_mu: mu,
        dual_objective_usd: dual_objective,
        primal_residual,
        dual_residual,
        complementarity_gap,
    })
}

/// Certify directional sensitivities `(V(b+delta) - V(b))/delta` and `(V(b) - V(b-delta))/delta`
/// from the exact unrounded `ExactCampaignLpWitness` BEFORE cents quantization (§16.8, G-PLANT-2).
///
/// Refuses with `FQUARRY-REF-833` (exit 4) if `source == MoneyCentsQuantized`, if `delta <= 0`,
/// if any residual or complementarity gap exceeds `1e-7`, or if concavity `plus <= minus` fails.
pub fn certify_campaign_lp_sensitivities(
    prob: &CampaignLpProblem,
    delta: &BigRat,
    source: SensitivityObjectiveSource,
) -> Result<CertifiedCampaignSensitivities, PlantRefusal> {
    if source == SensitivityObjectiveSource::MoneyCentsQuantized {
        return Err(PlantRefusal::lp_or_indeterminate(
            "sensitivity certification from Money-quantized cents is refused; certify from ExactCampaignLpWitness before cents",
        ));
    }
    if !delta.is_positive() {
        return Err(PlantRefusal::lp_or_indeterminate(
            "sensitivity perturbation delta must be strictly positive",
        ));
    }

    let base = solve_campaign_lp(prob)?;
    let max_res = BigRat::from_frac(1, 10_000_000)?; // 1e-7
    if base.primal_residual > max_res
        || base.dual_residual > max_res
        || base.complementarity_gap > max_res
    {
        return Err(PlantRefusal::lp_or_indeterminate(
            "campaign LP residual or complementarity gap exceeds 1e-7",
        ));
    }

    let v0 = &base.witness.objective_usd;
    let scope = CampaignDualScope::Relaxation {
        lp: base.witness.lp_input_digest.clone(),
    };

    // Hours directional dual pi_H
    let mut p_h_plus = prob.clone();
    p_h_plus.hours_limit = prob.hours_limit.add(delta)?;
    let v_h_plus = solve_campaign_lp(&p_h_plus)?.witness.objective_usd;
    let pi_h_plus = v_h_plus.sub(v0)?.div(delta)?;

    let pi_h_minus = if prob.hours_limit >= *delta {
        let mut p_h_minus = prob.clone();
        p_h_minus.hours_limit = prob.hours_limit.sub(delta)?;
        let v_h_minus = solve_campaign_lp(&p_h_minus)?.witness.objective_usd;
        v0.sub(&v_h_minus)?.div(delta)?
    } else {
        pi_h_plus.clone()
    };
    if pi_h_plus > pi_h_minus {
        return Err(PlantRefusal::lp_or_indeterminate(
            "concavity violated on pi_H: plus > minus",
        ));
    }
    let pi_h = DirectionalDual {
        constraint_id: ConstraintKey("hours_limit".to_string()),
        basis_kind: DualKind::PiH,
        scope: scope.clone(),
        is_degenerate: pi_h_plus != pi_h_minus,
        valid_range: ValidRange {
            lower: if prob.hours_limit >= *delta {
                Some(prob.hours_limit.sub(delta)?)
            } else {
                Some(BigRat::zero())
            },
            upper: Some(prob.hours_limit.add(delta)?),
        },
        plus_usd_per_unit: pi_h_plus,
        minus_usd_per_unit: pi_h_minus,
    };

    let prod_names = ["premium", "intermediate", "sand", "base"];
    let mut kappas_vec = Vec::with_capacity(4);
    let mut mus_vec = Vec::with_capacity(4);

    for (j, name) in prod_names.iter().enumerate() {
        // Demand cap dual kappa_j
        let mut pk_plus = prob.clone();
        pk_plus.caps_dry_st[j] = prob.caps_dry_st[j].add(delta)?;
        let vk_plus = solve_campaign_lp(&pk_plus)?.witness.objective_usd;
        let k_plus = vk_plus.sub(v0)?.div(delta)?;

        let k_minus = if prob.caps_dry_st[j] >= *delta {
            let mut pk_minus = prob.clone();
            pk_minus.caps_dry_st[j] = prob.caps_dry_st[j].sub(delta)?;
            let vk_minus = solve_campaign_lp(&pk_minus)?.witness.objective_usd;
            v0.sub(&vk_minus)?.div(delta)?
        } else {
            k_plus.clone()
        };
        if k_plus > k_minus {
            return Err(PlantRefusal::lp_or_indeterminate(format!(
                "concavity violated on kappa_{name}: plus > minus"
            )));
        }
        kappas_vec.push(DirectionalDual {
            constraint_id: ConstraintKey(format!("cap_{name}")),
            basis_kind: DualKind::Kappa,
            scope: scope.clone(),
            is_degenerate: k_plus != k_minus,
            valid_range: ValidRange {
                lower: if prob.caps_dry_st[j] >= *delta {
                    Some(prob.caps_dry_st[j].sub(delta)?)
                } else {
                    Some(BigRat::zero())
                },
                upper: Some(prob.caps_dry_st[j].add(delta)?),
            },
            plus_usd_per_unit: k_plus,
            minus_usd_per_unit: k_minus,
        });

        // Balance-row dual mu_j via +-delta injection on product balance row.
        let mut pb_plus = prob.clone();
        pb_plus.balance_injections_dry_st[j] = prob.balance_injections_dry_st[j].add(delta)?;
        let vb_plus = solve_campaign_lp(&pb_plus)?.witness.objective_usd;
        let m_plus = vb_plus.sub(v0)?.div(delta)?;

        let mut pb_minus = prob.clone();
        pb_minus.balance_injections_dry_st[j] = prob.balance_injections_dry_st[j].sub(delta)?;
        let m_minus = match solve_campaign_lp(&pb_minus) {
            Ok(sol) => v0.sub(&sol.witness.objective_usd)?.div(delta)?,
            Err(_) => m_plus.clone(),
        };
        if m_plus > m_minus {
            return Err(PlantRefusal::lp_or_indeterminate(format!(
                "concavity violated on mu_{name}: plus > minus"
            )));
        }
        mus_vec.push(DirectionalDual {
            constraint_id: ConstraintKey(format!("balance_{name}")),
            basis_kind: DualKind::Mu,
            scope: scope.clone(),
            is_degenerate: m_plus != m_minus,
            valid_range: ValidRange {
                lower: Some(prob.balance_injections_dry_st[j].sub(delta)?),
                upper: Some(prob.balance_injections_dry_st[j].add(delta)?),
            },
            plus_usd_per_unit: m_plus,
            minus_usd_per_unit: m_minus,
        });
    }

    let kappas: [DirectionalDual; 4] = kappas_vec
        .try_into()
        .map_err(|_| PlantRefusal::proof_failed("expected 4 kappa duals"))?;
    let mus: [DirectionalDual; 4] = mus_vec
        .try_into()
        .map_err(|_| PlantRefusal::proof_failed("expected 4 mu duals"))?;

    // Quantize objective to Money half-even cents ONLY AFTER certification.
    let objective_cents_half_even = base.witness.objective_usd.round_half_even_scaled(2)?;

    Ok(CertifiedCampaignSensitivities {
        base,
        pi_h,
        kappas,
        mus,
        certified_before_cents: true,
        objective_cents_half_even,
    })
}

// ============================================================================
// KA-AGG-02, KA-AGG-04, KA-AGG-05 & B2 Refuters general evaluators
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg02Outcome {
    pub mass_closed: bool,
    pub gross_usd: BigRat,
    pub net_carry_usd: BigRat,
    pub net_disposal_usd: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg02Request {
    pub feed_dry_st: BigRat,
    pub premium_dry_st: BigRat,
    pub fines_dry_st: BigRat,
    pub loss_dry_st: BigRat,
    pub premium_margin_usd_per_st: BigRat,
    pub fines_carry_usd_per_st: BigRat,
    pub fines_disposal_usd_per_st: BigRat,
}

pub fn evaluate_ka_agg_02(req: &KaAgg02Request) -> Result<KaAgg02Outcome, PlantRefusal> {
    let sum_out = req
        .premium_dry_st
        .add(&req.fines_dry_st)?
        .add(&req.loss_dry_st)?;
    if sum_out != req.feed_dry_st {
        return Err(PlantRefusal::conservation_or_balance(format!(
            "KA-AGG-02 mass balance open: {} != {}",
            sum_out.to_canonical_json(),
            req.feed_dry_st.to_canonical_json()
        )));
    }
    let gross_usd = req.premium_dry_st.mul(&req.premium_margin_usd_per_st)?;
    let net_carry_usd = gross_usd.sub(&req.fines_dry_st.mul(&req.fines_carry_usd_per_st)?)?;
    let net_disposal_usd = gross_usd.sub(&req.fines_dry_st.mul(&req.fines_disposal_usd_per_st)?)?;
    Ok(KaAgg02Outcome {
        mass_closed: true,
        gross_usd,
        net_carry_usd,
        net_disposal_usd,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg04Request {
    pub volume_dry_st: BigRat,
    pub margin_usd_per_st: BigRat,
    pub second_shift_usd: BigRat,
    pub working_capital_usd: BigRat,
    pub delay_prob: BigRat,
    pub delay_cost_usd: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg04Outcome {
    pub gross_usd: BigRat,
    pub total_cost_usd: BigRat,
    pub net_usd: BigRat,
}

pub fn evaluate_ka_agg_04(req: &KaAgg04Request) -> Result<KaAgg04Outcome, PlantRefusal> {
    if req.delay_prob.is_negative() || req.delay_prob > BigRat::one() {
        return Err(PlantRefusal::proof_failed(
            "KA-AGG-04 delay_prob must lie in [0, 1]",
        ));
    }
    let gross_usd = req.volume_dry_st.mul(&req.margin_usd_per_st)?;
    let total_cost_usd = req
        .second_shift_usd
        .add(&req.working_capital_usd)?
        .add(&req.delay_prob.mul(&req.delay_cost_usd)?)?;
    let net_usd = gross_usd.sub(&total_cost_usd)?;
    Ok(KaAgg04Outcome {
        gross_usd,
        total_cost_usd,
        net_usd,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg05Outcome {
    pub effective_gain_tph: BigRat,
    pub annual_gain_dry_st: BigRat,
    pub naive_crusher_gain_dry_st: BigRat,
}

pub fn evaluate_ka_agg_05(
    crusher_old_tph: &BigRat,
    crusher_new_tph: &BigRat,
    screen_cap_tph: &BigRat,
    line_base_tph: &BigRat,
    annual_hours: &BigRat,
) -> Result<KaAgg05Outcome, PlantRefusal> {
    let binding_cap = if crusher_new_tph <= screen_cap_tph {
        crusher_new_tph.clone()
    } else {
        screen_cap_tph.clone()
    };
    let effective_gain_tph = if &binding_cap > line_base_tph {
        binding_cap.sub(line_base_tph)?
    } else {
        BigRat::zero()
    };
    let annual_gain_dry_st = effective_gain_tph.mul(annual_hours)?;
    let naive_crusher_gain_dry_st = crusher_new_tph.sub(crusher_old_tph)?.mul(annual_hours)?;
    Ok(KaAgg05Outcome {
        effective_gain_tph,
        annual_gain_dry_st,
        naive_crusher_gain_dry_st,
    })
}

/// Evaluate wet/dry regime slate revenue (`prem_price * prem + sand_price * sand`) with mass closure.
pub fn evaluate_regime_slate_usd_per_h(
    slate: &[BigRat; 3],
    prem_price: &BigRat,
    sand_price: &BigRat,
    expected_total: &BigRat,
) -> Result<BigRat, PlantRefusal> {
    let sum = slate[0].add(&slate[1])?.add(&slate[2])?;
    if &sum != expected_total {
        return Err(PlantRefusal::conservation_or_balance(
            "regime slate does not close to feed rate",
        ));
    }
    prem_price.mul(&slate[0])?.add(&sand_price.mul(&slate[1])?)
}

/// Hourly revenue table `(A-dry, B-dry, A-wet, B-wet)` for one candidate world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegimeWorldValues {
    pub dry_a: BigRat,
    pub dry_b: BigRat,
    pub wet_a: BigRat,
    pub wet_b: BigRat,
}

/// Check two candidate worlds matching logged cells `(A-dry, B-wet)`: if their optimal action
/// rankings disagree, refuse a point optimum with `FQUARRY-REF-833` (exit 4, `DECISION_INDETERMINATE`).
pub fn check_two_world_identifiability(
    w1: &RegimeWorldValues,
    w2: &RegimeWorldValues,
) -> Result<(), PlantRefusal> {
    let logged_match = w1.dry_a == w2.dry_a && w1.wet_b == w2.wet_b;
    let dry_rank_flips = (w1.dry_a > w1.dry_b) != (w2.dry_a > w2.dry_b);
    let wet_rank_flips = (w1.wet_a > w1.wet_b) != (w2.wet_a > w2.wet_b);
    if logged_match && (dry_rank_flips || wet_rank_flips) {
        return Err(PlantRefusal::lp_or_indeterminate(
            "DECISION_INDETERMINATE: two admissible worlds matching logged cells disagree on optimal setting rank",
        ));
    }
    Ok(())
}

/// Exact multi-window bin arrival-order simulation (`B2_refuters.py served`) with exact mass closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrivalOrderOutcome {
    pub shipped_dry_st: BigRat,
    pub overflow_dry_st: BigRat,
    pub ending_inventory_dry_st: BigRat,
}

pub fn evaluate_arrival_order(
    production: &[BigRat],
    demand: &[BigRat],
    bin_capacity: &BigRat,
) -> Result<ArrivalOrderOutcome, PlantRefusal> {
    if production.len() != demand.len() || bin_capacity.is_negative() {
        return Err(PlantRefusal::conservation_or_balance(
            "invalid arrival-order window lengths or negative bin capacity",
        ));
    }
    let zero = BigRat::zero();
    let mut inventory = zero.clone();
    let mut shipped = zero.clone();
    let mut overflow = zero.clone();
    let mut total_prod = zero.clone();

    for (arr, ord) in production.iter().zip(demand.iter()) {
        total_prod = total_prod.add(arr)?;
        let stock = inventory.add(arr)?;
        let shipped_now = if ord <= &stock {
            ord.clone()
        } else {
            stock.clone()
        };
        let avail = stock.sub(&shipped_now)?;
        shipped = shipped.add(&shipped_now)?;
        if &avail > bin_capacity {
            overflow = overflow.add(&avail.sub(bin_capacity)?)?;
            inventory = bin_capacity.clone();
        } else {
            inventory = avail;
        }
    }
    let accounted = shipped.add(&overflow)?.add(&inventory)?;
    if accounted != total_prod {
        return Err(PlantRefusal::conservation_or_balance(
            "arrival-order simulation failed exact mass closure",
        ));
    }
    Ok(ArrivalOrderOutcome {
        shipped_dry_st: shipped,
        overflow_dry_st: overflow,
        ending_inventory_dry_st: inventory,
    })
}

/// Rank-1 split identifiability check (H-B2-D, ADR-PLANT-01): refuses with `FQUARRY-REF-833`
/// (exit 4) when distinct internal splits or circulating loads match identical external totals.
pub fn check_rank1_split_identifiability(
    feed_in: &BigRat,
    product_out: &BigRat,
    split_a: &[BigRat; 2],
    split_b: &[BigRat; 2],
    circ_a: &BigRat,
    circ_b: &BigRat,
) -> Result<(), PlantRefusal> {
    let obs_remainder = feed_in.sub(product_out)?;
    let sum_a = split_a[0].add(&split_a[1])?;
    let sum_b = split_b[0].add(&split_b[1])?;
    let splits_both_fit = sum_a == obs_remainder && sum_b == obs_remainder && split_a != split_b;
    let circ_differs = circ_a != circ_b;
    if splits_both_fit || circ_differs {
        return Err(PlantRefusal::lp_or_indeterminate(
            "H-B2-D rank-1 underidentified split / circulating load: admissible models match external totals and disagree",
        ));
    }
    Ok(())
}

// ============================================================================
// Exact rational Whiten crusher reference engine (triangular + dense oracle)
// ============================================================================

/// Result of solving the exact rational Whiten crusher circuit `x = Cf + CBx`, `p = (I-C)f + (I-C)Bx`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhitenSolution {
    pub order: WhitenSolveOrder,
    pub x_breakage: Vec<BigRat>,
    pub bypass: Vec<BigRat>,
    pub bx_discharge: Vec<BigRat>,
    pub overflow_no_bypass: Vec<BigRat>,
    pub product: Vec<BigRat>,
    pub total_product: BigRat,
    pub breakage_zone_total: BigRat,
    pub load_ratio: BigRat,
    pub unforced_trapped: bool,
}

fn validate_whiten_inputs(
    b_mat: &[Vec<BigRat>],
    c_vec: &[BigRat],
    f_vec: &[BigRat],
) -> Result<(), PlantRefusal> {
    let n = f_vec.len();
    if n == 0 || c_vec.len() != n || b_mat.len() != n || b_mat.iter().any(|row| row.len() != n) {
        return Err(PlantRefusal::whiten_trapped_or_cap(
            "Whiten matrix/vector dimension mismatch",
        ));
    }
    let one = BigRat::one();
    for i in 0..n {
        if f_vec[i].is_negative() {
            return Err(PlantRefusal::whiten_trapped_or_cap(
                "negative Whiten feed rate",
            ));
        }
        if c_vec[i].is_negative() || c_vec[i] > one {
            return Err(PlantRefusal::whiten_trapped_or_cap(
                "Whiten classification C_i must lie in [0, 1]",
            ));
        }
    }
    for j in 0..n {
        let mut col_sum = BigRat::zero();
        for row in b_mat {
            if row[j].is_negative() {
                return Err(PlantRefusal::whiten_trapped_or_cap(
                    "negative Whiten breakage entry B[i][j]",
                ));
            }
            col_sum = col_sum.add(&row[j])?;
        }
        if col_sum != one {
            return Err(PlantRefusal::conservation_or_balance(format!(
                "Whiten breakage column {j} sums to {} != 1",
                col_sum.to_canonical_json()
            )));
        }
    }
    Ok(())
}

/// Independent exact rational dense Gaussian elimination solver for `(I - BC) x_dir = f`, `p = (I - C) x_dir`.
pub fn solve_whiten_dense(
    b_mat: &[Vec<BigRat>],
    c_vec: &[BigRat],
    f_vec: &[BigRat],
) -> Result<Vec<BigRat>, PlantRefusal> {
    validate_whiten_inputs(b_mat, c_vec, f_vec)?;
    let n = f_vec.len();
    let one = BigRat::one();
    let zero = BigRat::zero();

    // Build augmented matrix [I - B*diag(C) | f]
    let mut aug = vec![vec![zero.clone(); n + 1]; n];
    for i in 0..n {
        for j in 0..n {
            let bc = b_mat[i][j].mul(&c_vec[j])?;
            aug[i][j] = if i == j { one.sub(&bc)? } else { bc.neg() };
        }
        aug[i][n] = f_vec[i].clone();
    }

    for col in 0..n {
        let piv = (col..n).find(|&r| !aug[r][col].is_zero());
        let Some(piv_row) = piv else {
            // Singular matrix => trapped class (check if forced).
            let forced = (col..n).any(|r| aug[r][n].is_positive());
            if forced {
                return Err(PlantRefusal::whiten_trapped_or_cap(
                    "dense Whiten matrix (I - BC) is singular under positive force (trapped class)",
                ));
            }
            continue;
        };
        if piv_row != col {
            aug.swap(col, piv_row);
        }
        let piv_tail = aug[col][col..=n].to_vec();
        for row in aug.iter_mut().skip(col + 1) {
            let factor = row[col].div(&piv_tail[0])?;
            if factor.is_zero() {
                continue;
            }
            for (cell, piv_val) in row[col..=n].iter_mut().zip(piv_tail.iter()) {
                let sub = factor.mul(piv_val)?;
                *cell = cell.sub(&sub)?;
            }
        }
    }

    let mut x_dir = vec![zero.clone(); n];
    for i in (0..n).rev() {
        let mut rhs = aug[i][n].clone();
        for j in (i + 1)..n {
            rhs = rhs.sub(&aug[i][j].mul(&x_dir[j])?)?;
        }
        if aug[i][i].is_zero() {
            if !rhs.is_zero() {
                return Err(PlantRefusal::whiten_trapped_or_cap(
                    "dense Whiten trapped class with non-zero forcing",
                ));
            }
            x_dir[i] = zero.clone();
        } else {
            x_dir[i] = rhs.div(&aug[i][i])?;
        }
    }

    let mut p = Vec::with_capacity(n);
    for i in 0..n {
        p.push(one.sub(&c_vec[i])?.mul(&x_dir[i])?);
    }
    Ok(p)
}

/// Solve Whiten crusher with explicit bypass `p = (I - C)f + (I - C)Bx` in either
/// `AscendingBackSubstitution` (upper-triangular `B`) or `DecreasingDiameter` (permuting any
/// external ordering into decreasing-diameter lower-triangular order with a recorded permutation).
pub fn solve_whiten_triangular(
    b_mat: &[Vec<BigRat>],
    c_vec: &[BigRat],
    f_vec: &[BigRat],
    order: WhitenSolveOrder,
) -> Result<WhitenSolution, PlantRefusal> {
    validate_whiten_inputs(b_mat, c_vec, f_vec)?;
    let n = f_vec.len();
    let one = BigRat::one();
    let zero = BigRat::zero();

    // Map external indices to solver indices (in decreasing-diameter lower-triangular order:
    // solver index 0 is coarsest, solver index n-1 is finest).
    let ext_to_solver: Vec<usize> = match &order {
        WhitenSolveOrder::AscendingBackSubstitution => {
            // Verify upper-triangular in external ascending order: B[i][j] == 0 for i > j.
            for (i, row) in b_mat.iter().enumerate() {
                for (j, val) in row.iter().enumerate() {
                    if i > j && !val.is_zero() {
                        return Err(PlantRefusal::whiten_trapped_or_cap(format!(
                            "ascending Whiten matrix must be upper-triangular, but B[{i}][{j}] != 0"
                        )));
                    }
                }
            }
            // Ascending external index i maps to solver index (n - 1 - i).
            (0..n).map(|i| n - 1 - i).collect()
        }
        WhitenSolveOrder::DecreasingDiameter {
            external_to_solver,
            permutation_digest,
        } => {
            if external_to_solver.len() != n {
                return Err(PlantRefusal::whiten_trapped_or_cap(
                    "DecreasingDiameter external_to_solver length mismatch",
                ));
            }
            let expected_dig = compute_permutation_digest(external_to_solver)?;
            if &expected_dig != permutation_digest {
                return Err(PlantRefusal::proof_failed(
                    "DecreasingDiameter permutation_digest mismatch",
                ));
            }
            let mut seen = vec![false; n];
            for &s_idx in external_to_solver {
                if s_idx >= n || seen[s_idx] {
                    return Err(PlantRefusal::whiten_trapped_or_cap(
                        "DecreasingDiameter external_to_solver is not a valid bijection",
                    ));
                }
                seen[s_idx] = true;
            }
            external_to_solver.clone()
        }
    };

    let mut solver_to_ext = vec![0usize; n];
    for (ext_i, &sol_i) in ext_to_solver.iter().enumerate() {
        solver_to_ext[sol_i] = ext_i;
    }

    // Permute inputs into solver (decreasing-diameter) order and confirm lower-triangularity.
    let mut b_sol = vec![vec![zero.clone(); n]; n];
    let mut c_sol = vec![zero.clone(); n];
    let mut f_sol = vec![zero.clone(); n];
    for si in 0..n {
        let ei = solver_to_ext[si];
        c_sol[si] = c_vec[ei].clone();
        f_sol[si] = f_vec[ei].clone();
        for sj in 0..n {
            let ej = solver_to_ext[sj];
            let val = b_mat[ei][ej].clone();
            if si < sj && !val.is_zero() {
                return Err(PlantRefusal::whiten_trapped_or_cap(format!(
                    "permuted Whiten matrix is not lower-triangular at solver ({si},{sj})"
                )));
            }
            b_sol[si][sj] = val;
        }
    }

    // Forward substitution in decreasing-diameter order (coarsest -> finest), checking trapped classes BEFORE division.
    let mut x_sol = vec![zero.clone(); n];
    let mut unforced_trapped = false;
    for i in 0..n {
        let denom = one.sub(&c_sol[i].mul(&b_sol[i][i])?)?;
        let mut incoming = zero.clone();
        for j in 0..i {
            incoming = incoming.add(&b_sol[i][j].mul(&x_sol[j])?)?;
        }
        let forcing = c_sol[i].mul(&f_sol[i].add(&incoming)?)?;
        if denom.is_zero() {
            if forcing.is_positive() {
                return Err(PlantRefusal::whiten_trapped_or_cap(format!(
                    "trapped class at external index {} (C*B_ii == 1 under positive forcing)",
                    solver_to_ext[i]
                )));
            }
            unforced_trapped = true;
            x_sol[i] = zero.clone();
        } else {
            x_sol[i] = forcing.div(&denom)?;
        }
    }

    // Map x back to external order and compute bypass, Bx, overflow, product.
    let mut x_ext = vec![zero.clone(); n];
    for si in 0..n {
        x_ext[solver_to_ext[si]] = x_sol[si].clone();
    }

    let mut bypass = Vec::with_capacity(n);
    let mut bx = Vec::with_capacity(n);
    let mut overflow = Vec::with_capacity(n);
    let mut product = Vec::with_capacity(n);
    let mut total_feed = zero.clone();
    let mut total_product = zero.clone();
    let mut breakage_zone_total = zero.clone();

    for i in 0..n {
        total_feed = total_feed.add(&f_vec[i])?;
        breakage_zone_total = breakage_zone_total.add(&x_ext[i])?;
        let one_minus_c = one.sub(&c_vec[i])?;
        let byp_i = one_minus_c.mul(&f_vec[i])?;
        let mut bx_i = zero.clone();
        for j in 0..n {
            bx_i = bx_i.add(&b_mat[i][j].mul(&x_ext[j])?)?;
        }
        let ovf_i = one_minus_c.mul(&bx_i)?;
        let p_i = byp_i.add(&ovf_i)?;
        total_product = total_product.add(&p_i)?;
        bypass.push(byp_i);
        bx.push(bx_i);
        overflow.push(ovf_i);
        product.push(p_i);
    }

    if total_product != total_feed {
        return Err(PlantRefusal::conservation_or_balance(format!(
            "Whiten mass closure failed: sum(p)={} != sum(f)={}",
            total_product.to_canonical_json(),
            total_feed.to_canonical_json()
        )));
    }
    let load_ratio = if total_feed.is_zero() {
        zero
    } else {
        breakage_zone_total.div(&total_feed)?
    };

    Ok(WhitenSolution {
        order,
        x_breakage: x_ext,
        bypass,
        bx_discharge: bx,
        overflow_no_bypass: overflow,
        product,
        total_product,
        breakage_zone_total,
        load_ratio,
        unforced_trapped,
    })
}

/// Canonical digest over a `DecreasingDiameter` permutation vector.
pub fn compute_permutation_digest(perm: &[usize]) -> Result<WireDigest, PlantRefusal> {
    let u64s: Vec<u64> = perm.iter().map(|&v| v as u64).collect();
    let jcs = to_jcs_bytes(&u64s, VERIFY_BUDGET)
        .map_err(|e| PlantRefusal::proof_failed(format!("perm digest JCS error: {e}")))?;
    Ok(blake3_wire_digest(&jcs))
}

/// Intentionally evaluate the WRONG forward recurrence on ascending `[fine..coarse]` order
/// (fine solved before coarse) to demonstrate KA-AGG-14's `250/3 != 100` closure failure.
pub fn evaluate_whiten_wrong_forward(
    b_mat: &[Vec<BigRat>],
    c_vec: &[BigRat],
    f_vec: &[BigRat],
) -> Result<(Vec<BigRat>, BigRat), PlantRefusal> {
    let n = f_vec.len();
    let one = BigRat::one();
    let zero = BigRat::zero();
    let mut x = vec![zero.clone(); n];
    // Wrong order: sweeps i = 0..n using only j < i (misses upper-triangular j > i terms!).
    for i in 0..n {
        let denom = one.sub(&c_vec[i].mul(&b_mat[i][i])?)?;
        let mut incoming = zero.clone();
        for j in 0..i {
            incoming = incoming.add(&b_mat[i][j].mul(&x[j])?)?;
        }
        let forcing = c_vec[i].mul(&f_vec[i].add(&incoming)?)?;
        x[i] = forcing.div(&denom)?;
    }
    let mut p = Vec::with_capacity(n);
    let mut sum_p = zero.clone();
    let mut sum_f = zero.clone();
    for i in 0..n {
        sum_f = sum_f.add(&f_vec[i])?;
        let one_minus_c = one.sub(&c_vec[i])?;
        let byp_i = one_minus_c.mul(&f_vec[i])?;
        let mut bx_i = zero.clone();
        for j in 0..n {
            bx_i = bx_i.add(&b_mat[i][j].mul(&x[j])?)?;
        }
        let p_i = byp_i.add(&one_minus_c.mul(&bx_i)?)?;
        sum_p = sum_p.add(&p_i)?;
        p.push(p_i);
    }
    if sum_p != sum_f {
        return Err(PlantRefusal::conservation_or_balance(format!(
            "wrong forward Whiten recurrence failed mass closure: sum(p)={} != sum(f)={}",
            sum_p.to_canonical_json(),
            sum_f.to_canonical_json()
        )));
    }
    Ok((p, sum_p))
}

/// Compute wrong forward recurrence raw `(p, sum_p)` for diagnostic comparison before closure refusal.
pub fn compute_whiten_wrong_forward_raw(
    b_mat: &[Vec<BigRat>],
    c_vec: &[BigRat],
    f_vec: &[BigRat],
) -> Result<(Vec<BigRat>, BigRat), PlantRefusal> {
    let n = f_vec.len();
    let one = BigRat::one();
    let zero = BigRat::zero();
    let mut x = vec![zero.clone(); n];
    for i in 0..n {
        let denom = one.sub(&c_vec[i].mul(&b_mat[i][i])?)?;
        let mut incoming = zero.clone();
        for j in 0..i {
            incoming = incoming.add(&b_mat[i][j].mul(&x[j])?)?;
        }
        let forcing = c_vec[i].mul(&f_vec[i].add(&incoming)?)?;
        x[i] = forcing.div(&denom)?;
    }
    let mut p = Vec::with_capacity(n);
    let mut sum_p = zero.clone();
    for i in 0..n {
        let one_minus_c = one.sub(&c_vec[i])?;
        let byp_i = one_minus_c.mul(&f_vec[i])?;
        let mut bx_i = zero.clone();
        for j in 0..n {
            bx_i = bx_i.add(&b_mat[i][j].mul(&x[j])?)?;
        }
        let p_i = byp_i.add(&one_minus_c.mul(&bx_i)?)?;
        sum_p = sum_p.add(&p_i)?;
        p.push(p_i);
    }
    Ok((p, sum_p))
}

// ============================================================================
// Metrology invariance & Reported Slate E273 general evaluators
// ============================================================================

/// The dry mass of a custody record as it is booked, with the two-sigma interval that is reported beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookedDryMass {
    pub quanta: i128,
    pub cash_cents: i128,
    pub interval_kg: (BigRat, BigRat),
}

/// Book the counted quanta. The scale's uncertainty decides the interval and nothing that is booked.
pub fn book_dry_mass(
    custody: &CustodyMass,
    unit_price_cents_per_kg: i128,
    sigma_kg: &BigRat,
) -> Result<BookedDryMass, PlantRefusal> {
    if *sigma_kg <= BigRat::zero() {
        return Err(PlantRefusal::conservation_or_balance(
            "a weighing needs a positive uncertainty",
        ));
    }
    let quanta = i128::try_from(custody.total_dry_quanta()?)
        .map_err(|_| PlantRefusal::proof_failed("dry quanta exceeds i128"))?;
    let mass_kg = BigRat::from_int(quanta).mul(&custody.quantum_kg.to_big())?;
    let half_width = sigma_kg.mul(&BigRat::from_int(2))?;
    Ok(BookedDryMass {
        quanta,
        cash_cents: mass_kg
            .mul(&BigRat::from_int(unit_price_cents_per_kg))?
            .round_half_even_scaled(0)?,
        interval_kg: (mass_kg.sub(&half_width)?, mass_kg.add(&half_width)?),
    })
}

/// Metrology uncertainty widening check (Fixture 6): what a wider measurement sigma adds to the booked custody
/// quanta and to the cash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetrologyWideningOutcome {
    pub custody_delta_quanta: i128,
    pub cash_delta_cents: i128,
}

pub fn evaluate_metrology_widening(
    custody: &CustodyMass,
    unit_price_cents_per_kg: i128,
    base_sigma_kg: &BigRat,
    widened_sigma_kg: &BigRat,
) -> Result<MetrologyWideningOutcome, PlantRefusal> {
    let base = book_dry_mass(custody, unit_price_cents_per_kg, base_sigma_kg)?;
    let widened = book_dry_mass(custody, unit_price_cents_per_kg, widened_sigma_kg)?;
    if widened.interval_kg.0 >= base.interval_kg.0 || widened.interval_kg.1 <= base.interval_kg.1 {
        return Err(PlantRefusal::proof_failed(
            "the second uncertainty does not widen the interval of the first",
        ));
    }
    Ok(MetrologyWideningOutcome {
        custody_delta_quanta: widened.quanta - base.quanta,
        cash_delta_cents: widened.cash_cents - base.cash_cents,
    })
}

/// One output stream in a reported co-product slate (Fixture 7, E273).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlateStream {
    pub label: String,
    pub dry_st: BigRat,
}

/// Verified co-product slate closure result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedSlateOutcome {
    pub dry_total_st: BigRat,
    pub water_total_st: BigRat,
    pub dry_closed: bool,
    pub water_closed: bool,
    pub diagnostic_only: bool,
}

/// Validate a reported co-product slate: rejects ambiguous `"moisture/loss"` or unnamed buckets,
/// open dry balances, or open independent water balances with `FQUARRY-REF-117` (exit 3).
pub fn evaluate_reported_slate(
    feed_dry_st: &BigRat,
    dry_streams: &[SlateStream],
    water_in_st: &BigRat,
    water_out_streams_st: &[BigRat],
    diagnostic_only: bool,
) -> Result<ReportedSlateOutcome, PlantRefusal> {
    let mut dry_total = BigRat::zero();
    for s in dry_streams {
        let lower = s.label.trim().to_ascii_lowercase();
        if lower.is_empty()
            || lower.contains("moisture/loss")
            || lower.contains("moisture_loss")
            || lower == "loss"
            || lower == "unnamed"
        {
            return Err(PlantRefusal::conservation_or_balance(format!(
                "ambiguous or unnamed dry slate bucket `{}` is refused; name dry destination and close water separately",
                s.label
            )));
        }
        if s.dry_st.is_negative() {
            return Err(PlantRefusal::conservation_or_balance(
                "negative dry slate stream refused",
            ));
        }
        dry_total = dry_total.add(&s.dry_st)?;
    }
    if &dry_total != feed_dry_st {
        return Err(PlantRefusal::conservation_or_balance(format!(
            "dry slate balance open: named dry sum {} != feed {}",
            dry_total.to_canonical_json(),
            feed_dry_st.to_canonical_json()
        )));
    }
    let mut water_out_total = BigRat::zero();
    for w in water_out_streams_st {
        if w.is_negative() {
            return Err(PlantRefusal::conservation_or_balance(
                "negative water stream refused",
            ));
        }
        water_out_total = water_out_total.add(w)?;
    }
    if &water_out_total != water_in_st {
        return Err(PlantRefusal::conservation_or_balance(format!(
            "independent water balance open: out {} != in {}",
            water_out_total.to_canonical_json(),
            water_in_st.to_canonical_json()
        )));
    }
    Ok(ReportedSlateOutcome {
        dry_total_st: dry_total,
        water_total_st: water_out_total,
        dry_closed: true,
        water_closed: true,
        diagnostic_only,
    })
}

// ============================================================================
// Frozen fixture model and strict std-only TOML parser
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlantCaseKind {
    CampaignLp,
    KaAgg020405,
    RefutersB2B1,
    KaAgg14Whiten,
    ConservationPxAgg23,
    ReportedSlateE273,
}

impl PlantCaseKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CampaignLp => "campaign_lp",
            Self::KaAgg020405 => "ka_agg_02_04_05",
            Self::RefutersB2B1 => "refuters_b2_b1",
            Self::KaAgg14Whiten => "ka_agg_14_whiten",
            Self::ConservationPxAgg23 => "conservation_px_agg_23",
            Self::ReportedSlateE273 => "reported_slate_e273",
        }
    }

    pub fn parse(s: &str) -> Result<Self, PlantRefusal> {
        match s {
            "campaign_lp" => Ok(Self::CampaignLp),
            "ka_agg_02_04_05" => Ok(Self::KaAgg020405),
            "refuters_b2_b1" => Ok(Self::RefutersB2B1),
            "ka_agg_14_whiten" => Ok(Self::KaAgg14Whiten),
            "conservation_px_agg_23" => Ok(Self::ConservationPxAgg23),
            "reported_slate_e273" => Ok(Self::ReportedSlateE273),
            other => Err(PlantRefusal::proof_failed(format!(
                "unknown PlantCaseKind `{other}`"
            ))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlSpec {
    pub control_id: String,
    pub mutation: String,
    pub expected_refusal_code: String,
    pub expected_exit_code: u8,
    pub anchor: String,
    pub rationale: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverflowMutationExpectation {
    pub mutation_id: String,
    pub overflow_cost_usd_per_st: BigRat,
    pub objective_usd: BigRat,
    pub objective_display_usd: String,
    pub t1_hours: BigRat,
    pub t2_hours: BigRat,
    pub overflow_dry_st: [BigRat; 4],
    pub mu_plus_usd_per_st: [BigRat; 4],
    pub mu_minus_usd_per_st: [BigRat; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ka04MutationExpectation {
    pub mutation_id: String,
    pub delay_prob: BigRat,
    pub delay_cost_usd: BigRat,
    pub net_usd: BigRat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampaignLpCaseData {
    pub problem: CampaignLpProblem,
    pub sensitivity_delta_native: BigRat,
    pub currency: String,
    pub price_basis: String,
    pub expected_t1_hours: BigRat,
    pub expected_t2_hours: BigRat,
    pub expected_idle_hours: BigRat,
    pub expected_produced_dry_st: [BigRat; 4],
    pub expected_sold_dry_st: [BigRat; 4],
    pub expected_overflow_dry_st: [BigRat; 4],
    pub expected_objective_usd: BigRat,
    pub expected_objective_display_usd: String,
    pub expected_objective_cents_half_even: i128,
    pub expected_pi_h_plus: BigRat,
    pub expected_pi_h_minus: BigRat,
    pub expected_pi_h_is_degenerate: bool,
    pub expected_kappa_plus: [BigRat; 4],
    pub expected_kappa_minus: [BigRat; 4],
    pub expected_kappa_has_degenerate: bool,
    pub expected_mu_plus: [BigRat; 4],
    pub expected_mu_minus: [BigRat; 4],
    pub overflow_mutations: Vec<OverflowMutationExpectation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ka020405CaseData {
    pub ka02: KaAgg02Request,
    pub ka04: KaAgg04Request,
    pub ka05_crusher_old_tph: BigRat,
    pub ka05_crusher_new_tph: BigRat,
    pub ka05_screen_cap_tph: BigRat,
    pub ka05_line_base_tph: BigRat,
    pub ka05_annual_hours: BigRat,
    pub expected_ka02_mass_closed: bool,
    pub expected_ka02_gross_usd: BigRat,
    pub expected_ka02_net_carry_usd: BigRat,
    pub expected_ka02_net_disposal_usd: BigRat,
    pub expected_ka04_gross_usd: BigRat,
    pub expected_ka04_total_cost_usd: BigRat,
    pub expected_ka04_net_usd: BigRat,
    pub expected_ka05_effective_gain_tph: BigRat,
    pub expected_ka05_annual_gain_dry_st: BigRat,
    pub expected_ka05_naive_crusher_gain_dry_st: BigRat,
    pub ka04_mutations: Vec<Ka04MutationExpectation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefutersB2B1CaseData {
    pub prem_price: BigRat,
    pub sand_price: BigRat,
    pub w1_dry_a: [BigRat; 3],
    pub w1_dry_b: [BigRat; 3],
    pub w1_wet_a: [BigRat; 3],
    pub w1_wet_b: [BigRat; 3],
    pub w2_dry_a: [BigRat; 3],
    pub w2_dry_b: [BigRat; 3],
    pub w2_wet_a: [BigRat; 3],
    pub w2_wet_b: [BigRat; 3],
    pub bin_capacity: BigRat,
    pub demand_windows: Vec<BigRat>,
    pub early_prod_windows: Vec<BigRat>,
    pub late_prod_windows: Vec<BigRat>,
    pub rank1_feed_in: BigRat,
    pub rank1_product_out: BigRat,
    pub rank1_split_a: [BigRat; 2],
    pub rank1_split_b: [BigRat; 2],
    pub rank1_circ_a: BigRat,
    pub rank1_circ_b: BigRat,
    pub b1_3_c: Vec<BigRat>,
    pub b1_3_b: Vec<Vec<BigRat>>,
    pub b1_3_f: Vec<BigRat>,
    pub b1_3_f_fine: Vec<BigRat>,
    pub b1_6_c: Vec<BigRat>,
    pub b1_6_b: Vec<Vec<BigRat>>,
    pub b1_6_f: Vec<BigRat>,
    pub expected_w1_dry_a: BigRat,
    pub expected_w1_dry_b: BigRat,
    pub expected_w1_wet_a: BigRat,
    pub expected_w1_wet_b: BigRat,
    pub expected_w2_dry_b: BigRat,
    pub expected_w2_wet_a: BigRat,
    pub expected_early_soe: [BigRat; 3],
    pub expected_late_soe: [BigRat; 3],
    pub expected_b1_3_p: Vec<BigRat>,
    pub expected_b1_3_loss_tph_disp: String,
    pub expected_b1_3_loss_pct_disp: String,
    pub expected_b1_6_p: Vec<BigRat>,
    pub expected_b1_6_loss_tph_disp: String,
    pub expected_b1_6_loss_pct_disp: String,
    pub expected_b1_3_fine_p: Vec<BigRat>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KaAgg14CaseData {
    pub class_ids_ascending: Vec<String>,
    pub b_ascending: Vec<Vec<BigRat>>,
    pub c_ascending: Vec<BigRat>,
    pub f_ascending: Vec<BigRat>,
    pub expected_x_ascending: Vec<BigRat>,
    pub expected_bypass_ascending: Vec<BigRat>,
    pub expected_bx_ascending: Vec<BigRat>,
    pub expected_p_ascending: Vec<BigRat>,
    pub expected_total_product_tph: BigRat,
    pub expected_breakage_zone_total_tph: BigRat,
    pub expected_load_ratio: BigRat,
    pub expected_wrong_forward_p: Vec<BigRat>,
    pub expected_wrong_forward_total_tph: BigRat,
    pub expected_zero_c_p: Vec<BigRat>,
    pub expected_unforced_trapped_p: Vec<BigRat>,
    pub expected_unforced_trapped_diagnostic: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConservationCaseData {
    pub old_local_allowance_kg: BigRat,
    pub drift_event_count: u64,
    pub drift_per_event_kg: BigRat,
    pub episode_bound_kg: BigRat,
    pub opposite_sign_step_kg: BigRat,
    pub custody_quantum_kg: PlantRatio,
    pub initial_dry_coarse_quanta: u128,
    pub initial_dry_sand_quanta: u128,
    pub initial_water_quanta: u128,
    pub subdivide_coarse_a_quanta: u128,
    pub subdivide_coarse_b_quanta: u128,
    pub cycle_transfer_quanta: u128,
    pub base_metrology_sigma_kg: BigRat,
    pub widened_metrology_sigma_kg: BigRat,
    pub unit_price_cents_per_kg: i128,
    pub expected_attempted_drift_kg: BigRat,
    pub expected_opposite_signed_residual_kg: BigRat,
    pub expected_opposite_abs_residual_sum_kg: BigRat,
    pub expected_preserved_total_dry_quanta: u128,
    pub expected_preserved_water_quanta: u128,
    pub expected_metrology_custody_delta_quanta: i128,
    pub expected_metrology_cash_delta_cents: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportedSlateCaseData {
    pub feed_dry_st: BigRat,
    pub named_output_labels: Vec<String>,
    pub named_output_dry_st: Vec<BigRat>,
    pub ambiguous_bucket_label: String,
    pub ambiguous_bucket_st: BigRat,
    pub stipulated_named_dest_label: String,
    pub stipulated_named_dest_dry_st: BigRat,
    pub water_in_st: BigRat,
    pub water_out_product_moisture_st: BigRat,
    pub water_out_pond_and_recycle_st: BigRat,
    pub expected_e273_named_dry_total_st: BigRat,
    pub expected_e273_unclosed_dry_gap_st: BigRat,
    pub expected_stipulated_dry_total_st: BigRat,
    pub expected_stipulated_water_total_st: BigRat,
    pub expected_stipulated_dry_closed: bool,
    pub expected_stipulated_water_closed: bool,
    pub expected_e273_diagnostic_only: bool,
}

/// Boxed case payloads keep `size_of::<PlantCaseData>()` compact (zero `large_enum_variant`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlantCaseData {
    CampaignLp(Box<CampaignLpCaseData>),
    KaAgg020405(Box<Ka020405CaseData>),
    RefutersB2B1(Box<RefutersB2B1CaseData>),
    KaAgg14Whiten(Box<KaAgg14CaseData>),
    ConservationPxAgg23(Box<ConservationCaseData>),
    ReportedSlateE273(Box<ReportedSlateCaseData>),
}

/// Complete parsed fixture from `crates/fquarry-verify/fixtures/known_answers/gate-plant-01/*.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlantFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub case_kind: PlantCaseKind,
    pub title: String,
    pub synthetic: bool,
    pub anchor: String,
    pub derivation: String,
    pub fixture_digest: WireDigest,
    pub data: PlantCaseData,
    pub negative_controls: Vec<NegativeControlSpec>,
}

// ============================================================================
// Minimal strict TOML parser (zero external crate dependencies)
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

fn parse_quoted_string(raw: &str) -> Result<String, PlantRefusal> {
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
                        return Err(PlantRefusal::proof_failed(format!(
                            "unsupported TOML escape `\\{other}`"
                        )));
                    }
                    None => {
                        return Err(PlantRefusal::proof_failed(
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
    Err(PlantRefusal::proof_failed(format!(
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

fn parse_str_array(raw: &str) -> Result<Vec<String>, PlantRefusal> {
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| PlantRefusal::proof_failed(format!("invalid TOML array `{raw}`")))?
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
        return Err(PlantRefusal::proof_failed(format!(
            "unterminated string inside TOML array `{raw}`"
        )));
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        items.push(parse_quoted_string(tail)?);
    }
    Ok(items)
}

fn parse_toml_value(raw: &str) -> Result<TomlVal, PlantRefusal> {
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
    Err(PlantRefusal::proof_failed(format!(
        "unsupported TOML scalar `{val}` (floats and unquoted tokens are refused)"
    )))
}

fn parse_minimal_toml(raw: &str, source_label: &str) -> Result<ParsedToml, PlantRefusal> {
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
                return Err(PlantRefusal::proof_failed(format!(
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
                return Err(PlantRefusal::proof_failed(format!(
                    "{source_label}: empty TOML table header"
                )));
            }
            doc.tables.entry(name.clone()).or_default();
            target = Target::Table(name);
            continue;
        }
        let Some((k_raw, v_raw)) = line.split_once('=') else {
            return Err(PlantRefusal::proof_failed(format!(
                "{source_label}: invalid TOML line `{line}`"
            )));
        };
        let key = k_raw.trim().to_string();
        if key.is_empty() {
            return Err(PlantRefusal::proof_failed(format!(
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
                    return Err(PlantRefusal::proof_failed(format!(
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
            return Err(PlantRefusal::proof_failed(format!(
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
) -> Result<String, PlantRefusal> {
    match map.remove(key) {
        Some(TomlVal::Str(s)) => Ok(s),
        Some(_) => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected string"
        ))),
        None => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_bool(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<bool, PlantRefusal> {
    match map.remove(key) {
        Some(TomlVal::Bool(b)) => Ok(b),
        Some(_) => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected bool"
        ))),
        None => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_i128(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<i128, PlantRefusal> {
    match map.remove(key) {
        Some(TomlVal::Int(v)) => Ok(v),
        Some(_) => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected integer"
        ))),
        None => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_u128(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<u128, PlantRefusal> {
    let v = take_i128(map, key, ctx)?;
    u128::try_from(v).map_err(|_| {
        PlantRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u128 range"))
    })
}

fn take_u64(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<u64, PlantRefusal> {
    let v = take_i128(map, key, ctx)?;
    u64::try_from(v).map_err(|_| {
        PlantRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u64 range"))
    })
}

fn take_u8(map: &mut BTreeMap<String, TomlVal>, key: &str, ctx: &str) -> Result<u8, PlantRefusal> {
    let v = take_i128(map, key, ctx)?;
    u8::try_from(v).map_err(|_| {
        PlantRefusal::proof_failed(format!("{ctx}: key `{key}` value {v} out of u8 range"))
    })
}

fn take_ratio(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<PlantRatio, PlantRefusal> {
    let s = take_str(map, key, ctx)?;
    PlantRatio::parse_canonical_json(&s)
        .map_err(|e| PlantRefusal::proof_failed(format!("{ctx}: key `{key}`: {}", e.detail)))
}

fn take_big(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<BigRat, PlantRefusal> {
    Ok(take_ratio(map, key, ctx)?.to_big())
}

fn take_str_array(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<Vec<String>, PlantRefusal> {
    match map.remove(key) {
        Some(TomlVal::StrArray(v)) => Ok(v),
        Some(_) => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected string array"
        ))),
        None => Err(PlantRefusal::proof_failed(format!(
            "{ctx}: missing required key `{key}`"
        ))),
    }
}

fn take_big_vec(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<Vec<BigRat>, PlantRefusal> {
    let strs = take_str_array(map, key, ctx)?;
    let mut out = Vec::with_capacity(strs.len());
    for s in strs {
        out.push(PlantRatio::parse_canonical_json(&s)?.to_big());
    }
    Ok(out)
}

fn take_big_array<const N: usize>(
    map: &mut BTreeMap<String, TomlVal>,
    key: &str,
    ctx: &str,
) -> Result<[BigRat; N], PlantRefusal> {
    let v = take_big_vec(map, key, ctx)?;
    v.try_into().map_err(|vec: Vec<BigRat>| {
        PlantRefusal::proof_failed(format!(
            "{ctx}: key `{key}` expected {N} ratios, got {}",
            vec.len()
        ))
    })
}

fn unflatten_square(
    flat: Vec<BigRat>,
    n: usize,
    ctx: &str,
) -> Result<Vec<Vec<BigRat>>, PlantRefusal> {
    if flat.len() != n * n {
        return Err(PlantRefusal::proof_failed(format!(
            "{ctx}: expected {} matrix entries for {n}x{n}, got {}",
            n * n,
            flat.len()
        )));
    }
    let mut rows = Vec::with_capacity(n);
    for chunk in flat.chunks_exact(n) {
        rows.push(chunk.to_vec());
    }
    Ok(rows)
}

fn ensure_empty_map(map: &BTreeMap<String, TomlVal>, ctx: &str) -> Result<(), PlantRefusal> {
    if let Some(extra) = map.keys().next() {
        return Err(PlantRefusal::proof_failed(format!(
            "{ctx}: unknown key `{extra}`"
        )));
    }
    Ok(())
}

/// Strictly decode one `GATE-PLANT-01` fixture TOML string.
pub fn parse_fixture_toml(raw: &str, source_label: &str) -> Result<PlantFixture, PlantRefusal> {
    let mut doc = parse_minimal_toml(raw, source_label)?;
    let fixture_digest = blake3_wire_digest(raw.as_bytes());

    let schema = take_str(&mut doc.top, "schema", source_label)?;
    if schema != PLANT_FIXTURE_SCHEMA_V1 {
        return Err(PlantRefusal::proof_failed(format!(
            "{source_label}: unexpected schema `{schema}`; expected `{PLANT_FIXTURE_SCHEMA_V1}`"
        )));
    }
    let case_id = take_str(&mut doc.top, "case_id", source_label)?;
    let step_id = take_str(&mut doc.top, "step_id", source_label)?;
    let case_kind = PlantCaseKind::parse(&take_str(&mut doc.top, "case_kind", source_label)?)?;
    let title = take_str(&mut doc.top, "title", source_label)?;
    let synthetic = take_bool(&mut doc.top, "synthetic", source_label)?;
    let anchor = take_str(&mut doc.top, "anchor", source_label)?;
    let derivation = take_str(&mut doc.top, "derivation", source_label)?;
    ensure_empty_map(&doc.top, source_label)?;

    let mut inp = doc.tables.remove("inputs").ok_or_else(|| {
        PlantRefusal::proof_failed(format!("{source_label}: missing [inputs] table"))
    })?;
    let mut exp = doc.tables.remove("expected").ok_or_else(|| {
        PlantRefusal::proof_failed(format!("{source_label}: missing [expected] table"))
    })?;
    if let Some(extra_tbl) = doc.tables.keys().next() {
        return Err(PlantRefusal::proof_failed(format!(
            "{source_label}: unexpected TOML table `[{extra_tbl}]`"
        )));
    }

    let neg_rows = doc.arrays.remove("negative_controls").unwrap_or_default();
    let mut negative_controls = Vec::with_capacity(neg_rows.len());
    for mut row in neg_rows {
        let nc_ctx = format!("{source_label}[[negative_controls]]");
        let nc = NegativeControlSpec {
            control_id: take_str(&mut row, "control_id", &nc_ctx)?,
            mutation: take_str(&mut row, "mutation", &nc_ctx)?,
            expected_refusal_code: take_str(&mut row, "expected_refusal_code", &nc_ctx)?,
            expected_exit_code: take_u8(&mut row, "expected_exit_code", &nc_ctx)?,
            anchor: take_str(&mut row, "anchor", &nc_ctx)?,
            rationale: take_str(&mut row, "rationale", &nc_ctx)?,
        };
        ensure_empty_map(&row, &nc_ctx)?;
        negative_controls.push(nc);
    }

    let data = match case_kind {
        PlantCaseKind::CampaignLp => {
            let mut_rows = doc
                .arrays
                .remove("expected.overflow_mutations")
                .unwrap_or_default();
            let mut overflow_mutations = Vec::with_capacity(mut_rows.len());
            for mut mr in mut_rows {
                let m_ctx = format!("{source_label}[[expected.overflow_mutations]]");
                overflow_mutations.push(OverflowMutationExpectation {
                    mutation_id: take_str(&mut mr, "mutation_id", &m_ctx)?,
                    overflow_cost_usd_per_st: take_big(
                        &mut mr,
                        "overflow_cost_usd_per_st",
                        &m_ctx,
                    )?,
                    objective_usd: take_big(&mut mr, "objective_usd", &m_ctx)?,
                    objective_display_usd: take_str(&mut mr, "objective_display_usd", &m_ctx)?,
                    t1_hours: take_big(&mut mr, "t1_hours", &m_ctx)?,
                    t2_hours: take_big(&mut mr, "t2_hours", &m_ctx)?,
                    overflow_dry_st: take_big_array::<4>(&mut mr, "overflow_dry_st", &m_ctx)?,
                    mu_plus_usd_per_st: take_big_array::<4>(&mut mr, "mu_plus_usd_per_st", &m_ctx)?,
                    mu_minus_usd_per_st: take_big_array::<4>(
                        &mut mr,
                        "mu_minus_usd_per_st",
                        &m_ctx,
                    )?,
                });
                ensure_empty_map(&mr, &m_ctx)?;
            }
            let zero4 = [
                BigRat::zero(),
                BigRat::zero(),
                BigRat::zero(),
                BigRat::zero(),
            ];
            let problem = CampaignLpProblem {
                hours_limit: take_big(&mut inp, "hours_limit", source_label)?,
                feed_cost_usd_per_st: take_big(&mut inp, "feed_cost_usd_per_st", source_label)?,
                s1_feed_tph: take_big(&mut inp, "s1_feed_tph", source_label)?,
                s2_feed_tph: take_big(&mut inp, "s2_feed_tph", source_label)?,
                s1_product_tph: take_big_array::<4>(&mut inp, "s1_product_tph", source_label)?,
                s2_product_tph: take_big_array::<4>(&mut inp, "s2_product_tph", source_label)?,
                contributions_usd_per_st: take_big_array::<4>(
                    &mut inp,
                    "contributions_usd_per_st",
                    source_label,
                )?,
                overflow_costs_usd_per_st: take_big_array::<4>(
                    &mut inp,
                    "overflow_costs_usd_per_st",
                    source_label,
                )?,
                caps_dry_st: take_big_array::<4>(&mut inp, "caps_dry_st", source_label)?,
                balance_injections_dry_st: zero4,
            };
            let out = PlantCaseData::CampaignLp(Box::new(CampaignLpCaseData {
                problem,
                sensitivity_delta_native: take_big(
                    &mut inp,
                    "sensitivity_delta_native",
                    source_label,
                )?,
                currency: take_str(&mut inp, "currency", source_label)?,
                price_basis: take_str(&mut inp, "price_basis", source_label)?,
                expected_t1_hours: take_big(&mut exp, "t1_hours", source_label)?,
                expected_t2_hours: take_big(&mut exp, "t2_hours", source_label)?,
                expected_idle_hours: take_big(&mut exp, "idle_hours", source_label)?,
                expected_produced_dry_st: take_big_array::<4>(
                    &mut exp,
                    "produced_dry_st",
                    source_label,
                )?,
                expected_sold_dry_st: take_big_array::<4>(&mut exp, "sold_dry_st", source_label)?,
                expected_overflow_dry_st: take_big_array::<4>(
                    &mut exp,
                    "overflow_dry_st",
                    source_label,
                )?,
                expected_objective_usd: take_big(&mut exp, "objective_usd", source_label)?,
                expected_objective_display_usd: take_str(
                    &mut exp,
                    "objective_display_usd",
                    source_label,
                )?,
                expected_objective_cents_half_even: take_i128(
                    &mut exp,
                    "objective_cents_half_even",
                    source_label,
                )?,
                expected_pi_h_plus: take_big(&mut exp, "pi_h_plus_usd_per_h", source_label)?,
                expected_pi_h_minus: take_big(&mut exp, "pi_h_minus_usd_per_h", source_label)?,
                expected_pi_h_is_degenerate: take_bool(
                    &mut exp,
                    "pi_h_is_degenerate",
                    source_label,
                )?,
                expected_kappa_plus: take_big_array::<4>(
                    &mut exp,
                    "kappa_plus_usd_per_st",
                    source_label,
                )?,
                expected_kappa_minus: take_big_array::<4>(
                    &mut exp,
                    "kappa_minus_usd_per_st",
                    source_label,
                )?,
                expected_kappa_has_degenerate: take_bool(
                    &mut exp,
                    "kappa_has_degenerate",
                    source_label,
                )?,
                expected_mu_plus: take_big_array::<4>(
                    &mut exp,
                    "mu_plus_usd_per_st",
                    source_label,
                )?,
                expected_mu_minus: take_big_array::<4>(
                    &mut exp,
                    "mu_minus_usd_per_st",
                    source_label,
                )?,
                overflow_mutations,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        PlantCaseKind::KaAgg020405 => {
            let mut_rows = doc
                .arrays
                .remove("expected.ka04_mutations")
                .ok_or_else(|| {
                    PlantRefusal::proof_failed(format!(
                        "{source_label}: missing [[expected.ka04_mutations]]"
                    ))
                })?;
            let mut ka04_mutations = Vec::with_capacity(mut_rows.len());
            for mut mr in mut_rows {
                let m_ctx = format!("{source_label}[[expected.ka04_mutations]]");
                ka04_mutations.push(Ka04MutationExpectation {
                    mutation_id: take_str(&mut mr, "mutation_id", &m_ctx)?,
                    delay_prob: take_big(&mut mr, "delay_prob", &m_ctx)?,
                    delay_cost_usd: take_big(&mut mr, "delay_cost_usd", &m_ctx)?,
                    net_usd: take_big(&mut mr, "net_usd", &m_ctx)?,
                });
                ensure_empty_map(&mr, &m_ctx)?;
            }
            let ka02 = KaAgg02Request {
                feed_dry_st: take_big(&mut inp, "ka02_feed_dry_st", source_label)?,
                premium_dry_st: take_big(&mut inp, "ka02_premium_dry_st", source_label)?,
                fines_dry_st: take_big(&mut inp, "ka02_fines_dry_st", source_label)?,
                loss_dry_st: take_big(&mut inp, "ka02_loss_dry_st", source_label)?,
                premium_margin_usd_per_st: take_big(
                    &mut inp,
                    "ka02_premium_margin_usd_per_st",
                    source_label,
                )?,
                fines_carry_usd_per_st: take_big(
                    &mut inp,
                    "ka02_fines_carry_usd_per_st",
                    source_label,
                )?,
                fines_disposal_usd_per_st: take_big(
                    &mut inp,
                    "ka02_fines_disposal_usd_per_st",
                    source_label,
                )?,
            };
            let ka04 = KaAgg04Request {
                volume_dry_st: take_big(&mut inp, "ka04_volume_dry_st", source_label)?,
                margin_usd_per_st: take_big(&mut inp, "ka04_margin_usd_per_st", source_label)?,
                second_shift_usd: take_big(&mut inp, "ka04_second_shift_usd", source_label)?,
                working_capital_usd: take_big(&mut inp, "ka04_working_capital_usd", source_label)?,
                delay_prob: take_big(&mut inp, "ka04_delay_prob", source_label)?,
                delay_cost_usd: take_big(&mut inp, "ka04_delay_cost_usd", source_label)?,
            };
            let out = PlantCaseData::KaAgg020405(Box::new(Ka020405CaseData {
                ka02,
                ka04,
                ka05_crusher_old_tph: take_big(&mut inp, "ka05_crusher_old_tph", source_label)?,
                ka05_crusher_new_tph: take_big(&mut inp, "ka05_crusher_new_tph", source_label)?,
                ka05_screen_cap_tph: take_big(&mut inp, "ka05_screen_cap_tph", source_label)?,
                ka05_line_base_tph: take_big(&mut inp, "ka05_line_base_tph", source_label)?,
                ka05_annual_hours: take_big(&mut inp, "ka05_annual_hours", source_label)?,
                expected_ka02_mass_closed: take_bool(&mut exp, "ka02_mass_closed", source_label)?,
                expected_ka02_gross_usd: take_big(&mut exp, "ka02_gross_usd", source_label)?,
                expected_ka02_net_carry_usd: take_big(
                    &mut exp,
                    "ka02_net_carry_usd",
                    source_label,
                )?,
                expected_ka02_net_disposal_usd: take_big(
                    &mut exp,
                    "ka02_net_disposal_usd",
                    source_label,
                )?,
                expected_ka04_gross_usd: take_big(&mut exp, "ka04_gross_usd", source_label)?,
                expected_ka04_total_cost_usd: take_big(
                    &mut exp,
                    "ka04_total_cost_usd",
                    source_label,
                )?,
                expected_ka04_net_usd: take_big(&mut exp, "ka04_net_usd", source_label)?,
                expected_ka05_effective_gain_tph: take_big(
                    &mut exp,
                    "ka05_effective_gain_tph",
                    source_label,
                )?,
                expected_ka05_annual_gain_dry_st: take_big(
                    &mut exp,
                    "ka05_annual_gain_dry_st",
                    source_label,
                )?,
                expected_ka05_naive_crusher_gain_dry_st: take_big(
                    &mut exp,
                    "ka05_naive_crusher_gain_dry_st",
                    source_label,
                )?,
                ka04_mutations,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        PlantCaseKind::RefutersB2B1 => {
            let b1_3_b = unflatten_square(
                take_big_vec(&mut inp, "b1_3_b_flat", source_label)?,
                3,
                source_label,
            )?;
            let b1_6_b = unflatten_square(
                take_big_vec(&mut inp, "b1_6_b_flat", source_label)?,
                6,
                source_label,
            )?;
            let out = PlantCaseData::RefutersB2B1(Box::new(RefutersB2B1CaseData {
                prem_price: take_big(&mut inp, "prem_price_usd_per_st", source_label)?,
                sand_price: take_big(&mut inp, "sand_price_usd_per_st", source_label)?,
                w1_dry_a: take_big_array::<3>(&mut inp, "w1_dry_a", source_label)?,
                w1_dry_b: take_big_array::<3>(&mut inp, "w1_dry_b", source_label)?,
                w1_wet_a: take_big_array::<3>(&mut inp, "w1_wet_a", source_label)?,
                w1_wet_b: take_big_array::<3>(&mut inp, "w1_wet_b", source_label)?,
                w2_dry_a: take_big_array::<3>(&mut inp, "w2_dry_a", source_label)?,
                w2_dry_b: take_big_array::<3>(&mut inp, "w2_dry_b", source_label)?,
                w2_wet_a: take_big_array::<3>(&mut inp, "w2_wet_a", source_label)?,
                w2_wet_b: take_big_array::<3>(&mut inp, "w2_wet_b", source_label)?,
                bin_capacity: take_big(&mut inp, "bin_capacity_dry_st", source_label)?,
                demand_windows: take_big_vec(&mut inp, "demand_windows_dry_st", source_label)?,
                early_prod_windows: take_big_vec(
                    &mut inp,
                    "early_prod_windows_dry_st",
                    source_label,
                )?,
                late_prod_windows: take_big_vec(
                    &mut inp,
                    "late_prod_windows_dry_st",
                    source_label,
                )?,
                rank1_feed_in: take_big(&mut inp, "rank1_feed_in_dry_st", source_label)?,
                rank1_product_out: take_big(&mut inp, "rank1_product_out_dry_st", source_label)?,
                rank1_split_a: take_big_array::<2>(&mut inp, "rank1_split_a", source_label)?,
                rank1_split_b: take_big_array::<2>(&mut inp, "rank1_split_b", source_label)?,
                rank1_circ_a: take_big(&mut inp, "rank1_circulating_a_tph", source_label)?,
                rank1_circ_b: take_big(&mut inp, "rank1_circulating_b_tph", source_label)?,
                b1_3_c: take_big_vec(&mut inp, "b1_3_c", source_label)?,
                b1_3_b,
                b1_3_f: take_big_vec(&mut inp, "b1_3_f", source_label)?,
                b1_3_f_fine: take_big_vec(&mut inp, "b1_3_f_fine", source_label)?,
                b1_6_c: take_big_vec(&mut inp, "b1_6_c", source_label)?,
                b1_6_b,
                b1_6_f: take_big_vec(&mut inp, "b1_6_f", source_label)?,
                expected_w1_dry_a: take_big(&mut exp, "w1_dry_a_usd_per_h", source_label)?,
                expected_w1_dry_b: take_big(&mut exp, "w1_dry_b_usd_per_h", source_label)?,
                expected_w1_wet_a: take_big(&mut exp, "w1_wet_a_usd_per_h", source_label)?,
                expected_w1_wet_b: take_big(&mut exp, "w1_wet_b_usd_per_h", source_label)?,
                expected_w2_dry_b: take_big(&mut exp, "w2_dry_b_usd_per_h", source_label)?,
                expected_w2_wet_a: take_big(&mut exp, "w2_wet_a_usd_per_h", source_label)?,
                expected_early_soe: take_big_array::<3>(
                    &mut exp,
                    "early_shipped_overflow_ending",
                    source_label,
                )?,
                expected_late_soe: take_big_array::<3>(
                    &mut exp,
                    "late_shipped_overflow_ending",
                    source_label,
                )?,
                expected_b1_3_p: take_big_vec(&mut exp, "b1_3_p", source_label)?,
                expected_b1_3_loss_tph_disp: take_str(
                    &mut exp,
                    "b1_3_omitted_bypass_loss_display_tph",
                    source_label,
                )?,
                expected_b1_3_loss_pct_disp: take_str(
                    &mut exp,
                    "b1_3_omitted_bypass_loss_display_pct",
                    source_label,
                )?,
                expected_b1_6_p: take_big_vec(&mut exp, "b1_6_p", source_label)?,
                expected_b1_6_loss_tph_disp: take_str(
                    &mut exp,
                    "b1_6_omitted_bypass_loss_display_tph",
                    source_label,
                )?,
                expected_b1_6_loss_pct_disp: take_str(
                    &mut exp,
                    "b1_6_omitted_bypass_loss_display_pct",
                    source_label,
                )?,
                expected_b1_3_fine_p: take_big_vec(&mut exp, "b1_3_fine_p", source_label)?,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        PlantCaseKind::KaAgg14Whiten => {
            let class_ids = take_str_array(&mut inp, "class_ids_ascending", source_label)?;
            let n = class_ids.len();
            let b_asc = unflatten_square(
                take_big_vec(&mut inp, "b_ascending_flat", source_label)?,
                n,
                source_label,
            )?;
            let out = PlantCaseData::KaAgg14Whiten(Box::new(KaAgg14CaseData {
                class_ids_ascending: class_ids,
                b_ascending: b_asc,
                c_ascending: take_big_vec(&mut inp, "c_ascending", source_label)?,
                f_ascending: take_big_vec(&mut inp, "f_ascending", source_label)?,
                expected_x_ascending: take_big_vec(&mut exp, "x_ascending", source_label)?,
                expected_bypass_ascending: take_big_vec(
                    &mut exp,
                    "bypass_ascending",
                    source_label,
                )?,
                expected_bx_ascending: take_big_vec(&mut exp, "bx_ascending", source_label)?,
                expected_p_ascending: take_big_vec(&mut exp, "p_ascending", source_label)?,
                expected_total_product_tph: take_big(&mut exp, "total_product_tph", source_label)?,
                expected_breakage_zone_total_tph: take_big(
                    &mut exp,
                    "breakage_zone_total_tph",
                    source_label,
                )?,
                expected_load_ratio: take_big(&mut exp, "load_ratio", source_label)?,
                expected_wrong_forward_p: take_big_vec(&mut exp, "wrong_forward_p", source_label)?,
                expected_wrong_forward_total_tph: take_big(
                    &mut exp,
                    "wrong_forward_total_tph",
                    source_label,
                )?,
                expected_zero_c_p: take_big_vec(&mut exp, "zero_c_p", source_label)?,
                expected_unforced_trapped_p: take_big_vec(
                    &mut exp,
                    "unforced_trapped_p",
                    source_label,
                )?,
                expected_unforced_trapped_diagnostic: take_bool(
                    &mut exp,
                    "unforced_trapped_diagnostic",
                    source_label,
                )?,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        PlantCaseKind::ConservationPxAgg23 => {
            let out = PlantCaseData::ConservationPxAgg23(Box::new(ConservationCaseData {
                old_local_allowance_kg: take_big(&mut inp, "old_local_allowance_kg", source_label)?,
                drift_event_count: take_u64(&mut inp, "drift_event_count", source_label)?,
                drift_per_event_kg: take_big(&mut inp, "drift_per_event_kg", source_label)?,
                episode_bound_kg: take_big(&mut inp, "episode_bound_kg", source_label)?,
                opposite_sign_step_kg: take_big(&mut inp, "opposite_sign_step_kg", source_label)?,
                custody_quantum_kg: take_ratio(&mut inp, "custody_quantum_kg", source_label)?,
                initial_dry_coarse_quanta: take_u128(
                    &mut inp,
                    "initial_dry_coarse_quanta",
                    source_label,
                )?,
                initial_dry_sand_quanta: take_u128(
                    &mut inp,
                    "initial_dry_sand_quanta",
                    source_label,
                )?,
                initial_water_quanta: take_u128(&mut inp, "initial_water_quanta", source_label)?,
                subdivide_coarse_a_quanta: take_u128(
                    &mut inp,
                    "subdivide_coarse_a_quanta",
                    source_label,
                )?,
                subdivide_coarse_b_quanta: take_u128(
                    &mut inp,
                    "subdivide_coarse_b_quanta",
                    source_label,
                )?,
                cycle_transfer_quanta: take_u128(&mut inp, "cycle_transfer_quanta", source_label)?,
                base_metrology_sigma_kg: take_big(
                    &mut inp,
                    "base_metrology_sigma_kg",
                    source_label,
                )?,
                widened_metrology_sigma_kg: take_big(
                    &mut inp,
                    "widened_metrology_sigma_kg",
                    source_label,
                )?,
                unit_price_cents_per_kg: take_i128(
                    &mut inp,
                    "unit_price_cents_per_kg",
                    source_label,
                )?,
                expected_attempted_drift_kg: take_big(
                    &mut exp,
                    "attempted_drift_kg",
                    source_label,
                )?,
                expected_opposite_signed_residual_kg: take_big(
                    &mut exp,
                    "opposite_signed_residual_kg",
                    source_label,
                )?,
                expected_opposite_abs_residual_sum_kg: take_big(
                    &mut exp,
                    "opposite_abs_residual_sum_kg",
                    source_label,
                )?,
                expected_preserved_total_dry_quanta: take_u128(
                    &mut exp,
                    "preserved_total_dry_quanta",
                    source_label,
                )?,
                expected_preserved_water_quanta: take_u128(
                    &mut exp,
                    "preserved_water_quanta",
                    source_label,
                )?,
                expected_metrology_custody_delta_quanta: take_i128(
                    &mut exp,
                    "metrology_custody_delta_quanta",
                    source_label,
                )?,
                expected_metrology_cash_delta_cents: take_i128(
                    &mut exp,
                    "metrology_cash_delta_cents",
                    source_label,
                )?,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
        PlantCaseKind::ReportedSlateE273 => {
            let out = PlantCaseData::ReportedSlateE273(Box::new(ReportedSlateCaseData {
                feed_dry_st: take_big(&mut inp, "feed_dry_st", source_label)?,
                named_output_labels: take_str_array(&mut inp, "named_output_labels", source_label)?,
                named_output_dry_st: take_big_vec(&mut inp, "named_output_dry_st", source_label)?,
                ambiguous_bucket_label: take_str(&mut inp, "ambiguous_bucket_label", source_label)?,
                ambiguous_bucket_st: take_big(&mut inp, "ambiguous_bucket_st", source_label)?,
                stipulated_named_dest_label: take_str(
                    &mut inp,
                    "stipulated_named_dest_label",
                    source_label,
                )?,
                stipulated_named_dest_dry_st: take_big(
                    &mut inp,
                    "stipulated_named_dest_dry_st",
                    source_label,
                )?,
                water_in_st: take_big(&mut inp, "water_in_st", source_label)?,
                water_out_product_moisture_st: take_big(
                    &mut inp,
                    "water_out_product_moisture_st",
                    source_label,
                )?,
                water_out_pond_and_recycle_st: take_big(
                    &mut inp,
                    "water_out_pond_and_recycle_st",
                    source_label,
                )?,
                expected_e273_named_dry_total_st: take_big(
                    &mut exp,
                    "e273_named_dry_total_st",
                    source_label,
                )?,
                expected_e273_unclosed_dry_gap_st: take_big(
                    &mut exp,
                    "e273_unclosed_dry_gap_st",
                    source_label,
                )?,
                expected_stipulated_dry_total_st: take_big(
                    &mut exp,
                    "stipulated_dry_total_st",
                    source_label,
                )?,
                expected_stipulated_water_total_st: take_big(
                    &mut exp,
                    "stipulated_water_total_st",
                    source_label,
                )?,
                expected_stipulated_dry_closed: take_bool(
                    &mut exp,
                    "stipulated_dry_closed",
                    source_label,
                )?,
                expected_stipulated_water_closed: take_bool(
                    &mut exp,
                    "stipulated_water_closed",
                    source_label,
                )?,
                expected_e273_diagnostic_only: take_bool(
                    &mut exp,
                    "e273_diagnostic_only",
                    source_label,
                )?,
            }));
            ensure_empty_map(&inp, source_label)?;
            ensure_empty_map(&exp, source_label)?;
            out
        }
    };

    if let Some(extra_arr) = doc.arrays.keys().next() {
        return Err(PlantRefusal::proof_failed(format!(
            "{source_label}: unexpected TOML array table `[[{extra_arr}]]`"
        )));
    }

    Ok(PlantFixture {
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

pub fn load_fixture_from_path(path: &Path) -> Result<PlantFixture, PlantRefusal> {
    let raw = fs::read_to_string(path).map_err(|e| {
        PlantRefusal::proof_failed(format!("failed reading `{}`: {e}", path.display()))
    })?;
    parse_fixture_toml(&raw, &path.display().to_string())
}

pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<PlantFixture>, PlantRefusal> {
    let mut out = Vec::with_capacity(GATE_PLANT_01_STEP_IDS.len());
    for (idx, step_id) in GATE_PLANT_01_STEP_IDS.iter().enumerate() {
        let p = dir.join(format!("{step_id}.toml"));
        let fix = load_fixture_from_path(&p)?;
        if fix.step_id != *step_id || fix.case_id != GATE_PLANT_01_CASE_IDS[idx] {
            return Err(PlantRefusal::proof_failed(format!(
                "fixture `{}` declared step_id=`{}` case_id=`{}`, expected `{}`/`{}`",
                p.display(),
                fix.step_id,
                fix.case_id,
                step_id,
                GATE_PLANT_01_CASE_IDS[idx]
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

pub fn load_pinned_roster() -> Result<Vec<PlantFixture>, PlantRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_PLANT_01_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_PLANT_01_FIXTURES.iter().enumerate() {
        let fix = parse_fixture_toml(raw, step_id)?;
        if fix.step_id != step_id || fix.case_id != GATE_PLANT_01_CASE_IDS[idx] {
            return Err(PlantRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` mismatch"
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Verify that every `(code, exit)` pair in `REGISTERED_PLANT_REFUSALS` matches live `registries/refusals.toml`.
pub fn verify_refusal_registry_rows(refusals_toml: &str) -> Result<(), PlantRefusal> {
    let mut rows: BTreeMap<String, u8> = BTreeMap::new();
    let mut current_code: Option<String> = None;
    let mut current_exit: Option<u8> = None;

    let flush = |code: &mut Option<String>,
                 exit: &mut Option<u8>,
                 rows: &mut BTreeMap<String, u8>|
     -> Result<(), PlantRefusal> {
        if let (Some(c), Some(e)) = (code.take(), exit.take())
            && rows.insert(c.clone(), e).is_some()
        {
            return Err(PlantRefusal::proof_failed(format!(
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
                    PlantRefusal::proof_failed(format!(
                        "invalid exit_code `{val}` in refusals.toml"
                    ))
                })?;
                current_exit = Some(parsed);
            }
        }
    }
    flush(&mut current_code, &mut current_exit, &mut rows)?;

    for &(code, expected_exit) in &REGISTERED_PLANT_REFUSALS {
        let Some(&actual_exit) = rows.get(code) else {
            return Err(PlantRefusal::proof_failed(format!(
                "registered refusal `{code}` missing from registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(PlantRefusal::proof_failed(format!(
                "refusal `{code}` exit_code mismatch: registry has {actual_exit}, expected {expected_exit}"
            )));
        }
    }
    Ok(())
}

// ============================================================================
// Case execution, negative-control execution, and BD-013 rerun entry point
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlantCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub case_kind: String,
    pub cut: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub canonical_payload: String,
    pub output_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlantNegativeControlResult {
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
) -> Result<(), PlantRefusal> {
    if actual != expected {
        return Err(PlantRefusal::proof_failed(format!(
            "{label} mismatch: actual={actual:?}, expected={expected:?}"
        )));
    }
    Ok(())
}

/// Run one `GATE-PLANT-01` case using the general oracle, comparing every computed output against
/// the frozen fixture and emitting ONLY computed values (never copied from `expected`).
pub fn run_case(fixture: &PlantFixture, cut: &str) -> Result<PlantCaseResult, PlantRefusal> {
    let payload_value: serde_json::Value = match &fixture.data {
        PlantCaseData::CampaignLp(lp) => {
            let cert = certify_campaign_lp_sensitivities(
                &lp.problem,
                &lp.sensitivity_delta_native,
                SensitivityObjectiveSource::UnroundedExactWitness,
            )?;
            let base = &cert.base;
            let obj_disp = base.witness.objective_usd.format_fixed_half_even(2)?;

            check_eq("t1_hours", &base.t1, &lp.expected_t1_hours)?;
            check_eq("t2_hours", &base.t2, &lp.expected_t2_hours)?;
            check_eq("idle_hours", &base.idle, &lp.expected_idle_hours)?;
            check_eq(
                "produced_dry_st",
                &base.produced,
                &lp.expected_produced_dry_st,
            )?;
            check_eq("sold_dry_st", &base.sold, &lp.expected_sold_dry_st)?;
            check_eq(
                "overflow_dry_st",
                &base.overflow,
                &lp.expected_overflow_dry_st,
            )?;
            check_eq(
                "objective_usd",
                &base.witness.objective_usd,
                &lp.expected_objective_usd,
            )?;
            check_eq(
                "objective_display_usd",
                &obj_disp,
                &lp.expected_objective_display_usd,
            )?;
            check_eq(
                "objective_cents_half_even",
                &cert.objective_cents_half_even,
                &lp.expected_objective_cents_half_even,
            )?;
            check_eq(
                "pi_h_plus",
                &cert.pi_h.plus_usd_per_unit,
                &lp.expected_pi_h_plus,
            )?;
            check_eq(
                "pi_h_minus",
                &cert.pi_h.minus_usd_per_unit,
                &lp.expected_pi_h_minus,
            )?;
            check_eq(
                "pi_h_is_degenerate",
                &cert.pi_h.is_degenerate,
                &lp.expected_pi_h_is_degenerate,
            )?;

            let k_plus: [BigRat; 4] = [
                cert.kappas[0].plus_usd_per_unit.clone(),
                cert.kappas[1].plus_usd_per_unit.clone(),
                cert.kappas[2].plus_usd_per_unit.clone(),
                cert.kappas[3].plus_usd_per_unit.clone(),
            ];
            let k_minus: [BigRat; 4] = [
                cert.kappas[0].minus_usd_per_unit.clone(),
                cert.kappas[1].minus_usd_per_unit.clone(),
                cert.kappas[2].minus_usd_per_unit.clone(),
                cert.kappas[3].minus_usd_per_unit.clone(),
            ];
            let k_degen = cert.kappas.iter().any(|d| d.is_degenerate);
            check_eq("kappa_plus", &k_plus, &lp.expected_kappa_plus)?;
            check_eq("kappa_minus", &k_minus, &lp.expected_kappa_minus)?;
            check_eq(
                "kappa_has_degenerate",
                &k_degen,
                &lp.expected_kappa_has_degenerate,
            )?;

            let m_plus: [BigRat; 4] = [
                cert.mus[0].plus_usd_per_unit.clone(),
                cert.mus[1].plus_usd_per_unit.clone(),
                cert.mus[2].plus_usd_per_unit.clone(),
                cert.mus[3].plus_usd_per_unit.clone(),
            ];
            let m_minus: [BigRat; 4] = [
                cert.mus[0].minus_usd_per_unit.clone(),
                cert.mus[1].minus_usd_per_unit.clone(),
                cert.mus[2].minus_usd_per_unit.clone(),
                cert.mus[3].minus_usd_per_unit.clone(),
            ];
            check_eq("mu_plus", &m_plus, &lp.expected_mu_plus)?;
            check_eq("mu_minus", &m_minus, &lp.expected_mu_minus)?;

            // Verify mu_j == -d_j on every strictly overflowing product.
            for j in 0..4 {
                if base.overflow[j].is_positive() {
                    let neg_d = lp.problem.overflow_costs_usd_per_st[j].neg();
                    check_eq("overflow_mu_plus", &m_plus[j], &neg_d)?;
                    check_eq("overflow_mu_minus", &m_minus[j], &neg_d)?;
                }
            }

            // Evaluate any registered overflow-cost mutations (Cases D and E).
            let mut mut_records = Vec::with_capacity(lp.overflow_mutations.len());
            for om in &lp.overflow_mutations {
                let mut m_prob = lp.problem.clone();
                m_prob.overflow_costs_usd_per_st = [
                    om.overflow_cost_usd_per_st.clone(),
                    om.overflow_cost_usd_per_st.clone(),
                    om.overflow_cost_usd_per_st.clone(),
                    om.overflow_cost_usd_per_st.clone(),
                ];
                let m_cert = certify_campaign_lp_sensitivities(
                    &m_prob,
                    &lp.sensitivity_delta_native,
                    SensitivityObjectiveSource::UnroundedExactWitness,
                )?;
                let m_disp = m_cert
                    .base
                    .witness
                    .objective_usd
                    .format_fixed_half_even(2)?;
                check_eq(
                    "mut_obj",
                    &m_cert.base.witness.objective_usd,
                    &om.objective_usd,
                )?;
                check_eq("mut_disp", &m_disp, &om.objective_display_usd)?;
                check_eq("mut_t1", &m_cert.base.t1, &om.t1_hours)?;
                check_eq("mut_t2", &m_cert.base.t2, &om.t2_hours)?;
                check_eq("mut_ovf", &m_cert.base.overflow, &om.overflow_dry_st)?;
                let mm_plus: [BigRat; 4] = [
                    m_cert.mus[0].plus_usd_per_unit.clone(),
                    m_cert.mus[1].plus_usd_per_unit.clone(),
                    m_cert.mus[2].plus_usd_per_unit.clone(),
                    m_cert.mus[3].plus_usd_per_unit.clone(),
                ];
                let mm_minus: [BigRat; 4] = [
                    m_cert.mus[0].minus_usd_per_unit.clone(),
                    m_cert.mus[1].minus_usd_per_unit.clone(),
                    m_cert.mus[2].minus_usd_per_unit.clone(),
                    m_cert.mus[3].minus_usd_per_unit.clone(),
                ];
                check_eq("mut_mu_plus", &mm_plus, &om.mu_plus_usd_per_st)?;
                check_eq("mut_mu_minus", &mm_minus, &om.mu_minus_usd_per_st)?;
                for j in 0..4 {
                    if m_cert.base.overflow[j].is_positive() {
                        let neg_d = om.overflow_cost_usd_per_st.neg();
                        check_eq("mut_ovf_mu_plus", &mm_plus[j], &neg_d)?;
                        check_eq("mut_ovf_mu_minus", &mm_minus[j], &neg_d)?;
                    }
                }
                mut_records.push(serde_json::json!({
                    "mu_minus_usd_per_st": mm_minus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                    "mu_plus_usd_per_st": mm_plus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                    "mutation_id": om.mutation_id,
                    "objective_display_usd": m_disp,
                    "objective_usd": m_cert.base.witness.objective_usd.to_canonical_json(),
                    "overflow_dry_st": m_cert.base.overflow.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                    "t1_hours": m_cert.base.t1.to_canonical_json(),
                    "t2_hours": m_cert.base.t2.to_canonical_json(),
                }));
            }

            serde_json::json!({
                "case_id": fixture.case_id,
                "certified_before_cents": cert.certified_before_cents,
                "complementarity_gap": base.complementarity_gap.to_canonical_json(),
                "currency": lp.currency,
                "cut": cut,
                "dual_objective_usd": base.dual_objective_usd.to_canonical_json(),
                "idle_hours": base.idle.to_canonical_json(),
                "kappa_has_degenerate": k_degen,
                "kappa_minus_usd_per_st": k_minus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "kappa_plus_usd_per_st": k_plus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "lp_input_digest": base.witness.lp_input_digest.as_str(),
                "mu_minus_usd_per_st": m_minus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "mu_plus_usd_per_st": m_plus.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "objective_cents_half_even": cert.objective_cents_half_even,
                "objective_display_usd": obj_disp,
                "objective_usd": base.witness.objective_usd.to_canonical_json(),
                "overflow_dry_st": base.overflow.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "overflow_mutations": mut_records,
                "pi_h_is_degenerate": cert.pi_h.is_degenerate,
                "pi_h_minus_usd_per_h": cert.pi_h.minus_usd_per_unit.to_canonical_json(),
                "pi_h_plus_usd_per_h": cert.pi_h.plus_usd_per_unit.to_canonical_json(),
                "price_basis": lp.price_basis,
                "produced_dry_st": base.produced.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "sold_dry_st": base.sold.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "t1_hours": base.t1.to_canonical_json(),
                "t2_hours": base.t2.to_canonical_json(),
            })
        }
        PlantCaseData::KaAgg020405(d) => {
            let r02 = evaluate_ka_agg_02(&d.ka02)?;
            check_eq(
                "ka02_mass_closed",
                &r02.mass_closed,
                &d.expected_ka02_mass_closed,
            )?;
            check_eq("ka02_gross_usd", &r02.gross_usd, &d.expected_ka02_gross_usd)?;
            check_eq(
                "ka02_net_carry_usd",
                &r02.net_carry_usd,
                &d.expected_ka02_net_carry_usd,
            )?;
            check_eq(
                "ka02_net_disposal_usd",
                &r02.net_disposal_usd,
                &d.expected_ka02_net_disposal_usd,
            )?;

            let r04 = evaluate_ka_agg_04(&d.ka04)?;
            check_eq("ka04_gross_usd", &r04.gross_usd, &d.expected_ka04_gross_usd)?;
            check_eq(
                "ka04_total_cost_usd",
                &r04.total_cost_usd,
                &d.expected_ka04_total_cost_usd,
            )?;
            check_eq("ka04_net_usd", &r04.net_usd, &d.expected_ka04_net_usd)?;

            let mut ka04_mut_out = Vec::with_capacity(d.ka04_mutations.len());
            for m in &d.ka04_mutations {
                let mut req = d.ka04.clone();
                req.delay_prob = m.delay_prob.clone();
                req.delay_cost_usd = m.delay_cost_usd.clone();
                let res = evaluate_ka_agg_04(&req)?;
                check_eq("ka04_mut_net", &res.net_usd, &m.net_usd)?;
                ka04_mut_out.push(serde_json::json!({
                    "mutation_id": m.mutation_id,
                    "net_usd": res.net_usd.to_canonical_json(),
                }));
            }

            let r05 = evaluate_ka_agg_05(
                &d.ka05_crusher_old_tph,
                &d.ka05_crusher_new_tph,
                &d.ka05_screen_cap_tph,
                &d.ka05_line_base_tph,
                &d.ka05_annual_hours,
            )?;
            check_eq(
                "ka05_effective_gain_tph",
                &r05.effective_gain_tph,
                &d.expected_ka05_effective_gain_tph,
            )?;
            check_eq(
                "ka05_annual_gain_dry_st",
                &r05.annual_gain_dry_st,
                &d.expected_ka05_annual_gain_dry_st,
            )?;
            check_eq(
                "ka05_naive_crusher_gain_dry_st",
                &r05.naive_crusher_gain_dry_st,
                &d.expected_ka05_naive_crusher_gain_dry_st,
            )?;

            serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "ka02_gross_usd": r02.gross_usd.to_canonical_json(),
                "ka02_mass_closed": r02.mass_closed,
                "ka02_net_carry_usd": r02.net_carry_usd.to_canonical_json(),
                "ka02_net_disposal_usd": r02.net_disposal_usd.to_canonical_json(),
                "ka04_gross_usd": r04.gross_usd.to_canonical_json(),
                "ka04_mutations": ka04_mut_out,
                "ka04_net_usd": r04.net_usd.to_canonical_json(),
                "ka04_total_cost_usd": r04.total_cost_usd.to_canonical_json(),
                "ka05_annual_gain_dry_st": r05.annual_gain_dry_st.to_canonical_json(),
                "ka05_effective_gain_tph": r05.effective_gain_tph.to_canonical_json(),
                "ka05_naive_crusher_gain_dry_st": r05.naive_crusher_gain_dry_st.to_canonical_json(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            })
        }
        PlantCaseData::RefutersB2B1(d) => {
            let hundred = BigRat::from_int(100);
            let w1_da = evaluate_regime_slate_usd_per_h(
                &d.w1_dry_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_db = evaluate_regime_slate_usd_per_h(
                &d.w1_dry_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_wa = evaluate_regime_slate_usd_per_h(
                &d.w1_wet_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_wb = evaluate_regime_slate_usd_per_h(
                &d.w1_wet_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_db = evaluate_regime_slate_usd_per_h(
                &d.w2_dry_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_wa = evaluate_regime_slate_usd_per_h(
                &d.w2_wet_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            check_eq("w1_dry_a", &w1_da, &d.expected_w1_dry_a)?;
            check_eq("w1_dry_b", &w1_db, &d.expected_w1_dry_b)?;
            check_eq("w1_wet_a", &w1_wa, &d.expected_w1_wet_a)?;
            check_eq("w1_wet_b", &w1_wb, &d.expected_w1_wet_b)?;
            check_eq("w2_dry_b", &w2_db, &d.expected_w2_dry_b)?;
            check_eq("w2_wet_a", &w2_wa, &d.expected_w2_wet_a)?;

            let early =
                evaluate_arrival_order(&d.early_prod_windows, &d.demand_windows, &d.bin_capacity)?;
            let late =
                evaluate_arrival_order(&d.late_prod_windows, &d.demand_windows, &d.bin_capacity)?;
            let early_arr = [
                early.shipped_dry_st.clone(),
                early.overflow_dry_st.clone(),
                early.ending_inventory_dry_st.clone(),
            ];
            let late_arr = [
                late.shipped_dry_st.clone(),
                late.overflow_dry_st.clone(),
                late.ending_inventory_dry_st.clone(),
            ];
            check_eq("early_soe", &early_arr, &d.expected_early_soe)?;
            check_eq("late_soe", &late_arr, &d.expected_late_soe)?;

            // B1 3-class and 6-class Whiten bypass closure vs independent dense oracle (<= 1e-12 rel).
            let rel_tol = BigRat::from_frac(1, 1_000_000_000_000)?; // 1e-12
            let id3 = vec![0, 1, 2];
            let order3 = WhitenSolveOrder::DecreasingDiameter {
                permutation_digest: compute_permutation_digest(&id3)?,
                external_to_solver: id3,
            };
            let w3_tri = solve_whiten_triangular(&d.b1_3_b, &d.b1_3_c, &d.b1_3_f, order3.clone())?;
            let w3_dense = solve_whiten_dense(&d.b1_3_b, &d.b1_3_c, &d.b1_3_f)?;
            for (pt, pd) in w3_tri.product.iter().zip(w3_dense.iter()) {
                if !pt.within_rel_tol(pd, &rel_tol)? {
                    return Err(PlantRefusal::proof_failed(
                        "B1 3-class Whiten triangular vs dense exceeded 1e-12 rel",
                    ));
                }
            }
            check_eq("b1_3_p", &w3_tri.product, &d.expected_b1_3_p)?;
            let mut ovf3_sum = BigRat::zero();
            for v in &w3_tri.overflow_no_bypass {
                ovf3_sum = ovf3_sum.add(v)?;
            }
            let loss3 = w3_tri.total_product.sub(&ovf3_sum)?;
            let loss3_pct = loss3.div(&w3_tri.total_product)?.mul(&hundred)?;
            let loss3_disp = loss3.format_fixed_half_even(4)?;
            let loss3_pct_disp = loss3_pct.format_fixed_half_even(4)?;
            check_eq(
                "b1_3_loss_tph_disp",
                &loss3_disp,
                &d.expected_b1_3_loss_tph_disp,
            )?;
            check_eq(
                "b1_3_loss_pct_disp",
                &loss3_pct_disp,
                &d.expected_b1_3_loss_pct_disp,
            )?;

            let id6 = vec![0, 1, 2, 3, 4, 5];
            let order6 = WhitenSolveOrder::DecreasingDiameter {
                permutation_digest: compute_permutation_digest(&id6)?,
                external_to_solver: id6,
            };
            let w6_tri = solve_whiten_triangular(&d.b1_6_b, &d.b1_6_c, &d.b1_6_f, order6)?;
            let w6_dense = solve_whiten_dense(&d.b1_6_b, &d.b1_6_c, &d.b1_6_f)?;
            for (pt, pd) in w6_tri.product.iter().zip(w6_dense.iter()) {
                if !pt.within_rel_tol(pd, &rel_tol)? {
                    return Err(PlantRefusal::proof_failed(
                        "B1 6-class Whiten triangular vs dense exceeded 1e-12 rel",
                    ));
                }
            }
            check_eq("b1_6_p", &w6_tri.product, &d.expected_b1_6_p)?;
            let mut ovf6_sum = BigRat::zero();
            for v in &w6_tri.overflow_no_bypass {
                ovf6_sum = ovf6_sum.add(v)?;
            }
            let loss6 = w6_tri.total_product.sub(&ovf6_sum)?;
            let loss6_pct = loss6.div(&w6_tri.total_product)?.mul(&hundred)?;
            let loss6_disp = loss6.format_fixed_half_even(4)?;
            let loss6_pct_disp = loss6_pct.format_fixed_half_even(4)?;
            check_eq(
                "b1_6_loss_tph_disp",
                &loss6_disp,
                &d.expected_b1_6_loss_tph_disp,
            )?;
            check_eq(
                "b1_6_loss_pct_disp",
                &loss6_pct_disp,
                &d.expected_b1_6_loss_pct_disp,
            )?;

            // 100%-bypass edge (f = [0, 0, 200], Cf = 0 -> p == f).
            let w3_fine = solve_whiten_triangular(&d.b1_3_b, &d.b1_3_c, &d.b1_3_f_fine, order3)?;
            check_eq("b1_3_fine_p", &w3_fine.product, &d.expected_b1_3_fine_p)?;

            serde_json::json!({
                "b1_3_fine_p": w3_fine.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "b1_3_omitted_bypass_loss_display_pct": loss3_pct_disp,
                "b1_3_omitted_bypass_loss_display_tph": loss3_disp,
                "b1_3_p": w3_tri.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "b1_6_omitted_bypass_loss_display_pct": loss6_pct_disp,
                "b1_6_omitted_bypass_loss_display_tph": loss6_disp,
                "b1_6_p": w6_tri.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "case_id": fixture.case_id,
                "cut": cut,
                "early_shipped_overflow_ending": early_arr.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "late_shipped_overflow_ending": late_arr.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "w1_dry_a_usd_per_h": w1_da.to_canonical_json(),
                "w1_dry_b_usd_per_h": w1_db.to_canonical_json(),
                "w1_wet_a_usd_per_h": w1_wa.to_canonical_json(),
                "w1_wet_b_usd_per_h": w1_wb.to_canonical_json(),
                "w2_dry_b_usd_per_h": w2_db.to_canonical_json(),
                "w2_wet_a_usd_per_h": w2_wa.to_canonical_json(),
            })
        }
        PlantCaseData::KaAgg14Whiten(d) => {
            // 1. AscendingBackSubstitution
            let asc = solve_whiten_triangular(
                &d.b_ascending,
                &d.c_ascending,
                &d.f_ascending,
                WhitenSolveOrder::AscendingBackSubstitution,
            )?;
            // 2. DecreasingDiameter with explicit recorded permutation [1, 0] (fine->1, coarse->0)
            let perm = vec![1usize, 0usize];
            let dec = solve_whiten_triangular(
                &d.b_ascending,
                &d.c_ascending,
                &d.f_ascending,
                WhitenSolveOrder::DecreasingDiameter {
                    permutation_digest: compute_permutation_digest(&perm)?,
                    external_to_solver: perm,
                },
            )?;
            // 3. Independent dense oracle
            let dense_p = solve_whiten_dense(&d.b_ascending, &d.c_ascending, &d.f_ascending)?;
            // 4. Shuffled input class IDs mapped canonically back to ascending
            let shuf_b = vec![
                vec![d.b_ascending[1][1].clone(), d.b_ascending[1][0].clone()],
                vec![d.b_ascending[0][1].clone(), d.b_ascending[0][0].clone()],
            ];
            let shuf_c = vec![d.c_ascending[1].clone(), d.c_ascending[0].clone()];
            let shuf_f = vec![d.f_ascending[1].clone(), d.f_ascending[0].clone()];
            let shuf_perm = vec![0usize, 1usize]; // already [coarse, fine] -> solver [0, 1]
            let shuf_sol = solve_whiten_triangular(
                &shuf_b,
                &shuf_c,
                &shuf_f,
                WhitenSolveOrder::DecreasingDiameter {
                    permutation_digest: compute_permutation_digest(&shuf_perm)?,
                    external_to_solver: shuf_perm,
                },
            )?;
            let shuf_remapped_p = vec![shuf_sol.product[1].clone(), shuf_sol.product[0].clone()];

            check_eq("ka14_asc_vs_dec", &asc.product, &dec.product)?;
            check_eq("ka14_asc_vs_dense", &asc.product, &dense_p)?;
            check_eq("ka14_asc_vs_shuffled", &asc.product, &shuf_remapped_p)?;
            check_eq("ka14_x", &asc.x_breakage, &d.expected_x_ascending)?;
            check_eq("ka14_bypass", &asc.bypass, &d.expected_bypass_ascending)?;
            check_eq("ka14_bx", &asc.bx_discharge, &d.expected_bx_ascending)?;
            check_eq("ka14_p", &asc.product, &d.expected_p_ascending)?;
            check_eq(
                "ka14_total_p",
                &asc.total_product,
                &d.expected_total_product_tph,
            )?;
            check_eq(
                "ka14_bz_total",
                &asc.breakage_zone_total,
                &d.expected_breakage_zone_total_tph,
            )?;
            check_eq("ka14_load_ratio", &asc.load_ratio, &d.expected_load_ratio)?;

            // Wrong forward recurrence emits (50, 100/3) totaling 250/3 != 100.
            let (wf_p, wf_sum) =
                compute_whiten_wrong_forward_raw(&d.b_ascending, &d.c_ascending, &d.f_ascending)?;
            check_eq("ka14_wrong_fwd_p", &wf_p, &d.expected_wrong_forward_p)?;
            check_eq(
                "ka14_wrong_fwd_total",
                &wf_sum,
                &d.expected_wrong_forward_total_tph,
            )?;

            // C = 0 returns pure bypass p = f.
            let zero_c = vec![BigRat::zero(), BigRat::zero()];
            let pure_bypass = solve_whiten_triangular(
                &d.b_ascending,
                &zero_c,
                &d.f_ascending,
                WhitenSolveOrder::AscendingBackSubstitution,
            )?;
            check_eq("ka14_zero_c_p", &pure_bypass.product, &d.expected_zero_c_p)?;

            // Isolated trapped fine (C_fine = 1) with zero force -> zero throughput + diagnostic.
            let trapped_c = vec![BigRat::one(), d.c_ascending[1].clone()];
            let zero_f = vec![BigRat::zero(), BigRat::zero()];
            let unforced = solve_whiten_triangular(
                &d.b_ascending,
                &trapped_c,
                &zero_f,
                WhitenSolveOrder::AscendingBackSubstitution,
            )?;
            check_eq(
                "ka14_unforced_p",
                &unforced.product,
                &d.expected_unforced_trapped_p,
            )?;
            check_eq(
                "ka14_unforced_diag",
                &unforced.unforced_trapped,
                &d.expected_unforced_trapped_diagnostic,
            )?;

            serde_json::json!({
                "breakage_zone_total_tph": asc.breakage_zone_total.to_canonical_json(),
                "bx_ascending": asc.bx_discharge.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "bypass_ascending": asc.bypass.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "case_id": fixture.case_id,
                "cut": cut,
                "load_ratio": asc.load_ratio.to_canonical_json(),
                "p_ascending": asc.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
                "total_product_tph": asc.total_product.to_canonical_json(),
                "unforced_trapped_diagnostic": unforced.unforced_trapped,
                "unforced_trapped_p": unforced.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "wrong_forward_p": wf_p.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "wrong_forward_total_tph": wf_sum.to_canonical_json(),
                "x_ascending": asc.x_breakage.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
                "zero_c_p": pure_bypass.product.iter().map(BigRat::to_canonical_json).collect::<Vec<_>>(),
            })
        }
        PlantCaseData::ConservationPxAgg23(d) => {
            // 1. Drift account (100,000 * 0.009 kg = 900 kg) exceeds global bound.
            let mut drift_acc = NumericalConservationAccount::new(
                MassComponentId("dry_solids".to_string()),
                "plant/crushing/episode",
                "px-agg-23-drift",
                d.episode_bound_kg.clone(),
            )?;
            drift_acc.record_repeated_residual(&d.drift_per_event_kg, d.drift_event_count)?;
            check_eq(
                "attempted_drift_kg",
                &drift_acc.signed_residual_kg,
                &d.expected_attempted_drift_kg,
            )?;
            if drift_acc.check_global_closure().is_ok() {
                return Err(PlantRefusal::proof_failed(
                    "900 kg drift unexpectedly passed global closure",
                ));
            }

            // 2. Opposite-sign residuals (+500, -500) cannot cancel excursion budget.
            let mut opp_acc = NumericalConservationAccount::new(
                MassComponentId("dry_solids".to_string()),
                "plant/crushing/episode",
                "px-agg-23-opposite",
                d.episode_bound_kg.clone(),
            )?;
            opp_acc.record_residual(&d.opposite_sign_step_kg)?;
            opp_acc.record_residual(&d.opposite_sign_step_kg.neg())?;
            check_eq(
                "opposite_signed_residual_kg",
                &opp_acc.signed_residual_kg,
                &d.expected_opposite_signed_residual_kg,
            )?;
            check_eq(
                "opposite_abs_residual_sum_kg",
                &opp_acc.absolute_residual_sum_kg,
                &d.expected_opposite_abs_residual_sum_kg,
            )?;
            if opp_acc.check_global_closure().is_ok() {
                return Err(PlantRefusal::proof_failed(
                    "opposite-sign residuals unexpectedly passed global closure",
                ));
            }

            // 3. Exact CustodyMass conservation across subdivisions, merges, zero-net cycles,
            //    reordered independent transfers, and idempotent retries.
            let coarse = MassComponentId("coarse".to_string());
            let sand = MassComponentId("sand".to_string());
            let coarse_a = MassComponentId("coarse_a".to_string());
            let coarse_b = MassComponentId("coarse_b".to_string());
            let mut custody = CustodyMass {
                quantum_kg: d.custody_quantum_kg,
                dry_by_component: vec![
                    (coarse.clone(), d.initial_dry_coarse_quanta),
                    (sand.clone(), d.initial_dry_sand_quanta),
                ],
                water: d.initial_water_quanta,
            };
            custody.subdivide_component(
                &coarse,
                coarse_a.clone(),
                d.subdivide_coarse_a_quanta,
                coarse_b.clone(),
                d.subdivide_coarse_b_quanta,
            )?;
            let mut seen_tx = BTreeSet::new();
            // Two independent transfers, coarse_a -> sand and coarse_b -> sand, leave the same stock in either order.
            let in_order = |sources: [&MassComponentId; 2]| {
                let mut moved = custody.clone();
                for source in sources {
                    let once = &mut BTreeSet::new();
                    moved.transfer_idempotent(
                        &source.0,
                        once,
                        source,
                        sand.clone(),
                        d.cycle_transfer_quanta,
                    )?;
                }
                Ok::<_, PlantRefusal>(moved)
            };
            let moved = in_order([&coarse_a, &coarse_b])?;
            if moved != in_order([&coarse_b, &coarse_a])? {
                return Err(PlantRefusal::proof_failed(
                    "the order of two independent transfers changed the stock",
                ));
            }
            custody = moved;
            // Zero-net cycle with idempotent retry: coarse_a -> sand -> coarse_a
            custody.transfer_idempotent(
                "tx-1",
                &mut seen_tx,
                &coarse_a,
                sand.clone(),
                d.cycle_transfer_quanta,
            )?;
            custody.transfer_idempotent(
                "tx-1",
                &mut seen_tx,
                &coarse_a,
                sand.clone(),
                d.cycle_transfer_quanta,
            )?; // retry no-op
            custody.transfer_idempotent(
                "tx-2",
                &mut seen_tx,
                &sand,
                coarse_a.clone(),
                d.cycle_transfer_quanta,
            )?;
            custody.merge_components(&coarse_a, &coarse_b, coarse)?;
            let preserved_dry = custody.total_dry_quanta()?;
            check_eq(
                "preserved_total_dry_quanta",
                &preserved_dry,
                &d.expected_preserved_total_dry_quanta,
            )?;
            check_eq(
                "preserved_water_quanta",
                &custody.water,
                &d.expected_preserved_water_quanta,
            )?;

            // 4. Widening metrology uncertainty yields zero custody or cash gain.
            let met = evaluate_metrology_widening(
                &custody,
                d.unit_price_cents_per_kg,
                &d.base_metrology_sigma_kg,
                &d.widened_metrology_sigma_kg,
            )?;
            check_eq(
                "metrology_custody_delta_quanta",
                &met.custody_delta_quanta,
                &d.expected_metrology_custody_delta_quanta,
            )?;
            check_eq(
                "metrology_cash_delta_cents",
                &met.cash_delta_cents,
                &d.expected_metrology_cash_delta_cents,
            )?;

            serde_json::json!({
                "attempted_drift_kg": drift_acc.signed_residual_kg.to_canonical_json(),
                "case_id": fixture.case_id,
                "cut": cut,
                "metrology_cash_delta_cents": met.cash_delta_cents,
                "metrology_custody_delta_quanta": met.custody_delta_quanta,
                "opposite_abs_residual_sum_kg": opp_acc.absolute_residual_sum_kg.to_canonical_json(),
                "opposite_signed_residual_kg": opp_acc.signed_residual_kg.to_canonical_json(),
                "preserved_total_dry_quanta": preserved_dry.to_string(),
                "preserved_water_quanta": custody.water.to_string(),
                "step_id": fixture.step_id,
                "synthetic": fixture.synthetic,
            })
        }
        PlantCaseData::ReportedSlateE273(d) => {
            let mut e273_named_sum = BigRat::zero();
            let mut streams = Vec::with_capacity(d.named_output_labels.len() + 1);
            for (lbl, val) in d
                .named_output_labels
                .iter()
                .zip(d.named_output_dry_st.iter())
            {
                e273_named_sum = e273_named_sum.add(val)?;
                streams.push(SlateStream {
                    label: lbl.clone(),
                    dry_st: val.clone(),
                });
            }
            let gap = d.feed_dry_st.sub(&e273_named_sum)?;
            check_eq(
                "e273_named_dry_total_st",
                &e273_named_sum,
                &d.expected_e273_named_dry_total_st,
            )?;
            check_eq(
                "e273_unclosed_dry_gap_st",
                &gap,
                &d.expected_e273_unclosed_dry_gap_st,
            )?;

            // Stipulated closed dry + independent water balance control.
            streams.push(SlateStream {
                label: d.stipulated_named_dest_label.clone(),
                dry_st: d.stipulated_named_dest_dry_st.clone(),
            });
            let closed = evaluate_reported_slate(
                &d.feed_dry_st,
                &streams,
                &d.water_in_st,
                &[
                    d.water_out_product_moisture_st.clone(),
                    d.water_out_pond_and_recycle_st.clone(),
                ],
                true,
            )?;
            check_eq(
                "stipulated_dry_total_st",
                &closed.dry_total_st,
                &d.expected_stipulated_dry_total_st,
            )?;
            check_eq(
                "stipulated_water_total_st",
                &closed.water_total_st,
                &d.expected_stipulated_water_total_st,
            )?;
            check_eq(
                "stipulated_dry_closed",
                &closed.dry_closed,
                &d.expected_stipulated_dry_closed,
            )?;
            check_eq(
                "stipulated_water_closed",
                &closed.water_closed,
                &d.expected_stipulated_water_closed,
            )?;
            check_eq(
                "e273_diagnostic_only",
                &closed.diagnostic_only,
                &d.expected_e273_diagnostic_only,
            )?;

            serde_json::json!({
                "case_id": fixture.case_id,
                "cut": cut,
                "e273_diagnostic_only": closed.diagnostic_only,
                "e273_named_dry_total_st": e273_named_sum.to_canonical_json(),
                "e273_unclosed_dry_gap_st": gap.to_canonical_json(),
                "step_id": fixture.step_id,
                "stipulated_dry_closed": closed.dry_closed,
                "stipulated_dry_total_st": closed.dry_total_st.to_canonical_json(),
                "stipulated_water_closed": closed.water_closed,
                "stipulated_water_total_st": closed.water_total_st.to_canonical_json(),
                "synthetic": fixture.synthetic,
            })
        }
    };

    let jcs = to_jcs_bytes(&payload_value, VERIFY_BUDGET)
        .map_err(|e| PlantRefusal::proof_failed(format!("JCS encode error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| PlantRefusal::proof_failed(format!("UTF-8 JCS error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(PlantCaseResult {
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

pub fn find_negative_control<'a>(
    roster: &'a [PlantFixture],
    control_id: &str,
) -> Result<(&'a PlantFixture, &'a NegativeControlSpec), PlantRefusal> {
    for fix in roster {
        for nc in &fix.negative_controls {
            if nc.control_id == control_id {
                return Ok((fix, nc));
            }
        }
    }
    Err(PlantRefusal::proof_failed(format!(
        "unknown GATE-PLANT-01 negative control `{control_id}`"
    )))
}

/// Run one registered negative control by mutating the real fixture input, invoking the real
/// domain evaluator, and verifying its computed refusal code and exit code match the fixture.
pub fn run_negative_control(
    roster: &[PlantFixture],
    control_id: &str,
    cut: &str,
) -> Result<PlantNegativeControlResult, PlantRefusal> {
    let (fixture, nc) = find_negative_control(roster, control_id)?;

    let actual_err: PlantRefusal = match (&fixture.data, nc.mutation.as_str()) {
        (PlantCaseData::CampaignLp(lp), "certify_from_cents_rounded_objective") => {
            certify_campaign_lp_sensitivities(
                &lp.problem,
                &lp.sensitivity_delta_native,
                SensitivityObjectiveSource::MoneyCentsQuantized,
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "certify_from_cents_rounded_objective unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::CampaignLp(lp), "infeasible_negative_hours") => {
            let mut bad = lp.problem.clone();
            bad.hours_limit = BigRat::from_int(-1);
            solve_campaign_lp(&bad).err().ok_or_else(|| {
                PlantRefusal::proof_failed("infeasible_negative_hours unexpectedly succeeded")
            })?
        }
        (PlantCaseData::RefutersB2B1(d), "two_world_rank_reversal_on_logged_cells") => {
            let hundred = BigRat::from_int(100);
            let w1_da = evaluate_regime_slate_usd_per_h(
                &d.w1_dry_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_db = evaluate_regime_slate_usd_per_h(
                &d.w1_dry_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_wa = evaluate_regime_slate_usd_per_h(
                &d.w1_wet_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w1_wb = evaluate_regime_slate_usd_per_h(
                &d.w1_wet_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_da = evaluate_regime_slate_usd_per_h(
                &d.w2_dry_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_db = evaluate_regime_slate_usd_per_h(
                &d.w2_dry_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_wa = evaluate_regime_slate_usd_per_h(
                &d.w2_wet_a,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            let w2_wb = evaluate_regime_slate_usd_per_h(
                &d.w2_wet_b,
                &d.prem_price,
                &d.sand_price,
                &hundred,
            )?;
            check_two_world_identifiability(
                &RegimeWorldValues {
                    dry_a: w1_da,
                    dry_b: w1_db,
                    wet_a: w1_wa,
                    wet_b: w1_wb,
                },
                &RegimeWorldValues {
                    dry_a: w2_da,
                    dry_b: w2_db,
                    wet_a: w2_wa,
                    wet_b: w2_wb,
                },
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "two_world_rank_reversal_on_logged_cells unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::RefutersB2B1(d), "rank1_underidentified_split_and_circulating_load") => {
            check_rank1_split_identifiability(
                &d.rank1_feed_in,
                &d.rank1_product_out,
                &d.rank1_split_a,
                &d.rank1_split_b,
                &d.rank1_circ_a,
                &d.rank1_circ_b,
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "rank1_underidentified_split_and_circulating_load unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::RefutersB2B1(d), "b1_whiten_trapped_oversize_class") => {
            let b_trap = vec![
                vec![BigRat::one(), BigRat::zero(), BigRat::zero()],
                vec![BigRat::zero(), BigRat::from_frac(1, 5)?, BigRat::zero()],
                vec![BigRat::zero(), BigRat::from_frac(4, 5)?, BigRat::one()],
            ];
            let id3 = vec![0, 1, 2];
            let order3 = WhitenSolveOrder::DecreasingDiameter {
                permutation_digest: compute_permutation_digest(&id3)?,
                external_to_solver: id3,
            };
            solve_whiten_triangular(&b_trap, &d.b1_3_c, &d.b1_3_f, order3)
                .err()
                .ok_or_else(|| {
                    PlantRefusal::proof_failed(
                        "b1_whiten_trapped_oversize_class unexpectedly succeeded",
                    )
                })?
        }
        (PlantCaseData::KaAgg14Whiten(d), "whiten_wrong_forward_recurrence") => {
            evaluate_whiten_wrong_forward(&d.b_ascending, &d.c_ascending, &d.f_ascending)
                .err()
                .ok_or_else(|| {
                    PlantRefusal::proof_failed(
                        "whiten_wrong_forward_recurrence unexpectedly succeeded",
                    )
                })?
        }
        (PlantCaseData::KaAgg14Whiten(d), "whiten_forced_trapped_fine_class") => {
            let c_trap = vec![BigRat::one(), d.c_ascending[1].clone()];
            solve_whiten_triangular(
                &d.b_ascending,
                &c_trap,
                &d.f_ascending,
                WhitenSolveOrder::AscendingBackSubstitution,
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "whiten_forced_trapped_fine_class unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::ConservationPxAgg23(d), "cumulative_sub_allowance_drift_900kg") => {
            let mut acc = NumericalConservationAccount::new(
                MassComponentId("dry_solids".to_string()),
                "plant/crushing/episode",
                "px-agg-23-drift-neg",
                d.episode_bound_kg.clone(),
            )?;
            acc.record_repeated_residual(&d.drift_per_event_kg, d.drift_event_count)?;
            acc.check_global_closure().err().ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "cumulative_sub_allowance_drift_900kg unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::ConservationPxAgg23(d), "opposite_sign_residuals_cannot_cancel_budget") => {
            let mut acc = NumericalConservationAccount::new(
                MassComponentId("dry_solids".to_string()),
                "plant/crushing/episode",
                "px-agg-23-opposite-neg",
                d.episode_bound_kg.clone(),
            )?;
            acc.record_residual(&d.opposite_sign_step_kg)?;
            acc.record_residual(&d.opposite_sign_step_kg.neg())?;
            acc.check_global_closure().err().ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "opposite_sign_residuals_cannot_cancel_budget unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::ReportedSlateE273(d), "admit_e273_moisture_loss_bucket_as_dry") => {
            let mut streams = Vec::with_capacity(d.named_output_labels.len() + 1);
            for (lbl, val) in d
                .named_output_labels
                .iter()
                .zip(d.named_output_dry_st.iter())
            {
                streams.push(SlateStream {
                    label: lbl.clone(),
                    dry_st: val.clone(),
                });
            }
            streams.push(SlateStream {
                label: d.ambiguous_bucket_label.clone(),
                dry_st: d.ambiguous_bucket_st.clone(),
            });
            evaluate_reported_slate(
                &d.feed_dry_st,
                &streams,
                &d.water_in_st,
                &[
                    d.water_out_product_moisture_st.clone(),
                    d.water_out_pond_and_recycle_st.clone(),
                ],
                true,
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "admit_e273_moisture_loss_bucket_as_dry unexpectedly succeeded",
                )
            })?
        }
        (PlantCaseData::ReportedSlateE273(d), "unclosed_independent_water_balance") => {
            let mut streams = Vec::with_capacity(d.named_output_labels.len() + 1);
            for (lbl, val) in d
                .named_output_labels
                .iter()
                .zip(d.named_output_dry_st.iter())
            {
                streams.push(SlateStream {
                    label: lbl.clone(),
                    dry_st: val.clone(),
                });
            }
            streams.push(SlateStream {
                label: d.stipulated_named_dest_label.clone(),
                dry_st: d.stipulated_named_dest_dry_st.clone(),
            });
            evaluate_reported_slate(
                &d.feed_dry_st,
                &streams,
                &d.water_in_st,
                std::slice::from_ref(&d.water_out_product_moisture_st),
                true,
            )
            .err()
            .ok_or_else(|| {
                PlantRefusal::proof_failed(
                    "unclosed_independent_water_balance unexpectedly succeeded",
                )
            })?
        }
        (_, other) => {
            return Err(PlantRefusal::proof_failed(format!(
                "unsupported negative control mutation `{other}` on case `{}`",
                fixture.case_id
            )));
        }
    };

    if actual_err.code != nc.expected_refusal_code || actual_err.exit_code != nc.expected_exit_code
    {
        return Err(PlantRefusal::proof_failed(format!(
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
        .map_err(|e| PlantRefusal::proof_failed(format!("JCS encode error: {e}")))?;
    let canonical_payload = String::from_utf8(jcs.clone())
        .map_err(|e| PlantRefusal::proof_failed(format!("UTF-8 JCS error: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);

    Ok(PlantNegativeControlResult {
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

/// Pinned inputs for `GATE-PLANT-01` M0 (10 frozen TOML fixtures).
pub fn gate_plant_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_PLANT_01_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Canonical digest over the 11 registered negative control IDs bound into
/// `OperatingCharacteristic::Deterministic.mutated_controls`.
pub fn gate_plant_01_mutated_controls_digest() -> WireDigest {
    let jcs = to_jcs_bytes(&GATE_PLANT_01_NEGATIVE_CONTROL_IDS, VERIFY_BUDGET)
        .expect("static negative control roster JCS encoding never fails");
    blake3_wire_digest(&jcs)
}

/// Read-only deterministic rerun of `RegisteredEntryPoint::BuiltinGatePlant01V1`.
///
/// Consumes only `inputs` and trust-root-validated typed `argv` (`--mode deterministic --cut <cut>`).
/// Verifies all 10 pinned fixture digests, replays all 10 cases and 11 negative controls from
/// scratch, and returns 21 canonical `OutputDigest`s.
pub fn rerun_gate_plant_01_v1(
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

    require_pinned_inputs(inputs, gate_plant_01_pinned_inputs())?;
    let roster = load_pinned_roster().map_err(|err| VerifyFailure::RerunExecutionFailed {
        detail: err.to_string(),
    })?;

    let mut outputs =
        Vec::with_capacity(GATE_PLANT_01_STEP_IDS.len() + GATE_PLANT_01_NEGATIVE_CONTROL_IDS.len());
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|err| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {err}", fix.step_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &control_id in &GATE_PLANT_01_NEGATIVE_CONTROL_IDS {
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
