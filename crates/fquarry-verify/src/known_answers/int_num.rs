#![forbid(unsafe_code)]
//! `INT-NUM-001` M0 verifier-side known-answer battery (BD-021.15 / `fq-qe9`, outline items 2–6;
//! plan §35.7, App. D.8, §41.3).
//!
//! Pure std-only, zero-float (`f32`/`f64`-free), offline verifier module implementing:
//! - Exact arbitrary-precision rational (`ExactRat` over `tally::BigUint`) binomial PMF, CDF, SF,
//!   nested joint tail, exact integer cutoff search, and superiority `alpha_i = 0.05 / [i(i + 1)]`
//!   spending sums;
//! - Independently certified exact rational brackets (`CertifiedBracket { lower, upper }`) for all
//!   transcendental cases: Part Z zero-failure bounds `1 - 0.05^(1/n)` certified via exact integer
//!   exponentiation, and Part Q chi-square survival (`df = 1`, `df = 2`), normal quantiles, and
//!   two-sided power certified via outward-rounded interval arithmetic and cross-checked against
//!   BD-021.06's `known_answers::tally` routines;
//! - Tolerance comparison (at, strictly inside, and strictly outside registered rational bounds),
//!   BLAKE3 thread-triple comparison and `NarrowFallbackDisposition`, Part P serial-reference
//!   disposition, and explicit pre-dispatch oracle closure refusals (`FQUARRY-REF-531` exit 4 when
//!   unavailable; `FQUARRY-REF-530` exit 8 on pin/feature mismatch);
//! - Registered BD-013 offline entry point `rerun_int_num_001_v1` (`BuiltinIntNum001V1`) executing
//!   all 53 verifier-side fixtures, Part P disposition, and all 7 registered controls (emitting 61
//!   canonical JCS `OutputDigest`s and failing closed if any case or control fails).
//!
//! Out of scope and owner-gated (bead `fq-qe9` stays OPEN): `crates/fquarry-oracles`, pinned
//! HiGHS / SciPy / `fsci-* =0.5.1` builds, Part H 1/4/16-thread execution, and Part L HiGHS diff.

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
use crate::known_answers::tally::{
    BigRat, BigUint, Fp, chi2_df1_sf, chi2_df2_sf, evaluate_normal_power, fp_exp_neg, fp_inv_normal,
};

// ============================================================================
// Constants, Refusal Codes, and Pinned Verifier-Side Fixtures
// ============================================================================

/// Canonical gate id for BD-021.15 (`INT-NUM-001` M0).
pub const INT_NUM_001_GATE_ID: &str = "INT-NUM-001";
/// Canonical verifier-side roster id.
pub const INT_NUM_001_ROSTER_ID: &str = "int-num-001-m0-verifier-v1";
/// Canonical build/evidence cut bound in the trust root.
pub const INT_NUM_001_CUT: &str = "m0-int-num-001-cut-001";
/// Fixture schema identifier.
pub const INT_NUM_001_FIXTURE_SCHEMA_V1: &str = "fquarry.int_num_001.fixture.v1";

/// Registered refusal codes (verified against `registries/refusals.toml`).
pub const FQUARRY_REF_233: &str = "FQUARRY-REF-233";
pub const FQUARRY_REF_233_EXIT: u8 = 8;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_530: &str = "FQUARRY-REF-530";
pub const FQUARRY_REF_530_EXIT: u8 = 8;
pub const FQUARRY_REF_531: &str = "FQUARRY-REF-531";
pub const FQUARRY_REF_531_EXIT: u8 = 4;

/// Ordered verifier-side fixture step ids (53 total: Z 8 + T 7 + S 10 + R 4 + C 15 + Q 9).
pub const INT_NUM_001_STEP_IDS: [&str; 53] = [
    "int-z-01", "int-z-02", "int-z-03", "int-z-04", "int-z-05", "int-z-06", "int-z-07", "int-z-08",
    "int-t-01", "int-t-02", "int-t-03", "int-t-04", "int-t-05", "int-t-06", "int-t-07", "int-s-01",
    "int-s-02", "int-s-03", "int-s-04", "int-s-05", "int-s-06", "int-s-07", "int-s-08", "int-s-09",
    "int-s-10", "int-r-00", "int-r-01", "int-r-02", "int-r-03", "int-c-01", "int-c-02", "int-c-03",
    "int-c-04", "int-c-05", "int-c-06", "int-c-07", "int-c-08", "int-c-09", "int-c-10", "int-c-11",
    "int-c-12", "int-c-13", "int-c-14", "int-c-15", "int-q-01", "int-q-02", "int-q-03", "int-q-04",
    "int-q-05", "int-q-06", "int-q-07", "int-q-08", "int-q-09",
];

/// Registered mutated and refusal controls executed inside `rerun_int_num_001_v1` (7 total).
pub const INT_NUM_001_CONTROLS: [&str; 7] = [
    "mut-tail-p-089",
    "mut-dropped-case",
    "mut-duplicated-step",
    "mut-tolerance-exceeded",
    "mut-thread-triple-divergence",
    "ref-531-oracle-closure-unavailable",
    "ref-530-oracle-pin-mismatch",
];

/// Pinned offline fixture bytes compiled into the verifier binary (ADR-VERIFY-04).
pub const PINNED_INT_NUM_001_FIXTURES: [(&str, &str); 53] = [
    (
        "int-z-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-01.toml"),
    ),
    (
        "int-z-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-02.toml"),
    ),
    (
        "int-z-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-03.toml"),
    ),
    (
        "int-z-04",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-04.toml"),
    ),
    (
        "int-z-05",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-05.toml"),
    ),
    (
        "int-z-06",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-06.toml"),
    ),
    (
        "int-z-07",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-07.toml"),
    ),
    (
        "int-z-08",
        include_str!("../../fixtures/known_answers/int-num-001/int-z-08.toml"),
    ),
    (
        "int-t-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-01.toml"),
    ),
    (
        "int-t-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-02.toml"),
    ),
    (
        "int-t-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-03.toml"),
    ),
    (
        "int-t-04",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-04.toml"),
    ),
    (
        "int-t-05",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-05.toml"),
    ),
    (
        "int-t-06",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-06.toml"),
    ),
    (
        "int-t-07",
        include_str!("../../fixtures/known_answers/int-num-001/int-t-07.toml"),
    ),
    (
        "int-s-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-01.toml"),
    ),
    (
        "int-s-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-02.toml"),
    ),
    (
        "int-s-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-03.toml"),
    ),
    (
        "int-s-04",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-04.toml"),
    ),
    (
        "int-s-05",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-05.toml"),
    ),
    (
        "int-s-06",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-06.toml"),
    ),
    (
        "int-s-07",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-07.toml"),
    ),
    (
        "int-s-08",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-08.toml"),
    ),
    (
        "int-s-09",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-09.toml"),
    ),
    (
        "int-s-10",
        include_str!("../../fixtures/known_answers/int-num-001/int-s-10.toml"),
    ),
    (
        "int-r-00",
        include_str!("../../fixtures/known_answers/int-num-001/int-r-00.toml"),
    ),
    (
        "int-r-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-r-01.toml"),
    ),
    (
        "int-r-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-r-02.toml"),
    ),
    (
        "int-r-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-r-03.toml"),
    ),
    (
        "int-c-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-01.toml"),
    ),
    (
        "int-c-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-02.toml"),
    ),
    (
        "int-c-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-03.toml"),
    ),
    (
        "int-c-04",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-04.toml"),
    ),
    (
        "int-c-05",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-05.toml"),
    ),
    (
        "int-c-06",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-06.toml"),
    ),
    (
        "int-c-07",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-07.toml"),
    ),
    (
        "int-c-08",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-08.toml"),
    ),
    (
        "int-c-09",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-09.toml"),
    ),
    (
        "int-c-10",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-10.toml"),
    ),
    (
        "int-c-11",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-11.toml"),
    ),
    (
        "int-c-12",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-12.toml"),
    ),
    (
        "int-c-13",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-13.toml"),
    ),
    (
        "int-c-14",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-14.toml"),
    ),
    (
        "int-c-15",
        include_str!("../../fixtures/known_answers/int-num-001/int-c-15.toml"),
    ),
    (
        "int-q-01",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-01.toml"),
    ),
    (
        "int-q-02",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-02.toml"),
    ),
    (
        "int-q-03",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-03.toml"),
    ),
    (
        "int-q-04",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-04.toml"),
    ),
    (
        "int-q-05",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-05.toml"),
    ),
    (
        "int-q-06",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-06.toml"),
    ),
    (
        "int-q-07",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-07.toml"),
    ),
    (
        "int-q-08",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-08.toml"),
    ),
    (
        "int-q-09",
        include_str!("../../fixtures/known_answers/int-num-001/int-q-09.toml"),
    ),
];

// ============================================================================
// Typed Refusals
// ============================================================================

