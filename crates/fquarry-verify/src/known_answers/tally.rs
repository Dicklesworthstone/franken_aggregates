//! GATE-TALLY-01 M0 known-answer battery (`TALLY-01`..`TALLY-13`, deterministic WLS,
//! moisture covariance propagation, constrained empty-pile `I >= 0` optimum and `chi_bar^2`
//! boundary null with seeded Philox4x32-10 Monte-Carlo replication, shared-bias joint `chi^2`,
//! reservation/partial/retry/settle/conflict state machine, `KA-AGG-18` synthetic reclaim,
//! Clause 8 estimate-vs-attribution & `alpha`-invariance, and exact integer custody quanta).
//!
//! Std-only, `#![forbid(unsafe_code)]`, **zero-float** verifier module (WP-10 / BD-021.06 /
//! `fq-caz`, plan §§17.1–17.8, `B2_refuters.py`, `x5_b2_audit.py` §§5 & 8, `R3-cod_3-02`,
//! `ADR-TALLY-01..04`, `ADJ-X5-3`, `ADJ-X8-1`, `ADJ-E1-07`, `ADJ-E1-10`, `ADJ-E1-29`).
//! Keeps `fquarry-verify`'s audited TCB boundary free of `fquarry-core`, external TOML crates,
//! and floating-point arithmetic (`G-SCOPE-1`, `ADR-VERIFY-06`).
//!
//! Covers M0 exit only (`fquarry-tally` production types are `BD-028` at M1; M1 nonlinear WLS,
//! `>= 200`-replicate coverage, and dead-detector control are `BD-029`). Types defined here are
//! fixture-local mirrors of §17.4.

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

/// Canonical gate identifier for M0 Tally known answers (§17.8, §45.3).
pub const GATE_TALLY_01_ID: &str = "GATE-TALLY-01";
/// Canonical step-roster identifier for `GATE-TALLY-01` M0.
pub const GATE_TALLY_01_ROSTER_ID: &str = "gate-tally-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-TALLY-01`.
pub const GATE_TALLY_01_CUT: &str = "m0-gate-tally-01-cut-001";
/// Fixture schema version string.
pub const TALLY_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_tally_01.fixture.v1";

/// Exact international pound conversion: 1 short ton = 0.90718474 metric tonnes = 45,359,237 / 50,000,000.
pub const METRIC_TONNES_PER_SHORT_TON_NUM: i128 = 45_359_237;
pub const METRIC_TONNES_PER_SHORT_TON_DEN: u128 = 50_000_000;

/// Registered refusal codes and exits used by GATE-TALLY-01 M0 (`registries/refusals.toml`).
pub const FQUARRY_REF_117: &str = "FQUARRY-REF-117";
pub const FQUARRY_REF_117_EXIT: u8 = 3;
pub const FQUARRY_REF_201: &str = "FQUARRY-REF-201";
pub const FQUARRY_REF_201_EXIT: u8 = 3;
pub const FQUARRY_REF_233: &str = "FQUARRY-REF-233";
pub const FQUARRY_REF_233_EXIT: u8 = 8;
pub const FQUARRY_REF_302: &str = "FQUARRY-REF-302";
pub const FQUARRY_REF_302_EXIT: u8 = 6;
pub const FQUARRY_REF_306: &str = "FQUARRY-REF-306";
pub const FQUARRY_REF_306_EXIT: u8 = 6;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_850: &str = "FQUARRY-REF-850";
pub const FQUARRY_REF_850_EXIT: u8 = 6;
pub const FQUARRY_REF_851: &str = "FQUARRY-REF-851";
pub const FQUARRY_REF_851_EXIT: u8 = 4;
pub const FQUARRY_REF_852: &str = "FQUARRY-REF-852";
pub const FQUARRY_REF_852_EXIT: u8 = 6;
pub const FQUARRY_REF_853: &str = "FQUARRY-REF-853";
pub const FQUARRY_REF_853_EXIT: u8 = 3;
pub const FQUARRY_REF_854: &str = "FQUARRY-REF-854";
pub const FQUARRY_REF_854_EXIT: u8 = 4;

/// Registered positive/battery step roster in required order (`fq-caz`).
pub const GATE_TALLY_01_STEP_IDS: [&str; 13] = [
    "tally-01", "tally-02", "tally-03", "tally-04", "tally-05", "tally-06", "tally-07", "tally-08",
    "tally-09", "tally-10", "tally-11", "tally-12", "tally-13",
];

/// Registered case IDs corresponding to `GATE_TALLY_01_STEP_IDS`.
pub const GATE_TALLY_01_CASE_IDS: [&str; 13] = [
    "TALLY-01", "TALLY-02", "TALLY-03", "TALLY-04", "TALLY-05", "TALLY-06", "TALLY-07", "TALLY-08",
    "TALLY-09", "TALLY-10", "TALLY-11", "TALLY-12", "TALLY-13",
];

