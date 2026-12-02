//! GATE-DISP-01 M0 known-answer battery (`KA-AGG-12`, `KA-AGG-13`, `KA-AGG-10` re-derived on
//! their DR1/DR2 source basis, plus all registered basis, payer, capture, off-site staging, and
//! X2 input-digest-swap mutations).
//!
//! Std-only, `#![forbid(unsafe_code)]`, **zero-float** verifier module (WP-10 / BD-021.10 /
//! `fq-9sq`, plan §§20.3–20.8, `ADR-DISP-01`, `ADR-HAUL-02`, `G-DISP-1`, `INV-DISP-3`,
//! `PX-AGG-08`, `ADJ-X2-3`, `DR1:138-141`, `DR1:342`, `DR2:142`).
//! Keeps `fquarry-verify`'s TCB boundary free of `fquarry-core`, external TOML crates, and
//! floating-point arithmetic (`G-SCOPE-1`, `ADR-VERIFY-06`).
//!
//! Covers M0 exit only. Deployed M1 dispatch (`fquarry-market::dispatch`, `BD-035`) and the
//! signed M1 trace (`BD-041`) are M1 deliverables; this battery stays their reference oracle.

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

/// Canonical gate identifier for M0 dispatch known answers (§20.8, §45.3).
pub const GATE_DISP_01_ID: &str = "GATE-DISP-01";
/// Canonical step-roster identifier for `GATE-DISP-01` M0.
pub const GATE_DISP_01_ROSTER_ID: &str = "gate-disp-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-DISP-01`.
pub const GATE_DISP_01_CUT: &str = "m0-gate-disp-01-cut-001";
/// Fixture schema version string.
pub const DISP_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_disp_01.fixture.v1";

/// Tracked DR1 & DR2 source cuts pinned as fixture inputs only (`fq-9sq`).
pub const DR1_SOURCE_CUT_NAME: &str = "dr1-source-cut";
pub const DR1_SOURCE_CUT_PATH: &str = "deep-research-results-chatgpt.md";
pub const DR1_SOURCE_CUT_DIGEST: &str =
    "e771645fec89df81ccd8910fa5393069fb5dc75bf6119545d4b0d31f7d41f3e8";
pub const DR2_SOURCE_CUT_NAME: &str = "dr2-source-cut";
pub const DR2_SOURCE_CUT_PATH: &str = "deep-research-results-chatgpt-jeprompt.md";
pub const DR2_SOURCE_CUT_DIGEST: &str =
    "d7d4f5997746201d6263933e245eade03a1564f1ea736d60aa23c0fc9bb12bd5";

/// Exact international pound conversion: 1 short ton = 0.90718474 metric tonnes = 45,359,237 / 50,000,000.
pub const METRIC_TONNES_PER_SHORT_TON_NUM: i128 = 45_359_237;
pub const METRIC_TONNES_PER_SHORT_TON_DEN: u128 = 50_000_000;

/// Registered refusal codes and exits used by GATE-DISP-01 M0 (`registries/refusals.toml`).
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_433: &str = "FQUARRY-REF-433";
pub const FQUARRY_REF_433_EXIT: u8 = 4;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;

/// Base case step IDs in canonical roster order (`fq-9sq`).
pub const GATE_DISP_01_BASE_STEP_IDS: [&str; 3] = ["ka-agg-12", "ka-agg-13", "ka-agg-10"];
/// Base case IDs corresponding to `GATE_DISP_01_BASE_STEP_IDS`.
pub const GATE_DISP_01_BASE_CASE_IDS: [&str; 3] = ["KA-AGG-12", "KA-AGG-13", "KA-AGG-10"];

/// All 8 frozen fixture step IDs under `fixtures/known_answers/gate-disp-01/`.
pub const GATE_DISP_01_FIXTURE_IDS: [&str; 8] = [
    "ka-agg-12",
    "ka-agg-12-mut-25st",
    "ka-agg-13",
    "ka-agg-13-mut-missing-payer",
    "ka-agg-13-mut-input-swap",
    "ka-agg-10",
    "ka-agg-10-mut-zero-capture",
    "ka-agg-10-mut-offsite-staging",
];

/// Registered mutated controls executed directly by `rerun_gate_disp_01_v1` (`fq-9sq`).
pub const GATE_DISP_01_CONTROLS: [&str; 6] = [
    "mut-ka-agg-12-25st-basis",
    "mut-ka-agg-13-fixed-rate-capture",
    "mut-ka-agg-13-missing-payer",
    "mut-ka-agg-10-zero-capture",
    "mut-ka-agg-10-offsite-staging",
    "mut-ka-agg-13-input-digest-swap",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateDisp01V1`.
pub const PINNED_GATE_DISP_01_FIXTURES: [(&str, &str); 8] = [
    (
        "ka-agg-12",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-12.toml"),
    ),
    (
        "ka-agg-12-mut-25st",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-12-mut-25st.toml"),
    ),
    (
        "ka-agg-13",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-13.toml"),
    ),
    (
        "ka-agg-13-mut-missing-payer",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-13-mut-missing-payer.toml"),
    ),
    (
        "ka-agg-13-mut-input-swap",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-13-mut-input-swap.toml"),
    ),
    (
        "ka-agg-10",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-10.toml"),
    ),
    (
        "ka-agg-10-mut-zero-capture",
        include_str!("../../fixtures/known_answers/gate-disp-01/ka-agg-10-mut-zero-capture.toml"),
    ),
    (
        "ka-agg-10-mut-offsite-staging",
        include_str!(
            "../../fixtures/known_answers/gate-disp-01/ka-agg-10-mut-offsite-staging.toml"
        ),
    ),
];

// ============================================================================
// Refusal Type
// ============================================================================

/// Typed battery refusal carrying its registered refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl DispRefusal {
    pub fn invalid_money_or_ratio(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_104.to_string(),
            exit_code: FQUARRY_REF_104_EXIT,
            detail: detail.into(),
        }
    }

    pub fn missing_haul_term_or_payer(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_433.to_string(),
            exit_code: FQUARRY_REF_433_EXIT,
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

impl fmt::Display for DispRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

// ============================================================================
// Exact Rational & Money Minor-Unit Types (Zero Float, Single-Boundary Rounding)
// ============================================================================

/// Exact reduced rational (`i128 / u128`, `den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExactRatio {
    pub num: i128,
    pub den: u128,
}

impl ExactRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, DispRefusal> {
        if den == 0 {
            return Err(DispRefusal::invalid_money_or_ratio(
                "rational denominator cannot be zero",
            ));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let g = gcd_u128(num.unsigned_abs(), den);
        let rn = num
            / i128::try_from(g).map_err(|_| {
                DispRefusal::invalid_money_or_ratio("gcd conversion overflow in ExactRatio::new")
            })?;
        let rd = den / g;
        Ok(Self { num: rn, den: rd })
    }

    pub const fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    pub const fn one() -> Self {
        Self { num: 1, den: 1 }
    }

    pub fn parse_canonical(s: &str) -> Result<Self, DispRefusal> {
        let t = s.trim();
        if let Some((n_s, d_s)) = t.split_once('/') {
            let n = n_s.trim().parse::<i128>().map_err(|e| {
                DispRefusal::invalid_money_or_ratio(format!("invalid numerator in `{s}`: {e}"))
            })?;
            let d = d_s.trim().parse::<u128>().map_err(|e| {
                DispRefusal::invalid_money_or_ratio(format!("invalid denominator in `{s}`: {e}"))
            })?;
            Self::new(n, d)
        } else {
            let n = t.parse::<i128>().map_err(|e| {
                DispRefusal::invalid_money_or_ratio(format!("invalid integer ratio `{s}`: {e}"))
            })?;
            Ok(Self::from_int(n))
        }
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

    pub fn checked_neg(self) -> Result<Self, DispRefusal> {
        let n = self
            .num
            .checked_neg()
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio negation overflow"))?;
        Ok(Self {
            num: n,
            den: self.den,
        })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, DispRefusal> {
        let g = gcd_u128(self.den, rhs.den);
        let d1 = i128::try_from(self.den / g)
            .map_err(|_| DispRefusal::invalid_money_or_ratio("denominator overflow"))?;
        let d2 = i128::try_from(rhs.den / g)
            .map_err(|_| DispRefusal::invalid_money_or_ratio("denominator overflow"))?;
        let lhs_n = self
            .num
            .checked_mul(d2)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio add overflow"))?;
        let rhs_n = rhs
            .num
            .checked_mul(d1)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio add overflow"))?;
        let num = lhs_n
            .checked_add(rhs_n)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio add overflow"))?;
        let den = (self.den / g)
            .checked_mul(rhs.den)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio den overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, DispRefusal> {
        self.checked_add(rhs.checked_neg()?)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, DispRefusal> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Self::zero());
        }
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den);
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den);
        let a_n = self.num / i128::try_from(g1).unwrap();
        let b_n = rhs.num / i128::try_from(g2).unwrap();
        let a_d = self.den / g2;
        let b_d = rhs.den / g1;
        let num = a_n
            .checked_mul(b_n)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio mul overflow"))?;
        let den = a_d
            .checked_mul(b_d)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio den overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, DispRefusal> {
        if rhs.num == 0 {
            return Err(DispRefusal::invalid_money_or_ratio(
                "division by zero in ExactRatio",
            ));
        }
        let sign = if rhs.num < 0 { -1i128 } else { 1i128 };
        let inv_num = i128::try_from(rhs.den)
            .ok()
            .and_then(|v| v.checked_mul(sign))
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("ExactRatio reciprocal overflow"))?;
        let inv = Self::new(inv_num, rhs.num.unsigned_abs())?;
        self.checked_mul(inv)
    }

    pub fn to_canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    /// Round exact ratio to `10^places` minor units using strict `HalfEven` rounding (ADR-CORE-02).
    pub fn round_half_even_scaled(self, places: u32) -> Result<i128, DispRefusal> {
        let scale = 10u128
            .checked_pow(places)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("decimal scale overflow"))?;
        let neg = self.num < 0;
        let abs_n = self.num.unsigned_abs();
        let scaled = abs_n
            .checked_mul(scale)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("rounding scale overflow"))?;
        let mut q = scaled / self.den;
        let r = scaled % self.den;
        let twice_r = r
            .checked_mul(2)
            .ok_or_else(|| DispRefusal::invalid_money_or_ratio("rounding remainder overflow"))?;
        match twice_r.cmp(&self.den) {
            Ordering::Greater => q += 1,
            Ordering::Equal if q % 2 == 1 => q += 1,
            _ => {}
        }
        let qi = i128::try_from(q)
            .map_err(|_| DispRefusal::invalid_money_or_ratio("rounded integer overflow"))?;
        Ok(if neg && qi != 0 { -qi } else { qi })
    }

    /// Round once at the display/posting boundary to integer USD cents (`HalfEven`).
    pub fn round_half_even_cents(self) -> Result<Money, DispRefusal> {
        Ok(Money(self.round_half_even_scaled(2)?))
    }

    pub fn format_usd_2dp(self) -> Result<String, DispRefusal> {
        Ok(self.round_half_even_cents()?.format_usd_2dp())
    }

    pub fn format_decimal_1dp(self) -> Result<String, DispRefusal> {
        let v = self.round_half_even_scaled(1)?;
        let sign = if v < 0 { "-" } else { "" };
        let a = v.unsigned_abs();
        Ok(format!("{sign}{}.{}", a / 10, a % 10))
    }
}

