//! `fquarry claim show --input` over the tables that `fquarry-ingest adopt` stored (BD-019.07).
//!
//! The query names the store and, for each claim, the mirror receipt of the file it rests on:
//!
//! ```json
//! {"schema": "fquarry.table-claim-query.v1", "store": "store", "operation": "ratio", "claims": [
//!   {"claim": "msha.mines.stone_sand_gravel", "receipt_sha256": "…", "support": "PA"},
//!   {"claim": "msha.mines.stone_sand_gravel", "receipt_sha256": "…", "support": "US"}]}
//! ```
//!
//! Values are worked out from the stored rows, whose digest is checked first. Nothing is written.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fquarry_core::data_contract::sources::decode_sources_registry_strict;
use fquarry_core::data_contract::table_claim::{
    MEASURES, TableClaim, TableClaimRequest, table_claims, table_measure,
};
use fquarry_ledger::adopted::{AdoptedError, AdoptedFile};
use fquarry_wire::canonical::from_strict_json;
use fquarry_wire::corpus::table_rows::AcceptedRowsReader;
use fquarry_wire::{WireDigest, WorldRef};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::data_commands::SOURCES_TOML;
use crate::queries::{QUERY_BUDGET, QueryError, QueryOutput};

pub const TABLE_QUERY_SCHEMA: &str = "fquarry.table-claim-query.v1";
const MAX_CLAIMS: usize = 128;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TableQuery {
    #[serde(rename = "schema")]
    _schema: String,
    store: PathBuf,
    claims: Vec<Asked>,
    #[serde(default)]
    operation: Option<Operation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    claim: String,
    receipt_sha256: WireDigest,
    support: String,
    #[serde(default)]
    period: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Operation {
    /// Adds the claims.
    Sum,
    /// Divides the first claim by the second.
    Ratio,
    /// Says whether the first claim is `less`, `equal` or `greater`.
    Compare,
}

/// Whether a claim query is about stored tables. A malformed one is left to the caller's own decoder.
pub fn is_table_query(input: &[u8]) -> bool {
    from_strict_json::<Value>(input, QUERY_BUDGET)
        .is_ok_and(|(query, _)| query["schema"] == TABLE_QUERY_SCHEMA)
}

pub fn show(route: &str, input: &[u8]) -> Result<QueryOutput, QueryError> {
    if route != "claim show" {
        return Err(usage(
            "a claim on a stored table is read with `fquarry claim show`",
        ));
    }
    let (query, _): (TableQuery, _) = from_strict_json(input, QUERY_BUDGET)?;
    if query.claims.is_empty() || query.claims.len() > MAX_CLAIMS {
        return Err(error(
            "FQUARRY-REF-236",
            8,
            "a table query holds between 1 and 128 claims",
        ));
    }
    // Claims on one file share one pass over its rows.
    let mut files: BTreeMap<(&str, &WireDigest), Vec<usize>> = BTreeMap::new();
    for (at, asked) in query.claims.iter().enumerate() {
        let measure = table_measure(&asked.claim).ok_or_else(|| {
            let known: Vec<_> = MEASURES.iter().map(|measure| measure.id).collect();
            usage(format!("unknown claim; known are {}", known.join(", ")))
        })?;
        let file = (measure.source_id, &asked.receipt_sha256);
        files.entry(file).or_default().push(at);
    }
    let mut claims = vec![None; query.claims.len()];
    for ((source_id, receipt), places) in files {
        let requests: Vec<_> = places
            .iter()
            .map(|at| &query.claims[*at])
            .map(|asked| TableClaimRequest {
                claim: asked.claim.clone(),
                support: asked.support.clone(),
                period: asked.period.clone(),
            })
            .collect();
        let answers = read_file(&query.store, source_id, receipt, &requests)?;
        for (at, answer) in places.into_iter().zip(answers) {
            claims[at] = Some(answer);
        }
    }
    let claims: Vec<TableClaim> = claims.into_iter().flatten().collect();
    let result = match (query.operation, claims.as_slice()) {
        (None, _) => None,
        (Some(Operation::Sum), claims) => Some(encode(&TableClaim::sum(claims)?)?),
        (Some(Operation::Ratio), [a, b]) => Some(encode(&a.ratio(b)?)?),
        (Some(Operation::Compare), [a, b]) => {
            let order = format!("{:?}", a.compare(b)?).to_ascii_lowercase();
            Some(Value::String(order))
        }
        (Some(Operation::Ratio | Operation::Compare), _) => {
            return Err(usage("a ratio or a comparison takes exactly two claims"));
        }
    };
    let synthetic = claims.iter().any(|claim| claim.source.synthetic);
    let mut data = json!({
        "schema": "fquarry.table-claim.v1",
        "claims": encode(&claims)?,
    });
    if let Some(result) = result {
        data["operation"] = encode(&query.operation)?;
        data["result"] = result;
    }
    Ok(QueryOutput {
        data,
        world: if synthetic {
            WorldRef::Sim
        } else {
            WorldRef::Reality
        },
        synthetic,
        // Each claim carries the time of its capture. No committed cut stands behind them.
        as_of: None,
        warnings: Vec::new(),
    })
}

fn read_file(
    store: &Path,
    source_id: &str,
    receipt: &WireDigest,
    requests: &[TableClaimRequest],
) -> Result<Vec<TableClaim>, QueryError> {
    let (registry, _) = decode_sources_registry_strict(SOURCES_TOML)
        .map_err(|e| error("FQUARRY-REF-534", 8, e.message))?;
    let source = registry
        .sources
        .iter()
        .find(|source| source.source_id == source_id)
        .ok_or_else(|| error("FQUARRY-REF-534", 8, "the claim's source is not registered"))?;
    let stored = |e: AdoptedError| error(e.code(), e.exit_code(), e.to_string());
    let file = AdoptedFile::open(store, source_id, receipt).map_err(stored)?;
    let rows = file.rows().map_err(stored)?;
    let rows = AcceptedRowsReader::open(&rows, &file.record().rows_sha256).map_err(|_| {
        stored(AdoptedError::Unusable(
            "the stored rows do not have the digest that was recorded",
        ))
    })?;
    Ok(table_claims(source, file.record(), rows, requests)?)
}

fn encode<T: Serialize>(value: &T) -> Result<Value, QueryError> {
    serde_json::to_value(value)
        .map_err(|_| error("FQUARRY-REF-491", 8, "the claim could not be encoded"))
}

fn error(code: &'static str, exit: u8, message: impl Into<String>) -> QueryError {
    QueryError {
        code,
        exit,
        message: message.into(),
    }
}

fn usage(message: impl Into<String>) -> QueryError {
    error("FQUARRY-REF-492", 2, message)
}
