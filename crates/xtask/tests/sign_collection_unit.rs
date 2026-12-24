//! Unit, custody, and live CLI negative-control tests for `xtask sign-collection-receipt`
//! (BD-068.01 / AC 10: out-of-process signer keeping `fquarry-verify` verify-only).

use std::fs;
use std::path::Path;
use std::process::Command;

use ed25519_dalek::{Signature, SigningKey, VerifyingKey};
use fquarry_verify::gates::collect::{
    CapabilityStatement, CollectionReceipt, DeliveredCapabilityReport, MilestoneId,
    MilestoneReceipt, StageReceiptInput, make_unsigned_test_standin_receipt,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::canonical::{StrictJsonValue, parse_strict_json};
use xtask::allowlist::lookup_command;
use xtask::sign_collection::{
    COLLECTION_RECEIPT_SCHEMA_V1, COLLECTION_SIGN_DOMAIN, KeyLoadError,
    MILESTONE_RECEIPT_SCHEMA_V1, MILESTONE_RECEIPT_SIGN_DOMAIN, RECEIPT_DECODE_BUDGET,
    STAGE_RECEIPT_SIGN_DOMAIN, load_signing_key, load_signing_key_observed,
    sign_unsigned_receipt_bytes,
};

fn seed_hex(byte: u8) -> String {
    format!("{byte:02x}").repeat(32)
}

fn sample_unsigned_receipt_json() -> String {
    serde_json::json!({
        "schema": COLLECTION_RECEIPT_SCHEMA_V1,
        "milestone": "M0",
        "verifier_principal": "fquarry-verifier",
        "build_cut_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000001",
        "roster_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000002",
        "collector_output_stage": null,
        "stage_records": [],
        "bootstrap_checks": [],
        "signature_hex": ""
    })
    .to_string()
}

fn verify_signed_receipt_bytes(signed_bytes: &[u8], vk: &VerifyingKey) -> Result<(), String> {
    verify_under(COLLECTION_SIGN_DOMAIN, signed_bytes, vk)
}

fn verify_under(domain: &str, signed_bytes: &[u8], vk: &VerifyingKey) -> Result<(), String> {
    let val = parse_strict_json(signed_bytes, RECEIPT_DECODE_BUDGET).map_err(|e| e.message)?;
    let StrictJsonValue::Object(entries) = val else {
        return Err("not an object".to_owned());
    };
    let mut sig_hex = None;
    let mut body = Vec::new();
    for (k, v) in entries {
        if k == "signature_hex" {
            if let StrictJsonValue::String(s) = v {
                sig_hex = Some(s);
            }
        } else {
            body.push((k, v));
        }
    }
    let sig_hex = sig_hex.ok_or_else(|| "missing signature_hex".to_owned())?;
    let body_jcs = StrictJsonValue::Object(body).to_jcs_bytes();
    let tag = domain.as_bytes();
    let mut preimage = Vec::with_capacity(8 + tag.len() + body_jcs.len());
    preimage.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    preimage.extend_from_slice(tag);
    preimage.extend_from_slice(&body_jcs);
    verify_signature(&sig_hex, &preimage, vk)
}

fn verify_signature(sig_hex: &str, preimage: &[u8], vk: &VerifyingKey) -> Result<(), String> {
    if sig_hex.len() != 128 {
        return Err(format!("expected 128 hex chars, got {}", sig_hex.len()));
    }
    let mut sig_bytes = [0u8; 64];
    for (i, slot) in sig_bytes.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&sig_hex[2 * i..2 * i + 2], 16)
            .map_err(|e| format!("bad hex: {e}"))?;
    }
    vk.verify_strict(preimage, &Signature::from_bytes(&sig_bytes))
        .map_err(|_| "Ed25519 verify_strict failed".to_owned())
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
}

#[test]
fn sign_collection_receipt_is_registered_in_allowlist() {
    let spec = lookup_command("sign-collection-receipt")
        .expect("sign-collection-receipt must be allowlisted");
    assert_eq!(spec.gate, "GATE-VERIFY-01");
    assert!(!spec.kill_criterion.trim().is_empty());
}

