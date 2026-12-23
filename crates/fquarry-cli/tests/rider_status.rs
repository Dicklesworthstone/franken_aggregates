//! `fquarry policy rider-status` (BD-019.01) through the real binary and the pure handler.
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_cli::registry::Registry;
use fquarry_cli::rider_status::{RIDER_DISPOSITIONS, RIDER_TRUST, rider_status_from};
use fquarry_core::data_contract::rider::{
    FQUARRY_REF_269, FQUARRY_REF_269_REMEDY, RiderDispositionRegistry, SignatureReceiptRef,
    SignatureStatus, TrustedReviewIdentity,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{Envelope, EvidenceCutView, decode_envelope_strict};
use fquarry_wire::hex::encode_hex;
use fquarry_wire::steplog::blake3_digest;
use serde_json::Value;

const EVAL_UTC: i64 = 1_796_000_000; // inside every M0 disposition validity window

fn invoke(args: &[&str]) -> Envelope<Value> {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.stderr.is_empty(),
        "unexpected diagnostics: {:?}",
        output.stderr
    );
    let (envelope, _) = decode_envelope_strict::<Value>(
        &output.stdout,
        DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 48, 32768),
    )
    .unwrap();
    assert_eq!(output.status.code(), Some(i32::from(envelope.exit.as_u8())));
    envelope
}

