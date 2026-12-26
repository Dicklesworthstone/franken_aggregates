#![forbid(unsafe_code)]
//! GATE-VERIFY-04 (BD-057): the clean-host reproduction from the `PlanEvidenceBundle`, for `tests/e2e/lib/battery.sh`
//! and for the verifier's rerun.
//!
//! `xtask::external_case` describes the common options. `--archives` is the folder that `tests/e2e/bd-057.sh prepare`
//! filled: `packs/` with one commit in each pack, `crates/`, and `inputs.json` with what the preparer says of them, of
//! the build and of the mirror's receipts. The bundle is assembled from the exported commit and `inputs.json`. Each case
//! then measures on this host what it checks: git computes the commit of a pack from its bytes, and a crate counts only
//! with the checksum of the lock files and the source that `franken-stack.lock` pins. `--pins` and `--rows` are the
//! folders that BD-016, BD-021.08 and BD-021.15 (pins) and BD-021.07 (rows) need; their case programs lie beside this
//! one.
//!
//! Every case refuses a host with a network, a Git repository or a credential. The cases:
//! - `assemble-bundle`: the bundle is complete, and its report holds it;
//! - `resolve-…`: one for each pin;
//! - `rebuild-clean-manifest`: the tree is the one that the build manifest was measured on;
//! - `rerun-bd-…`: a battery answers what its stage file registers;
//! - `check-premise-tags`: INV-VERIFY-8;
//! - `neg-…`: the three mutated controls of §41.2.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};

use fquarry_verify::gates::bundle::{CleanBuildManifest, VERIFY_BUDGET};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::plan_evidence::assemble::{
    AssemblyInputs, MeasuredBuild, assemble_plan_evidence_bundle,
};
use fquarry_verify::plan_evidence::{
    CleanHostContext, ClosureId, EvidenceStatus, FA_MANIFEST_REFERENCE_COMMIT, FA_PIN_FULL_COMMIT,
    HostObservation, M0_REPRODUCED_BATTERIES, MeasuredArchive, PinResolutionSource,
    PlanEvidenceBundle, PlanEvidenceError, PremiseLabel, ReproduciblePin, reproduce_battery,
    require_m0_answers, resolve_pin, validate_premises_and_sources,
};
use fquarry_wire::WireDigest;
use fquarry_wire::hex::encode_hex;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

mod packs;
use packs::{git, tool, unpack};
mod rerun;
use rerun::programs;

/// The closures of M0 and their lock files. One build manifest covers the whole tree.
const LOCKS: [(ClosureId, &str, &str); 3] = [
    (ClosureId::Main, "main", "Cargo.lock"),
    (ClosureId::Ingest, "ingest", "ingest/Cargo.lock"),
    (ClosureId::Oracle, "oracle", "oracle/Cargo.lock"),
];
/// The compile input that `neg-altered-compile-input` changes.
const GENERATED: &str = "crates/fquarry-core/src/refusal/generated.rs";

/// `inputs.json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prepared {
    archives: BTreeMap<String, MeasuredArchive>,
    target_triple: String,
    manifest: CleanBuildManifest,
    receipts: BTreeMap<String, WireDigest>,
}

/// Why a case has no positive answer: the reproduction refuses, or this program cannot work here.
enum Stop {
    Refused(PlanEvidenceError),
    Broken(String),
}

impl From<PlanEvidenceError> for Stop {
    fn from(refused: PlanEvidenceError) -> Self {
        Self::Refused(refused)
    }
}

impl From<String> for Stop {
    fn from(broken: String) -> Self {
        Self::Broken(broken)
    }
}

/// What a case gave, before the host goes into its report.
struct Outcome {
    refusal: Option<&'static str>,
    found: String,
    holds: bool,
    resolution: Option<PinResolutionSource>,
    report: Value,
}

impl Outcome {
    fn new(found: String, holds: bool, report: Value) -> Self {
        Self {
            refusal: None,
            found,
            holds,
            resolution: None,
            report,
        }
    }

    fn refused(refusal: &PlanEvidenceError, found: String, holds: bool) -> Self {
        Self {
            refusal: Some(refusal.refusal_code()),
            ..Self::new(found, holds, json!({ "why": refusal.to_string() }))
        }
    }
}

