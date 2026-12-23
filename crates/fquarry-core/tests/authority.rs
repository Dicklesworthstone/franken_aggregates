//! Synthetic authority known answers. Authenticated records and current epochs
//! are stipulated inputs; these controls do not establish signature custody.

use fquarry_core::contract::authority::*;
use fquarry_core::ids::{
    EntityId, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId, SupportId, WorldRef,
};
use fquarry_core::time::{AggClock, HalfOpenInterval};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use proptest::prelude::*;

fn hash(byte: char) -> WireDigest {
    WireDigest::parse_hex(&byte.to_string().repeat(64)).unwrap()
}
fn interval(start: i128, end: i128) -> HalfOpenInterval {
    HalfOpenInterval::new(PosixNanos(start), PosixNanos(end)).unwrap()
}
fn scope(asset: &str) -> AuthorityScope {
    AuthorityScope::new(
        EntityId::new(asset).unwrap(),
        SupportId::new("gate-hour-1").unwrap(),
    )
    .unwrap()
}
fn amounts(stock: u128, slots: u128, headroom: u128) -> LimitAmounts {
    [
        ("dry-st", stock),
        ("slot-minutes", slots),
        ("headroom-m3", headroom),
    ]
    .into_iter()
    .map(|(axis, value)| (LimitId::new(axis).unwrap(), ExactU128(value)))
    .collect()
}
fn terms(validity: HalfOpenInterval, limits: LimitAmounts) -> GrantTerms {
    GrantTerms::new(GrantTermsFields {
        permissions: [
            Permission::Reserve,
            Permission::Fulfil,
            Permission::Release,
            Permission::ReadReceipt,
        ]
        .into(),
        classes: [ActionClass::Dispatch, ActionClass::Plant].into(),
        clocks: vec![AggClock::Event, AggClock::Hour],
        scopes: [scope("quarry-1")].into(),
        purpose: PurposeId::new("aggregate-operations").unwrap(),
        validity,
        limits,
    })
    .unwrap()
}

#[derive(Clone)]
struct Fixture {
    charter: Charter,
    path: Vec<Mandate>,
    intent: ActionIntent,
    current: CurrentAuthority,
    usage: AuthorityUsage,
}

impl Fixture {
    fn new() -> Self {
        let world = WorldRef::Sim(
            SimRunId::new("run-1").unwrap(),
            SimWorldId::new("world-1").unwrap(),
        );
        let company = EntityId::new("company-1").unwrap();
        let charter = Charter::new(CharterFields {
            id: CharterId::new("charter-1").unwrap(),
            root_mandate: MandateId::new("ceo-grant").unwrap(),
            accountable: PrincipalId::new("board").unwrap(),
            company: company.clone(),
            world: world.clone(),
            epoch: ExactU128(5),
            baseline: AuthorityRef::new("baseline-1").unwrap(),
            objective: AuthorityRef::new("objective-1").unwrap(),
            escalation: AuthorityRef::new("owner-1").unwrap(),
            terms: terms(interval(0, 100), amounts(100, 80, 12)),
        })
        .unwrap();
        let rows = [
            (
                "ceo-grant",
                None,
                "board",
                "ceo",
                "work-ceo",
                interval(1, 90),
                amounts(100, 80, 12),
            ),
            (
                "region-grant",
                Some("ceo-grant"),
                "ceo",
                "region",
                "work-region",
                interval(5, 80),
                amounts(90, 75, 11),
            ),
            (
                "dispatch-grant",
                Some("region-grant"),
                "region",
                "dispatch",
                "work-dispatch",
                interval(10, 70),
                amounts(70, 60, 10),
            ),
        ];
        let path: Vec<_> = rows
            .into_iter()
            .map(|(id, parent, issuer, holder, workload, validity, limits)| {
                Mandate::new(MandateFields {
                    id: MandateId::new(id).unwrap(),
                    charter: charter.fields().id.clone(),
                    parent: parent.map(|id| MandateId::new(id).unwrap()),
                    issuer: PrincipalId::new(issuer).unwrap(),
                    holder: PrincipalId::new(holder).unwrap(),
                    workload: WorkloadId::new(workload).unwrap(),
                    world: world.clone(),
                    revocation_epoch: ExactU128(2),
                    terms: terms(validity, limits),
                })
                .unwrap()
            })
            .collect();
        let basis = BasisRef {
            evidence_cut: EvidenceCutId::new("cut-1").unwrap(),
            read_versions: [(ReadSetKey::new("stock:quarry-1").unwrap(), hash('1'))].into(),
            rule_epoch: ExactU128(4),
            hold_epoch: ExactU128(3),
            plan: Some(AuthorityRef::new("plan-1").unwrap()),
            receipt: Some(hash('2')),
        };
        let intent = ActionIntent::new(ActionIntentFields {
            occurrence: OccurrenceId::new("occurrence-1").unwrap(),
            actor: PrincipalId::new("dispatch").unwrap(),
            workload: WorkloadId::new("work-dispatch").unwrap(),
            mandate: path[2].fields().id.clone(),
            company: company.clone(),
            world: world.clone(),
            scope: scope("quarry-1"),
            purpose: PurposeId::new("aggregate-operations").unwrap(),
            class: ActionClass::Dispatch,
            permission: Permission::Reserve,
            clock: AggClock::Event,
            at: PosixNanos(15),
            basis: basis.clone(),
            payload: hash('3'),
            debits: amounts(60, 45, 8),
        })
        .unwrap();
        let current = CurrentAuthority {
            authenticated_actor: intent.fields().actor.clone(),
            authenticated_workload: intent.fields().workload.clone(),
            at: PosixNanos(15),
            company,
            world,
            scope: scope("quarry-1"),
            charter_epoch: ExactU128(5),
            charter_revoked: false,
            mandates: path
                .iter()
                .map(|m| {
                    (
                        m.fields().id.clone(),
                        MandateStatus {
                            epoch: ExactU128(2),
                            revoked: false,
                        },
                    )
                })
                .collect(),
            basis,
            hold: HoldState::Clear,
            reserved_approval: None,
        };
        let usage = std::iter::once(UsageAccount::Charter(charter.fields().id.clone()))
            .chain(
                path.iter()
                    .map(|m| UsageAccount::Mandate(m.fields().id.clone())),
            )
            .map(|account| (account, amounts(0, 0, 0)))
            .collect();
        Self {
            charter,
            path,
            intent,
            current,
            usage,
        }
    }

