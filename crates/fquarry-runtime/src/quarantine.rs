//! Supervised read-only bridge into the isolated ingest closure (BD-019.03 / BD-011).

use std::collections::BTreeMap;
use std::path::Path;
use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_wire::corpus::quarantine_worker::{
    MAX_WORKER_REPLY_BYTES, QuarantineWorkerReply, QuarantineWorkerRequest, decode_worker_reply,
    WORKBOOK_SELECTION_BUDGET, JSON_TABLE_SELECTION_BUDGET,
};
use crate::intake::{ExecutionControl, RuntimeError};
use crate::supervise::{
    InterruptionTrigger, ProcessWitness, SupervisionOutcome, WorkerBudget, WorkerRegion,
    WorkerSpec, verify_supervision_witness,
};

/// Run one caller-selected ingest executable under the existing owned runtime. The
/// returned witness describes actual confinement/reaping, not independent admission.
pub fn run_quarantine_worker(
    program: &Path, input: &Path, request: &QuarantineWorkerRequest,
    control: &ExecutionControl,
) -> Result<(QuarantineWorkerReply, ProcessWitness), RuntimeError> {
    request.validate()?;
    let input_arg = input.to_str()
        .ok_or_else(|| RuntimeError::usage("quarantine input path must be valid UTF-8"))?;
    let timeout_ms = u64::try_from(control.timeout().as_millis())
        .map_err(|_| RuntimeError::usage("quarantine deadline is out of range"))?;
    let compute = ComputeBudget::new(3_000_000, 1)
        .map_err(|_| RuntimeError::usage("invalid quarantine compute budget"))?;
    let budget = WorkerBudget::from_verb_row(
        "data.quarantine", timeout_ms, 150, MAX_WORKER_REPLY_BYTES, 4096,
        0, Vec::new(), vec![input.to_path_buf()], true, compute,
    )?;
    let mut argv = vec![
        "--file".into(), input_arg.into(), "--source".into(), request.source_id.clone(),
        "--dialect".into(), request.dialect_id.clone(),
        "--content-sha256".into(), request.content_sha256.as_str().into(),
        "--registry-sha256".into(), request.dialect_registry_sha256.as_str().into(),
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
    let spec = WorkerSpec {
        program: program.to_path_buf(), argv, env: BTreeMap::new(), working_dir: None, budget,
        occurrence: OccurrenceId::new(&format!("quarantine-{}", &request.content_sha256.as_str()[..24]))?,
    };
    match WorkerRegion::new(spec)?.run(control)? {
        SupervisionOutcome::Completed { exit_code, stdout, witness, .. } => {
            verify_supervision_witness(&witness, Some(witness.pid), None, None)?;
            let reply = decode_worker_reply(&stdout, request, exit_code)?;
            Ok((reply, witness))
        }
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::WorkerNonZeroExit, stdout, witness, ..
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
