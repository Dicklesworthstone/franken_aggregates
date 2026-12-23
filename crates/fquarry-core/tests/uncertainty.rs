//! Exact, synthetic finite-support controls for BD-006. The extrema below are
//! derived by substituting the stated worlds, never by another candidate run.
//! Enumerated worlds are not evidence of continuous-domain or target coverage.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::contract::uncertainty::*;
use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}
fn integer(value: i128) -> ExactRatio {
    ExactRatio::from_integer(value)
}
fn latent(id: &str) -> LatentId {
    LatentId::new(id).unwrap()
}
fn variant() -> StructuralVariantId {
    StructuralVariantId::new("synthetic-variant").unwrap()
}
fn record(id: &str) -> SourceRecordId {
    SourceRecordId::new(id).unwrap()
}
fn source_evidence(id: &str) -> SourceEvidence {
    SourceEvidence {
        record: record(id),
        class: EvidenceClass::Measured,
        restrictions: BTreeSet::new(),
        calibration: None,
    }
}
fn cut() -> EvidenceCut {
    EvidenceCut::new(EvidenceCutFields {
        world: WorldRef::Sim(
            SimRunId::new("run-1").unwrap(),
            SimWorldId::new("world-1").unwrap(),
        ),
        valid_at: PosixNanos(10),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(20),
            witness: WitnessRef::new("cutoff-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"1".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("calendar-v1").unwrap(),
        source_cut: WireDigest::parse_hex(&"2".repeat(64)).unwrap(),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("coverage-witness").unwrap(),
        },
    })
    .unwrap()
}
fn scope() -> ClaimScope {
    let cut = cut();
    ClaimScope {
        world: cut.fields().world.clone(),
        cut: cut.id().clone(),
        measurand: MeasurandId::new("synthetic-dry-stock").unwrap(),
        family: MeasurandFamily::Counterfactual {
            comparator: ComparisonSpecId::new("stock-scenario-v1").unwrap(),
        },
        method_edition: MethodEditionId::new("synthetic-model-v1").unwrap(),
        support: SupportId::new("synthetic-site:day-1").unwrap(),
        counted_flow: CountedFlowId::new("dry-stock").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::SaleableProduced,
        },
    }
}
fn qty(value: i128) -> Qty {
    Qty::with_basis(integer(value), scope().basis)
}
fn claim(scope: &ClaimScope, name: &str, value: i128, evidence: SourceEvidence) -> QuantityClaim {
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new(name).unwrap(),
            revision: RevisionId::new("v1").unwrap(),
            supersedes: None,
        }],
    };
    let digest = population.digest().unwrap();
    QuantityClaim::numeric(
        scope.clone(),
        Qty::with_basis(integer(value), scope.basis),
        population.resolve(&digest).unwrap(),
        evidence,
        ValueState::Known,
    )
    .unwrap()
}
fn world(id: &str, values: &[(&str, i128)], probability: Option<ExactRatio>) -> JointWorld {
    JointWorld {
        id: JointWorldId::new(id).unwrap(),
        variant: variant(),
        latents: values
            .iter()
            .map(|(id, value)| (latent(id), integer(*value)))
            .collect(),
        probability,
    }
}

struct Fixture {
    target: QuantityClaim,
    x: QuantityClaim,
    y: QuantityClaim,
    spec: UncertaintySpec,
    requirements: UncertaintyRequirements,
}

