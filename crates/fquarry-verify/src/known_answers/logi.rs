//! GATE-LOGI-01 M0 known-answer battery (`KA-AGG-06`, `KA-AGG-08`, `KA-AGG-38` and their
//! mutations and basis/input-identity controls).
//!
//! Std-only, `#![forbid(unsafe_code)]`, zero-float verifier module (WP-10 / BD-021.12 / `fq-87d`,
//! plan §22.8 lines 6274–6290, §22.5 `INV-LOGI-3`, §32.9 `PX-AGG-18`, `ADJ-X2-3`, `ADJ-P-5`).
//! Keeps `fquarry-verify`'s TCB boundary free of `fquarry-core` and external TOML parsers
//! (`G-SCOPE-1`, ADR-VERIFY-06).
//!
//! Covers M0 only (`fquarry-market::logistics` is M1 and `fquarry-logistics` / `FA-2` replay is M2,
//! `BD-045.02`). Types here are verifier-local mirrors for fixture arithmetic and basis checks.

use std::cmp::Ordering;
use std::collections::BTreeMap;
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

/// Canonical gate identifier for M0 logistics known answers (§22.8, §45.3).
pub const GATE_LOGI_01_ID: &str = "GATE-LOGI-01";
/// Canonical step-roster identifier for `GATE-LOGI-01`.
pub const GATE_LOGI_01_ROSTER_ID: &str = "gate-logi-01-m0-v1";
/// Canonical M0 evidence cut for `GATE-LOGI-01`.
pub const GATE_LOGI_01_CUT: &str = "m0-gate-logi-01-cut-001";
/// Fixture schema version string.
pub const LOGI_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_logi_01.fixture.v1";

/// Concrete DR1 source cut path and pinned BLAKE3-256 digest (`fq-87d`, lines 156, 337, 340).
pub const DR1_SOURCE_CUT_NAME: &str = "dr1-source-cut";
pub const DR1_SOURCE_CUT_PATH: &str = "deep-research-results-chatgpt.md";
pub const DR1_SOURCE_CUT_DIGEST: &str =
    "e771645fec89df81ccd8910fa5393069fb5dc75bf6119545d4b0d31f7d41f3e8";

/// Exact international pound conversion: 1 short ton = 0.90718474 metric tonnes = 45,359,237 / 50,000,000.
pub const METRIC_TONNES_PER_SHORT_TON_NUM: i128 = 45_359_237;
pub const METRIC_TONNES_PER_SHORT_TON_DEN: u128 = 50_000_000;

/// Registered refusal codes used by GATE-LOGI-01 M0 (`registries/refusal_docs.toml`).
pub const FQUARRY_REF_102: &str = "FQUARRY-REF-102";
pub const FQUARRY_REF_102_EXIT: u8 = 3;
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;

/// Registered positive and mutation case roster in required order (`fq-87d`).
pub const GATE_LOGI_01_STEP_IDS: [&str; 7] = [
    "ka-agg-06",
    "ka-agg-06-tie",
    "ka-agg-06-caps",
    "ka-agg-08",
    "ka-agg-08-transfer-mutation",
    "ka-agg-38",
    "ka-agg-38-throughput-period",
];

/// Registered case IDs corresponding to `GATE_LOGI_01_STEP_IDS`.
pub const GATE_LOGI_01_CASE_IDS: [&str; 7] = [
    "KA-AGG-06",
    "KA-AGG-06-TIE",
    "KA-AGG-06-CAPS",
    "KA-AGG-08",
    "KA-AGG-08-TRANSFER-MUTATION",
    "KA-AGG-38",
    "KA-AGG-38-THROUGHPUT-PERIOD",
];

