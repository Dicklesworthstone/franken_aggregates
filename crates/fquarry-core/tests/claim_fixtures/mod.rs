//! Synthetic claims, joint-world models and a full `DecisionCard`, shared by `contract_types.rs` and the
//! `claim_rollup` example. Nothing here is an expected value.
#![allow(dead_code)] // each of the two users needs a part of it

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::contract::uncertainty::*;
use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    Money, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
};
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::noclaim::NoClaimFlags;

pub fn int(value: i128) -> ExactRatio {
    ExactRatio::from_integer(value)
}
pub fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

// --- Claims -------------------------------------------------------------------------------------

pub fn cut_at(world: &WorldRef, valid_at: i128) -> EvidenceCut {
    EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(valid_at),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(40),
            witness: WitnessRef::new("known-at-witness").unwrap(),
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

pub fn scope_in(world: WorldRef, valid_at: i128) -> ClaimScope {
    ClaimScope {
        cut: cut_at(&world, valid_at).id().clone(),
        world,
        measurand: MeasurandId::new("net-custody-mass").unwrap(),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("scale-v1").unwrap(),
        },
        method_edition: MethodEditionId::new("net-weight-method-v1").unwrap(),
        support: SupportId::new("gate-1:hour-1").unwrap(),
        counted_flow: CountedFlowId::new("external-shipped-flow").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::ShippedExternal,
        },
    }
}

pub fn sim_world() -> WorldRef {
    WorldRef::Sim(
        SimRunId::new("run-1").unwrap(),
        SimWorldId::new("world-1").unwrap(),
    )
}

pub fn scope() -> ClaimScope {
    scope_in(sim_world(), 15)
}

pub fn activity(name: &str) -> CountedActivityId {
    CountedActivityId::new(name).unwrap()
}

/// Members as (activity, active revision, superseded revision).
pub type Members<'a> = &'a [(&'a str, &'a str, Option<&'a str>)];

pub fn manifest(scope: &ClaimScope, members: Members<'_>) -> PopulationManifest {
    PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: members
            .iter()
            .map(|(name, revision, supersedes)| CountedMember {
                activity: activity(name),
                revision: RevisionId::new(revision).unwrap(),
                supersedes: supersedes.map(|old| RevisionId::new(old).unwrap()),
            })
            .collect(),
    }
}

pub fn restrictions(names: &[&str]) -> BTreeSet<RestrictionId> {
    names
        .iter()
        .map(|name| RestrictionId::new(name).unwrap())
        .collect()
}

pub fn mass(
    scope: &ClaimScope,
    amount: ExactRatio,
    members: Members<'_>,
    class: EvidenceClass,
    restricted: &[&str],
) -> QuantityClaim {
    let manifest = manifest(scope, members);
    let digest = manifest.digest().unwrap();
    QuantityClaim::numeric(
        scope.clone(),
        Qty::with_basis(amount, scope.basis),
        manifest.resolve(&digest).unwrap(),
        SourceEvidence {
            record: SourceRecordId::new(&format!("record/{}/{}", members[0].0, members[0].1))
                .unwrap(),
            class,
            restrictions: restrictions(restricted),
            calibration: None,
        },
        ValueState::Known,
    )
    .unwrap()
}

pub fn ticket(scope: &ClaimScope, amount: i128, name: &str) -> QuantityClaim {
    let members = [(name, "v1", None)];
    mass(scope, int(amount), &members, EvidenceClass::Measured, &[])
}

pub fn recipe(scope: &ClaimScope) -> SumRecipe {
    SumRecipe {
        id: DerivationRecipeId::new("sum-disjoint-mass-v1").unwrap(),
        scope: scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    }
}

pub fn alias(a: &str, b: &str) -> ActivityAlias {
    let record = SourceRecordId::new("permit-crosswalk-7").unwrap();
    ActivityAlias::new(activity(a), activity(b), record).unwrap()
}

/// Sum the claims at their own cut, with no access grants.
pub fn total(
    claims: &[&QuantityClaim],
    aliases: &[ActivityAlias],
) -> Result<TotalProjection, ClaimError> {
    let scope = claims[0].scope().clone();
    aggregate_with_aliases(&recipe(&scope), claims, aliases)?.project_at_cut(
        &scope,
        &cut_at(&scope.world, 15),
        &BTreeSet::new(),
    )
}

// --- Joint-world models -------------------------------------------------------------------------

/// One input claim of an affine model: its value in the anchor world, its coefficient in the target,
/// and its st per unit of each latent.
pub struct Term<'a> {
    pub name: &'a str,
    pub value: i128,
    pub coefficient: ExactRatio,
    pub loadings: &'a [(&'a str, i128)],
    pub restricted: &'a [&'a str],
}

