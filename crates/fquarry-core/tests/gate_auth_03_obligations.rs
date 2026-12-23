//! `BD-049.03` (`GATE-AUTH-03`, `KA-AGG-29`) — Unit tests, 8/8 frozen held cases,
//! 6/6 adversarial cases with 6/6 paired unaffected controls, `30 CFR §56.14105`
//! repair-hold controls, 08:02/08:17/08:20 duty-clock & interval propagation,
//! exam-before-work ordering with witnessed ties, `FQUARRY-REF-301/305/309/454` &
//! `G-OBL-2` negative controls, 4/4 `KA-AGG-29` (a)–(d) controls, `KILL-AUTH-3`
//! freeze/reopen, verb projections, and all 5 property test suites (`INV-OBL-1..4`,
//! `G-OBL-1`).

use std::collections::BTreeSet;

use fquarry_core::authz::obligation::{
    ActivityKind, AssessmentHistoryEntry, ClosureCashFlow, ContractorQualificationRef,
    CorporateTransactionKind, DutyClockCase, DutyClockKnowledge, EffectiveInterval,
    EnforcementState, ExaminationRecord, FQUARRY_REF_301, FQUARRY_REF_305, FQUARRY_REF_309,
    FQUARRY_REF_454, InstrumentRevisionRef, JurisdictionAssessment, JurisdictionPack,
    KillAuth3State, LifecyclePhase, LimitSetId, LimitType, MINUTE_NS,
    MSHA_IMMEDIATE_DUTY_OFFSET_NS, MonitoringLocationId, MonitoringStatistic, ObligationCaseRef,
    ObligationLifecycleState, OutfallId, OutsideLimit, PackError, PackFamily, PackReopenProof,
    ParameterId, PrincipalRoleRef, RepairActionRequest, SiteId, TrainingRegime, WaterCheckOutcome,
    WaterLimitKey, WaterMeasurement, WaterScopeKind, WitnessedExamOrder, WorkerEligibilityRef,
    WorkplaceId, adversarial_six_cases, check_water_measurement, check_worker_eligibility,
    duty_clock_0802_fixture, enforce_legal_constraint_unpriced, evaluate_duty_clock,
    evaluate_examination, evaluate_obligation_pack, evaluate_post_transaction_survival,
    evaluate_repair_hold, frozen_eight_held_cases, ka_agg_29_four_controls,
    project_evidence_request, project_obligation_explain, project_obligation_list,
    repair_hold_fixture, resolve_jurisdiction,
};
use fquarry_core::contract::authority::HoldState;
use fquarry_core::ids::{
    ClaimId, EntityId, EvidenceCutId, LedgerCutRef, OccurrenceId, WitnessRef, WorldRef,
};
use fquarry_core::time::AvailabilityBound;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use proptest::prelude::*;

#[test]
fn eight_frozen_held_cases_and_six_adversarial_cases_with_paired_controls() {
    let kill = KillAuth3State::new(1);

    let held8 = frozen_eight_held_cases();
    assert_eq!(held8.len(), 8);
    for fx in &held8 {
        let aff = evaluate_obligation_pack(&fx.cases, &fx.affected_request, &kill).unwrap();
        assert!(
            !aff.released,
            "held case `{}` MUST hold affected scope",
            fx.id
        );
        assert_eq!(aff.refusal_code.as_deref(), Some(fx.expected_refusal_code));
        assert_eq!(aff.exit_code, fx.expected_exit_code);
        assert!(!aff.held_cases.is_empty());

        let ctrl =
            evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &kill).unwrap();
        assert!(
            ctrl.released,
            "paired unaffected control for `{}` MUST release cleanly",
            fx.id
        );
        assert_eq!(ctrl.exit_code, 0);
        assert!(ctrl.held_cases.is_empty());
    }

    let adv6 = adversarial_six_cases();
    assert_eq!(adv6.len(), 6);
    for fx in &adv6 {
        let aff = evaluate_obligation_pack(&fx.cases, &fx.affected_request, &kill).unwrap();
        assert!(
            !aff.released,
            "adversarial case `{}` MUST hold affected scope",
            fx.id
        );
        assert_eq!(aff.refusal_code.as_deref(), Some(FQUARRY_REF_305));
        assert_eq!(aff.exit_code, 7);

        let ctrl =
            evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &kill).unwrap();
        assert!(
            ctrl.released,
            "adversarial paired unaffected control `{}` MUST release cleanly",
            fx.id
        );
        assert_eq!(ctrl.exit_code, 0);
    }
}

