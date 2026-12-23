//! `xtask verify-bundle`: the producer side of a `fquarry-verify` bundle (BD-068.02, plan §40.5).
//!
//! `fquarry-verify` only verifies. These commands make what it reads, each run by the principal that owns the step:
//! - `keygen` and `public-key`: every principal makes its own Ed25519 key;
//! - `trust-root` (verifier): joins committed stage files, one measured runner and the public keys;
//! - `draft` (producer): turns an observed step log into unsigned bundle content;
//! - `witness` (a third principal): compares that content with the log and signs a coverage witness;
//! - `seal` (producer): signs content and witness.
//!
//! A draft takes nothing on trust that a file can show. Steps, inputs, outputs and program digests come from a log
//! that `e2e-log run` wrote, build provenance from the `CleanBuildManifest` of `check-allowlist --manifest-out`, and
//! the commit counts only if an export of it has the manifest's source-tree digest.
//!
//! No-claims. The producer still says that the programs in `--bin-dir` were built from that tree, and those in `--pins`
//! from the commits in their build records. `seal` signs what it gets,
//! as a dishonest producer would, so an altered run is the verifier's to refuse. The witness's time comes from its host clock.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_wire::hex::encode_hex;
use fquarry_wire::steplog::{LogSummary, StepRecord, StepRoster, check_jsonl_str};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use crate::canonical::{
    Digest, SignedJsonPayload, XTASK_CANONICAL_BUDGET, canonical_json_digest, from_strict_json,
    to_canonical_json_bytes,
};
use crate::e2e_log::check_observed;
use crate::scope::{CleanBuildManifest, RunnerReceipt, hash_source_tree};
use crate::sign_collection::{KeyLoadError, check_new_key_location, load_signing_key};
use crate::time_witness::{random_32, write_new};

const BUNDLE_SCHEMA: &str = "fquarry.verify_bundle.v1";
const CONTENT_SCHEMA: &str = "fquarry.verify_bundle.content.v1";
const WITNESS_SCHEMA: &str = "fquarry.coverage_witness.v2";
const TRUST_ROOT_SCHEMA: &str = "fquarry.trust_root.v1";
/// Schema of a committed stage file.
pub const STAGE_FILE_SCHEMA: &str = "fquarry.stage_file.v1";
const PROVENANCE_CLASSES: [&str; 3] = ["protocol_control", "sealed_generated", "pinned_empirical"];

/// Why a command stopped, with its §12.4 exit code and refusal code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub exit_code: i32,
    pub code: &'static str,
    pub message: String,
}

impl Refusal {
    fn usage(message: impl Into<String>) -> Self {
        Self {
            exit_code: 2,
            code: "FQUARRY-REF-492",
            message: message.into(),
        }
    }

    fn io(what: &str, path: &Path, error: impl std::fmt::Display) -> Self {
        Self {
            exit_code: 5,
            code: "FQUARRY-REF-235",
            message: format!("{what} `{}`: {error}", path.display()),
        }
    }

    fn invalid(message: impl Into<String>) -> Self {
        Self {
            exit_code: 8,
            code: "FQUARRY-REF-232",
            message: message.into(),
        }
    }
}

impl From<KeyLoadError> for Refusal {
    fn from(e: KeyLoadError) -> Self {
        Self {
            exit_code: e.exit_code(),
            code: e.refusal_code(),
            message: e.message().to_string(),
        }
    }
}

type Result<T> = std::result::Result<T, Refusal>;

/// One gate stage as it is committed to the repository, before anyone runs it.
///
/// `registration` is the verifier's `StageRegistration` with every key written out, except the four that name the runner
/// and `registered_stage`. `trust-root` and `draft` add those from the same measured `RunnerReceipt`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StageFile {
    pub schema: String,
    /// Provenance class of every input that the stage's steps read.
    pub input_provenance: BTreeMap<String, String>,
    pub registration: Map<String, Value>,
}

