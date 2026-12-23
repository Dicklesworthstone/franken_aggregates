//! GATE-CAP-01 M0 known-answer battery (E020 finite-life DCF, land variant, day-zero capex
//! omission mutation diagnostic, mutated controls, and B8 terminal-vs-rail ranking diagnostic).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier module (WP-10 / BD-021.02 / `fq-7el`,
//! plan §26.8, §26.4–§26.6, `MOR_CASE.md:1365` E020, B8 §3.4, X7 §2.4, ADJ-X2-3, ADJ-X7-6).
//! Keeps `fquarry-verify`'s TCB boundary free of `fquarry-core` and external TOML parsers
//! (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Types defined here (`DiscountConvention`, `GrowthBasis`, `CashFlowScope`, `DatedCashFlow`,
//! `E020Inputs`, `RankingOptionSpec`) are verifier-local mirrors of the M4 `CapitalCandidate`
//! dated external cash and terminal disposition shapes (`external_cash: DatedCashFlowRef`,
//! `terminal: ClosureAndLandDispositionRef`, §26.4); persisted `CapitalCandidate` lives in M4
//! `fquarry-capital` (BD-047).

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

/// Canonical gate identifier for M0 capital known answers (§26.8, §45.3).
pub const GATE_CAP_01_ID: &str = "GATE-CAP-01";
/// Canonical step-roster identifier for `GATE-CAP-01`.
pub const GATE_CAP_01_ROSTER_ID: &str = "gate-cap-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-CAP-01`.
pub const GATE_CAP_01_CUT: &str = "m0-gate-cap-01-cut-001";
/// Fixture schema version string.
pub const CAP_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_cap_01.fixture.v1";

/// App. I.3 / `registries/refusal_docs.toml` refusal codes used by GATE-CAP-01.
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_440: &str = "FQUARRY-REF-440";
pub const FQUARRY_REF_440_EXIT: u8 = 4;

/// Expected positive/diagnostic stage roster in required order (ADR-VERIFY-02, `fq-7el`).
pub const GATE_CAP_01_STEP_IDS: [&str; 3] = ["e020-dcf", "e020-land", "e020-day-zero-mutation"];

/// Expected case IDs corresponding to `GATE_CAP_01_STEP_IDS`.
pub const GATE_CAP_01_CASE_IDS: [&str; 3] = ["E020-DCF", "E020-LAND", "E020-DAY-ZERO-MUTATION"];

/// Registered mutated and ranking-refusal controls in canonical order (`fq-7el`).
pub const GATE_CAP_01_MUTATED_CONTROLS: [&str; 3] = [
    "mutation-drop-closure",
    "mutation-move-day-zero",
    "ranking-diagnostic",
];

