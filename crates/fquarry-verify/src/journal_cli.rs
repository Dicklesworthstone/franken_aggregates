//! Fixed-argv, bounded offline entrypoint for the independent journal checker.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode as ProcessExitCode;

use fquarry_verify::authority_replay::verify_authority_replay;
use fquarry_verify::forecast_replay::{
    ForecastReplayError, decode_forecast_input, verify_forecast_replay,
};
use fquarry_verify::gates::trust_root::{TrustRoot, TrustRootLoadError, load_trust_root};
use fquarry_verify::gates::verdict::build_operational_error_envelope;
use fquarry_verify::journal_replay::{
    JournalReplayError, JournalReplayExpectation, JournalReplayReport, REPLAY_BUDGET,
    decode_checkpoint, decode_expectation, verify_journal_replay,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::resource_replay::{decode_resource_configuration, verify_resource_replay};
use fquarry_wire::envelope::{
    ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire, Status,
};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

use super::{build_digest, emit_json_and_exit};

pub const USAGE: &str = "fquarry-verify journal --trust FILE --expect FILE --expect-digest HEX [--checkpoint FILE] [--resources FILE --resources-digest HEX [--authority-history] | --panel FILE --panel-digest HEX --releases FILE --releases-digest HEX --scorecard FILE] [--json] BUNDLE";

enum Command {
    Help { json: bool },
    Verify(Box<Args>),
}

struct Args {
    trust: PathBuf,
    expectation: PathBuf,
    expectation_digest: WireDigest,
    checkpoint: Option<PathBuf>,
    resources: Option<PinnedFile>,
    authority_history: bool,
    forecast: Option<ForecastInputs>,
    bundle: PathBuf,
}

/// A file and the digest that the caller supplies from outside the reporter's control.
type PinnedFile = (PathBuf, WireDigest);

/// Who owed which forecast, what was published, and the scores that the reporter claims.
struct ForecastInputs {
    panel: PinnedFile,
    releases: PinnedFile,
    scorecard: PathBuf,
}

struct Failure {
    code: &'static str,
    exit: ExitCode,
    message: String,
    /// The §33.5 outcome of a forecast check.
    outcome: Option<&'static str>,
}

impl Failure {
    fn new(code: &'static str, exit: ExitCode, message: impl Into<String>) -> Self {
        Self {
            code,
            exit,
            message: message.into(),
            outcome: None,
        }
    }
    fn usage(message: &str) -> Self {
        Self::new("FQUARRY-REF-492", ExitCode::Usage, message)
    }
    fn invalid(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(code, ExitCode::VerificationFailure, message)
    }
    fn io() -> Self {
        Self::new(
            "FQUARRY-REF-235",
            ExitCode::FoundationIo,
            "journal verification input could not be read",
        )
    }
}

impl From<JournalReplayError> for Failure {
    fn from(error: JournalReplayError) -> Self {
        Self::invalid(error.code(), error.to_string())
    }
}

impl From<ForecastReplayError> for Failure {
    fn from(error: ForecastReplayError) -> Self {
        let exit = ExitCode::from_u8(error.exit_code()).unwrap_or(ExitCode::VerificationFailure);
        Self {
            outcome: error.outcome(),
            ..Self::new(error.code(), exit, error.to_string())
        }
    }
}

fn parse(args: &[String]) -> Result<Command, Failure> {
    let mut options = BTreeMap::new();
    let mut bundle = None;
    let mut json_seen = false;
    let mut help_seen = false;
    let mut authority_history = false;
    let mut index = 0;
    while let Some(arg) = args.get(index) {
        match arg.as_str() {
            "--trust" | "--expect" | "--expect-digest" | "--checkpoint" | "--resources"
            | "--resources-digest" | "--panel" | "--panel-digest" | "--releases"
            | "--releases-digest" | "--scorecard" => {
                let value = args
                    .get(index + 1)
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| Failure::usage("journal option requires a value"))?;
                if options.insert(arg.as_str(), value).is_some() {
                    return Err(Failure::usage("journal option may be supplied only once"));
                }
                index += 2;
            }
            "--authority-history" => {
                if authority_history {
                    return Err(Failure::usage(
                        "--authority-history may be supplied only once",
                    ));
                }
                authority_history = true;
                index += 1;
            }
            "--json" => {
                if json_seen {
                    return Err(Failure::usage("--json may be supplied only once"));
                }
                json_seen = true;
                index += 1;
            }
            "--help" | "-h" => {
                if help_seen {
                    return Err(Failure::usage("--help may be supplied only once"));
                }
                help_seen = true;
                index += 1;
            }
            flag if flag.starts_with('-') => return Err(Failure::usage("unknown journal option")),
            path => {
                if bundle.replace(PathBuf::from(path)).is_some() {
                    return Err(Failure::usage("journal requires exactly one bundle path"));
                }
                index += 1;
            }
        }
    }
    if help_seen {
        if !options.is_empty() || bundle.is_some() || authority_history {
            return Err(Failure::usage(
                "--help may not be combined with journal verification inputs",
            ));
        }
        return Ok(Command::Help { json: json_seen });
    }
    let required = |key| {
        options
            .get(key)
            .copied()
            .ok_or_else(|| Failure::usage(USAGE))
    };
    let pinned = |file: &str, pin: &str| match (options.get(file), options.get(pin)) {
        (Some(path), Some(digest)) => WireDigest::parse_hex(digest)
            .map(|digest| Some((PathBuf::from(path), digest)))
            .map_err(|_| {
                Failure::usage(&format!("{pin} requires 64 lowercase hexadecimal digits"))
            }),
        (None, None) => Ok(None),
        _ => Err(Failure::usage(&format!(
            "{file} and {pin} must be supplied together"
        ))),
    };
    let resources = pinned("--resources", "--resources-digest")?;
    if authority_history && resources.is_none() {
        return Err(Failure::usage(
            "--authority-history requires --resources and --resources-digest",
        ));
    }
    let forecast = match (
        pinned("--panel", "--panel-digest")?,
        pinned("--releases", "--releases-digest")?,
        options.get("--scorecard"),
    ) {
        (Some(panel), Some(releases), Some(scorecard)) => Some(ForecastInputs {
            panel,
            releases,
            scorecard: PathBuf::from(scorecard),
        }),
        (None, None, None) => None,
        _ => {
            return Err(Failure::usage(
                "--panel, --releases and --scorecard must be supplied together",
            ));
        }
    };
    if forecast.is_some() && resources.is_some() {
        return Err(Failure::usage(
            "a journal is checked either for its forecasts or for its resources",
        ));
    }
    Ok(Command::Verify(Box::new(Args {
        trust: PathBuf::from(required("--trust")?),
        expectation: PathBuf::from(required("--expect")?),
        expectation_digest: WireDigest::parse_hex(required("--expect-digest")?).map_err(|_| {
            Failure::usage("--expect-digest requires 64 lowercase hexadecimal digits")
        })?,
        checkpoint: options.get("--checkpoint").map(PathBuf::from),
        resources,
        authority_history,
        forecast,
        bundle: bundle.ok_or_else(|| Failure::usage(USAGE))?,
    })))
}

