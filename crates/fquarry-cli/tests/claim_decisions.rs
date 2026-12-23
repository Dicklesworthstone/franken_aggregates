#![forbid(unsafe_code)]
//! Exact synthetic decision boundaries through the ordinary claim command.
//! These finite worlds are declared examples, not continuous coverage evidence.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use fquarry_cli::envelope::decode_rendered_line;
use fquarry_core::contract::uncertainty::{
    JointWorld, JointWorldId, LatentId, ResidualTerm, StructuralVariantId, UNCERTAINTY_SCHEMA,
    UncertaintyComponent, UncertaintySpec,
};
use fquarry_core::contract::{
    ClaimScope, ComparisonSpecId, CountedActivityId, CountedMember, DerivationRecipeId,
    EvidenceClass, MeasurandFamily, MeasurandId, PopulationGrain, PopulationManifest,
    QuantityClaim, SourceEvidence, SourceRecordId, SumRecipe, ValueState, aggregate_quantities,
};
use fquarry_core::ids::{
    CountedFlowId, GapSetRef, MethodEditionId, PublicCutRef, RevisionId, SimRunId, SimWorldId,
    SiteCalendarId, SupportId, WitnessRef, WorldRef,
};
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::envelope::Envelope;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::noclaim::NoClaimFlags;
use serde_json::{Value, json};
use tempfile::tempdir;

fn invoke(route: &[&str], payload: &Value) -> (Vec<u8>, Envelope<Value>) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("input.json");
    fs::write(&path, serde_json::to_vec(payload).unwrap()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(route)
        .args(["--input", path.to_str().unwrap(), "--json"])
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let (envelope, canonical) = decode_rendered_line(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(i32::from(envelope.exit.as_u8())));
    assert_eq!(envelope.flags, NoClaimFlags::FALSE);
    (canonical, envelope)
}

fn explain(payload: &Value) -> Envelope<Value> {
    invoke(&["claim", "explain", "--show-flip"], payload).1
}

fn source(name: &str, class: EvidenceClass) -> SourceEvidence {
    SourceEvidence {
        record: SourceRecordId::new(name).unwrap(),
        class,
        restrictions: BTreeSet::new(),
        calibration: None,
    }
}

fn numeric(scope: &ClaimScope, name: &str, amount: i128) -> (Value, QuantityClaim) {
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new(name).unwrap(),
            revision: RevisionId::new("v1").unwrap(),
            supersedes: None,
        }],
    };
    let expected = population.digest().unwrap();
    let quantity = Qty::with_basis(ExactRatio::from_integer(amount), scope.basis);
    let evidence = source(name, EvidenceClass::Measured);
    let claim = QuantityClaim::numeric(
        scope.clone(),
        quantity,
        population.clone().resolve(&expected).unwrap(),
        evidence.clone(),
        ValueState::Known,
    )
    .unwrap();
    let input = json!({
        "scope": scope,
        "evidence": evidence,
        "value": {
            "kind": "Numeric", "quantity": quantity,
            "population": population, "expected_population": expected, "state": "Known",
        },
    });
    (input, claim)
}

fn latent(name: &str) -> LatentId {
    LatentId::new(name).unwrap()
}

fn world(name: &str, latents: &[(&str, i128)], probability: Option<ExactRatio>) -> JointWorld {
    JointWorld {
        id: JointWorldId::new(name).unwrap(),
        variant: StructuralVariantId::new("synthetic-variant").unwrap(),
        latents: latents
            .iter()
            .map(|(name, value)| (latent(name), ExactRatio::from_integer(*value)))
            .collect(),
        probability,
    }
}

