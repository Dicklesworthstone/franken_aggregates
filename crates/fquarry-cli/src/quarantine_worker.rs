//! Local-file dispatch preparation. Container decoding belongs to isolated ingest.

use crate::corpus_commands::DIALECTS_TOML;
use crate::parser::ParsedCommand;
use crate::queries::QueryError;
use fquarry_runtime::intake::ExecutionControl;
use fquarry_runtime::quarantine::run_quarantine_worker;
use fquarry_runtime::supervise::ProcessWitness;
use fquarry_wire::WireError;
use fquarry_wire::corpus::pdf_table::{MAX_PDF_TABLE_SELECTION_BYTES, decode_pdf_table_selection};
use fquarry_wire::corpus::quarantine_worker::{
    MAX_JSON_TABLE_SELECTION_BYTES, MAX_WORKBOOK_SELECTION_BYTES, MAX_WORKER_INPUT_BYTES,
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerReply, QuarantineWorkerRequest,
    decode_json_table_selection, decode_workbook_selection,
};
use fquarry_wire::corpus::sha256_wire_digest;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

pub(crate) fn execute(
    command: &ParsedCommand,
) -> Result<(QuarantineWorkerReply, ProcessWitness), QueryError> {
    let option = |name| {
        command
            .options
            .get(name)
            .ok_or_else(|| usage("missing quarantine worker option"))
    };
    let input = option("file")?;
    if input == "-" {
        return Err(usage(
            "--worker-bin requires a regular local --file, not stdin",
        ));
    }
    let program = Path::new(option("worker-bin")?);
    if !program.is_absolute() {
        return Err(usage(
            "--worker-bin must be an absolute local executable path",
        ));
    }
    let timeout_ms = match command.options.get("timeout-ms") {
        Some(value) => value
            .parse::<u64>()
            .ok()
            .filter(|n| *n <= 30_000)
            .ok_or_else(|| usage("--timeout-ms must be an integer from 0 through 30000"))?,
        None => 30_000,
    };
    let selections = TABLE_OPTIONS
        .iter()
        .filter(|name| command.options.contains_key(**name));
    if selections.count() > 1 {
        return Err(usage(
            "--workbook-table, --json-table and --pdf-table select different container formats and cannot be combined",
        ));
    }
    let workbook = read_selection(
        command,
        "workbook-table",
        MAX_WORKBOOK_SELECTION_BYTES,
        decode_workbook_selection,
        "an exact worksheet, header, row range and ordered column mapping",
    )?;
    let json_table = read_selection(
        command,
        "json-table",
        MAX_JSON_TABLE_SELECTION_BYTES,
        decode_json_table_selection,
        "an exact JSON pointer, table shape and unique native-to-output column mapping",
    )?;
    let pdf_table = read_selection(
        command,
        "pdf-table",
        MAX_PDF_TABLE_SELECTION_BYTES,
        decode_pdf_table_selection,
        "the pages, the lines around the table, its columns from left to right and its printed totals",
    )?;
    let io_error = |_| QueryError {
        code: "FQUARRY-REF-235",
        exit: 5,
        message: "quarantine input could not be read".into(),
    };
    let path = std::fs::canonicalize(input).map_err(io_error)?;
    if !std::fs::metadata(&path).map_err(io_error)?.is_file() {
        return Err(io_error(std::io::Error::other("not a regular file")));
    }
    let file = File::open(&path).map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() {
        return Err(io_error(std::io::Error::other("input type changed")));
    }
    let too_large = || QueryError {
        code: "FQUARRY-REF-261",
        exit: 8,
        message: "quarantine worker input exceeds the 64 MiB file budget".into(),
    };
    if metadata.len() > MAX_WORKER_INPUT_BYTES as u64 {
        return Err(too_large());
    }
    let mut raw = Vec::new();
    file.take((MAX_WORKER_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(io_error)?;
    if raw.len() > MAX_WORKER_INPUT_BYTES {
        return Err(too_large());
    }
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: option("source")?.clone(),
        dialect_id: option("dialect")?.clone(),
        content_sha256: sha256_wire_digest(&raw),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS_TOML.as_bytes()),
        check_pii: command.flags.contains("check-pii"),
        workbook,
        json_table,
        pdf_table,
    };
    drop(raw);
    run_quarantine_worker(
        program,
        &path,
        &request,
        &ExecutionControl::new(Duration::from_millis(timeout_ms)),
    )
    .map_err(|error| QueryError {
        code: error.code(),
        exit: error.exit_code(),
        message: error.to_string(),
    })
}

/// The options that select one table of a native container. Each needs `--worker-bin`.
pub(crate) const TABLE_OPTIONS: [&str; 3] = ["workbook-table", "json-table", "pdf-table"];

/// The table selection in the file that `--<option>` names, if it is given.
fn read_selection<T>(
    command: &ParsedCommand,
    option: &str,
    limit: usize,
    decode: fn(&[u8]) -> Result<T, WireError>,
    declares: &str,
) -> Result<Option<T>, QueryError> {
    let Some(path) = command.options.get(option).map(Path::new) else {
        return Ok(None);
    };
    let io_error = |_| QueryError {
        code: "FQUARRY-REF-235",
        exit: 5,
        message: format!("the --{option} selection could not be read as a regular local file"),
    };
    if !std::fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(io_error(std::io::Error::other("not a regular file")));
    }
    let file = File::open(path).map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() || metadata.len() > limit as u64 {
        return Err(usage(&format!(
            "--{option} must be a regular JSON file within {} KiB",
            limit / 1024
        )));
    }
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(io_error)?;
    decode(&bytes).map(Some).map_err(|_| {
        usage(&format!(
            "--{option} must declare {declares} within its budgets"
        ))
    })
}

/// Recognition keeps native JSON out of the delimited-text fallback. Decoding
/// and duplicate-key checks belong to the isolated ingest process.
pub(crate) fn looks_like_json(raw: &[u8]) -> bool {
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw);
    matches!(
        raw.iter().find(|b| !b.is_ascii_whitespace()),
        Some(b'{' | b'[')
    )
}

/// Recognition only routes/refuses container bytes; it never decompresses them.
pub(crate) fn looks_like_zip(raw: &[u8]) -> bool {
    (raw.starts_with(b"PK") && raw.get(2).is_some_and(u8::is_ascii_control))
        || raw[raw.len().saturating_sub(65_557)..]
            .windows(4)
            .any(|bytes| bytes == b"PK\x05\x06")
}

fn usage(message: &str) -> QueryError {
    QueryError {
        code: "FQUARRY-REF-492",
        exit: 2,
        message: message.into(),
    }
}