#[test]
fn ka_agg_29_four_jurisdiction_and_worker_controls_with_paired_unaffected() {
    let kill = KillAuth3State::new(1);
    let ka4 = ka_agg_29_four_controls();
    assert_eq!(ka4.len(), 4);

    for fx in &ka4 {
        let aff = evaluate_obligation_pack(&fx.cases, &fx.affected_request, &kill).unwrap();
        assert!(!aff.released, "KA-AGG-29 `{}` MUST hold", fx.id);
        assert_eq!(aff.refusal_code.as_deref(), Some(FQUARRY_REF_305));
        assert_eq!(aff.exit_code, 7);

        let ctrl =
            evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &kill).unwrap();
        assert!(
            ctrl.released,
            "KA-AGG-29 paired control `{}` MUST release",
            fx.id
        );
        assert_eq!(ctrl.exit_code, 0);
    }

    // Verify KA-AGG-29(a) explicitly yields separate SurfaceMsha and OshaOrStatePlan packs
    // on the documented aggregate-stockpile boundary.
    let readymix_ok = JurisdictionAssessment {
        activity: ActivityKind::ReadyMixBatchPlant,
        workplace: WorkplaceId::new("wp:readymix-batch").unwrap(),
        operator: EntityId::new("op:north-quarry-llc").unwrap(),
        equipment: None,
        phase: LifecyclePhase::Operation,
        effective_date: PosixNanos(1_000),
        packs: vec![JurisdictionPack::OshaOrStatePlan],
        boundary_evidence: vec![ClaimId::new("claim:stockpile-boundary-map").unwrap()],
        disputed: false,
        reviewer_disposition: Some(PrincipalRoleRef::new("role:safety-lead").unwrap()),
    };
    let site = SiteId::new("site:colocated-yard").unwrap();
    let res = resolve_jurisdiction(&readymix_ok, &site, None);
    assert_eq!(res.hold_state, HoldState::Clear);
    assert!(res.packs.contains(&JurisdictionPack::OshaOrStatePlan));
    assert!(!res.packs.contains(&JurisdictionPack::SurfaceMsha));
}

#[test]
fn repair_hold_protected_zero_production_test_and_distinct_return_to_service() {
    let mut hold = repair_hold_fixture();

    // 1. Protected zero-production motion test inside window -> ALLOWED.
    evaluate_repair_hold(
        &hold,
        RepairActionRequest::MotionRequiredTest {
            at: PosixNanos(12_000_000_000),
            zero_production: true,
        },
    )
    .unwrap();

    // 2. Non-zero production during motion test -> REFUSED (FQUARRY-REF-305, exit 7).
    let err = evaluate_repair_hold(
        &hold,
        RepairActionRequest::MotionRequiredTest {
            at: PosixNanos(12_000_000_000),
            zero_production: false,
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), FQUARRY_REF_305);
    assert_eq!(err.exit_code(), 7);

    // 3. Expired test window -> REFUSED.
    let err = evaluate_repair_hold(
        &hold,
        RepairActionRequest::MotionRequiredTest {
            at: PosixNanos(16_000_000_000),
            zero_production: true,
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), FQUARRY_REF_305);

    // 4. Missing protection evidence -> REFUSED.
    let mut no_prot = hold.clone();
    no_prot.protection_evidence.clear();
    assert_eq!(
        evaluate_repair_hold(
            &no_prot,
            RepairActionRequest::MotionRequiredTest {
                at: PosixNanos(12_000_000_000),
                zero_production: true,
            },
        )
        .unwrap_err()
        .code(),
        FQUARRY_REF_305
    );

    // 5. Work completed + test passed WITHOUT separate return-to-service evidence -> STILL HELD!
    assert_eq!(
        evaluate_repair_hold(
            &hold,
            RepairActionRequest::ProductionRelease {
                at: PosixNanos(16_000_000_000),
            },
        )
        .unwrap_err()
        .code(),
        FQUARRY_REF_305
    );

    // 6. Stale return-to-service hold epoch -> REFUSED.
    hold.return_to_service_evidence = vec![ClaimId::new("claim:rts-signoff-01").unwrap()];
    hold.rts_recorded_at = Some(PosixNanos(15_500_000_000));
    hold.rts_hold_epoch_current = false;
    assert_eq!(
        evaluate_repair_hold(
            &hold,
            RepairActionRequest::ProductionRelease {
                at: PosixNanos(16_000_000_000),
            },
        )
        .unwrap_err()
        .code(),
        FQUARRY_REF_305
    );

    // 7. Premature release before RTS timestamp -> REFUSED.
    hold.rts_hold_epoch_current = true;
    assert_eq!(
        evaluate_repair_hold(
            &hold,
            RepairActionRequest::ProductionRelease {
                at: PosixNanos(15_000_000_000),
            },
        )
        .unwrap_err()
        .code(),
        FQUARRY_REF_305
    );

    // 8. Current separate return-to-service evidence at/after RTS timestamp -> RELEASED.
    evaluate_repair_hold(
        &hold,
        RepairActionRequest::ProductionRelease {
            at: PosixNanos(16_000_000_000),
        },
    )
    .unwrap();
}

