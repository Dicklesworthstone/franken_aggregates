#![forbid(unsafe_code)]
//! Property-based tests for `fquarry-verify::known_answers::logi_int` (BD-021.13 / `fq-rmp` AC).
//!
//! Covers all 5 required properties:
//! (a) Random tiny transport instances (2-4 sources, 1-3 sinks, integer caps 0-100 st, integer
//!     costs $1-$50/st, demand 0-200 st): exact min-cost flow equals exhaustive enumeration on
//!     single-sink sub-instances and every returned flow satisfies caps, conservation, and `g = 0`.
//! (b) Scaling all costs by `k` in `1..=1_000_000` leaves the optimal flow set unchanged and
//!     multiplies the objective by `k` exactly.
//! (c) Permuting node and arc order leaves objective and canonical JCS output bytes unchanged.
//! (d) `g` is invariant under common cost scaling when `|U|, |L| >= $1`.
//! (e) No reported flow is negative and mass is conserved at every node.

use std::collections::BTreeMap;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::logi_int::{
    BipartiteTransportProblem, NetworkArc, NodeBalance, SignedNetworkProblem,
    TransportOrderProblem, check_signed_network_flows, compute_optimality_gap_cents,
    enumerate_signed_network, enumerate_transport_order, solve_bipartite_transport_exact,
};
use fquarry_wire::canonical::to_jcs_bytes;
use proptest::prelude::*;

fn arb_bipartite_transport() -> impl Strategy<Value = BipartiteTransportProblem> {
    (2usize..=4, 1usize..=3).prop_flat_map(|(n_src, n_snk)| {
        let src_caps = prop::collection::vec(0u64..=100, n_src);
        let snk_dems = prop::collection::vec(0u64..=200, n_snk);
        let n_arcs = n_src * n_snk;
        let arc_caps = prop::collection::vec(0u64..=100, n_arcs);
        // Integer costs $1-$50/st expressed in integer cents (`100..=5_000` in $1 steps).
        let arc_costs = prop::collection::vec(1i128..=50, n_arcs);
        (src_caps, snk_dems, arc_caps, arc_costs).prop_map(move |(sc, sd, ac, costs)| {
            let sources: Vec<(String, u64)> = sc
                .into_iter()
                .enumerate()
                .map(|(i, c)| (format!("S{i}"), c))
                .collect();
            let sinks: Vec<(String, u64)> = sd
                .into_iter()
                .enumerate()
                .map(|(j, d)| (format!("D{j}"), d))
                .collect();
            let mut arcs = Vec::with_capacity(n_arcs);
            let mut idx = 0usize;
            for i in 0..n_src {
                for j in 0..n_snk {
                    arcs.push(NetworkArc {
                        id: format!("S{i}->D{j}"),
                        from: format!("S{i}"),
                        to: format!("D{j}"),
                        capacity: Some(ac[idx]),
                        unit_cost_cents: costs[idx] * 100,
                    });
                    idx += 1;
                }
            }
            BipartiteTransportProblem {
                sources,
                sinks,
                arcs,
            }
        })
    })
}

/// The most tons that any integer flow on `arcs` moves, and the least it costs to move them, by trying every flow.
/// `left` holds what each source and sink still has.
fn best_by_enumeration(arcs: &[NetworkArc], left: &mut BTreeMap<String, u64>) -> (u64, i128) {
    let Some((arc, rest)) = arcs.split_first() else {
        return (0, 0);
    };
    let most = arc
        .capacity
        .unwrap()
        .min(left[&arc.from])
        .min(left[&arc.to]);
    (0..=most)
        .map(|tons| {
            *left.get_mut(&arc.from).unwrap() -= tons;
            *left.get_mut(&arc.to).unwrap() -= tons;
            let (moved, cost) = best_by_enumeration(rest, left);
            *left.get_mut(&arc.from).unwrap() += tons;
            *left.get_mut(&arc.to).unwrap() += tons;
            (moved + tons, cost + i128::from(tons) * arc.unit_cost_cents)
        })
        .max_by_key(|&(moved, cost)| (moved, -cost))
        .unwrap()
}

