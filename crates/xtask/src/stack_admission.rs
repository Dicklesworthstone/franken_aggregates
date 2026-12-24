//! `BD-066` — Live stack admission (`GATE-SUB-STABLE-01` and `GATE-STACK-USE-01`,
//! plan §35.4–§35.7, `ADR-SUB-01`, `ADR-SUB-03`, `ADJ-P-2`, `INV-RT-1`, `INV-SUB-4`, `G-SUB-1`).
//!
//! `BD-001` publishes candidate `TargetGraph`s and build evidence without claiming admission;
//! `BD-066` checks live behavioral evidence (`INT-AS-001` `RuntimeWitness`es from `BD-010`/`BD-011`)
//! against the matching candidate builds and decides per-row `Consume` admission.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::envelope::ExitCode;
use fquarry_wire::steplog::StepRecord;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canonical::{Digest, canonical_json_digest};
use crate::e2e_log::{observed_records, observed_tail};
use crate::scope::{
    ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, ProducerVerdict, RunnerKind, RunnerReceipt,
    ScopeViolation, TargetTriple, ToolchainDigest, validate_runner_identity,
};
use crate::stack_use::{
    ALLOWED_ASUPERSYNC_SLIM_FEATURES, ALLOWED_CANDIDATE_TARGETS, BANNED_ASUPERSYNC_FEATURES,
    CandidateBuildReceipt, CandidateBuildStatus, ConsumerId, EvidenceStatus,
    FALLBACK_NIGHTLY_CHANNEL, NEXT_ACTION_STACK_USE_FAILED, Posture, REFUSAL_STACK_USE_FAILED,
    ReceiptRef, ResolvedGraphInput, RowClass, SourcePin, StackLockFile, StackUseRecord,
    StackViolation, StackViolationKind, TargetGraph, is_exact_semver_pin, is_full_40_hex_commit,
    is_immutable_64_hex_checksum, is_remote_reachable_locator,
};

/// Required effective profile string for `GATE-SUB-STABLE-01` (`§35.7`).
pub const M0_EFFECTIVE_PROFILE: &str = "slim-runtime-profile+process (default-features=false)";

/// Deferred archive-digest verification gate named on M0 rows (`§35.4 DESIGN`, `BD-057`).
pub const ARCHIVE_DIGEST_CHECK_GATE: &str = "GATE-VERIFY-04";

/// Authoritative M0 Consume row classification citation (`§35.7 DESIGN`).
pub const M0_ROW_CLASSIFICATION_RULE: &str = "§35.7 DESIGN: asupersync Required (KILL-SUB-RUNTIME narrow std supervision); franken-kernel, franken-evidence, franken-decision, fsqlite Optional";

/// Verbatim §35.4 `RuntimeWitness` emitted by `INT-AS-001` (`BD-010`/`BD-011`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuntimeWitness {
    pub graph: Digest,
    pub target: TargetTriple,
    pub toolchain: ToolchainDigest,
    pub runner: RunnerReceipt,
    pub command: String,
    pub occurrence: String,
    pub effect: String,
    pub observed: Digest,
    pub receipt_id: ReceiptRef,
    pub runtime_package_ids: Vec<String>,
    pub lock_digest: Digest,
}

