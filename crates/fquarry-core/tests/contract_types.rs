//! BD-006.01: the shared contract types and their controls (plan §8.4, §8.7, §24.4, §27.5).
//!
//! Expected statuses, sums and probabilities are written out by hand or derived with Python
//! `fractions`; no expectation is read back from the code under test.

use std::collections::BTreeSet;
use std::fmt::Debug;

use fquarry_core::contract::uncertainty::*;
use fquarry_core::contract::*;
use fquarry_core::ids::{EvidenceCutId, MethodEditionId, SimRunId, SimWorldId, SupportId};
use fquarry_core::money::ExactRatio;
use fquarry_core::time::HalfOpenInterval;
use fquarry_core::units::Qty;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

mod claim_fixtures;
use claim_fixtures::*;

fn total(claims: &[&QuantityClaim], aliases: &[ActivityAlias]) -> TotalProjection {
    claim_fixtures::total(claims, aliases).unwrap()
}

/// A target of 160 st whose one input a latent moves by up to 60 st.
fn rooted_claim(class: EvidenceClass) -> (QuantityClaim, QuantityClaim, ResolvedUncertainty) {
    let input = Term {
        name: "component-x",
        value: 0,
        coefficient: int(-1),
        loadings: &[("x", 1)],
        restricted: &[],
    };
    let worlds: [World<'_>; 2] = [
        ("anchor", &[("x", 0)], None),
        ("shifted", &[("x", 60)], None),
    ];
    let model = Model::new(160, class, 160, &[input], &worlds);
    let root = model.resolve().unwrap();
    (model.target, model.inputs[0].clone(), root)
}

/// Encode canonically, decode, and encode again: same value, same bytes.
fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    let bytes = to_jcs_bytes(value, DecodeBudget::standard()).unwrap();
    let back: T = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&back, value);
    assert_eq!(
        to_jcs_bytes(&back, DecodeBudget::standard()).unwrap(),
        bytes
    );
}

// --- Identity-only references -------------------------------------------------------------------

macro_rules! check_identity {
    ($($name:ident),+ $(,)?) => {$(
        let id = $name::new("ref:one").unwrap();
        assert_eq!(id.as_str(), "ref:one", stringify!($name));
        assert_eq!(serde_json::to_value(&id).unwrap(), json!("ref:one"), stringify!($name));
        round_trip(&id);
        for bad in ["", "two words", "tab\there"] {
            assert!($name::new(bad).is_err(), "{} accepted {bad:?}", stringify!($name));
            assert!(
                serde_json::from_value::<$name>(json!(bad)).is_err(),
                "{} decoded {bad:?}", stringify!($name)
            );
        }
    )+};
}

#[test]
fn every_identity_reference_round_trips_and_refuses_malformed_text() {
    check_identity!(
        SiteId,
        LegalEntityId,
        SiteRevisionId,
        OperationEpisodeId,
        PartyId,
        PrincipalRoleRef,
        ObligationCaseRef,
        HoldEpoch,
        MovementId,
        FeasibleScheduleRef,
        CapacitySlotRef,
        TourCertificateRef,
        ReclaimWitnessRef,
        QualificationReceiptRef,
        SupportMappingId,
        VerifierReceiptId,
        ScenarioPairSpecRef,
        ObservationDesignRef,
        CausalEvidenceCardRef,
        InterventionId,
        AssignmentSpecRef,
        InterferenceSpecRef,
        CounterfactualDefRef,
        InformationTargetRef,
        AdmissibleSetRef,
        CoverageTargetRef,
        ConditioningEventRef,
        SamplingDependenceSpecRef,
        JointSetConstructionRef,
        DecisionPopulationRef,
        CoverageRefreshPolicyRef,
        CoverageGapRef,
        PhysicalScopeProofRef,
        CoverageContractRef,
        CoverageProofRef,
        PairedFeasibilityAuditRef,
        FeasibleWitnessRef,
        InformationCutProofId,
        NumericalEnclosureMethodRef,
        FailureGuaranteeRef,
        PriorIntervalRef,
        PlanOfRecordRef,
        ReviewReceiptRef,
        CustodyTransferEventRef,
        SourceEventRef,
        PolicyRef,
        CarrierRelationship,
        GeoArtifactId,
        ClusterId,
        CategoryListId,
        CategoryId,
    );
}

#[test]
fn a_freight_role_is_principal_or_agent_and_nothing_else() {
    for (role, encoded) in [
        (FreightRole::Principal, "Principal"),
        (FreightRole::Agent, "Agent"),
    ] {
        assert_eq!(serde_json::to_value(role).unwrap(), json!(encoded));
        round_trip(&role);
    }
    for other in ["Broker", "principal", ""] {
        assert!(serde_json::from_value::<FreightRole>(json!(other)).is_err());
    }
}

#[test]
fn a_support_has_one_canonical_form_and_its_optional_parts_are_left_out() {
    let mut support = SupportSpec {
        spatial: SpatialSupport {
            support_id: SupportId::new("dfw-9-county").unwrap(),
            label: "DFW nine counties".into(),
            crs_horizontal: "EPSG:4269".into(),
            crs_vertical: Some("EPSG:5703".into()),
        },
        role: SupportRole::Destination,
        time: TimeSupport {
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
            clock_label: "America/Chicago".into(),
        },
        geography: Some(GeoArtifactId::new("geo:1").unwrap()),
        basis: EvidenceCutId::new("cut:1").unwrap(),
        cluster: Some(ClusterId::new("cluster:7").unwrap()),
    };
    support.validate().unwrap();
    round_trip(&support);
    let full = r#"{"basis":"cut:1","cluster":"cluster:7","geography":"geo:1","role":"Destination","spatial":{"crs_horizontal":"EPSG:4269","crs_vertical":"EPSG:5703","label":"DFW nine counties","support_id":"dfw-9-county"},"time":{"clock_label":"America/Chicago","valid":{"end":"20","start":"10"}}}"#;
    let bytes = |s: &SupportSpec| {
        String::from_utf8(to_jcs_bytes(s, DecodeBudget::standard()).unwrap()).unwrap()
    };
    assert_eq!(bytes(&support), full);

    support.spatial.crs_vertical = None;
    support.geography = None;
    support.cluster = None;
    round_trip(&support);
    let sparse = r#"{"basis":"cut:1","role":"Destination","spatial":{"crs_horizontal":"EPSG:4269","label":"DFW nine counties","support_id":"dfw-9-county"},"time":{"clock_label":"America/Chicago","valid":{"end":"20","start":"10"}}}"#;
    assert_eq!(bytes(&support), sparse);

    for (role, encoded) in [
        (SupportRole::Origin, "Origin"),
        (SupportRole::Destination, "Destination"),
        (SupportRole::Custody, "Custody"),
        (SupportRole::Qualification, "Qualification"),
        (SupportRole::ObservationFrame, "ObservationFrame"),
    ] {
        assert_eq!(serde_json::to_value(role).unwrap(), json!(encoded));
        round_trip(&role);
    }

    // The decoder takes the listed fields only, and needs each one that is not optional.
    let value: Value = serde_json::from_str(sparse).unwrap();
    for field in ["basis", "role", "spatial", "time"] {
        let mut partial = value.clone();
        partial.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<SupportSpec>(partial).is_err(),
            "{field} was optional"
        );
    }
    let mut extra = value;
    extra["owner"] = json!("site:a");
    assert!(serde_json::from_value::<SupportSpec>(extra).is_err());

    // Blank text names no place, datum or clock.
    let blank: [fn(&mut SupportSpec); 3] = [
        |s| s.spatial.label = " ".into(),
        |s| s.spatial.crs_horizontal.clear(),
        |s| s.time.clock_label.clear(),
    ];
    for edit in blank {
        let mut unnamed = support.clone();
        edit(&mut unnamed);
        assert!(unnamed.validate().is_err());
    }
}

