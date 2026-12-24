//! Whole-milestone collection mode, milestone-bundle assembly check, bootstrap smoke-log
//! verifier, and BD-067 cut-freeze/scope-driver helpers (`gates::collect`, WP-06 / BD-068.01,
//! plan §§36.4, 41.2, 45.1, 45.3, 46.3).
//!
//! Parameterized by `--milestone M0|M1|M2|M3|M4` so BD-068/BD-025 (M0) and
//! BD-064/BD-065/BD-044 (M1) execute on frozen release cuts without adding source.
//! Zero floating-point types appear in any serialized wire structure (JCS strictness).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    CleanBuildManifest, IndependenceClaim, RunnerKind, VERIFY_BUDGET, VerifyBundle,
    decode_fixed_hex,
};
use crate::gates::stage_design::{StageDesignEntry, StageDesignKind, parse_stage_designs_toml};
use crate::gates::trust_root::{StageRegistration, TrustRoot};
use crate::gates::verdict::{GateVerdict, VerificationReport};
use crate::known_answers::blake3_wire_digest;
use crate::oracles::ComparisonRule;

/// Canonical schema identifiers.
pub const COLLECTION_RECEIPT_SCHEMA_V1: &str = "fquarry.collection_receipt.v1";
pub const STAGE_RECEIPT_SCHEMA_V1: &str = "fquarry.stage_receipt.v1";
pub const MILESTONE_RECEIPT_SCHEMA_V1: &str = "fquarry.milestone_receipt.v1";
pub const COLLECTION_SIGN_DOMAIN: &str = "fquarry.verify.collection_receipt.sig.v1";
pub const STAGE_RECEIPT_SIGN_DOMAIN: &str = "fquarry.verify.stage_receipt.sig.v1";

/// §45.1 verbatim never-on-a-fallback gate list: safety, isolation, integrity, allowlist,
/// and wedge-trace predicates NEVER close on a fallback.
pub const NEVER_ON_A_FALLBACK_GATES: &[&str] = &[
    "GATE-SCOPE-01",
    "GATE-SEAL-01",
    "GATE-SEAL-02",
    "GATE-WALL-01",
    "GATE-DATA-01",
    "GATE-AUTH-01",
    "GATE-AUTH-03",
    "GATE-LEDGER-01",
    "GATE-LEDGER-02",
    "GATE-LEDGER-03",
    "GATE-HAUL-02",
    "GATE-GYM-01",
    "GATE-GYM-03",
    "GATE-SURF-02",
];

/// Returns `true` if `gate` is on the §45.1 never-on-a-fallback list.
pub fn is_never_on_a_fallback_gate(gate: &str) -> bool {
    NEVER_ON_A_FALLBACK_GATES.contains(&gate)
}

/// Program milestone parameter (`--milestone M0|M1|M2|M3|M4`, §46.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MilestoneId {
    M0,
    M1,
    M2,
    M3,
    M4,
}

impl MilestoneId {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M4" => Ok(Self::M4),
            other => Err(format!("invalid milestone `{other}`; expected M0..M4")),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
        }
    }

    /// Returns `true` when `row_milestone` (either `"M0"` or a qualification window like
    /// `"M0–M1"`) is claimed at `self`. A window `"M0–M1"` is claimed at `M1`, NEVER at `M0`.
    pub fn claims_row(self, row_milestone: &str) -> bool {
        if row_milestone == self.as_str() {
            return true;
        }
        if let Some((_, end)) = row_milestone.split_once('–') {
            return end == self.as_str();
        }
        if let Some((_, end)) = row_milestone.split_once('-') {
            return end == self.as_str();
        }
        false
    }
}

impl fmt::Display for MilestoneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Stage treatment from §45.3 (ALWAYS read from verifier trust root, NEVER from receipts).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageTreatment {
    Exit,
    Capability,
    Monitor,
}

/// Fallback disposition from §45.3 (ALWAYS read from verifier trust root, NEVER from receipts).
///
/// A narrowed close is a stage of its own: it is registered, and it passes on its own independent receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FallbackRule {
    DateMoves,
    Narrow {
        stage: Box<RegisteredStage>,
    },
    /// Narrows only for the one failure that the row names; every other failure moves the date.
    Mixed {
        admitted_failure: String,
        stage: Box<RegisteredStage>,
    },
    WithholdCapability,
    MonitorOnly,
}

impl FallbackRule {
    fn narrow_stage(&self) -> Option<&RegisteredStage> {
        match self {
            Self::Narrow { stage } | Self::Mixed { stage, .. } => Some(stage),
            Self::DateMoves | Self::WithholdCapability | Self::MonitorOnly => None,
        }
    }
}

/// Registered output comparison rule (§41.2, §13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OutputComparisonMode {
    /// Portable-exact: compare exact canonical BLAKE3 digests.
    PortableExactDigest,
    /// Tolerance / native comparison by registered integer micro-unit tolerance.
    ToleranceMicroUnits {
        expected_micro_units: i128,
        max_abs_delta_micro_units: u128,
    },
    /// Sealed world result: requires authorized BD-012 sealer attestation digest + key id.
    SealedAttestation {
        required_sealer_key_id: String,
        expected_attestation_digest: WireDigest,
    },
}

/// Typed independence claim attached to a stage receipt (§40.5, ADR-VERIFY-06).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReceiptIndependenceClaim {
    Custody {
        principal: String,
        storage: String,
    },
    Recomputation {
        pinned_inputs: WireDigest,
    },
    Implementation {
        oracle: String,
        derivation: WireDigest,
    },
    EmpiricalMeasurement {
        observation: String,
    },
}

impl From<&IndependenceClaim> for ReceiptIndependenceClaim {
    fn from(claim: &IndependenceClaim) -> Self {
        match claim {
            IndependenceClaim::Custody { principal, storage } => Self::Custody {
                principal: principal.as_str().to_owned(),
                storage: storage.as_str().to_owned(),
            },
            IndependenceClaim::Recomputation { pinned_inputs } => Self::Recomputation {
                pinned_inputs: pinned_inputs.clone(),
            },
            IndependenceClaim::Implementation { oracle, derivation } => Self::Implementation {
                oracle: oracle.as_str().to_owned(),
                derivation: derivation.clone(),
            },
            IndependenceClaim::EmpiricalMeasurement { observation } => Self::EmpiricalMeasurement {
                observation: observation.as_str().to_owned(),
            },
        }
    }
}

/// One stage that the verifier's trust root registers for a §45.3 row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RegisteredStage {
    /// Digest of the `StageRegistration`: the stage that a verdict, and so a stage receipt, names.
    pub registered_stage: WireDigest,
    /// The bead of the row whose evidence this stage holds.
    pub bead: String,
    pub scope: String,
    pub runner_hosts: Vec<String>,
    /// Custody and recomputation are always required; these two only where the registration says so.
    pub require_implementation: bool,
    pub require_empirical_measurement: bool,
    pub expected_step_order: Vec<String>,
    pub expected_output_digests: BTreeMap<String, WireDigest>,
    pub output_mode: OutputComparisonMode,
}

/// One §45.3 row in a milestone roster, with every stage that must pass for it (§41.2).
///
/// It cannot be decoded: a roster comes from the frozen tree and the trust root, never from a file beside the receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MilestoneStageSlot {
    /// Row key of §45.3 (`compute_stage_key`), as in `MilestoneScope.required_exit_stages`.
    pub stage_key: WireDigest,
    pub gate: String,
    pub milestone_spec: String,
    pub treatment: StageTreatment,
    pub fallback: FallbackRule,
    /// A shared row has one or more stages for each of its beads; each needs its own receipt.
    pub stages: Vec<RegisteredStage>,
    /// What the row needs and the trust root does not register, one sentence each. It holds an exit.
    pub unregistered: Vec<String>,
    /// True ONLY for the collector's own output stage (`GATE-VERIFY-01` collection), which
    /// §41.2 excludes from the collector's input roster and delegates to the bundle assembler.
    pub is_collector_output: bool,
}

/// Frozen milestone stage-key roster produced from the trust root (§41.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FrozenMilestoneRoster {
    pub milestone: MilestoneId,
    /// Row key of the collector's own output stage.
    pub collector_output_stage: Option<WireDigest>,
    /// Stages registered for that row. No input receipt may name one.
    pub collector_stages: Vec<WireDigest>,
    pub input_slots: Vec<MilestoneStageSlot>,
    pub roster_digest: WireDigest,
}

