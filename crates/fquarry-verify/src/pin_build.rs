//! Pin-build conformance harness (`BD-015`, `GATE-VERIFY-03`, `ADR-VERIFY-03`, `INV-VERIFY-4`).
//!
//! Enforces:
//! - Conformance verdicts against sibling repos (`franken_accounting`, `FrankenSim`,
//!   `franken_mining`, `franken_networkx`) come ONLY from exact pinned builds (`40-hex` commit)
//!   whose actual executable bytes on disk were hashed with BLAKE3-256 (`CheckedAtPinnedSource`).
//! - Never hashes ASCII label strings as archive or binary digests and never fabricates a runner
//!   host. When a pinned build is unavailable on the current host, reports honest
//!   `EvidenceStatus::NotReproducedHere` and `Ineligibility::UnpinnedBuild` (`UNPINNED`).
//! - Working-tree or mismatched binaries (e.g. `franken_accounting/target/debug/fa`) are marked
//!   `Ineligibility::UnpinnedBuild` (`UNPINNED`) and never count toward a gate.
//! - Resolution order: local sibling exact commit OR verified remote -> bundled archive
//!   (`SourcePin.archive_bundle`, verified BLAKE3 digest) -> NEVER current `HEAD`.
//! - Typed refusal mapping: `FQUARRY-REF-530` (exit 8) pin/feature/target/runtime mismatch,
//!   `FQUARRY-REF-531` (exit 4) optional worker/oracle unavailable before dispatch,
//!   `FQUARRY-REF-532` (exit 5) pre-effect spawn/IO/deadline/cancel abort,
//!   `FQUARRY-REF-507` (exit 8) missing/invalid worker receipt (never synthetic OK).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::{NextAction, ScopeKind};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    FixtureProvenance, OutputDigest, PinnedInput, RunnerKind, VERIFY_BUDGET,
};
use crate::gates::verdict::{Ineligibility, VerifyFailure};
use crate::known_answers::blake3_wire_digest;
use crate::plan_evidence::{
    EvidenceStatus, Posture, SourcePin, StackUseRecord, is_valid_full_commit_hex,
};

/// Gate identifier for `BD-015` (`GATE-VERIFY-03`).
pub const GATE_VERIFY_03_ID: &str = "GATE-VERIFY-03";
/// Preregistered BD-017 step-roster identifier for `BD-015` M0.
pub const GATE_VERIFY_03_M0_ROSTER_ID: &str = "bd-015.gate-verify-03.m0.v1";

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

/// Explicit all-zero sentinel digest used ONLY for unbuilt/unreproduced component descriptors.
/// Never a hash of an ASCII label string; rejected unconditionally as `Ineligibility::UnpinnedBuild`
/// by [`evaluate_conformance_eligibility`].
pub const UNBUILT_BINARY_SENTINEL_HEX: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// Admitted M0 build target triples (§35.4, Appendix F.1).
pub const ALLOWED_BUILD_TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"];

/// Refusal codes from §35.6 & §39.6.
pub const FQUARRY_REF_507: &str = "FQUARRY-REF-507";
pub const FQUARRY_REF_530: &str = "FQUARRY-REF-530";
pub const FQUARRY_REF_531: &str = "FQUARRY-REF-531";
pub const FQUARRY_REF_532: &str = "FQUARRY-REF-532";

/// Return the explicit all-zero unbuilt binary sentinel digest.
pub fn unbuilt_binary_sentinel_digest() -> WireDigest {
    WireDigest::parse_hex(UNBUILT_BINARY_SENTINEL_HEX).expect("valid all-zero sentinel digest")
}

/// True iff `target_triple` is one of the admitted M0 build targets (`aarch64-apple-darwin` or
/// `x86_64-unknown-linux-gnu`).
pub fn is_allowed_build_target(target_triple: &str) -> bool {
    ALLOWED_BUILD_TARGETS.contains(&target_triple)
}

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

/// Stream a real non-empty regular file on disk through BLAKE3-256 and return `(digest, byte_len)`.
///
/// Missing paths return `FQUARRY-REF-531` (exit 4); directories, unreadable files, or 0-byte
/// stubs return `FQUARRY-REF-530` (exit 8).
pub fn hash_binary_file(path: &Path) -> Result<(WireDigest, u64), PinConformanceRefusal> {
    hash_regular_nonempty_file(path, "binary")
}

