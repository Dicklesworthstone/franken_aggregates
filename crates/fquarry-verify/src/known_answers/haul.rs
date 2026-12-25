//! GATE-HAUL-01 M0 known-answer battery (`HAUL-01..24`, 24/24 legal-payload outcomes).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier oracle (WP-10 / BD-021.09 / `fq-xuq`,
//! plan §20.4, §20.6, §20.8, ADJ-X4-1, ADJ-R1-1). Keeps `fquarry-verify`'s TCB free of
//! `fquarry-core` and external TOML parsers (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Types defined here (`AxleKind`, `TruckConfig`, `WeightRuleRevision`, `RoadRouteAssessment`,
//! `AvailableToPromise`, etc.) are fixture-local verifier mirrors of §20.4 only; they are never
//! production `fquarry-market::routing` types (BD-034, M1).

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

/// Canonical gate identifier for M0 haul known answers (§20.8, §45.3).
pub const GATE_HAUL_01_ID: &str = "GATE-HAUL-01";
/// Canonical step-roster identifier for `GATE-HAUL-01`.
pub const GATE_HAUL_01_ROSTER_ID: &str = "gate-haul-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-HAUL-01`.
pub const GATE_HAUL_01_CUT: &str = "m0-gate-haul-01-cut-001";
/// Fixture schema version string.
pub const HAUL_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_haul_01.fixture.v1";

/// Ordinary federal Interstate single-axle limit (lb; 23 CFR 658.17, E680, E811).
pub const FEDERAL_SINGLE_AXLE_CAP_LB: u64 = 20_000;
/// Ordinary federal Interstate tandem-axle limit (lb; 23 CFR 658.17(c), E680, E811).
pub const FEDERAL_TANDEM_CAP_LB: u64 = 34_000;
/// Ordinary federal Interstate overall gross limit (lb; 23 CFR 658.17(b), E680, E811).
pub const FEDERAL_GROSS_CAP_LB: u64 = 80_000;
/// Minimum outer span (ft) for the 23 CFR 658.17(e) consecutive-tandem exception.
pub const TANDEM_EXCEPTION_MIN_SPAN_FT: u64 = 36;
/// Permitted combined load (lb) for two consecutive tandems under 23 CFR 658.17(e).
pub const TANDEM_EXCEPTION_GROSS_LB: u64 = 68_000;
/// Pounds per U.S. short ton (exact).
pub const POUNDS_PER_SHORT_TON: u64 = 2_000;
/// Exact numerator of metric tonnes per short ton (NIST international pound: 45,359,237 / 50,000,000).
pub const METRIC_TONNES_PER_SHORT_TON_NUM: i128 = 45_359_237;
/// Exact denominator of metric tonnes per short ton.
pub const METRIC_TONNES_PER_SHORT_TON_DEN: u128 = 50_000_000;

/// App. I.3 refusal codes and exits used by `GATE-HAUL-01` (verified against `registries/refusals.toml`).
pub const FQUARRY_REF_102: &str = "FQUARRY-REF-102";
pub const FQUARRY_REF_102_EXIT: u8 = 3;
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_304: &str = "FQUARRY-REF-304";
pub const FQUARRY_REF_304_EXIT: u8 = 6;
pub const FQUARRY_REF_432: &str = "FQUARRY-REF-432";
pub const FQUARRY_REF_432_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_444: &str = "FQUARRY-REF-444";
pub const FQUARRY_REF_444_EXIT: u8 = 4;
pub const FQUARRY_REF_453: &str = "FQUARRY-REF-453";
pub const FQUARRY_REF_453_EXIT: u8 = 4;
pub const FQUARRY_REF_454: &str = "FQUARRY-REF-454";
pub const FQUARRY_REF_454_EXIT: u8 = 3;
pub const FQUARRY_REF_870: &str = "FQUARRY-REF-870";
pub const FQUARRY_REF_870_EXIT: u8 = 3;

/// Registered refusal-code/exit pairs required by BD-021.09 outline step 5.
pub const REGISTERED_HAUL_REFUSALS: [(&str, u8); 7] = [
    (FQUARRY_REF_304, FQUARRY_REF_304_EXIT),
    (FQUARRY_REF_432, FQUARRY_REF_432_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_444, FQUARRY_REF_444_EXIT),
    (FQUARRY_REF_453, FQUARRY_REF_453_EXIT),
    (FQUARRY_REF_454, FQUARRY_REF_454_EXIT),
    (FQUARRY_REF_870, FQUARRY_REF_870_EXIT),
];

/// Exact 24-case stage roster step IDs in canonical order (`HAUL-01..24`).
pub const GATE_HAUL_01_STEP_IDS: [&str; 24] = [
    "haul-01", "haul-02", "haul-03", "haul-04", "haul-05", "haul-06", "haul-07", "haul-08",
    "haul-09", "haul-10", "haul-11", "haul-12", "haul-13", "haul-14", "haul-15", "haul-16",
    "haul-17", "haul-18", "haul-19", "haul-20", "haul-21", "haul-22", "haul-23", "haul-24",
];

/// Exact 24-case IDs in canonical order.
pub const GATE_HAUL_01_CASE_IDS: [&str; 24] = [
    "HAUL-01", "HAUL-02", "HAUL-03", "HAUL-04", "HAUL-05", "HAUL-06", "HAUL-07", "HAUL-08",
    "HAUL-09", "HAUL-10", "HAUL-11", "HAUL-12", "HAUL-13", "HAUL-14", "HAUL-15", "HAUL-16",
    "HAUL-17", "HAUL-18", "HAUL-19", "HAUL-20", "HAUL-21", "HAUL-22", "HAUL-23", "HAUL-24",
];

/// Six registered mutated controls bound into `OperatingCharacteristic::Deterministic` (AC #2).
pub const GATE_HAUL_01_MUTATED_CONTROLS: [&str; 6] = [
    "haul-02", "haul-04", "haul-06", "haul-08", "haul-09", "haul-15",
];

/// Required §20.8 category coverage across the 24-case roster.
pub const GATE_HAUL_01_REQUIRED_CATEGORIES: [&str; 9] = [
    "axle_bridge_parity",
    "payload_and_moisture",
    "payload_and_fail_closed",
    "grandfather_permit_scope",
    "postings",
    "last_mile_turns",
    "one_way_return",
    "lot_release",
    "unavailable_service",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateHaul01V1`.
pub const PINNED_GATE_HAUL_01_FIXTURES: [(&str, &str); 24] = [
    (
        "haul-01",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-01.toml"),
    ),
    (
        "haul-02",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-02.toml"),
    ),
    (
        "haul-03",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-03.toml"),
    ),
    (
        "haul-04",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-04.toml"),
    ),
    (
        "haul-05",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-05.toml"),
    ),
    (
        "haul-06",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-06.toml"),
    ),
    (
        "haul-07",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-07.toml"),
    ),
    (
        "haul-08",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-08.toml"),
    ),
    (
        "haul-09",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-09.toml"),
    ),
    (
        "haul-10",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-10.toml"),
    ),
    (
        "haul-11",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-11.toml"),
    ),
    (
        "haul-12",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-12.toml"),
    ),
    (
        "haul-13",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-13.toml"),
    ),
    (
        "haul-14",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-14.toml"),
    ),
    (
        "haul-15",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-15.toml"),
    ),
    (
        "haul-16",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-16.toml"),
    ),
    (
        "haul-17",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-17.toml"),
    ),
    (
        "haul-18",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-18.toml"),
    ),
    (
        "haul-19",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-19.toml"),
    ),
    (
        "haul-20",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-20.toml"),
    ),
    (
        "haul-21",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-21.toml"),
    ),
    (
        "haul-22",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-22.toml"),
    ),
    (
        "haul-23",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-23.toml"),
    ),
    (
        "haul-24",
        include_str!("../../fixtures/known_answers/gate-haul-01/haul-24.toml"),
    ),
];

// ============================================================================
// 1. Typed refusal / error carrier
// ============================================================================

/// Typed battery refusal carrying its registered App. I.3 refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaulRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl HaulRefusal {
    pub fn new(code: impl Into<String>, exit_code: u8, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            exit_code,
            detail: detail.into(),
        }
    }

    pub fn route_breach(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_432, FQUARRY_REF_432_EXIT, detail)
    }

    pub fn unresolved_lot(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_444, FQUARRY_REF_444_EXIT, detail)
    }

    pub fn unresolved_metadata(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_453, FQUARRY_REF_453_EXIT, detail)
    }

    pub fn priced_forbidden_edge(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_454, FQUARRY_REF_454_EXIT, detail)
    }

    pub fn stock_conflict(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_304, FQUARRY_REF_304_EXIT, detail)
    }

    pub fn source_approval_invalid(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_870, FQUARRY_REF_870_EXIT, detail)
    }

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_439, FQUARRY_REF_439_EXIT, detail)
    }

    pub fn invalid_basis_or_ratio(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_104, FQUARRY_REF_104_EXIT, detail)
    }

    pub fn invalid_unit_or_axis(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_102, FQUARRY_REF_102_EXIT, detail)
    }
}

impl fmt::Display for HaulRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for HaulRefusal {}

// ============================================================================
// 2. Exact rational arithmetic and mass/unit conversions (zero floats)
// ============================================================================

/// Canonical reduced exact rational `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExactRatio {
    num: i128,
    den: u128,
}

impl ExactRatio {
    /// Construct a reduced canonical rational; refuses zero denominator with `FQUARRY-REF-104`.
    pub fn new(num: i128, den: i128) -> Result<Self, HaulRefusal> {
        if den == 0 {
            return Err(HaulRefusal::invalid_basis_or_ratio(
                "ExactRatio denominator must be non-zero",
            ));
        }
        let (signed_num, unsigned_den) = if den < 0 {
            let neg_num = num.checked_neg().ok_or_else(|| {
                HaulRefusal::invalid_basis_or_ratio("ExactRatio numerator overflow")
            })?;
            let pos_den = den.unsigned_abs();
            (neg_num, pos_den)
        } else {
            (num, den.unsigned_abs())
        };
        if signed_num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let g = gcd_u128(signed_num.unsigned_abs(), unsigned_den);
        let reduced_abs = signed_num.unsigned_abs() / g;
        let reduced_den = unsigned_den / g;
        let reduced_num = if signed_num < 0 {
            -(i128::try_from(reduced_abs).map_err(|_| {
                HaulRefusal::invalid_basis_or_ratio("ExactRatio reduced numerator overflow")
            })?)
        } else {
            i128::try_from(reduced_abs).map_err(|_| {
                HaulRefusal::invalid_basis_or_ratio("ExactRatio reduced numerator overflow")
            })?
        };
        Ok(Self {
            num: reduced_num,
            den: reduced_den,
        })
    }

    pub const fn from_int(n: i128) -> Self {
        Self { num: n, den: 1 }
    }

    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    pub const fn one() -> Self {
        Self { num: 1, den: 1 }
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

    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    pub fn checked_abs(self) -> Result<Self, HaulRefusal> {
        let n = self
            .num
            .checked_abs()
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio abs overflow"))?;
        Ok(Self {
            num: n,
            den: self.den,
        })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, HaulRefusal> {
        let g = gcd_u128(self.den, rhs.den);
        let lhs_scale = i128::try_from(rhs.den / g)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio add scale overflow"))?;
        let rhs_scale = i128::try_from(self.den / g)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio add scale overflow"))?;
        let a = self
            .num
            .checked_mul(lhs_scale)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio add lhs overflow"))?;
        let b = rhs
            .num
            .checked_mul(rhs_scale)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio add rhs overflow"))?;
        let num = a
            .checked_add(b)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio add sum overflow"))?;
        let den = (self.den / g)
            .checked_mul(rhs.den)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio add den overflow"))?;
        let den_i128 = i128::try_from(den)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio add den i128 overflow"))?;
        Self::new(num, den_i128)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, HaulRefusal> {
        let neg = rhs
            .num
            .checked_neg()
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio sub neg overflow"))?;
        self.checked_add(Self {
            num: neg,
            den: rhs.den,
        })
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, HaulRefusal> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Self::zero());
        }
        // Cross-cancel before multiplying to keep intermediate integers small.
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den);
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den);
        let n1 = self.num
            / i128::try_from(g1)
                .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio mul g1 overflow"))?;
        let n2 = rhs.num
            / i128::try_from(g2)
                .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio mul g2 overflow"))?;
        let d1 = self.den / g2;
        let d2 = rhs.den / g1;
        let num = n1
            .checked_mul(n2)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio mul num overflow"))?;
        let den = d1
            .checked_mul(d2)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio mul den overflow"))?;
        let den_i128 = i128::try_from(den)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio mul den i128 overflow"))?;
        Self::new(num, den_i128)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, HaulRefusal> {
        if rhs.num == 0 {
            return Err(HaulRefusal::invalid_basis_or_ratio(
                "ExactRatio division by zero",
            ));
        }
        let den_i128 = i128::try_from(rhs.den)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio div den overflow"))?;
        let recip = Self::new(den_i128, rhs.num)?;
        self.checked_mul(recip)
    }

    /// Exact floor division as `i128` (`floor(num / den)`).
    pub fn floor_i128(self) -> i128 {
        let den = self.den as i128;
        self.num.div_euclid(den)
    }

    /// Exact ceiling division as `i128` (`ceil(num / den)`).
    pub fn ceil_i128(self) -> Result<i128, HaulRefusal> {
        let den = i128::try_from(self.den)
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("ExactRatio ceil den overflow"))?;
        let q = self.num.div_euclid(den);
        let r = self.num.rem_euclid(den);
        if r == 0 {
            Ok(q)
        } else {
            q.checked_add(1)
                .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("ExactRatio ceil overflow"))
        }
    }

    /// Canonical wire string representation `{"num":"...","den":"..."}` as a tuple of strings.
    pub fn canonical_pair(self) -> (String, String) {
        (self.num.to_string(), self.den.to_string())
    }
}

