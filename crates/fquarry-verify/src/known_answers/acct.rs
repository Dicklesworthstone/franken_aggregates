//! GATE-ACCT-01 M0 known-answer battery (`KAT-AGG-01..15` and `KAT-AGG-18`, 16/16).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier battery (WP-10 / BD-021.01 / `fq-0c6`,
//! plan §25.8, §25.4, §17.4). Keeps `fquarry-verify`'s TCB boundary free of `fquarry-core` and
//! external TOML parsers (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Policy types defined here (`SeveranceTrigger`, `EstimateDisposition`, `EstimateRevisionRecord`,
//! `AttributionDisposition`, `SurveyPostingBasis`, `FreightLegClass`, `TaxPropertyId`,
//! `CustomerProjectId`) are verifier-local mirrors for fixture inputs/outputs only; they are
//! never production domain types (§25.4 DESIGN type owners).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::gcd_u128;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::{blake3_wire_digest, tally};

/// Canonical gate identifier for M0 accounting known answers (§25.8, §45.3).
pub const GATE_ACCT_01_ID: &str = "GATE-ACCT-01";
/// Canonical step-roster identifier for `GATE-ACCT-01`.
pub const GATE_ACCT_01_ROSTER_ID: &str = "gate-acct-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-ACCT-01`.
pub const GATE_ACCT_01_CUT: &str = "m0-gate-acct-01-cut-001";
/// Fixture schema version string.
pub const KAT_FIXTURE_SCHEMA_V1: &str = "fquarry.kat_agg.fixture.v1";

/// App. I.3 refusal constants (used until BD-007 lands `registries/refusals.toml`).
pub const FQUARRY_REF_102: &str = "FQUARRY-REF-102";
pub const FQUARRY_REF_102_EXIT: u8 = 3;
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_438: &str = "FQUARRY-REF-438";
pub const FQUARRY_REF_438_EXIT: u8 = 4;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_853: &str = "FQUARRY-REF-853";
pub const FQUARRY_REF_853_EXIT: u8 = 3;

/// Exact 16-case stage roster in required order (16/16; KAT-AGG-16/17/19 belong to other gates).
pub const GATE_ACCT_01_STEP_IDS: [&str; 16] = [
    "kat-agg-01",
    "kat-agg-02",
    "kat-agg-03",
    "kat-agg-04",
    "kat-agg-05",
    "kat-agg-06",
    "kat-agg-07",
    "kat-agg-08",
    "kat-agg-09",
    "kat-agg-10",
    "kat-agg-11",
    "kat-agg-12",
    "kat-agg-13",
    "kat-agg-14",
    "kat-agg-15",
    "kat-agg-18",
];

/// Exact 16 case IDs in required order.
pub const GATE_ACCT_01_CASE_IDS: [&str; 16] = [
    "KAT-AGG-01",
    "KAT-AGG-02",
    "KAT-AGG-03",
    "KAT-AGG-04",
    "KAT-AGG-05",
    "KAT-AGG-06",
    "KAT-AGG-07",
    "KAT-AGG-08",
    "KAT-AGG-09",
    "KAT-AGG-10",
    "KAT-AGG-11",
    "KAT-AGG-12",
    "KAT-AGG-13",
    "KAT-AGG-14",
    "KAT-AGG-15",
    "KAT-AGG-18",
];

/// Registered negative/mutated controls in canonical order (`fq-0c6` AC & E2E roster).
pub const GATE_ACCT_01_NEGATIVE_CONTROLS: [&str; 11] = [
    "kat-agg-01-unfloored",
    "kat-agg-01-tx-half-even",
    "kat-agg-04-plug",
    "kat-agg-05-duplicate-phase",
    "kat-agg-07-lithology-only",
    "kat-agg-08-posted-drift",
    "kat-agg-08-flat-charge",
    "kat-agg-14-226.800",
    "kat-agg-15-unknown-imposition",
    "missing-basis",
    "zero-denominator",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateAcct01V1`.
pub const PINNED_GATE_ACCT_01_FIXTURES: [(&str, &str); 16] = [
    (
        "kat-agg-01",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-01.toml"),
    ),
    (
        "kat-agg-02",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-02.toml"),
    ),
    (
        "kat-agg-03",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-03.toml"),
    ),
    (
        "kat-agg-04",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-04.toml"),
    ),
    (
        "kat-agg-05",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-05.toml"),
    ),
    (
        "kat-agg-06",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-06.toml"),
    ),
    (
        "kat-agg-07",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-07.toml"),
    ),
    (
        "kat-agg-08",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-08.toml"),
    ),
    (
        "kat-agg-09",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-09.toml"),
    ),
    (
        "kat-agg-10",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-10.toml"),
    ),
    (
        "kat-agg-11",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-11.toml"),
    ),
    (
        "kat-agg-12",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-12.toml"),
    ),
    (
        "kat-agg-13",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-13.toml"),
    ),
    (
        "kat-agg-14",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-14.toml"),
    ),
    (
        "kat-agg-15",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-15.toml"),
    ),
    (
        "kat-agg-18",
        include_str!("../../fixtures/known_answers/gate-acct-01/kat-agg-18.toml"),
    ),
];

/// Typed battery refusal carrying its App. I.3 refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcctRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl AcctRefusal {
    pub fn unit_or_axis(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_102.to_string(),
            exit_code: FQUARRY_REF_102_EXIT,
            detail: detail.into(),
        }
    }

    pub fn money_or_ratio(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_104.to_string(),
            exit_code: FQUARRY_REF_104_EXIT,
            detail: detail.into(),
        }
    }

    pub fn incomplete_basis(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_438.to_string(),
            exit_code: FQUARRY_REF_438_EXIT,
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

    pub fn unsupported_survey_posting(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_853.to_string(),
            exit_code: FQUARRY_REF_853_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for AcctRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for AcctRefusal {}

// ============================================================================
// 1. Exact rational arithmetic (i128/u128 ExactRatio + std-only BigRat)
// ============================================================================

/// Canonical verifier-side exact ratio (`den > 0`, `gcd(|num|, den) == 1`, zero is `0/1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExactRatio {
    num: i128,
    den: u128,
}

impl ExactRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, AcctRefusal> {
        if den == 0 {
            return Err(AcctRefusal::money_or_ratio(
                "zero denominator in ExactRatio",
            ));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let g = gcd_u128(num.unsigned_abs(), den);
        let mag = num.unsigned_abs() / g;
        let red_den = den / g;
        let red_num = signed_magnitude(mag, num < 0)?;
        Ok(Self {
            num: red_num,
            den: red_den,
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

    pub fn canonical_pair(self) -> (String, String) {
        (self.num.to_string(), self.den.to_string())
    }

    pub fn checked_neg(self) -> Result<Self, AcctRefusal> {
        let neg = self
            .num
            .checked_neg()
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow negating ExactRatio"))?;
        Self::new(neg, self.den)
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, AcctRefusal> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, AcctRefusal> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, AcctRefusal> {
        let common = gcd_u128(self.den, rhs.den);
        let left_scale = rhs.den / common;
        let right_scale = self.den / common;
        let left = self
            .num
            .unsigned_abs()
            .checked_mul(left_scale)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let right = rhs
            .num
            .unsigned_abs()
            .checked_mul(right_scale)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let left_neg = self.num < 0;
        let right_neg = (rhs.num < 0) ^ subtract;
        let (mag, neg) = if left_neg == right_neg {
            (
                left.checked_add(right)
                    .ok_or_else(|| AcctRefusal::money_or_ratio("overflow summing ExactRatio"))?,
                left_neg,
            )
        } else if left >= right {
            (left - right, left_neg)
        } else {
            (right - left, right_neg)
        };
        if mag == 0 {
            return Ok(Self::from_int(0));
        }
        let reduce = gcd_u128(mag, common);
        let den = right_scale
            .checked_mul(rhs.den / reduce)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow forming ExactRatio den"))?;
        let num = signed_magnitude(mag / reduce, neg)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, AcctRefusal> {
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, rhs.den);
        let g2 = gcd_u128(right, self.den);
        let mag = (left / g1)
            .checked_mul(right / g2)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow multiplying ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow multiplying ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, AcctRefusal> {
        if rhs.num == 0 {
            return Err(AcctRefusal::money_or_ratio(
                "division by zero in ExactRatio",
            ));
        }
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, right);
        let g2 = gcd_u128(rhs.den, self.den);
        let mag = (left / g1)
            .checked_mul(rhs.den / g2)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow dividing ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(right / g1)
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow dividing ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }
}

impl Ord for ExactRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        let left_neg = self.num < 0;
        let right_neg = other.num < 0;
        if left_neg != right_neg {
            return right_neg.cmp(&left_neg);
        }
        let ord = compare_unsigned_ratios(
            self.num.unsigned_abs(),
            self.den,
            other.num.unsigned_abs(),
            other.den,
        );
        if left_neg { ord.reverse() } else { ord }
    }
}

impl PartialOrd for ExactRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ExactRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

fn signed_magnitude(mag: u128, negative: bool) -> Result<i128, AcctRefusal> {
    if negative && mag == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let v = i128::try_from(mag)
        .map_err(|_| AcctRefusal::money_or_ratio("magnitude exceeds i128 range"))?;
    Ok(if negative { -v } else { v })
}

fn compare_unsigned_ratios(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let q = (a / b).cmp(&(c / d));
        let (ra, rc) = (a % b, c % d);
        let res = if q != Ordering::Equal {
            q
        } else if ra == 0 || rc == 0 {
            ra.cmp(&rc)
        } else {
            (a, b, c, d) = (b, ra, d, rc);
            reverse = !reverse;
            continue;
        };
        return if reverse { res.reverse() } else { res };
    }
}

/// Declared rounding rules admitted by GATE-ACCT-01 (§25.8, ADR-CORE-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundingRule {
    /// Default posting-boundary rule: round half to even (`ADR-CORE-02/half-even`).
    HalfEven,
    /// Texas Comptroller authority rule: round exact half away from zero (`KAT-AGG-01-TX/half-up`).
    TexasHalfUp,
}

impl RoundingRule {
    pub const fn id(self) -> &'static str {
        match self {
            Self::HalfEven => "ADR-CORE-02/half-even",
            Self::TexasHalfUp => "KAT-AGG-01-TX/half-up",
        }
    }

    pub fn from_id(id: &str) -> Result<Self, AcctRefusal> {
        match id {
            "ADR-CORE-02/half-even" => Ok(Self::HalfEven),
            "KAT-AGG-01-TX/half-up" => Ok(Self::TexasHalfUp),
            other => Err(AcctRefusal::money_or_ratio(format!(
                "unregistered rounding rule `{other}`; expected `ADR-CORE-02/half-even` or `KAT-AGG-01-TX/half-up`"
            ))),
        }
    }

    pub fn round_ratio_to_int(self, value: ExactRatio) -> Result<i128, AcctRefusal> {
        let mag = value.num.unsigned_abs();
        let whole = mag / value.den;
        let rem = mag % value.den;
        let cmp_half = rem.cmp(&(value.den - rem));
        let inc = cmp_half == Ordering::Greater
            || (cmp_half == Ordering::Equal && (self == Self::TexasHalfUp || whole % 2 == 1));
        let rounded = whole
            .checked_add(u128::from(inc))
            .ok_or_else(|| AcctRefusal::money_or_ratio("overflow rounding ExactRatio"))?;
        signed_magnitude(rounded, value.num < 0)
    }
}

/// Round an exact USD major-unit rational to i128 cents under `rule`.
pub fn round_usd_to_cents(exact_usd: ExactRatio, rule: RoundingRule) -> Result<i128, AcctRefusal> {
    let scaled = exact_usd.checked_mul(ExactRatio::from_int(100))?;
    rule.round_ratio_to_int(scaled)
}

/// Round an exact minor-unit (cent) rational to i128 cents under `rule`.
pub fn round_exact_cents(exact_cents: ExactRatio, rule: RoundingRule) -> Result<i128, AcctRefusal> {
    rule.round_ratio_to_int(exact_cents)
}

// ============================================================================
// 1b. Pure-std arbitrary-precision BigUint / BigRat (for ARO powers & isqrt)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    fn one() -> Self {
        Self { limbs: vec![1] }
    }

    fn from_u128(mut v: u128) -> Self {
        let mut limbs = Vec::new();
        while v > 0 {
            limbs.push(v as u32);
            v >>= 32;
        }
        Self { limbs }
    }

    fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|w| (w & 1) == 1)
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    fn cmp_val(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => {
                for i in (0..self.limbs.len()).rev() {
                    let c = self.limbs[i].cmp(&other.limbs[i]);
                    if c != Ordering::Equal {
                        return c;
                    }
                }
                Ordering::Equal
            }
            ord => ord,
        }
    }

    fn add(&self, other: &Self) -> Self {
        let n = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let a = u64::from(*self.limbs.get(i).unwrap_or(&0));
            let b = u64::from(*other.limbs.get(i).unwrap_or(&0));
            let s = a + b + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        let mut r = Self { limbs: out };
        r.trim();
        r
    }

    fn sub_ge(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb) in self.limbs.iter().enumerate() {
            let a = i64::from(limb);
            let b = i64::from(*other.limbs.get(i).unwrap_or(&0));
            let mut d = a - b - borrow;
            if d < 0 {
                d += 1i64 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
        }
        let mut r = Self { limbs: out };
        r.trim();
        r
    }

    fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let prod = u64::from(a) * u64::from(b) + u64::from(out[i + j]) + carry;
                out[i + j] = prod as u32;
                carry = prod >> 32;
            }
            if carry > 0 {
                out[i + other.limbs.len()] = carry as u32;
            }
        }
        let mut r = Self { limbs: out };
        r.trim();
        r
    }

    fn pow(&self, mut exp: u32) -> Self {
        let mut base = self.clone();
        let mut acc = Self::one();
        while exp > 0 {
            if (exp & 1) == 1 {
                acc = acc.mul(&base);
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(&base);
            }
        }
        acc
    }

    fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }

    fn get_bit(&self, bit: usize) -> bool {
        let limb = bit / 32;
        let offset = bit % 32;
        self.limbs
            .get(limb)
            .is_some_and(|&w| ((w >> offset) & 1) == 1)
    }

    fn set_bit(&mut self, bit: usize) {
        let limb = bit / 32;
        let offset = bit % 32;
        if limb >= self.limbs.len() {
            self.limbs.resize(limb + 1, 0);
        }
        self.limbs[limb] |= 1u32 << offset;
    }

    fn shl1(&mut self) {
        let mut carry = 0u32;
        for w in &mut self.limbs {
            let next = *w >> 31;
            *w = (*w << 1) | carry;
            carry = next;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    fn div_rem(&self, divisor: &Self) -> (Self, Self) {
        if self.cmp_val(divisor) == Ordering::Less {
            return (Self::zero(), self.clone());
        }
        let mut q = Self::zero();
        let mut r = Self::zero();
        for bit in (0..self.bit_len()).rev() {
            r.shl1();
            if self.get_bit(bit) {
                r.set_bit(0);
            }
            if r.cmp_val(divisor) != Ordering::Less {
                r = r.sub_ge(divisor);
                q.set_bit(bit);
            }
        }
        q.trim();
        r.trim();
        (q, r)
    }

    fn to_u128(&self) -> Result<u128, AcctRefusal> {
        if self.limbs.len() > 4 {
            return Err(AcctRefusal::money_or_ratio(
                "BigUint result exceeds u128 range",
            ));
        }
        let mut acc = 0u128;
        for (i, &w) in self.limbs.iter().enumerate() {
            acc |= u128::from(w) << (i * 32);
        }
        Ok(acc)
    }

    fn isqrt(&self) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let half_bits = self.bit_len().div_ceil(2);
        let mut x = Self::zero();
        x.set_bit(half_bits);
        let two = Self::from_u128(2);
        loop {
            let (q, _) = self.div_rem(&x);
            let next = x.add(&q).div_rem(&two).0;
            if next.cmp_val(&x) != Ordering::Less {
                return x;
            }
            x = next;
        }
    }
}

/// Round exact positive BigUint fraction `num / den` to i128 under `rule`.
fn round_big_fraction(
    num: &BigUint,
    den: &BigUint,
    negative: bool,
    rule: RoundingRule,
) -> Result<i128, AcctRefusal> {
    if den.is_zero() {
        return Err(AcctRefusal::money_or_ratio(
            "zero denominator in exact BigRat rounding",
        ));
    }
    let (mut whole, rem) = num.div_rem(den);
    let two_rem = rem.add(&rem);
    let cmp_half = two_rem.cmp_val(den);
    let inc = cmp_half == Ordering::Greater
        || (cmp_half == Ordering::Equal && (rule == RoundingRule::TexasHalfUp || whole.is_odd()));
    if inc {
        whole = whole.add(&BigUint::one());
    }
    let mag = whole.to_u128()?;
    signed_magnitude(mag, negative)
}

/// Round `sign * sqrt(num / den)` to `dp` decimal places using exact integer arithmetic (zero float).
pub fn round_sqrt_ratio_dp(
    num: u128,
    den: u128,
    negative: bool,
    dp: u32,
) -> Result<String, AcctRefusal> {
    if den == 0 {
        return Err(AcctRefusal::money_or_ratio(
            "zero denominator in exact sqrt",
        ));
    }
    let scale = BigUint::from_u128(10).pow(dp);
    let scale2 = scale.mul(&scale);
    let num_scaled = BigUint::from_u128(num).mul(&scale2);
    let den_big = BigUint::from_u128(den);
    let (floor_sq, _) = num_scaled.div_rem(&den_big);
    let mut k = floor_sq.isqrt();
    // Compare num_scaled / den against (k + 1/2)^2 = (2k + 1)^2 / 4:
    // lhs = 4 * num_scaled vs rhs = den * (2k + 1)^2
    let two_k_plus_1 = k.add(&k).add(&BigUint::one());
    let rhs = den_big.mul(&two_k_plus_1.mul(&two_k_plus_1));
    let lhs = num_scaled.mul(&BigUint::from_u128(4));
    match lhs.cmp_val(&rhs) {
        Ordering::Greater => k = k.add(&BigUint::one()),
        Ordering::Equal => {
            if k.is_odd() {
                k = k.add(&BigUint::one());
            }
        }
        Ordering::Less => {}
    }
    let digits = k.to_u128()?;
    let pow10 = 10u128.pow(dp);
    let int_part = digits / pow10;
    let frac_part = digits % pow10;
    let sign = if negative && digits > 0 { "-" } else { "" };
    if dp == 0 {
        Ok(format!("{sign}{int_part}"))
    } else {
        Ok(format!(
            "{sign}{int_part}.{frac_part:0width$}",
            width = dp as usize
        ))
    }
}

// ============================================================================
// 2. Verifier-local policy mirrors (§25.4 & §17.4 — NOT production types)
// ============================================================================

/// Verifier-local mirror of §25.4 `SeveranceTrigger` (production owner: BD-042.01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeveranceTrigger {
    AtExtraction,
    AtTransportFromSite,
    AtSale,
    FirstOfTransportOrSale,
    FirstOfStockpileSaleRemovalOrUse,
}

/// Verifier-local mirror of §25.4 `EstimateDisposition` (production owner: BD-046.03).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstimateDisposition {
    EstimatedBalanceRevision,
    IdentifiedPhysicalLoss,
    ValuationChange,
    UnresolvedMonitor,
}

impl EstimateDisposition {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EstimatedBalanceRevision => "EstimatedBalanceRevision",
            Self::IdentifiedPhysicalLoss => "IdentifiedPhysicalLoss",
            Self::ValuationChange => "ValuationChange",
            Self::UnresolvedMonitor => "UnresolvedMonitor",
        }
    }
}

