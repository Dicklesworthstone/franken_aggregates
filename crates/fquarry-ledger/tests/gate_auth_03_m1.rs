//! `BD-049.03` (`GATE-AUTH-03`, `KA-AGG-29`) — Real fenced `fquarry-ledger::Cell`
//! integration tests: durable `ObligationCase` persistence with assessment history,
//! normal §33 release reducer commit/hold separation across all 8/8 held + 6/6
//! adversarial + 4/4 `KA-AGG-29` paired controls, exact idempotent retry, `INV-OBL-2`
//! byte-identical historical known-at replay after late correction, exact independent
//! replay of held scope + `m^3` / `acres` / `USD` across reopen, and durable
//! `KILL-AUTH-3` pack freeze + reopen.

use std::path::Path;

use fquarry_core::authz::obligation::{
    AssessmentHistoryEntry, FQUARRY_REF_305, FQUARRY_REF_454, InstrumentRevisionRef,
    ObligationCaseRef, ObligationLifecycleState, PackFamily, PackReopenProof,
    adversarial_six_cases, frozen_eight_held_cases, ka_agg_29_four_controls,
};
use fquarry_core::ids::{ClaimId, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId, WitnessRef};
use fquarry_core::time::AvailabilityBound;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::obligation_store::{
    ObligationStoreState, commit_append_history, commit_kill_auth_3_freeze,
    commit_kill_auth_3_reopen, commit_obligation_release, commit_upsert_case,
};
use fquarry_wire::exact::PosixNanos;
use tempfile::tempdir;

fn open_test_cell(dir: &Path, name: &str) -> Cell {
    let ctx = JournalContext::new(
        name,
        SimRunId::new("sim-run-auth03").unwrap(),
        SimWorldId::new("sim-world-auth03").unwrap(),
        EvidenceCutId::new("cut:m1-synth-01").unwrap(),
    )
    .unwrap();
    Cell::open(dir, ctx, JournalLimits::default()).unwrap()
}

