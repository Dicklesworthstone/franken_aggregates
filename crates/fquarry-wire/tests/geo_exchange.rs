//! `BD-052` (`GATE-GEO-04`, `FMT-GEO-1`, `INV-GEO-1..3`) unit, property, and planted-negative
//! tests for `fquarry_wire::exchange::geo`.

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, CrsRef, DirectedLane, FQUARRY_REF_130, FQUARRY_REF_206,
    FQUARRY_REF_207, GEO_ARTIFACT_SCHEMA_V1, GeoErrorBudgetRef, GeoNode, GeoProducerRef,
    GeoQueryContext, HalfOpenIntervalWire, LaneCertificateScopeRef, LaneQuantityRefs,
    ScopedLaneCertificate, SupportMapping, SupportMappingEntry, VerticalDatumRef, VolumeEnclosure,
    blake3_bytes, compute_geo_manifest_context_digest, evaluate_lane_firm_supply, geo_explain,
    geo_show, geo_verify,
};
use fquarry_wire::exchange::{BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent};
use proptest::prelude::*;

const PURPOSE: &str = "firm_supply.yard_to_truck_gate.v1";
const CUT_ID: &str = "cut.m0.geo.v1";
const PRODUCER_ID: &str = "fquarry-oracles::geo_m0_compiler@0.1.0";
const SOURCE_ACCESS: &str = "synthetic.m0.bounded";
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
            scope(
                "legal",
                &lane.id,
                &lane.from,
                &lane.to,
                "class8_80k",
                "item247",
                "bridge_80k",
            ),
            true,
        ),
        (
            scope(
                "eligible",
                &lane.id,
                &lane.from,
                &lane.to,
                "class8_80k",
                "item247",
                "dot_src",
            ),
            true,
        ),
        (
            scope(
                "operable",
                &lane.id,
                &lane.from,
                &lane.to,
                "class8_80k",
                "item247",
                "scale_hrs",
            ),
            true,
        ),
        (
            scope(
                "legal",
                &lane.id,
                &lane.from,
                &lane.to,
                "class8_80k",
                "item247",
                "rail_xing",
            ),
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
            scope: scope(
                "physical",
                id,
                from,
                to,
                "class8_80k",
                "item247",
                "road_phys",
            ),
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
            scope: scope(
                "operable",
                id,
                from,
                to,
                "class8_80k",
                "item247",
                "scale_hrs",
            ),
            state: CertificateState::VerifiedTrue {
                witness: "wit:oper:1".into(),
                valid: w,
            },
        }],
    }
}

fn manifest_ctx_for(purpose: &str, producer: &str) -> WireDigest {
    compute_geo_manifest_context_digest(
        purpose,
        CUT_ID,
        &ExpectedParent::Genesis,
        producer,
        SOURCE_ACCESS,
        BodyEncoding::CanonicalJson,
    )
    .expect("manifest context digest")
}