impl FrozenMilestoneRoster {
    /// Freeze the stage-key roster for `milestone` from verifier-owned `slots`.
    /// Rejects a row or a stage that appears twice, a row without any stage or gap, and a second collector output.
    pub fn freeze(milestone: MilestoneId, slots: &[MilestoneStageSlot]) -> Result<Self, String> {
        let mut rows = BTreeSet::new();
        let mut stages = BTreeSet::new();
        let mut input_slots = Vec::new();
        let mut collector: Option<&MilestoneStageSlot> = None;

        for slot in slots {
            if !milestone.claims_row(&slot.milestone_spec) {
                continue;
            }
            if !rows.insert(&slot.stage_key) {
                return Err(format!(
                    "duplicate stage_key `{}` in milestone {milestone} roster",
                    slot.stage_key
                ));
            }
            for stage in slot.stages.iter().chain(slot.fallback.narrow_stage()) {
                if !stages.insert(&stage.registered_stage) {
                    return Err(format!(
                        "duplicate registered_stage `{}` ({}) in milestone {milestone} roster",
                        stage.registered_stage, slot.gate
                    ));
                }
            }
            if slot.is_collector_output {
                if collector.replace(slot).is_some() {
                    return Err(format!(
                        "multiple collector output rows in milestone {milestone} roster"
                    ));
                }
            } else if slot.stages.is_empty() && slot.unregistered.is_empty() {
                return Err(format!(
                    "row {} names neither a stage nor what it lacks",
                    slot.gate
                ));
            } else {
                input_slots.push(slot.clone());
            }
        }
        // Canonical deterministic order by row key.
        input_slots.sort_by(|a, b| a.stage_key.cmp(&b.stage_key));
        let collector_output_stage = collector.map(|slot| slot.stage_key.clone());
        let collector_stages = collector.map_or_else(Vec::new, |slot| {
            slot.stages
                .iter()
                .map(|stage| stage.registered_stage.clone())
                .collect()
        });
        let bytes = to_jcs_bytes(
            &(
                &milestone,
                &collector_output_stage,
                &collector_stages,
                &input_slots,
            ),
            VERIFY_BUDGET,
        )
        .map_err(|e| e.message)?;
        let roster_digest = blake3_wire_digest(&bytes);
        Ok(Self {
            milestone,
            collector_output_stage,
            collector_stages,
            input_slots,
            roster_digest,
        })
    }

    /// The exact `required_exit_stages` list (`input_slots` exits + collector's own output stage).
    pub fn required_exit_stages(&self) -> Vec<WireDigest> {
        let mut out: Vec<WireDigest> = self
            .input_slots
            .iter()
            .filter(|s| s.treatment == StageTreatment::Exit)
            .map(|s| s.stage_key.clone())
            .collect();
        if let Some(ref c) = self.collector_output_stage {
            out.push(c.clone());
        }
        out.sort();
        out
    }
}

/// Trust configuration for whole-milestone collection (verifier-owned).
#[derive(Clone, Debug)]
pub struct CollectionTrust {
    pub verifier_principal: String,
    pub verifier_verifying_key: VerifyingKey,
    pub registered_bootstrap_logs: Vec<BootstrapSmokeLogSpec>,
}

/// Status claimed by an input stage receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputReceiptStatus {
    Pass,
    Fail,
    Pending,
    Ineligible,
}

/// Narrowed fallback claim attached to the receipt of a failed exit stage. The receipt that it cites must be supplied
/// too: it belongs to the narrow stage that the row registers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NarrowFallbackClaim {
    pub failure_tag: String,
    pub independent_narrow_receipt_id: String,
}

/// Stage receipt submitted to whole-milestone collection. `fquarry-verify bundle --stage-receipt` writes it unsigned
/// for a `Pass`; the verifier principal signs it with `xtask sign-collection-receipt`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageReceiptInput {
    pub schema: String,
    pub receipt_id: String,
    pub registered_stage: WireDigest,
    pub gate: String,
    pub scope: String,
    pub producer: String,
    pub verifier: String,
    pub build_cut_digest: WireDigest,
    pub runner_kind: RunnerKind,
    pub runner_host: String,
    pub status: InputReceiptStatus,
    pub independence: Vec<ReceiptIndependenceClaim>,
    pub step_log_order: Vec<String>,
    pub output_digests: BTreeMap<String, WireDigest>,
    #[serde(default)]
    pub observed_micro_units: Option<i128>,
    #[serde(default)]
    pub sealer_key_id: Option<String>,
    #[serde(default)]
    pub sealed_attestation_digest: Option<WireDigest>,
    #[serde(default)]
    pub narrow_fallback: Option<NarrowFallbackClaim>,
    pub signature_hex: String,
}

impl StageReceiptInput {
    /// The unsigned receipt of a `Pass` that `verify_bundle` reached on `bundle` under `root`.
    ///
    /// Everything in it comes from the bundle that was checked and from the trust root that checked it. Any other
    /// verdict, or a report of another bundle, issues none.
    pub fn of_pass(
        report: &VerificationReport,
        bundle: &VerifyBundle,
        root: &TrustRoot,
    ) -> Result<Self, String> {
        let GateVerdict::Pass(proof) = report.verdict() else {
            return Err("only a `Pass` issues a stage receipt".to_owned());
        };
        if !report.closes_gate()
            || report.bundle_id() != Some(&bundle.bundle_id)
            || report.verifier_principal() != &root.verifier_principal
        {
            return Err("the report does not belong to this bundle and trust root".to_owned());
        }
        let stage = root
            .lookup_stage(&bundle.registered_stage)
            .ok_or("the trust root does not register the bundle's stage")?;
        let manifest = bundle
            .clean_build_manifest
            .as_ref()
            .ok_or("the bundle holds no clean build manifest, so it names no build cut")?;
        Ok(Self {
            schema: STAGE_RECEIPT_SCHEMA_V1.to_owned(),
            receipt_id: proof.independent_rerun().as_str().to_owned(),
            registered_stage: bundle.registered_stage.clone(),
            gate: stage.gate.as_str().to_owned(),
            scope: stage.scope.clone(),
            producer: bundle.producer.as_str().to_owned(),
            verifier: root.verifier_principal.as_str().to_owned(),
            build_cut_digest: manifest.digest().map_err(|e| e.message)?,
            runner_kind: bundle.runner.kind,
            runner_host: bundle.runner.host.clone(),
            status: InputReceiptStatus::Pass,
            independence: bundle
                .independence
                .iter()
                .map(ReceiptIndependenceClaim::from)
                .collect(),
            step_log_order: bundle.steps.iter().map(|step| step.step.clone()).collect(),
            output_digests: bundle
                .outputs
                .iter()
                .map(|output| (output.name.clone(), output.digest.clone()))
                .collect(),
            observed_micro_units: None,
            sealer_key_id: None,
            sealed_attestation_digest: None,
            narrow_fallback: None,
            signature_hex: String::new(),
        })
    }

    pub fn signing_preimage(&self) -> Result<Vec<u8>, String> {
        #[derive(Serialize)]
        struct Body<'a> {
            schema: &'a str,
            receipt_id: &'a str,
            registered_stage: &'a WireDigest,
            gate: &'a str,
            scope: &'a str,
            producer: &'a str,
            verifier: &'a str,
            build_cut_digest: &'a WireDigest,
            runner_kind: RunnerKind,
            runner_host: &'a str,
            status: InputReceiptStatus,
            independence: &'a [ReceiptIndependenceClaim],
            step_log_order: &'a [String],
            output_digests: &'a BTreeMap<String, WireDigest>,
            observed_micro_units: Option<i128>,
            sealer_key_id: Option<&'a str>,
            sealed_attestation_digest: Option<&'a WireDigest>,
            narrow_fallback: Option<&'a NarrowFallbackClaim>,
        }
        let jcs = to_jcs_bytes(
            &Body {
                schema: &self.schema,
                receipt_id: &self.receipt_id,
                registered_stage: &self.registered_stage,
                gate: &self.gate,
                scope: &self.scope,
                producer: &self.producer,
                verifier: &self.verifier,
                build_cut_digest: &self.build_cut_digest,
                runner_kind: self.runner_kind,
                runner_host: &self.runner_host,
                status: self.status,
                independence: &self.independence,
                step_log_order: &self.step_log_order,
                output_digests: &self.output_digests,
                observed_micro_units: self.observed_micro_units,
                sealer_key_id: self.sealer_key_id.as_deref(),
                sealed_attestation_digest: self.sealed_attestation_digest.as_ref(),
                narrow_fallback: self.narrow_fallback.as_ref(),
            },
            VERIFY_BUDGET,
        )
        .map_err(|e| e.message)?;
        Ok(domain_prefixed(STAGE_RECEIPT_SIGN_DOMAIN, &jcs))
    }
}

