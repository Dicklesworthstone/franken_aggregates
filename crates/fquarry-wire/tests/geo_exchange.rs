//! `BD-052` (`GATE-GEO-04`, `FMT-GEO-1`, `INV-GEO-1..3`) unit and property tests for
//! `fquarry_wire::exchange::geo`.

use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, CrsRef, DirectedLane, FQUARRY_REF_130, FQUARRY_REF_206,
    FQUARRY_REF_207, GEO_ARTIFACT_SCHEMA_V1, GeoErrorBudgetRef, GeoNode, GeoProducerRef,
    GeoQueryContext, HalfOpenIntervalWire, LaneCertificateScopeRef, LaneQuantityRefs,
    ScopedLaneCertificate, SupportMapping, SupportMappingEntry, VerticalDatumRef, blake3_bytes,
    evaluate_lane_firm_supply, geo_explain, geo_show, geo_verify,
};
use fquarry_wire::exchange::{BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent};
use proptest::prelude::*;

const PURPOSE: &str = "firm_supply.yard_to_truck_gate.v1";
const START_NS: i128 = 1_767_225_600_000_000_000;
const CUT_NS: i128 = 1_780_000_000_000_000_000;
const END_NS: i128 = 1_798_761_600_000_000_000;

fn window(s: i128, e: i128) -> HalfOpenIntervalWire {
    HalfOpenIntervalWire {
        start_ns: PosixNanos(s),
        end_ns: PosixNanos(e),
    }
}

fn scope(
    kind: &str,
    route_id: &str,
    from: &str,
    to: &str,
    vehicle: &str,
    product_use: &str,
    pred: &str,
) -> LaneCertificateScopeRef {
    LaneCertificateScopeRef {
        predicate_kind: kind.to_owned(),
        route_id: route_id.to_owned(),
        direction_from: from.to_owned(),
        direction_to: to.to_owned(),
        vehicle_class: vehicle.to_owned(),
        product_use: product_use.to_owned(),
        service_predicate: pred.to_owned(),
    }
}

fn reqs_for(lane: &DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)> {
    vec![
        (
            scope("legal", &lane.id, &lane.from, &lane.to, "class8_80k", "item247", "bridge_80k"),
            true,
        ),
        (
            scope("eligible", &lane.id, &lane.from, &lane.to, "class8_80k", "item247", "dot_src"),
            true,
        ),
        (
            scope("operable", &lane.id, &lane.from, &lane.to, "class8_80k", "item247", "scale_hrs"),
            true,
        ),
        (
            scope("legal", &lane.id, &lane.from, &lane.to, "class8_80k", "item247", "rail_xing"),
            false,
        ),
    ]
}

