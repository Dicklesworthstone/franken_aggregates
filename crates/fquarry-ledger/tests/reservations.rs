//! Hand-derived resource/lifecycle controls for BD-049.01 (§33.9).
//! These are pure producer checks; they establish no mandate or durability gate.

use std::collections::BTreeMap;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, SimRunId,
    SimWorldId, SupportId, UnitId,
};
use fquarry_core::time::HalfOpenInterval;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::JournalContext;
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationError, ReservationLimits, ReservationOperation, ReservationScope,
    ReservationState, ResourceAmounts, ResourceBalance, ResourceSpec,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn context() -> JournalContext {
    JournalContext::new(
        "company:fixture",
        SimRunId::new("run:fixture").unwrap(),
        SimWorldId::new("world:fixture").unwrap(),
        EvidenceCutId::new("cut:fixture").unwrap(),
    )
    .unwrap()
}

fn scope() -> ReservationScope {
    ReservationScope {
        asset: EntityId::new("asset:fixture").unwrap(),
        support: SupportId::new("support:fixture").unwrap(),
        interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
    }
}

fn spec(id: &str, opening: u128) -> ResourceSpec {
    let (unit, quantum) = match id {
        "stock" => ("dry-short-ton", "quantum:one-dry-short-ton@1"),
        "slots" => ("minute", "quantum:one-loading-minute@1"),
        "headroom" => ("cubic-meter", "quantum:one-headroom-cubic-meter@1"),
        _ => ("fixture-unit", "quantum:fixture@1"),
    };
    ResourceSpec::new(id, UnitId::new(unit).unwrap(), quantum, opening).unwrap()
}

fn config() -> ReservationConfig {
    ReservationConfig::new(
        context(),
        scope(),
        vec![spec("stock", 100), spec("slots", 80), spec("headroom", 12)],
    )
    .unwrap()
}

fn amounts(stock: u128, slots: u128, headroom: u128) -> ResourceAmounts {
    BTreeMap::from([
        ("stock".into(), ExactU128(stock)),
        ("slots".into(), ExactU128(slots)),
        ("headroom".into(), ExactU128(headroom)),
    ])
}

fn identity(
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
) -> EffectIdentity {
    EffectIdentity {
        occurrence: OccurrenceId::new(&format!("attempt:{transition}")).unwrap(),
        effect: DomainEffectKey::new(effect).unwrap(),
        transition: EffectTransitionKey::new(transition).unwrap(),
        phase,
        predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
    }
}

fn request(
    config: &ReservationConfig,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> EffectRequest {
    config
        .request(
            identity(effect, transition, phase, predecessor),
            PosixNanos(20),
            operation,
            DecodeBudget::standard(),
        )
        .unwrap()
}

fn reserve(config: &ReservationConfig, effect: &str, amount: ResourceAmounts) -> EffectRequest {
    request(
        config,
        effect,
        &format!("lease:{effect}"),
        EffectPhase::Reserved,
        None,
        ReservationOperation::Reserve { amounts: amount },
    )
}

fn fulfil(config: &ReservationConfig, ticket: &str, amount: ResourceAmounts) -> EffectRequest {
    request(
        config,
        "shipment:A",
        ticket,
        EffectPhase::Fulfilled,
        Some("lease:shipment:A"),
        ReservationOperation::Fulfil { amounts: amount },
    )
}

fn correct(
    config: &ReservationConfig,
    ticket: &str,
    revision: &str,
    predecessor: &str,
    amount: ResourceAmounts,
) -> EffectRequest {
    request(
        config,
        "shipment:A",
        revision,
        EffectPhase::Corrected,
        Some(predecessor),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new(ticket).unwrap(),
            amounts: amount,
        },
    )
}

fn release(config: &ReservationConfig, event: &str, amount: ResourceAmounts) -> EffectRequest {
    request(
        config,
        "shipment:A",
        event,
        EffectPhase::Released,
        Some("lease:shipment:A"),
        ReservationOperation::Release { amounts: amount },
    )
}

