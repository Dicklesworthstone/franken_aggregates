//! Native `Cx` and real-file synthetic admission controls. No test claims an
//! independent INT-AS-001 receipt, a real permit or authenticated tenant data.

use std::io;
use std::path::Path;
use std::time::Duration;

use fquarry_core::contract::economic::{
    AccountCode, EconomicEventLeg, EconomicLegAmount, EconomicLegKind, PolicyRef, PostingSide,
};
use fquarry_core::ids::{EntityId, OccurrenceId};
use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
};
use fquarry_ledger::economic_outbox::EconomicDraft;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_runtime::economics::EconomicScope;
use fquarry_runtime::fa_bridge::fold::BookCoordinate;
use fquarry_runtime::intake::{
    ExecutionControl, IntakeRequest, decode_request, execute, execute_and_deliver,
    execute_and_deliver_with_control, execute_with_control, overview, provision_synthetic, recover,
    recover_with_control, request_example, scenario_example, status,
};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::tempdir;

fn provision(root: &Path, scenario: Value) -> IntakeRequest {
    let initialized = provision_synthetic(root, &serde_json::to_vec(&scenario).unwrap()).unwrap();
    decode_request(&serde_json::to_vec(&request_example(&initialized.scenario_digest)).unwrap())
        .unwrap()
}

fn transition(
    original: &IntakeRequest,
    occurrence: &str,
    event: &str,
    predecessor: Option<&str>,
    phase: &str,
    operation: Value,
) -> IntakeRequest {
    let mut value = serde_json::to_value(original).unwrap();
    value["identity"]["occurrence"] = json!(occurrence);
    value["identity"]["transition"] = json!(event);
    value["identity"]["predecessor"] = json!(predecessor);
    value["identity"]["phase"] = json!(phase);
    value["operation"] = operation;
    decode_request(&serde_json::to_vec(&value).unwrap()).unwrap()
}

fn amounts(stock: &str, slots: &str, headroom: &str) -> Value {
    json!({"stock":stock,"slots":slots,"headroom":headroom})
}

fn balance(value: &Value, axis: &str, physical: &str, reserved: &str, free: &str) {
    assert_eq!(value["balances"][axis]["physical"], physical);
    assert_eq!(value["balances"][axis]["reserved"], reserved);
    assert_eq!(value["balances"][axis]["free"], free);
}

fn economic_scope() -> EconomicScope {
    EconomicScope {
        coordinate: BookCoordinate::new(
            EntityId::new("synthetic-company").unwrap(),
            "Management",
            "synthetic-period",
        )
        .unwrap(),
        money_basis: MoneyBasis::new(
            FaUnitRef::new("USD", "synthetic-v1").unwrap(),
            Currency::new("USD").unwrap(),
            2,
            PosixNanos(100),
            "synthetic-period",
            PriceBasis {
                freight: FreightResponsibility::FobPlant,
                freight_adjustment: FreightAdjustment::Unadjusted,
                perimeter: PricePerimeter::Reported,
                mix: MixConvention::Observed,
                rebates: RebateBasis::Net,
                tax: TaxBasis::Exclusive,
            },
        )
        .unwrap(),
        policy: PolicyRef::new("synthetic-recognition-v1").unwrap(),
        policy_digest: WireDigest::parse_hex(&"6".repeat(64)).unwrap(),
    }
}

fn classified_amount(scope: &EconomicScope, cents: i128) -> Vec<EconomicDraft> {
    let amount = EconomicLegAmount::Exact(ExactMoney::new(
        scope.money_basis.clone(),
        ExactRatio::new(cents, 100).unwrap(),
    ));
    vec![EconomicDraft {
        purpose: "product-sale".into(),
        policy: scope.policy.clone(),
        legs: [
            ("receivable", PostingSide::Debit),
            ("revenue", PostingSide::Credit),
        ]
        .into_iter()
        .map(|(id, side)| EconomicEventLeg {
            leg_id: id.into(),
            kind: EconomicLegKind::Product,
            side,
            account: AccountCode::new(id).unwrap(),
            amount: amount.clone(),
            freight_role: None,
            carrier: None,
            freight_leg_class: None,
            lot: None,
        })
        .collect(),
        custody: None,
        control_transfer_point: None,
        transfer_title_cutoff: None,
    }]
}

#[test]
fn economic_aggregate_overflow_leaves_head_resources_and_occurrence_unchanged() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let scope = economic_scope();
    let mut scenario = scenario_example();
    scenario["economic_scope"] = json!(scope);
    let reserve = provision(&root, scenario);
    execute(&root, &reserve).unwrap();
    let mut first = transition(
        &reserve,
        "max-ship",
        "max-ticket",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("20","15","3")}}),
    );
    // Each exact major-unit amount is MAX / 100, so each posting is exactly
    // i128::MAX cents. The two sides balance without summing them together.
    first.economics = classified_amount(&scope, i128::MAX);
    let accepted = execute(&root, &first).unwrap();
    let projection = &accepted.data["economic_projection"];
    assert_eq!(projection["gross_debits_cents"], i128::MAX.to_string());
    assert_eq!(projection["gross_credits_cents"], i128::MAX.to_string());
    assert_eq!(projection["net_cents"], "0");
    assert_eq!(projection["balanced"], true);
    assert_eq!(projection["recorded_event_count"], "1");
    assert_eq!(projection["book_status"], "NotBookedInFA");
    balance(&accepted.data, "stock", "80", "40", "40");
    let head = std::fs::read(root.join("cell/HEAD")).unwrap();

    let mut excess = transition(
        &reserve,
        "overflow-ship",
        "overflow-ticket",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("1","0","0")}}),
    );
    excess.economics = classified_amount(&scope, 1);
    let refusal = execute(&root, &excess).unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.exit_code()),
        ("FQUARRY-REF-104", 3)
    );
    assert_eq!(std::fs::read(root.join("cell/HEAD")).unwrap(), head);
    let absent = status(&root, &excess.identity.occurrence).unwrap();
    assert_eq!(absent.data["status"], "AbsentAtHead");
    assert_eq!(absent.data["head"], accepted.data["head"]);
    assert_eq!(absent.data["balances"], accepted.data["balances"]);
    assert_eq!(absent.data["economic_projection"], *projection);

    // Proved absence permits corrected preparation on this same occurrence;
    // a zero-valued balanced recognition still records the positive movement.
    excess.economics = classified_amount(&scope, 0);
    let repaired = execute(&root, &excess).unwrap();
    assert_eq!(repaired.data["append_kind"], "Original");
    assert_eq!(repaired.data["new_effect"], true);
    balance(&repaired.data, "stock", "79", "39", "40");
    assert_eq!(
        repaired.data["economic_projection"]["recorded_event_count"],
        "2"
    );
    assert_eq!(
        repaired.data["economic_projection"]["gross_debits_cents"],
        i128::MAX.to_string()
    );
    assert_eq!(
        repaired.data["economic_projection"]["gross_credits_cents"],
        i128::MAX.to_string()
    );
}

