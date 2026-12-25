//! Exercise the shipped executable and decode every response with fquarry-wire.
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

use fquarry_core::ids::{SimRunId, SimWorldId, SiteCalendarId, WitnessRef, WorldRef};
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCutFields, HalfOpenInterval, JournalPosition,
    TemporalStamp,
};
use fquarry_core::units::MassBasisPair;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{Envelope, decode_envelope_strict};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};
use tempfile::tempdir;

fn decode(output: std::process::Output) -> Envelope<Value> {
    assert!(
        output.stderr.is_empty(),
        "unexpected diagnostics: {:?}",
        output.stderr
    );
    assert_eq!(
        output.stdout.iter().filter(|byte| **byte == b'\n').count(),
        1
    );
    let (envelope, _) = decode_envelope_strict::<Value>(
        &output.stdout,
        DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 48, 32768),
    )
    .unwrap();
    assert_eq!(output.status.code(), Some(i32::from(envelope.exit.as_u8())));
    envelope
}

fn invoke(args: &[&str]) -> Envelope<Value> {
    decode(
        Command::new(env!("CARGO_BIN_EXE_fquarry"))
            .args(args)
            .output()
            .unwrap(),
    )
}

fn from_input(route: &[&str], input: &Value) -> Envelope<Value> {
    let directory = tempdir().unwrap();
    let path = directory.path().join("input.json");
    fs::write(&path, serde_json::to_vec(input).unwrap()).unwrap();
    let mut args = route.to_vec();
    args.extend(["--input", path.to_str().unwrap(), "--json"]);
    invoke(&args)
}

#[test]
fn bare_command_and_global_json_use_the_same_truthful_triage() {
    let bare = invoke(&[]);
    let explicit = invoke(&["triage", "--json"]);
    let global = invoke(&["--json"]);
    assert_eq!(bare, explicit);
    assert_eq!(bare, global);
    assert_eq!(bare.exit.as_u8(), 0);
    assert_eq!(bare.verb, "triage");
    assert_eq!(
        bare.as_of,
        fquarry_wire::envelope::EvidenceCutView::unavailable()
    );
    let data = bare.data.unwrap();
    assert_eq!(data["gate_status"], "Pending");
    assert_eq!(data["observation_freshness"], "Unknown");
    assert!(data["pending_effects"].is_null());
    assert!(bare.effect.is_none());
    assert!(bare.mandate.is_none());
}

/// ADR-SURF-12: the first read is short, gives the next action and names the commands that show the rest.
#[test]
fn the_first_read_is_short_and_leads_on() {
    let triage = invoke(&["triage", "--json"]);
    let size = serde_json::to_vec(&triage).unwrap().len();
    assert!(size < 4096, "{size} bytes");
    assert_eq!(triage.next_actions, invoke(&["next"]).next_actions);
    assert_eq!(triage.next_actions.len(), 1);
    let follow = |command: &Value| {
        let words: Vec<_> = command.as_str().unwrap().split(' ').collect();
        invoke(&words[1..])
    };
    let data = triage.data.unwrap();
    assert!(follow(&data["read_verbs"]).data.unwrap()["verbs"].is_array());
    // DIR stands for the folder of a tape. There is none of that name, and the command is not a usage error.
    let due = follow(&data["read_due_forecasts"]);
    assert_eq!(due.verb, "forecast due");
    assert_eq!(due.exit.as_u8(), 5, "{due:?}");
    let doctor = invoke(&["doctor"]).data.unwrap();
    assert!(doctor["verbs"].is_null());
    assert_eq!(doctor["read_verbs"], data["read_verbs"]);
}

/// §34.7: `robot-docs schemas` shows the exit table. Its rows are those of the plan, §12.4.
#[test]
fn schemas_print_the_exit_table_of_the_plan() {
    let plan = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"
    );
    let plan = fs::read_to_string(plan).unwrap().replace('`', "");
    let expected: Vec<_> = plan
        .lines()
        .skip_while(|line| *line != "| Exit | Disposition | Operator response |")
        .skip(2)
        .map_while(|line| line.strip_prefix("| ")?.strip_suffix(" |"))
        .map(|row| {
            let cells: Vec<_> = row.split(" | ").collect();
            let exit: u8 = cells[0].parse().unwrap();
            json!({"exit":exit, "meaning":cells[1], "response":cells[2]})
        })
        .collect();
    assert_eq!(expected.len(), 9);
    let schemas = invoke(&["robot-docs", "schemas"]).data.unwrap();
    assert_eq!(schemas["exit_table"], json!(expected));
}