impl RuntimeWitness {
    /// Binds an intake that committed one effect to the graph of the build that ran it (BD-010).
    ///
    /// `answer` is what `fquarry intake --json` printed, and `log` is the step log so far. `e2e-log run` must have
    /// observed every record of the log, and one of them must name `answer` among its outputs. The digest of the
    /// last record becomes `observed`, so the next record of that log links to the same digest.
    ///
    /// # Errors
    /// Says which of these conditions does not hold.
    pub fn from_run(graph: &TargetGraph, answer: &[u8], log: &str) -> Result<Self, String> {
        let observed = Digest::parse_hex(observed_tail(log, answer)?.as_str())?;
        let answer: Value =
            serde_json::from_slice(answer).map_err(|e| format!("the intake answer: {e}"))?;
        let text = |pointer: &str| {
            answer
                .pointer(pointer)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("the intake answer has no `{pointer}`"))
        };
        for (pointer, required) in [
            ("/schema", "fquarry.envelope.v1"),
            ("/verb", "intake"),
            ("/status", "CommittedSim"),
            ("/data/append_kind", "Original"),
            ("/data/appended_frames", "1"),
            ("/data/runtime/engine", "asupersync"),
        ] {
            let found = text(pointer)?;
            if found != required {
                return Err(format!(
                    "the intake answer has `{found}` at `{pointer}`, not `{required}`"
                ));
            }
        }
        if answer.pointer("/data/runtime/live_cx") != Some(&Value::Bool(true)) {
            return Err("the intake answer reports no live `Cx`".to_owned());
        }
        let running = format!("asupersync@{}", text("/data/runtime/version")?);
        match graph.runtime_package_ids.as_slice() {
            [only] if only.ends_with(&running) => {}
            found => {
                return Err(format!(
                    "the command ran on `{running}`, but the graph resolves {found:?}"
                ));
            }
        }
        let mut witness = Self {
            graph: graph.graph_digest,
            target: graph.target.clone(),
            toolchain: graph.toolchain.clone(),
            runner: graph.runner.clone(),
            command: text("/verb")?.to_owned(),
            occurrence: text("/effect/occurrence_id")?.to_owned(),
            effect: text("/effect/domain_effect_key")?.to_owned(),
            observed,
            receipt_id: ReceiptRef(String::new()),
            runtime_package_ids: graph.runtime_package_ids.clone(),
            lock_digest: graph.lock_digest,
        };
        witness.receipt_id = witness.own_receipt_id()?;
        Ok(witness)
    }

    /// The id that the other fields give. A witness in which any field was changed carries a wrong one.
    ///
    /// # Errors
    /// Only if the fields have no canonical encoding.
    pub fn own_receipt_id(&self) -> Result<ReceiptRef, String> {
        let mut unnamed = self.clone();
        unnamed.receipt_id = ReceiptRef(String::new());
        let digest = canonical_json_digest(&unnamed)?.to_hex();
        let target = &self.target.0;
        Ok(ReceiptRef(format!("rcpt:int-as-001:{target}:{digest}")))
    }

    /// Everything in which this witness differs from `graph`, and a receipt id that is not its own.
    pub fn differences(&self, graph: &TargetGraph) -> Vec<StackViolation> {
        use StackViolationKind::{DuplicateRuntimePackageId, FeatureUnionDigestDrift};
        let own_id = self.own_receipt_id().map_or_else(|e| e, |id| id.0);
        let hex = Digest::to_hex;
        let pairs = [
            ("receipt id", self.receipt_id.0.clone(), own_id),
            ("target", self.target.0.clone(), graph.target.0.clone()),
            ("graph digest", hex(&self.graph), hex(&graph.graph_digest)),
            (
                "lock digest",
                hex(&self.lock_digest),
                hex(&graph.lock_digest),
            ),
            (
                "toolchain digest",
                hex(&self.toolchain.digest),
                hex(&graph.toolchain.digest),
            ),
        ];
        let mut found: Vec<_> = pairs
            .into_iter()
            .filter(|(_, own, expected)| own != expected)
            .map(|(what, own, expected)| {
                StackViolation::new(
                    FeatureUnionDigestDrift,
                    format!("INT-AS-001 witness {what} `{own}` != `{expected}`"),
                )
            })
            .collect();
        if self.runtime_package_ids != graph.runtime_package_ids {
            found.push(StackViolation::new(
                DuplicateRuntimePackageId,
                format!(
                    "witness runtime_package_ids {:?} != candidate {:?}",
                    self.runtime_package_ids, graph.runtime_package_ids
                ),
            ));
        }
        found
    }
}

/// What the caller cites for one Consume row (`§35.4`, `§35.7`). Everything else that admits a row is read from the
/// live graph, and the `asupersync` row is admitted by a matched `RuntimeWitness` and by nothing cited here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsumeRowEvidence {
    /// `<consumer>:<crate>`, as in [`RowAdmissionDecision::row_id`].
    pub row_id: String,
    /// `step:<record digest>` of a step in [`LiveStackAdmissionInput::step_logs`] that ran the consumer's ordinary
    /// route through this crate and exited 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behavior_witness: Option<ReceiptRef>,
    /// The same for the std supervisor that carries the scope of `asupersync` under `KILL-SUB-RUNTIME`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill_sub_runtime_std_witness: Option<ReceiptRef>,
}

/// Complete evidence bundle evaluated by `evaluate_live_stack_admission` (`BD-066`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveStackAdmissionInput {
    pub lock: StackLockFile,
    pub stable_receipts: Vec<CandidateBuildReceipt>,
    pub stable_witnesses: Vec<RuntimeWitness>,
    /// Optional `ADJ-P-2` nightly fallback receipts on `nightly-2026-08-31` (used ONLY when a stable build fails).
    #[serde(default)]
    pub nightly_fallback_receipts: Vec<CandidateBuildReceipt>,
    /// Optional `INT-AS-001` witnesses matching `nightly_fallback_receipts`.
    #[serde(default)]
    pub nightly_fallback_witnesses: Vec<RuntimeWitness>,
    pub row_evidence: Vec<ConsumeRowEvidence>,
    /// The text of the step logs that `row_evidence` cites. `e2e-log run` must have observed every step of them.
    #[serde(default)]
    pub step_logs: Vec<String>,
    /// Allowlist of registered verification runner hosts (`rch` workers / `dsr` hosts, G-SUB-1).
    pub registered_runner_hosts: Vec<String>,
}

/// Selected toolchain path recorded by `GATE-SUB-STABLE-01` (`§35.7`, `ADJ-P-2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SelectedToolchainPath {
    Stable2Of2,
    NightlyFallbackAdjP2 {
        nightly_channel: String,
        retained_stable_failures: Vec<String>,
    },
    Unmet {
        retained_stable_failures: Vec<String>,
    },
}

/// Per-row admission state recorded by `GATE-STACK-USE-01` (`§35.7`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum RowAdmissionState {
    Admitted {
        admission_witness: ReceiptRef,
        /// The command whose observed run is the witness, so that a reader can see what was exercised.
        command: String,
    },
    CandidateNarrowedScope {
        reason: String,
        narrower_scope: String,
    },
    BlockedRequired {
        reason: String,
        refusal_code: String,
    },
}

/// Per-row decision entry in `StackUseGateRecord`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowAdmissionDecision {
    pub row_index: usize,
    pub row_id: String,
    pub consumer: ConsumerId,
    pub crate_name: String,
    pub closure: ClosureId,
    pub judged_class: RowClass,
    pub plan_evidence_bundle: Option<Digest>,
    pub state: RowAdmissionState,
}

