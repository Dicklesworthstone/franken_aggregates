//! Deterministic `GATE-BLAST-01` M0 known-answer battery (`known_answers::blast`, BD-021.04,
//! plan §§15.4–15.8, §17.4, §40.5, §41.2).
//!
//! Covers the M0 stage row:
//! 1. Reference instrument (`30 CFR §816.67`, E607–E610; synthetic reference only, never quarry
//!    law) scaled-distance `W = (D/Ds)^2` boundaries at `250 / 550 / 6,500 ft` and band edges
//!    `300/301` and `5,000/5,001 ft`, airblast `134` vs `135 dB` at `0.1 Hz` flat peak, flyrock
//!    `0.5 * D_dwelling`, and exact NIST `ft <-> m` / `lb <-> kg` rescaling invariance.
//! 2. `KA-AGG-16` synthetic instrument controls (ADJ-E1-04, G-BLAST-1, INV-BLAST-2): rolling 8 ms
//!    window max over exact timing intervals (`4 ms` -> `120%` refused `FQUARRY-REF-815` exit 7;
//!    separated > 8 ms -> `60%` pass; mutated uncertainty across boundary -> upper witness `120%`
//!    refused; missing timing/uncertainty -> `FQUARRY-REF-818` exit 4); incomparable airblast bases
//!    (flat peak vs dBC slow, cutoff/calibration mismatch -> `FQUARRY-REF-818` exit 4); three
//!    independent flyrock geometries with controlled-area protrusion (`FQUARRY-REF-815` exit 7);
//!    unapproved fitted curve, wrong-date and wrong-instrument revisions (`FQUARRY-REF-818` exit 4);
//!    and a dated `AuthorizedAlternative` pass.
//! 3. Extraction mass & water closure (`INV-BLAST-1`, ADR-BLAST-03, §13): atomic multi-domain
//!    `CustodyMass` / `WaterQuanta` debits & credits (100 dry st = 95 host rock + 5 clay -> 90 ROM,
//!    8 oversize, and 2 spoil; separate exact water balance), omitted second-domain debit refusal
//!    (`FQUARRY-REF-117` exit 3) before any write, stale revision & conflicting retry refusal
//!    (`FQUARRY-REF-817` exit 6) before any debit, exact `effect_key` retry dedup (0 extra debits),
//!    and PA DEP `n = 139` (`0.517 / 0.650 / 0.924 lb/st`) tagged weak prior check.
//!
//! Scope split: plan §15.8 fixture 3 (same-median / different-fines challenge, `FQUARRY-REF-816`)
//! belongs to the M1 stage owned by `BD-030` and is recorded as reserved/unclaimed here.
//!
//! Architecture & independence invariants (ADR-VERIFY-04, ADR-VERIFY-06, `G-SCOPE-1`):
//! - Std-only, zero floats (`f32`/`f64`), `#![forbid(unsafe_code)]`, zero `fquarry-core` / `toml`.
//! - Fixture-local mirrors of §15.4 and §17.4 types (`BD-030.02` and `BD-028` own M1 production).
//! - Zero refusal-code echoing and zero case-ID branching: every emitted value and refusal comes
//!   strictly from evaluating the typed oracle functions and is checked against `[expected]`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::gcd_u128;
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

/// Canonical gate identifier for `GATE-BLAST-01`.
pub const GATE_BLAST_01_ID: &str = "GATE-BLAST-01";
/// Canonical M0 roster identifier for `GATE-BLAST-01`.
pub const GATE_BLAST_01_ROSTER_ID: &str = "gate-blast-01-m0-v1";
/// Canonical M0 evidence cut bound into trust-root registrations and step logs.
pub const GATE_BLAST_01_CUT: &str = "m0-gate-blast-01-cut-001";

/// Exact NIST international foot in meters: `0.3048 m/ft = 381 / 1250`.
pub const METERS_PER_FOOT_NUM: i128 = 381;
pub const METERS_PER_FOOT_DEN: u128 = 1_250;

/// Exact NIST international avoirdupois pound in kilograms: `0.45359237 kg/lb = 45_359_237 / 100_000_000`.
pub const KG_PER_POUND_NUM: i128 = 45_359_237;
pub const KG_PER_POUND_DEN: u128 = 100_000_000;

/// Canonical refusal codes and exit codes verified against `registries/refusals.toml`.
pub const FQUARRY_REF_117: &str = "FQUARRY-REF-117";
pub const FQUARRY_REF_117_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_815: &str = "FQUARRY-REF-815";
pub const FQUARRY_REF_815_EXIT: u8 = 7;
pub const FQUARRY_REF_816: &str = "FQUARRY-REF-816";
pub const FQUARRY_REF_816_EXIT: u8 = 4;
pub const FQUARRY_REF_817: &str = "FQUARRY-REF-817";
pub const FQUARRY_REF_817_EXIT: u8 = 6;
pub const FQUARRY_REF_818: &str = "FQUARRY-REF-818";
pub const FQUARRY_REF_818_EXIT: u8 = 4;

/// Complete list of refusal codes and exit codes that `GATE-BLAST-01` binds to
/// `registries/refusals.toml` (includes M1-reserved `FQUARRY-REF-816` for registry parity).
pub const REGISTERED_BLAST_REFUSALS: [(&str, u8); 6] = [
    (FQUARRY_REF_117, FQUARRY_REF_117_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_815, FQUARRY_REF_815_EXIT),
    (FQUARRY_REF_816, FQUARRY_REF_816_EXIT),
    (FQUARRY_REF_817, FQUARRY_REF_817_EXIT),
    (FQUARRY_REF_818, FQUARRY_REF_818_EXIT),
];

/// Plan §15.8 fixture 3 scope reservation (M1 stage owned by BD-030, NOT claimed in M0).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservedFutureStage {
    pub fixture_name: String,
    pub milestone: String,
    pub owner_bead: String,
    pub refusal_code: String,
    pub refusal_exit: u8,
    pub claimed_in_m0: bool,
}

/// Returns the M1-reserved stage record for plan §15.8 fixture 3 (`FQUARRY-REF-816`, BD-030).
pub fn m1_reserved_fixture_3_stage() -> ReservedFutureStage {
    ReservedFutureStage {
        fixture_name: "same-median-different-fines-challenge-pair".to_string(),
        milestone: "M1".to_string(),
        owner_bead: "BD-030".to_string(),
        refusal_code: FQUARRY_REF_816.to_string(),
        refusal_exit: FQUARRY_REF_816_EXIT,
        claimed_in_m0: false,
    }
}

/// Ordered step IDs of all 9 frozen `GATE-BLAST-01` M0 fixtures.
pub const GATE_BLAST_01_STEP_IDS: [&str; 9] = [
    "blast-01-ref-boundaries",
    "blast-02-ka16-window-4ms",
    "blast-03-ka16-window-separated",
    "blast-04-ka16-window-uncertainty",
    "blast-05-ka16-airblast-basis",
    "blast-06-ka16-flyrock-protrusion",
    "blast-07-ka16-method-instrument",
    "blast-08-extraction-closure",
    "blast-09-extraction-negatives",
];

/// Ordered step IDs of the 6 registered negative / mutated controls executed inside
/// `run_mutated_controls` and bound into `OperatingCharacteristic::Deterministic`.
pub const GATE_BLAST_01_MUTATED_CONTROL_IDS: [&str; 6] = [
    "blast-02-ka16-window-4ms",
    "blast-04-ka16-window-uncertainty",
    "blast-05-ka16-airblast-basis",
    "blast-06-ka16-flyrock-protrusion",
    "blast-07-ka16-method-instrument",
    "blast-09-extraction-negatives",
];

/// Compile-time pinned copies of all 9 frozen TOML fixtures.
pub const PINNED_GATE_BLAST_01_FIXTURES: [(&str, &str); 9] = [
    (
        "blast-01-ref-boundaries",
        include_str!("../../fixtures/known_answers/gate-blast-01/blast-01-ref-boundaries.toml"),
    ),
    (
        "blast-02-ka16-window-4ms",
        include_str!("../../fixtures/known_answers/gate-blast-01/blast-02-ka16-window-4ms.toml"),
    ),
    (
        "blast-03-ka16-window-separated",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-03-ka16-window-separated.toml"
        ),
    ),
    (
        "blast-04-ka16-window-uncertainty",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-04-ka16-window-uncertainty.toml"
        ),
    ),
    (
        "blast-05-ka16-airblast-basis",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-05-ka16-airblast-basis.toml"
        ),
    ),
    (
        "blast-06-ka16-flyrock-protrusion",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-06-ka16-flyrock-protrusion.toml"
        ),
    ),
    (
        "blast-07-ka16-method-instrument",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-07-ka16-method-instrument.toml"
        ),
    ),
    (
        "blast-08-extraction-closure",
        include_str!("../../fixtures/known_answers/gate-blast-01/blast-08-extraction-closure.toml"),
    ),
    (
        "blast-09-extraction-negatives",
        include_str!(
            "../../fixtures/known_answers/gate-blast-01/blast-09-extraction-negatives.toml"
        ),
    ),
];

// ============================================================================
// 1. Typed refusal and exact zero-float rational arithmetic
// ============================================================================

/// Typed domain or proof refusal emitted by the `GATE-BLAST-01` verifier oracle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlastRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl BlastRefusal {
    pub fn unclosed_mass_or_water(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_117.to_string(),
            exit_code: FQUARRY_REF_117_EXIT,
            detail: detail.into(),
        }
    }

    pub fn limit_exceeded(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_815.to_string(),
            exit_code: FQUARRY_REF_815_EXIT,
            detail: detail.into(),
        }
    }

    pub fn stale_or_double_debit(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_817.to_string(),
            exit_code: FQUARRY_REF_817_EXIT,
            detail: detail.into(),
        }
    }

    pub fn missing_evidence_or_auth(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_818.to_string(),
            exit_code: FQUARRY_REF_818_EXIT,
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
}

impl fmt::Display for BlastRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for BlastRefusal {}

/// Exact reduced signed rational `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlastRatio {
    num: i128,
    den: u128,
}

impl BlastRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, BlastRefusal> {
        if den == 0 {
            return Err(BlastRefusal::proof_failed("BlastRatio zero denominator"));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let abs = num.unsigned_abs();
        let g = gcd_u128(abs, den);
        let red_abs = abs / g;
        let red_den = den / g;
        let red_num = if num < 0 {
            if red_abs == i128::MIN.unsigned_abs() {
                i128::MIN
            } else {
                let pos = i128::try_from(red_abs)
                    .map_err(|_| BlastRefusal::proof_failed("BlastRatio numerator overflow"))?;
                pos.checked_neg().ok_or_else(|| {
                    BlastRefusal::proof_failed("BlastRatio numerator negation overflow")
                })?
            }
        } else {
            i128::try_from(red_abs)
                .map_err(|_| BlastRefusal::proof_failed("BlastRatio numerator overflow"))?
        };
        Ok(Self {
            num: red_num,
            den: red_den,
        })
    }

    pub const fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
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

    pub fn canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    /// Parse canonical rational `"num/den"` or integer `"num"` (rejecting floats and trailing junk).
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        let s = raw.trim();
        if s.is_empty() || s.contains('.') || s.contains('e') || s.contains('E') {
            return Err(BlastRefusal::proof_failed(format!(
                "invalid exact rational literal `{raw}`"
            )));
        }
        if let Some((n_str, d_str)) = s.split_once('/') {
            let n = n_str.trim().parse::<i128>().map_err(|e| {
                BlastRefusal::proof_failed(format!("invalid numerator in `{raw}`: {e}"))
            })?;
            let d = d_str.trim().parse::<u128>().map_err(|e| {
                BlastRefusal::proof_failed(format!("invalid denominator in `{raw}`: {e}"))
            })?;
            Self::new(n, d)
        } else {
            let n = s.parse::<i128>().map_err(|e| {
                BlastRefusal::proof_failed(format!("invalid integer rational `{raw}`: {e}"))
            })?;
            Ok(Self::from_int(n))
        }
    }

    pub fn checked_neg(self) -> Result<Self, BlastRefusal> {
        let n = self
            .num
            .checked_neg()
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio negation overflow"))?;
        Self::new(n, self.den)
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, BlastRefusal> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, BlastRefusal> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, BlastRefusal> {
        let common = gcd_u128(self.den, rhs.den);
        let left_scale = rhs.den / common;
        let right_scale = self.den / common;
        let left = self
            .num
            .unsigned_abs()
            .checked_mul(left_scale)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio add/sub overflow"))?;
        let right = rhs
            .num
            .unsigned_abs()
            .checked_mul(right_scale)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio add/sub overflow"))?;
        let left_neg = self.num < 0;
        let right_neg = (rhs.num < 0) ^ subtract;
        let (mag, neg) = if left_neg == right_neg {
            (
                left.checked_add(right)
                    .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio sum overflow"))?,
                left_neg,
            )
        } else if left >= right {
            (left - right, left_neg)
        } else {
            (right - left, right_neg)
        };
        if mag == 0 {
            return Ok(Self::zero());
        }
        let reduce = gcd_u128(mag, common);
        let den = right_scale
            .checked_mul(rhs.den / reduce)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio denominator overflow"))?;
        from_signed_mag(mag / reduce, neg, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, BlastRefusal> {
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let cross_l = gcd_u128(left, rhs.den);
        let cross_r = gcd_u128(right, self.den);
        let mag = (left / cross_l)
            .checked_mul(right / cross_r)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio mul numerator overflow"))?;
        let den = (self.den / cross_r)
            .checked_mul(rhs.den / cross_l)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio mul denominator overflow"))?;
        from_signed_mag(mag, (self.num < 0) ^ (rhs.num < 0), den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, BlastRefusal> {
        if rhs.num == 0 {
            return Err(BlastRefusal::proof_failed("BlastRatio division by zero"));
        }
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let cross_n = gcd_u128(left, right);
        let cross_d = gcd_u128(rhs.den, self.den);
        let mag = (left / cross_n)
            .checked_mul(rhs.den / cross_d)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio div numerator overflow"))?;
        let den = (self.den / cross_d)
            .checked_mul(right / cross_n)
            .ok_or_else(|| BlastRefusal::proof_failed("BlastRatio div denominator overflow"))?;
        from_signed_mag(mag, (self.num < 0) ^ (rhs.num < 0), den)
    }

    pub fn checked_square(self) -> Result<Self, BlastRefusal> {
        self.checked_mul(self)
    }
}

fn from_signed_mag(mag: u128, neg: bool, den: u128) -> Result<BlastRatio, BlastRefusal> {
    if den == 0 {
        return Err(BlastRefusal::proof_failed("BlastRatio zero denominator"));
    }
    let g = gcd_u128(mag, den);
    let red_mag = mag / g;
    let red_den = den / g;
    let num = if neg && red_mag == i128::MIN.unsigned_abs() {
        i128::MIN
    } else {
        let v = i128::try_from(red_mag)
            .map_err(|_| BlastRefusal::proof_failed("BlastRatio signed magnitude overflow"))?;
        if neg { -v } else { v }
    };
    BlastRatio::new(num, red_den)
}

fn compare_unsigned_ratios(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let q = (a / b).cmp(&(c / d));
        let rem = (a % b, c % d);
        let res = if q != Ordering::Equal {
            q
        } else if rem.0 == 0 || rem.1 == 0 {
            rem.0.cmp(&rem.1)
        } else {
            (a, b, c, d) = (b, rem.0, d, rem.1);
            reverse = !reverse;
            continue;
        };
        return if reverse { res.reverse() } else { res };
    }
}

impl Ord for BlastRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        let ln = self.num < 0;
        let rn = other.num < 0;
        if ln != rn {
            return rn.cmp(&ln);
        }
        let abs_ord = compare_unsigned_ratios(
            self.num.unsigned_abs(),
            self.den,
            other.num.unsigned_abs(),
            other.den,
        );
        if ln { abs_ord.reverse() } else { abs_ord }
    }
}

impl PartialOrd for BlastRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BlastRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

// ============================================================================
// 2. Typed physical units (ft <-> m, lb <-> kg exact NIST conversions)
// ============================================================================

/// Distance unit for blast receptors and flyrock geometry (`ft <-> m` exact).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DistanceUnit {
    Foot,
    Meter,
}

