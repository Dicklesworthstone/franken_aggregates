#![forbid(unsafe_code)]
//! M0 typed reads and explicitly synthetic intake through the owned runtime.
//! Independent milestone admission and external source authentication remain pending.
pub mod basis;
pub mod catalog;
pub mod corpus_commands;
pub mod data_commands;
mod decision_example;
pub mod envelope;
pub mod forecast_commands;
pub mod parser;
mod quarantine_worker;
pub mod queries;
pub mod registry;
pub mod remedy;
pub mod rider_status;
pub mod runtime_commands;
pub mod table_claims;

use std::fs::File;
use std::io::Read;

use fquarry_wire::envelope::{
    DegradeReason, ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, NextAction, Status,
};
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorPolicy};
use fquarry_wire::{WireError, WorldRef};
use serde_json::{Value, json};

use parser::ParsedCommand;
use queries::{QueryError, QueryOutput};
use registry::Registry;

pub const MAX_INPUT_BYTES: usize = 512 * 1024;

fn base(verb: &str) -> Envelope<Value> {
    envelope::base_envelope(verb)
}

fn status(exit: ExitCode) -> Status {
    envelope::status_for_exit(exit)
}

fn tour_action() -> NextAction {
    envelope::tour_action()
}

fn failure(verb: &str, error: QueryError) -> Envelope<Value> {
    envelope::failure_envelope(verb, error)
}

pub fn encoding_failure() -> Envelope<Value> {
    envelope::encoding_failure()
}

/// A lost response after a durable intake disposition retains its recovery identity.
pub fn response_failure_exit(env: &Envelope<Value>) -> ExitCode {
    envelope::response_failure_exit(env)
}

pub fn encoding_failure_for(env: &Envelope<Value>) -> Envelope<Value> {
    envelope::encoding_failure_for(env)
}

pub fn usage(message: &str) -> Envelope<Value> {
    envelope::usage_envelope(message)
}

fn metadata(data: Value) -> QueryOutput {
    QueryOutput {
        data,
        world: WorldRef::Replay,
        synthetic: false,
        as_of: None,
        warnings: Vec::new(),
    }
}

fn declared_input_context(command: &ParsedCommand, bytes: &[u8]) -> Option<(WorldRef, bool)> {
    let (value, _): (Value, _) =
        fquarry_wire::canonical::from_strict_json(bytes, queries::QUERY_BUDGET).ok()?;
    let synthetic = value.get("synthetic")?.as_bool()?;
    let world = if command.path.starts_with("ledger ") {
        let _: fquarry_core::ids::SimRunId =
            serde_json::from_value(value.get("run")?.clone()).ok()?;
        let _: fquarry_core::ids::SimWorldId =
            serde_json::from_value(value.get("world")?.clone()).ok()?;
        return Some((WorldRef::Sim, synthetic));
    } else if command.path.starts_with("claim ") {
        value.get("cut")?.get("fields")?.get("world")?
    } else if command.path == "time cut" {
        value.get("cut")?.get("world")?
    } else {
        value.get("world")?
    };
    let world: fquarry_core::ids::WorldRef = serde_json::from_value(world.clone()).ok()?;
    Some((world.wire_world(), synthetic))
}

fn local_input(
    command: &ParsedCommand,
    provenance: &mut Option<(WorldRef, bool)>,
) -> Result<Vec<u8>, QueryError> {
    let path = command.options.get("input").ok_or_else(|| QueryError {
        code: "FQUARRY-REF-533", exit: 4,
        message: "stored-reference resolution is unavailable; use --input with the documented local JSON contract".into(),
    })?;
    if ["ref", "claim", "head", "receipt", "known-at"]
        .iter()
        .any(|name| command.options.contains_key(*name))
    {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "a local input cannot be combined with a stored reference selector".into(),
        });
    }
    let bytes = read_local_bytes(path)?;
    *provenance = declared_input_context(command, &bytes);
    Ok(bytes)
}

