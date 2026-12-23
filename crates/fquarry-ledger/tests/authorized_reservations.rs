//! Real-filesystem controls for one fenced authority/resource admission.
//! Grants and authenticated current projections are stipulated synthetic inputs;
//! these tests do not establish signature custody or independent gate admission.

use std::collections::BTreeMap;

use fquarry_core::contract::authority::{
    ActionClass, AuthorityRef, AuthorityScope, BasisRef, Charter, CharterFields, CharterId,
    CurrentAuthority, GrantTerms, GrantTermsFields, HoldState, LimitAmounts, LimitId, Mandate,
    MandateFields, MandateId, MandateStatus, Permission, PrincipalId, PurposeId, ReadSetKey,
    UsageAccount, WorkloadId,
};
use fquarry_core::contract::economic::{
    AccountCode, EconomicEvent, EconomicEventLeg, EconomicLegAmount, EconomicLegKind, PolicyRef,
    PostingMode, PostingSide,
};
use fquarry_core::contract::obligation::{
    ApplicabilityState, CoverageState, EnforcementState, InstrumentRevisionRef, InstrumentState,
    ObligationAssessment, ObligationCaseId, ObligationEvidence, ObligationEvidenceFields,
    ObligationKind, ObligationRequirement, ObligationScopeBinding, ResolvedObligations,
};
use fquarry_core::ids::{
    ClaimId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, SimRunId,
    SimWorldId, SupportId, UnitId, WitnessRef,
};
use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
};
use fquarry_core::time::{AggClock, AvailabilityBound, HalfOpenInterval};
use fquarry_ledger::authorized_reservation::{
    AuthoritySnapshot, AuthorizedReservationState, CONFIGURATION_READ, OBLIGATIONS_READ,
    ObligationAuthoritySnapshot, ReservationActor, authorized_reservation_status,
    commit_authorized_reservation, commit_authorized_reservation_with_checkpoint,
    commit_obligation_checked_reservation, commit_obligation_checked_reservation_with_checkpoint,
    commit_obligation_checked_reservation_with_economic_check,
    prepare_authorized_reservation_with_economics, replay_authorized_reservations,
};
use fquarry_ledger::cell::{Cell, CellError, CommittedAppend};
use fquarry_ledger::economic_outbox::{EconomicDraft, MAX_ECONOMIC_DRAFTS};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits, JournalStore};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceAmounts,
    ResourceBalance, ResourceSpec,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use tempfile::tempdir;

fn amounts(stock: u128, slots: u128, headroom: u128) -> ResourceAmounts {
    [("stock", stock), ("slots", slots), ("headroom", headroom)]
        .into_iter()
        .map(|(id, value)| (id.to_owned(), ExactU128(value)))
        .collect()
}

fn limits(amounts: &ResourceAmounts) -> LimitAmounts {
    amounts
        .iter()
        .map(|(id, value)| (LimitId::new(id).unwrap(), *value))
        .collect()
}

fn hash(byte: char) -> WireDigest {
    WireDigest::parse_hex(&byte.to_string().repeat(64)).unwrap()
}

#[derive(Clone)]
struct Fixture {
    config: ReservationConfig,
    snapshot: AuthoritySnapshot,
}

impl Fixture {
    fn new(opening: ResourceAmounts, ceiling: ResourceAmounts) -> Self {
        let context = JournalContext::new(
            "synthetic-company",
            SimRunId::new("synthetic-run").unwrap(),
            SimWorldId::new("synthetic-world").unwrap(),
            EvidenceCutId::new("synthetic-cut").unwrap(),
        )
        .unwrap();
        let scope = ReservationScope {
            asset: EntityId::new("synthetic-quarry").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        };
        let resources = [
            ("stock", "dry-short-ton", "one-dry-short-ton"),
            ("slots", "minute", "one-loading-minute"),
            ("headroom", "cubic-metre", "one-cubic-metre"),
        ]
        .into_iter()
        .map(|(id, unit, quantum)| {
            ResourceSpec::new(id, UnitId::new(unit).unwrap(), quantum, opening[id].value()).unwrap()
        })
        .collect();
        let config = ReservationConfig::new(context, scope.clone(), resources).unwrap();
        let authority_scope = AuthorityScope::new(scope.asset, scope.support).unwrap();
        let terms = GrantTerms::new(GrantTermsFields {
            permissions: [
                Permission::Reserve,
                Permission::Fulfil,
                Permission::Correct,
                Permission::Release,
                Permission::ReadReceipt,
            ]
            .into(),
            classes: [ActionClass::Dispatch].into(),
            clocks: vec![AggClock::Event],
            scopes: [authority_scope.clone()].into(),
            purpose: PurposeId::new("synthetic-operations").unwrap(),
            validity: scope.interval,
            limits: limits(&ceiling),
        })
        .unwrap();
        let charter = Charter::new(CharterFields {
            id: CharterId::new("charter").unwrap(),
            root_mandate: MandateId::new("ceo-grant").unwrap(),
            accountable: PrincipalId::new("board").unwrap(),
            company: EntityId::new(config.context().cell()).unwrap(),
            world: config.context().world().clone(),
            epoch: ExactU128(1),
            baseline: AuthorityRef::new("synthetic-baseline").unwrap(),
            objective: AuthorityRef::new("synthetic-objective").unwrap(),
            escalation: AuthorityRef::new("synthetic-owner").unwrap(),
            terms: terms.clone(),
        })
        .unwrap();
        let path: Vec<_> = [
            ("ceo-grant", None, "board", "ceo", "ceo-work"),
            (
                "desk-a-grant",
                Some("ceo-grant"),
                "ceo",
                "desk-a",
                "desk-a-work",
            ),
        ]
        .into_iter()
        .map(|(id, parent, issuer, holder, workload)| {
            Mandate::new(MandateFields {
                id: MandateId::new(id).unwrap(),
                charter: charter.fields().id.clone(),
                parent: parent.map(|id| MandateId::new(id).unwrap()),
                issuer: PrincipalId::new(issuer).unwrap(),
                holder: PrincipalId::new(holder).unwrap(),
                workload: WorkloadId::new(workload).unwrap(),
                world: config.context().world().clone(),
                revocation_epoch: ExactU128(1),
                terms: terms.clone(),
            })
            .unwrap()
        })
        .collect();
        let basis = BasisRef {
            evidence_cut: config.context().cut().clone(),
            read_versions: BTreeMap::from([
                (
                    ReadSetKey::new(CONFIGURATION_READ).unwrap(),
                    config.digest().clone(),
                ),
                (ReadSetKey::new("scoped-observation").unwrap(), hash('1')),
            ]),
            rule_epoch: ExactU128(1),
            hold_epoch: ExactU128(1),
            plan: Some(AuthorityRef::new("synthetic-plan").unwrap()),
            receipt: None,
        };
        let current = CurrentAuthority {
            authenticated_actor: path[1].fields().holder.clone(),
            authenticated_workload: path[1].fields().workload.clone(),
            at: PosixNanos(100),
            company: charter.fields().company.clone(),
            world: charter.fields().world.clone(),
            scope: authority_scope,
            charter_epoch: ExactU128(1),
            charter_revoked: false,
            mandates: path
                .iter()
                .map(|grant| {
                    (
                        grant.fields().id.clone(),
                        MandateStatus {
                            epoch: ExactU128(1),
                            revoked: false,
                        },
                    )
                })
                .collect(),
            basis,
            hold: HoldState::Clear,
            reserved_approval: None,
        };
        Self {
            config,
            snapshot: AuthoritySnapshot {
                charter,
                path,
                current,
            },
        }
    }