fn fixture() -> Value {
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: WorldRef::Sim(
            SimRunId::new("decision-run").unwrap(),
            SimWorldId::new("decision-world").unwrap(),
        ),
        valid_at: PosixNanos(10),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(20),
            witness: WitnessRef::new("synthetic-cut-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"1".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("synthetic-calendar").unwrap(),
        source_cut: WireDigest::parse_hex(&"2".repeat(64)).unwrap(),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("synthetic-coverage-witness").unwrap(),
        },
    })
    .unwrap();
    let scope = ClaimScope {
        world: cut.fields().world.clone(),
        cut: cut.id().clone(),
        measurand: MeasurandId::new("synthetic-stock").unwrap(),
        family: MeasurandFamily::Counterfactual {
            comparator: ComparisonSpecId::new("synthetic-stock-comparison").unwrap(),
        },
        method_edition: MethodEditionId::new("synthetic-method").unwrap(),
        support: SupportId::new("synthetic-site-day").unwrap(),
        counted_flow: CountedFlowId::new("dry-stock").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::SaleableProduced,
        },
    };
    let (target_input, target) = numeric(&scope, "target", 160);
    let (x_input, x) = numeric(&scope, "component-x", 0);
    let (y_input, y) = numeric(&scope, "component-y", 0);
    let qty = |amount| Qty::with_basis(ExactRatio::from_integer(amount), scope.basis);
    let model_evidence = source("synthetic-model-evidence", EvidenceClass::Derived);
    let proof = SourceRecordId::new("synthetic-residual-proof").unwrap();
    let root = UncertaintySpec {
        schema: UNCERTAINTY_SCHEMA.into(),
        claim: target.id().clone(),
        scope: scope.clone(),
        components: vec![
            UncertaintyComponent {
                claim: x.id().clone(),
                loadings: BTreeMap::from([(latent("x"), qty(1))]),
            },
            UncertaintyComponent {
                claim: y.id().clone(),
                loadings: BTreeMap::from([(latent("y"), qty(1))]),
            },
        ],
        intercept: qty(160),
        coefficients: BTreeMap::from([
            (x.id().clone(), ExactRatio::from_integer(-1)),
            (y.id().clone(), ExactRatio::from_integer(-1)),
        ]),
        worlds: vec![
            world("anchor", &[("x", 0), ("y", 0)], None),
            world("x-only", &[("x", 60), ("y", 0)], None),
            world("y-only", &[("x", 0), ("y", 60)], None),
        ],
        anchor: JointWorldId::new("anchor").unwrap(),
        probability_law: None,
        evidence: model_evidence.clone(),
        residual: ResidualTerm::ZeroSensitivity {
            proof: proof.clone(),
        },
    };
    json!({
        "schema": "fquarry.claim-query.v1", "synthetic": true,
        "cut": cut, "claims": [target_input], "recipe": null,
        "decision": {
            "expected_root": root.digest().unwrap(), "root": root,
            "requirements": {
                "scope": scope,
                "material_bindings": BTreeMap::from([
                    (x.id().clone(), BTreeSet::from([latent("x")])),
                    (y.id().clone(), BTreeSet::from([latent("y")])),
                ]),
                "variants": [StructuralVariantId::new("synthetic-variant").unwrap()],
                "probability_law": null, "evidence": model_evidence,
                "zero_sensitivity_proofs": [proof],
            },
            "sources": [x_input, y_input], "threshold": qty(60),
        },
    })
}

fn root(payload: &Value) -> UncertaintySpec {
    serde_json::from_value(payload["decision"]["root"].clone()).unwrap()
}

fn replace_root(payload: &mut Value, spec: &UncertaintySpec) {
    payload["decision"]["root"] = json!(spec);
    payload["decision"]["expected_root"] = json!(spec.digest().unwrap());
}

fn boundary(envelope: &Envelope<Value>) -> &Value {
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    &envelope.data.as_ref().unwrap()["flip_analysis"]["visible_decision_boundary"]
}

