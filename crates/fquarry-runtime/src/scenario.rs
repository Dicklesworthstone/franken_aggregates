//! Explicit owner provisioning for an isolated synthetic Sim company.
//!
//! This root is local product state, not a tenant grant or source authentication.
//! It is installed once, before requests, and every request pins its exact digest.
//! The directory and its ancestors must remain under the owner's OS custody.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

use fquarry_core::contract::authority::{
    ActionClass, AuthorityError, AuthorityRef, AuthorityScope, BasisRef, Charter, CharterFields,
    CharterId, CurrentAuthority, GrantTerms, GrantTermsFields, HoldState, LimitId, Mandate,
    MandateFields, MandateId, MandateStatus, Permission, PrincipalId, PurposeId, ReadSetKey,
    WorkloadId,
};
use fquarry_core::contract::obligation::{
    ApplicabilityState, CoverageState, EnforcementState, InstrumentRevisionRef, InstrumentState,
    ObligationAssessment, ObligationCaseId, ObligationContext, ObligationEvidence,
    ObligationEvidenceFields, ObligationKind, ObligationRequirement, ObligationScopeBinding,
    ResolvedObligations,
};
use fquarry_core::ids::{
    ClaimId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, UnitId,
    WitnessRef, WorldRef,
};
use fquarry_core::time::{AggClock, AvailabilityBound};
use fquarry_ledger::authorized_reservation::{
    AuthoritySnapshot, CONFIGURATION_READ, OBLIGATIONS_READ, ReservationActor,
};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase};
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationOperation, ReservationScope, ResourceAmounts, ResourceSpec,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Serialize};

use crate::intake::{INPUT_BUDGET, INPUT_SCHEMA, IntakeRequest, RuntimeError};