/// Stream a real non-empty archive bundle file on disk through BLAKE3-256 and return `(digest, byte_len)`.
pub fn hash_archive_file(path: &Path) -> Result<(WireDigest, u64), PinConformanceRefusal> {
    hash_regular_nonempty_file(path, "archive")
}

fn hash_regular_nonempty_file(
    path: &Path,
    kind: &str,
) -> Result<(WireDigest, u64), PinConformanceRefusal> {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(PinConformanceRefusal::doctor(
                FQUARRY_REF_531,
                4,
                format!(
                    "{kind} path `{}` does not exist on this host",
                    path.display()
                ),
            ));
        }
        Err(e) => {
            return Err(PinConformanceRefusal::doctor(
                FQUARRY_REF_532,
                5,
                format!("cannot stat {kind} `{}`: {e}", path.display()),
            ));
        }
    };
    if !meta.is_file() {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("{kind} path `{}` is not a regular file", path.display()),
        ));
    }
    if meta.len() == 0 {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("{kind} path `{}` is empty (0 bytes)", path.display()),
        ));
    }
    let mut file = File::open(path).map_err(|e| {
        PinConformanceRefusal::doctor(
            FQUARRY_REF_532,
            5,
            format!("cannot open {kind} `{}`: {e}", path.display()),
        )
    })?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 65_536];
    let mut total: u64 = 0;
    loop {
        let n = file.read(&mut buf).map_err(|e| {
            PinConformanceRefusal::doctor(
                FQUARRY_REF_532,
                5,
                format!("read failure on {kind} `{}`: {e}", path.display()),
            )
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total = total.saturating_add(n as u64);
    }
    if total == 0 {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("{kind} path `{}` produced 0 bytes on read", path.display()),
        ));
    }
    let digest = WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .expect("blake3 hex is 64 lowercase hex");
    if digest == unbuilt_binary_sentinel_digest() {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "{kind} path `{}` collided with unbuilt sentinel digest",
                path.display()
            ),
        ));
    }
    Ok((digest, total))
}

/// Parsed remote-build dispatch outcome from `rch exec --target <triple>` output (`BD-001.02`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum RchDispatchOutcome {
    /// Confirmed remote worker execution exited 0 (`[RCH] remote <id> (<duration>)`).
    RemoteSucceeded { worker: String },
    /// Remote worker executed and returned a non-zero exit code.
    RemoteFailed { worker: String, exit_code: i32 },
    /// Remote completion could not be confirmed (`completion unconfirmed`).
    CompletionUnconfirmed { worker: String },
    /// Local cargo fallback detected (`[RCH] local ...`) — strictly forbidden on orchestrator!
    LocalFallbackForbidden,
    /// `rch` was unavailable or refused admission (`[RCH] remote required; ...` or no `[RCH]` line).
    Unavailable { detail: String },
}

