//! `range_audit_case table|flows|meters CASE.json`: one case of `tests/e2e/bd-019.09.sh` through
//! `contract::range_audit`. Prints one JSON object. All cases are synthetic, and the expected answers
//! live in the script.
//!
//! Exit 0: the table may be released, or the ranges follow. 2: usage or a case that cannot be read.
//! 7 (FQUARRY-REF-252): the release would give a withheld cell away, or cannot be audited.

use std::process::ExitCode;

use fquarry_core::contract::range_audit::*;
use serde::Deserialize;
use serde_json::{Value, json};

/// A withheld cell or an unprinted total is `null`.
#[derive(Deserialize)]
struct Table {
    cells: Vec<Vec<Option<u64>>>,
    row_totals: Vec<Option<u64>>,
    col_totals: Vec<Option<u64>>,
    released: Vec<(Vec<(u32, u32)>, u64)>,
}

/// Hidden flows as (from, to, capacity), and known inflow minus known outflow at each node.
#[derive(Deserialize)]
struct Flows {
    hidden: Vec<(u32, u32, Option<u64>)>,
    balance: Vec<i64>,
}

#[derive(Deserialize)]
struct Meters {
    nodes: u32,
    measured: Vec<(u32, u32)>,
    hidden: Vec<(u32, u32)>,
}

fn audit(case: Table) -> Result<TableExposure, RangeError> {
    let cell = |value: Option<u64>| value.map_or(TableCell::Withheld, TableCell::Printed);
    let rows: Vec<Vec<_>> = case
        .cells
        .into_iter()
        .map(|row| row.into_iter().map(cell).collect())
        .collect();
    let table = TwoWayTable::new(&rows, case.row_totals, case.col_totals)?;
    let released: Vec<_> = case
        .released
        .into_iter()
        .map(|(cells, total)| ReleasedSum { cells, total })
        .collect();
    table_exposure(&table, &released, ExposureTolerance::REGISTERED)
}

fn table(case: Table) -> (Value, u8) {
    let mut output = match audit(case) {
        Ok(TableExposure { cells }) => {
            let of = |wanted| -> Vec<(u32, u32)> {
                let cells = cells.iter().filter(|cell| cell.2 == wanted);
                cells.map(|&(row, col, _)| (row, col)).collect()
            };
            let (exact, narrow) = (of(Exposure::Exact), of(Exposure::Narrow));
            let safe = exact.is_empty() && narrow.is_empty();
            let found = json!({"exact": exact, "narrow": narrow, "wide": of(Exposure::Wide).len()});
            if safe {
                return (found, 0);
            }
            found
        }
        Err(error) => json!({"error": format!("{error:?}")}),
    };
    output["refusal_code"] = json!("FQUARRY-REF-252");
    (output, 7)
}

fn flows(case: Flows) -> (Value, u8) {
    let net = FlowNet {
        nodes: case.balance.len() as u32,
        hidden: case
            .hidden
            .into_iter()
            .map(|(from, to, capacity)| HiddenFlow { from, to, capacity })
            .collect(),
        balance: case.balance.into_iter().map(i128::from).collect(),
    };
    let ranges: Vec<Value> = (0..net.hidden.len())
        .map(|edge| match flow_range(&net, edge) {
            Ok(range) => json!([range.lower, range.upper]),
            Err(error) => json!(format!("{error:?}")),
        })
        .collect();
    (json!({"ranges": ranges}), 0)
}

fn meters(case: Meters) -> (Value, u8) {
    let checkable = checkable_meters(case.nodes, &case.measured, &case.hidden);
    (json!({"checkable": checkable}), 0)
}

fn run(kind: &str, path: &str) -> Result<(Value, u8), String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    let bad = |error: serde_json::Error| format!("{path}: {error}");
    match kind {
        "table" => Ok(table(serde_json::from_slice(&bytes).map_err(bad)?)),
        "flows" => Ok(flows(serde_json::from_slice(&bytes).map_err(bad)?)),
        "meters" => Ok(meters(serde_json::from_slice(&bytes).map_err(bad)?)),
        _ => Err(format!("unknown case kind `{kind}`")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match args.as_slice() {
        [kind, path] => run(kind, path),
        _ => Err("usage: range_audit_case table|flows|meters CASE.json".into()),
    };
    match outcome {
        Ok((output, exit)) => {
            println!("{output}");
            ExitCode::from(exit)
        }
        Err(message) => {
            eprintln!("range_audit_case: {message}");
            ExitCode::from(2)
        }
    }
}