/// `GATE-SUB-STABLE-01` M0 exit gate record (`§35.7`, `ADJ-P-2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StableBuildGateRecord {
    pub gate: String,
    pub selected_path: SelectedToolchainPath,
    pub matched_targets: Vec<String>,
    pub matched_witness_ids: Vec<ReceiptRef>,
    pub verdict: ProducerVerdict,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub next_action: Option<String>,
    pub violations: Vec<StackViolation>,
}

/// `GATE-STACK-USE-01` M0 exit gate record (`§35.7`, `G-SUB-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackUseGateRecord {
    pub gate: String,
    pub lock_digest: Digest,
    pub archive_check_gate: String,
    pub row_classification_authority: String,
    pub decisions: Vec<RowAdmissionDecision>,
    pub admitted_lock: StackLockFile,
    pub narrow_scope_active: bool,
    pub verdict: ProducerVerdict,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub next_action: Option<String>,
    pub violations: Vec<StackViolation>,
}

/// Combined `BD-066` live stack admission output (`GATE-SUB-STABLE-01` + `GATE-STACK-USE-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveStackAdmissionReport {
    pub gate_sub_stable_01: StableBuildGateRecord,
    pub gate_stack_use_01: StackUseGateRecord,
    pub exit_code: i32,
}

/// Extract the crate name from a `StackUseRecord`'s pin locator (the `#<crate>` fragment).
pub fn crate_name_from_record(rec: &StackUseRecord) -> String {
    if let Some((_, name)) = rec.pin.locator.0.rsplit_once('#') {
        name.to_owned()
    } else {
        rec.pin.locator.0.clone()
    }
}

/// Expected M0 `RowClass` per §35.7 DESIGN for the named M0 Consume candidates.
pub fn expected_m0_consume_class(crate_name: &str, declared: RowClass) -> RowClass {
    match crate_name {
        "asupersync" => RowClass::Required,
        "franken-kernel" | "franken-evidence" | "franken-decision" | "fsqlite" => {
            RowClass::Optional
        }
        _ => declared,
    }
}

/// Verify pin reachability under `INV-SUB-4` while `plan_evidence_bundle` is `None` (`§35.4 DESIGN`):
/// resolves through a full 40-hex commit / exact `=X.Y.Z` with remote-reachable `CheckedAtPinnedSource`,
/// OR through `SourcePin.archive_bundle` (whose archive digest is later verified by `GATE-VERIFY-04`).
pub fn check_m0_pin_reachability(pin: &SourcePin) -> Result<(), StackViolation> {
    let ver = pin.commit_or_version.0.as_str();
    if ver.eq_ignore_ascii_case("HEAD") || ver.contains("HEAD") {
        return Err(StackViolation::new(
            StackViolationKind::ShortOrHeadCommitPin,
            format!("HEAD pin `{ver}` is forbidden (INV-SUB-4)"),
        ));
    }
    if !is_full_40_hex_commit(ver) && !is_exact_semver_pin(ver) {
        return Err(StackViolation::new(
            StackViolationKind::ShortOrHeadCommitPin,
            format!("abbreviated or unpinned commit/version `{ver}` is forbidden (INV-SUB-4)"),
        ));
    }

    // ADR-VERIFY-03: ObservedWorkingTree NEVER qualifies for admission, even if archive_bundle is set!
    if let EvidenceStatus::ObservedWorkingTree { repo, .. } = &pin.evidence_status {
        return Err(StackViolation::new(
            StackViolationKind::WorkingTreePinDisallowed,
            format!(
                "ObservedWorkingTree (`{}`) never qualifies for admission (ADR-VERIFY-03)",
                repo.0
            ),
        ));
    }

    if pin.archive_bundle.is_some() {
        return Ok(());
    }

    match &pin.evidence_status {
        EvidenceStatus::CheckedAtPinnedSource {
            pin: commit,
            archive,
        } => {
            let valid_pin_id =
                is_full_40_hex_commit(&commit.0) || is_immutable_64_hex_checksum(&commit.0);
            if !valid_pin_id {
                return Err(StackViolation::new(
                    StackViolationKind::ShortOrHeadCommitPin,
                    format!(
                        "CheckedAtPinnedSource.pin `{}` is neither 40-hex commit nor 64-hex checksum",
                        commit.0
                    ),
                ));
            }
            if archive.is_some() || is_remote_reachable_locator(&pin.locator.0) {
                Ok(())
            } else {
                Err(StackViolation::new(
                    StackViolationKind::UnreachablePinMarkedChecked,
                    format!(
                        "pin `{}` has neither remote-reachable locator nor archive_bundle (INV-SUB-4)",
                        pin.locator.0
                    ),
                ))
            }
        }
        EvidenceStatus::ObservedWorkingTree { repo, .. } => Err(StackViolation::new(
            StackViolationKind::WorkingTreePinDisallowed,
            format!(
                "ObservedWorkingTree (`{}`) never qualifies for admission (ADR-VERIFY-03)",
                repo.0
            ),
        )),
        EvidenceStatus::ReportedInCompanion { .. } | EvidenceStatus::NotReproducedHere { .. } => {
            Err(StackViolation::new(
                StackViolationKind::UnreachablePinMarkedChecked,
                format!(
                    "pin `{}` resolves through neither verified remote commit nor SourcePin.archive_bundle",
                    pin.locator.0
                ),
            ))
        }
    }
}