/// Registered named negative and foil controls in canonical order (`fq-caz`).
pub const GATE_TALLY_01_CONTROLS: [&str; 20] = [
    "neg-tally-02-gross-error",
    "neg-tally-03-rank-deficit",
    "foil-tally-04-drop-moisture-cov",
    "neg-tally-05-unconstrained-negative-i1",
    "neg-tally-05-clip-to-zero-imbalance",
    "neg-tally-05-unclosed-promotion",
    "foil-tally-06-block-diagonal",
    "foil-tally-06-same-sign",
    "neg-tally-07-unsupported-residual",
    "neg-tally-10-stale-reservation",
    "neg-tally-10-changed-payload",
    "neg-tally-10-absent-scale-action",
    "neg-tally-10-categorical-preaudit",
    "neg-tally-11-rehandle-destination-mutated",
    "neg-tally-11-hold-epoch-mutated",
    "neg-tally-11-segregation-mutated",
    "neg-tally-12-unexplained-residual-post",
    "neg-tally-13-manufactured-mass",
    "neg-tally-13-negative-stock",
    "neg-tally-13-unclosed-balance",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateTally01V1`.
pub const PINNED_GATE_TALLY_01_FIXTURES: [(&str, &str); 13] = [
    (
        "tally-01",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-01.toml"),
    ),
    (
        "tally-02",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-02.toml"),
    ),
    (
        "tally-03",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-03.toml"),
    ),
    (
        "tally-04",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-04.toml"),
    ),
    (
        "tally-05",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-05.toml"),
    ),
    (
        "tally-06",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-06.toml"),
    ),
    (
        "tally-07",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-07.toml"),
    ),
    (
        "tally-08",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-08.toml"),
    ),
    (
        "tally-09",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-09.toml"),
    ),
    (
        "tally-10",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-10.toml"),
    ),
    (
        "tally-11",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-11.toml"),
    ),
    (
        "tally-12",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-12.toml"),
    ),
    (
        "tally-13",
        include_str!("../../fixtures/known_answers/gate-tally-01/tally-13.toml"),
    ),
];

/// Fixed-point decimal precision used for zero-float transcendental evaluations (`10^24`).
pub const FP_DECIMALS: u32 = 24;

// ============================================================================
// Refusal Type
// ============================================================================

/// Typed battery refusal carrying its registered refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TallyRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl TallyRefusal {
    pub fn conservation_violation(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_117.to_string(),
            exit_code: FQUARRY_REF_117_EXIT,
            detail: detail.into(),
        }
    }

    pub fn outside_observability(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_201.to_string(),
            exit_code: FQUARRY_REF_201_EXIT,
            detail: detail.into(),
        }
    }

    pub fn stale_basis(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_302.to_string(),
            exit_code: FQUARRY_REF_302_EXIT,
            detail: detail.into(),
        }
    }

    pub fn occurrence_conflict(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_306.to_string(),
            exit_code: FQUARRY_REF_306_EXIT,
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

    pub fn categorical_preaudit(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_850.to_string(),
            exit_code: FQUARRY_REF_850_EXIT,
            detail: detail.into(),
        }
    }

    pub fn unidentifiable_wls(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_851.to_string(),
            exit_code: FQUARRY_REF_851_EXIT,
            detail: detail.into(),
        }
    }

    pub fn gross_error_or_boundary(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_852.to_string(),
            exit_code: FQUARRY_REF_852_EXIT,
            detail: detail.into(),
        }
    }

    pub fn unsupported_posting(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_853.to_string(),
            exit_code: FQUARRY_REF_853_EXIT,
            detail: detail.into(),
        }
    }

    pub fn reclaim_infeasible(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_854.to_string(),
            exit_code: FQUARRY_REF_854_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for TallyRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

// ============================================================================
// Exact Arbitrary-Precision Integer & Rational Arithmetic (Zero Float)
// ============================================================================

/// Minimal std-only unsigned big integer in base `2^32` (little-endian limbs).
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

    pub fn from_u64(v: u64) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let lo = v as u32;
        let hi = (v >> 32) as u32;
        if hi == 0 {
            Self { limbs: vec![lo] }
        } else {
            Self {
                limbs: vec![lo, hi],
            }
        }
    }

    pub fn from_u128(mut v: u128) -> Self {
        if v == 0 {
            return Self::zero();
        }
        let mut limbs = Vec::new();
        while v != 0 {
            limbs.push(v as u32);
            v >>= 32;
        }
        Self { limbs }
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    pub fn is_one(&self) -> bool {
        self.limbs.len() == 1 && self.limbs[0] == 1
    }

    pub fn is_even(&self) -> bool {
        self.limbs.first().is_none_or(|&w| w & 1 == 0)
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn to_u128(&self) -> Option<u128> {
        if self.limbs.len() > 4 {
            return None;
        }
        let mut acc = 0u128;
        for &limb in self.limbs.iter().rev() {
            acc = (acc << 32) | u128::from(limb);
        }
        Some(acc)
    }

    pub fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }

    pub fn shl_bits(&self, shift: usize) -> Self {
        if self.is_zero() || shift == 0 {
            return self.clone();
        }
        let word_shift = shift / 32;
        let bit_shift = shift % 32;
        let mut out = vec![0u32; word_shift + self.limbs.len() + usize::from(bit_shift != 0)];
        if bit_shift == 0 {
            out[word_shift..word_shift + self.limbs.len()].copy_from_slice(&self.limbs);
        } else {
            let mut carry = 0u32;
            for (i, &w) in self.limbs.iter().enumerate() {
                out[word_shift + i] = (w << bit_shift) | carry;
                carry = w >> (32 - bit_shift);
            }
            if carry != 0 {
                out[word_shift + self.limbs.len()] = carry;
            }
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn shr_bits(&self, shift: usize) -> Self {
        if self.is_zero() || shift == 0 {
            return self.clone();
        }
        let word_shift = shift / 32;
        if word_shift >= self.limbs.len() {
            return Self::zero();
        }
        let bit_shift = shift % 32;
        let n = self.limbs.len() - word_shift;
        let mut out = vec![0u32; n];
        if bit_shift == 0 {
            out.copy_from_slice(&self.limbs[word_shift..]);
        } else {
            let mut carry = 0u32;
            for i in (0..n).rev() {
                let w = self.limbs[word_shift + i];
                out[i] = (w >> bit_shift) | carry;
                carry = w << (32 - bit_shift);
            }
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn add(&self, other: &Self) -> Self {
        let n = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let a = u64::from(*self.limbs.get(i).unwrap_or(&0));
            let b = u64::from(*other.limbs.get(i).unwrap_or(&0));
            let sum = a + b + carry;
            out.push(sum as u32);
            carry = sum >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        if self < other {
            return None;
        }
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb) in self.limbs.iter().enumerate() {
            let a = i64::from(limb);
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
        res.normalize();
        Some(res)
    }

    pub fn mul_u32(&self, rhs: u32) -> Self {
        if self.is_zero() || rhs == 0 {
            return Self::zero();
        }
        let mut out = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry = 0u64;
        let r = u64::from(rhs);
        for &w in &self.limbs {
            let prod = u64::from(w) * r + carry;
            out.push(prod as u32);
            carry = prod >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            let au = u64::from(a);
            for (j, &b) in other.limbs.iter().enumerate() {
                let prod = au * u64::from(b) + u64::from(out[i + j]) + carry;
                out[i + j] = prod as u32;
                carry = prod >> 32;
            }
            let mut k = i + other.limbs.len();
            while carry != 0 {
                let sum = u64::from(out[k]) + carry;
                out[k] = sum as u32;
                carry = sum >> 32;
                k += 1;
            }
        }
        let mut res = Self { limbs: out };
        res.normalize();
        res
    }

    pub fn div_rem_u32(&self, rhs: u32) -> Option<(Self, u32)> {
        if rhs == 0 {
            return None;
        }
        if self.is_zero() {
            return Some((Self::zero(), 0));
        }
        let r = u64::from(rhs);
        let mut q = vec![0u32; self.limbs.len()];
        let mut rem = 0u64;
        for i in (0..self.limbs.len()).rev() {
            let cur = (rem << 32) | u64::from(self.limbs[i]);
            q[i] = (cur / r) as u32;
            rem = cur % r;
        }
        let mut res = Self { limbs: q };
        res.normalize();
        Some((res, rem as u32))
    }

    /// Binary long division (`O(bits * words)`), simple and overflow-free.
    pub fn div_rem(&self, divisor: &Self) -> Option<(Self, Self)> {
        if divisor.is_zero() {
            return None;
        }
        if self < divisor {
            return Some((Self::zero(), self.clone()));
        }
        if divisor.limbs.len() == 1 {
            let (q, r) = self.div_rem_u32(divisor.limbs[0])?;
            return Some((q, Self::from_u64(u64::from(r))));
        }
        let shift = self.bit_len() - divisor.bit_len();
        let mut rem = self.clone();
        let mut shifted = divisor.shl_bits(shift);
        let mut q = vec![0u32; shift / 32 + 1];
        for k in (0..=shift).rev() {
            if rem >= shifted {
                rem = rem.checked_sub(&shifted)?;
                q[k / 32] |= 1u32 << (k % 32);
            }
            if k > 0 {
                shifted = shifted.shr_bits(1);
            }
        }
        let mut quotient = Self { limbs: q };
        quotient.normalize();
        Some((quotient, rem))
    }

    pub fn pow10(exp: u32) -> Self {
        let mut res = Self::one();
        let mut base = Self::from_u64(10);
        let mut e = exp;
        while e > 0 {
            if e & 1 == 1 {
                res = res.mul(&base);
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(&base);
            }
        }
        res
    }

    pub fn gcd(a: &Self, b: &Self) -> Self {
        let mut x = a.clone();
        let mut y = b.clone();
        while !y.is_zero() {
            let (_, r) = x.div_rem(&y).expect("nonzero divisor in gcd");
            x = y;
            y = r;
        }
        x
    }

    /// Exact integer square root `floor(sqrt(self))` via Newton iteration.
    pub fn isqrt(&self) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let init_bits = self.bit_len().div_ceil(2);
        let mut x = Self::one().shl_bits(init_bits);
        loop {
            let (q, _) = self.div_rem(&x).expect("x > 0");
            let next = x.add(&q).shr_bits(1);
            if next >= x {
                return x;
            }
            x = next;
        }
    }

    pub fn from_decimal_str(s: &str) -> Result<Self, TallyRefusal> {
        let trimmed = s.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
            return Err(TallyRefusal::proof_failed(format!(
                "invalid unsigned decimal integer `{s}`"
            )));
        }
        let mut acc = Self::zero();
        for chunk in trimmed.as_bytes().chunks(9) {
            let mut pow = 1u32;
            let mut val = 0u32;
            for &b in chunk {
                pow *= 10;
                val = val * 10 + u32::from(b - b'0');
            }
            acc = acc.mul_u32(pow).add(&Self::from_u64(u64::from(val)));
        }
        Ok(acc)
    }

    pub fn to_decimal_string(&self) -> String {
        if self.is_zero() {
            return "0".to_string();
        }
        let mut cur = self.clone();
        let mut chunks = Vec::new();
        while !cur.is_zero() {
            let (q, rem) = cur.div_rem_u32(1_000_000_000).expect("1e9 != 0");
            chunks.push(rem);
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

impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => {
                for (&a, &b) in self.limbs.iter().rev().zip(other.limbs.iter().rev()) {
                    match a.cmp(&b) {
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

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact reduced arbitrary-precision rational (`BigRat`), always in lowest terms with `den > 0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigRat {
    neg: bool,
    num: BigUint,
    den: BigUint,
}

impl BigRat {
    pub fn zero() -> Self {
        Self {
            neg: false,
            num: BigUint::zero(),
            den: BigUint::one(),
        }
    }

    pub fn one() -> Self {
        Self {
            neg: false,
            num: BigUint::one(),
            den: BigUint::one(),
        }
    }

    pub fn from_i128(v: i128) -> Self {
        Self {
            neg: v < 0,
            num: BigUint::from_u128(v.unsigned_abs()),
            den: BigUint::one(),
        }
    }

    pub fn new(num: i128, den: u128) -> Result<Self, TallyRefusal> {
        if den == 0 {
            return Err(TallyRefusal::proof_failed("zero rational denominator"));
        }
        Self::from_parts(
            num < 0,
            BigUint::from_u128(num.unsigned_abs()),
            BigUint::from_u128(den),
        )
    }

    pub fn from_parts(neg: bool, num: BigUint, den: BigUint) -> Result<Self, TallyRefusal> {
        if den.is_zero() {
            return Err(TallyRefusal::proof_failed("zero rational denominator"));
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let g = BigUint::gcd(&num, &den);
        let (rn, _) = num.div_rem(&g).expect("gcd > 0");
        let (rd, _) = den.div_rem(&g).expect("gcd > 0");
        Ok(Self {
            neg,
            num: rn,
            den: rd,
        })
    }

    pub fn parse_canonical(s: &str) -> Result<Self, TallyRefusal> {
        let t = s.trim();
        let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = t.strip_prefix('+') {
            (false, r)
        } else {
            (false, t)
        };
        if let Some((n_str, d_str)) = rest.split_once('/') {
            let num = BigUint::from_decimal_str(n_str)?;
            let den = BigUint::from_decimal_str(d_str)?;
            Self::from_parts(neg, num, den)
        } else if let Some((int_part, frac_part)) = rest.split_once('.') {
            let digits = format!("{int_part}{frac_part}");
            let num = BigUint::from_decimal_str(&digits)?;
            let den = BigUint::pow10(frac_part.len() as u32);
            Self::from_parts(neg, num, den)
        } else {
            let num = BigUint::from_decimal_str(rest)?;
            Self::from_parts(neg, num, BigUint::one())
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

    pub fn abs(&self) -> Self {
        Self {
            neg: false,
            num: self.num.clone(),
            den: self.den.clone(),
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        let lhs = self.num.mul(&other.den);
        let rhs = other.num.mul(&self.den);
        let den = self.den.mul(&other.den);
        if self.neg == other.neg {
            Self::from_parts(self.neg, lhs.add(&rhs), den).expect("den > 0")
        } else if lhs >= rhs {
            let diff = lhs.checked_sub(&rhs).expect("lhs >= rhs");
            Self::from_parts(self.neg, diff, den).expect("den > 0")
        } else {
            let diff = rhs.checked_sub(&lhs).expect("rhs > lhs");
            Self::from_parts(other.neg, diff, den).expect("den > 0")
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        Self::from_parts(
            self.neg ^ other.neg,
            self.num.mul(&other.num),
            self.den.mul(&other.den),
        )
        .expect("den > 0")
    }

    pub fn div(&self, other: &Self) -> Result<Self, TallyRefusal> {
        if other.is_zero() {
            return Err(TallyRefusal::proof_failed("division by zero in BigRat"));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        Self::from_parts(
            self.neg ^ other.neg,
            self.num.mul(&other.den),
            self.den.mul(&other.num),
        )
    }

    pub fn square(&self) -> Self {
        self.mul(self)
    }

    pub fn to_canonical_string(&self) -> String {
        let sign = if self.neg && !self.num.is_zero() {
            "-"
        } else {
            ""
        };
        format!(
            "{sign}{}/{}",
            self.num.to_decimal_string(),
            self.den.to_decimal_string()
        )
    }

    /// Round to nearest integer scaled by `10^places` using exact half-to-even rounding.
    pub fn round_half_even_scaled(&self, places: u32) -> (bool, BigUint) {
        if self.is_zero() {
            return (false, BigUint::zero());
        }
        let scale = BigUint::pow10(places);
        let scaled_num = self.num.mul(&scale);
        let (mut q, r) = scaled_num.div_rem(&self.den).expect("den > 0");
        let twice_r = r.add(&r);
        match twice_r.cmp(&self.den) {
            Ordering::Greater => q = q.add(&BigUint::one()),
            Ordering::Equal if !q.is_even() => q = q.add(&BigUint::one()),
            _ => {}
        }
        (self.neg && !q.is_zero(), q)
    }

    pub fn round_half_even_decimal(&self, places: u32) -> String {
        let (neg, mag) = self.round_half_even_scaled(places);
        format_scaled_decimal(neg, &mag, places as usize)
    }

    pub fn round_half_even_i128_scaled(&self, places: u32) -> Option<i128> {
        let (neg, mag) = self.round_half_even_scaled(places);
        let u = mag.to_u128()?;
        if neg {
            if u == (i128::MAX as u128) + 1 {
                Some(i128::MIN)
            } else {
                i128::try_from(u).ok().map(|v| -v)
            }
        } else {
            i128::try_from(u).ok()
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

impl fmt::Display for BigRat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canonical_string())
    }
}

fn format_scaled_decimal(neg: bool, mag: &BigUint, places: usize) -> String {
    let sign = if neg && !mag.is_zero() { "-" } else { "" };
    let digits = mag.to_decimal_string();
    if places == 0 {
        return format!("{sign}{digits}");
    }
    if digits.len() <= places {
        let pad = "0".repeat(places - digits.len());
        format!("{sign}0.{pad}{digits}")
    } else {
        let split = digits.len() - places;
        format!("{sign}{}.{}", &digits[..split], &digits[split..])
    }
}

// ============================================================================
// High-Precision Zero-Float Fixed-Point Transcendental Math (Scale = 10^24)
// ============================================================================

/// High-precision signed decimal fixed-point number with implicit scale `10^24`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fp {
    neg: bool,
    mag: BigUint,
}

impl Fp {
    pub fn scale() -> BigUint {
        BigUint::pow10(FP_DECIMALS)
    }

    pub fn zero() -> Self {
        Self {
            neg: false,
            mag: BigUint::zero(),
        }
    }

    pub fn one() -> Self {
        Self {
            neg: false,
            mag: Self::scale(),
        }
    }

    pub fn from_i128(v: i128) -> Self {
        Self {
            neg: v < 0,
            mag: BigUint::from_u128(v.unsigned_abs()).mul(&Self::scale()),
        }
    }

    pub fn from_bigrat(q: &BigRat) -> Self {
        let (neg, mag) = q.round_half_even_scaled(FP_DECIMALS);
        Self { neg, mag }
    }

    pub fn parse_decimal(s: &str) -> Result<Self, TallyRefusal> {
        let q = BigRat::parse_canonical(s)?;
        Ok(Self::from_bigrat(&q))
    }

    pub fn to_bigrat(&self) -> BigRat {
        BigRat::from_parts(self.neg, self.mag.clone(), Self::scale()).expect("scale > 0")
    }

    pub fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.neg && !self.mag.is_zero()
    }

    pub fn neg(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else {
            Self {
                neg: !self.neg,
                mag: self.mag.clone(),
            }
        }
    }

    pub fn abs(&self) -> Self {
        Self {
            neg: false,
            mag: self.mag.clone(),
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        if self.neg == other.neg {
            Self {
                neg: self.neg,
                mag: self.mag.add(&other.mag),
            }
        } else if self.mag >= other.mag {
            let diff = self.mag.checked_sub(&other.mag).expect("self >= other");
            Self {
                neg: self.neg && !diff.is_zero(),
                mag: diff,
            }
        } else {
            let diff = other.mag.checked_sub(&self.mag).expect("other > self");
            Self {
                neg: other.neg && !diff.is_zero(),
                mag: diff,
            }
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let scale = Self::scale();
        let prod = self.mag.mul(&other.mag);
        let (mut q, r) = prod.div_rem(&scale).expect("scale > 0");
        let twice_r = r.add(&r);
        match twice_r.cmp(&scale) {
            Ordering::Greater => q = q.add(&BigUint::one()),
            Ordering::Equal if !q.is_even() => q = q.add(&BigUint::one()),
            _ => {}
        }
        Self {
            neg: (self.neg ^ other.neg) && !q.is_zero(),
            mag: q,
        }
    }

    pub fn mul_u32(&self, k: u32) -> Self {
        if self.is_zero() || k == 0 {
            return Self::zero();
        }
        Self {
            neg: self.neg,
            mag: self.mag.mul_u32(k),
        }
    }

    pub fn div_u32(&self, k: u32) -> Result<Self, TallyRefusal> {
        if k == 0 {
            return Err(TallyRefusal::proof_failed("Fp division by zero"));
        }
        let (mut q, r) = self.mag.div_rem_u32(k).expect("k > 0");
        let twice_r = u64::from(r) * 2;
        match twice_r.cmp(&u64::from(k)) {
            Ordering::Greater => q = q.add(&BigUint::one()),
            Ordering::Equal if !q.is_even() => q = q.add(&BigUint::one()),
            _ => {}
        }
        Ok(Self {
            neg: self.neg && !q.is_zero(),
            mag: q,
        })
    }

    pub fn div(&self, other: &Self) -> Result<Self, TallyRefusal> {
        if other.is_zero() {
            return Err(TallyRefusal::proof_failed("Fp division by zero"));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        let num = self.mag.mul(&Self::scale());
        let (mut q, r) = num.div_rem(&other.mag).expect("other > 0");
        let twice_r = r.add(&r);
        match twice_r.cmp(&other.mag) {
            Ordering::Greater => q = q.add(&BigUint::one()),
            Ordering::Equal if !q.is_even() => q = q.add(&BigUint::one()),
            _ => {}
        }
        Ok(Self {
            neg: (self.neg ^ other.neg) && !q.is_zero(),
            mag: q,
        })
    }

    pub fn sqrt(&self) -> Result<Self, TallyRefusal> {
        if self.is_negative() {
            return Err(TallyRefusal::proof_failed(
                "square root of negative fixed-point number",
            ));
        }
        if self.is_zero() {
            return Ok(Self::zero());
        }
        // Compute round(sqrt(mag * 10^24)) via isqrt(mag * 10^26) rounded by 10.
        let scaled = self.mag.mul(&BigUint::pow10(FP_DECIMALS + 2));
        let root10 = scaled.isqrt();
        let (mut q, r) = root10.div_rem_u32(10).expect("10 != 0");
        if r > 5 || (r == 5 && !q.is_even()) {
            q = q.add(&BigUint::one());
        }
        Ok(Self { neg: false, mag: q })
    }

    pub fn format_decimal(&self, places: u32) -> String {
        if places >= FP_DECIMALS {
            let pad = places - FP_DECIMALS;
            let mag = self.mag.mul(&BigUint::pow10(pad));
            return format_scaled_decimal(self.neg, &mag, places as usize);
        }
        let drop = FP_DECIMALS - places;
        let div = BigUint::pow10(drop);
        let (mut q, r) = self.mag.div_rem(&div).expect("div > 0");
        let twice_r = r.add(&r);
        match twice_r.cmp(&div) {
            Ordering::Greater => q = q.add(&BigUint::one()),
            Ordering::Equal if !q.is_even() => q = q.add(&BigUint::one()),
            _ => {}
        }
        format_scaled_decimal(self.neg && !q.is_zero(), &q, places as usize)
    }
}

impl Ord for Fp {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.mag.cmp(&other.mag),
            (true, true) => other.mag.cmp(&self.mag),
        }
    }
}

impl PartialOrd for Fp {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Exact Machin formula `pi = 16*atan(1/5) - 4*atan(1/239)` computed in pure `BigUint`
/// at `10^28` guard digits and rounded to `10^24`.
pub fn fp_pi() -> Fp {
    let guard = BigUint::pow10(FP_DECIMALS + 4);
    let atan_inv = |m: u32| -> BigUint {
        let m2 = u64::from(m) * u64::from(m);
        let (mut term, _) = guard.div_rem_u32(m).expect("m > 0");
        let mut sum = term.clone();
        let mut k = 3u32;
        let mut sub = true;
        while !term.is_zero() {
            let (t1, _) = term.div_rem(&BigUint::from_u64(m2)).expect("m2 > 0");
            term = t1;
            let (contrib, _) = term.div_rem_u32(k).expect("k > 0");
            if contrib.is_zero() {
                break;
            }
            if sub {
                sum = sum.checked_sub(&contrib).expect("alternating sum >= 0");
            } else {
                sum = sum.add(&contrib);
            }
            sub = !sub;
            k += 2;
        }
        sum
    };
    let a5 = atan_inv(5).mul_u32(16);
    let a239 = atan_inv(239).mul_u32(4);
    let pi_guard = a5.checked_sub(&a239).expect("pi > 0");
    let (mut mag, r) = pi_guard.div_rem_u32(10_000).expect("1e4 != 0");
    if r > 5_000 || (r == 5_000 && !mag.is_even()) {
        mag = mag.add(&BigUint::one());
    }
    Fp { neg: false, mag }
}

pub fn fp_sqrt_2() -> Fp {
    Fp::from_i128(2).sqrt().expect("sqrt(2) valid")
}

pub fn fp_sqrt_pi() -> Fp {
    fp_pi().sqrt().expect("sqrt(pi) valid")
}

pub fn fp_sqrt_2pi() -> Fp {
    fp_pi().mul_u32(2).sqrt().expect("sqrt(2*pi) valid")
}

/// Zero-float `exp(-y)` for `y >= 0` via halving reduction (`u = y / 2^k <= 1/8`),
/// Taylor series to full `10^-24` precision, and `k` squarings.
pub fn fp_exp_neg(y: &Fp) -> Result<Fp, TallyRefusal> {
    if y.is_negative() {
        return Err(TallyRefusal::proof_failed(
            "fp_exp_neg expects non-negative argument",
        ));
    }
    if y.is_zero() {
        return Ok(Fp::one());
    }
    // exp(-60) < 9e-27 < 0.5 * 10^-24
    if *y >= Fp::from_i128(60) {
        return Ok(Fp::zero());
    }
    let threshold = Fp::one().div_u32(8)?;
    let mut u = y.clone();
    let mut halvings = 0u32;
    while u > threshold {
        u = u.div_u32(2)?;
        halvings += 1;
    }
    // Alternating Taylor series: sum_{n=0}^N (-1)^n u^n / n!
    let mut sum = Fp::one();
    let mut term = Fp::one();
    for n in 1u32..=64 {
        term = term.mul(&u).div_u32(n)?;
        if term.is_zero() {
            break;
        }
        if n % 2 == 1 {
            sum = sum.sub(&term);
        } else {
            sum = sum.add(&term);
        }
    }
    for _ in 0..halvings {
        sum = sum.mul(&sum);
    }
    Ok(sum)
}

/// Zero-float complementary error function `erfc(x)`.
///
/// - For `x < 0`: `erfc(x) = 2 - erfc(|x|)`.
/// - For `0 <= x <= 3.5`: all-positive Kummer/confluent series
///   `erf(x) = (2/sqrt(pi)) * exp(-x^2) * sum_{n>=0} (2^n x^(2n+1)) / (1*3*...*(2n+1))`,
///   then `erfc(x) = 1 - erf(x)`.
/// - For `x > 3.5`: bottom-up continued fraction
///   `erfc(x) = (exp(-x^2)/sqrt(pi)) * 1 / (x + (1/2)/(x + (2/2)/(x + ...)))`.
pub fn fp_erfc(x: &Fp) -> Result<Fp, TallyRefusal> {
    if x.is_negative() {
        let pos = fp_erfc(&x.abs())?;
        return Ok(Fp::from_i128(2).sub(&pos));
    }
    if x.is_zero() {
        return Ok(Fp::one());
    }
    let cutoff = Fp::from_bigrat(&BigRat::new(7, 2)?);
    let x2 = x.mul(x);
    let exp_neg_x2 = fp_exp_neg(&x2)?;
    let sqrt_pi = fp_sqrt_pi();
    if *x <= cutoff {
        let two_x2 = x2.mul_u32(2);
        let mut term = x.clone();
        let mut sum = term.clone();
        for n in 1u32..=140 {
            term = term.mul(&two_x2).div_u32(2 * n + 1)?;
            if term.is_zero() {
                break;
            }
            sum = sum.add(&term);
        }
        let erf_x = sum.mul(&exp_neg_x2).mul_u32(2).div(&sqrt_pi)?;
        let res = Fp::one().sub(&erf_x);
        Ok(if res.is_negative() { Fp::zero() } else { res })
    } else {
        if *x >= Fp::from_i128(10) {
            return Ok(Fp::zero());
        }
        let mut cf = x.clone();
        for k in (1u32..=90).rev() {
            let half_k = Fp::from_i128(i128::from(k)).div_u32(2)?;
            let frac = half_k.div(&cf)?;
            cf = x.add(&frac);
        }
        let denom = sqrt_pi.mul(&cf);
        exp_neg_x2.div(&denom)
    }
}

/// Zero-float standard normal CDF `Phi(z) = 1/2 * erfc(-z / sqrt(2))`.
pub fn fp_normal_cdf(z: &Fp) -> Result<Fp, TallyRefusal> {
    let sqrt2 = fp_sqrt_2();
    let scaled = z.abs().div(&sqrt2)?;
    let half_erfc = fp_erfc(&scaled)?.div_u32(2)?;
    if z.is_negative() {
        Ok(half_erfc)
    } else {
        Ok(Fp::one().sub(&half_erfc))
    }
}

/// Zero-float standard normal PDF `phi(z) = exp(-z^2 / 2) / sqrt(2 * pi)`.
pub fn fp_normal_pdf(z: &Fp) -> Result<Fp, TallyRefusal> {
    let half_z2 = z.mul(z).div_u32(2)?;
    let num = fp_exp_neg(&half_z2)?;
    num.div(&fp_sqrt_2pi())
}

/// Zero-float inverse standard normal quantile `Phi^-1(p)` for `p in (0, 1)`.
///
/// Uses monotone bisection on `[0, 10]` followed by Newton refinement against `Phi(z)` and `phi(z)`.
pub fn fp_inv_normal(p: &Fp) -> Result<Fp, TallyRefusal> {
    let zero = Fp::zero();
    let one = Fp::one();
    if *p <= zero || *p >= one {
        return Err(TallyRefusal::proof_failed(
            "inverse normal probability must lie strictly in (0, 1)",
        ));
    }
    let half = one.div_u32(2)?;
    match p.cmp(&half) {
        Ordering::Equal => return Ok(zero),
        Ordering::Less => {
            let sym = fp_inv_normal(&one.sub(p))?;
            return Ok(sym.neg());
        }
        Ordering::Greater => {}
    }
    let mut lo = Fp::zero();
    let mut hi = Fp::from_i128(10);
    for _ in 0..48 {
        let mid = lo.add(&hi).div_u32(2)?;
        let cdf = fp_normal_cdf(&mid)?;
        if cdf < *p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut z = lo.add(&hi).div_u32(2)?;
    for _ in 0..5 {
        let diff = fp_normal_cdf(&z)?.sub(p);
        if diff.is_zero() {
            break;
        }
        let pdf = fp_normal_pdf(&z)?;
        if pdf.is_zero() {
            break;
        }
        let step = diff.div(&pdf)?;
        z = z.sub(&step);
        if step.abs().mag <= BigUint::from_u64(100) {
            break;
        }
    }
    Ok(z)
}

/// Upper-tail survival probability `P(chi^2_1 > chi2) = erfc(sqrt(chi2 / 2))`.
pub fn chi2_df1_sf(chi2: &BigRat) -> Result<Fp, TallyRefusal> {
    if chi2.is_negative() {
        return Err(TallyRefusal::proof_failed("chi2 must be non-negative"));
    }
    let half = Fp::from_bigrat(chi2).div_u32(2)?;
    fp_erfc(&half.sqrt()?)
}

/// Upper-tail survival probability `P(chi^2_2 > chi2) = exp(-chi2 / 2)`.
pub fn chi2_df2_sf(chi2: &BigRat) -> Result<Fp, TallyRefusal> {
    if chi2.is_negative() {
        return Err(TallyRefusal::proof_failed("chi2 must be non-negative"));
    }
    let half = Fp::from_bigrat(chi2).div_u32(2)?;
    fp_exp_neg(&half)
}

/// Registered boundary null survival probability `P(chi_bar^2 > q) = 1/2 P(chi^2_1 > q) + 1/2 P(chi^2_2 > q)`
/// (ADR-TALLY-03, §17.8).
pub fn chi_bar_sq_50_50_sf(q: &BigRat) -> Result<(Fp, Fp, Fp), TallyRefusal> {
    let p1 = chi2_df1_sf(q)?;
    let p2 = chi2_df2_sf(q)?;
    let mix = p1.add(&p2).div_u32(2)?;
    Ok((p1, p2, mix))
}

/// Two-sided normal critical quantile `z_{1 - alpha/2}`, power quantile `z_{target_power}`,
/// one-tail-anchored `MDB = sigma * (z_{1 - alpha/2} + z_{target_power})`, and exact two-sided
/// power at `probe_bias`: `Phi(-z - delta/sigma) + 1 - Phi(z - delta/sigma)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalPowerResult {
    pub closure_sd: Fp,
    pub z_alpha_half: Fp,
    pub z_power: Fp,
    pub mdb: Fp,
    pub power_at_probe: Fp,
}

pub fn evaluate_normal_power(
    total_variance: &BigRat,
    alpha: &BigRat,
    target_power: &BigRat,
    probe_bias: &BigRat,
) -> Result<NormalPowerResult, TallyRefusal> {
    if !total_variance.is_positive() {
        return Err(TallyRefusal::proof_failed(
            "total variance must be strictly positive",
        ));
    }
    let closure_sd = Fp::from_bigrat(total_variance).sqrt()?;
    let half_alpha = alpha.div(&BigRat::from_i128(2))?;
    let p_crit = Fp::from_bigrat(&BigRat::one().sub(&half_alpha));
    let p_target = Fp::from_bigrat(target_power);
    let z_alpha_half = fp_inv_normal(&p_crit)?;
    let z_power = fp_inv_normal(&p_target)?;
    let mdb = closure_sd.mul(&z_alpha_half.add(&z_power));
    let shift = Fp::from_bigrat(&probe_bias.abs()).div(&closure_sd)?;
    let lower_tail = fp_normal_cdf(&z_alpha_half.neg().sub(&shift))?;
    let upper_tail = Fp::one().sub(&fp_normal_cdf(&z_alpha_half.sub(&shift))?);
    let power_at_probe = lower_tail.add(&upper_tail);
    Ok(NormalPowerResult {
        closure_sd,
        z_alpha_half,
        z_power,
        mdb,
        power_at_probe,
    })
}

// ============================================================================
// Pure-Integer Philox4x32-10 Seeded Monte-Carlo Boundary Null Replication
// ============================================================================

const PHILOX_M0: u64 = 0xD251_1F53;
const PHILOX_M1: u64 = 0xCD9E_8D57;
const PHILOX_W0: u32 = 0x9E37_79B9;
const PHILOX_W1: u32 = 0xBB67_AE85;

/// Pinned Philox4x32-10 block function (Salmon et al. 2011; plan §13.4).
pub fn philox4x32_10(ctr: [u32; 4], key: [u32; 2]) -> [u32; 4] {
    let mut c = ctr;
    let mut k = key;
    for round in 0..10 {
        let p0 = PHILOX_M0.wrapping_mul(u64::from(c[0]));
        let p1 = PHILOX_M1.wrapping_mul(u64::from(c[2]));
        let hi0 = (p0 >> 32) as u32;
        let lo0 = p0 as u32;
        let hi1 = (p1 >> 32) as u32;
        let lo1 = p1 as u32;
        c = [hi1 ^ c[1] ^ k[0], lo1, hi0 ^ c[3] ^ k[1], lo0];
        if round < 9 {
            k[0] = k[0].wrapping_add(PHILOX_W0);
            k[1] = k[1].wrapping_add(PHILOX_W1);
        }
    }
    c
}

const MC_SCALE: i128 = 1_000_000_000_000; // 10^12
const MC_LN2: i128 = 693_147_180_560; // round(ln(2) * 10^12)

fn isqrt_u128(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let shift = (128 - n.leading_zeros()).div_ceil(2);
    let mut x = 1u128 << shift;
    loop {
        let next = (x + n / x) >> 1;
        if next >= x {
            return x;
        }
        x = next;
    }
}

/// Pure-integer `-ln(s / 10^12)` scaled by `10^12`, for `0 < s < 10^12`.
fn mc_neg_ln(s: i128) -> i128 {
    let mut m = s;
    let mut k = 0i128;
    while m < MC_SCALE / 2 {
        m <<= 1;
        k += 1;
    }
    let t = (MC_SCALE - m) * MC_SCALE / (MC_SCALE + m);
    let t2 = t * t / MC_SCALE;
    let mut term = t;
    let mut sum = t;
    for odd in [3i128, 5, 7, 9, 11, 13, 15, 17, 19, 21] {
        term = term * t2 / MC_SCALE;
        if term == 0 {
            break;
        }
        sum += term / odd;
    }
    2 * sum + k * MC_LN2
}

struct PhiloxNormalStream {
    key: [u32; 2],
    block_ctr: u64,
    word_buf: [u32; 4],
    word_idx: usize,
    spare: Option<i128>,
}

impl PhiloxNormalStream {
    fn new(key0: u32, key1: u32) -> Self {
        Self {
            key: [key0, key1],
            block_ctr: 0,
            word_buf: [0; 4],
            word_idx: 4,
            spare: None,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.word_idx >= 4 {
            let lo = self.block_ctr as u32;
            let hi = (self.block_ctr >> 32) as u32;
            self.word_buf = philox4x32_10([lo, hi, 0, 0], self.key);
            self.block_ctr = self.block_ctr.wrapping_add(1);
            self.word_idx = 0;
        }
        let w = self.word_buf[self.word_idx];
        self.word_idx += 1;
        w
    }

    /// Standard normal `N(0, 1)` scaled by `10^12` via zero-float Marsaglia polar transform.
    fn next_normal_12(&mut self) -> i128 {
        if let Some(z) = self.spare.take() {
            return z;
        }
        loop {
            let w0 = i128::from(self.next_u32());
            let w1 = i128::from(self.next_u32());
            let u = ((w0 * 2 + 1) * MC_SCALE) / (1i128 << 32) - MC_SCALE;
            let v = ((w1 * 2 + 1) * MC_SCALE) / (1i128 << 32) - MC_SCALE;
            let s = (u * u + v * v) / MC_SCALE;
            if s <= 0 || s >= MC_SCALE {
                continue;
            }
            let neg_ln_s = mc_neg_ln(s);
            let ratio_u = ((2 * neg_ln_s) as u128 * (MC_SCALE as u128)) / (s as u128);
            let factor_u = if ratio_u <= u128::MAX / (MC_SCALE as u128) {
                isqrt_u128(ratio_u * (MC_SCALE as u128))
            } else {
                BigUint::from_u128(ratio_u)
                    .mul(&BigUint::from_u128(MC_SCALE as u128))
                    .isqrt()
                    .to_u128()
                    .expect("sqrt fits in u128")
            };
            let factor = factor_u as i128;
            let z0 = (u * factor) / MC_SCALE;
            let z1 = (v * factor) / MC_SCALE;
            self.spare = Some(z1);
            return z0;
        }
    }
}

/// Seeded Monte-Carlo replication record for TALLY-05's constrained boundary null
/// `chi_bar^2 = 1/2 chi^2_1 + 1/2 chi^2_2` (ADR-TALLY-03, §17.8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McBoundaryReplication {
    pub seed_label: String,
    pub prng: String,
    pub key0: u32,
    pub key1: u32,
    pub draws: u64,
    pub threshold_exact: String,
    pub exceed_count: u64,
    pub active_bound_count: u64,
    pub empirical_p_6dp: String,
    pub active_fraction_6dp: String,
    pub analytic_p_6dp: String,
    pub binomial_se_6dp: String,
    pub abs_error_6dp: String,
    pub max_abs_error_6dp: String,
    pub within_binomial_band: bool,
    pub active_within_binomial_band: bool,
}

/// Replicate the constrained empty-pile WLS null under `(e_P, e_S, e_I1) ~ N(0, diag(v_P, v_S, v_I1))`
/// using pure-integer Philox4x32-10 and exact constrained quadratic form evaluation.
#[allow(clippy::too_many_arguments)]
pub fn mc_boundary_null_replication(
    seed_label: &str,
    key0: u32,
    key1: u32,
    draws: u64,
    sd_p: u64,
    sd_s: u64,
    sd_i1: u64,
    threshold: &BigRat,
    sigma_multiplier: u32,
) -> Result<McBoundaryReplication, TallyRefusal> {
    if draws == 0 || sd_p == 0 || sd_s == 0 || sd_i1 == 0 {
        return Err(TallyRefusal::proof_failed(
            "Monte-Carlo boundary replication requires positive draws and SDs",
        ));
    }
    let (_, _, analytic_p) = chi_bar_sq_50_50_sf(threshold)?;
    let draws_fp = Fp::from_i128(i128::from(draws));
    let se = analytic_p
        .mul(&Fp::one().sub(&analytic_p))
        .div(&draws_fp)?
        .sqrt()?;
    let max_abs_err = se.mul_u32(sigma_multiplier);
    let half = Fp::one().div_u32(2)?;
    let active_se = half.mul(&half).div(&draws_fp)?.sqrt()?;
    let active_max_err = active_se.mul_u32(sigma_multiplier);

    let v_p = u128::from(sd_p) * u128::from(sd_p);
    let v_s = u128::from(sd_s) * u128::from(sd_s);
    let v_i1 = u128::from(sd_i1) * u128::from(sd_i1);
    let v_ps = v_p + v_s;
    let v_sum = v_ps + v_i1;

    // Compare Q at scale 10^18: threshold_18 = round(threshold * 10^18).
    let (_, thresh_18_big) = threshold.round_half_even_scaled(18);
    let threshold_18 = thresh_18_big
        .to_u128()
        .ok_or_else(|| TallyRefusal::proof_failed("threshold scaled by 10^18 overflows u128"))?;

    let mut stream = PhiloxNormalStream::new(key0, key1);
    let mut exceed_count = 0u64;
    let mut active_bound_count = 0u64;
    for _ in 0..draws {
        let zp = stream.next_normal_12();
        let zs = stream.next_normal_12();
        let zi = stream.next_normal_12();
        let ep = zp * i128::from(sd_p);
        let es = zs * i128::from(sd_s);
        let ei = zi * i128::from(sd_i1);
        let r = ep - es - ei;
        // Unconstrained I1_hat = ei + (v_i1 / v_sum) * r; negative iff ei * v_sum + v_i1 * r < 0.
        let i1_unc_num = ei * (v_sum as i128) + (v_i1 as i128) * r;
        let q_18 = if i1_unc_num < 0 {
            active_bound_count += 1;
            let dps = ((ep - es) / 1_000).unsigned_abs();
            let ei9 = (ei / 1_000).unsigned_abs();
            (dps * dps) / v_ps + (ei9 * ei9) / v_i1
        } else {
            let r9 = (r / 1_000).unsigned_abs();
            (r9 * r9) / v_sum
        };
        if q_18 > threshold_18 {
            exceed_count += 1;
        }
    }

    let empirical_p = Fp::from_bigrat(&BigRat::new(i128::from(exceed_count), u128::from(draws))?);
    let active_frac = Fp::from_bigrat(&BigRat::new(
        i128::from(active_bound_count),
        u128::from(draws),
    )?);
    let abs_err = empirical_p.sub(&analytic_p).abs();
    let active_abs_err = active_frac.sub(&half).abs();

    Ok(McBoundaryReplication {
        seed_label: seed_label.to_string(),
        prng: "philox4x32_10".to_string(),
        key0,
        key1,
        draws,
        threshold_exact: threshold.to_canonical_string(),
        exceed_count,
        active_bound_count,
        empirical_p_6dp: empirical_p.format_decimal(6),
        active_fraction_6dp: active_frac.format_decimal(6),
        analytic_p_6dp: analytic_p.format_decimal(6),
        binomial_se_6dp: se.format_decimal(6),
        abs_error_6dp: abs_err.format_decimal(6),
        max_abs_error_6dp: max_abs_err.format_decimal(6),
        within_binomial_band: abs_err <= max_abs_err,
        active_within_binomial_band: active_abs_err <= active_max_err,
    })
}

// ============================================================================
// Core Tally Mathematical Solvers & §17.4 Fixture-Local Mirror Types
// ============================================================================

/// Reconciliation status (§17.4 `ReconStatus`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReconStatus {
    Reconciled,
    ProvisionalLowRedundancy,
    Conflicted,
}

impl ReconStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reconciled => "Reconciled",
            Self::ProvisionalLowRedundancy => "ProvisionalLowRedundancy",
            Self::Conflicted => "Conflicted",
        }
    }
}

/// Residual attribution disposition (§17.4 `AttributionDisposition`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttributionDisposition {
    Unresolved,
    AnomalyUnattributed,
    Supported(String),
}

/// Survey posting admission basis (§17.4 `SurveyPostingBasis`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurveyPostingBasis {
    SupportedCorrection(String),
    ControllerApprovedEstimateRevision(String),
}

/// Typed absence classes (§8.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbsenceClass {
    A0,
    A1,
    A2,
    A3,
    A4,
}

