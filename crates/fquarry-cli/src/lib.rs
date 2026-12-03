#![forbid(unsafe_code)]
//! M0 typed reads and explicitly synthetic intake through the owned runtime.
//! Independent milestone admission and external source authentication remain pending.
pub mod basis;
pub mod catalog;
pub mod corpus_commands;
pub mod data_commands;
pub mod forecast_commands;
pub mod parser;
pub mod queries;
pub mod registry;
pub mod rider_status;
pub mod runtime_commands;

use std::fs::File;
use std::io::Read;

use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{
    DegradeReason, ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire,
    NextAction, RefusalKind, RefusalView, RetryClass, ScopeKind, Status,
};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WireError, WorldRef};
use serde_json::{Value, json};

use parser::ParsedCommand;
use queries::{QueryError, QueryOutput};
use registry::Registry;

pub const MAX_INPUT_BYTES: usize = 512 * 1024;

fn build_digest() -> WireDigest {
    WireDigest::parse_hex(env!("FQUARRY_BUILD_DIGEST")).expect("build script emits a digest")
}

fn base(verb: &str) -> Envelope<Value> {
    Envelope {
        schema: ENVELOPE_SCHEMA_V1.into(),
        verb: verb.into(),
        world: WorldRef::Replay,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of: EvidenceCutView::unavailable(),
        build: build_digest(),
        mandate: None,
        data: None,
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T3IsolatedOrFactsOnly,
        synthetic: false,
        next_actions: Vec::new(),
        flags: NoClaimFlags::FALSE,
    }
}

fn status(exit: ExitCode) -> Status {
    match exit {
        ExitCode::Ok => Status::Ok,
        ExitCode::Usage => Status::UsageRefused,
        ExitCode::DomainRefusal => Status::DomainRefused,
        ExitCode::Degraded => Status::Degraded,
        ExitCode::FoundationIo => Status::FoundationIoFailed,
        ExitCode::ConflictOrStale => Status::ConflictOrStale,
        ExitCode::SafetyOrAuthDenied => Status::AuthorizationDenied,
        ExitCode::VerificationFailure => Status::VerificationFailed,
        ExitCode::DurableOutcomeUnknown => Status::OutcomeUnknown,
    }
}

fn tour_action() -> NextAction {
    NextAction {
        argv: vec!["fquarry".into(), "robot-docs".into(), "tour".into()],
        requires: ScopeKind::PublicRead,
    }
}

fn failure(verb: &str, error: QueryError) -> Envelope<Value> {
    let mut envelope = base(verb);
    let (code, exit, message) = if error.exit == 9 && !matches!(verb, "intake" | "action status") {
        // Ordinary reads own no effect identity. Runtime routes retain exit 9
        // and recovery on the exact original cell and occurrence.
        (
            "FQUARRY-REF-238",
            ExitCode::Degraded,
            "the requested read cut is unavailable".to_owned(),
        )
    } else {
        (
            error.code,
            ExitCode::from_u8(error.exit).unwrap_or(ExitCode::VerificationFailure),
            error.message,
        )
    };
    envelope.exit = exit;
    envelope.status = status(exit);
    let registered = fquarry_core::refusal::RefusalCode::from_code_str(code);
    let kind = registered.map_or(RefusalKind::WireValidation, |r| r.kind());
    let retry = registered.map_or(RetryClass::NeverBlindRetry, |r| r.retry());
    let docs = registered.map_or_else(
        || format!("fquarry robot-docs refusal {code}"),
        |r| r.docs().to_string(),
    );
    envelope.refusal = Some(RefusalView {
        code: code.into(),
        kind,
        why: message.chars().take(512).collect(),
        evidence: Vec::new(),
        scope: "local-read".into(),
        reason: code.into(),
        retry,
        hint: None,
        docs,
    });
    if code == parser::CLI_USAGE.code {
        envelope.next_actions.push(tour_action());
    } else if let Some(refusal_code) = registered {
        envelope
            .next_actions
            .push(fquarry_core::refusal::robot_docs_next_action(refusal_code));
    } else {
        envelope.next_actions.push(tour_action());
    }
    envelope
}

pub fn encoding_failure() -> Envelope<Value> {
    failure(
        "render",
        QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: "response exceeds the wire contract or output budget".into(),
        },
    )
}

/// A lost response after a durable intake disposition retains its recovery identity.
pub fn response_failure_exit(envelope: &Envelope<Value>) -> ExitCode {
    if envelope.exit == ExitCode::DurableOutcomeUnknown
        || (envelope.verb == "intake"
            && envelope.data.as_ref().is_some_and(|data| {
                matches!(
                    envelope.status,
                    Status::CommittedSim | Status::ConflictOrStale
                ) || data.get("recovery").is_some()
            }))
    {
        ExitCode::DurableOutcomeUnknown
    } else {
        ExitCode::FoundationIo
    }
}