/// Verifier-local mirror of §25.4 `EstimateRevisionRecord` (production owner: BD-046.03).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstimateRevisionRecord {
    pub estimate_id: String,
    pub attribution_ref: String,
    pub prior_method: String,
    pub new_method: String,
    pub evidence_sources: Vec<String>,
    pub uncertainty_support: String,
    pub materiality: String,
    pub controller_approval: String,
    pub affected_period: String,
    pub disposition: EstimateDisposition,
}

impl EstimateRevisionRecord {
    /// The basis that this record gives a posting. It gives none without its approval, its prior and new method, its
    /// attribution or the raw observations (§25.8, KAT-AGG-18 requirement b).
    pub fn posting_basis(&self) -> Result<SurveyPostingBasis, AcctRefusal> {
        let named = [
            &self.estimate_id,
            &self.attribution_ref,
            &self.prior_method,
            &self.new_method,
            &self.controller_approval,
        ];
        let mut stated = named.into_iter().chain(&self.evidence_sources);
        if self.disposition != EstimateDisposition::EstimatedBalanceRevision
            || self.evidence_sources.is_empty()
            || stated.any(|text| text.trim().is_empty())
        {
            return Err(AcctRefusal::unsupported_survey_posting(format!(
                "estimate revision `{}` lacks its approval, a method, its attribution or its raw observations (G-ACCT-1)",
                self.estimate_id
            )));
        }
        Ok(SurveyPostingBasis::ControllerApprovedEstimateRevision(
            self.estimate_id.clone(),
        ))
    }
}

/// Verifier-local mirror of §17.4 `AttributionDisposition` (production owner: M1 `fquarry-tally`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttributionDisposition {
    Unresolved,
    AnomalyUnattributed,
    Supported(String),
}

impl AttributionDisposition {
    pub const fn tag(&self) -> &'static str {
        match self {
            Self::Unresolved => "Unresolved",
            Self::AnomalyUnattributed => "AnomalyUnattributed",
            Self::Supported(_) => "Supported",
        }
    }
}

/// Verifier-local mirror of §17.4 `SurveyPostingBasis` (production owner: M1 `fquarry-tally`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurveyPostingBasis {
    SupportedCorrection(String),
    ControllerApprovedEstimateRevision(String),
}

/// Verifier-local mirror of §25.4 `FreightLegClass` (ADJ-X7-9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FreightLegClass {
    ThirdPartyCarrierSeparatelyStated,
    OwnFleet,
    IncludedDelivered,
}

/// Verifier-local mirror of §25.4 `TaxPropertyId` (ADJ-X7-9).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaxPropertyId(pub String);

/// Verifier-local mirror of §25.4 `CustomerProjectId` (ADJ-X7-9).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CustomerProjectId(pub String);

// ============================================================================
// 3. Strict std-only TOML fixture parser & loader
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TomlValue {
    Str(String),
    Int(i128),
    Bool(bool),
    Array(Vec<TomlValue>),
    Table(BTreeMap<String, TomlValue>),
}

impl TomlValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_int(&self) -> Option<i128> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[TomlValue]> {
        match self {
            Self::Array(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn as_table(&self) -> Option<&BTreeMap<String, TomlValue>> {
        match self {
            Self::Table(m) => Some(m),
            _ => None,
        }
    }
}

/// Parse a strict subset of TOML 1.0 (tables, array-of-tables, multiline strings, arrays, inline tables).
pub fn parse_strict_toml(src: &str) -> Result<BTreeMap<String, TomlValue>, AcctRefusal> {
    let mut root: BTreeMap<String, TomlValue> = BTreeMap::new();
    let mut current_path: Vec<(String, bool)> = Vec::new(); // (segment, is_array_table)
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let raw_line = lines[i];
        let trimmed = strip_toml_comment(raw_line).trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if trimmed.starts_with("[[") && trimmed.ends_with("]]") {
            let header = trimmed[2..trimmed.len() - 2].trim();
            let segs: Vec<&str> = header.split('.').map(str::trim).collect();
            if segs.is_empty() || segs.iter().any(|s| s.is_empty()) {
                return Err(AcctRefusal::proof_failed(format!(
                    "invalid TOML array-of-tables header at line {}",
                    i + 1
                )));
            }
            ensure_array_table(&mut root, &segs, i + 1)?;
            current_path = segs
                .iter()
                .enumerate()
                .map(|(idx, s)| ((*s).to_string(), idx + 1 == segs.len()))
                .collect();
            i += 1;
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let header = trimmed[1..trimmed.len() - 1].trim();
            let segs: Vec<&str> = header.split('.').map(str::trim).collect();
            if segs.is_empty() || segs.iter().any(|s| s.is_empty()) {
                return Err(AcctRefusal::proof_failed(format!(
                    "invalid TOML table header at line {}",
                    i + 1
                )));
            }
            ensure_table(&mut root, &segs, i + 1)?;
            current_path = segs.iter().map(|s| ((*s).to_string(), false)).collect();
            i += 1;
            continue;
        }
        let Some((raw_key, raw_val_start)) = raw_line.split_once('=') else {
            return Err(AcctRefusal::proof_failed(format!(
                "expected key = value at TOML line {}",
                i + 1
            )));
        };
        let key = raw_key.trim();
        if key.is_empty() {
            return Err(AcctRefusal::proof_failed(format!(
                "empty TOML key at line {}",
                i + 1
            )));
        }
        let val_head = raw_val_start.trim_start();
        let (value, next_i) = parse_toml_value(val_head, &lines, i)?;
        let target = resolve_current_table_mut(&mut root, &current_path)?;
        if target.contains_key(key) {
            return Err(AcctRefusal::proof_failed(format!(
                "duplicate TOML key `{key}` at line {}",
                i + 1
            )));
        }
        target.insert(key.to_string(), value);
        i = next_i;
    }
    Ok(root)
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
        } else if ch == '#' {
            return &line[..idx];
        }
    }
    line
}

fn ensure_table(
    root: &mut BTreeMap<String, TomlValue>,
    segs: &[&str],
    line_no: usize,
) -> Result<(), AcctRefusal> {
    let mut cur = root;
    for &seg in segs {
        let entry = cur
            .entry(seg.to_string())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(m) => cur = m,
            _ => {
                return Err(AcctRefusal::proof_failed(format!(
                    "TOML table `{seg}` conflicts with non-table at line {line_no}"
                )));
            }
        }
    }
    Ok(())
}

fn ensure_array_table(
    root: &mut BTreeMap<String, TomlValue>,
    segs: &[&str],
    line_no: usize,
) -> Result<(), AcctRefusal> {
    let mut cur = root;
    for &seg in &segs[..segs.len() - 1] {
        let entry = cur
            .entry(seg.to_string())
            .or_insert_with(|| TomlValue::Table(BTreeMap::new()));
        match entry {
            TomlValue::Table(m) => cur = m,
            _ => {
                return Err(AcctRefusal::proof_failed(format!(
                    "TOML parent `{seg}` is not a table at line {line_no}"
                )));
            }
        }
    }
    let last = segs[segs.len() - 1];
    let entry = cur
        .entry(last.to_string())
        .or_insert_with(|| TomlValue::Array(Vec::new()));
    match entry {
        TomlValue::Array(arr) => {
            arr.push(TomlValue::Table(BTreeMap::new()));
            Ok(())
        }
        _ => Err(AcctRefusal::proof_failed(format!(
            "TOML array-of-tables `{last}` conflicts with non-array at line {line_no}"
        ))),
    }
}

fn resolve_current_table_mut<'a>(
    root: &'a mut BTreeMap<String, TomlValue>,
    path: &[(String, bool)],
) -> Result<&'a mut BTreeMap<String, TomlValue>, AcctRefusal> {
    let mut cur = root;
    for (seg, is_arr) in path {
        let val = cur
            .get_mut(seg)
            .ok_or_else(|| AcctRefusal::proof_failed(format!("missing TOML table `{seg}`")))?;
        if *is_arr {
            match val {
                TomlValue::Array(arr) => match arr.last_mut() {
                    Some(TomlValue::Table(m)) => cur = m,
                    _ => {
                        return Err(AcctRefusal::proof_failed(format!(
                            "empty TOML array-of-tables `{seg}`"
                        )));
                    }
                },
                _ => {
                    return Err(AcctRefusal::proof_failed(format!(
                        "expected array-of-tables `{seg}`"
                    )));
                }
            }
        } else {
            match val {
                TomlValue::Table(m) => cur = m,
                _ => {
                    return Err(AcctRefusal::proof_failed(format!("expected table `{seg}`")));
                }
            }
        }
    }
    Ok(cur)
}

fn parse_toml_value(
    val_head: &str,
    lines: &[&str],
    line_idx: usize,
) -> Result<(TomlValue, usize), AcctRefusal> {
    if let Some(rest) = val_head.strip_prefix("\"\"\"") {
        if let Some(end_pos) = rest.find("\"\"\"") {
            return Ok((TomlValue::Str(rest[..end_pos].to_string()), line_idx + 1));
        }
        let mut buf = String::new();
        if !rest.is_empty() {
            buf.push_str(rest);
            buf.push('\n');
        }
        let mut j = line_idx + 1;
        while j < lines.len() {
            if let Some(end_pos) = lines[j].find("\"\"\"") {
                buf.push_str(&lines[j][..end_pos]);
                return Ok((TomlValue::Str(buf), j + 1));
            }
            buf.push_str(lines[j]);
            buf.push('\n');
            j += 1;
        }
        return Err(AcctRefusal::proof_failed(format!(
            "unterminated multiline TOML string at line {}",
            line_idx + 1
        )));
    }
    let clean = strip_toml_comment(val_head).trim();
    if clean.starts_with('[') {
        let mut combined = clean.to_string();
        let mut j = line_idx;
        while !bracket_balanced(&combined, '[', ']') {
            j += 1;
            if j >= lines.len() {
                return Err(AcctRefusal::proof_failed(format!(
                    "unterminated TOML array at line {}",
                    line_idx + 1
                )));
            }
            combined.push(' ');
            combined.push_str(strip_toml_comment(lines[j]).trim());
        }
        let inner = combined
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or_else(|| AcctRefusal::proof_failed("malformed TOML array"))?;
        let mut items = Vec::new();
        for part in split_top_level(inner, ',') {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            items.push(parse_inline_scalar_or_table(p)?);
        }
        return Ok((TomlValue::Array(items), j + 1));
    }
    Ok((parse_inline_scalar_or_table(clean)?, line_idx + 1))
}

fn bracket_balanced(s: &str, open: char, close: char) -> bool {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for ch in s.chars() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
        } else if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
        }
    }
    !in_str && depth == 0
}

fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut depth = 0i32;
    for ch in s.chars() {
        if in_str {
            cur.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else {
            match ch {
                '"' => {
                    in_str = true;
                    cur.push(ch);
                }
                '{' | '[' => {
                    depth += 1;
                    cur.push(ch);
                }
                '}' | ']' => {
                    depth -= 1;
                    cur.push(ch);
                }
                c if c == sep && depth == 0 => {
                    out.push(std::mem::take(&mut cur));
                }
                _ => cur.push(ch),
            }
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

fn parse_inline_scalar_or_table(s: &str) -> Result<TomlValue, AcctRefusal> {
    let s = s.trim();
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        return Ok(TomlValue::Str(unescape_toml_string(&s[1..s.len() - 1])?));
    }
    if s == "true" {
        return Ok(TomlValue::Bool(true));
    }
    if s == "false" {
        return Ok(TomlValue::Bool(false));
    }
    if s.starts_with('{') && s.ends_with('}') {
        let inner = &s[1..s.len() - 1];
        let mut map = BTreeMap::new();
        for pair in split_top_level(inner, ',') {
            let pair = pair.trim();
            if pair.is_empty() {
                continue;
            }
            let Some((k, v)) = pair.split_once('=') else {
                return Err(AcctRefusal::proof_failed(format!(
                    "malformed inline table entry `{pair}`"
                )));
            };
            let key = k.trim().to_string();
            if map.contains_key(&key) {
                return Err(AcctRefusal::proof_failed(format!(
                    "duplicate inline table key `{key}`"
                )));
            }
            map.insert(key, parse_inline_scalar_or_table(v)?);
        }
        return Ok(TomlValue::Table(map));
    }
    let clean_int = s.replace('_', "");
    if let Ok(n) = clean_int.parse::<i128>() {
        return Ok(TomlValue::Int(n));
    }
    Err(AcctRefusal::proof_failed(format!(
        "unsupported or invalid TOML value `{s}`"
    )))
}

fn unescape_toml_string(s: &str) -> Result<String, AcctRefusal> {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                other => {
                    return Err(AcctRefusal::proof_failed(format!(
                        "unsupported escape sequence `\\{other:?}` in TOML string"
                    )));
                }
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

/// Parsed and validated GATE-ACCT-01 fixture file.
#[derive(Clone, Debug)]
pub struct KatFixture {
    pub case_id: String,
    pub step_id: String,
    pub title: String,
    pub synthetic: bool,
    pub ton_unit: String,
    pub mass_state: String,
    pub freight_axis: String,
    pub money_currency: String,
    pub money_minor_scale: u8,
    pub money_basis: String,
    pub period: String,
    pub rounding_rule: RoundingRule,
    pub derivation: String,
    pub anchors: Vec<String>,
    pub raw_digest: WireDigest,
    pub inputs: BTreeMap<String, TomlValue>,
    pub expected: BTreeMap<String, TomlValue>,
    pub negative_controls: Vec<BTreeMap<String, TomlValue>>,
}

impl KatFixture {
    /// Parse and validate a KAT fixture from TOML source, refusing missing unit/basis/derivation/anchor before arithmetic.
    pub fn parse_toml(src: &str) -> Result<Self, AcctRefusal> {
        let doc = parse_strict_toml(src)?;
        let schema = doc
            .get("schema")
            .and_then(TomlValue::as_str)
            .unwrap_or_default();
        if schema != KAT_FIXTURE_SCHEMA_V1 {
            return Err(AcctRefusal::proof_failed(format!(
                "invalid fixture schema `{schema}`; expected `{KAT_FIXTURE_SCHEMA_V1}`"
            )));
        }
        let case_id = require_nonempty_str(&doc, "case_id", AcctRefusal::proof_failed)?;
        let step_id = require_nonempty_str(&doc, "step_id", AcctRefusal::proof_failed)?;
        let title = require_nonempty_str(&doc, "title", AcctRefusal::proof_failed)?;
        let synthetic = doc
            .get("synthetic")
            .and_then(TomlValue::as_bool)
            .ok_or_else(|| AcctRefusal::proof_failed("missing required boolean `synthetic`"))?;

        // Unit/mass/freight axis checks refuse FQUARRY-REF-102 (exit 3) BEFORE any arithmetic.
        let ton_unit = require_nonempty_str(&doc, "ton_unit", AcctRefusal::unit_or_axis)?;
        let mass_state = require_nonempty_str(&doc, "mass_state", AcctRefusal::unit_or_axis)?;
        let freight_axis = require_nonempty_str(&doc, "freight_axis", AcctRefusal::unit_or_axis)?;

        // Money currency/basis/period/rounding checks refuse FQUARRY-REF-104 (exit 3) BEFORE any arithmetic.
        let money_currency =
            require_nonempty_str(&doc, "money_currency", AcctRefusal::money_or_ratio)?;
        let money_minor_scale_raw = doc
            .get("money_minor_scale")
            .and_then(TomlValue::as_int)
            .ok_or_else(|| AcctRefusal::money_or_ratio("missing required `money_minor_scale`"))?;
        let money_minor_scale = u8::try_from(money_minor_scale_raw)
            .map_err(|_| AcctRefusal::money_or_ratio("`money_minor_scale` outside u8 range"))?;
        let money_basis = require_nonempty_str(&doc, "money_basis", AcctRefusal::money_or_ratio)?;
        let period = require_nonempty_str(&doc, "period", AcctRefusal::money_or_ratio)?;
        let rounding_id =
            require_nonempty_str(&doc, "rounding_policy", AcctRefusal::money_or_ratio)?;
        let rounding_rule = RoundingRule::from_id(&rounding_id)?;

        // Provenance checks: derivation and non-empty anchors are mandatory.
        let derivation = require_nonempty_str(&doc, "derivation", AcctRefusal::proof_failed)?;
        let anchors_arr = doc
            .get("anchors")
            .and_then(TomlValue::as_array)
            .ok_or_else(|| AcctRefusal::proof_failed("missing required `anchors` array"))?;
        let mut anchors = Vec::with_capacity(anchors_arr.len());
        for a in anchors_arr {
            let s = a
                .as_str()
                .ok_or_else(|| AcctRefusal::proof_failed("anchor entry must be a string"))?;
            if s.trim().is_empty() {
                return Err(AcctRefusal::proof_failed("anchor entry cannot be empty"));
            }
            anchors.push(s.to_string());
        }
        if anchors.is_empty() {
            return Err(AcctRefusal::proof_failed(
                "fixture must declare at least one anchor",
            ));
        }

        let inputs = doc
            .get("inputs")
            .and_then(TomlValue::as_table)
            .cloned()
            .ok_or_else(|| AcctRefusal::proof_failed("missing `[inputs]` table"))?;
        let expected = doc
            .get("expected")
            .and_then(TomlValue::as_table)
            .cloned()
            .ok_or_else(|| AcctRefusal::proof_failed("missing `[expected]` table"))?;

        let mut negative_controls = Vec::new();
        if let Some(arr) = doc.get("negative_controls").and_then(TomlValue::as_array) {
            for item in arr {
                let tbl = item.as_table().cloned().ok_or_else(|| {
                    AcctRefusal::proof_failed("negative_controls entry must be a table")
                })?;
                negative_controls.push(tbl);
            }
        }

        Ok(Self {
            case_id,
            step_id,
            title,
            synthetic,
            ton_unit,
            mass_state,
            freight_axis,
            money_currency,
            money_minor_scale,
            money_basis,
            period,
            rounding_rule,
            derivation,
            anchors,
            raw_digest: blake3_wire_digest(src.as_bytes()),
            inputs,
            expected,
            negative_controls,
        })
    }

    pub fn load_file(path: &Path) -> Result<Self, AcctRefusal> {
        let raw = fs::read_to_string(path).map_err(|e| {
            AcctRefusal::proof_failed(format!("cannot read fixture `{}`: {e}", path.display()))
        })?;
        Self::parse_toml(&raw)
    }
}

fn require_nonempty_str(
    map: &BTreeMap<String, TomlValue>,
    key: &str,
    err_fn: fn(String) -> AcctRefusal,
) -> Result<String, AcctRefusal> {
    let val = map
        .get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| err_fn(format!("missing required field `{key}`")))?;
    if val.trim().is_empty() {
        return Err(err_fn(format!("field `{key}` cannot be empty")));
    }
    Ok(val.to_string())
}

fn get_i128_str(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<i128, AcctRefusal> {
    let s = map.get(key).and_then(TomlValue::as_str).ok_or_else(|| {
        AcctRefusal::proof_failed(format!("missing canonical i128 string `{key}`"))
    })?;
    s.parse::<i128>().map_err(|_| {
        AcctRefusal::money_or_ratio(format!("invalid canonical i128 `{s}` for `{key}`"))
    })
}

fn get_u128_str(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<u128, AcctRefusal> {
    let s = map.get(key).and_then(TomlValue::as_str).ok_or_else(|| {
        AcctRefusal::proof_failed(format!("missing canonical u128 string `{key}`"))
    })?;
    s.parse::<u128>().map_err(|_| {
        AcctRefusal::money_or_ratio(format!("invalid canonical u128 `{s}` for `{key}`"))
    })
}

fn get_i128_int(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<i128, AcctRefusal> {
    map.get(key)
        .and_then(TomlValue::as_int)
        .ok_or_else(|| AcctRefusal::proof_failed(format!("missing integer `{key}`")))
}

fn get_bool(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<bool, AcctRefusal> {
    map.get(key)
        .and_then(TomlValue::as_bool)
        .ok_or_else(|| AcctRefusal::proof_failed(format!("missing boolean `{key}`")))
}

fn get_str<'a>(map: &'a BTreeMap<String, TomlValue>, key: &str) -> Result<&'a str, AcctRefusal> {
    map.get(key)
        .and_then(TomlValue::as_str)
        .ok_or_else(|| AcctRefusal::proof_failed(format!("missing string `{key}`")))
}

fn get_ratio(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<ExactRatio, AcctRefusal> {
    let tbl = map
        .get(key)
        .and_then(TomlValue::as_table)
        .ok_or_else(|| AcctRefusal::proof_failed(format!("missing ExactRatio table `{key}`")))?;
    let num = get_i128_str(tbl, "num")?;
    let den = get_u128_str(tbl, "den")?;
    ExactRatio::new(num, den)
}

fn get_i128_str_vec(
    map: &BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<Vec<i128>, AcctRefusal> {
    let arr = map
        .get(key)
        .and_then(TomlValue::as_array)
        .ok_or_else(|| AcctRefusal::proof_failed(format!("missing string array `{key}`")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .ok_or_else(|| AcctRefusal::proof_failed(format!("non-string item in `{key}`")))?;
        let n = s
            .parse::<i128>()
            .map_err(|_| AcctRefusal::money_or_ratio(format!("invalid i128 `{s}` in `{key}`")))?;
        out.push(n);
    }
    Ok(out)
}

/// Load all 16 roster fixtures in order from a directory on disk.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<KatFixture>, AcctRefusal> {
    let mut out = Vec::with_capacity(GATE_ACCT_01_STEP_IDS.len());
    for step_id in GATE_ACCT_01_STEP_IDS {
        let path = dir.join(format!("{step_id}.toml"));
        let fix = KatFixture::load_file(&path)?;
        if fix.step_id != step_id {
            return Err(AcctRefusal::proof_failed(format!(
                "fixture `{}` declared step_id `{}` instead of `{step_id}`",
                path.display(),
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Parse all 16 pinned offline fixtures bundled inside `fquarry-verify`.
pub fn load_pinned_roster() -> Result<Vec<KatFixture>, AcctRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_ACCT_01_FIXTURES.len());
    for (step_id, raw) in PINNED_GATE_ACCT_01_FIXTURES {
        let fix = KatFixture::parse_toml(raw)?;
        if fix.step_id != step_id {
            return Err(AcctRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` declared mismatched step_id `{}`",
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

// ============================================================================
// 4. Standalone deterministic fixture calculators (all 16 KAT-AGG cases)
// ============================================================================

/// Largest-remainder cent allocation conserving `pool_cents` with ties broken by roster index.
/// Zero-weight entries (such as waste) always receive `0`.
pub fn allocate_largest_remainder(
    pool_cents: i128,
    weights: &[u128],
) -> Result<Vec<i128>, AcctRefusal> {
    if pool_cents < 0 {
        return Err(AcctRefusal::money_or_ratio(
            "allocation pool_cents must be non-negative",
        ));
    }
    if weights.is_empty() {
        return Err(AcctRefusal::money_or_ratio(
            "allocation requires at least one weight",
        ));
    }
    let total_w: u128 = weights
        .iter()
        .try_fold(0u128, |acc, &w| acc.checked_add(w))
        .ok_or_else(|| AcctRefusal::money_or_ratio("allocation weight sum overflow"))?;
    if total_w == 0 {
        return Err(AcctRefusal::money_or_ratio(
            "allocation total weight is zero",
        ));
    }
    let pool_u = pool_cents as u128;
    let mut floors = vec![0u128; weights.len()];
    let mut remainders: Vec<(u128, usize)> = Vec::with_capacity(weights.len());
    let mut floor_sum = 0u128;
    for (idx, &w) in weights.iter().enumerate() {
        if w == 0 {
            floors[idx] = 0;
            continue;
        }
        let num = BigUint::from_u128(pool_u).mul(&BigUint::from_u128(w));
        let den = BigUint::from_u128(total_w);
        let (q_big, r_big) = num.div_rem(&den);
        let q = q_big.to_u128()?;
        let r = r_big.to_u128()?;
        floors[idx] = q;
        floor_sum = floor_sum
            .checked_add(q)
            .ok_or_else(|| AcctRefusal::money_or_ratio("allocation floor sum overflow"))?;
        remainders.push((r, idx));
    }
    let leftover = usize::try_from(pool_u - floor_sum)
        .map_err(|_| AcctRefusal::money_or_ratio("allocation leftover exceeds usize"))?;
    // Descending remainder; ties broken strictly by ascending roster index (`b8_money_checks.py`).
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for &(_, idx) in remainders.iter().take(leftover) {
        floors[idx] = floors[idx]
            .checked_add(1)
            .ok_or_else(|| AcctRefusal::money_or_ratio("allocation increment overflow"))?;
    }
    floors
        .into_iter()
        .map(|v| {
            i128::try_from(v)
                .map_err(|_| AcctRefusal::money_or_ratio("allocated cents exceed i128"))
        })
        .collect()
}

/// KAT-AGG-01 freight & sales-tax result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FreightTaxResult {
    pub principal_revenue_cents: i128,
    pub agent_net_revenue_cents: i128,
    pub contribution_after_freight_cents: i128,
    pub freight_adjusted_asp: ExactRatio,
    pub principal_rev_per_st: ExactRatio,
    pub tx_base_cents: i128,
    pub tx_tax_cents: i128,
    pub ca_base_cents: i128,
    pub ca_tax_cents: i128,
}

/// Compute KAT-AGG-01 gross/net freight, CA floored excess (`product + max(0, billed - carrier)`),
/// and TX sales tax.
#[allow(clippy::too_many_arguments)]
pub fn compute_freight_and_sales_tax(
    qty_st: i128,
    product_cents: i128,
    billed_freight_cents: i128,
    carrier_cost_cents: i128,
    tx_rate: ExactRatio,
    ca_rate: ExactRatio,
    rule: RoundingRule,
) -> Result<FreightTaxResult, AcctRefusal> {
    if qty_st <= 0 {
        return Err(AcctRefusal::money_or_ratio(
            "freight quantity must be positive",
        ));
    }
    let principal_rev = product_cents
        .checked_add(billed_freight_cents)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow principal revenue"))?;
    let freight_spread = billed_freight_cents
        .checked_sub(carrier_cost_cents)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow freight spread"))?;
    let agent_net = product_cents
        .checked_add(freight_spread)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow agent net revenue"))?;
    let contribution = principal_rev
        .checked_sub(carrier_cost_cents)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow contribution"))?;
    // Freight-adjusted ASP = product / qty (in major USD/st).
    let asp = ExactRatio::new(product_cents, (qty_st as u128) * 100)?;
    let rev_per_st = ExactRatio::new(principal_rev, (qty_st as u128) * 100)?;
    // TX: seller-billed delivery joins taxable base (E491).
    let tx_base = principal_rev;
    let tx_tax = round_exact_cents(ExactRatio::from_int(tx_base).checked_mul(tx_rate)?, rule)?;
    // CA Reg. 1628 floored excess: invoice gross - min(qualifying separate freight, carrier cost)
    // = product + max(0, billed - carrier).
    let excluded_freight = billed_freight_cents.min(carrier_cost_cents);
    let ca_base = principal_rev
        .checked_sub(excluded_freight)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow CA tax base"))?;
    let ca_tax = round_exact_cents(ExactRatio::from_int(ca_base).checked_mul(ca_rate)?, rule)?;
    Ok(FreightTaxResult {
        principal_revenue_cents: principal_rev,
        agent_net_revenue_cents: agent_net,
        contribution_after_freight_cents: contribution,
        freight_adjusted_asp: asp,
        principal_rev_per_st: rev_per_st,
        tx_base_cents: tx_base,
        tx_tax_cents: tx_tax,
        ca_base_cents: ca_base,
        ca_tax_cents: ca_tax,
    })
}

/// CA Reg. 1628 carrier-path tax measure: `invoice_gross - min(separate_freight, carrier_cost)`.
/// For title-at-destination (sale does not precede transport), freight stays in the tax measure.
pub fn compute_ca_reg1628_measure(
    invoice_gross_cents: i128,
    qualifying_separate_freight_cents: i128,
    carrier_cost_cents: i128,
    sale_preceded_transport: bool,
) -> Result<i128, AcctRefusal> {
    if !sale_preceded_transport {
        return Ok(invoice_gross_cents);
    }
    let excl = qualifying_separate_freight_cents
        .min(carrier_cost_cents)
        .max(0);
    invoice_gross_cents
        .checked_sub(excl)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow Reg. 1628 measure"))
}

/// KAT-AGG-03 fixed-overhead absorption result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbsorptionResult {
    pub exact_rate_usd_per_st: ExactRatio,
    pub absorbed_cents: i128,
    pub abnormal_idle_cents: i128,
}

/// Compute fixed overhead absorption with approved normal-capacity band and no-overallocation cap.
pub fn compute_overhead_absorption(
    fixed_overhead_cents: i128,
    normal_capacity_st: i128,
    normal_band_low_st: i128,
    actual_st: i128,
    rule: RoundingRule,
) -> Result<AbsorptionResult, AcctRefusal> {
    if normal_capacity_st <= 0 {
        return Err(AcctRefusal::money_or_ratio(
            "normal capacity must be positive",
        ));
    }
    let exact_rate_usd = ExactRatio::new(fixed_overhead_cents, (normal_capacity_st as u128) * 100)?;
    let absorbed_cents = if actual_st >= normal_band_low_st {
        // Inside normal band -> full absorption; above normal -> capped at actual fixed cost (no overallocation).
        fixed_overhead_cents
    } else {
        let exact_absorbed_cents =
            ExactRatio::new(fixed_overhead_cents, normal_capacity_st as u128)?
                .checked_mul(ExactRatio::from_int(actual_st))?;
        round_exact_cents(exact_absorbed_cents, rule)?.min(fixed_overhead_cents)
    };
    let abnormal = fixed_overhead_cents
        .checked_sub(absorbed_cents)
        .ok_or_else(|| AcctRefusal::money_or_ratio("overflow abnormal idle cost"))?;
    Ok(AbsorptionResult {
        exact_rate_usd_per_st: exact_rate_usd,
        absorbed_cents,
        abnormal_idle_cents: abnormal,
    })
}

/// KAT-AGG-04 `SurveyPostingGate` (G-ACCT-1): refuses any posting without an approved `SurveyPostingBasis`.
pub fn evaluate_survey_posting_gate(
    variance_st: i128,
    unit_cost_usd_per_st: ExactRatio,
    basis: Option<&SurveyPostingBasis>,
    rule: RoundingRule,
) -> Result<i128, AcctRefusal> {
    if basis.is_none() {
        return Err(AcctRefusal::unsupported_survey_posting(format!(
            "cannot post survey variance of {variance_st} st without an approved SurveyPostingBasis (G-ACCT-1)"
        )));
    }
    let exact_usd = unit_cost_usd_per_st.checked_mul(ExactRatio::from_int(variance_st))?;
    round_usd_to_cents(exact_usd, rule)
}

/// KAT-AGG-05 phase identity check: a single stripping cost item cannot belong to both production and development.
pub fn check_stripping_phase_identity(
    production_cost_ids: &[&str],
    development_cost_ids: &[&str],
) -> Result<(), AcctRefusal> {
    let prod_set: BTreeSet<&str> = production_cost_ids.iter().copied().collect();
    for &dev_id in development_cost_ids {
        if prod_set.contains(dev_id) {
            return Err(AcctRefusal::proof_failed(format!(
                "stripping cost `{dev_id}` charged to both production joint pool and development asset 1540"
            )));
        }
    }
    Ok(())
}

/// KAT-AGG-06 prospective depletion schedule result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProspectiveDepletionResult {
    pub period_depletion_cents: Vec<i128>,
    pub pre_revision_rate_usd: ExactRatio,
    pub post_revision_rate_usd: ExactRatio,
    pub total_depletion_cents: i128,
}

/// Compute prospective units-of-sales depletion with a reserve revision after `revision_after_index` periods.
/// Entries at indices `<= revision_after_index` are strictly invariant to any later revision.
pub fn compute_prospective_depletion(
    initial_basis_cents: i128,
    initial_reserves_st: i128,
    period_sales_st: &[i128],
    revision_after_index: usize,
    revision_delta_st: i128,
    rule: RoundingRule,
) -> Result<ProspectiveDepletionResult, AcctRefusal> {
    if initial_reserves_st <= 0 {
        return Err(AcctRefusal::money_or_ratio(
            "initial reserves must be positive",
        ));
    }
    let pre_rate = ExactRatio::new(initial_basis_cents, (initial_reserves_st as u128) * 100)?;
    let mut rem_basis_cents = initial_basis_cents;
    let mut rem_reserves_st = initial_reserves_st;
    let mut current_rate_usd = pre_rate;
    let mut post_rate = pre_rate;
    let mut entries = Vec::with_capacity(period_sales_st.len());
    let mut total = 0i128;

    for (idx, &sold) in period_sales_st.iter().enumerate() {
        let exact_usd = current_rate_usd.checked_mul(ExactRatio::from_int(sold))?;
        let dep_cents = round_usd_to_cents(exact_usd, rule)?;
        entries.push(dep_cents);
        total = total
            .checked_add(dep_cents)
            .ok_or_else(|| AcctRefusal::money_or_ratio("depletion sum overflow"))?;
        rem_basis_cents = rem_basis_cents
            .checked_sub(dep_cents)
            .ok_or_else(|| AcctRefusal::money_or_ratio("remaining basis underflow"))?;
        rem_reserves_st = rem_reserves_st
            .checked_sub(sold)
            .ok_or_else(|| AcctRefusal::money_or_ratio("remaining reserves underflow"))?;

        if idx == revision_after_index {
            rem_reserves_st = rem_reserves_st
                .checked_add(revision_delta_st)
                .ok_or_else(|| AcctRefusal::money_or_ratio("revised reserves overflow"))?;
            if rem_reserves_st <= 0 {
                return Err(AcctRefusal::money_or_ratio(
                    "revised remaining reserves must be positive",
                ));
            }
            post_rate = ExactRatio::new(rem_basis_cents, (rem_reserves_st as u128) * 100)?;
            current_rate_usd = post_rate;
        }
    }

    Ok(ProspectiveDepletionResult {
        period_depletion_cents: entries,
        pre_revision_rate_usd: pre_rate,
        post_revision_rate_usd: post_rate,
        total_depletion_cents: total,
    })
}

/// KAT-AGG-07 IRC §613 depletion allowance `max(min(pct, cap), cost)` with end-use predicate gate.
#[allow(clippy::too_many_arguments)]
pub fn compute_irc_613_depletion(
    gross_income_cents: i128,
    mining_costs_cents: i128,
    cost_depletion_cents: i128,
    pct_rate: ExactRatio,
    cap_rate: ExactRatio,
    requires_non_aggregate_end_use: bool,
    end_use_attested: bool,
    rule: RoundingRule,
) -> Result<(i128, i128, i128), AcctRefusal> {
    if requires_non_aggregate_end_use && !end_use_attested {
        return Err(AcctRefusal::incomplete_basis(
            "IRC 613 14% percentage depletion requires both mineral and non-aggregate end-use predicates (E457, G-TAX-1)",
        ));
    }
    let taxable = (gross_income_cents - mining_costs_cents).max(0);
    let pct_dep = round_exact_cents(
        ExactRatio::from_int(gross_income_cents).checked_mul(pct_rate)?,
        rule,
    )?;
    let cap = round_exact_cents(ExactRatio::from_int(taxable).checked_mul(cap_rate)?, rule)?;
    let allowed = pct_dep.min(cap).max(cost_depletion_cents);
    Ok((pct_dep, cap, allowed))
}

/// KAT-AGG-08 exact cumulative-difference ARO schedule (arbitrary-precision `BigRat`, zero float).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AroScheduleResult {
    pub initial_pv_cents: i128,
    pub year1_accretion_cents: i128,
    pub straight_line_charge_cents: i128,
    pub annual_accretions_cents: Vec<i128>,
    pub annual_asset_charges_cents: Vec<i128>,
    pub cumulative_liabilities_cents: Vec<i128>,
    pub terminal_liability_before_payment_cents: i128,
    pub terminal_liability_after_payment_cents: i128,
    pub total_asset_charges_cents: i128,
    pub terminal_net_asset_cents: i128,
}

/// Compute an exact cumulative-difference ARO schedule over `years` for `face_cents` at rational `rate`.
pub fn compute_aro_schedule(
    face_cents: i128,
    rate: ExactRatio,
    years: u32,
    rule: RoundingRule,
) -> Result<AroScheduleResult, AcctRefusal> {
    if face_cents < 0 || years == 0 || rate.num() <= 0 {
        return Err(AcctRefusal::money_or_ratio(
            "ARO schedule requires non-negative face_cents, positive rate, and years >= 1",
        ));
    }
    // (1 + rate) = (den + num) / den
    let r_num = rate.num() as u128;
    let r_den = rate.den();
    let base_num = BigUint::from_u128(
        r_den
            .checked_add(r_num)
            .ok_or_else(|| AcctRefusal::money_or_ratio("ARO 1+rate overflow"))?,
    );
    let base_den = BigUint::from_u128(r_den);
    let face_big = BigUint::from_u128(face_cents as u128);

    // Exact PV = face / (1+r)^years = face * base_den^years / base_num^years.
    let pv_num = face_big.mul(&base_den.pow(years));
    let pv_den = base_num.pow(years);
    let initial_pv_cents = round_big_fraction(&pv_num, &pv_den, false, rule)?;

    // Exact year-1 accretion = r * PV = face * r_num * base_den^years / (r_den * base_num^years).
    let acc1_num = pv_num.mul(&BigUint::from_u128(r_num));
    let acc1_den = pv_den.mul(&BigUint::from_u128(r_den));
    let year1_accretion_cents = round_big_fraction(&acc1_num, &acc1_den, false, rule)?;

    // Exact straight-line annual asset expense = PV / years.
    let sl_den = pv_den.mul(&BigUint::from_u128(u128::from(years)));
    let straight_line_charge_cents = round_big_fraction(&pv_num, &sl_den, false, rule)?;

    // Cumulative-difference liability schedule:
    // L_k = round(PV * (1+r)^k) = round(face / (1+r)^(years - k)).
    let mut cumulative_liabilities = Vec::with_capacity(years as usize + 1);
    cumulative_liabilities.push(initial_pv_cents);
    let mut annual_accretions = Vec::with_capacity(years as usize);
    for k in 1..=years {
        let rem_years = years - k;
        let l_k = if rem_years == 0 {
            face_cents
        } else {
            let lk_num = face_big.mul(&base_den.pow(rem_years));
            let lk_den = base_num.pow(rem_years);
            round_big_fraction(&lk_num, &lk_den, false, rule)?
        };
        let prev = *cumulative_liabilities.last().unwrap_or(&0);
        annual_accretions.push(l_k - prev);
        cumulative_liabilities.push(l_k);
    }

    // Cumulative-difference asset amortization:
    // A_k = round(PV_exact * k / years) for k < years, A_years = initial_pv_cents (exact zero net asset).
    // Note: since PV_exact * years / years = PV_exact, round(PV_exact) == initial_pv_cents!
    let mut annual_asset_charges = Vec::with_capacity(years as usize);
    let mut prev_cum_dep = 0i128;
    for k in 1..=years {
        let cum_num = pv_num.mul(&BigUint::from_u128(u128::from(k)));
        let cum_den = pv_den.mul(&BigUint::from_u128(u128::from(years)));
        let cum_dep = round_big_fraction(&cum_num, &cum_den, false, rule)?;
        annual_asset_charges.push(cum_dep - prev_cum_dep);
        prev_cum_dep = cum_dep;
    }

    let terminal_before = *cumulative_liabilities.last().unwrap_or(&0);
    let total_charges: i128 = annual_asset_charges.iter().sum();

    Ok(AroScheduleResult {
        initial_pv_cents,
        year1_accretion_cents,
        straight_line_charge_cents,
        annual_accretions_cents: annual_accretions,
        annual_asset_charges_cents: annual_asset_charges,
        cumulative_liabilities_cents: cumulative_liabilities,
        terminal_liability_before_payment_cents: terminal_before,
        terminal_liability_after_payment_cents: terminal_before - face_cents,
        total_asset_charges_cents: total_charges,
        terminal_net_asset_cents: initial_pv_cents - total_charges,
    })
}

/// KAT-AGG-08 negative control 1: rounding annual accretion on prior posted balance produces cent drift.
pub fn compute_aro_posted_balance_terminal(
    initial_pv_cents: i128,
    rate: ExactRatio,
    years: u32,
    rule: RoundingRule,
) -> Result<i128, AcctRefusal> {
    let mut bal = initial_pv_cents;
    for _ in 0..years {
        let acc = round_exact_cents(ExactRatio::from_int(bal).checked_mul(rate)?, rule)?;
        bal = bal
            .checked_add(acc)
            .ok_or_else(|| AcctRefusal::money_or_ratio("ARO posted balance overflow"))?;
    }
    Ok(bal)
}

/// KAT-AGG-11 intersegment transfer & consolidation calculation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferResult {
    pub seg_agg_revenue_cents: i128,
    pub seg_agg_cogs_cents: i128,
    pub seg_rmx_cogs_cents: i128,
    pub elim_revenue_4015_cents: i128,
    pub elim_unrealized_1360_cents: i128,
    pub consolidated_consumed_cost_cents: i128,
    pub consolidated_bin_inventory_cents: i128,
    pub external_cash_cents: i128,
}

pub fn compute_intersegment_transfer(
    transferred_st: i128,
    consumed_st: i128,
    remaining_st: i128,
    original_cost_cents_per_st: i128,
    transfer_price_cents_per_st: i128,
) -> Result<TransferResult, AcctRefusal> {
    if consumed_st + remaining_st != transferred_st || consumed_st < 0 || remaining_st < 0 {
        return Err(AcctRefusal::proof_failed(
            "consumed_st + remaining_st must equal transferred_st",
        ));
    }
    let seg_agg_rev = transferred_st
        .checked_mul(transfer_price_cents_per_st)
        .ok_or_else(|| AcctRefusal::money_or_ratio("transfer rev overflow"))?;
    let seg_agg_cogs = transferred_st
        .checked_mul(original_cost_cents_per_st)
        .ok_or_else(|| AcctRefusal::money_or_ratio("transfer agg cogs overflow"))?;
    let seg_rmx_cogs = consumed_st
        .checked_mul(transfer_price_cents_per_st)
        .ok_or_else(|| AcctRefusal::money_or_ratio("transfer rmx cogs overflow"))?;
    let unrealized = remaining_st
        .checked_mul(transfer_price_cents_per_st - original_cost_cents_per_st)
        .ok_or_else(|| AcctRefusal::money_or_ratio("unrealized profit overflow"))?;
    let consolidated_consumed = seg_agg_cogs + seg_rmx_cogs - seg_agg_rev + unrealized;
    let bin_at_transfer_price = remaining_st * transfer_price_cents_per_st;
    let consolidated_bin = bin_at_transfer_price - unrealized;
    // What the seller is paid, less what the buyer pays for the consumed and the remaining tons.
    let external_cash = seg_agg_rev - (seg_rmx_cogs + bin_at_transfer_price);
    Ok(TransferResult {
        seg_agg_revenue_cents: seg_agg_rev,
        seg_agg_cogs_cents: seg_agg_cogs,
        seg_rmx_cogs_cents: seg_rmx_cogs,
        elim_revenue_4015_cents: seg_agg_rev,
        elim_unrealized_1360_cents: unrealized,
        consolidated_consumed_cost_cents: consolidated_consumed,
        consolidated_bin_inventory_cents: consolidated_bin,
        external_cash_cents: external_cash,
    })
}

/// KAT-AGG-14 rational interval with explicit open/closed endpoint flags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RationalInterval {
    pub lower: ExactRatio,
    pub lower_inclusive: bool,
    pub upper: ExactRatio,
    pub upper_inclusive: bool,
}

impl RationalInterval {
    pub fn contains(&self, value: ExactRatio) -> bool {
        let ge_lo = match value.cmp(&self.lower) {
            Ordering::Greater => true,
            Ordering::Equal => self.lower_inclusive,
            Ordering::Less => false,
        };
        let le_hi = match value.cmp(&self.upper) {
            Ordering::Less => true,
            Ordering::Equal => self.upper_inclusive,
            Ordering::Greater => false,
        };
        ge_lo && le_hi
    }

    pub fn is_empty(&self) -> bool {
        match self.lower.cmp(&self.upper) {
            Ordering::Greater => true,
            Ordering::Equal => !(self.lower_inclusive && self.upper_inclusive),
            Ordering::Less => false,
        }
    }

    pub fn intersect(self, other: Self) -> Self {
        let (lower, lower_inclusive) = match self.lower.cmp(&other.lower) {
            Ordering::Greater => (self.lower, self.lower_inclusive),
            Ordering::Less => (other.lower, other.lower_inclusive),
            Ordering::Equal => (self.lower, self.lower_inclusive && other.lower_inclusive),
        };
        let (upper, upper_inclusive) = match self.upper.cmp(&other.upper) {
            Ordering::Less => (self.upper, self.upper_inclusive),
            Ordering::Greater => (other.upper, other.upper_inclusive),
            Ordering::Equal => (self.upper, self.upper_inclusive && other.upper_inclusive),
        };
        Self {
            lower,
            lower_inclusive,
            upper,
            upper_inclusive,
        }
    }
}

/// Display interval for a positive printed decimal value under `rule` at `decimal_places`.
pub fn printed_value_interval(
    printed: ExactRatio,
    half_step: ExactRatio,
    decimal_places: u32,
    rule: RoundingRule,
) -> Result<RationalInterval, AcctRefusal> {
    let lo = printed.checked_sub(half_step)?;
    let hi = printed.checked_add(half_step)?;
    let (lo_inc, hi_inc) = match rule {
        RoundingRule::HalfEven => {
            let scale = ExactRatio::from_int(10i128.pow(decimal_places));
            let scaled = printed.checked_mul(scale)?;
            if scaled.den() != 1 {
                return Err(AcctRefusal::money_or_ratio(
                    "printed value not aligned with declared decimal_places",
                ));
            }
            let last_digit_even = scaled.num().unsigned_abs().is_multiple_of(2);
            (last_digit_even, last_digit_even)
        }
        RoundingRule::TexasHalfUp => (true, false),
    };
    Ok(RationalInterval {
        lower: lo,
        lower_inclusive: lo_inc,
        upper: hi,
        upper_inclusive: hi_inc,
    })
}

/// Compute the ratio band `N / p` for positive numerator interval `n_band` and positive rate interval `p_band`.
pub fn ratio_band_from_intervals(
    n_band: RationalInterval,
    p_band: RationalInterval,
) -> Result<RationalInterval, AcctRefusal> {
    if p_band.lower <= ExactRatio::from_int(0) || n_band.lower < ExactRatio::from_int(0) {
        return Err(AcctRefusal::money_or_ratio(
            "ratio band requires non-negative numerator and strictly positive rate bounds",
        ));
    }
    let lower = n_band.lower.checked_div(p_band.upper)?;
    let upper = n_band.upper.checked_div(p_band.lower)?;
    Ok(RationalInterval {
        lower,
        lower_inclusive: n_band.lower_inclusive && p_band.upper_inclusive,
        upper,
        upper_inclusive: n_band.upper_inclusive && p_band.lower_inclusive,
    })
}

/// KAT-AGG-15 severance event for the trigger ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeveranceEventKind {
    Extract,
    MoveToContiguousFootprint,
    PrivateMoveToStorage,
    RemoveFromSite,
    Sale,
    FirstUseFromStockpile,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeveranceEvent {
    pub event_id: String,
    pub lot_slice_id: String,
    pub quantity_tons: i128,
    pub kind: SeveranceEventKind,
    pub county_imposition_known: bool,
    pub county_imposes_tax: bool,
    pub road_use_predicate_known: bool,
}

/// Stateful severance-trigger ledger enforcing at-most-once taxation per lot slice (KAT-AGG-15, G-TAX-1).
#[derive(Clone, Debug, Default)]
pub struct SeveranceTriggerLedger {
    taxed_slices: BTreeMap<String, i128>,
    event_charges: BTreeMap<String, i128>,
}

impl SeveranceTriggerLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Process a single event under `trigger` at `rate_cents_per_ton`, returning incremental tax cents.
    pub fn apply(
        &mut self,
        event: &SeveranceEvent,
        trigger: SeveranceTrigger,
        rate_cents_per_ton: i128,
    ) -> Result<i128, AcctRefusal> {
        if !event.county_imposition_known || !event.road_use_predicate_known {
            return Err(AcctRefusal::incomplete_basis(format!(
                "severance event `{}` has unknown county-imposition or road-use predicate (G-TAX-1)",
                event.event_id
            )));
        }
        if !event.county_imposes_tax {
            self.event_charges.insert(event.event_id.clone(), 0);
            return Ok(0);
        }
        let fires = matches!(
            (trigger, &event.kind),
            (SeveranceTrigger::AtExtraction, SeveranceEventKind::Extract)
                | (
                    SeveranceTrigger::AtTransportFromSite,
                    SeveranceEventKind::RemoveFromSite
                )
                | (SeveranceTrigger::AtSale, SeveranceEventKind::Sale)
                | (
                    SeveranceTrigger::FirstOfTransportOrSale,
                    SeveranceEventKind::RemoveFromSite | SeveranceEventKind::Sale,
                )
                | (
                    SeveranceTrigger::FirstOfStockpileSaleRemovalOrUse,
                    SeveranceEventKind::RemoveFromSite
                        | SeveranceEventKind::Sale
                        | SeveranceEventKind::FirstUseFromStockpile,
                )
        );
        if !fires || self.taxed_slices.contains_key(&event.lot_slice_id) {
            self.event_charges.insert(event.event_id.clone(), 0);
            return Ok(0);
        }
        let tax = event
            .quantity_tons
            .checked_mul(rate_cents_per_ton)
            .ok_or_else(|| AcctRefusal::money_or_ratio("severance tax overflow"))?;
        self.taxed_slices.insert(event.lot_slice_id.clone(), tax);
        self.event_charges.insert(event.event_id.clone(), tax);
        Ok(tax)
    }

    /// Reverse a previously recorded non-triggering later event (leaves taxed slice intact) and replay.
    pub fn reverse_later_event(&mut self, event_id: &str) {
        if let Some(&amt) = self.event_charges.get(event_id)
            && amt == 0
        {
            self.event_charges.remove(event_id);
        }
    }

    pub fn total_tax_cents(&self) -> i128 {
        self.taxed_slices.values().sum()
    }

    pub fn slice_tax_cents(&self, lot_slice_id: &str) -> i128 {
        *self.taxed_slices.get(lot_slice_id).unwrap_or(&0)
    }
}

/// KAT-AGG-18 Gaussian update result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaussianUpdateResult {
    pub posterior_mean: ExactRatio,
    pub posterior_variance: ExactRatio,
    pub posterior_sd_2dp: String,
    pub z_score_3dp: String,
    pub z_squared: ExactRatio,
}

/// Precision-weighted conjugate Gaussian update using exact rationals and exact integer sqrt.
pub fn compute_gaussian_update(
    prior_mean: i128,
    prior_sd: i128,
    survey_mean: i128,
    survey_sd: i128,
) -> Result<GaussianUpdateResult, AcctRefusal> {
    if prior_sd <= 0 || survey_sd <= 0 {
        return Err(AcctRefusal::money_or_ratio(
            "Gaussian standard deviations must be strictly positive",
        ));
    }
    let v1 = ExactRatio::from_int(prior_sd).checked_mul(ExactRatio::from_int(prior_sd))?;
    let v2 = ExactRatio::from_int(survey_sd).checked_mul(ExactRatio::from_int(survey_sd))?;
    let prec1 = ExactRatio::from_int(1).checked_div(v1)?;
    let prec2 = ExactRatio::from_int(1).checked_div(v2)?;
    let prec_sum = prec1.checked_add(prec2)?;
    let post_var = ExactRatio::from_int(1).checked_div(prec_sum)?;
    let weighted_num = ExactRatio::from_int(prior_mean)
        .checked_mul(prec1)?
        .checked_add(ExactRatio::from_int(survey_mean).checked_mul(prec2)?)?;
    let post_mean = weighted_num.checked_div(prec_sum)?;
    let sd_str = round_sqrt_ratio_dp(post_var.num().unsigned_abs(), post_var.den(), false, 2)?;

    let diff = survey_mean - prior_mean;
    let diff_var = v1.checked_add(v2)?;
    let z_sq = ExactRatio::from_int(diff)
        .checked_mul(ExactRatio::from_int(diff))?
        .checked_div(diff_var)?;
    let z_str = round_sqrt_ratio_dp(z_sq.num().unsigned_abs(), z_sq.den(), diff < 0, 3)?;

    Ok(GaussianUpdateResult {
        posterior_mean: post_mean,
        posterior_variance: post_var,
        posterior_sd_2dp: sd_str,
        z_score_3dp: z_str,
        z_squared: z_sq,
    })
}

/// Classify a survey residual under ADJ-E1-29 Clause 8 (G-ACCT-1):
/// - unidentified residual (even if statistically significant) NEVER becomes theft -> `AnomalyUnattributed`.
/// - supported physical evidence -> `Supported(evidence_ref)`.
/// - inside noise without physical evidence -> `Unresolved`.
///
/// A residual is significant when its two-sided normal tail probability lies below `alpha`, which is in (0, 0.5).
pub fn classify_survey_residual(
    z_squared: ExactRatio,
    alpha: ExactRatio,
    physical_evidence_ref: Option<&str>,
) -> Result<AttributionDisposition, AcctRefusal> {
    if alpha <= ExactRatio::from_int(0) || alpha >= ExactRatio::new(1, 2)? {
        return Err(AcctRefusal::money_or_ratio(
            "significance level alpha must lie in (0, 0.5)",
        ));
    }
    if let Some(ev) = physical_evidence_ref {
        return Ok(AttributionDisposition::Supported(ev.to_string()));
    }
    let inexact = |refusal: tally::TallyRefusal| AcctRefusal::money_or_ratio(refusal.to_string());
    let wide = |ratio: ExactRatio| {
        let num = tally::BigUint::from_u128(ratio.num().unsigned_abs());
        let den = tally::BigUint::from_u128(ratio.den());
        tally::BigRat::from_parts(ratio.num() < 0, num, den).map_err(inexact)
    };
    let tail = tally::chi2_df1_sf(&wide(z_squared)?).map_err(inexact)?;
    Ok(if tail < tally::Fp::from_bigrat(&wide(alpha)?) {
        AttributionDisposition::AnomalyUnattributed
    } else {
        AttributionDisposition::Unresolved
    })
}

/// What one survey did to the stock account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurveyBook {
    pub label: AttributionDisposition,
    pub posted_st: i128,
    pub posted_cents: i128,
    /// Of the closing tons and their cost. The label is not in it.
    pub digest: WireDigest,
}

/// Labels a survey's residual at `alpha` and books the estimate revision that a complete record supports, or nothing
/// (G-ACCT-1, KAT-AGG-18). The label and `alpha` have no part in what is booked.
pub fn book_survey(
    opening_st: i128,
    update: &GaussianUpdateResult,
    unit_cost_usd_per_st: ExactRatio,
    alpha: ExactRatio,
    revision: Option<&EstimateRevisionRecord>,
) -> Result<SurveyBook, AcctRefusal> {
    let label = classify_survey_residual(update.z_squared, alpha, None)?;
    let (posted_st, posted_cents) = match revision {
        None => (0, 0),
        Some(record) => {
            if update.posterior_mean.den() != 1 {
                return Err(AcctRefusal::money_or_ratio(
                    "a stock balance is in whole short tons",
                ));
            }
            let change = update.posterior_mean.num() - opening_st;
            let basis = record.posting_basis()?;
            let rule = RoundingRule::HalfEven;
            let cents =
                evaluate_survey_posting_gate(change, unit_cost_usd_per_st, Some(&basis), rule)?;
            (change, cents)
        }
    };
    let book_st = opening_st + posted_st;
    let book_cents = round_usd_to_cents(
        unit_cost_usd_per_st.checked_mul(ExactRatio::from_int(book_st))?,
        RoundingRule::HalfEven,
    )?;
    let payload = format!(
        r#"{{"book_cents":"{book_cents}","book_st":"{book_st}","schema":"fquarry.kat18.book.v1"}}"#
    );
    Ok(SurveyBook {
        label,
        posted_st,
        posted_cents,
        digest: blake3_wire_digest(payload.as_bytes()),
    })
}

/// Evaluate repeated small same-sign residuals for monitoring accumulation (KAT-AGG-18 req (d)).
pub fn classify_same_sign_series(
    residuals: &[i128],
    min_consecutive: usize,
) -> Option<EstimateDisposition> {
    if min_consecutive == 0 || residuals.len() < min_consecutive {
        return None;
    }
    let mut streak = 0usize;
    let mut last_sign = 0i8;
    for &r in residuals {
        let s = match r.cmp(&0) {
            Ordering::Greater => 1,
            Ordering::Less => -1,
            Ordering::Equal => 0,
        };
        if s != 0 && s == last_sign {
            streak += 1;
        } else if s != 0 {
            streak = 1;
            last_sign = s;
        } else {
            streak = 0;
            last_sign = 0;
        }
        if streak >= min_consecutive {
            return Some(EstimateDisposition::UnresolvedMonitor);
        }
    }
    None
}

// ============================================================================
// 5. Case & negative-control execution engine (exact canonical string matching)
// ============================================================================

/// Result of executing one GATE-ACCT-01 case against its fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseExecutionResult {
    pub case_id: String,
    pub step_id: String,
    pub cut: String,
    pub fixture_digest: WireDigest,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Result of executing one registered negative/mutated control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlResult {
    pub control_id: String,
    pub expected_refusal: String,
    pub actual_refusal: String,
    pub expected_exit: u8,
    pub actual_exit: u8,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

fn assert_eq_i128(
    case_id: &str,
    field: &str,
    actual: i128,
    expected: i128,
) -> Result<(), AcctRefusal> {
    if actual != expected {
        return Err(AcctRefusal::proof_failed(format!(
            "{case_id}.{field} mismatch: actual={actual}, expected={expected}"
        )));
    }
    Ok(())
}

fn assert_eq_ratio(
    case_id: &str,
    field: &str,
    actual: ExactRatio,
    expected: ExactRatio,
) -> Result<(), AcctRefusal> {
    if actual != expected {
        return Err(AcctRefusal::proof_failed(format!(
            "{case_id}.{field} mismatch: actual={actual}, expected={expected}"
        )));
    }
    Ok(())
}

fn assert_eq_bool(
    case_id: &str,
    field: &str,
    actual: bool,
    expected: bool,
) -> Result<(), AcctRefusal> {
    if actual != expected {
        return Err(AcctRefusal::proof_failed(format!(
            "{case_id}.{field} mismatch: actual={actual}, expected={expected}"
        )));
    }
    Ok(())
}

fn assert_eq_str(
    case_id: &str,
    field: &str,
    actual: &str,
    expected: &str,
) -> Result<(), AcctRefusal> {
    if actual != expected {
        return Err(AcctRefusal::proof_failed(format!(
            "{case_id}.{field} mismatch: actual=`{actual}`, expected=`{expected}`"
        )));
    }
    Ok(())
}

/// Execute one parsed `KatFixture` for `cut`, verifying every expected canonical value with zero tolerance.
pub fn run_case(fixture: &KatFixture, cut: &str) -> Result<CaseExecutionResult, AcctRefusal> {
    let summary_map: BTreeMap<String, serde_json::Value> = match fixture.step_id.as_str() {
        "kat-agg-01" => exec_kat_01(fixture)?,
        "kat-agg-02" => exec_kat_02(fixture)?,
        "kat-agg-03" => exec_kat_03(fixture)?,
        "kat-agg-04" => exec_kat_04(fixture)?,
        "kat-agg-05" => exec_kat_05(fixture)?,
        "kat-agg-06" => exec_kat_06(fixture)?,
        "kat-agg-07" => exec_kat_07(fixture)?,
        "kat-agg-08" => exec_kat_08(fixture)?,
        "kat-agg-09" => exec_kat_09(fixture)?,
        "kat-agg-10" => exec_kat_10(fixture)?,
        "kat-agg-11" => exec_kat_11(fixture)?,
        "kat-agg-12" => exec_kat_12(fixture)?,
        "kat-agg-13" => exec_kat_13(fixture)?,
        "kat-agg-14" => exec_kat_14(fixture)?,
        "kat-agg-15" => exec_kat_15(fixture)?,
        "kat-agg-18" => exec_kat_18(fixture)?,
        other => {
            return Err(AcctRefusal::proof_failed(format!(
                "unknown GATE-ACCT-01 step_id `{other}`"
            )));
        }
    };

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        case_id: &'a str,
        cut: &'a str,
        fixture_digest: &'a str,
        outputs: &'a BTreeMap<String, serde_json::Value>,
        step_id: &'a str,
        synthetic: bool,
    }
    let payload = CanonicalCaseOutput {
        case_id: &fixture.case_id,
        cut,
        fixture_digest: fixture.raw_digest.as_str(),
        outputs: &summary_map,
        step_id: &fixture.step_id,
        synthetic: fixture.synthetic,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| AcctRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| AcctRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(CaseExecutionResult {
        case_id: fixture.case_id.clone(),
        step_id: fixture.step_id.clone(),
        cut: cut.to_string(),
        fixture_digest: fixture.raw_digest.clone(),
        canonical_output_json,
        output_digest,
    })
}

fn j_str(v: impl ToString) -> serde_json::Value {
    serde_json::Value::String(v.to_string())
}

fn j_ratio(r: ExactRatio) -> serde_json::Value {
    serde_json::json!({ "num": r.num().to_string(), "den": r.den().to_string() })
}

fn exec_kat_01(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let qty = get_i128_str(inp, "qty_st")?;
    let fob_price = get_i128_str(inp, "fob_price_cents_per_st")?;
    let billed_rate = get_i128_str(inp, "billed_delivery_cents_per_st")?;
    let carrier_rate = get_i128_str(inp, "carrier_cost_cents_per_st")?;
    let tx_rate = get_ratio(inp, "tx_rate")?;
    let ca_rate = get_ratio(inp, "ca_rate")?;
    let product_cents = qty * fob_price;
    let billed_cents = qty * billed_rate;
    let carrier_cents = qty * carrier_rate;

    // Bind §25.4 policy mirrors
    let _leg_class = FreightLegClass::ThirdPartyCarrierSeparatelyStated;
    let _tax_prop = TaxPropertyId(get_str(inp, "tax_property_id")?.to_string());
    let _cust_proj = CustomerProjectId(get_str(inp, "customer_project_id")?.to_string());

    let main_res = compute_freight_and_sales_tax(
        qty,
        product_cents,
        billed_cents,
        carrier_cents,
        tx_rate,
        ca_rate,
        f.rounding_rule,
    )?;
    assert_eq_i128(
        &f.case_id,
        "principal_revenue_cents",
        main_res.principal_revenue_cents,
        get_i128_str(exp, "principal_revenue_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "principal_product_rev_4010_cents",
        product_cents,
        get_i128_str(exp, "principal_product_rev_4010_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "principal_freight_rev_4020_cents",
        billed_cents,
        get_i128_str(exp, "principal_freight_rev_4020_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "principal_carrier_cost_5020_cents",
        carrier_cents,
        get_i128_str(exp, "principal_carrier_cost_5020_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "agent_net_revenue_cents",
        main_res.agent_net_revenue_cents,
        get_i128_str(exp, "agent_net_revenue_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "agent_freight_spread_4025_cents",
        billed_cents - carrier_cents,
        get_i128_str(exp, "agent_freight_spread_4025_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "contribution_after_freight_cents",
        main_res.contribution_after_freight_cents,
        get_i128_str(exp, "contribution_after_freight_cents")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "freight_adjusted_asp_usd_per_st",
        main_res.freight_adjusted_asp,
        get_ratio(exp, "freight_adjusted_asp_usd_per_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "principal_rev_per_st",
        main_res.principal_rev_per_st,
        get_ratio(exp, "principal_rev_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "tx_base_cents",
        main_res.tx_base_cents,
        get_i128_str(exp, "tx_base_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "tx_tax_cents",
        main_res.tx_tax_cents,
        get_i128_str(exp, "tx_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ca_base_cents",
        main_res.ca_base_cents,
        get_i128_str(exp, "ca_base_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ca_tax_cents",
        main_res.ca_tax_cents,
        get_i128_str(exp, "ca_tax_cents")?,
    )?;

    // CA floor control
    let floor_billed = get_i128_str(inp, "floor_billed_freight_cents")?;
    let floor_carrier = get_i128_str(inp, "floor_carrier_cost_cents")?;
    let floor_res = compute_freight_and_sales_tax(
        qty,
        product_cents,
        floor_billed,
        floor_carrier,
        tx_rate,
        ca_rate,
        f.rounding_rule,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ca_floor_base_cents",
        floor_res.ca_base_cents,
        get_i128_str(exp, "ca_floor_base_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ca_floor_tax_cents",
        floor_res.ca_tax_cents,
        get_i128_str(exp, "ca_floor_tax_cents")?,
    )?;

    // Reg. 1628 (c)(7) & (c)(5)
    let c7 = compute_ca_reg1628_measure(
        get_i128_str(inp, "c7_invoice_gross_cents")?,
        get_i128_str(inp, "c7_separate_actual_freight_cents")?,
        get_i128_str(inp, "c7_carrier_cost_cents")?,
        true,
    )?;
    let c5_deliv = get_i128_str(inp, "c5_delivered_total_cents")?;
    let c5_frt = get_i128_str(inp, "c5_freight_cents")?;
    let c5_ship = compute_ca_reg1628_measure(c5_deliv, c5_frt, c5_frt, true)?;
    let c5_dest = compute_ca_reg1628_measure(c5_deliv, c5_frt, c5_frt, false)?;
    assert_eq_i128(
        &f.case_id,
        "reg1628_c7_measure_cents",
        c7,
        get_i128_str(exp, "reg1628_c7_measure_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "reg1628_c5_shipment_measure_cents",
        c5_ship,
        get_i128_str(exp, "reg1628_c5_shipment_measure_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "reg1628_c5_destination_measure_cents",
        c5_dest,
        get_i128_str(exp, "reg1628_c5_destination_measure_cents")?,
    )?;

    // TX authority rounding tie ($20.625 -> $20.63)
    let tx_tie_usd = get_ratio(inp, "tx_tie_exact_usd")?;
    let tx_rule = RoundingRule::from_id(get_str(inp, "tx_rounding_policy")?)?;
    let tx_tie_cents = round_usd_to_cents(tx_tie_usd, tx_rule)?;
    assert_eq_i128(
        &f.case_id,
        "tx_tie_cents",
        tx_tie_cents,
        get_i128_str(exp, "tx_tie_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "agent_net_revenue_cents".into(),
        j_str(main_res.agent_net_revenue_cents),
    );
    out.insert("ca_base_cents".into(), j_str(main_res.ca_base_cents));
    out.insert("ca_floor_base_cents".into(), j_str(floor_res.ca_base_cents));
    out.insert("ca_floor_tax_cents".into(), j_str(floor_res.ca_tax_cents));
    out.insert("ca_tax_cents".into(), j_str(main_res.ca_tax_cents));
    out.insert(
        "freight_adjusted_asp".into(),
        j_ratio(main_res.freight_adjusted_asp),
    );
    out.insert(
        "principal_carrier_cost_5020_cents".into(),
        j_str(carrier_cents),
    );
    out.insert(
        "principal_revenue_cents".into(),
        j_str(main_res.principal_revenue_cents),
    );
    out.insert(
        "reg1628_c5_destination_measure_cents".into(),
        j_str(c5_dest),
    );
    out.insert("reg1628_c5_shipment_measure_cents".into(), j_str(c5_ship));
    out.insert("reg1628_c7_measure_cents".into(), j_str(c7));
    out.insert("tx_tax_cents".into(), j_str(main_res.tx_tax_cents));
    out.insert("tx_tie_cents".into(), j_str(tx_tie_cents));
    Ok(out)
}

fn exec_kat_02(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let pool = get_i128_str(inp, "joint_pool_cents")?;
    let loadout = get_i128_str(inp, "screenings_loadout_cents_per_st")?;
    let slate = inp
        .get("slate")
        .and_then(TomlValue::as_array)
        .ok_or_else(|| AcctRefusal::proof_failed("KAT-AGG-02 missing `inputs.slate`"))?;

    let mut rsv_weights = Vec::with_capacity(slate.len());
    let mut phys_weights = Vec::with_capacity(slate.len());
    let mut main_rsv_weights = Vec::new();
    let mut qtys = Vec::with_capacity(slate.len());
    let mut prices = Vec::with_capacity(slate.len());
    let mut total_sv = 0i128;
    let mut salable_tons = 0i128;
    let mut screenings_idx = None;
    let mut waste_idx = None;

    for (idx, item) in slate.iter().enumerate() {
        let t = item
            .as_table()
            .ok_or_else(|| AcctRefusal::proof_failed("slate item must be table"))?;
        let qty = get_i128_str(t, "qty_st")?;
        let price = get_i128_str(t, "price_cents_per_st")?;
        let is_byprod = get_bool(t, "is_byproduct")?;
        let is_waste = get_bool(t, "is_waste")?;
        let sv = qty * price;
        total_sv += sv;
        qtys.push(qty);
        prices.push(price);
        if is_waste {
            rsv_weights.push(0u128);
            phys_weights.push(0u128);
            waste_idx = Some(idx);
        } else {
            salable_tons += qty;
            rsv_weights.push(sv as u128);
            phys_weights.push(qty as u128);
            if is_byprod {
                screenings_idx = Some(idx);
            } else {
                main_rsv_weights.push(sv as u128);
            }
        }
    }

    assert_eq_i128(
        &f.case_id,
        "total_sales_value_cents",
        total_sv,
        get_i128_str(exp, "total_sales_value_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "salable_tons_st",
        salable_tons,
        get_i128_str(exp, "salable_tons_st")?,
    )?;

    let rsv_alloc = allocate_largest_remainder(pool, &rsv_weights)?;
    let exp_rsv = get_i128_str_vec(exp, "rsv_cents")?;
    if rsv_alloc != exp_rsv {
        return Err(AcctRefusal::proof_failed(format!(
            "KAT-AGG-02 RSV mismatch: actual={rsv_alloc:?}, expected={exp_rsv:?}"
        )));
    }
    assert_eq_i128(&f.case_id, "rsv_sum", rsv_alloc.iter().sum(), pool)?;

    // Exact unit costs & margin
    let pool_usd = ExactRatio::new(pool, 100)?;
    let sv_usd = ExactRatio::new(total_sv, 100)?;
    let uc_keys = [
        "rsv_unit_cost_57",
        "rsv_unit_cost_8",
        "rsv_unit_cost_base",
        "rsv_unit_cost_screenings",
    ];
    for (idx, key) in uc_keys.iter().enumerate() {
        let p_usd = ExactRatio::new(prices[idx], 100)?;
        let uc = pool_usd.checked_mul(p_usd)?.checked_div(sv_usd)?;
        assert_eq_ratio(&f.case_id, key, uc, get_ratio(exp, key)?)?;
    }
    let margin = ExactRatio::from_int(1).checked_sub(pool_usd.checked_div(sv_usd)?)?;
    assert_eq_ratio(
        &f.case_id,
        "rsv_margin_ratio",
        margin,
        get_ratio(exp, "rsv_margin_ratio")?,
    )?;

    let phys_uc = pool_usd.checked_div(ExactRatio::from_int(salable_tons))?;
    assert_eq_ratio(
        &f.case_id,
        "physical_unit_cost",
        phys_uc,
        get_ratio(exp, "physical_unit_cost")?,
    )?;
    let phys_alloc = allocate_largest_remainder(pool, &phys_weights)?;
    let exp_phys = get_i128_str_vec(exp, "physical_cents")?;
    if phys_alloc != exp_phys {
        return Err(AcctRefusal::proof_failed(format!(
            "KAT-AGG-02 physical mismatch: actual={phys_alloc:?}, expected={exp_phys:?}"
        )));
    }
    assert_eq_i128(&f.case_id, "phys_sum", phys_alloc.iter().sum(), pool)?;

    let s_idx =
        screenings_idx.ok_or_else(|| AcctRefusal::proof_failed("missing screenings row"))?;
    let w_idx = waste_idx.ok_or_else(|| AcctRefusal::proof_failed("missing waste row"))?;
    assert_eq_i128(
        &f.case_id,
        "waste_rsv",
        rsv_alloc[w_idx],
        get_i128_str(exp, "waste_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "waste_phys",
        phys_alloc[w_idx],
        get_i128_str(exp, "waste_cents")?,
    )?;

    let screenings_nrv = qtys[s_idx] * (prices[s_idx] - loadout);
    let writedown = phys_alloc[s_idx] - screenings_nrv;
    assert_eq_i128(
        &f.case_id,
        "screenings_nrv_cents",
        screenings_nrv,
        get_i128_str(exp, "screenings_nrv_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "physical_screenings_writedown_cents",
        writedown,
        get_i128_str(exp, "physical_screenings_writedown_cents")?,
    )?;

    let byprod_rem_pool = pool - screenings_nrv;
    let byprod_main = allocate_largest_remainder(byprod_rem_pool, &main_rsv_weights)?;
    let exp_byprod = get_i128_str_vec(exp, "byproduct_main_cents")?;
    if byprod_main != exp_byprod {
        return Err(AcctRefusal::proof_failed(format!(
            "KAT-AGG-02 byproduct mismatch: actual={byprod_main:?}, expected={exp_byprod:?}"
        )));
    }
    assert_eq_i128(
        &f.case_id,
        "byproduct_total_sum",
        byprod_main.iter().sum::<i128>() + screenings_nrv,
        pool,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "byproduct_main_cents".into(),
        serde_json::json!(byprod_main.iter().map(i128::to_string).collect::<Vec<_>>()),
    );
    out.insert(
        "physical_cents".into(),
        serde_json::json!(phys_alloc.iter().map(i128::to_string).collect::<Vec<_>>()),
    );
    out.insert(
        "physical_screenings_writedown_cents".into(),
        j_str(writedown),
    );
    out.insert(
        "rsv_cents".into(),
        serde_json::json!(rsv_alloc.iter().map(i128::to_string).collect::<Vec<_>>()),
    );
    out.insert(
        "rsv_unit_cost_57".into(),
        j_ratio(
            pool_usd
                .checked_mul(ExactRatio::new(prices[0], 100)?)?
                .checked_div(sv_usd)?,
        ),
    );
    out.insert("screenings_nrv_cents".into(), j_str(screenings_nrv));
    Ok(out)
}

fn exec_kat_03(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let fixed = get_i128_str(inp, "fixed_overhead_cents")?;
    let normal = get_i128_str(inp, "normal_capacity_st")?;
    let band_low = get_i128_str(inp, "normal_band_low_st")?;
    let low = compute_overhead_absorption(
        fixed,
        normal,
        band_low,
        get_i128_str(inp, "actual_low_st")?,
        f.rounding_rule,
    )?;
    let in_band = compute_overhead_absorption(
        fixed,
        normal,
        band_low,
        get_i128_str(inp, "actual_in_band_st")?,
        f.rounding_rule,
    )?;
    let above = compute_overhead_absorption(
        fixed,
        normal,
        band_low,
        get_i128_str(inp, "actual_above_normal_st")?,
        f.rounding_rule,
    )?;

    assert_eq_ratio(
        &f.case_id,
        "exact_rate_usd_per_st",
        low.exact_rate_usd_per_st,
        get_ratio(exp, "exact_rate_usd_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "low_absorbed_cents",
        low.absorbed_cents,
        get_i128_str(exp, "low_absorbed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "low_abnormal_idle_5050_cents",
        low.abnormal_idle_cents,
        get_i128_str(exp, "low_abnormal_idle_5050_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "low_total_cents",
        low.absorbed_cents + low.abnormal_idle_cents,
        get_i128_str(exp, "low_total_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "in_band_absorbed_cents",
        in_band.absorbed_cents,
        get_i128_str(exp, "in_band_absorbed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "in_band_abnormal_cents",
        in_band.abnormal_idle_cents,
        get_i128_str(exp, "in_band_abnormal_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "above_normal_absorbed_cents",
        above.absorbed_cents,
        get_i128_str(exp, "above_normal_absorbed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "above_normal_abnormal_cents",
        above.abnormal_idle_cents,
        get_i128_str(exp, "above_normal_abnormal_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "above_normal_absorbed_cents".into(),
        j_str(above.absorbed_cents),
    );
    out.insert(
        "exact_rate_usd_per_st".into(),
        j_ratio(low.exact_rate_usd_per_st),
    );
    out.insert(
        "in_band_absorbed_cents".into(),
        j_str(in_band.absorbed_cents),
    );
    out.insert(
        "low_abnormal_idle_5050_cents".into(),
        j_str(low.abnormal_idle_cents),
    );
    out.insert("low_absorbed_cents".into(), j_str(low.absorbed_cents));
    Ok(out)
}

fn exec_kat_04(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let book_close = get_i128_str(inp, "opening_st")? + get_i128_str(inp, "production_st")?
        - get_i128_str(inp, "shipments_st")?
        - get_i128_str(inp, "internal_use_st")?;
    let survey_r = ExactRatio::from_int(get_i128_str(inp, "survey_volume_yd3")?)
        .checked_mul(get_ratio(inp, "density_st_per_yd3")?)?;
    if survey_r.den() != 1 {
        return Err(AcctRefusal::proof_failed(
            "KAT-AGG-04 survey must be integer st",
        ));
    }
    let survey_st = survey_r.num();
    let variance_st = survey_st - book_close;
    let unc = get_ratio(inp, "density_uncertainty_ratio")?;
    let band_lo = survey_r.checked_mul(ExactRatio::from_int(1).checked_sub(unc)?)?;
    let band_hi = survey_r.checked_mul(ExactRatio::from_int(1).checked_add(unc)?)?;
    let book_r = ExactRatio::from_int(book_close);
    let inside = book_r >= band_lo && book_r <= band_hi;

    let exact_rate = get_ratio(inp, "exact_rate_usd_per_st")?;
    let exact_unrounded = exact_rate.checked_mul(ExactRatio::from_int(variance_st))?;
    let exact_adj = round_usd_to_cents(exact_unrounded, f.rounding_rule)?;
    let lot_rate = ExactRatio::new(
        get_i128_str(inp, "kat02_lot_cost_cents")?,
        (get_i128_str(inp, "kat02_lot_qty_st")? as u128) * 100,
    )?;
    let lot_adj = round_usd_to_cents(
        lot_rate.checked_mul(ExactRatio::from_int(variance_st))?,
        f.rounding_rule,
    )?;
    let literal_rate = get_ratio(inp, "literal_rate_usd_per_st")?;
    let literal_adj = round_usd_to_cents(
        literal_rate.checked_mul(ExactRatio::from_int(variance_st))?,
        f.rounding_rule,
    )?;
    let gap = exact_adj - literal_adj;

    // G-ACCT-1 gate: no SurveyPostingBasis -> FQUARRY-REF-853 (exit 3), zero automatic plug.
    let no_basis = evaluate_survey_posting_gate(variance_st, exact_rate, None, f.rounding_rule);
    let auto_plug = *no_basis.as_ref().unwrap_or(&0);
    let no_basis_err = no_basis
        .err()
        .ok_or_else(|| AcctRefusal::proof_failed("KAT-AGG-04 missing basis must refuse 853"))?;
    if no_basis_err.code != FQUARRY_REF_853 || no_basis_err.exit_code != FQUARRY_REF_853_EXIT {
        return Err(AcctRefusal::proof_failed(format!(
            "expected FQUARRY-REF-853 exit 3, got {no_basis_err}"
        )));
    }
    let corr_qty = get_i128_str(inp, "supported_correction_qty_st")?;
    let corr_basis = SurveyPostingBasis::SupportedCorrection(
        get_str(inp, "supported_correction_ref")?.to_string(),
    );
    let corr_cents =
        evaluate_survey_posting_gate(corr_qty, exact_rate, Some(&corr_basis), f.rounding_rule)?;

    assert_eq_i128(
        &f.case_id,
        "book_close_st",
        book_close,
        get_i128_str(exp, "book_close_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "survey_st",
        survey_st,
        get_i128_str(exp, "survey_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "variance_st",
        variance_st,
        get_i128_str(exp, "variance_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "noise_band_low_st",
        band_lo,
        get_ratio(exp, "noise_band_low_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "noise_band_high_st",
        band_hi,
        get_ratio(exp, "noise_band_high_st")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "inside_noise_band",
        inside,
        get_bool(exp, "inside_noise_band")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "exact_unrounded_usd",
        exact_unrounded,
        get_ratio(exp, "exact_unrounded_usd")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "exact_adjustment_cents",
        exact_adj,
        get_i128_str(exp, "exact_adjustment_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "lot_cost_adjustment_cents",
        lot_adj,
        get_i128_str(exp, "lot_cost_adjustment_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "literal_adjustment_cents",
        literal_adj,
        get_i128_str(exp, "literal_adjustment_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "early_rounding_gap_cents",
        gap,
        get_i128_str(exp, "early_rounding_gap_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "auto_plug_cents",
        auto_plug,
        get_i128_str(exp, "auto_plug_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "supported_correction_cents",
        corr_cents,
        get_i128_str(exp, "supported_correction_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("auto_plug_cents".into(), j_str(auto_plug));
    out.insert("book_close_st".into(), j_str(book_close));
    out.insert("early_rounding_gap_cents".into(), j_str(gap));
    out.insert("exact_adjustment_cents".into(), j_str(exact_adj));
    out.insert("literal_adjustment_cents".into(), j_str(literal_adj));
    out.insert("lot_cost_adjustment_cents".into(), j_str(lot_adj));
    out.insert("supported_correction_cents".into(), j_str(corr_cents));
    out.insert("survey_st".into(), j_str(survey_st));
    out.insert("variance_st".into(), j_str(variance_st));
    Ok(out)
}

fn exec_kat_05(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let prod_id = get_str(inp, "production_cost_id")?;
    let dev_id = get_str(inp, "development_cost_id")?;
    check_stripping_phase_identity(&[prod_id], &[dev_id])?;

    let prod_rate = ExactRatio::new(
        get_i128_str(inp, "production_overburden_cents")?,
        (get_i128_str(inp, "production_tons_st")? as u128) * 100,
    )?;
    let dev_rate = ExactRatio::new(
        get_i128_str(inp, "development_stripping_cents")?,
        (get_i128_str(inp, "development_uncovered_st")? as u128) * 100,
    )?;
    let prod_cents = round_usd_to_cents(prod_rate, f.rounding_rule)?;
    let dev_cents = round_usd_to_cents(dev_rate, f.rounding_rule)?;

    assert_eq_ratio(
        &f.case_id,
        "production_rate_usd_per_st",
        prod_rate,
        get_ratio(exp, "production_rate_usd_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "production_rate_cents_per_st",
        prod_cents,
        get_i128_str(exp, "production_rate_cents_per_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "development_rate_usd_per_st",
        dev_rate,
        get_ratio(exp, "development_rate_usd_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "development_rate_cents_per_st",
        dev_cents,
        get_i128_str(exp, "development_rate_cents_per_st")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("development_rate_usd_per_st".into(), j_ratio(dev_rate));
    out.insert("production_rate_usd_per_st".into(), j_ratio(prod_rate));
    Ok(out)
}

fn exec_kat_06(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let init_basis = get_i128_str(inp, "initial_basis_cents")?;
    let init_res = get_i128_str(inp, "initial_reserves_st")?;
    let h1_sold = get_i128_str(inp, "h1_sold_st")?;
    let rev_delta = get_i128_str(inp, "jul1_revision_delta_st")?;
    let h2_sold = get_i128_str(inp, "h2_sold_st")?;
    let inv_build = get_i128_str(inp, "inventory_build_st")?;

    let sched = compute_prospective_depletion(
        init_basis,
        init_res,
        &[h1_sold, h2_sold],
        0,
        rev_delta,
        f.rounding_rule,
    )?;
    let h1_dep = sched.period_depletion_cents[0];
    let h2_dep = sched.period_depletion_cents[1];
    let inv_dep = round_usd_to_cents(
        sched
            .pre_revision_rate_usd
            .checked_mul(ExactRatio::from_int(inv_build))?,
        f.rounding_rule,
    )?;

    assert_eq_ratio(
        &f.case_id,
        "h1_rate_usd_per_st",
        sched.pre_revision_rate_usd,
        get_ratio(exp, "h1_rate_usd_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "h1_depletion_cents",
        h1_dep,
        get_i128_str(exp, "h1_depletion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "remaining_basis_cents",
        init_basis - h1_dep,
        get_i128_str(exp, "remaining_basis_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "remaining_reserves_st",
        init_res - h1_sold + rev_delta,
        get_i128_str(exp, "remaining_reserves_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "h2_rate_usd_per_st",
        sched.post_revision_rate_usd,
        get_ratio(exp, "h2_rate_usd_per_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "h2_depletion_cents",
        h2_dep,
        get_i128_str(exp, "h2_depletion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "full_year_depletion_cents",
        sched.total_depletion_cents,
        get_i128_str(exp, "full_year_depletion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "h1_unchanged_after_revision_cents",
        h1_dep,
        get_i128_str(exp, "h1_unchanged_after_revision_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "units_produced_inventory_depletion_cents",
        inv_dep,
        get_i128_str(exp, "units_produced_inventory_depletion_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "full_year_depletion_cents".into(),
        j_str(sched.total_depletion_cents),
    );
    out.insert("h1_depletion_cents".into(), j_str(h1_dep));
    out.insert(
        "h1_rate_usd_per_st".into(),
        j_ratio(sched.pre_revision_rate_usd),
    );
    out.insert("h2_depletion_cents".into(), j_str(h2_dep));
    out.insert(
        "h2_rate_usd_per_st".into(),
        j_ratio(sched.post_revision_rate_usd),
    );
    out.insert(
        "units_produced_inventory_depletion_cents".into(),
        j_str(inv_dep),
    );
    Ok(out)
}

fn exec_kat_07(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let _prop = TaxPropertyId(get_str(inp, "tax_property_id")?.to_string());
    let gross_sales = get_i128_str(inp, "fob_tons_st")? * get_i128_str(inp, "fob_price_cents")?
        + get_i128_str(inp, "delivered_tons_st")? * get_i128_str(inp, "delivered_price_cents")?;
    let transport = get_i128_str(inp, "delivered_tons_st")?
        * get_i128_str(inp, "purchased_freight_cents_per_st")?;
    let royalties = get_i128_str(inp, "royalties_cents")?;
    let gross_income = gross_sales - transport - royalties;

    let cost_dep = round_exact_cents(
        ExactRatio::new(
            get_i128_str(inp, "cost_basis_cents")?,
            get_i128_str(inp, "total_reserves_st")? as u128,
        )?
        .checked_mul(ExactRatio::from_int(get_i128_str(inp, "tons_sold_st")?))?,
        f.rounding_rule,
    )?;
    let agg_rate = get_ratio(inp, "aggregate_pct_rate")?;
    let non_agg_rate = get_ratio(inp, "non_aggregate_pct_rate")?;
    let cap_rate = get_ratio(inp, "taxable_cap_rate")?;

    let base_costs = get_i128_str(inp, "base_mining_costs_cents")?;
    let (base_pct, base_cap, base_allowed) = compute_irc_613_depletion(
        gross_income,
        base_costs,
        cost_dep,
        agg_rate,
        cap_rate,
        false,
        true,
        f.rounding_rule,
    )?;
    let (non_agg_pct, _, non_agg_allowed) = compute_irc_613_depletion(
        gross_income,
        base_costs,
        cost_dep,
        non_agg_rate,
        cap_rate,
        true,
        true,
        f.rounding_rule,
    )?;
    let (_, _, weak_allowed) = compute_irc_613_depletion(
        gross_income,
        get_i128_str(inp, "weak_mining_costs_cents")?,
        cost_dep,
        agg_rate,
        cap_rate,
        false,
        true,
        f.rounding_rule,
    )?;
    let (_, _, zero_cap_allowed) = compute_irc_613_depletion(
        gross_income,
        get_i128_str(inp, "zero_cap_mining_costs_cents")?,
        cost_dep,
        agg_rate,
        cap_rate,
        false,
        true,
        f.rounding_rule,
    )?;
    let cfr_exact = ExactRatio::from_int(get_i128_str(inp, "cfr_gross_dollars")?).checked_mul(
        ExactRatio::new(
            get_i128_str(inp, "cfr_mining_costs")?,
            get_i128_str(inp, "cfr_total_costs")? as u128,
        )?,
    )?;
    let cfr_cents = round_usd_to_cents(cfr_exact, f.rounding_rule)?;
    let diag_etr = round_exact_cents(
        ExactRatio::from_int(base_allowed - cost_dep)
            .checked_mul(get_ratio(inp, "diagnostic_etr_rate")?)?,
        f.rounding_rule,
    )?;

    assert_eq_i128(
        &f.case_id,
        "gross_sales_cents",
        gross_sales,
        get_i128_str(exp, "gross_sales_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "purchased_transport_cents",
        transport,
        get_i128_str(exp, "purchased_transport_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "gross_income_from_property_cents",
        gross_income,
        get_i128_str(exp, "gross_income_from_property_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_taxable_income_cents",
        gross_income - base_costs,
        get_i128_str(exp, "base_taxable_income_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_cap_cents",
        base_cap,
        get_i128_str(exp, "base_cap_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "cost_depletion_cents",
        cost_dep,
        get_i128_str(exp, "cost_depletion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_pct_depletion_cents",
        base_pct,
        get_i128_str(exp, "base_pct_depletion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_allowed_cents",
        base_allowed,
        get_i128_str(exp, "base_allowed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "non_agg_14pct_uncapped_cents",
        non_agg_pct,
        get_i128_str(exp, "non_agg_14pct_uncapped_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "non_agg_14pct_allowed_cents",
        non_agg_allowed,
        get_i128_str(exp, "non_agg_14pct_allowed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "weak_year_allowed_cents",
        weak_allowed,
        get_i128_str(exp, "weak_year_allowed_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "zero_cap_allowed_cents",
        zero_cap_allowed,
        get_i128_str(exp, "zero_cap_allowed_cents")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "cfr_example_exact_usd",
        cfr_exact,
        get_ratio(exp, "cfr_example_exact_usd")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "cfr_example_cents",
        cfr_cents,
        get_i128_str(exp, "cfr_example_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "diagnostic_etr_benefit_21pct_cents",
        diag_etr,
        get_i128_str(exp, "diagnostic_etr_benefit_21pct_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("base_allowed_cents".into(), j_str(base_allowed));
    out.insert("cfr_example_cents".into(), j_str(cfr_cents));
    out.insert("cost_depletion_cents".into(), j_str(cost_dep));
    out.insert(
        "gross_income_from_property_cents".into(),
        j_str(gross_income),
    );
    out.insert("non_agg_14pct_allowed_cents".into(), j_str(non_agg_allowed));
    out.insert("weak_year_allowed_cents".into(), j_str(weak_allowed));
    out.insert("zero_cap_allowed_cents".into(), j_str(zero_cap_allowed));
    Ok(out)
}

fn exec_kat_08(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let face = get_i128_str(inp, "face_cents")?;
    let rate = get_ratio(inp, "rate")?;
    let years = get_i128_int(inp, "years")? as u32;
    let rev_year = get_i128_int(inp, "revision_year")? as usize;
    let rev_face = get_i128_str(inp, "revision_face_cents")?;
    let rev_rate = get_ratio(inp, "revision_rate")?;
    let rev_years = get_i128_int(inp, "revision_years")? as u32;

    let base = compute_aro_schedule(face, rate, years, f.rounding_rule)?;
    let rev = compute_aro_schedule(rev_face, rev_rate, rev_years, f.rounding_rule)?;

    assert_eq_i128(
        &f.case_id,
        "initial_pv_cents",
        base.initial_pv_cents,
        get_i128_str(exp, "initial_pv_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year1_accretion_cents",
        base.year1_accretion_cents,
        get_i128_str(exp, "year1_accretion_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "straight_line_annual_charge_cents",
        base.straight_line_charge_cents,
        get_i128_str(exp, "straight_line_annual_charge_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year5_carrying_cents",
        base.cumulative_liabilities_cents[rev_year],
        get_i128_str(exp, "year5_carrying_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year20_liability_before_payment_cents",
        base.terminal_liability_before_payment_cents,
        get_i128_str(exp, "year20_liability_before_payment_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year20_liability_after_payment_cents",
        base.terminal_liability_after_payment_cents,
        get_i128_str(exp, "year20_liability_after_payment_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "cumulative_total_asset_charges_cents",
        base.total_asset_charges_cents,
        get_i128_str(exp, "cumulative_total_asset_charges_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year20_net_asset_cents",
        base.terminal_net_asset_cents,
        get_i128_str(exp, "year20_net_asset_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "revision_layer_pv_cents",
        rev.initial_pv_cents,
        get_i128_str(exp, "revision_layer_pv_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "revision_layer_year1_accretion_cents",
        rev.year1_accretion_cents,
        get_i128_str(exp, "revision_layer_year1_accretion_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "cumulative_total_asset_charges_cents".into(),
        j_str(base.total_asset_charges_cents),
    );
    out.insert("initial_pv_cents".into(), j_str(base.initial_pv_cents));
    out.insert(
        "revision_layer_pv_cents".into(),
        j_str(rev.initial_pv_cents),
    );
    out.insert(
        "revision_layer_year1_accretion_cents".into(),
        j_str(rev.year1_accretion_cents),
    );
    out.insert(
        "straight_line_annual_charge_cents".into(),
        j_str(base.straight_line_charge_cents),
    );
    out.insert(
        "year1_accretion_cents".into(),
        j_str(base.year1_accretion_cents),
    );
    out.insert(
        "year20_liability_before_payment_cents".into(),
        j_str(base.terminal_liability_before_payment_cents),
    );
    out.insert(
        "year20_net_asset_cents".into(),
        j_str(base.terminal_net_asset_cents),
    );
    out.insert(
        "year5_carrying_cents".into(),
        j_str(base.cumulative_liabilities_cents[rev_year]),
    );
    Ok(out)
}

fn exec_kat_09(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let rate = get_i128_str(inp, "rate_cents_per_st")?;
    let min_pay = get_i128_str(inp, "annual_minimum_cents")?;
    let window = get_i128_int(inp, "recoupment_window_years")?;

    let y1_earned = get_i128_str(inp, "year1_tons_st")? * rate;
    let y1_cash = y1_earned.max(min_pay);
    let y1_adv = (y1_cash - y1_earned).max(0);

    let y2_earned = get_i128_str(inp, "year2_tons_st")? * rate;
    let y2_eligible = (2 - 1) <= window;
    let y2_recoup = if y2_eligible {
        y1_adv.min((y2_earned - min_pay).max(0))
    } else {
        0
    };
    let y2_cash = (y2_earned - y2_recoup).max(0);

    let exp_year = get_i128_int(inp, "expired_check_year")?;
    let exp_earned = get_i128_str(inp, "expired_check_tons_st")? * rate;
    let exp_recoup = if (exp_year - 1) <= window {
        y1_adv.min((exp_earned - min_pay).max(0))
    } else {
        0
    };
    let exp_cash = (exp_earned - exp_recoup).max(0);

    assert_eq_i128(
        &f.case_id,
        "year1_earned_cents",
        y1_earned,
        get_i128_str(exp, "year1_earned_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year1_cash_cents",
        y1_cash,
        get_i128_str(exp, "year1_cash_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year1_advance_1710_cents",
        y1_adv,
        get_i128_str(exp, "year1_advance_1710_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year2_expense_cents",
        y2_earned,
        get_i128_str(exp, "year2_expense_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year2_recoup_cents",
        y2_recoup,
        get_i128_str(exp, "year2_recoup_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "year2_cash_cents",
        y2_cash,
        get_i128_str(exp, "year2_cash_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "expired_recoup_cents",
        exp_recoup,
        get_i128_str(exp, "expired_recoup_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "expired_cash_cents",
        exp_cash,
        get_i128_str(exp, "expired_cash_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("expired_recoup_cents".into(), j_str(exp_recoup));
    out.insert("year1_advance_1710_cents".into(), j_str(y1_adv));
    out.insert("year2_cash_cents".into(), j_str(y2_cash));
    out.insert("year2_expense_cents".into(), j_str(y2_earned));
    Ok(out)
}

fn exec_kat_10(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let _cust = CustomerProjectId(get_str(inp, "customer_project_id")?.to_string());
    let price = get_i128_str(inp, "list_price_cents_per_st")?;
    let rate = get_ratio(inp, "rebate_rate")?;
    let q1_gross = get_i128_str(inp, "q1_tons_st")? * price;
    let q1_liab = round_exact_cents(
        ExactRatio::from_int(q1_gross).checked_mul(rate)?,
        f.rounding_rule,
    )?;
    let q1_rev = q1_gross - q1_liab;
    let q3_cum_provision = round_exact_cents(
        ExactRatio::from_int(get_i128_str(inp, "q3_cumulative_tons_st")? * price)
            .checked_mul(rate)?,
        f.rounding_rule,
    )?;
    let q3_reversal = -q3_cum_provision;

    assert_eq_i128(
        &f.case_id,
        "q1_gross_cents",
        q1_gross,
        get_i128_str(exp, "q1_gross_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "q1_rebate_liability_cents",
        q1_liab,
        get_i128_str(exp, "q1_rebate_liability_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "q1_revenue_cents",
        q1_rev,
        get_i128_str(exp, "q1_revenue_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "q3_cumulative_reversal_cents",
        q3_reversal,
        get_i128_str(exp, "q3_cumulative_reversal_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("q1_rebate_liability_cents".into(), j_str(q1_liab));
    out.insert("q1_revenue_cents".into(), j_str(q1_rev));
    out.insert("q3_cumulative_reversal_cents".into(), j_str(q3_reversal));
    Ok(out)
}

fn exec_kat_11(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let xfer = get_i128_str(inp, "transferred_tons_st")?;
    let orig_cost = get_i128_str(inp, "original_cost_cents_per_st")?;
    let consumed = get_i128_str(inp, "consumed_tons_st")?;
    let remaining = get_i128_str(inp, "remaining_bin_tons_st")?;
    let base_p = get_i128_str(inp, "base_transfer_price_cents_per_st")?;
    let prices = get_i128_str_vec(inp, "mutation_prices_cents_per_st")?;

    let base = compute_intersegment_transfer(xfer, consumed, remaining, orig_cost, base_p)?;
    assert_eq_i128(
        &f.case_id,
        "base_seg_agg_revenue_cents",
        base.seg_agg_revenue_cents,
        get_i128_str(exp, "base_seg_agg_revenue_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_seg_agg_cogs_cents",
        base.seg_agg_cogs_cents,
        get_i128_str(exp, "base_seg_agg_cogs_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_seg_rmx_cogs_cents",
        base.seg_rmx_cogs_cents,
        get_i128_str(exp, "base_seg_rmx_cogs_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_elim_4015_cents",
        base.elim_revenue_4015_cents,
        get_i128_str(exp, "base_elim_4015_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "base_elim_unrealized_1360_cents",
        base.elim_unrealized_1360_cents,
        get_i128_str(exp, "base_elim_unrealized_1360_cents")?,
    )?;

    let exp_consumed = get_i128_str(exp, "consolidated_consumed_cost_cents")?;
    let exp_bin = get_i128_str(exp, "consolidated_bin_inventory_cents")?;
    let exp_cash = get_i128_str(exp, "external_cash_cents")?;
    for &p in &prices {
        let r = compute_intersegment_transfer(xfer, consumed, remaining, orig_cost, p)?;
        assert_eq_i128(
            &f.case_id,
            "consolidated_consumed_cost_cents",
            r.consolidated_consumed_cost_cents,
            exp_consumed,
        )?;
        assert_eq_i128(
            &f.case_id,
            "consolidated_bin_inventory_cents",
            r.consolidated_bin_inventory_cents,
            exp_bin,
        )?;
        assert_eq_i128(
            &f.case_id,
            "external_cash_cents",
            r.external_cash_cents,
            exp_cash,
        )?;
        if p == 1000 {
            assert_eq_i128(
                &f.case_id,
                "price10_elim_unrealized_1360_cents",
                r.elim_unrealized_1360_cents,
                get_i128_str(exp, "price10_elim_unrealized_1360_cents")?,
            )?;
        }
        if p == 3000 {
            assert_eq_i128(
                &f.case_id,
                "price30_elim_unrealized_1360_cents",
                r.elim_unrealized_1360_cents,
                get_i128_str(exp, "price30_elim_unrealized_1360_cents")?,
            )?;
        }
    }

    let mut out = BTreeMap::new();
    out.insert(
        "base_elim_4015_cents".into(),
        j_str(base.elim_revenue_4015_cents),
    );
    out.insert(
        "base_elim_unrealized_1360_cents".into(),
        j_str(base.elim_unrealized_1360_cents),
    );
    out.insert(
        "consolidated_bin_inventory_cents".into(),
        j_str(base.consolidated_bin_inventory_cents),
    );
    out.insert(
        "consolidated_consumed_cost_cents".into(),
        j_str(base.consolidated_consumed_cost_cents),
    );
    out.insert(
        "external_cash_cents".into(),
        j_str(base.external_cash_cents),
    );
    Ok(out)
}

fn exec_kat_12(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    if get_bool(inp, "policy_is_issuer_oracle")? {
        return Err(AcctRefusal::proof_failed(
            "KAT-AGG-12 reserve parameter must be declared policy, never an issuer percentage oracle",
        ));
    }
    let on_hand = get_i128_str(inp, "screenings_on_hand_st")?;
    let unit_cost = get_i128_str(inp, "unit_cost_cents_per_st")?;
    let avg_sales = (get_i128_str(inp, "prior_year1_sales_st")?
        + get_i128_str(inp, "prior_year2_sales_st")?)
        / 2;
    let excess = (on_hand - avg_sales).max(0);
    let param = get_ratio(inp, "policy_reserve_rate")?;
    let allowance = round_exact_cents(
        ExactRatio::from_int(excess * unit_cost).checked_mul(param)?,
        f.rounding_rule,
    )?;

    assert_eq_i128(
        &f.case_id,
        "two_year_avg_sales_st",
        avg_sales,
        get_i128_str(exp, "two_year_avg_sales_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "excess_tons_st",
        excess,
        get_i128_str(exp, "excess_tons_st")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "allowance_cents",
        allowance,
        get_i128_str(exp, "allowance_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("allowance_cents".into(), j_str(allowance));
    out.insert("excess_tons_st".into(), j_str(excess));
    out.insert(
        "policy_is_issuer_oracle".into(),
        serde_json::Value::Bool(false),
    );
    Ok(out)
}

fn exec_kat_13(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let consid = get_i128_str(inp, "consideration_cents")?;
    let rate = get_ratio(inp, "tax_rate")?;
    let fv_res = get_i128_str(inp, "fv_reserves_cents")?;
    let fv_plt = get_i128_str(inp, "fv_plant_cents")?;
    let fv_wc = get_i128_str(inp, "fv_working_capital_cents")?;
    let fv_aro = get_i128_str(inp, "fv_aro_cents")?;
    let fv_int = get_i128_str(inp, "fv_intangibles_cents")?;
    let tb_res = get_i128_str(inp, "tb_reserves_cents")?;
    let tb_plt = get_i128_str(inp, "tb_plant_cents")?;
    let tb_wc = get_i128_str(inp, "tb_working_capital_cents")?;
    let tb_aro = get_i128_str(inp, "tb_aro_cents")?;
    let tb_int = get_i128_str(inp, "tb_intangibles_cents")?;
    let aro_admitted = get_bool(inp, "aro_dta_admitted")?;

    let ident_pre_tax = fv_res + fv_plt + fv_wc + fv_aro + fv_int;
    // Deferred tax on fair value less tax basis: a liability on the assets, an asset on the ARO where admitted.
    let deferred = |[res, plt, wc, int, aro]: [i128; 5], admitted: bool| {
        let taxable = (fv_res - res) + (fv_plt - plt) + (fv_wc - wc) + (fv_int - int);
        let deductible = if admitted { aro - fv_aro } else { 0 };
        let tax = |cents: i128| {
            round_exact_cents(
                ExactRatio::from_int(cents).checked_mul(rate)?,
                f.rounding_rule,
            )
        };
        Ok::<_, AcctRefusal>((tax(taxable)?, tax(deductible)?))
    };
    let goodwill_at = |net_dtl: i128| consid - (ident_pre_tax - net_dtl);

    let carried_over = [tb_res, tb_plt, tb_wc, tb_int, tb_aro];
    let (gross_dtl, aro_dta) = deferred(carried_over, aro_admitted)?;
    let net_dtl = gross_dtl - aro_dta;
    let net_ident = ident_pre_tax - net_dtl;
    let goodwill = goodwill_at(net_dtl);
    // Controls: every tax basis stepped up to fair value; the carried-over bases without an admitted ARO asset.
    let stepped_up = [fv_res, fv_plt, fv_wc, fv_int, fv_aro];
    let (parity_dtl, parity_dta) = deferred(stepped_up, aro_admitted)?;
    let parity_net_dtl = parity_dtl - parity_dta;
    let parity_goodwill = goodwill_at(parity_net_dtl);
    let (no_aro_dtl, no_aro_dta) = deferred(carried_over, false)?;
    let no_aro_net_dtl = no_aro_dtl - no_aro_dta;
    let no_aro_goodwill = goodwill_at(no_aro_net_dtl);

    assert_eq_i128(
        &f.case_id,
        "identifiable_fv_before_tax_cents",
        ident_pre_tax,
        get_i128_str(exp, "identifiable_fv_before_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "gross_dtl_cents",
        gross_dtl,
        get_i128_str(exp, "gross_dtl_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "aro_dta_cents",
        aro_dta,
        get_i128_str(exp, "aro_dta_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "net_dtl_cents",
        net_dtl,
        get_i128_str(exp, "net_dtl_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "net_identifiable_assets_cents",
        net_ident,
        get_i128_str(exp, "net_identifiable_assets_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "goodwill_cents",
        goodwill,
        get_i128_str(exp, "goodwill_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "parity_net_dtl_cents",
        parity_net_dtl,
        get_i128_str(exp, "parity_net_dtl_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "parity_goodwill_cents",
        parity_goodwill,
        get_i128_str(exp, "parity_goodwill_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "no_aro_dta_net_dtl_cents",
        no_aro_net_dtl,
        get_i128_str(exp, "no_aro_dta_net_dtl_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "no_aro_dta_goodwill_cents",
        no_aro_goodwill,
        get_i128_str(exp, "no_aro_dta_goodwill_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("aro_dta_cents".into(), j_str(aro_dta));
    out.insert("goodwill_cents".into(), j_str(goodwill));
    out.insert("gross_dtl_cents".into(), j_str(gross_dtl));
    out.insert("net_dtl_cents".into(), j_str(net_dtl));
    out.insert("net_identifiable_assets_cents".into(), j_str(net_ident));
    out.insert("parity_goodwill_cents".into(), j_str(parity_goodwill));
    Ok(out)
}

fn exec_kat_14(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let pub_rule = RoundingRule::from_id(get_str(inp, "publisher_rounding")?)?;
    let tons_band = printed_value_interval(
        get_ratio(inp, "printed_tons_mt")?,
        get_ratio(inp, "tons_half_step_mt")?,
        get_i128_int(inp, "tons_decimal_places")? as u32,
        pub_rule,
    )?;
    let metrics = inp
        .get("metrics")
        .and_then(TomlValue::as_array)
        .ok_or_else(|| AcctRefusal::proof_failed("KAT-AGG-14 missing `inputs.metrics`"))?;

    let mut joint = tons_band;
    let mut fixed = tons_band;
    for item in metrics {
        let m = item
            .as_table()
            .ok_or_else(|| AcctRefusal::proof_failed("metric must be table"))?;
        let n = get_ratio(m, "printed_numerator_m")?;
        let eps = get_ratio(m, "numerator_eps_m")?;
        let n_dp = get_i128_int(m, "numerator_decimal_places")? as u32;
        let p = get_ratio(m, "printed_rate_per_ton")?;
        let delta = get_ratio(m, "rate_delta_per_ton")?;
        let p_dp = get_i128_int(m, "rate_decimal_places")? as u32;

        let n_band = printed_value_interval(n, eps, n_dp, pub_rule)?;
        let p_band = printed_value_interval(p, delta, p_dp, pub_rule)?;
        joint = joint.intersect(ratio_band_from_intervals(n_band, p_band)?);

        let n_exact = RationalInterval {
            lower: n,
            lower_inclusive: true,
            upper: n,
            upper_inclusive: true,
        };
        fixed = fixed.intersect(ratio_band_from_intervals(n_exact, p_band)?);
    }

    let accept_t = get_ratio(inp, "accept_tons_mt")?;
    let accept_cash_gp = get_ratio(inp, "accept_cash_gp_m")?;
    let fa_rev_n = ExactRatio::new(24_927, 5)?;
    let gp_n = ExactRatio::new(9_824, 5)?;
    let cash_gp_printed_n = ExactRatio::new(25_683, 10)?;
    let accept_fa_cents = round_usd_to_cents(fa_rev_n.checked_div(accept_t)?, pub_rule)?;
    let accept_gp_cents = round_usd_to_cents(gp_n.checked_div(accept_t)?, pub_rule)?;
    let accept_cash_rate_cents =
        round_usd_to_cents(accept_cash_gp.checked_div(accept_t)?, pub_rule)?;
    let accept_valid = joint.contains(accept_t)
        && accept_fa_cents == 2198
        && accept_gp_cents == 866
        && accept_cash_rate_cents == 1133;
    let reject_t = get_ratio(inp, "reject_tons_mt")?;
    let reject_valid = joint.contains(reject_t);
    let fixed_t = get_ratio(inp, "fixed_accept_tons_mt")?;
    let fixed_accept_valid = fixed.contains(fixed_t)
        && round_usd_to_cents(fa_rev_n.checked_div(fixed_t)?, pub_rule)? == 2198
        && round_usd_to_cents(gp_n.checked_div(fixed_t)?, pub_rule)? == 866
        && round_usd_to_cents(cash_gp_printed_n.checked_div(fixed_t)?, pub_rule)? == 1133;

    assert_eq_ratio(
        &f.case_id,
        "joint_lower",
        joint.lower,
        get_ratio(exp, "joint_lower")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "joint_lower_inclusive",
        joint.lower_inclusive,
        get_bool(exp, "joint_lower_inclusive")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "joint_upper",
        joint.upper,
        get_ratio(exp, "joint_upper")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "joint_upper_inclusive",
        joint.upper_inclusive,
        get_bool(exp, "joint_upper_inclusive")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "accept_226_784_valid",
        accept_valid,
        get_bool(exp, "accept_226_784_valid")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "reject_226_800_valid",
        reject_valid,
        get_bool(exp, "reject_226_800_valid")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "diagnostic_fixed_lower",
        fixed.lower,
        get_ratio(exp, "diagnostic_fixed_lower")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "diagnostic_fixed_upper",
        fixed.upper,
        get_ratio(exp, "diagnostic_fixed_upper")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "diagnostic_fixed_226_77_valid",
        fixed_accept_valid,
        get_bool(exp, "diagnostic_fixed_226_77_valid")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "accept_226_784_valid".into(),
        serde_json::Value::Bool(accept_valid),
    );
    out.insert("diagnostic_fixed_lower".into(), j_ratio(fixed.lower));
    out.insert("diagnostic_fixed_upper".into(), j_ratio(fixed.upper));
    out.insert("joint_lower".into(), j_ratio(joint.lower));
    out.insert("joint_upper".into(), j_ratio(joint.upper));
    out.insert(
        "reject_226_800_valid".into(),
        serde_json::Value::Bool(reject_valid),
    );
    Ok(out)
}

fn exec_kat_15(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let lot = get_str(inp, "lot_id")?;
    let lot_tons = get_i128_str(inp, "lot_tons_st")?;
    let mn_rate = get_i128_str(inp, "mn_rate_cents_per_st")?;
    let _prop = TaxPropertyId(get_str(inp, "tax_property_id")?.to_string());

    let mk_ev = |id: &str, kind: SeveranceEventKind, imposes: bool| SeveranceEvent {
        event_id: id.to_string(),
        lot_slice_id: lot.to_string(),
        quantity_tons: lot_tons,
        kind,
        county_imposition_known: true,
        county_imposes_tax: imposes,
        road_use_predicate_known: true,
    };

    // Ordinary branch
    let mut ord = SeveranceTriggerLedger::new();
    let ord_ext = ord.apply(
        &mk_ev("ord-1", SeveranceEventKind::Extract, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    let ord_rem = ord.apply(
        &mk_ev("ord-2", SeveranceEventKind::RemoveFromSite, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    let ord_sale_later = ord.apply(
        &mk_ev("ord-3", SeveranceEventKind::Sale, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ordinary_extraction_tax_cents",
        ord_ext,
        get_i128_str(exp, "ordinary_extraction_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ordinary_first_removal_or_sale_tax_cents",
        ord_rem,
        get_i128_str(exp, "ordinary_first_removal_or_sale_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "ordinary_second_trigger_zero",
        ord_sale_later,
        0,
    )?;

    // Reverse later event and replay -> +$0.00
    ord.reverse_later_event("ord-3");
    let replay_add = ord.apply(
        &mk_ev("ord-3", SeveranceEventKind::Sale, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    assert_eq_i128(
        &f.case_id,
        "replay_additional_tax_cents",
        replay_add,
        get_i128_str(exp, "replay_additional_tax_cents")?,
    )?;

    // Stockpile branch
    let mut sp = SeveranceTriggerLedger::new();
    let sp_move = sp.apply(
        &mk_ev("sp-1", SeveranceEventKind::PrivateMoveToStorage, true),
        SeveranceTrigger::FirstOfStockpileSaleRemovalOrUse,
        mn_rate,
    )?;
    let sp_use = sp.apply(
        &mk_ev("sp-2", SeveranceEventKind::FirstUseFromStockpile, true),
        SeveranceTrigger::FirstOfStockpileSaleRemovalOrUse,
        mn_rate,
    )?;
    assert_eq_i128(
        &f.case_id,
        "stockpile_private_storage_tax_cents",
        sp_move,
        get_i128_str(exp, "stockpile_private_storage_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "stockpile_first_use_tax_cents",
        sp_use,
        get_i128_str(exp, "stockpile_first_use_tax_cents")?,
    )?;

    // Contiguous footprint control
    let mut fp = SeveranceTriggerLedger::new();
    let fp_move = fp.apply(
        &mk_ev("fp-1", SeveranceEventKind::MoveToContiguousFootprint, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    let fp_beyond = fp.apply(
        &mk_ev("fp-2", SeveranceEventKind::RemoveFromSite, true),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    assert_eq_i128(
        &f.case_id,
        "footprint_contiguous_move_tax_cents",
        fp_move,
        get_i128_str(exp, "footprint_contiguous_move_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "footprint_beyond_removal_or_sale_tax_cents",
        fp_beyond,
        get_i128_str(exp, "footprint_beyond_removal_or_sale_tax_cents")?,
    )?;

    // Documented non-imposition -> $0.00
    let mut non_imp = SeveranceTriggerLedger::new();
    let non_imp_tax = non_imp.apply(
        &mk_ev("ni-1", SeveranceEventKind::RemoveFromSite, false),
        SeveranceTrigger::FirstOfTransportOrSale,
        mn_rate,
    )?;
    assert_eq_i128(
        &f.case_id,
        "documented_non_imposition_tax_cents",
        non_imp_tax,
        get_i128_str(exp, "documented_non_imposition_tax_cents")?,
    )?;

    // Rate arithmetic (MN st, MN yd3, OH st)
    let mn_st_tax = get_i128_str(inp, "mn_qty_st")? * mn_rate;
    let mn_yd3_tax = round_usd_to_cents(
        ExactRatio::from_int(get_i128_str(inp, "mn_qty_yd3")?)
            .checked_mul(get_ratio(inp, "mn_rate_usd_per_yd3")?)?,
        f.rounding_rule,
    )?;
    let oh_st_tax = get_i128_str(inp, "oh_qty_st")? * get_i128_str(inp, "oh_rate_cents_per_st")?;
    assert_eq_i128(
        &f.case_id,
        "mn_st_tax_cents",
        mn_st_tax,
        get_i128_str(exp, "mn_st_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "mn_yd3_tax_cents",
        mn_yd3_tax,
        get_i128_str(exp, "mn_yd3_tax_cents")?,
    )?;
    assert_eq_i128(
        &f.case_id,
        "oh_st_tax_cents",
        oh_st_tax,
        get_i128_str(exp, "oh_st_tax_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert(
        "documented_non_imposition_tax_cents".into(),
        j_str(non_imp_tax),
    );
    out.insert(
        "footprint_beyond_removal_or_sale_tax_cents".into(),
        j_str(fp_beyond),
    );
    out.insert("footprint_contiguous_move_tax_cents".into(), j_str(fp_move));
    out.insert("mn_st_tax_cents".into(), j_str(mn_st_tax));
    out.insert("mn_yd3_tax_cents".into(), j_str(mn_yd3_tax));
    out.insert("oh_st_tax_cents".into(), j_str(oh_st_tax));
    out.insert("ordinary_extraction_tax_cents".into(), j_str(ord_ext));
    out.insert(
        "ordinary_first_removal_or_sale_tax_cents".into(),
        j_str(ord_rem),
    );
    out.insert("replay_additional_tax_cents".into(), j_str(replay_add));
    out.insert("stockpile_first_use_tax_cents".into(), j_str(sp_use));
    out.insert("stockpile_private_storage_tax_cents".into(), j_str(sp_move));
    Ok(out)
}

fn exec_kat_18(f: &KatFixture) -> Result<BTreeMap<String, serde_json::Value>, AcctRefusal> {
    let inp = &f.inputs;
    let exp = &f.expected;
    let prior_mean = get_i128_str(inp, "prior_mean_st")?;
    let prior_sd = get_i128_str(inp, "prior_sd_st")?;
    let survey_mean = get_i128_str(inp, "survey_mean_st")?;
    let survey_sd = get_i128_str(inp, "survey_sd_st")?;
    let unit_cost = get_ratio(inp, "unit_cost_usd_per_st")?;

    let g = compute_gaussian_update(prior_mean, prior_sd, survey_mean, survey_sd)?;
    let alpha = get_ratio(inp, "alpha_default")?;
    let unapproved = book_survey(prior_mean, &g, unit_cost, alpha, None)?;
    let inside_noise = unapproved.label == AttributionDisposition::Unresolved;

    assert_eq_ratio(
        &f.case_id,
        "posterior_mean_st",
        g.posterior_mean,
        get_ratio(exp, "posterior_mean_st")?,
    )?;
    assert_eq_ratio(
        &f.case_id,
        "posterior_variance_st2",
        g.posterior_variance,
        get_ratio(exp, "posterior_variance_st2")?,
    )?;
    assert_eq_str(
        &f.case_id,
        "posterior_sd_rounded_2dp",
        &g.posterior_sd_2dp,
        get_str(exp, "posterior_sd_rounded_2dp")?,
    )?;
    assert_eq_str(
        &f.case_id,
        "z_score_rounded_3dp",
        &g.z_score_3dp,
        get_str(exp, "z_score_rounded_3dp")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "inside_noise",
        inside_noise,
        get_bool(exp, "inside_noise")?,
    )?;

    // (a) zero automatic physical spill, theft label, or plug
    assert_eq_i128(
        &f.case_id,
        "req_a_auto_spill_theft_plug_cents",
        unapproved.posted_cents,
        get_i128_str(exp, "req_a_auto_spill_theft_plug_cents")?,
    )?;

    // (b) controller-approved EstimateRevisionRecord retaining prior_method & raw observations
    let rev_record = EstimateRevisionRecord {
        estimate_id: get_str(inp, "estimate_id")?.to_string(),
        attribution_ref: get_str(inp, "attribution_ref")?.to_string(),
        prior_method: get_str(inp, "prior_method_ref")?.to_string(),
        new_method: get_str(inp, "new_method_ref")?.to_string(),
        evidence_sources: vec![
            format!("raw:prior_mean_st={prior_mean}:sd={prior_sd}"),
            format!("raw:survey_mean_st={survey_mean}:sd={survey_sd}"),
        ],
        uncertainty_support: get_str(inp, "uncertainty_support_ref")?.to_string(),
        materiality: get_str(inp, "materiality_ref")?.to_string(),
        controller_approval: get_str(inp, "controller_approval_ref")?.to_string(),
        affected_period: f.period.clone(),
        disposition: EstimateDisposition::EstimatedBalanceRevision,
    };
    let retains_prior_and_raw = !rev_record.prior_method.is_empty()
        && rev_record.evidence_sources.len() == 2
        && rev_record.evidence_sources[0].contains(&prior_mean.to_string())
        && rev_record.evidence_sources[1].contains(&survey_mean.to_string());
    assert_eq_str(
        &f.case_id,
        "req_b_revision_disposition",
        rev_record.disposition.as_str(),
        get_str(exp, "req_b_revision_disposition")?,
    )?;
    assert_eq_bool(
        &f.case_id,
        "req_b_retains_prior_method_and_raw_obs",
        retains_prior_and_raw,
        get_bool(exp, "req_b_retains_prior_method_and_raw_obs")?,
    )?;
    let without_approval = EstimateRevisionRecord {
        controller_approval: String::new(),
        ..rev_record.clone()
    };
    match book_survey(prior_mean, &g, unit_cost, alpha, Some(&without_approval)) {
        Err(refusal) if refusal.code == FQUARRY_REF_853 => {}
        other => {
            return Err(AcctRefusal::proof_failed(format!(
                "KAT-AGG-18 req (b): a revision without its approval gave {other:?}"
            )));
        }
    }

    // (c) statistically significant unidentified residual -> AnomalyUnattributed (never theft)
    let sig_res = get_i128_str(inp, "significant_unidentified_residual_st")?;
    let sig_g = compute_gaussian_update(prior_mean, prior_sd, prior_mean + sig_res, survey_sd)?;
    let req_c_disp = classify_survey_residual(sig_g.z_squared, alpha, None)?;
    assert_eq_str(
        &f.case_id,
        "req_c_significant_unidentified_disposition",
        req_c_disp.tag(),
        get_str(exp, "req_c_significant_unidentified_disposition")?,
    )?;

    // (d) repeated small same-sign residuals -> UnresolvedMonitor
    let series = get_i128_str_vec(inp, "same_sign_monitor_series_st")?;
    let min_consec = get_i128_int(inp, "monitor_min_consecutive_same_sign")? as usize;
    let req_d_disp = classify_same_sign_series(&series, min_consec).ok_or_else(|| {
        AcctRefusal::proof_failed("KAT-AGG-18 series failed to trigger UnresolvedMonitor")
    })?;
    assert_eq_str(
        &f.case_id,
        "req_d_repeated_same_sign_disposition",
        req_d_disp.as_str(),
        get_str(exp, "req_d_repeated_same_sign_disposition")?,
    )?;

    // (e) changing alpha with fixed evidence & policy produces zero book change
    let alpha_alt = get_ratio(inp, "alpha_alt")?;
    let revised = book_survey(prior_mean, &g, unit_cost, alpha, Some(&rev_record))?;
    let revised_alt = book_survey(prior_mean, &g, unit_cost, alpha_alt, Some(&rev_record))?;
    if revised.digest != revised_alt.digest {
        return Err(AcctRefusal::proof_failed(
            "KAT-AGG-18 req (e) failed: book digest changed when only alpha changed",
        ));
    }
    assert_eq_i128(
        &f.case_id,
        "req_e_alpha_invariance_book_delta_cents",
        revised_alt.posted_cents - revised.posted_cents,
        get_i128_str(exp, "req_e_alpha_invariance_book_delta_cents")?,
    )?;

    let mut out = BTreeMap::new();
    out.insert("posterior_mean_st".into(), j_ratio(g.posterior_mean));
    out.insert(
        "posterior_sd_rounded_2dp".into(),
        j_str(&g.posterior_sd_2dp),
    );
    out.insert(
        "posterior_variance_st2".into(),
        j_ratio(g.posterior_variance),
    );
    out.insert(
        "req_a_auto_spill_theft_plug_cents".into(),
        j_str(unapproved.posted_cents),
    );
    out.insert(
        "req_b_revision_disposition".into(),
        j_str(rev_record.disposition.as_str()),
    );
    out.insert(
        "req_c_significant_unidentified_disposition".into(),
        j_str(req_c_disp.tag()),
    );
    out.insert(
        "req_d_repeated_same_sign_disposition".into(),
        j_str(req_d_disp.as_str()),
    );
    out.insert("req_e_book_digest".into(), j_str(revised.digest.as_str()));
    out.insert("z_score_rounded_3dp".into(), j_str(&g.z_score_3dp));
    Ok(out)
}

/// Run one registered negative control against loaded fixtures and verify it returns its exact refusal code and exit.
pub fn run_negative_control(
    control_id: &str,
    fixtures: &BTreeMap<String, KatFixture>,
    cut: &str,
) -> Result<NegativeControlResult, AcctRefusal> {
    let (expected_code, expected_exit, actual_err): (&str, u8, AcctRefusal) = match control_id {
        "kat-agg-01-unfloored" => {
            let f = fixtures
                .get("kat-agg-01")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-01 fixture"))?;
            let product = 1_800_000i128;
            let billed = get_i128_str(&f.inputs, "floor_billed_freight_cents")?;
            let carrier = get_i128_str(&f.inputs, "floor_carrier_cost_cents")?;
            let ca_rate = get_ratio(&f.inputs, "ca_rate")?;
            // Superseded unfloored formula: gross - carrier = 2,500,000 - 750,000 = 1,750,000 -> tax 126,875
            let unfloored_base = (product + billed) - carrier;
            let unfloored_tax = round_exact_cents(
                ExactRatio::from_int(unfloored_base).checked_mul(ca_rate)?,
                f.rounding_rule,
            )?;
            let expected_tax = get_i128_str(&f.expected, "ca_floor_tax_cents")?;
            let err = if unfloored_tax != expected_tax {
                AcctRefusal::proof_failed(format!(
                    "unfloored CA base={unfloored_base} tax={unfloored_tax} differs from floored expected={expected_tax} by {} cents",
                    expected_tax - unfloored_tax
                ))
            } else {
                return Err(AcctRefusal::proof_failed(
                    "negative control unexpectedly matched",
                ));
            };
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-01-tx-half-even" => {
            let f = fixtures
                .get("kat-agg-01")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-01 fixture"))?;
            let tie_usd = get_ratio(&f.inputs, "tx_tie_exact_usd")?;
            let half_even = round_usd_to_cents(tie_usd, RoundingRule::HalfEven)?;
            let expected_tx = get_i128_str(&f.expected, "tx_tie_cents")?;
            let err = if half_even != expected_tx {
                AcctRefusal::proof_failed(format!(
                    "half-even on $20.625 yielded {half_even} cents, failing TX authority expected {expected_tx} cents"
                ))
            } else {
                return Err(AcctRefusal::proof_failed(
                    "negative control unexpectedly matched",
                ));
            };
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-04-plug" => {
            let f = fixtures
                .get("kat-agg-04")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-04 fixture"))?;
            let rate = get_ratio(&f.inputs, "exact_rate_usd_per_st")?;
            let err = evaluate_survey_posting_gate(-940, rate, None, f.rounding_rule)
                .err()
                .ok_or_else(|| {
                    AcctRefusal::proof_failed("plug negative control unexpectedly succeeded")
                })?;
            (FQUARRY_REF_853, FQUARRY_REF_853_EXIT, err)
        }
        "kat-agg-05-duplicate-phase" => {
            let f = fixtures
                .get("kat-agg-05")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-05 fixture"))?;
            let dup = get_str(&f.inputs, "production_cost_id")?;
            let err = check_stripping_phase_identity(&[dup], &[dup])
                .err()
                .ok_or_else(|| {
                    AcctRefusal::proof_failed("duplicate phase unexpectedly succeeded")
                })?;
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-07-lithology-only" => {
            let f = fixtures
                .get("kat-agg-07")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-07 fixture"))?;
            let err = compute_irc_613_depletion(
                3_400_000_000,
                2_750_000_000,
                16_000_000,
                get_ratio(&f.inputs, "non_aggregate_pct_rate")?,
                get_ratio(&f.inputs, "taxable_cap_rate")?,
                true,
                false,
                f.rounding_rule,
            )
            .err()
            .ok_or_else(|| {
                AcctRefusal::proof_failed("lithology-only 14% unexpectedly succeeded")
            })?;
            (FQUARRY_REF_438, FQUARRY_REF_438_EXIT, err)
        }
        "kat-agg-08-posted-drift" => {
            let f = fixtures
                .get("kat-agg-08")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-08 fixture"))?;
            let face = get_i128_str(&f.inputs, "face_cents")?;
            let pv = get_i128_str(&f.expected, "initial_pv_cents")?;
            let term = compute_aro_posted_balance_terminal(
                pv,
                get_ratio(&f.inputs, "rate")?,
                get_i128_int(&f.inputs, "years")? as u32,
                f.rounding_rule,
            )?;
            let err = if term == face + 1 {
                AcctRefusal::proof_failed(format!(
                    "posted-balance annual rounding drifted to {term} cents (+1 cent vs {face})"
                ))
            } else {
                return Err(AcctRefusal::proof_failed(format!(
                    "expected posted drift of +1 cent, got {term}"
                )));
            };
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-08-flat-charge" => {
            let f = fixtures
                .get("kat-agg-08")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-08 fixture"))?;
            let pv = get_i128_str(&f.expected, "initial_pv_cents")?;
            let flat = get_i128_str(&f.expected, "straight_line_annual_charge_cents")?;
            let years = get_i128_int(&f.inputs, "years")?;
            let total = flat * years;
            let stranded = pv - total;
            let err = if stranded == 3 {
                AcctRefusal::proof_failed(format!(
                    "flat asset charge {years} * {flat} = {total} strands {stranded} cents vs {pv}"
                ))
            } else {
                return Err(AcctRefusal::proof_failed(format!(
                    "expected 3 stranded cents, got {stranded}"
                )));
            };
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-14-226.800" => {
            let f = fixtures
                .get("kat-agg-14")
                .ok_or_else(|| AcctRefusal::proof_failed("missing kat-agg-14 fixture"))?;
            let joint = RationalInterval {
                lower: get_ratio(&f.expected, "joint_lower")?,
                lower_inclusive: get_bool(&f.expected, "joint_lower_inclusive")?,
                upper: get_ratio(&f.expected, "joint_upper")?,
                upper_inclusive: get_bool(&f.expected, "joint_upper_inclusive")?,
            };
            let cand = get_ratio(&f.inputs, "reject_tons_mt")?;
            let err = if !joint.contains(cand) {
                AcctRefusal::proof_failed(format!(
                    "tonnage {cand} Mt falls outside joint consistency interval [{}, {}]",
                    joint.lower, joint.upper
                ))
            } else {
                return Err(AcctRefusal::proof_failed("226.800 unexpectedly accepted"));
            };
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        "kat-agg-15-unknown-imposition" => {
            let mut ledger = SeveranceTriggerLedger::new();
            let ev = SeveranceEvent {
                event_id: "neg-unknown-imp".to_string(),
                lot_slice_id: "LOT-MN-SYNTH-100ST".to_string(),
                quantity_tons: 100,
                kind: SeveranceEventKind::RemoveFromSite,
                county_imposition_known: false,
                county_imposes_tax: false,
                road_use_predicate_known: false,
            };
            let err = ledger
                .apply(&ev, SeveranceTrigger::FirstOfTransportOrSale, 15)
                .err()
                .ok_or_else(|| {
                    AcctRefusal::proof_failed("unknown imposition unexpectedly succeeded")
                })?;
            (FQUARRY_REF_438, FQUARRY_REF_438_EXIT, err)
        }
        "missing-basis" => {
            let broken = r#"
schema = "fquarry.kat_agg.fixture.v1"
case_id = "KAT-MISSING-BASIS"
step_id = "kat-missing-basis"
title = "Missing money basis negative control"
synthetic = true
ton_unit = "TonUnit::Short"
mass_state = "Dry"
freight_axis = "FobPlant"
money_currency = "USD"
money_minor_scale = 2
period = "2026-Q1"
rounding_policy = "ADR-CORE-02/half-even"
derivation = "control"
anchors = ["§25.8"]
[inputs]
[expected]
"#;
            let err = KatFixture::parse_toml(broken)
                .err()
                .ok_or_else(|| AcctRefusal::proof_failed("missing-basis unexpectedly parsed"))?;
            (FQUARRY_REF_104, FQUARRY_REF_104_EXIT, err)
        }
        "zero-denominator" => {
            let err = ExactRatio::new(100, 0).err().ok_or_else(|| {
                AcctRefusal::proof_failed("zero denominator unexpectedly succeeded")
            })?;
            (FQUARRY_REF_104, FQUARRY_REF_104_EXIT, err)
        }
        other => {
            return Err(AcctRefusal::proof_failed(format!(
                "unregistered negative control `{other}`"
            )));
        }
    };

    if actual_err.code != expected_code || actual_err.exit_code != expected_exit {
        return Err(AcctRefusal::proof_failed(format!(
            "negative control `{control_id}` expected {expected_code} (exit {expected_exit}), got {} (exit {})",
            actual_err.code, actual_err.exit_code
        )));
    }

    #[derive(Serialize)]
    struct CanonicalNegOutput<'a> {
        actual_exit: u8,
        actual_refusal: &'a str,
        control_id: &'a str,
        cut: &'a str,
        expected_exit: u8,
        expected_refusal: &'a str,
        synthetic: bool,
    }
    let payload = CanonicalNegOutput {
        actual_exit: actual_err.exit_code,
        actual_refusal: &actual_err.code,
        control_id,
        cut,
        expected_exit,
        expected_refusal: expected_code,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| AcctRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| AcctRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(NegativeControlResult {
        control_id: control_id.to_string(),
        expected_refusal: expected_code.to_string(),
        actual_refusal: actual_err.code,
        expected_exit,
        actual_exit: actual_err.exit_code,
        canonical_output_json,
        output_digest,
    })
}

// ============================================================================
// 6. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_acct_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_ACCT_01_NEGATIVE_CONTROLS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-ACCT-01` (16/16).
pub fn gate_acct_01_pinned_inputs() -> Vec<PinnedInput> {
    use crate::gates::bundle::FixtureProvenance;
    PINNED_GATE_ACCT_01_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: if step_id == "kat-agg-14" {
                FixtureProvenance::PinnedEmpirical
            } else {
                FixtureProvenance::ProtocolControl
            },
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateAcct01V1`.
///
/// Consumes only `bundle.inputs` (verifying all 16 pinned fixture digests) and the trust-root-
/// validated typed `argv` (`--mode deterministic --cut <cut>`), executes all 16 cases plus all
/// 11 registered negative controls from scratch, and returns their canonical `OutputDigest`s.
pub fn rerun_gate_acct_01_v1(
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

    let roster = load_pinned_roster().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("failed parsing pinned GATE-ACCT-01 fixtures: {e}"),
    })?;
    let mut by_step = BTreeMap::new();
    for fix in &roster {
        let matched = inputs
            .iter()
            .any(|inp| inp.name == fix.step_id && inp.digest == fix.raw_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: fix.step_id.clone(),
                detail: format!(
                    "bundle pinned inputs missing or mismatched digest for `{}` (expected {})",
                    fix.step_id, fix.raw_digest
                ),
            });
        }
        by_step.insert(fix.step_id.clone(), fix.clone());
    }

    let mut outputs =
        Vec::with_capacity(GATE_ACCT_01_STEP_IDS.len() + GATE_ACCT_01_NEGATIVE_CONTROLS.len());
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {e}", fix.case_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &ctrl in &GATE_ACCT_01_NEGATIVE_CONTROLS {
        let res = run_negative_control(ctrl, &by_step, cut_val).map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: format!("negative control `{ctrl}` failed: {e}"),
            }
        })?;
        outputs.push(OutputDigest {
            name: res.control_id,
            digest: res.output_digest,
        });
    }
    Ok(outputs)
}
