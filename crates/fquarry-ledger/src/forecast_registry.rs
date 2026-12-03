//! Forecast registry, Day-1 exact-byte tape import, chronology resolver, GATE-FCST-03 DOT
//! monitor, and shared inferential-accounting types (BD-020, WP-09, plan §11.4–§11.7).
//!
//! Single canonical owner for:
//! - §11.4 forecast types (`LaneSpec`, `OpportunityRoster`, `ForecastCommitment`,
//!   `ForecastRegistration`, `ResolutionReceipt`, `SpendEntry`, `CalibrationRecord`,
//!   `ForecastInvestigation`, `ClaimFamilyId`, `ClaimFamilySpec`, `SelectionCalibrationSupport`).
//! - §11.7 alarm & monitor specs (`NullScope`, `NullFamilySpec`, `AlarmEventSpec`, `EProcessSpec`).
//! - Exact-binomial null-gate cutoff helper `exact_binomial_cutoff` (`α_j = 1 / [20 * j * (j+1)]`).
//! - Exact-byte import of BD-048 Day-1 forecast tapes into [`CasStore`] with commitment
//!   recomputation, stream length/digest verification, Ed25519 witness verification, and
//!   dual time-inequality checks (`G-FCST-1`, `G-FCST-2`, `ADR-DATA-07`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroU64;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::cas::{CasStore, ExchangeExpectation, ExchangeRef};

pub const FORECAST_LANES_SCHEMA: &str = "fquarry.forecast_lanes.v1";
pub const FORECAST_ROSTER_SCHEMA: &str = "fquarry.forecast_roster.v1";
pub const FORECAST_COMMITMENT_SCHEMA: &str = "fquarry.forecast_commitment.v1";
pub const INTAKE_WITNESS_SCHEMA: &str = "fquarry.forecast_intake_witness.v1";
pub const INTAKE_WITNESS_SIGNING_DOMAIN_TAG: &str = "fquarry.forecast.intake_witness.sig.v1";
pub const COMMITMENT_SIGNING_PURPOSE: &str = "forecast_intake_witness";
pub const CODEC_VERSION: &str = "rfc8785-jcs-v1";
pub const WITNESS_SIGNATURE_ALGORITHM_ED25519: &str = "ed25519";
pub const WITNESS_KEY_PREFIX_ED25519: &str = "ed25519:";
pub const EXPECTED_LANE_IDS: [&str; 5] = [
    "RL-AGG-01",
    "RL-AGG-02",
    "RL-AGG-03",
    "RL-AGG-04",
    "RL-AGG-05",
];

/// Refusal codes from §11.6.
pub const FQUARRY_REF_221: &str = "FQUARRY-REF-221";
pub const FQUARRY_REF_222: &str = "FQUARRY-REF-222";
pub const FQUARRY_REF_223: &str = "FQUARRY-REF-223";
pub const FQUARRY_REF_308: &str = "FQUARRY-REF-308";
pub const FQUARRY_REF_491: &str = "FQUARRY-REF-491";

/// Bounded JSON decode budget for forecast manifests, witnesses, and snapshots.
pub const FORECAST_BUDGET: DecodeBudget =
    DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);

/// Forbidden preimage fields that must stay outside `ForecastCommitment` (§11.4).
pub const FORBIDDEN_PREIMAGE_FIELDS: &[&str] = &[
    "id",
    "forecast_id",
    "commitment_id",
    "witness",
    "intake_witness",
    "witness_id",
    "receipt",
    "receipt_metadata",
    "evidence_cut",
    "evidence_cut_id",
    "inputs",
    "journal_head",
    "signature",
];

// ---------------------------------------------------------------------------
// Typed error with exact §11.6 refusal code, exit code, and remedy next action
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForecastRegistryError {
    code: &'static str,
    exit_code: u8,
    message: Box<str>,
    next_action: Box<str>,
}

impl ForecastRegistryError {
    pub fn baseline_conflict(msg: impl Into<String>, opportunity: &str) -> Self {
        Self {
            code: FQUARRY_REF_221,
            exit_code: 6,
            message: msg.into().into_boxed_str(),
            next_action: format!("fquarry forecast show --opportunity {opportunity}")
                .into_boxed_str(),
        }
    }

    pub fn chronology_or_roster(msg: impl Into<String>, lane: &str) -> Self {
        Self {
            code: FQUARRY_REF_222,
            exit_code: 8,
            message: msg.into().into_boxed_str(),
            next_action: format!("fquarry forecast audit --lane {lane} --show-vintages")
                .into_boxed_str(),
        }
    }

    pub fn promotion_or_coverage_missing(msg: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_223,
            exit_code: 4,
            message: msg.into().into_boxed_str(),
            next_action: "fquarry forecast lanes --show-power".into(),
        }
    }

    pub fn unwitnessed_or_late(msg: impl Into<String>, lane: &str) -> Self {
        Self {
            code: FQUARRY_REF_308,
            exit_code: 8,
            message: msg.into().into_boxed_str(),
            next_action: format!("fquarry forecast due --lane {lane}").into_boxed_str(),
        }
    }

    pub fn wire(msg: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_491,
            exit_code: 8,
            message: msg.into().into_boxed_str(),
            next_action: "fquarry robot-docs refusal FQUARRY-REF-491".into(),
        }
    }

    pub const fn code(&self) -> &'static str {
        self.code
    }

    pub const fn exit_code(&self) -> u8 {
        self.exit_code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn next_action(&self) -> &str {
        &self.next_action
    }
}

impl fmt::Display for ForecastRegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.message
        )
    }
}

impl std::error::Error for ForecastRegistryError {}

impl From<WireError> for ForecastRegistryError {
    fn from(err: WireError) -> Self {
        Self::wire(err.message)
    }
}

impl From<crate::CasError> for ForecastRegistryError {
    fn from(err: crate::CasError) -> Self {
        Self::chronology_or_roster(err.to_string(), "RL-AGG-01")
    }
}

fn digest_blake3(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str())
        .expect("BLAKE3 emits canonical 64-hex digest")
}

// ---------------------------------------------------------------------------
// Shared inferential-accounting & alarm-spec types owned here (§11.4, §11.7)
// ---------------------------------------------------------------------------

/// Lifetime spend key for an inferential claim family (`ADR-FCST-05`, `ADR-GYM-05`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ClaimFamilyId(String);