/// Typed refusal returned by `INT-NUM-001` verifier routines.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntNumRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl IntNumRefusal {
    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_439.to_string(),
            exit_code: FQUARRY_REF_439_EXIT,
            detail: detail.into(),
        }
    }

    pub fn roster_violation(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_233.to_string(),
            exit_code: FQUARRY_REF_233_EXIT,
            detail: detail.into(),
        }
    }

    pub fn oracle_unavailable(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_531.to_string(),
            exit_code: FQUARRY_REF_531_EXIT,
            detail: detail.into(),
        }
    }

    pub fn pin_or_feature_mismatch(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_530.to_string(),
            exit_code: FQUARRY_REF_530_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for IntNumRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for IntNumRefusal {}

// ============================================================================
// Exact Arbitrary-Precision Rational (`ExactRat`) with Fast Power-Denominator Reduction
// ============================================================================

/// Exact reduced rational `(-1)^neg * num / den` with `den > 0` and `gcd(num, den) = 1`.
///
/// Reuses `tally::BigUint` directly and provides fast `O(limbs)` prime-factor stripping for
/// `b^n` binomial denominators (`n <= 2,000`), avoiding expensive multi-thousand-digit general GCD.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactRat {
    neg: bool,
    num: BigUint,
    den: BigUint,
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn biguint_pow(base: &BigUint, mut exp: u32) -> BigUint {
    if exp == 0 {
        return BigUint::one();
    }
    if base.is_zero() {
        return BigUint::zero();
    }
    let mut res = BigUint::one();
    let mut b = base.clone();
    while exp > 0 {
        if exp & 1 == 1 {
            res = res.mul(&b);
        }
        exp >>= 1;
        if exp > 0 {
            b = b.mul(&b);
        }
    }
    res
}

fn biguint_mul_u64(a: &BigUint, rhs: u64) -> BigUint {
    if let Ok(v) = u32::try_from(rhs) {
        a.mul_u32(v)
    } else {
        a.mul(&BigUint::from_u64(rhs))
    }
}

fn biguint_div_rem_u64(a: &BigUint, rhs: u64) -> Option<(BigUint, u64)> {
    if rhs == 0 {
        return None;
    }
    if let Ok(v) = u32::try_from(rhs) {
        let (q, r) = a.div_rem_u32(v)?;
        Some((q, u64::from(r)))
    } else {
        let (q, r) = a.div_rem(&BigUint::from_u64(rhs))?;
        Some((q, r.to_u128()? as u64))
    }
}

fn biguint_div_rem_u128(a: &BigUint, rhs: u128) -> Option<(BigUint, u128)> {
    if rhs == 0 {
        return None;
    }
    if let Ok(v) = u32::try_from(rhs) {
        let (q, r) = a.div_rem_u32(v)?;
        Some((q, u128::from(r)))
    } else {
        let (q, r) = a.div_rem(&BigUint::from_u128(rhs))?;
        Some((q, r.to_u128()?))
    }
}

fn biguint_div_ceil(num: &BigUint, den: &BigUint) -> BigUint {
    let (q, r) = num.div_rem(den).expect("nonzero denominator");
    if r.is_zero() {
        q
    } else {
        q.add(&BigUint::one())
    }
}

/// Reduce `(num, den)` where every prime factor of `den` divides `base_den` (e.g. `den = base_den^n`).
///
/// Proof: maintain invariant that every prime dividing `gcd(num, den)` divides `b_active`.
/// Each step takes `g = gcd(num % b_active, b_active)`:
/// - If `g == 1`: no prime of `b_active` divides `num`, so `gcd(num, den) == 1`.
/// - Else let `g2 = gcd(den % g, g)`:
///   - If `g2 > 1`: divide both `num` and `den` by `g2`.
///   - If `g2 == 1`: no prime of `g` divides `den`; strip all primes of `g` from `b_active`.
fn reduce_power_denominator(
    mut num: BigUint,
    mut den: BigUint,
    base_den: u128,
) -> (BigUint, BigUint) {
    if num.is_zero() {
        return (BigUint::zero(), BigUint::one());
    }
    if num == den {
        return (BigUint::one(), BigUint::one());
    }
    let mut b_active = base_den;
    while b_active > 1 {
        let (_, r_num) = biguint_div_rem_u128(&num, b_active).expect("b_active > 1");
        let g = gcd_u128(r_num, b_active);
        if g <= 1 {
            break;
        }
        let (_, r_den) = biguint_div_rem_u128(&den, g).expect("g > 1");
        let g2 = gcd_u128(r_den, g);
        if g2 > 1 {
            let (qn, rn) = biguint_div_rem_u128(&num, g2).expect("g2 > 1");
            let (qd, rd) = biguint_div_rem_u128(&den, g2).expect("g2 > 1");
            debug_assert_eq!(rn, 0);
            debug_assert_eq!(rd, 0);
            num = qn;
            den = qd;
        } else {
            loop {
                let h = gcd_u128(b_active, g);
                if h <= 1 {
                    break;
                }
                b_active /= h;
            }
        }
    }
    (num, den)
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

impl ExactRat {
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

    pub fn new(num: i128, den: u128) -> Result<Self, IntNumRefusal> {
        if den == 0 {
            return Err(IntNumRefusal::proof_failed("zero rational denominator"));
        }
        if num == 0 {
            return Ok(Self::zero());
        }
        let mag = num.unsigned_abs();
        let g = gcd_u128(mag, den);
        Ok(Self {
            neg: num < 0,
            num: BigUint::from_u128(mag / g),
            den: BigUint::from_u128(den / g),
        })
    }

    /// Construct from already-reduced `(neg, num, den)` after verifying `den > 0`.
    /// Intended for fast power-denominator reduction (`reduce_power_denominator`).
    fn from_reduced(neg: bool, num: BigUint, den: BigUint) -> Result<Self, IntNumRefusal> {
        if den.is_zero() {
            return Err(IntNumRefusal::proof_failed("zero rational denominator"));
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        Ok(Self { neg, num, den })
    }

    /// Construct from arbitrary `(neg, num, den)` and reduce to lowest terms via `BigUint::gcd`.
    pub fn from_parts(neg: bool, num: BigUint, den: BigUint) -> Result<Self, IntNumRefusal> {
        if den.is_zero() {
            return Err(IntNumRefusal::proof_failed("zero rational denominator"));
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

    /// Parse exact reduced rational `"num/den"`, decimal `"a.b"`, or integer `"k"`.
    pub fn parse(s: &str) -> Result<Self, IntNumRefusal> {
        let t = s.trim();
        let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
            (true, r)
        } else if let Some(r) = t.strip_prefix('+') {
            (false, r)
        } else {
            (false, t)
        };
        if let Some((n_str, d_str)) = rest.split_once('/') {
            let num = BigUint::from_decimal_str(n_str)
                .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
            let den = BigUint::from_decimal_str(d_str)
                .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
            Self::from_parts(neg, num, den)
        } else if let Some((int_part, frac_part)) = rest.split_once('.') {
            let digits = format!("{int_part}{frac_part}");
            let num = BigUint::from_decimal_str(&digits)
                .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
            let den = BigUint::pow10(frac_part.len() as u32);
            let (rn, rd) = reduce_power_denominator(num, den, 10);
            Self::from_reduced(neg, rn, rd)
        } else {
            let num = BigUint::from_decimal_str(rest)
                .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
            Self::from_reduced(neg, num, BigUint::one())
        }
    }

    /// Parse an already-reduced fixture pair `(num_decimal_str, den_decimal_str)` without a slow
    /// multi-thousand-digit GCD; checks that the pair matches a reduced rational when compared.
    pub fn from_reduced_decimal_strings(
        num_str: &str,
        den_str: &str,
    ) -> Result<Self, IntNumRefusal> {
        let (neg, n_clean) = if let Some(r) = num_str.trim().strip_prefix('-') {
            (true, r)
        } else {
            (false, num_str.trim())
        };
        let num = BigUint::from_decimal_str(n_clean)
            .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
        let den = BigUint::from_decimal_str(den_str.trim())
            .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
        Self::from_reduced(neg, num, den)
    }

    pub fn from_tally_bigrat(q: &BigRat) -> Result<Self, IntNumRefusal> {
        let s = q.to_canonical_string();
        let (n, d) = s
            .split_once('/')
            .ok_or_else(|| IntNumRefusal::proof_failed("non-canonical BigRat string"))?;
        Self::from_reduced_decimal_strings(n, d)
    }

    pub fn to_tally_bigrat(&self) -> Result<BigRat, IntNumRefusal> {
        BigRat::from_parts(self.neg, self.num.clone(), self.den.clone())
            .map_err(|e| IntNumRefusal::proof_failed(e.detail))
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.neg && !self.num.is_zero()
    }

    pub fn num(&self) -> &BigUint {
        &self.num
    }

    pub fn den(&self) -> &BigUint {
        &self.den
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
        // Cross-cancel g1 = gcd(self.num, other.den) and g2 = gcd(other.num, self.den)
        // when operands are small; for large exact-equal operands use general from_parts.
        Self::from_parts(
            self.neg ^ other.neg,
            self.num.mul(&other.num),
            self.den.mul(&other.den),
        )
        .expect("den > 0")
    }

    /// Exact integer power `(num/den)^exp` preserving lowest-terms invariant without redundant GCD.
    pub fn pow_u32(&self, exp: u32) -> Self {
        if exp == 0 {
            return Self::one();
        }
        if self.is_zero() {
            return Self::zero();
        }
        let neg = self.neg && (exp & 1 == 1);
        let num = biguint_pow(&self.num, exp);
        let den = biguint_pow(&self.den, exp);
        Self { neg, num, den }
    }

    /// Exact rational equality check via cross-multiplication (`self.num * other.den == other.num * self.den`).
    pub fn eq_exact(&self, other: &Self) -> bool {
        if self.is_zero() && other.is_zero() {
            return true;
        }
        if self.neg != other.neg {
            return false;
        }
        if self.num == other.num && self.den == other.den {
            return true;
        }
        self.num.mul(&other.den) == other.num.mul(&self.den)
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

    /// Round to nearest decimal with `places` fractional digits using exact half-to-even rounding.
    pub fn round_half_even_decimal(&self, places: u32) -> String {
        if self.is_zero() {
            return format_scaled_decimal(false, &BigUint::zero(), places as usize);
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
        format_scaled_decimal(self.neg && !q.is_zero(), &q, places as usize)
    }
}

impl Ord for ExactRat {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.num.mul(&other.den).cmp(&other.num.mul(&self.den)),
            (true, true) => other.num.mul(&self.den).cmp(&self.num.mul(&other.den)),
        }
    }
}

impl PartialOrd for ExactRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ExactRat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canonical_string())
    }
}

// ============================================================================
// Exact Binomial, Nested Joint Tail, Cutoff Search, and Superiority Alpha Routines
// ============================================================================

/// Superiority spending `alpha_i = 0.05 / [i * (i + 1)] = 1 / [20 * i * (i + 1)]` (App. D.8).
pub fn alpha_spend(i: u32) -> Result<ExactRat, IntNumRefusal> {
    if i == 0 {
        return Err(IntNumRefusal::proof_failed(
            "alpha_spend index i must be >= 1",
        ));
    }
    let den = 20u128 * u128::from(i) * u128::from(i + 1);
    ExactRat::new(1, den)
}

/// Exact partial sum `sum_{i=1..=k} alpha_spend(i)` computed by genuine iterative addition
/// over exact rationals (telescopes to `5k / (100 * (k + 1))` = `k / (20 * (k + 1))`).
pub fn alpha_partial_sum(k: u32) -> Result<ExactRat, IntNumRefusal> {
    let mut acc = ExactRat::zero();
    for i in 1..=k {
        let term = alpha_spend(i)?;
        acc = acc.add(&term);
    }
    Ok(acc)
}

/// Closed-form telescoping identity `5 * k / (100 * (k + 1))` for cross-checking `alpha_partial_sum`.
pub fn alpha_partial_sum_closed_form(k: u32) -> ExactRat {
    ExactRat::new(i128::from(k) * 5, 100u128 * (u128::from(k) + 1)).expect("nonzero denominator")
}

/// Extract `(a, b)` in `u128` for a probability `p = a / b` in `[0, 1]`.
fn prob_u128_parts(p: &ExactRat) -> Result<(u128, u128), IntNumRefusal> {
    if p.is_negative() || p > &ExactRat::one() {
        return Err(IntNumRefusal::proof_failed(format!(
            "probability `{p}` outside [0, 1]"
        )));
    }
    let a = p
        .num()
        .to_u128()
        .ok_or_else(|| IntNumRefusal::proof_failed("probability numerator exceeds u128 range"))?;
    let b = p
        .den()
        .to_u128()
        .ok_or_else(|| IntNumRefusal::proof_failed("probability denominator exceeds u128 range"))?;
    Ok((a, b))
}

/// Exact binomial PMF `P(X = k | n, p) = C(n, k) * p^k * (1 - p)^(n - k)` over exact rationals.
pub fn binomial_pmf_exact(n: u32, k: u32, p: &ExactRat) -> Result<ExactRat, IntNumRefusal> {
    let (a, b) = prob_u128_parts(p)?;
    if k > n {
        return Ok(ExactRat::zero());
    }
    if a == 0 {
        return Ok(if k == 0 {
            ExactRat::one()
        } else {
            ExactRat::zero()
        });
    }
    if a == b {
        return Ok(if k == n {
            ExactRat::one()
        } else {
            ExactRat::zero()
        });
    }
    // Exact binomial coefficient C(n, k)
    let r = k.min(n - k);
    let mut coeff = BigUint::one();
    for j in 1..=r {
        coeff = coeff.mul_u32(n - r + j);
        let (q, rem) = coeff.div_rem_u32(j).expect("j > 0");
        debug_assert_eq!(rem, 0);
        coeff = q;
    }
    let q_num = b - a;
    let num = coeff
        .mul(&biguint_pow(&BigUint::from_u128(a), k))
        .mul(&biguint_pow(&BigUint::from_u128(q_num), n - k));
    let den = biguint_pow(&BigUint::from_u128(b), n);
    let (rn, rd) = reduce_power_denominator(num, den, b);
    ExactRat::from_reduced(false, rn, rd)
}

/// Exact binomial CDF `P(X <= c | n, p) = sum_{k=0..=c} C(n, k) p^k (1 - p)^(n - k)`
/// computed directly over common denominator `b^n` with exact recurrence and fast power-den reduction.
pub fn binomial_cdf_exact(n: u32, c: u32, p: &ExactRat) -> Result<ExactRat, IntNumRefusal> {
    let (a, b) = prob_u128_parts(p)?;
    if c >= n {
        return Ok(ExactRat::one());
    }
    if a == 0 {
        return Ok(ExactRat::one());
    }
    if a == b {
        return Ok(ExactRat::zero());
    }
    let q = b - a;
    let den = biguint_pow(&BigUint::from_u128(b), n);
    // T_0 = q^n, T_{k+1} = T_k * (n - k) * a / ((k + 1) * q)
    let mut term = biguint_pow(&BigUint::from_u128(q), n);
    let mut sum = term.clone();
    for k in 0..c {
        let mul_fac = u128::from(n - k) * a;
        let div_fac = u128::from(k + 1) * q;
        term = if let Ok(m64) = u64::try_from(mul_fac) {
            biguint_mul_u64(&term, m64)
        } else {
            term.mul(&BigUint::from_u128(mul_fac))
        };
        let (next, rem) = biguint_div_rem_u128(&term, div_fac).expect("div_fac > 0");
        debug_assert_eq!(rem, 0);
        term = next;
        sum = sum.add(&term);
    }
    let (rn, rd) = reduce_power_denominator(sum, den, b);
    ExactRat::from_reduced(false, rn, rd)
}

/// Exact binomial upper tail (survival function) `P(X >= c | n, p) = sum_{k=c..=n} C(n, k) p^k (1 - p)^(n - k)`
/// computed directly from the upper end (`k = n` down to `c`), independently of `binomial_cdf_exact`.
pub fn binomial_sf_exact(n: u32, c: u32, p: &ExactRat) -> Result<ExactRat, IntNumRefusal> {
    let (a, b) = prob_u128_parts(p)?;
    if c == 0 {
        return Ok(ExactRat::one());
    }
    if c > n {
        return Ok(ExactRat::zero());
    }
    if a == 0 {
        return Ok(ExactRat::zero());
    }
    if a == b {
        return Ok(ExactRat::one());
    }
    let q = b - a;
    let den = biguint_pow(&BigUint::from_u128(b), n);
    // Start at k = n: T_n = a^n, step down: T_{k-1} = T_k * k * q / ((n - k + 1) * a)
    let mut term = biguint_pow(&BigUint::from_u128(a), n);
    let mut sum = term.clone();
    for k in (c + 1..=n).rev() {
        let mul_fac = u128::from(k) * q;
        let div_fac = u128::from(n - k + 1) * a;
        term = if let Ok(m64) = u64::try_from(mul_fac) {
            biguint_mul_u64(&term, m64)
        } else {
            term.mul(&BigUint::from_u128(mul_fac))
        };
        let (next, rem) = biguint_div_rem_u128(&term, div_fac).expect("div_fac > 0");
        debug_assert_eq!(rem, 0);
        term = next;
        sum = sum.add(&term);
    }
    let (rn, rd) = reduce_power_denominator(sum, den, b);
    ExactRat::from_reduced(false, rn, rd)
}

/// Exact integer cutoff search: largest `a` in `0..=n` such that `P(Bin(n, p) <= a) <= alpha`.
///
/// Uses exact integer cross-multiplication `S_k * alpha.den <= alpha.num * b^n` at every step
/// (zero floats, zero intermediate GCDs). Returns `Ok(None)` if even `P(X = 0) > alpha`.
pub fn binomial_cutoff_exact(
    n: u32,
    p: &ExactRat,
    alpha: &ExactRat,
) -> Result<Option<u32>, IntNumRefusal> {
    let (a, b) = prob_u128_parts(p)?;
    if alpha.is_negative() {
        return Err(IntNumRefusal::proof_failed("alpha must be nonnegative"));
    }
    if alpha >= &ExactRat::one() {
        return Ok(Some(n));
    }
    if a == 0 {
        // P(X = 0) = 1 > alpha (since alpha < 1)
        return Ok(None);
    }
    if a == b {
        // P(X <= k) = 0 for all k < n, 1 for k = n
        return Ok(if n == 0 { None } else { Some(n - 1) });
    }
    let q = b - a;
    let den = biguint_pow(&BigUint::from_u128(b), n);
    let threshold = alpha.num().mul(&den);
    let alpha_den = alpha.den();

    let mut term = biguint_pow(&BigUint::from_u128(q), n);
    let mut sum = term.clone();
    if sum.mul(alpha_den) > threshold {
        return Ok(None);
    }
    let mut best = 0u32;
    for k in 0..n {
        let mul_fac = u128::from(n - k) * a;
        let div_fac = u128::from(k + 1) * q;
        term = if let Ok(m64) = u64::try_from(mul_fac) {
            biguint_mul_u64(&term, m64)
        } else {
            term.mul(&BigUint::from_u128(mul_fac))
        };
        let (next, rem) = biguint_div_rem_u128(&term, div_fac).expect("div_fac > 0");
        debug_assert_eq!(rem, 0);
        term = next;
        sum = sum.add(&term);
        if sum.mul(alpha_den) <= threshold {
            best = k + 1;
        } else {
            break;
        }
    }
    Ok(Some(best))
}

/// Exact nested multinomial joint tail (Part T `int-t-07`):
/// `sum_{a=a_min..=n} sum_{w=w_min..=a} C(n, a) C(a, w) p_win^w p_draw_active^(a-w) p_inactive^(n-a)`.
pub fn nested_joint_tail_exact(
    n: u32,
    a_min: u32,
    w_min: u32,
    p_win: &ExactRat,
    p_draw_active: &ExactRat,
    p_inactive: &ExactRat,
) -> Result<ExactRat, IntNumRefusal> {
    let total_p = p_win.add(p_draw_active).add(p_inactive);
    if !total_p.eq_exact(&ExactRat::one()) {
        return Err(IntNumRefusal::proof_failed(format!(
            "multinomial probabilities must sum to 1, got {total_p}"
        )));
    }
    if p_win.is_negative() || p_draw_active.is_negative() || p_inactive.is_negative() {
        return Err(IntNumRefusal::proof_failed(
            "multinomial probabilities must be nonnegative",
        ));
    }
    let mut comb_tbl: Vec<Vec<BigUint>> =
        vec![vec![BigUint::zero(); (n + 1) as usize]; (n + 1) as usize];
    for i in 0..=n as usize {
        comb_tbl[i][0] = BigUint::one();
        comb_tbl[i][i] = BigUint::one();
        for j in 1..i {
            comb_tbl[i][j] = comb_tbl[i - 1][j - 1].add(&comb_tbl[i - 1][j]);
        }
    }
    // Common denominator lcm of the three denominators (here lcm(4, 20, 5) = 20).
    let d1 = p_win
        .den()
        .to_u128()
        .ok_or_else(|| IntNumRefusal::proof_failed("p_win denominator exceeds u128"))?;
    let d2 = p_draw_active
        .den()
        .to_u128()
        .ok_or_else(|| IntNumRefusal::proof_failed("p_draw_active denominator exceeds u128"))?;
    let d3 = p_inactive
        .den()
        .to_u128()
        .ok_or_else(|| IntNumRefusal::proof_failed("p_inactive denominator exceeds u128"))?;
    let l12 = (d1 / gcd_u128(d1, d2)) * d2;
    let common_d = (l12 / gcd_u128(l12, d3)) * d3;
    let n1 = p_win.num().to_u128().unwrap() * (common_d / d1);
    let n2 = p_draw_active.num().to_u128().unwrap() * (common_d / d2);
    let n3 = p_inactive.num().to_u128().unwrap() * (common_d / d3);
    let b1 = BigUint::from_u128(n1);
    let b2 = BigUint::from_u128(n2);
    let b3 = BigUint::from_u128(n3);

    let mut sum_num = BigUint::zero();
    for a in a_min..=n {
        let inactive_pow = biguint_pow(&b3, n - a);
        let c_na = &comb_tbl[n as usize][a as usize];
        for w in w_min..=a {
            let term = c_na
                .mul(&comb_tbl[a as usize][w as usize])
                .mul(&biguint_pow(&b1, w))
                .mul(&biguint_pow(&b2, a - w))
                .mul(&inactive_pow);
            sum_num = sum_num.add(&term);
        }
    }
    let den = biguint_pow(&BigUint::from_u128(common_d), n);
    let (rn, rd) = reduce_power_denominator(sum_num, den, common_d);
    ExactRat::from_reduced(false, rn, rd)
}

// ============================================================================
// Certified Exact Rational Brackets (Zero-Float Interval Engine for Parts Z & Q)
// ============================================================================

/// A mathematically certified exact rational enclosure `lower <= value <= upper`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedBracket {
    pub lower: ExactRat,
    pub upper: ExactRat,
    pub certificate: String,
}

