//! `xtask verify-bundle` from keys to a sealed bundle, judged by the real `fquarry-verify` (BD-068.02).
//!
//! Every command runs the `xtask` binary. The gate is the BD-013 toy gate, a protocol control whose expected digests were
//! made with `b3sum`. `/bin/cp` stands in for a program built from the commit, so a step's output is what the test hands it.
//!
//! A pass here shows that an honest run is accepted and each planted fault is refused. It qualifies no real gate.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use fquarry_verify::gates::bundle::{GateId, OracleRef, OutputDigest, RunnerKind};
use fquarry_verify::gates::collect::{
    CollectionTrust, FrozenMilestoneRoster, MilestoneId, StageReceiptInput, collect_milestone,
    milestone_slots,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRoster, compute_roster_digest,
};
use fquarry_verify::gates::trust_root::{RegisteredEntryPoint, StageRegistration, TypedArgRule};
use fquarry_verify::gates::verdict::{EvidenceSupportLevel, OperatingCharacteristic};
use fquarry_verify::gates::verify::load_bundle;
use fquarry_verify::known_answers::{
    TOY_GATE_CUT, TOY_GATE_ID, TOY_GATE_INPUT_BYTES, TOY_GATE_ROSTER_ID, TOY_GATE_STEPS,
    TOY_STEP_01_OUTPUT_BYTES, TOY_STEP_02_OUTPUT_BYTES, TOY_STEP_03_OUTPUT_BYTES,
    blake3_wire_digest,
};
use fquarry_verify::{
    ComparisonRule, DeterminismClass, VERIFY_BUDGET, VerifyContext, load_trust_root, verify_bundle,
    verify_bundle_file,
};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};
use xtask::canonical::{Digest, to_canonical_json_bytes};
use xtask::scope::{
    CleanBuildManifest, RunnerKind as XtaskRunnerKind, RunnerReceipt, ToolchainDigest,
    hash_source_tree,
};
use xtask::sign_collection::load_signing_key;
use xtask::verify_bundle::STAGE_FILE_SCHEMA;

const COMMIT: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c";
const OUTPUTS: [&[u8]; 3] = [
    TOY_STEP_01_OUTPUT_BYTES,
    TOY_STEP_02_OUTPUT_BYTES,
    TOY_STEP_03_OUTPUT_BYTES,
];

