//! Exercise setup, admission and recovery through separate native CLI processes.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::{Envelope, EvidenceCutView, Status, decode_envelope_strict};
use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

fn invoke(args: &[&str]) -> Envelope<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert_eq!(output.stdout.iter().filter(|b| **b == b'\n').count(), 1);
    let (envelope, _) = decode_envelope_strict::<Value>(
        &output.stdout,
        DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 48, 32768),
    )
    .unwrap();
    assert_eq!(output.status.code(), Some(i32::from(envelope.exit.as_u8())));
    envelope
}

struct Fixture {
    directory: TempDir,
    root: PathBuf,
    request: Value,
}

impl Fixture {
    fn new() -> Self {
        // Discover the complete setup through the shipped documentation surface.
        let docs = invoke(&["robot-docs", "schemas", "--json"]);
        let scenario = &docs.data.unwrap()["synthetic_intake"]["scenario_example"];
        Self::from_scenario(scenario)
    }

    fn from_scenario(scenario: &Value) -> Self {
        let directory = tempdir().unwrap();
        let root = directory.path().join("company");
        let input = directory.path().join("scenario.json");
        fs::write(&input, serde_json::to_vec(scenario).unwrap()).unwrap();
        let setup = invoke(&[
            "intake",
            "--cell",
            root.to_str().unwrap(),
            "--initialize",
            input.to_str().unwrap(),
            "--json",
        ]);
        assert_eq!(setup.exit.as_u8(), 0, "{setup:?}");
        assert_eq!(setup.status, Status::Prepared);
        assert!(setup.synthetic);
        assert!(setup.effect.is_none());
        let data = setup.data.unwrap();
        assert!(data["next_request_unavailable_reason"].is_null());
        let request = data["next_request"].clone();
        assert!(!request.is_null());
        Self {
            directory,
            root,
            request,
        }
    }

    fn input(&self, request: &Value) -> PathBuf {
        let path = self.directory.path().join("request.json");
        fs::write(&path, serde_json::to_vec(request).unwrap()).unwrap();
        path
    }

    fn submit(&self, request: &Value) -> Envelope<Value> {
        let path = self.input(request);
        invoke(&[
            "intake",
            "--cell",
            self.root.to_str().unwrap(),
            "--input",
            path.to_str().unwrap(),
            "--json",
        ])
    }

    fn submit_with_timeout(&self, request: &Value, timeout_ms: &str) -> Envelope<Value> {
        let path = self.input(request);
        invoke(&[
            "intake",
            "--cell",
            self.root.to_str().unwrap(),
            "--input",
            path.to_str().unwrap(),
            "--timeout-ms",
            timeout_ms,
            "--json",
        ])
    }

    fn status(&self, occurrence: &str) -> Envelope<Value> {
        invoke(&[
            "action",
            "status",
            "--cell",
            self.root.to_str().unwrap(),
            "--occurrence",
            occurrence,
            "--json",
        ])
    }

    fn recover(&self, occurrence: &str) -> Envelope<Value> {
        invoke(&[
            "intake",
            "--cell",
            self.root.to_str().unwrap(),
            "--recover",
            "--occurrence",
            occurrence,
            "--json",
        ])
    }
}

fn balance(output: &Envelope<Value>, physical: &str, reserved: &str, free: &str) {
    let stock = &output.data.as_ref().unwrap()["balances"]["stock"];
    assert_eq!(stock["physical"], physical);
    assert_eq!(stock["reserved"], reserved);
    assert_eq!(stock["free"], free);
    assert_eq!(stock["unit"], "dry-short-ton");
}