/// Typed exact distance quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DistanceQty {
    pub amount: BlastRatio,
    pub unit: DistanceUnit,
}

impl DistanceQty {
    pub const fn feet(amount: BlastRatio) -> Self {
        Self {
            amount,
            unit: DistanceUnit::Foot,
        }
    }

    pub const fn meters(amount: BlastRatio) -> Self {
        Self {
            amount,
            unit: DistanceUnit::Meter,
        }
    }

    /// Convert exactly to feet using NIST international foot `1 ft = 381/1250 m`.
    pub fn to_feet(self) -> Result<BlastRatio, BlastRefusal> {
        match self.unit {
            DistanceUnit::Foot => Ok(self.amount),
            DistanceUnit::Meter => {
                let factor = BlastRatio::new(METERS_PER_FOOT_NUM, METERS_PER_FOOT_DEN)?;
                self.amount.checked_div(factor)
            }
        }
    }

    /// Convert exactly to meters using NIST international foot `1 ft = 381/1250 m`.
    pub fn to_meters(self) -> Result<BlastRatio, BlastRefusal> {
        match self.unit {
            DistanceUnit::Meter => Ok(self.amount),
            DistanceUnit::Foot => {
                let factor = BlastRatio::new(METERS_PER_FOOT_NUM, METERS_PER_FOOT_DEN)?;
                self.amount.checked_mul(factor)
            }
        }
    }

    /// Convert to target `DistanceUnit`.
    pub fn convert_to(self, target: DistanceUnit) -> Result<Self, BlastRefusal> {
        let amount = match target {
            DistanceUnit::Foot => self.to_feet()?,
            DistanceUnit::Meter => self.to_meters()?,
        };
        Ok(Self {
            amount,
            unit: target,
        })
    }
}

/// Explosive charge mass unit (`lb <-> kg` exact).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChargeMassUnit {
    Pound,
    Kilogram,
}

/// Typed exact explosive charge mass quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeMassQty {
    pub amount: BlastRatio,
    pub unit: ChargeMassUnit,
}

impl ChargeMassQty {
    pub const fn pounds(amount: BlastRatio) -> Self {
        Self {
            amount,
            unit: ChargeMassUnit::Pound,
        }
    }

    pub const fn kilograms(amount: BlastRatio) -> Self {
        Self {
            amount,
            unit: ChargeMassUnit::Kilogram,
        }
    }

    /// Convert exactly to pounds using NIST `1 lb = 45_359_237 / 100_000_000 kg`.
    pub fn to_pounds(self) -> Result<BlastRatio, BlastRefusal> {
        match self.unit {
            ChargeMassUnit::Pound => Ok(self.amount),
            ChargeMassUnit::Kilogram => {
                let factor = BlastRatio::new(KG_PER_POUND_NUM, KG_PER_POUND_DEN)?;
                self.amount.checked_div(factor)
            }
        }
    }

    /// Convert exactly to kilograms using NIST `1 lb = 45_359_237 / 100_000_000 kg`.
    pub fn to_kilograms(self) -> Result<BlastRatio, BlastRefusal> {
        match self.unit {
            ChargeMassUnit::Kilogram => Ok(self.amount),
            ChargeMassUnit::Pound => {
                let factor = BlastRatio::new(KG_PER_POUND_NUM, KG_PER_POUND_DEN)?;
                self.amount.checked_mul(factor)
            }
        }
    }

    /// Convert to target `ChargeMassUnit`.
    pub fn convert_to(self, target: ChargeMassUnit) -> Result<Self, BlastRefusal> {
        let amount = match target {
            ChargeMassUnit::Pound => self.to_pounds()?,
            ChargeMassUnit::Kilogram => self.to_kilograms()?,
        };
        Ok(Self {
            amount,
            unit: target,
        })
    }
}

// ============================================================================
// 3. Fixture-local §15.4 and §17.4 domain mirrors and independent oracles
// ============================================================================

/// Outcome of a single hard limit check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LimitDisposition {
    Pass,
    Exceeded,
}

/// Synthetic reference scaled-distance band (`30 CFR §816.67`, E607–E610).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaledDistanceBand {
    pub ds: BlastRatio,
    pub ppv_cap_ips: BlastRatio,
}

/// Select the `30 CFR §816.67` synthetic reference band for distance `D > 0`:
/// - `0 < D <= 300 ft`: `Ds = 50`, PPV cap `1.25 in/s` (`5/4`)
/// - `300 < D <= 5,000 ft`: `Ds = 55`, PPV cap `1.00 in/s` (`1/1`)
/// - `D > 5,000 ft`: `Ds = 65`, PPV cap `0.75 in/s` (`3/4`)
pub fn select_scaled_distance_band(
    distance: DistanceQty,
) -> Result<ScaledDistanceBand, BlastRefusal> {
    let d_ft = distance.to_feet()?;
    if !d_ft.is_positive() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "receptor distance must be strictly positive",
        ));
    }
    let band = if d_ft <= BlastRatio::from_int(300) {
        ScaledDistanceBand {
            ds: BlastRatio::from_int(50),
            ppv_cap_ips: BlastRatio::new(5, 4)?,
        }
    } else if d_ft <= BlastRatio::from_int(5_000) {
        ScaledDistanceBand {
            ds: BlastRatio::from_int(55),
            ppv_cap_ips: BlastRatio::from_int(1),
        }
    } else {
        ScaledDistanceBand {
            ds: BlastRatio::from_int(65),
            ppv_cap_ips: BlastRatio::new(3, 4)?,
        }
    };
    Ok(band)
}

/// Compute exact maximum charge per 8-ms delay `W_max = (D_ft / Ds)^2` in pounds.
pub fn max_charge_per_delay_lb(distance: DistanceQty) -> Result<BlastRatio, BlastRefusal> {
    let band = select_scaled_distance_band(distance)?;
    let d_ft = distance.to_feet()?;
    let ratio = d_ft.checked_div(band.ds)?;
    ratio.checked_square()
}

/// Evaluate a charge against `W_max = (D/Ds)^2` (`W <= W_max` passes; `W > W_max` refuses
/// `FQUARRY-REF-815`, exit 7).
pub fn evaluate_scaled_distance_limit(
    distance: DistanceQty,
    charge: ChargeMassQty,
) -> Result<BlastRatio, BlastRefusal> {
    let w_lb = charge.to_pounds()?;
    if w_lb.is_negative() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "charge mass cannot be negative",
        ));
    }
    let w_max = max_charge_per_delay_lb(distance)?;
    if w_lb > w_max {
        return Err(BlastRefusal::limit_exceeded(format!(
            "charge {w_lb} lb exceeds scaled-distance limit W_max = {w_max} lb"
        )));
    }
    Ok(w_max)
}

/// Closed millisecond witness window `[start_ms, end_ms]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWindow {
    pub start_ms: BlastRatio,
    pub end_ms: BlastRatio,
}

/// Single hole/deck charge with nominal firing time in milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedCharge {
    pub hole_id: String,
    pub nominal_time_ms: BlastRatio,
    pub charge: ChargeMassQty,
}

/// Symmetric timing interval uncertainty specification (`[t - half_width, t + half_width]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimingUncertaintySpec {
    pub half_width_ms: BlastRatio,
}

/// Fixture-local mirror of §15.4 `ChargeWindowCertificate`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeWindowCertificate {
    pub timing_charge_record: String,
    pub timing_uncertainty: String,
    pub method: String,
    pub upper_max_charge: ChargeMassQty,
    pub witness_window: TimeWindow,
    pub calculation: String,
}

/// Compute the exact worst-case (upper-witness) rolling `window_ms` maximum charge over arbitrary
/// firing intervals `(lo_ms, hi_ms, charge_lb)`.
///
/// Proof: a subset `S` can be realized inside some closed window `[a, a + L]` with
/// `tau_i in [lo_i, hi_i]` iff `[lo_i, hi_i]` intersects `[a, a + L]` for all `i in S`, which
/// holds iff `a in [lo_i - L, hi_i]` for all `i in S`. Evaluating all sorted unique endpoints
/// `{lo_i - L} U {hi_i}` is therefore exact, permutation-invariant, monotone in charge weights,
/// and monotone non-decreasing under uncertainty widening.
pub fn compute_upper_window_max(
    intervals: &[(BlastRatio, BlastRatio, BlastRatio)],
    window_ms: BlastRatio,
) -> Result<(BlastRatio, TimeWindow), BlastRefusal> {
    if window_ms.is_negative() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "rolling window length cannot be negative",
        ));
    }
    if intervals.is_empty() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "timing charge record is empty",
        ));
    }

    let mut expanded: Vec<(BlastRatio, BlastRatio, BlastRatio, BlastRatio, BlastRatio)> =
        Vec::with_capacity(intervals.len());
    let mut candidates: BTreeSet<BlastRatio> = BTreeSet::new();

    for &(lo, hi, w) in intervals {
        if lo > hi {
            return Err(BlastRefusal::missing_evidence_or_auth(
                "timing interval has lo > hi",
            ));
        }
        if w.is_negative() {
            return Err(BlastRefusal::missing_evidence_or_auth(
                "charge weight cannot be negative",
            ));
        }
        let a_lo = lo.checked_sub(window_ms)?;
        candidates.insert(a_lo);
        candidates.insert(hi);
        expanded.push((lo, hi, a_lo, hi, w));
    }

    let mut best_sum: Option<BlastRatio> = None;
    let mut best_window: Option<TimeWindow> = None;

    for &a in &candidates {
        let mut sum = BlastRatio::zero();
        let mut min_tau: Option<BlastRatio> = None;
        for &(lo, _hi, a_lo, a_hi, w) in &expanded {
            if a >= a_lo && a <= a_hi {
                sum = sum.checked_add(w)?;
                let tau = if lo > a { lo } else { a };
                min_tau = Some(match min_tau {
                    Some(cur) if cur <= tau => cur,
                    _ => tau,
                });
            }
        }
        if let Some(w_start) = min_tau {
            let is_better = match best_sum {
                None => true,
                Some(cur) => sum > cur,
            };
            if is_better {
                let w_end = w_start.checked_add(window_ms)?;
                best_sum = Some(sum);
                best_window = Some(TimeWindow {
                    start_ms: w_start,
                    end_ms: w_end,
                });
            }
        }
    }

    match (best_sum, best_window) {
        (Some(s), Some(w)) => Ok((s, w)),
        _ => Err(BlastRefusal::missing_evidence_or_auth(
            "failed to compute charge window witness",
        )),
    }
}

/// Result of evaluating a rolling charge-window certificate against a governing charge limit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeWindowEvaluation {
    pub certificate: ChargeWindowCertificate,
    pub fraction_of_limit: BlastRatio,
}

/// Evaluate a rolling-window charge check with interval uncertainty.
///
/// Missing timing record or uncertainty spec -> `FQUARRY-REF-818` (exit 4).
/// Certified upper maximum exceeding `limit` -> `FQUARRY-REF-815` (exit 7).
pub fn evaluate_rolling_charge_window(
    charges: Option<&[TimedCharge]>,
    uncertainty: Option<&TimingUncertaintySpec>,
    window_ms: BlastRatio,
    limit: ChargeMassQty,
) -> Result<ChargeWindowEvaluation, BlastRefusal> {
    let Some(charges) = charges else {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "timing charge record is absent",
        ));
    };
    if charges.is_empty() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "timing charge record contains no charges",
        ));
    }
    let Some(unc) = uncertainty else {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "timing uncertainty specification is absent",
        ));
    };
    if unc.half_width_ms.is_negative() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "timing uncertainty half-width cannot be negative",
        ));
    }
    let limit_lb = limit.to_pounds()?;
    if !limit_lb.is_positive() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "charge limit must be strictly positive",
        ));
    }

    let mut intervals = Vec::with_capacity(charges.len());
    for c in charges {
        let lo = c.nominal_time_ms.checked_sub(unc.half_width_ms)?;
        let hi = c.nominal_time_ms.checked_add(unc.half_width_ms)?;
        let w_lb = c.charge.to_pounds()?;
        intervals.push((lo, hi, w_lb));
    }

    let (upper_lb, witness_window) = compute_upper_window_max(&intervals, window_ms)?;
    let fraction_of_limit = upper_lb.checked_div(limit_lb)?;
    let cert = ChargeWindowCertificate {
        timing_charge_record: format!("record:{}holes", charges.len()),
        timing_uncertainty: format!("+/-{}ms", unc.half_width_ms),
        method: format!("rolling-{}ms-upper-witness", window_ms),
        upper_max_charge: ChargeMassQty::pounds(upper_lb),
        witness_window,
        calculation: format!(
            "upper_max_lb={upper_lb};limit_lb={limit_lb};ratio={fraction_of_limit}"
        ),
    };

    if upper_lb > limit_lb {
        return Err(BlastRefusal::limit_exceeded(format!(
            "rolling {window_ms} ms upper max {upper_lb} lb ({fraction_of_limit} of limit) exceeds {limit_lb} lb in [{}, {}]",
            witness_window.start_ms, witness_window.end_ms
        )));
    }

    Ok(ChargeWindowEvaluation {
        certificate: cert,
        fraction_of_limit,
    })
}

/// Fixture-local mirror of §15.4 `AcousticWeighting`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AcousticWeighting {
    FlatLinear,
    CWeighted,
}

impl AcousticWeighting {
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        match raw.trim() {
            "FlatLinear" => Ok(Self::FlatLinear),
            "CWeighted" => Ok(Self::CWeighted),
            other => Err(BlastRefusal::missing_evidence_or_auth(format!(
                "unknown acoustic weighting `{other}`"
            ))),
        }
    }
}

/// Fixture-local mirror of §15.4 `InstrumentResponse`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstrumentResponse {
    Peak,
    Slow,
}

impl InstrumentResponse {
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        match raw.trim() {
            "Peak" => Ok(Self::Peak),
            "Slow" => Ok(Self::Slow),
            other => Err(BlastRefusal::missing_evidence_or_auth(format!(
                "unknown instrument response `{other}`"
            ))),
        }
    }
}

/// Fixture-local mirror of §15.4 `AirblastMeasurementBasis`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirblastMeasurementBasis {
    pub low_frequency_cutoff_hz: BlastRatio,
    pub weighting: AcousticWeighting,
    pub response: InstrumentResponse,
    pub calibration: String,
}