/// The stage as `StageRegistration` writes it, less the keys that only a measured runner can fill.
fn stage_file() -> Value {
    let known: Value = serde_json::from_str(include_str!(
        "../../fquarry-verify/tests/fixtures/toy_gate_known_answers.json"
    ))
    .expect("known answers");
    let expected_outputs: Vec<OutputDigest> =
        serde_json::from_value(known["expected_outputs"].clone()).expect("expected outputs");
    let mutated_controls: WireDigest =
        serde_json::from_value(known["mutated_controls_digest"].clone()).expect("controls digest");
    let expected_roster = VerifierStepRoster::new(
        TOY_GATE_ROSTER_ID,
        TOY_GATE_STEPS
            .iter()
            .map(|step| VerifierDeclaredStep {
                step: (*step).to_string(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    )
    .expect("roster");
    let rule = |flag: &str, value: &str| TypedArgRule {
        flag: flag.to_string(),
        allowed_values: vec![value.to_string()],
    };
    let unset = blake3_wire_digest(b"filled in by trust-root and draft");
    let registration = StageRegistration {
        registered_stage: unset.clone(),
        gate: GateId::new(TOY_GATE_ID).expect("gate"),
        scope: "bd-068.02-producer".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: compute_roster_digest(
                &expected_roster,
                fquarry_verify::gates::bundle::VERIFY_BUDGET,
            )
            .expect("roster digest"),
            mutated_controls,
        },
        expected_steps: TOY_GATE_STEPS
            .iter()
            .map(|step| ExpectedStep {
                step: (*step).to_string(),
                expected_cut: TOY_GATE_CUT.to_string(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: None,
            })
            .collect(),
        expected_roster,
        terminal_position: ExactU128(3),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: unset,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![],
        allowed_args: vec![rule("--mode", "deterministic"), rule("--cut", TOY_GATE_CUT)],
        allowed_oracles: vec![OracleRef("b3sum-1.8.7-cli".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinToyGateV1,
        expected_outputs,
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::LocalDeterministicControl,
    };
    let mut registration = serde_json::to_value(registration).expect("stage JSON");
    let fields = registration.as_object_mut().expect("stage object");
    for key in [
        "registered_stage",
        "runner_digest",
        "allowed_runner_hosts",
        "allowed_runner_kinds",
    ] {
        fields.remove(key).expect("runner key");
    }
    json!({
        "schema": STAGE_FILE_SCHEMA,
        "input_provenance": {
            "toy_fixture_input": "protocol_control", "oracle_derivation": "protocol_control",
        },
        "registration": registration,
    })
}

fn write_json(path: &Path, value: &Value) {
    fs::write(
        path,
        to_canonical_json_bytes(value).expect("canonical JSON"),
    )
    .expect("write JSON");
}

/// A folder that only the test's user can write to, with everything a run needs.
struct Bench {
    dir: tempfile::TempDir,
}

impl Bench {
    fn new() -> Self {
        let bench = Self {
            dir: tempfile::tempdir().expect("temp folder"),
        };
        fs::set_permissions(bench.dir.path(), fs::Permissions::from_mode(0o700))
            .expect("chmod: the umask may let the group write");
        write_json(&bench.path("stage.json"), &stage_file());
        fs::create_dir(bench.path("tree")).expect("tree");
        fs::write(bench.path("tree/main.rs"), "fn main() {}\n").expect("source");
        bench.write_manifest("manifest.json", "host-a");
        fs::write(bench.path("input"), TOY_GATE_INPUT_BYTES).expect("input");
        fs::write(bench.path("oracle"), "digests from b3sum 1.8.7").expect("oracle");
        for (step, bytes) in TOY_GATE_STEPS.iter().zip(OUTPUTS) {
            fs::write(bench.path(step), bytes).expect("step result");
        }
        for key in ["producer.key", "witness.key"] {
            bench.ok(&["verify-bundle", "keygen", "--key", key]);
        }
        bench.ok(&[
            "verify-bundle",
            "roster",
            "--stage",
            "stage.json",
            "--out",
            "roster.json",
        ]);
        bench
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn write_manifest(&self, name: &str, host: &str) {
        let mut violations = Vec::new();
        let source_tree = hash_source_tree(&self.path("tree"), &mut violations);
        assert!(violations.is_empty());
        let toolchain = ToolchainDigest {
            channel: "1.100.0".to_string(),
            digest: Digest::of_bytes(b"rust-toolchain.toml"),
        };
        let manifest = CleanBuildManifest {
            source_tree,
            generated_sources: vec![],
            allowlisted_env: vec![],
            build_scripts_and_proc_macros: vec![],
            toolchain: toolchain.clone(),
            lock_checksums: Digest::of_bytes(b"Cargo.lock"),
            feature_union: Digest::of_bytes(b"features"),
            runner: RunnerReceipt {
                kind: XtaskRunnerKind::RchWorker,
                host: host.to_string(),
                toolchain,
                clean_input_manifest: None,
            },
        };
        write_json(&self.path(name), &json!(manifest));
    }

    /// Run `xtask` in the bench folder and return its exit code and last line.
    fn xtask(&self, args: &[&str]) -> (i32, Value) {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(self.dir.path())
            .args(args)
            .output()
            .expect("spawn xtask");
        let text = String::from_utf8(out.stdout).expect("UTF-8");
        let last = text.lines().last().unwrap_or("null");
        (
            out.status.code().expect("exit code"),
            serde_json::from_str(last).expect("JSON line"),
        )
    }

    fn ok(&self, args: &[&str]) -> Value {
        let (code, report) = self.xtask(args);
        assert_eq!(code, 0, "{args:?}: {report}");
        report
    }

    fn refused(&self, exit_code: i32, why: &str, args: &[&str]) {
        let (code, report) = self.xtask(args);
        assert_eq!(code, exit_code, "{args:?}: {report}");
        let message = report["why"].as_str().unwrap_or_default();
        assert!(message.contains(why), "expected `{why}` in: {message}");
    }

    /// Start the log `name`, then run and log one step.
    fn begin(&self, name: &str) {
        self.ok(&[
            "e2e-log",
            "begin",
            "--log",
            name,
            "--roster",
            "roster.json",
            "--run-id",
            name,
        ]);
    }

    fn step(&self, log: &str, index: usize, source: &str, logs_output: bool) {
        let step = TOY_GATE_STEPS[index];
        let made = format!("{log}.{step}.made");
        let detail = json!({ "cut": TOY_GATE_CUT }).to_string();
        let output = format!("{step}={made}");
        let mut args = vec![
            "e2e-log",
            "run",
            "--log",
            log,
            "--roster",
            "roster.json",
            "--run-id",
            log,
            "--step",
            step,
            "--world",
            "Replay",
            "--expect-exit",
            "0",
            "--input",
            "toy_fixture_input=input",
            "--input",
            "oracle_derivation=oracle",
            "--detail-json",
            &detail,
        ];
        if logs_output {
            args.extend(["--output", &output]);
        }
        // The last step goes through `env`, a program from outside the build folder.
        args.push("--");
        if index == 2 {
            args.push("/usr/bin/env");
        }
        args.extend(["/bin/cp", source, &made]);
        self.ok(&args);
    }

    /// An honest run of all three steps.
    fn run(&self, log: &str) {
        self.begin(log);
        for (index, step) in TOY_GATE_STEPS.iter().enumerate() {
            self.step(log, index, step, true);
        }
    }

    fn draft_args<'a>(&self, log: &'a str, out: &'a str) -> Vec<&'a str> {
        vec![
            "verify-bundle",
            "draft",
            "--stage",
            "stage.json",
            "--manifest",
            "manifest.json",
            "--log",
            log,
            "--commit",
            COMMIT,
            "--commit-tree",
            "tree",
            "--bin-dir",
            "/bin",
            "--producer",
            "producer-a",
            "--storage",
            "file:///srv/bundles",
            "--oracle",
            "b3sum-1.8.7-cli=oracle_derivation",
            "--out",
            out,
        ]
    }

    fn witness_args<'a>(
        &self,
        log: &'a str,
        principal: &'a str,
        end: &'a str,
        out: &'a str,
    ) -> Vec<&'a str> {
        vec![
            "verify-bundle",
            "witness",
            "--draft",
            "draft.json",
            "--stage",
            "stage.json",
            "--log",
            log,
            "--window-start",
            "1700000000000000000",
            "--window-end",
            end,
            "--principal",
            principal,
            "--key-id",
            "witness-1",
            "--key",
            "witness.key",
            "--out",
            out,
        ]
    }

    fn seal(&self, draft: &str, out: &str) {
        self.ok(&[
            "verify-bundle",
            "seal",
            "--draft",
            draft,
            "--witness",
            "witness.json",
            "--key-id",
            "producer-1",
            "--key",
            "producer.key",
            "--out",
            out,
        ]);
    }

    /// An honest run with its draft and witness, ready to seal.
    fn witnessed() -> Self {
        let bench = Self::new();
        bench.run_and_witness();
        bench
    }

    fn run_and_witness(&self) {
        self.run("log");
        self.ok(&self.draft_args("log", "draft.json"));
        self.ok(&self.witness_args("log", "witness-a", LATE, "witness.json"));
    }

    fn trust_root(&self, manifest: &str, out: &str) {
        let key = |file: &str| {
            let report = self.ok(&["verify-bundle", "public-key", "--key", file]);
            report["public_key_hex"].as_str().expect("key").to_string()
        };
        let producer = format!("producer-a:producer-1:{}", key("producer.key"));
        let witness = format!("witness-a:witness-1:{}", key("witness.key"));
        self.ok(&[
            "verify-bundle",
            "trust-root",
            "--id",
            "root-1",
            "--verifier",
            "verifier-a",
            "--stage",
            "stage.json",
            "--manifest",
            manifest,
            "--producer",
            &producer,
            "--witness",
            &witness,
            "--out",
            out,
        ]);
    }

    /// What the real verifier says about a bundle, with the source tree checked too.
    fn verdict(&self, root: &str, bundle: &str) -> Value {
        let context = VerifyContext {
            source_tree_root: Some(self.path("tree")),
            ..VerifyContext::default()
        };
        let report = verify_bundle_file(&self.path(root), &self.path(bundle), &context)
            .expect("the verifier reads both files");
        serde_json::to_value(report).expect("report JSON")
    }

    fn read(&self, name: &str) -> Value {
        serde_json::from_slice(&fs::read(self.path(name)).expect("read")).expect("JSON")
    }
}

/// The end of a witness window that this test cannot outlive.
const LATE: &str = "9000000000000000000";

#[test]
fn an_observed_run_becomes_a_bundle_that_the_verifier_passes() {
    let bench = Bench::witnessed();
    bench.seal("draft.json", "bundle.json");
    bench.trust_root("manifest.json", "root.json");

    let report = bench.verdict("root.json", "bundle.json");
    assert!(report["verdict"]["Pass"].is_object(), "{report}");
    assert_eq!(report["granted_support"], "local_deterministic_control");
    assert_eq!(report["scope_label"], "local in scope");

    // The bundle holds what was measured: the log's own records, and only the program from the build folder.
    let bundle = bench.read("bundle.json");
    let log = fs::read_to_string(bench.path("log")).expect("log");
    let records: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str(line).expect("record"))
        .collect();
    assert_eq!(bundle["steps"], json!(records));
    let cp = Digest::of_bytes(&fs::read("/bin/cp").expect("cp"));
    assert_eq!(
        bundle["pins"]["components"],
        json!([{ "name": "cp", "commit": COMMIT, "binary_digest": cp }])
    );
}

/// BD-068.01: the milestone's collector takes a bundle that passed, from the bundle to the signed stage receipt. The
/// row in the frozen tree and the key are the test's; the claims, steps, outputs and scope are those of a real run.
#[test]
fn the_collector_accepts_the_stage_receipt_of_a_passed_bundle() {
    let bench = Bench::new();
    let row_key = "7".repeat(64);
    let row = format!(
        "[[stages]]\nstage_key = \"{row_key}\"\nmilestone = \"M0\"\ngate = \"{TOY_GATE_ID}\"\ntreatment = \"exit\"\n\
         wp = \"WP-06\"\nbead = \"BD-013\"\nfallback = \"date moves\"\nkind = \"deterministic\"\n\
         expected_roster = \"toy/stage.json\"\nmutated_controls = \"none\"\n"
    );
    for folder in ["tree/registries", "tree/toy"] {
        fs::create_dir(bench.path(folder)).expect("folder");
    }
    fs::write(bench.path("tree/registries/stage_designs.toml"), row).expect("design row");
    write_json(&bench.path("tree/toy/stage.json"), &stage_file());
    bench.write_manifest("manifest.json", "host-a");
    bench.run_and_witness();
    bench.seal("draft.json", "bundle.json");
    bench.trust_root("manifest.json", "root.json");

    let root = load_trust_root(&bench.path("root.json"), VERIFY_BUDGET).expect("trust root");
    let context = VerifyContext {
        source_tree_root: Some(bench.path("tree")),
        ..VerifyContext::default()
    };
    let mut bundle = load_bundle(&bench.path("bundle.json"), VERIFY_BUDGET).expect("bundle");
    let report = verify_bundle(&root, &bundle, &context);
    let receipt = StageReceiptInput::of_pass(&report, &bundle, &root).expect("a passed bundle");
    write_json(&bench.path("receipt.json"), &json!(receipt));
    bench.ok(&["verify-bundle", "keygen", "--key", "verifier.key"]);
    bench.ok(&[
        "sign-collection-receipt",
        "--key",
        "verifier.key",
        "--input",
        "receipt.json",
        "--out",
        "signed.json",
        "--json",
    ]);
    let mut signed: StageReceiptInput =
        serde_json::from_value(bench.read("signed.json")).expect("signed receipt");

    let slots = milestone_slots(MilestoneId::M0, &bench.path("tree"), &root).expect("rows");
    let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots).expect("roster");
    let trust = CollectionTrust {
        verifier_principal: "verifier-a".to_string(),
        verifier_verifying_key: load_signing_key(&bench.path("verifier.key"))
            .expect("key")
            .verifying_key(),
        registered_bootstrap_logs: vec![],
    };
    // The frozen cut is the digest of the manifest file, whose bytes are canonical.
    let cut = blake3_wire_digest(&fs::read(bench.path("manifest.json")).expect("manifest"));
    let collect = |receipt: &StageReceiptInput| {
        collect_milestone(
            &trust,
            &roster,
            &cut,
            std::slice::from_ref(receipt),
            &BTreeMap::new(),
        )
    };
    let collected = json!(collect(&signed).expect("the collector accepts it"));
    let passed = &json!(report)["verdict"]["Pass"]["independent_rerun"];
    assert_eq!(
        collected["stage_records"],
        json!([{
            "stage_key": row_key, "gate": TOY_GATE_ID, "treatment": "exit", "build_cut_digest": cut,
            "outcome": {
                "kind": "passed", "receipt_ids": [passed], "admitted_scopes": ["bd-068.02-producer"],
            },
        }])
    );

    signed.scope = "a wider scope".to_string();
    let failure = collect(&signed).expect_err("changed after it was signed");
    assert!(failure.reason.contains("signature"), "{}", failure.reason);

    // A `Pass` issues no receipt for a bundle that it did not judge, and a bundle that fails has none.
    let mut other = bundle.clone();
    other.bundle_id = blake3_wire_digest(b"another bundle");
    let error = StageReceiptInput::of_pass(&report, &other, &root).expect_err("another bundle");
    assert!(error.contains("does not belong"), "{error}");
    bundle.argv.push("--more".to_string());
    let failed = verify_bundle(&root, &bundle, &context);
    let error = StageReceiptInput::of_pass(&failed, &bundle, &root).expect_err("a failed bundle");
    assert!(error.contains("only a `Pass`"), "{error}");
}

#[test]
fn a_draft_needs_an_observed_complete_and_unchanged_run() {
    let bench = Bench::new();
    let refused = |log: &str, why: &str| bench.refused(8, why, &bench.draft_args(log, "none.json"));

    bench.begin("short");
    bench.step("short", 0, TOY_GATE_STEPS[0], true);
    refused("short", "Truncated");

    bench.begin("asserted");
    bench.step("asserted", 0, TOY_GATE_STEPS[0], true);
    bench.step("asserted", 1, TOY_GATE_STEPS[1], true);
    let claimed = format!("{}={}", TOY_GATE_STEPS[2], Digest::of_bytes(OUTPUTS[2]));
    let detail = json!({ "cut": TOY_GATE_CUT }).to_string();
    bench.ok(&[
        "e2e-log",
        "step",
        "--log",
        "asserted",
        "--roster",
        "roster.json",
        "--run-id",
        "asserted",
        "--step",
        TOY_GATE_STEPS[2],
        "--world",
        "Replay",
        "--command",
        "cp",
        "--exit-code",
        "0",
        "--duration-ms",
        "1",
        "--output-digest",
        &claimed,
        "--detail-json",
        &detail,
    ]);
    refused("asserted", "AssertedNotObserved");

    bench.begin("silent");
    bench.step("silent", 0, TOY_GATE_STEPS[0], true);
    bench.step("silent", 1, TOY_GATE_STEPS[1], false);
    bench.step("silent", 2, TOY_GATE_STEPS[2], true);
    refused(
        "silent",
        "no step logged the output `toy_step_02_exact_balance`",
    );

    bench.begin("wrong");
    bench.step("wrong", 0, TOY_GATE_STEPS[0], true);
    bench.step("wrong", 1, TOY_GATE_STEPS[0], true);
    bench.step("wrong", 2, TOY_GATE_STEPS[2], true);
    refused("wrong", "but the stage registers");

    bench.begin("swapped");
    bench.step("swapped", 0, TOY_GATE_STEPS[0], true);
    fs::write(bench.path("oracle"), "other digests").expect("change the input");
    bench.step("swapped", 1, TOY_GATE_STEPS[1], true);
    bench.step("swapped", 2, TOY_GATE_STEPS[2], true);
    refused(
        "swapped",
        "input `oracle_derivation` changed during the run",
    );

    assert!(!bench.path("none.json").exists());
}

#[test]
fn a_draft_names_the_pinned_programs_with_their_own_commits() {
    let bench = Bench::new();
    bench.run("log");
    let draft = |out| {
        let mut args = bench.draft_args("log", out);
        args.extend(["--pins", "pins"]);
        args
    };
    fs::create_dir(bench.path("pins")).expect("pins");
    bench.refused(8, "has no build record", &draft("none.json"));

    // SHA-256 of `abc` from FIPS 180-2, B.1; its BLAKE3 from the `b3sum` command line.
    let pin = "455fd0fd5f3a4b512f54685e96249924362e4385";
    let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let blake3 = "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85";
    let record = json!({ "component": "fa", "commit": pin, "program_sha256": sha256 });
    write_json(&bench.path("pins/fa.build.json"), &record);
    fs::write(bench.path("pins/fa"), "abc").expect("program");
    bench.ok(&draft("pinned.json"));
    let components = &bench.read("pinned.json")["pins"]["components"];
    assert_eq!(
        components[1],
        json!({ "name": "fa", "commit": pin, "binary_digest": blake3 })
    );

    fs::write(bench.path("pins/fa"), "abd").expect("another program");
    bench.refused(8, "is not the program that", &draft("none.json"));
}

#[test]
fn a_draft_needs_the_tree_and_the_programs_of_its_commit() {
    let bench = Bench::new();
    bench.run("log");

    let mut args = bench.draft_args("log", "none.json");
    let at = args.iter().position(|arg| *arg == "/bin").expect("bin dir");
    args[at] = "/opt/elsewhere";
    bench.refused(8, "no step ran a program from", &args);

    let mut args = bench.draft_args("log", "none.json");
    let at = args.iter().position(|arg| *arg == COMMIT).expect("commit");
    args[at] = "0f1e2d3";
    bench.refused(2, "full 40-digit commit id", &args);

    fs::write(bench.path("tree/main.rs"), "fn main() { panic!() }\n").expect("change");
    bench.refused(
        8,
        "the build used source tree",
        &bench.draft_args("log", "none.json"),
    );
}

#[test]
fn a_witness_signs_only_what_it_saw_itself() {
    let bench = Bench::new();
    bench.run("log");
    bench.run("other");
    bench.ok(&bench.draft_args("log", "draft.json"));

    let refused = |why: &str, log: &str, principal: &str, end: &str| {
        bench.refused(
            8,
            why,
            &bench.witness_args(log, principal, end, "none.json"),
        );
    };
    refused("cannot be the producer", "log", "producer-a", LATE);
    refused("are not the steps of this log", "other", "witness-a", LATE);
    refused(
        "outside its window",
        "log",
        "witness-a",
        "1700000000000000001",
    );

    fs::set_permissions(bench.path("witness.key"), fs::Permissions::from_mode(0o644))
        .expect("open the key to others");
    bench.refused(
        7,
        "",
        &bench.witness_args("log", "witness-a", LATE, "none.json"),
    );
    assert!(!bench.path("none.json").exists());
}

#[test]
fn the_verifier_refuses_what_a_dishonest_producer_seals() {
    let bench = Bench::witnessed();
    bench.trust_root("manifest.json", "root.json");

    // Each change is made after the witness signed, and sealed with the producer's real key.
    type Change = fn(&mut Value);
    let changes: [(&str, Change); 4] = [
        ("steps", |draft| {
            draft["steps"][1]["duration_ms"] = json!("987654321")
        }),
        ("outputs", |draft| {
            draft["outputs"][0]["digest"] = draft["outputs"][1]["digest"].clone()
        }),
        ("commit", |draft| {
            draft["pins"]["components"][0]["commit"] = json!("a".repeat(40))
        }),
        ("argv", |draft| draft["argv"][3] = json!("another-cut")),
    ];
    for (name, change) in changes {
        let mut draft = bench.read("draft.json");
        change(&mut draft);
        let (draft_file, bundle) = (format!("{name}.draft"), format!("{name}.bundle"));
        write_json(&bench.path(&draft_file), &draft);
        bench.seal(&draft_file, &bundle);
        let report = bench.verdict("root.json", &bundle);
        assert!(report["verdict"]["Fail"].is_object(), "{name}: {report}");
    }

    // The honest bundle fails too when the verifier registered another machine.
    bench.seal("draft.json", "bundle.json");
    bench.write_manifest("manifest-b.json", "host-b");
    bench.trust_root("manifest-b.json", "root-b.json");
    let report = bench.verdict("root-b.json", "bundle.json");
    assert!(report["verdict"]["Fail"].is_object(), "{report}");
}

#[test]
fn a_stage_file_cannot_name_its_own_runner() {
    let bench = Bench::new();
    let mut stage = stage_file();
    stage["registration"]["allowed_runner_hosts"] = json!(["host-a"]);
    write_json(&bench.path("named.json"), &stage);
    bench.refused(
        8,
        "belongs to a measured runner",
        &[
            "verify-bundle",
            "roster",
            "--stage",
            "named.json",
            "--out",
            "none.json",
        ],
    );
    bench.refused(2, "unknown subcommand", &["verify-bundle", "sign"]);
}