#[test]
fn real_cell_runs_all_18_paired_controls_with_exact_independent_replay_and_retry() {
    let dir = tempdir().unwrap();
    let cell_dir = dir.path().join("cell-auth03-all");
    let cell = open_test_cell(&cell_dir, "cell-auth03-all");
    let mut writer = cell.claim_writer().unwrap();

    let mut all_fixtures = frozen_eight_held_cases();
    all_fixtures.extend(adversarial_six_cases());
    all_fixtures.extend(ka_agg_29_four_controls());
    assert_eq!(all_fixtures.len(), 18);

    let mut expected_held_m3 = 0_u128;
    let mut expected_held_acres = 0_u128;
    let mut expected_held_usd = 0_u128;
    let mut expected_rel_m3 = 0_u128;

    for (idx, fx) in all_fixtures.iter().enumerate() {
        let sub_dir = dir.path().join(format!("cell-fx-{idx:02}"));
        let sub_cell = open_test_cell(&sub_dir, &format!("cell-fx-{idx:02}"));
        let mut sub_writer = sub_cell.claim_writer().unwrap();

        for (ci, case) in fx.cases.iter().enumerate() {
            let tip = sub_cell.read().unwrap().tip().cloned();
            let app = commit_upsert_case(
                &mut sub_writer,
                tip.as_ref(),
                &format!("occ:upsert-{idx}-{ci}"),
                case.clone(),
            )
            .unwrap();
            assert_eq!(app.result.disposition, FrameDisposition::Committed);
        }

        // Affected scope MUST refuse durably (`FrameDisposition::Refused`, FQUARRY-REF-305).
        let tip = sub_cell.read().unwrap().tip().cloned();
        let aff = commit_obligation_release(
            &mut sub_writer,
            tip.as_ref(),
            &format!("occ:aff-{idx}"),
            &format!("eff:aff-{idx}"),
            fx.affected_request.clone(),
        )
        .unwrap();
        assert_eq!(aff.append.result.disposition, FrameDisposition::Refused);
        let aff_out = aff.outcome.as_ref().unwrap();
        assert!(!aff_out.released, "fixture {} must hold", fx.id);
        assert_eq!(aff_out.refusal_code.as_deref(), Some(FQUARRY_REF_305));

        // Exact retry of the same held occurrence returns identical outcome without new effect!
        let aff_retry = commit_obligation_release(
            &mut sub_writer,
            tip.as_ref(),
            &format!("occ:aff-{idx}"),
            &format!("eff:aff-{idx}"),
            fx.affected_request.clone(),
        )
        .unwrap();
        assert_eq!(aff_retry.outcome, aff.outcome);

        // Paired unaffected control MUST commit durably (`FrameDisposition::Committed`).
        let tip2 = sub_cell.read().unwrap().tip().cloned();
        let ctrl = commit_obligation_release(
            &mut sub_writer,
            tip2.as_ref(),
            &format!("occ:ctrl-{idx}"),
            &format!("eff:ctrl-{idx}"),
            fx.unaffected_control_request.clone(),
        )
        .unwrap();
        assert_eq!(
            ctrl.append.result.disposition,
            FrameDisposition::Committed,
            "paired control {} must commit",
            fx.id
        );
        let ctrl_out = ctrl.outcome.as_ref().unwrap();
        assert!(ctrl_out.released);

        expected_held_m3 += aff_out.affected_quantities.water_m3.value();
        expected_held_acres += aff_out.affected_quantities.acres_hundredths.value();
        expected_held_usd += aff_out.affected_quantities.usd_cents.value();
        expected_rel_m3 += ctrl_out.affected_quantities.water_m3.value();

        // Reopen from disk independently and verify byte-identical replayed state & quantities!
        drop(sub_writer);
        drop(sub_cell);
        let reopened = open_test_cell(&sub_dir, &format!("cell-fx-{idx:02}"));
        let journal = reopened.read().unwrap();
        let replayed = ObligationStoreState::replay(&journal).unwrap();
        assert_eq!(replayed.held_quantities, aff_out.affected_quantities);
        assert_eq!(replayed.released_quantities, ctrl_out.affected_quantities);
        assert_eq!(replayed.release_receipts.len(), 2);
        assert_eq!(
            replayed.release_receipts[0].disposition,
            FrameDisposition::Refused
        );
        assert_eq!(
            replayed.release_receipts[1].disposition,
            FrameDisposition::Committed
        );
    }

    assert!(expected_held_m3 > 0);
    assert!(expected_held_acres > 0);
    assert!(expected_held_usd > 0);
    assert!(expected_rel_m3 > 0);

    // Profitable infeasible alternative through the real cell refuses with FQUARRY-REF-454 (exit 3)!
    let fx0 = &all_fixtures[0];
    commit_upsert_case(&mut writer, None, "occ:base-0", fx0.cases[0].clone()).unwrap();
    let tip = cell.read().unwrap().tip().cloned();
    let mut priced = fx0.affected_request.clone();
    priced.attempted_pricing_offset_usd_cents = fquarry_wire::exact::ExactU128(999_000);
    let priced_commit = commit_obligation_release(
        &mut writer,
        tip.as_ref(),
        "occ:priced",
        "eff:priced",
        priced,
    )
    .unwrap();
    assert_eq!(
        priced_commit.append.result.disposition,
        FrameDisposition::Refused
    );
    let err = priced_commit.outcome.unwrap_err();
    assert_eq!(err.code(), FQUARRY_REF_454);
    assert_eq!(err.exit_code(), 3);
}

