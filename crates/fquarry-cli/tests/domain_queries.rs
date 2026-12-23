//! Known-answer projections over existing core kernels and real ledger files.
//! Numeric expectations below are hand-derived; fixtures are explicitly synthetic.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_cli::queries::{query_claim, query_ledger};
use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_ledger::cell::{Cell, CommittedAppend};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::admit_reservation;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};
use tempfile::tempdir;

fn claim_context(at: i128) -> (EvidenceCut, ClaimScope) {
    let world = WorldRef::Sim(
        SimRunId::new("synthetic-run").unwrap(),
        SimWorldId::new("synthetic-world").unwrap(),
    );
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(at),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(40),
            witness: WitnessRef::new("synthetic-time-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"1".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("synthetic-calendar").unwrap(),
        source_cut: WireDigest::parse_hex(&"2".repeat(64)).unwrap(),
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
    (cut, scope)
}

fn source() -> SourceEvidence {
    SourceEvidence {
        record: SourceRecordId::new("synthetic-ticket-source").unwrap(),
        class: EvidenceClass::Measured,
        restrictions: BTreeSet::new(),
        calibration: None,
    }
}

fn numeric(scope: &ClaimScope, activity: &str, amount: i128) -> Value {
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new(activity).unwrap(),
            revision: RevisionId::new(&format!("{activity}-v1")).unwrap(),
            supersedes: None,
        }],
    };
    json!({
        "scope": scope, "evidence": source(),
        "value": {
            "kind": "Numeric", "quantity": Qty::with_basis(ExactRatio::from_integer(amount), scope.basis),
            "expected_population": population.digest().unwrap(), "population": population, "state": "Known",
        },
    })
}

fn sum_query() -> Value {
    let (cut, scope) = claim_context(15);
    json!({
        "schema": "fquarry.claim-query.v1", "synthetic": true, "cut": cut,
        "claims": [numeric(&scope, "ticket-a", 25), numeric(&scope, "ticket-b", 25)],
        "recipe": SumRecipe {
            id: DerivationRecipeId::new("synthetic-sum").unwrap(), scope,
            evidence_ceiling: EvidenceClass::Derived,
        },
    })
}

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

#[test]
fn claim_read_routes_expose_exact_fifty_ton_sum_and_keep_evidence_ceiling() {
    let input = bytes(&sum_query());
    for route in [
        "claim show",
        "claim explain",
        "claim why",
        "claim trace",
        "claim absence",
    ] {
        let result = query_claim(route, &input).unwrap();
        assert_eq!(
            result.data["projection"]["value"]["amount"],
            json!({"num": "50", "den": "1"})
        );
        assert_eq!(result.data["projection"]["evidence"], "Derived");
        assert_eq!(result.data["independent_verification"], false);
        assert!(result.synthetic);
        assert!(result.as_of.unwrap().freshness_lag_ms.is_none());
    }
    let trace = query_claim("claim trace", &input).unwrap();
    assert_eq!(trace.data["source_records"].as_array().unwrap().len(), 2);
    assert_eq!(trace.data["parents"].as_array().unwrap().len(), 2);
}

#[test]
fn claim_overlap_and_population_tampering_refuse_instead_of_double_counting() {
    let mut duplicate = sum_query();
    duplicate["claims"][1] = duplicate["claims"][0].clone();
    let error = query_claim("claim show", &bytes(&duplicate)).unwrap_err();
    assert_eq!((error.code, error.exit), ("FQUARRY-REF-101", 3));

    let mut tampered = sum_query();
    tampered["claims"][0]["value"]["expected_population"] = json!("0".repeat(64));
    let error = query_claim("claim show", &bytes(&tampered)).unwrap_err();
    assert_eq!((error.code, error.exit), ("FQUARRY-REF-234", 8));
}