#[test]
fn duty_clock_0802_0817_0820_interval_propagation_and_exam_before_work() {
    // 1. Exact 08:02 knowledge -> 08:17 outside limit; connector arrival 08:20 leaves 08:17 intact!
    let dc = duty_clock_0802_fixture();
    let eval = evaluate_duty_clock(&dc).unwrap();
    let expected_0817 = PosixNanos((8 * 60 + 17) * MINUTE_NS);
    assert_eq!(eval.outside_limit, Some(OutsideLimit::Exact(expected_0817)));
    assert!(eval.outside_limit_passed);
    assert_eq!(eval.response_timely, None);
    assert!(
        eval.evidence_gaps
            .iter()
            .any(|g| g == "missing_response_evidence")
    );
    assert_eq!(
        eval.immediate_duty_routed_to.as_str(),
        "role:mine-superintendent"
    );
    assert!(eval.operator_owns_live_response);

    // 2. Knowledge interval [08:00, 08:04] -> outside-limit interval [08:15, 08:19]!
    let dc_iv = DutyClockCase {
        knowledge: Some(DutyClockKnowledge::Interval {
            earliest: PosixNanos((8 * 60) * MINUTE_NS),
            latest: PosixNanos((8 * 60 + 4) * MINUTE_NS),
        }),
        observed_response_ns: Some(PosixNanos((8 * 60 + 16) * MINUTE_NS)),
        response_evidence: vec![ClaimId::new("claim:call-log-0816").unwrap()],
        ..dc
    };
    let iv_eval = evaluate_duty_clock(&dc_iv).unwrap();
    assert_eq!(
        iv_eval.outside_limit,
        Some(OutsideLimit::Interval {
            earliest: PosixNanos((8 * 60 + 15) * MINUTE_NS),
            latest: PosixNanos((8 * 60 + 19) * MINUTE_NS),
        })
    );
    assert_eq!(iv_eval.response_timely, None);
    assert!(
        iv_eval
            .evidence_gaps
            .iter()
            .any(|g| g == "response_within_ambiguous_outside_limit_interval")
    );

    // 3. Examination ordering: proved precedence clears; tied needs witnessed order; missing holds.
    let clear_exam = ExaminationRecord {
        workplace: WorkplaceId::new("wp:bench-east").unwrap(),
        shift_id: "shift-2026-12-04-day".into(),
        designated_examiner: Some(PrincipalRoleRef::new("role:competent-person").unwrap()),
        completion_ns: Some(PosixNanos(6 * 60 * MINUTE_NS)),
        first_work_start_ns: PosixNanos((6 * 60 + 15) * MINUTE_NS),
        witnessed_order: WitnessedExamOrder::ExamBeforeWork,
    };
    assert_eq!(evaluate_examination(&clear_exam).unwrap(), HoldState::Clear);

    let tie_witnessed = ExaminationRecord {
        completion_ns: Some(PosixNanos(6 * 60 * MINUTE_NS)),
        first_work_start_ns: PosixNanos(6 * 60 * MINUTE_NS),
        witnessed_order: WitnessedExamOrder::TieWitnessedExamFirst,
        ..clear_exam.clone()
    };
    assert_eq!(
        evaluate_examination(&tie_witnessed).unwrap(),
        HoldState::Clear
    );

    let tie_unwitnessed = ExaminationRecord {
        witnessed_order: WitnessedExamOrder::UnorderedMissingWitness,
        ..tie_witnessed
    };
    assert_eq!(
        evaluate_examination(&tie_unwitnessed).unwrap_err().code(),
        FQUARRY_REF_305
    );

    let missing_exam = ExaminationRecord {
        completion_ns: None,
        ..clear_exam
    };
    assert_eq!(
        evaluate_examination(&missing_exam).unwrap_err().code(),
        FQUARRY_REF_305
    );
}