/// Validate `asupersync` feature union and single runtime package ID (`INV-RT-1`, `§35.4`)
/// on a candidate build receipt, and match it strictly against its `INT-AS-001` `RuntimeWitness`.
pub fn verify_candidate_and_witness(
    receipt: &CandidateBuildReceipt,
    witness: &RuntimeWitness,
    expected_lock_digest: Option<&Digest>,
    registered_runner_hosts: &[String],
) -> Result<(), Vec<StackViolation>> {
    let mut violations = Vec::new();
    let empty_env = BTreeMap::new();

    // 1. Validate runner identity on both candidate receipt and witness (G-SUB-1).
    for (label, runner) in [("candidate", &receipt.runner), ("witness", &witness.runner)] {
        let kind_str = match runner.kind {
            RunnerKind::RchWorker => "rch",
            RunnerKind::DsrHost => "dsr",
        };
        let mut scope_vs: Vec<ScopeViolation> = Vec::new();
        let _ = validate_runner_identity(kind_str, &runner.host, &empty_env, &mut scope_vs);
        for sv in scope_vs {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidRunnerIdentity,
                format!("{label} runner invalid: {}", sv.detail),
            ));
        }
        if !registered_runner_hosts.iter().any(|h| h == &runner.host) {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidRunnerIdentity,
                format!(
                    "{label} runner host `{}` is not in the registered verification runner allowlist",
                    runner.host
                ),
            ));
        }
    }
    if receipt.runner.kind != witness.runner.kind || receipt.runner.host != witness.runner.host {
        violations.push(StackViolation::new(
            StackViolationKind::InvalidRunnerIdentity,
            format!(
                "witness runner ({:?}/{}) does not match candidate runner ({:?}/{})",
                witness.runner.kind, witness.runner.host, receipt.runner.kind, receipt.runner.host
            ),
        ));
    }

    // 2. Profile check.
    if receipt.profile != M0_EFFECTIVE_PROFILE {
        violations.push(StackViolation::new(
            StackViolationKind::FeatureUnionDigestDrift,
            format!(
                "candidate profile `{}` does not match required `{M0_EFFECTIVE_PROFILE}`",
                receipt.profile
            ),
        ));
    }

    // 3. The witness against the candidate's graph (digests, NOT version strings!), and the candidate against itself.
    violations.extend(witness.differences(&receipt.target_graph));
    if receipt.target_graph.target != receipt.target
        || receipt.target_graph.toolchain.digest != receipt.toolchain.digest
    {
        violations.push(StackViolation::new(
            StackViolationKind::FeatureUnionDigestDrift,
            format!(
                "candidate `{}` built with `{}` carries a graph of `{}` with `{}`",
                receipt.target.0,
                receipt.toolchain.digest.to_hex(),
                receipt.target_graph.target.0,
                receipt.target_graph.toolchain.digest.to_hex()
            ),
        ));
    }
    if let Some(exp_lock) = expected_lock_digest
        && &witness.lock_digest != exp_lock
    {
        violations.push(StackViolation::new(
            StackViolationKind::FeatureUnionDigestDrift,
            format!(
                "INT-AS-001 witness lock_digest `{}` != expected lock_digest `{}`",
                witness.lock_digest.to_hex(),
                exp_lock.to_hex()
            ),
        ));
    }

    // 4. INV-RT-1: exactly one runtime package ID per target.
    let cand_ids = &receipt.target_graph.runtime_package_ids;
    if cand_ids.is_empty() {
        violations.push(StackViolation::new(
            StackViolationKind::MissingRuntimePackageId,
            format!(
                "target `{}` resolved 0 runtime package IDs (INV-RT-1 requires exactly 1)",
                receipt.target.0
            ),
        ));
    } else if cand_ids.len() > 1 {
        violations.push(StackViolation::new(
            StackViolationKind::DuplicateRuntimePackageId,
            format!(
                "target `{}` resolved {} runtime package IDs {:?} (INV-RT-1 requires exactly 1)",
                receipt.target.0,
                cand_ids.len(),
                cand_ids
            ),
        ));
    }

    // 5. Full feature union check for `asupersync` + canonical digest parity.
    match canonical_json_digest(&receipt.target_graph.feature_union) {
        Ok(recomputed) if recomputed == receipt.target_graph.feature_union_digest => {}
        Ok(recomputed) => {
            violations.push(StackViolation::new(
                StackViolationKind::FeatureUnionDigestDrift,
                format!(
                    "feature_union_digest `{}` != recomputed `{}`",
                    receipt.target_graph.feature_union_digest.to_hex(),
                    recomputed.to_hex()
                ),
            ));
        }
        Err(e) => {
            violations.push(StackViolation::new(
                StackViolationKind::FeatureUnionDigestDrift,
                format!("failed computing feature_union_digest: {e}"),
            ));
        }
    }
    let asupersync_features = receipt
        .target_graph
        .feature_union
        .get("asupersync")
        .cloned()
        .unwrap_or_default();
    for feat in &asupersync_features {
        if BANNED_ASUPERSYNC_FEATURES.contains(&feat.as_str())
            || !ALLOWED_ASUPERSYNC_SLIM_FEATURES.contains(&feat.as_str())
        {
            violations.push(StackViolation::new(
                StackViolationKind::BannedAsupersyncFeature,
                format!(
                    "disallowed/drifted asupersync feature `{feat}` in target `{}` feature union",
                    receipt.target.0
                ),
            ));
        }
    }
    for req_feat in ["slim-runtime-profile", "process"] {
        if !asupersync_features.iter().any(|f| f == req_feat) {
            violations.push(StackViolation::new(
                StackViolationKind::FeatureUnionDigestDrift,
                format!(
                    "required asupersync feature `{req_feat}` missing from target `{}` feature union",
                    receipt.target.0
                ),
            ));
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

fn is_valid_stable_channel(channel: &str) -> bool {
    if channel == "stable" || channel.starts_with("stable-") {
        return true;
    }
    let parts: Vec<&str> = channel.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn evaluate_target_pair(
    receipts: &[CandidateBuildReceipt],
    witnesses: &[RuntimeWitness],
    require_stable_channel: bool,
    exact_channel: Option<&str>,
    registered_runner_hosts: &[String],
) -> (
    Vec<String>,
    Vec<ReceiptRef>,
    Vec<String>,
    bool,
    Vec<StackViolation>,
) {
    let mut matched_targets = Vec::new();
    let mut matched_witness_ids = Vec::new();
    let mut failures = Vec::new();
    let mut observed_explicit_build_failure = false;
    let mut violations = Vec::new();

    let mut receipt_by_target: BTreeMap<&str, &CandidateBuildReceipt> = BTreeMap::new();
    for rec in receipts {
        if !ALLOWED_CANDIDATE_TARGETS.contains(&rec.target.0.as_str()) {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("unregistered build receipt target `{}`", rec.target.0),
            ));
            continue;
        }
        if receipt_by_target
            .insert(rec.target.0.as_str(), rec)
            .is_some()
        {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("duplicate build receipt for target `{}`", rec.target.0),
            ));
        }
    }
    let mut witness_by_target: BTreeMap<&str, &RuntimeWitness> = BTreeMap::new();
    for w in witnesses {
        if !ALLOWED_CANDIDATE_TARGETS.contains(&w.target.0.as_str()) {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("unregistered RuntimeWitness target `{}`", w.target.0),
            ));
            continue;
        }
        if witness_by_target.insert(w.target.0.as_str(), w).is_some() {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("duplicate RuntimeWitness for target `{}`", w.target.0),
            ));
        }
    }

    // Require consistent profile & runtime package version across both targets.
    let mut observed_profiles = BTreeSet::new();
    let mut observed_runtime_ids = BTreeSet::new();

    for &target in ALLOWED_CANDIDATE_TARGETS {
        let Some(rec) = receipt_by_target.get(target) else {
            let msg = format!("missing native build receipt for `{target}`");
            failures.push(msg.clone());
            violations.push(StackViolation::new(
                StackViolationKind::CandidateBuildPending,
                msg,
            ));
            continue;
        };
        if let Some(exact) = exact_channel
            && rec.toolchain.channel != exact
        {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!(
                    "target `{target}` fallback toolchain channel `{}` != required exact pin `{exact}`",
                    rec.toolchain.channel
                ),
            ));
        }
        if require_stable_channel && !is_valid_stable_channel(&rec.toolchain.channel) {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!(
                    "target `{target}` stable receipt used non-stable channel `{}`",
                    rec.toolchain.channel
                ),
            ));
        }
        match &rec.status {
            CandidateBuildStatus::Succeeded => {}
            CandidateBuildStatus::Failed { reason } => {
                observed_explicit_build_failure = true;
                let msg = format!("{target}: {reason}");
                failures.push(msg.clone());
                violations.push(StackViolation::new(
                    StackViolationKind::CandidateBuildFailed,
                    format!("build failed for `{msg}`"),
                ));
                continue;
            }
            CandidateBuildStatus::PendingRunnerBuild { why } => {
                let msg = format!("{target}: pending ({why})");
                failures.push(msg.clone());
                violations.push(StackViolation::new(
                    StackViolationKind::CandidateBuildPending,
                    format!("build pending for `{msg}`"),
                ));
                continue;
            }
        }

        let Some(wit) = witness_by_target.get(target) else {
            violations.push(StackViolation::new(
                StackViolationKind::CandidateBuildPending,
                format!(
                    "target `{target}` has candidate build receipt without matching INT-AS-001 RuntimeWitness"
                ),
            ));
            continue;
        };

        if let Err(mut v) = verify_candidate_and_witness(rec, wit, None, registered_runner_hosts) {
            violations.append(&mut v);
            continue;
        }

        observed_profiles.insert(rec.profile.clone());
        if let Some(id) = rec.target_graph.runtime_package_ids.first() {
            observed_runtime_ids.insert(id.clone());
        }
        matched_targets.push(target.to_owned());
        matched_witness_ids.push(wit.receipt_id.clone());
    }

    if observed_profiles.len() > 1 {
        violations.push(StackViolation::new(
            StackViolationKind::FeatureUnionDigestDrift,
            format!("mismatched effective profiles across native targets: {observed_profiles:?}"),
        ));
    }
    if observed_runtime_ids.len() > 1 {
        violations.push(StackViolation::new(
            StackViolationKind::DuplicateRuntimePackageId,
            format!(
                "mismatched asupersync package releases across targets: {observed_runtime_ids:?}"
            ),
        ));
    }

    (
        matched_targets,
        matched_witness_ids,
        failures,
        observed_explicit_build_failure,
        violations,
    )
}