impl StageFile {
    pub fn decode(raw: &[u8]) -> Result<Self> {
        let (stage, _): (Self, Vec<u8>) = from_strict_json(raw, XTASK_CANONICAL_BUDGET)
            .map_err(|e| Refusal::invalid(format!("stage file: {e}")))?;
        if stage.schema != STAGE_FILE_SCHEMA {
            return Err(Refusal::invalid(format!(
                "stage file: unknown schema `{}`",
                stage.schema
            )));
        }
        if let Some((name, class)) = stage
            .input_provenance
            .iter()
            .find(|(_, class)| !PROVENANCE_CLASSES.contains(&class.as_str()))
        {
            return Err(Refusal::invalid(format!(
                "stage file: input `{name}` has provenance `{class}`, expected one of {PROVENANCE_CLASSES:?}"
            )));
        }
        for key in RUNNER_KEYS.iter().chain(&["registered_stage"]) {
            if stage.registration.contains_key(*key) {
                return Err(Refusal::invalid(format!(
                    "stage file: `{key}` belongs to a measured runner, not to a committed file"
                )));
            }
        }
        Ok(stage)
    }

    fn field(&self, key: &str) -> Result<&Value> {
        self.registration
            .get(key)
            .ok_or_else(|| Refusal::invalid(format!("stage file: `{key}` is missing")))
    }

    /// The step roster in the form that `e2e-log` reads.
    pub fn roster(&self) -> Result<StepRoster> {
        StepRoster::from_strict_json(
            &jcs(self.field("expected_roster")?)?,
            XTASK_CANONICAL_BUDGET,
        )
        .map_err(|e| Refusal::invalid(format!("stage file: expected_roster: {e}")))
    }

    /// Registered output digests by name.
    fn expected_outputs(&self) -> Result<Vec<(String, String)>> {
        #[derive(Deserialize)]
        struct Output {
            name: String,
            digest: String,
        }
        let outputs: Vec<Output> =
            decode_field("expected_outputs", self.field("expected_outputs")?)?;
        Ok(outputs.into_iter().map(|o| (o.name, o.digest)).collect())
    }

    /// The rerun arguments. Every registered argument has exactly one allowed value, so there is nothing to choose.
    fn argv(&self) -> Result<Vec<String>> {
        #[derive(Deserialize)]
        struct Rule {
            flag: String,
            allowed_values: Vec<String>,
        }
        let rules: Vec<Rule> = decode_field("allowed_args", self.field("allowed_args")?)?;
        let mut argv = Vec::new();
        for rule in rules {
            let [value] = rule.allowed_values.as_slice() else {
                return Err(Refusal::invalid(format!(
                    "stage file: argument `{}` needs exactly one allowed value",
                    rule.flag
                )));
            };
            argv.extend([rule.flag, value.clone()]);
        }
        Ok(argv)
    }

    /// The full registration for `runner`, including its own digest as `registered_stage`.
    pub fn register(&self, runner: &RunnerReceipt) -> Result<Map<String, Value>> {
        let mut stage = self.registration.clone();
        let identity = json!({
            "host": runner.host, "kind": runner.kind, "toolchain": runner.toolchain,
        });
        let measured = [
            json!([runner.host]),
            json!([runner.kind]),
            json!(digest(&identity)?),
        ];
        for (key, value) in RUNNER_KEYS.into_iter().zip(measured) {
            stage.insert(key.to_string(), value);
        }
        let registered = digest(&stage)?;
        stage.insert("registered_stage".to_string(), json!(registered));
        Ok(stage)
    }
}

const RUNNER_KEYS: [&str; 3] = [
    "allowed_runner_hosts",
    "allowed_runner_kinds",
    "runner_digest",
];

fn decode_field<T: for<'de> Deserialize<'de>>(name: &str, value: &Value) -> Result<T> {
    T::deserialize(value).map_err(|e| Refusal::invalid(format!("stage file: {name}: {e}")))
}

fn jcs<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    to_canonical_json_bytes(value).map_err(Refusal::invalid)
}

fn digest<T: Serialize>(value: &T) -> Result<Digest> {
    canonical_json_digest(value).map_err(Refusal::invalid)
}

fn decode_manifest(raw: &[u8]) -> Result<CleanBuildManifest> {
    let (manifest, _): (CleanBuildManifest, Vec<u8>) =
        from_strict_json(raw, XTASK_CANONICAL_BUDGET)
            .map_err(|e| Refusal::invalid(format!("clean-build manifest: {e}")))?;
    if manifest.runner.clean_input_manifest.is_some() {
        return Err(Refusal::invalid(
            "clean-build manifest: it cannot carry its own digest",
        ));
    }
    Ok(manifest)
}

/// A step log whose chain, roster coverage and observations have been checked.
struct CheckedLog {
    summary: LogSummary,
    records: Vec<StepRecord>,
}