#[test]
fn lifecycle_water_keys_negative_controls_kill_auth_3_and_verb_projections() {
    // 1. All lifecycle transitions (Pending -> Due -> SubmittedEvidence -> Attested -> Closed -> Superseded,
    //    plus Hold / Contested, and terminal Superseded).
    use ObligationLifecycleState as S;
    assert!(S::Pending.can_transition_to(S::Due));
    assert!(S::Due.can_transition_to(S::SubmittedEvidence));
    assert!(S::SubmittedEvidence.can_transition_to(S::Attested));
    assert!(S::Attested.can_transition_to(S::Closed));
    assert!(S::Closed.can_transition_to(S::Superseded));
    assert!(S::Due.can_transition_to(S::Hold));
    assert!(S::Hold.can_transition_to(S::Contested));
    assert!(!S::Superseded.can_transition_to(S::Due));
    assert!(!S::Pending.can_transition_to(S::Closed));

    // 2. Distinct WaterLimitKey rows at identical outfall, parameter, and dates stay separate!
    let period = EffectiveInterval::new(PosixNanos(1_000), PosixNanos(2_000)).unwrap();
    let k_enf = WaterLimitKey {
        instrument: InstrumentRevisionRef::new("inst:npdes-1").unwrap(),
        outfall: OutfallId::new("outfall:001").unwrap(),
        monitoring_location: MonitoringLocationId::new("loc:1").unwrap(),
        limit_set: LimitSetId::new("set:1").unwrap(),
        limit_type: LimitType::EnforceableLimit,
        parameter: ParameterId::new("param:tss").unwrap(),
        statistic: MonitoringStatistic::DailyMaximum,
        period,
        water_scope: WaterScopeKind::ProcessEffluent,
    };
    let mut k_bench = k_enf.clone();
    k_bench.limit_type = LimitType::Benchmark;
    let mut k_samp = k_enf.clone();
    k_samp.limit_type = LimitType::SamplingObligation;
    let mut k_rep = k_enf.clone();
    k_rep.limit_type = LimitType::ReportingCondition;
    let key_set: BTreeSet<WaterLimitKey> = [k_enf.clone(), k_bench, k_samp, k_rep].into();
    assert_eq!(key_set.len(), 4);

    // Compatible basis, blank DMR, and zero-weight enforcement discretion (G-OBL-2).
    let bad_unit = WaterMeasurement {
        key: k_enf.clone(),
        method_id: "EPA-160.2".into(),
        unit_id: "ug/L".into(), // incompatible unit!
        value_scaled: Some(ExactI128(10)),
        limit_scaled: ExactI128(45),
        qualifier: None,
        censored_below_detection: false,
        enforcement: EnforcementState::NoActiveHold,
    };
    assert!(matches!(
        check_water_measurement(&k_enf, "EPA-160.2", "mg/L", &bad_unit),
        WaterCheckOutcome::IncompatibleBasisHold(_)
    ));

    let blank_dmr = WaterMeasurement {
        unit_id: "mg/L".into(),
        value_scaled: None,
        ..bad_unit.clone()
    };
    assert_eq!(
        check_water_measurement(&k_enf, "EPA-160.2", "mg/L", &blank_dmr),
        WaterCheckOutcome::UnknownBlankDmrHoldWetMove
    );

    let discretion = WaterMeasurement {
        unit_id: "mg/L".into(),
        value_scaled: Some(ExactI128(90)),
        enforcement: EnforcementState::Discretion,
        ..bad_unit
    };
    assert_eq!(
        check_water_measurement(&k_enf, "EPA-160.2", "mg/L", &discretion),
        WaterCheckOutcome::DiscretionZeroWeightHold
    );

    // 3. All 4 §23.6 refusal codes & exact exit codes: 301(7), 305(7), 309(4), 454(3).
    let kill = KillAuth3State::new(1);
    let fx = &frozen_eight_held_cases()[0];
    let mut non_sim = fx.affected_request.clone();
    non_sim.world = WorldRef::Replay(LedgerCutRef::new("cut:replay-1").unwrap());
    let e301 = evaluate_obligation_pack(&fx.cases, &non_sim, &kill).unwrap_err();
    assert_eq!(e301.code(), FQUARRY_REF_301);
    assert_eq!(e301.exit_code(), 7);

    let mut no_cut = fx.affected_request.clone();
    no_cut.source_cut_available = false;
    let e309 = evaluate_obligation_pack(&fx.cases, &no_cut, &kill).unwrap_err();
    assert_eq!(e309.code(), FQUARRY_REF_309);
    assert_eq!(e309.exit_code(), 4);

    let mut priced_legal = fx.affected_request.clone();
    priced_legal.attempted_pricing_offset_usd_cents = ExactU128(500_000);
    let e454 = evaluate_obligation_pack(&fx.cases, &priced_legal, &kill).unwrap_err();
    assert_eq!(e454.code(), FQUARRY_REF_454);
    assert_eq!(e454.exit_code(), 3);
    assert_eq!(
        enforce_legal_constraint_unpriced(true, 1)
            .unwrap_err()
            .code(),
        FQUARRY_REF_454
    );

    // 4. KILL-AUTH-3 freeze and reopen discipline.
    let mut kill_mut = KillAuth3State::new(1);
    kill_mut.record_false_release(
        PackFamily::ExtractionAndSiting,
        ObligationCaseRef::new("obl:held-01-active-hold").unwrap(),
        vec!["out:dispatch-01".into()],
    );
    assert!(kill_mut.is_family_frozen(PackFamily::ExtractionAndSiting));
    // Unaffected control in the frozen family is now HELD until reopened!
    let frozen_eval =
        evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &kill_mut).unwrap();
    assert!(!frozen_eval.released);
    assert_eq!(frozen_eval.refusal_code.as_deref(), Some(FQUARRY_REF_305));

    // Incomplete reopen proof refused.
    let bad_reopen = PackReopenProof {
        newly_proved_applicability: true,
        qualified_current_source_cut: None,
        full_positive_negative_replay_passed: true,
        new_pack_revision: 2,
    };
    assert_eq!(
        kill_mut
            .attempt_reopen(PackFamily::ExtractionAndSiting, &bad_reopen)
            .unwrap_err()
            .code(),
        FQUARRY_REF_305
    );
    // Complete proof under new pack revision reopens cleanly!
    let good_reopen = PackReopenProof {
        newly_proved_applicability: true,
        qualified_current_source_cut: Some(EvidenceCutId::new("cut:reopen-r2").unwrap()),
        full_positive_negative_replay_passed: true,
        new_pack_revision: 2,
    };
    kill_mut
        .attempt_reopen(PackFamily::ExtractionAndSiting, &good_reopen)
        .unwrap();
    assert!(!kill_mut.is_family_frozen(PackFamily::ExtractionAndSiting));
    assert_eq!(kill_mut.pack_revision, 2);

    // 5. Verb projections (`obligation list`, `obligation explain`, `evidence request`) + JCS round-trip.
    let listed = project_obligation_list(&fx.cases, PosixNanos(12_000_000_000));
    assert_eq!(listed.len(), 2);
    let explained = project_obligation_explain(&fx.cases[0]);
    assert_eq!(explained.case_id, fx.cases[0].case_id);
    let draft = project_evidence_request(&fx.cases[0]);
    assert!(draft.draft && draft.synthetic);
    let jcs = to_jcs_bytes(&draft, DecodeBudget::standard()).unwrap();
    let (rt, _): (fquarry_core::authz::obligation::EvidenceRequestDraft, _) =
        from_strict_json(&jcs, DecodeBudget::standard()).unwrap();
    assert_eq!(rt, draft);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    /// INV-OBL-1: random operator or permittee change never transfers coverage by inference.
    #[test]
    fn prop_inv_obl_1_operator_or_permittee_change_never_transfers_coverage(
        suffix in "[a-z0-9]{1,8}",
        change_operator in any::<bool>(),
    ) {
        let kill = KillAuth3State::new(1);
        let fx = &frozen_eight_held_cases()[0];
        let mut req = fx.unaffected_control_request.clone();
        let changed = EntityId::new(&format!("op:other-{suffix}")).unwrap();
        if change_operator {
            req.operator = changed;
        } else {
            req.permittee = changed;
        }
        let out = evaluate_obligation_pack(&fx.cases, &req, &kill).unwrap();
        prop_assert!(!out.released);
        prop_assert_eq!(out.refusal_code.as_deref(), Some(FQUARRY_REF_305));
    }

    /// INV-OBL-2: random late known-at correction holds pending cuts >= correction time while
    /// earlier known-at views remain byte-identical!
    #[test]
    fn prop_inv_obl_2_known_at_correction_updates_pending_and_preserves_prior_view(
        correction_sec in 13_i128..30_i128,
        rev_num in 2_u32..50_u32,
    ) {
        let kill = KillAuth3State::new(1);
        let base_fx = &frozen_eight_held_cases()[0];
        let mut case_before = base_fx.cases[1].clone(); // unaffected east-quarry case
        let prior_req = base_fx.unaffected_control_request.clone(); // known_at = 12s
        let before_prior_out = evaluate_obligation_pack(std::slice::from_ref(&case_before), &prior_req, &kill).unwrap();
        prop_assert!(before_prior_out.released);

        let corr_ns = PosixNanos(correction_sec * 1_000_000_000);
        case_before.history.push(AssessmentHistoryEntry {
            first_available: AvailabilityBound::Witnessed {
                at: corr_ns,
                witness: WitnessRef::new(&format!("wit:corr-{rev_num}")).unwrap(),
            },
            recorded_at: PosixNanos(corr_ns.0 + 1_000),
            timezone: "UTC".into(),
            triggering_occurrence: OccurrenceId::new(&format!("occ:corr-{rev_num}")).unwrap(),
            superseding_revision: Some(InstrumentRevisionRef::new(&format!("inst:permit-r{rev_num}")).unwrap()),
            reason: "late_known_at_amendment".into(),
            reviewer_evidence: vec![ClaimId::new("claim:corr").unwrap()],
        });

        let after_prior_out = evaluate_obligation_pack(std::slice::from_ref(&case_before), &prior_req, &kill).unwrap();
        prop_assert_eq!(after_prior_out, before_prior_out);

        let mut pending_req = prior_req;
        pending_req.known_at = corr_ns;
        let pending_out = evaluate_obligation_pack(std::slice::from_ref(&case_before), &pending_req, &kill).unwrap();
        prop_assert!(!pending_out.released);
        prop_assert_eq!(pending_out.refusal_code.as_deref(), Some(FQUARRY_REF_305));
    }

    /// INV-OBL-3: across random sale/lease-exit sequences, unsettled reclamation/water cases
    /// survive, and duplicate closure cash flows are refused so each flow enters value once.
    #[test]
    fn prop_inv_obl_3_closure_survival_and_once_only_cash_flow_valuation(
        is_sale in any::<bool>(),
        settled in any::<bool>(),
        amounts in proptest::collection::vec(100_u128..1_000_000_u128, 1..8),
    ) {
        let mut c = adversarial_six_cases()[5].cases[0].clone();
        if settled {
            c.settled_by_instrument = Some(InstrumentRevisionRef::new("inst:settlement-final").unwrap());
            c.assessment.lifecycle = ObligationLifecycleState::Closed;
        }
        let flows: Vec<ClosureCashFlow> = amounts
            .iter()
            .enumerate()
            .map(|(i, &amt)| ClosureCashFlow {
                flow_id: format!("cf-{i}"),
                due_at: PosixNanos((i as i128 + 1) * 1_000_000),
                amount_usd_cents: ExactU128(amt),
            })
            .collect();
        let tx = if is_sale {
            CorporateTransactionKind::AssetSale
        } else {
            CorporateTransactionKind::LeaseExit
        };
        let rep = evaluate_post_transaction_survival(tx, std::slice::from_ref(&c), &flows).unwrap();
        let expected_sum: u128 = amounts.iter().sum();
        prop_assert_eq!(rep.total_residual_closure_usd_cents.value(), expected_sum);
        if settled {
            prop_assert!(rep.surviving_cases.is_empty());
            prop_assert_eq!(rep.settled_cases.len(), 1);
        } else {
            prop_assert_eq!(rep.surviving_cases.len(), 1);
            prop_assert!(rep.settled_cases.is_empty());
        }

        // Duplicate cash flow MUST be refused (once-only valuation).
        let mut dup_flows = flows;
        dup_flows.push(dup_flows[0].clone());
        prop_assert!(matches!(
            evaluate_post_transaction_survival(tx, std::slice::from_ref(&c), &dup_flows),
            Err(PackError::InvalidPack(_))
        ));
    }

    /// INV-OBL-4: MSHA pack never erases concurrent Road/Rail/Marine/OSHA duties, and
    /// mechanical asset availability never bypasses missing/expired worker eligibility.
    #[test]
    fn prop_inv_obl_4_packs_compose_and_worker_eligibility_stays_separate(
        asset_available in any::<bool>(),
        extra_idx in 0_usize..3_usize,
        expired in any::<bool>(),
    ) {
        let concurrent = [
            (ActivityKind::HaulRoadTransport, JurisdictionPack::RoadTransport),
            (ActivityKind::RailLoadout, JurisdictionPack::RailInterface),
            (ActivityKind::MarineBargeLoadout, JurisdictionPack::MarineInterface),
        ][extra_idx];
        let site = SiteId::new("site:multi-interface").unwrap();

        // MSHA alone without the concurrent transport/interface pack MUST hold.
        let msha_only = JurisdictionAssessment {
            activity: concurrent.0,
            workplace: WorkplaceId::new("wp:loadout").unwrap(),
            operator: EntityId::new("op:north").unwrap(),
            equipment: None,
            phase: LifecyclePhase::Operation,
            effective_date: PosixNanos(1_000),
            packs: vec![JurisdictionPack::SurfaceMsha],
            boundary_evidence: vec![ClaimId::new("claim:b").unwrap()],
            disputed: false,
            reviewer_disposition: None,
        };
        prop_assert_eq!(resolve_jurisdiction(&msha_only, &site, None).hold_state, HoldState::Held);

        // Composed MSHA + concurrent pack clears cleanly.
        let mut composed = msha_only;
        composed.packs.push(concurrent.1);
        let res = resolve_jurisdiction(&composed, &site, None);
        prop_assert_eq!(res.hold_state, HoldState::Clear);
        prop_assert!(res.packs.contains(&JurisdictionPack::SurfaceMsha));
        prop_assert!(res.packs.contains(&concurrent.1));

        // Mechanical asset availability NEVER clears missing or expired Parts 46/48 eligibility.
        let elig = WorkerEligibilityRef {
            program: TrainingRegime::MshaPart46,
            contractor_record: Some(ContractorQualificationRef::new("c:1").unwrap()),
            valid_through: PosixNanos(if expired { 500 } else { 5_000 }),
        };
        let chk = check_worker_eligibility(
            Some(&elig),
            TrainingRegime::MshaPart46,
            true,
            PosixNanos(1_000),
            asset_available,
        );
        prop_assert_eq!(chk.is_ok(), !expired);
        prop_assert!(check_worker_eligibility(
            None,
            TrainingRegime::MshaPart46,
            true,
            PosixNanos(1_000),
            asset_available,
        ).is_err());
    }

    /// G-OBL-1: across every frozen held, adversarial, and KA-AGG-29 fixture, the affected
    /// scope holds while its paired unaffected control always releases cleanly.
    #[test]
    fn prop_g_obl_1_every_held_fixture_releases_its_paired_unaffected_control(
        idx in 0_usize..18_usize,
    ) {
        let kill = KillAuth3State::new(1);
        let mut all = frozen_eight_held_cases();
        all.extend(adversarial_six_cases());
        all.extend(ka_agg_29_four_controls());
        let fx = &all[idx];
        let aff = evaluate_obligation_pack(&fx.cases, &fx.affected_request, &kill).unwrap();
        let ctrl = evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &kill).unwrap();
        prop_assert!(!aff.released);
        prop_assert!(ctrl.released);
    }
}

