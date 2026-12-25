//! Pure domain unit and property tests for `fquarry_core::data_contract::rider`
//! (BD-019.01 / `GATE-LIC-01`, `FMT-RIDER-1`, `G-LIC-RIDER`, `OPEN-LIC-1`, plan §§38.3–38.10,
//! Appendix F.1 & F.4).
//!
//! Boundary invariant (BoldSpring ruling #40292): depends strictly on `fquarry-core`,
//! `fquarry-wire`, `serde_json`, and `proptest` — zero `sha2`, zero `ed25519-dalek`, zero `toml`.
//! Cryptographic SHA-256 and Ed25519 tests live in `crates/xtask/tests/rider_unit.rs`.

#![forbid(unsafe_code)]

use std::fs;
use std::path::PathBuf;

use fquarry_core::data_contract::rider::{
    AccessPath, AccessPlanSpec, ArtifactAllowlistSpec, Digest, EpochRef, FMT_RIDER_1,
    FQUARRY_REF_269, FQUARRY_REF_269_EXIT, FQUARRY_REF_269_REMEDY, FaFixtureReceiptOutcome,
    FullCommitPin, GateEvaluationMode, HalfOpenInterval, LicenceClassification, OPEN_LIC_1_ID,
    OpenLic1PermissionStatus, PRODUCER_VERDICT_OWNER_SELF_VERIFIED, PRODUCER_VERDICT_TEST_ONLY,
    PermissionReceiptRef, PrincipalId, RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG,
    RIDER_SIGNING_DOMAIN_TAG, RegistryDispositionEntry, ResolvedClosureManifest,
    ResolvedLicenseTarget, ReviewSignatureCheck, RiderAdmissionReceipt, RiderDisposition,
    RiderDispositionRegistry, RiderRefusalReason, RiderStatusPayload, RiderStatusQuery,
    SUITE_RIDER_LICENSE_BLAKE3, SUITE_RIDER_LICENSE_BYTE_LEN, SUITE_RIDER_LICENSE_SHA256,
    SignatureReceiptRef, SignatureStatus, SingleFieldMutationKind, TargetIdentityKind,
    TargetResolutionInput, TrustRootClass, TrustedReviewIdentity, WorkflowExecutionRequest,
    WorkflowRef, apply_single_field_mutation, build_rider_status_envelope, classify_license_bytes,
    evaluate_g_lic_rider, evaluate_g_lic_rider_with_mode, is_ephemeral_test_key_id,
    is_restricted_party_principal, recheck_fa_fixture_workflow,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{Envelope, ExitCode, decode_envelope_strict};
use fquarry_wire::steplog::blake3_digest;
use proptest::prelude::*;

const TEST_EVAL_UTC: i64 = 1_795_996_800;

fn repo_license_bytes() -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf();
    fs::read(root.join("LICENSE")).expect("read pinned repo LICENSE")
}

fn pinned_rider_sha256() -> Digest {
    Digest::parse_hex(SUITE_RIDER_LICENSE_SHA256).expect("valid pinned SHA-256")
}

fn synthetic_test_sig_check(disp: &RiderDisposition) -> ReviewSignatureCheck {
    ReviewSignatureCheck::Verified {
        key_id: disp.review_signature.key_id.clone(),
        signature_hex: disp.review_signature.signature_hex.clone(),
        preimage_blake3: disp.signing_preimage_digest().expect("preimage digest"),
        trust_class: TrustRootClass::Owner,
    }
}

fn synthetic_ephemeral_sig_check(disp: &RiderDisposition) -> ReviewSignatureCheck {
    ReviewSignatureCheck::Verified {
        key_id: disp.review_signature.key_id.clone(),
        signature_hex: disp.review_signature.signature_hex.clone(),
        preimage_blake3: disp
            .signing_preimage_digest_for_trust_class(TrustRootClass::EphemeralTestOnly)
            .expect("ephemeral preimage digest"),
        trust_class: TrustRootClass::EphemeralTestOnly,
    }
}

