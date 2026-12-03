//! Independent protocol and hand-calculated resource controls, with no producer
//! reducer, ledger decoder or candidate-generated expected balance.

use fquarry_verify::gates::bundle::PrincipalId;
use fquarry_verify::gates::trust_root::{TRUST_ROOT_SCHEMA_V1, TrustRoot};
use fquarry_verify::journal_replay::{
    JournalReplayError, JournalReplayExpectation, REPLAY_BUDGET, ReplayDisposition,
    verify_journal_replay,
};
use fquarry_verify::resource_replay::{
    ResourceConfiguration, ResourceReplayReport, decode_resource_configuration,
    verify_resource_replay,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde_json::{Value, json};

fn canonical(value: &impl serde::Serialize) -> Vec<u8> {
    to_jcs_bytes(value, REPLAY_BUDGET).unwrap()
}
fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn configuration() -> Value {
    json!({
        "schema":"fquarry.reservation-config.v1",
        "cell":"synthetic-company","world":{"Sim":["run:resources","world:resources"]},
        "cut":"cut:resources","scope":{"asset":"pile:one","support":"survey:one",
        "interval":{"start":"0","end":"1000"}},
        "resources":{
            "stock":{"id":"stock","unit":"dry-st","quantum":"one-dry-st","opening":"100"},
            "slots":{"id":"slots","unit":"load","quantum":"one-load","opening":"80"},
            "headroom":{"id":"headroom","unit":"permit-unit","quantum":"one-permit-unit","opening":"12"}
        }
    })
}

/// The pinned config digest comes from the documented preimage, not the
/// implementation under test. The actual opening is explicit synthetic input.
fn configuration_pin(configuration: &Value) -> WireDigest {
    digest(
        &[
            b"fquarry.reservation-config.v1\0".as_slice(),
            &canonical(configuration),
        ]
        .concat(),
    )
}

#[derive(Clone)]
struct Event {
    occurrence: String,
    effect: String,
    transition: String,
    phase: String,
    predecessor: Option<String>,
    semantics: Value,
    disposition: &'static str,
    alias: Option<usize>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "Independent wire fixtures keep each protocol field explicit."
)]
fn event(
    pin: &WireDigest,
    effect: &str,
    transition: &str,
    operation: &str,
    predecessor: Option<&str>,
    at: u128,
    amounts: [u128; 3],
    ticket: Option<&str>,
) -> Event {
    let phase = match operation {
        "Reserve" => "Reserved",
        "Fulfil" => "Fulfilled",
        "Correct" => "Corrected",
        "Release" => "Released",
        _ => panic!("fixture operation"),
    };
    let mut body = json!({"amounts":{"stock":amounts[0].to_string(),
        "slots":amounts[1].to_string(),"headroom":amounts[2].to_string()}});
    if let Some(ticket) = ticket {
        body["ticket"] = json!(ticket);
    }
    Event {
        occurrence: format!("occurrence:{transition}"),
        effect: effect.to_owned(),
        transition: transition.to_owned(),
        phase: phase.to_owned(),
        predecessor: predecessor.map(str::to_owned),
        semantics: json!({"schema":"fquarry.reservation-request.v1",
            "configuration":pin,"event":transition,"at":at.to_string(),
            "operation":{operation:body}}),
        disposition: if operation == "Correct" {
            "Compensated"
        } else {
            "Committed"
        },
        alias: None,
    }
}

fn lifecycle(pin: &WireDigest) -> Vec<Event> {
    vec![
        event(
            pin,
            "shipment:one",
            "reserve:one",
            "Reserve",
            None,
            10,
            [60, 8, 2],
            None,
        ),
        event(
            pin,
            "shipment:one",
            "ticket:first",
            "Fulfil",
            Some("reserve:one"),
            20,
            [20, 3, 1],
            None,
        ),
        event(
            pin,
            "shipment:one",
            "ticket:second",
            "Fulfil",
            Some("reserve:one"),
            30,
            [40, 5, 1],
            None,
        ),
        event(
            pin,
            "shipment:one",
            "correct:second",
            "Correct",
            Some("ticket:second"),
            40,
            [35, 5, 1],
            Some("ticket:second"),
        ),
        event(
            pin,
            "shipment:one",
            "release:residual",
            "Release",
            Some("reserve:one"),
            50,
            [5, 0, 0],
            None,
        ),
    ]
}