/// Registered basis, ratio, and input-identity negative controls in canonical order (`fq-87d`).
pub const GATE_LOGI_01_MUTATED_CONTROLS: [&str; 6] = [
    "basis-metric-tonne-unconverted",
    "basis-wet-unconverted",
    "basis-fob-vs-delivered",
    "basis-annual-vs-monthly",
    "ratio-invalid-or-overflow",
    "mutation-b5-input-swap",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateLogi01V1`.
pub const PINNED_GATE_LOGI_01_FIXTURES: [(&str, &str); 7] = [
    (
        "ka-agg-06",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-06.toml"),
    ),
    (
        "ka-agg-06-tie",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-06-tie.toml"),
    ),
    (
        "ka-agg-06-caps",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-06-caps.toml"),
    ),
    (
        "ka-agg-08",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-08.toml"),
    ),
    (
        "ka-agg-08-transfer-mutation",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-08-transfer-mutation.toml"),
    ),
    (
        "ka-agg-38",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-38.toml"),
    ),
    (
        "ka-agg-38-throughput-period",
        include_str!("../../fixtures/known_answers/gate-logi-01/ka-agg-38-throughput-period.toml"),
    ),
];

/// Typed battery refusal carrying its registered refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogiRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl LogiRefusal {
    pub fn basis_mismatch(detail: impl Into<String>) -> Self {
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

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_439.to_string(),
            exit_code: FQUARRY_REF_439_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for LogiRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for LogiRefusal {}

// ============================================================================
// 1. Exact rational arithmetic (i128/u128 ExactRatio, zero floating point)
// ============================================================================

/// Canonical verifier-side exact ratio (`den > 0`, `gcd(|num|, den) == 1`, zero is `0/1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExactRatio {
    num: i128,
    den: u128,
}

impl ExactRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, LogiRefusal> {
        if den == 0 {
            return Err(LogiRefusal::money_or_ratio(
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

    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    pub const fn is_negative(self) -> bool {
        self.num < 0
    }

    /// Strict canonical `"num/den"` parser (§12.4), refusing zero denominator,
    /// non-reduced ratios, leading zeros, or overflow with `FQUARRY-REF-104` (exit 3).
    pub fn parse_canonical(raw: &str) -> Result<Self, LogiRefusal> {
        let Some((num_s, den_s)) = raw.split_once('/') else {
            return Err(LogiRefusal::money_or_ratio(format!(
                "invalid ExactRatio `{raw}`; expected canonical `num/den`"
            )));
        };
        if den_s.contains('/') {
            return Err(LogiRefusal::money_or_ratio(format!(
                "invalid ExactRatio `{raw}`; multiple `/` separators"
            )));
        }
        validate_canonical_i128_str(num_s)?;
        validate_canonical_u128_str(den_s)?;
        let num = num_s.parse::<i128>().map_err(|_| {
            LogiRefusal::money_or_ratio(format!("ExactRatio numerator overflow in `{raw}`"))
        })?;
        let den = den_s.parse::<u128>().map_err(|_| {
            LogiRefusal::money_or_ratio(format!("ExactRatio denominator overflow in `{raw}`"))
        })?;
        if den == 0 {
            return Err(LogiRefusal::money_or_ratio(format!(
                "zero denominator in ExactRatio `{raw}`"
            )));
        }
        if num == 0 && den != 1 {
            return Err(LogiRefusal::money_or_ratio(format!(
                "non-canonical zero ExactRatio `{raw}`; expected `0/1`"
            )));
        }
        if num != 0 && gcd_u128(num.unsigned_abs(), den) != 1 {
            return Err(LogiRefusal::money_or_ratio(format!(
                "non-reduced ExactRatio `{raw}`"
            )));
        }
        Ok(Self { num, den })
    }

    pub fn to_canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    pub fn checked_neg(self) -> Result<Self, LogiRefusal> {
        let neg = self
            .num
            .checked_neg()
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow negating ExactRatio"))?;
        Self::new(neg, self.den)
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, LogiRefusal> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, LogiRefusal> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, LogiRefusal> {
        let common = gcd_u128(self.den, rhs.den);
        let left_scale = rhs.den / common;
        let right_scale = self.den / common;
        let left = self
            .num
            .unsigned_abs()
            .checked_mul(left_scale)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let right = rhs
            .num
            .unsigned_abs()
            .checked_mul(right_scale)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow adding ExactRatio"))?;
        let left_neg = self.num < 0;
        let right_neg = (rhs.num < 0) ^ subtract;
        let (mag, neg) = if left_neg == right_neg {
            (
                left.checked_add(right)
                    .ok_or_else(|| LogiRefusal::money_or_ratio("overflow summing ExactRatio"))?,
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
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow forming ExactRatio den"))?;
        let num = signed_magnitude(mag / reduce, neg)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, LogiRefusal> {
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, rhs.den);
        let g2 = gcd_u128(right, self.den);
        let mag = (left / g1)
            .checked_mul(right / g2)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow multiplying ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow multiplying ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, LogiRefusal> {
        if rhs.num == 0 {
            return Err(LogiRefusal::money_or_ratio(
                "division by zero in ExactRatio",
            ));
        }
        let left = self.num.unsigned_abs();
        let right = rhs.num.unsigned_abs();
        let g1 = gcd_u128(left, right);
        let g2 = gcd_u128(rhs.den, self.den);
        let mag = (left / g1)
            .checked_mul(rhs.den / g2)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow dividing ExactRatio"))?;
        let den = (self.den / g2)
            .checked_mul(right / g1)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow dividing ExactRatio den"))?;
        let neg = (self.num < 0) ^ (rhs.num < 0);
        let num = signed_magnitude(mag, neg)?;
        Self::new(num, den)
    }

    /// Round exact USD major-unit rational to integer cents ONCE under half-even (ADR-CORE-02).
    pub fn round_half_even_cents(self) -> Result<i128, LogiRefusal> {
        let scaled = self.checked_mul(Self::from_int(100))?;
        let mag = scaled.num.unsigned_abs();
        let whole = mag / scaled.den;
        let rem = mag % scaled.den;
        let cmp_half = rem.cmp(&(scaled.den - rem));
        let inc = cmp_half == Ordering::Greater || (cmp_half == Ordering::Equal && whole % 2 == 1);
        let rounded = whole
            .checked_add(u128::from(inc))
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow rounding ExactRatio to cents"))?;
        signed_magnitude(rounded, scaled.num < 0)
    }

    /// Format exact USD major-unit rational rounded once half-even to two decimal places (e.g. `30.40`).
    pub fn format_usd_2dp(self) -> Result<String, LogiRefusal> {
        let cents = self.round_half_even_cents()?;
        Ok(format_cents_plain(cents))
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

pub fn format_cents_plain(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let mag = cents.unsigned_abs();
    format!("{sign}{}.{:02}", mag / 100, mag % 100)
}

pub fn format_cents_signed_currency_with_commas(cents: i128, suffix: &str) -> String {
    let sign = match cents.cmp(&0) {
        Ordering::Less => "-",
        Ordering::Greater => "+",
        Ordering::Equal => "",
    };
    let mag = cents.unsigned_abs();
    let dollars = mag / 100;
    let rem = mag % 100;
    let d_str = dollars.to_string();
    let mut with_commas = String::with_capacity(d_str.len() + d_str.len() / 3);
    for (idx, ch) in d_str.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let formatted_dollars: String = with_commas.chars().rev().collect();
    format!("{sign}${formatted_dollars}.{rem:02}{suffix}")
}

fn validate_canonical_i128_str(s: &str) -> Result<(), LogiRefusal> {
    if s.is_empty() {
        return Err(LogiRefusal::money_or_ratio("empty numerator in ExactRatio"));
    }
    if s == "-0" {
        return Err(LogiRefusal::money_or_ratio(
            "negative zero `-0` rejected in canonical ExactRatio",
        ));
    }
    let digits = s.strip_prefix('-').unwrap_or(s);
    validate_canonical_u128_str(digits)
}

fn validate_canonical_u128_str(s: &str) -> Result<(), LogiRefusal> {
    if s.is_empty() {
        return Err(LogiRefusal::money_or_ratio(
            "empty integer component in ExactRatio",
        ));
    }
    if s == "0" {
        return Ok(());
    }
    let bytes = s.as_bytes();
    if bytes[0] == b'0' || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(LogiRefusal::money_or_ratio(format!(
            "non-canonical decimal integer `{s}` in ExactRatio"
        )));
    }
    Ok(())
}

fn signed_magnitude(mag: u128, negative: bool) -> Result<i128, LogiRefusal> {
    if negative && mag == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let v = i128::try_from(mag)
        .map_err(|_| LogiRefusal::money_or_ratio("magnitude exceeds i128 range"))?;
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

// ============================================================================
// 2. Verifier-local logistics basis & domain mirrors (§9.4, §22.8)
// ============================================================================

/// Mass ton unit axis (ADR-CORE-01; never converts implicitly).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TonUnit {
    Short,
    Metric,
}

impl TonUnit {
    pub fn from_str_strict(s: &str) -> Result<Self, LogiRefusal> {
        match s.trim() {
            "Short" => Ok(Self::Short),
            "Metric" => Ok(Self::Metric),
            other => Err(LogiRefusal::basis_mismatch(format!(
                "unregistered ton_unit `{other}`; expected `Short` or `Metric`"
            ))),
        }
    }
}

/// Moisture/custody state axis (ADR-CORE-01; never converts implicitly).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MassState {
    PayableCommercialDry,
    AsWeighedWet,
    OvenDry,
}

impl MassState {
    pub fn from_str_strict(s: &str) -> Result<Self, LogiRefusal> {
        match s.trim() {
            "PayableCommercialDry" => Ok(Self::PayableCommercialDry),
            "AsWeighedWet" => Ok(Self::AsWeighedWet),
            "OvenDry" => Ok(Self::OvenDry),
            other => Err(LogiRefusal::basis_mismatch(format!(
                "unregistered mass_state `{other}`"
            ))),
        }
    }
}

/// Freight axis (delivered vs FOB plant; comparing delivered against FOB without freight leg refuses).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FreightBasis {
    Delivered,
    FobPlant,
}

impl FreightBasis {
    pub fn from_str_strict(s: &str) -> Result<Self, LogiRefusal> {
        match s.trim() {
            "Delivered" => Ok(Self::Delivered),
            "FobPlant" => Ok(Self::FobPlant),
            other => Err(LogiRefusal::basis_mismatch(format!(
                "unregistered freight_basis `{other}`; expected `Delivered` or `FobPlant`"
            ))),
        }
    }
}

/// Time-denominator period axis for fixed cost and throughput (KA-AGG-38).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PeriodBasis {
    Annual,
    Monthly,
}

impl PeriodBasis {
    pub fn from_str_strict(s: &str) -> Result<Self, LogiRefusal> {
        match s.trim() {
            "Annual" => Ok(Self::Annual),
            "Monthly" => Ok(Self::Monthly),
            other => Err(LogiRefusal::basis_mismatch(format!(
                "unregistered period_basis `{other}`; expected `Annual` or `Monthly`"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Annual => "Annual",
            Self::Monthly => "Monthly",
        }
    }

    pub const fn cash_suffix(self) -> &'static str {
        match self {
            Self::Annual => "/yr",
            Self::Monthly => "/month",
        }
    }
}

/// Presentation-only flag for KA-AGG-08 (`PX-AGG-18` invariance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresentationMode {
    Gross,
    Net,
}

/// Exact monetary rate per unit mass carrying explicit physical and freight axes (`§9.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitRate {
    pub amount_usd: ExactRatio,
    pub ton_unit: TonUnit,
    pub mass_state: MassState,
    pub freight_basis: FreightBasis,
}

impl UnitRate {
    pub const fn payable_short_delivered(amount_usd: ExactRatio) -> Self {
        Self {
            amount_usd,
            ton_unit: TonUnit::Short,
            mass_state: MassState::PayableCommercialDry,
            freight_basis: FreightBasis::Delivered,
        }
    }

    /// Require explicit payable short-ton delivered basis (`FQUARRY-REF-102`, exit 3 on mismatch).
    pub fn require_payable_short_delivered(&self, label: &str) -> Result<(), LogiRefusal> {
        if self.ton_unit != TonUnit::Short {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{label} uses {:?} ton unit without registered conversion to Short ton (0.90718474 t/st)",
                self.ton_unit
            )));
        }
        if self.mass_state != MassState::PayableCommercialDry {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{label} uses {:?} mass state without registered conversion to PayableCommercialDry",
                self.mass_state
            )));
        }
        if self.freight_basis != FreightBasis::Delivered {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{label} uses {:?} freight basis; comparing FOB against Delivered without freight leg is refused",
                self.freight_basis
            )));
        }
        Ok(())
    }

    /// Require two `UnitRate`s to share identical unit, moisture state, and freight basis.
    pub fn require_same_basis(&self, other: &Self, context: &str) -> Result<(), LogiRefusal> {
        if self.ton_unit != other.ton_unit {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{context}: ton unit mismatch ({:?} vs {:?}) without registered conversion",
                self.ton_unit, other.ton_unit
            )));
        }
        if self.mass_state != other.mass_state {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{context}: mass state mismatch ({:?} vs {:?}) without registered conversion",
                self.mass_state, other.mass_state
            )));
        }
        if self.freight_basis != other.freight_basis {
            return Err(LogiRefusal::basis_mismatch(format!(
                "{context}: freight basis mismatch ({:?} vs {:?}) without freight leg",
                self.freight_basis, other.freight_basis
            )));
        }
        Ok(())
    }
}

/// Named landed-cost component for `landed_cost` (KA-AGG-06).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CostComponent {
    pub name: String,
    pub rate: UnitRate,
}

/// Named supply source with exact delivered price and optional integer short-ton cap (KA-AGG-06).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplySource {
    pub name: String,
    pub price: UnitRate,
    pub cap_st: Option<u64>,
}

/// Output of `cheapest_feasible_allocation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocationResult {
    pub assigned: Vec<(String, u64)>,
    pub total_tons: u64,
    pub total_cost_usd: ExactRatio,
    pub total_cost_cents: i128,
    pub derivation: String,
}

/// Output of `affiliate_gain` (KA-AGG-08, `INV-LOGI-3`, `PX-AGG-18`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AffiliateGainResult {
    pub transfer_price: UnitRate,
    pub quarry_margin: ExactRatio,
    pub affiliate_saving: ExactRatio,
    pub internal_saving: ExactRatio,
    pub external_contribution: ExactRatio,
    pub consolidated_gain: ExactRatio,
    pub intercompany_external_cash: ExactRatio,
    pub presentation: PresentationMode,
    pub derivation: String,
}

/// Output of `break_even_volume` (KA-AGG-38).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakEvenResult {
    pub fixed_cost_usd: ExactRatio,
    pub margin_usd_per_st: ExactRatio,
    pub period: PeriodBasis,
    pub break_even_volume_st: ExactRatio,
    pub derivation: String,
}

/// Output of `period_cash` (KA-AGG-38 throughput & period mutation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodCashResult {
    pub volume_st: u64,
    pub period: PeriodBasis,
    pub net_cash_usd: ExactRatio,
    pub net_cash_cents: i128,
    pub signed_display: String,
    pub derivation: String,
}

// ============================================================================
// 3. Exact reference functions (`fq-87d` Ownership & Outline item 3)
// ============================================================================

/// Sum explicit payable-short-ton landed-cost components into an exact `UnitRate` + derivation.
///
/// Refuses `FQUARRY-REF-102` (exit 3) if any component has a metric-tonne, wet, or FOB basis
/// without its registered conversion, and `FQUARRY-REF-104` (exit 3) on empty input or overflow.
pub fn landed_cost(components: &[CostComponent]) -> Result<(UnitRate, String), LogiRefusal> {
    if components.is_empty() {
        return Err(LogiRefusal::money_or_ratio(
            "landed_cost requires at least one component",
        ));
    }
    let mut sum = ExactRatio::from_int(0);
    let mut parts = Vec::with_capacity(components.len());
    for comp in components {
        comp.rate.require_payable_short_delivered(&comp.name)?;
        sum = sum.checked_add(comp.rate.amount_usd)?;
        parts.push(format!("{}={}", comp.name, comp.rate.amount_usd));
    }
    let rate = UnitRate::payable_short_delivered(sum);
    let disp = sum.format_usd_2dp()?;
    let derivation = format!(
        "landed_cost({}) = {sum} (${disp}/payable st)",
        parts.join(" + ")
    );
    Ok((rate, derivation))
}