impl CheckedLog {
    fn read(log: &str, roster: &StepRoster) -> Result<Self> {
        let summary = check_jsonl_str(log, roster, XTASK_CANONICAL_BUDGET)
            .map_err(|defect| Refusal::invalid(format!("step log: {defect:?}")))?;
        check_observed(log).map_err(|(seq, kind, why)| {
            Refusal::invalid(format!("step log: {kind} at {seq}: {why}"))
        })?;
        let records = log
            .lines()
            .map(|line| StepRecord::from_strict_json(line.as_bytes(), XTASK_CANONICAL_BUDGET))
            .map(|record| record.map(|(record, _)| record))
            .collect::<std::result::Result<_, _>>()
            .map_err(|e| Refusal::invalid(format!("step log: {e}")))?;
        Ok(Self { summary, records })
    }

    /// Digests that `e2e-log run` measured before it started a step: inputs by name, and by file name the programs that
    /// ran from `bin_dir`. Other programs, such as `cp` or `python3`, stay visible in the steps.
    fn measured(
        &self,
        bin_dir: &Path,
    ) -> Result<(BTreeMap<String, String>, BTreeMap<String, String>)> {
        let mut inputs = BTreeMap::new();
        let mut programs = BTreeMap::new();
        for record in &self.records {
            let text = |key: &str| {
                record.detail["observation"][key]
                    .as_str()
                    .unwrap_or_default()
                    .to_string()
            };
            if let Ok(program) = Path::new(&text("program_path")).strip_prefix(bin_dir) {
                let program = program.display().to_string();
                add(&mut programs, "program", program, text("program_digest"))?;
            }
            let read = record.detail["observation"]["input_digests"].as_object();
            for (name, value) in read.into_iter().flatten() {
                let value = value.as_str().unwrap_or_default().to_string();
                add(&mut inputs, "input", name.clone(), value)?;
            }
        }
        Ok((inputs, programs))
    }

    /// The one digest that the steps logged for the registered output `name`.
    fn output(&self, name: &str) -> Result<String> {
        let mut found = BTreeMap::new();
        for value in self
            .records
            .iter()
            .filter_map(|r| r.output_digests.get(name))
        {
            add(
                &mut found,
                "output",
                name.to_string(),
                value.as_str().to_string(),
            )?;
        }
        found.remove(name).ok_or_else(|| {
            Refusal::invalid(format!("step log: no step logged the output `{name}`"))
        })
    }
}

/// Record `name`, and refuse a second, different digest for it.
fn add(
    seen: &mut BTreeMap<String, String>,
    what: &str,
    name: String,
    digest: String,
) -> Result<()> {
    match seen.get(&name) {
        Some(first) if *first != digest => Err(Refusal::invalid(format!(
            "step log: {what} `{name}` changed during the run ({first}, then {digest})"
        ))),
        _ => {
            seen.insert(name, digest);
            Ok(())
        }
    }
}

/// What the producer states itself, because no file can show it.
#[derive(Clone, Debug)]
pub struct ProducerClaims {
    /// The full id of the commit that `commit_tree` is an export of.
    pub commit: String,
    pub commit_tree: PathBuf,
    /// Where the programs built from that commit are.
    pub bin_dir: PathBuf,
    pub principal: String,
    /// Where the producer keeps the bundle, for the custody claim.
    pub storage: String,
    /// A registered oracle and the logged input that holds its derivation.
    pub oracle: Option<(String, String)>,
    /// The folder of the pinned programs of other repositories that the cases start.
    pub pins: Option<PathBuf>,
}

/// Each `<component>` in `pins` with the commit in its `<component>.build.json`, as `tests/e2e/lib/build_pin.sh` writes
/// both. A program that is not the recorded one is refused.
fn pinned_components(pins: &Path) -> Result<Vec<Value>> {
    let folder = |e: std::io::Error| Refusal::io("read", pins, e);
    let mut components = BTreeMap::new();
    for entry in fs::read_dir(pins).map_err(folder)? {
        let path = entry.map_err(folder)?.path();
        let name = path.file_name().and_then(|name| name.to_str());
        let Some(name) = name.and_then(|name| name.strip_suffix(".build.json")) else {
            continue;
        };
        let (record, _): (Value, _) = from_strict_json(&read(&path)?, XTASK_CANONICAL_BUDGET)
            .map_err(|e| Refusal::invalid(format!("{}: {e}", path.display())))?;
        let program = read(&pins.join(name))?;
        if record["component"] != name
            || record["program_sha256"] != encode_hex(&Sha256::digest(&program))
        {
            return Err(Refusal::invalid(format!(
                "`{name}` is not the program that {} records",
                path.display()
            )));
        }
        let component = json!({
            "name": name, "commit": record["commit"], "binary_digest": Digest::of_bytes(&program),
        });
        components.insert(name.to_owned(), component);
    }
    if components.is_empty() {
        return Err(Refusal::invalid(format!(
            "`{}` has no build record",
            pins.display()
        )));
    }
    Ok(components.into_values().collect())
}

