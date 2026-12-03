//! `BD-052` (`GATE-GEO-04` M0) dev-only `fquarry-oracles` producer -> independent reader test.

use fquarry_oracles::geo_m0::{
    M0_GEO_CUT_NS, M0_GEO_PURPOSE_ROUTING, NODE_TRUCK_GATE, NODE_YARD, compile_case_n1_wrong_datum,
    compile_case_n2_reversed_direction, compile_case_n3_wrong_purpose,
    compile_case_n4_stale_restriction, compile_case_p1_positive, m0_required_predicates_for_lane,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::exchange::geo::{
    FQUARRY_REF_130, FQUARRY_REF_206, FQUARRY_REF_207, GeoQueryContext, geo_explain, geo_show,
    geo_verify,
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
    let show = geo_show(&p1.manifest, &p1.body_bytes, &ctx, m0_required_predicates_for_lane)
        .expect("show P1");
    assert_eq!(show.lane_states.len(), 2);
    let explain = geo_explain(&p1.manifest, &p1.body_bytes, &ctx, m0_required_predicates_for_lane)
        .expect("explain P1");
    assert_eq!(explain.qualified_lanes, vec!["lane-yard-to-gate".to_owned()]);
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
    assert_eq!(e1.next_actions, vec!["fquarry robot-docs refusal FQUARRY-REF-130"]);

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
    assert_eq!(e2.next_actions, vec!["fquarry robot-docs refusal FQUARRY-REF-207"]);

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
    assert_eq!(e4.next_actions, vec!["fquarry robot-docs refusal FQUARRY-REF-206"]);
}