fn fingerprint(event: &Event) -> WireDigest {
    let binding = canonical(&json!({"effect":event.effect,"transition":event.transition,
        "phase":event.phase,"predecessor":event.predecessor}));
    digest(
        &[
            b"fquarry.effect-fingerprint.v1\0".as_slice(),
            &(binding.len() as u64).to_be_bytes(),
            &binding,
            &canonical(&event.semantics),
        ]
        .concat(),
    )
}

/// Independent test-only FQRY v1 framing; no producer encoder or verifier
/// decoder is called to construct a record or its expected request roster.
fn raw_frame(frame: &Value) -> Vec<u8> {
    let json = canonical(frame);
    let mut bytes = [
        b"FQRY".as_slice(),
        &[0, 1],
        &(json.len() as u64).to_be_bytes(),
        &json,
    ]
    .concat();
    let mut crc = 0xffff_ffff_u32;
    for byte in &bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320_u32.wrapping_mul(crc & 1));
        }
    }
    bytes.extend((crc ^ 0xffff_ffff).to_be_bytes());
    bytes
}

struct Fixture {
    bundle: Value,
    expected: JournalReplayExpectation,
    trust: TrustRoot,
    configuration: ResourceConfiguration,
    pin: WireDigest,
}

impl Fixture {
    fn new(configuration: &Value, events: &[Event]) -> Self {
        let pin = configuration_pin(configuration);
        let context = json!({"cell":configuration["cell"],"world":configuration["world"],
            "cut":configuration["cut"]});
        let binding = json!({"build":"a".repeat(64),"interpretation":"b".repeat(64),
            "class":"Exact","target":"x86_64-unknown-linux-gnu","synthetic":true});
        // Freeze requested occurrences/fingerprints before assembling the journal.
        let roster: Vec<Value> = events
            .iter()
            .map(|event| json!({"occurrence":event.occurrence,"fingerprint":fingerprint(event)}))
            .collect();
        let mut records = Vec::new();
        let mut receipts: Vec<Value> = Vec::new();
        let mut terminal = Value::Null;
        let mut previous = json!({"kind":"genesis"});
        for (index, event) in events.iter().enumerate() {
            let original = event
                .alias
                .map_or(Value::Null, |original| receipts[original].clone());
            let semantics = String::from_utf8(canonical(&event.semantics)).unwrap();
            let payload = canonical(
                &json!({"schema":"fquarry.journal-effect.v1","semantics":semantics,
                "original":original}),
            );
            let frame = json!({"schema":"fquarry.journal-frame.v1","cell":context["cell"],
                "world":context["world"],"cut":context["cut"],"epoch":"1",
                "sequence":index.to_string(),"previous":previous,"body":digest(&payload),
                "body_bytes":payload.len().to_string(),"disposition":event.disposition,
                "identity":{"occurrence":event.occurrence,"effect":event.effect,
                    "transition":event.transition,"phase":event.phase,"predecessor":event.predecessor}});
            let bytes = raw_frame(&frame);
            let head = digest(&bytes);
            receipts.push(
                json!({"frame":head,"sequence":index.to_string(),"disposition":event.disposition}),
            );
            records.push(json!({"frame_hex":hex(&bytes),"payload_hex":hex(&payload)}));
            terminal = json!({"head":head,"sequence":index.to_string()});
            previous = json!({"kind":"head","digest":head});
        }
        Self {
            bundle: json!({"schema":"fquarry.journal-replay.v1","context":context,
                "binding":binding,"terminal":terminal,"records":records}),
            expected: serde_json::from_value(json!({
                "schema":"fquarry.journal-replay-expectation.v1","producer":"synthetic-producer",
                "context":context,"binding":binding,"terminal":terminal,
                "roster":{"schema":"fquarry.journal-roster.v1","context":context,"occurrences":roster},
                "requested_class":"Exact","replay_target":"x86_64-unknown-linux-gnu",
                "chronology":null
            })).unwrap(),
            trust: TrustRoot {
                schema: TRUST_ROOT_SCHEMA_V1.into(), trust_root_id: "synthetic-local-root".into(),
                verifier_principal: PrincipalId::new("synthetic-verifier").unwrap(),
                external_provenance: None, trusted_principals: vec![],
                trusted_witness_keys: vec![], stages: vec![],
            },
            configuration: decode_resource_configuration(&canonical(configuration)).unwrap(),
            pin,
        }
    }
    fn verify(&self) -> Result<ResourceReplayReport, JournalReplayError> {
        verify_resource_replay(
            &canonical(&self.bundle),
            &self.expected,
            &self.trust,
            None,
            &self.configuration,
            &self.pin,
        )
    }
    fn assert_resource_refusal(&self, code: &str) {
        // An intact chain/roster is insufficient for resource validity.
        verify_journal_replay(&canonical(&self.bundle), &self.expected, &self.trust, None).unwrap();
        assert_eq!(self.verify().unwrap_err().code(), code);
    }
}