/// All four fixture identifiers pinned under `fixtures/known_answers/gate-cap-01/`.
pub const GATE_CAP_01_FIXTURE_IDS: [&str; 4] = [
    "e020-dcf",
    "e020-land",
    "e020-day-zero-mutation",
    "b8-terminal-vs-rail-diagnostic",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateCap01V1`.
pub const PINNED_GATE_CAP_01_FIXTURES: [(&str, &str); 4] = [
    (
        "e020-dcf",
        include_str!("../../fixtures/known_answers/gate-cap-01/e020-dcf.toml"),
    ),
    (
        "e020-land",
        include_str!("../../fixtures/known_answers/gate-cap-01/e020-land.toml"),
    ),
    (
        "e020-day-zero-mutation",
        include_str!("../../fixtures/known_answers/gate-cap-01/e020-day-zero-mutation.toml"),
    ),
    (
        "b8-terminal-vs-rail-diagnostic",
        include_str!(
            "../../fixtures/known_answers/gate-cap-01/b8-terminal-vs-rail-diagnostic.toml"
        ),
    ),
];

/// Canonical exact ratio of the unmutated E020 DCF ($104.07M; `104.069166202...`).
pub const E020_DCF_EXACT_STR: &str = "17275431370605957218677/165999517446400000000";
/// Canonical exact ratio of the day-zero omission diagnostic ($114.07M; ADJ-X2-3).
pub const E020_DAY_ZERO_MUTATION_EXACT_STR: &str = "18935426545069957218677/165999517446400000000";

/// Typed battery refusal carrying its registered refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl CapRefusal {
    pub fn money_or_ratio(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_104.to_string(),
            exit_code: FQUARRY_REF_104_EXIT,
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

    pub fn missing_or_mismatched_basis(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_440.to_string(),
            exit_code: FQUARRY_REF_440_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for CapRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for CapRefusal {}

// ============================================================================
// 1. Exact rational arithmetic (i128/u128 ExactRatio + pure-std BigUint/BigRat)
// ============================================================================

/// Canonical verifier-side exact ratio (`den > 0`, `gcd(|num|, den) == 1`, zero is `0/1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExactRatio {
    num: i128,
    den: u128,
}

impl ExactRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, CapRefusal> {
        if den == 0 {
            return Err(CapRefusal::money_or_ratio("zero denominator in ExactRatio"));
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

    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    pub const fn is_negative(self) -> bool {
        self.num < 0
    }

    pub fn abs(self) -> Result<Self, CapRefusal> {
        if self.num >= 0 {
            Ok(self)
        } else {
            self.checked_neg()
        }
    }

    /// Parse a canonical `"num/den"` string (§12.4), rejecting zero denominators,
    /// non-reduced ratios, leading zeros, or `i128`/`u128` overflow with `FQUARRY-REF-104` (exit 3).
    pub fn parse_canonical(raw: &str) -> Result<Self, CapRefusal> {
        let Some((num_s, den_s)) = raw.split_once('/') else {
            return Err(CapRefusal::money_or_ratio(format!(
                "invalid ExactRatio `{raw}`; expected canonical `num/den`"
            )));
        };
        if den_s.contains('/') {
            return Err(CapRefusal::money_or_ratio(format!(
                "invalid ExactRatio `{raw}`; multiple `/` separators"
            )));
        }
        validate_canonical_i128_str(num_s)?;
        validate_canonical_u128_str(den_s)?;
        let num = num_s.parse::<i128>().map_err(|_| {
            CapRefusal::money_or_ratio(format!("ExactRatio numerator overflow in `{raw}`"))
        })?;
        let den = den_s.parse::<u128>().map_err(|_| {
            CapRefusal::money_or_ratio(format!("ExactRatio denominator overflow in `{raw}`"))
        })?;
        if den == 0 {
            return Err(CapRefusal::money_or_ratio(format!(
                "zero denominator in ExactRatio `{raw}`"
            )));
        }
        if num == 0 && den != 1 {
            return Err(CapRefusal::money_or_ratio(format!(
                "non-canonical zero ExactRatio `{raw}`; expected `0/1`"
            )));
        }
        if num != 0 && gcd_u128(num.unsigned_abs(), den) != 1 {
            return Err(CapRefusal::money_or_ratio(format!(
                "non-reduced ExactRatio `{raw}`"
            )));
        }
        Ok(Self { num, den })
    }

    pub fn to_canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    pub fn checked_neg(self) -> Result<Self, CapRefusal> {
        let neg = self
            .num
            .checked_neg()
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow negating ExactRatio"))?;
        Self::new(neg, self.den)
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, CapRefusal> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, CapRefusal> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, CapRefusal> {
        let common = gcd_u128(self.den, rhs.den);
        let left_scale = rhs.den / common;
        let right_scale = self.den / common;
        let left = self
            .num
            .unsigned_abs()
            .checked_mul(left_scale)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let right = rhs
            .num
            .unsigned_abs()
            .checked_mul(right_scale)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let left_neg = self.num < 0;
        let right_neg = (rhs.num < 0) ^ subtract;
        let (mag, neg) = if left_neg == right_neg {
            (
                left.checked_add(right)
                    .ok_or_else(|| CapRefusal::money_or_ratio("overflow summing ExactRatio"))?,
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
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow forming ExactRatio den"))?;
        let num = signed_magnitude(mag / reduce, neg)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, CapRefusal> {
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, rhs.den);
        let g2 = gcd_u128(right, self.den);
        let mag = (left / g1)
            .checked_mul(right / g2)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow multiplying ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow multiplying ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, CapRefusal> {
        if rhs.num == 0 {
            return Err(CapRefusal::money_or_ratio("division by zero in ExactRatio"));
        }
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, right);
        let g2 = gcd_u128(rhs.den, self.den);
        let mag = (left / g1)
            .checked_mul(rhs.den / g2)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow dividing ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(right / g1)
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow dividing ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }

    /// Exact non-negative integer power `self^exp` via repeated squaring, refusing overflow
    /// with `FQUARRY-REF-104` (exit 3).
    pub fn checked_pow(self, mut exp: u32) -> Result<Self, CapRefusal> {
        let mut base = self;
        let mut acc = Self::from_int(1);
        while exp > 0 {
            if (exp & 1) == 1 {
                acc = acc.checked_mul(base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.checked_mul(base)?;
            }
        }
        Ok(acc)
    }

    /// Round exact rational to the nearest integer once under half-even (`ADR-CORE-02/half-even`).
    pub fn round_half_even_int(self) -> Result<i128, CapRefusal> {
        let mag = self.num.unsigned_abs();
        let whole = mag / self.den;
        let rem = mag % self.den;
        let cmp_half = rem.cmp(&(self.den - rem));
        let inc = cmp_half == Ordering::Greater || (cmp_half == Ordering::Equal && whole % 2 == 1);
        let rounded = whole
            .checked_add(u128::from(inc))
            .ok_or_else(|| CapRefusal::money_or_ratio("overflow rounding ExactRatio"))?;
        signed_magnitude(rounded, self.num < 0)
    }

    /// Round once under half-even to `dp` decimal places, returning exact decimal string (zero float).
    pub fn round_half_even_dp(self, dp: u32) -> Result<String, CapRefusal> {
        BigRat::from_exact_ratio(self).round_half_even_dp(dp)
    }

    /// Convert a `$M` exact rational to USD cents (`* 10^8`), rounded half-even once.
    pub fn round_half_even_cents_from_millions(self) -> Result<i128, CapRefusal> {
        let scale = BigUint::from_u128(100_000_000);
        let num = BigUint::from_u128(self.num.unsigned_abs()).mul(&scale);
        let den = BigUint::from_u128(self.den);
        round_big_fraction_half_even(&num, &den, self.num < 0)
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

fn validate_canonical_i128_str(s: &str) -> Result<(), CapRefusal> {
    if s.is_empty() {
        return Err(CapRefusal::money_or_ratio("empty numerator in ExactRatio"));
    }
    if s == "-0" {
        return Err(CapRefusal::money_or_ratio(
            "negative zero `-0` rejected in canonical ExactRatio",
        ));
    }
    let digits = s.strip_prefix('-').unwrap_or(s);
    validate_canonical_u128_str(digits)
}

fn validate_canonical_u128_str(s: &str) -> Result<(), CapRefusal> {
    if s.is_empty() {
        return Err(CapRefusal::money_or_ratio(
            "empty integer component in ExactRatio",
        ));
    }
    if s == "0" {
        return Ok(());
    }
    let bytes = s.as_bytes();
    if bytes[0] == b'0' || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(CapRefusal::money_or_ratio(format!(
            "non-canonical decimal integer `{s}` in ExactRatio"
        )));
    }
    Ok(())
}

fn signed_magnitude(mag: u128, negative: bool) -> Result<i128, CapRefusal> {
    if negative && mag == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let v = i128::try_from(mag)
        .map_err(|_| CapRefusal::money_or_ratio("magnitude exceeds i128 range"))?;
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

/// Pure-std arbitrary-precision unsigned integer (base `2^32`, little-endian limbs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub fn one() -> Self {
        Self { limbs: vec![1] }
    }

    pub fn from_u128(mut v: u128) -> Self {
        let mut limbs = Vec::new();
        while v > 0 {
            limbs.push(v as u32);
            v >>= 32;
        }
        Self { limbs }
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub fn is_odd(&self) -> bool {
        self.limbs.first().is_some_and(|w| (w & 1) == 1)
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn cmp_val(&self, other: &Self) -> Ordering {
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

    pub fn add(&self, other: &Self) -> Self {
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

    pub fn sub_ge(&self, other: &Self) -> Self {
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

    pub fn mul(&self, other: &Self) -> Self {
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

    pub fn pow(&self, mut exp: u32) -> Self {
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

    pub fn bit_len(&self) -> usize {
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

    pub fn div_rem(&self, divisor: &Self) -> (Self, Self) {
        debug_assert!(!divisor.is_zero());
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

    pub fn gcd(&self, other: &Self) -> Self {
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b);
            a = b;
            b = r;
        }
        a
    }

    pub fn to_u128(&self) -> Result<u128, CapRefusal> {
        if self.limbs.len() > 4 {
            return Err(CapRefusal::money_or_ratio(
                "BigUint result exceeds u128 range",
            ));
        }
        let mut acc = 0u128;
        for (i, &w) in self.limbs.iter().enumerate() {
            acc |= u128::from(w) << (i * 32);
        }
        Ok(acc)
    }

    pub fn to_decimal_string(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let base = Self::from_u128(1_000_000_000);
        let mut cur = self.clone();
        let mut chunks: Vec<u32> = Vec::new();
        while !cur.is_zero() {
            let (q, r) = cur.div_rem(&base);
            let val = r.to_u128().expect("remainder < 10^9 fits u32") as u32;
            chunks.push(val);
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

/// Pure-std arbitrary-precision exact signed rational (reduced, `den > 0`, zero is `0/1`).
///
/// Enables exact, overflow-free PV and EAA verification on arbitrary cash vectors of length
/// `1..=30` in `[-10^6, 10^6]` `$M` without floating-point arithmetic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigRat {
    num: BigUint,
    den: BigUint,
    negative: bool,
}

impl BigRat {
    pub fn zero() -> Self {
        Self {
            num: BigUint::zero(),
            den: BigUint::one(),
            negative: false,
        }
    }

    pub fn one() -> Self {
        Self {
            num: BigUint::one(),
            den: BigUint::one(),
            negative: false,
        }
    }

    pub fn from_int(v: i128) -> Self {
        if v == 0 {
            return Self::zero();
        }
        Self {
            num: BigUint::from_u128(v.unsigned_abs()),
            den: BigUint::one(),
            negative: v < 0,
        }
    }

    pub fn from_ratio(num: i128, den: u128) -> Result<Self, CapRefusal> {
        if den == 0 {
            return Err(CapRefusal::money_or_ratio("zero denominator in BigRat"));
        }
        Self::new_reduced(
            BigUint::from_u128(num.unsigned_abs()),
            BigUint::from_u128(den),
            num < 0,
        )
    }

    pub fn from_exact_ratio(r: ExactRatio) -> Self {
        Self {
            num: BigUint::from_u128(r.num().unsigned_abs()),
            den: BigUint::from_u128(r.den()),
            negative: r.num() < 0,
        }
    }

    pub fn new_reduced(num: BigUint, den: BigUint, negative: bool) -> Result<Self, CapRefusal> {
        if den.is_zero() {
            return Err(CapRefusal::money_or_ratio("zero denominator in BigRat"));
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let g = num.gcd(&den);
        let (rnum, _) = num.div_rem(&g);
        let (rden, _) = den.div_rem(&g);
        Ok(Self {
            num: rnum,
            den: rden,
            negative,
        })
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn is_positive(&self) -> bool {
        !self.num.is_zero() && !self.negative
    }

    pub fn is_negative(&self) -> bool {
        !self.num.is_zero() && self.negative
    }

    pub fn neg(&self) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        Self {
            num: self.num.clone(),
            den: self.den.clone(),
            negative: !self.negative,
        }
    }

    pub fn abs(&self) -> Self {
        Self {
            num: self.num.clone(),
            den: self.den.clone(),
            negative: false,
        }
    }

    pub fn add(&self, rhs: &Self) -> Self {
        if self.is_zero() {
            return rhs.clone();
        }
        if rhs.is_zero() {
            return self.clone();
        }
        let left = self.num.mul(&rhs.den);
        let right = rhs.num.mul(&self.den);
        let den = self.den.mul(&rhs.den);
        let (mag, neg) = if self.negative == rhs.negative {
            (left.add(&right), self.negative)
        } else {
            match left.cmp_val(&right) {
                Ordering::Greater => (left.sub_ge(&right), self.negative),
                Ordering::Less => (right.sub_ge(&left), rhs.negative),
                Ordering::Equal => return Self::zero(),
            }
        };
        Self::new_reduced(mag, den, neg).expect("product of nonzero BigUints is nonzero")
    }

    pub fn sub(&self, rhs: &Self) -> Self {
        self.add(&rhs.neg())
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        if self.is_zero() || rhs.is_zero() {
            return Self::zero();
        }
        let num = self.num.mul(&rhs.num);
        let den = self.den.mul(&rhs.den);
        Self::new_reduced(num, den, self.negative ^ rhs.negative)
            .expect("product of nonzero BigUints is nonzero")
    }

    pub fn div(&self, rhs: &Self) -> Result<Self, CapRefusal> {
        if rhs.is_zero() {
            return Err(CapRefusal::money_or_ratio("division by zero in BigRat"));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let num = self.num.mul(&rhs.den);
        let den = self.den.mul(&rhs.num);
        Self::new_reduced(num, den, self.negative ^ rhs.negative)
    }

    pub fn pow(&self, exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }
        if self.is_zero() {
            return Self::zero();
        }
        Self {
            num: self.num.pow(exp),
            den: self.den.pow(exp),
            negative: self.negative && (exp % 2 == 1),
        }
    }

    pub fn to_exact_ratio(&self) -> Result<ExactRatio, CapRefusal> {
        let mag = self.num.to_u128()?;
        let den = self.den.to_u128()?;
        let num = signed_magnitude(mag, self.negative)?;
        ExactRatio::new(num, den)
    }

    /// Round exact `BigRat` once under half-even to `dp` decimal places (zero float).
    pub fn round_half_even_dp(&self, dp: u32) -> Result<String, CapRefusal> {
        if self.den.is_zero() {
            return Err(CapRefusal::money_or_ratio("zero denominator in BigRat"));
        }
        let scale = BigUint::from_u128(10).pow(dp);
        let scaled_num = self.num.mul(&scale);
        let (mut whole, rem) = scaled_num.div_rem(&self.den);
        let two_rem = rem.add(&rem);
        let cmp_half = two_rem.cmp_val(&self.den);
        let inc = cmp_half == Ordering::Greater || (cmp_half == Ordering::Equal && whole.is_odd());
        if inc {
            whole = whole.add(&BigUint::one());
        }
        let sign = if self.negative && !whole.is_zero() {
            "-"
        } else {
            ""
        };
        if dp == 0 {
            return Ok(format!("{sign}{}", whole.to_decimal_string()));
        }
        let (ip, fp) = whole.div_rem(&scale);
        let fp_str = fp.to_decimal_string();
        let pad = (dp as usize).saturating_sub(fp_str.len());
        Ok(format!(
            "{sign}{}.{}{}",
            ip.to_decimal_string(),
            "0".repeat(pad),
            fp_str
        ))
    }
}

impl Ord for BigRat {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.is_zero() && other.is_zero() {
            return Ordering::Equal;
        }
        if self.negative != other.negative {
            if self.is_zero() {
                return if other.negative {
                    Ordering::Greater
                } else {
                    Ordering::Less
                };
            }
            if other.is_zero() {
                return if self.negative {
                    Ordering::Less
                } else {
                    Ordering::Greater
                };
            }
            return other.negative.cmp(&self.negative);
        }
        let lhs = self.num.mul(&other.den);
        let rhs = other.num.mul(&self.den);
        let ord = lhs.cmp_val(&rhs);
        if self.negative { ord.reverse() } else { ord }
    }
}

impl PartialOrd for BigRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn round_big_fraction_half_even(
    num: &BigUint,
    den: &BigUint,
    negative: bool,
) -> Result<i128, CapRefusal> {
    if den.is_zero() {
        return Err(CapRefusal::money_or_ratio(
            "zero denominator in half-even rounding",
        ));
    }
    let (mut whole, rem) = num.div_rem(den);
    let two_rem = rem.add(&rem);
    let cmp_half = two_rem.cmp_val(den);
    let inc = cmp_half == Ordering::Greater || (cmp_half == Ordering::Equal && whole.is_odd());
    if inc {
        whole = whole.add(&BigUint::one());
    }
    let mag = whole.to_u128()?;
    signed_magnitude(mag, negative)
}

// ============================================================================
// 2. Verifier-local capital domain mirrors (§26.4–§26.8)
// ============================================================================

/// Discounting timing convention bound on every fixture before arithmetic (`fq-7el`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscountConvention {
    EndYear,
    MidYear,
}

impl DiscountConvention {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EndYear => "EndYear",
            Self::MidYear => "MidYear",
        }
    }

    pub fn from_str_strict(raw: &str) -> Result<Self, CapRefusal> {
        match raw.trim() {
            "EndYear" => Ok(Self::EndYear),
            "MidYear" => Ok(Self::MidYear),
            "" => Err(CapRefusal::missing_or_mismatched_basis(
                "missing discount_convention; must declare EndYear or MidYear before arithmetic",
            )),
            other => Err(CapRefusal::missing_or_mismatched_basis(format!(
                "unrecognized discount_convention `{other}`; expected EndYear or MidYear"
            ))),
        }
    }
}

/// Growth escalation convention required before computing E020 cash flows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GrowthBasis {
    AnnualCompoundedFromYear1Base,
    ExplicitDatedCashFlows,
}

impl GrowthBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AnnualCompoundedFromYear1Base => "AnnualCompoundedFromYear1Base",
            Self::ExplicitDatedCashFlows => "ExplicitDatedCashFlows",
        }
    }

    pub fn from_str_strict(raw: &str) -> Result<Self, CapRefusal> {
        match raw.trim() {
            "AnnualCompoundedFromYear1Base" => Ok(Self::AnnualCompoundedFromYear1Base),
            "ExplicitDatedCashFlows" => Ok(Self::ExplicitDatedCashFlows),
            "" => Err(CapRefusal::missing_or_mismatched_basis(
                "missing growth_basis; must be declared before arithmetic",
            )),
            other => Err(CapRefusal::missing_or_mismatched_basis(format!(
                "unrecognized growth_basis `{other}`"
            ))),
        }
    }
}

/// Scope label on a dated cash flow (mirroring M4 `DatedCashFlowRef` & `ClosureAndLandDispositionRef`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CashFlowScope {
    DayZeroDevelopment,
    DayZeroDevelopmentOmittedMutation,
    OperatingAndSustaining,
    OperatingSustainingAndClosure,
    TerminalLandDisposition,
    Other(String),
}

impl CashFlowScope {
    pub fn from_str_tag(s: &str) -> Self {
        match s {
            "DayZeroDevelopment" => Self::DayZeroDevelopment,
            "DayZeroDevelopmentOmittedMutation" => Self::DayZeroDevelopmentOmittedMutation,
            "OperatingAndSustaining" => Self::OperatingAndSustaining,
            "OperatingSustainingAndClosure" => Self::OperatingSustainingAndClosure,
            "TerminalLandDisposition" => Self::TerminalLandDisposition,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::DayZeroDevelopment => "DayZeroDevelopment",
            Self::DayZeroDevelopmentOmittedMutation => "DayZeroDevelopmentOmittedMutation",
            Self::OperatingAndSustaining => "OperatingAndSustaining",
            Self::OperatingSustainingAndClosure => "OperatingSustainingAndClosure",
            Self::TerminalLandDisposition => "TerminalLandDisposition",
            Self::Other(s) => s.as_str(),
        }
    }
}

/// Dated cash flow retaining its explicit year, sign, scope, and exact `$M` amount (`INV-CAP-1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedCashFlow {
    pub year: u32,
    pub scope: CashFlowScope,
    pub amount_m: ExactRatio,
    pub display_6dp: Option<String>,
}

/// Fixture category within `GATE-CAP-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CapitalFixtureKind {
    E020Dcf,
    E020Land,
    E020DayZeroMutation,
    RankingDiagnostic,
}

impl CapitalFixtureKind {
    pub fn from_str_strict(s: &str) -> Result<Self, CapRefusal> {
        match s {
            "e020_dcf" => Ok(Self::E020Dcf),
            "e020_land" => Ok(Self::E020Land),
            "e020_day_zero_mutation" => Ok(Self::E020DayZeroMutation),
            "ranking_diagnostic" => Ok(Self::RankingDiagnostic),
            other => Err(CapRefusal::proof_failed(format!(
                "unknown GATE-CAP-01 fixture kind `{other}`"
            ))),
        }
    }
}

/// Stated E020 finite-life quarry DCF inputs (§26.8, E020, B8 §3.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E020Inputs {
    pub horizon_years: u32,
    pub annual_volume_mst: ExactRatio,
    pub initial_price_usd_per_st: ExactRatio,
    pub price_growth_factor: ExactRatio,
    pub initial_opex_usd_per_st: ExactRatio,
    pub opex_growth_factor: ExactRatio,
    pub annual_sustaining_capex_m: ExactRatio,
    pub day_zero_development_m: ExactRatio,
    pub year_10_closure_m: ExactRatio,
    pub year_10_land_cash_m: ExactRatio,
    pub diagnostic_land_cash_m: Option<ExactRatio>,
    pub discount_rate: ExactRatio,
    pub omits_day_zero_development: bool,
}

/// Computed E020 finite-life DCF evaluation output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct E020Evaluation {
    pub dated_flows: Vec<DatedCashFlow>,
    pub npv: ExactRatio,
    pub npv_display_m: String,
    pub npv_display_4dp: String,
    pub npv_display_6dp: String,
    pub npv_cents: i128,
}

/// Single option specification inside `b8-terminal-vs-rail-diagnostic.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankingOptionSpec {
    pub option_id: String,
    pub label: String,
    pub life_years: u32,
    pub initial_capex_m: ExactRatio,
    pub comparison_only: bool,
    pub cash_flows_m: Vec<ExactRatio>,
    pub expected_npv: ExactRatio,
    pub expected_npv_display_m: String,
    pub expected_npv_cents: i128,
    pub expected_eaa: ExactRatio,
    pub expected_eaa_display_4dp: String,
    pub expected_npv_over_capex: ExactRatio,
    pub expected_npv_over_capex_display_4dp: String,
}

/// Computed metrics for one project option in the ranking diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankingOptionMetrics {
    pub option_id: String,
    pub label: String,
    pub life_years: u32,
    pub initial_capex_m: ExactRatio,
    pub comparison_only: bool,
    pub npv: ExactRatio,
    pub npv_display_m: String,
    pub npv_cents: i128,
    pub eaa: ExactRatio,
    pub eaa_display_4dp: String,
    pub npv_over_capex: ExactRatio,
    pub npv_over_capex_display_4dp: String,
}

/// Full output of the unequal-life ranking diagnostic (X7 §2.4 item 11, ADJ-X7-6, §26.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankingDiagnosticOutput {
    pub options: Vec<RankingOptionMetrics>,
    pub raw_npv_leader: String,
    pub eaa_leader: String,
    pub rank_reverses_under_eaa: bool,
    pub rail_minus_terminal_raw_npv: ExactRatio,
    pub rail_minus_terminal_raw_npv_display_m: String,
    pub terminal_eaa_lead_ratio: ExactRatio,
    pub terminal_eaa_lead_pct_1dp: String,
    pub ranking_disposition: Result<String, CapRefusal>,
}