fn apply(state: &mut ReservationState, request: &EffectRequest) -> FrameDisposition {
    state.apply_new(request, DecodeBudget::standard()).unwrap()
}

fn balance(state: &ReservationState, id: &str, physical: u128, reserved: u128, free: u128) {
    assert_eq!(
        state.balance(id),
        Some(ResourceBalance {
            physical,
            reserved,
            free
        })
    );
}

fn refused_unchanged(state: &mut ReservationState, request: &EffectRequest, code: &str) {
    let before = state.clone();
    let error = state
        .apply_new(request, DecodeBudget::standard())
        .unwrap_err();
    assert_eq!(error.code(), code, "{error}");
    assert_eq!(*state, before);
}

#[test]
fn partial_shipments_correction_and_discharge_preserve_the_unsatisfied_promise() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    let effect = DomainEffectKey::new("shipment:A").unwrap();
    assert!(state.effect_state(&effect).is_none());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    balance(&state, "stock", 100, 60, 40);
    apply(&mut state, &fulfil(&config, "ticket:1", amounts(20, 15, 2)));
    balance(&state, "stock", 80, 40, 40);
    let partial = state.effect_state(&effect).unwrap();
    assert_eq!(partial.reservation_transition.as_str(), "lease:shipment:A");
    assert_eq!(partial.reserved_at, PosixNanos(20));
    assert_eq!(partial.remaining, &amounts(40, 30, 6));
    assert_eq!(partial.released, &amounts(0, 0, 0));
    assert_eq!(partial.tickets.len(), 1);
    apply(&mut state, &fulfil(&config, "ticket:2", amounts(40, 30, 6)));
    balance(&state, "stock", 40, 0, 40);
    let correction = correct(
        &config,
        "ticket:2",
        "ticket:2@2",
        "ticket:2",
        amounts(35, 25, 5),
    );
    assert_eq!(
        apply(&mut state, &correction),
        FrameDisposition::Compensated
    );
    // DERIVATION: physical 100-(20+35)=45; promise 60-(20+35)=5; free 45-5=40.
    balance(&state, "stock", 45, 5, 40);
    balance(&state, "slots", 40, 5, 35);
    balance(&state, "headroom", 5, 1, 4);
    assert_eq!(state.outstanding(&effect, "stock"), Some(5));
    assert_eq!(
        state
            .ticket(&effect, &EffectTransitionKey::new("ticket:2").unwrap())
            .unwrap()
            .revision()
            .as_str(),
        "ticket:2@2"
    );
    apply(
        &mut state,
        &release(&config, "discharge:1", amounts(5, 5, 1)),
    );
    balance(&state, "stock", 45, 0, 45);
    balance(&state, "slots", 40, 0, 40);
    balance(&state, "headroom", 5, 0, 5);
    assert_eq!(state.ticket_count(), 2);
    assert_eq!(state.reservation_count(), 1);
    // A receipt for the original reservation can expose the current ticket
    // revision and discharged remainder without presenting the old amounts as live.
    assert_eq!(
        serde_json::to_value(state.effect_state(&effect).unwrap()).unwrap(),
        serde_json::json!({
            "effect":"shipment:A", "reservation_transition":"lease:shipment:A", "reserved_at":"20",
            "remaining":{"stock":"0","slots":"0","headroom":"0"},
            "released":{"stock":"5","slots":"5","headroom":"1"},
            "tickets":{
                "ticket:1":{"revision":"ticket:1","at":"20",
                    "amounts":{"stock":"20","slots":"15","headroom":"2"}},
                "ticket:2":{"revision":"ticket:2@2","at":"20",
                    "amounts":{"stock":"35","slots":"25","headroom":"5"}}
            }
        }),
    );
    assert!(
        state
            .effect_state(&DomainEffectKey::new("shipment:unseen").unwrap())
            .is_none()
    );
}

