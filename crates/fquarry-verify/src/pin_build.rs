//! Conformance of pinned sibling programs (`BD-015`, `GATE-VERIFY-03`, `ADR-VERIFY-03`, `INV-VERIFY-4`).
//!
//! `tests/e2e/lib/build_pin.sh` builds `fa` (franken_accounting, a Worker) and FrankenSim's `xtask` (an Oracle) from
//! their exact commits and records each build. This module decides what a run of such a program is worth:
//! - a program whose bytes are not the recorded build's is `Ineligible { UNPINNED }`, and so is one whose `SourcePin`
//!   has any status but `CheckedAtPinnedSource`. It never counts toward a gate;
//! - a recorded build with another toolchain, target or feature union than the registered one, or one that another
//!   compiler wrote, is `FQUARRY-REF-530` (exit 8);
//! - a pin resolves to the exact commit in a sibling, on a remote or in the bundled archive, in that order, and never
//!   to `HEAD`: `FQUARRY-REF-530`;
//! - a completed `fa --json` call without its event has no receipt: `FQUARRY-REF-507` (exit 8).
//!
//! `fquarry_runtime::supervise` starts the programs and owns `FQUARRY-REF-531` and `-532`. The cases are in
//! `crates/xtask/examples/pinned_builds_case.rs`, because this crate links no producer code.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead as _};
use std::path::Path;
use std::process::Command;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{NextAction, ScopeKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gates::bundle::VERIFY_BUDGET;
use crate::gates::verdict::Ineligibility;
use crate::known_answers::blake3_wire_digest;
use crate::plan_evidence::{EvidenceStatus, SourcePin, StackUseRecord, is_valid_full_commit_hex};

/// The pinned commit of franken_accounting (`fa --json`, Worker, §39).
pub const FA_PIN_COMMIT: &str = "455fd0fd5f3a4b512f54685e96249924362e4385";
/// The pinned commit of FrankenSim (`xtask matdb-pack`, Oracle, §37).
pub const FRANKENSIM_PIN_COMMIT: &str = "1db0c116997d5a8fcbd06483c1ecb48b9de44578";

/// The targets that M0 builds for (§35.4, Appendix F.1).
pub const ALLOWED_BUILD_TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"];

/// Schema of the record that `build_pin.sh` writes beside a program.
pub const PINNED_BUILD_SCHEMA_V1: &str = "fquarry.pinned_build.v1";

/// Refusal codes of §35.6 and §39.6.
pub const FQUARRY_REF_507: &str = "FQUARRY-REF-507";
pub const FQUARRY_REF_530: &str = "FQUARRY-REF-530";

/// Typed refusal of pin resolution, of a build record or of a worker's receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinConformanceRefusal {
    pub code: String,
    pub exit_code: u8,
    pub message: String,
    pub next_actions: Vec<NextAction>,
}

impl PinConformanceRefusal {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            exit_code: 8,
            message: message.into(),
            next_actions: vec![NextAction {
                argv: vec!["fquarry".into(), "doctor".into(), "--json".into()],
                requires: ScopeKind::ScopedRead,
            }],
        }
    }

    fn pin(message: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_530, message)
    }
}

/// Where a pinned commit was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PinResolutionSource {
    /// In the object database of a local sibling repository.
    LocalSiblingCommit { commit: String },
    /// On a remote.
    VerifiedRemote { locator: String, commit: String },
    /// In an archive with the digest that `SourcePin.archive_bundle` names (`OPEN-PROG-3`).
    BundledArchive {
        commit: String,
        archive_digest: WireDigest,
    },
}

/// What a host has to resolve a pin from.
#[derive(Clone, Debug, Default)]
pub struct PinResolutionContext {
    /// Commits that a local sibling holds, with its folder.
    pub verified_local_commits: BTreeMap<String, String>,
    /// Commits that a remote holds, with its locator.
    pub verified_remote_commits: BTreeMap<String, String>,
    /// The digest that an archive should have, and the one that its bytes have.
    pub available_archives: BTreeMap<WireDigest, WireDigest>,
}

impl PinResolutionContext {
    /// Ask the repository in `repo_dir` for exactly this commit. Nothing is checked out.
    pub fn probe_local_sibling_commit(&mut self, repo_dir: &Path, commit: &str) -> bool {
        if !is_valid_full_commit_hex(commit) || !repo_dir.is_dir() {
            return false;
        }
        let found = Command::new("git")
            .arg("-C")
            .arg(repo_dir)
            .args(["cat-file", "-t", commit])
            .output()
            .is_ok_and(|out| out.status.success() && out.stdout.trim_ascii() == b"commit");
        if found {
            self.verified_local_commits
                .insert(commit.to_owned(), repo_dir.display().to_string());
        }
        found
    }