impl CertifiedBracket {
    pub fn new(
        lower: ExactRat,
        upper: ExactRat,
        certificate: impl Into<String>,
    ) -> Result<Self, IntNumRefusal> {
        if lower > upper {
            return Err(IntNumRefusal::proof_failed(format!(
                "invalid rational bracket: lower {lower} > upper {upper}"
            )));
        }
        Ok(Self {
            lower,
            upper,
            certificate: certificate.into(),
        })
    }

    pub fn width(&self) -> ExactRat {
        self.upper.sub(&self.lower)
    }

    pub fn contains(&self, x: &ExactRat) -> bool {
        &self.lower <= x && x <= &self.upper
    }

    /// Returns `Some(s)` iff BOTH `lower` and `upper` round identically to `s` at `places`
    /// fractional digits under half-to-even rounding, certifying that every real in `[lower, upper]`
    /// rounds to `s`.
    pub fn rounds_uniquely_to(&self, places: u32) -> Option<String> {
        let lo_s = self.lower.round_half_even_decimal(places);
        let hi_s = self.upper.round_half_even_decimal(places);
        if lo_s == hi_s { Some(lo_s) } else { None }
    }
}

/// Nonnegative fixed-point interval `[lo / 10^scale_dp, hi / 10^scale_dp]` with outward rounding.
#[derive(Clone, Debug)]
struct PosIv {
    lo: BigUint,
    hi: BigUint,
    scale_dp: u32,
}

impl PosIv {
    fn scale_unit(scale_dp: u32) -> BigUint {
        BigUint::pow10(scale_dp)
    }

    fn from_exact_rat(q: &ExactRat, scale_dp: u32) -> Result<Self, IntNumRefusal> {
        if q.is_negative() {
            return Err(IntNumRefusal::proof_failed(
                "PosIv requires nonnegative rational",
            ));
        }
        let s = Self::scale_unit(scale_dp);
        let scaled = q.num().mul(&s);
        let (lo, rem) = scaled.div_rem(q.den()).expect("den > 0");
        let hi = if rem.is_zero() {
            lo.clone()
        } else {
            lo.add(&BigUint::one())
        };
        Ok(Self { lo, hi, scale_dp })
    }

    fn sqrt_certified(&self) -> Self {
        let s = Self::scale_unit(self.scale_dp);
        let lo_prod = self.lo.mul(&s);
        let hi_prod = self.hi.mul(&s);
        let lo = lo_prod.isqrt();
        let mut hi = hi_prod.isqrt();
        if hi.mul(&hi) < hi_prod {
            hi = hi.add(&BigUint::one());
        }
        debug_assert!(lo.mul(&lo) <= lo_prod);
        debug_assert!(hi.mul(&hi) >= hi_prod);
        Self {
            lo,
            hi,
            scale_dp: self.scale_dp,
        }
    }

    fn add(&self, other: &Self) -> Self {
        debug_assert_eq!(self.scale_dp, other.scale_dp);
        Self {
            lo: self.lo.add(&other.lo),
            hi: self.hi.add(&other.hi),
            scale_dp: self.scale_dp,
        }
    }

    fn mul(&self, other: &Self) -> Self {
        debug_assert_eq!(self.scale_dp, other.scale_dp);
        let s = Self::scale_unit(self.scale_dp);
        let (lo, _) = self.lo.mul(&other.lo).div_rem(&s).expect("s > 0");
        let hi = biguint_div_ceil(&self.hi.mul(&other.hi), &s);
        Self {
            lo,
            hi,
            scale_dp: self.scale_dp,
        }
    }

    fn div(&self, other: &Self) -> Result<Self, IntNumRefusal> {
        debug_assert_eq!(self.scale_dp, other.scale_dp);
        if other.lo.is_zero() {
            return Err(IntNumRefusal::proof_failed("interval division by zero"));
        }
        let s = Self::scale_unit(self.scale_dp);
        let (lo, _) = self.lo.mul(&s).div_rem(&other.hi).expect("hi > 0");
        let hi = biguint_div_ceil(&self.hi.mul(&s), &other.lo);
        Ok(Self {
            lo,
            hi,
            scale_dp: self.scale_dp,
        })
    }

    /// Outward-round to a compact decimal rational bracket with denominator dividing `10^out_dp`.
    fn to_certified_bracket(
        &self,
        out_dp: u32,
        cert: impl Into<String>,
    ) -> Result<CertifiedBracket, IntNumRefusal> {
        let (lo_out, hi_out) = if self.scale_dp >= out_dp {
            let drop = BigUint::pow10(self.scale_dp - out_dp);
            let (lo_q, _) = self.lo.div_rem(&drop).expect("drop > 0");
            let hi_q = biguint_div_ceil(&self.hi, &drop);
            (lo_q, hi_q)
        } else {
            let lift = BigUint::pow10(out_dp - self.scale_dp);
            (self.lo.mul(&lift), self.hi.mul(&lift))
        };
        let den = BigUint::pow10(out_dp);
        let (ln, ld) = reduce_power_denominator(lo_out, den.clone(), 10);
        let (hn, hd) = reduce_power_denominator(hi_out, den, 10);
        CertifiedBracket::new(
            ExactRat::from_reduced(false, ln, ld)?,
            ExactRat::from_reduced(false, hn, hd)?,
            cert,
        )
    }
}

/// Certified outward-rounded `atan(1/m)` interval at scale `10^scale_dp` via alternating series.
fn certified_atan_inv(m: u32, scale_dp: u32) -> PosIv {
    let s = BigUint::pow10(scale_dp);
    let m2 = u64::from(m) * u64::from(m);
    let (mut pow_lo, rem0) = s.div_rem_u32(m).expect("m > 0");
    let mut pow_hi = if rem0 == 0 {
        pow_lo.clone()
    } else {
        pow_lo.add(&BigUint::one())
    };
    let mut even_lo = pow_lo.clone();
    let mut even_hi = pow_hi.clone();
    let mut odd_lo = BigUint::zero();
    let mut odd_hi = BigUint::zero();
    let mut idx = 1u32;
    loop {
        let (n_lo, _) = biguint_div_rem_u64(&pow_lo, m2).expect("m2 > 0");
        let (n_hi_q, n_hi_r) = biguint_div_rem_u64(&pow_hi, m2).expect("m2 > 0");
        pow_lo = n_lo;
        pow_hi = if n_hi_r == 0 {
            n_hi_q
        } else {
            n_hi_q.add(&BigUint::one())
        };
        let denom = 2 * idx + 1;
        let (t_lo, _) = pow_lo.div_rem_u32(denom).expect("denom > 0");
        let (t_hi_q, t_hi_r) = pow_hi.div_rem_u32(denom).expect("denom > 0");
        let t_hi = if t_hi_r == 0 {
            t_hi_q
        } else {
            t_hi_q.add(&BigUint::one())
        };
        if idx % 2 == 1 {
            odd_lo = odd_lo.add(&t_lo);
            odd_hi = odd_hi.add(&t_hi);
        } else {
            // Even index: S_{idx-1} <= atan(1/m) <= S_{idx}.
            // Stop when t_hi <= 1 so interval width is a few ULPs of 10^-scale_dp.
            if t_hi <= BigUint::one() {
                let lo = even_lo.checked_sub(&odd_hi).unwrap_or_else(BigUint::zero);
                let hi = even_hi
                    .add(&t_hi)
                    .checked_sub(&odd_lo)
                    .expect("even_hi >= odd_lo");
                return PosIv { lo, hi, scale_dp };
            }
            even_lo = even_lo.add(&t_lo);
            even_hi = even_hi.add(&t_hi);
        }
        idx += 1;
    }
}