#[test]
fn cell_orientation_discovers_resources_and_follows_original_receipts_without_writes() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    let empty = invoke(&["triage", "--cell", root, "--json"]);
    assert_eq!(empty.exit.as_u8(), 0, "{empty:?}");
    assert_eq!(empty, invoke(&["--cell", root, "--json"]));
    assert_eq!(empty.data.as_ref().unwrap()["recorded_occurrences"], "0");
    assert_eq!(empty.data.as_ref().unwrap()["pending_effect_count"], "0");
    // No frame is committed yet, so no head may be named. The cut itself is still reported.
    assert_eq!(empty.as_of, EvidenceCutView::unavailable());
    assert!(empty.data.as_ref().unwrap()["committed_head"].is_null());
    assert!(empty.data.as_ref().unwrap()["cut"].is_string());
    balance(&empty, "100", "0", "100");

    let admitted = fixture.submit(&fixture.request);
    assert_eq!(admitted.exit.as_u8(), 0);
    let mut alias = fixture.request.clone();
    alias["identity"]["occurrence"] = json!("new-transport-original-effect");
    let aliased = fixture.submit(&alias);
    assert_eq!(aliased.exit.as_u8(), 0);
    let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
        let path = fixture.root.join("cell").join(name);
        (path.clone(), fs::read(path).unwrap())
    });
    for route in ["triage", "capabilities", "next", "doctor"] {
        let result = invoke(&[route, "--cell", root, "--json"]);
        assert_eq!(
            result.exit.as_u8(),
            if route == "doctor" { 4 } else { 0 },
            "{result:?}"
        );
        assert!(result.synthetic);
        assert!(result.effect.is_none());
        assert!(result.mandate.is_some());
        assert_ne!(result.status, Status::CommittedSim);
        let data = result.data.as_ref().unwrap();
        assert_eq!(data["read_state"], "VerifiedAtHead");
        assert_eq!(
            data["committed_head"],
            aliased.data.as_ref().unwrap()["head"]
        );
        assert_eq!(data["recorded_occurrences"], "2");
        assert_eq!(data["recorded_effects"], "1");
        assert_eq!(data["pending_effect_count"], "1");
        assert_eq!(data["pending_effects"][0]["occurrence"], "reserve-1");
        assert_eq!(data["balances"]["stock"]["authority_used"], "60");
        assert_eq!(data["balances"]["stock"]["authority_remaining"], "40");
        assert_eq!(data["gate_status"], "Pending");
        assert_eq!(data["independent_verification"], false);
        assert_eq!(data["verbs"].is_array(), route == "capabilities");
        balance(&result, "100", "60", "40");
        assert_eq!(result.next_actions.len(), 1);
        assert_eq!(
            data["action"],
            serde_json::to_value(&result.next_actions[0]).unwrap()
        );
        let argv = &result.next_actions[0].argv;
        assert!(argv.contains(&"--occurrence=reserve-1".to_owned()));
        if route == "next" {
            let receipt = invoke(&argv.iter().skip(1).map(String::as_str).collect::<Vec<_>>());
            assert_eq!(receipt.exit.as_u8(), 0, "{receipt:?}");
            assert_eq!(receipt.data.as_ref().unwrap()["occurrence"], "reserve-1");
            assert_eq!(
                receipt.data.as_ref().unwrap()["head"],
                data["committed_head"]
            );
        }
    }
    for (path, bytes) in controls {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn cell_orientation_exposes_only_original_recovery_until_the_head_is_known() {
    let mut fixture = Fixture::new();
    fixture.request["identity"]["occurrence"] = json!("--original-occurrence");
    let cell = fixture.root.join("cell");
    let old: Value = serde_json::from_slice(&fs::read(cell.join("HEAD")).unwrap()).unwrap();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let candidate: Value = serde_json::from_slice(&fs::read(cell.join("HEAD")).unwrap()).unwrap();
    let fence: Value = serde_json::from_slice(&fs::read(cell.join("FENCE")).unwrap()).unwrap();
    let marker = json!({
        "schema":"fquarry.cell-recovery.v1", "old":old["tip"], "candidate":candidate["tip"],
        "occurrence":"--original-occurrence", "epoch":fence["epoch"],
    });
    let marker_bytes = to_jcs_bytes(&marker, DecodeBudget::standard()).unwrap();
    fs::write(cell.join("RECOVERY"), &marker_bytes).unwrap();
    let head_before = fs::read(cell.join("HEAD")).unwrap();
    let result = invoke(&["next", "--cell", fixture.root.to_str().unwrap(), "--json"]);
    assert_eq!(result.exit.as_u8(), 4, "{result:?}");
    assert_eq!(result.refusal.as_ref().unwrap().code, "FQUARRY-REF-238");
    assert!(result.effect.is_none());
    assert!(result.as_of.committed_head.is_none());
    let data = result.data.as_ref().unwrap();
    assert_eq!(data["read_state"], "RecoveryRequired");
    assert!(data["committed_head"].is_null());
    assert!(data["balances"].is_null());
    assert!(data["pending_effects"].is_null());
    assert_eq!(fs::read(cell.join("RECOVERY")).unwrap(), marker_bytes);
    assert_eq!(fs::read(cell.join("HEAD")).unwrap(), head_before);
    assert_eq!(result.next_actions.len(), 1);
    let argv = &result.next_actions[0].argv;
    assert!(argv.contains(&"--recover".to_owned()));
    assert!(argv.contains(&"--occurrence=--original-occurrence".to_owned()));
    let recovered = invoke(&argv.iter().skip(1).map(String::as_str).collect::<Vec<_>>());
    assert_eq!(recovered.exit.as_u8(), 0, "{recovered:?}");
    let after = invoke(&["triage", "--cell", fixture.root.to_str().unwrap(), "--json"]);
    assert_eq!(after.exit.as_u8(), 0, "{after:?}");
    balance(&after, "100", "60", "40");
    assert_eq!(after.data.as_ref().unwrap()["recorded_occurrences"], "1");
    assert_eq!(fs::read(cell.join("HEAD")).unwrap(), head_before);

    // Malformed pending identity still withholds quantities and supplies no
    // executable replacement occurrence. Reading it performs no repair.
    fs::write(cell.join("RECOVERY"), b"unusable recovery control").unwrap();
    let unavailable = invoke(&["next", "--cell", fixture.root.to_str().unwrap(), "--json"]);
    assert_eq!(unavailable.exit.as_u8(), 4, "{unavailable:?}");
    assert_eq!(unavailable.data.as_ref().unwrap()["available"], false);
    assert!(unavailable.data.as_ref().unwrap()["action"].is_null());
    assert!(unavailable.next_actions.is_empty());
    assert_eq!(
        fs::read(cell.join("RECOVERY")).unwrap(),
        b"unusable recovery control"
    );
}

#[test]
fn cell_orientation_retains_held_receipts_but_denies_revoked_scope_without_disclosure() {
    let fixture = Fixture::new();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let mut scenario = fquarry_runtime::intake::scenario_example();
    scenario["permit_enforcement"] = json!("ActiveHold");
    let held = fixture.directory.path().join("held-control");
    fquarry_runtime::intake::provision_synthetic(&held, &serde_json::to_vec(&scenario).unwrap())
        .unwrap();
    fs::copy(
        held.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    let result = invoke(&["next", "--cell", fixture.root.to_str().unwrap(), "--json"]);
    assert_eq!(result.exit.as_u8(), 4, "{result:?}");
    let data = result.data.as_ref().unwrap();
    assert_eq!(data["modeled_obligations"]["hold"], "Held");
    assert_eq!(data["pending_effect_count"], "1");
    assert!(
        result.next_actions[0]
            .argv
            .contains(&"--occurrence=reserve-1".to_owned())
    );
    let receipt = invoke(
        &result.next_actions[0]
            .argv
            .iter()
            .skip(1)
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    assert_eq!(receipt.exit.as_u8(), 0, "{receipt:?}");
    assert_eq!(receipt.data.as_ref().unwrap()["occurrence"], "reserve-1");

    scenario["mandate_revoked"] = json!(true);
    let revoked = fixture.directory.path().join("revoked-control");
    fquarry_runtime::intake::provision_synthetic(&revoked, &serde_json::to_vec(&scenario).unwrap())
        .unwrap();
    fs::copy(
        revoked.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    fs::write(fixture.root.join("cell/RECOVERY"), b"private-occurrence").unwrap();
    fs::write(fixture.root.join("cell/HEAD"), b"private-corrupt-head").unwrap();
    for route in ["triage", "next", "capabilities", "doctor"] {
        let denied = invoke(&[route, "--cell", fixture.root.to_str().unwrap(), "--json"]);
        assert_eq!(denied.exit.as_u8(), 7, "{denied:?}");
        assert_eq!(denied.refusal.as_ref().unwrap().code, "FQUARRY-REF-307");
        assert!(denied.data.is_none());
        assert!(denied.effect.is_none());
        assert!(denied.mandate.is_none());
        assert!(denied.as_of.committed_head.is_none());
        assert!(!serde_json::to_string(&denied).unwrap().contains("private-"));
    }
}

#[test]
fn cell_orientation_never_initializes_missing_paths() {
    let directory = tempdir().unwrap();
    let missing = directory.path().join("missing-cell");
    for route in ["triage", "next", "capabilities", "doctor"] {
        let absent = invoke(&[route, "--cell", missing.to_str().unwrap(), "--json"]);
        assert_eq!(absent.exit.as_u8(), 5, "{absent:?}");
        assert_eq!(absent.refusal.unwrap().code, "FQUARRY-REF-235");
        assert!(!missing.exists());
        let relative = invoke(&[route, "--cell", "relative-cell", "--json"]);
        assert_eq!(relative.exit.as_u8(), 2, "{relative:?}");
    }
}

#[test]
fn cell_orientation_withholds_both_action_projections_when_original_tokens_are_not_admitted() {
    for unsafe_component in ["occurrence", "cell"] {
        let mut fixture = Fixture::new();
        if unsafe_component == "occurrence" {
            fixture.request["identity"]["occurrence"] = json!("reserve;original");
        } else {
            let root = fixture.directory.path().join("company;original");
            fs::rename(&fixture.root, &root).unwrap();
            fixture.root = root;
        }
        let admitted = fixture.submit(&fixture.request);
        assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");
        let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
            let path = fixture.root.join("cell").join(name);
            (path.clone(), fs::read(path).unwrap())
        });
        for route in ["triage", "next", "capabilities", "doctor"] {
            let result = invoke(&[route, "--cell", fixture.root.to_str().unwrap(), "--json"]);
            assert_eq!(
                result.exit.as_u8(),
                if route == "doctor" { 4 } else { 0 },
                "{result:?}"
            );
            let data = result.data.as_ref().unwrap();
            assert_eq!(data["available"], false, "{unsafe_component}: {result:?}");
            assert!(data["action"].is_null());
            assert!(result.next_actions.is_empty());
            assert!(
                data["reason"]
                    .as_str()
                    .is_some_and(|reason| !reason.is_empty())
            );
            assert_eq!(
                data["pending_effects"][0]["occurrence"],
                fixture.request["identity"]["occurrence"]
            );
            assert_eq!(
                data["committed_head"],
                admitted.data.as_ref().unwrap()["head"]
            );
            assert_eq!(data["recorded_occurrences"], "1");
        }
        for (path, bytes) in controls {
            assert_eq!(fs::read(path).unwrap(), bytes);
        }
    }
}

#[test]
fn stored_ledger_replays_original_receipt_cuts_from_installed_configuration() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    let empty = invoke(&["ledger", "replay", "--cell", root, "--json"]);
    assert_eq!(empty.exit.as_u8(), 0, "{empty:?}");
    assert!(empty.data.as_ref().unwrap()["head"].is_null());
    assert!(empty.as_of.committed_head.is_none());
    assert_eq!(
        empty.data.as_ref().unwrap()["reservation_projection"]["balances"]["stock"]["free"],
        "100"
    );

    let reserved = fixture.submit(&fixture.request);
    assert_eq!(reserved.exit.as_u8(), 0, "{reserved:?}");
    let first = &reserved.data.as_ref().unwrap()["head"];
    let mut alias = fixture.request.clone();
    alias["identity"]["occurrence"] = json!("reserve-alias");
    let aliased = fixture.submit(&alias);
    assert_eq!(aliased.exit.as_u8(), 0, "{aliased:?}");
    let alias_head = &aliased.data.as_ref().unwrap()["head"];
    let mut fulfil = fixture.request.clone();
    fulfil["identity"]["occurrence"] = json!("deliver-part");
    fulfil["identity"]["transition"] = json!("deliver-part");
    fulfil["identity"]["phase"] = json!("Fulfilled");
    fulfil["identity"]["predecessor"] = json!("reserve-1");
    fulfil["operation"] = json!({"Fulfil":{
        "amounts":{"stock":"20","slots":"15","headroom":"3"},
    }});
    let delivered = fixture.submit(&fulfil);
    assert_eq!(delivered.exit.as_u8(), 0, "{delivered:?}");
    let active = &delivered.data.as_ref().unwrap()["head"];
    let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
        let path = fixture.root.join("cell").join(name);
        (path.clone(), fs::read(path).unwrap())
    });

    for occurrence in ["reserve-1", "reserve-alias"] {
        let replay = invoke(&[
            "ledger",
            "replay",
            "--cell",
            root,
            "--receipt",
            occurrence,
            "--json",
        ]);
        assert_eq!(replay.exit.as_u8(), 0, "{replay:?}");
        assert!(replay.synthetic);
        assert!(replay.effect.is_none());
        assert_ne!(replay.status, Status::CommittedSim);
        let data = replay.data.as_ref().unwrap();
        assert_eq!(data["head"], *first);
        assert_eq!(data["frames"], "1");
        assert_eq!(data["aliases"], "0");
        assert_eq!(data["requested_receipt"], occurrence);
        assert_eq!(
            data["original_receipt"],
            reserved.data.as_ref().unwrap()["receipt"]
        );
        assert_eq!(data["read_evidence"]["freshness"], "Historical");
        assert_eq!(
            data["input_resolution"],
            "OwnerProvisionedSyntheticScenario"
        );
        assert_eq!(data["current_receipt_authority_checked"], true);
        assert_eq!(data["independent_verification"], false);
        assert_eq!(data["appended_frames"], "0");
        let stock = &data["reservation_projection"]["balances"]["stock"];
        assert_eq!(
            (
                stock["physical"].as_str(),
                stock["reserved"].as_str(),
                stock["free"].as_str()
            ),
            (Some("100"), Some("60"), Some("40"))
        );
    }
    let trace = invoke(&[
        "ledger",
        "trace",
        "--cell",
        root,
        "--head",
        alias_head["digest"].as_str().unwrap(),
        "--json",
    ]);
    assert_eq!(trace.exit.as_u8(), 0, "{trace:?}");
    let trace_data = trace.data.as_ref().unwrap();
    assert_eq!(trace_data["head"], *alias_head);
    assert_eq!(trace_data["frames"], "2");
    assert_eq!(trace_data["aliases"], "1");
    assert_eq!(
        trace_data["entries"][1]["identity"]["occurrence"],
        "reserve-alias"
    );
    assert_eq!(trace_data["entries"][1]["applies_effect"], false);

    for route in ["show", "verify", "trace", "replay"] {
        let read = invoke(&[
            "ledger", route, "--cell", root, "--head", "active", "--json",
        ]);
        assert_eq!(read.exit.as_u8(), 0, "{read:?}");
        let data = read.data.as_ref().unwrap();
        assert_eq!(data["head"], *active);
        assert_eq!(data["frames"], "3");
        assert_eq!(data["original_effects"], "2");
        assert!(read.effect.is_none());
        if route == "replay" {
            let stock = &data["reservation_projection"]["balances"]["stock"];
            assert_eq!(
                (
                    stock["physical"].as_str(),
                    stock["reserved"].as_str(),
                    stock["free"].as_str()
                ),
                (Some("80"), Some("40"), Some("40"))
            );
        }
    }
    let genesis = invoke(&[
        "ledger", "replay", "--cell", root, "--head", "genesis", "--json",
    ]);
    assert_eq!(genesis.exit.as_u8(), 0, "{genesis:?}");
    assert_eq!(genesis.data.as_ref().unwrap()["frames"], "0");
    assert_eq!(
        genesis.data.as_ref().unwrap()["reservation_projection"]["balances"]["stock"]["free"],
        "100"
    );
    for (path, bytes) in controls {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn stored_ledger_preserves_scoped_history_when_current_freshness_is_unavailable() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    let first = fixture.submit(&fixture.request);
    assert_eq!(first.exit.as_u8(), 0);
    let mut alias = fixture.request.clone();
    alias["identity"]["occurrence"] = json!("later-alias");
    assert_eq!(fixture.submit(&alias).exit.as_u8(), 0);
    for (selector, value, freshness, reason) in [
        ("--receipt", "reserve-1", "Stale", "SupersededHead"),
        ("--head", "active", "Unknown", "MissingRoster"),
    ] {
        let read = invoke(&[
            "ledger",
            "replay",
            "--cell",
            root,
            selector,
            value,
            "--require-current",
            "--json",
        ]);
        assert_eq!(read.exit.as_u8(), 4, "{read:?}");
        assert_eq!(read.refusal.as_ref().unwrap().code, "FQUARRY-REF-238");
        let data = read.data.as_ref().unwrap();
        assert_eq!(data["read_evidence"]["freshness"], freshness);
        assert_eq!(data["read_evidence"]["degradation"], reason);
        assert_eq!(data["current_decision_admission"], "Withheld");
        assert_eq!(
            data["reservation_projection"]["balances"]["stock"]["free"],
            "40"
        );
        assert!(read.as_of.committed_head.is_some());
        assert!(read.effect.is_none());
    }
    let incompatible = invoke(&[
        "ledger",
        "show",
        "--cell",
        root,
        "--historical",
        "--require-current",
        "--json",
    ]);
    assert_eq!(incompatible.exit.as_u8(), 2);
}