#[test]
fn command_exposes_exact_joint_reversal_and_coupled_boundary_with_held_inputs() {
    // Stock = 160-x-y; threshold = 60. One-at-a-time minima are +40.
    let mut payload = fixture();
    let envelope = explain(&payload);
    assert_eq!(
        boundary(&envelope)["delta_lower"]["amount"],
        json!({"num": "40", "den": "1"}),
    );
    assert_eq!(boundary(&envelope)["direction"], "Positive");

    // The explicit joint world reveals -20; no Cartesian product is invented.
    let mut spec = root(&payload);
    spec.worlds
        .push(world("joint", &[("x", 60), ("y", 60)], None));
    replace_root(&mut payload, &spec);
    let envelope = explain(&payload);
    let comparison = boundary(&envelope);
    assert_eq!(
        comparison["delta_lower"]["amount"],
        json!({"num": "-20", "den": "1"})
    );
    assert_eq!(
        comparison["delta_upper"]["amount"],
        json!({"num": "100", "den": "1"})
    );
    assert_eq!(comparison["lower_witness"], "joint");
    assert_eq!(comparison["upper_witness"], "anchor");
    assert_eq!(comparison["direction"], "OppositeSigns");
    assert_eq!(comparison["coverage"], "ConditionalOnDeclaredWorlds");
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["projection"]["state"], "Estimated");
    assert_eq!(data["projection"]["evidence"], "Derived");
    assert_eq!(data["input_assurance"], "CallerSuppliedSyntheticInput");
    assert_eq!(data["independent_verification"], false);
    assert_eq!(data["flip_analysis"]["status"], "Available");
    assert!(data["flip_analysis"]["derived_flip_margin"].is_null());
    let held = &data["flip_analysis"]["held_assumptions"][0];
    assert_eq!(held["joint_worlds"].as_array().unwrap().len(), 4);
    assert_eq!(held["source_claims"].as_array().unwrap().len(), 2);
    assert_eq!(
        held["uncertainty_root"],
        payload["decision"]["expected_root"]
    );
    assert_eq!(data["parents"].as_array().unwrap().len(), 3);
    for component in &spec.components {
        assert!(
            data["ancestry"]
                .as_array()
                .unwrap()
                .contains(&json!(component.claim))
        );
    }

    // On the separately declared x+y<=80 worlds, the exact minimum is +20.
    spec.worlds.pop();
    spec.worlds
        .push(world("coupled", &[("x", 60), ("y", 20)], None));
    replace_root(&mut payload, &spec);
    let envelope = explain(&payload);
    assert_eq!(
        boundary(&envelope)["delta_lower"]["amount"],
        json!({"num": "20", "den": "1"}),
    );
    assert_eq!(boundary(&envelope)["direction"], "Positive");

    // Touching the threshold is unresolved, never strict dominance.
    payload["decision"]["threshold"]["amount"] = json!({"num": "80", "den": "1"});
    let envelope = explain(&payload);
    assert_eq!(
        boundary(&envelope)["delta_lower"]["amount"],
        json!({"num": "0", "den": "1"}),
    );
    assert_eq!(boundary(&envelope)["direction"], "Unresolved");
}

fn probability_fixture(shared: bool) -> Value {
    let mut payload = fixture();
    let mut spec = root(&payload);
    let loading = Qty::with_basis(ExactRatio::from_integer(60), spec.scope.basis);
    let law = SourceRecordId::new("synthetic-joint-law").unwrap();
    spec.probability_law = Some(law.clone());
    payload["decision"]["requirements"]["probability_law"] = json!(law);
    if shared {
        for component in &mut spec.components {
            component.loadings = BTreeMap::from([(latent("shared"), loading)]);
            payload["decision"]["requirements"]["material_bindings"][component.claim.as_str()] =
                json!([latent("shared")]);
        }
        spec.worlds = vec![
            world(
                "anchor",
                &[("shared", 0)],
                Some(ExactRatio::new(9, 10).unwrap()),
            ),
            world(
                "tail",
                &[("shared", 1)],
                Some(ExactRatio::new(1, 10).unwrap()),
            ),
        ];
    } else {
        spec.components[0].loadings = BTreeMap::from([(latent("x"), loading)]);
        spec.components[1].loadings = BTreeMap::from([(latent("y"), loading)]);
        spec.worlds = vec![
            world(
                "anchor",
                &[("x", 0), ("y", 0)],
                Some(ExactRatio::new(81, 100).unwrap()),
            ),
            world(
                "x-only",
                &[("x", 1), ("y", 0)],
                Some(ExactRatio::new(9, 100).unwrap()),
            ),
            world(
                "y-only",
                &[("x", 0), ("y", 1)],
                Some(ExactRatio::new(9, 100).unwrap()),
            ),
            world(
                "joint",
                &[("x", 1), ("y", 1)],
                Some(ExactRatio::new(1, 100).unwrap()),
            ),
        ];
    }
    replace_root(&mut payload, &spec);
    payload
}

