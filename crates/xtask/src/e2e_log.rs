//! `xtask e2e-log` subcommand handler (WP-02 / BD-017, plan §40.3, Lesson L18).
//!
//! Exposes a shell-callable writer (`begin`, `step`, `run`) and offline checker (`check`)
//! over `fquarry_wire::steplog` for every non-bootstrap `tests/e2e/bd-nnn.sh` script.
//!
//! `step` records caller-ASSERTED values (command, exit code, duration, digests) and never
//! executes anything. `run` executes the command itself and records what it OBSERVED, under the
//! reserved `detail.observation` key; `check --require-observed` refuses any record that `run`
//! did not write or whose declared expectation was not met, and `check --run-id` /
//! `--expect-tail` bind a log to one run so an older valid log cannot stand in for a new one.
//! `run --detail-from-stdout KEY[=/json/pointer]` copies a detail value out of the command's own
//! stdout (strict JSON, digested as `output_digests.stdout`) instead of taking it from the caller,
//! and lists the copied keys under `observation.detail_from_stdout`.
//! Limits: the log is hash-chained, not signed, so a hand-written JSONL can still imitate `run`
//! output; the binding to the build is only what `observation.program_digest` and `--input`
//! digests record.
//!
//! `script` builds the binaries an e2e script needs (`cargo build --locked`), runs the script with
//! a fresh `TMPDIR`, and prints every `steps.jsonl` / `summary.json` it left there. It exists so an
//! e2e script can run under `rch exec --clean-overlay --base <commit> -- cargo run -p xtask -- ...`
//! (exact-commit mode only admits cargo commands), instead of on a synced shared working tree that
//! carries other people's uncommitted edits.
//!
//! Wiring (owned by `CalmPanther` in `crates/xtask/`):
//! - `crates/xtask/Cargo.toml`: add `fquarry-wire = { path = "../fquarry-wire" }`
//! - `crates/xtask/src/lib.rs`: add `pub mod e2e_log;`
//! - `crates/xtask/src/allowlist.rs`: register `e2e-log` with owner/consumer/gate/kill_criterion
//! - `crates/xtask/src/main.rs`: dispatch `"e2e-log" => xtask::e2e_log::run_cli(&args[1..])`
//!
//! Exit codes (§12.4): 0 = OK, 2 = CLI usage (`FQUARRY-REF-492`), 5 = I/O error,
//! 8 = verification / step-log defect or wire validation failure.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{ExitCode, is_valid_refusal_code};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::steplog::{
    StepLogWriter, StepRecord, StepRecordInput, StepRoster, blake3_digest, check_jsonl_str,
    genesis_prev,
};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_IO: i32 = 5;
const EXIT_VERIFY: i32 = 8;

/// Detail key holding what `e2e-log run` observed; `step` and callers may not supply it.
const OBSERVATION_KEY: &str = "observation";
/// `observation.by` marker written only by `e2e-log run`.
const OBSERVED_BY: &str = "xtask e2e-log run";
/// Every `e2e-log run` flag takes exactly one value.
const RUN_VALUE_FLAGS: [&str; 13] = [
    "--log",
    "--roster",
    "--run-id",
    "--step",
    "--world",
    "--expect-exit",
    "--expect-refusal",
    "--stdout-file",
    "--stderr-file",
    "--output",
    "--input",
    "--detail-json",
    "--detail-from-stdout",
];

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

/// Entry point dispatched from `xtask` main for `xtask e2e-log <begin|step|run|check|script> ...`.
pub fn run_cli(args: &[String]) -> i32 {
    let Some(subcmd) = args.first().map(String::as_str) else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "missing subcommand for `e2e-log` (expected begin|step|run|check|script)",
        );
        return EXIT_USAGE;
    };
    match subcmd {
        "begin" => cmd_begin(&args[1..]),
        "step" => cmd_step(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "script" => cmd_script(&args[1..]),
        "--help" | "-h" | "help" => {
            println!("Usage:");
            println!("  xtask e2e-log begin --log <FILE> --roster <FILE> --run-id <ID>");
            println!(
                "  xtask e2e-log step  --log <FILE> --roster <FILE> --run-id <ID> --step <NAME>"
            );
            println!(
                "                      --world <Sim|Replay|Shadow|Reality> --command <CMD> [--argv-digest <HEX>]"
            );
            println!(
                "                      --exit-code <0|2..=9> [--refusal-code <CODE>] --duration-ms <U128>"
            );
            println!(
                "                      [--output-digest <K=HEX>]... [--output-digests-json <JSON>] [--detail-json <JSON>]"
            );
            println!(
                "  xtask e2e-log run   --log <FILE> --roster <FILE> --run-id <ID> --step <NAME>"
            );
            println!(
                "                      --world <Sim|Replay|Shadow|Reality> --expect-exit <0|2..=9> [--expect-refusal <CODE>]"
            );
            println!(
                "                      [--input <K=PATH>]... [--output <K=PATH>]... [--stdout-file <FILE>] [--stderr-file <FILE>]"
            );
            println!(
                "                      [--detail-json <JSON>] [--detail-from-stdout <KEY[=/POINTER]>]... -- <PROGRAM> [ARG]..."
            );
            println!(
                "  xtask e2e-log check <LOG> --roster <FILE> [--run-id <ID>] [--expect-tail <HEX>] [--require-observed]"
            );
            println!(
                "  xtask e2e-log script [--package <P>]... [--bin <B>]... [--example <E>]... -- <SCRIPT> [ARG]..."
            );
            EXIT_OK
        }
        other => {
            emit_error(
                EXIT_USAGE,
                Some("FQUARRY-REF-492"),
                &format!(
                    "unknown `e2e-log` subcommand `{other}` (expected begin|step|run|check|script)"
                ),
            );
            EXIT_USAGE
        }
    }
}

