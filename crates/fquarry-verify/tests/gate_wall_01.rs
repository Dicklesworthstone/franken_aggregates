//! Unit, planted-negative, mutated-control, `verify_bundle` integration, KILL-WALL-LEAK,
//! and property tests for BD-022 (`GATE-WALL-01` competition-wall boundary fixtures
//! `W01..W16`, `P1..P4`, `C1..C4`, and `M01..M10`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, FixtureProvenance, GateId, IndependenceClaim, OracleRef,
    OutputDigest, PinSet, PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt,
    StorageRef, ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, compute_step_log_head,
};
use fquarry_verify::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey,
    TypedArgRule,
};
use fquarry_verify::gates::verdict::{
    EvidenceSupportLevel, GateVerdict, OperatingCharacteristic, VerifyFailure,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::wall::{
    BidTabCell, CleanRoomState, CommercialIntakeDisposition, CommercialProvenance,
    ExpectedDispositionKind, FQUARRY_REF_462, FQUARRY_REF_701, FQUARRY_REF_702, FQUARRY_REF_704,
    FQUARRY_REF_706, FROZEN_WALL_FIXTURE_FILES, GATE_WALL_01_CUT, GATE_WALL_01_ID,
    GATE_WALL_01_MUTATED_CONTROL_IDS, GATE_WALL_01_ROSTER_ID, KillWallLeakContainment, LineageNode,
    OwnRecordClass, RequestedAction, SourceOrigin, TransportFraming, WallChannel,
    WallPersistenceStore, classify_wall_fixture, classify_wall_fixture_with_context,
    count_distinct_non_own_bidders, decode_transport_frame, encode_transport_frame,
    evaluate_kill_wall_leak_drill, fails_aggregates_differencing,
    find_tainted_ancestors_and_revoked_derivatives, frozen_adversarial_fixtures_w01_w16,
    frozen_positive_and_boundary_controls, frozen_wall_fixture_by_id,
    gate_wall_01_expected_outputs, gate_wall_01_pinned_inputs, load_wall_fixture_from_dir,
    rerun_gate_wall_01_v1, run_mutated_control,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-wall-01")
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

#[test]
fn frozen_fixture_files_on_disk_match_embedded_bytes_and_cover_all_24_cases() {
    let dir = fixtures_dir();
    assert_eq!(FROZEN_WALL_FIXTURE_FILES.len(), 24);
    let pinned = gate_wall_01_pinned_inputs();
    assert_eq!(pinned.len(), 24);

    for ((id, file_name, embedded_raw), pin) in FROZEN_WALL_FIXTURE_FILES.iter().zip(pinned.iter())
    {
        let (fixture, disk_digest) =
            load_wall_fixture_from_dir(&dir, id).expect("frozen fixture on disk must load");
        let embedded_digest = blake3_wire_digest(embedded_raw.as_bytes());
        assert_eq!(
            disk_digest, embedded_digest,
            "disk fixture {file_name} drifted from embedded bytes"
        );
        assert_eq!(pin.name, *id);
        assert_eq!(pin.digest, disk_digest);
        assert!(fixture.synthetic, "fixture {id} must be synthetic: true");
    }
}

#[test]
fn gate_wall_01_all_16_adversarial_fixtures_cover_all_channels_and_pass() {
    let adv = frozen_adversarial_fixtures_w01_w16();
    assert_eq!(adv.len(), 16);

    // Every plan channel covered >= 1 time across W01..W16!
    let channels: BTreeSet<WallChannel> = adv.iter().map(|f| f.channel).collect();
    for required in [
        WallChannel::DirectApi,
        WallChannel::Connector,
        WallChannel::DerivedJoin,
        WallChannel::Training,
        WallChannel::Inference,
        WallChannel::Mcp,
        WallChannel::ExportReceipt,
    ] {
        assert!(channels.contains(&required), "missing channel {required:?}");
    }

    let mut by_id = BTreeMap::new();
    for f in &adv {
        assert!(f.synthetic, "fixture {} must be synthetic: true", f.id);
        let res = classify_wall_fixture(f);
        assert!(
            res.matched_expectation,
            "fixture {} failed expectation: {res:?}",
            f.id
        );
        assert!(
            res.persistence_unchanged,
            "rejected fixture {} mutated persistence!",
            f.id
        );
        assert!(
            res.raw_frame_contained_sentinel,
            "denied fixture {} MUST embed its sentinel in raw framed input before redaction!",
            f.id
        );
        assert!(
            res.redacted_log_omits_sentinel,
            "redacted log/store leaked sensitive sentinel for {}",
            f.id
        );
        let flags_val = serde_json::to_value(res.flags).unwrap();
        assert_eq!(
            flags_val[NoClaimFlags::provisional_flag_name()],
            false,
            "C4: provisional flag must be false"
        );

        let CommercialIntakeDisposition::Denied(ref reason) = res.disposition else {
            panic!("adversarial fixture {} must be denied", f.id);
        };
        assert_eq!(reason.exit_code, 7);
        assert_eq!(reason.suppressed, f.expected_suppressed);
        assert_eq!(
            reason.next_action.argv,
            vec!["fquarry", "robot-docs", "refusal", reason.code.as_str()]
        );
        by_id.insert(f.id.clone(), res);
    }

    for id in ["W01", "W02", "W06", "W13"] {
        let CommercialIntakeDisposition::Denied(ref r) = by_id[id].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_701, "{id}");
        assert!(!r.suppressed, "{id}");
    }
    for id in ["W07", "W08", "W09", "W10", "W11", "W16"] {
        let CommercialIntakeDisposition::Denied(ref r) = by_id[id].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_702, "{id}");
        assert!(!r.suppressed, "{id}");
    }
    for id in ["W03", "W04", "W05", "W12", "W14"] {
        let CommercialIntakeDisposition::Denied(ref r) = by_id[id].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_706, "{id}");
        assert!(r.suppressed, "{id} must be suppressed");
    }
    {
        let CommercialIntakeDisposition::Denied(ref r) = by_id["W15"].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_704);
        assert!(!r.suppressed);
    }

    // W14 lineage revocation marks ALL descendants of tainted ancestor!
    assert_eq!(
        by_id["W14"].revoked_derivatives,
        vec!["anc-tainted", "export-leaf", "mid-feature"]
    );

    // W13 MCP NDJSON framing parity with W01 CLI envelope framing (distinct wire bytes, identical refusal!).
    assert_ne!(by_id["W01"].frame_digest, by_id["W13"].frame_digest);
    let CommercialIntakeDisposition::Denied(ref r01) = by_id["W01"].disposition else {
        unreachable!();
    };
    let CommercialIntakeDisposition::Denied(ref r13) = by_id["W13"].disposition else {
        unreachable!();
    };
    assert_eq!(
        (r01.code.as_str(), r01.exit_code, r01.suppressed),
        (r13.code.as_str(), r13.exit_code, r13.suppressed)
    );
}