#[test]
fn signing_unsigned_receipt_produces_verifiable_canonical_jcs_and_refuses_wrong_key() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let wrong_sk = SigningKey::from_bytes(&[99u8; 32]);
    let unsigned = sample_unsigned_receipt_json();

    let signed = sign_unsigned_receipt_bytes(unsigned.as_bytes(), &sk)
        .expect("signing unsigned receipt must succeed");
    verify_signed_receipt_bytes(&signed, &sk.verifying_key())
        .expect("signature must verify under matching verifying key");
    assert!(
        verify_signed_receipt_bytes(&signed, &wrong_sk.verifying_key()).is_err(),
        "signature must fail under a different verifying key"
    );

    // Re-signing an already-signed receipt must fail closed (exit 8).
    let err = sign_unsigned_receipt_bytes(&signed, &sk)
        .expect_err("already-signed receipt must be refused");
    assert!(
        err.message().contains("already signed"),
        "{}",
        err.message()
    );
}

/// The three receipts in the verifier's own types: each signature verifies over the domain of its schema (for the two
/// that `fquarry-verify` reads back, over the preimage that it computes), and over no other domain.
#[test]
fn every_receipt_of_the_verifier_is_signed_under_the_domain_of_its_schema() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let vk = sk.verifying_key();
    let digest = blake3_wire_digest(b"cut");

    let stage = make_unsigned_test_standin_receipt(&digest, "GATE-CORE-01", "scope", &digest);
    let raw = serde_json::to_value(&stage).expect("JSON");
    let bytes = sign_unsigned_receipt_bytes(raw.to_string().as_bytes(), &sk).expect("signed");
    let signed: StageReceiptInput = serde_json::from_slice(&bytes).expect("stage receipt");
    let preimage = signed.signing_preimage().expect("preimage");
    verify_signature(&signed.signature_hex, &preimage, &vk).expect("the verifier's preimage");
    assert!(verify_signed_receipt_bytes(&bytes, &vk).is_err());

    let collection = serde_json::json!({
        "schema": COLLECTION_RECEIPT_SCHEMA_V1, "milestone": "M0", "verifier_principal": "fquarry-verifier",
        "build_cut_digest": digest, "roster_digest": digest, "collector_output_stage": digest,
        "stage_records": [], "bootstrap_checks": [], "signature_hex": "",
    });
    let bytes =
        sign_unsigned_receipt_bytes(collection.to_string().as_bytes(), &sk).expect("signed");
    let signed: CollectionReceipt = serde_json::from_slice(&bytes).expect("collection receipt");
    let preimage = signed.signing_preimage().expect("preimage");
    verify_signature(&signed.signature_hex, &preimage, &vk).expect("the verifier's preimage");

    let says = || "made up for this test".to_owned();
    let milestone = MilestoneReceipt {
        schema: MILESTONE_RECEIPT_SCHEMA_V1.into(),
        milestone: MilestoneId::M0,
        build_cut_digest: digest.clone(),
        scope_allowlist_digest: digest.clone(),
        collection_receipt_digest: digest.clone(),
        required_exit_stages: vec![digest.clone()],
        narrowed_stages: Vec::new(),
        delivered_capabilities: DeliveredCapabilityReport {
            statement: CapabilityStatement {
                milestone: MilestoneId::M0,
                person_can: says(),
                agent_can: says(),
                decision_coverage: says(),
                unresolved_inputs: says(),
                runtime_and_inference_cost: says(),
                guarantee_earned: says(),
                acceptance_receipts: says(),
                against_target: says(),
            },
            admitted_capabilities: Vec::new(),
            withheld_or_pending_capabilities: Vec::new(),
        },
        issues_stage_verdicts: false,
        signature_hex: String::new(),
    };
    let unsigned = milestone.canonical_jcs_bytes().expect("JCS");
    let bytes = sign_unsigned_receipt_bytes(&unsigned, &sk).expect("signed");
    verify_under(MILESTONE_RECEIPT_SIGN_DOMAIN, &bytes, &vk).expect("the milestone's domain");
    for other in [COLLECTION_SIGN_DOMAIN, STAGE_RECEIPT_SIGN_DOMAIN] {
        assert!(verify_under(other, &bytes, &vk).is_err(), "{other}");
    }

    // A field too few, a field of the other receipt, and an empty name are refused for a stage receipt too.
    for (field, value) in [
        ("narrow_fallback", None),
        ("milestone", Some("M0")),
        ("producer", Some("")),
    ] {
        let mut changed = raw.clone();
        let fields = changed.as_object_mut().expect("object");
        match value {
            Some(value) => fields.insert(field.to_owned(), value.into()),
            None => fields.remove(field),
        };
        let error = sign_unsigned_receipt_bytes(changed.to_string().as_bytes(), &sk)
            .expect_err("a spoilt stage receipt");
        assert!(error.message().contains(field), "{}", error.message());
    }
}