impl ClaimFamilyId {
    pub fn new(raw: impl Into<String>) -> Result<Self, ForecastRegistryError> {
        let s = raw.into();
        if s.trim().is_empty() || s.len() > 128 || s.chars().any(char::is_whitespace) {
            return Err(ForecastRegistryError::wire(
                "ClaimFamilyId must be a non-empty token <= 128 chars without whitespace",
            ));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Canonical definition of one lifetime inferential claim family (§11.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimFamilySpec {
    pub id: ClaimFamilyId,
    pub definition: String,
    pub selection_scope: String,
    pub composition: String,
    pub expected_roster: String,
}

impl ClaimFamilySpec {
    pub fn to_canonical_jcs(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InferentialDisposition {
    Admitted,
    Abandoned,
    Ineligible,
    Completed,
}

/// Lifetime alpha spend entry keyed by [`ClaimFamilyId`] (§11.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpendEntry {
    pub family: ClaimFamilyId,
    pub index: NonZeroU64,
    pub request: String,
    pub canonical_request: WireDigest,
    pub alpha: ExactRatio,
    pub disposition: InferentialDisposition,
}

/// Monotone registry enforcing `SpendEntry::family` registration and exact `α_j` accounting.
#[derive(Clone, Debug, Default)]
pub struct ClaimFamilyRegistry {
    families: BTreeMap<ClaimFamilyId, ClaimFamilySpec>,
    spends: BTreeMap<ClaimFamilyId, Vec<SpendEntry>>,
}

impl ClaimFamilyRegistry {
    pub fn register_family(&mut self, spec: ClaimFamilySpec) -> Result<WireDigest, ForecastRegistryError> {
        if self.families.contains_key(&spec.id) {
            return Err(ForecastRegistryError::baseline_conflict(
                format!("claim family `{}` already registered", spec.id.as_str()),
                spec.id.as_str(),
            ));
        }
        let (_, d) = spec.to_canonical_jcs()?;
        self.families.insert(spec.id.clone(), spec);
        Ok(d)
    }

    /// Record a [`SpendEntry`], refusing any unregistered [`ClaimFamilyId`] (`FQUARRY-REF-222`,
    /// exit 8) and verifying exact monotone indexing & exact `α_j = 1 / [20 * j * (j + 1)]`.
    pub fn record_spend(&mut self, entry: SpendEntry) -> Result<(), ForecastRegistryError> {
        if !self.families.contains_key(&entry.family) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "SpendEntry references unregistered ClaimFamilyId `{}`",
                    entry.family.as_str()
                ),
                "RL-AGG-04",
            ));
        }
        let expected_alpha = alpha_for_index(entry.index)?;
        if entry.alpha != expected_alpha {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "SpendEntry alpha {} does not match exact α_{} = {}",
                    entry.alpha, entry.index, expected_alpha
                ),
                "RL-AGG-04",
            ));
        }
        let log = self.spends.entry(entry.family.clone()).or_default();
        let next_idx = (log.len() as u64) + 1;
        if entry.index.get() != next_idx {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "SpendEntry index {} out of sequence (expected {}) for family `{}`",
                    entry.index,
                    next_idx,
                    entry.family.as_str()
                ),
                "RL-AGG-04",
            ));
        }
        log.push(entry);
        Ok(())
    }

    pub fn spends_for(&self, family: &ClaimFamilyId) -> &[SpendEntry] {
        self.spends.get(family).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// Seven-field verbatim selected-cohort calibration support (§11.4 DESIGN; single workspace owner).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionCalibrationSupport {
    pub selection_rule: String,
    pub benefit_band: String,
    pub binding_constraints: String,
    pub protected_strata: String,
    pub tail: String,
    pub width_control: String,
    pub evaluation: String,
}

impl SelectionCalibrationSupport {
    pub fn to_canonical_jcs(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationEligibility {
    Eligible,
    Conditional,
    Pending,
    Ineligible,
}

/// Calibration record binding full-roster and selected-cohort summaries (§11.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalibrationRecord {
    pub segment: String,
    pub score: String,
    pub roster: String,
    pub results: String,
    pub selection: String,
    pub full_roster: String,
    pub selected_cohort: String,
    pub by_stratum: String,
    pub dependence: String,
    pub eligibility: CalibrationEligibility,
}

/// Registry enforcing that every `CalibrationRecord.selection` references a registered
/// [`SelectionCalibrationSupport`] record.
#[derive(Clone, Debug, Default)]
pub struct CalibrationRegistry {
    supports: BTreeMap<String, SelectionCalibrationSupport>,
    records: Vec<CalibrationRecord>,
}

impl CalibrationRegistry {
    pub fn register_support(
        &mut self,
        support_ref: impl Into<String>,
        support: SelectionCalibrationSupport,
    ) -> Result<WireDigest, ForecastRegistryError> {
        let key = support_ref.into();
        let (_, d) = support.to_canonical_jcs()?;
        self.supports.insert(key, support);
        Ok(d)
    }

    pub fn record_calibration(
        &mut self,
        record: CalibrationRecord,
    ) -> Result<(), ForecastRegistryError> {
        if !self.supports.contains_key(&record.selection) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "CalibrationRecord.selection references unregistered support `{}`",
                    record.selection
                ),
                "RL-AGG-04",
            ));
        }
        self.records.push(record);
        Ok(())
    }

    pub fn records(&self) -> &[CalibrationRecord] {
        &self.records
    }
}

/// Scope of a null-family validation claim (§11.7 verbatim variants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NullScope {
    AverageUnderGenerator,
    UniformOverRegisteredRegimes,
    UniformOverNullFamily,
}

/// Verbatim §11.7 `NullFamilySpec` (owned here; consumed by BD-039, BD-050, BD-037.01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NullFamilySpec {
    pub hypothesis: String,
    pub domain: String,
    pub scope: NullScope,
    pub regime_roster: Option<String>,
    pub generator: Option<String>,
    pub dependence: String,
    pub proof: String,
}