fn base_artifact(lanes: Vec<DirectedLane>) -> CompiledGeoArtifact {
    CompiledGeoArtifact {
        schema: GEO_ARTIFACT_SCHEMA_V1.into(),
        manifest: manifest_ctx_for(PURPOSE, PRODUCER_ID),
        support_map: "supmap:m0:1".into(),
        producer: GeoProducerRef {
            producer_id: PRODUCER_ID.into(),
            software_version: "fquarry-oracles=0.1.0;kernel=epsg2276-ftus-lcc-exact-v1".into(),
            tool_digest: blake3_bytes(b"tool-params-v1"),
            transform_options: "nad83_tx_nc_ftus_to_meters_exact_mm".into(),
            region_of_applicability: "US-TX-DFW".into(),
            raw_source_lineage: vec![blake3_bytes(b"raw-survey-table-v1")],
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
        geoid_grid: Some(blake3_bytes(b"synthetic-dfw-geoid18-grid-v1")),
        transform_digest: blake3_bytes(b"xform-epsg2276-navd88-v1"),
        valid: window(START_NS, END_NS),
        error_budget: GeoErrorBudgetRef {
            horizontal_tol_mm: ExactU128(587),
            vertical_tol_mm: ExactU128(204),
            basis: "rss_2sigma_endpoint_plus_lcc_scale_and_geoid_v1".into(),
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

/// Pack a `CompiledGeoArtifact` with a matching `ExchangeManifest` (`artifact.producer.producer_id`
/// equals `manifest.producer` and `artifact.manifest` equals the manifest context digest).
fn pack(art: &CompiledGeoArtifact, purpose: &str) -> (ExchangeManifest, Vec<u8>) {
    let mut bound = art.clone();
    bound.manifest = manifest_ctx_for(purpose, &bound.producer.producer_id);
    pack_raw(&bound, purpose, &bound.producer.producer_id)
}

/// Pack without rewriting `artifact.manifest` or `manifest.producer` (for planted negative tests).
fn pack_raw(
    art: &CompiledGeoArtifact,
    purpose: &str,
    manifest_producer: &str,
) -> (ExchangeManifest, Vec<u8>) {
    let body = art
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("canonical JCS");
    let manifest = ExchangeManifest {
        schema: EXCHANGE_SCHEMA_V1.into(),
        bytes: ExactU128(body.len() as u128),
        body: blake3_bytes(&body),
        purpose: purpose.into(),
        cut: CUT_ID.into(),
        parent: ExpectedParent::Genesis,
        producer: manifest_producer.into(),
        source_access: SOURCE_ACCESS.into(),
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
    let good = base_artifact(vec![qualified_lane(
        "l1",
        "yard-1",
        "gate-1",
        window(START_NS, END_NS),
    )]);
    let (m, raw) = pack(&good, PURPOSE);
    let decoded =
        CompiledGeoArtifact::decode_strict(&raw, DecodeBudget::standard()).expect("round trip");
    assert_eq!(decoded, good);

    // show / explain / verify succeed on P1.
    let s = geo_show(&m, &raw, &ctx, reqs_for).expect("show");
    assert_eq!(s.lane_states.len(), 1);
    assert!(s.lane_states[0].firm_supply_admitted);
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
    assert_eq!(
        err.next_actions,
        vec!["fquarry robot-docs refusal FQUARRY-REF-130"]
    );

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
        scope: scope(
            "legal",
            "l1",
            "yard-1",
            "gate-1",
            "class8_80k",
            "item247",
            "bridge_80k",
        ),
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

const ASKED: GeoQueryContext<'static> = GeoQueryContext {
    expected_purpose: PURPOSE,
    expected_from: "yard-1",
    expected_to: "gate-1",
    cut_ns: PosixNanos(CUT_NS),
    budget: DecodeBudget::standard(),
};

/// The one state that proves a predicate: verified if the predicate applies, else ruled inapplicable.
fn proof(applies: bool) -> CertificateState {
    let valid = window(START_NS, END_NS);
    if applies {
        CertificateState::VerifiedTrue {
            witness: "wit:ok".into(),
            valid,
        }
    } else {
        CertificateState::NotApplicable {
            witness: "wit:na".into(),
            rule: "RULE-NA".into(),
            valid,
        }
    }
}

fn arb_cert_state() -> impl Strategy<Value = CertificateState> {
    let verified = |witness: &str, valid| CertificateState::VerifiedTrue {
        witness: witness.into(),
        valid,
    };
    prop_oneof![
        Just(proof(true)),
        Just(proof(false)),
        Just(verified("wit:stale", window(START_NS, CUT_NS))),
        Just(verified("wit:early", window(CUT_NS + 1, END_NS))),
        Just(CertificateState::NotApplicable {
            witness: "wit:na".into(),
            rule: "RULE-NA".into(),
            valid: window(START_NS, CUT_NS),
        }),
        Just(CertificateState::VerifiedFalse {
            witness: "wit:no".into(),
            rule: "RULE-NO".into(),
            valid: window(START_NS, END_NS),
            reason: "posted".into(),
        }),
        Just(CertificateState::UnknownUnchecked {
            missing: vec!["need".into()],
        }),
        Just(CertificateState::Expired {
            expired_at: PosixNanos(CUT_NS - 1),
            prior_witness: "wit:old".into(),
        }),
    ]
}

/// The operands of a scope that the reader leaves to the predicate. The other four belong to the lane.
const PREDICATE_OPERANDS: usize = 3;

/// Makes one operand of a scope name something else.
fn name_another(scope: &mut LaneCertificateScopeRef, operand: usize, suffix: &str) {
    let operand = match operand {
        0 => &mut scope.vehicle_class,
        1 => &mut scope.product_use,
        2 => &mut scope.service_predicate,
        3 => &mut scope.route_id,
        4 => &mut scope.direction_from,
        5 => &mut scope.direction_to,
        _ => &mut scope.predicate_kind,
    };
    operand.push_str(suffix);
}

/// A lane's certificate for one requested predicate: its state, and the operand that names something else, if any.
type Certificate = Option<(CertificateState, Option<usize>)>;

/// Mostly a proof, so that whole lanes qualify too.
fn arb_certificate(applies: bool) -> impl Strategy<Value = Certificate> {
    let other = prop::option::of(0..PREDICATE_OPERANDS);
    prop_oneof![
        6 => Just(Some((proof(applies), None))),
        1 => prop::option::weighted(0.8, (arb_cert_state(), other)),
    ]
}

/// Whether the lane starts at the yard that is asked for, the state of its road, and what it shows for each predicate
/// of `reqs_for`.
type LaneShows = (bool, CertificateState, [Certificate; 4]);

fn arb_lane() -> impl Strategy<Value = LaneShows> {
    let road = prop_oneof![6 => Just(proof(true)), 1 => arb_cert_state()];
    let certificates = [true, true, true, false].map(arb_certificate);
    (any::<bool>(), road, certificates)
}

fn lane_that_shows(number: usize, (from_yard, road, certificates): &LaneShows) -> DirectedLane {
    let from = if *from_yard { "yard-1" } else { "pit-1" };
    let id = format!("l{number}");
    let mut lane = qualified_lane(&id, from, "gate-1", window(START_NS, END_NS));
    lane.physical.state = road.clone();
    let requested = reqs_for(&lane);
    (lane.legal, lane.eligible, lane.operable) = Default::default();
    for ((mut scope, _), certificate) in requested.into_iter().zip(certificates) {
        let Some((state, other)) = certificate.clone() else {
            continue;
        };
        if let Some(operand) = other {
            name_another(&mut scope, operand, "_other");
        }
        let list = match scope.predicate_kind.as_str() {
            "legal" => &mut lane.legal,
            "eligible" => &mut lane.eligible,
            _ => &mut lane.operable,
        };
        list.push(ScopedLaneCertificate { scope, state });
    }
    lane
}

fn artifact_that_shows(lanes: &[LaneShows]) -> CompiledGeoArtifact {
    let lanes = lanes.iter().enumerate();
    let mut artifact = base_artifact(lanes.map(|(n, shows)| lane_that_shows(n, shows)).collect());
    artifact.nodes.push(GeoNode {
        id: "pit-1".into(),
        role: "Origin".into(),
        label: "Pit 1".into(),
    });
    artifact
}

fn turn_around(lane: &mut DirectedLane) {
    std::mem::swap(&mut lane.from, &mut lane.to);
}

proptest! {
    /// Property (a) (`INV-GEO-3`): a lane supplies firmly iff its road and every applicable predicate are verified for
    /// exactly the operands asked for, and the inapplicable one is ruled out for them. `show`, `explain` and `verify`
    /// agree on it for a whole lane set, which decodes to what was encoded in every certificate state.
    #[test]
    fn prop_inv_geo_3_firm_supply_iff_all_scoped_witnesses_valid(
        lanes in prop::collection::vec(arb_lane(), 1..5),
    ) {
        let artifact = artifact_that_shows(&lanes);
        let (manifest, raw) = pack(&artifact, PURPOSE);
        let decoded = CompiledGeoArtifact::decode_strict(&raw, ASKED.budget).expect("decodes");
        prop_assert_eq!(&decoded.lanes, &artifact.lanes);

        let proofs = [true, true, true, false].map(|applies| Some((proof(applies), None)));
        let firm: Vec<bool> = lanes
            .iter()
            .map(|(_, road, certificates)| *road == proof(true) && *certificates == proofs)
            .collect();
        let named = |wanted: bool| -> Vec<String> {
            let lanes = firm.iter().enumerate().filter(|(_, firm)| **firm == wanted);
            lanes.map(|(number, _)| format!("l{number}")).collect()
        };

        let shown = geo_show(&manifest, &raw, &ASKED, reqs_for).expect("show");
        let admitted: Vec<bool> = shown.lane_states.iter().map(|l| l.firm_supply_admitted).collect();
        prop_assert_eq!(&admitted, &firm);
        let explained = geo_explain(&manifest, &raw, &ASKED, reqs_for).expect("explain");
        let excluded: Vec<String> = explained.excluded_lanes.into_iter().map(|(id, _)| id).collect();
        prop_assert_eq!((explained.qualified_lanes, excluded), (named(true), named(false)));

        let connected = lanes.iter().zip(&firm).any(|((from_yard, ..), firm)| *from_yard && *firm);
        match geo_verify(&manifest, &raw, &supmap(), &ASKED, reqs_for) {
            Ok(report) => {
                prop_assert!(connected);
                prop_assert_eq!(report.qualified_lanes, named(true));
            }
            Err(refusal) => {
                prop_assert!(!connected);
                prop_assert_eq!((refusal.refusal_code.as_str(), refusal.exit_code), (FQUARRY_REF_206, 4));
            }
        }
    }

    /// Property (b): under a valid digest, a lane turned against its certificates, a connection that only leads the
    /// other way, and another purpose all fail binding (`FQUARRY-REF-207`, exit 8), whatever the certificates say.
    #[test]
    fn prop_reversed_direction_or_wrong_purpose_with_valid_digest_gives_ref_207(
        mut lanes in prop::collection::vec(arb_lane(), 1..5),
        one in any::<prop::sample::Index>(),
        purpose in "[a-z0-9_.]{1,40}",
    ) {
        prop_assume!(purpose != PURPOSE);
        lanes[0].0 = true; // at least one lane from the yard
        let artifact = artifact_that_shows(&lanes);

        let mut one_turned = artifact.clone();
        turn_around(one.get_mut(&mut one_turned.lanes));
        let mut all_turned = artifact.clone();
        for lane in &mut all_turned.lanes {
            turn_around(lane);
            let lists = [&mut lane.legal, &mut lane.eligible, &mut lane.operable];
            let listed = lists.into_iter().flatten();
            for certificate in listed.chain([&mut lane.physical]) {
                let scope = &mut certificate.scope;
                std::mem::swap(&mut scope.direction_from, &mut scope.direction_to);
            }
        }
        for (changed, purpose) in
            [(&one_turned, PURPOSE), (&all_turned, PURPOSE), (&artifact, purpose.as_str())]
        {
            let (manifest, raw) = pack(changed, purpose);
            prop_assert_eq!(&manifest.body, &blake3_bytes(&raw));
            let refusal = geo_verify(&manifest, &raw, &supmap(), &ASKED, reqs_for).expect_err("207");
            prop_assert_eq!((refusal.refusal_code.as_str(), refusal.exit_code), (FQUARRY_REF_207, 8));
        }
    }

    /// Property (c): a proof for any other operand leaves the requested predicate unproved (`FQUARRY-REF-206`, exit 4).
    /// If the operand is the lane's own, the exchange contradicts itself and the reader refuses it before that (207).
    #[test]
    fn prop_mismatched_certificate_operands_always_refuse_ref_206(
        which in 0usize..4,
        operand in 0usize..7,
        suffix in "[a-z0-9_]{1,10}",
    ) {
        let mut lane = qualified_lane("l1", "yard-1", "gate-1", window(START_NS, END_NS));
        let certificate = match which {
            0 => &mut lane.legal[0],
            1 => &mut lane.legal[1],
            2 => &mut lane.eligible[0],
            _ => &mut lane.operable[0],
        };
        name_another(&mut certificate.scope, operand, &suffix);
        let refusal = evaluate_lane_firm_supply(&lane, &reqs_for(&lane), ASKED.cut_ns).expect_err("206");
        prop_assert_eq!((refusal.refusal_code.as_str(), refusal.exit_code), (FQUARRY_REF_206, 4));

        let (manifest, raw) = pack(&base_artifact(vec![lane]), PURPOSE);
        let refusal = geo_verify(&manifest, &raw, &supmap(), &ASKED, reqs_for).expect_err("refused");
        let code = if operand < PREDICATE_OPERANDS { FQUARRY_REF_206 } else { FQUARRY_REF_207 };
        prop_assert_eq!(refusal.refusal_code, code);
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

#[test]
fn planted_negatives_for_bd052_defect10_all_validator_and_support_mapping_bypasses() {
    let ctx = GeoQueryContext {
        expected_purpose: PURPOSE,
        expected_from: "yard-1",
        expected_to: "gate-1",
        cut_ns: PosixNanos(CUT_NS),
        budget: DecodeBudget::standard(),
    };
    let good = base_artifact(vec![qualified_lane(
        "l1",
        "yard-1",
        "gate-1",
        window(START_NS, END_NS),
    )]);
    let zero_digest = WireDigest::parse_hex(&"0".repeat(64)).expect("zero digest");

    // 1. Producer mismatch between artifact.producer.producer_id and manifest.producer -> REF-207.
    let (m_prod, raw_prod) = pack_raw(&good, PURPOSE, "different-producer");
    assert_eq!(
        geo_verify(&m_prod, &raw_prod, &supmap(), &ctx, reqs_for)
            .expect_err("producer mismatch")
            .refusal_code,
        FQUARRY_REF_207
    );

    // 2. Unbound / placeholder artifact.manifest digest -> REF-207.
    let mut bad_manifest_ref = good.clone();
    bad_manifest_ref.manifest = blake3_bytes(b"manifest-self-ref-placeholder");
    let (m_mr, raw_mr) = pack_raw(&bad_manifest_ref, PURPOSE, PRODUCER_ID);
    assert_eq!(
        geo_verify(&m_mr, &raw_mr, &supmap(), &ctx, reqs_for)
            .expect_err("placeholder artifact.manifest")
            .refusal_code,
        FQUARRY_REF_207
    );
    let mut zero_manifest_ref = good.clone();
    zero_manifest_ref.manifest = zero_digest.clone();
    let (m_zm, raw_zm) = pack_raw(&zero_manifest_ref, PURPOSE, PRODUCER_ID);
    assert_eq!(
        geo_verify(&m_zm, &raw_zm, &supmap(), &ctx, reqs_for)
            .expect_err("all-zero artifact.manifest")
            .refusal_code,
        FQUARRY_REF_207
    );

    // 3. All-zero tool_digest & raw_source_lineage -> REF-207.
    let mut zero_tool = good.clone();
    zero_tool.producer.tool_digest = zero_digest.clone();
    let (m_zt, raw_zt) = pack(&zero_tool, PURPOSE);
    assert_eq!(
        geo_verify(&m_zt, &raw_zt, &supmap(), &ctx, reqs_for)
            .expect_err("all-zero tool_digest")
            .refusal_code,
        FQUARRY_REF_207
    );
    let mut zero_lin = good.clone();
    zero_lin.producer.raw_source_lineage = vec![zero_digest.clone()];
    let (m_zl, raw_zl) = pack(&zero_lin, PURPOSE);
    assert_eq!(
        geo_verify(&m_zl, &raw_zl, &supmap(), &ctx, reqs_for)
            .expect_err("all-zero lineage")
            .refusal_code,
        FQUARRY_REF_207
    );

    // 4. All-zero geoid_grid -> REF-130.
    let mut zero_geoid = good.clone();
    zero_geoid.geoid_grid = Some(zero_digest);
    let (m_zg, raw_zg) = pack(&zero_geoid, PURPOSE);
    assert_eq!(
        geo_verify(&m_zg, &raw_zg, &supmap(), &ctx, reqs_for)
            .expect_err("all-zero geoid_grid")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 5. Forged NAD83 prefix datum `"NAD83_FAKE"` -> REF-130!
    let mut fake_datum = good.clone();
    fake_datum.crs_horizontal.datum = "NAD83_FAKE".into();
    let (m_fd, raw_fd) = pack(&fake_datum, PURPOSE);
    assert_eq!(
        geo_verify(&m_fd, &raw_fd, &supmap(), &ctx, reqs_for)
            .expect_err("NAD83_FAKE datum")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 6. EPSG:6584 requires exact NAD83(2011) -> plain "NAD83" refused REF-130.
    let mut mismatch_2011 = good.clone();
    mismatch_2011.crs_horizontal.code = "EPSG:6584".into();
    mismatch_2011.crs_horizontal.datum = "NAD83".into();
    let (m_2011, raw_2011) = pack(&mismatch_2011, PURPOSE);
    assert_eq!(
        geo_verify(&m_2011, &raw_2011, &supmap(), &ctx, reqs_for)
            .expect_err("EPSG:6584 without NAD83(2011)")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 7. Missing crs_vertical when lane has non-zero elevation_delta_mm -> REF-130!
    let mut no_vert = good.clone();
    no_vert.crs_vertical = None;
    no_vert.geoid_grid = None;
    let (m_nv, raw_nv) = pack(&no_vert, PURPOSE);
    assert_eq!(
        geo_verify(&m_nv, &raw_nv, &supmap(), &ctx, reqs_for)
            .expect_err("non-zero elevation_delta_mm without vertical datum")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 8. Empty vertical realization -> REF-130!
    let mut empty_real = good.clone();
    empty_real.crs_vertical = Some(VerticalDatumRef {
        code: "NAVD88".into(),
        realization: "   ".into(),
    });
    let (m_er, raw_er) = pack(&empty_real, PURPOSE);
    assert_eq!(
        geo_verify(&m_er, &raw_er, &supmap(), &ctx, reqs_for)
            .expect_err("empty vertical realization")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 9. Survey with empty footprint_id or invalid acquired interval -> REF-207 / REF-130.
    let mut bad_survey = good.clone();
    bad_survey.surveys.push(VolumeEnclosure {
        id: "surv:1".into(),
        footprint_id: "".into(),
        acquired: window(START_NS, END_NS),
        volume_cubic_meters_milli: ExactU128(50_000),
    });
    let (m_bs, raw_bs) = pack(&bad_survey, PURPOSE);
    assert_eq!(
        geo_verify(&m_bs, &raw_bs, &supmap(), &ctx, reqs_for)
            .expect_err("survey empty footprint_id")
            .refusal_code,
        FQUARRY_REF_207
    );
    let mut bad_survey_iv = good.clone();
    bad_survey_iv.surveys.push(VolumeEnclosure {
        id: "surv:1".into(),
        footprint_id: "fp:stockpile-1".into(),
        acquired: window(END_NS, START_NS),
        volume_cubic_meters_milli: ExactU128(50_000),
    });
    let (m_bsi, raw_bsi) = pack(&bad_survey_iv, PURPOSE);
    assert_eq!(
        geo_verify(&m_bsi, &raw_bsi, &supmap(), &ctx, reqs_for)
            .expect_err("survey inverted acquired interval")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 10. Self-loop lane (from == to) -> REF-207; zero-length lane -> REF-130.
    let self_loop = qualified_lane("l-loop", "yard-1", "yard-1", window(START_NS, END_NS));
    let mut loop_art = good.clone();
    loop_art.lanes.push(self_loop);
    let (m_lp, raw_lp) = pack(&loop_art, PURPOSE);
    assert_eq!(
        geo_verify(&m_lp, &raw_lp, &supmap(), &ctx, reqs_for)
            .expect_err("self-loop lane")
            .refusal_code,
        FQUARRY_REF_207
    );
    let mut zero_len = good.clone();
    zero_len.lanes[0].metrics.distance_m = ExactU128(0);
    let (m_zlen, raw_zlen) = pack(&zero_len, PURPOSE);
    assert_eq!(
        geo_verify(&m_zlen, &raw_zlen, &supmap(), &ctx, reqs_for)
            .expect_err("zero distance_m")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 11. Empty error_budget.basis -> REF-130.
    let mut empty_basis = good.clone();
    empty_basis.error_budget.basis = " ".into();
    let (m_eb, raw_eb) = pack(&empty_basis, PURPOSE);
    assert_eq!(
        geo_verify(&m_eb, &raw_eb, &supmap(), &ctx, reqs_for)
            .expect_err("empty error_budget basis")
            .refusal_code,
        FQUARRY_REF_130
    );

    // 12. Conflicting same-scope certificates: VerifiedTrue + UnknownUnchecked AND VerifiedTrue + Expired -> REF-207!
    let mut conflict_unk = good.clone();
    conflict_unk.lanes[0].legal.push(ScopedLaneCertificate {
        scope: scope(
            "legal",
            "l1",
            "yard-1",
            "gate-1",
            "class8_80k",
            "item247",
            "bridge_80k",
        ),
        state: CertificateState::UnknownUnchecked {
            missing: vec!["unverified_bridge_update".into()],
        },
    });
    assert_eq!(
        evaluate_lane_firm_supply(
            &conflict_unk.lanes[0],
            &reqs_for(&conflict_unk.lanes[0]),
            PosixNanos(CUT_NS)
        )
        .expect_err("direct evaluate_lane_firm_supply VerifiedTrue+UnknownUnchecked")
        .refusal_code,
        FQUARRY_REF_207
    );
    let (m_cu, raw_cu) = pack(&conflict_unk, PURPOSE);
    assert_eq!(
        geo_verify(&m_cu, &raw_cu, &supmap(), &ctx, reqs_for)
            .expect_err("geo_verify VerifiedTrue+UnknownUnchecked")
            .refusal_code,
        FQUARRY_REF_207
    );

    let mut conflict_exp = good.clone();
    conflict_exp.lanes[0].legal.push(ScopedLaneCertificate {
        scope: scope(
            "legal",
            "l1",
            "yard-1",
            "gate-1",
            "class8_80k",
            "item247",
            "bridge_80k",
        ),
        state: CertificateState::Expired {
            expired_at: PosixNanos(CUT_NS - 10),
            prior_witness: "wit:expired-bridge".into(),
        },
    });
    assert_eq!(
        evaluate_lane_firm_supply(
            &conflict_exp.lanes[0],
            &reqs_for(&conflict_exp.lanes[0]),
            PosixNanos(CUT_NS)
        )
        .expect_err("direct evaluate_lane_firm_supply VerifiedTrue+Expired")
        .refusal_code,
        FQUARRY_REF_207
    );
    let (m_ce, raw_ce) = pack(&conflict_exp, PURPOSE);
    assert_eq!(
        geo_verify(&m_ce, &raw_ce, &supmap(), &ctx, reqs_for)
            .expect_err("geo_verify VerifiedTrue+Expired")
            .refusal_code,
        FQUARRY_REF_207
    );

    // 13. Expired artifact on geo_show AND geo_explain NEVER reports firm_supply_admitted=true or qualified_lanes!
    let mut expired_art = good.clone();
    expired_art.valid = window(START_NS, CUT_NS - 1);
    let (m_ex, raw_ex) = pack(&expired_art, PURPOSE);
    let show_ex = geo_show(&m_ex, &raw_ex, &ctx, reqs_for).expect("show expired");
    assert!(
        show_ex.lane_states.iter().all(|l| !l.firm_supply_admitted),
        "expired artifact must never claim firm_supply_admitted=true in geo_show"
    );
    let expl_ex = geo_explain(&m_ex, &raw_ex, &ctx, reqs_for).expect("explain expired");
    assert!(
        expl_ex.qualified_lanes.is_empty(),
        "expired artifact must admit 0 qualified_lanes in geo_explain"
    );
    assert_eq!(expl_ex.excluded_lanes.len(), 1);
    assert!(!expl_ex.gaps.is_empty());

    // 14. SupportMapping bypasses: role mismatch, mixed geo_artifact_id, aliased geo_node_id, unmapped target endpoint -> REF-207!
    let (m_good, raw_good) = pack(&good, PURPOSE);
    let mut bad_role = supmap();
    bad_role.entries[0].role = "Destination".into(); // node yard-1 is Origin!
    assert_eq!(
        geo_verify(&m_good, &raw_good, &bad_role, &ctx, reqs_for)
            .expect_err("SupportMapping role mismatch")
            .refusal_code,
        FQUARRY_REF_207
    );

    let mut mixed_art_id = supmap();
    mixed_art_id.entries[1].geo_artifact_id = "geo:other-artifact".into();
    assert_eq!(
        geo_verify(&m_good, &raw_good, &mixed_art_id, &ctx, reqs_for)
            .expect_err("SupportMapping mixed geo_artifact_id")
            .refusal_code,
        FQUARRY_REF_207
    );

    let mut aliased_node = supmap();
    aliased_node.entries.push(SupportMappingEntry {
        support_id: "sup:yard-1-alias".into(),
        role: "Origin".into(),
        geo_node_id: "yard-1".into(),
        geo_artifact_id: "geo:1".into(),
    });
    assert_eq!(
        geo_verify(&m_good, &raw_good, &aliased_node, &ctx, reqs_for)
            .expect_err("SupportMapping aliased geo_node_id under disjointness")
            .refusal_code,
        FQUARRY_REF_207
    );

    let mut unmapped_target = supmap();
    unmapped_target
        .entries
        .retain(|e| e.geo_node_id != "gate-1");
    assert_eq!(
        geo_verify(&m_good, &raw_good, &unmapped_target, &ctx, reqs_for)
            .expect_err("SupportMapping missing target endpoint gate-1")
            .refusal_code,
        FQUARRY_REF_207
    );
}