impl Fixture {
    fn new() -> Self {
        Self::with_x_evidence(source_evidence("source-x"))
    }
    fn with_x_evidence(x_evidence: SourceEvidence) -> Self {
        Self::with_scope(scope(), x_evidence)
    }
    fn with_scope(scope: ClaimScope, x_evidence: SourceEvidence) -> Self {
        let qty = |value| Qty::with_basis(integer(value), scope.basis);
        let x = claim(&scope, "component-x", 0, x_evidence);
        let y = claim(&scope, "component-y", 0, source_evidence("source-y"));
        let target = claim(&scope, "target", 160, source_evidence("source-target"));
        let proof = record("admitted-synthetic-residual-proof");
        let evidence = SourceEvidence {
            class: EvidenceClass::Derived,
            ..source_evidence("model-evidence")
        };
        let spec = UncertaintySpec {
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
                (x.id().clone(), integer(-1)),
                (y.id().clone(), integer(-1)),
            ]),
            worlds: vec![
                world("anchor", &[("x", 0), ("y", 0)], None),
                world("x-only", &[("x", 60), ("y", 0)], None),
                world("y-only", &[("x", 0), ("y", 60)], None),
                world("joint", &[("x", 60), ("y", 60)], None),
            ],
            anchor: JointWorldId::new("anchor").unwrap(),
            probability_law: None,
            evidence: evidence.clone(),
            residual: ResidualTerm::ZeroSensitivity {
                proof: proof.clone(),
            },
        };
        let requirements = UncertaintyRequirements {
            scope,
            material_bindings: BTreeMap::from([
                (x.id().clone(), BTreeSet::from([latent("x")])),
                (y.id().clone(), BTreeSet::from([latent("y")])),
            ]),
            variants: BTreeSet::from([variant()]),
            probability_law: None,
            evidence,
            zero_sensitivity_proofs: BTreeSet::from([proof]),
        };
        Self {
            target,
            x,
            y,
            spec,
            requirements,
        }
    }
    fn resolve(&self) -> Result<ResolvedUncertainty, UncertaintyError> {
        self.spec.clone().resolve(
            &self.spec.digest()?,
            &self.requirements,
            &[&self.x, &self.y],
        )
    }
    fn decision(&self) -> Result<DecisionClaim, UncertaintyError> {
        DecisionClaim::admit(&self.target, &[self.resolve()?])
    }
    fn project(&self, threshold: i128) -> DecisionProjection {
        self.decision()
            .unwrap()
            .project_at_cut(&scope(), &cut(), &BTreeSet::new(), qty(threshold))
            .unwrap()
    }
}

#[test]
fn joint_worlds_find_the_reversal_missed_by_one_at_a_time_cases() {
    // Finite mass analogue of KA-AGG-36: stock=160-x-y, target=60, so
    // delta=100-x-y. These are finite supplied worlds, not an LP box certificate.
    let mut f = Fixture::new();
    f.spec.worlds.retain(|w| w.id.as_str() != "joint");
    let one_at_a_time = f.project(60).comparison.unwrap();
    assert_eq!(one_at_a_time.delta_lower.amount(), integer(40));
    assert_eq!(one_at_a_time.delta_upper.amount(), integer(100));
    assert_eq!(one_at_a_time.direction, ThresholdDirection::Positive);

    f.spec
        .worlds
        .push(world("joint", &[("x", 60), ("y", 60)], None));
    let joint = f.project(60).comparison.unwrap();
    assert_eq!(joint.delta_lower.amount(), integer(-20));
    assert_eq!(joint.delta_upper.amount(), integer(100));
    assert_eq!(joint.lower_witness.as_str(), "joint");
    assert_eq!(joint.direction, ThresholdDirection::OppositeSigns);
    assert_eq!(joint.coverage, FiniteCoverage::ConditionalOnDeclaredWorlds);
    assert!(joint.negative_probability.is_none());

    f.spec.worlds.retain(|w| w.id.as_str() != "joint");
    f.spec
        .worlds
        .push(world("limited-xy", &[("x", 60), ("y", 20)], None));
    f.spec
        .worlds
        .push(world("limited-yx", &[("x", 20), ("y", 60)], None));
    let limited = f.project(60).comparison.unwrap();
    assert_eq!(limited.delta_lower.amount(), integer(20));
    assert_eq!(limited.direction, ThresholdDirection::Positive);
    assert_eq!(
        limited.coverage,
        FiniteCoverage::ConditionalOnDeclaredWorlds
    );
}

