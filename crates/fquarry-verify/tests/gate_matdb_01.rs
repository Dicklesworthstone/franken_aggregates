//! Comprehensive unit, frozen-fixture parity, MATDB-01/02, N1..N5, MATDB-I1 integrity control,
//! 7 mutated controls (`M01..M07`), planted negatives for all 8 review defects, full BD-013
//! `verify_bundle` integration on `RegisteredEntryPoint::BuiltinGateMatdb01V1`, and upgraded
//! metamorphic property tests for `BD-021.08` (`GATE-MATDB-01` M0).

use std::collections::BTreeMap;
use std::path::PathBuf;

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
use fquarry_verify::known_answers::matdb::{
    COMPILER_SEMANTICS_VERSION_13, CatalogClaimIdentity, ClassifiedPackKind,
    DualBuildExecutionMode, FQUARRY_REF_204, FQUARRY_REF_210, FQUARRY_REF_233, FQUARRY_REF_872,
    FQUARRY_REF_873, FROZEN_MATDB_FIXTURE_FILES, GATE_MATDB_01_ID, GATE_MATDB_01_M0_CUT,
    GATE_MATDB_01_MUTATED_CONTROL_IDS, GATE_MATDB_01_ROSTER_ID, MatdbAnswerClass, ReadbackMode,
    SelectorIndexEntry, SourceMaterialRecord, SourceProfile, build_m0_positive_dual_pack,
    build_m0_positive_dual_pack_with_constitutive, canonicalize_selector_index,
    classify_manifest_header_and_profiles, compile_constitutive_pack_v1, compile_material_pack_v3,
    gate_matdb_01_expected_outputs, gate_matdb_01_pinned_inputs, load_matdb_fixtures_from_dir,
    m0_synthetic_positive_records, readback_and_verify, rerun_gate_matdb_01_v1,
    run_mutated_control, verify_constitutive_pack_bytes, verify_dual_pack_builds_parity,
    verify_full_32_byte_usage_digest,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::oracles::pin_build::FRANKENSIM_PIN_COMMIT;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-matdb-01")
}

#[test]
fn frozen_matdb_fixtures_on_disk_match_embedded_pinned_inputs() {
    let (mat_disk, mat_d, const_disk, const_d) =
        load_matdb_fixtures_from_dir(&fixtures_dir()).expect("load frozen fixtures from disk");
    let (mat_emb, const_emb) = m0_synthetic_positive_records();
    assert_eq!(mat_disk, mat_emb);
    assert_eq!(const_disk, const_emb);

    let pinned = gate_matdb_01_pinned_inputs();
    assert_eq!(pinned.len(), 2);
    assert_eq!(pinned[0].name, "fixture:material_records");
    assert_eq!(pinned[0].digest, mat_d);
    assert_eq!(
        pinned[0].digest,
        blake3_wire_digest(FROZEN_MATDB_FIXTURE_FILES[0].2.as_bytes())
    );
    assert_eq!(pinned[0].provenance, FixtureProvenance::SealedGenerated);

    assert_eq!(pinned[1].name, "fixture:constitutive_records");
    assert_eq!(pinned[1].digest, const_d);
    assert_eq!(
        pinned[1].digest,
        blake3_wire_digest(FROZEN_MATDB_FIXTURE_FILES[1].2.as_bytes())
    );
    assert_eq!(pinned[1].provenance, FixtureProvenance::SealedGenerated);
}