#[test]
fn lost_acknowledgement_and_alias_preserve_one_committed_economic_projection() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let scope = economic_scope();
    let mut scenario = scenario_example();
    scenario["economic_scope"] = json!(scope);
    let reserve = provision(&root, scenario);
    execute(&root, &reserve).unwrap();
    let mut ticket = transition(
        &reserve,
        "economic-ticket",
        "economic-ticket",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("20","15","3")}}),
    );
    ticket.economics = classified_amount(&scope, 2500);
    let unknown = execute_and_deliver(&root, &ticket, |_| {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "response channel closed",
        ))
    })
    .unwrap_err();
    assert_eq!(
        (unknown.code(), unknown.exit_code()),
        ("FQUARRY-REF-310", 9)
    );
    let recovered = status(&root, &ticket.identity.occurrence).unwrap();
    assert_eq!(
        recovered.data["economic_projection"]["recorded_event_count"],
        "1"
    );
    assert_eq!(
        recovered.data["economic_projection"]["gross_debits_cents"],
        "2500"
    );
    balance(&recovered.data, "stock", "80", "40", "40");
    let retry = execute(&root, &ticket).unwrap();
    assert_eq!(retry.data["append_kind"], "ExactRetry");
    assert_eq!(retry.data["head"], recovered.data["head"]);
    assert_eq!(
        retry.data["economic_projection"],
        recovered.data["economic_projection"]
    );
    let mut alias = ticket.clone();
    alias.identity.occurrence = OccurrenceId::new("economic-ticket-alias").unwrap();
    let aliased = execute(&root, &alias).unwrap();
    assert_eq!(aliased.data["append_kind"], "Alias");
    assert_eq!(aliased.data["new_effect"], false);
    assert_eq!(aliased.data["receipt"], recovered.data["receipt"]);
    assert_eq!(aliased.data["balances"], recovered.data["balances"]);
    assert_eq!(
        aliased.data["economic_projection"],
        recovered.data["economic_projection"]
    );
}

/// The cell folds its whole outbox before every publication. Five deliveries of 32 sales
/// pass the 126 two-leg events at which an 8,192-key encoding limit refused all later ones.
#[test]
fn a_company_cell_keeps_recording_past_one_planned_book_month() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let scope = economic_scope();
    let mut scenario = scenario_example();
    scenario["economic_scope"] = json!(scope);
    let reserve = provision(&root, scenario);
    execute(&root, &reserve).unwrap();
    for delivery in 1..=5_i128 {
        let id = format!("delivery-{delivery}");
        let mut request = transition(
            &reserve,
            &id,
            &id,
            Some("reserve-1"),
            "Fulfilled",
            json!({"Fulfil":{"amounts":amounts("1","0","0")}}),
        );
        let sale = classified_amount(&scope, 2500).remove(0);
        request.economics = (0..32)
            .map(|load| EconomicDraft {
                purpose: format!("sale-{load:02}"),
                ..sale.clone()
            })
            .collect();
        let recorded = execute(&root, &request).unwrap();
        let projection = &recorded.data["economic_projection"];
        assert_eq!(
            projection["recorded_event_count"],
            (32 * delivery).to_string()
        );
        assert_eq!(
            projection["gross_debits_cents"],
            (32 * 2500 * delivery).to_string()
        );
        assert_eq!(projection["balanced"], true);
    }
    let read = overview(&root).unwrap();
    assert_eq!(
        read.data["economic_projection"]["recorded_event_count"],
        "160"
    );
}

/// Reconstitute the two recorded publication endpoints from an actual admitted
/// frame. Ledger unit tests inject faults at these boundaries; this fixture
/// checks the normal runtime recovery route, not a power-loss experiment.
fn pending_publication(root: &Path, old_head: &[u8], request: &IntakeRequest, select_old: bool) {
    let cell = root.join("cell");
    let old: Value = serde_json::from_slice(old_head).unwrap();
    let candidate: Value =
        serde_json::from_slice(&std::fs::read(cell.join("HEAD")).unwrap()).unwrap();
    let fence: Value = serde_json::from_slice(&std::fs::read(cell.join("FENCE")).unwrap()).unwrap();
    let marker = json!({
        "schema":"fquarry.cell-recovery.v1",
        "old":old["tip"], "candidate":candidate["tip"],
        "occurrence":request.identity.occurrence, "epoch":fence["epoch"],
    });
    std::fs::write(
        cell.join("RECOVERY"),
        fquarry_wire::canonical::to_jcs_bytes(&marker, fquarry_runtime::intake::INPUT_BUDGET)
            .unwrap(),
    )
    .unwrap();
    if select_old {
        std::fs::write(cell.join("HEAD"), old_head).unwrap();
    }
}