#[test]
fn joint_admission_refuses_overflow_but_accepts_a_feasible_complement() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    // Each request fits the opening independently. Together they require 120/90/16.
    refused_unchanged(
        &mut state,
        &reserve(&config, "shipment:B", amounts(60, 45, 8)),
        "FQUARRY-REF-304",
    );
    apply(
        &mut state,
        &reserve(&config, "shipment:C", amounts(40, 35, 4)),
    );
    balance(&state, "stock", 100, 100, 0);
    balance(&state, "slots", 80, 80, 0);
    balance(&state, "headroom", 12, 12, 0);
}

#[test]
fn every_resource_axis_can_refuse_without_applying_earlier_axes() {
    let config = config();
    for excessive in [amounts(101, 1, 1), amounts(1, 81, 1), amounts(1, 1, 13)] {
        let mut state = ReservationState::new(&config, ReservationLimits::default());
        refused_unchanged(
            &mut state,
            &reserve(&config, "shipment:A", excessive),
            "FQUARRY-REF-304",
        );
        assert_eq!(state.reservation_count(), 0);
    }
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    for excessive in [amounts(61, 1, 1), amounts(1, 46, 1), amounts(1, 1, 9)] {
        refused_unchanged(
            &mut state,
            &fulfil(&config, "ticket:bad", excessive),
            "FQUARRY-REF-304",
        );
    }
    assert_eq!(state.ticket_count(), 0);
}

#[test]
fn ticket_reuse_and_a_second_reservation_do_not_consume_again() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    let ticket = fulfil(&config, "ticket:1", amounts(20, 8, 2));
    apply(&mut state, &ticket);
    refused_unchanged(&mut state, &ticket, "FQUARRY-REF-304");
    balance(&state, "stock", 80, 40, 40);
    let repeated = request(
        &config,
        "shipment:A",
        "another-lease",
        EffectPhase::Reserved,
        None,
        ReservationOperation::Reserve {
            amounts: amounts(1, 1, 1),
        },
    );
    refused_unchanged(&mut state, &repeated, "FQUARRY-REF-304");
}

#[test]
fn corrections_require_the_current_revision_and_fit_every_residual() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    apply(&mut state, &fulfil(&config, "ticket:1", amounts(20, 8, 2)));
    apply(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@2",
            "ticket:1",
            amounts(15, 7, 1),
        ),
    );
    balance(&state, "stock", 85, 45, 40);
    refused_unchanged(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@3",
            "ticket:1",
            amounts(10, 6, 1),
        ),
        "FQUARRY-REF-231",
    );
    refused_unchanged(
        &mut state,
        &correct(
            &config,
            "ticket:missing",
            "ticket:missing@2",
            "ticket:1@2",
            amounts(10, 6, 1),
        ),
        "FQUARRY-REF-231",
    );
    refused_unchanged(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@3",
            "ticket:1@2",
            amounts(61, 8, 2),
        ),
        "FQUARRY-REF-304",
    );
    refused_unchanged(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@3",
            "ticket:1@2",
            amounts(15, 7, 1),
        ),
        "FQUARRY-REF-304",
    );
    apply(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@3",
            "ticket:1@2",
            amounts(25, 9, 3),
        ),
    );
    balance(&state, "stock", 75, 35, 40);
}

#[test]
fn release_discharges_only_the_unfulfilled_promise_and_never_resurrects_it() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    apply(&mut state, &fulfil(&config, "ticket:1", amounts(20, 15, 2)));
    refused_unchanged(
        &mut state,
        &release(&config, "release:bad", amounts(41, 1, 1)),
        "FQUARRY-REF-304",
    );
    apply(
        &mut state,
        &release(&config, "release:partial", amounts(10, 10, 2)),
    );
    balance(&state, "stock", 80, 30, 50);
    apply(&mut state, &fulfil(&config, "ticket:2", amounts(30, 20, 4)));
    balance(&state, "stock", 50, 0, 50);
    refused_unchanged(
        &mut state,
        &fulfil(&config, "ticket:3", amounts(1, 0, 0)),
        "FQUARRY-REF-304",
    );
    refused_unchanged(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@2",
            "ticket:1",
            amounts(15, 10, 1),
        ),
        "FQUARRY-REF-304",
    );
    refused_unchanged(
        &mut state,
        &request(
            &config,
            "shipment:A",
            "lease:new",
            EffectPhase::Reserved,
            None,
            ReservationOperation::Reserve {
                amounts: amounts(1, 0, 0),
            },
        ),
        "FQUARRY-REF-304",
    );
    assert_eq!(state.reservation_count(), 1);
    assert_eq!(state.ticket_count(), 2);
}

