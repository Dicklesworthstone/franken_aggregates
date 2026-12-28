#![forbid(unsafe_code)]
//! `BD-024.02` — M0 domain read routes (`claim`, `unit explain`, `time cut`,
//! `ledger`, `forecast lanes [--show-power]`), `ReadCutEvidence` parity with
//! BD-009, opaque denial (`INV-SURF-12`), and property tests (plan §§8.6, 9.6,
//! 11.4, 11.6, 13.4, 13.6).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use fquarry_cli::catalog;
use fquarry_cli::envelope::decode_rendered_line;
use fquarry_cli::registry::Registry;
use fquarry_core::contract::{
    ClaimScope, CountedActivityId, CountedMember, EvidenceClass, MeasurandFamily, MeasurandId,
    ObservationOperatorId, PopulationGrain, PopulationManifest, RestrictionId, SourceEvidence,
    SourceRecordId, ValueState,
};
use fquarry_core::ids::{
    CountedFlowId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, MethodEditionId,
    OccurrenceId, RevisionId, SimRunId, SimWorldId, SiteCalendarId, SupportId, UnitId, WitnessRef,
    WorldRef as CoreWorldRef,
};
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
    JournalPosition, TemporalStamp,
};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::read_cut::{
    CutSelector, ObservationFreshness, ReadCutEvidence, ReadCutRequest, ReadPurpose,
};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::admit_reservation;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{Envelope, EvidenceCutView};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::tempdir;

fn invoke(args: &[&str]) -> (i32, Vec<u8>, Envelope<Value>) {
    let out = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(args)
        .output()
        .expect("spawn fquarry");
    assert!(
        out.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = out.status.code().expect("exit code");
    let (env, canonical) = decode_rendered_line(&out.stdout).expect("strict FMT-ENV-1 decode");
    assert_eq!(code, i32::from(env.exit.as_u8()));
    assert_eq!(env.flags, NoClaimFlags::FALSE);
    (code, canonical, env)
}

fn invoke_with_input(route: &[&str], payload: &Value) -> (i32, Vec<u8>, Envelope<Value>) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("input.json");
    fs::write(&path, serde_json::to_vec(payload).unwrap()).unwrap();
    let mut args = route.to_vec();
    args.extend(["--input", path.to_str().unwrap(), "--json"]);
    invoke(&args)
}

fn make_claim_payload(amount: i128, restricted: bool) -> Value {
    let world = CoreWorldRef::Sim(
        SimRunId::new("bd024-02-run").unwrap(),
        SimWorldId::new("bd024-02-world").unwrap(),
    );
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(15),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(40),
            witness: WitnessRef::new("synthetic-time-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"a".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("synthetic-calendar").unwrap(),
        source_cut: WireDigest::parse_hex(&"b".repeat(64)).unwrap(),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("synthetic-coverage").unwrap(),
        },
    })
    .unwrap();
    let scope = ClaimScope {
        world,
        cut: cut.id().clone(),
        measurand: MeasurandId::new("custody-mass").unwrap(),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("synthetic-scale").unwrap(),
        },
        method_edition: MethodEditionId::new("synthetic-method").unwrap(),
        support: SupportId::new("synthetic-shift").unwrap(),
        counted_flow: CountedFlowId::new("external-shipped").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::ShippedExternal,
        },
    };
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new("ticket-1").unwrap(),
            revision: RevisionId::new("ticket-1-v1").unwrap(),
            supersedes: None,
        }],
    };
    let mut restrictions = BTreeSet::new();
    if restricted {
        restrictions.insert(RestrictionId::new("tenant-private-scope").unwrap());
    }
    let evidence = SourceEvidence {
        record: SourceRecordId::new("synthetic-ticket-source").unwrap(),
        class: EvidenceClass::Measured,
        restrictions,
        calibration: None,
    };
    json!({
        "schema": "fquarry.claim-query.v1",
        "synthetic": true,
        "cut": cut,
        "claims": [{
            "scope": scope,
            "evidence": evidence,
            "value": {
                "kind": "Numeric",
                "quantity": Qty::with_basis(ExactRatio::from_integer(amount), scope.basis),
                "expected_population": population.digest().unwrap(),
                "population": population,
                "state": ValueState::Known,
            }
        }],
        "recipe": null,
    })
}