fn balances(report: &ResourceReplayReport, axis: &str) -> (u128, u128, u128) {
    let balance = &report.balances()[axis];
    (
        balance.physical.value(),
        balance.reserved.value(),
        balance.free.value(),
    )
}

#[test]
fn hand_derived_coupled_lifecycle_reconstructs_each_prefix_and_ticket_revision() {
    let config = configuration();
    let events = lifecycle(&configuration_pin(&config));
    let stock = [
        (100, 60, 40),
        (80, 40, 40),
        (40, 0, 40),
        (45, 5, 40),
        (45, 0, 45),
    ];
    let slots = [
        (80, 8, 72),
        (77, 5, 72),
        (72, 0, 72),
        (72, 0, 72),
        (72, 0, 72),
    ];
    let headroom = [
        (12, 2, 10),
        (11, 1, 10),
        (10, 0, 10),
        (10, 0, 10),
        (10, 0, 10),
    ];
    for end in 1..=events.len() {
        let fixture = Fixture::new(&config, &events[..end]);
        let before = canonical(&fixture.bundle);
        let report = fixture.verify().unwrap();
        assert_eq!(balances(&report, "stock"), stock[end - 1]);
        assert_eq!(balances(&report, "slots"), slots[end - 1]);
        assert_eq!(balances(&report, "headroom"), headroom[end - 1]);
        assert_eq!(report.configuration(), &configuration_pin(&config));
        assert_eq!(report.reservations(), 1);
        assert_eq!(
            report.open_reservations(),
            u128::from(end == 1 || end == 2 || end == 4)
        );
        assert_eq!(report.tickets(), [0, 1, 2, 2, 2][end - 1]);
        assert_eq!(
            report.journal().disposition(),
            ReplayDisposition::LocalHistorical
        );
        assert_eq!(canonical(&fixture.bundle), before);
        let wire = serde_json::to_value(report).unwrap();
        assert_eq!(wire["balances"]["stock"]["unit"], "dry-st");
        assert_eq!(wire["balances"]["stock"]["quantum"], "one-dry-st");
        assert_eq!(wire["verification_scope"], "ResourceArithmeticOnly");
        assert_eq!(wire["authority_checked"], false);
        assert_eq!(wire["holds_checked"], false);
        assert_eq!(wire["measured_opening_verified"], false);
    }
}

