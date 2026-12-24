//! `BD-049` (`WP-28`, §33.4 / §33.9 / `KILL-AUTH-2` / `OPEN-AUTH-1`) —
//! Admitted M1 allocation-lane record consumed by the signed wedge (`BD-041`)
//! and M1 milestone collectors (`BD-064`, `BD-065`, `BD-044`).
//!
//! Lane selection doctrine (§33.4, §40.5, `ADR-VERIFY-06`):
//! - Pooled arbitration is admitted ONLY when `BD-049.02`'s independently
//!   recorded `GATE-AUTH-02` disposition is `RecordedStratumVerdict::Pass`
//!   in EVERY predeclared required stratum with zero missed denominators.
//! - Producer self-checks (`PassSelfVerified`), `Pending` (including an absent
//!   `BD-049.02` receipt), `Ineligible`, or `Fail` NEVER admit `Pooled`; under
//!   `KILL-AUTH-2` / `OPEN-AUTH-1`, the admitted lane falls back to `Disjoint`
//!   where separately verifiable, otherwise `ParentFifo`, preserving every
//!   missed denominator and citing the fallback integration receipt.
//! - `BD-049.01` (`GATE-AUTH-01`) and `BD-049.03` (`GATE-AUTH-03`) MUST bind
//!   the exact same `build_digest` and `evidence_cut` (mismatch -> exit 8).
//!   `BD-049.02`'s `build_digest` is recorded verbatim and NEVER compared.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::authz::arbiter::{AllocationLane, FallbackLane, MissedDenominator, StratumDisposition};
use crate::ids::EvidenceCutId;
use crate::refusal::RefusalCode;

pub const FQUARRY_REF_491: &str = RefusalCode::Ref491.as_str();
const LANE_RECORD_DOMAIN_TAG: &[u8] = b"fquarry.bd049.admitted-lane.v1\0";

/// Gate verdict recorded on a child stage or stratum receipt (§40.5).
/// Only `Pass` (minted by independent `fquarry-verify`) qualifies capability admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RecordedStratumVerdict {
    Pass,
    PassSelfVerified,
    Pending,
    Ineligible,
    Fail,
}

impl RecordedStratumVerdict {
    pub const fn is_independent_pass(self) -> bool {
        matches!(self, Self::Pass)
    }

    pub const fn is_passing_stage_or_self_check(self) -> bool {
        matches!(self, Self::Pass | Self::PassSelfVerified)
    }
}

/// Typed error for admitted-lane selection and build/cut binding checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaneSelectionError {
    InvalidInput(&'static str),
    BuildOrCutMismatch(String),
    Wire(String),
}

impl LaneSelectionError {
    pub const fn code(&self) -> &'static str {
        FQUARRY_REF_491
    }

    pub const fn exit_code(&self) -> u8 {
        8
    }
}

impl fmt::Display for LaneSelectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::InvalidInput(msg) => f.write_str(msg),
            Self::BuildOrCutMismatch(msg) | Self::Wire(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for LaneSelectionError {}

/// Child receipt binding for `BD-049.01` (`GATE-AUTH-01`) or `BD-049.03` (`GATE-AUTH-03`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChildStageReceipt {
    pub bead_id: String,
    pub gate_id: String,
    pub receipt_id: String,
    pub build_digest: WireDigest,
    pub evidence_cut: EvidenceCutId,
    pub verdict: RecordedStratumVerdict,
}

/// Independently recorded `BD-049.02` (`GATE-AUTH-02`) capability receipt.
/// Its `build_digest` is recorded verbatim and NEVER compared against `BD-049.01`/`BD-049.03`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateAuth02RecordedDisposition {
    pub receipt_id: String,
    pub build_digest: Option<WireDigest>,
    pub stratum_verdicts: BTreeMap<String, RecordedStratumVerdict>,
    pub missed_denominators: Vec<MissedDenominator>,
}

/// Fallback integration receipt metadata over step (5) of `tests/e2e/bd-049.sh`
/// when pooled arbitration is withheld under `KILL-AUTH-2` / `OPEN-AUTH-1`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FallbackIntegrationReceipt {
    pub disjoint_verified: bool,
    pub integration_receipt_id: String,
    pub integration_verdict: RecordedStratumVerdict,
}