fn is_valid_worker_token(tok: &str) -> bool {
    !tok.is_empty()
        && tok != "required"
        && tok != "local"
        && tok
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && tok
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Strictly parse `[RCH]` status lines from an `rch exec` log, matching the BD-001.02 contract:
/// extracts the observed remote worker ID ONLY from `[RCH] remote <id> (...)`, refuses `[RCH] local`,
/// and never fabricates a runner host.
pub fn parse_rch_dispatch_output(log_text: &str) -> RchDispatchOutcome {
    let mut outcome = RchDispatchOutcome::Unavailable {
        detail: "no [RCH] remote confirmation line found".to_owned(),
    };
    for raw in log_text.lines() {
        let line = raw.trim();
        if !line.starts_with("[RCH]") {
            continue;
        }
        let rest = line.trim_start_matches("[RCH]").trim();
        if rest == "local" || rest.starts_with("local ") || rest.starts_with("local:") {
            outcome = RchDispatchOutcome::LocalFallbackForbidden;
            continue;
        }
        if rest.starts_with("remote required;") {
            outcome = RchDispatchOutcome::Unavailable {
                detail: line.to_owned(),
            };
            continue;
        }
        if let Some(after_remote) = rest.strip_prefix("remote ") {
            let mut parts = after_remote.split_whitespace();
            let Some(worker) = parts.next() else {
                continue;
            };
            if !is_valid_worker_token(worker) {
                continue;
            }
            let tail = after_remote[worker.len()..].trim();
            if tail.starts_with('(') && tail.ends_with(')') {
                outcome = RchDispatchOutcome::RemoteSucceeded {
                    worker: worker.to_owned(),
                };
            } else if let Some(after_failed) = tail.strip_prefix("failed (exit ")
                && let Some(code_str) = after_failed.strip_suffix(')')
                && let Ok(exit_code) = code_str.parse::<i32>()
            {
                outcome = RchDispatchOutcome::RemoteFailed {
                    worker: worker.to_owned(),
                    exit_code,
                };
            } else if tail.starts_with("completion unconfirmed") {
                outcome = RchDispatchOutcome::CompletionUnconfirmed {
                    worker: worker.to_owned(),
                };
            } else if tail.starts_with("stopped") || tail.starts_with("failed") {
                outcome = RchDispatchOutcome::Unavailable {
                    detail: line.to_owned(),
                };
            }
        }
    }
    outcome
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

    /// Register a local archive file by computing its exact streaming BLAKE3-256 digest.
    pub fn register_archive_file(
        &mut self,
        expected: WireDigest,
        path: &Path,
    ) -> Result<(), String> {
        let (actual, _) = hash_archive_file(path).map_err(|e| e.message)?;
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

/// Static specification of a pinned external component build (`GATE-VERIFY-03`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedBuildSpec {
    pub component: String,
    pub posture: Posture,
    pub locator: String,
    pub commit: String,
    pub target_triple: String,
    pub toolchain: String,
    pub features: Vec<String>,
    pub control_roster_digest: WireDigest,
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

/// Construct a `PinnedBuildRecord` ONLY from an actually built regular binary file on disk,
/// hashing its real bytes via [`hash_binary_file`] and binding the verified [`PinResolutionSource`],
/// admitted build target triple, and observed runner host.
pub fn record_pinned_binary_build(
    spec: &PinnedBuildSpec,
    resolution: &PinResolutionSource,
    binary_path: &Path,
    runner_kind: RunnerKind,
    runner_host: &str,
) -> Result<(PinnedBuildRecord, u64), PinConformanceRefusal> {
    if !is_valid_full_commit_hex(&spec.commit) {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "pinned build commit `{}` must be 40 lowercase hex",
                spec.commit
            ),
        ));
    }
    if !is_allowed_build_target(&spec.target_triple) {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "disallowed target triple `{}`; expected one of {:?}",
                spec.target_triple, ALLOWED_BUILD_TARGETS
            ),
        ));
    }
    if runner_host.trim().is_empty() {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            "pinned build requires an observed non-empty runner_host (never fabricated)",
        ));
    }
    if spec.features.iter().any(|f| f.trim().is_empty()) {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!("empty feature name in spec for `{}`", spec.component),
        ));
    }
    let (res_commit, archive) = match resolution {
        PinResolutionSource::LocalSiblingCommit { commit } => (commit.as_str(), None),
        PinResolutionSource::VerifiedRemote { commit, .. } => (commit.as_str(), None),
        PinResolutionSource::BundledArchive {
            commit,
            archive_digest,
        } => (commit.as_str(), Some(archive_digest.clone())),
    };
    if res_commit != spec.commit {
        return Err(PinConformanceRefusal::doctor(
            FQUARRY_REF_530,
            8,
            format!(
                "resolution commit `{res_commit}` disagrees with spec commit `{}`",
                spec.commit
            ),
        ));
    }
    let (binary_digest, byte_len) = hash_binary_file(binary_path)?;
    let pin = SourcePin {
        locator: spec.locator.clone(),
        commit_or_version: spec.commit.clone(),
        archive_bundle: archive.clone(),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: spec.commit.clone(),
            archive,
        },
    };
    pin.validate().map_err(|e| {
        PinConformanceRefusal::doctor(FQUARRY_REF_530, 8, format!("invalid SourcePin: {e}"))
    })?;
    Ok((
        PinnedBuildRecord {
            component: spec.component.clone(),
            posture: spec.posture,
            pin,
            binary_digest,
            features: spec.features.clone(),
            target_triple: spec.target_triple.clone(),
            toolchain: spec.toolchain.clone(),
            runner_kind,
            runner_host: runner_host.to_owned(),
            control_roster_digest: spec.control_roster_digest.clone(),
        },
        byte_len,
    ))
}

