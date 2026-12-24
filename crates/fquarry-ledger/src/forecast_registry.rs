#![forbid(unsafe_code)]
//! Forecast registry, BD-048 Day-1 exact-byte tape import, persisted append-only
//! hash-chained tape store, chronology resolver, GATE-FCST-03 DOT monitor, and
//! shared inferential-accounting types (BD-020, WP-09, plan §11.4–§11.7).
//!
//! Single canonical owner for:
//! - §11.4 forecast types (`LaneSpec`, `OpportunityRoster`, `ForecastCommitment`,
//!   `ForecastRegistration`, `ResolutionReceipt`, `SpendEntry`, `CalibrationRecord`,
//!   `ForecastInvestigation`, `ClaimFamilyId`, `ClaimFamilySpec`, `SelectionCalibrationSupport`).
//! - §11.7 alarm & monitor specs (`NullScope`, `NullFamilySpec`, `AlarmEventSpec`, `EProcessSpec`).
//! - Exact-binomial null-gate cutoff helper `exact_binomial_cutoff` (`α_j = 1 / [20 * j * (j+1)]`).
//! - Exact-byte import of BD-048 Day-1 forecast tapes into [`CasStore`] + append-only
//!   hash-chained [`ForecastTapeStore`], enforcing:
//!   - zero post-outcome forgery (scores decoded strictly from committed CAS streams,
//!     conservative `min` disclosure bound, verified snapshot artifact bytes & publication witness);
//!   - explicit external witness trust-root config only (never loaded from inside untrusted
//!     tape directories; never deriving `allow_synthetic` from untrusted roster fields);
//!   - atomic pre-validation before any CAS or journal write, plus full hash-chain & CAS
//!     verification on every reopen and immutable closed dispositions;
//!   - `INV-FCST-2` evidenced coverage audit (original-capture check, no bare `Resolved`),
//!     `INV-FCST-4` idempotent/conflict-detecting `ClaimFamilyRegistry`, and `GATE-FCST-03`
//!     DOT monitor (`RL-AGG-04`, `KILL-FCST-1`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::num::NonZeroU64;
use std::path::{Component, Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::data_contract::rights::UnitBasisSpec;
use fquarry_core::data_contract::table_claim::{
    TableClaim, TableClaimRequest, TableFinding, place_code, place_name,
};
use fquarry_core::ids::EvidenceCutId;
use fquarry_core::money::ExactRatio as CheckedRatio;
use fquarry_core::refusal::RefusalCode;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs, from_strict_json, to_jcs_bytes};
use fquarry_wire::commitment_log::{CommitmentKind, TimeEvidence};
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, MAX_SAFE_JSON_INT, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorPolicy};
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::cas::{CasStore, ExchangeExpectation, ExchangeRef, StoreLimits};

pub const FORECAST_LANES_SCHEMA: &str = "fquarry.forecast_lanes.v1";
pub const FORECAST_ROSTER_SCHEMA: &str = "fquarry.forecast_roster.v1";
pub const FORECAST_COMMITMENT_SCHEMA: &str = "fquarry.forecast_commitment.v1";
pub const FORECAST_TAPE_HEADER_SCHEMA: &str = "fquarry.day1_forecast_tape.v1";
pub const INTAKE_WITNESS_SCHEMA: &str = "fquarry.forecast_intake_witness.v1";
pub const INTAKE_WITNESS_SIGNING_DOMAIN_TAG: &str = "fquarry.forecast.intake_witness.sig.v1";
pub const COMMITMENT_SIGNING_PURPOSE: &str = "forecast_intake_witness";
pub const PUBLICATION_WITNESS_SCHEMA: &str = "fquarry.forecast_publication_witness.v1";
pub const PUBLICATION_WITNESS_SIGNING_DOMAIN_TAG: &str =
    "fquarry.forecast.publication_witness.sig.v1";
pub const PUBLICATION_SIGNING_PURPOSE: &str = "forecast_publication_witness";
pub const FORECAST_TAPE_FRAME_SCHEMA: &str = "fquarry.forecast_tape_frame.v1";
pub const FORECAST_TAPE_HEAD_SCHEMA: &str = "fquarry.forecast_tape_head.v1";
pub const CODEC_VERSION: &str = "rfc8785-jcs-v1";
pub const DIGEST_ALGORITHM: &str = "blake3-256";
pub const WITNESS_SIGNATURE_ALGORITHM_ED25519: &str = "ed25519";
pub const WITNESS_KEY_PREFIX_ED25519: &str = "ed25519:";
pub const WITNESS_CONFIG_ENV_VAR: &str = "FQUARRY_FORECAST_WITNESS_CONFIG";
pub const BRIER_EXACT_RATIO_RULE: &str = "brier_exact_ratio";
pub const CRPS_DISCRETE_EXACT_RULE: &str = "crps_discrete_exact_scaled";
pub const DISCRETE_CALIBRATION_SCHEMA: &str = "fquarry.discrete_calibration.v1";
/// Maximum raw atom count, before equal support values are coalesced.
pub const MAX_CRPS_ATOMS: usize = 1024;

/// Embedded canonical bytes of `registries/forecast_lanes.toml` for exact `lanes_file_digest` checks.
pub const CANONICAL_FORECAST_LANES_TOML: &str =
    include_str!("../../../registries/forecast_lanes.toml");

pub const EXPECTED_LANE_IDS: [&str; 5] = [
    "RL-AGG-01",
    "RL-AGG-02",
    "RL-AGG-03",
    "RL-AGG-04",
    "RL-AGG-05",
];

// Refusal codes from §11.6 and foundation I/O (§13.6).
pub use crate::FQUARRY_REF_235;
pub const FQUARRY_REF_221: &str = RefusalCode::Ref221.as_str();
pub const FQUARRY_REF_222: &str = RefusalCode::Ref222.as_str();
pub const FQUARRY_REF_223: &str = RefusalCode::Ref223.as_str();
pub const FQUARRY_REF_308: &str = RefusalCode::Ref308.as_str();
pub const FQUARRY_REF_491: &str = RefusalCode::Ref491.as_str();

/// Bounded JSON decode budget for forecast manifests, witnesses, frames, and snapshots.
pub const FORECAST_BUDGET: DecodeBudget =
    DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);

/// Maximum number of frames replayed in one forecast tape journal.
const MAX_TAPE_JOURNAL_FRAMES: usize = 16_384;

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

/// Canonical BLAKE3-256 digest of `registries/forecast_lanes.toml`.
pub fn canonical_forecast_lanes_digest() -> WireDigest {
    digest_blake3(CANONICAL_FORECAST_LANES_TOML.as_bytes())
}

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

    pub fn io(msg: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_235,
            exit_code: 5,
            message: msg.into().into_boxed_str(),
            next_action: "fquarry doctor --json".into(),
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

/// Reject path-traversal, empty, or unsafe characters in `OpportunityId` values (BD-048 parity).
pub fn validate_safe_opportunity_id(opp: &str, lane: &str) -> Result<(), ForecastRegistryError> {
    if opp.is_empty()
        || opp == "."
        || opp == ".."
        || !opp
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "invalid opportunity id `{opp}`: only [A-Za-z0-9._-] permitted (no path separators or traversal)"
            ),
            lane,
        ));
    }
    Ok(())
}

/// Reject absolute paths, parent-dir (`..`) traversal, or backslashes in tape-relative paths.
pub fn validate_safe_tape_rel_path<'a>(
    rel: &'a str,
    lane: &str,
) -> Result<&'a Path, ForecastRegistryError> {
    if rel.is_empty() || rel.contains('\\') {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!("invalid tape relative path `{rel}`"),
            lane,
        ));
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!("tape path `{rel}` must be relative"),
            lane,
        ));
    }
    for comp in p.components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("tape path `{rel}` contains forbidden path component"),
                lane,
            ));
        }
    }
    Ok(p)
}

/// Parse a canonical base-10 signed integer string (`"0"` or optional `"-"` + `[1-9][0-9]*`).
pub fn parse_canonical_i128_str(s: &str, field: &str) -> Result<i128, ForecastRegistryError> {
    if s.is_empty() {
        return Err(ForecastRegistryError::wire(format!(
            "empty canonical integer string for `{field}`"
        )));
    }
    if s == "0" {
        return Ok(0);
    }
    let bytes = s.as_bytes();
    let digits = if bytes[0] == b'-' { &bytes[1..] } else { bytes };
    if digits.is_empty() || digits[0] == b'0' || !digits.iter().all(u8::is_ascii_digit) {
        return Err(ForecastRegistryError::wire(format!(
            "non-canonical integer string `{s}` for `{field}`"
        )));
    }
    s.parse::<i128>()
        .map_err(|_| ForecastRegistryError::wire(format!("i128 overflow in `{field}`: `{s}`")))
}

/// Parse a canonical base-10 `u128` string (rejecting signs, whitespace, or leading zeros).
pub fn parse_canonical_u128_str(s: &str, field: &str) -> Result<u128, ForecastRegistryError> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ForecastRegistryError::wire(format!(
            "invalid canonical u128 string for `{field}`: `{s}`"
        )));
    }
    if s.len() > 1 && s.starts_with('0') {
        return Err(ForecastRegistryError::wire(format!(
            "non-canonical leading zero in `{field}`: `{s}`"
        )));
    }
    s.parse::<u128>()
        .map_err(|_| ForecastRegistryError::wire(format!("u128 overflow in `{field}`: `{s}`")))
}

mod opt_i128_str {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Option<i128>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(n) => s.serialize_some(&n.to_string()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<i128>, D::Error> {
        let opt = Option::<String>::deserialize(d)?;
        match opt {
            None => Ok(None),
            Some(raw) => super::parse_canonical_i128_str(&raw, "i128_str")
                .map(Some)
                .map_err(serde::de::Error::custom),
        }
    }
}

mod opt_u128_str {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Option<u128>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(n) => s.serialize_some(&n.to_string()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u128>, D::Error> {
        let opt = Option::<String>::deserialize(d)?;
        match opt {
            None => Ok(None),
            Some(raw) => super::parse_canonical_u128_str(&raw, "u128_str")
                .map(Some)
                .map_err(serde::de::Error::custom),
        }
    }
}

/// Decode a committed scaled forecast or baseline value from pinned CAS bytes.
///
/// Expected canonical JSON object: `{"median_scaled": "<canonical base-10 i128>"}`
/// (with optional extra metadata fields disallowed? Only strict JSON with `"median_scaled"`).
pub fn decode_committed_scaled_value(
    bytes: &[u8],
    role: StreamRole,
    lane: &str,
) -> Result<i128, ForecastRegistryError> {
    let jcs = canonicalize_jcs(bytes, FORECAST_BUDGET)?;
    let val: serde_json::Value = serde_json::from_slice(&jcs).map_err(|e| {
        ForecastRegistryError::chronology_or_roster(
            format!("invalid JSON in committed {role:?} stream: {e}"),
            lane,
        )
    })?;
    let obj = val.as_object().ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            format!("committed {role:?} stream must be a JSON object"),
            lane,
        )
    })?;
    let raw_scaled = obj.get("median_scaled").ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            format!("committed {role:?} stream missing required `median_scaled` field"),
            lane,
        )
    })?;
    let s = raw_scaled.as_str().ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            format!(
                "committed {role:?} `median_scaled` must be a canonical base-10 integer string"
            ),
            lane,
        )
    })?;
    parse_canonical_i128_str(s, "median_scaled")
}

/// Decode a binary-event probability from its exact committed bytes.
///
/// The frozen `brier_exact_ratio` rule requires exactly
/// `{"probability":{"num":"<i128>","den":"<u128>"}}`, with a canonical reduced ratio
/// in `[0,1]`. A point median, floating probability or implicit event threshold is not accepted.
pub fn decode_committed_probability(
    bytes: &[u8],
    _role: StreamRole,
    lane: &str,
) -> Result<ExactRatio, ForecastRegistryError> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct CommittedProbability {
        probability: ExactRatio,
    }

    let jcs = canonicalize_jcs(bytes, FORECAST_BUDGET)?;
    let (committed, _): (CommittedProbability, _) = from_strict_json(&jcs, FORECAST_BUDGET)?;
    validate_probability(committed.probability, lane)?;
    Ok(committed.probability)
}

fn validate_probability(probability: ExactRatio, lane: &str) -> Result<(), ForecastRegistryError> {
    if probability.num() < 0 || probability.num().unsigned_abs() > probability.den() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "committed Brier probability must be an exact ratio in [0,1]",
            lane,
        ));
    }
    Ok(())
}

/// Exact binary Brier losses and baseline-minus-forecast improvement (plan §11.4).
///
/// The resolver supplies an already registered binary event's `0` or `1`; this function never
/// invents a threshold over a continuous publication. Checked core ratio arithmetic reduces
/// intermediate results and refuses an unrepresentable exact loss or difference.
pub fn score_brier_exact(
    forecast_probability: ExactRatio,
    baseline_probability: ExactRatio,
    actual: i128,
    lane: &str,
) -> Result<BrierScore, ForecastRegistryError> {
    validate_probability(forecast_probability, lane)?;
    validate_probability(baseline_probability, lane)?;
    if !matches!(actual, 0 | 1) {
        return Err(ForecastRegistryError::chronology_or_roster(
            "brier_exact_ratio requires an archived binary outcome of exactly 0 or 1",
            lane,
        ));
    }
    let overflow = |_| {
        ForecastRegistryError::chronology_or_roster(
            "exact Brier loss or improvement exceeds the canonical ratio representation",
            lane,
        )
    };
    let loss = |probability: ExactRatio| -> Result<CheckedRatio, ForecastRegistryError> {
        let error = CheckedRatio::from(probability)
            .checked_sub(CheckedRatio::from_integer(actual))
            .map_err(overflow)?;
        error.checked_mul(error).map_err(overflow)
    };
    let forecast_loss = loss(forecast_probability)?;
    let baseline_loss = loss(baseline_probability)?;
    let improvement = baseline_loss.checked_sub(forecast_loss).map_err(overflow)?;
    Ok(BrierScore {
        forecast_probability,
        baseline_probability,
        actual_outcome: actual == 1,
        forecast_loss: forecast_loss.into_wire(),
        baseline_loss: baseline_loss.into_wire(),
        improvement: improvement.into_wire(),
    })
}

/// One exact mass at a scaled target value, with a strictly positive reduced weight.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteForecastAtom {
    pub value_scaled: ExactI128,
    pub weight: ExactRatio,
}

/// A finite discrete distribution in the frozen target's scaled unit.
///
/// Decoding and scoring require 1..=1024 raw atoms and weights summing exactly to one.
/// Equal values are coalesced after deterministic sorting; weights are never renormalized.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteForecast {
    pub atoms: Vec<DiscreteForecastAtom>,
}

fn crps_overflow(lane: &str) -> ForecastRegistryError {
    ForecastRegistryError::chronology_or_roster(
        "exact discrete CRPS weights, loss terms or improvement exceed the canonical ratio representation",
        lane,
    )
}

fn validate_discrete_forecast(
    forecast: &DiscreteForecast,
    lane: &str,
) -> Result<DiscreteForecast, ForecastRegistryError> {
    if forecast.atoms.is_empty() || forecast.atoms.len() > MAX_CRPS_ATOMS {
        return Err(ForecastRegistryError::chronology_or_roster(
            "discrete CRPS requires between 1 and 1024 raw atoms",
            lane,
        ));
    }
    for atom in &forecast.atoms {
        if atom.weight.num() <= 0 || atom.weight.num().unsigned_abs() > atom.weight.den() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "discrete CRPS atom weights must be exact ratios in (0,1]",
                lane,
            ));
        }
    }
    let mut sorted = forecast.atoms.clone();
    sorted.sort_unstable_by_key(|atom| (atom.value_scaled.0, atom.weight.num(), atom.weight.den()));
    let mut atoms: Vec<DiscreteForecastAtom> = Vec::with_capacity(sorted.len());
    for atom in sorted {
        if let Some(previous) = atoms.last_mut()
            && previous.value_scaled == atom.value_scaled
        {
            previous.weight = CheckedRatio::from(previous.weight)
                .checked_add(CheckedRatio::from(atom.weight))
                .map_err(|_| crps_overflow(lane))?
                .into_wire();
        } else {
            atoms.push(atom);
        }
    }
    let mut total = CheckedRatio::from_integer(0);
    for atom in &atoms {
        total = total
            .checked_add(CheckedRatio::from(atom.weight))
            .map_err(|_| crps_overflow(lane))?;
    }
    if total != CheckedRatio::from_integer(1) {
        return Err(ForecastRegistryError::chronology_or_roster(
            "discrete CRPS weights must sum exactly to one; implicit normalization is forbidden",
            lane,
        ));
    }
    Ok(DiscreteForecast { atoms })
}

/// Decode and validate the frozen discrete CRPS representation from pinned raw bytes.
///
/// Shape: {"atoms":[{"value_scaled":"0","weight":{"num":"1","den":"1"}}]}.
/// Returned atoms are sorted and coalesced in memory; the original committed bytes remain intact.
pub fn decode_committed_discrete_distribution(
    bytes: &[u8],
    _role: StreamRole,
    lane: &str,
) -> Result<DiscreteForecast, ForecastRegistryError> {
    let jcs = canonicalize_jcs(bytes, FORECAST_BUDGET)?;
    let (forecast, _): (DiscreteForecast, _) = from_strict_json(&jcs, FORECAST_BUDGET)?;
    if to_jcs_bytes(&forecast, FORECAST_BUDGET)? != jcs {
        return Err(ForecastRegistryError::chronology_or_roster(
            "committed discrete CRPS stream must use named atom and exact-ratio objects",
            lane,
        ));
    }
    validate_discrete_forecast(&forecast, lane)
}

fn crps_gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// Form gap * probability^2 without narrowing the unsigned gap or squaring the denominator
// before both denominator factors have been cross-cancelled against that gap.
fn crps_gap_term(
    gap: u128,
    probability: CheckedRatio,
    lane: &str,
) -> Result<CheckedRatio, ForecastRegistryError> {
    if gap == 0 || probability.num() == 0 {
        return Ok(CheckedRatio::from_integer(0));
    }
    let first = crps_gcd(gap, probability.den());
    let remaining = gap / first;
    let second = crps_gcd(remaining, probability.den());
    let scale = i128::try_from(remaining / second).map_err(|_| crps_overflow(lane))?;
    let left = CheckedRatio::new(probability.num(), probability.den() / first)
        .map_err(|_| crps_overflow(lane))?;
    let right = CheckedRatio::new(probability.num(), probability.den() / second)
        .map_err(|_| crps_overflow(lane))?;
    left.checked_mul(right)
        .and_then(|squared| squared.checked_mul(CheckedRatio::from_integer(scale)))
        .map_err(|_| crps_overflow(lane))
}

fn discrete_crps_loss(
    forecast: &DiscreteForecast,
    actual: i128,
    lane: &str,
) -> Result<CheckedRatio, ForecastRegistryError> {
    let forecast = validate_discrete_forecast(forecast, lane)?;
    let one = CheckedRatio::from_integer(1);
    let mut loss = CheckedRatio::from_integer(0);
    let first = forecast.atoms[0].value_scaled.0;
    let last = forecast.atoms[forecast.atoms.len() - 1].value_scaled.0;
    if actual < first {
        loss = crps_gap_term(first.abs_diff(actual), one, lane)?;
    } else if actual > last {
        loss = crps_gap_term(actual.abs_diff(last), one, lane)?;
    }
    let mut cumulative = CheckedRatio::from_integer(0);
    for adjacent in forecast.atoms.windows(2) {
        let left = adjacent[0].value_scaled.0;
        let right = adjacent[1].value_scaled.0;
        cumulative = cumulative
            .checked_add(CheckedRatio::from(adjacent[0].weight))
            .map_err(|_| crps_overflow(lane))?;
        if actual > left {
            let below_outcome = crps_gap_term(left.abs_diff(right.min(actual)), cumulative, lane)?;
            loss = loss
                .checked_add(below_outcome)
                .map_err(|_| crps_overflow(lane))?;
        }
        if actual < right {
            let survival = one
                .checked_sub(cumulative)
                .map_err(|_| crps_overflow(lane))?;
            let above_outcome = crps_gap_term(right.abs_diff(left.max(actual)), survival, lane)?;
            loss = loss
                .checked_add(above_outcome)
                .map_err(|_| crps_overflow(lane))?;
        }
    }
    Ok(loss)
}

