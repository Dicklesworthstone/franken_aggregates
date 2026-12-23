//! Standalone CLI driver for `BD-049.03` (`GATE-AUTH-03`, `KA-AGG-29`) executing
//! all 25 preregistered E2E steps over the real `fquarry-core::authz::obligation`
//! pack and `fquarry-ledger::obligation_store` fenced cell, emitting every required
//! §40.3 + BD-049.03 detail field.
//!
//! Producer self-check only (`PassSelfVerified`); independent `fquarry-verify`
//! `Pass` receipt remains separate (§40.5).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_core::authz::obligation::{
    FQUARRY_REF_305, FQUARRY_REF_454, JurisdictionPack, KillAuth3State, MINUTE_NS,
    ObligationCaseRef, OutsideLimit, PackFamily, PackReopenProof, PairedObligationFixture,
    RepairActionRequest, WitnessedExamOrder, WorkplaceId, adversarial_six_cases,
    duty_clock_0802_fixture, evaluate_duty_clock, evaluate_examination, evaluate_obligation_pack,
    evaluate_repair_hold, frozen_eight_held_cases, ka_agg_29_four_controls, repair_hold_fixture,
};
use fquarry_core::contract::authority::HoldState;
use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::obligation_store::{
    ObligationStoreState, commit_kill_auth_3_freeze, commit_kill_auth_3_reopen,
    commit_obligation_release, commit_upsert_case,
};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::steplog::blake3_digest;
use serde_json::{Value, json};

struct StepDetail<'a> {
    obligation_case_id: &'a str,
    instrument_revision: &'a str,
    jurisdiction_packs: &'a str,
    held_scope: &'a str,
    released_scope: &'a str,
    water_m3: u128,
    acres_hundredths: u128,
    usd_cents: u128,
    disposition: &'a str,
    inputs_digest: &'a str,
    receipt_id: &'a str,
}

fn format_hundredths(v: u128) -> String {
    format!("{}.{:02}", v / 100, v % 100)
}

fn detail_json(d: StepDetail<'_>) -> Value {
    json!({
        "obligation_case_id": d.obligation_case_id,
        "instrument_revision": d.instrument_revision,
        "jurisdiction_packs": d.jurisdiction_packs,
        "held_scope": d.held_scope,
        "released_scope": d.released_scope,
        "water_m3": d.water_m3.to_string(),
        "acres": format_hundredths(d.acres_hundredths),
        "usd": format_hundredths(d.usd_cents),
        "disposition": d.disposition,
        "inputs_digest": d.inputs_digest,
        "receipt_id": d.receipt_id,
    })
}