/// Compare two rates on identical unit, moisture, and freight axes (`a - b`), refusing mismatch
/// with `FQUARRY-REF-102` (exit 3).
pub fn compare_landed_rates(a: &UnitRate, b: &UnitRate) -> Result<ExactRatio, LogiRefusal> {
    a.require_same_basis(b, "compare_landed_rates")?;
    a.amount_usd.checked_sub(b.amount_usd)
}

/// Explicit registered short-ton <-> metric-tonne rescaling using exact factor `45,359,237 / 50,000,000`
/// (`0.90718474`). Leaves exact `$/load = qty * rate` strictly invariant; never invoked implicitly.
pub fn convert_rate_and_qty_short_metric(
    qty: ExactRatio,
    rate: &UnitRate,
    target_unit: TonUnit,
) -> Result<(ExactRatio, UnitRate), LogiRefusal> {
    if rate.ton_unit == target_unit {
        return Ok((qty, *rate));
    }
    let factor = ExactRatio::new(
        METRIC_TONNES_PER_SHORT_TON_NUM,
        METRIC_TONNES_PER_SHORT_TON_DEN,
    )?;
    let (new_qty, new_amount) = match (rate.ton_unit, target_unit) {
        (TonUnit::Short, TonUnit::Metric) => (
            qty.checked_mul(factor)?,
            rate.amount_usd.checked_div(factor)?,
        ),
        (TonUnit::Metric, TonUnit::Short) => (
            qty.checked_div(factor)?,
            rate.amount_usd.checked_mul(factor)?,
        ),
        _ => (qty, rate.amount_usd),
    };
    let converted_rate = UnitRate {
        amount_usd: new_amount,
        ton_unit: target_unit,
        mass_state: rate.mass_state,
        freight_basis: rate.freight_basis,
    };
    Ok((new_qty, converted_rate))
}

/// Exact minimum-cost feasible integer allocation across capped supply sources on payable short-ton
/// delivered basis (`PreferSourceOrder` deterministic tie-break on exact price ties).
///
/// Refuses `FQUARRY-REF-102` (exit 3) on basis mismatch or insufficient total capacity, and
/// `FQUARRY-REF-104` (exit 3) on empty sources or arithmetic overflow.
pub fn cheapest_feasible_allocation(
    demand_st: u64,
    sources: &[SupplySource],
) -> Result<AllocationResult, LogiRefusal> {
    if sources.is_empty() {
        return Err(LogiRefusal::money_or_ratio(
            "cheapest_feasible_allocation requires at least one source",
        ));
    }
    let mut total_cap: u128 = 0;
    for src in sources {
        src.price.require_payable_short_delivered(&src.name)?;
        if src.price.amount_usd.is_negative() {
            return Err(LogiRefusal::money_or_ratio(format!(
                "source `{}` has negative price {}",
                src.name, src.price.amount_usd
            )));
        }
        let cap = u128::from(src.cap_st.unwrap_or(demand_st));
        total_cap = total_cap.saturating_add(cap);
    }
    if total_cap < u128::from(demand_st) {
        return Err(LogiRefusal::basis_mismatch(format!(
            "total feasible capacity ({total_cap} st) is below demand ({demand_st} st)"
        )));
    }

    // Sort indices by (exact price ascending, original roster index ascending = PreferSourceOrder).
    let mut order: Vec<usize> = (0..sources.len()).collect();
    order.sort_by(|&i, &j| {
        sources[i]
            .price
            .amount_usd
            .cmp(&sources[j].price.amount_usd)
            .then_with(|| i.cmp(&j))
    });

    let mut assigned_tons = vec![0u64; sources.len()];
    let mut remaining = demand_st;
    for idx in order {
        if remaining == 0 {
            break;
        }
        let cap = sources[idx].cap_st.unwrap_or(demand_st);
        let take = remaining.min(cap);
        assigned_tons[idx] = take;
        remaining -= take;
    }

    build_allocation_result(demand_st, sources, &assigned_tons)
}

/// Independent exhaustive integer enumeration solver for 3-source allocations (`fq-87d` outline 3),
/// enumerating all feasible `(q0, q1, q2)` with `q0 + q1 + q2 == demand_st` and `0 <= qi <= cap_i`.
pub fn cheapest_feasible_allocation_exhaustive(
    demand_st: u64,
    sources: &[SupplySource],
) -> Result<AllocationResult, LogiRefusal> {
    if sources.len() != 3 {
        return Err(LogiRefusal::money_or_ratio(
            "exhaustive 3-source allocator requires exactly 3 sources",
        ));
    }
    for src in sources {
        src.price.require_payable_short_delivered(&src.name)?;
    }
    let cap0 = sources[0].cap_st.unwrap_or(demand_st).min(demand_st);
    let cap1 = sources[1].cap_st.unwrap_or(demand_st).min(demand_st);
    let cap2 = sources[2].cap_st.unwrap_or(demand_st).min(demand_st);
    let p0 = sources[0].price.amount_usd;
    let p1 = sources[1].price.amount_usd;
    let p2 = sources[2].price.amount_usd;

    let mut best: Option<(ExactRatio, [u64; 3])> = None;
    for q0 in 0..=cap0 {
        let rem0 = demand_st - q0;
        let max_q1 = cap1.min(rem0);
        let min_q1 = rem0.saturating_sub(cap2);
        if min_q1 > max_q1 {
            continue;
        }
        for q1 in min_q1..=max_q1 {
            let q2 = rem0 - q1;
            let cost = p0
                .checked_mul(ExactRatio::from_int(i128::from(q0)))?
                .checked_add(p1.checked_mul(ExactRatio::from_int(i128::from(q1)))?)?
                .checked_add(p2.checked_mul(ExactRatio::from_int(i128::from(q2)))?)?;
            let cand = [q0, q1, q2];
            let replace = match best {
                None => true,
                Some((best_cost, best_vec)) => match cost.cmp(&best_cost) {
                    Ordering::Less => true,
                    // PreferSourceOrder: prefer larger allocation to earlier sources on exact tie.
                    Ordering::Equal => cand > best_vec,
                    Ordering::Greater => false,
                },
            };
            if replace {
                best = Some((cost, cand));
            }
        }
    }
    let Some((_, best_vec)) = best else {
        return Err(LogiRefusal::basis_mismatch(format!(
            "no feasible 3-source integer allocation for demand {demand_st} st"
        )));
    };
    build_allocation_result(demand_st, sources, &best_vec)
}

fn build_allocation_result(
    demand_st: u64,
    sources: &[SupplySource],
    assigned_tons: &[u64],
) -> Result<AllocationResult, LogiRefusal> {
    let mut total_cost = ExactRatio::from_int(0);
    let mut assigned = Vec::with_capacity(sources.len());
    let mut parts = Vec::with_capacity(sources.len());
    let mut sum_tons = 0u64;
    for (src, &q) in sources.iter().zip(assigned_tons.iter()) {
        sum_tons = sum_tons
            .checked_add(q)
            .ok_or_else(|| LogiRefusal::money_or_ratio("overflow summing allocated tons"))?;
        let leg_cost = src
            .price
            .amount_usd
            .checked_mul(ExactRatio::from_int(i128::from(q)))?;
        total_cost = total_cost.checked_add(leg_cost)?;
        assigned.push((src.name.clone(), q));
        parts.push(format!("{}={}*{}", src.name, q, src.price.amount_usd));
    }
    if sum_tons != demand_st {
        return Err(LogiRefusal::proof_failed(format!(
            "conservation failure: assigned {sum_tons} st != demand {demand_st} st"
        )));
    }
    let total_cost_cents = total_cost.round_half_even_cents()?;
    let disp = format_cents_plain(total_cost_cents);
    let derivation = format!(
        "allocation(demand={demand_st} st): {} -> {total_cost} (${disp})",
        parts.join(" + ")
    );
    Ok(AllocationResult {
        assigned,
        total_tons: sum_tons,
        total_cost_usd: total_cost,
        total_cost_cents,
        derivation,
    })
}

