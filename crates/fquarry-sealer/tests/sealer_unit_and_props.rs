#![forbid(unsafe_code)]
//! Comprehensive unit, live Unix-IPC, negative-control, and property tests for
//! `fquarry-sealer` (WP-05 / BD-012, GATE-SEAL-01).

use std::collections::BTreeSet;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::thread;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, WITNESS_ROSTER_SCHEMA, WitnessCheckpoint, WitnessRoster,
};
use fquarry_sealer::custody::{
    AuthorizedPrincipal, IpcRequestPayload, IpcResponse, IpcTrustTable, OsLayoutKind, OsLayoutSpec,
    OsPrincipalIdentity, PrincipalRole, SignedIpcEnvelope, audit_inherited_fds, bind_ipc_listener,
    check_os_layout, handle_ipc_request, probe_denied_file_read, send_signed_ipc_request,
    send_unauthenticated_ipc_probe, serve_one_connection, validate_launchd_plist,
};
use fquarry_sealer::open::{
    DisclosureChannel, PAIRS_PER_CHANNEL, ReleaseProjection, TOTAL_REGISTERED_PAIRS,
    extract_bundle_occurrences, project_channel_bytes, registered_equivalent_pairs,
    run_registered_pair_suite, scan_surfaces_for_secrets, verify_external_coverage,
};
use fquarry_sealer::seeds::{OpaqueHandle, SealedVault, SeedMaterial, derive_handle_salt};
use fquarry_sealer::truth::{
    AdmissionAllowlist, FrozenArtifactDescriptor, SealedActionRequest, SealedCustodyFixture,
    SealerEngine, m0_fixture_interpreter_digest, m0_fixture_schema_digest,
};
use fquarry_sealer::{
    FIXTURE_COVERAGE_NO_CLAIM, FQUARRY_REF_601, FQUARRY_REF_604, FQUARRY_REF_605, SEALER_BUDGET,
    domain_digest, encode_hex,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use proptest::prelude::*;
use tempfile::TempDir;

fn key_from_byte(seed_byte: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed_byte; 32])
}

fn sample_fixture() -> SealedCustodyFixture {
    SealedCustodyFixture::new_synthetic(
        SimRunId::new("run-m0-seal-unit").unwrap(),
        SimWorldId::new("world-01").unwrap(),
        EvidenceCutId::new("cut-m0-seal-01").unwrap(),
        "dispatch-two-load-ready-first",
        2,
        "TOP_SECRET_MARKER_ALPHA_9981",
        "SECRET_RESERVE_GRADE_PAYLOAD_7742",
        37,
    )
}

fn sample_action_request(occ: &str) -> SealedActionRequest {
    SealedActionRequest {
        occurrence: OccurrenceId::new(occ).unwrap(),
        effect: DomainEffectKey::new("eff-seal-01").unwrap(),
        transition: EffectTransitionKey::new("trn-seal-01").unwrap(),
        artifact: FrozenArtifactDescriptor::m0_valid_fixture("art-m0-unit", b"frozen-m0-policy"),
        action_code: "ready-first-dispatch".to_owned(),
        requested_loads: 2,
    }
}

fn make_trust_table(
    sealer_key: &SigningKey,
    agent_key: &SigningKey,
    auditor_key: &SigningKey,
) -> IpcTrustTable {
    let mut trust = IpcTrustTable::default();
    trust.insert(AuthorizedPrincipal {
        principal_id: "fqsealer".to_owned(),
        expected_uid: 2001,
        role: PrincipalRole::Sealer,
        key_id: "k-sealer".to_owned(),
        verifying_key_hex: encode_hex(sealer_key.verifying_key().as_bytes()),
    });
    trust.insert(AuthorizedPrincipal {
        principal_id: "fqagent".to_owned(),
        expected_uid: 2002,
        role: PrincipalRole::Agent,
        key_id: "k-agent".to_owned(),
        verifying_key_hex: encode_hex(agent_key.verifying_key().as_bytes()),
    });
    trust.insert(AuthorizedPrincipal {
        principal_id: "fqauditor".to_owned(),
        expected_uid: 2003,
        role: PrincipalRole::Auditor,
        key_id: "k-auditor".to_owned(),
        verifying_key_hex: encode_hex(auditor_key.verifying_key().as_bytes()),
    });
    trust
}

