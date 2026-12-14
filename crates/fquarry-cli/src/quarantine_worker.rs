//! Local-file dispatch preparation. Container decoding belongs to isolated ingest.

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::Duration;
use fquarry_runtime::intake::ExecutionControl;
use fquarry_runtime::quarantine::run_quarantine_worker;
use fquarry_runtime::supervise::ProcessWitness;
use fquarry_wire::corpus::quarantine_worker::{
    MAX_WORKER_INPUT_BYTES, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerReply,
    QuarantineWorkerRequest,
    MAX_WORKBOOK_SELECTION_BYTES, WorkbookSelection, decode_workbook_selection,
    MAX_JSON_TABLE_SELECTION_BYTES, JsonTableSelection, decode_json_table_selection,
};
use fquarry_wire::corpus::sha256_wire_digest;
use crate::corpus_commands::DIALECTS_TOML;
use crate::parser::ParsedCommand;
use crate::queries::QueryError;

pub(crate) fn execute(command: &ParsedCommand) -> Result<(QuarantineWorkerReply, ProcessWitness), QueryError> {
    let option = |name| command.options.get(name).ok_or_else(|| usage("missing quarantine worker option"));
    let input = option("file")?;
    if input == "-" {
        return Err(usage("--worker-bin requires a regular local --file, not stdin"));
    }
    let program = Path::new(option("worker-bin")?);
    if !program.is_absolute() {
        return Err(usage("--worker-bin must be an absolute local executable path"));
    }
    let timeout_ms = match command.options.get("timeout-ms") {
        Some(value) => value.parse::<u64>().ok().filter(|n| *n <= 30_000)
            .ok_or_else(|| usage("--timeout-ms must be an integer from 0 through 30000"))?,
        None => 30_000,
    };
    if command.options.contains_key("workbook-table") && command.options.contains_key("json-table") {
        return Err(usage("--workbook-table and --json-table select different container formats and cannot be combined"));
    }
    let workbook = command.options.get("workbook-table")
        .map(|file| read_workbook_selection(Path::new(file))).transpose()?;
    let json_table = command.options.get("json-table")
        .map(|file| read_json_table_selection(Path::new(file))).transpose()?;
    let io_error = |_| QueryError {
        code: "FQUARRY-REF-235", exit: 5, message: "quarantine input could not be read".into(),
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
        code: "FQUARRY-REF-261", exit: 8,
        message: "quarantine worker input exceeds the 64 MiB file budget".into(),
    };
    if metadata.len() > MAX_WORKER_INPUT_BYTES as u64 {
        return Err(too_large());
    }
    let mut raw = Vec::new();
    file.take((MAX_WORKER_INPUT_BYTES + 1) as u64).read_to_end(&mut raw).map_err(io_error)?;
    if raw.len() > MAX_WORKER_INPUT_BYTES {
        return Err(too_large());
    }
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(), source_id: option("source")?.clone(),
        dialect_id: option("dialect")?.clone(), content_sha256: sha256_wire_digest(&raw),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS_TOML.as_bytes()),
        check_pii: command.flags.contains("check-pii"),
        workbook,
        json_table,
    };
    drop(raw);
    run_quarantine_worker(program, &path, &request,
        &ExecutionControl::new(Duration::from_millis(timeout_ms)))
        .map_err(|error| QueryError {
            code: error.code(), exit: error.exit_code(), message: error.to_string(),
        })
}

fn read_workbook_selection(path: &Path) -> Result<WorkbookSelection, QueryError> {
    let io_error = |_| QueryError {
        code: "FQUARRY-REF-235", exit: 5,
        message: "workbook table selection could not be read as a regular local file".into(),
    };
    if !std::fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(io_error(std::io::Error::other("not a regular file")));
    }
    let file = File::open(path).map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() || metadata.len() > MAX_WORKBOOK_SELECTION_BYTES as u64 {
        return Err(usage("--workbook-table must be a regular JSON file within 8 KiB"));
    }
    let mut bytes = Vec::new();
    file.take((MAX_WORKBOOK_SELECTION_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(io_error)?;
    decode_workbook_selection(&bytes)
        .map_err(|_| usage("--workbook-table must declare an exact worksheet, header, row range and ordered column mapping within its budgets"))
}

fn read_json_table_selection(path: &Path) -> Result<JsonTableSelection, QueryError> {
    let io_error = |_| QueryError {
        code: "FQUARRY-REF-235", exit: 5,
        message: "JSON table selection could not be read as a regular local file".into(),
    };
    if !std::fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(io_error(std::io::Error::other("not a regular file")));
    }
    let file = File::open(path).map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() || metadata.len() > MAX_JSON_TABLE_SELECTION_BYTES as u64 {
        return Err(usage("--json-table must be a regular JSON file within 8 KiB"));
    }
    let mut bytes = Vec::new();
    file.take((MAX_JSON_TABLE_SELECTION_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(io_error)?;
    decode_json_table_selection(&bytes)
        .map_err(|_| usage("--json-table must declare an exact JSON pointer, table shape and unique native-to-output column mapping within its budgets"))
}

/// Recognition keeps native JSON out of the delimited-text fallback. Decoding
/// and duplicate-key checks belong to the isolated ingest process.
pub(crate) fn looks_like_json(raw: &[u8]) -> bool {
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw);
    matches!(raw.iter().find(|b| !b.is_ascii_whitespace()), Some(b'{' | b'['))
}

/// Recognition only routes/refuses container bytes; it never decompresses them.
pub(crate) fn looks_like_zip(raw: &[u8]) -> bool {
    (raw.starts_with(b"PK") && raw.get(2).is_some_and(u8::is_ascii_control))
        || raw[raw.len().saturating_sub(65_557)..].windows(4).any(|bytes| bytes == b"PK\x05\x06")
}

fn usage(message: &str) -> QueryError {
    QueryError { code: "FQUARRY-REF-492", exit: 2, message: message.into() }
}