    fn admit(&self) -> Result<AuthorityAdmission, AuthorityError> {
        authorize(
            &self.charter,
            &self.path,
            &self.intent,
            &self.current,
            &self.usage,
        )
    }

    fn query(&self) -> ReceiptQuery {
        let f = self.intent.fields();
        ReceiptQuery {
            actor: f.actor.clone(),
            workload: f.workload.clone(),
            mandate: f.mandate.clone(),
            company: f.company.clone(),
            world: f.world.clone(),
            scope: f.scope.clone(),
            purpose: f.purpose.clone(),
            class: f.class,
            clock: f.clock,
            occurrence: f.occurrence.clone(),
            payload: f.payload.clone(),
        }
    }

    fn edit_intent(&mut self, edit: impl FnOnce(&mut ActionIntentFields)) {
        let mut fields = self.intent.fields().clone();
        edit(&mut fields);
        self.intent = ActionIntent::new(fields).unwrap();
    }

    fn edit_grant(&mut self, depth: usize, edit: impl FnOnce(&mut MandateFields)) {
        let mut fields = self.path[depth].fields().clone();
        edit(&mut fields);
        self.path[depth] = Mandate::new(fields).unwrap();
    }
}

#[test]
fn narrowed_path_admits_exact_joint_exposure_without_mutating_inputs() {
    let fixture = Fixture::new();
    let before = fixture.clone();
    let result = fixture.admit().unwrap();
    assert_eq!(result.accounts().len(), 4);
    assert_eq!(result.intent(), &fixture.intent);
    assert_eq!(result.binding(), &fixture.intent.binding_digest().unwrap());
    // By hand: each account starts at zero and acquires 60 st, 45 min, 8 m³.
    for exposure in result.exposure_after().values() {
        assert_eq!(exposure, &amounts(60, 45, 8));
    }
    assert_eq!(fixture.usage, before.usage);
    assert_eq!(fixture.current, before.current);
}

#[test]
fn each_ancestor_and_charter_ceiling_includes_usage_from_other_desks() {
    for account in Fixture::new().usage.keys() {
        let mut f = Fixture::new();
        f.usage.insert(account.clone(), amounts(50, 0, 0));
        assert_eq!(
            f.admit().unwrap_err(),
            AuthorityError::SharedResourceUnavailable
        );
    }
}