/// Compute consolidated affiliate sourcing gain over external customer sale (KA-AGG-08, `INV-LOGI-3`,
/// `PX-AGG-18`). Invariant to internal `transfer_price` and `presentation` (Gross vs Net).
pub fn affiliate_gain(
    quarry_var_cost: &UnitRate,
    external_price: &UnitRate,
    affiliate_outside_price: &UnitRate,
    transfer_price: &UnitRate,
    presentation: PresentationMode,
) -> Result<AffiliateGainResult, LogiRefusal> {
    quarry_var_cost.require_payable_short_delivered("quarry_var_cost")?;
    external_price.require_same_basis(quarry_var_cost, "affiliate_gain external_price")?;
    affiliate_outside_price
        .require_same_basis(quarry_var_cost, "affiliate_gain affiliate_outside_price")?;
    transfer_price.require_same_basis(quarry_var_cost, "affiliate_gain transfer_price")?;

    let quarry_margin = transfer_price
        .amount_usd
        .checked_sub(quarry_var_cost.amount_usd)?;
    let affiliate_saving = affiliate_outside_price
        .amount_usd
        .checked_sub(transfer_price.amount_usd)?;
    // The group's lines per ton: both sides of the transfer when it is shown gross, neither when it is netted.
    let nothing = ExactRatio::from_int(0);
    let (received, paid) = match presentation {
        PresentationMode::Gross => (transfer_price.amount_usd, transfer_price.amount_usd),
        PresentationMode::Net => (nothing, nothing),
    };
    let intercompany_external_cash = received.checked_sub(paid)?;
    let internal_saving = affiliate_outside_price
        .amount_usd
        .checked_add(received)?
        .checked_sub(paid)?
        .checked_sub(quarry_var_cost.amount_usd)?;
    if internal_saving != quarry_margin.checked_add(affiliate_saving)? {
        return Err(LogiRefusal::proof_failed(
            "transfer-price elimination algebraic identity failed",
        ));
    }
    let external_contribution = external_price
        .amount_usd
        .checked_sub(quarry_var_cost.amount_usd)?;
    let consolidated_gain = internal_saving.checked_sub(external_contribution)?;
    let derivation = format!(
        "affiliate_gain(T={}, presentation={presentation:?}): quarry_margin={quarry_margin} + affiliate_saving={affiliate_saving} = internal_saving={internal_saving}; external_contribution={external_contribution}; consolidated_gain={consolidated_gain}; external_cash={intercompany_external_cash}",
        transfer_price.amount_usd
    );
    Ok(AffiliateGainResult {
        transfer_price: *transfer_price,
        quarry_margin,
        affiliate_saving,
        internal_saving,
        external_contribution,
        consolidated_gain,
        intercompany_external_cash,
        presentation,
        derivation,
    })
}

/// Compute exact break-even volume `fixed_per_period / margin_per_st` carrying its explicit period
/// (`Annual` or `Monthly`, KA-AGG-38). Refuses non-positive margin (`FQUARRY-REF-104`, exit 3) and
/// non-payable-short-ton basis (`FQUARRY-REF-102`, exit 3).
pub fn break_even_volume(
    fixed_per_period: ExactRatio,
    fixed_period: PeriodBasis,
    margin_per_st: &UnitRate,
) -> Result<BreakEvenResult, LogiRefusal> {
    margin_per_st.require_payable_short_delivered("margin_per_st")?;
    if fixed_per_period.is_negative() {
        return Err(LogiRefusal::money_or_ratio(format!(
            "negative fixed cost {fixed_per_period} rejected"
        )));
    }
    if !margin_per_st.amount_usd.is_positive() {
        return Err(LogiRefusal::money_or_ratio(format!(
            "break_even_volume requires strictly positive margin; got {}",
            margin_per_st.amount_usd
        )));
    }
    let be = fixed_per_period.checked_div(margin_per_st.amount_usd)?;
    let derivation = format!(
        "break_even_volume({fixed_per_period} USD{s} / {} USD/st) = {be} st{s}",
        margin_per_st.amount_usd,
        s = fixed_period.cash_suffix()
    );
    Ok(BreakEvenResult {
        fixed_cost_usd: fixed_per_period,
        margin_usd_per_st: margin_per_st.amount_usd,
        period: fixed_period,
        break_even_volume_st: be,
        derivation,
    })
}

/// Explicit registered period conversion (`Annual <-> Monthly` with exact factor `12/1`).
pub fn convert_period_fixed_and_volume(
    fixed: ExactRatio,
    volume: ExactRatio,
    from: PeriodBasis,
    to: PeriodBasis,
) -> Result<(ExactRatio, ExactRatio), LogiRefusal> {
    let twelve = ExactRatio::from_int(12);
    match (from, to) {
        (PeriodBasis::Annual, PeriodBasis::Annual)
        | (PeriodBasis::Monthly, PeriodBasis::Monthly) => Ok((fixed, volume)),
        (PeriodBasis::Annual, PeriodBasis::Monthly) => {
            Ok((fixed.checked_div(twelve)?, volume.checked_div(twelve)?))
        }
        (PeriodBasis::Monthly, PeriodBasis::Annual) => {
            Ok((fixed.checked_mul(twelve)?, volume.checked_mul(twelve)?))
        }
    }
}

/// Compute signed net cash `margin * Q - fixed` on an explicit matching period (KA-AGG-38).
///
/// Refuses `FQUARRY-REF-102` (exit 3) when `fixed_period != volume_period` (e.g. annual fixed cost
/// mixed with monthly throughput without registered conversion) or on non-payable-short-ton basis.
pub fn period_cash(
    fixed_per_period: ExactRatio,
    fixed_period: PeriodBasis,
    margin_per_st: &UnitRate,
    volume_st: u64,
    volume_period: PeriodBasis,
) -> Result<PeriodCashResult, LogiRefusal> {
    margin_per_st.require_payable_short_delivered("margin_per_st")?;
    if fixed_period != volume_period {
        return Err(LogiRefusal::basis_mismatch(format!(
            "period denominator mismatch: fixed cost is {:?} while throughput volume is {:?} without registered conversion",
            fixed_period, volume_period
        )));
    }
    let gross = margin_per_st
        .amount_usd
        .checked_mul(ExactRatio::from_int(i128::from(volume_st)))?;
    let net_cash_usd = gross.checked_sub(fixed_per_period)?;
    let net_cash_cents = net_cash_usd.round_half_even_cents()?;
    let signed_display =
        format_cents_signed_currency_with_commas(net_cash_cents, fixed_period.cash_suffix());
    let derivation = format!(
        "period_cash(Q={volume_st} st{s}, margin={}, fixed={fixed_per_period}) = {net_cash_usd} ({signed_display})",
        margin_per_st.amount_usd,
        s = fixed_period.cash_suffix()
    );
    Ok(PeriodCashResult {
        volume_st,
        period: fixed_period,
        net_cash_usd,
        net_cash_cents,
        signed_display,
        derivation,
    })
}

// ============================================================================
// 4. Minimal strict pure-std TOML fixture loader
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