/// Governing airblast criterion bound to its required measurement basis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AirblastCriterion {
    pub basis: AirblastMeasurementBasis,
    pub max_db: BlastRatio,
}

/// Evaluate an airblast reading against a governing criterion.
///
/// Unmatched cutoff/weighting/response or missing calibration -> `FQUARRY-REF-818` (exit 4).
/// Matched reading exceeding `max_db` -> `FQUARRY-REF-815` (exit 7).
pub fn evaluate_airblast(
    reading_db: BlastRatio,
    reading_basis: &AirblastMeasurementBasis,
    criterion: &AirblastCriterion,
) -> Result<LimitDisposition, BlastRefusal> {
    if reading_basis.calibration.trim().is_empty() || criterion.basis.calibration.trim().is_empty()
    {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "airblast calibration reference is missing",
        ));
    }
    if reading_basis.weighting != criterion.basis.weighting
        || reading_basis.response != criterion.basis.response
        || reading_basis.low_frequency_cutoff_hz != criterion.basis.low_frequency_cutoff_hz
    {
        return Err(BlastRefusal::missing_evidence_or_auth(format!(
            "incomparable airblast measurement bases: reading ({} Hz, {:?}, {:?}) vs criterion ({} Hz, {:?}, {:?})",
            reading_basis.low_frequency_cutoff_hz,
            reading_basis.weighting,
            reading_basis.response,
            criterion.basis.low_frequency_cutoff_hz,
            criterion.basis.weighting,
            criterion.basis.response
        )));
    }
    if reading_db > criterion.max_db {
        return Err(BlastRefusal::limit_exceeded(format!(
            "airblast reading {reading_db} dB exceeds limit {} dB on matched basis",
            criterion.max_db
        )));
    }
    Ok(LimitDisposition::Pass)
}

/// Exact geometric inputs for the three independent flyrock checks (§15.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlyrockGeometryInput {
    pub footprint: String,
    pub receptor_distance: DistanceQty,
    pub throw_to_receptor: DistanceQty,
    pub permit_distance: DistanceQty,
    pub throw_to_permit: DistanceQty,
    pub controlled_distance: DistanceQty,
    pub throw_to_controlled: DistanceQty,
}

/// Fixture-local mirror of §15.4 `FlyrockDisposition`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlyrockDisposition {
    pub footprint: String,
    pub receptor_half_distance: LimitDisposition,
    pub permit_boundary: LimitDisposition,
    pub controlled_area: LimitDisposition,
}

impl FlyrockDisposition {
    pub const fn all_pass(&self) -> bool {
        matches!(
            (
                self.receptor_half_distance,
                self.permit_boundary,
                self.controlled_area
            ),
            (
                LimitDisposition::Pass,
                LimitDisposition::Pass,
                LimitDisposition::Pass
            )
        )
    }
}

/// Inspect all three flyrock geometries independently (returning exact per-geometry dispositions).
pub fn inspect_flyrock_geometries(
    input: &FlyrockGeometryInput,
) -> Result<FlyrockDisposition, BlastRefusal> {
    let d_rec = input.receptor_distance.to_feet()?;
    let t_rec = input.throw_to_receptor.to_feet()?;
    let d_perm = input.permit_distance.to_feet()?;
    let t_perm = input.throw_to_permit.to_feet()?;
    let d_ctrl = input.controlled_distance.to_feet()?;
    let t_ctrl = input.throw_to_controlled.to_feet()?;

    if !d_rec.is_positive() || !d_perm.is_positive() || !d_ctrl.is_positive() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "flyrock boundary distances must be strictly positive",
        ));
    }
    if t_rec.is_negative() || t_perm.is_negative() || t_ctrl.is_negative() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "flyrock throw distances cannot be negative",
        ));
    }

    let half_d = d_rec.checked_div(BlastRatio::from_int(2))?;
    let receptor_half_distance = if t_rec <= half_d {
        LimitDisposition::Pass
    } else {
        LimitDisposition::Exceeded
    };
    let permit_boundary = if t_perm <= d_perm {
        LimitDisposition::Pass
    } else {
        LimitDisposition::Exceeded
    };
    let controlled_area = if t_ctrl <= d_ctrl {
        LimitDisposition::Pass
    } else {
        LimitDisposition::Exceeded
    };

    Ok(FlyrockDisposition {
        footprint: input.footprint.clone(),
        receptor_half_distance,
        permit_boundary,
        controlled_area,
    })
}

/// Evaluate flyrock across all three independent geometries; any single exceedance refuses
/// `FQUARRY-REF-815` (exit 7).
pub fn evaluate_flyrock(input: &FlyrockGeometryInput) -> Result<FlyrockDisposition, BlastRefusal> {
    let disp = inspect_flyrock_geometries(input)?;
    if !disp.all_pass() {
        return Err(BlastRefusal::limit_exceeded(format!(
            "flyrock footprint `{}` breached limit(s): receptor_half={:?}, permit={:?}, controlled={:?}",
            disp.footprint, disp.receptor_half_distance, disp.permit_boundary, disp.controlled_area
        )));
    }
    Ok(disp)
}

/// Dated approval reference for `BlastRuleMethod::AuthorizedAlternative`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodAuthorizationRef {
    pub authorization_id: String,
    pub instrument_id: String,
    pub model_id: String,
    pub valid_from_day: u32,
    pub valid_to_day: u32,
    pub authorized: bool,
}

/// Fixture-local mirror of §15.4 `BlastRuleMethod`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlastRuleMethod {
    ScaledDistance {
        criterion: String,
        window: String,
    },
    MeasuredPpv {
        limits: String,
    },
    FrequencyCriterion {
        limits: String,
    },
    AuthorizedAlternative {
        base: String,
        model: String,
        approval: Option<MethodAuthorizationRef>,
    },
}

/// Dated governing blast instrument (§23 / §15.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoverningInstrument {
    pub instrument_id: String,
    pub revision_id: String,
    pub effective_from_day: u32,
    pub effective_to_day: u32,
}

/// Fixture-local mirror of §15.4 `BlastLimitCertificate` (always carrying `NoClaimFlags::FALSE`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlastLimitCertificate {
    pub instrument_id: String,
    pub revision_id: String,
    pub method: BlastRuleMethod,
    pub shot_day: u32,
    pub predicted_ppv_ips: BlastRatio,
    pub ppv_cap_ips: BlastRatio,
    pub method_authorization: Option<MethodAuthorizationRef>,
    pub no_claim: NoClaimFlags,
}

/// Enforce `G-BLAST-1` and `INV-BLAST-2`: verify governing instrument identity, date validity,
/// method authorization (an unapproved fitted curve carries zero authorization -> `FQUARRY-REF-818`
/// exit 4), and hard PPV envelope (`FQUARRY-REF-815` exit 7).
pub fn evaluate_method_and_instrument(
    governing: &GoverningInstrument,
    proposal_instrument_id: &str,
    proposal_revision_id: &str,
    shot_day: u32,
    method: BlastRuleMethod,
    predicted_ppv_ips: BlastRatio,
    ppv_cap_ips: BlastRatio,
) -> Result<BlastLimitCertificate, BlastRefusal> {
    if proposal_instrument_id != governing.instrument_id
        || proposal_revision_id != governing.revision_id
    {
        return Err(BlastRefusal::missing_evidence_or_auth(format!(
            "wrong instrument certificate: proposal ({proposal_instrument_id}, {proposal_revision_id}) != governing ({}, {})",
            governing.instrument_id, governing.revision_id
        )));
    }
    if shot_day < governing.effective_from_day || shot_day > governing.effective_to_day {
        return Err(BlastRefusal::missing_evidence_or_auth(format!(
            "wrong-date instrument revision: shot_day {shot_day} outside [{}, {}]",
            governing.effective_from_day, governing.effective_to_day
        )));
    }
    let method_authorization = match &method {
        BlastRuleMethod::AuthorizedAlternative {
            model, approval, ..
        } => {
            let Some(auth) = approval else {
                return Err(BlastRefusal::missing_evidence_or_auth(format!(
                    "unapproved fitted curve `{model}` carries zero method authorization (INV-BLAST-2)"
                )));
            };
            if !auth.authorized
                || auth.authorization_id.trim().is_empty()
                || auth.instrument_id != governing.instrument_id
                || auth.model_id != *model
                || shot_day < auth.valid_from_day
                || shot_day > auth.valid_to_day
            {
                return Err(BlastRefusal::missing_evidence_or_auth(format!(
                    "method authorization `{}` invalid for instrument `{}` / model `{model}` on day {shot_day}",
                    auth.authorization_id, governing.instrument_id
                )));
            }
            Some(auth.clone())
        }
        BlastRuleMethod::ScaledDistance { .. }
        | BlastRuleMethod::MeasuredPpv { .. }
        | BlastRuleMethod::FrequencyCriterion { .. } => None,
    };

    if predicted_ppv_ips.is_negative() || !ppv_cap_ips.is_positive() {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "invalid PPV prediction or cap",
        ));
    }
    if predicted_ppv_ips > ppv_cap_ips {
        return Err(BlastRefusal::limit_exceeded(format!(
            "predicted PPV {predicted_ppv_ips} in/s exceeds cap {ppv_cap_ips} in/s"
        )));
    }

    Ok(BlastLimitCertificate {
        instrument_id: governing.instrument_id.clone(),
        revision_id: governing.revision_id.clone(),
        method,
        shot_day,
        predicted_ppv_ips,
        ppv_cap_ips,
        method_authorization,
        no_claim: NoClaimFlags::FALSE,
    })
}

// ============================================================================
// 4. Fixture-local §17.4 CustodyMass & §15.4 Extraction conservation / retry
// ============================================================================

/// Fixture-local mirror of §17.4 `CustodyMass` (BD-028 owns production M1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustodyMass {
    pub quantum: String,
    pub dry_by_component: Vec<(String, u128)>,
    pub water: u128,
}

impl CustodyMass {
    pub fn total_dry(&self) -> Result<u128, BlastRefusal> {
        let mut total = 0u128;
        for &(_, q) in &self.dry_by_component {
            total = total.checked_add(q).ok_or_else(|| {
                BlastRefusal::unclosed_mass_or_water("CustodyMass dry sum u128 overflow")
            })?;
        }
        Ok(total)
    }

    pub fn dry_map(&self) -> Result<BTreeMap<String, u128>, BlastRefusal> {
        let mut out = BTreeMap::new();
        for (comp, q) in &self.dry_by_component {
            if comp.trim().is_empty() {
                return Err(BlastRefusal::unclosed_mass_or_water(
                    "empty component id in CustodyMass",
                ));
            }
            let entry = out.entry(comp.clone()).or_insert(0u128);
            *entry = entry.checked_add(*q).ok_or_else(|| {
                BlastRefusal::unclosed_mass_or_water("component dry quanta u128 overflow")
            })?;
        }
        Ok(out)
    }
}

/// Fixture-local mirror of §15.4 `WaterQuanta` (exact integer count on matching `CustodyMass` quantum).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaterQuanta {
    pub quantum: String,
    pub water: u128,
}

/// Fixture-local mirror of §15.4 `ExtractionMaterialRole`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExtractionMaterialRole {
    HostRock,
    ClayDilution,
    Overburden,
}

impl ExtractionMaterialRole {
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        match raw.trim() {
            "HostRock" => Ok(Self::HostRock),
            "ClayDilution" => Ok(Self::ClayDilution),
            "Overburden" => Ok(Self::Overburden),
            other => Err(BlastRefusal::unclosed_mass_or_water(format!(
                "unknown ExtractionMaterialRole `{other}`"
            ))),
        }
    }
}

/// Fixture-local mirror of §15.4 `StrippingPhaseTag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StrippingPhaseTag {
    DevelopmentStripping,
    ProductionStripping,
    ReclamationRehandle,
}

impl StrippingPhaseTag {
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        match raw.trim() {
            "DevelopmentStripping" => Ok(Self::DevelopmentStripping),
            "ProductionStripping" => Ok(Self::ProductionStripping),
            "ReclamationRehandle" => Ok(Self::ReclamationRehandle),
            other => Err(BlastRefusal::unclosed_mass_or_water(format!(
                "unknown StrippingPhaseTag `{other}`"
            ))),
        }
    }
}

/// Destination parcel role for extraction credits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExtractionDestination {
    Rom,
    Oversize,
    WasteSpoil,
}

impl ExtractionDestination {
    pub fn parse(raw: &str) -> Result<Self, BlastRefusal> {
        match raw.trim() {
            "Rom" => Ok(Self::Rom),
            "Oversize" => Ok(Self::Oversize),
            "WasteSpoil" => Ok(Self::WasteSpoil),
            other => Err(BlastRefusal::unclosed_mass_or_water(format!(
                "unknown ExtractionDestination `{other}`"
            ))),
        }
    }
}

/// Fixture-local mirror of §15.4 `ExtractionSourceDebit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionSourceDebit {
    pub domain_id: String,
    pub expected_revision: String,
    pub exact_debit: CustodyMass,
    pub material_role: ExtractionMaterialRole,
}

/// Fixture-local mirror of §15.4 `WaterMovementCredit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaterMovementCredit {
    pub movement: String,
    pub sink_or_node: String,
    pub exact_water: WaterQuanta,
}

/// Credited ROM, oversize, or waste/spoil parcel produced by an extraction event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionParcelCredit {
    pub parcel_id: String,
    pub destination: ExtractionDestination,
    pub exact_credit: CustodyMass,
}

/// Complete extraction event payload checked atomically by `ExtractionLedger`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionEventInput {
    pub event_id: String,
    pub effect_key: String,
    pub expected_site_head: String,
    pub quantum: String,
    pub stripping_phase_tag: StrippingPhaseTag,
    pub source_debits: Vec<ExtractionSourceDebit>,
    pub parcel_credits: Vec<ExtractionParcelCredit>,
    pub water_movements: Vec<WaterMovementCredit>,
    pub no_claim: NoClaimFlags,
}

/// Per-domain reserve stock state in the fixture-local `ExtractionLedger`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainStockState {
    pub domain_id: String,
    pub current_revision: String,
    pub remaining_dry: BTreeMap<String, u128>,
    pub remaining_water: u128,
}

/// Receipt returned on committed or exactly-replayed extraction events.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommittedExtractionReceipt {
    pub event_id: String,
    pub effect_key: String,
    pub payload_digest: WireDigest,
    pub new_site_head: String,
    pub total_dry_debited: u128,
    pub total_dry_credited: u128,
    pub total_water_debited: u128,
    pub total_water_credited: u128,
    pub replayed: bool,
    pub debits_applied: u64,
}

/// Fixture-local atomic extraction ledger enforcing `INV-BLAST-1`, `FQUARRY-REF-117` (exit 3),
/// `FQUARRY-REF-817` (exit 6), and `effect_key` idempotent retry (§13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractionLedger {
    pub site_head: String,
    pub domains: BTreeMap<String, DomainStockState>,
    committed: BTreeMap<String, CommittedExtractionReceipt>,
    commit_seq: u64,
}

impl ExtractionLedger {
    pub fn new(site_head: impl Into<String>, domains: Vec<DomainStockState>) -> Self {
        let mut map = BTreeMap::new();
        for d in domains {
            map.insert(d.domain_id.clone(), d);
        }
        Self {
            site_head: site_head.into(),
            domains: map,
            committed: BTreeMap::new(),
            commit_seq: 0,
        }
    }