/// Construct an honest unreproduced/unbuilt `PinnedBuildRecord` when no pinned binary is
/// available on the current runner. Always carries `EvidenceStatus::NotReproducedHere`,
/// `archive_bundle: None`, empty `runner_host`, and the explicit all-zero unbuilt sentinel
/// digest so [`evaluate_conformance_eligibility`] returns `Ineligibility::UnpinnedBuild`.
pub fn record_unpinned_component(
    spec: &PinnedBuildSpec,
    why: impl Into<String>,
) -> PinnedBuildRecord {
    PinnedBuildRecord {
        component: spec.component.clone(),
        posture: spec.posture,
        pin: SourcePin {
            locator: spec.locator.clone(),
            commit_or_version: spec.commit.clone(),
            archive_bundle: None,
            evidence_status: EvidenceStatus::NotReproducedHere { why: why.into() },
        },
        binary_digest: unbuilt_binary_sentinel_digest(),
        features: spec.features.clone(),
        target_triple: spec.target_triple.clone(),
        toolchain: spec.toolchain.clone(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: String::new(),
        control_roster_digest: spec.control_roster_digest.clone(),
    }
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
/// - Unbuilt all-zero sentinel digest or empty `runner_host` -> `Ineligible::UnpinnedBuild`.
/// - Target triple outside `ALLOWED_BUILD_TARGETS` -> `Refused(FQUARRY-REF-530, exit 8)`.
/// - Executable digest mismatch vs recorded pinned binary -> `Ineligible::UnpinnedBuild`
///   (`UNPINNED`, never counts toward a gate!).
/// - Feature-union or runtime-witness mismatch on a pinned build -> `Refused(FQUARRY-REF-530, exit 8)`.
pub fn evaluate_conformance_eligibility(
    recorded: &PinnedBuildRecord,
    observed_executable_digest: &WireDigest,
    observed_features: &[String],
    runtime_witness_valid: bool,
) -> ConformanceEligibility {
    if !recorded
        .pin
        .evidence_status
        .is_pinned_conformance_eligible()
    {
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
    if !is_allowed_build_target(&recorded.target_triple) {
        return ConformanceEligibility::Refused {
            refusal: PinConformanceRefusal::doctor(
                FQUARRY_REF_530,
                8,
                format!(
                    "component `{}` target triple `{}` is outside admitted targets {:?}",
                    recorded.component, recorded.target_triple, ALLOWED_BUILD_TARGETS
                ),
            ),
        };
    }
    if recorded.runner_host.trim().is_empty() {
        return ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild {
                detail: format!(
                    "UNPINNED build for `{}`: missing observed runner_host (never fabricated)",
                    recorded.component
                ),
            },
        };
    }
    let sentinel = unbuilt_binary_sentinel_digest();
    if recorded.binary_digest == sentinel || observed_executable_digest == &sentinel {
        return ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild {
                detail: format!(
                    "UNPINNED build for `{}`: no real built binary digest recorded (sentinel digest)",
                    recorded.component
                ),
            },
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

/// Evaluate an actual executable on disk against a [`PinnedBuildRecord`], hashing the real
/// observed file bytes via [`hash_binary_file`]. If either the recorded build is unpinned or
/// `observed_binary_path` is `None` / absent, returns honest `Ineligibility::UnpinnedBuild`
/// (`UNPINNED`) rather than fabricating a digest.
pub fn evaluate_live_binary_against_record(
    recorded: &PinnedBuildRecord,
    observed_binary_path: Option<&Path>,
    observed_features: &[String],
    runtime_witness_valid: bool,
) -> (ConformanceEligibility, Option<(WireDigest, u64)>) {
    if !recorded
        .pin
        .evidence_status
        .is_pinned_conformance_eligible()
        || recorded.binary_digest == unbuilt_binary_sentinel_digest()
    {
        let obs = observed_binary_path.and_then(|p| hash_binary_file(p).ok());
        let obs_dig = obs
            .as_ref()
            .map(|(d, _)| d.clone())
            .unwrap_or_else(unbuilt_binary_sentinel_digest);
        let elig = evaluate_conformance_eligibility(
            recorded,
            &obs_dig,
            observed_features,
            runtime_witness_valid,
        );
        return (elig, obs);
    }
    let Some(obs_path) = observed_binary_path else {
        return (
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild {
                    detail: format!(
                        "UNPINNED execution for `{}`: no observed executable path supplied",
                        recorded.component
                    ),
                },
            },
            None,
        );
    };
    match hash_binary_file(obs_path) {
        Ok((obs_dig, obs_len)) => {
            let elig = evaluate_conformance_eligibility(
                recorded,
                &obs_dig,
                observed_features,
                runtime_witness_valid,
            );
            (elig, Some((obs_dig, obs_len)))
        }
        Err(refusal) => (
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild {
                    detail: format!(
                        "UNPINNED execution for `{}`: observed executable unavailable ({})",
                        recorded.component, refusal.message
                    ),
                },
            },
            None,
        ),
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

/// Canonical M0 sibling component pin descriptors for `GATE-VERIFY-03`.
///
/// Neither `fa_pinned` nor `frankensim_pinned` fabricates a binary/archive digest from an ASCII
/// label string or claims `CheckedAtPinnedSource`: both honestly report `NotReproducedHere` and
/// the all-zero unbuilt sentinel until a real built binary on disk is hashed through
/// [`record_pinned_binary_build`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateVerify03M0Fixtures {
    pub fa_pinned: PinnedBuildRecord,
    pub frankensim_pinned: PinnedBuildRecord,
    pub unpinned_working_tree_fa_digest: WireDigest,
}

/// Canonical M0 build specification for `franken_accounting` (`fa --json`, Worker posture).
pub fn m0_fa_build_spec() -> PinnedBuildSpec {
    let roster_json = serde_json::json!({
        "component": "franken_accounting",
        "pin": FA_PIN_COMMIT,
        "posture": "Worker",
        "controls": ["resolve_pin", "real_binary_hash", "unpinned_working_tree_negative", "worker_refusals"],
    });
    let control_roster_digest = blake3_wire_digest(
        &to_jcs_bytes(&roster_json, VERIFY_BUDGET).expect("fa control spec jcs"),
    );
    PinnedBuildSpec {
        component: "franken_accounting".into(),
        posture: Posture::Worker,
        locator: "local-unpushed://franken_accounting".into(),
        commit: FA_PIN_COMMIT.into(),
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        features: vec!["default".into()],
        control_roster_digest,
    }
}

/// Canonical M0 build specification for `FrankenSim` (`xtask matdb-pack`, Oracle posture).
pub fn m0_frankensim_build_spec() -> PinnedBuildSpec {
    let roster_json = serde_json::json!({
        "component": "FrankenSim",
        "pin": FRANKENSIM_PIN_COMMIT,
        "posture": "Oracle",
        "controls": ["resolve_pin", "real_binary_hash", "feature_union_mismatch_negative"],
    });
    let control_roster_digest = blake3_wire_digest(
        &to_jcs_bytes(&roster_json, VERIFY_BUDGET).expect("frankensim control spec jcs"),
    );
    PinnedBuildSpec {
        component: "FrankenSim".into(),
        posture: Posture::Oracle,
        locator: "https://github.com/Dicklesworthstone/frankensim.git".into(),
        commit: FRANKENSIM_PIN_COMMIT.into(),
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        features: vec!["matdb-pack-v13".into()],
        control_roster_digest,
    }
}

/// Build the honest M0 `GATE-VERIFY-03` component descriptors (FA Worker at `455fd0fd...` and
/// FrankenSim Oracle at `1db0c116...`).
///
/// Neither record fabricates a label hash or runner host: both carry
/// `EvidenceStatus::NotReproducedHere` and `UNBUILT_BINARY_SENTINEL_HEX` until a real binary
/// built at the exact pinned commit is hashed via [`record_pinned_binary_build`].
pub fn m0_gate_verify_03_fixtures() -> GateVerify03M0Fixtures {
    let fa_pinned = record_unpinned_component(
        &m0_fa_build_spec(),
        "OPEN-PROG-3: no built pinned franken_accounting binary supplied in static fixture; hash actual built binary via record_pinned_binary_build",
    );
    let frankensim_pinned = record_unpinned_component(
        &m0_frankensim_build_spec(),
        "OPEN-PROG-3: no built pinned FrankenSim binary supplied in static fixture; hash actual built binary via record_pinned_binary_build",
    );
    GateVerify03M0Fixtures {
        fa_pinned,
        frankensim_pinned,
        unpinned_working_tree_fa_digest: unbuilt_binary_sentinel_digest(),
    }
}

/// Canonical digest of the M0 `GATE-VERIFY-03` registered fixture roster.
pub fn gate_verify_03_m0_roster_digest() -> WireDigest {
    let fx = m0_gate_verify_03_fixtures();
    let jcs = to_jcs_bytes(&fx, VERIFY_BUDGET).expect("canonical gate-verify-03 fixtures");
    blake3_wire_digest(&jcs)
}

/// Bind a cut identifier and output slot name onto an inner payload digest (`ADR-VERIFY-02`).
pub fn bind_cut_output_digest(
    cut_id: &str,
    output_name: &str,
    inner_digest: &WireDigest,
) -> Result<WireDigest, VerifyFailure> {
    let bound = serde_json::json!({
        "cut": cut_id,
        "name": output_name,
        "payload_digest": inner_digest.as_str(),
    });
    let jcs =
        to_jcs_bytes(&bound, VERIFY_BUDGET).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed to canonicalize bound output `{output_name}`: {e}"),
        })?;
    Ok(blake3_wire_digest(&jcs))
}

/// Canonical pinned inputs required by `BuiltinGateVerify03M0V1`.
pub fn gate_verify_03_m0_pinned_inputs() -> Vec<PinnedInput> {
    vec![PinnedInput {
        name: "gate_verify_03_roster".to_owned(),
        digest: gate_verify_03_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }]
}

/// Compute canonical expected outputs for `BuiltinGateVerify03M0V1` at a given `cut`.
pub fn gate_verify_03_m0_expected_outputs(cut: &str) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let inputs = gate_verify_03_m0_pinned_inputs();
    let argv = vec![
        "--mode".to_owned(),
        "gate-verify-03-m0-v1".to_owned(),
        "--cut".to_owned(),
        cut.to_owned(),
    ];
    rerun_gate_verify_03_m0_v1(&inputs, &argv)
}