#[test]
fn real_runtime_reserves_fulfils_corrects_releases_and_reopens_exact_balances() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let reserve = provision(&root, scenario_example());
    let first = execute(&root, &reserve).unwrap();
    assert!(first.committed);
    assert_eq!(first.data["runtime"]["live_cx"], true);
    assert_eq!(first.data["runtime"]["admission"], "Pending");
    assert_eq!(first.data["head"]["sequence"], "0");
    balance(&first.data, "stock", "100", "60", "40");
    balance(&first.data, "slots", "80", "45", "35");
    balance(&first.data, "headroom", "12", "8", "4");
    assert_eq!(
        first.data["effect_state"]["remaining"],
        amounts("60", "45", "8")
    );
    assert_eq!(first.data["effect_state"]["tickets"], json!({}));

    let ticket1 = transition(
        &reserve,
        "ticket-1",
        "ticket-1",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("20","15","3")}}),
    );
    let result = execute(&root, &ticket1).unwrap();
    balance(&result.data, "stock", "80", "40", "40");
    balance(&result.data, "slots", "65", "30", "35");
    balance(&result.data, "headroom", "9", "5", "4");
    assert_eq!(
        result.data["effect_state"]["remaining"],
        amounts("40", "30", "5")
    );

    let ticket2 = transition(
        &reserve,
        "ticket-2",
        "ticket-2",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("40","30","5")}}),
    );
    let result = execute(&root, &ticket2).unwrap();
    balance(&result.data, "stock", "40", "0", "40");

    let correction = transition(
        &reserve,
        "correction-1",
        "ticket-2-r2",
        Some("ticket-2"),
        "Corrected",
        json!({"Correct":{"ticket":"ticket-2","amounts":amounts("35","28","4")}}),
    );
    let result = execute(&root, &correction).unwrap();
    balance(&result.data, "stock", "45", "5", "40");
    balance(&result.data, "slots", "37", "2", "35");
    balance(&result.data, "headroom", "5", "1", "4");
    assert_eq!(
        result.data["effect_state"]["remaining"],
        amounts("5", "2", "1")
    );
    assert_eq!(
        result.data["effect_state"]["tickets"]["ticket-2"],
        json!({
            "revision":"ticket-2-r2", "at":"100", "amounts":amounts("35", "28", "4"),
        })
    );
    let release = transition(
        &reserve,
        "release-1",
        "release-1",
        Some("reserve-1"),
        "Released",
        json!({"Release":{"amounts":amounts("5","2","1")}}),
    );
    let result = execute(&root, &release).unwrap();
    balance(&result.data, "stock", "45", "0", "45");
    balance(&result.data, "slots", "37", "0", "37");
    balance(&result.data, "headroom", "5", "0", "5");
    assert_eq!(result.data["head"]["sequence"], "4");
    let reopened = status(&root, &release.identity.occurrence).unwrap();
    assert_eq!(reopened.data["balances"], result.data["balances"]);
    assert_eq!(reopened.data["head"], result.data["head"]);
    assert_eq!(
        reopened.data["effect_state"]["reservation_transition"],
        "reserve-1"
    );
    assert_eq!(reopened.data["effect_state"]["reserved_at"], "100");
    assert_eq!(
        reopened.data["effect_state"]["remaining"],
        amounts("0", "0", "0")
    );
    assert_eq!(
        reopened.data["effect_state"]["released"],
        amounts("5", "2", "1")
    );
    // Querying an old receipt preserves its disposition while reporting this
    // effect's current state at the same selected head as the company balances.
    let original = status(&root, &reserve.identity.occurrence).unwrap();
    assert_eq!(original.data["receipt"], first.data["receipt"]);
    assert_eq!(original.data["effect_state"], reopened.data["effect_state"]);
    assert_eq!(original.data["head"], reopened.data["head"]);
    let absent = status(&root, &OccurrenceId::new("never-offered").unwrap()).unwrap();
    assert_eq!(absent.data["effect_state"], Value::Null);
}

#[test]
fn response_loss_recovers_original_receipt_and_retries_never_debit_twice() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let reserve = provision(&root, scenario_example());
    execute(&root, &reserve).unwrap();
    let ticket = transition(
        &reserve,
        "ticket-1",
        "ticket-1",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("60","45","8")}}),
    );
    let error = execute_and_deliver(&root, &ticket, |_| {
        Err(io::Error::new(
            io::ErrorKind::BrokenPipe,
            "response channel closed",
        ))
    })
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-310", 9));
    let recovered = status(&root, &ticket.identity.occurrence).unwrap();
    assert!(recovered.committed);
    balance(&recovered.data, "stock", "40", "0", "40");
    for _ in 0..3 {
        let retry = execute(&root, &ticket).unwrap();
        assert_eq!(retry.data["append_kind"], "ExactRetry");
        assert_eq!(retry.data["appended_frames"], "0");
        assert_eq!(retry.data["head"], recovered.data["head"]);
        assert_eq!(retry.data["receipt"], recovered.data["receipt"]);
        assert_eq!(retry.data["balances"], recovered.data["balances"]);
    }
    let mut alias = ticket.clone();
    alias.identity.occurrence = OccurrenceId::new("ticket-1-transport-retry").unwrap();
    let alias_result = execute(&root, &alias).unwrap();
    assert_eq!(alias_result.data["append_kind"], "Alias");
    assert_eq!(alias_result.data["new_effect"], false);
    assert_eq!(alias_result.data["receipt"], recovered.data["receipt"]);
    assert_eq!(alias_result.data["balances"], recovered.data["balances"]);
    assert_eq!(
        alias_result.data["effect_state"],
        recovered.data["effect_state"]
    );
    assert_eq!(
        status(&root, &alias.identity.occurrence).unwrap().data["receipt"],
        recovered.data["receipt"]
    );
}