/// Build the unsigned content of a bundle from an observed run.
pub fn draft(
    stage: &StageFile,
    manifest: &CleanBuildManifest,
    log: &str,
    claims: &ProducerClaims,
) -> Result<Value> {
    let is_commit =
        |c: &str| c.len() == 40 && c.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    if !is_commit(&claims.commit) {
        return Err(Refusal::usage("--commit needs the full 40-digit commit id"));
    }
    let mut unreadable = Vec::new();
    let tree = hash_source_tree(&claims.commit_tree, &mut unreadable);
    if let Some(first) = unreadable.first() {
        return Err(Refusal::invalid(format!("commit tree: {first:?}")));
    }
    if tree != manifest.source_tree {
        return Err(Refusal::invalid(format!(
            "the build used source tree {}, but commit {} has {tree}",
            manifest.source_tree, claims.commit
        )));
    }

    let log = CheckedLog::read(log, &stage.roster()?)?;
    let (measured_inputs, programs) = log.measured(&claims.bin_dir)?;
    if programs.is_empty() {
        return Err(Refusal::invalid(format!(
            "step log: no step ran a program from `{}`",
            claims.bin_dir.display()
        )));
    }
    let mut inputs = Vec::new();
    for (name, value) in &measured_inputs {
        let class = stage.input_provenance.get(name).ok_or_else(|| {
            Refusal::invalid(format!(
                "stage file: input `{name}` has no provenance class"
            ))
        })?;
        inputs.push(json!({ "name": name, "digest": value, "provenance": class }));
    }
    if let Some(name) = stage
        .input_provenance
        .keys()
        .find(|n| !measured_inputs.contains_key(*n))
    {
        return Err(Refusal::invalid(format!(
            "step log: no step read the input `{name}`"
        )));
    }

    let mut outputs = Vec::new();
    for (name, registered) in stage.expected_outputs()? {
        let logged = log.output(&name)?;
        if logged != registered {
            return Err(Refusal::invalid(format!(
                "output `{name}` is {logged}, but the stage registers {registered}"
            )));
        }
        outputs.push(json!({ "name": name, "digest": logged }));
    }

    let mut independence = vec![
        json!({ "Custody": { "principal": claims.principal, "storage": claims.storage } }),
        json!({ "Recomputation": { "pinned_inputs": digest(&inputs)? } }),
    ];
    if let Some((oracle, input)) = &claims.oracle {
        let derivation = measured_inputs.get(input).ok_or_else(|| {
            Refusal::invalid(format!("step log: no step read the oracle input `{input}`"))
        })?;
        independence
            .push(json!({ "Implementation": { "oracle": oracle, "derivation": derivation } }));
    }

    let mut runner = manifest.runner.clone();
    runner.clean_input_manifest = Some(digest(manifest)?);
    let mut components: Vec<Value> = programs
        .iter()
        .map(|(name, value)| {
            json!({ "name": name, "commit": claims.commit, "binary_digest": value })
        })
        .collect();
    if let Some(pins) = &claims.pins {
        components.extend(pinned_components(pins)?);
    }
    let registered = stage.register(&manifest.runner)?;
    Ok(json!({
        "content_schema": CONTENT_SCHEMA,
        "schema": BUNDLE_SCHEMA,
        "gate": stage.field("gate")?,
        "registered_stage": registered["registered_stage"],
        "pins": { "toolchain": manifest.toolchain, "components": components, "unpinned": false },
        "inputs": inputs,
        "steps": log.records,
        "outputs": outputs,
        "producer": claims.principal,
        "independence": independence,
        "runner": runner,
        "clean_build_manifest": manifest,
        "declared_support": "local_deterministic_control",
        "argv": stage.argv()?,
    }))
}

/// The time bounds that a witness vouches for, in Unix nanoseconds.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub start: u128,
    pub end: u128,
    pub observed_at: u128,
}