    fn standard() -> Self {
        Self::new(amounts(100, 80, 12), amounts(100, 80, 12))
    }

    fn sibling(&self, holder: &str) -> Self {
        let mut sibling = self.clone();
        let mut leaf = sibling.snapshot.path[1].fields().clone();
        leaf.id = MandateId::new(&format!("{holder}-grant")).unwrap();
        leaf.holder = PrincipalId::new(holder).unwrap();
        leaf.workload = WorkloadId::new(&format!("{holder}-work")).unwrap();
        sibling.snapshot.current.authenticated_actor = leaf.holder.clone();
        sibling.snapshot.current.authenticated_workload = leaf.workload.clone();
        sibling.snapshot.current.mandates.insert(
            leaf.id.clone(),
            MandateStatus {
                epoch: ExactU128(1),
                revoked: false,
            },
        );
        sibling.snapshot.path[1] = Mandate::new(leaf).unwrap();
        sibling
    }

    fn request(
        &self,
        occurrence: &str,
        effect: &str,
        transition: &str,
        predecessor: Option<&str>,
        operation: ReservationOperation,
    ) -> EffectRequest {
        self.request_with_economics(occurrence, effect, transition, predecessor, operation, &[])
            .unwrap()
    }

    fn request_with_economics(
        &self,
        occurrence: &str,
        effect: &str,
        transition: &str,
        predecessor: Option<&str>,
        operation: ReservationOperation,
        drafts: &[EconomicDraft],
    ) -> Result<EffectRequest, CellError> {
        let phase = match operation {
            ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
            ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
            ReservationOperation::Correct { .. } => EffectPhase::Corrected,
            ReservationOperation::Release { .. } => EffectPhase::Released,
        };
        let resource = self
            .config
            .request(
                EffectIdentity {
                    occurrence: OccurrenceId::new(occurrence).unwrap(),
                    effect: DomainEffectKey::new(effect).unwrap(),
                    transition: EffectTransitionKey::new(transition).unwrap(),
                    phase,
                    predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
                },
                PosixNanos(100),
                operation,
                DecodeBudget::standard(),
            )
            .unwrap();
        prepare_authorized_reservation_with_economics(
            &self.config,
            &resource,
            &self.snapshot.charter,
            &self.snapshot.path,
            ReservationActor {
                actor: self.snapshot.current.authenticated_actor.clone(),
                workload: self.snapshot.current.authenticated_workload.clone(),
                purpose: PurposeId::new("synthetic-operations").unwrap(),
                class: ActionClass::Dispatch,
                clock: AggClock::Event,
                basis: self.snapshot.current.basis.clone(),
            },
            DecodeBudget::standard(),
            drafts,
        )
    }

    fn reserve(&self, occurrence: &str, effect: &str, amount: ResourceAmounts) -> EffectRequest {
        self.request(
            occurrence,
            effect,
            &format!("reserve-{effect}"),
            None,
            ReservationOperation::Reserve { amounts: amount },
        )
    }

    fn open(&self, path: &std::path::Path) -> Cell {
        Cell::open(
            path,
            self.config.context().clone(),
            JournalLimits::default(),
        )
        .unwrap()
    }
}

fn commit_with(
    cell: &Cell,
    fixture: &Fixture,
    request: &EffectRequest,
    snapshot: AuthoritySnapshot,
) -> Result<CommittedAppend, CellError> {
    commit_authorized_reservation(
        &mut cell.claim_writer()?,
        &fixture.config,
        request,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| Ok(snapshot),
    )
}

fn commit(cell: &Cell, fixture: &Fixture, request: &EffectRequest) -> CommittedAppend {
    commit_with(cell, fixture, request, fixture.snapshot.clone()).unwrap()
}

fn replay(cell: &Cell, fixture: &Fixture) -> AuthorizedReservationState {
    replay_authorized_reservations(
        &fixture.config,
        &cell.read().unwrap(),
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .unwrap()
}

fn alias(request: &EffectRequest, occurrence: &str) -> EffectRequest {
    let mut identity = request.identity().clone();
    identity.occurrence = OccurrenceId::new(occurrence).unwrap();
    EffectRequest::new(identity, request.body(), DecodeBudget::standard()).unwrap()
}

fn expected(physical: u128, reserved: u128, free: u128) -> ResourceBalance {
    ResourceBalance {
        physical,
        reserved,
        free,
    }
}

fn economic_draft(purpose: &str, dollars: i128) -> EconomicDraft {
    let basis = MoneyBasis::new(
        FaUnitRef::new("USD", "synthetic-v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(100),
        "synthetic-period",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::Unadjusted,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap();
    let amount =
        EconomicLegAmount::Exact(ExactMoney::new(basis, ExactRatio::from_integer(dollars)));
    EconomicDraft {
        purpose: purpose.into(),
        policy: PolicyRef::new("synthetic-recognition-v1").unwrap(),
        legs: [
            ("receivable", PostingSide::Debit),
            ("revenue", PostingSide::Credit),
        ]
        .into_iter()
        .map(|(id, side)| EconomicEventLeg {
            leg_id: id.into(),
            kind: EconomicLegKind::Product,
            side,
            account: AccountCode::new(id).unwrap(),
            amount: amount.clone(),
            freight_role: None,
            carrier: None,
            freight_leg_class: None,
            lot: None,
        })
        .collect(),
        custody: None,
        control_transfer_point: None,
        transfer_title_cutoff: None,
    }
}

#[test]
fn economic_outbox_follows_partial_tickets_corrections_and_original_occurrences() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    commit(
        &cell,
        &fixture,
        &fixture.reserve("reserve", "shipment", amounts(60, 45, 8)),
    );
    let first = fixture
        .request_with_economics(
            "ship-first",
            "shipment",
            "ticket-first",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 15, 2),
            },
            &[economic_draft("product-sale", 200)],
        )
        .unwrap();
    let original = commit(&cell, &fixture, &first);
    assert_eq!(commit(&cell, &fixture, &first).kind, AppendKind::ExactRetry);
    let alias_result = commit(&cell, &fixture, &alias(&first, "ship-first-alias"));
    assert_eq!(alias_result.kind, AppendKind::Alias);
    assert_eq!(alias_result.result, original.result);
    let second = fixture
        .request_with_economics(
            "ship-second",
            "shipment",
            "ticket-second",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(40, 30, 6),
            },
            &[economic_draft("product-sale", 400)],
        )
        .unwrap();
    commit(&cell, &fixture, &second);
    let before = replay(&cell, &fixture);
    assert_eq!(before.economic_events().len(), 2);
    assert_ne!(
        before.economic_events()[0].effect_key,
        before.economic_events()[1].effect_key
    );
    assert_eq!(
        before.economic_events()[0].occurrence.as_str(),
        "ship-first"
    );
    let prior_event = before.economic_events()[1].event_id.clone();
    let correction = fixture
        .request_with_economics(
            "correct-second",
            "shipment",
            "revision-second",
            Some("ticket-second"),
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("ticket-second").unwrap(),
                amounts: amounts(35, 30, 6),
            },
            &[economic_draft("product-sale", 350)],
        )
        .unwrap();
    assert_eq!(
        commit(&cell, &fixture, &correction).result.disposition,
        FrameDisposition::Compensated
    );
    assert_eq!(
        commit(&cell, &fixture, &alias(&correction, "correction-alias")).kind,
        AppendKind::Alias
    );
    let reopened = fixture.open(dir.path());
    let after = replay(&reopened, &fixture);
    assert_eq!(
        after.resources().balance("stock"),
        Some(expected(45, 5, 40))
    );
    assert_eq!(after.economic_events().len(), 3);
    let corrected = &after.economic_events()[2];
    assert_eq!(corrected.supersedes, Some(prior_event));
    assert_eq!(corrected.occurrence.as_str(), "correct-second");
    assert_eq!(corrected.transition_key.as_str(), "revision-second");
    assert_eq!(corrected.posting_mode, PostingMode::Adjustment);
    assert_eq!(corrected.entity.as_str(), fixture.config.context().cell());
    assert_eq!(&corrected.recorded_cut, fixture.config.context().cut());
    assert_eq!(
        corrected.legs[0].amount.post().unwrap().money.minor_units(),
        35_000
    );
}