/// Preregistered standalone JSONL smoke-log spec for bootstrap and standalone clock beads (§47).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapSmokeLogSpec {
    pub bead_id: String,
    /// Each step with the exit code that it must have. No log matches an empty list.
    pub steps: Vec<(String, i32)>,
}

/// The logs that `registries/bootstrap_logs.json` of a frozen tree registers for `milestone`.
pub fn bootstrap_log_specs(
    milestone: MilestoneId,
    tree: &Path,
) -> Result<Vec<BootstrapSmokeLogSpec>, String> {
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Registry {
        schema: String,
        milestones: BTreeMap<MilestoneId, Vec<BootstrapSmokeLogSpec>>,
    }
    const NAME: &str = "registries/bootstrap_logs.json";
    let (mut registry, _): (Registry, _) = from_strict_json(&read_file(tree, NAME)?, VERIFY_BUDGET)
        .map_err(|e| format!("{NAME}: {}", e.message))?;
    if registry.schema != "fquarry.bootstrap_logs.v1" {
        return Err(format!("{NAME}: unknown schema `{}`", registry.schema));
    }
    let specs = registry.milestones.remove(&milestone).unwrap_or_default();
    let beads: BTreeSet<&str> = specs.iter().map(|spec| spec.bead_id.as_str()).collect();
    if beads.len() != specs.len() {
        return Err(format!("{NAME}: a bead has two lists"));
    }
    Ok(specs)
}

/// One record in a preregistered standalone bootstrap JSONL smoke log (§40.3 fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BootstrapSmokeRecord {
    pub run_id: String,
    pub step: String,
    pub world: String,
    pub command: String,
    pub argv_digest: WireDigest,
    pub exit_code: i32,
    pub duration_ms: u64,
    pub output_digests: BTreeMap<String, WireDigest>,
}

/// Verified bootstrap smoke-log summary (never grants gate or milestone credit alone, §47).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BootstrapCheckRecord {
    pub bead_id: String,
    pub log_digest: WireDigest,
    pub step_count: usize,
    pub credit_granted: bool,
}

/// Verify a standalone bootstrap or clock JSONL smoke log against its preregistered step list.
/// A missing, reordered or duplicate step, or one with another exit code, fails with exit 8. Never grants
/// gate/milestone credit.
pub fn verify_bootstrap_smoke_log(
    spec: &BootstrapSmokeLogSpec,
    jsonl_content: &str,
) -> Result<BootstrapCheckRecord, String> {
    if spec.steps.is_empty() {
        return Err(format!(
            "bootstrap log {}: no steps are registered for it",
            spec.bead_id
        ));
    }
    let mut observed_steps = Vec::new();
    let mut seen = BTreeSet::new();
    for (idx, line) in jsonl_content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (rec, _): (BootstrapSmokeRecord, _) =
            from_strict_json(trimmed.as_bytes(), VERIFY_BUDGET).map_err(|e| {
                format!(
                    "bootstrap log {} line {}: invalid strict JSON: {}",
                    spec.bead_id,
                    idx + 1,
                    e.message
                )
            })?;
        if rec.run_id.trim().is_empty() || rec.command.trim().is_empty() {
            return Err(format!(
                "bootstrap log {} line {}: missing required §40.3 run_id/command",
                spec.bead_id,
                idx + 1
            ));
        }
        if !matches!(rec.world.as_str(), "Sim" | "Replay" | "Shadow" | "Reality") {
            return Err(format!(
                "bootstrap log {} line {}: invalid world `{}`",
                spec.bead_id,
                idx + 1,
                rec.world
            ));
        }
        if rec.exit_code == 1 {
            return Err(format!(
                "bootstrap log {} line {}: forbidden exit code 1 (§12.4)",
                spec.bead_id,
                idx + 1
            ));
        }
        if !seen.insert(rec.step.clone()) {
            return Err(format!(
                "bootstrap log {}: duplicate step `{}`",
                spec.bead_id, rec.step
            ));
        }
        observed_steps.push((rec.step, rec.exit_code));
    }
    let longer = observed_steps.len().max(spec.steps.len());
    if let Some(at) = (0..longer).find(|&at| spec.steps.get(at) != observed_steps.get(at)) {
        return Err(format!(
            "bootstrap log {}: step mismatch at step {} (expected {:?}, observed {:?})",
            spec.bead_id,
            at + 1,
            spec.steps.get(at),
            observed_steps.get(at)
        ));
    }
    Ok(BootstrapCheckRecord {
        bead_id: spec.bead_id.clone(),
        log_digest: blake3_wire_digest(jsonl_content.as_bytes()),
        step_count: observed_steps.len(),
        credit_granted: false,
    })
}

/// Recorded disposition for one stage inside `CollectionReceipt`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CollectedStageOutcome {
    /// One receipt and one admitted scope per registered stage of the row.
    Passed {
        receipt_ids: Vec<String>,
        admitted_scopes: Vec<String>,
    },
    /// `receipt_ids` are those of the row's other stages, which passed as registered.
    PassedNarrowed {
        failed_verdict_receipt_id: String,
        narrow_receipt_id: String,
        receipt_ids: Vec<String>,
        admitted_scopes: Vec<String>,
    },
    WithheldCapability {
        receipt_id: Option<String>,
        reason: String,
    },
    MonitorReported {
        receipt_id: Option<String>,
        status: String,
    },
    NotYetEvaluatedAtCut,
}

/// The verdict on one §45.3 row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectedStageRecord {
    pub stage_key: WireDigest,
    pub gate: String,
    pub treatment: StageTreatment,
    pub build_cut_digest: WireDigest,
    pub outcome: CollectedStageOutcome,
}

/// Whole-milestone collection receipt emitted unsigned by `fquarry-verify collect` (§41.2, §46.3)
/// and signed out-of-process by `xtask sign-collection-receipt` before `fquarry-verify assemble`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionReceipt {
    pub schema: String,
    pub milestone: MilestoneId,
    pub verifier_principal: String,
    pub build_cut_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub collector_output_stage: Option<WireDigest>,
    pub stage_records: Vec<CollectedStageRecord>,
    pub bootstrap_checks: Vec<BootstrapCheckRecord>,
    pub signature_hex: String,
}

impl CollectionReceipt {
    pub fn signing_preimage(&self) -> Result<Vec<u8>, String> {
        #[derive(Serialize)]
        struct Body<'a> {
            schema: &'a str,
            milestone: MilestoneId,
            verifier_principal: &'a str,
            build_cut_digest: &'a WireDigest,
            roster_digest: &'a WireDigest,
            collector_output_stage: Option<&'a WireDigest>,
            stage_records: &'a [CollectedStageRecord],
            bootstrap_checks: &'a [BootstrapCheckRecord],
        }
        let jcs = to_jcs_bytes(
            &Body {
                schema: &self.schema,
                milestone: self.milestone,
                verifier_principal: &self.verifier_principal,
                build_cut_digest: &self.build_cut_digest,
                roster_digest: &self.roster_digest,
                collector_output_stage: self.collector_output_stage.as_ref(),
                stage_records: &self.stage_records,
                bootstrap_checks: &self.bootstrap_checks,
            },
            VERIFY_BUDGET,
        )
        .map_err(|e| e.message)?;
        Ok(domain_prefixed(COLLECTION_SIGN_DOMAIN, &jcs))
    }

    pub fn canonical_jcs_bytes(&self) -> Result<Vec<u8>, String> {
        to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.message)
    }

    pub fn is_signed(&self) -> bool {
        !self.signature_hex.is_empty()
    }

    pub fn verify_signature(&self, vk: &VerifyingKey) -> Result<(), String> {
        if self.signature_hex.is_empty() {
            return Err("collection receipt is unsigned (empty signature_hex)".to_owned());
        }
        let sig_bytes = decode_fixed_hex::<64>(&self.signature_hex)?;
        let sig = Signature::from_bytes(&sig_bytes);
        let pre = self.signing_preimage()?;
        vk.verify_strict(&pre, &sig)
            .map_err(|_| "collection receipt Ed25519 signature verification failed".to_owned())
    }
}

/// First failure and invalidation report returned when collection holds exit (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionFailure {
    pub exit_code: u8,
    pub refusal_code: String,
    pub first_failure_stage: String,
    pub reason: String,
    pub stages_to_reproduce: Vec<String>,
    pub valid_unaffected_stages: Vec<WireDigest>,
}