#[test]
fn restricted_claim_has_no_identity_amount_source_or_cut_projection() {
    let mut query = sum_query();
    query["claims"][0]["evidence"]["restrictions"] = json!(["synthetic-private"]);
    for route in [
        "claim show",
        "claim explain",
        "claim trace",
        "claim absence",
    ] {
        let result = query_claim(route, &bytes(&query)).unwrap();
        assert_eq!(result.data, json!({"state": "Redacted"}));
        assert!(result.as_of.is_none());
    }
}

#[test]
fn suppressed_and_unobserved_cells_never_become_zero() {
    let (cut, scope) = claim_context(15);
    for state in ["Unknown", "Suppressed"] {
        let input = json!({
            "schema": "fquarry.claim-query.v1", "synthetic": true, "cut": cut,
            "claims": [{"scope": scope, "evidence": source(), "value": {"kind": "Missing", "state": state}}],
            "recipe": null,
        });
        let result = query_claim("claim absence", &bytes(&input)).unwrap();
        if state == "Suppressed" {
            assert_eq!(result.data, json!({"state": "Redacted"}));
        } else {
            assert_eq!(result.data["projection"]["state"], "Unknown");
            assert!(result.data["projection"]["value"].is_null());
        }
    }
}

#[test]
fn sensitive_absence_uses_cut_time_and_expires_to_a1() {
    for (at, expected) in [(15, "ConditionalNegative"), (20, "NoLikelihood")] {
        let (cut, scope) = claim_context(at);
        let search = SearchRecord {
            scope: scope.clone(),
            coverage_record: SourceRecordId::new("synthetic-coverage").unwrap(),
            effort_record: SourceRecordId::new("synthetic-effort").unwrap(),
            effort: ExactRatio::from_integer(12),
            effort_unit: UnitId::new("hours").unwrap(),
            sensitivity: ExactRatio::new(4, 5).unwrap(),
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
        };
        let input = json!({
            "schema": "fquarry.claim-query.v1", "synthetic": true, "cut": cut,
            "claims": [{
                "scope": scope, "evidence": source(),
                "value": {"kind": "Absent", "absence": {
                    "kind": "SensitiveSearch", "expected_search": search.digest().unwrap(), "search": search,
                }},
            }], "recipe": null,
        });
        let result = query_claim("claim absence", &bytes(&input)).unwrap();
        assert!(result.data["projection"]["value"].is_null());
        assert!(result.data["projection"]["absence"].get(expected).is_some());
        if at == 20 {
            assert_eq!(
                result.data["projection"]["absence"]["NoLikelihood"]["effective_class"],
                "A1"
            );
        }
    }
}

#[test]
fn query_input_rejects_unknown_fields_duplicate_keys_and_real_data_claims() {
    let mut query = sum_query();
    query["extra"] = json!(true);
    assert_eq!(
        query_claim("claim show", &bytes(&query)).unwrap_err().code,
        "FQUARRY-REF-491"
    );
    let duplicate = br#"{"schema":"fquarry.claim-query.v1","schema":"fquarry.claim-query.v1"}"#;
    assert_eq!(
        query_claim("claim show", duplicate).unwrap_err().code,
        "FQUARRY-REF-491"
    );
    let mut query = sum_query();
    query["synthetic"] = json!(false);
    assert_eq!(
        query_claim("claim show", &bytes(&query)).unwrap_err().code,
        "FQUARRY-REF-307"
    );
}