impl AbsenceClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A0 => "A0",
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::A3 => "A3",
            Self::A4 => "A4",
        }
    }
}

/// Typed measured-or-absent observation (never invents 0 for missing scale readings).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasuredOrAbsent<T> {
    Measured(T),
    Absent(AbsenceClass),
}

/// Movement booking classification (internal transfers never book as external sales).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementBookingKind {
    ExternalSale,
    InternalTransfer,
}

/// One-constraint linear WLS result (`a . x = rhs`, diagonal variances `v_i > 0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SingleConstraintWlsResult {
    pub closure: BigRat,
    pub total_variance: BigRat,
    pub fitted: Vec<BigRat>,
    pub fitted_closure: BigRat,
    pub chi2: BigRat,
    pub p_value: Fp,
    pub passes_at_alpha: bool,
    pub status: ReconStatus,
}

/// Solve one-constraint diagonal linear WLS: minimize `sum (x_hat_i - x_i)^2 / v_i`
/// subject to `sum a_i * x_hat_i = rhs`.
pub fn solve_single_constraint_wls(
    obs: &[BigRat],
    variances: &[BigRat],
    signs: &[BigRat],
    rhs: &BigRat,
    alpha: &BigRat,
) -> Result<SingleConstraintWlsResult, TallyRefusal> {
    if obs.is_empty() || obs.len() != variances.len() || obs.len() != signs.len() {
        return Err(TallyRefusal::proof_failed(
            "single-constraint WLS requires equal non-empty obs, variance, and sign vectors",
        ));
    }
    let mut closure = rhs.neg();
    let mut total_variance = BigRat::zero();
    for ((x, v), a) in obs.iter().zip(variances).zip(signs) {
        if !v.is_positive() {
            return Err(TallyRefusal::proof_failed(
                "all WLS observation variances must be strictly positive",
            ));
        }
        closure = closure.add(&a.mul(x));
        total_variance = total_variance.add(&v.mul(&a.square()));
    }
    if !total_variance.is_positive() {
        return Err(TallyRefusal::unidentifiable_wls(
            "constraint sensitivity variance is zero",
        ));
    }
    let mut fitted = Vec::with_capacity(obs.len());
    let mut fitted_closure = rhs.neg();
    for ((x, v), a) in obs.iter().zip(variances).zip(signs) {
        let delta = v.mul(a).mul(&closure).div(&total_variance)?;
        let x_hat = x.sub(&delta);
        fitted_closure = fitted_closure.add(&a.mul(&x_hat));
        fitted.push(x_hat);
    }
    let chi2 = closure.square().div(&total_variance)?;
    let p_value = chi2_df1_sf(&chi2)?;
    let alpha_fp = Fp::from_bigrat(alpha);
    let passes_at_alpha = p_value >= alpha_fp;
    let status = if passes_at_alpha {
        ReconStatus::Reconciled
    } else {
        ReconStatus::Conflicted
    };
    Ok(SingleConstraintWlsResult {
        closure,
        total_variance,
        fitted,
        fitted_closure,
        chi2,
        p_value,
        passes_at_alpha,
        status,
    })
}

/// Jacobian rank result for a 2-column bias design matrix checked via exact `2x2` minors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JacobianRankResult {
    pub rank: usize,
    pub nonzero_2x2_minors: usize,
    pub status: ReconStatus,
    pub refusal: Option<TallyRefusal>,
}

pub fn jacobian_rank_2col_by_minors(rows: &[(i128, i128)]) -> JacobianRankResult {
    let any_nonzero = rows.iter().any(|&(a, b)| a != 0 || b != 0);
    if !any_nonzero {
        return JacobianRankResult {
            rank: 0,
            nonzero_2x2_minors: 0,
            status: ReconStatus::ProvisionalLowRedundancy,
            refusal: Some(TallyRefusal::unidentifiable_wls(
                "bias Jacobian has rank 0 (all rows zero)",
            )),
        };
    }
    let mut nonzero_minors = 0usize;
    for i in 0..rows.len() {
        for j in (i + 1)..rows.len() {
            let (a, b) = rows[i];
            let (c, d) = rows[j];
            let det = BigRat::from_i128(a)
                .mul(&BigRat::from_i128(d))
                .sub(&BigRat::from_i128(b).mul(&BigRat::from_i128(c)));
            if !det.is_zero() {
                nonzero_minors += 1;
            }
        }
    }
    if nonzero_minors > 0 {
        JacobianRankResult {
            rank: 2,
            nonzero_2x2_minors: nonzero_minors,
            status: ReconStatus::Reconciled,
            refusal: None,
        }
    } else {
        JacobianRankResult {
            rank: 1,
            nonzero_2x2_minors: 0,
            status: ReconStatus::ProvisionalLowRedundancy,
            refusal: Some(TallyRefusal::unidentifiable_wls(
                "bias Jacobian has rank 1 across 2 bias parameters; attribution unidentifiable",
            )),
        }
    }
}

/// First-order wet-to-dry moisture variance propagation result (`S_dry = (1 - w) * S_wet`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoisturePropagationResult {
    pub moisture_mean: BigRat,
    pub scale_component_var: BigRat,
    pub moisture_component_var: BigRat,
    pub total_var_s_dry: BigRat,
    pub sd_s_dry: Fp,
}

pub fn propagate_wet_to_dry_variance(
    s_wet: &BigRat,
    s_dry: &BigRat,
    scale_rel_sd: &BigRat,
    moisture_sd: &BigRat,
) -> Result<MoisturePropagationResult, TallyRefusal> {
    if !s_wet.is_positive() || s_dry.is_negative() || *s_dry > *s_wet {
        return Err(TallyRefusal::proof_failed(
            "wet-to-dry propagation requires 0 <= S_dry <= S_wet and S_wet > 0",
        ));
    }
    if scale_rel_sd.is_negative() || moisture_sd.is_negative() {
        return Err(TallyRefusal::proof_failed(
            "scale and moisture SDs must be non-negative",
        ));
    }
    let dry_frac = s_dry.div(s_wet)?;
    let moisture_mean = BigRat::one().sub(&dry_frac);
    let sigma_scale = scale_rel_sd.mul(s_wet);
    let scale_component_var = dry_frac.mul(&sigma_scale).square();
    let moisture_component_var = s_wet.mul(moisture_sd).square();
    let total_var_s_dry = scale_component_var.add(&moisture_component_var);
    let sd_s_dry = Fp::from_bigrat(&total_var_s_dry).sqrt()?;
    Ok(MoisturePropagationResult {
        moisture_mean,
        scale_component_var,
        moisture_component_var,
        total_var_s_dry,
        sd_s_dry,
    })
}

/// Active-set constrained empty-pile WLS result (`I_0 + P - S - I_1 = 0`, `I_1 >= 0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstrainedEmptyPileResult {
    pub bound_active: bool,
    pub p_hat: BigRat,
    pub s_hat: BigRat,
    pub i1_hat: BigRat,
    pub latent_balance: BigRat,
    pub objective: BigRat,
    pub p_df1: Fp,
    pub p_df2: Fp,
    pub boundary_p_mix: Fp,
    pub passes_at_alpha: bool,
    pub status: ReconStatus,
}

/// Solve `min (P - P_obs)^2/v_P + (S - S_obs)^2/v_S + (I_1 - I1_obs)^2/v_I1`
/// subject to `I_0 + P - S - I_1 = 0` and `I_1 >= 0` exactly in `BigRat` (zero floats).
#[allow(clippy::too_many_arguments)]
pub fn solve_constrained_empty_pile_wls(
    i0: &BigRat,
    p_obs: &BigRat,
    v_p: &BigRat,
    s_obs: &BigRat,
    v_s: &BigRat,
    i1_obs: &BigRat,
    v_i1: &BigRat,
    alpha: &BigRat,
) -> Result<ConstrainedEmptyPileResult, TallyRefusal> {
    // Constraint: P - S - I_1 = -I_0
    let unc = solve_single_constraint_wls(
        &[p_obs.clone(), s_obs.clone(), i1_obs.clone()],
        &[v_p.clone(), v_s.clone(), v_i1.clone()],
        &[BigRat::one(), BigRat::from_i128(-1), BigRat::from_i128(-1)],
        &i0.neg(),
        alpha,
    )?;
    if !unc.fitted[2].is_negative() {
        let obj = unc.chi2.clone();
        let (p_df1, p_df2, boundary_p_mix) = chi_bar_sq_50_50_sf(&obj)?;
        let passes = boundary_p_mix >= Fp::from_bigrat(alpha);
        return Ok(ConstrainedEmptyPileResult {
            bound_active: false,
            p_hat: unc.fitted[0].clone(),
            s_hat: unc.fitted[1].clone(),
            i1_hat: unc.fitted[2].clone(),
            latent_balance: i0
                .add(&unc.fitted[0])
                .sub(&unc.fitted[1])
                .sub(&unc.fitted[2]),
            objective: obj,
            p_df1,
            p_df2,
            boundary_p_mix,
            passes_at_alpha: passes,
            status: if passes {
                ReconStatus::Reconciled
            } else {
                ReconStatus::Conflicted
            },
        });
    }
    // Active bound I_1 = 0 => S = P + I_0.
    // Exact optimality: (P - P_obs)/v_P + (P + I_0 - S_obs)/v_S = 0
    // => P = (P_obs * v_S + (S_obs - I_0) * v_P) / (v_P + v_S).
    let denom = v_p.add(v_s);
    let p_hat = p_obs.mul(v_s).add(&s_obs.sub(i0).mul(v_p)).div(&denom)?;
    let s_hat = p_hat.add(i0);
    let i1_hat = BigRat::zero();
    let latent_balance = i0.add(&p_hat).sub(&s_hat).sub(&i1_hat);
    let obj = p_hat
        .sub(p_obs)
        .square()
        .div(v_p)?
        .add(&s_hat.sub(s_obs).square().div(v_s)?)
        .add(&i1_hat.sub(i1_obs).square().div(v_i1)?);
    let (p_df1, p_df2, boundary_p_mix) = chi_bar_sq_50_50_sf(&obj)?;
    let passes = boundary_p_mix >= Fp::from_bigrat(alpha);
    Ok(ConstrainedEmptyPileResult {
        bound_active: true,
        p_hat,
        s_hat,
        i1_hat,
        latent_balance,
        objective: obj,
        p_df1,
        p_df2,
        boundary_p_mix,
        passes_at_alpha: passes,
        status: if passes {
            ReconStatus::Reconciled
        } else {
            ReconStatus::Conflicted
        },
    })
}

/// 2x2 joint covariance `chi^2 = r^T Sigma^-1 r` (`df = 2`, `p = exp(-chi^2/2)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joint2x2Chi2Result {
    pub det_sigma: BigRat,
    pub chi2: BigRat,
    pub p_value: Fp,
    pub rejects_at_alpha: bool,
    pub status: ReconStatus,
    pub refusal: Option<TallyRefusal>,
}

pub fn evaluate_2x2_joint_chi2(
    s00: &BigRat,
    s01: &BigRat,
    s11: &BigRat,
    r0: &BigRat,
    r1: &BigRat,
    alpha: &BigRat,
) -> Result<Joint2x2Chi2Result, TallyRefusal> {
    if !s00.is_positive() || !s11.is_positive() {
        return Err(TallyRefusal::unidentifiable_wls(
            "2x2 covariance diagonal entries must be strictly positive",
        ));
    }
    let det = s00.mul(s11).sub(&s01.square());
    if !det.is_positive() {
        return Err(TallyRefusal::unidentifiable_wls(
            "2x2 covariance matrix is not strictly positive definite",
        ));
    }
    let quad = s11
        .mul(&r0.square())
        .sub(&BigRat::from_i128(2).mul(s01).mul(r0).mul(r1))
        .add(&s00.mul(&r1.square()));
    let chi2 = quad.div(&det)?;
    let p_value = chi2_df2_sf(&chi2)?;
    let rejects = p_value < Fp::from_bigrat(alpha);
    let (status, refusal) = if rejects {
        (
            ReconStatus::Conflicted,
            Some(TallyRefusal::gross_error_or_boundary(
                "2x2 joint chi2 rejects at alpha",
            )),
        )
    } else {
        (ReconStatus::Reconciled, None)
    };
    Ok(Joint2x2Chi2Result {
        det_sigma: det,
        chi2,
        p_value,
        rejects_at_alpha: rejects,
        status,
        refusal,
    })
}

// ============================================================================
// Exact Custody Quanta & Numerical Conservation Account (§17.4 Mirrors)
// ============================================================================

/// Exact integer custody quanta per dry component and for water (§17.4 `CustodyMass`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustodyMass {
    pub quantum: String,
    pub dry_by_component: BTreeMap<String, u128>,
    pub water: u128,
}

impl CustodyMass {
    pub fn new(quantum: impl Into<String>, dry: BTreeMap<String, u128>, water: u128) -> Self {
        Self {
            quantum: quantum.into(),
            dry_by_component: dry,
            water,
        }
    }

    pub fn single_dry(quantum: impl Into<String>, component: &str, dry: u128, water: u128) -> Self {
        let mut map = BTreeMap::new();
        map.insert(component.to_string(), dry);
        Self::new(quantum, map, water)
    }

    pub fn total_dry(&self) -> Result<u128, TallyRefusal> {
        self.dry_by_component.values().try_fold(0u128, |acc, &v| {
            acc.checked_add(v).ok_or_else(|| {
                TallyRefusal::conservation_violation("custody dry mass quanta overflow")
            })
        })
    }

    /// Wet quanta = exact integer `total_dry + water`.
    pub fn total_wet(&self) -> Result<u128, TallyRefusal> {
        self.total_dry()?
            .checked_add(self.water)
            .ok_or_else(|| TallyRefusal::conservation_violation("custody wet mass quanta overflow"))
    }

    /// Exact dry/water round-trip from `(wet_total, water)`: refuses if `water > wet_total`.
    pub fn dry_from_wet_and_water(wet_total: u128, water: u128) -> Result<u128, TallyRefusal> {
        wet_total.checked_sub(water).ok_or_else(|| {
            TallyRefusal::conservation_violation(
                "water quanta exceed wet total (negative dry mass)",
            )
        })
    }

    pub fn checked_add(&self, other: &Self) -> Result<Self, TallyRefusal> {
        if self.quantum != other.quantum {
            return Err(TallyRefusal::conservation_violation(format!(
                "custody quantum mismatch: `{}` vs `{}`",
                self.quantum, other.quantum
            )));
        }
        let mut dry = self.dry_by_component.clone();
        for (k, &v) in &other.dry_by_component {
            let entry = dry.entry(k.clone()).or_insert(0);
            *entry = entry.checked_add(v).ok_or_else(|| {
                TallyRefusal::conservation_violation(format!(
                    "custody dry component `{k}` overflow"
                ))
            })?;
        }
        let water = self
            .water
            .checked_add(other.water)
            .ok_or_else(|| TallyRefusal::conservation_violation("custody water quanta overflow"))?;
        Ok(Self {
            quantum: self.quantum.clone(),
            dry_by_component: dry,
            water,
        })
    }

    pub fn checked_sub(&self, other: &Self) -> Result<Self, TallyRefusal> {
        if self.quantum != other.quantum {
            return Err(TallyRefusal::conservation_violation(format!(
                "custody quantum mismatch: `{}` vs `{}`",
                self.quantum, other.quantum
            )));
        }
        let mut dry = self.dry_by_component.clone();
        for (k, &v) in &other.dry_by_component {
            let have = *dry.get(k).unwrap_or(&0);
            let rem = have.checked_sub(v).ok_or_else(|| {
                TallyRefusal::conservation_violation(format!(
                    "negative stock on component `{k}`: have {have}, debit {v}"
                ))
            })?;
            dry.insert(k.clone(), rem);
        }
        let water = self.water.checked_sub(other.water).ok_or_else(|| {
            TallyRefusal::conservation_violation(format!(
                "negative water stock: have {}, debit {}",
                self.water, other.water
            ))
        })?;
        Ok(Self {
            quantum: self.quantum.clone(),
            dry_by_component: dry,
            water,
        })
    }

    pub fn canonical_components(&self) -> BTreeMap<String, u128> {
        self.dry_by_component
            .iter()
            .filter(|(_, v)| **v != 0)
            .map(|(k, v)| (k.clone(), *v))
            .collect()
    }

    /// Enforce exact source == destination balance per dry component and for water (`INV-TALLY-1`).
    pub fn check_conservation(
        sources: &[Self],
        destinations: &[Self],
    ) -> Result<Self, TallyRefusal> {
        let Some(first) = sources.first() else {
            return Err(TallyRefusal::conservation_violation(
                "conservation check requires at least one source mass",
            ));
        };
        let quantum = first.quantum.clone();
        let mut src_sum = Self::new(&quantum, BTreeMap::new(), 0);
        for s in sources {
            src_sum = src_sum.checked_add(s)?;
        }
        let mut dst_sum = Self::new(&quantum, BTreeMap::new(), 0);
        for d in destinations {
            dst_sum = dst_sum.checked_add(d)?;
        }
        if src_sum.canonical_components() != dst_sum.canonical_components() {
            return Err(TallyRefusal::conservation_violation(
                "manufactured or unclosed dry component mass between sources and destinations",
            ));
        }
        if src_sum.water != dst_sum.water {
            return Err(TallyRefusal::conservation_violation(format!(
                "unclosed water quanta balance: source {} != destination {}",
                src_sum.water, dst_sum.water
            )));
        }
        Ok(src_sum)
    }
}

/// Signed integer custody delta (§17.4 `SignedCustodyMass`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedCustodyMass {
    pub quantum: String,
    pub dry_by_component: BTreeMap<String, i128>,
    pub water: i128,
}

impl SignedCustodyMass {
    pub fn is_closed(&self) -> bool {
        self.water == 0 && self.dry_by_component.values().all(|&v| v == 0)
    }
}

/// Fixture-local mirror of §16.4/§17.5 `NumericalConservationAccount`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericalConservationAccount {
    pub residual: SignedCustodyMass,
}

impl NumericalConservationAccount {
    pub fn promote_to_custody(
        &self,
        sources: &[CustodyMass],
        destinations: &[CustodyMass],
    ) -> Result<CustodyMass, TallyRefusal> {
        if !self.residual.is_closed() {
            return Err(TallyRefusal::conservation_violation(
                "cannot promote to CustodyMass while NumericalConservationAccount residual is unclosed",
            ));
        }
        CustodyMass::check_conservation(sources, destinations)
    }
}

// ============================================================================
// Reservation / Fulfil / Partial / Retry / Settle / Conflict Machine (TALLY-08..10)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommittedCustodyReceipt {
    pub event_seq: u64,
    pub effect_key: String,
    pub transition_key: String,
    pub dry_quanta: u128,
    pub water_quanta: u128,
    pub as_weighed_wet: MeasuredOrAbsent<u128>,
    pub booking_kind: MovementBookingKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ReservationEntry {
    reserved_total: u128,
    outstanding: u128,
    settled: bool,
}

/// Reference state machine for `INV-TALLY-2` (reservation, partials, idempotent retry,
/// settlement, stale basis, changed-payload reuse, typed absence, and categorical pre-audit).
#[derive(Clone, Debug)]
pub struct ReservationLedger {
    pub head_revision: String,
    pub head_counter: u64,
    pub free_dry_quanta: u128,
    pub free_water_quanta: u128,
    pub destination_dry_quanta: u128,
    pub destination_water_quanta: u128,
    pub stock_debit_count: u64,
    reservations: BTreeMap<String, ReservationEntry>,
    committed_transitions: BTreeMap<String, CommittedCustodyReceipt>,
    pub durable_events: Vec<CommittedCustodyReceipt>,
}

impl ReservationLedger {
    pub fn new(initial_free_dry: u128, initial_free_water: u128) -> Self {
        Self {
            head_revision: "rev:0".to_string(),
            head_counter: 0,
            free_dry_quanta: initial_free_dry,
            free_water_quanta: initial_free_water,
            destination_dry_quanta: 0,
            destination_water_quanta: 0,
            stock_debit_count: 0,
            reservations: BTreeMap::new(),
            committed_transitions: BTreeMap::new(),
            durable_events: Vec::new(),
        }
    }

    pub fn outstanding_for(&self, effect_key: &str) -> u128 {
        self.reservations
            .get(effect_key)
            .map_or(0, |r| r.outstanding)
    }

    fn advance_head(&mut self) {
        self.head_counter += 1;
        self.head_revision = format!("rev:{}", self.head_counter);
    }

    pub fn reserve(
        &mut self,
        effect_key: &str,
        expected_head: &str,
        dry_quanta: u128,
    ) -> Result<(), TallyRefusal> {
        if expected_head != self.head_revision {
            return Err(TallyRefusal::stale_basis(format!(
                "stale reservation basis: expected `{expected_head}`, current `{}`",
                self.head_revision
            )));
        }
        if let Some(existing) = self.reservations.get(effect_key) {
            if existing.reserved_total == dry_quanta {
                return Ok(());
            }
            return Err(TallyRefusal::occurrence_conflict(format!(
                "effect_key `{effect_key}` already reserved with different quantity"
            )));
        }
        let next_free = self
            .free_dry_quanta
            .checked_sub(dry_quanta)
            .ok_or_else(|| {
                TallyRefusal::conservation_violation("insufficient free stock for reservation")
            })?;
        self.free_dry_quanta = next_free;
        self.reservations.insert(
            effect_key.to_string(),
            ReservationEntry {
                reserved_total: dry_quanta,
                outstanding: dry_quanta,
                settled: false,
            },
        );
        self.advance_head();
        Ok(())
    }

    /// Fulfil a reserved portion under `(effect_key, transition_key)`.
    /// Exact retry returns `(receipt, true)` with zero extra stock debits or custody events.
    /// Changed payload at a committed `transition_key` refuses with `FQUARRY-REF-306` (exit 6).
    #[allow(clippy::too_many_arguments)]
    pub fn fulfil(
        &mut self,
        effect_key: &str,
        transition_key: &str,
        dry_quanta: u128,
        water_quanta: u128,
        as_weighed_wet: MeasuredOrAbsent<u128>,
        booking_kind: MovementBookingKind,
    ) -> Result<(CommittedCustodyReceipt, bool), TallyRefusal> {
        if let Some(existing) = self.committed_transitions.get(transition_key) {
            if existing.effect_key == effect_key
                && existing.dry_quanta == dry_quanta
                && existing.water_quanta == water_quanta
                && existing.as_weighed_wet == as_weighed_wet
                && existing.booking_kind == booking_kind
            {
                return Ok((existing.clone(), true));
            }
            return Err(TallyRefusal::occurrence_conflict(format!(
                "changed payload reusing committed transition_key `{transition_key}`"
            )));
        }
        if booking_kind == MovementBookingKind::ExternalSale
            && matches!(as_weighed_wet, MeasuredOrAbsent::Absent(_))
        {
            return Err(TallyRefusal::categorical_preaudit(
                "unweighed internal leg cannot book as an external sale",
            ));
        }
        let res = self.reservations.get_mut(effect_key).ok_or_else(|| {
            TallyRefusal::stale_basis(format!("unknown reservation effect_key `{effect_key}`"))
        })?;
        if res.settled {
            return Err(TallyRefusal::stale_basis(format!(
                "reservation `{effect_key}` already settled"
            )));
        }
        let next_outstanding = res.outstanding.checked_sub(dry_quanta).ok_or_else(|| {
            TallyRefusal::conservation_violation("fulfilment exceeds outstanding reservation")
        })?;
        let next_water = self
            .free_water_quanta
            .checked_sub(water_quanta)
            .ok_or_else(|| {
                TallyRefusal::conservation_violation("insufficient free water quanta")
            })?;
        res.outstanding = next_outstanding;
        self.free_water_quanta = next_water;
        self.destination_dry_quanta = self
            .destination_dry_quanta
            .checked_add(dry_quanta)
            .ok_or_else(|| TallyRefusal::conservation_violation("destination dry overflow"))?;
        self.destination_water_quanta = self
            .destination_water_quanta
            .checked_add(water_quanta)
            .ok_or_else(|| TallyRefusal::conservation_violation("destination water overflow"))?;
        self.stock_debit_count += 1;

        let receipt = CommittedCustodyReceipt {
            event_seq: (self.durable_events.len() as u64) + 1,
            effect_key: effect_key.to_string(),
            transition_key: transition_key.to_string(),
            dry_quanta,
            water_quanta,
            as_weighed_wet,
            booking_kind,
        };
        self.committed_transitions
            .insert(transition_key.to_string(), receipt.clone());
        self.durable_events.push(receipt.clone());
        self.advance_head();
        Ok((receipt, false))
    }