/// Compare a draft with the step log the witness read itself, and sign what it covers.
pub fn witness(
    draft: &Value,
    stage: &StageFile,
    log: &str,
    window: Window,
    principal: &str,
    key_id: &str,
    key: &SigningKey,
) -> Result<Value> {
    if draft["producer"] == principal {
        return Err(Refusal::invalid("the witness cannot be the producer"));
    }
    if !(window.start..=window.end).contains(&window.observed_at) || window.start == window.end {
        return Err(Refusal::invalid(format!(
            "the witness looked at {}, outside its window {} to {}",
            window.observed_at, window.start, window.end
        )));
    }
    let log = CheckedLog::read(log, &stage.roster()?)?;
    if draft["steps"] != json!(log.records) {
        return Err(Refusal::invalid(
            "the draft's steps are not the steps of this log",
        ));
    }
    let mut signed = json!({
        "schema": WITNESS_SCHEMA,
        "expected_roster_digest": log.summary.roster_digest,
        "window_start": window.start.to_string(),
        "window_end": window.end.to_string(),
        "observed_at": window.observed_at.to_string(),
        "terminal_position": stage.field("terminal_position")?,
        "information_target": stage.field("terminal_position")?,
        "information_observed": log.summary.record_count,
        "witness_principal": principal,
        "pending_needs": [],
        "run_id": log.summary.run_id,
        "step_log_head": log.summary.tail_digest,
        "bundle_content_digest": digest(draft)?,
    });
    signed["signature"] = sign(
        &signed,
        WITNESS_SCHEMA,
        "coverage_witness_attestation_v1",
        "fquarry.verify.coverage_witness.sig.v1",
        key_id,
        key,
    )?;
    Ok(signed)
}

/// Sign a draft and its witness as the producer. Nothing is checked here (see the module's no-claims).
pub fn seal(draft: &Value, witness: &Value, key_id: &str, key: &SigningKey) -> Result<Value> {
    let mut bundle = draft.clone();
    let Some(fields) = bundle.as_object_mut() else {
        return Err(Refusal::invalid("the draft is not a JSON object"));
    };
    fields.remove("content_schema");
    fields.insert("coverage_witness".to_string(), json!(digest(witness)?));
    fields.insert("witness_payload".to_string(), witness.clone());
    let bundle_id = digest(&bundle)?;
    let attestation = json!({
        "bundle_id": bundle_id,
        "gate": bundle["gate"],
        "producer": bundle["producer"],
        "registered_stage": bundle["registered_stage"],
    });
    bundle["signature"] = sign(
        &attestation,
        BUNDLE_SCHEMA,
        "verify_bundle_producer_attestation_v1",
        "fquarry.verify.bundle.sig.v1",
        key_id,
        key,
    )?;
    bundle["bundle_id"] = json!(bundle_id);
    Ok(bundle)
}

fn sign(
    body: &Value,
    schema: &str,
    purpose: &str,
    domain: &str,
    key_id: &str,
    key: &SigningKey,
) -> Result<Value> {
    let preimage = SignedJsonPayload::new(schema, purpose, body)
        .and_then(|payload| payload.signing_preimage(domain, XTASK_CANONICAL_BUDGET))
        .map_err(|e| Refusal::invalid(e.to_string()))?;
    Ok(json!({
        "algorithm": "ed25519",
        "key_id": key_id,
        "signature_hex": encode_hex(&key.sign(&preimage).to_bytes()),
    }))
}

/// Build a trust root for `verifier`. It has no external authority, so its verdicts are "local in scope".
pub fn trust_root(
    id: &str,
    verifier: &str,
    stages: &[StageFile],
    runner: &RunnerReceipt,
    producers: &[Value],
    witnesses: &[Value],
) -> Result<Value> {
    let stages: Vec<Map<String, Value>> = stages
        .iter()
        .map(|stage| stage.register(runner))
        .collect::<Result<_>>()?;
    Ok(json!({
        "schema": TRUST_ROOT_SCHEMA,
        "trust_root_id": id,
        "verifier_principal": verifier,
        "external_provenance": null,
        "trusted_principals": producers,
        "trusted_witness_keys": witnesses,
        "stages": stages,
    }))
}