/// Mutated control expectation recorded in `[[negative_controls]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapitalNegativeControlSpec {
    pub control_id: String,
    pub description: String,
    pub expected_npv: ExactRatio,
    pub expected_npv_display_m: String,
    pub expected_npv_cents: i128,
    pub expected_refusal: String,
    pub expected_exit: u8,
}

// ============================================================================
// 3. Minimal strict pure-std TOML fixture loader
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
enum TomlVal {
    Str(String),
    Int(i128),
    Bool(bool),
    StrArray(Vec<String>),
}

#[derive(Default, Debug)]
struct RawTomlDoc {
    top: BTreeMap<String, TomlVal>,
    sections: BTreeMap<String, BTreeMap<String, TomlVal>>,
    arrays: BTreeMap<String, Vec<BTreeMap<String, TomlVal>>>,
}

fn parse_raw_toml(raw: &str) -> Result<RawTomlDoc, CapRefusal> {
    enum Target {
        Top,
        Section(String),
        ArrayItem(String),
    }
    let mut doc = RawTomlDoc::default();
    let mut target = Target::Top;
    let lines: Vec<&str> = raw.lines().collect();
    let mut idx = 0usize;

    while idx < lines.len() {
        let line = lines[idx].trim();
        idx += 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            let name = line[2..line.len() - 2].trim().to_string();
            if name.is_empty() {
                return Err(CapRefusal::proof_failed(
                    "empty TOML array-of-tables header",
                ));
            }
            doc.arrays
                .entry(name.clone())
                .or_default()
                .push(BTreeMap::new());
            target = Target::ArrayItem(name);
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            if name.is_empty() {
                return Err(CapRefusal::proof_failed("empty TOML section header"));
            }
            if doc.sections.contains_key(&name) {
                return Err(CapRefusal::proof_failed(format!(
                    "duplicate TOML section `[{name}]`"
                )));
            }
            doc.sections.insert(name.clone(), BTreeMap::new());
            target = Target::Section(name);
            continue;
        }

        let Some((key_raw, val_raw)) = line.split_once('=') else {
            return Err(CapRefusal::proof_failed(format!(
                "malformed TOML line `{line}`"
            )));
        };
        let key = key_raw.trim().to_string();
        if key.is_empty() {
            return Err(CapRefusal::proof_failed("empty TOML key"));
        }
        let val_trim = val_raw.trim();
        let parsed = if let Some(rest) = val_trim.strip_prefix("\"\"\"") {
            if let Some(end_pos) = rest.find("\"\"\"") {
                TomlVal::Str(rest[..end_pos].to_string())
            } else {
                let mut buf = String::from(rest);
                let mut closed = false;
                while idx < lines.len() {
                    let next = lines[idx];
                    idx += 1;
                    if let Some(end_pos) = next.find("\"\"\"") {
                        if !buf.is_empty() {
                            buf.push('\n');
                        }
                        buf.push_str(&next[..end_pos]);
                        closed = true;
                        break;
                    }
                    if !buf.is_empty() {
                        buf.push('\n');
                    }
                    buf.push_str(next);
                }
                if !closed {
                    return Err(CapRefusal::proof_failed(format!(
                        "unterminated multiline string for key `{key}`"
                    )));
                }
                TomlVal::Str(buf)
            }
        } else if val_trim.starts_with('[') {
            let mut acc = val_trim.to_string();
            while !array_balanced(&acc) {
                if idx >= lines.len() {
                    return Err(CapRefusal::proof_failed(format!(
                        "unterminated TOML array for key `{key}`"
                    )));
                }
                acc.push(' ');
                acc.push_str(lines[idx].trim());
                idx += 1;
            }
            TomlVal::StrArray(parse_string_array(&acc)?)
        } else if val_trim.starts_with('"') {
            TomlVal::Str(parse_quoted_string(strip_inline_comment(val_trim))?)
        } else {
            let clean = strip_inline_comment(val_trim);
            match clean {
                "true" => TomlVal::Bool(true),
                "false" => TomlVal::Bool(false),
                other => {
                    let n = other.replace('_', "").parse::<i128>().map_err(|_| {
                        CapRefusal::proof_failed(format!(
                            "invalid TOML scalar `{other}` for key `{key}`"
                        ))
                    })?;
                    TomlVal::Int(n)
                }
            }
        };

        let map = match &target {
            Target::Top => &mut doc.top,
            Target::Section(name) => doc
                .sections
                .get_mut(name)
                .expect("section was inserted on header"),
            Target::ArrayItem(name) => doc
                .arrays
                .get_mut(name)
                .and_then(|v| v.last_mut())
                .expect("array item was pushed on header"),
        };
        if map.insert(key.clone(), parsed).is_some() {
            return Err(CapRefusal::proof_failed(format!(
                "duplicate TOML key `{key}`"
            )));
        }
    }

    Ok(doc)
}

fn strip_inline_comment(s: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return s[..i].trim();
        }
    }
    s.trim()
}

fn array_balanced(s: &str) -> bool {
    let mut in_quotes = false;
    let mut escaped = false;
    let mut depth = 0i32;
    for ch in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if !in_quotes {
            if ch == '[' {
                depth += 1;
            } else if ch == ']' {
                depth -= 1;
                if depth == 0 {
                    return true;
                }
            }
        }
    }
    false
}