#[test]
fn aliases_after_discharge_and_refused_impossible_proposals_have_no_resource_effect() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let mut events = lifecycle(&pin);
    for index in [3, 0] {
        let mut retry = events[index].clone();
        retry.occurrence = format!("alias:{index}");
        retry.alias = Some(index);
        events.push(retry);
    }
    let mut denied = event(
        &pin,
        "shipment:denied",
        "reserve:denied",
        "Reserve",
        None,
        60,
        [1000, 800, 120],
        None,
    );
    denied.disposition = "Refused";
    events.push(denied);
    let mut empty = event(
        &pin,
        "shipment:empty",
        "reserve:empty",
        "Reserve",
        None,
        61,
        [0, 0, 0],
        None,
    );
    empty.disposition = "Refused";
    events.push(empty);
    events.push(event(
        &pin,
        "shipment:two",
        "reserve:two",
        "Reserve",
        None,
        62,
        [45, 0, 0],
        None,
    ));
    let report = Fixture::new(&config, &events).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (45, 45, 0));
    assert_eq!(report.reservations(), 2);
    assert_eq!(report.open_reservations(), 1);
    assert_eq!(report.tickets(), 2);
    assert_eq!(report.journal().aliases(), 2);
    assert_eq!(report.journal().original_effects(), 6);
}

#[test]
fn refused_transition_can_later_commit_a_feasible_request_without_spending_twice() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let mut denied = event(
        &pin,
        "shipment:one",
        "reserve:one",
        "Reserve",
        None,
        10,
        [101, 0, 0],
        None,
    );
    denied.occurrence = "attempt:too-large".into();
    denied.disposition = "Refused";
    let accepted = event(
        &pin,
        "shipment:one",
        "reserve:one",
        "Reserve",
        None,
        20,
        [60, 0, 0],
        None,
    );
    let report = Fixture::new(&config, &[denied, accepted]).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (100, 60, 40));
    assert_eq!(report.reservations(), 1);
    assert_eq!(report.journal().original_effects(), 1);
}

#[test]
fn intact_histories_cannot_overbook_any_axis_or_resurrect_closed_effect() {
    let config = configuration();
    let pin = configuration_pin(&config);
    for amount in [[101, 0, 0], [0, 81, 0], [0, 0, 13]] {
        let event = event(
            &pin,
            "shipment:one",
            "reserve:one",
            "Reserve",
            None,
            10,
            amount,
            None,
        );
        Fixture::new(&config, &[event]).assert_resource_refusal("FQUARRY-REF-232");
    }
    let mut events = lifecycle(&pin);
    events.truncate(1);
    events.push(event(
        &pin,
        "shipment:two",
        "reserve:two",
        "Reserve",
        None,
        11,
        [41, 0, 0],
        None,
    ));
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events.push(event(
        &pin,
        "shipment:one",
        "reserve:again",
        "Reserve",
        None,
        60,
        [5, 0, 0],
        None,
    ));
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
}

#[test]
fn intact_histories_cannot_overfulfil_overrelease_or_spend_empty_transition() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let mut events = lifecycle(&pin);
    events[2].semantics["operation"]["Fulfil"]["amounts"]["stock"] = json!("41");
    Fixture::new(&config, &events[..3]).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events[4].semantics["operation"]["Release"]["amounts"]["stock"] = json!("6");
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
    for operation in ["Reserve", "Fulfil", "Release"] {
        let (mut events, predecessor) = if operation == "Reserve" {
            (vec![], None)
        } else {
            (lifecycle(&pin)[..1].to_vec(), Some("reserve:one"))
        };
        events.push(event(
            &pin,
            "shipment:one",
            "empty:one",
            operation,
            predecessor,
            20,
            [0, 0, 0],
            None,
        ));
        Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
    }
}