/// Open once, reject symlinks/special files, and cap bytes even if a regular file
/// grows after metadata inspection. The expectation's raw digest is checked next.
fn bounded_input(path: &Path) -> Result<Vec<u8>, Failure> {
    let before = fs::symlink_metadata(path).map_err(|_| Failure::io())?;
    if !before.file_type().is_file() {
        return Err(Failure::invalid(
            "FQUARRY-REF-236",
            "journal input must be a regular non-symlink file",
        ));
    }
    if before.len() > REPLAY_BUDGET.max_encoded_bytes as u64 {
        return Err(Failure::invalid(
            "FQUARRY-REF-236",
            "journal input exceeds the 4 MiB budget",
        ));
    }
    let file = File::open(path).map_err(|_| Failure::io())?;
    let opened = file.metadata().map_err(|_| Failure::io())?;
    if !opened.file_type().is_file() {
        return Err(Failure::invalid(
            "FQUARRY-REF-236",
            "journal input changed file type",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.dev() != opened.dev() || before.ino() != opened.ino() {
            return Err(Failure::invalid(
                "FQUARRY-REF-236",
                "journal input changed during open",
            ));
        }
    }
    let mut bytes = Vec::new();
    file.take(REPLAY_BUDGET.max_encoded_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::io())?;
    if bytes.len() > REPLAY_BUDGET.max_encoded_bytes {
        return Err(Failure::invalid(
            "FQUARRY-REF-236",
            "journal input exceeds the 4 MiB budget",
        ));
    }
    Ok(bytes)
}

/// An input whose bytes have to be the ones that the caller pinned.
fn pinned_input(path: &Path, pin: &WireDigest, name: &str) -> Result<Vec<u8>, Failure> {
    let bytes = bounded_input(path)?;
    if &blake3_wire_digest(&bytes) != pin {
        return Err(Failure::invalid(
            "FQUARRY-REF-232",
            format!("{name} bytes do not match the externally supplied pin"),
        ));
    }
    Ok(bytes)
}

fn execute(args: Args) -> Result<Envelope<Value>, Failure> {
    let expected_bytes = pinned_input(&args.expectation, &args.expectation_digest, "expectation")?;
    let expected = decode_expectation(&expected_bytes)?;
    let trust = load_trust_root(&args.trust, REPLAY_BUDGET).map_err(|error| match error {
        TrustRootLoadError::PermissionDenied(_) => Failure::new(
            "FQUARRY-REF-301",
            ExitCode::SafetyOrAuthDenied,
            "trust root custody or access check failed",
        ),
        TrustRootLoadError::Io(_) => Failure::io(),
        TrustRootLoadError::Invalid(_) => {
            Failure::invalid("FQUARRY-REF-232", "trust root is invalid")
        }
    })?;
    let checkpoint = match &args.checkpoint {
        Some(path) => Some(decode_checkpoint(&bounded_input(path)?)?),
        None => None,
    };
    let checkpoint = checkpoint.as_ref();
    let bundle = bounded_input(&args.bundle)?;
    let show = |report: &JournalReplayReport, parts: &[(&str, Value)]| {
        render(&expected, &trust, &args.expectation_digest, report, parts)
    };
    if let Some(inputs) = &args.forecast {
        let (panel, releases) = (&inputs.panel, &inputs.releases);
        let report = verify_forecast_replay(
            &bundle,
            &expected,
            &trust,
            checkpoint,
            &decode_forecast_input(&pinned_input(&panel.0, &panel.1, "panel")?)?,
            &decode_forecast_input(&pinned_input(&releases.0, &releases.1, "release")?)?,
            &decode_forecast_input(&bounded_input(&inputs.scorecard)?)?,
        )?;
        return show(report.journal(), &[("forecast", json!(report))]);
    }
    let Some((path, configuration_digest)) = &args.resources else {
        let report = verify_journal_replay(&bundle, &expected, &trust, checkpoint)?;
        return show(&report, &[]);
    };
    let configuration = decode_resource_configuration(&bounded_input(path)?)?;
    if args.authority_history {
        let report = verify_authority_replay(
            &bundle,
            &expected,
            &trust,
            checkpoint,
            &configuration,
            configuration_digest,
        )?;
        let resources = report.resources();
        let parts = [
            ("resources", json!(resources)),
            ("authority", json!(report)),
        ];
        return show(resources.journal(), &parts);
    }
    let report = verify_resource_replay(
        &bundle,
        &expected,
        &trust,
        checkpoint,
        &configuration,
        configuration_digest,
    )?;
    show(report.journal(), &[("resources", json!(report))])
}

/// The journal's own report, and what else was checked under a name of its own.
fn render(
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    expectation_digest: &WireDigest,
    report: &JournalReplayReport,
    parts: &[(&str, Value)],
) -> Result<Envelope<Value>, Failure> {
    let as_of = match report.terminal() {
        Some(terminal) => EvidenceCutView {
            cut_id: Some(expected.context.cut.clone()),
            committed_head: Some(terminal.head.as_str().to_owned()),
            valid_at: None,
            known_at: None,
            freshness_lag_ms: None,
            completeness: "Unknown".into(),
        },
        None => EvidenceCutView::unavailable(),
    };
    let mut data = json!({"replay":report,"expectation_digest":expectation_digest,
        "trust_root":trust.trust_root_id,"verifier_principal":trust.verifier_principal,
        "provisioning":"CallerSuppliedExternalPinAndVerifierOwnedTrustRoot","gate_status":"Pending"});
    for (name, part) in parts {
        data[*name] = part.clone();
    }
    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.into(),
        verb: "journal replay".into(),
        world: WorldRef::Sim,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of,
        build: build_digest(),
        mandate: None,
        data: Some(data),
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T3IsolatedOrFactsOnly,
        synthetic: true,
        next_actions: Vec::new(),
        flags: NoClaimFlags::FALSE,
    };
    envelope.validate().map_err(|_| {
        Failure::invalid(
            "FQUARRY-REF-491",
            "journal replay envelope failed validation",
        )
    })?;
    Ok(envelope)
}

fn help_envelope() -> Result<Envelope<Value>, Failure> {
    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.into(),
        verb: "journal replay".into(),
        world: WorldRef::Sim,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of: EvidenceCutView::unavailable(),
        build: build_digest(),
        mandate: None,
        data: Some(json!({"usage": USAGE})),
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T3IsolatedOrFactsOnly,
        synthetic: true,
        next_actions: Vec::new(),
        flags: NoClaimFlags::FALSE,
    };
    envelope.validate().map_err(|_| {
        Failure::invalid("FQUARRY-REF-491", "journal help envelope failed validation")
    })?;
    Ok(envelope)
}