fn at(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

/// The id of the only commit in `pack`, computed by git from the bytes, with every object of its tree present.
fn commit_of_pack(pack: &Path) -> Result<String, String> {
    let folder = TempDir::new().map_err(|e| e.to_string())?;
    let commit = unpack(pack, folder.path(), &["--fsck-objects"])?;
    let whole = ["rev-list", "--objects", "--no-walk", "--quiet", &commit];
    git(folder.path(), &whole, Stdio::null())?;
    Ok(commit)
}

/// What a `.crate` file says of itself.
struct Crate {
    name: String,
    version: String,
    sha256: String,
    /// The commit that `cargo publish` recorded.
    commit: Option<String>,
}

fn read_crate(path: &Path) -> Result<Crate, String> {
    let home = path.parent().unwrap_or(path);
    let tar = |mode: &str, member: Option<&str>| {
        let mut words = vec![OsStr::new(mode), path.as_os_str()];
        words.extend(member.map(OsStr::new));
        tool("tar", home, &words, Stdio::null())
            .and_then(|bytes| String::from_utf8(bytes).map_err(|e| e.to_string()))
    };
    let members = tar("-tzf", None)?;
    let folders: BTreeSet<&str> = members
        .lines()
        .filter_map(|m| m.split('/').next())
        .collect();
    let Some(folder) = folders.first().filter(|_| folders.len() == 1) else {
        return Err(format!("{}: {} top folders", path.display(), folders.len()));
    };
    let manifest: toml::Table = tar("-xzOf", Some(&format!("{folder}/Cargo.toml")))?
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let field = |name: &str| {
        let value = manifest.get("package")?.get(name)?.as_str()?;
        Some(value.to_owned())
    };
    let recorded = format!("{folder}/.cargo_vcs_info.json");
    let commit = if members.lines().any(|member| member == recorded) {
        let info: Value = serde_json::from_str(&tar("-xzOf", Some(&recorded))?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        info["git"]["sha1"].as_str().map(str::to_owned)
    } else {
        None
    };
    let (Some(name), Some(version)) = (field("name"), field("version")) else {
        return Err(format!("{}: no name and version", path.display()));
    };
    let bytes = fs::read(path).map_err(at(path))?;
    Ok(Crate {
        name,
        version,
        sha256: encode_hex(&Sha256::digest(&bytes)),
        commit,
    })
}

/// The network, repositories and credentials that this process can reach.
fn observe(host_id: &str) -> Result<HostObservation, String> {
    let path = Path::new("/proc/self/net/dev");
    let devices = fs::read_to_string(path).map_err(at(path))?;
    let mut host = HostObservation {
        host_id: host_id.to_owned(),
        network_interfaces: devices
            .lines()
            .skip(2)
            .filter_map(|line| line.split_once(':'))
            .map(|(name, _)| name.trim().to_owned())
            .filter(|name| name != "lo")
            .collect(),
        ..HostObservation::default()
    };
    // The search below reads every folder. A host with a network is refused without it.
    if !host.network_interfaces.is_empty() {
        return Ok(host);
    }
    let secret = |name: &str| {
        let name = name.to_ascii_uppercase();
        let words = ["TOKEN", "SECRET", "PASSWORD", "CREDENTIAL", "API_KEY"];
        words.iter().any(|word| name.contains(word))
            || ["SSH_AUTH_SOCK", "SSH_ASKPASS", "GIT_ASKPASS"].contains(&name.as_str())
    };
    host.credentials = std::env::vars_os()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .filter(|name| secret(name))
        .map(|name| format!("environment variable {name}"))
        .collect();
    let (repositories, logins) = search(Path::new("/"));
    host.repositories = repositories;
    host.credentials.extend(logins);
    host.credentials.sort();
    Ok(host)
}

/// The Git repositories below `root` and the files that hold a login, both sorted. `proc`, `sys` and `dev` are left out.
fn search(root: &Path) -> (Vec<String>, Vec<String>) {
    let (mut repositories, mut logins) = (Vec::new(), Vec::new());
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        // What this user cannot open is out of its reach.
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        let mut names = BTreeSet::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type().is_ok_and(|kind| kind.is_dir())
                && !(folder == root && ["proc", "sys", "dev"].contains(&name.as_str()))
            {
                folders.push(entry.path());
            }
            if is_credential(&folder, &name) {
                logins.push(entry.path().display().to_string());
            }
            names.insert(name);
        }
        if names.contains(".git")
            || ["HEAD", "objects", "refs"]
                .iter()
                .all(|n| names.contains(*n))
        {
            repositories.push(folder.display().to_string());
        }
    }
    repositories.sort();
    logins.sort();
    (repositories, logins)
}

/// Whether the file is where git, ssh, gh or cargo keep a login.
fn is_credential(folder: &Path, name: &str) -> bool {
    match folder.file_name().and_then(OsStr::to_str) {
        Some(".ssh") if name.starts_with("id_") && !name.ends_with(".pub") => true,
        Some(".cargo") => ["credentials", "credentials.toml"].contains(&name),
        Some("gh") => name == "hosts.yml",
        Some("git") if folder.ends_with(".config/git") => name == "credentials",
        _ => [".git-credentials", ".netrc"].contains(&name),
    }
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            let mut bytes = Vec::new();
            fs::File::open(entry.path())?.read_to_end(&mut bytes)?;
            fs::write(target, bytes)?; // writable, whatever the mode of the export
        }
    }
    Ok(())
}

struct Reproduction {
    tree: PathBuf,
    runner_kind: String,
    runner_host: String,
    archives: PathBuf,
    pins: String,
    rows: String,
    host: OnceCell<HostObservation>,
    bundle: OnceCell<PlanEvidenceBundle>,
}

impl Reproduction {
    fn host(&self) -> Result<&HostObservation, String> {
        if let Some(host) = self.host.get() {
            return Ok(host);
        }
        let host = observe(&self.runner_host)?;
        Ok(self.host.get_or_init(|| host))
    }