    /// Settlement reads custody and applies zero stock debits; unconsumed reservation returns to free stock.
    pub fn settle(&mut self, effect_key: &str) -> Result<u128, TallyRefusal> {
        let res = self.reservations.get_mut(effect_key).ok_or_else(|| {
            TallyRefusal::stale_basis(format!("unknown reservation effect_key `{effect_key}`"))
        })?;
        if !res.settled {
            let released = res.outstanding;
            res.outstanding = 0;
            res.settled = true;
            self.free_dry_quanta = self
                .free_dry_quanta
                .checked_add(released)
                .ok_or_else(|| TallyRefusal::conservation_violation("free stock overflow"))?;
            self.advance_head();
        }
        let settled_dry: u128 = self
            .durable_events
            .iter()
            .filter(|ev| ev.effect_key == effect_key)
            .map(|ev| ev.dry_quanta)
            .sum();
        Ok(settled_dry)
    }

    /// Any scale-based billing or reconciliation action requiring a scale weight on an unweighed leg refuses.
    pub fn require_scale_weight_for_action(
        receipt: &CommittedCustodyReceipt,
    ) -> Result<u128, TallyRefusal> {
        match receipt.as_weighed_wet {
            MeasuredOrAbsent::Measured(w) => Ok(w),
            MeasuredOrAbsent::Absent(class) => Err(TallyRefusal::outside_observability(format!(
                "scale-based action requires scale weight, but leg `{}` carries typed absence {}",
                receipt.transition_key,
                class.as_str()
            ))),
        }
    }
}

/// Categorical pre-audit / circular-meter guard (`G-TALLY-1`, `FQUARRY-REF-850`, exit 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CategoricalAuditDefect {
    SequenceGap,
    DuplicateOrVoidTicket,
    WrongSkuOrInternalAsExternalSale,
    CircularSingleMeter,
}

pub fn run_categorical_preaudit(defects: &[CategoricalAuditDefect]) -> Result<(), TallyRefusal> {
    if let Some(first) = defects.first() {
        return Err(TallyRefusal::categorical_preaudit(format!(
            "categorical ticket/belt pre-audit blocked numerical WLS: {first:?}"
        )));
    }
    Ok(())
}

// ============================================================================
// Reclaim Schedule & KA-AGG-18 Mirrors (TALLY-11)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SegregationAssumption {
    Segregated,
    Commingled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RehandleWitness {
    pub blocking_parcel_id: String,
    pub destination: Option<String>,
    pub loader_rate_dry_st_per_h: u64,
    pub blocking_mass: CustodyMass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReclaimableInventoryView {
    pub buried_parcel_id: String,
    pub buried_mass: CustodyMass,
    pub view_hold_epoch: u64,
    pub current_hold_epoch: u64,
    pub expected_destination: String,
    pub rehandle: RehandleWitness,
    pub segregation: SegregationAssumption,
    pub quantum_scale_per_st: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReclaimPlanResult {
    pub horizon_hours: u64,
    pub cleared_dry_st: u64,
    pub cleared_water_st: u64,
    pub reclaimed_buried_dry_st: u64,
    pub reclaimed_buried_water_st: u64,
    pub total_conserved_dry_st: u64,
    pub total_conserved_water_st: u64,
    pub output_lineage: Vec<String>,
    pub lineage_changed: bool,
    pub requires_lot_reevaluation: bool,
    pub released: bool,
}

pub fn evaluate_reclaim_schedule(
    view: &ReclaimableInventoryView,
    horizon_hours: u64,
) -> Result<ReclaimPlanResult, TallyRefusal> {
    if view.view_hold_epoch != view.current_hold_epoch {
        return Err(TallyRefusal::reclaim_infeasible(format!(
            "stale hold epoch: view {} != current {}",
            view.view_hold_epoch, view.current_hold_epoch
        )));
    }
    let Some(dest) = view.rehandle.destination.as_deref() else {
        return Err(TallyRefusal::reclaim_infeasible(
            "rehandle destination removed; buried lot cannot count as immediate supply",
        ));
    };
    if dest != view.expected_destination || view.rehandle.loader_rate_dry_st_per_h == 0 {
        return Err(TallyRefusal::reclaim_infeasible(
            "unadmitted rehandle destination or zero loader capacity",
        ));
    }
    let scale = view.quantum_scale_per_st;
    let block_dry = (view.rehandle.blocking_mass.total_dry()? / scale) as u64;
    let block_water = (view.rehandle.blocking_mass.water / scale) as u64;
    let buried_dry = (view.buried_mass.total_dry()? / scale) as u64;
    let buried_water = (view.buried_mass.water / scale) as u64;
    let capacity = view
        .rehandle
        .loader_rate_dry_st_per_h
        .saturating_mul(horizon_hours);

    let cleared_dry = capacity.min(block_dry);
    let remaining_cap = capacity.saturating_sub(cleared_dry);
    let reclaimed_dry = if cleared_dry == block_dry {
        remaining_cap.min(buried_dry)
    } else {
        0
    };
    let cleared_water = if block_dry == 0 {
        0
    } else {
        (u128::from(block_water) * u128::from(cleared_dry) / u128::from(block_dry)) as u64
    };
    let reclaimed_water = if buried_dry == 0 {
        0
    } else {
        (u128::from(buried_water) * u128::from(reclaimed_dry) / u128::from(buried_dry)) as u64
    };

    // Conservation check over moved + remaining stock == total input stock.
    let total_in_dry = block_dry + buried_dry;
    let total_in_water = block_water + buried_water;
    let remaining_dry = (block_dry - cleared_dry) + (buried_dry - reclaimed_dry);
    let remaining_water = (block_water - cleared_water) + (buried_water - reclaimed_water);
    let total_conserved_dry = cleared_dry + reclaimed_dry + remaining_dry;
    let total_conserved_water = cleared_water + reclaimed_water + remaining_water;
    if total_conserved_dry != total_in_dry || total_conserved_water != total_in_water {
        return Err(TallyRefusal::conservation_violation(
            "reclaim schedule violated dry or water mass conservation",
        ));
    }

    let (output_lineage, lineage_changed, requires_lot_reevaluation, released) =
        match view.segregation {
            SegregationAssumption::Segregated => {
                (vec![view.buried_parcel_id.clone()], false, false, true)
            }
            SegregationAssumption::Commingled => (
                vec![
                    view.buried_parcel_id.clone(),
                    view.rehandle.blocking_parcel_id.clone(),
                ],
                true,
                true,
                false,
            ),
        };

    Ok(ReclaimPlanResult {
        horizon_hours,
        cleared_dry_st: cleared_dry,
        cleared_water_st: cleared_water,
        reclaimed_buried_dry_st: reclaimed_dry,
        reclaimed_buried_water_st: reclaimed_water,
        total_conserved_dry_st: total_conserved_dry,
        total_conserved_water_st: total_conserved_water,
        output_lineage,
        lineage_changed,
        requires_lot_reevaluation,
        released,
    })
}

// ============================================================================
// Survey Posting Gate, Gaussian Combination & Signed Monitor (TALLY-07, TALLY-12)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookIntent {
    pub basis_kind: String,
    pub selected_estimate_exact: String,
    pub prior_estimate_exact: String,
    pub retained_inputs: Vec<String>,
    pub physical_loss_debit_exact: String,
    pub valuation_exact: Option<String>,
    pub valuation_cents: Option<i128>,
    pub posted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaussianCombinationResult {
    pub combined_mean: BigRat,
    pub combined_variance: BigRat,
    pub combined_sd: Fp,
    pub difference: BigRat,
    pub difference_z: Fp,
}

pub fn combine_independent_gaussians(
    mean1: &BigRat,
    sd1: &BigRat,
    mean2: &BigRat,
    sd2: &BigRat,
) -> Result<GaussianCombinationResult, TallyRefusal> {
    if !sd1.is_positive() || !sd2.is_positive() {
        return Err(TallyRefusal::proof_failed(
            "Gaussian combination requires positive SDs",
        ));
    }
    let v1 = sd1.square();
    let v2 = sd2.square();
    let inv1 = BigRat::one().div(&v1)?;
    let inv2 = BigRat::one().div(&v2)?;
    let w_sum = inv1.add(&inv2);
    let combined_mean = inv1.mul(mean1).add(&inv2.mul(mean2)).div(&w_sum)?;
    let combined_variance = BigRat::one().div(&w_sum)?;
    let combined_sd = Fp::from_bigrat(&combined_variance).sqrt()?;
    let difference = mean2.sub(mean1);
    let diff_sd = Fp::from_bigrat(&v1.add(&v2)).sqrt()?;
    let difference_z = Fp::from_bigrat(&difference).div(&diff_sd)?;
    Ok(GaussianCombinationResult {
        combined_mean,
        combined_variance,
        combined_sd,
        difference,
        difference_z,
    })
}

/// Signed residual monitor: accumulates signed residuals without posting (`ADR-TALLY-04`, Clause 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedResidualMonitor {
    pub observations: Vec<BigRat>,
    pub posted: bool,
}

impl SignedResidualMonitor {
    pub fn new() -> Self {
        Self {
            observations: Vec::new(),
            posted: false,
        }
    }

    pub fn record(&mut self, residual: BigRat) {
        self.observations.push(residual);
    }

    pub fn cumulative_signed_residual(&self) -> BigRat {
        self.observations
            .iter()
            .fold(BigRat::zero(), |acc, r| acc.add(r))
    }
}

impl Default for SignedResidualMonitor {
    fn default() -> Self {
        Self::new()
    }
}

/// Evaluate `SurveyPostingGate` (`G-TALLY-3`, `INV-TALLY-4`, Clause 8).
/// Notice `alpha` affects attribution testing ONLY and NEVER enters `BookIntent`.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_survey_posting_gate(
    survey_datum: &str,
    base_surface_datum: &str,
    basis: Option<&SurveyPostingBasis>,
    prior_mean: &BigRat,
    survey_mean: &BigRat,
    selected_estimate: &BigRat,
    supported_unit_rate: Option<&BigRat>,
    _alpha_for_attribution_only: &BigRat,
) -> Result<(BookIntent, AttributionDisposition), TallyRefusal> {
    if survey_datum != base_surface_datum {
        return Err(TallyRefusal::unsupported_posting(format!(
            "survey datum `{survey_datum}` does not match base surface datum `{base_surface_datum}`"
        )));
    }
    match basis {
        None => Err(TallyRefusal::unsupported_posting(
            "residual posting refused without SupportedCorrection or ControllerApprovedEstimateRevision basis",
        )),
        Some(SurveyPostingBasis::ControllerApprovedEstimateRevision(policy_ref)) => Ok((
            BookIntent {
                basis_kind: format!("ControllerApprovedEstimateRevision:{policy_ref}"),
                selected_estimate_exact: selected_estimate.to_canonical_string(),
                prior_estimate_exact: prior_mean.to_canonical_string(),
                retained_inputs: vec![
                    prior_mean.to_canonical_string(),
                    survey_mean.to_canonical_string(),
                ],
                physical_loss_debit_exact: BigRat::zero().to_canonical_string(),
                valuation_exact: None,
                valuation_cents: None,
                posted: true,
            },
            AttributionDisposition::Unresolved,
        )),
        Some(SurveyPostingBasis::SupportedCorrection(evidence_ref)) => {
            let delta = survey_mean.sub(prior_mean);
            let rate = supported_unit_rate.ok_or_else(|| {
                TallyRefusal::unsupported_posting(
                    "SupportedCorrection requires an exact unit valuation rate",
                )
            })?;
            let val = delta.mul(rate);
            let cents = val.round_half_even_i128_scaled(2).ok_or_else(|| {
                TallyRefusal::proof_failed("supported correction cents overflowed i128")
            })?;
            Ok((
                BookIntent {
                    basis_kind: format!("SupportedCorrection:{evidence_ref}"),
                    selected_estimate_exact: survey_mean.to_canonical_string(),
                    prior_estimate_exact: prior_mean.to_canonical_string(),
                    retained_inputs: vec![
                        prior_mean.to_canonical_string(),
                        survey_mean.to_canonical_string(),
                    ],
                    physical_loss_debit_exact: delta.to_canonical_string(),
                    valuation_exact: Some(val.to_canonical_string()),
                    valuation_cents: Some(cents),
                    posted: true,
                },
                AttributionDisposition::Supported(evidence_ref.clone()),
            ))
        }
    }
}

/// Evaluate attribution disposition from a residual alone: never names theft or a plug
/// without independent causal evidence (`INV-TALLY-4`, Clause 8).
pub fn evaluate_residual_attribution_only(
    z_stat: &Fp,
    alpha: &BigRat,
    independent_causal_evidence: Option<&str>,
) -> Result<AttributionDisposition, TallyRefusal> {
    if let Some(ev) = independent_causal_evidence {
        return Ok(AttributionDisposition::Supported(ev.to_string()));
    }
    let z_crit = fp_inv_normal(&Fp::from_bigrat(
        &BigRat::one().sub(&alpha.div(&BigRat::from_i128(2))?),
    ))?;
    if z_stat.abs() > z_crit {
        Ok(AttributionDisposition::AnomalyUnattributed)
    } else {
        Ok(AttributionDisposition::Unresolved)
    }
}

// ============================================================================
// Strict Std-Only TOML Fixture Parser (Zero External TOML Dependency)
// ============================================================================

#[derive(Clone, Debug)]
struct ParsedToml {
    scalars: BTreeMap<String, String>,
    arrays: BTreeMap<String, Vec<String>>,
}

impl ParsedToml {
    fn parse(raw: &str) -> Result<Self, TallyRefusal> {
        let mut section = String::new();
        let mut scalars = BTreeMap::new();
        let mut arrays = BTreeMap::new();
        let mut in_multiline = false;
        let mut multiline_key = String::new();
        let mut multiline_buf = String::new();

        for (line_no, raw_line) in raw.lines().enumerate() {
            let line = raw_line.trim();
            if in_multiline {
                if let Some(before) = line.strip_suffix("\"\"\"") {
                    if !before.is_empty() {
                        multiline_buf.push_str(before);
                    }
                    scalars.insert(multiline_key.clone(), multiline_buf.clone());
                    in_multiline = false;
                    multiline_key.clear();
                    multiline_buf.clear();
                } else {
                    multiline_buf.push_str(raw_line);
                    multiline_buf.push('\n');
                }
                continue;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') && !line.starts_with("[[") {
                section = line[1..line.len() - 1].trim().to_string();
                continue;
            }
            let Some((k_raw, v_raw)) = line.split_once('=') else {
                return Err(TallyRefusal::proof_failed(format!(
                    "malformed TOML line {}: `{line}`",
                    line_no + 1
                )));
            };
            let k = k_raw.trim();
            let full_key = if section.is_empty() {
                k.to_string()
            } else {
                format!("{section}.{k}")
            };
            let v = v_raw.trim();
            if let Some(rest) = v.strip_prefix("\"\"\"") {
                if let Some(single) = rest.strip_suffix("\"\"\"") {
                    scalars.insert(full_key, single.to_string());
                } else {
                    in_multiline = true;
                    multiline_key = full_key;
                    multiline_buf.clear();
                    if !rest.is_empty() {
                        multiline_buf.push_str(rest);
                        multiline_buf.push('\n');
                    }
                }
                continue;
            }
            if v.starts_with('[') && v.ends_with(']') {
                let inner = v[1..v.len() - 1].trim();
                let mut items = Vec::new();
                if !inner.is_empty() {
                    for part in inner.split(',') {
                        let p = part.trim();
                        if p.starts_with('"') && p.ends_with('"') && p.len() >= 2 {
                            items.push(p[1..p.len() - 1].to_string());
                        } else if !p.is_empty() {
                            items.push(p.to_string());
                        }
                    }
                }
                arrays.insert(full_key, items);
                continue;
            }
            if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
                scalars.insert(full_key, v[1..v.len() - 1].to_string());
            } else {
                // Strip trailing inline comment if unquoted
                let clean = v.split('#').next().unwrap_or(v).trim();
                scalars.insert(full_key, clean.to_string());
            }
        }
        if in_multiline {
            return Err(TallyRefusal::proof_failed(
                "unterminated multiline string in TOML fixture",
            ));
        }
        Ok(Self { scalars, arrays })
    }

    fn req_str(&self, key: &str) -> Result<&str, TallyRefusal> {
        self.scalars.get(key).map(String::as_str).ok_or_else(|| {
            TallyRefusal::proof_failed(format!("missing required fixture key `{key}`"))
        })
    }

    fn req_rat(&self, key: &str) -> Result<BigRat, TallyRefusal> {
        BigRat::parse_canonical(self.req_str(key)?)
    }

    fn req_u64(&self, key: &str) -> Result<u64, TallyRefusal> {
        self.req_str(key)?
            .parse::<u64>()
            .map_err(|e| TallyRefusal::proof_failed(format!("invalid u64 for `{key}`: {e}")))
    }

    fn req_u128(&self, key: &str) -> Result<u128, TallyRefusal> {
        self.req_str(key)?
            .parse::<u128>()
            .map_err(|e| TallyRefusal::proof_failed(format!("invalid u128 for `{key}`: {e}")))
    }

    fn req_i128(&self, key: &str) -> Result<i128, TallyRefusal> {
        self.req_str(key)?
            .parse::<i128>()
            .map_err(|e| TallyRefusal::proof_failed(format!("invalid i128 for `{key}`: {e}")))
    }

    fn req_bool(&self, key: &str) -> Result<bool, TallyRefusal> {
        match self.req_str(key)? {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(TallyRefusal::proof_failed(format!(
                "invalid bool `{other}` for `{key}`"
            ))),
        }
    }

    fn req_str_array(&self, key: &str) -> Result<&[String], TallyRefusal> {
        self.arrays.get(key).map(Vec::as_slice).ok_or_else(|| {
            TallyRefusal::proof_failed(format!("missing required fixture array `{key}`"))
        })
    }

    fn has_key(&self, key: &str) -> bool {
        self.scalars.contains_key(key) || self.arrays.contains_key(key)
    }
}

fn validate_fixture_header(doc: &ParsedToml) -> Result<(String, String), TallyRefusal> {
    if doc.req_str("schema_version")? != TALLY_FIXTURE_SCHEMA_V1 {
        return Err(TallyRefusal::proof_failed(
            "unexpected fixture schema_version",
        ));
    }
    if doc.req_str("gate_id")? != GATE_TALLY_01_ID {
        return Err(TallyRefusal::proof_failed("unexpected fixture gate_id"));
    }
    if !doc.req_bool("synthetic")? {
        return Err(TallyRefusal::proof_failed(
            "GATE-TALLY-01 M0 fixtures must declare synthetic = true",
        ));
    }
    if doc.req_str("world")? != "Sim" {
        return Err(TallyRefusal::proof_failed(
            "GATE-TALLY-01 M0 fixtures must declare world = \"Sim\"",
        ));
    }
    Ok((
        doc.req_str("case_id")?.to_string(),
        doc.req_str("step_id")?.to_string(),
    ))
}