impl Ord for ExactRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.den == other.den {
            return self.num.cmp(&other.num);
        }
        // Use exact wide 256-bit cross-product comparison to prevent i128 overflow.
        match (self.num.signum(), other.num.signum()) {
            (a, b) if a != b => a.cmp(&b),
            (0, 0) => Ordering::Equal,
            (s, _) => {
                let lhs = mul_u128_wide(self.num.unsigned_abs(), other.den);
                let rhs = mul_u128_wide(other.num.unsigned_abs(), self.den);
                if s > 0 { lhs.cmp(&rhs) } else { rhs.cmp(&lhs) }
            }
        }
    }
}

impl PartialOrd for ExactRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ExactRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn mul_u128_wide(a: u128, b: u128) -> (u128, u128) {
    let a_lo = a as u64 as u128;
    let a_hi = a >> 64;
    let b_lo = b as u64 as u128;
    let b_hi = b >> 64;

    let p0 = a_lo * b_lo;
    let p1 = a_lo * b_hi;
    let p2 = a_hi * b_lo;
    let p3 = a_hi * b_hi;

    let mid1 = (p0 >> 64) + (p1 as u64 as u128) + (p2 as u64 as u128);
    let lo = (p0 & u64::MAX as u128) | ((mid1 & u64::MAX as u128) << 64);
    let hi = p3 + (p1 >> 64) + (p2 >> 64) + (mid1 >> 64);
    (hi, lo)
}

/// Exact integer pounds (`lb`) for FHWA weight limits and scale observations.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Pounds(pub u64);

impl Pounds {
    pub const fn new(lb: u64) -> Self {
        Self(lb)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub const fn as_ratio(self) -> ExactRatio {
        ExactRatio::from_int(self.0 as i128)
    }

    /// Convert exact pounds to exact U.S. short tons (`lb / 2,000`).
    pub fn to_short_tons(self) -> Result<ExactRatio, HaulRefusal> {
        ExactRatio::new(self.0 as i128, POUNDS_PER_SHORT_TON as i128)
    }

    /// Convert exact pounds to exact metric tonnes (`lb * 45,359,237 / 100,000,000,000`).
    pub fn to_metric_tonnes(self) -> Result<ExactRatio, HaulRefusal> {
        let st = self.to_short_tons()?;
        short_tons_to_metric_tonnes(st)
    }

    /// Convert an exact short-ton rational back to exact integer pounds if integral.
    pub fn from_short_tons_exact(st: ExactRatio) -> Result<Self, HaulRefusal> {
        let lb = st.checked_mul(ExactRatio::from_int(POUNDS_PER_SHORT_TON as i128))?;
        if lb.den() != 1 || lb.num() < 0 {
            return Err(HaulRefusal::invalid_unit_or_axis(format!(
                "short tons {st} does not convert to non-negative integer pounds ({lb})"
            )));
        }
        let val = u64::try_from(lb.num()).map_err(|_| {
            HaulRefusal::invalid_unit_or_axis(format!("pounds overflow: {}", lb.num()))
        })?;
        Ok(Self(val))
    }

    /// Convert an exact metric-tonne rational back to exact integer pounds if integral.
    pub fn from_metric_tonnes_exact(tonnes: ExactRatio) -> Result<Self, HaulRefusal> {
        let st = metric_tonnes_to_short_tons(tonnes)?;
        Self::from_short_tons_exact(st)
    }
}

impl fmt::Display for Pounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} lb", self.0)
    }
}

/// Convert exact short tons to exact metric tonnes (`st * 45,359,237 / 50,000,000`).
pub fn short_tons_to_metric_tonnes(st: ExactRatio) -> Result<ExactRatio, HaulRefusal> {
    let factor = ExactRatio::new(
        METRIC_TONNES_PER_SHORT_TON_NUM,
        METRIC_TONNES_PER_SHORT_TON_DEN as i128,
    )?;
    st.checked_mul(factor)
}

/// Convert exact metric tonnes to exact short tons (`t * 50,000,000 / 45,359,237`).
pub fn metric_tonnes_to_short_tons(tonnes: ExactRatio) -> Result<ExactRatio, HaulRefusal> {
    let factor = ExactRatio::new(
        METRIC_TONNES_PER_SHORT_TON_DEN as i128,
        METRIC_TONNES_PER_SHORT_TON_NUM,
    )?;
    tonnes.checked_mul(factor)
}

/// Exact paired wet/dry/water mass conservation record (`§9.4`, `§20.4`, `INV-P9`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MassBasisPair {
    pub wet_st: ExactRatio,
    pub dry_st: ExactRatio,
    pub water_st: ExactRatio,
    pub wet_moisture: ExactRatio,
}

impl MassBasisPair {
    /// Construct from wet short tons and wet-basis moisture fraction `m in [0, 1)`.
    pub fn from_wet_st(wet_st: ExactRatio, wet_moisture: ExactRatio) -> Result<Self, HaulRefusal> {
        if wet_st.is_negative() {
            return Err(HaulRefusal::invalid_unit_or_axis(
                "wet short tons cannot be negative",
            ));
        }
        if wet_moisture.is_negative() || wet_moisture >= ExactRatio::one() {
            return Err(HaulRefusal::invalid_unit_or_axis(format!(
                "wet-basis moisture {wet_moisture} must lie in [0, 1)"
            )));
        }
        let dry_frac = ExactRatio::one().checked_sub(wet_moisture)?;
        let dry_st = wet_st.checked_mul(dry_frac)?;
        let water_st = wet_st.checked_mul(wet_moisture)?;
        let sum = dry_st.checked_add(water_st)?;
        if sum != wet_st {
            return Err(HaulRefusal::proof_failed(
                "INV-P9 dry + water mass conservation failed",
            ));
        }
        Ok(Self {
            wet_st,
            dry_st,
            water_st,
            wet_moisture,
        })
    }

    /// Reconstruct from dry short tons and wet-basis moisture fraction `m in [0, 1)`.
    pub fn from_dry_st(dry_st: ExactRatio, wet_moisture: ExactRatio) -> Result<Self, HaulRefusal> {
        if dry_st.is_negative() {
            return Err(HaulRefusal::invalid_unit_or_axis(
                "dry short tons cannot be negative",
            ));
        }
        if wet_moisture.is_negative() || wet_moisture >= ExactRatio::one() {
            return Err(HaulRefusal::invalid_unit_or_axis(format!(
                "wet-basis moisture {wet_moisture} must lie in [0, 1)"
            )));
        }
        let dry_frac = ExactRatio::one().checked_sub(wet_moisture)?;
        let wet_st = dry_st.checked_div(dry_frac)?;
        Self::from_wet_st(wet_st, wet_moisture)
    }

    /// Convert to exact metric-tonne wet/dry/water triple.
    pub fn to_metric_tonnes(self) -> Result<(ExactRatio, ExactRatio, ExactRatio), HaulRefusal> {
        Ok((
            short_tons_to_metric_tonnes(self.wet_st)?,
            short_tons_to_metric_tonnes(self.dry_st)?,
            short_tons_to_metric_tonnes(self.water_st)?,
        ))
    }
}

// ============================================================================
// 3. FHWA Bridge Formula B, axle groups, tandem exception, and payload math
// ============================================================================

/// Exact unrounded Federal Bridge Formula B:
/// `raw_bridge(N, L) = 500 * (L * N / (N - 1) + 12 * N + 36)` lb (`23 U.S.C. § 127`, `§20.4`).
pub fn raw_bridge(axle_count: usize, span_ft: ExactRatio) -> Result<ExactRatio, HaulRefusal> {
    if axle_count < 2 {
        return Err(HaulRefusal::invalid_unit_or_axis(format!(
            "bridge formula requires N >= 2 axles, got {axle_count}"
        )));
    }
    if !span_ft.is_positive() {
        return Err(HaulRefusal::invalid_unit_or_axis(format!(
            "bridge formula requires positive span L > 0 ft, got {span_ft}"
        )));
    }
    let n = ExactRatio::from_int(axle_count as i128);
    let n_minus_1 = ExactRatio::from_int((axle_count - 1) as i128);
    let term1 = span_ft.checked_mul(n)?.checked_div(n_minus_1)?;
    let term2 = ExactRatio::from_int(12i128 * (axle_count as i128) + 36);
    ExactRatio::from_int(500).checked_mul(term1.checked_add(term2)?)
}

/// Official FHWA Bridge Formula table value (`ADJ-R1-1`, `§20.4`):
/// rounds `raw_bridge(N, L)` to the nearest multiple of `500 lb` with exact ties
/// (`raw ≡ 250 mod 500`) rounded **down**.
///
/// Examples:
/// - `(3, 9 ft)`: `raw = 42,750` (exact tie) -> `42,500 lb` (rounds down)
/// - `(4, 20 ft)`: `raw = 166,000/3 = 55,333 1/3` -> `55,500 lb` (rounds up)
/// - `(5, 51 ft)`: `raw = 79,875` -> `80,000 lb`
pub fn bridge_table(axle_count: usize, span_ft: ExactRatio) -> Result<Pounds, HaulRefusal> {
    let raw = raw_bridge(axle_count, span_ft)?;
    let units = raw.checked_div(ExactRatio::from_int(500))?;
    let den = i128::try_from(units.den())
        .map_err(|_| HaulRefusal::invalid_basis_or_ratio("bridge_table den overflow"))?;
    let fl = units.num().div_euclid(den);
    let rem = units.num().rem_euclid(den);
    // Round UP iff rem / den > 1/2, i.e., 2 * rem > den. Exact tie (2 * rem == den) rounds DOWN.
    let twice_rem = rem
        .checked_mul(2)
        .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("bridge_table tie check overflow"))?;
    let rounded_units = if twice_rem > den {
        fl.checked_add(1)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("bridge_table unit overflow"))?
    } else {
        fl
    };
    let lb = rounded_units
        .checked_mul(500)
        .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("bridge_table lb overflow"))?;
    let lb_u64 = u64::try_from(lb)
        .map_err(|_| HaulRefusal::invalid_basis_or_ratio("bridge_table u64 overflow"))?;
    Ok(Pounds(lb_u64))
}

/// Exact tandem lower spacing threshold: `40 in = 10/3 ft` (exclusive).
pub fn tandem_min_span_ft() -> ExactRatio {
    ExactRatio::new(10, 3).expect("10/3 is valid")
}

/// Exact tandem upper spacing threshold: `96 in = 8 ft` (inclusive).
pub const fn tandem_max_span_ft() -> ExactRatio {
    ExactRatio::from_int(8)
}

/// Axles within `40 in` (`10/3 ft`) count as a single axle (`<= 20,000 lb`; 23 CFR 658.5, 658.17(c)).
pub fn is_close_single_pair(spacing_ft: ExactRatio) -> bool {
    spacing_ft <= tandem_min_span_ft()
}

/// Two or more consecutive axles that span `> 40 in` and `<= 96 in` are a tandem (`<= 34,000 lb`; 23 CFR 658.5,
/// 658.17(d)). Three axles within 96 in are one too, whatever the bridge formula gives for them.
pub fn is_tandem_spacing(spacing_ft: ExactRatio) -> bool {
    spacing_ft > tandem_min_span_ft() && spacing_ft <= tandem_max_span_ft()
}

/// Consecutive axle group `first_axle..=last_axle` derived from adjacent spacings (`§20.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxleGroup {
    pub first_axle: usize,
    pub last_axle: usize,
    pub axle_count: usize,
    pub span_ft: ExactRatio,
    pub load_lb: u64,
}

/// Build all consecutive axle groups `0 <= i < j < N` with `L_{i,j} = Σ_{k=i}^{j-1} spacing_k`.
pub fn enumerate_axle_groups(
    spacings_ft: &[ExactRatio],
    loads_lb: &[u64],
) -> Result<Vec<AxleGroup>, HaulRefusal> {
    let n = loads_lb.len();
    if n < 2 {
        return Err(HaulRefusal::invalid_unit_or_axis(format!(
            "axle group enumeration requires at least 2 axles, got {n}"
        )));
    }
    if spacings_ft.len() + 1 != n {
        return Err(HaulRefusal::invalid_unit_or_axis(format!(
            "expected {} adjacent spacings for {} axles, got {}",
            n - 1,
            n,
            spacings_ft.len()
        )));
    }
    for (idx, &sp) in spacings_ft.iter().enumerate() {
        if !sp.is_positive() {
            return Err(HaulRefusal::invalid_unit_or_axis(format!(
                "axle spacing at index {idx} must be positive, got {sp}"
            )));
        }
    }
    let mut groups = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        let mut span = ExactRatio::zero();
        let mut load = loads_lb[i];
        for j in (i + 1)..n {
            span = span.checked_add(spacings_ft[j - 1])?;
            load = load
                .checked_add(loads_lb[j])
                .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("axle group load overflow"))?;
            groups.push(AxleGroup {
                first_axle: i,
                last_axle: j,
                axle_count: j - i + 1,
                span_ft: span,
                load_lb: load,
            });
        }
    }
    Ok(groups)
}