#[test]
fn controlled_delivery_preserves_cancellation_deadlines_and_recorded_receipts() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let cancelled = ExecutionControl::default();
    cancelled.cancel();
    for control in [ExecutionControl::new(Duration::ZERO), cancelled] {
        let error = execute_and_deliver_with_control(&root, &request, control, |_| {
            panic!("a proved pre-publication abort must not deliver a result")
        })
        .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
        let absent = status(&root, &request.identity.occurrence).unwrap();
        assert_eq!(absent.data["status"], "AbsentAtHead");
        assert_eq!(absent.data["head"], Value::Null);
        balance(&absent.data, "stock", "100", "0", "100");
    }

    let committed = execute(&root, &request).unwrap();
    let error = execute_and_deliver_with_control(
        &root,
        &request,
        ExecutionControl::new(Duration::ZERO),
        |retry| {
            assert_eq!(retry.data["append_kind"], "ExactRetry");
            assert_eq!(retry.data["appended_frames"], "0");
            assert_eq!(retry.data["receipt"], committed.data["receipt"]);
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "response lost"))
        },
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-310", 9));
    let after = status(&root, &request.identity.occurrence).unwrap();
    assert_eq!(after.data["head"], committed.data["head"]);
    assert_eq!(after.data["balances"], committed.data["balances"]);
}

#[test]
fn explicit_recovery_proves_old_head_absence_without_applying_the_prepared_effect() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let old = std::fs::read(root.join("cell/HEAD")).unwrap();
    execute(&root, &request).unwrap();
    pending_publication(&root, &old, &request, true);
    let fence = std::fs::read(root.join("cell/FENCE")).unwrap();
    assert_eq!(
        status(&root, &request.identity.occurrence)
            .unwrap_err()
            .exit_code(),
        9
    );
    assert_eq!(execute(&root, &request).unwrap_err().exit_code(), 9);

    let resolved = recover(&root, &request.identity.occurrence).unwrap();
    assert_eq!(resolved.data["recovery"]["selection"], "OldHead");
    assert_eq!(resolved.data["status"], "AbsentAtHead");
    assert_eq!(resolved.data["head"], Value::Null);
    assert_eq!(resolved.data["receipt"], Value::Null);
    assert_eq!(resolved.data["effect_state"], Value::Null);
    assert_eq!(resolved.data["new_effect"], false);
    assert_eq!(resolved.data["appended_frames"], "0");
    assert_eq!(resolved.data["at"], "100");
    balance(&resolved.data, "stock", "100", "0", "100");
    balance(&resolved.data, "slots", "80", "0", "80");
    balance(&resolved.data, "headroom", "12", "0", "12");
    assert_eq!(std::fs::read(root.join("cell/FENCE")).unwrap(), fence);
    assert!(!root.join("cell/RECOVERY").exists());

    let repeated = recover(&root, &request.identity.occurrence).unwrap();
    assert_eq!(repeated.data["recovery"]["selection"], "NoPending");
    assert_eq!(repeated.data["head"], Value::Null);
    assert_eq!(repeated.data["balances"], resolved.data["balances"]);
    let retry = execute(&root, &request).unwrap();
    assert!(retry.committed);
    assert_eq!(retry.data["head"]["sequence"], "0");
    balance(&retry.data, "stock", "100", "60", "40");
}

#[test]
fn explicit_recovery_preserves_original_and_alias_receipts_without_another_debit() {
    for alias in [false, true] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("scenario");
        let reserve = provision(&root, scenario_example());
        execute(&root, &reserve).unwrap();
        let mut old = std::fs::read(root.join("cell/HEAD")).unwrap();
        let mut ticket = transition(
            &reserve,
            "ticket-1",
            "ticket-1",
            Some("reserve-1"),
            "Fulfilled",
            json!({"Fulfil":{"amounts":amounts("60","45","8")}}),
        );
        let mut committed = execute(&root, &ticket).unwrap();
        if alias {
            old = std::fs::read(root.join("cell/HEAD")).unwrap();
            ticket.identity.occurrence = OccurrenceId::new("ticket-1-alias").unwrap();
            committed = execute(&root, &ticket).unwrap();
            assert_eq!(committed.data["append_kind"], "Alias");
        }
        pending_publication(&root, &old, &ticket, false);
        let fence = std::fs::read(root.join("cell/FENCE")).unwrap();
        assert_eq!(
            status(&root, &ticket.identity.occurrence)
                .unwrap_err()
                .exit_code(),
            9
        );
        let resolved = recover(&root, &ticket.identity.occurrence).unwrap();
        assert_eq!(resolved.data["recovery"]["selection"], "CandidateHead");
        assert_eq!(resolved.data["append_kind"], "Recovery");
        assert_eq!(resolved.data["new_effect"], false);
        assert_eq!(resolved.data["appended_frames"], "0");
        assert_eq!(resolved.data["runtime"]["live_cx"], true);
        assert_eq!(resolved.data["receipt"], committed.data["receipt"]);
        assert_eq!(resolved.data["head"], committed.data["head"]);
        assert_eq!(
            resolved.data["effect_state"],
            committed.data["effect_state"]
        );
        balance(&resolved.data, "stock", "40", "0", "40");
        balance(&resolved.data, "slots", "35", "0", "35");
        balance(&resolved.data, "headroom", "4", "0", "4");
        assert_eq!(std::fs::read(root.join("cell/FENCE")).unwrap(), fence);
        let repeated = recover(&root, &ticket.identity.occurrence).unwrap();
        assert_eq!(repeated.data["recovery"]["selection"], "NoPending");
        assert_eq!(repeated.data["receipt"], committed.data["receipt"]);
        assert_eq!(repeated.data["head"], committed.data["head"]);
        let retry = execute(&root, &ticket).unwrap();
        assert_eq!(retry.data["append_kind"], "ExactRetry");
        assert_eq!(retry.data["appended_frames"], "0");
        assert_eq!(retry.data["balances"], resolved.data["balances"]);
    }
}