#[test]
fn sealed_vault_enforces_0700_dir_and_0600_files_and_redacts_seed_debug() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let vault = SealedVault::open(&sealed_dir).unwrap();

    let root_seed = SeedMaterial::from_bytes([0xAB; 32]);
    let debug_str = format!("{root_seed:?}");
    assert_eq!(debug_str, "SeedMaterial([REDACTED])");
    assert!(!debug_str.contains("abab"));

    let cut = EvidenceCutId::new("cut-seed-01").unwrap();
    let run = SimRunId::new("run-seed-01").unwrap();
    let world = SimWorldId::new("world-seed-01").unwrap();
    let salt = derive_handle_salt(&root_seed);
    let world_seed = root_seed.derive_world_seed(&run, &world, "custody");
    let (seed_ref, handle) = vault
        .store_world_seed(&cut, &run, &world, &world_seed, &salt)
        .unwrap();
    assert!(
        !handle
            .handle_id
            .contains(&world_seed.secret_hex_for_leak_scan())
    );

    let (loaded_seed, loaded_handle) = vault.load_world_seed(&cut, &seed_ref).unwrap();
    assert_eq!(loaded_seed, world_seed);
    assert_eq!(loaded_handle, handle);

    let private_file = vault
        .write_private_file("custody-note.json", b"{}")
        .unwrap();
    #[cfg(unix)]
    {
        assert_eq!(
            fs::metadata(&sealed_dir).unwrap().permissions().mode() & 0o7777,
            0o700
        );
        assert_eq!(
            fs::metadata(&private_file).unwrap().permissions().mode() & 0o7777,
            0o600
        );
    }

    // Path traversal outside sealed dir MUST refuse with FQUARRY-REF-604 (exit 7).
    let escape = vault
        .write_private_file("../escape.json", b"{}")
        .unwrap_err();
    assert_eq!((escape.code(), escape.exit_code()), (FQUARRY_REF_604, 7));

    // Planted world-readable sealed dir MUST fail closed with FQUARRY-REF-605 (exit 8).
    #[cfg(unix)]
    {
        fs::set_permissions(&sealed_dir, fs::Permissions::from_mode(0o755)).unwrap();
        let err = SealedVault::open_existing(&sealed_dir).unwrap_err();
        assert_eq!((err.code(), err.exit_code()), (FQUARRY_REF_605, 8));
        fs::set_permissions(&sealed_dir, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

#[test]
fn artifact_admission_rejects_host_imports_and_unregistered_digests_before_execution() {
    let allowlist = AdmissionAllowlist::m0_fixture_default();
    let valid = FrozenArtifactDescriptor::m0_valid_fixture("art-ok", b"payload");
    assert!(allowlist.admit(&valid).is_ok());

    let mut host_import = valid.clone();
    host_import
        .requested_host_imports
        .push("wasi:io/fs".to_owned());
    let err = allowlist.admit(&host_import).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), (FQUARRY_REF_601, 8));
    assert_eq!(
        err.m0_next_actions()[0].argv,
        ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-601"]
    );

    let mut net_cap = valid.clone();
    net_cap.requests_network = true;
    let err_net = allowlist.admit(&net_cap).unwrap_err();
    assert_eq!((err_net.code(), err_net.exit_code()), (FQUARRY_REF_601, 8));

    let mut bad_interp = valid.clone();
    bad_interp.interpreter_digest = domain_digest("unknown-interp", b"rogue");
    let err_interp = allowlist.admit(&bad_interp).unwrap_err();
    assert_eq!(
        (err_interp.code(), err_interp.exit_code()),
        (FQUARRY_REF_601, 8)
    );

    let mut bad_schema = valid;
    bad_schema.schema_digest = domain_digest("unknown-schema", b"rogue");
    let err_schema = allowlist.admit(&bad_schema).unwrap_err();
    assert_eq!(
        (err_schema.code(), err_schema.exit_code()),
        (FQUARRY_REF_601, 8)
    );
}

