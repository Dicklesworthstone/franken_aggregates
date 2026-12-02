//! Synthetic scope and coverage controls for BD-049.03. Expected permissions
//! follow the independent roster, not the presence or count of supplied records.

use std::collections::BTreeSet;

use fquarry_core::contract::authority::{AuthorityScope, HoldState, PrincipalId};
use fquarry_core::contract::obligation::*;
use fquarry_core::ids::{
    ClaimId, EntityId, EvidenceCutId, LedgerCutRef, PublicCutRef, SimRunId, SimWorldId, SupportId,
    WitnessRef, WorldRef,
};
use fquarry_core::time::{AvailabilityBound, HalfOpenInterval};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

fn interval(start: i128, end: i128) -> HalfOpenInterval {
    HalfOpenInterval::new(PosixNanos(start), PosixNanos(end)).unwrap()
}

fn witnessed(at: i128) -> AvailabilityBound {
    AvailabilityBound::Witnessed {
        at: PosixNanos(at),
        witness: WitnessRef::new("synthetic-time-witness").unwrap(),
    }
}

fn scope(site: &str) -> AuthorityScope {
    AuthorityScope::new(
        EntityId::new(&format!("asset-{site}")).unwrap(),
        SupportId::new(&format!("shift-{site}")).unwrap(),
    )
    .unwrap()
}

fn fields() -> ObligationEvidenceFields {
    let kinds = [
        ObligationKind::PermitCoverage,
        ObligationKind::Boundary,
        ObligationKind::FinancialAssurance,
        ObligationKind::LaboratoryCoverage,
        ObligationKind::Safety,
        ObligationKind::WorkerEligibility,
    ];
    let mut fields = ObligationEvidenceFields {
        company: EntityId::new("synthetic-company").unwrap(),
        world: WorldRef::Sim(
            SimRunId::new("synthetic-run").unwrap(),
            SimWorldId::new("synthetic-world").unwrap(),
        ),
        evidence_cut: EvidenceCutId::new("synthetic-cut").unwrap(),
        known_at: witnessed(80),
        scopes: Vec::new(),
        requirements: Vec::new(),
        assessments: Vec::new(),
    };
    for site in ["a", "b"] {
        let binding = ObligationScopeBinding {
            scope: scope(site),
            operator: EntityId::new(&format!("operator-{site}")).unwrap(),
            site: EntityId::new(&format!("site-{site}")).unwrap(),
            validity: interval(0, 100),
        };
        for (index, kind) in kinds.into_iter().enumerate() {
            let case = ObligationCaseId::new(&format!("{site}-{index}")).unwrap();
            let instrument =
                InstrumentRevisionRef::new(&format!("instrument-{site}-{index}-v1")).unwrap();
            fields.requirements.push(ObligationRequirement {
                case: case.clone(),
                instrument: instrument.clone(),
                scope: binding.scope.clone(),
                kind,
            });
            fields.assessments.push(ObligationAssessment {
                case,
                instrument,
                scope: binding.scope.clone(),
                operator: binding.operator.clone(),
                site: binding.site.clone(),
                kind,
                validity: interval(0, 100),
                observed_at: PosixNanos(10),
                first_available: witnessed(20),
                applicability: ApplicabilityState::Applicable,
                instrument_state: InstrumentState::Effective,
                coverage: CoverageState::Authorized,
                enforcement: EnforcementState::NoActiveHold,
                evidence: BTreeSet::from([ClaimId::new("synthetic-source-evidence").unwrap()]),
                reviewer: Some(PrincipalId::new("synthetic-reviewer").unwrap()),
            });
        }
        fields.scopes.push(binding);
    }
    fields
}

fn context(site: &str) -> ObligationContext {
    let fields = fields();
    ObligationContext {
        company: fields.company,
        world: fields.world,
        scope: scope(site),
        evidence_cut: fields.evidence_cut,
        at: PosixNanos(90),
        interval: interval(0, 100),
    }
}

fn resolve(fields: ObligationEvidenceFields) -> ResolvedObligations {
    let evidence = ObligationEvidence::new(fields).unwrap();
    let expected = evidence.digest().unwrap();
    evidence.resolve(&expected).unwrap()
}

fn decision(fields: ObligationEvidenceFields, site: &str) -> ObligationDecision {
    resolve(fields).evaluate(&context(site)).unwrap()
}

#[test]
fn all_six_independent_predicates_release_when_their_evidence_matches() {
    for site in ["a", "b"] {
        let result = decision(fields(), site);
        assert_eq!(result.hold(), HoldState::Clear);
        assert!(result.issues().is_empty());
    }
}

