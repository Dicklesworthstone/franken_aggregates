//! Whole-milestone collection mode, milestone-bundle assembly check, bootstrap smoke-log
//! verifier, and BD-067 cut-freeze/scope-driver helpers (`gates::collect`, WP-06 / BD-068.01,
//! plan §§36.4, 41.2, 45.1, 45.3, 46.3).
//!
//! Parameterized by `--milestone M0|M1|M2|M3|M4` so BD-068/BD-025 (M0) and
//! BD-064/BD-065/BD-044 (M1) execute on frozen release cuts without adding source.
//! Zero floating-point types appear in any serialized wire structure (JCS strictness).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{RunnerKind, VERIFY_BUDGET, decode_fixed_hex};
use crate::known_answers::blake3_wire_digest;

/// Canonical schema identifiers.
pub const COLLECTION_RECEIPT_SCHEMA_V1: &str = "fquarry.collection_receipt.v1";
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
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FallbackRule {
    DateMoves,
    Narrow {
        allowed_narrow_scope: String,
    },
    Mixed {
        safety_failure_tags: Vec<String>,
        allowed_narrow_scope: String,
    },
    WithholdCapability,
    MonitorOnly,
}

/// Registered output comparison rule (§41.2, §13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

/// Verifier trust-root definition of one stage slot in a milestone roster.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MilestoneStageSlot {
    pub registered_stage: WireDigest,
    pub gate: String,
    pub scope: String,
    pub milestone_spec: String,
    pub treatment: StageTreatment,
    pub fallback: FallbackRule,
    /// Empty for single-bead rows; non-empty (e.g. `["BD-010", "BD-011"]`) for §45.3 shared rows.
    #[serde(default)]
    pub sub_rosters: Vec<String>,
    /// True ONLY for the collector's own output stage (`GATE-VERIFY-01` collection), which
    /// §41.2 excludes from the collector's input roster and delegates to the bundle assembler.
    #[serde(default)]
    pub is_collector_output: bool,
    pub expected_step_order: Vec<String>,
    pub expected_output_digests: BTreeMap<String, WireDigest>,
    pub output_mode: OutputComparisonMode,
}

/// Frozen milestone stage-key roster produced from the trust root (§41.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrozenMilestoneRoster {
    pub milestone: MilestoneId,
    pub collector_output_stage: Option<WireDigest>,
    pub input_slots: Vec<MilestoneStageSlot>,
    pub roster_digest: WireDigest,
}