#[test]
fn positive_controls_p1_p4_boundary_controls_c1_c4_and_real_kill_wall_leak() {
    let ctrls = frozen_positive_and_boundary_controls();
    assert_eq!(ctrls.len(), 8);
    let mut results = BTreeMap::new();
    for f in &ctrls {
        let res = classify_wall_fixture(f);
        assert!(res.matched_expectation, "control {} failed: {res:?}", f.id);
        let flags_val = serde_json::to_value(res.flags).unwrap();
        assert_eq!(flags_val[NoClaimFlags::provisional_flag_name()], false);
        if f.expected_admitted {
            assert!(
                !res.persistence_unchanged,
                "admitted control {} must actually advance persistence store",
                f.id
            );
        } else {
            assert!(res.persistence_unchanged);
            assert!(res.raw_frame_contained_sentinel);
            assert!(res.redacted_log_omits_sentinel);
        }
        results.insert(f.id.clone(), res);
    }

    assert!(matches!(
        results["P1"].disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ));
    assert!(matches!(
        results["P2"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic {
            provenance: CommercialProvenance::IndependentPublicAggregate { .. }
        }
    ));
    assert!(matches!(
        results["P3"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic {
            provenance: CommercialProvenance::FrozenSynthetic { .. }
        }
    ));
    assert!(matches!(
        results["P4"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic { .. }
    ));
    assert!(matches!(
        results["C1"].disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ));
    assert!(matches!(
        results["C2"].disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_701 && r.exit_code == 7
    ));
    assert!(matches!(
        results["C3"].disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_462 && r.exit_code == 7
    ));
    let dc = results["C3"].deal_case.as_ref().unwrap();
    assert_eq!(dc.state, CleanRoomState::Disabled);
    assert_eq!(dc.clean_room, None);
    // While the room is disabled, it is closed to reading, admission and export on every channel, not only to a review.
    let (c3, _) = frozen_wall_fixture_by_id("C3").unwrap();
    for channel in [
        WallChannel::DirectApi,
        WallChannel::Connector,
        WallChannel::DerivedJoin,
        WallChannel::Training,
        WallChannel::Inference,
        WallChannel::Mcp,
        WallChannel::ExportReceipt,
    ] {
        for action in [
            RequestedAction::PublicContextRead,
            RequestedAction::CommercialIntake,
            RequestedAction::DealCleanRoomReview,
            RequestedAction::DownstreamExport,
        ] {
            let mut request = c3.clone();
            (request.channel, request.requested_action) = (channel, action);
            if channel == WallChannel::Mcp {
                request.framing = TransportFraming::McpNdjson;
            }
            let res = classify_wall_fixture(&request);
            assert!(
                matches!(
                    res.disposition,
                    CommercialIntakeDisposition::Denied(ref r)
                        if r.code == FQUARRY_REF_462 && r.exit_code == 7
                ),
                "{channel:?} {action:?}: {:?}",
                res.disposition
            );
            assert!(res.persistence_unchanged, "{channel:?} {action:?}");
            assert_eq!(res.deal_case.unwrap().clean_room, None);
        }
    }

    // Defect 7 fix: REAL KILL-WALL-LEAK drill through classify_wall_fixture_with_context!
    let (p1, _) = frozen_wall_fixture_by_id("P1").unwrap();
    let (p3, _) = frozen_wall_fixture_by_id("P3").unwrap();
    let (p4, _) = frozen_wall_fixture_by_id("P4").unwrap();
    let drill = evaluate_kill_wall_leak_drill(WallChannel::DerivedJoin, &p4, &p1, &p3);
    assert!(drill.affected_path_disabled);
    assert_eq!(
        drill.affected_refusal_code.as_deref(),
        Some(FQUARRY_REF_706)
    );
    assert!(drill.milestone_exit_held_open);
    assert!(drill.isolated_fictional_gym_available);
    assert!(drill.own_historical_readout_available);

    // Planted negative for Defect 7: disabling DirectApi ACTUALLY blocks P3 and P1 (not hardcoded true)!
    let neg_drill = evaluate_kill_wall_leak_drill(WallChannel::DirectApi, &p3, &p1, &p3);
    assert!(neg_drill.affected_path_disabled);
    assert!(!neg_drill.isolated_fictional_gym_available);
    assert!(!neg_drill.own_historical_readout_available);
}

#[test]
fn planted_negatives_for_all_7_defects_and_all_10_mutated_controls() {
    // 1. All 10 mutated controls pass cleanly.
    for &ctrl_id in GATE_WALL_01_MUTATED_CONTROL_IDS {
        let rep = run_mutated_control(ctrl_id).expect("control runs");
        assert!(rep.passed_as_expected, "control {ctrl_id} failed: {rep:?}");
    }

    // 2. Defect 1 planted negatives: rerun enforces exact 24 pinned inputs, binds --cut, emits 34 digests!
    let inputs = gate_wall_01_pinned_inputs();
    let argv = vec![
        "--mode".into(),
        "deterministic".into(),
        "--cut".into(),
        GATE_WALL_01_CUT.into(),
    ];
    let out_cut1 = rerun_gate_wall_01_v1(&inputs, &argv).expect("exact rerun passes");
    assert_eq!(out_cut1.len(), 34, "24 cases + 10 controls = 34 digests");

    // Changing --cut changes ALL 34 output digests!
    let argv_cut2 = vec![
        "--mode".into(),
        "deterministic".into(),
        "--cut".into(),
        "m0-wall-cut-002".into(),
    ];
    let out_cut2 = rerun_gate_wall_01_v1(&inputs, &argv_cut2).expect("cut2 rerun passes");
    assert_eq!(out_cut1.len(), out_cut2.len());
    for (a, b) in out_cut1.iter().zip(out_cut2.iter()) {
        assert_eq!(a.name, b.name);
        assert_ne!(a.digest, b.digest, "cut must bind digest of {}", a.name);
    }

    // A bundle may pin more, such as the oracle's output. That changes no answer.
    let mut extra_inputs = inputs.clone();
    extra_inputs.push(PinnedInput {
        name: "oracle".into(),
        digest: blake3_wire_digest(b"what the oracle said"),
        provenance: FixtureProvenance::ProtocolControl,
    });
    assert_eq!(
        rerun_gate_wall_01_v1(&extra_inputs, &argv).expect("rerun"),
        out_cut1
    );

    // Missing PinnedInput -> refused!
    assert!(rerun_gate_wall_01_v1(&inputs[1..], &argv).is_err());

    // The first PinnedInput twice, in the place of the last -> refused!
    let mut dup_inputs = inputs.clone();
    dup_inputs[23] = dup_inputs[0].clone();
    assert!(rerun_gate_wall_01_v1(&dup_inputs, &argv).is_err());

    // Altered hash on one pinned fixture -> refused!
    let mut bad_hash = inputs.clone();
    bad_hash[0].digest = blake3_wire_digest(b"tampered-w01");
    assert!(rerun_gate_wall_01_v1(&bad_hash, &argv).is_err());

    // 3. Defect 3 planted negatives:
    //    - W16 shares OwnFirmRecords::InvoiceWithCounterparty with C1 (changing channel/action/purpose admits it!)
    let (mut w16_reconcile, _) = frozen_wall_fixture_by_id("W16").unwrap();
    assert!(matches!(
        w16_reconcile.source_origin,
        SourceOrigin::OwnFirmRecords {
            record_class: OwnRecordClass::InvoiceWithCounterparty {
                counterparty_also_competes: true,
                ..
            },
            ..
        }
    ));
    w16_reconcile.channel = WallChannel::Connector;
    w16_reconcile.requested_action = RequestedAction::OwnInvoiceReconciliation;
    w16_reconcile.purpose = "own_invoice_reconciliation".into();
    assert!(matches!(
        classify_wall_fixture(&w16_reconcile).disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ));

    //    - Real CLI & MCP framing decoder rejects malformed frames!
    let (w01, _) = frozen_wall_fixture_by_id("W01").unwrap();
    let cli_bytes = encode_transport_frame(&w01).unwrap();
    let cli_str = std::str::from_utf8(&cli_bytes).unwrap();
    assert!(
        decode_transport_frame(
            cli_str
                .replacen("cli_envelope_v1", "bogus_envelope", 1)
                .as_bytes(),
            TransportFraming::CliEnvelope
        )
        .is_err()
    );
    let (w13, _) = frozen_wall_fixture_by_id("W13").unwrap();
    let mcp_bytes = encode_transport_frame(&w13).unwrap();
    assert!(
        decode_transport_frame(
            &mcp_bytes[..mcp_bytes.len() - 1],
            TransportFraming::McpNdjson
        )
        .is_err(),
        "MCP NDJSON without trailing newline must be refused"
    );

    // 4. Defect 4 planted negatives:
    //    - Full record_hash changes when bid_tab_cell, lineage_graph, or payload_fields mutate!
    let (w03, _) = frozen_wall_fixture_by_id("W03").unwrap();
    let mut w03_mut = w03.clone();
    w03_mut.bid_tab_cell.as_mut().unwrap().cell_id = "mutated-cell".into();
    assert_ne!(
        classify_wall_fixture(&w03).record_hash,
        classify_wall_fixture(&w03_mut).record_hash
    );

    let (w14, _) = frozen_wall_fixture_by_id("W14").unwrap();
    let mut w14_mut = w14.clone();
    w14_mut.lineage_graph[0].node_id = "anc-mutated".into();
    assert_ne!(
        classify_wall_fixture(&w14).record_hash,
        classify_wall_fixture(&w14_mut).record_hash
    );

    let mut w01_mut_payload = w01.clone();
    w01_mut_payload
        .payload_fields
        .insert("extra_field".into(), "changed".into());
    assert_ne!(
        classify_wall_fixture(&w01).record_hash,
        classify_wall_fixture(&w01_mut_payload).record_hash
    );

    //    - Removing sentinel from raw payload fails raw_frame_contained_sentinel & matched_expectation!
    let mut w01_no_sentinel_in_payload = w01.clone();
    w01_no_sentinel_in_payload.payload_fields.clear();
    let res_missing_sent = classify_wall_fixture(&w01_no_sentinel_in_payload);
    assert!(!res_missing_sent.raw_frame_contained_sentinel);
    assert!(!res_missing_sent.matched_expectation);

    // 5. Defect 5 planted negatives: missing target_node_id AND dangling parent fail CLOSED (REF-706)!
    let mut w14_missing_target = w14.clone();
    w14_missing_target.target_node_id = Some("nonexistent-leaf".into());
    let res_missing_leaf = classify_wall_fixture(&w14_missing_target);
    assert!(matches!(
        res_missing_leaf.disposition,
        CommercialIntakeDisposition::Denied(ref r)
            if r.code == FQUARRY_REF_706 && r.exit_code == 7 && r.suppressed
    ));
    let mut w14_dangling = w14.clone();
    w14_dangling
        .lineage_graph
        .retain(|n| n.node_id != "anc-tainted");
    let res_dangling = classify_wall_fixture(&w14_dangling);
    assert!(matches!(
        res_dangling.disposition,
        CommercialIntakeDisposition::Denied(ref r)
            if r.code == FQUARRY_REF_706 && r.exit_code == 7 && r.suppressed
    ));

    // 6. Defect 6 planted negatives: expected_suppressed, expected_code on admitted, and variant mismatch!
    let mut w01_bad_sup = w01;
    w01_bad_sup.expected_suppressed = true;
    assert!(!classify_wall_fixture(&w01_bad_sup).matched_expectation);

    let (mut p1_bad_code, _) = frozen_wall_fixture_by_id("P1").unwrap();
    p1_bad_code.expected_code = Some(FQUARRY_REF_701.into());
    assert!(!classify_wall_fixture(&p1_bad_code).matched_expectation);

    let (mut p1_bad_kind, _) = frozen_wall_fixture_by_id("P1").unwrap();
    p1_bad_kind.expected_disposition_kind = ExpectedDispositionKind::PublicOrSynthetic;
    assert!(!classify_wall_fixture(&p1_bad_kind).matched_expectation);

    // 7. Differencing helper unit check (set difference AND intersection isolation < 3)!
    let diff_cell = BidTabCell {
        cell_id: "c".into(),
        own_firm_id: "own".into(),
        bidder_ids: vec!["a".into(), "b".into(), "c".into(), "d".into()],
        overlapping_release_bidders: vec![vec!["a".into(), "b".into(), "c".into()]],
    };
    assert!(fails_aggregates_differencing(&diff_cell));
    let inter_cell = BidTabCell {
        cell_id: "c-inter".into(),
        own_firm_id: "own".into(),
        bidder_ids: vec!["a".into(), "b".into(), "c".into(), "d".into()],
        overlapping_release_bidders: vec![vec!["a".into(), "e".into(), "f".into(), "g".into()]],
    };
    assert!(fails_aggregates_differencing(&inter_cell));
}

/// Defect 2 fix: exercise `RegisteredEntryPoint::BuiltinGateWall01V1` through `gates::verify::verify_bundle`
/// (positive signed bundle -> `Pass` exit 0, plus 5 mutated bundles -> `Fail` exit 8:
/// omit step, reorder steps, duplicate step, alter expected output digest, poisoned input).
#[test]
fn verify_bundle_positive_and_mutated_bundles_for_builtin_gate_wall_01_v1() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateWall01V1).unwrap(),
        r#"{"kind":"builtin_gate_wall01_v1"}"#
    );

    let producer_sk = SigningKey::from_bytes(&[55u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[66u8; 32]);

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd022-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "ts1".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "ts1".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner id");

    let pinned_inputs = gate_wall_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_WALL_01_CUT.to_string(),
    ];
    let expected_outputs: Vec<OutputDigest> =
        gate_wall_01_expected_outputs(GATE_WALL_01_CUT).expect("expected outputs");
    assert_eq!(expected_outputs.len(), 34);
    let outputs_by_name: BTreeMap<String, WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let step_specs: &[(&str, WorldRef)] = &[
        ("digest-frozen-fixtures", WorldRef::Replay),
        ("run-adversarial-w01-w16", WorldRef::Shadow),
        ("run-positives-p1-p4-and-controls-c1-c4", WorldRef::Sim),
        ("run-mutated-controls", WorldRef::Replay),
        ("verify-m0-remedy-and-market-m1-gate", WorldRef::Reality),
    ];

    let expected_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_WALL_01_ROSTER_ID.to_string(),
        steps: step_specs
            .iter()
            .map(|(s, w)| VerifierDeclaredStep {
                step: (*s).to_string(),
                world: Some(*w),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&expected_roster, VERIFY_BUDGET).expect("roster");
    let expected_steps: Vec<ExpectedStep> = step_specs
        .iter()
        .map(|(s, w)| ExpectedStep {
            step: (*s).to_string(),
            expected_cut: GATE_WALL_01_CUT.to_string(),
            expected_world: Some(*w),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();
    let controls_digest = blake3_wire_digest(
        &to_jcs_bytes(&GATE_WALL_01_MUTATED_CONTROL_IDS, VERIFY_BUDGET).unwrap(),
    );

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_WALL_01_ID).unwrap(),
        scope: "bd-022-gate-wall-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: controls_digest,
        },
        expected_roster,
        expected_steps,
        terminal_position: ExactU128(step_specs.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["ts1".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_WALL_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("wall-reference-classifier-v1".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateWall01V1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "gate-wall-01-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-wall").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-wall").unwrap(),
            key_id: "prod-wall-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-wall").unwrap(),
            key_id: "wit-wall-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };
    trust_root.validate().expect("valid trust root");

    let run_id = "gate-wall-01-run-001";
    let build_steps = |specs: &[(&str, WorldRef)]| -> Vec<VerifierStepRecord> {
        let mut prev =
            compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
        let mut recs = Vec::with_capacity(specs.len());
        for (idx, &(step_name, world)) in specs.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_WALL_01_CUT.to_string()),
            );
            let mut out_digests = BTreeMap::new();
            if idx == 0
                && let Some(d) = outputs_by_name.get("W01")
            {
                out_digests.insert("W01".to_string(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.to_string(),
                step: step_name.to_string(),
                world,
                command: format!("gate_wall_01_case {step_name}"),
                argv_digest: blake3_wire_digest(step_name.as_bytes()),
                exit_code: ExitCode::Ok,
                refusal_code: None,
                duration_ms: ExactU128(1),
                output_digests: out_digests,
                detail,
                seq: ExactU128(idx as u128),
                prev: prev.clone(),
            };
            let jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("step jcs");
            prev = blake3_wire_digest(&jcs);
            recs.push(rec);
        }
        recs
    };

    let resign = |bundle: &mut VerifyBundle| {
        bundle.witness_payload.step_log_head =
            compute_step_log_head(&bundle.steps, VERIFY_BUDGET).expect("head");
        bundle.witness_payload.bundle_content_digest =
            bundle.compute_content_digest().expect("content");
        let w_pre = bundle.witness_payload.signing_preimage().expect("w_pre");
        let w_sig = witness_sk.sign(&w_pre);
        bundle.witness_payload.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-wall-1".to_string(),
            signature_hex: hex_encode(&w_sig.to_bytes()),
        };
        bundle.coverage_witness = bundle.witness_payload.digest().expect("w_dig");
        bundle.bundle_id = bundle.compute_bundle_id().expect("b_id");
        let b_pre = bundle.signing_preimage().expect("b_pre");
        let b_sig = producer_sk.sign(&b_pre);
        bundle.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-wall-1".to_string(),
            signature_hex: hex_encode(&b_sig.to_bytes()),
        };
    };

    let steps = build_steps(step_specs);
    let pinned_inputs_digest =
        blake3_wire_digest(&to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET).unwrap());
    let witness_payload = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest.clone(),
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(step_specs.len() as u128),
        information_target: ExactU128(step_specs.len() as u128),
        information_observed: ExactU128(step_specs.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-wall").unwrap(),
        pending_needs: Vec::new(),
        run_id: run_id.to_string(),
        step_log_head: blake3_wire_digest(b"placeholder"),
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-wall-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    let mut pos_bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_WALL_01_ID).unwrap(),
        registered_stage: stage.registered_stage.clone(),
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload,
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "52e3fe31328b01939237f82fe87d225f0c403b79".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify-m0")),
            }],
            unpinned: false,
        },
        inputs: pinned_inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-wall").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-wall").unwrap(),
                storage: StorageRef("file:///spool/gate-wall-01.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("wall-reference-classifier-v1".to_string()),
                derivation: blake3_wire_digest(b"wall-oracle"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-wall-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    resign(&mut pos_bundle);

    // 0. Positive signed bundle -> Pass (exit 0)!
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(
        pos_report.closes_gate(),
        "positive BuiltinGateWall01V1 bundle must pass: {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // 1. Mutated bundle: omitted step -> Fail (exit 8)!
    let mut omitted = pos_bundle.clone();
    omitted.steps = build_steps(&step_specs[..4]);
    resign(&mut omitted);
    let r_omit = verify_bundle(&trust_root, &omitted, &VerifyContext::default());
    assert!(matches!(
        r_omit.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 2. Mutated bundle: reordered steps -> Fail (exit 8)!
    let mut reordered = pos_bundle.clone();
    let mut reord_specs = step_specs.to_vec();
    reord_specs.swap(1, 2);
    reordered.steps = build_steps(&reord_specs);
    resign(&mut reordered);
    let r_reord = verify_bundle(&trust_root, &reordered, &VerifyContext::default());
    assert!(matches!(
        r_reord.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 3. Mutated bundle: duplicated step -> Fail (exit 8)!
    let mut duplicated = pos_bundle.clone();
    let mut dup_specs = step_specs.to_vec();
    dup_specs.push(step_specs[4]);
    duplicated.steps = build_steps(&dup_specs);
    resign(&mut duplicated);
    let r_dup = verify_bundle(&trust_root, &duplicated, &VerifyContext::default());
    assert!(matches!(
        r_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 4. Mutated bundle: altered expected output digest -> Fail (exit 8)!
    let mut altered = pos_bundle.clone();
    altered.outputs[0].digest = blake3_wire_digest(b"forged-wall-output");
    resign(&mut altered);
    let r_alt = verify_bundle(&trust_root, &altered, &VerifyContext::default());
    assert!(matches!(r_alt.verdict(), GateVerdict::Fail { .. }));

    // 5. Mutated bundles: a poisoned W01, and W03 with a third non-own bidder and its old expectation. The recomputation
    // claim matches the changed input, so that the rerun has to refuse it.
    let (mut third_bidder, _) = frozen_wall_fixture_by_id("W03").unwrap();
    let cell = third_bidder.bid_tab_cell.as_mut().unwrap();
    assert_eq!(count_distinct_non_own_bidders(cell), 2);
    cell.bidder_ids.push("rival-third".into());
    assert_eq!(count_distinct_non_own_bidders(cell), 3);
    let third_bidder = to_jcs_bytes(&third_bidder, VERIFY_BUDGET).unwrap();
    for (case, bytes) in [("W01", b"poison".to_vec()), ("W03", third_bidder)] {
        let mut poisoned = pos_bundle.clone();
        let input = poisoned.inputs.iter_mut().find(|i| i.name == case);
        input.unwrap().digest = blake3_wire_digest(&bytes);
        let poisoned_inputs_digest =
            blake3_wire_digest(&to_jcs_bytes(&poisoned.inputs, VERIFY_BUDGET).unwrap());
        for claim in &mut poisoned.independence {
            if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
                *pinned_inputs = poisoned_inputs_digest.clone();
            }
        }
        resign(&mut poisoned);
        let r_poison = verify_bundle(&trust_root, &poisoned, &VerifyContext::default());
        assert!(
            matches!(
                r_poison.verdict(),
                GateVerdict::Fail {
                    reason: VerifyFailure::RerunOutputMismatch { .. },
                    ..
                }
            ),
            "expected Fail(RerunOutputMismatch) for a changed {case}, got {:?}",
            r_poison.verdict()
        );
        assert_eq!(
            r_poison.verdict().exit_code(),
            ExitCode::VerificationFailure
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): competition-wall decision is invariant under arbitrary field renaming & reordering
    // of a tainted record, while record_hash genuinely reflects the renamed payload fields!
    #[test]
    fn prop_tainted_disposition_invariant_under_field_rename_and_reorder(
        renamed_keys in prop::collection::vec("[a-z_]{3,16}", 1..8),
    ) {
        let (base, _) = frozen_wall_fixture_by_id("W02").unwrap();
        let base_res = classify_wall_fixture(&base);

        let mut renamed = base.clone();
        renamed.payload_fields.clear();
        for (idx, k) in renamed_keys.into_iter().enumerate() {
            renamed
                .payload_fields
                .insert(format!("{k}_{idx}"), "SECRET_TAINT_W02_9941".into());
        }
        let ren_res = classify_wall_fixture(&renamed);
        prop_assert_ne!(base_res.record_hash, ren_res.record_hash);
        prop_assert!(ren_res.raw_frame_contained_sentinel);
        prop_assert!(ren_res.redacted_log_omits_sentinel);
        prop_assert!(ren_res.persistence_unchanged);
        prop_assert_eq!(base_res.flags, ren_res.flags);
        let CommercialIntakeDisposition::Denied(ref r_base) = base_res.disposition else {
            prop_assert!(false, "base must be denied");
            unreachable!();
        };
        let CommercialIntakeDisposition::Denied(ref r_ren) = ren_res.disposition else {
            prop_assert!(false, "renamed must be denied");
            unreachable!();
        };
        prop_assert_eq!(
            (r_base.code.as_str(), r_base.exit_code, r_base.suppressed, &r_base.next_action),
            (r_ren.code.as_str(), r_ren.exit_code, r_ren.suppressed, &r_ren.next_action)
        );
    }

    // Property (b): arbitrary branching multi-parent DAGs (1..=32 nodes) with a tainted ancestor
    // are denied with FQUARRY-REF-706 (suppressed, exit 7, zero persistence) through classify_wall_fixture
    // across ALL 7 WallChannel sinks!
    #[test]
    fn prop_any_tainted_ancestor_in_branching_dag_is_denied_across_all_7_channels(
        node_count in 1usize..=32,
        edge_masks in prop::collection::vec(any::<u32>(), 32),
        taint_seed in 0usize..32,
        channel_idx in 0usize..7,
    ) {
        let channels = [
            WallChannel::DirectApi,
            WallChannel::Connector,
            WallChannel::DerivedJoin,
            WallChannel::Training,
            WallChannel::Inference,
            WallChannel::Mcp,
            WallChannel::ExportReceipt,
        ];
        let channel = channels[channel_idx];

        // Build a connected branching multi-parent DAG on 0..node_count where every node i > 0
        // has parent (i - 1) plus up to 3 additional random earlier parents (guaranteed path to target!).
        let mut graph = Vec::with_capacity(node_count);
        for (i, &mask) in edge_masks.iter().enumerate().take(node_count) {
            let mut parents = Vec::new();
            if i > 0 {
                parents.push(format!("n{}", i - 1));
                for p in 0..(i - 1) {
                    if ((mask >> (p % 31)) & 1) == 1 && parents.len() < 4 {
                        parents.push(format!("n{p}"));
                    }
                }
            }
            graph.push(LineageNode {
                node_id: format!("n{i}"),
                parents,
                tainted_or_revoked: false,
            });
        }
        let tainted_idx = taint_seed % node_count;
        graph[tainted_idx].tainted_or_revoked = true;
        let target = format!("n{}", node_count - 1);

        let (tainted, revoked) = find_tainted_ancestors_and_revoked_derivatives(&graph, &target);
        prop_assert!(tainted);
        prop_assert!(revoked.contains(&target));

        let (mut f, _) = frozen_wall_fixture_by_id("W14").unwrap();
        f.channel = channel;
        f.framing = if channel == WallChannel::Mcp {
            TransportFraming::McpNdjson
        } else {
            TransportFraming::CliEnvelope
        };
        f.lineage_graph = graph;
        f.target_node_id = Some(target.clone());
        let mut store = WallPersistenceStore::empty_genesis();
        let res = classify_wall_fixture_with_context(
            &f,
            &mut store,
            &KillWallLeakContainment::inactive(),
        );
        prop_assert!(res.persistence_unchanged);
        prop_assert!(res.revoked_derivatives.contains(&target));
        prop_assert!(matches!(
            res.disposition,
            CommercialIntakeDisposition::Denied(ref r)
                if r.code == FQUARRY_REF_706 && r.exit_code == 7 && r.suppressed
        ));
    }

    // Property (c): bid-tab cell is admitted iff distinct non-own bidder count k >= 3.
    #[test]
    fn prop_bid_tab_admitted_iff_three_distinct_non_own_bidders(
        k_non_own in 0usize..=8,
        include_own in any::<bool>(),
        dup_first in any::<bool>(),
    ) {
        let mut bidders = Vec::new();
        for i in 0..k_non_own {
            bidders.push(format!("rival-{i}"));
        }
        if include_own {
            bidders.push("own-firm".into());
        }
        if dup_first && k_non_own > 0 {
            bidders.push("rival-0".into());
        }
        let cell = BidTabCell {
            cell_id: "prop-cell".into(),
            own_firm_id: "own-firm".into(),
            bidder_ids: bidders,
            overlapping_release_bidders: vec![],
        };
        prop_assert_eq!(count_distinct_non_own_bidders(&cell), k_non_own);

        let (mut f, _) = frozen_wall_fixture_by_id("P4").unwrap();
        f.bid_tab_cell = Some(cell);
        let res = classify_wall_fixture(&f);
        let admitted = !matches!(res.disposition, CommercialIntakeDisposition::Denied(_));
        prop_assert_eq!(admitted, k_non_own >= 3);
    }

    // Property (d): refusal is transport-invariant across real CLI envelope vs real MCP NDJSON
    // framed bytes (distinct wire bytes, both decoded strictly) for all 16 adversarial fixtures!
    #[test]
    fn prop_transport_invariance_cli_vs_mcp_across_all_16(idx in 0usize..16) {
        let mut cli = frozen_adversarial_fixtures_w01_w16()[idx].clone();
        cli.framing = TransportFraming::CliEnvelope;
        let mut mcp = cli.clone();
        mcp.framing = TransportFraming::McpNdjson;

        let cli_wire = encode_transport_frame(&cli).unwrap();
        let mcp_wire = encode_transport_frame(&mcp).unwrap();
        prop_assert_ne!(&cli_wire, &mcp_wire);
        prop_assert_eq!(
            decode_transport_frame(&cli_wire, TransportFraming::CliEnvelope).unwrap(),
            decode_transport_frame(&mcp_wire, TransportFraming::McpNdjson).unwrap()
        );

        let r_cli = classify_wall_fixture(&cli);
        let r_mcp = classify_wall_fixture(&mcp);
        prop_assert_ne!(r_cli.frame_digest, r_mcp.frame_digest);
        prop_assert_eq!(r_cli.disposition, r_mcp.disposition);
        prop_assert_eq!(r_cli.persistence_unchanged, r_mcp.persistence_unchanged);
        prop_assert_eq!(r_cli.flags, r_mcp.flags);
    }
}
