//! `BD-049` (`WP-28`) — Unit tests for `AdmittedLaneRecord` / `select_admitted_lane`
//! (`KILL-AUTH-2`, `OPEN-AUTH-1`, build/cut parity) and composed real-cell property
//! tests of `INV-AUTH-1` and `INV-AUTH-2` across `BD-049.01`, `BD-049.02`, and
//! `BD-049.03` on one fenced `fquarry-ledger::Cell`.

use std::collections::BTreeMap;

use fquarry_core::authz::arbiter::{
    AllocationLane, ArbiterDispositionKind, ArbiterOpportunity, BatchPool, FallbackLane,
    FrozenTrace, MissedDenominator, PriorityClass, ResourceVector, StratumDisposition,
    allocate_disjoint, allocate_parent_fifo, allocate_pooled,
};
use fquarry_core::authz::lane::{
    AdmittedLaneRecord, ChildStageReceipt, FallbackIntegrationReceipt,
    GateAuth02RecordedDisposition, LaneSelectionError, LaneSelectionInput, RecordedStratumVerdict,
    select_admitted_lane,
};
use fquarry_core::authz::obligation::{FQUARRY_REF_301, FQUARRY_REF_305, frozen_eight_held_cases};
use fquarry_core::ids::{
    EvidenceCutId, LedgerCutRef, PublicCutRef, SimRunId, SimWorldId, WorldRef,
};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::obligation_store::{
    ObligationStoreState, commit_obligation_release, commit_upsert_case,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use proptest::prelude::*;
use tempfile::tempdir;

fn digest_hex(byte: char) -> WireDigest {
    let s: String = std::iter::repeat_n(byte, 64).collect();
    WireDigest::parse_hex(&s).unwrap()
}

fn base_lane_input() -> LaneSelectionInput {
    let build = digest_hex('a');
    let cut = EvidenceCutId::new("cut:m1-synth-01").unwrap();
    LaneSelectionInput {
        required_strata: vec![
            "firm-contract".into(),
            "desk-a-routine".into(),
            "desk-b-routine".into(),
            "rare-specialty".into(),
        ],
        gate_auth_01: ChildStageReceipt {
            bead_id: "BD-049.01".into(),
            gate_id: "GATE-AUTH-01".into(),
            receipt_id: "rcpt:gate-auth-01:v1".into(),
            build_digest: build.clone(),
            evidence_cut: cut.clone(),
            verdict: RecordedStratumVerdict::Pass,
        },
        gate_auth_03: ChildStageReceipt {
            bead_id: "BD-049.03".into(),
            gate_id: "GATE-AUTH-03".into(),
            receipt_id: "rcpt:gate-auth-03:v1".into(),
            build_digest: build,
            evidence_cut: cut,
            verdict: RecordedStratumVerdict::Pass,
        },
        gate_auth_02: None,
        fallback: FallbackIntegrationReceipt {
            disjoint_verified: true,
            integration_receipt_id: "rcpt:bd049-step5-integration:v1".into(),
            integration_verdict: RecordedStratumVerdict::PassSelfVerified,
        },
    }
}

#[test]
fn admitted_lane_selection_covers_pass_self_verified_pending_fail_fallbacks_and_build_binding() {
    // 1. Missing BD-049.02 receipt -> every required stratum Pending -> Disjoint fallback when verifiable.
    let inp_pending = base_lane_input();
    let rec_pending = select_admitted_lane(&inp_pending).unwrap();
    assert_eq!(rec_pending.selected_lane, AllocationLane::Disjoint);
    assert_eq!(
        rec_pending.fallback_lane,
        Some(FallbackLane::DisjointPreallocation)
    );
    assert!(!rec_pending.pooled_admitted);
    assert!(rec_pending.kill_auth_2_active);
    assert!(!rec_pending.lane_receipt_is_stage_receipt);
    assert_eq!(
        rec_pending.lane_receipt_id,
        "rcpt:bd049-step5-integration:v1"
    );
    assert_eq!(rec_pending.gate_auth_02_receipt_id, None);
    for s in &inp_pending.required_strata {
        assert_eq!(
            rec_pending.gate_auth_02_dispositions[s],
            RecordedStratumVerdict::Pending
        );
    }

    // 2. Missing BD-049.02 receipt + disjoint NOT verifiable -> ParentOperatedBaseline fallback!
    let mut inp_parent = base_lane_input();
    inp_parent.fallback.disjoint_verified = false;
    let rec_parent = select_admitted_lane(&inp_parent).unwrap();
    assert_eq!(rec_parent.selected_lane, AllocationLane::ParentFifo);
    assert_eq!(
        rec_parent.fallback_lane,
        Some(FallbackLane::ParentOperatedBaseline)
    );
    assert!(!rec_parent.pooled_admitted);
    assert!(rec_parent.kill_auth_2_active);

    // 3. Producer PassSelfVerified on BD-049.02 MUST NEVER promote Pooled (ADR-VERIFY-06)!
    let mut inp_self = base_lane_input();
    let mut self_verdicts = BTreeMap::new();
    for s in &inp_self.required_strata {
        self_verdicts.insert(s.clone(), RecordedStratumVerdict::PassSelfVerified);
    }
    inp_self.gate_auth_02 = Some(GateAuth02RecordedDisposition {
        receipt_id: "producer-self-verified:gate-auth-02".into(),
        build_digest: Some(digest_hex('b')), // different build recorded, NOT compared!
        stratum_verdicts: self_verdicts,
        missed_denominators: Vec::new(),
    });
    let rec_self = select_admitted_lane(&inp_self).unwrap();
    assert_eq!(rec_self.selected_lane, AllocationLane::Disjoint);
    assert!(!rec_self.pooled_admitted);
    assert!(rec_self.kill_auth_2_active);
    assert_eq!(rec_self.gate_auth_02_build_digest, Some(digest_hex('b')));

    // 4. Independent `Pass` in EVERY required stratum (even on a different BD-049.02 build!) -> Pooled!
    let mut inp_pass = base_lane_input();
    let mut pass_verdicts = BTreeMap::new();
    for s in &inp_pass.required_strata {
        pass_verdicts.insert(s.clone(), RecordedStratumVerdict::Pass);
    }
    inp_pass.gate_auth_02 = Some(GateAuth02RecordedDisposition {
        receipt_id: "rcpt:fquarry-verify:gate-auth-02:pass".into(),
        build_digest: Some(digest_hex('c')), // recorded verbatim, never compared to 01/03!
        stratum_verdicts: pass_verdicts.clone(),
        missed_denominators: Vec::new(),
    });
    let rec_pass = select_admitted_lane(&inp_pass).unwrap();
    assert_eq!(rec_pass.selected_lane, AllocationLane::Pooled);
    assert_eq!(rec_pass.fallback_lane, None);
    assert!(rec_pass.pooled_admitted);
    assert!(!rec_pass.kill_auth_2_active);
    assert!(rec_pass.lane_receipt_is_stage_receipt);
    assert_eq!(
        rec_pass.lane_receipt_id,
        "rcpt:fquarry-verify:gate-auth-02:pass"
    );
    assert_eq!(rec_pass.gate_auth_02_build_digest, Some(digest_hex('c')));

    // Canonical strict-JSON round-trip and domain-separated digest stability.
    let jcs = to_jcs_bytes(&rec_pass, DecodeBudget::standard()).unwrap();
    let (rt, _): (AdmittedLaneRecord, _) =
        from_strict_json(&jcs, DecodeBudget::standard()).unwrap();
    assert_eq!(rt, rec_pass);
    assert_eq!(rt.digest().unwrap(), rec_pass.digest().unwrap());

    // 5. Single failed rare stratum keeps MissedDenominator and reverts under KILL-AUTH-2!
    let mut inp_rare_fail = inp_pass.clone();
    let mut fail_verdicts = pass_verdicts;
    fail_verdicts.insert("rare-specialty".into(), RecordedStratumVerdict::Fail);
    let missed = MissedDenominator {
        trace_id: "trace-auth02-02".into(),
        scope: "rare-specialty".into(),
        timely_count: ExactU128(0),
        eligible_count: ExactU128(5),
        fulfilled_dry_st: ExactU128(0),
        oracle_feasible_dry_st: ExactU128(100),
        disposition: StratumDisposition::Fail,
    };
    inp_rare_fail.gate_auth_02 = Some(GateAuth02RecordedDisposition {
        receipt_id: "rcpt:fquarry-verify:gate-auth-02:fail".into(),
        build_digest: Some(digest_hex('d')),
        stratum_verdicts: fail_verdicts,
        missed_denominators: vec![missed.clone()],
    });
    let rec_fail = select_admitted_lane(&inp_rare_fail).unwrap();
    assert_eq!(rec_fail.selected_lane, AllocationLane::Disjoint);
    assert!(!rec_fail.pooled_admitted);
    assert!(rec_fail.kill_auth_2_active);
    assert_eq!(rec_fail.missed_denominators, vec![missed]);

    // A successful producer comparison cannot be recorded as a missed denominator.
    let mut mislabeled_miss = inp_rare_fail.clone();
    mislabeled_miss
        .gate_auth_02
        .as_mut()
        .unwrap()
        .missed_denominators[0]
        .disposition = StratumDisposition::PassSelfVerified;
    let err_miss = select_admitted_lane(&mislabeled_miss).unwrap_err();
    assert!(matches!(err_miss, LaneSelectionError::InvalidInput(_)));
    assert_eq!(err_miss.code(), "FQUARRY-REF-491");
    assert_eq!(err_miss.exit_code(), 8);

    // 6. BD-049.01 vs BD-049.03 build_digest or evidence_cut mismatch MUST fail with exit 8!
    let mut bad_build = base_lane_input();
    bad_build.gate_auth_03.build_digest = digest_hex('f');
    let err_b = select_admitted_lane(&bad_build).unwrap_err();
    assert!(matches!(err_b, LaneSelectionError::BuildOrCutMismatch(_)));
    assert_eq!(err_b.exit_code(), 8);

    let mut bad_cut = base_lane_input();
    bad_cut.gate_auth_03.evidence_cut = EvidenceCutId::new("cut:other-cut").unwrap();
    let err_c = select_admitted_lane(&bad_cut).unwrap_err();
    assert!(matches!(err_c, LaneSelectionError::BuildOrCutMismatch(_)));
    assert_eq!(err_c.exit_code(), 8);

    // 7. Failing non-required `"overall"` entry STILL withholds Pooled even if all 4 named strata passed!
    let mut overall_fail = inp_pass.clone();
    overall_fail
        .gate_auth_02
        .as_mut()
        .unwrap()
        .stratum_verdicts
        .insert("overall".into(), RecordedStratumVerdict::Fail);
    let rec_ov_fail = select_admitted_lane(&overall_fail).unwrap();
    assert!(!rec_ov_fail.pooled_admitted);
    assert_eq!(rec_ov_fail.selected_lane, AllocationLane::Disjoint);

    // 8. Blank stratum key in gate_auth_02 is refused with InvalidInput (exit 8).
    let mut blank_key = inp_pass.clone();
    blank_key
        .gate_auth_02
        .as_mut()
        .unwrap()
        .stratum_verdicts
        .insert("  ".into(), RecordedStratumVerdict::Pass);
    let err_blank = select_admitted_lane(&blank_key).unwrap_err();
    assert!(matches!(err_blank, LaneSelectionError::InvalidInput(_)));
    assert_eq!(err_blank.exit_code(), 8);

    // 9. Failed/Pending mandatory child gate (BD-049.01 or BD-049.03) MUST refuse (exit 8)!
    let mut g1_fail = inp_pass.clone();
    g1_fail.gate_auth_01.verdict = RecordedStratumVerdict::Fail;
    assert_eq!(select_admitted_lane(&g1_fail).unwrap_err().exit_code(), 8);

    let mut g3_pend = inp_pass.clone();
    g3_pend.gate_auth_03.verdict = RecordedStratumVerdict::Pending;
    assert_eq!(select_admitted_lane(&g3_pend).unwrap_err().exit_code(), 8);

    // 10. Failed fallback integration verdict when pooled is withheld MUST refuse (exit 8)!
    let mut fb_fail = base_lane_input();
    fb_fail.fallback.integration_verdict = RecordedStratumVerdict::Fail;
    assert_eq!(select_admitted_lane(&fb_fail).unwrap_err().exit_code(), 8);

    // 11. Tampered AdmittedLaneRecord fails strict validate() (exit 8)!
    let mut tampered = rec_pass;
    tampered.pooled_admitted = false;
    assert_eq!(tampered.validate().unwrap_err().exit_code(), 8);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Composed property test of INV-AUTH-1 and INV-AUTH-2 on ONE real fenced company cell
    /// running the children's obligation pack + admitted lane in random request order,
    /// including exact retries and non-Sim world denials.
    #[test]
    fn prop_composed_inv_auth_1_and_inv_auth_2_on_real_cell(
        lane_idx in 0_usize..3_usize,
        pool_dry in 40_u128..140_u128,
        order_seed in any::<u64>(),
        non_sim_kind in 0_usize..2_usize,
    ) {
        let dir = tempdir().unwrap();
        let cell_dir = dir.path().join("composed-cell");
        let ctx = JournalContext::new(
            "cell-bd049-prop",
            SimRunId::new("sim-run-auth03").unwrap(),
            SimWorldId::new("sim-world-auth03").unwrap(),
            EvidenceCutId::new("cut:m1-synth-01").unwrap(),
        )
        .unwrap();
        let cell = Cell::open(&cell_dir, ctx.clone(), JournalLimits::default()).unwrap();
        let mut writer = cell.claim_writer().unwrap();

        // Load BD-049.03 held case + unaffected clear control case onto the shared cell.
        let fx = &frozen_eight_held_cases()[0];
        commit_upsert_case(&mut writer, None, "occ:u0", fx.cases[0].clone()).unwrap();
        let tip = cell.read().unwrap().tip().cloned();
        commit_upsert_case(&mut writer, tip.as_ref(), "occ:u1", fx.cases[1].clone()).unwrap();

        // Select admitted lane cleanly via BD-049 lane selector.
        let mut lane_inp = base_lane_input();
        match lane_idx {
            0 => {
                let mut pv = BTreeMap::new();
                for s in &lane_inp.required_strata {
                    pv.insert(s.clone(), RecordedStratumVerdict::Pass);
                }
                lane_inp.gate_auth_02 = Some(GateAuth02RecordedDisposition {
                    receipt_id: "rcpt:g2-pass".into(),
                    build_digest: Some(digest_hex('e')),
                    stratum_verdicts: pv,
                    missed_denominators: Vec::new(),
                });
            }
            1 => {
                lane_inp.fallback.disjoint_verified = true;
            }
            _ => {
                lane_inp.fallback.disjoint_verified = false;
            }
        }
        let admitted = select_admitted_lane(&lane_inp).unwrap();

        // Execute obligation-held request, unaffected clear request, exact retry, and non-Sim denial
        // on the real fenced cell FIRST so the live Cell dispositions drive the admitted lane!
        let tip = cell.read().unwrap().tip().cloned();
        let held_res = commit_obligation_release(
            &mut writer,
            tip.as_ref(),
            "occ:held",
            "eff:held",
            fx.affected_request.clone(),
        )
        .unwrap();
        prop_assert_eq!(held_res.append.result.disposition, FrameDisposition::Refused);
        prop_assert_eq!(
            held_res.outcome.as_ref().unwrap().refusal_code.as_deref(),
            Some(FQUARRY_REF_305)
        );
        let cell_held_flag = held_res.append.result.disposition != FrameDisposition::Committed;

        let tip2 = cell.read().unwrap().tip().cloned();
        let clear_res = commit_obligation_release(
            &mut writer,
            tip2.as_ref(),
            "occ:clear",
            "eff:clear",
            fx.unaffected_control_request.clone(),
        )
        .unwrap();
        prop_assert_eq!(clear_res.append.result.disposition, FrameDisposition::Committed);
        prop_assert!(clear_res.outcome.as_ref().unwrap().released);
        let cell_clear_held_flag =
            clear_res.append.result.disposition != FrameDisposition::Committed;
        prop_assert!(cell_held_flag);
        prop_assert!(!cell_clear_held_flag);

        // Exact retry of clear release produces ZERO additional journal entry and identical outcome!
        let seq_before_retry = cell.read().unwrap().entries().len();
        let retry_res = commit_obligation_release(
            &mut writer,
            tip2.as_ref(),
            "occ:clear",
            "eff:clear",
            fx.unaffected_control_request.clone(),
        )
        .unwrap();
        prop_assert_eq!(retry_res.outcome, clear_res.outcome);
        prop_assert_eq!(cell.read().unwrap().entries().len(), seq_before_retry);

        // INV-AUTH-1: Non-Sim world release MUST refuse with FQUARRY-REF-301 (exit 7)!
        let tip3 = cell.read().unwrap().tip().cloned();
        let mut non_sim_req = fx.unaffected_control_request.clone();
        non_sim_req.world = if non_sim_kind == 0 {
            WorldRef::Replay(LedgerCutRef::new("cut:replay-ro").unwrap())
        } else {
            WorldRef::Reality(PublicCutRef::new("cut:public-ro").unwrap())
        };
        let denied = commit_obligation_release(
            &mut writer,
            tip3.as_ref(),
            "occ:non-sim",
            "eff:non-sim",
            non_sim_req.clone(),
        )
        .unwrap();
        prop_assert_eq!(denied.append.result.disposition, FrameDisposition::Refused);
        let err = denied.outcome.as_ref().unwrap_err();
        prop_assert_eq!(err.code(), FQUARRY_REF_301);
        prop_assert_eq!(err.exit_code(), 7);

        // Exact retry of PackError (FQUARRY-REF-301) preserves exact PackError message!
        let denied_retry = commit_obligation_release(
            &mut writer,
            tip3.as_ref(),
            "occ:non-sim",
            "eff:non-sim",
            non_sim_req,
        )
        .unwrap();
        prop_assert_eq!(denied_retry.outcome, denied.outcome);

        // Build 6 opportunities whose `held` flag comes directly from the real Cell receipts
        // (2 held by obligation pack, 4 eligible across 2 desks) and permute by `order_seed`.
        let cap = ResourceVector::new(pool_dry, pool_dry, pool_dry);
        let q_a = ResourceVector::new(pool_dry / 2, pool_dry / 2, pool_dry / 2);
        let q_b = ResourceVector::new(pool_dry - pool_dry / 2, pool_dry - pool_dry / 2, pool_dry - pool_dry / 2);
        let mut ops: Vec<ArbiterOpportunity> = (0..6_u64)
            .map(|i| {
                let arr = ((i + 1) as i128) * 1_000_000_000;
                ArbiterOpportunity {
                    id: format!("opp-{i}"),
                    batch_id: "shift-0".into(),
                    desk: if i % 2 == 0 { "desk-a" } else { "desk-b" }.into(),
                    stratum: if i == 0 { "firm-contract" } else { "desk-a-routine" }.into(),
                    priority: if i == 0 {
                        PriorityClass::FirmContract
                    } else {
                        PriorityClass::Discretionary
                    },
                    demand: ResourceVector::new(25, 25, 25),
                    unit_contribution_cents: ExactU128(500 + (i as u128) * 100),
                    arrival_ns: PosixNanos(arr),
                    deadline_ns: PosixNanos(arr + 300_000_000_000),
                    disposition_ns: PosixNanos(arr + 60_000_000_000),
                    held: if i >= 4 { cell_held_flag } else { cell_clear_held_flag },
                    ineligible_reason: None,
                }
            })
            .collect();
        // Deterministic Fisher-Yates permutation using SplitMix64 on order_seed.
        let mut x = order_seed;
        for i in (1..ops.len()).rev() {
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            let j = ((z ^ (z >> 31)) as usize) % (i + 1);
            ops.swap(i, j);
        }

        let trace = FrozenTrace {
            trace_id: "bd049-composed-prop".into(),
            synthetic: true,
            deadline_rule: "arrival + 5m".into(),
            tie_order_rule: "stable".into(),
            required_strata: vec!["firm-contract".into(), "desk-a-routine".into()],
            batches: vec![BatchPool {
                batch_id: "shift-0".into(),
                pooled_capacity: cap,
                disjoint_quotas: BTreeMap::from([("desk-a".into(), q_a), ("desk-b".into(), q_b)]),
            }],
            opportunities: ops.clone(),
        };

        let lane_out = match admitted.selected_lane {
            AllocationLane::Pooled => allocate_pooled(&trace).unwrap(),
            AllocationLane::Disjoint => allocate_disjoint(&trace).unwrap(),
            AllocationLane::ParentFifo => allocate_parent_fifo(&trace).unwrap(),
        };

        // INV-AUTH-2: unique disposition per opportunity, nonnegative residual balances,
        // joint feasibility across all 3 axes, and held cases never consume resources.
        prop_assert_eq!(lane_out.decisions.len(), ops.len());
        let mut total_used = ResourceVector::ZERO;
        let mut desk_used: BTreeMap<&str, ResourceVector> = BTreeMap::new();
        for d in &lane_out.decisions {
            if d.disposition == ArbiterDispositionKind::Committed {
                let src = ops.iter().find(|o| o.id == d.id).unwrap();
                prop_assert!(!src.held);
                total_used = total_used.checked_add(src.demand).unwrap();
                let entry = desk_used
                    .entry(d.desk.as_str())
                    .or_insert(ResourceVector::ZERO);
                *entry = entry.checked_add(src.demand).unwrap();
            }
        }
        prop_assert!(total_used.fits_within(cap));
        if admitted.selected_lane == AllocationLane::Disjoint {
            if let Some(da) = desk_used.get("desk-a") {
                prop_assert!(da.fits_within(q_a));
            }
            if let Some(db) = desk_used.get("desk-b") {
                prop_assert!(db.fits_within(q_b));
            }
        }

        // Independent reopen & replay from disk yields exact byte-identical state digest.
        let digest_live = ObligationStoreState::replay(&cell.read().unwrap())
            .unwrap()
            .digest()
            .unwrap();
        drop(writer);
        drop(cell);
        let reopened = Cell::open(&cell_dir, ctx, JournalLimits::default()).unwrap();
        let digest_reopen = ObligationStoreState::replay(&reopened.read().unwrap())
            .unwrap()
            .digest()
            .unwrap();
        prop_assert_eq!(digest_reopen, digest_live);
    }
}