/// Structured offline negative-control battery proving pin-resolution order, HEAD/short-commit/
/// tampered-archive refusal, worker receipt refusals (`507`/`531`/`532`), and `rch` parser rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateVerify03NegativeControlsReport {
    pub short_commit_refused_530: bool,
    pub head_ref_refused_530: bool,
    pub tampered_archive_refused_530: bool,
    pub missing_archive_refused_530: bool,
    pub wrong_target_refused_530: bool,
    pub unbuilt_sentinel_ineligible: bool,
    pub missing_receipt_refused_507: bool,
    pub optional_unavailable_refused_531: bool,
    pub pre_effect_abort_refused_532: bool,
    pub rch_local_fallback_forbidden: bool,
    pub rch_remote_worker_parsed: bool,
    pub all_passed: bool,
    pub output_digest: WireDigest,
}

/// Execute all offline BD-015 negative and refusal controls deterministically.
pub fn evaluate_negative_controls() -> GateVerify03NegativeControlsReport {
    let bad_short = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: "455fd0fd".into(),
        archive_bundle: None,
        evidence_status: EvidenceStatus::NotReproducedHere {
            why: "short hash control".into(),
        },
    };
    let short_commit_refused_530 = matches!(
        resolve_source_pin(&bad_short, &PinResolutionContext::default()),
        Err(ref r) if r.code == FQUARRY_REF_530 && r.exit_code == 8
    );

    let bad_head = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: "HEAD".into(),
        archive_bundle: None,
        evidence_status: EvidenceStatus::NotReproducedHere {
            why: "HEAD control".into(),
        },
    };
    let head_ref_refused_530 = matches!(
        resolve_source_pin(&bad_head, &PinResolutionContext::default()),
        Err(ref r) if r.code == FQUARRY_REF_530 && r.exit_code == 8
    );

    let expected_arch = blake3_wire_digest(&[0x1fu8, 0x8b, 0x08, 0x00, 0xde, 0xad, 0xbe, 0xef]);
    let tampered_arch = blake3_wire_digest(&[0x1fu8, 0x8b, 0x08, 0x00, 0xca, 0xfe, 0xba, 0xbe]);
    let arch_pin = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: FA_PIN_COMMIT.into(),
        archive_bundle: Some(expected_arch.clone()),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(expected_arch.clone()),
        },
    };
    let mut bad_arch_ctx = PinResolutionContext::default();
    bad_arch_ctx
        .available_archives
        .insert(expected_arch, tampered_arch);
    let tampered_archive_refused_530 = matches!(
        resolve_source_pin(&arch_pin, &bad_arch_ctx),
        Err(ref r) if r.code == FQUARRY_REF_530 && r.exit_code == 8
    );
    let missing_archive_refused_530 = matches!(
        resolve_source_pin(&arch_pin, &PinResolutionContext::default()),
        Err(ref r) if r.code == FQUARRY_REF_530 && r.exit_code == 8
    );

    let mut wrong_target_rec = m0_gate_verify_03_fixtures().fa_pinned;
    wrong_target_rec.pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: FA_PIN_COMMIT.into(),
        archive: None,
    };
    wrong_target_rec.binary_digest = blake3_wire_digest(&[0x7f, b'E', b'L', b'F', 2, 1, 1, 0]);
    wrong_target_rec.runner_host = "observed-host".into();
    wrong_target_rec.target_triple = "wasm32-unknown-unknown".into();
    let wrong_target_refused_530 = matches!(
        evaluate_conformance_eligibility(
            &wrong_target_rec,
            &wrong_target_rec.binary_digest,
            &wrong_target_rec.features,
            true,
        ),
        ConformanceEligibility::Refused { ref refusal }
            if refusal.code == FQUARRY_REF_530 && refusal.exit_code == 8
    );

    let mut forged_sentinel = m0_gate_verify_03_fixtures().fa_pinned;
    forged_sentinel.pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: FA_PIN_COMMIT.into(),
        archive: None,
    };
    forged_sentinel.runner_host = "observed-host".into();
    let unbuilt_sentinel_ineligible = matches!(
        evaluate_conformance_eligibility(
            &forged_sentinel,
            &unbuilt_binary_sentinel_digest(),
            &forged_sentinel.features,
            true,
        ),
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    );

    let missing_receipt_refused_507 = matches!(
        check_worker_invocation(&WorkerInvocationState::MissingReceipt),
        Err(ref r) if r.code == FQUARRY_REF_507 && r.exit_code == 8
    );
    let optional_unavailable_refused_531 = matches!(
        check_worker_invocation(&WorkerInvocationState::OptionalUnavailableBeforeDispatch {
            detail: "optional oracle binary unavailable".into(),
        }),
        Err(ref r) if r.code == FQUARRY_REF_531 && r.exit_code == 4
    );
    let pre_effect_abort_refused_532 = matches!(
        check_worker_invocation(&WorkerInvocationState::PreEffectAbort {
            detail: "spawn aborted before possible effect".into(),
        }),
        Err(ref r) if r.code == FQUARRY_REF_532 && r.exit_code == 5
    );
    let rch_local_fallback_forbidden = parse_rch_dispatch_output("[RCH] local (fallback)")
        == RchDispatchOutcome::LocalFallbackForbidden;
    let rch_remote_worker_parsed = parse_rch_dispatch_output("[RCH] remote worker-alpha (12.4s)")
        == RchDispatchOutcome::RemoteSucceeded {
            worker: "worker-alpha".into(),
        };

    let all_passed = short_commit_refused_530
        && head_ref_refused_530
        && tampered_archive_refused_530
        && missing_archive_refused_530
        && wrong_target_refused_530
        && unbuilt_sentinel_ineligible
        && missing_receipt_refused_507
        && optional_unavailable_refused_531
        && pre_effect_abort_refused_532
        && rch_local_fallback_forbidden
        && rch_remote_worker_parsed;

    let mut report = GateVerify03NegativeControlsReport {
        short_commit_refused_530,
        head_ref_refused_530,
        tampered_archive_refused_530,
        missing_archive_refused_530,
        wrong_target_refused_530,
        unbuilt_sentinel_ineligible,
        missing_receipt_refused_507,
        optional_unavailable_refused_531,
        pre_effect_abort_refused_532,
        rch_local_fallback_forbidden,
        rch_remote_worker_parsed,
        all_passed,
        output_digest: unbuilt_binary_sentinel_digest(),
    };
    let jcs = to_jcs_bytes(&report, VERIFY_BUDGET).expect("negative controls jcs");
    report.output_digest = blake3_wire_digest(&jcs);
    report
}