/// Exact CRPS for finite weighted discrete distributions (plan §11.4).
///
/// Integrates the squared CDF error over sorted support gaps, equivalent to
/// E|X-y| - E|X-X'|/2, in O(n log n) time and O(n) space without pairwise cancellation.
/// The actual outcome, support and losses use the same frozen scaled target unit. All weights,
/// cumulative sums, nonnegative gap terms, loss sums and improvement must fit checked exact ratios.
pub fn score_crps_exact(
    forecast: &DiscreteForecast,
    baseline: &DiscreteForecast,
    actual: i128,
    lane: &str,
) -> Result<CrpsScore, ForecastRegistryError> {
    let forecast_loss = discrete_crps_loss(forecast, actual, lane)?;
    let baseline_loss = discrete_crps_loss(baseline, actual, lane)?;
    let improvement = baseline_loss
        .checked_sub(forecast_loss)
        .map_err(|_| crps_overflow(lane))?;
    Ok(CrpsScore {
        actual_value_scaled: ExactI128(actual),
        forecast_loss_scaled: forecast_loss.into_wire(),
        baseline_loss_scaled: baseline_loss.into_wire(),
        improvement_scaled: improvement.into_wire(),
    })
}

/// One of the fixed 50%, 80% and 95% equal-tailed central intervals (plan §11.4).
/// Endpoints use Q(p) = min{x: F(x) >= p}; coverage includes both endpoints. Width
/// and interval score stay unsigned so even the full i128 support span is representable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteIntervalDiagnostic {
    pub nominal_coverage: ExactRatio,
    pub lower_scaled: ExactI128,
    pub upper_scaled: ExactI128,
    pub covered: bool,
    pub width_scaled: ExactU128,
    pub interval_score_scaled: ExactU128,
}

/// Exact descriptive calibration for a finite discrete distribution. The PIT is
/// the interval [F(y-), F(y)]; no randomization or continuous-uniformity claim is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteCalibrationDiagnostic {
    pub intervals: [DiscreteIntervalDiagnostic; 3],
    pub pit_lower: ExactRatio,
    pub pit_upper: ExactRatio,
}

/// Candidate and frozen baseline diagnostics for the same archived outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedDiscreteCalibration {
    pub opportunity: String,
    pub actual_value_scaled: ExactI128,
    pub forecast: DiscreteCalibrationDiagnostic,
    pub baseline: DiscreteCalibrationDiagnostic,
}

/// One equal-tailed central range of a committed distribution, with the endpoints of
/// [`DiscreteIntervalDiagnostic`]. It needs no outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteCentralRange {
    pub nominal_coverage: ExactRatio,
    pub lower_scaled: ExactI128,
    pub upper_scaled: ExactI128,
}

/// What a committed discrete distribution says, in the scaled unit of its row. The median is Q(1/2)
/// under Q(p) = min{x: F(x) >= p}: where F reaches 1/2 exactly, the lower of the two middle values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscreteForecastSummary {
    pub distinct_values: u32,
    pub lowest_scaled: ExactI128,
    pub median_scaled: ExactI128,
    pub highest_scaled: ExactI128,
    pub central_ranges: [DiscreteCentralRange; 3],
}

/// The committed forecast and its frozen baseline, side by side.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedForecastSummary {
    pub forecast: DiscreteForecastSummary,
    pub baseline: DiscreteForecastSummary,
}

fn interval_arithmetic_error(lane: &str) -> ForecastRegistryError {
    ForecastRegistryError::chronology_or_roster(
        "discrete interval diagnostics exceed the checked exact ratio or u128 score range",
        lane,
    )
}

fn discrete_quantile(
    forecast: &DiscreteForecast,
    probability: CheckedRatio,
    lane: &str,
) -> Result<i128, ForecastRegistryError> {
    let mut cumulative = CheckedRatio::from_integer(0);
    for atom in &forecast.atoms {
        cumulative = cumulative
            .checked_add(CheckedRatio::from(atom.weight))
            .map_err(|_| interval_arithmetic_error(lane))?;
        if cumulative >= probability {
            return Ok(atom.value_scaled.0);
        }
    }
    Err(ForecastRegistryError::chronology_or_roster(
        "validated distribution did not reach the requested quantile",
        lane,
    ))
}

fn central_range(
    forecast: &DiscreteForecast,
    nominal_percent: i128,
    lane: &str,
) -> Result<DiscreteCentralRange, ForecastRegistryError> {
    let ratio = |num, den| CheckedRatio::new(num, den).map_err(|_| interval_arithmetic_error(lane));
    let quantile = |num| discrete_quantile(forecast, ratio(num, 200)?, lane).map(ExactI128);
    Ok(DiscreteCentralRange {
        nominal_coverage: ratio(nominal_percent, 100)?.into_wire(),
        lower_scaled: quantile(100 - nominal_percent)?,
        upper_scaled: quantile(100 + nominal_percent)?,
    })
}

/// Summarize a distribution that has no outcome yet. All comparisons are exact.
pub fn summarize_discrete_forecast(
    forecast: &DiscreteForecast,
    lane: &str,
) -> Result<DiscreteForecastSummary, ForecastRegistryError> {
    let forecast = validate_discrete_forecast(forecast, lane)?;
    let half = CheckedRatio::new(1, 2).map_err(|_| interval_arithmetic_error(lane))?;
    Ok(DiscreteForecastSummary {
        distinct_values: u32::try_from(forecast.atoms.len())
            .map_err(|_| interval_arithmetic_error(lane))?,
        lowest_scaled: forecast.atoms[0].value_scaled,
        median_scaled: ExactI128(discrete_quantile(&forecast, half, lane)?),
        highest_scaled: forecast.atoms[forecast.atoms.len() - 1].value_scaled,
        central_ranges: [
            central_range(&forecast, 50, lane)?,
            central_range(&forecast, 80, lane)?,
            central_range(&forecast, 95, lane)?,
        ],
    })
}

fn central_interval_diagnostic(
    forecast: &DiscreteForecast,
    actual: i128,
    nominal_percent: i128,
    lane: &str,
) -> Result<DiscreteIntervalDiagnostic, ForecastRegistryError> {
    let range = central_range(forecast, nominal_percent, lane)?;
    let (lower, upper) = (range.lower_scaled.0, range.upper_scaled.0);
    let width = upper.abs_diff(lower);
    let outside_distance = if actual < lower {
        lower.abs_diff(actual)
    } else if actual > upper {
        actual.abs_diff(upper)
    } else {
        0
    };
    // S_alpha(l,u;y) = (u-l) + 2/alpha * distance outside [l,u]. The fixed
    // nominal levels give exact integer multipliers 4, 10 and 40.
    let multiplier = 200 / (100 - nominal_percent) as u128;
    let score = outside_distance
        .checked_mul(multiplier)
        .and_then(|penalty| width.checked_add(penalty))
        .ok_or_else(|| interval_arithmetic_error(lane))?;
    Ok(DiscreteIntervalDiagnostic {
        nominal_coverage: range.nominal_coverage,
        lower_scaled: range.lower_scaled,
        upper_scaled: range.upper_scaled,
        covered: lower <= actual && actual <= upper,
        width_scaled: ExactU128(width),
        interval_score_scaled: ExactU128(score),
    })
}

/// Reconstruct fixed, versioned descriptive diagnostics from a committed distribution.
/// Duplicate support values coalesce, quantile ties choose the first CDF value at or
/// above the threshold, and all comparisons and arithmetic remain exact.
pub fn diagnose_discrete_forecast(
    forecast: &DiscreteForecast,
    actual: i128,
    lane: &str,
) -> Result<DiscreteCalibrationDiagnostic, ForecastRegistryError> {
    let forecast = validate_discrete_forecast(forecast, lane)?;
    let mut pit_lower = CheckedRatio::from_integer(0);
    let mut pit_upper = CheckedRatio::from_integer(0);
    for atom in &forecast.atoms {
        if atom.value_scaled.0 < actual {
            pit_lower = pit_lower
                .checked_add(CheckedRatio::from(atom.weight))
                .map_err(|_| interval_arithmetic_error(lane))?;
        }
        if atom.value_scaled.0 <= actual {
            pit_upper = pit_upper
                .checked_add(CheckedRatio::from(atom.weight))
                .map_err(|_| interval_arithmetic_error(lane))?;
        }
    }
    Ok(DiscreteCalibrationDiagnostic {
        intervals: [
            central_interval_diagnostic(&forecast, actual, 50, lane)?,
            central_interval_diagnostic(&forecast, actual, 80, lane)?,
            central_interval_diagnostic(&forecast, actual, 95, lane)?,
        ],
        pit_lower: pit_lower.into_wire(),
        pit_upper: pit_upper.into_wire(),
    })
}

fn validate_committed_prediction(
    bytes: &[u8],
    role: StreamRole,
    row: &OpportunityRow,
) -> Result<(), ForecastRegistryError> {
    match row.scoring_baseline.scoring_rule.as_str() {
        BRIER_EXACT_RATIO_RULE => {
            decode_committed_probability(bytes, role, &row.lane)?;
        }
        CRPS_DISCRETE_EXACT_RULE => {
            decode_committed_discrete_distribution(bytes, role, &row.lane)?;
        }
        _ => {
            decode_committed_scaled_value(bytes, role, &row.lane)?;
        }
    }
    Ok(())
}

/// Decode an archived snapshot's actual scaled outcome from raw verified artifact bytes.
///
/// Expected strict JSON object carrying `"actual_value_scaled": "<canonical base-10 i128>"`.
pub fn decode_archived_actual_scaled(
    bytes: &[u8],
    lane: &str,
) -> Result<i128, ForecastRegistryError> {
    let jcs = canonicalize_jcs(bytes, FORECAST_BUDGET)?;
    let val: serde_json::Value = serde_json::from_slice(&jcs).map_err(|e| {
        ForecastRegistryError::chronology_or_roster(
            format!("invalid JSON in archived snapshot artifact: {e}"),
            lane,
        )
    })?;
    let obj = val.as_object().ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "archived snapshot artifact must be a JSON object",
            lane,
        )
    })?;
    let raw_scaled = obj.get("actual_value_scaled").ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "archived snapshot artifact missing `actual_value_scaled`",
            lane,
        )
    })?;
    let s = raw_scaled.as_str().ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "archived snapshot `actual_value_scaled` must be a canonical base-10 integer string",
            lane,
        )
    })?;
    parse_canonical_i128_str(s, "actual_value_scaled")
}

/// How a frozen row reads its outcome from a typed claim (BD-019.07). A claim in another unit or scale is another
/// claim, and nothing is converted.
struct OutcomeClaim {
    resolver: &'static str,
    /// Stands in the row's `series` and tells the tables of one report apart.
    series: &'static str,
    publisher_unit: &'static str,
    claim: &'static str,
    unit: UnitBasisSpec,
    parts_per_unit: Option<u32>,
    printed_in: &'static str,
    /// How much of the claim's value makes one of the row's unit.
    value_per_row_unit: i128,
}

const fn sold_or_used(series: &'static str, claim: &'static str) -> OutcomeClaim {
    OutcomeClaim {
        resolver: "resolver.usgs.mis_conagg.v1",
        series,
        publisher_unit: "thousand metric tons",
        claim,
        unit: UnitBasisSpec::Mt,
        parts_per_unit: None,
        printed_in: "thousand_mt",
        value_per_row_unit: 1000,
    }
}

const OUTCOME_CLAIMS: &[OutcomeClaim] = &[
    OutcomeClaim {
        resolver: "resolver.bls.wpu1321.v1",
        series: "WPU1321",
        publisher_unit: "index points x 1000",
        claim: "bls.ppi.wpu1321",
        unit: UnitBasisSpec::Index,
        parts_per_unit: Some(1000),
        printed_in: "points, 1982 = 100",
        value_per_row_unit: 1,
    },
    sold_or_used(
        ": crushed stone sold or used by producers",
        "usgs.mis_conagg.crushed_stone.sold_or_used",
    ),
    sold_or_used(
        ": construction sand and gravel sold or used by producers",
        "usgs.mis_conagg.sand_and_gravel.sold_or_used",
    ),
];

fn outcome_claim_of(row: &OpportunityRow) -> Option<&'static OutcomeClaim> {
    OUTCOME_CLAIMS.iter().find(|known| {
        known.resolver == row.resolver
            && known.publisher_unit == row.publisher_unit
            && row.series.contains(known.series)
    })
}

/// The question whose answer [`decode_archived_outcome`] takes for `row`. `None` for a row without a typed claim.
pub fn outcome_request(row: &OpportunityRow) -> Option<TableClaimRequest> {
    Some(TableClaimRequest {
        claim: outcome_claim_of(row)?.claim.to_owned(),
        support: place_code(row.support.split(',').next()?)?.to_owned(),
        period: Some(row.period.clone()),
    })
}

/// The outcome of `row` in the row's own unit, from the archived artifact.
///
/// A row with an entry in [`OUTCOME_CLAIMS`] takes a typed claim on the same measure, place and period, as
/// `fquarry claim show` prints it. A bare number is refused there, because nobody could trace it to a captured file.
/// Any other row takes the bare number of [`decode_archived_actual_scaled`].
///
/// Resolving and replaying both call this, so no journal can hold an outcome that resolving refuses. Both do so only
/// for a row whose first print was available.
pub fn decode_archived_outcome(
    bytes: &[u8],
    row: &OpportunityRow,
    synthetic_roster: bool,
) -> Result<i128, ForecastRegistryError> {
    let refuse = |why: &str| {
        ForecastRegistryError::chronology_or_roster(
            format!("archived outcome of `{}`: {why}", row.opportunity),
            &row.lane,
        )
    };
    let known = outcome_claim_of(row);
    let jcs = canonicalize_jcs(bytes, FORECAST_BUDGET)?;
    let fields: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&jcs).map_err(|_| refuse("the artifact is not a JSON object"))?;
    let known = match (known, fields.contains_key("claim")) {
        (None, false) => return decode_archived_actual_scaled(bytes, &row.lane),
        (None, true) => return Err(refuse("no typed claim is known for this row")),
        (Some(_), false) => return Err(refuse("this row takes a typed claim, not a bare number")),
        (Some(known), true) => known,
    };
    let claim: TableClaim = serde_json::from_slice(&jcs)
        .map_err(|error| refuse(&format!("the claim cannot be read: {error}")))?;
    let row_place = row.support.split(',').next();
    let places: Vec<_> = claim
        .support
        .iter()
        .map(|place| place_name(place))
        .collect();
    let differences = [
        (
            claim.claim != known.claim,
            "the claim measures something else",
        ),
        (places != [row_place], "the claim is about another place"),
        (
            claim.period.as_ref() != Some(&row.period),
            "the claim is about another period",
        ),
        (
            claim.unit != known.unit
                || claim.parts_per_unit != known.parts_per_unit
                || claim.method.printed_in.as_deref() != Some(known.printed_in),
            "the claim has another unit or scale",
        ),
        (
            claim.source.synthetic && !synthetic_roster,
            "an invented capture says nothing about a real row",
        ),
        (
            claim.findings.contains(&TableFinding::PeriodNotOver),
            "the file was captured before the period was over",
        ),
        (
            claim.findings.contains(&TableFinding::LaterPeriodsInFile),
            "the file has later periods, so the figure need not be the first print",
        ),
        (
            claim.value.0 % known.value_per_row_unit != 0,
            "the value has a part that the publisher does not print",
        ),
    ];
    match differences.iter().find(|(differs, _)| *differs) {
        Some((_, why)) => Err(refuse(why)),
        None => Ok(claim.value.0 / known.value_per_row_unit),
    }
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

/// Monotone registry enforcing `INV-FCST-4` (`G-CLAIM-FAMILY-1`):
/// - refuses unregistered [`ClaimFamilyId`] (`FQUARRY-REF-222`, exit 8);
/// - exact retry under an existing `request` ID with identical `canonical_request` returns
///   the committed admission idempotently without consuming another index;
/// - changing `canonical_request` under an existing `request` ID conflicts (`FQUARRY-REF-221`, exit 6);
/// - fresh requests advance strictly monotonically with exact `α_j = 1 / [20 * j * (j + 1)]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClaimFamilyRegistry {
    families: BTreeMap<ClaimFamilyId, ClaimFamilySpec>,
    spends: BTreeMap<ClaimFamilyId, Vec<SpendEntry>>,
}

impl ClaimFamilyRegistry {
    pub fn register_family(
        &mut self,
        spec: ClaimFamilySpec,
    ) -> Result<WireDigest, ForecastRegistryError> {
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

    pub fn family(&self, id: &ClaimFamilyId) -> Option<&ClaimFamilySpec> {
        self.families.get(id)
    }

    /// Record a [`SpendEntry`] or idempotently return an existing committed admission (`INV-FCST-4`).
    ///
    /// Returns `(committed_entry, was_new_admission)`.
    pub fn record_spend(
        &mut self,
        entry: SpendEntry,
    ) -> Result<(SpendEntry, bool), ForecastRegistryError> {
        if !self.families.contains_key(&entry.family) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "SpendEntry references unregistered ClaimFamilyId `{}`",
                    entry.family.as_str()
                ),
                "RL-AGG-04",
            ));
        }
        if entry.request.trim().is_empty() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "SpendEntry.request must be non-empty",
                "RL-AGG-04",
            ));
        }
        let log = self.spends.entry(entry.family.clone()).or_default();
        if let Some(existing) = log.iter().find(|e| e.request == entry.request) {
            if existing.canonical_request != entry.canonical_request {
                return Err(ForecastRegistryError::baseline_conflict(
                    format!(
                        "SpendEntry payload conflict for request `{}` in family `{}`: committed {} != offered {}",
                        entry.request,
                        entry.family.as_str(),
                        existing.canonical_request,
                        entry.canonical_request
                    ),
                    &entry.request,
                ));
            }
            if entry.alpha != existing.alpha {
                return Err(ForecastRegistryError::baseline_conflict(
                    format!(
                        "SpendEntry alpha conflict on retry of `{}`: committed {} != offered {}",
                        entry.request, existing.alpha, entry.alpha
                    ),
                    &entry.request,
                ));
            }
            // Exact retry returns the originally committed admission without spending another look.
            return Ok((existing.clone(), false));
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
        log.push(entry.clone());
        Ok((entry, true))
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

/// Lower-tail binomial cumulative probability `P(Bin(n, p) <= k)` computed via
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
    if months == 0 || items_per_month == 0 || !(0.0..=1.0).contains(&icc_rho) {
        return 0.0;
    }
    let t = months as f64;
    let m = items_per_month as f64;
    (t * m) / (1.0 + (m - 1.0) * icc_rho)
}

