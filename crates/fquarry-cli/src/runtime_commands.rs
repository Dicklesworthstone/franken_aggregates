//! Owner-provisioned synthetic intake; requests never supply grants or openings.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fquarry_core::contract::authority::HoldState;
use fquarry_core::ids::OccurrenceId;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_runtime::intake::{self, ExecutionControl, RuntimeError, RuntimeOutput};
use fquarry_runtime::supervise::{self, InterruptionClass, WorkerBudget, WorkerSpec};
use fquarry_wire::envelope::{
    AuthenticatedEffectView, DegradeReason, Envelope, EvidenceCutView, ExitCode, MandateView,
    NextAction, ScopeKind, Status,
};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

use crate::parser::ParsedCommand;
use crate::queries::QueryError;
use crate::registry::Registry;
use crate::remedy::{RemedyScopeContext, validate_next_action};

fn usage(message: &str) -> QueryError {
    QueryError {
        code: "FQUARRY-REF-492",
        exit: 2,
        message: message.into(),
    }
}

const MAX_TIMEOUT_MS: u64 = 30_000;

fn execution_control(command: &ParsedCommand) -> Result<ExecutionControl, QueryError> {
    let milliseconds = match command.options.get("timeout-ms") {
        Some(value) => value
            .parse::<u64>()
            .ok()
            .filter(|value| *value <= MAX_TIMEOUT_MS)
            .ok_or_else(|| usage("--timeout-ms must be an integer from 0 through 30000"))?,
        None => MAX_TIMEOUT_MS,
    };
    Ok(ExecutionControl::new(Duration::from_millis(milliseconds)))
}

fn runtime_error(error: RuntimeError) -> QueryError {
    QueryError {
        code: error.code(),
        exit: error.exit_code(),
        message: error.to_string(),
    }
}

fn status_action(cell: &str, occurrence: &str) -> NextAction {
    NextAction {
        argv: vec![
            "fquarry".into(),
            "action".into(),
            "status".into(),
            "--cell".into(),
            cell.into(),
            format!("--occurrence={occurrence}"),
            "--json".into(),
        ],
        requires: ScopeKind::ScopedRead,
    }
}

fn recovery_action(cell: &str, occurrence: &str, exit: ExitCode) -> NextAction {
    if exit != ExitCode::DurableOutcomeUnknown {
        return status_action(cell, occurrence);
    }
    NextAction {
        argv: vec![
            "fquarry".into(),
            "intake".into(),
            "--cell".into(),
            cell.into(),
            "--recover".into(),
            format!("--occurrence={occurrence}"),
            "--json".into(),
        ],
        requires: ScopeKind::OwnerAction,
    }
}

