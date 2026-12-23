//! Supervised read-only bridge into the isolated ingest closure (BD-019.03 / BD-011).

use crate::intake::{ExecutionControl, RuntimeError};
use crate::supervise::{
    InterruptionTrigger, ProcessWitness, SupervisionOutcome, WorkerBudget, WorkerRegion,
    WorkerSpec, verify_supervision_witness,
};
use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_wire::corpus::pdf_table::PDF_TABLE_SELECTION_BUDGET;
use fquarry_wire::corpus::quarantine_worker::{
    JSON_TABLE_SELECTION_BUDGET, MAX_WORKER_REPLY_BYTES, QuarantineWorkerReply,
    QuarantineWorkerRequest, WORKBOOK_SELECTION_BUDGET, decode_worker_reply,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Run one caller-selected ingest executable under the existing owned runtime. The
/// returned witness describes actual confinement/reaping, not independent admission.
pub fn run_quarantine_worker(
    program: &Path,
    input: &Path,
    request: &QuarantineWorkerRequest,
    control: &ExecutionControl,
) -> Result<(QuarantineWorkerReply, ProcessWitness), RuntimeError> {
    request.validate()?;
    let timeout_ms = u64::try_from(control.timeout().as_millis())
        .map_err(|_| RuntimeError::usage("quarantine deadline is out of range"))?;
    let spec = worker_spec(program, input, request, timeout_ms)?;
    match WorkerRegion::new(spec)?.run(control)? {
        SupervisionOutcome::Completed {
            exit_code,
            stdout,
            witness,
            ..
        } => {
            verify_supervision_witness(&witness, Some(witness.pid), None, None)?;
            let reply = decode_worker_reply(&stdout, request, exit_code)?;
            Ok((reply, witness))
        }
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::WorkerNonZeroExit,
            stdout,
            witness,
            ..
        } => {
            // Domain refusals are complete protocol responses with nonzero exits.
            // Signals, cancellation, timeouts and truncated output never take this path.
            verify_supervision_witness(&witness, Some(witness.pid), None, None)?;
            let exit_code = witness.wait_exit_code.ok_or_else(|| {
                RuntimeError::worker_io("quarantine worker did not exit normally")
            })?;
            let reply = decode_worker_reply(&stdout, request, exit_code)?;
            Ok((reply, witness))
        }
        SupervisionOutcome::Interrupted { .. } => Err(RuntimeError::worker_io(
            "quarantine worker interrupted; no complete verified report was accepted",
        )),
    }
}

/// The worker is given `input` and no other path. For a PDF it also runs the extractor that its dialect
/// registry pins, in its own process group and under its own limits.
fn worker_spec(
    program: &Path,
    input: &Path,
    request: &QuarantineWorkerRequest,
    timeout_ms: u64,
) -> Result<WorkerSpec, RuntimeError> {
    let compute = ComputeBudget::new(3_000_000, 1)
        .map_err(|_| RuntimeError::usage("invalid quarantine compute budget"))?;
    let budget = WorkerBudget::from_verb_row(
        "data.quarantine",
        timeout_ms,
        150,
        MAX_WORKER_REPLY_BYTES,
        4096,
        0,
        Vec::new(),
        vec![input.to_path_buf()],
        true,
        compute,
    )?;
    Ok(WorkerSpec {
        program: program.to_path_buf(),
        argv: worker_argv(input, request)?,
        env: BTreeMap::new(),
        working_dir: None,
        budget,
        occurrence: OccurrenceId::new(&format!(
            "quarantine-{}",
            &request.content_sha256.as_str()[..24]
        ))?,
    })
}