fn cmd_begin(args: &[String]) -> i32 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;
    let mut run_id: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--log" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--log`",
                    );
                    return EXIT_USAGE;
                };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--roster`",
                    );
                    return EXIT_USAGE;
                };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--run-id" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--run-id`",
                    );
                    return EXIT_USAGE;
                };
                run_id = Some(v.clone());
                i += 2;
            }
            other => {
                emit_error(
                    EXIT_USAGE,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown flag `{other}` for `e2e-log begin`"),
                );
                return EXIT_USAGE;
            }
        }
    }

    let (Some(log_path), Some(roster_path), Some(run_id)) = (log_path, roster_path, run_id) else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log begin` requires --log <FILE> --roster <FILE> --run-id <ID>",
        );
        return EXIT_USAGE;
    };

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            emit_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };
    let roster_digest = match roster.roster_digest(budget()) {
        Ok(d) => d,
        Err(e) => {
            emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
            return i32::from(e.exit_code);
        }
    };
    let genesis_digest = match genesis_prev(&run_id, &roster_digest, budget()) {
        Ok(d) => d,
        Err(e) => {
            emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
            return i32::from(e.exit_code);
        }
    };

    if let Some(parent) = log_path.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = fs::create_dir_all(parent)
    {
        emit_error(
            EXIT_IO,
            None,
            &format!("failed creating log parent dir: {e}"),
        );
        return EXIT_IO;
    }
    if let Err(e) = fs::write(&log_path, "") {
        emit_error(EXIT_IO, None, &format!("failed initializing log file: {e}"));
        return EXIT_IO;
    }

    let out = json!({
        "status": "begun",
        "run_id": run_id,
        "roster_id": roster.roster_id,
        "roster_digest": roster_digest.as_str(),
        "genesis_digest": genesis_digest.as_str(),
        "declared_steps": roster.steps.len().to_string(),
    });
    emit_json(&out);
    EXIT_OK
}

fn cmd_step(args: &[String]) -> i32 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;
    let mut run_id: Option<String> = None;
    let mut step_name: Option<String> = None;
    let mut world: Option<WorldRef> = None;
    let mut command: Option<String> = None;
    let mut argv_digest: Option<WireDigest> = None;
    let mut exit_code: Option<ExitCode> = None;
    let mut refusal_code: Option<String> = None;
    let mut duration_ms: Option<ExactU128> = None;
    let mut output_digests: BTreeMap<String, WireDigest> = BTreeMap::new();
    let mut detail: BTreeMap<String, Value> = BTreeMap::new();

    let mut i = 0usize;
    while i < args.len() {
        let flag = args[i].as_str();
        let next = |idx: usize| -> Result<&str, i32> {
            args.get(idx + 1).map(String::as_str).ok_or_else(|| {
                emit_error(
                    EXIT_USAGE,
                    Some("FQUARRY-REF-492"),
                    &format!("missing value for `{flag}`"),
                );
                EXIT_USAGE
            })
        };
        match flag {
            "--log" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--run-id" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                run_id = Some(v.to_string());
                i += 2;
            }
            "--step" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                step_name = Some(v.to_string());
                i += 2;
            }
            "--world" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                match WorldRef::parse_tag(v) {
                    Ok(w) => world = Some(w),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--command" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                command = Some(v.to_string());
                i += 2;
            }
            "--argv-digest" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                match WireDigest::parse_hex(v) {
                    Ok(d) => argv_digest = Some(d),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--exit-code" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                let parsed: u8 = match v.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        emit_error(
                            EXIT_USAGE,
                            Some("FQUARRY-REF-492"),
                            &format!("invalid `--exit-code` `{v}`"),
                        );
                        return EXIT_USAGE;
                    }
                };
                match ExitCode::from_u8(parsed) {
                    Ok(ec) => exit_code = Some(ec),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--refusal-code" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                if !v.is_empty() && v != "null" && v != "NONE" {
                    refusal_code = Some(v.to_string());
                }
                i += 2;
            }
            "--duration-ms" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                match ExactU128::parse_canonical(v) {
                    Ok(d) => duration_ms = Some(d),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--output-digest" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                let Some((k, hex)) = v.split_once('=') else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "`--output-digest` expects KEY=64_HEX",
                    );
                    return EXIT_USAGE;
                };
                match WireDigest::parse_hex(hex) {
                    Ok(d) => {
                        output_digests.insert(k.to_string(), d);
                    }
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--output-digests-json" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                match from_strict_json::<BTreeMap<String, WireDigest>>(v.as_bytes(), budget()) {
                    Ok((map, _)) => output_digests.extend(map),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--detail-json" => {
                let Ok(v) = next(i) else { return EXIT_USAGE };
                match from_strict_json::<BTreeMap<String, Value>>(v.as_bytes(), budget()) {
                    Ok((map, _)) => detail = map,
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            other => {
                emit_error(
                    EXIT_USAGE,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown flag `{other}` for `e2e-log step`"),
                );
                return EXIT_USAGE;
            }
        }
    }

    let (
        Some(log_path),
        Some(roster_path),
        Some(run_id),
        Some(step_name),
        Some(world),
        Some(command),
        Some(exit_code),
        Some(duration_ms),
    ) = (
        log_path,
        roster_path,
        run_id,
        step_name,
        world,
        command,
        exit_code,
        duration_ms,
    )
    else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log step` requires --log --roster --run-id --step --world --command --exit-code --duration-ms",
        );
        return EXIT_USAGE;
    };

    if detail.contains_key(OBSERVATION_KEY) {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            &format!(
                "detail key `{OBSERVATION_KEY}` is reserved for `e2e-log run`; `step` records caller-asserted values"
            ),
        );
        return EXIT_USAGE;
    }

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            emit_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };

    let argv_d = argv_digest.unwrap_or_else(|| blake3_digest(command.as_bytes()));
    let input = StepRecordInput {
        step: step_name,
        world,
        command,
        argv_digest: argv_d,
        exit_code,
        refusal_code,
        duration_ms,
        output_digests,
        detail,
    };

    match append_record(&log_path, roster, run_id, input) {
        Ok(appended) => {
            emit_json(&appended.status_json());
            EXIT_OK
        }
        Err(code) => code,
    }
}