    fn bundle(&self) -> Result<&PlanEvidenceBundle, Stop> {
        if let Some(bundle) = self.bundle.get() {
            return Ok(bundle);
        }
        let path = self.archives.join("inputs.json");
        let prepared: Prepared = serde_json::from_slice(&fs::read(&path).map_err(at(&path))?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let inputs = AssemblyInputs {
            archives: prepared.archives,
            builds: LOCKS
                .iter()
                .map(|(closure, _, lock)| MeasuredBuild {
                    closure: *closure,
                    target_triple: prepared.target_triple.clone(),
                    cargo_lock: (*lock).into(),
                    manifest: prepared.manifest.clone(),
                })
                .collect(),
            receipts: prepared.receipts,
        };
        let bundle = assemble_plan_evidence_bundle(&self.tree, &inputs)?;
        Ok(self.bundle.get_or_init(|| bundle))
    }

    fn pin(&self, commit: &str) -> Result<&ReproduciblePin, Stop> {
        let pins = &self.bundle()?.pins;
        let pin = pins.iter().find(|pin| pin.commit_or_version == commit);
        Ok(pin.ok_or_else(|| PlanEvidenceError::UnresolvedPin(commit.into()))?)
    }

    /// Measure the archive of `pin` in `folder`. No archive there is no measurement.
    fn measure(
        &self,
        folder: &Path,
        pin: &ReproduciblePin,
    ) -> Result<BTreeMap<String, MeasuredArchive>, Stop> {
        let Some(archive) = &pin.archive_bundle else {
            return Ok(BTreeMap::new());
        };
        let path = folder.join(&archive.path);
        let bytes = match fs::read(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(BTreeMap::new()),
            read => read.map_err(at(&path))?,
        };
        let identity = if archive.path.ends_with(".crate") {
            self.identity_of_crate(&path, pin)?
        } else {
            commit_of_pack(&path)?
        };
        let measured = MeasuredArchive {
            digest: blake3_wire_digest(&bytes),
            identity,
        };
        Ok(BTreeMap::from([(archive.path.clone(), measured)]))
    }

    /// `name =X.Y.Z`, and what the archive is instead if a lock file or the pin names other bytes or another source.
    fn identity_of_crate(&self, path: &Path, pin: &ReproduciblePin) -> Result<String, Stop> {
        let found = read_crate(path)?;
        let mut locked = BTreeSet::new();
        for (_, _, lock) in LOCKS {
            let path = self.tree.join(lock);
            let lock: toml::Table = fs::read_to_string(&path)
                .map_err(at(&path))?
                .parse()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            let packages = lock.get("package").and_then(toml::Value::as_array);
            locked.extend(packages.into_iter().flatten().filter_map(|package| {
                let is = |key: &str, value: &str| {
                    package.get(key).and_then(toml::Value::as_str) == Some(value)
                };
                (is("name", &found.name) && is("version", &found.version))
                    .then(|| package.get("checksum")?.as_str().map(str::to_owned))
                    .flatten()
            }));
        }
        let EvidenceStatus::CheckedAtPinnedSource { pin: source, .. } = &pin.evidence_status else {
            return Err(PlanEvidenceError::UnresolvedPin(pin.pin_id.clone()).into());
        };
        let pinned = *source == found.sha256 || Some(source) == found.commit.as_ref();
        let other = locked.iter().any(|checksum| *checksum != found.sha256);
        let identity = format!("{} ={}", found.name, found.version);
        if pinned && !other {
            return Ok(identity);
        }
        Ok(format!("{identity} with SHA-256 {}", found.sha256))
    }

    fn context(
        &self,
        archives: BTreeMap<String, MeasuredArchive>,
    ) -> Result<CleanHostContext, String> {
        Ok(CleanHostContext {
            host: self.host()?.clone(),
            remotes: BTreeMap::new(), // a clean host has no network
            archives,
            programs: BTreeMap::new(),
            tree: self.tree.clone(),
        })
    }

    fn resolve(&self, folder: &Path, pin: &ReproduciblePin) -> Result<PinResolutionSource, Stop> {
        let archives = self.measure(folder, pin)?;
        Ok(resolve_pin(pin, &self.context(archives)?)?)
    }

    fn assemble(&self) -> Result<Outcome, Stop> {
        let bundle = self.bundle()?;
        bundle.verify_bundle_integrity()?;
        require_m0_answers(bundle)?;
        let files = bundle.verify_files(&self.tree)?;
        let again = PlanEvidenceBundle::decode_strict(
            &bundle.to_canonical_jcs_bytes(VERIFY_BUDGET)?,
            VERIFY_BUDGET,
        )?;
        let complete = !bundle.research_scripts.is_empty()
            && !bundle.registries.is_empty()
            && !bundle.sources.is_empty()
            && bundle.pins.iter().all(|pin| pin.archive_bundle.is_some());
        let found = format!(
            "{} pins, {} builds, {} batteries",
            bundle.pins.len(),
            bundle.builds.len(),
            bundle.known_answers.len()
        );
        let report = json!({ "files_verified": files, "bundle": bundle });
        Ok(Outcome::new(found, complete && again == *bundle, report))
    }

    fn resolve_case(&self, step: &str) -> Result<Outcome, Stop> {
        let bundle = self.bundle()?;
        let Some(pin) = bundle.pins.iter().find(|pin| step_of(pin) == step) else {
            return Err(Stop::Broken(format!("unknown case `{step}`")));
        };
        let source = self.resolve(&self.archives, pin)?;
        let archived = matches!(source, PinResolutionSource::BundledArchive { .. });
        let report = json!({ "pin": pin });
        Ok(Outcome {
            resolution: Some(source),
            ..Outcome::new(pin.identity().unwrap_or_default(), archived, report)
        })
    }

    fn rebuild_manifest(&self) -> Result<Outcome, Stop> {
        let builds = &self.bundle()?.builds;
        for build in builds {
            build.verify_tree(&self.tree)?;
        }
        let expected = LOCKS.map(|(closure, _, lock)| (closure, lock));
        let locks = builds
            .iter()
            .map(|build| (build.closure, build.cargo_lock.path.as_str()));
        let found = LOCKS.map(|(_, name, _)| name).join(", ");
        let report = json!({ "manifest_digest": builds.first().map(|b| &b.manifest_digest) });
        Ok(Outcome::new(found, locks.eq(expected), report))
    }

    fn rerun(&self, battery: &str) -> Result<Outcome, Stop> {
        let runner = [self.runner_kind.as_str(), &self.runner_host];
        let programs = programs(battery, &self.tree, runner, &self.pins, &self.rows)?;
        let run = reproduce_battery(self.bundle()?, battery, &programs)?;
        let found = run.outputs_digest.to_string();
        Ok(Outcome::new(found, true, json!({ "run": run })))
    }

    fn premises(&self) -> Result<Outcome, Stop> {
        let bundle = self.bundle()?;
        let missing = validate_premises_and_sources(&bundle.premises, &bundle.sources)?;
        let facts = bundle
            .premises
            .iter()
            .filter(|entry| entry.premise.label == PremiseLabel::Fact)
            .count();
        let report = json!({
            "facts": facts,
            "premises": bundle.premises.len(),
            "sources": bundle.sources.len(),
            "sources_without_receipt": missing,
        });
        let found = "each FACT has evidence, and each missing source is an unresolved premise";
        Ok(Outcome::new(found.into(), facts > 0, report))
    }

    /// Another commit of the same repository in place of the pin: its archive, and then the word `HEAD`.
    fn substituted_head(&self) -> Result<Outcome, Stop> {
        let other = self.pin(FA_MANIFEST_REFERENCE_COMMIT)?;
        let mut pin = self.pin(FA_PIN_FULL_COMMIT)?.clone();
        pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_FULL_COMMIT.into(),
            archive: None,
        };
        pin.archive_bundle.clone_from(&other.archive_bundle);
        let mut head = pin.clone();
        head.commit_or_version = "HEAD".into();
        let named = matches!(
            self.resolve(&self.archives, &head),
            Err(Stop::Refused(PlanEvidenceError::SubstitutedHead { observed, .. })) if observed == "HEAD"
        );
        match self.resolve(&self.archives, &pin) {
            Err(Stop::Refused(
                ref refused @ PlanEvidenceError::SubstitutedHead {
                    ref observed,
                    ref expected,
                    ..
                },
            )) => {
                let found = format!("{observed} stands in for {expected}");
                Ok(Outcome::refused(refused, found, named))
            }
            Err(stop) => Err(stop),
            Ok(source) => Ok(Outcome::new("resolved".into(), false, json!(source))),
        }
    }