fn expect_eq_str(field: &str, actual: &str, expected: &str) -> Result<(), TallyRefusal> {
    if actual != expected {
        return Err(TallyRefusal::proof_failed(format!(
            "mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn expect_eq_rat(field: &str, actual: &BigRat, expected: &BigRat) -> Result<(), TallyRefusal> {
    if actual != expected {
        return Err(TallyRefusal::proof_failed(format!(
            "rational mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn expect_eq_u64(field: &str, actual: u64, expected: u64) -> Result<(), TallyRefusal> {
    if actual != expected {
        return Err(TallyRefusal::proof_failed(format!(
            "integer mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn expect_eq_i128(field: &str, actual: i128, expected: i128) -> Result<(), TallyRefusal> {
    if actual != expected {
        return Err(TallyRefusal::proof_failed(format!(
            "integer mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn expect_eq_bool(field: &str, actual: bool, expected: bool) -> Result<(), TallyRefusal> {
    if actual != expected {
        return Err(TallyRefusal::proof_failed(format!(
            "boolean mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn expect_within_tol(
    field: &str,
    actual: &BigRat,
    expected: &BigRat,
    tol: &BigRat,
) -> Result<(), TallyRefusal> {
    let diff = actual.sub(expected).abs();
    if diff > *tol {
        return Err(TallyRefusal::proof_failed(format!(
            "tolerance violation on `{field}`: |{actual} - {expected}| = {diff} > {tol}"
        )));
    }
    Ok(())
}

// ============================================================================
// Structured Case & Control Execution Reports (Zero Echo, Schema-Driven)
// ============================================================================

/// Deterministic canonical report emitted by executing one GATE-TALLY-01 case fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TallyCaseReport {
    pub gate_id: String,
    pub case_id: String,
    pub step_id: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub refusal_code: Option<String>,
    pub exit_code: u8,
    pub computed_values: BTreeMap<String, String>,
    pub mc_replication: Option<McBoundaryReplication>,
}

/// Deterministic canonical report emitted by executing one named negative or foil control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TallyControlReport {
    pub gate_id: String,
    pub control_id: String,
    pub case_id: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub expected_refusal_code: Option<String>,
    pub observed_refusal_code: Option<String>,
    pub exit_code: u8,
    pub passed_as_expected: bool,
    pub computed_values: BTreeMap<String, String>,
}

/// Evaluate a parsed fixture strictly from its input structure (never branching on `case_id`
/// to echo expected values).
pub fn evaluate_fixture_str(raw: &str) -> Result<TallyCaseReport, TallyRefusal> {
    let fixture_digest = blake3_wire_digest(raw.as_bytes());
    let doc = ParsedToml::parse(raw)?;
    let (case_id, step_id) = validate_fixture_header(&doc)?;

    if doc.has_key("inputs.production_obs") && doc.has_key("inputs.pile_delta_obs") {
        eval_linear_wls_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.injected_bias") && doc.has_key("inputs.target_power") {
        eval_gross_error_power_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.months") && doc.has_key("inputs.reference_row_c0") {
        eval_rank_lift_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.shipments_wet_st") && doc.has_key("inputs.moisture_sd") {
        eval_moisture_cov_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.opening_i0") && doc.has_key("inputs.ending_i1_obs") {
        eval_empty_pile_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.indep_var") && doc.has_key("inputs.shared_var") {
        eval_shared_bias_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.residual_dry_st") && doc.has_key("inputs.intent_basis") {
        eval_unsupported_posting_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.fulfil_dry_st") && doc.has_key("inputs.transition_key") {
        eval_single_reservation_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.partial1_dry_st") && doc.has_key("inputs.partial2_dry_st") {
        eval_split_partials_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.mutated_fulfil_dry_st")
        && doc.has_key("inputs.unweighed_internal_dry_st")
    {
        eval_conflicts_and_absence_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.buried_dry_st") && doc.has_key("inputs.blocking_dry_st") {
        eval_reclaim_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.prior_mean") && doc.has_key("inputs.kat04_unit_rate_usd_per_st") {
        eval_estimate_vs_attribution_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else if doc.has_key("inputs.src_stone_57") && doc.has_key("inputs.lot_c_water") {
        eval_custody_quanta_fixture(&doc, &case_id, &step_id, fixture_digest)
    } else {
        Err(TallyRefusal::proof_failed(format!(
            "unrecognized GATE-TALLY-01 fixture input schema in `{step_id}`"
        )))
    }
}

fn eval_linear_wls_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let obs = [
        doc.req_rat("inputs.production_obs")?,
        doc.req_rat("inputs.shipments_obs")?,
        doc.req_rat("inputs.pile_delta_obs")?,
    ];
    let vars = [
        doc.req_rat("inputs.production_sd")?.square(),
        doc.req_rat("inputs.shipments_sd")?.square(),
        doc.req_rat("inputs.pile_delta_sd")?.square(),
    ];
    let signs = [BigRat::one(), BigRat::from_i128(-1), BigRat::from_i128(-1)];
    let alpha = doc.req_rat("inputs.alpha")?;
    let res = solve_single_constraint_wls(&obs, &vars, &signs, &BigRat::zero(), &alpha)?;

    expect_eq_rat(
        "closure_exact",
        &res.closure,
        &doc.req_rat("expected.closure_exact")?,
    )?;
    expect_eq_rat(
        "total_variance_exact",
        &res.total_variance,
        &doc.req_rat("expected.total_variance_exact")?,
    )?;
    expect_eq_rat(
        "p_hat_exact",
        &res.fitted[0],
        &doc.req_rat("expected.p_hat_exact")?,
    )?;
    expect_eq_str(
        "p_hat_4dp",
        &res.fitted[0].round_half_even_decimal(4),
        doc.req_str("expected.p_hat_4dp")?,
    )?;
    expect_eq_rat(
        "s_hat_exact",
        &res.fitted[1],
        &doc.req_rat("expected.s_hat_exact")?,
    )?;
    expect_eq_str(
        "s_hat_4dp",
        &res.fitted[1].round_half_even_decimal(4),
        doc.req_str("expected.s_hat_4dp")?,
    )?;
    expect_eq_rat(
        "delta_i_hat_exact",
        &res.fitted[2],
        &doc.req_rat("expected.delta_i_hat_exact")?,
    )?;
    expect_eq_str(
        "delta_i_hat_4dp",
        &res.fitted[2].round_half_even_decimal(4),
        doc.req_str("expected.delta_i_hat_4dp")?,
    )?;
    expect_eq_rat(
        "fitted_closure_exact",
        &res.fitted_closure,
        &doc.req_rat("expected.fitted_closure_exact")?,
    )?;
    expect_eq_rat(
        "chi2_exact",
        &res.chi2,
        &doc.req_rat("expected.chi2_exact")?,
    )?;
    expect_eq_str(
        "chi2_6dp",
        &res.chi2.round_half_even_decimal(6),
        doc.req_str("expected.chi2_6dp")?,
    )?;
    let p_str = res.p_value.format_decimal(6);
    expect_eq_str("p_value_6dp", &p_str, doc.req_str("expected.p_value_6dp")?)?;
    expect_within_tol(
        "p_value_tol",
        &res.p_value.to_bigrat(),
        &doc.req_rat("expected.p_value_6dp")?,
        &doc.req_rat("expected.p_value_tol")?,
    )?;
    expect_eq_bool(
        "passes_at_alpha",
        res.passes_at_alpha,
        doc.req_bool("expected.passes_at_alpha")?,
    )?;
    expect_eq_str(
        "recon_status",
        res.status.as_str(),
        doc.req_str("expected.recon_status")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("closure_exact".into(), res.closure.to_canonical_string());
    cv.insert("p_hat_exact".into(), res.fitted[0].to_canonical_string());
    cv.insert("s_hat_exact".into(), res.fitted[1].to_canonical_string());
    cv.insert(
        "delta_i_hat_exact".into(),
        res.fitted[2].to_canonical_string(),
    );
    cv.insert(
        "fitted_closure_exact".into(),
        res.fitted_closure.to_canonical_string(),
    );
    cv.insert("chi2_exact".into(), res.chi2.to_canonical_string());
    cv.insert("p_value_6dp".into(), p_str);
    cv.insert("recon_status".into(), res.status.as_str().to_string());
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_gross_error_power_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let v_total = doc
        .req_rat("inputs.production_sd")?
        .square()
        .add(&doc.req_rat("inputs.shipments_sd")?.square())
        .add(&doc.req_rat("inputs.pile_delta_sd")?.square());
    let bias = doc.req_rat("inputs.injected_bias")?;
    let probe = doc.req_rat("inputs.probe_bias")?;
    let alpha = doc.req_rat("inputs.alpha")?;
    let target_power = doc.req_rat("inputs.target_power")?;

    let chi2 = bias.square().div(&v_total)?;
    let p_val = chi2_df1_sf(&chi2)?;
    let rejects = p_val < Fp::from_bigrat(&alpha);
    let (status, refusal) = if rejects {
        (
            ReconStatus::Conflicted,
            TallyRefusal::gross_error_or_boundary("injected gross error rejected at alpha"),
        )
    } else {
        return Err(TallyRefusal::proof_failed(
            "expected gross error to reject at alpha",
        ));
    };
    let pwr = evaluate_normal_power(&v_total, &alpha, &target_power, &probe)?;
    let pwr_pct = pwr.power_at_probe.mul_u32(100);

    expect_eq_rat(
        "total_variance_exact",
        &v_total,
        &doc.req_rat("expected.total_variance_exact")?,
    )?;
    expect_eq_rat("chi2_exact", &chi2, &doc.req_rat("expected.chi2_exact")?)?;
    expect_eq_str(
        "chi2_6dp",
        &chi2.round_half_even_decimal(6),
        doc.req_str("expected.chi2_6dp")?,
    )?;
    expect_eq_str(
        "p_value_6dp",
        &p_val.format_decimal(6),
        doc.req_str("expected.p_value_6dp")?,
    )?;
    expect_eq_bool(
        "rejects_at_alpha",
        rejects,
        doc.req_bool("expected.rejects_at_alpha")?,
    )?;
    expect_eq_str(
        "recon_status",
        status.as_str(),
        doc.req_str("expected.recon_status")?,
    )?;
    expect_eq_str(
        "gross_error_refusal_code",
        &refusal.code,
        doc.req_str("expected.gross_error_refusal_code")?,
    )?;
    expect_eq_u64(
        "gross_error_refusal_exit",
        u64::from(refusal.exit_code),
        doc.req_u64("expected.gross_error_refusal_exit")?,
    )?;
    expect_eq_str(
        "closure_sd_4dp",
        &pwr.closure_sd.format_decimal(4),
        doc.req_str("expected.closure_sd_4dp")?,
    )?;
    expect_eq_str(
        "z_alpha_half_6dp",
        &pwr.z_alpha_half.format_decimal(6),
        doc.req_str("expected.z_alpha_half_6dp")?,
    )?;
    expect_eq_str(
        "z_power_6dp",
        &pwr.z_power.format_decimal(6),
        doc.req_str("expected.z_power_6dp")?,
    )?;
    expect_eq_str(
        "mdb_80_2dp",
        &pwr.mdb.format_decimal(2),
        doc.req_str("expected.mdb_80_2dp")?,
    )?;
    expect_eq_str(
        "mdb_80_rounded",
        &pwr.mdb.format_decimal(0),
        doc.req_str("expected.mdb_80_rounded")?,
    )?;
    expect_eq_str(
        "power_at_probe_6dp",
        &pwr.power_at_probe.format_decimal(6),
        doc.req_str("expected.power_at_probe_6dp")?,
    )?;
    expect_eq_str(
        "power_at_probe_pct_2dp",
        &pwr_pct.format_decimal(2),
        doc.req_str("expected.power_at_probe_pct_2dp")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("chi2_exact".into(), chi2.to_canonical_string());
    cv.insert("p_value_6dp".into(), p_val.format_decimal(6));
    cv.insert("mdb_80_rounded".into(), pwr.mdb.format_decimal(0));
    cv.insert("power_at_probe_pct_2dp".into(), pwr_pct.format_decimal(2));
    cv.insert("gross_error_refusal_code".into(), refusal.code);
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_rank_lift_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let months = doc.req_i128("inputs.months")?;
    let scale = doc.req_i128("inputs.row_scale")?;
    let c0_sign = doc.req_i128("inputs.col0_sign")?;
    let c1_sign = doc.req_i128("inputs.col1_sign")?;
    let ref_c0 = doc.req_i128("inputs.reference_row_c0")?;
    let ref_c1 = doc.req_i128("inputs.reference_row_c1")?;

    let mut rows: Vec<(i128, i128)> = (1..=months)
        .map(|m| (scale * m * c0_sign, scale * m * c1_sign))
        .collect();
    let before = jacobian_rank_2col_by_minors(&rows);
    rows.push((ref_c0, ref_c1));
    let after = jacobian_rank_2col_by_minors(&rows);

    expect_eq_u64(
        "rank_before",
        before.rank as u64,
        doc.req_u64("expected.rank_before")?,
    )?;
    expect_eq_u64(
        "nonzero_minors_before",
        before.nonzero_2x2_minors as u64,
        doc.req_u64("expected.nonzero_minors_before")?,
    )?;
    expect_eq_str(
        "before_status",
        before.status.as_str(),
        doc.req_str("expected.before_status")?,
    )?;
    let before_ref = before
        .refusal
        .as_ref()
        .ok_or_else(|| TallyRefusal::proof_failed("expected rank-1 refusal"))?;
    expect_eq_str(
        "before_refusal_code",
        &before_ref.code,
        doc.req_str("expected.before_refusal_code")?,
    )?;
    expect_eq_u64(
        "before_refusal_exit",
        u64::from(before_ref.exit_code),
        doc.req_u64("expected.before_refusal_exit")?,
    )?;
    expect_eq_u64(
        "rank_after",
        after.rank as u64,
        doc.req_u64("expected.rank_after")?,
    )?;
    expect_eq_u64(
        "nonzero_minors_after",
        after.nonzero_2x2_minors as u64,
        doc.req_u64("expected.nonzero_minors_after")?,
    )?;
    expect_eq_bool(
        "after_identifiable",
        after.refusal.is_none(),
        doc.req_bool("expected.after_identifiable")?,
    )?;
    expect_eq_str(
        "after_status",
        after.status.as_str(),
        doc.req_str("expected.after_status")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("rank_before".into(), before.rank.to_string());
    cv.insert("before_refusal_code".into(), before_ref.code.clone());
    cv.insert("rank_after".into(), after.rank.to_string());
    cv.insert(
        "nonzero_minors_after".into(),
        after.nonzero_2x2_minors.to_string(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_moisture_cov_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let s_wet = doc.req_rat("inputs.shipments_wet_st")?;
    let s_dry = doc.req_rat("inputs.shipments_dry_st")?;
    let scale_rel = doc.req_rat("inputs.scale_rel_sd")?;
    let moisture_sd = doc.req_rat("inputs.moisture_sd")?;
    let v_p = doc.req_rat("inputs.production_sd")?.square();
    let v_di = doc.req_rat("inputs.pile_delta_sd")?.square();
    let closure = doc.req_rat("inputs.closure_residual")?;
    let naive_sd = doc.req_rat("inputs.naive_ticket_sd")?;

    let prop = propagate_wet_to_dry_variance(&s_wet, &s_dry, &scale_rel, &moisture_sd)?;
    let foil = propagate_wet_to_dry_variance(&s_wet, &s_dry, &scale_rel, &BigRat::zero())?;
    let sd_inflation = prop.sd_s_dry.div(&Fp::from_bigrat(&naive_sd))?;
    let total_old = v_p.add(&naive_sd.square()).add(&v_di);
    let total_new = v_p.add(&prop.total_var_s_dry).add(&v_di);
    let adj_old = naive_sd.square().div(&total_old)?.mul(&closure);
    let adj_new = prop.total_var_s_dry.div(&total_new)?.mul(&closure);
    let adj_inflation = adj_new.div(&adj_old)?;
    let foil_total = v_p.add(&foil.total_var_s_dry).add(&v_di);
    let foil_adj = foil.total_var_s_dry.div(&foil_total)?.mul(&closure);

    expect_eq_rat(
        "moisture_mean_exact",
        &prop.moisture_mean,
        &doc.req_rat("expected.moisture_mean_exact")?,
    )?;
    expect_eq_str(
        "moisture_mean_pct_2dp",
        &prop
            .moisture_mean
            .mul(&BigRat::from_i128(100))
            .round_half_even_decimal(2),
        doc.req_str("expected.moisture_mean_pct_2dp")?,
    )?;
    expect_eq_rat(
        "scale_component_var_exact",
        &prop.scale_component_var,
        &doc.req_rat("expected.scale_component_var_exact")?,
    )?;
    expect_eq_rat(
        "moisture_component_var_exact",
        &prop.moisture_component_var,
        &doc.req_rat("expected.moisture_component_var_exact")?,
    )?;
    expect_eq_rat(
        "var_s_dry_exact",
        &prop.total_var_s_dry,
        &doc.req_rat("expected.var_s_dry_exact")?,
    )?;
    expect_eq_str(
        "sd_s_dry_1dp",
        &prop.sd_s_dry.format_decimal(1),
        doc.req_str("expected.sd_s_dry_1dp")?,
    )?;
    expect_eq_str(
        "sd_s_dry_4dp",
        &prop.sd_s_dry.format_decimal(4),
        doc.req_str("expected.sd_s_dry_4dp")?,
    )?;
    expect_eq_str(
        "sd_inflation_2dp",
        &sd_inflation.format_decimal(2),
        doc.req_str("expected.sd_inflation_2dp")?,
    )?;
    expect_eq_rat(
        "total_var_old_exact",
        &total_old,
        &doc.req_rat("expected.total_var_old_exact")?,
    )?;
    expect_eq_rat(
        "total_var_new_exact",
        &total_new,
        &doc.req_rat("expected.total_var_new_exact")?,
    )?;
    expect_eq_rat(
        "old_ticket_adj_exact",
        &adj_old,
        &doc.req_rat("expected.old_ticket_adj_exact")?,
    )?;
    expect_eq_str(
        "old_ticket_adj_2dp",
        &adj_old.round_half_even_decimal(2),
        doc.req_str("expected.old_ticket_adj_2dp")?,
    )?;
    expect_eq_rat(
        "new_ticket_adj_exact",
        &adj_new,
        &doc.req_rat("expected.new_ticket_adj_exact")?,
    )?;
    expect_eq_str(
        "new_ticket_adj_2dp",
        &adj_new.round_half_even_decimal(2),
        doc.req_str("expected.new_ticket_adj_2dp")?,
    )?;
    expect_eq_rat(
        "adj_inflation_exact",
        &adj_inflation,
        &doc.req_rat("expected.adj_inflation_exact")?,
    )?;
    expect_eq_str(
        "adj_inflation_1dp",
        &adj_inflation.round_half_even_decimal(1),
        doc.req_str("expected.adj_inflation_1dp")?,
    )?;
    expect_eq_rat(
        "foil_drop_moisture_cov_var_exact",
        &foil.total_var_s_dry,
        &doc.req_rat("controls.foil_drop_moisture_cov_var_exact")?,
    )?;
    expect_eq_rat(
        "foil_drop_moisture_cov_adj_exact",
        &foil_adj,
        &doc.req_rat("controls.foil_drop_moisture_cov_adj_exact")?,
    )?;
    if foil.total_var_s_dry == prop.total_var_s_dry {
        return Err(TallyRefusal::proof_failed(
            "moisture-dropping foil unexpectedly matched moisture-propagated variance",
        ));
    }

    let mut cv = BTreeMap::new();
    cv.insert(
        "var_s_dry_exact".into(),
        prop.total_var_s_dry.to_canonical_string(),
    );
    cv.insert("sd_s_dry_1dp".into(), prop.sd_s_dry.format_decimal(1));
    cv.insert("sd_inflation_2dp".into(), sd_inflation.format_decimal(2));
    cv.insert("new_ticket_adj_exact".into(), adj_new.to_canonical_string());
    cv.insert(
        "adj_inflation_1dp".into(),
        adj_inflation.round_half_even_decimal(1),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_empty_pile_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let i0 = doc.req_rat("inputs.opening_i0")?;
    let p_obs = doc.req_rat("inputs.production_obs")?;
    let sd_p_rat = doc.req_rat("inputs.production_sd")?;
    let v_p = sd_p_rat.square();
    let s_obs = doc.req_rat("inputs.shipments_obs")?;
    let sd_s_rat = doc.req_rat("inputs.shipments_sd")?;
    let v_s = sd_s_rat.square();
    let i1_obs = doc.req_rat("inputs.ending_i1_obs")?;
    let sd_i1_rat = doc.req_rat("inputs.ending_i1_sd")?;
    let v_i1 = sd_i1_rat.square();
    let alpha = doc.req_rat("inputs.alpha")?;
    let pos_tol = doc.req_rat("inputs.position_tol")?;
    let obj_tol = doc.req_rat("inputs.objective_tol")?;

    // 1. Unconstrained negative control
    let unc = solve_single_constraint_wls(
        &[p_obs.clone(), s_obs.clone(), i1_obs.clone()],
        &[v_p.clone(), v_s.clone(), v_i1.clone()],
        &[BigRat::one(), BigRat::from_i128(-1), BigRat::from_i128(-1)],
        &i0.neg(),
        &alpha,
    )?;
    let unc_ref = if unc.fitted[2].is_negative() {
        TallyRefusal::gross_error_or_boundary("unconstrained fit violates I_1 >= 0")
    } else {
        return Err(TallyRefusal::proof_failed(
            "expected unconstrained empty-pile fit to produce negative I_1",
        ));
    };

    // 2. Clip-to-zero negative control
    let clip_balance = i0.add(&unc.fitted[0]).sub(&unc.fitted[1]);
    let clip_ref = if !clip_balance.is_zero() {
        TallyRefusal::conservation_violation("clip-to-zero leaves unclosed latent balance")
    } else {
        return Err(TallyRefusal::proof_failed(
            "expected clip-to-zero control to leave non-zero latent balance",
        ));
    };

    // 3. Constrained optimum + boundary chi_bar^2 null
    let con =
        solve_constrained_empty_pile_wls(&i0, &p_obs, &v_p, &s_obs, &v_s, &i1_obs, &v_i1, &alpha)?;

    // 4. Seeded Monte-Carlo replication of the constrained null
    let mc = mc_boundary_null_replication(
        doc.req_str("mc_replication.seed_label")?,
        doc.req_u64("mc_replication.key0")? as u32,
        doc.req_u64("mc_replication.key1")? as u32,
        doc.req_u64("mc_replication.draws")?,
        sd_p_rat.round_half_even_i128_scaled(0).unwrap_or(0) as u64,
        sd_s_rat.round_half_even_i128_scaled(0).unwrap_or(0) as u64,
        sd_i1_rat.round_half_even_i128_scaled(0).unwrap_or(0) as u64,
        &con.objective,
        doc.req_u64("mc_replication.sigma_multiplier")? as u32,
    )?;
    if !mc.within_binomial_band || !mc.active_within_binomial_band {
        return Err(TallyRefusal::proof_failed(format!(
            "Monte-Carlo boundary null replication outside binomial band: emp={} analytic={} err={} max={}",
            mc.empirical_p_6dp, mc.analytic_p_6dp, mc.abs_error_6dp, mc.max_abs_error_6dp
        )));
    }

    // 5. Exact promotion control (closed vs unclosed NumericalConservationAccount)
    let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
    let unclosed_res = doc.req_i128("inputs.unclosed_promotion_residual_quanta")?;
    let closed_src = CustodyMass::single_dry("milli_short_ton_v1", "agg", 50_798 * scale, 0);
    let closed_dst = CustodyMass::single_dry("milli_short_ton_v1", "agg", 50_798 * scale, 0);
    let closed_acct = NumericalConservationAccount {
        residual: SignedCustodyMass {
            quantum: "milli_short_ton_v1".to_string(),
            dry_by_component: BTreeMap::from([("agg".to_string(), 0)]),
            water: 0,
        },
    };
    let promo_ok = closed_acct
        .promote_to_custody(
            std::slice::from_ref(&closed_src),
            std::slice::from_ref(&closed_dst),
        )
        .is_ok();
    let unclosed_acct = NumericalConservationAccount {
        residual: SignedCustodyMass {
            quantum: "milli_short_ton_v1".to_string(),
            dry_by_component: BTreeMap::from([("agg".to_string(), unclosed_res)]),
            water: 0,
        },
    };
    let promo_unclosed_err = match unclosed_acct.promote_to_custody(&[closed_src], &[closed_dst]) {
        Err(err) => err,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "unclosed account must refuse promotion",
            ));
        }
    };

    // Verify every computed value against fixture expectations
    expect_eq_rat(
        "unconstrained_closure_exact",
        &unc.closure,
        &doc.req_rat("expected.unconstrained_closure_exact")?,
    )?;
    expect_eq_rat(
        "unconstrained_chi2_exact",
        &unc.chi2,
        &doc.req_rat("expected.unconstrained_chi2_exact")?,
    )?;
    expect_eq_str(
        "unconstrained_chi2_4dp",
        &unc.chi2.round_half_even_decimal(4),
        doc.req_str("expected.unconstrained_chi2_4dp")?,
    )?;
    expect_eq_str(
        "unconstrained_p_4dp",
        &unc.p_value.format_decimal(4),
        doc.req_str("expected.unconstrained_p_4dp")?,
    )?;
    expect_eq_rat(
        "unconstrained_p_hat_exact",
        &unc.fitted[0],
        &doc.req_rat("expected.unconstrained_p_hat_exact")?,
    )?;
    expect_eq_rat(
        "unconstrained_s_hat_exact",
        &unc.fitted[1],
        &doc.req_rat("expected.unconstrained_s_hat_exact")?,
    )?;
    expect_eq_rat(
        "unconstrained_i1_exact",
        &unc.fitted[2],
        &doc.req_rat("expected.unconstrained_i1_exact")?,
    )?;
    expect_eq_str(
        "unconstrained_i1_2dp",
        &unc.fitted[2].round_half_even_decimal(2),
        doc.req_str("expected.unconstrained_i1_2dp")?,
    )?;
    expect_eq_str(
        "unconstrained_refusal_code",
        &unc_ref.code,
        doc.req_str("expected.unconstrained_refusal_code")?,
    )?;
    expect_eq_u64(
        "unconstrained_refusal_exit",
        u64::from(unc_ref.exit_code),
        doc.req_u64("expected.unconstrained_refusal_exit")?,
    )?;
    expect_eq_rat(
        "clip_latent_balance_exact",
        &clip_balance,
        &doc.req_rat("expected.clip_latent_balance_exact")?,
    )?;
    expect_eq_str(
        "clip_refusal_code",
        &clip_ref.code,
        doc.req_str("expected.clip_refusal_code")?,
    )?;
    expect_eq_u64(
        "clip_refusal_exit",
        u64::from(clip_ref.exit_code),
        doc.req_u64("expected.clip_refusal_exit")?,
    )?;
    expect_eq_rat(
        "constrained_p_exact",
        &con.p_hat,
        &doc.req_rat("expected.constrained_p_exact")?,
    )?;
    expect_within_tol(
        "constrained_p_5dp",
        &con.p_hat,
        &doc.req_rat("expected.constrained_p_5dp")?,
        &pos_tol,
    )?;
    expect_eq_str(
        "constrained_p_5dp",
        &con.p_hat.round_half_even_decimal(5),
        doc.req_str("expected.constrained_p_5dp")?,
    )?;
    expect_eq_rat(
        "constrained_s_exact",
        &con.s_hat,
        &doc.req_rat("expected.constrained_s_exact")?,
    )?;
    expect_within_tol(
        "constrained_s_5dp",
        &con.s_hat,
        &doc.req_rat("expected.constrained_s_5dp")?,
        &pos_tol,
    )?;
    expect_eq_str(
        "constrained_s_5dp",
        &con.s_hat.round_half_even_decimal(5),
        doc.req_str("expected.constrained_s_5dp")?,
    )?;
    expect_eq_rat(
        "constrained_i1_exact",
        &con.i1_hat,
        &doc.req_rat("expected.constrained_i1_exact")?,
    )?;
    expect_eq_rat(
        "constrained_latent_balance_exact",
        &con.latent_balance,
        &doc.req_rat("expected.constrained_latent_balance_exact")?,
    )?;
    expect_eq_rat(
        "constrained_obj_exact",
        &con.objective,
        &doc.req_rat("expected.constrained_obj_exact")?,
    )?;
    expect_within_tol(
        "constrained_obj_8dp",
        &con.objective,
        &doc.req_rat("expected.constrained_obj_8dp")?,
        &obj_tol,
    )?;
    expect_eq_str(
        "constrained_obj_8dp",
        &con.objective.round_half_even_decimal(8),
        doc.req_str("expected.constrained_obj_8dp")?,
    )?;
    expect_eq_str(
        "boundary_p_df1_6dp",
        &con.p_df1.format_decimal(6),
        doc.req_str("expected.boundary_p_df1_6dp")?,
    )?;
    expect_eq_str(
        "boundary_p_df2_6dp",
        &con.p_df2.format_decimal(6),
        doc.req_str("expected.boundary_p_df2_6dp")?,
    )?;
    expect_eq_str(
        "boundary_p_mix_6dp",
        &con.boundary_p_mix.format_decimal(6),
        doc.req_str("expected.boundary_p_mix_6dp")?,
    )?;
    expect_eq_bool(
        "boundary_passes_at_alpha",
        con.passes_at_alpha,
        doc.req_bool("expected.boundary_passes_at_alpha")?,
    )?;
    expect_eq_str(
        "mc_analytic_p_6dp",
        &mc.analytic_p_6dp,
        doc.req_str("mc_replication.expected_p_6dp")?,
    )?;
    expect_eq_str(
        "mc_binomial_se_6dp",
        &mc.binomial_se_6dp,
        doc.req_str("mc_replication.binomial_se_6dp")?,
    )?;
    expect_eq_str(
        "mc_max_abs_error_6dp",
        &mc.max_abs_error_6dp,
        doc.req_str("mc_replication.max_abs_error_6dp")?,
    )?;
    expect_eq_bool(
        "promotion_closed_succeeds",
        promo_ok,
        doc.req_bool("expected.promotion_closed_succeeds")?,
    )?;
    expect_eq_str(
        "promotion_unclosed_refusal_code",
        &promo_unclosed_err.code,
        doc.req_str("expected.promotion_unclosed_refusal_code")?,
    )?;
    expect_eq_u64(
        "promotion_unclosed_refusal_exit",
        u64::from(promo_unclosed_err.exit_code),
        doc.req_u64("expected.promotion_unclosed_refusal_exit")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "constrained_p_exact".into(),
        con.p_hat.to_canonical_string(),
    );
    cv.insert(
        "constrained_s_exact".into(),
        con.s_hat.to_canonical_string(),
    );
    cv.insert(
        "constrained_i1_exact".into(),
        con.i1_hat.to_canonical_string(),
    );
    cv.insert(
        "constrained_obj_exact".into(),
        con.objective.to_canonical_string(),
    );
    cv.insert(
        "boundary_p_mix_6dp".into(),
        con.boundary_p_mix.format_decimal(6),
    );
    cv.insert("mc_empirical_p_6dp".into(), mc.empirical_p_6dp.clone());
    cv.insert(
        "mc_active_fraction_6dp".into(),
        mc.active_fraction_6dp.clone(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: Some(mc),
    })
}

fn eval_shared_bias_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let indep = doc.req_rat("inputs.indep_var")?;
    let shared = doc.req_rat("inputs.shared_var")?;
    let s00 = indep.add(&shared);
    let s01 = shared.clone();
    let s11 = s00.clone();
    let rho = s01.div(&s00)?;
    let opp_r0 = doc.req_rat("inputs.opp_r0")?;
    let opp_r1 = doc.req_rat("inputs.opp_r1")?;
    let same_r0 = doc.req_rat("inputs.same_r0")?;
    let same_r1 = doc.req_rat("inputs.same_r1")?;
    let alpha = doc.req_rat("inputs.alpha")?;

    let joint_opp = evaluate_2x2_joint_chi2(&s00, &s01, &s11, &opp_r0, &opp_r1, &alpha)?;
    let block_diag =
        evaluate_2x2_joint_chi2(&s00, &BigRat::zero(), &s11, &opp_r0, &opp_r1, &alpha)?;
    let joint_same = evaluate_2x2_joint_chi2(&s00, &s01, &s11, &same_r0, &same_r1, &alpha)?;

    expect_eq_rat(
        "sigma_00_exact",
        &s00,
        &doc.req_rat("expected.sigma_00_exact")?,
    )?;
    expect_eq_rat(
        "sigma_01_exact",
        &s01,
        &doc.req_rat("expected.sigma_01_exact")?,
    )?;
    expect_eq_rat(
        "sigma_11_exact",
        &s11,
        &doc.req_rat("expected.sigma_11_exact")?,
    )?;
    expect_eq_rat("rho_exact", &rho, &doc.req_rat("expected.rho_exact")?)?;
    expect_eq_rat(
        "det_sigma_exact",
        &joint_opp.det_sigma,
        &doc.req_rat("expected.det_sigma_exact")?,
    )?;
    expect_eq_rat(
        "joint_opp_chi2_exact",
        &joint_opp.chi2,
        &doc.req_rat("expected.joint_opp_chi2_exact")?,
    )?;
    expect_eq_str(
        "joint_opp_chi2_3dp",
        &joint_opp.chi2.round_half_even_decimal(3),
        doc.req_str("expected.joint_opp_chi2_3dp")?,
    )?;
    expect_eq_str(
        "joint_opp_p_4dp",
        &joint_opp.p_value.format_decimal(4),
        doc.req_str("expected.joint_opp_p_4dp")?,
    )?;
    expect_eq_str(
        "joint_opp_p_6dp",
        &joint_opp.p_value.format_decimal(6),
        doc.req_str("expected.joint_opp_p_6dp")?,
    )?;
    expect_eq_bool(
        "joint_opp_rejects",
        joint_opp.rejects_at_alpha,
        doc.req_bool("expected.joint_opp_rejects")?,
    )?;
    expect_eq_str(
        "joint_opp_status",
        joint_opp.status.as_str(),
        doc.req_str("expected.joint_opp_status")?,
    )?;
    let ref_opp = joint_opp
        .refusal
        .as_ref()
        .ok_or_else(|| TallyRefusal::proof_failed("expected joint shared-bias refusal"))?;
    expect_eq_str(
        "joint_opp_refusal_code",
        &ref_opp.code,
        doc.req_str("expected.joint_opp_refusal_code")?,
    )?;
    expect_eq_u64(
        "joint_opp_refusal_exit",
        u64::from(ref_opp.exit_code),
        doc.req_u64("expected.joint_opp_refusal_exit")?,
    )?;

    // Record and validate foils (never decide verdict)
    expect_eq_rat(
        "block_diag_chi2_exact",
        &block_diag.chi2,
        &doc.req_rat("controls.block_diag_chi2_exact")?,
    )?;
    expect_eq_str(
        "block_diag_chi2_3dp",
        &block_diag.chi2.round_half_even_decimal(3),
        doc.req_str("controls.block_diag_chi2_3dp")?,
    )?;
    expect_eq_str(
        "block_diag_p_4dp",
        &block_diag.p_value.format_decimal(4),
        doc.req_str("controls.block_diag_p_4dp")?,
    )?;
    expect_eq_bool(
        "block_diag_passes_foil",
        !block_diag.rejects_at_alpha,
        doc.req_bool("controls.block_diag_passes_foil")?,
    )?;
    expect_eq_rat(
        "same_sign_chi2_exact",
        &joint_same.chi2,
        &doc.req_rat("controls.same_sign_chi2_exact")?,
    )?;
    expect_eq_str(
        "same_sign_chi2_3dp",
        &joint_same.chi2.round_half_even_decimal(3),
        doc.req_str("controls.same_sign_chi2_3dp")?,
    )?;
    expect_eq_str(
        "same_sign_p_4dp",
        &joint_same.p_value.format_decimal(4),
        doc.req_str("controls.same_sign_p_4dp")?,
    )?;
    expect_eq_bool(
        "same_sign_passes_foil",
        !joint_same.rejects_at_alpha,
        doc.req_bool("controls.same_sign_passes_foil")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("rho_exact".into(), rho.to_canonical_string());
    cv.insert(
        "joint_opp_chi2_exact".into(),
        joint_opp.chi2.to_canonical_string(),
    );
    cv.insert(
        "joint_opp_p_4dp".into(),
        joint_opp.p_value.format_decimal(4),
    );
    cv.insert(
        "block_diag_chi2_exact".into(),
        block_diag.chi2.to_canonical_string(),
    );
    cv.insert(
        "same_sign_chi2_exact".into(),
        joint_same.chi2.to_canonical_string(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_unsupported_posting_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let residual = doc.req_rat("inputs.residual_dry_st")?;
    let basis_str = doc.req_str("inputs.intent_basis")?;
    let basis = if basis_str == "None" {
        None
    } else {
        Some(SurveyPostingBasis::SupportedCorrection(
            basis_str.to_string(),
        ))
    };
    let datum = doc.req_str("inputs.survey_datum")?;
    let base_datum = doc.req_str("inputs.base_surface_datum")?;
    let bad_datum = doc.req_str("inputs.mismatched_survey_datum")?;
    let alpha = BigRat::new(1, 100)?;

    let err = match evaluate_survey_posting_gate(
        datum,
        base_datum,
        basis.as_ref(),
        &BigRat::zero(),
        &residual,
        &residual,
        None,
        &alpha,
    ) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "unsupported residual posting must refuse",
            ));
        }
    };

    let dummy_basis =
        SurveyPostingBasis::ControllerApprovedEstimateRevision("pol:test".to_string());
    let datum_err = match evaluate_survey_posting_gate(
        bad_datum,
        base_datum,
        Some(&dummy_basis),
        &BigRat::zero(),
        &residual,
        &residual,
        None,
        &alpha,
    ) {
        Err(e) => e,
        Ok(_) => return Err(TallyRefusal::proof_failed("mismatched datum must refuse")),
    };

    expect_eq_str(
        "refusal_code",
        &err.code,
        doc.req_str("expected.refusal_code")?,
    )?;
    expect_eq_u64(
        "refusal_exit",
        u64::from(err.exit_code),
        doc.req_u64("expected.refusal_exit")?,
    )?;
    expect_eq_str(
        "datum_mismatch_refusal_code",
        &datum_err.code,
        doc.req_str("expected.datum_mismatch_refusal_code")?,
    )?;
    expect_eq_u64(
        "datum_mismatch_refusal_exit",
        u64::from(datum_err.exit_code),
        doc.req_u64("expected.datum_mismatch_refusal_exit")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("refusal_code".into(), err.code.clone());
    cv.insert("refusal_exit".into(), err.exit_code.to_string());
    cv.insert("datum_mismatch_refusal_code".into(), datum_err.code);
    cv.insert("posted".into(), "false".into());
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: Some(err.code),
        exit_code: err.exit_code,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_single_reservation_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
    let init_free = doc.req_u128("inputs.initial_free_dry_st")? * scale;
    let init_water = doc.req_u128("inputs.initial_water_st")? * scale;
    let effect_key = doc.req_str("inputs.effect_key")?;
    let expected_head = doc.req_str("inputs.expected_head")?;
    let reserve_q = doc.req_u128("inputs.reserve_dry_st")? * scale;
    let trn_key = doc.req_str("inputs.transition_key")?;
    let fulfil_q = doc.req_u128("inputs.fulfil_dry_st")? * scale;
    let fulfil_w = doc.req_u128("inputs.fulfil_water_st")? * scale;

    let mut ledger = ReservationLedger::new(init_free, init_water);
    ledger.reserve(effect_key, expected_head, reserve_q)?;
    let free_after_res = ledger.free_dry_quanta / scale;
    let res_after_res = ledger.outstanding_for(effect_key) / scale;

    let (r1, was_retry1) = ledger.fulfil(
        effect_key,
        trn_key,
        fulfil_q,
        fulfil_w,
        MeasuredOrAbsent::Measured(fulfil_q + fulfil_w),
        MovementBookingKind::ExternalSale,
    )?;
    if was_retry1 {
        return Err(TallyRefusal::proof_failed("first fulfil cannot be a retry"));
    }
    let free_after_fulfil = ledger.free_dry_quanta / scale;
    let res_after_fulfil = ledger.outstanding_for(effect_key) / scale;
    let debits_before_retry = ledger.stock_debit_count;

    // Lost acknowledgement -> exact retry
    let (r2, was_retry2) = ledger.fulfil(
        effect_key,
        trn_key,
        fulfil_q,
        fulfil_w,
        MeasuredOrAbsent::Measured(fulfil_q + fulfil_w),
        MovementBookingKind::ExternalSale,
    )?;
    if r1 != r2 {
        return Err(TallyRefusal::proof_failed(
            "retry did not return identical committed receipt",
        ));
    }
    let extra_on_retry = ledger.stock_debit_count - debits_before_retry;

    let debits_before_settle = ledger.stock_debit_count;
    let _settled = ledger.settle(effect_key)?;
    let extra_on_settle = ledger.stock_debit_count - debits_before_settle;

    expect_eq_u64(
        "free_after_reserve",
        free_after_res as u64,
        doc.req_u64("expected.free_after_reserve")?,
    )?;
    expect_eq_u64(
        "reserved_after_reserve",
        res_after_res as u64,
        doc.req_u64("expected.reserved_after_reserve")?,
    )?;
    expect_eq_u64(
        "free_after_fulfil",
        free_after_fulfil as u64,
        doc.req_u64("expected.free_after_fulfil")?,
    )?;
    expect_eq_u64(
        "reserved_after_fulfil",
        res_after_fulfil as u64,
        doc.req_u64("expected.reserved_after_fulfil")?,
    )?;
    expect_eq_u64(
        "durable_custody_events",
        ledger.durable_events.len() as u64,
        doc.req_u64("expected.durable_custody_events")?,
    )?;
    expect_eq_bool(
        "retry_returned_committed_receipt",
        was_retry2,
        doc.req_bool("expected.retry_returned_committed_receipt")?,
    )?;
    expect_eq_u64(
        "extra_debits_on_retry",
        extra_on_retry,
        doc.req_u64("expected.extra_debits_on_retry")?,
    )?;
    expect_eq_u64(
        "extra_debits_on_settle",
        extra_on_settle,
        doc.req_u64("expected.extra_debits_on_settle")?,
    )?;
    expect_eq_u64(
        "free_remaining_after_settle",
        (ledger.free_dry_quanta / scale) as u64,
        doc.req_u64("expected.free_remaining_after_settle")?,
    )?;
    expect_eq_u64(
        "destination_received_dry_st",
        (ledger.destination_dry_quanta / scale) as u64,
        doc.req_u64("expected.destination_received_dry_st")?,
    )?;
    expect_eq_u64(
        "destination_received_water_st",
        (ledger.destination_water_quanta / scale) as u64,
        doc.req_u64("expected.destination_received_water_st")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "free_remaining_after_settle".into(),
        (ledger.free_dry_quanta / scale).to_string(),
    );
    cv.insert(
        "durable_custody_events".into(),
        ledger.durable_events.len().to_string(),
    );
    cv.insert("extra_debits_on_retry".into(), extra_on_retry.to_string());
    cv.insert("extra_debits_on_settle".into(), extra_on_settle.to_string());
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_split_partials_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
    let init_free = doc.req_u128("inputs.initial_free_dry_st")? * scale;
    let init_water = doc.req_u128("inputs.initial_water_st")? * scale;
    let effect_key = doc.req_str("inputs.effect_key")?;
    let expected_head = doc.req_str("inputs.expected_head")?;
    let reserve_q = doc.req_u128("inputs.reserve_dry_st")? * scale;
    let p1_key = doc.req_str("inputs.partial1_transition_key")?;
    let p1_q = doc.req_u128("inputs.partial1_dry_st")? * scale;
    let p1_w = doc.req_u128("inputs.partial1_water_st")? * scale;
    let p2_key = doc.req_str("inputs.partial2_transition_key")?;
    let p2_q = doc.req_u128("inputs.partial2_dry_st")? * scale;
    let p2_w = doc.req_u128("inputs.partial2_water_st")? * scale;

    let mut ledger = ReservationLedger::new(init_free, init_water);
    ledger.reserve(effect_key, expected_head, reserve_q)?;
    ledger.fulfil(
        effect_key,
        p1_key,
        p1_q,
        p1_w,
        MeasuredOrAbsent::Measured(p1_q + p1_w),
        MovementBookingKind::ExternalSale,
    )?;
    let out_after_p1 = ledger.outstanding_for(effect_key) / scale;

    let (r2, _) = ledger.fulfil(
        effect_key,
        p2_key,
        p2_q,
        p2_w,
        MeasuredOrAbsent::Measured(p2_q + p2_w),
        MovementBookingKind::ExternalSale,
    )?;
    let out_after_p2 = ledger.outstanding_for(effect_key) / scale;

    let debits_before_retry = ledger.stock_debit_count;
    let (r2_retry, was_retry) = ledger.fulfil(
        effect_key,
        p2_key,
        p2_q,
        p2_w,
        MeasuredOrAbsent::Measured(p2_q + p2_w),
        MovementBookingKind::ExternalSale,
    )?;
    if r2 != r2_retry {
        return Err(TallyRefusal::proof_failed(
            "partial 2 retry receipt mismatch",
        ));
    }
    let extra_on_retry = ledger.stock_debit_count - debits_before_retry;

    let debits_before_settle = ledger.stock_debit_count;
    let _ = ledger.settle(effect_key)?;
    let extra_on_settle = ledger.stock_debit_count - debits_before_settle;

    expect_eq_u64(
        "outstanding_after_partial1",
        out_after_p1 as u64,
        doc.req_u64("expected.outstanding_after_partial1")?,
    )?;
    expect_eq_u64(
        "outstanding_after_partial2",
        out_after_p2 as u64,
        doc.req_u64("expected.outstanding_after_partial2")?,
    )?;
    expect_eq_u64(
        "durable_custody_events",
        ledger.durable_events.len() as u64,
        doc.req_u64("expected.durable_custody_events")?,
    )?;
    expect_eq_bool(
        "retry_second_returned_committed_receipt",
        was_retry,
        doc.req_bool("expected.retry_second_returned_committed_receipt")?,
    )?;
    expect_eq_u64(
        "extra_debits_on_retry",
        extra_on_retry,
        doc.req_u64("expected.extra_debits_on_retry")?,
    )?;
    expect_eq_u64(
        "extra_debits_on_settle",
        extra_on_settle,
        doc.req_u64("expected.extra_debits_on_settle")?,
    )?;
    expect_eq_u64(
        "free_remaining_after_settle",
        (ledger.free_dry_quanta / scale) as u64,
        doc.req_u64("expected.free_remaining_after_settle")?,
    )?;
    expect_eq_u64(
        "destination_received_dry_st",
        (ledger.destination_dry_quanta / scale) as u64,
        doc.req_u64("expected.destination_received_dry_st")?,
    )?;
    expect_eq_u64(
        "destination_received_water_st",
        (ledger.destination_water_quanta / scale) as u64,
        doc.req_u64("expected.destination_received_water_st")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "outstanding_after_partial1".into(),
        out_after_p1.to_string(),
    );
    cv.insert(
        "outstanding_after_partial2".into(),
        out_after_p2.to_string(),
    );
    cv.insert(
        "durable_custody_events".into(),
        ledger.durable_events.len().to_string(),
    );
    cv.insert(
        "free_remaining_after_settle".into(),
        (ledger.free_dry_quanta / scale).to_string(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_conflicts_and_absence_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
    let init_free = doc.req_u128("inputs.initial_free_dry_st")? * scale;
    let first_eff = doc.req_str("inputs.first_effect_key")?;
    let second_eff = doc.req_str("inputs.second_effect_key")?;
    let init_head = doc.req_str("inputs.initial_head")?;
    let stale_head = doc.req_str("inputs.stale_head")?;
    let reserve_q = doc.req_u128("inputs.reserve_dry_st")? * scale;
    let trn_key = doc.req_str("inputs.transition_key")?;
    let committed_q = doc.req_u128("inputs.committed_fulfil_dry_st")? * scale;
    let mutated_q = doc.req_u128("inputs.mutated_fulfil_dry_st")? * scale;
    let int_eff = doc.req_str("inputs.unweighed_internal_effect_key")?;
    let int_trn = doc.req_str("inputs.unweighed_internal_transition_key")?;
    let int_q = doc.req_u128("inputs.unweighed_internal_dry_st")? * scale;

    let mut ledger = ReservationLedger::new(init_free, 10 * scale);
    ledger.reserve(first_eff, init_head, reserve_q)?;

    // 1. Stale second reservation -> FQUARRY-REF-302 (exit 6)
    let stale_err = match ledger.reserve(second_eff, stale_head, 10 * scale) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "stale second reservation must conflict",
            ));
        }
    };

    // 2. Committed fulfilment then changed-payload reuse -> FQUARRY-REF-306 (exit 6)
    ledger.fulfil(
        first_eff,
        trn_key,
        committed_q,
        0,
        MeasuredOrAbsent::Measured(committed_q),
        MovementBookingKind::ExternalSale,
    )?;
    let payload_err = match ledger.fulfil(
        first_eff,
        trn_key,
        mutated_q,
        0,
        MeasuredOrAbsent::Measured(mutated_q),
        MovementBookingKind::ExternalSale,
    ) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "changed payload on committed transition must conflict",
            ));
        }
    };

    // 3. Unweighed internal leg preserves typed AbsenceClass::A1, books InternalTransfer, refuses scale action
    let cur_head = ledger.head_revision.clone();
    ledger.reserve(int_eff, &cur_head, int_q)?;
    let (int_receipt, _) = ledger.fulfil(
        int_eff,
        int_trn,
        int_q,
        0,
        MeasuredOrAbsent::Absent(AbsenceClass::A1),
        MovementBookingKind::InternalTransfer,
    )?;
    let absence_preserved = matches!(
        int_receipt.as_weighed_wet,
        MeasuredOrAbsent::Absent(AbsenceClass::A1)
    );
    let booked_internal = int_receipt.booking_kind == MovementBookingKind::InternalTransfer;
    let booked_external = int_receipt.booking_kind == MovementBookingKind::ExternalSale;
    let scale_action_err = match ReservationLedger::require_scale_weight_for_action(&int_receipt) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "scale-based action on absent reading must refuse",
            ));
        }
    };

    // 4. Categorical pre-audit guard (internal unweighed booked as external sale / circular meter) -> REF-850
    let preaudit_err =
        match run_categorical_preaudit(&[CategoricalAuditDefect::WrongSkuOrInternalAsExternalSale])
        {
            Err(e) => e,
            Ok(()) => {
                return Err(TallyRefusal::proof_failed(
                    "categorical pre-audit defect must refuse",
                ));
            }
        };

    expect_eq_str(
        "stale_reservation_refusal_code",
        &stale_err.code,
        doc.req_str("expected.stale_reservation_refusal_code")?,
    )?;
    expect_eq_u64(
        "stale_reservation_refusal_exit",
        u64::from(stale_err.exit_code),
        doc.req_u64("expected.stale_reservation_refusal_exit")?,
    )?;
    expect_eq_str(
        "changed_payload_refusal_code",
        &payload_err.code,
        doc.req_str("expected.changed_payload_refusal_code")?,
    )?;
    expect_eq_u64(
        "changed_payload_refusal_exit",
        u64::from(payload_err.exit_code),
        doc.req_u64("expected.changed_payload_refusal_exit")?,
    )?;
    expect_eq_bool(
        "unweighed_preserves_absence",
        absence_preserved,
        doc.req_bool("expected.unweighed_preserves_absence")?,
    )?;
    expect_eq_str(
        "unweighed_absence_class",
        AbsenceClass::A1.as_str(),
        doc.req_str("expected.unweighed_absence_class")?,
    )?;
    expect_eq_bool(
        "unweighed_booked_as_internal",
        booked_internal,
        doc.req_bool("expected.unweighed_booked_as_internal")?,
    )?;
    expect_eq_bool(
        "unweighed_booked_as_external_sale",
        booked_external,
        doc.req_bool("expected.unweighed_booked_as_external_sale")?,
    )?;
    expect_eq_str(
        "scale_action_on_absent_refusal_code",
        &scale_action_err.code,
        doc.req_str("expected.scale_action_on_absent_refusal_code")?,
    )?;
    expect_eq_u64(
        "scale_action_on_absent_refusal_exit",
        u64::from(scale_action_err.exit_code),
        doc.req_u64("expected.scale_action_on_absent_refusal_exit")?,
    )?;
    expect_eq_str(
        "categorical_preaudit_refusal_code",
        &preaudit_err.code,
        doc.req_str("expected.categorical_preaudit_refusal_code")?,
    )?;
    expect_eq_u64(
        "categorical_preaudit_refusal_exit",
        u64::from(preaudit_err.exit_code),
        doc.req_u64("expected.categorical_preaudit_refusal_exit")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("stale_reservation_refusal_code".into(), stale_err.code);
    cv.insert("changed_payload_refusal_code".into(), payload_err.code);
    cv.insert(
        "scale_action_on_absent_refusal_code".into(),
        scale_action_err.code,
    );
    cv.insert(
        "categorical_preaudit_refusal_code".into(),
        preaudit_err.code,
    );
    cv.insert(
        "unweighed_absence_class".into(),
        AbsenceClass::A1.as_str().into(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_reclaim_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
    let buried_dry = doc.req_u128("inputs.buried_dry_st")?;
    let buried_water = doc.req_u128("inputs.buried_water_st")?;
    let block_dry = doc.req_u128("inputs.blocking_dry_st")?;
    let block_water = doc.req_u128("inputs.blocking_water_st")?;
    let rate = doc.req_u64("inputs.loader_rate_dry_st_per_h")?;
    let h1 = doc.req_u64("inputs.short_horizon_hours")?;
    let h3 = doc.req_u64("inputs.full_horizon_hours")?;
    let dest = doc.req_str("inputs.rehandle_destination")?.to_string();
    let epoch = doc.req_u64("inputs.admitted_hold_epoch")?;
    let bad_epoch = doc.req_u64("inputs.mutated_hold_epoch")?;

    let base_view = ReclaimableInventoryView {
        buried_parcel_id: doc.req_str("inputs.buried_parcel_id")?.to_string(),
        buried_mass: CustodyMass::single_dry(
            "milli_short_ton_v1",
            "qualified",
            buried_dry * scale,
            buried_water * scale,
        ),
        view_hold_epoch: epoch,
        current_hold_epoch: epoch,
        expected_destination: dest.clone(),
        rehandle: RehandleWitness {
            blocking_parcel_id: doc.req_str("inputs.blocking_parcel_id")?.to_string(),
            destination: Some(dest),
            loader_rate_dry_st_per_h: rate,
            blocking_mass: CustodyMass::single_dry(
                "milli_short_ton_v1",
                "overburden",
                block_dry * scale,
                block_water * scale,
            ),
        },
        segregation: SegregationAssumption::Segregated,
        quantum_scale_per_st: scale,
    };

    let plan_1h = evaluate_reclaim_schedule(&base_view, h1)?;
    let plan_3h = evaluate_reclaim_schedule(&base_view, h3)?;

    let mut mut_dest = base_view.clone();
    mut_dest.rehandle.destination = None;
    let dest_err = match evaluate_reclaim_schedule(&mut_dest, h3) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "removed rehandle destination must refuse",
            ));
        }
    };

    let mut mut_epoch = base_view.clone();
    mut_epoch.current_hold_epoch = bad_epoch;
    let epoch_err = match evaluate_reclaim_schedule(&mut_epoch, h3) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed("changed hold epoch must refuse"));
        }
    };

    let mut mut_seg = base_view.clone();
    mut_seg.segregation = SegregationAssumption::Commingled;
    let seg_res = evaluate_reclaim_schedule(&mut_seg, h3)?;

    expect_eq_u64(
        "horizon_1h_cleared_dry_st",
        plan_1h.cleared_dry_st,
        doc.req_u64("expected.horizon_1h_cleared_dry_st")?,
    )?;
    expect_eq_u64(
        "horizon_1h_cleared_water_st",
        plan_1h.cleared_water_st,
        doc.req_u64("expected.horizon_1h_cleared_water_st")?,
    )?;
    expect_eq_u64(
        "horizon_1h_buried_delivered_dry_st",
        plan_1h.reclaimed_buried_dry_st,
        doc.req_u64("expected.horizon_1h_buried_delivered_dry_st")?,
    )?;
    expect_eq_u64(
        "horizon_1h_buried_delivered_water_st",
        plan_1h.reclaimed_buried_water_st,
        doc.req_u64("expected.horizon_1h_buried_delivered_water_st")?,
    )?;
    expect_eq_u64(
        "horizon_3h_cleared_dry_st",
        plan_3h.cleared_dry_st,
        doc.req_u64("expected.horizon_3h_cleared_dry_st")?,
    )?;
    expect_eq_u64(
        "horizon_3h_cleared_water_st",
        plan_3h.cleared_water_st,
        doc.req_u64("expected.horizon_3h_cleared_water_st")?,
    )?;
    expect_eq_u64(
        "horizon_3h_reclaimed_buried_dry_st",
        plan_3h.reclaimed_buried_dry_st,
        doc.req_u64("expected.horizon_3h_reclaimed_buried_dry_st")?,
    )?;
    expect_eq_u64(
        "horizon_3h_reclaimed_buried_water_st",
        plan_3h.reclaimed_buried_water_st,
        doc.req_u64("expected.horizon_3h_reclaimed_buried_water_st")?,
    )?;
    expect_eq_u64(
        "total_conserved_dry_st",
        plan_3h.total_conserved_dry_st,
        doc.req_u64("expected.total_conserved_dry_st")?,
    )?;
    expect_eq_u64(
        "total_conserved_water_st",
        plan_3h.total_conserved_water_st,
        doc.req_u64("expected.total_conserved_water_st")?,
    )?;
    expect_eq_bool(
        "lineage_preserved_in_base",
        !plan_3h.lineage_changed,
        doc.req_bool("expected.lineage_preserved_in_base")?,
    )?;
    expect_eq_str(
        "mutated_destination_refusal_code",
        &dest_err.code,
        doc.req_str("expected.mutated_destination_refusal_code")?,
    )?;
    expect_eq_u64(
        "mutated_destination_refusal_exit",
        u64::from(dest_err.exit_code),
        doc.req_u64("expected.mutated_destination_refusal_exit")?,
    )?;
    expect_eq_str(
        "mutated_hold_epoch_refusal_code",
        &epoch_err.code,
        doc.req_str("expected.mutated_hold_epoch_refusal_code")?,
    )?;
    expect_eq_u64(
        "mutated_hold_epoch_refusal_exit",
        u64::from(epoch_err.exit_code),
        doc.req_u64("expected.mutated_hold_epoch_refusal_exit")?,
    )?;
    expect_eq_bool(
        "mutated_segregation_creates_new_lineage",
        seg_res.lineage_changed,
        doc.req_bool("expected.mutated_segregation_creates_new_lineage")?,
    )?;
    expect_eq_bool(
        "mutated_segregation_requires_lot_reevaluation",
        seg_res.requires_lot_reevaluation,
        doc.req_bool("expected.mutated_segregation_requires_lot_reevaluation")?,
    )?;
    expect_eq_bool(
        "mutated_segregation_released",
        seg_res.released,
        doc.req_bool("expected.mutated_segregation_released")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "horizon_1h_buried_delivered_dry_st".into(),
        plan_1h.reclaimed_buried_dry_st.to_string(),
    );
    cv.insert(
        "horizon_3h_reclaimed_buried_dry_st".into(),
        plan_3h.reclaimed_buried_dry_st.to_string(),
    );
    cv.insert(
        "total_conserved_dry_st".into(),
        plan_3h.total_conserved_dry_st.to_string(),
    );
    cv.insert(
        "total_conserved_water_st".into(),
        plan_3h.total_conserved_water_st.to_string(),
    );
    cv.insert("mutated_destination_refusal_code".into(), dest_err.code);
    cv.insert(
        "mutated_segregation_requires_lot_reevaluation".into(),
        seg_res.requires_lot_reevaluation.to_string(),
    );
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_estimate_vs_attribution_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let prior_mean = doc.req_rat("inputs.prior_mean")?;
    let prior_sd = doc.req_rat("inputs.prior_sd")?;
    let survey_mean = doc.req_rat("inputs.survey_mean")?;
    let survey_sd = doc.req_rat("inputs.survey_sd")?;
    let monitor_n = doc.req_u64("inputs.monitor_obs_count")?;
    let monitor_each = doc.req_rat("inputs.monitor_obs_each")?;
    let alpha_strs = doc.req_str_array("inputs.alpha_grid")?;
    let kat04_survey = doc.req_rat("inputs.kat04_survey_st")?;
    let kat04_book = doc.req_rat("inputs.kat04_book_st")?;
    let kat04_rate = doc.req_rat("inputs.kat04_unit_rate_usd_per_st")?;

    let comb = combine_independent_gaussians(&prior_mean, &prior_sd, &survey_mean, &survey_sd)?;

    // (a)-(c) & (e) Attribution, controller-approved estimate revision, alpha-invariance
    let policy_basis =
        SurveyPostingBasis::ControllerApprovedEstimateRevision("ctrl-policy:inv-est-v1".into());
    let mut intents = Vec::new();
    for a_str in alpha_strs {
        let a = BigRat::parse_canonical(a_str)?;
        let (intent, attr) = evaluate_survey_posting_gate(
            "NAVD88",
            "NAVD88",
            Some(&policy_basis),
            &prior_mean,
            &survey_mean,
            &comb.combined_mean,
            None,
            &a,
        )?;
        if attr != AttributionDisposition::Unresolved {
            return Err(TallyRefusal::proof_failed(
                "controller estimate revision must not attribute physical spill or theft",
            ));
        }
        intents.push(intent);
    }
    let alpha_invariant = intents.windows(2).all(|w| w[0] == w[1]);
    let base_intent = intents
        .first()
        .ok_or_else(|| TallyRefusal::proof_failed("alpha_grid must be non-empty"))?;

    // (c) Unexplained residual alone refuses posting with FQUARRY-REF-853 (exit 3)
    let unexp_err = match evaluate_survey_posting_gate(
        "NAVD88",
        "NAVD88",
        None,
        &prior_mean,
        &survey_mean,
        &comb.combined_mean,
        None,
        &BigRat::new(1, 100)?,
    ) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "unexplained residual posting must refuse",
            ));
        }
    };
    let attr_noise =
        evaluate_residual_attribution_only(&comb.difference_z, &BigRat::new(1, 100)?, None)?;
    let auto_bad = matches!(attr_noise, AttributionDisposition::Supported(_));

    // (d) Signed residual monitor: 10 * -20 = -200 unposted
    let mut monitor = SignedResidualMonitor::new();
    for _ in 0..monitor_n {
        monitor.record(monitor_each.clone());
    }
    let mon_sum = monitor.cumulative_signed_residual();

    // KAT-AGG-04 admitted positive supported correction
    let kat04_basis = SurveyPostingBasis::SupportedCorrection("ev:kat-agg-04:physical".into());
    let (kat04_intent, kat04_attr) = evaluate_survey_posting_gate(
        "NAVD88",
        "NAVD88",
        Some(&kat04_basis),
        &kat04_book,
        &kat04_survey,
        &kat04_survey,
        Some(&kat04_rate),
        &BigRat::new(1, 100)?,
    )?;
    let kat04_delta = kat04_survey.sub(&kat04_book);
    let kat04_val = kat04_delta.mul(&kat04_rate);
    let kat04_cents = kat04_intent
        .valuation_cents
        .ok_or_else(|| TallyRefusal::proof_failed("KAT-AGG-04 valuation cents missing"))?;

    expect_eq_rat(
        "combined_estimate_exact",
        &comb.combined_mean,
        &doc.req_rat("expected.combined_estimate_exact")?,
    )?;
    expect_eq_rat(
        "combined_variance_exact",
        &comb.combined_variance,
        &doc.req_rat("expected.combined_variance_exact")?,
    )?;
    expect_eq_str(
        "combined_sd_2dp",
        &comb.combined_sd.format_decimal(2),
        doc.req_str("expected.combined_sd_2dp")?,
    )?;
    expect_eq_rat(
        "difference_exact",
        &comb.difference,
        &doc.req_rat("expected.difference_exact")?,
    )?;
    expect_eq_str(
        "difference_z_3dp",
        &comb.difference_z.format_decimal(3),
        doc.req_str("expected.difference_z_3dp")?,
    )?;
    expect_eq_bool(
        "auto_spill_or_theft_or_plug",
        auto_bad,
        doc.req_bool("expected.auto_spill_or_theft_or_plug")?,
    )?;
    expect_eq_str(
        "controller_policy_selected_exact",
        &base_intent.selected_estimate_exact,
        doc.req_str("expected.controller_policy_selected_exact")?,
    )?;
    expect_eq_str(
        "controller_policy_physical_loss_debit_exact",
        &base_intent.physical_loss_debit_exact,
        doc.req_str("expected.controller_policy_physical_loss_debit_exact")?,
    )?;
    expect_eq_bool(
        "controller_policy_retains_inputs_and_prior",
        base_intent.retained_inputs.len() == 2
            && base_intent.prior_estimate_exact == prior_mean.to_canonical_string(),
        doc.req_bool("expected.controller_policy_retains_inputs_and_prior")?,
    )?;
    expect_eq_str(
        "unexplained_residual_refusal_code",
        &unexp_err.code,
        doc.req_str("expected.unexplained_residual_refusal_code")?,
    )?;
    expect_eq_u64(
        "unexplained_residual_refusal_exit",
        u64::from(unexp_err.exit_code),
        doc.req_u64("expected.unexplained_residual_refusal_exit")?,
    )?;
    expect_eq_rat(
        "monitor_accumulated_exact",
        &mon_sum,
        &doc.req_rat("expected.monitor_accumulated_exact")?,
    )?;
    expect_eq_bool(
        "monitor_posted",
        monitor.posted,
        doc.req_bool("expected.monitor_posted")?,
    )?;
    expect_eq_bool(
        "alpha_invariant_book_intent",
        alpha_invariant,
        doc.req_bool("expected.alpha_invariant_book_intent")?,
    )?;
    expect_eq_rat(
        "kat04_delta_exact",
        &kat04_delta,
        &doc.req_rat("expected.kat04_delta_exact")?,
    )?;
    expect_eq_rat(
        "kat04_value_exact",
        &kat04_val,
        &doc.req_rat("expected.kat04_value_exact")?,
    )?;
    expect_eq_i128(
        "kat04_value_cents",
        kat04_cents,
        doc.req_i128("expected.kat04_value_cents")?,
    )?;
    expect_eq_str(
        "kat04_value_2dp",
        &kat04_val.round_half_even_decimal(2),
        doc.req_str("expected.kat04_value_2dp")?,
    )?;
    expect_eq_bool(
        "kat04_admitted_supported_correction",
        kat04_intent.posted && matches!(kat04_attr, AttributionDisposition::Supported(_)),
        doc.req_bool("expected.kat04_admitted_supported_correction")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "combined_estimate_exact".into(),
        comb.combined_mean.to_canonical_string(),
    );
    cv.insert(
        "combined_variance_exact".into(),
        comb.combined_variance.to_canonical_string(),
    );
    cv.insert(
        "difference_z_3dp".into(),
        comb.difference_z.format_decimal(3),
    );
    cv.insert(
        "monitor_accumulated_exact".into(),
        mon_sum.to_canonical_string(),
    );
    cv.insert("kat04_value_exact".into(), kat04_val.to_canonical_string());
    cv.insert("kat04_value_cents".into(), kat04_cents.to_string());
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

fn eval_custody_quanta_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
) -> Result<TallyCaseReport, TallyRefusal> {
    let q_spec = doc.req_str("inputs.quantum_spec")?;
    let mk = |s57: u128, s8: u128, sand: u128, w: u128| {
        CustodyMass::new(
            q_spec,
            BTreeMap::from([
                ("stone_57".to_string(), s57),
                ("stone_8".to_string(), s8),
                ("sand".to_string(), sand),
            ]),
            w,
        )
    };
    let src = mk(
        doc.req_u128("inputs.src_stone_57")?,
        doc.req_u128("inputs.src_stone_8")?,
        doc.req_u128("inputs.src_sand")?,
        doc.req_u128("inputs.src_water")?,
    );
    let lot_a = mk(
        doc.req_u128("inputs.lot_a_stone_57")?,
        doc.req_u128("inputs.lot_a_stone_8")?,
        doc.req_u128("inputs.lot_a_sand")?,
        doc.req_u128("inputs.lot_a_water")?,
    );
    let lot_b = mk(
        doc.req_u128("inputs.lot_b_stone_57")?,
        doc.req_u128("inputs.lot_b_stone_8")?,
        doc.req_u128("inputs.lot_b_sand")?,
        doc.req_u128("inputs.lot_b_water")?,
    );
    let lot_c = mk(
        doc.req_u128("inputs.lot_c_stone_57")?,
        doc.req_u128("inputs.lot_c_stone_8")?,
        doc.req_u128("inputs.lot_c_sand")?,
        doc.req_u128("inputs.lot_c_water")?,
    );

    let fwd = CustodyMass::check_conservation(
        std::slice::from_ref(&src),
        &[lot_a.clone(), lot_b.clone(), lot_c.clone()],
    )?;
    let rev = CustodyMass::check_conservation(
        std::slice::from_ref(&src),
        &[lot_c.clone(), lot_b.clone(), lot_a.clone()],
    )?;
    // Replay idempotency via distinct transition keys in a BTreeMap
    let mut replay_map = BTreeMap::new();
    for (k, lot) in [("a", &lot_a), ("b", &lot_b), ("c", &lot_c), ("b", &lot_b)] {
        replay_map.entry(k).or_insert_with(|| lot.clone());
    }
    let replayed: Vec<CustodyMass> = replay_map.into_values().collect();
    let rep = CustodyMass::check_conservation(std::slice::from_ref(&src), &replayed)?;

    // Negative 1: manufactured mass
    let extra = doc.req_u128("inputs.manufactured_extra_stone_57")?;
    let mut bad_mfg = lot_a.clone();
    *bad_mfg
        .dry_by_component
        .get_mut("stone_57")
        .expect("stone_57") += extra;
    let mfg_err = match CustodyMass::check_conservation(
        std::slice::from_ref(&src),
        &[bad_mfg, lot_b.clone(), lot_c.clone()],
    ) {
        Err(e) => e,
        Ok(_) => return Err(TallyRefusal::proof_failed("manufactured mass must refuse")),
    };

    // Negative 2: negative stock
    let overdraw = mk(doc.req_u128("inputs.overdraw_stone_57")?, 0, 0, 0);
    let neg_err = match src.checked_sub(&overdraw) {
        Err(e) => e,
        Ok(_) => return Err(TallyRefusal::proof_failed("negative stock must refuse")),
    };

    // Negative 3: unclosed water balance
    let shortfall = doc.req_u128("inputs.unclosed_water_shortfall")?;
    let mut bad_water = lot_c.clone();
    bad_water.water = bad_water.water.saturating_sub(shortfall);
    let unclosed_err = match CustodyMass::check_conservation(
        std::slice::from_ref(&src),
        &[lot_a, lot_b, bad_water],
    ) {
        Err(e) => e,
        Ok(_) => {
            return Err(TallyRefusal::proof_failed(
                "unclosed water balance must refuse",
            ));
        }
    };

    expect_eq_u64(
        "total_dry_quanta",
        fwd.total_dry()? as u64,
        doc.req_u64("expected.total_dry_quanta")?,
    )?;
    expect_eq_u64(
        "total_water_quanta",
        fwd.water as u64,
        doc.req_u64("expected.total_water_quanta")?,
    )?;
    expect_eq_bool(
        "subdivision_conserved",
        fwd == src,
        doc.req_bool("expected.subdivision_conserved")?,
    )?;
    expect_eq_bool(
        "reorder_conserved",
        rev == src,
        doc.req_bool("expected.reorder_conserved")?,
    )?;
    expect_eq_bool(
        "replay_conserved",
        rep == src,
        doc.req_bool("expected.replay_conserved")?,
    )?;
    expect_eq_str(
        "manufactured_mass_refusal_code",
        &mfg_err.code,
        doc.req_str("expected.manufactured_mass_refusal_code")?,
    )?;
    expect_eq_u64(
        "manufactured_mass_refusal_exit",
        u64::from(mfg_err.exit_code),
        doc.req_u64("expected.manufactured_mass_refusal_exit")?,
    )?;
    expect_eq_str(
        "negative_stock_refusal_code",
        &neg_err.code,
        doc.req_str("expected.negative_stock_refusal_code")?,
    )?;
    expect_eq_u64(
        "negative_stock_refusal_exit",
        u64::from(neg_err.exit_code),
        doc.req_u64("expected.negative_stock_refusal_exit")?,
    )?;
    expect_eq_str(
        "unclosed_balance_refusal_code",
        &unclosed_err.code,
        doc.req_str("expected.unclosed_balance_refusal_code")?,
    )?;
    expect_eq_u64(
        "unclosed_balance_refusal_exit",
        u64::from(unclosed_err.exit_code),
        doc.req_u64("expected.unclosed_balance_refusal_exit")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert("total_dry_quanta".into(), fwd.total_dry()?.to_string());
    cv.insert("total_water_quanta".into(), fwd.water.to_string());
    cv.insert("manufactured_mass_refusal_code".into(), mfg_err.code);
    cv.insert("negative_stock_refusal_code".into(), neg_err.code);
    cv.insert("unclosed_balance_refusal_code".into(), unclosed_err.code);
    Ok(TallyCaseReport {
        gate_id: GATE_TALLY_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
        mc_replication: None,
    })
}

/// Load and evaluate a fixture file from `fixtures_dir/<step_id>.toml`.
pub fn run_case(fixtures_dir: &Path, step_id: &str) -> Result<TallyCaseReport, TallyRefusal> {
    let path = fixtures_dir.join(format!("{step_id}.toml"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        TallyRefusal::proof_failed(format!("failed to read fixture `{}`: {e}", path.display()))
    })?;
    evaluate_fixture_str(&raw)
}

/// Map a registered GATE-TALLY-01 control id to the fixture step that carries its inputs.
fn control_fixture_step(control_id: &str) -> Result<&'static str, TallyRefusal> {
    match control_id {
        "neg-tally-02-gross-error" => Ok("tally-02"),
        "neg-tally-03-rank-deficit" => Ok("tally-03"),
        "foil-tally-04-drop-moisture-cov" => Ok("tally-04"),
        "neg-tally-05-unconstrained-negative-i1"
        | "neg-tally-05-clip-to-zero-imbalance"
        | "neg-tally-05-unclosed-promotion" => Ok("tally-05"),
        "foil-tally-06-block-diagonal" | "foil-tally-06-same-sign" => Ok("tally-06"),
        "neg-tally-07-unsupported-residual" => Ok("tally-07"),
        "neg-tally-10-stale-reservation"
        | "neg-tally-10-changed-payload"
        | "neg-tally-10-absent-scale-action"
        | "neg-tally-10-categorical-preaudit" => Ok("tally-10"),
        "neg-tally-11-rehandle-destination-mutated"
        | "neg-tally-11-hold-epoch-mutated"
        | "neg-tally-11-segregation-mutated" => Ok("tally-11"),
        "neg-tally-12-unexplained-residual-post" => Ok("tally-12"),
        "neg-tally-13-manufactured-mass"
        | "neg-tally-13-negative-stock"
        | "neg-tally-13-unclosed-balance" => Ok("tally-13"),
        other => Err(TallyRefusal::proof_failed(format!(
            "unknown GATE-TALLY-01 control `{other}`"
        ))),
    }
}

/// Execute one named negative or foil control from an in-memory map of fixture step TOMLs.
///
/// Used both by [`run_control`] (filesystem) and directly by [`evaluate_gate_tally_01_outputs_from_map`]
/// / [`rerun_gate_tally_01_v1`] so the registered offline verifier entry point actually executes
/// every negative and foil control and fails if any control regresses (`passed_as_expected == false`).
pub fn run_control_from_map(
    fixtures: &BTreeMap<&str, &str>,
    control_id: &str,
) -> Result<TallyControlReport, TallyRefusal> {
    let load = |step: &str| -> Result<(ParsedToml, WireDigest), TallyRefusal> {
        let raw = fixtures.get(step).copied().ok_or_else(|| {
            TallyRefusal::proof_failed(format!(
                "missing fixture `{step}` required for control `{control_id}`"
            ))
        })?;
        let d = blake3_wire_digest(raw.as_bytes());
        Ok((ParsedToml::parse(raw)?, d))
    };

    let mut cv = BTreeMap::new();
    match control_id {
        "neg-tally-02-gross-error" => {
            let (doc, digest) = load("tally-02")?;
            let v_tot = doc
                .req_rat("inputs.production_sd")?
                .square()
                .add(&doc.req_rat("inputs.shipments_sd")?.square())
                .add(&doc.req_rat("inputs.pile_delta_sd")?.square());
            let chi2 = doc.req_rat("inputs.injected_bias")?.square().div(&v_tot)?;
            let p = chi2_df1_sf(&chi2)?;
            let alpha = Fp::from_bigrat(&doc.req_rat("inputs.alpha")?);
            let (obs_code, exit_code) = if p < alpha {
                let err = TallyRefusal::gross_error_or_boundary("injected gross error rejected");
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert("chi2_exact".into(), chi2.to_canonical_string());
            cv.insert("p_value_6dp".into(), p.format_decimal(6));
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-02".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_852.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_852)
                    && exit_code == FQUARRY_REF_852_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-03-rank-deficit" => {
            let (doc, digest) = load("tally-03")?;
            let months = doc.req_i128("inputs.months")?;
            let scale = doc.req_i128("inputs.row_scale")?;
            let rows: Vec<(i128, i128)> = (1..=months).map(|m| (scale * m, -scale * m)).collect();
            let res = jacobian_rank_2col_by_minors(&rows);
            let (obs_code, exit_code) = match res.refusal {
                Some(err) => (Some(err.code), err.exit_code),
                None => (None, 0),
            };
            cv.insert("rank".into(), res.rank.to_string());
            cv.insert(
                "nonzero_2x2_minors".into(),
                res.nonzero_2x2_minors.to_string(),
            );
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-03".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_851.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_851)
                    && exit_code == FQUARRY_REF_851_EXIT,
                computed_values: cv,
            })
        }
        "foil-tally-04-drop-moisture-cov" => {
            let (doc, digest) = load("tally-04")?;
            let foil = propagate_wet_to_dry_variance(
                &doc.req_rat("inputs.shipments_wet_st")?,
                &doc.req_rat("inputs.shipments_dry_st")?,
                &doc.req_rat("inputs.scale_rel_sd")?,
                &BigRat::zero(),
            )?;
            let expected_var = doc.req_rat("expected.var_s_dry_exact")?;
            let rejected = foil.total_var_s_dry != expected_var;
            let (obs_code, exit_code) = if rejected {
                let err = TallyRefusal::proof_failed(
                    "moisture-dropping pre-converted dry-mass WLS fails TALLY-04",
                );
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert(
                "foil_var_exact".into(),
                foil.total_var_s_dry.to_canonical_string(),
            );
            cv.insert(
                "expected_var_exact".into(),
                expected_var.to_canonical_string(),
            );
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-04".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_439.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: rejected
                    && obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && exit_code == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-05-unconstrained-negative-i1" => {
            let (doc, digest) = load("tally-05")?;
            let unc = solve_single_constraint_wls(
                &[
                    doc.req_rat("inputs.production_obs")?,
                    doc.req_rat("inputs.shipments_obs")?,
                    doc.req_rat("inputs.ending_i1_obs")?,
                ],
                &[
                    doc.req_rat("inputs.production_sd")?.square(),
                    doc.req_rat("inputs.shipments_sd")?.square(),
                    doc.req_rat("inputs.ending_i1_sd")?.square(),
                ],
                &[BigRat::one(), BigRat::from_i128(-1), BigRat::from_i128(-1)],
                &doc.req_rat("inputs.opening_i0")?.neg(),
                &doc.req_rat("inputs.alpha")?,
            )?;
            let (obs_code, exit_code) = if unc.fitted[2].is_negative() {
                let err = TallyRefusal::gross_error_or_boundary("unconstrained I_1_hat < 0");
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert("i1_unc_exact".into(), unc.fitted[2].to_canonical_string());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-05".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_852.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_852)
                    && exit_code == FQUARRY_REF_852_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-05-clip-to-zero-imbalance" => {
            let (doc, digest) = load("tally-05")?;
            let i0 = doc.req_rat("inputs.opening_i0")?;
            let unc = solve_single_constraint_wls(
                &[
                    doc.req_rat("inputs.production_obs")?,
                    doc.req_rat("inputs.shipments_obs")?,
                    doc.req_rat("inputs.ending_i1_obs")?,
                ],
                &[
                    doc.req_rat("inputs.production_sd")?.square(),
                    doc.req_rat("inputs.shipments_sd")?.square(),
                    doc.req_rat("inputs.ending_i1_sd")?.square(),
                ],
                &[BigRat::one(), BigRat::from_i128(-1), BigRat::from_i128(-1)],
                &i0.neg(),
                &doc.req_rat("inputs.alpha")?,
            )?;
            let bal = i0.add(&unc.fitted[0]).sub(&unc.fitted[1]);
            let (obs_code, exit_code) = if !bal.is_zero() {
                let err = TallyRefusal::conservation_violation(
                    "clipped I_1 leaves unclosed latent balance",
                );
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert(
                "clipped_latent_balance_exact".into(),
                bal.to_canonical_string(),
            );
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-05".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_117.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_117)
                    && exit_code == FQUARRY_REF_117_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-05-unclosed-promotion" => {
            let (doc, digest) = load("tally-05")?;
            let unclosed = doc.req_i128("inputs.unclosed_promotion_residual_quanta")?;
            let acct = NumericalConservationAccount {
                residual: SignedCustodyMass {
                    quantum: "milli_short_ton_v1".into(),
                    dry_by_component: BTreeMap::from([("agg".into(), unclosed)]),
                    water: 0,
                },
            };
            let m = CustodyMass::single_dry("milli_short_ton_v1", "agg", 1000, 0);
            let (obs_code, exit_code) =
                match acct.promote_to_custody(std::slice::from_ref(&m), std::slice::from_ref(&m)) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                };
            cv.insert("residual_quanta".into(), unclosed.to_string());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-05".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_117.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_117)
                    && exit_code == FQUARRY_REF_117_EXIT,
                computed_values: cv,
            })
        }
        "foil-tally-06-block-diagonal" => {
            let (doc, digest) = load("tally-06")?;
            let s00 = doc
                .req_rat("inputs.indep_var")?
                .add(&doc.req_rat("inputs.shared_var")?);
            let bd = evaluate_2x2_joint_chi2(
                &s00,
                &BigRat::zero(),
                &s00,
                &doc.req_rat("inputs.opp_r0")?,
                &doc.req_rat("inputs.opp_r1")?,
                &doc.req_rat("inputs.alpha")?,
            )?;
            let (obs_code, exit_code) = if !bd.rejects_at_alpha {
                let err = TallyRefusal::proof_failed(
                    "block-diagonal foil spuriously passes; must not decide verdict",
                );
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert(
                "block_diag_chi2_exact".into(),
                bd.chi2.to_canonical_string(),
            );
            cv.insert("block_diag_p_4dp".into(), bd.p_value.format_decimal(4));
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-06".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_439.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: !bd.rejects_at_alpha
                    && obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && exit_code == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "foil-tally-06-same-sign" => {
            let (doc, digest) = load("tally-06")?;
            let shared = doc.req_rat("inputs.shared_var")?;
            let s00 = doc.req_rat("inputs.indep_var")?.add(&shared);
            let same = evaluate_2x2_joint_chi2(
                &s00,
                &shared,
                &s00,
                &doc.req_rat("inputs.same_r0")?,
                &doc.req_rat("inputs.same_r1")?,
                &doc.req_rat("inputs.alpha")?,
            )?;
            let (obs_code, exit_code) = if !same.rejects_at_alpha {
                let err =
                    TallyRefusal::proof_failed("same-sign foil passes; recorded as foil only");
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert(
                "same_sign_chi2_exact".into(),
                same.chi2.to_canonical_string(),
            );
            cv.insert("same_sign_p_4dp".into(), same.p_value.format_decimal(4));
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-06".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_439.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: !same.rejects_at_alpha
                    && obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && exit_code == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-07-unsupported-residual" => {
            let (doc, digest) = load("tally-07")?;
            let r = doc.req_rat("inputs.residual_dry_st")?;
            let (obs_code, exit_code) = match evaluate_survey_posting_gate(
                doc.req_str("inputs.survey_datum")?,
                doc.req_str("inputs.base_surface_datum")?,
                None,
                &BigRat::zero(),
                &r,
                &r,
                None,
                &BigRat::new(1, 100)?,
            ) {
                Err(err) => (Some(err.code), err.exit_code),
                Ok(_) => (None, 0),
            };
            cv.insert("residual_dry_st".into(), r.to_canonical_string());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-07".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_853.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_853)
                    && exit_code == FQUARRY_REF_853_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-10-stale-reservation" => {
            let (doc, digest) = load("tally-10")?;
            let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
            let mut ledger =
                ReservationLedger::new(doc.req_u128("inputs.initial_free_dry_st")? * scale, 0);
            ledger.reserve(
                doc.req_str("inputs.first_effect_key")?,
                doc.req_str("inputs.initial_head")?,
                doc.req_u128("inputs.reserve_dry_st")? * scale,
            )?;
            let (obs_code, exit_code) = match ledger.reserve(
                doc.req_str("inputs.second_effect_key")?,
                doc.req_str("inputs.stale_head")?,
                10 * scale,
            ) {
                Err(err) => (Some(err.code), err.exit_code),
                Ok(_) => (None, 0),
            };
            cv.insert("current_head".into(), ledger.head_revision);
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-10".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_302.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_302)
                    && exit_code == FQUARRY_REF_302_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-10-changed-payload" => {
            let (doc, digest) = load("tally-10")?;
            let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
            let mut ledger =
                ReservationLedger::new(doc.req_u128("inputs.initial_free_dry_st")? * scale, 0);
            let eff = doc.req_str("inputs.first_effect_key")?;
            let trn = doc.req_str("inputs.transition_key")?;
            let c_q = doc.req_u128("inputs.committed_fulfil_dry_st")? * scale;
            let m_q = doc.req_u128("inputs.mutated_fulfil_dry_st")? * scale;
            ledger.reserve(
                eff,
                doc.req_str("inputs.initial_head")?,
                doc.req_u128("inputs.reserve_dry_st")? * scale,
            )?;
            ledger.fulfil(
                eff,
                trn,
                c_q,
                0,
                MeasuredOrAbsent::Measured(c_q),
                MovementBookingKind::ExternalSale,
            )?;
            let (obs_code, exit_code) = match ledger.fulfil(
                eff,
                trn,
                m_q,
                0,
                MeasuredOrAbsent::Measured(m_q),
                MovementBookingKind::ExternalSale,
            ) {
                Err(err) => (Some(err.code), err.exit_code),
                Ok(_) => (None, 0),
            };
            cv.insert("transition_key".into(), trn.to_string());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-10".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_306.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_306)
                    && exit_code == FQUARRY_REF_306_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-10-absent-scale-action" => {
            let (doc, digest) = load("tally-10")?;
            let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
            let mut ledger =
                ReservationLedger::new(doc.req_u128("inputs.initial_free_dry_st")? * scale, 0);
            let eff = doc.req_str("inputs.unweighed_internal_effect_key")?;
            let trn = doc.req_str("inputs.unweighed_internal_transition_key")?;
            let q = doc.req_u128("inputs.unweighed_internal_dry_st")? * scale;
            ledger.reserve(eff, doc.req_str("inputs.initial_head")?, q)?;
            let (rec, _) = ledger.fulfil(
                eff,
                trn,
                q,
                0,
                MeasuredOrAbsent::Absent(AbsenceClass::A1),
                MovementBookingKind::InternalTransfer,
            )?;
            let (obs_code, exit_code) =
                match ReservationLedger::require_scale_weight_for_action(&rec) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                };
            cv.insert("absence_class".into(), AbsenceClass::A1.as_str().into());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-10".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_201.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_201)
                    && exit_code == FQUARRY_REF_201_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-10-categorical-preaudit" => {
            let (_doc, digest) = load("tally-10")?;
            let (obs_code, exit_code) =
                match run_categorical_preaudit(&[CategoricalAuditDefect::CircularSingleMeter]) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(()) => (None, 0),
                };
            cv.insert("defect".into(), "CircularSingleMeter".into());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-10".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_850.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_850)
                    && exit_code == FQUARRY_REF_850_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-11-rehandle-destination-mutated"
        | "neg-tally-11-hold-epoch-mutated"
        | "neg-tally-11-segregation-mutated" => {
            let (doc, digest) = load("tally-11")?;
            let scale = doc.req_u128("inputs.quantum_scale_per_st")?;
            let mut view = ReclaimableInventoryView {
                buried_parcel_id: doc.req_str("inputs.buried_parcel_id")?.into(),
                buried_mass: CustodyMass::single_dry(
                    "milli_short_ton_v1",
                    "qualified",
                    doc.req_u128("inputs.buried_dry_st")? * scale,
                    doc.req_u128("inputs.buried_water_st")? * scale,
                ),
                view_hold_epoch: doc.req_u64("inputs.admitted_hold_epoch")?,
                current_hold_epoch: doc.req_u64("inputs.admitted_hold_epoch")?,
                expected_destination: doc.req_str("inputs.rehandle_destination")?.into(),
                rehandle: RehandleWitness {
                    blocking_parcel_id: doc.req_str("inputs.blocking_parcel_id")?.into(),
                    destination: Some(doc.req_str("inputs.rehandle_destination")?.into()),
                    loader_rate_dry_st_per_h: doc.req_u64("inputs.loader_rate_dry_st_per_h")?,
                    blocking_mass: CustodyMass::single_dry(
                        "milli_short_ton_v1",
                        "overburden",
                        doc.req_u128("inputs.blocking_dry_st")? * scale,
                        doc.req_u128("inputs.blocking_water_st")? * scale,
                    ),
                },
                segregation: SegregationAssumption::Segregated,
                quantum_scale_per_st: scale,
            };
            let h3 = doc.req_u64("inputs.full_horizon_hours")?;
            if control_id == "neg-tally-11-rehandle-destination-mutated" {
                view.rehandle.destination = None;
                let (obs_code, exit_code) = match evaluate_reclaim_schedule(&view, h3) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                };
                cv.insert("mutation".into(), "destination_removed".into());
                Ok(TallyControlReport {
                    gate_id: GATE_TALLY_01_ID.into(),
                    control_id: control_id.into(),
                    case_id: "TALLY-11".into(),
                    synthetic: true,
                    fixture_digest: digest,
                    expected_refusal_code: Some(FQUARRY_REF_854.into()),
                    observed_refusal_code: obs_code.clone(),
                    exit_code,
                    passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_854)
                        && exit_code == FQUARRY_REF_854_EXIT,
                    computed_values: cv,
                })
            } else if control_id == "neg-tally-11-hold-epoch-mutated" {
                view.current_hold_epoch = doc.req_u64("inputs.mutated_hold_epoch")?;
                let (obs_code, exit_code) = match evaluate_reclaim_schedule(&view, h3) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                };
                cv.insert("mutation".into(), "hold_epoch_changed".into());
                Ok(TallyControlReport {
                    gate_id: GATE_TALLY_01_ID.into(),
                    control_id: control_id.into(),
                    case_id: "TALLY-11".into(),
                    synthetic: true,
                    fixture_digest: digest,
                    expected_refusal_code: Some(FQUARRY_REF_854.into()),
                    observed_refusal_code: obs_code.clone(),
                    exit_code,
                    passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_854)
                        && exit_code == FQUARRY_REF_854_EXIT,
                    computed_values: cv,
                })
            } else {
                view.segregation = SegregationAssumption::Commingled;
                let res = evaluate_reclaim_schedule(&view, h3)?;
                cv.insert("lineage_changed".into(), res.lineage_changed.to_string());
                cv.insert(
                    "requires_lot_reevaluation".into(),
                    res.requires_lot_reevaluation.to_string(),
                );
                cv.insert("released".into(), res.released.to_string());
                Ok(TallyControlReport {
                    gate_id: GATE_TALLY_01_ID.into(),
                    control_id: control_id.into(),
                    case_id: "TALLY-11".into(),
                    synthetic: true,
                    fixture_digest: digest,
                    expected_refusal_code: None,
                    observed_refusal_code: None,
                    exit_code: 0,
                    passed_as_expected: res.lineage_changed
                        && res.requires_lot_reevaluation
                        && !res.released,
                    computed_values: cv,
                })
            }
        }
        "neg-tally-12-unexplained-residual-post" => {
            let (doc, digest) = load("tally-12")?;
            let prior_mean = doc.req_rat("inputs.prior_mean")?;
            let survey_mean = doc.req_rat("inputs.survey_mean")?;
            let combined = doc.req_rat("expected.combined_estimate_exact")?;
            let (obs_code, exit_code) = match evaluate_survey_posting_gate(
                "NAVD88",
                "NAVD88",
                None,
                &prior_mean,
                &survey_mean,
                &combined,
                None,
                &BigRat::new(1, 100)?,
            ) {
                Err(err) => (Some(err.code), err.exit_code),
                Ok(_) => (None, 0),
            };
            cv.insert(
                "difference_exact".into(),
                survey_mean.sub(&prior_mean).to_canonical_string(),
            );
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-12".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_853.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_853)
                    && exit_code == FQUARRY_REF_853_EXIT,
                computed_values: cv,
            })
        }
        "neg-tally-13-manufactured-mass"
        | "neg-tally-13-negative-stock"
        | "neg-tally-13-unclosed-balance" => {
            let (doc, digest) = load("tally-13")?;
            let q_spec = doc.req_str("inputs.quantum_spec")?;
            let src = CustodyMass::new(
                q_spec,
                BTreeMap::from([
                    ("stone_57".into(), doc.req_u128("inputs.src_stone_57")?),
                    ("stone_8".into(), doc.req_u128("inputs.src_stone_8")?),
                    ("sand".into(), doc.req_u128("inputs.src_sand")?),
                ]),
                doc.req_u128("inputs.src_water")?,
            );
            let (obs_code, exit_code) = if control_id == "neg-tally-13-manufactured-mass" {
                let mut dst = src.clone();
                let extra = doc.req_u128("inputs.manufactured_extra_stone_57")?;
                let slot = dst
                    .dry_by_component
                    .get_mut("stone_57")
                    .ok_or_else(|| TallyRefusal::proof_failed("missing stone_57 component"))?;
                *slot = slot.checked_add(extra).ok_or_else(|| {
                    TallyRefusal::proof_failed("manufactured_extra_stone_57 overflowed u128")
                })?;
                match CustodyMass::check_conservation(&[src], &[dst]) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                }
            } else if control_id == "neg-tally-13-negative-stock" {
                let debit = CustodyMass::single_dry(
                    q_spec,
                    "stone_57",
                    doc.req_u128("inputs.overdraw_stone_57")?,
                    0,
                );
                match src.checked_sub(&debit) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                }
            } else {
                let mut dst = src.clone();
                let shortfall = doc.req_u128("inputs.unclosed_water_shortfall")?;
                dst.water = dst.water.checked_sub(shortfall).ok_or_else(|| {
                    TallyRefusal::proof_failed("unclosed_water_shortfall exceeds src_water")
                })?;
                match CustodyMass::check_conservation(&[src], &[dst]) {
                    Err(err) => (Some(err.code), err.exit_code),
                    Ok(_) => (None, 0),
                }
            };
            cv.insert("control".into(), control_id.into());
            Ok(TallyControlReport {
                gate_id: GATE_TALLY_01_ID.into(),
                control_id: control_id.into(),
                case_id: "TALLY-13".into(),
                synthetic: true,
                fixture_digest: digest,
                expected_refusal_code: Some(FQUARRY_REF_117.into()),
                observed_refusal_code: obs_code.clone(),
                exit_code,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_117)
                    && exit_code == FQUARRY_REF_117_EXIT,
                computed_values: cv,
            })
        }
        other => Err(TallyRefusal::proof_failed(format!(
            "unknown GATE-TALLY-01 control `{other}`"
        ))),
    }
}