/// Result of appending one record, echoed to stdout as the step's JSON status.
struct Appended {
    seq: String,
    step: String,
    prev: String,
    record_digest: String,
}

impl Appended {
    fn status_json(&self) -> Value {
        json!({
            "status": "recorded",
            "seq": self.seq,
            "step": self.step,
            "prev": self.prev,
            "record_digest": self.record_digest,
        })
    }
}

/// Read the existing log (empty when absent), emitting the I/O error on failure.
fn read_existing_log(log_path: &Path) -> Result<String, i32> {
    if !log_path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(log_path).map_err(|e| {
        emit_error(EXIT_IO, None, &format!("failed reading existing log: {e}"));
        EXIT_IO
    })
}

fn existing_log_lines(existing_raw: &str) -> Vec<&str> {
    if existing_raw.is_empty() {
        Vec::new()
    } else {
        existing_raw
            .strip_suffix('\n')
            .unwrap_or(existing_raw)
            .split('\n')
            .collect()
    }
}

/// Resume the log's hash chain (re-validating every existing record) and append `input`.
fn append_record(
    log_path: &Path,
    roster: StepRoster,
    run_id: String,
    input: StepRecordInput,
) -> Result<Appended, i32> {
    let existing_raw = read_existing_log(log_path)?;
    let existing_lines = existing_log_lines(&existing_raw);
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|e| {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed opening log for append: {e}"),
            );
            EXIT_IO
        })?;
    let mut writer =
        StepLogWriter::resume_from_existing(file, run_id, roster, &existing_lines, budget())
            .map_err(|e| {
                emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                i32::from(e.exit_code)
            })?;
    let rec = writer.write_step(input).map_err(|e| {
        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
        i32::from(e.exit_code)
    })?;
    Ok(Appended {
        seq: rec.seq.to_canonical_string(),
        step: rec.step,
        prev: rec.prev.as_str().to_owned(),
        record_digest: writer.last_digest().as_str().to_owned(),
    })
}

/// Validate that `input` would be accepted as the log's next record without writing anything,
/// so `run` refuses an undeclared, out-of-order, wrong-world or incomplete step before it
/// executes the command.
fn preflight_record(
    log_path: &Path,
    roster: &StepRoster,
    run_id: &str,
    input: StepRecordInput,
) -> Result<(), i32> {
    let existing_raw = read_existing_log(log_path)?;
    let existing_lines = existing_log_lines(&existing_raw);
    let mut writer = StepLogWriter::resume_from_existing(
        Vec::new(),
        run_id.to_owned(),
        roster.clone(),
        &existing_lines,
        budget(),
    )
    .map_err(|e| {
        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
        i32::from(e.exit_code)
    })?;
    writer.write_step(input).map(|_| ()).map_err(|e| {
        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
        i32::from(e.exit_code)
    })
}

