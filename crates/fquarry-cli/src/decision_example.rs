//! Complete synthetic KA-AGG-26 input for the existing claim read contract.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::contract::evidence_value::{
    EvidenceOutcome, EvidencePolicyClass, EvidenceState, FINITE_EVIDENCE_SCHEMA,
    FiniteEvidenceStudy,
};
use fquarry_core::contract::uncertainty::{
    JointWorld, JointWorldId, LatentId, ResidualTerm, StructuralVariantId, UNCERTAINTY_SCHEMA,
    UncertaintyComponent, UncertaintySpec,
};
use fquarry_core::contract::{
    ClaimScope, ComparisonSpecId, CountedActivityId, CountedMember, EvidenceClass,
    EvidenceValueCriterion, MeasurandFamily, MeasurandId, PopulationGrain, PopulationManifest,
    QuantityClaim, SourceEvidence, SourceRecordId, ValueState,
};
use fquarry_core::ids::{
    CountedFlowId, MethodEditionId, RevisionId, SimRunId, SimWorldId, SiteCalendarId, SupportId,
    WitnessRef, WorldRef,
};
use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
};
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use serde_json::{Value, json};

fn source(name: &str) -> SourceEvidence {
    SourceEvidence {
        record: SourceRecordId::new(name).expect("static example source"),
        class: EvidenceClass::Assertion,
        restrictions: BTreeSet::new(),
        calibration: None,
    }
}

fn numeric(scope: &ClaimScope, name: &str, amount: i128) -> (Value, QuantityClaim) {
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new(name).expect("static example activity"),
            revision: RevisionId::new("v1").expect("static example revision"),
            supersedes: None,
        }],
    };
    let expected = population.digest().expect("bounded example population");
    let quantity = Qty::with_basis(ExactRatio::from_integer(amount), scope.basis);
    let evidence = source(name);
    let claim = QuantityClaim::numeric(
        scope.clone(),
        quantity,
        population
            .clone()
            .resolve(&expected)
            .expect("example digest"),
        evidence.clone(),
        ValueState::Estimated,
    )
    .expect("consistent example quantity");
    (
        json!({
            "scope": scope,
            "evidence": evidence,
            "value": {
                "kind": "Numeric", "quantity": quantity, "population": population,
                "expected_population": expected, "state": "Estimated",
            },
        }),
        claim,
    )
}