#[test]
fn a_foreign_or_missing_reservation_cannot_fulfil_or_release() {
    let config = config();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    refused_unchanged(
        &mut state,
        &fulfil(&config, "ticket:1", amounts(1, 1, 1)),
        "FQUARRY-REF-304",
    );
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    let foreign = request(
        &config,
        "shipment:A",
        "ticket:foreign",
        EffectPhase::Fulfilled,
        Some("lease:shipment:B"),
        ReservationOperation::Fulfil {
            amounts: amounts(1, 1, 1),
        },
    );
    refused_unchanged(&mut state, &foreign, "FQUARRY-REF-231");
    let foreign = request(
        &config,
        "shipment:A",
        "release:foreign",
        EffectPhase::Released,
        Some("lease:shipment:B"),
        ReservationOperation::Release {
            amounts: amounts(1, 1, 1),
        },
    );
    refused_unchanged(&mut state, &foreign, "FQUARRY-REF-231");
}

#[test]
fn state_limits_do_not_evict_effects_or_partially_apply_tickets() {
    let config = config();
    let mut state = ReservationState::new(
        &config,
        ReservationLimits {
            max_effects: 1,
            max_tickets: 1,
        },
    );
    apply(
        &mut state,
        &reserve(&config, "shipment:A", amounts(60, 45, 8)),
    );
    refused_unchanged(
        &mut state,
        &reserve(&config, "shipment:B", amounts(1, 1, 1)),
        "FQUARRY-REF-236",
    );
    apply(&mut state, &fulfil(&config, "ticket:1", amounts(20, 15, 2)));
    refused_unchanged(
        &mut state,
        &fulfil(&config, "ticket:2", amounts(20, 15, 2)),
        "FQUARRY-REF-236",
    );
    apply(
        &mut state,
        &correct(
            &config,
            "ticket:1",
            "ticket:1@2",
            "ticket:1",
            amounts(15, 10, 1),
        ),
    );
    assert_eq!(state.ticket_count(), 1);
    let mut readonly = ReservationState::new(
        &config,
        ReservationLimits {
            max_effects: 0,
            max_tickets: 0,
        },
    );
    refused_unchanged(
        &mut readonly,
        &reserve(&config, "shipment:A", amounts(1, 1, 1)),
        "FQUARRY-REF-236",
    );
}

#[test]
fn exact_u128_boundary_can_be_fulfilled_voided_and_discharged_without_rounding() {
    let config =
        ReservationConfig::new(context(), scope(), vec![spec("stock", u128::MAX)]).unwrap();
    let vector = |value| BTreeMap::from([("stock".into(), ExactU128(value))]);
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    apply(
        &mut state,
        &reserve(&config, "shipment:A", vector(u128::MAX)),
    );
    apply(&mut state, &fulfil(&config, "ticket:1", vector(u128::MAX)));
    balance(&state, "stock", 0, 0, 0);
    apply(
        &mut state,
        &correct(&config, "ticket:1", "ticket:1@2", "ticket:1", vector(0)),
    );
    balance(&state, "stock", u128::MAX, u128::MAX, 0);
    apply(
        &mut state,
        &release(&config, "discharge:1", vector(u128::MAX)),
    );
    balance(&state, "stock", u128::MAX, 0, u128::MAX);
}