/// Minimum monthly items required to achieve `target_eff` effective observations over `months`
/// at within-month ICC `icc_rho` (`ceil(341 * 0.95 / (24 - 341 * 0.05)) = 47`).
pub fn dot_min_monthly_items(target_eff: f64, months: u64, icc_rho: f64) -> Option<u64> {
    if !(0.0..=1.0).contains(&icc_rho) {
        return None;
    }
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
    /// Validate every ADR-FCST-01 requirement, including exact `lanes_file_digest` when provided
    /// and all 12 required non-empty row fields + safe opportunity IDs (BD-048 parity).
    pub fn validate(
        &self,
        expected_lanes_digest: Option<&WireDigest>,
    ) -> Result<(), ForecastRegistryError> {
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
        if let Some(expected) = expected_lanes_digest
            && &self.lanes_file_digest != expected
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "roster lanes_file_digest {} does not match canonical forecast_lanes.toml digest {}",
                    self.lanes_file_digest, expected
                ),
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
            if !EXPECTED_LANE_IDS.contains(&row.lane.as_str()) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unregistered lane `{}` in roster", row.lane),
                    "RL-AGG-01",
                ));
            }
            validate_safe_opportunity_id(&row.opportunity, &row.lane)?;
            if !seen.insert(row.opportunity.as_str()) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("duplicate opportunity `{}` in roster", row.opportunity),
                    &row.lane,
                ));
            }
            let required: [(&str, &str); 12] = [
                ("publisher", &row.publisher),
                ("series", &row.series),
                ("period", &row.period),
                ("support", &row.support),
                ("publisher_unit", &row.publisher_unit),
                ("outcome_vintage", &row.outcome_vintage),
                ("coverage", &row.coverage),
                ("missingness_policy", &row.missingness_policy),
                (
                    "scoring_baseline.baseline_id",
                    &row.scoring_baseline.baseline_id,
                ),
                (
                    "scoring_baseline.scoring_rule",
                    &row.scoring_baseline.scoring_rule,
                ),
                (
                    "scoring_baseline.description",
                    &row.scoring_baseline.description,
                ),
                ("resolver", &row.resolver),
            ];
            for (field, val) in required {
                if val.trim().is_empty() {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "opportunity `{}` missing required ADR-FCST-01 field `{field}`",
                            row.opportunity
                        ),
                        &row.lane,
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn row_by_id(&self, opportunity: &str) -> Option<&OpportunityRow> {
        self.rows.iter().find(|r| r.opportunity == opportunity)
    }

    pub fn canonical_bytes_and_digest(
        &self,
        expected_lanes_digest: Option<&WireDigest>,
    ) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        self.validate(expected_lanes_digest)?;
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

    pub fn verify_bytes(
        &self,
        expected_role: StreamRole,
        bytes: &[u8],
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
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

    /// Enforce that both input availability bounds are defensible against `witness_upper`:
    /// - `lower_bound_ns` (if present) must satisfy `lower <= witness_upper`;
    /// - `upper_bound_ns` MUST be present (`OPEN-FCST-1`) and satisfy `upper <= witness_upper`.
    pub fn verify_precedes_witness(
        &self,
        witness_upper: PosixNanos,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        self.validate(lane)?;
        if let Some(lo) = self.lower_bound_ns
            && lo.as_nanos() > witness_upper.as_nanos()
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "future ancestor (N7): input known_at lower {} > witness upper {}",
                    lo.as_nanos(),
                    witness_upper.as_nanos()
                ),
                lane,
            ));
        }
        let hi = self.upper_bound_ns.ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "missing input known_at.upper_bound_ns cannot satisfy prospective chronology (N7 / OPEN-FCST-1)",
                lane,
            )
        })?;
        if hi.as_nanos() > witness_upper.as_nanos() {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "future ancestor (N7): input known_at upper {} > witness upper {}",
                    hi.as_nanos(),
                    witness_upper.as_nanos()
                ),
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
    /// Enforce all intrinsic commitment invariants matching BD-048 (`forecast_day1.rs:1279-1341`).
    pub fn validate_intrinsic(&self) -> Result<(), ForecastRegistryError> {
        if !EXPECTED_LANE_IDS.contains(&self.lane.as_str()) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unregistered lane `{}`", self.lane),
                "RL-AGG-01",
            ));
        }
        if self.schema != FORECAST_COMMITMENT_SCHEMA {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unexpected commitment schema `{}`", self.schema),
                &self.lane,
            ));
        }
        validate_safe_opportunity_id(&self.opportunity, &self.lane)?;
        let non_empty: [(&str, &str); 6] = [
            ("author", &self.author),
            ("segment", &self.segment),
            ("unit", &self.unit),
            ("target_vintage", &self.target_vintage),
            ("resolver", &self.resolver),
            ("lane", &self.lane),
        ];
        for (field, val) in non_empty {
            if val.trim().is_empty() {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("commitment `{field}` must be non-empty"),
                    &self.lane,
                ));
            }
        }
        if self.baseline.trim().is_empty() {
            return Err(ForecastRegistryError::baseline_conflict(
                "commitment `baseline` must be non-empty",
                &self.opportunity,
            ));
        }
        if self.distribution_manifest.role != StreamRole::Distribution {
            return Err(ForecastRegistryError::chronology_or_roster(
                "distribution_manifest must have role `distribution`",
                &self.lane,
            ));
        }
        if self.baseline_manifest.role != StreamRole::Baseline {
            return Err(ForecastRegistryError::chronology_or_roster(
                "baseline_manifest must have role `baseline`",
                &self.lane,
            ));
        }
        if self.input_manifest.role != StreamRole::AsOfInputs {
            return Err(ForecastRegistryError::chronology_or_roster(
                "input_manifest must have role `as_of_inputs`",
                &self.lane,
            ));
        }
        for m in [
            &self.distribution_manifest,
            &self.baseline_manifest,
            &self.input_manifest,
        ] {
            if m.byte_len > MAX_SAFE_JSON_INT as u64 {
                return Err(ForecastRegistryError::wire(
                    "manifest byte_len exceeds safe JSON integer range",
                ));
            }
        }
        self.known_at.validate(&self.lane)?;
        Ok(())
    }

    pub fn canonical_bytes_and_digest(
        &self,
    ) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        self.validate_intrinsic()?;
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
        self.distribution_manifest.verify_bytes(
            StreamRole::Distribution,
            distribution_bytes,
            &self.lane,
        )?;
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

// ---------------------------------------------------------------------------
// Witness trust root, intake witness, and publication witness (OPEN-FCST-1)
// ---------------------------------------------------------------------------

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
    /// Rule for the time proofs of intake witnesses. It is not part of the file: every loaded
    /// configuration gets [`ANCHOR_POLICY`], and a file that names a policy is refused.
    #[serde(skip, default = "live_anchor_policy")]
    pub anchor_policy: AnchorPolicy,
}

const fn live_anchor_policy() -> AnchorPolicy {
    ANCHOR_POLICY
}

impl WitnessTrustConfig {
    /// Enforce non-empty trust-root identity fields, synthetic-mode policy, and valid
    /// non-weak Ed25519 key in live mode (matching BD-048 `forecast_day1.rs:1625-1644`).
    pub fn validate(&self, allow_synthetic: bool, lane: &str) -> Result<(), ForecastRegistryError> {
        if self.trust_root_id.trim().is_empty()
            || self.witness_principal.trim().is_empty()
            || self.verification_endpoint_or_key.trim().is_empty()
        {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "witness trust configuration has empty required fields (OPEN-FCST-1)",
                lane,
            ));
        }
        if self.synthetic_fixture_only && !allow_synthetic {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "synthetic fixture trust root cannot verify a live capture (OPEN-FCST-1)",
                lane,
            ));
        }
        if !self.synthetic_fixture_only {
            parse_ed25519_key(&self.verification_endpoint_or_key, lane)?;
        }
        Ok(())
    }
}

/// Load owner-provisioned witness trust configuration ONLY from an explicit `--witness-config`
/// path or `FQUARRY_FORECAST_WITNESS_CONFIG` env var (`OPEN-FCST-1`).
///
/// Never reads a `trust_root.json` inside an untrusted tape directory. Fails closed with
/// `FQUARRY-REF-308` (exit 8) when absent, unreadable, symlinked, or malformed.
pub fn load_external_witness_trust_config(
    cli_path: Option<&Path>,
    env_path: Option<&str>,
    allow_synthetic: bool,
    lane: &str,
) -> Result<WitnessTrustConfig, ForecastRegistryError> {
    let resolved: PathBuf = match (cli_path, env_path) {
        (Some(p), _) => p.to_path_buf(),
        (None, Some(e)) if !e.trim().is_empty() => PathBuf::from(e),
        _ => {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "independent witness trust root not configured (pass --witness-config or set {WITNESS_CONFIG_ENV_VAR}; never read from tape directory; OPEN-FCST-1)"
                ),
                lane,
            ));
        }
    };
    let meta = fs::symlink_metadata(&resolved).map_err(|e| {
        ForecastRegistryError::unwitnessed_or_late(
            format!(
                "independent witness trust root `{}` unavailable ({e}) (OPEN-FCST-1)",
                resolved.display()
            ),
            lane,
        )
    })?;
    if !meta.file_type().is_file() {
        return Err(ForecastRegistryError::unwitnessed_or_late(
            format!(
                "independent witness trust root `{}` must be a regular non-symlink file",
                resolved.display()
            ),
            lane,
        ));
    }
    let raw = fs::read(&resolved).map_err(|e| {
        ForecastRegistryError::unwitnessed_or_late(
            format!(
                "unable to read witness trust root `{}`: {e}",
                resolved.display()
            ),
            lane,
        )
    })?;
    let jcs = canonicalize_jcs(&raw, FORECAST_BUDGET)
        .map_err(|e| ForecastRegistryError::unwitnessed_or_late(e.message, lane))?;
    let (trust, _): (WitnessTrustConfig, _) = from_strict_json(&jcs, FORECAST_BUDGET)
        .map_err(|e| ForecastRegistryError::unwitnessed_or_late(e.message, lane))?;
    trust.validate(allow_synthetic, lane)?;
    Ok(trust)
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
    ///
    /// Under a live trust root, `time_evidence` must hold the bytes of the [`TimeEvidence`] from
    /// which the upper time bound is recomputed. The signature alone shows who accepted the
    /// commitment, not when it existed.
    pub fn verify_against_trust_root(
        &self,
        time_evidence: Option<&[u8]>,
        trust: &WitnessTrustConfig,
        expected_commitment_digest: &WireDigest,
        author: &str,
        allow_synthetic: bool,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        trust.validate(allow_synthetic, lane)?;
        if self.witness_id.trim().is_empty() {
            return Err(ForecastRegistryError::unwitnessed_or_late(
                "witness_id must be non-empty",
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
            verify_ed25519_signature(&vk, &self.signing_preimage()?, sig_meta, lane)?;
            self.verify_time_evidence(time_evidence, &trust.anchor_policy, &vk, lane)?;
        }
        Ok(())
    }

    /// Recompute the upper time bound from the stored proof bytes, offline (ADR-FCST-02). The
    /// bound that the witness states is only compared with the result.
    fn verify_time_evidence(
        &self,
        raw: Option<&[u8]>,
        policy: &AnchorPolicy,
        key: &VerifyingKey,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        let refused = |problem: String| {
            ForecastRegistryError::unwitnessed_or_late(
                format!("time evidence of witness `{}`: {problem}", self.witness_id),
                lane,
            )
        };
        let malformed = |e: WireError| refused(e.message);
        let raw = raw.ok_or_else(|| {
            refused("absent; the signature alone does not show when the commitment existed".into())
        })?;
        let evidence = TimeEvidence::decode(raw).map_err(malformed)?;
        let preimage = evidence.manifest.signing_preimage().map_err(malformed)?;
        key.verify_strict(
            &preimage,
            &Signature::from_bytes(&evidence.manifest_signature.0),
        )
        .map_err(|e| refused(format!("manifest signature: {e}")))?;
        if evidence.proof.digest().map_err(malformed)?.to_string() != self.proof_digest.as_str() {
            return Err(refused(
                "it holds another proof than the one the witness signed".into(),
            ));
        }
        let commitment = HexBytes::parse(self.commitment_digest.as_str()).map_err(malformed)?;
        let proven = evidence
            .verify(CommitmentKind::Forecast, &commitment, policy)
            .map_err(malformed)?
            .upper_time_bound;
        if self.upper_time_bound_ns != Some(proven) {
            return Err(refused(format!(
                "the stated upper bound differs from the recomputed {}",
                proven.as_nanos()
            )));
        }
        Ok(())
    }
}

/// Independently signed publication witness binding one opportunity to the archived outcome
/// artifact, its source cell and edition, whether that artifact holds the first print, and its
/// defensible earliest-disclosure lower bound (`ADR-FCST-02`, `ADR-DATA-07`).
///
/// The witness names its subject: rows of one lane share edition labels, so an artifact witnessed
/// for one row says nothing about another. It also signs `first_print_available`, because a missing
/// first print closes the row with its score withheld and only the witness may say so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicationWitnessRecord {
    pub witness_id: String,
    pub witness_principal: String,
    pub trust_root_id: String,
    pub opportunity: String,
    pub cell: String,
    pub artifact_digest: WireDigest,
    pub edition: String,
    pub first_print_available: bool,
    pub purpose: String,
    pub time_proof_source: TimeProofSource,
    pub earliest_disclosure_lower_bound_ns: Option<PosixNanos>,
    pub proof_digest: WireDigest,
    pub signature: Option<WitnessSignature>,
}

impl PublicationWitnessRecord {
    pub fn signing_preimage(&self) -> Result<Vec<u8>, ForecastRegistryError> {
        #[derive(Serialize)]
        struct Body<'a> {
            witness_id: &'a str,
            witness_principal: &'a str,
            trust_root_id: &'a str,
            opportunity: &'a str,
            cell: &'a str,
            artifact_digest: &'a WireDigest,
            edition: &'a str,
            first_print_available: bool,
            purpose: &'a str,
            time_proof_source: TimeProofSource,
            earliest_disclosure_lower_bound_ns: Option<PosixNanos>,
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
            schema: PUBLICATION_WITNESS_SCHEMA,
            purpose: PUBLICATION_SIGNING_PURPOSE,
            body: Body {
                witness_id: &self.witness_id,
                witness_principal: &self.witness_principal,
                trust_root_id: &self.trust_root_id,
                opportunity: &self.opportunity,
                cell: &self.cell,
                artifact_digest: &self.artifact_digest,
                edition: &self.edition,
                first_print_available: self.first_print_available,
                purpose: &self.purpose,
                time_proof_source: self.time_proof_source,
                earliest_disclosure_lower_bound_ns: self.earliest_disclosure_lower_bound_ns,
                proof_digest: &self.proof_digest,
            },
        };
        let jcs = to_jcs_bytes(&payload, FORECAST_BUDGET)?;
        let tag = PUBLICATION_WITNESS_SIGNING_DOMAIN_TAG.as_bytes();
        let mut out = Vec::with_capacity(8 + tag.len() + jcs.len());
        out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(&jcs);
        Ok(out)
    }

    pub fn verify_against_trust_root(
        &self,
        trust: &WitnessTrustConfig,
        snapshot: &MirrorSnapshotOutcome,
        allow_synthetic: bool,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        trust.validate(allow_synthetic, lane)?;
        if self.witness_id.trim().is_empty() || self.witness_id != snapshot.publication_witness_id {
            return Err(ForecastRegistryError::chronology_or_roster(
                "publication witness_id is empty or disagrees with snapshot publication_witness_id",
                lane,
            ));
        }
        if self.trust_root_id != trust.trust_root_id
            || self.witness_principal != trust.witness_principal
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                "publication witness principal or trust_root_id does not match trust root",
                lane,
            ));
        }
        if self.purpose != PUBLICATION_SIGNING_PURPOSE {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unexpected publication witness purpose `{}`", self.purpose),
                lane,
            ));
        }
        if self.time_proof_source != TimeProofSource::IndependentWitness {
            return Err(ForecastRegistryError::chronology_or_roster(
                "publication witness cannot rely on host-clock timestamp (ADR-FCST-02 / E136)",
                lane,
            ));
        }
        if self.opportunity != snapshot.opportunity || self.cell != snapshot.cell {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "publication witness covers opportunity `{}` at cell `{}`, not `{}` at `{}`",
                    self.opportunity, self.cell, snapshot.opportunity, snapshot.cell
                ),
                lane,
            ));
        }
        if self.first_print_available != snapshot.first_print_available {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "publication witness says first_print_available = {}, the snapshot says {}",
                    self.first_print_available, snapshot.first_print_available
                ),
                lane,
            ));
        }
        if self.artifact_digest != snapshot.artifact_digest {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "publication witness artifact_digest {} != archived artifact {}",
                    self.artifact_digest, snapshot.artifact_digest
                ),
                lane,
            ));
        }
        if self.edition != snapshot.edition {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "publication witness edition `{}` != snapshot edition `{}`",
                    self.edition, snapshot.edition
                ),
                lane,
            ));
        }
        if self.earliest_disclosure_lower_bound_ns != snapshot.earliest_disclosure_lower_bound_ns {
            return Err(ForecastRegistryError::chronology_or_roster(
                "publication witness earliest_disclosure_lower_bound_ns disagrees with snapshot",
                lane,
            ));
        }
        if !trust.synthetic_fixture_only {
            let vk = parse_ed25519_key(&trust.verification_endpoint_or_key, lane)?;
            let sig_meta = self.signature.as_ref().ok_or_else(|| {
                ForecastRegistryError::chronology_or_roster(
                    "live publication witness record is missing Ed25519 signature",
                    lane,
                )
            })?;
            verify_ed25519_signature(&vk, &self.signing_preimage()?, sig_meta, lane).map_err(
                |e| {
                    ForecastRegistryError::chronology_or_roster(
                        format!("publication witness signature invalid: {}", e.message()),
                        lane,
                    )
                },
            )?;
        }
        Ok(())
    }
}