    /// Measure the archive at `path`, which should have the digest `expected`.
    pub fn register_archive_file(&mut self, expected: WireDigest, path: &Path) -> io::Result<()> {
        let mut hasher = blake3::Hasher::new();
        hasher.update_reader(File::open(path)?)?;
        let actual =
            WireDigest::parse_hex(hasher.finalize().to_hex().as_str()).map_err(io::Error::other)?;
        self.available_archives.insert(expected, actual);
        Ok(())
    }
}

/// Resolve a pin to its exact commit: a local sibling, else a remote, else the bundled archive. A pin that none of them
/// has stays unresolved; `HEAD` never replaces it.
pub fn resolve_source_pin(
    pin: &SourcePin,
    ctx: &PinResolutionContext,
) -> Result<PinResolutionSource, PinConformanceRefusal> {
    pin.validate()
        .map_err(|e| PinConformanceRefusal::pin(format!("invalid SourcePin: {e}")))?;
    let commit = pin.commit_or_version.clone();
    if !is_valid_full_commit_hex(&commit) {
        return Err(PinConformanceRefusal::pin(format!(
            "a sibling's pin is a full 40-hex commit, not `{commit}`"
        )));
    }
    if ctx.verified_local_commits.contains_key(&commit) {
        return Ok(PinResolutionSource::LocalSiblingCommit { commit });
    }
    if let Some(locator) = ctx.verified_remote_commits.get(&commit) {
        return Ok(PinResolutionSource::VerifiedRemote {
            locator: locator.clone(),
            commit,
        });
    }
    let Some(expected) = &pin.archive_bundle else {
        return Err(PinConformanceRefusal::pin(format!(
            "no sibling or remote has commit {commit}, and the pin names no archive"
        )));
    };
    match ctx.available_archives.get(expected) {
        Some(actual) if actual == expected => Ok(PinResolutionSource::BundledArchive {
            commit,
            archive_digest: expected.clone(),
        }),
        Some(actual) => Err(PinConformanceRefusal::pin(format!(
            "the archive for commit {commit} has digest {actual}, not {expected}"
        ))),
        None => Err(PinConformanceRefusal::pin(format!(
            "no sibling or remote has commit {commit}, and its archive {expected} is missing"
        ))),
    }
}

/// What `build_pin.sh` recorded about one program that it built (`fquarry.pinned_build.v1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedBuildRecord {
    pub schema: String,
    pub component: String,
    pub commit: String,
    /// The public remote that had the commit, or `archive:sha256:<digest>`.
    pub source: String,
    /// Sibling commits whose manifests Cargo read and whose code the program does not link.
    pub resolution_only_siblings: Vec<String>,
    pub toolchain: String,
    /// `rustc -vV`, line by line.
    pub rustc: Vec<String>,
    pub target_triple: String,
    pub profile: String,
    pub package: String,
    /// `package/feature` over everything that the program links.
    pub features: Vec<String>,
    pub packages: u64,
    pub packages_fetched: u64,
    pub cargo_lock_sha256: WireDigest,
    pub locked: bool,
    pub program_sha256: WireDigest,
    pub program_bytes: u64,
    pub runner_host: String,
}

impl PinnedBuildRecord {
    pub fn decode(bytes: &[u8]) -> Result<Self, PinConformanceRefusal> {
        let (record, _): (Self, _) = from_strict_json(bytes, VERIFY_BUDGET)
            .map_err(|e| PinConformanceRefusal::pin(format!("build record: {e}")))?;
        if record.schema != PINNED_BUILD_SCHEMA_V1 || record.runner_host.trim().is_empty() {
            return Err(PinConformanceRefusal::pin(
                "build record: another schema, or no runner host",
            ));
        }
        Ok(record)
    }

    /// The pin that this build checked.
    pub fn source_pin(&self) -> SourcePin {
        SourcePin {
            locator: self.source.clone(),
            commit_or_version: self.commit.clone(),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: self.commit.clone(),
                archive: None,
            },
        }
    }

    /// Digest of the feature list's JCS bytes.
    pub fn feature_union(&self) -> WireDigest {
        blake3_wire_digest(
            &to_jcs_bytes(&self.features, VERIFY_BUDGET).expect("a list of strings has JCS bytes"),
        )
    }
}

/// The registered build of one pin, a row of `fixtures/known_answers/gate-verify-03/pins.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisteredBuild {
    pub component: String,
    pub commit: String,
    pub toolchain: String,
    /// As the compiler names itself, for example `1.100.0-nightly (908501772 2026-08-30)`.
    pub compiler: String,
    pub target_triple: String,
    pub feature_union: WireDigest,
}

/// What was measured on the program that is about to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredProgram {
    pub sha256: WireDigest,
    /// The compilers that wrote themselves into the program ([`compilers_in`]).
    pub compilers: Vec<String>,
}

/// The part of a pinned build that differs from its registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildDifference {
    Toolchain,
    Target,
    FeatureUnion,
    /// The program itself names another compiler than its record.
    RuntimeWitness,
}