#[test]
fn test_independent_hardcoded_known_answer_vectors_and_serde_wire_names() {
    // 1. Independent hardcoded App. F.1 pinned constants (never compared only against themselves).
    assert_eq!(
        SUITE_RIDER_LICENSE_SHA256,
        "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"
    );
    assert_eq!(
        SUITE_RIDER_LICENSE_BLAKE3,
        "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
    );
    assert_eq!(SUITE_RIDER_LICENSE_BYTE_LEN, 3939);
    assert_eq!(FQUARRY_REF_269, "FQUARRY-REF-269");
    assert_eq!(FQUARRY_REF_269_EXIT, 7);
    assert_eq!(
        FQUARRY_REF_269_REMEDY,
        "fquarry policy rider-status --show-open OPEN-LIC-1"
    );

    // 2. Official BLAKE3 spec KAT vectors + pinned repo LICENSE bytes.
    assert_eq!(
        blake3_digest(b"").as_str(),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(
        blake3_digest(b"abc").as_str(),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
    );
    let lic_bytes = repo_license_bytes();
    assert_eq!(lic_bytes.len(), 3939);
    assert_eq!(
        blake3_digest(&lic_bytes).as_str(),
        "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
    );

    // 3. Exact serde wire name for LicenceClassification::MitWithOpenAiAnthropicRider (matches TOML).
    let wire_json = serde_json::to_string(&LicenceClassification::MitWithOpenAiAnthropicRider)
        .expect("serialize LicenceClassification");
    assert_eq!(wire_json, "\"mit_with_openai_anthropic_rider\"");
    let roundtrip: LicenceClassification =
        serde_json::from_str(&wire_json).expect("deserialize mit_with_openai_anthropic_rider");
    assert_eq!(
        roundtrip,
        LicenceClassification::MitWithOpenAiAnthropicRider
    );

    // 4. Independently computed (Python + b3sum) canonical_signing_preimage byte layout & BLAKE3
    //    digests for both Owner and EphemeralTestOnly domain tags (note unsorted input actors
    //    canonicalize to ["owner:alpha","owner:beta"]).
    let kat_disp = RiderDisposition {
        workflow: WorkflowRef("m0.kat_fixture".to_string()),
        resolved_dependency_manifest: Digest::parse_hex(&"33".repeat(32)).expect("hex"),
        actors: vec![
            PrincipalId("owner:beta".to_string()),
            PrincipalId("owner:alpha".to_string()),
        ],
        beneficiaries: vec![PrincipalId("owner:internal-research".to_string())],
        access_plan: Digest::parse_hex(&"11".repeat(32)).expect("hex"),
        artifact_allowlist: Digest::parse_hex(&"22".repeat(32)).expect("hex"),
        validity: HalfOpenInterval::new(1_795_910_400, 1_827_446_400).expect("interval"),
        revocation_epoch: EpochRef("m0-epoch-0001".to_string()),
        licensor_permission: None,
        review_signature: SignatureReceiptRef {
            status: SignatureStatus::PendingOwnerReview,
            key_id: "pending".to_string(),
            algorithm: "ed25519".to_string(),
            signature_hex: String::new(),
        },
    };
    let expected_jcs = concat!(
        r#"{"access_plan":"1111111111111111111111111111111111111111111111111111111111111111","#,
        r#""actors":["owner:alpha","owner:beta"],"#,
        r#""artifact_allowlist":"2222222222222222222222222222222222222222222222222222222222222222","#,
        r#""beneficiaries":["owner:internal-research"],"#,
        r#""licensor_permission":null,"#,
        r#""resolved_dependency_manifest":"3333333333333333333333333333333333333333333333333333333333333333","#,
        r#""revocation_epoch":"m0-epoch-0001","schema":"FMT-RIDER-1","#,
        r#""validity":{"end_utc":1827446400,"start_utc":1795910400},"workflow":"m0.kat_fixture"}"#,
    );
    let owner_preimage = kat_disp
        .canonical_signing_preimage_for_trust_class(TrustRootClass::Owner)
        .expect("owner preimage");
    assert_eq!(owner_preimage.len(), 556);
    assert_eq!(
        &owner_preimage[..8],
        &(RIDER_SIGNING_DOMAIN_TAG.len() as u64).to_be_bytes()
    );
    assert_eq!(
        &owner_preimage[8..8 + RIDER_SIGNING_DOMAIN_TAG.len()],
        RIDER_SIGNING_DOMAIN_TAG.as_bytes()
    );
    assert_eq!(
        &owner_preimage[8 + RIDER_SIGNING_DOMAIN_TAG.len()..],
        expected_jcs.as_bytes()
    );
    assert_eq!(
        kat_disp
            .signing_preimage_digest_for_trust_class(TrustRootClass::Owner)
            .expect("owner digest")
            .as_str(),
        "14118dcf10181e86892bf8b8164b0f2afea944332a401e8214cf23c04d1b1d11"
    );

    let eph_preimage = kat_disp
        .canonical_signing_preimage_for_trust_class(TrustRootClass::EphemeralTestOnly)
        .expect("ephemeral preimage");
    assert_eq!(eph_preimage.len(), 576);
    assert_eq!(
        &eph_preimage[..8],
        &(RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG.len() as u64).to_be_bytes()
    );
    assert_eq!(
        &eph_preimage[8..8 + RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG.len()],
        RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG.as_bytes()
    );
    assert_eq!(
        kat_disp
            .signing_preimage_digest_for_trust_class(TrustRootClass::EphemeralTestOnly)
            .expect("ephemeral digest")
            .as_str(),
        "fe35f11c195180b921253ed607fc47226bd50cbc1a69574a2b6890a7a92ff01f"
    );

    // 5. Independently computed (Python + b3sum) RiderAdmissionReceipt digest KATs covering
    //    `open_lic_1_default_enforced` in both true/false states and both trust classes.
    let kat_receipt_cases = [
        (
            TrustRootClass::Owner,
            true,
            PRODUCER_VERDICT_OWNER_SELF_VERIFIED,
            true,
            "6f0f3180b5270e38a3954999b0bc304918d420a8a4f8eaf539bfce3e7caffdec",
        ),
        (
            TrustRootClass::EphemeralTestOnly,
            false,
            PRODUCER_VERDICT_TEST_ONLY,
            true,
            "a7d60c750d48d1078f2e86d3e040623fe1f1956b676d73e42c58c915b1f278f2",
        ),
        (
            TrustRootClass::Owner,
            true,
            PRODUCER_VERDICT_OWNER_SELF_VERIFIED,
            false,
            "1b0d10f099b4897efb04e544d9be83896c78a2f832f5e804a0e5be1e8d8837ca",
        ),
        (
            TrustRootClass::EphemeralTestOnly,
            false,
            PRODUCER_VERDICT_TEST_ONLY,
            false,
            "1f0407fdc90e605030fa54eed98583ef6183935744847b5d4110ea8996eb338e",
        ),
    ];
    for (trust_class, eligible, verdict, enforced, expected_digest) in kat_receipt_cases {
        let receipt = RiderAdmissionReceipt {
            workflow: WorkflowRef("m0.kat_fixture".to_string()),
            resolved_dependency_manifest: Digest::parse_hex(&"33".repeat(32)).expect("hex"),
            license_sha256_digests: vec![(
                "asupersync".to_string(),
                Digest::parse_hex(
                    "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
                )
                .expect("sha"),
            )],
            evaluated_utc: 1_795_996_800,
            revocation_epoch: EpochRef("m0-epoch-0001".to_string()),
            open_lic_1_default_enforced: enforced,
            trust_class,
            eligible_for_production_evidence: eligible,
            producer_verdict: verdict.to_string(),
            receipt_digest: Digest::parse_hex(expected_digest).expect("expected digest"),
        };
        assert_eq!(
            receipt.compute_expected_digest().expect("digest").as_str(),
            expected_digest
        );
        receipt.verify_integrity().expect("integrity matches KAT");
    }
}

fn make_pure_admitted_fixture(
    license_bytes: &[u8],
) -> (
    WorkflowExecutionRequest,
    RiderDisposition,
    ReviewSignatureCheck,
) {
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
        pinned_rider_sha256(),
    )
    .expect("resolve pinned target");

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
        ],
    };
    let allowlist_digest = artifact_allowlist_spec
        .canonical_digest()
        .expect("allowlist digest");

    let actors = vec![PrincipalId("owner:local-eval".to_string())];
    let beneficiaries = vec![PrincipalId("owner:internal-research".to_string())];
    let validity = HalfOpenInterval::new(1_795_910_400, 1_827_446_400).expect("validity");
    let epoch = EpochRef("m0-epoch-0001".to_string());

    let disp = RiderDisposition {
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
            status: SignatureStatus::Signed,
            key_id: "pure-unit-test-only-key".to_string(),
            algorithm: "ed25519".to_string(),
            signature_hex: "11".repeat(64),
        },
    };
    let sig_check = synthetic_test_sig_check(&disp);
    let req = WorkflowExecutionRequest {
        workflow,
        closure_manifest,
        actors,
        beneficiaries,
        access_plan_spec,
        artifact_allowlist_spec,
        current_utc: TEST_EVAL_UTC,
        current_revocation_epoch: epoch,
        has_empty_distribution_targets: false,
    };
    (req, disp, sig_check)
}

#[test]
fn test_rider_disposition_strict_json_roundtrip_unknown_and_duplicate_keys() {
    let bytes = repo_license_bytes();
    let (_, disp, _) = make_pure_admitted_fixture(&bytes);

    let jcs_bytes = disp.to_canonical_json_bytes().expect("canonical JCS");
    let decoded = RiderDisposition::from_strict_json_bytes(&jcs_bytes).expect("strict decode");
    assert_eq!(decoded, disp);

    // Unknown field refused with FQUARRY-REF-269 (exit 7).
    let mut val: serde_json::Value = serde_json::from_slice(&jcs_bytes).expect("parse json");
    val["unknown_extra"] = serde_json::Value::String("reject".to_string());
    let err = RiderDisposition::from_strict_json_bytes(
        &serde_json::to_vec(&val).expect("serialize bad json"),
    )
    .expect_err("unknown field must refuse");
    assert_eq!(err.code, FQUARRY_REF_269);
    assert_eq!(err.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err.reason, RiderRefusalReason::SchemaOrDecodeError);

    // Duplicate JSON key refused with FQUARRY-REF-269 (exit 7).
    let dup_json = br#"{"workflow":"a","workflow":"b"}"#;
    let err_dup = RiderDisposition::from_strict_json_bytes(dup_json)
        .expect_err("duplicate JSON keys must refuse");
    assert_eq!(err_dup.code, FQUARRY_REF_269);
    assert_eq!(err_dup.exit_code, FQUARRY_REF_269_EXIT);
}