/// `<consumer>:<crate>`, the name by which evidence and decisions refer to a row of the lock.
fn row_id_from_record(rec: &StackUseRecord) -> String {
    format!("{}:{}", rec.consumer.0, crate_name_from_record(rec))
}

/// The witness that admits one Consume row and the command it saw, or why the row is not admitted.
///
/// The release and the use come from the live graph of the row's closure: the consumer has to depend on exactly the
/// pinned release, whose package checksum the row records as its source (§35.4). The behaviour comes from a run. For `asupersync` that is a runtime witness that
/// `GATE-SUB-STABLE-01` matched; for any other crate it is the step that the row cites. Either was taken at the
/// `Cargo.lock` of the live graph. That the step's command goes through the crate is the caller's reading of the
/// command, which is why the decision repeats it.
fn row_witness(
    rec: &StackUseRecord,
    live: &[ResolvedGraphInput],
    runtime: &[&RuntimeWitness],
    cited: Option<&ReceiptRef>,
    steps: &BTreeMap<String, StepRecord>,
) -> Result<(ReceiptRef, String), String> {
    let release = rec.pin.commit_or_version.0.trim_start_matches('=');
    let package = format!("{}@{release}", rec.pin.locator.0);
    let graph = live
        .iter()
        .find(|graph| graph.closure == rec.closure)
        .ok_or_else(|| format!("no live graph of the `{}` closure", rec.closure))?;
    let depends = graph.nodes.iter().any(|node| {
        node.source.is_none() && node.name == rec.consumer.0 && node.dependencies.contains(&package)
    });
    if !depends {
        return Err(format!(
            "`{}` does not depend on `{package}` in the live graph",
            rec.consumer.0
        ));
    }
    let resolved = graph.nodes.iter().find(|node| node.id == package);
    let checksum = resolved.and_then(|node| node.checksum);
    if checksum != Some(rec.source_digest) {
        return Err(format!(
            "its source digest `{}` is not the checksum of `{package}` in the live Cargo.lock",
            rec.source_digest
        ));
    }
    if crate_name_from_record(rec) == "asupersync" {
        return runtime
            .iter()
            .find(|w| {
                w.lock_digest == graph.lock_digest && w.runtime_package_ids.contains(&package)
            })
            .map(|w| (w.receipt_id.clone(), w.command.clone()))
            .ok_or_else(|| {
                "GATE-SUB-STABLE-01 matched no runtime witness at the live Cargo.lock".to_owned()
            });
    }
    let cited = cited.ok_or_else(|| "no step is cited as its behavior witness".to_owned())?;
    let step = steps.get(&cited.0).ok_or_else(|| {
        format!(
            "`{}` is not a step that `e2e-log run` observed to succeed",
            cited.0
        )
    })?;
    // `e2e-log run` hashes the files named as inputs before it starts the command.
    let lock = graph.lock_digest.to_hex();
    let read_lock = step
        .detail
        .get("observation")
        .and_then(|seen| seen.get("input_digests")?.as_object())
        .is_some_and(|inputs| inputs.values().any(|d| d.as_str() == Some(lock.as_str())));
    if !read_lock {
        return Err(format!(
            "step `{}` does not name the live Cargo.lock of the `{}` closure as an input",
            step.step, rec.closure
        ));
    }
    Ok((cited.clone(), step.command.clone()))
}