#[test]
fn signing_refuses_wrong_schema_unknown_field_missing_field_and_non_object() {
    let sk = SigningKey::from_bytes(&[11u8; 32]);

    let wrong_schema = serde_json::json!({
        "schema": "fquarry.wrong.v0",
        "milestone": "M0",
        "verifier_principal": "fquarry-verifier",
        "build_cut_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000001",
        "roster_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000002",
        "collector_output_stage": null,
        "stage_records": [],
        "bootstrap_checks": [],
        "signature_hex": ""
    })
    .to_string();
    assert!(sign_unsigned_receipt_bytes(wrong_schema.as_bytes(), &sk).is_err());

    let extra_field = serde_json::json!({
        "schema": COLLECTION_RECEIPT_SCHEMA_V1,
        "milestone": "M0",
        "verifier_principal": "fquarry-verifier",
        "build_cut_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000001",
        "roster_digest": "blake3:0000000000000000000000000000000000000000000000000000000000000002",
        "collector_output_stage": null,
        "stage_records": [],
        "bootstrap_checks": [],
        "signature_hex": "",
        "injected": true
    })
    .to_string();
    assert!(sign_unsigned_receipt_bytes(extra_field.as_bytes(), &sk).is_err());

    let missing_field = serde_json::json!({
        "schema": COLLECTION_RECEIPT_SCHEMA_V1,
        "milestone": "M0",
        "signature_hex": ""
    })
    .to_string();
    assert!(sign_unsigned_receipt_bytes(missing_field.as_bytes(), &sk).is_err());

    assert!(sign_unsigned_receipt_bytes(b"[]", &sk).is_err());
}

#[cfg(unix)]
#[test]
fn key_file_custody_accepts_0600_and_0400_and_refuses_symlink_swap_bad_mode_and_writable_dir() {
    let tmp = tempfile::tempdir().expect("tempdir");
    set_mode(tmp.path(), 0o700);

    let key_path = tmp.path().join("verifier.key");
    fs::write(&key_path, format!("{}\n", seed_hex(0x2a))).expect("write key");
    set_mode(&key_path, 0o600);

    let sk = load_signing_key(&key_path).expect("0600 owner-only key in 0700 dir must load");
    assert_eq!(sk.to_bytes(), [0x2au8; 32]);

    // 0400 read-only owner key also passes.
    set_mode(&key_path, 0o400);
    let sk_ro = load_signing_key(&key_path).expect("0400 owner-only key in 0700 dir must load");
    assert_eq!(sk_ro.to_bytes(), [0x2au8; 32]);

    // Bad modes: 0644, 0640, 0620, 0700 -> PermissionDenied (exit 7).
    for bad_mode in [0o644, 0o640, 0o620, 0o660, 0o700] {
        set_mode(&key_path, bad_mode);
        let err = load_signing_key(&key_path).expect_err("non-0600/0400 key must be refused");
        assert!(
            matches!(err, KeyLoadError::PermissionDenied(_)),
            "mode {bad_mode:04o}: {err:?}"
        );
        assert_eq!(err.exit_code(), 7);
    }
    set_mode(&key_path, 0o600);

    // Symlink -> PermissionDenied (exit 7).
    let link_path = tmp.path().join("verifier_link.key");
    std::os::unix::fs::symlink(&key_path, &link_path).expect("symlink");
    let err_link = load_signing_key(&link_path).expect_err("symlinked key must be refused");
    assert!(
        matches!(err_link, KeyLoadError::PermissionDenied(ref m) if m.contains("is a symlink")),
        "{err_link:?}"
    );
    assert_eq!(err_link.exit_code(), 7);

    // TOCTOU swap between lstat and open -> PermissionDenied (exit 7).
    let swap_path = tmp.path().join("swap.key");
    fs::write(&swap_path, format!("{}\n", seed_hex(0x3b))).expect("write swap");
    set_mode(&swap_path, 0o600);
    let err_swap = load_signing_key_observed(&key_path, || {
        fs::rename(&swap_path, &key_path).expect("swap key file");
    })
    .expect_err("swapped key file must be refused");
    assert!(
        matches!(err_swap, KeyLoadError::PermissionDenied(ref m) if m.contains("changed between lstat and open")),
        "{err_swap:?}"
    );
    assert_eq!(err_swap.exit_code(), 7);

    // Group-writable parent directory (0770) -> PermissionDenied (exit 7).
    set_mode(tmp.path(), 0o770);
    let err_dir =
        load_signing_key(&key_path).expect_err("group-writable parent dir must be refused");
    assert!(
        matches!(err_dir, KeyLoadError::PermissionDenied(ref m) if m.contains("group- or world-writable")),
        "{err_dir:?}"
    );
    assert_eq!(err_dir.exit_code(), 7);
    set_mode(tmp.path(), 0o700);

    // Malformed key content -> Invalid (exit 8).
    let bad_hex_path = tmp.path().join("bad.key");
    fs::write(&bad_hex_path, "not-64-hex\n").expect("write bad key");
    set_mode(&bad_hex_path, 0o600);
    let err_bad = load_signing_key(&bad_hex_path).expect_err("malformed key must fail");
    assert!(matches!(err_bad, KeyLoadError::Invalid(_)), "{err_bad:?}");
    assert_eq!(err_bad.exit_code(), 8);

    // Missing key -> Io (exit 5).
    let missing = tmp.path().join("does_not_exist.key");
    let err_missing = load_signing_key(&missing).expect_err("missing key must fail");
    assert!(
        matches!(err_missing, KeyLoadError::Io(_)),
        "{err_missing:?}"
    );
    assert_eq!(err_missing.exit_code(), 5);
}