    pub fn domain(&self, id: &str) -> Option<&DomainStockState> {
        self.domains.get(id)
    }

    /// Atomically validate and commit `event`. Any failure leaves `self` 100% unmodified.
    pub fn commit(
        &mut self,
        event: &ExtractionEventInput,
    ) -> Result<CommittedExtractionReceipt, BlastRefusal> {
        let jcs = to_jcs_bytes(event, VERIFY_BUDGET)
            .map_err(|e| BlastRefusal::proof_failed(format!("extraction JCS failed: {e}")))?;
        let payload_digest = blake3_wire_digest(&jcs);

        // 1. Exact retry deduplication on `effect_key` (§13): zero additional debit if identical;
        //    conflicting payload under an already-committed `effect_key` refuses FQUARRY-REF-817.
        if let Some(prev) = self.committed.get(&event.effect_key) {
            if prev.payload_digest == payload_digest {
                let mut replayed = prev.clone();
                replayed.replayed = true;
                replayed.debits_applied = 0;
                return Ok(replayed);
            }
            return Err(BlastRefusal::stale_or_double_debit(format!(
                "effect_key `{}` already committed with different payload digest",
                event.effect_key
            )));
        }

        // 2. Site head and per-domain revision checks BEFORE any write (FQUARRY-REF-817 exit 6).
        if event.expected_site_head != self.site_head {
            return Err(BlastRefusal::stale_or_double_debit(format!(
                "stale site head: expected `{}`, current `{}`",
                event.expected_site_head, self.site_head
            )));
        }
        if event.source_debits.is_empty() {
            return Err(BlastRefusal::unclosed_mass_or_water(
                "extraction event has zero source debits",
            ));
        }

        let mut seen_debit_domains: BTreeSet<&str> = BTreeSet::new();
        for deb in &event.source_debits {
            if !seen_debit_domains.insert(deb.domain_id.as_str()) {
                return Err(BlastRefusal::stale_or_double_debit(format!(
                    "duplicate debit for domain `{}` in single extraction event",
                    deb.domain_id
                )));
            }
            let Some(dom) = self.domains.get(&deb.domain_id) else {
                return Err(BlastRefusal::stale_or_double_debit(format!(
                    "unknown source domain `{}`",
                    deb.domain_id
                )));
            };
            if deb.expected_revision != dom.current_revision {
                return Err(BlastRefusal::stale_or_double_debit(format!(
                    "stale domain `{}` revision: expected `{}`, current `{}`",
                    deb.domain_id, deb.expected_revision, dom.current_revision
                )));
            }
            if deb.exact_debit.quantum != event.quantum {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "debit quantum `{}` != event quantum `{}`",
                    deb.exact_debit.quantum, event.quantum
                )));
            }
        }

        // 3. Aggregate source debits & verify sufficient stock (no negative stock, REF-117 exit 3).
        let mut debit_dry_by_comp: BTreeMap<String, u128> = BTreeMap::new();
        let mut total_dry_debited = 0u128;
        let mut total_water_debited = 0u128;
        let mut next_domains = self.domains.clone();

        for deb in &event.source_debits {
            let dom = next_domains.get_mut(&deb.domain_id).expect("checked above");
            let deb_map = deb.exact_debit.dry_map()?;
            for (comp, q) in &deb_map {
                let avail = dom.remaining_dry.get(comp).copied().unwrap_or(0);
                if avail < *q {
                    return Err(BlastRefusal::unclosed_mass_or_water(format!(
                        "domain `{}` insufficient dry stock for `{comp}`: avail {avail} < debit {q}",
                        deb.domain_id
                    )));
                }
                dom.remaining_dry.insert(comp.clone(), avail - *q);
                let acc = debit_dry_by_comp.entry(comp.clone()).or_insert(0u128);
                *acc = acc.checked_add(*q).ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("debit component sum overflow")
                })?;
                total_dry_debited = total_dry_debited.checked_add(*q).ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("total dry debit overflow")
                })?;
            }
            if dom.remaining_water < deb.exact_debit.water {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "domain `{}` insufficient water: avail {} < debit {}",
                    deb.domain_id, dom.remaining_water, deb.exact_debit.water
                )));
            }
            dom.remaining_water -= deb.exact_debit.water;
            total_water_debited = total_water_debited
                .checked_add(deb.exact_debit.water)
                .ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("total water debit overflow")
                })?;
        }

        // 4. Aggregate parcel credits + unique water-only movements on matching quantum.
        let mut credit_dry_by_comp: BTreeMap<String, u128> = BTreeMap::new();
        let mut total_dry_credited = 0u128;
        let mut total_water_credited = 0u128;
        let mut seen_parcels: BTreeSet<&str> = BTreeSet::new();
        for cr in &event.parcel_credits {
            if !seen_parcels.insert(cr.parcel_id.as_str()) {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "duplicate parcel credit `{}`",
                    cr.parcel_id
                )));
            }
            if cr.exact_credit.quantum != event.quantum {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "parcel `{}` quantum `{}` != event quantum `{}`",
                    cr.parcel_id, cr.exact_credit.quantum, event.quantum
                )));
            }
            let cr_map = cr.exact_credit.dry_map()?;
            for (comp, q) in &cr_map {
                let acc = credit_dry_by_comp.entry(comp.clone()).or_insert(0u128);
                *acc = acc.checked_add(*q).ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("credit component sum overflow")
                })?;
                total_dry_credited = total_dry_credited.checked_add(*q).ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("total dry credit overflow")
                })?;
            }
            total_water_credited = total_water_credited
                .checked_add(cr.exact_credit.water)
                .ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("total water credit overflow")
                })?;
        }

        let mut seen_movements: BTreeSet<&str> = BTreeSet::new();
        for wm in &event.water_movements {
            if !seen_movements.insert(wm.movement.as_str()) {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "duplicate water movement `{}`",
                    wm.movement
                )));
            }
            if wm.exact_water.quantum != event.quantum {
                return Err(BlastRefusal::unclosed_mass_or_water(format!(
                    "water movement `{}` quantum `{}` != event quantum `{}`",
                    wm.movement, wm.exact_water.quantum, event.quantum
                )));
            }
            total_water_credited = total_water_credited
                .checked_add(wm.exact_water.water)
                .ok_or_else(|| {
                    BlastRefusal::unclosed_mass_or_water("water movement sum overflow")
                })?;
        }

        // 5. Strict INV-BLAST-1 per-component dry closure and separate exact water closure.
        //    Strip zero entries so components credited with 0 quanta compare cleanly.
        debit_dry_by_comp.retain(|_, v| *v > 0);
        credit_dry_by_comp.retain(|_, v| *v > 0);
        if debit_dry_by_comp != credit_dry_by_comp || total_dry_debited != total_dry_credited {
            return Err(BlastRefusal::unclosed_mass_or_water(format!(
                "INV-BLAST-1 dry solids imbalance: debited {debit_dry_by_comp:?} (total {total_dry_debited}) != credited {credit_dry_by_comp:?} (total {total_dry_credited})"
            )));
        }
        if total_water_debited != total_water_credited {
            return Err(BlastRefusal::unclosed_mass_or_water(format!(
                "INV-BLAST-1 water imbalance: debited {total_water_debited} != credited {total_water_credited}"
            )));
        }

        // 6. All guards passed -> apply atomic commit and advance revisions + site head.
        self.commit_seq += 1;
        for deb in &event.source_debits {
            let dom = next_domains.get_mut(&deb.domain_id).expect("checked above");
            dom.current_revision = format!("{}:c{}", deb.expected_revision, self.commit_seq);
        }
        let new_site_head = format!("head:{}", &payload_digest.as_str()[..16]);
        self.domains = next_domains;
        self.site_head = new_site_head.clone();

        let receipt = CommittedExtractionReceipt {
            event_id: event.event_id.clone(),
            effect_key: event.effect_key.clone(),
            payload_digest,
            new_site_head,
            total_dry_debited,
            total_dry_credited,
            total_water_debited,
            total_water_credited,
            replayed: false,
            debits_applied: event.source_debits.len() as u64,
        };
        self.committed
            .insert(event.effect_key.clone(), receipt.clone());
        Ok(receipt)
    }
}

/// PA DEP explosives intensity weak conditional prior tag (`n = 139`, `0.517 / 0.650 / 0.924 lb/st`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaggedPowderFactorPrior {
    pub prior_id: String,
    pub sample_n: u64,
    pub p25_lb_per_st: BlastRatio,
    pub p50_lb_per_st: BlastRatio,
    pub p75_lb_per_st: BlastRatio,
    pub is_site_calibrated_powder_factor: bool,
}

/// Validate the PA DEP explosives intensity prior tag: it must stay a weak conditional prior
/// (`is_site_calibrated_powder_factor == false`) with monotone quartiles `p25 <= p50 <= p75`.
pub fn validate_pa_prior_tag(prior: &TaggedPowderFactorPrior) -> Result<(), BlastRefusal> {
    if prior.is_site_calibrated_powder_factor {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "PA DEP annual explosives intensity prior cannot be promoted to a site-calibrated powder factor (ADJ-X5-6)",
        ));
    }
    if prior.prior_id.trim().is_empty() || prior.sample_n == 0 {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "tagged prior requires non-empty prior_id and sample_n > 0",
        ));
    }
    if !prior.p25_lb_per_st.is_positive()
        || prior.p25_lb_per_st > prior.p50_lb_per_st
        || prior.p50_lb_per_st > prior.p75_lb_per_st
    {
        return Err(BlastRefusal::missing_evidence_or_auth(
            "tagged prior quartiles must be positive and ordered p25 <= p50 <= p75",
        ));
    }
    Ok(())
}

// ============================================================================
// 5. Std-only TOML fixture parser and loader (zero external `toml` crate)
// ============================================================================

/// Parsed `GATE-BLAST-01` TOML fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlastFixture {
    pub case_id: String,
    pub step_id: String,
    pub kind: String,
    pub synthetic: bool,
    pub raw_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub scalars: BTreeMap<String, String>,
    pub tables: BTreeMap<String, Vec<BTreeMap<String, String>>>,
}

fn strip_comment_outside_quotes(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn parse_toml_string(raw: &str) -> Result<String, BlastRefusal> {
    let s = raw.trim();
    if !(s.starts_with('"') && s.ends_with('"') && s.len() >= 2) {
        return Err(BlastRefusal::proof_failed(format!(
            "expected quoted TOML string, got `{raw}`"
        )));
    }
    let inner = &s[1..s.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    return Err(BlastRefusal::proof_failed(format!(
                        "unsupported escape `\\{other}` in TOML string"
                    )));
                }
                None => {
                    return Err(BlastRefusal::proof_failed(
                        "trailing backslash in TOML string",
                    ));
                }
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn parse_toml_scalar_value(raw: &str) -> Result<String, BlastRefusal> {
    let s = raw.trim();
    if s.starts_with('"') {
        parse_toml_string(s)
    } else if s == "true" || s == "false" {
        Ok(s.to_string())
    } else if s
        .chars()
        .all(|c| c.is_ascii_digit() || c == '-' || c == '_')
        && !s.is_empty()
    {
        Ok(s.replace('_', ""))
    } else {
        Err(BlastRefusal::proof_failed(format!(
            "unsupported TOML value `{raw}` (floats/inline tables disallowed)"
        )))
    }
}

/// Parse a frozen `GATE-BLAST-01` TOML fixture without linking the `toml` crate.
pub fn parse_fixture_toml(raw: &str) -> Result<BlastFixture, BlastRefusal> {
    let raw_digest = blake3_wire_digest(raw.as_bytes());
    let mut scalars: BTreeMap<String, String> = BTreeMap::new();
    let mut tables: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
    let mut current_section = String::new();
    let mut current_array_table: Option<String> = None;

    for raw_line in raw.lines() {
        let line = strip_comment_outside_quotes(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            let name = line[2..line.len() - 2].trim().to_string();
            tables
                .entry(name.clone())
                .or_default()
                .push(BTreeMap::new());
            current_array_table = Some(name);
            current_section.clear();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].trim().to_string();
            current_array_table = None;
            continue;
        }
        let Some((k_raw, v_raw)) = line.split_once('=') else {
            return Err(BlastRefusal::proof_failed(format!(
                "invalid TOML line `{line}`"
            )));
        };
        let key = k_raw.trim();
        let val = parse_toml_scalar_value(v_raw)?;
        if let Some(ref arr_name) = current_array_table {
            let rows = tables.get_mut(arr_name).expect("table created above");
            let row = rows.last_mut().expect("row pushed above");
            if row.insert(key.to_string(), val).is_some() {
                return Err(BlastRefusal::proof_failed(format!(
                    "duplicate key `{key}` in [[{arr_name}]]"
                )));
            }
        } else {
            let full_key = if current_section.is_empty() {
                key.to_string()
            } else {
                format!("{current_section}.{key}")
            };
            if scalars.insert(full_key.clone(), val).is_some() {
                return Err(BlastRefusal::proof_failed(format!(
                    "duplicate key `{full_key}` in fixture TOML"
                )));
            }
        }
    }

    let case_id = req_str(&scalars, "case_id")?.to_string();
    let step_id = req_str(&scalars, "step_id")?.to_string();
    let kind = req_str(&scalars, "kind")?.to_string();
    let synthetic = req_bool(&scalars, "synthetic")?;
    if !synthetic {
        return Err(BlastRefusal::proof_failed(format!(
            "fixture `{case_id}` must carry synthetic = true"
        )));
    }

    let input_scalars: BTreeMap<String, String> = scalars
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let input_tables: BTreeMap<String, Vec<BTreeMap<String, String>>> = tables
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    #[derive(Serialize)]
    struct InputsCanonical<'a> {
        scalars: &'a BTreeMap<String, String>,
        tables: &'a BTreeMap<String, Vec<BTreeMap<String, String>>>,
    }
    let inp_jcs = to_jcs_bytes(
        &InputsCanonical {
            scalars: &input_scalars,
            tables: &input_tables,
        },
        VERIFY_BUDGET,
    )
    .map_err(|e| BlastRefusal::proof_failed(format!("inputs JCS error: {e}")))?;
    let inputs_digest = blake3_wire_digest(&inp_jcs);

    Ok(BlastFixture {
        case_id,
        step_id,
        kind,
        synthetic,
        raw_digest,
        inputs_digest,
        scalars,
        tables,
    })
}

fn req_str<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, BlastRefusal> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| BlastRefusal::proof_failed(format!("missing fixture key `{key}`")))
}

fn req_bool(map: &BTreeMap<String, String>, key: &str) -> Result<bool, BlastRefusal> {
    match req_str(map, key)? {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(BlastRefusal::proof_failed(format!(
            "fixture key `{key}` expected bool, got `{other}`"
        ))),
    }
}

fn req_u8(map: &BTreeMap<String, String>, key: &str) -> Result<u8, BlastRefusal> {
    req_str(map, key)?
        .parse::<u8>()
        .map_err(|e| BlastRefusal::proof_failed(format!("fixture key `{key}` invalid u8: {e}")))
}

fn req_u32(map: &BTreeMap<String, String>, key: &str) -> Result<u32, BlastRefusal> {
    req_str(map, key)?
        .parse::<u32>()
        .map_err(|e| BlastRefusal::proof_failed(format!("fixture key `{key}` invalid u32: {e}")))
}