pub(crate) const SCENARIO_SCHEMA: &str = "fquarry.synthetic-scenario.v1";
pub(crate) const PRINCIPAL: &str = "synthetic-owner";
pub(crate) const MANDATE: &str = "synthetic-intake-mandate";
const SCENARIO_FILE: &str = "SCENARIO.json";
const SCENARIO_READ: &str = "synthetic-scenario";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ResourceInput {
    id: String,
    unit: UnitId,
    quantum: String,
    opening: ExactU128,
    authority_ceiling: ExactU128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioInput {
    schema: String,
    synthetic: bool,
    world: WorldRef,
    company: EntityId,
    evidence_cut: EvidenceCutId,
    scope: ReservationScope,
    evaluated_at: PosixNanos,
    resources: Vec<ResourceInput>,
    permit_coverage: CoverageState,
    permit_enforcement: EnforcementState,
    mandate_revoked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    economic_scope: Option<crate::economics::EconomicScope>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioDisk {
    schema: String,
    digest: WireDigest,
    scenario: ScenarioInput,
}

pub(crate) struct Scenario {
    input: ScenarioInput,
    pub digest: WireDigest,
    pub config: ReservationConfig,
    pub authority: AuthoritySnapshot,
    pub actor: ReservationActor,
    pub obligations: ResolvedObligations,
}

/// Installed state, with no committed business effect or independent gate claim.
#[derive(Clone, Debug, Serialize)]
pub struct ProvisionedScenario {
    pub schema: String,
    pub synthetic: bool,
    pub world: WorldRef,
    pub evaluated_at: PosixNanos,
    pub scenario_digest: WireDigest,
    pub configuration_digest: WireDigest,
    pub mandate: String,
    pub principal: String,
    /// A synthetic example for the actual opening, never an operating recommendation.
    /// The CLI renders it separately from the provisioning receipt.
    #[serde(skip_serializing)]
    pub next_request: Option<IntakeRequest>,
    #[serde(skip_serializing)]
    pub next_request_unavailable_reason: Option<&'static str>,
}

fn scenario_digest(input: &ScenarioInput) -> Result<WireDigest, RuntimeError> {
    let bytes = to_jcs_bytes(input, INPUT_BUDGET)?;
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.synthetic-scenario.v1\0");
    hash.update(&bytes);
    Ok(WireDigest::parse_hex(hash.finalize().to_hex().as_str())?)
}

impl Scenario {
    fn from_input(input: ScenarioInput) -> Result<Self, RuntimeError> {
        if input.schema != SCENARIO_SCHEMA {
            return Err(RuntimeError::encoding(
                "unsupported synthetic scenario schema",
            ));
        }
        let WorldRef::Sim(run, world) = &input.world else {
            return Err(AuthorityError::WorldEffectDenied.into());
        };
        if !input.synthetic {
            return Err(RuntimeError::denied(
                "only explicitly synthetic scenarios can be provisioned",
            ));
        }
        if !input.scope.interval.contains(input.evaluated_at) {
            return Err(AuthorityError::StaleBasis("scenario time lies outside its scope").into());
        }
        if let Some(scope) = &input.economic_scope {
            scope.validate(&input.company)?;
        }
        let context = JournalContext::new(
            input.company.as_str(),
            run.clone(),
            world.clone(),
            input.evidence_cut.clone(),
        )?;
        let resources = input
            .resources
            .iter()
            .map(|resource| {
                ResourceSpec::new(
                    &resource.id,
                    resource.unit.clone(),
                    &resource.quantum,
                    resource.opening.value(),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let config = ReservationConfig::new(context, input.scope.clone(), resources)?;
        let digest = scenario_digest(&input)?;
        let scope = AuthorityScope::new(input.scope.asset.clone(), input.scope.support.clone())?;
        let obligations = modeled_obligations(&input, &scope)?;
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
            purpose: PurposeId::new("synthetic-operations")?,
            validity: input.scope.interval,
            limits: input
                .resources
                .iter()
                .map(|resource| Ok((LimitId::new(&resource.id)?, resource.authority_ceiling)))
                .collect::<Result<BTreeMap<_, _>, AuthorityError>>()?,
        })?;
        let mandate_id = MandateId::new(MANDATE)?;
        let board = PrincipalId::new("synthetic-board")?;
        let principal = PrincipalId::new(PRINCIPAL)?;
        let workload = WorkloadId::new("synthetic-intake-workload")?;
        let charter = Charter::new(CharterFields {
            id: CharterId::new("synthetic-intake-charter")?,
            root_mandate: mandate_id.clone(),
            accountable: board.clone(),
            company: input.company.clone(),
            world: input.world.clone(),
            epoch: ExactU128(1),
            baseline: AuthorityRef::new("synthetic-opening")?,
            objective: AuthorityRef::new("synthetic-resource-admission")?,
            escalation: AuthorityRef::new("synthetic-owner-review")?,
            terms: terms.clone(),
        })?;
        let mandate = Mandate::new(MandateFields {
            id: mandate_id.clone(),
            charter: charter.fields().id.clone(),
            parent: None,
            issuer: board,
            holder: principal.clone(),
            workload: workload.clone(),
            world: input.world.clone(),
            revocation_epoch: ExactU128(1),
            terms,
        })?;
        let basis = BasisRef {
            evidence_cut: input.evidence_cut.clone(),
            read_versions: [
                (
                    ReadSetKey::new(CONFIGURATION_READ)?,
                    config.digest().clone(),
                ),
                (
                    ReadSetKey::new(OBLIGATIONS_READ)?,
                    obligations.digest().clone(),
                ),
                (ReadSetKey::new(SCENARIO_READ)?, digest.clone()),
            ]
            .into(),
            rule_epoch: ExactU128(1),
            hold_epoch: ExactU128(1),
            plan: None,
            receipt: None,
        };
        let authority = AuthoritySnapshot {
            charter,
            path: vec![mandate],
            current: CurrentAuthority {
                authenticated_actor: principal.clone(),
                authenticated_workload: workload.clone(),
                at: input.evaluated_at,
                company: input.company.clone(),
                world: input.world.clone(),
                scope,
                charter_epoch: ExactU128(1),
                charter_revoked: false,
                mandates: [(
                    mandate_id,
                    MandateStatus {
                        epoch: ExactU128(1),
                        revoked: input.mandate_revoked,
                    },
                )]
                .into(),
                basis: basis.clone(),
                hold: HoldState::Clear,
                reserved_approval: None,
            },
        };
        let actor = ReservationActor {
            actor: principal,
            workload,
            purpose: PurposeId::new("synthetic-operations")?,
            class: ActionClass::Dispatch,
            clock: AggClock::Event,
            basis,
        };
        Ok(Self {
            input,
            digest,
            config,
            authority,
            actor,
            obligations,
        })
    }

    pub fn world(&self) -> &WorldRef {
        &self.input.world
    }
    pub fn evaluated_at(&self) -> PosixNanos {
        self.input.evaluated_at
    }
    pub fn economic_scope(&self) -> Option<&crate::economics::EconomicScope> {
        self.input.economic_scope.as_ref()
    }

    fn provisioned(&self) -> Result<ProvisionedScenario, RuntimeError> {
        let (next_request, next_request_unavailable_reason) = self.next_request()?;
        Ok(ProvisionedScenario {
            schema: "fquarry.provisioned-scenario.v1".into(),
            synthetic: true,
            world: self.input.world.clone(),
            evaluated_at: self.input.evaluated_at,
            scenario_digest: self.digest.clone(),
            configuration_digest: self.config.digest().clone(),
            mandate: MANDATE.into(),
            principal: PRINCIPAL.into(),
            next_request,
            next_request_unavailable_reason,
        })
    }

    fn next_request(&self) -> Result<(Option<IntakeRequest>, Option<&'static str>), RuntimeError> {
        if self.input.mandate_revoked {
            return Ok((None, Some("the provisioned modeled mandate is revoked")));
        }
        let obligations = self.obligations.evaluate(&ObligationContext {
            company: self.input.company.clone(),
            world: self.input.world.clone(),
            scope: self.authority.current.scope.clone(),
            evidence_cut: self.input.evidence_cut.clone(),
            at: self.input.evaluated_at,
            interval: self.input.scope.interval,
        })?;
        if obligations.hold() != HoldState::Clear {
            return Ok((
                None,
                Some("the provisioned modeled obligations do not admit a reservation"),
            ));
        }
        // These are proposed example amounts, not clamped requests or inferred
        // physical quantities. Preserve the published sample only for its exact
        // named quanta; other definitions use at most one supplied quantum.
        let amounts: ResourceAmounts = self
            .input
            .resources
            .iter()
            .map(|resource| {
                let sample = match (
                    resource.id.as_str(),
                    resource.unit.as_str(),
                    resource.quantum.as_str(),
                ) {
                    ("stock", "dry-short-ton", "one-dry-short-ton") => 60,
                    ("slots", "minute", "one-loading-minute") => 45,
                    ("headroom", "cubic-metre", "one-cubic-metre") => 8,
                    _ => 1,
                };
                let available = resource
                    .opening
                    .value()
                    .min(resource.authority_ceiling.value());
                (resource.id.clone(), ExactU128(available.min(sample)))
            })
            .collect();
        if amounts.values().all(|value| value.value() == 0) {
            return Ok((
                None,
                Some("no resource has both a positive opening and authority capacity"),
            ));
        }
        Ok((
            Some(IntakeRequest {
                schema: INPUT_SCHEMA.into(),
                synthetic: true,
                world: self.input.world.clone(),
                scenario_digest: self.digest.clone(),
                identity: EffectIdentity {
                    occurrence: OccurrenceId::new("reserve-1")?,
                    effect: DomainEffectKey::new("shipment-1")?,
                    transition: EffectTransitionKey::new("reserve-1")?,
                    phase: EffectPhase::Reserved,
                    predecessor: None,
                },
                at: self.input.evaluated_at,
                operation: ReservationOperation::Reserve { amounts },
                economics: Vec::new(),
            }),
            None,
        ))
    }
}

fn modeled_obligations(
    input: &ScenarioInput,
    scope: &AuthorityScope,
) -> Result<ResolvedObligations, RuntimeError> {
    // These are stipulated scenario premises, never an asserted real permit or time witness.
    let witnessed = || -> Result<AvailabilityBound, RuntimeError> {
        Ok(AvailabilityBound::Witnessed {
            at: input.evaluated_at,
            witness: WitnessRef::new("synthetic-scenario-clock")?,
        })
    };
    let case = ObligationCaseId::new("synthetic-permit-coverage")?;
    let instrument = InstrumentRevisionRef::new("synthetic-permit-v1")?;
    let evidence = ObligationEvidence::new(ObligationEvidenceFields {
        company: input.company.clone(),
        world: input.world.clone(),
        evidence_cut: input.evidence_cut.clone(),
        known_at: witnessed()?,
        scopes: vec![ObligationScopeBinding {
            scope: scope.clone(),
            operator: input.company.clone(),
            site: input.scope.asset.clone(),
            validity: input.scope.interval,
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
            scope: scope.clone(),
            operator: input.company.clone(),
            site: input.scope.asset.clone(),
            kind: ObligationKind::PermitCoverage,
            validity: input.scope.interval,
            observed_at: input.evaluated_at,
            first_available: witnessed()?,
            applicability: ApplicabilityState::Applicable,
            instrument_state: InstrumentState::Effective,
            coverage: input.permit_coverage,
            enforcement: input.permit_enforcement,
            evidence: [ClaimId::new("synthetic-scenario-premise")?].into(),
            reviewer: Some(PrincipalId::new(PRINCIPAL)?),
        }],
    })?;
    let digest = evidence.digest()?;
    Ok(evidence.resolve(&digest)?)
}

pub(crate) fn validate_root(root: &Path) -> Result<(), RuntimeError> {
    if !root.is_absolute()
        || root
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return Err(RuntimeError::usage(
            "the scenario root must be an absolute local path without parent traversal",
        ));
    }
    Ok(())
}

fn require_regular(path: &Path) -> Result<(), RuntimeError> {
    if !fs::symlink_metadata(path)
        .map_err(|_| RuntimeError::io("read scenario metadata"))?
        .file_type()
        .is_file()
    {
        return Err(RuntimeError::integrity(
            "scenario control is not a regular file",
        ));
    }
    Ok(())
}

pub(crate) fn load(root: &Path) -> Result<Scenario, RuntimeError> {
    validate_root(root)?;
    if !fs::symlink_metadata(root)
        .map_err(|_| RuntimeError::io("open scenario root"))?
        .file_type()
        .is_dir()
    {
        return Err(RuntimeError::integrity("scenario root is not a directory"));
    }
    let path = root.join(SCENARIO_FILE);
    require_regular(&path)?;
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| RuntimeError::io("open scenario control"))?
        .take(INPUT_BUDGET.max_encoded_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| RuntimeError::io("read scenario control"))?;
    let (disk, canonical): (ScenarioDisk, _) = from_strict_json(&bytes, INPUT_BUDGET)?;
    if disk.schema != "fquarry.synthetic-scenario-root.v1"
        || canonical != bytes
        || to_jcs_bytes(&disk, INPUT_BUDGET)? != bytes
    {
        return Err(RuntimeError::integrity("invalid scenario control encoding"));
    }
    let scenario = Scenario::from_input(disk.scenario)?;
    if scenario.digest != disk.digest {
        return Err(RuntimeError::integrity("scenario control digest mismatch"));
    }
    Ok(scenario)
}

/// Provision only a new root. Failure can leave an incomplete directory, which
/// is never silently reused or reset. No business transition occurs here.
pub fn provision_synthetic(root: &Path, bytes: &[u8]) -> Result<ProvisionedScenario, RuntimeError> {
    validate_root(root)?;
    let (input, _): (ScenarioInput, _) = from_strict_json(bytes, INPUT_BUDGET)?;
    let scenario = Scenario::from_input(input)?;
    let provisioned = scenario.provisioned()?;
    let disk = ScenarioDisk {
        schema: "fquarry.synthetic-scenario-root.v1".into(),
        digest: scenario.digest.clone(),
        scenario: scenario.input.clone(),
    };
    let encoded = to_jcs_bytes(&disk, INPUT_BUDGET)?;
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(root).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            RuntimeError::conflict("scenario initialization requires a new directory")
        } else {
            RuntimeError::io("create scenario root")
        }
    })?;
    let _cell = Cell::open(
        root.join("cell"),
        scenario.config.context().clone(),
        JournalLimits::default(),
    )?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(root.join(SCENARIO_FILE))
        .map_err(|_| RuntimeError::io("create scenario control"))?;
    file.write_all(&encoded)
        .map_err(|_| RuntimeError::io("write scenario control"))?;
    file.sync_all()
        .map_err(|_| RuntimeError::io("sync scenario control"))?;
    File::open(root)
        .and_then(|dir| dir.sync_all())
        .map_err(|_| RuntimeError::io("sync scenario root"))?;
    if let Some(parent) = root.parent() {
        File::open(parent)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| RuntimeError::io("sync scenario parent"))?;
    }
    Ok(provisioned)
}
