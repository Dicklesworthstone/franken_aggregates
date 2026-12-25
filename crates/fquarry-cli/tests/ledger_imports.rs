//! `ledger show` on a cell with imported events (BD-059.01, §13.7). The answers for the read at minutes 3
//! and 8 and for the export 10, 12, 12, then 11 are those of the plan. Everything is synthetic.

use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_cli::queries::{QueryOutput, query_ledger};
use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId};
use fquarry_core::time::AvailabilityBound;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::import::{ImportPart, ImportSource, SignedPart, import};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::restore::DetachedSignature;
use fquarry_wire::hex::HexBytes;
use serde_json::{Value, json};

const MINUTE: i128 = 60_000_000_000;

fn minute(at: i128) -> Value {
    json!({"Witnessed": {"at": (at * MINUTE).to_string(), "witness": "synthetic:clock"}})
}

fn key() -> SigningKey {
    SigningKey::from_bytes(&[59; 32])
}

fn sources() -> Value {
    json!([{
        "source": "synthetic:dispatch-export", "support": "synthetic:dispatch", "first": "10",
        "key_id": "synthetic-collector-1",
        "public_key": HexBytes(key().verifying_key().to_bytes()),
    }])
}

fn open(root: &Path) -> Cell {
    let context = JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:imports").unwrap(),
        SimWorldId::new("world:imports").unwrap(),
        EvidenceCutId::new("cut:imports").unwrap(),
    );
    Cell::open(root, context.unwrap(), JournalLimits::default()).unwrap()
}

fn bring(cell: &Cell, numbers: &[u32]) -> JournalTip {
    bring_as(cell, numbers, "ticket")
}

/// Bring events that were seen up to minute 0 and available at minute 1 into the cell at minute 2.
fn bring_as(cell: &Cell, numbers: &[u32], content: &str) -> JournalTip {
    let through = numbers.iter().max().unwrap().max(&12).to_string();
    let event =
        |number: &u32| json!({"number": number.to_string(), "corrects": null, "content": content});
    let part: ImportPart = serde_json::from_value(json!({
        "schema": "fquarry.import-part.v1", "synthetic": true,
        "source": "synthetic:dispatch-export", "export": "synthetic:export-1",
        "support": "synthetic:dispatch", "through": through,
        "observed_through": minute(0), "available_at": minute(1),
        "events": numbers.iter().map(event).collect::<Vec<_>>(),
    }))
    .unwrap();
    let key_id = "synthetic-collector-1";
    let signature = key().sign(&part.signing_preimage(key_id).unwrap());
    let signed = SignedPart {
        part,
        signature: DetachedSignature {
            algorithm: "ed25519".into(),
            key_id: key_id.into(),
            signature_hex: HexBytes(signature.to_bytes()).to_string(),
        },
    };
    let roster: Vec<ImportSource> = serde_json::from_value(sources()).unwrap();
    let at: AvailabilityBound = serde_json::from_value(minute(2)).unwrap();
    let receipt = import(&mut cell.claim_writer().unwrap(), &roster, &signed, at).unwrap();
    receipt.appended.unwrap().tip
}

/// A query for a decision that takes evidence of up to 5 minutes and a lag of up to 2 minutes.
fn query(root: &Path, tip: &JournalTip, evaluated_at: Value) -> Value {
    json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true, "store": root,
        "cell": "company:synthetic", "run": "run:imports", "world": "world:imports",
        "cut": "cut:imports",
        "expected_tip": {"digest": tip.digest(), "sequence": tip.sequence().to_string()},
        "imports": {
            "sources": sources(), "evaluated_at": evaluated_at,
            "required": {"synthetic:dispatch": {
                "max_age_ns": (5 * MINUTE).to_string(),
                "max_processing_lag_ns": (2 * MINUTE).to_string(),
            }},
        },
    })
}

fn ask(query: &Value, require_current: bool, historical: bool) -> QueryOutput {
    let raw = serde_json::to_vec(query).unwrap();
    query_ledger("ledger show", &raw, require_current, historical).unwrap()
}

/// The answer was withheld for this reason, and the refusal is the one of G-READ-CUT-1.
fn withheld(output: &QueryOutput, reason: &str, freshness: &str) {
    assert_eq!(output.data["current_decision_admission"], "Withheld");
    assert_eq!(output.data["read_evidence"]["degradation"], reason);
    assert_eq!(output.data["read_evidence"]["freshness"], freshness);
    assert_eq!(output.warnings.len(), 1);
    assert_eq!(output.warnings[0].code, "FQUARRY-REF-238");
    assert!(output.warnings[0].summary.ends_with(reason));
}