fn config() -> ReservationConfig {
    ReservationConfig::new(
        JournalContext::new(
            "synthetic-company",
            SimRunId::new("synthetic-run").unwrap(),
            SimWorldId::new("synthetic-world").unwrap(),
            EvidenceCutId::new("synthetic-cut").unwrap(),
        )
        .unwrap(),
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
    .unwrap()
}

fn commit(
    cell: &Cell,
    config: &ReservationConfig,
    occurrence: &str,
    transition: &str,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> CommittedAppend {
    let phase = match &operation {
        ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
        ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
        ReservationOperation::Correct { .. } => EffectPhase::Corrected,
        ReservationOperation::Release { .. } => EffectPhase::Released,
    };
    let request = config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).unwrap(),
                effect: DomainEffectKey::new("shipment").unwrap(),
                transition: EffectTransitionKey::new(transition).unwrap(),
                phase,
                predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
            },
            PosixNanos(100),
            operation,
            DecodeBudget::standard(),
        )
        .unwrap();
    let journal = cell.read().unwrap();
    cell.claim_writer()
        .unwrap()
        .commit(journal.tip(), &request, |history, request| {
            admit_reservation(
                config,
                history,
                request,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
        .unwrap()
}

fn populated(root: &Path) -> (ReservationConfig, JournalTip, JournalTip) {
    let config = config();
    let cell = Cell::open(root, config.context().clone(), JournalLimits::default()).unwrap();
    let reserved = commit(
        &cell,
        &config,
        "reserve",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: BTreeMap::from([("stock".to_owned(), ExactU128(60))]),
        },
    );
    commit(
        &cell,
        &config,
        "fulfil",
        "ticket",
        Some("reserve"),
        ReservationOperation::Fulfil {
            amounts: BTreeMap::from([("stock".to_owned(), ExactU128(20))]),
        },
    );
    let alias = commit(
        &cell,
        &config,
        "fulfil-alias",
        "ticket",
        Some("reserve"),
        ReservationOperation::Fulfil {
            amounts: BTreeMap::from([("stock".to_owned(), ExactU128(20))]),
        },
    );
    (config, reserved.tip, alias.tip)
}

fn ledger_input(root: &Path, config: &ReservationConfig, tip: &JournalTip) -> Value {
    json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true, "store": root,
        "cell": "synthetic-company", "run": "synthetic-run", "world": "synthetic-world", "cut": "synthetic-cut",
        "expected_tip": {"digest": tip.digest(), "sequence": ExactU128(u128::from(tip.sequence()))},
        "reservation": {
            "scope": config.scope(), "expected_configuration": config.digest(), "authorized": false,
            "resources": [{"id": "stock", "unit": "dry-short-ton", "quantum": "one-dry-short-ton", "opening": "100"}],
        },
    })
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let key = path.strip_prefix(root).unwrap().to_owned();
            if path.is_dir() {
                out.insert(key, None);
                visit(root, &path, out);
            } else {
                out.insert(key, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

#[test]
fn ledger_replay_reconstructs_resources_without_redebiting_aliases_or_mutating_storage() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (config, _, tip) = populated(&root);
    let input = bytes(&ledger_input(&root, &config, &tip));
    let before = snapshot(&root);
    for route in [
        "ledger show",
        "ledger trace",
        "ledger verify",
        "ledger replay",
    ] {
        let result = query_ledger(route, &input, false, false).unwrap();
        assert!(result.data.get("resource_configuration").is_none());
        assert!(result.data.get("resource_configuration_digest").is_none());
        assert_eq!(result.data["frames"], "3");
        assert_eq!(result.data["original_effects"], "2");
        assert_eq!(result.data["aliases"], "1");
        assert_eq!(result.data["appended_frames"], "0");
        assert_eq!(result.data["independent_verification"], false);
        assert_eq!(result.data["read_evidence"]["freshness"], "Unknown");
        assert!(result.as_of.unwrap().valid_at.is_none());
        if route == "ledger replay" {
            let stock = &result.data["reservation_projection"]["balances"]["stock"];
            assert_eq!(stock["physical"], "80");
            assert_eq!(stock["reserved"], "40");
            assert_eq!(stock["free"], "40");
        }
        assert_eq!(snapshot(&root), before);
    }
}

#[test]
fn historical_ledger_prefix_remains_queryable_but_cannot_authorize_current_decisions() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (config, old, tip) = populated(&root);
    let old_input = bytes(&ledger_input(&root, &config, &old));
    let historical = query_ledger("ledger replay", &old_input, false, true).unwrap();
    assert_eq!(historical.data["read_evidence"]["freshness"], "Historical");
    assert_eq!(historical.data["frames"], "1");
    assert_eq!(
        historical.data["reservation_projection"]["balances"]["stock"]["physical"],
        "100"
    );
    assert_eq!(
        historical.data["reservation_projection"]["balances"]["stock"]["reserved"],
        "60"
    );
    assert_eq!(
        query_ledger("ledger show", &old_input, false, false)
            .unwrap_err()
            .code,
        "FQUARRY-REF-231"
    );
    let active = bytes(&ledger_input(&root, &config, &tip));
    let current = query_ledger("ledger show", &active, true, false).unwrap();
    assert_eq!(current.warnings.len(), 1);
    assert_eq!(current.warnings[0].code, "FQUARRY-REF-238");
    assert_eq!(current.data["current_decision_admission"], "Withheld");
    assert_eq!(
        current.data["read_evidence"]["committed_head"]["digest"],
        json!(tip.digest())
    );
    assert_eq!(
        current.as_of.as_ref().unwrap().committed_head.as_deref(),
        Some(tip.digest().as_str()),
    );
    assert_eq!(
        query_ledger("ledger show", &active, true, true)
            .unwrap_err()
            .code,
        "FQUARRY-REF-492"
    );
}