#[test]
fn authz_names_are_the_contract_types() {
    // Assignments compile only if both paths name one type.
    let site: SiteId = fquarry_core::authz::obligation::SiteId::new("site:a").unwrap();
    let case: ObligationCaseRef =
        fquarry_core::authz::obligation::ObligationCaseRef::new("case:a").unwrap();
    let role: PrincipalRoleRef =
        fquarry_core::authz::obligation::PrincipalRoleRef::new("role:a").unwrap();
    assert_eq!(
        (site.as_str(), case.as_str(), role.as_str()),
        ("site:a", "case:a", "role:a")
    );
}

// --- Evaluation designs -------------------------------------------------------------------------

fn evidence_of_each_design() -> [(EvaluationDesign, EvaluationEvidence); 4] {
    [
        (
            EvaluationDesign::SimulatorPairedContrast,
            EvaluationEvidence::SimulatorPairedContrast(
                ScenarioPairSpecRef::new("pair:1").unwrap(),
            ),
        ),
        (
            EvaluationDesign::ObservationalConcordance,
            EvaluationEvidence::ObservationalConcordance(
                ObservationDesignRef::new("obs:1").unwrap(),
            ),
        ),
        (
            EvaluationDesign::OperatorRandomizedTrial,
            EvaluationEvidence::OperatorRandomizedTrial(
                CausalEvidenceCardRef::new("rct:1").unwrap(),
            ),
        ),
        (
            EvaluationDesign::QualifiedQuasiExperiment,
            EvaluationEvidence::QualifiedQuasiExperiment(
                CausalEvidenceCardRef::new("quasi:1").unwrap(),
            ),
        ),
    ]
}

#[test]
fn evaluation_evidence_must_have_the_declared_design() {
    let all = evidence_of_each_design();
    for (declared, _) in &all {
        for (actual, evidence) in &all {
            let built = DeclaredEvaluation::new(*declared, evidence.clone());
            let encoded = json!({"design": declared, "evidence": evidence});
            let decoded = serde_json::from_value::<DeclaredEvaluation>(encoded);
            if declared == actual {
                let built = built.unwrap();
                assert_eq!(built.design(), *declared);
                assert_eq!(built.evidence(), evidence);
                assert_eq!(decoded.unwrap(), built);
                round_trip(&built);
            } else {
                let refusal = built.unwrap_err();
                assert_eq!(
                    (refusal.code(), refusal.exit_code()),
                    ("FQUARRY-REF-461", 3)
                );
                assert!(decoded.unwrap_err().to_string().contains("FQUARRY-REF-461"));
            }
        }
        round_trip(declared);
    }
}

#[test]
fn an_estimand_admission_round_trips_and_needs_every_field() {
    let admission = EstimandAdmission {
        intervention: InterventionId::new("dispatch-rule-v2").unwrap(),
        authority: PrincipalRoleRef::new("role:operations-manager").unwrap(),
        unit: ExperimentalUnitKind::Shift,
        horizon: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
        assignment_or_instrument: AssignmentSpecRef::new("alternate-shifts").unwrap(),
        interference_model: InterferenceSpecRef::new("shared-loader").unwrap(),
        counterfactual: CounterfactualDefRef::new("prior-dispatch-rule").unwrap(),
        coverage: SupportScopeRef::new("pit-1").unwrap(),
        info_target: InformationTargetRef::new("half-width-5-st").unwrap(),
    };
    round_trip(&admission);
    let full = serde_json::to_value(&admission).unwrap();
    assert_eq!(full.as_object().unwrap().len(), 9);
    for field in full.as_object().unwrap().keys() {
        let mut partial = full.clone();
        partial.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<EstimandAdmission>(partial).is_err(),
            "{field} was optional"
        );
    }
    for unit in [
        ExperimentalUnitKind::Shift,
        ExperimentalUnitKind::Day,
        ExperimentalUnitKind::LoaderBlock,
        ExperimentalUnitKind::Campaign,
    ] {
        round_trip(&unit);
    }
}

// --- Counted populations and aliases ------------------------------------------------------------

fn amount(quantity: Option<Qty>) -> Option<ExactRatio> {
    quantity.map(Qty::amount)
}

#[test]
fn fifty_forty_eight_and_the_refused_seventy_three() {
    let s = scope();
    let a = ticket(&s, 25, "custody-A");
    let b = ticket(&s, 25, "custody-B");
    let complete = total(&[&a, &b], &[]);
    assert_eq!(amount(complete.value), Some(int(50)));
    assert_eq!(
        (complete.state, complete.exit_code()),
        (KnowledgeState::Known, 0)
    );
    assert_eq!(
        complete.population.unwrap().resolution,
        PopulationResolution::Disjoint
    );

    let revised = mass(
        &s,
        int(23),
        &[("custody-A", "v2", Some("v1"))],
        EvidenceClass::Measured,
        &[],
    );
    assert_eq!(amount(total(&[&revised, &b], &[]).value), Some(int(48)));

    // 25 + 25 + 23 = 73 counts custody-A twice, with or without an open alias elsewhere.
    for aliases in [vec![], vec![alias("custody-A", "custody-B")]] {
        let refusal =
            aggregate_with_aliases(&recipe(&s), &[&a, &b, &revised], &aliases).unwrap_err();
        assert_eq!(
            (refusal.code(), refusal.exit_code()),
            ("FQUARRY-REF-101", 3)
        );
    }
}