#[test]
fn shared_tail_is_one_tenth_and_never_a_product_of_marginals() {
    let mut f = Fixture::new();
    for component in &mut f.spec.components {
        component.loadings = BTreeMap::from([(latent("B"), qty(60))]);
    }
    for binding in f.requirements.material_bindings.values_mut() {
        *binding = BTreeSet::from([latent("B")]);
    }
    f.spec.probability_law = Some(record("admitted-shared-bernoulli"));
    f.requirements.probability_law = f.spec.probability_law.clone();
    f.spec.worlds = vec![
        world("anchor", &[("B", 0)], Some(ratio(9, 10))),
        world("tail", &[("B", 1)], Some(ratio(1, 10))),
    ];
    let shared = f.project(60).comparison.unwrap();
    assert_eq!(shared.negative_probability, Some(ratio(1, 10)));
    assert_eq!(shared.positive_probability, Some(ratio(9, 10)));
    assert_eq!(shared.zero_probability, Some(integer(0)));

    // A candidate cannot split the same required latent into two independent IDs.
    f.spec.components[1].loadings = BTreeMap::from([(latent("independent-copy"), qty(60))]);
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);

    let mut independent = Fixture::new();
    for component in &mut independent.spec.components {
        for loading in component.loadings.values_mut() {
            *loading = qty(60);
        }
    }
    independent.spec.probability_law = Some(record("admitted-independent-bernoulli"));
    independent.requirements.probability_law = independent.spec.probability_law.clone();
    independent.spec.worlds = vec![
        world("anchor", &[("x", 0), ("y", 0)], Some(ratio(81, 100))),
        world("x-only", &[("x", 1), ("y", 0)], Some(ratio(9, 100))),
        world("y-only", &[("x", 0), ("y", 1)], Some(ratio(9, 100))),
        world("joint", &[("x", 1), ("y", 1)], Some(ratio(1, 100))),
    ];
    assert_eq!(
        independent
            .project(60)
            .comparison
            .unwrap()
            .negative_probability,
        Some(ratio(1, 100))
    );
}

#[test]
fn a_decision_requires_exactly_one_root_matching_claim_and_anchor() {
    let f = Fixture::new();
    let root = f.resolve().unwrap();
    for roots in [vec![], vec![root.clone(), root.clone()]] {
        let error = DecisionClaim::admit(&f.target, &roots).unwrap_err();
        assert_eq!(error.code(), FQUARRY_REF_202);
        assert_eq!(error.exit_code(), 3);
    }
    assert!(DecisionClaim::admit(&f.target, std::slice::from_ref(&root)).is_ok());
    assert_eq!(
        DecisionClaim::admit(&f.x, &[root]).unwrap_err().code(),
        FQUARRY_REF_202
    );
    let mut wrong_anchor = Fixture::new();
    wrong_anchor.spec.intercept = qty(161);
    assert_eq!(wrong_anchor.decision().unwrap_err().code(), FQUARRY_REF_202);
}

