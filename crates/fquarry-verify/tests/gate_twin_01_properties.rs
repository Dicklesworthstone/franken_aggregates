#![forbid(unsafe_code)]
//! Property tests for `GATE-TWIN-01` M0 (`BD-021.14` / `fq-gwx`), covering all four
//! required invariants `(a)–(d)`:
//! (a) Roll-ups are invariant under reordering and splitting of legs and lots, and conserve mass
//!     exactly (random DAGs of 1–20 nodes, 1–50 movements in integer quanta, §40.4 V3).
//! (b) An `IssuerPropertyDisclosure` never changes any undisclosed site's interval or coverage
//!     (1–10 properties, random disclosed subsets).
//! (c) `V(A)` is monotone non-increasing in `A` and its sign changes strictly at `29,000` st
//!     (`A in 0..=60,000` st).
//! (d) Bitemporal `select_as_of(valid_at, known_at)` at a `known_at` before an assertion's
//!     `first_available` never returns that assertion (random histories of 1–20 edits).

use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::twin::{
    BigRat, BitemporalAssertion, BoundaryKind, IdNamespace, IssuerDisclosureSelection,
    IssuerPropertyDisclosure, LotMovement, ObservationOperator, PropertyDisclosureKind,
    PropertySelectionScope, QuantityRange, RelationKey, SiteInferenceState, TimeInterval,
    TwinMassUnit, TypedElementId, VerificationStatus, apply_item_1304_disclosure,
    evaluate_rail_option_value, rollup_lot_movements, select_as_of, sites_state_digest,
};
use proptest::prelude::*;

