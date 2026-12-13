//! `BD-052` (`GATE-GEO-04` M0) dev-only `fquarry-oracles` producer -> independent reader test,
//! coordinate-derivation sensitivity checks, honest provenance checks, and byte-for-byte parity
//! against the committed verifier exchange fixtures.

use std::fs;
use std::path::PathBuf;

use fquarry_oracles::geo_m0::{
    M0_GEO_CUT_NS, M0_GEO_PRODUCER_ID, M0_GEO_PURPOSE_ROUTING, M0_GEO_SOFTWARE_VERSION,
    NODE_TRUCK_GATE, NODE_YARD, compile_all_m0_cases, compile_case_n1_wrong_datum,
    compile_case_n2_reversed_direction, compile_case_n3_wrong_purpose,
    compile_case_n4_stale_restriction, compile_case_p1_from_points, compile_case_p1_positive,
    m0_required_predicates_for_lane, m0_support_mapping, m0_synthetic_survey_points,
};
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, PosixNanos};
use fquarry_wire::exchange::geo::{
    CompiledGeoArtifact, FQUARRY_REF_130, FQUARRY_REF_206, FQUARRY_REF_207, GeoQueryContext,
    geo_explain, geo_manifest_context_digest_for, geo_show, geo_verify,
};

#[test]
fn oracle_producer_compiles_p1_positive_and_four_negatives_read_independently() {
    let ctx = GeoQueryContext {
        expected_purpose: M0_GEO_PURPOSE_ROUTING,
        expected_from: NODE_YARD,
        expected_to: NODE_TRUCK_GATE,
        cut_ns: PosixNanos(M0_GEO_CUT_NS),
        budget: DecodeBudget::standard(),
    };

    // P1 positive: 1/1 qualified lane, shorter unqualified origin excluded!
    let p1 = compile_case_p1_positive().expect("compile P1");
    let art_p1 = CompiledGeoArtifact::decode_strict(&p1.body_bytes, DecodeBudget::standard())
        .expect("decode P1");

    // Defect #8 assertions: real coordinate-derived metrics, propagated error budget, honest provenance!
    assert_eq!(art_p1.producer.producer_id, M0_GEO_PRODUCER_ID);
    assert_eq!(art_p1.producer.producer_id, p1.manifest.producer);
    assert_eq!(art_p1.producer.software_version, M0_GEO_SOFTWARE_VERSION);
    assert!(!art_p1.producer.software_version.contains("proj="));
    assert!(!art_p1.producer.software_version.contains("gdal="));
    assert!(!art_p1.producer.software_version.contains("pdal="));
    assert_eq!(
        art_p1.manifest,
        geo_manifest_context_digest_for(&p1.manifest).expect("manifest ctx")
    );
    assert_eq!(art_p1.lanes[0].metrics.distance_m.value(), 420);
    assert_eq!(art_p1.lanes[0].metrics.elevation_delta_mm.value(), 1_250);
    assert_eq!(art_p1.lanes[1].metrics.distance_m.value(), 180);
    assert_eq!(art_p1.lanes[1].metrics.elevation_delta_mm.value(), 400);
    assert_eq!(art_p1.error_budget.horizontal_tol_mm.value(), 587);
    assert_eq!(art_p1.error_budget.vertical_tol_mm.value(), 204);

    let show = geo_show(
        &p1.manifest,
        &p1.body_bytes,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect("show P1");
    assert_eq!(show.lane_states.len(), 2);
    let explain = geo_explain(
        &p1.manifest,
        &p1.body_bytes,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect("explain P1");
    assert_eq!(
        explain.qualified_lanes,
        vec!["lane-yard-to-gate".to_owned()]
    );
    assert_eq!(explain.excluded_lanes.len(), 1);
    assert_eq!(explain.excluded_lanes[0].0, "lane-unqual-short-to-gate");
    let verify = geo_verify(
        &p1.manifest,
        &p1.body_bytes,
        &p1.support_mapping,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect("verify P1");
    assert_eq!(verify.qualified_lanes, vec!["lane-yard-to-gate".to_owned()]);

    // N1 wrong datum -> FQUARRY-REF-130 (exit 3) + M0 robot-docs remedy.
    let n1 = compile_case_n1_wrong_datum().expect("compile N1");
    let e1 = geo_verify(
        &n1.manifest,
        &n1.body_bytes,
        &n1.support_mapping,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect_err("N1 must refuse");
    assert_eq!(e1.refusal_code, FQUARRY_REF_130);
    assert_eq!(e1.exit_code, 3);
    assert_eq!(
        e1.next_actions,
        vec!["fquarry robot-docs refusal FQUARRY-REF-130"]
    );

    // N2 reversed direction (valid digest!) -> FQUARRY-REF-207 (exit 8).
    let n2 = compile_case_n2_reversed_direction().expect("compile N2");
    let e2 = geo_verify(
        &n2.manifest,
        &n2.body_bytes,
        &n2.support_mapping,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect_err("N2 must refuse");
    assert_eq!(e2.refusal_code, FQUARRY_REF_207);
    assert_eq!(e2.exit_code, 8);
    assert_eq!(
        e2.next_actions,
        vec!["fquarry robot-docs refusal FQUARRY-REF-207"]
    );

    // N3 wrong purpose (valid digest!) -> FQUARRY-REF-207 (exit 8).
    let n3 = compile_case_n3_wrong_purpose().expect("compile N3");
    let e3 = geo_verify(
        &n3.manifest,
        &n3.body_bytes,
        &n3.support_mapping,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect_err("N3 must refuse");
    assert_eq!(e3.refusal_code, FQUARRY_REF_207);
    assert_eq!(e3.exit_code, 8);

    // N4 well-formed stale restriction -> FQUARRY-REF-206 (exit 4).
    let n4 = compile_case_n4_stale_restriction().expect("compile N4");
    let e4 = geo_verify(
        &n4.manifest,
        &n4.body_bytes,
        &n4.support_mapping,
        &ctx,
        m0_required_predicates_for_lane,
    )
    .expect_err("N4 must refuse");
    assert_eq!(e4.refusal_code, FQUARRY_REF_206);
    assert_eq!(e4.exit_code, 4);
    assert_eq!(
        e4.next_actions,
        vec!["fquarry robot-docs refusal FQUARRY-REF-206"]
    );
}

#[test]
fn defect8_coordinate_perturbation_changes_distance_elevation_budget_and_digests() {
    let base = compile_case_p1_positive().expect("base P1");
    let base_art =
        CompiledGeoArtifact::decode_strict(&base.body_bytes, DecodeBudget::standard()).unwrap();

    let mut shifted = m0_synthetic_survey_points();
    // Move yard-dfw-01 west by 328.083 ftUS (~100 m) and lower by 3.281 ftUS (~1 m),
    // and increase sigma_xy_mm so error budget must also increase!
    shifted[0].easting_mftus = ExactI128(shifted[0].easting_mftus.value() - 328_083);
    shifted[0].navd88_elev_mftus = ExactI128(shifted[0].navd88_elev_mftus.value() - 3_281);
    shifted[0].sigma_xy_mm = fquarry_wire::exact::ExactU128(350);

    let perturbed = compile_case_p1_from_points(&shifted).expect("perturbed P1");
    let pert_art =
        CompiledGeoArtifact::decode_strict(&perturbed.body_bytes, DecodeBudget::standard())
            .unwrap();

    assert!(
        pert_art.lanes[0].metrics.distance_m.value() > base_art.lanes[0].metrics.distance_m.value()
    );
    assert!(
        pert_art.lanes[0].metrics.elevation_delta_mm.value()
            > base_art.lanes[0].metrics.elevation_delta_mm.value()
    );
    assert!(
        pert_art.error_budget.horizontal_tol_mm.value()
            > base_art.error_budget.horizontal_tol_mm.value()
    );
    assert_ne!(
        pert_art.producer.raw_source_lineage,
        base_art.producer.raw_source_lineage
    );
    assert_ne!(perturbed.manifest.body, base.manifest.body);
}

#[test]
fn compiled_oracle_exchange_bytes_match_verifier_fixtures_byte_for_byte() {
    let repo_root = match std::env::var_os("FQUARRY_REPO_ROOT") {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("oracle/crates")
            .parent()
            .expect("oracle")
            .parent()
            .expect("repo root")
            .to_path_buf(),
    };
    let fixtures_dir = repo_root.join("crates/fquarry-verify/fixtures/known_answers/gate-geo-04");
    let budget = DecodeBudget::standard();

    let expected_supmap = to_jcs_bytes(&m0_support_mapping(), budget).expect("supmap jcs");
    let committed_supmap = fs::read(fixtures_dir.join("support_mapping.json"))
        .expect("read committed support_mapping.json");
    assert_eq!(
        committed_supmap, expected_supmap,
        "support_mapping.json drift"
    );

    for case in compile_all_m0_cases().expect("compile all") {
        let stem = case.case_id.to_ascii_lowercase();
        let expected_manifest = to_jcs_bytes(&case.manifest, budget).expect("manifest jcs");
        let committed_manifest = fs::read(fixtures_dir.join(format!("{stem}.manifest.json")))
            .unwrap_or_else(|e| panic!("read {stem}.manifest.json: {e}"));
        let committed_body = fs::read(fixtures_dir.join(format!("{stem}.body.jcs.json")))
            .unwrap_or_else(|e| panic!("read {stem}.body.jcs.json: {e}"));
        assert_eq!(
            committed_manifest, expected_manifest,
            "{stem}.manifest.json drifted from fquarry-oracles"
        );
        assert_eq!(
            committed_body, case.body_bytes,
            "{stem}.body.jcs.json drifted from fquarry-oracles"
        );
    }
}