#[test]
fn journal_export_preserves_original_and_alias_bytes_at_the_selected_head() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (config, old, tip) = populated(&root);
    let before = snapshot(&root);
    let mut input = ledger_input(&root, &config, &tip);
    input["export"] = json!({
        "build": "a".repeat(64), "interpretation": "b".repeat(64),
        "class": "Exact", "target": "x86_64-unknown-linux-gnu", "synthetic": true,
    });
    let output = query_ledger("ledger replay", &bytes(&input), false, false).unwrap();
    let bundle: fquarry_ledger::witness::JournalReplayBundle =
        serde_json::from_value(output.data["replay_bundle"].clone()).unwrap();
    assert_eq!(bundle.records.len(), 3);
    assert_eq!(bundle.terminal.as_ref().unwrap().head, *tip.digest());
    assert_eq!(
        json!(bundle.digest().unwrap()),
        output.data["replay_bundle_digest"]
    );
    assert_eq!(
        output.data["replay_binding_assurance"],
        "CallerSuppliedMetadataRequiresIndependentExpectation"
    );
    assert_eq!(
        output.data["reservation_projection"]["balances"]["stock"]["physical"],
        "80"
    );
    let configuration = &output.data["resource_configuration"];
    let exported = to_jcs_bytes(configuration, DecodeBudget::standard()).unwrap();
    assert_eq!(exported, config.configuration_bytes().unwrap());
    assert_eq!(configuration["schema"], "fquarry.reservation-config.v1");
    assert_eq!(
        configuration["world"],
        json!({"Sim":["synthetic-run", "synthetic-world"]}),
    );
    // The portable configuration carries the opening, not the replayed balance.
    assert_eq!(configuration["resources"]["stock"]["opening"], "100");
    assert!(
        configuration["resources"]["stock"]
            .get("physical")
            .is_none()
    );
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.reservation-config.v1\0");
    hash.update(&exported);
    assert_eq!(
        output.data["resource_configuration_digest"],
        json!(hash.finalize().to_hex().as_str()),
    );
    assert_eq!(
        output.data["resource_configuration_digest"],
        json!(config.digest()),
    );
    assert_eq!(output.data["independent_verification"], false);
    assert_eq!(output.data["appended_frames"], "0");
    assert_eq!(snapshot(&root), before);

    let mut without_configuration = input.clone();
    without_configuration["reservation"] = Value::Null;
    let bundle_only = query_ledger(
        "ledger replay",
        &bytes(&without_configuration),
        false,
        false,
    )
    .unwrap();
    assert!(bundle_only.data.get("replay_bundle").is_some());
    assert!(bundle_only.data.get("resource_configuration").is_none());
    assert!(
        bundle_only
            .data
            .get("resource_configuration_digest")
            .is_none()
    );

    // A historical export is explicitly bounded at the selected old prefix.
    input["expected_tip"] = json!({"digest": old.digest(), "sequence": old.sequence().to_string()});
    let historical = query_ledger("ledger replay", &bytes(&input), false, true).unwrap();
    assert_eq!(
        historical.data["replay_bundle"]["records"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        historical.data["replay_bundle"]["terminal"]["head"],
        json!(old.digest())
    );
    assert_eq!(
        query_ledger("ledger replay", &bytes(&input), false, false)
            .unwrap_err()
            .code,
        "FQUARRY-REF-231"
    );
    assert_eq!(
        query_ledger("ledger show", &bytes(&input), false, true)
            .unwrap_err()
            .code,
        "FQUARRY-REF-492"
    );
    input["export"]["synthetic"] = json!(false);
    assert!(query_ledger("ledger replay", &bytes(&input), false, true).is_err());
    assert_eq!(snapshot(&root), before);
}