impl NullFamilySpec {
    pub fn to_canonical_jcs(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

/// Verbatim §11.7 `AlarmEventSpec` (probability bound carried as exact reduced ratio).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AlarmEventSpec {
    pub null: String,
    pub filtration: String,
    pub horizon: String,
    pub stopping: String,
    pub event: String,
    pub bound: ExactRatio,
    pub updates: String,
    pub sequential: Option<String>,
}

impl AlarmEventSpec {
    pub fn to_canonical_jcs(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

/// Verbatim §11.7 `EProcessSpec`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EProcessSpec {
    pub alarm: String,
    pub construction: String,
    pub predictable_parameters: String,
    pub stopped_expectation_proof: String,
}

impl EProcessSpec {
    pub fn to_canonical_jcs(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

/// Exact lifetime alpha increment `α_j = 0.05 / [j * (j + 1)] = 1 / [20 * j * (j + 1)]`.
///
/// Exact values: `j = 1 -> 1/40`, `j = 2 -> 1/120`, `j = 3 -> 1/240`, ...
pub fn alpha_for_index(j: NonZeroU64) -> Result<ExactRatio, ForecastRegistryError> {
    let j_u128 = u128::from(j.get());
    let den = 20u128
        .checked_mul(j_u128)
        .and_then(|v| v.checked_mul(j_u128 + 1))
        .ok_or_else(|| ForecastRegistryError::wire("alpha_for_index denominator overflow"))?;
    Ok(ExactRatio::reduced(1, den)?)
}

/// Exact lower-tail binomial cumulative probability `P(Bin(n, p) <= k)` computed via
/// log-space PMF recurrence with Kahan compensated summation.
pub fn binomial_cdf(n: u64, p_bad: ExactRatio, k: u64) -> Result<f64, ForecastRegistryError> {
    if p_bad.num() <= 0 || p_bad.num() as u128 >= p_bad.den() {
        return Err(ForecastRegistryError::wire(
            "p_bad must satisfy 0 < p_bad < 1",
        ));
    }
    if k >= n {
        return Ok(1.0);
    }
    let p = (p_bad.num() as f64) / (p_bad.den() as f64);
    let q = 1.0 - p;
    let ln_p = p.ln();
    let ln_q = q.ln();

    let mut ln_pmf = (n as f64) * ln_q;
    let mut sum = ln_pmf.exp();
    let mut c = 0.0_f64;
    for i in 0..k {
        ln_pmf += ((n - i) as f64).ln() - ((i + 1) as f64).ln() + ln_p - ln_q;
        let term = ln_pmf.exp();
        let y = term - c;
        let t = sum + y;
        c = (t - sum) - y;
        sum = t;
    }
    Ok(sum.min(1.0))
}

/// Exact-binomial cutoff helper (§11.4, §11.7): returns `(a_j, α_j)` where `a_j` is the
/// largest integer with `P(Bin(n, p_bad) <= a_j) <= α_j` and `α_j = 1 / [20 * j * (j + 1)]`.
///
/// Known answers:
/// - `n = 2000, p_bad = 5/100`: `j = 1 -> (80, 1/40)`, `j = 2 -> (76, 1/120)`.
/// - `n = 2000, p_bad = 7/100`: `j = 1 -> (117, 1/40)`, `j = 2 -> (112, 1/120)`.
pub fn exact_binomial_cutoff(
    n: u64,
    p_bad: ExactRatio,
    j: NonZeroU64,
) -> Result<(u64, ExactRatio), ForecastRegistryError> {
    if n == 0 {
        return Err(ForecastRegistryError::wire(
            "exact_binomial_cutoff requires n > 0",
        ));
    }
    if p_bad.num() <= 0 || p_bad.num() as u128 >= p_bad.den() {
        return Err(ForecastRegistryError::wire(
            "exact_binomial_cutoff requires 0 < p_bad < 1",
        ));
    }
    let alpha = alpha_for_index(j)?;
    let alpha_f = (alpha.num() as f64) / (alpha.den() as f64);

    let p = (p_bad.num() as f64) / (p_bad.den() as f64);
    let q = 1.0 - p;
    let ln_p = p.ln();
    let ln_q = q.ln();

    let mut ln_pmf = (n as f64) * ln_q;
    let mut sum = ln_pmf.exp();
    let mut c = 0.0_f64;
    let mut best: Option<u64> = if sum <= alpha_f { Some(0) } else { None };

    for i in 0..n {
        ln_pmf += ((n - i) as f64).ln() - ((i + 1) as f64).ln() + ln_p - ln_q;
        let term = ln_pmf.exp();
        let y = term - c;
        let t = sum + y;
        c = (t - sum) - y;
        sum = t;
        if sum <= alpha_f {
            best = Some(i + 1);
        } else if best.is_some() {
            break;
        }
    }

    let cutoff = best.ok_or_else(|| {
        ForecastRegistryError::promotion_or_coverage_missing(
            "no non-negative binomial alarm cutoff satisfies α_j",
        )
    })?;
    Ok((cutoff, alpha))
}

/// GATE-FCST-03 DOT effective observations `n_eff(T) = T * m / [1 + (m - 1) * rho]` (§11.7).
pub fn dot_effective_observations(months: u64, items_per_month: u64, icc_rho: f64) -> f64 {
    if months == 0 || items_per_month == 0 {
        return 0.0;
    }
    let t = months as f64;
    let m = items_per_month as f64;
    (t * m) / (1.0 + (m - 1.0) * icc_rho)
}

/// Minimum monthly items required to achieve `target_eff` effective observations over `months`
/// at within-month ICC `icc_rho` (`ceil(341 * 0.95 / (24 - 341 * 0.05)) = 47`).
pub fn dot_min_monthly_items(target_eff: f64, months: u64, icc_rho: f64) -> Option<u64> {
    let denom = (months as f64) - target_eff * icc_rho;
    if denom <= 0.0 {
        return None;
    }
    let m = (target_eff * (1.0 - icc_rho) / denom).ceil();
    if m.is_finite() && m >= 0.0 {
        Some(m as u64)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Core §11.4 forecast registry types (byte-compatible with BD-048 Day-1 tape)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasurandFamily {
    World,
    Contract,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneSpec {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub source_group: String,
    pub measurand_family: MeasurandFamily,
    pub role: String,
    pub target: String,
    pub unit: String,
    pub cutoff_strict_foresight: String,
    pub cutoff_registered_nowcast: String,
    pub vintage_rule: String,
    pub missingness_policy: String,
    pub claim_limit: String,
    pub power_status: String,
    pub power_sensitivity: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LeadClass {
    StrictForesight,
    RegisteredNowcast,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenScoringBaseline {
    pub baseline_id: String,
    pub scoring_rule: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityRow {
    pub opportunity: String,
    pub lane: String,
    pub publisher: String,
    pub series: String,
    pub period: String,
    pub support: String,
    pub publisher_unit: String,
    pub outcome_vintage: String,
    pub coverage: String,
    pub missingness_policy: String,
    pub scoring_baseline: FrozenScoringBaseline,
    pub lead_class: LeadClass,
    pub intake_deadline_ns: PosixNanos,
    pub earliest_disclosure_lower_bound_ns: Option<PosixNanos>,
    pub resolver: String,
    pub due: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityRoster {
    pub schema: String,
    pub roster_id: String,
    pub roster_principal: String,
    pub lanes_file_digest: WireDigest,
    pub synthetic: bool,
    pub rows: Vec<OpportunityRow>,
}

impl OpportunityRoster {
    pub fn validate(&self) -> Result<(), ForecastRegistryError> {
        if self.schema != FORECAST_ROSTER_SCHEMA {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "unexpected roster schema `{}`, expected `{FORECAST_ROSTER_SCHEMA}`",
                    self.schema
                ),
                "RL-AGG-01",
            ));
        }
        if self.roster_id.trim().is_empty() || self.roster_principal.trim().is_empty() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "roster_id and roster_principal must be non-empty",
                "RL-AGG-01",
            ));
        }
        if self.rows.is_empty() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "opportunity roster must be nonempty (GATE-FCST-01)",
                "RL-AGG-01",
            ));
        }
        let mut seen = BTreeSet::new();
        for row in &self.rows {
            if !seen.insert(row.opportunity.as_str()) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("duplicate opportunity `{}` in roster", row.opportunity),
                    &row.lane,
                ));
            }
            if !EXPECTED_LANE_IDS.contains(&row.lane.as_str()) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unregistered lane `{}` in roster", row.lane),
                    "RL-AGG-01",
                ));
            }
        }
        Ok(())
    }

    pub fn row_by_id(&self, opportunity: &str) -> Option<&OpportunityRow> {
        self.rows.iter().find(|r| r.opportunity == opportunity)
    }

    pub fn canonical_bytes_and_digest(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        self.validate()?;
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamRole {
    Distribution,
    Baseline,
    AsOfInputs,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByteManifestDigest {
    pub role: StreamRole,
    pub byte_len: u64,
    pub blake3: WireDigest,
}

impl ByteManifestDigest {
    pub fn from_bytes(role: StreamRole, bytes: &[u8]) -> Self {
        Self {
            role,
            byte_len: bytes.len() as u64,
            blake3: digest_blake3(bytes),
        }
    }

    pub fn verify_bytes(&self, expected_role: StreamRole, bytes: &[u8], lane: &str) -> Result<(), ForecastRegistryError> {
        if self.role != expected_role {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "stream role mismatch: expected {:?}, got {:?}",
                    expected_role, self.role
                ),
                lane,
            ));
        }
        if bytes.len() as u64 != self.byte_len {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "pinned {:?} stream byte_len mismatch: expected {}, got {}",
                    expected_role,
                    self.byte_len,
                    bytes.len()
                ),
                lane,
            ));
        }
        let actual = digest_blake3(bytes);
        if actual != self.blake3 {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "pinned {:?} stream BLAKE3 digest mismatch: expected {}, got {}",
                    expected_role, self.blake3, actual
                ),
                lane,
            ));
        }
        Ok(())
    }
}

/// External availability bounds on when inputs/disclosures could be known (§9, §11.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalAvailabilityBound {
    pub lower_bound_ns: Option<PosixNanos>,
    pub upper_bound_ns: Option<PosixNanos>,
}

impl ExternalAvailabilityBound {
    pub fn validate(&self, lane: &str) -> Result<(), ForecastRegistryError> {
        if let (Some(lo), Some(hi)) = (self.lower_bound_ns, self.upper_bound_ns)
            && lo.as_nanos() > hi.as_nanos()
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                "availability bound inverted: lower > upper",
                lane,
            ));
        }
        Ok(())
    }
}