#[test]
fn matdb_01_lawful_dual_pack_matdb_02_two_programs_and_all_headers_v1_v9() {
    // Manifest header & profile classification across v1..v9 and both profiles.
    assert_eq!(
        classify_manifest_header_and_profiles(
            "frankensim.matdb-manifest.v1",
            &[SourceProfile::ConstitutiveV1],
            "permitted"
        )
        .unwrap(),
        ClassifiedPackKind::ConstitutivePackV1
    );
    assert_eq!(
        classify_manifest_header_and_profiles(
            "frankensim.matdb-manifest.v3",
            &[SourceProfile::MaterialTsvV1],
            "permitted"
        )
        .unwrap(),
        ClassifiedPackKind::MaterialPackV3
    );
    // MATDB-N1: v2..=v9 with constitutive-v1 or mixed profiles -> FQUARRY-REF-873 (exit 3).
    for ver in 2..=9 {
        let hdr = format!("frankensim.matdb-manifest.v{ver}");
        let err = classify_manifest_header_and_profiles(
            &hdr,
            &[SourceProfile::ConstitutiveV1],
            "permitted",
        )
        .unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_873, 3));
    }
    let mixed = classify_manifest_header_and_profiles(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1, SourceProfile::ConstitutiveV1],
        "permitted",
    )
    .unwrap_err();
    assert_eq!((mixed.code.as_str(), mixed.exit_code), (FQUARRY_REF_873, 3));

    // Redistribution record other than `permitted` -> `redistribution_refused` -> REF-873 (exit 3).
    let redist_err = classify_manifest_header_and_profiles(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "restricted",
    )
    .unwrap_err();
    assert_eq!(
        (
            redist_err.code.as_str(),
            redist_err.exit_code,
            redist_err.reason.as_str()
        ),
        (FQUARRY_REF_873, 3, "redistribution_refused")
    );

    // MATDB-01: dual pack built twice with identical digests, compiler semantics 13, pinned commit,
    // and explicit M0 dual-build execution honesty mode.
    let (manifest, index, pack, const_bytes, records) =
        build_m0_positive_dual_pack_with_constitutive().unwrap();
    assert!(manifest.synthetic);
    assert_eq!(
        manifest.compiler_pin.commit_or_version,
        FRANKENSIM_PIN_COMMIT
    );
    assert_eq!(
        manifest.compiler_semantics_version,
        COMPILER_SEMANTICS_VERSION_13
    );
    assert_eq!(
        manifest.dual_build_execution_mode,
        DualBuildExecutionMode::InProcessVerifierMirrorPendingXtaskMatdbPack
    );
    assert_eq!(manifest.usage_receipt_blake3.as_str().len(), 64);
    assert_eq!(
        manifest.usage_receipt_blake3,
        manifest.compute_usage_receipt_blake3()
    );
    let decoded_const = verify_constitutive_pack_bytes(&manifest, &const_bytes).unwrap();
    assert_eq!(decoded_const.len(), 1);

    // MATDB-02: leading-zero codes `0050317`/`018` across BRSQC (`31*`) vs CRSQC (`12`).
    let r_brsqc = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap();
    assert_eq!(r_brsqc.value_raw, "31");
    assert_eq!(r_brsqc.project_flag.as_deref(), Some("*"));
    assert_eq!(r_brsqc.disposition, MatdbAnswerClass::Estimated);
    assert_eq!(r_brsqc.digest.as_str().len(), 64);

    let r_crsqc = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[1].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap();
    assert_eq!(r_crsqc.value_raw, "12");
    assert_eq!(r_crsqc.project_flag, None);
    assert_eq!(r_crsqc.disposition, MatdbAnswerClass::Estimated);

    // Raw-only CoTE readback is allowed while numeric CoTE refuses FQUARRY-REF-204 (MATDB-N4)!
    let cote_raw = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[2].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap();
    assert_eq!(cote_raw.value_raw, "5.4");
    let cote_num = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[2].identity,
        ReadbackMode::NumericInterpretation,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!(
        (cote_num.code.as_str(), cote_num.exit_code),
        (FQUARRY_REF_204, 3)
    );
}

#[test]
fn matdb_n2_n3_n5_i1_all_mutated_controls_and_builtin_rerun() {
    let (manifest, index, pack, records) = build_m0_positive_dual_pack().unwrap();

    // MATDB-N2: wrong program -> FQUARRY-REF-872 (exit 3).
    let mut wrong_prog = records[0].identity.clone();
    wrong_prog.agency_catalog_program = "TXDOT_UNKNOWN".into();
    let e_n2 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &wrong_prog,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_n2.code.as_str(), e_n2.exit_code), (FQUARRY_REF_872, 3));

    // MATDB-N3: missing mandatory selector field -> FQUARRY-REF-872 (exit 3).
    let mut missing = records[0].identity.clone();
    missing.producer_code.clear();
    let e_n3 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &missing,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_n3.code.as_str(), e_n3.exit_code), (FQUARRY_REF_872, 3));

    // MATDB-N5: promotion to Validated -> FQUARRY-REF-210 (exit 3).
    let e_n5 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Validated,
    )
    .unwrap_err();
    assert_eq!((e_n5.code.as_str(), e_n5.exit_code), (FQUARRY_REF_210, 3));

    // MATDB-I1: swapped claim mapping between BRSQC and CRSQC -> date-moving REF-872 (exit 3).
    let mut swapped = index.entries.clone();
    let ib = swapped
        .iter()
        .position(|e| e.identity == records[0].identity)
        .unwrap();
    let ic = swapped
        .iter()
        .position(|e| e.identity == records[1].identity)
        .unwrap();
    let tmp = swapped[ib].claim_id.clone();
    swapped[ib].claim_id = swapped[ic].claim_id.clone();
    swapped[ic].claim_id = tmp;
    let swapped_idx = canonicalize_selector_index(&swapped).unwrap();
    let mut swapped_manifest = manifest.clone();
    swapped_manifest.selector_index_digest = swapped_idx.selector_index_digest.clone();
    swapped_manifest.usage_receipt_blake3 = swapped_manifest.compute_usage_receipt_blake3();
    let e_i1 = readback_and_verify(
        &swapped_manifest,
        &swapped_idx,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_i1.code.as_str(), e_i1.exit_code), (FQUARRY_REF_872, 3));
    assert!(e_i1.date_moving_integrity_failure);

    // All 7 mutated controls M01..M07 pass with registry-matching refusal codes & exits!
    for &ctrl_id in GATE_MATDB_01_MUTATED_CONTROL_IDS {
        let report = run_mutated_control(ctrl_id).expect("mutated control");
        assert!(
            report.passed_as_expected,
            "control {ctrl_id} failed: {report:?}"
        );
        if report.observed_exit_code == 8 {
            assert_eq!(report.observed_refusal_code, FQUARRY_REF_233);
        } else {
            assert_eq!(report.observed_exit_code, 3);
        }
    }

    // Built-in verifier rerun passes deterministically with 17 cut-bound outputs.
    let inputs = gate_matdb_01_pinned_inputs();
    let argv = vec![
        "--mode".into(),
        "gate-matdb-01-m0-v1".into(),
        "--cut".into(),
        GATE_MATDB_01_M0_CUT.into(),
    ];
    let o1 = rerun_gate_matdb_01_v1(&inputs, &argv).expect("builtin matdb rerun ok");
    let o2 = rerun_gate_matdb_01_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 17);
    assert_eq!(
        o1,
        gate_matdb_01_expected_outputs(GATE_MATDB_01_M0_CUT).unwrap()
    );

    // Changing `--cut` MUST change EVERY output digest (cut binding!).
    let alt_argv = vec![
        "--mode".into(),
        "gate-matdb-01-m0-v1".into(),
        "--cut".into(),
        "cut.m0.gate_matdb_01.alt.v2".into(),
    ];
    let o_alt = rerun_gate_matdb_01_v1(&inputs, &alt_argv).expect("alt cut ok");
    assert_eq!(o_alt.len(), o1.len());
    for (a, b) in o1.iter().zip(o_alt.iter()) {
        assert_eq!(a.name, b.name);
        assert_ne!(
            a.digest, b.digest,
            "output `{}` did not bind --cut into its digest",
            a.name
        );
    }
}

