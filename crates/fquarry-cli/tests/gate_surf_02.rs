#![forbid(unsafe_code)]
//! `BD-024.01` — `GATE-SURF-02` M0 CLI envelope conformance, exact-number codec,
//! strict JSON negatives, signed-byte parity across Rust / JavaScript / verifier,
//! exit-9 recovery, and property tests (plan §12.4, §12.6, §34.4, §45.3).
//!
//! Lesson L14: None of the six no-claim flag names appear as string literals in
//! this file; every mutation reads `NoClaimFlags::flag_names()`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_cli::catalog;
use fquarry_cli::envelope::{
    ENVELOPE_OUTPUT_BUDGET, PARITY_BODY_SCHEMA_V1, PARITY_SIGN_PURPOSE, ParityValuesBody,
    decode_rendered_line, encode_canonical,
};
use fquarry_cli::registry::Registry;
use fquarry_cli::remedy::{Exit9RecoveryPin, RemedyScopeContext, validate_next_action};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
    SiteCalendarId, UnitId, WitnessRef, WorldRef as CoreWorldRef,
};
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCutFields, HalfOpenInterval, JournalPosition,
    TemporalStamp,
};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase};
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::admit_reservation;
use fquarry_wire::canonical::{
    DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{Envelope, NextAction, ScopeKind, Status, decode_envelope_strict};
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{FQUARRY_REF_491, FQUARRY_REF_491_EXIT, WireDigest, WorldRef};
use proptest::prelude::*;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExitClassRoster {
    schema: String,
    milestone: String,
    gate: String,
    classes: Vec<ExitClassEntry>,
    /// The gate's case `intake-exits` runs these.
    #[serde(rename = "intake")]
    _intake: IgnoredAny,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExitClassEntry {
    exit: u8,
    route: String,
    fixture_id: String,
    expected_code: Option<String>,
    description: String,
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn load_frozen_roster() -> ExitClassRoster {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gate_surf_02_roster.json");
    let raw = fs::read_to_string(&path).expect("read gate_surf_02_roster.json");
    let roster: ExitClassRoster =
        serde_json::from_str(&raw).expect("parse gate_surf_02_roster.json");
    assert_eq!(roster.schema, "fquarry.gate-surf-02.roster.v1");
    assert_eq!(roster.milestone, "M0");
    assert_eq!(roster.gate, "GATE-SURF-02");
    assert_eq!(roster.classes.len(), 9);
    roster
}

fn verify_roster_membership<'a>(
    roster: &'a ExitClassRoster,
    exit: u8,
    route: &str,
    fixture_id: &str,
) -> Result<&'a ExitClassEntry, String> {
    roster
        .classes
        .iter()
        .find(|entry| entry.exit == exit && entry.route == route && entry.fixture_id == fixture_id)
        .ok_or_else(|| {
            format!(
                "out-of-roster example rejected: exit={exit}, route=`{route}`, fixture_id=`{fixture_id}`"
            )
        })
}

fn invoke_cli(args: &[&str]) -> (i32, Vec<u8>, Envelope<Value>) {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(args)
        .output()
        .expect("spawn shipped fquarry binary");
    assert!(
        output.stderr.is_empty(),
        "unexpected stderr on {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status_code = output.status.code().expect("process exit code");
    assert_ne!(status_code, 1, "exit code 1 is forbidden (§12.4)");
    let (envelope, canonical) =
        decode_rendered_line(&output.stdout).expect("strict FMT-ENV-1 decode");
    assert_eq!(status_code, i32::from(envelope.exit.as_u8()));
    assert_eq!(envelope.flags, NoClaimFlags::FALSE);
    (status_code, canonical, envelope)
}

/// The text of an input that the gate's battery registers, by its name in `cases.toml`.
fn registered_input(name: &str) -> String {
    let path =
        repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml");
    let cases: toml::Value = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    cases["inputs"][name].as_str().unwrap().to_owned()
}

fn invoke_with_json_file(route: &[&str], payload: &Value) -> (i32, Vec<u8>, Envelope<Value>) {
    invoke_with_input(route, &serde_json::to_vec(payload).unwrap())
}

fn invoke_with_input(route: &[&str], input: &[u8]) -> (i32, Vec<u8>, Envelope<Value>) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("input.json");
    fs::write(&path, input).unwrap();
    let mut args = route.to_vec();
    args.extend(["--input", path.to_str().unwrap(), "--json"]);
    invoke_cli(&args)
}

struct SimIntakeFixture {
    dir: TempDir,
    cell: PathBuf,
    request: Value,
}

impl SimIntakeFixture {
    fn new() -> Self {
        let (_, _, docs) = invoke_cli(&["robot-docs", "schemas", "--json"]);
        let scenario = &docs.data.unwrap()["synthetic_intake"]["scenario_example"];
        let dir = tempdir().unwrap();
        let cell = dir.path().join("company");
        let scenario_path = dir.path().join("scenario.json");
        fs::write(&scenario_path, serde_json::to_vec(scenario).unwrap()).unwrap();
        let (code, _, setup) = invoke_cli(&[
            "intake",
            "--cell",
            cell.to_str().unwrap(),
            "--initialize",
            scenario_path.to_str().unwrap(),
            "--json",
        ]);
        assert_eq!(code, 0);
        assert_eq!(setup.status, Status::Prepared);
        let request = setup.data.unwrap()["next_request"].clone();
        Self { dir, cell, request }
    }

    fn write_req(&self, name: &str, req: &Value) -> PathBuf {
        let p = self.dir.path().join(name);
        fs::write(&p, serde_json::to_vec(req).unwrap()).unwrap();
        p
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn js_runtime_bin() -> String {
    if let Ok(explicit) = std::env::var("FQUARRY_NODE_BIN") {
        return explicit;
    }
    for candidate in ["node", "bun"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return candidate.to_owned();
        }
    }
    panic!("GATE-SURF-02 requires `node` (or `FQUARRY_NODE_BIN`) for tests/conformance/js/");
}

fn build_tampered_ledger_input(dir: &Path) -> Value {
    let store = dir.join("tampered-cell");
    let context = JournalContext::new(
        "synthetic-company",
        SimRunId::new("synthetic-run").unwrap(),
        SimWorldId::new("synthetic-world").unwrap(),
        EvidenceCutId::new("synthetic-cut").unwrap(),
    )
    .unwrap();
    let config = ReservationConfig::new(
        context.clone(),
        ReservationScope {
            asset: fquarry_core::ids::EntityId::new("synthetic-site").unwrap(),
            support: fquarry_core::ids::SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![
            ResourceSpec::new(
                "stock",
                UnitId::new("dry-short-ton").unwrap(),
                "one-dry-short-ton",
                100,
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let cell = Cell::open(&store, context, JournalLimits::default()).unwrap();
    let request = config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new("tamper-occ").unwrap(),
                effect: DomainEffectKey::new("shipment").unwrap(),
                transition: EffectTransitionKey::new("reserve").unwrap(),
                phase: EffectPhase::Reserved,
                predecessor: None,
            },
            PosixNanos(100),
            ReservationOperation::Reserve {
                amounts: BTreeMap::from([("stock".to_owned(), ExactU128(25))]),
            },
            DecodeBudget::standard(),
        )
        .unwrap();
    let committed = cell
        .claim_writer()
        .unwrap()
        .commit(None, &request, |history, req| {
            admit_reservation(
                &config,
                history,
                req,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
        .unwrap();

    // Tamper the stored journal object so `ledger verify` catches FQUARRY-REF-232 (exit 8).
    fs::write(
        store.join("objects").join(committed.tip.digest().as_str()),
        b"corrupt",
    )
    .unwrap();

    json!({
        "schema": "fquarry.ledger-query.v1",
        "synthetic": true,
        "store": store,
        "cell": "synthetic-company",
        "run": "synthetic-run",
        "world": "synthetic-world",
        "cut": "synthetic-cut",
        "expected_tip": {
            "digest": committed.tip.digest(),
            "sequence": ExactU128(u128::from(committed.tip.sequence())),
        },
        "reservation": null,
    })
}

fn incomplete_time_cut_input() -> Value {
    let head = WireDigest::parse_hex(&"1".repeat(64)).unwrap();
    let pos = JournalPosition {
        sequence: ExactU128(0),
        frame: head.clone(),
    };
    serde_json::to_value(fquarry_cli::basis::TimeInput {
        schema: "fquarry.time-query.v1".into(),
        synthetic: true,
        cut: EvidenceCutFields {
            world: CoreWorldRef::Sim(
                SimRunId::new("surf02-run").unwrap(),
                SimWorldId::new("surf02-world").unwrap(),
            ),
            valid_at: PosixNanos(15),
            known_at: AvailabilityBound::Witnessed {
                at: PosixNanos(16),
                witness: WitnessRef::new("synthetic-time").unwrap(),
            },
            recorded_head: head,
            calendar: SiteCalendarId::new("surf02-cal").unwrap(),
            source_cut: WireDigest::parse_hex(&"2".repeat(64)).unwrap(),
            completeness: CutCompleteness::Unknown,
        },
        stamp: Some(TemporalStamp {
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
            observed_at: PosixNanos(11),
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(12),
                witness: WitnessRef::new("synthetic-avail").unwrap(),
            },
            recorded_at: pos.clone(),
        }),
        membership: vec![pos],
    })
    .unwrap()
}

// ---------------------------------------------------------------------------
// 1. 9/9 Exit Classes Through Shipped CLI Against Frozen Roster + Negative Control
// ---------------------------------------------------------------------------

#[test]
fn gate_surf_02_nine_of_nine_exit_classes_against_frozen_roster() {
    let roster = load_frozen_roster();
    let refusals = catalog::refusals().expect("App. I.3 refusal table");
    let mut observed_exits = BTreeSet::new();

    // Negative control (BD-024.01): an unregistered route/input MUST fail roster check.
    assert!(verify_roster_membership(&roster, 0, "unregistered verb", "invented_id").is_err());
    assert!(verify_roster_membership(&roster, 3, "unit explain", "post_hoc_fixture").is_err());

    let sim = SimIntakeFixture::new();
    let tamper_dir = tempdir().unwrap();

    for entry in &roster.classes {
        let checked =
            verify_roster_membership(&roster, entry.exit, &entry.route, &entry.fixture_id)
                .expect("frozen roster membership");
        assert_eq!(checked.description, entry.description);

        let (exit_code, _canonical, env) = match entry.fixture_id.as_str() {
            "sim_intake_commit_ok" => {
                let req = sim.write_req("ok.json", &sim.request);
                invoke_cli(&[
                    "intake",
                    "--cell",
                    sim.cell.to_str().unwrap(),
                    "--input",
                    req.to_str().unwrap(),
                    "--json",
                ])
            }
            "unknown_verb_usage" => {
                let out = invoke_cli(&["no-such-noun", "no-such-verb", "--json"]);
                assert_eq!(
                    out.2.next_actions[0].argv,
                    vec!["fquarry", "robot-docs", "tour"]
                );
                out
            }
            "unit_wrong_support_basis" => {
                let mut bad = catalog::unit_example();
                bad["moisture"]["bridge"]["card"]["support"] = json!("wrong-support-scale");
                invoke_with_json_file(&["unit", "explain"], &bad)
            }
            "time_cut_incomplete_source" => {
                invoke_with_json_file(&["time", "cut"], &incomplete_time_cut_input())
            }
            "local_input_missing_io" => {
                let missing = tamper_dir.path().join("definitely-missing.json");
                invoke_cli(&[
                    "unit",
                    "explain",
                    "--input",
                    missing.to_str().unwrap(),
                    "--json",
                ])
            }
            "sim_intake_conflicting_payload" => {
                let mut changed = sim.request.clone();
                changed["operation"]["Reserve"]["amounts"]["stock"] = json!("61");
                let req = sim.write_req("conflict.json", &changed);
                let out = invoke_cli(&[
                    "intake",
                    "--cell",
                    sim.cell.to_str().unwrap(),
                    "--input",
                    req.to_str().unwrap(),
                    "--json",
                ]);
                assert!(
                    out.2.next_actions[0].argv[1..3] == ["action", "status"],
                    "exit-6 stale/conflict example must offer action status: {:?}",
                    out.2.next_actions
                );
                out
            }
            "non_sim_world_on_local_route" => {
                let mut reality = catalog::unit_example();
                reality["world"] = json!({"Reality": "public-cut"});
                reality["synthetic"] = json!(false);
                invoke_with_json_file(&["unit", "explain"], &reality)
            }
            "tampered_journal_frame_readback" => {
                let input = build_tampered_ledger_input(tamper_dir.path());
                invoke_with_json_file(&["ledger", "verify"], &input)
            }
            "sim_intake_withheld_ack" => {
                let fresh = SimIntakeFixture::new();
                let mut req2 = fresh.request.clone();
                req2["identity"]["occurrence"] = json!("occ-exit9-example");
                let req_path = fresh.write_req("withheld.json", &req2);
                let out = invoke_cli(&[
                    "intake",
                    "--cell",
                    fresh.cell.to_str().unwrap(),
                    "--input",
                    req_path.to_str().unwrap(),
                    "--withhold-ack",
                    "--json",
                ]);
                assert!(
                    out.2.next_actions[0]
                        .argv
                        .iter()
                        .any(|a| a.contains("occ-exit9-example")),
                    "exit-9 recovery must preserve original occurrence: {:?}",
                    out.2.next_actions
                );
                out
            }
            other => panic!("unexpected fixture_id `{other}` in roster"),
        };

        assert_eq!(
            exit_code,
            i32::from(entry.exit),
            "fixture {}",
            entry.fixture_id
        );
        assert_eq!(env.exit.as_u8(), entry.exit);
        observed_exits.insert(entry.exit);

        match &entry.expected_code {
            None => {
                assert!(env.refusal.is_none());
            }
            Some(expected_code) => {
                let observed_code = env
                    .refusal
                    .as_ref()
                    .map(|r| r.code.as_str())
                    .or_else(|| env.warnings.first().map(|w| w.code.as_str()))
                    .expect("non-zero exit carries refusal or degrade code");
                assert_eq!(
                    observed_code, expected_code,
                    "fixture {} code mismatch",
                    entry.fixture_id
                );
                let row = refusals
                    .get(observed_code)
                    .expect("observed code must exist in App. I.3 registry");
                assert_eq!(
                    row.exit, entry.exit,
                    "registered App. I.3 exit for {observed_code} must equal class"
                );
            }
        }
    }

    assert_eq!(
        observed_exits,
        BTreeSet::from([0, 2, 3, 4, 5, 6, 7, 8, 9]),
        "all 9 exit classes (0 and 2..=9) must be verified"
    );
}

// ---------------------------------------------------------------------------
// 2. 6/6 False-Only Flag Mutations + 3/3 Malformed Envelopes
// ---------------------------------------------------------------------------

#[test]
fn gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected() {
    let (_, canonical, _env) = invoke_cli(&["triage", "--json"]);
    let base_str = std::str::from_utf8(&canonical).expect("utf8 canonical envelope");

    // 6/6 false-only flag mutations rejected (L14: read flag names from NoClaimFlags).
    assert_eq!(NoClaimFlags::flag_names().len(), 6);
    for &flag_name in NoClaimFlags::flag_names() {
        let needle = format!("\"{flag_name}\":false");
        let replacement = format!("\"{flag_name}\":true");
        let mutated = base_str.replacen(&needle, &replacement, 1);
        assert_ne!(mutated, base_str);
        let err = decode_envelope_strict::<Value>(mutated.as_bytes(), ENVELOPE_OUTPUT_BUDGET)
            .expect_err("true no-claim flag must be rejected");
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.exit_code, FQUARRY_REF_491_EXIT);
    }

    // 3/3 malformed envelopes: (1) exit 1, (2) duplicate flag, (3) status/exit mismatch.
    let exit_one = base_str.replacen("\"exit\":0", "\"exit\":1", 1);
    assert_ne!(exit_one, base_str);
    let err1 = decode_envelope_strict::<Value>(exit_one.as_bytes(), ENVELOPE_OUTPUT_BUDGET)
        .expect_err("exit 1 rejected");
    assert_eq!((err1.code.as_str(), err1.exit_code), (FQUARRY_REF_491, 8));

    let first_flag = NoClaimFlags::flag_names()[0];
    let flag_needle = format!("\"{first_flag}\":false");
    let dup_flag = base_str.replacen(
        &flag_needle,
        &format!("\"{first_flag}\":false,\"{first_flag}\":false"),
        1,
    );
    assert_ne!(dup_flag, base_str);
    let err2 = decode_envelope_strict::<Value>(dup_flag.as_bytes(), ENVELOPE_OUTPUT_BUDGET)
        .expect_err("duplicate flag rejected");
    assert_eq!((err2.code.as_str(), err2.exit_code), (FQUARRY_REF_491, 8));

    let mismatch = base_str.replacen("\"exit\":0", "\"exit\":2", 1);
    assert_ne!(mismatch, base_str);
    let err3 = decode_envelope_strict::<Value>(mismatch.as_bytes(), ENVELOPE_OUTPUT_BUDGET)
        .expect_err("status/exit mismatch rejected");
    assert_eq!((err3.code.as_str(), err3.exit_code), (FQUARRY_REF_491, 8));
}

// ---------------------------------------------------------------------------
// 3. 3/3 Exact Round Trips + 14/14 Decoder Negatives + Strict JSON Negatives
// ---------------------------------------------------------------------------

#[test]
fn gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls() {
    // 3/3 exact round trips (§12.6)
    let (v1, _): (ExactU128, _) =
        from_strict_json(br#""9007199254740993""#, DecodeBudget::standard()).unwrap();
    assert_eq!(v1, ExactU128(9_007_199_254_740_993));
    assert_eq!(
        to_jcs_bytes(&v1, DecodeBudget::standard()).unwrap(),
        br#""9007199254740993""#
    );

    let (v2, _): (ExactI128, _) = from_strict_json(
        br#""-170141183460469231731687303715884105728""#,
        DecodeBudget::standard(),
    )
    .unwrap();
    assert_eq!(v2, ExactI128(i128::MIN));
    assert_eq!(
        to_jcs_bytes(&v2, DecodeBudget::standard()).unwrap(),
        br#""-170141183460469231731687303715884105728""#
    );

    let ratio_wire = br#"{"den":"340282366920938463463374607431768211455","num":"1"}"#;
    let (v3, _): (ExactRatio, _) = from_strict_json(ratio_wire, DecodeBudget::standard()).unwrap();
    assert_eq!(v3, ExactRatio::new_canonical(1, u128::MAX).unwrap());
    assert_eq!(
        to_jcs_bytes(&v3, DecodeBudget::standard()).unwrap(),
        ratio_wire
    );

    // 14/14 FQUARRY-REF-491 (exit 8) negative decoder controls (§12.6)
    let bad_i128: [&[u8]; 9] = [
        br#""+1""#,
        br#""01""#,
        br#""-0""#,
        br#""1.5""#,
        br#""1e3""#,
        br#"" 1""#,
        b"9007199254740993",
        br#""170141183460469231731687303715884105728""#, // i128::MAX + 1
        br#""-170141183460469231731687303715884105729""#, // i128::MIN - 1
    ];
    for raw in bad_i128 {
        let err = from_strict_json::<ExactI128>(raw, DecodeBudget::standard())
            .expect_err("invalid ExactI128 must fail");
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_491, 8));
    }
    let bad_u128: [&[u8]; 2] = [
        br#""-1""#,
        br#""340282366920938463463374607431768211456""#, // u128::MAX + 1
    ];
    for raw in bad_u128 {
        let err = from_strict_json::<ExactU128>(raw, DecodeBudget::standard())
            .expect_err("invalid ExactU128 must fail");
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_491, 8));
    }
    let bad_ratio: [&[u8]; 3] = [
        br#"{"num":"1","den":"0"}"#,
        br#"{"num":"2","den":"4"}"#,
        br#"{"num":"0","den":"2"}"#,
    ];
    for raw in bad_ratio {
        let err = from_strict_json::<ExactRatio>(raw, DecodeBudget::standard())
            .expect_err("invalid ExactRatio must fail");
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_491, 8));
    }

    // Strict JSON negatives through BOTH the wire decoder AND the shipped CLI boundary:
    let strict_negatives: [&[u8]; 6] = [
        br#"{"a":"1","\u0061":"2"}"#,              // escaped duplicate key
        br#"{"outer":{"k":"1","k":"2"}}"#,         // nested duplicate key
        br#"{"s":"\uD800"}"#,                      // unpaired surrogate
        br#"{"z":-0}"#,                            // numeric negative zero
        br#"{"schema":"fquarry.unit-query.v99"}"#, // unknown schema version
        br#"{"timestamp":9007199254740993}"#,      // numeric timestamp token
    ];
    for raw in strict_negatives {
        let dir = tempdir().unwrap();
        let p = dir.path().join("bad.json");
        fs::write(&p, raw).unwrap();
        let (code, _, env) =
            invoke_cli(&["unit", "explain", "--input", p.to_str().unwrap(), "--json"]);
        assert_eq!(code, 8, "CLI must reject strict JSON negative with exit 8");
        assert_eq!(env.refusal.as_ref().unwrap().code, FQUARRY_REF_491);
    }

    // Timestamp sent as a numeric token directly fails PosixNanos strict decode:
    let err = from_strict_json::<PosixNanos>(b"9007199254740993", DecodeBudget::standard())
        .expect_err("numeric timestamp must fail");
    assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_491, 8));
}

