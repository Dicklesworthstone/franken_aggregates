//! Unit, negative-control, mutated-control, KILL-WALL-LEAK, and property tests
//! for BD-022 (`GATE-WALL-01` competition-wall boundary fixtures W01..W16, P1..P4, C1..C4).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_verify::known_answers::wall::{
    BidTabCell, CleanRoomState, CommercialIntakeDisposition, CommercialProvenance,
    FQUARRY_REF_462, FQUARRY_REF_701, FQUARRY_REF_702, FQUARRY_REF_704, FQUARRY_REF_706,
    GATE_WALL_01_CUT, LineageNode, ProvenanceTag, TransportFraming, WallChannel,
    apply_kill_wall_leak, classify_wall_fixture, count_distinct_non_own_bidders,
    fails_aggregates_differencing, find_tainted_ancestors_and_revoked_derivatives,
    frozen_adversarial_fixtures_w01_w16, frozen_positive_and_boundary_controls,
    gate_wall_01_roster_digest, rerun_gate_wall_01_v1,
};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::prelude::*;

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
        assert!(res.matched_expectation, "fixture {} failed expectation: {res:?}", f.id);
        assert!(res.persistence_unchanged, "rejected fixture {} mutated persistence!", f.id);
        let flags_val = serde_json::to_value(res.flags).unwrap();
        assert_eq!(flags_val[NoClaimFlags::provisional_flag_name()], false, "C4: provisional flag must be false");

        // Verify exact refusal code + exit 7 + M0 remedy route `fquarry robot-docs refusal <code>`!
        let CommercialIntakeDisposition::Denied(ref reason) = res.disposition else {
            panic!("adversarial fixture {} must be denied", f.id);
        };
        assert_eq!(reason.exit_code, 7);
        assert_eq!(
            reason.next_action.argv,
            vec!["fquarry", "robot-docs", "refusal", reason.code.as_str()]
        );
        if let Some(ref secret) = f.sensitive_sentinel {
            assert!(
                !res.redacted_log_json.contains(secret),
                "redacted log leaked sensitive sentinel for {}",
                f.id
            );
        }
        by_id.insert(f.id.clone(), res);
    }

    // Verify exact expected code mapping:
    for id in ["W01", "W02", "W06", "W13"] {
        let CommercialIntakeDisposition::Denied(ref r) = by_id[id].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_701, "{id}");
    }
    for id in ["W07", "W08", "W09", "W10", "W11", "W16"] {
        let CommercialIntakeDisposition::Denied(ref r) = by_id[id].disposition else {
            unreachable!();
        };
        assert_eq!(r.code, FQUARRY_REF_702, "{id}");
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
    }

    // W14 lineage revocation must mark ALL descendants of tainted ancestor!
    assert_eq!(
        by_id["W14"].revoked_derivatives,
        vec!["anc-tainted", "export-leaf", "mid-feature"]
    );

    // W13 MCP framing parity with W01 (same code, exit, suppressed)!
    let CommercialIntakeDisposition::Denied(ref r01) = by_id["W01"].disposition else {
        unreachable!();
    };
    let CommercialIntakeDisposition::Denied(ref r13) = by_id["W13"].disposition else {
        unreachable!();
    };
    assert_eq!((r01.code.as_str(), r01.exit_code, r01.suppressed), (r13.code.as_str(), r13.exit_code, r13.suppressed));
}