/// Certified `pi = 16*atan(1/5) - 4*atan(1/239)` interval at scale `10^scale_dp`.
fn certified_pi_iv(scale_dp: u32) -> PosIv {
    let a5 = certified_atan_inv(5, scale_dp);
    let a239 = certified_atan_inv(239, scale_dp);
    let lo = a5
        .lo
        .mul_u32(16)
        .checked_sub(&a239.hi.mul_u32(4))
        .expect("pi > 0");
    let hi = a5
        .hi
        .mul_u32(16)
        .checked_sub(&a239.lo.mul_u32(4))
        .expect("pi > 0");
    PosIv { lo, hi, scale_dp }
}

/// Certified `erfc(x)` for a single nonnegative fixed-point point `x = x_scaled / 10^scale_dp`
/// (`0 <= x <= 4`), computed via outward-rounded alternating Maclaurin series for `erf(x)`.
fn certified_erfc_point(x_scaled: &BigUint, scale_dp: u32, sqrt_pi: &PosIv) -> PosIv {
    let s = BigUint::pow10(scale_dp);
    if x_scaled.is_zero() {
        return PosIv {
            lo: s.clone(),
            hi: s,
            scale_dp,
        };
    }
    let (x2_lo, _) = x_scaled.mul(x_scaled).div_rem(&s).expect("s > 0");
    let x2_hi = biguint_div_ceil(&x_scaled.mul(x_scaled), &s);
    // u_k = x^(2k+1) / k!, starting at k = 0: u_0 = x
    let mut u_lo = x_scaled.clone();
    let mut u_hi = x_scaled.clone();
    let mut even_lo = u_lo.clone();
    let mut even_hi = u_hi.clone();
    let mut odd_lo = BigUint::zero();
    let mut odd_hi = BigUint::zero();

    // Ensure k exceeds ceil(x^2) + 4 so terms are strictly decreasing before stopping.
    let (x2_int_q, _) = x2_hi.div_rem(&s).expect("s > 0");
    let min_k = (x2_int_q.to_u128().unwrap_or(20) as u32) + 6;
    let mut k = 1u32;
    let (sum_lo, sum_hi) = loop {
        let ks = s.mul_u32(k);
        let (nu_lo, _) = u_lo.mul(&x2_lo).div_rem(&ks).expect("ks > 0");
        let nu_hi = biguint_div_ceil(&u_hi.mul(&x2_hi), &ks);
        u_lo = nu_lo;
        u_hi = nu_hi;
        let d = 2 * k + 1;
        let (a_lo, _) = u_lo.div_rem_u32(d).expect("d > 0");
        let (a_hi_q, a_hi_r) = u_hi.div_rem_u32(d).expect("d > 0");
        let a_hi = if a_hi_r == 0 {
            a_hi_q
        } else {
            a_hi_q.add(&BigUint::one())
        };
        if k % 2 == 1 {
            odd_lo = odd_lo.add(&a_lo);
            odd_hi = odd_hi.add(&a_hi);
        } else {
            if k >= min_k && a_hi <= BigUint::one() {
                let lo = even_lo.checked_sub(&odd_hi).unwrap_or_else(BigUint::zero);
                let hi = even_hi
                    .add(&a_hi)
                    .checked_sub(&odd_lo)
                    .expect("even_hi >= odd_lo");
                break (lo, hi);
            }
            even_lo = even_lo.add(&a_lo);
            even_hi = even_hi.add(&a_hi);
        }
        k += 1;
    };
    let sum_iv = PosIv {
        lo: sum_lo,
        hi: sum_hi,
        scale_dp,
    };
    let two_iv = PosIv {
        lo: s.mul_u32(2),
        hi: s.mul_u32(2),
        scale_dp,
    };
    let factor = two_iv.div(sqrt_pi).expect("sqrt_pi > 0");
    let erf_iv = sum_iv.mul(&factor);
    let erfc_lo = s.checked_sub(&erf_iv.hi).unwrap_or_else(BigUint::zero);
    let erfc_hi = s.checked_sub(&erf_iv.lo).unwrap_or_else(BigUint::zero);
    PosIv {
        lo: erfc_lo,
        hi: erfc_hi,
        scale_dp,
    }
}

/// Certified `erfc([x_lo, x_hi])` using monotonicity (`erfc` strictly decreasing on `x >= 0`).
fn certified_erfc_iv(x_iv: &PosIv, sqrt_pi: &PosIv) -> PosIv {
    let at_hi = certified_erfc_point(&x_iv.hi, x_iv.scale_dp, sqrt_pi);
    let at_lo = certified_erfc_point(&x_iv.lo, x_iv.scale_dp, sqrt_pi);
    PosIv {
        lo: at_hi.lo,
        hi: at_lo.hi,
        scale_dp: x_iv.scale_dp,
    }
}

/// Certified `Phi(z)` for a nonnegative rational `z` (`neg = false`) or negative `-z` (`neg = true`).
fn certified_normal_cdf_at_signed(
    neg: bool,
    z_abs_iv: &PosIv,
    sqrt_2: &PosIv,
    sqrt_pi: &PosIv,
) -> PosIv {
    let s = BigUint::pow10(z_abs_iv.scale_dp);
    let arg = z_abs_iv.div(sqrt_2).expect("sqrt_2 > 0");
    let erfc = certified_erfc_iv(&arg, sqrt_pi);
    let half_lo = erfc.lo.shr_bits(1);
    let half_hi = erfc.hi.add(&BigUint::one()).shr_bits(1);
    if neg {
        // Phi(-|z|) = erfc(|z| / sqrt(2)) / 2
        PosIv {
            lo: half_lo,
            hi: half_hi,
            scale_dp: z_abs_iv.scale_dp,
        }
    } else {
        // Phi(+|z|) = 1 - erfc(|z| / sqrt(2)) / 2
        PosIv {
            lo: s.checked_sub(&half_hi).unwrap_or_else(BigUint::zero),
            hi: s.checked_sub(&half_lo).unwrap_or_else(BigUint::zero),
            scale_dp: z_abs_iv.scale_dp,
        }
    }
}

/// Fixed-point natural log `ln(q)` for `q > 1` (used strictly to seed the Part Z bracket;
/// certification itself uses exact `BigUint` exponentiation!).
fn fp_ln_gt_one(q: &ExactRat) -> Result<Fp, IntNumRefusal> {
    if q <= &ExactRat::one() {
        return Err(IntNumRefusal::proof_failed("fp_ln_gt_one requires q > 1"));
    }
    let mut y = Fp::from_bigrat(&q.to_tally_bigrat()?);
    let two = Fp::from_i128(2);
    let mut k = 0u32;
    while y >= two {
        y = y
            .div_u32(2)
            .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
        k += 1;
    }
    let ln_reduced = |v: &Fp| -> Result<Fp, IntNumRefusal> {
        let num = v.sub(&Fp::one());
        let den = v.add(&Fp::one());
        let t = num
            .div(&den)
            .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
        let t2 = t.mul(&t);
        let mut pow = t;
        let mut sum = pow.clone();
        let mut d = 3u32;
        while !pow.is_zero() {
            pow = pow.mul(&t2);
            let term = pow
                .div_u32(d)
                .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
            if term.is_zero() {
                break;
            }
            sum = sum.add(&term);
            d += 2;
        }
        Ok(sum.mul_u32(2))
    };
    let ln_y = ln_reduced(&y)?;
    let ln_2 = ln_reduced(&two)?;
    Ok(ln_y.add(&ln_2.mul_u32(k)))
}

/// Part Z certified exact rational bracket for `1 - alpha^(1/n)` (zero floats!).
///
/// Certifies `lower < 1 - alpha^(1/n) < upper` by exact integer exponentiation:
///   `alpha.den * (1 - upper)^n < alpha.num < alpha.den * (1 - lower)^n`
/// (equivalently `alpha.den * (den - num_hi)^n < alpha.num * den^n < alpha.den * (den - num_lo)^n`).
pub fn zero_failure_upper_bound_bracket(
    n: u32,
    alpha: &ExactRat,
) -> Result<CertifiedBracket, IntNumRefusal> {
    if n == 0 {
        return Err(IntNumRefusal::proof_failed("sample size n must be >= 1"));
    }
    if alpha <= &ExactRat::zero() || alpha >= &ExactRat::one() {
        return Err(IntNumRefusal::proof_failed(
            "alpha must lie strictly in (0, 1)",
        ));
    }
    // Initial 24-digit estimate via 1 - exp(-ln(1/alpha) / n)
    let inv_alpha = ExactRat::from_parts(false, alpha.den().clone(), alpha.num().clone())?;
    let ln_inv = fp_ln_gt_one(&inv_alpha)?;
    let exp_arg = ln_inv
        .div_u32(n)
        .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
    let root_est = fp_exp_neg(&exp_arg).map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
    let u_est = Fp::one().sub(&root_est);

    // Build exact rational bracket [lo, hi] at scale 10^13 (width 2e-13, certifying 10-dp rounding uniquely)
    let bracket_dp = 13u32;
    let est_str = u_est.format_decimal(bracket_dp);
    let est_rat = ExactRat::parse(&est_str)?;
    let scale = BigUint::pow10(bracket_dp);
    let (m_int, rem) = est_rat
        .num()
        .mul(&scale)
        .div_rem(est_rat.den())
        .expect("den > 0");
    debug_assert!(rem.is_zero());

    let mut step = BigUint::one();
    let (lo_num, hi_num) = loop {
        let lo_c = m_int.checked_sub(&step).unwrap_or_else(BigUint::zero);
        let hi_c = m_int.add(&step).min(scale.clone());
        // Exact integer certification:
        //   lo < 1 - alpha^(1/n) <=> alpha.den * (scale - lo_c)^n > alpha.num * scale^n
        //   hi > 1 - alpha^(1/n) <=> alpha.den * (scale - hi_c)^n < alpha.num * scale^n
        let rhs = alpha.num().mul(&biguint_pow(&scale, n));
        let lo_comp = scale.checked_sub(&lo_c).expect("lo_c <= scale");
        let hi_comp = scale.checked_sub(&hi_c).expect("hi_c <= scale");
        let lhs_lo = alpha.den().mul(&biguint_pow(&lo_comp, n));
        let lhs_hi = alpha.den().mul(&biguint_pow(&hi_comp, n));
        if lhs_lo > rhs && lhs_hi < rhs {
            break (lo_c, hi_c);
        }
        step = step.mul_u32(2);
        if step > BigUint::from_u64(10_000) {
            return Err(IntNumRefusal::proof_failed(format!(
                "failed to certify zero-failure rational bracket for n = {n}"
            )));
        }
    };
    let (ln, ld) = reduce_power_denominator(lo_num, scale.clone(), 10);
    let (hn, hd) = reduce_power_denominator(hi_num, scale, 10);
    CertifiedBracket::new(
        ExactRat::from_reduced(false, ln, ld)?,
        ExactRat::from_reduced(false, hn, hd)?,
        format!("exact_integer_pow_cert:alpha_den*(1-hi)^{n}<alpha_num<alpha_den*(1-lo)^{n}"),
    )
}

/// Part Q df = 1 chi-square survival `p = erfc(sqrt(chi2 / 2))`:
/// reuses BD-021.06 `tally::chi2_df1_sf` and certifies an outward-rounded rational bracket.
pub fn part_q_chi2_df1_bracket(chi2: &ExactRat) -> Result<(CertifiedBracket, Fp), IntNumRefusal> {
    if chi2.is_negative() {
        return Err(IntNumRefusal::proof_failed("chi2 must be nonnegative"));
    }
    let tally_br = chi2.to_tally_bigrat()?;
    let tally_fp = chi2_df1_sf(&tally_br).map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
    let scale_dp = 36u32;
    let half_chi2 = chi2.mul(&ExactRat::new(1, 2)?);
    let half_iv = PosIv::from_exact_rat(&half_chi2, scale_dp)?;
    let x_iv = half_iv.sqrt_certified();
    let pi_iv = certified_pi_iv(scale_dp);
    let sqrt_pi = pi_iv.sqrt_certified();
    let erfc_iv = certified_erfc_iv(&x_iv, &sqrt_pi);
    let bracket = erfc_iv.to_certified_bracket(14, "outward_interval_erfc_alternating_series")?;
    let tally_rat = ExactRat::from_tally_bigrat(&tally_fp.to_bigrat())?;
    if !bracket.contains(&tally_rat) {
        return Err(IntNumRefusal::proof_failed(format!(
            "BD-021.06 tally::chi2_df1_sf ({}) fell outside certified bracket [{}, {}]",
            tally_fp.format_decimal(12),
            bracket.lower.round_half_even_decimal(12),
            bracket.upper.round_half_even_decimal(12)
        )));
    }
    Ok((bracket, tally_fp))
}