fn parse_quoted_string(raw: &str) -> Result<String, CapRefusal> {
    let bytes = raw.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'"' || bytes[bytes.len() - 1] != b'"' {
        return Err(CapRefusal::proof_failed(format!(
            "invalid quoted string `{raw}`"
        )));
    }
    let mut out = String::new();
    let mut chars = raw[1..raw.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                other => {
                    return Err(CapRefusal::proof_failed(format!(
                        "unsupported escape sequence `\\{other:?}` in `{raw}`"
                    )));
                }
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn parse_string_array(raw: &str) -> Result<Vec<String>, CapRefusal> {
    let trimmed = strip_inline_comment(raw);
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return Err(CapRefusal::proof_failed(format!(
            "invalid TOML string array `{raw}`"
        )));
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            cur.push(ch);
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
            cur.push(ch);
        } else if ch == ',' && !in_quotes {
            let item = cur.trim();
            if !item.is_empty() {
                items.push(parse_quoted_string(item)?);
            }
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    let tail = cur.trim();
    if !tail.is_empty() {
        items.push(parse_quoted_string(tail)?);
    }
    Ok(items)
}

fn req_str<'a>(map: &'a BTreeMap<String, TomlVal>, key: &str) -> Result<&'a str, CapRefusal> {
    match map.get(key) {
        Some(TomlVal::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(CapRefusal::proof_failed(format!(
            "expected string for TOML key `{key}`"
        ))),
        None => Err(CapRefusal::proof_failed(format!(
            "missing required TOML key `{key}`"
        ))),
    }
}

fn opt_str<'a>(
    map: &'a BTreeMap<String, TomlVal>,
    key: &str,
) -> Result<Option<&'a str>, CapRefusal> {
    match map.get(key) {
        Some(TomlVal::Str(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(CapRefusal::proof_failed(format!(
            "expected string for TOML key `{key}`"
        ))),
        None => Ok(None),
    }
}

fn req_bool(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<bool, CapRefusal> {
    match map.get(key) {
        Some(TomlVal::Bool(b)) => Ok(*b),
        Some(_) => Err(CapRefusal::proof_failed(format!(
            "expected boolean for TOML key `{key}`"
        ))),
        None => Err(CapRefusal::proof_failed(format!(
            "missing required TOML key `{key}`"
        ))),
    }
}

fn req_int(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<i128, CapRefusal> {
    match map.get(key) {
        Some(TomlVal::Int(n)) => Ok(*n),
        Some(_) => Err(CapRefusal::proof_failed(format!(
            "expected integer for TOML key `{key}`"
        ))),
        None => Err(CapRefusal::proof_failed(format!(
            "missing required TOML key `{key}`"
        ))),
    }
}

fn req_i128_str(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<i128, CapRefusal> {
    let s = req_str(map, key)?;
    s.parse::<i128>()
        .map_err(|_| CapRefusal::money_or_ratio(format!("invalid i128 string `{s}` for `{key}`")))
}

fn req_ratio(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<ExactRatio, CapRefusal> {
    ExactRatio::parse_canonical(req_str(map, key)?)
}

fn req_str_array<'a>(
    map: &'a BTreeMap<String, TomlVal>,
    key: &str,
) -> Result<&'a [String], CapRefusal> {
    match map.get(key) {
        Some(TomlVal::StrArray(arr)) => Ok(arr.as_slice()),
        Some(_) => Err(CapRefusal::proof_failed(format!(
            "expected string array for TOML key `{key}`"
        ))),
        None => Err(CapRefusal::proof_failed(format!(
            "missing required TOML key `{key}`"
        ))),
    }
}

/// Parsed and validated GATE-CAP-01 fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapitalFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub kind: CapitalFixtureKind,
    pub title: String,
    pub synthetic: bool,
    pub is_mutation_diagnostic: bool,
    pub rounding_policy: String,
    pub discount_convention: DiscountConvention,
    pub discount_rate: ExactRatio,
    pub growth_basis: GrowthBasis,
    pub derivation: String,
    pub anchors: Vec<String>,
    pub raw_digest: WireDigest,
    pub e020_inputs: Option<E020Inputs>,
    pub dated_cash_flows: Vec<DatedCashFlow>,
    pub expected_npv: Option<ExactRatio>,
    pub expected_npv_display_m: Option<String>,
    pub expected_npv_display_4dp: Option<String>,
    pub expected_npv_display_6dp: Option<String>,
    pub expected_npv_cents: Option<i128>,
    pub expected_land_pv: Option<ExactRatio>,
    pub expected_land_pv_display_m: Option<String>,
    pub expected_land_pv_cents: Option<i128>,
    pub expected_land_plus_mutation: Option<ExactRatio>,
    pub expected_land_plus_mutation_display_m: Option<String>,
    pub expected_land_plus_mutation_cents: Option<i128>,
    pub negative_controls: Vec<CapitalNegativeControlSpec>,
    pub ranking_options: Vec<RankingOptionSpec>,
    pub common_service_basis_supplied: bool,
    pub closure_basis_supplied: bool,
    pub repeatability_basis_supplied: bool,
    pub expected_raw_npv_leader: Option<String>,
    pub expected_eaa_leader: Option<String>,
    pub expected_rank_reverses: Option<bool>,
    pub expected_rail_minus_terminal_raw_npv: Option<ExactRatio>,
    pub expected_rail_minus_terminal_raw_npv_display_m: Option<String>,
    pub expected_terminal_eaa_lead: Option<ExactRatio>,
    pub expected_terminal_eaa_lead_pct_1dp: Option<String>,
    pub expected_ranking_refusal_code: Option<String>,
    pub expected_ranking_refusal_exit: Option<u8>,
}

impl CapitalFixture {
    /// Strictly parse a `fquarry.gate_cap_01.fixture.v1` TOML fixture.
    ///
    /// Rejects any fixture missing `discount_convention` or `growth_basis` with
    /// `FQUARRY-REF-440` (exit 4) BEFORE arithmetic, and rejects any fixture missing
    /// `anchors`, `derivation`, or `synthetic = true`.
    pub fn parse_toml(raw: &str) -> Result<Self, CapRefusal> {
        let doc = parse_raw_toml(raw)?;
        let schema = req_str(&doc.top, "schema")?.to_string();
        if schema != CAP_FIXTURE_SCHEMA_V1 {
            return Err(CapRefusal::proof_failed(format!(
                "unsupported schema `{schema}`; expected `{CAP_FIXTURE_SCHEMA_V1}`"
            )));
        }
        let case_id = req_str(&doc.top, "case_id")?.to_string();
        let step_id = req_str(&doc.top, "step_id")?.to_string();
        let kind = CapitalFixtureKind::from_str_strict(req_str(&doc.top, "kind")?)?;
        let title = req_str(&doc.top, "title")?.to_string();
        let synthetic = req_bool(&doc.top, "synthetic")?;
        if !synthetic {
            return Err(CapRefusal::proof_failed(
                "GATE-CAP-01 M0 fixtures must set synthetic = true",
            ));
        }
        let is_mutation_diagnostic = req_bool(&doc.top, "is_mutation_diagnostic")?;
        let rounding_policy = req_str(&doc.top, "rounding_policy")?.to_string();
        if rounding_policy != "ADR-CORE-02/half-even" {
            return Err(CapRefusal::money_or_ratio(format!(
                "unexpected rounding_policy `{rounding_policy}`; expected `ADR-CORE-02/half-even`"
            )));
        }

        // Required valuation-basis gates BEFORE arithmetic (`FQUARRY-REF-440`, exit 4).
        let conv_raw = match doc.top.get("discount_convention") {
            Some(TomlVal::Str(s)) => s.as_str(),
            None => {
                return Err(CapRefusal::missing_or_mismatched_basis(
                    "fixture missing required `discount_convention`",
                ));
            }
            Some(_) => {
                return Err(CapRefusal::missing_or_mismatched_basis(
                    "fixture `discount_convention` must be a string",
                ));
            }
        };
        let discount_convention = DiscountConvention::from_str_strict(conv_raw)?;

        let growth_raw = match doc.top.get("growth_basis") {
            Some(TomlVal::Str(s)) => s.as_str(),
            None => {
                return Err(CapRefusal::missing_or_mismatched_basis(
                    "fixture missing required `growth_basis`",
                ));
            }
            Some(_) => {
                return Err(CapRefusal::missing_or_mismatched_basis(
                    "fixture `growth_basis` must be a string",
                ));
            }
        };
        let growth_basis = GrowthBasis::from_str_strict(growth_raw)?;

        let discount_rate = req_ratio(&doc.top, "discount_rate")?;

        let derivation = req_str(&doc.top, "derivation")?.to_string();
        if derivation.trim().is_empty() {
            return Err(CapRefusal::missing_or_mismatched_basis(
                "fixture `derivation` must be non-empty",
            ));
        }
        let anchors = match doc.top.get("anchors") {
            Some(TomlVal::StrArray(arr))
                if !arr.is_empty() && arr.iter().all(|a| !a.trim().is_empty()) =>
            {
                arr.clone()
            }
            _ => {
                return Err(CapRefusal::missing_or_mismatched_basis(
                    "fixture missing non-empty `anchors` array",
                ));
            }
        };

        let inputs_map = doc
            .sections
            .get("inputs")
            .ok_or_else(|| CapRefusal::proof_failed("fixture missing `[inputs]` section"))?;
        let expected_map = doc
            .sections
            .get("expected")
            .ok_or_else(|| CapRefusal::proof_failed("fixture missing `[expected]` section"))?;

        let mut e020_inputs = None;
        let mut dated_cash_flows = Vec::new();
        let mut expected_npv = None;
        let mut expected_npv_display_m = None;
        let mut expected_npv_display_4dp = None;
        let mut expected_npv_display_6dp = None;
        let mut expected_npv_cents = None;
        let mut expected_land_pv = None;
        let mut expected_land_pv_display_m = None;
        let mut expected_land_pv_cents = None;
        let mut expected_land_plus_mutation = None;
        let mut expected_land_plus_mutation_display_m = None;
        let mut expected_land_plus_mutation_cents = None;
        let mut negative_controls = Vec::new();
        let mut ranking_options = Vec::new();
        let mut common_service_basis_supplied = false;
        let mut closure_basis_supplied = false;
        let mut repeatability_basis_supplied = false;
        let mut expected_raw_npv_leader = None;
        let mut expected_eaa_leader = None;
        let mut expected_rank_reverses = None;
        let mut expected_rail_minus_terminal_raw_npv = None;
        let mut expected_rail_minus_terminal_raw_npv_display_m = None;
        let mut expected_terminal_eaa_lead = None;
        let mut expected_terminal_eaa_lead_pct_1dp = None;
        let mut expected_ranking_refusal_code = None;
        let mut expected_ranking_refusal_exit = None;

        match kind {
            CapitalFixtureKind::E020Dcf
            | CapitalFixtureKind::E020Land
            | CapitalFixtureKind::E020DayZeroMutation => {
                let horizon = u32::try_from(req_int(inputs_map, "horizon_years")?)
                    .map_err(|_| CapRefusal::money_or_ratio("invalid horizon_years"))?;
                let diag_land = match opt_str(inputs_map, "diagnostic_land_cash_m")? {
                    Some(s) => Some(ExactRatio::parse_canonical(s)?),
                    None => None,
                };
                let inputs_discount_rate = req_ratio(inputs_map, "discount_rate")?;
                if inputs_discount_rate != discount_rate {
                    return Err(CapRefusal::missing_or_mismatched_basis(format!(
                        "fixture header discount_rate ({discount_rate}) differs from [inputs].discount_rate ({inputs_discount_rate})"
                    )));
                }
                e020_inputs = Some(E020Inputs {
                    horizon_years: horizon,
                    annual_volume_mst: req_ratio(inputs_map, "annual_volume_mst")?,
                    initial_price_usd_per_st: req_ratio(inputs_map, "initial_price_usd_per_st")?,
                    price_growth_factor: req_ratio(inputs_map, "price_growth_factor")?,
                    initial_opex_usd_per_st: req_ratio(inputs_map, "initial_opex_usd_per_st")?,
                    opex_growth_factor: req_ratio(inputs_map, "opex_growth_factor")?,
                    annual_sustaining_capex_m: req_ratio(inputs_map, "annual_sustaining_capex_m")?,
                    day_zero_development_m: req_ratio(inputs_map, "day_zero_development_m")?,
                    year_10_closure_m: req_ratio(inputs_map, "year_10_closure_m")?,
                    year_10_land_cash_m: req_ratio(inputs_map, "year_10_land_cash_m")?,
                    diagnostic_land_cash_m: diag_land,
                    discount_rate: inputs_discount_rate,
                    omits_day_zero_development: req_bool(inputs_map, "omits_day_zero_development")?,
                });
                if let Some(arr) = doc.arrays.get("dated_cash_flows") {
                    for row in arr {
                        let year = u32::try_from(req_int(row, "year")?)
                            .map_err(|_| CapRefusal::money_or_ratio("invalid cash flow year"))?;
                        dated_cash_flows.push(DatedCashFlow {
                            year,
                            scope: CashFlowScope::from_str_tag(req_str(row, "scope")?),
                            amount_m: req_ratio(row, "amount_m")?,
                            display_6dp: opt_str(row, "display_6dp")?.map(str::to_string),
                        });
                    }
                }
                let exp_r = req_ratio(expected_map, "npv_exact_ratio")?;
                let exp_num = req_i128_str(expected_map, "npv_num")?;
                let exp_den = req_str(expected_map, "npv_den")?
                    .parse::<u128>()
                    .map_err(|_| CapRefusal::money_or_ratio("invalid npv_den"))?;
                if exp_r.num() != exp_num || exp_r.den() != exp_den {
                    return Err(CapRefusal::proof_failed(
                        "fixture npv_exact_ratio disagrees with npv_num/npv_den",
                    ));
                }
                expected_npv = Some(exp_r);
                expected_npv_display_m = Some(req_str(expected_map, "npv_display_m")?.to_string());
                expected_npv_display_4dp =
                    opt_str(expected_map, "npv_display_4dp")?.map(str::to_string);
                expected_npv_display_6dp =
                    opt_str(expected_map, "npv_display_6dp")?.map(str::to_string);
                expected_npv_cents = Some(req_i128_str(expected_map, "npv_cents")?);
                if let Some(s) = opt_str(expected_map, "land_pv_exact_ratio")? {
                    expected_land_pv = Some(ExactRatio::parse_canonical(s)?);
                    expected_land_pv_display_m =
                        Some(req_str(expected_map, "land_pv_display_m")?.to_string());
                    expected_land_pv_cents = Some(req_i128_str(expected_map, "land_pv_cents")?);
                }
                if let Some(s) = opt_str(expected_map, "land_plus_mutation_exact_ratio")? {
                    expected_land_plus_mutation = Some(ExactRatio::parse_canonical(s)?);
                    expected_land_plus_mutation_display_m =
                        Some(req_str(expected_map, "land_plus_mutation_display_m")?.to_string());
                    expected_land_plus_mutation_cents =
                        Some(req_i128_str(expected_map, "land_plus_mutation_cents")?);
                }
                if let Some(arr) = doc.arrays.get("negative_controls") {
                    for row in arr {
                        let exit_u8 = u8::try_from(req_int(row, "expected_exit")?)
                            .map_err(|_| CapRefusal::proof_failed("invalid expected_exit"))?;
                        negative_controls.push(CapitalNegativeControlSpec {
                            control_id: req_str(row, "control_id")?.to_string(),
                            description: req_str(row, "description")?.to_string(),
                            expected_npv: req_ratio(row, "expected_npv_exact_ratio")?,
                            expected_npv_display_m: req_str(row, "expected_npv_display_m")?
                                .to_string(),
                            expected_npv_cents: req_i128_str(row, "expected_npv_cents")?,
                            expected_refusal: req_str(row, "expected_refusal")?.to_string(),
                            expected_exit: exit_u8,
                        });
                    }
                }
            }
            CapitalFixtureKind::RankingDiagnostic => {
                common_service_basis_supplied =
                    req_bool(inputs_map, "common_service_basis_supplied")?;
                closure_basis_supplied = req_bool(inputs_map, "closure_basis_supplied")?;
                repeatability_basis_supplied =
                    req_bool(inputs_map, "repeatability_basis_supplied")?;
                let opts = doc.arrays.get("options").ok_or_else(|| {
                    CapRefusal::proof_failed("ranking diagnostic missing `[[options]]`")
                })?;
                for row in opts {
                    let life_years = u32::try_from(req_int(row, "life_years")?)
                        .map_err(|_| CapRefusal::money_or_ratio("invalid life_years"))?;
                    let cfs_raw = req_str_array(row, "cash_flows_m")?;
                    let mut cfs = Vec::with_capacity(cfs_raw.len());
                    for s in cfs_raw {
                        cfs.push(ExactRatio::parse_canonical(s)?);
                    }
                    ranking_options.push(RankingOptionSpec {
                        option_id: req_str(row, "option_id")?.to_string(),
                        label: req_str(row, "label")?.to_string(),
                        life_years,
                        initial_capex_m: req_ratio(row, "initial_capex_m")?,
                        comparison_only: req_bool(row, "comparison_only")?,
                        cash_flows_m: cfs,
                        expected_npv: req_ratio(row, "expected_npv_exact_ratio")?,
                        expected_npv_display_m: req_str(row, "expected_npv_display_m")?.to_string(),
                        expected_npv_cents: req_i128_str(row, "expected_npv_cents")?,
                        expected_eaa: req_ratio(row, "expected_eaa_exact_ratio")?,
                        expected_eaa_display_4dp: req_str(row, "expected_eaa_display_4dp")?
                            .to_string(),
                        expected_npv_over_capex: req_ratio(
                            row,
                            "expected_npv_over_capex_exact_ratio",
                        )?,
                        expected_npv_over_capex_display_4dp: req_str(
                            row,
                            "expected_npv_over_capex_display_4dp",
                        )?
                        .to_string(),
                    });
                }
                expected_raw_npv_leader =
                    Some(req_str(expected_map, "raw_npv_leader")?.to_string());
                expected_eaa_leader = Some(req_str(expected_map, "eaa_leader")?.to_string());
                expected_rank_reverses = Some(req_bool(expected_map, "rank_reverses_under_eaa")?);
                expected_rail_minus_terminal_raw_npv = Some(req_ratio(
                    expected_map,
                    "rail_minus_terminal_raw_npv_exact_ratio",
                )?);
                expected_rail_minus_terminal_raw_npv_display_m = Some(
                    req_str(expected_map, "rail_minus_terminal_raw_npv_display_m")?.to_string(),
                );
                expected_terminal_eaa_lead =
                    Some(req_ratio(expected_map, "terminal_eaa_lead_exact_ratio")?);
                expected_terminal_eaa_lead_pct_1dp =
                    Some(req_str(expected_map, "terminal_eaa_lead_pct_1dp")?.to_string());
                expected_ranking_refusal_code =
                    Some(req_str(expected_map, "ranking_refusal_code")?.to_string());
                expected_ranking_refusal_exit = Some(
                    u8::try_from(req_int(expected_map, "ranking_refusal_exit")?)
                        .map_err(|_| CapRefusal::proof_failed("invalid ranking_refusal_exit"))?,
                );
            }
        }

        Ok(Self {
            schema,
            case_id,
            step_id,
            kind,
            title,
            synthetic,
            is_mutation_diagnostic,
            rounding_policy,
            discount_convention,
            discount_rate,
            growth_basis,
            derivation,
            anchors,
            raw_digest: blake3_wire_digest(raw.as_bytes()),
            e020_inputs,
            dated_cash_flows,
            expected_npv,
            expected_npv_display_m,
            expected_npv_display_4dp,
            expected_npv_display_6dp,
            expected_npv_cents,
            expected_land_pv,
            expected_land_pv_display_m,
            expected_land_pv_cents,
            expected_land_plus_mutation,
            expected_land_plus_mutation_display_m,
            expected_land_plus_mutation_cents,
            negative_controls,
            ranking_options,
            common_service_basis_supplied,
            closure_basis_supplied,
            repeatability_basis_supplied,
            expected_raw_npv_leader,
            expected_eaa_leader,
            expected_rank_reverses,
            expected_rail_minus_terminal_raw_npv,
            expected_rail_minus_terminal_raw_npv_display_m,
            expected_terminal_eaa_lead,
            expected_terminal_eaa_lead_pct_1dp,
            expected_ranking_refusal_code,
            expected_ranking_refusal_exit,
        })
    }

    pub fn load_from_path(path: &Path) -> Result<Self, CapRefusal> {
        let raw = fs::read_to_string(path).map_err(|e| {
            CapRefusal::proof_failed(format!("failed reading fixture {}: {e}", path.display()))
        })?;
        Self::parse_toml(&raw)
    }
}

/// Load all four pinned GATE-CAP-01 fixtures from a directory on disk.
pub fn load_all_fixtures_from_dir(
    dir: &Path,
) -> Result<BTreeMap<String, CapitalFixture>, CapRefusal> {
    let mut out = BTreeMap::new();
    for &fid in &GATE_CAP_01_FIXTURE_IDS {
        let p = dir.join(format!("{fid}.toml"));
        let f = CapitalFixture::load_from_path(&p)?;
        if f.step_id != fid {
            return Err(CapRefusal::proof_failed(format!(
                "fixture {} declared step_id `{}` instead of `{fid}`",
                p.display(),
                f.step_id
            )));
        }
        out.insert(fid.to_string(), f);
    }
    Ok(out)
}

/// Load all four embedded pinned GATE-CAP-01 fixtures (offline, zero filesystem I/O).
pub fn load_pinned_fixtures() -> Result<BTreeMap<String, CapitalFixture>, CapRefusal> {
    let mut out = BTreeMap::new();
    for &(fid, raw) in &PINNED_GATE_CAP_01_FIXTURES {
        let f = CapitalFixture::parse_toml(raw)?;
        if f.step_id != fid {
            return Err(CapRefusal::proof_failed(format!(
                "pinned fixture `{fid}` declared mismatched step_id `{}`",
                f.step_id
            )));
        }
        out.insert(fid.to_string(), f);
    }
    Ok(out)
}

// ============================================================================
// 4. Pure exact rational calculators (zero floating point)
// ============================================================================

/// Compute exact rational power `base^exp` (`1.02^k`, `1.025^k`, `1.1^k`, etc.) with zero floats.
pub fn exact_power(base: ExactRatio, exp: u32) -> Result<ExactRatio, CapRefusal> {
    base.checked_pow(exp)
}

/// Derive the dated E020 cash-flow vector from stated parameters (`§26.8`, `E020`).
pub fn compute_e020_year_cash_flows(inputs: &E020Inputs) -> Result<Vec<DatedCashFlow>, CapRefusal> {
    if inputs.horizon_years == 0 {
        return Err(CapRefusal::missing_or_mismatched_basis(
            "horizon_years must be >= 1",
        ));
    }
    let mut flows = Vec::with_capacity(inputs.horizon_years as usize + 2);
    flows.push(DatedCashFlow {
        year: 0,
        scope: if inputs.omits_day_zero_development {
            CashFlowScope::DayZeroDevelopmentOmittedMutation
        } else {
            CashFlowScope::DayZeroDevelopment
        },
        amount_m: inputs.day_zero_development_m,
        display_6dp: Some(inputs.day_zero_development_m.round_half_even_dp(6)?),
    });

    for y in 1..=inputs.horizon_years {
        let exp = y - 1;
        let price_y = inputs
            .initial_price_usd_per_st
            .checked_mul(exact_power(inputs.price_growth_factor, exp)?)?;
        let opex_y = inputs
            .initial_opex_usd_per_st
            .checked_mul(exact_power(inputs.opex_growth_factor, exp)?)?;
        let unit_margin = price_y.checked_sub(opex_y)?;
        let gross_margin = inputs.annual_volume_mst.checked_mul(unit_margin)?;
        let after_sustaining = gross_margin.checked_sub(inputs.annual_sustaining_capex_m)?;
        let (amount_m, scope) = if y == inputs.horizon_years {
            (
                after_sustaining.checked_add(inputs.year_10_closure_m)?,
                CashFlowScope::OperatingSustainingAndClosure,
            )
        } else {
            (after_sustaining, CashFlowScope::OperatingAndSustaining)
        };
        flows.push(DatedCashFlow {
            year: y,
            scope,
            amount_m,
            display_6dp: Some(amount_m.round_half_even_dp(6)?),
        });
    }

    if !inputs.year_10_land_cash_m.is_zero() {
        flows.push(DatedCashFlow {
            year: inputs.horizon_years,
            scope: CashFlowScope::TerminalLandDisposition,
            amount_m: inputs.year_10_land_cash_m,
            display_6dp: Some(inputs.year_10_land_cash_m.round_half_even_dp(6)?),
        });
    }

    Ok(flows)
}

/// Present value of a dated cash-flow slice using exact `ExactRatio` arithmetic (end-year convention).
pub fn compute_dated_pv_exact(
    flows: &[DatedCashFlow],
    discount_rate: ExactRatio,
    convention: DiscountConvention,
) -> Result<ExactRatio, CapRefusal> {
    if convention != DiscountConvention::EndYear {
        return Err(CapRefusal::missing_or_mismatched_basis(format!(
            "exact rational M0 DCF requires EndYear convention; got `{}`",
            convention.as_str()
        )));
    }
    let one_plus_r = ExactRatio::from_int(1).checked_add(discount_rate)?;
    if !one_plus_r.is_positive() {
        return Err(CapRefusal::money_or_ratio(format!(
            "non-positive discount factor 1 + r = {one_plus_r}"
        )));
    }
    let mut total = ExactRatio::from_int(0);
    for flow in flows {
        let df = exact_power(one_plus_r, flow.year)?;
        let pv = flow.amount_m.checked_div(df)?;
        total = total.checked_add(pv)?;
    }
    Ok(total)
}

/// Present value of an indexed cash-flow vector `flows[t]` at year `t = 0..flows.len()` using
/// exact arbitrary-precision `BigRat` arithmetic (zero float, zero overflow for arbitrary horizons).
pub fn compute_dated_pv_big(
    flows: &[BigRat],
    discount_rate: &BigRat,
    convention: DiscountConvention,
) -> Result<BigRat, CapRefusal> {
    if convention != DiscountConvention::EndYear {
        return Err(CapRefusal::missing_or_mismatched_basis(format!(
            "exact rational PV requires EndYear convention; got `{}`",
            convention.as_str()
        )));
    }
    let one_plus_r = BigRat::one().add(discount_rate);
    if !one_plus_r.is_positive() {
        return Err(CapRefusal::money_or_ratio(
            "non-positive discount factor 1 + r in BigRat PV",
        ));
    }
    if flows.is_empty() {
        return Ok(BigRat::zero());
    }
    // Exact Horner evaluation: PV = c_0 + (c_1 + (... + c_{L-1}/(1+r)) / (1+r)) / (1+r).
    let mut acc = flows[flows.len() - 1].clone();
    for cf in flows[..flows.len() - 1].iter().rev() {
        acc = cf.add(&acc.div(&one_plus_r)?);
    }
    Ok(acc)
}

/// Exact rational annuity factor `AF(r, N) = (1 - (1 + r)^(-N)) / r = ((1 + r)^N - 1) / (r * (1 + r)^N)`.
pub fn compute_annuity_factor_exact(
    rate: ExactRatio,
    life_years: u32,
) -> Result<ExactRatio, CapRefusal> {
    if life_years == 0 {
        return Err(CapRefusal::money_or_ratio(
            "annuity factor requires life_years >= 1",
        ));
    }
    if !rate.is_positive() {
        return Err(CapRefusal::money_or_ratio(format!(
            "annuity factor requires positive discount rate; got {rate}"
        )));
    }
    let one_plus_r = ExactRatio::from_int(1).checked_add(rate)?;
    let pow_n = exact_power(one_plus_r, life_years)?;
    let num = pow_n.checked_sub(ExactRatio::from_int(1))?;
    let den = rate.checked_mul(pow_n)?;
    num.checked_div(den)
}

/// Exact equivalent annual amount `EAA = NPV / AF(r, N)`.
pub fn compute_eaa_exact(
    npv: ExactRatio,
    rate: ExactRatio,
    life_years: u32,
) -> Result<ExactRatio, CapRefusal> {
    let af = compute_annuity_factor_exact(rate, life_years)?;
    npv.checked_div(af)
}

/// Arbitrary-precision exact annuity factor `AF(r, N)` via `BigRat`.
pub fn compute_annuity_factor_big(rate: &BigRat, life_years: u32) -> Result<BigRat, CapRefusal> {
    if life_years == 0 {
        return Err(CapRefusal::money_or_ratio(
            "annuity factor requires life_years >= 1",
        ));
    }
    if !rate.is_positive() {
        return Err(CapRefusal::money_or_ratio(
            "annuity factor requires positive discount rate",
        ));
    }
    let one_plus_r = BigRat::one().add(rate);
    let pow_n = one_plus_r.pow(life_years);
    let num = pow_n.sub(&BigRat::one());
    let den = rate.mul(&pow_n);
    num.div(&den)
}

/// Arbitrary-precision exact equivalent annual amount `EAA = NPV / AF(r, N)` via `BigRat`.
pub fn compute_eaa_big(npv: &BigRat, rate: &BigRat, life_years: u32) -> Result<BigRat, CapRefusal> {
    let af = compute_annuity_factor_big(rate, life_years)?;
    npv.div(&af)
}

/// Evaluate an E020 finite-life DCF from stated inputs, requiring valid convention and growth basis.
pub fn evaluate_e020_dcf(
    inputs: &E020Inputs,
    convention: DiscountConvention,
    growth_basis: GrowthBasis,
) -> Result<E020Evaluation, CapRefusal> {
    if growth_basis != GrowthBasis::AnnualCompoundedFromYear1Base {
        return Err(CapRefusal::missing_or_mismatched_basis(format!(
            "E020 DCF requires AnnualCompoundedFromYear1Base growth_basis; got `{}`",
            growth_basis.as_str()
        )));
    }
    let dated_flows = compute_e020_year_cash_flows(inputs)?;
    let npv = compute_dated_pv_exact(&dated_flows, inputs.discount_rate, convention)?;
    Ok(E020Evaluation {
        dated_flows,
        npv,
        npv_display_m: npv.round_half_even_dp(2)?,
        npv_display_4dp: npv.round_half_even_dp(4)?,
        npv_display_6dp: npv.round_half_even_dp(6)?,
        npv_cents: npv.round_half_even_cents_from_millions()?,
    })
}

/// Enforce ADJ-X2-3: a candidate reporting `$114.07M` (`E020_DAY_ZERO_MUTATION_EXACT_STR`) as the
/// answer of an unmutated E020 fixture MUST fail with `FQUARRY-REF-439` (exit 8).
pub fn reject_unmutated_candidate_claiming_114_07(
    candidate_npv: ExactRatio,
    fixture: &CapitalFixture,
) -> Result<(), CapRefusal> {
    let expected_npv = fixture
        .expected_npv
        .ok_or_else(|| CapRefusal::proof_failed("fixture missing expected_npv"))?;
    let mut_ratio = ExactRatio::parse_canonical(E020_DAY_ZERO_MUTATION_EXACT_STR)?;
    if !fixture.is_mutation_diagnostic
        && (candidate_npv == mut_ratio || candidate_npv.round_half_even_dp(2)? == "114.07")
    {
        return Err(CapRefusal::proof_failed(format!(
            "candidate reported day-zero-omitted diagnostic $114.07M ({candidate_npv}) as the unmutated E020 answer (expected {expected_npv}, $104.07M; ADJ-X2-3)"
        )));
    }
    if candidate_npv != expected_npv {
        return Err(CapRefusal::proof_failed(format!(
            "candidate NPV {candidate_npv} differs from fixture expected {expected_npv}"
        )));
    }
    Ok(())
}

/// Evaluate the B8 terminal-vs-rail unequal-life ranking diagnostic (X7 §2.4, ADJ-X7-6, §26.6).
pub fn evaluate_ranking_diagnostic(
    fixture: &CapitalFixture,
) -> Result<RankingDiagnosticOutput, CapRefusal> {
    if fixture.kind != CapitalFixtureKind::RankingDiagnostic {
        return Err(CapRefusal::proof_failed(
            "evaluate_ranking_diagnostic requires a ranking_diagnostic fixture",
        ));
    }
    let mut metrics = Vec::with_capacity(fixture.ranking_options.len());
    for opt in &fixture.ranking_options {
        let flows: Vec<DatedCashFlow> = opt
            .cash_flows_m
            .iter()
            .enumerate()
            .map(|(y, &amt)| DatedCashFlow {
                year: y as u32,
                scope: if y == 0 {
                    CashFlowScope::DayZeroDevelopment
                } else {
                    CashFlowScope::OperatingAndSustaining
                },
                amount_m: amt,
                display_6dp: None,
            })
            .collect();
        let npv =
            compute_dated_pv_exact(&flows, fixture.discount_rate, fixture.discount_convention)?;
        let npv_display_m = npv.round_half_even_dp(2)?;
        let npv_cents = npv.round_half_even_cents_from_millions()?;
        let eaa = compute_eaa_exact(npv, fixture.discount_rate, opt.life_years)?;
        let eaa_display_4dp = eaa.round_half_even_dp(4)?;
        let npv_over_capex = npv.checked_div(opt.initial_capex_m)?;
        let npv_over_capex_display_4dp = npv_over_capex.round_half_even_dp(4)?;

        // Never regenerate expected values: strictly cross-check against fixture constants.
        if npv != opt.expected_npv
            || npv_display_m != opt.expected_npv_display_m
            || npv_cents != opt.expected_npv_cents
            || eaa != opt.expected_eaa
            || eaa_display_4dp != opt.expected_eaa_display_4dp
            || npv_over_capex != opt.expected_npv_over_capex
            || npv_over_capex_display_4dp != opt.expected_npv_over_capex_display_4dp
        {
            return Err(CapRefusal::proof_failed(format!(
                "ranking diagnostic option `{}` mismatch vs fixture constants",
                opt.option_id
            )));
        }
        metrics.push(RankingOptionMetrics {
            option_id: opt.option_id.clone(),
            label: opt.label.clone(),
            life_years: opt.life_years,
            initial_capex_m: opt.initial_capex_m,
            comparison_only: opt.comparison_only,
            npv,
            npv_display_m,
            npv_cents,
            eaa,
            eaa_display_4dp,
            npv_over_capex,
            npv_over_capex_display_4dp,
        });
    }

    let primary: Vec<&RankingOptionMetrics> =
        metrics.iter().filter(|m| !m.comparison_only).collect();
    if primary.len() < 2 {
        return Err(CapRefusal::proof_failed(
            "ranking diagnostic requires at least two primary options",
        ));
    }
    let raw_npv_leader = primary
        .iter()
        .max_by(|a, b| a.npv.cmp(&b.npv))
        .expect("primary non-empty")
        .option_id
        .clone();
    let eaa_leader = primary
        .iter()
        .max_by(|a, b| a.eaa.cmp(&b.eaa))
        .expect("primary non-empty")
        .option_id
        .clone();
    let rank_reverses_under_eaa = raw_npv_leader != eaa_leader;

    let terminal = primary
        .iter()
        .find(|m| m.option_id == "terminal")
        .ok_or_else(|| CapRefusal::proof_failed("missing `terminal` option"))?;
    let rail_yard = primary
        .iter()
        .find(|m| m.option_id == "rail_yard")
        .ok_or_else(|| CapRefusal::proof_failed("missing `rail_yard` option"))?;

    let rail_minus_terminal_raw_npv = rail_yard.npv.checked_sub(terminal.npv)?;
    let rail_minus_terminal_raw_npv_display_m =
        rail_minus_terminal_raw_npv.round_half_even_dp(2)?;
    let terminal_eaa_lead_ratio = terminal
        .eaa
        .checked_sub(rail_yard.eaa)?
        .checked_div(rail_yard.eaa)?;
    let terminal_eaa_lead_pct_1dp = terminal_eaa_lead_ratio
        .checked_mul(ExactRatio::from_int(100))?
        .round_half_even_dp(1)?;

    let lives: BTreeSet<u32> = primary.iter().map(|m| m.life_years).collect();
    let basis_complete = fixture.common_service_basis_supplied
        && fixture.closure_basis_supplied
        && fixture.repeatability_basis_supplied;
    let ranking_disposition = if lives.len() > 1 && !basis_complete {
        Err(CapRefusal::missing_or_mismatched_basis(
            "unequal-life project ranking (Terminal 5 yr vs Rail yard 7 yr) refused until common service, closure and repeatability basis is supplied (G-CAP-1, INV-CAP-1, X7 §2.4, ADJ-X7-6)",
        ))
    } else {
        Ok(eaa_leader.clone())
    };

    Ok(RankingDiagnosticOutput {
        options: metrics,
        raw_npv_leader,
        eaa_leader,
        rank_reverses_under_eaa,
        rail_minus_terminal_raw_npv,
        rail_minus_terminal_raw_npv_display_m,
        terminal_eaa_lead_ratio,
        terminal_eaa_lead_pct_1dp,
        ranking_disposition,
    })
}

// ============================================================================
// 5. Case & control execution with canonical JCS outputs
// ============================================================================

/// Result of executing one GATE-CAP-01 roster case (`e020-dcf`, `e020-land`, `e020-day-zero-mutation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub cut: String,
    pub is_mutation_diagnostic: bool,
    pub npv_exact_ratio: String,
    pub npv_display_m: String,
    pub npv_cents: i128,
    pub fixture_digest: WireDigest,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Result of executing one GATE-CAP-01 mutated or ranking-refusal control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapControlResult {
    pub control_id: String,
    pub expected_refusal: String,
    pub actual_refusal: String,
    pub expected_exit: u8,
    pub actual_exit: u8,
    pub observed_npv_exact_ratio: Option<String>,
    pub observed_npv_display_m: Option<String>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute one GATE-CAP-01 roster case against its pinned fixture constants.
pub fn run_case(fixture: &CapitalFixture, cut: &str) -> Result<CapCaseResult, CapRefusal> {
    let inputs = fixture
        .e020_inputs
        .as_ref()
        .ok_or_else(|| CapRefusal::proof_failed("run_case requires an E020 fixture"))?;
    let eval = evaluate_e020_dcf(inputs, fixture.discount_convention, fixture.growth_basis)?;

    // Cross-check every dated cash flow against the fixture's independently derived vector.
    if eval.dated_flows.len() != fixture.dated_cash_flows.len() {
        return Err(CapRefusal::proof_failed(format!(
            "case `{}` computed {} dated cash flows, fixture has {}",
            fixture.case_id,
            eval.dated_flows.len(),
            fixture.dated_cash_flows.len()
        )));
    }
    for (computed, expected) in eval.dated_flows.iter().zip(&fixture.dated_cash_flows) {
        if computed.year != expected.year
            || computed.scope != expected.scope
            || computed.amount_m != expected.amount_m
            || computed.display_6dp != expected.display_6dp
        {
            return Err(CapRefusal::proof_failed(format!(
                "case `{}` year-{} flow mismatch: computed {} ({:?}), fixture {} ({:?})",
                fixture.case_id,
                computed.year,
                computed.amount_m,
                computed.display_6dp,
                expected.amount_m,
                expected.display_6dp
            )));
        }
    }

    let exp_npv = fixture
        .expected_npv
        .ok_or_else(|| CapRefusal::proof_failed("fixture missing expected_npv"))?;
    let exp_disp = fixture
        .expected_npv_display_m
        .as_deref()
        .ok_or_else(|| CapRefusal::proof_failed("fixture missing expected_npv_display_m"))?;
    let exp_cents = fixture
        .expected_npv_cents
        .ok_or_else(|| CapRefusal::proof_failed("fixture missing expected_npv_cents"))?;

    if eval.npv != exp_npv || eval.npv_display_m != exp_disp || eval.npv_cents != exp_cents {
        return Err(CapRefusal::proof_failed(format!(
            "case `{}` NPV mismatch: computed {} (${}M, {} cents) vs fixture {} (${}M, {} cents)",
            fixture.case_id,
            eval.npv,
            eval.npv_display_m,
            eval.npv_cents,
            exp_npv,
            exp_disp,
            exp_cents
        )));
    }
    if let Some(exp_4dp) = fixture.expected_npv_display_4dp.as_deref()
        && eval.npv_display_4dp != exp_4dp
    {
        return Err(CapRefusal::proof_failed(format!(
            "case `{}` 4dp display mismatch: computed {} vs fixture {exp_4dp}",
            fixture.case_id, eval.npv_display_4dp
        )));
    }
    if let Some(exp_6dp) = fixture.expected_npv_display_6dp.as_deref()
        && eval.npv_display_6dp != exp_6dp
    {
        return Err(CapRefusal::proof_failed(format!(
            "case `{}` 6dp display mismatch: computed {} vs fixture {exp_6dp}",
            fixture.case_id, eval.npv_display_6dp
        )));
    }

    // Extra variant checks:
    let mut extra_land_pv: Option<String> = None;
    let mut extra_land_plus_mut: Option<String> = None;
    if fixture.kind == CapitalFixtureKind::E020Land {
        let land_pv = inputs.year_10_land_cash_m.checked_div(exact_power(
            ExactRatio::from_int(1).checked_add(inputs.discount_rate)?,
            inputs.horizon_years,
        )?)?;
        let land_disp = land_pv.round_half_even_dp(2)?;
        let land_cents = land_pv.round_half_even_cents_from_millions()?;
        if Some(land_pv) != fixture.expected_land_pv
            || Some(land_disp.as_str()) != fixture.expected_land_pv_display_m.as_deref()
            || Some(land_cents) != fixture.expected_land_pv_cents
        {
            return Err(CapRefusal::proof_failed(format!(
                "case `{}` land PV mismatch: computed {land_pv} (${land_disp}M, {land_cents} cents)",
                fixture.case_id
            )));
        }
        extra_land_pv = Some(land_pv.to_canonical_string());
    }
    if fixture.kind == CapitalFixtureKind::E020DayZeroMutation {
        if !fixture.is_mutation_diagnostic || !inputs.omits_day_zero_development {
            return Err(CapRefusal::proof_failed(
                "e020-day-zero-mutation must be labelled is_mutation_diagnostic = true (ADJ-X2-3)",
            ));
        }
        let diag_land = inputs.diagnostic_land_cash_m.ok_or_else(|| {
            CapRefusal::proof_failed("e020-day-zero-mutation missing diagnostic_land_cash_m")
        })?;
        let land_pv = diag_land.checked_div(exact_power(
            ExactRatio::from_int(1).checked_add(inputs.discount_rate)?,
            inputs.horizon_years,
        )?)?;
        let land_plus_mut = eval.npv.checked_add(land_pv)?;
        let lpm_disp = land_plus_mut.round_half_even_dp(2)?;
        let lpm_cents = land_plus_mut.round_half_even_cents_from_millions()?;
        if Some(land_plus_mut) != fixture.expected_land_plus_mutation
            || Some(lpm_disp.as_str()) != fixture.expected_land_plus_mutation_display_m.as_deref()
            || Some(lpm_cents) != fixture.expected_land_plus_mutation_cents
        {
            return Err(CapRefusal::proof_failed(format!(
                "case `{}` land-plus-mutation diagnostic mismatch: computed {land_plus_mut} (${lpm_disp}M, {lpm_cents} cents)",
                fixture.case_id
            )));
        }
        extra_land_plus_mut = Some(land_plus_mut.to_canonical_string());
    }

    let exact_str = eval.npv.to_canonical_string();

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        case_id: &'a str,
        cut: &'a str,
        is_mutation_diagnostic: bool,
        land_plus_mutation_exact_ratio: Option<&'a str>,
        land_pv_exact_ratio: Option<&'a str>,
        npv_cents: String,
        npv_display_m: &'a str,
        npv_exact_ratio: &'a str,
        step_id: &'a str,
        synthetic: bool,
    }
    let payload = CanonicalCaseOutput {
        case_id: &fixture.case_id,
        cut,
        is_mutation_diagnostic: fixture.is_mutation_diagnostic,
        land_plus_mutation_exact_ratio: extra_land_plus_mut.as_deref(),
        land_pv_exact_ratio: extra_land_pv.as_deref(),
        npv_cents: eval.npv_cents.to_string(),
        npv_display_m: &eval.npv_display_m,
        npv_exact_ratio: &exact_str,
        step_id: &fixture.step_id,
        synthetic: fixture.synthetic,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| CapRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| CapRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(CapCaseResult {
        case_id: fixture.case_id.clone(),
        step_id: fixture.step_id.clone(),
        cut: cut.to_string(),
        is_mutation_diagnostic: fixture.is_mutation_diagnostic,
        npv_exact_ratio: exact_str,
        npv_display_m: eval.npv_display_m,
        npv_cents: eval.npv_cents,
        fixture_digest: fixture.raw_digest.clone(),
        canonical_output_json,
        output_digest,
    })
}

/// Execute one GATE-CAP-01 mutated or ranking-refusal control against the loaded fixtures.
pub fn run_control(
    control_id: &str,
    fixtures: &BTreeMap<String, CapitalFixture>,
    cut: &str,
) -> Result<CapControlResult, CapRefusal> {
    let mut eaa_lead: Option<(String, String)> = None;
    let (expected_code, expected_exit, actual_err, obs_ratio, obs_disp) = match control_id {
        "mutation-drop-closure" => {
            let f = fixtures
                .get("e020-dcf")
                .ok_or_else(|| CapRefusal::proof_failed("missing e020-dcf fixture"))?;
            let spec = f
                .negative_controls
                .iter()
                .find(|c| c.control_id == "mutation-drop-closure")
                .ok_or_else(|| {
                    CapRefusal::proof_failed("missing mutation-drop-closure control in e020-dcf")
                })?;
            let mut mutated = f
                .e020_inputs
                .clone()
                .ok_or_else(|| CapRefusal::proof_failed("missing e020_inputs"))?;
            mutated.year_10_closure_m = ExactRatio::from_int(0);
            let eval = evaluate_e020_dcf(&mutated, f.discount_convention, f.growth_basis)?;
            if eval.npv != spec.expected_npv
                || eval.npv_display_m != spec.expected_npv_display_m
                || eval.npv_cents != spec.expected_npv_cents
            {
                return Err(CapRefusal::proof_failed(format!(
                    "mutation-drop-closure computed {} (${}M, {} cents), fixture expects {} (${}M, {} cents)",
                    eval.npv,
                    eval.npv_display_m,
                    eval.npv_cents,
                    spec.expected_npv,
                    spec.expected_npv_display_m,
                    spec.expected_npv_cents
                )));
            }
            let base_npv = f.expected_npv.expect("e020-dcf expected_npv");
            if eval.npv == base_npv || eval.npv_display_m == "104.07" {
                return Err(CapRefusal::proof_failed(
                    "mutation-drop-closure unexpectedly matched $104.07M",
                ));
            }
            let err = CapRefusal::proof_failed(format!(
                "dropped year-10 closure produces ${}M ({}), never unmutated $104.07M ({base_npv}) (INV-CAP-1)",
                eval.npv_display_m, eval.npv
            ));
            (
                spec.expected_refusal.as_str(),
                spec.expected_exit,
                err,
                Some(eval.npv.to_canonical_string()),
                Some(eval.npv_display_m),
            )
        }
        "mutation-move-day-zero" => {
            let f = fixtures
                .get("e020-dcf")
                .ok_or_else(|| CapRefusal::proof_failed("missing e020-dcf fixture"))?;
            let spec = f
                .negative_controls
                .iter()
                .find(|c| c.control_id == "mutation-move-day-zero")
                .ok_or_else(|| {
                    CapRefusal::proof_failed("missing mutation-move-day-zero control in e020-dcf")
                })?;
            let inputs = f
                .e020_inputs
                .as_ref()
                .ok_or_else(|| CapRefusal::proof_failed("missing e020_inputs"))?;
            let mut flows = compute_e020_year_cash_flows(inputs)?;
            // Move -$10M development spend from year 0 to year 1 (INV-CAP-1 control).
            let dev_flow = flows
                .iter_mut()
                .find(|cf| cf.year == 0)
                .ok_or_else(|| CapRefusal::proof_failed("missing year-0 flow"))?;
            dev_flow.year = 1;
            let npv = compute_dated_pv_exact(&flows, inputs.discount_rate, f.discount_convention)?;
            let disp = npv.round_half_even_dp(2)?;
            let cents = npv.round_half_even_cents_from_millions()?;
            if npv != spec.expected_npv
                || disp != spec.expected_npv_display_m
                || cents != spec.expected_npv_cents
            {
                return Err(CapRefusal::proof_failed(format!(
                    "mutation-move-day-zero computed {npv} (${disp}M, {cents} cents), fixture expects {} (${}M, {} cents)",
                    spec.expected_npv, spec.expected_npv_display_m, spec.expected_npv_cents
                )));
            }
            let base_npv = f.expected_npv.expect("e020-dcf expected_npv");
            if npv == base_npv || disp == "104.07" {
                return Err(CapRefusal::proof_failed(
                    "mutation-move-day-zero unexpectedly matched $104.07M",
                ));
            }
            let err = CapRefusal::proof_failed(format!(
                "moving -$10M development to year 1 produces ${disp}M ({npv}), never unmutated $104.07M ({base_npv}) (INV-CAP-1)"
            ));
            (
                spec.expected_refusal.as_str(),
                spec.expected_exit,
                err,
                Some(npv.to_canonical_string()),
                Some(disp),
            )
        }
        "ranking-diagnostic" => {
            let f = fixtures
                .get("b8-terminal-vs-rail-diagnostic")
                .ok_or_else(|| {
                    CapRefusal::proof_failed("missing b8-terminal-vs-rail-diagnostic fixture")
                })?;
            let diag = evaluate_ranking_diagnostic(f)?;
            if Some(diag.raw_npv_leader.as_str()) != f.expected_raw_npv_leader.as_deref()
                || Some(diag.eaa_leader.as_str()) != f.expected_eaa_leader.as_deref()
                || Some(diag.rank_reverses_under_eaa) != f.expected_rank_reverses
                || Some(diag.rail_minus_terminal_raw_npv) != f.expected_rail_minus_terminal_raw_npv
                || Some(diag.rail_minus_terminal_raw_npv_display_m.as_str())
                    != f.expected_rail_minus_terminal_raw_npv_display_m.as_deref()
                || Some(diag.terminal_eaa_lead_ratio) != f.expected_terminal_eaa_lead
                || Some(diag.terminal_eaa_lead_pct_1dp.as_str())
                    != f.expected_terminal_eaa_lead_pct_1dp.as_deref()
            {
                return Err(CapRefusal::proof_failed(
                    "ranking-diagnostic summary disagrees with fixture constants",
                ));
            }
            let err = diag.ranking_disposition.err().ok_or_else(|| {
                CapRefusal::proof_failed(
                    "ranking-diagnostic unexpectedly allowed ranking without common basis",
                )
            })?;
            let exp_code = f
                .expected_ranking_refusal_code
                .as_deref()
                .unwrap_or(FQUARRY_REF_440);
            let exp_exit = f
                .expected_ranking_refusal_exit
                .unwrap_or(FQUARRY_REF_440_EXIT);
            eaa_lead = Some((
                diag.terminal_eaa_lead_ratio.to_canonical_string(),
                diag.terminal_eaa_lead_pct_1dp,
            ));
            (exp_code, exp_exit, err, None, None)
        }
        other => {
            return Err(CapRefusal::proof_failed(format!(
                "unregistered GATE-CAP-01 control `{other}`"
            )));
        }
    };

    if actual_err.code != expected_code || actual_err.exit_code != expected_exit {
        return Err(CapRefusal::proof_failed(format!(
            "control `{control_id}` expected {expected_code} (exit {expected_exit}), got {} (exit {})",
            actual_err.code, actual_err.exit_code
        )));
    }

    #[derive(Serialize)]
    struct CanonicalControlOutput<'a> {
        actual_exit: u8,
        actual_refusal: &'a str,
        control_id: &'a str,
        cut: &'a str,
        expected_exit: u8,
        expected_refusal: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        observed_npv_display_m: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        observed_npv_exact_ratio: Option<&'a str>,
        synthetic: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        terminal_eaa_lead_exact_ratio: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        terminal_eaa_lead_pct_1dp: Option<&'a str>,
    }
    let payload = CanonicalControlOutput {
        actual_exit: actual_err.exit_code,
        actual_refusal: &actual_err.code,
        control_id,
        cut,
        expected_exit,
        expected_refusal: expected_code,
        observed_npv_display_m: obs_disp.as_deref(),
        observed_npv_exact_ratio: obs_ratio.as_deref(),
        synthetic: true,
        terminal_eaa_lead_exact_ratio: eaa_lead.as_ref().map(|(ratio, _)| ratio.as_str()),
        terminal_eaa_lead_pct_1dp: eaa_lead.as_ref().map(|(_, pct)| pct.as_str()),
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| CapRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| CapRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(CapControlResult {
        control_id: control_id.to_string(),
        expected_refusal: expected_code.to_string(),
        actual_refusal: actual_err.code,
        expected_exit,
        actual_exit: actual_err.exit_code,
        observed_npv_exact_ratio: obs_ratio,
        observed_npv_display_m: obs_disp,
        canonical_output_json,
        output_digest,
    })
}

// ============================================================================
// 6. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_cap_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_CAP_01_MUTATED_CONTROLS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-CAP-01` (all four TOML fixtures).
pub fn gate_cap_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_CAP_01_FIXTURES
        .iter()
        .map(|&(fid, raw)| PinnedInput {
            name: fid.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateCap01V1`.
///
/// Consumes only `bundle.inputs` (verifying all four pinned fixture BLAKE3-256 digests) and the
/// trust-root-validated typed `argv` (`--mode deterministic --cut <cut>`), recomputes all three
/// E020 roster cases plus all three mutated/ranking controls from scratch, and returns their six
/// canonical `OutputDigest`s.
pub fn rerun_gate_cap_01_v1(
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

    let fixtures = load_pinned_fixtures().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("failed parsing pinned GATE-CAP-01 fixtures: {e}"),
    })?;
    for &fid in &GATE_CAP_01_FIXTURE_IDS {
        let fix = fixtures
            .get(fid)
            .ok_or_else(|| VerifyFailure::RerunExecutionFailed {
                detail: format!("missing pinned GATE-CAP-01 fixture `{fid}`"),
            })?;
        let matched = inputs
            .iter()
            .any(|inp| inp.name == fid && inp.digest == fix.raw_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: fid.to_string(),
                detail: format!(
                    "bundle pinned inputs missing or mismatched digest for `{fid}` (expected {})",
                    fix.raw_digest
                ),
            });
        }
    }

    let mut outputs =
        Vec::with_capacity(GATE_CAP_01_STEP_IDS.len() + GATE_CAP_01_MUTATED_CONTROLS.len());
    for &step_id in &GATE_CAP_01_STEP_IDS {
        let fix = fixtures
            .get(step_id)
            .ok_or_else(|| VerifyFailure::RerunExecutionFailed {
                detail: format!("missing fixture for step `{step_id}`"),
            })?;
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {e}", fix.case_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &ctrl in &GATE_CAP_01_MUTATED_CONTROLS {
        let res = run_control(ctrl, &fixtures, cut_val).map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: format!("control `{ctrl}` failed: {e}"),
            }
        })?;
        outputs.push(OutputDigest {
            name: res.control_id,
            digest: res.output_digest,
        });
    }
    Ok(outputs)
}