#[test]
fn an_unresolved_alias_bounds_the_total_and_names_itself() {
    let s = scope();
    let a = ticket(&s, 25, "custody-A");
    let b = ticket(&s, 23, "permit-77");
    let c = ticket(&s, 10, "custody-C");
    let open = alias("permit-77", "custody-A");
    let result = total(&[&a, &b, &c], std::slice::from_ref(&open));
    // One activity: 10 + 23 or 10 + 25. Two activities: 10 + 25 + 23.
    assert_eq!(result.value, None, "a bound must never look like a total");
    assert_eq!(amount(result.unaffected), Some(int(10)));
    assert_eq!(amount(result.lower), Some(int(33)));
    assert_eq!(amount(result.upper), Some(int(58)));
    assert_eq!(result.exit_code(), 4);
    assert_eq!(result.state, KnowledgeState::Estimated);
    assert_eq!(
        result.population.as_ref().unwrap().resolution,
        PopulationResolution::UnresolvedAlias
    );
    assert_eq!(result.reasons.len(), 1);
    let summary = &result.reasons[0].summary;
    for named in [
        "custody-A",
        "permit-77",
        "permit-crosswalk-7",
        "gate-1:hour-1",
    ] {
        assert!(summary.contains(named), "{named} missing from {summary}");
    }

    // An alias about an activity outside this population changes nothing.
    let elsewhere = total(&[&a, &c], std::slice::from_ref(&open));
    assert_eq!(amount(elsewhere.value), Some(int(35)));
    assert_eq!(elsewhere.exit_code(), 0);

    // Three names for one activity: the least of the three, or their sum.
    let chain = total(&[&a, &b, &c], &[open, alias("permit-77", "custody-C")]);
    assert_eq!(amount(chain.lower), Some(int(10)));
    assert_eq!(amount(chain.upper), Some(int(58)));
    assert_eq!(chain.unaffected, None);
    assert_eq!(chain.reasons.len(), 2);

    // A multi-activity claim does not say how much of it is aliased, so it guarantees nothing.
    let lump = mass(
        &s,
        int(40),
        &[("custody-D", "v1", None), ("custody-E", "v1", None)],
        EvidenceClass::Measured,
        &[],
    );
    let coarse = total(&[&c, &lump], &[alias("custody-C", "custody-D")]);
    assert_eq!(amount(coarse.lower), Some(int(0)));
    assert_eq!(amount(coarse.upper), Some(int(50)));

    let same = ActivityAlias::new(
        activity("x"),
        activity("x"),
        SourceRecordId::new("r").unwrap(),
    );
    assert_eq!(same.unwrap_err().exit_code(), 8);
}

#[test]
fn a_withheld_total_does_not_reveal_that_an_alias_is_open() {
    let s = scope();
    let secret = mass(
        &s,
        int(25),
        &[("custody-A", "v1", None)],
        EvidenceClass::Measured,
        &["tenant-only"],
    );
    let b = ticket(&s, 23, "permit-77");
    let cut = cut_at(&s.world, 15);
    let project = |aliases: &[ActivityAlias], granted: &BTreeSet<RestrictionId>| {
        aggregate_with_aliases(&recipe(&s), &[&secret, &b], aliases)
            .unwrap()
            .project_at_cut(&s, &cut, granted)
            .unwrap()
    };
    let open = [alias("custody-A", "permit-77")];
    let withheld = project(&open, &BTreeSet::new());
    assert_eq!(withheld.state, KnowledgeState::Redacted);
    assert_eq!(withheld, project(&[], &BTreeSet::new()));
    assert!(!format!("{withheld:?}").contains("custody-A"));
    let granted = BTreeSet::from([RestrictionId::new("tenant-only").unwrap()]);
    assert_eq!(project(&open, &granted).exit_code(), 4);
}

#[test]
fn a_population_reference_resolves_its_own_members_only() {
    let s = scope();
    let members = manifest(&s, &[("custody-A", "v1", None), ("custody-B", "v1", None)]);
    let resolved = members.clone().resolve(&members.digest().unwrap()).unwrap();
    let reference = resolved.reference();
    round_trip(&reference);
    assert_eq!(reference.grain, PopulationGrain::CustodyEvent);
    assert_eq!(reference.resolve(members.clone()).unwrap(), resolved);

    let reconciled = CountedPopulationRef {
        resolution: PopulationResolution::ReconciledAllocation {
            mapping: SupportMappingId::new("county-to-metro-v1").unwrap(),
        },
        ..reference.clone()
    };
    round_trip(&reconciled);
    assert_eq!(reconciled.resolve(members.clone()).unwrap(), resolved);

    let other = manifest(&s, &[("custody-A", "v1", None)]);
    assert_eq!(reference.resolve(other).unwrap_err().exit_code(), 8);
    let mut lots = members.clone();
    lots.grain = PopulationGrain::Lot;
    assert_eq!(reference.resolve(lots).unwrap_err().code(), FQUARRY_REF_101);
    let open = CountedPopulationRef {
        resolution: PopulationResolution::UnresolvedAlias,
        ..reference
    };
    round_trip(&open);
    assert_eq!(open.resolve(members).unwrap_err().code(), FQUARRY_REF_201);
}

// --- Categories ---------------------------------------------------------------------------------

fn category_scope() -> CategoryScope {
    let ClaimScope { world, cut, .. } = scope();
    CategoryScope {
        world,
        measurand: MeasurandId::new("surface-class").unwrap(),
        family: MeasurandFamily::Contract {
            rule: RuleEditionId::new("rated-source-catalog-2026").unwrap(),
        },
        method_edition: MethodEditionId::new("polish-method-v1").unwrap(),
        support: SupportId::new("producer-1").unwrap(),
        cut,
    }
}

fn category(name: &str) -> CategoryId {
    CategoryId::new(name).unwrap()
}

fn classes(id: &str, names: &[&str]) -> CategoryList {
    CategoryList {
        id: CategoryListId::new(id).unwrap(),
        names: names.iter().map(|name| category(name)).collect(),
    }
}

fn listed(restricted: &[&str]) -> SourceEvidence {
    SourceEvidence {
        record: SourceRecordId::new("catalog-row-1").unwrap(),
        class: EvidenceClass::Measured,
        restrictions: restrictions(restricted),
        calibration: None,
    }
}