fn verify_ed25519_signature(
    vk: &VerifyingKey,
    preimage: &[u8],
    sig_meta: &WitnessSignature,
    lane: &str,
) -> Result<(), ForecastRegistryError> {
    if sig_meta.algorithm != WITNESS_SIGNATURE_ALGORITHM_ED25519 {
        return Err(ForecastRegistryError::unwitnessed_or_late(
            format!(
                "unsupported witness signature algorithm `{}`",
                sig_meta.algorithm
            ),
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
    vk.verify_strict(preimage, &sig).map_err(|_| {
        ForecastRegistryError::unwitnessed_or_late(
            "Ed25519 witness signature verification failed",
            lane,
        )
    })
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

// ---------------------------------------------------------------------------
// BD-048 Day-1 tape header & evidenced source disposition records
// ---------------------------------------------------------------------------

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

/// Evidenced source disposition for a non-committed row (wire-compatible with BD-048).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowDispositionRecord {
    pub opportunity: String,
    pub kind: OpportunityDisposition,
    pub evidence_summary: String,
    pub evidence_digest: Option<WireDigest>,
    pub refusal_code: Option<String>,
}

impl RowDispositionRecord {
    /// Validate an explicit tape disposition record.
    ///
    /// Bare `Resolved` is unconditionally refused here: `Resolved` may ONLY be minted by
    /// `resolve_against_snapshot` with a verified [`ResolutionReceipt`].
    pub fn validate(&self, lane: &str) -> Result<(), ForecastRegistryError> {
        validate_safe_opportunity_id(&self.opportunity, lane)?;
        if self.evidence_summary.trim().is_empty() {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "disposition for `{}` must carry non-empty evidence_summary",
                    self.opportunity
                ),
                lane,
            ));
        }
        if self.kind == OpportunityDisposition::Resolved {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "explicit disposition for `{}` cannot claim `resolved` without a verified ResolutionReceipt (INV-FCST-2)",
                    self.opportunity
                ),
                lane,
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TapeTrustStatus {
    OwnerWitnessProvisioned,
    RetrospectiveOnlyOwnerWitnessAbsent,
    SyntheticFixtureOnly,
}

impl TapeTrustStatus {
    pub fn for_roster(roster_synthetic: bool, witness_config: Option<&WitnessTrustConfig>) -> Self {
        match (roster_synthetic, witness_config) {
            (true, _) => Self::SyntheticFixtureOnly,
            (false, Some(cfg)) if !cfg.synthetic_fixture_only => Self::OwnerWitnessProvisioned,
            (false, _) => Self::RetrospectiveOnlyOwnerWitnessAbsent,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TapeEntryIndex {
    pub opportunity: String,
    pub kind: String,
    pub manifest_path: String,
    pub manifest_digest: WireDigest,
    pub witness_path: Option<String>,
    pub witness_digest: Option<WireDigest>,
    pub distribution_path: Option<String>,
    pub baseline_path: Option<String>,
    pub input_path: Option<String>,
}

/// Wire-compatible BD-048 `tape_header.json` (`xtask::forecast_day1::Day1TapeHeader`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day1TapeHeader {
    pub schema: String,
    pub codec_version: String,
    pub digest_algorithm: String,
    pub lanes_file_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub synthetic: bool,
    pub trust_status: TapeTrustStatus,
    pub due_rows: u64,
    pub committed_rows: u64,
    pub disposition_rows: u64,
    pub open_rows: u64,
    pub entries: Vec<TapeEntryIndex>,
}

impl Day1TapeHeader {
    pub fn validate(
        &self,
        expected_lanes_digest: &WireDigest,
    ) -> Result<(), ForecastRegistryError> {
        if self.schema != FORECAST_TAPE_HEADER_SCHEMA {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unexpected tape header schema `{}`", self.schema),
                "RL-AGG-01",
            ));
        }
        if self.codec_version != CODEC_VERSION {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "unexpected codec_version `{}`, expected `{CODEC_VERSION}`",
                    self.codec_version
                ),
                "RL-AGG-01",
            ));
        }
        if self.digest_algorithm != DIGEST_ALGORITHM {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "unexpected digest_algorithm `{}`, expected `{DIGEST_ALGORITHM}`",
                    self.digest_algorithm
                ),
                "RL-AGG-01",
            ));
        }
        if &self.lanes_file_digest != expected_lanes_digest {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "tape header lanes_file_digest {} != canonical forecast_lanes.toml digest {}",
                    self.lanes_file_digest, expected_lanes_digest
                ),
                "RL-AGG-01",
            ));
        }
        Ok(())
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
    pub baseline_digest: WireDigest,
    pub inputs: EvidenceCutId,
    pub resolver: String,
    pub commitment: WireDigest,
    pub witness: String,
    pub witness_upper_bound_ns: PosixNanos,
    pub valid_at: PosixNanos,
    pub known_at: ExternalAvailabilityBound,
    pub cas_commitment_ref: WireDigest,
    pub cas_distribution_ref: WireDigest,
    pub cas_baseline_ref: WireDigest,
    pub cas_inputs_ref: WireDigest,
    pub cas_witness_ref: WireDigest,
    /// Absent only under a synthetic trust root, which has no time proofs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cas_time_evidence_ref: Option<WireDigest>,
}

/// Exact proper-score result for the frozen `brier_exact_ratio` rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrierScore {
    pub forecast_probability: ExactRatio,
    pub baseline_probability: ExactRatio,
    pub actual_outcome: bool,
    pub forecast_loss: ExactRatio,
    pub baseline_loss: ExactRatio,
    /// Signed baseline loss minus forecast loss; positive means a lower forecast loss.
    pub improvement: ExactRatio,
}

/// Exact proper-score result for the frozen finite discrete CRPS rule, in target scaled units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CrpsScore {
    pub actual_value_scaled: ExactI128,
    pub forecast_loss_scaled: ExactRatio,
    pub baseline_loss_scaled: ExactRatio,
    /// Signed baseline loss minus forecast loss; positive means a lower forecast loss.
    pub improvement_scaled: ExactRatio,
}

impl<'de> Deserialize<'de> for CrpsScore {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            actual_value_scaled: ExactI128,
            forecast_loss_scaled: ExactRatio,
            baseline_loss_scaled: ExactRatio,
            improvement_scaled: ExactRatio,
        }
        struct ObjectVisitor;
        impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
            type Value = CrpsScore;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a named exact CRPS score object")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                let fields =
                    Fields::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                Ok(CrpsScore {
                    actual_value_scaled: fields.actual_value_scaled,
                    forecast_loss_scaled: fields.forecast_loss_scaled,
                    baseline_loss_scaled: fields.baseline_loss_scaled,
                    improvement_scaled: fields.improvement_scaled,
                })
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

/// Verbatim §11.4 `ResolutionReceipt` retaining the actual edition and exact score metadata.
///
/// Predictions are decoded from the committed CAS distribution and baseline streams, never from
/// caller-supplied snapshot fields. Brier and CRPS receipts leave all five point-score fields empty.
/// Absent optional score objects are omitted, preserving the exact legacy MAE and Brier encodings.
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
    #[serde(default, with = "opt_i128_str")]
    pub forecast_value_scaled: Option<i128>,
    #[serde(default, with = "opt_i128_str")]
    pub baseline_value_scaled: Option<i128>,
    #[serde(default, with = "opt_i128_str")]
    pub actual_value_scaled: Option<i128>,
    #[serde(default, with = "opt_u128_str")]
    pub abs_error_forecast_scaled: Option<u128>,
    #[serde(default, with = "opt_u128_str")]
    pub abs_error_baseline_scaled: Option<u128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brier_score: Option<BrierScore>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crps_score: Option<CrpsScore>,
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
// Raw BD-048 Day-1 tape reader & exact-byte CAS importer
// ---------------------------------------------------------------------------

/// Raw Day-1 commitment bundle to import byte-for-byte into CAS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawTapeEntry {
    pub commitment_raw_bytes: Vec<u8>,
    pub distribution_bytes: Vec<u8>,
    pub baseline_bytes: Vec<u8>,
    pub input_bytes: Vec<u8>,
    pub witness_raw_bytes: Vec<u8>,
    /// Bytes of the [`TimeEvidence`] beside the witness record. A live trust root requires them.
    pub time_evidence: Option<Vec<u8>>,
}

/// Read a standalone, externally witnessed registration bundle. The six fixed filenames are
/// bytes to verify, never a source of trust configuration or a replacement opportunity roster.
pub fn read_witnessed_entry_dir(path: &Path) -> Result<RawTapeEntry, ForecastRegistryError> {
    use std::io::Read;

    ensure_non_symlink_dir(path)?;
    let read = |name: &str| -> Result<Vec<u8>, ForecastRegistryError> {
        let file_path = path.join(name);
        let meta = fs::symlink_metadata(&file_path)
            .map_err(|e| ForecastRegistryError::io(format!("read entry metadata: {e}")))?;
        let limit = 2 * 1024 * 1024;
        if !meta.file_type().is_file() || meta.len() > limit {
            return Err(ForecastRegistryError::chronology_or_roster(
                "witnessed entry streams must be regular non-symlink files of at most 2 MiB",
                "RL-AGG-01",
            ));
        }
        let file = fs::File::open(&file_path)
            .map_err(|e| ForecastRegistryError::io(format!("open entry stream: {e}")))?;
        let mut bytes = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| ForecastRegistryError::io(format!("read entry stream: {e}")))?;
        if bytes.len() as u64 > limit {
            return Err(ForecastRegistryError::chronology_or_roster(
                "witnessed entry stream exceeds 2 MiB",
                "RL-AGG-01",
            ));
        }
        Ok(bytes)
    };
    Ok(RawTapeEntry {
        commitment_raw_bytes: read("commitment.json")?,
        distribution_bytes: read("distribution.bin")?,
        baseline_bytes: read("baseline.bin")?,
        input_bytes: read("as_of_inputs.bin")?,
        witness_raw_bytes: read("witness.json")?,
        time_evidence: file_present(&path.join("witness.time.json"))?
            .then(|| read("witness.time.json"))
            .transpose()?,
    })
}

/// Complete Day-1 tape input to [`import_day1_tape_into_cas`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDay1Tape {
    pub roster_raw_bytes: Vec<u8>,
    pub entries: Vec<RawTapeEntry>,
    pub explicit_dispositions: BTreeMap<String, RowDispositionRecord>,
    pub is_original_capture: bool,
}

/// Outcome of importing a Day-1 tape into [`CasStore`] (and persisted state reconstructed
/// from [`ForecastTapeStore`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedForecastTape {
    pub roster: OpportunityRoster,
    pub roster_digest: WireDigest,
    pub roster_cas_ref: ExchangeRef,
    pub evidence_cut: EvidenceCutId,
    pub is_original_capture: bool,
    pub registrations: BTreeMap<String, ForecastRegistration>,
    pub dispositions: BTreeMap<String, OpportunityDisposition>,
    pub disposition_records: BTreeMap<String, RowDispositionRecord>,
    pub receipts: BTreeMap<String, ResolutionReceipt>,
    pub claim_families: ClaimFamilyRegistry,
}

/// Read and strictly verify a canonical BD-048 sealed tape directory on disk (`tape_header.json`,
/// `roster.json`, `commitments/<opp>/{commitment.json,distribution.bin,baseline.bin,as_of_inputs.bin}`,
/// `witnesses/<opp>.json`, and `dispositions/<opp>.json`).
///
/// Rejects stray commitment directories or disposition files outside the frozen roster, verifies
/// `lanes_file_digest == canonical_forecast_lanes_digest()`, verifies `header.trust_status` matches
/// `(roster.synthetic, trust)`, and derives `is_original_capture` strictly from the verified live
/// trust status (never from absence of a sentinel file).
pub fn read_bd048_tape_dir(
    tape_dir: &Path,
    trust: &WitnessTrustConfig,
    allow_synthetic: bool,
    expected_lanes_digest: Option<&WireDigest>,
) -> Result<RawDay1Tape, ForecastRegistryError> {
    if !tape_dir.is_dir() {
        return Err(ForecastRegistryError::io(format!(
            "forecast tape directory `{}` does not exist",
            tape_dir.display()
        )));
    }
    trust.validate(allow_synthetic, "RL-AGG-01")?;
    let lanes_digest = expected_lanes_digest
        .cloned()
        .unwrap_or_else(canonical_forecast_lanes_digest);

    let header_path = tape_dir.join("tape_header.json");
    let header_raw = read_regular_file(&header_path)?;
    let header_jcs = canonicalize_jcs(&header_raw, FORECAST_BUDGET)?;
    if header_raw != header_jcs {
        return Err(ForecastRegistryError::chronology_or_roster(
            "tape_header.json is not in canonical RFC 8785 JCS byte form",
            "RL-AGG-01",
        ));
    }
    let (header, _): (Day1TapeHeader, _) = from_strict_json(&header_jcs, FORECAST_BUDGET)?;
    header.validate(&lanes_digest)?;

    let roster_path = tape_dir.join("roster.json");
    let roster_raw_bytes = read_regular_file(&roster_path)?;
    let roster_jcs = canonicalize_jcs(&roster_raw_bytes, FORECAST_BUDGET)?;
    if roster_raw_bytes != roster_jcs {
        return Err(ForecastRegistryError::chronology_or_roster(
            "roster.json is not in canonical RFC 8785 JCS byte form",
            "RL-AGG-01",
        ));
    }
    let (roster, _): (OpportunityRoster, _) = from_strict_json(&roster_jcs, FORECAST_BUDGET)?;
    let (_, roster_digest) = roster.canonical_bytes_and_digest(Some(&lanes_digest))?;
    if header.roster_digest != roster_digest {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "tape_header.json roster_digest {} != recomputed {}",
                header.roster_digest, roster_digest
            ),
            "RL-AGG-01",
        ));
    }
    if header.synthetic != roster.synthetic {
        return Err(ForecastRegistryError::chronology_or_roster(
            "tape_header.json synthetic flag disagrees with roster.json",
            "RL-AGG-01",
        ));
    }
    if roster.synthetic && !allow_synthetic {
        return Err(ForecastRegistryError::chronology_or_roster(
            "synthetic fixture tape requires explicit allow_synthetic mode",
            "RL-AGG-01",
        ));
    }
    let expected_trust_status = TapeTrustStatus::for_roster(roster.synthetic, Some(trust));
    if header.trust_status != expected_trust_status {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "tape_header.json trust_status {:?} != recomputed {:?} under supplied witness trust config",
                header.trust_status, expected_trust_status
            ),
            "RL-AGG-01",
        ));
    }

    let known_opps: BTreeSet<&str> = roster.rows.iter().map(|r| r.opportunity.as_str()).collect();
    // Detect stray commitment directories or disposition files outside the frozen roster.
    let comm_root = tape_dir.join("commitments");
    if comm_root.is_dir() {
        for de in fs::read_dir(&comm_root)
            .map_err(|e| ForecastRegistryError::io(format!("read_dir commitments/: {e}")))?
        {
            let de = de.map_err(|e| ForecastRegistryError::io(format!("dir entry: {e}")))?;
            let name = de.file_name();
            let name_s = name.to_string_lossy();
            if !known_opps.contains(name_s.as_ref()) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unexpected commitment directory `{name_s}` outside frozen roster"),
                    "RL-AGG-01",
                ));
            }
        }
    }
    let disp_root = tape_dir.join("dispositions");
    if disp_root.is_dir() {
        for de in fs::read_dir(&disp_root)
            .map_err(|e| ForecastRegistryError::io(format!("read_dir dispositions/: {e}")))?
        {
            let de = de.map_err(|e| ForecastRegistryError::io(format!("dir entry: {e}")))?;
            let name = de.file_name();
            let name_s = name.to_string_lossy();
            let opp = name_s.strip_suffix(".json").unwrap_or(&name_s);
            if !known_opps.contains(opp) {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unexpected disposition file `{name_s}` outside frozen roster"),
                    "RL-AGG-01",
                ));
            }
        }
    }

    let mut entries = Vec::new();
    let mut explicit_dispositions = BTreeMap::new();
    let mut seen_entry_opps = BTreeSet::new();

    for idx in &header.entries {
        validate_safe_opportunity_id(&idx.opportunity, "RL-AGG-01")?;
        if !seen_entry_opps.insert(idx.opportunity.clone()) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "duplicate tape_header entry for opportunity `{}`",
                    idx.opportunity
                ),
                "RL-AGG-01",
            ));
        }
        let manifest_rel = validate_safe_tape_rel_path(&idx.manifest_path, "RL-AGG-01")?;
        match idx.kind.as_str() {
            "commitment" => {
                let commitment_raw_bytes = read_regular_file(&tape_dir.join(manifest_rel))?;
                let (comm, comm_jcs, comm_digest) =
                    decode_commitment_strict(&commitment_raw_bytes)?;
                if commitment_raw_bytes != comm_jcs || comm_digest != idx.manifest_digest {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "commitment `{}` bytes/digest mismatch vs tape_header.json",
                            idx.opportunity
                        ),
                        &comm.lane,
                    ));
                }
                if comm.opportunity != idx.opportunity {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "tape_header entry `{}` != commitment opportunity `{}`",
                            idx.opportunity, comm.opportunity
                        ),
                        &comm.lane,
                    ));
                }
                let dist_rel = idx.distribution_path.as_deref().ok_or_else(|| {
                    ForecastRegistryError::chronology_or_roster(
                        "commitment entry missing distribution_path",
                        &comm.lane,
                    )
                })?;
                let base_rel = idx.baseline_path.as_deref().ok_or_else(|| {
                    ForecastRegistryError::chronology_or_roster(
                        "commitment entry missing baseline_path",
                        &comm.lane,
                    )
                })?;
                let inp_rel = idx.input_path.as_deref().ok_or_else(|| {
                    ForecastRegistryError::chronology_or_roster(
                        "commitment entry missing input_path",
                        &comm.lane,
                    )
                })?;
                let wit_rel = idx.witness_path.as_deref().ok_or_else(|| {
                    ForecastRegistryError::unwitnessed_or_late(
                        "commitment entry missing witness_path",
                        &comm.lane,
                    )
                })?;
                let expected_wit_digest = idx.witness_digest.as_ref().ok_or_else(|| {
                    ForecastRegistryError::unwitnessed_or_late(
                        "commitment entry missing witness_digest",
                        &comm.lane,
                    )
                })?;
                let distribution_bytes = read_regular_file(
                    &tape_dir.join(validate_safe_tape_rel_path(dist_rel, &comm.lane)?),
                )?;
                let baseline_bytes = read_regular_file(
                    &tape_dir.join(validate_safe_tape_rel_path(base_rel, &comm.lane)?),
                )?;
                let input_bytes = read_regular_file(
                    &tape_dir.join(validate_safe_tape_rel_path(inp_rel, &comm.lane)?),
                )?;
                let witness_path = tape_dir.join(validate_safe_tape_rel_path(wit_rel, &comm.lane)?);
                let witness_raw_bytes = read_regular_file(&witness_path)?;
                let evidence_path = witness_path.with_extension("time.json");
                let time_evidence = file_present(&evidence_path)?
                    .then(|| read_regular_file(&evidence_path))
                    .transpose()?;
                let wit_jcs = canonicalize_jcs(&witness_raw_bytes, FORECAST_BUDGET)?;
                let wit_digest = digest_blake3(&wit_jcs);
                if &wit_digest != expected_wit_digest {
                    return Err(ForecastRegistryError::unwitnessed_or_late(
                        format!(
                            "witness `{}` digest mismatch (header {}, actual {})",
                            idx.opportunity, expected_wit_digest, wit_digest
                        ),
                        &comm.lane,
                    ));
                }
                entries.push(RawTapeEntry {
                    commitment_raw_bytes,
                    distribution_bytes,
                    baseline_bytes,
                    input_bytes,
                    witness_raw_bytes,
                    time_evidence,
                });
            }
            "disposition" => {
                let raw_disp = read_regular_file(&tape_dir.join(manifest_rel))?;
                let disp_jcs = canonicalize_jcs(&raw_disp, FORECAST_BUDGET)?;
                let disp_digest = digest_blake3(&disp_jcs);
                if disp_digest != idx.manifest_digest {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "disposition `{}` digest mismatch vs tape_header.json",
                            idx.opportunity
                        ),
                        "RL-AGG-01",
                    ));
                }
                let (rec, _): (RowDispositionRecord, _) =
                    from_strict_json(&disp_jcs, FORECAST_BUDGET)?;
                if rec.opportunity != idx.opportunity {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "disposition file binds `{}` != header `{}`",
                            rec.opportunity, idx.opportunity
                        ),
                        "RL-AGG-01",
                    ));
                }
                explicit_dispositions.insert(rec.opportunity.clone(), rec);
            }
            other => {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unknown tape_header entry kind `{other}`"),
                    "RL-AGG-01",
                ));
            }
        }
    }

    let is_original_capture = !roster.synthetic
        && !trust.synthetic_fixture_only
        && header.trust_status == TapeTrustStatus::OwnerWitnessProvisioned;

    Ok(RawDay1Tape {
        roster_raw_bytes,
        entries,
        explicit_dispositions,
        is_original_capture,
    })
}

fn read_regular_file(path: &Path) -> Result<Vec<u8>, ForecastRegistryError> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        ForecastRegistryError::io(format!("unable to stat `{}`: {e}", path.display()))
    })?;
    if !meta.file_type().is_file() {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!("`{}` must be a regular non-symlink file", path.display()),
            "RL-AGG-01",
        ));
    }
    fs::read(path)
        .map_err(|e| ForecastRegistryError::io(format!("unable to read `{}`: {e}", path.display())))
}

/// A tape without time evidence can still be read; the trust root decides whether it is needed.
fn file_present(path: &Path) -> Result<bool, ForecastRegistryError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(ForecastRegistryError::io(format!(
            "unable to stat `{}`: {e}",
            path.display()
        ))),
    }
}

/// Validated pre-persistence entry produced during Phase 1 of [`import_day1_tape_into_cas`].
struct ValidatedEntry {
    commitment: ForecastCommitment,
    commitment_digest: WireDigest,
    witness: IntakeWitnessRecord,
    witness_upper: PosixNanos,
    raw: RawTapeEntry,
}

struct ValidatedTape {
    roster: OpportunityRoster,
    roster_digest: WireDigest,
    validated_dispositions: BTreeMap<String, RowDispositionRecord>,
    validated_entries: Vec<ValidatedEntry>,
}