/// Evaluate `GATE-SUB-STABLE-01` and `GATE-STACK-USE-01` (`BD-066`) from candidate build receipts,
/// `INT-AS-001` `RuntimeWitness`es, optional `ADJ-P-2` nightly fallback evidence, the steps that
/// Consume rows cite, and `live`: the graphs extracted from the tree under judgement, one for each
/// closure that the lock names. A row whose closure has no graph is not admitted.
pub fn evaluate_live_stack_admission(
    input: &LiveStackAdmissionInput,
    live: &[ResolvedGraphInput],
) -> LiveStackAdmissionReport {
    // --- Stage 1: GATE-SUB-STABLE-01 ---
    let (
        stable_targets,
        stable_witness_ids,
        stable_failures,
        stable_explicitly_failed,
        stable_violations,
    ) = evaluate_target_pair(
        &input.stable_receipts,
        &input.stable_witnesses,
        true,
        None,
        &input.registered_runner_hosts,
    );

    let stable_passed =
        stable_targets.len() == ALLOWED_CANDIDATE_TARGETS.len() && stable_violations.is_empty();

    let (selected_path, matched_targets, matched_witness_ids, sub_violations) = if stable_passed {
        (
            SelectedToolchainPath::Stable2Of2,
            stable_targets,
            stable_witness_ids,
            Vec::new(),
        )
    } else if stable_explicitly_failed && !input.nightly_fallback_receipts.is_empty() {
        // ADJ-P-2 nightly fallback: ONLY allowed when a stable build actually ran and FAILED
        // (never when stable receipts were skipped/pending!), AND 2/2 native receipts succeed on
        // exact `nightly-2026-08-31` with same profile & INT-AS-001 witnesses!
        let (n_targets, n_witnesses, _n_failures, _n_failed, mut n_violations) =
            evaluate_target_pair(
                &input.nightly_fallback_receipts,
                &input.nightly_fallback_witnesses,
                false,
                Some(FALLBACK_NIGHTLY_CHANNEL),
                &input.registered_runner_hosts,
            );
        if n_targets.len() == ALLOWED_CANDIDATE_TARGETS.len() && n_violations.is_empty() {
            (
                SelectedToolchainPath::NightlyFallbackAdjP2 {
                    nightly_channel: FALLBACK_NIGHTLY_CHANNEL.to_owned(),
                    retained_stable_failures: stable_failures,
                },
                n_targets,
                n_witnesses,
                Vec::new(),
            )
        } else {
            let mut all_v = stable_violations;
            all_v.append(&mut n_violations);
            (
                SelectedToolchainPath::Unmet {
                    retained_stable_failures: stable_failures,
                },
                n_targets,
                n_witnesses,
                all_v,
            )
        }
    } else {
        (
            SelectedToolchainPath::Unmet {
                retained_stable_failures: stable_failures,
            },
            stable_targets,
            stable_witness_ids,
            stable_violations,
        )
    };

    let sub_ok = matches!(
        selected_path,
        SelectedToolchainPath::Stable2Of2 | SelectedToolchainPath::NightlyFallbackAdjP2 { .. }
    ) && sub_violations.is_empty();

    let sub_evidence =
        canonical_json_digest(&(&selected_path, &matched_targets, &matched_witness_ids))
            .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.bd066.sub_stable", b""));
    let gate_sub_stable_01 = StableBuildGateRecord {
        gate: "GATE-SUB-STABLE-01".to_owned(),
        selected_path,
        matched_targets,
        matched_witness_ids,
        verdict: if sub_ok {
            ProducerVerdict::PassSelfVerified {
                evidence: sub_evidence,
            }
        } else {
            ProducerVerdict::Fail {
                refusal_code: REFUSAL_STACK_USE_FAILED.to_owned(),
                exit_code: EXIT_VERIFY_FAILURE,
            }
        },
        refusal_code: (!sub_ok).then(|| REFUSAL_STACK_USE_FAILED.to_owned()),
        exit_code: if sub_ok { EXIT_OK } else { EXIT_VERIFY_FAILURE },
        next_action: (!sub_ok).then(|| NEXT_ACTION_STACK_USE_FAILED.to_owned()),
        violations: sub_violations,
    };

    // --- Stage 2: GATE-STACK-USE-01 ---
    let lock_digest = canonical_json_digest(&input.lock)
        .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.bd066.lock", b""));
    let mut stack_violations = Vec::new();
    let known_rows: BTreeSet<String> = input
        .lock
        .records
        .iter()
        .filter(|rec| rec.posture == Posture::Consume)
        .map(row_id_from_record)
        .collect();
    let mut evidence_by_row: BTreeMap<&str, &ConsumeRowEvidence> = BTreeMap::new();
    for ev in &input.row_evidence {
        if !known_rows.contains(&ev.row_id) {
            stack_violations.push(StackViolation::new(
                StackViolationKind::InvalidRowEvidence,
                format!("the lock has no Consume row `{}`", ev.row_id),
            ));
        } else if evidence_by_row.insert(&ev.row_id, ev).is_some() {
            stack_violations.push(StackViolation::new(
                StackViolationKind::InvalidRowEvidence,
                format!("duplicate ConsumeRowEvidence entry for row `{}`", ev.row_id),
            ));
        }
    }
    let mut steps: BTreeMap<String, StepRecord> = BTreeMap::new();
    for (index, log) in input.step_logs.iter().enumerate() {
        match observed_records(log) {
            Ok(records) => steps.extend(
                records
                    .into_iter()
                    .filter(|(step, _)| {
                        step.exit_code == ExitCode::Ok && step.refusal_code.is_none()
                    })
                    .map(|(step, digest)| (format!("step:{digest}"), step)),
            ),
            Err(why) => stack_violations.push(StackViolation::new(
                StackViolationKind::InvalidRowEvidence,
                format!("step log {index}: {why}"),
            )),
        }
    }
    let runtime: Vec<&RuntimeWitness> = input
        .stable_witnesses
        .iter()
        .chain(&input.nightly_fallback_witnesses)
        .filter(|w| {
            sub_ok
                && gate_sub_stable_01
                    .matched_witness_ids
                    .contains(&w.receipt_id)
        })
        .collect();

    let mut admitted_lock = input.lock.clone();
    let mut decisions = Vec::new();
    let mut narrow_scope_active = false;
    let mut required_blocked = false;

    for (idx, rec) in admitted_lock.records.iter_mut().enumerate() {
        if rec.posture != Posture::Consume {
            continue;
        }
        let crate_name = crate_name_from_record(rec);
        let row_id = row_id_from_record(rec);
        let judged_class = expected_m0_consume_class(&crate_name, rec.fallback.row_class);

        if rec.fallback.row_class != judged_class {
            stack_violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!(
                    "row `{row_id}` declares row_class `{:?}` but §35.7 requires `{:?}`",
                    rec.fallback.row_class, judged_class
                ),
            ));
        }

        // §35.4 DESIGN: every M0 row is judged with `plan_evidence_bundle: None`.
        if rec.plan_evidence_bundle.is_some() {
            stack_violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!(
                    "M0 row `{row_id}` must keep plan_evidence_bundle = None until GATE-VERIFY-04"
                ),
            ));
        }

        let evidence = evidence_by_row.get(row_id.as_str()).copied();
        // An unreachable pin (INV-SUB-4) fails the gate whatever the class of its row.
        let pin = check_m0_pin_reachability(&rec.pin);
        let pin_reachable = pin.is_ok();
        let witness = match pin {
            Ok(()) => {
                let cited = evidence.and_then(|e| e.behavior_witness.as_ref());
                row_witness(rec, live, &runtime, cited, &steps)
            }
            Err(violation) => {
                let reason = violation.detail.clone();
                stack_violations.push(violation);
                Err(reason)
            }
        };
        rec.admission_witness = witness.as_ref().ok().map(|(id, _)| id.clone());
        let state = match witness {
            Ok((admission_witness, command)) => RowAdmissionState::Admitted {
                admission_witness,
                command,
            },
            Err(reason) => {
                // KILL-SUB-RUNTIME: a std supervisor that was seen to work carries the scope of `asupersync`.
                let std_supervisor = evidence
                    .and_then(|e| e.kill_sub_runtime_std_witness.as_ref())
                    .filter(|_| pin_reachable && crate_name == "asupersync")
                    .filter(|id| steps.contains_key(&id.0));
                if judged_class == RowClass::Optional || std_supervisor.is_some() {
                    narrow_scope_active = true;
                    RowAdmissionState::CandidateNarrowedScope {
                        reason: match std_supervisor {
                            Some(id) => {
                                format!("{reason}; KILL-SUB-RUNTIME std supervision `{}`", id.0)
                            }
                            None => reason,
                        },
                        narrower_scope: rec.fallback.fallback.clone(),
                    }
                } else {
                    required_blocked = true;
                    if pin_reachable {
                        stack_violations.push(StackViolation::new(
                            StackViolationKind::CandidateBuildPending,
                            format!("required row `{row_id}`: {reason}"),
                        ));
                    }
                    RowAdmissionState::BlockedRequired {
                        reason,
                        refusal_code: REFUSAL_STACK_USE_FAILED.to_owned(),
                    }
                }
            }
        };

        decisions.push(RowAdmissionDecision {
            row_index: idx,
            row_id,
            consumer: rec.consumer.clone(),
            crate_name,
            closure: rec.closure,
            judged_class,
            plan_evidence_bundle: rec.plan_evidence_bundle,
            state,
        });
    }

    let stack_ok = !required_blocked && stack_violations.is_empty();
    let stack_evidence = canonical_json_digest(&(&lock_digest, &decisions))
        .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.bd066.stack_use", b""));
    let gate_stack_use_01 = StackUseGateRecord {
        gate: "GATE-STACK-USE-01".to_owned(),
        lock_digest,
        archive_check_gate: ARCHIVE_DIGEST_CHECK_GATE.to_owned(),
        row_classification_authority: M0_ROW_CLASSIFICATION_RULE.to_owned(),
        decisions,
        admitted_lock,
        narrow_scope_active,
        verdict: if stack_ok {
            ProducerVerdict::PassSelfVerified {
                evidence: stack_evidence,
            }
        } else {
            ProducerVerdict::Fail {
                refusal_code: REFUSAL_STACK_USE_FAILED.to_owned(),
                exit_code: EXIT_VERIFY_FAILURE,
            }
        },
        refusal_code: (!stack_ok).then(|| REFUSAL_STACK_USE_FAILED.to_owned()),
        exit_code: if stack_ok {
            EXIT_OK
        } else {
            EXIT_VERIFY_FAILURE
        },
        next_action: (!stack_ok).then(|| NEXT_ACTION_STACK_USE_FAILED.to_owned()),
        violations: stack_violations,
    };

    let combined_exit =
        if gate_sub_stable_01.exit_code == EXIT_OK && gate_stack_use_01.exit_code == EXIT_OK {
            EXIT_OK
        } else {
            EXIT_VERIFY_FAILURE
        };

    LiveStackAdmissionReport {
        gate_sub_stable_01,
        gate_stack_use_01,
        exit_code: combined_exit,
    }
}

/// `§35.4` reopening check: returns the exact row indices whose source, pin, graph, feature,
/// build, licence, protocol (`use_scope`), posture, closure, or targets changed between `prev`
/// and `next`, proving a single-field mutation reopens ONLY the affected row.
pub fn reopened_rows_on_lock_change(prev: &StackLockFile, next: &StackLockFile) -> Vec<usize> {
    let max_len = prev.records.len().max(next.records.len());
    let mut reopened = Vec::new();
    for i in 0..max_len {
        match (prev.records.get(i), next.records.get(i)) {
            (Some(a), Some(b)) => {
                let changed = a.consumer != b.consumer
                    || a.posture != b.posture
                    || a.closure != b.closure
                    || a.pin != b.pin
                    || a.source_digest != b.source_digest
                    || a.licence_digest != b.licence_digest
                    || a.use_scope != b.use_scope
                    || a.targets != b.targets
                    || a.call_site != b.call_site
                    || a.fallback != b.fallback;
                if changed {
                    reopened.push(i);
                }
            }
            _ => reopened.push(i),
        }
    }
    reopened
}