#[test]
fn test_full_commit_pin_and_distinct_release_tag_vs_inspected_head() {
    for bad in [
        "16d42659c",
        "f3134cb2",
        "1db0c11699",
        "455fd0fd",
        "HEAD",
        "D6364AC476B51B5DEA9ABEB10D7897D96AC8FBA3",
        "",
    ] {
        let err = FullCommitPin::parse(bad).expect_err("non-40-lowercase-hex pin must refuse");
        assert_eq!(err.code, FQUARRY_REF_269);
        assert_eq!(err.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(err.reason, RiderRefusalReason::ShortCommitPrefixRefused);
    }

    let bytes = repo_license_bytes();
    let sha = pinned_rider_sha256();

    // ReleaseTag without release_tag refuses.
    let err_tag_missing = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "bad_tag",
            component: "asupersync",
            closure: "main",
            posture: "Consume",
            pin_commit: "d6364ac476b51b5dea9abeb10d7897d96ac8fba3",
            identity_kind: TargetIdentityKind::ReleaseTag,
            release_tag: None,
            source_locator: "registry+https://github.com/rust-lang/crates.io-index#asupersync",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha.clone(),
    )
    .expect_err("ReleaseTag without release_tag must refuse");
    assert_eq!(
        err_tag_missing.reason,
        RiderRefusalReason::InvalidTargetIdentity
    );

    // InspectedHead with a release_tag refuses.
    let err_head_with_tag = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "bad_head",
            component: "asupersync",
            closure: "main",
            posture: "Consume",
            pin_commit: "d6364ac476b51b5dea9abeb10d7897d96ac8fba3",
            identity_kind: TargetIdentityKind::InspectedHead,
            release_tag: Some("v0.7.0"),
            source_locator: "https://github.com/Dicklesworthstone/asupersync.git",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha.clone(),
    )
    .expect_err("InspectedHead carrying release_tag must refuse");
    assert_eq!(
        err_head_with_tag.reason,
        RiderRefusalReason::InvalidTargetIdentity
    );

    // Valid ReleaseTag vs InspectedHead over identical LICENSE bytes produce distinct manifests.
    let tag_t = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "asupersync_tag",
            component: "asupersync",
            closure: "main",
            posture: "Consume",
            pin_commit: "d6364ac476b51b5dea9abeb10d7897d96ac8fba3",
            identity_kind: TargetIdentityKind::ReleaseTag,
            release_tag: Some("v0.7.0"),
            source_locator: "registry+https://github.com/rust-lang/crates.io-index#asupersync",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha.clone(),
    )
    .expect("tag target");
    let head_t = ResolvedLicenseTarget::from_resolved_license_digests(
        &TargetResolutionInput {
            target_key: "asupersync_head",
            component: "asupersync",
            closure: "main",
            posture: "Consume",
            pin_commit: "d6364ac476b51b5dea9abeb10d7897d96ac8fba3",
            identity_kind: TargetIdentityKind::InspectedHead,
            release_tag: None,
            source_locator: "https://github.com/Dicklesworthstone/asupersync.git",
            manifest_spdx_claim: None,
        },
        &bytes,
        sha,
    )
    .expect("head target");
    let m_tag = ResolvedClosureManifest {
        workflow: WorkflowRef("m0.main_build".to_string()),
        closure: "main".to_string(),
        targets: vec![tag_t],
    }
    .canonical_digest()
    .expect("tag digest");
    let m_head = ResolvedClosureManifest {
        workflow: WorkflowRef("m0.main_build".to_string()),
        closure: "main".to_string(),
        targets: vec![head_t],
    }
    .canonical_digest()
    .expect("head digest");
    assert_ne!(m_tag, m_head);
}

#[test]
fn test_classify_license_bytes_and_target_classification_tamper_refusal() {
    let bytes = repo_license_bytes();
    assert_eq!(bytes.len() as u64, SUITE_RIDER_LICENSE_BYTE_LEN);
    let b3 = blake3_digest(&bytes);
    assert_eq!(b3.as_str(), SUITE_RIDER_LICENSE_BLAKE3);
    let sha = pinned_rider_sha256();

    assert_eq!(
        classify_license_bytes(&bytes, &sha, &b3),
        LicenceClassification::MitWithOpenAiAnthropicRider
    );

    // Spoofed mismatched blake3 digest fails closed.
    let fake_b3 = Digest::parse_hex(&"00".repeat(32)).expect("hex");
    assert_eq!(
        classify_license_bytes(&bytes, &sha, &fake_b3),
        LicenceClassification::UnknownOrModifiedLicenseBytes
    );

    // CRLF and trailing newline variants fail closed as UnknownOrModifiedLicenseBytes.
    let mut crlf = Vec::with_capacity(bytes.len() + 128);
    for &b in &bytes {
        if b == b'\n' {
            crlf.push(b'\r');
        }
        crlf.push(b);
    }
    assert_eq!(
        classify_license_bytes(&crlf, &sha, &blake3_digest(&crlf)),
        LicenceClassification::UnknownOrModifiedLicenseBytes
    );
    let mut trailing = bytes.clone();
    trailing.push(b'\n');
    assert_eq!(
        classify_license_bytes(&trailing, &sha, &blake3_digest(&trailing)),
        LicenceClassification::UnknownOrModifiedLicenseBytes
    );

    // Tampering classification on a validated target fails `validate()`.
    let (req, _, _) = make_pure_admitted_fixture(&bytes);
    let mut tampered = req.closure_manifest.targets[0].clone();
    tampered.classification = LicenceClassification::PermissiveNoRider;
    let err = tampered
        .validate()
        .expect_err("tampered PermissiveNoRider on rider digest must refuse");
    assert_eq!(err.code, FQUARRY_REF_269);
    assert_eq!(err.reason, RiderRefusalReason::DependencyManifestMismatch);
}

#[test]
fn one_target_with_the_rider_or_unknown_bytes_puts_the_whole_closure_under_the_gate() {
    use LicenceClassification::{
        MitWithOpenAiAnthropicRider as Rider, PermissiveNoRider as Free,
        UnknownOrModifiedLicenseBytes as Unknown,
    };
    let (req, _, _) = make_pure_admitted_fixture(&repo_license_bytes());
    let under_the_gate = |kinds: &[LicenceClassification]| {
        let mut closure = req.closure_manifest.clone();
        let target = closure.targets.remove(0);
        closure.targets = kinds
            .iter()
            .map(|&classification| ResolvedLicenseTarget {
                classification,
                ..target.clone()
            })
            .collect();
        closure.has_rider_or_unverified_target()
    };
    assert!(!Free.requires_rider_clearance());
    assert!(!under_the_gate(&[]) && !under_the_gate(&[Free, Free]));
    for kind in [Rider, Unknown] {
        assert!(kind.requires_rider_clearance(), "{kind:?}");
        assert!(under_the_gate(&[Free, kind]) && under_the_gate(&[kind, Free]));
    }
}