fn qualified_lane(id: &str, from: &str, to: &str, legal_win: HalfOpenIntervalWire) -> DirectedLane {
    let w = window(START_NS, END_NS);
    DirectedLane {
        id: id.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        metrics: LaneQuantityRefs {
            distance_m: ExactU128(420),
            elevation_delta_mm: ExactI128(1_000),
        },
        physical: ScopedLaneCertificate {
            scope: scope("physical", id, from, to, "class8_80k", "item247", "road_phys"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:1".into(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope("legal", id, from, to, "class8_80k", "item247", "bridge_80k"),
                state: CertificateState::VerifiedTrue {
                    witness: "wit:legal:1".into(),
                    valid: legal_win,
                },
            },
            ScopedLaneCertificate {
                scope: scope("legal", id, from, to, "class8_80k", "item247", "rail_xing"),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:na".into(),
                    rule: "RULE-NO-RAIL".into(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope("eligible", id, from, to, "class8_80k", "item247", "dot_src"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:elig:1".into(),
                valid: w,
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope("operable", id, from, to, "class8_80k", "item247", "scale_hrs"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:oper:1".into(),
                valid: w,
            },
        }],
    }
}

fn base_artifact(lanes: Vec<DirectedLane>) -> CompiledGeoArtifact {
    CompiledGeoArtifact {
        schema: GEO_ARTIFACT_SCHEMA_V1.into(),
        manifest: blake3_bytes(b"manifest-self"),
        support_map: "supmap:m0:1".into(),
        producer: GeoProducerRef {
            producer_id: "fquarry-oracles::geo_m0".into(),
            software_version: "0.1.0".into(),
            tool_digest: blake3_bytes(b"tool"),
            transform_options: "nad83".into(),
            region_of_applicability: "US-TX-DFW".into(),
            raw_source_lineage: vec![blake3_bytes(b"raw")],
            acquired_at_ns: PosixNanos(START_NS),
            synthetic: true,
        },
        crs_horizontal: CrsRef {
            code: "EPSG:2276".into(),
            datum: "NAD83".into(),
        },
        crs_vertical: Some(VerticalDatumRef {
            code: "NAVD88".into(),
            realization: "GEOID18".into(),
        }),
        geoid_grid: Some(blake3_bytes(b"geoid18")),
        transform_digest: blake3_bytes(b"xform"),
        valid: window(START_NS, END_NS),
        error_budget: GeoErrorBudgetRef {
            horizontal_tol_mm: ExactU128(500),
            vertical_tol_mm: ExactU128(150),
            basis: "m0".into(),
        },
        nodes: vec![
            GeoNode {
                id: "yard-1".into(),
                role: "Origin".into(),
                label: "Yard 1".into(),
            },
            GeoNode {
                id: "gate-1".into(),
                role: "Destination".into(),
                label: "Gate 1".into(),
            },
        ],
        lanes,
        surveys: Vec::new(),
    }
}

fn pack(art: &CompiledGeoArtifact, purpose: &str) -> (ExchangeManifest, Vec<u8>) {
    let body = art
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("canonical JCS");
    let manifest = ExchangeManifest {
        schema: EXCHANGE_SCHEMA_V1.into(),
        bytes: ExactU128(body.len() as u128),
        body: blake3_bytes(&body),
        purpose: purpose.into(),
        cut: "cut.m0.geo.v1".into(),
        parent: ExpectedParent::Genesis,
        producer: "fquarry-oracles".into(),
        source_access: "synthetic".into(),
        body_encoding: BodyEncoding::CanonicalJson,
    };
    (manifest, body)
}

fn supmap() -> SupportMapping {
    SupportMapping {
        mapping_id: "supmap:m0:1".into(),
        purpose: PURPOSE.into(),
        version: "1.0.0".into(),
        entries: vec![
            SupportMappingEntry {
                support_id: "sup:yard-1".into(),
                role: "Origin".into(),
                geo_node_id: "yard-1".into(),
                geo_artifact_id: "geo:1".into(),
            },
            SupportMappingEntry {
                support_id: "sup:gate-1".into(),
                role: "Destination".into(),
                geo_node_id: "gate-1".into(),
                geo_artifact_id: "geo:1".into(),
            },
        ],
        require_disjoint_supports: true,
    }
}

#[test]
fn fmt_geo_1_round_trip_crs_binding_cut_validity_conflicts_and_not_applicable_checks() {
    let ctx = GeoQueryContext {
        expected_purpose: PURPOSE,
        expected_from: "yard-1",
        expected_to: "gate-1",
        cut_ns: PosixNanos(CUT_NS),
        budget: DecodeBudget::standard(),
    };
    let good = base_artifact(vec![qualified_lane("l1", "yard-1", "gate-1", window(START_NS, END_NS))]);
    let (m, raw) = pack(&good, PURPOSE);
    let decoded = CompiledGeoArtifact::decode_strict(&raw, DecodeBudget::standard()).expect("round trip");
    assert_eq!(decoded, good);

    // show / explain / verify succeed on P1.
    let s = geo_show(&m, &raw, &ctx, reqs_for).expect("show");
    assert_eq!(s.lane_states.len(), 1);
    let ex = geo_explain(&m, &raw, &ctx, reqs_for).expect("explain");
    assert_eq!(ex.qualified_lanes, vec!["l1".to_owned()]);
    let vr = geo_verify(&m, &raw, &supmap(), &ctx, reqs_for).expect("verify");
    assert_eq!(vr.qualified_lanes, vec!["l1".to_owned()]);

    // Wrong horizontal CRS -> REF-130 exit 3 with M0 robot-docs remedy.
    let mut bad_crs = good.clone();
    bad_crs.crs_horizontal.code = "EPSG:3857".into();
    let (mc, rc) = pack(&bad_crs, PURPOSE);
    let err = geo_verify(&mc, &rc, &supmap(), &ctx, reqs_for).expect_err("bad CRS");
    assert_eq!(err.refusal_code, FQUARRY_REF_130);
    assert_eq!(err.exit_code, 3);
    assert_eq!(err.next_actions, vec!["fquarry robot-docs refusal FQUARRY-REF-130"]);

    // Wrong vertical datum -> REF-130 exit 3.
    let mut bad_v = good.clone();
    bad_v.crs_vertical = Some(VerticalDatumRef {
        code: "NGVD29".into(),
        realization: "OLD".into(),
    });
    let (mv, rv) = pack(&bad_v, PURPOSE);
    assert_eq!(
        geo_verify(&mv, &rv, &supmap(), &ctx, reqs_for)
            .expect_err("bad vertical datum")
            .refusal_code,
        FQUARRY_REF_130
    );

    // Expired cut & not-yet-valid cut -> REF-206 exit 4.
    let expired_ctx = GeoQueryContext {
        cut_ns: PosixNanos(END_NS), // half-open [START, END) excludes END!
        ..ctx
    };
    let e_exp = geo_verify(&m, &raw, &supmap(), &expired_ctx, reqs_for).expect_err("expired");
    assert_eq!(e_exp.refusal_code, FQUARRY_REF_206);
    assert_eq!(e_exp.exit_code, 4);
    let early_ctx = GeoQueryContext {
        cut_ns: PosixNanos(START_NS - 1),
        ..ctx
    };
    assert_eq!(
        geo_verify(&m, &raw, &supmap(), &early_ctx, reqs_for)
            .expect_err("not yet valid")
            .refusal_code,
        FQUARRY_REF_206
    );

    // Absent scope yields UnknownUnchecked -> REF-206 exit 4.
    let mut absent = good.clone();
    absent.lanes[0].operable.clear();
    let (ma, ra) = pack(&absent, PURPOSE);
    assert_eq!(
        geo_verify(&ma, &ra, &supmap(), &ctx, reqs_for)
            .expect_err("absent scope")
            .refusal_code,
        FQUARRY_REF_206
    );

    // Two conflicting active certificates for one scope -> REF-207 exit 8.
    let mut conflict = good.clone();
    conflict.lanes[0].legal.push(ScopedLaneCertificate {
        scope: scope("legal", "l1", "yard-1", "gate-1", "class8_80k", "item247", "bridge_80k"),
        state: CertificateState::VerifiedFalse {
            witness: "wit:conflict".into(),
            rule: "RULE-CONFLICT".into(),
            valid: window(START_NS, END_NS),
            reason: "contradiction".into(),
        },
    });
    let (mcf, rcf) = pack(&conflict, PURPOSE);
    assert_eq!(
        geo_verify(&mcf, &rcf, &supmap(), &ctx, reqs_for)
            .expect_err("conflicting active certs")
            .refusal_code,
        FQUARRY_REF_207
    );

    // NotApplicable missing rule/witness -> validated like any other witness -> REF-207!
    let mut bad_na = good;
    bad_na.lanes[0].legal[1].state = CertificateState::NotApplicable {
        witness: "".into(),
        rule: "RULE-NO-RAIL".into(),
        valid: window(START_NS, END_NS),
    };
    let (mna, rna) = pack(&bad_na, PURPOSE);
    assert_eq!(
        geo_verify(&mna, &rna, &supmap(), &ctx, reqs_for)
            .expect_err("empty NotApplicable witness")
            .refusal_code,
        FQUARRY_REF_207
    );
}

fn arb_cert_state() -> impl Strategy<Value = CertificateState> {
    let w = window(START_NS, END_NS);
    let stale = window(START_NS, CUT_NS - 1);
    prop_oneof![
        Just(CertificateState::VerifiedTrue {
            witness: "wit:ok".into(),
            valid: w,
        }),
        Just(CertificateState::VerifiedTrue {
            witness: "wit:stale".into(),
            valid: stale,
        }),
        Just(CertificateState::VerifiedFalse {
            witness: "wit:no".into(),
            rule: "RULE-NO".into(),
            valid: w,
            reason: "posted".into(),
        }),
        Just(CertificateState::UnknownUnchecked {
            missing: vec!["need".into()],
        }),
        Just(CertificateState::Expired {
            expired_at: PosixNanos(CUT_NS - 1),
            prior_witness: "wit:old".into(),
        }),
        Just(CertificateState::NotApplicable {
            witness: "wit:na".into(),
            rule: "RULE-NA".into(),
            valid: w,
        }),
    ]
}

proptest! {
    /// Property (a) (`INV-GEO-3`): firm supply is admitted IFF physical is valid `VerifiedTrue`,
    /// every applicable predicate has a scope-matched valid `VerifiedTrue`, and every inapplicable
    /// predicate has a scope-matched valid `NotApplicable`.
    #[test]
    fn prop_inv_geo_3_firm_supply_iff_all_scoped_witnesses_valid(
        phys_state in arb_cert_state(),
        legal_app_state in arb_cert_state(),
        legal_na_state in arb_cert_state(),
        elig_state in arb_cert_state(),
        oper_state in arb_cert_state(),
    ) {
        let cut = PosixNanos(CUT_NS);
        let lane = DirectedLane {
            id: "l1".into(),
            from: "yard-1".into(),
            to: "gate-1".into(),
            metrics: LaneQuantityRefs {
                distance_m: ExactU128(300),
                elevation_delta_mm: ExactI128(0),
            },
            physical: ScopedLaneCertificate {
                scope: scope("physical", "l1", "yard-1", "gate-1", "class8_80k", "item247", "road_phys"),
                state: phys_state.clone(),
            },
            legal: vec![
                ScopedLaneCertificate {
                    scope: scope("legal", "l1", "yard-1", "gate-1", "class8_80k", "item247", "bridge_80k"),
                    state: legal_app_state.clone(),
                },
                ScopedLaneCertificate {
                    scope: scope("legal", "l1", "yard-1", "gate-1", "class8_80k", "item247", "rail_xing"),
                    state: legal_na_state.clone(),
                },
            ],
            eligible: vec![ScopedLaneCertificate {
                scope: scope("eligible", "l1", "yard-1", "gate-1", "class8_80k", "item247", "dot_src"),
                state: elig_state.clone(),
            }],
            operable: vec![ScopedLaneCertificate {
                scope: scope("operable", "l1", "yard-1", "gate-1", "class8_80k", "item247", "scale_hrs"),
                state: oper_state.clone(),
            }],
        };

        let is_valid_true = |st: &CertificateState| matches!(st, CertificateState::VerifiedTrue { valid, .. } if valid.contains(cut));
        let is_valid_na = |st: &CertificateState| matches!(st, CertificateState::NotApplicable { valid, .. } if valid.contains(cut));

        let expected = is_valid_true(&phys_state)
            && is_valid_true(&legal_app_state)
            && is_valid_na(&legal_na_state)
            && is_valid_true(&elig_state)
            && is_valid_true(&oper_state);

        let res = evaluate_lane_firm_supply(&lane, &reqs_for(&lane), cut);
        prop_assert_eq!(res.is_ok(), expected);
    }

    /// Property (b): reversing lane direction or changing declared purpose while keeping the
    /// manifest digest valid ALWAYS yields `FQUARRY-REF-207` (exit 8).
    #[test]
    fn prop_reversed_direction_or_wrong_purpose_with_valid_digest_gives_ref_207(
        reverse_dir in any::<bool>(),
        alt_purpose_idx in 0u8..3,
    ) {
        let wrong_purpose = match alt_purpose_idx {
            0 => "wrong.purpose.survey.v1",
            1 => "wrong.purpose.blast.v1",
            _ => "wrong.purpose.export.v1",
        };
        let ctx = GeoQueryContext {
            expected_purpose: PURPOSE,
            expected_from: "yard-1",
            expected_to: "gate-1",
            cut_ns: PosixNanos(CUT_NS),
            budget: DecodeBudget::standard(),
        };
        let (art, purp) = if reverse_dir {
            (
                base_artifact(vec![qualified_lane("l-rev", "gate-1", "yard-1", window(START_NS, END_NS))]),
                PURPOSE,
            )
        } else {
            (
                base_artifact(vec![qualified_lane("l1", "yard-1", "gate-1", window(START_NS, END_NS))]),
                wrong_purpose,
            )
        };
        let (m, raw) = pack(&art, purp);
        let err = geo_verify(&m, &raw, &supmap(), &ctx, reqs_for).expect_err("must fail REF-207");
        prop_assert_eq!(err.refusal_code, FQUARRY_REF_207);
        prop_assert_eq!(err.exit_code, 8);
    }

    /// Property (c): any certificate whose operands (`vehicle_class` or `product_use`) differ from
    /// the requested predicate leaves the requested predicate unproved (`FQUARRY-REF-206`, exit 4).
    #[test]
    fn prop_mismatched_certificate_operands_always_refuse_ref_206(
        mismatch_vehicle in any::<bool>(),
        alt_tag in "[a-z0-9_]{3,10}",
    ) {
        prop_assume!(alt_tag != "class8_80k" && alt_tag != "item247");
        let mut lane = qualified_lane("l1", "yard-1", "gate-1", window(START_NS, END_NS));
        if mismatch_vehicle {
            lane.legal[0].scope.vehicle_class = alt_tag;
        } else {
            lane.eligible[0].scope.product_use = alt_tag;
        }
        let err = evaluate_lane_firm_supply(&lane, &reqs_for(&lane), PosixNanos(CUT_NS))
            .expect_err("operand mismatch must refuse REF-206");
        prop_assert_eq!(err.refusal_code, FQUARRY_REF_206);
        prop_assert_eq!(err.exit_code, 4);
    }
}

#[test]
fn pass1_audit_regressions_reject_support_mapping_mismatch_wrong_route_id_and_dup_lanes() {
    let ctx = GeoQueryContext {
        expected_purpose: PURPOSE,
        expected_from: "yard-1",
        expected_to: "gate-1",
        cut_ns: PosixNanos(CUT_NS),
        budget: DecodeBudget::standard(),
    };
    let art = base_artifact(vec![qualified_lane(
        "lane-1",
        "yard-1",
        "gate-1",
        window(START_NS, END_NS),
    )]);
    let (m, raw) = pack(&art, PURPOSE);

    // 1. SupportMapping with mismatched mapping_id refuses REF-207!
    let mut bad_map_id = supmap();
    bad_map_id.mapping_id = "supmap:wrong:999".into();
    let e1 = geo_verify(&m, &raw, &bad_map_id, &ctx, reqs_for).expect_err("bad mapping_id");
    assert_eq!(e1.refusal_code, FQUARRY_REF_207);

    // 2. SupportMapping with mismatched purpose refuses REF-207!
    let mut bad_map_purp = supmap();
    bad_map_purp.purpose = "other.purpose.v1".into();
    let e2 = geo_verify(&m, &raw, &bad_map_purp, &ctx, reqs_for).expect_err("bad purpose");
    assert_eq!(e2.refusal_code, FQUARRY_REF_207);

    // 3. Certificate scope route_id != lane.id refuses REF-207!
    let mut bad_route_lane = qualified_lane("lane-1", "yard-1", "gate-1", window(START_NS, END_NS));
    bad_route_lane.legal[0].scope.route_id = "lane-other".into();
    let (m3, raw3) = pack(&base_artifact(vec![bad_route_lane]), PURPOSE);
    let e3 = geo_verify(&m3, &raw3, &supmap(), &ctx, reqs_for).expect_err("wrong route_id");
    assert_eq!(e3.refusal_code, FQUARRY_REF_207);

    // 4. Duplicate lane IDs refuse REF-207!
    let l1 = qualified_lane("lane-1", "yard-1", "gate-1", window(START_NS, END_NS));
    let (m4, raw4) = pack(&base_artifact(vec![l1.clone(), l1]), PURPOSE);
    let e4 = geo_verify(&m4, &raw4, &supmap(), &ctx, reqs_for).expect_err("duplicate lane.id");
    assert_eq!(e4.refusal_code, FQUARRY_REF_207);
}