#[test]
fn corrections_require_current_ticket_revision_capacity_and_no_prior_discharge() {
    let config = configuration();
    let pin = configuration_pin(&config);
    for replacement in [[41, 5, 1], [40, 5, 1]] {
        let mut events = lifecycle(&pin);
        events[3] = event(
            &pin,
            "shipment:one",
            "correct:second",
            "Correct",
            Some("ticket:second"),
            40,
            replacement,
            Some("ticket:second"),
        );
        Fixture::new(&config, &events[..4]).assert_resource_refusal("FQUARRY-REF-232");
    }
    let mut events = lifecycle(&pin);
    events.push(event(
        &pin,
        "shipment:one",
        "correct:again",
        "Correct",
        Some("correct:second"),
        60,
        [30, 5, 1],
        Some("ticket:second"),
    ));
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events.truncate(4);
    events.push(event(
        &pin,
        "shipment:one",
        "correct:stale",
        "Correct",
        Some("ticket:second"),
        45,
        [30, 5, 1],
        Some("ticket:second"),
    ));
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events[3].semantics["operation"]["Correct"]["ticket"] = json!("ticket:absent");
    Fixture::new(&config, &events[..4]).assert_resource_refusal("FQUARRY-REF-232");
}

#[test]
fn upward_correction_and_void_restore_only_net_debit_with_original_ticket_identity() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let mut events = lifecycle(&pin)[..2].to_vec();
    events.push(event(
        &pin,
        "shipment:one",
        "correct:up",
        "Correct",
        Some("ticket:first"),
        30,
        [40, 6, 2],
        Some("ticket:first"),
    ));
    let report = Fixture::new(&config, &events).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (60, 20, 40));
    assert_eq!(balances(&report, "slots"), (74, 2, 72));
    assert_eq!(report.tickets(), 1);
    events.push(event(
        &pin,
        "shipment:one",
        "correct:void",
        "Correct",
        Some("correct:up"),
        40,
        [0, 0, 0],
        Some("ticket:first"),
    ));
    let report = Fixture::new(&config, &events).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (100, 60, 40));
    assert_eq!(balances(&report, "slots"), (80, 8, 72));
    assert_eq!(report.tickets(), 1);
    events.push(event(
        &pin,
        "shipment:one",
        "release:all",
        "Release",
        Some("reserve:one"),
        50,
        [60, 8, 2],
        None,
    ));
    let report = Fixture::new(&config, &events).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (100, 0, 100));
    assert_eq!(report.open_reservations(), 0);
    assert_eq!(report.reservations(), 1);
}

#[test]
fn event_times_obey_half_open_scope_and_reservation_and_revision_chronology() {
    let config = configuration();
    let pin = configuration_pin(&config);
    for time in ["-1", "1000"] {
        let mut events = lifecycle(&pin);
        events[0].semantics["at"] = json!(time);
        Fixture::new(&config, &events[..1]).assert_resource_refusal("FQUARRY-REF-232");
    }
    let mut events = lifecycle(&pin);
    events[1].semantics["at"] = json!("9");
    Fixture::new(&config, &events[..2]).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events[3].semantics["at"] = json!("29");
    Fixture::new(&config, &events[..4]).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events[0].semantics["at"] = json!("0");
    events[4].semantics["at"] = json!("999");
    Fixture::new(&config, &events).verify().unwrap();
}

#[test]
fn metadata_and_exact_axes_are_checked_even_for_refused_records() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let original = lifecycle(&pin).remove(0);
    let mut bad_phase = original.clone();
    bad_phase.phase = "Fulfilled".into();
    let mut bad_event = original.clone();
    bad_event.semantics["event"] = json!("another:transition");
    let mut missing_axis = original.clone();
    missing_axis.semantics["operation"]["Reserve"]["amounts"]
        .as_object_mut()
        .unwrap()
        .remove("slots");
    let mut extra_axis = original.clone();
    extra_axis.semantics["operation"]["Reserve"]["amounts"]["water"] = json!("0");
    let mut bad_predecessor = original.clone();
    bad_predecessor.predecessor = Some("made-up:reservation".into());
    for mut event in [
        bad_phase,
        bad_event,
        missing_axis,
        extra_axis,
        bad_predecessor,
    ] {
        event.disposition = "Refused";
        Fixture::new(&config, &[event]).assert_resource_refusal("FQUARRY-REF-232");
    }
    let mut self_predecessor = event(
        &pin,
        "shipment:one",
        "ticket:self",
        "Fulfil",
        Some("ticket:self"),
        10,
        [1, 0, 0],
        None,
    );
    self_predecessor.disposition = "Refused";
    Fixture::new(&config, &[self_predecessor]).assert_resource_refusal("FQUARRY-REF-232");
    let mut wrong_configuration = original.clone();
    wrong_configuration.disposition = "Refused";
    wrong_configuration.semantics["configuration"] = json!("f".repeat(64));
    Fixture::new(&config, &[wrong_configuration]).assert_resource_refusal("FQUARRY-REF-233");
    let mut numeric = original;
    numeric.disposition = "Refused";
    numeric.semantics["operation"]["Reserve"]["amounts"]["stock"] = json!(60);
    Fixture::new(&config, &[numeric]).assert_resource_refusal("FQUARRY-REF-491");
}

