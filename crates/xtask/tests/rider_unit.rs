//! Unit and property tests for BD-019.01 (`GATE-LIC-01`, `FMT-RIDER-1`, `G-LIC-RIDER`,
//! `xtask check-rider`, plan §§38.3–38.10, Appendix F.1 & F.4).
//!
//! All test signatures use keys generated ephemerally inside each test (`is_test_trust_root = true`)
//! and NEVER committed as a trust root. Real dispositions stay `pending_owner_review` with
//! `licensor_permission = None` (`OPEN-LIC-1` fail-closed default).

#![forbid(unsafe_code)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::Command;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_core::data_contract::rider::{
    AccessPath, AccessPlanSpec, ArtifactAllowlistSpec, Digest, EpochRef, FQUARRY_REF_269,
    FQUARRY_REF_269_EXIT, FQUARRY_REF_269_REMEDY, FaFixtureReceiptOutcome, FullCommitPin,
    GateEvaluationMode, HalfOpenInterval, LicenceClassification, OPEN_LIC_1_ID,
    OpenLic1PermissionStatus, PRODUCER_VERDICT_OWNER_SELF_VERIFIED, PRODUCER_VERDICT_TEST_ONLY,
    PermissionReceiptRef, PrincipalId, ResolvedClosureManifest, ResolvedLicenseTarget,
    ReviewSignatureCheck, RiderDisposition, RiderRefusalReason, RiderStatusPayload,
    RiderStatusQuery, SUITE_RIDER_LICENSE_BLAKE3, SUITE_RIDER_LICENSE_BYTE_LEN,
    SUITE_RIDER_LICENSE_SHA256, SignatureReceiptRef, SignatureStatus, SingleFieldMutationKind,
    TargetIdentityKind, TargetResolutionInput, TrustRootClass, TrustedReviewIdentity,
    WorkflowExecutionRequest, WorkflowRef, apply_single_field_mutation,
    build_rider_status_envelope, classify_license_bytes, evaluate_g_lic_rider,
    evaluate_g_lic_rider_with_mode, is_restricted_party_principal,
    recheck_fa_fixture_workflow_with_mode,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{ExitCode, decode_envelope_strict};
use fquarry_wire::steplog::blake3_digest;
use proptest::prelude::*;
use tempfile::TempDir;
use xtask::rider::{
    DEFAULT_M0_EVAL_UTC, EphemeralTestSigner, compute_license_sha256, cross_check_stack_lock,
    evaluate_workflow_by_name, is_known_f1_control_id, load_rider_registry_file,
    load_trusted_review_identity, naive_spdx_only_classification, owner_review_identity,
    parse_rider_registry_toml, resolve_and_verify_registry,
    resolve_and_verify_registry_with_sources, resolve_target_from_source_dir, run_all_f1_controls,
    run_cli, sign_registry, verify_disposition_signature, verify_disposition_signature_for_mode,
    verify_gate_lic_01_bundle, write_gate_lic_01_bundle, write_gate_lic_01_bundle_with_trust,
};
use xtask::stack_use::parse_and_validate_stack_lock;

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_fixed_hex<const N: usize>(hex: &str) -> [u8; N] {
    assert_eq!(hex.len(), N * 2, "expected {} hex chars", N * 2);
    let mut out = [0u8; N];
    let bytes = hex.as_bytes();
    for i in 0..N {
        let hi = match bytes[2 * i] {
            b'0'..=b'9' => bytes[2 * i] - b'0',
            b'a'..=b'f' => bytes[2 * i] - b'a' + 10,
            other => panic!("invalid hex byte 0x{other:02x}"),
        };
        let lo = match bytes[2 * i + 1] {
            b'0'..=b'9' => bytes[2 * i + 1] - b'0',
            b'a'..=b'f' => bytes[2 * i + 1] - b'a' + 10,
            other => panic!("invalid hex byte 0x{other:02x}"),
        };
        out[i] = (hi << 4) | lo;
    }
    out
}

/// Test-only helper signing an in-memory `RiderDisposition` under the Owner domain tag
/// (`RIDER_SIGNING_DOMAIN_TAG`) with a non-ephemeral fixture key ID (never committed, never used
/// on real repository dispositions).
fn sign_with_owner_fixture_key(
    seed_byte: u8,
    key_id: &str,
    disp: &RiderDisposition,
) -> (TrustedReviewIdentity, RiderDisposition) {
    let signing_key = SigningKey::from_bytes(&[seed_byte; 32]);
    let vk = signing_key.verifying_key();
    let trust = TrustedReviewIdentity {
        key_id: key_id.to_string(),
        algorithm: "ed25519".to_string(),
        public_key_hex: encode_lower_hex(vk.as_bytes()),
        is_test_trust_root: false,
    };
    let preimage = disp
        .canonical_signing_preimage_for_trust_class(TrustRootClass::Owner)
        .expect("owner preimage");
    let sig: Signature = signing_key.sign(&preimage);
    let mut signed = disp.clone();
    signed.review_signature = SignatureReceiptRef {
        status: SignatureStatus::Signed,
        key_id: key_id.to_string(),
        algorithm: "ed25519".to_string(),
        signature_hex: encode_lower_hex(&sig.to_bytes()),
    };
    (trust, signed)
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("repo root")
        .to_path_buf()
}

fn real_license_bytes() -> Vec<u8> {
    fs::read(repo_root().join("LICENSE")).expect("read repo LICENSE")
}

fn make_admitted_pair(
    license_bytes: &[u8],
    signer: &EphemeralTestSigner,
) -> (WorkflowExecutionRequest, RiderDisposition) {
    let sha256 = compute_license_sha256(license_bytes);
    let target = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "asupersync",
            component: "asupersync",
            closure: "main",
            posture: "Consume",
            pin_commit: "d6364ac476b51b5dea9abeb10d7897d96ac8fba3",
            identity_kind: TargetIdentityKind::ReleaseTag,
            release_tag: Some("v0.7.0"),
            source_locator: "registry+https://github.com/rust-lang/crates.io-index#asupersync",
            manifest_spdx_claim: Some("LicenseRef-MIT-OpenAI-Anthropic-Rider"),
        },
        license_bytes,
        sha256,
    )
    .expect("resolve target");

    let workflow = WorkflowRef("m0.local_deterministic_eval".to_string());
    let closure_manifest = ResolvedClosureManifest {
        workflow: workflow.clone(),
        closure: "main".to_string(),
        targets: vec![target],
    };
    let manifest_digest = closure_manifest
        .canonical_digest()
        .expect("manifest digest");
    let access_plan_spec = AccessPlanSpec {
        access_path: AccessPath::LocalOwnerDeterministic,
        external_harness_access: false,
        network_egress: "none".to_string(),
    };
    let access_digest = access_plan_spec.canonical_digest().expect("access digest");
    let artifact_allowlist_spec = ArtifactAllowlistSpec {
        artifacts: vec![
            "gym/baseline-a.scores".to_string(),
            "gym/baseline-b.scores".to_string(),
            "gym/baseline-c.scores".to_string(),
        ],
    };
    let allowlist_digest = artifact_allowlist_spec
        .canonical_digest()
        .expect("allowlist digest");

    let actors = vec![
        PrincipalId("owner:local-eval-alpha".to_string()),
        PrincipalId("owner:local-eval-beta".to_string()),
    ];
    let beneficiaries = vec![
        PrincipalId("owner:internal-research".to_string()),
        PrincipalId("owner:internal-verification".to_string()),
    ];
    let validity = HalfOpenInterval::new(1_795_910_400, 1_827_446_400).expect("validity");
    let epoch = EpochRef("m0-epoch-0001".to_string());

    let unsigned = RiderDisposition {
        workflow: workflow.clone(),
        resolved_dependency_manifest: manifest_digest,
        actors: actors.clone(),
        beneficiaries: beneficiaries.clone(),
        access_plan: access_digest,
        artifact_allowlist: allowlist_digest,
        validity,
        revocation_epoch: epoch.clone(),
        licensor_permission: None,
        review_signature: SignatureReceiptRef {
            status: SignatureStatus::PendingOwnerReview,
            key_id: "pending".to_string(),
            algorithm: "ed25519".to_string(),
            signature_hex: String::new(),
        },
    };
    let signed = signer.sign_disposition(&unsigned).expect("sign fixture");
    let req = WorkflowExecutionRequest {
        workflow,
        closure_manifest,
        actors,
        beneficiaries,
        access_plan_spec,
        artifact_allowlist_spec,
        current_utc: DEFAULT_M0_EVAL_UTC,
        current_revocation_epoch: epoch,
        has_empty_distribution_targets: false,
    };
    (req, signed)
}

#[test]
fn test_rider_disposition_encode_decode_and_strict_toml_registry() {
    let root = repo_root();
    let reg_path = root.join("registries/rider_dispositions.toml");
    let reg = load_rider_registry_file(&reg_path).expect("load real rider_dispositions.toml");
    assert_eq!(reg.schema_version, "FMT-RIDER-1");
    assert_eq!(reg.milestone, "M0");
    assert_eq!(reg.open_lic_1_status, "unresolved_fail_closed");
    assert_eq!(reg.targets.len(), 13);
    assert_eq!(reg.dispositions.len(), 6);

    // No licensor permission is made up. A row is pending without a signature, or its signature verifies under the
    // committed identity of the owner.
    let trust = fs::read(root.join("registries/rider_trust.json")).expect("read trust file");
    let owner = owner_review_identity(&trust).expect("decode trust file");
    for row in &reg.dispositions {
        assert!(row.licensor_permission.is_none());
        let disp = row.to_disposition();
        match row.review_signature.status {
            SignatureStatus::PendingOwnerReview => {
                assert!(row.review_signature.signature_hex.is_empty());
            }
            SignatureStatus::Signed => {
                let check = verify_disposition_signature_for_mode(
                    &disp,
                    owner.as_ref(),
                    GateEvaluationMode::ProductionOwnerOnly,
                );
                assert!(
                    matches!(check, ReviewSignatureCheck::Verified { .. }),
                    "{check:?}"
                );
            }
        }

        let json_bytes = disp.to_canonical_json_bytes().expect("encode JCS");
        let decoded = RiderDisposition::from_strict_json_bytes(&json_bytes).expect("decode JCS");
        assert_eq!(decoded, disp);
    }

    // Strict JSON refuses unknown fields.
    let first_bytes = reg.dispositions[0]
        .to_disposition()
        .to_canonical_json_bytes()
        .expect("encode first");
    let mut bad_json: serde_json::Value = serde_json::from_slice(&first_bytes).expect("json");
    bad_json["unexpected_extra_field"] = serde_json::Value::Bool(true);
    let err_json =
        RiderDisposition::from_strict_json_bytes(&serde_json::to_vec(&bad_json).unwrap())
            .expect_err("unknown JSON field must be refused");
    assert_eq!(err_json.code, FQUARRY_REF_269);
    assert_eq!(err_json.exit_code, FQUARRY_REF_269_EXIT);

    // Strict TOML refuses unknown fields in `registries/rider_dispositions.toml`.
    let raw_toml = fs::read_to_string(&reg_path).expect("read toml");
    let mutated_toml = format!("{raw_toml}\nunexpected_registry_key = \"reject-me\"\n");
    let err_toml =
        parse_rider_registry_toml(&mutated_toml).expect_err("unknown TOML field must be refused");
    assert_eq!(err_toml.code, FQUARRY_REF_269);
    assert_eq!(err_toml.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_toml.reason, RiderRefusalReason::SchemaOrDecodeError);

    // Tampering classification on a rider-digest target from `mit_with_openai_anthropic_rider`
    // to `permissive_no_rider` must be refused before any workflow evaluation.
    let spoofed_cls = raw_toml.replacen(
        "classification = \"mit_with_openai_anthropic_rider\"",
        "classification = \"permissive_no_rider\"",
        1,
    );
    assert_ne!(
        spoofed_cls, raw_toml,
        "replacen must actually mutate a target classification line"
    );
    let err_cls = parse_rider_registry_toml(&spoofed_cls)
        .expect_err("spoofing classification on rider-digest target must be refused");
    assert_eq!(err_cls.code, FQUARRY_REF_269);
    assert_eq!(err_cls.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_cls.reason,
        RiderRefusalReason::DependencyManifestMismatch
    );

    // Mutating `open_lic_1_status` away from `unresolved_fail_closed` MUST be refused.
    let spoofed_status = raw_toml.replacen(
        "open_lic_1_status = \"unresolved_fail_closed\"",
        "open_lic_1_status = \"resolved_approved\"",
        1,
    );
    assert_ne!(spoofed_status, raw_toml);
    let err_status = parse_rider_registry_toml(&spoofed_status)
        .expect_err("mutating open_lic_1_status to resolved_approved must be refused");
    assert_eq!(err_status.code, FQUARRY_REF_269);
    assert_eq!(err_status.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_status.reason, RiderRefusalReason::SchemaOrDecodeError);
}