fn arb_single_sink_order() -> impl Strategy<Value = TransportOrderProblem> {
    (2usize..=4, 0u64..=200).prop_flat_map(|(n_src, demand)| {
        let caps = prop::collection::vec(0u64..=30, n_src);
        let costs = prop::collection::vec(1i128..=50, n_src);
        (caps, costs).prop_map(move |(caps, costs)| {
            let arcs = caps
                .into_iter()
                .zip(costs)
                .enumerate()
                .map(|(i, (c, p))| NetworkArc {
                    id: format!("S{i}->D0"),
                    from: format!("S{i}"),
                    to: "D0".to_string(),
                    capacity: Some(c),
                    unit_cost_cents: p * 100,
                })
                .collect();
            TransportOrderProblem {
                requested_dry_st: Some(demand),
                outside_supply_dry_st: 0,
                arcs,
            }
        })
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Property (a) + (e): on random tiny transport instances (2-4 sources, 1-3 sinks,
    /// caps 0-100 st, costs $1-$50/st, demand 0-200 st), every returned flow is non-negative,
    /// respects every arc/source/sink cap, conserves mass at every node, and matches the
    /// exhaustive enumerator on single-sink instances.
    #[test]
    fn prop_a_and_e_bipartite_transport_caps_conservation_and_nonnegativity(
        prob in arb_bipartite_transport()
    ) {
        let cert = solve_bipartite_transport_exact(&prob).expect("exact bipartite solve");
        prop_assert!(cert.discrete_feasible);
        prop_assert_eq!(cert.gap.num(), 0);
        prop_assert_eq!(cert.gap.den(), 1);
        prop_assert!(cert.within_optimality_gap);

        let mut src_out: BTreeMap<String, u64> =
            prob.sources.iter().map(|(id, _)| (id.clone(), 0)).collect();
        let mut snk_in: BTreeMap<String, u64> =
            prob.sinks.iter().map(|(id, _)| (id.clone(), 0)).collect();
        let mut recomputed: i128 = 0;

        for arc in &prob.arcs {
            let f = cert.flows[&arc.id];
            prop_assert!(f >= 0, "negative flow {f} on {}", arc.id);
            let f_u = f as u64;
            prop_assert!(f_u <= arc.capacity.unwrap());
            *src_out.get_mut(&arc.from).unwrap() += f_u;
            *snk_in.get_mut(&arc.to).unwrap() += f_u;
            recomputed += i128::from(f) * arc.unit_cost_cents;
        }
        prop_assert_eq!(cert.feasible_objective_cents, Some(recomputed));
        prop_assert_eq!(cert.lower_bound_cents, Some(recomputed));

        let mut total_out = 0u64;
        for (id, sup) in &prob.sources {
            let used = src_out[id];
            prop_assert!(used <= *sup);
            total_out += used;
        }
        let mut total_in = 0u64;
        for (id, dem) in &prob.sinks {
            let recv = snk_in[id];
            prop_assert!(recv <= *dem);
            total_in += recv;
        }
        prop_assert_eq!(total_out, total_in);
        let bal = cert.demand_balance.expect("demand balance");
        prop_assert_eq!(bal.fulfilled, total_in);
        prop_assert_eq!(bal.fulfilled + bal.outside + bal.shortage, bal.requested);
    }

    /// Property (a) cross-check: exhaustive integer enumerator agrees identically in objective
    /// with the exact bipartite min-cost flow solver on random single-sink transport orders.
    #[test]
    fn prop_a_exhaustive_enumerator_equals_bipartite_solver_objective(
        order in arb_single_sink_order()
    ) {
        let enum_cert = enumerate_transport_order(&order).expect("exhaustive order");
        let sources: Vec<(String, u64)> = order
            .arcs
            .iter()
            .map(|a| (a.from.clone(), a.capacity.unwrap()))
            .collect();
        let sinks = vec![("D0".to_string(), order.requested_dry_st.unwrap())];
        let bip_cert = solve_bipartite_transport_exact(&BipartiteTransportProblem {
            sources,
            sinks,
            arcs: order.arcs.clone(),
        })
        .expect("bipartite order");
        prop_assert_eq!(enum_cert.feasible_objective_cents, bip_cert.feasible_objective_cents);
        prop_assert_eq!(enum_cert.demand_balance, bip_cert.demand_balance);
    }

    /// Property (a) for several sinks: with caps small enough to try every flow, none moves more tons than the
    /// returned one, or as many for less.
    #[test]
    fn prop_a_enumerated_optimum_equals_bipartite_solver_with_one_to_three_sinks(
        mut prob in arb_bipartite_transport()
    ) {
        for (_, cap) in prob.sources.iter_mut().chain(&mut prob.sinks) {
            *cap %= 5;
        }
        for arc in &mut prob.arcs {
            arc.capacity = arc.capacity.map(|cap| cap % 3);
        }
        let mut left = prob.sources.iter().chain(&prob.sinks).cloned().collect();
        let (moved, cost) = best_by_enumeration(&prob.arcs, &mut left);
        let cert = solve_bipartite_transport_exact(&prob).expect("exact bipartite solve");
        prop_assert_eq!(cert.feasible_objective_cents, Some(cost));
        prop_assert_eq!(cert.demand_balance.expect("demand balance").fulfilled, moved);
    }

    /// Property (b): scaling all arc costs by `k` in `1..=1_000_000` preserves the optimal flow
    /// set and multiplies the objective by `k` exactly.
    #[test]
    fn prop_b_cost_scaling_preserves_optimal_flows_and_scales_objective_exact(
        prob in arb_bipartite_transport(),
        k in 1i128..=1_000_000i128,
    ) {
        let base = solve_bipartite_transport_exact(&prob).expect("base solve");
        let mut scaled = prob.clone();
        for arc in &mut scaled.arcs {
            arc.unit_cost_cents *= k;
        }
        let scaled_cert = solve_bipartite_transport_exact(&scaled).expect("scaled solve");

        let base_obj = base.feasible_objective_cents.unwrap();
        let scaled_obj = scaled_cert.feasible_objective_cents.unwrap();
        prop_assert_eq!(scaled_obj, base_obj * k);

        // Verify original optimal flows remain optimal under scaled costs (same optimal set).
        let mut base_flows_under_scaled_costs: i128 = 0;
        for arc in &scaled.arcs {
            base_flows_under_scaled_costs += i128::from(base.flows[&arc.id]) * arc.unit_cost_cents;
        }
        prop_assert_eq!(base_flows_under_scaled_costs, scaled_obj);
        prop_assert_eq!(base.flows, scaled_cert.flows);
    }

    /// Property (c): permuting node and arc order leaves objective AND canonical JCS output
    /// bytes byte-for-byte identical.
    #[test]
    fn prop_c_permutation_invariance_objective_and_canonical_bytes(
        prob in arb_bipartite_transport(),
        rot_src in 0usize..=8,
        rot_snk in 0usize..=8,
        rot_arc in 0usize..=16,
        reverse_all in any::<bool>(),
    ) {
        let base = solve_bipartite_transport_exact(&prob).expect("base");
        let mut perm = prob.clone();
        if !perm.sources.is_empty() {
            let r = rot_src % perm.sources.len();
            perm.sources.rotate_left(r);
        }
        if !perm.sinks.is_empty() {
            let r = rot_snk % perm.sinks.len();
            perm.sinks.rotate_left(r);
        }
        if !perm.arcs.is_empty() {
            let r = rot_arc % perm.arcs.len();
            perm.arcs.rotate_left(r);
        }
        if reverse_all {
            perm.sources.reverse();
            perm.sinks.reverse();
            perm.arcs.reverse();
        }
        let permuted = solve_bipartite_transport_exact(&perm).expect("permuted");
        prop_assert_eq!(base.feasible_objective_cents, permuted.feasible_objective_cents);
        let base_jcs = to_jcs_bytes(&base, VERIFY_BUDGET).expect("base jcs");
        let perm_jcs = to_jcs_bytes(&permuted, VERIFY_BUDGET).expect("perm jcs");
        prop_assert_eq!(base_jcs, perm_jcs);
    }

    /// Property (d): `g = (U - L) / max(1 USD, |U|, |L|)` is invariant under common positive
    /// cost scaling `k` in `1..=1_000_000` whenever `|U|, |L| >= $1` (`100` cents).
    #[test]
    fn prop_d_gap_scale_invariance_above_one_dollar(
        l_cents in 100i128..=100_000_000i128,
        delta_cents in 0i128..=10_000_000i128,
        k in 1i128..=1_000_000i128,
    ) {
        let u_cents = l_cents + delta_cents;
        let g1 = compute_optimality_gap_cents(u_cents, l_cents).expect("g1");
        let g2 = compute_optimality_gap_cents(u_cents * k, l_cents * k).expect("g2");
        prop_assert_eq!(g1, g2);
    }

    /// Property (e) on signed networks: exhaustive enumeration never produces negative flows
    /// and strictly conserves mass at every node.
    #[test]
    fn prop_e_signed_network_nonnegative_and_mass_conserved(
        a_cap in 0u64..=40,
        b_cap in 0u64..=40,
        a_cost in 100i128..=5_000,
        b_cost in 100i128..=5_000,
    ) {
        let total = a_cap + b_cap;
        let prob = SignedNetworkProblem {
            nodes: vec![
                NodeBalance { id: "A".to_string(), balance: a_cap as i64 },
                NodeBalance { id: "B".to_string(), balance: b_cap as i64 },
                NodeBalance { id: "C".to_string(), balance: -(total as i64) },
            ],
            arcs: vec![
                NetworkArc {
                    id: "A->C".to_string(),
                    from: "A".to_string(),
                    to: "C".to_string(),
                    capacity: Some(a_cap),
                    unit_cost_cents: a_cost,
                },
                NetworkArc {
                    id: "B->C".to_string(),
                    from: "B".to_string(),
                    to: "C".to_string(),
                    capacity: Some(b_cap),
                    unit_cost_cents: b_cost,
                },
            ],
        };
        let cert = enumerate_signed_network(&prob).expect("signed network");
        for (&_, &f) in &cert.flows {
            prop_assert!(f >= 0);
        }
        let checked = check_signed_network_flows(&prob, &cert.flows).expect("conservation");
        prop_assert_eq!(cert.feasible_objective_cents, Some(checked));
    }
}