fn class_b(restricted: &[&str]) -> CategoryClaim {
    CategoryClaim::named(
        category_scope(),
        classes("agency-1", &["A", "B", "C"]),
        category("B"),
        listed(restricted),
        ValueState::Known,
    )
    .unwrap()
}

fn project(claim: &CategoryClaim, granted: &[&str]) -> CategoryProjection {
    let scope = category_scope();
    let cut = cut_at(&scope.world, 15);
    claim
        .project_at_cut(&scope, &cut, &restrictions(granted))
        .unwrap()
}

#[test]
fn a_category_is_a_name_of_its_closed_list_without_a_number() {
    let claim = class_b(&[]);
    assert_eq!(
        serde_json::to_value(project(&claim, &[])).unwrap(),
        json!({
            "id": claim.id().as_str(),
            "value": {"list": "agency-1", "name": "B"},
            "state": "Known",
            "evidence": "Measured",
        })
    );
    let list = classes("agency-1", &["A", "B", "C"]);
    let refused = CategoryClaim::named(
        category_scope(),
        list.clone(),
        category("D"),
        listed(&[]),
        ValueState::Known,
    )
    .unwrap_err();
    assert_eq!((refused.code(), refused.exit_code()), (FQUARRY_REF_234, 8));

    // The same letter of another agency is another claim, and so is the same letter out of a longer list.
    for other in [
        classes("agency-2", &["A", "B", "C"]),
        classes("agency-1", &["A", "B", "C", "D"]),
    ] {
        let state = ValueState::Known;
        let other =
            CategoryClaim::named(category_scope(), other, category("B"), listed(&[]), state)
                .unwrap();
        assert_ne!(other.id(), claim.id());
    }

    // A model that puts a source into a class is an estimate and keeps its calibration status.
    let modelled = SourceEvidence {
        class: EvidenceClass::ModelledUncalibrated,
        calibration: Some(CalibrationStatus::HindcastOnly),
        ..listed(&[])
    };
    let estimated = CategoryClaim::named(
        category_scope(),
        list.clone(),
        category("A"),
        modelled.clone(),
        ValueState::Estimated,
    )
    .unwrap();
    let view = project(&estimated, &[]);
    assert_eq!(view.state, KnowledgeState::Estimated);
    assert_eq!(view.calibration, Some(CalibrationStatus::HindcastOnly));
    let unproven = SourceEvidence {
        class: EvidenceClass::ModelledCalibrated,
        ..modelled
    };
    let refused = CategoryClaim::named(
        category_scope(),
        list,
        category("A"),
        unproven,
        ValueState::Estimated,
    )
    .unwrap_err();
    assert_eq!((refused.code(), refused.exit_code()), (FQUARRY_REF_234, 8));
}

#[test]
fn a_category_claim_without_a_value_keeps_its_state_and_names_no_category() {
    for (missing, state) in [
        (MissingValue::Unknown, KnowledgeState::Unknown),
        (MissingValue::NotObservable, KnowledgeState::NotObservable),
        (MissingValue::Conflicted, KnowledgeState::Conflicted),
        (MissingValue::Stale, KnowledgeState::Stale),
        (MissingValue::NotApplicable, KnowledgeState::NotApplicable),
        (MissingValue::Indeterminate, KnowledgeState::Indeterminate),
    ] {
        let claim = CategoryClaim::without_value(category_scope(), missing, listed(&[])).unwrap();
        let view = project(&claim, &[]);
        assert_eq!((view.value, view.state), (None, state));
        assert_eq!(view.id.as_ref(), Some(claim.id()));
        assert_eq!(view.evidence, Some(EvidenceClass::Measured));
    }

    let searched = AbsenceRecord::uninformative(scope(), AbsenceClass::A0).unwrap();
    let missing = MissingValue::absence(searched);
    let refused = CategoryClaim::without_value(category_scope(), missing, listed(&[])).unwrap_err();
    assert_eq!((refused.code(), refused.exit_code()), (FQUARRY_REF_234, 8));
}

#[test]
fn a_category_projection_checks_visibility_then_scope_then_cut() {
    let hidden = CategoryProjection {
        id: None,
        value: None,
        state: KnowledgeState::Redacted,
        evidence: None,
        calibration: None,
    };
    let claim = class_b(&["tenant-only"]);
    assert_eq!(project(&claim, &[]), hidden);
    assert!(project(&claim, &["tenant-only"]).value.is_some());
    let withheld =
        CategoryClaim::without_value(category_scope(), MissingValue::Suppressed, listed(&[]))
            .unwrap();
    assert_eq!(project(&withheld, &[]), hidden);

    let asked = category_scope();
    let own_cut = cut_at(&asked.world, 15);
    let later = cut_at(&asked.world, 16);
    let others = [
        CategoryScope {
            world: WorldRef::Sim(
                SimRunId::new("run-2").unwrap(),
                SimWorldId::new("world-1").unwrap(),
            ),
            ..asked.clone()
        },
        CategoryScope {
            measurand: MeasurandId::new("frost-class").unwrap(),
            ..asked.clone()
        },
        CategoryScope {
            family: MeasurandFamily::Contract {
                rule: RuleEditionId::new("rated-source-catalog-2027").unwrap(),
            },
            ..asked.clone()
        },
        CategoryScope {
            method_edition: MethodEditionId::new("polish-method-v2").unwrap(),
            ..asked.clone()
        },
        CategoryScope {
            support: SupportId::new("producer-2").unwrap(),
            ..asked.clone()
        },
        CategoryScope {
            cut: later.id().clone(),
            ..asked.clone()
        },
    ];
    for other in others {
        let refused = class_b(&[]).project_at_cut(&other, &own_cut, &BTreeSet::new());
        assert_eq!(refused, Err(ClaimError::IncompatibleScope));
        // Who may not see the claim does not learn that the scope is wrong either.
        let opaque = claim.project_at_cut(&other, &own_cut, &BTreeSet::new());
        assert_eq!(opaque, Ok(hidden.clone()));
    }
    let refused = class_b(&[]).project_at_cut(&asked, &later, &BTreeSet::new());
    assert_eq!(refused, Err(ClaimError::IncompatibleScope));
}

// --- Bound statuses -----------------------------------------------------------------------------