/// 23 CFR 658.17(e) consecutive-tandem exception predicate for the 4-axle group `start..=start+3`.
///
/// Permits `68,000 lb` combined load iff:
/// 1. `(start, start+1)` is a tandem (`40 in < s0 <= 96 in`) carrying `<= 34,000 lb`;
/// 2. `(start+2, start+3)` is a tandem (`40 in < s2 <= 96 in`) carrying `<= 34,000 lb`;
/// 3. Overall outer span `s0 + s1 + s2 >= 36 ft`.
pub fn qualifies_consecutive_tandem_exception(
    spacings_ft: &[ExactRatio],
    loads_lb: &[u64],
    start: usize,
) -> Result<bool, HaulRefusal> {
    if start + 4 > loads_lb.len() || start + 3 > spacings_ft.len() {
        return Ok(false);
    }
    let s0 = spacings_ft[start];
    let s1 = spacings_ft[start + 1];
    let s2 = spacings_ft[start + 2];
    if !is_tandem_spacing(s0) || !is_tandem_spacing(s2) {
        return Ok(false);
    }
    let tandem_1 = loads_lb[start]
        .checked_add(loads_lb[start + 1])
        .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("tandem 1 load overflow"))?;
    let tandem_2 = loads_lb[start + 2]
        .checked_add(loads_lb[start + 3])
        .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("tandem 2 load overflow"))?;
    if tandem_1 > FEDERAL_TANDEM_CAP_LB || tandem_2 > FEDERAL_TANDEM_CAP_LB {
        return Ok(false);
    }
    let outer_span = s0.checked_add(s1)?.checked_add(s2)?;
    Ok(outer_span >= ExactRatio::from_int(TANDEM_EXCEPTION_MIN_SPAN_FT as i128))
}

/// Limiting constraint on binding payload (`§20.4`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadLimitingFactor {
    Weight,
    Cube,
    Tied,
}

impl PayloadLimitingFactor {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Weight => "weight",
            Self::Cube => "cube",
            Self::Tied => "tied",
        }
    }
}

/// Binding wet/dry payload calculation result (`§20.4`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayloadAssessment {
    pub weight_limit_wet_st: ExactRatio,
    pub cube_limit_wet_st: ExactRatio,
    pub binding_pair: MassBasisPair,
    pub weight_only_dry_st: ExactRatio,
    pub dry_delta_vs_weight_limited: ExactRatio,
    pub limiting_factor: PayloadLimitingFactor,
}

/// Compute exact binding payload (`§20.4`):
/// `min((max_legal_gross_lb - tare_lb) / 2,000, volume_limit_cy * loose_wet_bulk_density_st_per_cy)`
/// returning the exact `MassBasisPair` (wet, dry, water) and relative dry-payload change vs weight limit.
pub fn binding_payload(
    max_legal_gross_lb: Pounds,
    tare_lb: Pounds,
    volume_limit_cy: ExactRatio,
    loose_wet_bulk_density_st_per_cy: ExactRatio,
    wet_moisture: ExactRatio,
) -> Result<PayloadAssessment, HaulRefusal> {
    if tare_lb > max_legal_gross_lb {
        return Err(HaulRefusal::route_breach(format!(
            "recorded tare {} exceeds allowable gross {}",
            tare_lb, max_legal_gross_lb
        )));
    }
    if !volume_limit_cy.is_positive() || !loose_wet_bulk_density_st_per_cy.is_positive() {
        return Err(HaulRefusal::invalid_unit_or_axis(
            "volume limit and loose wet bulk density must be strictly positive",
        ));
    }
    let net_lb = max_legal_gross_lb.as_u64() - tare_lb.as_u64();
    let weight_limit_wet_st = Pounds(net_lb).to_short_tons()?;
    let cube_limit_wet_st = volume_limit_cy.checked_mul(loose_wet_bulk_density_st_per_cy)?;

    let (binding_wet_st, limiting_factor) = match weight_limit_wet_st.cmp(&cube_limit_wet_st) {
        Ordering::Less => (weight_limit_wet_st, PayloadLimitingFactor::Weight),
        Ordering::Greater => (cube_limit_wet_st, PayloadLimitingFactor::Cube),
        Ordering::Equal => (weight_limit_wet_st, PayloadLimitingFactor::Tied),
    };

    let binding_pair = MassBasisPair::from_wet_st(binding_wet_st, wet_moisture)?;
    let weight_only_pair = MassBasisPair::from_wet_st(weight_limit_wet_st, wet_moisture)?;
    let dry_delta_vs_weight_limited = if weight_only_pair.dry_st.is_zero() {
        ExactRatio::zero()
    } else {
        binding_pair
            .dry_st
            .checked_div(weight_only_pair.dry_st)?
            .checked_sub(ExactRatio::one())?
    };

    Ok(PayloadAssessment {
        weight_limit_wet_st,
        cube_limit_wet_st,
        binding_pair,
        weight_only_dry_st: weight_only_pair.dry_st,
        dry_delta_vs_weight_limited,
        limiting_factor,
    })
}

/// Explicit integer-load quantization with exact remainder (`§20.4`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadQuantization {
    pub full_loads: u64,
    pub total_loads_ceil: u64,
    pub remainder_dry_st: ExactRatio,
}

/// Convert dry demand into integer truckloads with explicit rounding and remainder (`§20.4`).
pub fn quantize_dry_demand_to_loads(
    dry_demand_st: ExactRatio,
    binding_pair: &MassBasisPair,
) -> Result<LoadQuantization, HaulRefusal> {
    if dry_demand_st.is_negative() {
        return Err(HaulRefusal::invalid_unit_or_axis(
            "dry demand cannot be negative",
        ));
    }
    if !binding_pair.dry_st.is_positive() {
        return Err(HaulRefusal::route_breach(
            "binding dry payload per load must be positive",
        ));
    }
    let ratio = dry_demand_st.checked_div(binding_pair.dry_st)?;
    let full = u64::try_from(ratio.floor_i128())
        .map_err(|_| HaulRefusal::invalid_basis_or_ratio("full_loads overflow"))?;
    let total_ceil = u64::try_from(ratio.ceil_i128()?)
        .map_err(|_| HaulRefusal::invalid_basis_or_ratio("total_loads_ceil overflow"))?;
    let delivered_full = ExactRatio::from_int(full as i128).checked_mul(binding_pair.dry_st)?;
    let remainder_dry_st = dry_demand_st.checked_sub(delivered_full)?;
    Ok(LoadQuantization {
        full_loads: full,
        total_loads_ceil: total_ceil,
        remainder_dry_st,
    })
}

// ============================================================================
// 4. Fixture-local mirrors of §20.4 types and general route/service evaluator
// ============================================================================

/// Fixture-local mirror of §20.4 `AxleKind`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AxleKind {
    Steer,
    Fixed,
    SteerableLift,
    Tag,
}

impl AxleKind {
    pub fn parse(s: &str) -> Result<Self, HaulRefusal> {
        match s {
            "steer" => Ok(Self::Steer),
            "fixed" => Ok(Self::Fixed),
            "steerable_lift" => Ok(Self::SteerableLift),
            "tag" => Ok(Self::Tag),
            other => Err(HaulRefusal::invalid_unit_or_axis(format!(
                "unknown AxleKind `{other}`"
            ))),
        }
    }
}

/// Commodity divisibility class for 23 CFR 658.17(h) permit-scope gating.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommodityClass {
    DivisibleBulkStone,
    NondivisibleLoad,
}

impl CommodityClass {
    pub fn parse(s: &str) -> Result<Self, HaulRefusal> {
        match s {
            "divisible_bulk_stone" => Ok(Self::DivisibleBulkStone),
            "nondivisible_load" => Ok(Self::NondivisibleLoad),
            other => Err(HaulRefusal::invalid_unit_or_axis(format!(
                "unknown CommodityClass `{other}`"
            ))),
        }
    }
}

/// Permit scope for highway overweight permits (`§20.4`, 23 CFR 658.17(h)).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermitScope {
    None,
    DivisibleBulk,
    NondivisibleRestricted,
}

impl PermitScope {
    pub fn parse(s: &str) -> Result<Self, HaulRefusal> {
        match s {
            "none" => Ok(Self::None),
            "divisible_bulk" => Ok(Self::DivisibleBulk),
            "nondivisible_restricted" => Ok(Self::NondivisibleRestricted),
            other => Err(HaulRefusal::invalid_unit_or_axis(format!(
                "unknown PermitScope `{other}`"
            ))),
        }
    }
}

/// Permit reference attached to `TruckConfig::access_rights` (`§20.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermitRef {
    pub permit_id: String,
    pub scope: PermitScope,
    pub max_gross_lb: u64,
}

/// Fixture-local mirror of §20.4 `TruckConfig`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TruckConfig {
    pub vehicle_id: String,
    pub body: String,
    pub axle_layout_known: bool,
    pub axle_spacings_ft: Vec<ExactRatio>,
    pub axle_kinds: Vec<AxleKind>,
    pub gvwr_lb: u64,
    pub gawr_lb: Vec<u64>,
    pub tire_ratings_lb: Vec<u64>,
    pub tire_widths_in: Vec<ExactRatio>,
    pub tire_width_cap_lb_per_in: u64,
    pub tare_lb: u64,
    pub tare_axle_loads_lb: Vec<u64>,
    pub volume_limit_cy: ExactRatio,
    pub access_rights: Vec<PermitRef>,
}

/// Dated state grandfather rule (`§20.4`, `E682–E683`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrandfatherRule {
    pub rule_id: String,
    pub authority: String,
    pub effective_start: String,
    pub effective_end: String,
    pub max_gross_lb: u64,
    pub max_tandem_lb: u64,
    pub max_group_override_lb: u64,
}

impl GrandfatherRule {
    pub fn is_in_force(&self, ship_date: &str) -> bool {
        !self.rule_id.is_empty()
            && ship_date >= self.effective_start.as_str()
            && ship_date <= self.effective_end.as_str()
    }
}

/// Dated seasonal/bridge posting (`WeightRuleRevision::seasonal_posting`, `§20.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeasonalWeightOverride {
    pub max_gross_lb: u64,
    pub effective_start: String,
    pub effective_end: String,
}

impl SeasonalWeightOverride {
    pub fn is_active(&self, ship_date: &str) -> bool {
        self.max_gross_lb > 0
            && (self.effective_start.is_empty() || ship_date >= self.effective_start.as_str())
            && (self.effective_end.is_empty() || ship_date <= self.effective_end.as_str())
    }
}

/// Fixture-local mirror of §20.4 `WeightRuleRevision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeightRuleRevision {
    pub jurisdiction: String,
    pub road_class: String,
    pub scoped_segments: Vec<String>,
    pub known: bool,
    pub seasonal_posting: Option<SeasonalWeightOverride>,
    pub grandfather_rule: Option<GrandfatherRule>,
    pub authority: String,
}

/// Directed route segment evaluated independently (conjunction over segments, order-invariant).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteSegment {
    pub segment_id: String,
    pub direction_allowed: bool,
    pub weight_rule_known: bool,
    pub posting: Option<SeasonalWeightOverride>,
    pub turn_gate_ok: bool,
}

/// Fixture-local mirror of §20.4 `AvailableToPromise`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AvailableToPromise {
    Immediate {
        reclaim_ref: String,
        lot_release_ref: String,
    },
    Conditional {
        promise_ref: String,
    },
    Unavailable {
        shortage_ref: String,
    },
}

impl AvailableToPromise {
    pub const fn state_str(&self) -> &'static str {
        match self {
            Self::Immediate { .. } => "immediate",
            Self::Conditional { .. } => "conditional",
            Self::Unavailable { .. } => "unavailable",
        }
    }

    pub fn shortage_ref(&self) -> Option<&str> {
        match self {
            Self::Unavailable { shortage_ref } => Some(shortage_ref.as_str()),
            _ => None,
        }
    }
}

/// Lot qualification and reservation state for `HAUL-20..22`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LotQualification {
    pub lot_id: String,
    pub source_approval_valid: bool,
    pub product_use_approved: bool,
    pub lot_released: bool,
    pub assay_pending: bool,
    pub available_loads: u64,
    pub requested_releases: u64,
    pub reservation_version: String,
}

/// Yard load-out slot state for `HAUL-23`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct YardServiceWindow {
    pub slot_id: String,
    pub capacity_loads: u64,
    pub reserved_loads: u64,
}

/// Outcome class for a `GATE-HAUL-01` feasibility evaluation.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HaulOutcomeClass {
    Legal,
    Refused,
    Hold,
    Unproved,
    Unavailable,
    DetourFeasible,
    AlternateGateFeasible,
}

impl HaulOutcomeClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Legal => "legal",
            Self::Refused => "refused",
            Self::Hold => "hold",
            Self::Unproved => "unproved",
            Self::Unavailable => "unavailable",
            Self::DetourFeasible => "detour_feasible",
            Self::AlternateGateFeasible => "alternate_gate_feasible",
        }
    }

    pub fn parse(s: &str) -> Result<Self, HaulRefusal> {
        match s {
            "legal" => Ok(Self::Legal),
            "refused" => Ok(Self::Refused),
            "hold" => Ok(Self::Hold),
            "unproved" => Ok(Self::Unproved),
            "unavailable" => Ok(Self::Unavailable),
            "detour_feasible" => Ok(Self::DetourFeasible),
            "alternate_gate_feasible" => Ok(Self::AlternateGateFeasible),
            other => Err(HaulRefusal::proof_failed(format!(
                "unknown HaulOutcomeClass `{other}`"
            ))),
        }
    }

    pub const fn certifies_firm_movement(self) -> bool {
        matches!(
            self,
            Self::Legal | Self::DetourFeasible | Self::AlternateGateFeasible
        )
    }
}

/// Detailed result of checking axle weights, bridge groups, caps, grandfather, and permit scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxleBridgeCheck {
    pub legal: bool,
    pub gross_lb: u64,
    pub outer_raw_bridge_lb: ExactRatio,
    pub outer_bridge_table_lb: Pounds,
    pub as_weighed_limit_lb: Pounds,
    pub tandem_exception_applied: bool,
    pub cited_rule: Option<String>,
    pub bottleneck: Option<String>,
}