/// Execute one named negative or foil control independently from the fixtures directory.
pub fn run_control(
    fixtures_dir: &Path,
    control_id: &str,
) -> Result<TallyControlReport, TallyRefusal> {
    let step = control_fixture_step(control_id)?;
    let path = fixtures_dir.join(format!("{step}.toml"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        TallyRefusal::proof_failed(format!("failed to read `{}`: {e}", path.display()))
    })?;
    let mut map = BTreeMap::new();
    map.insert(step, raw.as_str());
    run_control_from_map(&map, control_id)
}

// ============================================================================
// BD-013 Stage Registration & Registered Entry Point (`BuiltinGateTally01V1`)
// ============================================================================

/// Pinned offline inputs for `RegisteredEntryPoint::BuiltinGateTally01V1`.
pub fn gate_tally_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_TALLY_01_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: (*step_id).to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Canonical digest of the registered GATE-TALLY-01 M0 mutated & negative controls list
/// (used for `OperatingCharacteristic::Deterministic::mutated_controls`).
pub fn gate_tally_01_mutated_controls_digest() -> WireDigest {
    let payload = to_jcs_bytes(&GATE_TALLY_01_CONTROLS, VERIFY_BUDGET)
        .expect("control roster serializes cleanly");
    blake3_wire_digest(&payload)
}