#[test]
fn every_scope_axis_is_bound_and_source_mass_basis_cannot_be_relabelled() {
    let mut scopes = Vec::new();
    let mut s = scope();
    s.world = WorldRef::Reality(PublicCutRef::new("public-cut").unwrap());
    scopes.push(s);
    let mut s = scope();
    s.world = WorldRef::Sim(
        SimRunId::new("other-run").unwrap(),
        SimWorldId::new("world-1").unwrap(),
    );
    scopes.push(s);
    let mut s = scope();
    s.support = SupportId::new("other-site").unwrap();
    scopes.push(s);
    let mut s = scope();
    s.cut = EvidenceCutId::new("other-cut").unwrap();
    scopes.push(s);
    let mut s = scope();
    s.counted_flow = CountedFlowId::new("other-flow").unwrap();
    scopes.push(s);
    let mut s = scope();
    s.measurand = MeasurandId::new("other-measurand").unwrap();
    scopes.push(s);
    let mut s = scope();
    s.method_edition = MethodEditionId::new("other-method").unwrap();
    scopes.push(s);
    let mut s = scope();
    s.family = MeasurandFamily::World {
        operator: ObservationOperatorId::new("scale").unwrap(),
    };
    scopes.push(s);
    let mut s = scope();
    s.basis.unit = TonUnit::Metric;
    scopes.push(s);
    let mut s = scope();
    s.basis.state = MassState::AsWeighedWet;
    scopes.push(s);
    let mut s = scope();
    s.basis.denominator = TonDenominator::ShippedExternal;
    scopes.push(s);
    for changed in scopes {
        let mut f = Fixture::new();
        f.spec.scope = changed;
        assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
    }
    let mut f = Fixture::new();
    f.spec.scope.support = SupportId::new("other-site").unwrap();
    f.requirements.scope = f.spec.scope.clone();
    // Matching declarations cannot launder the source claims' original scope.
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
}

#[test]
fn unquantified_residual_and_absent_probability_remain_explicitly_indeterminate() {
    let mut f = Fixture::new();
    f.spec.worlds = vec![world("anchor", &[("x", 0), ("y", 0)], Some(integer(1)))];
    f.spec.probability_law = Some(record("single-world-law"));
    f.requirements.probability_law = f.spec.probability_law.clone();
    for residual in [
        ResidualTerm::Unquantified {
            gaps: GapSetRef::new("unmeasured-breakdown").unwrap(),
        },
        ResidualTerm::Contamination {
            class: record("residual-class"),
            epsilon: ProbabilityInterval {
                lower: integer(0),
                upper: ratio(1, 10),
            },
        },
        ResidualTerm::CatchAll {
            model: record("catch-all"),
            floor: record("registered-floor"),
        },
    ] {
        f.spec.residual = residual.clone();
        let projected = f.project(60);
        assert_eq!(projected.state, KnowledgeState::Indeterminate);
        let result = projected.comparison.unwrap();
        assert_eq!(result.direction, ThresholdDirection::Positive);
        assert_eq!(result.residual, residual);
        assert!(result.probability_law.is_none());
        assert!(
            result.positive_probability.is_none()
                && result.negative_probability.is_none()
                && result.zero_probability.is_none()
        );
    }
    let f = Fixture::new();
    let projected = f.project(60);
    assert_eq!(projected.state, KnowledgeState::Estimated);
    assert!(projected.comparison.unwrap().positive_probability.is_none());
}

#[test]
fn graph_roster_latent_world_probability_and_proof_mutations_refuse() {
    for mutation in 0..13 {
        let mut f = Fixture::new();
        match mutation {
            0 => f.spec.components.clear(),
            1 => {
                f.spec.components.push(f.spec.components[0].clone());
            }
            2 => {
                f.spec.coefficients.remove(f.x.id());
            }
            3 => {
                f.spec.worlds.clear();
            }
            4 => {
                f.spec.worlds.push(f.spec.worlds[0].clone());
            }
            5 => {
                f.spec.worlds[0].latents.remove(&latent("x"));
            }
            6 => {
                f.spec.worlds[0]
                    .latents
                    .insert(latent("unexpected"), integer(1));
            }
            7 => f.spec.anchor = JointWorldId::new("absent-anchor").unwrap(),
            8 => {
                f.requirements
                    .variants
                    .insert(StructuralVariantId::new("omitted-variant").unwrap());
            }
            9 => f.spec.worlds[0].probability = Some(integer(1)),
            10 => f.requirements.zero_sensitivity_proofs.clear(),
            11 => f.spec.evidence.class = EvidenceClass::ModelledCalibrated,
            12 => f.spec.schema = "fquarry.finite-uncertainty.v2".into(),
            _ => unreachable!(),
        }
        assert_eq!(
            f.resolve().unwrap_err().code(),
            FQUARRY_REF_202,
            "mutation {mutation}"
        );
    }
    for weights in [[ratio(1, 2), ratio(1, 4)], [ratio(-1, 2), ratio(3, 2)]] {
        let mut f = Fixture::new();
        f.spec.probability_law = Some(record("law"));
        f.requirements.probability_law = f.spec.probability_law.clone();
        f.spec.worlds.truncate(2);
        for (world, weight) in f.spec.worlds.iter_mut().zip(weights) {
            world.probability = Some(weight);
        }
        assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
    }
    let mut f = Fixture::new();
    f.spec.residual = ResidualTerm::Contamination {
        class: record("residual"),
        epsilon: ProbabilityInterval {
            lower: ratio(3, 4),
            upper: ratio(1, 2),
        },
    };
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
}