pub(crate) fn orientation(
    registry: &Registry,
    command: &ParsedCommand,
    provenance: &mut Option<(WorldRef, bool)>,
) -> Result<Envelope<Value>, QueryError> {
    let cell = command
        .options
        .get("cell")
        .ok_or_else(|| usage("missing --cell DIR"))?;
    *provenance = Some((WorldRef::Sim, true));
    let overview = intake::overview(Path::new(cell)).map_err(runtime_error)?;
    let mut envelope = if overview.recovery_required {
        crate::failure(
            &command.path,
            QueryError {
                code: "FQUARRY-REF-238",
                exit: 4,
                message:
                    "cell recovery is required before its current resources or head can be read"
                        .into(),
            },
        )
    } else {
        crate::base(&command.path)
    };
    envelope.world = overview.world.wire_world();
    envelope.synthetic = true;
    envelope.mandate = Some(MandateView {
        mandate_id: overview.mandate,
        principal: overview.principal,
        scope: "OwnerProvisionedSyntheticScenario".into(),
    });
    // An empty cell is a real verified state, but it has no committed frame to name. Its cut stays
    // in `data.cut`, as `ledger show` at genesis does, and `as_of` stays unavailable.
    if let Some(head) = overview.data["committed_head"]["digest"].as_str() {
        envelope.as_of = EvidenceCutView {
            cut_id: overview.data["cut"].as_str().map(str::to_owned),
            committed_head: Some(head.to_owned()),
            valid_at: None,
            known_at: None,
            freshness_lag_ms: None,
            completeness: "LocalSyntheticJournal".into(),
        };
    }
    let (mut action, mut reason) = if overview.recovery_required {
        (
            overview.next_occurrence.as_ref().map(|occurrence| {
                recovery_action(cell, occurrence.as_str(), ExitCode::DurableOutcomeUnknown)
            }),
            if overview.next_occurrence.is_some() {
                "resolve the original pending publication before preparing another effect"
            } else {
                "recovery is required but no validated-format original occurrence is available; no replacement identity is suggested"
            },
        )
    } else if let Some(occurrence) = &overview.next_occurrence {
        (
            Some(status_action(cell, occurrence.as_str())),
            "inspect the original receipt and its current resource state before proposing a successor",
        )
    } else if overview.obligation_hold != HoldState::Clear {
        (
            Some(NextAction {
                argv: vec![
                    "fquarry".into(),
                    "robot-docs".into(),
                    "refusal".into(),
                    "FQUARRY-REF-305".into(),
                ],
                requires: ScopeKind::PublicRead,
            }),
            "modeled obligations block new effects; inspect the evidence requirements",
        )
    } else {
        (
            Some(NextAction {
                argv: vec![
                    "fquarry".into(),
                    "robot-docs".into(),
                    "verb".into(),
                    "intake".into(),
                ],
                requires: ScopeKind::PublicRead,
            }),
            "the verified cell has no recorded effect; inspect the intake contract before preparing an intent",
        )
    };
    let action_scope = RemedyScopeContext::for_world(envelope.world);
    if action
        .as_ref()
        .is_some_and(|candidate| validate_next_action(registry, candidate, &action_scope).is_err())
    {
        action = None;
        reason = "the original receipt identity or cell path cannot be represented by the admitted action policy; no substitute action is suggested";
    }
    let mut data = crate::orientation_data(registry, &command.path);
    let fields = data
        .as_object_mut()
        .expect("orientation metadata is an object");
    for (key, value) in overview
        .data
        .as_object()
        .expect("cell overview is an object")
    {
        let name = if key == "schema" {
            "cell_state_schema"
        } else {
            key.as_str()
        };
        fields.insert(name.to_owned(), value.clone());
    }
    data["active_mandate"] = json!(envelope.mandate);
    data["available"] = json!(action.is_some());
    data["action"] = json!(action);
    data["reason"] = json!(reason);
    envelope.next_actions = action.into_iter().collect();
    if command.path == "doctor" {
        envelope.status = Status::Degraded;
        envelope.exit = ExitCode::Degraded;
        envelope.warnings.push(DegradeReason {
            code: "FQUARRY-REF-309".into(),
            summary: "local synthetic replay does not establish external source freshness or independent runtime and milestone admission".into(),
        });
    }
    if overview.obligation_hold != HoldState::Clear {
        envelope.status = Status::Degraded;
        envelope.exit = ExitCode::Degraded;
        envelope.warnings.push(DegradeReason {
            code: "FQUARRY-REF-305".into(),
            summary: "modeled obligation evidence withholds new admission; existing receipts remain readable".into(),
        });
    }
    envelope.data = Some(data);
    Ok(envelope)
}

pub(crate) fn attach_recovery(command: &ParsedCommand, envelope: &mut Envelope<Value>) {
    if !matches!(command.path.as_str(), "intake" | "action status")
        || !matches!(
            envelope.exit,
            ExitCode::DurableOutcomeUnknown | ExitCode::ConflictOrStale
        )
    {
        return;
    }
    if let (Some(cell), Some(occurrence)) = (
        command.options.get("cell"),
        command.options.get("occurrence"),
    ) {
        let target = if envelope.exit == ExitCode::DurableOutcomeUnknown {
            intake::pending_recovery_occurrence(Path::new(cell))
                .map(|id| id.as_str().to_owned())
                .unwrap_or_else(|| occurrence.clone())
        } else {
            occurrence.clone()
        };
        envelope.next_actions = vec![recovery_action(cell, &target, envelope.exit)];
    }
}