impl Ord for ExactRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        // Exact comparison using cross-products via u128 decomposition (handles full i128 range safely)
        match (self.num < 0, other.num < 0) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => cmp_u128_prod(
                self.num.unsigned_abs(),
                other.den,
                other.num.unsigned_abs(),
                self.den,
            ),
            (true, true) => cmp_u128_prod(
                other.num.unsigned_abs(),
                self.den,
                self.num.unsigned_abs(),
                other.den,
            ),
        }
    }
}

impl PartialOrd for ExactRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn cmp_u128_prod(a: u128, b: u128, c: u128, d: u128) -> Ordering {
    let (ahi, alo) = mul_u128_wide(a, b);
    let (chi, clo) = mul_u128_wide(c, d);
    (ahi, alo).cmp(&(chi, clo))
}

fn mul_u128_wide(a: u128, b: u128) -> (u128, u128) {
    let a_lo = a & 0xFFFF_FFFF_FFFF_FFFF;
    let a_hi = a >> 64;
    let b_lo = b & 0xFFFF_FFFF_FFFF_FFFF;
    let b_hi = b >> 64;

    let lo_lo = a_lo * b_lo;
    let hi_lo = a_hi * b_lo;
    let lo_hi = a_lo * b_hi;
    let hi_hi = a_hi * b_hi;

    let cross = (lo_lo >> 64) + (hi_lo & 0xFFFF_FFFF_FFFF_FFFF) + (lo_hi & 0xFFFF_FFFF_FFFF_FFFF);
    let hi = hi_hi + (hi_lo >> 64) + (lo_hi >> 64) + (cross >> 64);
    let lo = (cross << 64) | (lo_lo & 0xFFFF_FFFF_FFFF_FFFF);
    (hi, lo)
}

impl fmt::Display for ExactRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canonical_string())
    }
}

/// Minor-unit USD cents mirror of BD-005 `Money(i128)` (rounded once at display/posting boundary).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Money(pub i128);

impl Money {
    pub fn format_usd_2dp(self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let a = self.0.unsigned_abs();
        format!("{sign}{}.{:02}", a / 100, a % 100)
    }
}

/// Quantity unit basis for dispatch rates (never converts implicitly).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayloadUnit {
    PayableShortTon,
    PayableMetricTonne,
}

/// Fixture-local mirror of BD-005 `UnitRate { amount, money_basis, quantity }`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitRate {
    pub amount: ExactRatio,
    pub money_basis: String,
    pub quantity: PayloadUnit,
}

impl UnitRate {
    pub fn usd_per_payable_st(amount: ExactRatio) -> Self {
        Self {
            amount,
            money_basis: "USD/payable_short_ton".to_string(),
            quantity: PayloadUnit::PayableShortTon,
        }
    }

    /// Explicit NIST exact conversion (`1 st = 45,359,237 / 50,000,000 t`):
    /// `$/t = ($/st) / 0.90718474`, `$/st = ($/t) * 0.90718474`.
    pub fn convert_unit(&self, target: PayloadUnit) -> Result<Self, DispRefusal> {
        if self.quantity == target {
            return Ok(self.clone());
        }
        let factor = ExactRatio::new(
            METRIC_TONNES_PER_SHORT_TON_NUM,
            METRIC_TONNES_PER_SHORT_TON_DEN,
        )?;
        match (self.quantity, target) {
            (PayloadUnit::PayableShortTon, PayloadUnit::PayableMetricTonne) => Ok(Self {
                amount: self.amount.checked_div(factor)?,
                money_basis: "USD/payable_metric_tonne".to_string(),
                quantity: target,
            }),
            (PayloadUnit::PayableMetricTonne, PayloadUnit::PayableShortTon) => Ok(Self {
                amount: self.amount.checked_mul(factor)?,
                money_basis: "USD/payable_short_ton".to_string(),
                quantity: target,
            }),
            _ => unreachable!(),
        }
    }
}

// ============================================================================
// Core GATE-DISP-01 Reference Functions (`haul_cycle_cost`, `wait_cost`, `pilot_cash`)
// ============================================================================

/// Exact result of `haul_cycle_cost` (KA-AGG-12).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HaulCycleCostResult {
    pub distance_mi: ExactRatio,
    pub cycle_hours: ExactRatio,
    pub cost_per_load: ExactRatio,
    pub cost_per_st: UnitRate,
    pub cost_per_st_cents: Money,
    pub slope_per_mi: ExactRatio,
}

impl HaulCycleCostResult {
    /// Explicit short-ton -> metric-tonne rescaling: `$/load` stays unchanged, `$/t = ($/st) / 0.90718474`.
    pub fn to_metric_tonne_rate(&self) -> Result<(ExactRatio, UnitRate), DispRefusal> {
        Ok((
            self.cost_per_load,
            self.cost_per_st
                .convert_unit(PayloadUnit::PayableMetricTonne)?,
        ))
    }
}

/// Exact rational true-cycle haul cost:
/// `cycle = 2 * d / speed + fixed_h`, `$/load = cycle * rate`, `$/st = ($/load) / payload`.
/// Rounds to cents strictly once at the display/posting boundary (never on intermediates).
pub fn haul_cycle_cost(
    distance_mi: ExactRatio,
    speed_mph: ExactRatio,
    fixed_h: ExactRatio,
    rate_usd_per_h: ExactRatio,
    payload_st: ExactRatio,
) -> Result<HaulCycleCostResult, DispRefusal> {
    if distance_mi.is_negative() || fixed_h.is_negative() || rate_usd_per_h.is_negative() {
        return Err(DispRefusal::invalid_money_or_ratio(
            "distance, fixed hours, and rate must be non-negative",
        ));
    }
    if !speed_mph.is_positive() || !payload_st.is_positive() {
        return Err(DispRefusal::invalid_money_or_ratio(
            "speed and payload must be strictly positive",
        ));
    }
    let drive_h = ExactRatio::from_int(2)
        .checked_mul(distance_mi)?
        .checked_div(speed_mph)?;
    let cycle_hours = drive_h.checked_add(fixed_h)?;
    let cost_per_load = cycle_hours.checked_mul(rate_usd_per_h)?;
    let per_st = cost_per_load.checked_div(payload_st)?;
    let cost_per_st_cents = per_st.round_half_even_cents()?;
    let slope_per_mi = ExactRatio::from_int(2)
        .checked_mul(rate_usd_per_h)?
        .checked_div(speed_mph.checked_mul(payload_st)?)?;
    Ok(HaulCycleCostResult {
        distance_mi,
        cycle_hours,
        cost_per_load,
        cost_per_st: UnitRate::usd_per_payable_st(per_st),
        cost_per_st_cents,
        slope_per_mi,
    })
}

/// Carrier contract & payer basis for KA-AGG-13 cash capture separation (`ADR-HAUL-02`, `G-DISP-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HaulCashContract {
    /// Fixed-rate carrier with unchanged loads and contract terms -> $0 producer savings.
    FixedRateUnchanged,
    /// Hourly carrier contract with an evidenced paid-hour reduction on a dated paid event.
    EvidencedPaidHourReduction {
        paid_event_date: String,
        captured_minutes: ExactRatio,
    },
    /// Missing haul term or payer basis -> cash analysis refuses FQUARRY-REF-433 (exit 4).
    MissingHaulTermOrPayer,
}

/// Evidenced producer cash savings on a wait-reduction event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProducerCashSavings {
    pub savings_per_load: ExactRatio,
    pub savings_per_st: UnitRate,
    pub savings_per_st_cents: Money,
    pub paid_event_date: Option<String>,
}