#[test]
fn all_axes_are_joint_and_exact_boundary_is_admitted() {
    let mut f = Fixture::new();
    f.edit_intent(|intent| intent.debits = amounts(70, 60, 10));
    assert!(f.admit().is_ok());
    for debit in [
        amounts(71, 60, 10),
        amounts(70, 61, 10),
        amounts(70, 60, 11),
    ] {
        f.edit_intent(|intent| intent.debits = debit);
        assert_eq!(
            f.admit().unwrap_err(),
            AuthorityError::SharedResourceUnavailable
        );
    }
}

#[test]
fn overflow_and_missing_or_extra_exposure_axes_never_become_free_budget() {
    let base = Fixture::new();
    for account in base.usage.keys() {
        let mut missing = base.clone();
        missing.usage.remove(account);
        assert_eq!(missing.admit().unwrap_err().code(), "FQUARRY-REF-303");
        let mut missing_axis = base.clone();
        missing_axis
            .usage
            .get_mut(account)
            .unwrap()
            .remove(&LimitId::new("dry-st").unwrap());
        assert_eq!(missing_axis.admit().unwrap_err().code(), "FQUARRY-REF-303");
        let mut overflow = base.clone();
        overflow
            .usage
            .insert(account.clone(), amounts(u128::MAX, 0, 0));
        assert_eq!(
            overflow.admit().unwrap_err(),
            AuthorityError::SharedResourceUnavailable
        );
    }
    let mut missing_debit = base.clone();
    missing_debit.edit_intent(|intent| {
        intent.debits.remove(&LimitId::new("slot-minutes").unwrap());
    });
    assert_eq!(missing_debit.admit().unwrap_err().code(), "FQUARRY-REF-303");
    let mut extra_debit = base;
    extra_debit.edit_intent(|intent| {
        intent
            .debits
            .insert(LimitId::new("unregistered").unwrap(), ExactU128(0));
    });
    assert_eq!(extra_debit.admit().unwrap_err().code(), "FQUARRY-REF-303");
}

#[test]
fn every_depth_must_narrow_every_authority_axis() {
    for depth in 0..3 {
        for axis in 0..8 {
            let mut f = Fixture::new();
            f.edit_grant(depth, |grant| {
                let mut t = grant.terms.fields().clone();
                match axis {
                    0 => {
                        t.permissions.insert(Permission::Correct);
                    }
                    1 => {
                        t.classes.insert(ActionClass::Commercial);
                    }
                    2 => t.clocks.push(AggClock::Year),
                    3 => {
                        t.scopes.insert(scope("quarry-2"));
                    }
                    4 => t.purpose = PurposeId::new("other-purpose").unwrap(),
                    5 => t.validity = interval(-1, 100),
                    6 => t.limits = amounts(101, 80, 12),
                    7 => {
                        t.limits.remove(&LimitId::new("headroom-m3").unwrap());
                    }
                    _ => unreachable!(),
                }
                grant.terms = GrantTerms::new(t).unwrap();
            });
            let error = f.admit().unwrap_err();
            assert_eq!(
                error.code(),
                "FQUARRY-REF-303",
                "depth={depth}, axis={axis}: {error}"
            );
        }
    }
}

#[test]
fn issuer_root_parent_charter_and_leaf_identity_are_all_bound() {
    let base = Fixture::new();
    let mut wrong_root = base.clone();
    wrong_root.edit_grant(0, |grant| {
        grant.id = MandateId::new("another-root").unwrap()
    });
    assert!(wrong_root.admit().is_err());
    let mut parent = base.clone();
    parent.edit_grant(2, |grant| {
        grant.parent = Some(MandateId::new("ceo-grant").unwrap())
    });
    assert!(parent.admit().is_err());
    let mut issuer = base.clone();
    issuer.edit_grant(1, |grant| {
        grant.issuer = PrincipalId::new("unrelated").unwrap()
    });
    assert!(issuer.admit().is_err());
    let mut charter = base.clone();
    charter.edit_grant(1, |grant| {
        grant.charter = CharterId::new("different-charter").unwrap()
    });
    assert!(charter.admit().is_err());
    let mut target = base.clone();
    target.edit_intent(|intent| intent.mandate = MandateId::new("ceo-grant").unwrap());
    assert_eq!(
        target.admit().unwrap_err(),
        AuthorityError::ScopeUnavailable
    );
    let mut duplicate = base.clone();
    duplicate.path.insert(1, duplicate.path[0].clone());
    assert!(duplicate.admit().is_err());
    let mut omitted_root = base;
    omitted_root.path.remove(0);
    assert!(omitted_root.admit().is_err());
}