#[test]
fn missing_sources_and_changed_digest_cannot_produce_a_resolved_root() {
    let f = Fixture::new();
    let hash = f.spec.digest().unwrap();
    assert_eq!(
        f.spec
            .clone()
            .resolve(&hash, &f.requirements, &[&f.x])
            .unwrap_err()
            .code(),
        FQUARRY_REF_202
    );
    assert_eq!(
        f.spec
            .clone()
            .resolve(&hash, &f.requirements, &[&f.x, &f.x])
            .unwrap_err()
            .code(),
        FQUARRY_REF_202
    );
    let mut changed = f.spec.clone();
    changed.worlds[1].latents.insert(latent("x"), integer(59));
    let error = changed
        .resolve(&hash, &f.requirements, &[&f.x, &f.y])
        .unwrap_err();
    assert_eq!(error.code(), FQUARRY_REF_234);
    assert_eq!(error.exit_code(), 8);
}

#[test]
fn cancellation_preserves_restricted_ancestry_and_visibility_precedes_errors() {
    let restriction = RestrictionId::new("private-model-input").unwrap();
    let mut evidence = source_evidence("private-x");
    evidence.restrictions.insert(restriction.clone());
    let mut f = Fixture::with_x_evidence(evidence);
    f.spec.coefficients.insert(f.x.id().clone(), integer(0));
    let decision = f.decision().unwrap();
    let mut wrong_scope = scope();
    wrong_scope.support = SupportId::new("wrong-scope").unwrap();
    let mut cut_fields = cut().fields().clone();
    cut_fields.known_at = AvailabilityBound::Unknown;
    let unknown_cut = EvidenceCut::new(cut_fields).unwrap();
    let hidden = decision
        .project_at_cut(&wrong_scope, &unknown_cut, &BTreeSet::new(), qty(60))
        .unwrap();
    assert_eq!(
        hidden,
        DecisionProjection {
            state: KnowledgeState::Redacted,
            claim: None,
            uncertainty: None,
            comparison: None,
            ancestry: None,
        }
    );
    let encoded = serde_json::to_string(&hidden).unwrap();
    assert!(!encoded.contains(f.x.id().as_str()));
    assert!(!encoded.contains("anchor"));
    let granted = BTreeSet::from([restriction]);
    let visible = decision
        .project_at_cut(&scope(), &cut(), &granted, qty(60))
        .unwrap();
    assert_eq!(
        visible.comparison.as_ref().unwrap().delta_lower.amount(),
        integer(40)
    );
    assert!(visible.ancestry.unwrap().contains(f.x.id()));
    assert_eq!(
        decision
            .project_at_cut(&wrong_scope, &cut(), &granted, qty(60))
            .unwrap_err()
            .code(),
        FQUARRY_REF_101
    );
    assert!(!format!("{decision:?}").contains(f.x.id().as_str()));
}

