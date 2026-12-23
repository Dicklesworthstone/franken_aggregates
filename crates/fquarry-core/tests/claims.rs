//! Synthetic, independently stated claim known answers from plan §8.7. These
//! exercise production operations; they are not an independent gate receipt.

use std::collections::BTreeSet;

use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

/// The §8.4 evidence classes in the plan's order.
const STRONGEST_FIRST: [EvidenceClass; 8] = [
    EvidenceClass::Measured,
    EvidenceClass::Derived,
    EvidenceClass::ModelledCalibrated,
    EvidenceClass::ModelledUncalibrated,
    EvidenceClass::Transferred,
    EvidenceClass::Elicited,
    EvidenceClass::Assumed,
    EvidenceClass::Assertion,
];

fn scope() -> ClaimScope {
    let world = WorldRef::Sim(
        SimRunId::new("run-1").unwrap(),
        SimWorldId::new("world-1").unwrap(),
    );
    ClaimScope {
        cut: cut(&world, 15).id().clone(),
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
fn cut(world: &WorldRef, valid_at: i128) -> EvidenceCut {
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
fn qty(value: i128, scope: &ClaimScope) -> Qty {
    Qty::with_basis(ExactRatio::from_integer(value), scope.basis)
}
fn member(activity: &str, revision: &str) -> CountedMember {
    CountedMember {
        activity: CountedActivityId::new(activity).unwrap(),
        revision: RevisionId::new(revision).unwrap(),
        supersedes: None,
    }
}
fn evidence(record: &str, class: EvidenceClass) -> SourceEvidence {
    SourceEvidence {
        record: SourceRecordId::new(record).unwrap(),
        class,
        restrictions: BTreeSet::new(),
        calibration: (class == EvidenceClass::ModelledCalibrated)
            .then(|| calibrated_by("backtest")),
    }
}
fn calibrated_by(record: &str) -> CalibrationStatus {
    CalibrationStatus::Calibrated {
        record: SourceRecordId::new(record).unwrap(),
    }
}
fn numeric(
    s: &ClaimScope,
    amount: i128,
    members: Vec<CountedMember>,
    source: SourceEvidence,
) -> QuantityClaim {
    let manifest = PopulationManifest {
        scope: s.clone(),
        grain: PopulationGrain::CustodyEvent,
        members,
    };
    let hash = manifest.digest().unwrap();
    QuantityClaim::numeric(
        s.clone(),
        qty(amount, s),
        manifest.resolve(&hash).unwrap(),
        source,
        ValueState::Known,
    )
    .unwrap()
}
fn ticket(s: &ClaimScope, amount: i128, name: &str) -> QuantityClaim {
    numeric(
        s,
        amount,
        vec![member(name, "v1")],
        evidence(name, EvidenceClass::Measured),
    )
}
fn recipe(s: &ClaimScope) -> SumRecipe {
    SumRecipe {
        id: DerivationRecipeId::new("sum-disjoint-mass-v1").unwrap(),
        scope: s.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    }
}
fn amount(claim: &QuantityClaim) -> i128 {
    amount_at(claim, &cut(&claim.scope().world, 15))
}
fn amount_at(claim: &QuantityClaim, at_cut: &EvidenceCut) -> i128 {
    let projection = claim
        .project_at_cut(claim.scope(), at_cut, claim.restrictions())
        .unwrap();
    let ratio = projection.value.unwrap().amount();
    assert_eq!(ratio.den(), 1);
    ratio.num()
}
fn assert_refusal(error: ClaimError, code: &str, exit: u8) {
    assert_eq!(error.code(), code);
    assert_eq!(error.exit_code(), exit);
}

#[test]
fn counted_activity_known_answers_fifty_forty_eight_and_no_seventy_three() {
    let first = scope();
    let a = ticket(&first, 25, "custody-A");
    let b = ticket(&first, 25, "custody-B");
    assert_eq!(
        amount(&aggregate_quantities(&recipe(&first), &[&a, &b]).unwrap()),
        50
    );

    let mut later = first.clone();
    let later_cut = cut(&later.world, 16);
    later.cut = later_cut.id().clone();
    let mut replacement = member("custody-A", "v2");
    replacement.supersedes = Some(RevisionId::new("v1").unwrap());
    let a2 = numeric(
        &later,
        23,
        vec![replacement],
        evidence("corrected-ticket-A", EvidenceClass::Measured),
    );
    let b2 = ticket(&later, 25, "custody-B");
    assert_eq!(
        amount_at(
            &aggregate_quantities(&recipe(&later), &[&a2, &b2]).unwrap(),
            &later_cut
        ),
        48
    );

    // A source trying to include both revisions at the same cut is inconsistent,
    // even when different documents or permits label them differently.
    let original_at_later_cut = numeric(
        &later,
        25,
        vec![member("custody-A", "v1")],
        evidence("old-ticket-under-another-permit", EvidenceClass::Measured),
    );
    assert_refusal(
        aggregate_quantities(&recipe(&later), &[&original_at_later_cut, &a2, &b2]).unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    assert_refusal(
        aggregate_quantities(&recipe(&first), &[&a, &a]).unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    assert_refusal(
        aggregate_quantities(&recipe(&later), &[&a, &b2]).unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
}

#[test]
fn every_world_family_combination_has_a_positive_sum_and_distinct_identity() {
    let worlds = [
        scope().world,
        WorldRef::Replay(LedgerCutRef::new("replay-1").unwrap()),
        WorldRef::Shadow(
            TenantId::new("tenant-1").unwrap(),
            DataGrantId::new("grant-1").unwrap(),
        ),
        WorldRef::Reality(PublicCutRef::new("public-1").unwrap()),
    ];
    let families = [
        scope().family,
        MeasurandFamily::Contract {
            rule: RuleEditionId::new("pay-rule-v1").unwrap(),
        },
        MeasurandFamily::Counterfactual {
            comparator: ComparisonSpecId::new("extra-shift-v1").unwrap(),
        },
    ];
    let mut ids = BTreeSet::new();
    for world in worlds {
        for family in &families {
            let s = ClaimScope {
                world: world.clone(),
                cut: cut(&world, 15).id().clone(),
                family: family.clone(),
                ..scope()
            };
            let a = ticket(&s, 2, "custody-A");
            let b = ticket(&s, 3, "custody-B");
            let sum = aggregate_quantities(&recipe(&s), &[&a, &b]).unwrap();
            assert_eq!(amount(&sum), 5);
            ids.insert(sum.id().clone());
        }
    }
    assert_eq!(ids.len(), 12);
}

#[test]
fn incompatible_scope_axes_and_basis_never_combine() {
    let s = scope();
    let a = ticket(&s, 25, "A");
    let mut variants = Vec::new();
    let mut v = s.clone();
    v.world = WorldRef::Sim(
        SimRunId::new("other-run").unwrap(),
        SimWorldId::new("world-1").unwrap(),
    );
    variants.push(v);
    let mut v = s.clone();
    v.world = WorldRef::Reality(PublicCutRef::new("public-1").unwrap());
    variants.push(v);
    let mut v = s.clone();
    v.family = MeasurandFamily::World {
        operator: ObservationOperatorId::new("scale-v2").unwrap(),
    };
    variants.push(v);
    let mut v = s.clone();
    v.family = MeasurandFamily::Contract {
        rule: RuleEditionId::new("rule-1").unwrap(),
    };
    variants.push(v);
    let mut v = s.clone();
    v.measurand = MeasurandId::new("gross-custody-mass").unwrap();
    variants.push(v);
    let mut v = s.clone();
    v.method_edition = MethodEditionId::new("net-weight-method-v2").unwrap();
    variants.push(v);
    let mut v = s.clone();
    v.support = SupportId::new("other-gate").unwrap();
    variants.push(v);
    let mut v = s.clone();
    v.cut = EvidenceCutId::new("other-cut").unwrap();
    variants.push(v);
    let mut v = s.clone();
    v.counted_flow = CountedFlowId::new("other-flow").unwrap();
    variants.push(v);
    for changed in variants {
        let b = ticket(&changed, 25, "B");
        assert_refusal(
            aggregate_quantities(&recipe(&s), &[&a, &b]).unwrap_err(),
            FQUARRY_REF_101,
            3,
        );
        assert_refusal(
            a.project_at_cut(&changed, &cut(&changed.world, 15), &BTreeSet::new())
                .unwrap_err(),
            FQUARRY_REF_101,
            3,
        );
    }
    let mut bases = Vec::new();
    let mut basis = s.basis;
    basis.unit = TonUnit::Metric;
    bases.push(basis);
    let mut basis = s.basis;
    basis.state = MassState::OvenDry;
    bases.push(basis);
    let mut basis = s.basis;
    basis.denominator = TonDenominator::SaleableProduced;
    bases.push(basis);
    for basis in bases {
        let changed = ClaimScope { basis, ..s.clone() };
        let b = ticket(&changed, 25, "B");
        assert_refusal(
            aggregate_quantities(&recipe(&s), &[&a, &b]).unwrap_err(),
            "FQUARRY-REF-102",
            3,
        );
    }
}

#[test]
fn evidence_never_promotes_and_all_ancestry_and_restrictions_survive() {
    let s = scope();
    for (i, class_a) in STRONGEST_FIRST.iter().enumerate() {
        for (j, class_b) in STRONGEST_FIRST.iter().enumerate() {
            let a = numeric(&s, 1, vec![member("A", "v1")], evidence("A", *class_a));
            let b = numeric(&s, 2, vec![member("B", "v1")], evidence("B", *class_b));
            let sum = aggregate_quantities(&recipe(&s), &[&a, &b]).unwrap();
            let expected = if i < 2 && j < 2 {
                EvidenceClass::Derived
            } else if i == j {
                *class_a
            } else {
                EvidenceClass::Assertion
            };
            assert_eq!(sum.evidence_class(), expected);
        }
    }
    let restricted = RestrictionId::new("tenant-confidential").unwrap();
    let a = ticket(&s, 25, "A");
    let mut source = evidence("restricted-explicit-zero", EvidenceClass::Assumed);
    source.restrictions.insert(restricted.clone());
    let zero = numeric(&s, 0, vec![member("zero-activity", "v1")], source);
    let first = aggregate_quantities(&recipe(&s), &[&a, &zero]).unwrap();
    let b = ticket(&s, 5, "B");
    let second = aggregate_quantities(&recipe(&s), &[&first, &b]).unwrap();
    assert_eq!(amount(&second), 30);
    assert_eq!(second.evidence_class(), EvidenceClass::Assertion);
    for original in [&a, &zero, &first, &b] {
        assert!(second.ancestry().contains(original.id()));
    }
    assert!(second.restrictions().contains(&restricted));
    let hidden = second
        .project_at_cut(&s, &cut(&s.world, 15), &BTreeSet::new())
        .unwrap();
    assert_eq!(hidden.state, KnowledgeState::Redacted);
    assert!(
        hidden.id.is_none()
            && hidden.value.is_none()
            && hidden.evidence.is_none()
            && hidden.absence.is_none()
    );
    assert!(
        !serde_json::to_string(&hidden)
            .unwrap()
            .contains(second.id().as_str())
    );
    let mut stricter = recipe(&s);
    stricter.evidence_ceiling = EvidenceClass::Assertion;
    assert_eq!(
        aggregate_quantities(&stricter, &[&a, &b])
            .unwrap()
            .evidence_class(),
        EvidenceClass::Assertion
    );
}

#[test]
fn missing_suppressed_and_conflicted_records_are_never_zero_or_silently_omitted() {
    let s = scope();
    assert_eq!(amount(&ticket(&s, 0, "reported-zero")), 0);
    let cases = [
        (
            MissingValue::Unknown,
            KnowledgeState::Unknown,
            FQUARRY_REF_201,
            3,
        ),
        (
            MissingValue::NotObservable,
            KnowledgeState::NotObservable,
            FQUARRY_REF_201,
            3,
        ),
        (
            MissingValue::Conflicted,
            KnowledgeState::Conflicted,
            FQUARRY_REF_203,
            6,
        ),
        (
            MissingValue::Stale,
            KnowledgeState::Stale,
            FQUARRY_REF_203,
            6,
        ),
        (
            MissingValue::Suppressed,
            KnowledgeState::Redacted,
            FQUARRY_REF_307,
            7,
        ),
        (
            MissingValue::NotApplicable,
            KnowledgeState::NotApplicable,
            FQUARRY_REF_201,
            3,
        ),
        (
            MissingValue::Indeterminate,
            KnowledgeState::Indeterminate,
            FQUARRY_REF_201,
            3,
        ),
    ];
    let a = ticket(&s, 25, "A");
    for (missing, state, code, exit) in cases {
        let claim = QuantityClaim::without_value(
            s.clone(),
            missing,
            evidence("missing-source", EvidenceClass::Assertion),
        )
        .unwrap();
        let view = claim
            .project_at_cut(&s, &cut(&s.world, 15), &BTreeSet::new())
            .unwrap();
        assert!(view.value.is_none());
        assert_eq!(view.state, state);
        assert_refusal(
            aggregate_quantities(&recipe(&s), &[&a, &claim]).unwrap_err(),
            code,
            exit,
        );
    }
    assert_refusal(
        aggregate_quantities(&recipe(&s), &[]).unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    let huge = ticket(&s, i128::MAX, "huge");
    let one = ticket(&s, 1, "one");
    assert_refusal(
        aggregate_quantities(&recipe(&s), &[&huge, &one]).unwrap_err(),
        "FQUARRY-REF-104",
        3,
    );
}

fn search(s: &ClaimScope) -> SearchRecord {
    SearchRecord {
        scope: s.clone(),
        coverage_record: SourceRecordId::new("coverage-1").unwrap(),
        effort_record: SourceRecordId::new("effort-1").unwrap(),
        effort: ExactRatio::from_integer(12),
        effort_unit: UnitId::new("observation-hours").unwrap(),
        sensitivity: ExactRatio::new(4, 5).unwrap(),
        valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
    }
}

#[test]
fn absence_a0_a1_a4_have_no_likelihood_and_a2_needs_resolved_current_search() {
    let s = scope();
    for class in [AbsenceClass::A0, AbsenceClass::A1, AbsenceClass::A4] {
        let absence = AbsenceRecord::uninformative(s.clone(), class).unwrap();
        assert_eq!(
            absence.treatment_at(PosixNanos(15)),
            AbsenceTreatment::NoLikelihood {
                effective_class: class
            }
        );
        let claim = QuantityClaim::without_value(
            s.clone(),
            MissingValue::absence(absence),
            evidence("search-result", EvidenceClass::Measured),
        )
        .unwrap();
        let view = claim
            .project_at_cut(&s, &cut(&s.world, 15), &BTreeSet::new())
            .unwrap();
        assert!(view.value.is_none());
        assert_eq!(
            view.state,
            if class == AbsenceClass::A4 {
                KnowledgeState::Unknown
            } else {
                KnowledgeState::NotObservable
            }
        );
    }
    for class in [AbsenceClass::A2, AbsenceClass::A3] {
        assert_refusal(
            AbsenceRecord::uninformative(s.clone(), class).unwrap_err(),
            FQUARRY_REF_234,
            8,
        );
    }
    let original_record = search(&s);
    let original_digest = original_record.digest().unwrap();
    let original_absence = AbsenceRecord::sensitive_nondetection(
        s.clone(),
        original_record.resolve(&original_digest).unwrap(),
    )
    .unwrap();
    let original_claim = QuantityClaim::without_value(
        s.clone(),
        MissingValue::absence(original_absence),
        evidence("nondetection", EvidenceClass::Measured),
    )
    .unwrap();
    for at in [9, 10, 15, 19, 20, 30] {
        let query_cut = cut(&s.world, at);
        let query_scope = ClaimScope {
            cut: query_cut.id().clone(),
            ..s.clone()
        };
        let record = search(&query_scope);
        let expected = record.digest().unwrap();
        let absence = AbsenceRecord::sensitive_nondetection(
            query_scope.clone(),
            record.resolve(&expected).unwrap(),
        )
        .unwrap();
        let claim = QuantityClaim::without_value(
            query_scope.clone(),
            MissingValue::absence(absence),
            evidence("nondetection", EvidenceClass::Measured),
        )
        .unwrap();
        let view = claim
            .project_at_cut(&query_scope, &query_cut, &BTreeSet::new())
            .unwrap();
        assert!(view.value.is_none());
        if (10..20).contains(&at) {
            assert!(
                matches!(view.absence, Some(AbsenceTreatment::ConditionalNegative { effort, sensitivity, .. })
                if effort == ExactRatio::from_integer(12) && sensitivity == ExactRatio::new(4, 5).unwrap())
            );
        } else {
            assert_eq!(view.state, KnowledgeState::NotObservable);
            assert_eq!(
                view.absence,
                Some(AbsenceTreatment::NoLikelihood {
                    effective_class: AbsenceClass::A1
                })
            );
        }
    }
    // Re-evaluating a source at a later cut does not mutate its historical claim.
    assert!(matches!(
        original_claim
            .project_at_cut(&s, &cut(&s.world, 15), &BTreeSet::new())
            .unwrap()
            .absence,
        Some(AbsenceTreatment::ConditionalNegative { .. })
    ));
    assert_refusal(
        original_claim
            .project_at_cut(&s, &cut(&s.world, 30), &BTreeSet::new())
            .unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    assert_refusal(
        aggregate_quantities(&recipe(&s), &[&original_claim]).unwrap_err(),
        FQUARRY_REF_201,
        3,
    );
}

#[test]
fn bad_search_effort_sensitivity_digest_and_scope_never_admit_a2() {
    let s = scope();
    for effort in [0, -1] {
        let mut invalid = search(&s);
        invalid.effort = ExactRatio::from_integer(effort);
        assert_refusal(invalid.digest().unwrap_err(), FQUARRY_REF_234, 8);
    }
    for sensitivity in [
        ExactRatio::from_integer(0),
        ExactRatio::new(101, 100).unwrap(),
    ] {
        let mut invalid = search(&s);
        invalid.sensitivity = sensitivity;
        assert_refusal(invalid.digest().unwrap_err(), FQUARRY_REF_234, 8);
    }
    let record = search(&s);
    let expected = record.digest().unwrap();
    let mut changed = record.clone();
    changed.effort = ExactRatio::from_integer(13);
    assert_refusal(changed.resolve(&expected).unwrap_err(), FQUARRY_REF_234, 8);
    let mut changed_scope = s.clone();
    changed_scope.support = SupportId::new("other-support").unwrap();
    assert_refusal(
        AbsenceRecord::sensitive_nondetection(changed_scope, record.resolve(&expected).unwrap())
            .unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    let mut encoded = serde_json::to_value(search(&s)).unwrap();
    encoded["valid"]["end"] = serde_json::json!("10");
    let encoded_bytes = serde_json::to_vec(&encoded).unwrap();
    assert_eq!(
        fquarry_wire::canonical::from_strict_json::<SearchRecord>(
            &encoded_bytes,
            fquarry_wire::canonical::DecodeBudget::standard(),
        )
        .unwrap_err()
        .code
        .as_str(),
        "FQUARRY-REF-491"
    );
}

#[test]
fn a3_retains_native_censored_interval_and_never_becomes_exact_zero() {
    let s = scope();
    let threshold = SourceRecordId::new("registered-threshold-v1").unwrap();
    let absence =
        AbsenceRecord::below_threshold(s.clone(), qty(1, &s), qty(5, &s), threshold.clone())
            .unwrap();
    let claim = QuantityClaim::without_value(
        s.clone(),
        MissingValue::absence(absence),
        evidence("below-threshold-report", EvidenceClass::Measured),
    )
    .unwrap();
    let view = claim
        .project_at_cut(&s, &cut(&s.world, 15), &BTreeSet::new())
        .unwrap();
    assert!(view.value.is_none());
    assert_eq!(view.state, KnowledgeState::Estimated);
    assert_eq!(
        view.absence,
        Some(AbsenceTreatment::CensoredInterval {
            lower: qty(1, &s),
            upper: qty(5, &s),
            threshold: threshold.clone()
        })
    );
    for (lower, upper) in [(0, 0), (5, 1), (-1, 5)] {
        assert_refusal(
            AbsenceRecord::below_threshold(
                s.clone(),
                qty(lower, &s),
                qty(upper, &s),
                threshold.clone(),
            )
            .unwrap_err(),
            FQUARRY_REF_234,
            8,
        );
    }
    let mut different = s.clone();
    different.basis.state = MassState::OvenDry;
    assert_refusal(
        AbsenceRecord::below_threshold(s.clone(), qty(0, &s), qty(5, &different), threshold)
            .unwrap_err(),
        "FQUARRY-REF-102",
        3,
    );
}

#[test]
fn population_resolution_checks_bytes_identity_revision_and_scope() {
    let s = scope();
    let manifest = PopulationManifest {
        scope: s.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![member("B", "v1"), member("A", "v1")],
    };
    let expected = manifest.digest().unwrap();
    let resolved = manifest.clone().resolve(&expected).unwrap();
    assert_eq!(resolved.members()[0].activity.as_str(), "A");
    assert_eq!(resolved.members_digest(), &expected);
    let mut reordered = manifest.clone();
    reordered.members.reverse();
    assert_eq!(reordered.digest().unwrap(), expected);
    let mut changed = manifest.clone();
    changed.members[0].revision = RevisionId::new("v2").unwrap();
    assert_refusal(changed.resolve(&expected).unwrap_err(), FQUARRY_REF_234, 8);
    let mut duplicate = manifest.clone();
    duplicate.members.push(member("A", "v2"));
    assert_refusal(duplicate.digest().unwrap_err(), FQUARRY_REF_101, 3);
    let mut cyclic = manifest.clone();
    cyclic.members[0].supersedes = Some(RevisionId::new("v1").unwrap());
    assert_refusal(cyclic.digest().unwrap_err(), FQUARRY_REF_234, 8);
    let mut empty = manifest.clone();
    empty.members.clear();
    assert_refusal(empty.digest().unwrap_err(), FQUARRY_REF_101, 3);
    let mut changed_scope = s.clone();
    changed_scope.cut = EvidenceCutId::new("later-cut").unwrap();
    assert_refusal(
        QuantityClaim::numeric(
            changed_scope,
            qty(50, &s),
            resolved,
            evidence("report", EvidenceClass::Measured),
            ValueState::Known,
        )
        .unwrap_err(),
        FQUARRY_REF_101,
        3,
    );
    assert_eq!(
        fquarry_wire::canonical::from_strict_json::<ObservationOperatorId>(
            br#""""#,
            fquarry_wire::canonical::DecodeBudget::standard(),
        )
        .unwrap_err()
        .code
        .as_str(),
        "FQUARRY-REF-491"
    );
    assert_eq!(
        fquarry_wire::canonical::from_strict_json::<CountedActivityId>(
            br#""activity with spaces""#,
            fquarry_wire::canonical::DecodeBudget::standard(),
        )
        .unwrap_err()
        .code
        .as_str(),
        "FQUARRY-REF-491"
    );
    assert_refusal(
        manifest
            .resolve(&WireDigest::parse_hex(&"0".repeat(64)).unwrap())
            .unwrap_err(),
        FQUARRY_REF_234,
        8,
    );
}

#[test]
fn complete_numeric_projection_requires_complete_coverage_and_known_cutoff() {
    let s = scope();
    let admitted_cut = cut(&s.world, 15);
    for completeness in [
        CutCompleteness::Partial {
            gaps: GapSetRef::new("missing-source-roster").unwrap(),
        },
        CutCompleteness::Unknown,
    ] {
        let mut fields = admitted_cut.fields().clone();
        fields.completeness = completeness;
        let incomplete = EvidenceCut::new(fields).unwrap();
        let scoped = ClaimScope {
            cut: incomplete.id().clone(),
            ..s.clone()
        };
        let a = ticket(&scoped, 25, "A");
        let b = ticket(&scoped, 25, "B");
        let sum = aggregate_quantities(&recipe(&scoped), &[&a, &b]).unwrap();
        assert_refusal(
            sum.project_at_cut(&scoped, &incomplete, &BTreeSet::new())
                .unwrap_err(),
            "FQUARRY-REF-309",
            4,
        );
    }

    let mut fields = admitted_cut.fields().clone();
    fields.known_at = AvailabilityBound::Unknown;
    let unknown = EvidenceCut::new(fields).unwrap();
    let scoped = ClaimScope {
        cut: unknown.id().clone(),
        ..s.clone()
    };
    let claim = ticket(&scoped, 25, "A");
    assert_refusal(
        claim
            .project_at_cut(&scoped, &unknown, &BTreeSet::new())
            .unwrap_err(),
        "FQUARRY-REF-205",
        8,
    );

    let mut source = evidence("restricted-source", EvidenceClass::Measured);
    source
        .restrictions
        .insert(RestrictionId::new("tenant-only").unwrap());
    source.calibration = Some(CalibrationStatus::HindcastOnly);
    let restricted = numeric(&s, 25, vec![member("B", "v1")], source);
    // Authorization remains first: an inaccessible object reveals no mismatch,
    // unknown-cutoff error, ID, quantity, evidence class, calibration or absence detail.
    let hidden = restricted
        .project_at_cut(&scoped, &unknown, &BTreeSet::new())
        .unwrap();
    assert_eq!(
        hidden,
        QuantityProjection {
            id: None,
            value: None,
            state: KnowledgeState::Redacted,
            evidence: None,
            calibration: BTreeSet::new(),
            absence: None
        }
    );
}

#[test]
fn a_calibrated_model_names_the_record_of_its_errors_and_an_uncalibrated_one_has_none() {
    let s = scope();
    let at = cut(&s.world, 15);
    let statuses = [
        None,
        Some(calibrated_by("backtest-2026")),
        Some(CalibrationStatus::HindcastOnly),
        Some(CalibrationStatus::NotCalibratable),
    ];
    let mut refused = Vec::new();
    for class in STRONGEST_FIRST {
        for (number, status) in statuses.iter().enumerate() {
            let source = SourceEvidence {
                calibration: status.clone(),
                ..evidence("source", class)
            };
            let population = PopulationManifest {
                scope: s.clone(),
                grain: PopulationGrain::Lot,
                members: vec![member("A", "v1")],
            };
            let digest = population.digest().unwrap();
            let resolved = population.resolve(&digest).unwrap();
            let made = [
                QuantityClaim::numeric(
                    s.clone(),
                    qty(25, &s),
                    resolved,
                    source.clone(),
                    ValueState::Estimated,
                ),
                QuantityClaim::without_value(s.clone(), MissingValue::Unknown, source),
            ];
            for claim in made {
                match claim {
                    Ok(claim) => {
                        let seen = claim.project_at_cut(&s, &at, &BTreeSet::new()).unwrap();
                        assert_eq!(seen.evidence, Some(class));
                        assert_eq!(seen.calibration, status.iter().cloned().collect());
                    }
                    Err(error) => {
                        assert_refusal(error, "FQUARRY-REF-234", 8);
                        refused.push((class, number));
                    }
                }
            }
        }
    }
    // Each pair twice: with a value and without one.
    let calibrated = EvidenceClass::ModelledCalibrated;
    let uncalibrated = EvidenceClass::ModelledUncalibrated;
    let expected = [
        (calibrated, 0),
        (calibrated, 2),
        (calibrated, 3),
        (uncalibrated, 1),
    ];
    assert_eq!(refused, expected.map(|pair| [pair, pair]).concat());
}

/// The wire form that existed before the status, and the three forms a status has.
#[test]
fn a_source_without_a_calibration_status_keeps_its_bytes() {
    let plain = r#"{"class":"Measured","record":"ticket-1","restrictions":[]}"#;
    let source: SourceEvidence = serde_json::from_str(plain).unwrap();
    assert_eq!(source, evidence("ticket-1", EvidenceClass::Measured));
    let bytes = to_jcs_bytes(&source, DecodeBudget::standard()).unwrap();
    assert_eq!(String::from_utf8(bytes).unwrap(), plain);
    for (text, status) in [
        (
            r#"{"Calibrated":{"record":"backtest"}}"#,
            calibrated_by("backtest"),
        ),
        (r#""HindcastOnly""#, CalibrationStatus::HindcastOnly),
        (r#""NotCalibratable""#, CalibrationStatus::NotCalibratable),
    ] {
        assert_eq!(serde_json::to_string(&status).unwrap(), text);
        assert_eq!(
            serde_json::from_str::<CalibrationStatus>(text).unwrap(),
            status
        );
    }
    for wrong in [
        r#""Calibrated""#,
        r#"{"Calibrated":{}}"#,
        r#"{"Calibrated":{"record":"backtest","error":"0"}}"#,
        r#""hindcast""#,
    ] {
        assert!(
            serde_json::from_str::<CalibrationStatus>(wrong).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn bd006_review_world_reexport_suppressed_precedence_conjunction_and_grains() {
    // Regression #5: WorldRef is publicly re-exported from fquarry_core::contract.
    let reexported_world: fquarry_core::contract::WorldRef = scope().world;
    assert_eq!(reexported_world, scope().world);

    let s = scope();
    let rec = recipe(&s);
    let c = cut(&s.world, 15);

    // Regression #2: Suppressed (FQUARRY-REF-307, exit 7) MUST take precedence over
    // Unknown (201), incompatible scope (101), AND overflow (104) regardless of
    // BLAKE3 ClaimId sort order! Choose a Suppressed claim whose ClaimId sorts
    // STRICTLY AFTER every competing operand so a naive post-sort loop would
    // fail with 201/101/104 instead of 307.
    let unknown = QuantityClaim::without_value(
        s.clone(),
        MissingValue::Unknown,
        evidence("unknown-cell", EvidenceClass::Measured),
    )
    .unwrap();
    let mut wrong_scope = s.clone();
    wrong_scope.support = SupportId::new("wrong-support-scope").unwrap();
    let foreign = ticket(&wrong_scope, 10, "foreign-1");
    let huge_a = ticket(&s, i128::MAX, "huge-a");
    let huge_b = ticket(&s, 1, "huge-b");
    let max_other_id = [unknown.id(), foreign.id(), huge_a.id(), huge_b.id()]
        .into_iter()
        .max()
        .unwrap()
        .clone();
    let suppressed = (0_u32..1000)
        .map(|i| {
            QuantityClaim::without_value(
                s.clone(),
                MissingValue::Suppressed,
                evidence(&format!("suppressed-cell-{i}"), EvidenceClass::Measured),
            )
            .unwrap()
        })
        .find(|claim| claim.id() > &max_other_id)
        .expect("find Suppressed ClaimId sorting strictly after competing operands");
    assert!(suppressed.id() > unknown.id());
    assert!(suppressed.id() > foreign.id());
    assert!(suppressed.id() > huge_a.id());
    assert!(suppressed.id() > huge_b.id());

    for combo in [
        vec![&unknown, &suppressed],
        vec![&suppressed, &unknown],
        vec![&foreign, &suppressed],
        vec![&huge_a, &huge_b, &suppressed],
    ] {
        assert_refusal(
            aggregate_quantities(&rec, &combo).unwrap_err(),
            FQUARRY_REF_307,
            7,
        );
    }

    // Regression (test audit): multi-restriction conjunction requires ALL predicates
    // granted (`is_subset`, NOT `is_disjoint` — granting 1 of 2 stays Redacted!).
    let r1 = RestrictionId::new("restriction-a").unwrap();
    let r2 = RestrictionId::new("restriction-b").unwrap();
    let mut src = evidence("dual-restricted", EvidenceClass::Measured);
    src.restrictions.insert(r1.clone());
    src.restrictions.insert(r2.clone());
    let dual = numeric(&s, 42, vec![member("dual-act", "v1")], src);

    let partial_grant = BTreeSet::from([r1.clone()]);
    let partial_view = dual.project_at_cut(&s, &c, &partial_grant).unwrap();
    assert_eq!(partial_view.state, KnowledgeState::Redacted);
    assert!(partial_view.value.is_none());
    assert!(partial_view.id.is_none());

    let full_grant = BTreeSet::from([r1, r2]);
    let full_view = dual.project_at_cut(&s, &c, &full_grant).unwrap();
    assert_eq!(full_view.state, KnowledgeState::Known);
    assert_eq!(full_view.value, Some(qty(42, &s)));

    // Regression (test audit): ValueState::Estimated, PopulationGrain::Lot, and
    // PopulationGrain::PublisherReportingUnit are all constructed & projected cleanly.
    for grain in [
        PopulationGrain::Lot,
        PopulationGrain::PublisherReportingUnit,
    ] {
        let pop = PopulationManifest {
            scope: s.clone(),
            grain,
            members: vec![member("grain-act", "v1")],
        };
        let dig = pop.digest().unwrap();
        let resolved = pop.resolve(&dig).unwrap();
        let est = QuantityClaim::numeric(
            s.clone(),
            qty(17, &s),
            resolved,
            evidence("estimated-source", EvidenceClass::ModelledCalibrated),
            ValueState::Estimated,
        )
        .unwrap();
        let view = est.project_at_cut(&s, &c, &BTreeSet::new()).unwrap();
        assert_eq!(view.state, KnowledgeState::Estimated);
        assert_eq!(view.value, Some(qty(17, &s)));
        assert_eq!(view.evidence, Some(EvidenceClass::ModelledCalibrated));
    }
}

proptest! {
    #[test]
    fn sums_and_claim_identity_are_invariant_to_input_order(values in prop::collection::vec(0i128..1_000_000, 1..32)) {
        let s = scope();
        let claims: Vec<_> = values.iter().enumerate().map(|(i, value)| ticket(&s, *value, &format!("activity-{i}"))).collect();
        let forward: Vec<_> = claims.iter().collect();
        let reverse: Vec<_> = claims.iter().rev().collect();
        let left = aggregate_quantities(&recipe(&s), &forward).unwrap();
        let right = aggregate_quantities(&recipe(&s), &reverse).unwrap();
        prop_assert_eq!(amount(&left), values.iter().sum::<i128>());
        prop_assert_eq!(left.id(), right.id());
        prop_assert_eq!(&left, &right);
    }

    /// INV-CLAIM-1 over random graphs of at most 32 claims, in which one claim can feed several sums.
    /// The narrow palettes have one right answer, so a sum that always says `Assertion` fails too.
    #[test]
    fn no_sum_is_stronger_than_the_weakest_leaf_or_recipe_behind_it(
        palette in prop_oneof![Just(0usize..8), Just(0usize..2), (0usize..8).prop_map(|rank| rank..rank + 1)],
        leaves in prop::collection::vec(any::<prop::sample::Index>(), 1..=16),
        sums in prop::collection::vec(
            (any::<prop::sample::Index>(), prop::collection::vec(any::<prop::sample::Index>(), 1..6)), 1..=16),
    ) {
        let s = scope();
        let rank_of = |pick: &prop::sample::Index| palette.start + pick.index(palette.len());
        // Each node: the claim, the leaves under it, and the weakest rank among those leaves and their recipes.
        let mut nodes: Vec<(QuantityClaim, BTreeSet<usize>, usize)> = leaves.iter().enumerate().map(|(i, pick)| {
            let name = format!("leaf-{i}");
            let source = evidence(&name, STRONGEST_FIRST[rank_of(pick)]);
            (numeric(&s, 1, vec![member(&name, "v1")], source), BTreeSet::from([i]), rank_of(pick))
        }).collect();
        for (ceiling, picks) in &sums {
            let mut under = BTreeSet::new();
            let mut weakest = rank_of(ceiling);
            let mut inputs = Vec::new();
            for pick in picks {
                let (claim, leaves_under, rank) = pick.get(&nodes);
                if under.is_disjoint(leaves_under) {
                    under.extend(leaves_under);
                    weakest = weakest.max(*rank);
                    inputs.push(claim);
                }
            }
            let with_ceiling = SumRecipe { evidence_ceiling: STRONGEST_FIRST[rank_of(ceiling)], ..recipe(&s) };
            let sum = aggregate_quantities(&with_ceiling, &inputs).unwrap();
            let rank = STRONGEST_FIRST.iter().position(|class| *class == sum.evidence_class()).unwrap();
            prop_assert!(rank >= weakest, "{:?} from {:?}", sum.evidence_class(), STRONGEST_FIRST[weakest]);
            if palette.len() < STRONGEST_FIRST.len() {
                prop_assert_eq!(rank, weakest.max(1), "a sum is at best Derived");
            }
            prop_assert_eq!(amount(&sum), under.len() as i128);
            nodes.push((sum, under, weakest));
        }
    }

    /// Every further input, one of zero tons included, adds its restrictions and removes none.
    #[test]
    fn a_sum_keeps_the_restrictions_of_every_input(
        inputs in prop::collection::vec((0i128..3, prop::collection::btree_set("[a-f]", 0..3)), 1..12),
    ) {
        let s = scope();
        let mut claims = Vec::new();
        let mut needed = BTreeSet::new();
        for (i, (value, names)) in inputs.iter().enumerate() {
            let name = format!("activity-{i}");
            let mut source = evidence(&name, EvidenceClass::Measured);
            source.restrictions = names.iter().map(|name| RestrictionId::new(name).unwrap()).collect();
            needed.extend(source.restrictions.iter().cloned());
            claims.push(numeric(&s, *value, vec![member(&name, "v1")], source));
            let sum = aggregate_quantities(&recipe(&s), &claims.iter().collect::<Vec<_>>()).unwrap();
            prop_assert_eq!(sum.restrictions(), &needed);
        }
    }

    /// Whatever is added to a running total, in one sum or in sums of sums, no calibration status goes away.
    #[test]
    fn a_sum_keeps_the_calibration_status_of_every_input(
        inputs in prop::collection::vec((0i128..3, 0usize..5), 1..12),
    ) {
        let s = scope();
        let kinds = [
            (EvidenceClass::Measured, None),
            (EvidenceClass::ModelledCalibrated, Some(calibrated_by("backtest-a"))),
            (EvidenceClass::ModelledCalibrated, Some(calibrated_by("backtest-b"))),
            (EvidenceClass::ModelledUncalibrated, Some(CalibrationStatus::HindcastOnly)),
            (EvidenceClass::ModelledUncalibrated, Some(CalibrationStatus::NotCalibratable)),
        ];
        let mut claims = Vec::new();
        let mut needed = BTreeSet::new();
        let mut running: Option<QuantityClaim> = None;
        for (i, (value, kind)) in inputs.iter().enumerate() {
            let name = format!("activity-{i}");
            let (class, calibration) = kinds[*kind].clone();
            needed.extend(calibration.clone());
            let source = SourceEvidence { calibration, ..evidence(&name, class) };
            let claim = numeric(&s, *value, vec![member(&name, "v1")], source);
            let parts: Vec<_> = running.iter().chain([&claim]).collect();
            let total = aggregate_quantities(&recipe(&s), &parts).unwrap();
            prop_assert_eq!(total.calibration(), &needed);
            running = Some(total);
            claims.push(claim);
            let sum = aggregate_quantities(&recipe(&s), &claims.iter().collect::<Vec<_>>()).unwrap();
            prop_assert_eq!(sum.calibration(), &needed);
        }
    }

    #[test]
    fn an_expired_search_is_a1_now_and_still_a2_at_its_own_time(
        start in 0i128..1_000,
        length in 1i128..1_000,
        within in any::<prop::sample::Index>(),
        since_expiry in 0i128..1_000,
        effort in 1i128..10_000,
        (found, of) in (1i128..=100).prop_flat_map(|of| (1..=of, Just(of as u128))),
    ) {
        let end = start + length;
        let valid = HalfOpenInterval::new(PosixNanos(start), PosixNanos(end)).unwrap();
        let effort = ExactRatio::from_integer(effort);
        let sensitivity = ExactRatio::new(found, of).unwrap();
        let nondetection = |at: i128| {
            let query_cut = cut(&scope().world, at);
            let s = ClaimScope { cut: query_cut.id().clone(), ..scope() };
            let record = SearchRecord { effort, sensitivity, valid, ..search(&s) };
            let digest = record.digest().unwrap();
            let found_nothing = record.resolve(&digest).unwrap();
            let absence = AbsenceRecord::sensitive_nondetection(s.clone(), found_nothing).unwrap();
            let source = evidence("nondetection", EvidenceClass::Measured);
            let missing = MissingValue::absence(absence);
            (QuantityClaim::without_value(s.clone(), missing, source).unwrap(), s, query_cut)
        };
        let (current, now, now_cut) = nondetection(end + since_expiry);
        let (historical, then, then_cut) = nondetection(start + within.index(length as usize) as i128);
        let view = current.project_at_cut(&now, &now_cut, &BTreeSet::new()).unwrap();
        prop_assert_eq!((view.value, view.state), (None, KnowledgeState::NotObservable));
        prop_assert_eq!(view.absence, Some(AbsenceTreatment::NoLikelihood { effective_class: AbsenceClass::A1 }));
        let view = historical.project_at_cut(&then, &then_cut, &BTreeSet::new()).unwrap();
        prop_assert_eq!((view.value, view.state), (None, KnowledgeState::Unknown));
        let effort_unit = UnitId::new("observation-hours").unwrap();
        prop_assert_eq!(
            view.absence,
            Some(AbsenceTreatment::ConditionalNegative { effort, effort_unit, sensitivity, valid })
        );
        let mixed = historical.project_at_cut(&now, &now_cut, &BTreeSet::new()).unwrap_err();
        prop_assert_eq!((mixed.code(), mixed.exit_code()), (FQUARRY_REF_101, 3));
    }
}