// ---------------------------------------------------------------------------
// 4. 6/6 Signed-Byte Parity Across Rust, JavaScript Consumer Fixture & Verifier
// ---------------------------------------------------------------------------

#[test]
fn gate_surf_02_signed_byte_parity_across_rust_js_and_verifier() {
    let body = ParityValuesBody::canonical_m0();
    let (jcs, preimage, blake3_digest) = body.canonical_preimage().expect("canonical preimage");

    // Deterministic synthetic signing key for parity test (never production custody).
    let signing_key = SigningKey::from_bytes(&[0x42u8; 32]);
    let verifying_key: VerifyingKey = signing_key.verifying_key();
    let sig: Signature = signing_key.sign(&preimage);

    // (a) Rust side verifies strictly.
    verifying_key
        .verify_strict(&preimage, &sig)
        .expect("Rust strict Ed25519 verification");

    // (b) Permitted transport key reordering + \uXXXX escaping yields IDENTICAL canonical JCS bytes!
    let reordered_transport = format!(
        r#"{{
          "purpose": "{PARITY_SIGN_PURPOSE}",
          "body": {{
            "unicode_nfd": "cafe\u0301",
            "unicode_nfc": "caf\u00e9",
            "unit_ratio_u128_max": {{ "num": "1", "den": "340282366920938463463374607431768211455" }},
            "synthetic_timestamp_ns": "9007199254740993",
            "u128_max": "340282366920938463463374607431768211455",
            "i128_max": "170141183460469231731687303715884105727",
            "i128_min": "-170141183460469231731687303715884105728",
            "unsafe_js_int": "9007199254740993",
            "max_safe_int": "9007199254740991",
            "schema": "{PARITY_BODY_SCHEMA_V1}"
          }},
          "schema": "{PARITY_BODY_SCHEMA_V1}",
          "codec": "rfc8785-jcs-v1"
        }}"#
    );
    let (redecoded, re_jcs) =
        ParityValuesBody::decode_signed_strict(reordered_transport.as_bytes())
            .expect("reordered transport decodes");
    assert_eq!(
        re_jcs, jcs,
        "permitted reordering & escaping must yield identical JCS"
    );
    assert_ne!(
        redecoded.body.unicode_nfc, redecoded.body.unicode_nfd,
        "distinct Unicode scalar sequences must remain distinct"
    );

    // (c) Independent verifier-side check (strict Ed25519 + fresh preimage recomputation).
    let verifier_preimage = redecoded
        .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET)
        .unwrap();
    assert_eq!(verifier_preimage, preimage);
    let verifier_digest =
        WireDigest::parse_hex(blake3::hash(&verifier_preimage).to_hex().as_str()).unwrap();
    assert_eq!(verifier_digest, blake3_digest);
    let verifier_vk = VerifyingKey::from_bytes(&verifying_key.to_bytes()).unwrap();
    verifier_vk
        .verify_strict(&verifier_preimage, &sig)
        .expect("verifier strict Ed25519 parity");

    // (d) Altered signed body, schema, or purpose MUST fail verification!
    let mut altered_body = body.clone();
    altered_body.unsafe_js_int = ExactU128(9_007_199_254_740_992);
    let (_, altered_preimage, _) = altered_body.canonical_preimage().unwrap();
    assert!(verifier_vk.verify_strict(&altered_preimage, &sig).is_err());

    let altered_schema = SignedJsonPayload::new(
        "fquarry.surf02.altered.v1",
        PARITY_SIGN_PURPOSE,
        body.clone(),
    )
    .unwrap()
    .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET)
    .unwrap();
    assert!(verifier_vk.verify_strict(&altered_schema, &sig).is_err());

    let altered_purpose =
        SignedJsonPayload::new(PARITY_BODY_SCHEMA_V1, "different-purpose", body.clone())
            .unwrap()
            .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET)
            .unwrap();
    assert!(verifier_vk.verify_strict(&altered_purpose, &sig).is_err());

    // (e) JavaScript MCP codec consumer fixture (`tests/conformance/js/verify_parity.mjs`).
    let dir = tempdir().unwrap();
    let fixture_path = dir.path().join("parity_fixture.json");
    let js_input = json!({
        "domain_tag": DEFAULT_PROTOCOL_DOMAIN_TAG,
        "transport_json": reordered_transport,
        "expected_jcs_hex": hex_encode(&jcs),
        "expected_preimage_hex": hex_encode(&preimage),
        "public_key_hex": hex_encode(&verifying_key.to_bytes()),
        "signature_hex": hex_encode(&sig.to_bytes()),
    });
    fs::write(&fixture_path, serde_json::to_vec(&js_input).unwrap()).unwrap();

    let node = js_runtime_bin();
    let script = repo_root().join("tests/conformance/js/verify_parity.mjs");

    let ok_out = Command::new(&node)
        .args([
            script.to_str().unwrap(),
            "--verify-parity",
            fixture_path.to_str().unwrap(),
        ])
        .output()
        .expect("run JS parity fixture");
    assert!(
        ok_out.status.success(),
        "JS parity failed: stdout={} stderr={}",
        String::from_utf8_lossy(&ok_out.stdout),
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let js_report: Value = serde_json::from_slice(&ok_out.stdout).expect("JS JSON output");
    assert_eq!(js_report["passed"], true);
    assert_eq!(js_report["sig_valid"], true);
    assert_eq!(js_report["jcs_bytes_match"], true);
    assert_eq!(js_report["preimage_bytes_match"], true);
    assert_eq!(js_report["exact_values_match"], true);
    assert_eq!(js_report["unicode_distinct"], true);
    assert!(
        js_report["node_version"]
            .as_str()
            .is_some_and(|v| !v.is_empty())
    );
    println!(
        "GATE_SURF_02_PARITY_JSON={}",
        json!({
            "jcs_sha256": js_report["jcs_sha256"],
            "preimage_sha256": js_report["preimage_sha256"],
            "preimage_blake3": blake3_digest.as_str(),
            "node_version": js_report["node_version"],
        })
    );

    // Negative control (BD-024.01): planted float decode of 9007199254740993 -> 9007199254740992 MUST fail!
    let neg_out = Command::new(&node)
        .args([
            script.to_str().unwrap(),
            "--verify-parity",
            fixture_path.to_str().unwrap(),
            "--plant-float-decode",
        ])
        .output()
        .expect("run JS planted-float negative control");
    assert_eq!(
        neg_out.status.code(),
        Some(8),
        "planted float decode MUST fail with exit 8"
    );
    let neg_report: Value = serde_json::from_slice(&neg_out.stdout).expect("JS negative report");
    assert_eq!(neg_report["passed"], false);
    assert_eq!(
        neg_report["decoded_values"]["unsafe_js_int"],
        "9007199254740992"
    );
    assert_eq!(neg_report["sig_valid"], false);

    // Regression: JS Ed25519 hex parser must reject trailing non-hex garbage with exit 8
    // (Node Buffer.from(..., 'hex') would otherwise silently truncate!).
    let mut bad_hex_input = js_input.clone();
    bad_hex_input["signature_hex"] = json!(format!("{}ZZZZ", hex_encode(&sig.to_bytes())));
    let bad_hex_path = dir.path().join("bad_hex_fixture.json");
    fs::write(&bad_hex_path, serde_json::to_vec(&bad_hex_input).unwrap()).unwrap();
    let bad_hex_out = Command::new(&node)
        .args([
            script.to_str().unwrap(),
            "--verify-parity",
            bad_hex_path.to_str().unwrap(),
        ])
        .output()
        .expect("run JS bad-hex regression");
    assert_eq!(bad_hex_out.status.code(), Some(8));
    let bad_hex_report: Value = serde_json::from_slice(&bad_hex_out.stdout).unwrap();
    assert_eq!(bad_hex_report["code"], FQUARRY_REF_491);

    // Regression: JS strict parser must reject escaped duplicate keys, unpaired surrogates,
    // numeric -0, and unsafe JSON numbers (> 2^53 - 1) directly via `--strict-parse`.
    for (idx, bad_json) in [
        r#"{"a":"1","\u0061":"2"}"#,
        r#"{"s":"\uD800"}"#,
        r#"{"z":-0}"#,
        r#"{"n":9007199254740993}"#,
    ]
    .iter()
    .enumerate()
    {
        let p = dir.path().join(format!("js_strict_neg_{idx}.json"));
        fs::write(&p, bad_json).unwrap();
        let out = Command::new(&node)
            .args([
                script.to_str().unwrap(),
                "--strict-parse",
                p.to_str().unwrap(),
            ])
            .output()
            .expect("run JS strict-parse negative");
        assert_eq!(
            out.status.code(),
            Some(8),
            "JS strict-parse must reject {bad_json}"
        );
        let rep: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(rep["accepted"], false);
        assert_eq!(rep["code"], FQUARRY_REF_491);
    }
}