#[test]
fn empty_and_excessively_long_paths_are_refused() {
    let mut f = Fixture::new();
    f.path.clear();
    assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-303");
    f.path = vec![Fixture::new().path[0].clone(); 33];
    assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-303");
}

#[test]
fn current_revocations_and_epochs_are_checked_at_every_depth() {
    let base = Fixture::new();
    for grant in &base.path {
        for mutation in 0..3 {
            let mut f = base.clone();
            let id = &grant.fields().id;
            match mutation {
                0 => {
                    f.current.mandates.remove(id);
                }
                1 => f.current.mandates.get_mut(id).unwrap().revoked = true,
                2 => f.current.mandates.get_mut(id).unwrap().epoch = ExactU128(3),
                _ => unreachable!(),
            }
            assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-303");
        }
    }
    let mut charter = base.clone();
    charter.current.charter_revoked = true;
    assert_eq!(charter.admit().unwrap_err().code(), "FQUARRY-REF-303");
    charter.current.charter_revoked = false;
    charter.current.charter_epoch = ExactU128(6);
    assert_eq!(charter.admit().unwrap_err().code(), "FQUARRY-REF-303");
}

#[test]
fn authenticated_identity_scope_world_and_effective_time_cannot_be_substituted() {
    let mut f = Fixture::new();
    f.current.authenticated_actor = PrincipalId::new("impostor").unwrap();
    assert_eq!(f.admit().unwrap_err(), AuthorityError::ScopeUnavailable);
    let mut f = Fixture::new();
    f.current.authenticated_workload = WorkloadId::new("other-workload").unwrap();
    assert_eq!(f.admit().unwrap_err(), AuthorityError::ScopeUnavailable);
    let mut f = Fixture::new();
    f.current.company = EntityId::new("other-company").unwrap();
    assert_eq!(f.admit().unwrap_err(), AuthorityError::ScopeUnavailable);
    let mut f = Fixture::new();
    f.current.scope = scope("quarry-2");
    assert_eq!(f.admit().unwrap_err(), AuthorityError::ScopeUnavailable);
    let mut f = Fixture::new();
    f.current.world = WorldRef::Sim(
        SimRunId::new("other-run").unwrap(),
        SimWorldId::new("world-1").unwrap(),
    );
    assert_eq!(f.admit().unwrap_err(), AuthorityError::WorldEffectDenied);
    let mut f = Fixture::new();
    f.current.at = PosixNanos(16);
    assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-302");
    for instant in [9, 70] {
        let mut f = Fixture::new();
        f.current.at = PosixNanos(instant);
        f.edit_intent(|intent| intent.at = PosixNanos(instant));
        assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-303");
    }
    let mut boundary = Fixture::new();
    boundary.current.at = PosixNanos(10);
    boundary.edit_intent(|intent| intent.at = PosixNanos(10));
    assert!(boundary.admit().is_ok());
}

#[test]
fn changed_scoped_basis_refuses_but_unrelated_reads_do_not_stale_it() {
    for axis in 0..7 {
        let mut f = Fixture::new();
        match axis {
            0 => f.current.basis.evidence_cut = EvidenceCutId::new("cut-2").unwrap(),
            1 => f.current.basis.rule_epoch = ExactU128(5),
            2 => f.current.basis.hold_epoch = ExactU128(4),
            3 => f.current.basis.plan = None,
            4 => f.current.basis.receipt = None,
            5 => {
                f.current
                    .basis
                    .read_versions
                    .insert(ReadSetKey::new("stock:quarry-1").unwrap(), hash('4'));
            }
            6 => {
                f.current
                    .basis
                    .read_versions
                    .remove(&ReadSetKey::new("stock:quarry-1").unwrap());
                f.current
                    .basis
                    .read_versions
                    .insert(ReadSetKey::new("other-stock").unwrap(), hash('1'));
            }
            _ => unreachable!(),
        }
        assert_eq!(
            f.admit().unwrap_err().code(),
            "FQUARRY-REF-302",
            "basis axis {axis}"
        );
    }
    let mut f = Fixture::new();
    f.current
        .basis
        .read_versions
        .insert(ReadSetKey::new("unrelated-account").unwrap(), hash('9'));
    assert!(f.admit().is_ok());
    for hold in [HoldState::Held, HoldState::Unknown] {
        f.current.hold = hold;
        assert_eq!(
            f.admit().unwrap_err(),
            AuthorityError::ObligationEvidenceRequired
        );
    }
}