fn render_output(command: &ParsedCommand, output: RuntimeOutput) -> Envelope<Value> {
    let is_intake = command.path == "intake";
    let is_admission = is_intake && !command.flags.contains("recover");
    let mut envelope = if is_admission && output.disposition == Some(FrameDisposition::Refused) {
        crate::failure(&command.path, QueryError {
            code: "FQUARRY-REF-304", exit: 6,
            message: "the recorded request exceeds the scenario's available resources or authority limits".into(),
        })
    } else {
        crate::base(&command.path)
    };
    envelope.world = output.world.wire_world();
    envelope.synthetic = output.synthetic;
    envelope.mandate = Some(MandateView {
        mandate_id: output.mandate,
        principal: output.principal,
        scope: "OwnerProvisionedSyntheticScenario".into(),
    });
    if is_admission && output.committed {
        envelope.status = Status::CommittedSim;
        if let Some(effect) = output.data.get("effect").and_then(Value::as_str) {
            envelope.effect = Some(AuthenticatedEffectView {
                occurrence_id: output.occurrence.as_str().into(),
                domain_effect_key: effect.into(),
                disposition: "CommittedSim".into(),
            });
        }
    }
    if let Some(head) = output
        .data
        .get("head")
        .and_then(|head| head.get("digest"))
        .and_then(Value::as_str)
    {
        envelope.as_of = EvidenceCutView {
            cut_id: output
                .data
                .get("cut")
                .and_then(Value::as_str)
                .map(str::to_owned),
            committed_head: Some(head.into()),
            valid_at: None,
            known_at: None,
            freshness_lag_ms: None,
            completeness: "LocalSyntheticJournal".into(),
        };
    }
    if is_intake {
        envelope.next_actions = vec![status_action(
            &command.options["cell"],
            output.occurrence.as_str(),
        )];
    }
    envelope.data = Some(output.data);
    envelope
}

pub(crate) fn execute(
    command: &ParsedCommand,
    provenance: &mut Option<(WorldRef, bool)>,
) -> Result<Envelope<Value>, QueryError> {
    let cell = command
        .options
        .get("cell")
        .ok_or_else(|| usage("missing --cell DIR"))?;
    if !Path::new(cell).is_absolute() {
        return Err(usage("--cell must be an explicit absolute local path"));
    }
    if command.path == "intake"
        && let Some(path) = command.options.get("initialize")
    {
        let bytes = crate::read_local_bytes(path)?;
        *provenance = crate::declared_input_context(command, &bytes);
        let scenario =
            intake::provision_synthetic(Path::new(cell), &bytes).map_err(runtime_error)?;
        *provenance = Some((scenario.world.wire_world(), scenario.synthetic));
        let mut envelope = crate::base(&command.path);
        envelope.world = scenario.world.wire_world();
        envelope.synthetic = scenario.synthetic;
        envelope.status = Status::Prepared;
        envelope.data = Some(json!({
            "schema":"fquarry.intake-setup.v1", "scenario":scenario,
            "next_request":scenario.next_request,
            "next_request_unavailable_reason":scenario.next_request_unavailable_reason,
            "independent_verification":false, "gate_status":"Pending",
        }));
        return Ok(envelope);
    }

    let control = execution_control(command)?;
    let (occurrence, result) =
        if command.path == "action status" || command.flags.contains("recover") {
            let occurrence = OccurrenceId::new(
                command
                    .options
                    .get("occurrence")
                    .ok_or_else(|| usage("missing --occurrence ID"))?,
            )
            .map_err(|_| usage("invalid occurrence identity"))?;
            *provenance = Some((WorldRef::Sim, true));
            let result = if command.flags.contains("recover") {
                intake::recover_with_control(Path::new(cell), &occurrence, control)
            } else {
                intake::status(Path::new(cell), &occurrence)
            };
            (occurrence, result)
        } else {
            if !command.options.contains_key("input") {
                return Err(usage(
                    "intake requires --input FILE, --initialize FILE, or --recover --occurrence ID",
                ));
            }
            let bytes = crate::local_input(command, provenance)?;
            let request = intake::decode_request(&bytes).map_err(runtime_error)?;
            *provenance = Some((request.world.wire_world(), request.synthetic));
            if command
                .options
                .get("occurrence")
                .is_some_and(|id| id != request.identity.occurrence.as_str())
            {
                return Err(usage(
                    "--occurrence must equal the request's original occurrence",
                ));
            }
            if command.options.contains_key("worker-bin") {
                return execute_supervised(command, cell, &request, control);
            }
            let result = if command.flags.contains("withhold-ack") {
                intake::execute_and_deliver_with_control(Path::new(cell), &request, control, |_| {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::BrokenPipe,
                        "post-publication acknowledgement withheld",
                    ))
                })
            } else {
                intake::execute_with_control(Path::new(cell), &request, control)
            };
            (request.identity.occurrence, result)
        };
    Ok(match result {
        Ok(output) => render_output(command, output),
        Err(error) => {
            let mut envelope = crate::failure(&command.path, runtime_error(error));
            if let Some((world, synthetic)) = provenance {
                envelope.world = *world;
                envelope.synthetic = *synthetic;
            }
            if command.flags.contains("withhold-ack")
                && envelope.exit == ExitCode::DurableOutcomeUnknown
            {
                let target = intake::pending_recovery_occurrence(Path::new(cell))
                    .unwrap_or_else(|| occurrence.clone());
                envelope.next_actions = vec![status_action(cell, target.as_str())];
            } else if matches!(
                envelope.exit,
                ExitCode::DurableOutcomeUnknown | ExitCode::ConflictOrStale
            ) {
                let target = if envelope.exit == ExitCode::DurableOutcomeUnknown {
                    intake::pending_recovery_occurrence(Path::new(cell))
                        .unwrap_or_else(|| occurrence.clone())
                } else {
                    occurrence.clone()
                };
                envelope.next_actions = vec![recovery_action(cell, target.as_str(), envelope.exit)];
            }
            envelope
        }
    })
}