fn segment_of(registration: &ForecastRegistration) -> (&String, LeadClass) {
    (&registration.segment, registration.lead_class)
}

/// Refuses a nowcast in a segment of strict forecasts, and the reverse (ADR-FCST-01). `admitted` holds the segment and
/// lead class of every forecast before this one.
fn require_one_lead_class<'a>(
    mut admitted: impl Iterator<Item = (&'a String, LeadClass)>,
    (segment, lead_class): (&String, LeadClass),
    lane: &str,
) -> Result<(), ForecastRegistryError> {
    if admitted.any(|(other, its_class)| other == segment && its_class != lead_class) {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "segment `{segment}` holds both lead classes: a nowcast needs a segment of its own (ADR-FCST-01)"
            ),
            lane,
        ));
    }
    Ok(())
}

/// Phase-1 pure in-memory validation of a complete [`RawDay1Tape`] BEFORE any CAS or journal write.
fn validate_raw_tape(
    tape: &RawDay1Tape,
    trust: &WitnessTrustConfig,
    baseline_override: Option<(&str, &str)>,
    allow_synthetic: bool,
    expected_lanes_digest: Option<&WireDigest>,
) -> Result<ValidatedTape, ForecastRegistryError> {
    trust.validate(allow_synthetic, "RL-AGG-01")?;
    let lanes_digest = expected_lanes_digest
        .cloned()
        .unwrap_or_else(canonical_forecast_lanes_digest);

    let roster_jcs = canonicalize_jcs(&tape.roster_raw_bytes, FORECAST_BUDGET)?;
    let (roster, _): (OpportunityRoster, _) = from_strict_json(&roster_jcs, FORECAST_BUDGET)?;
    let (_, roster_digest) = roster.canonical_bytes_and_digest(Some(&lanes_digest))?;

    if roster.synthetic && !allow_synthetic {
        return Err(ForecastRegistryError::chronology_or_roster(
            "synthetic fixture roster requires explicit allow_synthetic mode",
            "RL-AGG-01",
        ));
    }
    if trust.synthetic_fixture_only && !roster.synthetic {
        return Err(ForecastRegistryError::unwitnessed_or_late(
            "synthetic fixture trust root cannot verify a non-synthetic roster (OPEN-FCST-1)",
            "RL-AGG-01",
        ));
    }

    // Validate all explicit dispositions up front (no bare `Resolved`, all must be in roster).
    let mut validated_dispositions: BTreeMap<String, RowDispositionRecord> = BTreeMap::new();
    for (opp_key, rec) in &tape.explicit_dispositions {
        if opp_key != &rec.opportunity {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "explicit disposition map key `{opp_key}` disagrees with record opportunity `{}`",
                    rec.opportunity
                ),
                "RL-AGG-01",
            ));
        }
        let row = roster.row_by_id(&rec.opportunity).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "explicit disposition references opportunity `{}` absent from frozen roster",
                    rec.opportunity
                ),
                "RL-AGG-01",
            )
        })?;
        rec.validate(&row.lane)?;
        validated_dispositions.insert(rec.opportunity.clone(), rec.clone());
    }

    // Validate every commitment entry completely before persisting anything.
    let mut validated_entries: Vec<ValidatedEntry> = Vec::with_capacity(tape.entries.len());
    let mut seen_entry_opps: BTreeSet<String> = BTreeSet::new();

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
            entry.time_evidence.as_deref(),
            trust,
            &commitment_digest,
            &commitment.author,
            allow_synthetic,
            &commitment.lane,
        )?;

        // 4. Verify opportunity roster fields, duplicate prevention & frozen baseline (221 on conflict).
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
        if !seen_entry_opps.insert(commitment.opportunity.clone()) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "duplicate commitment entry for opportunity `{}` in Day-1 tape",
                    commitment.opportunity
                ),
                &commitment.lane,
            ));
        }
        if validated_dispositions.contains_key(&commitment.opportunity) {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "opportunity `{}` appears in both commitments and explicit dispositions (INV-FCST-2)",
                    commitment.opportunity
                ),
                &commitment.lane,
            ));
        }
        let effective_baseline = match baseline_override {
            Some((target_opp, override_base)) if target_opp == commitment.opportunity => {
                override_base
            }
            _ => commitment.baseline.as_str(),
        };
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
        require_one_lead_class(
            validated_entries
                .iter()
                .map(|e| (&e.commitment.segment, e.commitment.lead_class)),
            (&commitment.segment, commitment.lead_class),
            &commitment.lane,
        )?;

        // 5. Chronology checks (N1 late -> 308; N5 early disclosure -> 222; StrictForesight valid_at -> 222; N7 known_at -> 222).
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
        if commitment.lead_class == LeadClass::StrictForesight
            && witness_upper.as_nanos() >= commitment.valid_at.as_nanos()
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "StrictForesight cutoff violation: witness upper {} >= period start valid_at {} (ADR-FCST-01)",
                    witness_upper.as_nanos(),
                    commitment.valid_at.as_nanos()
                ),
                &commitment.lane,
            ));
        }
        commitment
            .known_at
            .verify_precedes_witness(witness_upper, &commitment.lane)?;

        // Verify committed distribution and baseline streams parse cleanly before admission.
        validate_committed_prediction(&entry.distribution_bytes, StreamRole::Distribution, row)?;
        validate_committed_prediction(&entry.baseline_bytes, StreamRole::Baseline, row)?;

        validated_entries.push(ValidatedEntry {
            commitment,
            commitment_digest,
            witness,
            witness_upper,
            raw: entry.clone(),
        });
    }

    Ok(ValidatedTape {
        roster,
        roster_digest,
        validated_dispositions,
        validated_entries,
    })
}

/// Import a BD-048 Day-1 forecast tape byte-for-byte into `cas` (§11.4, GATE-FCST-01).
///
/// **Atomic pre-validation:** validates trust config, roster + `lanes_file_digest`, all explicit
/// dispositions, and EVERY commitment entry (JCS preimage, pinned stream lengths/digests, Ed25519
/// witness signature, roster alignment, baseline, `StrictForesight` `valid_at`, `known_at` N7,
/// N1 deadline, N5 early disclosure) COMPLETELY IN MEMORY before writing a single byte to `cas`.
pub fn import_day1_tape_into_cas(
    cas: &CasStore,
    tape: &RawDay1Tape,
    trust: &WitnessTrustConfig,
    evidence_cut: &EvidenceCutId,
    baseline_override: Option<(&str, &str)>,
    allow_synthetic: bool,
    expected_lanes_digest: Option<&WireDigest>,
) -> Result<ImportedForecastTape, ForecastRegistryError> {
    let ValidatedTape {
        roster,
        roster_digest,
        validated_dispositions,
        validated_entries,
    } = validate_raw_tape(
        tape,
        trust,
        baseline_override,
        allow_synthetic,
        expected_lanes_digest,
    )?;

    // Phase 2: all validations passed — persist raw byte streams verbatim into CasStore.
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
    let mut dispositions: BTreeMap<String, OpportunityDisposition> = validated_dispositions
        .iter()
        .map(|(k, v)| (k.clone(), v.kind))
        .collect();

    for ve in validated_entries {
        let reg = persist_validated_entry(cas, &roster_cas_ref, evidence_cut, ve)?;
        dispositions.insert(reg.opportunity.clone(), OpportunityDisposition::Pending);
        registrations.insert(reg.opportunity.clone(), reg);
    }

    let is_original_capture = tape.is_original_capture && !roster.synthetic;
    Ok(ImportedForecastTape {
        roster,
        roster_digest,
        roster_cas_ref,
        evidence_cut: evidence_cut.clone(),
        is_original_capture,
        registrations,
        dispositions,
        disposition_records: validated_dispositions,
        receipts: BTreeMap::new(),
        claim_families: ClaimFamilyRegistry::default(),
    })
}

fn persist_validated_entry(
    cas: &CasStore,
    roster_cas_ref: &ExchangeRef,
    evidence_cut: &EvidenceCutId,
    ve: ValidatedEntry,
) -> Result<ForecastRegistration, ForecastRegistryError> {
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
    let cas_commitment_ref = put_raw("forecast_commitment_raw", &ve.raw.commitment_raw_bytes)?;
    let cas_distribution_ref = put_raw("forecast_distribution_raw", &ve.raw.distribution_bytes)?;
    let cas_baseline_ref = put_raw("forecast_baseline_raw", &ve.raw.baseline_bytes)?;
    let cas_inputs_ref = put_raw("forecast_inputs_raw", &ve.raw.input_bytes)?;
    let cas_witness_ref = put_raw("forecast_witness_raw", &ve.raw.witness_raw_bytes)?;
    let cas_time_evidence_ref = ve
        .raw
        .time_evidence
        .as_deref()
        .map(|raw| put_raw("forecast_time_evidence_raw", raw))
        .transpose()?;

    Ok(ForecastRegistration {
        id: format!("fcst.{}", &ve.commitment_digest.as_str()[..16]),
        opportunity: ve.commitment.opportunity.clone(),
        author: ve.commitment.author.clone(),
        lane: ve.commitment.lane.clone(),
        segment: ve.commitment.segment.clone(),
        lead_class: ve.commitment.lead_class,
        unit: ve.commitment.unit.clone(),
        target_vintage: ve.commitment.target_vintage.clone(),
        model: ve.commitment.model.clone(),
        distribution: ve.commitment.distribution_manifest.blake3.clone(),
        baseline: ve.commitment.baseline.clone(),
        baseline_digest: ve.commitment.baseline_manifest.blake3.clone(),
        inputs: evidence_cut.clone(),
        resolver: ve.commitment.resolver.clone(),
        commitment: ve.commitment_digest,
        witness: ve.witness.witness_id.clone(),
        witness_upper_bound_ns: ve.witness_upper,
        valid_at: ve.commitment.valid_at,
        known_at: ve.commitment.known_at,
        cas_commitment_ref,
        cas_distribution_ref,
        cas_baseline_ref,
        cas_inputs_ref,
        cas_witness_ref,
        cas_time_evidence_ref,
    })
}

// ---------------------------------------------------------------------------
// Resolution against verified archived mirror snapshots (ADR-DATA-07)
// ---------------------------------------------------------------------------

/// Pinned mirror snapshot outcome offered to the §11 resolver (`ADR-DATA-07`).
///
/// Intentionally carries **NO** `forecast_value_scaled` or `baseline_value_scaled` fields:
/// those values are ALWAYS read and decoded from the committed CAS objects pinned before the
/// deadline (`reg.cas_distribution_ref`, `reg.cas_baseline_ref`), preventing post-outcome forgery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorSnapshotOutcome {
    pub opportunity: String,
    pub lane: String,
    pub edition: String,
    pub artifact_digest: WireDigest,
    pub cell: String,
    pub publication_witness_id: String,
    #[serde(default)]
    pub publication_witness: Option<PublicationWitnessRecord>,
    pub earliest_disclosure_lower_bound_ns: Option<PosixNanos>,
    pub first_print_available: bool,
    #[serde(default, with = "opt_i128_str")]
    pub actual_value_scaled: Option<i128>,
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

fn conservative_min_bound(a: Option<PosixNanos>, b: Option<PosixNanos>) -> Option<PosixNanos> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if x.as_nanos() <= y.as_nanos() { x } else { y }),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

fn require_supported_score(row: &OpportunityRow) -> Result<(), ForecastRegistryError> {
    if !matches!(
        row.scoring_baseline.scoring_rule.as_str(),
        "mae_exact_scaled" | BRIER_EXACT_RATIO_RULE | CRPS_DISCRETE_EXACT_RULE
    ) {
        return Err(ForecastRegistryError::promotion_or_coverage_missing(
            format!(
                "scoring rule `{}` for `{}` is not supported by the exact forecast scorers; the opportunity remains unscored",
                row.scoring_baseline.scoring_rule, row.opportunity
            ),
        ));
    }
    Ok(())
}

fn load_forecast_stream(
    cas: &CasStore,
    evidence_cut: &EvidenceCutId,
    roster_cas_ref: &WireDigest,
    purpose: &str,
    stream_ref: &WireDigest,
) -> Result<Vec<u8>, ForecastRegistryError> {
    let exp = ExchangeExpectation::new(
        purpose,
        evidence_cut,
        ExpectedParent::Head(roster_cas_ref.clone()),
        "bd020-importer",
        "public-monitor-lane",
        BodyEncoding::Opaque,
    )?;
    Ok(cas
        .get_exchange(&ExchangeRef::from_digest(stream_ref.clone()), &exp)?
        .body)
}

fn committed_prediction_bytes(
    cas: &CasStore,
    tape: &ImportedForecastTape,
    reg: &ForecastRegistration,
) -> Result<[Vec<u8>; 2], ForecastRegistryError> {
    let mut streams = [Vec::new(), Vec::new()];
    for (index, (purpose, stream_ref, digest)) in [
        (
            "forecast_distribution_raw",
            &reg.cas_distribution_ref,
            &reg.distribution,
        ),
        (
            "forecast_baseline_raw",
            &reg.cas_baseline_ref,
            &reg.baseline_digest,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let bytes = load_forecast_stream(
            cas,
            &reg.inputs,
            tape.roster_cas_ref.digest(),
            purpose,
            stream_ref,
        )?;
        if &digest_blake3(&bytes) != digest {
            return Err(ForecastRegistryError::chronology_or_roster(
                "CAS forecast stream disagrees with its committed registration digest",
                &reg.lane,
            ));
        }
        streams[index] = bytes;
    }
    Ok(streams)
}

fn committed_point_values(
    cas: &CasStore,
    tape: &ImportedForecastTape,
    reg: &ForecastRegistration,
) -> Result<(i128, i128), ForecastRegistryError> {
    let [forecast, baseline] = committed_prediction_bytes(cas, tape, reg)?;
    Ok((
        decode_committed_scaled_value(&forecast, StreamRole::Distribution, &reg.lane)?,
        decode_committed_scaled_value(&baseline, StreamRole::Baseline, &reg.lane)?,
    ))
}

fn committed_brier_score(
    cas: &CasStore,
    tape: &ImportedForecastTape,
    reg: &ForecastRegistration,
    actual: i128,
) -> Result<BrierScore, ForecastRegistryError> {
    let [forecast, baseline] = committed_prediction_bytes(cas, tape, reg)?;
    score_brier_exact(
        decode_committed_probability(&forecast, StreamRole::Distribution, &reg.lane)?,
        decode_committed_probability(&baseline, StreamRole::Baseline, &reg.lane)?,
        actual,
        &reg.lane,
    )
}

fn committed_crps_score(
    cas: &CasStore,
    tape: &ImportedForecastTape,
    reg: &ForecastRegistration,
    actual: i128,
) -> Result<CrpsScore, ForecastRegistryError> {
    let [forecast, baseline] = committed_prediction_bytes(cas, tape, reg)?;
    let forecast =
        decode_committed_discrete_distribution(&forecast, StreamRole::Distribution, &reg.lane)?;
    let baseline =
        decode_committed_discrete_distribution(&baseline, StreamRole::Baseline, &reg.lane)?;
    score_crps_exact(&forecast, &baseline, actual, &reg.lane)
}

// Reopening establishes consistency with retained bytes, not a new trust-root verification.
fn verify_recorded_registration(
    cas: &CasStore,
    roster: &OpportunityRoster,
    roster_digest: &WireDigest,
    roster_cas_ref: &WireDigest,
    evidence_cut: &EvidenceCutId,
    reg: &ForecastRegistration,
) -> Result<(), ForecastRegistryError> {
    let load = |purpose, stream_ref| {
        load_forecast_stream(cas, evidence_cut, roster_cas_ref, purpose, stream_ref)
    };
    let commitment_bytes = load("forecast_commitment_raw", &reg.cas_commitment_ref)?;
    let (commitment, _, digest) = decode_commitment_strict(&commitment_bytes)?;
    let distribution = load("forecast_distribution_raw", &reg.cas_distribution_ref)?;
    let baseline = load("forecast_baseline_raw", &reg.cas_baseline_ref)?;
    commitment.verify_pinned_streams(
        &distribution,
        &baseline,
        &load("forecast_inputs_raw", &reg.cas_inputs_ref)?,
    )?;
    let witness_bytes = load("forecast_witness_raw", &reg.cas_witness_ref)?;
    let witness_jcs = canonicalize_jcs(&witness_bytes, FORECAST_BUDGET)?;
    let (witness, _): (IntakeWitnessRecord, _) = from_strict_json(&witness_jcs, FORECAST_BUDGET)?;
    let holds_signed_proof = match &reg.cas_time_evidence_ref {
        Some(stream_ref) => {
            let evidence = TimeEvidence::decode(&load("forecast_time_evidence_raw", stream_ref)?)?;
            evidence.proof.digest()?.to_string() == witness.proof_digest.as_str()
        }
        // Only a synthetic roster is admitted without a time proof.
        None => roster.synthetic,
    };
    let row = roster.row_by_id(&reg.opportunity).ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "recorded registration is absent from the frozen roster",
            &reg.lane,
        )
    })?;
    validate_committed_prediction(&distribution, StreamRole::Distribution, row)?;
    validate_committed_prediction(&baseline, StreamRole::Baseline, row)?;

    if reg.id != format!("fcst.{}", &digest.as_str()[..16])
        || reg.commitment != digest
        || reg.opportunity != commitment.opportunity
        || reg.author != commitment.author
        || reg.lane != commitment.lane
        || reg.segment != commitment.segment
        || reg.lead_class != commitment.lead_class
        || reg.unit != commitment.unit
        || reg.target_vintage != commitment.target_vintage
        || reg.model != commitment.model
        || reg.distribution != commitment.distribution_manifest.blake3
        || reg.baseline != commitment.baseline
        || reg.baseline_digest != commitment.baseline_manifest.blake3
        || &reg.inputs != evidence_cut
        || reg.resolver != commitment.resolver
        || reg.valid_at != commitment.valid_at
        || reg.known_at != commitment.known_at
        || reg.witness != witness.witness_id
        || Some(reg.witness_upper_bound_ns) != witness.upper_time_bound_ns
        || !holds_signed_proof
        || witness.commitment_digest != digest
        || witness.purpose != COMMITMENT_SIGNING_PURPOSE
        || witness.time_proof_source != TimeProofSource::IndependentWitness
        || witness.witness_id.trim().is_empty()
        || witness.trust_root_id.trim().is_empty()
        || witness.witness_principal.trim().is_empty()
        || witness.witness_principal == reg.author
        || &commitment.roster_digest != roster_digest
        || reg.author == roster.roster_principal
        || reg.lane != row.lane
        || reg.lead_class != row.lead_class
        || reg.unit != row.publisher_unit
        || reg.target_vintage != row.outcome_vintage
        || reg.resolver != row.resolver
        || reg.baseline != row.scoring_baseline.baseline_id
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            "recorded registration disagrees with its retained commitment, witness or frozen opportunity",
            &row.lane,
        ));
    }
    let upper = reg.witness_upper_bound_ns;
    if upper.as_nanos() >= row.intake_deadline_ns.as_nanos()
        || row
            .earliest_disclosure_lower_bound_ns
            .is_some_and(|lo| upper.as_nanos() >= lo.as_nanos())
        || (reg.lead_class == LeadClass::StrictForesight
            && upper.as_nanos() >= reg.valid_at.as_nanos())
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            "recorded registration violates its frozen intake chronology",
            &row.lane,
        ));
    }
    reg.known_at.verify_precedes_witness(upper, &row.lane)
}