#[test]
fn economic_changes_conflict_and_ticket_correction_cannot_drop_or_reclassify_purposes() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    commit(
        &cell,
        &fixture,
        &fixture.reserve("reserve", "shipment", amounts(60, 45, 8)),
    );
    let drafts = [
        economic_draft("product", 200),
        economic_draft("carrier", 30),
    ];
    let fulfil = |occurrence, drafts: &[EconomicDraft]| {
        fixture
            .request_with_economics(
                occurrence,
                "shipment",
                "ticket",
                Some("reserve-shipment"),
                ReservationOperation::Fulfil {
                    amounts: amounts(20, 15, 2),
                },
                drafts,
            )
            .unwrap()
    };
    let request = fulfil("ship", &drafts);
    let mut reordered = drafts.to_vec();
    reordered.reverse();
    for draft in &mut reordered {
        draft.legs.reverse();
    }
    assert_eq!(
        request.fingerprint(),
        fulfil("ship", &reordered).fingerprint()
    );
    commit(&cell, &fixture, &request);
    let tip = cell.read().unwrap().tip().cloned();
    let changed = fulfil(
        "changed",
        &[economic_draft("product", 201), drafts[1].clone()],
    );
    assert_ne!(request.fingerprint(), changed.fingerprint());
    assert_eq!(
        commit_with(&cell, &fixture, &changed, fixture.snapshot.clone())
            .unwrap_err()
            .code(),
        "FQUARRY-REF-306"
    );
    let mut changed_policy = drafts.to_vec();
    changed_policy[0].policy = PolicyRef::new("different-policy").unwrap();
    for replacements in [Vec::new(), vec![drafts[0].clone()], changed_policy] {
        let correction = fixture
            .request_with_economics(
                "correction",
                "shipment",
                "revision",
                Some("ticket"),
                ReservationOperation::Correct {
                    ticket: EffectTransitionKey::new("ticket").unwrap(),
                    amounts: amounts(19, 15, 2),
                },
                &replacements,
            )
            .unwrap();
        assert_eq!(
            commit_with(&cell, &fixture, &correction, fixture.snapshot.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-232"
        );
        assert_eq!(cell.read().unwrap().tip(), tip.as_ref());
    }
    let state = replay(&cell, &fixture);
    assert_eq!(
        state.resources().balance("stock"),
        Some(expected(80, 40, 40))
    );
    assert_eq!(state.economic_events().len(), 2);
}

fn commit_with_economic_check<V>(
    cell: &Cell,
    fixture: &Fixture,
    request: &EffectRequest,
    obligations: &ResolvedObligations,
    check: V,
) -> Result<CommittedAppend, CellError>
where
    V: FnOnce(&[EconomicEvent]) -> Result<(), CellError>,
{
    commit_obligation_checked_reservation_with_economic_check(
        &mut cell.claim_writer()?,
        &fixture.config,
        request,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations: Some(obligations.clone()),
            })
        },
        (|| Ok(()), check),
    )
}

#[test]
fn economic_projection_is_checked_before_publication_and_skipped_for_retries_and_refusals() {
    let dir = tempdir().unwrap();
    let mut fixture = Fixture::standard();
    let fields = obligation_fields(&fixture);
    let obligations = bind_obligations(&mut fixture, fields);
    let cell = fixture.open(dir.path());
    let reservation = fixture.reserve("reserve", "shipment", amounts(40, 45, 8));
    commit_checked(&cell, &fixture, &reservation, Some(obligations.clone())).unwrap();
    let tip = cell.read().unwrap().tip().cloned();
    let shipment = fixture
        .request_with_economics(
            "ship",
            "shipment",
            "ticket",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 15, 2),
            },
            &[economic_draft("product", 200)],
        )
        .unwrap();
    let rejected = commit_with_economic_check(&cell, &fixture, &shipment, &obligations, |events| {
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].occurrence.as_str(), "ship");
        Err(fquarry_ledger::CasError::Integrity("synthetic projection refusal").into())
    })
    .unwrap_err();
    assert_eq!(rejected.code(), "FQUARRY-REF-232");
    assert_eq!(cell.read().unwrap().tip(), tip.as_ref());
    assert!(replay(&cell, &fixture).economic_events().is_empty());
    assert_eq!(
        replay(&cell, &fixture).resources().balance("stock"),
        Some(expected(100, 40, 60))
    );
    let success = commit_with_economic_check(&cell, &fixture, &shipment, &obligations, |events| {
        assert_eq!(events.len(), 1);
        Ok(())
    })
    .unwrap();
    assert_eq!(success.kind, AppendKind::Original);
    let retry = commit_with_economic_check(&cell, &fixture, &shipment, &obligations, |_| {
        panic!("an exact retry must not recompute admission")
    })
    .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    let alias = alias(&shipment, "alias");
    assert_eq!(
        commit_with_economic_check(&cell, &fixture, &alias, &obligations, |_| {
            panic!("an alias must not recompute admission")
        })
        .unwrap()
        .kind,
        AppendKind::Alias
    );
    let excess = fixture
        .request_with_economics(
            "excess",
            "shipment",
            "excess-ticket",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(21, 0, 0),
            },
            &[economic_draft("product", 210)],
        )
        .unwrap();
    assert_eq!(
        commit_with_economic_check(&cell, &fixture, &excess, &obligations, |_| {
            panic!("a refused resource transition must emit no economic event")
        })
        .unwrap()
        .result
        .disposition,
        FrameDisposition::Refused
    );
    let state = replay(&cell, &fixture);
    assert_eq!(state.economic_events().len(), 1);
    assert_eq!(
        state.resources().balance("stock"),
        Some(expected(80, 20, 60))
    );
}

