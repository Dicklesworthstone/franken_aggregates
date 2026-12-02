//! Synthetic authority, obligations and shipments through the fenced company cell.
//! Grant and source authenticity are stipulated, not independently proved.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::contract::authority::{
    ActionClass, AuthorityRef, AuthorityScope, BasisRef, Charter, CharterFields, CharterId,
    CurrentAuthority, GrantTerms, GrantTermsFields, HoldState, LimitId, Mandate, MandateFields,
    MandateId, MandateStatus, Permission, PrincipalId, PurposeId, ReadSetKey, UsageAccount,
    WorkloadId,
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
use fquarry_core::time::{AggClock, AvailabilityBound, HalfOpenInterval};
use fquarry_ledger::CasError;
use fquarry_ledger::authorized_reservation::{
    AuthoritySnapshot, CONFIGURATION_READ, OBLIGATIONS_READ, ObligationAuthoritySnapshot,
    ReservationActor, authorized_reservation_status, commit_obligation_checked_reservation,
    prepare_authorized_reservation, replay_authorized_reservations,
};
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};

fn config() -> ReservationConfig {
    // All identities, openings and unit definitions below belong to this synthetic fixture.
    ReservationConfig::new(
        fquarry_ledger::journal::JournalContext::new(
            "synthetic-reservation-company",
            SimRunId::new("synthetic-run").unwrap(),
            SimWorldId::new("synthetic-world").unwrap(),
            EvidenceCutId::new("synthetic-cut").unwrap(),
        )
        .unwrap(),
        ReservationScope {
            asset: EntityId::new("synthetic-pile").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![
            ResourceSpec::new(
                "stock",
                UnitId::new("dry-short-ton").unwrap(),
                "synthetic-one-dry-short-ton",
                100,
            )
            .unwrap(),
        ],
    )
    .unwrap()
}

fn request(
    config: &ReservationConfig,
    occurrence: &str,
    event: &str,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> EffectRequest {
    let phase = match operation {
        ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
        ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
        ReservationOperation::Correct { .. } => EffectPhase::Corrected,
        ReservationOperation::Release { .. } => EffectPhase::Released,
    };
    config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).unwrap(),
                effect: DomainEffectKey::new("synthetic-shipment").unwrap(),
                transition: EffectTransitionKey::new(event).unwrap(),
                phase,
                predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
            },
            PosixNanos(100),
            operation,
            DecodeBudget::standard(),
        )
        .unwrap()
}

fn amounts(quantity: u128) -> std::collections::BTreeMap<String, ExactU128> {
    [("stock".to_owned(), ExactU128(quantity))]
        .into_iter()
        .collect()
}

fn obligations(
    config: &ReservationConfig,
    enforcement: EnforcementState,
) -> Result<ResolvedObligations, CellError> {
    let scope = AuthorityScope::new(config.scope().asset.clone(), config.scope().support.clone())?;
    let case = ObligationCaseId::new("synthetic-permit-coverage").unwrap();
    let instrument = InstrumentRevisionRef::new("synthetic-permit-v1").unwrap();
    let operator = EntityId::new("synthetic-operator").unwrap();
    let site = EntityId::new("synthetic-site").unwrap();
    let witnessed = |at| AvailabilityBound::Witnessed {
        at: PosixNanos(at),
        witness: WitnessRef::new("synthetic-source-clock").unwrap(),
    };
    let evidence = ObligationEvidence::new(ObligationEvidenceFields {
        company: EntityId::new(config.context().cell()).unwrap(),
        world: config.context().world().clone(),
        evidence_cut: config.context().cut().clone(),
        known_at: witnessed(90),
        scopes: vec![ObligationScopeBinding {
            scope: scope.clone(),
            operator: operator.clone(),
            site: site.clone(),
            validity: config.scope().interval,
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
            validity: config.scope().interval,
            observed_at: PosixNanos(70),
            first_available: witnessed(80),
            applicability: ApplicabilityState::Applicable,
            instrument_state: InstrumentState::Effective,
            coverage: CoverageState::Authorized,
            enforcement,
            evidence: [ClaimId::new("synthetic-permit-source").unwrap()].into(),
            reviewer: Some(PrincipalId::new("synthetic-reviewer").unwrap()),
        }],
    })?;
    let digest = evidence.digest()?;
    Ok(evidence.resolve(&digest)?)
}