/// `xtask e2e-log run`: execute the step's command and record what was OBSERVED (exit code,
/// wall-clock duration, argv digest, stdout/stderr digests, declared output-file digests, and
/// the executed program's digest) instead of caller-asserted values.
fn cmd_run(args: &[String]) -> i32 {
    let Some(sep) = args.iter().position(|a| a == "--") else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log run` requires `-- <PROGRAM> [ARG]...` after its flags",
        );
        return EXIT_USAGE;
    };
    let (flags, argv) = (&args[..sep], &args[sep + 1..]);
    if argv.first().is_none_or(String::is_empty) {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log run` requires a program after `--`",
        );
        return EXIT_USAGE;
    }

    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;
    let mut run_id: Option<String> = None;
    let mut step_name: Option<String> = None;
    let mut world: Option<WorldRef> = None;
    let mut expect_exit: Option<ExitCode> = None;
    let mut expect_refusal: Option<String> = None;
    let mut stdout_file: Option<PathBuf> = None;
    let mut stderr_file: Option<PathBuf> = None;
    let mut outputs: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut inputs: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut detail: BTreeMap<String, Value> = BTreeMap::new();
    let mut detail_from_stdout: BTreeMap<String, String> = BTreeMap::new();

    let mut i = 0usize;
    while i < flags.len() {
        let flag = flags[i].as_str();
        if !RUN_VALUE_FLAGS.contains(&flag) {
            emit_error(
                EXIT_USAGE,
                Some("FQUARRY-REF-492"),
                &format!("unknown flag `{flag}` for `e2e-log run`"),
            );
            return EXIT_USAGE;
        }
        let Some(v) = flags.get(i + 1).map(String::as_str) else {
            emit_error(
                EXIT_USAGE,
                Some("FQUARRY-REF-492"),
                &format!("missing value for `{flag}`"),
            );
            return EXIT_USAGE;
        };
        match flag {
            "--log" => log_path = Some(PathBuf::from(v)),
            "--roster" => roster_path = Some(PathBuf::from(v)),
            "--run-id" => run_id = Some(v.to_string()),
            "--step" => step_name = Some(v.to_string()),
            "--world" => match WorldRef::parse_tag(v) {
                Ok(w) => world = Some(w),
                Err(e) => {
                    emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                    return i32::from(e.exit_code);
                }
            },
            "--expect-exit" => {
                let Ok(raw) = v.parse::<u8>() else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("invalid `--expect-exit` `{v}`"),
                    );
                    return EXIT_USAGE;
                };
                match ExitCode::from_u8(raw) {
                    Ok(ec) => expect_exit = Some(ec),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
            }
            "--expect-refusal" => {
                if !is_valid_refusal_code(v) {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("`--expect-refusal` `{v}` is not a `FQUARRY-REF-nnn` code"),
                    );
                    return EXIT_USAGE;
                }
                expect_refusal = Some(v.to_string());
            }
            "--stdout-file" => stdout_file = Some(PathBuf::from(v)),
            "--stderr-file" => stderr_file = Some(PathBuf::from(v)),
            "--output" | "--input" => {
                let Some((key, path)) = v.split_once('=').filter(|(k, p)| {
                    !k.is_empty() && !p.is_empty() && !k.contains(char::is_whitespace)
                }) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("`{flag}` expects NAME=PATH, got `{v}`"),
                    );
                    return EXIT_USAGE;
                };
                let is_output = flag == "--output";
                if is_output && (key == "stdout" || key == "stderr") {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("output name `{key}` is reserved for the captured stream"),
                    );
                    return EXIT_USAGE;
                }
                let map = if is_output { &mut outputs } else { &mut inputs };
                if map.insert(key.to_string(), PathBuf::from(path)).is_some() {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("duplicate `{flag}` name `{key}`"),
                    );
                    return EXIT_USAGE;
                }
            }
            "--detail-json" => {
                match from_strict_json::<BTreeMap<String, Value>>(v.as_bytes(), budget()) {
                    Ok((map, _)) => detail = map,
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
            }
            "--detail-from-stdout" => {
                let (key, pointer) = match v.split_once('=') {
                    Some((k, p)) => (k, p.to_string()),
                    None => (v, format!("/{v}")),
                };
                let key_ok = !key.is_empty()
                    && key != OBSERVATION_KEY
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "_.:-".contains(c));
                if !key_ok || !(pointer.is_empty() || pointer.starts_with('/')) {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!(
                            "`--detail-from-stdout` expects KEY or KEY=/json/pointer (KEY of [A-Za-z0-9_.:-], not `{OBSERVATION_KEY}`), got `{v}`"
                        ),
                    );
                    return EXIT_USAGE;
                }
                if detail_from_stdout
                    .insert(key.to_string(), pointer)
                    .is_some()
                {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        &format!("duplicate `--detail-from-stdout` key `{key}`"),
                    );
                    return EXIT_USAGE;
                }
            }
            _ => unreachable!("flag membership checked against RUN_VALUE_FLAGS"),
        }
        i += 2;
    }

    let (
        Some(log_path),
        Some(roster_path),
        Some(run_id),
        Some(step_name),
        Some(world),
        Some(expect_exit),
    ) = (log_path, roster_path, run_id, step_name, world, expect_exit)
    else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log run` requires --log --roster --run-id --step --world --expect-exit and `-- <PROGRAM> [ARG]...`",
        );
        return EXIT_USAGE;
    };
    if detail.contains_key(OBSERVATION_KEY) {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            &format!("detail key `{OBSERVATION_KEY}` is written by `e2e-log run` itself"),
        );
        return EXIT_USAGE;
    }
    if let Some(key) = detail_from_stdout.keys().find(|k| detail.contains_key(*k)) {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            &format!("detail key `{key}` is given by both --detail-json and --detail-from-stdout"),
        );
        return EXIT_USAGE;
    }

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            emit_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };

    // Everything bound before execution: the program actually executed and its digest, the
    // declared inputs' digests, and the exact argv.
    let Some(program_path) = resolve_program(&argv[0]) else {
        emit_error(
            EXIT_IO,
            None,
            &format!("program `{}` not found or not executable", argv[0]),
        );
        return EXIT_IO;
    };
    let program_digest = match fs::read(&program_path) {
        Ok(bytes) => blake3_digest(&bytes),
        Err(e) => {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed reading program `{}`: {e}", program_path.display()),
            );
            return EXIT_IO;
        }
    };
    let mut input_digests = serde_json::Map::new();
    for (name, path) in &inputs {
        match fs::read(path) {
            Ok(bytes) => {
                input_digests.insert(
                    name.clone(),
                    Value::String(blake3_digest(&bytes).as_str().to_owned()),
                );
            }
            Err(e) => {
                emit_error(
                    EXIT_IO,
                    None,
                    &format!("failed reading input `{name}` at `{}`: {e}", path.display()),
                );
                return EXIT_IO;
            }
        }
    }
    let argv_digest = match to_jcs_bytes(&argv, budget()) {
        Ok(bytes) => blake3_digest(&bytes),
        Err(e) => {
            emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
            return i32::from(e.exit_code);
        }
    };
    let command = shell_join(argv);
    let observation = |met: bool| -> Value {
        let mut obs = json!({
            "by": OBSERVED_BY,
            "program_path": program_path.display().to_string(),
            "program_digest": program_digest.as_str(),
            "input_digests": Value::Object(input_digests.clone()),
            "expected_exit": expect_exit.as_u8(),
            "expected_refusal": expect_refusal,
            "expectation_met": met,
        });
        if !detail_from_stdout.is_empty()
            && let Value::Object(map) = &mut obs
        {
            map.insert("detail_from_stdout".into(), json!(detail_from_stdout));
        }
        obs
    };

    // Refuse a step the log would reject BEFORE running anything. Keys read from stdout are
    // present (as null) so the roster's required-detail check sees them.
    let mut preflight_detail = detail.clone();
    for key in detail_from_stdout.keys() {
        preflight_detail.insert(key.clone(), Value::Null);
    }
    preflight_detail.insert(OBSERVATION_KEY.to_owned(), observation(true));
    let preflight = StepRecordInput {
        step: step_name.clone(),
        world,
        command: command.clone(),
        argv_digest: argv_digest.clone(),
        exit_code: expect_exit,
        refusal_code: None,
        duration_ms: ExactU128(0),
        output_digests: BTreeMap::new(),
        detail: preflight_detail,
    };
    if let Err(code) = preflight_record(&log_path, &roster, &run_id, preflight) {
        return code;
    }

    let mut child = Command::new(&program_path);
    child.args(&argv[1..]).stdin(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        child.arg0(&argv[0]);
    }
    let started = Instant::now();
    let output = match child.output() {
        Ok(o) => o,
        Err(e) => {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed executing `{}`: {e}", program_path.display()),
            );
            return EXIT_IO;
        }
    };
    let duration_ms = ExactU128(started.elapsed().as_millis());

    for (path, bytes) in [
        (&stdout_file, &output.stdout),
        (&stderr_file, &output.stderr),
    ] {
        if let Some(path) = path
            && let Err(e) = fs::write(path, bytes)
        {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed saving captured stream to `{}`: {e}", path.display()),
            );
            return EXIT_IO;
        }
    }

    let observed_exit = match output
        .status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .map(ExitCode::from_u8)
    {
        Some(Ok(ec)) => ec,
        _ => {
            emit_error(
                EXIT_VERIFY,
                None,
                &format!(
                    "step `{step_name}` ended with {} (not a §12.4 exit code 0 or 2..=9); nothing recorded",
                    output.status
                ),
            );
            return EXIT_VERIFY;
        }
    };

    let mut output_digests = BTreeMap::new();
    output_digests.insert("stdout".to_owned(), blake3_digest(&output.stdout));
    output_digests.insert("stderr".to_owned(), blake3_digest(&output.stderr));
    for (name, path) in &outputs {
        match fs::read(path) {
            Ok(bytes) => {
                output_digests.insert(name.clone(), blake3_digest(&bytes));
            }
            Err(e) => {
                emit_error(
                    EXIT_VERIFY,
                    None,
                    &format!(
                        "step `{step_name}` did not produce declared output `{name}` at `{}`: {e}; nothing recorded",
                        path.display()
                    ),
                );
                return EXIT_VERIFY;
            }
        }
    }

    if !detail_from_stdout.is_empty() {
        let parsed = match from_strict_json::<Value>(&output.stdout, budget()) {
            Ok((value, _)) => value,
            Err(e) => {
                emit_error(
                    EXIT_VERIFY,
                    None,
                    &format!(
                        "step `{step_name}` stdout is not strict JSON ({}), so --detail-from-stdout cannot be read; nothing recorded",
                        e.message
                    ),
                );
                return EXIT_VERIFY;
            }
        };
        for (key, pointer) in &detail_from_stdout {
            let Some(value) = parsed.pointer(pointer) else {
                emit_error(
                    EXIT_VERIFY,
                    None,
                    &format!(
                        "step `{step_name}` stdout has no value at `{pointer}` for detail `{key}`; nothing recorded"
                    ),
                );
                return EXIT_VERIFY;
            };
            detail.insert(key.clone(), value.clone());
        }
    }

    let refusal_observed = expect_refusal.as_deref().is_some_and(|code| {
        contains_bytes(&output.stdout, code.as_bytes())
            || contains_bytes(&output.stderr, code.as_bytes())
    });
    let refusal_code = if refusal_observed {
        expect_refusal.clone()
    } else {
        None
    };
    let met = observed_exit == expect_exit && (expect_refusal.is_none() || refusal_observed);
    detail.insert(OBSERVATION_KEY.to_owned(), observation(met));

    let input = StepRecordInput {
        step: step_name,
        world,
        command,
        argv_digest,
        exit_code: observed_exit,
        refusal_code,
        duration_ms,
        output_digests,
        detail,
    };
    match append_record(&log_path, roster, run_id, input) {
        Ok(appended) => {
            let mut status = appended.status_json();
            if let Value::Object(map) = &mut status {
                map.insert("exit_code".into(), json!(observed_exit.as_u8()));
                map.insert("expected_exit".into(), json!(expect_exit.as_u8()));
                map.insert("refusal_observed".into(), json!(refusal_observed));
                map.insert(
                    "duration_ms".into(),
                    json!(duration_ms.to_canonical_string()),
                );
                map.insert(
                    "expectation".into(),
                    json!(if met { "met" } else { "mismatch" }),
                );
            }
            emit_json(&status);
            if met { EXIT_OK } else { EXIT_VERIFY }
        }
        Err(code) => code,
    }
}

/// `e2e-log script`: build the named cargo targets, run the e2e script with stdin closed and a fresh
/// `TMPDIR`, then print the step logs and summaries it wrote there. Exits with the script's exit
/// code (1 if it was killed by a signal), 5 if the build or the launch failed.
fn cmd_script(args: &[String]) -> i32 {
    let Some(sep) = args.iter().position(|a| a == "--") else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log script` requires `-- <SCRIPT> [ARG]...` after its flags",
        );
        return EXIT_USAGE;
    };
    let (flags, script) = (&args[..sep], &args[sep + 1..]);
    let Some(script_path) = script.first().filter(|s| !s.is_empty()) else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log script` requires a script after `--`",
        );
        return EXIT_USAGE;
    };
    let mut build_args: Vec<String> = Vec::new();
    for pair in flags.chunks(2) {
        let (flag, value) = (pair[0].as_str(), pair.get(1).map(String::as_str));
        let cargo_flag = match flag {
            "--package" => "-p",
            "--bin" => "--bin",
            "--example" => "--example",
            _ => {
                emit_error(
                    EXIT_USAGE,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown flag `{flag}` for `e2e-log script`"),
                );
                return EXIT_USAGE;
            }
        };
        let Some(value) = value.filter(|v| !v.is_empty() && !v.starts_with('-')) else {
            emit_error(
                EXIT_USAGE,
                Some("FQUARRY-REF-492"),
                &format!("missing value for `{flag}`"),
            );
            return EXIT_USAGE;
        };
        build_args.push(cargo_flag.to_owned());
        build_args.push(value.to_owned());
    }

    if !build_args.is_empty() {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let status = Command::new(&cargo)
            .args(["build", "--locked"])
            .args(&build_args)
            .stdin(Stdio::null())
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                emit_error(
                    EXIT_IO,
                    None,
                    &format!(
                        "`cargo build --locked {}` failed: {s}",
                        build_args.join(" ")
                    ),
                );
                return EXIT_IO;
            }
            Err(e) => {
                emit_error(EXIT_IO, None, &format!("failed to launch cargo: {e}"));
                return EXIT_IO;
            }
        }
    }

    let tmp = match tempfile::Builder::new()
        .prefix("fquarry-e2e-script-")
        .tempdir()
    {
        Ok(dir) => dir.keep(),
        Err(e) => {
            emit_error(EXIT_IO, None, &format!("failed to create a temp dir: {e}"));
            return EXIT_IO;
        }
    };
    let status = match Command::new("bash")
        .arg(script_path)
        .args(&script[1..])
        .env("TMPDIR", &tmp)
        .stdin(Stdio::null())
        .status()
    {
        Ok(s) => s,
        Err(e) => {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed to launch `bash {script_path}`: {e}"),
            );
            return EXIT_IO;
        }
    };

    let mut found = Vec::new();
    collect_script_logs(&tmp, 0, &mut found);
    found.sort();
    for path in &found {
        match fs::read(path) {
            Ok(bytes) => {
                println!(
                    "==> e2e-log script: {} ({} bytes, blake3 {})",
                    path.display(),
                    bytes.len(),
                    blake3_digest(&bytes).as_str()
                );
                println!("{}", String::from_utf8_lossy(&bytes).trim_end());
            }
            Err(e) => println!("==> e2e-log script: {} unreadable: {e}", path.display()),
        }
    }
    let code = status.code().unwrap_or(1);
    println!(
        "==> e2e-log script: `{script_path}` exited {code} ({} log file(s) under {})",
        found.len(),
        tmp.display()
    );
    code
}

/// Every `steps.jsonl` / `summary.json` under `dir` (bounded depth; symlinks not followed).
fn collect_script_logs(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() {
            collect_script_logs(&path, depth + 1, found);
        } else if kind.is_file()
            && matches!(
                path.file_name().and_then(|n| n.to_str()),
                Some("steps.jsonl" | "summary.json")
            )
        {
            found.push(path);
        }
    }
}

/// Resolve `program` the way `execvp` would: a path containing `/` is used as given, otherwise
/// the first executable regular file named `program` on `PATH`.
fn resolve_program(program: &str) -> Option<PathBuf> {
    if program.contains('/') {
        let path = PathBuf::from(program);
        return is_executable_file(&path).then_some(path);
    }
    let path_var = std::env::var_os("PATH")?;
    std::env::split_paths(&path_var)
        .map(|dir| dir.join(program))
        .find(|candidate| is_executable_file(candidate))
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// Human-readable POSIX-shell rendering of argv for the record's `command` field (the exact
/// argv is bound by `argv_digest`).
fn shell_join(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            let plain = !arg.is_empty()
                && arg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_./=:,@%+-".contains(c));
            if plain {
                arg.clone()
            } else {
                format!("'{}'", arg.replace('\'', r"'\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn cmd_check(args: &[String]) -> i32 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;
    let mut expected_run_id: Option<String> = None;
    let mut expected_tail: Option<WireDigest> = None;
    let mut require_observed = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--run-id" => {
                let Some(v) = args.get(i + 1).filter(|v| !v.trim().is_empty()) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--run-id`",
                    );
                    return EXIT_USAGE;
                };
                expected_run_id = Some(v.clone());
                i += 2;
            }
            "--expect-tail" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--expect-tail`",
                    );
                    return EXIT_USAGE;
                };
                match WireDigest::parse_hex(v) {
                    Ok(d) => expected_tail = Some(d),
                    Err(e) => {
                        emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
                        return i32::from(e.exit_code);
                    }
                }
                i += 2;
            }
            "--require-observed" => {
                require_observed = true;
                i += 1;
            }
            "--log" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--log`",
                    );
                    return EXIT_USAGE;
                };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Some(v) = args.get(i + 1) else {
                    emit_error(
                        EXIT_USAGE,
                        Some("FQUARRY-REF-492"),
                        "missing value for `--roster`",
                    );
                    return EXIT_USAGE;
                };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            pos if !pos.starts_with('-') && log_path.is_none() => {
                log_path = Some(PathBuf::from(pos));
                i += 1;
            }
            other => {
                emit_error(
                    EXIT_USAGE,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown argument `{other}` for `e2e-log check`"),
                );
                return EXIT_USAGE;
            }
        }
    }

    let (Some(log_path), Some(roster_path)) = (log_path, roster_path) else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "`e2e-log check` requires <LOG> --roster <FILE> [--run-id <ID>] [--expect-tail <HEX>] [--require-observed]",
        );
        return EXIT_USAGE;
    };

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            emit_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };
    let content = match fs::read_to_string(&log_path) {
        Ok(s) => s,
        Err(e) => {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed reading log `{}`: {e}", log_path.display()),
            );
            return EXIT_IO;
        }
    };

    let summary = match check_jsonl_str(&content, &roster, budget()) {
        Ok(summary) => summary,
        Err(defect) => {
            emit_json(&defect);
            return i32::from(defect.exit_code);
        }
    };
    if let Some(expected) = &expected_run_id
        && &summary.run_id != expected
    {
        return emit_binding_defect(
            "RunIdMismatch",
            0,
            &format!(
                "log belongs to run `{}`, expected run `{expected}`",
                summary.run_id
            ),
        );
    }
    if let Some(expected) = &expected_tail
        && &summary.tail_digest != expected
    {
        return emit_binding_defect(
            "TailMismatch",
            summary.record_digests.len().saturating_sub(1),
            &format!(
                "log tail digest {} differs from the expected tail {expected}",
                summary.tail_digest.as_str()
            ),
        );
    }
    if require_observed && let Err((seq, kind, detail)) = check_observed(&content) {
        return emit_binding_defect(kind, seq, &detail);
    }
    emit_json(&summary);
    EXIT_OK
}