#[test]
fn splitting_and_reordering_distinct_tickets_preserve_the_balance() {
    let config = ReservationConfig::new(context(), scope(), vec![spec("stock", 100)]).unwrap();
    let vector = |value| BTreeMap::from([("stock".into(), ExactU128(value))]);
    // Exhaust the 59 positive integer splits of the independently fixed 60-st order.
    for first in 1..60 {
        for ordered in [[first, 60 - first], [60 - first, first]] {
            let mut state = ReservationState::new(&config, ReservationLimits::default());
            apply(&mut state, &reserve(&config, "shipment:A", vector(60)));
            apply(&mut state, &fulfil(&config, "ticket:1", vector(ordered[0])));
            apply(&mut state, &fulfil(&config, "ticket:2", vector(ordered[1])));
            balance(&state, "stock", 40, 0, 40);
        }
    }
}

#[test]
fn configuration_binding_is_order_independent_and_covers_every_opening_axis() {
    let original = config();
    let reordered = ReservationConfig::new(
        context(),
        scope(),
        vec![spec("headroom", 12), spec("slots", 80), spec("stock", 100)],
    )
    .unwrap();
    assert_eq!(original.digest(), reordered.digest());
    assert_eq!(
        original.configuration_bytes().unwrap(),
        reordered.configuration_bytes().unwrap(),
    );
    let request = reserve(&original, "shipment:A", amounts(60, 45, 8));
    let mut changed_scope = scope();
    changed_scope.asset = EntityId::new("asset:other").unwrap();
    let changed_context = JournalContext::new(
        "company:other",
        SimRunId::new("run:fixture").unwrap(),
        SimWorldId::new("world:fixture").unwrap(),
        EvidenceCutId::new("cut:fixture").unwrap(),
    )
    .unwrap();
    let changed_quantum = ResourceSpec::new(
        "stock",
        UnitId::new("dry-short-ton").unwrap(),
        "quantum:one-hundred-dry-short-tons@1",
        100,
    )
    .unwrap();
    for changed in [
        ReservationConfig::new(
            context(),
            scope(),
            vec![spec("stock", 101), spec("slots", 80), spec("headroom", 12)],
        )
        .unwrap(),
        ReservationConfig::new(
            changed_context,
            scope(),
            vec![spec("stock", 100), spec("slots", 80), spec("headroom", 12)],
        )
        .unwrap(),
        ReservationConfig::new(
            context(),
            changed_scope,
            vec![spec("stock", 100), spec("slots", 80), spec("headroom", 12)],
        )
        .unwrap(),
        ReservationConfig::new(
            context(),
            scope(),
            vec![changed_quantum, spec("slots", 80), spec("headroom", 12)],
        )
        .unwrap(),
    ] {
        assert_ne!(
            original.configuration_bytes().unwrap(),
            changed.configuration_bytes().unwrap(),
        );
        let error = changed
            .validate_request(&request, DecodeBudget::standard())
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-231", 6));
    }
}

#[test]
fn one_resource_configuration_has_an_independently_spelled_canonical_binding() {
    let config = ReservationConfig::new(context(), scope(), vec![spec("stock", 100)]).unwrap();
    let literal = br#"{"cell":"company:fixture","cut":"cut:fixture","resources":{"stock":{"id":"stock","opening":"100","quantum":"quantum:one-dry-short-ton@1","unit":"dry-short-ton"}},"schema":"fquarry.reservation-config.v1","scope":{"asset":"asset:fixture","interval":{"end":"1000","start":"0"},"support":"support:fixture"},"world":{"Sim":["run:fixture","world:fixture"]}}"#;
    assert_eq!(config.configuration_bytes().unwrap(), literal);
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.reservation-config.v1\0");
    hash.update(literal);
    assert_eq!(
        config.digest(),
        &WireDigest::parse_hex(hash.finalize().to_hex().as_str()).unwrap()
    );
}