/// Independent deterministic rerun of `GATE-VERIFY-03` M0 wired into `fquarry-verify bundle`.
///
/// Never fabricates FA or FrankenSim binary digests from ASCII label strings: proves that
/// unbuilt sibling descriptors report honest `Ineligibility::UnpinnedBuild`, verifies binary-digest
/// equality vs mismatch and feature/runtime refusal enforcement on a synthetic control record,
/// runs all negative/refusal controls, and binds every output digest to `cut`.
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
    if mode != Some("gate-verify-03-m0-v1") {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-VERIFY-03 M0 mode `{mode:?}`"),
        });
    }
    let Some(cut_id) = cut else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "missing required --cut argument".into(),
        });
    };
    if cut_id != GATE_VERIFY_03_M0_CUT {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-VERIFY-03 M0 cut `{cut_id}`"),
        });
    }
    if inputs.len() != 1 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "expected exact single pinned input `gate_verify_03_roster`, got {} inputs",
                inputs.len()
            ),
        });
    }
    let inp = &inputs[0];
    if inp.name != "gate_verify_03_roster" {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "unexpected pinned input `{}`; expected `gate_verify_03_roster`",
                inp.name
            ),
        });
    }
    if inp.provenance != FixtureProvenance::SealedGenerated {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "gate_verify_03_roster provenance must be SealedGenerated, got {:?}",
                inp.provenance
            ),
        });
    }
    let expected = gate_verify_03_m0_roster_digest();
    if inp.digest != expected {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "mismatched `gate_verify_03_roster` pinned input digest".into(),
        });
    }

    // 1. Unbuilt sibling descriptors MUST honestly evaluate to Ineligible::UnpinnedBuild (NEVER Eligible!).
    let fx = m0_gate_verify_03_fixtures();
    let fa_unbuilt = evaluate_conformance_eligibility(
        &fx.fa_pinned,
        &fx.fa_pinned.binary_digest,
        &fx.fa_pinned.features,
        true,
    );
    let fsim_unbuilt = evaluate_conformance_eligibility(
        &fx.frankensim_pinned,
        &fx.frankensim_pinned.binary_digest,
        &fx.frankensim_pinned.features,
        true,
    );

    // 2. Deterministic synthetic binary-bytes control (explicitly named synthetic control,
    //    NOT claiming to be a built FA or FrankenSim binary!).
    let synth_pinned_bytes: &[u8] = &[0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0x01, 0x02, 0x03, 0x04];
    let synth_mutated_bytes: &[u8] = &[0x7f, b'E', b'L', b'F', 2, 1, 1, 0, 0x01, 0x02, 0x03, 0x05];
    let synth_pinned_digest = blake3_wire_digest(synth_pinned_bytes);
    let synth_mutated_digest = blake3_wire_digest(synth_mutated_bytes);
    let synth_commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let synth_record = PinnedBuildRecord {
        component: "synthetic-pin-build-control".into(),
        posture: Posture::Worker,
        pin: SourcePin {
            locator: "synthetic://gate-verify-03/control".into(),
            commit_or_version: synth_commit.into(),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: synth_commit.into(),
                archive: None,
            },
        },
        binary_digest: synth_pinned_digest.clone(),
        features: vec!["default".into()],
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: "synthetic-control-runner".into(),
        control_roster_digest: expected,
    };

    let synth_pos = evaluate_conformance_eligibility(
        &synth_record,
        &synth_pinned_digest,
        &synth_record.features,
        true,
    );
    let synth_unpinned_neg = evaluate_conformance_eligibility(
        &synth_record,
        &synth_mutated_digest,
        &synth_record.features,
        true,
    );
    let feat_mismatch_neg = evaluate_conformance_eligibility(
        &synth_record,
        &synth_pinned_digest,
        &["unexpected-feature".into()],
        true,
    );
    let neg_controls = evaluate_negative_controls();

    if !matches!(
        fa_unbuilt,
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ) || !matches!(
        fsim_unbuilt,
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ) || !matches!(synth_pos, ConformanceEligibility::Eligible { .. })
        || !matches!(
            synth_unpinned_neg,
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild { .. }
            }
        )
        || !matches!(
            feat_mismatch_neg,
            ConformanceEligibility::Refused { ref refusal }
                if refusal.code == FQUARRY_REF_530 && refusal.exit_code == 8
        )
        || !neg_controls.all_passed
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "GATE-VERIFY-03 M0 unbuilt-honesty, positive, or negative controls failed"
                .into(),
        });
    }

    let bound_elig =
        |name: &str, v: &ConformanceEligibility| -> Result<OutputDigest, VerifyFailure> {
            let raw = blake3_wire_digest(&to_jcs_bytes(v, VERIFY_BUDGET).expect("jcs"));
            Ok(OutputDigest {
                name: name.to_owned(),
                digest: bind_cut_output_digest(cut_id, name, &raw)?,
            })
        };
    Ok(vec![
        bound_elig("fa_unbuilt_honest_ineligible", &fa_unbuilt)?,
        bound_elig("frankensim_unbuilt_honest_ineligible", &fsim_unbuilt)?,
        bound_elig("synthetic_binary_match_positive", &synth_pos)?,
        bound_elig("synthetic_binary_mismatch_unpinned", &synth_unpinned_neg)?,
        bound_elig("feature_union_mismatch_negative", &feat_mismatch_neg)?,
        OutputDigest {
            name: "negative_controls".into(),
            digest: bind_cut_output_digest(
                cut_id,
                "negative_controls",
                &neg_controls.output_digest,
            )?,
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