/// Complete input to `select_admitted_lane`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneSelectionInput {
    pub required_strata: Vec<String>,
    pub gate_auth_01: ChildStageReceipt,
    pub gate_auth_03: ChildStageReceipt,
    pub gate_auth_02: Option<GateAuth02RecordedDisposition>,
    pub fallback: FallbackIntegrationReceipt,
}

/// Canonical `BD-049` admitted allocation-lane record consumed by `BD-041` (signed wedge)
/// and M1 milestone collectors (`BD-064`, `BD-065`, `BD-044`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdmittedLaneRecord {
    pub schema: String,
    pub synthetic: bool,
    pub no_claim_flags: NoClaimFlags,
    pub selected_lane: AllocationLane,
    pub fallback_lane: Option<FallbackLane>,
    pub pooled_admitted: bool,
    pub kill_auth_2_active: bool,
    pub lane_receipt_id: String,
    pub lane_receipt_is_stage_receipt: bool,
    pub lane_receipt_verdict: RecordedStratumVerdict,
    pub gate_auth_01_bead: String,
    pub gate_auth_01_receipt_id: String,
    pub gate_auth_01_verdict: RecordedStratumVerdict,
    pub gate_auth_03_bead: String,
    pub gate_auth_03_receipt_id: String,
    pub gate_auth_03_verdict: RecordedStratumVerdict,
    pub gate_auth_02_bead: String,
    pub gate_auth_02_receipt_id: Option<String>,
    pub gate_auth_02_build_digest: Option<WireDigest>,
    pub gate_auth_02_dispositions: BTreeMap<String, RecordedStratumVerdict>,
    pub missed_denominators: Vec<MissedDenominator>,
    pub pinned_build_digest: WireDigest,
    pub pinned_evidence_cut: EvidenceCutId,
}

impl AdmittedLaneRecord {
    pub const SCHEMA_V1: &'static str = "fquarry.bd049.admitted_lane.v1";

    /// Validate structural and doctrine invariants after deserialization or construction.
    pub fn validate(&self) -> Result<(), LaneSelectionError> {
        if self.schema != Self::SCHEMA_V1 {
            return Err(LaneSelectionError::InvalidInput(
                "AdmittedLaneRecord schema mismatch",
            ));
        }
        if !self.synthetic {
            return Err(LaneSelectionError::InvalidInput(
                "BD-049 M1 admitted lane record must carry synthetic = true",
            ));
        }
        if self.gate_auth_01_bead != "BD-049.01"
            || self.gate_auth_03_bead != "BD-049.03"
            || self.gate_auth_02_bead != "BD-049.02"
            || self.gate_auth_01_receipt_id.trim().is_empty()
            || self.gate_auth_03_receipt_id.trim().is_empty()
            || self.lane_receipt_id.trim().is_empty()
        {
            return Err(LaneSelectionError::InvalidInput(
                "AdmittedLaneRecord carries invalid bead or receipt identifiers",
            ));
        }
        if !self.gate_auth_01_verdict.is_passing_stage_or_self_check()
            || !self.gate_auth_03_verdict.is_passing_stage_or_self_check()
        {
            return Err(LaneSelectionError::InvalidInput(
                "mandatory child gates BD-049.01 and BD-049.03 must be Pass or PassSelfVerified",
            ));
        }
        let lane_consistent = match self.selected_lane {
            AllocationLane::Pooled => {
                self.pooled_admitted
                    && !self.kill_auth_2_active
                    && self.fallback_lane.is_none()
                    && self.lane_receipt_is_stage_receipt
                    && self.lane_receipt_verdict.is_independent_pass()
                    && self.missed_denominators.is_empty()
                    && self.gate_auth_02_receipt_id.is_some()
                    && !self.gate_auth_02_dispositions.is_empty()
                    && self
                        .gate_auth_02_dispositions
                        .values()
                        .copied()
                        .all(RecordedStratumVerdict::is_independent_pass)
            }
            AllocationLane::Disjoint => {
                !self.pooled_admitted
                    && self.kill_auth_2_active
                    && self.fallback_lane == Some(FallbackLane::DisjointPreallocation)
                    && !self.lane_receipt_is_stage_receipt
                    && self.lane_receipt_verdict.is_passing_stage_or_self_check()
            }
            AllocationLane::ParentFifo => {
                !self.pooled_admitted
                    && self.kill_auth_2_active
                    && self.fallback_lane == Some(FallbackLane::ParentOperatedBaseline)
                    && !self.lane_receipt_is_stage_receipt
                    && self.lane_receipt_verdict.is_passing_stage_or_self_check()
            }
        };
        if !lane_consistent {
            return Err(LaneSelectionError::InvalidInput(
                "AdmittedLaneRecord violates pooled/fallback/KILL-AUTH-2 invariants",
            ));
        }
        Ok(())
    }

