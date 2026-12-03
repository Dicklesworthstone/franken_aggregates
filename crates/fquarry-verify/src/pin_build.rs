//! Pin-build conformance harness (`BD-015`, `GATE-VERIFY-03`, `ADR-VERIFY-03`, `INV-VERIFY-4`).
//!
//! Enforces:
//! - Conformance verdicts against sibling repos (`franken_accounting`, `FrankenSim`,
//!   `franken_mining`, `franken_networkx`) come ONLY from exact pinned builds (`40-hex` commit)
//!   with recorded binary digests (`CheckedAtPinnedSource`).
//! - Working-tree or mismatched binaries (e.g. `franken_accounting/target/debug/fa`) are marked
//!   `Ineligible::UnpinnedBuild` (`UNPINNED`) and never count toward a gate.
//! - Resolution order: local sibling exact commit OR verified remote -> bundled archive
//!   (`SourcePin.archive_bundle`, verified BLAKE3 digest) -> NEVER current `HEAD`.
//! - Typed refusal mapping: `FQUARRY-REF-530` (exit 8) pin/feature/runtime mismatch,
//!   `FQUARRY-REF-531` (exit 4) optional worker/oracle unavailable before dispatch,
//!   `FQUARRY-REF-532` (exit 5) pre-effect spawn/IO/deadline/cancel abort,
//!   `FQUARRY-REF-507` (exit 8) missing/invalid worker receipt (never synthetic OK).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::{NextAction, ScopeKind};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{OutputDigest, PinnedInput, RunnerKind, VERIFY_BUDGET};
use crate::gates::verdict::{Ineligibility, VerifyFailure};
use crate::known_answers::blake3_wire_digest;
use crate::plan_evidence::{
    EvidenceStatus, Posture, SourcePin, StackUseRecord, is_valid_full_commit_hex,
};

/// Full 40-hex pinned commit for `franken_accounting` (`fa --json`, Worker posture, §39).
pub const FA_PIN_COMMIT: &str = "455fd0fd5f3a4b512f54685e96249924362e4385";
/// Full 40-hex diverged manifest-capable FA commit on `origin/main` (NOT admitted at M0!).
pub const FA_DIVERGED_MANIFEST_COMMIT: &str = "f32c64a610fc1a3ab19f950d4f98057927ee29f9";
/// Full 40-hex pinned commit for `FrankenSim` (`xtask matdb-pack`, Oracle posture, §37).
pub const FRANKENSIM_PIN_COMMIT: &str = "1db0c116997d5a8fcbd06483c1ecb48b9de44578";
/// Full 40-hex pinned commit for `franken_mining` (Lift & Pattern, App. F.1).
pub const FRANKEN_MINING_PIN_COMMIT: &str = "f3134cb295a874e7118b36f50a57fecc2605e91e";
/// Full 40-hex pinned commit for `franken_networkx` simplex lift (App. F.1).
pub const FRANKEN_NETWORKX_PIN_COMMIT: &str = "16d42659c99c5dca6112ca64de8dd6a3c0365a6f";

/// Fixed M0 cut identifier for `GATE-VERIFY-03`.
pub const GATE_VERIFY_03_M0_CUT: &str = "cut.m0.gate_verify_03.v1";

/// Refusal codes from §35.6 & §39.6.
pub const FQUARRY_REF_507: &str = "FQUARRY-REF-507";
pub const FQUARRY_REF_530: &str = "FQUARRY-REF-530";
pub const FQUARRY_REF_531: &str = "FQUARRY-REF-531";
pub const FQUARRY_REF_532: &str = "FQUARRY-REF-532";

/// Typed refusal returned by pin resolution, feature-union check, or worker dispatch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinConformanceRefusal {
    pub code: String,
    pub exit_code: u8,
    pub message: String,
    pub next_actions: Vec<NextAction>,
}

impl PinConformanceRefusal {
    pub fn doctor(code: &str, exit_code: u8, msg: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            exit_code,
            message: msg.into(),
            next_actions: vec![NextAction {
                argv: vec!["fquarry".into(), "doctor".into(), "--json".into()],
                requires: ScopeKind::ScopedRead,
            }],
        }
    }
}

/// Concrete source from which a pinned commit was resolved (never current `HEAD`!).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PinResolutionSource {
    /// Exact 40-hex commit verified present in a local sibling git object database.
    LocalSiblingCommit { commit: String },
    /// Exact 40-hex commit verified reachable on a remote locator.
    VerifiedRemote { locator: String, commit: String },
    /// Exact archive verified against `SourcePin.archive_bundle` BLAKE3-256 digest (`OPEN-PROG-3`).
    BundledArchive {
        commit: String,
        archive_digest: WireDigest,
    },
}