    fn missing_archive(&self) -> Result<Outcome, Stop> {
        let empty = TempDir::new().map_err(|e| e.to_string())?;
        let pin = self.pin(FA_PIN_FULL_COMMIT)?;
        match self.resolve(empty.path(), pin) {
            Err(Stop::Refused(
                ref refused @ PlanEvidenceError::MissingArchive {
                    ref archive_path, ..
                },
            )) => {
                let named = pin.archive_bundle.as_ref().map(|archive| &archive.path);
                let holds = named == Some(archive_path);
                Ok(Outcome::refused(refused, pin.pin_id.clone(), holds))
            }
            Err(stop) => Err(stop),
            Ok(source) => Ok(Outcome::new("resolved".into(), false, json!(source))),
        }
    }

    /// A copy of the tree passes, fails with one more byte in a generated source, and fails with one more file.
    fn altered_input(&self) -> Result<Outcome, Stop> {
        let bundle = self.bundle()?;
        let build = bundle
            .builds
            .first()
            .ok_or_else(|| PlanEvidenceError::Incomplete("builds".into()))?;
        let folder = TempDir::new().map_err(|e| e.to_string())?;
        let copy = folder.path().join("tree");
        copy_folder(&self.tree, &copy).map_err(at(&copy))?;
        build.verify_tree(&copy)?;

        let generated = copy.join(GENERATED);
        let original = fs::read(&generated).map_err(at(&generated))?;
        let untracked = generated.with_file_name("untracked.rs");
        fs::write(&untracked, "pub const N: u8 = 1;\n").map_err(at(&untracked))?;
        let also = matches!(
            build.verify_tree(&copy),
            Err(PlanEvidenceError::BuildTreeMismatch { .. })
        );
        fs::write(&generated, [original.as_slice(), b"\n"].concat()).map_err(at(&generated))?;
        match build.verify_tree(&copy) {
            Err(ref refused @ PlanEvidenceError::FileDigestMismatch { ref path, .. }) => {
                Ok(Outcome::refused(refused, path.clone(), also))
            }
            Err(refused) => Err(refused.into()),
            Ok(()) => Ok(Outcome::new("accepted".into(), false, Value::Null)),
        }
    }

    fn outcome(&self, case: &str) -> Result<Outcome, Stop> {
        self.host()?.require_clean()?;
        match case {
            "assemble-bundle" => self.assemble(),
            "rebuild-clean-manifest" => self.rebuild_manifest(),
            "check-premise-tags" => self.premises(),
            "neg-substituted-head" => self.substituted_head(),
            "neg-missing-archive" => self.missing_archive(),
            "neg-altered-compile-input" => self.altered_input(),
            _ => match case.strip_prefix("rerun-") {
                Some(battery) => self.rerun(&battery.to_uppercase()),
                None => self.resolve_case(case),
            },
        }
    }
}

/// `resolve-asupersync-0.7.0` or `resolve-frankensim-1db0c116`.
fn step_of(pin: &ReproduciblePin) -> String {
    format!("resolve-{}", pin.pin_id.replace('@', "-"))
}

impl Cases for Reproduction {
    const MODE: &'static str = "gate-verify-04-m0-v1";

    fn names(&self) -> Vec<String> {
        // Without a bundle no pin has a name, and the first case says why there is none.
        let pins = self.bundle().map_or(Vec::new(), |bundle| {
            bundle.pins.iter().map(step_of).collect()
        });
        let batteries = M0_REPRODUCED_BATTERIES
            .iter()
            .map(|(battery, _)| format!("rerun-{}", battery.to_lowercase()));
        ["assemble-bundle".to_owned()]
            .into_iter()
            .chain(pins)
            .chain(["rebuild-clean-manifest".to_owned()])
            .chain(batteries)
            .chain(
                [
                    "check-premise-tags",
                    "neg-substituted-head",
                    "neg-missing-archive",
                    "neg-altered-compile-input",
                ]
                .map(String::from),
            )
            .collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let outcome = match self.outcome(case) {
            Ok(outcome) => outcome,
            Err(Stop::Refused(refused)) => Outcome::refused(&refused, refused.to_string(), false),
            Err(Stop::Broken(why)) => return Err(why),
        };
        Ok(Finding {
            exit_code: if outcome.refusal.is_some() { 8 } else { 0 },
            refusal_code: outcome.refusal.map(String::from),
            found: outcome.found,
            holds: outcome.holds,
            report: json!({
                "host": self.host()?,
                "resolution": outcome.resolution,
                "details": outcome.report,
            }),
        })
    }
}