fn worker_argv(
    input: &Path,
    request: &QuarantineWorkerRequest,
) -> Result<Vec<String>, RuntimeError> {
    let input_arg = input
        .to_str()
        .ok_or_else(|| RuntimeError::usage("quarantine input path must be valid UTF-8"))?;
    let mut argv = vec![
        "--file".into(),
        input_arg.into(),
        "--source".into(),
        request.source_id.clone(),
        "--dialect".into(),
        request.dialect_id.clone(),
        "--content-sha256".into(),
        request.content_sha256.as_str().into(),
        "--registry-sha256".into(),
        request.dialect_registry_sha256.as_str().into(),
    ];
    if request.check_pii {
        argv.push("--check-pii".into());
    }
    if let Some(selection) = &request.workbook {
        let bytes = fquarry_wire::canonical::to_jcs_bytes(selection, WORKBOOK_SELECTION_BUDGET)?;
        let json = String::from_utf8(bytes)
            .map_err(|_| RuntimeError::usage("workbook selection must be valid UTF-8"))?;
        argv.extend(["--workbook-table-json".into(), json]);
    }
    if let Some(selection) = &request.json_table {
        let bytes = fquarry_wire::canonical::to_jcs_bytes(selection, JSON_TABLE_SELECTION_BUDGET)?;
        let json = String::from_utf8(bytes)
            .map_err(|_| RuntimeError::usage("JSON table selection must be valid UTF-8"))?;
        argv.extend(["--json-table-json".into(), json]);
    }
    if let Some(selection) = &request.pdf_table {
        let bytes = fquarry_wire::canonical::to_jcs_bytes(selection, PDF_TABLE_SELECTION_BUDGET)?;
        let json = String::from_utf8(bytes)
            .map_err(|_| RuntimeError::usage("PDF table selection must be valid UTF-8"))?;
        argv.extend(["--pdf-table-json".into(), json]);
    }
    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::supervise::{is_file_flag, is_json_value_flag, is_scalar_value_flag};
    use fquarry_wire::corpus::pdf_table::{PdfColumn, PdfContent, PdfTableSelection};
    use fquarry_wire::corpus::quarantine_worker::{
        JsonTableColumn, JsonTableSelection, JsonTableShape, QUARANTINE_WORKER_SCHEMA,
        WorkbookColumn, WorkbookSelection, decode_json_table_selection,
    };
    use fquarry_wire::corpus::sha256_wire_digest;
    use proptest::prelude::*;

    fn request() -> QuarantineWorkerRequest {
        QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.into(),
            source_id: "msha.mines".into(),
            dialect_id: "msha_pipe_zip_v1".into(),
            content_sha256: sha256_wire_digest(b"table"),
            dialect_registry_sha256: sha256_wire_digest(b"registry"),
            check_pii: true,
            workbook: None,
            json_table: None,
            pdf_table: None,
        }
    }

    fn json_request(pointer: &str) -> QuarantineWorkerRequest {
        let selection = JsonTableSelection {
            pointer: pointer.into(),
            shape: JsonTableShape::RecordArray,
            columns: vec![JsonTableColumn {
                field: "tons".into(),
                output_header: "TONS".into(),
            }],
        };
        selection.validate().unwrap();
        QuarantineWorkerRequest {
            json_table: Some(selection),
            ..request()
        }
    }

    fn workbook_request(header: &str) -> QuarantineWorkerRequest {
        let selection = WorkbookSelection {
            sheet: "2025".into(),
            header_row: 1,
            first_data_row: 2,
            last_data_row: 3,
            columns: vec![WorkbookColumn {
                column: "A".into(),
                expected_header: header.into(),
                output_header: "TONS".into(),
            }],
            repeated_tables: None,
        };
        selection.validate().unwrap();
        QuarantineWorkerRequest {
            workbook: Some(selection),
            ..request()
        }
    }

    fn pdf_request(heading: &str) -> QuarantineWorkerRequest {
        let selection = PdfTableSelection {
            first_page: 1,
            last_page: 1,
            heading: heading.into(),
            first_number: None,
            header_end: "Tons".into(),
            ends: Vec::new(),
            columns: vec![PdfColumn {
                left: 0,
                right: 61_200,
                content: PdfContent::Integer,
                output_header: Some("TONS".into()),
                unit: None,
            }],
            row_column: "TONS".into(),
            row_tolerance: 400,
            no_figure: Vec::new(),
            flag: None,
            totals: None,
        };
        selection.validate().unwrap();
        QuarantineWorkerRequest {
            pdf_table: Some(selection),
            ..request()
        }
    }

    /// Build the region that production builds, with the given argv tokens appended.
    fn region(request: &QuarantineWorkerRequest, extra: &[&str]) -> Result<(), RuntimeError> {
        let input = tempfile::NamedTempFile::new().unwrap();
        let mut spec = worker_spec(
            Path::new("/nonexistent/worker"),
            input.path(),
            request,
            1_000,
        )?;
        spec.argv
            .extend(extra.iter().map(|token| (*token).to_owned()));
        WorkerRegion::new(spec).map(|_| ())
    }

    #[test]
    fn every_flag_the_builder_emits_is_known_to_the_path_guard() {
        for request in [
            json_request("/records"),
            workbook_request("TONS/YEAR"),
            pdf_request("Tons/year"),
        ] {
            let argv = worker_argv(Path::new("/in/table"), &request).unwrap();
            let mut tokens = argv.iter();
            while let Some(flag) = tokens.next() {
                if flag == "--check-pii" {
                    continue;
                }
                let classes = [
                    is_file_flag(flag),
                    is_scalar_value_flag(flag),
                    is_json_value_flag(flag),
                ];
                assert_eq!(
                    classes.iter().filter(|known| **known).count(),
                    1,
                    "unclassed `{flag}`"
                );
                assert!(tokens.next().is_some(), "`{flag}` has no value");
            }
        }
    }

    #[test]
    fn selections_that_contain_slashes_are_data() {
        for pointer in ["", "/records", "/a/b/0/rows", "/tons~1year"] {
            region(&json_request(pointer), &[]).unwrap();
        }
        region(&workbook_request("TONS/YEAR"), &[]).unwrap();
        region(&pdf_request("Tons/year"), &[]).unwrap();
    }

    #[test]
    fn a_selection_never_admits_a_path() {
        for request in [request(), json_request("/records")] {
            for extra in [
                &["--file", "/etc/hosts"][..],
                &["--file", "../table"],
                &["--source", "/etc/hosts"],
                &["/etc/hosts"],
                &["--json-table-json", "/etc/hosts"],
                &["--json-table-json", "\"/etc/hosts\""],
                &["--json-table-json", "[\"/etc/hosts\"]"],
                &["--json-table-json", "{} /etc/hosts"],
                &["--json-table-json=/etc/hosts"],
            ] {
                let error = region(&request, extra).unwrap_err();
                assert_eq!(
                    (error.code(), error.exit_code()),
                    ("FQUARRY-REF-301", 7),
                    "{extra:?}"
                );
            }
            let error = region(&request, &["--json-table-json"]).unwrap_err();
            assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-492", 2));
        }
    }

    proptest! {
        #[test]
        fn any_rfc6901_pointer_reaches_the_worker_unchanged(
            segments in prop::collection::vec("[A-Za-z0-9/~\\\\ éß石]{0,12}", 0..=8),
        ) {
            let pointer: String = segments
                .iter()
                .map(|segment| format!("/{}", segment.replace('~', "~0").replace('/', "~1")))
                .collect();
            let request = json_request(&pointer);
            region(&request, &[]).unwrap();
            let argv = worker_argv(Path::new("/in/table"), &request).unwrap();
            let sent = decode_json_table_selection(argv.last().unwrap().as_bytes()).unwrap();
            prop_assert_eq!(sent.pointer, pointer);
        }
    }
}