/// Availability probe supplied to [`resolve_source_pin`] (abstracted for clean-host & unit tests).
#[derive(Clone, Debug, Default)]
pub struct PinResolutionContext {
    /// Set of local sibling git commits confirmed via `git cat-file -t <40-hex> == commit`.
    pub verified_local_commits: BTreeMap<String, String>,
    /// Set of verified remote commits (`commit -> locator`).
    pub verified_remote_commits: BTreeMap<String, String>,
    /// Available archive blobs on disk / in bundle (`expected_digest -> actual_archive_bytes_digest`).
    pub available_archives: BTreeMap<WireDigest, WireDigest>,
}

impl PinResolutionContext {
    /// Read-only probe of a local sibling git repository for a single exact 40-hex commit
    /// (`git -C <repo> cat-file -t <commit>`). Never checks out, edits, or falls back to HEAD!
    pub fn probe_local_sibling_commit(&mut self, repo_dir: &Path, commit: &str) -> bool {
        if !is_valid_full_commit_hex(commit) || !repo_dir.is_dir() {
            return false;
        }
        let Ok(out) = Command::new("git")
            .arg("-C")
            .arg(repo_dir)
            .arg("cat-file")
            .arg("-t")
            .arg(commit)
            .output()
        else {
            return false;
        };
        if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "commit" {
            self.verified_local_commits
                .insert(commit.to_owned(), repo_dir.display().to_string());
            return true;
        }
        false
    }

    /// Register a local archive file by computing its exact BLAKE3-256 digest.
    pub fn register_archive_file(&mut self, expected: WireDigest, path: &Path) -> Result<(), String> {
        let bytes = fs::read(path).map_err(|e| format!("cannot read archive `{}`: {e}", path.display()))?;
        let actual = blake3_wire_digest(&bytes);
        self.available_archives.insert(expected, actual);
        Ok(())
    }
}

/// Resolve a `SourcePin` in strict order:
/// 1. Exact 40-hex commit in local sibling repository (`verified_local_commits`);
/// 2. Verified remote locator (`verified_remote_commits`);
/// 3. Bundled archive (`SourcePin.archive_bundle`) whose digest matches exactly;
/// 4. NEVER fall back to `HEAD` — missing local commit + missing/mismatched archive refuses
///    `FQUARRY-REF-530` (exit 8)!
pub fn resolve_source_pin(
    pin: &SourcePin,
    ctx: &PinResolutionContext,
) -> Result<PinResolutionSource, PinConformanceRefusal> {
    if let Err(err) = pin.validate() {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("invalid SourcePin: {err}"),
        ));
    }
    if !is_valid_full_commit_hex(&pin.commit_or_version) {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "sibling conformance pin `{}` must be a full 40-hex commit ID (never short hash or HEAD)",
                pin.commit_or_version
            ),
        ));
    }
    let commit = &pin.commit_or_version;

    // Step 1: exact pinned local sibling commit (never HEAD!).
    if ctx.verified_local_commits.contains_key(commit) {
        return Ok(PinResolutionSource::LocalSiblingCommit {
            commit: commit.clone(),
        });
    }

    // Step 2: verified remote locator.
    if let Some(loc) = ctx.verified_remote_commits.get(commit) {
        return Ok(PinResolutionSource::VerifiedRemote {
            locator: loc.clone(),
            commit: commit.clone(),
        });
    }

    // Step 3: bundled archive (OPEN-PROG-3), checking exact BLAKE3 digest!
    if let Some(ref expected_archive) = pin.archive_bundle {
        match ctx.available_archives.get(expected_archive) {
            Some(actual) if actual == expected_archive => {
                return Ok(PinResolutionSource::BundledArchive {
                    commit: commit.clone(),
                    archive_digest: expected_archive.clone(),
                });
            }
            Some(actual) => {
                return Err(PinConformanceRefusal::doctor(
                    FQUARRY_REF_530,
                    8,
                    format!(
                        "bundled archive digest mismatch for commit `{commit}`: expected {expected_archive}, got {actual}"
                    ),
                ));
            }
            None => {
                return Err(PinConformanceRefusal::doctor(
                    FQUARRY_REF_530,
                    8,
                    format!(
                        "bundled archive {expected_archive} for commit `{commit}` is missing; unresolved pin never falls back to HEAD"
                    ),
                ));
            }
        }
    }

    // Step 4: unresolved — NEVER substitute HEAD!
    Err(PinConformanceRefusal::doctor(
        FQUARRY_REF_530,
        8,
        format!(
            "commit `{commit}` is absent from local sibling, remote, and archive_bundle; unresolved pin never substitutes HEAD"
        ),
    ))
}

