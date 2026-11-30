//! Synthetic production-API demonstration, not a registered CLI or gate receipt.
//! Fixture witnesses and self-computed expected digests confer no source authority.

use std::collections::BTreeSet;
use std::error::Error;

use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::ExactRatio;
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use serde_json::{Value, json};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn context(valid_at: i128) -> Result<(EvidenceCut, ClaimScope)> {
    let world = WorldRef::Sim(
        SimRunId::new("synthetic-run")?,
        SimWorldId::new("synthetic-world")?,
    );
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(valid_at),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(40),
            witness: WitnessRef::new("synthetic-availability")?,
        },
        recorded_head: WireDigest::parse_hex(&"1".repeat(64))?,
        calendar: SiteCalendarId::new("synthetic-calendar")?,
        source_cut: WireDigest::parse_hex(&"2".repeat(64))?,
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("synthetic-coverage")?,
        },
    })?;
    let scope = ClaimScope {
        world,
        cut: cut.id().clone(),
        measurand: MeasurandId::new("net-custody-mass")?,
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("synthetic-scale")?,
        },
        method_edition: MethodEditionId::new("synthetic-method-v1")?,
        support: SupportId::new("synthetic-gate-hour")?,
        counted_flow: CountedFlowId::new("external-shipped")?,
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::ShippedExternal,
        },
    };
    Ok((cut, scope))
}

fn source(record: &str) -> Result<SourceEvidence> {
    Ok(SourceEvidence {
        record: SourceRecordId::new(record)?,
        class: EvidenceClass::Measured,
        restrictions: BTreeSet::new(),
    })
}

fn ticket(
    scope: &ClaimScope,
    mass: i128,
    activity: &str,
    revision: &str,
    supersedes: Option<&str>,
) -> Result<QuantityClaim> {
    let manifest = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new(activity)?,
            revision: RevisionId::new(revision)?,
            supersedes: supersedes.map(RevisionId::new).transpose()?,
        }],
    };
    let expected = manifest.digest()?;
    Ok(QuantityClaim::numeric(
        scope.clone(),
        Qty::with_basis(ExactRatio::from_integer(mass), scope.basis),
        manifest.resolve(&expected)?,
        source(&format!("synthetic/{activity}/{revision}"))?,
        ValueState::Known,
    )?)
}

fn recipe(scope: &ClaimScope) -> Result<SumRecipe> {
    Ok(SumRecipe {
        id: DerivationRecipeId::new("synthetic-disjoint-sum")?,
        scope: scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    })
}

fn nondetection(valid_at: i128) -> Result<Value> {
    let (cut, scope) = context(valid_at)?;
    let record = SearchRecord {
        scope: scope.clone(),
        coverage_record: SourceRecordId::new("synthetic-search-coverage")?,
        effort_record: SourceRecordId::new("synthetic-search-effort")?,
        effort: ExactRatio::from_integer(12),
        effort_unit: UnitId::new("observation-hours")?,
        sensitivity: ExactRatio::new(4, 5)?,
        valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20))?,
    };
    let expected = record.digest()?;
    let absence = AbsenceRecord::sensitive_nondetection(scope.clone(), record.resolve(&expected)?)?;
    let claim = QuantityClaim::without_value(
        scope.clone(),
        MissingValue::absence(absence),
        source("synthetic-nondetection")?,
    )?;
    Ok(json!({"cut": cut, "scope": scope,
        "projection": claim.project_at_cut(&scope, &cut, &BTreeSet::new())?}))
}

fn main() -> Result<()> {
    let (first_cut, first) = context(15)?;
    let a = ticket(&first, 25, "custody-A", "A-v1", None)?;
    let b = ticket(&first, 25, "custody-B", "B-v1", None)?;
    let initial = aggregate_quantities(&recipe(&first)?, &[&a, &b])?;
    let (later_cut, later) = context(16)?;
    let corrected = ticket(&later, 23, "custody-A", "A-v2", Some("A-v1"))?;
    let unchanged = ticket(&later, 25, "custody-B", "B-v1", None)?;
    let revised = aggregate_quantities(&recipe(&later)?, &[&corrected, &unchanged])?;
    let old = ticket(&later, 25, "custody-A", "A-v1", None)?;
    let duplicate = aggregate_quantities(&recipe(&later)?, &[&old, &corrected, &unchanged])
        .err()
        .ok_or("duplicate activity unexpectedly accepted")?;
    let suppressed = QuantityClaim::without_value(
        first.clone(),
        MissingValue::Suppressed,
        source("synthetic-suppressed-report")?,
    )?;
    let grants = BTreeSet::new();
    println!(
        "{}",
        json!({
            "schema": "fquarry.example.claim-rollup.v1", "synthetic": true,
            "surface": "standalone-example-not-a-registered-command",
            "initial": {"scope": first,
                "projection": initial.project_at_cut(&first, &first_cut, &grants)?},
            "corrected": {"scope": later,
                "projection": revised.project_at_cut(&later, &later_cut, &grants)?},
            "duplicate": {"refusal_code": duplicate.code(), "exit_code": duplicate.exit_code()},
            "suppressed": suppressed.project_at_cut(&first, &first_cut, &grants)?,
            "sensitive_search": {"within_validity": nondetection(15)?, "at_expiry": nondetection(20)?},
        })
    );
    Ok(())
}