/// `PRINCIPAL:KEY_ID:PUBLIC_KEY_HEX` as a trust-root key entry.
fn key_entry(text: &str) -> Result<Value> {
    let parts: Vec<&str> = text.split(':').collect();
    let [principal, key_id, public_key] = parts[..] else {
        return Err(Refusal::usage(format!(
            "`{text}` is not PRINCIPAL:KEY_ID:PUBLIC_KEY_HEX"
        )));
    };
    Ok(json!({
        "principal": principal, "key_id": key_id, "algorithm": "ed25519", "public_key_hex": public_key,
    }))
}

const USAGE: &str = "xtask verify-bundle <keygen|public-key|roster|trust-root|draft|witness|seal>";

/// Entry point for `xtask verify-bundle <subcommand> ...`. Every output file is new; none is replaced.
///
/// - `keygen --key <new file>`, `public-key --key <file>`
/// - `roster --stage <file> --out <new file>`: the stage's step roster, for `e2e-log begin`
/// - `trust-root --id <id> --verifier <principal> --stage <file>... --manifest <file>`
///   `--producer <principal:key id:hex>... --witness <principal:key id:hex>... --out <new file>`
/// - `draft --stage <file> --manifest <file> --log <file> --commit <id> --commit-tree <dir> --bin-dir <dir>`
///   `--producer <principal> --storage <ref> [--oracle <name=input>] --out <new file>`
/// - `witness --draft <file> --stage <file> --log <file> --window-start <ns> --window-end <ns>`
///   `--principal <principal> --key-id <id> --key <file> --out <new file>`
/// - `seal --draft <file> --witness <file> --key-id <id> --key <file> --out <new file>`
pub fn run_cli(args: &[String]) -> i32 {
    match run_cli_inner(args) {
        Ok(report) => {
            println!("{report}");
            0
        }
        Err(refusal) => {
            println!(
                "{}",
                json!({
                    "exit_code": refusal.exit_code,
                    "refusal_code": refusal.code,
                    "why": refusal.message,
                })
            );
            refusal.exit_code
        }
    }
}

struct Flags(BTreeMap<String, Vec<String>>);

impl Flags {
    fn parse(args: &[String], known: &[&str]) -> Result<Self> {
        let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let (pairs, rest) = args.as_chunks::<2>();
        for [name, value] in pairs {
            if !known.contains(&name.as_str()) {
                return Err(Refusal::usage(format!("unknown flag `{name}`; {USAGE}")));
            }
            flags.entry(name.clone()).or_default().push(value.clone());
        }
        match rest {
            [] => Ok(Self(flags)),
            _ => Err(Refusal::usage(format!("`{}` has no value", rest[0]))),
        }
    }

    fn all(&self, name: &str) -> Result<&[String]> {
        self.0
            .get(name)
            .map(Vec::as_slice)
            .ok_or_else(|| Refusal::usage(format!("{name} is required")))
    }

    fn one(&self, name: &str) -> Result<&str> {
        match self.all(name)? {
            [value] => Ok(value),
            _ => Err(Refusal::usage(format!("{name} is given more than once"))),
        }
    }

    fn read(&self, name: &str) -> Result<Vec<u8>> {
        read(Path::new(self.one(name)?))
    }

    fn json(&self, name: &str) -> Result<Value> {
        from_strict_json(&self.read(name)?, XTASK_CANONICAL_BUDGET)
            .map(|(value, _)| value)
            .map_err(|e| Refusal::invalid(format!("{name}: {e}")))
    }

    fn text(&self, name: &str) -> Result<String> {
        String::from_utf8(self.read(name)?)
            .map_err(|_| Refusal::invalid(format!("{name}: the file is not UTF-8")))
    }

    fn nanos(&self, name: &str) -> Result<u128> {
        self.one(name)?
            .parse()
            .map_err(|_| Refusal::usage(format!("{name} needs Unix nanoseconds")))
    }

    fn key(&self) -> Result<SigningKey> {
        Ok(load_signing_key(Path::new(self.one("--key")?))?)
    }

    /// Write `value` to the new file `--out` and report its digest.
    fn publish(&self, value: &Value) -> Result<Value> {
        let path = PathBuf::from(self.one("--out")?);
        let bytes = jcs(value)?;
        create(&path, &bytes, 0o644)?;
        Ok(json!({ "status": "ok", "path": path, "digest": Digest::of_bytes(&bytes) }))
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| Refusal::io("read", path, e))
}

fn create(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    write_new(path, bytes, mode).map_err(|e| Refusal {
        exit_code: e.exit_code,
        code: "FQUARRY-REF-235",
        message: e.message,
    })
}