    /// Domain-separated BLAKE3-256 digest over canonical JCS JSON bytes.
    pub fn digest(&self) -> Result<WireDigest, LaneSelectionError> {
        let bytes = to_jcs_bytes(self, DecodeBudget::standard())
            .map_err(|e| LaneSelectionError::Wire(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(LANE_RECORD_DOMAIN_TAG);
        hasher.update(&bytes);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| LaneSelectionError::Wire(e.to_string()))
    }
}

/// Select the admitted M1 allocation lane from child receipts (`BD-049.01`, `BD-049.02`,
/// `BD-049.03`) under §33.4, `KILL-AUTH-2`, and `OPEN-AUTH-1`.
pub fn select_admitted_lane(
    input: &LaneSelectionInput,
) -> Result<AdmittedLaneRecord, LaneSelectionError> {
    if input.required_strata.is_empty() || input.required_strata.iter().any(|s| s.trim().is_empty())
    {
        return Err(LaneSelectionError::InvalidInput(
            "required_strata must be non-empty with non-blank entries",
        ));
    }
    let mut seen_strata = BTreeSet::new();
    for s in &input.required_strata {
        if !seen_strata.insert(s.as_str()) {
            return Err(LaneSelectionError::InvalidInput(
                "duplicate stratum in required_strata",
            ));
        }
    }
    if input.gate_auth_01.bead_id != "BD-049.01"
        || input.gate_auth_01.gate_id != "GATE-AUTH-01"
        || input.gate_auth_01.receipt_id.trim().is_empty()
    {
        return Err(LaneSelectionError::InvalidInput(
            "gate_auth_01 must identify BD-049.01 / GATE-AUTH-01 with non-empty receipt_id",
        ));
    }
    if input.gate_auth_03.bead_id != "BD-049.03"
        || input.gate_auth_03.gate_id != "GATE-AUTH-03"
        || input.gate_auth_03.receipt_id.trim().is_empty()
    {
        return Err(LaneSelectionError::InvalidInput(
            "gate_auth_03 must identify BD-049.03 / GATE-AUTH-03 with non-empty receipt_id",
        ));
    }
    if !input.gate_auth_01.verdict.is_passing_stage_or_self_check() {
        return Err(LaneSelectionError::InvalidInput(
            "mandatory stage gate BD-049.01 (GATE-AUTH-01) must be Pass or PassSelfVerified",
        ));
    }
    if !input.gate_auth_03.verdict.is_passing_stage_or_self_check() {
        return Err(LaneSelectionError::InvalidInput(
            "mandatory stage gate BD-049.03 (GATE-AUTH-03) must be Pass or PassSelfVerified",
        ));
    }
    if input.fallback.integration_receipt_id.trim().is_empty() {
        return Err(LaneSelectionError::InvalidInput(
            "fallback integration_receipt_id must be non-empty",
        ));
    }
    if let Some(g2) = &input.gate_auth_02 {
        if g2.receipt_id.trim().is_empty() {
            return Err(LaneSelectionError::InvalidInput(
                "gate_auth_02 receipt_id must be non-empty when present",
            ));
        }
        if g2.stratum_verdicts.keys().any(|k| k.trim().is_empty()) {
            return Err(LaneSelectionError::InvalidInput(
                "gate_auth_02 stratum_verdicts keys must be non-empty",
            ));
        }
        if g2.missed_denominators.iter().any(|m| {
            m.trace_id.trim().is_empty()
                || m.scope.trim().is_empty()
                || m.disposition == StratumDisposition::PassSelfVerified
        }) {
            return Err(LaneSelectionError::InvalidInput(
                "gate_auth_02 missed_denominators entries must have non-blank trace_id/scope and non-PassSelfVerified disposition",
            ));
        }
    }

    // BD-049 AC #5: BD-049.01 and BD-049.03 MUST bind the exact same build_digest and cut.
    if input.gate_auth_01.build_digest != input.gate_auth_03.build_digest {
        return Err(LaneSelectionError::BuildOrCutMismatch(format!(
            "BD-049.01 build digest {} != BD-049.03 build digest {}",
            input.gate_auth_01.build_digest.as_str(),
            input.gate_auth_03.build_digest.as_str()
        )));
    }
    if input.gate_auth_01.evidence_cut != input.gate_auth_03.evidence_cut {
        return Err(LaneSelectionError::BuildOrCutMismatch(format!(
            "BD-049.01 evidence_cut `{}` != BD-049.03 evidence_cut `{}`",
            input.gate_auth_01.evidence_cut.as_str(),
            input.gate_auth_03.evidence_cut.as_str()
        )));
    }

    // Build complete per-stratum disposition map; missing BD-049.02 or missing stratum -> Pending.
    let mut dispositions = BTreeMap::new();
    let (g2_receipt_id, g2_build_digest, missed_denominators) = match &input.gate_auth_02 {
        Some(g2) => {
            for (k, v) in &g2.stratum_verdicts {
                dispositions.insert(k.clone(), *v);
            }
            for req in &input.required_strata {
                dispositions
                    .entry(req.clone())
                    .or_insert(RecordedStratumVerdict::Pending);
            }
            (
                Some(g2.receipt_id.clone()),
                g2.build_digest.clone(),
                g2.missed_denominators.clone(),
            )
        }
        None => {
            for req in &input.required_strata {
                dispositions.insert(req.clone(), RecordedStratumVerdict::Pending);
            }
            (None, None, Vec::new())
        }
    };

    // Pooled is admitted ONLY when EVERY required stratum AND every recorded
    // disposition (including overall if present) has independent `Pass` AND
    // zero missed denominators are recorded.
    let all_required_pass = input.gate_auth_02.is_some()
        && missed_denominators.is_empty()
        && dispositions
            .values()
            .copied()
            .all(RecordedStratumVerdict::is_independent_pass)
        && input.required_strata.iter().all(|s| {
            dispositions
                .get(s)
                .copied()
                .is_some_and(RecordedStratumVerdict::is_independent_pass)
        });

    let (
        selected_lane,
        fallback_lane,
        pooled_admitted,
        kill_auth_2_active,
        lane_receipt_id,
        lane_receipt_is_stage_receipt,
        lane_receipt_verdict,
    ) = if all_required_pass {
        (
            AllocationLane::Pooled,
            None,
            true,
            false,
            g2_receipt_id.clone().expect("checked Some above"),
            true,
            RecordedStratumVerdict::Pass,
        )
    } else {
        if !input
            .fallback
            .integration_verdict
            .is_passing_stage_or_self_check()
        {
            return Err(LaneSelectionError::InvalidInput(
                "fallback integration_verdict must be Pass or PassSelfVerified when pooled is withheld",
            ));
        }
        if input.fallback.disjoint_verified {
            (
                AllocationLane::Disjoint,
                Some(FallbackLane::DisjointPreallocation),
                false,
                true,
                input.fallback.integration_receipt_id.clone(),
                false,
                input.fallback.integration_verdict,
            )
        } else {
            (
                AllocationLane::ParentFifo,
                Some(FallbackLane::ParentOperatedBaseline),
                false,
                true,
                input.fallback.integration_receipt_id.clone(),
                false,
                input.fallback.integration_verdict,
            )
        }
    };

    let record = AdmittedLaneRecord {
        schema: AdmittedLaneRecord::SCHEMA_V1.into(),
        synthetic: true,
        no_claim_flags: NoClaimFlags::FALSE,
        selected_lane,
        fallback_lane,
        pooled_admitted,
        kill_auth_2_active,
        lane_receipt_id,
        lane_receipt_is_stage_receipt,
        lane_receipt_verdict,
        gate_auth_01_bead: input.gate_auth_01.bead_id.clone(),
        gate_auth_01_receipt_id: input.gate_auth_01.receipt_id.clone(),
        gate_auth_01_verdict: input.gate_auth_01.verdict,
        gate_auth_03_bead: input.gate_auth_03.bead_id.clone(),
        gate_auth_03_receipt_id: input.gate_auth_03.receipt_id.clone(),
        gate_auth_03_verdict: input.gate_auth_03.verdict,
        gate_auth_02_bead: "BD-049.02".into(),
        gate_auth_02_receipt_id: g2_receipt_id,
        gate_auth_02_build_digest: g2_build_digest,
        gate_auth_02_dispositions: dispositions,
        missed_denominators,
        pinned_build_digest: input.gate_auth_01.build_digest.clone(),
        pinned_evidence_cut: input.gate_auth_01.evidence_cut.clone(),
    };
    record.validate()?;
    Ok(record)
}
