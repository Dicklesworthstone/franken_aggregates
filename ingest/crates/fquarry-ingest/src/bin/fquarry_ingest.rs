#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_ingest::IngestError;
use fquarry_ingest::adopt::{AdoptRequest, adopt, import_run};
use fquarry_ingest::lineage::prove_split_file;
use fquarry_ingest::stage::stage;
use fquarry_ingest::worker::{parse_args, quarantine_file};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::corpus::CORPUS_WIRE_BUDGET;
use fquarry_wire::corpus::pdf_table::decode_pdf_table_selection;
use fquarry_wire::corpus::quarantine_worker::{
    WORKER_REPLY_BUDGET, decode_json_table_selection, decode_workbook_selection,
};
use serde::Serialize;

const USAGE: &str = "usage: fquarry-ingest import --mirror-dir DIR --store DIR [--run SHA256]
       fquarry-ingest adopt --mirror-dir DIR --store DIR --source ID [--receipt SHA256] \
[--workbook-table-json JSON | --json-table-json JSON | --pdf-table-json JSON]
       fquarry-ingest stage --store DIR --out DIR
       fquarry-ingest split --input FILE";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let answer = match args.first().map(String::as_str) {
        Some("import") => {
            options(&args[1..], &["--mirror-dir", "--store", "--run"]).and_then(|values| {
                let folder = |name| values.get(name).map(PathBuf::from).ok_or("missing option");
                let run = values.get("--run").map(|hex| WireDigest::parse_hex(hex));
                let run = run.transpose().map_err(|_| "invalid run digest")?;
                let (mirror, store) = (folder("--mirror-dir")?, folder("--store")?);
                Ok(answer(import_run(&mirror, &store, run.as_ref())))
            })
        }
        Some("adopt") => adopt_request(&args[1..]).map(|request| answer(adopt(&request))),
        Some("stage") => options(&args[1..], &["--store", "--out"]).and_then(|values| {
            let folder = |name| values.get(name).map(PathBuf::from).ok_or("missing option");
            Ok(answer(stage(&folder("--store")?, &folder("--out")?)))
        }),
        Some("split") => options(&args[1..], &["--input"]).and_then(|values| {
            let file = values.get("--input").ok_or("missing option")?;
            Ok(answer(prove_split_file(Path::new(file))))
        }),
        _ => return worker(&args),
    };
    match answer {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("FQUARRY-REF-492: {problem}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// One bounded file, for the main program. Its reply holds counts and digests, never rows.
fn worker(args: &[String]) -> ExitCode {
    let (path, request) = match parse_args(args) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("FQUARRY-REF-492: invalid quarantine worker arguments");
            return ExitCode::from(2);
        }
    };
    let reply = quarantine_file(&path, request);
    print(&reply, WORKER_REPLY_BUDGET, reply.exit_code())
}

fn answer<T: Serialize>(result: Result<T, IngestError>) -> ExitCode {
    match result {
        Ok(value) => print(&value, CORPUS_WIRE_BUDGET, 0),
        Err(refusal) => print(&refusal, CORPUS_WIRE_BUDGET, refusal.exit_code),
    }
}

fn print<T: Serialize>(value: &T, budget: DecodeBudget, exit_code: u8) -> ExitCode {
    let Ok(bytes) = to_jcs_bytes(value, budget) else {
        return ExitCode::from(8);
    };
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(&bytes)
        .and_then(|_| stdout.write_all(b"\n"))
        .and_then(|_| stdout.flush())
        .is_err()
    {
        return ExitCode::from(5);
    }
    ExitCode::from(exit_code)
}

fn adopt_request(args: &[String]) -> Result<AdoptRequest, &'static str> {
    const TABLES: [&str; 3] = [
        "--workbook-table-json",
        "--json-table-json",
        "--pdf-table-json",
    ];
    let mut allowed = vec!["--mirror-dir", "--store", "--source", "--receipt"];
    allowed.extend(TABLES);
    let values = options(args, &allowed)?;
    if TABLES
        .iter()
        .filter(|name| values.contains_key(*name))
        .count()
        > 1
    {
        return Err("only one table can be described");
    }
    let given = |name| values.get(name).copied();
    let needed = |name| given(name).ok_or("missing option");
    Ok(AdoptRequest {
        mirror_dir: needed("--mirror-dir")?.into(),
        store: needed("--store")?.into(),
        source_id: needed("--source")?.into(),
        receipt: given("--receipt")
            .map(WireDigest::parse_hex)
            .transpose()
            .map_err(|_| "invalid receipt digest")?,
        workbook: given(TABLES[0])
            .map(|json| decode_workbook_selection(json.as_bytes()))
            .transpose()
            .map_err(|_| "invalid workbook table")?,
        json_table: given(TABLES[1])
            .map(|json| decode_json_table_selection(json.as_bytes()))
            .transpose()
            .map_err(|_| "invalid JSON table")?,
        pdf_table: given(TABLES[2])
            .map(|json| decode_pdf_table_selection(json.as_bytes()))
            .transpose()
            .map_err(|_| "invalid PDF table")?,
    })
}

/// Reads `--name value` pairs, each at most once.
fn options<'a>(
    args: &'a [String],
    allowed: &[&str],
) -> Result<BTreeMap<&'a str, &'a str>, &'static str> {
    let mut values = BTreeMap::new();
    for pair in args.chunks(2) {
        let [name, value] = pair else {
            return Err("an option has no value");
        };
        if !allowed.contains(&name.as_str()) || value.is_empty() {
            return Err("unknown option or empty value");
        }
        if values.insert(name.as_str(), value.as_str()).is_some() {
            return Err("an option is given twice");
        }
    }
    Ok(values)
}