/// Verbatim §11.4 / BD-048 canonical pre-witness `ForecastCommitment`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastCommitment {
    pub schema: String,
    pub roster_digest: WireDigest,
    pub opportunity: String,
    pub author: String,
    pub lane: String,
    pub segment: String,
    pub lead_class: LeadClass,
    pub unit: String,
    pub target_vintage: String,
    pub model: WireDigest,
    pub distribution_manifest: ByteManifestDigest,
    pub baseline: String,
    pub baseline_manifest: ByteManifestDigest,
    pub input_manifest: ByteManifestDigest,
    pub valid_at: PosixNanos,
    pub known_at: ExternalAvailabilityBound,
    pub resolver: String,
}

impl ForecastCommitment {
    pub fn canonical_bytes_and_digest(&self) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        if self.schema != FORECAST_COMMITMENT_SCHEMA {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unexpected commitment schema `{}`", self.schema),
                &self.lane,
            ));
        }
        if !EXPECTED_LANE_IDS.contains(&self.lane.as_str()) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unregistered lane `{}`", self.lane),
                "RL-AGG-01",
            ));
        }
        self.known_at.validate(&self.lane)?;
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }

    pub fn verify_pinned_streams(
        &self,
        distribution_bytes: &[u8],
        baseline_bytes: &[u8],
        input_bytes: &[u8],
    ) -> Result<(), ForecastRegistryError> {
        self.distribution_manifest
            .verify_bytes(StreamRole::Distribution, distribution_bytes, &self.lane)?;
        self.baseline_manifest
            .verify_bytes(StreamRole::Baseline, baseline_bytes, &self.lane)?;
        self.input_manifest
            .verify_bytes(StreamRole::AsOfInputs, input_bytes, &self.lane)?;
        Ok(())
    }
}

/// Strictly decode raw JSON bytes into a [`ForecastCommitment`], rejecting forbidden
/// post-witness fields (`id`, `witness`, `evidence_cut_id`, etc.) and recomputing its
/// RFC 8785 JCS UTF-8 canonical bytes and 32-byte BLAKE3 digest.
pub fn decode_commitment_strict(
    raw: &[u8],
) -> Result<(ForecastCommitment, Vec<u8>, WireDigest), ForecastRegistryError> {
    let jcs = canonicalize_jcs(raw, FORECAST_BUDGET)?;
    let val: serde_json::Value = serde_json::from_slice(&jcs)
        .map_err(|e| ForecastRegistryError::wire(format!("invalid commitment JSON: {e}")))?;
    if let Some(forbidden) = find_forbidden_field(&val) {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!("forbidden field `{forbidden}` inside ForecastCommitment preimage"),
            "RL-AGG-01",
        ));
    }
    let (commitment, _): (ForecastCommitment, _) = from_strict_json(&jcs, FORECAST_BUDGET)?;
    let (canonical, digest) = commitment.canonical_bytes_and_digest()?;
    Ok((commitment, canonical, digest))
}

fn find_forbidden_field(v: &serde_json::Value) -> Option<&str> {
    match v {
        serde_json::Value::Object(map) => {
            for (k, child) in map {
                if FORBIDDEN_PREIMAGE_FIELDS.contains(&k.as_str()) {
                    return Some(k.as_str());
                }
                if let Some(hit) = find_forbidden_field(child) {
                    return Some(hit);
                }
            }
            None
        }
        serde_json::Value::Array(items) => items.iter().find_map(find_forbidden_field),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeProofSource {
    IndependentWitness,
    HostClock,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessSignature {
    pub algorithm: String,
    pub signature_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessTrustConfig {
    pub trust_root_id: String,
    pub witness_principal: String,
    pub verification_endpoint_or_key: String,
    pub synthetic_fixture_only: bool,
}

/// Externally supplied intake witness record kept strictly outside `ForecastCommitment`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeWitnessRecord {
    pub witness_id: String,
    pub witness_principal: String,
    pub trust_root_id: String,
    pub commitment_digest: WireDigest,
    pub purpose: String,
    pub time_proof_source: TimeProofSource,
    pub upper_time_bound_ns: Option<PosixNanos>,
    pub proof_digest: WireDigest,
    pub signature: Option<WitnessSignature>,
}

impl IntakeWitnessRecord {
    /// Byte-identical signing preimage matching BD-048 `xtask::forecast_day1::witness_signing_preimage`.
    pub fn signing_preimage(&self) -> Result<Vec<u8>, ForecastRegistryError> {
        #[derive(Serialize)]
        struct Body<'a> {
            witness_id: &'a str,
            witness_principal: &'a str,
            trust_root_id: &'a str,
            commitment_digest: &'a WireDigest,
            purpose: &'a str,
            time_proof_source: TimeProofSource,
            upper_time_bound_ns: Option<PosixNanos>,
            proof_digest: &'a WireDigest,
        }
        #[derive(Serialize)]
        struct Payload<'a> {
            codec: &'static str,
            schema: &'static str,
            purpose: &'static str,
            body: Body<'a>,
        }
        let payload = Payload {
            codec: CODEC_VERSION,
            schema: INTAKE_WITNESS_SCHEMA,
            purpose: COMMITMENT_SIGNING_PURPOSE,
            body: Body {
                witness_id: &self.witness_id,
                witness_principal: &self.witness_principal,
                trust_root_id: &self.trust_root_id,
                commitment_digest: &self.commitment_digest,
                purpose: &self.purpose,
                time_proof_source: self.time_proof_source,
                upper_time_bound_ns: self.upper_time_bound_ns,
                proof_digest: &self.proof_digest,
            },
        };
        let jcs = to_jcs_bytes(&payload, FORECAST_BUDGET)?;
        let tag = INTAKE_WITNESS_SIGNING_DOMAIN_TAG.as_bytes();
        let mut out = Vec::with_capacity(8 + tag.len() + jcs.len());
        out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(&jcs);
        Ok(out)
    }

    /// Verify this witness against the independently provisioned trust root (`OPEN-FCST-1`).
    pub fn verify_against_trust_root(
        &self,
        trust: &WitnessTrustConfig,
        expected_commitment_digest: &WireDigest,
        author: &str,
        allow_synthetic: bool,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        if trust.synthetic_fixture_only && !allow_synthetic {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "synthetic fixture trust root cannot verify a live capture",
                lane,
            ));
        }
        if self.trust_root_id != trust.trust_root_id
            || self.witness_principal != trust.witness_principal
        {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "witness principal or trust_root_id does not match trust root",
                lane,
            ));
        }
        if self.witness_principal == author {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "witness principal cannot equal forecast author",
                lane,
            ));
        }
        if self.purpose != COMMITMENT_SIGNING_PURPOSE {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!("unexpected witness purpose `{}`", self.purpose),
                lane,
            ));
        }
        if self.time_proof_source != TimeProofSource::IndependentWitness {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "host-clock timestamp cannot satisfy independent witness proof (E136)",
                lane,
            ));
        }
        if &self.commitment_digest != expected_commitment_digest {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "witness commitment_digest {} does not match recomputed commitment {}",
                    self.commitment_digest, expected_commitment_digest
                ),
                lane,
            ));
        }
        if !trust.synthetic_fixture_only {
            let vk = parse_ed25519_key(&trust.verification_endpoint_or_key, lane)?;
            let sig_meta = self.signature.as_ref().ok_or_else(|| {
                ForecastRegistryError::unwitnessed_or_late(
                    "live witness record is missing Ed25519 signature",
                    lane,
                )
            })?;
            if sig_meta.algorithm != WITNESS_SIGNATURE_ALGORITHM_ED25519 {
                return Err(ForecastRegistryError::unwitnessed_or_late(
                    format!("unsupported witness signature algorithm `{}`", sig_meta.algorithm),
                    lane,
                ));
            }
            let sig_bytes = decode_hex_array::<64>(&sig_meta.signature_hex).ok_or_else(|| {
                ForecastRegistryError::unwitnessed_or_late(
                    "witness signature_hex must be 128 lowercase hex chars",
                    lane,
                )
            })?;
            let sig = Signature::from_bytes(&sig_bytes);
            let preimage = self.signing_preimage()?;
            vk.verify_strict(&preimage, &sig).map_err(|_| {
                ForecastRegistryError::unwitnessed_or_late(
                    "Ed25519 witness signature verification failed",
                    lane,
                )
            })?;
        }
        Ok(())
    }
}