#[test]
fn eight_frozen_failures_hold_only_the_affected_scope() {
    use ObligationReason as R;
    type Mutation = fn(&mut ObligationEvidenceFields);
    let cases: [(R, Mutation); 8] = [
        (R::ActiveHold, |f| {
            f.assessments[4].enforcement = EnforcementState::ActiveHold
        }),
        (R::InstrumentChanged, |f| {
            f.requirements[0].instrument =
                InstrumentRevisionRef::new("amended-instrument").unwrap();
        }),
        (R::ScopeChanged, |f| {
            f.assessments[1].scope = scope("prior-boundary")
        }),
        (R::MissingCoverage, |f| {
            f.assessments[2].coverage = CoverageState::Missing
        }),
        (R::OperatorChanged, |f| {
            f.assessments[0].operator = EntityId::new("prior-operator").unwrap();
        }),
        (R::OutsideValidity, |f| {
            f.assessments[3].validity = interval(0, 90)
        }),
        (R::OutsideValidity, |f| {
            f.assessments[0].validity = interval(0, 90)
        }),
        (R::DisputedEvidence, |f| {
            f.assessments[1].applicability = ApplicabilityState::Disputed
        }),
    ];
    for (expected, mutate) in cases {
        let mut f = fields();
        mutate(&mut f);
        let evidence = resolve(f);
        let affected = evidence.evaluate(&context("a")).unwrap();
        assert_eq!(affected.hold(), HoldState::Held, "{expected:?}");
        assert_eq!(affected.issues().len(), 1, "{expected:?}");
        assert_eq!(affected.issues()[0].reason, expected);
        let unaffected = evidence.evaluate(&context("b")).unwrap();
        assert_eq!(unaffected.hold(), HoldState::Clear, "{expected:?}");
        assert!(unaffected.issues().is_empty());
    }
}

#[test]
fn missing_required_assessment_cannot_be_hidden_by_an_empty_iteration() {
    let mut f = fields();
    f.assessments.remove(0);
    let held = decision(f, "a");
    assert_eq!(held.hold(), HoldState::Unknown);
    assert_eq!(held.issues()[0].reason, ObligationReason::MissingAssessment);

    let evidence = resolve(fields());
    let missing = evidence.evaluate(&context("not-in-roster")).unwrap();
    assert_eq!(missing.hold(), HoldState::Unknown);
    assert_eq!(missing.issues()[0].reason, ObligationReason::MissingScope);
    assert!(missing.issues()[0].case.is_none());

    let mut f = fields();
    f.requirements.retain(|r| r.scope != scope("a"));
    f.assessments.retain(|r| r.scope != scope("a"));
    assert_eq!(decision(f, "a").hold(), HoldState::Clear);
}

#[test]
fn deleting_requirements_and_rows_changes_the_authenticated_digest() {
    let original = ObligationEvidence::new(fields()).unwrap();
    let expected = original.digest().unwrap();
    let mut mutated = original.fields().clone();
    mutated.requirements.remove(0);
    mutated.assessments.remove(0);
    let error = ObligationEvidence::new(mutated)
        .unwrap()
        .resolve(&expected)
        .unwrap_err();
    assert_eq!(error, ObligationError::Integrity);
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-234", 8));
}

#[test]
fn knowledge_time_and_required_source_evidence_never_default_to_clear() {
    type Mutation = fn(&mut ObligationEvidenceFields);
    let cases: [(ObligationReason, Mutation); 7] = [
        (ObligationReason::UnwitnessedCut, |f| {
            f.known_at = AvailabilityBound::Unknown
        }),
        (ObligationReason::FutureCut, |f| f.known_at = witnessed(91)),
        (ObligationReason::MissingEvidence, |f| {
            f.assessments[0].evidence.clear()
        }),
        (ObligationReason::MissingEvidence, |f| {
            f.assessments[0].reviewer = None
        }),
        (ObligationReason::UnwitnessedAssessment, |f| {
            f.assessments[0].first_available = AvailabilityBound::Unknown;
        }),
        (ObligationReason::UnavailableAtCut, |f| {
            f.assessments[0].first_available = witnessed(81)
        }),
        (ObligationReason::UnavailableAtCut, |f| {
            f.assessments[0].observed_at = PosixNanos(21)
        }),
    ];
    for (expected, mutate) in cases {
        let mut f = fields();
        mutate(&mut f);
        let result = decision(f, "a");
        assert_eq!(result.hold(), HoldState::Unknown, "{expected:?}");
        assert_eq!(result.issues()[0].reason, expected);
    }
}