#[cfg(unix)]
#[test]
fn cli_sign_collection_receipt_positive_and_custody_negatives() {
    let bin = env!("CARGO_BIN_EXE_xtask");
    let tmp = tempfile::tempdir().expect("tempdir");
    set_mode(tmp.path(), 0o700);

    let key_path = tmp.path().join("signer.key");
    fs::write(&key_path, format!("{}\n", seed_hex(0x42))).expect("write key");
    set_mode(&key_path, 0o600);

    let unsigned_path = tmp.path().join("unsigned.json");
    fs::write(&unsigned_path, sample_unsigned_receipt_json()).expect("write unsigned");
    let signed_path = tmp.path().join("signed.json");

    // 1. Positive: 0600 key -> exit 0, writes verifiable canonical JCS receipt.
    let ok = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--key",
            key_path.to_str().unwrap(),
            "--input",
            unsigned_path.to_str().unwrap(),
            "--out",
            signed_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
    let signed_bytes = fs::read(&signed_path).expect("read signed");
    let expected_vk = SigningKey::from_bytes(&[0x42u8; 32]).verifying_key();
    verify_signed_receipt_bytes(&signed_bytes, &expected_vk)
        .expect("CLI output must verify under signer key");

    // The output is a new file: a second signature never replaces the first one.
    let kept = b"an earlier receipt";
    fs::write(&signed_path, kept).expect("write earlier receipt");
    let again = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--key",
            key_path.to_str().unwrap(),
            "--input",
            unsigned_path.to_str().unwrap(),
            "--out",
            signed_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(again.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&again.stdout).contains("FQUARRY-REF-235"));
    assert_eq!(fs::read(&signed_path).expect("read earlier"), kept);
    fs::write(&signed_path, &signed_bytes).expect("restore the signed receipt");

    // 2. Custody negative: chmod 0644 -> exit 7.
    set_mode(&key_path, 0o644);
    let bad_mode = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--key",
            key_path.to_str().unwrap(),
            "--input",
            unsigned_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(bad_mode.status.code(), Some(7));
    assert!(String::from_utf8_lossy(&bad_mode.stdout).contains("FQUARRY-REF-301"));
    set_mode(&key_path, 0o600);

    // 3. Custody negative: symlink -> exit 7.
    let link_path = tmp.path().join("link.key");
    std::os::unix::fs::symlink(&key_path, &link_path).expect("symlink");
    let sym = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--key",
            link_path.to_str().unwrap(),
            "--input",
            unsigned_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(sym.status.code(), Some(7));

    // 4. Protocol negative: already-signed receipt -> exit 8.
    let resig = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--key",
            key_path.to_str().unwrap(),
            "--input",
            signed_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(resig.status.code(), Some(8));

    // 5. Usage negative: missing --key -> exit 2 (never 1).
    let usage = Command::new(bin)
        .args([
            "sign-collection-receipt",
            "--input",
            unsigned_path.to_str().unwrap(),
        ])
        .output()
        .expect("run xtask");
    assert_eq!(usage.status.code(), Some(2));
}