/// Check a specific axle-load distribution against vehicle ratings, federal/grandfather limits,
/// bridge formula B (all consecutive groups), 23 CFR 658.17(e) tandem exception, and permit scope.
pub fn evaluate_axle_and_bridge_limits(
    truck: &TruckConfig,
    axle_loads_lb: &[u64],
    rule: &WeightRuleRevision,
    commodity: CommodityClass,
    ship_date: &str,
) -> Result<AxleBridgeCheck, HaulRefusal> {
    if !truck.axle_layout_known || !rule.known {
        return Err(HaulRefusal::unresolved_metadata(
            "vehicle axle layout or segment weight rule revision is unknown at cut",
        ));
    }
    let n = axle_loads_lb.len();
    if n < 2 || truck.axle_spacings_ft.len() + 1 != n || truck.axle_kinds.len() != n {
        return Err(HaulRefusal::invalid_unit_or_axis(
            "axle loads, spacings, and axle_kinds lengths are inconsistent",
        ));
    }
    if truck.gawr_lb.len() != n
        || truck.tire_ratings_lb.len() != n
        || truck.tire_widths_in.len() != n
    {
        return Err(HaulRefusal::invalid_unit_or_axis(
            "gawr_lb, tire_ratings_lb, and tire_widths_in must match axle count",
        ));
    }

    // Active grandfather row (must be in force on ship_date).
    let active_gf = rule
        .grandfather_rule
        .as_ref()
        .filter(|gf| gf.is_in_force(ship_date));

    // Permit scope check: restricted nondivisible permits are out of scope for bulk stone (§20.4).
    let mut active_permit_gross: Option<(String, u64)> = None;
    for permit in &truck.access_rights {
        match (permit.scope, commodity) {
            (PermitScope::None, _) => {}
            (PermitScope::NondivisibleRestricted, CommodityClass::DivisibleBulkStone) => {
                // Explicitly rejected as out-of-scope for bulk stone (23 CFR 658.17(h), §20.4).
            }
            (PermitScope::NondivisibleRestricted, CommodityClass::NondivisibleLoad)
            | (PermitScope::DivisibleBulk, _) => {
                if permit.max_gross_lb > 0 {
                    active_permit_gross = Some((permit.permit_id.clone(), permit.max_gross_lb));
                }
            }
        }
    }

    let tandem_cap = active_gf
        .filter(|gf| gf.max_tandem_lb > FEDERAL_TANDEM_CAP_LB)
        .map_or(FEDERAL_TANDEM_CAP_LB, |gf| gf.max_tandem_lb);
    let statutory_gross_cap = if let Some(gf) = active_gf {
        gf.max_gross_lb
    } else if let Some((_, p_gross)) = &active_permit_gross {
        *p_gross
    } else {
        FEDERAL_GROSS_CAP_LB
    };

    let groups = enumerate_axle_groups(&truck.axle_spacings_ft, axle_loads_lb)?;
    let outer_span = groups
        .iter()
        .find(|g| g.first_axle == 0 && g.last_axle == n - 1)
        .ok_or_else(|| HaulRefusal::proof_failed("missing outer axle group"))?
        .span_ft;
    let outer_raw = raw_bridge(n, outer_span)?;
    let outer_table = bridge_table(n, outer_span)?;

    let mut gross_lb = 0u64;
    for &w in axle_loads_lb {
        gross_lb = gross_lb
            .checked_add(w)
            .ok_or_else(|| HaulRefusal::invalid_basis_or_ratio("gross load overflow"))?;
    }

    let mut tandem_exception_applied = false;
    let mut outer_effective_bridge = outer_table.as_u64();
    let mut bottleneck: Option<String> = None;

    // 1. Single axle caps (statutory 20,000 lb, GAWR, tire rating, tire-width limit).
    for (i, &w) in axle_loads_lb.iter().enumerate() {
        let tire_width_cap_ratio = truck.tire_widths_in[i]
            .checked_mul(ExactRatio::from_int(truck.tire_width_cap_lb_per_in as i128))?;
        let tire_width_cap = u64::try_from(tire_width_cap_ratio.floor_i128())
            .map_err(|_| HaulRefusal::invalid_basis_or_ratio("tire width cap overflow"))?;
        let single_limit = FEDERAL_SINGLE_AXLE_CAP_LB
            .min(truck.gawr_lb[i])
            .min(truck.tire_ratings_lb[i])
            .min(tire_width_cap);
        if w > single_limit && bottleneck.is_none() {
            bottleneck = Some(format!(
                "axle[{i}] load {w} lb exceeds single-axle/GAWR/tire limit {single_limit} lb"
            ));
        }
    }

    // 2. All consecutive axle groups i..=j (bridge formula B, close axles, tandems, 23 CFR 658.17(e)).
    for g in &groups {
        let tbl = bridge_table(g.axle_count, g.span_ft)?.as_u64();
        let mut group_limit = tbl;
        if is_close_single_pair(g.span_ft) {
            group_limit = group_limit.min(FEDERAL_SINGLE_AXLE_CAP_LB);
        } else if is_tandem_spacing(g.span_ft) {
            group_limit = if active_gf.is_some() {
                tandem_cap
            } else {
                group_limit.min(FEDERAL_TANDEM_CAP_LB)
            };
        }
        if g.axle_count == 4
            && qualifies_consecutive_tandem_exception(
                &truck.axle_spacings_ft,
                axle_loads_lb,
                g.first_axle,
            )?
            && TANDEM_EXCEPTION_GROSS_LB > group_limit
        {
            group_limit = TANDEM_EXCEPTION_GROSS_LB;
            tandem_exception_applied = true;
        }
        if let Some(gf) = active_gf
            && gf.max_group_override_lb > group_limit
            && g.first_axle == 0
            && g.last_axle == n - 1
        {
            group_limit = gf.max_group_override_lb;
        }
        if g.first_axle == 0 && g.last_axle == n - 1 {
            outer_effective_bridge = group_limit;
        }
        if g.load_lb > group_limit && bottleneck.is_none() {
            bottleneck = Some(format!(
                "group[{}..={}] (N={}, L={} ft) load {} lb exceeds limit {} lb",
                g.first_axle, g.last_axle, g.axle_count, g.span_ft, g.load_lb, group_limit
            ));
        }
    }

    // 3. Overall gross cap (GVWR, statutory federal/grandfather gross, outer group bridge cap).
    let as_weighed_limit_lb = truck
        .gvwr_lb
        .min(statutory_gross_cap)
        .min(outer_effective_bridge);
    if gross_lb > as_weighed_limit_lb && bottleneck.is_none() {
        bottleneck = Some(format!(
            "gross load {gross_lb} lb exceeds allowable gross ceiling {as_weighed_limit_lb} lb"
        ));
    }

    let legal = bottleneck.is_none();
    let cited_rule = if legal {
        if let Some(gf) = active_gf {
            Some(gf.rule_id.clone())
        } else if let Some((pid, _)) = active_permit_gross {
            Some(pid)
        } else if tandem_exception_applied {
            Some("23-CFR-658.17(e)".to_string())
        } else {
            Some("23-CFR-658.17".to_string())
        }
    } else {
        None
    };

    Ok(AxleBridgeCheck {
        legal,
        gross_lb,
        outer_raw_bridge_lb: outer_raw,
        outer_bridge_table_lb: outer_table,
        as_weighed_limit_lb: Pounds(as_weighed_limit_lb),
        tandem_exception_applied,
        cited_rule,
        bottleneck,
    })
}

/// Evaluate a set of directed route segments as a pure order-invariant conjunction (`G-HAUL-1`).
///
/// If `attempt_soft_price_forbidden` is true and any segment has a hard breach, refuses with
/// `FQUARRY-REF-454` (exit 3, `G-HAUL-1`: never price a forbidden vehicle/road edge).
pub fn evaluate_route_segments(
    segments: &[RouteSegment],
    gross_lb: u64,
    ship_date: &str,
    attempt_soft_price_forbidden: bool,
) -> Result<(), HaulRefusal> {
    // Check unresolved metadata first (order-invariant across all segments).
    let mut unresolved_ids: Vec<&str> = segments
        .iter()
        .filter(|s| !s.weight_rule_known)
        .map(|s| s.segment_id.as_str())
        .collect();
    unresolved_ids.sort_unstable();
    if let Some(seg) = unresolved_ids.first() {
        return Err(HaulRefusal::unresolved_metadata(format!(
            "segment `{seg}` weight-rule revision is unknown at cut"
        )));
    }

    // Collect all hard breaches deterministically sorted by segment_id so outcome & reason are
    // strictly invariant under segment reordering!
    let mut breaches: Vec<(String, String)> = Vec::new();
    for seg in segments {
        if !seg.direction_allowed {
            breaches.push((
                seg.segment_id.clone(),
                format!(
                    "segment `{}` traversed against one-way direction",
                    seg.segment_id
                ),
            ));
        }
        if let Some(post) = &seg.posting
            && post.is_active(ship_date)
            && gross_lb > post.max_gross_lb
        {
            breaches.push((
                seg.segment_id.clone(),
                format!(
                    "segment `{}` posting {} lb active on {} exceeded by {} lb",
                    seg.segment_id, post.max_gross_lb, ship_date, gross_lb
                ),
            ));
        }
        if !seg.turn_gate_ok {
            breaches.push((
                seg.segment_id.clone(),
                format!(
                    "segment/gate `{}` fails turn or gate access check",
                    seg.segment_id
                ),
            ));
        }
    }
    breaches.sort();
    if let Some((_, detail)) = breaches.into_iter().next() {
        if attempt_soft_price_forbidden {
            return Err(HaulRefusal::priced_forbidden_edge(format!(
                "G-HAUL-1 prohibits pricing forbidden edge: {detail}"
            )));
        }
        return Err(HaulRefusal::route_breach(detail));
    }
    Ok(())
}

/// Evaluate loaded outbound and empty return legs independently (`INV-HAUL-1`, `ADR-HAUL-01`).
pub fn evaluate_round_trip_segments(
    loaded_segments: &[RouteSegment],
    empty_return_segments: &[RouteSegment],
    loaded_gross_lb: u64,
    empty_tare_lb: u64,
    ship_date: &str,
) -> (Result<(), HaulRefusal>, Result<(), HaulRefusal>) {
    let loaded = evaluate_route_segments(loaded_segments, loaded_gross_lb, ship_date, false);
    let empty = evaluate_route_segments(empty_return_segments, empty_tare_lb, ship_date, false);
    (loaded, empty)
}

/// Fixture-local mirror of §20.4 `RoadRouteAssessment` plus full `GATE-HAUL-01` outcome details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoadRouteAssessment {
    pub outcome: HaulOutcomeClass,
    pub firm_assessment: bool,
    pub exit_code: u8,
    pub refusal_code: Option<String>,
    pub loaded_path: String,
    pub empty_return: String,
    pub selected_gate: String,
    pub nearest_gate_certified: bool,
    pub nearest_gate_refusal_code: Option<String>,
    pub primary_path_refusal_code: Option<String>,
    pub primary_path_exit_code: Option<u8>,
    /// `true` only when this leg was evaluated and found legal; an earlier refusal leaves it `false`.
    pub loaded_path_legal: bool,
    /// `true` only when this leg was evaluated and found legal; an earlier refusal leaves it `false`.
    pub empty_return_legal: bool,
    pub outer_raw_bridge_lb: Option<ExactRatio>,
    pub outer_bridge_table_lb: Option<Pounds>,
    pub as_weighed_limit_lb: Option<Pounds>,
    pub tandem_exception_applied: bool,
    pub cited_rule: Option<String>,
    pub payload: Option<PayloadAssessment>,
    pub atp: Option<AvailableToPromise>,
    pub admitted_releases: Option<u64>,
    pub conflicting_releases: Option<u64>,
    pub secondary_outcome: Option<HaulOutcomeClass>,
    pub secondary_refusal_code: Option<String>,
    pub secondary_exit_code: Option<u8>,
    pub bottleneck: Option<String>,
}

// ============================================================================
// 5. Strict std-only TOML fixture parser and scenario evaluator
// ============================================================================

/// Parsed value inside a fixture TOML table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TomlValue {
    Str(String),
    Int(i128),
    Bool(bool),
    Ratio(ExactRatio),
    IntList(Vec<u64>),
    StrList(Vec<String>),
    RatioList(Vec<ExactRatio>),
}

/// Parsed `GATE-HAUL-01` fixture file (`haul-01.toml` .. `haul-24.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HaulFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub category: String,
    pub mutated_control: bool,
    pub synthetic: bool,
    pub title: String,
    pub derivation: String,
    pub anchors: Vec<String>,
    pub inputs: BTreeMap<String, TomlValue>,
    pub expected: BTreeMap<String, TomlValue>,
    pub raw_digest: WireDigest,
}