/// Exact result of `wait_cost` (KA-AGG-13): always reports physical gross wait cost, and separates
/// contract/payer-gated producer cash savings (`FQUARRY-REF-433` exit 4 when term/payer missing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitCostResult {
    pub gross_per_load: ExactRatio,
    pub gross_per_load_cents: Money,
    pub gross_per_st: UnitRate,
    pub gross_per_st_cents: Money,
    pub producer_cash: Result<ProducerCashSavings, DispRefusal>,
}

/// Exact wait cost & producer cash capture evaluation (`KA-AGG-13`, `ADR-HAUL-02`, `G-DISP-1`).
pub fn wait_cost(
    minutes: ExactRatio,
    rate_usd_per_h: ExactRatio,
    payload_st: ExactRatio,
    contract: &HaulCashContract,
) -> Result<WaitCostResult, DispRefusal> {
    if minutes.is_negative() || rate_usd_per_h.is_negative() {
        return Err(DispRefusal::invalid_money_or_ratio(
            "wait minutes and hourly rate must be non-negative",
        ));
    }
    if !payload_st.is_positive() {
        return Err(DispRefusal::invalid_money_or_ratio(
            "payload must be strictly positive",
        ));
    }
    let hours = minutes.checked_div(ExactRatio::from_int(60))?;
    let gross_per_load = hours.checked_mul(rate_usd_per_h)?;
    let gross_per_st_rat = gross_per_load.checked_div(payload_st)?;
    let gross_per_load_cents = gross_per_load.round_half_even_cents()?;
    let gross_per_st_cents = gross_per_st_rat.round_half_even_cents()?;

    let producer_cash = match contract {
        HaulCashContract::FixedRateUnchanged => Ok(ProducerCashSavings {
            savings_per_load: ExactRatio::zero(),
            savings_per_st: UnitRate::usd_per_payable_st(ExactRatio::zero()),
            savings_per_st_cents: Money(0),
            paid_event_date: None,
        }),
        HaulCashContract::EvidencedPaidHourReduction {
            paid_event_date,
            captured_minutes,
        } => {
            if paid_event_date.trim().is_empty() {
                Err(DispRefusal::missing_haul_term_or_payer(
                    "evidenced paid-hour reduction requires a dated paid event",
                ))
            } else if captured_minutes.is_negative() {
                Err(DispRefusal::invalid_money_or_ratio(
                    "captured paid minutes cannot be negative",
                ))
            } else {
                // Bounded strictly above by the physical wait reduction (`<= $20/load`, `<= $0.80/st`).
                let eff_min = if *captured_minutes > minutes {
                    minutes
                } else {
                    *captured_minutes
                };
                let sav_load = eff_min
                    .checked_div(ExactRatio::from_int(60))?
                    .checked_mul(rate_usd_per_h)?;
                let sav_st = sav_load.checked_div(payload_st)?;
                let sav_cents = sav_st.round_half_even_cents()?;
                Ok(ProducerCashSavings {
                    savings_per_load: sav_load,
                    savings_per_st: UnitRate::usd_per_payable_st(sav_st),
                    savings_per_st_cents: sav_cents,
                    paid_event_date: Some(paid_event_date.clone()),
                })
            }
        }
        HaulCashContract::MissingHaulTermOrPayer => Err(DispRefusal::missing_haul_term_or_payer(
            "cash analysis refused: haul term or payer basis is missing (physical gross wait cost still reported)",
        )),
    };

    Ok(WaitCostResult {
        gross_per_load,
        gross_per_load_cents,
        gross_per_st: UnitRate::usd_per_payable_st(gross_per_st_rat),
        gross_per_st_cents,
        producer_cash,
    })
}

/// Trip cohort measurement boundary (`ADR-DISP-01`, `PX-AGG-08`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StagingBoundary {
    /// Trip timed from first required staging through return.
    FromFirstRequiredStaging,
    /// Wait shifted out of the scale gate into off-site staging -> zero true capture (`PX-AGG-08`).
    ShiftedToOffsiteStaging,
}

/// Offered cohort denominator retaining every deferred, rejected, or abandoned load (`INV-DISP-3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferedCohort {
    pub served: u64,
    pub deferred: u64,
    pub rejected: u64,
    pub abandoned: u64,
}

impl OfferedCohort {
    pub const fn total_offered(self) -> u64 {
        self.served
            .saturating_add(self.deferred)
            .saturating_add(self.rejected)
            .saturating_add(self.abandoned)
    }
}

/// Simple payback disposition for `pilot_cash` (KA-AGG-10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaybackDisposition {
    Finite {
        years_exact: ExactRatio,
        years_1dp: String,
    },
    Failed {
        reason: String,
    },
}

/// Typed inputs to `pilot_cash` (`KA-AGG-10`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PilotCashInputs {
    pub volume_st_per_yr: ExactRatio,
    pub arranged_share: ExactRatio,
    pub payload_st: ExactRatio,
    pub minutes_saved_per_load: ExactRatio,
    pub rate_usd_per_h: ExactRatio,
    pub leakage_rate: ExactRatio,
    pub billed_revenue_usd: ExactRatio,
    pub opex_usd_per_yr: ExactRatio,
    pub capex_usd: ExactRatio,
    pub capture_fraction: ExactRatio,
    pub staging_boundary: StagingBoundary,
}

/// Exact output of `pilot_cash` (`KA-AGG-10`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PilotCashResult {
    pub arranged_st: ExactRatio,
    pub loads_per_yr: ExactRatio,
    pub mass_conserved: bool,
    pub effective_capture: ExactRatio,
    pub time_capture_usd: ExactRatio,
    pub leakage_recovery_usd: ExactRatio,
    pub recurring_gross_usd: ExactRatio,
    pub recurring_net_usd: ExactRatio,
    pub recurring_net_cents: Money,
    pub payback: PaybackDisposition,
    pub breakeven_capture: Option<ExactRatio>,
    pub cohort_counted_from_first_required_staging: bool,
}

/// Exact rational dispatch pilot cash & simple payback calculation (`KA-AGG-10`).
pub fn pilot_cash(inp: &PilotCashInputs) -> Result<PilotCashResult, DispRefusal> {
    if inp.volume_st_per_yr.is_negative()
        || inp.arranged_share.is_negative()
        || inp.arranged_share > ExactRatio::one()
        || !inp.payload_st.is_positive()
        || inp.minutes_saved_per_load.is_negative()
        || inp.rate_usd_per_h.is_negative()
        || inp.leakage_rate.is_negative()
        || inp.billed_revenue_usd.is_negative()
        || inp.opex_usd_per_yr.is_negative()
        || inp.capex_usd.is_negative()
        || inp.capture_fraction.is_negative()
        || inp.capture_fraction > ExactRatio::one()
    {
        return Err(DispRefusal::invalid_money_or_ratio(
            "invalid domain value in PilotCashInputs",
        ));
    }

    let arranged_st = inp.volume_st_per_yr.checked_mul(inp.arranged_share)?;
    let loads_per_yr = arranged_st.checked_div(inp.payload_st)?;
    let mass_conserved = loads_per_yr.checked_mul(inp.payload_st)? == arranged_st;

    let effective_capture = match inp.staging_boundary {
        StagingBoundary::FromFirstRequiredStaging => inp.capture_fraction,
        StagingBoundary::ShiftedToOffsiteStaging => ExactRatio::zero(),
    };
    let full_time_capture = loads_per_yr
        .checked_mul(
            inp.minutes_saved_per_load
                .checked_div(ExactRatio::from_int(60))?,
        )?
        .checked_mul(inp.rate_usd_per_h)?;
    let time_capture_usd = full_time_capture.checked_mul(effective_capture)?;
    let leakage_recovery_usd = inp.leakage_rate.checked_mul(inp.billed_revenue_usd)?;
    let recurring_gross_usd = time_capture_usd.checked_add(leakage_recovery_usd)?;
    let recurring_net_usd = recurring_gross_usd.checked_sub(inp.opex_usd_per_yr)?;
    let recurring_net_cents = recurring_net_usd.round_half_even_cents()?;

    let payback = if recurring_net_usd.is_positive() {
        let yrs = inp.capex_usd.checked_div(recurring_net_usd)?;
        let y1 = yrs.format_decimal_1dp()?;
        PaybackDisposition::Finite {
            years_exact: yrs,
            years_1dp: y1,
        }
    } else {
        PaybackDisposition::Failed {
            reason: "non_positive_recurring_net".to_string(),
        }
    };

    let breakeven_capture = if full_time_capture.is_positive() {
        let shortfall = inp.opex_usd_per_yr.checked_sub(leakage_recovery_usd)?;
        Some(shortfall.checked_div(full_time_capture)?)
    } else {
        None
    };

    Ok(PilotCashResult {
        arranged_st,
        loads_per_yr,
        mass_conserved,
        effective_capture,
        time_capture_usd,
        leakage_recovery_usd,
        recurring_gross_usd,
        recurring_net_usd,
        recurring_net_cents,
        payback,
        breakeven_capture,
        cohort_counted_from_first_required_staging: true,
    })
}

// ============================================================================
// Strict Std-Only TOML Parser & Bound Inputs Digest
// ============================================================================

#[derive(Clone, Debug)]
struct ParsedToml {
    scalars: BTreeMap<String, String>,
    inputs_map: BTreeMap<String, String>,
}