fn parse_ed25519_key(s: &str, lane: &str) -> Result<VerifyingKey, ForecastRegistryError> {
    let hex = s.strip_prefix(WITNESS_KEY_PREFIX_ED25519).ok_or_else(|| {
        ForecastRegistryError::unwitnessed_or_late(
            "verification key must begin with `ed25519:`",
            lane,
        )
    })?;
    let bytes = decode_hex_array::<32>(hex).ok_or_else(|| {
        ForecastRegistryError::unwitnessed_or_late(
            "Ed25519 verification key must be 64 lowercase hex chars",
            lane,
        )
    })?;
    let key = VerifyingKey::from_bytes(&bytes).map_err(|e| {
        ForecastRegistryError::unwitnessed_or_late(format!("invalid Ed25519 key: {e}"), lane)
    })?;
    if key.is_weak() {
        return Err(ForecastRegistryError::unwitnessed_or_late(
            "weak Ed25519 small-order key rejected",
            lane,
        ));
    }
    Ok(key)
}

fn decode_hex_array<const N: usize>(hex: &str) -> Option<[u8; N]> {
    let raw = hex.as_bytes();
    if raw.len() != 2 * N {
        return None;
    }
    let mut out = [0u8; N];
    for i in 0..N {
        let hi = hex_nibble(raw[2 * i])?;
        let lo = hex_nibble(raw[2 * i + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// Complete imported registration binding `EvidenceCutId` at the import head (§11.4 verbatim).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastRegistration {
    pub id: String,
    pub opportunity: String,
    pub author: String,
    pub lane: String,
    pub segment: String,
    pub lead_class: LeadClass,
    pub unit: String,
    pub target_vintage: String,
    pub model: WireDigest,
    pub distribution: WireDigest,
    pub baseline: String,
    pub inputs: EvidenceCutId,
    pub resolver: String,
    pub commitment: WireDigest,
    pub witness: String,
    pub witness_upper_bound_ns: PosixNanos,
    pub known_at: ExternalAvailabilityBound,
    pub cas_commitment_ref: WireDigest,
    pub cas_distribution_ref: WireDigest,
    pub cas_baseline_ref: WireDigest,
    pub cas_inputs_ref: WireDigest,
    pub cas_witness_ref: WireDigest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityDisposition {
    Declined,
    Missing,
    Late,
    Suppressed,
    OutOfFrame,
    Pending,
    Retrospective,
    Unresolved,
    Resolved,
}

impl OpportunityDisposition {
    pub const fn is_closed_for_due_row(self) -> bool {
        matches!(
            self,
            Self::Resolved
                | Self::Declined
                | Self::Missing
                | Self::Late
                | Self::Suppressed
                | Self::OutOfFrame
                | Self::Retrospective
                | Self::Unresolved
        )
    }
}

/// Verbatim §11.4 `ResolutionReceipt` retaining the actual edition and exact score metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolutionReceipt {
    pub opportunity: String,
    pub edition: String,
    pub artifact: WireDigest,
    pub cell: String,
    pub publication: String,
    pub closure: OpportunityDisposition,
    pub scored: bool,
    pub forecast_value_scaled: Option<i128>,
    pub baseline_value_scaled: Option<i128>,
    pub actual_value_scaled: Option<i128>,
    pub abs_error_forecast_scaled: Option<u128>,
    pub abs_error_baseline_scaled: Option<u128>,
}

/// Recorded investigation opened when a monitor alarm fires (`ADR-FCST-04`, §11.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastInvestigation {
    pub investigation_id: String,
    pub lane: String,
    pub segment: String,
    pub alarm_event_ref: String,
    pub opened_at_cut: EvidenceCutId,
    pub preserve_prior_alarm: bool,
    pub fresh_prospective_segment: String,
    pub summary: String,
}

// ---------------------------------------------------------------------------
// Exact-byte Day-1 tape import into CAS + chronology & resolution engine
// ---------------------------------------------------------------------------

/// Raw Day-1 commitment bundle to import byte-for-byte into CAS.
#[derive(Clone, Debug)]
pub struct RawTapeEntry {
    pub commitment_raw_bytes: Vec<u8>,
    pub distribution_bytes: Vec<u8>,
    pub baseline_bytes: Vec<u8>,
    pub input_bytes: Vec<u8>,
    pub witness_raw_bytes: Vec<u8>,
}

/// Complete Day-1 tape input to [`import_day1_tape_into_cas`].
#[derive(Clone, Debug)]
pub struct RawDay1Tape {
    pub roster_raw_bytes: Vec<u8>,
    pub entries: Vec<RawTapeEntry>,
    pub explicit_dispositions: BTreeMap<String, OpportunityDisposition>,
    pub is_original_capture: bool,
}

/// Outcome of importing a Day-1 tape into [`CasStore`].
#[derive(Clone, Debug)]
pub struct ImportedForecastTape {
    pub roster: OpportunityRoster,
    pub roster_digest: WireDigest,
    pub roster_cas_ref: ExchangeRef,
    pub evidence_cut: EvidenceCutId,
    pub is_original_capture: bool,
    pub registrations: BTreeMap<String, ForecastRegistration>,
    pub dispositions: BTreeMap<String, OpportunityDisposition>,
}

/// Import a BD-048 Day-1 forecast tape byte-for-byte into `cas` (§11.4, GATE-FCST-01):
///
/// 1. Validates and persists the exact raw roster bytes in CAS.
/// 2. For every entry:
///    - Recomputes `ForecastCommitment` from RFC 8785 JCS UTF-8 canonical bytes;
///    - Checks every pinned stream's byte length and BLAKE3 digest BEFORE chronology;
///    - Verifies the unchanged `IntakeWitnessRecord` against `trust` BEFORE chronology;
///    - Retains all original byte streams verbatim in CAS;
///    - Checks roster alignment (segment/lane/lead_class/unit/target_vintage/resolver -> 222,
///      baseline -> 221);
///    - Checks chronology: `witness_upper < intake_deadline` (N1 -> 308),
///      `witness_upper < earliest_disclosure_lower` when known (N5 -> 222),
///      `known_at.upper <= witness_upper` (N7 future ancestor -> 222);
///    - Only AFTER all checks pass, attaches `evidence_cut` at the import head!
pub fn import_day1_tape_into_cas(
    cas: &CasStore,
    tape: &RawDay1Tape,
    trust: &WitnessTrustConfig,
    evidence_cut: &EvidenceCutId,
    baseline_override: Option<&str>,
) -> Result<ImportedForecastTape, ForecastRegistryError> {
    let roster_jcs = canonicalize_jcs(&tape.roster_raw_bytes, FORECAST_BUDGET)?;
    let (roster, _): (OpportunityRoster, _) = from_strict_json(&roster_jcs, FORECAST_BUDGET)?;
    let (_, roster_digest) = roster.canonical_bytes_and_digest()?;

    let roster_exp = ExchangeExpectation::new(
        "forecast_day1_roster",
        evidence_cut,
        ExpectedParent::Genesis,
        "bd020-importer",
        "public-monitor-lane",
        BodyEncoding::Opaque,
    )?;
    let roster_manifest = roster_exp.manifest_for(&tape.roster_raw_bytes)?;
    let roster_cas_ref = cas.put_exchange(&tape.roster_raw_bytes, &roster_manifest, &roster_exp)?;

    let mut registrations = BTreeMap::new();
    let mut dispositions = tape.explicit_dispositions.clone();

    for entry in &tape.entries {
        // 1. Recompute commitment digest from raw canonical manifest BEFORE chronology.
        let (commitment, _canonical_bytes, commitment_digest) =
            decode_commitment_strict(&entry.commitment_raw_bytes)?;

        // 2. Check all three pinned byte-stream lengths & BLAKE3 digests BEFORE chronology.
        commitment.verify_pinned_streams(
            &entry.distribution_bytes,
            &entry.baseline_bytes,
            &entry.input_bytes,
        )?;

        // 3. Strictly decode and verify the unchanged witness BEFORE chronology.
        let witness_jcs = canonicalize_jcs(&entry.witness_raw_bytes, FORECAST_BUDGET)?;
        let (witness, _): (IntakeWitnessRecord, _) =
            from_strict_json(&witness_jcs, FORECAST_BUDGET)?;
        witness.verify_against_trust_root(
            trust,
            &commitment_digest,
            &commitment.author,
            roster.synthetic,
            &commitment.lane,
        )?;

        // 4. Verify opportunity roster fields & frozen baseline (221 on baseline conflict!).
        if commitment.roster_digest != roster_digest {
            return Err(ForecastRegistryError::chronology_or_roster(
                "commitment roster_digest does not match imported roster",
                &commitment.lane,
            ));
        }
        if commitment.author == roster.roster_principal {
            return Err(ForecastRegistryError::chronology_or_roster(
                "forecast author cannot equal independent roster principal",
                &commitment.lane,
            ));
        }
        let row = roster.row_by_id(&commitment.opportunity).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "opportunity `{}` not found in frozen roster",
                    commitment.opportunity
                ),
                &commitment.lane,
            )
        })?;
        let effective_baseline = baseline_override.unwrap_or(&commitment.baseline);
        if effective_baseline != row.scoring_baseline.baseline_id
            || commitment.baseline != row.scoring_baseline.baseline_id
        {
            return Err(ForecastRegistryError::baseline_conflict(
                format!(
                    "scoring baseline `{effective_baseline}` conflicts with frozen baseline `{}`",
                    row.scoring_baseline.baseline_id
                ),
                &commitment.opportunity,
            ));
        }
        if commitment.lane != row.lane
            || commitment.lead_class != row.lead_class
            || commitment.unit != row.publisher_unit
            || commitment.target_vintage != row.outcome_vintage
            || commitment.resolver != row.resolver
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "commitment fields (lane/lead_class/unit/target_vintage/resolver) diverge from frozen opportunity `{}`",
                    commitment.opportunity
                ),
                &row.lane,
            ));
        }

        // 5. Chronology checks (N1 late intake -> 308; N5 early disclosure -> 222; N7 future ancestor -> 222).
        let witness_upper = witness.upper_time_bound_ns.ok_or_else(|| {
            ForecastRegistryError::unwitnessed_or_late(
                "witness record missing upper_time_bound_ns",
                &commitment.lane,
            )
        })?;
        if witness_upper.as_nanos() >= row.intake_deadline_ns.as_nanos() {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "late intake (N1): witness upper bound {} >= deadline {}",
                    witness_upper.as_nanos(),
                    row.intake_deadline_ns.as_nanos()
                ),
                &commitment.lane,
            ));
        }
        if let Some(disc_lo) = row.earliest_disclosure_lower_bound_ns
            && witness_upper.as_nanos() >= disc_lo.as_nanos()
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "early publication (N5): earliest disclosure lower bound {} <= witness upper {}",
                    disc_lo.as_nanos(),
                    witness_upper.as_nanos()
                ),
                &commitment.lane,
            ));
        }
        if let Some(known_hi) = commitment.known_at.upper_bound_ns
            && known_hi.as_nanos() > witness_upper.as_nanos()
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "future ancestor (N7): input known_at upper {} > witness upper {}",
                    known_hi.as_nanos(),
                    witness_upper.as_nanos()
                ),
                &commitment.lane,
            ));
        }

        // 6. Retain all original raw byte streams verbatim in CAS.
        let put_raw = |purpose: &str, raw: &[u8]| -> Result<WireDigest, ForecastRegistryError> {
            let exp = ExchangeExpectation::new(
                purpose,
                evidence_cut,
                ExpectedParent::Head(roster_cas_ref.digest().clone()),
                "bd020-importer",
                "public-monitor-lane",
                BodyEncoding::Opaque,
            )?;
            let manifest = exp.manifest_for(raw)?;
            let r = cas.put_exchange(raw, &manifest, &exp)?;
            Ok(r.digest().clone())
        };
        let cas_commitment_ref = put_raw("forecast_commitment_raw", &entry.commitment_raw_bytes)?;
        let cas_distribution_ref = put_raw("forecast_distribution_raw", &entry.distribution_bytes)?;
        let cas_baseline_ref = put_raw("forecast_baseline_raw", &entry.baseline_bytes)?;
        let cas_inputs_ref = put_raw("forecast_inputs_raw", &entry.input_bytes)?;
        let cas_witness_ref = put_raw("forecast_witness_raw", &entry.witness_raw_bytes)?;

        // 7. Attach EvidenceCutId ONLY after commitment, stream, witness, and chronology checks pass.
        let reg = ForecastRegistration {
            id: format!("fcst.{}", &commitment_digest.as_str()[..16]),
            opportunity: commitment.opportunity.clone(),
            author: commitment.author.clone(),
            lane: commitment.lane.clone(),
            segment: commitment.segment.clone(),
            lead_class: commitment.lead_class,
            unit: commitment.unit.clone(),
            target_vintage: commitment.target_vintage.clone(),
            model: commitment.model.clone(),
            distribution: commitment.distribution_manifest.blake3.clone(),
            baseline: commitment.baseline.clone(),
            inputs: evidence_cut.clone(),
            resolver: commitment.resolver.clone(),
            commitment: commitment_digest,
            witness: witness.witness_id.clone(),
            witness_upper_bound_ns: witness_upper,
            known_at: commitment.known_at,
            cas_commitment_ref,
            cas_distribution_ref,
            cas_baseline_ref,
            cas_inputs_ref,
            cas_witness_ref,
        };
        if registrations.contains_key(&commitment.opportunity) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "duplicate commitment entry for opportunity `{}` in Day-1 tape",
                    commitment.opportunity
                ),
                &commitment.lane,
            ));
        }
        dispositions
            .entry(commitment.opportunity.clone())
            .or_insert(OpportunityDisposition::Pending);
        registrations.insert(commitment.opportunity, reg);
    }

    Ok(ImportedForecastTape {
        roster,
        roster_digest,
        roster_cas_ref,
        evidence_cut: evidence_cut.clone(),
        is_original_capture: tape.is_original_capture,
        registrations,
        dispositions,
    })
}