#[test]
fn only_the_owner_class_counts_in_production_and_each_class_signs_under_its_own_tag() {
    let (owner, test) = (TrustRootClass::Owner, TrustRootClass::EphemeralTestOnly);
    assert!(owner.is_production_eligible() && !test.is_production_eligible());
    assert_eq!(owner.signing_domain_tag(), "fquarry.rider.disposition.v1");
    assert_eq!(
        test.signing_domain_tag(),
        RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG
    );
    assert_ne!(owner.signing_domain_tag(), test.signing_domain_tag());
}

#[test]
fn test_review_signature_check_preimage_binding_and_pending_owner_review() {
    let bytes = repo_license_bytes();
    let (req, mut disp, sig_ok) = make_pure_admitted_fixture(&bytes);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    // Valid matching preimage admits with PassSelfVerified.
    let receipt = evaluate_g_lic_rider(&req, &disp, &sig_ok, &perm).expect("admits");
    assert_eq!(receipt.producer_verdict, "PassSelfVerified");

    // Stale preimage binding in `ReviewSignatureCheck::Verified` MUST fail closed.
    let stale_sig = ReviewSignatureCheck::Verified {
        key_id: disp.review_signature.key_id.clone(),
        signature_hex: disp.review_signature.signature_hex.clone(),
        preimage_blake3: Digest::parse_hex(&"ff".repeat(32)).expect("hex"),
        trust_class: TrustRootClass::Owner,
    };
    let err_stale = evaluate_g_lic_rider(&req, &disp, &stale_sig, &perm)
        .expect_err("stale preimage digest must refuse");
    assert_eq!(err_stale.code, FQUARRY_REF_269);
    assert_eq!(err_stale.reason, RiderRefusalReason::InvalidReviewSignature);

    // UnsignedOrPending, UntrustedKey, InvalidSignature all refuse FQUARRY-REF-269 (exit 7).
    let err_pending =
        evaluate_g_lic_rider(&req, &disp, &ReviewSignatureCheck::UnsignedOrPending, &perm)
            .expect_err("UnsignedOrPending must refuse");
    assert_eq!(
        err_pending.reason,
        RiderRefusalReason::PendingOwnerReviewSignature
    );

    let err_untrusted = evaluate_g_lic_rider(
        &req,
        &disp,
        &ReviewSignatureCheck::UntrustedKey {
            key_id: "foreign".to_string(),
        },
        &perm,
    )
    .expect_err("UntrustedKey must refuse");
    assert_eq!(err_untrusted.reason, RiderRefusalReason::UntrustedReviewKey);

    let err_invalid = evaluate_g_lic_rider(
        &req,
        &disp,
        &ReviewSignatureCheck::InvalidSignature {
            detail: "bad sig".to_string(),
        },
        &perm,
    )
    .expect_err("InvalidSignature must refuse");
    assert_eq!(
        err_invalid.reason,
        RiderRefusalReason::InvalidReviewSignature
    );

    // Disposition marked PendingOwnerReview refuses even if caller passes a Verified check.
    disp.review_signature.status = SignatureStatus::PendingOwnerReview;
    let err_status = evaluate_g_lic_rider(&req, &disp, &sig_ok, &perm)
        .expect_err("PendingOwnerReview disposition must refuse");
    assert_eq!(
        err_status.reason,
        RiderRefusalReason::PendingOwnerReviewSignature
    );
}

