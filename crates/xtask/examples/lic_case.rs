#![forbid(unsafe_code)]
//! GATE-LIC-01 M0 (BD-019.01), the suite's licence and the owner's dispositions, for `tests/e2e/lib/battery.sh` and for
//! the verifier's rerun. `xtask::external_case` describes the options, and `gate-lic-01/cases.toml` says what each M0
//! workflow is.
//!
//! A case builds a workflow from that file and from the LICENSE files of the pinned commits, and asks `G-LIC-RIDER` to
//! admit it under the row that the registry has for it. Nothing here signs as the owner.
//!
//! `--archives` is the folder that `tests/e2e/bd-019.01.sh prepare` filled: `packs/` with the Git objects that prove
//! the LICENSE and the Cargo.toml of each commit, and `inputs.json` with the digest of each pack.
//!
//! `lic_case sources TREE ARCHIVES FOLDER` writes these two files of every target to `FOLDER/<target>/`, for
//! `xtask check-rider resolve`.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};

use ed25519_dalek::SigningKey;
use fquarry_core::data_contract::rider::{
    AccessPath, AccessPlanSpec, ArtifactAllowlistSpec, EpochRef, FaFixtureReceiptOutcome,
    GateEvaluationMode, OpenLic1PermissionStatus, PermissionReceiptRef, PrincipalId,
    RegistryDispositionEntry, ResolvedClosureManifest, ResolvedLicenseTarget, ReviewSignatureCheck,
    RiderDisposition, RiderDispositionRegistry, RiderRefusal, TargetIdentityKind,
    TargetResolutionInput, TrustedReviewIdentity, WorkflowExecutionRequest, WorkflowRef,
    evaluate_g_lic_rider_with_mode, recheck_fa_fixture_workflow_with_mode,
};
use fquarry_wire::steplog::blake3_digest;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};
use xtask::rider::{
    EphemeralTestSigner, cross_check_stack_lock, naive_spdx_only_classification,
    owner_review_identity, parse_rider_registry_toml, resolve_target_from_source_dir,
    sign_registry, verify_disposition_signature_for_mode,
};
use xtask::stack_use::parse_and_validate_stack_lock;

mod packs;

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-lic-01/cases.toml";
const LOCKS: [(&str, &str); 3] = [
    ("ingest", "ingest/Cargo.lock"),
    ("main", "Cargo.lock"),
    ("oracle", "oracle/Cargo.lock"),
];

/// `cases.toml` says what each of these is. A field with an underscore is for `derive_stages.py` alone: this program
/// must not know the answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    at: i64,
    epoch: EpochRef,
    #[serde(rename = "valid")]
    _valid: IgnoredAny,
    #[serde(rename = "licence")]
    _licence: IgnoredAny,
    commits: BTreeMap<String, Commit>,
    targets: BTreeMap<String, [String; 5]>,
    locked: Locked,
    workflows: BTreeMap<String, Workflow>,
    cases: Vec<Case>,
    with_owner: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Commit {
    id: String,
    tag: Option<String>,
    #[serde(default, rename = "says")]
    _says: IgnoredAny,
}