/// Pinned mirror snapshot outcome offered to the §11 resolver (`ADR-DATA-07`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorSnapshotOutcome {
    pub opportunity: String,
    pub lane: String,
    pub edition: String,
    pub artifact_digest: WireDigest,
    pub cell: String,
    pub publication_witness_id: String,
    pub earliest_disclosure_lower_bound_ns: Option<PosixNanos>,
    pub first_print_available: bool,
    pub actual_value_scaled: Option<i128>,
    pub forecast_value_scaled: Option<i128>,
    pub baseline_value_scaled: Option<i128>,
    /// Optional latest ancestor availability timestamp inside the snapshot's input graph.
    pub input_ancestor_upper_bound_ns: Option<PosixNanos>,
}

/// Pure dual time-inequality check: returns `true` iff `witness_upper < deadline` AND
/// `witness_upper < earliest_disclosure_lower`.
pub fn dual_chronology_eligible(
    witness_upper_ns: i128,
    intake_deadline_ns: i128,
    earliest_disclosure_lower_ns: Option<i128>,
) -> bool {
    let Some(disc_lo) = earliest_disclosure_lower_ns else {
        return false;
    };
    witness_upper_ns < intake_deadline_ns && witness_upper_ns < disc_lo
}

/// Resolve an imported forecast registration against an archived mirror snapshot (`ADR-DATA-07`).
///
/// - Enforces N5 (early publication -> `222`), N6 (wrong revision/edition -> `222`),
///   N7 (future ancestor -> `222`), and N8 (missing first print -> `Unresolved`, score withheld!).
/// - Retains the actual edition in [`ResolutionReceipt`] and never lets a later revision
///   overwrite the initial resolution target!
pub fn resolve_against_snapshot(
    tape: &mut ImportedForecastTape,
    snapshot: &MirrorSnapshotOutcome,
) -> Result<ResolutionReceipt, ForecastRegistryError> {
    let row = tape
        .roster
        .row_by_id(&snapshot.opportunity)
        .ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                format!("opportunity `{}` absent from roster", snapshot.opportunity),
                &snapshot.lane,
            )
        })?
        .clone();
    let reg = tape
        .registrations
        .get(&snapshot.opportunity)
        .ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "no imported registration for opportunity `{}` (N4 pre-capture omission)",
                    snapshot.opportunity
                ),
                &row.lane,
            )
        })?
        .clone();

    if snapshot.lane != reg.lane {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "snapshot lane `{}` disagrees with registered lane `{}` for opportunity `{}`",
                snapshot.lane, reg.lane, snapshot.opportunity
            ),
            &reg.lane,
        ));
    }
    if matches!(
        tape.dispositions.get(&snapshot.opportunity),
        Some(OpportunityDisposition::Resolved)
    ) {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "opportunity `{}` is already resolved; later revisions never overwrite initial resolution target",
                snapshot.opportunity
            ),
            &reg.lane,
        ));
    }
    // N6: wrong revision (edition mismatch vs predeclared target_vintage) -> FQUARRY-REF-222 (exit 8).
    if snapshot.edition != reg.target_vintage {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "wrong revision (N6): snapshot edition `{}` != registered target_vintage `{}`; later revisions are separate vintages and never overwrite the initial target",
                snapshot.edition, reg.target_vintage
            ),
            &row.lane,
        ));
    }

    // N8 (§11.7, §38.9, ADR-DATA-07): archive recovery missing first print -> stays Unresolved, score withheld.
    if !snapshot.first_print_available {
        let receipt = ResolutionReceipt {
            opportunity: snapshot.opportunity.clone(),
            edition: snapshot.edition.clone(),
            artifact: snapshot.artifact_digest.clone(),
            cell: snapshot.cell.clone(),
            publication: snapshot.publication_witness_id.clone(),
            closure: OpportunityDisposition::Unresolved,
            scored: false,
            forecast_value_scaled: None,
            baseline_value_scaled: None,
            actual_value_scaled: None,
            abs_error_forecast_scaled: None,
            abs_error_baseline_scaled: None,
        };
        tape.dispositions
            .insert(snapshot.opportunity.clone(), OpportunityDisposition::Unresolved);
        return Ok(receipt);
    }

    // N7: future ancestor inside snapshot or registration inputs -> FQUARRY-REF-222 (exit 8).
    if let Some(anc_hi) = snapshot.input_ancestor_upper_bound_ns
        && anc_hi.as_nanos() > reg.witness_upper_bound_ns.as_nanos()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "future ancestor (N7): input ancestor {} > witness upper {}",
                anc_hi.as_nanos(),
                reg.witness_upper_bound_ns.as_nanos()
            ),
            &row.lane,
        ));
    }

    // Dual chronology check (N1 + N5).
    let disc_lo = snapshot
        .earliest_disclosure_lower_bound_ns
        .or(row.earliest_disclosure_lower_bound_ns);
    if let Some(lo) = disc_lo
        && reg.witness_upper_bound_ns.as_nanos() >= lo.as_nanos()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "early publication (N5): disclosure lower bound {} <= witness upper {}",
                lo.as_nanos(),
                reg.witness_upper_bound_ns.as_nanos()
            ),
            &row.lane,
        ));
    }
    if !dual_chronology_eligible(
        reg.witness_upper_bound_ns.as_nanos(),
        row.intake_deadline_ns.as_nanos(),
        disc_lo.map(PosixNanos::as_nanos),
    ) {
        let receipt = ResolutionReceipt {
            opportunity: snapshot.opportunity.clone(),
            edition: snapshot.edition.clone(),
            artifact: snapshot.artifact_digest.clone(),
            cell: snapshot.cell.clone(),
            publication: snapshot.publication_witness_id.clone(),
            closure: OpportunityDisposition::Retrospective,
            scored: false,
            forecast_value_scaled: None,
            baseline_value_scaled: None,
            actual_value_scaled: None,
            abs_error_forecast_scaled: None,
            abs_error_baseline_scaled: None,
        };
        tape.dispositions
            .insert(snapshot.opportunity.clone(), OpportunityDisposition::Retrospective);
        return Ok(receipt);
    }

    // P1: valid prospective first-print resolution -> score cleanly!
    let abs_f = match (snapshot.forecast_value_scaled, snapshot.actual_value_scaled) {
        (Some(f), Some(a)) => Some(f.abs_diff(a)),
        _ => None,
    };
    let abs_b = match (snapshot.baseline_value_scaled, snapshot.actual_value_scaled) {
        (Some(b), Some(a)) => Some(b.abs_diff(a)),
        _ => None,
    };
    let receipt = ResolutionReceipt {
        opportunity: snapshot.opportunity.clone(),
        edition: snapshot.edition.clone(),
        artifact: snapshot.artifact_digest.clone(),
        cell: snapshot.cell.clone(),
        publication: snapshot.publication_witness_id.clone(),
        closure: OpportunityDisposition::Resolved,
        scored: abs_f.is_some(),
        forecast_value_scaled: snapshot.forecast_value_scaled,
        baseline_value_scaled: snapshot.baseline_value_scaled,
        actual_value_scaled: snapshot.actual_value_scaled,
        abs_error_forecast_scaled: abs_f,
        abs_error_baseline_scaled: abs_b,
    };
    tape.dispositions
        .insert(snapshot.opportunity.clone(), OpportunityDisposition::Resolved);
    Ok(receipt)
}