#[test]
fn shared_latent_probability_is_not_independence_and_unquantified_residual_withholds_it() {
    let shared = explain(&probability_fixture(true));
    assert_eq!(
        boundary(&shared)["negative_probability"],
        json!({"num": "1", "den": "10"}),
    );
    let independent = explain(&probability_fixture(false));
    assert_eq!(
        boundary(&independent)["negative_probability"],
        json!({"num": "1", "den": "100"}),
    );

    let mut payload = probability_fixture(true);
    let mut spec = root(&payload);
    spec.residual = ResidualTerm::Unquantified {
        gaps: GapSetRef::new("synthetic-unmeasured-mechanism").unwrap(),
    };
    replace_root(&mut payload, &spec);
    let envelope = explain(&payload);
    let comparison = boundary(&envelope);
    assert_eq!(
        envelope.data.as_ref().unwrap()["projection"]["state"],
        "Indeterminate"
    );
    assert_eq!(comparison["direction"], "OppositeSigns");
    for key in [
        "probability_law",
        "positive_probability",
        "negative_probability",
        "zero_probability",
    ] {
        assert!(comparison[key].is_null(), "{key}");
    }
}

#[test]
fn independently_supplied_root_bindings_and_anchor_are_required() {
    let mut bad_digest = fixture();
    bad_digest["decision"]["expected_root"] = json!("0".repeat(64));
    let envelope = explain(&bad_digest);
    assert_eq!(envelope.exit.as_u8(), 8);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-234");

    let mut missing_binding = fixture();
    missing_binding["decision"]["requirements"]["material_bindings"] = json!({});
    let mut bad_anchor = fixture();
    let mut spec = root(&bad_anchor);
    spec.intercept = Qty::with_basis(ExactRatio::from_integer(159), spec.scope.basis);
    replace_root(&mut bad_anchor, &spec);
    for payload in [missing_binding, bad_anchor] {
        let envelope = explain(&payload);
        assert_eq!(envelope.exit.as_u8(), 3);
        assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-202");
        assert!(envelope.data.is_none());
    }

    let mut non_sim = fixture();
    non_sim["decision"]["requirements"]["scope"]["world"] =
        json!(WorldRef::Reality(PublicCutRef::new("public-cut").unwrap()));
    let envelope = explain(&non_sim);
    assert_eq!(envelope.exit.as_u8(), 7);
    assert_eq!(envelope.refusal.unwrap().code, "FQUARRY-REF-307");
}

#[test]
fn model_and_cancelled_source_restrictions_hide_every_detail_before_refusals() {
    let mut model = fixture();
    model["decision"]["root"]["evidence"]["restrictions"] = json!(["private-model"]);
    let mut requirements = fixture();
    requirements["decision"]["requirements"]["evidence"]["restrictions"] = json!(["private-model"]);
    let mut cancelled = fixture();
    let mut spec = root(&cancelled);
    spec.coefficients.insert(
        spec.components[0].claim.clone(),
        ExactRatio::from_integer(0),
    );
    replace_root(&mut cancelled, &spec);
    cancelled["decision"]["sources"][0]["evidence"]["restrictions"] = json!(["private-input"]);
    // Inconsistent private digests and bases must not leak the failed operand.
    cancelled["decision"]["sources"][0]["value"]["expected_population"] = json!("0".repeat(64));
    cancelled["decision"]["threshold"]["basis"]["unit"] = json!(TonUnit::Metric);
    let mut suppressed = fixture();
    suppressed["decision"]["sources"][1]["value"] =
        json!({"kind": "Missing", "state": "Suppressed"});
    let mut previous_bytes = None;
    for payload in [model, requirements, cancelled, suppressed] {
        let (bytes, envelope) = invoke(&["claim", "explain", "--show-flip"], &payload);
        assert_eq!(envelope.exit.as_u8(), 0);
        assert_eq!(envelope.data, Some(json!({"state": "Redacted"})));
        assert!(envelope.as_of.cut_id.is_none());
        assert!(envelope.as_of.committed_head.is_none());
        if let Some(previous) = &previous_bytes {
            assert_eq!(&bytes, previous);
        }
        previous_bytes = Some(bytes);
    }
}