#[test]
fn aliases_keep_the_binding_but_changed_semantic_intent_changes_it() {
    let f = Fixture::new();
    let expected = f.intent.binding_digest().unwrap();
    let mut alias = f.clone();
    alias.edit_intent(|intent| intent.occurrence = OccurrenceId::new("new-transport-id").unwrap());
    assert_eq!(alias.intent.binding_digest().unwrap(), expected);
    for axis in 0..4 {
        let mut changed = f.clone();
        changed.edit_intent(|intent| match axis {
            0 => intent.payload = hash('4'),
            1 => intent.debits = amounts(61, 45, 8),
            2 => intent.permission = Permission::Fulfil,
            3 => intent.basis.hold_epoch = ExactU128(9),
            _ => unreachable!(),
        });
        assert_ne!(changed.intent.binding_digest().unwrap(), expected);
    }
}

#[test]
fn receipt_queries_preserve_recovery_after_hold_basis_and_exposure_changes() {
    let mut f = Fixture::new();
    f.current.hold = HoldState::Held;
    f.current.basis.read_versions.clear();
    f.current.basis.rule_epoch = ExactU128(99);
    f.usage.clear();
    let query = f.query();
    let receipt = authorize_receipt(&f.charter, &f.path, &query, &f.current).unwrap();
    assert_eq!(receipt.query(), &query);
    assert_eq!(receipt.accounts().len(), 4);
    f.current
        .mandates
        .get_mut(&f.path[0].fields().id)
        .unwrap()
        .revoked = true;
    assert_eq!(
        authorize_receipt(&f.charter, &f.path, &query, &f.current)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-303"
    );
}

#[test]
fn receipt_permission_and_current_holder_are_required_even_for_exact_retries() {
    let mut f = Fixture::new();
    f.edit_grant(2, |grant| {
        let mut terms = grant.terms.fields().clone();
        terms.permissions.remove(&Permission::ReadReceipt);
        grant.terms = GrantTerms::new(terms).unwrap();
    });
    assert!(f.admit().is_ok());
    assert_eq!(
        authorize_receipt(&f.charter, &f.path, &f.query(), &f.current).unwrap_err(),
        AuthorityError::ScopeUnavailable
    );
    let mut f = Fixture::new();
    f.current.authenticated_actor = PrincipalId::new("other-reader").unwrap();
    assert_eq!(
        authorize_receipt(&f.charter, &f.path, &f.query(), &f.current).unwrap_err(),
        AuthorityError::ScopeUnavailable
    );
}

#[test]
fn reserved_class_requires_a_distinct_resolved_signatory_bound_to_exact_intent() {
    let mut f = Fixture::new();
    let mut charter = f.charter.fields().clone();
    let mut t = charter.terms.fields().clone();
    t.classes.insert(ActionClass::Development);
    t.clocks.push(AggClock::Year);
    charter.terms = GrantTerms::new(t).unwrap();
    f.charter = Charter::new(charter).unwrap();
    for depth in 0..3 {
        f.edit_grant(depth, |grant| {
            let mut t = grant.terms.fields().clone();
            t.classes.insert(ActionClass::Development);
            t.clocks.push(AggClock::Year);
            grant.terms = GrantTerms::new(t).unwrap();
        });
    }
    f.edit_intent(|intent| {
        intent.class = ActionClass::Development;
        intent.clock = AggClock::Year;
    });
    assert_eq!(f.admit().unwrap_err().code(), "FQUARRY-REF-303");
    f.current.reserved_approval = Some(ResolvedApproval {
        approver: PrincipalId::new("independent-signatory").unwrap(),
        intent: f.intent.binding_digest().unwrap(),
        class: ActionClass::Development,
        validity: interval(10, 20),
    });
    assert!(f.admit().is_ok());
    for mutation in 0..4 {
        let mut changed = f.clone();
        let approval = changed.current.reserved_approval.as_mut().unwrap();
        match mutation {
            0 => approval.approver = changed.intent.fields().actor.clone(),
            1 => approval.intent = hash('7'),
            2 => approval.class = ActionClass::Franchise,
            3 => approval.validity = interval(1, 15),
            _ => unreachable!(),
        }
        assert_eq!(changed.admit().unwrap_err().code(), "FQUARRY-REF-303");
    }
}