fn format_packs(packs: &[JurisdictionPack]) -> String {
    packs
        .iter()
        .map(|p| format!("{p:?}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn run_paired_fixture_step(
    fx: &PairedObligationFixture,
    step_name: &str,
    kill: &KillAuth3State,
) -> (Value, Value) {
    let aff = evaluate_obligation_pack(&fx.cases, &fx.affected_request, kill).unwrap();
    let ctrl = evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, kill).unwrap();
    assert!(!aff.released, "step {step_name} affected scope MUST hold");
    assert_eq!(aff.refusal_code.as_deref(), Some(fx.expected_refusal_code));
    assert!(
        ctrl.released,
        "step {step_name} paired control MUST release"
    );

    let primary = &fx.cases[0];
    let inputs_digest = primary.digest().unwrap();
    let packs_str = format_packs(&primary.jurisdiction.packs);
    let q = aff.affected_quantities;

    let payload = json!({
        "fixture_id": fx.id,
        "label": fx.label,
        "affected_released": aff.released,
        "affected_refusal": aff.refusal_code,
        "control_released": ctrl.released,
    });
    let det = detail_json(StepDetail {
        obligation_case_id: primary.case_id.as_str(),
        instrument_revision: primary.assessment.scope.instrument.as_str(),
        jurisdiction_packs: &packs_str,
        held_scope: fx.affected_request.site.as_str(),
        released_scope: fx.unaffected_control_request.site.as_str(),
        water_m3: q.water_m3.value(),
        acres_hundredths: q.acres_hundredths.value(),
        usd_cents: q.usd_cents.value(),
        disposition: "HeldAffectedAndReleasedUnaffected",
        inputs_digest: inputs_digest.as_str(),
        receipt_id: &format!("producer-self-verified:{step_name}"),
    });
    (payload, det)
}

fn main() -> ExitCode {
    let step = env::args().nth(1).unwrap_or_default();
    if step == "digest" {
        let Some(path) = env::args().nth(2) else {
            eprintln!("usage: bd049_03_obligation_cli digest <file>");
            return ExitCode::from(2);
        };
        let bytes = fs::read(&path).expect("read file for blake3 digest");
        println!("{}", blake3_digest(&bytes).as_str());
        return ExitCode::SUCCESS;
    }

    let kill = KillAuth3State::new(1);
    let held8 = frozen_eight_held_cases();
    let adv6 = adversarial_six_cases();
    let ka4 = ka_agg_29_four_controls();

    let (payload, step_detail) = match step.as_str() {
        "load-minimum-pack" => {
            let mut dig_src = String::new();
            for fx in held8.iter().chain(adv6.iter()).chain(ka4.iter()) {
                dig_src.push_str(fx.cases[0].digest().unwrap().as_str());
            }
            let pack_dig = blake3_digest(dig_src.as_bytes());
            (
                json!({
                    "synthetic": true,
                    "held_count": held8.len(),
                    "adversarial_count": adv6.len(),
                    "ka_agg_29_count": ka4.len(),
                    "pack_digest": pack_dig.as_str(),
                }),
                detail_json(StepDetail {
                    obligation_case_id: "pack:m1-minimum-v1",
                    instrument_revision: "inst:permit-r1",
                    jurisdiction_packs: "SurfaceMsha,OshaOrStatePlan",
                    held_scope: "none",
                    released_scope: "pack-loaded",
                    water_m3: 0,
                    acres_hundredths: 0,
                    usd_cents: 0,
                    disposition: "LoadedMinimumPack",
                    inputs_digest: pack_dig.as_str(),
                    receipt_id: "producer-self-verified:load-minimum-pack",
                }),
            )
        }
        "held-01-hold" => run_paired_fixture_step(&held8[0], &step, &kill),
        "held-02-amendment" => run_paired_fixture_step(&held8[1], &step, &kill),
        "held-03-boundary-move" => run_paired_fixture_step(&held8[2], &step, &kill),
        "held-04-bond-missing" => run_paired_fixture_step(&held8[3], &step, &kill),
        "held-05-changed-operator" => run_paired_fixture_step(&held8[4], &step, &kill),
        "held-06-expired-lab" => run_paired_fixture_step(&held8[5], &step, &kill),
        "held-07-expired-permit" => run_paired_fixture_step(&held8[6], &step, &kill),
        "held-08-disputed-evidence" => run_paired_fixture_step(&held8[7], &step, &kill),
        "adv-01-distinct-limit-types" => run_paired_fixture_step(&adv6[0], &step, &kill),
        "adv-02-msgp-operator-change" => run_paired_fixture_step(&adv6[1], &step, &kill),
        "adv-03-process-vs-stormwater" => run_paired_fixture_step(&adv6[2], &step, &kill),
        "adv-04-portable-relocation" => run_paired_fixture_step(&adv6[3], &step, &kill),
        "adv-05-late-known-at" => run_paired_fixture_step(&adv6[4], &step, &kill),
        "adv-06-liability-after-sale" => run_paired_fixture_step(&adv6[5], &step, &kill),
        "repair-hold-control" => {
            let mut rh = repair_hold_fixture();
            evaluate_repair_hold(
                &rh,
                RepairActionRequest::MotionRequiredTest {
                    at: PosixNanos(12_000_000_000),
                    zero_production: true,
                },
            )
            .unwrap();
            let premature = evaluate_repair_hold(
                &rh,
                RepairActionRequest::ProductionRelease {
                    at: PosixNanos(16_000_000_000),
                },
            )
            .unwrap_err();
            assert_eq!(premature.code(), FQUARRY_REF_305);
            rh.return_to_service_evidence =
                vec![fquarry_core::ids::ClaimId::new("claim:rts-ok").unwrap()];
            rh.rts_recorded_at = Some(PosixNanos(15_500_000_000));
            rh.rts_hold_epoch_current = true;
            evaluate_repair_hold(
                &rh,
                RepairActionRequest::ProductionRelease {
                    at: PosixNanos(16_000_000_000),
                },
            )
            .unwrap();
            let dig = blake3_digest(serde_json::to_vec(&rh).unwrap().as_slice());
            (
                json!({
                    "test_window_allowed": true,
                    "premature_refusal": premature.code(),
                    "rts_released": true,
                }),
                detail_json(StepDetail {
                    obligation_case_id: rh.case_id.as_str(),
                    instrument_revision: rh.condition_revision.as_str(),
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: "asset:jaw-crusher-01:production",
                    released_scope: "asset:jaw-crusher-01:zero-production-test+rts",
                    water_m3: 0,
                    acres_hundredths: 0,
                    usd_cents: 0,
                    disposition: "RepairHoldVerified",
                    inputs_digest: dig.as_str(),
                    receipt_id: "producer-self-verified:repair-hold-control",
                }),
            )
        }
        "duty-clock-0802-control" => {
            let dc = duty_clock_0802_fixture();
            let eval = evaluate_duty_clock(&dc).unwrap();
            assert_eq!(
                eval.outside_limit,
                Some(OutsideLimit::Exact(PosixNanos((8 * 60 + 17) * MINUTE_NS)))
            );
            assert!(eval.outside_limit_passed);
            let dig = blake3_digest(serde_json::to_vec(&dc).unwrap().as_slice());
            (
                serde_json::to_value(&eval).unwrap(),
                detail_json(StepDetail {
                    obligation_case_id: dc.case_id.as_str(),
                    instrument_revision: "30cfr50.10",
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: "notification:0802-0817-missed",
                    released_scope: "operator-live-procedure",
                    water_m3: 0,
                    acres_hundredths: 0,
                    usd_cents: 0,
                    disposition: "OutsideLimitPassedMissingResponse",
                    inputs_digest: dig.as_str(),
                    receipt_id: "producer-self-verified:duty-clock-0802",
                }),
            )
        }
        "examination-control" => {
            let clear = fquarry_core::authz::obligation::ExaminationRecord {
                workplace: WorkplaceId::new("wp:bench-east").unwrap(),
                shift_id: "shift-01".into(),
                designated_examiner: Some(
                    fquarry_core::authz::obligation::PrincipalRoleRef::new("role:examiner")
                        .unwrap(),
                ),
                completion_ns: Some(PosixNanos(6 * 60 * MINUTE_NS)),
                first_work_start_ns: PosixNanos((6 * 60 + 15) * MINUTE_NS),
                witnessed_order: WitnessedExamOrder::ExamBeforeWork,
            };
            assert_eq!(evaluate_examination(&clear).unwrap(), HoldState::Clear);
            let unordered = fquarry_core::authz::obligation::ExaminationRecord {
                workplace: WorkplaceId::new("wp:bench-north").unwrap(),
                completion_ns: Some(PosixNanos(6 * 60 * MINUTE_NS)),
                first_work_start_ns: PosixNanos(6 * 60 * MINUTE_NS),
                witnessed_order: WitnessedExamOrder::UnorderedMissingWitness,
                ..clear.clone()
            };
            let err = evaluate_examination(&unordered).unwrap_err();
            assert_eq!(err.code(), FQUARRY_REF_305);
            let dig = blake3_digest(serde_json::to_vec(&unordered).unwrap().as_slice());
            (
                json!({
                    "clear_workplace": clear.workplace.as_str(),
                    "held_workplace": unordered.workplace.as_str(),
                    "refusal": err.code(),
                }),
                detail_json(StepDetail {
                    obligation_case_id: "obl:exam-before-work-01",
                    instrument_revision: "30cfr56.18002",
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: "wp:bench-north",
                    released_scope: "wp:bench-east",
                    water_m3: 0,
                    acres_hundredths: 0,
                    usd_cents: 0,
                    disposition: "ExamOrderingEnforced",
                    inputs_digest: dig.as_str(),
                    receipt_id: "producer-self-verified:examination-control",
                }),
            )
        }
        "profitable-infeasible-alt" => {
            let fx = &held8[0];
            let mut priced = fx.affected_request.clone();
            priced.attempted_pricing_offset_usd_cents = ExactU128(500_000);
            let err = evaluate_obligation_pack(&fx.cases, &priced, &kill).unwrap_err();
            assert_eq!(err.code(), FQUARRY_REF_454);
            assert_eq!(err.exit_code(), 3);
            let dig = fx.cases[0].digest().unwrap();
            (
                json!({
                    "refusal_code": err.code(),
                    "exit_code": err.exit_code(),
                    "attempted_offset_cents": "500000",
                }),
                detail_json(StepDetail {
                    obligation_case_id: fx.cases[0].case_id.as_str(),
                    instrument_revision: fx.cases[0].assessment.scope.instrument.as_str(),
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: fx.affected_request.site.as_str(),
                    released_scope: "none",
                    water_m3: fx.cases[0].fixture_quantities.water_m3.value(),
                    acres_hundredths: fx.cases[0].fixture_quantities.acres_hundredths.value(),
                    usd_cents: 500_000,
                    disposition: "RefusedFQUARRY-REF-454",
                    inputs_digest: dig.as_str(),
                    receipt_id: "producer-self-verified:profitable-infeasible-alt",
                }),
            )
        }
        "ka-agg-29a-stockpile-boundary" => run_paired_fixture_step(&ka4[0], &step, &kill),
        "ka-agg-29b-portable-move" => run_paired_fixture_step(&ka4[1], &step, &kill),
        "ka-agg-29c-construction-to-op" => run_paired_fixture_step(&ka4[2], &step, &kill),
        "ka-agg-29d-worker-vs-asset" => run_paired_fixture_step(&ka4[3], &step, &kill),
        "mutated-predicate-kill-auth-3" => {
            let mut k = KillAuth3State::new(1);
            k.record_false_release(
                PackFamily::ExtractionAndSiting,
                ObligationCaseRef::new("obl:mutated-false-release").unwrap(),
                vec!["out:held-after-kill".into()],
            );
            let fx = &held8[0];
            let held_out =
                evaluate_obligation_pack(&fx.cases, &fx.unaffected_control_request, &k).unwrap();
            assert!(!held_out.released);
            assert_eq!(held_out.refusal_code.as_deref(), Some(FQUARRY_REF_305));
            let dig = blake3_digest(serde_json::to_vec(&k).unwrap().as_slice());
            (
                json!({
                    "pack_frozen": true,
                    "refusal_code": held_out.refusal_code,
                    "held_reasons": held_out.held_reasons,
                }),
                detail_json(StepDetail {
                    obligation_case_id: "obl:mutated-false-release",
                    instrument_revision: "pack-rev-1",
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: "pack:ExtractionAndSiting",
                    released_scope: "none",
                    water_m3: held_out.affected_quantities.water_m3.value(),
                    acres_hundredths: held_out.affected_quantities.acres_hundredths.value(),
                    usd_cents: held_out.affected_quantities.usd_cents.value(),
                    disposition: "KillAuth3PackFrozen",
                    inputs_digest: dig.as_str(),
                    receipt_id: "producer-self-verified:mutated-predicate-kill-auth-3",
                }),
            )
        }
        "exact-independent-replay" => {
            let cell_root = env::args()
                .nth(2)
                .map(PathBuf::from)
                .expect("exact-independent-replay requires <cell-dir> argument");
            let ctx = JournalContext::new(
                "cell-bd049-03-e2e",
                SimRunId::new("sim-run-auth03").unwrap(),
                SimWorldId::new("sim-world-auth03").unwrap(),
                EvidenceCutId::new("cut:m1-synth-01").unwrap(),
            )
            .unwrap();
            let cell = Cell::open(&cell_root, ctx.clone(), JournalLimits::default()).unwrap();
            let mut writer = cell.claim_writer().unwrap();

            let fx = &held8[0];
            commit_upsert_case(&mut writer, None, "occ:e2e-u0", fx.cases[0].clone()).unwrap();
            let tip1 = cell.read().unwrap().tip().cloned();
            commit_upsert_case(
                &mut writer,
                tip1.as_ref(),
                "occ:e2e-u1",
                fx.cases[1].clone(),
            )
            .unwrap();
            let tip2 = cell.read().unwrap().tip().cloned();
            let aff = commit_obligation_release(
                &mut writer,
                tip2.as_ref(),
                "occ:e2e-aff",
                "eff:e2e-aff",
                fx.affected_request.clone(),
            )
            .unwrap();
            assert_eq!(aff.append.result.disposition, FrameDisposition::Refused);
            let tip3 = cell.read().unwrap().tip().cloned();
            let ctrl = commit_obligation_release(
                &mut writer,
                tip3.as_ref(),
                "occ:e2e-ctrl",
                "eff:e2e-ctrl",
                fx.unaffected_control_request.clone(),
            )
            .unwrap();
            assert_eq!(ctrl.append.result.disposition, FrameDisposition::Committed);

            let tip4 = cell.read().unwrap().tip().cloned();
            commit_kill_auth_3_freeze(
                &mut writer,
                tip4.as_ref(),
                "occ:e2e-freeze",
                PackFamily::ExtractionAndSiting,
                ObligationCaseRef::new("obl:e2e-false-rel").unwrap(),
                vec!["out:1".into()],
            )
            .unwrap();
            let tip5 = cell.read().unwrap().tip().cloned();
            commit_kill_auth_3_reopen(
                &mut writer,
                tip5.as_ref(),
                "occ:e2e-reopen",
                PackFamily::ExtractionAndSiting,
                PackReopenProof {
                    newly_proved_applicability: true,
                    qualified_current_source_cut: Some(
                        EvidenceCutId::new("cut:m1-reopen-r2").unwrap(),
                    ),
                    full_positive_negative_replay_passed: true,
                    new_pack_revision: 2,
                },
            )
            .unwrap();

            drop(writer);
            drop(cell);
            let reopened = Cell::open(&cell_root, ctx, JournalLimits::default()).unwrap();
            let state = ObligationStoreState::replay(&reopened.read().unwrap()).unwrap();
            let state_dig = state.digest().unwrap();
            assert_eq!(state.held_quantities.water_m3.value(), 1_250);
            assert_eq!(state.held_quantities.acres_hundredths.value(), 4_500);
            assert_eq!(state.held_quantities.usd_cents.value(), 25_000_000);
            assert_eq!(state.released_quantities.water_m3.value(), 1_250);
            assert_eq!(state.kill_state.pack_revision, 2);

            (
                json!({
                    "replayed_state_digest": state_dig.as_str(),
                    "receipts": state.release_receipts.len(),
                    "held_water_m3": state.held_quantities.water_m3.value().to_string(),
                    "held_acres": format_hundredths(state.held_quantities.acres_hundredths.value()),
                    "held_usd": format_hundredths(state.held_quantities.usd_cents.value()),
                }),
                detail_json(StepDetail {
                    obligation_case_id: fx.cases[0].case_id.as_str(),
                    instrument_revision: fx.cases[0].assessment.scope.instrument.as_str(),
                    jurisdiction_packs: "SurfaceMsha",
                    held_scope: fx.affected_request.site.as_str(),
                    released_scope: fx.unaffected_control_request.site.as_str(),
                    water_m3: state.held_quantities.water_m3.value(),
                    acres_hundredths: state.held_quantities.acres_hundredths.value(),
                    usd_cents: state.held_quantities.usd_cents.value(),
                    disposition: "PassSelfVerifiedExactReplay",
                    inputs_digest: state_dig.as_str(),
                    receipt_id: "producer-self-verified:exact-independent-replay",
                }),
            )
        }
        other => {
            eprintln!("unknown BD-049.03 step: `{other}`");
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