#[test]
fn economic_draft_bounds_and_unsupported_transition_types_refuse_before_admission() {
    let fixture = Fixture::standard();
    let draft = economic_draft("product", 200);
    let reserve = fixture
        .request_with_economics(
            "reserve",
            "shipment",
            "reserve-shipment",
            None,
            ReservationOperation::Reserve {
                amounts: amounts(40, 45, 8),
            },
            std::slice::from_ref(&draft),
        )
        .unwrap_err();
    assert_eq!(reserve.code(), "FQUARRY-REF-232");
    let release = fixture
        .request_with_economics(
            "release",
            "shipment",
            "release-shipment",
            Some("reserve-shipment"),
            ReservationOperation::Release {
                amounts: amounts(1, 0, 0),
            },
            std::slice::from_ref(&draft),
        )
        .unwrap_err();
    assert_eq!(release.code(), "FQUARRY-REF-232");
    let bounded = fixture
        .request_with_economics(
            "ship",
            "shipment",
            "ticket",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 15, 2),
            },
            &vec![draft.clone(); MAX_ECONOMIC_DRAFTS + 1],
        )
        .unwrap_err();
    assert_eq!(bounded.code(), "FQUARRY-REF-236");
    let duplicate = fixture
        .request_with_economics(
            "ship",
            "shipment",
            "ticket",
            Some("reserve-shipment"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 15, 2),
            },
            &[draft.clone(), draft],
        )
        .unwrap_err();
    assert_eq!(duplicate.code(), "FQUARRY-REF-232");
}

fn obligation_fields(fixture: &Fixture) -> ObligationEvidenceFields {
    let scope = fixture.snapshot.current.scope.clone();
    let case = ObligationCaseId::new("synthetic-permit-coverage").unwrap();
    let instrument = InstrumentRevisionRef::new("synthetic-permit-v1").unwrap();
    let operator = EntityId::new("synthetic-operator").unwrap();
    let site = EntityId::new("synthetic-site").unwrap();
    let witnessed = |at| AvailabilityBound::Witnessed {
        at: PosixNanos(at),
        witness: WitnessRef::new("synthetic-clock-witness").unwrap(),
    };
    ObligationEvidenceFields {
        company: fixture.snapshot.current.company.clone(),
        world: fixture.snapshot.current.world.clone(),
        evidence_cut: fixture.config.context().cut().clone(),
        known_at: witnessed(90),
        scopes: vec![ObligationScopeBinding {
            scope: scope.clone(),
            operator: operator.clone(),
            site: site.clone(),
            validity: fixture.config.scope().interval,
        }],
        requirements: vec![ObligationRequirement {
            case: case.clone(),
            instrument: instrument.clone(),
            scope: scope.clone(),
            kind: ObligationKind::PermitCoverage,
        }],
        assessments: vec![ObligationAssessment {
            case,
            instrument,
            scope,
            operator,
            site,
            kind: ObligationKind::PermitCoverage,
            validity: fixture.config.scope().interval,
            observed_at: PosixNanos(70),
            first_available: witnessed(80),
            applicability: ApplicabilityState::Applicable,
            instrument_state: InstrumentState::Effective,
            coverage: CoverageState::Authorized,
            enforcement: EnforcementState::NoActiveHold,
            evidence: [ClaimId::new("synthetic-instrument-evidence").unwrap()].into(),
            reviewer: Some(PrincipalId::new("synthetic-reviewer").unwrap()),
        }],
    }
}

fn bind_obligations(
    fixture: &mut Fixture,
    fields: ObligationEvidenceFields,
) -> ResolvedObligations {
    let evidence = ObligationEvidence::new(fields).unwrap();
    let digest = evidence.digest().unwrap();
    fixture
        .snapshot
        .current
        .basis
        .read_versions
        .insert(ReadSetKey::new(OBLIGATIONS_READ).unwrap(), digest.clone());
    evidence.resolve(&digest).unwrap()
}

fn commit_checked(
    cell: &Cell,
    fixture: &Fixture,
    request: &EffectRequest,
    obligations: Option<ResolvedObligations>,
) -> Result<CommittedAppend, CellError> {
    commit_obligation_checked_reservation(
        &mut cell.claim_writer()?,
        &fixture.config,
        request,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations,
            })
        },
    )
}

#[test]
fn obligation_evidence_admits_joint_resources_and_replays_after_reopen() {
    let dir = tempdir().unwrap();
    let mut fixture = Fixture::standard();
    let fields = obligation_fields(&fixture);
    let obligations = bind_obligations(&mut fixture, fields);
    let reservation = fixture.reserve("reserve", "shipment", amounts(60, 45, 8));
    let cell = fixture.open(dir.path());
    let reserved =
        commit_checked(&cell, &fixture, &reservation, Some(obligations.clone())).unwrap();
    assert_eq!(reserved.result.disposition, FrameDisposition::Committed);
    let shipment = fixture.request(
        "ship",
        "shipment",
        "ticket-1",
        Some("reserve-shipment"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 15, 2),
        },
    );
    let fulfilled = commit_checked(&cell, &fixture, &shipment, Some(obligations)).unwrap();
    assert_eq!(fulfilled.result.disposition, FrameDisposition::Committed);
    drop(cell);
    let reopened = fixture.open(dir.path());
    let state = replay(&reopened, &fixture);
    assert_eq!(
        state.resources().balance("stock"),
        Some(expected(80, 40, 40))
    );
    assert_eq!(
        state.resources().balance("slots"),
        Some(expected(65, 30, 35))
    );
    assert_eq!(
        state.resources().balance("headroom"),
        Some(expected(10, 6, 4))
    );
    for account in state.exposure().values() {
        assert_eq!(account, &limits(&amounts(60, 45, 8)));
    }
    assert_eq!(reopened.read().unwrap().entries().len(), 2);
}

#[test]
fn missing_unknown_held_and_expired_obligations_leave_the_durable_head_unchanged() {
    for mutation in 0..5 {
        let dir = tempdir().unwrap();
        let mut fixture = Fixture::standard();
        let mut fields = obligation_fields(&fixture);
        match mutation {
            0 => {} // entire resolved evidence unavailable at the fence
            1 => fields.assessments.clear(),
            2 => fields.assessments[0].enforcement = EnforcementState::ActiveHold,
            3 => {
                fields.assessments[0].validity =
                    HalfOpenInterval::new(PosixNanos(0), PosixNanos(99)).unwrap()
            }
            4 => fields.known_at = AvailabilityBound::Unknown,
            _ => unreachable!(),
        }
        let evidence = bind_obligations(&mut fixture, fields);
        let request = fixture.reserve("reserve", "shipment", amounts(60, 45, 8));
        let cell = fixture.open(dir.path());
        let error = commit_checked(
            &cell,
            &fixture,
            &request,
            (mutation != 0).then_some(evidence),
        )
        .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-305", 7));
        assert_eq!(cell.read().unwrap().tip(), None);
        assert_eq!(
            replay(&cell, &fixture).resources().balance("stock"),
            Some(expected(100, 0, 100))
        );
    }
}