impl FrozenMilestoneRoster {
    /// Freeze the stage-key roster for `milestone` from verifier-owned `slots`.
    /// Rejects duplicate stage keys or more than one collector output stage.
    pub fn freeze(milestone: MilestoneId, slots: &[MilestoneStageSlot]) -> Result<Self, String> {
        let mut seen = BTreeSet::new();
        let mut input_slots = Vec::new();
        let mut collector_output_stage: Option<WireDigest> = None;

        for slot in slots {
            if !milestone.claims_row(&slot.milestone_spec) {
                continue;
            }
            if !seen.insert(slot.registered_stage.clone()) {
                return Err(format!(
                    "duplicate registered_stage `{}` in milestone {milestone} roster",
                    slot.registered_stage
                ));
            }
            if slot.is_collector_output {
                if collector_output_stage.is_some() {
                    return Err(format!(
                        "multiple collector_output_stage slots in milestone {milestone} roster"
                    ));
                }
                collector_output_stage = Some(slot.registered_stage.clone());
            } else {
                input_slots.push(slot.clone());
            }
        }
        // Canonical deterministic order by (registered_stage, gate).
        input_slots.sort_by(|a, b| a.registered_stage.cmp(&b.registered_stage));
        let bytes = to_jcs_bytes(
            &(&milestone, &collector_output_stage, &input_slots),
            VERIFY_BUDGET,
        )
        .map_err(|e| e.message)?;
        let roster_digest = blake3_wire_digest(&bytes);
        Ok(Self {
            milestone,
            collector_output_stage,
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
            .map(|s| s.registered_stage.clone())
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
    pub allowed_runner_hosts: BTreeSet<String>,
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

/// Narrowed fallback claim attached to a stage receipt when primary failed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NarrowFallbackClaim {
    pub failed_verdict_receipt_id: String,
    pub failure_tag: String,
    pub narrowed_scope: String,
    pub independent_narrow_receipt_id: String,
}

/// Signed stage receipt submitted to whole-milestone collection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageReceiptInput {
    pub receipt_id: String,
    pub registered_stage: WireDigest,
    #[serde(default)]
    pub sub_roster: Option<String>,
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
    pub fn signing_preimage(&self) -> Result<Vec<u8>, String> {
        #[derive(Serialize)]
        struct Body<'a> {
            receipt_id: &'a str,
            registered_stage: &'a WireDigest,
            sub_roster: Option<&'a str>,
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
                receipt_id: &self.receipt_id,
                registered_stage: &self.registered_stage,
                sub_roster: self.sub_roster.as_deref(),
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
pub struct BootstrapSmokeLogSpec {
    pub bead_id: String,
    pub expected_steps: Vec<String>,
    pub issues_stage_receipt: bool,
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
/// Missing, reordered, or duplicate steps fail with exit 8. Never grants gate/milestone credit.
pub fn verify_bootstrap_smoke_log(
    spec: &BootstrapSmokeLogSpec,
    jsonl_content: &str,
) -> Result<BootstrapCheckRecord, String> {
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
        observed_steps.push(rec.step);
    }
    if observed_steps != spec.expected_steps {
        return Err(format!(
            "bootstrap log {}: step mismatch (expected {:?}, observed {:?})",
            spec.bead_id, spec.expected_steps, observed_steps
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
    Passed {
        receipt_ids: Vec<String>,
        admitted_scope: String,
    },
    PassedNarrowed {
        failed_verdict_receipt_id: String,
        narrow_receipt_id: String,
        admitted_scope: String,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectedStageRecord {
    pub registered_stage: WireDigest,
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

/// Execute whole-milestone collection over a frozen roster (`GATE-VERIFY-01`, BD-068.01).
///
/// Emits an unsigned canonical `CollectionReceipt` (`signature_hex == ""`) so `fquarry-verify`
/// never touches signing key material (AC 10). Order of supplied `receipts` has zero effect on
/// the emitted verdict or canonical receipt bytes.
pub fn collect_milestone(
    trust: &CollectionTrust,
    roster: &FrozenMilestoneRoster,
    build_cut_digest: &WireDigest,
    receipts: &[StageReceiptInput],
    bootstrap_logs: &BTreeMap<String, String>,
) -> Result<CollectionReceipt, Box<CollectionFailure>> {
    let fail = |stage: &str, reason: String, repro: Vec<String>, ok: Vec<WireDigest>| {
        Box::new(CollectionFailure {
            exit_code: 8,
            refusal_code: "FQUARRY-REF-233".into(),
            first_failure_stage: stage.to_owned(),
            reason,
            stages_to_reproduce: repro,
            valid_unaffected_stages: ok,
        })
    };

    // Canonicalize receipt inspection order so even error reports are 100% permutation-invariant!
    let mut sorted_receipts: Vec<&StageReceiptInput> = receipts.iter().collect();
    sorted_receipts.sort_by(|a, b| {
        a.registered_stage
            .cmp(&b.registered_stage)
            .then_with(|| a.sub_roster.cmp(&b.sub_roster))
            .then_with(|| a.receipt_id.cmp(&b.receipt_id))
    });

    // 1. Check collector's own output stage is NEVER present in input receipts (§41.2).
    if let Some(ref own_stage) = roster.collector_output_stage {
        for &r in &sorted_receipts {
            if &r.registered_stage == own_stage {
                return Err(fail(
                    own_stage.as_str(),
                    "collector's own GATE-VERIFY-01 output stage is forbidden in its input roster"
                        .into(),
                    vec![own_stage.as_str().to_owned()],
                    Vec::new(),
                ));
            }
        }
    }

    let omission = |slot: &MilestoneStageSlot| {
        format!(
            "omitted required exit stage {} ({})",
            slot.gate, slot.registered_stage
        )
    };

    // 2. Check duplicate receipt_id across distinct stage slots / sub-rosters (one receipt cannot
    //    fill two stage slots!). The slot it was put in by mistake has no receipt: name that stage too.
    let mut receipt_id_owners: BTreeMap<&str, (&WireDigest, Option<&str>)> = BTreeMap::new();
    for &r in &sorted_receipts {
        let key = (&r.registered_stage, r.sub_roster.as_deref());
        if let Some(prev) = receipt_id_owners.insert(r.receipt_id.as_str(), key) {
            let mut reason = format!(
                "duplicate receipt_id `{}` reused across slots ({:?} and {:?})",
                r.receipt_id, prev, key
            );
            let mut repro = vec![r.registered_stage.as_str().to_owned()];
            for slot in roster.input_slots.iter().filter(|slot| {
                slot.treatment == StageTreatment::Exit
                    && !receipts
                        .iter()
                        .any(|r| r.registered_stage == slot.registered_stage)
            }) {
                reason.push_str(&format!("; {}", omission(slot)));
                repro.push(slot.registered_stage.as_str().to_owned());
            }
            return Err(fail(r.registered_stage.as_str(), reason, repro, Vec::new()));
        }
    }

    // 3. Index receipts deterministically by (registered_stage, sub_roster), rejecting unknown keys.
    let slot_by_stage: BTreeMap<&WireDigest, &MilestoneStageSlot> = roster
        .input_slots
        .iter()
        .map(|s| (&s.registered_stage, s))
        .collect();
    let mut receipts_by_stage: BTreeMap<&WireDigest, Vec<&StageReceiptInput>> = BTreeMap::new();
    for &r in &sorted_receipts {
        if !slot_by_stage.contains_key(&r.registered_stage) {
            return Err(fail(
                r.registered_stage.as_str(),
                format!(
                    "receipt `{}` targets unregistered stage `{}` for milestone {}",
                    r.receipt_id, r.registered_stage, roster.milestone
                ),
                vec![r.registered_stage.as_str().to_owned()],
                Vec::new(),
            ));
        }
        receipts_by_stage
            .entry(&r.registered_stage)
            .or_default()
            .push(r);
    }

    // 4. Verify preregistered bootstrap & standalone clock smoke logs (no gate/milestone credit).
    let mut bootstrap_checks = Vec::new();
    let mut sorted_boot = trust.registered_bootstrap_logs.clone();
    sorted_boot.sort_by(|a, b| a.bead_id.cmp(&b.bead_id));
    for spec in &sorted_boot {
        let Some(jsonl) = bootstrap_logs.get(&spec.bead_id) else {
            return Err(fail(
                &spec.bead_id,
                format!(
                    "missing preregistered bootstrap smoke log for {}",
                    spec.bead_id
                ),
                vec![spec.bead_id.clone()],
                Vec::new(),
            ));
        };
        let chk = verify_bootstrap_smoke_log(spec, jsonl)
            .map_err(|e| fail(&spec.bead_id, e, vec![spec.bead_id.clone()], Vec::new()))?;
        bootstrap_checks.push(chk);
    }

    // 5. Evaluate every slot in canonical frozen roster order.
    let mut stage_records = Vec::with_capacity(roster.input_slots.len());
    let mut valid_unaffected = Vec::new();
    let mut failures: Vec<(String, String)> = Vec::new();

    for slot in &roster.input_slots {
        let supplied = receipts_by_stage
            .get(&slot.registered_stage)
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        // Optional (Capability / Monitor) stage without a receipt at this cut -> NotYetEvaluatedAtCut.
        if supplied.is_empty() && slot.treatment != StageTreatment::Exit {
            stage_records.push(CollectedStageRecord {
                registered_stage: slot.registered_stage.clone(),
                gate: slot.gate.clone(),
                treatment: slot.treatment,
                build_cut_digest: build_cut_digest.clone(),
                outcome: CollectedStageOutcome::NotYetEvaluatedAtCut,
            });
            continue;
        }

        // Exit stage with zero receipts -> omitted stage failure!
        if supplied.is_empty() {
            failures.push((slot.registered_stage.as_str().to_owned(), omission(slot)));
            continue;
        }

        // Check sub-roster coverage for §45.3 shared two-bead rows vs single-bead rows.
        if !slot.sub_rosters.is_empty() {
            let mut expected_subs: BTreeSet<&str> =
                slot.sub_rosters.iter().map(String::as_str).collect();
            let mut seen_subs = BTreeSet::new();
            let mut sub_err = None;
            for r in supplied {
                match r.sub_roster.as_deref() {
                    Some(sub) if expected_subs.remove(sub) => {
                        seen_subs.insert(sub);
                    }
                    Some(sub) if seen_subs.contains(sub) => {
                        sub_err = Some(format!(
                            "duplicate sub-roster receipt `{sub}` for shared stage {}",
                            slot.gate
                        ));
                        break;
                    }
                    other => {
                        sub_err = Some(format!(
                            "unexpected sub-roster `{:?}` for shared stage {}",
                            other, slot.gate
                        ));
                        break;
                    }
                }
            }
            if let Some(msg) = sub_err {
                failures.push((slot.registered_stage.as_str().to_owned(), msg));
                continue;
            }
            if !expected_subs.is_empty() {
                let missing: Vec<&str> = expected_subs.into_iter().collect();
                failures.push((
                    slot.registered_stage.as_str().to_owned(),
                    format!(
                        "shared stage {} missing required sub-roster receipt(s): {}",
                        slot.gate,
                        missing.join(", ")
                    ),
                ));
                continue;
            }
        } else if supplied.len() != 1 {
            failures.push((
                slot.registered_stage.as_str().to_owned(),
                format!(
                    "stage {} expected 1 receipt, got {}",
                    slot.gate,
                    supplied.len()
                ),
            ));
            continue;
        }

        // Validate every receipt for this slot!
        let mut slot_fail: Option<String> = None;
        let mut verified_ids = Vec::new();
        let mut narrowed_outcome: Option<CollectedStageOutcome> = None;

        for r in supplied {
            if let Err(msg) = verify_single_receipt(trust, slot, build_cut_digest, r) {
                slot_fail = Some(msg);
                break;
            }
            match slot.treatment {
                StageTreatment::Monitor => {
                    // Monitor reports and NEVER blocks, and NEVER counts as a pass (§45.1).
                    verified_ids.push(r.receipt_id.clone());
                }
                StageTreatment::Capability => {
                    verified_ids.push(r.receipt_id.clone());
                }
                StageTreatment::Exit => match r.status {
                    InputReceiptStatus::Pass => {
                        verified_ids.push(r.receipt_id.clone());
                    }
                    InputReceiptStatus::Pending => {
                        slot_fail = Some(format!(
                            "exit stage {} is Pending (neither failure nor pass; holds exit)",
                            slot.gate
                        ));
                        break;
                    }
                    InputReceiptStatus::Ineligible => {
                        slot_fail = Some(format!(
                            "exit stage {} receipt `{}` is Ineligible",
                            slot.gate, r.receipt_id
                        ));
                        break;
                    }
                    InputReceiptStatus::Fail => {
                        // Only admissible if trust-root fallback allows `narrow:` AND gate is NOT
                        // on §45.1 never-on-a-fallback list AND receipt carries a valid narrow proof!
                        match evaluate_narrow_fallback(slot, r) {
                            Ok(narrowed) => {
                                if let Some(ref existing) = narrowed_outcome
                                    && existing != &narrowed
                                {
                                    slot_fail = Some(format!(
                                        "conflicting narrowed fallback proofs across sub-rosters of {}",
                                        slot.gate
                                    ));
                                    break;
                                }
                                narrowed_outcome = Some(narrowed);
                            }
                            Err(msg) => {
                                slot_fail = Some(msg);
                                break;
                            }
                        }
                    }
                },
            }
        }

        if let Some(msg) = slot_fail {
            failures.push((slot.registered_stage.as_str().to_owned(), msg));
            continue;
        }

        valid_unaffected.push(slot.registered_stage.clone());
        let outcome = match slot.treatment {
            StageTreatment::Monitor => CollectedStageOutcome::MonitorReported {
                receipt_id: verified_ids.into_iter().next(),
                status: format!("{:?}", supplied[0].status),
            },
            StageTreatment::Capability => {
                if supplied
                    .iter()
                    .all(|r| r.status == InputReceiptStatus::Pass)
                {
                    CollectedStageOutcome::Passed {
                        receipt_ids: verified_ids,
                        admitted_scope: slot.scope.clone(),
                    }
                } else {
                    CollectedStageOutcome::WithheldCapability {
                        receipt_id: verified_ids.into_iter().next(),
                        reason: format!(
                            "capability {} withheld ({:?})",
                            slot.gate, supplied[0].status
                        ),
                    }
                }
            }
            StageTreatment::Exit => {
                if let Some(narrowed) = narrowed_outcome {
                    narrowed
                } else {
                    CollectedStageOutcome::Passed {
                        receipt_ids: verified_ids,
                        admitted_scope: slot.scope.clone(),
                    }
                }
            }
        };

        stage_records.push(CollectedStageRecord {
            registered_stage: slot.registered_stage.clone(),
            gate: slot.gate.clone(),
            treatment: slot.treatment,
            build_cut_digest: build_cut_digest.clone(),
            outcome,
        });
    }

    if let Some((first_stage, first_reason)) = failures.first() {
        let repro = failures.iter().map(|(s, _)| s.clone()).collect();
        return Err(fail(
            first_stage,
            first_reason.clone(),
            repro,
            valid_unaffected,
        ));
    }

    let receipt = CollectionReceipt {
        schema: COLLECTION_RECEIPT_SCHEMA_V1.into(),
        milestone: roster.milestone,
        verifier_principal: trust.verifier_principal.clone(),
        build_cut_digest: build_cut_digest.clone(),
        roster_digest: roster.roster_digest.clone(),
        collector_output_stage: roster.collector_output_stage.clone(),
        stage_records,
        bootstrap_checks,
        signature_hex: String::new(),
    };
    Ok(receipt)
}

fn verify_single_receipt(
    trust: &CollectionTrust,
    slot: &MilestoneStageSlot,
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

    // 3. Stage key, gate, and scope binding.
    if r.gate != slot.gate || r.scope != slot.scope {
        return Err(format!(
            "receipt `{}` gate/scope mismatch: got ({}, {}), expected ({}, {})",
            r.receipt_id, r.gate, r.scope, slot.gate, slot.scope
        ));
    }

    // 4. Exact release build-cut match (`CleanBuildManifest` digest).
    if &r.build_cut_digest != expected_cut {
        return Err(format!(
            "wrong-cut receipt `{}` for {}: got cut {}, expected frozen cut {expected_cut}",
            r.receipt_id, slot.gate, r.build_cut_digest
        ));
    }

    // 5. Registered runner check (rch worker or dsr host in trust root allowlist).
    if !trust.allowed_runner_hosts.contains(&r.runner_host) {
        return Err(format!(
            "unregistered runner `{}` ({:?}) on receipt `{}`",
            r.runner_host, r.runner_kind, r.receipt_id
        ));
    }

    // 6. Independence claims check: every receipt must declare valid Custody (bound to the
    //    verifier principal, distinct from producer, non-empty storage) + Recomputation (bound
    //    to expected_cut; a UID change alone supplies Custody only, ADR-VERIFY-06).
    let has_custody = r.independence.iter().any(|c| {
        matches!(
            c,
            ReceiptIndependenceClaim::Custody { principal, storage }
                if principal == &trust.verifier_principal
                    && principal != &r.producer
                    && !storage.trim().is_empty()
        )
    });
    let has_recomp = r.independence.iter().any(|c| {
        matches!(
            c,
            ReceiptIndependenceClaim::Recomputation { pinned_inputs }
                if pinned_inputs == expected_cut
        )
    });
    if !has_custody || !has_recomp {
        return Err(format!(
            "receipt `{}` lacks valid Custody (verifier!=producer) + Recomputation (cut-bound) independence claims (ADR-VERIFY-06)",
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
    if r.step_log_order != slot.expected_step_order {
        return Err(format!(
            "step order/completeness mismatch in receipt `{}` for {}: expected {:?}, got {:?}",
            r.receipt_id, slot.gate, slot.expected_step_order, r.step_log_order
        ));
    }

    // 8. Output comparison according to slot's registered comparison mode (only for passing receipts).
    if r.status == InputReceiptStatus::Pass {
        match &slot.output_mode {
            OutputComparisonMode::PortableExactDigest => {
                if r.output_digests != slot.expected_output_digests {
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

fn evaluate_narrow_fallback(
    slot: &MilestoneStageSlot,
    r: &StageReceiptInput,
) -> Result<CollectedStageOutcome, String> {
    if is_never_on_a_fallback_gate(&slot.gate) {
        return Err(format!(
            "stage {} is on the §45.1 never-on-a-fallback list; fallback refused",
            slot.gate
        ));
    }
    let Some(claim) = &r.narrow_fallback else {
        return Err(format!(
            "exit stage {} failed without an independent narrowed fallback receipt",
            slot.gate
        ));
    };
    if claim.independent_narrow_receipt_id.trim().is_empty()
        || claim.failed_verdict_receipt_id.trim().is_empty()
    {
        return Err(format!(
            "narrowed fallback for {} must carry both failed verdict receipt and independent narrow receipt",
            slot.gate
        ));
    }
    if claim.independent_narrow_receipt_id == claim.failed_verdict_receipt_id
        || claim.independent_narrow_receipt_id == r.receipt_id
    {
        return Err(format!(
            "narrowed fallback for {} must cite a distinct independent narrow receipt id",
            slot.gate
        ));
    }
    match &slot.fallback {
        FallbackRule::DateMoves | FallbackRule::WithholdCapability | FallbackRule::MonitorOnly => {
            Err(format!(
                "stage {} has `date moves` treatment in trust root; narrowed fallback refused",
                slot.gate
            ))
        }
        FallbackRule::Narrow {
            allowed_narrow_scope,
        } => {
            if &claim.narrowed_scope != allowed_narrow_scope {
                return Err(format!(
                    "narrowed scope `{}` does not match trust-root allowed scope `{allowed_narrow_scope}`",
                    claim.narrowed_scope
                ));
            }
            Ok(CollectedStageOutcome::PassedNarrowed {
                failed_verdict_receipt_id: claim.failed_verdict_receipt_id.clone(),
                narrow_receipt_id: claim.independent_narrow_receipt_id.clone(),
                admitted_scope: allowed_narrow_scope.clone(),
            })
        }
        FallbackRule::Mixed {
            safety_failure_tags,
            allowed_narrow_scope,
        } => {
            if safety_failure_tags.iter().any(|t| t == &claim.failure_tag) {
                return Err(format!(
                    "mixed stage {} failed on safety predicate `{}`; date moves (fallback refused)",
                    slot.gate, claim.failure_tag
                ));
            }
            if &claim.narrowed_scope != allowed_narrow_scope {
                return Err(format!(
                    "mixed stage {} narrowed scope `{}` != allowed `{allowed_narrow_scope}`",
                    slot.gate, claim.narrowed_scope
                ));
            }
            Ok(CollectedStageOutcome::PassedNarrowed {
                failed_verdict_receipt_id: claim.failed_verdict_receipt_id.clone(),
                narrow_receipt_id: claim.independent_narrow_receipt_id.clone(),
                admitted_scope: allowed_narrow_scope.clone(),
            })
        }
    }
}

/// Delivered-capability summary attached to a milestone bundle (§6.6, BD-025).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveredCapabilityReport {
    pub milestone: MilestoneId,
    pub admitted_capabilities: Vec<String>,
    pub withheld_or_pending_capabilities: Vec<String>,
}

/// Final assembled milestone receipt emitted by `fquarry-verify assemble` (BD-025 / BD-068.01).
/// Issues NO stage verdict of its own (§46.3).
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

/// Milestone-bundle assembly check (BD-025 / BD-068.01, §45.1 & §46.3).
/// Issues NO stage verdicts; verifies the collection receipt signature, BD-067's frozen cut,
/// and exact 1-to-1 coverage of `MilestoneScope.required_exit_stages`.
pub fn assemble_milestone_bundle(
    collection: &CollectionReceipt,
    scope_gate_receipt_cut: &WireDigest,
    scope_allowlist_digest: &WireDigest,
    required_exit_stages: &[WireDigest],
    delivered_capabilities: DeliveredCapabilityReport,
    verifier_verifying_key: &VerifyingKey,
) -> Result<MilestoneReceipt, AssemblyFailure> {
    let fail = |reason: String, missing: Vec<WireDigest>| AssemblyFailure {
        exit_code: 8,
        refusal_code: "FQUARRY-REF-233".into(),
        reason,
        missing_exit_stages: missing,
    };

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
    if delivered_capabilities.milestone != collection.milestone {
        return Err(fail(
            format!(
                "delivered capability report milestone {} does not match collection milestone {}",
                delivered_capabilities.milestone, collection.milestone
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
                vec![rec.registered_stage.clone()],
            ));
        }
        match &rec.outcome {
            CollectedStageOutcome::Passed { .. } => {
                if !covered.insert(rec.registered_stage.clone()) {
                    return Err(fail(
                        format!("duplicate exit stage {} in collection receipt", rec.gate),
                        vec![rec.registered_stage.clone()],
                    ));
                }
            }
            CollectedStageOutcome::PassedNarrowed { admitted_scope, .. } => {
                if !covered.insert(rec.registered_stage.clone()) {
                    return Err(fail(
                        format!("duplicate exit stage {} in collection receipt", rec.gate),
                        vec![rec.registered_stage.clone()],
                    ));
                }
                narrowed_stages.push(format!("{}:{admitted_scope}", rec.gate));
            }
            other => {
                return Err(fail(
                    format!(
                        "exit stage {} has non-passing outcome {:?}",
                        rec.gate, other
                    ),
                    vec![rec.registered_stage.clone()],
                ));
            }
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
    let mut sorted_req: Vec<WireDigest> = required_set.into_iter().collect();
    sorted_req.sort();
    narrowed_stages.sort();

    Ok(MilestoneReceipt {
        schema: MILESTONE_RECEIPT_SCHEMA_V1.into(),
        milestone: collection.milestone,
        build_cut_digest: collection.build_cut_digest.clone(),
        scope_allowlist_digest: scope_allowlist_digest.clone(),
        collection_receipt_digest: blake3_wire_digest(&coll_bytes),
        required_exit_stages: sorted_req,
        narrowed_stages,
        delivered_capabilities,
        issues_stage_verdicts: false,
    })
}

// ---------------------------------------------------------------------------
// BD-067 cut-freeze, control-suite runner, ScopeCheckEvidence bundle-builder,
// and test-key stand-in receipt helper (landed in BD-068.01 before cut freeze).
// ---------------------------------------------------------------------------

/// Frozen release-cut descriptor recorded by BD-067 before collection runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CutFreezeRecord {
    pub milestone: MilestoneId,
    pub git_commit_hex: String,
    pub clean_build_manifest_digest: WireDigest,
    pub scope_toml_digest: WireDigest,
    pub stage_registry_digest: WireDigest,
}

impl CutFreezeRecord {
    pub fn cut_digest(&self) -> Result<WireDigest, String> {
        let bytes = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.message)?;
        Ok(blake3_wire_digest(&bytes))
    }
}

/// Synthetic workspace & control manifest evaluated by BD-067's invariant suite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntheticTreeManifest {
    pub required_packages: Vec<String>,
    pub present_packages: Vec<String>,
    pub workflow_paths: Vec<String>,
    pub control_ids: Vec<String>,
}

/// Result of evaluating a synthetic tree manifest (invariant under input ordering).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntheticTreeScopeVerdict {
    pub exit_code: u8,
    pub refusal_code: Option<String>,
    pub canonical_digest: WireDigest,
    pub violations: Vec<String>,
}

/// Evaluate a synthetic workspace/control manifest canonically:
/// - Invariant under arbitrary permutations of `present_packages` and `control_ids`.
/// - Any added unscheduled package, removed required package, or added `.github/workflows/`
///   path flips exit code to `8` (`FQUARRY-REF-534`).
pub fn evaluate_synthetic_tree_scope(
    manifest: &SyntheticTreeManifest,
) -> SyntheticTreeScopeVerdict {
    let required: BTreeSet<&str> = manifest
        .required_packages
        .iter()
        .map(String::as_str)
        .collect();
    let present: BTreeSet<&str> = manifest
        .present_packages
        .iter()
        .map(String::as_str)
        .collect();
    let mut workflows: Vec<&str> = manifest.workflow_paths.iter().map(String::as_str).collect();
    workflows.sort_unstable();
    let mut controls: Vec<&str> = manifest.control_ids.iter().map(String::as_str).collect();
    controls.sort_unstable();
    controls.dedup();

    let mut violations = Vec::new();
    for req in &required {
        if !present.contains(req) {
            violations.push(format!("missing_required_package:{req}"));
        }
    }
    for pres in &present {
        if !required.contains(pres) {
            violations.push(format!("unscheduled_package:{pres}"));
        }
    }
    for wf in &workflows {
        if wf.contains(".github/workflows") {
            violations.push(format!("forbidden_github_workflow:{wf}"));
        }
    }

    let sorted_present: Vec<&str> = present.into_iter().collect();
    let canonical_payload = to_jcs_bytes(
        &(&sorted_present, &controls, &workflows, &violations),
        VERIFY_BUDGET,
    )
    .expect("canonical synthetic tree verdict");
    let canonical_digest = blake3_wire_digest(&canonical_payload);

    let (exit_code, refusal_code) = if violations.is_empty() {
        (0, None)
    } else {
        (8, Some("FQUARRY-REF-534".into()))
    };
    SyntheticTreeScopeVerdict {
        exit_code,
        refusal_code,
        canonical_digest,
        violations,
    }
}

/// Construct an unsigned test-key stand-in receipt template for BD-067's D1 negative control
/// (tests sign it out-of-band with a non-trust-root key; MUST be rejected by any real verifier trust root).
pub fn make_unsigned_test_standin_receipt(
    stage_key: &WireDigest,
    gate: &str,
    scope: &str,
    build_cut_digest: &WireDigest,
) -> StageReceiptInput {
    StageReceiptInput {
        receipt_id: format!("standin-d1-{gate}"),
        registered_stage: stage_key.clone(),
        sub_roster: None,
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
                principal: "bd067-d1-untrusted-test-key".into(),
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