fn emit_failure(error: Failure) -> ProcessExitCode {
    match build_operational_error_envelope(error.exit, error.code, &error.message, build_digest()) {
        Ok(mut envelope) => {
            envelope.verb = "journal replay".into();
            envelope.world = WorldRef::Sim;
            envelope.synthetic = true;
            if let (Some(outcome), Some(refusal)) = (error.outcome, &mut envelope.refusal) {
                refusal.evidence.push(format!("outcome:{outcome}"));
            }
            if envelope.validate().is_err() {
                return ProcessExitCode::from(ExitCode::VerificationFailure.as_u8());
            }
            emit_json_and_exit(&envelope, error.exit)
        }
        Err(_) => ProcessExitCode::from(ExitCode::VerificationFailure.as_u8()),
    }
}

pub fn run(args: &[String]) -> ProcessExitCode {
    match parse(args) {
        Ok(Command::Help { json: false }) => {
            let mut stdout = io::stdout().lock();
            if writeln!(stdout, "Usage:\n  {USAGE}").is_err() {
                return ProcessExitCode::from(ExitCode::FoundationIo.as_u8());
            }
            ProcessExitCode::from(ExitCode::Ok.as_u8())
        }
        Ok(Command::Help { json: true }) => match help_envelope() {
            Ok(envelope) => emit_json_and_exit(&envelope, ExitCode::Ok),
            Err(error) => emit_failure(error),
        },
        Ok(Command::Verify(args)) => match execute(*args) {
            Ok(envelope) => emit_json_and_exit(&envelope, ExitCode::Ok),
            Err(error) => emit_failure(error),
        },
        Err(error) => emit_failure(error),
    }
}