impl CollectionFailure {
    /// `held` has every stage to reproduce with its reason, the first one first.
    fn held(held: Vec<(String, String)>, valid_unaffected_stages: Vec<WireDigest>) -> Box<Self> {
        let (first_failure_stage, reason) = held[0].clone();
        Box::new(Self {
            exit_code: 8,
            refusal_code: "FQUARRY-REF-233".into(),
            first_failure_stage,
            reason,
            stages_to_reproduce: held.into_iter().map(|(stage, _)| stage).collect(),
            valid_unaffected_stages,
        })
    }
}

/// Check every registered bootstrap and standalone clock log against its step list. That earns no gate or milestone
/// credit (§47).
pub fn check_bootstrap_logs(
    specs: &[BootstrapSmokeLogSpec],
    logs: &BTreeMap<String, String>,
) -> Result<Vec<BootstrapCheckRecord>, Box<CollectionFailure>> {
    let mut sorted: Vec<&BootstrapSmokeLogSpec> = specs.iter().collect();
    sorted.sort_by(|a, b| a.bead_id.cmp(&b.bead_id));
    sorted
        .into_iter()
        .map(|spec| {
            let checked = match logs.get(&spec.bead_id) {
                Some(jsonl) => verify_bootstrap_smoke_log(spec, jsonl),
                None => Err(format!(
                    "missing preregistered bootstrap smoke log for {}",
                    spec.bead_id
                )),
            };
            checked.map_err(|reason| {
                CollectionFailure::held(vec![(spec.bead_id.clone(), reason)], Vec::new())
            })
        })
        .collect()
}

/// The verdict of [`collect_milestone`] on one row, so that a log can hold a step for each row.
///
/// It sees only the receipts for the stages of that row. What shows only in the whole set (one receipt for two rows,
/// for no row, or for the collector's own) is left to `collect_milestone`, so a passing row collects nothing. `None`
/// for a key that is no input row of the roster.
pub fn collect_row(
    trust: &CollectionTrust,
    roster: &FrozenMilestoneRoster,
    build_cut_digest: &WireDigest,
    receipts: &[StageReceiptInput],
    stage_key: &WireDigest,
) -> Option<Result<CollectedStageRecord, Box<CollectionFailure>>> {
    let mut alone = roster.clone();
    alone
        .input_slots
        .retain(|slot| &slot.stage_key == stage_key);
    let slot = alone.input_slots.first()?;
    let own: Vec<StageReceiptInput> = receipts
        .iter()
        .filter(|receipt| {
            slot.stages
                .iter()
                .chain(slot.fallback.narrow_stage())
                .any(|stage| stage.registered_stage == receipt.registered_stage)
        })
        .cloned()
        .collect();
    let trust = CollectionTrust {
        registered_bootstrap_logs: Vec::new(),
        ..trust.clone()
    };
    let collected = collect_milestone(&trust, &alone, build_cut_digest, &own, &BTreeMap::new());
    Some(collected.map(|mut receipt| receipt.stage_records.remove(0)))
}

/// Execute whole-milestone collection over a frozen roster (`GATE-VERIFY-01`, BD-068.01).
///
/// Emits an unsigned canonical `CollectionReceipt` (`signature_hex == ""`) so `fquarry-verify`
/// never touches signing key material (AC 10). Order of supplied `receipts` has zero effect on
/// the emitted verdict or canonical receipt bytes.
///
/// A failure names each stage whose receipt has to be reproduced by its `registered_stage` digest, and a row that has
/// no registered stage by its row key.
pub fn collect_milestone(
    trust: &CollectionTrust,
    roster: &FrozenMilestoneRoster,
    build_cut_digest: &WireDigest,
    receipts: &[StageReceiptInput],
    bootstrap_logs: &BTreeMap<String, String>,
) -> Result<CollectionReceipt, Box<CollectionFailure>> {
    let fail = CollectionFailure::held;

    // Canonicalize receipt inspection order so even error reports are 100% permutation-invariant!
    let mut sorted_receipts: Vec<&StageReceiptInput> = receipts.iter().collect();
    sorted_receipts.sort_by(|a, b| {
        a.registered_stage
            .cmp(&b.registered_stage)
            .then_with(|| a.receipt_id.cmp(&b.receipt_id))
    });

    // 1. Check collector's own output stage is NEVER present in input receipts (§41.2).
    if let Some(r) = sorted_receipts.iter().find(|r| {
        roster.collector_output_stage.as_ref() == Some(&r.registered_stage)
            || roster.collector_stages.contains(&r.registered_stage)
    }) {
        let reason = "collector's own GATE-VERIFY-01 output stage is forbidden in its input roster";
        return Err(fail(
            vec![(r.registered_stage.as_str().to_owned(), reason.to_owned())],
            Vec::new(),
        ));
    }

    // 2. Check duplicate receipt_id across the supplied receipts (one receipt cannot fill two
    //    stage slots!). The slot it was put in by mistake has no receipt: name that stage too.
    let mut stage_of_receipt: BTreeMap<&str, &WireDigest> = BTreeMap::new();
    for r in &sorted_receipts {
        let Some(earlier) = stage_of_receipt.insert(&r.receipt_id, &r.registered_stage) else {
            continue;
        };
        let mut reason = format!(
            "duplicate receipt_id `{}` reused across slots ({earlier} and {})",
            r.receipt_id, r.registered_stage
        );
        let mut held = vec![(r.registered_stage.as_str().to_owned(), String::new())];
        for (slot, stage) in roster
            .input_slots
            .iter()
            .filter(|slot| slot.treatment == StageTreatment::Exit)
            .flat_map(|slot| slot.stages.iter().map(move |stage| (slot, stage)))
            .filter(|(_, stage)| {
                receipts
                    .iter()
                    .all(|r| r.registered_stage != stage.registered_stage)
            })
        {
            let (named, omission) = omitted(slot, stage);
            reason.push_str(&format!("; {omission}"));
            held.push((named, omission));
        }
        held[0].1 = reason;
        return Err(fail(held, Vec::new()));
    }

    // 3. Index receipts by registered stage, rejecting unknown ones.
    let mut receipts_by_stage: ReceiptsByStage<'_> = roster
        .input_slots
        .iter()
        .flat_map(|slot| slot.stages.iter().chain(slot.fallback.narrow_stage()))
        .map(|stage| (&stage.registered_stage, Vec::new()))
        .collect();
    for r in sorted_receipts {
        let Some(supplied) = receipts_by_stage.get_mut(&r.registered_stage) else {
            let reason = format!(
                "receipt `{}` targets unregistered stage `{}` for milestone {}",
                r.receipt_id, r.registered_stage, roster.milestone
            );
            return Err(fail(
                vec![(r.registered_stage.as_str().to_owned(), reason)],
                Vec::new(),
            ));
        };
        supplied.push(r);
    }

    // 4. Verify preregistered bootstrap & standalone clock smoke logs (no gate/milestone credit).
    let bootstrap_checks = check_bootstrap_logs(&trust.registered_bootstrap_logs, bootstrap_logs)?;

    // 5. Evaluate every slot in canonical frozen roster order.
    let mut stage_records = Vec::with_capacity(roster.input_slots.len());
    let mut valid_unaffected = Vec::new();
    let mut failures: Vec<(String, String)> = Vec::new();
    for slot in &roster.input_slots {
        let judged = judge_slot(trust, slot, build_cut_digest, &receipts_by_stage);
        valid_unaffected.extend(judged.valid);
        match judged.outcome {
            Ok(outcome) => stage_records.push(CollectedStageRecord {
                stage_key: slot.stage_key.clone(),
                gate: slot.gate.clone(),
                treatment: slot.treatment,
                build_cut_digest: build_cut_digest.clone(),
                outcome,
            }),
            Err(held) => failures.extend(held),
        }
    }
    if !failures.is_empty() {
        return Err(fail(failures, valid_unaffected));
    }

    Ok(CollectionReceipt {
        schema: COLLECTION_RECEIPT_SCHEMA_V1.into(),
        milestone: roster.milestone,
        verifier_principal: trust.verifier_principal.clone(),
        build_cut_digest: build_cut_digest.clone(),
        roster_digest: roster.roster_digest.clone(),
        collector_output_stage: roster.collector_output_stage.clone(),
        stage_records,
        bootstrap_checks,
        signature_hex: String::new(),
    })
}

/// The supplied receipts of each stage in the roster; empty for a stage without one.
type ReceiptsByStage<'a> = BTreeMap<&'a WireDigest, Vec<&'a StageReceiptInput>>;

/// What one row comes to: its outcome, or each stage that holds it with the reason.
struct JudgedSlot {
    /// The stages of the row whose receipts stand, also when another stage of it holds the row.
    valid: Vec<WireDigest>,
    outcome: Result<CollectedStageOutcome, Vec<(String, String)>>,
}