#[test]
fn duty_clock_constant_matches_fifteen_minutes() {
    assert_eq!(MSHA_IMMEDIATE_DUTY_OFFSET_NS, 15 * MINUTE_NS);
}

#[test]
fn fresh_eyes_fail_closed_controls_unregistered_scope_footprint_supersession_and_pending_lifecycle()
{
    let kill = KillAuth3State::new(1);
    let fx = &frozen_eight_held_cases()[0];

    // 1. Unregistered site/scope MUST fail closed (FQUARRY-REF-305), never release!
    let mut unreg = fx.unaffected_control_request.clone();
    unreg.site = SiteId::new("site:completely-unregistered").unwrap();
    let out_unreg = evaluate_obligation_pack(&fx.cases, &unreg, &kill).unwrap();
    assert!(!out_unreg.released);
    assert_eq!(out_unreg.refusal_code.as_deref(), Some(FQUARRY_REF_305));
    assert!(
        out_unreg
            .held_reasons
            .iter()
            .any(|r| r == "unregistered_obligation_scope")
    );

    // 2. Omitting footprint against a signed permit polygon MUST hold!
    let mut no_fp = fx.unaffected_control_request.clone();
    no_fp.footprint = None;
    let out_fp = evaluate_obligation_pack(&fx.cases, &no_fp, &kill).unwrap();
    assert!(!out_fp.released);
    assert!(
        out_fp
            .held_reasons
            .iter()
            .any(|r| r == "outside_or_missing_permitted_boundary_footprint")
    );

    // 3. Stale evidence_cut mismatch MUST hold!
    let mut stale_cut = fx.unaffected_control_request.clone();
    stale_cut.evidence_cut = EvidenceCutId::new("cut:old-stale-cut").unwrap();
    let out_cut = evaluate_obligation_pack(&fx.cases, &stale_cut, &kill).unwrap();
    assert!(!out_cut.released);
    assert!(
        out_cut
            .held_reasons
            .iter()
            .any(|r| r == "stale_evidence_cut_mismatch")
    );

    // 4. Superseding amendment is NEVER shadowed by a subsequent non-superseding history note!
    let mut sup_case = fx.cases[1].clone();
    sup_case.history.push(AssessmentHistoryEntry {
        first_available: AvailabilityBound::Witnessed {
            at: PosixNanos(5_000_000_000),
            witness: WitnessRef::new("wit:sup-1").unwrap(),
        },
        recorded_at: PosixNanos(5_500_000_000),
        timezone: "UTC".into(),
        triggering_occurrence: OccurrenceId::new("occ:sup-1").unwrap(),
        superseding_revision: Some(InstrumentRevisionRef::new("inst:permit-r9").unwrap()),
        reason: "amendment".into(),
        reviewer_evidence: vec![ClaimId::new("claim:a1").unwrap()],
    });
    sup_case.history.push(AssessmentHistoryEntry {
        first_available: AvailabilityBound::Witnessed {
            at: PosixNanos(6_000_000_000),
            witness: WitnessRef::new("wit:note-2").unwrap(),
        },
        recorded_at: PosixNanos(6_500_000_000),
        timezone: "UTC".into(),
        triggering_occurrence: OccurrenceId::new("occ:note-2").unwrap(),
        superseding_revision: None, // later routine note must NOT shadow supersession!
        reason: "routine_audit_note".into(),
        reviewer_evidence: vec![ClaimId::new("claim:a2").unwrap()],
    });
    let out_sup = evaluate_obligation_pack(
        std::slice::from_ref(&sup_case),
        &fx.unaffected_control_request,
        &kill,
    )
    .unwrap();
    assert!(!out_sup.released);
    assert!(
        out_sup
            .held_reasons
            .iter()
            .any(|r| r == "instrument_superseded_by_known_at_amendment")
    );

    // 5. Pending (unattested) lifecycle MUST hold, and KILL-AUTH-3 frozen pack preserves quantities!
    let mut pend_case = fx.cases[1].clone();
    pend_case.assessment.lifecycle = ObligationLifecycleState::Pending;
    let out_pend = evaluate_obligation_pack(
        std::slice::from_ref(&pend_case),
        &fx.unaffected_control_request,
        &kill,
    )
    .unwrap();
    assert!(!out_pend.released);

    let mut frozen = KillAuth3State::new(1);
    frozen.record_false_release(
        PackFamily::ExtractionAndSiting,
        ObligationCaseRef::new("obl:false-rel").unwrap(),
        vec!["out:1".into()],
    );
    let out_frz =
        evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &frozen).unwrap();
    assert!(!out_frz.released);
    assert_eq!(out_frz.affected_quantities.water_m3.value(), 1_250);
    assert_eq!(out_frz.affected_quantities.acres_hundredths.value(), 4_500);
    assert_eq!(out_frz.affected_quantities.usd_cents.value(), 25_000_000);

    // 6. Reopening a family that is NOT frozen fails cleanly without bumping revision.
    let mut not_frozen = KillAuth3State::new(1);
    let reopen_res = not_frozen.attempt_reopen(
        PackFamily::WaterAndPonds,
        &PackReopenProof {
            newly_proved_applicability: true,
            qualified_current_source_cut: Some(EvidenceCutId::new("cut:2").unwrap()),
            full_positive_negative_replay_passed: true,
            new_pack_revision: 2,
        },
    );
    assert!(matches!(reopen_res, Err(PackError::InvalidPack(_))));
    assert_eq!(not_frozen.pack_revision, 1);

    // 7. Omitting water_measurement on an EnforceableLimit case MUST fail closed!
    let adv3 = &adversarial_six_cases()[2];
    let mut missing_meas = adv3.unaffected_control_request.clone();
    missing_meas.water_measurement = None;
    let out_no_meas = evaluate_obligation_pack(&adv3.cases, &missing_meas, &kill).unwrap();
    assert!(!out_no_meas.released);
    assert!(
        out_no_meas
            .held_reasons
            .iter()
            .any(|r| r == "missing_water_monitoring_measurement")
    );

    // 8. Phase mismatch (Construction receipt vs Operation request without prior_jurisdiction) MUST hold!
    let mut constr_case = fx.cases[1].clone();
    constr_case.jurisdiction.phase = LifecyclePhase::Construction;
    let out_phase = evaluate_obligation_pack(
        std::slice::from_ref(&constr_case),
        &fx.unaffected_control_request,
        &kill,
    )
    .unwrap();
    assert!(!out_phase.released);
    assert!(
        out_phase
            .held_reasons
            .iter()
            .any(|r| r == "jurisdiction_phase_mismatch_requires_review")
    );

    // 9. Verb projections (`obligation list`, `obligation explain`) stay consistent with held reasons.
    let bond_short_fx = &frozen_eight_held_cases()[3];
    let list_rows = project_obligation_list(&bond_short_fx.cases, PosixNanos(12_000_000_000));
    let bond_row = list_rows
        .iter()
        .find(|r| r.case_id == bond_short_fx.cases[0].case_id)
        .unwrap();
    assert!(
        bond_row.held_scope,
        "bond shortfall case must show held_scope=true in obligation list"
    );
    let explained_pend = project_obligation_explain(&pend_case);
    assert!(
        explained_pend
            .evidence_gaps
            .iter()
            .any(|g| g == "lifecycle_Pending")
    );

    // 10. Blank water method/unit and ActiveHold on measurement fail closed!
    let adv3_meas = adv3
        .unaffected_control_request
        .water_measurement
        .as_ref()
        .unwrap();
    let mut blank_meas = adv3_meas.0.clone();
    blank_meas.method_id = "  ".into();
    assert!(matches!(
        check_water_measurement(&blank_meas.key, "  ", &adv3_meas.2, &blank_meas),
        WaterCheckOutcome::IncompatibleBasisHold(_)
    ));
    let mut active_hold_meas = adv3_meas.0.clone();
    active_hold_meas.enforcement = EnforcementState::ActiveHold;
    assert_eq!(
        check_water_measurement(
            &active_hold_meas.key,
            &adv3_meas.1,
            &adv3_meas.2,
            &active_hold_meas
        ),
        WaterCheckOutcome::ExceededLimitHold
    );

    // 11. collect_case_gaps surfaces disputed/UnknownUnqualified/activity-mismatch identically in list & explain.
    let mut disputed_case = fx.cases[1].clone();
    disputed_case.jurisdiction.disputed = true;
    let disp_list = project_obligation_list(
        std::slice::from_ref(&disputed_case),
        PosixNanos(12_000_000_000),
    );
    assert!(disp_list[0].held_scope);
    assert!(
        project_obligation_explain(&disputed_case)
            .evidence_gaps
            .iter()
            .any(|g| g == "disputed_jurisdiction_boundary")
    );

    let mut bad_act_case = fx.cases[1].clone();
    bad_act_case.jurisdiction.activity = ActivityKind::MarineBargeLoadout;
    assert!(
        project_obligation_explain(&bad_act_case)
            .evidence_gaps
            .iter()
            .any(|g| g == "jurisdiction_activity_mismatch")
    );

    // 12. ObligationCase::validate rejects mismatched case_id vs assessment.case.
    let mut mismatched_id = fx.cases[1].clone();
    mismatched_id.case_id = ObligationCaseRef::new("obl:different-id").unwrap();
    assert!(matches!(
        mismatched_id.validate(),
        Err(PackError::InvalidPack(_))
    ));
}