#[test]
fn obligation_digest_is_mandatory_in_both_prepared_and_current_read_sets() {
    for missing_prepared in [true, false] {
        let dir = tempdir().unwrap();
        let mut fixture = Fixture::standard();
        let fields = obligation_fields(&fixture);
        let evidence = bind_obligations(&mut fixture, fields);
        let mut prepared = fixture.clone();
        let key = ReadSetKey::new(OBLIGATIONS_READ).unwrap();
        if missing_prepared {
            prepared.snapshot.current.basis.read_versions.remove(&key);
        } else {
            fixture.snapshot.current.basis.read_versions.remove(&key);
        }
        let request = prepared.reserve("reserve", "shipment", amounts(60, 45, 8));
        let cell = fixture.open(dir.path());
        let error = commit_checked(&cell, &fixture, &request, Some(evidence)).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-302", 6));
        assert!(cell.read().unwrap().entries().is_empty());
    }
}

#[test]
fn amendments_hold_new_shipments_without_blocking_authorized_receipt_recovery() {
    let dir = tempdir().unwrap();
    let mut fixture = Fixture::standard();
    let fields = obligation_fields(&fixture);
    let evidence = bind_obligations(&mut fixture, fields.clone());
    let reservation = fixture.reserve("reserve", "shipment", amounts(60, 45, 8));
    let old_ship = fixture.request(
        "old-ship",
        "shipment",
        "ticket-1",
        Some("reserve-shipment"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 15, 2),
        },
    );
    let cell = fixture.open(dir.path());
    let first = commit_checked(&cell, &fixture, &reservation, Some(evidence)).unwrap();

    let mut amended = fields;
    amended.assessments[0].enforcement = EnforcementState::ActiveHold;
    let held = bind_obligations(&mut fixture, amended);
    fixture.snapshot.current.basis.hold_epoch = ExactU128(2);
    let exact = commit_checked(&cell, &fixture, &reservation, None).unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.result, first.result);
    let alternate = alias(&reservation, "retry-alias");
    let alias_result = commit_checked(&cell, &fixture, &alternate, Some(held.clone())).unwrap();
    assert_eq!(alias_result.kind, AppendKind::Alias);
    assert_eq!(alias_result.result.disposition, first.result.disposition);
    let before = cell.read().unwrap().tip().cloned();

    let stale = commit_checked(&cell, &fixture, &old_ship, Some(held.clone())).unwrap_err();
    assert_eq!(stale.code(), "FQUARRY-REF-302");
    let fresh_ship = fixture.request(
        "fresh-ship",
        "shipment",
        "ticket-1",
        Some("reserve-shipment"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 15, 2),
        },
    );
    let blocked = commit_checked(&cell, &fixture, &fresh_ship, Some(held)).unwrap_err();
    assert_eq!(
        (blocked.code(), blocked.exit_code()),
        ("FQUARRY-REF-305", 7)
    );
    assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    assert_eq!(
        replay(&cell, &fixture).resources().balance("stock"),
        Some(expected(100, 60, 40))
    );

    fixture.snapshot.current.charter_revoked = true;
    let denied = commit_checked(&cell, &fixture, &reservation, None).unwrap_err();
    assert_eq!(denied.code(), "FQUARRY-REF-303");
}

#[test]
fn reservation_shipments_correction_release_and_retries_share_one_exposure() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let operations = [
        (
            "reserve",
            None,
            ReservationOperation::Reserve {
                amounts: amounts(60, 45, 8),
            },
            [
                expected(100, 60, 40),
                expected(80, 45, 35),
                expected(12, 8, 4),
            ],
            amounts(60, 45, 8),
        ),
        (
            "ticket-1",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 15, 2),
            },
            [
                expected(80, 40, 40),
                expected(65, 30, 35),
                expected(10, 6, 4),
            ],
            amounts(60, 45, 8),
        ),
        (
            "ticket-2",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(40, 30, 6),
            },
            [expected(40, 0, 40), expected(35, 0, 35), expected(4, 0, 4)],
            amounts(60, 45, 8),
        ),
        (
            "ticket-2-r2",
            Some("ticket-2"),
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("ticket-2").unwrap(),
                amounts: amounts(35, 25, 5),
            },
            [expected(45, 5, 40), expected(40, 5, 35), expected(5, 1, 4)],
            amounts(60, 45, 8),
        ),
        (
            "release",
            Some("reserve"),
            ReservationOperation::Release {
                amounts: amounts(5, 5, 1),
            },
            [expected(45, 0, 45), expected(40, 0, 40), expected(5, 0, 5)],
            amounts(55, 40, 7),
        ),
    ];
    for (transition, predecessor, operation, balances, exposure) in operations {
        let cell = fixture.open(dir.path());
        let request = fixture.request(transition, "shipment", transition, predecessor, operation);
        let original = commit(&cell, &fixture, &request);
        assert_eq!(
            original.result.disposition,
            if transition == "ticket-2-r2" {
                FrameDisposition::Compensated
            } else {
                FrameDisposition::Committed
            }
        );
        let exact = commit(&cell, &fixture, &request);
        assert_eq!(exact.kind, AppendKind::ExactRetry);
        assert_eq!(exact.tip, original.tip);
        let aliased = commit(
            &cell,
            &fixture,
            &alias(&request, &format!("alias-{transition}")),
        );
        assert_eq!(aliased.kind, AppendKind::Alias);
        assert_eq!(aliased.result, original.result);
        drop(cell);
        let cell = fixture.open(dir.path());
        let state = replay(&cell, &fixture);
        for (id, answer) in ["stock", "slots", "headroom"].into_iter().zip(balances) {
            assert_eq!(state.resources().balance(id), Some(answer));
        }
        // By hand: 60/45/8 stays charged through both tickets and correction;
        // only discharge of the remaining 5/5/1 credits it to 55/40/7.
        assert_eq!(state.exposure().len(), 3);
        for account in state.exposure().values() {
            assert_eq!(account, &limits(&exposure));
        }
    }
    let cell = fixture.open(dir.path());
    assert_eq!(cell.read().unwrap().entries().len(), 10);
    assert_eq!(replay(&cell, &fixture).resources().ticket_count(), 2);
}