/// Part Q df = 2 chi-square survival `p = exp(-chi2 / 2)`:
/// reuses BD-021.06 `tally::chi2_df2_sf` and certifies a Taylor-remainder rational bracket.
pub fn part_q_chi2_df2_bracket(chi2: &ExactRat) -> Result<(CertifiedBracket, Fp), IntNumRefusal> {
    if chi2.is_negative() {
        return Err(IntNumRefusal::proof_failed("chi2 must be nonnegative"));
    }
    let tally_br = chi2.to_tally_bigrat()?;
    let tally_fp = chi2_df2_sf(&tally_br).map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
    let scale_dp = 36u32;
    let s = BigUint::pow10(scale_dp);
    let y = chi2.mul(&ExactRat::new(1, 2)?);
    let y_num = y.num();
    let y_den = y.den();
    let (y_int_q, _) = y_num.div_rem(y_den).expect("y_den > 0");
    let min_n = (y_int_q.to_u128().unwrap_or(10) as u32) * 2 + 12;

    // Outward-rounded positive Taylor sum for exp(+y) = sum y^k / k!
    let mut t_lo = s.clone();
    let mut t_hi = s.clone();
    let mut sum_lo = s.clone();
    let mut sum_hi = s.clone();
    let mut k = 1u32;
    let tail_bound = loop {
        let d = y_den.mul_u32(k);
        let (nt_lo, _) = t_lo.mul(y_num).div_rem(&d).expect("d > 0");
        let nt_hi = biguint_div_ceil(&t_hi.mul(y_num), &d);
        t_lo = nt_lo;
        t_hi = nt_hi;
        if k >= min_n && t_hi <= BigUint::one() {
            // Since y / (k + 1) < 1/2, remaining geometric tail <= 2 * t_hi.
            break t_hi.mul_u32(2);
        }
        sum_lo = sum_lo.add(&t_lo);
        sum_hi = sum_hi.add(&t_hi);
        k += 1;
    };
    let e_lo = sum_lo;
    let e_hi = sum_hi.add(&tail_bound);
    let s2 = s.mul(&s);
    let (p_lo, _) = s2.div_rem(&e_hi).expect("e_hi > 0");
    let p_hi = biguint_div_ceil(&s2, &e_lo);
    let p_iv = PosIv {
        lo: p_lo,
        hi: p_hi,
        scale_dp,
    };
    let bracket = p_iv.to_certified_bracket(14, "outward_interval_inv_exp_taylor_remainder")?;
    let tally_rat = ExactRat::from_tally_bigrat(&tally_fp.to_bigrat())?;
    if !bracket.contains(&tally_rat) {
        return Err(IntNumRefusal::proof_failed(format!(
            "BD-021.06 tally::chi2_df2_sf ({}) fell outside certified bracket [{}, {}]",
            tally_fp.format_decimal(12),
            bracket.lower.round_half_even_decimal(12),
            bracket.upper.round_half_even_decimal(12)
        )));
    }
    Ok((bracket, tally_fp))
}

/// Part Q normal quantile `z = Phi^-1(p)` for `0.5 < p < 1`:
/// reuses BD-021.06 `tally::fp_inv_normal` and certifies `[z_lo, z_hi]` by proving
/// `Phi_upper(z_lo) < p < Phi_lower(z_hi)` via outward-rounded alternating `erfc` series.
pub fn part_q_normal_quantile_bracket(
    p: &ExactRat,
) -> Result<(CertifiedBracket, Fp), IntNumRefusal> {
    let half = ExactRat::new(1, 2)?;
    if p <= &half || p >= &ExactRat::one() {
        return Err(IntNumRefusal::proof_failed(
            "part_q_normal_quantile_bracket expects 1/2 < p < 1",
        ));
    }
    let p_fp = Fp::from_bigrat(&p.to_tally_bigrat()?);
    let tally_z = fp_inv_normal(&p_fp).map_err(|e| IntNumRefusal::proof_failed(e.detail))?;
    let scale_dp = 36u32;
    let pi_iv = certified_pi_iv(scale_dp);
    let sqrt_pi = pi_iv.sqrt_certified();
    let two_iv = PosIv::from_exact_rat(&ExactRat::new(2, 1)?, scale_dp)?;
    let sqrt_2 = two_iv.sqrt_certified();

    // Build 10-dp rational bracket around tally_z and certify Phi_hi(z_lo) < p < Phi_lo(z_hi)
    let cert_dp = 10u32;
    let est_rat = ExactRat::parse(&tally_z.format_decimal(cert_dp))?;
    let eps = ExactRat::new(1, 10u128.pow(cert_dp))?;
    let z_lo = est_rat.sub(&eps);
    let z_hi = est_rat.add(&eps);
    let z_lo_iv = PosIv::from_exact_rat(&z_lo, scale_dp)?;
    let z_hi_iv = PosIv::from_exact_rat(&z_hi, scale_dp)?;
    let phi_at_lo = certified_normal_cdf_at_signed(false, &z_lo_iv, &sqrt_2, &sqrt_pi);
    let phi_at_hi = certified_normal_cdf_at_signed(false, &z_hi_iv, &sqrt_2, &sqrt_pi);
    let p_iv = PosIv::from_exact_rat(p, scale_dp)?;
    if !(phi_at_lo.hi < p_iv.lo && p_iv.hi < phi_at_hi.lo) {
        return Err(IntNumRefusal::proof_failed(format!(
            "failed to certify normal quantile bracket [{z_lo}, {z_hi}] for p = {p}"
        )));
    }
    let bracket = CertifiedBracket::new(
        z_lo,
        z_hi,
        "monotone_normal_cdf_cert:Phi_upper(z_lo)<p<Phi_lower(z_hi)",
    )?;
    let tally_rat = ExactRat::from_tally_bigrat(&tally_z.to_bigrat())?;
    if !bracket.contains(&tally_rat) {
        return Err(IntNumRefusal::proof_failed(
            "BD-021.06 tally::fp_inv_normal fell outside certified bracket",
        ));
    }
    Ok((bracket, tally_z))
}

/// Part Q two-sided normal power `Phi(-z - probe/sigma) + 1 - Phi(z - probe/sigma)`:
/// reuses BD-021.06 `tally::evaluate_normal_power` and certifies an outward-rounded rational bracket.
pub fn part_q_two_sided_power_bracket(
    var_total: &ExactRat,
    alpha: &ExactRat,
    probe_bias: &ExactRat,
) -> Result<(CertifiedBracket, Fp), IntNumRefusal> {
    let tally_pwr = evaluate_normal_power(
        &var_total.to_tally_bigrat()?,
        &alpha.to_tally_bigrat()?,
        &BigRat::new(4, 5).map_err(|e| IntNumRefusal::proof_failed(e.detail))?,
        &probe_bias.to_tally_bigrat()?,
    )
    .map_err(|e| IntNumRefusal::proof_failed(e.detail))?;

    let scale_dp = 36u32;
    let s = BigUint::pow10(scale_dp);
    let pi_iv = certified_pi_iv(scale_dp);
    let sqrt_pi = pi_iv.sqrt_certified();
    let two_iv = PosIv::from_exact_rat(&ExactRat::new(2, 1)?, scale_dp)?;
    let sqrt_2 = two_iv.sqrt_certified();

    // 1. Certify z = Phi^-1(1 - alpha / 2)
    let p_crit = ExactRat::one().sub(&alpha.mul(&ExactRat::new(1, 2)?));
    let (z_br, _) = part_q_normal_quantile_bracket(&p_crit)?;
    let z_lo_iv = PosIv::from_exact_rat(&z_br.lower, scale_dp)?;
    let z_hi_iv = PosIv::from_exact_rat(&z_br.upper, scale_dp)?;

    // 2. Certify delta = probe / sqrt(var_total)
    let var_iv = PosIv::from_exact_rat(var_total, scale_dp)?;
    let sig_iv = var_iv.sqrt_certified();
    let probe_iv = PosIv::from_exact_rat(probe_bias, scale_dp)?;
    let delta_iv = probe_iv.div(&sig_iv)?;

    // 3. Lower tail: Phi(-(z + delta)) -> decreasing in (z + delta)
    let sum_lo = z_lo_iv.lo.add(&delta_iv.lo);
    let sum_hi = z_hi_iv.hi.add(&delta_iv.hi);
    let lower_tail = certified_normal_cdf_at_signed(
        true,
        &PosIv {
            lo: sum_lo,
            hi: sum_hi,
            scale_dp,
        },
        &sqrt_2,
        &sqrt_pi,
    );

    // 4. Upper tail: 1 - Phi(z - delta). Here z > delta (2.576 > 0.596).
    let diff_lo = z_lo_iv
        .lo
        .checked_sub(&delta_iv.hi)
        .ok_or_else(|| IntNumRefusal::proof_failed("expected z > delta for upper tail"))?;
    let diff_hi = z_hi_iv
        .hi
        .checked_sub(&delta_iv.lo)
        .ok_or_else(|| IntNumRefusal::proof_failed("expected z > delta for upper tail"))?;
    let phi_diff = certified_normal_cdf_at_signed(
        false,
        &PosIv {
            lo: diff_lo,
            hi: diff_hi,
            scale_dp,
        },
        &sqrt_2,
        &sqrt_pi,
    );
    let upper_tail = PosIv {
        lo: s.checked_sub(&phi_diff.hi).unwrap_or_else(BigUint::zero),
        hi: s.checked_sub(&phi_diff.lo).unwrap_or_else(BigUint::zero),
        scale_dp,
    };

    let pwr_iv = lower_tail.add(&upper_tail);
    let bracket = pwr_iv.to_certified_bracket(
        10,
        "outward_interval_two_sided_power:Phi(-z-probe/sigma)+1-Phi(z-probe/sigma)",
    )?;
    let tally_rat = ExactRat::from_tally_bigrat(&tally_pwr.power_at_probe.to_bigrat())?;
    if !bracket.contains(&tally_rat) {
        return Err(IntNumRefusal::proof_failed(format!(
            "BD-021.06 tally power ({}) fell outside certified bracket [{}, {}]",
            tally_pwr.power_at_probe.format_decimal(10),
            bracket.lower.round_half_even_decimal(10),
            bracket.upper.round_half_even_decimal(10)
        )));
    }
    Ok((bracket, tally_pwr.power_at_probe))
}

// ============================================================================
// Tolerance Comparison, BLAKE3 Triple Comparison, Narrow Fallback, Oracle Refusals
// ============================================================================

/// Result of comparing two exact rationals against a registered tolerance and printed figure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToleranceComparisonResult {
    pub case_id: String,
    pub oracle_build: String,
    pub tolerance_exact: String,
    pub residual_exact: String,
    pub max_error_exact: String,
    pub within_tolerance: bool,
    pub owned_printed: String,
    pub candidate_printed: String,
    pub rounds_to_same_printed: bool,
}

/// Compare `owned` and `candidate` exact rationals at registered bound `tolerance` (`<=`)
/// and check whether both round to the same printed figure at `printed_places`.
pub fn compare_within_tolerance(
    case_id: &str,
    oracle_build: &str,
    owned: &ExactRat,
    candidate: &ExactRat,
    tolerance: &ExactRat,
    printed_places: u32,
) -> Result<ToleranceComparisonResult, IntNumRefusal> {
    if tolerance.is_negative() {
        return Err(IntNumRefusal::proof_failed("tolerance must be nonnegative"));
    }
    let residual = owned.sub(candidate).abs();
    let within_tolerance = &residual <= tolerance;
    let owned_printed = owned.round_half_even_decimal(printed_places);
    let candidate_printed = candidate.round_half_even_decimal(printed_places);
    let rounds_to_same_printed = owned_printed == candidate_printed;
    Ok(ToleranceComparisonResult {
        case_id: case_id.to_string(),
        oracle_build: oracle_build.to_string(),
        tolerance_exact: tolerance.to_canonical_string(),
        residual_exact: residual.to_canonical_string(),
        max_error_exact: residual.to_canonical_string(),
        within_tolerance,
        owned_printed,
        candidate_printed,
        rounds_to_same_printed,
    })
}