#[test]
fn interrupted_recovery_preserves_both_pending_endpoints_until_original_recovery() {
    for select_old in [true, false] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("scenario");
        let request = provision(&root, scenario_example());
        let old = std::fs::read(root.join("cell/HEAD")).unwrap();
        let committed = execute(&root, &request).unwrap();
        pending_publication(&root, &old, &request, select_old);
        let controls = ["HEAD", "FENCE", "CONTEXT", "RECOVERY"]
            .map(|name| (name, std::fs::read(root.join("cell").join(name)).unwrap()));
        let cancelled = ExecutionControl::default();
        cancelled.cancel();
        for control in [ExecutionControl::new(Duration::ZERO), cancelled] {
            let error =
                recover_with_control(&root, &request.identity.occurrence, control).unwrap_err();
            assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-310", 9));
            for (name, bytes) in &controls {
                assert_eq!(&std::fs::read(root.join("cell").join(name)).unwrap(), bytes);
            }
            assert_eq!(
                status(&root, &request.identity.occurrence)
                    .unwrap_err()
                    .exit_code(),
                9
            );
        }
        let recovered = recover(&root, &request.identity.occurrence).unwrap();
        assert_eq!(recovered.data["at"], "100");
        assert_eq!(recovered.data["appended_frames"], "0");
        assert_eq!(recovered.data["new_effect"], false);
        if select_old {
            assert_eq!(recovered.data["recovery"]["selection"], "OldHead");
            assert_eq!(recovered.data["status"], "AbsentAtHead");
            assert_eq!(recovered.data["head"], Value::Null);
            assert_eq!(recovered.data["receipt"], Value::Null);
        } else {
            assert_eq!(recovered.data["recovery"]["selection"], "CandidateHead");
            assert_eq!(recovered.data["head"], committed.data["head"]);
            assert_eq!(recovered.data["receipt"], committed.data["receipt"]);
        }
        assert!(!root.join("cell/RECOVERY").exists());
    }
}

#[test]
fn explicit_recovery_refuses_rekeying_and_retains_a_forged_pending_marker() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let old = std::fs::read(root.join("cell/HEAD")).unwrap();
    execute(&root, &request).unwrap();
    pending_publication(&root, &old, &request, false);
    let marker = std::fs::read(root.join("cell/RECOVERY")).unwrap();
    let head = std::fs::read(root.join("cell/HEAD")).unwrap();
    let fence = std::fs::read(root.join("cell/FENCE")).unwrap();
    let error = recover(&root, &OccurrenceId::new("different-occurrence").unwrap()).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
    assert_eq!(std::fs::read(root.join("cell/RECOVERY")).unwrap(), marker);
    assert_eq!(std::fs::read(root.join("cell/HEAD")).unwrap(), head);
    assert_eq!(std::fs::read(root.join("cell/FENCE")).unwrap(), fence);

    let mut forged: Value = serde_json::from_slice(&marker).unwrap();
    forged["occurrence"] = json!("unrelated-occurrence");
    let forged =
        fquarry_wire::canonical::to_jcs_bytes(&forged, fquarry_runtime::intake::INPUT_BUDGET)
            .unwrap();
    std::fs::write(root.join("cell/RECOVERY"), &forged).unwrap();
    let error = recover(&root, &request.identity.occurrence).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
    assert_eq!(std::fs::read(root.join("cell/RECOVERY")).unwrap(), forged);
    assert_eq!(std::fs::read(root.join("cell/HEAD")).unwrap(), head);
    assert_eq!(std::fs::read(root.join("cell/FENCE")).unwrap(), fence);
    assert_eq!(
        status(&root, &request.identity.occurrence)
            .unwrap_err()
            .exit_code(),
        9
    );
}

#[test]
fn changed_payload_conflicts_and_consumed_occurrence_stays_bound() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let reserve = provision(&root, scenario_example());
    let original = execute(&root, &reserve).unwrap();
    let mut value = serde_json::to_value(&reserve).unwrap();
    value["operation"]["Reserve"]["amounts"]["stock"] = json!("59");
    let changed = decode_request(&serde_json::to_vec(&value).unwrap()).unwrap();
    let error = execute(&root, &changed).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
    let current = status(&root, &reserve.identity.occurrence).unwrap();
    assert_eq!(current.data["head"], original.data["head"]);
    assert_eq!(current.data["balances"], original.data["balances"]);
}

#[test]
fn durable_capacity_refusal_does_not_consume_resources_or_business_transition() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let mut scenario = scenario_example();
    scenario["resources"][0]["authority_ceiling"] = json!("50");
    let request = provision(&root, scenario);
    let refused = execute(&root, &request).unwrap();
    assert_eq!(refused.disposition, Some(FrameDisposition::Refused));
    assert!(!refused.committed);
    assert_eq!(refused.data["effect_state"], Value::Null);
    balance(&refused.data, "stock", "100", "0", "100");
    assert_eq!(
        status(&root, &request.identity.occurrence)
            .unwrap()
            .disposition,
        Some(FrameDisposition::Refused)
    );
    let mut value = serde_json::to_value(&request).unwrap();
    value["identity"]["occurrence"] = json!("smaller-attempt");
    value["operation"]["Reserve"]["amounts"]["stock"] = json!("40");
    let smaller = decode_request(&serde_json::to_vec(&value).unwrap()).unwrap();
    let admitted = execute(&root, &smaller).unwrap();
    assert!(admitted.committed);
    balance(&admitted.data, "stock", "100", "40", "60");
    let original = status(&root, &request.identity.occurrence).unwrap();
    assert_eq!(original.disposition, Some(FrameDisposition::Refused));
    assert!(!original.committed);
    assert_eq!(original.data["receipt"], refused.data["receipt"]);
    assert_eq!(original.data["effect_state"], admitted.data["effect_state"]);
    assert_eq!(original.data["head"], admitted.data["head"]);
}