#[derive(Deserialize)]
struct Locked {
    suite: Vec<String>,
    #[serde(flatten)]
    closures: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workflow {
    closure: String,
    targets: Vec<String>,
    actors: Vec<PrincipalId>,
    beneficiaries: Vec<PrincipalId>,
    access: AccessPath,
    network: String,
    artifacts: Vec<String>,
    #[serde(default)]
    receipts: Vec<String>,
}

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    workflow: Option<String>,
    #[serde(default)]
    change: Change,
    #[serde(default)]
    row_too: bool,
    #[serde(default)]
    permission: bool,
    #[serde(default)]
    signed: Signed,
    #[serde(default, rename = "refused")]
    _refused: IgnoredAny,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Change {
    workflow: Option<WorkflowRef>,
    without: Option<String>,
    commit: Option<String>,
    licence_byte: Option<usize>,
    actors: Option<Vec<PrincipalId>>,
    beneficiaries: Option<Vec<PrincipalId>>,
    access: Option<AccessPath>,
    harness: bool,
    network: Option<String>,
    artifacts: Option<Vec<String>>,
    at: Option<i64>,
    epoch: Option<EpochRef>,
    no_distribution_targets: bool,
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Signed {
    #[default]
    Owner,
    Digit,
    Other,
    OtherAsOwner,
    Test,
    TestAsOwner,
}

fn text(e: impl Display) -> String {
    e.to_string()
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_toml<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    toml::from_str(&String::from_utf8(read(path)?).map_err(text)?)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The name of an enum's value in the registries.
fn word(value: &impl Serialize) -> Result<String, String> {
    match serde_json::to_value(value).map_err(text)? {
        Value::String(word) => Ok(word),
        other => Err(format!("{other} is no name")),
    }
}

/// Write LICENSE and Cargo.toml of every target to `folder/<target>/`, out of packs whose commit git computes to be the
/// pinned one.
fn write_sources(given: &Given, archives: &Path, folder: &Path) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Prepared {
        archives: BTreeMap<String, Archive>,
    }
    #[derive(Deserialize)]
    struct Archive {
        digest: String,
    }
    let listed = archives.join("inputs.json");
    let listed: Prepared = serde_json::from_slice(&read(&listed)?)
        .map_err(|e| format!("{}: {e}", listed.display()))?;
    for (name, Commit { id, .. }) in &given.commits {
        let repository = name.split(' ').next().unwrap_or(name);
        let short = id.get(..8).ok_or("a commit id is too short")?;
        let pack = format!("packs/{repository}-{short}.pack");
        let digest = blake3_digest(&read(&archives.join(&pack))?).to_string();
        if listed.archives.get(&pack).map(|each| &each.digest) != Some(&digest) {
            return Err(format!("{pack} is not the one that inputs.json lists"));
        }
        let home = TempDir::new().map_err(text)?;
        let found = packs::unpack(&archives.join(&pack), home.path(), &[])?;
        if found != *id {
            return Err(format!("{pack} holds commit {found}, not {id}"));
        }
        for file in ["LICENSE", "Cargo.toml"] {
            let object = format!("{id}:{file}");
            let bytes = packs::git(home.path(), &["cat-file", "blob", &object], Stdio::null())?;
            for (key, _) in given.targets.iter().filter(|(_, [of, ..])| of == name) {
                fs::create_dir_all(folder.join(key)).map_err(text)?;
                fs::write(folder.join(key).join(file), &bytes).map_err(text)?;
            }
        }
    }
    Ok(())
}

struct Gate {
    tree: PathBuf,
    given: Given,
    sources: TempDir,
    /// `registries/rider_dispositions.toml`, as it is and read.
    signed_text: String,
    registry: RiderDispositionRegistry,
    /// Nobody, as long as the owner has not signed.
    owner: Option<TrustedReviewIdentity>,
}

impl Gate {
    fn open(options: Options) -> Result<Self, String> {
        let given = read_toml(&options.tree.join(GIVEN))?;
        let sources = TempDir::new().map_err(text)?;
        write_sources(&given, Path::new(&options.own[0]), sources.path())?;
        let registries = options.tree.join("registries");
        let signed_text = read(&registries.join("rider_dispositions.toml"))?;
        let signed_text = String::from_utf8(signed_text).map_err(text)?;
        Ok(Self {
            registry: parse_rider_registry_toml(&signed_text).map_err(text)?,
            owner: owner_review_identity(&read(&registries.join("rider_trust.json"))?)
                .map_err(text)?,
            tree: options.tree,
            given,
            sources,
            signed_text,
        })
    }

    /// The target as the pinned source has it. With `other_byte`, that byte of its LICENSE is another one.
    fn target(
        &self,
        key: &str,
        other_byte: Option<usize>,
    ) -> Result<ResolvedLicenseTarget, String> {
        let row = self.given.targets.get(key);
        let [commit, component, closure, posture, locator] =
            row.ok_or_else(|| format!("no target {key}"))?;
        let pin = self.given.commits.get(commit);
        let pin = pin.ok_or_else(|| format!("no commit {commit}"))?;
        let locator = match locator.strip_prefix("crates.io#") {
            Some(name) => format!("registry+https://github.com/rust-lang/crates.io-index#{name}"),
            None if locator == "github" => {
                format!("https://github.com/Dicklesworthstone/{component}.git")
            }
            None => locator.clone(),
        };
        let input = TargetResolutionInput {
            target_key: key,
            component,
            closure,
            posture,
            pin_commit: &pin.id,
            identity_kind: match pin.tag {
                Some(_) => TargetIdentityKind::ReleaseTag,
                None => TargetIdentityKind::InspectedHead,
            },
            release_tag: pin.tag.as_deref(),
            source_locator: &locator,
            manifest_spdx_claim: None,
        };
        let source = self.sources.path().join(key);
        let Some(place) = other_byte else {
            return resolve_target_from_source_dir(&input, &source).map_err(text);
        };
        let mut licence = read(&source.join("LICENSE"))?;
        *licence.get_mut(place).ok_or("LICENSE is not that long")? ^= 1;
        let altered = TempDir::new().map_err(text)?;
        fs::write(altered.path().join("LICENSE"), licence).map_err(text)?;
        resolve_target_from_source_dir(&input, altered.path()).map_err(text)
    }

    /// What the LICENSE of a target is, next to what its Cargo.toml would make of it.
    fn licence(&self, key: &str) -> Result<Finding, String> {
        let target = self.target(key, None)?;
        let by_manifest = naive_spdx_only_classification(target.manifest_spdx_claim.as_deref());
        let found = format!(
            "{} by LICENSE {}, {} by Cargo.toml",
            word(&target.classification)?,
            target.license_sha256,
            word(&by_manifest)?
        );
        let registered = self.registry.targets.iter().find(|t| t.target_key == key);
        let holds = registered == Some(&target);
        Ok(finding(None, found, holds, report(None, &[target], None)))
    }

    /// The registry has these rows and no others, so nobody can add a workflow that no case looks at.
    fn registered(&self) -> Finding {
        let mut targets: Vec<&str> = self
            .registry
            .targets
            .iter()
            .map(|t| &*t.target_key)
            .collect();
        let mut workflows: Vec<&str> = self
            .registry
            .dispositions
            .iter()
            .map(|row| row.workflow.as_str())
            .collect();
        targets.sort_unstable();
        workflows.sort_unstable();
        let found = format!(
            "targets {}; workflows {}",
            targets.join(", "),
            workflows.join(", ")
        );
        finding(None, found, true, report(None, &[], None))
    }

    /// Every suite package that a lock file resolves, and whether a target covers its licence.
    fn locked(&self) -> Result<Finding, String> {
        #[derive(Deserialize)]
        struct Lock {
            package: Vec<Package>,
        }
        #[derive(Deserialize)]
        struct Package {
            name: String,
            version: String,
        }
        let Locked { suite, closures } = &self.given.locked;
        let (mut found, mut holds) = (Vec::new(), true);
        for (closure, path) in LOCKS {
            let mut lock: Lock = read_toml(&self.tree.join(path))?;
            lock.package
                .retain(|each| suite.iter().any(|start| each.name.starts_with(start)));
            let mut names = Vec::new();
            for Package { name, version } in &lock.package {
                let component = closures.get(closure).and_then(|given| given.get(name));
                let mut targets = self.registry.targets.iter();
                holds &= targets.any(|t| t.closure == closure && Some(&t.component) == component);
                names.push(format!("{name} {version}"));
            }
            names.sort();
            let names = if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            };
            found.push(format!("{closure}: {names}"));
        }
        Ok(finding(
            None,
            found.join("; "),
            holds,
            report(None, &[], None),
        ))
    }

    /// `franken-stack.lock` against the registry, as it is or with each target missing in turn.
    fn stack_lock(&self, one_missing: bool) -> Result<Finding, String> {
        let lock = String::from_utf8(read(&self.tree.join("franken-stack.lock"))?).map_err(text)?;
        let lock = parse_and_validate_stack_lock(&lock).map_err(|e| format!("{e:?}"))?;
        let mut refusal = cross_check_stack_lock(&self.registry, &lock).err();
        for missing in self.registry.targets.iter().filter(|_| one_missing) {
            let mut registry = self.registry.clone();
            registry.targets.retain(|target| target != missing);
            refusal = cross_check_stack_lock(&registry, &lock).err();
            if refusal.is_none() {
                let found = format!("nobody misses {}", missing.target_key);
                return Ok(finding(None, found, false, report(None, &[], None)));
            }
        }
        let found = match &refusal {
            Some(refusal) => word(&refusal.reason)?,
            None => "every pin has its licence target".into(),
        };
        let report = report(None, &[], refusal.as_ref());
        Ok(finding(refusal.as_ref(), found, true, report))
    }

    fn case(&self, name: &str) -> Result<Case, String> {
        if let Some(workflow) = name.strip_prefix("admit-")
            && self.given.workflows.contains_key(workflow)
        {
            return Ok(Case {
                name: name.into(),
                workflow: Some(workflow.into()),
                ..Case::default()
            });
        }
        let mut cases = self.given.cases.iter().chain(&self.given.with_owner);
        cases
            .find(|case| case.name == name)
            .cloned()
            .ok_or_else(|| format!("no case {name}"))
    }

    /// The workflow of `cases.toml` with the case's change.
    fn request(&self, name: &str, change: &Change) -> Result<WorkflowExecutionRequest, String> {
        let flow = &self.given.workflows[name];
        let mut targets = Vec::new();
        for key in flow
            .targets
            .iter()
            .filter(|key| Some(*key) != change.without.as_ref())
        {
            let other_byte = change.licence_byte.filter(|_| targets.is_empty());
            targets.push(self.target(key, other_byte)?);
        }
        if let Some(short) = &change.commit {
            let pinned = targets.iter_mut().find(|t| t.pin_commit.starts_with(short));
            pinned
                .ok_or("no target has that commit")?
                .pin_commit
                .clone_from(short);
        }
        let workflow = change.workflow.clone().unwrap_or(WorkflowRef(name.into()));
        Ok(WorkflowExecutionRequest {
            workflow: workflow.clone(),
            closure_manifest: ResolvedClosureManifest {
                workflow,
                closure: flow.closure.clone(),
                targets,
            },
            actors: change.actors.as_ref().unwrap_or(&flow.actors).clone(),
            beneficiaries: change
                .beneficiaries
                .as_ref()
                .unwrap_or(&flow.beneficiaries)
                .clone(),
            access_plan_spec: AccessPlanSpec {
                access_path: change.access.as_ref().unwrap_or(&flow.access).clone(),
                external_harness_access: change.harness,
                network_egress: change.network.as_ref().unwrap_or(&flow.network).clone(),
            },
            artifact_allowlist_spec: ArtifactAllowlistSpec {
                artifacts: change.artifacts.as_ref().unwrap_or(&flow.artifacts).clone(),
            },
            current_utc: change.at.unwrap_or(self.given.at),
            current_revocation_epoch: change.epoch.as_ref().unwrap_or(&self.given.epoch).clone(),
            has_empty_distribution_targets: change.no_distribution_targets,
        })
    }

    fn admission(&self, case: &Case) -> Result<Finding, String> {
        let name = case.workflow.as_deref().unwrap_or("m0.main_build");
        let flow = self
            .given
            .workflows
            .get(name)
            .ok_or_else(|| format!("no workflow {name}"))?;
        let request = self.request(name, &case.change)?;
        let mut row = row(&self.registry, name)?;
        if case.row_too {
            row.actors.clone_from(&request.actors);
            row.beneficiaries.clone_from(&request.beneficiaries);
            row.access_plan = request.access_plan_spec.canonical_digest().map_err(text)?;
            row.artifact_allowlist = request
                .artifact_allowlist_spec
                .canonical_digest()
                .map_err(text)?;
        }
        if case.permission {
            row.licensor_permission = Some(PermissionReceiptRef {
                permission_id: "claimed-permission".into(),
                licensor_identity: "claimed-licensor".into(),
                scope_digest: row.resolved_dependency_manifest.clone(),
                signature_hex: "00".repeat(64),
            });
        }
        let (mut trust, mut mode) = (self.owner.clone(), GateEvaluationMode::ProductionOwnerOnly);
        match case.signed {
            Signed::Owner => {}
            Signed::Digit => {
                let hex = &mut row.review_signature.signature_hex;
                let first = if hex.starts_with('0') { "1" } else { "0" };
                *hex = hex
                    .get(1..)
                    .map_or(String::new(), |rest| format!("{first}{rest}"));
            }
            Signed::Other | Signed::OtherAsOwner => {
                let owner = trust
                    .as_ref()
                    .filter(|_| case.signed == Signed::OtherAsOwner);
                let key_id = owner.map_or("somebody-else", |owner| owner.key_id.as_str());
                let key = SigningKey::from_bytes(&[7; 32]);
                let (signed, _) =
                    sign_registry(&self.signed_text, &[name.into()], &key, key_id).map_err(text)?;
                row = self::row(&parse_rider_registry_toml(&signed).map_err(text)?, name)?;
            }
            Signed::Test | Signed::TestAsOwner => {
                let signer = EphemeralTestSigner::generate("gate-lic-01");
                row = signer.sign_disposition(&row).map_err(text)?;
                trust = Some(signer.trusted_identity());
                if case.signed == Signed::Test {
                    mode = GateEvaluationMode::EphemeralTestOnly;
                }
            }
        }

        let check = verify_disposition_signature_for_mode(&row, trust.as_ref(), mode);
        let open = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;
        let (outcome, receipts, fate) = if flow.receipts.is_empty() {
            let outcome = evaluate_g_lic_rider_with_mode(&request, &row, &check, &open, mode);
            (outcome, Vec::new(), "")
        } else {
            let kept = &flow.receipts;
            match recheck_fa_fixture_workflow_with_mode(&request, &row, kept, &check, &open, mode) {
                FaFixtureReceiptOutcome::Retained {
                    admission,
                    retained_receipt_ids,
                } => (Ok(admission), retained_receipt_ids, "kept"),
                FaFixtureReceiptOutcome::Withdrawn {
                    withdrawn_receipt_ids,
                    refusal,
                } => (Err(refusal), withdrawn_receipt_ids, "withdrawn"),
            }
        };
        let mut holds = receipts == flow.receipts;
        let mut found = match (&outcome, &check) {
            (
                Ok(admission),
                ReviewSignatureCheck::Verified {
                    preimage_blake3, ..
                },
            ) => {
                // What a test key admits is no evidence, and what the owner's key admits is.
                holds &= admission.verify_integrity().is_ok()
                    && admission.require_production_evidence().is_ok()
                        == (mode == GateEvaluationMode::ProductionOwnerOnly);
                format!("admitted, message {preimage_blake3}")
            }
            (Ok(_), _) => "admitted without a signature".into(),
            (Err(refusal), _) => word(&refusal.reason)?,
        };
        if !receipts.is_empty() {
            found += &format!(", {} receipts {fate}", receipts.len());
        }
        let refusal = outcome.as_ref().err();
        let mut report = report(Some(name), &request.closure_manifest.targets, refusal);
        if let Ok(admission) = &outcome {
            report["receipt_digest"] = json!(admission.receipt_digest);
        }
        Ok(finding(refusal, found, holds, report))
    }
}

fn row(registry: &RiderDispositionRegistry, workflow: &str) -> Result<RiderDisposition, String> {
    let row = registry
        .find_workflow(workflow)
        .map(RegistryDispositionEntry::to_disposition);
    row.ok_or_else(|| format!("the registry has no row for {workflow}"))
}

fn finding(refusal: Option<&RiderRefusal>, found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: refusal.map_or(0, |refusal| refusal.exit_code.into()),
        refusal_code: refusal.map(|refusal| refusal.code.clone()),
        found,
        holds,
        report,
    }
}