fn parse_raw_toml(raw: &str) -> Result<RawTomlDoc, LogiRefusal> {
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
                return Err(LogiRefusal::proof_failed("empty TOML array header"));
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
                return Err(LogiRefusal::proof_failed("empty TOML section header"));
            }
            if doc.sections.contains_key(&name) {
                return Err(LogiRefusal::proof_failed(format!(
                    "duplicate TOML section `[{name}]`"
                )));
            }
            doc.sections.insert(name.clone(), BTreeMap::new());
            target = Target::Section(name);
            continue;
        }
        let Some((key_raw, val_raw)) = line.split_once('=') else {
            return Err(LogiRefusal::proof_failed(format!(
                "malformed TOML line `{line}`"
            )));
        };
        let key = key_raw.trim().to_string();
        if key.is_empty() {
            return Err(LogiRefusal::proof_failed("empty TOML key"));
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
                    return Err(LogiRefusal::proof_failed(format!(
                        "unterminated multiline string for `{key}`"
                    )));
                }
                TomlVal::Str(buf)
            }
        } else if val_trim.starts_with('[') {
            let mut acc = val_trim.to_string();
            while !array_balanced(&acc) {
                if idx >= lines.len() {
                    return Err(LogiRefusal::proof_failed(format!(
                        "unterminated TOML array for `{key}`"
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
                        LogiRefusal::proof_failed(format!(
                            "invalid TOML scalar `{other}` for `{key}`"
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
            return Err(LogiRefusal::proof_failed(format!(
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

fn parse_quoted_string(raw: &str) -> Result<String, LogiRefusal> {
    let bytes = raw.as_bytes();
    if bytes.len() < 2 || bytes[0] != b'"' || bytes[bytes.len() - 1] != b'"' {
        return Err(LogiRefusal::proof_failed(format!(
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
                    return Err(LogiRefusal::proof_failed(format!(
                        "unsupported escape `\\{other:?}` in `{raw}`"
                    )));
                }
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

fn parse_string_array(raw: &str) -> Result<Vec<String>, LogiRefusal> {
    let trimmed = strip_inline_comment(raw);
    if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
        return Err(LogiRefusal::proof_failed(format!(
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

fn req_str<'a>(map: &'a BTreeMap<String, TomlVal>, key: &str) -> Result<&'a str, LogiRefusal> {
    match map.get(key) {
        Some(TomlVal::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(LogiRefusal::proof_failed(format!(
            "expected string for `{key}`"
        ))),
        None => Err(LogiRefusal::proof_failed(format!(
            "missing required key `{key}`"
        ))),
    }
}

fn req_bool(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<bool, LogiRefusal> {
    match map.get(key) {
        Some(TomlVal::Bool(b)) => Ok(*b),
        Some(_) => Err(LogiRefusal::proof_failed(format!(
            "expected boolean for `{key}`"
        ))),
        None => Err(LogiRefusal::proof_failed(format!(
            "missing required key `{key}`"
        ))),
    }
}

fn req_int(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<i128, LogiRefusal> {
    match map.get(key) {
        Some(TomlVal::Int(n)) => Ok(*n),
        Some(_) => Err(LogiRefusal::proof_failed(format!(
            "expected integer for `{key}`"
        ))),
        None => Err(LogiRefusal::proof_failed(format!(
            "missing required key `{key}`"
        ))),
    }
}

fn req_u64(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<u64, LogiRefusal> {
    u64::try_from(req_int(map, key)?)
        .map_err(|_| LogiRefusal::money_or_ratio(format!("invalid u64 for `{key}`")))
}

fn req_i128_str(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<i128, LogiRefusal> {
    let s = req_str(map, key)?;
    s.parse::<i128>()
        .map_err(|_| LogiRefusal::money_or_ratio(format!("invalid i128 string `{s}` for `{key}`")))
}

fn req_ratio(map: &BTreeMap<String, TomlVal>, key: &str) -> Result<ExactRatio, LogiRefusal> {
    ExactRatio::parse_canonical(req_str(map, key)?)
}

fn req_str_array<'a>(
    map: &'a BTreeMap<String, TomlVal>,
    key: &str,
) -> Result<&'a [String], LogiRefusal> {
    match map.get(key) {
        Some(TomlVal::StrArray(arr)) => Ok(arr.as_slice()),
        Some(_) => Err(LogiRefusal::proof_failed(format!(
            "expected string array for `{key}`"
        ))),
        None => Err(LogiRefusal::proof_failed(format!(
            "missing required key `{key}`"
        ))),
    }
}

/// Fixture category within `GATE-LOGI-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogiFixtureKind {
    KaAgg06Base,
    KaAgg06Tie,
    KaAgg06Caps,
    KaAgg08Base,
    KaAgg08TransferMutation,
    KaAgg38Base,
    KaAgg38ThroughputPeriod,
}

impl LogiFixtureKind {
    pub fn from_str_strict(s: &str) -> Result<Self, LogiRefusal> {
        match s {
            "ka_agg_06_base" => Ok(Self::KaAgg06Base),
            "ka_agg_06_tie" => Ok(Self::KaAgg06Tie),
            "ka_agg_06_caps" => Ok(Self::KaAgg06Caps),
            "ka_agg_08_base" => Ok(Self::KaAgg08Base),
            "ka_agg_08_transfer_mutation" => Ok(Self::KaAgg08TransferMutation),
            "ka_agg_38_base" => Ok(Self::KaAgg38Base),
            "ka_agg_38_throughput_period" => Ok(Self::KaAgg38ThroughputPeriod),
            other => Err(LogiRefusal::proof_failed(format!(
                "unknown GATE-LOGI-01 fixture kind `{other}`"
            ))),
        }
    }
}

/// Cap scenario specification in `ka-agg-06-caps.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapScenarioSpec {
    pub scenario_id: String,
    pub local_cap_st: u64,
    pub rail_cap_st: u64,
    pub remote_truck_cap_st: u64,
    pub expected_local_st: u64,
    pub expected_rail_st: u64,
    pub expected_remote_truck_st: u64,
    pub expected_total_cost: ExactRatio,
    pub expected_total_cost_cents: i128,
    pub expected_total_cost_display: String,
}

/// Transfer-price mutation case in `ka-agg-08-transfer-mutation.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferCaseSpec {
    pub transfer_price: ExactRatio,
    pub expected_quarry_margin: ExactRatio,
    pub expected_affiliate_saving: ExactRatio,
}

/// Throughput mutation case in `ka-agg-38-throughput-period.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThroughputCaseSpec {
    pub volume_st: u64,
    pub period: PeriodBasis,
    pub expected_cash: ExactRatio,
    pub expected_cash_cents: i128,
    pub expected_signed_display: String,
}

/// Parsed and validated GATE-LOGI-01 fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogiFixture {
    pub schema: String,
    pub case_id: String,
    pub step_id: String,
    pub kind: LogiFixtureKind,
    pub title: String,
    pub synthetic: bool,
    pub ton_unit: TonUnit,
    pub mass_state: MassState,
    pub freight_basis: FreightBasis,
    pub source_cut_path: String,
    pub source_cut_line: u64,
    pub source_cut_blake3: String,
    pub derivation: String,
    pub anchors: Vec<String>,
    pub raw_digest: WireDigest,
    // Case-specific fields
    pub rail_components: Vec<CostComponent>,
    pub remote_truck_components: Vec<CostComponent>,
    pub local_components: Vec<CostComponent>,
    pub b5_swap_components: Vec<ExactRatio>,
    pub cap_scenarios: Vec<CapScenarioSpec>,
    pub transfer_cases: Vec<TransferCaseSpec>,
    pub throughput_cases: Vec<ThroughputCaseSpec>,
    pub inputs_scalars: BTreeMap<String, String>,
    pub expected_scalars: BTreeMap<String, String>,
    pub expected_ranking: Vec<String>,
}

fn parse_components(doc: &RawTomlDoc, table_name: &str) -> Result<Vec<CostComponent>, LogiRefusal> {
    let rows = doc.arrays.get(table_name).ok_or_else(|| {
        LogiRefusal::proof_failed(format!("missing `[[{table_name}]]` array in fixture"))
    })?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(CostComponent {
            name: req_str(row, "name")?.to_string(),
            rate: UnitRate {
                amount_usd: req_ratio(row, "amount_usd_per_st")?,
                ton_unit: TonUnit::from_str_strict(req_str(row, "ton_unit")?)?,
                mass_state: MassState::from_str_strict(req_str(row, "mass_state")?)?,
                freight_basis: FreightBasis::from_str_strict(req_str(row, "freight_basis")?)?,
            },
        });
    }
    Ok(out)
}

fn flatten_section(map: &BTreeMap<String, TomlVal>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in map {
        match v {
            TomlVal::Str(s) => {
                out.insert(k.clone(), s.clone());
            }
            TomlVal::Int(n) => {
                out.insert(k.clone(), n.to_string());
            }
            TomlVal::Bool(b) => {
                out.insert(k.clone(), b.to_string());
            }
            TomlVal::StrArray(_) => {}
        }
    }
    out
}

impl LogiFixture {
    /// Strictly parse a `fquarry.gate_logi_01.fixture.v1` TOML fixture.
    ///
    /// Enforces explicit ton unit, mass state, freight basis (`FQUARRY-REF-102` exit 3 if missing
    /// or unregistered), pinned DR1 source cut digest, `synthetic = true`, non-empty `derivation`
    /// and `anchors`, and canonical `ExactRatio` strings.
    pub fn parse_toml(raw: &str) -> Result<Self, LogiRefusal> {
        let doc = parse_raw_toml(raw)?;
        let schema = req_str(&doc.top, "schema")?.to_string();
        if schema != LOGI_FIXTURE_SCHEMA_V1 {
            return Err(LogiRefusal::proof_failed(format!(
                "unsupported schema `{schema}`; expected `{LOGI_FIXTURE_SCHEMA_V1}`"
            )));
        }
        let case_id = req_str(&doc.top, "case_id")?.to_string();
        let step_id = req_str(&doc.top, "step_id")?.to_string();
        let kind = LogiFixtureKind::from_str_strict(req_str(&doc.top, "kind")?)?;
        let title = req_str(&doc.top, "title")?.to_string();
        let synthetic = req_bool(&doc.top, "synthetic")?;
        if !synthetic {
            return Err(LogiRefusal::proof_failed(
                "GATE-LOGI-01 M0 fixtures must set synthetic = true",
            ));
        }
        let rounding_policy = req_str(&doc.top, "rounding_policy")?;
        if rounding_policy != "ADR-CORE-02/half-even" {
            return Err(LogiRefusal::money_or_ratio(format!(
                "unexpected rounding_policy `{rounding_policy}`"
            )));
        }
        let ton_unit = match doc.top.get("ton_unit") {
            Some(TomlVal::Str(s)) => TonUnit::from_str_strict(s)?,
            _ => {
                return Err(LogiRefusal::basis_mismatch(
                    "fixture missing required `ton_unit`",
                ));
            }
        };
        let mass_state = match doc.top.get("mass_state") {
            Some(TomlVal::Str(s)) => MassState::from_str_strict(s)?,
            _ => {
                return Err(LogiRefusal::basis_mismatch(
                    "fixture missing required `mass_state`",
                ));
            }
        };
        let freight_basis = match doc.top.get("freight_basis") {
            Some(TomlVal::Str(s)) => FreightBasis::from_str_strict(s)?,
            _ => {
                return Err(LogiRefusal::basis_mismatch(
                    "fixture missing required `freight_basis`",
                ));
            }
        };
        let source_cut_path = req_str(&doc.top, "source_cut_path")?.to_string();
        let source_cut_line = req_u64(&doc.top, "source_cut_line")?;
        let source_cut_blake3 = req_str(&doc.top, "source_cut_blake3")?.to_string();
        if source_cut_blake3 != DR1_SOURCE_CUT_DIGEST {
            return Err(LogiRefusal::proof_failed(format!(
                "fixture source_cut_blake3 `{source_cut_blake3}` disagrees with pinned DR1 digest `{DR1_SOURCE_CUT_DIGEST}`"
            )));
        }
        let derivation = req_str(&doc.top, "derivation")?.to_string();
        if derivation.trim().is_empty() {
            return Err(LogiRefusal::basis_mismatch(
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
                return Err(LogiRefusal::basis_mismatch(
                    "fixture missing non-empty `anchors` array",
                ));
            }
        };

        let inputs_scalars = doc
            .sections
            .get("inputs")
            .map(flatten_section)
            .unwrap_or_default();
        let expected_map = doc
            .sections
            .get("expected")
            .ok_or_else(|| LogiRefusal::proof_failed("fixture missing `[expected]` section"))?;
        let expected_scalars = flatten_section(expected_map);
        let expected_ranking = match expected_map.get("ranking") {
            Some(TomlVal::StrArray(arr)) => arr.clone(),
            _ => Vec::new(),
        };

        let mut rail_components = Vec::new();
        let mut remote_truck_components = Vec::new();
        let mut local_components = Vec::new();
        let mut b5_swap_components = Vec::new();
        let mut cap_scenarios = Vec::new();
        let mut transfer_cases = Vec::new();
        let mut throughput_cases = Vec::new();

        match kind {
            LogiFixtureKind::KaAgg06Base => {
                rail_components = parse_components(&doc, "rail_components")?;
                remote_truck_components = parse_components(&doc, "remote_truck_components")?;
                local_components = parse_components(&doc, "local_components")?;
                if let Some(ctrls) = doc.arrays.get("negative_controls") {
                    for row in ctrls {
                        if req_str(row, "control_id")? == "mutation-b5-input-swap" {
                            for s in req_str_array(row, "b5_components")? {
                                b5_swap_components.push(ExactRatio::parse_canonical(s)?);
                            }
                        }
                    }
                }
            }
            LogiFixtureKind::KaAgg06Caps => {
                let rows = doc
                    .arrays
                    .get("scenarios")
                    .ok_or_else(|| LogiRefusal::proof_failed("missing `[[scenarios]]`"))?;
                for row in rows {
                    cap_scenarios.push(CapScenarioSpec {
                        scenario_id: req_str(row, "scenario_id")?.to_string(),
                        local_cap_st: req_u64(row, "local_cap_st")?,
                        rail_cap_st: req_u64(row, "rail_cap_st")?,
                        remote_truck_cap_st: req_u64(row, "remote_truck_cap_st")?,
                        expected_local_st: req_u64(row, "expected_local_st")?,
                        expected_rail_st: req_u64(row, "expected_rail_st")?,
                        expected_remote_truck_st: req_u64(row, "expected_remote_truck_st")?,
                        expected_total_cost: req_ratio(row, "expected_total_cost_exact")?,
                        expected_total_cost_cents: req_i128_str(row, "expected_total_cost_cents")?,
                        expected_total_cost_display: req_str(row, "expected_total_cost_display")?
                            .to_string(),
                    });
                }
            }
            LogiFixtureKind::KaAgg08TransferMutation => {
                let rows = doc
                    .arrays
                    .get("transfer_cases")
                    .ok_or_else(|| LogiRefusal::proof_failed("missing `[[transfer_cases]]`"))?;
                for row in rows {
                    transfer_cases.push(TransferCaseSpec {
                        transfer_price: req_ratio(row, "transfer_price")?,
                        expected_quarry_margin: req_ratio(row, "expected_quarry_margin")?,
                        expected_affiliate_saving: req_ratio(row, "expected_affiliate_saving")?,
                    });
                }
            }
            LogiFixtureKind::KaAgg38ThroughputPeriod => {
                let rows = doc
                    .arrays
                    .get("throughput_cases")
                    .ok_or_else(|| LogiRefusal::proof_failed("missing `[[throughput_cases]]`"))?;
                for row in rows {
                    throughput_cases.push(ThroughputCaseSpec {
                        volume_st: req_u64(row, "volume_st")?,
                        period: PeriodBasis::from_str_strict(req_str(row, "period")?)?,
                        expected_cash: req_ratio(row, "expected_cash_exact")?,
                        expected_cash_cents: req_i128_str(row, "expected_cash_cents")?,
                        expected_signed_display: req_str(row, "expected_signed_display")?
                            .to_string(),
                    });
                }
            }
            LogiFixtureKind::KaAgg06Tie
            | LogiFixtureKind::KaAgg08Base
            | LogiFixtureKind::KaAgg38Base => {}
        }

        Ok(Self {
            schema,
            case_id,
            step_id,
            kind,
            title,
            synthetic,
            ton_unit,
            mass_state,
            freight_basis,
            source_cut_path,
            source_cut_line,
            source_cut_blake3,
            derivation,
            anchors,
            raw_digest: blake3_wire_digest(raw.as_bytes()),
            rail_components,
            remote_truck_components,
            local_components,
            b5_swap_components,
            cap_scenarios,
            transfer_cases,
            throughput_cases,
            inputs_scalars,
            expected_scalars,
            expected_ranking,
        })
    }

    pub fn load_from_path(path: &Path) -> Result<Self, LogiRefusal> {
        let raw = fs::read_to_string(path).map_err(|e| {
            LogiRefusal::proof_failed(format!("failed reading fixture {}: {e}", path.display()))
        })?;
        Self::parse_toml(&raw)
    }
}

/// Load all seven pinned GATE-LOGI-01 fixtures from a directory on disk.
pub fn load_all_fixtures_from_dir(
    dir: &Path,
) -> Result<BTreeMap<String, LogiFixture>, LogiRefusal> {
    let mut out = BTreeMap::new();
    for &step_id in &GATE_LOGI_01_STEP_IDS {
        let p = dir.join(format!("{step_id}.toml"));
        let f = LogiFixture::load_from_path(&p)?;
        if f.step_id != step_id {
            return Err(LogiRefusal::proof_failed(format!(
                "fixture {} declared step_id `{}` instead of `{step_id}`",
                p.display(),
                f.step_id
            )));
        }
        out.insert(step_id.to_string(), f);
    }
    Ok(out)
}

/// Load all seven embedded pinned GATE-LOGI-01 fixtures (offline, zero filesystem I/O).
pub fn load_pinned_fixtures() -> Result<BTreeMap<String, LogiFixture>, LogiRefusal> {
    let mut out = BTreeMap::new();
    for &(step_id, raw) in &PINNED_GATE_LOGI_01_FIXTURES {
        let f = LogiFixture::parse_toml(raw)?;
        if f.step_id != step_id {
            return Err(LogiRefusal::proof_failed(format!(
                "pinned fixture `{step_id}` declared mismatched step_id `{}`",
                f.step_id
            )));
        }
        out.insert(step_id.to_string(), f);
    }
    Ok(out)
}

// ============================================================================
// 5. Case & control execution with canonical JCS outputs
// ============================================================================

/// Result of executing one GATE-LOGI-01 roster case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogiCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub cut: String,
    pub summary: String,
    pub fixture_digest: WireDigest,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Result of executing one GATE-LOGI-01 basis, ratio, or input-identity control.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogiControlResult {
    pub control_id: String,
    pub expected_refusal: String,
    pub actual_refusal: String,
    pub expected_exit: u8,
    pub actual_exit: u8,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

fn scalar<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, LogiRefusal> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| LogiRefusal::proof_failed(format!("missing scalar `{key}`")))
}

fn scalar_ratio(map: &BTreeMap<String, String>, key: &str) -> Result<ExactRatio, LogiRefusal> {
    ExactRatio::parse_canonical(scalar(map, key)?)
}

fn scalar_i128(map: &BTreeMap<String, String>, key: &str) -> Result<i128, LogiRefusal> {
    let s = scalar(map, key)?;
    s.parse::<i128>()
        .map_err(|_| LogiRefusal::money_or_ratio(format!("invalid i128 `{s}` for `{key}`")))
}

fn scalar_u64(map: &BTreeMap<String, String>, key: &str) -> Result<u64, LogiRefusal> {
    let s = scalar(map, key)?;
    s.parse::<u64>()
        .map_err(|_| LogiRefusal::money_or_ratio(format!("invalid u64 `{s}` for `{key}`")))
}

/// Compute a canonical BLAKE3-256 digest over a component list's exact names and values (`ADJ-X2-3`).
pub fn component_list_digest(components: &[(&str, ExactRatio)]) -> WireDigest {
    let pairs: Vec<(&str, String)> = components
        .iter()
        .map(|&(name, r)| (name, r.to_canonical_string()))
        .collect();
    let jcs = to_jcs_bytes(&pairs, VERIFY_BUDGET).expect("component list JCS");
    blake3_wire_digest(&jcs)
}

/// Execute one GATE-LOGI-01 roster case against its pinned fixture constants (never regenerating them).
pub fn run_case(fixture: &LogiFixture, cut: &str) -> Result<LogiCaseResult, LogiRefusal> {
    let summary = match fixture.kind {
        LogiFixtureKind::KaAgg06Base => {
            let (rail, _) = landed_cost(&fixture.rail_components)?;
            let (truck, _) = landed_cost(&fixture.remote_truck_components)?;
            let (local, _) = landed_cost(&fixture.local_components)?;
            let rail_adv = compare_landed_rates(&truck, &rail)?;
            let local_adv = compare_landed_rates(&rail, &local)?;

            let exp_rail = scalar_ratio(&fixture.expected_scalars, "rail_landed_exact")?;
            let exp_truck = scalar_ratio(&fixture.expected_scalars, "remote_truck_exact")?;
            let exp_local = scalar_ratio(&fixture.expected_scalars, "local_exact")?;
            let exp_rail_adv =
                scalar_ratio(&fixture.expected_scalars, "rail_over_remote_truck_exact")?;
            let exp_local_adv = scalar_ratio(&fixture.expected_scalars, "local_over_rail_exact")?;

            if rail.amount_usd != exp_rail
                || rail.amount_usd.round_half_even_cents()?
                    != scalar_i128(&fixture.expected_scalars, "rail_landed_cents")?
                || rail.amount_usd.format_usd_2dp()?
                    != scalar(&fixture.expected_scalars, "rail_landed_display")?
                || truck.amount_usd != exp_truck
                || local.amount_usd != exp_local
                || rail_adv != exp_rail_adv
                || local_adv != exp_local_adv
            {
                return Err(LogiRefusal::proof_failed(
                    "KA-AGG-06 landed-cost arithmetic disagrees with fixture constants",
                ));
            }
            let mut ranked = [
                ("local", local.amount_usd),
                ("rail", rail.amount_usd),
                ("remote_truck", truck.amount_usd),
            ];
            ranked.sort_by_key(|a| a.1);
            let ranking: Vec<String> = ranked.iter().map(|(k, _)| (*k).to_string()).collect();
            if ranking != fixture.expected_ranking {
                return Err(LogiRefusal::proof_failed(format!(
                    "KA-AGG-06 ranking {ranking:?} disagrees with fixture {:?}",
                    fixture.expected_ranking
                )));
            }
            format!(
                "rail={};truck={};local={};rail_adv={};local_adv={}",
                rail.amount_usd, truck.amount_usd, local.amount_usd, rail_adv, local_adv
            )
        }
        LogiFixtureKind::KaAgg06Tie => {
            let demand = scalar_u64(&fixture.inputs_scalars, "demand_st")?;
            let rail_p = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "rail_price",
            )?);
            let truck_p = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "remote_truck_price",
            )?);
            let tie_p = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "local_tie_price",
            )?);
            let above_p = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "local_above_tie_price",
            )?);

            let tie_delta = compare_landed_rates(&tie_p, &rail_p)?;
            let tie_alloc = cheapest_feasible_allocation(
                demand,
                &[
                    SupplySource {
                        name: "local".to_string(),
                        price: tie_p,
                        cap_st: None,
                    },
                    SupplySource {
                        name: "rail".to_string(),
                        price: rail_p,
                        cap_st: None,
                    },
                    SupplySource {
                        name: "remote_truck".to_string(),
                        price: truck_p,
                        cap_st: None,
                    },
                ],
            )?;
            let above_adv = compare_landed_rates(&above_p, &rail_p)?;
            let above_alloc = cheapest_feasible_allocation(
                demand,
                &[
                    SupplySource {
                        name: "local".to_string(),
                        price: above_p,
                        cap_st: None,
                    },
                    SupplySource {
                        name: "rail".to_string(),
                        price: rail_p,
                        cap_st: None,
                    },
                    SupplySource {
                        name: "remote_truck".to_string(),
                        price: truck_p,
                        cap_st: None,
                    },
                ],
            )?;

            if tie_delta != scalar_ratio(&fixture.expected_scalars, "tie_delta_exact")?
                || tie_alloc.assigned[0].1 != demand
                || tie_alloc.total_cost_usd
                    != scalar_ratio(&fixture.expected_scalars, "tie_total_cost_exact")?
                || tie_alloc.total_cost_cents
                    != scalar_i128(&fixture.expected_scalars, "tie_total_cost_cents")?
                || above_adv
                    != scalar_ratio(&fixture.expected_scalars, "above_tie_rail_advantage_exact")?
                || above_alloc.assigned[0].1
                    != scalar_u64(&fixture.expected_scalars, "above_tie_local_tons")?
                || above_alloc.assigned[1].1
                    != scalar_u64(&fixture.expected_scalars, "above_tie_rail_tons")?
                || above_alloc.total_cost_usd
                    != scalar_ratio(&fixture.expected_scalars, "above_tie_total_cost_exact")?
            {
                return Err(LogiRefusal::proof_failed(
                    "KA-AGG-06 tie/threshold mutation disagrees with fixture constants",
                ));
            }
            format!(
                "tie_delta={tie_delta};tie_cost={};above_adv={above_adv};above_cost={}",
                tie_alloc.total_cost_usd, above_alloc.total_cost_usd
            )
        }
        LogiFixtureKind::KaAgg06Caps => {
            let demand = scalar_u64(&fixture.inputs_scalars, "demand_st")?;
            let lp = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "local_price",
            )?);
            let rp = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "rail_price",
            )?);
            let tp = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "remote_truck_price",
            )?);
            let mut parts = Vec::with_capacity(fixture.cap_scenarios.len());
            for sc in &fixture.cap_scenarios {
                let sources = [
                    SupplySource {
                        name: "local".to_string(),
                        price: lp,
                        cap_st: Some(sc.local_cap_st),
                    },
                    SupplySource {
                        name: "rail".to_string(),
                        price: rp,
                        cap_st: Some(sc.rail_cap_st),
                    },
                    SupplySource {
                        name: "remote_truck".to_string(),
                        price: tp,
                        cap_st: Some(sc.remote_truck_cap_st),
                    },
                ];
                let alloc = cheapest_feasible_allocation(demand, &sources)?;
                let exh = cheapest_feasible_allocation_exhaustive(demand, &sources)?;
                if alloc.assigned != exh.assigned || alloc.total_cost_usd != exh.total_cost_usd {
                    return Err(LogiRefusal::proof_failed(format!(
                        "scenario `{}` allocator disagrees with exhaustive enumeration",
                        sc.scenario_id
                    )));
                }
                if alloc.assigned[0].1 != sc.expected_local_st
                    || alloc.assigned[1].1 != sc.expected_rail_st
                    || alloc.assigned[2].1 != sc.expected_remote_truck_st
                    || alloc.total_cost_usd != sc.expected_total_cost
                    || alloc.total_cost_cents != sc.expected_total_cost_cents
                    || format_cents_plain(alloc.total_cost_cents) != sc.expected_total_cost_display
                {
                    return Err(LogiRefusal::proof_failed(format!(
                        "KA-AGG-06 cap scenario `{}` disagrees with fixture constants",
                        sc.scenario_id
                    )));
                }
                parts.push(format!("{}={}", sc.scenario_id, alloc.total_cost_usd));
            }
            parts.join(";")
        }
        LogiFixtureKind::KaAgg08Base => {
            let vc = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "quarry_var_plus_delivery",
            )?);
            let ext = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "external_sale_price",
            )?);
            let aff = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "affiliate_outside_delivered",
            )?);
            let tp = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "transfer_price",
            )?);
            let res = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Gross)?;
            if res.internal_saving
                != scalar_ratio(&fixture.expected_scalars, "internal_saving_exact")?
                || res.external_contribution
                    != scalar_ratio(&fixture.expected_scalars, "external_contribution_exact")?
                || res.consolidated_gain
                    != scalar_ratio(&fixture.expected_scalars, "consolidated_gain_exact")?
                || res.consolidated_gain.round_half_even_cents()?
                    != scalar_i128(&fixture.expected_scalars, "consolidated_gain_cents")?
                || res.intercompany_external_cash
                    != scalar_ratio(
                        &fixture.expected_scalars,
                        "intercompany_external_cash_exact",
                    )?
            {
                return Err(LogiRefusal::proof_failed(
                    "KA-AGG-08 affiliate_gain disagrees with fixture constants",
                ));
            }
            format!(
                "internal={};external={};gain={};ext_cash={}",
                res.internal_saving,
                res.external_contribution,
                res.consolidated_gain,
                res.intercompany_external_cash
            )
        }
        LogiFixtureKind::KaAgg08TransferMutation => {
            let vc = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "quarry_var_plus_delivery",
            )?);
            let ext = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "external_sale_price",
            )?);
            let aff = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "affiliate_outside_delivered",
            )?);
            let exp_int = scalar_ratio(&fixture.expected_scalars, "internal_saving_exact")?;
            let exp_gain = scalar_ratio(&fixture.expected_scalars, "consolidated_gain_exact")?;
            let mut parts = Vec::with_capacity(fixture.transfer_cases.len());
            for tc in &fixture.transfer_cases {
                let tp = UnitRate::payable_short_delivered(tc.transfer_price);
                let gross = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Gross)?;
                let net = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Net)?;
                if gross.quarry_margin != tc.expected_quarry_margin
                    || gross.affiliate_saving != tc.expected_affiliate_saving
                    || gross.internal_saving != exp_int
                    || gross.consolidated_gain != exp_gain
                    || !gross.intercompany_external_cash.is_zero()
                    || net.consolidated_gain != gross.consolidated_gain
                    || net.internal_saving != gross.internal_saving
                    || net.intercompany_external_cash != gross.intercompany_external_cash
                {
                    return Err(LogiRefusal::proof_failed(format!(
                        "KA-AGG-08 transfer invariance failed at T={}",
                        tc.transfer_price
                    )));
                }
                parts.push(format!(
                    "T={}:{}+{}=>{}",
                    tc.transfer_price,
                    gross.quarry_margin,
                    gross.affiliate_saving,
                    gross.consolidated_gain
                ));
            }
            parts.join(";")
        }
        LogiFixtureKind::KaAgg38Base => {
            let fixed = scalar_ratio(&fixture.inputs_scalars, "fixed_cost_usd_per_period")?;
            let margin = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "net_margin_usd_per_st",
            )?);
            let be = break_even_volume(fixed, PeriodBasis::Annual, &margin)?;
            if be.break_even_volume_st
                != scalar_ratio(&fixture.expected_scalars, "break_even_volume_exact")?
            {
                return Err(LogiRefusal::proof_failed(
                    "KA-AGG-38 break_even_volume disagrees with fixture constants",
                ));
            }
            format!("be_annual={}", be.break_even_volume_st)
        }
        LogiFixtureKind::KaAgg38ThroughputPeriod => {
            let fixed_yr = scalar_ratio(&fixture.inputs_scalars, "fixed_cost_annual_usd")?;
            let margin = UnitRate::payable_short_delivered(scalar_ratio(
                &fixture.inputs_scalars,
                "net_margin_usd_per_st",
            )?);
            let mut parts = Vec::with_capacity(fixture.throughput_cases.len() + 1);
            for tc in &fixture.throughput_cases {
                let res = period_cash(
                    fixed_yr,
                    PeriodBasis::Annual,
                    &margin,
                    tc.volume_st,
                    tc.period,
                )?;
                if res.net_cash_usd != tc.expected_cash
                    || res.net_cash_cents != tc.expected_cash_cents
                    || res.signed_display != tc.expected_signed_display
                {
                    return Err(LogiRefusal::proof_failed(format!(
                        "KA-AGG-38 throughput mutation mismatch at Q={}",
                        tc.volume_st
                    )));
                }
                parts.push(format!("Q={}={}", tc.volume_st, res.signed_display));
            }
            let be_yr = break_even_volume(fixed_yr, PeriodBasis::Annual, &margin)?;
            let (fixed_mo, be_mo_conv) = convert_period_fixed_and_volume(
                fixed_yr,
                be_yr.break_even_volume_st,
                PeriodBasis::Annual,
                PeriodBasis::Monthly,
            )?;
            let be_mo = break_even_volume(fixed_mo, PeriodBasis::Monthly, &margin)?;
            if fixed_mo != scalar_ratio(&fixture.expected_scalars, "monthly_fixed_cost_exact")?
                || fixed_mo.round_half_even_cents()?
                    != scalar_i128(&fixture.expected_scalars, "monthly_fixed_cost_cents")?
                || be_mo.break_even_volume_st
                    != scalar_ratio(&fixture.expected_scalars, "monthly_break_even_exact")?
                || be_mo.break_even_volume_st != be_mo_conv
            {
                return Err(LogiRefusal::proof_failed(
                    "KA-AGG-38 monthly basis disagrees with fixture constants",
                ));
            }
            parts.push(format!("monthly={fixed_mo}/{}", be_mo.break_even_volume_st));
            parts.join(";")
        }
    };

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        case_id: &'a str,
        cut: &'a str,
        source_cut_blake3: &'a str,
        step_id: &'a str,
        summary: &'a str,
        synthetic: bool,
    }
    let payload = CanonicalCaseOutput {
        case_id: &fixture.case_id,
        cut,
        source_cut_blake3: &fixture.source_cut_blake3,
        step_id: &fixture.step_id,
        summary: &summary,
        synthetic: fixture.synthetic,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| LogiRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| LogiRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(LogiCaseResult {
        case_id: fixture.case_id.clone(),
        step_id: fixture.step_id.clone(),
        cut: cut.to_string(),
        summary,
        fixture_digest: fixture.raw_digest.clone(),
        canonical_output_json,
        output_digest,
    })
}