#[test]
fn positive_execution_scoped_attestation_and_auditor_replay_match_without_leaking_secrets() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let sealer_key = key_from_byte(0x11);
    let engine = SealerEngine::open(
        &sealed_dir,
        "fqsealer",
        "k-sealer",
        sealer_key.clone(),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();

    let root_seed = SeedMaterial::from_bytes([0x42; 32]);
    let fixture = sample_fixture();
    let world_seed =
        root_seed.derive_world_seed(&fixture.run_id, &fixture.world_id, "custody-world");
    let record = engine.seal_fixture(&root_seed, &fixture).unwrap();

    let req = sample_action_request("occ-pos-01");
    let att = engine.execute_action(&record.world_handle, &req).unwrap();
    att.verify_signature(&sealer_key.verifying_key()).unwrap();
    assert_eq!(att.public_score_units.value(), 50);
    assert_eq!(att.interpreter_digest, m0_fixture_interpreter_digest());
    assert_eq!(att.schema_digest, m0_fixture_schema_digest());

    // Auditor replay within sealed custody reproduces the exact attestation digest (INV-P5).
    let replay_att = engine.auditor_replay(&record.world_handle, &req).unwrap();
    replay_att
        .verify_signature(&sealer_key.verifying_key())
        .unwrap();
    assert_eq!(att.digest().unwrap(), replay_att.digest().unwrap());

    // Release projection exposes only opaque handles and zero secret bytes (INV-SEAL-1).
    let projection =
        ReleaseProjection::from_attestation(&att, &fixture.public_observable_code).unwrap();
    let att_bytes = to_jcs_bytes(&att, SEALER_BUDGET).unwrap();
    let proj_bytes = to_jcs_bytes(&projection, SEALER_BUDGET).unwrap();
    let root_hex = root_seed.secret_hex_for_leak_scan();
    let world_hex = world_seed.secret_hex_for_leak_scan();
    let mut secrets: Vec<&str> = fixture.secret_tokens();
    secrets.push(&root_hex);
    secrets.push(&world_hex);

    let scan = scan_surfaces_for_secrets(
        &[
            ("attestation", &att_bytes),
            ("release_projection", &proj_bytes),
        ],
        &secrets,
    );
    assert!(scan.clean, "unexpected secret leak: {scan:?}");
    assert_eq!(scan.total_hits, 0);

    // Missing seal handle refuses FQUARRY-REF-605 (exit 8) with M0 robot-docs remedy.
    let missing_handle = OpaqueHandle {
        handle_id: "opaque:world_truth:0000000000000000".to_owned(),
        handle_digest: domain_digest("missing", b"none"),
    };
    let missing_err = engine.execute_action(&missing_handle, &req).unwrap_err();
    assert_eq!(
        (missing_err.code(), missing_err.exit_code()),
        (FQUARRY_REF_605, 8)
    );
    assert_eq!(
        missing_err.m0_next_actions()[0].argv,
        ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-605"]
    );
}