fn execute_supervised(
    command: &ParsedCommand,
    cell: &str,
    request: &intake::IntakeRequest,
    control: ExecutionControl,
) -> Result<Envelope<Value>, QueryError> {
    let worker_bin = command
        .options
        .get("worker-bin")
        .ok_or_else(|| usage("missing --worker-bin FILE"))?;
    let mode = command
        .options
        .get("worker-mode")
        .map(String::as_str)
        .unwrap_or("ok");
    let mut argv = vec!["--mode".to_owned(), mode.to_owned()];
    if let Some(sleep_ms) = command.options.get("worker-sleep-ms") {
        let _: u64 = sleep_ms
            .parse()
            .map_err(|_| usage("--worker-sleep-ms must be an unsigned integer"))?;
        argv.push("--sleep-ms".to_owned());
        argv.push(sleep_ms.clone());
    }
    let mut permitted = Vec::new();
    if let Some(pf) = command.options.get("permitted-file") {
        let path = PathBuf::from(pf);
        if !path.is_absolute() {
            return Err(usage("--permitted-file must be an absolute local path"));
        }
        permitted.push(path);
    }
    let timeout_ms = u64::try_from(control.timeout().as_millis()).unwrap_or(MAX_TIMEOUT_MS);
    let optional_worker = command.flags.contains("optional-worker");
    let withhold_ack = command.flags.contains("withhold-ack");
    let budget =
        WorkerBudget::for_intake(timeout_ms, permitted, optional_worker).map_err(runtime_error)?;
    let spec = WorkerSpec {
        program: PathBuf::from(worker_bin),
        argv,
        env: BTreeMap::new(),
        working_dir: None,
        budget,
        occurrence: request.identity.occurrence.clone(),
    };
    let supervised =
        supervise::execute_supervised_intake(Path::new(cell), request, spec, control, withhold_ack)
            .map_err(runtime_error)?;

    if let Some(output) = supervised.output {
        return Ok(render_output(command, output));
    }

    let code = supervised
        .disposition
        .refusal_code
        .unwrap_or("FQUARRY-REF-532");
    let exit = supervised.disposition.exit_code;
    let msg = match supervised.disposition.classification {
        InterruptionClass::OptionalWorkerUnavailable => {
            "optional worker unavailable before dispatch"
        }
        InterruptionClass::ProvenPreCommitAbort => {
            "supervised worker interrupted before publication barrier; durable absence proved"
        }
        InterruptionClass::PostCommitUnknown => {
            "post-publication acknowledgement unknown; query original occurrence"
        }
        InterruptionClass::PostCommitWitnessed => "supervised intake completed",
    };
    let mut envelope = crate::failure(
        &command.path,
        QueryError {
            code,
            exit,
            message: msg.into(),
        },
    );
    envelope.world = request.world.wire_world();
    envelope.synthetic = request.synthetic;
    envelope.next_actions = match supervised.disposition.classification {
        InterruptionClass::PostCommitUnknown => {
            let target = supervised
                .pending_occurrence
                .as_ref()
                .unwrap_or(&request.identity.occurrence);
            vec![status_action(cell, target.as_str())]
        }
        InterruptionClass::ProvenPreCommitAbort => vec![NextAction {
            argv: vec!["fquarry".into(), "doctor".into(), "--json".into()],
            requires: ScopeKind::ScopedRead,
        }],
        InterruptionClass::OptionalWorkerUnavailable => vec![NextAction {
            argv: vec!["fquarry".into(), "robot-docs".into(), "tour".into()],
            requires: ScopeKind::ScopedRead,
        }],
        InterruptionClass::PostCommitWitnessed => Vec::new(),
    };
    envelope.data = Some(json!({
        "schema": "fquarry.supervised-interruption.v1",
        "classification": supervised.disposition.classification,
        "committed_frame_delta": supervised.disposition.committed_frame_delta,
        "fresh_preparation_allowed": supervised.disposition.fresh_preparation_allowed,
        "fresh_occurrence_held": supervised.disposition.fresh_occurrence_held,
        "agg_time_at_head": supervised.agg_time_at_head,
        "evidence_cut_at_head": supervised.evidence_cut_at_head,
        "head_before": supervised.head_before,
        "head_after": supervised.head_after,
        "process_witness": supervised.witness,
    }));
    Ok(envelope)
}