/// Recorded pinned build entry bound into a bundle's `PinSet` (`GATE-VERIFY-03`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedBuildRecord {
    pub component: String,
    pub posture: Posture,
    pub pin: SourcePin,
    pub binary_digest: WireDigest,
    pub features: Vec<String>,
    pub target_triple: String,
    pub toolchain: String,
    pub runner_kind: RunnerKind,
    pub runner_host: String,
    pub control_roster_digest: WireDigest,
}

/// Result of checking a conformance execution against its recorded `PinnedBuildRecord`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConformanceEligibility {
    Eligible {
        component: String,
        commit: String,
        binary_digest: WireDigest,
    },
    Ineligible {
        reason: Ineligibility,
    },
    Refused {
        refusal: PinConformanceRefusal,
    },
}

/// Check conformance eligibility (`ADR-VERIFY-03`, `INV-VERIFY-4`, `GATE-VERIFY-03`):
/// - Any `SourcePin` whose `EvidenceStatus` is not `CheckedAtPinnedSource` (e.g.
///   `ObservedWorkingTree` or `NotReproducedHere`) -> `Ineligible::UnpinnedBuild`.
/// - Executable digest mismatch vs recorded pinned binary -> `Ineligible::UnpinnedBuild`
///   (`UNPINNED`, never counts toward a gate!).
/// - Feature-union or runtime-witness mismatch on a pinned build -> `Refused(FQUARRY-REF-530, exit 8)`.
pub fn evaluate_conformance_eligibility(
    recorded: &PinnedBuildRecord,
    observed_executable_digest: &WireDigest,
    observed_features: &[String],
    runtime_witness_valid: bool,
) -> ConformanceEligibility {
    if !recorded.pin.evidence_status.is_pinned_conformance_eligible() {
        return ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild {
                detail: format!(
                    "component `{}` pin has non-pinned EvidenceStatus `{}` (UNPINNED)",
                    recorded.component,
                    recorded.pin.evidence_status.variant_name()
                ),
            },
        };
    }
    if !is_valid_full_commit_hex(&recorded.pin.commit_or_version) {
        return ConformanceEligibility::Refused {
            refusal: PinConformanceRefusal::doctor(
                FQUARRY_REF_530,
                8,
                format!(
                    "component `{}` commit `{}` is not a full 40-hex commit ID",
                    recorded.component, recorded.pin.commit_or_version
                ),
            ),
        };
    }
    if observed_executable_digest != &recorded.binary_digest {
        return ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild {
                detail: format!(
                    "UNPINNED executable for `{}`: observed binary digest {} != pinned build digest {} (ADR-VERIFY-03)",
                    recorded.component, observed_executable_digest, recorded.binary_digest
                ),
            },
        };
    }
    if recorded.features.iter().any(|f| f.trim().is_empty())
        || observed_features.iter().any(|f| f.trim().is_empty())
    {
        return ConformanceEligibility::Refused {
            refusal: PinConformanceRefusal::doctor(
                FQUARRY_REF_530,
                8,
                format!(
                    "empty or whitespace feature name in feature union for `{}`",
                    recorded.component
                ),
            ),
        };
    }
    let exp_f: BTreeSet<&str> = recorded.features.iter().map(String::as_str).collect();
    let obs_f: BTreeSet<&str> = observed_features.iter().map(String::as_str).collect();
    if exp_f != obs_f {
        return ConformanceEligibility::Refused {
            refusal: PinConformanceRefusal::doctor(
                FQUARRY_REF_530,
                8,
                format!(
                    "feature-union mismatch on pinned build `{}`: expected {:?}, observed {:?}",
                    recorded.component, exp_f, obs_f
                ),
            ),
        };
    }
    if !runtime_witness_valid {
        return ConformanceEligibility::Refused {
            refusal: PinConformanceRefusal::doctor(
                FQUARRY_REF_530,
                8,
                format!(
                    "runtime witness verification failed on pinned build `{}`",
                    recorded.component
                ),
            ),
        };
    }
    ConformanceEligibility::Eligible {
        component: recorded.component.clone(),
        commit: recorded.pin.commit_or_version.clone(),
        binary_digest: recorded.binary_digest.clone(),
    }
}