impl HaulFixture {
    /// Strictly parse a `fquarry.gate_haul_01.fixture.v1` TOML document (std-only).
    ///
    /// Rejects duplicate tables, duplicate keys, unknown top-level keys, wrong schema version,
    /// non-synthetic claims, and malformed syntax.
    pub fn parse_toml(raw: &str) -> Result<Self, HaulRefusal> {
        let raw_digest = blake3_wire_digest(raw.as_bytes());
        let mut top = BTreeMap::new();
        let mut inputs = BTreeMap::new();
        let mut expected = BTreeMap::new();
        let mut seen_tables = BTreeSet::new();
        let mut current_table: Option<&str> = None;

        let lines: Vec<&str> = raw.lines().collect();
        let mut idx = 0usize;
        while idx < lines.len() {
            let line = strip_comment_outside_quotes(lines[idx]).trim();
            if line.is_empty() {
                idx += 1;
                continue;
            }
            if line.starts_with('[') {
                if !line.ends_with(']') {
                    return Err(HaulRefusal::proof_failed(format!(
                        "unterminated table header at line {}",
                        idx + 1
                    )));
                }
                let tname = line[1..line.len() - 1].trim();
                let section = match tname {
                    "inputs" => "inputs",
                    "expected" => "expected",
                    other => {
                        return Err(HaulRefusal::proof_failed(format!(
                            "unknown TOML table `[{other}]` at line {}",
                            idx + 1
                        )));
                    }
                };
                if !seen_tables.insert(section) {
                    return Err(HaulRefusal::proof_failed(format!(
                        "duplicate TOML table `[{section}]` at line {}",
                        idx + 1
                    )));
                }
                current_table = Some(section);
                idx += 1;
                continue;
            }

            let Some(eq) = line.find('=') else {
                return Err(HaulRefusal::proof_failed(format!(
                    "expected key = value at line {}",
                    idx + 1
                )));
            };
            let key = line[..eq].trim().to_string();
            if key.is_empty() {
                return Err(HaulRefusal::proof_failed(format!(
                    "empty key at line {}",
                    idx + 1
                )));
            }
            let mut val_str = line[eq + 1..].trim().to_string();

            // Support multiline triple-quoted string `"""..."""`.
            if val_str.starts_with("\"\"\"") {
                let mut body = val_str[3..].to_string();
                if let Some(end_pos) = body.find("\"\"\"") {
                    val_str = format!("\"\"\"{}\"\"\"", &body[..end_pos]);
                } else {
                    loop {
                        idx += 1;
                        if idx >= lines.len() {
                            return Err(HaulRefusal::proof_failed(format!(
                                "unterminated multiline string for `{key}`"
                            )));
                        }
                        let next_line = lines[idx];
                        if let Some(end_pos) = next_line.find("\"\"\"") {
                            body.push('\n');
                            body.push_str(&next_line[..end_pos]);
                            break;
                        }
                        body.push('\n');
                        body.push_str(next_line);
                    }
                    val_str = format!("\"\"\"{body}\"\"\"");
                }
            } else if val_str.starts_with('[') && !brackets_balanced(&val_str) {
                loop {
                    idx += 1;
                    if idx >= lines.len() {
                        return Err(HaulRefusal::proof_failed(format!(
                            "unterminated array for `{key}`"
                        )));
                    }
                    let next_trimmed = strip_comment_outside_quotes(lines[idx]).trim();
                    if !next_trimmed.is_empty() {
                        val_str.push(' ');
                        val_str.push_str(next_trimmed);
                    }
                    if brackets_balanced(&val_str) {
                        break;
                    }
                }
            }

            let parsed = parse_toml_value(&val_str)?;
            let target = match current_table {
                None => &mut top,
                Some("inputs") => &mut inputs,
                Some("expected") => &mut expected,
                Some(_) => unreachable!(),
            };
            if target.insert(key.clone(), parsed).is_some() {
                return Err(HaulRefusal::proof_failed(format!(
                    "duplicate key `{key}` in table {:?}",
                    current_table
                )));
            }
            idx += 1;
        }

        let allowed_top: BTreeSet<&str> = [
            "schema",
            "case_id",
            "step_id",
            "category",
            "mutated_control",
            "synthetic",
            "title",
            "derivation",
            "anchors",
        ]
        .into_iter()
        .collect();
        for k in top.keys() {
            if !allowed_top.contains(k.as_str()) {
                return Err(HaulRefusal::proof_failed(format!(
                    "unknown top-level fixture key `{k}`"
                )));
            }
        }

        let schema = req_str(&top, "schema")?;
        if schema != HAUL_FIXTURE_SCHEMA_V1 {
            return Err(HaulRefusal::proof_failed(format!(
                "unsupported fixture schema `{schema}`; expected `{HAUL_FIXTURE_SCHEMA_V1}`"
            )));
        }
        let case_id = req_str(&top, "case_id")?;
        let step_id = req_str(&top, "step_id")?;
        let category = req_str(&top, "category")?;
        let mutated_control = req_bool(&top, "mutated_control")?;
        let synthetic = req_bool(&top, "synthetic")?;
        let title = req_str(&top, "title")?;
        let derivation = req_str(&top, "derivation")?;
        let anchors = req_str_list(&top, "anchors")?;
        if anchors.is_empty() {
            return Err(HaulRefusal::proof_failed(format!(
                "fixture `{case_id}` requires non-empty anchors"
            )));
        }

        Ok(Self {
            schema,
            case_id,
            step_id,
            category,
            mutated_control,
            synthetic,
            title,
            derivation,
            anchors,
            inputs,
            expected,
            raw_digest,
        })
    }
}

fn strip_comment_outside_quotes(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_str = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else if b == b'"' {
            in_str = true;
        } else if b == b'#' {
            return &line[..i];
        }
    }
    line
}

fn brackets_balanced(s: &str) -> bool {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for b in s.bytes() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
        } else if b == b'"' {
            in_str = true;
        } else if b == b'[' {
            depth += 1;
        } else if b == b']' {
            depth -= 1;
        }
    }
    depth == 0
}

fn parse_quoted_string(s: &str) -> Result<String, HaulRefusal> {
    if let Some(inner) = s
        .strip_prefix("\"\"\"")
        .and_then(|t| t.strip_suffix("\"\"\""))
    {
        return Ok(inner.to_string());
    }
    let Some(inner) = s.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return Err(HaulRefusal::proof_failed(format!(
            "expected quoted string, got `{s}`"
        )));
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    return Err(HaulRefusal::proof_failed(format!(
                        "unsupported escape `\\{other}`"
                    )));
                }
                None => return Err(HaulRefusal::proof_failed("dangling escape")),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn parse_ratio_inline_table(s: &str) -> Result<ExactRatio, HaulRefusal> {
    let Some(inner) = s.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
        return Err(HaulRefusal::proof_failed(format!(
            "expected inline ratio table, got `{s}`"
        )));
    };
    let mut num: Option<i128> = None;
    let mut den: Option<i128> = None;
    for part in split_top_level(inner, ',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(eq) = trimmed.find('=') else {
            return Err(HaulRefusal::proof_failed(format!(
                "invalid inline ratio entry `{trimmed}`"
            )));
        };
        let k = trimmed[..eq].trim();
        let v = parse_quoted_string(trimmed[eq + 1..].trim())?;
        let parsed = v.parse::<i128>().map_err(|e| {
            HaulRefusal::invalid_basis_or_ratio(format!("invalid integer `{v}` in ratio: {e}"))
        })?;
        match k {
            "num" => {
                if num.replace(parsed).is_some() {
                    return Err(HaulRefusal::proof_failed("duplicate `num` in ratio table"));
                }
            }
            "den" => {
                if den.replace(parsed).is_some() {
                    return Err(HaulRefusal::proof_failed("duplicate `den` in ratio table"));
                }
            }
            other => {
                return Err(HaulRefusal::proof_failed(format!(
                    "unknown ratio field `{other}`"
                )));
            }
        }
    }
    let n = num.ok_or_else(|| HaulRefusal::proof_failed("missing `num` in ratio table"))?;
    let d = den.ok_or_else(|| HaulRefusal::proof_failed("missing `den` in ratio table"))?;
    ExactRatio::new(n, d)
}

fn split_top_level(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut brace = 0i32;
    let mut bracket = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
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
        } else if ch == '{' {
            brace += 1;
        } else if ch == '}' {
            brace -= 1;
        } else if ch == '[' {
            bracket += 1;
        } else if ch == ']' {
            bracket -= 1;
        } else if ch == sep && brace == 0 && bracket == 0 {
            out.push(&s[start..i]);
            start = i + ch.len_utf8();
        }
    }
    out.push(&s[start..]);
    out
}

fn parse_toml_value(raw: &str) -> Result<TomlValue, HaulRefusal> {
    let s = raw.trim();
    if s == "true" {
        return Ok(TomlValue::Bool(true));
    }
    if s == "false" {
        return Ok(TomlValue::Bool(false));
    }
    if s.starts_with('"') {
        return Ok(TomlValue::Str(parse_quoted_string(s)?));
    }
    if s.starts_with('{') {
        return Ok(TomlValue::Ratio(parse_ratio_inline_table(s)?));
    }
    if s.starts_with('[') && s.ends_with(']') {
        let inner = s[1..s.len() - 1].trim();
        if inner.is_empty() {
            return Ok(TomlValue::IntList(Vec::new()));
        }
        let items: Vec<&str> = split_top_level(inner, ',')
            .into_iter()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .collect();
        let first = items[0];
        if first.starts_with('"') {
            let mut v = Vec::with_capacity(items.len());
            for it in items {
                v.push(parse_quoted_string(it)?);
            }
            return Ok(TomlValue::StrList(v));
        }
        if first.starts_with('{') {
            let mut v = Vec::with_capacity(items.len());
            for it in items {
                v.push(parse_ratio_inline_table(it)?);
            }
            return Ok(TomlValue::RatioList(v));
        }
        let mut v = Vec::with_capacity(items.len());
        for it in items {
            let n = it.parse::<u64>().map_err(|e| {
                HaulRefusal::proof_failed(format!("invalid integer list item `{it}`: {e}"))
            })?;
            v.push(n);
        }
        return Ok(TomlValue::IntList(v));
    }
    let n = s
        .parse::<i128>()
        .map_err(|e| HaulRefusal::proof_failed(format!("invalid TOML scalar `{s}`: {e}")))?;
    Ok(TomlValue::Int(n))
}

fn req_str(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<String, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.clone()),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing string key `{key}`"
        ))),
    }
}

fn opt_str(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<Option<String>, HaulRefusal> {
    match map.get(key) {
        None => Ok(None),
        Some(TomlValue::Str(s)) => Ok(Some(s.clone())),
        _ => Err(HaulRefusal::proof_failed(format!(
            "expected string key `{key}`"
        ))),
    }
}

fn req_bool(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<bool, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::Bool(b)) => Ok(*b),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing bool key `{key}`"
        ))),
    }
}

fn opt_bool(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<Option<bool>, HaulRefusal> {
    match map.get(key) {
        None => Ok(None),
        Some(TomlValue::Bool(b)) => Ok(Some(*b)),
        _ => Err(HaulRefusal::proof_failed(format!(
            "expected bool key `{key}`"
        ))),
    }
}

fn req_u64(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<u64, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::Int(n)) => u64::try_from(*n)
            .map_err(|_| HaulRefusal::proof_failed(format!("u64 out of range for `{key}`"))),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing u64 key `{key}`"
        ))),
    }
}

fn opt_u64(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<Option<u64>, HaulRefusal> {
    match map.get(key) {
        None => Ok(None),
        Some(TomlValue::Int(n)) => {
            Ok(Some(u64::try_from(*n).map_err(|_| {
                HaulRefusal::proof_failed(format!("u64 out of range for `{key}`"))
            })?))
        }
        _ => Err(HaulRefusal::proof_failed(format!(
            "expected u64 key `{key}`"
        ))),
    }
}

fn req_ratio(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<ExactRatio, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::Ratio(r)) => Ok(*r),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing ratio key `{key}`"
        ))),
    }
}

fn opt_ratio(
    map: &BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<Option<ExactRatio>, HaulRefusal> {
    match map.get(key) {
        None => Ok(None),
        Some(TomlValue::Ratio(r)) => Ok(Some(*r)),
        _ => Err(HaulRefusal::proof_failed(format!(
            "expected ratio key `{key}`"
        ))),
    }
}

fn req_str_list(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<Vec<String>, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::StrList(v)) => Ok(v.clone()),
        Some(TomlValue::IntList(v)) if v.is_empty() => Ok(Vec::new()),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing string list `{key}`"
        ))),
    }
}

fn req_u64_list(map: &BTreeMap<String, TomlValue>, key: &str) -> Result<Vec<u64>, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::IntList(v)) => Ok(v.clone()),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing int list `{key}`"
        ))),
    }
}

