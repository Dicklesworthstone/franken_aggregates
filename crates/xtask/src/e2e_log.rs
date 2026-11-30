//! `xtask e2e-log` subcommand handler (WP-02 / BD-017, plan §40.3, Lesson L18).
//!
//! Exposes a shell-callable writer (`begin`, `step`) and offline checker (`check`)
//! over `fquarry_wire::steplog` for every non-bootstrap `tests/e2e/bd-nnn.sh` script.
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

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::ExactU128;
use fquarry_wire::steplog::{
    StepLogWriter, StepRecordInput, StepRoster, blake3_digest, check_jsonl_str, genesis_prev,
};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_IO: i32 = 5;

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

/// Entry point dispatched from `xtask` main for `xtask e2e-log <begin|step|check> ...`.
pub fn run_cli(args: &[String]) -> i32 {
    let Some(subcmd) = args.first().map(String::as_str) else {
        emit_error(
            EXIT_USAGE,
            Some("FQUARRY-REF-492"),
            "missing subcommand for `e2e-log` (expected begin|step|check)",
        );
        return EXIT_USAGE;
    };
    match subcmd {
        "begin" => cmd_begin(&args[1..]),
        "step" => cmd_step(&args[1..]),
        "check" => cmd_check(&args[1..]),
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
            println!("  xtask e2e-log check <LOG> --roster <FILE>");
            EXIT_OK
        }
        other => {
            emit_error(
                EXIT_USAGE,
                Some("FQUARRY-REF-492"),
                &format!("unknown `e2e-log` subcommand `{other}` (expected begin|step|check)"),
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

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            emit_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };

    let existing_raw = if log_path.exists() {
        match fs::read_to_string(&log_path) {
            Ok(s) => s,
            Err(e) => {
                emit_error(EXIT_IO, None, &format!("failed reading existing log: {e}"));
                return EXIT_IO;
            }
        }
    } else {
        String::new()
    };

    let existing_lines: Vec<&str> = if existing_raw.is_empty() {
        Vec::new()
    } else {
        existing_raw
            .strip_suffix('\n')
            .unwrap_or(&existing_raw)
            .split('\n')
            .collect()
    };

    let file = match OpenOptions::new().create(true).append(true).open(&log_path) {
        Ok(f) => f,
        Err(e) => {
            emit_error(
                EXIT_IO,
                None,
                &format!("failed opening log for append: {e}"),
            );
            return EXIT_IO;
        }
    };

    let mut writer = match StepLogWriter::resume_from_existing(
        file,
        run_id,
        roster,
        &existing_lines,
        budget(),
    ) {
        Ok(w) => w,
        Err(e) => {
            emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
            return i32::from(e.exit_code);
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

    match writer.write_step(input) {
        Ok(rec) => {
            let out = json!({
                "status": "recorded",
                "seq": rec.seq.to_canonical_string(),
                "step": rec.step,
                "prev": rec.prev.as_str(),
                "record_digest": writer.last_digest().as_str(),
            });
            emit_json(&out);
            EXIT_OK
        }
        Err(e) => {
            emit_error(i32::from(e.exit_code), Some(&e.code), &e.message);
            i32::from(e.exit_code)
        }
    }
}

fn cmd_check(args: &[String]) -> i32 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;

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
            "`e2e-log check` requires <LOG> --roster <FILE>",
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

    match check_jsonl_str(&content, &roster, budget()) {
        Ok(summary) => {
            emit_json(&summary);
            EXIT_OK
        }
        Err(defect) => {
            emit_json(&defect);
            i32::from(defect.exit_code)
        }
    }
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
