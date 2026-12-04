//! Standalone CLI driver for `BD-049.02` (`GATE-AUTH-02` capability) used by
//! `tests/e2e/bd-049.02.sh` to execute all 9 preregistered steps and emit the
//! required §40.3 + BD-049.02 detail fields cleanly.
//!
//! Producer self-check only (`PassSelfVerified`); never mints independent `Pass`.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::process::ExitCode;

use fquarry_core::authz::arbiter::{
    ArbiterCapabilityDisposition, ArbiterOpportunity, BatchPool, FallbackLane, FrozenTrace,
    PriorityClass, ResourceVector, StratumDisposition, allocate_disjoint, allocate_parent_fifo,
    allocate_pooled, b7_fixed_vs_pooled_known_answer_trace, evaluate_gate_auth_02, evaluate_trace,
    frozen_trace_1_balanced, frozen_trace_2_peak_stress, solve_exact_feasible_oracle,
};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::steplog::blake3_digest;
use serde_json::{Value, json};

const MIN_NS: i128 = 60_000_000_000;

fn rare_trap_trace() -> FrozenTrace {
    let mut batches = Vec::new();
    let mut ops = Vec::new();
    for b in 0..10_u64 {
        let batch_id = format!("rare-trap-{b:02}");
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
    FrozenTrace {
        trace_id: "neg-adj-x8-2-rare-stratum-starvation-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m".into(),
        tie_order_rule: "unit_contribution_cents desc, arrival_ns asc, id asc".into(),
        required_strata: vec!["routine".into(), "rare".into()],
        batches,
        opportunities: ops,
    }
}

struct StepDetail<'a> {
    trace_id: &'a str,
    stratum: &'a str,
    denominator: u128,
    oracle_dry_st: u128,
    fulfilled_dry_st: u128,
    timely_count: u128,
    p95_minutes: &'a str,
    inputs_digest: &'a str,
    receipt_id: &'a str,
}

fn detail(d: StepDetail<'_>) -> Value {
    json!({
        "trace_id": d.trace_id,
        "stratum": d.stratum,
        "denominator": d.denominator.to_string(),
        "oracle_dry_st": d.oracle_dry_st.to_string(),
        "fulfilled_dry_st": d.fulfilled_dry_st.to_string(),
        "timely_count": d.timely_count.to_string(),
        "p95_minutes": d.p95_minutes,
        "inputs_digest": d.inputs_digest,
        "receipt_id": d.receipt_id,
    })
}