#[test]
fn siblings_share_ancestor_caps_even_when_physical_resources_are_plentiful() {
    let dir = tempdir().unwrap();
    let a = Fixture::new(amounts(200, 200, 30), amounts(100, 80, 12));
    let b = a.sibling("desk-b");
    let cell = a.open(dir.path());
    // Both requests are prepared against the same cut before either is committed.
    let first = a.reserve("first", "shipment-a", amounts(60, 45, 8));
    let excessive = b.reserve("second", "shipment-b", amounts(60, 45, 8));
    commit(&cell, &a, &first);
    let mut seen_prefix = None;
    let rejected = commit_authorized_reservation(
        &mut cell.claim_writer().unwrap(),
        &b.config,
        &excessive,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |journal| {
            seen_prefix = Some(journal.entries().len());
            Ok(b.snapshot.clone())
        },
    )
    .unwrap();
    assert_eq!(seen_prefix, Some(1));
    assert_eq!(rejected.result.disposition, FrameDisposition::Refused);
    assert_eq!(
        replay(&cell, &a).resources().balance("stock"),
        Some(expected(200, 60, 140))
    );
    let complement = b.reserve("third", "shipment-b", amounts(40, 35, 4));
    assert_eq!(
        commit(&cell, &b, &complement).result.disposition,
        FrameDisposition::Committed
    );
    let state = replay(&cell, &a);
    for account in [
        UsageAccount::Charter(CharterId::new("charter").unwrap()),
        UsageAccount::Mandate(MandateId::new("ceo-grant").unwrap()),
    ] {
        assert_eq!(state.exposure()[&account], limits(&amounts(100, 80, 12)));
    }
    assert_eq!(
        state.exposure()[&UsageAccount::Mandate(MandateId::new("desk-a-grant").unwrap())],
        limits(&amounts(60, 45, 8))
    );
    assert_eq!(
        state.exposure()[&UsageAccount::Mandate(MandateId::new("desk-b-grant").unwrap())],
        limits(&amounts(40, 35, 4))
    );
    let retry = commit(&cell, &b, &excessive);
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, rejected.result);
    assert_eq!(replay(&cell, &a).exposure(), state.exposure());
}

#[test]
fn every_physical_axis_refuses_atomically_despite_sufficient_authority() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::new(amounts(100, 80, 12), amounts(200, 200, 200));
    let cell = fixture.open(dir.path());
    for (index, excessive) in [amounts(101, 1, 1), amounts(1, 81, 1), amounts(1, 1, 13)]
        .into_iter()
        .enumerate()
    {
        let request = fixture.reserve(
            &format!("attempt-{index}"),
            &format!("shipment-{index}"),
            excessive,
        );
        assert_eq!(
            commit(&cell, &fixture, &request).result.disposition,
            FrameDisposition::Refused
        );
        let state = replay(&cell, &fixture);
        assert!(state.exposure().is_empty());
        assert_eq!(state.resources().reservation_count(), 0);
        for (id, opening) in [("stock", 100), ("slots", 80), ("headroom", 12)] {
            assert_eq!(
                state.resources().balance(id),
                Some(expected(opening, 0, opening))
            );
        }
    }
    assert_eq!(cell.read().unwrap().entries().len(), 3);
}

#[test]
fn new_effect_rechecks_current_holds_scoped_reads_and_every_ancestor() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    let request = fixture.reserve("attempt", "shipment", amounts(60, 45, 8));
    for mutation in 0..7 {
        let mut current = fixture.snapshot.clone();
        let code = match mutation {
            0 => {
                current.current.hold = HoldState::Held;
                "FQUARRY-REF-305"
            }
            1 => {
                current.current.hold = HoldState::Unknown;
                "FQUARRY-REF-305"
            }
            2 => {
                current
                    .current
                    .basis
                    .read_versions
                    .insert(ReadSetKey::new("scoped-observation").unwrap(), hash('2'));
                "FQUARRY-REF-302"
            }
            3 => {
                current.current.basis.rule_epoch = ExactU128(2);
                "FQUARRY-REF-302"
            }
            4 => {
                current
                    .current
                    .mandates
                    .get_mut(&MandateId::new("ceo-grant").unwrap())
                    .unwrap()
                    .revoked = true;
                "FQUARRY-REF-303"
            }
            5 => {
                current.current.charter_revoked = true;
                "FQUARRY-REF-303"
            }
            6 => {
                current.current.authenticated_actor = PrincipalId::new("impostor").unwrap();
                "FQUARRY-REF-307"
            }
            _ => unreachable!(),
        };
        let before = cell.read().unwrap().tip().cloned();
        let error = commit_with(&cell, &fixture, &request, current).unwrap_err();
        assert_eq!(error.code(), code, "mutation {mutation}: {error}");
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }
    assert_eq!(
        commit(&cell, &fixture, &request).result.disposition,
        FrameDisposition::Committed
    );
}

#[test]
fn current_receipt_access_precedes_missing_existing_alias_and_conflict_lookup() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    let original = fixture.reserve("attempt", "shipment", amounts(60, 45, 8));
    commit(&cell, &fixture, &original);
    let missing = fixture.reserve("missing", "unknown-shipment", amounts(1, 1, 1));
    let changed = fixture.reserve("attempt", "shipment", amounts(61, 45, 8));
    let alias = alias(&original, "alias");
    let mut denied = fixture.snapshot.clone();
    let mut leaf = denied.path[1].fields().clone();
    let mut terms = leaf.terms.fields().clone();
    terms.permissions.remove(&Permission::ReadReceipt);
    leaf.terms = GrantTerms::new(terms).unwrap();
    denied.path[1] = Mandate::new(leaf).unwrap();
    let before = cell.read().unwrap().tip().cloned();
    for request in [&missing, &original, &alias, &changed] {
        let error = authorized_reservation_status(
            &cell,
            &fixture.config,
            request,
            DecodeBudget::standard(),
            |_| Ok(denied.clone()),
        )
        .unwrap_err();
        assert_eq!(error.code(), "FQUARRY-REF-307");
        assert_eq!(
            commit_with(&cell, &fixture, request, denied.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-307"
        );
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }
    // A current entitled reader can distinguish absence and an identity conflict.
    assert!(
        authorized_reservation_status(
            &cell,
            &fixture.config,
            &missing,
            DecodeBudget::standard(),
            |_| Ok(fixture.snapshot.clone()),
        )
        .unwrap()
        .is_none()
    );
    assert_eq!(
        authorized_reservation_status(
            &cell,
            &fixture.config,
            &changed,
            DecodeBudget::standard(),
            |_| Ok(fixture.snapshot.clone()),
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-306"
    );
}

#[test]
fn a_new_current_reader_recovers_original_receipts_after_basis_and_hold_changes() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    let request = fixture.reserve("attempt", "shipment", amounts(100, 80, 12));
    let original = commit(&cell, &fixture, &request);
    let mut reader = fixture.sibling("new-reader").snapshot;
    let mut leaf = reader.path[1].fields().clone();
    let mut terms = leaf.terms.fields().clone();
    terms.permissions = [Permission::ReadReceipt].into();
    leaf.terms = GrantTerms::new(terms).unwrap();
    reader.path[1] = Mandate::new(leaf).unwrap();
    reader.current.hold = HoldState::Held;
    reader.current.basis.read_versions.clear();
    reader.current.basis.rule_epoch = ExactU128(99);
    reader.current.at = PosixNanos(200);
    let receipt = authorized_reservation_status(
        &cell,
        &fixture.config,
        &request,
        DecodeBudget::standard(),
        |_| Ok(reader.clone()),
    )
    .unwrap();
    assert_eq!(receipt.as_ref(), Some(&original.result));
    let exact = commit_with(&cell, &fixture, &request, reader.clone()).unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.tip, original.tip);
    let alias = alias(&request, "retried-by-reader");
    let aliased = commit_with(&cell, &fixture, &alias, reader.clone()).unwrap();
    assert_eq!(aliased.kind, AppendKind::Alias);
    assert_eq!(aliased.result, original.result);
    for exposure in replay(&cell, &fixture).exposure().values() {
        assert_eq!(exposure, &limits(&amounts(100, 80, 12)));
    }
    let before = cell.read().unwrap().tip().cloned();
    reader
        .current
        .mandates
        .get_mut(&MandateId::new("new-reader-grant").unwrap())
        .unwrap()
        .revoked = true;
    assert_eq!(
        commit_with(&cell, &fixture, &alias, reader)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-303"
    );
    assert_eq!(cell.read().unwrap().tip(), before.as_ref());
}