/// Worker/Oracle invocation outcome classification (`§35.6`, `BD-015`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum WorkerInvocationState {
    /// Worker completed and returned a verified receipt digest.
    VerifiedReceipt { receipt_digest: WireDigest },
    /// Worker exited 0 but omitted or corrupted its receipt -> NEVER synthetic OK (`FQUARRY-REF-507`, exit 8)!
    MissingReceipt,
    /// Optional oracle or worker unavailable before dispatch (`FQUARRY-REF-531`, exit 4).
    OptionalUnavailableBeforeDispatch { detail: String },
    /// Spawn, I/O, deadline, or cancellation abort proven before possible effect (`FQUARRY-REF-532`, exit 5).
    PreEffectAbort { detail: String },
}

/// Map a supervised worker/oracle outcome to either a verified receipt digest or its exact
/// §35.6 / §39.6 typed refusal (never synthesizing an OK envelope on a missing receipt!).
pub fn check_worker_invocation(
    state: &WorkerInvocationState,
) -> Result<WireDigest, PinConformanceRefusal> {
    match state {
        WorkerInvocationState::VerifiedReceipt { receipt_digest } => Ok(receipt_digest.clone()),
        WorkerInvocationState::MissingReceipt => Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_507,
            8,
            "worker returned without a verified receipt; missing worker receipt never becomes a synthetic OK envelope",
        )),
        WorkerInvocationState::OptionalUnavailableBeforeDispatch { detail } => Err(
            PinConformanceRefusal::doctor(FQUARRY_REF_531, 4, detail.clone()),
        ),
        WorkerInvocationState::PreEffectAbort { detail } => Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_532,
            5,
            detail.clone(),
        )),
    }
}

/// Canonical M0 pinned positive + unpinned negative control fixture for `GATE-VERIFY-03`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateVerify03M0Fixtures {
    pub fa_pinned: PinnedBuildRecord,
    pub frankensim_pinned: PinnedBuildRecord,
    pub unpinned_working_tree_fa_digest: WireDigest,
}

/// Build the deterministic M0 `GATE-VERIFY-03` registered control fixture set (FA Worker at
/// `455fd0fd...`, FrankenSim Oracle at `1db0c116...`, and working-tree `fa` UNPINNED negative).
pub fn m0_gate_verify_03_fixtures() -> GateVerify03M0Fixtures {
    let fa_archive = blake3_wire_digest(b"fquarry.archive.fa.455fd0fd5f3a4b512f54685e96249924362e4385");
    let fsim_archive = blake3_wire_digest(b"fquarry.archive.frankensim.1db0c116997d5a8fcbd06483c1ecb48b9de44578");
    let fa_bin = blake3_wire_digest(b"fquarry.pinned-binary.fa.455fd0fd5f3a4b512f54685e96249924362e4385.x86_64-unknown-linux-gnu");
    let fsim_bin = blake3_wire_digest(b"fquarry.pinned-binary.frankensim-matdb-pack.1db0c116997d5a8fcbd06483c1ecb48b9de44578.x86_64-unknown-linux-gnu");
    let unpinned_fa_bin = blake3_wire_digest(b"fquarry.working-tree-unpinned.franken_accounting/target/debug/fa");

    let fa_pinned = PinnedBuildRecord {
        component: "franken_accounting".into(),
        posture: Posture::Worker,
        pin: SourcePin {
            locator: "local-unpushed://franken_accounting".into(),
            commit_or_version: FA_PIN_COMMIT.into(),
            archive_bundle: Some(fa_archive.clone()),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FA_PIN_COMMIT.into(),
                archive: Some(fa_archive),
            },
        },
        binary_digest: fa_bin,
        features: vec!["default".into()],
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: "ts1".into(),
        control_roster_digest: blake3_wire_digest(b"gate-verify-03.fa-worker-controls.v1"),
    };
    let frankensim_pinned = PinnedBuildRecord {
        component: "FrankenSim".into(),
        posture: Posture::Oracle,
        pin: SourcePin {
            locator: "https://github.com/Dicklesworthstone/frankensim.git".into(),
            commit_or_version: FRANKENSIM_PIN_COMMIT.into(),
            archive_bundle: Some(fsim_archive.clone()),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FRANKENSIM_PIN_COMMIT.into(),
                archive: Some(fsim_archive),
            },
        },
        binary_digest: fsim_bin,
        features: vec!["matdb-pack-v13".into()],
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: "ts1".into(),
        control_roster_digest: blake3_wire_digest(b"gate-verify-03.frankensim-oracle-controls.v1"),
    };
    GateVerify03M0Fixtures {
        fa_pinned,
        frankensim_pinned,
        unpinned_working_tree_fa_digest: unpinned_fa_bin,
    }
}