impl ParsedToml {
    fn parse(raw: &str) -> Result<Self, DispRefusal> {
        let mut section = String::new();
        let mut scalars = BTreeMap::new();
        let mut inputs_map = BTreeMap::new();
        let mut in_multiline = false;
        let mut mkey = String::new();
        let mut mbuf = String::new();

        for (idx, raw_line) in raw.lines().enumerate() {
            let line = raw_line.trim();
            if in_multiline {
                if let Some(before) = line.strip_suffix("\"\"\"") {
                    mbuf.push_str(before);
                    scalars.insert(mkey.clone(), mbuf.clone());
                    in_multiline = false;
                    mkey.clear();
                    mbuf.clear();
                } else {
                    mbuf.push_str(raw_line);
                    mbuf.push('\n');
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
                return Err(DispRefusal::proof_failed(format!(
                    "malformed TOML line {}: `{line}`",
                    idx + 1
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
                    mkey = full_key;
                    mbuf.clear();
                    if !rest.is_empty() {
                        mbuf.push_str(rest);
                        mbuf.push('\n');
                    }
                }
                continue;
            }
            let val_str = if v.starts_with('"') && v.ends_with('"') && v.len() >= 2 {
                v[1..v.len() - 1].to_string()
            } else {
                v.split('#').next().unwrap_or(v).trim().to_string()
            };
            if section == "inputs" {
                inputs_map.insert(k.to_string(), val_str.clone());
            }
            scalars.insert(full_key, val_str);
        }
        if in_multiline {
            return Err(DispRefusal::proof_failed(
                "unterminated multiline string in TOML fixture",
            ));
        }
        Ok(Self {
            scalars,
            inputs_map,
        })
    }

    fn req_str(&self, key: &str) -> Result<&str, DispRefusal> {
        self.scalars
            .get(key)
            .map(String::as_str)
            .ok_or_else(|| DispRefusal::proof_failed(format!("missing fixture key `{key}`")))
    }

    fn req_rat(&self, key: &str) -> Result<ExactRatio, DispRefusal> {
        ExactRatio::parse_canonical(self.req_str(key)?)
    }

    fn req_i128(&self, key: &str) -> Result<i128, DispRefusal> {
        self.req_str(key)?
            .parse::<i128>()
            .map_err(|e| DispRefusal::proof_failed(format!("invalid i128 for `{key}`: {e}")))
    }

    fn req_u64(&self, key: &str) -> Result<u64, DispRefusal> {
        self.req_str(key)?
            .parse::<u64>()
            .map_err(|e| DispRefusal::proof_failed(format!("invalid u64 for `{key}`: {e}")))
    }

    fn req_bool(&self, key: &str) -> Result<bool, DispRefusal> {
        match self.req_str(key)? {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(DispRefusal::proof_failed(format!(
                "invalid bool `{other}` for `{key}`"
            ))),
        }
    }

    fn has_key(&self, key: &str) -> bool {
        self.scalars.contains_key(key)
    }

    /// Canonical BLAKE3-256 digest of RFC 8785 JCS of this fixture's `[inputs]` table.
    fn canonical_inputs_digest(&self) -> Result<WireDigest, DispRefusal> {
        let jcs = to_jcs_bytes(&self.inputs_map, VERIFY_BUDGET)
            .map_err(|e| DispRefusal::proof_failed(format!("jcs encode inputs: {e}")))?;
        Ok(blake3_wire_digest(&jcs))
    }
}

fn validate_fixture_header(doc: &ParsedToml) -> Result<(String, String, WireDigest), DispRefusal> {
    if doc.req_str("schema_version")? != DISP_FIXTURE_SCHEMA_V1 {
        return Err(DispRefusal::proof_failed(
            "unexpected fixture schema_version",
        ));
    }
    if doc.req_str("gate_id")? != GATE_DISP_01_ID {
        return Err(DispRefusal::proof_failed("unexpected fixture gate_id"));
    }
    if !doc.req_bool("synthetic")? {
        return Err(DispRefusal::proof_failed(
            "GATE-DISP-01 M0 fixtures must declare synthetic = true",
        ));
    }
    if doc.req_str("world")? != "Sim" {
        return Err(DispRefusal::proof_failed(
            "GATE-DISP-01 M0 fixtures must declare world = \"Sim\"",
        ));
    }
    // Verify source cut digest matches tracked DR1 or DR2 pin
    let cut_path = doc.req_str("source_cut_path")?;
    let cut_digest = doc.req_str("source_cut_digest")?;
    let expected_cut_digest = match cut_path {
        DR1_SOURCE_CUT_PATH => DR1_SOURCE_CUT_DIGEST,
        DR2_SOURCE_CUT_PATH => DR2_SOURCE_CUT_DIGEST,
        other => {
            return Err(DispRefusal::proof_failed(format!(
                "unregistered DR source_cut_path `{other}`"
            )));
        }
    };
    if cut_digest != expected_cut_digest {
        return Err(DispRefusal::proof_failed(format!(
            "source_cut_digest mismatch for `{cut_path}`: `{cut_digest}` != `{expected_cut_digest}`"
        )));
    }
    // Verify bound inputs digest matches the actual canonical JCS digest of `[inputs]`
    let computed_inputs_digest = doc.canonical_inputs_digest()?;
    let declared_inputs_digest = doc.req_str("source_inputs_digest")?;
    if computed_inputs_digest.as_str() != declared_inputs_digest {
        return Err(DispRefusal::proof_failed(format!(
            "bound source_inputs_digest mismatch: computed `{}` != declared `{declared_inputs_digest}`",
            computed_inputs_digest.as_str()
        )));
    }
    Ok((
        doc.req_str("case_id")?.to_string(),
        doc.req_str("step_id")?.to_string(),
        computed_inputs_digest,
    ))
}

fn eq_rat(field: &str, actual: ExactRatio, expected: ExactRatio) -> Result<(), DispRefusal> {
    if actual != expected {
        return Err(DispRefusal::proof_failed(format!(
            "rational mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn eq_str(field: &str, actual: &str, expected: &str) -> Result<(), DispRefusal> {
    if actual != expected {
        return Err(DispRefusal::proof_failed(format!(
            "string mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn eq_i128(field: &str, actual: i128, expected: i128) -> Result<(), DispRefusal> {
    if actual != expected {
        return Err(DispRefusal::proof_failed(format!(
            "integer mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn eq_u64(field: &str, actual: u64, expected: u64) -> Result<(), DispRefusal> {
    if actual != expected {
        return Err(DispRefusal::proof_failed(format!(
            "integer mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

fn eq_bool(field: &str, actual: bool, expected: bool) -> Result<(), DispRefusal> {
    if actual != expected {
        return Err(DispRefusal::proof_failed(format!(
            "boolean mismatch on `{field}`: computed `{actual}` != expected `{expected}`"
        )));
    }
    Ok(())
}

// ============================================================================
// Structured Case & Control Reports (Zero Echo, Schema-Driven)
// ============================================================================

/// Canonical report emitted by executing one GATE-DISP-01 fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispCaseReport {
    pub gate_id: String,
    pub case_id: String,
    pub step_id: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub refusal_code: Option<String>,
    pub exit_code: u8,
    pub computed_values: BTreeMap<String, String>,
}

/// Canonical report emitted by executing one named mutated control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispControlReport {
    pub gate_id: String,
    pub control_id: String,
    pub case_id: String,
    pub synthetic: bool,
    pub fixture_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub expected_refusal_code: Option<String>,
    pub observed_refusal_code: Option<String>,
    pub exit_code: u8,
    pub passed_as_expected: bool,
    pub computed_values: BTreeMap<String, String>,
}

/// Evaluate one GATE-DISP-01 fixture strictly from its input structure (never branching on `case_id`).
pub fn evaluate_fixture_str(raw: &str) -> Result<DispCaseReport, DispRefusal> {
    let fixture_digest = blake3_wire_digest(raw.as_bytes());
    let doc = ParsedToml::parse(raw)?;
    let (case_id, step_id, inputs_digest) = validate_fixture_header(&doc)?;

    if doc.has_key("inputs.d1_mi") && doc.has_key("inputs.speed_mph") {
        eval_haul_cycle_fixture(&doc, &case_id, &step_id, fixture_digest, inputs_digest)
    } else if doc.has_key("inputs.minutes_removed") && doc.has_key("inputs.paid_event_date") {
        eval_wait_cost_fixture(&doc, &case_id, &step_id, fixture_digest, inputs_digest)
    } else if doc.has_key("inputs.volume_st_per_yr") && doc.has_key("inputs.staging_boundary") {
        eval_pilot_cash_fixture(&doc, &case_id, &step_id, fixture_digest, inputs_digest)
    } else {
        Err(DispRefusal::proof_failed(format!(
            "unrecognized GATE-DISP-01 fixture input schema in `{step_id}`"
        )))
    }
}

fn eval_haul_cycle_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
    inputs_digest: WireDigest,
) -> Result<DispCaseReport, DispRefusal> {
    let d1 = doc.req_rat("inputs.d1_mi")?;
    let d2 = doc.req_rat("inputs.d2_mi")?;
    let d3 = doc.req_rat("inputs.d3_mi")?;
    let speed = doc.req_rat("inputs.speed_mph")?;
    let fixed_h = doc.req_rat("inputs.fixed_hours")?;
    let rate = doc.req_rat("inputs.rate_usd_per_h")?;
    let payload = doc.req_rat("inputs.payload_st")?;

    let c10 = haul_cycle_cost(d1, speed, fixed_h, rate, payload)?;
    let c20 = haul_cycle_cost(d2, speed, fixed_h, rate, payload)?;
    let c40 = haul_cycle_cost(d3, speed, fixed_h, rate, payload)?;

    eq_rat(
        "cost_10_per_st_exact",
        c10.cost_per_st.amount,
        doc.req_rat("expected.cost_10_per_st_exact")?,
    )?;
    eq_rat(
        "cost_20_per_st_exact",
        c20.cost_per_st.amount,
        doc.req_rat("expected.cost_20_per_st_exact")?,
    )?;
    eq_rat(
        "cost_40_per_st_exact",
        c40.cost_per_st.amount,
        doc.req_rat("expected.cost_40_per_st_exact")?,
    )?;
    eq_i128(
        "cost_10_cents",
        c10.cost_per_st_cents.0,
        doc.req_i128("expected.cost_10_cents")?,
    )?;
    eq_i128(
        "cost_20_cents",
        c20.cost_per_st_cents.0,
        doc.req_i128("expected.cost_20_cents")?,
    )?;
    eq_i128(
        "cost_40_cents",
        c40.cost_per_st_cents.0,
        doc.req_i128("expected.cost_40_cents")?,
    )?;
    eq_str(
        "cost_10_usd_2dp",
        &c10.cost_per_st_cents.format_usd_2dp(),
        doc.req_str("expected.cost_10_usd_2dp")?,
    )?;
    eq_str(
        "cost_20_usd_2dp",
        &c20.cost_per_st_cents.format_usd_2dp(),
        doc.req_str("expected.cost_20_usd_2dp")?,
    )?;
    eq_str(
        "cost_40_usd_2dp",
        &c40.cost_per_st_cents.format_usd_2dp(),
        doc.req_str("expected.cost_40_usd_2dp")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "cost_10_per_st_exact".into(),
        c10.cost_per_st.amount.to_canonical_string(),
    );
    cv.insert(
        "cost_20_per_st_exact".into(),
        c20.cost_per_st.amount.to_canonical_string(),
    );
    cv.insert(
        "cost_40_per_st_exact".into(),
        c40.cost_per_st.amount.to_canonical_string(),
    );
    cv.insert(
        "cost_10_usd_2dp".into(),
        c10.cost_per_st_cents.format_usd_2dp(),
    );
    cv.insert(
        "cost_20_usd_2dp".into(),
        c20.cost_per_st_cents.format_usd_2dp(),
    );
    cv.insert(
        "cost_40_usd_2dp".into(),
        c40.cost_per_st_cents.format_usd_2dp(),
    );

    if doc.has_key("base_source_inputs_digest") {
        let base_d = doc.req_str("base_source_inputs_digest")?;
        let differs = inputs_digest.as_str() != base_d;
        eq_bool(
            "rejected_as_ka_agg_12",
            differs,
            doc.req_bool("expected.rejected_as_ka_agg_12")?,
        )?;
        let err = if differs {
            DispRefusal::proof_failed(
                "mutated payload basis differs from KA-AGG-12 24 st source basis",
            )
        } else {
            return Err(DispRefusal::proof_failed(
                "25 st basis mutation unexpectedly matched base inputs digest",
            ));
        };
        eq_str(
            "refusal_code",
            &err.code,
            doc.req_str("expected.refusal_code")?,
        )?;
        eq_u64(
            "refusal_exit",
            u64::from(err.exit_code),
            doc.req_u64("expected.refusal_exit")?,
        )?;
        cv.insert("rejected_as_ka_agg_12".into(), "true".into());
        return Ok(DispCaseReport {
            gate_id: GATE_DISP_01_ID.to_string(),
            case_id: case_id.to_string(),
            step_id: step_id.to_string(),
            synthetic: true,
            fixture_digest,
            inputs_digest,
            refusal_code: Some(err.code),
            exit_code: err.exit_code,
            computed_values: cv,
        });
    }

    // Base KA-AGG-12 assertions
    eq_rat(
        "cycle_10_h_exact",
        c10.cycle_hours,
        doc.req_rat("expected.cycle_10_h_exact")?,
    )?;
    eq_rat(
        "cycle_20_h_exact",
        c20.cycle_hours,
        doc.req_rat("expected.cycle_20_h_exact")?,
    )?;
    eq_rat(
        "cycle_40_h_exact",
        c40.cycle_hours,
        doc.req_rat("expected.cycle_40_h_exact")?,
    )?;
    eq_rat(
        "cost_10_per_load_exact",
        c10.cost_per_load,
        doc.req_rat("expected.cost_10_per_load_exact")?,
    )?;
    eq_rat(
        "cost_20_per_load_exact",
        c20.cost_per_load,
        doc.req_rat("expected.cost_20_per_load_exact")?,
    )?;
    eq_rat(
        "cost_40_per_load_exact",
        c40.cost_per_load,
        doc.req_rat("expected.cost_40_per_load_exact")?,
    )?;
    eq_rat(
        "slope_per_mi_exact",
        c10.slope_per_mi,
        doc.req_rat("expected.slope_per_mi_exact")?,
    )?;
    let diff_20_10 = c20.cost_per_st.amount.checked_sub(c10.cost_per_st.amount)?;
    let diff_40_20 = c40.cost_per_st.amount.checked_sub(c20.cost_per_st.amount)?;
    eq_rat(
        "diff_20_10_exact",
        diff_20_10,
        doc.req_rat("expected.diff_20_10_exact")?,
    )?;
    eq_rat(
        "diff_40_20_exact",
        diff_40_20,
        doc.req_rat("expected.diff_40_20_exact")?,
    )?;
    cv.insert(
        "cycle_10_h_exact".into(),
        c10.cycle_hours.to_canonical_string(),
    );
    cv.insert(
        "cycle_20_h_exact".into(),
        c20.cycle_hours.to_canonical_string(),
    );
    cv.insert(
        "cycle_40_h_exact".into(),
        c40.cycle_hours.to_canonical_string(),
    );
    cv.insert(
        "slope_per_mi_exact".into(),
        c10.slope_per_mi.to_canonical_string(),
    );

    Ok(DispCaseReport {
        gate_id: GATE_DISP_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        inputs_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
    })
}

fn eval_wait_cost_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
    inputs_digest: WireDigest,
) -> Result<DispCaseReport, DispRefusal> {
    let mins = doc.req_rat("inputs.minutes_removed")?;
    let rate = doc.req_rat("inputs.rate_usd_per_h")?;
    let payload = doc.req_rat("inputs.payload_st")?;
    let paid_date = doc.req_str("inputs.paid_event_date")?.to_string();
    let captured_mins = doc.req_rat("inputs.captured_minutes_paid_event")?;

    let mut cv = BTreeMap::new();

    if doc.has_key("mutation.cash_contract") {
        let missing = wait_cost(
            mins,
            rate,
            payload,
            &HaulCashContract::MissingHaulTermOrPayer,
        )?;
        eq_rat(
            "physical_gross_per_load_exact",
            missing.gross_per_load,
            doc.req_rat("expected.physical_gross_per_load_exact")?,
        )?;
        eq_rat(
            "physical_gross_per_st_exact",
            missing.gross_per_st.amount,
            doc.req_rat("expected.physical_gross_per_st_exact")?,
        )?;
        eq_str(
            "physical_gross_per_st_usd_2dp",
            &missing.gross_per_st_cents.format_usd_2dp(),
            doc.req_str("expected.physical_gross_per_st_usd_2dp")?,
        )?;
        let err = missing
            .producer_cash
            .expect_err("missing haul term or payer must refuse cash analysis");
        eq_str(
            "cash_analysis_refusal_code",
            &err.code,
            doc.req_str("expected.cash_analysis_refusal_code")?,
        )?;
        eq_u64(
            "cash_analysis_refusal_exit",
            u64::from(err.exit_code),
            doc.req_u64("expected.cash_analysis_refusal_exit")?,
        )?;
        cv.insert(
            "physical_gross_per_st_exact".into(),
            missing.gross_per_st.amount.to_canonical_string(),
        );
        cv.insert("cash_analysis_refusal_code".into(), err.code.clone());
        return Ok(DispCaseReport {
            gate_id: GATE_DISP_01_ID.to_string(),
            case_id: case_id.to_string(),
            step_id: step_id.to_string(),
            synthetic: true,
            fixture_digest,
            inputs_digest,
            refusal_code: Some(err.code),
            exit_code: err.exit_code,
            computed_values: cv,
        });
    }

    if doc.has_key("base_source_inputs_digest") {
        let res = wait_cost(mins, rate, payload, &HaulCashContract::FixedRateUnchanged)?;
        eq_rat(
            "same_printed_gross_per_load_exact",
            res.gross_per_load,
            doc.req_rat("expected.same_printed_gross_per_load_exact")?,
        )?;
        eq_rat(
            "same_printed_gross_per_st_exact",
            res.gross_per_st.amount,
            doc.req_rat("expected.same_printed_gross_per_st_exact")?,
        )?;
        let base_d = doc.req_str("base_source_inputs_digest")?;
        let matches = inputs_digest.as_str() == base_d;
        eq_bool(
            "inputs_digest_matches_base",
            matches,
            doc.req_bool("expected.inputs_digest_matches_base")?,
        )?;
        let err = if !matches {
            DispRefusal::proof_failed(
                "input-digest swap rejected: same printed dollars from different DR inputs",
            )
        } else {
            return Err(DispRefusal::proof_failed(
                "input-swap control unexpectedly matched base inputs digest",
            ));
        };
        eq_str(
            "refusal_code",
            &err.code,
            doc.req_str("expected.refusal_code")?,
        )?;
        eq_u64(
            "refusal_exit",
            u64::from(err.exit_code),
            doc.req_u64("expected.refusal_exit")?,
        )?;
        cv.insert(
            "gross_per_load_exact".into(),
            res.gross_per_load.to_canonical_string(),
        );
        cv.insert(
            "gross_per_st_exact".into(),
            res.gross_per_st.amount.to_canonical_string(),
        );
        cv.insert("inputs_digest_matches_base".into(), "false".into());
        return Ok(DispCaseReport {
            gate_id: GATE_DISP_01_ID.to_string(),
            case_id: case_id.to_string(),
            step_id: step_id.to_string(),
            synthetic: true,
            fixture_digest,
            inputs_digest,
            refusal_code: Some(err.code),
            exit_code: err.exit_code,
            computed_values: cv,
        });
    }

    // Base KA-AGG-13: physical gross + fixed-rate ($0) + evidenced paid-hour reduction (<= $0.80/st)
    let fixed = wait_cost(mins, rate, payload, &HaulCashContract::FixedRateUnchanged)?;
    let fixed_cash = fixed.producer_cash?;
    let paid = wait_cost(
        mins,
        rate,
        payload,
        &HaulCashContract::EvidencedPaidHourReduction {
            paid_event_date: paid_date.clone(),
            captured_minutes: captured_mins,
        },
    )?;
    let paid_cash = paid.producer_cash?;

    eq_rat(
        "gross_per_load_exact",
        fixed.gross_per_load,
        doc.req_rat("expected.gross_per_load_exact")?,
    )?;
    eq_i128(
        "gross_per_load_cents",
        fixed.gross_per_load_cents.0,
        doc.req_i128("expected.gross_per_load_cents")?,
    )?;
    eq_str(
        "gross_per_load_usd_2dp",
        &fixed.gross_per_load_cents.format_usd_2dp(),
        doc.req_str("expected.gross_per_load_usd_2dp")?,
    )?;
    eq_rat(
        "gross_per_st_exact",
        fixed.gross_per_st.amount,
        doc.req_rat("expected.gross_per_st_exact")?,
    )?;
    eq_i128(
        "gross_per_st_cents",
        fixed.gross_per_st_cents.0,
        doc.req_i128("expected.gross_per_st_cents")?,
    )?;
    eq_str(
        "gross_per_st_usd_2dp",
        &fixed.gross_per_st_cents.format_usd_2dp(),
        doc.req_str("expected.gross_per_st_usd_2dp")?,
    )?;
    eq_rat(
        "fixed_rate_producer_savings_per_load_exact",
        fixed_cash.savings_per_load,
        doc.req_rat("expected.fixed_rate_producer_savings_per_load_exact")?,
    )?;
    eq_rat(
        "fixed_rate_producer_savings_per_st_exact",
        fixed_cash.savings_per_st.amount,
        doc.req_rat("expected.fixed_rate_producer_savings_per_st_exact")?,
    )?;
    eq_i128(
        "fixed_rate_producer_savings_cents",
        fixed_cash.savings_per_st_cents.0,
        doc.req_i128("expected.fixed_rate_producer_savings_cents")?,
    )?;
    eq_rat(
        "evidenced_paid_hour_savings_per_load_exact",
        paid_cash.savings_per_load,
        doc.req_rat("expected.evidenced_paid_hour_savings_per_load_exact")?,
    )?;
    eq_rat(
        "evidenced_paid_hour_savings_per_st_exact",
        paid_cash.savings_per_st.amount,
        doc.req_rat("expected.evidenced_paid_hour_savings_per_st_exact")?,
    )?;
    eq_i128(
        "evidenced_paid_hour_savings_cents",
        paid_cash.savings_per_st_cents.0,
        doc.req_i128("expected.evidenced_paid_hour_savings_cents")?,
    )?;
    eq_str(
        "evidenced_paid_event_date",
        paid_cash.paid_event_date.as_deref().unwrap_or(""),
        doc.req_str("expected.evidenced_paid_event_date")?,
    )?;

    cv.insert(
        "gross_per_load_exact".into(),
        fixed.gross_per_load.to_canonical_string(),
    );
    cv.insert(
        "gross_per_st_exact".into(),
        fixed.gross_per_st.amount.to_canonical_string(),
    );
    cv.insert(
        "fixed_rate_producer_savings_per_st_exact".into(),
        fixed_cash.savings_per_st.amount.to_canonical_string(),
    );
    cv.insert(
        "evidenced_paid_hour_savings_per_st_exact".into(),
        paid_cash.savings_per_st.amount.to_canonical_string(),
    );
    cv.insert("evidenced_paid_event_date".into(), paid_date);
    Ok(DispCaseReport {
        gate_id: GATE_DISP_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        inputs_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
    })
}

fn eval_pilot_cash_fixture(
    doc: &ParsedToml,
    case_id: &str,
    step_id: &str,
    fixture_digest: WireDigest,
    inputs_digest: WireDigest,
) -> Result<DispCaseReport, DispRefusal> {
    let boundary = match doc.req_str("inputs.staging_boundary")? {
        "from_first_required_staging" => StagingBoundary::FromFirstRequiredStaging,
        "shifted_to_offsite_staging" => StagingBoundary::ShiftedToOffsiteStaging,
        other => {
            return Err(DispRefusal::proof_failed(format!(
                "unknown staging_boundary `{other}`"
            )));
        }
    };
    let res = pilot_cash(&PilotCashInputs {
        volume_st_per_yr: doc.req_rat("inputs.volume_st_per_yr")?,
        arranged_share: doc.req_rat("inputs.arranged_share")?,
        payload_st: doc.req_rat("inputs.payload_st")?,
        minutes_saved_per_load: doc.req_rat("inputs.minutes_saved_per_load")?,
        rate_usd_per_h: doc.req_rat("inputs.rate_usd_per_h")?,
        leakage_rate: doc.req_rat("inputs.leakage_rate")?,
        billed_revenue_usd: doc.req_rat("inputs.billed_revenue_usd")?,
        opex_usd_per_yr: doc.req_rat("inputs.opex_usd_per_yr")?,
        capex_usd: doc.req_rat("inputs.capex_usd")?,
        capture_fraction: doc.req_rat("inputs.capture_fraction")?,
        staging_boundary: boundary,
    })?;

    eq_rat(
        "arranged_st_exact",
        res.arranged_st,
        doc.req_rat("expected.arranged_st_exact")?,
    )?;
    eq_rat(
        "loads_per_yr_exact",
        res.loads_per_yr,
        doc.req_rat("expected.loads_per_yr_exact")?,
    )?;
    eq_bool(
        "mass_conserved",
        res.mass_conserved,
        doc.req_bool("expected.mass_conserved")?,
    )?;
    eq_rat(
        "effective_capture_exact",
        res.effective_capture,
        doc.req_rat("expected.effective_capture_exact")?,
    )?;
    eq_rat(
        "time_capture_usd_exact",
        res.time_capture_usd,
        doc.req_rat("expected.time_capture_usd_exact")?,
    )?;
    eq_rat(
        "leakage_recovery_usd_exact",
        res.leakage_recovery_usd,
        doc.req_rat("expected.leakage_recovery_usd_exact")?,
    )?;
    eq_rat(
        "recurring_gross_usd_exact",
        res.recurring_gross_usd,
        doc.req_rat("expected.recurring_gross_usd_exact")?,
    )?;
    eq_rat(
        "recurring_net_usd_exact",
        res.recurring_net_usd,
        doc.req_rat("expected.recurring_net_usd_exact")?,
    )?;
    eq_i128(
        "recurring_net_cents",
        res.recurring_net_cents.0,
        doc.req_i128("expected.recurring_net_cents")?,
    )?;

    let mut cv = BTreeMap::new();
    cv.insert(
        "loads_per_yr_exact".into(),
        res.loads_per_yr.to_canonical_string(),
    );
    cv.insert(
        "effective_capture_exact".into(),
        res.effective_capture.to_canonical_string(),
    );
    cv.insert(
        "time_capture_usd_exact".into(),
        res.time_capture_usd.to_canonical_string(),
    );
    cv.insert(
        "recurring_net_usd_exact".into(),
        res.recurring_net_usd.to_canonical_string(),
    );

    match &res.payback {
        PaybackDisposition::Finite {
            years_exact,
            years_1dp,
        } => {
            eq_str(
                "payback_status",
                "Finite",
                doc.req_str("expected.payback_status")?,
            )?;
            eq_rat(
                "payback_years_exact",
                *years_exact,
                doc.req_rat("expected.payback_years_exact")?,
            )?;
            eq_str(
                "payback_years_1dp",
                years_1dp,
                doc.req_str("expected.payback_years_1dp")?,
            )?;
            if doc.has_key("expected.breakeven_capture_exact") {
                let be = res
                    .breakeven_capture
                    .ok_or_else(|| DispRefusal::proof_failed("missing breakeven capture ratio"))?;
                eq_rat(
                    "breakeven_capture_exact",
                    be,
                    doc.req_rat("expected.breakeven_capture_exact")?,
                )?;
                cv.insert("breakeven_capture_exact".into(), be.to_canonical_string());
            }
            cv.insert("payback_status".into(), "Finite".into());
            cv.insert(
                "payback_years_exact".into(),
                years_exact.to_canonical_string(),
            );
        }
        PaybackDisposition::Failed { reason } => {
            eq_str(
                "payback_status",
                "Failed",
                doc.req_str("expected.payback_status")?,
            )?;
            eq_str(
                "payback_fail_reason",
                reason,
                doc.req_str("expected.payback_fail_reason")?,
            )?;
            if doc.has_key("expected.cohort_counted_from_first_required_staging") {
                eq_bool(
                    "cohort_counted_from_first_required_staging",
                    res.cohort_counted_from_first_required_staging,
                    doc.req_bool("expected.cohort_counted_from_first_required_staging")?,
                )?;
            }
            cv.insert("payback_status".into(), "Failed".into());
            cv.insert("payback_fail_reason".into(), reason.clone());
        }
    }

    Ok(DispCaseReport {
        gate_id: GATE_DISP_01_ID.to_string(),
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        synthetic: true,
        fixture_digest,
        inputs_digest,
        refusal_code: None,
        exit_code: 0,
        computed_values: cv,
    })
}

/// Load and evaluate one fixture file `<fixtures_dir>/<step_id>.toml`.
pub fn run_case(fixtures_dir: &Path, step_id: &str) -> Result<DispCaseReport, DispRefusal> {
    let path = fixtures_dir.join(format!("{step_id}.toml"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        DispRefusal::proof_failed(format!("failed to read fixture `{}`: {e}", path.display()))
    })?;
    evaluate_fixture_str(&raw)
}

/// Execute one named mutated control against an in-memory fixture map (`step_id -> raw toml`).
/// Used BOTH by `run_control` (filesystem) AND directly by `rerun_gate_disp_01_v1` (pinned offline).
pub fn run_control_from_map(
    fixtures: &BTreeMap<&str, &str>,
    control_id: &str,
) -> Result<DispControlReport, DispRefusal> {
    let load = |step: &str| -> Result<(ParsedToml, WireDigest, WireDigest), DispRefusal> {
        let raw = fixtures.get(step).copied().ok_or_else(|| {
            DispRefusal::proof_failed(format!(
                "missing fixture `{step}` for control `{control_id}`"
            ))
        })?;
        let f_dig = blake3_wire_digest(raw.as_bytes());
        let doc = ParsedToml::parse(raw)?;
        let (_, _, i_dig) = validate_fixture_header(&doc)?;
        Ok((doc, f_dig, i_dig))
    };

    let mut cv = BTreeMap::new();
    match control_id {
        "mut-ka-agg-12-25st-basis" => {
            let (base_doc, _, base_in) = load("ka-agg-12")?;
            let (mut_doc, mut_f, mut_in) = load("ka-agg-12-mut-25st")?;
            let base_c10 = haul_cycle_cost(
                base_doc.req_rat("inputs.d1_mi")?,
                base_doc.req_rat("inputs.speed_mph")?,
                base_doc.req_rat("inputs.fixed_hours")?,
                base_doc.req_rat("inputs.rate_usd_per_h")?,
                base_doc.req_rat("inputs.payload_st")?,
            )?;
            let mut_c10 = haul_cycle_cost(
                mut_doc.req_rat("inputs.d1_mi")?,
                mut_doc.req_rat("inputs.speed_mph")?,
                mut_doc.req_rat("inputs.fixed_hours")?,
                mut_doc.req_rat("inputs.rate_usd_per_h")?,
                mut_doc.req_rat("inputs.payload_st")?,
            )?;
            let mut_c20 = haul_cycle_cost(
                mut_doc.req_rat("inputs.d2_mi")?,
                mut_doc.req_rat("inputs.speed_mph")?,
                mut_doc.req_rat("inputs.fixed_hours")?,
                mut_doc.req_rat("inputs.rate_usd_per_h")?,
                mut_doc.req_rat("inputs.payload_st")?,
            )?;
            let mut_c40 = haul_cycle_cost(
                mut_doc.req_rat("inputs.d3_mi")?,
                mut_doc.req_rat("inputs.speed_mph")?,
                mut_doc.req_rat("inputs.fixed_hours")?,
                mut_doc.req_rat("inputs.rate_usd_per_h")?,
                mut_doc.req_rat("inputs.payload_st")?,
            )?;
            let rejected =
                mut_in != base_in && mut_c10.cost_per_st.amount != base_c10.cost_per_st.amount;
            let (obs_ref, exit) = if rejected {
                (Some(FQUARRY_REF_439.to_string()), FQUARRY_REF_439_EXIT)
            } else {
                (None, 0)
            };
            cv.insert(
                "mut_25st_d10_exact".into(),
                mut_c10.cost_per_st.amount.to_canonical_string(),
            );
            cv.insert(
                "mut_25st_d20_exact".into(),
                mut_c20.cost_per_st.amount.to_canonical_string(),
            );
            cv.insert(
                "mut_25st_d40_exact".into(),
                mut_c40.cost_per_st.amount.to_canonical_string(),
            );
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-12".into(),
                synthetic: true,
                fixture_digest: mut_f,
                inputs_digest: mut_in,
                expected_refusal_code: Some(FQUARRY_REF_439.into()),
                observed_refusal_code: obs_ref,
                exit_code: exit,
                passed_as_expected: rejected,
                computed_values: cv,
            })
        }
        "mut-ka-agg-13-fixed-rate-capture" => {
            let (doc, f_dig, i_dig) = load("ka-agg-13")?;
            let res = wait_cost(
                doc.req_rat("inputs.minutes_removed")?,
                doc.req_rat("inputs.rate_usd_per_h")?,
                doc.req_rat("inputs.payload_st")?,
                &HaulCashContract::FixedRateUnchanged,
            )?;
            let cash = res.producer_cash?;
            let ok = cash.savings_per_load.is_zero()
                && cash.savings_per_st.amount.is_zero()
                && cash.savings_per_st_cents.0 == 0
                && res.gross_per_st.amount == ExactRatio::new(4, 5)?;
            cv.insert(
                "gross_per_st_exact".into(),
                res.gross_per_st.amount.to_canonical_string(),
            );
            cv.insert(
                "producer_savings_exact".into(),
                cash.savings_per_st.amount.to_canonical_string(),
            );
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-13".into(),
                synthetic: true,
                fixture_digest: f_dig,
                inputs_digest: i_dig,
                expected_refusal_code: None,
                observed_refusal_code: None,
                exit_code: 0,
                passed_as_expected: ok,
                computed_values: cv,
            })
        }
        "mut-ka-agg-13-missing-payer" => {
            let (doc, f_dig, i_dig) = load("ka-agg-13-mut-missing-payer")?;
            let contract = match doc.req_str("mutation.cash_contract")? {
                "missing_haul_term_or_payer" => HaulCashContract::MissingHaulTermOrPayer,
                _ => HaulCashContract::FixedRateUnchanged,
            };
            let res = wait_cost(
                doc.req_rat("inputs.minutes_removed")?,
                doc.req_rat("inputs.rate_usd_per_h")?,
                doc.req_rat("inputs.payload_st")?,
                &contract,
            )?;
            let (obs_ref, exit, ok) = match res.producer_cash {
                Err(err) => {
                    let good = err.code == FQUARRY_REF_433
                        && err.exit_code == FQUARRY_REF_433_EXIT
                        && res.gross_per_st.amount == ExactRatio::new(4, 5)?;
                    (Some(err.code), err.exit_code, good)
                }
                Ok(_) => (None, 0, false),
            };
            cv.insert(
                "physical_gross_per_st_exact".into(),
                res.gross_per_st.amount.to_canonical_string(),
            );
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-13".into(),
                synthetic: true,
                fixture_digest: f_dig,
                inputs_digest: i_dig,
                expected_refusal_code: Some(FQUARRY_REF_433.into()),
                observed_refusal_code: obs_ref,
                exit_code: exit,
                passed_as_expected: ok,
                computed_values: cv,
            })
        }
        "mut-ka-agg-10-zero-capture" => {
            let (doc, f_dig, i_dig) = load("ka-agg-10-mut-zero-capture")?;
            let res = pilot_cash(&PilotCashInputs {
                volume_st_per_yr: doc.req_rat("inputs.volume_st_per_yr")?,
                arranged_share: doc.req_rat("inputs.arranged_share")?,
                payload_st: doc.req_rat("inputs.payload_st")?,
                minutes_saved_per_load: doc.req_rat("inputs.minutes_saved_per_load")?,
                rate_usd_per_h: doc.req_rat("inputs.rate_usd_per_h")?,
                leakage_rate: doc.req_rat("inputs.leakage_rate")?,
                billed_revenue_usd: doc.req_rat("inputs.billed_revenue_usd")?,
                opex_usd_per_yr: doc.req_rat("inputs.opex_usd_per_yr")?,
                capex_usd: doc.req_rat("inputs.capex_usd")?,
                capture_fraction: doc.req_rat("inputs.capture_fraction")?,
                staging_boundary: StagingBoundary::FromFirstRequiredStaging,
            })?;
            let ok = res.recurring_net_usd == ExactRatio::from_int(-400_000)
                && matches!(res.payback, PaybackDisposition::Failed { .. });
            cv.insert(
                "recurring_net_usd_exact".into(),
                res.recurring_net_usd.to_canonical_string(),
            );
            cv.insert(
                "payback_failed".into(),
                matches!(res.payback, PaybackDisposition::Failed { .. }).to_string(),
            );
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-10".into(),
                synthetic: true,
                fixture_digest: f_dig,
                inputs_digest: i_dig,
                expected_refusal_code: None,
                observed_refusal_code: None,
                exit_code: 0,
                passed_as_expected: ok,
                computed_values: cv,
            })
        }
        "mut-ka-agg-10-offsite-staging" => {
            let (doc, f_dig, i_dig) = load("ka-agg-10-mut-offsite-staging")?;
            let boundary = match doc.req_str("inputs.staging_boundary")? {
                "shifted_to_offsite_staging" => StagingBoundary::ShiftedToOffsiteStaging,
                _ => StagingBoundary::FromFirstRequiredStaging,
            };
            let res = pilot_cash(&PilotCashInputs {
                volume_st_per_yr: doc.req_rat("inputs.volume_st_per_yr")?,
                arranged_share: doc.req_rat("inputs.arranged_share")?,
                payload_st: doc.req_rat("inputs.payload_st")?,
                minutes_saved_per_load: doc.req_rat("inputs.minutes_saved_per_load")?,
                rate_usd_per_h: doc.req_rat("inputs.rate_usd_per_h")?,
                leakage_rate: doc.req_rat("inputs.leakage_rate")?,
                billed_revenue_usd: doc.req_rat("inputs.billed_revenue_usd")?,
                opex_usd_per_yr: doc.req_rat("inputs.opex_usd_per_yr")?,
                capex_usd: doc.req_rat("inputs.capex_usd")?,
                capture_fraction: doc.req_rat("inputs.capture_fraction")?,
                staging_boundary: boundary,
            })?;
            let ok = res.effective_capture.is_zero()
                && res.recurring_net_usd == ExactRatio::from_int(-400_000)
                && matches!(res.payback, PaybackDisposition::Failed { .. })
                && res.cohort_counted_from_first_required_staging;
            cv.insert(
                "effective_capture_exact".into(),
                res.effective_capture.to_canonical_string(),
            );
            cv.insert(
                "recurring_net_usd_exact".into(),
                res.recurring_net_usd.to_canonical_string(),
            );
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-10".into(),
                synthetic: true,
                fixture_digest: f_dig,
                inputs_digest: i_dig,
                expected_refusal_code: None,
                observed_refusal_code: None,
                exit_code: 0,
                passed_as_expected: ok,
                computed_values: cv,
            })
        }
        "mut-ka-agg-13-input-digest-swap" => {
            let (base_doc, _, base_in) = load("ka-agg-13")?;
            let (swap_doc, swap_f, swap_in) = load("ka-agg-13-mut-input-swap")?;
            let base_res = wait_cost(
                base_doc.req_rat("inputs.minutes_removed")?,
                base_doc.req_rat("inputs.rate_usd_per_h")?,
                base_doc.req_rat("inputs.payload_st")?,
                &HaulCashContract::FixedRateUnchanged,
            )?;
            let swap_res = wait_cost(
                swap_doc.req_rat("inputs.minutes_removed")?,
                swap_doc.req_rat("inputs.rate_usd_per_h")?,
                swap_doc.req_rat("inputs.payload_st")?,
                &HaulCashContract::FixedRateUnchanged,
            )?;
            let same_dollars = swap_res.gross_per_load == base_res.gross_per_load
                && swap_res.gross_per_st.amount == base_res.gross_per_st.amount;
            let digest_mismatch = swap_in != base_in;
            let ok = same_dollars && digest_mismatch;
            let (obs_ref, exit) = if ok {
                (Some(FQUARRY_REF_439.to_string()), FQUARRY_REF_439_EXIT)
            } else {
                (None, 0)
            };
            cv.insert("same_printed_dollars".into(), same_dollars.to_string());
            cv.insert("inputs_digest_differs".into(), digest_mismatch.to_string());
            cv.insert("swap_inputs_digest".into(), swap_in.as_str().to_string());
            Ok(DispControlReport {
                gate_id: GATE_DISP_01_ID.into(),
                control_id: control_id.into(),
                case_id: "KA-AGG-13".into(),
                synthetic: true,
                fixture_digest: swap_f,
                inputs_digest: swap_in,
                expected_refusal_code: Some(FQUARRY_REF_439.into()),
                observed_refusal_code: obs_ref,
                exit_code: exit,
                passed_as_expected: ok,
                computed_values: cv,
            })
        }
        other => Err(DispRefusal::proof_failed(format!(
            "unknown GATE-DISP-01 control `{other}`"
        ))),
    }
}

/// Load all 8 fixtures from `fixtures_dir` and execute one named control.
pub fn run_control(
    fixtures_dir: &Path,
    control_id: &str,
) -> Result<DispControlReport, DispRefusal> {
    let mut owned = BTreeMap::new();
    for step_id in GATE_DISP_01_FIXTURE_IDS {
        let p = fixtures_dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&p).map_err(|e| {
            DispRefusal::proof_failed(format!("failed to read `{}`: {e}", p.display()))
        })?;
        owned.insert(step_id, raw);
    }
    let refs: BTreeMap<&str, &str> = owned.iter().map(|(&k, v)| (k, v.as_str())).collect();
    run_control_from_map(&refs, control_id)
}

// ============================================================================
// BD-013 Stage Registration & Registered Entry Point (`BuiltinGateDisp01V1`)
// ============================================================================

/// Pinned offline inputs for `RegisteredEntryPoint::BuiltinGateDisp01V1` (all 8 fixtures + DR1/DR2 cuts).
pub fn gate_disp_01_pinned_inputs() -> Vec<PinnedInput> {
    let mut inputs: Vec<PinnedInput> = PINNED_GATE_DISP_01_FIXTURES
        .iter()
        .map(|(step_id, raw)| PinnedInput {
            name: (*step_id).to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect();
    inputs.push(PinnedInput {
        name: DR1_SOURCE_CUT_NAME.to_string(),
        digest: WireDigest::parse_hex(DR1_SOURCE_CUT_DIGEST).expect("valid DR1 hex"),
        provenance: FixtureProvenance::ProtocolControl,
    });
    inputs.push(PinnedInput {
        name: DR2_SOURCE_CUT_NAME.to_string(),
        digest: WireDigest::parse_hex(DR2_SOURCE_CUT_DIGEST).expect("valid DR2 hex"),
        provenance: FixtureProvenance::ProtocolControl,
    });
    inputs
}

/// Digest of the registered control roster names (used in `OperatingCharacteristic::Deterministic`).
pub fn gate_disp_01_control_roster_digest() -> WireDigest {
    let payload = to_jcs_bytes(&GATE_DISP_01_CONTROLS, VERIFY_BUDGET)
        .expect("control roster serializes cleanly");
    blake3_wire_digest(&payload)
}

/// Execute every base fixture AND every registered mutated control over `fixture_map`, emitting
/// one canonical JCS `OutputDigest` per base case AND one per executed control. Fails immediately
/// if ANY fixture comparison fails or ANY control reports `passed_as_expected == false`.
pub fn evaluate_gate_disp_01_outputs_from_map(
    fixture_map: &BTreeMap<&str, &str>,
) -> Result<Vec<OutputDigest>, DispRefusal> {
    let mut outputs =
        Vec::with_capacity(GATE_DISP_01_FIXTURE_IDS.len() + GATE_DISP_01_CONTROLS.len());

    // 1. Execute every fixture (3 base cases + 5 mutation fixtures)
    for step_id in GATE_DISP_01_FIXTURE_IDS {
        let raw = fixture_map.get(step_id).copied().ok_or_else(|| {
            DispRefusal::proof_failed(format!("missing fixture `{step_id}` in rerun map"))
        })?;
        let report = evaluate_fixture_str(raw)?;
        if report.step_id != step_id {
            return Err(DispRefusal::proof_failed(format!(
                "fixture step_id `{}` != expected `{step_id}`",
                report.step_id
            )));
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET)
            .map_err(|e| DispRefusal::proof_failed(format!("jcs encode `{step_id}`: {e}")))?;
        outputs.push(OutputDigest {
            name: step_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }

    // 2. Execute EVERY registered mutated control and fail rerun if any control regresses!
    for ctrl_id in GATE_DISP_01_CONTROLS {
        let report = run_control_from_map(fixture_map, ctrl_id)?;
        if !report.passed_as_expected {
            return Err(DispRefusal::proof_failed(format!(
                "control `{ctrl_id}` regressed (expected={:?}, observed={:?}, exit={})",
                report.expected_refusal_code, report.observed_refusal_code, report.exit_code
            )));
        }
        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET)
            .map_err(|e| DispRefusal::proof_failed(format!("jcs encode `{ctrl_id}`: {e}")))?;
        outputs.push(OutputDigest {
            name: ctrl_id.to_string(),
            digest: blake3_wire_digest(&jcs),
        });
    }

    Ok(outputs)
}

/// Compute all expected output digests over the pinned offline GATE-DISP-01 fixtures & controls.
pub fn gate_disp_01_expected_outputs() -> Result<Vec<OutputDigest>, DispRefusal> {
    let map: BTreeMap<&str, &str> = PINNED_GATE_DISP_01_FIXTURES.iter().copied().collect();
    evaluate_gate_disp_01_outputs_from_map(&map)
}

/// Registered offline verifier entry point for `RegisteredEntryPoint::BuiltinGateDisp01V1`
/// (BD-013 / BD-021.10).
///
/// Re-checks every pinned fixture and DR1/DR2 source-cut digest, evaluates all 8 fixtures, and
/// executes all 6 registered mutated controls from first principles, failing if any control
/// regresses.
pub fn rerun_gate_disp_01_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    if argv.len() != 2 || argv[0] != "--cut" || argv[1] != GATE_DISP_01_CUT {
        return Err(VerifyFailure::DisallowedArgument {
            arg: argv.join(" "),
        });
    }
    let expected_inputs = gate_disp_01_pinned_inputs();
    if inputs.len() != expected_inputs.len() {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "GATE-DISP-01 expects {} pinned inputs (8 fixtures + DR1/DR2 cuts), found {}",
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
                detail: format!("GATE-DISP-01 input `{}` must be ProtocolControl", inp.name),
            });
        }
        let Some(exp_digest) = expected_map.get(inp.name.as_str()) else {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("unregistered GATE-DISP-01 input `{}`", inp.name),
            });
        };
        if &&inp.digest != exp_digest {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: inp.name.clone(),
                detail: format!(
                    "pinned input digest mismatch for `{}`: bundle {} != verifier {}",
                    inp.name, inp.digest, exp_digest
                ),
            });
        }
    }
    gate_disp_01_expected_outputs().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })
}