fn run_cli_inner(args: &[String]) -> Result<Value> {
    let Some((command, rest)) = args.split_first() else {
        return Err(Refusal::usage(USAGE));
    };
    let known: &[&str] = match command.as_str() {
        "keygen" | "public-key" => &["--key"],
        "roster" => &["--stage", "--out"],
        "trust-root" => &[
            "--id",
            "--verifier",
            "--stage",
            "--manifest",
            "--producer",
            "--witness",
            "--out",
        ],
        "draft" => &[
            "--stage",
            "--manifest",
            "--log",
            "--commit",
            "--commit-tree",
            "--bin-dir",
            "--producer",
            "--storage",
            "--oracle",
            "--pins",
            "--out",
        ],
        "witness" => &[
            "--draft",
            "--stage",
            "--log",
            "--window-start",
            "--window-end",
            "--principal",
            "--key-id",
            "--key",
            "--out",
        ],
        "seal" => &["--draft", "--witness", "--key-id", "--key", "--out"],
        other => {
            return Err(Refusal::usage(format!(
                "unknown subcommand `{other}`; {USAGE}"
            )));
        }
    };
    let flags = Flags::parse(rest, known)?;
    let stage = || StageFile::decode(&flags.read("--stage")?);
    let public = |key: &SigningKey| encode_hex(key.verifying_key().as_bytes());

    match command.as_str() {
        "keygen" => {
            let path = PathBuf::from(flags.one("--key")?);
            check_new_key_location(&path)?;
            let seed = random_32().map_err(|e| Refusal::invalid(e.message))?;
            create(&path, encode_hex(&seed).as_bytes(), 0o400)?;
            Ok(json!({ "status": "ok", "public_key_hex": public(&SigningKey::from_bytes(&seed)) }))
        }
        "public-key" => Ok(json!({ "status": "ok", "public_key_hex": public(&flags.key()?) })),
        "roster" => flags.publish(&json!(stage()?.roster()?)),
        "trust-root" => {
            let stages: Vec<StageFile> = flags
                .all("--stage")?
                .iter()
                .map(|path| StageFile::decode(&read(Path::new(path))?))
                .collect::<Result<_>>()?;
            let entries = |name: &str| -> Result<Vec<Value>> {
                flags
                    .all(name)?
                    .iter()
                    .map(|text| key_entry(text))
                    .collect()
            };
            flags.publish(&trust_root(
                flags.one("--id")?,
                flags.one("--verifier")?,
                &stages,
                &decode_manifest(&flags.read("--manifest")?)?.runner,
                &entries("--producer")?,
                &entries("--witness")?,
            )?)
        }
        "draft" => {
            let oracle = if flags.0.contains_key("--oracle") {
                let (oracle, input) = flags
                    .one("--oracle")?
                    .split_once('=')
                    .ok_or_else(|| Refusal::usage("--oracle needs ORACLE=INPUT"))?;
                Some((oracle.to_string(), input.to_string()))
            } else {
                None
            };
            let pins = if flags.0.contains_key("--pins") {
                Some(PathBuf::from(flags.one("--pins")?))
            } else {
                None
            };
            flags.publish(&draft(
                &stage()?,
                &decode_manifest(&flags.read("--manifest")?)?,
                &flags.text("--log")?,
                &ProducerClaims {
                    commit: flags.one("--commit")?.to_string(),
                    commit_tree: PathBuf::from(flags.one("--commit-tree")?),
                    bin_dir: PathBuf::from(flags.one("--bin-dir")?),
                    principal: flags.one("--producer")?.to_string(),
                    storage: flags.one("--storage")?.to_string(),
                    oracle,
                    pins,
                },
            )?)
        }
        "witness" => {
            let observed_at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| Refusal::invalid(format!("the host clock is before 1970: {e}")))?
                .as_nanos();
            flags.publish(&witness(
                &flags.json("--draft")?,
                &stage()?,
                &flags.text("--log")?,
                Window {
                    start: flags.nanos("--window-start")?,
                    end: flags.nanos("--window-end")?,
                    observed_at,
                },
                flags.one("--principal")?,
                flags.one("--key-id")?,
                &flags.key()?,
            )?)
        }
        _ => flags.publish(&seal(
            &flags.json("--draft")?,
            &flags.json("--witness")?,
            flags.one("--key-id")?,
            &flags.key()?,
        )?),
    }
}