/// Canonical digest of the M0 `GATE-VERIFY-03` registered fixture roster.
pub fn gate_verify_03_m0_roster_digest() -> WireDigest {
    let fx = m0_gate_verify_03_fixtures();
    let jcs = to_jcs_bytes(&fx, VERIFY_BUDGET).expect("canonical gate-verify-03 fixtures");
    blake3_wire_digest(&jcs)
}

/// Independent deterministic rerun of `GATE-VERIFY-03` M0 wired into `fquarry-verify bundle`.
pub fn rerun_gate_verify_03_m0_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                if mode.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (missing value)".into(),
                    });
                };
                mode = Some(v.as_str());
                i += 2;
            }
            "--cut" => {
                if cut.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (missing value)".into(),
                    });
                };
                cut = Some(v.as_str());
                i += 2;
            }
            other => {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: format!("unrecognized GATE-VERIFY-03 M0 arg `{other}`"),
                });
            }
        }
    }
    if mode != Some("gate-verify-03-m0-v1") || cut != Some(GATE_VERIFY_03_M0_CUT) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-VERIFY-03 M0 mode `{mode:?}` or cut `{cut:?}`"),
        });
    }
    let expected = gate_verify_03_m0_roster_digest();
    let mut roster_matches = 0usize;
    for inp in inputs {
        if inp.name == "gate_verify_03_roster" {
            if inp.digest != expected {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: "mismatched `gate_verify_03_roster` pinned input digest".into(),
                });
            }
            roster_matches += 1;
        }
    }
    if roster_matches != 1 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("expected exactly 1 `gate_verify_03_roster` input, got {roster_matches}"),
        });
    }

    let fx = m0_gate_verify_03_fixtures();
    let fa_pos = evaluate_conformance_eligibility(
        &fx.fa_pinned,
        &fx.fa_pinned.binary_digest,
        &fx.fa_pinned.features,
        true,
    );
    let fsim_pos = evaluate_conformance_eligibility(
        &fx.frankensim_pinned,
        &fx.frankensim_pinned.binary_digest,
        &fx.frankensim_pinned.features,
        true,
    );
    let fa_unpinned_neg = evaluate_conformance_eligibility(
        &fx.fa_pinned,
        &fx.unpinned_working_tree_fa_digest,
        &fx.fa_pinned.features,
        true,
    );
    let feat_mismatch_neg = evaluate_conformance_eligibility(
        &fx.frankensim_pinned,
        &fx.frankensim_pinned.binary_digest,
        &["unexpected-feature".into()],
        true,
    );

    if !matches!(fa_pos, ConformanceEligibility::Eligible { .. })
        || !matches!(fsim_pos, ConformanceEligibility::Eligible { .. })
        || !matches!(
            fa_unpinned_neg,
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild { .. }
            }
        )
        || !matches!(
            feat_mismatch_neg,
            ConformanceEligibility::Refused { ref refusal } if refusal.code == FQUARRY_REF_530 && refusal.exit_code == 8
        )
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "GATE-VERIFY-03 M0 positive or negative controls failed".into(),
        });
    }

    let digest_of = |v: &ConformanceEligibility| -> WireDigest {
        blake3_wire_digest(&to_jcs_bytes(v, VERIFY_BUDGET).expect("jcs"))
    };
    Ok(vec![
        OutputDigest {
            name: "fa_pinned_positive".into(),
            digest: digest_of(&fa_pos),
        },
        OutputDigest {
            name: "frankensim_pinned_positive".into(),
            digest: digest_of(&fsim_pos),
        },
        OutputDigest {
            name: "fa_unpinned_working_tree_negative".into(),
            digest: digest_of(&fa_unpinned_neg),
        },
        OutputDigest {
            name: "feature_union_mismatch_negative".into(),
            digest: digest_of(&feat_mismatch_neg),
        },
    ])
}

/// Check that a `StackUseRecord` satisfies M0 pin resolution rules (`plan_evidence_bundle == None`,
/// never resolves via HEAD).
pub fn verify_m0_stack_use_record(record: &StackUseRecord) -> Result<(), PinConformanceRefusal> {
    if record.plan_evidence_bundle.is_some() {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "M0 StackUseRecord `{}` must keep plan_evidence_bundle = None until BD-057",
                record.consumer
            ),
        ));
    }
    record.pin.validate().map_err(|e| {
        PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("StackUseRecord `{}` pin invalid: {e}", record.consumer),
        )
    })
}
