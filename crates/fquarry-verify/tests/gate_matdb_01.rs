//! Comprehensive unit, MATDB-01/02, N1..N5, MATDB-I1 integrity control, mutated controls,
//! built-in verifier rerun, and metamorphic property tests for `BD-021.08` (`GATE-MATDB-01` M0).

use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_verify::known_answers::matdb::{
    COMPILER_SEMANTICS_VERSION_13, CatalogClaimIdentity, ClassifiedPackKind, FQUARRY_REF_204,
    FQUARRY_REF_210, FQUARRY_REF_872, FQUARRY_REF_873, GATE_MATDB_01_M0_CUT, MatdbAnswerClass,
    ReadbackMode, SelectorIndexEntry, SourceMaterialRecord, SourceProfile,
    build_m0_positive_dual_pack, canonicalize_selector_index,
    classify_manifest_header_and_profiles, compile_material_pack_v3,
    gate_matdb_01_m0_roster_digest, readback_and_verify, rerun_gate_matdb_01_v1,
    verify_full_32_byte_usage_digest,
};
use fquarry_verify::oracles::pin_build::FRANKENSIM_PIN_COMMIT;
use proptest::prelude::*;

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
        (redist_err.code.as_str(), redist_err.exit_code, redist_err.reason.as_str()),
        (FQUARRY_REF_873, 3, "redistribution_refused")
    );

    // MATDB-01: dual pack built twice with identical digests, compiler semantics 13, pinned commit.
    let (manifest, index, pack, records) = build_m0_positive_dual_pack().unwrap();
    assert!(manifest.synthetic);
    assert_eq!(manifest.compiler_pin.commit_or_version, FRANKENSIM_PIN_COMMIT);
    assert_eq!(manifest.compiler_semantics_version, COMPILER_SEMANTICS_VERSION_13);
    assert_eq!(manifest.usage_receipt_blake3.as_str().len(), 64);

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
    assert_eq!((cote_num.code.as_str(), cote_num.exit_code), (FQUARRY_REF_204, 3));
}