fn make_populated_cell(root: &Path) -> (JournalContext, ReservationConfig, JournalTip) {
    let context = JournalContext::new(
        "synthetic-company",
        SimRunId::new("bd024-02-run").unwrap(),
        SimWorldId::new("bd024-02-world").unwrap(),
        EvidenceCutId::new("bd024-02-cut").unwrap(),
    )
    .unwrap();
    let config = ReservationConfig::new(
        context.clone(),
        ReservationScope {
            asset: EntityId::new("synthetic-site").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![
            ResourceSpec::new(
                "stock",
                UnitId::new("dry-short-ton").unwrap(),
                "one-dry-short-ton",
                100,
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let cell = Cell::open(root, context.clone(), JournalLimits::default()).unwrap();
    let request = config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new("reserve-1").unwrap(),
                effect: DomainEffectKey::new("shipment").unwrap(),
                transition: EffectTransitionKey::new("reserve").unwrap(),
                phase: EffectPhase::Reserved,
                predecessor: None,
            },
            PosixNanos(100),
            ReservationOperation::Reserve {
                amounts: BTreeMap::from([("stock".to_owned(), ExactU128(40))]),
            },
            DecodeBudget::standard(),
        )
        .unwrap();
    let committed = cell
        .claim_writer()
        .unwrap()
        .commit(None, &request, |history, req| {
            admit_reservation(
                &config,
                history,
                req,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
        .unwrap();
    (context, config, committed.tip)
}

fn ledger_query_json(root: &Path, config: &ReservationConfig, tip: &JournalTip) -> Value {
    json!({
        "schema": "fquarry.ledger-query.v1",
        "synthetic": true,
        "store": root,
        "cell": "synthetic-company",
        "run": "bd024-02-run",
        "world": "bd024-02-world",
        "cut": "bd024-02-cut",
        "expected_tip": {
            "digest": tip.digest(),
            "sequence": ExactU128(u128::from(tip.sequence())),
        },
        "reservation": {
            "scope": config.scope(),
            "expected_configuration": config.digest(),
            "authorized": false,
            "resources": [{
                "id": "stock",
                "unit": "dry-short-ton",
                "quantum": "one-dry-short-ton",
                "opening": "100",
            }],
        },
    })
}

fn tip_view(tip: &JournalTip) -> Value {
    json!({"digest": tip.digest(), "sequence": ExactU128(u128::from(tip.sequence()))})
}

/// Every field of the library's evidence as a route must print it. `requested_head` is the head the query pinned.
/// The M0 routes require no supports and bind no service objective.
fn read_evidence_view(evidence: &ReadCutEvidence, pinned: &JournalTip) -> Value {
    assert!(evidence.supports().is_empty());
    json!({
        "requested_head": tip_view(pinned),
        "committed_head": evidence.committed_head().map(tip_view),
        "world": evidence.context().world(),
        "cut": evidence.context().cut(),
        "freshness": format!("{:?}", evidence.freshness()),
        "degradation": evidence.degradation().map(|reason| format!("{reason:?}")),
        "evaluated_at": evidence.evaluated_at(),
        "supports": {},
        "objective": null,
    })
}

/// INV-SURF-13: only a reply read from a ledger may name a committed head, a time or a lag.
#[test]
fn a_command_that_is_given_no_ledger_claims_no_head() {
    let dir = tempdir().unwrap();
    for verb in Registry::embedded().unwrap().verbs() {
        let out = Command::new(env!("CARGO_BIN_EXE_fquarry"))
            .args(verb.path.split(' '))
            .arg("--json")
            .current_dir(dir.path())
            .output()
            .expect("spawn fquarry");
        let (env, _) = decode_rendered_line(&out.stdout).expect("strict FMT-ENV-1 decode");
        assert_eq!(env.as_of, EvidenceCutView::unavailable(), "{}", verb.path);
    }
}

#[test]
fn claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial() {
    // 1. Alternate spellings produce byte-identical envelopes!
    let (c1, b1, e1) = invoke(&["claim", "explain", "--ref", "claim-42", "--json"]);
    let (c2, b2, e2) = invoke(&["claim", "explain", "claim-42", "--json"]);
    let (c3, b3, e3) = invoke(&["claim", "why", "claim-42", "--json"]);
    let (_, b4, _) = invoke(&["claim", "explain", "--id", "claim-42", "--json"]);
    assert_eq!((c1, c2, c3), (4, 4, 4));
    assert_eq!(b1, b2);
    assert_eq!(b2, b3);
    assert_eq!(b3, b4);
    assert_eq!(e1, e2);
    assert_eq!(e2, e3);

    // Local-input forms `claim explain` vs `claim why` also yield byte-identical envelopes.
    let payload = make_claim_payload(75, false);
    let (_, lb1, le1) = invoke_with_input(&["claim", "explain", "--show-flip"], &payload);
    let (_, lb2, le2) = invoke_with_input(&["claim", "why", "--show-flip"], &payload);
    assert_eq!(lb1, lb2);
    assert_eq!(le1.exit.as_u8(), 0);
    assert_eq!(
        le1.data.as_ref().unwrap()["flip_analysis"]["requested"],
        true
    );
    assert_eq!(
        le1.data.as_ref().unwrap()["flip_analysis"]["status"],
        "Unavailable"
    );
    assert_eq!(le1, le2);

    // 2. Duplicate reference exits 2 with FQUARRY-REF-492 and `fquarry robot-docs verb claim explain`!
    for dup in [
        vec!["claim", "explain", "--ref", "x", "y", "--json"],
        vec!["claim", "why", "x", "--ref", "y", "--json"],
        vec!["claim", "explain", "--ref", "x", "--id", "x", "--json"],
    ] {
        let (code, _, env) = invoke(&dup);
        assert_eq!(code, 2, "{dup:?}");
        assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
        assert_eq!(
            env.next_actions[0].argv,
            vec!["fquarry", "robot-docs", "verb", "claim", "explain"]
        );
    }

    // 3. Hidden vs nonexistent reference yields identical opaque denial (INV-SURF-12).
    let (_, hidden_bytes, _) = invoke(&["claim", "explain", "--ref", "hidden-secret-99", "--json"]);
    let (_, absent_bytes, _) =
        invoke(&["claim", "explain", "--ref", "does-not-exist-00", "--json"]);
    assert_eq!(
        hidden_bytes, absent_bytes,
        "hidden and nonexistent refs must produce byte-identical opaque denials"
    );

    // And restricted local input returns opaque Redacted with no cut or value leakage!
    let restricted = make_claim_payload(999, true);
    let (rc, _, renv) = invoke_with_input(&["claim", "explain", "--show-flip"], &restricted);
    assert_eq!(rc, 0);
    assert_eq!(renv.data, Some(json!({"state": "Redacted"})));
    assert!(renv.as_of.committed_head.is_none());
}

#[test]
fn unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals() {
    // 1. Unit explain + show-card
    let (uc, _, uenv) = invoke_with_input(
        &["unit", "explain", "--show-card"],
        &catalog::unit_example(),
    );
    assert_eq!(uc, 0);
    assert_eq!(
        uenv.data.as_ref().unwrap()["conversion_card"]["id"],
        "example-card"
    );

    // 2. Time cut incomplete source cut -> FQUARRY-REF-309 (exit 4)
    let head = WireDigest::parse_hex(&"3".repeat(64)).unwrap();
    let pos = JournalPosition {
        sequence: ExactU128(0),
        frame: head.clone(),
    };
    let tinput = serde_json::to_value(fquarry_cli::basis::TimeInput {
        schema: "fquarry.time-query.v1".into(),
        synthetic: true,
        cut: EvidenceCutFields {
            world: CoreWorldRef::Sim(
                SimRunId::new("t-run").unwrap(),
                SimWorldId::new("t-world").unwrap(),
            ),
            valid_at: PosixNanos(15),
            known_at: AvailabilityBound::Witnessed {
                at: PosixNanos(16),
                witness: WitnessRef::new("synthetic-w").unwrap(),
            },
            recorded_head: head,
            calendar: SiteCalendarId::new("t-cal").unwrap(),
            source_cut: WireDigest::parse_hex(&"4".repeat(64)).unwrap(),
            completeness: CutCompleteness::Unknown,
        },
        stamp: Some(TemporalStamp {
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
            observed_at: PosixNanos(11),
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(12),
                witness: WitnessRef::new("synthetic-a").unwrap(),
            },
            recorded_at: pos.clone(),
        }),
        membership: vec![pos],
    })
    .unwrap();
    let (tc, _, tenv) = invoke_with_input(&["time", "cut"], &tinput);
    assert_eq!(tc, 4);
    assert_eq!(tenv.warnings[0].code, "FQUARRY-REF-309");

    // 3. Ledger routes: field-by-field ReadCutEvidence parity with BD-009 + stale-head REF-238 + corrupt REF-232
    let dir = tempdir().unwrap();
    let store = dir.path().join("cell");
    let (ctx, config, tip) = make_populated_cell(&store);

    // Direct BD-009 library reads of the active and of the pinned historical cut.
    let cell = Cell::open_existing(&store, ctx, JournalLimits::default()).unwrap();
    let lq = ledger_query_json(&store, &config, &tip);
    for (extra, selector, purpose, freshness) in [
        (
            None,
            CutSelector::Active,
            ReadPurpose::CurrentDecision,
            ObservationFreshness::Unknown,
        ),
        (
            Some("--historical"),
            CutSelector::At(Some(tip.clone())),
            ReadPurpose::Historical,
            ObservationFreshness::Historical,
        ),
    ] {
        let snapshot = cell
            .read_cut(
                &ReadCutRequest {
                    selector,
                    purpose,
                    required: BTreeMap::new(),
                    evaluated_at: AvailabilityBound::Unknown,
                },
                None,
            )
            .unwrap();
        assert_eq!(snapshot.evidence().freshness(), freshness);
        let expected = read_evidence_view(snapshot.evidence(), &tip);
        for route in [
            vec!["ledger", "show"],
            vec!["ledger", "trace"],
            vec!["ledger", "verify"],
            vec!["ledger", "replay", "--explain"],
        ] {
            let route: Vec<&str> = route.into_iter().chain(extra).collect();
            let (code, _, env) = invoke_with_input(&route, &lq);
            assert_eq!(code, 0, "{route:?}");
            assert_eq!(
                env.as_of.committed_head.as_deref(),
                Some(tip.digest().as_str())
            );
            let mut data = env.data.unwrap();
            assert_eq!(data["read_evidence"], expected, "{route:?}");
            // Negative control: a reply that claims `Current` where BD-009 does not is no match.
            data["read_evidence"]["freshness"] = json!("Current");
            assert_ne!(data["read_evidence"], expected, "{route:?}");
        }
    }

    // Fresh-purpose `ledger show --require-current` refuses with FQUARRY-REF-238 (exit 4)
    // while STILL serving the scoped historical read!
    let (sc, _, senv) = invoke_with_input(&["ledger", "show", "--require-current"], &lq);
    assert_eq!(sc, 4);
    assert_eq!(senv.refusal.as_ref().unwrap().code, "FQUARRY-REF-238");
    assert_eq!(senv.warnings[0].code, "FQUARRY-REF-238");
    assert_eq!(
        senv.next_actions[0].argv,
        ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-238"],
        "a withheld read names its next step like every other refusal"
    );
    assert_eq!(senv.data.as_ref().unwrap()["frames"], "1");
    assert_eq!(
        senv.data.as_ref().unwrap()["current_decision_admission"],
        "Withheld"
    );

    // Corrupted frame -> ledger verify exits 8 with FQUARRY-REF-232
    fs::write(
        store.join("objects").join(tip.digest().as_str()),
        b"corrupt",
    )
    .unwrap();
    let (cc, _, cenv) = invoke_with_input(&["ledger", "verify"], &lq);
    assert_eq!(cc, 8);
    assert_eq!(cenv.refusal.as_ref().unwrap().code, "FQUARRY-REF-232");

    // Known-verb runtime usage errors emit `fquarry robot-docs verb <words...>` (§12.5).
    let (ec_excl, _, env_excl) = invoke_with_input(
        &["ledger", "show", "--require-current", "--historical"],
        &lq,
    );
    assert_eq!(ec_excl, 2);
    assert_eq!(env_excl.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env_excl.next_actions[0].argv,
        vec!["fquarry", "robot-docs", "verb", "ledger", "show"]
    );
}

#[test]
fn forecast_lanes_known_answer_parity_and_tabled_remedy_reachability() {
    let (c1, _, plain) = invoke(&["forecast", "lanes", "--json"]);
    let (c2, _, power) = invoke(&["forecast", "lanes", "--show-power", "--json"]);
    assert_eq!((c1, c2), (0, 0));

    let plain_ids: Vec<&str> = plain.data.as_ref().unwrap()["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    let power_ids: Vec<&str> = power.data.as_ref().unwrap()["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        plain_ids,
        vec![
            "RL-AGG-01",
            "RL-AGG-02",
            "RL-AGG-03",
            "RL-AGG-04",
            "RL-AGG-05"
        ]
    );
    assert_eq!(plain_ids, power_ids);

    for lane in power.data.as_ref().unwrap()["lanes"].as_array().unwrap() {
        assert_eq!(lane["power"]["status"], "Pending");
        assert!(lane["power"]["effective_sample_size"].is_null());
        assert!(lane["power"]["qualification_receipt"].is_null());
    }

    // Every tabled next action from §§8.6, 9.6, 13.6 and FQUARRY-REF-223 parses and resolves!
    let registry = Registry::embedded().unwrap();
    let tabled_remedies: [&[&str]; 11] = [
        &["claim", "explain", "--ref", "claim-1"],
        &["claim", "explain", "--ref", "claim-1", "--show-flip"],
        &["claim", "absence", "--id", "claim-1"],
        &["claim", "trace", "--id", "claim-1", "--known-at", "15"],
        &["unit", "explain", "--claim", "claim-1"],
        &["unit", "explain", "--claim", "claim-1", "--show-card"],
        &["ledger", "show", "--head", "head-1"],
        &["ledger", "verify", "--head", "head-1"],
        &["ledger", "replay", "--receipt", "rec-1", "--explain"],
        &["doctor", "--json"],
        &["forecast", "lanes", "--show-power"],
    ];
    for argv in tabled_remedies {
        let args: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
        let parsed = registry.parse(&args).expect("tabled remedy must parse");
        assert!(
            registry.find(&parsed.id).unwrap().handler_available,
            "route `{}` must be reachable",
            parsed.id
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn prop_claim_alternate_spellings_and_opaque_denials_are_byte_identical(
        ref_id in "[a-z][a-z0-9-]{2,20}",
        other_id in "[a-z][a-z0-9-]{2,20}",
    ) {
        let (_, b_flag, _) = invoke(&["claim", "explain", "--ref", &ref_id, "--json"]);
        let (_, b_pos, _) = invoke(&["claim", "explain", &ref_id, "--json"]);
        let (_, b_why, _) = invoke(&["claim", "why", &ref_id, "--json"]);
        let (_, b_id, _) = invoke(&["claim", "explain", "--id", &ref_id, "--json"]);
        prop_assert_eq!(&b_flag, &b_pos);
        prop_assert_eq!(&b_pos, &b_why);
        prop_assert_eq!(&b_why, &b_id);

        // Two arbitrary invisible/absent references yield identical opaque denial shapes.
        let (_, b_other, _) = invoke(&["claim", "explain", "--ref", &other_id, "--json"]);
        prop_assert_eq!(b_flag, b_other);
    }

    /// INV-SURF-12. M0 has a single reader, so what varies here is the claim and what restricts it, not a role.
    #[test]
    fn prop_the_reply_to_a_restricted_claim_tells_nothing_about_it(
        amount in 0_i128..=1_000_000_000,
        restriction in "[a-z][a-z0-9-]{2,20}",
    ) {
        let visible = make_claim_payload(amount, false);
        let mut hidden = visible.clone();
        hidden["claims"][0]["evidence"]["restrictions"] = json!([restriction]);
        let (_, another, _) = invoke_with_input(&["claim", "explain"], &make_claim_payload(1, true));

        let mut seen = BTreeSet::new();
        for route in ["explain", "why"] {
            let (code, reply, _) = invoke_with_input(&["claim", route], &hidden);
            prop_assert_eq!(code, 0);
            prop_assert_eq!(&reply, &another);
            let (code, reply, _) = invoke_with_input(&["claim", route], &visible);
            prop_assert_eq!(code, 0);
            prop_assert_ne!(&reply, &another);
            seen.insert(reply);
        }
        prop_assert_eq!(seen.len(), 1);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn prop_every_registered_spelling_of_a_reference_gives_the_same_bytes(
        reference in "[a-z][a-z0-9-]{2,20}",
    ) {
        for verb in Registry::embedded().unwrap().verbs() {
            for option in &verb.options {
                if !["ref", "claim", "head", "receipt"].contains(&option.name.as_str()) {
                    continue;
                }
                let mut spellings = Vec::new();
                for name in std::iter::once(&option.name).chain(&option.aliases) {
                    spellings.push(vec![format!("--{name}"), reference.clone()]);
                    spellings.push(vec![format!("--{name}={reference}")]);
                }
                if verb.positionals.bind_option.as_ref() == Some(&option.name) {
                    spellings.push(vec![reference.clone()]);
                }
                let mut replies = BTreeSet::new();
                for path in std::iter::once(&verb.path).chain(&verb.aliases) {
                    for spelling in &spellings {
                        let argv = path.split(' ').chain(spelling.iter().map(String::as_str));
                        let argv: Vec<&str> = argv.chain(["--json"]).collect();
                        replies.insert(invoke(&argv).1);
                    }
                }
                prop_assert_eq!(replies.len(), 1, "{} --{}", &verb.path, &option.name);
            }
        }
    }
}