/// The model, a source that counts with weight zero and the target itself each bring their own status.
#[test]
fn a_decision_shows_every_calibration_status_and_its_root_cannot_contradict_its_own() {
    let modelled = |id: &str, class, calibration| SourceEvidence {
        class,
        calibration: Some(calibration),
        ..source_evidence(id)
    };
    let backtest = || CalibrationStatus::Calibrated {
        record: record("backtest"),
    };
    let uncalibrated = EvidenceClass::ModelledUncalibrated;
    let mut f = Fixture::with_x_evidence(modelled(
        "source-x",
        uncalibrated,
        CalibrationStatus::NotCalibratable,
    ));
    f.spec.coefficients.insert(f.x.id().clone(), integer(0));
    let target = modelled(
        "source-target",
        uncalibrated,
        CalibrationStatus::HindcastOnly,
    );
    f.target = claim(&scope(), "target", 160, target);
    f.spec.claim = f.target.id().clone();
    let model = modelled("model", EvidenceClass::ModelledCalibrated, backtest());
    f.spec.evidence = model.clone();
    f.requirements.evidence = model;
    let seen = f.project(60).claim.unwrap();
    assert_eq!(
        seen.calibration,
        BTreeSet::from([
            backtest(),
            CalibrationStatus::HindcastOnly,
            CalibrationStatus::NotCalibratable,
        ])
    );
    assert_eq!(seen.evidence, Some(EvidenceClass::Assertion));

    for (class, calibration, holds) in [
        (EvidenceClass::ModelledCalibrated, None, false),
        (
            EvidenceClass::ModelledCalibrated,
            Some(CalibrationStatus::HindcastOnly),
            false,
        ),
        (uncalibrated, Some(backtest()), false),
        (uncalibrated, Some(CalibrationStatus::HindcastOnly), true),
        (uncalibrated, None, true),
    ] {
        f.spec.evidence.class = class;
        f.spec.evidence.calibration = calibration;
        f.requirements.evidence = f.spec.evidence.clone();
        let refusal = f.resolve().err().map(|error| error.code());
        assert_eq!(refusal, (!holds).then_some(FQUARRY_REF_202), "{class:?}");
    }
}

#[test]
fn evidence_cannot_upgrade_and_cut_completeness_still_controls_projection() {
    let mut f = Fixture::new();
    f.spec.evidence.class = EvidenceClass::Assumed;
    f.requirements.evidence = f.spec.evidence.clone();
    let projected = f.project(60);
    assert_eq!(
        projected.claim.unwrap().evidence,
        Some(EvidenceClass::Assertion)
    );
    assert_eq!(projected.state, KnowledgeState::Estimated);
    for completeness in [
        CutCompleteness::Unknown,
        CutCompleteness::Partial {
            gaps: GapSetRef::new("missing-source").unwrap(),
        },
    ] {
        let mut fields = cut().fields().clone();
        fields.completeness = completeness;
        let unavailable = EvidenceCut::new(fields).unwrap();
        let query_scope = ClaimScope {
            cut: unavailable.id().clone(),
            ..scope()
        };
        let f = Fixture::with_scope(query_scope.clone(), source_evidence("source-x"));
        let error = f
            .decision()
            .unwrap()
            .project_at_cut(&query_scope, &unavailable, &BTreeSet::new(), qty(60))
            .unwrap_err();
        assert_eq!(error.code(), "FQUARRY-REF-309");
        assert_eq!(error.exit_code(), 4);
    }
    let mut fields = cut().fields().clone();
    fields.known_at = AvailabilityBound::Unknown;
    let unavailable = EvidenceCut::new(fields).unwrap();
    let query_scope = ClaimScope {
        cut: unavailable.id().clone(),
        ..scope()
    };
    let f = Fixture::with_scope(query_scope.clone(), source_evidence("source-x"));
    let error = f
        .decision()
        .unwrap()
        .project_at_cut(&query_scope, &unavailable, &BTreeSet::new(), qty(60))
        .unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-205");
    assert_eq!(error.exit_code(), 8);
}