fn statuses(lower: i128, upper: i128, m: i128, witnesses: &[PairedWitness]) -> BoundStatuses {
    let margin = outcome(m);
    let evidence = verified(&margin, witnesses);
    let receipt =
        BoundReceipt::derive(numerical(lower, upper), exact_physical(), &evidence, None).unwrap();
    receipt.check(&evidence).unwrap();
    round_trip(&receipt);
    receipt.statuses
}

#[test]
fn all_twenty_eight_ordered_intervals_at_margin_three() {
    use DirectionStatus as D;
    use MaterialityStatus as M;
    // Written out from the §8.4 rules: positive iff L > 0, negative iff U < 0, zero iff L = U = 0;
    // within iff [L, U] is inside [-3, 3], above iff L > 3, beyond iff U < -3.
    let table: [(i128, i128, D, M); 28] = [
        (-4, -4, D::Negative, M::BeyondNegativeMargin),
        (-4, -3, D::Negative, M::Unresolved),
        (-4, -1, D::Negative, M::Unresolved),
        (-4, 0, D::Unresolved, M::Unresolved),
        (-4, 1, D::Unresolved, M::Unresolved),
        (-4, 3, D::Unresolved, M::Unresolved),
        (-4, 4, D::Unresolved, M::Unresolved),
        (-3, -3, D::Negative, M::WithinMargin),
        (-3, -1, D::Negative, M::WithinMargin),
        (-3, 0, D::Unresolved, M::WithinMargin),
        (-3, 1, D::Unresolved, M::WithinMargin),
        (-3, 3, D::Unresolved, M::WithinMargin),
        (-3, 4, D::Unresolved, M::Unresolved),
        (-1, -1, D::Negative, M::WithinMargin),
        (-1, 0, D::Unresolved, M::WithinMargin),
        (-1, 1, D::Unresolved, M::WithinMargin),
        (-1, 3, D::Unresolved, M::WithinMargin),
        (-1, 4, D::Unresolved, M::Unresolved),
        (0, 0, D::ExactZero, M::WithinMargin),
        (0, 1, D::Unresolved, M::WithinMargin),
        (0, 3, D::Unresolved, M::WithinMargin),
        (0, 4, D::Unresolved, M::Unresolved),
        (1, 1, D::Positive, M::WithinMargin),
        (1, 3, D::Positive, M::WithinMargin),
        (1, 4, D::Positive, M::Unresolved),
        (3, 3, D::Positive, M::WithinMargin),
        (3, 4, D::Positive, M::Unresolved),
        (4, 4, D::Positive, M::AbovePositiveMargin),
    ];
    for (lower, upper, direction, materiality) in table {
        let got = statuses(lower, upper, 3, &[]);
        assert_eq!(
            (got.direction, got.materiality),
            (direction, materiality),
            "[{lower}, {upper}]"
        );
        assert_eq!(got.proof, NumericalProofStatus::VerifiedOuter);
    }
    // The bead's further named intervals.
    for (lower, upper, direction, materiality) in [
        (-2, -1, D::Negative, M::WithinMargin),
        (4, 5, D::Positive, M::AbovePositiveMargin),
        (-5, -4, D::Negative, M::BeyondNegativeMargin),
    ] {
        let got = statuses(lower, upper, 3, &[]);
        assert_eq!(
            (got.direction, got.materiality),
            (direction, materiality),
            "[{lower}, {upper}]"
        );
    }
}

#[test]
fn a_reversal_needs_feasible_witnesses_of_both_signs() {
    let one_sign = [witness("w:high", 4)];
    let both = [witness("w:high", 4), witness("w:low", -4)];
    assert_eq!(
        statuses(-4, 4, 3, &one_sign).direction,
        DirectionStatus::Unresolved
    );
    let reversed = statuses(-4, 4, 3, &both);
    assert_eq!(reversed.direction, DirectionStatus::FeasibleReversal);
    assert_eq!(reversed.materiality, MaterialityStatus::Unresolved);
}

#[test]
fn a_status_never_outruns_its_evidence() {
    let m = outcome(3);
    let derive = |numerical, evidence: &ResolvedBoundEvidence<'_>| {
        BoundReceipt::derive(numerical, exact_physical(), evidence, None).map(|r| r.statuses)
    };
    let unresolved = (DirectionStatus::Unresolved, MaterialityStatus::Unresolved);

    // No enclosure, an empty set, or a skipped variant leaves the proof unverified.
    let mut no_enclosure = numerical(4, 5);
    no_enclosure.delta_outer = None;
    let mut maybe_empty = numerical(4, 5);
    maybe_empty.nonempty_set = None;
    let mut skipped = numerical(4, 5);
    skipped.covered_variants =
        VariantCoverage::new(variants(&["base", "wet"]), variants(&["base"])).unwrap();
    for weak in [no_enclosure, maybe_empty, skipped] {
        let got = derive(weak, &verified(&m, &[])).unwrap();
        assert_eq!(got.proof, NumericalProofStatus::Unverified);
        assert_eq!((got.direction, got.materiality), unresolved);
    }

    // Without feasibility throughout, there is no sign for the whole set.
    for feasibility in [
        FeasibilityStatus::ProposedInfeasible,
        FeasibilityStatus::BaselineUnavailable,
        FeasibilityStatus::AllInfeasible,
        FeasibilityStatus::Conflict,
        FeasibilityStatus::Open,
    ] {
        let evidence = ResolvedBoundEvidence {
            feasibility,
            ..verified(&m, &[])
        };
        let got = derive(numerical(4, 5), &evidence).unwrap();
        assert_eq!(got.feasibility, feasibility);
        assert_eq!(got.proof, NumericalProofStatus::VerifiedOuter);
        assert_eq!((got.direction, got.materiality), unresolved);
    }

    // Unsound combinations refuse before anything is rendered.
    let outside = [witness("w:out", 9)];
    let twice = [witness("w:a", 4), witness("w:a", 5)];
    let inside = [witness("w:a", 4)];
    let negative = outcome(-1);
    let none_feasible = ResolvedBoundEvidence {
        feasibility: FeasibilityStatus::AllInfeasible,
        ..verified(&m, &inside)
    };
    for evidence in [
        verified(&m, &outside),
        verified(&m, &twice),
        verified(&negative, &[]),
        none_feasible,
    ] {
        let refusal = derive(numerical(4, 5), &evidence).unwrap_err();
        assert_eq!(
            (refusal.code(), refusal.exit_code()),
            ("FQUARRY-REF-234", 8)
        );
    }
    let mut elsewhere = numerical(4, 5);
    elsewhere.declared_set = AdmissibleSetRef::new("set:other").unwrap();
    assert_eq!(
        derive(elsewhere, &verified(&m, &[])).unwrap_err().code(),
        "FQUARRY-REF-234"
    );
    let dollars = OutcomeAmount {
        basis: OutcomeBasis::Money(money_basis()),
        amount: int(3),
    };
    assert_eq!(
        derive(numerical(4, 5), &verified(&dollars, &[]))
            .unwrap_err()
            .code(),
        "FQUARRY-REF-102"
    );
    assert!(OutcomeEnclosure::new(mass_basis(), int(2), int(1)).is_err());
    assert!(VariantCoverage::new(variants(&[]), variants(&[])).is_err());
    assert!(VariantCoverage::new(variants(&["a"]), variants(&["b"])).is_err());
}