fn authority(
    config: &ReservationConfig,
    obligations: &ResolvedObligations,
) -> (AuthoritySnapshot, ReservationActor) {
    let actor = PrincipalId::new("synthetic-dispatcher").unwrap();
    let workload = WorkloadId::new("synthetic-dispatch-workload").unwrap();
    let purpose = PurposeId::new("synthetic-load-out").unwrap();
    let scope =
        AuthorityScope::new(config.scope().asset.clone(), config.scope().support.clone()).unwrap();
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
        scopes: [scope.clone()].into(),
        purpose: purpose.clone(),
        validity: config.scope().interval,
        // The grant permits only 60 st despite 100 st of physical stock.
        limits: [(LimitId::new("stock").unwrap(), ExactU128(60))].into(),
    })
    .unwrap();
    let board = PrincipalId::new("synthetic-board").unwrap();
    let mandate_id = MandateId::new("synthetic-dispatch-mandate").unwrap();
    let company = EntityId::new(config.context().cell()).unwrap();
    let charter = Charter::new(CharterFields {
        id: CharterId::new("synthetic-charter").unwrap(),
        root_mandate: mandate_id.clone(),
        accountable: board.clone(),
        company: company.clone(),
        world: config.context().world().clone(),
        epoch: ExactU128(1),
        baseline: AuthorityRef::new("synthetic-baseline").unwrap(),
        objective: AuthorityRef::new("synthetic-objective").unwrap(),
        escalation: AuthorityRef::new("synthetic-escalation").unwrap(),
        terms: terms.clone(),
    })
    .unwrap();
    let mandate = Mandate::new(MandateFields {
        id: mandate_id.clone(),
        charter: charter.fields().id.clone(),
        parent: None,
        issuer: board,
        holder: actor.clone(),
        workload: workload.clone(),
        world: config.context().world().clone(),
        revocation_epoch: ExactU128(1),
        terms,
    })
    .unwrap();
    let basis = BasisRef {
        evidence_cut: config.context().cut().clone(),
        read_versions: [
            (
                ReadSetKey::new(CONFIGURATION_READ).unwrap(),
                config.digest().clone(),
            ),
            (
                ReadSetKey::new(OBLIGATIONS_READ).unwrap(),
                obligations.digest().clone(),
            ),
        ]
        .into(),
        rule_epoch: ExactU128(1),
        hold_epoch: ExactU128(1),
        plan: None,
        receipt: None,
    };
    let snapshot = AuthoritySnapshot {
        charter,
        path: vec![mandate],
        current: CurrentAuthority {
            authenticated_actor: actor.clone(),
            authenticated_workload: workload.clone(),
            at: PosixNanos(100),
            company,
            world: config.context().world().clone(),
            scope,
            charter_epoch: ExactU128(1),
            charter_revoked: false,
            mandates: [(
                mandate_id,
                MandateStatus {
                    epoch: ExactU128(1),
                    revoked: false,
                },
            )]
            .into(),
            basis: basis.clone(),
            hold: HoldState::Clear,
            reserved_approval: None,
        },
    };
    (
        snapshot,
        ReservationActor {
            actor,
            workload,
            purpose,
            class: ActionClass::Dispatch,
            clock: AggClock::Event,
            basis,
        },
    )
}