#[test]
fn a_decision_can_use_a_whole_and_young_import_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let cut_off = bring(&cell, &[10, 12, 12]);
    let output = ask(&query(dir.path(), &cut_off, minute(3)), true, false);
    withheld(&output, "CoverageGap", "Stale");
    let source = &output.data["imports"]["synthetic:dispatch-export"];
    let expected = json!({
        "support": "synthetic:dispatch", "events": "2", "corrections": "0",
        "high_water": "12", "missing": "1", "gaps": "1", "first_gaps": [["11", "11"]],
        "open_conflicts": "0", "first_open_conflicts": [], "resume_at": "11",
    });
    assert_eq!(source, &expected);

    let whole = bring(&cell, &[11]);
    let fresh = ask(&query(dir.path(), &whole, minute(3)), true, false);
    assert!(fresh.warnings.is_empty());
    assert_eq!(fresh.data["current_decision_admission"], "Eligible");
    assert_eq!(fresh.data["read_evidence"]["freshness"], "Current");
    let source = &fresh.data["imports"]["synthetic:dispatch-export"];
    assert_eq!(
        (&source["events"], &source["missing"]),
        (&json!("3"), &json!("0"))
    );
    // The same evidence without the question: the answer does not offer a decision.
    let unasked = ask(&query(dir.path(), &whole, minute(3)), false, false);
    assert_eq!(unasked.data["read_evidence"]["freshness"], "Current");
    assert!(unasked.data.get("current_decision_admission").is_none());

    let old = ask(&query(dir.path(), &whole, minute(8)), true, false);
    withheld(&old, "TooOld", "Stale");
    for (output, age) in [(&fresh, 3), (&old, 8)] {
        let evidence = &output.data["read_evidence"];
        assert_eq!(evidence["committed_head"]["digest"], json!(whole.digest()));
        let own = &evidence["supports"]["synthetic:dispatch"];
        assert_eq!(own["age_ns"], (age * MINUTE).to_string());
        assert_eq!(own["processing_lag_ns"], MINUTE.to_string());
        assert_eq!(own["observed_through"], minute(0));
        assert_eq!(own["limits"]["max_age_ns"], (5 * MINUTE).to_string());
        assert_eq!(
            own["limits"]["max_processing_lag_ns"],
            (2 * MINUTE).to_string()
        );
    }

    let unknown = ask(&query(dir.path(), &whole, json!("Unknown")), true, false);
    withheld(&unknown, "UnknownTiming", "Unknown");
    // The old head keeps its own gap and its own name.
    let history = ask(&query(dir.path(), &cut_off, minute(3)), false, true);
    assert_eq!(history.data["read_evidence"]["freshness"], "Historical");
    assert_eq!(
        history.data["imports"]["synthetic:dispatch-export"]["missing"],
        "1"
    );
    assert!(history.data.get("current_decision_admission").is_none());
    assert!(history.warnings.is_empty());
}

#[test]
fn an_answer_counts_every_gap_and_conflict_and_lists_the_first_ones() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let every_other: Vec<u32> = (10..=90).step_by(2).collect();
    bring(&cell, &every_other);
    let tip = bring_as(&cell, &every_other, "another ticket");
    let output = ask(&query(dir.path(), &tip, minute(3)), false, false);
    let source = &output.data["imports"]["synthetic:dispatch-export"];
    assert_eq!(
        (&source["gaps"], &source["open_conflicts"]),
        (&json!("40"), &json!("41"))
    );
    let listed = |name: &str| source[name].as_array().unwrap().clone();
    let (gaps, conflicts) = (listed("first_gaps"), listed("first_open_conflicts"));
    assert_eq!((gaps.len(), conflicts.len()), (32, 32));
    assert_eq!(
        (&gaps[31], &conflicts[31]),
        (&json!(["73", "73"]), &json!("72"))
    );
    // Nobody asked for a decision, so none is refused.
    assert!(output.warnings.is_empty());
    assert!(output.data.get("current_decision_admission").is_none());
}

#[test]
fn a_support_without_limits_or_without_a_source_is_no_basis_for_a_decision() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let tip = bring(&cell, &[10, 11, 12]);
    let mut without_limits = query(dir.path(), &tip, minute(3));
    without_limits["imports"]["required"]["synthetic:dispatch"] = Value::Null;
    withheld(
        &ask(&without_limits, true, false),
        "MissingLimits",
        "Unknown",
    );
    let mut without_source = query(dir.path(), &tip, minute(3));
    without_source["imports"]["sources"] = json!([]);
    withheld(
        &ask(&without_source, true, false),
        "MissingSupport",
        "Unknown",
    );
    let mut without_need = query(dir.path(), &tip, minute(3));
    without_need["imports"]["required"] = json!({});
    withheld(&ask(&without_need, true, false), "MissingRoster", "Unknown");

    // A roster with another key does not accept what the journal holds.
    let mut other_key = query(dir.path(), &tip, minute(3));
    let stranger = SigningKey::from_bytes(&[60; 32]).verifying_key();
    other_key["imports"]["sources"][0]["public_key"] = json!(HexBytes(stranger.to_bytes()));
    let raw = serde_json::to_vec(&other_key).unwrap();
    let error = query_ledger("ledger show", &raw, true, false).unwrap_err();
    assert_eq!((error.code, error.exit), ("FQUARRY-REF-232", 8));
}

/// A query without imports answers as it did before there were any.
#[test]
fn a_query_without_imports_says_nothing_about_them() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let tip = bring(&cell, &[10, 11, 12]);
    let mut plain = query(dir.path(), &tip, minute(3));
    plain.as_object_mut().unwrap().remove("imports");
    let output = ask(&plain, true, false);
    assert!(output.data.get("imports").is_none());
    let evidence = &output.data["read_evidence"];
    assert_eq!(
        (&evidence["supports"], &evidence["evaluated_at"]),
        (&json!({}), &json!("Unknown"))
    );
    assert_eq!(evidence["degradation"], "MissingRoster");
    assert_eq!(
        output.warnings[0].summary,
        "no authenticated source watermarks or decision freshness limits are available"
    );
}