fn registry_workflows() -> Vec<String> {
    let document: toml::Value = toml::from_str(RIDER_DISPOSITIONS).unwrap();
    document["dispositions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["workflow"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn rider_status_reports_every_registered_workflow_fail_closed() {
    let envelope = invoke(&[
        "policy",
        "rider-status",
        "--show-open",
        "OPEN-LIC-1",
        "--json",
    ]);
    assert_eq!(envelope.exit.as_u8(), 0, "refusal: {:?}", envelope.refusal);
    assert_eq!(envelope.verb, "policy rider-status");
    assert!(envelope.refusal.is_none());
    let data = envelope.data.unwrap();
    assert_eq!(data["schema"], "fquarry.policy.rider_status.v1");
    assert_eq!(data["milestone"], "M0");
    assert_eq!(data["open_lic_1"]["fail_closed_refusal"], FQUARRY_REF_269);
    assert_eq!(data["open_lic_1"]["fail_closed_exit_code"], 7);
    assert!(!data["pinned_targets"].as_array().unwrap().is_empty());

    // Exactly the registered workflows. One is admitted only if it is signed and the owner's key is known.
    let reported: Vec<String> = data["workflows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["workflow"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(reported, registry_workflows());
    for row in data["workflows"].as_array().unwrap() {
        let signed = row["signature_status"] == "signed" && RIDER_TRUST.trim() != "null";
        assert_eq!(row["admitted"], signed, "{row}");
        assert_eq!(row["refusal_code"] == FQUARRY_REF_269, !signed, "{row}");
    }

    // The answer names the registry it was read from. A registry has no committed head and no witnessed time.
    assert_eq!(
        data["registry_digest"],
        blake3_digest(RIDER_DISPOSITIONS.as_bytes()).as_str()
    );
    assert_eq!(envelope.as_of, EvidenceCutView::unavailable());
}

#[test]
fn show_open_is_optional_and_only_names_open_lic_1() {
    let plain = invoke(&["policy", "rider-status", "--json"]);
    assert_eq!(plain.exit.as_u8(), 0);
    assert!(plain.data.unwrap().get("open_lic_1").is_none());

    let wrong = invoke(&["policy", "rider-status", "--show-open", "OPEN-LIC-2"]);
    assert_eq!(wrong.exit.as_u8(), 7);
    assert_eq!(wrong.refusal.unwrap().code, FQUARRY_REF_269);
    assert!(wrong.data.is_none());
}

#[test]
fn workflow_filter_selects_one_row_and_unknown_workflow_refuses() {
    let first = registry_workflows().remove(0);
    let one = invoke(&["policy", "rider-status", "--workflow", &first]);
    assert_eq!(one.exit.as_u8(), 0);
    let rows = one.data.unwrap()["workflows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["workflow"], first.as_str());

    let unknown = invoke(&[
        "policy",
        "rider-status",
        "--workflow",
        "m0.no_such_workflow",
    ]);
    assert_eq!(unknown.exit.as_u8(), 7);
    assert_eq!(unknown.refusal.unwrap().code, FQUARRY_REF_269);
}

#[test]
fn ref_269_remedy_parses_and_executes_at_m0() {
    // INV-SURF-11: the remedy named by FQUARRY-REF-269 is a live, parseable M0 route.
    let argv: Vec<String> = FQUARRY_REF_269_REMEDY
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    assert_eq!(argv[0], "fquarry");
    let registry = Registry::embedded().unwrap();
    let parsed = registry.parse(&argv[1..]).unwrap();
    assert!(registry.find(&parsed.id).unwrap().handler_available);
    let args: Vec<&str> = argv[1..].iter().map(String::as_str).collect();
    assert_eq!(invoke(&args).exit.as_u8(), 0);
}

#[test]
fn handler_is_a_pure_function_of_registry_bytes_and_time() {
    let status = |source: &str| {
        rider_status_from(source, RIDER_TRUST, Some("OPEN-LIC-1"), None, EVAL_UTC).unwrap()
    };
    let a = status(RIDER_DISPOSITIONS);
    let b = status(RIDER_DISPOSITIONS);
    assert_eq!(a.data, b.data);
    assert_eq!(a.as_of, b.as_of);
    // Comments are not registry content, but they are bytes: only the registry digest follows them.
    let commented = format!("{RIDER_DISPOSITIONS}\n# trailing comment\n");
    let mut c = status(&commented);
    assert_eq!(
        c.data["registry_digest"],
        blake3_digest(commented.as_bytes()).as_str()
    );
    assert_ne!(a.data["registry_digest"], c.data["registry_digest"]);
    c.data["registry_digest"] = a.data["registry_digest"].clone();
    assert_eq!(a.data, c.data);
}

#[test]
fn malformed_or_mutated_registries_refuse() {
    let refusal =
        |source: &str| rider_status_from(source, RIDER_TRUST, None, None, EVAL_UTC).unwrap_err();
    let syntax = refusal("schema_version = [");
    assert_eq!((syntax.code, syntax.exit), ("FQUARRY-REF-534", 8));

    let unknown_field = format!("invented_field = 1\n{RIDER_DISPOSITIONS}");
    let unknown = refusal(&unknown_field);
    assert_eq!((unknown.code, unknown.exit), ("FQUARRY-REF-534", 8));

    // A single-field mutation of the schema version is refused by the kernel, never reported.
    let schema = RIDER_DISPOSITIONS.replacen(
        "schema_version = \"FMT-RIDER-1\"",
        "schema_version = \"FMT-RIDER-2\"",
        1,
    );
    assert_ne!(schema, RIDER_DISPOSITIONS);
    let refused = refusal(&schema);
    assert_eq!((refused.code, refused.exit), (FQUARRY_REF_269, 7));
}

#[test]
fn a_registry_claiming_open_lic_1_resolved_is_refused() {
    let line = RIDER_DISPOSITIONS
        .lines()
        .find(|line| line.starts_with("open_lic_1_status = "))
        .unwrap();
    let claimed = RIDER_DISPOSITIONS.replacen(line, "open_lic_1_status = \"resolved\"", 1);
    assert_ne!(claimed, RIDER_DISPOSITIONS);
    let refused = rider_status_from(&claimed, RIDER_TRUST, Some("OPEN-LIC-1"), None, EVAL_UTC);
    let refused = refused.unwrap_err();
    assert_eq!((refused.code, refused.exit), (FQUARRY_REF_269, 7));
}

#[test]
fn a_signed_row_is_admitted_only_under_the_trusted_key() {
    let mut registry: RiderDispositionRegistry = toml::from_str(RIDER_DISPOSITIONS).unwrap();
    let key = SigningKey::from_bytes(&[7; 32]);
    let row = &mut registry.dispositions[0];
    let message = row.to_disposition().canonical_signing_preimage().unwrap();
    row.review_signature = SignatureReceiptRef {
        status: SignatureStatus::Signed,
        key_id: "fixture-review-key".into(),
        algorithm: "ed25519".into(),
        signature_hex: encode_hex(&key.sign(&message).to_bytes()),
    };
    let signed = toml::to_string(&registry).unwrap();
    let identity = |key: &SigningKey, is_test_trust_root: bool| {
        serde_json::to_string(&TrustedReviewIdentity {
            key_id: "fixture-review-key".into(),
            algorithm: "ed25519".into(),
            public_key_hex: encode_hex(key.verifying_key().as_bytes()),
            is_test_trust_root,
        })
        .unwrap()
    };
    let first = |trust: &str| {
        let workflow = Some(registry.dispositions[0].workflow.as_str());
        rider_status_from(&signed, trust, None, workflow, EVAL_UTC)
            .map(|status| status.data["workflows"][0].clone())
    };

    let admitted = first(&identity(&key, false)).unwrap();
    assert_eq!(admitted["admitted"], true, "{admitted}");
    assert_eq!(admitted["trust_class"], "owner");

    // No key, and another key of the same name.
    for (trust, reason) in [
        ("null".to_owned(), "pending_owner_review_signature"),
        (
            identity(&SigningKey::from_bytes(&[8; 32]), false),
            "invalid_review_signature",
        ),
    ] {
        let refused = first(&trust).unwrap();
        assert_eq!(refused["admitted"], false, "{refused}");
        assert_eq!(refused["refusal_reason"], reason);
    }
    // A test key, and a trust file that is not one.
    for trust in [identity(&key, true), "{}".to_owned()] {
        let refused = first(&trust).unwrap_err();
        assert_eq!((refused.code, refused.exit), (FQUARRY_REF_269, 7));
    }
}
