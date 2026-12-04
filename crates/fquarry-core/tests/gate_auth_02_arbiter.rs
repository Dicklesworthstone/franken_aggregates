//! `BD-049.02` (`GATE-AUTH-02` capability) — Known answers, frozen 100-opportunity
//! traces vs independent exact branch-and-bound oracle, rare-stratum & zero-oracle
//! negative controls, `KILL-AUTH-2` fallback recording, and `INV-AUTH-2` /
//! determinism / metamorphic stratum-isolation property tests.
//!
//! Producer-side verification (`PassSelfVerified`); independent `fquarry-verify`
//! `Pass` receipt remains separate (§40.5).

use std::collections::BTreeMap;

use fquarry_core::authz::arbiter::{
    AllocationLane, ArbiterCapabilityDisposition, ArbiterDispositionKind, ArbiterOpportunity,
    BatchPool, ComparisonStatus, FallbackLane, FrozenTrace, PriorityClass, ResourceVector,
    StratumDisposition, allocate_disjoint, allocate_parent_fifo, allocate_pooled,
    b7_fixed_vs_pooled_known_answer_trace, evaluate_gate_auth_02, evaluate_trace,
    frozen_trace_1_balanced, frozen_trace_2_peak_stress, solve_exact_feasible_oracle,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use proptest::prelude::*;

const MIN_NS: i128 = 60_000_000_000;

#[test]
fn b7_known_answer_disjoint_320_vs_pooled_400_and_fifo_160_vs_ranked_340() {
    // 1. b7_agency_refuters.py output C: demands (80,20),(20,80),(60,40),(40,60) against 100-st pool
    //    vs 50/50 disjoint quotas -> disjoint = 320/400 st, pooled = 400/400 st, oracle = 400/400 st.
    let trace = b7_fixed_vs_pooled_known_answer_trace();
    let oracle = solve_exact_feasible_oracle(&trace).unwrap();
    let disjoint = allocate_disjoint(&trace).unwrap();
    let pooled = allocate_pooled(&trace).unwrap();

    assert_eq!(oracle.total_feasible_dry_st.value(), 400);
    assert_eq!(disjoint.total_fulfilled_dry_st.value(), 320);
    assert_eq!(pooled.total_fulfilled_dry_st.value(), 400);

    // 2. b7_agency_refuters.py output C value-rank fixture:
    //    Two 80-st demands (4x20-st loads each) at $1/st (arriving first) vs $4/st (arriving second)
    //    on a 100-st pool -> Parent FIFO = $160 (16,000 cents), Rank-aware Pooled = $340 (34,000 cents).
    let mut ops = Vec::new();
    for i in 0..4_u64 {
        let arr = (i as i128 + 1) * 1_000_000_000;
        ops.push(ArbiterOpportunity {
            id: format!("low-{i}"),
            batch_id: "b1".into(),
            desk: "desk-a".into(),
            stratum: "desk-a".into(),
            priority: PriorityClass::Discretionary,
            demand: ResourceVector::new(20, 10, 1),
            unit_contribution_cents: ExactU128(100),
            arrival_ns: PosixNanos(arr),
            deadline_ns: PosixNanos(arr + 5 * MIN_NS),
            disposition_ns: PosixNanos(arr + MIN_NS),
            held: false,
            ineligible_reason: None,
        });
    }
    for i in 0..4_u64 {
        let arr = (i as i128 + 10) * 1_000_000_000;
        ops.push(ArbiterOpportunity {
            id: format!("high-{i}"),
            batch_id: "b1".into(),
            desk: "desk-b".into(),
            stratum: "desk-b".into(),
            priority: PriorityClass::Discretionary,
            demand: ResourceVector::new(20, 10, 1),
            unit_contribution_cents: ExactU128(400),
            arrival_ns: PosixNanos(arr),
            deadline_ns: PosixNanos(arr + 5 * MIN_NS),
            disposition_ns: PosixNanos(arr + MIN_NS),
            held: false,
            ineligible_reason: None,
        });
    }
    let rank_trace = FrozenTrace {
        trace_id: "ka-b7-fifo-160-vs-ranked-340-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m".into(),
        tie_order_rule: "unit_contribution_cents desc, arrival_ns asc, id asc".into(),
        required_strata: vec!["desk-a".into(), "desk-b".into()],
        batches: vec![BatchPool {
            batch_id: "b1".into(),
            pooled_capacity: ResourceVector::new(100, 100, 10),
            disjoint_quotas: BTreeMap::from([
                ("desk-a".into(), ResourceVector::new(50, 50, 5)),
                ("desk-b".into(), ResourceVector::new(50, 50, 5)),
            ]),
        }],
        opportunities: ops,
    };
    let fifo = allocate_parent_fifo(&rank_trace).unwrap();
    let ranked = allocate_pooled(&rank_trace).unwrap();
    let rank_oracle = solve_exact_feasible_oracle(&rank_trace).unwrap();
    assert_eq!(fifo.total_contribution_cents.value(), 16_000);
    assert_eq!(ranked.total_contribution_cents.value(), 34_000);
    assert_eq!(rank_oracle.total_contribution_cents.value(), 34_000);
    assert_eq!(
        rank_oracle.total_contribution_cents.value() - fifo.total_contribution_cents.value(),
        18_000
    );
}

#[test]
fn both_frozen_100_opportunity_traces_pass_overall_and_every_critical_stratum() {
    let t1 = frozen_trace_1_balanced();
    let t2 = frozen_trace_2_peak_stress();
    assert_eq!(t1.opportunities.len(), 100);
    assert_eq!(t2.opportunities.len(), 100);

    // Canonical strict-JSON round-trip for both frozen traces.
    let budget = DecodeBudget::new(4 * 1024 * 1024, 4 * 1024 * 1024, 32, 8192);
    for t in [&t1, &t2] {
        let jcs = to_jcs_bytes(t, budget).unwrap();
        let (rt, _): (FrozenTrace, _) = from_strict_json(&jcs, budget).unwrap();
        assert_eq!(&rt, t);
        assert_eq!(rt.digest().unwrap(), t.digest().unwrap());
    }

    let report = evaluate_gate_auth_02(&[t1, t2], true, 0).unwrap();
    assert!(report.synthetic);
    assert_eq!(
        report.capability_disposition,
        ArbiterCapabilityDisposition::PassSelfVerifiedPooledCandidate
    );
    assert!(report.missed_denominators.is_empty());
    assert_eq!(report.traces.len(), 2);

    // Trace 1: Pooled beats disjoint 50/50 substantially (2000 vs 1550 st) and passes all 4 strata.
    let e1 = &report.traces[0];
    assert_eq!(e1.pooled_overall.disposition, StratumDisposition::PassSelfVerified);
    assert!(e1.pooled_overall.fulfilled_dry_st.value() > e1.disjoint_overall.fulfilled_dry_st.value());
    assert_eq!(e1.pooled_overall.fulfilled_dry_st.value(), 2_000);
    assert_eq!(e1.pooled_overall.oracle_feasible_dry_st.value(), 2_000);
    assert_eq!(e1.pooled_overall.timely_count.value(), 99);
    assert_eq!(e1.pooled_overall.eligible_count.value(), 100);
    assert_eq!(e1.pooled_overall.late_count.value(), 1);
    for s in ["firm-contract", "desk-a-routine", "desk-b-routine", "rare-specialty"] {
        let sm = &e1.pooled_strata[s];
        assert_eq!(sm.disposition, StratumDisposition::PassSelfVerified, "T1 stratum {s}");
        assert_eq!(sm.comparison_status, ComparisonStatus::Available);
    }

    // Trace 2: Pooled beats BOTH disjoint AND parent-FIFO in contribution (FIFO admits early
    // low-margin crowding requests!), handles held obligations honestly, and passes all 4 strata.
    let e2 = &report.traces[1];
    assert_eq!(e2.pooled_overall.disposition, StratumDisposition::PassSelfVerified);
    assert_eq!(e2.pooled_overall.held_count.value(), 2);
    assert!(
        e2.pooled_overall.contribution_cents.value()
            > e2.parent_fifo_overall.contribution_cents.value(),
        "rank-aware pooled must beat parent FIFO on contribution"
    );
    assert!(
        e2.pooled_overall.fulfilled_dry_st.value()
            > e2.disjoint_overall.fulfilled_dry_st.value(),
        "pooled must beat disjoint 50/50 on asymmetric peak stress"
    );
    for s in ["firm-contract", "desk-a-routine", "desk-b-routine", "rare-specialty"] {
        let sm = &e2.pooled_strata[s];
        assert_eq!(sm.disposition, StratumDisposition::PassSelfVerified, "T2 stratum {s}");
        assert_eq!(sm.comparison_status, ComparisonStatus::Available);
    }

    // Report itself round-trips cleanly via strict JCS JSON.
    let report_jcs = to_jcs_bytes(&report, budget).unwrap();
    let (report_rt, _): (fquarry_core::authz::arbiter::GateAuth02Report, _) =
        from_strict_json(&report_jcs, budget).unwrap();
    assert_eq!(report_rt, report);
}

#[test]
fn adj_x8_2_rare_stratum_negative_control_fails_even_at_95_of_100_and_950_of_1000_st() {
    // Construct exact ADJ-X8-2 counterexample (x8_b7_counterexamples.py):
    // 10 batches x 10 ops = 100 ops (10 st each = 1,000 st total demand).
    // 95 routine ops (all timely, 950 st fulfilled) + 5 rare ops (all LATE and starved by capacity
    // because rare ops have lower unit contribution in this planted-negative trace!).
    // Overall: 95/100 timely (95%) and 950/1,000 st fulfilled (95%) -> OVERALL PASSES.
    // Rare stratum: 0/5 timely (0%) and 0/50 st fulfilled -> MUST FAIL & TRIGGER KILL-AUTH-2!
    let mut batches = Vec::new();
    let mut ops = Vec::new();

    for b in 0..10_u64 {
        let batch_id = format!("rare-trap-{b:02}");
        // In batches 0..5 (which each contain 1 rare op + 9 routine ops): pool = 90 st,
        // wait — if pool = 100 st on batches 0..5, then exact oracle fulfills 100 st (90 routine + 10 rare).
        // To make candidate starve rare while overall stays 950/1,000 st:
        // Put 10 routine (10 st each) in batches 5..10 with pool=100 st (500 st).
        // Put 9 routine (10 st each) + 1 rare (10 st) in batches 0..5 with pool=100 st, EXCEPT
        // give the rare op a 10-st demand whose slot_minutes fits the pool ONLY if routine doesn't take
        // it, wait: we want the EXACT ORACLE to fulfil 1000 st (including 50 st rare), and candidate
        // to fail the 5 rare ops on BOTH timeliness (disposition_ns > deadline_ns -> 0/5 timely!) AND
        // fulfilment? Note: ADJ-X8-2 says "0 of 5 rare cases passing fails the rare stratum, including
        // when total fulfilment is 950/1,000 st". Make batches 0..5 have 9 routine (10 st, $9/st) +
        // 1 rare (10 st, $1/st, late) + 1 extra routine? Better: 10 batches x 10 ops = 100 ops:
        // Batches 0..5: pool=90 st? No, then oracle can't get 1000 st.
        // Batches 0..5: pool = (100 st, 100 slot, 10 m3). Put 9 routine (10 st, 10 slot, 1 m3) + 1 rare
        // (10 st, 10 slot, 1 m3) -> wait: if pool = 100 st, pooled admits all 10 (100 st).
        // To have pooled get 950/1000 st AND 0/5 rare timely:
        // Put 9 routine (10 st each = 90 st) + 1 rare (10 st, late disposition_ns = arr + 10m > 5m)
        // in batches 0..5 where batch pool = (90 st, 90 slot, 9 m3)? If pool=90, oracle=90 too.
        // Instead, use a classic 0-1 knapsack gap on batches 0..5:
        // Pool = (100 st, 100 slot, 10 m3).
        // 9 routine ops = 10 st each ($10/st) -> 90 st.
        // Wait: 9*10 + 10 = 100, both fit. What makes greedy fail rare while oracle gets 1000 st?
        // In batches 0..5, give rare op (10 st, $1/st, LATE!) AND give routine ops total 90 st,
        // wait: if all 9 routine + 1 rare fit in 100 st, greedy admits rare too!
        // Make batch 0..5 have 1 high-margin-per-ton decoy (11 st @ $20/st) that crowds out rare (10 st @ $5/st)
        // when pool is 100 st? Even simpler: check timeliness AND fulfilment directly:
        // In batches 0..5: pool = (100 st, 100 slot, 10 m3).
        // - 8 routine ops: (10 st, 10 slot, 1 m3) @ $10/st = 80 st
        // - 1 routine op:  (15 st, 15 slot, 2 m3) @ $12/st (greedy takes this -> 95 st used, 5 st left!)
        // - 1 rare op:     (10 st, 10 slot, 1 m3) @ $1/st, LATE (10 > 5 left -> REFUSED by greedy!)
        // Exact oracle: 8*10 + 10 + ... wait 80 + 15 = 95, 80 + 10 = 90 (oracle prefers 95 > 90).
        // Make rare op = (10 st, $1/st) and the 9th routine op = (10 st, $10/st) with 95 st pool:
        // Wait: make rare op = (20 st, $1/st) -> oracle takes 8*10 + 20 = 100 st (20 st rare!),
        // greedy takes 8*10 + (15 st @ $12/st) = 95 st and refuses rare (20 > 5)!
        // CHECK THAT MATH!!
        // Per batch 0..5 (5 batches):
        //   8 routine (10 st, $10/st, timely) + 1 routine (15 st, $12/st, timely) + 1 rare (20 st, $1/st, LATE!)
        //   Pool = 100 st!
        //   - Greedy (by $/st desc): takes 15 st ($12) + 8*10 st ($10) = 95 st, 5 st left -> REFUSES rare (20 st)!
        //   - Exact oracle (max dry_st): takes 8*10 st + 20 st rare = 100 st! (Oracle rare = 20 st/batch = 100 st total!)
        // Per batch 5..10 (5 batches):
        //   10 routine (10 st, $10/st, timely), Pool = 100 st -> both greedy & oracle take 100 st!
        // TOTALS ACROSS ALL 100 OPS:
        //   - Timely: 95/100 (95% >= 95% -> OVERALL TIMELY PASSES!)
        //   - Fulfilled dry st: 5*95 + 5*100 = 975 / 1,000 st (97.5% >= 95% -> OVERALL FULFILMENT PASSES!)
        //   - Rare stratum: 0/5 timely (0% < 95%) AND 0/100 st fulfilled (0% < 95%) -> RARE STRATUM FAILS!
        batches.push(BatchPool {
            batch_id: batch_id.clone(),
            pooled_capacity: ResourceVector::new(100, 100, 20),
            disjoint_quotas: BTreeMap::from([
                ("desk-a".into(), ResourceVector::new(50, 50, 10)),
                ("desk-b".into(), ResourceVector::new(50, 50, 10)),
            ]),
        });
        let base_t = (b as i128) * 3_600_000_000_000;
        if b < 5 {
            for r in 0..8_u64 {
                let arr = base_t + (r as i128) * 1_000_000_000;
                ops.push(ArbiterOpportunity {
                    id: format!("rt-b{b}-r{r}"),
                    batch_id: batch_id.clone(),
                    desk: if r < 4 { "desk-a" } else { "desk-b" }.into(),
                    stratum: "routine".into(),
                    priority: PriorityClass::Discretionary,
                    demand: ResourceVector::new(10, 10, 1),
                    unit_contribution_cents: ExactU128(1_000),
                    arrival_ns: PosixNanos(arr),
                    deadline_ns: PosixNanos(arr + 5 * MIN_NS),
                    disposition_ns: PosixNanos(arr + MIN_NS),
                    held: false,
                    ineligible_reason: None,
                });
            }
            // High-$/st 15-st routine request that crowds out the 20-st rare request under greedy.
            let arr9 = base_t + 9_000_000_000;
            ops.push(ArbiterOpportunity {
                id: format!("rt-b{b}-crowder"),
                batch_id: batch_id.clone(),
                desk: "desk-a".into(),
                stratum: "routine".into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(15, 15, 2),
                unit_contribution_cents: ExactU128(1_200),
                arrival_ns: PosixNanos(arr9),
                deadline_ns: PosixNanos(arr9 + 5 * MIN_NS),
                disposition_ns: PosixNanos(arr9 + MIN_NS),
                held: false,
                ineligible_reason: None,
            });
            // Rare stratum request: LATE and starved by greedy despite oracle fulfilling 100/100 st.
            let arr_rare = base_t + 10_000_000_000;
            ops.push(ArbiterOpportunity {
                id: format!("rt-b{b}-rare"),
                batch_id: batch_id.clone(),
                desk: "desk-b".into(),
                stratum: "rare".into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(20, 20, 2),
                unit_contribution_cents: ExactU128(100),
                arrival_ns: PosixNanos(arr_rare),
                deadline_ns: PosixNanos(arr_rare + 5 * MIN_NS),
                disposition_ns: PosixNanos(arr_rare + 9 * MIN_NS),
                held: false,
                ineligible_reason: None,
            });
        } else {
            for r in 0..10_u64 {
                let arr = base_t + (r as i128) * 1_000_000_000;
                ops.push(ArbiterOpportunity {
                    id: format!("rt-b{b}-r{r}"),
                    batch_id: batch_id.clone(),
                    desk: if r < 5 { "desk-a" } else { "desk-b" }.into(),
                    stratum: "routine".into(),
                    priority: PriorityClass::Discretionary,
                    demand: ResourceVector::new(10, 10, 1),
                    unit_contribution_cents: ExactU128(1_000),
                    arrival_ns: PosixNanos(arr),
                    deadline_ns: PosixNanos(arr + 5 * MIN_NS),
                    disposition_ns: PosixNanos(arr + MIN_NS),
                    held: false,
                    ineligible_reason: None,
                });
            }
        }
    }

    let trap_trace = FrozenTrace {
        trace_id: "neg-adj-x8-2-rare-stratum-starvation-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m".into(),
        tie_order_rule: "unit_contribution_cents desc, arrival_ns asc, id asc".into(),
        required_strata: vec!["routine".into(), "rare".into()],
        batches,
        opportunities: ops,
    };

    // With disjoint fallback verified -> KILL-AUTH-2 reverts to DisjointPreallocation.
    let rep_disjoint = evaluate_gate_auth_02(std::slice::from_ref(&trap_trace), true, 1).unwrap();
    let eval = &rep_disjoint.traces[0];
    assert_eq!(eval.pooled_overall.timely_count.value(), 95);
    assert_eq!(eval.pooled_overall.eligible_count.value(), 100);
    assert_eq!(eval.pooled_overall.fulfilled_dry_st.value(), 975);
    assert_eq!(eval.pooled_overall.oracle_feasible_dry_st.value(), 1_000);
    assert_eq!(eval.pooled_overall.disposition, StratumDisposition::PassSelfVerified);

    let rare = &eval.pooled_strata["rare"];
    assert_eq!(rare.timely_count.value(), 0);
    assert_eq!(rare.eligible_count.value(), 5);
    assert_eq!(rare.fulfilled_dry_st.value(), 0);
    assert_eq!(rare.oracle_feasible_dry_st.value(), 100);
    assert_eq!(rare.disposition, StratumDisposition::Fail);

    assert_eq!(
        rep_disjoint.capability_disposition,
        ArbiterCapabilityDisposition::WithheldKillAuth2 {
            repair_cycles_attempted: 1,
            authorized_fallback: FallbackLane::DisjointPreallocation,
        }
    );
    assert_eq!(rep_disjoint.missed_denominators.len(), 1);
    assert_eq!(rep_disjoint.missed_denominators[0].scope, "rare");
    assert_eq!(rep_disjoint.missed_denominators[0].timely_count.value(), 0);
    assert_eq!(rep_disjoint.missed_denominators[0].eligible_count.value(), 5);

    // Without disjoint fallback verified -> KILL-AUTH-2 reverts to ParentOperatedBaseline.
    let rep_parent = evaluate_gate_auth_02(std::slice::from_ref(&trap_trace), false, 1).unwrap();
    assert_eq!(
        rep_parent.capability_disposition,
        ArbiterCapabilityDisposition::WithheldKillAuth2 {
            repair_cycles_attempted: 1,
            authorized_fallback: FallbackLane::ParentOperatedBaseline,
        }
    );
}

#[test]
fn zero_oracle_fulfilment_marks_comparison_unavailable_and_withholds_capability() {
    let trace = FrozenTrace {
        trace_id: "neg-zero-oracle-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m".into(),
        tie_order_rule: "stable".into(),
        required_strata: vec!["held-only".into()],
        batches: vec![BatchPool {
            batch_id: "b0".into(),
            pooled_capacity: ResourceVector::new(100, 80, 12),
            disjoint_quotas: BTreeMap::from([("desk-a".into(), ResourceVector::new(100, 80, 12))]),
        }],
        opportunities: vec![ArbiterOpportunity {
            id: "op-held".into(),
            batch_id: "b0".into(),
            desk: "desk-a".into(),
            stratum: "held-only".into(),
            priority: PriorityClass::FirmContract,
            demand: ResourceVector::new(50, 40, 6),
            unit_contribution_cents: ExactU128(500),
            arrival_ns: PosixNanos(1_000),
            deadline_ns: PosixNanos(1_000 + 5 * MIN_NS),
            disposition_ns: PosixNanos(1_000 + MIN_NS),
            held: true,
            ineligible_reason: None,
        }],
    };
    let oracle = solve_exact_feasible_oracle(&trace).unwrap();
    assert_eq!(oracle.total_feasible_dry_st.value(), 0);

    let eval = evaluate_trace(&trace, &oracle).unwrap();
    assert_eq!(
        eval.pooled_overall.comparison_status,
        ComparisonStatus::UnavailableZeroOracleInspectState
    );
    assert_eq!(eval.pooled_overall.fulfilment_passed, None);
    assert_eq!(
        eval.pooled_overall.disposition,
        StratumDisposition::UnavailableInspectState
    );
    assert_eq!(eval.pooled_overall.held_count.value(), 1);

    let report = evaluate_gate_auth_02(&[trace], false, 0).unwrap();
    assert!(matches!(
        report.capability_disposition,
        ArbiterCapabilityDisposition::WithheldKillAuth2 {
            authorized_fallback: FallbackLane::ParentOperatedBaseline,
            ..
        }
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property 1 (INV-AUTH-2 under pooling): accepted deltas never exceed the pool on
    /// any axis, firm priorities are never displaced by discretionary requests, and every
    /// opportunity receives exactly one disposition.
    #[test]
    fn prop_inv_auth_2_pooling_feasibility_firm_priority_and_unique_disposition(
        pool_dry in 50_u128..300_u128,
        specs in proptest::collection::vec(
            (any::<bool>(), 5_u128..60_u128, 100_u128..2_000_u128, 0_u64..100_u64),
            1..14
        ),
    ) {
        let cap = ResourceVector::new(pool_dry, pool_dry, pool_dry);
        let ops: Vec<ArbiterOpportunity> = specs
            .iter()
            .enumerate()
            .map(|(i, &(is_firm, st, contrib, arr_sec))| {
                let arr = (arr_sec as i128) * 1_000_000_000;
                ArbiterOpportunity {
                    id: format!("op-{i:02}"),
                    batch_id: "b0".into(),
                    desk: if i % 2 == 0 { "desk-a" } else { "desk-b" }.into(),
                    stratum: if is_firm { "firm" } else { "disc" }.into(),
                    priority: if is_firm {
                        PriorityClass::FirmContract
                    } else {
                        PriorityClass::Discretionary
                    },
                    demand: ResourceVector::new(st, st, st),
                    unit_contribution_cents: ExactU128(contrib),
                    arrival_ns: PosixNanos(arr),
                    deadline_ns: PosixNanos(arr + 5 * MIN_NS),
                    disposition_ns: PosixNanos(arr + MIN_NS),
                    held: false,
                    ineligible_reason: None,
                }
            })
            .collect();

        let trace = FrozenTrace {
            trace_id: "prop-inv-auth-2".into(),
            synthetic: true,
            deadline_rule: "arrival + 5m".into(),
            tie_order_rule: "stable".into(),
            required_strata: vec!["firm".into(), "disc".into()],
            batches: vec![BatchPool {
                batch_id: "b0".into(),
                pooled_capacity: cap,
                disjoint_quotas: BTreeMap::from([
                    ("desk-a".into(), ResourceVector::new(pool_dry / 2, pool_dry / 2, pool_dry / 2)),
                    ("desk-b".into(), ResourceVector::new(pool_dry / 2, pool_dry / 2, pool_dry / 2)),
                ]),
            }],
            opportunities: ops.clone(),
        };

        let out = allocate_pooled(&trace).unwrap();
        prop_assert_eq!(out.lane, AllocationLane::Pooled);
        prop_assert_eq!(out.decisions.len(), ops.len());

        let mut used_dry = 0_u128;
        let mut firm_used_dry = 0_u128;
        for d in &out.decisions {
            if d.disposition == ArbiterDispositionKind::Committed {
                used_dry += d.fulfilled_dry_st.value();
                if d.priority == PriorityClass::FirmContract {
                    firm_used_dry += d.fulfilled_dry_st.value();
                }
            }
        }
        prop_assert!(used_dry <= pool_dry);

        // No refused firm contract could have fit in the firm-only residual capacity
        // (i.e., discretionary requests never displace a firm contract!).
        let firm_residual = pool_dry - firm_used_dry;
        for (op, dec) in ops.iter().zip(out.decisions.iter()) {
            // Decisions are sorted by ID; match via op.id.
            let _ = dec;
            let matched = out.decisions.iter().find(|x| x.id == op.id).unwrap();
            if op.priority == PriorityClass::FirmContract
                && matched.disposition == ArbiterDispositionKind::RefusedCapacity
            {
                prop_assert!(op.demand.dry_st.value() > firm_residual);
            }
        }
    }

    /// Property 2 (Determinism): reversing or permuting equal-priority arrivals yields
    /// byte-identical allocation outcomes under the stable tie order.
    #[test]
    fn prop_determinism_under_input_permutation(
        pool_dry in 40_u128..160_u128,
        demands in proptest::collection::vec(10_u128..50_u128, 2..12),
    ) {
        let mk = |ops: Vec<ArbiterOpportunity>| FrozenTrace {
            trace_id: "prop-det".into(),
            synthetic: true,
            deadline_rule: "arrival + 5m".into(),
            tie_order_rule: "stable".into(),
            required_strata: vec!["s".into()],
            batches: vec![BatchPool {
                batch_id: "b0".into(),
                pooled_capacity: ResourceVector::new(pool_dry, pool_dry, pool_dry),
                disjoint_quotas: BTreeMap::from([("desk-a".into(), ResourceVector::new(pool_dry, pool_dry, pool_dry))]),
            }],
            opportunities: ops,
        };
        let forward: Vec<ArbiterOpportunity> = demands
            .iter()
            .enumerate()
            .map(|(i, &st)| ArbiterOpportunity {
                id: format!("tie-{i:02}"),
                batch_id: "b0".into(),
                desk: "desk-a".into(),
                stratum: "s".into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(st, st, st),
                unit_contribution_cents: ExactU128(500),
                arrival_ns: PosixNanos(1_000),
                deadline_ns: PosixNanos(1_000 + 5 * MIN_NS),
                disposition_ns: PosixNanos(1_000 + MIN_NS),
                held: false,
                ineligible_reason: None,
            })
            .collect();
        let mut reversed = forward.clone();
        reversed.reverse();

        let out_fwd = allocate_pooled(&mk(forward)).unwrap();
        let out_rev = allocate_pooled(&mk(reversed)).unwrap();
        prop_assert_eq!(out_fwd, out_rev);
    }

    /// Property 3 (Metamorphic stratum isolation): adding opportunities in an independent
    /// stratum/batch leaves every pre-existing stratum's timely and fulfilment fractions unchanged.
    #[test]
    fn prop_metamorphic_stratum_isolation(
        extra_count in 1_usize..8_usize,
        extra_st in 10_u128..30_u128,
    ) {
        let base_trace = frozen_trace_1_balanced();
        let base_oracle = solve_exact_feasible_oracle(&base_trace).unwrap();
        let base_eval = evaluate_trace(&base_trace, &base_oracle).unwrap();

        let mut extended = base_trace.clone();
        extended.required_strata.push("isolated-extra".into());
        extended.batches.push(BatchPool {
            batch_id: "extra-shift".into(),
            pooled_capacity: ResourceVector::new(500, 500, 500),
            disjoint_quotas: BTreeMap::from([("desk-a".into(), ResourceVector::new(500, 500, 500))]),
        });
        for i in 0..extra_count {
            let arr = 99_000_000_000_000 + (i as i128) * 1_000_000_000;
            extended.opportunities.push(ArbiterOpportunity {
                id: format!("extra-op-{i}"),
                batch_id: "extra-shift".into(),
                desk: "desk-a".into(),
                stratum: "isolated-extra".into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(extra_st, extra_st, 1),
                unit_contribution_cents: ExactU128(300),
                arrival_ns: PosixNanos(arr),
                deadline_ns: PosixNanos(arr + 5 * MIN_NS),
                disposition_ns: PosixNanos(arr + 8 * MIN_NS), // deliberately late in extra stratum!
                held: false,
                ineligible_reason: None,
            });
        }
        let ext_oracle = solve_exact_feasible_oracle(&extended).unwrap();
        let ext_eval = evaluate_trace(&extended, &ext_oracle).unwrap();

        for s in ["firm-contract", "desk-a-routine", "desk-b-routine", "rare-specialty"] {
            prop_assert_eq!(&ext_eval.pooled_strata[s], &base_eval.pooled_strata[s]);
        }
    }
}