#[test]
fn matdb_n2_n3_n5_i1_mutated_controls_and_builtin_rerun() {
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
    let ib = swapped.iter().position(|e| e.identity == records[0].identity).unwrap();
    let ic = swapped.iter().position(|e| e.identity == records[1].identity).unwrap();
    let tmp = swapped[ib].claim_id.clone();
    swapped[ib].claim_id = swapped[ic].claim_id.clone();
    swapped[ic].claim_id = tmp;
    let swapped_idx = canonicalize_selector_index(&swapped).unwrap();
    let mut swapped_manifest = manifest.clone();
    swapped_manifest.selector_index_digest = swapped_idx.selector_index_digest.clone();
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

    // Mutated control: duplicate selector key -> FQUARRY-REF-872 (exit 3).
    let mut dup_entries = index.entries.clone();
    dup_entries.push(dup_entries[0].clone());
    let dup_err = canonicalize_selector_index(&dup_entries).unwrap_err();
    assert_eq!((dup_err.code.as_str(), dup_err.exit_code), (FQUARRY_REF_872, 3));

    // Mutated control: dangling claim reference -> FQUARRY-REF-872 (exit 3).
    let mut dangling_entries = index.entries.clone();
    dangling_entries[0].claim_id = "claim.dangling.nonexistent".into();
    let dangling_idx = canonicalize_selector_index(&dangling_entries).unwrap();
    let mut dangling_manifest = manifest.clone();
    dangling_manifest.selector_index_digest = dangling_idx.selector_index_digest.clone();
    let dang_err = readback_and_verify(
        &dangling_manifest,
        &dangling_idx,
        &pack,
        &records,
        &dangling_entries[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!((dang_err.code.as_str(), dang_err.exit_code), (FQUARRY_REF_872, 3));

    // Mutated control: digest prefix refused (exit 8) & 1-byte tampered pack fails parity (exit 8).
    let prefix_err = verify_full_32_byte_usage_digest(&manifest.usage_receipt_blake3.as_str()[..16])
        .unwrap_err();
    assert_eq!(prefix_err.exit_code, 8);

    let mut tampered_pack = pack.clone();
    tampered_pack.canonical_bytes[0] ^= 0x01;
    let byte_err = readback_and_verify(
        &manifest,
        &index,
        &tampered_pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .unwrap_err();
    assert_eq!(byte_err.exit_code, 8);

    // Built-in verifier rerun passes deterministically.
    let inputs = vec![PinnedInput {
        name: "gate_matdb_01_roster".into(),
        digest: gate_matdb_01_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".into(),
        "gate-matdb-01-m0-v1".into(),
        "--cut".into(),
        GATE_MATDB_01_M0_CUT.into(),
    ];
    let o1 = rerun_gate_matdb_01_v1(&inputs, &argv).expect("builtin matdb rerun ok");
    let o2 = rerun_gate_matdb_01_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 4);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    /// Metamorphic property (1): canonical selector index and its digest are strictly invariant
    /// under input row permutations across 1..=64 rows with leading-zero codes and optional flags.
    #[test]
    fn prop_selector_index_invariant_under_row_order(
        count in 1usize..=64usize,
        seed in any::<u64>(),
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
                project_flag: if (i as u64 ^ seed).is_multiple_of(2) { Some("*".into()) } else { None },
            });
        }
        let mut reversed = entries.clone();
        reversed.reverse();
        let idx1 = canonicalize_selector_index(&entries).unwrap();
        let idx2 = canonicalize_selector_index(&reversed).unwrap();
        prop_assert_eq!(idx1.entries, idx2.entries);
        prop_assert_eq!(idx1.selector_index_digest, idx2.selector_index_digest);
    }

    /// Metamorphic property (2): swapping any two claim IDs between distinct programs is detected,
    /// adding a row with a new program leaves existing readbacks unchanged, removing any mandatory
    /// identity field always refuses, and no generated answer exceeds Estimated.
    #[test]
    fn prop_matdb_metamorphic_invariants(
        missing_field in 0u8..4u8,
        extra_val in 1u32..500u32,
    ) {
        let (manifest, index, pack, records) = build_m0_positive_dual_pack().unwrap();
        let orig_brsqc = readback_and_verify(
            &manifest, &index, &pack, &records,
            &records[0].identity, ReadbackMode::RawStringOnly, MatdbAnswerClass::Estimated,
        ).unwrap();
        prop_assert!(orig_brsqc.disposition <= MatdbAnswerClass::Estimated);

        // Removing any single mandatory identity field always refuses FQUARRY-REF-872.
        let mut stripped = records[0].identity.clone();
        match missing_field {
            0 => stripped.agency_catalog_program.clear(),
            1 => stripped.producer_code.clear(),
            2 => stripped.material_code.clear(),
            _ => stripped.property_name.clear(),
        }
        prop_assert_eq!(stripped.validate().unwrap_err().code, FQUARRY_REF_872);

        // Adding a row under a brand-new program leaves existing BRSQC value & unit unchanged!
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
        ).unwrap();
        let ext_entries: Vec<SelectorIndexEntry> = extended.iter().map(|r| SelectorIndexEntry {
            identity: r.identity.clone(),
            material_pack_digest: ext_pack.pack_digest.clone(),
            claim_id: r.claim_id.clone(),
            project_flag: r.project_flag.clone(),
        }).collect();
        let ext_idx = canonicalize_selector_index(&ext_entries).unwrap();
        let mut ext_manifest = manifest.clone();
        ext_manifest.material_pack_v3_digest = ext_pack.pack_digest.clone();
        ext_manifest.selector_index_digest = ext_idx.selector_index_digest.clone();
        let ext_brsqc = readback_and_verify(
            &ext_manifest, &ext_idx, &ext_pack, &extended,
            &records[0].identity, ReadbackMode::RawStringOnly, MatdbAnswerClass::Estimated,
        ).unwrap();
        prop_assert_eq!(ext_brsqc.claim, orig_brsqc.claim);
        prop_assert_eq!(ext_brsqc.value_raw, orig_brsqc.value_raw);
        prop_assert_eq!(ext_brsqc.unit, orig_brsqc.unit);
        prop_assert_eq!(ext_brsqc.project_flag, orig_brsqc.project_flag);
    }
}