#[test]
fn malformed_or_misbound_request_shapes_do_not_enter_the_reducer() {
    let config = config();
    let request = reserve(&config, "shipment:A", amounts(60, 45, 8));
    let base: serde_json::Value = serde_json::from_slice(request.body()).unwrap();
    let mut mutations = Vec::new();
    let mut value = base.clone();
    value["operation"]["Reserve"]["amounts"]["stock"] = serde_json::json!(60);
    mutations.push(value);
    let mut value = base.clone();
    value["operation"]["Reserve"]["amounts"]["stock"] = serde_json::json!("-1");
    mutations.push(value);
    let mut value = base.clone();
    value["operation"]["Reserve"]["amounts"]
        .as_object_mut()
        .unwrap()
        .remove("slots");
    mutations.push(value);
    let mut value = base.clone();
    value["operation"]["Reserve"]["extra"] = serde_json::json!(true);
    mutations.push(value);
    let mut value = base.clone();
    value["event"] = serde_json::json!("different-event");
    mutations.push(value);
    let mut value = base.clone();
    value["schema"] = serde_json::json!("other.v1");
    mutations.push(value);
    for value in mutations {
        let malformed = EffectRequest::new(
            request.identity().clone(),
            &serde_json::to_vec(&value).unwrap(),
            DecodeBudget::standard(),
        )
        .unwrap();
        let mut state = ReservationState::new(&config, ReservationLimits::default());
        refused_unchanged(&mut state, &malformed, "FQUARRY-REF-232");
    }
    let mut outside = base;
    outside["at"] = serde_json::json!("1000");
    let outside = EffectRequest::new(
        request.identity().clone(),
        &serde_json::to_vec(&outside).unwrap(),
        DecodeBudget::standard(),
    )
    .unwrap();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    refused_unchanged(&mut state, &outside, "FQUARRY-REF-231");
    let too_small = DecodeBudget::new(request.body().len() - 1, 1024 * 1024, 32, 1024);
    assert_eq!(
        config
            .validate_request(&request, too_small)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-236"
    );
}

#[test]
fn phase_predecessor_reference_and_configuration_limits_are_checked() {
    let config = config();
    let op = ReservationOperation::Reserve {
        amounts: amounts(60, 45, 8),
    };
    let invalid_phase = config
        .request(
            identity("shipment:A", "lease:1", EffectPhase::Settled, None),
            PosixNanos(20),
            op.clone(),
            DecodeBudget::standard(),
        )
        .unwrap_err();
    assert_eq!(invalid_phase.code(), "FQUARRY-REF-232");
    let invalid_predecessor = config
        .request(
            identity(
                "shipment:A",
                "lease:1",
                EffectPhase::Reserved,
                Some("lease:prior"),
            ),
            PosixNanos(20),
            op,
            DecodeBudget::standard(),
        )
        .unwrap_err();
    assert_eq!(invalid_predecessor.code(), "FQUARRY-REF-231");
    assert!(ResourceSpec::new("", UnitId::new("unit").unwrap(), "quantum", 1).is_err());
    assert!(matches!(
        ResourceSpec::new(
            &"x".repeat(1025),
            UnitId::new("unit").unwrap(),
            "quantum",
            1
        ),
        Err(ReservationError::BudgetExceeded(_))
    ));
    assert!(ReservationConfig::new(context(), scope(), vec![]).is_err());
    assert!(
        ReservationConfig::new(context(), scope(), vec![spec("stock", 1), spec("stock", 2)])
            .is_err()
    );
    assert!(
        ReservationConfig::new(
            context(),
            scope(),
            (0..65).map(|i| spec(&format!("resource:{i}"), 1)).collect()
        )
        .is_err()
    );
}

#[test]
fn zero_vector_refusal_remains_a_structurally_valid_record_for_replay() {
    let config = config();
    let request = reserve(&config, "shipment:A", amounts(0, 0, 0));
    config
        .validate_request(&request, DecodeBudget::standard())
        .unwrap();
    let mut state = ReservationState::new(&config, ReservationLimits::default());
    let before = state.clone();
    let error = state
        .apply_new(&request, DecodeBudget::standard())
        .unwrap_err();
    assert!(error.is_resource_unavailable());
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-304", 6));
    assert_eq!(state, before);
    // A journal retains the Refused request but never applies its resource delta.
    config
        .validate_request(&request, DecodeBudget::standard())
        .unwrap();
    assert_eq!(state.reservation_count(), 0);
}