// ---------------------------------------------------------------------------
// 5. Exit-9 Recovery Through Shipped CLI + Wrong-Route & Substituted-ID Negatives
// ---------------------------------------------------------------------------

#[test]
fn gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations() {
    let sim = SimIntakeFixture::new();
    let req_path = sim.write_req("exit9.json", &sim.request);
    let (code, _, unknown) = invoke_cli(&[
        "intake",
        "--cell",
        sim.cell.to_str().unwrap(),
        "--input",
        req_path.to_str().unwrap(),
        "--withhold-ack",
        "--json",
    ]);
    assert_eq!(code, 9);
    assert_eq!(unknown.refusal.as_ref().unwrap().code, "FQUARRY-REF-310");
    assert_eq!(unknown.next_actions.len(), 1);

    let recovery = &unknown.next_actions[0];
    let registry = Registry::embedded().unwrap();
    let mut ctx = RemedyScopeContext::for_world(WorldRef::Sim);
    ctx.exit9_pin = Some(Exit9RecoveryPin::sim_m0(
        "reserve-1",
        Some(sim.cell.to_str().unwrap().to_owned()),
    ));
    validate_next_action(&registry, recovery, &ctx).expect("emitted recovery passes G-NEXT-1 pin");

    // Execute the emitted recovery argv verbatim through the shipped CLI binary!
    let recovery_args: Vec<&str> = recovery.argv[1..].iter().map(String::as_str).collect();
    let (rec_code, _, resolved) = invoke_cli(&recovery_args);
    assert_eq!(rec_code, 0);
    assert_eq!(resolved.data.as_ref().unwrap()["occurrence"], "reserve-1");
    assert_eq!(
        resolved.data.as_ref().unwrap()["identity"]["occurrence"],
        "reserve-1"
    );
    assert_eq!(resolved.data.as_ref().unwrap()["status"], "Recorded");

    // Negative control 1: wrong route rejected by G-NEXT-1 exit-9 pin.
    let wrong_route = NextAction {
        argv: vec!["fquarry".into(), "doctor".into(), "--json".into()],
        requires: ScopeKind::PublicRead,
    };
    assert!(validate_next_action(&registry, &wrong_route, &ctx).is_err());

    // Negative control 2: substituted identity rejected by G-NEXT-1 exit-9 pin.
    let substituted = NextAction {
        argv: vec![
            "fquarry".into(),
            "action".into(),
            "status".into(),
            "--cell".into(),
            sim.cell.to_str().unwrap().to_owned(),
            "--occurrence=different-occurrence".into(),
            "--json".into(),
        ],
        requires: ScopeKind::ScopedRead,
    };
    assert!(validate_next_action(&registry, &substituted, &ctx).is_err());
}