#[test]
fn continuance_and_enforcement_discretion_are_separate_from_authorization() {
    let mut f = fields();
    f.assessments[0].instrument_state = InstrumentState::AdministrativelyContinued;
    f.assessments[0].coverage = CoverageState::Continued;
    assert_eq!(decision(f.clone(), "a").hold(), HoldState::Clear);

    // A new operator cannot inherit another operator's continued coverage.
    f.scopes[0].operator = EntityId::new("successor-operator").unwrap();
    assert_eq!(
        decision(f, "a").issues()[0].reason,
        ObligationReason::OperatorChanged
    );

    let mut f = fields();
    f.assessments[0].enforcement = EnforcementState::Discretion;
    f.assessments[0].coverage = CoverageState::Missing;
    assert_eq!(decision(f.clone(), "a").hold(), HoldState::Held);
    f.assessments[0].coverage = CoverageState::Authorized;
    assert_eq!(decision(f, "a").hold(), HoldState::Clear);

    for status in [
        InstrumentState::Proposed,
        InstrumentState::Stayed,
        InstrumentState::Superseded,
    ] {
        let mut f = fields();
        f.assessments[0].instrument_state = status;
        assert_eq!(
            decision(f, "a").issues()[0].reason,
            ObligationReason::InactiveInstrument
        );
    }

    for (status, coverage) in [
        (InstrumentState::Effective, CoverageState::Continued),
        (
            InstrumentState::AdministrativelyContinued,
            CoverageState::Authorized,
        ),
    ] {
        let mut f = fields();
        f.assessments[0].instrument_state = status;
        f.assessments[0].coverage = coverage;
        assert_eq!(
            decision(f, "a").issues()[0].reason,
            ObligationReason::MissingCoverage
        );
    }
}

#[test]
fn unknown_predicates_never_override_a_known_hold() {
    let mut f = fields();
    f.assessments[0].coverage = CoverageState::Unknown;
    assert_eq!(decision(f.clone(), "a").hold(), HoldState::Unknown);
    f.assessments[4].enforcement = EnforcementState::ActiveHold;
    let result = decision(f, "a");
    assert_eq!(result.hold(), HoldState::Held);
    assert_eq!(result.issues().len(), 2);
    assert_eq!(result.issues()[0].reason, ObligationReason::UnknownCoverage);
    assert_eq!(result.issues()[1].reason, ObligationReason::ActiveHold);

    let mut f = fields();
    f.assessments[0].applicability = ApplicabilityState::Unknown;
    assert_eq!(decision(f.clone(), "a").hold(), HoldState::Unknown);
    f.assessments[0].enforcement = EnforcementState::Disputed;
    assert_eq!(decision(f, "a").hold(), HoldState::Held);
}

#[test]
fn explicit_inapplicability_needs_current_scoped_evidence() {
    let mut f = fields();
    f.assessments[0].applicability = ApplicabilityState::NotApplicable;
    f.assessments[0].coverage = CoverageState::Missing;
    assert_eq!(decision(f.clone(), "a").hold(), HoldState::Clear);
    f.assessments[0].evidence.clear();
    assert_eq!(decision(f, "a").hold(), HoldState::Unknown);
}

#[test]
fn whole_action_window_and_half_open_boundaries_are_checked() {
    let evidence = resolve(fields());
    let mut query = context("a");
    query.at = PosixNanos(99);
    assert_eq!(evidence.evaluate(&query).unwrap().hold(), HoldState::Clear);
    query.at = PosixNanos(100);
    assert_eq!(
        evidence.evaluate(&query).unwrap_err().code(),
        "FQUARRY-REF-305"
    );

    let mut f = fields();
    f.assessments[0].validity = interval(0, 99);
    assert_eq!(
        decision(f, "a").issues()[0].reason,
        ObligationReason::OutsideValidity
    );
    let mut f = fields();
    f.scopes[0].validity = interval(1, 100);
    assert_eq!(
        decision(f, "a").issues()[0].reason,
        ObligationReason::ScopeExpired
    );
}