fn report(
    workflow: Option<&str>,
    targets: &[ResolvedLicenseTarget],
    refusal: Option<&RiderRefusal>,
) -> Value {
    let licences: BTreeMap<&str, String> = targets
        .iter()
        .map(|t| (&*t.target_key, t.license_sha256.to_string()))
        .collect();
    json!({
        "workflow": workflow,
        "license_sha256": licences,
        "receipt_digest": null,
        "why": refusal.map(|refusal| &refusal.message),
    })
}

/// The gate, or why it could not be opened: then every case ends with exit 5.
struct Lic(Result<Gate, String>);

impl Cases for Lic {
    const MODE: &'static str = "gate-lic-01-m0-v1";

    fn names(&self) -> Vec<String> {
        let Ok(Gate { given, .. }) = &self.0 else {
            return vec![String::new()];
        };
        let licences = given.targets.keys().map(|key| format!("licence-{key}"));
        let fixed = [
            "registered",
            "locked-suite-packages",
            "stack-lock",
            "neg-stack-lock-without-a-target",
        ];
        let admitted = given.workflows.keys().map(|name| format!("admit-{name}"));
        let named = |cases: &[Case]| {
            cases
                .iter()
                .map(|case| case.name.clone())
                .collect::<Vec<_>>()
        };
        licences
            .chain(fixed.map(str::to_owned))
            .chain(named(&given.cases))
            .chain(admitted)
            .chain(named(&given.with_owner))
            .collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let gate = self.0.as_ref().map_err(String::clone)?;
        if let Some(key) = case.strip_prefix("licence-") {
            return gate.licence(key);
        }
        match case {
            "registered" => Ok(gate.registered()),
            "locked-suite-packages" => gate.locked(),
            "stack-lock" => gate.stack_lock(false),
            "neg-stack-lock-without-a-target" => gate.stack_lock(true),
            _ => gate.admission(&gate.case(case)?),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [command, tree, archives, folder] = args.as_slice()
        && command == "sources"
    {
        let written = read_toml(&Path::new(tree).join(GIVEN))
            .and_then(|given| write_sources(&given, Path::new(archives), Path::new(folder)));
        return written.map_or_else(
            |message| {
                eprintln!("{message}");
                ExitCode::from(5)
            },
            |()| ExitCode::SUCCESS,
        );
    }
    external_case::run(&["--archives"], |options| Lic(Gate::open(options)))
}
