//! Pure, explicitly scoped arithmetic over caller-supplied synthetic inputs.
use fquarry_core::ids::{MethodEditionId, WorldRef};
use fquarry_core::time::{
    EvidenceCut, EvidenceCutFields, JournalPosition, RecordedMembership, TemporalStamp,
};
use fquarry_core::units::{MoistureBasisBridge, QuantityRecord, TonUnit};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::queries::{QueryError, QueryOutput};

fn invalid(message: impl Into<String>) -> QueryError {
    QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: message.into(),
    }
}

fn input<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, QueryError> {
    from_strict_json(bytes, DecodeBudget::standard())
        .map(|(value, _)| value)
        .map_err(|error| invalid(error.message))
}

fn require_synthetic(world: &WorldRef, synthetic: bool) -> Result<(), QueryError> {
    if !synthetic || !matches!(world, WorldRef::Sim(..)) {
        return Err(QueryError {
            code: "FQUARRY-REF-307", exit: 7,
            message: "local input is admitted only as synthetic Sim data; authenticated source resolution is unavailable".into(),
        });
    }
    Ok(())
}

fn output(world: &WorldRef, data: Value) -> QueryOutput {
    QueryOutput {
        data,
        world: world.wire_world(),
        synthetic: true,
        as_of: None,
        warnings: Vec::new(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MoistureConversion {
    pub bridge: MoistureBasisBridge,
    pub method: MethodEditionId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitInput {
    pub schema: String,
    pub world: WorldRef,
    pub synthetic: bool,
    pub source: QuantityRecord,
    pub at: PosixNanos,
    pub target_unit: Option<TonUnit>,
    pub moisture: Option<MoistureConversion>,
}

/// Report exact unit conversion and, when explicitly supplied, the qualified
/// wet/dry bridge. Arithmetic neither creates stock nor authenticates its inputs.
pub fn explain_unit(bytes: &[u8]) -> Result<QueryOutput, QueryError> {
    let request: UnitInput = input(bytes)?;
    if request.schema != "fquarry.unit-query.v1" {
        return Err(invalid("unsupported unit-query schema"));
    }
    require_synthetic(&request.world, request.synthetic)?;
    let domain = |error: fquarry_core::units::UnitsError| QueryError {
        code: error.code(),
        exit: error.exit_code(),
        message: error.to_string(),
    };
    let mut converted = request.source.clone();
    let mut pair = None;
    if let Some(conversion) = &request.moisture {
        pair = Some(
            conversion
                .bridge
                .mass_pair(&request.source, &conversion.method, request.at)
                .map_err(domain)?,
        );
        converted = conversion
            .bridge
            .convert(&request.source, &conversion.method, request.at)
            .map_err(domain)?;
    }
    if let Some(unit) = request.target_unit {
        converted.quantity = converted.quantity.convert_unit(unit).map_err(domain)?;
        pair = pair
            .map(|pair| pair.convert_unit(unit))
            .transpose()
            .map_err(domain)?;
    }
    Ok(output(
        &request.world,
        json!({
            "schema": "fquarry.unit-result.v1",
            "validation_scope": "CallerSuppliedSyntheticInput",
            "evidence_class": "Assertion",
            "independent_verification": false,
            "source": request.source, "converted": converted, "mass_pair": pair,
            "at": request.at, "input_authentication": "Unavailable",
            "stock_effect": null,
            "conversion_card": request.moisture.as_ref().map(|conversion| conversion.bridge.card()),
        }),
    ))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeInput {
    pub schema: String,
    pub synthetic: bool,
    pub cut: EvidenceCutFields,
    pub stamp: Option<TemporalStamp>,
    #[serde(default)]
    pub membership: Vec<JournalPosition>,
}

/// The supplied membership is checked for internal consistency only. An
/// independent witness and authenticated journal are needed for chronology.
pub fn explain_time(bytes: &[u8]) -> Result<QueryOutput, QueryError> {
    let request: TimeInput = input(bytes)?;
    if request.schema != "fquarry.time-query.v1" {
        return Err(invalid("unsupported time-query schema"));
    }
    require_synthetic(&request.cut.world, request.synthetic)?;
    let domain = |error: fquarry_core::time::TimeError| QueryError {
        code: error.code(),
        exit: error.exit_code(),
        message: error.to_string(),
    };
    let cut = EvidenceCut::new(request.cut).map_err(domain)?;
    let eligibility = match &request.stamp {
        Some(stamp) => {
            let membership =
                RecordedMembership::new(cut.fields().recorded_head.clone(), request.membership)
                    .map_err(domain)?;
            Some(cut.eligibility(stamp, &membership).map_err(domain)?)
        }
        None => {
            if !request.membership.is_empty() {
                return Err(invalid("membership requires a stamp to evaluate"));
            }
            None
        }
    };
    let incomplete = cut.require_complete().is_err();
    let mut result = output(
        &cut.fields().world,
        json!({
            "schema": "fquarry.time-result.v1",
            "validation_scope": "CallerSuppliedSyntheticInput",
            "cut": cut, "stamp": request.stamp, "eligibility": eligibility,
            "input_authentication": "Unavailable", "independent_verification": false,
            "prospective_qualification": false,
            "coverage_status": if incomplete { "Incomplete" } else { "CallerSuppliedComplete" },
        }),
    );
    if incomplete {
        result.warnings.push(fquarry_wire::envelope::DegradeReason {
            code: "FQUARRY-REF-309".into(),
            summary: "the supplied cut does not establish complete coverage".into(),
        });
    }
    Ok(result)
}