#[test]
fn committed_operation_must_name_original_reservation_not_any_same_effect_predecessor() {
    let config = configuration();
    let pin = configuration_pin(&config);
    let mut events = lifecycle(&pin);
    events[2].predecessor = Some("ticket:first".into());
    Fixture::new(&config, &events[..3]).assert_resource_refusal("FQUARRY-REF-232");
    let mut events = lifecycle(&pin);
    events[4].predecessor = Some("correct:second".into());
    Fixture::new(&config, &events).assert_resource_refusal("FQUARRY-REF-232");
}

#[test]
fn pin_context_and_every_opening_interpretation_are_bound_independently() {
    let config = configuration();
    let events = lifecycle(&configuration_pin(&config));
    let fixture = Fixture::new(&config, &events);
    assert_eq!(
        fixture.configuration.digest().unwrap(),
        configuration_pin(&config)
    );
    let wrong_pin = digest(b"reporter-chosen-opening");
    assert_eq!(
        verify_resource_replay(
            &canonical(&fixture.bundle),
            &fixture.expected,
            &fixture.trust,
            None,
            &fixture.configuration,
            &wrong_pin
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-233"
    );
    let paths: &[(&[&str], Value)] = &[
        (&["resources", "stock", "opening"], json!("1000")),
        (&["resources", "stock", "unit"], json!("wet-st")),
        (&["resources", "stock", "quantum"], json!("one-kg")),
        (&["scope", "asset"], json!("pile:other")),
        (&["scope", "support"], json!("survey:other")),
        (&["scope", "interval", "end"], json!("2000")),
        (&["cell"], json!("another-company")),
        (&["world"], json!({"Sim":["run:other","world:resources"]})),
        (&["cut"], json!("cut:other")),
    ];
    for (path, value) in paths {
        let mut changed = config.clone();
        let mut field = &mut changed;
        for key in *path {
            field = &mut field[*key];
        }
        *field = value.clone();
        let changed_config = decode_resource_configuration(&canonical(&changed)).unwrap();
        let changed_pin = configuration_pin(&changed);
        assert_eq!(
            verify_resource_replay(
                &canonical(&fixture.bundle),
                &fixture.expected,
                &fixture.trust,
                None,
                &changed_config,
                &changed_pin
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-233"
        );
    }
}

#[test]
fn checked_integer_totals_refuse_overflow_without_wrapping_capacity() {
    let mut config = configuration();
    config["resources"]["stock"]["opening"] = json!(u128::MAX.to_string());
    let pin = configuration_pin(&config);
    let first = event(
        &pin,
        "shipment:one",
        "reserve:one",
        "Reserve",
        None,
        10,
        [u128::MAX, 0, 0],
        None,
    );
    let second = event(
        &pin,
        "shipment:two",
        "reserve:two",
        "Reserve",
        None,
        11,
        [1, 0, 0],
        None,
    );
    let report = Fixture::new(&config, std::slice::from_ref(&first))
        .verify()
        .unwrap();
    assert_eq!(balances(&report, "stock"), (u128::MAX, u128::MAX, 0));
    Fixture::new(&config, &[first, second]).assert_resource_refusal("FQUARRY-REF-232");
}

#[test]
fn authorized_envelope_replays_resources_only_and_mixed_or_unknown_schemas_refuse() {
    let config = configuration();
    let plain = lifecycle(&configuration_pin(&config));
    let authorized: Vec<Event> = plain
        .iter()
        .cloned()
        .map(|mut event| {
            event.semantics = json!({"schema":"fquarry.authorized-reservation.v1",
            "resource":event.semantics,"charter":{"synthetic":"not-an-authority-proof"},
            "path":[{"synthetic":"not-an-authority-proof"}],"actor":{"synthetic":"unvalidated"}});
            event
        })
        .collect();
    let report = Fixture::new(&config, &authorized).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (45, 0, 45));
    let wire = serde_json::to_value(report).unwrap();
    assert_eq!(wire["journal_kind"], "AuthorizedReservation");
    assert_eq!(wire["authority_checked"], false);
    assert_eq!(wire["holds_checked"], false);
    assert_eq!(wire["measured_opening_verified"], false);
    let mut mixed = authorized.clone();
    mixed[1] = plain[1].clone();
    Fixture::new(&config, &mixed).assert_resource_refusal("FQUARRY-REF-233");
    let mut unknown = plain[0].clone();
    unknown.semantics["schema"] = json!("fquarry.unregistered-reservation.v1");
    Fixture::new(&config, &[unknown]).assert_resource_refusal("FQUARRY-REF-233");
    let mut malformed = authorized[0].clone();
    malformed.semantics["path"] = json!([]);
    Fixture::new(&config, &[malformed]).assert_resource_refusal("FQUARRY-REF-491");
}

#[test]
fn configuration_decode_refuses_unknown_numeric_noncanonical_and_excessive_axes() {
    let original = configuration();
    let mut unknown = original.clone();
    unknown["opening_override"] = json!("1000");
    let mut numeric = original.clone();
    numeric["resources"]["stock"]["opening"] = json!(100);
    let mut wrong_id = original.clone();
    wrong_id["resources"]["stock"]["id"] = json!("not-stock");
    let mut empty_interval = original.clone();
    empty_interval["scope"]["interval"]["end"] = json!("0");
    for config in [unknown, numeric, wrong_id, empty_interval] {
        assert_eq!(
            decode_resource_configuration(&canonical(&config))
                .unwrap_err()
                .code(),
            "FQUARRY-REF-491"
        );
    }
    let mut noncanonical = canonical(&original);
    noncanonical.push(b'\n');
    assert_eq!(
        decode_resource_configuration(&noncanonical)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-491"
    );
    let mut excessive = original.clone();
    for index in 0..65 {
        let id = format!("extra:{index}");
        excessive["resources"][&id] = json!({"id":id,"unit":"unit","quantum":"one","opening":"1"});
    }
    assert_eq!(
        decode_resource_configuration(&canonical(&excessive))
            .unwrap_err()
            .code(),
        "FQUARRY-REF-236"
    );
}

#[test]
fn empty_journal_has_only_pinned_opening_and_false_measurement_claim() {
    let config = configuration();
    let report = Fixture::new(&config, &[]).verify().unwrap();
    assert_eq!(balances(&report, "stock"), (100, 0, 100));
    assert_eq!(report.reservations(), 0);
    assert_eq!(report.open_reservations(), 0);
    assert_eq!(report.tickets(), 0);
    let wire = serde_json::to_value(report).unwrap();
    assert_eq!(wire["journal_kind"], "Empty");
    assert_eq!(wire["measured_opening_verified"], false);
}

#[test]
fn resource_report_cannot_escape_failed_terminal_or_occurrence_coverage() {
    let config = configuration();
    let events = lifecycle(&configuration_pin(&config));
    let mut fixture = Fixture::new(&config, &events);
    fixture.expected.terminal.as_mut().unwrap().head = digest(b"independent-unseen-head");
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    let mut fixture = Fixture::new(&config, &events);
    fixture.expected.roster.occurrences.remove(2);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}