fn main() -> ExitCode {
    let step = env::args().nth(1).unwrap_or_default();
    if step == "digest" {
        let Some(path) = env::args().nth(2) else {
            eprintln!("usage: bd049_02_arbiter_cli digest <file>");
            return ExitCode::from(2);
        };
        let bytes = fs::read(&path).expect("read file for blake3 digest");
        println!("{}", blake3_digest(&bytes).as_str());
        return ExitCode::SUCCESS;
    }

    let t1 = frozen_trace_1_balanced();
    let t2 = frozen_trace_2_peak_stress();
    let d1 = t1.digest().unwrap();
    let d2 = t2.digest().unwrap();
    let o1 = solve_exact_feasible_oracle(&t1).expect("oracle t1");
    let o2 = solve_exact_feasible_oracle(&t2).expect("oracle t2");
    let e1 = evaluate_trace(&t1, &o1).expect("eval t1");
    let e2 = evaluate_trace(&t2, &o2).expect("eval t2");

    let combined_inputs = blake3_digest(format!("{}:{}", d1.as_str(), d2.as_str()).as_bytes());

    let (payload, step_detail) = match step.as_str() {
        "load-traces" => (
            json!({
                "synthetic": true,
                "trace_1_digest": d1.as_str(),
                "trace_2_digest": d2.as_str(),
                "oracle_1_digest": o1.digest().unwrap().as_str(),
                "oracle_2_digest": o2.digest().unwrap().as_str(),
            }),
            detail(StepDetail {
                trace_id: "trace-auth02-01+02",
                stratum: "all-predeclared",
                denominator: 200,
                oracle_dry_st: o1.total_feasible_dry_st.value() + o2.total_feasible_dry_st.value(),
                fulfilled_dry_st: 0,
                timely_count: 0,
                p95_minutes: "0/1",
                inputs_digest: combined_inputs.as_str(),
                receipt_id: "producer-self-verified:load-traces",
            }),
        ),
        "trace-1-pooled" => {
            assert_eq!(
                e1.pooled_overall.disposition,
                StratumDisposition::PassSelfVerified
            );
            (
                serde_json::to_value(&e1.pooled_overall).unwrap(),
                detail(StepDetail {
                    trace_id: &t1.trace_id,
                    stratum: "overall",
                    denominator: e1.pooled_overall.eligible_count.value(),
                    oracle_dry_st: e1.pooled_overall.oracle_feasible_dry_st.value(),
                    fulfilled_dry_st: e1.pooled_overall.fulfilled_dry_st.value(),
                    timely_count: e1.pooled_overall.timely_count.value(),
                    p95_minutes: &e1.pooled_overall.p95_minutes.to_string(),
                    inputs_digest: d1.as_str(),
                    receipt_id: "producer-self-verified:trace-1-pooled",
                }),
            )
        }
        "trace-2-pooled" => {
            assert_eq!(
                e2.pooled_overall.disposition,
                StratumDisposition::PassSelfVerified
            );
            (
                serde_json::to_value(&e2.pooled_overall).unwrap(),
                detail(StepDetail {
                    trace_id: &t2.trace_id,
                    stratum: "overall",
                    denominator: e2.pooled_overall.eligible_count.value(),
                    oracle_dry_st: e2.pooled_overall.oracle_feasible_dry_st.value(),
                    fulfilled_dry_st: e2.pooled_overall.fulfilled_dry_st.value(),
                    timely_count: e2.pooled_overall.timely_count.value(),
                    p95_minutes: &e2.pooled_overall.p95_minutes.to_string(),
                    inputs_digest: d2.as_str(),
                    receipt_id: "producer-self-verified:trace-2-pooled",
                }),
            )
        }
        "disjoint-baselines" => {
            let disj1 = allocate_disjoint(&t1).expect("disjoint t1");
            let disj2 = allocate_disjoint(&t2).expect("disjoint t2");
            let fulf = disj1.total_fulfilled_dry_st.value() + disj2.total_fulfilled_dry_st.value();
            let orac = o1.total_feasible_dry_st.value() + o2.total_feasible_dry_st.value();
            (
                json!({
                    "trace_1_dry_st": disj1.total_fulfilled_dry_st.value().to_string(),
                    "trace_2_dry_st": disj2.total_fulfilled_dry_st.value().to_string(),
                }),
                detail(StepDetail {
                    trace_id: "trace-auth02-01+02",
                    stratum: "disjoint-baseline",
                    denominator: e1.disjoint_overall.eligible_count.value()
                        + e2.disjoint_overall.eligible_count.value(),
                    oracle_dry_st: orac,
                    fulfilled_dry_st: fulf,
                    timely_count: e1.disjoint_overall.timely_count.value()
                        + e2.disjoint_overall.timely_count.value(),
                    p95_minutes: &e2.disjoint_overall.p95_minutes.to_string(),
                    inputs_digest: combined_inputs.as_str(),
                    receipt_id: "producer-self-verified:disjoint-baselines",
                }),
            )
        }
        "parent-baselines" => {
            let par1 = allocate_parent_fifo(&t1).expect("parent t1");
            let par2 = allocate_parent_fifo(&t2).expect("parent t2");
            let fulf = par1.total_fulfilled_dry_st.value() + par2.total_fulfilled_dry_st.value();
            let orac = o1.total_feasible_dry_st.value() + o2.total_feasible_dry_st.value();
            (
                json!({
                    "trace_1_contrib_cents": par1.total_contribution_cents.value().to_string(),
                    "trace_2_contrib_cents": par2.total_contribution_cents.value().to_string(),
                }),
                detail(StepDetail {
                    trace_id: "trace-auth02-01+02",
                    stratum: "parent-fifo-baseline",
                    denominator: e1.parent_fifo_overall.eligible_count.value()
                        + e2.parent_fifo_overall.eligible_count.value(),
                    oracle_dry_st: orac,
                    fulfilled_dry_st: fulf,
                    timely_count: e1.parent_fifo_overall.timely_count.value()
                        + e2.parent_fifo_overall.timely_count.value(),
                    p95_minutes: &e2.parent_fifo_overall.p95_minutes.to_string(),
                    inputs_digest: combined_inputs.as_str(),
                    receipt_id: "producer-self-verified:parent-baselines",
                }),
            )
        }
        "per-stratum-fractions" => {
            let rep = evaluate_gate_auth_02(&[t1.clone(), t2.clone()], true, 0).unwrap();
            assert_eq!(
                rep.capability_disposition,
                ArbiterCapabilityDisposition::PassSelfVerifiedPooledCandidate
            );
            let rare1 = &e1.pooled_strata["rare-specialty"];
            (
                serde_json::to_value(&rep.traces).unwrap(),
                detail(StepDetail {
                    trace_id: &t1.trace_id,
                    stratum: "rare-specialty",
                    denominator: rare1.eligible_count.value(),
                    oracle_dry_st: rare1.oracle_feasible_dry_st.value(),
                    fulfilled_dry_st: rare1.fulfilled_dry_st.value(),
                    timely_count: rare1.timely_count.value(),
                    p95_minutes: &rare1.p95_minutes.to_string(),
                    inputs_digest: combined_inputs.as_str(),
                    receipt_id: "producer-self-verified:per-stratum-fractions",
                }),
            )
        }
        "rare-stratum-control" => {
            let trap = rare_trap_trace();
            let trap_d = trap.digest().unwrap();
            let rep = evaluate_gate_auth_02(&[trap], true, 1).unwrap();
            assert_eq!(
                rep.capability_disposition,
                ArbiterCapabilityDisposition::WithheldKillAuth2 {
                    repair_cycles_attempted: 1,
                    authorized_fallback: FallbackLane::DisjointPreallocation,
                }
            );
            let rare = &rep.traces[0].pooled_strata["rare"];
            (
                serde_json::to_value(&rep).unwrap(),
                detail(StepDetail {
                    trace_id: "neg-adj-x8-2-rare-stratum-starvation-v1",
                    stratum: "rare",
                    denominator: rare.eligible_count.value(),
                    oracle_dry_st: rare.oracle_feasible_dry_st.value(),
                    fulfilled_dry_st: rare.fulfilled_dry_st.value(),
                    timely_count: rare.timely_count.value(),
                    p95_minutes: &rare.p95_minutes.to_string(),
                    inputs_digest: trap_d.as_str(),
                    receipt_id: "producer-self-verified:kill-auth-2-rare-control",
                }),
            )
        }
        "known-answer-320-vs-400" => {
            let ka = b7_fixed_vs_pooled_known_answer_trace();
            let ka_d = ka.digest().unwrap();
            let disj = allocate_disjoint(&ka).unwrap();
            let pool = allocate_pooled(&ka).unwrap();
            let orac = solve_exact_feasible_oracle(&ka).unwrap();
            assert_eq!(disj.total_fulfilled_dry_st.value(), 320);
            assert_eq!(pool.total_fulfilled_dry_st.value(), 400);
            assert_eq!(orac.total_feasible_dry_st.value(), 400);
            (
                json!({
                    "disjoint_dry_st": "320",
                    "pooled_dry_st": "400",
                    "oracle_dry_st": "400",
                }),
                detail(StepDetail {
                    trace_id: &ka.trace_id,
                    stratum: "overall",
                    denominator: 40,
                    oracle_dry_st: 400,
                    fulfilled_dry_st: 400,
                    timely_count: 40,
                    p95_minutes: "1/1",
                    inputs_digest: ka_d.as_str(),
                    receipt_id: "producer-self-verified:ka-320-vs-400",
                }),
            )
        }
        "record-disposition" => {
            let rep = evaluate_gate_auth_02(&[t1, t2], true, 0).unwrap();
            assert_eq!(
                rep.capability_disposition,
                ArbiterCapabilityDisposition::PassSelfVerifiedPooledCandidate
            );
            (
                serde_json::to_value(&rep).unwrap(),
                detail(StepDetail {
                    trace_id: "trace-auth02-01+02",
                    stratum: "capability-disposition",
                    denominator: e1.pooled_overall.eligible_count.value()
                        + e2.pooled_overall.eligible_count.value(),
                    oracle_dry_st: o1.total_feasible_dry_st.value()
                        + o2.total_feasible_dry_st.value(),
                    fulfilled_dry_st: e1.pooled_overall.fulfilled_dry_st.value()
                        + e2.pooled_overall.fulfilled_dry_st.value(),
                    timely_count: e1.pooled_overall.timely_count.value()
                        + e2.pooled_overall.timely_count.value(),
                    p95_minutes: &e2.pooled_overall.p95_minutes.to_string(),
                    inputs_digest: combined_inputs.as_str(),
                    receipt_id: "producer-self-verified:gate-auth-02-disposition",
                }),
            )
        }
        other => {
            eprintln!("unknown BD-049.02 step: `{other}`");
            return ExitCode::from(2);
        }
    };

    let out = json!({
        "step": step,
        "step_detail": step_detail,
        "payload": payload,
    });
    println!("{}", serde_json::to_string(&out).unwrap());
    ExitCode::SUCCESS
}