/// Execute all 20 registered negative and foil controls from `fixture_map` and return one
/// deterministic canonical `OutputDigest` per executed `TallyControlReport`.
///
/// Fails closed if any control fails to execute or returns `passed_as_expected == false`.
pub fn evaluate_gate_tally_01_controls_from_map(
    fixture_map: &BTreeMap<&str, &str>,
) -> Result<Vec<OutputDigest>, TallyRefusal> {
    let mut outputs = Vec::with_capacity(GATE_TALLY_01_CONTROLS.len());
    for ctrl_id in GATE_TALLY_01_CONTROLS {
        let report = run_control_from_map(fixture_map, ctrl_id)?;
        if !report.passed_as_expected {
            return Err(TallyRefusal::proof_failed(format!(
                "GATE-TALLY-01 control `{ctrl_id}` failed to behave as expected: expected {:?}, observed {:?} (exit {})",
                report.expected_refusal_code, report.observed_refusal_code, report.exit_code
            )));
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET).map_err(|e| {
            TallyRefusal::proof_failed(format!("jcs encode control `{ctrl_id}`: {e}"))
        })?;
        outputs.push(OutputDigest {
            name: ctrl_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }
    Ok(outputs)
}

/// Evaluate all 13 fixtures, the seeded Philox4x32-10 boundary Monte-Carlo replication, AND all 20
/// registered negative and foil controls from `fixture_map`.
///
/// Emits 34 deterministic canonical `OutputDigest` entries (13 cases + 1 MC replication + 20
/// executed control reports). Fails closed if any fixture check fails or any of the 20 controls
/// returns `passed_as_expected == false`.
pub fn evaluate_gate_tally_01_outputs_from_map(
    fixture_map: &BTreeMap<&str, &str>,
) -> Result<Vec<OutputDigest>, TallyRefusal> {
    let mut outputs =
        Vec::with_capacity(GATE_TALLY_01_STEP_IDS.len() + 1 + GATE_TALLY_01_CONTROLS.len());
    let mut mc_record: Option<McBoundaryReplication> = None;
    for step_id in GATE_TALLY_01_STEP_IDS {
        let raw = fixture_map.get(step_id).copied().ok_or_else(|| {
            TallyRefusal::proof_failed(format!("missing GATE-TALLY-01 fixture `{step_id}`"))
        })?;
        let report = evaluate_fixture_str(raw)?;
        if report.step_id != step_id {
            return Err(TallyRefusal::proof_failed(format!(
                "fixture step_id `{}` != expected `{step_id}`",
                report.step_id
            )));
        }
        if let Some(mc) = &report.mc_replication {
            mc_record = Some(mc.clone());
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET)
            .map_err(|e| TallyRefusal::proof_failed(format!("jcs encode `{step_id}`: {e}")))?;
        outputs.push(OutputDigest {
            name: step_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }
    let mc = mc_record.ok_or_else(|| {
        TallyRefusal::proof_failed("missing TALLY-05 seeded Monte-Carlo replication record")
    })?;
    let mc_jcs = to_jcs_bytes(&mc, VERIFY_BUDGET)
        .map_err(|e| TallyRefusal::proof_failed(format!("jcs encode mc_replication: {e}")))?;
    outputs.push(OutputDigest {
        name: "tally-05-boundary-mc-replication".to_string(),
        digest: blake3_wire_digest(&mc_jcs),
    });
    outputs.extend(evaluate_gate_tally_01_controls_from_map(fixture_map)?);
    Ok(outputs)
}

/// Evaluate all 13 pinned offline fixtures, the seeded Philox4x32-10 Monte-Carlo boundary
/// replication, and all 20 registered negative and foil controls, returning all 34 deterministic
/// canonical `OutputDigest` entries.
pub fn gate_tally_01_expected_outputs() -> Result<Vec<OutputDigest>, TallyRefusal> {
    let fixture_map: BTreeMap<&str, &str> = PINNED_GATE_TALLY_01_FIXTURES.iter().copied().collect();
    evaluate_gate_tally_01_outputs_from_map(&fixture_map)
}

/// Registered offline verifier entry point for `RegisteredEntryPoint::BuiltinGateTally01V1`
/// (BD-013 / BD-021.06).
///
/// Re-checks every pinned fixture input digest, validates that no undeclared or duplicate inputs
/// appear, recomputes all 13 GATE-TALLY-01 M0 cases, the seeded Philox4x32-10 boundary null
/// Monte-Carlo replication, and all 20 registered negative/foil controls from first principles
/// (zero floats), and returns all 34 canonical output digests.
pub fn rerun_gate_tally_01_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    if argv.len() != 2 || argv[0] != "--cut" || argv[1] != GATE_TALLY_01_CUT {
        return Err(VerifyFailure::DisallowedArgument {
            arg: argv.join(" "),
        });
    }
    let expected_inputs = gate_tally_01_pinned_inputs();
    if inputs.len() != expected_inputs.len() {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "GATE-TALLY-01 expects {} pinned fixture inputs, found {}",
                expected_inputs.len(),
                inputs.len()
            ),
        });
    }
    let mut seen = BTreeSet::new();
    let expected_map: BTreeMap<&str, &WireDigest> = expected_inputs
        .iter()
        .map(|p| (p.name.as_str(), &p.digest))
        .collect();
    for inp in inputs {
        if !seen.insert(inp.name.as_str()) {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("duplicate pinned input `{}`", inp.name),
            });
        }
        if inp.provenance != FixtureProvenance::ProtocolControl {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("GATE-TALLY-01 input `{}` must be ProtocolControl", inp.name),
            });
        }
        let Some(exp_digest) = expected_map.get(inp.name.as_str()) else {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("unregistered GATE-TALLY-01 input `{}`", inp.name),
            });
        };
        if &&inp.digest != exp_digest {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: inp.name.clone(),
                detail: format!(
                    "pinned fixture digest mismatch for `{}`: bundle {} != verifier {}",
                    inp.name, inp.digest, exp_digest
                ),
            });
        }
    }
    gate_tally_01_expected_outputs().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })
}