/// Require every record to carry an `e2e-log run` observation whose declared expectation was
/// met. Runs only after `check_jsonl_str` accepted the log, so every line is a valid record.
pub(crate) fn check_observed(content: &str) -> Result<(), (usize, &'static str, String)> {
    let trimmed = content
        .strip_suffix("\r\n")
        .or_else(|| content.strip_suffix('\n'))
        .unwrap_or(content);
    for (seq, line) in trimmed.split('\n').enumerate() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let record = StepRecord::from_strict_json(line.as_bytes(), budget())
            .map(|(record, _)| record)
            .map_err(|e| (seq, "NonCanonicalEncoding", e.to_string()))?;
        let observation = record.detail.get(OBSERVATION_KEY);
        let by = observation
            .and_then(|o| o.get("by"))
            .and_then(Value::as_str);
        let program_digest = observation
            .and_then(|o| o.get("program_digest"))
            .and_then(Value::as_str);
        if by != Some(OBSERVED_BY)
            || program_digest.is_none_or(|d| WireDigest::parse_hex(d).is_err())
        {
            return Err((
                seq,
                "AssertedNotObserved",
                format!(
                    "step `{}` was not recorded by `e2e-log run` (caller-asserted record)",
                    record.step
                ),
            ));
        }
        let met = observation
            .and_then(|o| o.get("expectation_met"))
            .and_then(Value::as_bool);
        if met != Some(true) {
            return Err((
                seq,
                "ExpectationNotMet",
                format!(
                    "step `{}` did not meet its declared expectation: observed exit {} refusal {:?}; expected exit {} refusal {}",
                    record.step,
                    record.exit_code.as_u8(),
                    record.refusal_code,
                    observation
                        .and_then(|o| o.get("expected_exit"))
                        .map_or_else(|| "none".to_owned(), Value::to_string),
                    observation
                        .and_then(|o| o.get("expected_refusal"))
                        .map_or_else(|| "none".to_owned(), Value::to_string)
                ),
            ));
        }
    }
    Ok(())
}