#[test]
fn aliases_legacy_inputs_and_unrequested_view_keep_their_contracts() {
    let payload = fixture();
    let (explain_bytes, _) = invoke(&["claim", "explain", "--show-flip"], &payload);
    let (why_bytes, _) = invoke(&["claim", "why", "--show-flip"], &payload);
    assert_eq!(explain_bytes, why_bytes);
    let (_, plain) = invoke(&["claim", "explain"], &payload);
    assert_eq!(plain.exit.as_u8(), 0);
    let data = plain.data.unwrap();
    assert_eq!(data["projection"]["state"], "Estimated");
    assert_eq!(data["flip_analysis"]["status"], "NotRequested");
    assert!(data["flip_analysis"]["visible_decision_boundary"].is_null());

    let mut legacy = fixture();
    legacy.as_object_mut().unwrap().remove("decision");
    let envelope = explain(&legacy);
    assert_eq!(envelope.exit.as_u8(), 0);
    let data = envelope.data.unwrap();
    assert_eq!(data["projection"]["state"], "Known");
    assert_eq!(data["flip_analysis"]["status"], "Unavailable");
    assert_eq!(data["flip_analysis"]["held_assumptions"], json!([]));
}

#[test]
fn decision_root_binds_an_aggregated_target_and_preserves_all_parent_ancestry() {
    let mut payload = fixture();
    let mut spec = root(&payload);
    let (a_input, a) = numeric(&spec.scope, "part-a", 80);
    let (b_input, b) = numeric(&spec.scope, "part-b", 80);
    let recipe = SumRecipe {
        id: DerivationRecipeId::new("synthetic-target-sum").unwrap(),
        scope: spec.scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    };
    let combined = aggregate_quantities(&recipe, &[&a, &b]).unwrap();
    spec.claim = combined.id().clone();
    payload["claims"] = json!([a_input, b_input]);
    payload["recipe"] = json!(recipe);
    replace_root(&mut payload, &spec);
    let envelope = explain(&payload);
    assert_eq!(
        boundary(&envelope)["delta_lower"]["amount"],
        json!({"num": "40", "den": "1"}),
    );
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["projection"]["id"], json!(combined.id()));
    assert_eq!(
        data["projection"]["value"]["amount"],
        json!({"num": "160", "den": "1"})
    );
    assert_eq!(data["parents"].as_array().unwrap().len(), 4);
    for claim in [a, b] {
        assert!(
            data["ancestry"]
                .as_array()
                .unwrap()
                .contains(&json!(claim.id()))
        );
    }
    for component in &spec.components {
        assert!(
            data["ancestry"]
                .as_array()
                .unwrap()
                .contains(&json!(component.claim))
        );
    }
}

fn evidence_fixture() -> Value {
    fquarry_cli::catalog::evidence_decision_example()
}

fn exact(amount: i128) -> Value {
    json!({"num": amount.to_string(), "den": "1"})
}

