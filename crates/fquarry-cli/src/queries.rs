//! Read-only projections of explicit synthetic inputs and existing Sim journals.
//!
//! Local input references establish no source authentication, licence, grant or
//! independent completeness. Private claim metadata is withheld under the core
//! projection rules. Journal reads never initialize, recover or append a cell.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use fquarry_core::contract::evidence_value::{
    EvidenceValueError, FiniteEvidenceStudy, evaluate_finite_evidence,
};
use fquarry_core::contract::uncertainty::{
    DecisionClaim, JointWorldId, LatentId, StructuralVariantId, UncertaintyError,
    UncertaintyRequirements, UncertaintySpec,
};
use fquarry_core::contract::{
    AbsenceClass, AbsenceRecord, ClaimError, ClaimScope, KnowledgeState, MissingValue,
    PopulationManifest, QuantityClaim, SearchRecord, SourceEvidence, SourceRecordId, SumRecipe,
    ValueState, aggregate_quantities,
};
use fquarry_core::ids::{ClaimId, EvidenceCutId, SimRunId, SimWorldId, SupportId, UnitId};
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut};
use fquarry_core::units::Qty;
use fquarry_ledger::CasError;
use fquarry_ledger::authorized_reservation::replay_authorized_reservations;
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::import::{ImportSource, ImportState, read_imported_cut};
use fquarry_ledger::journal::{JournalContext, JournalError, JournalLimits, JournalTip};
use fquarry_ledger::read_cut::{
    CutSelector, FreshnessLimits, ReadCutRequest, ReadPurpose, ReadSnapshot,
};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationError, ReservationLimits, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::replay_reservations;
use fquarry_ledger::witness::{JournalReplayBundle, ReplayBinding};
use fquarry_runtime::intake::{self, LedgerReadSelector};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::envelope::{DegradeReason, EvidenceCutView};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::{WireDigest, WireError, WorldRef};
use serde::Deserialize;
use serde_json::{Value, json};

pub const QUERY_BUDGET: DecodeBudget = DecodeBudget::new(512 * 1024, 512 * 1024, 32, 8192);

#[derive(Debug)]
pub struct QueryOutput {
    pub data: Value,
    pub world: WorldRef,
    pub synthetic: bool,
    pub as_of: Option<EvidenceCutView>,
    pub warnings: Vec<DegradeReason>,
}

#[derive(Debug)]
pub struct QueryError {
    pub code: &'static str,
    pub exit: u8,
    pub message: String,
}