/// BLAKE3 triple comparison disposition for 1/4/16-thread parity (Part H / §35.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NarrowFallbackDisposition {
    /// All three thread counts produced identical canonical BLAKE3 digests.
    BitwiseThreadParityConfirmed,
    /// Thread divergence observed: keeps the failed parity verdict intact and narrows ONLY
    /// to the witnessed serial reference or a single fixed thread configuration (never an oracle
    /// mismatch; no thread-parity or parallel-admission claim).
    SerialOrFixedThread {
        failed_parity_verdict_kept: bool,
        narrowed_to_threads: u32,
        claims_thread_parity: bool,
        claims_parallel_admission: bool,
        detail: String,
    },
}

/// Result of comparing `(thread_1, thread_4, thread_16)` canonical output digests for one case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blake3TripleComparison {
    pub case_id: String,
    pub digest_t1: WireDigest,
    pub digest_t4: WireDigest,
    pub digest_t16: WireDigest,
    pub all_match: bool,
    pub disposition: NarrowFallbackDisposition,
}

/// Compare the `(1, 4, 16)`-thread BLAKE3 canonical output digests for a single case.
pub fn compare_thread_digests(
    case_id: &str,
    digest_t1: WireDigest,
    digest_t4: WireDigest,
    digest_t16: WireDigest,
) -> Blake3TripleComparison {
    let all_match = digest_t1 == digest_t4 && digest_t1 == digest_t16;
    let disposition = if all_match {
        NarrowFallbackDisposition::BitwiseThreadParityConfirmed
    } else {
        NarrowFallbackDisposition::SerialOrFixedThread {
            failed_parity_verdict_kept: true,
            narrowed_to_threads: 1,
            claims_thread_parity: false,
            claims_parallel_admission: false,
            detail: format!(
                "thread digest divergence on `{case_id}` (t1={}, t4={}, t16={}); narrow to serial max_threads=1 reference",
                digest_t1.as_str(),
                digest_t4.as_str(),
                digest_t16.as_str()
            ),
        }
    };
    Blake3TripleComparison {
        case_id: case_id.to_string(),
        digest_t1,
        digest_t4,
        digest_t16,
        all_match,
        disposition,
    }
}

/// Part P (`ParallelKernelAdmission`, ADJ-E1-42) disposition record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParallelKernelDisposition {
    pub gate_id: String,
    pub step_id: String,
    pub synthetic: bool,
    pub proposed_at_m0: bool,
    pub serial_reference_retained: bool,
    pub claims_parallel_admission: bool,
    pub statement: String,
}

/// M0 Part P disposition: no intra-kernel parallel kernel proposed; serial reference retained.
pub fn part_p_m0_serial_disposition() -> ParallelKernelDisposition {
    ParallelKernelDisposition {
        gate_id: INT_NUM_001_GATE_ID.to_string(),
        step_id: "int-p-00-serial-reference-retained".to_string(),
        synthetic: true,
        proposed_at_m0: false,
        serial_reference_retained: true,
        claims_parallel_admission: false,
        statement: "no ParallelKernelAdmission proposed at M0; serial reference retained"
            .to_string(),
    }
}

/// Pre-dispatch state of the optional dev-only `oracle` closure (§35.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OracleClosureState {
    Ready {
        closure: String,
        pin_commit: String,
        feature_union: String,
    },
    Unavailable {
        closure: String,
        reason: String,
    },
    PinOrFeatureMismatch {
        closure: String,
        expected_pin: String,
        observed_pin: String,
    },
}

/// Explicit pre-dispatch check for the pinned oracle closure (§35.6, outline item 6).
///
/// - Unavailable closure -> `Err(FQUARRY-REF-531, exit 4)` (never counted as pass or oracle mismatch).
/// - Pin/feature mismatch -> `Err(FQUARRY-REF-530, exit 8)` (never counted as pass or oracle mismatch).
pub fn check_oracle_closure_ready(state: &OracleClosureState) -> Result<(), IntNumRefusal> {
    match state {
        OracleClosureState::Ready { .. } => Ok(()),
        OracleClosureState::Unavailable { closure, reason } => {
            Err(IntNumRefusal::oracle_unavailable(format!(
                "pinned `{closure}` closure unavailable before dispatch: {reason}"
            )))
        }
        OracleClosureState::PinOrFeatureMismatch {
            closure,
            expected_pin,
            observed_pin,
        } => Err(IntNumRefusal::pin_or_feature_mismatch(format!(
            "`{closure}` pin/feature mismatch before dispatch: expected `{expected_pin}`, observed `{observed_pin}`"
        ))),
    }
}

/// Check a step-id roster sequence for missing, extra, reordered, or duplicated steps (`FQUARRY-REF-233`, exit 8).
pub fn verify_roster_step_sequence(
    expected: &[&str],
    observed: &[&str],
) -> Result<(), IntNumRefusal> {
    let mut seen = BTreeSet::new();
    for &step in observed {
        if !seen.insert(step) {
            return Err(IntNumRefusal::roster_violation(format!(
                "duplicate step `{step}` in INT-NUM-001 sequence"
            )));
        }
    }
    if observed.len() < expected.len() {
        let missing: Vec<&str> = expected
            .iter()
            .copied()
            .filter(|s| !seen.contains(s))
            .collect();
        return Err(IntNumRefusal::roster_violation(format!(
            "dropped case(s) in INT-NUM-001 sequence: {}",
            missing.join(", ")
        )));
    }
    if observed.len() != expected.len() || observed != expected {
        return Err(IntNumRefusal::roster_violation(
            "INT-NUM-001 sequence mismatch (reordered or extra step)",
        ));
    }
    Ok(())
}

// ============================================================================
// Zero-Dependency Strict TOML Subset Parser
// ============================================================================

struct ParsedToml {
    values: BTreeMap<String, String>,
}

impl ParsedToml {
    fn parse(raw: &str) -> Result<Self, IntNumRefusal> {
        let mut values = BTreeMap::new();
        let mut section = String::new();
        let lines: Vec<&str> = raw.lines().collect();
        let mut i = 0usize;
        while i < lines.len() {
            let line = lines[i].trim();
            i += 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[')
                && let Some(sec) = rest.strip_suffix(']')
            {
                section = sec.trim().to_string();
                continue;
            }
            let Some((k, v_raw)) = line.split_once('=') else {
                return Err(IntNumRefusal::proof_failed(format!(
                    "malformed TOML line: `{line}`"
                )));
            };
            let key = if section.is_empty() {
                k.trim().to_string()
            } else {
                format!("{section}.{}", k.trim())
            };
            let v_trim = v_raw.trim();
            let val = if let Some(after_open) = v_trim.strip_prefix("\"\"\"") {
                if let Some(inline) = after_open.strip_suffix("\"\"\"") {
                    inline.to_string()
                } else {
                    let mut buf = String::from(after_open);
                    let mut closed = false;
                    while i < lines.len() {
                        let next = lines[i];
                        i += 1;
                        if let Some(before_close) = next.trim_end().strip_suffix("\"\"\"") {
                            buf.push('\n');
                            buf.push_str(before_close);
                            closed = true;
                            break;
                        }
                        buf.push('\n');
                        buf.push_str(next);
                    }
                    if !closed {
                        return Err(IntNumRefusal::proof_failed(format!(
                            "unterminated multiline string for `{key}`"
                        )));
                    }
                    buf
                }
            } else if let Some(inner) = v_trim.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                inner.to_string()
            } else {
                v_trim.split('#').next().unwrap_or("").trim().to_string()
            };
            if values.insert(key.clone(), val).is_some() {
                return Err(IntNumRefusal::proof_failed(format!(
                    "duplicate TOML key `{key}`"
                )));
            }
        }
        Ok(Self { values })
    }

    fn req_str(&self, key: &str) -> Result<&str, IntNumRefusal> {
        self.values
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| IntNumRefusal::proof_failed(format!("missing TOML key `{key}`")))
    }

    fn req_u32(&self, key: &str) -> Result<u32, IntNumRefusal> {
        let s = self.req_str(key)?;
        s.parse::<u32>()
            .map_err(|e| IntNumRefusal::proof_failed(format!("invalid u32 `{key}`=`{s}`: {e}")))
    }

    fn req_bool(&self, key: &str) -> Result<bool, IntNumRefusal> {
        match self.req_str(key)? {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(IntNumRefusal::proof_failed(format!(
                "invalid bool `{key}`=`{other}`"
            ))),
        }
    }

    fn req_rat(&self, key: &str) -> Result<ExactRat, IntNumRefusal> {
        ExactRat::parse(self.req_str(key)?)
    }
}

// ============================================================================
// Fixture Evaluation Reports & Evaluators (Zero Case-ID Branching!)
// ============================================================================

/// Canonical verifier output report for a single `INT-NUM-001` case fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntNumCaseReport {
    pub gate_id: String,
    pub part: String,
    pub case_id: String,
    pub step_id: String,
    pub synthetic: bool,
    pub comparison_class: String,
    pub fixture_digest: WireDigest,
    pub exit_code: u8,
    pub refusal_code: Option<String>,
    pub computed_values: BTreeMap<String, String>,
}

/// Canonical verifier output report for a single executed negative / mutated / refusal control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntNumControlReport {
    pub gate_id: String,
    pub control_id: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub expected_refusal_code: String,
    pub observed_refusal_code: Option<String>,
    pub expected_exit_code: u8,
    pub observed_exit_code: u8,
    pub passed_as_expected: bool,
    pub computed_values: BTreeMap<String, String>,
}

fn check_exact_rational_against_fixture(
    doc: &ParsedToml,
    computed: &ExactRat,
    cv: &mut BTreeMap<String, String>,
) -> Result<(), IntNumRefusal> {
    let exp_num = doc.req_str("expected.exact_num")?;
    let exp_den = doc.req_str("expected.exact_den")?;
    let expected = ExactRat::from_reduced_decimal_strings(exp_num, exp_den)?;
    if !computed.eq_exact(&expected) {
        return Err(IntNumRefusal::proof_failed(format!(
            "exact rational mismatch: computed {} != expected {}",
            computed.round_half_even_decimal(12),
            expected.round_half_even_decimal(12)
        )));
    }
    let places = doc.req_u32("expected.plan_places")?;
    let plan_printed = doc.req_str("expected.plan_printed")?;
    let got_printed = computed.round_half_even_decimal(places);
    if got_printed != plan_printed {
        return Err(IntNumRefusal::proof_failed(format!(
            "plan printed mismatch at {places} dp: computed `{got_printed}` != expected `{plan_printed}`"
        )));
    }
    let deriv10 = doc.req_str("expected.derivation_10dp")?;
    let got10 = computed.round_half_even_decimal(10);
    if got10 != deriv10 {
        return Err(IntNumRefusal::proof_failed(format!(
            "10-dp derivation mismatch: computed `{got10}` != expected `{deriv10}`"
        )));
    }
    if let Ok(deriv12) = doc.req_str("expected.derivation_12dp") {
        let got12 = computed.round_half_even_decimal(12);
        if got12 != deriv12 {
            return Err(IntNumRefusal::proof_failed(format!(
                "12-dp derivation mismatch: computed `{got12}` != expected `{deriv12}`"
            )));
        }
        cv.insert("computed_12dp".into(), got12);
    }
    let canon_bytes = computed.to_canonical_string();
    let exact_digest = blake3_wire_digest(canon_bytes.as_bytes());
    cv.insert("exact_rational_digest".into(), exact_digest.as_str().into());
    cv.insert("computed_plan_printed".into(), got_printed);
    cv.insert("computed_10dp".into(), got10);
    cv.insert("residual_exact".into(), "0/1".into());
    Ok(())
}

fn check_bracket_against_fixture(
    doc: &ParsedToml,
    bracket: &CertifiedBracket,
    cv: &mut BTreeMap<String, String>,
) -> Result<(), IntNumRefusal> {
    let places = doc.req_u32("expected.plan_places")?;
    let plan_printed = doc.req_str("expected.plan_printed")?;
    let tol = doc.req_rat("expected.tolerance")?;
    let width = bracket.width();
    if width > tol {
        return Err(IntNumRefusal::proof_failed(format!(
            "certified bracket width {width} exceeds registered tolerance {tol}"
        )));
    }
    let Some(got_printed) = bracket.rounds_uniquely_to(places) else {
        return Err(IntNumRefusal::proof_failed(format!(
            "certified bracket [{}, {}] does not round uniquely at {places} dp",
            bracket.lower.round_half_even_decimal(places + 2),
            bracket.upper.round_half_even_decimal(places + 2)
        )));
    };
    if got_printed != plan_printed {
        return Err(IntNumRefusal::proof_failed(format!(
            "certified bracket rounded `{got_printed}` != expected plan printed `{plan_printed}`"
        )));
    }
    if let Ok(deriv10) = doc.req_str("expected.derivation_10dp") {
        let Some(got10) = bracket.rounds_uniquely_to(10) else {
            return Err(IntNumRefusal::proof_failed(
                "certified bracket does not round uniquely at 10 dp",
            ));
        };
        if got10 != deriv10 {
            return Err(IntNumRefusal::proof_failed(format!(
                "certified bracket 10-dp `{got10}` != expected `{deriv10}`"
            )));
        }
        cv.insert("certified_10dp".into(), got10);
    }
    cv.insert("bracket_lower".into(), bracket.lower.to_canonical_string());
    cv.insert("bracket_upper".into(), bracket.upper.to_canonical_string());
    cv.insert("bracket_width".into(), width.to_canonical_string());
    cv.insert("certificate".into(), bracket.certificate.clone());
    cv.insert("certified_plan_printed".into(), got_printed);
    Ok(())
}