fn req_u64(map: &BTreeMap<String, String>, key: &str) -> Result<u64, BlastRefusal> {
    req_str(map, key)?
        .parse::<u64>()
        .map_err(|e| BlastRefusal::proof_failed(format!("fixture key `{key}` invalid u64: {e}")))
}

fn req_u128(map: &BTreeMap<String, String>, key: &str) -> Result<u128, BlastRefusal> {
    req_str(map, key)?
        .parse::<u128>()
        .map_err(|e| BlastRefusal::proof_failed(format!("fixture key `{key}` invalid u128: {e}")))
}

fn req_ratio(map: &BTreeMap<String, String>, key: &str) -> Result<BlastRatio, BlastRefusal> {
    BlastRatio::parse(req_str(map, key)?)
}

fn check_refusal_matches(
    case_id: &str,
    label: &str,
    observed: &BlastRefusal,
    scalars: &BTreeMap<String, String>,
    code_key: &str,
    exit_key: &str,
) -> Result<(), BlastRefusal> {
    let exp_code = req_str(scalars, code_key)?;
    let exp_exit = req_u8(scalars, exit_key)?;
    if observed.code != exp_code || observed.exit_code != exp_exit {
        return Err(BlastRefusal::proof_failed(format!(
            "{case_id} {label} refusal mismatch: fixture expected (`{exp_code}`, exit {exp_exit}), oracle produced {observed}"
        )));
    }
    Ok(())
}