/// The stage that has no receipt, and the sentence that says so.
fn omitted(slot: &MilestoneStageSlot, stage: &RegisteredStage) -> (String, String) {
    (
        stage.registered_stage.as_str().to_owned(),
        format!(
            "omitted required exit stage {} of {} ({})",
            slot.gate, stage.bead, stage.registered_stage
        ),
    )
}

fn judge_slot(
    trust: &CollectionTrust,
    slot: &MilestoneStageSlot,
    cut: &WireDigest,
    receipts: &ReceiptsByStage<'_>,
) -> JudgedSlot {
    let mut held = Vec::new();
    let mut absent = Vec::new();
    let mut checked: Vec<(&RegisteredStage, &StageReceiptInput)> = Vec::new();
    for stage in &slot.stages {
        let problem = match receipts[&stage.registered_stage].as_slice() {
            [] => {
                absent.push(omitted(slot, stage));
                continue;
            }
            [r] => match verify_single_receipt(trust, slot, stage, cut, r) {
                Ok(()) => {
                    checked.push((stage, *r));
                    continue;
                }
                Err(problem) => problem,
            },
            several => format!(
                "stage {} of {} expected 1 receipt, got {}",
                slot.gate,
                stage.bead,
                several.len()
            ),
        };
        held.push((stage.registered_stage.as_str().to_owned(), problem));
    }
    absent.extend(slot.unregistered.iter().map(|gap| {
        (
            slot.stage_key.as_str().to_owned(),
            format!("{} has no complete stage: {gap}", slot.gate),
        )
    }));

    if slot.treatment != StageTreatment::Exit {
        // A receipt that does not hold is refused; an absent one never delays the collection (§41.2).
        let valid = checked
            .iter()
            .map(|(stage, _)| stage.registered_stage.clone())
            .collect();
        let outcome = if held.is_empty() {
            Ok(optional_outcome(slot, &checked, &absent))
        } else {
            Err(held)
        };
        return JudgedSlot { valid, outcome };
    }

    let mut valid = Vec::new();
    let mut receipt_ids = Vec::new();
    let mut admitted_scopes = Vec::new();
    let mut narrowed: Option<(&StageReceiptInput, &StageReceiptInput)> = None;
    for (stage, r) in checked {
        let problem = match r.status {
            InputReceiptStatus::Pass => {
                receipt_ids.push(r.receipt_id.clone());
                admitted_scopes.push(stage.scope.clone());
                valid.push(stage.registered_stage.clone());
                continue;
            }
            InputReceiptStatus::Pending => format!(
                "exit stage {} of {} is Pending (neither failure nor pass; holds exit)",
                slot.gate, stage.bead
            ),
            InputReceiptStatus::Ineligible => format!(
                "exit stage {} receipt `{}` is Ineligible",
                slot.gate, r.receipt_id
            ),
            InputReceiptStatus::Fail if narrowed.is_some() => format!(
                "exit stage {} of {} failed too; a row narrows one failed stage",
                slot.gate, stage.bead
            ),
            InputReceiptStatus::Fail => {
                match evaluate_narrow_fallback(trust, slot, cut, r, receipts) {
                    Ok((narrow_stage, proof)) => {
                        admitted_scopes.push(narrow_stage.scope.clone());
                        valid.push(narrow_stage.registered_stage.clone());
                        narrowed = Some((r, proof));
                        continue;
                    }
                    Err(problem) => problem,
                }
            }
        };
        held.push((stage.registered_stage.as_str().to_owned(), problem));
    }
    held.append(&mut absent);
    // A narrowed close needs the failed verdict that it narrows, on record in this collection.
    if let Some(stage) = slot.fallback.narrow_stage()
        && held.is_empty()
        && narrowed.is_none()
        && let Some(r) = receipts[&stage.registered_stage].first()
    {
        held.push((
            stage.registered_stage.as_str().to_owned(),
            format!(
                "receipt `{}` narrows {}, of which no stage failed",
                r.receipt_id, slot.gate
            ),
        ));
    }

    let outcome = if !held.is_empty() {
        Err(held)
    } else if let Some((failed, proof)) = narrowed {
        Ok(CollectedStageOutcome::PassedNarrowed {
            failed_verdict_receipt_id: failed.receipt_id.clone(),
            narrow_receipt_id: proof.receipt_id.clone(),
            receipt_ids,
            admitted_scopes,
        })
    } else {
        Ok(CollectedStageOutcome::Passed {
            receipt_ids,
            admitted_scopes,
        })
    };
    JudgedSlot { valid, outcome }
}

/// The disposition of a capability or monitor row (§45.1): it withholds or reports, and never holds the exit.
fn optional_outcome(
    slot: &MilestoneStageSlot,
    checked: &[(&RegisteredStage, &StageReceiptInput)],
    absent: &[(String, String)],
) -> CollectedStageOutcome {
    let short = checked
        .iter()
        .find(|(_, r)| r.status != InputReceiptStatus::Pass);
    let Some((_, telling)) = short.or(checked.first()) else {
        return CollectedStageOutcome::NotYetEvaluatedAtCut;
    };
    let receipt_id = Some(telling.receipt_id.clone());
    if slot.treatment == StageTreatment::Monitor {
        return CollectedStageOutcome::MonitorReported {
            receipt_id,
            status: format!("{:?}", telling.status),
        };
    }
    let reason = match (short, absent.first()) {
        (Some(_), _) => format!("{:?}", telling.status),
        (None, Some((_, missing))) => missing.clone(),
        (None, None) => {
            return CollectedStageOutcome::Passed {
                receipt_ids: checked.iter().map(|(_, r)| r.receipt_id.clone()).collect(),
                admitted_scopes: checked.iter().map(|(s, _)| s.scope.clone()).collect(),
            };
        }
    };
    CollectedStageOutcome::WithheldCapability {
        receipt_id,
        reason: format!("capability {} withheld ({reason})", slot.gate),
    }
}