/// Complete examples are generated by the same runtime contract used by intake.
pub fn input_contracts() -> Value {
    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder digest");
    let economic_inputs = fquarry_runtime::economics::examples();
    let mut economic_scenario = intake::scenario_example();
    economic_scenario["economic_scope"] = economic_inputs["economic_scope"].clone();
    let mut economic_fulfilment = intake::request_example(&placeholder);
    economic_fulfilment["identity"] = json!({
        "occurrence":"ticket-1","effect":"shipment-1","transition":"ticket-1",
        "phase":"Fulfilled","predecessor":"reserve-1",
    });
    economic_fulfilment["operation"] = json!({"Fulfil":{
        "amounts":{"stock":"20","slots":"15","headroom":"3"},
    }});
    economic_fulfilment["economics"] = economic_inputs["economics"].clone();
    json!({
        "scenario_example":intake::scenario_example(),
        "request_example":intake::request_example(&placeholder),
        "economic_scenario_example":economic_scenario,
        "economic_fulfilment_example":economic_fulfilment,
        "economic_binding":"initialize the economic scenario, submit its returned next_request reservation, then bind the fulfilment example to the returned scenario_digest; amounts and policy are explicit synthetic premises",
        "economic_corrections":"provide the complete replacement recognition-purpose roster and legs for the current ticket revision; the ledger derives supersession, identities, original occurrence, company and cut",
        "economic_scope":"one provisioned book coordinate, policy digest and complete two-decimal MoneyBasis; resources and exact NotBookedInFA economics share one committed journal prefix; no prices, classifications, FX or booking authority are inferred",
        "setup":["fquarry","intake","--cell","/path/to/new-cell","--initialize","scenario.json","--json"],
        "submit":["fquarry","intake","--cell","/path/to/new-cell","--input","request.json","--json"],
        "status":["fquarry","action","status","--cell","/path/to/new-cell","--occurrence","ORIGINAL_ID","--json"],
        "recover":["fquarry","intake","--cell","/path/to/new-cell","--recover","--occurrence","ORIGINAL_ID","--json"],
        "timeout_ms":{"option":"--timeout-ms", "default":"30000", "minimum":"0", "maximum":"30000",
            "scope":"submit and recover only; cooperative host deadline, not a modeled-time advance or an OS I/O watchdog",
            "expiry":"verified absent requests abort before publication; recorded retries retain their original receipt; unresolved recovery remains unknown"},
        "recovery":"resolve an interrupted publication under owner authorization with the original occurrence; no new effect is admitted",
        "binding":"setup returns next_request bound to the actual scenario, time and resource axes; it is null with next_request_unavailable_reason when the opening, authority or modeled obligations cannot admit a positive example",
        "example_policy":"a synthetic resource example, not an operating recommendation; every axis is explicit and each proposed amount respects its opening and authority ceiling; other requests still receive ordinary admission checks",
        "authority":"grants, openings and modeled obligations are fixed by separate owner setup; requests cannot replace them",
        "scope":"synthetic Sim only; no external action or milestone admission",
    })
}