fn verify_recorded_resolution(
    cas: &CasStore,
    tape: &ImportedForecastTape,
    receipt: &ResolutionReceipt,
    artifact: &[u8],
) -> Result<(), ForecastRegistryError> {
    let reg = tape
        .registrations
        .get(&receipt.opportunity)
        .ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "recorded resolution has no imported registration",
                "RL-AGG-01",
            )
        })?;
    let row = tape.roster.row_by_id(&receipt.opportunity).ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "recorded resolution is absent from the frozen roster",
            &reg.lane,
        )
    })?;
    if receipt.edition != reg.target_vintage
        || receipt.cell.trim().is_empty()
        || receipt.publication.trim().is_empty()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            "recorded resolution has an invalid target vintage or empty source binding",
            &reg.lane,
        ));
    }
    if receipt.closure == OpportunityDisposition::Resolved {
        require_supported_score(row)?;
        let actual = decode_archived_outcome(artifact, row, tape.roster.synthetic)?;
        if row.scoring_baseline.scoring_rule == BRIER_EXACT_RATIO_RULE {
            let expected = committed_brier_score(cas, tape, reg, actual)?;
            if receipt.scored
                && receipt.brier_score.as_ref() == Some(&expected)
                && receipt.crps_score.is_none()
                && receipt.forecast_value_scaled.is_none()
                && receipt.baseline_value_scaled.is_none()
                && receipt.actual_value_scaled.is_none()
                && receipt.abs_error_forecast_scaled.is_none()
                && receipt.abs_error_baseline_scaled.is_none()
            {
                return Ok(());
            }
        } else if row.scoring_baseline.scoring_rule == CRPS_DISCRETE_EXACT_RULE {
            let expected = committed_crps_score(cas, tape, reg, actual)?;
            if receipt.scored
                && receipt.crps_score.as_ref() == Some(&expected)
                && receipt.brier_score.is_none()
                && receipt.forecast_value_scaled.is_none()
                && receipt.baseline_value_scaled.is_none()
                && receipt.actual_value_scaled.is_none()
                && receipt.abs_error_forecast_scaled.is_none()
                && receipt.abs_error_baseline_scaled.is_none()
            {
                return Ok(());
            }
        } else {
            let (forecast, baseline) = committed_point_values(cas, tape, reg)?;
            if receipt.scored
                && receipt.brier_score.is_none()
                && receipt.crps_score.is_none()
                && receipt.forecast_value_scaled == Some(forecast)
                && receipt.baseline_value_scaled == Some(baseline)
                && receipt.actual_value_scaled == Some(actual)
                && receipt.abs_error_forecast_scaled == Some(forecast.abs_diff(actual))
                && receipt.abs_error_baseline_scaled == Some(baseline.abs_diff(actual))
            {
                return Ok(());
            }
        }
    } else if matches!(
        receipt.closure,
        OpportunityDisposition::Unresolved | OpportunityDisposition::Retrospective
    ) && !receipt.scored
        && receipt.forecast_value_scaled.is_none()
        && receipt.baseline_value_scaled.is_none()
        && receipt.actual_value_scaled.is_none()
        && receipt.abs_error_forecast_scaled.is_none()
        && receipt.abs_error_baseline_scaled.is_none()
        && receipt.brier_score.is_none()
        && receipt.crps_score.is_none()
    {
        return Ok(());
    }
    Err(ForecastRegistryError::chronology_or_roster(
        "recorded resolution state or arithmetic disagrees with its committed forecast and archived outcome",
        &reg.lane,
    ))
}

/// Resolve an imported forecast registration against verified archived snapshot bytes (`ADR-DATA-07`).
///
/// Enforces:
/// - **Closed-disposition immutability:** refuses overwriting ANY closed disposition (`Resolved`,
///   `Unresolved`, `Retrospective`, `Late`, `Declined`, `Missing`, `Suppressed`, `OutOfFrame`).
/// - **Archived byte verification:** `blake3(snapshot_artifact_bytes) == snapshot.artifact_digest`,
///   and stores resolving bytes verbatim in `cas`.
/// - **Publication witness verification:** requires non-empty `publication_witness_id` and
///   verified `publication_witness` against `pub_trust` (Ed25519 `verify_strict` in live mode;
///   rejects `HostClock`) for every outcome, a missing first print included. The witness names
///   this opportunity and cell.
/// - **Committed CAS scoring:** reads `distribution.bin` and `baseline.bin` directly from `cas`
///   via `CasStore::get_exchange` (verifying context + BLAKE3) and verifies `actual_value_scaled`
///   matches [`decode_archived_outcome`] of the snapshot's bytes.
/// - **Conservative `min` disclosure lower bound:** snapshot can only tighten (N5), never loosen
///   the frozen roster bound.
/// - **N6 (wrong revision -> `222`), N7 (future ancestor -> `222`), N8 (missing first print ->
///   `Unresolved`, score withheld).**
pub fn resolve_against_snapshot(
    cas: &CasStore,
    tape: &mut ImportedForecastTape,
    snapshot: &MirrorSnapshotOutcome,
    snapshot_artifact_bytes: &[u8],
    pub_trust: &WitnessTrustConfig,
    allow_synthetic: bool,
) -> Result<(ResolutionReceipt, WireDigest), ForecastRegistryError> {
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
    // Immutability: NO closed disposition (`Resolved`, `Unresolved`, `Retrospective`, etc.) may be overwritten!
    if let Some(existing) = tape.dispositions.get(&snapshot.opportunity).copied()
        && existing.is_closed_for_due_row()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "opportunity `{}` is already closed as `{:?}`; closed dispositions and initial resolution targets are immutable",
                snapshot.opportunity, existing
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

    // Verify archived resolving bytes against `snapshot.artifact_digest` BEFORE any state change.
    if snapshot_artifact_bytes.is_empty() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "archived snapshot artifact bytes must be non-empty",
            &row.lane,
        ));
    }
    let actual_artifact_digest = digest_blake3(snapshot_artifact_bytes);
    if actual_artifact_digest != snapshot.artifact_digest {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "archived snapshot bytes BLAKE3 {actual_artifact_digest} != declared artifact_digest {}",
                snapshot.artifact_digest
            ),
            &row.lane,
        ));
    }
    if snapshot.publication_witness_id.trim().is_empty() || snapshot.cell.trim().is_empty() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "snapshot publication_witness_id and source cell must be non-empty (ADR-FCST-02)",
            &row.lane,
        ));
    }

    // Helper to archive resolving bytes in CAS only after validation succeeds.
    let archive_snapshot_bytes = || -> Result<WireDigest, ForecastRegistryError> {
        let exp = ExchangeExpectation::new(
            "forecast_resolution_snapshot_raw",
            &tape.evidence_cut,
            ExpectedParent::Head(tape.roster_cas_ref.digest().clone()),
            "bd020-resolver",
            "public-monitor-lane",
            BodyEncoding::Opaque,
        )?;
        let manifest = exp.manifest_for(snapshot_artifact_bytes)?;
        let r = cas.put_exchange(snapshot_artifact_bytes, &manifest, &exp)?;
        Ok(r.digest().clone())
    };

    // Verify the independent publication witness before anything closes the row (ADR-FCST-02). A
    // closed row is immutable, so an unwitnessed "no first print" could bury a bad forecast.
    let pub_wit = snapshot.publication_witness.as_ref().ok_or_else(|| {
        ForecastRegistryError::chronology_or_roster(
            "missing independent publication_witness record for this snapshot (ADR-FCST-02 / OPEN-FCST-1)",
            &row.lane,
        )
    })?;
    pub_wit.verify_against_trust_root(pub_trust, snapshot, allow_synthetic, &row.lane)?;

    // N8 (§11.7, §38.9, ADR-DATA-07): archive recovery missing first print -> stays Unresolved, score withheld.
    if !snapshot.first_print_available {
        let snap_cas_ref = archive_snapshot_bytes()?;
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
            brier_score: None,
            crps_score: None,
        };
        tape.dispositions.insert(
            snapshot.opportunity.clone(),
            OpportunityDisposition::Unresolved,
        );
        tape.receipts
            .insert(snapshot.opportunity.clone(), receipt.clone());
        return Ok((receipt, snap_cas_ref));
    }

    // N7: verify both committed `known_at` and snapshot ancestor upper bound precede witness_upper.
    reg.known_at
        .verify_precedes_witness(reg.witness_upper_bound_ns, &row.lane)?;
    if let Some(anc_hi) = snapshot.input_ancestor_upper_bound_ns
        && anc_hi.as_nanos() > reg.witness_upper_bound_ns.as_nanos()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "future ancestor (N7): snapshot input ancestor {} > witness upper {}",
                anc_hi.as_nanos(),
                reg.witness_upper_bound_ns.as_nanos()
            ),
            &row.lane,
        ));
    }

    // Conservative minimum disclosure lower bound: snapshot may tighten (N5), NEVER loosen roster bound!
    let disc_lo = conservative_min_bound(
        row.earliest_disclosure_lower_bound_ns,
        snapshot.earliest_disclosure_lower_bound_ns,
    );
    if let Some(lo) = disc_lo
        && reg.witness_upper_bound_ns.as_nanos() >= lo.as_nanos()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "early publication (N5): earliest disclosure lower bound {} <= witness upper {}",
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
        let snap_cas_ref = archive_snapshot_bytes()?;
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
            brier_score: None,
            crps_score: None,
        };
        tape.dispositions.insert(
            snapshot.opportunity.clone(),
            OpportunityDisposition::Retrospective,
        );
        tape.receipts
            .insert(snapshot.opportunity.clone(), receipt.clone());
        return Ok((receipt, snap_cas_ref));
    }

    require_supported_score(&row)?;

    // Verify actual outcome directly against the archived resolving bytes.
    let archived_actual =
        decode_archived_outcome(snapshot_artifact_bytes, &row, tape.roster.synthetic)?;
    if let Some(declared_actual) = snapshot.actual_value_scaled
        && declared_actual != archived_actual
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "snapshot actual_value_scaled ({declared_actual}) disagrees with archived artifact ({archived_actual})"
            ),
            &row.lane,
        ));
    }

    let mut receipt = ResolutionReceipt {
        opportunity: snapshot.opportunity.clone(),
        edition: snapshot.edition.clone(),
        artifact: snapshot.artifact_digest.clone(),
        cell: snapshot.cell.clone(),
        publication: snapshot.publication_witness_id.clone(),
        closure: OpportunityDisposition::Resolved,
        scored: true,
        forecast_value_scaled: None,
        baseline_value_scaled: None,
        actual_value_scaled: None,
        abs_error_forecast_scaled: None,
        abs_error_baseline_scaled: None,
        brier_score: None,
        crps_score: None,
    };
    if row.scoring_baseline.scoring_rule == BRIER_EXACT_RATIO_RULE {
        receipt.brier_score = Some(committed_brier_score(cas, tape, &reg, archived_actual)?);
    } else if row.scoring_baseline.scoring_rule == CRPS_DISCRETE_EXACT_RULE {
        receipt.crps_score = Some(committed_crps_score(cas, tape, &reg, archived_actual)?);
    } else {
        let (forecast, baseline) = committed_point_values(cas, tape, &reg)?;
        receipt.forecast_value_scaled = Some(forecast);
        receipt.baseline_value_scaled = Some(baseline);
        receipt.actual_value_scaled = Some(archived_actual);
        receipt.abs_error_forecast_scaled = Some(forecast.abs_diff(archived_actual));
        receipt.abs_error_baseline_scaled = Some(baseline.abs_diff(archived_actual));
    }
    // Invalid predictions, outcomes and arithmetic cannot leave an archived resolution behind.
    let snap_cas_ref = archive_snapshot_bytes()?;
    tape.dispositions.insert(
        snapshot.opportunity.clone(),
        OpportunityDisposition::Resolved,
    );
    tape.receipts
        .insert(snapshot.opportunity.clone(), receipt.clone());
    Ok((receipt, snap_cas_ref))
}

// ---------------------------------------------------------------------------
// Append-only persisted hash-chained forecast tape store (`ForecastTapeStore`)
// ---------------------------------------------------------------------------