#[test]
fn obligations_and_revocation_are_resolved_from_owner_state() {
    let dir = tempdir().unwrap();
    let held = dir.path().join("held");
    let mut scenario = scenario_example();
    scenario["permit_enforcement"] = json!("ActiveHold");
    let request = provision(&held, scenario);
    let error = execute(&held, &request).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-305", 7));
    let result = status(&held, &request.identity.occurrence).unwrap();
    assert_eq!(result.data["head"], Value::Null);
    assert_eq!(result.data["status"], "AbsentAtHead");

    let revoked = dir.path().join("revoked");
    let mut scenario = scenario_example();
    scenario["mandate_revoked"] = json!(true);
    let request = provision(&revoked, scenario);
    assert_eq!(execute(&revoked, &request).unwrap_err().exit_code(), 7);
    assert_eq!(
        status(&revoked, &request.identity.occurrence)
            .unwrap_err()
            .exit_code(),
        7
    );
    assert_eq!(
        status(&revoked, &OccurrenceId::new("absent").unwrap())
            .unwrap_err()
            .exit_code(),
        7
    );
    assert_eq!(
        recover(&revoked, &request.identity.occurrence)
            .unwrap_err()
            .exit_code(),
        7
    );
}

#[test]
fn cell_overview_discovers_original_receipts_and_exact_remaining_authority() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("company");
    let request = provision(&root, scenario_example());
    let empty = overview(&root).unwrap();
    assert!(!empty.recovery_required);
    assert!(empty.next_occurrence.is_none());
    assert!(empty.data["committed_head"].is_null());
    assert_eq!(empty.data["recorded_occurrences"], "0");
    assert_eq!(empty.data["pending_effect_count"], "0");
    balance(&empty.data, "stock", "100", "0", "100");
    assert_eq!(empty.data["balances"]["stock"]["authority_used"], "0");
    assert_eq!(
        empty.data["balances"]["stock"]["authority_remaining"],
        "100"
    );

    execute(&root, &request).unwrap();
    let mut alias = request.clone();
    alias.identity.occurrence = OccurrenceId::new("reserve-alias").unwrap();
    execute(&root, &alias).unwrap();
    let reserved = overview(&root).unwrap();
    assert_eq!(
        reserved.next_occurrence,
        Some(request.identity.occurrence.clone())
    );
    assert_eq!(reserved.data["recorded_occurrences"], "2");
    assert_eq!(reserved.data["recorded_effects"], "1");
    assert_eq!(reserved.data["pending_effect_count"], "1");
    assert_eq!(
        reserved.data["pending_effects"][0]["occurrence"],
        "reserve-1"
    );
    assert_eq!(
        reserved.data["pending_effects"][0]["remaining"],
        amounts("60", "45", "8")
    );
    balance(&reserved.data, "stock", "100", "60", "40");
    assert_eq!(reserved.data["balances"]["stock"]["authority_used"], "60");
    assert_eq!(
        reserved.data["balances"]["stock"]["authority_remaining"],
        "40"
    );

    let ticket = transition(
        &request,
        "ticket-1",
        "ticket-1",
        Some("reserve-1"),
        "Fulfilled",
        json!({"Fulfil":{"amounts":amounts("20", "15", "3")}}),
    );
    execute(&root, &ticket).unwrap();
    let partial = overview(&root).unwrap();
    balance(&partial.data, "stock", "80", "40", "40");
    assert_eq!(partial.data["balances"]["stock"]["authority_used"], "60");
    assert_eq!(
        partial.data["pending_effects"][0]["remaining"],
        amounts("40", "30", "5")
    );

    let release = transition(
        &request,
        "release-1",
        "release-1",
        Some("reserve-1"),
        "Released",
        json!({"Release":{"amounts":amounts("40", "30", "5")}}),
    );
    let released = execute(&root, &release).unwrap();
    let controls = ["HEAD", "FENCE", "CONTEXT"].map(|name| {
        let path = root.join("cell").join(name);
        (path.clone(), std::fs::read(path).unwrap())
    });
    let completed = overview(&root).unwrap();
    assert_eq!(completed.next_occurrence, Some(release.identity.occurrence));
    assert_eq!(completed.data["committed_head"], released.data["head"]);
    assert_eq!(completed.data["recorded_occurrences"], "4");
    assert_eq!(completed.data["recorded_effects"], "1");
    assert_eq!(completed.data["pending_effect_count"], "0");
    assert_eq!(completed.data["pending_effects"], json!([]));
    balance(&completed.data, "stock", "80", "0", "80");
    assert_eq!(completed.data["balances"]["stock"]["authority_used"], "20");
    assert_eq!(
        completed.data["balances"]["stock"]["authority_remaining"],
        "80"
    );
    for (path, bytes) in controls {
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn cell_overview_withholds_unknown_quantities_until_original_recovery() {
    for select_old in [true, false] {
        let directory = tempdir().unwrap();
        let root = directory.path().join("company");
        let request = provision(&root, scenario_example());
        let old = std::fs::read(root.join("cell/HEAD")).unwrap();
        execute(&root, &request).unwrap();
        pending_publication(&root, &old, &request, select_old);
        let controls = ["HEAD", "FENCE", "RECOVERY"].map(|name| {
            let path = root.join("cell").join(name);
            (path.clone(), std::fs::read(path).unwrap())
        });
        let unknown = overview(&root).unwrap();
        assert!(unknown.recovery_required);
        assert_eq!(
            unknown.next_occurrence,
            Some(request.identity.occurrence.clone())
        );
        assert_eq!(unknown.data["read_state"], "RecoveryRequired");
        assert_eq!(
            unknown.data["recovery_identity_binding"],
            "ControlMarkerRequiresRecoveryValidation"
        );
        for field in [
            "committed_head",
            "balances",
            "pending_effects",
            "recorded_occurrences",
        ] {
            assert!(unknown.data[field].is_null(), "{field}");
        }
        for (path, bytes) in controls {
            assert_eq!(std::fs::read(path).unwrap(), bytes);
        }
        recover(&root, &request.identity.occurrence).unwrap();
        let resolved = overview(&root).unwrap();
        assert!(!resolved.recovery_required);
        assert_eq!(
            resolved.data["recorded_occurrences"],
            if select_old { "0" } else { "1" }
        );
        assert_eq!(
            resolved.data["balances"]["stock"]["free"],
            if select_old { "100" } else { "40" }
        );
    }
}

#[test]
fn cell_overview_holds_remain_readable_and_revocation_precedes_control_disclosure() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("company");
    let request = provision(&root, scenario_example());
    execute(&root, &request).unwrap();

    // An independently provisioned control supplies the current modeled hold
    // over the same resource scope. This test adds no production update route.
    let held = directory.path().join("held-control");
    let mut scenario = scenario_example();
    scenario["permit_enforcement"] = json!("ActiveHold");
    provision(&held, scenario);
    std::fs::copy(held.join("SCENARIO.json"), root.join("SCENARIO.json")).unwrap();
    let visible = overview(&root).unwrap();
    assert_eq!(visible.data["modeled_obligations"]["hold"], "Held");
    assert_eq!(visible.data["pending_effect_count"], "1");
    assert_eq!(
        visible.next_occurrence,
        Some(request.identity.occurrence.clone())
    );

    let revoked = directory.path().join("revoked");
    let mut scenario = scenario_example();
    scenario["mandate_revoked"] = json!(true);
    provision(&revoked, scenario);
    let clean_error = overview(&revoked).unwrap_err();
    std::fs::write(
        revoked.join("cell/RECOVERY"),
        b"private-original-occurrence",
    )
    .unwrap();
    std::fs::write(revoked.join("cell/HEAD"), b"corrupt private head").unwrap();
    let hidden_error = overview(&revoked).unwrap_err();
    assert_eq!(
        (hidden_error.code(), hidden_error.exit_code()),
        ("FQUARRY-REF-307", 7)
    );
    assert_eq!(hidden_error.to_string(), clean_error.to_string());
    assert!(!hidden_error.to_string().contains("private"));
    assert_eq!(
        std::fs::read(revoked.join("cell/RECOVERY")).unwrap(),
        b"private-original-occurrence"
    );
}