#[test]
fn shared_input_cancels_exactly_while_independent_inputs_span_one_to_five() {
    // §8.7 influence control, in dry st: (10+u)-(7+u)=3; replacing
    // the second shared u by independent v in {0,2} gives {1,3,5}.
    let mut f = Fixture::new();
    f.x = claim(&scope(), "left", 10, source_evidence("left-source"));
    f.y = claim(&scope(), "right", 7, source_evidence("right-source"));
    f.target = claim(
        &scope(),
        "difference",
        3,
        source_evidence("difference-source"),
    );
    f.spec.claim = f.target.id().clone();
    f.spec.intercept = qty(0);
    f.spec.coefficients = BTreeMap::from([
        (f.x.id().clone(), integer(1)),
        (f.y.id().clone(), integer(-1)),
    ]);
    f.spec.components = vec![
        UncertaintyComponent {
            claim: f.x.id().clone(),
            loadings: BTreeMap::from([(latent("u"), qty(1))]),
        },
        UncertaintyComponent {
            claim: f.y.id().clone(),
            loadings: BTreeMap::from([(latent("u"), qty(1))]),
        },
    ];
    f.requirements.material_bindings = BTreeMap::from([
        (f.x.id().clone(), BTreeSet::from([latent("u")])),
        (f.y.id().clone(), BTreeSet::from([latent("u")])),
    ]);
    f.spec.worlds = vec![
        world("anchor", &[("u", 0)], None),
        world("upper", &[("u", 2)], None),
    ];
    let shared = f.project(0).comparison.unwrap();
    assert_eq!(shared.delta_lower.amount(), integer(3));
    assert_eq!(shared.delta_upper.amount(), integer(3));
    f.spec.components[1].loadings = BTreeMap::from([(latent("v"), qty(1))]);
    // A false cancellation using a renamed independent input fails the admitted
    // shared-factor binding before any range or decision can be projected.
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
    f.requirements
        .material_bindings
        .insert(f.y.id().clone(), BTreeSet::from([latent("v")]));
    f.spec.worlds = vec![
        world("anchor", &[("u", 0), ("v", 0)], None),
        world("left-upper", &[("u", 2), ("v", 0)], None),
        world("right-upper", &[("u", 0), ("v", 2)], None),
        world("both-upper", &[("u", 2), ("v", 2)], None),
    ];
    let independent = f.project(0).comparison.unwrap();
    assert_eq!(independent.delta_lower.amount(), integer(1));
    assert_eq!(independent.delta_upper.amount(), integer(5));
}

#[test]
fn threshold_comparison_keeps_equality_and_touching_distinct_from_dominance() {
    let f = Fixture::new();
    for (threshold, expected) in [
        (20, ThresholdDirection::Positive),
        (200, ThresholdDirection::Negative),
        (60, ThresholdDirection::OppositeSigns),
        (40, ThresholdDirection::Unresolved),
        (160, ThresholdDirection::Unresolved),
    ] {
        assert_eq!(f.project(threshold).comparison.unwrap().direction, expected);
    }
    let mut singleton = Fixture::new();
    singleton.spec.worlds.truncate(1);
    assert_eq!(
        singleton.project(160).comparison.unwrap().direction,
        ThresholdDirection::ExactZero
    );
    let mut basis = scope().basis;
    basis.unit = TonUnit::Metric;
    let error = f
        .decision()
        .unwrap()
        .project_at_cut(
            &scope(),
            &cut(),
            &BTreeSet::new(),
            Qty::with_basis(integer(60), basis),
        )
        .unwrap_err();
    assert_eq!(error.code(), FQUARRY_REF_202);
}

