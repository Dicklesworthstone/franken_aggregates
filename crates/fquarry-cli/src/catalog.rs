//! Compiled plan-owned documentation; never an instruction source from inputs.
use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::refusal::{REFUSAL_REGISTRY_CANONICAL_DIGEST, RefusalCode};
use fquarry_wire::envelope::{ExitCode, RefusalKind, RetryClass};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::queries::QueryError;

/// Complete caller-supplied synthetic KA-AGG-26 example, including real content
/// digests for its declared populations and finite uncertainty model.
pub fn evidence_decision_example() -> Value {
    crate::decision_example::claim_query()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalDoc {
    pub code: String,
    pub kind: RefusalKind,
    pub exit: u8,
    pub meaning: String,
    pub retry: RetryClass,
    pub docs: String,
    pub defined_in: String,
    pub remedy: String,
    pub remedy_route: String,
    pub remedy_min_milestone: String,
    pub remedy_scope: String,
}

/// Canonical digest of the single-source-of-truth `registries/refusals.toml` table
/// generated into `fquarry-core::refusal` by BD-007 (`xtask gen-refusals`).
pub fn refusal_registry_digest() -> &'static str {
    REFUSAL_REGISTRY_CANONICAL_DIGEST
}

pub fn refusals() -> Result<BTreeMap<String, RefusalDoc>, String> {
    let mut rows = BTreeMap::new();
    for code in RefusalCode::ALL {
        let spec = code.spec();
        let row = RefusalDoc {
            code: spec.code_str.to_string(),
            kind: spec.kind,
            exit: spec.exit.as_u8(),
            meaning: spec.statement.to_string(),
            retry: spec.retry,
            docs: spec.docs.to_string(),
            defined_in: spec.defined_in.to_string(),
            remedy: spec.remedy.to_string(),
            remedy_route: spec.remedy_route.to_string(),
            remedy_min_milestone: spec.remedy_min_milestone.as_str().to_string(),
            remedy_scope: format!("{:?}", spec.remedy_scope),
        };
        if !fquarry_wire::envelope::is_valid_refusal_code(&row.code)
            || !(2..=9).contains(&row.exit)
            || ExitCode::from_u8(row.exit).is_err()
            || row.meaning.is_empty()
            || row.docs != format!("fquarry robot-docs refusal {}", row.code)
            || (row.exit == 9 && row.retry != RetryClass::ReconcileOriginalIdentity)
        {
            return Err("invalid generated refusal specification row".into());
        }
        if rows.insert(row.code.clone(), row).is_some() {
            return Err("duplicate generated refusal specification code".into());
        }
    }
    Ok(rows)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForecastLane {
    id: String,
    name: String,
    publisher: String,
    source_group: String,
    measurand_family: String,
    role: String,
    target: String,
    unit: String,
    cutoff_strict_foresight: String,
    cutoff_registered_nowcast: String,
    vintage_rule: String,
    missingness_policy: String,
    claim_limit: String,
    power_status: String,
    power_sensitivity: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForecastLanes {
    schema_version: String,
    operating_skill_claim: bool,
    claim_ceiling: String,
    lanes: Vec<ForecastLane>,
}

pub fn forecast_lanes(show_power: bool) -> Result<Value, QueryError> {
    let fail = |message: String| QueryError {
        code: "FQUARRY-REF-534",
        exit: 8,
        message,
    };
    let source = include_str!("../../../registries/forecast_lanes.toml");
    let mut document: ForecastLanes = toml::from_str(source)
        .map_err(|error| fail(format!("invalid forecast lane registry: {error}")))?;
    let actual: BTreeSet<_> = document.lanes.iter().map(|lane| lane.id.as_str()).collect();
    let expected = BTreeSet::from([
        "RL-AGG-01",
        "RL-AGG-02",
        "RL-AGG-03",
        "RL-AGG-04",
        "RL-AGG-05",
    ]);
    if document.schema_version != "fquarry.forecast_lanes.v1"
        || document.operating_skill_claim
        || document.claim_ceiling != "PublicMonitorLaneOnly"
        || document.lanes.len() != 5
        || actual != expected
        || document.lanes.iter().any(|lane| lane.role != "monitor")
    {
        return Err(fail("forecast lane roster or claim ceiling differs".into()));
    }
    document.lanes.sort_by(|a, b| a.id.cmp(&b.id));
    let lanes: Vec<_> = document
        .lanes
        .iter()
        .map(|lane| {
            let mut value = serde_json::to_value(lane).expect("serializable static lane");
            if let Some(object) = value.as_object_mut() {
                object.remove("power_status");
                object.remove("power_sensitivity");
                if show_power {
                    object.insert(
                        "power".into(),
                        json!({
                            "status": lane.power_status, "reason": lane.power_sensitivity,
                            "effective_sample_size": null, "minimum_detectable_effect": null,
                            "qualification_receipt": null,
                        }),
                    );
                }
            }
            value
        })
        .collect();
    Ok(json!({
        "schema": document.schema_version, "lanes": lanes,
        "registry_digest": blake3::hash(source.as_bytes()).to_hex().as_str(),
        "claim_ceiling": document.claim_ceiling,
        "operating_skill_claim": false,
    }))
}

pub fn unit_catalog(reference: Option<&str>) -> Result<Value, QueryError> {
    let rows = [
        (
            "short-ton",
            json!({
                "id": "short-ton", "dimension": "mass",
                "metric_tonnes_per_unit": {"num":"45359237","den":"50000000"},
                "conversion_class": "ExactDefinition"
            }),
        ),
        (
            "metric-tonne",
            json!({
                "id": "metric-tonne", "dimension": "mass",
                "metric_tonnes_per_unit": {"num":"1","den":"1"},
                "conversion_class": "ExactDefinition"
            }),
        ),
        (
            "mass-state",
            json!({
                "id": "mass-state", "values": ["AsWeighedWet","OvenDry","Ssd"],
                "conversion": "Wet/dry requires a method-bound moisture card; SSD is not inferred"
            }),
        ),
        (
            "denominator",
            json!({
                "id": "denominator",
                "values": ["Extracted","RawFeed","SaleableProduced","ShippedExternal","ShippedInternal","Consumed"],
                "conversion": "Counted-flow bases never convert implicitly"
            }),
        ),
        (
            "freight",
            json!({
                "id": "freight",
                "conversion": "FOB and delivered bases remain distinct; product revenue, freight billing and carrier cost are separate"
            }),
        ),
    ];
    let selected: Vec<_> = rows
        .into_iter()
        .filter(|(id, _)| reference.is_none_or(|reference| reference == *id))
        .map(|(_, value)| value)
        .collect();
    if selected.is_empty() {
        return Err(QueryError {
            code: "FQUARRY-REF-309", exit: 4,
            message: "quantity reference is unavailable; inspect the unit catalogue or supply a typed local input".into(),
        });
    }
    Ok(
        json!({"schema":"fquarry.unit-catalog.v1","definitions":selected,
        "conversion_card":null,"card_status":"NoInputCard"}),
    )
}

/// A complete small input usable without inventing real evidence or authority.
pub fn unit_example() -> Value {
    json!({
        "schema": "fquarry.unit-query.v1",
        "world": {"Sim":["example-run","example-world"]}, "synthetic": true,
        "source": {
            "quantity": {
                "amount":{"num":"25","den":"1"},
                "basis":{"unit":"Short","state":"AsWeighedWet","denominator":"ShippedExternal"}
            },
            "support":"example-scale", "cut":"example-cut", "counted_flow":"external-shipped"
        },
        "at":"15", "target_unit":"Metric",
        "moisture": {
            "method":"moisture-method-v1",
            "bridge": {
                "from":"AsWeighedWet", "to":"OvenDry",
                "card": {
                    "id":"example-card","moisture_claim":"example-moisture",
                    "method":"moisture-method-v1",
                    "valid":{"start":"10","end":"20"},
                    "support":"example-scale","cut":"example-cut","counted_flow":"external-shipped",
                    "fraction":{"amount":{"num":"1","den":"25"},"basis":"WetBasis"}
                }
            }
        }
    })
}

/// A complete time query: a record valid from 10 to 20, observed at 11 and first available at 12, asked of a cut for
/// the instant 15 as known at 16. The digests are placeholders, not those of a journal.
pub fn time_example() -> Value {
    let (head, sources) = ("1".repeat(64), "2".repeat(64));
    json!({
        "schema": "fquarry.time-query.v1", "synthetic": true,
        "cut": {
            "world": {"Sim":["example-run","example-world"]},
            "valid_at":"15", "known_at":{"Witnessed":{"at":"16","witness":"example-witness"}},
            "recorded_head":head, "calendar":"example-calendar", "source_cut":sources,
            "completeness":{"Verified":{"witness":"example-coverage"}}
        },
        "stamp": {
            "valid":{"start":"10","end":"20"}, "observed_at":"11",
            "first_available":{"Witnessed":{"at":"12","witness":"example-witness"}},
            "recorded_at":{"sequence":"0","frame":head}
        },
        "membership": [{"sequence":"0","frame":head}]
    })
}