fn verify_single_receipt(
    trust: &CollectionTrust,
    slot: &MilestoneStageSlot,
    stage: &RegisteredStage,
    expected_cut: &WireDigest,
    r: &StageReceiptInput,
) -> Result<(), String> {
    // 1. Principal separation: verifier != producer AND verifier matches trust root.
    if r.producer == r.verifier || r.verifier != trust.verifier_principal {
        return Err(format!(
            "substituted principal on receipt `{}`: producer=`{}`, verifier=`{}` (expected `{}`)",
            r.receipt_id, r.producer, r.verifier, trust.verifier_principal
        ));
    }
    // 2. Cryptographic signature check (Ed25519 verify_strict).
    let sig_bytes = decode_fixed_hex::<64>(&r.signature_hex)
        .map_err(|e| format!("malformed signature on receipt `{}`: {e}", r.receipt_id))?;
    let sig = Signature::from_bytes(&sig_bytes);
    let pre = r.signing_preimage()?;
    trust
        .verifier_verifying_key
        .verify_strict(&pre, &sig)
        .map_err(|_| format!("invalid Ed25519 signature on receipt `{}`", r.receipt_id))?;

    // 3. Schema, gate, and scope binding; the stage digest already chose `stage`.
    if r.schema != STAGE_RECEIPT_SCHEMA_V1 || r.gate != slot.gate || r.scope != stage.scope {
        return Err(format!(
            "receipt `{}` schema/gate/scope mismatch: got ({}, {}, {}), expected ({STAGE_RECEIPT_SCHEMA_V1}, {}, {})",
            r.receipt_id, r.schema, r.gate, r.scope, slot.gate, stage.scope
        ));
    }

    // 4. Exact release build-cut match (`CleanBuildManifest` digest).
    if &r.build_cut_digest != expected_cut {
        return Err(format!(
            "wrong-cut receipt `{}` for {}: got cut {}, expected frozen cut {expected_cut}",
            r.receipt_id, slot.gate, r.build_cut_digest
        ));
    }

    // 5. Registered runner check (rch worker or dsr host that the stage's registration allows).
    if !stage.runner_hosts.contains(&r.runner_host) {
        return Err(format!(
            "unregistered runner `{}` ({:?}) on receipt `{}`",
            r.runner_host, r.runner_kind, r.receipt_id
        ));
    }

    // 6. Independence claims (ADR-VERIFY-06), as `verify_bundle` admits them: another principal than the verifier
    //    holds the evidence, which is Custody only, and the pinned inputs were recomputed. The digest of the inputs
    //    belongs to the bundle, so the verifier compared it; what else the registration asks for must be claimed too.
    let claims = |kind: fn(&ReceiptIndependenceClaim) -> bool| r.independence.iter().any(kind);
    let custody = r.independence.iter().any(|claim| {
        matches!(claim, ReceiptIndependenceClaim::Custody { principal, storage }
            if principal != &trust.verifier_principal
                && !principal.trim().is_empty()
                && !storage.trim().is_empty())
    });
    let missing = [
        (!custody, "Custody by another principal"),
        (
            !claims(|c| matches!(c, ReceiptIndependenceClaim::Recomputation { .. })),
            "Recomputation",
        ),
        (
            stage.require_implementation
                && !claims(|c| matches!(c, ReceiptIndependenceClaim::Implementation { .. })),
            "Implementation",
        ),
        (
            stage.require_empirical_measurement
                && !claims(|c| matches!(c, ReceiptIndependenceClaim::EmpiricalMeasurement { .. })),
            "EmpiricalMeasurement",
        ),
    ];
    if let Some((_, kind)) = missing.iter().find(|(lacks, _)| *lacks) {
        return Err(format!(
            "receipt `{}` lacks the independence claim {kind} (ADR-VERIFY-06)",
            r.receipt_id
        ));
    }

    // 7. Step log exact order check (omitted, reordered, duplicate step -> Fail exit 8).
    let mut seen_steps = BTreeSet::new();
    for s in &r.step_log_order {
        if !seen_steps.insert(s.as_str()) {
            return Err(format!(
                "duplicate step `{s}` in receipt `{}` for {}",
                r.receipt_id, slot.gate
            ));
        }
    }
    if r.step_log_order != stage.expected_step_order {
        return Err(format!(
            "step order/completeness mismatch in receipt `{}` for {}: expected {:?}, got {:?}",
            r.receipt_id, slot.gate, stage.expected_step_order, r.step_log_order
        ));
    }

    // 8. Output comparison according to the stage's registered comparison mode (only for passing receipts).
    if r.status == InputReceiptStatus::Pass {
        match &stage.output_mode {
            OutputComparisonMode::PortableExactDigest => {
                if r.output_digests != stage.expected_output_digests {
                    return Err(format!(
                        "portable-exact output digest mismatch on receipt `{}` for {}",
                        r.receipt_id, slot.gate
                    ));
                }
            }
            OutputComparisonMode::ToleranceMicroUnits {
                expected_micro_units,
                max_abs_delta_micro_units,
            } => {
                let Some(obs) = r.observed_micro_units else {
                    return Err(format!(
                        "receipt `{}` missing observed_micro_units for tolerance comparison",
                        r.receipt_id
                    ));
                };
                if obs.abs_diff(*expected_micro_units) > *max_abs_delta_micro_units {
                    return Err(format!(
                        "tolerance check failed on receipt `{}`: |{obs} - {expected_micro_units}| > {max_abs_delta_micro_units}",
                        r.receipt_id
                    ));
                }
            }
            OutputComparisonMode::SealedAttestation {
                required_sealer_key_id,
                expected_attestation_digest,
            } => {
                if r.sealer_key_id.as_deref() != Some(required_sealer_key_id.as_str())
                    || r.sealed_attestation_digest.as_ref() != Some(expected_attestation_digest)
                {
                    return Err(format!(
                        "sealed attestation mismatch on receipt `{}` for {}",
                        r.receipt_id, slot.gate
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The narrowed stage and its own independent `Pass`, for a failed receipt of an exit row that may narrow (§45.1).
fn evaluate_narrow_fallback<'a>(
    trust: &CollectionTrust,
    slot: &'a MilestoneStageSlot,
    cut: &WireDigest,
    failed: &StageReceiptInput,
    receipts: &ReceiptsByStage<'a>,
) -> Result<(&'a RegisteredStage, &'a StageReceiptInput), String> {
    if is_never_on_a_fallback_gate(&slot.gate) {
        return Err(format!(
            "stage {} is on the §45.1 never-on-a-fallback list; fallback refused",
            slot.gate
        ));
    }
    let Some(claim) = &failed.narrow_fallback else {
        return Err(format!(
            "exit stage {} failed without an independent narrowed fallback receipt",
            slot.gate
        ));
    };
    let stage: &'a RegisteredStage = match &slot.fallback {
        FallbackRule::Narrow { stage } => stage,
        FallbackRule::Mixed {
            admitted_failure,
            stage,
        } if admitted_failure == &claim.failure_tag => stage,
        FallbackRule::Mixed { .. } => {
            return Err(format!(
                "mixed stage {} does not narrow the failure `{}`; date moves (fallback refused)",
                slot.gate, claim.failure_tag
            ));
        }
        FallbackRule::DateMoves | FallbackRule::WithholdCapability | FallbackRule::MonitorOnly => {
            return Err(format!(
                "stage {} registers no narrowed stage in the trust root; date moves (fallback refused)",
                slot.gate
            ));
        }
    };
    match receipts[&stage.registered_stage].as_slice() {
        [r] if r.receipt_id == claim.independent_narrow_receipt_id
            && r.status == InputReceiptStatus::Pass
            && r.narrow_fallback.is_none() =>
        {
            verify_single_receipt(trust, slot, stage, cut, r)?;
            Ok((stage, *r))
        }
        _ => Err(format!(
            "narrowed fallback of {} needs the receipt `{}` among the inputs, as the one `Pass` of its narrowed stage {}",
            slot.gate, claim.independent_narrow_receipt_id, stage.registered_stage
        )),
    }
}

/// The rows that `milestone` claims in the frozen tree's design registry (§45.3), each with the stages that the
/// verifier's trust root registers for it.
///
/// A row names its registrations by path (`…/stage.json`). Such a file only says which gate and scope to look up: the
/// stage itself comes from the trust root. What the trust root lacks is named in `unregistered`, and holds an exit.
///
/// No row registers a narrowed stage yet, so every exit row gets `date moves` here, also one whose fallback text
/// allows `narrow:`.
pub fn milestone_slots(
    milestone: MilestoneId,
    tree: &Path,
    root: &TrustRoot,
) -> Result<Vec<MilestoneStageSlot>, String> {
    let designs = read_file(tree, "registries/stage_designs.toml")?;
    let designs = String::from_utf8(designs).map_err(|e| format!("stage_designs.toml: {e}"))?;
    parse_stage_designs_toml(&designs)?
        .iter()
        .filter(|row| milestone.claims_row(&row.milestone))
        .map(|row| slot_of_row(row, tree, root))
        .collect()
}

fn read_file(tree: &Path, name: &str) -> Result<Vec<u8>, String> {
    std::fs::read(tree.join(name)).map_err(|e| format!("cannot read {name}: {e}"))
}

fn slot_of_row(
    row: &StageDesignEntry,
    tree: &Path,
    root: &TrustRoot,
) -> Result<MilestoneStageSlot, String> {
    /// The part of a `stage.json` that says which registration it stands for.
    #[derive(Deserialize)]
    struct StageFile {
        registration: Named,
    }
    #[derive(Deserialize)]
    struct Named {
        gate: String,
        scope: String,
        expected_roster: NamedRoster,
    }
    #[derive(Deserialize)]
    struct NamedRoster {
        roster_id: String,
    }

    let rosters = match &row.design {
        StageDesignKind::Deterministic {
            expected_roster, ..
        }
        | StageDesignKind::ProducerRegistered {
            expected_roster, ..
        } => expected_roster.as_str(),
        StageDesignKind::Statistical { .. } | StageDesignKind::ProducerSlot { .. } => "",
    };
    let beads: Vec<&str> = row.bead.split(", ").collect();
    let mut stages = Vec::new();
    let mut unregistered = Vec::new();
    let mut named_beads = BTreeSet::new();
    for path in rosters
        .split(", ")
        .filter(|path| path.ends_with("/stage.json"))
    {
        let (file, _): (StageFile, _) = from_strict_json(&read_file(tree, path)?, VERIFY_BUDGET)
            .map_err(|e| format!("{path}: {}", e.message))?;
        let named = file.registration;
        // The roster id of a shared row's stage starts with the bead that produces it, as in `bd-020.verify-bundle.v2`.
        let roster_id = named.expected_roster.roster_id.to_uppercase();
        let owner = match beads.as_slice() {
            [bead] => Some(bead),
            several => several
                .iter()
                .find(|bead| roster_id.starts_with(&format!("{bead}."))),
        };
        let Some(&bead) = owner else {
            return Err(format!(
                "{path}: roster `{roster_id}` belongs to none of {}",
                row.bead
            ));
        };
        named_beads.insert(bead);
        let registered: Vec<&StageRegistration> = root
            .stages
            .iter()
            .filter(|stage| stage.gate.as_str() == named.gate && stage.scope == named.scope)
            .collect();
        match registered.as_slice() {
            [stage] if named.gate == row.gate && stage.comparison_rule == ComparisonRule::ExactDigest => {
                stages.push(RegisteredStage {
                    registered_stage: stage.registered_stage.clone(),
                    bead: bead.to_owned(),
                    scope: stage.scope.clone(),
                    runner_hosts: stage.allowed_runner_hosts.clone(),
                    require_implementation: stage.require_implementation,
                    require_empirical_measurement: stage.require_empirical_measurement,
                    expected_step_order: stage
                        .expected_steps
                        .iter()
                        .map(|step| step.step.clone())
                        .collect(),
                    expected_output_digests: stage
                        .expected_outputs
                        .iter()
                        .map(|output| (output.name.clone(), output.digest.clone()))
                        .collect(),
                    output_mode: OutputComparisonMode::PortableExactDigest,
                });
            }
            found => unregistered.push(format!(
                "the trust root holds {} stages for {} `{}` ({path}), not one of {} with exact digests",
                found.len(),
                named.gate,
                named.scope,
                row.gate
            )),
        }
    }
    unregistered.extend(
        beads
            .iter()
            .filter(|bead| !named_beads.contains(*bead))
            .map(|bead| format!("{bead} names no stage.json")),
    );
    let (treatment, fallback) = match row.treatment.as_str() {
        "exit" => (StageTreatment::Exit, FallbackRule::DateMoves),
        "capability" => (StageTreatment::Capability, FallbackRule::WithholdCapability),
        "monitor" => (StageTreatment::Monitor, FallbackRule::MonitorOnly),
        other => return Err(format!("{}: unknown treatment `{other}`", row.gate)),
    };
    Ok(MilestoneStageSlot {
        stage_key: row.stage_key.clone(),
        gate: row.gate.clone(),
        milestone_spec: row.milestone.clone(),
        treatment,
        fallback,
        stages,
        unregistered,
        // BD-013 qualifies the verifier on a toy gate; the other GATE-VERIFY-01 row of a milestone is its collection.
        is_collector_output: row.gate == "GATE-VERIFY-01" && row.bead != "BD-013",
    })
}

/// What a person states about a milestone (§6.6). Every field says something: where there is nothing to report it says
/// that, for example "none issued".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityStatement {
    pub milestone: MilestoneId,
    /// The domain job that a person can complete from the shipped surface.
    pub person_can: String,
    /// The same for a fresh agent.
    pub agent_can: String,
    pub decision_coverage: String,
    pub unresolved_inputs: String,
    pub runtime_and_inference_cost: String,
    pub guarantee_earned: String,
    /// The FA-n and FP-n receipts that were issued.
    pub acceptance_receipts: String,
    /// How this compares with the milestone's TARGET in §45.2.
    pub against_target: String,
}

/// Delivered-capability report of a milestone bundle (§6.6, BD-025). It is evidence, not a gate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveredCapabilityReport {
    pub statement: CapabilityStatement,
    /// The optional rows that passed, by gate with their scopes. Both lists come from the collection receipt, so the
    /// statement cannot admit a capability.
    pub admitted_capabilities: Vec<String>,
    pub withheld_or_pending_capabilities: Vec<String>,
}

impl DeliveredCapabilityReport {
    pub fn new(
        statement: CapabilityStatement,
        collection: &CollectionReceipt,
    ) -> Result<Self, AssemblyFailure> {
        if statement.milestone != collection.milestone {
            return Err(AssemblyFailure::new(
                format!(
                    "delivered capability report milestone {} does not match collection milestone {}",
                    statement.milestone, collection.milestone
                ),
                Vec::new(),
            ));
        }
        let blank = [
            ("person_can", &statement.person_can),
            ("agent_can", &statement.agent_can),
            ("decision_coverage", &statement.decision_coverage),
            ("unresolved_inputs", &statement.unresolved_inputs),
            (
                "runtime_and_inference_cost",
                &statement.runtime_and_inference_cost,
            ),
            ("guarantee_earned", &statement.guarantee_earned),
            ("acceptance_receipts", &statement.acceptance_receipts),
            ("against_target", &statement.against_target),
        ]
        .into_iter()
        .find(|(_, text)| text.trim().is_empty());
        if let Some((topic, _)) = blank {
            return Err(AssemblyFailure::new(
                format!("the delivered capability statement says nothing on `{topic}` (§6.6)"),
                Vec::new(),
            ));
        }
        let (mut admitted, mut withheld) = (Vec::new(), Vec::new());
        for record in &collection.stage_records {
            if record.treatment == StageTreatment::Exit {
                continue;
            }
            let gate = &record.gate;
            match &record.outcome {
                CollectedStageOutcome::Passed {
                    admitted_scopes, ..
                } => admitted.push(format!("{gate}: {}", admitted_scopes.join(", "))),
                CollectedStageOutcome::WithheldCapability { reason, .. } => {
                    withheld.push(format!("{gate}: {reason}"));
                }
                CollectedStageOutcome::MonitorReported { status, .. } => {
                    withheld.push(format!("{gate}: monitor, {status}"));
                }
                CollectedStageOutcome::NotYetEvaluatedAtCut => {
                    withheld.push(format!("{gate}: not yet evaluated at this cut"));
                }
                CollectedStageOutcome::PassedNarrowed {
                    admitted_scopes, ..
                } => withheld.push(format!(
                    "{gate}: narrowed to {}",
                    admitted_scopes.join(", ")
                )),
            }
        }
        Ok(Self {
            statement,
            admitted_capabilities: admitted,
            withheld_or_pending_capabilities: withheld,
        })
    }
}

/// Final assembled milestone receipt emitted by `fquarry-verify assemble` (BD-025 / BD-068.01), unsigned.
/// `xtask sign-collection-receipt` signs it. Issues NO stage verdict of its own (§46.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MilestoneReceipt {
    pub schema: String,
    pub milestone: MilestoneId,
    pub build_cut_digest: WireDigest,
    pub scope_allowlist_digest: WireDigest,
    pub collection_receipt_digest: WireDigest,
    pub required_exit_stages: Vec<WireDigest>,
    pub narrowed_stages: Vec<String>,
    pub delivered_capabilities: DeliveredCapabilityReport,
    pub issues_stage_verdicts: bool,
    pub signature_hex: String,
}

impl MilestoneReceipt {
    pub fn canonical_jcs_bytes(&self) -> Result<Vec<u8>, String> {
        to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.message)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssemblyFailure {
    pub exit_code: u8,
    pub refusal_code: String,
    pub reason: String,
    pub missing_exit_stages: Vec<WireDigest>,
}

impl AssemblyFailure {
    fn new(reason: String, missing_exit_stages: Vec<WireDigest>) -> Self {
        Self {
            exit_code: 8,
            refusal_code: "FQUARRY-REF-233".into(),
            reason,
            missing_exit_stages,
        }
    }
}

/// `required_exit_stages` of a frozen tree's `registries/scope.toml`, which has to be the scope of `milestone`. Read
/// without a TOML crate, so any other layout than the registry's own, one quoted digest per line, is refused.
pub fn required_exit_stages(
    milestone: MilestoneId,
    scope_toml: &str,
) -> Result<Vec<WireDigest>, String> {
    let own_line = format!("milestone = \"{milestone}\"");
    if !scope_toml.lines().any(|line| line == own_line) {
        return Err(format!("not the scope of {milestone}"));
    }
    let (list, _) = scope_toml
        .split_once("\nrequired_exit_stages = [\n")
        .and_then(|(_, rest)| rest.split_once("\n]"))
        .ok_or("no list required_exit_stages")?;
    list.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            let digest = entry
                .strip_prefix('"')
                .and_then(|entry| entry.strip_suffix("\","))
                .ok_or_else(|| format!("`{entry}` is no quoted stage key"))?;
            WireDigest::parse_hex(digest).map_err(|e| format!("`{entry}`: {}", e.message))
        })
        .collect()
}

/// What a collection receipt holds that passed [`check_collection`]. It fills the collector's own row (§41.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckedCollection {
    pub collection_receipt_digest: WireDigest,
    /// Sorted. The receipt accepts each of them once, and no other exit.
    pub required_exit_stages: Vec<WireDigest>,
    pub narrowed_stages: Vec<String>,
}