#[test]
fn class_clock_pairs_remain_fixed_even_when_grants_contain_both_unions() {
    let classes = [
        ActionClass::Dispatch,
        ActionClass::Plant,
        ActionClass::Commercial,
        ActionClass::Development,
        ActionClass::Franchise,
    ];
    let clocks = [
        AggClock::Event,
        AggClock::Hour,
        AggClock::Day,
        AggClock::Week,
        AggClock::Quarter,
        AggClock::Year,
    ];
    // Plan §33.4, in the arrays' order: 2, 2, 3, 2, 2 admitted pairs.
    let expected = [
        [true, true, false, false, false, false],
        [false, true, false, true, false, false],
        [false, false, true, false, true, true],
        [false, false, false, false, true, true],
        [true, false, false, false, false, true],
    ];
    let mut base = Fixture::new();
    let mut charter = base.charter.fields().clone();
    let mut t = charter.terms.fields().clone();
    t.classes = classes.into();
    t.clocks = clocks.to_vec();
    charter.terms = GrantTerms::new(t).unwrap();
    base.charter = Charter::new(charter).unwrap();
    for depth in 0..3 {
        base.edit_grant(depth, |grant| {
            let mut t = grant.terms.fields().clone();
            t.classes = classes.into();
            t.clocks = clocks.to_vec();
            grant.terms = GrantTerms::new(t).unwrap();
        });
    }
    for (class_index, class) in classes.into_iter().enumerate() {
        for (clock_index, clock) in clocks.into_iter().enumerate() {
            let mut f = base.clone();
            f.edit_intent(|intent| {
                intent.class = class;
                intent.clock = clock;
            });
            f.current.reserved_approval = Some(ResolvedApproval {
                approver: PrincipalId::new("signatory").unwrap(),
                intent: f.intent.binding_digest().unwrap(),
                class,
                validity: interval(10, 20),
            });
            assert_eq!(
                f.admit().is_ok(),
                expected[class_index][clock_index],
                "{class:?}/{clock:?}"
            );
            assert_eq!(
                validate_recorded(&f.charter, &f.path, &f.intent, &f.usage).is_ok(),
                expected[class_index][clock_index]
            );
        }
    }
}

#[test]
fn historical_validation_checks_recorded_structure_without_fabricating_current_authority() {
    let mut f = Fixture::new();
    let expected = f.admit().unwrap().exposure_after().clone();
    f.current.charter_revoked = true;
    f.current.mandates.clear();
    f.current.hold = HoldState::Unknown;
    f.current.at = PosixNanos(150);
    assert!(f.admit().is_err());
    assert_eq!(
        validate_recorded(&f.charter, &f.path, &f.intent, &f.usage).unwrap(),
        expected
    );
    f.edit_intent(|intent| intent.at = PosixNanos(70));
    assert_eq!(
        validate_recorded(&f.charter, &f.path, &f.intent, &f.usage)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-303"
    );
    let mut f = Fixture::new();
    f.usage.insert(
        UsageAccount::Charter(f.charter.fields().id.clone()),
        amounts(50, 0, 0),
    );
    assert_eq!(
        validate_recorded(&f.charter, &f.path, &f.intent, &f.usage).unwrap_err(),
        AuthorityError::SharedResourceUnavailable
    );
    let mut f = Fixture::new();
    f.edit_grant(1, |grant| {
        grant.issuer = PrincipalId::new("wrong-issuer").unwrap()
    });
    assert_eq!(
        validate_recorded(&f.charter, &f.path, &f.intent, &f.usage)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-303"
    );
}