pub fn encoding_failure_for(envelope: &Envelope<Value>) -> Envelope<Value> {
    if response_failure_exit(envelope) != ExitCode::DurableOutcomeUnknown {
        return encoding_failure();
    }
    let mut failure = failure(
        &envelope.verb,
        QueryError {
            code: "FQUARRY-REF-310",
            exit: 9,
            message:
                "the durable disposition could not be delivered; query the original occurrence"
                    .into(),
        },
    );
    failure.world = envelope.world;
    failure.synthetic = envelope.synthetic;
    failure.next_actions = envelope.next_actions.clone();
    failure
}

pub fn usage(message: &str) -> Envelope<Value> {
    failure(
        "usage",
        QueryError {
            code: parser::CLI_USAGE.code,
            exit: parser::CLI_USAGE.exit,
            message: message.into(),
        },
    )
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
    if ["ref", "claim", "head", "receipt"]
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
    let io_error = |_: std::io::Error| QueryError {
        code: "FQUARRY-REF-235",
        exit: 5,
        message: "local input could not be read".into(),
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
                message: "local input must be a regular file".into(),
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
            let verbs = registry.verbs();
            let mut result = metadata(json!({
                "schema":"fquarry.orientation.v1", "milestone":registry.milestone(),
                "registry":registry.digest(), "verbs":verbs,
                "build_binding":"SourceAndCompilerFingerprint", "target":env!("FQUARRY_BUILD_TARGET"),
                "gate_status":"Pending", "source_authentication":"Unavailable",
                "committed_head":null, "observation_freshness":"Unknown",
                "pending_effects":null, "active_mandate":null,
                "missing_registry_rows":registry.missing_bindings(),
                "read_contracts":"fquarry robot-docs schemas",
            }));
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
            let verb = registry
                .verbs()
                .iter()
                .find(|verb| verb.path == path || verb.aliases.contains(&path))
                .ok_or_else(|| QueryError {
                    code: "FQUARRY-REF-492",
                    exit: 2,
                    message: "command is absent from the active executable registry".into(),
                })?;
            Ok(metadata(json!({"verb":verb,"registry":registry.digest()})))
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
            "envelope":ENVELOPE_SCHEMA_V1, "argv":registry.verbs(),
            "input_schemas":["fquarry.unit-query.v1","fquarry.time-query.v1",
                "fquarry.claim-query.v1","fquarry.ledger-query.v1","fquarry.intake.v1"],
            "unit_example":catalog::unit_example(),
            "synthetic_intake":runtime_commands::input_contracts(),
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
            queries::query_claim(path, &local_input(command, provenance)?)
        }
        path if path.starts_with("ledger ") => queries::query_ledger(
            path,
            &local_input(command, provenance)?,
            command.flags.contains("require-current"),
            command.flags.contains("historical"),
        ),
        _ => Err(unavailable()),
    }
}

pub fn run(args: &[String]) -> Envelope<Value> {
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
    let command = match registry.parse(args) {
        Ok(command) => command,
        Err(message) => return usage(&message),
    };
    let mut provenance = None;
    let executed = if matches!(command.path.as_str(), "intake" | "action status")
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
        match forecast_commands::execute(&command) {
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
                    envelope.refusal = failure(
                        &command.path,
                        QueryError {
                            code: "FQUARRY-REF-238",
                            exit: 4,
                            message: reason.summary.clone(),
                        },
                    )
                    .refusal;
                }
            }
            envelope
        }
        Err(error) => {
            let mut envelope = failure(&command.path, error);
            if let Some((world, synthetic)) = provenance {
                envelope.world = world;
                envelope.synthetic = synthetic;
            }
            runtime_commands::attach_recovery(&command, &mut envelope);
            envelope
        }
    };
    if envelope.next_actions.is_empty() && command.path == "next" {
        envelope.next_actions.push(tour_action());
    }
    checked_next_actions(&registry, envelope)
}

fn checked_next_actions(registry: &Registry, mut envelope: Envelope<Value>) -> Envelope<Value> {
    // Check emitted executable recovery against the exact parser used for intake.
    if envelope.next_actions.iter().any(|action| {
        action.argv.first().map(String::as_str) != Some("fquarry")
            || registry.parse(&action.argv[1..]).is_err()
    }) {
        envelope.next_actions.clear();
    }
    envelope
}

pub fn encode(envelope: &Envelope<Value>) -> Result<Vec<u8>, WireError> {
    envelope.to_canonical_jcs_bytes(DecodeBudget::new(
        2 * 1024 * 1024,
        4 * 1024 * 1024,
        48,
        32768,
    ))
}