/// Check a collection receipt before anything is assembled from it (BD-025 / BD-068.01, §45.1 & §46.3): the verifier's
/// signature, BD-067's frozen cut and exact 1-to-1 coverage of `MilestoneScope.required_exit_stages`.
pub fn check_collection(
    collection: &CollectionReceipt,
    scope_gate_receipt_cut: &WireDigest,
    required_exit_stages: &[WireDigest],
    verifier_verifying_key: &VerifyingKey,
) -> Result<CheckedCollection, AssemblyFailure> {
    let fail = AssemblyFailure::new;

    if required_exit_stages.is_empty() {
        return Err(fail(
            "MilestoneScope.required_exit_stages cannot be empty".into(),
            Vec::new(),
        ));
    }
    if collection.schema != COLLECTION_RECEIPT_SCHEMA_V1 {
        return Err(fail(
            format!(
                "unsupported collection receipt schema `{}`; expected `{COLLECTION_RECEIPT_SCHEMA_V1}`",
                collection.schema
            ),
            Vec::new(),
        ));
    }

    // Reject duplicate required_exit_stages entries in MilestoneScope.
    let mut required_set: BTreeSet<WireDigest> = BTreeSet::new();
    for stage in required_exit_stages {
        if !required_set.insert(stage.clone()) {
            return Err(fail(
                format!("duplicate stage `{stage}` in MilestoneScope.required_exit_stages"),
                vec![stage.clone()],
            ));
        }
    }

    // 1. Independently verify the collection receipt signature (BD-025 checks BD-068's receipt!).
    collection
        .verify_signature(verifier_verifying_key)
        .map_err(|e| fail(e, Vec::new()))?;

    // 2. Verify collection ran on BD-067's exact frozen release cut.
    if &collection.build_cut_digest != scope_gate_receipt_cut {
        return Err(fail(
            format!(
                "collection receipt cut {} differs from BD-067 frozen scope cut {scope_gate_receipt_cut}",
                collection.build_cut_digest
            ),
            Vec::new(),
        ));
    }

    // 3. Build the exact accepted exit-stage set (collection exits + collector's own output stage).
    let mut covered: BTreeSet<WireDigest> = BTreeSet::new();
    let mut narrowed_stages = Vec::new();
    for rec in &collection.stage_records {
        if rec.treatment != StageTreatment::Exit {
            continue;
        }
        if &rec.build_cut_digest != scope_gate_receipt_cut {
            return Err(fail(
                format!(
                    "stage {} build cut mismatch in collection receipt",
                    rec.gate
                ),
                vec![rec.stage_key.clone()],
            ));
        }
        match &rec.outcome {
            CollectedStageOutcome::Passed { .. } => {}
            CollectedStageOutcome::PassedNarrowed {
                admitted_scopes, ..
            } => narrowed_stages.push(format!("{}:{}", rec.gate, admitted_scopes.join(", "))),
            other => {
                return Err(fail(
                    format!(
                        "exit stage {} has non-passing outcome {:?}",
                        rec.gate, other
                    ),
                    vec![rec.stage_key.clone()],
                ));
            }
        }
        if !covered.insert(rec.stage_key.clone()) {
            return Err(fail(
                format!("duplicate exit stage {} in collection receipt", rec.gate),
                vec![rec.stage_key.clone()],
            ));
        }
    }
    if let Some(ref own) = collection.collector_output_stage
        && !covered.insert(own.clone())
    {
        return Err(fail(
            "collector output stage duplicates an exit stage already in collection stage_records"
                .into(),
            vec![own.clone()],
        ));
    }

    let missing: Vec<WireDigest> = required_set.difference(&covered).cloned().collect();
    if !missing.is_empty() {
        return Err(fail(
            format!(
                "milestone bundle missing {} required exit stage(s) from MilestoneScope.required_exit_stages",
                missing.len()
            ),
            missing,
        ));
    }
    let extra: Vec<WireDigest> = covered.difference(&required_set).cloned().collect();
    if !extra.is_empty() {
        return Err(fail(
            format!(
                "collection receipt contains {} unexpected exit stage(s) outside MilestoneScope.required_exit_stages",
                extra.len()
            ),
            extra,
        ));
    }

    let coll_bytes = collection
        .canonical_jcs_bytes()
        .map_err(|e| fail(e, Vec::new()))?;
    narrowed_stages.sort();

    Ok(CheckedCollection {
        collection_receipt_digest: blake3_wire_digest(&coll_bytes),
        required_exit_stages: required_set.into_iter().collect(),
        narrowed_stages,
    })
}