#[test]
fn prepared_grant_bodies_must_match_current_records_even_with_the_same_ids_and_epochs() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    let request = fixture.reserve("attempt", "shipment", amounts(60, 45, 8));
    for mutation in 0..3 {
        let mut current = fixture.snapshot.clone();
        match mutation {
            0 => {
                let mut fields = current.charter.fields().clone();
                fields.objective = AuthorityRef::new("changed-objective").unwrap();
                current.charter = Charter::new(fields).unwrap();
            }
            1 => {
                let mut fields = current.path[0].fields().clone();
                fields.workload = WorkloadId::new("changed-ancestor-workload").unwrap();
                current.path[0] = Mandate::new(fields).unwrap();
            }
            2 => {
                let mut fields = current.path[1].fields().clone();
                let mut terms = fields.terms.fields().clone();
                terms.limits = limits(&amounts(90, 80, 12));
                fields.terms = GrantTerms::new(terms).unwrap();
                current.path[1] = Mandate::new(fields).unwrap();
            }
            _ => unreachable!(),
        }
        assert_eq!(
            commit_with(&cell, &fixture, &request, current)
                .unwrap_err()
                .code(),
            "FQUARRY-REF-303"
        );
        assert!(cell.read().unwrap().tip().is_none());
    }
}

#[test]
fn a_different_lineage_cannot_fulfil_correct_or_release_another_desks_commitment() {
    let dir = tempdir().unwrap();
    let a = Fixture::standard();
    let b = a.sibling("desk-b");
    let cell = a.open(dir.path());
    commit(
        &cell,
        &a,
        &a.reserve("reserve", "shipment", amounts(60, 45, 8)),
    );
    let ticket = a.request(
        "ticket",
        "shipment",
        "ticket",
        Some("reserve-shipment"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 15, 2),
        },
    );
    commit(&cell, &a, &ticket);
    let before = cell.read().unwrap().tip().cloned();
    for (transition, predecessor, operation) in [
        (
            "peer-ticket",
            "reserve-shipment",
            ReservationOperation::Fulfil {
                amounts: amounts(1, 1, 1),
            },
        ),
        (
            "peer-correction",
            "ticket",
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("ticket").unwrap(),
                amounts: amounts(19, 14, 1),
            },
        ),
        (
            "peer-release",
            "reserve-shipment",
            ReservationOperation::Release {
                amounts: amounts(1, 1, 1),
            },
        ),
    ] {
        let request = b.request(
            transition,
            "shipment",
            transition,
            Some(predecessor),
            operation,
        );
        assert_eq!(
            commit_with(&cell, &b, &request, b.snapshot.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-303"
        );
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }
    let state = replay(&cell, &a);
    assert_eq!(
        state.resources().balance("stock"),
        Some(expected(80, 40, 40))
    );
    for exposure in state.exposure().values() {
        assert_eq!(exposure, &limits(&amounts(60, 45, 8)));
    }
}