/// Evaluate one `INT-NUM-001` TOML fixture string purely from its `inputs.kind` and `inputs.*` fields.
pub fn evaluate_fixture_str(raw: &str) -> Result<IntNumCaseReport, IntNumRefusal> {
    let fixture_digest = blake3_wire_digest(raw.as_bytes());
    let doc = ParsedToml::parse(raw)?;
    if doc.req_str("schema_version")? != INT_NUM_001_FIXTURE_SCHEMA_V1 {
        return Err(IntNumRefusal::proof_failed(
            "unexpected INT-NUM-001 fixture schema_version",
        ));
    }
    if doc.req_str("gate_id")? != INT_NUM_001_GATE_ID {
        return Err(IntNumRefusal::proof_failed(
            "unexpected INT-NUM-001 fixture gate_id",
        ));
    }
    if !doc.req_bool("synthetic")? {
        return Err(IntNumRefusal::proof_failed(
            "INT-NUM-001 fixture must declare synthetic = true",
        ));
    }
    let part = doc.req_str("part")?.to_string();
    let case_id = doc.req_str("case_id")?.to_string();
    let step_id = doc.req_str("step_id")?.to_string();
    let comparison_class = doc.req_str("comparison_class")?.to_string();
    let kind = doc.req_str("inputs.kind")?;
    let mut cv = BTreeMap::new();

    match kind {
        "zero_failure_bound" => {
            let n = doc.req_u32("inputs.n")?;
            let alpha = doc.req_rat("inputs.alpha")?;
            let bracket = zero_failure_upper_bound_bracket(n, &alpha)?;
            check_bracket_against_fixture(&doc, &bracket, &mut cv)?;
        }
        "binomial_upper_tail" => {
            let n = doc.req_u32("inputs.n")?;
            let c = doc.req_u32("inputs.c")?;
            let p = doc.req_rat("inputs.p")?;
            let computed = binomial_sf_exact(n, c, &p)?;
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "nested_joint_tail" => {
            let n = doc.req_u32("inputs.n")?;
            let a_min = doc.req_u32("inputs.a_min")?;
            let w_min = doc.req_u32("inputs.w_min")?;
            let p_win = doc.req_rat("inputs.p_win")?;
            let p_draw = doc.req_rat("inputs.p_draw_active")?;
            let p_inact = doc.req_rat("inputs.p_inactive")?;
            let computed = nested_joint_tail_exact(n, a_min, w_min, &p_win, &p_draw, &p_inact)?;
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "binomial_cdf_power" => {
            let n = doc.req_u32("inputs.n")?;
            let c = doc.req_u32("inputs.c")?;
            let p = doc.req_rat("inputs.p")?;
            let pw = doc.req_u32("inputs.panel_power")?;
            let base = binomial_cdf_exact(n, c, &p)?;
            let computed = base.pow_u32(pw);
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "alpha_spending_schedule" => {
            let alpha_total = doc.req_rat("inputs.alpha_total")?;
            if !alpha_total.eq_exact(&ExactRat::new(1, 20)?) {
                return Err(IntNumRefusal::proof_failed(
                    "alpha_spending_schedule expects alpha_total = 1/20",
                ));
            }
            let k_total = doc.req_u32("inputs.k_total")?;
            for (probe_key, exp_key) in [
                ("inputs.probe_1", "expected.alpha_1_exact"),
                ("inputs.probe_2", "expected.alpha_2_exact"),
                ("inputs.probe_3", "expected.alpha_3_exact"),
                ("inputs.probe_4", "expected.alpha_4_exact"),
                ("inputs.probe_5", "expected.alpha_10_exact"),
            ] {
                let idx = doc.req_u32(probe_key)?;
                let got = alpha_spend(idx)?;
                let exp = doc.req_rat(exp_key)?;
                if !got.eq_exact(&exp) {
                    return Err(IntNumRefusal::proof_failed(format!(
                        "alpha_{idx} mismatch: got {got} != expected {exp}"
                    )));
                }
                cv.insert(format!("alpha_{idx}_exact"), got.to_canonical_string());
            }
            let sum_val = alpha_partial_sum(k_total)?;
            let closed = alpha_partial_sum_closed_form(k_total);
            if !sum_val.eq_exact(&closed) {
                return Err(IntNumRefusal::proof_failed(
                    "alpha_partial_sum disagreed with closed form",
                ));
            }
            check_exact_rational_against_fixture(&doc, &sum_val, &mut cv)?;
        }
        "complement_or_survival_power" => {
            let n = doc.req_u32("inputs.n")?;
            let p = doc.req_rat("inputs.p")?;
            let complement = doc.req_bool("inputs.complement")?;
            let q = ExactRat::one().sub(&p);
            let surv = q.pow_u32(n);
            let computed = if complement {
                ExactRat::one().sub(&surv)
            } else {
                surv
            };
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "binomial_cutoff_search" => {
            let n = doc.req_u32("inputs.n")?;
            let p = doc.req_rat("inputs.p")?;
            let alpha = doc.req_rat("inputs.alpha")?;
            let exp_cutoff = doc.req_u32("expected.cutoff")?;
            let got = binomial_cutoff_exact(n, &p, &alpha)?.ok_or_else(|| {
                IntNumRefusal::proof_failed("binomial_cutoff_exact returned None")
            })?;
            if got != exp_cutoff {
                return Err(IntNumRefusal::proof_failed(format!(
                    "binomial cutoff mismatch: computed {got} != expected {exp_cutoff}"
                )));
            }
            let cdf_at = binomial_cdf_exact(n, got, &p)?;
            let cdf_next = binomial_cdf_exact(n, got + 1, &p)?;
            if !(cdf_at <= alpha && cdf_next > alpha) {
                return Err(IntNumRefusal::proof_failed(
                    "cutoff optimality inequality failed",
                ));
            }
            cv.insert("cutoff".into(), got.to_string());
            cv.insert(
                "cdf_at_cutoff_10dp".into(),
                cdf_at.round_half_even_decimal(10),
            );
            cv.insert(
                "cdf_at_next_10dp".into(),
                cdf_next.round_half_even_decimal(10),
            );
        }
        "binomial_cdf_exact" => {
            let n = doc.req_u32("inputs.n")?;
            let c = doc.req_u32("inputs.c")?;
            let p = doc.req_rat("inputs.p")?;
            let computed = binomial_cdf_exact(n, c, &p)?;
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "binomial_mixture_cdf_exact" => {
            let n = doc.req_u32("inputs.n")?;
            let c = doc.req_u32("inputs.c")?;
            let w1 = doc.req_rat("inputs.w1")?;
            let p1 = doc.req_rat("inputs.p1")?;
            let w2 = doc.req_rat("inputs.w2")?;
            let p2 = doc.req_rat("inputs.p2")?;
            if !w1.add(&w2).eq_exact(&ExactRat::one()) {
                return Err(IntNumRefusal::proof_failed("mixture weights must sum to 1"));
            }
            let mix_p = w1.mul(&p1).add(&w2.mul(&p2));
            let exp_mix = doc.req_rat("expected.mixture_p_exact")?;
            if !mix_p.eq_exact(&exp_mix) {
                return Err(IntNumRefusal::proof_failed(format!(
                    "mixture probability mismatch: computed {mix_p} != expected {exp_mix}"
                )));
            }
            cv.insert("mixture_p_exact".into(), mix_p.to_canonical_string());
            let computed = binomial_cdf_exact(n, c, &mix_p)?;
            check_exact_rational_against_fixture(&doc, &computed, &mut cv)?;
        }
        "chi2_df1_sf" => {
            let chi2 = doc.req_rat("inputs.chi2")?;
            let (bracket, tally_fp) = part_q_chi2_df1_bracket(&chi2)?;
            check_bracket_against_fixture(&doc, &bracket, &mut cv)?;
            cv.insert("tally_fp_12dp".into(), tally_fp.format_decimal(12));
        }
        "chi2_df2_sf" => {
            let chi2 = doc.req_rat("inputs.chi2")?;
            let (bracket, tally_fp) = part_q_chi2_df2_bracket(&chi2)?;
            check_bracket_against_fixture(&doc, &bracket, &mut cv)?;
            cv.insert("tally_fp_12dp".into(), tally_fp.format_decimal(12));
        }
        "normal_quantile" => {
            let p = doc.req_rat("inputs.p")?;
            let (bracket, tally_fp) = part_q_normal_quantile_bracket(&p)?;
            check_bracket_against_fixture(&doc, &bracket, &mut cv)?;
            cv.insert("tally_fp_12dp".into(), tally_fp.format_decimal(12));
        }
        "normal_two_sided_power" => {
            let var_total = doc.req_rat("inputs.var_total")?;
            let alpha = doc.req_rat("inputs.alpha")?;
            let probe = doc.req_rat("inputs.probe_bias")?;
            let (bracket, tally_fp) = part_q_two_sided_power_bracket(&var_total, &alpha, &probe)?;
            check_bracket_against_fixture(&doc, &bracket, &mut cv)?;
            cv.insert("tally_fp_12dp".into(), tally_fp.format_decimal(12));
        }
        other => {
            return Err(IntNumRefusal::proof_failed(format!(
                "unknown INT-NUM-001 fixture kind `{other}`"
            )));
        }
    }

    Ok(IntNumCaseReport {
        gate_id: INT_NUM_001_GATE_ID.to_string(),
        part,
        case_id,
        step_id,
        synthetic: true,
        comparison_class,
        fixture_digest,
        exit_code: 0,
        refusal_code: None,
        computed_values: cv,
    })
}

/// Load and evaluate `<fixtures_dir>/<step_id>.toml`.
pub fn run_case(fixtures_dir: &Path, step_id: &str) -> Result<IntNumCaseReport, IntNumRefusal> {
    let path = fixtures_dir.join(format!("{step_id}.toml"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        IntNumRefusal::proof_failed(format!("failed to read `{}`: {e}", path.display()))
    })?;
    evaluate_fixture_str(&raw)
}

// ============================================================================
// Mutated & Refusal Controls (Executed Inside `rerun_int_num_001_v1`!)
// ============================================================================

/// Execute one named `INT-NUM-001` mutated or refusal control from an in-memory fixture map.
///
/// Used both by [`run_control`] (filesystem) and directly by
/// [`evaluate_int_num_001_outputs_from_map`] / [`rerun_int_num_001_v1`] so the offline verifier
/// executes every registered control and fails closed if any control regresses.
pub fn run_control_from_map(
    fixtures: &BTreeMap<&str, &str>,
    control_id: &str,
) -> Result<IntNumControlReport, IntNumRefusal> {
    let mut cv = BTreeMap::new();
    match control_id {
        "mut-tail-p-089" => {
            let raw = fixtures.get("int-t-01").copied().ok_or_else(|| {
                IntNumRefusal::proof_failed("missing fixture `int-t-01` for mut-tail-p-089")
            })?;
            let fixture_digest = blake3_wire_digest(raw.as_bytes());
            let doc = ParsedToml::parse(raw)?;
            let n = doc.req_u32("inputs.n")?;
            let c = doc.req_u32("inputs.c")?;
            let p_perturbed = ExactRat::new(89, 100)?;
            let expected_exact = ExactRat::from_reduced_decimal_strings(
                doc.req_str("expected.exact_num")?,
                doc.req_str("expected.exact_den")?,
            )?;
            let got = binomial_sf_exact(n, c, &p_perturbed)?;
            let (obs_code, obs_exit) = if !got.eq_exact(&expected_exact) {
                let err = IntNumRefusal::proof_failed(format!(
                    "perturbed p = 89/100 tail {} != registered p = 9/10 exact tail {}",
                    got.round_half_even_decimal(10),
                    expected_exact.round_half_even_decimal(10)
                ));
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert("perturbed_p".into(), "89/100".into());
            cv.insert(
                "perturbed_tail_10dp".into(),
                got.round_half_even_decimal(10),
            );
            cv.insert(
                "registered_tail_10dp".into(),
                expected_exact.round_half_even_decimal(10),
            );
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest,
                expected_refusal_code: FQUARRY_REF_439.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_439_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && obs_exit == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "mut-dropped-case" => {
            let roster_bytes = to_jcs_bytes(&INT_NUM_001_STEP_IDS.as_slice(), VERIFY_BUDGET)
                .map_err(|e| IntNumRefusal::proof_failed(format!("jcs roster: {e}")))?;
            let fixture_digest = blake3_wire_digest(&roster_bytes);
            let dropped: Vec<&str> =
                INT_NUM_001_STEP_IDS[..INT_NUM_001_STEP_IDS.len() - 1].to_vec();
            let (obs_code, obs_exit) =
                match verify_roster_step_sequence(&INT_NUM_001_STEP_IDS, &dropped) {
                    Err(e) => (Some(e.code), e.exit_code),
                    Ok(()) => (None, 0),
                };
            cv.insert(
                "expected_count".into(),
                INT_NUM_001_STEP_IDS.len().to_string(),
            );
            cv.insert("observed_count".into(), dropped.len().to_string());
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest,
                expected_refusal_code: FQUARRY_REF_233.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_233_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_233)
                    && obs_exit == FQUARRY_REF_233_EXIT,
                computed_values: cv,
            })
        }
        "mut-duplicated-step" => {
            let roster_bytes = to_jcs_bytes(&INT_NUM_001_STEP_IDS.as_slice(), VERIFY_BUDGET)
                .map_err(|e| IntNumRefusal::proof_failed(format!("jcs roster: {e}")))?;
            let fixture_digest = blake3_wire_digest(&roster_bytes);
            let mut duped: Vec<&str> = INT_NUM_001_STEP_IDS.to_vec();
            duped.push(INT_NUM_001_STEP_IDS[0]);
            let (obs_code, obs_exit) =
                match verify_roster_step_sequence(&INT_NUM_001_STEP_IDS, &duped) {
                    Err(e) => (Some(e.code), e.exit_code),
                    Ok(()) => (None, 0),
                };
            cv.insert("duplicated_step".into(), INT_NUM_001_STEP_IDS[0].into());
            cv.insert("observed_count".into(), duped.len().to_string());
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest,
                expected_refusal_code: FQUARRY_REF_233.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_233_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_233)
                    && obs_exit == FQUARRY_REF_233_EXIT,
                computed_values: cv,
            })
        }
        "mut-tolerance-exceeded" => {
            let raw = fixtures.get("int-q-01").copied().ok_or_else(|| {
                IntNumRefusal::proof_failed("missing fixture `int-q-01` for mut-tolerance-exceeded")
            })?;
            let fixture_digest = blake3_wire_digest(raw.as_bytes());
            let doc = ParsedToml::parse(raw)?;
            let tol = doc.req_rat("expected.tolerance")?;
            let places = doc.req_u32("expected.plan_places")?;
            let owned = ExactRat::parse(doc.req_str("expected.plan_printed")?)?;
            // Shift by 2 units in the last printed digit (`2 * 10^-places`): catches loosened tolerance too!
            let shift = ExactRat::new(2, 10u128.pow(places))?;
            let mutated = owned.add(&shift);
            let cmp = compare_within_tolerance(
                "INT-Q-01",
                "verifier-tolerance-control",
                &owned,
                &mutated,
                &tol,
                places,
            )?;
            let (obs_code, obs_exit) = if !cmp.within_tolerance && !cmp.rounds_to_same_printed {
                let err = IntNumRefusal::proof_failed("candidate outside registered tolerance");
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert("residual_exact".into(), cmp.residual_exact);
            cv.insert("tolerance_exact".into(), cmp.tolerance_exact);
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest,
                expected_refusal_code: FQUARRY_REF_439.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_439_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && obs_exit == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "mut-thread-triple-divergence" => {
            let d1 = blake3_wire_digest(b"int-num-001:synthetic-thread-1");
            let d16 = blake3_wire_digest(b"int-num-001:synthetic-thread-16-mutated");
            let cmp = compare_thread_digests("INT-T-01", d1.clone(), d1.clone(), d16);
            let narrowed_cleanly = !cmp.all_match
                && matches!(
                    cmp.disposition,
                    NarrowFallbackDisposition::SerialOrFixedThread {
                        failed_parity_verdict_kept: true,
                        narrowed_to_threads: 1,
                        claims_thread_parity: false,
                        claims_parallel_admission: false,
                        ..
                    }
                );
            let (obs_code, obs_exit) = if narrowed_cleanly {
                let err = IntNumRefusal::proof_failed(
                    "thread-16 digest diverged; parity claim refused and narrowed to serial reference",
                );
                (Some(err.code), err.exit_code)
            } else {
                (None, 0)
            };
            cv.insert("all_match".into(), cmp.all_match.to_string());
            cv.insert("narrowed_to_threads".into(), "1".into());
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest: d1,
                expected_refusal_code: FQUARRY_REF_439.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_439_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_439)
                    && obs_exit == FQUARRY_REF_439_EXIT,
                computed_values: cv,
            })
        }
        "ref-531-oracle-closure-unavailable" => {
            let state = OracleClosureState::Unavailable {
                closure: "oracle".to_string(),
                reason: "owner-gated crates/fquarry-oracles and pinned HiGHS/SciPy/fsci builds absent at M0 verifier slice".to_string(),
            };
            let (obs_code, obs_exit) = match check_oracle_closure_ready(&state) {
                Err(e) => (Some(e.code), e.exit_code),
                Ok(()) => (None, 0),
            };
            cv.insert("closure".into(), "oracle".into());
            cv.insert("counted_as_pass".into(), "false".into());
            cv.insert("counted_as_oracle_mismatch".into(), "false".into());
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest: blake3_wire_digest(b"oracle-closure-unavailable-pre-dispatch"),
                expected_refusal_code: FQUARRY_REF_531.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_531_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_531)
                    && obs_exit == FQUARRY_REF_531_EXIT,
                computed_values: cv,
            })
        }
        "ref-530-oracle-pin-mismatch" => {
            let state = OracleClosureState::PinOrFeatureMismatch {
                closure: "oracle".to_string(),
                expected_pin: "fsci-stats=0.5.1".to_string(),
                observed_pin: "fsci-stats=0.5.0-unpinned".to_string(),
            };
            let (obs_code, obs_exit) = match check_oracle_closure_ready(&state) {
                Err(e) => (Some(e.code), e.exit_code),
                Ok(()) => (None, 0),
            };
            cv.insert("closure".into(), "oracle".into());
            cv.insert("counted_as_pass".into(), "false".into());
            cv.insert("counted_as_oracle_mismatch".into(), "false".into());
            Ok(IntNumControlReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                control_id: control_id.into(),
                synthetic: true,
                fixture_digest: blake3_wire_digest(b"oracle-closure-pin-mismatch-pre-dispatch"),
                expected_refusal_code: FQUARRY_REF_530.into(),
                observed_refusal_code: obs_code.clone(),
                expected_exit_code: FQUARRY_REF_530_EXIT,
                observed_exit_code: obs_exit,
                passed_as_expected: obs_code.as_deref() == Some(FQUARRY_REF_530)
                    && obs_exit == FQUARRY_REF_530_EXIT,
                computed_values: cv,
            })
        }
        other => Err(IntNumRefusal::proof_failed(format!(
            "unknown INT-NUM-001 control `{other}`"
        ))),
    }
}