fn run(root: &Path) -> Result<Value, CellError> {
    let config = config();
    let clear_obligations = obligations(&config, EnforcementState::NoActiveHold)?;
    let (authority, actor) = authority(&config, &clear_obligations);
    let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
    if !cell.read()?.entries().is_empty() {
        return Err(CasError::ContextMismatch("example requires a fresh resource cell").into());
    }
    drop(cell);
    let steps = [
        (
            "reserve",
            None,
            ReservationOperation::Reserve {
                amounts: amounts(60),
            },
        ),
        (
            "ticket-1",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(20),
            },
        ),
        (
            "ticket-2",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(40),
            },
        ),
        (
            "ticket-2-r2",
            Some("ticket-2"),
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("ticket-2").unwrap(),
                amounts: amounts(35),
            },
        ),
        (
            "discharge",
            Some("reserve"),
            ReservationOperation::Release {
                amounts: amounts(5),
            },
        ),
    ];
    let mut output = Vec::new();
    let mut correction_receipt = None;
    for (event, predecessor, operation) in steps {
        // Reopen before every transition: no in-memory balance survives this loop.
        let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
        let resource = request(&config, event, event, predecessor, operation);
        let req = prepare_authorized_reservation(
            &config,
            &resource,
            &authority.charter,
            &authority.path,
            actor.clone(),
            DecodeBudget::standard(),
        )?;
        let committed = commit_obligation_checked_reservation(
            &mut cell.claim_writer()?,
            &config,
            &req,
            ReservationLimits::default(),
            DecodeBudget::standard(),
            |_| {
                Ok(ObligationAuthoritySnapshot {
                    authority: authority.clone(),
                    obligations: Some(clear_obligations.clone()),
                })
            },
        )?;
        if event == "ticket-2-r2" {
            correction_receipt = Some(committed.result.clone());
        }
        let state = replay_authorized_reservations(
            &config,
            &cell.read()?,
            ReservationLimits::default(),
            DecodeBudget::standard(),
        )?;
        let balance = state
            .resources()
            .balance("stock")
            .ok_or(CasError::Integrity("missing synthetic stock"))?;
        output.push(json!({
            "step": event,
            "disposition": committed.result.disposition,
            "physical": balance.physical.to_string(),
            "reserved": balance.reserved.to_string(),
            "free": balance.free.to_string(),
        }));
    }
    let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
    // A revised assessment blocks a fresh, otherwise affordable 5-st commitment.
    // Keep the independent authority hold clear to exercise evidence evaluation.
    let amended_obligations = obligations(&config, EnforcementState::ActiveHold)?;
    let mut amended = authority.clone();
    amended.current.basis.read_versions.insert(
        ReadSetKey::new(OBLIGATIONS_READ)?,
        amended_obligations.digest().clone(),
    );
    amended.current.basis.hold_epoch = ExactU128(2);
    let mut amended_actor = actor.clone();
    amended_actor.basis = amended.current.basis.clone();
    let new_resource = config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new("held-next-reservation").unwrap(),
                effect: DomainEffectKey::new("synthetic-next-shipment").unwrap(),
                transition: EffectTransitionKey::new("reserve-next-shipment").unwrap(),
                phase: EffectPhase::Reserved,
                predecessor: None,
            },
            PosixNanos(100),
            ReservationOperation::Reserve {
                amounts: amounts(5),
            },
            DecodeBudget::standard(),
        )
        .map_err(|_| CasError::Integrity("invalid synthetic reservation"))?;
    let new_request = prepare_authorized_reservation(
        &config,
        &new_resource,
        &amended.charter,
        &amended.path,
        amended_actor,
        DecodeBudget::standard(),
    )?;
    let mut writer = cell.claim_writer()?;
    let before_denials = cell.read()?.tip().cloned();
    let mut obligation_refusals = Vec::new();
    for evidence in [Some(amended_obligations), None] {
        match commit_obligation_checked_reservation(
            &mut writer,
            &config,
            &new_request,
            ReservationLimits::default(),
            DecodeBudget::standard(),
            |_| {
                Ok(ObligationAuthoritySnapshot {
                    authority: amended.clone(),
                    obligations: evidence,
                })
            },
        ) {
            Err(error) if error.code() == "FQUARRY-REF-305" && error.exit_code() == 7 => {
                obligation_refusals.push(error.code());
            }
            Err(error) => return Err(error),
            Ok(_) => {
                return Err(
                    CasError::Integrity("held or missing obligations were admitted").into(),
                );
            }
        }
    }
    let obligation_denials_preserved_head = cell.read()?.tip() == before_denials.as_ref();
    let retry_resource = request(
        &config,
        "correction-alias",
        "ticket-2-r2",
        Some("ticket-2"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ticket-2").unwrap(),
            amounts: amounts(35),
        },
    );
    let retry = prepare_authorized_reservation(
        &config,
        &retry_resource,
        &authority.charter,
        &authority.path,
        actor.clone(),
        DecodeBudget::standard(),
    )?;
    let mut held = amended;
    held.current.hold = HoldState::Held;
    let alias = commit_obligation_checked_reservation(
        &mut writer,
        &config,
        &retry,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: held.clone(),
                obligations: None,
            })
        },
    )?;
    let exact = commit_obligation_checked_reservation(
        &mut writer,
        &config,
        &retry,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| {
            Ok(ObligationAuthoritySnapshot {
                authority: held.clone(),
                obligations: None,
            })
        },
    )?;
    let status =
        authorized_reservation_status(&cell, &config, &retry, DecodeBudget::standard(), |_| {
            Ok(held)
        })?;
    let mut revoked = authority.clone();
    revoked.current.charter_revoked = true;
    let revoked_receipt = match authorized_reservation_status(
        &cell,
        &config,
        &retry,
        DecodeBudget::standard(),
        |_| Ok(revoked),
    ) {
        Err(error) => error,
        Ok(_) => return Err(CasError::Integrity("revoked receipt access was admitted").into()),
    };
    let final_journal = cell.read()?;
    let final_state = replay_authorized_reservations(
        &config,
        &final_journal,
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )?;
    let balance = final_state
        .resources()
        .balance("stock")
        .ok_or(CasError::Integrity("missing synthetic stock"))?;
    let charter_use = final_state.exposure()
        [&UsageAccount::Charter(authority.charter.fields().id.clone())]
        [&LimitId::new("stock").unwrap()]
        .value();
    if alias.kind != AppendKind::Alias
        || exact.kind != AppendKind::ExactRetry
        || Some(&alias.result) != correction_receipt.as_ref()
        || exact.result != alias.result
        || exact.tip != alias.tip
        || alias.result.disposition != FrameDisposition::Compensated
        || (balance.physical, balance.reserved, balance.free) != (45, 0, 45)
        || charter_use != 55
        || status.as_ref() != Some(&alias.result)
        || revoked_receipt.code() != "FQUARRY-REF-303"
        || !obligation_denials_preserved_head
    {
        return Err(CasError::Integrity("reservation known answer or retry failed").into());
    }
    Ok(json!({
        "schema": "fquarry.example.reservation-round-trip.v3",
        "surface": "standalone-example-not-a-registered-command",
        "scope": "fenced-authority-obligations-and-resources-with-stipulated-inputs",
        "synthetic": true,
        "configuration": config.digest(),
        "obligations": clear_obligations.digest(),
        "unit": "dry-short-ton",
        "opening": "100",
        "steps": output,
        "entries": final_journal.entries().len(),
        "correction_alias_matched": true,
        "exact_retry_unchanged": true,
        "charter_exposure": charter_use.to_string(),
        "held_receipt_readable": true,
        "held_obligation_refusal": obligation_refusals[0],
        "missing_obligation_refusal": obligation_refusals[1],
        "obligation_denials_preserved_head": obligation_denials_preserved_head,
        "revoked_receipt_refusal": revoked_receipt.code(),
        "final": {
            "physical": balance.physical.to_string(),
            "reserved": balance.reserved.to_string(),
            "free": balance.free.to_string(),
        },
    }))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: reservation_round_trip <new-private-directory>");
        return ExitCode::from(2);
    }
    match run(Path::new(&args[0])) {
        Ok(value) => match serde_json::to_vec(&value) {
            Ok(mut bytes) => {
                bytes.push(b'\n');
                if io::stdout().write_all(&bytes).is_ok() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(5)
                }
            }
            Err(_) => ExitCode::from(8),
        },
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(error.exit_code())
        }
    }
}