#[test]
fn stored_ledger_never_falls_back_from_bad_selectors_or_initializes_a_missing_cell() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let unknown = "d".repeat(64);
    for args in [
        vec!["--head", unknown.as_str()],
        vec!["--receipt", "unrecorded-occurrence"],
    ] {
        let mut argv = vec!["ledger", "replay", "--cell", root];
        argv.extend(args);
        argv.push("--json");
        let rejected = invoke(&argv);
        assert_eq!(rejected.exit.as_u8(), 6, "{rejected:?}");
        assert_eq!(rejected.refusal.as_ref().unwrap().code, "FQUARRY-REF-231");
        assert!(rejected.data.is_none());
    }
    for args in [
        vec!["--head", "not-a-digest"],
        vec!["--head", "active", "--receipt", "reserve-1"],
        vec!["--input", "must-not-open.json"],
    ] {
        let mut argv = vec!["ledger", "show", "--cell", root];
        argv.extend(args);
        argv.push("--json");
        assert_eq!(invoke(&argv).exit.as_u8(), 2);
    }
    let missing = fixture.directory.path().join("missing-read-root");
    let absent = invoke(&[
        "ledger",
        "show",
        "--cell",
        missing.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(absent.exit.as_u8(), 5, "{absent:?}");
    assert!(!missing.exists());
    assert_eq!(
        invoke(&["ledger", "show", "--cell", "relative-cell", "--json"])
            .exit
            .as_u8(),
        2
    );
}

#[test]
fn stored_ledger_denies_revoked_reads_before_private_recovery_or_head_details() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let mut scenario = fquarry_runtime::intake::scenario_example();
    scenario["permit_enforcement"] = json!("ActiveHold");
    let held = fixture.directory.path().join("held-read-control");
    fquarry_runtime::intake::provision_synthetic(&held, &serde_json::to_vec(&scenario).unwrap())
        .unwrap();
    fs::copy(
        held.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    let historical = invoke(&[
        "ledger",
        "replay",
        "--cell",
        root,
        "--receipt",
        "reserve-1",
        "--json",
    ]);
    assert_eq!(historical.exit.as_u8(), 0, "{historical:?}");
    assert_eq!(
        historical.data.as_ref().unwrap()["reservation_projection"]["balances"]["stock"]["reserved"],
        "60"
    );

    fs::write(
        fixture.root.join("cell/RECOVERY"),
        b"private-pending-control",
    )
    .unwrap();
    let unresolved = invoke(&[
        "ledger",
        "replay",
        "--cell",
        root,
        "--receipt",
        "reserve-1",
        "--json",
    ]);
    assert_eq!(unresolved.exit.as_u8(), 4, "{unresolved:?}");
    assert_eq!(unresolved.refusal.as_ref().unwrap().code, "FQUARRY-REF-238");
    assert!(unresolved.data.is_none());
    assert!(unresolved.as_of.committed_head.is_none());
    assert!(unresolved.effect.is_none());
    assert_eq!(
        fs::read(fixture.root.join("cell/RECOVERY")).unwrap(),
        b"private-pending-control"
    );

    scenario["mandate_revoked"] = json!(true);
    let revoked = fixture.directory.path().join("revoked-read-control");
    fquarry_runtime::intake::provision_synthetic(&revoked, &serde_json::to_vec(&scenario).unwrap())
        .unwrap();
    fs::copy(
        revoked.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    fs::write(fixture.root.join("cell/HEAD"), b"private-corrupt-head").unwrap();
    for route in ["show", "trace", "verify", "replay"] {
        for receipt in ["reserve-1", "absent-receipt"] {
            let denied = invoke(&[
                "ledger",
                route,
                "--cell",
                root,
                "--receipt",
                receipt,
                "--json",
            ]);
            assert_eq!(denied.exit.as_u8(), 7, "{denied:?}");
            assert_eq!(denied.refusal.as_ref().unwrap().code, "FQUARRY-REF-307");
            assert!(denied.data.is_none());
            assert!(denied.as_of.committed_head.is_none());
            assert!(!serde_json::to_string(&denied).unwrap().contains("private-"));
        }
    }
}

#[test]
fn stored_ledger_rejects_a_replaced_opening_instead_of_reinterpreting_old_receipts() {
    let fixture = Fixture::new();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let head_before = fs::read(fixture.root.join("cell/HEAD")).unwrap();
    let mut scenario = fquarry_runtime::intake::scenario_example();
    scenario["resources"][0]["opening"] = json!("1000");
    let replacement = fixture.directory.path().join("changed-opening-control");
    fquarry_runtime::intake::provision_synthetic(
        &replacement,
        &serde_json::to_vec(&scenario).unwrap(),
    )
    .unwrap();
    fs::copy(
        replacement.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    for route in ["show", "verify", "trace", "replay"] {
        let rejected = invoke(&[
            "ledger",
            route,
            "--cell",
            fixture.root.to_str().unwrap(),
            "--receipt",
            "reserve-1",
            "--json",
        ]);
        assert_eq!(rejected.exit.as_u8(), 6, "{rejected:?}");
        assert_eq!(rejected.refusal.as_ref().unwrap().code, "FQUARRY-REF-231");
        assert!(rejected.data.is_none());
        assert!(rejected.effect.is_none());
    }
    assert_eq!(
        fs::read(fixture.root.join("cell/HEAD")).unwrap(),
        head_before
    );
}

fn replay_binding(fixture: &Fixture) -> PathBuf {
    let path = fixture.directory.path().join("replay-binding.json");
    fs::write(
        &path,
        serde_json::to_vec(&json!({
            "build":"a".repeat(64), "interpretation":"b".repeat(64),
            "class":"Exact", "target":"synthetic-test-target", "synthetic":true,
        }))
        .unwrap(),
    )
    .unwrap();
    path
}

#[test]
fn stored_ledger_exports_original_configuration_and_exact_selected_prefix() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    let binding = replay_binding(&fixture);
    let binding_path = binding.to_str().unwrap();
    let first = fixture.submit(&fixture.request);
    assert_eq!(first.exit.as_u8(), 0, "{first:?}");
    let mut alias = fixture.request.clone();
    alias["identity"]["occurrence"] = json!("export-alias");
    assert_eq!(fixture.submit(&alias).exit.as_u8(), 0);
    let mut fulfil = fixture.request.clone();
    fulfil["identity"]["occurrence"] = json!("export-delivery");
    fulfil["identity"]["transition"] = json!("export-delivery");
    fulfil["identity"]["phase"] = json!("Fulfilled");
    fulfil["identity"]["predecessor"] = json!("reserve-1");
    fulfil["operation"] = json!({"Fulfil":{
        "amounts":{"stock":"20","slots":"15","headroom":"3"},
    }});
    let delivered = fixture.submit(&fulfil);
    assert_eq!(delivered.exit.as_u8(), 0, "{delivered:?}");
    let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
        let path = fixture.root.join("cell").join(name);
        (path.clone(), fs::read(path).unwrap())
    });
    let first_head = &first.data.as_ref().unwrap()["head"];
    let active_head = &delivered.data.as_ref().unwrap()["head"];
    for (selector, value, count, head, physical, reserved) in [
        ("--head", "active", 3, active_head, "80", "40"),
        (
            "--head",
            first_head["digest"].as_str().unwrap(),
            1,
            first_head,
            "100",
            "60",
        ),
        ("--receipt", "reserve-1", 1, first_head, "100", "60"),
        ("--receipt", "export-alias", 1, first_head, "100", "60"),
        ("--head", "genesis", 0, &Value::Null, "100", "0"),
    ] {
        let output = invoke(&[
            "ledger",
            "replay",
            "--cell",
            root,
            selector,
            value,
            "--export-binding",
            binding_path,
            "--json",
        ]);
        assert_eq!(output.exit.as_u8(), 0, "{output:?}");
        assert!(output.synthetic);
        assert!(output.effect.is_none());
        let data = output.data.as_ref().unwrap();
        assert_eq!(&data["head"], head);
        assert_eq!(data["read_evidence"]["freshness"], "Historical");
        assert_eq!(data["current_receipt_authority_checked"], true);
        assert_eq!(data["independent_verification"], false);
        assert_eq!(
            data["replay_binding_assurance"],
            "CallerSuppliedMetadataRequiresIndependentExpectation"
        );
        let bundle = &data["replay_bundle"];
        assert_eq!(bundle["schema"], "fquarry.journal-replay.v1");
        assert_eq!(bundle["binding"]["synthetic"], true);
        assert_eq!(bundle["records"].as_array().unwrap().len(), count);
        if head.is_null() {
            assert!(bundle["terminal"].is_null());
        } else {
            assert_eq!(bundle["terminal"]["head"], head["digest"]);
            assert_eq!(bundle["terminal"]["sequence"], head["sequence"]);
        }
        let bytes = to_jcs_bytes(bundle, DecodeBudget::standard()).unwrap();
        assert_eq!(
            data["replay_bundle_digest"],
            blake3::hash(&bytes).to_hex().as_str()
        );
        let configuration = &data["resource_configuration"];
        // The replay input remains the original 100-st opening even after a
        // 20-st delivery. The selected cut determines the resulting balance.
        assert_eq!(configuration["resources"]["stock"]["opening"], "100");
        assert_eq!(configuration["schema"], "fquarry.reservation-config.v1");
        let configuration_bytes = to_jcs_bytes(configuration, DecodeBudget::standard()).unwrap();
        let mut hash = blake3::Hasher::new();
        hash.update(b"fquarry.reservation-config.v1\0");
        hash.update(&configuration_bytes);
        assert_eq!(
            data["resource_configuration_digest"],
            hash.finalize().to_hex().as_str()
        );
        let stock = &data["reservation_projection"]["balances"]["stock"];
        assert_eq!(stock["physical"], physical);
        assert_eq!(stock["reserved"], reserved);
        assert_eq!(data["appended_frames"], "0");
    }
    for (path, bytes) in controls {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn stored_ledger_export_requires_valid_explicit_binding_and_current_read_authority() {
    let fixture = Fixture::new();
    let root = fixture.root.to_str().unwrap();
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
    let binding = replay_binding(&fixture);
    let binding_path = binding.to_str().unwrap();
    for args in [
        vec![
            "ledger",
            "replay",
            "--export-binding",
            binding_path,
            "--json",
        ],
        vec![
            "ledger",
            "replay",
            "--input",
            "must-not-open",
            "--export-binding",
            binding_path,
            "--json",
        ],
        vec![
            "ledger",
            "show",
            "--cell",
            root,
            "--export-binding",
            binding_path,
            "--json",
        ],
    ] {
        let rejected = invoke(&args);
        assert_eq!(rejected.exit.as_u8(), 2, "{rejected:?}");
        assert!(rejected.data.is_none());
    }
    let original_binding = fs::read(&binding).unwrap();
    fs::write(&binding, b"{\"build\":\"bad-digest\"}").unwrap();
    let malformed = invoke(&[
        "ledger",
        "replay",
        "--cell",
        root,
        "--export-binding",
        binding_path,
        "--json",
    ]);
    assert_eq!(malformed.exit.as_u8(), 8, "{malformed:?}");
    assert_eq!(malformed.refusal.as_ref().unwrap().code, "FQUARRY-REF-491");
    assert!(malformed.data.is_none());
    let mut non_synthetic: Value = serde_json::from_slice(&original_binding).unwrap();
    non_synthetic["synthetic"] = json!(false);
    fs::write(&binding, serde_json::to_vec(&non_synthetic).unwrap()).unwrap();
    let denied_binding = invoke(&[
        "ledger",
        "replay",
        "--cell",
        root,
        "--export-binding",
        binding_path,
        "--json",
    ]);
    assert_eq!(denied_binding.exit.as_u8(), 5, "{denied_binding:?}");
    assert_eq!(
        denied_binding.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-235"
    );
    assert!(denied_binding.data.is_none());
    fs::write(&binding, original_binding).unwrap();

    let mut scenario = fquarry_runtime::intake::scenario_example();
    scenario["mandate_revoked"] = json!(true);
    let revoked = fixture.directory.path().join("revoked-export-control");
    fquarry_runtime::intake::provision_synthetic(&revoked, &serde_json::to_vec(&scenario).unwrap())
        .unwrap();
    fs::copy(
        revoked.join("SCENARIO.json"),
        fixture.root.join("SCENARIO.json"),
    )
    .unwrap();
    fs::write(fixture.root.join("cell/HEAD"), b"private-export-head").unwrap();
    for receipt in ["reserve-1", "unrecorded"] {
        let denied = invoke(&[
            "ledger",
            "replay",
            "--cell",
            root,
            "--receipt",
            receipt,
            "--export-binding",
            binding_path,
            "--json",
        ]);
        assert_eq!(denied.exit.as_u8(), 7, "{denied:?}");
        assert_eq!(denied.refusal.as_ref().unwrap().code, "FQUARRY-REF-307");
        assert!(denied.data.is_none());
        assert!(denied.as_of.committed_head.is_none());
        assert!(
            !serde_json::to_string(&denied)
                .unwrap()
                .contains("private-export-head")
        );
    }
}

#[test]
fn ordinary_intake_and_reopened_status_preserve_exact_resources() {
    let fixture = Fixture::new();
    let first = fixture.submit(&fixture.request);
    assert_eq!(first.exit.as_u8(), 0, "{first:?}");
    assert_eq!(first.status, Status::CommittedSim);
    assert_eq!(
        first.effect.as_ref().unwrap().domain_effect_key,
        "shipment-1"
    );
    assert!(first.synthetic);
    balance(&first, "100", "60", "40");
    let data = first.data.as_ref().unwrap();
    assert_eq!(data["runtime"]["live_cx"], true);
    assert_eq!(data["runtime"]["admission"], "Pending");
    assert_eq!(data["appended_frames"], "1");
    assert_eq!(data["balances"]["slots"]["free"], "35");
    assert_eq!(data["balances"]["headroom"]["free"], "4");
    assert!(data["economic_projection"].is_null());

    let status = fixture.status("reserve-1");
    assert_eq!(status.exit.as_u8(), 0);
    assert_eq!(status.status, Status::Ok);
    assert!(status.effect.is_none());
    assert_eq!(status.data.as_ref().unwrap()["receipt"], data["receipt"]);
    assert_eq!(status.data.as_ref().unwrap()["head"], data["head"]);
    balance(&status, "100", "60", "40");

    let retry = fixture.submit(&fixture.request);
    assert_eq!(retry.exit.as_u8(), 0);
    assert_eq!(retry.data.as_ref().unwrap()["append_kind"], "ExactRetry");
    assert_eq!(retry.data.as_ref().unwrap()["appended_frames"], "0");
    assert_eq!(retry.data.as_ref().unwrap()["head"], data["head"]);
    balance(&retry, "100", "60", "40");
}

#[test]
fn classified_economics_follow_exact_ticket_retries_corrections_and_historical_cuts() {
    use fquarry_core::money::{
        Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
        MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
    };
    use fquarry_wire::exact::PosixNanos;

    let money_basis = MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(0),
        "synthetic-period",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap();
    let mut scenario = fquarry_runtime::intake::scenario_example();
    scenario["economic_scope"] = json!({
        "coordinate": {
            "entity": scenario["company"],
            "book_basis": "synthetic-book-basis",
            "period_id": "synthetic-period",
        },
        "money_basis": money_basis,
        "policy": "synthetic-policy",
        "policy_digest": "11".repeat(32),
    });
    let fixture = Fixture::from_scenario(&scenario);
    let root = fixture.root.to_str().unwrap();
    let reserved = fixture.submit(&fixture.request);
    assert_eq!(reserved.exit.as_u8(), 0, "{reserved:?}");
    let empty = &reserved.data.as_ref().unwrap()["economic_projection"];
    assert_eq!(empty["recorded_event_count"], "0");
    assert_eq!(empty["gross_debits_cents"], "0");
    assert_eq!(empty["gross_credits_cents"], "0");

    // Amounts are explicit synthetic premises, independent of the tons consumed.
    let economics = |major_units| {
        let money = ExactMoney::new(money_basis.clone(), ExactRatio::from_integer(major_units));
        let leg = |account: &str, side: &str| {
            json!({
                "leg_id": account, "kind": "Product", "side": side, "account": account,
                "amount": {"Exact": money},
                "freight_role": null, "carrier": null, "freight_leg_class": null, "lot": null,
            })
        };
        json!([{
            "purpose": "synthetic-sale", "policy": "synthetic-policy",
            "legs": [leg("receivable", "Debit"), leg("revenue", "Credit")],
        }])
    };
    let mut fulfil = fixture.request.clone();
    fulfil["identity"]["occurrence"] = json!("economic-ticket");
    fulfil["identity"]["transition"] = json!("economic-ticket");
    fulfil["identity"]["phase"] = json!("Fulfilled");
    fulfil["identity"]["predecessor"] = json!("reserve-1");
    fulfil["operation"] = json!({"Fulfil": {
        "amounts": {"stock": "20", "slots": "15", "headroom": "3"},
    }});
    let head_before = fs::read(fixture.root.join("cell/HEAD")).unwrap();
    let missing = fixture.submit(&fulfil);
    assert_eq!(missing.exit.as_u8(), 2, "{missing:?}");
    assert_eq!(missing.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        fs::read(fixture.root.join("cell/HEAD")).unwrap(),
        head_before
    );
    fulfil["economics"] = economics(25);
    let mut foreign_policy = fulfil.clone();
    foreign_policy["economics"][0]["policy"] = json!("unprovisioned-policy");
    let rejected = fixture.submit(&foreign_policy);
    assert_eq!(rejected.exit.as_u8(), 6, "{rejected:?}");
    assert_eq!(rejected.refusal.as_ref().unwrap().code, "FQUARRY-REF-302");
    assert!(rejected.effect.is_none());
    assert_eq!(
        fs::read(fixture.root.join("cell/HEAD")).unwrap(),
        head_before
    );

    let delivered = fixture.submit(&fulfil);
    assert_eq!(delivered.exit.as_u8(), 0, "{delivered:?}");
    balance(&delivered, "80", "40", "40");
    let delivered_data = delivered.data.as_ref().unwrap();
    let original = &delivered_data["economic_projection"];
    assert_eq!(original["scope"], scenario["economic_scope"]);
    assert_eq!(original["recorded_event_count"], "1");
    assert_eq!(original["active_event_count"], "1");
    assert_eq!(original["superseded_event_count"], "0");
    assert_eq!(original["gross_debits_cents"], "2500");
    assert_eq!(original["gross_credits_cents"], "2500");
    assert_eq!(original["net_cents"], "0");
    assert_eq!(original["balanced"], true);
    assert_eq!(original["book_status"], "NotBookedInFA");
    assert_eq!(original["classification"], "OwnerProvidedSyntheticPremise");
    assert_eq!(original["coverage"], "CommittedJournalPrefixOnly");
    assert_eq!(original["independent_qualification"], "Pending");
    assert!(
        original["fold_digest"]
            .as_str()
            .is_some_and(|digest| digest.len() == 64)
    );

    let mut alias = fulfil.clone();
    alias["identity"]["occurrence"] = json!("economic-ticket-alias");
    let aliased = fixture.submit(&alias);
    assert_eq!(aliased.exit.as_u8(), 0, "{aliased:?}");
    assert_eq!(
        aliased.data.as_ref().unwrap()["economic_projection"],
        *original
    );
    let retry = fixture.submit(&alias);
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    assert_eq!(retry.data.as_ref().unwrap()["appended_frames"], "0");
    assert_eq!(
        retry.data.as_ref().unwrap()["head"],
        aliased.data.as_ref().unwrap()["head"]
    );
    assert_eq!(
        retry.data.as_ref().unwrap()["economic_projection"],
        *original
    );

    let mut correction = fulfil.clone();
    correction["identity"]["occurrence"] = json!("economic-ticket-r2");
    correction["identity"]["transition"] = json!("economic-ticket-r2");
    correction["identity"]["phase"] = json!("Corrected");
    correction["identity"]["predecessor"] = json!("economic-ticket");
    correction["operation"] = json!({"Correct": {
        "ticket": "economic-ticket",
        "amounts": {"stock": "18", "slots": "13", "headroom": "2"},
    }});
    correction["economics"] = economics(23);
    let corrected = fixture.submit(&correction);
    assert_eq!(corrected.exit.as_u8(), 0, "{corrected:?}");
    balance(&corrected, "82", "42", "40");
    let current = &corrected.data.as_ref().unwrap()["economic_projection"];
    assert_eq!(current["recorded_event_count"], "2");
    assert_eq!(current["active_event_count"], "1");
    assert_eq!(current["superseded_event_count"], "1");
    assert_eq!(current["gross_debits_cents"], "2300");
    assert_eq!(current["gross_credits_cents"], "2300");
    assert_eq!(current["net_cents"], "0");
    assert_eq!(current["balanced"], true);
    assert_ne!(current["fold_digest"], original["fold_digest"]);

    let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
        let path = fixture.root.join("cell").join(name);
        (path.clone(), fs::read(path).unwrap())
    });
    for read in [
        fixture.status("economic-ticket"),
        fixture.recover("economic-ticket"),
        invoke(&["triage", "--cell", root, "--json"]),
        invoke(&[
            "ledger", "replay", "--cell", root, "--head", "active", "--json",
        ]),
    ] {
        assert_eq!(read.exit.as_u8(), 0, "{read:?}");
        assert!(read.synthetic);
        assert!(read.effect.is_none());
        assert_eq!(read.data.as_ref().unwrap()["economic_projection"], *current);
    }
    for occurrence in ["economic-ticket", "economic-ticket-alias"] {
        let historical = invoke(&[
            "ledger",
            "replay",
            "--cell",
            root,
            "--receipt",
            occurrence,
            "--json",
        ]);
        assert_eq!(historical.exit.as_u8(), 0, "{historical:?}");
        let data = historical.data.as_ref().unwrap();
        assert_eq!(data["head"], delivered_data["head"]);
        assert_eq!(data["read_evidence"]["freshness"], "Historical");
        assert_eq!(data["economic_projection"], *original);
        assert_eq!(
            data["reservation_projection"]["balances"]["stock"]["physical"],
            "80"
        );
        assert_eq!(data["appended_frames"], "0");
        assert!(historical.effect.is_none());
    }
    for (path, bytes) in controls {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn ordinary_lifecycle_returns_current_effect_state_with_the_original_receipt() {
    let fixture = Fixture::new();
    let original = fixture.submit(&fixture.request);
    assert_eq!(original.exit.as_u8(), 0, "{original:?}");
    assert_eq!(
        original.data.as_ref().unwrap()["effect_state"]["remaining"],
        json!({"stock":"60","slots":"45","headroom":"8"})
    );
    let operations = [
        (
            "ticket-1",
            "Fulfilled",
            "reserve-1",
            json!({"Fulfil":{"amounts":{"stock":"20","slots":"15","headroom":"3"}}}),
            ("80", "40", "40"),
        ),
        (
            "ticket-2",
            "Fulfilled",
            "reserve-1",
            json!({"Fulfil":{"amounts":{"stock":"40","slots":"30","headroom":"5"}}}),
            ("40", "0", "40"),
        ),
        (
            "ticket-2-r2",
            "Corrected",
            "ticket-2",
            json!({"Correct":{"ticket":"ticket-2","amounts":{"stock":"35","slots":"28","headroom":"4"}}}),
            ("45", "5", "40"),
        ),
        (
            "release-1",
            "Released",
            "reserve-1",
            json!({"Release":{"amounts":{"stock":"5","slots":"2","headroom":"1"}}}),
            ("45", "0", "45"),
        ),
    ];
    let mut final_output = original.clone();
    for (event, phase, predecessor, operation, (physical, reserved, free)) in operations {
        let mut request = fixture.request.clone();
        request["identity"]["occurrence"] = json!(event);
        request["identity"]["transition"] = json!(event);
        request["identity"]["phase"] = json!(phase);
        request["identity"]["predecessor"] = json!(predecessor);
        request["operation"] = operation;
        final_output = fixture.submit(&request);
        assert_eq!(final_output.exit.as_u8(), 0, "{final_output:?}");
        balance(&final_output, physical, reserved, free);
    }
    let data = final_output.data.as_ref().unwrap();
    assert_eq!(data["head"]["sequence"], "4");
    assert_eq!(
        data["effect_state"]["remaining"],
        json!({"stock":"0","slots":"0","headroom":"0"})
    );
    assert_eq!(
        data["effect_state"]["released"],
        json!({"stock":"5","slots":"2","headroom":"1"})
    );
    assert_eq!(
        data["effect_state"]["tickets"]["ticket-2"],
        json!({
            "revision":"ticket-2-r2", "at":"100",
            "amounts":{"stock":"35","slots":"28","headroom":"4"},
        })
    );
    assert_eq!(data["balances"]["slots"]["free"], "37");
    assert_eq!(data["balances"]["headroom"]["free"], "5");

    let old_receipt = fixture.status("reserve-1");
    assert_eq!(old_receipt.exit.as_u8(), 0, "{old_receipt:?}");
    let old = old_receipt.data.as_ref().unwrap();
    assert_eq!(old["receipt"], original.data.as_ref().unwrap()["receipt"]);
    assert_eq!(old["effect_state"], data["effect_state"]);
    assert_eq!(old["head"], data["head"]);
    let retry = fixture.submit(&fixture.request);
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    assert_eq!(retry.data.as_ref().unwrap()["head"], data["head"]);
    assert_eq!(
        retry.data.as_ref().unwrap()["effect_state"],
        data["effect_state"]
    );
    assert_eq!(retry.data.as_ref().unwrap()["appended_frames"], "0");
}

#[test]
fn zero_deadline_aborts_absence_but_preserves_original_retry_and_conflict() {
    let fixture = Fixture::new();
    let cell = fixture.root.join("cell");
    let controls: Vec<_> = ["HEAD", "FENCE", "CONTEXT"]
        .map(|name| (cell.join(name), fs::read(cell.join(name)).unwrap()))
        .into();
    let aborted = fixture.submit_with_timeout(&fixture.request, "0");
    assert_eq!(aborted.exit.as_u8(), 5, "{aborted:?}");
    assert_eq!(aborted.refusal.as_ref().unwrap().code, "FQUARRY-REF-532");
    assert!(aborted.effect.is_none());
    for (path, bytes) in &controls {
        assert_eq!(fs::read(path).unwrap(), *bytes);
    }
    let absent = fixture.status("reserve-1");
    assert_eq!(absent.data.as_ref().unwrap()["status"], "AbsentAtHead");
    assert_eq!(absent.data.as_ref().unwrap()["at"], "100");
    balance(&absent, "100", "0", "100");

    let admitted = fixture.submit(&fixture.request);
    assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");
    let retry = fixture.submit_with_timeout(&fixture.request, "0");
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    let data = retry.data.as_ref().unwrap();
    assert_eq!(data["append_kind"], "ExactRetry");
    assert_eq!(data["appended_frames"], "0");
    assert_eq!(data["new_effect"], false);
    assert_eq!(data["at"], "100");
    assert_eq!(data["head"], admitted.data.as_ref().unwrap()["head"]);
    assert_eq!(data["receipt"], admitted.data.as_ref().unwrap()["receipt"]);
    balance(&retry, "100", "60", "40");

    let mut changed = fixture.request.clone();
    changed["operation"]["Reserve"]["amounts"]["stock"] = json!("61");
    let conflict = fixture.submit_with_timeout(&changed, "0");
    assert_eq!(conflict.exit.as_u8(), 6, "{conflict:?}");
    assert_eq!(conflict.refusal.as_ref().unwrap().code, "FQUARRY-REF-306");
    assert_eq!(
        fixture.status("reserve-1").data.as_ref().unwrap()["head"],
        admitted.data.as_ref().unwrap()["head"]
    );
}

#[test]
fn withheld_acknowledgement_honors_zero_deadline_and_retry_identity() {
    let fixture = Fixture::new();
    let submit = |request: &Value| {
        let path = fixture.input(request);
        invoke(&[
            "intake",
            "--cell",
            fixture.root.to_str().unwrap(),
            "--input",
            path.to_str().unwrap(),
            "--timeout-ms",
            "0",
            "--withhold-ack",
            "--json",
        ])
    };
    let aborted = submit(&fixture.request);
    assert_eq!(aborted.exit.as_u8(), 5, "{aborted:?}");
    assert_eq!(aborted.refusal.as_ref().unwrap().code, "FQUARRY-REF-532");
    assert!(aborted.effect.is_none());
    let absent = fixture.status("reserve-1");
    assert_eq!(absent.data.as_ref().unwrap()["status"], "AbsentAtHead");
    assert!(absent.data.as_ref().unwrap()["head"].is_null());
    balance(&absent, "100", "0", "100");

    let original = fixture.submit(&fixture.request);
    assert_eq!(original.exit.as_u8(), 0, "{original:?}");
    let lost = submit(&fixture.request);
    assert_eq!(lost.exit.as_u8(), 9, "{lost:?}");
    assert_eq!(lost.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
    let resolved = fixture.status("reserve-1");
    assert_eq!(
        resolved.data.as_ref().unwrap()["head"],
        original.data.as_ref().unwrap()["head"]
    );
    assert_eq!(
        resolved.data.as_ref().unwrap()["receipt"],
        original.data.as_ref().unwrap()["receipt"]
    );
    balance(&resolved, "100", "60", "40");

    let mut changed = fixture.request.clone();
    changed["operation"]["Reserve"]["amounts"]["stock"] = json!("61");
    let conflict = submit(&changed);
    assert_eq!(conflict.exit.as_u8(), 6, "{conflict:?}");
    assert_eq!(conflict.refusal.as_ref().unwrap().code, "FQUARRY-REF-306");
    assert_eq!(
        fixture.status("reserve-1").data.as_ref().unwrap()["head"],
        original.data.as_ref().unwrap()["head"]
    );
}

#[test]
fn changed_payload_conflicts_and_new_occurrence_cannot_repeat_the_business_effect() {
    let fixture = Fixture::new();
    let first = fixture.submit(&fixture.request);
    assert_eq!(first.exit.as_u8(), 0);
    let mut changed = fixture.request.clone();
    changed["operation"]["Reserve"]["amounts"]["stock"] = json!("61");
    let conflict = fixture.submit(&changed);
    assert_eq!(conflict.exit.as_u8(), 6);
    assert_eq!(conflict.refusal.as_ref().unwrap().code, "FQUARRY-REF-306");
    let recovery = &conflict.next_actions[0].argv;
    let recovered = invoke(
        &recovery
            .iter()
            .skip(1)
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        recovered.data.as_ref().unwrap()["head"],
        first.data.as_ref().unwrap()["head"]
    );

    let mut alias = fixture.request.clone();
    alias["identity"]["occurrence"] = json!("reserve-alias");
    let output = fixture.submit(&alias);
    assert_eq!(output.exit.as_u8(), 0, "{output:?}");
    assert_eq!(output.data.as_ref().unwrap()["append_kind"], "Alias");
    assert_eq!(output.data.as_ref().unwrap()["new_effect"], false);
    balance(&output, "100", "60", "40");
}

#[test]
fn durable_resource_denial_is_queryable_and_does_not_consume_stock() {
    let fixture = Fixture::new();
    let mut request = fixture.request.clone();
    request["operation"]["Reserve"]["amounts"]["stock"] = json!("101");
    let refusal = fixture.submit(&request);
    assert_eq!(refusal.exit.as_u8(), 6, "{refusal:?}");
    assert_eq!(refusal.refusal.as_ref().unwrap().code, "FQUARRY-REF-304");
    assert_eq!(
        refusal.data.as_ref().unwrap()["receipt"]["disposition"],
        "Refused"
    );
    balance(&refusal, "100", "0", "100");
    let status = fixture.status("reserve-1");
    assert_eq!(status.exit.as_u8(), 0);
    assert_eq!(
        status.data.as_ref().unwrap()["receipt"],
        refusal.data.as_ref().unwrap()["receipt"]
    );
    let retry = fixture.submit(&request);
    assert_eq!(retry.exit.as_u8(), 6);
    assert_eq!(
        retry.data.as_ref().unwrap()["head"],
        refusal.data.as_ref().unwrap()["head"]
    );
    let recovered = fixture.recover("reserve-1");
    assert_eq!(recovered.exit.as_u8(), 0, "{recovered:?}");
    assert_eq!(recovered.status, Status::Ok);
    assert!(recovered.effect.is_none());
    assert_eq!(
        recovered.data.as_ref().unwrap()["receipt"],
        refusal.data.as_ref().unwrap()["receipt"]
    );
    assert_eq!(recovered.data.as_ref().unwrap()["new_effect"], false);
}

#[test]
fn explicit_recovery_is_idempotent_for_absent_and_recorded_occurrences() {
    let fixture = Fixture::new();
    let absent = fixture.recover("reserve-1");
    assert_eq!(absent.exit.as_u8(), 0, "{absent:?}");
    assert_eq!(absent.status, Status::Ok);
    assert!(absent.effect.is_none());
    assert_eq!(absent.data.as_ref().unwrap()["status"], "AbsentAtHead");
    assert_eq!(
        absent.data.as_ref().unwrap()["recovery"]["selection"],
        "NoPending"
    );
    assert_eq!(absent.data.as_ref().unwrap()["appended_frames"], "0");
    let admitted = fixture.submit(&fixture.request);
    assert_eq!(admitted.exit.as_u8(), 0);
    for _ in 0..2 {
        let recovered = fixture.recover("reserve-1");
        assert_eq!(recovered.exit.as_u8(), 0, "{recovered:?}");
        assert_eq!(recovered.status, Status::Ok);
        assert!(recovered.effect.is_none());
        assert_eq!(
            recovered.data.as_ref().unwrap()["receipt"],
            admitted.data.as_ref().unwrap()["receipt"]
        );
        assert_eq!(
            recovered.data.as_ref().unwrap()["head"],
            admitted.data.as_ref().unwrap()["head"]
        );
        assert_eq!(recovered.data.as_ref().unwrap()["append_kind"], "Recovery");
        assert_eq!(recovered.data.as_ref().unwrap()["appended_frames"], "0");
        assert_eq!(recovered.data.as_ref().unwrap()["new_effect"], false);
        balance(&recovered, "100", "60", "40");
    }
}

#[test]
fn interrupted_publication_emits_executable_recovery_for_the_exact_original_identity() {
    for select_old in [true, false] {
        let mut fixture = Fixture::new();
        let occurrence = "--original-occurrence";
        fixture.request["identity"]["occurrence"] = json!(occurrence);
        let cell = fixture.root.join("cell");
        let old_bytes = fs::read(cell.join("HEAD")).unwrap();
        let old: Value = serde_json::from_slice(&old_bytes).unwrap();
        let admitted = fixture.submit(&fixture.request);
        assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");
        let selector = format!("--occurrence={occurrence}");
        assert!(admitted.next_actions[0].argv.contains(&selector));
        let candidate: Value =
            serde_json::from_slice(&fs::read(cell.join("HEAD")).unwrap()).unwrap();
        let fence_bytes = fs::read(cell.join("FENCE")).unwrap();
        let fence: Value = serde_json::from_slice(&fence_bytes).unwrap();
        // Reproduce the durable states on either side of head replacement. The
        // ledger's fault-injection tests exercise the actual interrupted writes.
        let marker = json!({
            "schema":"fquarry.cell-recovery.v1", "old":old["tip"], "candidate":candidate["tip"],
            "occurrence":occurrence, "epoch":fence["epoch"],
        });
        fs::write(
            cell.join("RECOVERY"),
            to_jcs_bytes(&marker, DecodeBudget::standard()).unwrap(),
        )
        .unwrap();
        if select_old {
            fs::write(cell.join("HEAD"), old_bytes).unwrap();
        }
        let controls: Vec<_> = ["HEAD", "FENCE", "CONTEXT", "RECOVERY"]
            .map(|name| (cell.join(name), fs::read(cell.join(name)).unwrap()))
            .into();
        let expired = invoke(&[
            "intake",
            "--cell",
            fixture.root.to_str().unwrap(),
            "--recover",
            &selector,
            "--timeout-ms",
            "0",
            "--json",
        ]);
        assert_eq!(expired.exit.as_u8(), 9, "{expired:?}");
        assert_eq!(expired.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
        assert!(expired.effect.is_none());
        assert!(
            !expired.next_actions[0]
                .argv
                .contains(&"--timeout-ms".into())
        );
        for (path, bytes) in controls {
            assert_eq!(fs::read(path).unwrap(), bytes);
        }

        let unknown = invoke(&[
            "action",
            "status",
            "--cell",
            fixture.root.to_str().unwrap(),
            &selector,
            "--json",
        ]);
        assert_eq!(unknown.exit.as_u8(), 9, "{unknown:?}");
        assert_eq!(unknown.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
        let action = &unknown.next_actions[0].argv;
        assert!(action.contains(&"--recover".to_owned()));
        assert!(action.contains(&selector));
        let resolved = invoke(
            &action
                .iter()
                .skip(1)
                .map(String::as_str)
                .collect::<Vec<_>>(),
        );
        assert_eq!(resolved.exit.as_u8(), 0, "{resolved:?}");
        assert_eq!(resolved.status, Status::Ok);
        assert!(resolved.effect.is_none());
        let data = resolved.data.as_ref().unwrap();
        assert_eq!(
            data["recovery"]["selection"],
            if select_old {
                "OldHead"
            } else {
                "CandidateHead"
            }
        );
        assert_eq!(data["appended_frames"], "0");
        assert_eq!(data["new_effect"], false);
        assert_eq!(fs::read(cell.join("FENCE")).unwrap(), fence_bytes);
        let retry = fixture.submit(&fixture.request);
        assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
        balance(&retry, "100", "60", "40");
        assert_eq!(
            retry.data.as_ref().unwrap()["appended_frames"],
            if select_old { "1" } else { "0" }
        );
    }
}

#[test]
fn invalid_or_foreign_requests_leave_the_original_head_untouched() {
    let fixture = Fixture::new();
    for (field, value, expected_exit) in [
        ("world", json!({"Reality":"public-cut"}), 7),
        ("synthetic", json!(false), 7),
        ("at", json!("101"), 6),
        ("scenario_digest", json!("0".repeat(64)), 6),
        ("authority", json!({"admitted":true}), 8),
    ] {
        let mut request = fixture.request.clone();
        request[field] = value;
        let output = fixture.submit(&request);
        assert_eq!(output.exit.as_u8(), expected_exit, "{field}: {output:?}");
        let status = fixture.status("reserve-1");
        assert_eq!(status.data.as_ref().unwrap()["status"], "AbsentAtHead");
        assert!(status.data.as_ref().unwrap()["head"].is_null());
    }
}

#[test]
fn custom_scenario_request_uses_actual_axes_quanta_time_and_capacity() {
    let docs = invoke(&["robot-docs", "schemas", "--json"]);
    let mut scenario = docs.data.unwrap()["synthetic_intake"]["scenario_example"].clone();
    scenario["world"] = json!({"Sim":["custom-run","custom-world"]});
    scenario["evaluated_at"] = json!("200");
    scenario["resources"] = json!([
        {"id":"stock","unit":"dry-short-ton","quantum":"one-dry-short-ton",
            "opening":"5","authority_ceiling":"2"},
        {"id":"slots","unit":"minute","quantum":"half-loading-minute",
            "opening":"8","authority_ceiling":"3"},
        {"id":"sand","unit":"dry-short-ton","quantum":"one-dry-short-ton",
            "opening":"4","authority_ceiling":"2"},
        {"id":"headroom","unit":"cubic-metre","quantum":"one-cubic-metre",
            "opening":"3","authority_ceiling":"12"},
        {"id":"water","unit":"litre","quantum":"one-litre",
            "opening":"0","authority_ceiling":"0"}
    ]);
    let fixture = Fixture::from_scenario(&scenario);
    assert_eq!(fixture.request["world"], scenario["world"]);
    assert_eq!(fixture.request["at"], "200");
    assert_eq!(
        fixture.request["operation"]["Reserve"]["amounts"],
        json!({"stock":"2","slots":"1","sand":"1","headroom":"3","water":"0"})
    );
    let absent = fixture.status("reserve-1");
    assert_eq!(absent.exit.as_u8(), 0, "{absent:?}");
    assert!(absent.data.as_ref().unwrap()["head"].is_null());

    let result = fixture.submit(&fixture.request);
    assert_eq!(result.exit.as_u8(), 0, "{result:?}");
    assert_eq!(result.status, Status::CommittedSim);
    let data = result.data.as_ref().unwrap();
    assert_eq!(data["at"], "200");
    assert_eq!(data["world"], scenario["world"]);
    // Hand-derived balances: each free quantity is opening minus the proposal.
    for (axis, opening, reserved, free) in [
        ("stock", "5", "2", "3"),
        ("slots", "8", "1", "7"),
        ("sand", "4", "1", "3"),
        ("headroom", "3", "3", "0"),
        ("water", "0", "0", "0"),
    ] {
        assert_eq!(data["balances"][axis]["physical"], opening);
        assert_eq!(data["balances"][axis]["reserved"], reserved);
        assert_eq!(data["balances"][axis]["free"], free);
    }
    assert_eq!(data["balances"]["slots"]["quantum"], "half-loading-minute");
    let retry = fixture.submit(&fixture.request);
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    assert_eq!(retry.data.as_ref().unwrap()["head"], data["head"]);
    assert_eq!(retry.data.as_ref().unwrap()["appended_frames"], "0");
}

#[test]
fn initialization_reports_when_no_admissible_example_exists_without_an_effect() {
    let docs = invoke(&["robot-docs", "schemas", "--json"]);
    let example = docs.data.unwrap()["synthetic_intake"]["scenario_example"].clone();
    let directory = tempdir().unwrap();
    for case in [
        "empty",
        "no-authority",
        "held",
        "revoked",
        "unknown-coverage",
    ] {
        let mut scenario = example.clone();
        match case {
            "empty" | "no-authority" => {
                let field = if case == "empty" {
                    "opening"
                } else {
                    "authority_ceiling"
                };
                for resource in scenario["resources"].as_array_mut().unwrap() {
                    resource[field] = json!("0");
                }
            }
            "held" => scenario["permit_enforcement"] = json!("ActiveHold"),
            "revoked" => scenario["mandate_revoked"] = json!(true),
            "unknown-coverage" => scenario["permit_coverage"] = json!("Unknown"),
            _ => unreachable!(),
        }
        let input = directory.path().join(format!("{case}.json"));
        fs::write(&input, serde_json::to_vec(&scenario).unwrap()).unwrap();
        let root = directory.path().join(case);
        let setup = invoke(&[
            "intake",
            "--cell",
            root.to_str().unwrap(),
            "--initialize",
            input.to_str().unwrap(),
            "--json",
        ]);
        assert_eq!(setup.exit.as_u8(), 0, "{case}: {setup:?}");
        assert_eq!(setup.status, Status::Prepared);
        assert!(setup.effect.is_none());
        let data = setup.data.as_ref().unwrap();
        assert!(data["next_request"].is_null(), "{case}: {data:?}");
        assert!(
            data["next_request_unavailable_reason"]
                .as_str()
                .is_some_and(|why| !why.is_empty())
        );
        assert!(data["scenario"].get("next_request").is_none());
        let head: Value =
            serde_json::from_slice(&fs::read(root.join("cell/HEAD")).unwrap()).unwrap();
        assert!(
            head["tip"].is_null(),
            "setup must not consume an occurrence or resource"
        );
    }
}

#[test]
fn initialization_never_replaces_a_cell_and_status_does_not_create_one() {
    let fixture = Fixture::new();
    let scenario = fixture.directory.path().join("scenario.json");
    let denied = invoke(&[
        "intake",
        "--cell",
        fixture.root.to_str().unwrap(),
        "--initialize",
        scenario.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(denied.exit.as_u8(), 6);
    let missing = fixture.directory.path().join("missing");
    let output = invoke(&[
        "action",
        "status",
        "--cell",
        missing.to_str().unwrap(),
        "--occurrence",
        "reserve-1",
        "--json",
    ]);
    assert_eq!(output.exit.as_u8(), 5);
    assert!(!missing.exists());
    let recovery = invoke(&[
        "intake",
        "--cell",
        missing.to_str().unwrap(),
        "--recover",
        "--occurrence",
        "reserve-1",
        "--json",
    ]);
    assert_eq!(recovery.exit.as_u8(), 5);
    assert!(!missing.exists());
    assert_eq!(fixture.submit(&fixture.request).exit.as_u8(), 0);
}

#[test]
fn broken_response_pipe_preserves_durable_outcome_and_original_recovery() {
    let fixture = Fixture::new();
    let input = fixture.input(&fixture.request);
    let mut child = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args([
            "intake",
            "--cell",
            fixture.root.to_str().unwrap(),
            "--input",
            input.to_str().unwrap(),
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    // With no reader, delivery fails after the actual durable publication.
    drop(child.stdout.take());
    assert_eq!(child.wait().unwrap().code(), Some(9));
    let status = fixture.status("reserve-1");
    assert_eq!(status.exit.as_u8(), 0);
    balance(&status, "100", "60", "40");
    let retry = fixture.submit(&fixture.request);
    assert_eq!(retry.exit.as_u8(), 0);
    assert_eq!(
        retry.data.as_ref().unwrap()["head"],
        status.data.as_ref().unwrap()["head"]
    );
    assert_eq!(retry.data.as_ref().unwrap()["appended_frames"], "0");
    let mut recovery = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args([
            "intake",
            "--cell",
            fixture.root.to_str().unwrap(),
            "--recover",
            "--occurrence",
            "reserve-1",
            "--json",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    drop(recovery.stdout.take());
    assert_eq!(recovery.wait().unwrap().code(), Some(9));
    let resolved = fixture.recover("reserve-1");
    assert_eq!(resolved.exit.as_u8(), 0);
    assert_eq!(
        resolved.data.as_ref().unwrap()["head"],
        status.data.as_ref().unwrap()["head"]
    );
}

#[test]
fn encoding_failure_after_admission_retains_unknown_acknowledgement_and_original_query() {
    let fixture = Fixture::new();
    let admitted = fixture.submit(&fixture.request);
    assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");
    let mut oversized = admitted.clone();
    oversized.data.as_mut().unwrap()["oversized_response"] = json!("x".repeat(2 * 1024 * 1024));
    assert!(fquarry_cli::encode(&oversized).is_err());
    let fallback = fquarry_cli::encoding_failure_for(&oversized);
    assert_eq!(fallback.exit.as_u8(), 9);
    assert_eq!(fallback.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
    assert!(fquarry_cli::encode(&fallback).is_ok());
    assert_eq!(fallback.next_actions, admitted.next_actions);
    assert_eq!(fquarry_cli::response_failure_exit(&fallback).as_u8(), 9);
    let action = &fallback.next_actions[0].argv;
    let resolved = invoke(
        &action
            .iter()
            .skip(1)
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    assert_eq!(resolved.exit.as_u8(), 0, "{resolved:?}");
    assert_eq!(
        resolved.data.as_ref().unwrap()["head"],
        admitted.data.as_ref().unwrap()["head"]
    );
    assert_eq!(
        resolved.data.as_ref().unwrap()["receipt"],
        admitted.data.as_ref().unwrap()["receipt"]
    );
}

#[test]
fn intake_usage_and_help_follow_the_registry() {
    for args in [
        vec!["intake", "--cell", "/synthetic"],
        vec!["intake", "--cell", "relative", "--input", "missing.json"],
        vec!["action", "status", "--occurrence", "request"],
        vec!["intake", "--cell", "/synthetic", "--recover"],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--input",
            "missing.json",
            "--timeout-ms",
            "30001",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--input",
            "missing.json",
            "--timeout-ms",
            "later",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--input",
            "missing.json",
            "--timeout-ms",
            "18446744073709551616",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--input",
            "missing.json",
            "--timeout-ms=-1",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--initialize",
            "missing.json",
            "--timeout-ms",
            "0",
        ],
        vec![
            "action",
            "status",
            "--cell",
            "/synthetic",
            "--occurrence",
            "request",
            "--timeout-ms",
            "1",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--recover",
            "--input",
            "request.json",
            "--occurrence",
            "request",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--recover",
            "--initialize",
            "scenario.json",
            "--occurrence",
            "request",
        ],
        vec![
            "intake",
            "--cell",
            "/synthetic",
            "--initialize",
            "scenario.json",
            "--input",
            "request.json",
        ],
    ] {
        assert_eq!(invoke(&args).exit.as_u8(), 2, "{args:?}");
    }
    assert_eq!(invoke(&["intake", "--help"]).exit.as_u8(), 0);
    assert_eq!(invoke(&["action", "status", "--help"]).exit.as_u8(), 0);
    assert!(!Path::new("relative").exists());
}

#[test]
fn fresh_occurrence_while_recovery_pending_targets_original_occurrence_in_next_actions() {
    let fixture = Fixture::new();
    let cell = fixture.root.join("cell");
    let old_bytes = fs::read(cell.join("HEAD")).unwrap();
    let admitted = fixture.submit(&fixture.request);
    assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");

    let old: Value = serde_json::from_slice(&old_bytes).unwrap();
    let candidate: Value = serde_json::from_slice(&fs::read(cell.join("HEAD")).unwrap()).unwrap();
    let fence: Value = serde_json::from_slice(&fs::read(cell.join("FENCE")).unwrap()).unwrap();
    let marker = json!({
        "schema": "fquarry.cell-recovery.v1",
        "old": old["tip"],
        "candidate": candidate["tip"],
        "occurrence": "reserve-1",
        "epoch": fence["epoch"],
    });
    fs::write(
        cell.join("RECOVERY"),
        to_jcs_bytes(&marker, DecodeBudget::standard()).unwrap(),
    )
    .unwrap();

    let mut fresh = fixture.request.clone();
    fresh["identity"]["occurrence"] = json!("fresh-occ-99");
    let fresh_path = fixture.input(&fresh);

    // 1. Supervised intake path: REF-310 next_actions MUST point to original `reserve-1`!
    let dummy_worker = std::env::current_exe().unwrap();
    let sup = invoke(&[
        "intake",
        "--cell",
        fixture.root.to_str().unwrap(),
        "--input",
        fresh_path.to_str().unwrap(),
        "--worker-bin",
        dummy_worker.to_str().unwrap(),
        "--worker-mode",
        "ok",
        "--json",
    ]);
    assert_eq!(sup.exit.as_u8(), 9, "{sup:?}");
    assert_eq!(sup.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
    assert_eq!(sup.next_actions.len(), 1);
    let sup_argv = &sup.next_actions[0].argv;
    assert_eq!(&sup_argv[1..3], &["action", "status"]);
    assert!(
        sup_argv.iter().any(|a| a == "--occurrence=reserve-1"),
        "supervised REF-310 next_action must carry original pending occurrence ID, got {sup_argv:?}"
    );
    assert!(
        !sup_argv.iter().any(|a| a.contains("fresh-occ-99")),
        "supervised REF-310 next_action must not reference incoming fresh occurrence, got {sup_argv:?}"
    );

    // 2. Non-supervised intake path: REF-310 next_actions MUST also point to original `reserve-1`!
    let direct = fixture.submit(&fresh);
    assert_eq!(direct.exit.as_u8(), 9, "{direct:?}");
    assert_eq!(direct.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
    assert_eq!(direct.next_actions.len(), 1);
    let direct_argv = &direct.next_actions[0].argv;
    assert!(
        direct_argv.iter().any(|a| a == "--occurrence=reserve-1"),
        "non-supervised REF-310 next_action must carry original pending occurrence ID, got {direct_argv:?}"
    );
    assert!(
        !direct_argv.iter().any(|a| a.contains("fresh-occ-99")),
        "non-supervised REF-310 next_action must not reference incoming fresh occurrence, got {direct_argv:?}"
    );
}