#[test]
fn documented_evidence_example_computes_ka26_through_the_real_command() {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(["robot-docs", "schemas", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let (docs, _) = decode_rendered_line(&output.stdout).unwrap();
    let payload = &docs.data.as_ref().unwrap()["claim_decision"]["evidence_example"];
    assert_eq!(payload, &evidence_fixture());
    let envelope = explain(payload);
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    let evidence = &data["evidence_value"];
    assert_eq!(evidence["status"], "ConditionalOnDeclaredWorlds");
    assert_eq!(evidence["recommendation_withheld"], true);
    assert_eq!(
        evidence["uncertainty_root"],
        payload["decision"]["expected_root"]
    );
    assert_eq!(
        evidence["held_assumptions"],
        payload["decision"]["evidence_study"]["study"]
    );
    let evaluation = &evidence["evaluation"];
    assert_eq!(evaluation["policy_class"], "DeterministicObservable");
    assert_eq!(evaluation["selected"], "Study");
    assert_eq!(evaluation["no_study"]["action"], "fallback");
    assert_eq!(evaluation["no_study"]["worst_regret"]["amount"], exact(200));
    assert_eq!(
        evaluation["with_study"]["outcome_actions"],
        json!({"positive":"act", "negative":"fallback"})
    );
    assert_eq!(
        evaluation["with_study"]["state_regrets"]["H"]["amount"],
        exact(10)
    );
    assert_eq!(
        evaluation["with_study"]["state_regrets"]["L"]["amount"],
        exact(60)
    );
    assert_eq!(
        evaluation["with_study"]["worst_regret_after_cost"]["amount"],
        exact(110)
    );
    assert_eq!(evaluation["net_regret_reduction"]["amount"], exact(90));
    assert_eq!(evaluation["confers_side_effect_authority"], false);
    for branch in evaluation["branches"].as_array().unwrap() {
        assert_eq!(branch["compatible_worlds"], json!(["H", "L"]));
    }
    assert_eq!(data["input_assurance"], "CallerSuppliedSyntheticInput");
    assert_eq!(data["independent_verification"], false);
    assert!(
        data["source_records"]
            .as_array()
            .unwrap()
            .contains(&payload["decision"]["evidence_study"]["evidence"]["record"])
    );
}

#[test]
fn evidence_model_cannot_change_the_decision_cut_world_roster_or_money_basis() {
    let mut wrong_root = evidence_fixture();
    wrong_root["decision"]["evidence_study"]["expected_root"] = json!("0".repeat(64));
    let mut omitted_world = evidence_fixture();
    omitted_world["decision"]["evidence_study"]["study"]["states"]
        .as_array_mut()
        .unwrap()
        .pop();
    let mut duplicate_world = evidence_fixture();
    duplicate_world["decision"]["evidence_study"]["study"]["states"][1]["world"] = json!("H");
    let mut wrong_instant = evidence_fixture();
    wrong_instant["decision"]["evidence_study"]["study"]["decision_at"] = json!("11");
    let mut wrong_basis = evidence_fixture();
    wrong_basis["decision"]["evidence_study"]["study"]["cost"]["basis"]["price_date"] = json!("9");
    let mut missing_likelihood = evidence_fixture();
    missing_likelihood["decision"]["evidence_study"]["study"]["outcomes"][0]["likelihoods"]
        .as_object_mut()
        .unwrap()
        .remove("L");
    let mut insufficient_budget = evidence_fixture();
    insufficient_budget["decision"]["evidence_study"]["study"]["max_policies"] = json!(1);
    let mut invented_prior = evidence_fixture();
    invented_prior["decision"]["evidence_study"]["study"]["criterion"] = json!("BayesExpected");
    for (payload, code, exit) in [
        (wrong_root, "FQUARRY-REF-234", 8),
        (omitted_world, "FQUARRY-REF-202", 3),
        (duplicate_world, "FQUARRY-REF-202", 3),
        (wrong_instant, "FQUARRY-REF-202", 3),
        (wrong_basis, "FQUARRY-REF-104", 3),
        (missing_likelihood, "FQUARRY-REF-202", 3),
        (insufficient_budget, "FQUARRY-REF-202", 3),
        (invented_prior, "FQUARRY-REF-202", 3),
    ] {
        let envelope = explain(&payload);
        assert_eq!(
            envelope.exit.as_u8(),
            exit,
            "{code}: {:?}",
            envelope.refusal
        );
        assert_eq!(envelope.refusal.unwrap().code, code);
    }
}

#[test]
fn a_claims_calibration_status_reaches_the_answer_and_a_contradicting_one_is_refused() {
    let mut claim = fixture();
    claim["decision"] = Value::Null;
    let before = explain(&claim).data.unwrap();
    assert!(before["projection"].get("calibration").is_none());
    claim["claims"][0]["evidence"]["class"] = json!("ModelledUncalibrated");
    claim["claims"][0]["evidence"]["calibration"] = json!("HindcastOnly");
    let shown = explain(&claim);
    assert_eq!(shown.exit.as_u8(), 0, "{:?}", shown.refusal);
    let projection = &shown.data.as_ref().unwrap()["projection"];
    assert_eq!(projection["evidence"], "ModelledUncalibrated");
    assert_eq!(projection["calibration"], json!(["HindcastOnly"]));
    assert_ne!(projection["id"], before["projection"]["id"]);

    claim["claims"][0]["evidence"]["class"] = json!("ModelledCalibrated");
    let mut study = evidence_fixture();
    study["decision"]["evidence_study"]["evidence"]["class"] = json!("ModelledCalibrated");
    for payload in [claim, study] {
        let refused = explain(&payload);
        assert_eq!(refused.exit.as_u8(), 8);
        assert_eq!(refused.refusal.unwrap().code, "FQUARRY-REF-234");
    }
}

#[test]
fn restricted_evidence_study_hides_diagnostics_and_all_policy_details() {
    let mut hidden = evidence_fixture();
    hidden["decision"]["evidence_study"]["evidence"]["restrictions"] = json!(["private-study"]);
    hidden["decision"]["evidence_study"]["expected_root"] = json!("0".repeat(64));
    hidden["decision"]["evidence_study"]["study"]["max_policies"] = json!(0);
    let (first_bytes, envelope) = invoke(&["claim", "explain", "--show-flip"], &hidden);
    assert_eq!(envelope.exit.as_u8(), 0);
    assert_eq!(envelope.data, Some(json!({"state":"Redacted"})));
    assert!(envelope.as_of.cut_id.is_none());
    hidden["decision"]["evidence_study"]["study"]["cost"]["amount"] = exact(-500);
    let (second_bytes, _) = invoke(&["claim", "explain", "--show-flip"], &hidden);
    assert_eq!(first_bytes, second_bytes);
}

#[test]
fn residual_uncertainty_keeps_evidence_result_indeterminate_and_non_authorizing() {
    let mut payload = evidence_fixture();
    let mut spec = root(&payload);
    spec.residual = ResidualTerm::Unquantified {
        gaps: GapSetRef::new("unresolved-payoff-support").unwrap(),
    };
    replace_root(&mut payload, &spec);
    payload["decision"]["evidence_study"]["expected_root"] = json!(spec.digest().unwrap());
    let envelope = explain(&payload);
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.unwrap();
    assert_eq!(data["projection"]["state"], "Indeterminate");
    assert_eq!(data["evidence_value"]["status"], "Indeterminate");
    assert_eq!(data["evidence_value"]["recommendation_withheld"], true);
    assert_eq!(
        data["evidence_value"]["selection_admission"],
        "DescriptiveOnly"
    );
    assert_eq!(
        data["evidence_value"]["evaluation"]["coverage"],
        "ConditionalOnDeclaredWorlds"
    );
}

#[test]
fn evidence_read_aliases_order_and_optional_legacy_input_remain_stable() {
    let payload = evidence_fixture();
    let (explain_bytes, _) = invoke(&["claim", "explain", "--show-flip"], &payload);
    let (why_bytes, _) = invoke(&["claim", "why", "--show-flip"], &payload);
    assert_eq!(explain_bytes, why_bytes);
    let (_, plain) = invoke(&["claim", "explain"], &payload);
    let original = &plain.data.as_ref().unwrap()["evidence_value"];
    assert!(original["held_assumptions"].is_null());
    let mut reordered = payload.clone();
    for key in ["states", "actions", "outcomes"] {
        reordered["decision"]["evidence_study"]["study"][key]
            .as_array_mut()
            .unwrap()
            .reverse();
    }
    let (_, permuted) = invoke(&["claim", "show"], &reordered);
    assert_eq!(&permuted.data.as_ref().unwrap()["evidence_value"], original);
    let mut without_study = payload;
    without_study["decision"]
        .as_object_mut()
        .unwrap()
        .remove("evidence_study");
    let (_, legacy) = invoke(&["claim", "explain"], &without_study);
    assert_eq!(legacy.exit.as_u8(), 0);
    assert!(
        legacy
            .data
            .as_ref()
            .unwrap()
            .get("evidence_value")
            .is_none()
    );
}