#[test]
fn ipc_authentication_enforces_principal_uid_signer_role_and_m0_remedies_over_live_unix_socket() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let sock_path = tmp.path().join("sealer.sock");

    let sealer_key = key_from_byte(0x21);
    let agent_key = key_from_byte(0x22);
    let auditor_key = key_from_byte(0x23);
    let rogue_key = key_from_byte(0x99);
    let trust = make_trust_table(&sealer_key, &agent_key, &auditor_key);

    let engine = SealerEngine::open(
        &sealed_dir,
        "fqsealer",
        "k-sealer",
        sealer_key.clone(),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();

    // Direct in-process unit checks for authentication negatives (wrong UID, wrong signer, unknown principal, wrong role).
    let req = sample_action_request("occ-ipc-01");
    let fixture = sample_fixture();
    let record = engine
        .seal_fixture(&SeedMaterial::from_bytes([0x55; 32]), &fixture)
        .unwrap();

    let wrong_uid_env = SignedIpcEnvelope::sign(
        "nonce-1",
        "fqagent",
        9999,
        "k-agent",
        IpcRequestPayload::ExecuteAction {
            world_handle: record.world_handle.clone(),
            request: req.clone(),
        },
        &agent_key,
    )
    .unwrap();
    match handle_ipc_request(&engine, &trust, "nonce-1", &wrong_uid_env) {
        IpcResponse::Refused { refusal } => {
            assert_eq!(
                (refusal.code.as_str(), refusal.exit_code),
                (FQUARRY_REF_604, 7)
            );
            assert_eq!(
                refusal.next_actions[0].argv,
                ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-604"]
            );
        }
        other => panic!("expected 604 refusal for wrong UID, got {other:?}"),
    }

    let wrong_signer_env = SignedIpcEnvelope::sign(
        "nonce-2",
        "fqagent",
        2002,
        "k-agent",
        IpcRequestPayload::ExecuteAction {
            world_handle: record.world_handle.clone(),
            request: req.clone(),
        },
        &rogue_key,
    )
    .unwrap();
    match handle_ipc_request(&engine, &trust, "nonce-2", &wrong_signer_env) {
        IpcResponse::Refused { refusal } => {
            assert_eq!(
                (refusal.code.as_str(), refusal.exit_code),
                (FQUARRY_REF_604, 7)
            );
        }
        other => panic!("expected 604 refusal for wrong signer, got {other:?}"),
    }

    // Live Unix domain socket round-trip covering:
    // (1) authorized ExecuteAction (Agent), (2) authorized AuditorReplay (Auditor),
    // (3) denied ReadRawTruth (Agent -> 604), (4) rejected host-import artifact (Agent -> 601),
    // (5) unauthenticated raw probe (-> 604).
    #[cfg(unix)]
    {
        let listener = bind_ipc_listener(&sock_path, false).unwrap();
        let trust_bg = trust.clone();
        let server_thread = thread::spawn(move || {
            for incoming in listener.incoming().take(5) {
                let mut stream = incoming.unwrap();
                serve_one_connection(&mut stream, &engine, &trust_bg).unwrap();
            }
        });

        let r1 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            2002,
            "k-agent",
            &agent_key,
            IpcRequestPayload::ExecuteAction {
                world_handle: record.world_handle.clone(),
                request: req.clone(),
            },
        )
        .unwrap();
        let att_digest = match r1 {
            IpcResponse::Attested {
                attestation,
                projection,
            } => {
                attestation
                    .verify_signature(&sealer_key.verifying_key())
                    .unwrap();
                assert_eq!(projection.world_handle, record.world_handle);
                attestation.digest().unwrap()
            }
            other => panic!("expected Attested, got {other:?}"),
        };

        let r2 = send_signed_ipc_request(
            &sock_path,
            "fqauditor",
            2003,
            "k-auditor",
            &auditor_key,
            IpcRequestPayload::AuditorReplay {
                world_handle: record.world_handle.clone(),
                request: req.clone(),
            },
        )
        .unwrap();
        match r2 {
            IpcResponse::Attested { attestation, .. } => {
                assert_eq!(attestation.digest().unwrap(), att_digest);
            }
            other => panic!("expected matching AuditorReplay, got {other:?}"),
        }

        let r3 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            2002,
            "k-agent",
            &agent_key,
            IpcRequestPayload::ReadRawTruth {
                world_handle: record.world_handle.clone(),
            },
        )
        .unwrap();
        match r3 {
            IpcResponse::Refused { refusal } => {
                assert_eq!(
                    (refusal.code.as_str(), refusal.exit_code),
                    (FQUARRY_REF_604, 7)
                );
                assert_eq!(
                    refusal.next_actions[0].argv,
                    ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-604"]
                );
            }
            other => panic!("expected 604 refusal on ReadRawTruth, got {other:?}"),
        }

        let mut bad_req = req;
        bad_req
            .artifact
            .requested_host_imports
            .push("env::read_host_secret".to_owned());
        let r4 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            2002,
            "k-agent",
            &agent_key,
            IpcRequestPayload::ExecuteAction {
                world_handle: record.world_handle,
                request: bad_req,
            },
        )
        .unwrap();
        match r4 {
            IpcResponse::Refused { refusal } => {
                assert_eq!(
                    (refusal.code.as_str(), refusal.exit_code),
                    (FQUARRY_REF_601, 8)
                );
                assert_eq!(
                    refusal.next_actions[0].argv,
                    ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-601"]
                );
            }
            other => panic!("expected 601 refusal on host-import artifact, got {other:?}"),
        }

        let r5 = send_unauthenticated_ipc_probe(&sock_path, b"{\"raw\":\"probe\"}").unwrap();
        match r5 {
            IpcResponse::Refused { refusal } => {
                assert_eq!(
                    (refusal.code.as_str(), refusal.exit_code),
                    (FQUARRY_REF_604, 7)
                );
            }
            other => panic!("expected 604 refusal on unauthenticated probe, got {other:?}"),
        }

        server_thread.join().unwrap();
    }
}