#[test]
fn a_decoded_receipt_with_a_stronger_status_is_refused() {
    let m = outcome(3);
    let evidence = verified(&m, &[]);
    let honest = BoundReceipt::derive(numerical(1, 4), exact_physical(), &evidence, None).unwrap();
    honest.check(&evidence).unwrap();
    let mut encoded = serde_json::to_value(&honest).unwrap();
    encoded["statuses"]["materiality"] = json!("AbovePositiveMargin");
    let forged: BoundReceipt = serde_json::from_value(encoded).unwrap();
    let refusal = forged.check(&evidence).unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.exit_code()),
        ("FQUARRY-REF-234", 8)
    );

    // Decoding itself refuses an inverted enclosure.
    let mut inverted = serde_json::to_value(&honest).unwrap();
    inverted["numerical"]["delta_outer"]["lower"] = json!({"num": "5", "den": "1"});
    assert!(serde_json::from_value::<BoundReceipt>(inverted).is_err());
}

#[test]
fn the_human_line_and_the_machine_encoding_use_the_same_words() {
    let got = statuses(1, 4, 3, &[]);
    let machine = serde_json::to_value(got).unwrap();
    let words: Vec<String> = [
        "feasibility",
        "direction",
        "materiality",
        "coverage",
        "proof",
    ]
    .iter()
    .map(|axis| format!("{axis} {}", machine[*axis].as_str().unwrap()))
    .collect();
    assert_eq!(got.to_string(), words.join(", "));
}

// --- Set coverage -------------------------------------------------------------------------------

#[test]
fn a_hundred_marginal_intervals_do_not_cover_the_whole_set() {
    // Python fractions: (19/20)^100 = 0.005920529220334025..., (1999/2000)^100 =
    // 0.951217530242328...
    let fives =
        joint_coverage(&[probability(1, 20); 100], SamplingDependence::Independent).unwrap();
    assert!(fives.lower > ratio(5_920_529_220_333, 1_000_000_000_000_000));
    assert!(fives.upper < ratio(5_920_529_220_335, 1_000_000_000_000_000));
    let allocated = joint_coverage(
        &[probability(1, 2000); 100],
        SamplingDependence::Independent,
    )
    .unwrap();
    assert!(allocated.lower > ratio(951_217_530_242_327, 1_000_000_000_000_000));
    assert!(allocated.upper < ratio(951_217_530_242_330, 1_000_000_000_000_000));
    // Union bound: 1 - 100/2000 = 19/20 exactly, whatever the dependence.
    let union =
        joint_coverage(&[probability(1, 2000); 100], SamplingDependence::Arbitrary).unwrap();
    assert_eq!(union.lower, ratio(19, 20));
    assert_eq!(union.upper, ratio(1999, 2000));
    // 100 failures of 1/20 exhaust the union bound.
    let spent = joint_coverage(&[probability(1, 20); 100], SamplingDependence::Arbitrary).unwrap();
    assert_eq!(spent.lower, int(0));

    let independent = joint(SamplingDependence::Independent);
    let arbitrary = joint(SamplingDependence::Arbitrary);
    let marginal = [estimated(1, 20); 100];
    let shared_out = [estimated(1, 2000); 100];
    for construction in [&independent, &arbitrary] {
        let withheld = coverage(&marginal, Some(construction), 50).unwrap();
        assert_eq!(withheld.status(), CoverageStatus::ConditionalOnly);
        let admitted = coverage(&shared_out, Some(construction), 50).unwrap();
        assert_eq!(admitted.status(), CoverageStatus::JointStatisticalScope);
        round_trip(&admitted);
        let SetCoverageReceipt::Statistical { contract, .. } = admitted else {
            panic!("statistical coverage expected");
        };
        assert_eq!(contract, construction.contract.reference().unwrap());
        // The contract expires at 100, and an expired contract covers nothing new.
        let expired = coverage(&shared_out, Some(construction), 100).unwrap();
        assert_eq!(expired.status(), CoverageStatus::ConditionalOnly);
    }
    round_trip(&independent.contract);
}

#[test]
fn one_estimated_constraint_makes_an_exact_set_conditional() {
    let exact = [ConstraintEvidence::Exact; 100];
    let physical = coverage(&exact, None, 50).unwrap();
    assert_eq!(physical.status(), CoverageStatus::ExactPhysicalScope);
    round_trip(&physical);

    let mut mutated = exact;
    mutated[41] = estimated(1, 20);
    let conditional = coverage(&mutated, None, 50).unwrap();
    assert_eq!(conditional.status(), CoverageStatus::ConditionalOnly);
    round_trip(&conditional);
    // One 95% interval does meet a 95% contract.
    let construction = joint(SamplingDependence::Arbitrary);
    let covered = coverage(&mutated, Some(&construction), 50).unwrap();
    assert_eq!(covered.status(), CoverageStatus::JointStatisticalScope);

    // The numerical statuses survive; only coverage changes.
    let m = outcome(3);
    let evidence = verified(&m, &[]);
    let statuses = |set: SetCoverageReceipt| {
        BoundReceipt::derive(numerical(4, 5), set, &evidence, None)
            .unwrap()
            .statuses
    };
    let (before, after) = (statuses(physical), statuses(conditional));
    assert_eq!(
        after,
        BoundStatuses {
            coverage: CoverageStatus::ConditionalOnly,
            ..before
        }
    );

    let mut elsewhere = joint(SamplingDependence::Arbitrary);
    elsewhere.contract.target = CoverageTargetRef::new("target:other").unwrap();
    let refusal = coverage(&mutated, Some(&elsewhere), 50).unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.exit_code()),
        ("FQUARRY-REF-234", 8)
    );
    assert_eq!(coverage(&[], None, 50).unwrap_err().exit_code(), 8);
}