#[test]
fn replay_rejects_a_forged_committed_overcap_even_when_its_resource_arithmetic_fits() {
    let dir = tempdir().unwrap();
    let a = Fixture::new(amounts(200, 200, 30), amounts(100, 80, 12));
    let b = a.sibling("desk-b");
    let store = JournalStore::open(dir.path(), JournalLimits::default()).unwrap();
    let first = a.reserve("first", "shipment-a", amounts(60, 45, 8));
    let second = b.reserve("second", "shipment-b", amounts(60, 45, 8));
    // Low-level storage has no domain admission. These valid journal frames
    // deliberately plant 120/90/16 against shared ancestor caps of 100/80/12.
    let accepted = store
        .prepare(
            a.config.context(),
            None,
            1,
            &first,
            FrameDisposition::Committed,
        )
        .unwrap();
    let forged = store
        .prepare(
            a.config.context(),
            Some(&accepted.tip),
            1,
            &second,
            FrameDisposition::Committed,
        )
        .unwrap();
    let journal = store.verify(a.config.context(), Some(&forged.tip)).unwrap();
    assert_eq!(
        replay_authorized_reservations(
            &a.config,
            &journal,
            ReservationLimits::default(),
            DecodeBudget::standard(),
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-232"
    );
}

#[test]
fn another_scope_cannot_probe_occurrences_through_a_same_company_configuration() {
    let dir = tempdir().unwrap();
    let private = Fixture::standard();
    let cell = private.open(dir.path());
    let original = private.reserve("private-occurrence", "private-shipment", amounts(60, 45, 8));
    commit(&cell, &private, &original);

    // The caller legitimately holds a different site/support in the same
    // company, world and cut. That must not confer visibility of this cell's
    // differently scoped configuration or of any occurrence within it.
    let mut other = private.sibling("other-site-reader");
    let mut scope = other.config.scope().clone();
    scope.asset = EntityId::new("other-site").unwrap();
    scope.support = SupportId::new("other-support").unwrap();
    let authority_scope = AuthorityScope::new(scope.asset.clone(), scope.support.clone()).unwrap();
    other.config = ReservationConfig::new(
        other.config.context().clone(),
        scope,
        other.config.resources().values().cloned().collect(),
    )
    .unwrap();
    let mut charter = other.snapshot.charter.fields().clone();
    let mut terms = charter.terms.fields().clone();
    terms.scopes = [authority_scope.clone()].into();
    charter.terms = GrantTerms::new(terms).unwrap();
    other.snapshot.charter = Charter::new(charter).unwrap();
    for grant in &mut other.snapshot.path {
        let mut fields = grant.fields().clone();
        let mut terms = fields.terms.fields().clone();
        terms.scopes = [authority_scope.clone()].into();
        fields.terms = GrantTerms::new(terms).unwrap();
        *grant = Mandate::new(fields).unwrap();
    }
    other.snapshot.current.scope = authority_scope;
    other.snapshot.current.basis.read_versions.insert(
        ReadSetKey::new(CONFIGURATION_READ).unwrap(),
        other.config.digest().clone(),
    );

    let before = cell.read().unwrap().tip().cloned();
    for (occurrence, effect) in [
        ("private-occurrence", "probe-shipment"),
        ("absent-occurrence", "probe-shipment"),
        ("alias-occurrence", "private-shipment"),
    ] {
        let request = other.reserve(occurrence, effect, amounts(1, 1, 1));
        assert_eq!(
            authorized_reservation_status(
                &cell,
                &other.config,
                &request,
                DecodeBudget::standard(),
                |_| Ok(other.snapshot.clone()),
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-307"
        );
        assert_eq!(
            commit_with(&cell, &other, &request, other.snapshot.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-307"
        );
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }
    // Even possession of the exact private request or its retry bytes supplies
    // no authority to inspect that scope with the caller's current grant.
    for request in [&original, &alias(&original, "private-alias")] {
        assert_eq!(
            authorized_reservation_status(
                &cell,
                &private.config,
                request,
                DecodeBudget::standard(),
                |_| Ok(other.snapshot.clone()),
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-307"
        );
        assert_eq!(
            commit_with(&cell, &private, request, other.snapshot.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-307"
        );
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }

    // A low-level writer can store a structurally valid foreign command without
    // this adapter's admission. A private-scope first record must not authorize
    // lookup through such a mixed prefix, including its own old receipt.
    let foreign = other.reserve("foreign-occurrence", "foreign-shipment", amounts(1, 1, 1));
    let journal = cell.read().unwrap();
    cell.claim_writer()
        .unwrap()
        .commit(journal.tip(), &foreign, |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    let before = cell.read().unwrap().tip().cloned();
    let known_probe = private.reserve("foreign-occurrence", "probe-shipment", amounts(1, 1, 1));
    let absent_probe = private.reserve(
        "absent-foreign-occurrence",
        "probe-shipment",
        amounts(1, 1, 1),
    );
    for request in [&original, &known_probe, &absent_probe] {
        assert_eq!(
            authorized_reservation_status(
                &cell,
                &private.config,
                request,
                DecodeBudget::standard(),
                |_| Ok(private.snapshot.clone()),
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-307",
        );
        assert_eq!(
            commit_with(&cell, &private, request, private.snapshot.clone())
                .unwrap_err()
                .code(),
            "FQUARRY-REF-307",
        );
        assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    }
}

#[test]
fn canceled_preparation_preserves_resources_and_retries_to_one_sixty_ton_debit() {
    let dir = tempdir().unwrap();
    let mut fixture = Fixture::standard();
    let fields = obligation_fields(&fixture);
    let obligations = bind_obligations(&mut fixture, fields);
    let cell = fixture.open(dir.path());
    let reserve = fixture.reserve("reserve", "shipment", amounts(60, 45, 8));
    let mut writer = cell.claim_writer().unwrap();
    let canceled = std::cell::Cell::new(false);
    let error = commit_obligation_checked_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &reserve,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            canceled.set(true);
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations: Some(obligations.clone()),
            })
        },
        || {
            assert!(canceled.get());
            Err(CellError::PrePublicationAborted {
                reason: "cancellation arrived after authority resolution",
            })
        },
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
    assert!(!writer.is_suspended());
    assert!(!dir.path().join("RECOVERY").exists());
    assert!(cell.read().unwrap().entries().is_empty());
    let unchanged = replay(&cell, &fixture);
    assert!(unchanged.exposure().is_empty());
    for (resource, opening) in [("stock", 100), ("slots", 80), ("headroom", 12)] {
        assert_eq!(
            unchanged.resources().balance(resource),
            Some(expected(opening, 0, opening))
        );
    }

    let committed = commit_obligation_checked_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &reserve,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations: Some(obligations.clone()),
            })
        },
        || Ok(()),
    )
    .unwrap();
    assert_eq!(committed.kind, AppendKind::Original);
    assert_eq!(committed.result.disposition, FrameDisposition::Committed);
    let fulfil = fixture.request(
        "fulfil",
        "shipment",
        "ticket",
        Some("reserve-shipment"),
        ReservationOperation::Fulfil {
            amounts: amounts(60, 45, 8),
        },
    );
    let debited = commit_obligation_checked_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &fulfil,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations: Some(obligations.clone()),
            })
        },
        || Ok(()),
    )
    .unwrap();
    assert_eq!(debited.result.disposition, FrameDisposition::Committed);
    let retry = commit_obligation_checked_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &fulfil,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: fixture.snapshot.clone(),
                obligations: Some(obligations.clone()),
            })
        },
        || panic!("a committed debit must survive a later cancellation"),
    )
    .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, debited.result);
    assert_eq!(retry.tip, debited.tip);
    assert_eq!(cell.read().unwrap().entries().len(), 2);
    let terminal = replay(&cell, &fixture);
    for (resource, remaining) in [("stock", 40), ("slots", 35), ("headroom", 4)] {
        assert_eq!(
            terminal.resources().balance(resource),
            Some(expected(remaining, 0, remaining))
        );
    }
    assert_eq!(terminal.exposure().len(), 3);
    for exposure in terminal.exposure().values() {
        assert_eq!(exposure, &limits(&amounts(60, 45, 8)));
    }
}

#[test]
fn canceled_alias_publishes_no_receipt_and_retry_never_reserves_twice() {
    let dir = tempdir().unwrap();
    let fixture = Fixture::standard();
    let cell = fixture.open(dir.path());
    let reserve = fixture.reserve("reserve", "shipment", amounts(60, 45, 8));
    let original = commit(&cell, &fixture, &reserve);
    let alias = alias(&reserve, "reserve-alias");
    let mut writer = cell.claim_writer().unwrap();
    let error = commit_authorized_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &alias,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| Ok(fixture.snapshot.clone()),
        || {
            Err(CellError::PrePublicationAborted {
                reason: "canceled before alias publication",
            })
        },
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
    assert!(!writer.is_suspended());
    assert!(!dir.path().join("RECOVERY").exists());
    assert_eq!(cell.read().unwrap().tip(), Some(&original.tip));
    assert!(
        authorized_reservation_status(
            &cell,
            &fixture.config,
            &alias,
            DecodeBudget::standard(),
            |_| Ok(fixture.snapshot.clone()),
        )
        .unwrap()
        .is_none()
    );
    let committed = commit_authorized_reservation_with_checkpoint(
        &mut writer,
        &fixture.config,
        &alias,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| Ok(fixture.snapshot.clone()),
        || Ok(()),
    )
    .unwrap();
    assert_eq!(committed.kind, AppendKind::Alias);
    assert_eq!(committed.result, original.result);
    assert_eq!(cell.read().unwrap().entries().len(), 2);
    let state = replay(&cell, &fixture);
    assert_eq!(
        state.resources().balance("stock"),
        Some(expected(100, 60, 40))
    );
    assert_eq!(state.exposure().len(), 3);
    for exposure in state.exposure().values() {
        assert_eq!(exposure, &limits(&amounts(60, 45, 8)));
    }
}