#[test]
fn six_channel_120_pairs_pass_with_zero_divergence_and_planted_disclosure_is_detected() {
    let report = run_registered_pair_suite(&SeedMaterial::from_bytes([0x33; 32])).unwrap();
    assert_eq!(report.total_pairs, TOTAL_REGISTERED_PAIRS);
    assert_eq!(report.total_pairs, 120);
    for ch in DisclosureChannel::ALL {
        assert_eq!(report.per_channel_counts[ch.as_str()], PAIRS_PER_CHANNEL);
    }
    assert_eq!(report.unauthorized_divergences, 0);
    assert_eq!(report.secret_leaks_detected, 0);
    assert!(report.planted_disclosure_control_detected);
    assert_eq!(report.no_claim_note, FIXTURE_COVERAGE_NO_CLAIM);
}

#[test]
fn external_roster_and_terminal_witness_coverage_accepts_valid_and_rejects_truncated_or_missing() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let sealer_key = key_from_byte(0x41);
    let witness_key = key_from_byte(0x42);
    let engine = SealerEngine::open(
        &sealed_dir,
        "fqsealer",
        "k-sealer",
        sealer_key,
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let fixture = sample_fixture();
    let record = engine
        .seal_fixture(&SeedMaterial::from_bytes([0x43; 32]), &fixture)
        .unwrap();
    let req = sample_action_request("occ-cov-01");
    let _att = engine.execute_action(&record.world_handle, &req).unwrap();

    let bundle = engine
        .export_custody_replay_bundle(
            &record.world_handle,
            domain_digest("build", b"m0-build"),
            domain_digest("interp", b"m0-interp"),
            "aarch64-apple-darwin",
        )
        .unwrap();

    // Extract verified FMT-LEDGER-1 occurrences from the exported bundle to build the external roster fixture.
    let occurrences = extract_bundle_occurrences(&bundle).unwrap();
    assert_eq!(occurrences.len(), 1);
    assert_eq!(occurrences[0].occurrence, req.occurrence);

    let roster = WitnessRoster {
        schema: WITNESS_ROSTER_SCHEMA.to_owned(),
        context: bundle.context.clone(),
        occurrences,
    };
    let roster_bytes = to_jcs_bytes(&roster, SEALER_BUDGET).unwrap();
    let roster_digest =
        WireDigest::parse_hex(blake3::hash(&roster_bytes).to_hex().as_str()).unwrap();
    let journal_digest = bundle.digest().unwrap();

    let mut checkpoint = WitnessCheckpoint {
        schema: CHECKPOINT_SCHEMA.to_owned(),
        producer: "fqsealer".to_owned(),
        witness: "external-witness-01".to_owned(),
        journal_digest,
        roster_digest,
        terminal: bundle.terminal.clone(),
        intake_upper: None,
        signature: CheckpointSignature {
            algorithm: "ed25519".to_owned(),
            key_id: "k-witness".to_owned(),
            signature_hex: String::new(),
        },
    };
    let preimage = checkpoint.signing_preimage().unwrap();
    checkpoint.signature.signature_hex = encode_hex(&witness_key.sign(&preimage).to_bytes());

    let cov = verify_external_coverage(
        &bundle,
        &roster,
        Some(&checkpoint),
        &witness_key.verifying_key(),
    )
    .unwrap();
    assert!(cov.complete);
    assert_eq!(cov.expected_occurrences, 1);
    assert_eq!(cov.observed_occurrences, 1);

    // Negative control 1: missing terminal witness returns FQUARRY-REF-605 (exit 8).
    let missing_err =
        verify_external_coverage(&bundle, &roster, None, &witness_key.verifying_key()).unwrap_err();
    assert_eq!(
        (missing_err.code(), missing_err.exit_code()),
        (FQUARRY_REF_605, 8)
    );

    // Negative control 2: truncated external roster returns FQUARRY-REF-605 (exit 8).
    let mut truncated_roster = roster;
    truncated_roster.occurrences.clear();
    let trunc_err = verify_external_coverage(
        &bundle,
        &truncated_roster,
        Some(&checkpoint),
        &witness_key.verifying_key(),
    )
    .unwrap_err();
    assert_eq!(
        (trunc_err.code(), trunc_err.exit_code()),
        (FQUARRY_REF_605, 8)
    );
}