#[test]
fn wrong_site_predicate_scope_and_source_cut_cannot_launder_evidence() {
    let mut f = fields();
    f.assessments[5].site = EntityId::new("old-site").unwrap();
    assert_eq!(
        decision(f, "a").issues()[0].reason,
        ObligationReason::SiteChanged
    );
    let mut f = fields();
    f.assessments[5].kind = ObligationKind::Safety;
    assert_eq!(
        decision(f, "a").issues()[0].reason,
        ObligationReason::WrongPredicate
    );

    let evidence = resolve(fields());
    let mut query = context("a");
    query.company = EntityId::new("foreign-company").unwrap();
    assert_eq!(
        evidence.evaluate(&query).unwrap_err(),
        ObligationError::ScopeUnavailable
    );
    let mut query = context("a");
    query.evidence_cut = EvidenceCutId::new("different-cut").unwrap();
    assert_eq!(
        evidence.evaluate(&query).unwrap_err(),
        ObligationError::StaleBasis
    );
    for world in [
        WorldRef::Replay(LedgerCutRef::new("replay").unwrap()),
        WorldRef::Reality(PublicCutRef::new("public").unwrap()),
    ] {
        query.world = world;
        assert_eq!(
            evidence.evaluate(&query).unwrap_err(),
            ObligationError::WorldEffectDenied
        );
    }
}

#[test]
fn late_amendment_rechecks_pending_work_without_rewriting_the_old_cut() {
    let original = ObligationEvidence::new(fields()).unwrap();
    let original_digest = original.digest().unwrap();
    let resolved = original.clone().resolve(&original_digest).unwrap();
    let mut corrected = original.fields().clone();
    corrected.requirements[0].instrument = InstrumentRevisionRef::new("late-amendment-v2").unwrap();
    let amended = resolve(corrected);
    assert_ne!(amended.digest(), resolved.digest());
    assert_eq!(
        amended.evaluate(&context("a")).unwrap().hold(),
        HoldState::Held
    );
    assert_eq!(
        resolved.evaluate(&context("a")).unwrap().hold(),
        HoldState::Clear
    );
    assert_eq!(original.digest().unwrap(), original_digest);
}

#[test]
fn duplicate_or_unregistered_rows_are_invalid_including_on_decode() {
    let mut f = fields();
    f.scopes.push(f.scopes[0].clone());
    assert!(ObligationEvidence::new(f).is_err());
    let mut f = fields();
    f.requirements.push(f.requirements[0].clone());
    assert!(ObligationEvidence::new(f).is_err());
    let mut f = fields();
    f.assessments.push(f.assessments[0].clone());
    let json = serde_json::to_string(&f).unwrap();
    assert!(serde_json::from_str::<ObligationEvidence>(&json).is_err());
    let mut f = fields();
    f.requirements[0].scope = scope("not-declared");
    assert!(ObligationEvidence::new(f).is_err());
    let mut f = fields();
    f.assessments[0].case = ObligationCaseId::new("not-required").unwrap();
    assert!(ObligationEvidence::new(f).is_err());

    let valid = ObligationEvidence::new(fields()).unwrap();
    let json = serde_json::to_string(&valid).unwrap();
    assert!(json.contains("\"observed_at\":\"10\""));
    assert_eq!(
        serde_json::from_str::<ObligationEvidence>(&json).unwrap(),
        valid
    );
}

proptest! {
    #[test]
    fn foreign_scope_failures_never_block_the_unaffected_scope(index in 6usize..12, mutation in 0u8..5) {
        let mut f = fields();
        let assessment = &mut f.assessments[index];
        match mutation {
            0 => assessment.enforcement = EnforcementState::ActiveHold,
            1 => assessment.coverage = CoverageState::Missing,
            2 => assessment.first_available = AvailabilityBound::Unknown,
            3 => assessment.site = EntityId::new("foreign-site").unwrap(),
            _ => assessment.applicability = ApplicabilityState::Disputed,
        }
        let evidence = resolve(f);
        let unaffected = evidence.evaluate(&context("a")).unwrap();
        prop_assert_eq!(unaffected.hold(), HoldState::Clear);
        prop_assert!(unaffected.issues().is_empty());
        prop_assert_ne!(evidence.evaluate(&context("b")).unwrap().hold(), HoldState::Clear);
    }

    #[test]
    fn roster_order_is_not_semantic(order in proptest::collection::vec(any::<u16>(), 12)) {
        let original = ObligationEvidence::new(fields()).unwrap();
        let mut reordered = original.fields().clone();
        reordered.scopes.reverse();
        reordered.requirements.sort_by_key(|r| order[r.case.as_str().as_bytes()[2] as usize % 12]);
        reordered.assessments.reverse();
        let reordered = ObligationEvidence::new(reordered).unwrap();
        prop_assert_eq!(original.digest().unwrap(), reordered.digest().unwrap());
    }
}