fn read_local_bytes(path: &str) -> Result<Vec<u8>, QueryError> {
    let io_error = |why: std::io::Error| QueryError {
        code: "FQUARRY-REF-235",
        exit: 5,
        message: format!("local input `{path}` could not be read: {why}"),
    };
    let mut bytes = Vec::new();
    if path == "-" {
        std::io::stdin()
            .lock()
            .take((MAX_INPUT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(io_error)?;
    } else {
        let metadata = std::fs::metadata(path).map_err(io_error)?;
        if !metadata.is_file() {
            return Err(QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("local input `{path}` must be a regular file"),
            });
        }
        let file = File::open(path).map_err(io_error)?;
        if !file.metadata().map_err(io_error)?.is_file() {
            return Err(QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: "local input changed file type".into(),
            });
        }
        file.take((MAX_INPUT_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(io_error)?;
    }
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(QueryError {
            code: "FQUARRY-REF-236",
            exit: 8,
            message: "local input exceeds its 512 KiB budget".into(),
        });
    }
    Ok(bytes)
}

fn unavailable() -> QueryError {
    QueryError {
        code: "FQUARRY-REF-533",
        exit: 4,
        message: "this route is registered at M0 but its integration is unavailable in this build"
            .into(),
    }
}

/// What the entry points say of the build. The first read stays short (ADR-SURF-12): `capabilities` alone lists the
/// verbs, and the others name it.
pub(crate) fn orientation_data(registry: &Registry, route: &str) -> Value {
    let mut data = json!({
        "schema":"fquarry.orientation.v1", "milestone":registry.milestone(),
        "registry":registry.digest(),
        "build_binding":"SourceAndCompilerFingerprint", "target":env!("FQUARRY_BUILD_TARGET"),
        "gate_status":"Pending", "source_authentication":"Unavailable",
        "committed_head":null, "observation_freshness":"Unknown",
        "pending_effects":null, "active_mandate":null,
        "missing_registry_rows":registry.missing_bindings(),
        "read_contracts":"fquarry robot-docs schemas",
    });
    if route == "capabilities" {
        data["verbs"] = json!(registry.verbs());
    } else {
        data["read_verbs"] = json!("fquarry capabilities --json");
    }
    if route == "triage" {
        // The tape is an input of its own, so triage knows no count.
        data["read_due_forecasts"] = json!("fquarry forecast due --tape-dir DIR --json");
    }
    if route == "doctor" {
        let absent = |because: &str| json!({"status":"Unavailable", "because":because});
        // The rest of doctor's row in §34.7. What tells this program nothing is said to be absent, never left out.
        data["parity"] = absent("the verification runner measures it, and no receipt is loaded");
        data["objectives"] = absent("no service objective is registered at M0");
        data["custody"] =
            absent("the sealer runs under its own OS user, and doctor does not ask it");
        data["witness"] = absent("witnesses belong to a forecast tape, and none is loaded");
        data["witness"]["read"] = json!("fquarry robot-docs verb forecast audit");
        (data["pins"], data["rider"]) = match rider_status::rider_status(None, None) {
            Ok(answer) => declared_pins_and_rider(&answer.data),
            Err(error) => (absent(&error.message), absent(&error.message)),
        };
    }
    data
}

/// How many pins the compiled-in rider registry declares, and how many of its workflows are admitted.
fn declared_pins_and_rider(status: &Value) -> (Value, Value) {
    let read = "fquarry policy rider-status --json";
    let rows = |name: &str| status[name].as_array().map_or(&[][..], Vec::as_slice);
    let workflows = rows("workflows").len();
    let admitted = rows("workflows")
        .iter()
        .filter(|row| row["admitted"] == true)
        .count();
    let state = if workflows > 0 && admitted == workflows {
        "Admitted"
    } else {
        "Refused"
    };
    (
        json!({
            "status":"Declared", "count":rows("pinned_targets").len().to_string(),
            "because":"the registry of this build names them; doctor does not check them", "read":read,
        }),
        json!({
            "status":state, "workflows":workflows.to_string(), "admitted":admitted.to_string(), "read":read,
        }),
    )
}

fn execute(
    registry: &Registry,
    command: &ParsedCommand,
    provenance: &mut Option<(WorldRef, bool)>,
) -> Result<QueryOutput, QueryError> {
    let row = registry.find(&command.id).ok_or_else(unavailable)?;
    if command.flags.contains("help") {
        return Ok(metadata(json!({"verb":row, "registry":registry.digest()})));
    }
    if !row.handler_available {
        return Err(unavailable());
    }
    match command.path.as_str() {
        "triage" | "doctor" | "capabilities" => {
            let mut result = metadata(orientation_data(registry, &command.path));
            if command.path == "doctor" {
                result.warnings.push(DegradeReason {
                    code:"FQUARRY-REF-309".into(),
                    summary:"no authenticated run, source watermark or independent gate receipt is loaded".into(),
                });
            }
            Ok(result)
        }
        "next" => Ok(metadata(json!({
            "available":true,"action":tour_action(),
            "reason":"inspect the read workflow and its input contracts",
        }))),
        "robot-docs tour" => Ok(metadata(json!({
            "schema":"fquarry.tour.v1",
            "steps":[
                ["fquarry","capabilities","--json"],
                ["fquarry","unit","explain","--json"],
                ["fquarry","forecast","lanes","--show-power","--json"],
                ["fquarry","robot-docs","schemas"]
            ],
            "local_input":"pass a bounded JSON file with --input FILE, or --input - for stdin",
            "synthetic_inputs":"unit, time and claim inputs are explicitly synthetic Sim data",
            "ledger_reads":"read existing initialized Sim cells without mutation or repair",
            "synthetic_intake":"initialize a new owner-provisioned Sim cell, then submit requests bound to its scenario digest",
            "intake_contracts":"fquarry robot-docs schemas",
            "admission":"independent milestone verification remains Pending",
        }))),
        "robot-docs verb" => {
            let path = command.positional.join(" ");
            if let Some(verb) = registry
                .verbs()
                .iter()
                .find(|verb| verb.path == path || verb.aliases.contains(&path))
            {
                Ok(metadata(json!({"verb":verb,"registry":registry.digest()})))
            } else if let Some(future) = registry.find_future_verb(&path) {
                // INV-SCOPE-1 / §34.7 DESIGN: a registered verb above the active
                // milestone is exposed only with its unavailable status, its
                // unlock milestone, and permitted next action `fquarry robot-docs tour`.
                Ok(metadata(json!({
                    "status": "Unavailable",
                    "available": false,
                    "verb_id": future.id,
                    "command": future.path,
                    "unlock_milestone": future.milestone,
                    "active_milestone": registry.milestone(),
                    "registry": registry.digest(),
                    "next_action": tour_action(),
                })))
            } else {
                Err(QueryError {
                    code: "FQUARRY-REF-492",
                    exit: 2,
                    message: "command is absent from the active executable registry".into(),
                })
            }
        }
        "robot-docs refusal" => {
            let code = command.positional.first().ok_or_else(unavailable)?;
            let rows = catalog::refusals().map_err(|message| QueryError {
                code: "FQUARRY-REF-534",
                exit: 8,
                message,
            })?;
            let row = rows.get(code).ok_or_else(|| QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: "unknown refusal code".into(),
            })?;
            Ok(metadata(json!({
                "refusal": row,
                "registry_digest": catalog::refusal_registry_digest(),
                "recovery_scope": "documentation-only",
                "next_action": tour_action()
            })))
        }
        "robot-docs schemas" => Ok(metadata(json!({
            "envelope":ENVELOPE_SCHEMA_V1, "exit_table":envelope::exit_table(), "argv":registry.verbs(),
            "input_schemas":["fquarry.unit-query.v1","fquarry.time-query.v1",
                "fquarry.claim-query.v1",table_claims::TABLE_QUERY_SCHEMA,
                "fquarry.ledger-query.v1","fquarry.intake.v1"],
            "unit_example":catalog::unit_example(),
            "time_example":catalog::time_example(),
            "synthetic_intake":runtime_commands::input_contracts(),
            "claim_decision":{
                "optional_field":"decision",
                "fields":["root","expected_root","requirements","sources","threshold","evidence_study"],
                "requirements":["scope","material_bindings","variants","probability_law","evidence","zero_sensitivity_proofs"],
                "view":["claim","explain","--show-flip"],
                "scope":"caller-supplied synthetic Sim, explicit finite joint worlds",
                "evidence_study":{
                    "optional":true,
                    "fields":["expected_root","evidence","study"],
                    "criteria":["MinimaxExpectedRegret","WorstRealization"],
                    "policy_class":"DeterministicObservable",
                    "output":"data.evidence_value; --show-flip also includes the declared study",
                    "scope":"exact conditional regret reduction; no prior, EVSI, action authority or randomized-policy optimum",
                },
                "evidence_example":catalog::evidence_decision_example(),
            },
            "data_quarantine":{
                "container_worker":"--worker-bin /absolute/path/to/fquarry-ingest (separate ingest build)",
                "worker_protocol":"fquarry.quarantine-worker.v1",
                "max_worker_input_bytes":fquarry_wire::corpus::quarantine_worker::MAX_WORKER_INPUT_BYTES,
                "max_timeout_ms":30000,
                "input":"regular local --file; source and dialect registered together",
                "workbook_table":"--workbook-table FILE selects an explicit XLSX or BIFF8 sheet, header row, data row range and columns",
                "workbook_selection_fields":["sheet","header_row","first_data_row","last_data_row","columns"],
                "workbook_column_fields":["column","expected_header","output_header"],
                "workbook_scope":"verified coordinates and headers; caller-selected range; no guessed years, formula evaluation or independent admission",
                "json_table":"--json-table FILE selects an exact JSON pointer and exhaustive native-to-output column mapping",
                "json_table_selection_fields":["pointer","shape","columns"],
                "json_table_column_fields":["field","output_header"],
                "json_table_shapes":["record_array","arcgis_feature_set","bls_series"],
                "json_table_scope":"selected response table only; exact integers and explicit null absence; no geometry interpretation, whole-service coverage or source authentication",
                "pdf_table":"--pdf-table FILE selects pages, the lines above and below one table, its columns by position and its printed totals",
                "pdf_table_selection_fields":["first_page","last_page","heading","first_number","header_end","ends","columns","row_column","row_tolerance","no_figure","flag","totals"],
                "pdf_table_column_fields":["left","right","content","output_header","unit"],
                "pdf_table_contents":["not_extracted","label","code","letter","integer","decimal"],
                "pdf_table_scope":"lengths in hundredths of a point; a word outside every column or row refuses, and so does a table that contradicts its printed totals beyond their rounding; withheld cells are never worked out",
                "assurance":"caller-supplied local bytes; no independent source or worker admission",
            },
            "corpus":corpus_commands::build_contract(),
            "data_export":data_commands::export_contract(),
            "forecast_tape":{
                "layout":"tape_header.json once sealed, roster.json, commitments/OPPORTUNITY/, witnesses/OPPORTUNITY.json with OPPORTUNITY.time.json, dispositions/OPPORTUNITY.json",
                "day1":"the project's own tape is registries/day1_tape in its source repository, and registries/witness_trust.json there is the trust root",
                "trust":"--witness-config FILE; it is never read from the tape folder, and without it no witness is checked",
                "commands":[
                    ["fquarry","forecast","due","--tape-dir","registries/day1_tape","--json"],
                    ["fquarry","forecast","show","--opportunity","rl-agg-03.wpu1321.2026-12","--tape-dir","registries/day1_tape","--json"],
                    ["fquarry","forecast","audit","--tape-dir","registries/day1_tape","--witness-config","registries/witness_trust.json","--show-vintages","--json"]
                ],
            },
            "stored_ledger":{
                "cell":"--cell /absolute/path/to/owner-provisioned-synthetic-cell",
                "selectors":["--head active","--head genesis","--head DIGEST","--receipt ORIGINAL_OCCURRENCE_OR_ALIAS"],
                "default":"active committed head; replay and named cuts are historical unless --require-current is requested",
                "configuration":"loaded from the installed scenario and checked by replay; no caller-supplied opening required",
                "authority":"current receipt access required for all cuts, including historical ones",
                "effects":"read only; no publication, writer claim, initialization or recovery",
                "export":"ledger replay --cell DIR --export-binding FILE emits replay_bundle and original resource_configuration at the selected cut",
                "export_binding_fields":["build","interpretation","class","target","synthetic"],
                "export_binding_assurance":"caller-supplied metadata; verifier expectations, trust and witness are independently provisioned",
            },
            "exact_numbers":"canonical decimal strings; ratios use reduced num/den strings",
            "unavailable_cut":{"cut_id":null,"committed_head":null,"valid_at":null,
                "known_at":null,"freshness_lag_ms":null,"completeness":"Unavailable"},
            "max_input_bytes":MAX_INPUT_BYTES,
        }))),
        "unit explain" => {
            if command.options.contains_key("input") {
                basis::explain_unit(&local_input(command, provenance)?)
            } else if command.options.contains_key("ref") || command.options.contains_key("claim") {
                Err(QueryError {
                    code: "FQUARRY-REF-533", exit: 4,
                    message: "stored quantity or claim resolution is unavailable; use --input with the documented local JSON contract".into(),
                })
            } else {
                catalog::unit_catalog(None).map(metadata)
            }
        }
        "time cut" => basis::explain_time(&local_input(command, provenance)?),
        "forecast lanes" => {
            let mut output = metadata(catalog::forecast_lanes(
                command.flags.contains("show-power"),
            )?);
            output.world = WorldRef::Reality;
            Ok(output)
        }
        "policy rider-status" => rider_status::rider_status(
            command.options.get("show-open").map(String::as_str),
            command.options.get("workflow").map(String::as_str),
        ),
        path if path.starts_with("claim ") => {
            let input = local_input(command, provenance)?;
            if table_claims::is_table_query(&input) {
                table_claims::show(path, &input)
            } else {
                queries::query_claim_with_options(path, &input, command.flags.contains("show-flip"))
            }
        }
        path if path.starts_with("ledger ") && command.options.contains_key("cell") => {
            use fquarry_runtime::intake::LedgerReadSelector;
            let invalid = |message: &str| QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: message.into(),
            };
            if command.options.contains_key("input")
                || (command.options.contains_key("head") && command.options.contains_key("receipt"))
            {
                return Err(invalid(
                    "a stored ledger read requires one selector and no --input",
                ));
            }
            let selector = if let Some(receipt) = command.options.get("receipt") {
                LedgerReadSelector::Receipt(fquarry_core::ids::OccurrenceId::new(receipt).map_err(
                    |_| invalid("--receipt must be a valid original occurrence or retry alias"),
                )?)
            } else {
                match command.options.get("head").map(String::as_str) {
                    None | Some("active") => LedgerReadSelector::Active,
                    Some("genesis") => LedgerReadSelector::Genesis,
                    Some(digest) => LedgerReadSelector::Head(
                        fquarry_wire::WireDigest::parse_hex(digest).map_err(|_| {
                            invalid("--head must be active, genesis or a canonical digest")
                        })?,
                    ),
                }
            };
            *provenance = Some((WorldRef::Sim, true));
            let export = command
                .options
                .get("export-binding")
                .map(|path| {
                    let bytes = read_local_bytes(path)?;
                    let (binding, _): (fquarry_ledger::witness::ReplayBinding, _) =
                        fquarry_wire::canonical::from_strict_json(&bytes, queries::QUERY_BUDGET)?;
                    Ok::<_, QueryError>(binding)
                })
                .transpose()?;
            queries::query_stored_ledger(
                path,
                std::path::Path::new(command.options.get("cell").expect("cell option checked")),
                &selector,
                command.flags.contains("require-current"),
                command.flags.contains("historical"),
                export.as_ref(),
            )
        }
        path if path.starts_with("ledger ") => {
            if command.options.contains_key("export-binding") {
                return Err(QueryError {
                    code: "FQUARRY-REF-492", exit: 2,
                    message: "--export-binding requires --cell; local queries carry their export binding in --input".into(),
                });
            }
            queries::query_ledger(
                path,
                &local_input(command, provenance)?,
                command.flags.contains("require-current"),
                command.flags.contains("historical"),
            )
        }
        _ => Err(unavailable()),
    }
}