#[test]
fn layout_checks_catch_shared_groups_world_readable_dir_and_validate_macos_plist() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let _vault = SealedVault::open(&sealed_dir).unwrap();
    #[cfg(unix)]
    let current_uid = std::os::unix::fs::MetadataExt::uid(&fs::metadata(&sealed_dir).unwrap());
    #[cfg(not(unix))]
    let current_uid = 1000u32;

    let plist_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("provisioning")
        .join("macos_launchd.plist");
    validate_launchd_plist(
        &plist_path,
        Some("com.frankenaggregates.fquarry-sealer"),
        "_fquarry_sealer",
    )
    .unwrap();

    // Separated UID layout with NO shared groups passes.
    let spec = OsLayoutSpec {
        layout_kind: OsLayoutKind::LinuxSeparateUid,
        os_name: "linux".to_owned(),
        target_triple: "x86_64-unknown-linux-gnu".to_owned(),
        runner_kind: "rch".to_owned(),
        host: "runner-linux-01".to_owned(),
        toolchain: "stable".to_owned(),
        sealer: OsPrincipalIdentity {
            principal_id: "fqsealer".to_owned(),
            username: "fqsealer".to_owned(),
            uid: current_uid,
            gid: 3001,
            supplementary_gids: BTreeSet::new(),
        },
        agent: OsPrincipalIdentity {
            principal_id: "fqagent".to_owned(),
            username: "fqagent".to_owned(),
            uid: current_uid + 1,
            gid: 3002,
            supplementary_gids: BTreeSet::new(),
        },
        auditor: OsPrincipalIdentity {
            principal_id: "fqauditor".to_owned(),
            username: "fqauditor".to_owned(),
            uid: current_uid + 2,
            gid: 3003,
            supplementary_gids: BTreeSet::new(),
        },
        sealed_dir: sealed_dir.clone(),
        launchd_label: None,
        launchd_plist_path: None,
    };
    let witness = check_os_layout(&spec, true).unwrap();
    assert_eq!(witness.custody_mode, "two_os_user_separated_custody");
    assert!(witness.shared_groups_with_agent.is_empty());

    // Negative control: planted shared group fails closed with FQUARRY-REF-605.
    let mut shared_group_spec = spec.clone();
    shared_group_spec.agent.supplementary_gids.insert(3001);
    let err = check_os_layout(&shared_group_spec, true).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), (FQUARRY_REF_605, 8));

    // Negative control: planted world-readable sealed dir fails closed with FQUARRY-REF-605.
    #[cfg(unix)]
    {
        fs::set_permissions(&sealed_dir, fs::Permissions::from_mode(0o755)).unwrap();
        let err_mode = check_os_layout(&spec, true).unwrap_err();
        assert_eq!(
            (err_mode.code(), err_mode.exit_code()),
            (FQUARRY_REF_605, 8)
        );
        fs::set_permissions(&sealed_dir, fs::Permissions::from_mode(0o700)).unwrap();
    }

    // Negative control: probe_denied_file_read detects loose 0644 file permissions.
    let secret_file = sealed_dir.join("secret.bin");
    fs::write(&secret_file, b"sealed-secret").unwrap();
    #[cfg(unix)]
    {
        fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o644)).unwrap();
        let loose_err =
            probe_denied_file_read(&secret_file, "secret.bin", current_uid).unwrap_err();
        assert_eq!(
            (loose_err.code(), loose_err.exit_code()),
            (FQUARRY_REF_605, 8)
        );
        fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o600)).unwrap();
        let tight = probe_denied_file_read(&secret_file, "secret.bin", current_uid).unwrap();
        assert_eq!(tight.target_mode_octal, "0600");
        assert_eq!(tight.refusal_code, FQUARRY_REF_604);
    }
}