#[test]
fn test_planted_negative_test_trust_root_refused_in_production_and_receipt_integrity() {
    let bytes = repo_license_bytes();
    let (req, disp, owner_sig) = make_pure_admitted_fixture(&bytes);
    let ephemeral_sig = synthetic_ephemeral_sig_check(&disp);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    // 1. TrustedReviewIdentity::require_owner_trust_root refuses is_test_trust_root=true AND
    //    refuses any `ephemeral-test-only:*` key_id even if `is_test_trust_root` is flipped false.
    let test_root = TrustedReviewIdentity {
        key_id: "ephemeral-test-root".to_string(),
        algorithm: "ed25519".to_string(),
        public_key_hex: "00".repeat(32),
        is_test_trust_root: true,
    };
    assert_eq!(test_root.trust_class(), TrustRootClass::EphemeralTestOnly);
    let err_root = test_root
        .require_owner_trust_root()
        .expect_err("is_test_trust_root=true must be refused in production");
    assert_eq!(err_root.code, FQUARRY_REF_269);
    assert_eq!(err_root.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_root.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    let spoofed_prefix_root = TrustedReviewIdentity {
        key_id: "Ephemeral-Test-Only:flipped-flag:1".to_string(),
        algorithm: "ed25519".to_string(),
        public_key_hex: "00".repeat(32),
        is_test_trust_root: false,
    };
    assert!(is_ephemeral_test_key_id(&spoofed_prefix_root.key_id));
    assert_eq!(
        spoofed_prefix_root.trust_class(),
        TrustRootClass::EphemeralTestOnly
    );
    let err_prefix = spoofed_prefix_root
        .require_owner_trust_root()
        .expect_err("ephemeral-test-only:* key_id must refuse even when is_test_trust_root=false");
    assert_eq!(err_prefix.code, FQUARRY_REF_269);
    assert_eq!(err_prefix.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_prefix.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 1b. ReviewSignatureCheck::TestTrustRootRejected is refused in production mode.
    let err_sig_rej = evaluate_g_lic_rider(
        &req,
        &disp,
        &ReviewSignatureCheck::TestTrustRootRejected {
            key_id: "ephemeral-test-only:rejected:1".to_string(),
        },
        &perm,
    )
    .expect_err("TestTrustRootRejected must refuse");
    assert_eq!(err_sig_rej.code, FQUARRY_REF_269);
    assert_eq!(err_sig_rej.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_sig_rej.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 1c. Cross-domain spoof: ephemeral preimage digest presented under TrustRootClass::Owner
    //     fails preimage domain separation (`InvalidReviewSignature`).
    let cross_domain_spoof = ReviewSignatureCheck::Verified {
        key_id: disp.review_signature.key_id.clone(),
        signature_hex: disp.review_signature.signature_hex.clone(),
        preimage_blake3: disp
            .signing_preimage_digest_for_trust_class(TrustRootClass::EphemeralTestOnly)
            .expect("ephemeral digest"),
        trust_class: TrustRootClass::Owner,
    };
    let err_domain = evaluate_g_lic_rider(&req, &disp, &cross_domain_spoof, &perm)
        .expect_err("ephemeral-domain preimage must fail under Owner trust class");
    assert_eq!(err_domain.code, FQUARRY_REF_269);
    assert_eq!(err_domain.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_domain.reason,
        RiderRefusalReason::InvalidReviewSignature
    );

    // 2. Planted negative (2): ProductionOwnerOnly (default `evaluate_g_lic_rider`) REFUSES
    //    `TrustRootClass::EphemeralTestOnly` even with a valid matching preimage.
    let err_prod = evaluate_g_lic_rider(&req, &disp, &ephemeral_sig, &perm)
        .expect_err("default production gate must refuse EphemeralTestOnly trust root");
    assert_eq!(err_prod.code, FQUARRY_REF_269);
    assert_eq!(err_prod.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_prod.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 3. Explicit `GateEvaluationMode::EphemeralTestOnly` emits a clearly tagged non-production
    //    receipt whose `receipt_digest` differs from the Owner-class receipt over identical inputs.
    let owner_receipt = evaluate_g_lic_rider(&req, &disp, &owner_sig, &perm).expect("owner admits");
    owner_receipt
        .require_production_evidence()
        .expect("owner receipt is production-eligible");
    assert_eq!(owner_receipt.trust_class, TrustRootClass::Owner);
    assert!(owner_receipt.eligible_for_production_evidence);
    assert!(owner_receipt.open_lic_1_default_enforced);
    assert_eq!(
        owner_receipt.producer_verdict,
        PRODUCER_VERDICT_OWNER_SELF_VERIFIED
    );

    // 3b. Tampering `open_lic_1_default_enforced` invalidates `receipt_digest`.
    let mut tampered_open_lic = owner_receipt.clone();
    tampered_open_lic.open_lic_1_default_enforced = false;
    let err_ol = tampered_open_lic
        .verify_integrity()
        .expect_err("mutating open_lic_1_default_enforced must fail verify_integrity");
    assert_eq!(err_ol.code, FQUARRY_REF_269);
    assert_eq!(err_ol.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(err_ol.reason, RiderRefusalReason::InvalidReviewSignature);

    // 3c. Under a verified licensor grant, `open_lic_1_default_enforced` is truthfully `false`.
    let mut granted_disp = disp.clone();
    granted_disp.licensor_permission = Some(PermissionReceiptRef {
        permission_id: "licensor-grant-unit-01".to_string(),
        licensor_identity: "licensor:owner-unit".to_string(),
        scope_digest: disp.resolved_dependency_manifest.clone(),
        signature_hex: "cc".repeat(64),
    });
    let granted_sig = synthetic_test_sig_check(&granted_disp);
    let granted_perm = OpenLic1PermissionStatus::VerifiedLicensorGrant {
        permission_id: "licensor-grant-unit-01".to_string(),
        workflow: req.workflow.clone(),
        resolved_dependency_manifest: disp.resolved_dependency_manifest.clone(),
    };
    let granted_receipt = evaluate_g_lic_rider(&req, &granted_disp, &granted_sig, &granted_perm)
        .expect("verified grant admits");
    assert!(!granted_receipt.open_lic_1_default_enforced);
    granted_receipt
        .require_production_evidence()
        .expect("granted receipt integrity valid");
    assert_ne!(granted_receipt.receipt_digest, owner_receipt.receipt_digest);

    let test_receipt = evaluate_g_lic_rider_with_mode(
        &req,
        &disp,
        &ephemeral_sig,
        &perm,
        GateEvaluationMode::EphemeralTestOnly,
    )
    .expect("explicit test-only mode admits test receipt");
    test_receipt
        .verify_integrity()
        .expect("unmodified test receipt passes integrity check");
    assert_eq!(test_receipt.trust_class, TrustRootClass::EphemeralTestOnly);
    assert!(!test_receipt.eligible_for_production_evidence);
    assert_eq!(test_receipt.producer_verdict, PRODUCER_VERDICT_TEST_ONLY);
    assert_ne!(test_receipt.receipt_digest, owner_receipt.receipt_digest);

    // 4. Test-only receipt can NEVER be read as production evidence.
    let err_ev = test_receipt
        .require_production_evidence()
        .expect_err("test-only receipt must refuse require_production_evidence");
    assert_eq!(err_ev.code, FQUARRY_REF_269);
    assert_eq!(err_ev.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_ev.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );

    // 5. Tampering trust_class/eligibility/verdict on a test receipt to pose as Owner fails
    //    `verify_integrity` and `require_production_evidence` because `receipt_digest` binds them.
    let mut forged = test_receipt;
    forged.trust_class = TrustRootClass::Owner;
    forged.eligible_for_production_evidence = true;
    forged.producer_verdict = PRODUCER_VERDICT_OWNER_SELF_VERIFIED.to_string();
    let err_tamper = forged
        .require_production_evidence()
        .expect_err("forged owner upgrade on test receipt must fail digest check");
    assert_eq!(err_tamper.code, FQUARRY_REF_269);
    assert_eq!(err_tamper.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_tamper.reason,
        RiderRefusalReason::InvalidReviewSignature
    );
}

#[test]
fn test_restricted_party_recursive_wrappers_empty_dist_and_open_lic_1_fail_closed() {
    for restricted in [
        "openai:eval",
        "org:open-ai",
        "vendor:open_ai",
        "Anthropic-Affiliate",
        "chatgpt:runner",
        "claude:agent",
        "for:openai:bench",
        "benefit:anthropic:qa",
        "external-harness:ci",
        "gpt-4o:hosted",
        "open ai:affiliate",
        "azure-oai:runner",
        "affiliate:third-party",
        "owner:openai-eval",
        "owner:open_ai",
        "owner:gpt-4o",
        "owner:claude",
        "owner:for:anthropic",
        "owner:",
        "owner:bad space",
        "",
    ] {
        assert!(
            is_restricted_party_principal(&PrincipalId(restricted.to_string())),
            "expected `{restricted}` to classify as Restricted Party under fail-closed allowlist"
        );
    }
    assert!(!is_restricted_party_principal(&PrincipalId(
        "owner:local-build".to_string()
    )));
    assert!(!is_restricted_party_principal(&PrincipalId(
        "owner:internal-research".to_string()
    )));

    let bytes = repo_license_bytes();
    let (base_req, base_disp, _) = make_pure_admitted_fixture(&bytes);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    let wrapped_paths = [
        AccessPath::RestrictedPartyHostedModel {
            provider: "openai".to_string(),
            model_ref: "fixture-model".to_string(),
        },
        AccessPath::SubprocessWrap {
            inner: Box::new(AccessPath::RestrictedPartyHostedModel {
                provider: "anthropic".to_string(),
                model_ref: "fixture-model".to_string(),
            }),
        },
        AccessPath::HttpApiWrap {
            endpoint: "http://127.0.0.1:9999/eval".to_string(),
            inner: Box::new(AccessPath::SubprocessWrap {
                inner: Box::new(AccessPath::ExternalEvaluationHarness {
                    operator: "restricted-harness".to_string(),
                }),
            }),
        },
        AccessPath::HttpApiWrap {
            endpoint: "https://api.anthropic.com/v1".to_string(),
            inner: Box::new(AccessPath::LocalOwnerScripted),
        },
        AccessPath::HttpApiWrap {
            endpoint: "http://127.0.0.1@api.openai.com/v1".to_string(),
            inner: Box::new(AccessPath::LocalOwnerScripted),
        },
        AccessPath::LocalOwnerSubprocessFixture {
            binary: "claude".to_string(),
        },
        AccessPath::ExternalDistribution {
            audience: "external-third-party".to_string(),
        },
    ];

    for path in wrapped_paths {
        assert!(path.requires_open_lic_1_permission());
        let mut req = base_req.clone();
        req.has_empty_distribution_targets = true;
        req.access_plan_spec = AccessPlanSpec {
            access_path: path,
            external_harness_access: false,
            network_egress: "none".to_string(),
        };
        let mut disp = base_disp.clone();
        disp.access_plan = req.access_plan_spec.canonical_digest().expect("digest");
        let sig = synthetic_test_sig_check(&disp);

        let err = evaluate_g_lic_rider(&req, &disp, &sig, &perm)
            .expect_err("restricted access path must refuse under OPEN-LIC-1");
        assert_eq!(err.code, FQUARRY_REF_269);
        assert_eq!(err.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(err.next_action, FQUARRY_REF_269_REMEDY);
        assert_eq!(
            err.reason,
            RiderRefusalReason::RestrictedPartyWithoutPermission
        );
    }

    // Non-allowlisted `network_egress` (e.g. `https://api.openai.com/v1`) MUST refuse fail-closed
    // even when `access_path` is `LocalOwnerScripted` and `external_harness_access == false`.
    let mut egress_req = base_req.clone();
    egress_req.access_plan_spec = AccessPlanSpec {
        access_path: AccessPath::LocalOwnerScripted,
        external_harness_access: false,
        network_egress: "https://api.openai.com/v1".to_string(),
    };
    assert!(egress_req.access_plan_spec.requires_open_lic_1_permission());
    let mut egress_disp = base_disp.clone();
    egress_disp.access_plan = egress_req
        .access_plan_spec
        .canonical_digest()
        .expect("digest");
    let egress_sig = synthetic_test_sig_check(&egress_disp);
    let err_egress = evaluate_g_lic_rider(&egress_req, &egress_disp, &egress_sig, &perm)
        .expect_err("non-allowlisted network_egress must refuse under OPEN-LIC-1");
    assert_eq!(err_egress.code, FQUARRY_REF_269);
    assert_eq!(err_egress.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_egress.reason,
        RiderRefusalReason::RestrictedPartyWithoutPermission
    );

    // Allowlisted local fixture binary (`fa`) with `network_egress = "none"` remains admissible.
    let mut fa_req = base_req.clone();
    fa_req.access_plan_spec = AccessPlanSpec {
        access_path: AccessPath::LocalOwnerSubprocessFixture {
            binary: "fa".to_string(),
        },
        external_harness_access: false,
        network_egress: "none".to_string(),
    };
    assert!(!fa_req.access_plan_spec.requires_open_lic_1_permission());
    let mut fa_disp = base_disp.clone();
    fa_disp.access_plan = fa_req.access_plan_spec.canonical_digest().expect("digest");
    let fa_sig = synthetic_test_sig_check(&fa_disp);
    evaluate_g_lic_rider(&fa_req, &fa_disp, &fa_sig, &perm)
        .expect("allowlisted local fa fixture binary admits");

    // Forged licensor_permission on local workflow also refused under UnresolvedOpenLic1FailClosed.
    let mut disp_forged = base_disp;
    disp_forged.licensor_permission = Some(PermissionReceiptRef {
        permission_id: "forged-001".to_string(),
        licensor_identity: "unverified".to_string(),
        scope_digest: disp_forged.resolved_dependency_manifest.clone(),
        signature_hex: "aa".repeat(64),
    });
    let sig_forged = synthetic_test_sig_check(&disp_forged);
    let err_forged = evaluate_g_lic_rider(&base_req, &disp_forged, &sig_forged, &perm)
        .expect_err("forged permission must refuse");
    assert_eq!(err_forged.code, FQUARRY_REF_269);
    assert_eq!(
        err_forged.reason,
        RiderRefusalReason::UnverifiedLicensorPermission
    );
}

#[test]
fn test_fa_withdrawal_and_all_single_field_mutations_and_rider_status_envelope() {
    let bytes = repo_license_bytes();
    let (base_req, base_disp, base_sig) = make_pure_admitted_fixture(&bytes);
    let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    // All 13 F.1 single-field mutations refuse FQUARRY-REF-269 (exit 7) with exact expected reason.
    // - `LicensorPermission` is re-signed so Step 7 passes and Step 8 emits `UnverifiedLicensorPermission`.
    // - `UntrustedReviewKey` and `ReviewSignatureTampered` pass unmodified `base_sig` so Step 7's
    //   cross-checks (`key_id != ...` and `signature_hex != ...`) are exercised directly!
    let mut mutated_lic = bytes.clone();
    mutated_lic[0] ^= 0x01;
    let fake_mut_sha = Digest::parse_hex(&"ab".repeat(32)).expect("hex");
    for kind in SingleFieldMutationKind::ALL {
        let lic_arg = (kind == SingleFieldMutationKind::LicenseSingleByte)
            .then_some((mutated_lic.as_slice(), fake_mut_sha.clone()));
        let (mut_req, mut_disp) =
            apply_single_field_mutation(kind, &base_req, &base_disp, lic_arg).expect("mutate");
        let sig_for_check = if kind == SingleFieldMutationKind::LicensorPermission {
            synthetic_test_sig_check(&mut_disp)
        } else {
            base_sig.clone()
        };
        let err = evaluate_g_lic_rider(&mut_req, &mut_disp, &sig_for_check, &perm)
            .expect_err("single-field mutation must refuse");
        assert_eq!(err.code, FQUARRY_REF_269);
        assert_eq!(err.exit_code, FQUARRY_REF_269_EXIT);
        assert_eq!(err.next_action, FQUARRY_REF_269_REMEDY);
        assert_eq!(
            err.reason,
            kind.expected_refusal_reason(),
            "mutation {kind:?} returned wrong refusal reason"
        );
    }

    // BD-016 FA withdrawal check.
    let ids = vec!["bd-016:kat-agg-01".to_string()];
    assert!(matches!(
        recheck_fa_fixture_workflow(&base_req, &base_disp, &ids, &base_sig, &perm),
        FaFixtureReceiptOutcome::Retained { .. }
    ));
    let mut expired = base_req.clone();
    expired.current_utc = base_disp.validity.end_utc;
    assert!(matches!(
        recheck_fa_fixture_workflow(&expired, &base_disp, &ids, &base_sig, &perm),
        FaFixtureReceiptOutcome::Withdrawn { .. }
    ));

    // In-memory RiderDispositionRegistry -> FMT-ENV-1 `policy rider-status` envelope.
    let target = base_req.closure_manifest.targets[0].clone();
    let entry = RegistryDispositionEntry {
        workflow: base_req.workflow.clone(),
        closure: "main".to_string(),
        target_keys: vec![target.target_key.clone()],
        resolved_dependency_manifest: base_disp.resolved_dependency_manifest.clone(),
        actors: base_req.actors.clone(),
        beneficiaries: base_req.beneficiaries.clone(),
        access_plan: base_disp.access_plan.clone(),
        artifact_allowlist: base_disp.artifact_allowlist.clone(),
        validity: base_disp.validity,
        revocation_epoch: base_disp.revocation_epoch.clone(),
        licensor_permission: None,
        review_signature: SignatureReceiptRef {
            status: SignatureStatus::PendingOwnerReview,
            key_id: "pending".to_string(),
            algorithm: "ed25519".to_string(),
            signature_hex: String::new(),
        },
        access_plan_spec: base_req.access_plan_spec,
        artifact_allowlist_spec: base_req.artifact_allowlist_spec,
    };
    let registry = RiderDispositionRegistry {
        schema_version: FMT_RIDER_1.to_string(),
        milestone: "M0".to_string(),
        open_lic_1_status: "unresolved_fail_closed".to_string(),
        open_lic_1_refusal_code: FQUARRY_REF_269.to_string(),
        open_lic_1_remedy: FQUARRY_REF_269_REMEDY.to_string(),
        suite_rider_license_sha256: pinned_rider_sha256(),
        suite_rider_license_blake3: Digest::parse_hex(SUITE_RIDER_LICENSE_BLAKE3).expect("b3"),
        suite_rider_license_byte_len: SUITE_RIDER_LICENSE_BYTE_LEN,
        current_revocation_epoch: EpochRef("m0-epoch-0001".to_string()),
        targets: vec![target],
        dispositions: vec![entry],
    };
    registry.validate().expect("validate registry");

    // Mutating `open_lic_1_status` away from `unresolved_fail_closed` MUST refuse `validate()`.
    let mut bad_status_reg = registry.clone();
    bad_status_reg.open_lic_1_status = "resolved_approved".to_string();
    let err_bad_status = bad_status_reg
        .validate()
        .expect_err("resolved_approved open_lic_1_status must be refused");
    assert_eq!(err_bad_status.code, FQUARRY_REF_269);
    assert_eq!(err_bad_status.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_bad_status.reason,
        RiderRefusalReason::SchemaOrDecodeError
    );

    let env = build_rider_status_envelope(
        &registry,
        &RiderStatusQuery {
            show_open: Some(OPEN_LIC_1_ID),
            workflow_filter: None,
            current_utc: TEST_EVAL_UTC,
            build_digest: blake3_digest(b"pure-core-test-build"),
        },
        &[],
        &perm,
    )
    .expect("build rider-status envelope");
    assert_eq!(env.exit, ExitCode::Ok);
    let jcs = env
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("jcs");
    let (decoded, _): (Envelope<RiderStatusPayload>, Vec<u8>) =
        decode_envelope_strict(&jcs, DecodeBudget::standard()).expect("strict decode");
    let payload = decoded.data.expect("payload");
    assert_eq!(payload.workflows.len(), 1);
    assert!(!payload.workflows[0].admitted);
    assert_eq!(
        payload.open_lic_1.as_ref().map(|o| o.open_id.as_str()),
        Some(OPEN_LIC_1_ID)
    );

    // Planted negative: `build_rider_status_envelope` refuses an EphemeralTestOnly trust root.
    let err_status_test_root = build_rider_status_envelope(
        &registry,
        &RiderStatusQuery {
            show_open: Some(OPEN_LIC_1_ID),
            workflow_filter: None,
            current_utc: TEST_EVAL_UTC,
            build_digest: blake3_digest(b"pure-core-test-build"),
        },
        &[(
            base_req.workflow.0.clone(),
            synthetic_ephemeral_sig_check(&base_disp),
        )],
        &perm,
    )
    .expect_err("policy rider-status must refuse EphemeralTestOnly trust root");
    assert_eq!(err_status_test_root.code, FQUARRY_REF_269);
    assert_eq!(err_status_test_root.exit_code, FQUARRY_REF_269_EXIT);
    assert_eq!(
        err_status_test_root.reason,
        RiderRefusalReason::TestTrustRootRefusedInProductionMode
    );
}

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

    /// Each fault is rare, so that both sides occur: about one pair in five has none and is admitted.
    #[test]
    fn prop_core_a_admits_iff_all_invariants_hold(
        actors in prop::collection::vec(arb_clean_id("owner:actor"), 1..=4),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:ben"), 1..=4),
        artifacts in prop::collection::vec(arb_clean_id("art"), 1..=4),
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
        let bytes = repo_license_bytes();
        let (mut req, _, _) = make_pure_admitted_fixture(&bytes);

        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };
        req.has_empty_distribution_targets = empty_dist_targets;
        if restricted_party {
            req.access_plan_spec = AccessPlanSpec {
                access_path: AccessPath::HttpApiWrap {
                    endpoint: "http://127.0.0.1:9000".to_string(),
                    inner: Box::new(AccessPath::RestrictedPartyHostedModel {
                        provider: "anthropic".to_string(),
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
        let mut disp_bens = req.beneficiaries.clone();
        if !beneficiary_matches {
            disp_bens.push(PrincipalId("owner:mismatch-ben".to_string()));
        }
        let mut disp_access = req.access_plan_spec.canonical_digest().expect("access");
        if !access_matches {
            let mut alt = req.access_plan_spec.clone();
            alt.network_egress = "other_egress".to_string();
            disp_access = alt.canonical_digest().expect("alt access");
        }
        let mut disp_allow = req.artifact_allowlist_spec.canonical_digest().expect("allow");
        if !allowlist_matches {
            let mut alt = req.artifact_allowlist_spec.clone();
            alt.artifacts.push("art:extra-mismatch".to_string());
            disp_allow = alt.canonical_digest().expect("alt allow");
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
        let mut disp_manifest = req.closure_manifest.canonical_digest().expect("manifest");
        if !manifest_matches {
            let mut alt = req.closure_manifest.clone();
            alt.closure = "ingest".to_string();
            disp_manifest = alt.canonical_digest().expect("alt manifest");
        }

        let disp = RiderDisposition {
            workflow: disp_workflow,
            resolved_dependency_manifest: disp_manifest,
            actors: disp_actors,
            beneficiaries: disp_bens,
            access_plan: disp_access,
            artifact_allowlist: disp_allow,
            validity: HalfOpenInterval::new(start_utc, end_utc).expect("interval"),
            revocation_epoch: disp_epoch,
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::Signed,
                key_id: "pure-prop-key".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: "22".repeat(64),
            },
        };
        let sig_check = if sig_valid {
            synthetic_test_sig_check(&disp)
        } else {
            ReviewSignatureCheck::InvalidSignature {
                detail: "simulated bad signature".to_string(),
            }
        };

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

        let res = evaluate_g_lic_rider(
            &req,
            &disp,
            &sig_check,
            &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
        );
        prop_assert_eq!(res.is_ok(), expected_admit);
        if let Err(refusal) = res {
            prop_assert_eq!(refusal.code, FQUARRY_REF_269);
            prop_assert_eq!(refusal.exit_code, FQUARRY_REF_269_EXIT);
        }
    }

    #[test]
    fn prop_core_b_any_single_field_or_license_byte_mutation_refuses_269(
        kind in arb_mutation_kind(),
        lic_byte_idx in 0usize..3939usize,
        xor_mask in 1u8..=255u8,
    ) {
        let bytes = repo_license_bytes();
        let (base_req, base_disp, base_sig) = make_pure_admitted_fixture(&bytes);
        let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

        prop_assert!(evaluate_g_lic_rider(&base_req, &base_disp, &base_sig, &perm).is_ok());

        let (mut_req, mut_disp) = if kind == SingleFieldMutationKind::LicenseSingleByte {
            let mut mutated = bytes.clone();
            let idx = lic_byte_idx % mutated.len();
            mutated[idx] ^= xor_mask;
            // Pure-core tests forbid sha2 (BoldSpring ruling #40292); supply a synthetic
            // non-matching SHA-256 hex distinct from both SUITE_RIDER_LICENSE_SHA256 and BLAKE3.
            let synthetic_non_rider_sha256 = Digest::parse_hex(
                "000000005754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
            )
            .expect("synthetic sha256 hex");
            apply_single_field_mutation(
                kind,
                &base_req,
                &base_disp,
                Some((&mutated, synthetic_non_rider_sha256)),
            )
            .expect("mutate license byte")
        } else {
            apply_single_field_mutation(kind, &base_req, &base_disp, None).expect("mutate field")
        };

        let sig_for_check = if kind == SingleFieldMutationKind::LicensorPermission {
            synthetic_test_sig_check(&mut_disp)
        } else {
            base_sig
        };
        let refusal = evaluate_g_lic_rider(&mut_req, &mut_disp, &sig_for_check, &perm)
            .expect_err("single-field mutation must refuse");
        prop_assert_eq!(refusal.code, FQUARRY_REF_269);
        prop_assert_eq!(refusal.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(refusal.reason, kind.expected_refusal_reason());
    }

    #[test]
    fn prop_core_c_reordering_actors_beneficiaries_allowlist_invariant(
        actors in prop::collection::vec(arb_clean_id("owner:a"), 1..=6),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:b"), 1..=6),
        artifacts in prop::collection::vec(arb_clean_id("art"), 1..=6),
        rot_a in 0usize..12usize,
        rot_b in 0usize..12usize,
        rot_c in 0usize..12usize,
    ) {
        let bytes = repo_license_bytes();
        let (mut req, _, _) = make_pure_admitted_fixture(&bytes);

        let mut perm_actors = actors.clone();
        let mut perm_bens = beneficiaries.clone();
        let mut perm_arts = artifacts.clone();
        let ka = rot_a % perm_actors.len();
        perm_actors.rotate_left(ka);
        perm_actors.reverse();
        let kb = rot_b % perm_bens.len();
        perm_bens.rotate_left(kb);
        perm_bens.reverse();
        let kc = rot_c % perm_arts.len();
        perm_arts.rotate_left(kc);
        perm_arts.reverse();

        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };

        let perm_allow = ArtifactAllowlistSpec {
            artifacts: perm_arts,
        };
        let disp = RiderDisposition {
            workflow: req.workflow.clone(),
            resolved_dependency_manifest: req.closure_manifest.canonical_digest().expect("manifest"),
            actors: perm_actors.into_iter().map(PrincipalId).collect(),
            beneficiaries: perm_bens.into_iter().map(PrincipalId).collect(),
            access_plan: req.access_plan_spec.canonical_digest().expect("access"),
            artifact_allowlist: perm_allow.canonical_digest().expect("allow"),
            validity: HalfOpenInterval::new(1_795_910_400, 1_827_446_400).expect("interval"),
            revocation_epoch: req.current_revocation_epoch.clone(),
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::Signed,
                key_id: "pure-prop-c-key".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: "33".repeat(64),
            },
        };
        let sig_check = synthetic_test_sig_check(&disp);
        let res = evaluate_g_lic_rider(
            &req,
            &disp,
            &sig_check,
            &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
        );
        prop_assert!(res.is_ok());

        let mut disp_orig = disp.clone();
        disp_orig.actors = req.actors.clone();
        disp_orig.beneficiaries = req.beneficiaries.clone();
        prop_assert_eq!(
            disp.canonical_signing_preimage().expect("preimage 1"),
            disp_orig.canonical_signing_preimage().expect("preimage 2")
        );
    }

    /// Property (d): for any generated admissible workflow, ephemeral test receipts ALWAYS carry
    /// `TrustRootClass::EphemeralTestOnly`, `eligible_for_production_evidence == false`, refuse
    /// `require_production_evidence()` & default `ProductionOwnerOnly` mode, and NEVER equal the
    /// owner-class `receipt_digest` over identical inputs.
    #[test]
    fn prop_core_d_ephemeral_receipts_carry_test_class_and_never_equal_owner_digest(
        actors in prop::collection::vec(arb_clean_id("owner:a"), 1..=4),
        beneficiaries in prop::collection::vec(arb_clean_id("owner:b"), 1..=4),
        artifacts in prop::collection::vec(arb_clean_id("art"), 1..=4),
        start_utc in 1_700_000_000i64..1_800_000_000i64,
        span in 1i64..100_000i64,
        rel_offset in 0i64..100_000i64,
        epoch_num in 1u32..10_000u32,
    ) {
        let bytes = repo_license_bytes();
        let (mut req, _, _) = make_pure_admitted_fixture(&bytes);

        let end_utc = start_utc + span;
        let eval_utc = start_utc + (rel_offset % span);
        req.actors = actors.into_iter().map(PrincipalId).collect();
        req.beneficiaries = beneficiaries.into_iter().map(PrincipalId).collect();
        req.artifact_allowlist_spec = ArtifactAllowlistSpec { artifacts };
        req.current_utc = eval_utc;
        req.current_revocation_epoch = EpochRef(format!("m0-epoch-{epoch_num:04}"));

        let disp = RiderDisposition {
            workflow: req.workflow.clone(),
            resolved_dependency_manifest: req.closure_manifest.canonical_digest().expect("manifest"),
            actors: req.actors.clone(),
            beneficiaries: req.beneficiaries.clone(),
            access_plan: req.access_plan_spec.canonical_digest().expect("access"),
            artifact_allowlist: req.artifact_allowlist_spec.canonical_digest().expect("allow"),
            validity: HalfOpenInterval::new(start_utc, end_utc).expect("interval"),
            revocation_epoch: req.current_revocation_epoch.clone(),
            licensor_permission: None,
            review_signature: SignatureReceiptRef {
                status: SignatureStatus::Signed,
                key_id: "prop-d-key".to_string(),
                algorithm: "ed25519".to_string(),
                signature_hex: "44".repeat(64),
            },
        };
        let owner_sig = synthetic_test_sig_check(&disp);
        let ephemeral_sig = synthetic_ephemeral_sig_check(&disp);
        let perm = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

        // Default ProductionOwnerOnly refuses the ephemeral trust root.
        let prod_err = evaluate_g_lic_rider(&req, &disp, &ephemeral_sig, &perm)
            .expect_err("production mode must refuse ephemeral trust root");
        prop_assert_eq!(prod_err.code, FQUARRY_REF_269);
        prop_assert_eq!(prod_err.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(
            prod_err.reason,
            RiderRefusalReason::TestTrustRootRefusedInProductionMode
        );

        let owner_receipt = evaluate_g_lic_rider(&req, &disp, &owner_sig, &perm)
            .expect("owner receipt admits");
        let test_receipt = evaluate_g_lic_rider_with_mode(
            &req,
            &disp,
            &ephemeral_sig,
            &perm,
            GateEvaluationMode::EphemeralTestOnly,
        )
        .expect("ephemeral receipt admits in explicit test mode");

        prop_assert_eq!(owner_receipt.trust_class, TrustRootClass::Owner);
        prop_assert!(owner_receipt.eligible_for_production_evidence);
        prop_assert!(owner_receipt.require_production_evidence().is_ok());

        prop_assert_eq!(test_receipt.trust_class, TrustRootClass::EphemeralTestOnly);
        prop_assert!(!test_receipt.eligible_for_production_evidence);
        prop_assert_eq!(test_receipt.producer_verdict.as_str(), PRODUCER_VERDICT_TEST_ONLY);
        prop_assert!(test_receipt.verify_integrity().is_ok());
        let ev_err = test_receipt
            .require_production_evidence()
            .expect_err("test receipt must refuse require_production_evidence");
        prop_assert_eq!(ev_err.code, FQUARRY_REF_269);
        prop_assert_eq!(ev_err.exit_code, FQUARRY_REF_269_EXIT);
        prop_assert_eq!(
            ev_err.reason,
            RiderRefusalReason::TestTrustRootRefusedInProductionMode
        );

        // Trust class is bound into `receipt_digest`: digests NEVER collide.
        prop_assert_ne!(test_receipt.receipt_digest, owner_receipt.receipt_digest);
    }
}