impl QueryError {
    fn new(code: &'static str, exit: u8, message: impl Into<String>) -> Self {
        Self {
            code,
            exit,
            message: message.into(),
        }
    }
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for QueryError {}

impl From<WireError> for QueryError {
    fn from(_: WireError) -> Self {
        Self::new(
            "FQUARRY-REF-491",
            8,
            "invalid or over-budget query encoding",
        )
    }
}

macro_rules! query_error_from {
    ($($ty:ty),+ $(,)?) => { $(
        impl From<$ty> for QueryError {
            fn from(error: $ty) -> Self {
                Self::new(error.code(), error.exit_code(), error.to_string())
            }
        }
    )+ };
}
query_error_from!(
    ClaimError,
    UncertaintyError,
    EvidenceValueError,
    CasError,
    JournalError,
    ReservationError
);

impl From<CellError> for QueryError {
    fn from(error: CellError) -> Self {
        if matches!(error, CellError::OutcomeUnknown { .. }) {
            // The read performed no write. Do not invent a new occurrence for
            // an existing cell whose recovery has not yet resolved its head.
            Self::new(
                "FQUARRY-REF-238",
                4,
                "cell recovery is required before a read cut is available",
            )
        } else {
            Self::new(error.code(), error.exit_code(), error.to_string())
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaimQuery {
    schema: String,
    synthetic: bool,
    cut: EvidenceCut,
    claims: Vec<ClaimInput>,
    recipe: Option<SumRecipe>,
    decision: Option<DecisionInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionInput {
    root: UncertaintySpec,
    expected_root: WireDigest,
    requirements: DecisionRequirementsInput,
    sources: Vec<ClaimInput>,
    threshold: Qty,
    evidence_study: Option<EvidenceStudyInput>,
}

/// The declared study is tied to the same finite uncertainty root and cut. Its
/// diagnostic, monetary and legal premises remain caller-supplied synthetic data.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EvidenceStudyInput {
    expected_root: WireDigest,
    evidence: SourceEvidence,
    study: FiniteEvidenceStudy,
}

/// Consumer declarations are supplied separately from the proposed root. Local
/// input does not authenticate them or admit them for a non-synthetic decision.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionRequirementsInput {
    scope: ClaimScope,
    material_bindings: BTreeMap<ClaimId, BTreeSet<LatentId>>,
    variants: BTreeSet<StructuralVariantId>,
    probability_law: Option<SourceRecordId>,
    evidence: SourceEvidence,
    zero_sensitivity_proofs: BTreeSet<SourceRecordId>,
}

impl From<DecisionRequirementsInput> for UncertaintyRequirements {
    fn from(input: DecisionRequirementsInput) -> Self {
        Self {
            scope: input.scope,
            material_bindings: input.material_bindings,
            variants: input.variants,
            probability_law: input.probability_law,
            evidence: input.evidence,
            zero_sensitivity_proofs: input.zero_sensitivity_proofs,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClaimInput {
    scope: ClaimScope,
    evidence: SourceEvidence,
    value: ClaimValue,
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum ClaimValue {
    Numeric {
        quantity: Qty,
        population: PopulationManifest,
        expected_population: WireDigest,
        state: ValueState,
    },
    Missing {
        state: MissingInput,
    },
    Absent {
        absence: AbsenceInput,
    },
}

#[derive(Deserialize)]
enum MissingInput {
    Unknown,
    NotObservable,
    Conflicted,
    Stale,
    Suppressed,
    NotApplicable,
    Indeterminate,
}

impl From<MissingInput> for MissingValue {
    fn from(value: MissingInput) -> Self {
        match value {
            MissingInput::Unknown => Self::Unknown,
            MissingInput::NotObservable => Self::NotObservable,
            MissingInput::Conflicted => Self::Conflicted,
            MissingInput::Stale => Self::Stale,
            MissingInput::Suppressed => Self::Suppressed,
            MissingInput::NotApplicable => Self::NotApplicable,
            MissingInput::Indeterminate => Self::Indeterminate,
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum AbsenceInput {
    Uninformative {
        class: AbsenceClass,
    },
    SensitiveSearch {
        search: Box<SearchRecord>,
        expected_search: WireDigest,
    },
    BelowThreshold {
        lower: Qty,
        upper: Qty,
        threshold: SourceRecordId,
    },
}

impl ClaimInput {
    fn is_hidden(&self) -> bool {
        !self.evidence.restrictions.is_empty()
            || matches!(
                &self.value,
                ClaimValue::Missing {
                    state: MissingInput::Suppressed,
                }
            )
    }

    fn resolve(self) -> Result<QuantityClaim, QueryError> {
        match self.value {
            ClaimValue::Numeric {
                quantity,
                population,
                expected_population,
                state,
            } => Ok(QuantityClaim::numeric(
                self.scope,
                quantity,
                population.resolve(&expected_population)?,
                self.evidence,
                state,
            )?),
            ClaimValue::Missing { state } => Ok(QuantityClaim::without_value(
                self.scope,
                state.into(),
                self.evidence,
            )?),
            ClaimValue::Absent { absence } => {
                let record = match absence {
                    AbsenceInput::Uninformative { class } => {
                        AbsenceRecord::uninformative(self.scope.clone(), class)?
                    }
                    AbsenceInput::SensitiveSearch {
                        search,
                        expected_search,
                    } => AbsenceRecord::sensitive_nondetection(
                        self.scope.clone(),
                        (*search).resolve(&expected_search)?,
                    )?,
                    AbsenceInput::BelowThreshold {
                        lower,
                        upper,
                        threshold,
                    } => {
                        AbsenceRecord::below_threshold(self.scope.clone(), lower, upper, threshold)?
                    }
                };
                Ok(QuantityClaim::without_value(
                    self.scope,
                    MissingValue::absence(record),
                    self.evidence,
                )?)
            }
        }
    }
}

fn redacted_claim_query() -> QueryOutput {
    QueryOutput {
        data: json!({"state": "Redacted"}),
        world: WorldRef::Sim,
        synthetic: true,
        as_of: None,
        warnings: vec![],
    }
}

/// Project existing core claim operations. Supplied witness references remain
/// declared synthetic inputs, not authenticated public or tenant evidence.
pub fn query_claim(route: &str, input: &[u8]) -> Result<QueryOutput, QueryError> {
    query_claim_with_options(route, input, false)
}

/// Project existing core claim operations with explicit `--show-flip` handling
/// (§8.6, BD-024.02).
pub fn query_claim_with_options(
    route: &str,
    input: &[u8],
    show_flip: bool,
) -> Result<QueryOutput, QueryError> {
    if !matches!(
        route,
        "claim show" | "claim explain" | "claim why" | "claim trace" | "claim absence"
    ) {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "unknown claim read route",
        ));
    }
    let (query, _): (ClaimQuery, _) = from_strict_json(input, QUERY_BUDGET)?;
    if query.schema != "fquarry.claim-query.v1" {
        return Err(QueryError::new(
            "FQUARRY-REF-491",
            8,
            "unsupported claim query schema",
        ));
    }
    if !query.synthetic
        || !matches!(
            query.cut.fields().world,
            fquarry_core::ids::WorldRef::Sim(..)
        )
    {
        return Err(QueryError::new(
            "FQUARRY-REF-307",
            7,
            "this local claim input route admits synthetic Sim input only",
        ));
    }
    // Inspect every declared restriction before resolving any witness, scope or
    // numerical error. A cancelled or otherwise inactive component still holds
    // its restrictions, and this route accepts no caller-supplied grants.
    if query.claims.iter().any(ClaimInput::is_hidden)
        || query.decision.as_ref().is_some_and(|decision| {
            !decision.root.evidence.restrictions.is_empty()
                || !decision.requirements.evidence.restrictions.is_empty()
                || decision.sources.iter().any(ClaimInput::is_hidden)
                || decision
                    .evidence_study
                    .as_ref()
                    .is_some_and(|study| !study.evidence.restrictions.is_empty())
        })
    {
        return Ok(redacted_claim_query());
    }
    if query
        .claims
        .iter()
        .any(|claim| !matches!(claim.scope.world, fquarry_core::ids::WorldRef::Sim(..)))
        || query.decision.as_ref().is_some_and(|decision| {
            !matches!(
                decision.root.scope.world,
                fquarry_core::ids::WorldRef::Sim(..)
            ) || !matches!(
                decision.requirements.scope.world,
                fquarry_core::ids::WorldRef::Sim(..)
            ) || decision
                .sources
                .iter()
                .any(|claim| !matches!(claim.scope.world, fquarry_core::ids::WorldRef::Sim(..)))
        })
    {
        return Err(QueryError::new(
            "FQUARRY-REF-307",
            7,
            "this local claim input route admits synthetic Sim input only",
        ));
    }
    let decision_source_count = query
        .decision
        .as_ref()
        .map_or(0, |input| input.sources.len());
    if query.claims.is_empty() || query.claims.len() + decision_source_count > 128 {
        return Err(QueryError::new(
            "FQUARRY-REF-236",
            8,
            "claim input count, including decision sources, must be between 1 and 128",
        ));
    }
    let mut sources: Vec<_> = query
        .claims
        .iter()
        .map(|claim| claim.evidence.record.clone())
        .collect();
    let claims: Vec<_> = query
        .claims
        .into_iter()
        .map(ClaimInput::resolve)
        .collect::<Result<_, _>>()?;
    let grants = BTreeSet::new();
    for claim in &claims {
        let projection = claim.project_at_cut(claim.scope(), &query.cut, &grants)?;
        if projection.state == KnowledgeState::Redacted {
            return Ok(redacted_claim_query());
        }
    }
    let combined = match &query.recipe {
        Some(recipe) => aggregate_quantities(recipe, &claims.iter().collect::<Vec<_>>())?,
        None if claims.len() == 1 => claims[0].clone(),
        None => {
            return Err(QueryError::new(
                "FQUARRY-REF-492",
                2,
                "a query with multiple claims requires an explicit sum recipe",
            ));
        }
    };
    let mut projection = combined.project_at_cut(combined.scope(), &query.cut, &grants)?;
    let mut parents: Vec<_> = claims.iter().map(|claim| claim.id().clone()).collect();
    let mut evidence_view = None;
    let decision_view = if let Some(input) = query.decision {
        sources.extend(
            input
                .sources
                .iter()
                .map(|claim| claim.evidence.record.clone()),
        );
        sources.push(input.requirements.evidence.record.clone());
        let components: Vec<_> = input
            .sources
            .into_iter()
            .map(ClaimInput::resolve)
            .collect::<Result<_, _>>()?;
        let component_projections: Vec<_> = components
            .iter()
            .map(|claim| claim.project_at_cut(claim.scope(), &query.cut, &grants))
            .collect::<Result<_, _>>()?;
        if component_projections
            .iter()
            .any(|item| item.state == KnowledgeState::Redacted)
        {
            return Ok(redacted_claim_query());
        }
        parents.extend(components.iter().map(|claim| claim.id().clone()));
        let requirements = UncertaintyRequirements::from(input.requirements);
        let held_assumptions = if show_flip {
            json!([{
                "coverage": "ConditionalOnDeclaredWorlds",
                "scope": requirements.scope,
                "uncertainty_root": input.expected_root,
                "anchor_world": input.root.anchor,
                "source_claims": component_projections,
                "material_bindings": requirements.material_bindings,
                "structural_variants": requirements.variants,
                "components": input.root.components,
                "intercept": input.root.intercept,
                "coefficients": input.root.coefficients,
                "joint_worlds": input.root.worlds,
                "probability_law": requirements.probability_law,
                "residual": input.root.residual,
                "zero_sensitivity_proofs": requirements.zero_sensitivity_proofs,
                "model_evidence": requirements.evidence,
            }])
        } else {
            Value::Null
        };
        let declared_worlds: BTreeSet<JointWorldId> = input
            .root
            .worlds
            .iter()
            .map(|world| world.id.clone())
            .collect();
        let root = input.root.resolve(
            &input.expected_root,
            &requirements,
            &components.iter().collect::<Vec<_>>(),
        )?;
        let decision = DecisionClaim::admit(&combined, &[root])?.project_at_cut(
            combined.scope(),
            &query.cut,
            &grants,
            input.threshold,
        )?;
        if decision.state == KnowledgeState::Redacted {
            return Ok(redacted_claim_query());
        }
        projection = decision.claim.clone().ok_or_else(|| {
            QueryError::new(
                "FQUARRY-REF-202",
                3,
                "decision projection has no visible target claim",
            )
        })?;
        if let Some(study_input) = input.evidence_study {
            if study_input.expected_root != input.expected_root {
                return Err(QueryError::new(
                    "FQUARRY-REF-234",
                    8,
                    "evidence study uncertainty root differs",
                ));
            }
            let study_worlds: BTreeSet<_> = study_input
                .study
                .states
                .iter()
                .map(|state| state.world.clone())
                .collect();
            if study_worlds != declared_worlds
                || study_worlds.len() != study_input.study.states.len()
                || study_input.study.decision_at != query.cut.fields().valid_at
            {
                return Err(QueryError::new(
                    "FQUARRY-REF-202",
                    3,
                    "evidence study must preserve the complete decision world roster and instant",
                ));
            }
            study_input.evidence.check_calibration()?;
            let evaluation = evaluate_finite_evidence(&study_input.study)?;
            sources.push(study_input.evidence.record.clone());
            evidence_view = Some(json!({
                "status": if decision.state == KnowledgeState::Indeterminate {
                    "Indeterminate"
                } else {
                    "ConditionalOnDeclaredWorlds"
                },
                "selection_admission": "DescriptiveOnly",
                "recommendation_withheld": true,
                "uncertainty_root": input.expected_root,
                "model_evidence": study_input.evidence,
                "evaluation": evaluation,
                "held_assumptions": if show_flip {
                    json!(study_input.study)
                } else {
                    Value::Null
                },
            }));
        }
        Some((decision, held_assumptions))
    } else {
        None
    };
    let mut data = json!({
        "schema": "fquarry.claim-read.v1", "projection": projection,
        "scope": combined.scope(), "evidence_cut": query.cut,
        "input_assurance": "CallerSuppliedSyntheticInput",
        "independent_verification": false,
    });
    if let Some((decision, _)) = &decision_view {
        data["uncertainty"] = json!(decision.uncertainty);
    }
    if let Some(evidence) = evidence_view {
        data["evidence_value"] = evidence;
    }
    if matches!(route, "claim explain" | "claim why" | "claim trace") {
        data["source_records"] = json!(sources);
        data["parents"] = json!(parents);
        data["ancestry"] = match &decision_view {
            Some((decision, _)) => json!(decision.ancestry),
            None => json!(combined.ancestry()),
        };
        data["recipe"] = json!(query.recipe);
    }
    if matches!(route, "claim explain" | "claim why") {
        data["flip_analysis"] = match (&decision_view, show_flip) {
            (Some((decision, held_assumptions)), true) => json!({
                "requested": true,
                "status": "Available",
                "visible_decision_boundary": decision.comparison,
                "derived_flip_margin": null,
                "held_assumptions": held_assumptions,
            }),
            (Some(_), false) => json!({
                "status": "NotRequested",
                "reason": "use --show-flip to view the supplied finite decision model",
            }),
            (None, true) => json!({
                "requested": true,
                "status": "Unavailable",
                "reason": "no decision model was supplied",
                "visible_decision_boundary": null,
                "held_assumptions": [],
            }),
            (None, false) => {
                json!({"status": "Unavailable", "reason": "no decision model was supplied"})
            }
        };
    }
    let fields = query.cut.fields();
    let completeness = match fields.completeness {
        CutCompleteness::Verified { .. } => "CallerSuppliedVerified",
        CutCompleteness::Partial { .. } => "Partial",
        CutCompleteness::Unknown => "Unknown",
    };
    Ok(QueryOutput {
        data,
        world: WorldRef::Sim,
        synthetic: true,
        as_of: Some(EvidenceCutView {
            cut_id: Some(query.cut.id().as_str().to_owned()),
            committed_head: Some(fields.recorded_head.as_str().to_owned()),
            valid_at: Some(fields.valid_at),
            known_at: fields.known_at.instant().ok(),
            freshness_lag_ms: None,
            completeness: completeness.to_owned(),
        }),
        warnings: vec![],
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TipInput {
    digest: WireDigest,
    sequence: ExactU128,
}

impl TipInput {
    fn resolve(&self) -> Result<JournalTip, QueryError> {
        let sequence = u64::try_from(self.sequence.value()).map_err(|_| {
            QueryError::new(
                "FQUARRY-REF-236",
                8,
                "journal sequence exceeds replay range",
            )
        })?;
        Ok(JournalTip::new(self.digest.clone(), sequence))
    }
}

fn required_tip<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<TipInput>, D::Error> {
    Option::<TipInput>::deserialize(deserializer)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LedgerQuery {
    schema: String,
    synthetic: bool,
    store: PathBuf,
    cell: String,
    run: SimRunId,
    world: SimWorldId,
    cut: EvidenceCutId,
    // Omission is not an implicit genesis; callers must explicitly supply null.
    #[serde(deserialize_with = "required_tip")]
    expected_tip: Option<TipInput>,
    reservation: Option<ReservationInput>,
    /// Optional explicit metadata for a portable, independently verifiable export.
    /// A caller's metadata is not itself a build or determinism admission.
    export: Option<ReplayBinding>,
    imports: Option<ImportsInput>,
}

/// What a decision asks of imported evidence. The caller answers for the roster, the time and the limits.
/// Without this input no support is required, and no read is good for a current decision.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportsInput {
    sources: Vec<ImportSource>,
    evaluated_at: AvailabilityBound,
    /// `null`: the support is needed, and its limits are unknown.
    required: BTreeMap<SupportId, Option<LimitsInput>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitsInput {
    max_age_ns: ExactU128,
    max_processing_lag_ns: ExactU128,
}

impl ImportsInput {
    fn required(&self) -> BTreeMap<SupportId, Option<FreshnessLimits>> {
        let limits = |own: &LimitsInput| FreshnessLimits {
            max_age_ns: own.max_age_ns.value(),
            max_processing_lag_ns: own.max_processing_lag_ns.value(),
        };
        let supports = self.required.iter();
        supports
            .map(|(support, own)| (support.clone(), own.as_ref().map(limits)))
            .collect()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReservationInput {
    scope: ReservationScope,
    resources: Vec<ResourceInput>,
    expected_configuration: WireDigest,
    authorized: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResourceInput {
    id: String,
    unit: UnitId,
    quantum: String,
    opening: ExactU128,
}

impl ReservationInput {
    fn resolve(&self, context: &JournalContext) -> Result<ReservationConfig, QueryError> {
        let resources = self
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
        let config = ReservationConfig::new(context.clone(), self.scope.clone(), resources)?;
        if config.digest() != &self.expected_configuration {
            return Err(QueryError::new(
                "FQUARRY-REF-232",
                8,
                "reservation configuration digest mismatch",
            ));
        }
        Ok(config)
    }
}

fn tip_json(tip: Option<&JournalTip>) -> Value {
    tip.map_or(Value::Null, |tip| {
        json!({
            "digest": tip.digest(), "sequence": ExactU128(u128::from(tip.sequence())),
        })
    })
}

/// Read a real existing company cell at its explicitly selected committed tip.
/// Verification checks integrity and effect identity, not independent completeness.
/// Replay can also fold a bound resource configuration through its actual reducer.
pub fn query_ledger(
    route: &str,
    input: &[u8],
    require_current: bool,
    historical: bool,
) -> Result<QueryOutput, QueryError> {
    if !matches!(
        route,
        "ledger show" | "ledger trace" | "ledger verify" | "ledger replay"
    ) {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "unknown ledger read route",
        ));
    }
    if require_current && historical {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "historical and current-decision reads are exclusive",
        ));
    }
    let (query, _): (LedgerQuery, _) = from_strict_json(input, QUERY_BUDGET)?;
    if query.schema != "fquarry.ledger-query.v1" {
        return Err(QueryError::new(
            "FQUARRY-REF-491",
            8,
            "unsupported ledger query schema",
        ));
    }
    if !query.synthetic {
        return Err(QueryError::new(
            "FQUARRY-REF-307",
            7,
            "local ledger projection requires synthetic Sim scope",
        ));
    }
    if query.export.is_some() && route != "ledger replay" {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "journal export is available only through ledger replay",
        ));
    }
    if !query.store.is_absolute() {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "ledger store must be an explicit absolute local path",
        ));
    }
    let context = JournalContext::new(&query.cell, query.run, query.world, query.cut)?;
    let expected = query
        .expected_tip
        .as_ref()
        .map(TipInput::resolve)
        .transpose()?;
    let cell = Cell::open_existing(&query.store, context.clone(), JournalLimits::default())?;
    let mut request = ReadCutRequest {
        selector: if historical {
            CutSelector::At(expected.clone())
        } else {
            CutSelector::Active
        },
        purpose: if historical {
            ReadPurpose::Historical
        } else {
            ReadPurpose::CurrentDecision
        },
        required: BTreeMap::new(),
        evaluated_at: AvailabilityBound::Unknown,
    };
    let (snapshot, imported) = match &query.imports {
        None => (cell.read_cut(&request, None)?, None),
        Some(own) => {
            request.required = own.required();
            request.evaluated_at = own.evaluated_at.clone();
            let (snapshot, state) = read_imported_cut(&cell, &own.sources, &request)?;
            (snapshot, Some(state))
        }
    };
    let journal = snapshot.journal();
    if !historical && journal.tip() != expected.as_ref() {
        return Err(QueryError::new(
            "FQUARRY-REF-231",
            6,
            "active head differs from the explicitly selected tip",
        ));
    }
    let reservation = query
        .reservation
        .as_ref()
        .filter(|_| route == "ledger replay")
        .map(|input| -> Result<_, QueryError> { Ok((input.resolve(&context)?, input.authorized)) })
        .transpose()?;
    let mut output = project_ledger(
        route,
        &snapshot,
        expected.as_ref(),
        require_current,
        reservation
            .as_ref()
            .map(|(config, authorized)| (config, *authorized)),
        query.export.as_ref(),
    )?;
    if let Some(state) = &imported {
        project_imports(&mut output, &snapshot, state, require_current);
    }
    Ok(output)
}

/// How many gaps and how many disputed numbers of one source an answer lists. The counts are exact.
const LISTED: usize = 32;

/// Add what the imports up to the served head hold, and what follows from it for the decision.
fn project_imports(
    output: &mut QueryOutput,
    snapshot: &ReadSnapshot,
    state: &ImportState,
    require_current: bool,
) {
    let count = |number: usize| ExactU128(number as u128);
    let supports = snapshot.evidence().supports().iter().map(|(id, own)| {
        let seen = own.observation.as_ref();
        let limits = own.limits.map(|limits| {
            json!({
                "max_age_ns": ExactU128(limits.max_age_ns),
                "max_processing_lag_ns": ExactU128(limits.max_processing_lag_ns),
            })
        });
        let value = json!({
            "observed_through": seen.map(|own| &own.observed_through),
            "available_at": seen.map(|own| &own.available_at),
            "admitted_at": seen.map(|own| &own.admitted_at),
            "completeness": seen.map(|own| &own.completeness),
            "age_ns": own.age_ns.map(ExactU128),
            "processing_lag_ns": own.processing_lag_ns.map(ExactU128),
            "limits": limits,
            "degradation": own.degradation.map(|reason| format!("{reason:?}")),
        });
        (id.to_string(), value)
    });
    output.data["read_evidence"]["supports"] = Value::Object(supports.collect());
    let sources = state.sources().iter().map(|(id, own)| {
        let (gaps, disputed) = (own.gaps(), own.open_conflicts());
        let ends = |gap: &(u128, u128)| [ExactU128(gap.0), ExactU128(gap.1)];
        let value = json!({
            "support": own.support(),
            "events": count(own.events().count()),
            "corrections": count(own.corrections().count()),
            "high_water": own.high_water().map(ExactU128),
            "missing": ExactU128(own.missing()),
            "gaps": count(gaps.len()),
            "first_gaps": gaps.iter().take(LISTED).map(ends).collect::<Vec<_>>(),
            "open_conflicts": count(disputed.len()),
            "first_open_conflicts":
                disputed.iter().take(LISTED).copied().map(ExactU128).collect::<Vec<_>>(),
            "resume_at": ExactU128(own.resume_at()),
        });
        (id.to_string(), value)
    });
    output.data["imports"] = Value::Object(sources.collect());
    if !require_current {
        return;
    }
    match snapshot.evidence().require_current() {
        Ok(()) => output.data["current_decision_admission"] = json!("Eligible"),
        Err(refused) => {
            let refusals = output.warnings.iter_mut();
            for warning in refusals.filter(|own| own.code == refused.code()) {
                warning.summary = format!(
                    "the imported evidence is no basis for a current decision: {:?}",
                    refused.0
                );
            }
        }
    }
}

/// Resolve a real stored head or original occurrence using the installed
/// synthetic scenario, without accepting caller-supplied openings or authority.
pub fn query_stored_ledger(
    route: &str,
    root: &Path,
    selector: &LedgerReadSelector,
    require_current: bool,
    historical: bool,
    export: Option<&ReplayBinding>,
) -> Result<QueryOutput, QueryError> {
    if !matches!(
        route,
        "ledger show" | "ledger trace" | "ledger verify" | "ledger replay"
    ) || (require_current && historical)
        || (export.is_some() && route != "ledger replay")
    {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "invalid ledger read request",
        ));
    }
    if !root.is_absolute() {
        return Err(QueryError::new(
            "FQUARRY-REF-492",
            2,
            "--cell must be an explicit absolute local path",
        ));
    }
    // An explicitly named cut or replay is historical unless the caller asks
    // to qualify it for a current decision. No source-freshness proof is inferred.
    let historical = historical
        || (!require_current
            && (route == "ledger replay" || !matches!(selector, LedgerReadSelector::Active)));
    let read = intake::read_ledger(
        root,
        selector,
        if historical {
            ReadPurpose::Historical
        } else {
            ReadPurpose::CurrentDecision
        },
    )
    .map_err(|error| QueryError::new(error.code(), error.exit_code(), error.to_string()))?;
    let mut output = project_ledger(
        route,
        &read.snapshot,
        read.snapshot.journal().tip(),
        require_current,
        Some((&read.configuration, true)),
        export,
    )?;
    output.data["input_resolution"] = json!("OwnerProvisionedSyntheticScenario");
    output.data["scenario_digest"] = json!(read.scenario_digest);
    output.data["resource_configuration_digest"] = json!(read.configuration.digest());
    output.data["current_receipt_authority_checked"] = json!(true);
    output.data["source_authentication"] = json!("StipulatedSynthetic");
    output.data["read_purpose"] = json!(if historical {
        "Historical"
    } else {
        "CurrentDecision"
    });
    output.data["requested_receipt"] = json!(match selector {
        LedgerReadSelector::Receipt(occurrence) => Some(occurrence),
        _ => None,
    });
    output.data["original_receipt"] = json!(read.receipt);
    output.data["economic_projection"] = json!(read.economic_projection);
    Ok(output)
}

fn project_ledger(
    route: &str,
    snapshot: &ReadSnapshot,
    expected: Option<&JournalTip>,
    require_current: bool,
    reservation: Option<(&ReservationConfig, bool)>,
    export: Option<&ReplayBinding>,
) -> Result<QueryOutput, QueryError> {
    let journal = snapshot.journal();
    let context = journal.context();
    let evidence = snapshot.evidence();
    // Preserve the projection and the exact served head when current-decision
    // admission is withheld. The renderer maps this warning to exit 4.
    let current_refusal = if require_current {
        evidence.require_current().err()
    } else {
        None
    };
    let mut data = json!({
        "schema": "fquarry.ledger-read.v1", "cell": context.cell(),
        "scope": "SyntheticSimLocalRead", "head": tip_json(journal.tip()),
        "integrity": "VerifiedWithinSelectedPrefix",
        "independent_verification": false, "complete_opportunity_coverage": null,
        "frames": ExactU128(journal.entries().len() as u128),
        "original_effects": ExactU128(journal.entries().iter().filter(|e| e.applies_effect()).count() as u128),
        "aliases": ExactU128(journal.entries().iter().filter(|e| e.is_alias()).count() as u128),
        "read_evidence": {
            "requested_head": tip_json(expected),
            "committed_head": tip_json(evidence.committed_head()),
            "world": context.world(), "cut": context.cut(),
            "freshness": format!("{:?}", evidence.freshness()),
            "degradation": evidence.degradation().map(|reason| format!("{reason:?}")),
            "evaluated_at": evidence.evaluated_at(), "supports": {}, "objective": null,
        },
        "appended_frames": "0",
    });
    if route == "ledger trace" {
        data["entries"] = json!(journal.entries().iter().map(|entry| json!({
            "identity": entry.request().identity(), "fingerprint": entry.request().fingerprint(),
            "recorded": entry.recorded_at(), "result": entry.result(),
            "applies_effect": entry.applies_effect(),
        })).collect::<Vec<_>>());
    }
    if route == "ledger replay" {
        if let Some(binding) = export {
            let bundle = JournalReplayBundle::from_verified(journal, binding.clone())?;
            data["replay_bundle_digest"] = json!(bundle.digest()?);
            data["replay_bundle"] = json!(bundle);
            data["replay_binding_assurance"] =
                json!("CallerSuppliedMetadataRequiresIndependentExpectation");
        }
        data["reservation_projection"] = Value::Null;
        if let Some((config, authority_record)) = reservation {
            let authorized;
            let plain;
            let state = if authority_record {
                authorized = replay_authorized_reservations(
                    config,
                    journal,
                    ReservationLimits::default(),
                    DecodeBudget::standard(),
                )?;
                authorized.resources()
            } else {
                plain = replay_reservations(
                    config,
                    journal,
                    ReservationLimits::default(),
                    DecodeBudget::standard(),
                )?;
                &plain
            };
            let balances = config.resources().iter().map(|(id, resource)| {
                let balance = state.balance(id).ok_or_else(|| QueryError::new(
                    "FQUARRY-REF-232", 8, "replayed resource is absent from the bound configuration"))?;
                Ok((id.clone(), json!({
                    "unit": resource.unit(), "quantum": resource.quantum(),
                    "opening": ExactU128(resource.opening()),
                    "physical": ExactU128(balance.physical), "reserved": ExactU128(balance.reserved),
                    "free": ExactU128(balance.free),
                })))
            }).collect::<Result<BTreeMap<_, _>, QueryError>>()?;
            data["reservation_projection"] = json!({
                "configuration": config.digest(), "scope": config.scope(), "balances": balances,
                "reservations": ExactU128(state.reservation_count() as u128),
                "tickets": ExactU128(state.ticket_count() as u128),
                "authority_record_math_checked": authority_record,
                "current_authority_verified": false,
            });
            if export.is_some() {
                // Export the exact digest preimage only after the caller's
                // pinned configuration has successfully replayed this prefix.
                // It remains a supplied opening, not independently measured stock.
                let (configuration, _): (Value, _) =
                    from_strict_json(&config.configuration_bytes()?, DecodeBudget::standard())?;
                data["resource_configuration"] = configuration;
                data["resource_configuration_digest"] = json!(config.digest());
            }
        }
    }
    let mut warnings = Vec::new();
    if let Some(refusal) = current_refusal {
        data["current_decision_admission"] = json!("Withheld");
        data["current_decision_refusal"] = json!(refusal.code());
        warnings.push(DegradeReason {
            code: refusal.code().to_owned(),
            summary:
                "no authenticated source watermarks or decision freshness limits are available"
                    .to_owned(),
        });
    }
    Ok(QueryOutput {
        data,
        world: WorldRef::Sim,
        synthetic: true,
        // Genesis is a real selected state but has no committed frame digest.
        // Preserve its context in read_evidence instead of inventing a head.
        as_of: journal.tip().map(|tip| EvidenceCutView {
            cut_id: Some(context.cut().as_str().to_owned()),
            committed_head: Some(tip.digest().as_str().to_owned()),
            valid_at: None,
            known_at: None,
            freshness_lag_ms: None,
            completeness: "Unknown".to_owned(),
        }),
        warnings,
    })
}