// ---------------------------------------------------------------------------
// 6. Property Tests (BD-024.01)
// ---------------------------------------------------------------------------

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // A time and an amount of any i128, and an amount of 1 over any u128: the CLI prints them as BD-003's codec does, and
    // JavaScript reads the same numbers from what it printed.
    #[test]
    fn prop_random_i128_and_u128_roundtrip_identically_across_rust_and_js_bigint(
        at in any::<i128>(),
        num in any::<i128>(),
        den in 1..=u128::MAX,
    ) {
        let answer = |num: i128, den: u128| {
            let mut query: Value = serde_json::from_str(&registered_input("plain")).unwrap();
            query["at"] = json!(at.to_string());
            query["source"]["quantity"]["amount"] =
                json!({"num": num.to_string(), "den": den.to_string()});
            let (code, _, envelope) = invoke_with_json_file(&["unit", "explain"], &query);
            assert_eq!(code, 0, "{envelope:?}");
            let data = envelope.data.unwrap();
            (data["at"].clone(), data["converted"]["quantity"]["amount"].clone())
        };
        let (emitted_at, whole) = answer(num, 1);
        let (_, part) = answer(1, den);
        let emitted = [&emitted_at, &whole["num"], &part["den"]];
        let codec = [
            to_jcs_bytes(&ExactI128(at), DecodeBudget::standard()).unwrap(),
            to_jcs_bytes(&ExactI128(num), DecodeBudget::standard()).unwrap(),
            to_jcs_bytes(&ExactU128(den), DecodeBudget::standard()).unwrap(),
        ];
        prop_assert_eq!(emitted.map(|value| value.to_string().into_bytes()), codec);

        let batch: Vec<Value> = ["i128", "i128", "u128"]
            .into_iter()
            .zip(emitted)
            .map(|(kind, value)| json!({"kind": kind, "value": value}))
            .collect();
        let expected = vec![at.to_string(), num.to_string(), den.to_string()];
        let dir = tempdir().unwrap();
        let batch_path = dir.path().join("batch.json");
        fs::write(&batch_path, serde_json::to_vec(&batch).unwrap()).unwrap();
        let node = js_runtime_bin();
        let script = repo_root().join("tests/conformance/js/verify_parity.mjs");
        let out = Command::new(&node)
            .args([script.to_str().unwrap(), "--bigint-batch", batch_path.to_str().unwrap()])
            .output()
            .unwrap();
        prop_assert!(out.status.success());
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        let decoded: Vec<String> = report["decoded"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect();
        prop_assert_eq!(decoded, expected);
    }

    #[test]
    fn prop_cli_invocation_always_emits_canonical_envelope_with_matching_exit_and_false_flags(
        idx in 0usize..6usize,
    ) {
        let cases: [&[&str]; 6] = [
            &["triage", "--json"],
            &["capabilities", "--json"],
            &["next", "--json"],
            &["doctor", "--json"],
            &["forecast", "lanes", "--json"],
            &["no-such-noun", "no-such-verb", "--json"],
        ];
        let (code, canonical, env) = invoke_cli(cases[idx]);
        prop_assert_eq!(code, i32::from(env.exit.as_u8()));
        prop_assert_ne!(code, 1);
        prop_assert!(env.status.matches_exit(env.exit));
        prop_assert_eq!(env.flags, NoClaimFlags::FALSE);
        let reencoded = encode_canonical(&env).unwrap();
        prop_assert_eq!(reencoded, canonical);
    }

    // A registered input, as it is or with one random character replaced: answered or refused, stdout is one canonical
    // envelope with false flags and the exit code of the process (`invoke_cli` checks these for every call).
    #[test]
    fn prop_any_edit_of_a_registered_input_yields_one_canonical_envelope(
        (name, route) in prop::sample::select(vec![
            ("plain", ["unit", "explain"]),
            ("moist", ["unit", "explain"]),
            ("time", ["time", "cut"]),
        ]),
        edit in prop::option::weighted(0.9, (any::<prop::sample::Index>(), b' '..=b'~')),
    ) {
        let mut input = registered_input(name).into_bytes();
        if let Some((place, character)) = edit {
            let place = place.index(input.len());
            input[place] = character;
        }
        let (code, canonical, env) = invoke_with_input(&route, &input);
        prop_assert!(edit.is_some() || code == 0);
        prop_assert!(env.status.matches_exit(env.exit));
        prop_assert_eq!(encode_canonical(&env).unwrap(), canonical);
    }
}