#[test]
fn the_closure_of_a_row_holds_the_targets_that_its_keys_name_and_no_unknown_key() {
    let path = repo_root().join("registries/rider_dispositions.toml");
    let reg = load_rider_registry_file(&path).expect("load real registry");
    for row in &reg.dispositions {
        let closure = reg.build_closure_manifest(row).expect("closure");
        assert!(
            closure
                .targets
                .iter()
                .map(|t| &t.target_key)
                .eq(&row.target_keys)
        );
        assert_eq!(
            (&closure.workflow, &closure.closure),
            (&row.workflow, &row.closure)
        );

        let mut other = row.clone();
        other.target_keys.push("not-in-the-registry".to_string());
        let refused = reg.build_closure_manifest(&other).expect_err("unknown key");
        assert_eq!(
            refused.reason,
            RiderRefusalReason::DependencyManifestMismatch
        );
        assert!(refused.message.contains("`not-in-the-registry`"));
    }
}

#[test]
fn test_license_digest_known_answer_and_crlf_trailing_newline_variants() {
    // Independent hardcoded FIPS 180-4 SHA-256 KATs.
    assert_eq!(
        compute_license_sha256(b"").as_str(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        compute_license_sha256(b"abc").as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // Independent hardcoded BLAKE3 spec KATs.
    assert_eq!(
        blake3_digest(b"").as_str(),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(
        blake3_digest(b"abc").as_str(),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
    );
    // Independent hardcoded RFC 8032 §7.1 Ed25519 Test Vector 1 (+ 1-bit tamper failure).
    let rfc_seed: [u8; 32] =
        decode_fixed_hex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let rfc_expected_pk: [u8; 32] =
        decode_fixed_hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let rfc_expected_sig: [u8; 64] = decode_fixed_hex(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
         5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    );
    let rfc_sk = SigningKey::from_bytes(&rfc_seed);
    let rfc_vk = VerifyingKey::from_bytes(&rfc_expected_pk).expect("valid RFC 8032 pk");
    assert_eq!(rfc_sk.verifying_key().as_bytes(), &rfc_expected_pk);
    let rfc_sig = rfc_sk.sign(b"");
    assert_eq!(rfc_sig.to_bytes(), rfc_expected_sig);
    rfc_vk
        .verify_strict(b"", &rfc_sig)
        .expect("RFC 8032 vector 1 verifies");
    let mut bad_rfc_sig_bytes = rfc_expected_sig;
    bad_rfc_sig_bytes[0] ^= 0x01;
    let bad_rfc_sig = Signature::from_bytes(&bad_rfc_sig_bytes);
    let _ = rfc_vk
        .verify_strict(b"", &bad_rfc_sig)
        .expect_err("1-bit tampered RFC 8032 signature must fail verify_strict");

    // Independent hardcoded App. F.1 pinned root LICENSE KAT (never constant-to-constant).
    let bytes = real_license_bytes();
    assert_eq!(bytes.len() as u64, 3939);
    assert_eq!(SUITE_RIDER_LICENSE_BYTE_LEN, 3939);

    let sha256 = compute_license_sha256(&bytes);
    let blake3 = blake3_digest(&bytes);
    assert_eq!(
        sha256.as_str(),
        "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"
    );
    assert_eq!(
        blake3.as_str(),
        "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
    );
    assert_eq!(sha256.as_str(), SUITE_RIDER_LICENSE_SHA256);
    assert_eq!(blake3.as_str(), SUITE_RIDER_LICENSE_BLAKE3);
    assert_eq!(
        classify_license_bytes(&bytes, &sha256, &blake3),
        LicenceClassification::MitWithOpenAiAnthropicRider
    );

    // CRLF variant produces distinct SHA-256 and BLAKE3 digests and is NOT classified permissive.
    let mut crlf = Vec::with_capacity(bytes.len() + 128);
    for &b in &bytes {
        if b == b'\n' {
            crlf.push(b'\r');
        }
        crlf.push(b);
    }
    let crlf_sha = compute_license_sha256(&crlf);
    let crlf_b3 = blake3_digest(&crlf);
    assert_ne!(crlf_sha, sha256);
    assert_ne!(crlf_b3, blake3);
    assert_eq!(
        classify_license_bytes(&crlf, &crlf_sha, &crlf_b3),
        LicenceClassification::UnknownOrModifiedLicenseBytes
    );

    // Trailing-newline variant produces distinct digests and never degrades to permissive.
    let mut trailing = bytes.clone();
    trailing.push(b'\n');
    let trail_sha = compute_license_sha256(&trailing);
    let trail_b3 = blake3_digest(&trailing);
    assert_ne!(trail_sha, sha256);
    assert_ne!(trail_b3, blake3);
    assert_ne!(trail_sha, crlf_sha);
    assert_eq!(
        classify_license_bytes(&trailing, &trail_sha, &trail_b3),
        LicenceClassification::UnknownOrModifiedLicenseBytes
    );
}

#[test]
fn test_closure_resolution_uses_resolved_license_bytes_over_spdx_e261_e579() {
    let bytes = real_license_bytes();
    let tmp = TempDir::new().expect("tempdir");

    // Fixture 1: frankenscipy pattern (E579) — Cargo.toml says `license = "MIT"` over rider LICENSE.
    let fsci_dir = tmp.path().join("frankenscipy");
    fs::create_dir_all(&fsci_dir).expect("mkdir fsci");
    fs::write(
        fsci_dir.join("Cargo.toml"),
        "[package]\nname = \"frankenscipy\"\nversion = \"0.5.1\"\nlicense = \"MIT\"\n",
    )
    .expect("write fsci Cargo.toml");
    fs::write(fsci_dir.join("LICENSE"), &bytes).expect("write fsci LICENSE");

    // Fixture 2: franken_mining pattern (E261) — Cargo.toml says `license = "MIT"` over rider LICENSE.
    let fmin_dir = tmp.path().join("franken_mining");
    fs::create_dir_all(&fmin_dir).expect("mkdir fmin");
    fs::write(
        fmin_dir.join("Cargo.toml"),
        "[workspace.package]\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
    )
    .expect("write fmin Cargo.toml");
    fs::write(fmin_dir.join("LICENSE"), &bytes).expect("write fmin LICENSE");

    let resolved_fsci = resolve_target_from_source_dir(
        &TargetResolutionInput {
            target_key: "frankenscipy_oracle",
            component: "frankenscipy",
            closure: "oracle",
            posture: "Oracle",
            pin_commit: "3056a0dbf7649af593e1787547837eae1bd00edd",
            identity_kind: TargetIdentityKind::ReleaseTag,
            release_tag: Some("v0.5.1"),
            source_locator: "https://github.com/Dicklesworthstone/frankenscipy.git",
            manifest_spdx_claim: None,
        },
        &fsci_dir,
    )
    .expect("resolve fsci");

    let resolved_fmin = resolve_target_from_source_dir(
        &TargetResolutionInput {
            target_key: "franken_mining_lift",
            component: "franken_mining",
            closure: "main",
            posture: "Lift",
            pin_commit: "f3134cb295a874e7118b36f50a57fecc2605e91e",
            identity_kind: TargetIdentityKind::InspectedHead,
            release_tag: None,
            source_locator: "https://github.com/Dicklesworthstone/franken_mining.git",
            manifest_spdx_claim: None,
        },
        &fmin_dir,
    )
    .expect("resolve fmin");

    // Both record untrusted Cargo.toml SPDX = "MIT" while classifying strictly from LICENSE bytes.
    assert_eq!(resolved_fsci.manifest_spdx_claim.as_deref(), Some("MIT"));
    assert_eq!(resolved_fmin.manifest_spdx_claim.as_deref(), Some("MIT"));
    assert_eq!(
        resolved_fsci.classification,
        LicenceClassification::MitWithOpenAiAnthropicRider
    );
    assert_eq!(
        resolved_fmin.classification,
        LicenceClassification::MitWithOpenAiAnthropicRider
    );
    assert_eq!(
        resolved_fsci.license_sha256.as_str(),
        SUITE_RIDER_LICENSE_SHA256
    );
    assert_eq!(
        resolved_fmin.license_sha256.as_str(),
        SUITE_RIDER_LICENSE_SHA256
    );

    // Negative control: a gate trusting SPDX misclassifies both as PermissiveNoRider.
    assert_eq!(
        naive_spdx_only_classification(resolved_fsci.manifest_spdx_claim.as_deref()),
        LicenceClassification::PermissiveNoRider
    );
    assert_eq!(
        naive_spdx_only_classification(resolved_fmin.manifest_spdx_claim.as_deref()),
        LicenceClassification::PermissiveNoRider
    );

    // Cross-check the real repository registry against real LICENSE and franken-stack.lock.
    let root = repo_root();
    let reg_path = root.join("registries/rider_dispositions.toml");
    let lock_path = root.join("franken-stack.lock");
    let report = resolve_and_verify_registry(&reg_path, &root.join("LICENSE"), Some(&lock_path))
        .expect("resolve_and_verify_registry");
    assert!(report.stack_lock_cross_checked);
    assert_eq!(report.resolution_mode, "pinned_suite_license_reference");
    assert_eq!(report.target_resolutions.len(), 13);
    assert_eq!(
        report.resolved_license_sha256.as_str(),
        "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"
    );
    assert_eq!(report.target_count, 13);
    assert_eq!(report.workflow_count, 6);

    // Per-target source-dir resolution via `resolve_and_verify_registry_with_sources` (exercises
    // `resolve_target_from_source_dir` for all 13 targets, including spoofed `license = "MIT"`).
    let sources_root = tmp.path().join("all_targets");
    let reg = load_rider_registry_file(&reg_path).expect("load real registry");
    for t in &reg.targets {
        let dir = sources_root.join(&t.target_key);
        fs::create_dir_all(&dir).expect("mkdir target");
        fs::write(dir.join("LICENSE"), &bytes).expect("write target LICENSE");
        if t.target_key == "frankenscipy_oracle" || t.target_key == "franken_mining_lift" {
            fs::write(
                dir.join("Cargo.toml"),
                format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
                    t.component
                ),
            )
            .expect("write spoofed Cargo.toml");
        }
    }
    let per_target_report = resolve_and_verify_registry_with_sources(
        &reg_path,
        &root.join("LICENSE"),
        Some(&lock_path),
        Some(&sources_root),
    )
    .expect("per-target resolve must succeed over valid 13 target dirs");
    assert_eq!(per_target_report.resolution_mode, "per_target_source_dir");
    assert_eq!(per_target_report.target_resolutions.len(), 13);
    let fsci_res = per_target_report
        .target_resolutions
        .iter()
        .find(|r| r.target_key == "frankenscipy_oracle")
        .expect("frankenscipy_oracle resolution");
    assert_eq!(fsci_res.observed_cargo_spdx.as_deref(), Some("MIT"));
    assert_eq!(
        fsci_res.classification,
        LicenceClassification::MitWithOpenAiAnthropicRider
    );

    // Flipping 1 byte of ONE target's LICENSE under `--target-sources-dir` refuses FQUARRY-REF-269.
    let mut bad_bytes = bytes.clone();
    bad_bytes[0] ^= 0x01;
    fs::write(
        sources_root.join("frankenscipy_oracle").join("LICENSE"),
        &bad_bytes,
    )
    .expect("tamper target LICENSE");
    let err_tampered_target = resolve_and_verify_registry_with_sources(
        &reg_path,
        &root.join("LICENSE"),
        Some(&lock_path),
        Some(&sources_root),
    )
    .expect_err("1-byte tampered per-target LICENSE must refuse");
    assert_eq!(err_tampered_target.code, FQUARRY_REF_269);
    assert_eq!(err_tampered_target.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_tampered_target.reason,
        RiderRefusalReason::DependencyManifestMismatch
    );

    // Missing target dir under `--target-sources-dir` refuses LicenseBytesMissingOrUnreadable.
    let missing_sources = tmp.path().join("missing_targets");
    fs::create_dir_all(&missing_sources).expect("mkdir empty sources");
    let err_missing_target = resolve_and_verify_registry_with_sources(
        &reg_path,
        &root.join("LICENSE"),
        Some(&lock_path),
        Some(&missing_sources),
    )
    .expect_err("missing per-target LICENSE must refuse");
    assert_eq!(err_missing_target.code, FQUARRY_REF_269);
    assert_eq!(err_missing_target.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_missing_target.reason,
        RiderRefusalReason::LicenseBytesMissingOrUnreadable
    );

    // `cross_check_stack_lock` planted negatives:
    // (1) Deleting `franken-kernel` (shares commit d6364ac4... with `asupersync`) MUST fail!
    // (2) Deleting `frankensim_data` (shares commit 1db0c116... with `frankensim_lift`) MUST fail!
    // (3) Modifying `licence_digest` by 1 digit in any row of `franken-stack.lock` MUST fail, the
    //     permissively licensed rows included!
    let raw_lock = fs::read_to_string(&lock_path).expect("read franken-stack.lock");
    let lock = parse_and_validate_stack_lock(&raw_lock).expect("valid franken-stack.lock");
    cross_check_stack_lock(&reg, &lock).expect("unmodified lock cross-checks cleanly");

    for drop_key in ["franken-kernel", "frankensim_data"] {
        let mut reg_dropped = reg.clone();
        reg_dropped.targets.retain(|t| t.target_key != drop_key);
        let err_drop = cross_check_stack_lock(&reg_dropped, &lock)
            .expect_err("dropping a target sharing a commit SHA must fail cross_check_stack_lock");
        assert_eq!(err_drop.code, FQUARRY_REF_269);
        assert_eq!(err_drop.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(
            err_drop.reason,
            RiderRefusalReason::DependencyManifestMismatch
        );
    }

    for index in 0..lock.records.len() {
        let mut mutated_lock = lock.clone();
        let record = &mut mutated_lock.records[index];
        let digest = record.licence_digest.to_hex();
        let first = if digest.starts_with('0') { '1' } else { '0' };
        record.licence_digest =
            xtask::canonical::Digest::parse_hex(&format!("{first}{}", &digest[1..]))
                .expect("mutated hex digest");
        let locator = record.pin.locator.0.clone();
        let err_lock_digest = cross_check_stack_lock(&reg, &mutated_lock)
            .expect_err("a changed licence_digest must fail closed in every row");
        assert_eq!(err_lock_digest.code, FQUARRY_REF_269, "{locator}");
        assert_eq!(err_lock_digest.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(
            err_lock_digest.reason,
            RiderRefusalReason::DependencyManifestMismatch
        );
    }
}

#[test]
fn test_release_tag_vs_inspected_head_distinct_and_short_commits_refused() {
    let bytes = real_license_bytes();
    let sha = compute_license_sha256(&bytes);

    let tag_target = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "frankensqlite_tag",
            component: "frankensqlite",
            closure: "ingest",
            posture: "Consume",
            pin_commit: "545c4ebfd84a3105f634f6ddeac1df51d03381a0",
            identity_kind: TargetIdentityKind::ReleaseTag,
            release_tag: Some("v0.5.1"),
            source_locator: "registry+https://github.com/rust-lang/crates.io-index#fsqlite",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha.clone(),
    )
    .expect("tag target");

    let head_target = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "frankensqlite_head",
            component: "frankensqlite",
            closure: "ingest",
            posture: "Consume",
            pin_commit: "17176dfe40000000000000000000000000000000",
            identity_kind: TargetIdentityKind::InspectedHead,
            release_tag: None,
            source_locator: "https://github.com/Dicklesworthstone/frankensqlite.git",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha,
    )
    .expect("head target");

    assert_eq!(tag_target.license_sha256, head_target.license_sha256);
    let m_tag = ResolvedClosureManifest {
        workflow: WorkflowRef("m0.ingest_closure".to_string()),
        closure: "ingest".to_string(),
        targets: vec![tag_target],
    }
    .canonical_digest()
    .expect("tag manifest");
    let m_head = ResolvedClosureManifest {
        workflow: WorkflowRef("m0.ingest_closure".to_string()),
        closure: "ingest".to_string(),
        targets: vec![head_target],
    }
    .canonical_digest()
    .expect("head manifest");
    assert_ne!(m_tag, m_head);

    // Every App. F.1 short commit prefix (8, 9, 10 hex) + HEAD must refuse FQUARRY-REF-269 (exit 7).
    let signer = EphemeralTestSigner::generate("short-commits");
    let trust = signer.trusted_identity();
    let (base_req, base_disp) = make_admitted_pair(&bytes, &signer);
    let base_sig = verify_disposition_signature(&base_disp, Some(&trust));
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    for short in ["16d42659c", "f3134cb2", "1db0c11699", "455fd0fd", "HEAD"] {
        let parse_err = FullCommitPin::parse(short).expect_err("short commit must refuse");
        assert_eq!(parse_err.code, FQUARRY_REF_269);
        assert_eq!(parse_err.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(
            parse_err.reason,
            RiderRefusalReason::ShortCommitPrefixRefused
        );

        let mut req = base_req.clone();
        req.closure_manifest.targets[0].pin_commit = short.to_string();
        let gate_err = evaluate_g_lic_rider_with_mode(
            &req,
            &base_disp,
            &base_sig,
            &perm,
            GateEvaluationMode::EphemeralTestOnly,
        )
        .expect_err("G-LIC-RIDER must refuse short commit prefix");
        assert_eq!(gate_err.code, FQUARRY_REF_269);
        assert_eq!(gate_err.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(
            gate_err.reason,
            RiderRefusalReason::ShortCommitPrefixRefused
        );
    }
}

#[test]
fn test_signature_verification_trusted_untrusted_tampered_and_owner_absent_pending() {
    let bytes = real_license_bytes();
    let signer = EphemeralTestSigner::generate("trusted-unit-test");
    let trust = signer.trusted_identity();
    assert!(trust.is_test_trust_root);
    let (req, signed) = make_admitted_pair(&bytes, &signer);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    // 1. Valid signature against test trust root REFUSES in default ProductionOwnerOnly mode
    //    and ADMITS only under explicit EphemeralTestOnly mode as non-production test receipt.
    let sig_ok = verify_disposition_signature(&signed, Some(&trust));
    assert!(matches!(
        sig_ok,
        ReviewSignatureCheck::Verified {
            trust_class: TrustRootClass::EphemeralTestOnly,
            ..
        }
    ));
    let err_prod = evaluate_g_lic_rider(&req, &signed, &sig_ok, &perm)
        .expect_err("default production gate MUST refuse EphemeralTestOnly trust root");
    assert_eq!(err_prod.code, FQUARRY_REF_269);
    assert_eq!(err_prod.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_prod.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    let receipt = evaluate_g_lic_rider_with_mode(
        &req,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect("valid signed fixture admits under explicit EphemeralTestOnly mode");
    assert_eq!(receipt.trust_class, TrustRootClass::EphemeralTestOnly);
    assert!(!receipt.eligible_for_production_evidence);
    assert_eq!(receipt.producer_verdict, PRODUCER_VERDICT_TEST_ONLY);
    receipt.verify_integrity().expect("receipt digest valid");
    let err_req_prod = receipt
        .require_production_evidence()
        .expect_err("ephemeral test receipt must refuse require_production_evidence");
    assert_eq!(err_req_prod.code, FQUARRY_REF_269);
    assert_eq!(err_req_prod.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_req_prod.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 2. No owner trust root configured -> UnsignedOrPending -> refuses fail-closed!
    let sig_none = verify_disposition_signature(&signed, None);
    assert_eq!(sig_none, ReviewSignatureCheck::UnsignedOrPending);
    let err_no_trust = evaluate_g_lic_rider(&req, &signed, &sig_none, &perm)
        .expect_err("absent owner trust root must fail closed");
    assert_eq!(err_no_trust.code, FQUARRY_REF_269);
    assert_eq!(err_no_trust.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_no_trust.reason,
        RiderRefusalReason::PendingOwnerReviewSignature
    );

    // 3. Different Ed25519 key (untrusted key_id) -> UntrustedReviewKey.
    let rogue_signer = EphemeralTestSigner::generate("rogue-untrusted-key");
    let rogue_signed = rogue_signer
        .sign_disposition(&signed)
        .expect("sign with rogue key");
    let sig_untrusted = verify_disposition_signature(&rogue_signed, Some(&trust));
    let err_untrusted = evaluate_g_lic_rider_with_mode(
        &req,
        &rogue_signed,
        &sig_untrusted,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("untrusted key must refuse");
    assert_eq!(err_untrusted.code, FQUARRY_REF_269);
    assert_eq!(err_untrusted.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_untrusted.reason, RiderRefusalReason::UntrustedReviewKey);

    // 4. Rogue Ed25519 key spoofing trusted key_id -> InvalidReviewSignature.
    let mut spoofed_key_id = rogue_signed;
    spoofed_key_id.review_signature.key_id = trust.key_id.clone();
    let sig_spoof = verify_disposition_signature(&spoofed_key_id, Some(&trust));
    let err_spoof = evaluate_g_lic_rider_with_mode(
        &req,
        &spoofed_key_id,
        &sig_spoof,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("wrong Ed25519 key under trusted key_id must refuse");
    assert_eq!(err_spoof.code, FQUARRY_REF_269);
    assert_eq!(err_spoof.reason, RiderRefusalReason::InvalidReviewSignature);

    // 5. Real unsigned disposition in `registries/rider_dispositions.toml` refuses fail-closed.
    let root = repo_root();
    let reg = load_rider_registry_file(&root.join("registries/rider_dispositions.toml"))
        .expect("load registry");
    let err_pending =
        evaluate_workflow_by_name(&reg, "m0.main_build", DEFAULT_M0_EVAL_UTC, None, false)
            .expect_err("unsigned real disposition must refuse fail-closed");
    assert_eq!(err_pending.code, FQUARRY_REF_269);
    assert_eq!(err_pending.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_pending.reason,
        RiderRefusalReason::PendingOwnerReviewSignature
    );
}

#[test]
fn test_planted_negatives_test_trust_root_refused_in_production_and_cli_trust_root() {
    let root = repo_root();
    let reg_path = root.join("registries/rider_dispositions.toml");
    let reg = load_rider_registry_file(&reg_path).expect("load real registry");
    let bytes = real_license_bytes();

    // Runtime-generated ephemeral keypair marked `is_test_trust_root = true`.
    let signer = EphemeralTestSigner::generate("planted-neg-trust-root");
    let test_trust = signer.trusted_identity();
    assert!(test_trust.is_test_trust_root);
    assert_eq!(test_trust.trust_class(), TrustRootClass::EphemeralTestOnly);

    // Write `test_trust` to a temp JSON file as a simulated `--trust-root` file.
    let tmp = TempDir::new().expect("tempdir");
    let trust_file = tmp.path().join("test_trust_root.json");
    fs::write(
        &trust_file,
        serde_json::to_vec_pretty(&test_trust).expect("serialize trust root"),
    )
    .expect("write trust root file");

    // Planted negative (3a): `load_trusted_review_identity` refuses `is_test_trust_root = true`,
    // `ephemeral-test-only:*` key IDs with `is_test_trust_root = false`, AND duplicate JSON keys.
    let err_load = load_trusted_review_identity(&trust_file)
        .expect_err("loading --trust-root with is_test_trust_root=true MUST refuse");
    assert_eq!(err_load.code, FQUARRY_REF_269);
    assert_eq!(err_load.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_load.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    let flipped_flag_file = tmp.path().join("flipped_flag_trust_root.json");
    let flipped_identity = TrustedReviewIdentity {
        is_test_trust_root: false,
        ..test_trust.clone()
    };
    fs::write(
        &flipped_flag_file,
        serde_json::to_vec_pretty(&flipped_identity).expect("serialize flipped trust root"),
    )
    .expect("write flipped trust root");
    let err_flipped_load = load_trusted_review_identity(&flipped_flag_file)
        .expect_err("ephemeral-test-only:* key_id MUST refuse even if is_test_trust_root=false");
    assert_eq!(err_flipped_load.code, FQUARRY_REF_269);
    assert_eq!(err_flipped_load.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_flipped_load.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    let dup_key_file = tmp.path().join("dup_key_trust_root.json");
    let dup_json = format!(
        r#"{{"key_id":"owner-dup-key","algorithm":"ed25519","public_key_hex":"{}","is_test_trust_root":true,"is_test_trust_root":false}}"#,
        test_trust.public_key_hex
    );
    fs::write(&dup_key_file, dup_json).expect("write duplicate-key trust root");
    let err_dup_load = load_trusted_review_identity(&dup_key_file)
        .expect_err("duplicate JSON keys in --trust-root MUST be refused by from_strict_json");
    assert_eq!(err_dup_load.code, FQUARRY_REF_269);
    assert_eq!(err_dup_load.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_dup_load.reason, RiderRefusalReason::SchemaOrDecodeError);

    // Planted negative (3b): `evaluate_workflow_by_name` and `verify_disposition_signature_for_mode`
    // refuse `is_test_trust_root = true` in ProductionOwnerOnly mode.
    let err_eval = evaluate_workflow_by_name(
        &reg,
        "m0.main_build",
        DEFAULT_M0_EVAL_UTC,
        Some(&test_trust),
        false,
    )
    .expect_err("evaluate_workflow_by_name with test trust root MUST refuse");
    assert_eq!(err_eval.code, FQUARRY_REF_269);
    assert_eq!(err_eval.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_eval.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // Planted negatives (3c & 3d): build a temp copy of `registries/rider_dispositions.toml`
    // where `m0.main_build` carries a REAL valid Owner-domain Ed25519 signature so deleting the
    // `is_test_trust_root` check would flip exit 7 to exit 0 (never false-passing on unsigned TOML!).
    let (signed_reg_toml, owner_ok_trust) = sign_registry(
        &fs::read_to_string(&reg_path).expect("read registry toml"),
        &["m0.main_build".to_string()],
        &SigningKey::from_bytes(&[0x77; 32]),
        "owner-temp-planted-negative-key",
    )
    .expect("sign the temp registry");
    let signed_reg_path = tmp.path().join("signed_m0_main_registry.toml");
    fs::write(&signed_reg_path, &signed_reg_toml).expect("write signed temp registry");

    let owner_ok_trust_file = tmp.path().join("owner_ok_trust_root.json");
    fs::write(
        &owner_ok_trust_file,
        serde_json::to_vec_pretty(&owner_ok_trust).expect("serialize owner ok trust"),
    )
    .expect("write owner ok trust");
    let flagged_test_trust_file = tmp.path().join("flagged_test_trust_root.json");
    let flagged_test_trust = TrustedReviewIdentity {
        is_test_trust_root: true,
        ..owner_ok_trust.clone()
    };
    fs::write(
        &flagged_test_trust_file,
        serde_json::to_vec_pretty(&flagged_test_trust).expect("serialize flagged test trust"),
    )
    .expect("write flagged test trust");

    let xtask_bin = env!("CARGO_BIN_EXE_xtask");
    // Positive control on the signed temp registry: with `is_test_trust_root: false`, admit exits 0.
    let ok_out = Command::new(xtask_bin)
        .args([
            "check-rider",
            "admit",
            "--registry",
            &signed_reg_path.display().to_string(),
            "--workflow",
            "m0.main_build",
            "--trust-root",
            &owner_ok_trust_file.display().to_string(),
        ])
        .output()
        .expect("run xtask check-rider admit positive control");
    assert_eq!(
        ok_out.status.code(),
        Some(0),
        "owner-signed temp registry must admit when is_test_trust_root=false: stderr={}",
        String::from_utf8_lossy(&ok_out.stderr)
    );

    // Planted negative (3c): exact same signed temp registry + key, flipped to `is_test_trust_root: true`
    // MUST exit 7 with exact `reason == "test_trust_root_refused_in_production_mode"`.
    let admit_out = Command::new(xtask_bin)
        .args([
            "check-rider",
            "admit",
            "--registry",
            &signed_reg_path.display().to_string(),
            "--workflow",
            "m0.main_build",
            "--trust-root",
            &flagged_test_trust_file.display().to_string(),
        ])
        .output()
        .expect("run xtask check-rider admit planted negative");
    assert_eq!(
        admit_out.status.code(),
        Some(i32::from(FQUARRY_REF_269_EXIT))
    );
    let admit_json: serde_json::Value =
        serde_json::from_slice(&admit_out.stdout).expect("parse admit refusal json");
    assert_eq!(admit_json["refusal_code"], FQUARRY_REF_269);
    assert_eq!(
        admit_json["reason"],
        "test_trust_root_refused_in_production_mode"
    );

    // Planted negative (3d): CLI `rider-status --trust-root <test_root.json>` exits 7 with exact reason.
    let status_out = Command::new(xtask_bin)
        .args([
            "check-rider",
            "rider-status",
            "--registry",
            &signed_reg_path.display().to_string(),
            "--trust-root",
            &flagged_test_trust_file.display().to_string(),
            "--show-open",
            OPEN_LIC_1_ID,
        ])
        .output()
        .expect("run xtask check-rider rider-status planted negative");
    assert_eq!(
        status_out.status.code(),
        Some(i32::from(FQUARRY_REF_269_EXIT))
    );
    let status_json: serde_json::Value =
        serde_json::from_slice(&status_out.stdout).expect("parse rider-status refusal json");
    assert_eq!(status_json["refusal_code"], FQUARRY_REF_269);
    assert_eq!(
        status_json["reason"],
        "test_trust_root_refused_in_production_mode"
    );

    // Planted negative (3e): combining `--trust-root` and `--ephemeral-test-key` returns usage exit 2.
    let conflict_rc = run_cli(&[
        "admit".to_string(),
        "--registry".to_string(),
        reg_path.display().to_string(),
        "--workflow".to_string(),
        "m0.main_build".to_string(),
        "--trust-root".to_string(),
        trust_file.display().to_string(),
        "--ephemeral-test-key".to_string(),
    ]);
    assert_eq!(conflict_rc, 2);

    // Planted negative (2a): cryptographic domain-tag separation — even if an attacker strips the
    // `ephemeral-test-only:` prefix AND flips `is_test_trust_root = false`, a signature produced by
    // `EphemeralTestSigner` (under `RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG`) CANNOT verify under
    // an Owner trust root (`RIDER_SIGNING_DOMAIN_TAG`)!
    let (req, eph_signed) = make_admitted_pair(&bytes, &signer);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;
    assert_eq!(
        verify_disposition_signature_for_mode(
            &eph_signed,
            Some(&test_trust),
            GateEvaluationMode::ProductionOwnerOnly,
        ),
        ReviewSignatureCheck::TestTrustRootRejected {
            key_id: test_trust.key_id.clone()
        }
    );
    let mut forged_owner_disp = eph_signed.clone();
    forged_owner_disp.review_signature.key_id = "forged-owner-key-id".to_string();
    let forged_owner_trust = TrustedReviewIdentity {
        key_id: "forged-owner-key-id".to_string(),
        is_test_trust_root: false,
        ..test_trust.clone()
    };
    let forged_sig_check = verify_disposition_signature_for_mode(
        &forged_owner_disp,
        Some(&forged_owner_trust),
        GateEvaluationMode::ProductionOwnerOnly,
    );
    let err_domain = evaluate_g_lic_rider(&req, &forged_owner_disp, &forged_sig_check, &perm)
        .expect_err("ephemeral signature must fail cryptographically under Owner domain tag");
    assert_eq!(err_domain.code, FQUARRY_REF_269);
    assert_eq!(err_domain.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_domain.reason,
        RiderRefusalReason::InvalidReviewSignature
    );

    // Planted negative (2b): genuine owner-domain fixture vs ephemeral test-only receipt digests
    // over identical request/disposition fields NEVER collide, and tampering a test receipt fails.
    let (owner_trust, owner_signed) =
        sign_with_owner_fixture_key(0x42, "owner-unit-fixture-key-01", &eph_signed);
    let owner_sig = verify_disposition_signature_for_mode(
        &owner_signed,
        Some(&owner_trust),
        GateEvaluationMode::ProductionOwnerOnly,
    );
    let test_sig = verify_disposition_signature(&eph_signed, Some(&test_trust));

    let owner_receipt =
        evaluate_g_lic_rider(&req, &owner_signed, &owner_sig, &perm).expect("owner-class admits");
    let test_receipt = evaluate_g_lic_rider_with_mode(
        &req,
        &eph_signed,
        &test_sig,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect("ephemeral test-only admits in test mode");

    assert_eq!(owner_receipt.trust_class, TrustRootClass::Owner);
    assert!(owner_receipt.eligible_for_production_evidence);
    assert_eq!(
        owner_receipt.producer_verdict,
        PRODUCER_VERDICT_OWNER_SELF_VERIFIED
    );
    owner_receipt
        .require_production_evidence()
        .expect("owner receipt eligible");

    assert_eq!(test_receipt.trust_class, TrustRootClass::EphemeralTestOnly);
    assert!(!test_receipt.eligible_for_production_evidence);
    assert_eq!(test_receipt.producer_verdict, PRODUCER_VERDICT_TEST_ONLY);
    test_receipt.verify_integrity().expect("integrity ok");
    assert_ne!(test_receipt.receipt_digest, owner_receipt.receipt_digest);

    let err_prod_ev = test_receipt
        .require_production_evidence()
        .expect_err("test receipt must NEVER pass require_production_evidence");
    assert_eq!(err_prod_ev.code, FQUARRY_REF_269);
    assert_eq!(err_prod_ev.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_prod_ev.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    let mut forged = test_receipt;
    forged.trust_class = TrustRootClass::Owner;
    forged.eligible_for_production_evidence = true;
    forged.producer_verdict = PRODUCER_VERDICT_OWNER_SELF_VERIFIED.to_string();
    let err_forged = forged
        .require_production_evidence()
        .expect_err("forged owner upgrade on test receipt must fail digest verification");
    assert_eq!(err_forged.code, FQUARRY_REF_269);
    assert_eq!(err_forged.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_forged.reason,
        RiderRefusalReason::InvalidReviewSignature
    );
}

#[test]
fn test_half_open_validity_endpoints_and_revocation_epoch() {
    let bytes = real_license_bytes();
    let signer = EphemeralTestSigner::generate("validity-epoch");
    let trust = signer.trusted_identity();
    let (base_req, signed) = make_admitted_pair(&bytes, &signer);
    let sig_ok = verify_disposition_signature(&signed, Some(&trust));
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    // Left boundary: start_utc - 1 refuses; start_utc admits.
    let mut before = base_req.clone();
    before.current_utc = signed.validity.start_utc - 1;
    let err_before = evaluate_g_lic_rider_with_mode(
        &before,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("start_utc - 1 must refuse");
    assert_eq!(err_before.reason, RiderRefusalReason::OutsideValidityWindow);

    let mut at_start = base_req.clone();
    at_start.current_utc = signed.validity.start_utc;
    evaluate_g_lic_rider_with_mode(
        &at_start,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect("start_utc must be included");

    // Right boundary: end_utc - 1 admits; end_utc refuses (half-open!).
    let mut before_end = base_req.clone();
    before_end.current_utc = signed.validity.end_utc - 1;
    evaluate_g_lic_rider_with_mode(
        &before_end,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect("end_utc - 1 must be included");

    let mut at_end = base_req.clone();
    at_end.current_utc = signed.validity.end_utc;
    let err_end = evaluate_g_lic_rider_with_mode(
        &at_end,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("end_utc must be excluded (half-open)");
    assert_eq!(err_end.reason, RiderRefusalReason::OutsideValidityWindow);

    // Empty/inverted validity interval refused with exact reason.
    let err_empty = HalfOpenInterval::new(100, 100).expect_err("empty interval must refuse");
    assert_eq!(err_empty.code, FQUARRY_REF_269);
    assert_eq!(err_empty.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_empty.reason,
        RiderRefusalReason::InvalidValidityInterval
    );
    let err_inv = HalfOpenInterval::new(101, 100).expect_err("inverted interval must refuse");
    assert_eq!(err_inv.code, FQUARRY_REF_269);
    assert_eq!(err_inv.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_inv.reason, RiderRefusalReason::InvalidValidityInterval);

    // Revocation epoch mismatch refused.
    let mut bad_epoch = base_req;
    bad_epoch.current_revocation_epoch = EpochRef("m0-epoch-0002".to_string());
    let err_epoch = evaluate_g_lic_rider_with_mode(
        &bad_epoch,
        &signed,
        &sig_ok,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("stale revocation epoch must refuse");
    assert_eq!(err_epoch.code, FQUARRY_REF_269);
    assert_eq!(
        err_epoch.reason,
        RiderRefusalReason::RevocationEpochMismatch
    );
}

#[test]
fn test_restricted_party_predicate_and_all_f1_controls_and_fa_withdrawal() {
    for restricted in [
        "openai:eval",
        "Anthropic-Affiliate",
        "for:openai:bench",
        "benefit:anthropic:qa",
        "external-harness:runner",
        "gpt-4o:hosted",
        "open ai:affiliate",
        "azure-oai:runner",
        "affiliate:third-party",
        "owner:openai-eval",
    ] {
        assert!(
            is_restricted_party_principal(&PrincipalId(restricted.to_string())),
            "expected `{restricted}` to classify as Restricted Party"
        );
    }
    assert!(!is_restricted_party_principal(&PrincipalId(
        "owner:local-build".to_string()
    )));
    assert!(!is_restricted_party_principal(&PrincipalId(
        "owner:internal-research".to_string()
    )));

    let root = repo_root();
    let reg = load_rider_registry_file(&root.join("registries/rider_dispositions.toml"))
        .expect("load real registry");
    let bytes = real_license_bytes();

    // Every one of the 6 M0 workflows admits when signed with an ephemeral test key, and refuses
    // fail-closed as unsigned/Pending when no owner key is present.
    for row in &reg.dispositions {
        let pending = evaluate_workflow_by_name(
            &reg,
            row.workflow.as_str(),
            DEFAULT_M0_EVAL_UTC,
            None,
            false,
        )
        .expect_err("real unsigned disposition must stay Pending/refused");
        assert_eq!(
            pending.reason,
            RiderRefusalReason::PendingOwnerReviewSignature
        );

        let receipt =
            evaluate_workflow_by_name(&reg, row.workflow.as_str(), DEFAULT_M0_EVAL_UTC, None, true)
                .expect("ephemeral test-signed local M0 workflow must admit in test-only mode");
        assert_eq!(receipt.workflow, row.workflow);
        assert_eq!(receipt.trust_class, TrustRootClass::EphemeralTestOnly);
        assert!(!receipt.eligible_for_production_evidence);
        assert_eq!(receipt.producer_verdict, PRODUCER_VERDICT_TEST_ONLY);
        let err_prod = receipt
            .require_production_evidence()
            .expect_err("ephemeral receipt must refuse require_production_evidence");
        assert_eq!(err_prod.code, FQUARRY_REF_269);
        assert_eq!(err_prod.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(
            err_prod.reason,
            RiderRefusalReason::TestTrustRootRefusedInProductionMode
        );
    }

    let results = run_all_f1_controls(&reg, &bytes).expect("run_all_f1_controls");
    assert_eq!(results.len(), 8 + SingleFieldMutationKind::ALL.len());
    for stranger in ["", "mutate-", "mutate-everything", "restricted-party-2"] {
        assert!(!is_known_f1_control_id(stranger), "{stranger}");
    }
    for res in &results {
        assert!(is_known_f1_control_id(&res.control_id));
        assert!(
            res.passed,
            "control `{}` failed: exit={} expected={} detail={}",
            res.control_id, res.actual_exit, res.expected_exit, res.detail
        );
        if let Some(slug) = res.control_id.strip_prefix("mutate-") {
            let kind = SingleFieldMutationKind::ALL
                .iter()
                .copied()
                .find(|k| k.slug() == slug)
                .expect("known mutation slug");
            assert_eq!(
                res.refusal_reason,
                Some(kind.expected_refusal_reason()),
                "mutation `{}` emitted wrong refusal_reason",
                res.control_id
            );
        }
    }

    // Direct check of BD-016 FA withdrawal API.
    let signer = EphemeralTestSigner::generate("fa-withdrawal-direct");
    let trust = signer.trusted_identity();
    let fa_entry = reg
        .find_workflow("m0.fa_subprocess_fixtures")
        .expect("fa workflow");
    let fa_req = reg
        .build_execution_request(fa_entry, DEFAULT_M0_EVAL_UTC)
        .expect("fa req");
    let fa_signed = signer
        .sign_disposition(&fa_entry.to_disposition())
        .expect("sign fa");
    let fa_sig = verify_disposition_signature(&fa_signed, Some(&trust));
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;
    let ids = vec![
        "bd-016:kat-agg-01".to_string(),
        "bd-016:kat-agg-18".to_string(),
    ];

    let ok_outcome = recheck_fa_fixture_workflow_with_mode(
        &fa_req,
        &fa_signed,
        &ids,
        &fa_sig,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    );
    assert!(matches!(
        ok_outcome,
        FaFixtureReceiptOutcome::Retained { ref admission, .. }
            if admission.trust_class == TrustRootClass::EphemeralTestOnly
                && !admission.eligible_for_production_evidence
    ));

    let mut expired_fa_req = fa_req;
    expired_fa_req.current_utc = fa_signed.validity.end_utc;
    let withdrawn_outcome = recheck_fa_fixture_workflow_with_mode(
        &expired_fa_req,
        &fa_signed,
        &ids,
        &fa_sig,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    );
    match withdrawn_outcome {
        FaFixtureReceiptOutcome::Withdrawn {
            withdrawn_receipt_ids,
            refusal,
        } => {
            assert_eq!(withdrawn_receipt_ids, ids);
            assert_eq!(refusal.code, FQUARRY_REF_269);
            assert_eq!(refusal.exit_code, FQUARRY_REF_269_EXIT);
            assert_eq!(refusal.next_action, FQUARRY_REF_269_REMEDY);
        }
        other => panic!("expected Withdrawn, got {other:?}"),
    }
}

#[test]
fn test_rider_status_fmt_env_1_envelope_roundtrip_and_workflow_filter() {
    let root = repo_root();
    let reg_path = root.join("registries/rider_dispositions.toml");
    let raw = fs::read(&reg_path).expect("read registry");
    let reg = load_rider_registry_file(&reg_path).expect("load registry");

    let env = build_rider_status_envelope(
        &reg,
        &RiderStatusQuery {
            show_open: Some(OPEN_LIC_1_ID),
            workflow_filter: None,
            current_utc: DEFAULT_M0_EVAL_UTC,
            build_digest: blake3_digest(&raw),
        },
        &[],
        &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
    )
    .expect("build FMT-ENV-1 rider-status envelope");
    assert_eq!(env.exit, ExitCode::Ok);
    assert_eq!(env.verb, "policy rider-status");

    let jcs = env
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("canonical JCS");
    let (decoded, _): (
        fquarry_wire::envelope::Envelope<RiderStatusPayload>,
        Vec<u8>,
    ) = decode_envelope_strict(&jcs, DecodeBudget::standard()).expect("strict FMT-ENV-1 decode");
    let payload = decoded.data.expect("payload present");
    assert_eq!(payload.pinned_targets.len(), 13);
    assert_eq!(payload.workflows.len(), 6);
    assert_eq!(
        payload.open_lic_1.as_ref().map(|o| o.open_id.as_str()),
        Some(OPEN_LIC_1_ID)
    );
    // Without a checked signature no workflow is admitted, and each row shows its registered status.
    for (shown, row) in payload.workflows.iter().zip(&reg.dispositions) {
        assert!(!shown.admitted);
        assert_eq!(shown.signature_status, row.review_signature.status);
    }

    let env_one = build_rider_status_envelope(
        &reg,
        &RiderStatusQuery {
            show_open: Some(OPEN_LIC_1_ID),
            workflow_filter: Some("m0.main_build"),
            current_utc: DEFAULT_M0_EVAL_UTC,
            build_digest: blake3_digest(&raw),
        },
        &[],
        &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
    )
    .expect("filtered rider-status");
    assert_eq!(env_one.data.unwrap().workflows.len(), 1);
}

// =============================================================================
// Property Tests (a), (b), (c) from BD-019.01 Acceptance Criteria
// =============================================================================

fn arb_clean_id(prefix: &'static str) -> impl Strategy<Value = String> {
    "[0-9]{1,6}".prop_map(move |s| format!("{prefix}:{s}"))
}

fn arb_mutation_kind() -> impl Strategy<Value = SingleFieldMutationKind> {
    prop_oneof![
        Just(SingleFieldMutationKind::Workflow),
        Just(SingleFieldMutationKind::ResolvedDependencyManifest),
        Just(SingleFieldMutationKind::Actor),
        Just(SingleFieldMutationKind::Beneficiary),
        Just(SingleFieldMutationKind::AccessPlan),
        Just(SingleFieldMutationKind::ArtifactAllowlist),
        Just(SingleFieldMutationKind::ValidityExpiredAtEnd),
        Just(SingleFieldMutationKind::ValidityNotYetValid),
        Just(SingleFieldMutationKind::RevocationEpoch),
        Just(SingleFieldMutationKind::LicensorPermission),
        Just(SingleFieldMutationKind::ReviewSignatureTampered),
        Just(SingleFieldMutationKind::UntrustedReviewKey),
        Just(SingleFieldMutationKind::LicenseSingleByte),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): for any generated workflow and disposition pair, G-LIC-RIDER admits iff
    /// every field matches, the review signature verifies, current_utc lies inside the
    /// half-open validity `[start, end)`, the revocation epoch matches, and no unpermitted
    /// Restricted-Party/external-harness access is present.
    /// Each fault is rare, so that both sides occur: about one pair in five has none and is admitted.
    #[test]
    fn prop_a_admits_iff_all_invariants_hold(
        actors in prop::collection::vec(arb_clean_id("owner:actor"), 1..=4),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:ben"), 1..=4),
        artifacts in prop::collection::vec(arb_clean_id("artifact"), 1..=5),
        start_utc in 1_700_000_000i64..1_800_000_000i64,
        span in 1i64..100_000i64,
        offset in -5i64..100_005i64,
        workflow_matches in prop::bool::weighted(0.9),
        manifest_matches in prop::bool::weighted(0.9),
        epoch_matches in prop::bool::weighted(0.9),
        sig_valid in prop::bool::weighted(0.9),
        actor_matches in prop::bool::weighted(0.9),
        beneficiary_matches in prop::bool::weighted(0.9),
        access_matches in prop::bool::weighted(0.9),
        allowlist_matches in prop::bool::weighted(0.9),
        restricted_party in prop::bool::weighted(0.1),
        empty_dist_targets in any::<bool>(),
    ) {
        let bytes = real_license_bytes();
        let signer = EphemeralTestSigner::generate("prop-a");
        let trust = signer.trusted_identity();
        let (mut req, _) = make_admitted_pair(&bytes, &signer);

        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };
        req.has_empty_distribution_targets = empty_dist_targets;
        if restricted_party {
            req.access_plan_spec = AccessPlanSpec {
                access_path: AccessPath::SubprocessWrap {
                    inner: Box::new(AccessPath::RestrictedPartyHostedModel {
                        provider: "openai".to_string(),
                        model_ref: "prop-restricted".to_string(),
                    }),
                },
                external_harness_access: false,
                network_egress: "restricted".to_string(),
            };
        }

        let end_utc = start_utc + span;
        let eval_utc = start_utc.saturating_add(offset);
        req.current_utc = eval_utc;

        let mut disp_actors = req.actors.clone();
        if !actor_matches {
            disp_actors.push(PrincipalId("owner:mismatch-actor".to_string()));
        }
        let mut disp_beneficiaries = req.beneficiaries.clone();
        if !beneficiary_matches {
            disp_beneficiaries.push(PrincipalId("owner:mismatch-ben".to_string()));
        }
        let mut disp_access = req.access_plan_spec.canonical_digest().unwrap();
        if !access_matches {
            let mut alt = req.access_plan_spec.clone();
            alt.network_egress = "different_egress".to_string();
            disp_access = alt.canonical_digest().unwrap();
        }
        let mut disp_allow = req.artifact_allowlist_spec.canonical_digest().unwrap();
        if !allowlist_matches {
            let mut alt = req.artifact_allowlist_spec.clone();
            alt.artifacts.push("artifact:extra-unmatched".to_string());
            disp_allow = alt.canonical_digest().unwrap();
        }
        let disp_epoch = if epoch_matches {
            req.current_revocation_epoch.clone()
        } else {
            EpochRef("m0-epoch-stale".to_string())
        };
        let disp_workflow = if workflow_matches {
            req.workflow.clone()
        } else {
            WorkflowRef("m0.main_build".to_string())
        };
        let mut disp_manifest = req.closure_manifest.canonical_digest().unwrap();
        if !manifest_matches {
            let mut alt = req.closure_manifest.clone();
            alt.closure = "ingest".to_string();
            disp_manifest = alt.canonical_digest().unwrap();
        }

        let unsigned = RiderDisposition {
            workflow: disp_workflow,
            resolved_dependency_manifest: disp_manifest,
            actors: disp_actors,
            beneficiaries: disp_beneficiaries,
            access_plan: disp_access,
            artifact_allowlist: disp_allow,
            validity: HalfOpenInterval::new(start_utc, end_utc).unwrap(),
            revocation_epoch: disp_epoch,
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::PendingOwnerReview,
                key_id: "pending".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: String::new(),
            },
        };
        let mut signed = signer.sign_disposition(&unsigned).unwrap();
        if !sig_valid {
            let mut chars: Vec<char> = signed.review_signature.signature_hex.chars().collect();
            chars[0] = if chars[0] == '0' { '1' } else { '0' };
            signed.review_signature.signature_hex = chars.into_iter().collect();
        }
        let sig_check = verify_disposition_signature(&signed, Some(&trust));

        let in_window = start_utc <= eval_utc && eval_utc < end_utc;
        let expected_admit = workflow_matches
            && manifest_matches
            && actor_matches
            && beneficiary_matches
            && access_matches
            && allowlist_matches
            && in_window
            && epoch_matches
            && sig_valid
            && !restricted_party;

        let res = evaluate_g_lic_rider_with_mode(
            &req,
            &signed,
            &sig_check,
            &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
            GateEvaluationMode::EphemeralTestOnly,
        );
        prop_assert_eq!(res.is_ok(), expected_admit);
        match res {
            Ok(receipt) => {
                prop_assert_eq!(receipt.trust_class, TrustRootClass::EphemeralTestOnly);
                prop_assert!(!receipt.eligible_for_production_evidence);
            }
            Err(refusal) => {
                prop_assert_eq!(refusal.code, FQUARRY_REF_269);
                prop_assert_eq!(refusal.exit_code, FQUARRY_REF_269_EXIT);
            }
        }
    }

    /// Property (b): for any single-field mutation of an admitted pair (over all 10 FMT-RIDER-1
    /// fields and every single byte of the resolved LICENSE), the result is FQUARRY-REF-269
    /// (exit 7) before use.
    #[test]
    fn prop_b_any_single_field_or_license_byte_mutation_refuses_269(
        kind in arb_mutation_kind(),
        lic_byte_idx in 0usize..3939usize,
        xor_mask in 1u8..=255u8,
    ) {
        let bytes = real_license_bytes();
        let signer = EphemeralTestSigner::generate("prop-b");
        let trust = signer.trusted_identity();
        let (base_req, base_disp) = make_admitted_pair(&bytes, &signer);
        let base_sig = verify_disposition_signature(&base_disp, Some(&trust));
        let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

        // Unmutated baseline must admit in EphemeralTestOnly mode (and refuse in ProductionOwnerOnly).
        prop_assert!(
            evaluate_g_lic_rider_with_mode(
                &base_req,
                &base_disp,
                &base_sig,
                &perm,
                GateEvaluationMode::EphemeralTestOnly,
            )
            .is_ok()
        );

        let (mut_req, mut mut_disp) = if kind == SingleFieldMutationKind::LicenseSingleByte {
            let mut mutated = bytes.clone();
            let idx = lic_byte_idx % mutated.len();
            mutated[idx] ^= xor_mask;
            let new_sha = compute_license_sha256(&mutated);
            apply_single_field_mutation(kind, &base_req, &base_disp, Some((&mutated, new_sha)))
                .unwrap()
        } else {
            apply_single_field_mutation(kind, &base_req, &base_disp, None).unwrap()
        };

        // Re-sign `LicensorPermission` so Step 7 passes and Step 8 emits `UnverifiedLicensorPermission`.
        if kind == SingleFieldMutationKind::LicensorPermission {
            mut_disp = signer.sign_disposition(&mut_disp).unwrap();
        }
        let mut_sig = verify_disposition_signature(&mut_disp, Some(&trust));
        let refusal = evaluate_g_lic_rider_with_mode(
            &mut_req,
            &mut_disp,
            &mut_sig,
            &perm,
            GateEvaluationMode::EphemeralTestOnly,
        )
        .expect_err("single-field mutation must refuse");
        prop_assert_eq!(refusal.code, FQUARRY_REF_269);
        prop_assert_eq!(refusal.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(refusal.reason, kind.expected_refusal_reason());
    }

    /// Property (c): admission result and signing preimage are unchanged by reordering actors,
    /// beneficiaries, or artifact allowlist entries.
    #[test]
    fn prop_c_reordering_actors_beneficiaries_allowlist_invariant(
        actors in prop::collection::vec(arb_clean_id("owner:a"), 1..=6),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:b"), 1..=6),
        artifacts in prop::collection::vec(arb_clean_id("art"), 1..=6),
        rot_a in 0usize..12usize,
        rot_b in 0usize..12usize,
        rot_c in 0usize..12usize,
    ) {
        let bytes = real_license_bytes();
        let signer = EphemeralTestSigner::generate("prop-c");
        let trust = signer.trusted_identity();
        let (mut req, _) = make_admitted_pair(&bytes, &signer);

        let mut perm_actors = actors.clone();
        let mut perm_bens = beneficiaries.clone();
        let mut perm_arts = artifacts.clone();
        if !perm_actors.is_empty() {
            let k = rot_a % perm_actors.len();
            perm_actors.rotate_left(k);
            perm_actors.reverse();
        }
        if !perm_bens.is_empty() {
            let k = rot_b % perm_bens.len();
            perm_bens.rotate_left(k);
            perm_bens.reverse();
        }
        if !perm_arts.is_empty() {
            let k = rot_c % perm_arts.len();
            perm_arts.rotate_left(k);
            perm_arts.reverse();
        }

        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };

        let perm_allow_spec = ArtifactAllowlistSpec {
            artifacts: perm_arts,
        };
        let disp_unsigned = RiderDisposition {
            workflow: req.workflow.clone(),
            resolved_dependency_manifest: req.closure_manifest.canonical_digest().unwrap(),
            actors: perm_actors.into_iter().map(PrincipalId).collect(),
            beneficiaries: perm_bens.into_iter().map(PrincipalId).collect(),
            access_plan: req.access_plan_spec.canonical_digest().unwrap(),
            artifact_allowlist: perm_allow_spec.canonical_digest().unwrap(),
            validity: HalfOpenInterval::new(1_795_910_400, 1_827_446_400).unwrap(),
            revocation_epoch: req.current_revocation_epoch.clone(),
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::PendingOwnerReview,
                key_id: "pending".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: String::new(),
            },
        };
        let disp_signed = signer.sign_disposition(&disp_unsigned).unwrap();
        let sig_check = verify_disposition_signature(&disp_signed, Some(&trust));

        let res = evaluate_g_lic_rider_with_mode(
            &req,
            &disp_signed,
            &sig_check,
            &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
            GateEvaluationMode::EphemeralTestOnly,
        );
        prop_assert!(res.is_ok());

        // Preimage equality regardless of Vec order on the disposition itself.
        let mut disp_orig_order = disp_signed.clone();
        disp_orig_order.actors = req.actors.clone();
        disp_orig_order.beneficiaries = req.beneficiaries.clone();
        prop_assert_eq!(
            disp_signed.canonical_signing_preimage().unwrap(),
            disp_orig_order.canonical_signing_preimage().unwrap()
        );
    }

    /// Property (d): ephemeral test receipts ALWAYS carry `TrustRootClass::EphemeralTestOnly`,
    /// refuse default `ProductionOwnerOnly` mode & `require_production_evidence()`, and NEVER
    /// equal an owner-class `receipt_digest` over identical inputs.
    #[test]
    fn prop_d_ephemeral_receipts_carry_test_class_and_never_equal_owner_digest(
        actors in prop::collection::vec(arb_clean_id("owner:a"), 1..=4),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:b"), 1..=4),
        artifacts in prop::collection::vec(arb_clean_id("art"), 1..=4),
        start_utc in 1_700_000_000i64..1_800_000_000i64,
        span in 1i64..100_000i64,
        rel_offset in 0i64..100_000i64,
        epoch_num in 1u32..10_000u32,
    ) {
        let bytes = real_license_bytes();
        let signer = EphemeralTestSigner::generate("prop-d");
        let test_trust = signer.trusted_identity();
        let (mut req, _) = make_admitted_pair(&bytes, &signer);

        let end_utc = start_utc + span;
        let eval_utc = start_utc + (rel_offset % span);
        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };
        req.current_utc = eval_utc;
        req.current_revocation_epoch = EpochRef(format!("m0-epoch-{epoch_num:04}"));

        let unsigned = RiderDisposition {
            workflow: req.workflow.clone(),
            resolved_dependency_manifest: req.closure_manifest.canonical_digest().unwrap(),
            actors: req.actors.clone(),
            beneficiaries: req.beneficiaries.clone(),
            access_plan: req.access_plan_spec.canonical_digest().unwrap(),
            artifact_allowlist: req.artifact_allowlist_spec.canonical_digest().unwrap(),
            validity: HalfOpenInterval::new(start_utc, end_utc).unwrap(),
            revocation_epoch: req.current_revocation_epoch.clone(),
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::PendingOwnerReview,
                key_id: "pending".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: String::new(),
            },
        };
        let test_signed = signer.sign_disposition(&unsigned).unwrap();
        let (owner_trust, owner_signed) =
            sign_with_owner_fixture_key(0x55, "owner-prop-d-fixture-key", &unsigned);
        let test_sig = verify_disposition_signature(&test_signed, Some(&test_trust));
        let owner_sig = verify_disposition_signature_for_mode(
            &owner_signed,
            Some(&owner_trust),
            GateEvaluationMode::ProductionOwnerOnly,
        );
        let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

        // Production mode MUST refuse the test trust root.
        let prod_err = evaluate_g_lic_rider(&req, &test_signed, &test_sig, &perm)
            .expect_err("production mode must refuse ephemeral test root");
        prop_assert_eq!(prod_err.code, FQUARRY_REF_269);
        prop_assert_eq!(prod_err.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(
            prod_err.reason,
            RiderRefusalReason::TestTrustRootRefusedInProductionMode
        );

        let owner_receipt = evaluate_g_lic_rider(&req, &owner_signed, &owner_sig, &perm).unwrap();
        let test_receipt = evaluate_g_lic_rider_with_mode(
            &req,
            &test_signed,
            &test_sig,
            &perm,
            GateEvaluationMode::EphemeralTestOnly,
        )
        .unwrap();

        prop_assert_eq!(owner_receipt.trust_class, TrustRootClass::Owner);
        prop_assert!(owner_receipt.eligible_for_production_evidence);
        prop_assert!(owner_receipt.require_production_evidence().is_ok());

        prop_assert_eq!(test_receipt.trust_class, TrustRootClass::EphemeralTestOnly);
        prop_assert!(!test_receipt.eligible_for_production_evidence);
        prop_assert_eq!(test_receipt.producer_verdict.as_str(), PRODUCER_VERDICT_TEST_ONLY);
        prop_assert!(test_receipt.verify_integrity().is_ok());
        let ev_err = test_receipt
            .require_production_evidence()
            .expect_err("ephemeral receipt must refuse require_production_evidence");
        prop_assert_eq!(ev_err.code, FQUARRY_REF_269);
        prop_assert_eq!(ev_err.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(
            ev_err.reason,
            RiderRefusalReason::TestTrustRootRefusedInProductionMode
        );

        prop_assert_ne!(test_receipt.receipt_digest, owner_receipt.receipt_digest);
    }
}

#[test]
fn test_permission_receipt_ref_forged_rejected_by_open_lic_1_default() {
    let bytes = real_license_bytes();
    let signer = EphemeralTestSigner::generate("forged-perm");
    let trust = signer.trusted_identity();
    let (mut req, _) = make_admitted_pair(&bytes, &signer);
    req.access_plan_spec = AccessPlanSpec {
        access_path: AccessPath::RestrictedPartyHostedModel {
            provider: "anthropic".to_string(),
            model_ref: "forged-perm-fixture".to_string(),
        },
        external_harness_access: true,
        network_egress: "restricted".to_string(),
    };
    let manifest_digest = req.closure_manifest.canonical_digest().unwrap();
    let disp = RiderDisposition {
        workflow: req.workflow.clone(),
        resolved_dependency_manifest: manifest_digest.clone(),
        actors: req.actors.clone(),
        beneficiaries: req.beneficiaries.clone(),
        access_plan: req.access_plan_spec.canonical_digest().unwrap(),
        artifact_allowlist: req.artifact_allowlist_spec.canonical_digest().unwrap(),
        validity: HalfOpenInterval::new(1_795_910_400, 1_827_446_400).unwrap(),
        revocation_epoch: req.current_revocation_epoch.clone(),
        licensor_permission: Some(PermissionReceiptRef {
            permission_id: "forged-licensor-grant".to_string(),
            licensor_identity: "unverified".to_string(),
            scope_digest: Digest::parse_hex(manifest_digest.as_str()).unwrap(),
            signature_hex: "ab".repeat(64),
        }),
        review_signature: SignatureReceiptRef {
            status: SignatureStatus::PendingOwnerReview,
            key_id: "pending".to_string(),
            algorithm: "ed25519".to_string(),
            signature_hex: String::new(),
        },
    };
    let signed = signer.sign_disposition(&disp).unwrap();
    let sig_check = verify_disposition_signature(&signed, Some(&trust));
    let err = evaluate_g_lic_rider_with_mode(
        &req,
        &signed,
        &sig_check,
        &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect_err("forged licensor_permission must still refuse under OPEN-LIC-1 default");
    assert_eq!(err.code, FQUARRY_REF_269);
    assert_eq!(err.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err.reason,
        RiderRefusalReason::RestrictedPartyWithoutPermission
    );
}

#[test]
fn the_owner_signs_with_one_key_and_only_the_signature_lines_change() {
    let dir = TempDir::new().expect("tempdir");
    // A key is read only from a folder that nobody else can write to, and some hosts have umask 0002.
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("private folder");
    let file = |name: &str| dir.path().join(name).display().to_string();
    let read = |name: &str| fs::read_to_string(file(name)).expect(name);
    let committed = fs::read_to_string(repo_root().join("registries/rider_dispositions.toml"))
        .expect("read registry toml");
    fs::write(file("registry.toml"), &committed).expect("write registry");
    fs::write(file("trust.json"), "null\n").expect("write trust file");
    for (name, byte) in [("owner.key", "11"), ("other.key", "22")] {
        fs::write(file(name), byte.repeat(32)).expect("write key");
        fs::set_permissions(file(name), fs::Permissions::from_mode(0o400)).expect("protect key");
    }
    let sign = |more: &[&str]| {
        let mut args = vec!["sign".to_string()];
        args.extend(["--registry".to_string(), file("registry.toml")]);
        args.extend(["--trust-root".to_string(), file("trust.json")]);
        args.extend(more.iter().map(|arg| arg.to_string()));
        run_cli(&args)
    };
    let (owner, other) = (file("owner.key"), file("other.key"));
    let (owner, other) = (owner.as_str(), other.as_str());

    // Nothing is written without a key, without its name, with the name of a test key or for an unknown workflow.
    let cases: [(&[&str], i32); 4] = [
        (&[], 0),
        (&["--key", owner], 2),
        (&["--key", owner, "--key-id", "ephemeral-test-only:x"], 7),
        (
            &["--key", owner, "--key-id", "k", "--workflow", "m0.none"],
            7,
        ),
    ];
    for (more, expected) in cases {
        assert_eq!(sign(more), expected, "{more:?}");
        assert_eq!(read("registry.toml"), committed);
        assert_eq!(read("trust.json"), "null\n");
    }

    // One row: only lines of its signature change, and the trust file names the key.
    let one = ["--key", owner, "--key-id", "owner-key-1"];
    assert_eq!(
        sign(&[&one[..], &["--workflow", "m0.oracle_closure"]].concat()),
        0
    );
    let signed = read("registry.toml");
    assert_eq!(signed.lines().count(), committed.lines().count());
    for (after, before) in signed.lines().zip(committed.lines()) {
        let name = after.split(' ').next().expect("a name");
        assert!(after == before || ["status", "key_id", "signature_hex"].contains(&name));
    }
    let trust = load_trusted_review_identity(&dir.path().join("trust.json")).expect("trust file");
    let admits = |workflow: &str| {
        let registry = parse_rider_registry_toml(&read("registry.toml")).expect("registry");
        evaluate_workflow_by_name(
            &registry,
            workflow,
            DEFAULT_M0_EVAL_UTC,
            Some(&trust),
            false,
        )
        .map(|receipt| receipt.trust_class)
    };
    assert_eq!(admits("m0.oracle_closure"), Ok(TrustRootClass::Owner));
    assert!(admits("m0.main_build").is_err());

    // Another key cannot take over the trust file, not even under the same name.
    assert_eq!(sign(&["--key", other, "--key-id", "owner-key-1"]), 7);
    assert_eq!(read("registry.toml"), signed);

    // Every row: the owner's workflows are admitted.
    assert_eq!(sign(&one), 0);
    let registry = parse_rider_registry_toml(&read("registry.toml")).expect("registry");
    for row in &registry.dispositions {
        assert_eq!(admits(row.workflow.as_str()), Ok(TrustRootClass::Owner));
    }
}

/// A file that cannot be read or written is FQUARRY-REF-235, exit 5. FQUARRY-REF-269 is about a licence.
#[test]
fn an_unreadable_file_is_no_licence_refusal() {
    let (root, dir) = (repo_root(), TempDir::new().expect("tempdir"));
    let missing = dir.path().join("missing").display().to_string();
    fs::write(dir.path().join("file"), "").expect("write file");
    let in_a_file = dir.path().join("file/out.json").display().to_string();
    let cases: [&[&str]; 5] = [
        &["blake3", "--file", &missing],
        &["rider-status", "--registry", &missing],
        &["controls-all", "--license-file", &missing],
        &[
            "control",
            "--name",
            "restricted-party",
            "--license-file",
            &missing,
        ],
        &["rider-status", "--out", &in_a_file],
    ];
    for case in cases {
        let ended = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&root)
            .arg("check-rider")
            .args(case)
            .output()
            .expect("run xtask");
        let said: serde_json::Value = serde_json::from_slice(&ended.stdout).expect("one answer");
        assert_eq!(ended.status.code(), Some(5), "{case:?}: {said}");
        assert_eq!(said["refusal_code"], "FQUARRY-REF-235", "{case:?}");
        assert_eq!(
            said["next_action"],
            "fquarry robot-docs refusal FQUARRY-REF-235"
        );
    }
}

#[test]
fn test_bundle_trust_class_verify_bundle_and_cmd_control_error_separation() {
    let root = repo_root();
    let reg_path = root.join("registries/rider_dispositions.toml");
    let lock_path = root.join("franken-stack.lock");
    let lic_path = root.join("LICENSE");
    let tmp = TempDir::new().expect("tempdir");

    let step_log = tmp.path().join("pre_bundle.jsonl");
    fs::write(
        &step_log,
        "{\"schema\":\"fquarry.e2e_step_log.v1\",\"step\":\"header\"}\n{\"step\":\"resolve\"}\n",
    )
    .expect("write mock step log");
    let bundle_path = tmp.path().join("bundle.json");

    // 1. Unsigned real registry -> bundle MUST honestly report EphemeralTestOnly / non-production.
    let bundle = write_gate_lic_01_bundle(&reg_path, &lock_path, &step_log, &bundle_path)
        .expect("write unsigned bundle");
    assert_eq!(bundle.trust_class, TrustRootClass::EphemeralTestOnly);
    assert!(!bundle.all_dispositions_owner_signed);
    assert!(!bundle.eligible_for_production_evidence);
    assert_eq!(bundle.producer_verdict, PRODUCER_VERDICT_TEST_ONLY);
    assert_eq!(bundle.step_log_record_count, 2);

    let verified = verify_gate_lic_01_bundle(&bundle_path, &reg_path, &lock_path, &step_log)
        .expect("verify unmodified bundle");
    assert!(verified.verified_ok);
    assert_eq!(verified.bundle_digest, bundle.bundle_digest);

    // 2. Mutating the step log AFTER bundling MUST fail verify_gate_lic_01_bundle and exit 8 via CLI!
    let mut appended_log = fs::read_to_string(&step_log).expect("read step log");
    appended_log.push_str("{\"step\":\"post-bundle-extra\"}\n");
    fs::write(&step_log, appended_log).expect("append step log");
    let err_log_drift = verify_gate_lic_01_bundle(&bundle_path, &reg_path, &lock_path, &step_log)
        .expect_err("mutated step log after bundling must fail verification");
    assert_eq!(err_log_drift.code, FQUARRY_REF_269);
    assert_eq!(
        err_log_drift.reason,
        RiderRefusalReason::DependencyManifestMismatch
    );
    let verify_cli_rc = run_cli(&[
        "verify-bundle".to_string(),
        "--bundle".to_string(),
        bundle_path.display().to_string(),
        "--registry".to_string(),
        reg_path.display().to_string(),
        "--stack-lock".to_string(),
        lock_path.display().to_string(),
        "--step-log".to_string(),
        step_log.display().to_string(),
    ]);
    assert_eq!(verify_cli_rc, 8, "verify-bundle mismatch MUST exit 8");

    // 3. Test trust root passed to `write_gate_lic_01_bundle_with_trust` refuses with REF-269.
    let eph = EphemeralTestSigner::generate("bundle-test-root");
    let eph_trust = eph.trusted_identity();
    let err_test_bundle = write_gate_lic_01_bundle_with_trust(
        &reg_path,
        &lock_path,
        &step_log,
        &bundle_path,
        Some(&eph_trust),
    )
    .expect_err("bundle with test trust root must refuse");
    assert_eq!(err_test_bundle.code, FQUARRY_REF_269);
    assert_eq!(
        err_test_bundle.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 4. Fully owner-signed temp registry -> bundle reports Owner / PassSelfVerified.
    let (signed_toml, owner_trust) = sign_registry(
        &fs::read_to_string(&reg_path).expect("read registry toml"),
        &[],
        &SigningKey::from_bytes(&[0x99; 32]),
        "owner-bundle-fixture-key",
    )
    .expect("sign the temp registry");
    let signed_reg_path = tmp.path().join("all_owner_signed_registry.toml");
    fs::write(&signed_reg_path, &signed_toml).expect("write all-signed registry");
    let owner_bundle_path = tmp.path().join("owner_bundle.json");
    let owner_bundle = write_gate_lic_01_bundle_with_trust(
        &signed_reg_path,
        &lock_path,
        &step_log,
        &owner_bundle_path,
        Some(&owner_trust),
    )
    .expect("write owner-signed bundle");
    assert_eq!(owner_bundle.trust_class, TrustRootClass::Owner);
    assert!(owner_bundle.all_dispositions_owner_signed);
    assert!(owner_bundle.eligible_for_production_evidence);
    assert_eq!(
        owner_bundle.producer_verdict,
        PRODUCER_VERDICT_OWNER_SELF_VERIFIED
    );
    verify_gate_lic_01_bundle(&owner_bundle_path, &signed_reg_path, &lock_path, &step_log)
        .expect("owner-signed bundle verifies cleanly");

    // 5. `cmd_control` MUST NOT conflate unknown control names or setup/registry errors with exit 7.
    let unknown_rc = run_cli(&[
        "control".to_string(),
        "--registry".to_string(),
        reg_path.display().to_string(),
        "--license-file".to_string(),
        lic_path.display().to_string(),
        "--name".to_string(),
        "nonexistent-bogus-control".to_string(),
    ]);
    assert_eq!(
        unknown_rc, 2,
        "unknown control name MUST exit 2 (usage), never 7"
    );

    let corrupt_reg = tmp.path().join("corrupt_registry.toml");
    fs::write(&corrupt_reg, "not valid toml = = =").expect("write corrupt toml");
    let setup_err_rc = run_cli(&[
        "control".to_string(),
        "--registry".to_string(),
        corrupt_reg.display().to_string(),
        "--license-file".to_string(),
        lic_path.display().to_string(),
        "--name".to_string(),
        "restricted-party".to_string(),
    ]);
    assert_eq!(
        setup_err_rc, 8,
        "corrupt registry in `check-rider control` MUST exit 8 (verify failure), never 7"
    );
}