#[test]
fn cell_overview_bounds_discovery_without_losing_the_denominator() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("company");
    let original = provision(&root, scenario_example());
    for index in 0..33 {
        let mut value = serde_json::to_value(&original).unwrap();
        let identity = format!("reservation-{index:02}");
        value["identity"]["occurrence"] = json!(identity);
        value["identity"]["effect"] = json!(identity);
        value["identity"]["transition"] = json!(identity);
        value["operation"] = json!({"Reserve":{"amounts":amounts("1", "0", "0")}});
        let request = decode_request(&serde_json::to_vec(&value).unwrap()).unwrap();
        execute(&root, &request).unwrap();
    }
    let result = overview(&root).unwrap();
    assert_eq!(result.data["recorded_occurrences"], "33");
    assert_eq!(result.data["recorded_effects"], "33");
    assert_eq!(result.data["pending_effect_count"], "33");
    assert_eq!(result.data["pending_effects"].as_array().unwrap().len(), 32);
    assert_eq!(result.data["omitted_pending_effects"], "1");
    assert_eq!(result.next_occurrence.unwrap().as_str(), "reservation-00");
    balance(&result.data, "stock", "100", "33", "67");
}

#[test]
fn zero_host_deadline_does_not_publish_or_change_scenario_time() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let error =
        execute_with_control(&root, &request, ExecutionControl::new(Duration::ZERO)).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
    let result = status(&root, &request.identity.occurrence).unwrap();
    assert_eq!(result.data["head"], Value::Null);
    assert_eq!(result.data["at"], "100");
    assert!(execute(&root, &request).unwrap().committed);
}

#[test]
fn cancelled_retry_recovers_a_recorded_occurrence_instead_of_claiming_absence() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let committed = execute(&root, &request).unwrap();
    let recovered =
        execute_with_control(&root, &request, ExecutionControl::new(Duration::ZERO)).unwrap();
    assert_eq!(recovered.data["append_kind"], "ExactRetry");
    assert_eq!(recovered.data["appended_frames"], "0");
    assert_eq!(recovered.data["receipt"], committed.data["receipt"]);
    assert_eq!(recovered.data["head"], committed.data["head"]);
    let mut altered = serde_json::to_value(&request).unwrap();
    altered["operation"]["Reserve"]["amounts"]["stock"] = json!("59");
    let altered = decode_request(&serde_json::to_vec(&altered).unwrap()).unwrap();
    let error =
        execute_with_control(&root, &altered, ExecutionControl::new(Duration::ZERO)).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
}

