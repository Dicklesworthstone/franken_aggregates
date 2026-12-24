#![forbid(unsafe_code)]
//! Comprehensive unit, live Unix-IPC, negative-control, and property tests for
//! `fquarry-sealer` (WP-05 / BD-012, GATE-SEAL-01).

use std::collections::BTreeSet;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, WITNESS_ROSTER_SCHEMA, WitnessCheckpoint, WitnessRoster,
};
use fquarry_sealer::custody::{
    AuthorizedPrincipal, IpcRequestPayload, IpcResponse, IpcTrustTable, OsLayoutKind, OsLayoutSpec,
    OsPrincipalIdentity, PrincipalRole, ReleaseGrid, SignedIpcEnvelope, audit_inherited_fds,
    bind_ipc_listener, check_os_layout, handle_ipc_request, probe_denied_file_read,
    send_signed_ipc_request, send_unauthenticated_ipc_probe, serve_connections,
    serve_one_connection, validate_launchd_plist,
};
#[cfg(unix)]
use fquarry_sealer::custody::{current_effective_uid, peer_effective_uid};
use fquarry_sealer::open::{
    DisclosureChannel, EquivalentCustodyPair, MASKED_TIMING_QUANTUM_MS, PAIRS_PER_CHANNEL,
    ReleaseProjection, TOTAL_REGISTERED_PAIRS, evaluate_equivalent_pair,
    extract_bundle_occurrences, registered_equivalent_pairs, run_registered_pair_suite,
    scan_surfaces_for_secrets, verify_external_coverage,
};
use fquarry_sealer::seeds::{OpaqueHandle, SealedVault, SeedMaterial, derive_handle_salt};
use fquarry_sealer::truth::{
    AdmissionAllowlist, FrozenArtifactDescriptor, MAX_HIDDEN_TIMING_SKEW_MS, SealedActionRequest,
    SealedCustodyFixture, SealerEngine, m0_fixture_interpreter_digest, m0_fixture_schema_digest,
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
        // Both belong to the user that runs the sealer.
        for path in [&sealed_dir, &private_file] {
            assert_eq!(
                fs::metadata(path).unwrap().uid(),
                current_effective_uid(),
                "{path:?}"
            );
        }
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
fn a_repeated_action_gets_its_first_attestation_after_a_later_action() {
    let tmp = TempDir::new().unwrap();
    let engine = SealerEngine::open(
        tmp.path().join("sealed"),
        "fqsealer",
        "k-sealer",
        key_from_byte(0x11),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let world = engine
        .seal_fixture(&SeedMaterial::from_bytes([0x42; 32]), &sample_fixture())
        .unwrap()
        .world_handle;
    let first = sample_action_request("occ-first");
    let second = SealedActionRequest {
        effect: DomainEffectKey::new("eff-seal-02").unwrap(),
        transition: EffectTransitionKey::new("trn-seal-02").unwrap(),
        ..sample_action_request("occ-second")
    };

    let attested = engine.execute_action(&world, &first).unwrap();
    let later = engine.execute_action(&world, &second).unwrap();
    assert_eq!(attested.custody_journal_sequence.value(), 0);
    assert_eq!(later.custody_journal_sequence.value(), 1);

    assert_eq!(engine.execute_action(&world, &first).unwrap(), attested);
    assert_eq!(engine.auditor_replay(&world, &first).unwrap(), attested);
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

    // Direct in-process unit checks for authentication negatives (kernel peer UID mismatch,
    // spoofed asserted UID, wrong signer).
    let req = sample_action_request("occ-ipc-01");
    let fixture = sample_fixture();
    let record = engine
        .seal_fixture(&SeedMaterial::from_bytes([0x55; 32]), &fixture)
        .unwrap();

    // Planted negative: agent kernel UID (2002) asserts sealer principal + UID (2001), even with
    // sealer's own valid signing key; kernel peer-UID check MUST refuse FQUARRY-REF-604 wrong_peer_uid.
    let spoofed_sealer_env = SignedIpcEnvelope::sign(
        "nonce-0",
        "fqsealer",
        2001,
        "k-sealer",
        IpcRequestPayload::ExecuteAction {
            world_handle: record.world_handle.clone(),
            request: req.clone(),
        },
        &sealer_key,
    )
    .unwrap();
    match handle_ipc_request(&engine, &trust, "nonce-0", 2002, &spoofed_sealer_env) {
        IpcResponse::Refused { refusal } => {
            assert_eq!(
                (
                    refusal.code.as_str(),
                    refusal.exit_code,
                    refusal.reason.as_str()
                ),
                (FQUARRY_REF_604, 7, "wrong_peer_uid")
            );
            assert_eq!(
                refusal.next_actions[0].argv,
                ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-604"]
            );
        }
        other => panic!("expected 604 wrong_peer_uid for mismatched kernel UID, got {other:?}"),
    }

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
    match handle_ipc_request(&engine, &trust, "nonce-1", 2002, &wrong_uid_env) {
        IpcResponse::Refused { refusal } => {
            assert_eq!(
                (
                    refusal.code.as_str(),
                    refusal.exit_code,
                    refusal.reason.as_str()
                ),
                (FQUARRY_REF_604, 7, "wrong_peer_uid")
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
    match handle_ipc_request(&engine, &trust, "nonce-2", 2002, &wrong_signer_env) {
        IpcResponse::Refused { refusal } => {
            assert_eq!(
                (
                    refusal.code.as_str(),
                    refusal.exit_code,
                    refusal.reason.as_str()
                ),
                (FQUARRY_REF_604, 7, "wrong_signer")
            );
        }
        other => panic!("expected 604 refusal for wrong signer, got {other:?}"),
    }

    // Live Unix domain socket round-trip covering kernel peer-UID enforcement (`SO_PEERCRED` on
    // Linux, `getpeereid` on macOS):
    // (1) authorized ExecuteAction (Agent, matching kernel UID),
    // (2) authorized AuditorReplay (Auditor, matching kernel UID),
    // (3) denied ReadRawTruth (Agent -> 604),
    // (4) rejected host-import artifact (Agent -> 601),
    // (5) unauthenticated raw probe (-> 604),
    // (6) planted negative: current-UID client asserts sealer principal with distinct registered UID
    //     (even signed with sealer_key!) -> kernel peer-UID check refuses 604 wrong_peer_uid,
    // (7) planted negative: current-UID agent asserts spoofed sealer UID -> 604 wrong_peer_uid.
    #[cfg(unix)]
    {
        let my_uid = current_effective_uid();
        let spoofed_sealer_uid = my_uid.wrapping_add(1);
        let mut live_trust = IpcTrustTable::default();
        live_trust.insert(AuthorizedPrincipal {
            principal_id: "fqsealer".to_owned(),
            expected_uid: spoofed_sealer_uid,
            role: PrincipalRole::Sealer,
            key_id: "k-sealer".to_owned(),
            verifying_key_hex: encode_hex(sealer_key.verifying_key().as_bytes()),
        });
        live_trust.insert(AuthorizedPrincipal {
            principal_id: "fqagent".to_owned(),
            expected_uid: my_uid,
            role: PrincipalRole::Agent,
            key_id: "k-agent".to_owned(),
            verifying_key_hex: encode_hex(agent_key.verifying_key().as_bytes()),
        });
        live_trust.insert(AuthorizedPrincipal {
            principal_id: "fqauditor".to_owned(),
            expected_uid: my_uid,
            role: PrincipalRole::Auditor,
            key_id: "k-auditor".to_owned(),
            verifying_key_hex: encode_hex(auditor_key.verifying_key().as_bytes()),
        });

        let listener = bind_ipc_listener(&sock_path, false).unwrap();
        let trust_bg = live_trust;
        let server_thread = thread::spawn(move || {
            for incoming in listener.incoming().take(7) {
                let mut stream = incoming.unwrap();
                serve_one_connection(&mut stream, &engine, &trust_bg).unwrap();
            }
        });

        let first_asked = Instant::now();
        let r1 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            my_uid,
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
            my_uid,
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
            my_uid,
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

        let mut bad_req = req.clone();
        bad_req
            .artifact
            .requested_host_imports
            .push("env::read_host_secret".to_owned());
        let r4 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            my_uid,
            "k-agent",
            &agent_key,
            IpcRequestPayload::ExecuteAction {
                world_handle: record.world_handle.clone(),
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

        // Planted negative 1 over live Unix socket: process running as `my_uid` asserts sealer
        // principal + `spoofed_sealer_uid` (even with `sealer_key`!). Kernel peer-UID check MUST
        // refuse with FQUARRY-REF-604 `wrong_peer_uid` (exit 7).
        let r6 = send_signed_ipc_request(
            &sock_path,
            "fqsealer",
            spoofed_sealer_uid,
            "k-sealer",
            &sealer_key,
            IpcRequestPayload::ExecuteAction {
                world_handle: record.world_handle.clone(),
                request: req.clone(),
            },
        )
        .unwrap();
        match r6 {
            IpcResponse::Refused { refusal } => {
                assert_eq!(
                    (
                        refusal.code.as_str(),
                        refusal.exit_code,
                        refusal.reason.as_str()
                    ),
                    (FQUARRY_REF_604, 7, "wrong_peer_uid")
                );
                assert_eq!(
                    refusal.next_actions[0].argv,
                    ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-604"]
                );
            }
            other => {
                panic!("expected 604 wrong_peer_uid on kernel peer UID mismatch, got {other:?}")
            }
        }

        // Planted negative 2 over live Unix socket: agent asserts spoofed sealer UID while
        // connecting from `my_uid`. Kernel peer-UID check MUST refuse FQUARRY-REF-604 `wrong_peer_uid`.
        let r7 = send_signed_ipc_request(
            &sock_path,
            "fqagent",
            spoofed_sealer_uid,
            "k-agent",
            &agent_key,
            IpcRequestPayload::ExecuteAction {
                world_handle: record.world_handle,
                request: req,
            },
        )
        .unwrap();
        match r7 {
            IpcResponse::Refused { refusal } => {
                assert_eq!(
                    (
                        refusal.code.as_str(),
                        refusal.exit_code,
                        refusal.reason.as_str()
                    ),
                    (FQUARRY_REF_604, 7, "wrong_peer_uid")
                );
            }
            other => panic!("expected 604 wrong_peer_uid on spoofed asserted UID, got {other:?}"),
        }

        // Each of the seven answers, the refusals included, waited for the release grid (INV-GYM-2).
        assert!(first_asked.elapsed() >= 7 * Duration::from_millis(MASKED_TIMING_QUANTUM_MS));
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
    let diverged: Vec<_> = report.outcomes.iter().filter(|o| o.diverged).collect();
    assert_eq!(report.unauthorized_divergences, 0, "{diverged:?}");
    assert_eq!(report.secret_leaks_detected, 0);
    assert!(report.planted_disclosure_control_detected);
    assert_eq!(report.no_claim_note, FIXTURE_COVERAGE_NO_CLAIM);
}

#[test]
fn a_faulty_sealer_is_caught_on_each_channel() {
    let shared_seed = SeedMaterial::from_bytes([0x34; 32]);
    let pairs = registered_equivalent_pairs().unwrap();
    for channel in DisclosureChannel::ALL {
        let pair = pairs
            .iter()
            .rfind(|pair| pair.channel == channel)
            .expect("registered pair");
        let outcome = evaluate_equivalent_pair(pair, &shared_seed, true).unwrap();
        assert!(outcome.diverged, "{channel:?}");
        let shows_text = !matches!(
            channel,
            DisclosureChannel::EventOrder | DisclosureChannel::Timing
        );
        assert_eq!(outcome.secret_leaks > 0, shows_text, "{channel:?}");
    }
}

#[test]
fn a_world_without_hidden_work_takes_the_fixed_time_of_hidden_work() {
    let tmp = TempDir::new().unwrap();
    let engine = SealerEngine::open(
        tmp.path().join("sealed"),
        "fqsealer",
        "k-sealer",
        key_from_byte(0x53),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let mut fixture = sample_fixture();
    fixture.hidden_timing_skew_ms = 0;
    let seed = SeedMaterial::from_bytes([0x54; 32]);
    let world = engine.seal_fixture(&seed, &fixture).unwrap().world_handle;
    let request = sample_action_request("occ-fixed-time");
    let fixed = Duration::from_millis(MAX_HIDDEN_TIMING_SKEW_MS);

    let asked = Instant::now();
    engine.execute_action(&world, &request).unwrap();
    assert!(asked.elapsed() >= fixed);
    let asked = Instant::now();
    engine.auditor_replay(&world, &request).unwrap();
    assert!(asked.elapsed() >= fixed);
}

#[test]
fn hidden_work_beyond_its_fixed_time_is_not_sealed() {
    let tmp = TempDir::new().unwrap();
    let engine = SealerEngine::open(
        tmp.path().join("sealed"),
        "fqsealer",
        "k-sealer",
        key_from_byte(0x51),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let seed = SeedMaterial::from_bytes([0x52; 32]);
    let mut fixture = sample_fixture();
    fixture.hidden_timing_skew_ms = MAX_HIDDEN_TIMING_SKEW_MS;
    engine.seal_fixture(&seed, &fixture).unwrap();
    fixture.hidden_timing_skew_ms += 1;
    let err = engine.seal_fixture(&seed, &fixture).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), (FQUARRY_REF_601, 8));
    assert_eq!(
        err.to_refusal().reason,
        "hidden_work_exceeds_release_quantum"
    );
}

#[test]
fn secret_scan_reads_hexadecimal_text() {
    let secret = "HIDDEN_GRADE_SECRET";
    let encoded = encode_hex(format!("{{\"grade\":\"{secret}\"}}").as_bytes());
    // The second surface puts one more hexadecimal digit in front, which shifts every byte by half.
    let surfaces = [
        format!("{{\"payload_hex\":\"{encoded}\"}}"),
        format!("blob:a{encoded}"),
        "{\"payload_hex\":\"00112233445566778899\"}".to_owned(),
    ];
    let scan = scan_surfaces_for_secrets(
        &[
            ("bundle", surfaces[0].as_bytes()),
            ("shifted", surfaces[1].as_bytes()),
            ("clean", surfaces[2].as_bytes()),
        ],
        &[secret],
    );
    assert_eq!(scan.hits_by_surface["bundle"], 1);
    assert_eq!(scan.hits_by_surface["shifted"], 1);
    assert_eq!(scan.hits_by_surface["clean"], 0);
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

    // Negative control: a sealed directory that belongs to another user than the sealer.
    #[cfg(unix)]
    {
        let mut other_owner_spec = spec.clone();
        other_owner_spec.sealer.uid = current_uid + 3;
        let err_owner = check_os_layout(&other_owner_spec, true).unwrap_err();
        assert_eq!(
            (err_owner.code(), err_owner.exit_code()),
            (FQUARRY_REF_605, 8)
        );
        assert!(err_owner.to_string().contains("does not match sealer uid"));
    }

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
        assert!(
            !tight.os_denied,
            "single-user self-check on own 0600 file must never report os_denied=true"
        );
    }

    // macOS puts every account into groups 12, 61 and 100: they pass there and stay in the witness.
    let label = "com.frankenaggregates.fquarry-sealer";
    let mut macos = spec.clone();
    macos.layout_kind = OsLayoutKind::MacOsLaunchdDaemon;
    macos.sealer.username = "_fquarry_sealer".to_owned();
    macos.sealer.supplementary_gids = BTreeSet::from([12, 61, 100]);
    macos.agent.supplementary_gids = BTreeSet::from([12, 61, 100]);
    macos.launchd_label = Some(label.to_owned());
    macos.launchd_plist_path = Some(plist_path.clone());
    let macos_witness = check_os_layout(&macos, true).unwrap();
    assert_eq!(macos_witness.shared_groups_with_agent, [12, 61, 100]);
    assert_eq!(macos_witness.launchd_label.as_deref(), Some(label));

    // On Linux those numbers are ordinary groups, and `staff` (20) is an assigned group on macOS too.
    let mut linux_group = macos.clone();
    linux_group.layout_kind = OsLayoutKind::LinuxSeparateUid;
    let mut staff = macos.clone();
    staff.sealer.supplementary_gids.insert(20);
    staff.agent.supplementary_gids.insert(20);
    // Without a path the installed property list counts, and this one is not installed.
    let mut not_installed = macos.clone();
    not_installed.launchd_label = Some(format!("{label}.not-installed"));
    not_installed.launchd_plist_path = None;
    for (wrong, why) in [
        (linux_group, "share OS group(s) [12, 61, 100]"),
        (staff, "share OS group(s) [20]"),
        (not_installed, "cannot read macOS launchd plist"),
    ] {
        let refused = check_os_layout(&wrong, true).unwrap_err();
        assert_eq!((refused.code(), refused.exit_code()), (FQUARRY_REF_605, 8));
        assert!(refused.to_string().contains(why), "{refused}");
    }

    // A property list that holds the right words behind another key starts the sealer as somebody else.
    let shipped = fs::read_to_string(&plist_path).unwrap();
    let altered = tmp.path().join("altered.plist");
    for (right, wrong, why) in [
        (
            "<key>UserName</key>\n    <string>_fquarry_sealer</string>",
            "<key>UserName</key>\n    <string>root</string>",
            "UserName",
        ),
        (
            "<key>UMask</key>\n    <integer>63</integer>",
            "<key>UMask</key>\n    <integer>18</integer>\n    <key>Nice</key>\n    <integer>63</integer>",
            "UMask",
        ),
        (
            "<key>Label</key>\n    <string>com.frankenaggregates.fquarry-sealer</string>",
            "<key>Label</key>\n    <string>other</string>\n    <key>Program</key>\n    \
             <string>com.frankenaggregates.fquarry-sealer</string>",
            "Label",
        ),
    ] {
        assert_eq!(shipped.matches(right).count(), 1, "{right}");
        fs::write(&altered, shipped.replace(right, wrong)).unwrap();
        let refused = validate_launchd_plist(&altered, Some(label), "_fquarry_sealer").unwrap_err();
        assert_eq!((refused.code(), refused.exit_code()), (FQUARRY_REF_605, 8));
        assert!(refused.to_string().contains(why), "{refused}");
    }
}

#[cfg(unix)]
#[test]
fn a_restarted_sealer_binds_its_old_socket_and_outlives_a_peer_that_hangs_up() {
    use std::os::unix::net::{UnixListener, UnixStream};

    let tmp = TempDir::new().unwrap();
    let engine = SealerEngine::open(
        tmp.path().join("sealed"),
        "fqsealer",
        "k-sealer",
        key_from_byte(0x51),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let trust = make_trust_table(&key_from_byte(1), &key_from_byte(2), &key_from_byte(3));

    // Another file at the socket's place stays, and so does the socket of a sealer that still listens.
    let taken = tmp.path().join("notes.txt");
    fs::write(&taken, b"somebody's notes").unwrap();
    assert_eq!(bind_ipc_listener(&taken, false).unwrap_err().exit_code(), 5);
    assert_eq!(fs::read(&taken).unwrap(), b"somebody's notes");
    let socket = tmp.path().join("s.sock");
    let ended = UnixListener::bind(&socket).unwrap();
    assert_eq!(
        bind_ipc_listener(&socket, false).unwrap_err().exit_code(),
        5
    );
    drop(ended);
    assert!(socket.exists(), "an ended sealer leaves its socket behind");

    let listener = bind_ipc_listener(&socket, false).unwrap();
    let server =
        thread::spawn(move || serve_connections(&listener, &engine, &trust, Some(2)).unwrap());
    drop(UnixStream::connect(&socket).unwrap());
    match send_unauthenticated_ipc_probe(&socket, b"no envelope").unwrap() {
        IpcResponse::Refused { refusal } => assert_eq!(refusal.exit_code, 7),
        other => panic!("expected a refusal, got {other:?}"),
    }
    server.join().unwrap();
}

#[cfg(unix)]
#[test]
fn kernel_peer_uid_and_denied_read_probe_enforce_real_os_uid() {
    use std::os::unix::net::UnixStream;

    let my_uid = current_effective_uid();
    let (a, b) = UnixStream::pair().unwrap();
    assert_eq!(peer_effective_uid(&a).unwrap(), my_uid);
    assert_eq!(peer_effective_uid(&b).unwrap(), my_uid);

    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let _vault = SealedVault::open(&sealed_dir).unwrap();
    let secret_file = sealed_dir.join("secret.bin");
    fs::write(&secret_file, b"sealed-secret").unwrap();
    fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o600)).unwrap();

    // Planted negative: asserting a forged reader_uid != actual kernel euid refuses FQUARRY-REF-604.
    let spoof_err =
        probe_denied_file_read(&secret_file, "secret.bin", my_uid.wrapping_add(1)).unwrap_err();
    assert_eq!(
        (spoof_err.code(), spoof_err.exit_code()),
        (FQUARRY_REF_604, 7)
    );
    assert_eq!(spoof_err.to_refusal().reason, "wrong_peer_uid");

    // Single-user own-UID probe stays honest (`os_denied: false`).
    let single = probe_denied_file_read(&secret_file, "secret.bin", my_uid).unwrap();
    assert!(!single.os_denied);
    assert_eq!(single.reader_uid, my_uid);
    assert_eq!(single.owner_uid, my_uid);

    // Non-root kernel EACCES check: an unreadable 0000 file yields `os_denied: true` (REF-604, exit 7).
    // (Skipped only when running as root UID 0 where Linux CAP_DAC_OVERRIDE bypasses 0000.)
    if my_uid != 0 {
        fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o000)).unwrap();
        let denied = probe_denied_file_read(&secret_file, "secret.bin", my_uid);
        fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o600)).unwrap();
        let witness = denied.unwrap();
        assert!(witness.os_denied);
        assert_eq!(witness.reader_uid, my_uid);
        assert_eq!(witness.target_mode_octal, "denied_by_os");
        assert_eq!(witness.refusal_code, FQUARRY_REF_604);
        assert_eq!(witness.exit_code, 7);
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
    // Each case seals 20 worlds in real engines, whose journals sync to disk.
    #![proptest_config(ProptestConfig::with_cases(12))]

    /// Property test (INV-GYM-2): for any generated pair of custody fixtures differing only in sealed hidden
    /// markers, payloads, work time and seeds, a real sealer shows an observer the same on every channel. The
    /// timing channel has its own generated check on [`ReleaseGrid`] and the registered pairs.
    #[test]
    fn prop_real_sealer_shows_equivalent_worlds_alike_on_every_channel(
        public_loads in 1u64..100u64,
        left_skew in 0u64..10u64,
        right_skew in 11u64..30u64,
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
        let mut pair = EquivalentCustodyPair {
            channel: DisclosureChannel::EnvelopeOutput,
            pair_index: 0,
            left_fixture,
            right_fixture,
            left_seed: SeedMaterial::from_bytes([left_seed_byte; 32]),
            right_seed: SeedMaterial::from_bytes([right_seed_byte; 32]),
            request: SealedActionRequest {
                occurrence: OccurrenceId::new("occ-prop-01").unwrap(),
                effect: DomainEffectKey::new("eff-prop-01").unwrap(),
                transition: EffectTransitionKey::new("trn-prop-01").unwrap(),
                artifact: FrozenArtifactDescriptor::m0_valid_fixture("art-prop", b"prop-policy"),
                action_code: "ready-first-dispatch".to_owned(),
                requested_loads: public_loads,
            },
        };
        let shared_seed = SeedMaterial::from_bytes([0x77; 32]);
        for channel in DisclosureChannel::ALL {
            if channel == DisclosureChannel::Timing {
                continue;
            }
            pair.channel = channel;
            let outcome = evaluate_equivalent_pair(&pair, &shared_seed, false).unwrap();
            prop_assert!(!outcome.diverged, "{channel:?} tells the worlds apart");
            prop_assert_eq!(outcome.secret_leaks, 0);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Property test (INV-GYM-2): an answer leaves on the first grid point at or after the end of its work, and never
    /// before the first quantum is over. Work of any two lengths within one quantum leaves at the same time.
    #[test]
    fn prop_answers_leave_on_the_release_grid(
        worked_us in 0u64..5_000_000u64,
        quanta in 0u64..4u64,
        within in prop::array::uniform2(1u64..=MASKED_TIMING_QUANTUM_MS * 1_000),
    ) {
        let quantum = Duration::from_millis(MASKED_TIMING_QUANTUM_MS);
        let worked = Duration::from_micros(worked_us);
        let release = ReleaseGrid::MASKED.release_after(worked);
        prop_assert!(release >= quantum.max(worked));
        prop_assert!(release < worked + quantum || release == quantum);
        prop_assert_eq!(release.as_nanos() % quantum.as_nanos(), 0);

        let start = quanta * MASKED_TIMING_QUANTUM_MS * 1_000;
        let [one, other] = within.map(|us| ReleaseGrid::MASKED.release_after(Duration::from_micros(start + us)));
        prop_assert_eq!(one, other);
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

#[test]
fn fresh_eyes_pass2_auditor_replay_rejects_mismatched_action_and_macos_requires_label() {
    let tmp = TempDir::new().unwrap();
    let sealed_dir = tmp.path().join("sealed");
    let engine = SealerEngine::open(
        &sealed_dir,
        "fqsealer",
        "k-sealer",
        SigningKey::from_bytes(&[0x33; 32]),
        AdmissionAllowlist::m0_fixture_default(),
    )
    .unwrap();
    let fixture = SealedCustodyFixture::new_synthetic(
        SimRunId::new("run-pass2").unwrap(),
        SimWorldId::new("world-pass2").unwrap(),
        EvidenceCutId::new("cut-pass2").unwrap(),
        "pub-pass2",
        4,
        "MARKER_PASS2",
        "SECRET_PASS2",
        11,
    );
    let record = engine
        .seal_fixture(&SeedMaterial::from_bytes([0x44; 32]), &fixture)
        .unwrap();
    let req = SealedActionRequest {
        occurrence: OccurrenceId::new("occ-pass2").unwrap(),
        effect: DomainEffectKey::new("eff-pass2").unwrap(),
        transition: EffectTransitionKey::new("trn-pass2").unwrap(),
        artifact: FrozenArtifactDescriptor::m0_valid_fixture("art-pass2", b"policy-v1"),
        action_code: "ready-first-dispatch".to_owned(),
        requested_loads: 4,
    };
    engine.execute_action(&record.world_handle, &req).unwrap();

    // Auditor replay with same occurrence but mutated action_code/score must refuse FQUARRY-REF-605.
    let mut altered = req.clone();
    altered.action_code = "fifo-dispatch".to_owned();
    let err = engine
        .auditor_replay(&record.world_handle, &altered)
        .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), (FQUARRY_REF_605, 8));

    // MacOsLaunchdDaemon with plist present MUST still require a non-empty launchd_label.
    #[cfg(unix)]
    let current_uid = std::os::unix::fs::MetadataExt::uid(&fs::metadata(&sealed_dir).unwrap());
    #[cfg(not(unix))]
    let current_uid = 1000u32;
    let plist_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("provisioning")
        .join("macos_launchd.plist");
    let bad_macos = OsLayoutSpec {
        layout_kind: OsLayoutKind::MacOsLaunchdDaemon,
        os_name: "macos".to_owned(),
        target_triple: "aarch64-apple-darwin".to_owned(),
        runner_kind: "local".to_owned(),
        host: "mac-local".to_owned(),
        toolchain: "stable".to_owned(),
        sealer: OsPrincipalIdentity {
            principal_id: "fqsealer".to_owned(),
            username: "_fquarry_sealer".to_owned(),
            uid: current_uid,
            gid: 4001,
            supplementary_gids: BTreeSet::new(),
        },
        agent: OsPrincipalIdentity {
            principal_id: "fqagent".to_owned(),
            username: "fqagent".to_owned(),
            uid: current_uid + 1,
            gid: 4002,
            supplementary_gids: BTreeSet::new(),
        },
        auditor: OsPrincipalIdentity {
            principal_id: "fqauditor".to_owned(),
            username: "fqauditor".to_owned(),
            uid: current_uid + 2,
            gid: 4003,
            supplementary_gids: BTreeSet::new(),
        },
        sealed_dir,
        launchd_label: Some("   ".to_owned()),
        launchd_plist_path: Some(plist_path),
    };
    let mac_err = check_os_layout(&bad_macos, true).unwrap_err();
    assert_eq!((mac_err.code(), mac_err.exit_code()), (FQUARRY_REF_605, 8));
}