/// Load all 9 pinned fixtures compiled into `fquarry-verify`.
pub fn load_pinned_roster() -> Result<Vec<BlastFixture>, BlastRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_BLAST_01_FIXTURES.len());
    for &(step_id, raw) in &PINNED_GATE_BLAST_01_FIXTURES {
        let fix = parse_fixture_toml(raw)?;
        if fix.step_id != step_id {
            return Err(BlastRefusal::proof_failed(format!(
                "pinned fixture step_id mismatch: `{}` != `{step_id}`",
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load all 9 frozen fixtures from disk in canonical `GATE_BLAST_01_STEP_IDS` order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<BlastFixture>, BlastRefusal> {
    let mut out = Vec::with_capacity(GATE_BLAST_01_STEP_IDS.len());
    for &step_id in &GATE_BLAST_01_STEP_IDS {
        let path = dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&path).map_err(|e| {
            BlastRefusal::proof_failed(format!("failed reading `{}`: {e}", path.display()))
        })?;
        let fix = parse_fixture_toml(&raw)?;
        if fix.step_id != step_id {
            return Err(BlastRefusal::proof_failed(format!(
                "fixture `{}` step_id `{}` != `{step_id}`",
                path.display(),
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

// ============================================================================
// 6. Case evaluator (strictly kind-dispatched, zero echo, zero case-ID branching)
// ============================================================================

/// Deterministic canonical result of evaluating one `GATE-BLAST-01` fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlastCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub kind: String,
    pub cut: String,
    pub fixture_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub refusal_code: Option<String>,
    pub refusal_exit: Option<u8>,
    pub summary_fields: BTreeMap<String, String>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute one `GATE-BLAST-01` fixture purely from its typed `[inputs]` and verify every
/// computed quantity and observed refusal strictly against `[expected]`.
pub fn run_case(fix: &BlastFixture, cut: &str) -> Result<BlastCaseResult, BlastRefusal> {
    let mut summary: BTreeMap<String, String> = BTreeMap::new();
    let mut observed_refusal: Option<BlastRefusal> = None;

    match fix.kind.as_str() {
        "reference_boundaries" => {
            // Verify synthetic reference instrument date & identity before evaluating boundaries.
            let gov = GoverningInstrument {
                instrument_id: req_str(&fix.scalars, "inputs.instrument_id")?.to_string(),
                revision_id: req_str(&fix.scalars, "inputs.revision_id")?.to_string(),
                effective_from_day: req_u32(&fix.scalars, "inputs.effective_from_day")?,
                effective_to_day: req_u32(&fix.scalars, "inputs.effective_to_day")?,
            };
            let shot_day = req_u32(&fix.scalars, "inputs.shot_day")?;
            let _ref_cert = evaluate_method_and_instrument(
                &gov,
                &gov.instrument_id,
                &gov.revision_id,
                shot_day,
                BlastRuleMethod::ScaledDistance {
                    criterion: "30cfr816-67-synthetic-ref".to_string(),
                    window: "8ms-rolling".to_string(),
                },
                BlastRatio::zero(),
                BlastRatio::from_int(1),
            )?;

            let probes = fix
                .tables
                .get("inputs.scaled_distance_probes")
                .ok_or_else(|| {
                    BlastRefusal::proof_failed("missing [[inputs.scaled_distance_probes]]")
                })?;
            let mut last_exceed_err: Option<BlastRefusal> = None;
            let mut rescale_ok = true;

            for row in probes {
                let label = req_str(row, "label")?;
                let d_ft = DistanceQty::feet(req_ratio(row, "distance_ft")?);
                let pass_w = ChargeMassQty::pounds(req_ratio(row, "pass_charge_lb")?);
                let fail_w = ChargeMassQty::pounds(req_ratio(row, "fail_charge_lb")?);

                let band = select_scaled_distance_band(d_ft)?;
                let w_max = evaluate_scaled_distance_limit(d_ft, pass_w)?;
                let fail_err = evaluate_scaled_distance_limit(d_ft, fail_w)
                    .err()
                    .ok_or_else(|| {
                        BlastRefusal::proof_failed(format!(
                            "scaled-distance excess probe `{label}` unexpectedly passed"
                        ))
                    })?;

                // Exact NIST ft<->m and lb<->kg rescaling invariance check.
                let d_m = d_ft.convert_to(DistanceUnit::Meter)?;
                let pass_kg = pass_w.convert_to(ChargeMassUnit::Kilogram)?;
                let fail_kg = fail_w.convert_to(ChargeMassUnit::Kilogram)?;
                let w_max_m = evaluate_scaled_distance_limit(d_m, pass_kg)?;
                let fail_m = evaluate_scaled_distance_limit(d_m, fail_kg);
                if w_max_m != w_max
                    || fail_m.as_ref().err().map(|e| (&e.code, e.exit_code))
                        != Some((&fail_err.code, fail_err.exit_code))
                {
                    rescale_ok = false;
                }

                let exp_ds = req_ratio(&fix.scalars, &format!("expected.{label}_ds"))?;
                let exp_w = req_ratio(&fix.scalars, &format!("expected.{label}_w_max_lb"))?;
                let exp_ppv = req_ratio(&fix.scalars, &format!("expected.{label}_ppv_cap_ips"))?;
                if band.ds != exp_ds || w_max != exp_w || band.ppv_cap_ips != exp_ppv {
                    return Err(BlastRefusal::proof_failed(format!(
                        "{} probe `{label}` mismatch vs expected",
                        fix.case_id
                    )));
                }
                check_refusal_matches(
                    &fix.case_id,
                    label,
                    &fail_err,
                    &fix.scalars,
                    "expected.refusal_code",
                    "expected.refusal_exit",
                )?;

                summary.insert(format!("{label}:ds"), band.ds.canonical_string());
                summary.insert(format!("{label}:w_max_lb"), w_max.canonical_string());
                summary.insert(
                    format!("{label}:ppv_cap_ips"),
                    band.ppv_cap_ips.canonical_string(),
                );
                last_exceed_err = Some(fail_err);
            }

            let transitions = fix
                .tables
                .get("inputs.band_transitions")
                .ok_or_else(|| BlastRefusal::proof_failed("missing [[inputs.band_transitions]]"))?;
            for row in transitions {
                let label = req_str(row, "label")?;
                let d_ft = DistanceQty::feet(req_ratio(row, "distance_ft")?);
                let band = select_scaled_distance_band(d_ft)?;
                let w_max = max_charge_per_delay_lb(d_ft)?;
                if band.ds != req_ratio(&fix.scalars, &format!("expected.{label}_ds"))?
                    || w_max != req_ratio(&fix.scalars, &format!("expected.{label}_w_max_lb"))?
                {
                    return Err(BlastRefusal::proof_failed(format!(
                        "{} band transition `{label}` mismatch vs expected",
                        fix.case_id
                    )));
                }
                summary.insert(format!("{label}:ds"), band.ds.canonical_string());
                summary.insert(format!("{label}:w_max_lb"), w_max.canonical_string());
            }

            // Airblast 134 pass vs 135 refuse at 0.1 Hz flat peak.
            let ab_basis = AirblastMeasurementBasis {
                low_frequency_cutoff_hz: req_ratio(&fix.scalars, "inputs.airblast_cutoff_hz")?,
                weighting: AcousticWeighting::parse(req_str(
                    &fix.scalars,
                    "inputs.airblast_weighting",
                )?)?,
                response: InstrumentResponse::parse(req_str(
                    &fix.scalars,
                    "inputs.airblast_response",
                )?)?,
                calibration: req_str(&fix.scalars, "inputs.airblast_calibration")?.to_string(),
            };
            let ab_crit = AirblastCriterion {
                basis: ab_basis.clone(),
                max_db: req_ratio(&fix.scalars, "inputs.airblast_limit_db")?,
            };
            let ab_pass = evaluate_airblast(
                req_ratio(&fix.scalars, "inputs.airblast_pass_db")?,
                &ab_basis,
                &ab_crit,
            )?;
            if ab_pass != LimitDisposition::Pass {
                return Err(BlastRefusal::proof_failed(
                    "airblast pass boundary did not pass",
                ));
            }
            let ab_err = evaluate_airblast(
                req_ratio(&fix.scalars, "inputs.airblast_exceed_db")?,
                &ab_basis,
                &ab_crit,
            )
            .err()
            .ok_or_else(|| {
                BlastRefusal::proof_failed("airblast exceed boundary unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "airblast_exceed",
                &ab_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            // Flyrock 0.5 * D_dwelling boundary (200 ft pass vs 201 ft refuse).
            let d_dwell = DistanceQty::feet(req_ratio(
                &fix.scalars,
                "inputs.flyrock_dwelling_distance_ft",
            )?);
            let half_d = d_dwell.to_feet()?.checked_div(BlastRatio::from_int(2))?;
            if half_d != req_ratio(&fix.scalars, "expected.flyrock_half_distance_ft")? {
                return Err(BlastRefusal::proof_failed("flyrock half-distance mismatch"));
            }
            let permit_d = DistanceQty::feet(req_ratio(
                &fix.scalars,
                "inputs.flyrock_permit_distance_ft",
            )?);
            let ctrl_d = DistanceQty::feet(req_ratio(
                &fix.scalars,
                "inputs.flyrock_controlled_distance_ft",
            )?);
            let fly_pass_in = FlyrockGeometryInput {
                footprint: "fp-boundary-pass".to_string(),
                receptor_distance: d_dwell,
                throw_to_receptor: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.flyrock_pass_throw_ft",
                )?),
                permit_distance: permit_d,
                throw_to_permit: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.flyrock_pass_throw_ft",
                )?),
                controlled_distance: ctrl_d,
                throw_to_controlled: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.flyrock_pass_throw_ft",
                )?),
            };
            let _ = evaluate_flyrock(&fly_pass_in)?;
            let fly_fail_in = FlyrockGeometryInput {
                footprint: "fp-boundary-fail".to_string(),
                throw_to_receptor: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.flyrock_exceed_throw_ft",
                )?),
                ..fly_pass_in
            };
            let fly_err = evaluate_flyrock(&fly_fail_in).err().ok_or_else(|| {
                BlastRefusal::proof_failed("flyrock > 0.5 * D_dwelling unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "flyrock_exceed",
                &fly_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            if rescale_ok != req_bool(&fix.scalars, "expected.unit_rescale_invariant")? {
                return Err(BlastRefusal::proof_failed(
                    "unit rescaling invariance mismatch",
                ));
            }
            summary.insert(
                "flyrock_half_distance_ft".to_string(),
                half_d.canonical_string(),
            );
            summary.insert("unit_rescale_invariant".to_string(), rescale_ok.to_string());
            observed_refusal = last_exceed_err.or(Some(fly_err));
        }

        "charge_window_check" => {
            let window_ms = req_ratio(&fix.scalars, "inputs.window_ms")?;
            let limit = ChargeMassQty::pounds(req_ratio(&fix.scalars, "inputs.limit_charge_lb")?);
            let timing_present = req_bool(&fix.scalars, "inputs.timing_record_present")?;
            let unc_present = req_bool(&fix.scalars, "inputs.uncertainty_spec_present")?;
            let unc_hw = req_ratio(&fix.scalars, "inputs.uncertainty_half_width_ms")?;
            let charges = parse_timed_charges(fix)?;

            let unc_opt = unc_present.then_some(TimingUncertaintySpec {
                half_width_ms: unc_hw,
            });
            let charges_opt = timing_present.then_some(charges.as_slice());

            // Independently compute exact upper witness values even when refused by limit check.
            let mut intervals = Vec::with_capacity(charges.len());
            for c in &charges {
                intervals.push((
                    c.nominal_time_ms.checked_sub(unc_hw)?,
                    c.nominal_time_ms.checked_add(unc_hw)?,
                    c.charge.to_pounds()?,
                ));
            }
            let (upper_lb, witness_win) = compute_upper_window_max(&intervals, window_ms)?;
            let frac = upper_lb.checked_div(limit.to_pounds()?)?;

            let eval_res =
                evaluate_rolling_charge_window(charges_opt, unc_opt.as_ref(), window_ms, limit);
            let admitted = eval_res.is_ok();
            let exp_admitted = req_bool(&fix.scalars, "expected.admitted")?;
            if admitted != exp_admitted {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} admitted mismatch: expected {exp_admitted}, got {admitted}",
                    fix.case_id
                )));
            }
            if upper_lb != req_ratio(&fix.scalars, "expected.upper_max_charge_lb")?
                || frac != req_ratio(&fix.scalars, "expected.upper_fraction_of_limit")?
                || witness_win.start_ms != req_ratio(&fix.scalars, "expected.witness_start_ms")?
                || witness_win.end_ms != req_ratio(&fix.scalars, "expected.witness_end_ms")?
            {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} rolling window values mismatch vs expected",
                    fix.case_id
                )));
            }

            if let Err(err) = eval_res {
                check_refusal_matches(
                    &fix.case_id,
                    "charge_window",
                    &err,
                    &fix.scalars,
                    "expected.refusal_code",
                    "expected.refusal_exit",
                )?;
                observed_refusal = Some(err);
            } else if fix.scalars.contains_key("expected.refusal_code") {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} expected refusal but charge window passed",
                    fix.case_id
                )));
            }

            summary.insert("admitted".to_string(), admitted.to_string());
            summary.insert(
                "upper_max_charge_lb".to_string(),
                upper_lb.canonical_string(),
            );
            summary.insert(
                "upper_fraction_of_limit".to_string(),
                frac.canonical_string(),
            );
            summary.insert(
                "witness_start_ms".to_string(),
                witness_win.start_ms.canonical_string(),
            );
            summary.insert(
                "witness_end_ms".to_string(),
                witness_win.end_ms.canonical_string(),
            );
        }

        "charge_window_uncertainty_control" => {
            let window_ms = req_ratio(&fix.scalars, "inputs.window_ms")?;
            let limit = ChargeMassQty::pounds(req_ratio(&fix.scalars, "inputs.limit_charge_lb")?);
            let unc_hw = req_ratio(&fix.scalars, "inputs.uncertainty_half_width_ms")?;
            let charges = parse_timed_charges(fix)?;
            let unc = TimingUncertaintySpec {
                half_width_ms: unc_hw,
            };

            let mut intervals = Vec::with_capacity(charges.len());
            for c in &charges {
                intervals.push((
                    c.nominal_time_ms.checked_sub(unc_hw)?,
                    c.nominal_time_ms.checked_add(unc_hw)?,
                    c.charge.to_pounds()?,
                ));
            }
            let (upper_lb, witness_win) = compute_upper_window_max(&intervals, window_ms)?;
            let frac = upper_lb.checked_div(limit.to_pounds()?)?;
            if upper_lb != req_ratio(&fix.scalars, "expected.upper_max_charge_lb")?
                || frac != req_ratio(&fix.scalars, "expected.upper_fraction_of_limit")?
                || witness_win.start_ms != req_ratio(&fix.scalars, "expected.witness_start_ms")?
                || witness_win.end_ms != req_ratio(&fix.scalars, "expected.witness_end_ms")?
            {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} upper witness mismatch vs expected",
                    fix.case_id
                )));
            }

            let exc_err =
                evaluate_rolling_charge_window(Some(&charges), Some(&unc), window_ms, limit)
                    .err()
                    .ok_or_else(|| {
                        BlastRefusal::proof_failed(
                            "uncertainty-mutated shared window unexpectedly passed",
                        )
                    })?;
            check_refusal_matches(
                &fix.case_id,
                "exceeded",
                &exc_err,
                &fix.scalars,
                "expected.exceeded_refusal_code",
                "expected.exceeded_refusal_exit",
            )?;
            check_refusal_matches(
                &fix.case_id,
                "primary",
                &exc_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            let miss_timing_err =
                evaluate_rolling_charge_window(None, Some(&unc), window_ms, limit)
                    .err()
                    .ok_or_else(|| {
                        BlastRefusal::proof_failed("missing timing record unexpectedly passed")
                    })?;
            check_refusal_matches(
                &fix.case_id,
                "missing_timing",
                &miss_timing_err,
                &fix.scalars,
                "expected.missing_timing_refusal_code",
                "expected.missing_timing_refusal_exit",
            )?;

            let miss_unc_err =
                evaluate_rolling_charge_window(Some(&charges), None, window_ms, limit)
                    .err()
                    .ok_or_else(|| {
                        BlastRefusal::proof_failed("missing uncertainty spec unexpectedly passed")
                    })?;
            check_refusal_matches(
                &fix.case_id,
                "missing_uncertainty",
                &miss_unc_err,
                &fix.scalars,
                "expected.missing_uncertainty_refusal_code",
                "expected.missing_uncertainty_refusal_exit",
            )?;

            summary.insert(
                "upper_max_charge_lb".to_string(),
                upper_lb.canonical_string(),
            );
            summary.insert(
                "upper_fraction_of_limit".to_string(),
                frac.canonical_string(),
            );
            summary.insert(
                "witness_start_ms".to_string(),
                witness_win.start_ms.canonical_string(),
            );
            summary.insert(
                "witness_end_ms".to_string(),
                witness_win.end_ms.canonical_string(),
            );
            summary.insert(
                "missing_timing_refusal".to_string(),
                format!(
                    "{}:exit={}",
                    miss_timing_err.code, miss_timing_err.exit_code
                ),
            );
            summary.insert(
                "missing_uncertainty_refusal".to_string(),
                format!("{}:exit={}", miss_unc_err.code, miss_unc_err.exit_code),
            );
            observed_refusal = Some(exc_err);
        }

        "airblast_basis_control" => {
            let equal_db = req_ratio(&fix.scalars, "inputs.equal_db_value")?;
            let flat_cutoff = req_ratio(&fix.scalars, "inputs.flat_cutoff_hz")?;
            let other_flat_cutoff = req_ratio(&fix.scalars, "inputs.other_flat_cutoff_hz")?;
            let dbc_cutoff = req_ratio(&fix.scalars, "inputs.dbc_cutoff_hz")?;
            let flat_limit = req_ratio(&fix.scalars, "inputs.flat_limit_db")?;
            let dbc_limit = req_ratio(&fix.scalars, "inputs.dbc_limit_db")?;
            let cal = req_str(&fix.scalars, "inputs.calibration_ref")?.to_string();

            let flat_basis = AirblastMeasurementBasis {
                low_frequency_cutoff_hz: flat_cutoff,
                weighting: AcousticWeighting::FlatLinear,
                response: InstrumentResponse::Peak,
                calibration: cal.clone(),
            };
            let other_flat_basis = AirblastMeasurementBasis {
                low_frequency_cutoff_hz: other_flat_cutoff,
                weighting: AcousticWeighting::FlatLinear,
                response: InstrumentResponse::Peak,
                calibration: cal.clone(),
            };
            let dbc_basis = AirblastMeasurementBasis {
                low_frequency_cutoff_hz: dbc_cutoff,
                weighting: AcousticWeighting::CWeighted,
                response: InstrumentResponse::Slow,
                calibration: cal,
            };
            let uncalibrated_basis = AirblastMeasurementBasis {
                calibration: String::new(),
                ..flat_basis.clone()
            };

            let flat_crit = AirblastCriterion {
                basis: flat_basis.clone(),
                max_db: flat_limit,
            };
            let dbc_crit = AirblastCriterion {
                basis: dbc_basis.clone(),
                max_db: dbc_limit,
            };

            let e1 = evaluate_airblast(equal_db, &flat_basis, &dbc_crit)
                .err()
                .ok_or_else(|| {
                    BlastRefusal::proof_failed("flat-peak vs dBC-slow unexpectedly passed")
                })?;
            check_refusal_matches(
                &fix.case_id,
                "flat_vs_dbc",
                &e1,
                &fix.scalars,
                "expected.flat_vs_dbc_refusal_code",
                "expected.flat_vs_dbc_refusal_exit",
            )?;
            check_refusal_matches(
                &fix.case_id,
                "primary",
                &e1,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            let e2 = evaluate_airblast(equal_db, &dbc_basis, &flat_crit)
                .err()
                .ok_or_else(|| {
                    BlastRefusal::proof_failed("dBC-slow vs flat-peak unexpectedly passed")
                })?;
            check_refusal_matches(
                &fix.case_id,
                "dbc_vs_flat",
                &e2,
                &fix.scalars,
                "expected.dbc_vs_flat_refusal_code",
                "expected.dbc_vs_flat_refusal_exit",
            )?;

            let e3 = evaluate_airblast(equal_db, &other_flat_basis, &flat_crit)
                .err()
                .ok_or_else(|| BlastRefusal::proof_failed("cutoff mismatch unexpectedly passed"))?;
            check_refusal_matches(
                &fix.case_id,
                "cutoff_mismatch",
                &e3,
                &fix.scalars,
                "expected.cutoff_mismatch_refusal_code",
                "expected.cutoff_mismatch_refusal_exit",
            )?;

            let e4 = evaluate_airblast(equal_db, &uncalibrated_basis, &flat_crit)
                .err()
                .ok_or_else(|| {
                    BlastRefusal::proof_failed("missing calibration unexpectedly passed")
                })?;
            check_refusal_matches(
                &fix.case_id,
                "missing_calibration",
                &e4,
                &fix.scalars,
                "expected.missing_calibration_refusal_code",
                "expected.missing_calibration_refusal_exit",
            )?;

            let matched_pass = evaluate_airblast(equal_db, &dbc_basis, &dbc_crit).is_ok();
            if matched_pass != req_bool(&fix.scalars, "expected.matched_dbc_pass")? {
                return Err(BlastRefusal::proof_failed("matched dBC pass mismatch"));
            }

            summary.insert(
                "flat_vs_dbc_refusal".to_string(),
                format!("{}:exit={}", e1.code, e1.exit_code),
            );
            summary.insert(
                "dbc_vs_flat_refusal".to_string(),
                format!("{}:exit={}", e2.code, e2.exit_code),
            );
            summary.insert(
                "cutoff_mismatch_refusal".to_string(),
                format!("{}:exit={}", e3.code, e3.exit_code),
            );
            summary.insert(
                "missing_calibration_refusal".to_string(),
                format!("{}:exit={}", e4.code, e4.exit_code),
            );
            summary.insert("matched_dbc_pass".to_string(), matched_pass.to_string());
            observed_refusal = Some(e1);
        }

        "flyrock_control" => {
            let base = FlyrockGeometryInput {
                footprint: req_str(&fix.scalars, "inputs.footprint_id")?.to_string(),
                receptor_distance: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.receptor_distance_ft",
                )?),
                throw_to_receptor: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.throw_to_receptor_ft",
                )?),
                permit_distance: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.permit_distance_ft",
                )?),
                throw_to_permit: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.throw_to_permit_ft",
                )?),
                controlled_distance: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.controlled_distance_ft",
                )?),
                throw_to_controlled: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.protruding_throw_to_controlled_ft",
                )?),
            };
            let prot_disp = inspect_flyrock_geometries(&base)?;
            let prot_err = evaluate_flyrock(&base).err().ok_or_else(|| {
                BlastRefusal::proof_failed("controlled-area protrusion unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "protrusion",
                &prot_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            let contained = FlyrockGeometryInput {
                throw_to_controlled: DistanceQty::feet(req_ratio(
                    &fix.scalars,
                    "inputs.contained_throw_to_controlled_ft",
                )?),
                ..base
            };
            let cont_pass = evaluate_flyrock(&contained).is_ok();

            let rec_pass = prot_disp.receptor_half_distance == LimitDisposition::Pass;
            let perm_pass = prot_disp.permit_boundary == LimitDisposition::Pass;
            let ctrl_pass = prot_disp.controlled_area == LimitDisposition::Pass;
            let overall_pass = prot_disp.all_pass();

            if rec_pass != req_bool(&fix.scalars, "expected.protruding_receptor_pass")?
                || perm_pass != req_bool(&fix.scalars, "expected.protruding_permit_pass")?
                || ctrl_pass != req_bool(&fix.scalars, "expected.protruding_controlled_pass")?
                || overall_pass != req_bool(&fix.scalars, "expected.protruding_overall_pass")?
                || cont_pass != req_bool(&fix.scalars, "expected.contained_overall_pass")?
            {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} flyrock geometry dispositions mismatch vs expected",
                    fix.case_id
                )));
            }

            summary.insert("protruding_receptor_pass".to_string(), rec_pass.to_string());
            summary.insert("protruding_permit_pass".to_string(), perm_pass.to_string());
            summary.insert(
                "protruding_controlled_pass".to_string(),
                ctrl_pass.to_string(),
            );
            summary.insert(
                "protruding_overall_pass".to_string(),
                overall_pass.to_string(),
            );
            summary.insert("contained_overall_pass".to_string(), cont_pass.to_string());
            observed_refusal = Some(prot_err);
        }

        "method_instrument_control" => {
            let gov = GoverningInstrument {
                instrument_id: req_str(&fix.scalars, "inputs.governing_instrument_id")?.to_string(),
                revision_id: req_str(&fix.scalars, "inputs.governing_revision_id")?.to_string(),
                effective_from_day: req_u32(&fix.scalars, "inputs.effective_from_day")?,
                effective_to_day: req_u32(&fix.scalars, "inputs.effective_to_day")?,
            };
            let valid_day = req_u32(&fix.scalars, "inputs.valid_shot_day")?;
            let wrong_day = req_u32(&fix.scalars, "inputs.wrong_shot_day")?;
            let wrong_inst = req_str(&fix.scalars, "inputs.wrong_instrument_id")?;
            let base_ref = req_str(&fix.scalars, "inputs.base_method_ref")?.to_string();
            let model_id = req_str(&fix.scalars, "inputs.attenuation_model_id")?.to_string();
            let auth_id = req_str(&fix.scalars, "inputs.authorization_id")?.to_string();
            let cap_ips = req_ratio(&fix.scalars, "inputs.authorized_ppv_cap_ips")?;
            let pred_ips = req_ratio(&fix.scalars, "inputs.predicted_ppv_ips")?;

            // 1. Unapproved fitted curve -> FQUARRY-REF-818 (exit 4).
            let unapproved_err = evaluate_method_and_instrument(
                &gov,
                &gov.instrument_id,
                &gov.revision_id,
                valid_day,
                BlastRuleMethod::AuthorizedAlternative {
                    base: base_ref.clone(),
                    model: model_id.clone(),
                    approval: None,
                },
                pred_ips,
                cap_ips,
            )
            .err()
            .ok_or_else(|| {
                BlastRefusal::proof_failed("unapproved fitted curve unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "unapproved_curve",
                &unapproved_err,
                &fix.scalars,
                "expected.unapproved_curve_refusal_code",
                "expected.unapproved_curve_refusal_exit",
            )?;
            check_refusal_matches(
                &fix.case_id,
                "primary",
                &unapproved_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            // 2. Wrong-date instrument revision -> FQUARRY-REF-818 (exit 4).
            let auth = MethodAuthorizationRef {
                authorization_id: auth_id,
                instrument_id: gov.instrument_id.clone(),
                model_id: model_id.clone(),
                valid_from_day: gov.effective_from_day,
                valid_to_day: gov.effective_to_day,
                authorized: true,
            };
            let auth_method = BlastRuleMethod::AuthorizedAlternative {
                base: base_ref,
                model: model_id,
                approval: Some(auth),
            };
            let wrong_date_err = evaluate_method_and_instrument(
                &gov,
                &gov.instrument_id,
                &gov.revision_id,
                wrong_day,
                auth_method.clone(),
                pred_ips,
                cap_ips,
            )
            .err()
            .ok_or_else(|| {
                BlastRefusal::proof_failed("wrong-date instrument revision unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "wrong_date",
                &wrong_date_err,
                &fix.scalars,
                "expected.wrong_date_refusal_code",
                "expected.wrong_date_refusal_exit",
            )?;

            // 3. Wrong-instrument certificate -> FQUARRY-REF-818 (exit 4).
            let wrong_inst_err = evaluate_method_and_instrument(
                &gov,
                wrong_inst,
                &gov.revision_id,
                valid_day,
                auth_method.clone(),
                pred_ips,
                cap_ips,
            )
            .err()
            .ok_or_else(|| {
                BlastRefusal::proof_failed("wrong-instrument certificate unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "wrong_instrument",
                &wrong_inst_err,
                &fix.scalars,
                "expected.wrong_instrument_refusal_code",
                "expected.wrong_instrument_refusal_exit",
            )?;

            // 4. Correctly authorized alternative -> Pass with NoClaimFlags::FALSE.
            let cert = evaluate_method_and_instrument(
                &gov,
                &gov.instrument_id,
                &gov.revision_id,
                valid_day,
                auth_method,
                pred_ips,
                cap_ips,
            )?;
            let auth_pass = cert.no_claim == NoClaimFlags::FALSE;
            if auth_pass != req_bool(&fix.scalars, "expected.authorized_alternative_pass")? {
                return Err(BlastRefusal::proof_failed(
                    "authorized alternative pass mismatch",
                ));
            }

            summary.insert(
                "unapproved_curve_refusal".to_string(),
                format!("{}:exit={}", unapproved_err.code, unapproved_err.exit_code),
            );
            summary.insert(
                "wrong_date_refusal".to_string(),
                format!("{}:exit={}", wrong_date_err.code, wrong_date_err.exit_code),
            );
            summary.insert(
                "wrong_instrument_refusal".to_string(),
                format!("{}:exit={}", wrong_inst_err.code, wrong_inst_err.exit_code),
            );
            summary.insert(
                "authorized_alternative_pass".to_string(),
                auth_pass.to_string(),
            );
            observed_refusal = Some(unapproved_err);
        }

        "extraction_closure" => {
            let quantum = req_str(&fix.scalars, "inputs.quantum_spec")?.to_string();
            let init_head = req_str(&fix.scalars, "inputs.initial_site_head")?.to_string();
            let domains = parse_initial_domains(fix)?;
            let debits = parse_source_debits(fix, &quantum)?;
            let credits = parse_parcel_credits(fix, &quantum)?;
            let water_moves = parse_water_movements(fix, &quantum)?;

            let event = ExtractionEventInput {
                event_id: req_str(&fix.scalars, "inputs.event_id")?.to_string(),
                effect_key: req_str(&fix.scalars, "inputs.effect_key")?.to_string(),
                expected_site_head: init_head.clone(),
                quantum,
                stripping_phase_tag: StrippingPhaseTag::parse(req_str(
                    &fix.scalars,
                    "inputs.stripping_phase_tag",
                )?)?,
                source_debits: debits.clone(),
                parcel_credits: credits.clone(),
                water_movements: water_moves,
                no_claim: NoClaimFlags::FALSE,
            };

            let mut ledger = ExtractionLedger::new(init_head, domains);
            let first = ledger.commit(&event)?;
            let retry = ledger.commit(&event)?;
            if !retry.replayed || retry.debits_applied != 0 {
                return Err(BlastRefusal::proof_failed(
                    "exact effect_key retry did not deduplicate cleanly",
                ));
            }

            let prior = TaggedPowderFactorPrior {
                prior_id: req_str(&fix.scalars, "inputs.pa_prior_id")?.to_string(),
                sample_n: req_u64(&fix.scalars, "inputs.pa_prior_n")?,
                p25_lb_per_st: req_ratio(&fix.scalars, "inputs.pa_prior_p25_lb_per_st")?,
                p50_lb_per_st: req_ratio(&fix.scalars, "inputs.pa_prior_p50_lb_per_st")?,
                p75_lb_per_st: req_ratio(&fix.scalars, "inputs.pa_prior_p75_lb_per_st")?,
                is_site_calibrated_powder_factor: req_bool(
                    &fix.scalars,
                    "inputs.pa_prior_is_site_powder_factor",
                )?,
            };
            validate_pa_prior_tag(&prior)?;
            let weak_only = !prior.is_site_calibrated_powder_factor;

            let host_deb: u128 = debits
                .iter()
                .flat_map(|d| d.exact_debit.dry_by_component.iter())
                .filter(|(c, _)| c == "host_rock")
                .map(|(_, q)| *q)
                .sum();
            let clay_deb: u128 = debits
                .iter()
                .flat_map(|d| d.exact_debit.dry_by_component.iter())
                .filter(|(c, _)| c == "clay")
                .map(|(_, q)| *q)
                .sum();
            let rom_dry: u128 = credits
                .iter()
                .filter(|c| c.destination == ExtractionDestination::Rom)
                .map(|c| c.exact_credit.total_dry().unwrap_or(0))
                .sum();
            let ovs_dry: u128 = credits
                .iter()
                .filter(|c| c.destination == ExtractionDestination::Oversize)
                .map(|c| c.exact_credit.total_dry().unwrap_or(0))
                .sum();
            let spl_dry: u128 = credits
                .iter()
                .filter(|c| c.destination == ExtractionDestination::WasteSpoil)
                .map(|c| c.exact_credit.total_dry().unwrap_or(0))
                .sum();

            let rem_bench = ledger
                .domain("domain-bench-a")
                .and_then(|d| d.remaining_dry.get("host_rock").copied())
                .ok_or_else(|| BlastRefusal::proof_failed("missing domain-bench-a after commit"))?;
            let rem_clay = ledger
                .domain("domain-clay-seam-b")
                .and_then(|d| d.remaining_dry.get("clay").copied())
                .ok_or_else(|| {
                    BlastRefusal::proof_failed("missing domain-clay-seam-b after commit")
                })?;

            if first.total_dry_debited
                != req_u128(&fix.scalars, "expected.total_dry_debited_quanta")?
                || first.total_dry_credited
                    != req_u128(&fix.scalars, "expected.total_dry_credited_quanta")?
                || host_deb != req_u128(&fix.scalars, "expected.host_rock_debited_quanta")?
                || clay_deb != req_u128(&fix.scalars, "expected.clay_debited_quanta")?
                || rom_dry != req_u128(&fix.scalars, "expected.rom_dry_quanta")?
                || ovs_dry != req_u128(&fix.scalars, "expected.oversize_dry_quanta")?
                || spl_dry != req_u128(&fix.scalars, "expected.spoil_dry_quanta")?
                || first.total_water_debited
                    != req_u128(&fix.scalars, "expected.total_water_debited_quanta")?
                || first.total_water_credited
                    != req_u128(&fix.scalars, "expected.total_water_credited_quanta")?
                || rem_bench != req_u128(&fix.scalars, "expected.remaining_bench_a_dry_quanta")?
                || rem_clay != req_u128(&fix.scalars, "expected.remaining_clay_b_dry_quanta")?
                || retry.debits_applied != req_u64(&fix.scalars, "expected.retry_debits_applied")?
                || weak_only != req_bool(&fix.scalars, "expected.pa_prior_is_weak_tag_only")?
            {
                return Err(BlastRefusal::proof_failed(format!(
                    "{} extraction closure values mismatch vs expected",
                    fix.case_id
                )));
            }

            summary.insert(
                "total_dry_debited_quanta".to_string(),
                first.total_dry_debited.to_string(),
            );
            summary.insert(
                "total_dry_credited_quanta".to_string(),
                first.total_dry_credited.to_string(),
            );
            summary.insert("host_rock_debited_quanta".to_string(), host_deb.to_string());
            summary.insert("clay_debited_quanta".to_string(), clay_deb.to_string());
            summary.insert("rom_dry_quanta".to_string(), rom_dry.to_string());
            summary.insert("oversize_dry_quanta".to_string(), ovs_dry.to_string());
            summary.insert("spoil_dry_quanta".to_string(), spl_dry.to_string());
            summary.insert(
                "total_water_debited_quanta".to_string(),
                first.total_water_debited.to_string(),
            );
            summary.insert(
                "total_water_credited_quanta".to_string(),
                first.total_water_credited.to_string(),
            );
            summary.insert(
                "remaining_bench_a_dry_quanta".to_string(),
                rem_bench.to_string(),
            );
            summary.insert(
                "remaining_clay_b_dry_quanta".to_string(),
                rem_clay.to_string(),
            );
            summary.insert(
                "retry_debits_applied".to_string(),
                retry.debits_applied.to_string(),
            );
            summary.insert(
                "pa_prior_quartiles".to_string(),
                format!(
                    "{}|{}|{}|n={}|weak_only={weak_only}",
                    prior.p25_lb_per_st, prior.p50_lb_per_st, prior.p75_lb_per_st, prior.sample_n
                ),
            );
        }

        "extraction_negatives_control" => {
            let quantum = req_str(&fix.scalars, "inputs.quantum_spec")?.to_string();
            let init_head = req_str(&fix.scalars, "inputs.initial_site_head")?.to_string();
            let eff1 = req_str(&fix.scalars, "inputs.first_effect_key")?.to_string();
            let eff2 = req_str(&fix.scalars, "inputs.second_effect_key")?.to_string();
            let bench_id = req_str(&fix.scalars, "inputs.bench_domain_id")?.to_string();
            let bench_rev = req_str(&fix.scalars, "inputs.bench_initial_rev")?.to_string();
            let bench_init_dry = req_u128(&fix.scalars, "inputs.bench_initial_dry")?;
            let bench_init_w = req_u128(&fix.scalars, "inputs.bench_initial_water")?;
            let clay_id = req_str(&fix.scalars, "inputs.clay_domain_id")?.to_string();
            let clay_rev = req_str(&fix.scalars, "inputs.clay_initial_rev")?.to_string();
            let clay_init_dry = req_u128(&fix.scalars, "inputs.clay_initial_dry")?;
            let clay_init_w = req_u128(&fix.scalars, "inputs.clay_initial_water")?;
            let bench_deb_dry = req_u128(&fix.scalars, "inputs.bench_debit_dry")?;
            let bench_deb_w = req_u128(&fix.scalars, "inputs.bench_debit_water")?;
            let clay_deb_dry = req_u128(&fix.scalars, "inputs.clay_debit_dry")?;
            let clay_deb_w = req_u128(&fix.scalars, "inputs.clay_debit_water")?;
            let rom_h = req_u128(&fix.scalars, "inputs.rom_host_dry")?;
            let rom_c = req_u128(&fix.scalars, "inputs.rom_clay_dry")?;
            let rom_w = req_u128(&fix.scalars, "inputs.rom_water")?;
            let ovs_h = req_u128(&fix.scalars, "inputs.oversize_host_dry")?;
            let ovs_w = req_u128(&fix.scalars, "inputs.oversize_water")?;
            let spl_h = req_u128(&fix.scalars, "inputs.spoil_host_dry")?;
            let spl_w = req_u128(&fix.scalars, "inputs.spoil_water")?;
            let sump_w = req_u128(&fix.scalars, "inputs.sump_water")?;

            let make_ledger = || {
                ExtractionLedger::new(
                    init_head.clone(),
                    vec![
                        DomainStockState {
                            domain_id: bench_id.clone(),
                            current_revision: bench_rev.clone(),
                            remaining_dry: BTreeMap::from([(
                                "host_rock".to_string(),
                                bench_init_dry,
                            )]),
                            remaining_water: bench_init_w,
                        },
                        DomainStockState {
                            domain_id: clay_id.clone(),
                            current_revision: clay_rev.clone(),
                            remaining_dry: BTreeMap::from([("clay".to_string(), clay_init_dry)]),
                            remaining_water: clay_init_w,
                        },
                    ],
                )
            };

            let bench_debit = ExtractionSourceDebit {
                domain_id: bench_id.clone(),
                expected_revision: bench_rev.clone(),
                exact_debit: CustodyMass {
                    quantum: quantum.clone(),
                    dry_by_component: vec![("host_rock".to_string(), bench_deb_dry)],
                    water: bench_deb_w,
                },
                material_role: ExtractionMaterialRole::HostRock,
            };
            let clay_debit = ExtractionSourceDebit {
                domain_id: clay_id.clone(),
                expected_revision: clay_rev.clone(),
                exact_debit: CustodyMass {
                    quantum: quantum.clone(),
                    dry_by_component: vec![("clay".to_string(), clay_deb_dry)],
                    water: clay_deb_w,
                },
                material_role: ExtractionMaterialRole::ClayDilution,
            };
            let credits = vec![
                ExtractionParcelCredit {
                    parcel_id: "p-rom".to_string(),
                    destination: ExtractionDestination::Rom,
                    exact_credit: CustodyMass {
                        quantum: quantum.clone(),
                        dry_by_component: vec![
                            ("host_rock".to_string(), rom_h),
                            ("clay".to_string(), rom_c),
                        ],
                        water: rom_w,
                    },
                },
                ExtractionParcelCredit {
                    parcel_id: "p-ovs".to_string(),
                    destination: ExtractionDestination::Oversize,
                    exact_credit: CustodyMass {
                        quantum: quantum.clone(),
                        dry_by_component: vec![("host_rock".to_string(), ovs_h)],
                        water: ovs_w,
                    },
                },
                ExtractionParcelCredit {
                    parcel_id: "p-spl".to_string(),
                    destination: ExtractionDestination::WasteSpoil,
                    exact_credit: CustodyMass {
                        quantum: quantum.clone(),
                        dry_by_component: vec![("host_rock".to_string(), spl_h)],
                        water: spl_w,
                    },
                },
            ];
            let wm = vec![WaterMovementCredit {
                movement: "wm-sump".to_string(),
                sink_or_node: "node:sump".to_string(),
                exact_water: WaterQuanta {
                    quantum: quantum.clone(),
                    water: sump_w,
                },
            }];

            // Control 1: Omitted second-domain clay debit -> FQUARRY-REF-117 exit 3, 0 writes.
            let mut l1 = make_ledger();
            let ev_omit_clay = ExtractionEventInput {
                event_id: "ev-omit-clay".to_string(),
                effect_key: eff1.clone(),
                expected_site_head: init_head.clone(),
                quantum: quantum.clone(),
                stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
                source_debits: vec![bench_debit.clone()],
                parcel_credits: credits.clone(),
                water_movements: wm.clone(),
                no_claim: NoClaimFlags::FALSE,
            };
            let omit_err = l1.commit(&ev_omit_clay).err().ok_or_else(|| {
                BlastRefusal::proof_failed(
                    "omitted second-domain clay debit unexpectedly committed",
                )
            })?;
            let bench_untouched_1 = l1
                .domain(&bench_id)
                .and_then(|d| d.remaining_dry.get("host_rock").copied())
                == Some(bench_init_dry);
            check_refusal_matches(
                &fix.case_id,
                "omitted_clay",
                &omit_err,
                &fix.scalars,
                "expected.omitted_clay_refusal_code",
                "expected.omitted_clay_refusal_exit",
            )?;
            check_refusal_matches(
                &fix.case_id,
                "primary",
                &omit_err,
                &fix.scalars,
                "expected.refusal_code",
                "expected.refusal_exit",
            )?;

            // Control 2: 1-quantum water imbalance -> FQUARRY-REF-117 exit 3.
            let mut l2 = make_ledger();
            let mut wm_bad = wm.clone();
            wm_bad[0].exact_water.water = wm_bad[0].exact_water.water.saturating_add(1);
            let ev_bad_water = ExtractionEventInput {
                event_id: "ev-bad-water".to_string(),
                effect_key: eff1.clone(),
                expected_site_head: init_head.clone(),
                quantum: quantum.clone(),
                stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
                source_debits: vec![bench_debit.clone(), clay_debit.clone()],
                parcel_credits: credits.clone(),
                water_movements: wm_bad,
                no_claim: NoClaimFlags::FALSE,
            };
            let water_err = l2.commit(&ev_bad_water).err().ok_or_else(|| {
                BlastRefusal::proof_failed("1-quantum water imbalance unexpectedly committed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "water_imbalance",
                &water_err,
                &fix.scalars,
                "expected.water_imbalance_refusal_code",
                "expected.water_imbalance_refusal_exit",
            )?;

            // Control 3: Stale second revision -> FQUARRY-REF-817 exit 6, 0 debits written.
            let mut l3 = make_ledger();
            let ev_valid = ExtractionEventInput {
                event_id: "ev-valid-1".to_string(),
                effect_key: eff1.clone(),
                expected_site_head: init_head,
                quantum: quantum.clone(),
                stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
                source_debits: vec![bench_debit.clone(), clay_debit.clone()],
                parcel_credits: credits.clone(),
                water_movements: wm.clone(),
                no_claim: NoClaimFlags::FALSE,
            };
            let r1 = l3.commit(&ev_valid)?;
            let bench_after_1 = l3
                .domain(&bench_id)
                .and_then(|d| d.remaining_dry.get("host_rock").copied())
                .expect("bench present");

            // Second event uses new site head but STALE domain revision `bench_rev` / `clay_rev`.
            let ev_stale = ExtractionEventInput {
                event_id: "ev-stale-2".to_string(),
                effect_key: eff2,
                expected_site_head: r1.new_site_head.clone(),
                quantum: quantum.clone(),
                stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
                source_debits: vec![bench_debit, clay_debit],
                parcel_credits: credits,
                water_movements: wm,
                no_claim: NoClaimFlags::FALSE,
            };
            let stale_err = l3.commit(&ev_stale).err().ok_or_else(|| {
                BlastRefusal::proof_failed("stale second revision unexpectedly committed")
            })?;
            let bench_untouched_2 = l3
                .domain(&bench_id)
                .and_then(|d| d.remaining_dry.get("host_rock").copied())
                == Some(bench_after_1);
            check_refusal_matches(
                &fix.case_id,
                "stale_rev",
                &stale_err,
                &fix.scalars,
                "expected.stale_rev_refusal_code",
                "expected.stale_rev_refusal_exit",
            )?;

            // Control 4: Conflicting payload reusing committed `effect_key` -> FQUARRY-REF-817 exit 6.
            let mut ev_conflict = ev_valid;
            ev_conflict.event_id = "ev-conflict-diff-payload".to_string();
            let conflict_err = l3.commit(&ev_conflict).err().ok_or_else(|| {
                BlastRefusal::proof_failed("conflicting payload on effect_key unexpectedly passed")
            })?;
            check_refusal_matches(
                &fix.case_id,
                "conflicting_retry",
                &conflict_err,
                &fix.scalars,
                "expected.conflicting_retry_refusal_code",
                "expected.conflicting_retry_refusal_exit",
            )?;

            if bench_untouched_1 != req_bool(&fix.scalars, "expected.omitted_clay_bench_untouched")?
                || bench_untouched_2
                    != req_bool(&fix.scalars, "expected.stale_rev_bench_untouched")?
            {
                return Err(BlastRefusal::proof_failed(
                    "ledger atomicity check failed: bench stock mutated on refused commit",
                ));
            }

            summary.insert(
                "omitted_clay_refusal".to_string(),
                format!("{}:exit={}", omit_err.code, omit_err.exit_code),
            );
            summary.insert(
                "omitted_clay_bench_untouched".to_string(),
                bench_untouched_1.to_string(),
            );
            summary.insert(
                "water_imbalance_refusal".to_string(),
                format!("{}:exit={}", water_err.code, water_err.exit_code),
            );
            summary.insert(
                "stale_rev_refusal".to_string(),
                format!("{}:exit={}", stale_err.code, stale_err.exit_code),
            );
            summary.insert(
                "stale_rev_bench_untouched".to_string(),
                bench_untouched_2.to_string(),
            );
            summary.insert(
                "conflicting_retry_refusal".to_string(),
                format!("{}:exit={}", conflict_err.code, conflict_err.exit_code),
            );
            observed_refusal = Some(omit_err);
        }

        other => {
            return Err(BlastRefusal::proof_failed(format!(
                "unsupported GATE-BLAST-01 fixture kind `{other}` in `{}`",
                fix.case_id
            )));
        }
    }

    if observed_refusal.is_none()
        && (fix.scalars.contains_key("expected.refusal_code")
            || fix.scalars.contains_key("expected.refusal_exit"))
    {
        return Err(BlastRefusal::proof_failed(format!(
            "{} fixture declared expected refusal but oracle passed",
            fix.case_id
        )));
    }

    let refusal_code = observed_refusal.as_ref().map(|r| r.code.clone());
    let refusal_exit = observed_refusal.as_ref().map(|r| r.exit_code);

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        case_id: &'a str,
        cut: &'a str,
        fixture_digest: &'a str,
        inputs_digest: &'a str,
        kind: &'a str,
        refusal_code: &'a Option<String>,
        refusal_exit: Option<u8>,
        step_id: &'a str,
        summary_fields: &'a BTreeMap<String, String>,
        synthetic: bool,
    }
    let payload = CanonicalCaseOutput {
        case_id: &fix.case_id,
        cut,
        fixture_digest: fix.raw_digest.as_str(),
        inputs_digest: fix.inputs_digest.as_str(),
        kind: &fix.kind,
        refusal_code: &refusal_code,
        refusal_exit,
        step_id: &fix.step_id,
        summary_fields: &summary,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| BlastRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| BlastRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(BlastCaseResult {
        case_id: fix.case_id.clone(),
        step_id: fix.step_id.clone(),
        kind: fix.kind.clone(),
        cut: cut.to_string(),
        fixture_digest: fix.raw_digest.clone(),
        inputs_digest: fix.inputs_digest.clone(),
        refusal_code,
        refusal_exit,
        summary_fields: summary,
        canonical_output_json,
        output_digest,
    })
}

fn parse_timed_charges(fix: &BlastFixture) -> Result<Vec<TimedCharge>, BlastRefusal> {
    let rows = fix.tables.get("inputs.charges").ok_or_else(|| {
        BlastRefusal::proof_failed(format!(
            "fixture `{}` missing [[inputs.charges]]",
            fix.case_id
        ))
    })?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(TimedCharge {
            hole_id: req_str(r, "hole_id")?.to_string(),
            nominal_time_ms: req_ratio(r, "nominal_time_ms")?,
            charge: ChargeMassQty::pounds(req_ratio(r, "charge_lb")?),
        });
    }
    Ok(out)
}

fn parse_initial_domains(fix: &BlastFixture) -> Result<Vec<DomainStockState>, BlastRefusal> {
    let rows = fix
        .tables
        .get("inputs.initial_domains")
        .ok_or_else(|| BlastRefusal::proof_failed("missing [[inputs.initial_domains]]"))?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let comp = req_str(r, "component")?.to_string();
        let dry = req_u128(r, "dry_quanta")?;
        out.push(DomainStockState {
            domain_id: req_str(r, "domain_id")?.to_string(),
            current_revision: req_str(r, "revision_id")?.to_string(),
            remaining_dry: BTreeMap::from([(comp, dry)]),
            remaining_water: req_u128(r, "water_quanta")?,
        });
    }
    Ok(out)
}

fn parse_source_debits(
    fix: &BlastFixture,
    quantum: &str,
) -> Result<Vec<ExtractionSourceDebit>, BlastRefusal> {
    let rows = fix
        .tables
        .get("inputs.source_debits")
        .ok_or_else(|| BlastRefusal::proof_failed("missing [[inputs.source_debits]]"))?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(ExtractionSourceDebit {
            domain_id: req_str(r, "domain_id")?.to_string(),
            expected_revision: req_str(r, "expected_revision")?.to_string(),
            exact_debit: CustodyMass {
                quantum: quantum.to_string(),
                dry_by_component: vec![(
                    req_str(r, "component")?.to_string(),
                    req_u128(r, "dry_quanta")?,
                )],
                water: req_u128(r, "water_quanta")?,
            },
            material_role: ExtractionMaterialRole::parse(req_str(r, "material_role")?)?,
        });
    }
    Ok(out)
}

fn parse_parcel_credits(
    fix: &BlastFixture,
    quantum: &str,
) -> Result<Vec<ExtractionParcelCredit>, BlastRefusal> {
    let rows = fix
        .tables
        .get("inputs.parcel_credits")
        .ok_or_else(|| BlastRefusal::proof_failed("missing [[inputs.parcel_credits]]"))?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let mut dry = Vec::new();
        let h = req_u128(r, "host_rock_quanta")?;
        let c = req_u128(r, "clay_quanta")?;
        if h > 0 {
            dry.push(("host_rock".to_string(), h));
        }
        if c > 0 {
            dry.push(("clay".to_string(), c));
        }
        out.push(ExtractionParcelCredit {
            parcel_id: req_str(r, "parcel_id")?.to_string(),
            destination: ExtractionDestination::parse(req_str(r, "destination")?)?,
            exact_credit: CustodyMass {
                quantum: quantum.to_string(),
                dry_by_component: dry,
                water: req_u128(r, "water_quanta")?,
            },
        });
    }
    Ok(out)
}

fn parse_water_movements(
    fix: &BlastFixture,
    quantum: &str,
) -> Result<Vec<WaterMovementCredit>, BlastRefusal> {
    let rows = fix
        .tables
        .get("inputs.water_movements")
        .ok_or_else(|| BlastRefusal::proof_failed("missing [[inputs.water_movements]]"))?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        out.push(WaterMovementCredit {
            movement: req_str(r, "movement_id")?.to_string(),
            sink_or_node: req_str(r, "sink_or_node")?.to_string(),
            exact_water: WaterQuanta {
                quantum: quantum.to_string(),
                water: req_u128(r, "water_quanta")?,
            },
        });
    }
    Ok(out)
}

/// Summary of executing all 6 registered `GATE-BLAST-01` mutated/negative controls plus
/// PA-prior promotion refusal and M1 Fixture-3 scope-reservation guard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutatedControlsResult {
    pub cut: String,
    pub control_step_ids: Vec<String>,
    pub m1_reserved_stage: ReservedFutureStage,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute every registered `GATE-BLAST-01` mutated/negative control from scratch.
pub fn run_mutated_controls(
    by_step: &BTreeMap<String, BlastFixture>,
    cut: &str,
) -> Result<MutatedControlsResult, BlastRefusal> {
    let mut control_digests: BTreeMap<String, String> = BTreeMap::new();
    let mut control_step_ids = Vec::with_capacity(GATE_BLAST_01_MUTATED_CONTROL_IDS.len());

    for &step_id in &GATE_BLAST_01_MUTATED_CONTROL_IDS {
        let fix = by_step.get(step_id).ok_or_else(|| {
            BlastRefusal::proof_failed(format!("missing mutated control fixture `{step_id}`"))
        })?;
        let res = run_case(fix, cut)?;
        control_digests.insert(step_id.to_string(), res.output_digest.as_str().to_string());
        control_step_ids.push(step_id.to_string());
    }

    // Verify PA DEP weak prior refuses promotion to site-calibrated powder factor (`FQUARRY-REF-818`).
    let promoted_prior = TaggedPowderFactorPrior {
        prior_id: "pa-dep-2025-explosives-intensity".to_string(),
        sample_n: 139,
        p25_lb_per_st: BlastRatio::new(517, 1000)?,
        p50_lb_per_st: BlastRatio::new(13, 20)?,
        p75_lb_per_st: BlastRatio::new(231, 250)?,
        is_site_calibrated_powder_factor: true,
    };
    let prior_err = validate_pa_prior_tag(&promoted_prior)
        .err()
        .ok_or_else(|| {
            BlastRefusal::proof_failed("promoted PA DEP prior unexpectedly passed validation")
        })?;
    if prior_err.code != FQUARRY_REF_818 || prior_err.exit_code != FQUARRY_REF_818_EXIT {
        return Err(BlastRefusal::proof_failed(format!(
            "promoted PA DEP prior returned unexpected refusal {prior_err}"
        )));
    }

    let m1_reserved_stage = m1_reserved_fixture_3_stage();
    if m1_reserved_stage.claimed_in_m0 || m1_reserved_stage.owner_bead != "BD-030" {
        return Err(BlastRefusal::proof_failed(
            "M1 fixture 3 scope reservation violated",
        ));
    }

    #[derive(Serialize)]
    struct CanonicalMutated<'a> {
        control_digests: &'a BTreeMap<String, String>,
        cut: &'a str,
        m1_reserved_stage: &'a ReservedFutureStage,
        pa_prior_promotion_refusal: String,
        synthetic: bool,
    }
    let payload = CanonicalMutated {
        control_digests: &control_digests,
        cut,
        m1_reserved_stage: &m1_reserved_stage,
        pa_prior_promotion_refusal: format!("{}:exit={}", prior_err.code, prior_err.exit_code),
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| BlastRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| BlastRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(MutatedControlsResult {
        cut: cut.to_string(),
        control_step_ids,
        m1_reserved_stage,
        canonical_output_json,
        output_digest,
    })
}

/// Verify that every refusal code/exit in `REGISTERED_BLAST_REFUSALS` matches `registries/refusals.toml`.
pub fn verify_refusal_codes_against_registry_toml(refusals_toml: &str) -> Result<(), BlastRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush = |cur_code: &mut Option<String>,
                 cur_exit: &mut Option<u8>,
                 found: &mut BTreeMap<String, u8>|
     -> Result<(), BlastRefusal> {
        if let Some(code) = cur_code.take() {
            let exit = cur_exit.take().ok_or_else(|| {
                BlastRefusal::proof_failed(format!("refusal row `{code}` missing exit"))
            })?;
            if found.insert(code.clone(), exit).is_some() {
                return Err(BlastRefusal::proof_failed(format!(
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
            cur_code = Some(parse_toml_string(rhs.trim())?);
        } else if let Some(rest) = line.strip_prefix("exit")
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
        {
            let val = rhs.trim().parse::<u8>().map_err(|e| {
                BlastRefusal::proof_failed(format!("invalid exit in refusals.toml: {e}"))
            })?;
            cur_exit = Some(val);
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found)?;

    for &(code, expected_exit) in &REGISTERED_BLAST_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(BlastRefusal::proof_failed(format!(
                "refusal code `{code}` is not registered in registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(BlastRefusal::proof_failed(format!(
                "refusal code `{code}` exit mismatch vs registries/refusals.toml: expected {expected_exit}, got {actual_exit}"
            )));
        }
    }
    Ok(())
}

/// Check a submitted step-id list against the exact 9-fixture `GATE_BLAST_01_STEP_IDS` roster.
pub fn validate_blast_roster_completeness(submitted: &[&str]) -> Result<(), BlastRefusal> {
    let mut seen = BTreeSet::new();
    for &step in submitted {
        if !seen.insert(step) {
            return Err(BlastRefusal::proof_failed(format!(
                "duplicate step `{step}` in GATE-BLAST-01 roster"
            )));
        }
    }
    if submitted != GATE_BLAST_01_STEP_IDS {
        return Err(BlastRefusal::proof_failed(
            "GATE-BLAST-01 roster membership or order mismatch",
        ));
    }
    Ok(())
}

// ============================================================================
// 7. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_blast_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_BLAST_01_MUTATED_CONTROL_IDS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-BLAST-01` (9 frozen fixtures).
pub fn gate_blast_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_BLAST_01_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateBlast01V1`.
///
/// Consumes only `bundle.inputs` (verifying all 9 pinned fixture digests) and the trust-root-
/// validated typed `argv` (`--mode deterministic --cut <cut>`), evaluates all 9 fixtures plus
/// `mutated-controls` from scratch, and returns 10 canonical `OutputDigest`s.
pub fn rerun_gate_blast_01_v1(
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
        detail: format!("failed parsing pinned GATE-BLAST-01 fixtures: {e}"),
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

    let mut outputs = Vec::with_capacity(GATE_BLAST_01_STEP_IDS.len() + 1);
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