#[test]
fn malformed_or_impossible_worlds_and_arithmetic_overflow_refuse() {
    let mut f = Fixture::new();
    f.spec.worlds[1].latents.insert(latent("x"), integer(-1));
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
    let mut f = Fixture::new();
    f.spec.worlds[1].latents.insert(latent("x"), integer(161));
    assert_eq!(f.resolve().unwrap_err().code(), FQUARRY_REF_202);
    let mut f = Fixture::new();
    f.spec.components[0]
        .loadings
        .insert(latent("x"), qty(i128::MAX));
    assert_eq!(f.resolve().unwrap_err().code(), "FQUARRY-REF-104");
    let f = Fixture::new();
    let json = serde_json::to_string(&f.spec).unwrap();
    let decoded: UncertaintySpec = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.digest().unwrap(), f.spec.digest().unwrap());
    let mut json = serde_json::to_value(f.spec).unwrap();
    json["worlds"][0]["probability"] = serde_json::json!({"num":"1","den":"0"});
    assert!(serde_json::from_value::<UncertaintySpec>(json).is_err());
}

proptest! {
    #[test]
    fn exact_extrema_and_identity_ignore_transport_order(x in 0i128..51, y in 0i128..51) {
        let mut f = Fixture::new();
        f.spec.worlds = vec![
            world("anchor", &[("x", 0), ("y", 0)], None),
            world("x-only", &[("x", x), ("y", 0)], None),
            world("y-only", &[("x", 0), ("y", y)], None),
            world("joint", &[("x", x), ("y", y)], None),
        ];
        let expected_hash = f.spec.digest().unwrap();
        let before = f.project(60);
        let comparison = before.comparison.as_ref().unwrap();
        prop_assert_eq!(comparison.delta_lower.amount(), integer(100 - x - y));
        prop_assert_eq!(comparison.delta_upper.amount(), integer(100));
        f.spec.components.reverse();
        f.spec.worlds.reverse();
        prop_assert_eq!(f.spec.digest().unwrap(), expected_hash);
        prop_assert_eq!(f.project(60), before);
    }

    /// A reader needs every grant of `x` and of the model, whether `x` counts, has weight zero or is
    /// cancelled by `y`, which then moves with the same latent and the opposite sign.
    #[test]
    fn an_input_that_cancels_out_keeps_its_restrictions(
        weight in -1i128..=2,
        cancelled in any::<bool>(),
        of_x in prop::collection::btree_set("[a-d]", 1..4),
        of_model in prop::collection::btree_set("[c-f]", 0..3),
    ) {
        let named = |names: &BTreeSet<String>| -> BTreeSet<RestrictionId> {
            names.iter().map(|name| RestrictionId::new(name).unwrap()).collect()
        };
        let mut evidence = source_evidence("source-x");
        evidence.restrictions = named(&of_x);
        let mut f = Fixture::with_x_evidence(evidence);
        f.spec.coefficients.insert(f.x.id().clone(), integer(weight));
        f.spec.evidence.restrictions = named(&of_model);
        f.requirements.evidence = f.spec.evidence.clone();
        if cancelled {
            f.spec.coefficients.insert(f.y.id().clone(), integer(-weight));
            f.spec.components[1].loadings = BTreeMap::from([(latent("x"), qty(1))]);
            f.requirements.material_bindings.insert(f.y.id().clone(), BTreeSet::from([latent("x")]));
            f.spec.worlds = vec![world("anchor", &[("x", 0)], None), world("upper", &[("x", 60)], None)];
        }
        let decision = f.decision().unwrap();
        let view = |granted: &BTreeSet<RestrictionId>| {
            decision.project_at_cut(&scope(), &cut(), granted, qty(60)).unwrap()
        };
        let needed = named(&of_x.union(&of_model).cloned().collect());
        let comparison = view(&needed).comparison.unwrap();
        if cancelled {
            prop_assert_eq!(comparison.delta_lower.amount(), integer(100));
            prop_assert_eq!(comparison.delta_upper.amount(), integer(100));
        }
        for held_back in &needed {
            let mut granted = needed.clone();
            granted.remove(held_back);
            prop_assert_eq!(view(&granted).state, KnowledgeState::Redacted);
        }
    }
}