/// The records of a log that may still grow, each with its digest, if `e2e-log run` observed every one of them and
/// each links to the one before it. `check` compares a complete log with its roster.
pub(crate) fn observed_records(content: &str) -> Result<Vec<(StepRecord, WireDigest)>, String> {
    check_observed(content)
        .map_err(|(seq, kind, why)| format!("step log record {seq}: {kind}: {why}"))?;
    let mut records: Vec<(StepRecord, WireDigest)> = Vec::new();
    for line in existing_log_lines(content) {
        let (record, _) =
            StepRecord::from_strict_json(line.as_bytes(), budget()).map_err(|e| e.to_string())?;
        if let Some((_, before)) = records.last()
            && record.prev != *before
        {
            return Err(format!(
                "step log record {}: it does not link to the record before it",
                records.len()
            ));
        }
        let digest = record.record_digest(budget()).map_err(|e| e.to_string())?;
        records.push((record, digest));
    }
    Ok(records)
}

/// The digest of the last record of such a log, if one of the records names `output` among its outputs.
pub(crate) fn observed_tail(content: &str, output: &[u8]) -> Result<WireDigest, String> {
    let records = observed_records(content)?;
    let output = blake3_digest(output);
    let named = |(record, _): &(StepRecord, WireDigest)| {
        record.output_digests.values().any(|d| *d == output)
    };
    match records.last() {
        Some((_, tail)) if records.iter().any(named) => Ok(tail.clone()),
        _ => Err("no step of the log wrote this output".to_owned()),
    }
}