#[test]
fn real_cell_known_at_correction_preserves_prior_view_and_kill_auth_3_freezes_and_reopens() {
    let dir = tempdir().unwrap();
    let cell_dir = dir.path().join("cell-known-at-kill");
    let cell = open_test_cell(&cell_dir, "cell-known-at-kill");
    let mut writer = cell.claim_writer().unwrap();

    let fx = &frozen_eight_held_cases()[0];
    let clear_case = fx.cases[1].clone(); // unaffected east-quarry case (ExtractionAndSiting)
    let case_id = clear_case.case_id.clone();

    commit_upsert_case(&mut writer, None, "occ:u1", clear_case).unwrap();

    // Snapshot known-at = 12s BEFORE appending a late correction at first_available = 15s.
    let prior_cut = PosixNanos(12_000_000_000);
    let state_before =
        ObligationStoreState::replay_as_of_known_at(&cell.read().unwrap(), prior_cut).unwrap();
    let digest_before = state_before.digest().unwrap();

    let tip = cell.read().unwrap().tip().cloned();
    commit_append_history(
        &mut writer,
        tip.as_ref(),
        "occ:late-amend",
        case_id.clone(),
        Some(ObligationLifecycleState::Superseded),
        AssessmentHistoryEntry {
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(15_000_000_000),
                witness: WitnessRef::new("wit:late-amend").unwrap(),
            },
            recorded_at: PosixNanos(15_500_000_000),
            timezone: "America/Chicago".into(),
            triggering_occurrence: OccurrenceId::new("occ:late-amend").unwrap(),
            superseding_revision: Some(InstrumentRevisionRef::new("inst:permit-r9").unwrap()),
            reason: "late_known_at_amendment".into(),
            reviewer_evidence: vec![ClaimId::new("claim:late-r9").unwrap()],
        },
    )
    .unwrap();

    // Historical known-at = 12s view stays BYTE-IDENTICAL (`INV-OBL-2`)!
    let state_after_prior =
        ObligationStoreState::replay_as_of_known_at(&cell.read().unwrap(), prior_cut).unwrap();
    assert_eq!(state_after_prior.digest().unwrap(), digest_before);

    // Current view sees the amendment and holds a pending release at known_at = 16s!
    let mut req_late = fx.unaffected_control_request.clone();
    req_late.known_at = PosixNanos(16_000_000_000);
    let tip2 = cell.read().unwrap().tip().cloned();
    let late_rel = commit_obligation_release(
        &mut writer,
        tip2.as_ref(),
        "occ:rel-late",
        "eff:rel-late",
        req_late,
    )
    .unwrap();
    assert_eq!(
        late_rel.append.result.disposition,
        FrameDisposition::Refused
    );
    assert!(!late_rel.outcome.unwrap().released);

    // Durable KILL-AUTH-3 freeze and reopen on real cell.
    let tip3 = cell.read().unwrap().tip().cloned();
    commit_kill_auth_3_freeze(
        &mut writer,
        tip3.as_ref(),
        "occ:freeze-1",
        PackFamily::ExtractionAndSiting,
        ObligationCaseRef::new("obl:false-release-01").unwrap(),
        vec!["output:dispatch-01".into()],
    )
    .unwrap();
    let frozen_state = ObligationStoreState::replay(&cell.read().unwrap()).unwrap();
    assert!(
        frozen_state
            .kill_state
            .is_family_frozen(PackFamily::ExtractionAndSiting)
    );

    // Incomplete reopen refuses durably (`FrameDisposition::Refused`).
    let tip4 = cell.read().unwrap().tip().cloned();
    let bad_reopen = commit_kill_auth_3_reopen(
        &mut writer,
        tip4.as_ref(),
        "occ:reopen-bad",
        PackFamily::ExtractionAndSiting,
        PackReopenProof {
            newly_proved_applicability: true,
            qualified_current_source_cut: None,
            full_positive_negative_replay_passed: true,
            new_pack_revision: 2,
        },
    )
    .unwrap();
    assert_eq!(bad_reopen.result.disposition, FrameDisposition::Refused);

    // Complete reopen commits durably (`FrameDisposition::Committed`) and unfreezes the pack.
    let tip5 = cell.read().unwrap().tip().cloned();
    let good_reopen = commit_kill_auth_3_reopen(
        &mut writer,
        tip5.as_ref(),
        "occ:reopen-ok",
        PackFamily::ExtractionAndSiting,
        PackReopenProof {
            newly_proved_applicability: true,
            qualified_current_source_cut: Some(EvidenceCutId::new("cut:m1-reopen-r2").unwrap()),
            full_positive_negative_replay_passed: true,
            new_pack_revision: 2,
        },
    )
    .unwrap();
    assert_eq!(good_reopen.result.disposition, FrameDisposition::Committed);

    let final_state = ObligationStoreState::replay(&cell.read().unwrap()).unwrap();
    assert!(
        !final_state
            .kill_state
            .is_family_frozen(PackFamily::ExtractionAndSiting)
    );
    assert_eq!(final_state.kill_state.pack_revision, 2);

    // Malformed ObligationCase (case_id != assessment.case) is rejected BEFORE writing to Cell.
    let mut bad_case = fx.cases[1].clone();
    bad_case.case_id = ObligationCaseRef::new("obl:mismatched-case-id").unwrap();
    let tip6 = cell.read().unwrap().tip().cloned();
    let bad_up = commit_upsert_case(&mut writer, tip6.as_ref(), "occ:bad-upsert", bad_case);
    assert!(bad_up.is_err());

    // Exact retry of PackError::InvalidPack (FQUARRY-REF-491, exit 8) preserves exact code & exit!
    let mut out_of_interval = fx.unaffected_control_request.clone();
    out_of_interval.at = PosixNanos(999_999_999_999);
    let tip7 = cell.read().unwrap().tip().cloned();
    let inv1 = commit_obligation_release(
        &mut writer,
        tip7.as_ref(),
        "occ:inv-pack",
        "eff:inv-pack",
        out_of_interval.clone(),
    )
    .unwrap();
    let err1 = inv1.outcome.as_ref().unwrap_err();
    assert_eq!(err1.code(), "FQUARRY-REF-491");
    assert_eq!(err1.exit_code(), 8);

    let inv_retry = commit_obligation_release(
        &mut writer,
        tip7.as_ref(),
        "occ:inv-pack",
        "eff:inv-pack",
        out_of_interval,
    )
    .unwrap();
    assert_eq!(inv_retry.outcome, inv1.outcome);
}