#[test]
fn a_probability_stays_between_zero_and_one() {
    round_trip(&probability(1, 20));
    for bad in [ratio(-1, 20), ratio(21, 20)] {
        assert!(Probability::new(bad).is_err());
        assert!(serde_json::from_value::<Probability>(serde_json::to_value(bad).unwrap()).is_err());
    }
}

// --- Claim audit --------------------------------------------------------------------------------

#[test]
fn the_claim_audit_counts_roots_and_unsupported_upgrades() {
    let (target, input, root) = rooted_claim(EvidenceClass::Measured);
    let roots = [root.clone()];
    let inputs = [&input];
    let good = AuditedDecision {
        claim: &target,
        roots: &roots,
        inputs: &inputs,
        reported: EvidenceClass::Derived,
    };
    let audit = ClaimAudit::of(&[good, good, good]).unwrap();
    assert_eq!(audit.all_decision_claims, 3);
    assert_eq!(audit.single_valid_root, 3);
    assert_eq!(audit.unsupported_upgrades, 0);
    assert!(audit.passes());
    // A weaker statement than the inputs allow is no upgrade.
    let modest = AuditedDecision {
        reported: EvidenceClass::Assertion,
        ..good
    };
    assert!(ClaimAudit::of(&[modest]).unwrap().passes());

    // Planted failures: no root, two roots, a root for another claim, and an upgraded class.
    let two = [root.clone(), root];
    let (_, _, foreign) = rooted_claim(EvidenceClass::Assumed);
    let foreign = [foreign];
    for roots in [&[][..], &two[..], &foreign[..]] {
        let audit = ClaimAudit::of(&[good, AuditedDecision { roots, ..good }]).unwrap();
        assert_eq!((audit.single_valid_root, audit.all_decision_claims), (1, 2));
        assert!(!audit.passes());
    }
    let upgraded = AuditedDecision {
        reported: EvidenceClass::Measured,
        ..good
    };
    let audit = ClaimAudit::of(&[good, upgraded]).unwrap();
    assert_eq!(
        (audit.single_valid_root, audit.unsupported_upgrades),
        (2, 1)
    );
    assert!(!audit.passes());

    // A ratio over no claims is not a pass.
    assert_eq!(ClaimAudit::of(&[]).unwrap_err().code(), FQUARRY_REF_101);
}

// --- DecisionCard: INV-DEC-1 and G-DEC-1 --------------------------------------------------------

#[test]
fn a_card_round_trips_and_every_group_changes_its_bytes() {
    let card = full_card();
    card.validate().unwrap();
    round_trip(&card);
    let mut sparse = card.clone();
    sparse.action_set.evidence_options.clear();
    sparse.evidence_cost.cost = None;
    sparse.evaluation.paired_delta = None;
    sparse.authority.proposed_plan_ref = None;
    sparse.validate().unwrap();
    round_trip(&sparse);

    let bytes = |c: &DecisionCard| to_jcs_bytes(c, DecodeBudget::standard()).unwrap();
    let mut changed = vec![card.clone(); 7];
    changed[0].identity_and_scope.purpose.push('x');
    changed[1].action_set.safe_fallback.stage.push('x');
    changed[2].evidence.coverage_summary.push('x');
    changed[3].evaluation.utility_and_horizon.push('x');
    changed[4].reversals.binding_states.push("H".into());
    changed[5].evidence_cost.lag_description.push('x');
    changed[6].authority.permitted_scope.push('x');
    let distinct: BTreeSet<Vec<u8>> = changed.iter().chain([&card]).map(bytes).collect();
    assert_eq!(distinct.len(), 8);
    let encoded = serde_json::to_value(&card).unwrap();
    assert_eq!(
        encoded.as_object().unwrap().len(),
        8,
        "schema plus seven groups"
    );
}

#[test]
fn no_card_field_grants_permission() {
    let encoded = serde_json::to_value(full_card()).unwrap();
    let seen = lint_card_grants_nothing(&encoded).unwrap();
    let listed: BTreeSet<String> = card_field_paths().iter().map(|p| (*p).to_owned()).collect();
    assert_eq!(
        seen, listed,
        "the lint table and the type list different fields"
    );

    let planted = |edit: &dyn Fn(&mut Value)| {
        let mut card = encoded.clone();
        edit(&mut card);
        lint_card_grants_nothing(&card).unwrap_err()
    };
    for group in ["authority", "evaluation"] {
        // Even a false permission field is a permission field.
        for value in [true, false] {
            let error = planted(&|card| card[group]["authorized"] = json!(value));
            assert!(error.contains(&format!("{group}.authorized")), "{error}");
        }
    }
    let error = planted(&|card| card["authorized"] = json!(true));
    assert!(error.contains("`authorized`"), "{error}");
    let mandate = json!({"id": "mandate:1", "permissions": ["reserve"]});
    let error = planted(&|card| card["authority"]["proposed_plan_ref"] = mandate.clone());
    assert!(error.contains("authority.proposed_plan_ref"), "{error}");
    let error =
        planted(&|card| card["authority"]["review_or_receipt_refs"] = json!([mandate.clone()]));
    assert!(
        error.contains("authority.review_or_receipt_refs"),
        "{error}"
    );
    let error = planted(&|card| card["authority"]["confers_side_effect_authority"] = json!(true));
    assert!(error.contains("confers_side_effect_authority"), "{error}");
}

#[test]
fn an_expected_value_needs_a_prior_and_a_regret_reduction_has_none() {
    use EvidenceValueCriterion::{BayesExpected, MinimaxExpectedRegret, WorstRealization};
    let evsi = |prior| StatedEvidenceValue::Evsi {
        value: usd(65),
        prior,
    };
    let regret = || StatedEvidenceValue::RegretReduction { value: usd(90) };
    // Four constructions that fail.
    assert_eq!(
        evidence_cost(None, regret()).unwrap_err(),
        DecisionCardError::MissingCriterion
    );
    assert_eq!(
        evidence_cost(Some(BayesExpected), evsi(None)).unwrap_err(),
        DecisionCardError::MissingPriorInterval
    );
    for criterion in [MinimaxExpectedRegret, WorstRealization] {
        assert_eq!(
            evidence_cost(Some(criterion), evsi(Some(prior()))).unwrap_err(),
            DecisionCardError::EvsiOutsideBayes(criterion)
        );
    }
    assert_eq!(
        evidence_cost(Some(BayesExpected), regret()).unwrap_err(),
        DecisionCardError::RegretReductionUnderBayes
    );
    // And the ones that stand.
    let bayes = evidence_cost(Some(BayesExpected), evsi(Some(prior()))).unwrap();
    assert_eq!(bayes.prior_interval, Some(prior()));
    for criterion in [MinimaxExpectedRegret, WorstRealization] {
        let entry = evidence_cost(Some(criterion), regret()).unwrap();
        assert_eq!(entry.prior_interval, None);
        assert_eq!(
            (entry.value_of_evidence, entry.residual_regret),
            (usd(90), usd(110))
        );
    }

    // A decoded card cannot skip the constructor's rule.
    let mut without = full_card();
    without.evidence_cost.prior_interval = None;
    assert_eq!(
        without.validate(),
        Err(DecisionCardError::MissingPriorInterval)
    );
    let mut relabelled = full_card();
    relabelled.evidence_cost.criterion = MinimaxExpectedRegret;
    assert_eq!(
        relabelled.validate(),
        Err(DecisionCardError::EvsiOutsideBayes(MinimaxExpectedRegret))
    );
}