/// Coverage audit report enforcing `INV-FCST-2` (`closed_dispositions / due_roster_rows = 1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterCoverageAudit {
    pub due_roster_rows: usize,
    pub closed_dispositions: usize,
    pub omitted_due_opportunities: Vec<String>,
    pub open_due_opportunities: Vec<String>,
    pub closed_ratio_equals_one: bool,
    pub is_original_capture: bool,
}

/// Audit due-row disposition closure on an [`ImportedForecastTape`] (`INV-FCST-2`).
///
/// Returns `Err(FQUARRY-REF-222)` if any due row was omitted pre-capture (`N4`) or remains open
/// when `require_complete == true`.
pub fn audit_roster_coverage(
    tape: &ImportedForecastTape,
    require_complete: bool,
) -> Result<RosterCoverageAudit, ForecastRegistryError> {
    let mut due_rows = 0usize;
    let mut closed = 0usize;
    let mut omitted = Vec::new();
    let mut open = Vec::new();

    for row in &tape.roster.rows {
        if !row.due {
            continue;
        }
        due_rows += 1;
        match tape.dispositions.get(&row.opportunity).copied() {
            None => omitted.push(row.opportunity.clone()),
            Some(disp) if disp.is_closed_for_due_row() => closed += 1,
            Some(_) => open.push(row.opportunity.clone()),
        }
    }

    let complete = due_rows > 0 && closed == due_rows && omitted.is_empty() && open.is_empty();
    let audit = RosterCoverageAudit {
        due_roster_rows: due_rows,
        closed_dispositions: closed,
        omitted_due_opportunities: omitted.clone(),
        open_due_opportunities: open.clone(),
        closed_ratio_equals_one: complete,
        is_original_capture: tape.is_original_capture,
    };

    if require_complete && !omitted.is_empty() {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "pre-capture omission (N4): due roster rows absent from dispositions: {}",
                omitted.join(", ")
            ),
            "RL-AGG-01",
        ));
    }
    if require_complete && !complete {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "incomplete due-row closure: {closed}/{due_rows} closed (open: {})",
                open.join(", ")
            ),
            "RL-AGG-01",
        ));
    }
    Ok(audit)
}