#[test]
fn validated_records_round_trip_and_malformed_wire_records_cannot_bypass_guards() {
    let fixture = Fixture::new();
    let budget = DecodeBudget::standard();
    let bytes = to_jcs_bytes(&fixture.charter, budget).unwrap();
    let charter: Charter = from_strict_json(&bytes, budget).unwrap().0;
    assert_eq!(charter, fixture.charter);
    let bytes = to_jcs_bytes(&fixture.path, budget).unwrap();
    let path: Vec<Mandate> = from_strict_json(&bytes, budget).unwrap().0;
    assert_eq!(path, fixture.path);
    let bytes = to_jcs_bytes(&fixture.intent, budget).unwrap();
    let decoded: ActionIntent = from_strict_json(&bytes, budget).unwrap().0;
    assert_eq!(decoded, fixture.intent);
    let full = fixture.intent.fields().basis.clone();
    let early = BasisRef {
        plan: None,
        receipt: None,
        ..full.clone()
    };
    let (ones, twos) = ("1".repeat(64), "2".repeat(64));
    for (basis, plan, receipt) in [
        (full, r#""plan-1""#.to_owned(), format!(r#""{twos}""#)),
        (early, "null".to_owned(), "null".to_owned()),
    ] {
        let expected = format!(
            r#"{{"evidence_cut":"cut-1","hold_epoch":"3","plan":{plan},"read_versions":{{"stock:quarry-1":"{ones}"}},"receipt":{receipt},"rule_epoch":"4"}}"#
        );
        let bytes = to_jcs_bytes(&basis, budget).unwrap();
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), expected);
        let decoded: BasisRef = from_strict_json(&bytes, budget).unwrap().0;
        assert_eq!(decoded, basis);
    }
    for mutation in 0..5 {
        let mut value = serde_json::to_value(&fixture.intent).unwrap();
        match mutation {
            0 => value["scope"]["asset"] = serde_json::json!("quarry-*"),
            1 => value["basis"]["read_versions"] = serde_json::json!({}),
            2 => value["debits"] = serde_json::json!({}),
            3 => value["unexpected"] = serde_json::json!(true),
            4 => value["world"] = serde_json::json!({"Reality": "public-cut"}),
            _ => unreachable!(),
        }
        assert!(
            serde_json::from_value::<ActionIntent>(value).is_err(),
            "mutation {mutation}"
        );
    }
    let mut grant = serde_json::to_value(&fixture.path[1]).unwrap();
    grant["parent"] = grant["id"].clone();
    assert!(serde_json::from_value::<Mandate>(grant).is_err());
    let mut terms = serde_json::to_value(&fixture.charter.fields().terms).unwrap();
    terms["clocks"] = serde_json::json!(["Event", "Event"]);
    assert!(serde_json::from_value::<GrantTerms>(terms).is_err());
}

#[test]
fn finite_explicit_scope_and_dimension_constructors_refuse_wildcards_and_emptiness() {
    for value in ["", "*", "site?", "site[1]", "with space", "line\nfeed"] {
        assert!(PrincipalId::new(value).is_err());
        assert!(LimitId::new(value).is_err());
    }
    assert!(
        AuthorityScope::new(
            EntityId::new("all-*").unwrap(),
            SupportId::new("support").unwrap()
        )
        .is_err()
    );
    let base = Fixture::new();
    for axis in 0..5 {
        let mut t = base.charter.fields().terms.fields().clone();
        match axis {
            0 => t.permissions.clear(),
            1 => t.classes.clear(),
            2 => t.clocks.clear(),
            3 => t.scopes.clear(),
            4 => t.limits.clear(),
            _ => unreachable!(),
        }
        assert!(GrantTerms::new(t).is_err());
    }
}

proptest! {
    #[test]
    fn every_cumulative_account_respects_its_ceiling(
        used in 0u128..120, debit in 0u128..120, account_index in 0usize..4,
    ) {
        let mut fixture = Fixture::new();
        let account = fixture.usage.keys().nth(account_index).unwrap().clone();
        let cap = match &account {
            UsageAccount::Charter(_) => 100,
            UsageAccount::Mandate(id) => fixture.path.iter().find(|m| &m.fields().id == id).unwrap()
                .fields().terms.fields().limits[&LimitId::new("dry-st").unwrap()].value(),
        };
        fixture.usage.insert(account, amounts(used, 0, 0));
        fixture.edit_intent(|intent| intent.debits = amounts(debit, 0, 0));
        prop_assert_eq!(fixture.admit().is_ok(), used + debit <= cap && debit <= 70);
    }

    #[test]
    fn transported_occurrence_never_changes_semantic_authority_binding(suffix in 0u64..u64::MAX) {
        let mut fixture = Fixture::new();
        let digest = fixture.intent.binding_digest().unwrap();
        fixture.edit_intent(|intent| intent.occurrence = OccurrenceId::new(&format!("retry-{suffix}")).unwrap());
        prop_assert_eq!(fixture.intent.binding_digest().unwrap(), digest);
    }
}