/// Assemble the milestone receipt from a collection receipt that passes [`check_collection`]. Issues NO stage verdicts.
pub fn assemble_milestone_bundle(
    collection: &CollectionReceipt,
    scope_gate_receipt_cut: &WireDigest,
    scope_allowlist_digest: &WireDigest,
    required_exit_stages: &[WireDigest],
    statement: CapabilityStatement,
    verifier_verifying_key: &VerifyingKey,
) -> Result<MilestoneReceipt, AssemblyFailure> {
    let checked = check_collection(
        collection,
        scope_gate_receipt_cut,
        required_exit_stages,
        verifier_verifying_key,
    )?;
    Ok(MilestoneReceipt {
        schema: MILESTONE_RECEIPT_SCHEMA_V1.into(),
        milestone: collection.milestone,
        build_cut_digest: collection.build_cut_digest.clone(),
        scope_allowlist_digest: scope_allowlist_digest.clone(),
        collection_receipt_digest: checked.collection_receipt_digest,
        required_exit_stages: checked.required_exit_stages,
        narrowed_stages: checked.narrowed_stages,
        delivered_capabilities: DeliveredCapabilityReport::new(statement, collection)?,
        issues_stage_verdicts: false,
        signature_hex: String::new(),
    })
}

// ---------------------------------------------------------------------------
// The frozen cut, and the stand-in receipt of BD-067's control D1. The scope check, its controls and its evidence are
// in `xtask::scope` and `xtask::controls`.
// ---------------------------------------------------------------------------

/// The frozen release cut that a collection and an assembly run on. Every digest is computed from the tree and the
/// manifest, so it names no commit: an export of the tree does not hold one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutFreezeRecord {
    pub milestone: MilestoneId,
    pub source_tree: WireDigest,
    pub clean_build_manifest_digest: WireDigest,
    pub scope_toml_digest: WireDigest,
    pub stage_registry_digest: WireDigest,
}

impl CutFreezeRecord {
    /// Refuses a tree that `manifest` does not describe.
    pub fn of_tree(
        milestone: MilestoneId,
        tree: &Path,
        manifest: &CleanBuildManifest,
    ) -> Result<Self, String> {
        Ok(Self {
            milestone,
            source_tree: manifest.verify_directory_tree(tree)?,
            clean_build_manifest_digest: manifest.digest().map_err(|e| e.message)?,
            scope_toml_digest: blake3_wire_digest(&read_file(tree, "registries/scope.toml")?),
            stage_registry_digest: blake3_wire_digest(&read_file(
                tree,
                "registries/stage_designs.toml",
            )?),
        })
    }

    pub fn cut_digest(&self) -> Result<WireDigest, String> {
        let bytes = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.message)?;
        Ok(blake3_wire_digest(&bytes))
    }
}

/// Construct an unsigned test-key stand-in receipt template for BD-067's D1 negative control
/// (tests sign it out-of-band with a non-trust-root key; MUST be rejected by any real verifier trust root).
pub fn make_unsigned_test_standin_receipt(
    registered_stage: &WireDigest,
    gate: &str,
    scope: &str,
    build_cut_digest: &WireDigest,
) -> StageReceiptInput {
    StageReceiptInput {
        schema: STAGE_RECEIPT_SCHEMA_V1.to_owned(),
        receipt_id: format!("standin-d1-{gate}"),
        registered_stage: registered_stage.clone(),
        gate: gate.to_owned(),
        scope: scope.to_owned(),
        producer: "bd067-d1-test-producer".into(),
        verifier: "bd067-d1-untrusted-test-key".into(),
        build_cut_digest: build_cut_digest.clone(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: "ts1".into(),
        status: InputReceiptStatus::Pass,
        independence: vec![
            ReceiptIndependenceClaim::Custody {
                principal: "bd067-d1-test-producer".into(),
                storage: "local-test-tmp".into(),
            },
            ReceiptIndependenceClaim::Recomputation {
                pinned_inputs: build_cut_digest.clone(),
            },
        ],
        step_log_order: vec!["d1-standin-step".into()],
        output_digests: BTreeMap::new(),
        observed_micro_units: None,
        sealer_key_id: None,
        sealed_attestation_digest: None,
        narrow_fallback: None,
        signature_hex: String::new(),
    }
}

fn domain_prefixed(domain: &str, payload: &[u8]) -> Vec<u8> {
    let tag = domain.as_bytes();
    let mut out = Vec::with_capacity(8 + tag.len() + payload.len());
    out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    out
}