// ---------------------------------------------------------------------------
// GATE-FCST-03 DOT monitor registration (RL-AGG-04, KILL-FCST-1)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DotMonitorRegistration {
    pub gate_id: String,
    pub lane: String,
    pub claim_family: ClaimFamilySpec,
    pub null_family: NullFamilySpec,
    pub alarm_event: AlarmEventSpec,
    pub e_process: EProcessSpec,
    pub horizon_months: u64,
    pub icc_rho: ExactRatio,
    pub target_effective_items: u64,
    pub min_monthly_items_required: u64,
    pub audited_effective_items: u64,
    pub first_panel_n: u64,
    pub first_panel_cutoff_j1: u64,
    pub first_panel_cutoff_j2: u64,
    pub skill_claim_status: String,
    pub kill_rule: String,
    pub monitor_blocks_milestone: bool,
}

impl DotMonitorRegistration {
    /// Evaluate prospective DOT monitor eligibility.
    ///
    /// - Missing witness proof blocks the prospective score immediately (`FQUARRY-REF-308`, exit 8).
    /// - Audited effective items below `target_effective_items` (341) keeps the skill claim
    ///   `Pending` under `KILL-FCST-1` (`FQUARRY-REF-223`, exit 4 on promotion request).
    pub fn evaluate_promotion_eligibility(
        &self,
        witness_verified: bool,
    ) -> Result<(), ForecastRegistryError> {
        if !witness_verified {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "missing independent witness proof blocks RL-AGG-04 prospective score immediately (KILL-FCST-1)",
                &self.lane,
            ));
        }
        if self.audited_effective_items < self.target_effective_items {
            return Err(ForecastRegistryError::promotion_or_coverage_missing(format!(
                "RL-AGG-04 skill claim stays Pending under KILL-FCST-1: audited effective items {} < target {} (need >= {} items/month over {} months at rho={})",
                self.audited_effective_items,
                self.target_effective_items,
                self.min_monthly_items_required,
                self.horizon_months,
                self.icc_rho
            )));
        }
        Ok(())
    }
}

/// Construct the canonical M0 GATE-FCST-03 DOT monitor registration for `RL-AGG-04` (§11.7).
pub fn register_gate_fcst_03_dot_monitor(
    audited_effective_items: u64,
) -> Result<DotMonitorRegistration, ForecastRegistryError> {
    let family_id = ClaimFamilyId::new("cf.rl_agg_04.dot_monitor.v1")?;
    let claim_family = ClaimFamilySpec {
        id: family_id,
        definition: "RL-AGG-04 DOT contract letting prospective monitor vs seasonal persistence".into(),
        selection_scope: "All eligible authority x project x letting x item cells in registered DOT states".into(),
        composition: "Lifetime monotone α_j = 0.05 / [j * (j + 1)] across all monitor evaluations".into(),
        expected_roster: "Independent Day-1 RL-AGG-04 DOT letting roster".into(),
    };
    let null_family = NullFamilySpec {
        hypothesis: "Forecast skill does not exceed frozen DOT seasonal persistence baseline".into(),
        domain: "p_design <= 0.030 vs unacceptable boundary p_bad = 0.050 across 24-month horizon".into(),
        scope: NullScope::UniformOverRegisteredRegimes,
        regime_roster: Some("dot.lettings.state_x_quarter_regimes.v1".into()),
        generator: None,
        dependence: "Within-month ICC rho=0.05 cluster-correlated letting items".into(),
        proof: "Exact binomial lower-tail cutoff at α_j = 1/[20*j*(j+1)] + sequential e-process bound".into(),
    };
    let bound = alpha_for_index(NonZeroU64::new(1).expect("nonzero"))?;
    let alarm_event = AlarmEventSpec {
        null: "null.rl_agg_04.dot_monitor.v1".into(),
        filtration: "First-disclosure DOT bid-tabulation filtration (ADR-DATA-07)".into(),
        horizon: "24_months".into(),
        stopping: "Fixed 24-month evaluation or anytime-valid e-process alarm".into(),
        event: "Any monitor drift or calibration breach over 24-month trajectory".into(),
        bound,
        updates: "Cancelled/no-bid/redacted lettings retained as typed dispositions; delayed prints never overwrite first disclosure".into(),
        sequential: Some("eproc.rl_agg_04.dot_monitor.v1".into()),
    };
    let e_process = EProcessSpec {
        alarm: "alarm.rl_agg_04.dot_monitor.v1".into(),
        construction: "Predictable betting martingale over registered first-disclosure score increments".into(),
        predictable_parameters: "Adapted strictly to prior resolved months before next letting advertisement".into(),
        stopped_expectation_proof: "E_P[E_tau] <= 1 for every admitted null law P under optional stopping".into(),
    };
    let p_bad = ExactRatio::reduced(5, 100)?;
    let (c1, _) = exact_binomial_cutoff(2_000, p_bad, NonZeroU64::new(1).expect("1"))?;
    let (c2, _) = exact_binomial_cutoff(2_000, p_bad, NonZeroU64::new(2).expect("2"))?;
    let min_monthly = dot_min_monthly_items(341.0, 24, 0.05).unwrap_or(47);
    let status = if audited_effective_items >= 341 {
        "EligibleForReview"
    } else {
        "Pending"
    };
    Ok(DotMonitorRegistration {
        gate_id: "GATE-FCST-03".into(),
        lane: "RL-AGG-04".into(),
        claim_family,
        null_family,
        alarm_event,
        e_process,
        horizon_months: 24,
        icc_rho: ExactRatio::reduced(5, 100)?,
        target_effective_items: 341,
        min_monthly_items_required: min_monthly,
        audited_effective_items,
        first_panel_n: 2_000,
        first_panel_cutoff_j1: c1,
        first_panel_cutoff_j2: c2,
        skill_claim_status: status.into(),
        kill_rule: "KILL-FCST-1".into(),
        monitor_blocks_milestone: false,
    })
}