#[test]
fn ledger_context_configuration_and_object_tampering_fail_without_repair() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (config, _, tip) = populated(&root);
    let mut changed = ledger_input(&root, &config, &tip);
    changed["run"] = json!("wrong-run");
    assert_eq!(
        query_ledger("ledger show", &bytes(&changed), false, false)
            .unwrap_err()
            .code,
        "FQUARRY-REF-231"
    );
    let mut changed = ledger_input(&root, &config, &tip);
    changed["reservation"]["expected_configuration"] = json!("0".repeat(64));
    assert_eq!(
        query_ledger("ledger replay", &bytes(&changed), false, false)
            .unwrap_err()
            .code,
        "FQUARRY-REF-232"
    );

    fs::write(root.join("objects").join(tip.digest().as_str()), b"corrupt").unwrap();
    let before = snapshot(&root);
    let input = bytes(&ledger_input(&root, &config, &tip));
    assert_eq!(
        query_ledger("ledger verify", &input, false, false)
            .unwrap_err()
            .code,
        "FQUARRY-REF-232"
    );
    assert_eq!(snapshot(&root), before);
}

#[test]
fn ledger_missing_store_refuses_without_initializing_a_genesis() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("absent");
    let input = json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true, "store": root,
        "cell": "synthetic-company", "run": "synthetic-run", "world": "synthetic-world",
        "cut": "synthetic-cut", "expected_tip": null, "reservation": null,
    });
    assert!(query_ledger("ledger show", &bytes(&input), false, false).is_err());
    assert!(!root.exists());
}

#[test]
fn ledger_expected_tip_must_be_explicit_even_for_genesis() {
    let input = json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true,
        "store": "/synthetic-unopened-store", "cell": "synthetic-company",
        "run": "synthetic-run", "world": "synthetic-world", "cut": "synthetic-cut",
        "reservation": null,
    });
    let error = query_ledger("ledger show", &bytes(&input), false, false).unwrap_err();
    assert_eq!((error.code, error.exit), ("FQUARRY-REF-491", 8));
}

#[test]
fn initialized_genesis_has_no_fabricated_wire_head_and_preserves_its_read_context() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let config = config();
    Cell::open(&root, config.context().clone(), JournalLimits::default()).unwrap();
    let before = snapshot(&root);
    let input = json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true, "store": root,
        "cell": "synthetic-company", "run": "synthetic-run", "world": "synthetic-world",
        "cut": "synthetic-cut", "expected_tip": null, "reservation": null,
    });
    for require_current in [false, true] {
        let result = query_ledger("ledger show", &bytes(&input), require_current, false).unwrap();
        assert!(result.as_of.is_none());
        let wire = result
            .as_of
            .unwrap_or_else(fquarry_wire::envelope::EvidenceCutView::unavailable);
        wire.validate().unwrap();
        assert!(result.data["read_evidence"]["committed_head"].is_null());
        assert!(result.data["read_evidence"]["requested_head"].is_null());
        assert_eq!(result.data["read_evidence"]["cut"], "synthetic-cut");
        assert_eq!(result.data["frames"], "0");
        if require_current {
            assert_eq!(result.warnings[0].code, "FQUARRY-REF-238");
            assert_eq!(result.data["current_decision_admission"], "Withheld");
        }
        assert_eq!(snapshot(&root), before);
    }
}