/// Execute one GATE-LOGI-01 basis, ratio, or input-identity negative control.
pub fn run_control(
    control_id: &str,
    fixtures: &BTreeMap<String, LogiFixture>,
    cut: &str,
) -> Result<LogiControlResult, LogiRefusal> {
    let (expected_code, expected_exit, actual_err) = match control_id {
        "basis-metric-tonne-unconverted" => {
            let comps = [
                CostComponent {
                    name: "origin_gate".to_string(),
                    rate: UnitRate::payable_short_delivered(ExactRatio::from_int(12)),
                },
                CostComponent {
                    name: "metric_rail".to_string(),
                    rate: UnitRate {
                        amount_usd: ExactRatio::from_int(8),
                        ton_unit: TonUnit::Metric,
                        mass_state: MassState::PayableCommercialDry,
                        freight_basis: FreightBasis::Delivered,
                    },
                },
            ];
            let err = landed_cost(&comps).err().ok_or_else(|| {
                LogiRefusal::proof_failed("unconverted metric-tonne component unexpectedly passed")
            })?;
            (FQUARRY_REF_102, FQUARRY_REF_102_EXIT, err)
        }
        "basis-wet-unconverted" => {
            let comps = [CostComponent {
                name: "wet_origin_gate".to_string(),
                rate: UnitRate {
                    amount_usd: ExactRatio::from_int(12),
                    ton_unit: TonUnit::Short,
                    mass_state: MassState::AsWeighedWet,
                    freight_basis: FreightBasis::Delivered,
                },
            }];
            let err = landed_cost(&comps).err().ok_or_else(|| {
                LogiRefusal::proof_failed("unconverted wet component unexpectedly passed")
            })?;
            (FQUARRY_REF_102, FQUARRY_REF_102_EXIT, err)
        }
        "basis-fob-vs-delivered" => {
            let delivered = UnitRate::payable_short_delivered(ExactRatio::from_int(28));
            let fob = UnitRate {
                amount_usd: ExactRatio::from_int(12),
                ton_unit: TonUnit::Short,
                mass_state: MassState::PayableCommercialDry,
                freight_basis: FreightBasis::FobPlant,
            };
            let err = compare_landed_rates(&delivered, &fob)
                .err()
                .ok_or_else(|| {
                    LogiRefusal::proof_failed("FOB vs Delivered comparison unexpectedly passed")
                })?;
            (FQUARRY_REF_102, FQUARRY_REF_102_EXIT, err)
        }
        "basis-annual-vs-monthly" => {
            let margin = UnitRate::payable_short_delivered(ExactRatio::from_int(4));
            let err = period_cash(
                ExactRatio::from_int(3_000_000),
                PeriodBasis::Annual,
                &margin,
                62_500,
                PeriodBasis::Monthly,
            )
            .err()
            .ok_or_else(|| {
                LogiRefusal::proof_failed("annual fixed + monthly throughput unexpectedly passed")
            })?;
            (FQUARRY_REF_102, FQUARRY_REF_102_EXIT, err)
        }
        "ratio-invalid-or-overflow" => {
            let err_zero = ExactRatio::new(152, 0).err().ok_or_else(|| {
                LogiRefusal::proof_failed("zero denominator unexpectedly succeeded")
            })?;
            let err_overflow = ExactRatio::from_int(i128::MAX)
                .checked_mul(ExactRatio::from_int(2))
                .err()
                .ok_or_else(|| {
                    LogiRefusal::proof_failed("ratio overflow unexpectedly succeeded")
                })?;
            if err_overflow.code != FQUARRY_REF_104
                || err_overflow.exit_code != FQUARRY_REF_104_EXIT
            {
                return Err(LogiRefusal::proof_failed(
                    "ratio overflow returned wrong refusal code",
                ));
            }
            (FQUARRY_REF_104, FQUARRY_REF_104_EXIT, err_zero)
        }
        "mutation-b5-input-swap" => {
            let f06 = fixtures
                .get("ka-agg-06")
                .ok_or_else(|| LogiRefusal::proof_failed("missing ka-agg-06 fixture"))?;
            let dr1_pairs: Vec<(&str, ExactRatio)> = f06
                .rail_components
                .iter()
                .map(|c| (c.name.as_str(), c.rate.amount_usd))
                .collect();
            let dr1_digest = component_list_digest(&dr1_pairs);
            let b5_names = ["b5_c1", "b5_c2", "b5_c3", "b5_c4"];
            if f06.b5_swap_components.len() != 4 {
                return Err(LogiRefusal::proof_failed(
                    "ka-agg-06 missing 4-component B5 swap control",
                ));
            }
            let b5_pairs: Vec<(&str, ExactRatio)> = b5_names
                .iter()
                .copied()
                .zip(f06.b5_swap_components.iter().copied())
                .collect();
            let b5_sum = f06
                .b5_swap_components
                .iter()
                .try_fold(ExactRatio::from_int(0), |acc, &x| acc.checked_add(x))?;
            let b5_digest = component_list_digest(&b5_pairs);
            if b5_sum != ExactRatio::new(152, 5)? {
                return Err(LogiRefusal::proof_failed(
                    "B5 swap decomposition did not sum to $30.40/st",
                ));
            }
            if b5_digest == dr1_digest {
                return Err(LogiRefusal::proof_failed(
                    "B5 swap unexpectedly matched DR1:337 input digest",
                ));
            }
            let err = LogiRefusal::proof_failed(format!(
                "B5:134 input swap ($14.50+$10.50+$3.00+$2.40={b5_sum}) matches $30.40 total but input digest {b5_digest} != pinned DR1:337 digest {dr1_digest} (ADJ-X2-3)"
            ));
            (FQUARRY_REF_439, FQUARRY_REF_439_EXIT, err)
        }
        other => {
            return Err(LogiRefusal::proof_failed(format!(
                "unregistered GATE-LOGI-01 control `{other}`"
            )));
        }
    };

    if actual_err.code != expected_code || actual_err.exit_code != expected_exit {
        return Err(LogiRefusal::proof_failed(format!(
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
        synthetic: bool,
    }
    let payload = CanonicalControlOutput {
        actual_exit: actual_err.exit_code,
        actual_refusal: &actual_err.code,
        control_id,
        cut,
        expected_exit,
        expected_refusal: expected_code,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| LogiRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| LogiRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(LogiControlResult {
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
pub fn gate_logi_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_LOGI_01_MUTATED_CONTROLS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned inputs for `GATE-LOGI-01` (all 7 TOML fixtures plus the DR1 source cut).
pub fn gate_logi_01_pinned_inputs() -> Vec<PinnedInput> {
    let mut out: Vec<PinnedInput> = PINNED_GATE_LOGI_01_FIXTURES
        .iter()
        .map(|&(fid, raw)| PinnedInput {
            name: fid.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect();
    out.push(PinnedInput {
        name: DR1_SOURCE_CUT_NAME.to_string(),
        digest: WireDigest::parse_hex(DR1_SOURCE_CUT_DIGEST)
            .expect("pinned DR1 digest is 64 lowercase hex"),
        provenance: FixtureProvenance::ProtocolControl,
    });
    out
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateLogi01V1`.
///
/// Consumes only `bundle.inputs` (verifying all 7 pinned fixture BLAKE3-256 digests and the
/// pinned DR1 source cut digest) and the trust-root-validated typed `argv`
/// (`--mode deterministic --cut <cut>`), executes all 7 roster cases plus all 6 controls from
/// scratch, and returns their 13 canonical `OutputDigest`s.
pub fn rerun_gate_logi_01_v1(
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
        detail: format!("failed parsing pinned GATE-LOGI-01 fixtures: {e}"),
    })?;
    for &step_id in &GATE_LOGI_01_STEP_IDS {
        let fix = fixtures
            .get(step_id)
            .ok_or_else(|| VerifyFailure::RerunExecutionFailed {
                detail: format!("missing pinned fixture `{step_id}`"),
            })?;
        let matched = inputs
            .iter()
            .any(|inp| inp.name == step_id && inp.digest == fix.raw_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: step_id.to_string(),
                detail: format!(
                    "bundle pinned inputs missing or mismatched digest for `{step_id}` (expected {})",
                    fix.raw_digest
                ),
            });
        }
    }
    let expected_dr1 = WireDigest::parse_hex(DR1_SOURCE_CUT_DIGEST).expect("valid DR1 hex");
    let dr1_matched = inputs
        .iter()
        .any(|inp| inp.name == DR1_SOURCE_CUT_NAME && inp.digest == expected_dr1);
    if !dr1_matched {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: DR1_SOURCE_CUT_NAME.to_string(),
            detail: format!(
                "bundle pinned inputs missing or mismatched DR1 source cut digest (expected {expected_dr1})"
            ),
        });
    }

    let mut outputs =
        Vec::with_capacity(GATE_LOGI_01_STEP_IDS.len() + GATE_LOGI_01_MUTATED_CONTROLS.len());
    for &step_id in &GATE_LOGI_01_STEP_IDS {
        let fix = &fixtures[step_id];
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {e}", fix.case_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    for &ctrl in &GATE_LOGI_01_MUTATED_CONTROLS {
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