pub(crate) fn claim_query() -> Value {
    let digest = |label: &str| {
        WireDigest::parse_hex(&blake3::hash(label.as_bytes()).to_hex())
            .expect("BLAKE3 digest encoding")
    };
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: WorldRef::Sim(
            SimRunId::new("synthetic-evidence-run").expect("static run"),
            SimWorldId::new("synthetic-evidence-world").expect("static world"),
        ),
        valid_at: PosixNanos(10),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(10),
            witness: WitnessRef::new("synthetic-cut-witness").expect("static witness"),
        },
        recorded_head: digest("synthetic-evidence-example-head"),
        calendar: SiteCalendarId::new("synthetic-calendar").expect("static calendar"),
        source_cut: digest("synthetic-evidence-example-source-cut"),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("synthetic-coverage-witness").expect("static witness"),
        },
    })
    .expect("consistent synthetic cut");
    let scope = ClaimScope {
        world: cut.fields().world.clone(),
        cut: cut.id().clone(),
        measurand: MeasurandId::new("synthetic-available-stock").expect("static measurand"),
        family: MeasurandFamily::Counterfactual {
            comparator: ComparisonSpecId::new("synthetic-stock-comparison")
                .expect("static comparator"),
        },
        method_edition: MethodEditionId::new("synthetic-method-v1").expect("static method"),
        support: SupportId::new("synthetic-site-day").expect("static support"),
        counted_flow: CountedFlowId::new("synthetic-dry-stock").expect("static flow"),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::SaleableProduced,
        },
    };
    let (target_input, target) = numeric(&scope, "synthetic-target", 1400);
    let (shortfall_input, shortfall) = numeric(&scope, "synthetic-shortfall", 0);
    let latent = LatentId::new("shortfall").expect("static latent");
    let variant = StructuralVariantId::new("synthetic-variant").expect("static variant");
    let h = JointWorldId::new("H").expect("static world");
    let l = JointWorldId::new("L").expect("static world");
    let proof = SourceRecordId::new("synthetic-zero-residual-premise").expect("static proof");
    let model_evidence = source("synthetic-model-premise");
    let root = UncertaintySpec {
        schema: UNCERTAINTY_SCHEMA.into(),
        claim: target.id().clone(),
        scope: scope.clone(),
        components: vec![UncertaintyComponent {
            claim: shortfall.id().clone(),
            loadings: BTreeMap::from([(
                latent.clone(),
                Qty::with_basis(ExactRatio::from_integer(1), scope.basis),
            )]),
        }],
        intercept: Qty::with_basis(ExactRatio::from_integer(1400), scope.basis),
        coefficients: BTreeMap::from([(shortfall.id().clone(), ExactRatio::from_integer(-1))]),
        worlds: vec![
            JointWorld {
                id: h.clone(),
                variant: variant.clone(),
                latents: BTreeMap::from([(latent.clone(), ExactRatio::from_integer(0))]),
                probability: None,
            },
            JointWorld {
                id: l.clone(),
                variant: variant.clone(),
                latents: BTreeMap::from([(latent.clone(), ExactRatio::from_integer(1400))]),
                probability: None,
            },
        ],
        anchor: h.clone(),
        probability_law: None,
        evidence: model_evidence.clone(),
        residual: ResidualTerm::ZeroSensitivity {
            proof: proof.clone(),
        },
    };
    let expected_root = root.digest().expect("bounded synthetic uncertainty model");
    let money_basis = MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").expect("static unit"),
        Currency::new("USD").expect("static currency"),
        2,
        PosixNanos(10),
        "synthetic-common-cash-date",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .expect("explicit example money basis");
    let money = |amount| ExactMoney::new(money_basis.clone(), ExactRatio::from_integer(amount));
    let actions = BTreeSet::from(["act".to_owned(), "fallback".to_owned()]);
    // These are stipulated synthetic utilities on one common basis, not a price
    // inferred from the quantity threshold or a claim of operational feasibility.
    let study = FiniteEvidenceStudy {
        schema: FINITE_EVIDENCE_SCHEMA.into(),
        criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
        policy_class: EvidencePolicyClass::DeterministicObservable,
        decision_at: PosixNanos(10),
        exercise_deadline: PosixNanos(30),
        actions: actions.iter().cloned().collect(),
        fallback_action: "fallback".into(),
        no_study_actions: actions.clone(),
        states: vec![
            EvidenceState {
                world: h.clone(),
                payoffs: BTreeMap::from([
                    ("act".into(), money(200)),
                    ("fallback".into(), money(0)),
                ]),
                lawful_actions: actions.clone(),
            },
            EvidenceState {
                world: l.clone(),
                payoffs: BTreeMap::from([
                    ("act".into(), money(-1200)),
                    ("fallback".into(), money(0)),
                ]),
                lawful_actions: actions.clone(),
            },
        ],
        outcomes: vec![
            EvidenceOutcome {
                id: "positive".into(),
                available_at: PosixNanos(20),
                likelihoods: BTreeMap::from([
                    (h.clone(), ExactRatio::new(19, 20).expect("exact accuracy")),
                    (l.clone(), ExactRatio::new(1, 20).expect("exact accuracy")),
                ]),
                available_actions: actions.clone(),
            },
            EvidenceOutcome {
                id: "negative".into(),
                available_at: PosixNanos(20),
                likelihoods: BTreeMap::from([
                    (h, ExactRatio::new(1, 20).expect("exact accuracy")),
                    (l, ExactRatio::new(19, 20).expect("exact accuracy")),
                ]),
                available_actions: actions,
            },
        ],
        cost: money(50),
        max_policies: 16,
    };
    json!({
        "schema": "fquarry.claim-query.v1", "synthetic": true,
        "cut": cut, "claims": [target_input], "recipe": null,
        "decision": {
            "root": root, "expected_root": expected_root,
            "requirements": {
                "scope": scope,
                "material_bindings": BTreeMap::from([(shortfall.id().clone(), BTreeSet::from([latent]))]),
                "variants": [variant], "probability_law": null,
                "evidence": model_evidence, "zero_sensitivity_proofs": [proof],
            },
            "sources": [shortfall_input],
            "threshold": Qty::with_basis(ExactRatio::from_integer(1200), scope.basis),
            "evidence_study": {
                "expected_root": expected_root,
                "evidence": source("synthetic-diagnostic-and-payoff-premises"),
                "study": study,
            },
        },
    })
}