/// Name, latent values and probability. The first world is the anchor.
pub type World<'a> = (&'a str, &'a [(&'a str, i128)], Option<ExactRatio>);

#[derive(Clone)]
pub struct Model {
    pub target: QuantityClaim,
    pub inputs: Vec<QuantityClaim>,
    pub spec: UncertaintySpec,
    pub requirements: UncertaintyRequirements,
}

impl Model {
    pub fn new(
        target: i128,
        target_class: EvidenceClass,
        intercept: i128,
        terms: &[Term<'_>],
        worlds: &[World<'_>],
    ) -> Self {
        let scope = scope();
        let qty = |value| Qty::with_basis(int(value), scope.basis);
        let latent = |id: &str| LatentId::new(id).unwrap();
        let variant = StructuralVariantId::new("base").unwrap();
        let inputs: Vec<QuantityClaim> = terms
            .iter()
            .map(|term| {
                let members = [(term.name, "v1", None)];
                let class = EvidenceClass::Measured;
                mass(&scope, int(term.value), &members, class, term.restricted)
            })
            .collect();
        let target = mass(
            &scope,
            int(target),
            &[("target", "v1", None)],
            target_class,
            &[],
        );
        let proof = SourceRecordId::new("residual-proof").unwrap();
        let law = worlds[0]
            .2
            .map(|_| SourceRecordId::new("finite-law").unwrap());
        let evidence = SourceEvidence {
            record: SourceRecordId::new("model").unwrap(),
            class: EvidenceClass::Derived,
            restrictions: BTreeSet::new(),
            calibration: None,
        };
        let spec = UncertaintySpec {
            schema: UNCERTAINTY_SCHEMA.into(),
            claim: target.id().clone(),
            scope: scope.clone(),
            components: inputs
                .iter()
                .zip(terms)
                .map(|(input, term)| UncertaintyComponent {
                    claim: input.id().clone(),
                    loadings: term
                        .loadings
                        .iter()
                        .map(|(id, value)| (latent(id), qty(*value)))
                        .collect(),
                })
                .collect(),
            intercept: qty(intercept),
            coefficients: inputs
                .iter()
                .zip(terms)
                .map(|(input, term)| (input.id().clone(), term.coefficient))
                .collect(),
            worlds: worlds
                .iter()
                .map(|(id, latents, probability)| JointWorld {
                    id: JointWorldId::new(id).unwrap(),
                    variant: variant.clone(),
                    latents: latents
                        .iter()
                        .map(|(id, value)| (latent(id), int(*value)))
                        .collect(),
                    probability: *probability,
                })
                .collect(),
            anchor: JointWorldId::new(worlds[0].0).unwrap(),
            probability_law: law.clone(),
            evidence: evidence.clone(),
            residual: ResidualTerm::ZeroSensitivity {
                proof: proof.clone(),
            },
        };
        let requirements = UncertaintyRequirements {
            scope,
            material_bindings: spec
                .components
                .iter()
                .map(|part| (part.claim.clone(), part.loadings.keys().cloned().collect()))
                .collect::<BTreeMap<_, _>>(),
            variants: BTreeSet::from([variant]),
            probability_law: law,
            evidence,
            zero_sensitivity_proofs: BTreeSet::from([proof]),
        };
        Self {
            target,
            inputs,
            spec,
            requirements,
        }
    }

    pub fn resolve(&self) -> Result<ResolvedUncertainty, UncertaintyError> {
        self.resolve_as(&self.spec.digest()?)
    }

    /// Resolve against a digest that somebody else admitted.
    pub fn resolve_as(
        &self,
        admitted: &WireDigest,
    ) -> Result<ResolvedUncertainty, UncertaintyError> {
        let sources: Vec<&QuantityClaim> = self.inputs.iter().collect();
        self.spec
            .clone()
            .resolve(admitted, &self.requirements, &sources)
    }

    pub fn project(&self, threshold: i128, granted: &[&str]) -> DecisionProjection {
        let scope = scope();
        DecisionClaim::admit(&self.target, &[self.resolve().unwrap()])
            .unwrap()
            .project_at_cut(
                &scope,
                &cut_at(&scope.world, 15),
                &restrictions(granted),
                Qty::with_basis(int(threshold), scope.basis),
            )
            .unwrap()
    }
}

// --- DecisionCard -------------------------------------------------------------------------------

pub fn money_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("us-gaap", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(0),
        "2026-05",
        PriceBasis {
            freight: FreightResponsibility::Delivered,
            freight_adjustment: FreightAdjustment::Unadjusted,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap()
}

pub fn usd(dollars: i128) -> Money {
    Money::from_minor_units(money_basis(), dollars * 100)
}

pub fn prior() -> PriorIntervalRef {
    PriorIntervalRef::new("prior:registered-1").unwrap()
}

/// KA-AGG-26's $50 test with $110 residual regret, under any criterion and stated value.
pub fn evidence_cost(
    criterion: Option<EvidenceValueCriterion>,
    stated: StatedEvidenceValue,
) -> Result<DecisionEvidenceCostGroup, DecisionCardError> {
    DecisionEvidenceCostGroup::new(
        Some(usd(50)),
        "immediate".into(),
        "L".into(),
        ratio(19, 20),
        criterion,
        stated,
        usd(110),
    )
}

/// A card under a Bayes criterion with every optional field and list filled.
pub fn full_card() -> DecisionCard {
    let option = |id: &str, kind: &str| DecisionActionOption {
        action_id: id.into(),
        kind: kind.into(),
        stage: "M0".into(),
        held_predicates: vec!["state==H".into()],
        review_trigger: "state==L".into(),
    };
    DecisionCard {
        schema: DECISION_CARD_SCHEMA_V1.to_owned(),
        identity_and_scope: DecisionIdentityAndScope {
            card_id: CardId::new("card:ka-agg-26").unwrap(),
            world: scope().world,
            owner: "role:quarry-manager".into(),
            cut: scope().cut,
            observable_basis: "two states".into(),
            purpose: "contract test".into(),
            audience: "verifier".into(),
            expires_at: PosixNanos(100),
        },
        action_set: DecisionActionSet {
            proceed_variants: vec![option("proceed", "proceed")],
            safe_fallback: option("fallback", "fallback"),
            evidence_options: vec![option("test", "evidence")],
        },
        evidence: DecisionEvidenceGroup {
            belief_or_set_digest: WireDigest::parse_hex(&"a".repeat(64)).unwrap(),
            compatible_witnesses: vec![CompatibleWorldWitness {
                witness_ref: WitnessRef::new("wit:L").unwrap(),
                world_state_id: "L".into(),
                adverse_action_id: "proceed".into(),
                loss_or_payoff: usd(-1200),
                compatible_with_observations: true,
            }],
            claim_links: vec![ClaimId::new("claim:payoffs").unwrap()],
            coverage_summary: "both states".into(),
            omissions: vec!["haul delay".into()],
        },
        evaluation: DecisionEvaluationGroup {
            paired_delta: Some(usd(90)),
            utility_and_horizon: "one decision".into(),
            feasible: true,
            no_test_worst_state_regret: usd(200),
            test_then_act_worst_state_expected_regret: usd(110),
            liquidity_and_risk_basis: "none".into(),
        },
        reversals: DecisionReversalsGroup {
            binding_states: vec!["L".into()],
            material_flips: vec!["proceed flips in L".into()],
            break_even_changes: vec!["cost below $140".into()],
            unsupported_branches: vec!["third state".into()],
        },
        evidence_cost: evidence_cost(
            Some(EvidenceValueCriterion::BayesExpected),
            StatedEvidenceValue::Evsi {
                value: usd(65),
                prior: Some(prior()),
            },
        )
        .unwrap(),
        authority: DecisionAuthorityGroup {
            review_or_receipt_refs: vec![ReviewReceiptRef::new("rcpt:1").unwrap()],
            proposed_plan_ref: Some(PlanOfRecordRef::new("plan:1").unwrap()),
            permitted_scope: "read-only".into(),
            no_claim_flags: NoClaimFlags::FALSE,
            confers_side_effect_authority: false,
        },
    }
}

// --- Bounds -------------------------------------------------------------------------------------

pub fn mass_basis() -> OutcomeBasis {
    OutcomeBasis::Mass(scope().basis)
}

pub fn outcome(amount: i128) -> OutcomeAmount {
    OutcomeAmount {
        basis: mass_basis(),
        amount: int(amount),
    }
}

pub fn variants(names: &[&str]) -> BTreeSet<StructuralVariantId> {
    names
        .iter()
        .map(|name| StructuralVariantId::new(name).unwrap())
        .collect()
}

pub fn declared_set() -> AdmissibleSetRef {
    AdmissibleSetRef::new("set:synthetic").unwrap()
}

pub fn numerical(lower: i128, upper: i128) -> NumericalProofReceipt {
    NumericalProofReceipt {
        contrast: ComparisonSpecId::new("slate-A-vs-B").unwrap(),
        declared_set: declared_set(),
        delta_outer: Some(OutcomeEnclosure::new(mass_basis(), int(lower), int(upper)).unwrap()),
        paired_feasibility: PairedFeasibilityAuditRef::new("audit:1").unwrap(),
        nonempty_set: Some(FeasibleWitnessRef::new("world:nominal").unwrap()),
        covered_variants: VariantCoverage::new(variants(&["base"]), variants(&["base"])).unwrap(),
        information_witness: InformationCutProofId::new("info:1").unwrap(),
        method: NumericalEnclosureMethodRef::new("vertex-enumeration-v1").unwrap(),
        verification: VerificationReceiptId::new("rcpt:1").unwrap(),
    }
}

pub fn exact_physical() -> SetCoverageReceipt {
    SetCoverageReceipt::ExactPhysical {
        declared_set: declared_set(),
        target: CoverageTargetRef::new("target:state").unwrap(),
        proof: PhysicalScopeProofRef::new("proof:scope").unwrap(),
    }
}

pub fn witness(name: &str, delta: i128) -> PairedWitness {
    PairedWitness {
        witness: FeasibleWitnessRef::new(name).unwrap(),
        delta: outcome(delta),
    }
}

pub fn verified<'a>(
    margin: &'a OutcomeAmount,
    witnesses: &'a [PairedWitness],
) -> ResolvedBoundEvidence<'a> {
    ResolvedBoundEvidence {
        margin,
        feasibility: FeasibilityStatus::PairedThroughout,
        proof: NumericalProofStatus::VerifiedOuter,
        witnesses,
    }
}

pub fn probability(num: i128, den: u128) -> Probability {
    Probability::new(ratio(num, den)).unwrap()
}

/// A .95 contract on `target:state` that expires at 100.
pub fn joint(dependence: SamplingDependence) -> JointConstruction {
    JointConstruction {
        contract: CoverageContract {
            target_kind: CoverageTarget::State,
            target: CoverageTargetRef::new("target:state").unwrap(),
            level: probability(19, 20),
            conditioning: CoverageConditioning::Marginal,
            assumptions: SamplingDependenceSpecRef::new("held-generator-v1").unwrap(),
            construction: JointSetConstructionRef::new("bonferroni-v1").unwrap(),
            expiry: EffectiveInterval::new(PosixNanos(0), PosixNanos(100)).unwrap(),
            decisions: DecisionPopulationRef::new("synthetic-decisions").unwrap(),
            temporal: CoverageRefreshPolicyRef::new("single-look").unwrap(),
        },
        dependence,
        witness: CoverageProofRef::new("coverage:1").unwrap(),
    }
}

pub fn coverage(
    constraints: &[ConstraintEvidence],
    joint: Option<&JointConstruction>,
    at: i128,
) -> Result<SetCoverageReceipt, ClaimError> {
    set_coverage(&DeclaredSetEvidence {
        declared_set: &declared_set(),
        target: &CoverageTargetRef::new("target:state").unwrap(),
        constraints,
        physical_scope: Some(&PhysicalScopeProofRef::new("proof:scope").unwrap()),
        joint,
        at: PosixNanos(at),
        gap: &CoverageGapRef::new("gap:joint-coverage").unwrap(),
    })
}

pub fn estimated(num: i128, den: u128) -> ConstraintEvidence {
    ConstraintEvidence::Estimated {
        failure: probability(num, den),
    }
}