#[test]
fn provisioning_never_overwrites_a_root_and_status_never_initializes_one() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let bytes = serde_json::to_vec(&scenario_example()).unwrap();
    provision_synthetic(&root, &bytes).unwrap();
    let original = std::fs::read(root.join("SCENARIO.json")).unwrap();
    assert_eq!(
        provision_synthetic(&root, &bytes).unwrap_err().exit_code(),
        6
    );
    assert_eq!(std::fs::read(root.join("SCENARIO.json")).unwrap(), original);
    let missing = dir.path().join("does-not-exist");
    assert_eq!(
        status(&missing, &OccurrenceId::new("absent").unwrap())
            .unwrap_err()
            .exit_code(),
        5
    );
    assert!(!missing.exists());
    assert_eq!(
        recover(&missing, &OccurrenceId::new("absent").unwrap())
            .unwrap_err()
            .exit_code(),
        5
    );
    assert!(!missing.exists());
    std::fs::rename(root.join("cell"), root.join("cell.saved")).unwrap();
    assert_eq!(
        recover(&root, &OccurrenceId::new("absent").unwrap())
            .unwrap_err()
            .exit_code(),
        5
    );
    assert!(!root.join("cell").exists());
    assert!(root.join("cell.saved/HEAD").exists());
}

#[test]
fn strict_request_binding_rejects_foreign_world_time_digest_and_injected_grants() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let original = serde_json::to_value(&request).unwrap();
    for (field, value) in [
        ("world", json!({"Replay":"cut"})),
        ("synthetic", json!(false)),
        ("authority", json!({"granted":true})),
        ("at", json!(100)),
    ] {
        let mut altered = original.clone();
        altered[field] = value;
        assert!(decode_request(&serde_json::to_vec(&altered).unwrap()).is_err());
    }
    for (field, value, code) in [
        (
            "world",
            json!({"Sim":["different-run","synthetic-world"]}),
            "FQUARRY-REF-301",
        ),
        ("at", json!("99"), "FQUARRY-REF-302"),
        ("scenario_digest", json!("0".repeat(64)), "FQUARRY-REF-302"),
    ] {
        let mut altered = original.clone();
        altered[field] = value;
        let altered = decode_request(&serde_json::to_vec(&altered).unwrap()).unwrap();
        assert_eq!(execute(&root, &altered).unwrap_err().code(), code);
    }
    assert_eq!(
        status(&root, &request.identity.occurrence).unwrap().data["head"],
        Value::Null
    );
}

#[test]
fn modified_scenario_bytes_cannot_supply_a_new_opening() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root, scenario_example());
    let path = root.join("SCENARIO.json");
    let original = std::fs::read(&path).unwrap();
    let mut disk: Value = serde_json::from_slice(&original).unwrap();
    disk["scenario"]["resources"][0]["opening"] = json!("1000000");
    let bytes = fquarry_wire::canonical::to_jcs_bytes(&disk, fquarry_runtime::intake::INPUT_BUDGET)
        .unwrap();
    std::fs::write(&path, bytes).unwrap();
    let error = execute(&root, &request).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// The answer to a reservation is lost, and in some cases its publication also stopped on the old or on the new
    /// head and was recovered. However often the same request comes again, there is one frame, one head and one debit.
    #[test]
    fn every_number_of_retries_leaves_one_effect_one_head_and_one_debit(
        stock in 1_u64..=100,
        slots in 1_u64..=80,
        headroom in 1_u64..=12,
        stopped_on_old_head in proptest::option::of(any::<bool>()),
        retries in 1_usize..=16,
    ) {
        let dir = tempdir().unwrap();
        let root = dir.path().join("scenario");
        let example = provision(&root, scenario_example());
        let request = transition(
            &example,
            "reserve-1",
            "reserve-1",
            None,
            "Reserved",
            json!({"Reserve":{"amounts":amounts(
                &stock.to_string(), &slots.to_string(), &headroom.to_string())}}),
        );
        let old_head = std::fs::read(root.join("cell/HEAD")).unwrap();
        let lost = execute_and_deliver(&root, &request, |_| {
            Err(io::Error::new(io::ErrorKind::BrokenPipe, "response channel closed"))
        })
        .unwrap_err();
        prop_assert_eq!((lost.code(), lost.exit_code()), ("FQUARRY-REF-310", 9));

        let recorded = status(&root, &request.identity.occurrence).unwrap();
        prop_assert!(recorded.committed);
        if let Some(select_old) = stopped_on_old_head {
            pending_publication(&root, &old_head, &request, select_old);
            let recovered = recover(&root, &request.identity.occurrence).unwrap();
            let kept = if select_old { &Value::Null } else { &recorded.data["head"] };
            prop_assert_eq!(&recovered.data["head"], kept);
        }

        // On the old head the effect never happened, so the first retry is the one that commits it.
        let first = execute(&root, &request).unwrap();
        let commits = stopped_on_old_head == Some(true);
        prop_assert_eq!(&first.data["appended_frames"], if commits { "1" } else { "0" });
        if !commits {
            prop_assert_eq!(&first.data["head"], &recorded.data["head"]);
            prop_assert_eq!(&first.data["receipt"], &recorded.data["receipt"]);
        }
        for _ in 1..retries {
            let retry = execute(&root, &request).unwrap();
            prop_assert_eq!(&retry.data["append_kind"], "ExactRetry");
            prop_assert_eq!(&retry.data["appended_frames"], "0");
            prop_assert_eq!(&retry.data["head"], &first.data["head"]);
            prop_assert_eq!(&retry.data["receipt"], &first.data["receipt"]);
        }

        let last = status(&root, &request.identity.occurrence).unwrap();
        prop_assert_eq!(&last.data["head"], &first.data["head"]);
        prop_assert_eq!(&last.data["head"]["sequence"], "0");
        for (axis, opening, taken) in
            [("stock", 100, stock), ("slots", 80, slots), ("headroom", 12, headroom)]
        {
            let [all, reserved, free] =
                [opening, taken, opening - taken].map(|amount| amount.to_string());
            balance(&last.data, axis, &all, &reserved, &free);
        }
    }
}