fn dag_movements_strategy() -> impl Strategy<Value = (usize, Vec<LotMovement>, usize)> {
    (1usize..=20, 1usize..=50).prop_flat_map(|(n_nodes, n_moves)| {
        let move_specs = prop::collection::vec(
            (
                0usize..n_nodes,
                0usize..n_nodes,
                1i128..=50_000,
                0u8..3,
                any::<bool>(),
            ),
            n_moves..=n_moves,
        );
        (Just(n_nodes), move_specs, 0usize..n_moves).prop_map(|(n_nodes, specs, split_idx)| {
            let mut moves = Vec::with_capacity(specs.len());
            for (idx, (u_raw, v_raw, q, kind_tag, final_flag)) in specs.into_iter().enumerate() {
                // Enforce DAG direction (u < v) for internal transfers so cycles cannot obscure conservation.
                let (u, v) = if u_raw <= v_raw {
                    (u_raw, v_raw)
                } else {
                    (v_raw, u_raw)
                };
                let (boundary, from_node, to_node, is_final) = match kind_tag {
                    0 => (
                        BoundaryKind::Inbound,
                        "EXTERNAL".to_string(),
                        format!("N{u}"),
                        false,
                    ),
                    1 => (
                        BoundaryKind::Outbound,
                        format!("N{u}"),
                        "EXTERNAL".to_string(),
                        final_flag,
                    ),
                    _ if u < v => (
                        BoundaryKind::InternalTransfer,
                        format!("N{u}"),
                        format!("N{v}"),
                        false,
                    ),
                    _ => (
                        BoundaryKind::Inbound,
                        "EXTERNAL".to_string(),
                        format!("N{u}"),
                        false,
                    ),
                };
                moves.push(LotMovement {
                    movement_key: format!("mv-{idx}"),
                    lot_id: format!("lot-{idx}"),
                    from_node,
                    to_node,
                    quanta: q,
                    crosses_boundary: boundary,
                    is_final_consumption: is_final,
                });
            }
            (n_nodes, moves, split_idx)
        })
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// (a) Roll-ups are invariant under reordering and splitting of legs/lots and conserve mass
    /// exactly across random DAGs of 1–20 nodes and 1–50 integer-quanta movements.
    #[test]
    fn prop_a_dag_rollups_reorder_split_invariant_and_exact_conservation(
        (_n_nodes, moves, split_idx) in dag_movements_strategy(),
        perm_seed in any::<u64>(),
    ) {
        let base = rollup_lot_movements(&moves).unwrap();

        // Exact conservation identity: sum of net node balances == net_inward_quanta (internal transfers cancel).
        let sum_node_nets: i128 = base.net_by_node.values().copied().sum();
        prop_assert_eq!(sum_node_nets, base.net_inward_quanta);
        prop_assert_eq!(
            base.net_inward_quanta,
            base.gross_inbound_quanta - base.gross_outbound_quanta
        );

        // Reorder invariance (deterministic rotation + reversal keyed by perm_seed).
        let mut reordered = moves.clone();
        let len = reordered.len();
        reordered.rotate_left((perm_seed as usize) % len);
        if perm_seed & 1 == 1 {
            reordered.reverse();
        }
        let reord_res = rollup_lot_movements(&reordered).unwrap();
        prop_assert_eq!(&reord_res, &base);

        // Lot/leg split invariance: split one movement into two sub-lots summing to the exact same quanta.
        let mut split_moves = moves.clone();
        let target = split_moves.remove(split_idx % len);
        let part_a = target.quanta / 2;
        let part_b = target.quanta - part_a;
        split_moves.push(LotMovement {
            movement_key: format!("{}:a", target.movement_key),
            lot_id: format!("{}:a", target.lot_id),
            quanta: part_a,
            ..target.clone()
        });
        split_moves.push(LotMovement {
            movement_key: format!("{}:b", target.movement_key),
            lot_id: format!("{}:b", target.lot_id),
            quanta: part_b,
            ..target
        });
        let split_res = rollup_lot_movements(&split_moves).unwrap();
        prop_assert_eq!(split_res.gross_inbound_quanta, base.gross_inbound_quanta);
        prop_assert_eq!(split_res.gross_outbound_quanta, base.gross_outbound_quanta);
        prop_assert_eq!(split_res.net_inward_quanta, base.net_inward_quanta);
        prop_assert_eq!(split_res.final_consumption_quanta, base.final_consumption_quanta);
        prop_assert_eq!(split_res.net_by_node, base.net_by_node);
    }

    /// (b) An Item 1304 disclosure never changes any undisclosed site's interval, coverage count,
    /// or measured observation digest across 1–10 properties and random disclosed subsets.
    #[test]
    fn prop_b_disclosure_never_alters_undisclosed_sites(
        n_props in 2usize..=10,
        disclosed_flags in prop::collection::vec(any::<bool>(), 10..=10),
        lowers in prop::collection::vec(100_000i128..=1_000_000, 10..=10),
        widths in prop::collection::vec(50_000i128..=500_000, 10..=10),
        reported_delta in 1i128..=100_000,
    ) {
        let issuer = TypedElementId::new(IdNamespace::EntityId, "ENT-PROP");
        let period = TimeInterval::new(20250101, 20260101).unwrap();

        let mut sites = Vec::with_capacity(n_props);
        let mut disclosed_indices = Vec::new();
        let mut undisclosed_indices = Vec::new();
        for (i, ((&lo_val, &w_val), &is_disclosed)) in lowers
            .iter()
            .zip(widths.iter())
            .zip(disclosed_flags.iter())
            .take(n_props)
            .enumerate()
        {
            let lo = BigRat::from_int(lo_val);
            let hi = BigRat::from_int(lo_val + w_val);
            let meas_val = BigRat::from_int(lo_val + w_val / 2);
            let meas_dig = blake3_wire_digest(format!("meas:{i}:{lo_val}").as_bytes());
            sites.push(SiteInferenceState {
                site_id: TypedElementId::new(IdNamespace::SiteId, format!("SITE-{i}")),
                coverage_count: u64::from(i % 2 == 0),
                interval: QuantityRange {
                    lower: lo,
                    upper: hi,
                    unit: TwinMassUnit::ShortTon,
                },
                measured_obs_value: Some(meas_val),
                measured_obs_digest: Some(meas_dig),
                issuer_disclosures: Vec::new(),
            });
            if is_disclosed {
                disclosed_indices.push(i);
            } else {
                undisclosed_indices.push(i);
            }
        }
        // Guarantee at least 1 disclosed and 1 undisclosed property for a non-vacuous test.
        if disclosed_indices.is_empty() {
            disclosed_indices.push(0);
            undisclosed_indices.retain(|&idx| idx != 0);
        }
        if undisclosed_indices.is_empty() {
            let moved = disclosed_indices.pop().unwrap();
            undisclosed_indices.push(moved);
        }

        let undisc_before: Vec<SiteInferenceState> =
            undisclosed_indices.iter().map(|&i| sites[i].clone()).collect();
        let undisc_digest_before = sites_state_digest(&undisc_before).unwrap();
        let meas_digests_before: Vec<_> = sites.iter().map(|s| s.measured_obs_digest.clone()).collect();

        let selection = IssuerDisclosureSelection {
            id: "sel:prop-b".to_string(),
            issuer: issuer.clone(),
            filing: "snap:prop-b".to_string(),
            period,
            scope: PropertySelectionScope::MaterialSubset {
                properties: disclosed_indices
                    .iter()
                    .map(|&i| sites[i].site_id.clone())
                    .collect(),
            },
            summary_tables: Vec::new(),
        };

        let mut current = sites;
        for &d_idx in &disclosed_indices {
            let rep_val = BigRat::from_int(lowers[d_idx] + reported_delta);
            let disc = IssuerPropertyDisclosure {
                issuer: issuer.clone(),
                property: current[d_idx].site_id.clone(),
                filing: format!("snap:prop-b:{d_idx}"),
                kind: PropertyDisclosureKind::Item1304PropertyTable,
                period,
                operator: ObservationOperator::IssuerPropertyProduction,
                basis: "item_1304_property_table".to_string(),
                reported_production: Some(QuantityRange {
                    lower: rep_val.clone(),
                    upper: rep_val,
                    unit: TwinMassUnit::ShortTon,
                }),
                reported_reserves_resources: None,
                selection: selection.id.clone(),
                verification: VerificationStatus::UnverifiedIssuerClaim,
            };
            current = apply_item_1304_disclosure(&current, &selection, &disc)
                .unwrap()
                .updated_sites;
        }

        let undisc_after: Vec<SiteInferenceState> =
            undisclosed_indices.iter().map(|&i| current[i].clone()).collect();
        let undisc_digest_after = sites_state_digest(&undisc_after).unwrap();
        prop_assert_eq!(undisc_digest_before, undisc_digest_after);
        prop_assert_eq!(undisc_before, undisc_after);
        let meas_digests_after: Vec<_> =
            current.iter().map(|s| s.measured_obs_digest.clone()).collect();
        prop_assert_eq!(meas_digests_before, meas_digests_after);
    }

    /// (c) `V(A) = 3 * max(0, 35,000 - A) - 18,000` is monotone non-increasing in `A` over
    /// `0..=60,000` st and changes sign strictly at `A = 29,000` st.
    #[test]
    fn prop_c_twin_a1_monotone_and_exact_breakeven_29000(
        a1 in 0i128..=60_000,
        a2 in 0i128..=60_000,
    ) {
        let disp = BigRat::from_int(3);
        let cost = BigRat::from_int(18_000);
        let (lo, hi) = if a1 <= a2 { (a1, a2) } else { (a2, a1) };
        let v_lo = evaluate_rail_option_value(lo, 0, 35_000, 60_000, &disp, &cost).unwrap();
        let v_hi = evaluate_rail_option_value(hi, 0, 35_000, 60_000, &disp, &cost).unwrap();
        prop_assert!(v_lo >= v_hi, "V({lo})={v_lo:?} < V({hi})={v_hi:?}");

        for (a, v) in [(lo, &v_lo), (hi, &v_hi)] {
            if a < 29_000 {
                prop_assert!(v.is_positive(), "expected V({a}) > 0");
            } else if a == 29_000 {
                prop_assert!(v.is_zero(), "expected V(29000) == 0");
            } else {
                prop_assert!(v.is_negative(), "expected V({a}) < 0");
            }
        }
    }

    /// (d) Bitemporal selection at `known_at` strictly before an assertion's `first_available`
    /// never returns that assertion across random histories of 1–20 edits.
    #[test]
    fn prop_d_bitemporal_selection_never_leaks_future_availability(
        edits in prop::collection::vec((1i64..=500, 1i64..=500), 1..=20),
        query_valid in 1i64..=500,
        query_known in 0i64..=500,
    ) {
        let subject = TypedElementId::new(IdNamespace::SiteId, "SITE-BITEMP");
        let mut assertions = Vec::with_capacity(edits.len());
        for (idx, (v_start, avail)) in edits.into_iter().enumerate() {
            let supersedes = if idx > 0 {
                Some(format!("e-{}", idx - 1))
            } else {
                None
            };
            assertions.push(BitemporalAssertion {
                id: format!("e-{idx}"),
                relation: RelationKey::LegalParent,
                subject: subject.clone(),
                object: TypedElementId::new(IdNamespace::EntityId, format!("OWNER-{idx}")),
                valid_start: v_start,
                valid_end: None,
                first_available: avail,
                recorded_at: avail,
                supersedes,
                asset_scoped: false,
            });
        }
        let selected = select_as_of(
            &assertions,
            &subject,
            RelationKey::LegalParent,
            query_valid,
            query_known,
        );
        if let Some(a) = selected {
            prop_assert!(
                a.first_available <= query_known,
                "future availability leak: first_available={} > known_at={}",
                a.first_available,
                query_known
            );
            prop_assert!(
                a.valid_start <= query_valid,
                "invalid validity start: valid_start={} > valid_at={}",
                a.valid_start,
                query_valid
            );
        } else {
            // If None was returned, every assertion must either be unavailable at query_known,
            // start after query_valid, or be superseded by another visible assertion.
            let any_unmasked = assertions.iter().any(|a| {
                a.valid_start <= query_valid
                    && a.first_available <= query_known
                    && !assertions.iter().any(|b| {
                        b.valid_start <= query_valid
                            && b.first_available <= query_known
                            && b.supersedes.as_deref() == Some(a.id.as_str())
                    })
            });
            prop_assert!(!any_unmasked);
        }
    }
}