/// Genesis `prev` link for sequence 0 of the append-only forecast tape journal.
pub fn forecast_tape_genesis_prev() -> WireDigest {
    digest_blake3(b"fquarry.forecast_tape_journal.genesis.v1")
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ForecastTapeEvent {
    TapeImported {
        roster_digest: WireDigest,
        roster_cas_ref: WireDigest,
        evidence_cut: EvidenceCutId,
        is_original_capture: bool,
        synthetic: bool,
        registrations: Vec<ForecastRegistration>,
        dispositions: Vec<RowDispositionRecord>,
    },
    ForecastRegistered {
        registration: ForecastRegistration,
    },
    OpportunityResolved {
        receipt: ResolutionReceipt,
        snapshot_artifact_cas_ref: WireDigest,
    },
    ClaimFamilyRegistered {
        spec: ClaimFamilySpec,
        spec_digest: WireDigest,
    },
    InferentialSpendRecorded {
        entry: SpendEntry,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastTapeFrame {
    pub schema: String,
    pub seq: u64,
    pub prev: WireDigest,
    pub event: ForecastTapeEvent,
}

impl ForecastTapeFrame {
    pub fn canonical_bytes_and_digest(
        &self,
    ) -> Result<(Vec<u8>, WireDigest), ForecastRegistryError> {
        let bytes = to_jcs_bytes(self, FORECAST_BUDGET)?;
        let d = digest_blake3(&bytes);
        Ok((bytes, d))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastTapeHead {
    pub schema: String,
    pub seq: u64,
    pub frame_count: u64,
    pub head_digest: WireDigest,
    pub roster_digest: WireDigest,
}

/// Persisted, append-only, hash-chained forecast ledger backed by [`CasStore`].
///
/// Layout under `store_root`:
/// - `cas/` — immutable content-addressed `CasStore` holding raw roster, commitments,
///   streams, witnesses, and resolving snapshot artifacts;
/// - `journal.jsonl` — append-only RFC 8785 JCS lines of [`ForecastTapeFrame`] hash-chained
///   from [`forecast_tape_genesis_prev`];
/// - `head.json` — atomically replaced canonical [`ForecastTapeHead`] pinning `(seq, head_digest)`.
/// - `LOCK` — permanent OS-lock inode, never replaced with the head or journal.
///
/// Handles retain a verified read snapshot. Each mutation locks and replays the current committed
/// descendant before validating the operation, so independent handles cannot publish from stale
/// state. Readers hold a shared lock through replay, and writers hold an exclusive lock through
/// the final head barrier. Interrupted or inconsistent journals are refused, never repaired here.
#[derive(Clone, Debug)]
pub struct ForecastTapeStore {
    root: PathBuf,
    cas: CasStore,
    state: ImportedForecastTape,
    head: ForecastTapeHead,
    genesis_commitments: BTreeMap<String, WireDigest>,
}

fn registration_evidence_cut(
    previous_head: &WireDigest,
) -> Result<EvidenceCutId, ForecastRegistryError> {
    EvidenceCutId::new(&format!(
        "cut.bd020.registration.{}",
        previous_head.as_str()
    ))
    .map_err(|e| ForecastRegistryError::wire(e.to_string()))
}

fn require_unfilled_opportunity(
    state: &ImportedForecastTape,
    opportunity: &str,
) -> Result<(), ForecastRegistryError> {
    if state.roster.row_by_id(opportunity).is_none() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "new registration is absent from the frozen opportunity roster",
            "RL-AGG-01",
        ));
    }
    if state.registrations.contains_key(opportunity)
        || state.disposition_records.contains_key(opportunity)
        || state.receipts.contains_key(opportunity)
        || state.dispositions.contains_key(opportunity)
    {
        return Err(ForecastRegistryError::baseline_conflict(
            "registration cannot replace an existing forecast or evidenced disposition",
            opportunity,
        ));
    }
    Ok(())
}

impl ForecastTapeStore {
    pub fn store_dir_for_tape(tape_dir: &Path) -> PathBuf {
        tape_dir.join(".forecast_store")
    }

    pub fn exists_at(store_root: &Path) -> bool {
        store_root.join("head.json").exists() || store_root.join("journal.jsonl").exists()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn cas(&self) -> &CasStore {
        &self.cas
    }

    pub fn state(&self) -> &ImportedForecastTape {
        &self.state
    }

    pub fn head(&self) -> &ForecastTapeHead {
        &self.head
    }

    /// Summarize what a registration committed to: the forecast and its frozen baseline, both read
    /// again from their pinned CAS streams. A row without a registration and a row under another
    /// scoring rule have no summary. Reading appends no frame and spends no look.
    pub fn committed_summary(
        &self,
        opportunity: &str,
    ) -> Result<Option<PairedForecastSummary>, ForecastRegistryError> {
        let Some(registration) = self.state.registrations.get(opportunity) else {
            return Ok(None);
        };
        let row = self.state.roster.row_by_id(opportunity).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "registered opportunity is absent from the frozen roster",
                &registration.lane,
            )
        })?;
        if row.scoring_baseline.scoring_rule != CRPS_DISCRETE_EXACT_RULE {
            return Ok(None);
        }
        let [forecast, baseline] =
            committed_prediction_bytes(&self.cas, &self.state, registration)?;
        let summary = |bytes: &[u8], role| {
            decode_committed_discrete_distribution(bytes, role, &row.lane)
                .and_then(|distribution| summarize_discrete_forecast(&distribution, &row.lane))
        };
        Ok(Some(PairedForecastSummary {
            forecast: summary(&forecast, StreamRole::Distribution)?,
            baseline: summary(&baseline, StreamRole::Baseline)?,
        }))
    }

    /// Read fixed discrete calibration diagnostics at this verified store snapshot.
    /// Pending/unresolved rows and other scoring representations have no diagnostic.
    /// The actual comes from the replay-verified receipt; both distributions are read
    /// again from their pinned CAS streams. Reading appends no frame and spends no look.
    pub fn discrete_calibration(
        &self,
        opportunity: &str,
    ) -> Result<Option<PairedDiscreteCalibration>, ForecastRegistryError> {
        let row = self.state.roster.row_by_id(opportunity).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "calibration opportunity is absent from the frozen roster",
                "RL-AGG-01",
            )
        })?;
        if row.scoring_baseline.scoring_rule != CRPS_DISCRETE_EXACT_RULE {
            return Ok(None);
        }
        let Some(receipt) = self.state.receipts.get(opportunity) else {
            return Ok(None);
        };
        if !receipt.scored || receipt.closure != OpportunityDisposition::Resolved {
            return Ok(None);
        }
        let registration = self.state.registrations.get(opportunity).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "calibration resolution is missing its committed registration",
                &row.lane,
            )
        })?;
        let score = receipt.crps_score.as_ref().ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "calibration resolution is missing its exact CRPS score",
                &row.lane,
            )
        })?;
        let [forecast, baseline] =
            committed_prediction_bytes(&self.cas, &self.state, registration)?;
        let forecast =
            decode_committed_discrete_distribution(&forecast, StreamRole::Distribution, &row.lane)?;
        let baseline =
            decode_committed_discrete_distribution(&baseline, StreamRole::Baseline, &row.lane)?;
        let actual = score.actual_value_scaled.0;
        if score_crps_exact(&forecast, &baseline, actual, &row.lane)? != *score {
            return Err(ForecastRegistryError::chronology_or_roster(
                "calibration inputs disagree with the verified CRPS resolution",
                &row.lane,
            ));
        }
        Ok(Some(PairedDiscreteCalibration {
            opportunity: opportunity.to_owned(),
            actual_value_scaled: score.actual_value_scaled,
            forecast: diagnose_discrete_forecast(&forecast, actual, &row.lane)?,
            baseline: diagnose_discrete_forecast(&baseline, actual, &row.lane)?,
        }))
    }

    /// Open and cryptographically verify an already-initialized append-only forecast tape store.
    ///
    /// Verifies:
    /// - no symlinks on `store_root`, `journal.jsonl`, or `head.json`;
    /// - contiguous `seq = 0, 1, ...` and unbroken BLAKE3 `prev` hash chain from genesis;
    /// - `head.json` exact match with final frame `(seq, frame_count, head_digest, roster_digest)`;
    /// - every referenced CAS object (`roster`, every registration's 5 streams, every resolved
    ///   snapshot artifact) still exists and passes `CasStore::get_exchange` integrity checks;
    /// - registrations reproduce their retained commitment/witness metadata and roster bindings;
    /// - resolution states and point-score arithmetic reproduce the committed and archived bytes.
    ///
    /// These checks do not authenticate an external witness trust root or prove complete capture.
    pub fn open_existing(store_root: impl AsRef<Path>) -> Result<Self, ForecastRegistryError> {
        let root = store_root.as_ref().to_path_buf();
        let _lock = lock_forecast_store(&root, false)?;
        Self::open_existing_locked(root, None)
    }

    // The caller holds the permanent store lock. Keeping replay separate avoids nested OS locks
    // when import or a mutation must verify the current head under its exclusive lock.
    fn open_existing_locked(
        root: PathBuf,
        observed_head: Option<&ForecastTapeHead>,
    ) -> Result<Self, ForecastRegistryError> {
        ensure_non_symlink_dir(&root)?;
        let journal_path = root.join("journal.jsonl");
        let head_path = root.join("head.json");
        let cas = CasStore::open_existing(root.join("cas"), StoreLimits::default())?;

        let head_raw = read_regular_file(&head_path)?;
        let head_jcs = canonicalize_jcs(&head_raw, FORECAST_BUDGET).map_err(|e| {
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "forecast tape head.json tampered/invalid JCS: {}",
                    e.message
                ),
                "RL-AGG-01",
            )
        })?;
        if head_raw != head_jcs {
            return Err(ForecastRegistryError::chronology_or_roster(
                "forecast tape head.json is not canonical JCS",
                "RL-AGG-01",
            ));
        }
        let (head, _): (ForecastTapeHead, _) = from_strict_json(&head_jcs, FORECAST_BUDGET)
            .map_err(|e| {
                ForecastRegistryError::chronology_or_roster(
                    format!("forecast tape head.json tampered/invalid: {}", e.message),
                    "RL-AGG-01",
                )
            })?;
        if head.schema != FORECAST_TAPE_HEAD_SCHEMA {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("unexpected forecast tape head schema `{}`", head.schema),
                "RL-AGG-01",
            ));
        }
        if let Some(observed) = observed_head
            && (head.seq < observed.seq || head.roster_digest != observed.roster_digest)
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                "forecast tape no longer descends from this handle's verified head",
                "RL-AGG-01",
            ));
        }

        let journal_raw = read_regular_file(&journal_path)?;
        let journal_str = std::str::from_utf8(&journal_raw).map_err(|e| {
            ForecastRegistryError::chronology_or_roster(
                format!("forecast journal.jsonl is not valid UTF-8: {e}"),
                "RL-AGG-01",
            )
        })?;
        let lines: Vec<&str> = journal_str.lines().filter(|l| !l.is_empty()).collect();
        if lines.is_empty() || lines.len() > MAX_TAPE_JOURNAL_FRAMES {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "forecast journal.jsonl frame count {} out of bounds (1..={MAX_TAPE_JOURNAL_FRAMES})",
                    lines.len()
                ),
                "RL-AGG-01",
            ));
        }

        let mut prev = forecast_tape_genesis_prev();
        let mut last_seq = 0u64;
        let mut state: Option<ImportedForecastTape> = None;
        let mut genesis_commitments = BTreeMap::new();

        for (idx, line) in lines.iter().enumerate() {
            let line_jcs = canonicalize_jcs(line.as_bytes(), FORECAST_BUDGET).map_err(|e| {
                ForecastRegistryError::chronology_or_roster(
                    format!(
                        "forecast journal frame {idx} tampered/invalid JCS: {}",
                        e.message
                    ),
                    "RL-AGG-01",
                )
            })?;
            if line.as_bytes() != line_jcs.as_slice() {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("forecast journal frame {idx} is not canonical JCS"),
                    "RL-AGG-01",
                ));
            }
            let (frame, _): (ForecastTapeFrame, _) = from_strict_json(&line_jcs, FORECAST_BUDGET)
                .map_err(|e| {
                ForecastRegistryError::chronology_or_roster(
                    format!(
                        "forecast journal frame {idx} tampered/invalid: {}",
                        e.message
                    ),
                    "RL-AGG-01",
                )
            })?;
            if frame.schema != FORECAST_TAPE_FRAME_SCHEMA {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!("unexpected frame schema `{}` at seq {idx}", frame.schema),
                    "RL-AGG-01",
                ));
            }
            if frame.seq != idx as u64 {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!(
                        "forecast journal seq discontinuity: expected {idx}, got {}",
                        frame.seq
                    ),
                    "RL-AGG-01",
                ));
            }
            if frame.prev != prev {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!(
                        "forecast journal hash chain broken at seq {idx}: expected prev {prev}, got {}",
                        frame.prev
                    ),
                    "RL-AGG-01",
                ));
            }
            prev = digest_blake3(&line_jcs);
            if let Some(observed) = observed_head
                && frame.seq == observed.seq
                && prev != observed.head_digest
            {
                return Err(ForecastRegistryError::chronology_or_roster(
                    "forecast tape rewrote this handle's previously verified history",
                    "RL-AGG-01",
                ));
            }
            last_seq = frame.seq;

            match frame.event {
                ForecastTapeEvent::TapeImported {
                    roster_digest,
                    roster_cas_ref,
                    evidence_cut,
                    is_original_capture,
                    synthetic,
                    registrations,
                    dispositions,
                } => {
                    if idx != 0 || state.is_some() {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "TapeImported event may appear ONLY at frame seq 0",
                            "RL-AGG-01",
                        ));
                    }
                    // Re-read & verify roster bytes from CAS.
                    let roster_exp = ExchangeExpectation::new(
                        "forecast_day1_roster",
                        &evidence_cut,
                        ExpectedParent::Genesis,
                        "bd020-importer",
                        "public-monitor-lane",
                        BodyEncoding::Opaque,
                    )?;
                    let loaded_roster = cas.get_exchange(
                        &ExchangeRef::from_digest(roster_cas_ref.clone()),
                        &roster_exp,
                    )?;
                    let r_jcs = canonicalize_jcs(&loaded_roster.body, FORECAST_BUDGET)?;
                    let (roster, _): (OpportunityRoster, _) =
                        from_strict_json(&r_jcs, FORECAST_BUDGET)?;
                    let (_, recomputed_roster_digest) = roster.canonical_bytes_and_digest(None)?;
                    if recomputed_roster_digest != roster_digest
                        || roster.synthetic != synthetic
                        || (synthetic && is_original_capture)
                    {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "CAS roster disagrees with committed TapeImported frame",
                            "RL-AGG-01",
                        ));
                    }

                    // Re-verify every committed registration's 5 CAS objects exist and match.
                    let mut reg_map = BTreeMap::new();
                    let mut disp_map = BTreeMap::new();
                    let mut disp_recs = BTreeMap::new();

                    for d in dispositions {
                        let row = roster.row_by_id(&d.opportunity).ok_or_else(|| {
                            ForecastRegistryError::chronology_or_roster(
                                "recorded disposition is absent from the frozen roster",
                                "RL-AGG-01",
                            )
                        })?;
                        d.validate(&row.lane)?;
                        if disp_recs.contains_key(&d.opportunity) {
                            return Err(ForecastRegistryError::chronology_or_roster(
                                "duplicate recorded disposition in imported tape",
                                &row.lane,
                            ));
                        }
                        disp_map.insert(d.opportunity.clone(), d.kind);
                        disp_recs.insert(d.opportunity.clone(), d);
                    }

                    for reg in registrations {
                        verify_recorded_registration(
                            &cas,
                            &roster,
                            &roster_digest,
                            &roster_cas_ref,
                            &evidence_cut,
                            &reg,
                        )?;
                        if reg_map.contains_key(&reg.opportunity) {
                            return Err(ForecastRegistryError::chronology_or_roster(
                                "duplicate recorded registration in imported tape",
                                &reg.lane,
                            ));
                        }
                        if disp_recs.contains_key(&reg.opportunity) {
                            return Err(ForecastRegistryError::chronology_or_roster(
                                format!(
                                    "corrupt journal: `{}` has both registration and explicit disposition",
                                    reg.opportunity
                                ),
                                &reg.lane,
                            ));
                        }
                        require_one_lead_class(
                            reg_map.values().map(segment_of),
                            segment_of(&reg),
                            &reg.lane,
                        )?;
                        genesis_commitments.insert(reg.opportunity.clone(), reg.commitment.clone());
                        disp_map.insert(reg.opportunity.clone(), OpportunityDisposition::Pending);
                        reg_map.insert(reg.opportunity.clone(), reg);
                    }

                    state = Some(ImportedForecastTape {
                        roster,
                        roster_digest,
                        roster_cas_ref: ExchangeRef::from_digest(roster_cas_ref),
                        evidence_cut,
                        is_original_capture,
                        registrations: reg_map,
                        dispositions: disp_map,
                        disposition_records: disp_recs,
                        receipts: BTreeMap::new(),
                        claim_families: ClaimFamilyRegistry::default(),
                    });
                }
                ForecastTapeEvent::ForecastRegistered { registration } => {
                    let st = state.as_mut().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "ForecastRegistered appeared before TapeImported",
                            "RL-AGG-01",
                        )
                    })?;
                    require_unfilled_opportunity(st, &registration.opportunity).map_err(|_| {
                        ForecastRegistryError::chronology_or_roster(
                            "recorded registration overwrites another admission or disposition",
                            &registration.lane,
                        )
                    })?;
                    let cut = registration_evidence_cut(&frame.prev)?;
                    verify_recorded_registration(
                        &cas,
                        &st.roster,
                        &st.roster_digest,
                        st.roster_cas_ref.digest(),
                        &cut,
                        &registration,
                    )?;
                    require_one_lead_class(
                        st.registrations.values().map(segment_of),
                        segment_of(&registration),
                        &registration.lane,
                    )?;
                    st.dispositions.insert(
                        registration.opportunity.clone(),
                        OpportunityDisposition::Pending,
                    );
                    st.registrations
                        .insert(registration.opportunity.clone(), registration);
                }
                ForecastTapeEvent::OpportunityResolved {
                    receipt,
                    snapshot_artifact_cas_ref,
                } => {
                    let st = state.as_mut().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "OpportunityResolved appeared before TapeImported",
                            "RL-AGG-01",
                        )
                    })?;
                    let snap_exp = ExchangeExpectation::new(
                        "forecast_resolution_snapshot_raw",
                        &st.evidence_cut,
                        ExpectedParent::Head(st.roster_cas_ref.digest().clone()),
                        "bd020-resolver",
                        "public-monitor-lane",
                        BodyEncoding::Opaque,
                    )?;
                    let loaded_snap = cas.get_exchange(
                        &ExchangeRef::from_digest(snapshot_artifact_cas_ref),
                        &snap_exp,
                    )?;
                    if digest_blake3(&loaded_snap.body) != receipt.artifact {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "CAS snapshot artifact digest disagrees with persisted ResolutionReceipt",
                            "RL-AGG-01",
                        ));
                    }
                    verify_recorded_resolution(&cas, st, &receipt, &loaded_snap.body)?;
                    if let Some(prev_disp) = st.dispositions.get(&receipt.opportunity).copied()
                        && prev_disp.is_closed_for_due_row()
                    {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            format!(
                                "corrupt journal: duplicate resolution overwrite for `{}`",
                                receipt.opportunity
                            ),
                            "RL-AGG-01",
                        ));
                    }
                    st.dispositions
                        .insert(receipt.opportunity.clone(), receipt.closure);
                    st.receipts.insert(receipt.opportunity.clone(), receipt);
                }
                ForecastTapeEvent::ClaimFamilyRegistered { spec, spec_digest } => {
                    let st = state.as_mut().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "ClaimFamilyRegistered appeared before TapeImported",
                            "RL-AGG-01",
                        )
                    })?;
                    let actual_d = st.claim_families.register_family(spec)?;
                    if actual_d != spec_digest {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "ClaimFamilyRegistered spec_digest mismatch during journal replay",
                            "RL-AGG-04",
                        ));
                    }
                }
                ForecastTapeEvent::InferentialSpendRecorded { entry } => {
                    let st = state.as_mut().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "InferentialSpendRecorded appeared before TapeImported",
                            "RL-AGG-01",
                        )
                    })?;
                    let (_, was_new) = st.claim_families.record_spend(entry)?;
                    if !was_new {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "duplicate InferentialSpendRecorded frame in journal",
                            "RL-AGG-04",
                        ));
                    }
                }
            }
        }

        let state = state.ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "forecast journal missing TapeImported genesis frame",
                "RL-AGG-01",
            )
        })?;

        if head.seq != last_seq
            || head.frame_count != lines.len() as u64
            || head.head_digest != prev
            || head.roster_digest != state.roster_digest
        {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!(
                    "forecast tape head.json mismatch (head seq={} count={} digest={}, journal seq={} count={} digest={})",
                    head.seq,
                    head.frame_count,
                    head.head_digest,
                    last_seq,
                    lines.len(),
                    prev
                ),
                "RL-AGG-01",
            ));
        }

        Ok(Self {
            root,
            cas,
            state,
            head,
            genesis_commitments,
        })
    }

    /// Initialize a new persisted append-only forecast tape store from a raw tape, OR verify an
    /// existing store matches the offered tape (forbidding silent deletion/rewrites of prior commits).
    pub fn import_or_verify(
        store_root: impl AsRef<Path>,
        tape: &RawDay1Tape,
        trust: &WitnessTrustConfig,
        evidence_cut: &EvidenceCutId,
        allow_synthetic: bool,
        expected_lanes_digest: Option<&WireDigest>,
    ) -> Result<Self, ForecastRegistryError> {
        let root = store_root.as_ref().to_path_buf();
        if !Self::exists_at(&root) {
            // Invalid first-time tapes leave no store directory, CAS objects or lock file.
            let parent = root.parent().unwrap_or_else(|| Path::new("."));
            if !parent.exists() {
                return Err(ForecastRegistryError::io(format!(
                    "parent directory `{}` does not exist",
                    parent.display()
                )));
            }
            let _ = validate_raw_tape(tape, trust, None, allow_synthetic, expected_lanes_digest)?;
            fs::create_dir_all(&root).map_err(|e| {
                ForecastRegistryError::io(format!("mkdir `{}`: {e}", root.display()))
            })?;
        }

        let _lock = lock_forecast_store(&root, true)?;
        // Another importer may have committed while this caller validated or waited for the lock.
        if Self::exists_at(&root) {
            // Re-verify existing persisted journal + CAS first!
            let existing = Self::open_existing_locked(root.clone(), None)?;
            // Validate offered tape against trust root & verify exact match with committed genesis:
            // check roster digest + exact set of registration commitments + dispositions.
            let lanes_digest = expected_lanes_digest
                .cloned()
                .unwrap_or_else(canonical_forecast_lanes_digest);
            trust.validate(allow_synthetic, "RL-AGG-01")?;
            let roster_jcs = canonicalize_jcs(&tape.roster_raw_bytes, FORECAST_BUDGET)?;
            let (roster, _): (OpportunityRoster, _) =
                from_strict_json(&roster_jcs, FORECAST_BUDGET)?;
            let (_, offered_roster_digest) =
                roster.canonical_bytes_and_digest(Some(&lanes_digest))?;
            if offered_roster_digest != existing.state.roster_digest {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!(
                        "tape roster rewrite detected: committed {} != offered {}",
                        existing.state.roster_digest, offered_roster_digest
                    ),
                    "RL-AGG-01",
                ));
            }
            let mut offered_commitments: BTreeMap<String, WireDigest> = BTreeMap::new();
            for entry in &tape.entries {
                let (comm, _, comm_digest) = decode_commitment_strict(&entry.commitment_raw_bytes)?;
                comm.verify_pinned_streams(
                    &entry.distribution_bytes,
                    &entry.baseline_bytes,
                    &entry.input_bytes,
                )?;
                let w_jcs = canonicalize_jcs(&entry.witness_raw_bytes, FORECAST_BUDGET)?;
                let (wit, _): (IntakeWitnessRecord, _) = from_strict_json(&w_jcs, FORECAST_BUDGET)?;
                wit.verify_against_trust_root(
                    entry.time_evidence.as_deref(),
                    trust,
                    &comm_digest,
                    &comm.author,
                    allow_synthetic,
                    &comm.lane,
                )?;
                if offered_commitments
                    .insert(comm.opportunity.clone(), comm_digest)
                    .is_some()
                {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "duplicate commitment for `{}` during tape re-verification",
                            comm.opportunity
                        ),
                        &comm.lane,
                    ));
                }
            }
            if offered_commitments != existing.genesis_commitments {
                return Err(ForecastRegistryError::chronology_or_roster(
                    "tape commitment set diverges from already-committed append-only forecast journal (entry deleted, added, or mutated)",
                    "RL-AGG-01",
                ));
            }
            if tape.explicit_dispositions != existing.state.disposition_records {
                return Err(ForecastRegistryError::chronology_or_roster(
                    "tape explicit dispositions diverge from already-committed append-only forecast journal",
                    "RL-AGG-01",
                ));
            }
            // Later admissions are absent from the immutable Day-1 source tape. Verify their
            // retained witnesses against the independently supplied root on every live import,
            // as well as the semantic/CAS consistency established by journal replay above.
            for reg in existing.state.registrations.values() {
                let load = |purpose, stream_ref| {
                    load_forecast_stream(
                        &existing.cas,
                        &reg.inputs,
                        existing.state.roster_cas_ref.digest(),
                        purpose,
                        stream_ref,
                    )
                };
                let raw = load("forecast_witness_raw", &reg.cas_witness_ref)?;
                let (witness, _): (IntakeWitnessRecord, _) =
                    from_strict_json(&raw, FORECAST_BUDGET)?;
                let time_evidence = reg
                    .cas_time_evidence_ref
                    .as_ref()
                    .map(|stream_ref| load("forecast_time_evidence_raw", stream_ref))
                    .transpose()?;
                witness.verify_against_trust_root(
                    time_evidence.as_deref(),
                    trust,
                    &reg.commitment,
                    &reg.author,
                    allow_synthetic,
                    &reg.lane,
                )?;
            }
            return Ok(existing);
        }

        // Only an empty namespace (plus its permanent lock) may receive genesis. A leftover CAS,
        // staged head or other partial state requires explicit inspection, not a second import.
        for entry in fs::read_dir(&root).map_err(|e| {
            ForecastRegistryError::io(format!("read store directory `{}`: {e}", root.display()))
        })? {
            let entry = entry.map_err(|e| ForecastRegistryError::io(e.to_string()))?;
            if entry.file_name() != "LOCK" {
                return Err(ForecastRegistryError::chronology_or_roster(
                    "forecast tape store contains partial initialization without a committed head",
                    "RL-AGG-01",
                ));
            }
        }
        let cas = CasStore::open(root.join("cas"), StoreLimits::default())?;
        let state = import_day1_tape_into_cas(
            &cas,
            tape,
            trust,
            evidence_cut,
            None,
            allow_synthetic,
            expected_lanes_digest,
        )?;

        let frame = ForecastTapeFrame {
            schema: FORECAST_TAPE_FRAME_SCHEMA.into(),
            seq: 0,
            prev: forecast_tape_genesis_prev(),
            event: ForecastTapeEvent::TapeImported {
                roster_digest: state.roster_digest.clone(),
                roster_cas_ref: state.roster_cas_ref.digest().clone(),
                evidence_cut: state.evidence_cut.clone(),
                is_original_capture: state.is_original_capture,
                synthetic: state.roster.synthetic,
                registrations: state.registrations.values().cloned().collect(),
                dispositions: state.disposition_records.values().cloned().collect(),
            },
        };
        let (frame_bytes, frame_digest) = frame.canonical_bytes_and_digest()?;
        let head = ForecastTapeHead {
            schema: FORECAST_TAPE_HEAD_SCHEMA.into(),
            seq: 0,
            frame_count: 1,
            head_digest: frame_digest,
            roster_digest: state.roster_digest.clone(),
        };
        append_journal_line(&root.join("journal.jsonl"), &frame_bytes)?;
        write_head_atomic(&root, &head)?;

        let genesis_commitments = state
            .registrations
            .iter()
            .map(|(opportunity, registration)| {
                (opportunity.clone(), registration.commitment.clone())
            })
            .collect();
        Ok(Self {
            root,
            cas,
            state,
            head,
            genesis_commitments,
        })
    }

    /// Admit an independently witnessed forecast for a still-unfilled frozen opportunity.
    ///
    /// The original Day-1 roster and import remain immutable. Each new admission binds its input
    /// cut to the preceding journal head. An exact retry revalidates the witness and all retained
    /// bytes, returning the original registration without another frame, even after resolution.
    pub fn register_witnessed_entry(
        &mut self,
        entry: &RawTapeEntry,
        trust: &WitnessTrustConfig,
        allow_synthetic: bool,
    ) -> Result<(ForecastRegistration, bool), ForecastRegistryError> {
        let _lock = lock_forecast_store(&self.root, true)?;
        self.refresh_locked()?;

        let roster_exp = ExchangeExpectation::new(
            "forecast_day1_roster",
            &self.state.evidence_cut,
            ExpectedParent::Genesis,
            "bd020-importer",
            "public-monitor-lane",
            BodyEncoding::Opaque,
        )?;
        let roster_raw_bytes = self
            .cas
            .get_exchange(&self.state.roster_cas_ref, &roster_exp)?
            .body;
        let offered = RawDay1Tape {
            roster_raw_bytes,
            entries: vec![entry.clone()],
            explicit_dispositions: BTreeMap::new(),
            is_original_capture: self.state.is_original_capture,
        };
        let validated = validate_raw_tape(&offered, trust, None, allow_synthetic, None)?;
        let ve = validated
            .validated_entries
            .into_iter()
            .next()
            .ok_or_else(|| {
                ForecastRegistryError::chronology_or_roster(
                    "witnessed registration bundle contains no entry",
                    "RL-AGG-01",
                )
            })?;
        if let Some(existing) = self.state.registrations.get(&ve.commitment.opportunity) {
            let retained = [
                (
                    "forecast_commitment_raw",
                    &existing.cas_commitment_ref,
                    &entry.commitment_raw_bytes,
                ),
                (
                    "forecast_distribution_raw",
                    &existing.cas_distribution_ref,
                    &entry.distribution_bytes,
                ),
                (
                    "forecast_baseline_raw",
                    &existing.cas_baseline_ref,
                    &entry.baseline_bytes,
                ),
                (
                    "forecast_inputs_raw",
                    &existing.cas_inputs_ref,
                    &entry.input_bytes,
                ),
                (
                    "forecast_witness_raw",
                    &existing.cas_witness_ref,
                    &entry.witness_raw_bytes,
                ),
            ];
            let load = |purpose, cas_ref| {
                load_forecast_stream(
                    &self.cas,
                    &existing.inputs,
                    self.state.roster_cas_ref.digest(),
                    purpose,
                    cas_ref,
                )
            };
            let mut same = true;
            for (purpose, cas_ref, offered_bytes) in retained {
                same &= load(purpose, cas_ref)? == *offered_bytes;
            }
            let retained_evidence = existing
                .cas_time_evidence_ref
                .as_ref()
                .map(|cas_ref| load("forecast_time_evidence_raw", cas_ref))
                .transpose()?;
            if !same || retained_evidence != entry.time_evidence {
                return Err(ForecastRegistryError::baseline_conflict(
                    "opportunity already has a different committed forecast or witness",
                    &ve.commitment.opportunity,
                ));
            }
            return Ok((existing.clone(), false));
        }
        require_unfilled_opportunity(&self.state, &ve.commitment.opportunity)?;
        require_one_lead_class(
            self.state.registrations.values().map(segment_of),
            (&ve.commitment.segment, ve.commitment.lead_class),
            &ve.commitment.lane,
        )?;
        if self.head.frame_count >= MAX_TAPE_JOURNAL_FRAMES as u64 {
            return Err(ForecastRegistryError::chronology_or_roster(
                "forecast journal frame budget exhausted",
                &ve.commitment.lane,
            ));
        }
        let cut = registration_evidence_cut(&self.head.head_digest)?;
        let registration =
            persist_validated_entry(&self.cas, &self.state.roster_cas_ref, &cut, ve)?;
        self.append_event_locked(ForecastTapeEvent::ForecastRegistered {
            registration: registration.clone(),
        })?;
        self.state.dispositions.insert(
            registration.opportunity.clone(),
            OpportunityDisposition::Pending,
        );
        self.state
            .registrations
            .insert(registration.opportunity.clone(), registration.clone());
        Ok((registration, true))
    }

    /// Resolve an opportunity and atomically persist the `ResolutionReceipt` + archived bytes
    /// into the append-only hash-chained journal.
    pub fn resolve_against_snapshot(
        &mut self,
        snapshot: &MirrorSnapshotOutcome,
        snapshot_artifact_bytes: &[u8],
        pub_trust: &WitnessTrustConfig,
        allow_synthetic: bool,
    ) -> Result<ResolutionReceipt, ForecastRegistryError> {
        let _lock = lock_forecast_store(&self.root, true)?;
        self.refresh_locked()?;
        let mut trial_state = self.state.clone();
        let (receipt, snap_cas_ref) = resolve_against_snapshot(
            &self.cas,
            &mut trial_state,
            snapshot,
            snapshot_artifact_bytes,
            pub_trust,
            allow_synthetic,
        )?;
        self.append_event_locked(ForecastTapeEvent::OpportunityResolved {
            receipt: receipt.clone(),
            snapshot_artifact_cas_ref: snap_cas_ref,
        })?;
        self.state = trial_state;
        Ok(receipt)
    }

    /// Persist a new `ClaimFamilySpec` into the append-only journal.
    pub fn register_claim_family(
        &mut self,
        spec: ClaimFamilySpec,
    ) -> Result<WireDigest, ForecastRegistryError> {
        let _lock = lock_forecast_store(&self.root, true)?;
        self.refresh_locked()?;
        let mut trial = self.state.claim_families.clone();
        let digest = trial.register_family(spec.clone())?;
        self.append_event_locked(ForecastTapeEvent::ClaimFamilyRegistered {
            spec,
            spec_digest: digest.clone(),
        })?;
        self.state.claim_families = trial;
        Ok(digest)
    }

    /// Record an inferential spend into the append-only journal (`INV-FCST-4`).
    ///
    /// Exact retries return the committed admission idempotently WITHOUT appending a duplicate frame;
    /// payload conflicts fail with `FQUARRY-REF-221` (exit 6) WITHOUT appending any frame.
    pub fn record_spend(
        &mut self,
        entry: SpendEntry,
    ) -> Result<(SpendEntry, bool), ForecastRegistryError> {
        let _lock = lock_forecast_store(&self.root, true)?;
        self.refresh_locked()?;
        let mut trial = self.state.claim_families.clone();
        let (committed, was_new) = trial.record_spend(entry)?;
        if was_new {
            self.append_event_locked(ForecastTapeEvent::InferentialSpendRecorded {
                entry: committed.clone(),
            })?;
            self.state.claim_families = trial;
        }
        Ok((committed, was_new))
    }

    fn refresh_locked(&mut self) -> Result<(), ForecastRegistryError> {
        *self = Self::open_existing_locked(self.root.clone(), Some(&self.head))?;
        Ok(())
    }

    fn append_event_locked(
        &mut self,
        event: ForecastTapeEvent,
    ) -> Result<(), ForecastRegistryError> {
        let next_seq = self.head.seq + 1;
        let frame = ForecastTapeFrame {
            schema: FORECAST_TAPE_FRAME_SCHEMA.into(),
            seq: next_seq,
            prev: self.head.head_digest.clone(),
            event,
        };
        let (frame_bytes, frame_digest) = frame.canonical_bytes_and_digest()?;
        let new_head = ForecastTapeHead {
            schema: FORECAST_TAPE_HEAD_SCHEMA.into(),
            seq: next_seq,
            frame_count: self.head.frame_count + 1,
            head_digest: frame_digest,
            roster_digest: self.head.roster_digest.clone(),
        };
        append_journal_line(&self.root.join("journal.jsonl"), &frame_bytes)?;
        write_head_atomic(&self.root, &new_head)?;
        self.head = new_head;
        Ok(())
    }
}