pub fn run(args: &[String]) -> Envelope<Value> {
    run_with_anchor_policy(args, &ANCHOR_POLICY)
}

/// [`run`] under another rule for time proofs. The program never calls this: tests do, because the
/// live rule admits only proofs from the real Bitcoin chain.
pub fn run_with_anchor_policy(args: &[String], policy: &AnchorPolicy) -> Envelope<Value> {
    let registry = match Registry::embedded() {
        Ok(registry) => registry,
        Err(message) => {
            return failure(
                "registry",
                QueryError {
                    code: "FQUARRY-REF-534",
                    exit: 8,
                    message,
                },
            );
        }
    };
    let command = match registry.parse_detailed(args) {
        Ok(command) => command,
        Err(err) => {
            let env = match err.matched_verb {
                Some(verb_path) => envelope::known_verb_usage_envelope(&verb_path, &err.message),
                None => envelope::usage_envelope(&err.message),
            };
            return checked_next_actions(&registry, env);
        }
    };
    let mut provenance = None;
    let executed = if matches!(
        command.path.as_str(),
        "triage" | "doctor" | "capabilities" | "next"
    ) && command.options.contains_key("cell")
        && !command.flags.contains("help")
    {
        match runtime_commands::orientation(&registry, &command, &mut provenance) {
            Ok(envelope) => return checked_next_actions(&registry, envelope),
            Err(error) => Err(error),
        }
    } else if matches!(command.path.as_str(), "intake" | "action status")
        && !command.flags.contains("help")
    {
        match runtime_commands::execute(&command, &mut provenance) {
            Ok(envelope) => return checked_next_actions(&registry, envelope),
            Err(error) => Err(error),
        }
    } else if matches!(
        command.path.as_str(),
        "data license-check" | "data notice" | "data export"
    ) && !command.flags.contains("help")
    {
        match data_commands::execute(&command) {
            Ok(envelope) => return checked_next_actions(&registry, envelope),
            Err(error) => Err(error),
        }
    } else if matches!(
        command.path.as_str(),
        "data catalog"
            | "data dialect list"
            | "data quarantine"
            | "data verify"
            | "corpus build"
            | "corpus audit"
    ) && !command.flags.contains("help")
    {
        match corpus_commands::execute(&command) {
            Ok(envelope) => return checked_next_actions(&registry, envelope),
            Err(error) => Err(error),
        }
    } else if matches!(
        command.path.as_str(),
        "forecast register"
            | "forecast due"
            | "forecast show"
            | "forecast score"
            | "forecast resolve"
            | "forecast audit"
    ) && !command.flags.contains("help")
    {
        match forecast_commands::execute(&command, policy) {
            Ok(envelope) => return checked_next_actions(&registry, envelope),
            Err(error) => Err(error),
        }
    } else {
        execute(&registry, &command, &mut provenance)
    };
    let mut envelope = match executed {
        Ok(output) => {
            let mut envelope = base(&command.path);
            envelope.data = Some(output.data);
            envelope.world = output.world;
            envelope.synthetic = output.synthetic;
            envelope.as_of = output.as_of.unwrap_or_else(EvidenceCutView::unavailable);
            envelope.warnings = output.warnings;
            if !envelope.warnings.is_empty() {
                envelope.status = Status::Degraded;
                envelope.exit = ExitCode::Degraded;
                if let Some(reason) = envelope
                    .warnings
                    .iter()
                    .find(|reason| reason.code == "FQUARRY-REF-238")
                {
                    let withheld = failure(
                        &command.path,
                        QueryError {
                            code: "FQUARRY-REF-238",
                            exit: 4,
                            message: reason.summary.clone(),
                        },
                    );
                    envelope.refusal = withheld.refusal;
                    envelope.next_actions = withheld.next_actions;
                }
            }
            envelope
        }
        Err(error) => {
            let mut envelope = if error.code == parser::CLI_USAGE.code
                && !command.path.starts_with("robot-docs ")
            {
                envelope::known_verb_usage_envelope(&command.path, &error.message)
            } else {
                failure(&command.path, error)
            };
            if let Some((world, synthetic)) = provenance {
                envelope.world = world;
                envelope.synthetic = synthetic;
            }
            runtime_commands::attach_recovery(&command, &mut envelope);
            envelope
        }
    };
    if envelope.next_actions.is_empty()
        && (command.path == "next"
            || (command.path == "triage" && envelope.refusal.is_none())
            || (command.path == "robot-docs verb"
                && envelope
                    .data
                    .as_ref()
                    .and_then(|d| d.get("status"))
                    .and_then(Value::as_str)
                    == Some("Unavailable")))
    {
        envelope.next_actions.push(tour_action());
    }
    checked_next_actions(&registry, envelope)
}

fn checked_next_actions(registry: &Registry, mut env: Envelope<Value>) -> Envelope<Value> {
    // Apply G-NEXT-1 at the render boundary: every emitted recovery action must
    // parse cleanly under the exact active parser, match the active world, and
    // preserve exact original occurrence identity on attested exit-9 outcomes (`INV-SURF-3`).
    let mut ctx = remedy::RemedyScopeContext::for_world(env.world);
    if env.exit == ExitCode::DurableOutcomeUnknown
        && let Some(effect) = env.effect.as_ref()
    {
        ctx.exit9_pin = Some(remedy::Exit9RecoveryPin::sim_m0(
            effect.occurrence_id.clone(),
            None,
        ));
    }
    if env
        .next_actions
        .iter()
        .any(|action| remedy::validate_next_action(registry, action, &ctx).is_err())
    {
        env.next_actions.clear();
    }
    env
}

pub fn encode(env: &Envelope<Value>) -> Result<Vec<u8>, WireError> {
    envelope::encode_canonical(env)
}