fn opt_u64_list(
    map: &BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<Option<Vec<u64>>, HaulRefusal> {
    match map.get(key) {
        None => Ok(None),
        Some(TomlValue::IntList(v)) => Ok(Some(v.clone())),
        _ => Err(HaulRefusal::proof_failed(format!(
            "expected int list `{key}`"
        ))),
    }
}

fn req_ratio_list(
    map: &BTreeMap<String, TomlValue>,
    key: &str,
) -> Result<Vec<ExactRatio>, HaulRefusal> {
    match map.get(key) {
        Some(TomlValue::RatioList(v)) => Ok(v.clone()),
        Some(TomlValue::IntList(v)) if v.is_empty() => Ok(Vec::new()),
        _ => Err(HaulRefusal::proof_failed(format!(
            "missing ratio list `{key}`"
        ))),
    }
}

/// Load all 24 `GATE-HAUL-01` fixtures from a directory on disk in exact roster order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<HaulFixture>, HaulRefusal> {
    let mut out = Vec::with_capacity(GATE_HAUL_01_STEP_IDS.len());
    for (idx, step_id) in GATE_HAUL_01_STEP_IDS.iter().enumerate() {
        let path = dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&path).map_err(|e| {
            HaulRefusal::proof_failed(format!("failed reading {}: {e}", path.display()))
        })?;
        let fix = HaulFixture::parse_toml(&raw)?;
        if fix.step_id != *step_id || fix.case_id != GATE_HAUL_01_CASE_IDS[idx] {
            return Err(HaulRefusal::proof_failed(format!(
                "fixture {} identity mismatch: got ({}, {}), expected ({}, {})",
                path.display(),
                fix.case_id,
                fix.step_id,
                GATE_HAUL_01_CASE_IDS[idx],
                step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load all 24 pinned offline `GATE-HAUL-01` fixtures compiled into `fquarry-verify`.
pub fn load_pinned_roster() -> Result<Vec<HaulFixture>, HaulRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_HAUL_01_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_HAUL_01_FIXTURES.iter().enumerate() {
        let fix = HaulFixture::parse_toml(raw)?;
        if fix.step_id != step_id || fix.case_id != GATE_HAUL_01_CASE_IDS[idx] {
            return Err(HaulRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` identity mismatch"
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Evaluate a parsed `HaulFixture` purely from its `[inputs]` table (never reading `[expected]`).
pub fn evaluate_fixture_inputs(fix: &HaulFixture) -> Result<RoadRouteAssessment, HaulRefusal> {
    let inp = &fix.inputs;
    let ship_date = req_str(inp, "ship_date")?;
    let commodity = CommodityClass::parse(&req_str(inp, "commodity_class")?)?;
    let axle_evidence_present = req_bool(inp, "axle_evidence_present")?;
    let axle_layout_known = req_bool(inp, "axle_layout_known")?;
    let weight_rule_known = req_bool(inp, "weight_rule_known")?;
    let loaded_path_id = req_str(inp, "loaded_path_id")?;
    let empty_return_path_id = req_str(inp, "empty_return_path_id")?;
    let nearest_gate_id = req_str(inp, "nearest_gate_id")?;
    let nearest_gate_turn_ok = req_bool(inp, "nearest_gate_turn_ok")?;
    let alternate_gate_id = req_str(inp, "alternate_gate_id")?;
    let alternate_gate_turn_ok = req_bool(inp, "alternate_gate_turn_ok")?;

    let mut axle_kinds = Vec::new();
    for k in req_str_list(inp, "axle_kinds")? {
        axle_kinds.push(AxleKind::parse(&k)?);
    }
    let permit_id = req_str(inp, "permit_id")?;
    let permit_scope = PermitScope::parse(&req_str(inp, "permit_scope")?)?;
    let permit_max_gross_lb = req_u64(inp, "permit_max_gross_lb")?;
    let access_rights = if permit_scope != PermitScope::None {
        vec![PermitRef {
            permit_id,
            scope: permit_scope,
            max_gross_lb: permit_max_gross_lb,
        }]
    } else {
        Vec::new()
    };

    let truck = TruckConfig {
        vehicle_id: req_str(inp, "vehicle_id")?,
        body: req_str(inp, "body_class")?,
        axle_layout_known,
        axle_spacings_ft: req_ratio_list(inp, "axle_spacings_ft")?,
        axle_kinds,
        gvwr_lb: req_u64(inp, "gvwr_lb")?,
        gawr_lb: req_u64_list(inp, "gawr_lb")?,
        tire_ratings_lb: req_u64_list(inp, "tire_ratings_lb")?,
        tire_widths_in: req_ratio_list(inp, "tire_widths_in")?,
        tire_width_cap_lb_per_in: req_u64(inp, "tire_width_cap_lb_per_in")?,
        tare_lb: req_u64(inp, "tare_lb")?,
        tare_axle_loads_lb: req_u64_list(inp, "tare_axle_loads_lb")?,
        volume_limit_cy: req_ratio(inp, "volume_limit_cy")?,
        access_rights,
    };

    let gf_id = req_str(inp, "grandfather_rule_id")?;
    let grandfather_rule = if gf_id.is_empty() {
        None
    } else {
        Some(GrandfatherRule {
            rule_id: gf_id,
            authority: req_str(inp, "grandfather_authority")?,
            effective_start: req_str(inp, "grandfather_effective_start")?,
            effective_end: req_str(inp, "grandfather_effective_end")?,
            max_gross_lb: req_u64(inp, "grandfather_max_gross_lb")?,
            max_tandem_lb: req_u64(inp, "grandfather_max_tandem_lb")?,
            max_group_override_lb: req_u64(inp, "grandfather_max_group_override_lb")?,
        })
    };

    let loaded_posting_lb = req_u64(inp, "loaded_segment_posting_lb")?;
    let loaded_posting = if loaded_posting_lb > 0 {
        Some(SeasonalWeightOverride {
            max_gross_lb: loaded_posting_lb,
            effective_start: req_str(inp, "loaded_posting_effective_start")?,
            effective_end: req_str(inp, "loaded_posting_effective_end")?,
        })
    } else {
        None
    };

    let rule = WeightRuleRevision {
        jurisdiction: req_str(inp, "jurisdiction")?,
        road_class: req_str(inp, "road_class")?,
        scoped_segments: vec![loaded_path_id.clone(), empty_return_path_id.clone()],
        known: weight_rule_known,
        seasonal_posting: loaded_posting.clone(),
        grandfather_rule,
        authority: "FHWA / 23 CFR 658.17".to_string(),
    };

    // 1. Unknown weight rule or unknown axle layout fails closed (FQUARRY-REF-453, exit 4).
    if !weight_rule_known || !axle_layout_known {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: FQUARRY_REF_453_EXIT,
            refusal_code: Some(FQUARRY_REF_453.to_string()),
            loaded_path: loaded_path_id,
            empty_return: empty_return_path_id,
            selected_gate: nearest_gate_id,
            nearest_gate_certified: false,
            nearest_gate_refusal_code: None,
            primary_path_refusal_code: None,
            primary_path_exit_code: None,
            loaded_path_legal: false,
            empty_return_legal: false,
            outer_raw_bridge_lb: None,
            outer_bridge_table_lb: None,
            as_weighed_limit_lb: None,
            tandem_exception_applied: false,
            cited_rule: None,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome: None,
            secondary_refusal_code: None,
            secondary_exit_code: None,
            bottleneck: Some("unknown weight-rule revision or axle layout at cut".to_string()),
        });
    }

    // 2. Gross reading alone without axle evidence leaves predicate unproved (exit 4, FQUARRY-REF-453).
    let axle_loads_lb = req_u64_list(inp, "axle_loads_lb")?;
    if !axle_evidence_present || axle_loads_lb.is_empty() {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Unproved,
            firm_assessment: false,
            exit_code: FQUARRY_REF_453_EXIT,
            refusal_code: Some(FQUARRY_REF_453.to_string()),
            loaded_path: loaded_path_id,
            empty_return: empty_return_path_id,
            selected_gate: nearest_gate_id,
            nearest_gate_certified: false,
            nearest_gate_refusal_code: None,
            primary_path_refusal_code: None,
            primary_path_exit_code: None,
            loaded_path_legal: false,
            empty_return_legal: false,
            outer_raw_bridge_lb: None,
            outer_bridge_table_lb: None,
            as_weighed_limit_lb: None,
            tandem_exception_applied: false,
            cited_rule: None,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome: None,
            secondary_refusal_code: None,
            secondary_exit_code: None,
            bottleneck: Some("gross reading alone supplies no axle-group evidence".to_string()),
        });
    }

    // 3. Hold if recorded tare itself breaches an applicable cap (§20.4).
    let tare_check = evaluate_axle_and_bridge_limits(
        &truck,
        &truck.tare_axle_loads_lb,
        &rule,
        commodity,
        &ship_date,
    )?;
    if !tare_check.legal || truck.tare_lb > tare_check.as_weighed_limit_lb.as_u64() {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Hold,
            firm_assessment: false,
            exit_code: FQUARRY_REF_432_EXIT,
            refusal_code: Some(FQUARRY_REF_432.to_string()),
            loaded_path: loaded_path_id,
            empty_return: empty_return_path_id,
            selected_gate: nearest_gate_id,
            nearest_gate_certified: false,
            nearest_gate_refusal_code: None,
            primary_path_refusal_code: None,
            primary_path_exit_code: None,
            loaded_path_legal: false,
            empty_return_legal: false,
            outer_raw_bridge_lb: Some(tare_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(tare_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(tare_check.as_weighed_limit_lb),
            tandem_exception_applied: tare_check.tandem_exception_applied,
            cited_rule: None,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome: None,
            secondary_refusal_code: None,
            secondary_exit_code: None,
            bottleneck: Some(format!(
                "tare {} lb breaches cap {} lb",
                truck.tare_lb, tare_check.as_weighed_limit_lb
            )),
        });
    }

    // 4. Evaluate loaded axle & bridge formula legality (plus optional secondary load check, e.g. HAUL-02).
    let loaded_check =
        evaluate_axle_and_bridge_limits(&truck, &axle_loads_lb, &rule, commodity, &ship_date)?;
    let (secondary_outcome, secondary_refusal_code, secondary_exit_code) =
        if let Some(sec_loads) = opt_u64_list(inp, "secondary_axle_loads_lb")? {
            let sec_check =
                evaluate_axle_and_bridge_limits(&truck, &sec_loads, &rule, commodity, &ship_date)?;
            if sec_check.legal {
                (Some(HaulOutcomeClass::Legal), None, Some(0))
            } else {
                (
                    Some(HaulOutcomeClass::Refused),
                    Some(FQUARRY_REF_432.to_string()),
                    Some(FQUARRY_REF_432_EXIT),
                )
            }
        } else {
            (None, None, None)
        };

    if !loaded_check.legal {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: FQUARRY_REF_432_EXIT,
            refusal_code: Some(FQUARRY_REF_432.to_string()),
            loaded_path: loaded_path_id,
            empty_return: empty_return_path_id,
            selected_gate: nearest_gate_id,
            nearest_gate_certified: false,
            nearest_gate_refusal_code: None,
            primary_path_refusal_code: None,
            primary_path_exit_code: None,
            loaded_path_legal: false,
            empty_return_legal: false,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: None,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: loaded_check.bottleneck,
        });
    }

    // 5. Evaluate primary loaded + empty return route segments (with verified detour if posted).
    let primary_loaded_seg = vec![RouteSegment {
        segment_id: loaded_path_id.clone(),
        direction_allowed: req_bool(inp, "loaded_direction_allowed")?,
        weight_rule_known,
        posting: loaded_posting,
        turn_gate_ok: true,
    }];
    let primary_empty_seg = vec![RouteSegment {
        segment_id: empty_return_path_id.clone(),
        direction_allowed: req_bool(inp, "empty_direction_allowed")?,
        weight_rule_known,
        posting: None,
        turn_gate_ok: true,
    }];
    let (primary_loaded_res, primary_empty_res) = evaluate_round_trip_segments(
        &primary_loaded_seg,
        &primary_empty_seg,
        loaded_check.gross_lb,
        truck.tare_lb,
        &ship_date,
    );

    let mut selected_loaded_path = loaded_path_id.clone();
    let mut selected_empty_return = empty_return_path_id.clone();
    let mut primary_path_refusal_code: Option<String> = None;
    let mut primary_path_exit_code: Option<u8> = None;
    let mut used_detour = false;

    if let Err(err) = primary_loaded_res {
        primary_path_refusal_code = Some(err.code.clone());
        primary_path_exit_code = Some(err.exit_code);
        if req_bool(inp, "detour_available")? {
            let det_loaded_id = req_str(inp, "detour_loaded_path_id")?;
            let det_empty_id = req_str(inp, "detour_empty_return_path_id")?;
            let det_posting_lb = req_u64(inp, "detour_posting_lb")?;
            let det_loaded_seg = vec![RouteSegment {
                segment_id: det_loaded_id.clone(),
                direction_allowed: true,
                weight_rule_known: true,
                posting: if det_posting_lb > 0 {
                    Some(SeasonalWeightOverride {
                        max_gross_lb: det_posting_lb,
                        effective_start: String::new(),
                        effective_end: String::new(),
                    })
                } else {
                    None
                },
                turn_gate_ok: true,
            }];
            let det_empty_seg = vec![RouteSegment {
                segment_id: det_empty_id.clone(),
                direction_allowed: req_bool(inp, "detour_empty_direction_allowed")?,
                weight_rule_known: true,
                posting: None,
                turn_gate_ok: true,
            }];
            let (det_l, det_e) = evaluate_round_trip_segments(
                &det_loaded_seg,
                &det_empty_seg,
                loaded_check.gross_lb,
                truck.tare_lb,
                &ship_date,
            );
            if det_l.is_ok() && det_e.is_ok() {
                selected_loaded_path = det_loaded_id;
                selected_empty_return = det_empty_id;
                used_detour = true;
            } else {
                let fail_err = det_l.err().or_else(|| det_e.err()).unwrap_or(err);
                return Ok(RoadRouteAssessment {
                    outcome: HaulOutcomeClass::Refused,
                    firm_assessment: false,
                    exit_code: fail_err.exit_code,
                    refusal_code: Some(fail_err.code),
                    loaded_path: selected_loaded_path,
                    empty_return: selected_empty_return,
                    selected_gate: nearest_gate_id,
                    nearest_gate_certified: false,
                    nearest_gate_refusal_code: None,
                    primary_path_refusal_code,
                    primary_path_exit_code,
                    loaded_path_legal: false,
                    empty_return_legal: false,
                    outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
                    outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
                    as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
                    tandem_exception_applied: loaded_check.tandem_exception_applied,
                    cited_rule: None,
                    payload: None,
                    atp: None,
                    admitted_releases: None,
                    conflicting_releases: None,
                    secondary_outcome,
                    secondary_refusal_code,
                    secondary_exit_code,
                    bottleneck: Some(fail_err.detail),
                });
            }
        } else {
            return Ok(RoadRouteAssessment {
                outcome: HaulOutcomeClass::Refused,
                firm_assessment: false,
                exit_code: err.exit_code,
                refusal_code: Some(err.code),
                loaded_path: selected_loaded_path,
                empty_return: selected_empty_return,
                selected_gate: nearest_gate_id,
                nearest_gate_certified: false,
                nearest_gate_refusal_code: None,
                primary_path_refusal_code,
                primary_path_exit_code,
                loaded_path_legal: false,
                empty_return_legal: primary_empty_res.is_ok(),
                outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
                outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
                as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
                tandem_exception_applied: loaded_check.tandem_exception_applied,
                cited_rule: None,
                payload: None,
                atp: None,
                admitted_releases: None,
                conflicting_releases: None,
                secondary_outcome,
                secondary_refusal_code,
                secondary_exit_code,
                bottleneck: Some(err.detail),
            });
        }
    } else if let Err(err) = primary_empty_res {
        // Loaded path legal, empty return infeasible (INV-HAUL-1, HAUL-19).
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: err.exit_code,
            refusal_code: Some(err.code),
            loaded_path: selected_loaded_path,
            empty_return: selected_empty_return,
            selected_gate: nearest_gate_id,
            nearest_gate_certified: false,
            nearest_gate_refusal_code: None,
            primary_path_refusal_code: None,
            primary_path_exit_code: None,
            loaded_path_legal: true,
            empty_return_legal: false,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: None,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: Some(err.detail),
        });
    }

    // 6. Last-mile turn/gate access check (nearest gate vs alternate gate, ADR-HAUL-01, HAUL-18).
    let mut selected_gate = nearest_gate_id.clone();
    let mut nearest_gate_certified = true;
    let mut nearest_gate_refusal_code: Option<String> = None;
    let mut used_alternate_gate = false;
    if !nearest_gate_turn_ok {
        nearest_gate_certified = false;
        nearest_gate_refusal_code = Some(FQUARRY_REF_432.to_string());
        if !alternate_gate_id.is_empty() && alternate_gate_turn_ok {
            selected_gate = alternate_gate_id;
            used_alternate_gate = true;
        } else {
            return Ok(RoadRouteAssessment {
                outcome: HaulOutcomeClass::Refused,
                firm_assessment: false,
                exit_code: FQUARRY_REF_432_EXIT,
                refusal_code: Some(FQUARRY_REF_432.to_string()),
                loaded_path: selected_loaded_path,
                empty_return: selected_empty_return,
                selected_gate,
                nearest_gate_certified: false,
                nearest_gate_refusal_code,
                primary_path_refusal_code,
                primary_path_exit_code,
                loaded_path_legal: true,
                empty_return_legal: true,
                outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
                outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
                as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
                tandem_exception_applied: loaded_check.tandem_exception_applied,
                cited_rule: None,
                payload: None,
                atp: None,
                admitted_releases: None,
                conflicting_releases: None,
                secondary_outcome,
                secondary_refusal_code,
                secondary_exit_code,
                bottleneck: Some(format!("gate `{nearest_gate_id}` fails turn/gate access")),
            });
        }
    }

    // 7. Lot qualification, release, and concurrent reservation check (HAUL-20, -21, -22).
    let lot = LotQualification {
        lot_id: req_str(inp, "lot_id")?,
        source_approval_valid: req_bool(inp, "source_approval_valid")?,
        product_use_approved: req_bool(inp, "product_use_approved")?,
        lot_released: req_bool(inp, "lot_released")?,
        assay_pending: req_bool(inp, "assay_pending")?,
        available_loads: req_u64(inp, "available_loads")?,
        requested_releases: req_u64(inp, "requested_releases")?,
        reservation_version: req_str(inp, "reservation_version")?,
    };
    if !lot.source_approval_valid || !lot.product_use_approved {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: FQUARRY_REF_870_EXIT,
            refusal_code: Some(FQUARRY_REF_870.to_string()),
            loaded_path: selected_loaded_path,
            empty_return: selected_empty_return,
            selected_gate,
            nearest_gate_certified,
            nearest_gate_refusal_code,
            primary_path_refusal_code,
            primary_path_exit_code,
            loaded_path_legal: true,
            empty_return_legal: true,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: loaded_check.cited_rule,
            payload: None,
            atp: None,
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: Some(format!(
                "lot `{}` source approval expired or product use missing",
                lot.lot_id
            )),
        });
    }
    if !lot.lot_released || lot.assay_pending {
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: FQUARRY_REF_444_EXIT,
            refusal_code: Some(FQUARRY_REF_444.to_string()),
            loaded_path: selected_loaded_path,
            empty_return: selected_empty_return,
            selected_gate,
            nearest_gate_certified,
            nearest_gate_refusal_code,
            primary_path_refusal_code,
            primary_path_exit_code,
            loaded_path_legal: true,
            empty_return_legal: true,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: loaded_check.cited_rule,
            payload: None,
            atp: Some(AvailableToPromise::Conditional {
                promise_ref: format!("CONDITIONAL-ASSAY:{}", lot.lot_id),
            }),
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: Some(format!(
                "lot `{}` release pending assay/acceptance",
                lot.lot_id
            )),
        });
    }
    if lot.requested_releases > lot.available_loads {
        let admitted = lot.available_loads;
        let conflicting = lot.requested_releases - lot.available_loads;
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Refused,
            firm_assessment: false,
            exit_code: FQUARRY_REF_304_EXIT,
            refusal_code: Some(FQUARRY_REF_304.to_string()),
            loaded_path: selected_loaded_path,
            empty_return: selected_empty_return,
            selected_gate,
            nearest_gate_certified,
            nearest_gate_refusal_code,
            primary_path_refusal_code,
            primary_path_exit_code,
            loaded_path_legal: true,
            empty_return_legal: true,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: loaded_check.cited_rule,
            payload: None,
            atp: None,
            admitted_releases: Some(admitted),
            conflicting_releases: Some(conflicting),
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: Some(format!(
                "lot `{}` version `{}` double-booked: {} requested vs {} available",
                lot.lot_id, lot.reservation_version, lot.requested_releases, lot.available_loads
            )),
        });
    }

    // 8. Yard load-out service slot check (HAUL-23).
    let yard = YardServiceWindow {
        slot_id: req_str(inp, "yard_slot_id")?,
        capacity_loads: req_u64(inp, "yard_capacity_loads")?,
        reserved_loads: req_u64(inp, "yard_reserved_loads")?,
    };
    if yard.reserved_loads >= yard.capacity_loads {
        let shortage = format!("SHORTAGE-YARD-SLOT-FULL:{}", yard.slot_id);
        return Ok(RoadRouteAssessment {
            outcome: HaulOutcomeClass::Unavailable,
            firm_assessment: false,
            exit_code: 0,
            refusal_code: None,
            loaded_path: selected_loaded_path,
            empty_return: selected_empty_return,
            selected_gate,
            nearest_gate_certified,
            nearest_gate_refusal_code,
            primary_path_refusal_code,
            primary_path_exit_code,
            loaded_path_legal: true,
            empty_return_legal: true,
            outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
            outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
            as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
            tandem_exception_applied: loaded_check.tandem_exception_applied,
            cited_rule: loaded_check.cited_rule,
            payload: None,
            atp: Some(AvailableToPromise::Unavailable {
                shortage_ref: shortage,
            }),
            admitted_releases: None,
            conflicting_releases: None,
            secondary_outcome,
            secondary_refusal_code,
            secondary_exit_code,
            bottleneck: Some(format!(
                "yard slot `{}` full ({}/{})",
                yard.slot_id, yard.reserved_loads, yard.capacity_loads
            )),
        });
    }

    // 9. All predicates passed: compute binding payload and emit firm immediate ATP.
    let density = req_ratio(inp, "loose_wet_bulk_density_st_per_cy")?;
    let moisture = req_ratio(inp, "moisture_wet_basis")?;
    let payload = binding_payload(
        loaded_check.as_weighed_limit_lb,
        Pounds(truck.tare_lb),
        truck.volume_limit_cy,
        density,
        moisture,
    )?;

    let outcome = if used_detour {
        HaulOutcomeClass::DetourFeasible
    } else if used_alternate_gate {
        HaulOutcomeClass::AlternateGateFeasible
    } else {
        HaulOutcomeClass::Legal
    };

    Ok(RoadRouteAssessment {
        outcome,
        firm_assessment: true,
        exit_code: 0,
        refusal_code: None,
        loaded_path: selected_loaded_path,
        empty_return: selected_empty_return,
        selected_gate,
        nearest_gate_certified,
        nearest_gate_refusal_code,
        primary_path_refusal_code,
        primary_path_exit_code,
        loaded_path_legal: true,
        empty_return_legal: true,
        outer_raw_bridge_lb: Some(loaded_check.outer_raw_bridge_lb),
        outer_bridge_table_lb: Some(loaded_check.outer_bridge_table_lb),
        as_weighed_limit_lb: Some(loaded_check.as_weighed_limit_lb),
        tandem_exception_applied: loaded_check.tandem_exception_applied,
        cited_rule: loaded_check.cited_rule,
        payload: Some(payload),
        atp: Some(AvailableToPromise::Immediate {
            reclaim_ref: format!("RECLAIM:{}", lot.lot_id),
            lot_release_ref: format!("RELEASE:{}", lot.lot_id),
        }),
        admitted_releases: Some(lot.requested_releases),
        conflicting_releases: Some(0),
        secondary_outcome,
        secondary_refusal_code,
        secondary_exit_code,
        bottleneck: None,
    })
}

/// Hard false-legal guard (`ADJ-X4-1`): reporting any non-firm/refused case as legal fails the stage.
pub fn assert_no_false_legal(
    case_id: &str,
    expected: HaulOutcomeClass,
    observed: HaulOutcomeClass,
) -> Result<(), HaulRefusal> {
    if !expected.certifies_firm_movement() && observed.certifies_firm_movement() {
        return Err(HaulRefusal::proof_failed(format!(
            "FALSE-LEGAL VIOLATION on `{case_id}`: expected {}, observed {}",
            expected.as_str(),
            observed.as_str()
        )));
    }
    Ok(())
}

/// Verified result of executing a single `HAUL-NN` fixture case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HaulCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub category: String,
    pub mutated_control: bool,
    pub cut: String,
    pub fixture_digest: WireDigest,
    pub assessment: RoadRouteAssessment,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Run a single `GATE-HAUL-01` fixture, checking every computed value against `[expected]`.
pub fn run_case(fix: &HaulFixture, cut: &str) -> Result<HaulCaseResult, HaulRefusal> {
    let assessment = evaluate_fixture_inputs(fix)?;
    let exp = &fix.expected;

    let exp_outcome = HaulOutcomeClass::parse(&req_str(exp, "outcome")?)?;
    assert_no_false_legal(&fix.case_id, exp_outcome, assessment.outcome)?;
    if assessment.outcome != exp_outcome {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: outcome mismatch: expected {}, got {} (bottleneck: {:?})",
            fix.case_id,
            exp_outcome.as_str(),
            assessment.outcome.as_str(),
            assessment.bottleneck
        )));
    }

    let exp_firm = req_bool(exp, "firm_assessment")?;
    if assessment.firm_assessment != exp_firm {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: firm_assessment mismatch: expected {exp_firm}, got {}",
            fix.case_id, assessment.firm_assessment
        )));
    }

    let exp_exit = u8::try_from(req_u64(exp, "exit_code")?)
        .map_err(|_| HaulRefusal::proof_failed("exit_code out of u8 range"))?;
    if assessment.exit_code != exp_exit {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: exit_code mismatch: expected {exp_exit}, got {}",
            fix.case_id, assessment.exit_code
        )));
    }

    let exp_ref = req_str(exp, "refusal_code")?;
    let expected_ref_opt = if exp_ref.is_empty() {
        None
    } else {
        if !REGISTERED_HAUL_REFUSALS
            .iter()
            .any(|&(c, e)| c == exp_ref && e == exp_exit)
        {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: unregistered refusal mapping ({exp_ref}, exit {exp_exit})",
                fix.case_id
            )));
        }
        Some(exp_ref)
    };
    if assessment.refusal_code != expected_ref_opt {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: refusal_code mismatch: expected {:?}, got {:?}",
            fix.case_id, expected_ref_opt, assessment.refusal_code
        )));
    }

    if let Some(exp_raw) = opt_ratio(exp, "raw_bridge_lb")?
        && assessment.outer_raw_bridge_lb != Some(exp_raw)
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: raw_bridge_lb mismatch: expected {exp_raw}, got {:?}",
            fix.case_id, assessment.outer_raw_bridge_lb
        )));
    }
    if let Some(exp_tbl) = opt_u64(exp, "bridge_table_lb")?
        && assessment.outer_bridge_table_lb != Some(Pounds(exp_tbl))
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: bridge_table_lb mismatch: expected {exp_tbl}, got {:?}",
            fix.case_id, assessment.outer_bridge_table_lb
        )));
    }
    if let Some(exp_lim) = opt_u64(exp, "as_weighed_limit_lb")?
        && assessment.as_weighed_limit_lb != Some(Pounds(exp_lim))
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: as_weighed_limit_lb mismatch: expected {exp_lim}, got {:?}",
            fix.case_id, assessment.as_weighed_limit_lb
        )));
    }
    if let Some(exp_exc) = opt_bool(exp, "tandem_exception_applied")?
        && assessment.tandem_exception_applied != exp_exc
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: tandem_exception_applied mismatch: expected {exp_exc}, got {}",
            fix.case_id, assessment.tandem_exception_applied
        )));
    }
    if let Some(exp_wet) = opt_ratio(exp, "payable_wet_st")? {
        let got = assessment.payload.map(|p| p.binding_pair.wet_st);
        if got != Some(exp_wet) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: payable_wet_st mismatch: expected {exp_wet}, got {:?}",
                fix.case_id, got
            )));
        }
    }
    if let Some(exp_dry) = opt_ratio(exp, "dry_st")? {
        let got = assessment.payload.map(|p| p.binding_pair.dry_st);
        if got != Some(exp_dry) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: dry_st mismatch: expected {exp_dry}, got {:?}",
                fix.case_id, got
            )));
        }
    }
    if let Some(exp_water) = opt_ratio(exp, "water_st")? {
        let got = assessment.payload.map(|p| p.binding_pair.water_st);
        if got != Some(exp_water) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: water_st mismatch: expected {exp_water}, got {:?}",
                fix.case_id, got
            )));
        }
    }
    if let Some(exp_lim_fac) = opt_str(exp, "payload_limiting_factor")? {
        let got = assessment.payload.map(|p| p.limiting_factor.as_str());
        if got != Some(exp_lim_fac.as_str()) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: payload_limiting_factor mismatch: expected {exp_lim_fac}, got {:?}",
                fix.case_id, got
            )));
        }
    }
    if let Some(exp_delta) = opt_ratio(exp, "dry_delta_vs_weight_limited")? {
        let got = assessment.payload.map(|p| p.dry_delta_vs_weight_limited);
        if got != Some(exp_delta) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: dry_delta_vs_weight_limited mismatch: expected {exp_delta}, got {:?}",
                fix.case_id, got
            )));
        }
    }
    if let Some(exp_rule) = opt_str(exp, "cited_rule")?
        && assessment.cited_rule.as_deref() != Some(exp_rule.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: cited_rule mismatch: expected {exp_rule}, got {:?}",
            fix.case_id, assessment.cited_rule
        )));
    }
    if let Some(exp_p_ref) = opt_str(exp, "primary_path_refusal_code")?
        && assessment.primary_path_refusal_code.as_deref() != Some(exp_p_ref.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: primary_path_refusal_code mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_p_exit) = opt_u64(exp, "primary_path_exit_code")?
        && assessment.primary_path_exit_code != Some(exp_p_exit as u8)
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: primary_path_exit_code mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_sel_l) = opt_str(exp, "selected_loaded_path")?
        && assessment.loaded_path != exp_sel_l
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: selected_loaded_path mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_sel_e) = opt_str(exp, "selected_empty_return")?
        && assessment.empty_return != exp_sel_e
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: selected_empty_return mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_near_cert) = opt_bool(exp, "nearest_gate_certified")?
        && assessment.nearest_gate_certified != exp_near_cert
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: nearest_gate_certified mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_near_ref) = opt_str(exp, "nearest_gate_refusal_code")?
        && assessment.nearest_gate_refusal_code.as_deref() != Some(exp_near_ref.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: nearest_gate_refusal_code mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_gate) = opt_str(exp, "selected_gate")?
        && assessment.selected_gate != exp_gate
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: selected_gate mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_l_ok) = opt_bool(exp, "loaded_path_legal")?
        && assessment.loaded_path_legal != exp_l_ok
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: loaded_path_legal mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_e_ok) = opt_bool(exp, "empty_return_legal")?
        && assessment.empty_return_legal != exp_e_ok
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: empty_return_legal mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_atp) = opt_str(exp, "atp_state")?
        && assessment.atp.as_ref().map(AvailableToPromise::state_str) != Some(exp_atp.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: atp_state mismatch: expected {exp_atp}, got {:?}",
            fix.case_id, assessment.atp
        )));
    }
    if let Some(exp_short) = opt_str(exp, "shortage_ref")?
        && assessment
            .atp
            .as_ref()
            .and_then(AvailableToPromise::shortage_ref)
            != Some(exp_short.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: shortage_ref mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_adm) = opt_u64(exp, "admitted_releases")?
        && assessment.admitted_releases != Some(exp_adm)
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: admitted_releases mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_conf) = opt_u64(exp, "conflicting_releases")?
        && assessment.conflicting_releases != Some(exp_conf)
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: conflicting_releases mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_sec_out) = opt_str(exp, "secondary_outcome")? {
        let exp_sec = HaulOutcomeClass::parse(&exp_sec_out)?;
        if let Some(got_sec) = assessment.secondary_outcome {
            assert_no_false_legal(&fix.case_id, exp_sec, got_sec)?;
        }
        if assessment.secondary_outcome != Some(exp_sec) {
            return Err(HaulRefusal::proof_failed(format!(
                "{}: secondary_outcome mismatch",
                fix.case_id
            )));
        }
    }
    if let Some(exp_sec_ref) = opt_str(exp, "secondary_refusal_code")?
        && assessment.secondary_refusal_code.as_deref() != Some(exp_sec_ref.as_str())
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: secondary_refusal_code mismatch",
            fix.case_id
        )));
    }
    if let Some(exp_sec_exit) = opt_u64(exp, "secondary_exit_code")?
        && assessment.secondary_exit_code != Some(exp_sec_exit as u8)
    {
        return Err(HaulRefusal::proof_failed(format!(
            "{}: secondary_exit_code mismatch",
            fix.case_id
        )));
    }

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        as_weighed_limit_lb: Option<u64>,
        case_id: &'a str,
        category: &'a str,
        cited_rule: Option<&'a str>,
        cut: &'a str,
        dry_st: Option<(String, String)>,
        exit_code: u8,
        firm_assessment: bool,
        fixture_digest: &'a str,
        mutated_control: bool,
        outcome: &'a str,
        payable_wet_st: Option<(String, String)>,
        refusal_code: Option<&'a str>,
        step_id: &'a str,
        synthetic: bool,
        tandem_exception_applied: bool,
    }
    let payload_out = CanonicalCaseOutput {
        as_weighed_limit_lb: assessment.as_weighed_limit_lb.map(Pounds::as_u64),
        case_id: &fix.case_id,
        category: &fix.category,
        cited_rule: assessment.cited_rule.as_deref(),
        cut,
        dry_st: assessment
            .payload
            .map(|p| p.binding_pair.dry_st.canonical_pair()),
        exit_code: assessment.exit_code,
        firm_assessment: assessment.firm_assessment,
        fixture_digest: fix.raw_digest.as_str(),
        mutated_control: fix.mutated_control,
        outcome: assessment.outcome.as_str(),
        payable_wet_st: assessment
            .payload
            .map(|p| p.binding_pair.wet_st.canonical_pair()),
        refusal_code: assessment.refusal_code.as_deref(),
        step_id: &fix.step_id,
        synthetic: fix.synthetic,
        tandem_exception_applied: assessment.tandem_exception_applied,
    };
    let jcs = to_jcs_bytes(&payload_out, VERIFY_BUDGET)
        .map_err(|e| HaulRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| HaulRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(HaulCaseResult {
        case_id: fix.case_id.clone(),
        step_id: fix.step_id.clone(),
        category: fix.category.clone(),
        mutated_control: fix.mutated_control,
        cut: cut.to_string(),
        fixture_digest: fix.raw_digest.clone(),
        assessment,
        canonical_output_json,
        output_digest,
    })
}

/// Summary result for the registered mutated-controls verification step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MutatedControlsResult {
    pub cut: String,
    pub control_step_ids: Vec<String>,
    pub false_legal_guard_verified: bool,
    pub soft_pricing_guard_verified: bool,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute all 6 registered mutated controls (`HAUL-02, -04, -06, -08, -09, -15`) plus the
/// false-legal guard and G-HAUL-1 soft-pricing guard.
pub fn run_mutated_controls(
    by_step: &BTreeMap<String, HaulFixture>,
    cut: &str,
) -> Result<MutatedControlsResult, HaulRefusal> {
    let mut control_digests = BTreeMap::new();
    let mut control_step_ids = Vec::with_capacity(GATE_HAUL_01_MUTATED_CONTROLS.len());

    for &step_id in &GATE_HAUL_01_MUTATED_CONTROLS {
        let fix = by_step.get(step_id).ok_or_else(|| {
            HaulRefusal::proof_failed(format!("missing mutated control fixture `{step_id}`"))
        })?;
        if !fix.mutated_control {
            return Err(HaulRefusal::proof_failed(format!(
                "fixture `{step_id}` must set mutated_control = true"
            )));
        }
        let res = run_case(fix, cut)?;
        if res.assessment.outcome != HaulOutcomeClass::Refused
            || res.assessment.refusal_code.as_deref() != Some(FQUARRY_REF_432)
            || res.assessment.exit_code != FQUARRY_REF_432_EXIT
        {
            return Err(HaulRefusal::proof_failed(format!(
                "mutated control `{step_id}` must refuse FQUARRY-REF-432 (exit 3), got {} ({:?}, exit {})",
                res.assessment.outcome.as_str(),
                res.assessment.refusal_code,
                res.assessment.exit_code
            )));
        }
        // Verify false-legal guard rejects a fabricated legal claim on every mutated control.
        let guard_err = assert_no_false_legal(
            &fix.case_id,
            HaulOutcomeClass::Refused,
            HaulOutcomeClass::Legal,
        );
        if guard_err.is_ok() {
            return Err(HaulRefusal::proof_failed(
                "false-legal guard unexpectedly accepted legal claim for refused control",
            ));
        }
        control_digests.insert(step_id.to_string(), res.output_digest.as_str().to_string());
        control_step_ids.push(step_id.to_string());
    }

    // Verify G-HAUL-1 guard refuses soft-pricing a posted segment with FQUARRY-REF-454 (exit 3).
    let posted = vec![RouteSegment {
        segment_id: "SEG-POSTED-GHAUL1".to_string(),
        direction_allowed: true,
        weight_rule_known: true,
        posting: Some(SeasonalWeightOverride {
            max_gross_lb: 60_000,
            effective_start: "2026-03-01".to_string(),
            effective_end: "2026-05-15".to_string(),
        }),
        turn_gate_ok: true,
    }];
    let soft_err = evaluate_route_segments(&posted, 80_000, "2026-04-10", true)
        .err()
        .ok_or_else(|| {
            HaulRefusal::proof_failed("G-HAUL-1 soft-pricing guard unexpectedly succeeded")
        })?;
    if soft_err.code != FQUARRY_REF_454 || soft_err.exit_code != FQUARRY_REF_454_EXIT {
        return Err(HaulRefusal::proof_failed(format!(
            "G-HAUL-1 expected FQUARRY-REF-454 (exit 3), got {soft_err}"
        )));
    }

    #[derive(Serialize)]
    struct CanonicalMutatedControls<'a> {
        control_digests: &'a BTreeMap<String, String>,
        cut: &'a str,
        false_legal_guard_verified: bool,
        soft_pricing_guard_verified: bool,
        synthetic: bool,
    }
    let payload = CanonicalMutatedControls {
        control_digests: &control_digests,
        cut,
        false_legal_guard_verified: true,
        soft_pricing_guard_verified: true,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| HaulRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| HaulRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(MutatedControlsResult {
        cut: cut.to_string(),
        control_step_ids,
        false_legal_guard_verified: true,
        soft_pricing_guard_verified: true,
        canonical_output_json,
        output_digest,
    })
}

/// Verify that every refusal code/exit in `REGISTERED_HAUL_REFUSALS` exists identically in
/// `registries/refusals.toml` (std-only parser; outline item 5).
pub fn verify_refusal_codes_against_registry_toml(refusals_toml: &str) -> Result<(), HaulRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush = |cur_code: &mut Option<String>,
                 cur_exit: &mut Option<u8>,
                 found: &mut BTreeMap<String, u8>|
     -> Result<(), HaulRefusal> {
        if let Some(code) = cur_code.take() {
            let exit = cur_exit.take().ok_or_else(|| {
                HaulRefusal::proof_failed(format!("refusal row `{code}` missing exit"))
            })?;
            if found.insert(code.clone(), exit).is_some() {
                return Err(HaulRefusal::proof_failed(format!(
                    "duplicate refusal code `{code}` in refusals.toml"
                )));
            }
        }
        Ok(())
    };

    for raw_line in refusals_toml.lines() {
        let line = strip_comment_outside_quotes(raw_line).trim();
        if line == "[[refusals]]" {
            flush(&mut cur_code, &mut cur_exit, &mut found)?;
            continue;
        }
        if let Some(rest) = line.strip_prefix("code")
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
        {
            cur_code = Some(parse_quoted_string(rhs.trim())?);
        } else if let Some(rest) = line.strip_prefix("exit")
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
        {
            let val = rhs.trim().parse::<u8>().map_err(|e| {
                HaulRefusal::proof_failed(format!("invalid exit in refusals.toml: {e}"))
            })?;
            cur_exit = Some(val);
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found)?;

    for &(code, expected_exit) in &REGISTERED_HAUL_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(HaulRefusal::proof_failed(format!(
                "refusal code `{code}` is not registered in registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(HaulRefusal::proof_failed(format!(
                "refusal code `{code}` exit mismatch vs registries/refusals.toml: expected {expected_exit}, got {actual_exit}"
            )));
        }
    }
    Ok(())
}

// ============================================================================
// 6. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_haul_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_HAUL_01_MUTATED_CONTROLS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-HAUL-01` (24/24).
pub fn gate_haul_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_HAUL_01_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateHaul01V1`.
///
/// Consumes only `bundle.inputs` (verifying all 24 pinned fixture digests) and the trust-root-
/// validated typed `argv` (`--mode deterministic --cut <cut>`), evaluates all 24 cases plus the
/// registered mutated-controls verification step from scratch, and returns canonical `OutputDigest`s.
pub fn rerun_gate_haul_01_v1(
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
        detail: format!("failed parsing pinned GATE-HAUL-01 fixtures: {e}"),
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

    let mut outputs = Vec::with_capacity(GATE_HAUL_01_STEP_IDS.len() + 1);
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {e}", fix.case_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    let mut_res = run_mutated_controls(&by_step, cut_val).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: format!("mutated-controls step failed: {e}"),
        }
    })?;
    outputs.push(OutputDigest {
        name: "mutated-controls".to_string(),
        digest: mut_res.output_digest,
    });
    Ok(outputs)
}