// Lock a permanent inode rather than head.json, which publication atomically replaces. The
// create_new race is intentional: every opener must use the same existing inode. Legacy stores
// acquire this additive control file without changing their committed journal or CAS bytes.
fn lock_forecast_store(root: &Path, exclusive: bool) -> Result<File, ForecastRegistryError> {
    ensure_non_symlink_dir(root)?;
    let path = root.join("LOCK");
    let open_existing = || {
        let metadata = fs::symlink_metadata(&path)
            .map_err(|e| ForecastRegistryError::io(format!("inspect forecast store lock: {e}")))?;
        if !metadata.file_type().is_file() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "forecast store LOCK must be a regular non-symlink file",
                "RL-AGG-01",
            ));
        }
        OpenOptions::new()
            .read(true)
            .write(exclusive)
            .open(&path)
            .map_err(|e| ForecastRegistryError::io(format!("open forecast store lock: {e}")))
    };
    let file = match fs::symlink_metadata(&path) {
        Ok(_) => open_existing()?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let mut options = OpenOptions::new();
            options.read(true).write(true).create_new(true);
            #[cfg(unix)]
            options.mode(0o600);
            match options.open(&path) {
                Ok(file) => {
                    file.sync_all().map_err(|e| {
                        ForecastRegistryError::io(format!("sync forecast store lock: {e}"))
                    })?;
                    sync_parent_dir(&path)?;
                    file
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => open_existing()?,
                Err(error) => {
                    return Err(ForecastRegistryError::io(format!(
                        "create forecast store lock: {error}"
                    )));
                }
            }
        }
        Err(error) => {
            return Err(ForecastRegistryError::io(format!(
                "inspect forecast store lock: {error}"
            )));
        }
    };
    let opened_metadata = file.metadata().map_err(|e| {
        ForecastRegistryError::io(format!("inspect opened forecast store lock: {e}"))
    })?;
    if !opened_metadata.is_file() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "forecast store LOCK must be a regular file",
            "RL-AGG-01",
        ));
    }
    if exclusive {
        crate::backend::lock_exclusive(&file, &path)
    } else {
        file.lock_shared()
    }
    .map_err(|e| ForecastRegistryError::io(format!("acquire forecast store lock: {e}")))?;

    let locked_metadata = fs::symlink_metadata(&path).map_err(|e| {
        ForecastRegistryError::io(format!("inspect locked forecast store path: {e}"))
    })?;
    if !locked_metadata.file_type().is_file() {
        return Err(ForecastRegistryError::chronology_or_roster(
            "forecast store LOCK changed while acquiring the lock",
            "RL-AGG-01",
        ));
    }
    #[cfg(unix)]
    if opened_metadata.dev() != locked_metadata.dev()
        || opened_metadata.ino() != locked_metadata.ino()
    {
        return Err(ForecastRegistryError::chronology_or_roster(
            "forecast store LOCK inode changed while acquiring the lock",
            "RL-AGG-01",
        ));
    }
    // Closing this owned file releases the OS lock on every success and error path.
    Ok(file)
}

fn ensure_non_symlink_dir(path: &Path) -> Result<(), ForecastRegistryError> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        ForecastRegistryError::io(format!("unable to stat `{}`: {e}", path.display()))
    })?;
    if !meta.file_type().is_dir() {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!("`{}` must be a non-symlink directory", path.display()),
            "RL-AGG-01",
        ));
    }
    Ok(())
}

fn append_journal_line(path: &Path, jcs_line: &[u8]) -> Result<(), ForecastRegistryError> {
    if path.exists() {
        let meta = fs::symlink_metadata(path)
            .map_err(|e| ForecastRegistryError::io(format!("stat `{}`: {e}", path.display())))?;
        if !meta.file_type().is_file() {
            return Err(ForecastRegistryError::chronology_or_roster(
                format!("`{}` must be a regular non-symlink file", path.display()),
                "RL-AGG-01",
            ));
        }
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| ForecastRegistryError::io(format!("open `{}`: {e}", path.display())))?;
    file.write_all(jcs_line)
        .and_then(|()| file.write_all(b"\n"))
        .and_then(|()| file.sync_all())
        .map_err(|e| ForecastRegistryError::io(format!("append `{}`: {e}", path.display())))?;
    sync_parent_dir(path)
}

fn write_head_atomic(root: &Path, head: &ForecastTapeHead) -> Result<(), ForecastRegistryError> {
    let bytes = to_jcs_bytes(head, FORECAST_BUDGET)?;
    let tmp = root.join(format!(".head.tmp.{}", std::process::id()));
    let dest = root.join("head.json");
    {
        let mut f = File::create(&tmp)
            .map_err(|e| ForecastRegistryError::io(format!("create `{}`: {e}", tmp.display())))?;
        f.write_all(&bytes)
            .and_then(|()| f.sync_all())
            .map_err(|e| ForecastRegistryError::io(format!("write `{}`: {e}", tmp.display())))?;
    }
    fs::rename(&tmp, &dest).map_err(|e| {
        ForecastRegistryError::io(format!(
            "rename `{}` -> `{}`: {e}",
            tmp.display(),
            dest.display()
        ))
    })?;
    sync_parent_dir(&dest)
}

fn sync_parent_dir(path: &Path) -> Result<(), ForecastRegistryError> {
    if let Some(parent) = path.parent() {
        let dir = File::open(parent).map_err(|e| {
            ForecastRegistryError::io(format!("open dir `{}`: {e}", parent.display()))
        })?;
        dir.sync_all().map_err(|e| {
            ForecastRegistryError::io(format!("fsync dir `{}`: {e}", parent.display()))
        })?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Coverage audit (INV-FCST-2, GATE-FCST-01)
// ---------------------------------------------------------------------------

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

/// Audit due-row disposition closure on an [`ImportedForecastTape`] (`INV-FCST-2`, `GATE-FCST-01`).
///
/// Enforces:
/// - optional `lane_filter` scopes due-row accounting to that lane;
/// - every `Resolved` disposition MUST be backed by a persisted [`ResolutionReceipt`] with
///   `closure == Resolved` (bare `Resolved` fails `FQUARRY-REF-222`);
/// - every non-committed closed disposition MUST be backed by an evidenced [`RowDispositionRecord`]
///   or a persisted [`ResolutionReceipt`] (`Unresolved` / `Retrospective`);
/// - when `require_complete == true`: refuses if `!tape.is_original_capture`, if any due row is
///   omitted (`N4`), or if any due row stays open (`Pending`).
pub fn audit_roster_coverage(
    tape: &ImportedForecastTape,
    lane_filter: Option<&str>,
    require_complete: bool,
) -> Result<RosterCoverageAudit, ForecastRegistryError> {
    let audit_lane = lane_filter.unwrap_or("RL-AGG-01");
    let mut due_rows = 0usize;
    let mut closed = 0usize;
    let mut omitted = Vec::new();
    let mut open = Vec::new();

    for row in &tape.roster.rows {
        if !row.due {
            continue;
        }
        if let Some(lf) = lane_filter
            && row.lane != lf
        {
            continue;
        }
        due_rows += 1;
        match tape.dispositions.get(&row.opportunity).copied() {
            None => omitted.push(row.opportunity.clone()),
            Some(OpportunityDisposition::Resolved) => {
                let backed = tape.receipts.get(&row.opportunity).is_some_and(|r| {
                    r.closure == OpportunityDisposition::Resolved
                        && tape.registrations.contains_key(&row.opportunity)
                });
                if !backed {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "opportunity `{}` marked Resolved without a persisted registration + ResolutionReceipt (INV-FCST-2)",
                            row.opportunity
                        ),
                        &row.lane,
                    ));
                }
                closed += 1;
            }
            Some(disp) if disp.is_closed_for_due_row() => {
                let backed_by_record = tape
                    .disposition_records
                    .get(&row.opportunity)
                    .is_some_and(|r| r.kind == disp && !r.evidence_summary.trim().is_empty());
                let backed_by_receipt = tape
                    .receipts
                    .get(&row.opportunity)
                    .is_some_and(|r| r.closure == disp);
                if !backed_by_record && !backed_by_receipt {
                    return Err(ForecastRegistryError::chronology_or_roster(
                        format!(
                            "opportunity `{}` marked `{disp:?}` without an evidenced RowDispositionRecord or ResolutionReceipt (INV-FCST-2)",
                            row.opportunity
                        ),
                        &row.lane,
                    ));
                }
                closed += 1;
            }
            Some(_) => open.push(row.opportunity.clone()),
        }
    }

    let complete = due_rows > 0 && closed == due_rows && omitted.is_empty() && open.is_empty();
    let audit = RosterCoverageAudit {
        due_roster_rows: due_rows,
        closed_dispositions: closed,
        omitted_due_opportunities: omitted.clone(),
        open_due_opportunities: open.clone(),
        closed_ratio_equals_one: complete && tape.is_original_capture,
        is_original_capture: tape.is_original_capture,
    };

    if require_complete && !tape.is_original_capture {
        return Err(ForecastRegistryError::chronology_or_roster(
            "missing original Day-1 capture keeps GATE-FCST-01 open (is_original_capture=false)",
            audit_lane,
        ));
    }
    if require_complete && !omitted.is_empty() {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "pre-capture omission (N4): due roster rows absent from dispositions: {}",
                omitted.join(", ")
            ),
            audit_lane,
        ));
    }
    if require_complete && !complete {
        return Err(ForecastRegistryError::chronology_or_roster(
            format!(
                "incomplete due-row closure: {closed}/{due_rows} closed (open: {})",
                open.join(", ")
            ),
            audit_lane,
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
            return Err(ForecastRegistryError::promotion_or_coverage_missing(
                format!(
                    "RL-AGG-04 skill claim stays Pending under KILL-FCST-1: audited effective items {} < target {} (need >= {} items/month over {} months at rho={})",
                    self.audited_effective_items,
                    self.target_effective_items,
                    self.min_monthly_items_required,
                    self.horizon_months,
                    self.icc_rho
                ),
            ));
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
        definition: "RL-AGG-04 DOT contract letting prospective monitor vs seasonal persistence"
            .into(),
        selection_scope:
            "All eligible authority x project x letting x item cells in registered DOT states"
                .into(),
        composition: "Lifetime monotone α_j = 0.05 / [j * (j + 1)] across all monitor evaluations"
            .into(),
        expected_roster: "Independent Day-1 RL-AGG-04 DOT letting roster".into(),
    };
    let null_family = NullFamilySpec {
        hypothesis: "Forecast skill does not exceed frozen DOT seasonal persistence baseline"
            .into(),
        domain: "p_design <= 0.030 vs unacceptable boundary p_bad = 0.050 across 24-month horizon"
            .into(),
        scope: NullScope::UniformOverRegisteredRegimes,
        regime_roster: Some("dot.lettings.state_x_quarter_regimes.v1".into()),
        generator: None,
        dependence: "Within-month ICC rho=0.05 cluster-correlated letting items".into(),
        proof:
            "Exact binomial lower-tail cutoff at α_j = 1/[20*j*(j+1)] + sequential e-process bound"
                .into(),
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
        construction:
            "Predictable betting martingale over registered first-disclosure score increments"
                .into(),
        predictable_parameters:
            "Adapted strictly to prior resolved months before next letting advertisement".into(),
        stopped_expectation_proof:
            "E_P[E_tau] <= 1 for every admitted null law P under optional stopping".into(),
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