#[test]
fn unknown_future_and_duplicate_arguments_are_complete_usage_envelopes() {
    for args in [
        vec!["no-such-noun", "no-such-verb", "--json"],
        vec!["action", "simulate", "--json"],
    ] {
        let envelope = invoke(&args);
        assert_eq!(envelope.exit.as_u8(), 2, "{args:?}");
        assert_eq!(envelope.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
        assert_eq!(
            envelope.next_actions[0].argv,
            ["fquarry", "robot-docs", "tour"]
        );
    }
    for (args, expected_remedy) in [
        (
            vec!["unit", "explain", "--json", "--json"],
            vec!["fquarry", "robot-docs", "verb", "unit", "explain"],
        ),
        (
            vec!["unit", "explain", "--unknown"],
            vec!["fquarry", "robot-docs", "verb", "unit", "explain"],
        ),
        (
            vec!["claim", "why", "one", "--ref", "two"],
            vec!["fquarry", "robot-docs", "verb", "claim", "explain"],
        ),
    ] {
        let envelope = invoke(&args);
        assert_eq!(envelope.exit.as_u8(), 2, "{args:?}");
        assert_eq!(envelope.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
        assert_eq!(envelope.next_actions[0].argv, expected_remedy);
    }
}

#[test]
fn absent_integrations_and_unverified_freshness_are_not_successes() {
    let unavailable = invoke(&["unit", "explain", "--ref", "stored-ref", "--json"]);
    assert_eq!(unavailable.exit.as_u8(), 4);
    assert_eq!(unavailable.refusal.unwrap().code, "FQUARRY-REF-533");
    let doctor = invoke(&["doctor", "--json"]);
    assert_eq!(doctor.exit.as_u8(), 4);
    assert_eq!(doctor.warnings[0].code, "FQUARRY-REF-309");
    assert!(doctor.as_of.known_at.is_none());
}

/// Doctor's row in §34.7 has eight fields. The head and the freshness are those of every entry point; the other six
/// say what is known, or that nothing is.
#[test]
fn doctor_leaves_no_field_of_its_row_out() {
    let doctor = invoke(&["doctor", "--json"]).data.unwrap();
    assert!(doctor["committed_head"].is_null());
    assert_eq!(doctor["observation_freshness"], "Unknown");
    for absent in ["parity", "objectives", "custody", "witness"] {
        assert_eq!(doctor[absent]["status"], "Unavailable", "{absent}");
        assert!(!doctor[absent]["because"].as_str().unwrap().is_empty());
    }
    let rider = invoke(&["policy", "rider-status", "--json"]).data.unwrap();
    let workflows = rider["workflows"].as_array().unwrap();
    let admitted = workflows.iter().filter(|row| row["admitted"] == true);
    let admitted = admitted.count();
    let rows = include_str!("../../../registries/rider_dispositions.toml")
        .matches("\n[[dispositions]]\n")
        .count();
    let state = if admitted == rows {
        "Admitted"
    } else {
        "Refused"
    };
    assert_eq!(doctor["rider"]["status"], state);
    assert_eq!(doctor["rider"]["workflows"], rows.to_string());
    assert_eq!(doctor["rider"]["admitted"], admitted.to_string());
    let pins = rider["pinned_targets"].as_array().unwrap().len();
    assert_eq!(doctor["pins"]["status"], "Declared");
    assert_eq!(doctor["pins"]["count"], pins.to_string());
    for field in ["pins", "rider", "witness"] {
        let words = doctor[field]["read"].as_str().unwrap();
        let words: Vec<_> = words.split(' ').skip(1).collect();
        assert_eq!(invoke(&words).exit.as_u8(), 0, "{words:?}");
    }
}

#[test]
fn exact_unit_conversion_preserves_the_hand_derived_wet_dry_balance() {
    // 25 wet st at 4% water/wet mass => 24 dry st + 1 st water.
    // 24 * 45359237/50000000 = 136077711/6250000 metric tonnes.
    let envelope = from_input(&["unit", "explain"], &fquarry_cli::catalog::unit_example());
    assert_eq!(envelope.exit.as_u8(), 0, "{envelope:?}");
    assert!(envelope.synthetic);
    assert_eq!(envelope.world, fquarry_wire::WorldRef::Sim);
    let data = envelope.data.unwrap();
    assert_eq!(
        data["converted"]["quantity"]["amount"],
        json!({"num":"136077711","den":"6250000"})
    );
    let pair: MassBasisPair = serde_json::from_value(data["mass_pair"].clone()).unwrap();
    assert_eq!(pair.water_amount().num(), 45_359_237);
    assert_eq!(pair.water_amount().den(), 50_000_000);
    assert_eq!(data["independent_verification"], false);
    assert!(data["stock_effect"].is_null());
}

/// The documented record was first available at 12: a cut known at 16 includes it, and one known at 11 does not.
#[test]
fn the_documented_time_query_counts_a_record_only_once_it_was_available() {
    let schemas = invoke(&["robot-docs", "schemas"]).data.unwrap();
    let mut query = schemas["time_example"].clone();
    let envelope = from_input(&["time", "cut"], &query);
    assert_eq!(envelope.exit.as_u8(), 0, "{envelope:?}");
    assert!(envelope.synthetic);
    assert_eq!(envelope.data.unwrap()["eligibility"], "Included");

    query["cut"]["known_at"]["Witnessed"]["at"] = json!("11");
    let envelope = from_input(&["time", "cut"], &query);
    assert_eq!(envelope.exit.as_u8(), 0, "{envelope:?}");
    assert_eq!(
        envelope.data.unwrap()["eligibility"],
        json!({"Excluded":"NotYetAvailable"})
    );
}

#[test]
fn unqualified_or_out_of_scope_moisture_is_refused() {
    let mut expired = fquarry_cli::catalog::unit_example();
    expired["at"] = json!("20");
    let envelope = from_input(&["unit", "explain"], &expired);
    assert_eq!(envelope.exit.as_u8(), 3);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-103");
    assert_eq!(envelope.world, fquarry_wire::WorldRef::Sim);
    assert!(envelope.synthetic);

    let mut wrong_support = fquarry_cli::catalog::unit_example();
    wrong_support["moisture"]["bridge"]["card"]["support"] = json!("different-scale");
    let envelope = from_input(&["unit", "explain"], &wrong_support);
    assert_eq!(envelope.exit.as_u8(), 3);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-102");

    let mut public = fquarry_cli::catalog::unit_example();
    public["world"] = json!({"Reality":"public-cut"});
    public["synthetic"] = json!(false);
    let envelope = from_input(&["unit", "explain"], &public);
    assert_eq!(envelope.exit.as_u8(), 7);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-307");
}

#[test]
fn exact_input_codec_rejects_numeric_mass_duplicate_fields_and_unknown_fields() {
    let mut numeric = fquarry_cli::catalog::unit_example();
    numeric["source"]["quantity"]["amount"]["num"] = json!(25);
    let envelope = from_input(&["unit", "explain"], &numeric);
    assert_eq!(envelope.exit.as_u8(), 8);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-491");

    let mut unknown = fquarry_cli::catalog::unit_example();
    unknown["authorize"] = json!(true);
    assert_eq!(from_input(&["unit", "explain"], &unknown).exit.as_u8(), 8);

    let directory = tempdir().unwrap();
    let path = directory.path().join("duplicate.json");
    fs::write(&path, br#"{"schema":"one","schema":"two"}"#).unwrap();
    let envelope = invoke(&["unit", "explain", "--input", path.to_str().unwrap()]);
    assert_eq!(envelope.exit.as_u8(), 8);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-491");
}

#[test]
fn missing_input_has_foundation_exit_and_no_fabricated_cut() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("missing.json");
    let envelope = invoke(&[
        "unit",
        "explain",
        "--input",
        path.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(envelope.exit.as_u8(), 5);
    let refusal = envelope.refusal.unwrap();
    assert_eq!(refusal.code, "FQUARRY-REF-235");
    assert!(
        refusal.why.contains("missing.json"),
        "the refusal names no file"
    );
    assert!(envelope.as_of.committed_head.is_none());
    assert!(envelope.as_of.valid_at.is_none());
    assert!(!path.exists());
}

#[test]
fn stdin_is_a_bounded_literal_input_channel() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(["unit", "explain", "--input", "-", "--json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&fquarry_cli::catalog::unit_example()).unwrap())
        .unwrap();
    assert_eq!(decode(child.wait_with_output().unwrap()).exit.as_u8(), 0);
}

fn time_input(valid_at: i128, known_at: i128) -> Value {
    let head = WireDigest::parse_hex(&"1".repeat(64)).unwrap();
    let position = JournalPosition {
        sequence: ExactU128(0),
        frame: head.clone(),
    };
    serde_json::to_value(fquarry_cli::basis::TimeInput {
        schema: "fquarry.time-query.v1".into(),
        synthetic: true,
        cut: EvidenceCutFields {
            world: WorldRef::Sim(
                SimRunId::new("example-run").unwrap(),
                SimWorldId::new("example-world").unwrap(),
            ),
            valid_at: PosixNanos(valid_at),
            known_at: AvailabilityBound::Witnessed {
                at: PosixNanos(known_at),
                witness: WitnessRef::new("synthetic-time").unwrap(),
            },
            recorded_head: head,
            calendar: SiteCalendarId::new("example-calendar").unwrap(),
            source_cut: WireDigest::parse_hex(&"2".repeat(64)).unwrap(),
            completeness: CutCompleteness::Unknown,
        },
        stamp: Some(TemporalStamp {
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
            observed_at: PosixNanos(11),
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(12),
                witness: WitnessRef::new("synthetic-availability").unwrap(),
            },
            recorded_at: position.clone(),
        }),
        membership: vec![position],
    })
    .unwrap()
}

#[test]
fn temporal_query_separates_validity_availability_and_recorded_membership() {
    let included = from_input(&["time", "cut"], &time_input(15, 16));
    assert_eq!(included.exit.as_u8(), 4, "{included:?}");
    assert_eq!(included.warnings[0].code, "FQUARRY-REF-309");
    let data = included.data.unwrap();
    assert_eq!(data["eligibility"], "Included");
    assert_eq!(data["prospective_qualification"], false);
    assert_eq!(data["independent_verification"], false);

    let expired = from_input(&["time", "cut"], &time_input(20, 16));
    assert_eq!(
        expired.data.unwrap()["eligibility"],
        json!({"Excluded":"OutsideValidInterval"})
    );
    let future = from_input(&["time", "cut"], &time_input(15, 11));
    assert_eq!(
        future.data.unwrap()["eligibility"],
        json!({"Excluded":"NotYetAvailable"})
    );

    let mut forked = time_input(15, 16);
    forked["membership"][0]["frame"] = json!("3".repeat(64));
    let refused = from_input(&["time", "cut"], &forked);
    assert_ne!(refused.exit.as_u8(), 0);
}

#[test]
fn forecast_roster_preserves_all_five_lanes_and_pending_power() {
    let envelope = invoke(&["forecast", "lanes", "--show-power", "--json"]);
    assert_eq!(envelope.exit.as_u8(), 0);
    assert_eq!(envelope.world, fquarry_wire::WorldRef::Reality);
    let data = envelope.data.unwrap();
    assert_eq!(data["operating_skill_claim"], false);
    let lanes = data["lanes"].as_array().unwrap();
    assert_eq!(lanes.len(), 5);
    for (index, lane) in lanes.iter().enumerate() {
        assert_eq!(lane["id"], format!("RL-AGG-{:02}", index + 1));
        assert_eq!(lane["power"]["status"], "Pending");
        assert!(lane["power"]["effective_sample_size"].is_null());
        assert!(lane["power"]["qualification_receipt"].is_null());
    }
}

#[test]
fn refusal_catalogue_matches_the_plan_exit_distribution() {
    // Independent Appendix I.3 counts, not regenerated from the candidate rows.
    let expected = BTreeMap::from([
        (2, 2),
        (3, 35),
        (4, 39),
        (5, 4),
        (6, 15),
        (7, 21),
        (8, 24),
        (9, 3),
    ]);
    let rows = fquarry_cli::catalog::refusals().unwrap();
    assert_eq!(rows.len(), 143);
    let mut counts = BTreeMap::new();
    for row in rows.values() {
        *counts.entry(row.exit).or_insert(0) += 1;
    }
    assert_eq!(counts, expected);
    let doc = invoke(&["robot-docs", "refusal", "FQUARRY-REF-492"]);
    let doc_data = doc.data.unwrap();
    assert_eq!(doc_data["refusal"]["exit"], 2);
    assert_eq!(
        doc_data["registry_digest"],
        fquarry_core::refusal::REFUSAL_REGISTRY_CANONICAL_DIGEST
    );
    let rider_doc = invoke(&["robot-docs", "refusal", "FQUARRY-REF-269"])
        .data
        .unwrap();
    assert_eq!(rider_doc["refusal"]["remedy_route"], "policy.rider-status");
    assert_eq!(rider_doc["refusal"]["remedy_min_milestone"], "M0");
    // Non-usage refusals project the registered robot-docs next action rather than a hardcoded tour.
    let unavailable = invoke(&["unit", "explain", "--ref", "stored-ref", "--json"]);
    assert_eq!(
        unavailable.next_actions[0].argv,
        ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-533"]
    );
}

#[test]
fn catalogue_tour_commands_parse_and_unavailable_forms_stay_visible() {
    let registry = fquarry_cli::registry::Registry::embedded().unwrap();
    let tour = invoke(&["robot-docs", "tour"]).data.unwrap();
    let schemas = invoke(&["robot-docs", "schemas"]).data.unwrap();
    let steps = tour["steps"].as_array().unwrap();
    let tape = schemas["forecast_tape"]["commands"].as_array().unwrap();
    for step in steps.iter().chain(tape) {
        let args: Vec<String> = step
            .as_array()
            .unwrap()
            .iter()
            .skip(1)
            .map(|arg| arg.as_str().unwrap().to_owned())
            .collect();
        registry.parse(&args).unwrap();
    }
    let input: fquarry_cli::basis::UnitInput =
        serde_json::from_value(schemas["unit_example"].clone()).unwrap();
    assert!(input.synthetic);
}

#[test]
fn local_input_does_not_silently_ignore_external_selectors() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("input.json");
    fs::write(
        &path,
        serde_json::to_vec(&fquarry_cli::catalog::unit_example()).unwrap(),
    )
    .unwrap();
    let refused = invoke(&[
        "unit",
        "explain",
        "--input",
        path.to_str().unwrap(),
        "--ref",
        "different",
    ]);
    assert_eq!(refused.exit.as_u8(), 2);
    for selector in ["--head", "--receipt"] {
        let refused = invoke(&[
            "ledger",
            "show",
            "--input",
            path.to_str().unwrap(),
            selector,
            "different",
        ]);
        assert_eq!(refused.exit.as_u8(), 2, "{selector}");
        assert_eq!(refused.refusal.unwrap().code, "FQUARRY-REF-492");
    }
}

#[test]
fn explicit_card_and_help_projections_have_real_content() {
    let result = from_input(
        &["unit", "explain", "--show-card"],
        &fquarry_cli::catalog::unit_example(),
    );
    assert_eq!(
        result.data.unwrap()["conversion_card"]["id"],
        "example-card"
    );
    let catalogue = invoke(&["unit", "explain", "--show-card"]);
    assert!(catalogue.data.unwrap()["conversion_card"].is_null());
    let help = invoke(&["robot-docs", "verb", "--help"]);
    assert_eq!(help.exit.as_u8(), 0);
    assert_eq!(help.data.unwrap()["verb"]["command"], "robot-docs verb");
}

#[test]
fn stored_quantity_selectors_never_substitute_a_catalogue_definition() {
    for selector in ["--ref", "--claim"] {
        let envelope = invoke(&["unit", "explain", selector, "short-ton"]);
        assert_eq!(envelope.exit.as_u8(), 4);
        assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-533");
        assert!(envelope.data.is_none());
    }
}