fn main() -> ExitCode {
    external_case::run(
        &["--archives", "--pins", "--rows"],
        |mut options: Options| {
            let mut own = options.own.drain(..);
            let mut next = || own.next().expect("one value for each flag");
            Reproduction {
                archives: next().into(),
                pins: next(),
                rows: next(),
                tree: options.tree,
                runner_kind: options.runner_kind,
                runner_host: options.runner_host,
                host: OnceCell::new(),
                bundle: OnceCell::new(),
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use fquarry_verify::gates::bundle::{PathDigest, RunnerKind, RunnerReceipt, ToolchainDigest};
    use fquarry_verify::plan_evidence::BuildRecord;
    use fquarry_wire::canonical::to_jcs_bytes;

    /// The bundle of this repository, without the archives and builds that `bd-057.sh prepare` measures.
    fn own_bundle() -> (PathBuf, PlanEvidenceBundle) {
        let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tree = tree.canonicalize().unwrap();
        let bundle = assemble_plan_evidence_bundle(&tree, &AssemblyInputs::default()).unwrap();
        (tree, bundle)
    }

    /// A clean host with these folders, on which `bundle` is already assembled.
    fn clean_host(tree: &Path, archives: &Path, bundle: PlanEvidenceBundle) -> Reproduction {
        Reproduction {
            tree: tree.to_owned(),
            runner_kind: "RchWorker".into(),
            runner_host: "here".into(),
            archives: archives.to_owned(),
            pins: String::new(),
            rows: String::new(),
            host: OnceCell::from(HostObservation {
                host_id: "here".into(),
                ..HostObservation::default()
            }),
            bundle: OnceCell::from(bundle),
        }
    }

    fn resealed(mut bundle: PlanEvidenceBundle) -> PlanEvidenceBundle {
        bundle.bundle_digest = bundle.compute_bundle_digest().unwrap();
        bundle
    }

    fn refused(answer: Result<Outcome, Stop>) -> Option<PlanEvidenceError> {
        match answer {
            Err(Stop::Refused(refused)) => Some(refused),
            _ => None,
        }
    }

    /// What a control found, its refusal code, and whether it holds.
    fn control(answer: Result<Outcome, Stop>) -> Option<(String, &'static str, bool)> {
        let outcome = answer.ok()?;
        Some((outcome.found, outcome.refusal?, outcome.holds))
    }

    /// A bundle counts only if it is complete, and only with the bytes and the digest that it names.
    #[test]
    fn the_first_case_holds_for_a_whole_bundle_only() {
        let (tree, mut bundle) = own_bundle();
        let asked = |bundle: PlanEvidenceBundle| {
            clean_host(&tree, &tree, bundle).outcome("assemble-bundle")
        };
        assert!(!asked(bundle.clone()).ok().unwrap().holds, "no archives");
        for pin in &mut bundle.pins {
            pin.archive_bundle = Some(PathDigest {
                path: format!("{}.pack", pin.pin_id),
                digest: blake3_wire_digest(b"a pack"),
            });
        }
        let whole = resealed(bundle);
        let outcome = asked(whole.clone()).ok().unwrap();
        assert!(outcome.holds);
        let found = format!("{} pins, 0 builds, 16 batteries", whole.pins.len());
        assert_eq!(outcome.found, found);

        let mut unscripted = whole.clone();
        unscripted.research_scripts.clear();
        assert!(!asked(resealed(unscripted)).ok().unwrap().holds);
        let mut short = whole.clone();
        let lost = short.known_answers.remove(0);
        assert_eq!(
            refused(asked(resealed(short))),
            Some(PlanEvidenceError::Incomplete(format!(
                "battery {} ({})",
                lost.battery_id, lost.gate_id
            )))
        );
        let mut other = whole;
        other.plan.digest = blake3_wire_digest(b"another plan");
        let path = other.plan.path.clone();
        assert!(matches!(
            refused(asked(other.clone())),
            Some(PlanEvidenceError::BundleDigestMismatch { .. })
        ));
        assert!(matches!(
            refused(asked(resealed(other))),
            Some(PlanEvidenceError::FileDigestMismatch { path: named, .. }) if named == path
        ));
    }

    #[test]
    fn premises_and_batteries_answer_from_the_bundle() {
        let (tree, bundle) = own_bundle();
        let asked = |bundle: &PlanEvidenceBundle, case: &str| {
            clean_host(&tree, &tree, bundle.clone()).outcome(case)
        };
        let premises = asked(&bundle, "check-premise-tags").ok().unwrap();
        assert!(premises.holds);
        let missing = premises.report["sources_without_receipt"].as_array();
        assert_eq!(missing.unwrap().len(), bundle.sources.len());
        let mut untagged = bundle.clone();
        let mut entries = untagged.premises.iter_mut();
        let fact = entries.find(|entry| entry.premise.label == PremiseLabel::Fact);
        let fact = fact.unwrap();
        fact.status = None;
        let id = fact.premise.premise_id.clone();
        assert_eq!(
            refused(asked(&untagged, "check-premise-tags")),
            Some(PlanEvidenceError::UntaggedPremise(id))
        );
        let mut without_facts = bundle.clone();
        without_facts
            .premises
            .retain(|entry| entry.premise.label != PremiseLabel::Fact);
        let nothing = asked(&without_facts, "check-premise-tags");
        assert!(!nothing.ok().unwrap().holds);

        // The answer is the digest of the outputs that the stage file registers.
        let mut battery = bundle.known_answers.iter();
        let battery = battery.find(|b| b.battery_id == "BD-021.01").unwrap();
        let registered = to_jcs_bytes(&battery.expected_outputs, VERIFY_BUDGET).unwrap();
        let rerun = asked(&bundle, "rerun-bd-021.01").ok().unwrap();
        assert!(rerun.holds);
        assert_eq!(rerun.found, blake3_wire_digest(&registered).to_string());
        assert_eq!(
            refused(asked(&bundle, "rerun-bd-099")),
            Some(PlanEvidenceError::Incomplete("battery BD-099".into()))
        );
    }

    /// A pack proves its pin. The pack of another commit, no pack and the word `HEAD` do not.
    #[test]
    fn a_pin_resolves_from_its_own_pack_only() {
        let folder = TempDir::new().unwrap();
        let ([commit, tree, blob], pack) = one_commit(folder.path());
        let path = pack(&[&commit, &tree, &blob]);
        let archive = PathDigest {
            path: path.file_name().unwrap().to_str().unwrap().into(),
            digest: blake3_wire_digest(&fs::read(&path).unwrap()),
        };
        let pin = |name: &str, commit: &str, archive: &PathDigest| ReproduciblePin {
            pin_id: name.into(),
            commit_or_version: commit.into(),
            remote_locator: None,
            archive_bundle: Some(archive.clone()),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: commit.into(),
                archive: None,
            },
            reference_only: false,
        };
        let absent = PathDigest {
            path: "fa.pack".into(),
            digest: archive.digest.clone(),
        };
        let own = pin("own@1", &commit, &archive);
        let fa = pin("fa@455fd0fd", FA_PIN_FULL_COMMIT, &absent);
        let other = pin("fa@f32c64a6", FA_MANIFEST_REFERENCE_COMMIT, &archive);
        let (_, bundle) = own_bundle();
        let asked = |pins: [&ReproduciblePin; 3], case: &str| {
            let pins = pins.map(Clone::clone).to_vec();
            let bundle = PlanEvidenceBundle {
                pins,
                ..bundle.clone()
            };
            clean_host(folder.path(), folder.path(), bundle).outcome(case)
        };
        let pins = [&own, &fa, &other];

        let resolved = asked(pins, "resolve-own-1").ok().unwrap();
        assert!(resolved.holds);
        assert_eq!(resolved.found, commit);
        assert_eq!(resolved.resolution.unwrap().resolved_id(), commit);
        assert!(matches!(
            refused(asked(pins, "resolve-fa-455fd0fd")),
            Some(PlanEvidenceError::MissingArchive { .. })
        ));
        assert!(matches!(asked(pins, "resolve-own-2"), Err(Stop::Broken(_))));

        let stands_in = format!("{commit} stands in for {FA_PIN_FULL_COMMIT}");
        assert_eq!(
            control(asked(pins, "neg-substituted-head")),
            Some((stands_in, "FQUARRY-REF-232", true))
        );
        assert_eq!(
            control(asked(pins, "neg-missing-archive")),
            Some(("fa@455fd0fd".into(), "FQUARRY-REF-233", true))
        );
        // A control that meets another fault than its own is no answer.
        let mut unread = other.clone();
        unread.archive_bundle = Some(absent.clone());
        assert!(matches!(
            refused(asked([&own, &fa, &unread], "neg-substituted-head")),
            Some(PlanEvidenceError::MissingArchive { .. })
        ));
        let mut bare = fa.clone();
        bare.archive_bundle = None;
        assert_eq!(
            refused(asked([&own, &bare, &other], "neg-missing-archive")),
            Some(PlanEvidenceError::UnresolvedPin("fa@455fd0fd".into()))
        );
        assert_eq!(
            refused(asked([&own, &own, &own], "neg-missing-archive")),
            Some(PlanEvidenceError::UnresolvedPin(FA_PIN_FULL_COMMIT.into()))
        );
    }

    /// Three lock files and one generated source, and the builds that were measured on them.
    fn measured_tree(tree: &Path) -> Vec<BuildRecord> {
        let paths = LOCKS.map(|(_, _, lock)| lock).into_iter();
        let digests: BTreeMap<String, WireDigest> = paths
            .chain([GENERATED])
            .map(|path| {
                fs::create_dir_all(tree.join(path).parent().unwrap()).unwrap();
                fs::write(tree.join(path), path).unwrap();
                (path.to_owned(), blake3_wire_digest(path.as_bytes()))
            })
            .collect();
        let file = |path: &str| PathDigest {
            path: path.into(),
            digest: digests[path].clone(),
        };
        let toolchain = ToolchainDigest {
            channel: "1.100.0".into(),
            digest: blake3_wire_digest(b"toolchain"),
        };
        let manifest = CleanBuildManifest {
            source_tree: CleanBuildManifest::compute_source_tree_digest(&digests).unwrap(),
            generated_sources: vec![file(GENERATED)],
            allowlisted_env: vec![],
            build_scripts_and_proc_macros: vec![],
            toolchain: toolchain.clone(),
            lock_checksums: digests["Cargo.lock"].clone(),
            feature_union: blake3_wire_digest(b"features"),
            runner: RunnerReceipt {
                kind: RunnerKind::RchWorker,
                host: "worker-1".into(),
                toolchain,
                clean_input_manifest: None,
            },
        };
        LOCKS
            .map(|(closure, _, lock)| BuildRecord {
                closure,
                target_triple: "x86_64-unknown-linux-gnu".into(),
                cargo_lock: file(lock),
                manifest: manifest.clone(),
                manifest_digest: manifest.digest().unwrap(),
            })
            .to_vec()
    }

    #[test]
    fn a_tree_is_the_measured_one_to_the_last_byte_and_file() {
        let folder = TempDir::new().unwrap();
        let tree = folder.path();
        let builds = measured_tree(tree);
        let (_, bundle) = own_bundle();
        let asked = |builds: &[BuildRecord], case: &str| {
            let bundle = PlanEvidenceBundle {
                builds: builds.to_vec(),
                ..bundle.clone()
            };
            clean_host(tree, tree, bundle).outcome(case)
        };
        let rebuilt = |builds: &[BuildRecord]| asked(builds, "rebuild-clean-manifest");
        let altered = |builds: &[BuildRecord]| asked(builds, "neg-altered-compile-input");
        let other_tree = |answer| {
            matches!(
                refused(answer),
                Some(PlanEvidenceError::BuildTreeMismatch { .. })
            )
        };
        let whole = rebuilt(&builds).ok().unwrap();
        assert_eq!(
            (whole.found.as_str(), whole.holds),
            ("main, ingest, oracle", true)
        );
        assert!(!rebuilt(&builds[..2]).ok().unwrap().holds);
        assert_eq!(
            control(altered(&builds)),
            Some((GENERATED.into(), "FQUARRY-REF-232", true))
        );
        assert_eq!(
            refused(altered(&[])),
            Some(PlanEvidenceError::Incomplete("builds".into()))
        );
        // The control names the file only if the manifest lists it as generated.
        let mut unlisted = builds.clone();
        for build in &mut unlisted {
            build.manifest.generated_sources.clear();
            build.manifest_digest = build.manifest.digest().unwrap();
        }
        assert!(other_tree(altered(&unlisted)));

        // The control changed a copy, so this tree still is the measured one until it gets a file more.
        assert!(rebuilt(&builds).ok().unwrap().holds);
        fs::write(tree.join("build.rs"), "").unwrap();
        assert!(other_tree(rebuilt(&builds)));
        assert!(other_tree(altered(&builds)));
    }

    #[test]
    fn a_finding_has_its_code_and_a_host_with_a_network_gets_no_answer() {
        let (tree, bundle) = own_bundle();
        let pins = bundle.pins.len();
        let mut here = clean_host(&tree, &tree, bundle);
        let names = here.names();
        assert_eq!(names.len(), 1 + pins + 1 + 16 + 4);
        assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
        let found = |here: &Reproduction, case: &str| {
            let finding = here.run(case).unwrap();
            (finding.exit_code, finding.refusal_code, finding.holds)
        };
        let not_covered = || (8, Some("FQUARRY-REF-233".to_owned()), false);
        assert_eq!(found(&here, "check-premise-tags"), (0, None, true));
        assert_eq!(found(&here, "rerun-bd-099"), not_covered());
        assert!(here.run("another-case").is_err());

        let connected = HostObservation {
            network_interfaces: vec!["eth0".into()],
            ..here.host().unwrap().clone()
        };
        here.host = OnceCell::from(connected);
        assert_eq!(found(&here, "check-premise-tags"), not_covered());
    }

    #[test]
    fn logins_are_found_where_the_tools_keep_them() {
        let found = |path: &str| {
            let path = Path::new(path);
            is_credential(
                path.parent().unwrap(),
                path.file_name().unwrap().to_str().unwrap(),
            )
        };
        for path in [
            "/root/.ssh/id_ed25519",
            "/home/a/.cargo/credentials.toml",
            "/home/a/.config/gh/hosts.yml",
            "/home/a/.config/git/credentials",
            "/home/a/.netrc",
            "/home/a/.git-credentials",
        ] {
            assert!(found(path), "{path}");
        }
        for path in [
            "/root/.ssh/id_ed25519.pub",
            "/root/.ssh/known_hosts",
            "/usr/share/git/credentials",
            "/home/a/.cargo/config.toml",
        ] {
            assert!(!found(path), "{path}");
        }
    }

    /// A repository below `home` with one commit of one file: the ids of the commit, its tree and its blob, and what
    /// makes a pack of some of them.
    fn one_commit(home: &Path) -> ([String; 3], impl Fn(&[&str]) -> PathBuf) {
        let work = home.join("work");
        let run = |args: &[&str], stdin: Stdio| {
            let mut words = vec![OsStr::new("-C"), work.as_os_str()];
            words.extend(args.iter().map(OsStr::new));
            let text = String::from_utf8(tool("git", home, &words, stdin).unwrap()).unwrap();
            text.trim().to_owned()
        };
        fs::create_dir(&work).unwrap();
        run(&["init", "-q"], Stdio::null());
        fs::write(work.join("a.txt"), "a\n").unwrap();
        run(&["add", "a.txt"], Stdio::null());
        let author = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
        run(
            &[&author[..], &["commit", "-q", "-m", "one"]].concat(),
            Stdio::null(),
        );
        let commit = run(&["rev-parse", "HEAD"], Stdio::null());
        let tree = run(&["rev-parse", "HEAD^{tree}"], Stdio::null());
        let blob = run(&["rev-parse", "HEAD:a.txt"], Stdio::null());
        let pack = move |objects: &[&str]| {
            let list = home.join(format!("{}.list", objects.len()));
            fs::write(&list, format!("{}\n", objects.join("\n"))).unwrap();
            let words = [
                OsStr::new("-C"),
                work.as_os_str(),
                OsStr::new("pack-objects"),
                OsStr::new("--stdout"),
                OsStr::new("-q"),
            ];
            let bytes = tool("git", home, &words, fs::File::open(&list).unwrap().into()).unwrap();
            let path = list.with_extension("pack");
            fs::write(&path, bytes).unwrap();
            path
        };
        ([commit, tree, blob], pack)
    }

    /// Git names the commit of a pack from its bytes, and a pack that lost a file of the commit is refused.
    #[test]
    fn a_pack_proves_its_commit_only_when_complete() {
        let folder = TempDir::new().unwrap();
        let ([commit, tree, blob], pack) = one_commit(folder.path());
        let whole = pack(&[&commit, &tree, &blob]);
        assert_eq!(commit_of_pack(&whole), Ok(commit.clone()));
        assert!(commit_of_pack(&pack(&[&commit, &tree])).is_err());
        assert!(
            commit_of_pack(&pack(&[&tree]))
                .unwrap_err()
                .contains("0 commits")
        );

        let mut altered = fs::read(&whole).unwrap();
        let middle = altered.len() / 2;
        altered[middle] ^= 1;
        fs::write(&whole, altered).unwrap();
        assert!(commit_of_pack(&whole).is_err());
    }

    #[test]
    fn the_search_finds_repositories_and_logins_below_its_root() {
        let folder = TempDir::new().unwrap();
        let root = folder.path();
        for made in ["clone/.git", "bare/objects", "bare/refs", "half/refs"] {
            fs::create_dir_all(root.join(made)).unwrap();
        }
        fs::create_dir_all(root.join("home/.ssh")).unwrap();
        fs::create_dir_all(root.join("home/sys")).unwrap();
        fs::create_dir(root.join("sys")).unwrap();
        for file in [
            "bare/HEAD",
            "half/HEAD",
            "home/.ssh/id_rsa",
            "home/sys/.netrc",
            "sys/.netrc",
        ] {
            fs::write(root.join(file), "").unwrap();
        }
        let below = |names: [&str; 2]| names.map(|name| root.join(name).display().to_string());
        let (repositories, logins) = search(root);
        assert_eq!(repositories, below(["bare", "clone"]));
        assert_eq!(logins, below(["home/.ssh/id_rsa", "home/sys/.netrc"]));
    }

    /// Linux gives a real network card a `device` entry below `/sys/class/net`.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_host_is_seen_with_every_network_card_and_without_its_loopback() {
        let host = observe("here").unwrap();
        assert_eq!(host.host_id, "here");
        assert!(!host.network_interfaces.contains(&"lo".to_owned()));
        for card in fs::read_dir("/sys/class/net").unwrap().flatten() {
            if card.path().join("device").exists() {
                let name = card.file_name().to_string_lossy().into_owned();
                assert!(host.network_interfaces.contains(&name), "{name}");
            }
        }
    }

    #[test]
    fn a_copied_folder_is_whole_and_writable() {
        let folder = TempDir::new().unwrap();
        let (from, to) = (folder.path().join("from"), folder.path().join("to"));
        fs::create_dir_all(from.join("sub/empty")).unwrap();
        fs::write(from.join("sub/a"), "a\n").unwrap();
        let mut sealed = fs::metadata(from.join("sub/a")).unwrap().permissions();
        sealed.set_readonly(true);
        fs::set_permissions(from.join("sub/a"), sealed).unwrap();

        copy_folder(&from, &to).unwrap();
        assert!(to.join("sub/empty").is_dir());
        assert_eq!(fs::read(to.join("sub/a")).unwrap(), b"a\n");
        fs::write(to.join("sub/a"), "b\n").unwrap();
        assert_eq!(fs::read(from.join("sub/a")).unwrap(), b"a\n");
        assert!(copy_folder(&from, &to).is_err()); // never into a folder that is there
    }

    const MANIFEST: &str = "[package]\nname = \"a\"\nversion = \"1.2.3\"\n";
    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// A gzipped tar with `members`, as `cargo publish` makes it, and its SHA-256 as `shasum` sees it.
    fn packed(home: &Path, members: &[(&str, &str)]) -> (PathBuf, String) {
        let path = home.join("a.crate");
        let mut words = vec![OsStr::new("-czf"), path.as_os_str()];
        words.extend([OsStr::new("-C"), home.as_os_str()]);
        for (name, text) in members {
            fs::create_dir_all(home.join(name).parent().unwrap()).unwrap();
            fs::write(home.join(name), text).unwrap();
            words.push(OsStr::new(name));
        }
        tool("tar", home, &words, Stdio::null()).unwrap();
        let words = [OsStr::new("-a"), OsStr::new("256"), path.as_os_str()];
        let said = tool("shasum", home, &words, Stdio::null()).unwrap();
        let sum = String::from_utf8(said).unwrap()[..64].to_owned();
        (path, sum)
    }

    #[test]
    fn a_crate_is_what_its_own_files_say() {
        let recorded = format!(r#"{{"git": {{"sha1": "{COMMIT}"}}, "path_in_vcs": ""}}"#);
        let published = ("a-1.2.3/.cargo_vcs_info.json", recorded.as_str());
        let manifest = ("a-1.2.3/Cargo.toml", MANIFEST);
        for (members, commit) in [
            (vec![manifest, published], Some(COMMIT)),
            (vec![manifest], None),
        ] {
            let folder = TempDir::new().unwrap();
            let (path, sum) = packed(folder.path(), &members);
            let found = read_crate(&path).unwrap();
            assert_eq!((&*found.name, &*found.version), ("a", "1.2.3"));
            assert_eq!((found.sha256, found.commit.as_deref()), (sum, commit));
        }
        for (members, why) in [
            (vec![manifest, ("b/Cargo.toml", MANIFEST)], "2 top folders"),
            (
                vec![("a/Cargo.toml", "[package]\nname = \"a\"\n")],
                "no name and version",
            ),
            (vec![("a/lib.rs", "")], "tar: "),
        ] {
            let folder = TempDir::new().unwrap();
            let said = read_crate(&packed(folder.path(), &members).0).err();
            assert!(said.as_ref().is_some_and(|s| s.contains(why)), "{said:?}");
        }
    }

    /// A crate proves its version only with the checksum of every lock file that has it and the source of its pin.
    #[test]
    fn a_crate_counts_only_with_the_locked_checksum_and_the_pinned_source() {
        let folder = TempDir::new().unwrap();
        let home = folder.path();
        let recorded = format!(r#"{{"git": {{"sha1": "{COMMIT}"}}}}"#);
        let (path, sum) = packed(
            home,
            &[
                ("a-1.2.3/Cargo.toml", MANIFEST),
                ("a-1.2.3/.cargo_vcs_info.json", &recorded),
            ],
        );
        let other = "0".repeat(64);
        let lock = |file: &str, version: &str, checksum: &str| {
            let text = format!(
                "[[package]]\nname = \"a\"\nversion = \"{version}\"\nchecksum = \"{checksum}\"\n"
            );
            fs::create_dir_all(home.join(file).parent().unwrap()).unwrap();
            fs::write(home.join(file), text).unwrap();
        };
        lock("Cargo.lock", "1.2.3", &sum);
        lock("ingest/Cargo.lock", "1.2.3", &sum);
        lock("oracle/Cargo.lock", "1.2.4", &other); // another version says nothing about this one
        let here = Reproduction {
            tree: home.to_owned(),
            runner_kind: String::new(),
            runner_host: String::new(),
            archives: home.to_owned(),
            pins: String::new(),
            rows: String::new(),
            host: OnceCell::new(),
            bundle: OnceCell::new(),
        };
        let bytes = fs::read(&path).unwrap();
        let pinned = |evidence_status| ReproduciblePin {
            pin_id: "a@1.2.3".into(),
            commit_or_version: "=1.2.3".into(),
            remote_locator: None,
            archive_bundle: Some(PathDigest {
                path: "a.crate".into(),
                digest: blake3_wire_digest(&bytes),
            }),
            evidence_status,
            reference_only: false,
        };
        let checked = |source: &str| {
            pinned(EvidenceStatus::CheckedAtPinnedSource {
                pin: source.into(),
                archive: None,
            })
        };
        let identity = |pin: &ReproduciblePin| here.identity_of_crate(&path, pin).ok();
        let right = Some("a =1.2.3".to_owned());
        let wrong = Some(format!("a =1.2.3 with SHA-256 {sum}"));
        assert_eq!(identity(&checked(&sum)), right);
        assert_eq!(identity(&checked(COMMIT)), right);
        assert_eq!(identity(&checked(&other)), wrong);
        let unchecked = pinned(EvidenceStatus::NotReproducedHere { why: "x".into() });
        assert!(matches!(
            here.identity_of_crate(&path, &unchecked),
            Err(Stop::Refused(PlanEvidenceError::UnresolvedPin(_)))
        ));

        let mut pin = checked(&sum);
        assert_eq!(step_of(&pin), "resolve-a-1.2.3");
        let measured = here.measure(home, &pin).ok().unwrap();
        assert_eq!(
            measured["a.crate"].digest,
            pin.archive_bundle.clone().unwrap().digest
        );
        assert_eq!(measured["a.crate"].identity, "a =1.2.3");
        assert!(
            here.measure(&home.join("ingest"), &pin)
                .ok()
                .unwrap()
                .is_empty()
        );
        pin.archive_bundle = None;
        assert!(here.measure(home, &pin).ok().unwrap().is_empty());

        lock("ingest/Cargo.lock", "1.2.3", &other);
        assert_eq!(identity(&checked(&sum)), wrong);
    }
}