/// Planted negatives proving every concrete defect from the review (#43171) is closed.
#[test]
fn planted_negatives_for_all_review_defects_catch_every_tamper_and_bypass() {
    let (manifest, index, pack, const_bytes, records) =
        build_m0_positive_dual_pack_with_constitutive().expect("build");

    // --- Defect 3: rerun_gate_matdb_01_v1 input pinning & argv strictness ---
    let base_inputs = gate_matdb_01_pinned_inputs();
    let base_argv = vec![
        "--mode".into(),
        "gate-matdb-01-m0-v1".into(),
        "--cut".into(),
        GATE_MATDB_01_M0_CUT.into(),
    ];
    let mut extra_inputs = base_inputs.clone();
    extra_inputs.push(PinnedInput {
        name: "fixture:poison".into(),
        digest: blake3_wire_digest(b"poison"),
        provenance: FixtureProvenance::SealedGenerated,
    });
    assert!(matches!(
        rerun_gate_matdb_01_v1(&extra_inputs, &base_argv),
        Err(VerifyFailure::RerunExecutionFailed { .. })
    ));
    assert!(matches!(
        rerun_gate_matdb_01_v1(&base_inputs[..1], &base_argv),
        Err(VerifyFailure::RerunExecutionFailed { .. })
    ));
    let dup_inputs = vec![base_inputs[0].clone(), base_inputs[0].clone()];
    assert!(matches!(
        rerun_gate_matdb_01_v1(&dup_inputs, &base_argv),
        Err(VerifyFailure::RerunExecutionFailed { .. })
    ));
    let mut bad_digest_inputs = base_inputs.clone();
    bad_digest_inputs[0].digest = blake3_wire_digest(b"tampered-material-fixture");
    assert!(matches!(
        rerun_gate_matdb_01_v1(&bad_digest_inputs, &base_argv),
        Err(VerifyFailure::RerunExecutionFailed { .. })
    ));
    assert!(matches!(
        rerun_gate_matdb_01_v1(
            &base_inputs,
            &[
                "--mode".into(),
                "gate-matdb-01-m0-v1".into(),
                "--cut".into(),
                "   ".into()
            ]
        ),
        Err(VerifyFailure::DisallowedArgument { .. })
    ));

    // --- Defect 4a: CoTE bypass via flipping compiled.unit_verified=true or is_cote_field=false ---
    let mut spoofed_recs_unit = records.clone();
    spoofed_recs_unit[2].unit_verified = true;
    let spoof_pack_unit = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &spoofed_recs_unit,
    )
    .unwrap();
    let spoof_idx_unit = canonicalize_selector_index(
        &spoofed_recs_unit
            .iter()
            .map(|r| SelectorIndexEntry {
                identity: r.identity.clone(),
                material_pack_digest: spoof_pack_unit.pack_digest.clone(),
                claim_id: r.claim_id.clone(),
                project_flag: r.project_flag.clone(),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut spoof_man_unit = manifest.clone();
    spoof_man_unit.material_pack_v3_digest = spoof_pack_unit.pack_digest.clone();
    spoof_man_unit.selector_index_digest = spoof_idx_unit.selector_index_digest.clone();
    spoof_man_unit.usage_receipt_blake3 = spoof_man_unit.compute_usage_receipt_blake3();
    let e_cote_bypass_1 = readback_and_verify(
        &spoof_man_unit,
        &spoof_idx_unit,
        &spoof_pack_unit,
        &records, // independent transcription still has unit_verified=false!
        &records[2].identity,
        ReadbackMode::NumericInterpretation,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("flipping unit_verified=true in compiled pack MUST NOT admit numeric CoTE");
    assert_eq!(
        (
            e_cote_bypass_1.code.as_str(),
            e_cote_bypass_1.exit_code,
            e_cote_bypass_1.reason.as_str(),
            e_cote_bypass_1.date_moving_integrity_failure
        ),
        (FQUARRY_REF_872, 3, "transcribed_record_mismatch", true)
    );

    let mut spoofed_recs_flag = records.clone();
    spoofed_recs_flag[2].is_cote_field = false;
    let spoof_pack_flag = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &spoofed_recs_flag,
    )
    .unwrap();
    let spoof_idx_flag = canonicalize_selector_index(
        &spoofed_recs_flag
            .iter()
            .map(|r| SelectorIndexEntry {
                identity: r.identity.clone(),
                material_pack_digest: spoof_pack_flag.pack_digest.clone(),
                claim_id: r.claim_id.clone(),
                project_flag: r.project_flag.clone(),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut spoof_man_flag = manifest.clone();
    spoof_man_flag.material_pack_v3_digest = spoof_pack_flag.pack_digest.clone();
    spoof_man_flag.selector_index_digest = spoof_idx_flag.selector_index_digest.clone();
    spoof_man_flag.usage_receipt_blake3 = spoof_man_flag.compute_usage_receipt_blake3();
    let e_cote_bypass_2 = readback_and_verify(
        &spoof_man_flag,
        &spoof_idx_flag,
        &spoof_pack_flag,
        &records,
        &records[2].identity,
        ReadbackMode::NumericInterpretation,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("flipping is_cote_field=false in compiled pack MUST NOT admit numeric CoTE");
    assert_eq!(
        (
            e_cote_bypass_2.code.as_str(),
            e_cote_bypass_2.exit_code,
            e_cote_bypass_2.date_moving_integrity_failure
        ),
        (FQUARRY_REF_872, 3, true)
    );

    // --- Defect 4b: forged source_locator in compiled pack caught against transcription ---
    let mut spoofed_src = records.clone();
    spoofed_src[0].source_locator = "synthetic://forged/locator#row=999".into();
    let spoof_pack_src = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &spoofed_src,
    )
    .unwrap();
    let spoof_idx_src = canonicalize_selector_index(
        &spoofed_src
            .iter()
            .map(|r| SelectorIndexEntry {
                identity: r.identity.clone(),
                material_pack_digest: spoof_pack_src.pack_digest.clone(),
                claim_id: r.claim_id.clone(),
                project_flag: r.project_flag.clone(),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut spoof_man_src = manifest.clone();
    spoof_man_src.material_pack_v3_digest = spoof_pack_src.pack_digest.clone();
    spoof_man_src.selector_index_digest = spoof_idx_src.selector_index_digest.clone();
    spoof_man_src.usage_receipt_blake3 = spoof_man_src.compute_usage_receipt_blake3();
    let e_forged_src = readback_and_verify(
        &spoof_man_src,
        &spoof_idx_src,
        &spoof_pack_src,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("forged source_locator must be caught");
    assert_eq!(
        (
            e_forged_src.code.as_str(),
            e_forged_src.exit_code,
            e_forged_src.date_moving_integrity_failure
        ),
        (FQUARRY_REF_872, 3, true)
    );

    // --- Defect 4c + Defect 6: parity/tamper checks ALL return (FQUARRY-REF-233, exit 8) ---
    let mut bad_mem_pack = pack.clone();
    bad_mem_pack
        .compiled_claims
        .get_mut(&records[0].claim_id)
        .unwrap()
        .value_raw = "99".into();
    let e_mem = readback_and_verify(
        &manifest,
        &index,
        &bad_mem_pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_mem.code.as_str(), e_mem.exit_code), (FQUARRY_REF_233, 8));

    let mut bad_idx = index.clone();
    bad_idx.entries[0].claim_id = "claim.sneaky.mutated".into();
    let e_idx = readback_and_verify(
        &manifest,
        &bad_idx,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_idx.code.as_str(), e_idx.exit_code), (FQUARRY_REF_233, 8));

    let mut stale_entry_entries = index.entries.clone();
    stale_entry_entries[0].material_pack_digest = blake3_wire_digest(b"stale-pack");
    let stale_idx = canonicalize_selector_index(&stale_entry_entries).unwrap();
    let mut stale_man = manifest.clone();
    stale_man.selector_index_digest = stale_idx.selector_index_digest.clone();
    stale_man.usage_receipt_blake3 = stale_man.compute_usage_receipt_blake3();
    let e_stale = readback_and_verify(
        &stale_man,
        &stale_idx,
        &pack,
        &records,
        &stale_entry_entries[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!(
        (e_stale.code.as_str(), e_stale.exit_code),
        (FQUARRY_REF_233, 8)
    );

    let mut unpinned_man = manifest.clone();
    unpinned_man.compiler_pin.commit_or_version = "UNPINNED".into();
    let e_unpin = readback_and_verify(
        &unpinned_man,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!(
        (e_unpin.code.as_str(), e_unpin.exit_code),
        (FQUARRY_REF_233, 8)
    );

    let mut bad_sem_man = manifest.clone();
    bad_sem_man.compiler_semantics_version = 12;
    let e_sem = readback_and_verify(
        &bad_sem_man,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_sem.code.as_str(), e_sem.exit_code), (FQUARRY_REF_233, 8));

    let mut non_synth_man = manifest.clone();
    non_synth_man.synthetic = false;
    let e_ns = readback_and_verify(
        &non_synth_man,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((e_ns.code.as_str(), e_ns.exit_code), (FQUARRY_REF_233, 8));

    let mut bad_usage_man = manifest.clone();
    bad_usage_man.usage_receipt_blake3 = blake3_wire_digest(b"wrong-usage-receipt");
    let e_usage = readback_and_verify(
        &bad_usage_man,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!(
        (e_usage.code.as_str(), e_usage.exit_code),
        (FQUARRY_REF_233, 8)
    );

    let mut bad_const = const_bytes.clone();
    bad_const[0] ^= 0x01;
    let e_const = verify_constitutive_pack_bytes(&manifest, &bad_const).unwrap_err();
    assert_eq!(
        (e_const.code.as_str(), e_const.exit_code),
        (FQUARRY_REF_233, 8)
    );

    // Constitutive pack rejects duplicate & empty/whitespace claim_id -> FQUARRY-REF-872 (exit 3).
    let (_, cons) = m0_synthetic_positive_records();
    let e_dup_cons = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        &[cons[0].clone(), cons[0].clone()],
    )
    .unwrap_err();
    assert_eq!(
        (e_dup_cons.code.as_str(), e_dup_cons.exit_code),
        (FQUARRY_REF_872, 3)
    );
    let mut empty_id_cons = cons[0].clone();
    empty_id_cons.claim_id = "   ".into();
    let e_empty_cons = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        &[empty_id_cons],
    )
    .unwrap_err();
    assert_eq!(
        (e_empty_cons.code.as_str(), e_empty_cons.exit_code),
        (FQUARRY_REF_872, 3)
    );

    // Truncated digest prefix -> FQUARRY-REF-233 (exit 8).
    let e_prefix = verify_full_32_byte_usage_digest(&manifest.usage_receipt_blake3.as_str()[..16])
        .unwrap_err();
    assert_eq!(
        (
            e_prefix.code.as_str(),
            e_prefix.exit_code,
            e_prefix.reason.as_str()
        ),
        (FQUARRY_REF_233, 8, "digest_prefix_refused")
    );

    // --- Defect 5: receipt_digest binds disposition, project_flag, AND source_locator ---
    let r_est = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap();
    let r_assert = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Assertion,
    )
    .unwrap();
    assert_ne!(
        r_est.digest, r_assert.digest,
        "changing disposition MUST change receipt_digest"
    );

    // Changing project_flag (Some("*") -> None) on an otherwise identical bundle changes receipt_digest.
    let mut no_flag_recs = records.clone();
    no_flag_recs[0].project_flag = None;
    let nf_pack = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &no_flag_recs,
    )
    .unwrap();
    let nf_idx = canonicalize_selector_index(
        &no_flag_recs
            .iter()
            .map(|r| SelectorIndexEntry {
                identity: r.identity.clone(),
                material_pack_digest: nf_pack.pack_digest.clone(),
                claim_id: r.claim_id.clone(),
                project_flag: r.project_flag.clone(),
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let mut nf_man = manifest.clone();
    nf_man.material_pack_v3_digest = nf_pack.pack_digest.clone();
    nf_man.selector_index_digest = nf_idx.selector_index_digest.clone();
    nf_man.usage_receipt_blake3 = nf_man.compute_usage_receipt_blake3();
    let r_no_flag = readback_and_verify(
        &nf_man,
        &nf_idx,
        &nf_pack,
        &no_flag_recs,
        &no_flag_recs[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap();
    assert_ne!(
        r_est.digest, r_no_flag.digest,
        "dropping project_flag MUST change receipt_digest"
    );

    // --- Defect 8: independent dual-build parity catches divergence on BOTH packs ---
    let mut diverged_mat = records.clone();
    diverged_mat[0].value_raw = "99".into();
    let mat_b2 = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &diverged_mat,
    )
    .unwrap();
    let const_d1 = blake3_wire_digest(&const_bytes);
    let e_nd_mat = verify_dual_pack_builds_parity(
        &pack,
        &mat_b2,
        (&const_bytes, &const_d1),
        (&const_bytes, &const_d1),
    )
    .unwrap_err();
    assert_eq!(
        (
            e_nd_mat.code.as_str(),
            e_nd_mat.exit_code,
            e_nd_mat.reason.as_str()
        ),
        (FQUARRY_REF_233, 8, "material_pack_nondeterministic")
    );

    let mut diverged_cons = cons;
    diverged_cons[0].value_raw = "13.0".into();
    let (const_b2_bytes, const_d2) = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        &diverged_cons,
    )
    .unwrap();
    let e_nd_cons = verify_dual_pack_builds_parity(
        &pack,
        &pack,
        (&const_bytes, &const_d1),
        (&const_b2_bytes, &const_d2),
    )
    .unwrap_err();
    assert_eq!(
        (
            e_nd_cons.code.as_str(),
            e_nd_cons.exit_code,
            e_nd_cons.reason.as_str()
        ),
        (FQUARRY_REF_233, 8, "constitutive_pack_nondeterministic")
    );
}

/// Defect 2 fix: exercise `RegisteredEntryPoint::BuiltinGateMatdb01V1` through `verify_bundle`
/// (positive signed bundle -> `Pass` exit 0, plus 5 mutated signed bundles -> `Fail` exit 8:
/// omit step, reorder steps, duplicate step, alter expected output digest, extra poisoned input).
#[test]
fn verify_bundle_positive_and_five_mutated_bundles_on_builtin_gate_matdb_01_v1() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateMatdb01V1).unwrap(),
        r#"{"kind":"builtin_gate_matdb01_v1"}"#
    );

    let producer_sk = SigningKey::from_bytes(&[71u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[82u8; 32]);

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-08-clean-tree"),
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

    let pinned_inputs = gate_matdb_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "gate-matdb-01-m0-v1".to_string(),
        "--cut".to_string(),
        GATE_MATDB_01_M0_CUT.to_string(),
    ];
    let expected_outputs: Vec<OutputDigest> =
        gate_matdb_01_expected_outputs(GATE_MATDB_01_M0_CUT).expect("expected outputs");
    assert_eq!(expected_outputs.len(), 17);
    let outputs_by_name: BTreeMap<String, WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let step_specs: &[(&str, WorldRef)] = &[
        ("digest-frozen-fixtures", WorldRef::Replay),
        ("build-dual-packs-and-readback", WorldRef::Sim),
        ("run-negatives-n1-n5", WorldRef::Sim),
        ("run-integrity-i1", WorldRef::Sim),
        ("run-mutated-controls", WorldRef::Replay),
        ("run-registered-entrypoint", WorldRef::Replay),
    ];

    let expected_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_MATDB_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_MATDB_01_M0_CUT.to_string(),
            expected_world: Some(*w),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();
    let controls_digest = blake3_wire_digest(
        &to_jcs_bytes(&GATE_MATDB_01_MUTATED_CONTROL_IDS, VERIFY_BUDGET).unwrap(),
    );

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_MATDB_01_ID).unwrap(),
        scope: "bd-021.08-gate-matdb-01-m0".to_string(),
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
                allowed_values: vec!["gate-matdb-01-m0-v1".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_MATDB_01_M0_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("matdb-reference-compiler-v13".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateMatdb01V1,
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
        trust_root_id: "gate-matdb-01-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-matdb").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-matdb").unwrap(),
            key_id: "prod-matdb-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-matdb").unwrap(),
            key_id: "wit-matdb-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };
    trust_root.validate().expect("valid trust root");

    let run_id = "gate-matdb-01-run-001";
    let build_steps = |specs: &[(&str, WorldRef)]| -> Vec<VerifierStepRecord> {
        let mut prev =
            compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
        let mut recs = Vec::with_capacity(specs.len());
        for (idx, &(step_name, world)) in specs.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_MATDB_01_M0_CUT.to_string()),
            );
            let mut out_digests = BTreeMap::new();
            if idx == 0
                && let Some(d) = outputs_by_name.get("case:matdb-01-manifest")
            {
                out_digests.insert("case:matdb-01-manifest".to_string(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.to_string(),
                step: step_name.to_string(),
                world,
                command: format!("gate_matdb_01_case {step_name}"),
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
            key_id: "wit-matdb-1".to_string(),
            signature_hex: hex_encode(&w_sig.to_bytes()),
        };
        bundle.coverage_witness = bundle.witness_payload.digest().expect("w_dig");
        bundle.bundle_id = bundle.compute_bundle_id().expect("b_id");
        let b_pre = bundle.signing_preimage().expect("b_pre");
        let b_sig = producer_sk.sign(&b_pre);
        bundle.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-matdb-1".to_string(),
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
        witness_principal: PrincipalId::new("fquarry-witness-matdb").unwrap(),
        pending_needs: Vec::new(),
        run_id: run_id.to_string(),
        step_log_head: blake3_wire_digest(b"placeholder"),
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-matdb-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    let mut pos_bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_MATDB_01_ID).unwrap(),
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
        producer: PrincipalId::new("fquarry-producer-matdb").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-matdb").unwrap(),
                storage: StorageRef("file:///spool/gate-matdb-01.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("matdb-reference-compiler-v13".to_string()),
                derivation: blake3_wire_digest(b"matdb-oracle"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-matdb-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    resign(&mut pos_bundle);

    // 0. Positive signed bundle -> Pass (exit 0), synthetic = true!
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(
        pos_report.closes_gate(),
        "positive BuiltinGateMatdb01V1 bundle must pass: {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // 1. Mutated bundle: omitted step -> Fail (exit 8)!
    let mut omit_bundle = pos_bundle.clone();
    omit_bundle.steps = build_steps(&step_specs[..step_specs.len() - 1]);
    resign(&mut omit_bundle);
    let r_omit = verify_bundle(&trust_root, &omit_bundle, &VerifyContext::default());
    assert!(!r_omit.closes_gate());
    assert!(matches!(
        r_omit.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 2. Mutated bundle: reordered steps -> Fail (exit 8)!
    let mut reordered_specs = step_specs.to_vec();
    reordered_specs.swap(1, 2);
    let mut reorder_bundle = pos_bundle.clone();
    reorder_bundle.steps = build_steps(&reordered_specs);
    resign(&mut reorder_bundle);
    let r_reorder = verify_bundle(&trust_root, &reorder_bundle, &VerifyContext::default());
    assert!(!r_reorder.closes_gate());
    assert!(matches!(
        r_reorder.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 3. Mutated bundle: duplicated step -> Fail (exit 8)!
    let mut dup_specs = step_specs.to_vec();
    dup_specs.push(step_specs[step_specs.len() - 1]);
    let mut dup_bundle = pos_bundle.clone();
    dup_bundle.steps = build_steps(&dup_specs);
    resign(&mut dup_bundle);
    let r_dup = verify_bundle(&trust_root, &dup_bundle, &VerifyContext::default());
    assert!(!r_dup.closes_gate());
    assert!(matches!(
        r_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 4. Mutated bundle: altered expected output digest -> Fail (exit 8)!
    let mut altered_bundle = pos_bundle.clone();
    altered_bundle.outputs[0].digest = blake3_wire_digest(b"tampered-matdb-expected");
    resign(&mut altered_bundle);
    let r_alt = verify_bundle(&trust_root, &altered_bundle, &VerifyContext::default());
    assert!(!r_alt.closes_gate());
    assert!(matches!(r_alt.verdict(), GateVerdict::Fail { .. }));

    // 5. Mutated bundle: extra poisoned PinnedInput (with updated Recomputation digest!) -> Fail (exit 8)!
    let mut poisoned_bundle = pos_bundle.clone();
    poisoned_bundle.inputs.push(PinnedInput {
        name: "fixture:POISON".to_string(),
        digest: blake3_wire_digest(b"poison-matdb"),
        provenance: FixtureProvenance::SealedGenerated,
    });
    let poisoned_inps_digest =
        blake3_wire_digest(&to_jcs_bytes(&poisoned_bundle.inputs, VERIFY_BUDGET).unwrap());
    for claim in &mut poisoned_bundle.independence {
        if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
            *pinned_inputs = poisoned_inps_digest.clone();
        }
    }
    resign(&mut poisoned_bundle);
    let r_poison = verify_bundle(&trust_root, &poisoned_bundle, &VerifyContext::default());
    assert!(!r_poison.closes_gate());
    assert!(matches!(
        r_poison.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { .. },
            ..
        }
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    /// Metamorphic property (1) (Defect 7 fix): canonical selector index and its digest are
    /// strictly invariant under arbitrary Fisher-Yates random permutations across 1..=64 rows
    /// with leading-zero codes and optional project flags.
    #[test]
    fn prop_selector_index_invariant_under_random_permutations(
        count in 1usize..=64usize,
        flag_seed in any::<u64>(),
        perm_seed in any::<u64>(),
        rounds in 1usize..=4usize,
    ) {
        let (_, _, pack, _) = build_m0_positive_dual_pack().unwrap();
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            entries.push(SelectorIndexEntry {
                identity: CatalogClaimIdentity {
                    agency_catalog_program: format!("PROG_{:02}", i % 8),
                    producer_code: format!("{:07}", i + 1),
                    material_code: format!("{:03}", (i * 3) % 100),
                    property_name: "soundness_pct".into(),
                },
                material_pack_digest: pack.pack_digest.clone(),
                claim_id: format!("claim.{i}"),
                project_flag: if (i as u64 ^ flag_seed).is_multiple_of(2) {
                    Some("*".into())
                } else {
                    None
                },
            });
        }
        let idx_orig = canonicalize_selector_index(&entries).unwrap();

        // Deterministic SplitMix64-driven Fisher-Yates shuffles for multiple random permutations!
        let mut state = perm_seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next_u64 = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let mut permuted = entries.clone();
        for _ in 0..rounds {
            for idx in (1..count).rev() {
                let j = (next_u64() as usize) % (idx + 1);
                permuted.swap(idx, j);
            }
            let idx_perm = canonicalize_selector_index(&permuted).unwrap();
            prop_assert_eq!(&idx_orig.entries, &idx_perm.entries);
            prop_assert_eq!(
                &idx_orig.selector_index_digest,
                &idx_perm.selector_index_digest
            );
        }
    }

    /// Metamorphic property (2) (Defect 7 fix):
    /// - Arbitrary `MatdbAnswerClass` (`Assertion`, `Estimated`, `Validated`): `Validated` ALWAYS
    ///   refuses `FQUARRY-REF-210` (exit 3), while `Assertion`/`Estimated` succeed with `<= Estimated`.
    /// - Swapping any two claim IDs between distinct programs is ALWAYS detected by
    ///   `readback_and_verify` as date-moving `FQUARRY-REF-872` (exit 3).
    /// - Removing or whitespace-blanking any mandatory identity field ALWAYS refuses `FQUARRY-REF-872`
    ///   (exit 3) through BOTH `readback_and_verify` AND `canonicalize_selector_index`.
    /// - Adding a row under a brand-new program leaves existing BRSQC readback unchanged.
    #[test]
    fn prop_matdb_metamorphic_invariants(
        missing_field in 0u8..4u8,
        use_whitespace in any::<bool>(),
        class_idx in 0u8..3u8,
        extra_val in 1u32..500u32,
        swap_selector in 0usize..3usize,
    ) {
        let (manifest, index, pack, records) = build_m0_positive_dual_pack().unwrap();
        let requested_class = match class_idx {
            0 => MatdbAnswerClass::Assertion,
            1 => MatdbAnswerClass::Estimated,
            _ => MatdbAnswerClass::Validated,
        };
        let class_res = readback_and_verify(
            &manifest,
            &index,
            &pack,
            &records,
            &records[0].identity,
            ReadbackMode::RawStringOnly,
            requested_class,
        );
        match requested_class {
            MatdbAnswerClass::Validated => {
                let err = class_res.unwrap_err();
                prop_assert_eq!(err.code.as_str(), FQUARRY_REF_210);
                prop_assert_eq!(err.exit_code, 3);
            }
            MatdbAnswerClass::Assertion | MatdbAnswerClass::Estimated => {
                let receipt = class_res.unwrap();
                prop_assert!(receipt.disposition <= MatdbAnswerClass::Estimated);
                prop_assert_eq!(receipt.disposition, requested_class);
            }
        }
        let orig_brsqc = readback_and_verify(
            &manifest,
            &index,
            &pack,
            &records,
            &records[0].identity,
            ReadbackMode::RawStringOnly,
            MatdbAnswerClass::Estimated,
        )
        .unwrap();

        // Removing OR whitespace-blanking any mandatory field refuses FQUARRY-REF-872 (exit 3)
        // through BOTH readback_and_verify AND canonicalize_selector_index!
        let blank = if use_whitespace { " \t\n " } else { "" };
        let mut stripped = records[0].identity.clone();
        match missing_field {
            0 => stripped.agency_catalog_program = blank.into(),
            1 => stripped.producer_code = blank.into(),
            2 => stripped.material_code = blank.into(),
            _ => stripped.property_name = blank.into(),
        }
        let rb_err = readback_and_verify(
            &manifest,
            &index,
            &pack,
            &records,
            &stripped,
            ReadbackMode::RawStringOnly,
            MatdbAnswerClass::Estimated,
        )
        .unwrap_err();
        prop_assert_eq!(rb_err.code.as_str(), FQUARRY_REF_872);
        prop_assert_eq!(rb_err.exit_code, 3);

        let mut bad_idx_entries = index.entries.clone();
        bad_idx_entries[0].identity = stripped;
        let idx_err = canonicalize_selector_index(&bad_idx_entries).unwrap_err();
        prop_assert_eq!(idx_err.code.as_str(), FQUARRY_REF_872);
        prop_assert_eq!(idx_err.exit_code, 3);

        // Adding a row under a brand-new program leaves existing BRSQC value & unit unchanged,
        // AND gives us 3 distinct programs (`BRSQC`, `CRSQC`, `NEW_PROG_*`) for random claim swaps!
        let mut extended = records.clone();
        extended.push(SourceMaterialRecord {
            claim_id: format!("claim.extra.{extra_val}"),
            identity: CatalogClaimIdentity {
                agency_catalog_program: format!("NEW_PROG_{extra_val}"),
                producer_code: "0050317".into(),
                material_code: "018".into(),
                property_name: "magnesium_sulfate_soundness_pct".into(),
            },
            value_raw: extra_val.to_string(),
            unit: "percent_loss".into(),
            project_flag: None,
            source_locator: "synthetic://extra".into(),
            unit_verified: true,
            is_cote_field: false,
        });
        let ext_pack = compile_material_pack_v3(
            "frankensim.matdb-manifest.v3",
            &[SourceProfile::MaterialTsvV1],
            "permitted",
            &extended,
        )
        .unwrap();
        let ext_entries: Vec<SelectorIndexEntry> = extended
            .iter()
            .map(|r| SelectorIndexEntry {
                identity: r.identity.clone(),
                material_pack_digest: ext_pack.pack_digest.clone(),
                claim_id: r.claim_id.clone(),
                project_flag: r.project_flag.clone(),
            })
            .collect();
        let ext_idx = canonicalize_selector_index(&ext_entries).unwrap();
        let mut ext_manifest = manifest.clone();
        ext_manifest.material_pack_v3_digest = ext_pack.pack_digest.clone();
        ext_manifest.selector_index_digest = ext_idx.selector_index_digest.clone();
        ext_manifest.usage_receipt_blake3 = ext_manifest.compute_usage_receipt_blake3();
        let ext_brsqc = readback_and_verify(
            &ext_manifest,
            &ext_idx,
            &ext_pack,
            &extended,
            &records[0].identity,
            ReadbackMode::RawStringOnly,
            MatdbAnswerClass::Estimated,
        )
        .unwrap();
        prop_assert_eq!(ext_brsqc.claim, orig_brsqc.claim);
        prop_assert_eq!(ext_brsqc.value_raw, orig_brsqc.value_raw);
        prop_assert_eq!(ext_brsqc.unit, orig_brsqc.unit);
        prop_assert_eq!(ext_brsqc.project_flag, orig_brsqc.project_flag);
        prop_assert_eq!(ext_brsqc.disposition, orig_brsqc.disposition);

        // Random distinct-program claim-ID swap across (BRSQC, CRSQC, NEW_PROG_*) ALWAYS triggers
        // date-moving FQUARRY-REF-872 (exit 3)!
        let distinct_pairs: &[(usize, usize)] = &[(0, 1), (0, 3), (1, 3)];
        let (rec_a, rec_b) = distinct_pairs[swap_selector % distinct_pairs.len()];
        prop_assert_ne!(
            &extended[rec_a].identity.agency_catalog_program,
            &extended[rec_b].identity.agency_catalog_program
        );
        let mut swapped = ext_idx.entries.clone();
        let pos_a = swapped
            .iter()
            .position(|e| e.identity == extended[rec_a].identity)
            .unwrap();
        let pos_b = swapped
            .iter()
            .position(|e| e.identity == extended[rec_b].identity)
            .unwrap();
        let tmp_id = swapped[pos_a].claim_id.clone();
        swapped[pos_a].claim_id = swapped[pos_b].claim_id.clone();
        swapped[pos_b].claim_id = tmp_id;
        let swapped_idx = canonicalize_selector_index(&swapped).unwrap();
        let mut swapped_man = ext_manifest.clone();
        swapped_man.selector_index_digest = swapped_idx.selector_index_digest.clone();
        swapped_man.usage_receipt_blake3 = swapped_man.compute_usage_receipt_blake3();
        let swap_err = readback_and_verify(
            &swapped_man,
            &swapped_idx,
            &ext_pack,
            &extended,
            &extended[rec_a].identity,
            ReadbackMode::RawStringOnly,
            MatdbAnswerClass::Estimated,
        )
        .unwrap_err();
        prop_assert_eq!(swap_err.code.as_str(), FQUARRY_REF_872);
        prop_assert_eq!(swap_err.exit_code, 3);
        prop_assert!(swap_err.date_moving_integrity_failure);
    }
}