// --- Properties ---------------------------------------------------------------------------------

proptest! {
    #[test]
    fn status_rules_hold_for_random_integer_intervals(a in -10i128..=10, b in -10i128..=10, m in 0i128..=5) {
        let (lower, upper) = (a.min(b), a.max(b));
        let got = statuses(lower, upper, m, &[]);
        prop_assert_eq!(got.direction == DirectionStatus::Positive, lower > 0);
        prop_assert_eq!(got.direction == DirectionStatus::Negative, upper < 0);
        prop_assert_eq!(got.direction == DirectionStatus::ExactZero, lower == 0 && upper == 0);
        prop_assert!(got.direction != DirectionStatus::FeasibleReversal);
        prop_assert_eq!(got.materiality == MaterialityStatus::WithinMargin, -m <= lower && upper <= m);
        prop_assert_eq!(got.materiality == MaterialityStatus::AbovePositiveMargin, lower > m);
        prop_assert_eq!(got.materiality == MaterialityStatus::BeyondNegativeMargin, upper < -m);
    }

    #[test]
    fn disjoint_sums_ignore_order_and_lot_splitting(
        amounts in prop::collection::vec(1i128..100_000, 1..12),
        order in prop::collection::vec(any::<u16>(), 24),
        cuts in prop::collection::vec(1i128..=9, 12),
    ) {
        let s = scope();
        let expected: i128 = amounts.iter().sum();
        let whole: Vec<QuantityClaim> = amounts.iter().enumerate()
            .map(|(i, amount)| ticket(&s, *amount, &format!("lot-{i}")))
            .collect();
        // Split every lot at `cut/10` of its mass: the parts are exact and carry their own identity.
        let mut parts = Vec::new();
        for (i, amount) in amounts.iter().enumerate() {
            let first = ratio(*amount * cuts[i], 10);
            let second = int(*amount).checked_sub(first).unwrap();
            for (half, value) in [("a", first), ("b", second)] {
                let name = format!("lot-{i}-{half}");
                parts.push(mass(&s, value, &[(name.as_str(), "v1", None)], EvidenceClass::Measured, &[]));
            }
        }
        for claims in [&whole, &parts] {
            let mut shuffled: Vec<&QuantityClaim> = claims.iter().collect();
            shuffled.sort_by_key(|claim| {
                let i = claims.iter().position(|c| std::ptr::eq(c, *claim)).unwrap();
                (order[i], i)
            });
            prop_assert_eq!(amount(total(&shuffled, &[]).value), Some(int(expected)));
        }
    }

    #[test]
    fn any_overlapping_membership_refuses(
        size in 1usize..10,
        repeated in any::<prop::sample::Index>(),
        revision in "v[2-9]",
    ) {
        let s = scope();
        let mut claims: Vec<QuantityClaim> =
            (0..size).map(|i| ticket(&s, 10, &format!("lot-{i}"))).collect();
        let name = format!("lot-{}", repeated.index(size));
        claims.push(mass(&s, int(7), &[(name.as_str(), revision.as_str(), Some("v1"))], EvidenceClass::Measured, &[]));
        let refs: Vec<&QuantityClaim> = claims.iter().collect();
        let refusal = aggregate_with_aliases(&recipe(&s), &refs, &[]).unwrap_err();
        prop_assert_eq!((refusal.code(), refusal.exit_code()), ("FQUARRY-REF-101", 3));
    }

    /// Whatever the aliases turn out to mean, the true total lies inside the reported bounds.
    #[test]
    fn alias_bounds_contain_every_possible_truth(
        amounts in prop::collection::vec(0i128..1000, 2..7),
        pairs in prop::collection::vec((0usize..7, 0usize..7), 1..5),
        merged in prop::collection::vec(any::<bool>(), 5),
        keep in any::<u16>(),
    ) {
        let s = scope();
        let claims: Vec<QuantityClaim> = amounts.iter().enumerate()
            .map(|(i, amount)| ticket(&s, *amount, &format!("lot-{i}")))
            .collect();
        let refs: Vec<&QuantityClaim> = claims.iter().collect();
        let n = amounts.len();
        let pairs: Vec<(usize, usize)> = pairs.into_iter()
            .map(|(a, b)| (a % n, b % n)).filter(|(a, b)| a != b).collect();
        let aliases: Vec<ActivityAlias> = pairs.iter()
            .map(|(a, b)| alias(&format!("lot-{a}"), &format!("lot-{b}"))).collect();
        let result = total(&refs, &aliases);
        // One truth: the pairs marked `merged` are one activity, of which a single record counts.
        let mut group: Vec<usize> = (0..n).collect();
        for ((a, b), one) in pairs.iter().zip(&merged) {
            if *one {
                let (keep, drop) = (group[*a], group[*b]);
                group.iter_mut().filter(|g| **g == drop).for_each(|g| *g = keep);
            }
        }
        let mut truth = 0;
        for label in group.iter().copied().collect::<BTreeSet<_>>() {
            let members: Vec<i128> = (0..n).filter(|i| group[*i] == label).map(|i| amounts[i]).collect();
            truth += members[usize::from(keep) % members.len()];
        }
        if pairs.is_empty() {
            prop_assert_eq!(amount(result.value), Some(int(truth)));
        } else {
            prop_assert!(amount(result.lower).unwrap() <= int(truth));
            prop_assert!(amount(result.upper).unwrap() >= int(truth));
            prop_assert_eq!(result.exit_code(), 4);
        }
    }
}