/// Emit a run-binding defect in the same shape as a `LogDefect` and return exit 8.
fn emit_binding_defect(kind: &str, first_failing_seq: usize, detail: &str) -> i32 {
    emit_json(&json!({
        "kind": kind,
        "first_failing_seq": first_failing_seq.to_string(),
        "exit_code": EXIT_VERIFY,
        "refusal_code": Value::Null,
        "detail": detail,
    }));
    EXIT_VERIFY
}

fn load_roster(path: &Path) -> Result<StepRoster, (i32, String)> {
    let raw = fs::read(path).map_err(|e| {
        (
            EXIT_IO,
            format!("failed reading roster `{}`: {e}", path.display()),
        )
    })?;
    StepRoster::from_strict_json(&raw, budget())
        .map_err(|e| (i32::from(e.exit_code), e.to_string()))
}

fn emit_json<T: serde::Serialize>(val: &T) {
    match to_jcs_bytes(val, budget())
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
    {
        Some(s) => println!("{s}"),
        None => {
            if let Ok(s) = serde_json::to_string(val) {
                println!("{s}");
            }
        }
    }
}

fn emit_error(exit_code: i32, refusal_code: Option<&str>, message: &str) {
    let obj = json!({
        "exit_code": exit_code,
        "refusal_code": refusal_code,
        "detail": message,
    });
    emit_json(&obj);
}