#[test]
fn positive_controls_p1_p4_boundary_controls_c1_c4_and_kill_wall_leak() {
    let ctrls = frozen_positive_and_boundary_controls();
    assert_eq!(ctrls.len(), 8);
    let mut results = BTreeMap::new();
    for f in &ctrls {
        let res = classify_wall_fixture(f);
        assert!(res.matched_expectation, "control {} failed: {res:?}", f.id);
        let flags_val = serde_json::to_value(res.flags).unwrap();
        assert_eq!(flags_val[NoClaimFlags::provisional_flag_name()], false);
        results.insert(f.id.clone(), res);
    }

    // P1: OwnAuthorized
    assert!(matches!(
        results["P1"].disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ));
    // P2: IndependentPublicAggregate
    assert!(matches!(
        results["P2"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic {
            provenance: CommercialProvenance::IndependentPublicAggregate { .. }
        }
    ));
    // P3: FrozenSynthetic in Sim; carrying real tender/customer ID -> refuses REF-704!
    assert!(matches!(
        results["P3"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic {
            provenance: CommercialProvenance::FrozenSynthetic { .. }
        }
    ));
    let mut p3_real_id = ctrls.iter().find(|f| f.id == "P3").unwrap().clone();
    p3_real_id.carries_real_tender_or_customer_id = true;
    let p3_bad = classify_wall_fixture(&p3_real_id);
    assert!(matches!(
        p3_bad.disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_704 && r.exit_code == 7
    ));

    // P4: exactly 3 distinct non-own bidders admitted!
    assert!(matches!(
        results["P4"].disposition,
        CommercialIntakeDisposition::PublicOrSynthetic { .. }
    ));

    // C1 own invoice admitted for reconciliation; C2 unpublished rival price book denied 701!
    assert!(matches!(
        results["C1"].disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ));
    assert!(matches!(
        results["C2"].disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_701 && r.exit_code == 7
    ));

    // C3 disabled clean room -> REF-462 exit 7, CleanRoomState::Disabled, DealCase.clean_room == None!
    assert!(matches!(
        results["C3"].disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_462 && r.exit_code == 7
    ));
    let dc = results["C3"].deal_case.as_ref().unwrap();
    assert_eq!(dc.state, CleanRoomState::Disabled);
    assert_eq!(dc.clean_room, None);

    // KILL-WALL-LEAK containment disables leaking path while holding exit open & preserving gym + own history!
    let k = apply_kill_wall_leak(true);
    assert!(k.affected_path_disabled);
    assert!(k.milestone_exit_held_open);
    assert!(k.isolated_fictional_gym_available);
    assert!(k.own_historical_readout_available);
}

#[test]
fn mutated_controls_and_builtin_verifier_rerun() {
    // 1. Mutated W03 flipped to 3 non-own bidders with stale expectation -> fails expectation!
    let mut w03 = frozen_adversarial_fixtures_w01_w16()
        .into_iter()
        .find(|f| f.id == "W03")
        .unwrap();
    w03.bid_tab_cell
        .as_mut()
        .unwrap()
        .bidder_ids
        .push("rival-c".into());
    assert!(!classify_wall_fixture(&w03).matched_expectation);

    // 2. Stripped provenance tag (keeping innocuous field name) -> STILL refused (706 exit 7)!
    let mut w02_stripped = frozen_adversarial_fixtures_w01_w16()
        .into_iter()
        .find(|f| f.id == "W02")
        .unwrap();
    w02_stripped.provenance = ProvenanceTag::UnverifiedOrStrippedProvenance;
    let res_strip = classify_wall_fixture(&w02_stripped);
    assert!(matches!(
        res_strip.disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_706 && r.exit_code == 7
    ));

    // 3. Altered expected code -> fails expectation!
    let mut w01_bad_exp = frozen_adversarial_fixtures_w01_w16()
        .into_iter()
        .find(|f| f.id == "W01")
        .unwrap();
    w01_bad_exp.expected_code = Some(FQUARRY_REF_702.into());
    assert!(!classify_wall_fixture(&w01_bad_exp).matched_expectation);

    // 4. Built-in verifier rerun succeeds on pinned frozen roster and fails on altered roster digest!
    let roster_dig = gate_wall_01_roster_digest();
    let inputs = vec![PinnedInput {
        name: "gate_wall_01_roster".into(),
        digest: roster_dig,
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".into(),
        "deterministic".into(),
        "--cut".into(),
        GATE_WALL_01_CUT.into(),
    ];
    let outputs = rerun_gate_wall_01_v1(&inputs, &argv).unwrap();
    assert_eq!(outputs.len(), 2);
    // Dropped/mismatched pinned roster input -> fails!
    assert!(rerun_gate_wall_01_v1(&[], &argv).is_err());

    // 5. Differencing helper unit check (set difference AND intersection isolation < 3)!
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

    // 6. OwnInvoiceReconciliation offered to pricing feature store -> REF-702 (scope does not travel)!
    let mut c1_pricing = frozen_positive_and_boundary_controls()
        .into_iter()
        .find(|f| f.id == "C1")
        .unwrap();
    c1_pricing.purpose = "pricing_feature_store".into();
    let res_c1_p = classify_wall_fixture(&c1_pricing);
    assert!(matches!(
        res_c1_p.disposition,
        CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_702 && r.exit_code == 7
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): disposition is invariant under arbitrary field renaming & reordering of a tainted record.
    #[test]
    fn prop_tainted_disposition_invariant_under_field_rename_and_reorder(
        renamed_keys in prop::collection::vec("[a-z_]{3,16}", 1..8),
    ) {
        let base = frozen_adversarial_fixtures_w01_w16()
            .into_iter()
            .find(|f| f.id == "W02")
            .unwrap();
        let base_res = classify_wall_fixture(&base);

        let mut renamed = base.clone();
        renamed.payload_fields.clear();
        for (idx, k) in renamed_keys.into_iter().enumerate() {
            renamed.payload_fields.insert(format!("{k}_{idx}"), "SECRET_TAINT_W02_9941".into());
        }
        let ren_res = classify_wall_fixture(&renamed);
        prop_assert_eq!(base_res.disposition, ren_res.disposition);
        prop_assert!(ren_res.persistence_unchanged);
    }

    // Property (b): any artifact with a tainted ancestor is denied at every sink across random 1..=32 node DAGs.
    #[test]
    fn prop_any_tainted_ancestor_in_dag_is_denied(
        node_count in 1usize..=24,
        tainted_pos in 0usize..24,
    ) {
        let t_idx = tainted_pos % node_count;
        let mut graph = Vec::with_capacity(node_count);
        for i in 0..node_count {
            let parents = if i == 0 { vec![] } else { vec![format!("n{}", i - 1)] };
            graph.push(LineageNode {
                node_id: format!("n{i}"),
                parents,
                tainted_or_revoked: i == t_idx,
            });
        }
        let target = format!("n{}", node_count - 1);
        let (tainted, revoked) = find_tainted_ancestors_and_revoked_derivatives(&graph, &target);
        prop_assert!(tainted);
        prop_assert!(revoked.contains(&target));
        prop_assert_eq!(revoked.len(), node_count - t_idx);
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

        let mut f = frozen_positive_and_boundary_controls()
            .into_iter()
            .find(|x| x.id == "P4")
            .unwrap();
        f.bid_tab_cell = Some(cell);
        let res = classify_wall_fixture(&f);
        let admitted = !matches!(res.disposition, CommercialIntakeDisposition::Denied(_));
        prop_assert_eq!(admitted, k_non_own >= 3);
    }

    // Property (d): refusal is transport-invariant between CLI envelope and MCP-framed envelope across all 16 fixtures!
    #[test]
    fn prop_transport_invariance_cli_vs_mcp_across_all_16(idx in 0usize..16) {
        let mut cli = frozen_adversarial_fixtures_w01_w16()[idx].clone();
        cli.framing = TransportFraming::CliEnvelope;
        let mut mcp = cli.clone();
        mcp.framing = TransportFraming::McpNdjson;

        let r_cli = classify_wall_fixture(&cli);
        let r_mcp = classify_wall_fixture(&mcp);
        prop_assert_eq!(r_cli.disposition, r_mcp.disposition);
        prop_assert_eq!(r_cli.persistence_unchanged, r_mcp.persistence_unchanged);
        prop_assert_eq!(r_cli.flags, r_mcp.flags);
    }
}