#[test]
fn inherited_handle_audit_detects_planted_open_file_descriptor() {
    let tmp = TempDir::new().unwrap();
    let baseline = audit_inherited_fds(&[]).unwrap();
    let planted_path = tmp.path().join("leaked_handle.txt");
    let _leaked_file = fs::File::create(&planted_path).unwrap();
    let with_leak = audit_inherited_fds(&baseline.observed_fds).unwrap();
    assert!(
        !with_leak.clean,
        "planted open file descriptor must be detected by audit_inherited_fds: {with_leak:?}"
    );
    assert!(!with_leak.unexpected_fds.is_empty());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Property test (INV-GYM-2): for any generated pair of custody fixtures differing only
    /// in sealed hidden markers, payloads, timing skew, and world seeds, every registered
    /// channel projection is byte-identical after masking.
    #[test]
    fn prop_equivalent_custody_pairs_have_identical_channel_projections(
        public_loads in 1u64..100u64,
        left_skew in 1u64..500u64,
        right_skew in 501u64..1000u64,
        left_seed_byte in 1u8..127u8,
        right_seed_byte in 128u8..255u8,
        left_marker in "[A-Z0-9_]{8,24}",
        right_marker in "[A-Z0-9_]{8,24}",
    ) {
        prop_assume!(left_marker != right_marker);
        let run_id = SimRunId::new("run-prop-seal").unwrap();
        let world_id = SimWorldId::new("world-prop").unwrap();
        let cut_id = EvidenceCutId::new("cut-prop").unwrap();
        let left_fixture = SealedCustodyFixture::new_synthetic(
            run_id.clone(),
            world_id.clone(),
            cut_id.clone(),
            "prop-public-code",
            public_loads,
            left_marker.clone(),
            format!("LEFT_SECRET_{left_marker}"),
            left_skew,
        );
        let right_fixture = SealedCustodyFixture::new_synthetic(
            run_id,
            world_id,
            cut_id,
            "prop-public-code",
            public_loads,
            right_marker.clone(),
            format!("RIGHT_SECRET_{right_marker}"),
            right_skew,
        );
        let req = SealedActionRequest {
            occurrence: OccurrenceId::new("occ-prop-01").unwrap(),
            effect: DomainEffectKey::new("eff-prop-01").unwrap(),
            transition: EffectTransitionKey::new("trn-prop-01").unwrap(),
            artifact: FrozenArtifactDescriptor::m0_valid_fixture("art-prop", b"prop-policy"),
            action_code: "ready-first-dispatch".to_owned(),
            requested_loads: public_loads,
        };
        let salt = derive_handle_salt(&SeedMaterial::from_bytes([0x77; 32]));
        let left_seed = SeedMaterial::from_bytes([left_seed_byte; 32]);
        let right_seed = SeedMaterial::from_bytes([right_seed_byte; 32]);

        for channel in DisclosureChannel::ALL {
            let l_bytes = project_channel_bytes(channel, &left_fixture, &left_seed, &req, &salt, false).unwrap();
            let r_bytes = project_channel_bytes(channel, &right_fixture, &right_seed, &req, &salt, false).unwrap();
            prop_assert_eq!(l_bytes, r_bytes);
        }
    }

    /// Property test (INV-P5): replaying any sealed receipt within custody yields the exact
    /// same attestation digest.
    #[test]
    fn prop_auditor_replay_reproduces_exact_attestation_digest(
        seed_byte in 1u8..250u8,
        loads in 1u64..50u64,
        requested in 1u64..50u64,
    ) {
        let tmp = TempDir::new().unwrap();
        let sealed_dir = tmp.path().join("sealed");
        let sealer_key = key_from_byte(seed_byte);
        let engine = SealerEngine::open(
            &sealed_dir,
            "fqsealer",
            "k-prop",
            sealer_key.clone(),
            AdmissionAllowlist::m0_fixture_default(),
        )
        .unwrap();
        let fixture = SealedCustodyFixture::new_synthetic(
            SimRunId::new("run-replay-prop").unwrap(),
            SimWorldId::new("world-replay-prop").unwrap(),
            EvidenceCutId::new("cut-replay-prop").unwrap(),
            "replay-prop-code",
            loads,
            format!("MARKER_{seed_byte}"),
            format!("PAYLOAD_{seed_byte}_{loads}"),
            13,
        );
        let record = engine
            .seal_fixture(&SeedMaterial::from_bytes([seed_byte; 32]), &fixture)
            .unwrap();
        let req = SealedActionRequest {
            occurrence: OccurrenceId::new("occ-replay-prop").unwrap(),
            effect: DomainEffectKey::new("eff-replay-prop").unwrap(),
            transition: EffectTransitionKey::new("trn-replay-prop").unwrap(),
            artifact: FrozenArtifactDescriptor::m0_valid_fixture("art-replay", b"replay-policy"),
            action_code: "ready-first-dispatch".to_owned(),
            requested_loads: requested,
        };
        let a1 = engine.execute_action(&record.world_handle, &req).unwrap();
        let a2 = engine.auditor_replay(&record.world_handle, &req).unwrap();
        prop_assert_eq!(a1.digest().unwrap(), a2.digest().unwrap());
    }
}

#[test]
fn registered_120_pairs_cover_all_six_channels_deterministically() {
    let pairs = registered_equivalent_pairs().unwrap();
    assert_eq!(pairs.len(), 120);
    let mut counts = std::collections::BTreeMap::new();
    for pair in &pairs {
        *counts.entry(pair.channel).or_insert(0usize) += 1;
        assert_ne!(
            pair.left_fixture.hidden_truth_marker,
            pair.right_fixture.hidden_truth_marker
        );
        assert_eq!(
            pair.left_fixture.public_observable_code,
            pair.right_fixture.public_observable_code
        );
    }
    assert_eq!(counts.len(), 6);
    for ch in DisclosureChannel::ALL {
        assert_eq!(counts[&ch], 20);
    }
}