/// Whether a run of a program counts toward a gate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConformanceEligibility {
    Eligible {
        component: String,
        commit: String,
        program_sha256: WireDigest,
    },
    Ineligible {
        reason: Ineligibility,
    },
    Refused {
        differs: BuildDifference,
        refusal: PinConformanceRefusal,
    },
}

/// Decide whether a run of `program` counts as a run of the registered build (`ADR-VERIFY-03`).
pub fn evaluate_conformance_eligibility(
    registered: &RegisteredBuild,
    record: &PinnedBuildRecord,
    pin: &SourcePin,
    program: &MeasuredProgram,
) -> ConformanceEligibility {
    let component = &registered.component;
    let unpinned = |detail: String| ConformanceEligibility::Ineligible {
        reason: Ineligibility::UnpinnedBuild {
            detail: format!("UNPINNED {component}: {detail}"),
        },
    };
    if !pin.evidence_status.is_pinned_conformance_eligible() || pin.validate().is_err() {
        return unpinned(format!(
            "its pin has the status {}",
            pin.evidence_status.variant_name()
        ));
    }
    if record.component != *component
        || [&record.commit, &pin.commit_or_version] != [&registered.commit; 2]
    {
        return unpinned(format!(
            "the record is for {} at {}, not for {}",
            record.component, record.commit, registered.commit
        ));
    }
    if program.sha256 != record.program_sha256 {
        return unpinned(format!(
            "the program has SHA-256 {}, the pinned build {}",
            program.sha256, record.program_sha256
        ));
    }

    let recorded_compiler = record.rustc.first().and_then(|l| l.strip_prefix("rustc "));
    let differs = if record.toolchain != registered.toolchain
        || recorded_compiler != Some(registered.compiler.as_str())
    {
        BuildDifference::Toolchain
    } else if record.target_triple != registered.target_triple
        || !ALLOWED_BUILD_TARGETS.contains(&record.target_triple.as_str())
    {
        BuildDifference::Target
    } else if record.feature_union() != registered.feature_union {
        BuildDifference::FeatureUnion
    } else if program.compilers != [registered.compiler.clone()] {
        BuildDifference::RuntimeWitness
    } else {
        return ConformanceEligibility::Eligible {
            component: component.clone(),
            commit: record.commit.clone(),
            program_sha256: record.program_sha256.clone(),
        };
    };
    ConformanceEligibility::Refused {
        differs,
        refusal: PinConformanceRefusal::pin(format!(
            "the pinned build of {component} is not the registered one: {differs:?}"
        )),
    }
}

/// Every compiler that names itself in an ELF program. rustc writes `rustc version <version> (<commit> <date>)` and a
/// zero byte into `.comment`, once for each compiler whose objects were linked. Other text with those words, such as a
/// format string, lacks the digit or the zero byte.
///
/// It looks back from each `)`, because `skip_until` is fast in a debug build too, and a rerun has 30 seconds.
pub fn compilers_in(program: &[u8]) -> Vec<String> {
    const MARK: &[u8] = b"rustc version ";
    const LONGEST: usize = 100;
    let mut found = Vec::new();
    let mut rest = program;
    let mut at = 0;
    while let Ok(skipped @ 1..) = rest.skip_until(b')') {
        at += skipped;
        let near = &program[at.saturating_sub(LONGEST)..at];
        if rest.first() == Some(&0)
            && let Some(mark) = near.windows(MARK.len()).rposition(|window| window == MARK)
            && let Ok(version) = std::str::from_utf8(&near[mark + MARK.len()..])
            && version.starts_with(|c: char| c.is_ascii_digit())
            && !version.contains('\0')
            && !found.iter().any(|known| known == version)
        {
            found.push(version.to_owned());
        }
    }
    found
}

/// The one event that a completed `fa --json` call prints (FA's `[envelope]`, version 1). A call without it has no
/// receipt, whatever its exit code says (§39.6).
pub fn require_fa_event(stdout: &[u8]) -> Result<Value, PinConformanceRefusal> {
    from_strict_json::<Value>(stdout.trim_ascii_end(), VERIFY_BUDGET)
        .ok()
        .map(|(event, _)| event)
        .filter(|event| event["v"] == 1 && event["event"].is_string() && event["data"].is_object())
        .ok_or_else(|| {
            PinConformanceRefusal::new(FQUARRY_REF_507, "fa answered without its JSON event")
        })
}

/// Check a lock row that M0 uses: a valid pin, and no `plan_evidence_bundle` yet (§35.4 DESIGN).
pub fn verify_m0_stack_use_record(record: &StackUseRecord) -> Result<(), PinConformanceRefusal> {
    if record.plan_evidence_bundle.is_some() {
        return Err(PinConformanceRefusal::pin(format!(
            "`{}` names a plan_evidence_bundle, which M0 rows do not have",
            record.consumer
        )));
    }
    record
        .pin
        .validate()
        .map_err(|e| PinConformanceRefusal::pin(format!("`{}`: {e}", record.consumer)))
}