/// Execute one named control independently from `<fixtures_dir>`.
pub fn run_control(
    fixtures_dir: &Path,
    control_id: &str,
) -> Result<IntNumControlReport, IntNumRefusal> {
    let mut loaded: BTreeMap<String, String> = BTreeMap::new();
    for step_id in INT_NUM_001_STEP_IDS {
        let path = fixtures_dir.join(format!("{step_id}.toml"));
        if let Ok(raw) = fs::read_to_string(&path) {
            loaded.insert(step_id.to_string(), raw);
        }
    }
    let refs: BTreeMap<&str, &str> = loaded
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    run_control_from_map(&refs, control_id)
}

// ============================================================================
// BD-013 Stage Registration & Registered Entry Point (`BuiltinIntNum001V1`)
// ============================================================================

/// Pinned offline inputs for `RegisteredEntryPoint::BuiltinIntNum001V1` (53 frozen fixtures).
pub fn int_num_001_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_INT_NUM_001_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: (*step_id).to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Digest of the registered control roster names (used solely in `OperatingCharacteristic::Deterministic`).
pub fn int_num_001_mutated_controls_digest() -> WireDigest {
    let payload = to_jcs_bytes(&INT_NUM_001_CONTROLS, VERIFY_BUDGET)
        .expect("INT-NUM-001 control roster serializes cleanly");
    blake3_wire_digest(&payload)
}

/// Execute all 7 registered controls from `fixture_map` and return one canonical JCS `OutputDigest`
/// per executed `IntNumControlReport`. Fails closed if any control returns `passed_as_expected == false`.
pub fn evaluate_int_num_001_controls_from_map(
    fixture_map: &BTreeMap<&str, &str>,
) -> Result<Vec<OutputDigest>, IntNumRefusal> {
    let mut outputs = Vec::with_capacity(INT_NUM_001_CONTROLS.len());
    for ctrl_id in INT_NUM_001_CONTROLS {
        let report = run_control_from_map(fixture_map, ctrl_id)?;
        if !report.passed_as_expected {
            return Err(IntNumRefusal::proof_failed(format!(
                "INT-NUM-001 control `{ctrl_id}` failed to behave as expected: expected {} (exit {}), observed {:?} (exit {})",
                report.expected_refusal_code,
                report.expected_exit_code,
                report.observed_refusal_code,
                report.observed_exit_code
            )));
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET)
            .map_err(|e| IntNumRefusal::proof_failed(format!("jcs encode `{ctrl_id}`: {e}")))?;
        outputs.push(OutputDigest {
            name: ctrl_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }
    Ok(outputs)
}

/// Evaluate all 53 verifier-side fixtures, Part P serial-reference disposition, AND all 7
/// registered controls from `fixture_map`, emitting 61 canonical JCS `OutputDigest` entries.
pub fn evaluate_int_num_001_outputs_from_map(
    fixture_map: &BTreeMap<&str, &str>,
) -> Result<Vec<OutputDigest>, IntNumRefusal> {
    let mut outputs =
        Vec::with_capacity(INT_NUM_001_STEP_IDS.len() + 1 + INT_NUM_001_CONTROLS.len());
    for step_id in INT_NUM_001_STEP_IDS {
        let raw = fixture_map.get(step_id).copied().ok_or_else(|| {
            IntNumRefusal::roster_violation(format!("missing INT-NUM-001 fixture `{step_id}`"))
        })?;
        let report = evaluate_fixture_str(raw)?;
        if report.step_id != step_id {
            return Err(IntNumRefusal::proof_failed(format!(
                "fixture step_id `{}` != expected `{step_id}`",
                report.step_id
            )));
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET)
            .map_err(|e| IntNumRefusal::proof_failed(format!("jcs encode `{step_id}`: {e}")))?;
        outputs.push(OutputDigest {
            name: step_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }
    let part_p = part_p_m0_serial_disposition();
    let part_p_jcs = to_jcs_bytes(&part_p, VERIFY_BUDGET)
        .map_err(|e| IntNumRefusal::proof_failed(format!("jcs encode part_p: {e}")))?;
    outputs.push(OutputDigest {
        name: part_p.step_id,
        digest: blake3_wire_digest(&part_p_jcs),
    });
    outputs.extend(evaluate_int_num_001_controls_from_map(fixture_map)?);
    Ok(outputs)
}

/// Evaluate all 53 pinned fixtures, Part P disposition, and all 7 executed controls (61 outputs).
pub fn int_num_001_expected_outputs() -> Result<Vec<OutputDigest>, IntNumRefusal> {
    let fixture_map: BTreeMap<&str, &str> = PINNED_INT_NUM_001_FIXTURES.iter().copied().collect();
    evaluate_int_num_001_outputs_from_map(&fixture_map)
}

/// Registered offline verifier entry point for `RegisteredEntryPoint::BuiltinIntNum001V1`
/// (BD-013 / BD-021.15 verifier-side slice).
///
/// Re-checks every pinned fixture input digest (no missing, duplicate, or unregistered inputs),
/// recomputes all 53 Parts Z/T/S/R/C/Q cases from first principles (zero floats), emits the M0
/// Part P serial-reference disposition, executes all 7 mutated & refusal controls, and returns all
/// 61 canonical JCS `OutputDigest` entries.
pub fn rerun_int_num_001_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    if argv.len() != 2 || argv[0] != "--cut" || argv[1] != INT_NUM_001_CUT {
        return Err(VerifyFailure::DisallowedArgument {
            arg: argv.join(" "),
        });
    }
    let expected_inputs = int_num_001_pinned_inputs();
    if inputs.len() != expected_inputs.len() {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "INT-NUM-001 expects {} pinned fixture inputs, found {}",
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
                detail: format!("INT-NUM-001 input `{}` must be ProtocolControl", inp.name),
            });
        }
        let Some(exp_digest) = expected_map.get(inp.name.as_str()) else {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("unregistered INT-NUM-001 input `{}`", inp.name),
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
    int_num_001_expected_outputs().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })
}
