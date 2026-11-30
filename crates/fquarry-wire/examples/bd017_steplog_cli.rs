//! Standalone CLI for `fquarry-wire::steplog` (`begin`, `step`, `check`) used by
//! `steplog_conformance` tests and `tests/e2e/bd-017.sh` (BD-017).
//!
//! Exit codes (§12.4):
//! - `0`: OK (valid log written or checked cleanly)
//! - `2`: CLI usage error (`FQUARRY-REF-492`)
//! - `5`: Foundation I/O error
//! - `8`: Verification / step-log defect or wire validation failure

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::ExitCode as ProcessExit;

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::ExactU128;
use fquarry_wire::steplog::{
    StepLogWriter, StepRecordInput, StepRoster, blake3_digest, check_jsonl_str, genesis_prev,
};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn main() -> ProcessExit {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = run_cli(&args);
    ProcessExit::from(code)
}

fn run_cli(args: &[String]) -> u8 {
    let Some(subcmd) = args.first().map(String::as_str) else {
        print_error(
            2,
            Some("FQUARRY-REF-492"),
            "missing subcommand (expected begin|step|check)",
        );
        return 2;
    };
    match subcmd {
        "begin" => cmd_begin(&args[1..]),
        "step" => cmd_step(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "--help" | "-h" | "help" => {
            println!("bd017_steplog_cli <begin|step|check> [args...]");
            0
        }
        other => {
            print_error(
                2,
                Some("FQUARRY-REF-492"),
                &format!("unknown subcommand `{other}` (expected begin|step|check)"),
            );
            2
        }
    }
}

fn cmd_begin(args: &[String]) -> u8 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;
    let mut run_id: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--log" => {
                let Some(v) = args.get(i + 1) else {
                    print_error(2, Some("FQUARRY-REF-492"), "missing value for `--log`");
                    return 2;
                };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Some(v) = args.get(i + 1) else {
                    print_error(2, Some("FQUARRY-REF-492"), "missing value for `--roster`");
                    return 2;
                };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--run-id" => {
                let Some(v) = args.get(i + 1) else {
                    print_error(2, Some("FQUARRY-REF-492"), "missing value for `--run-id`");
                    return 2;
                };
                run_id = Some(v.clone());
                i += 2;
            }
            other => {
                print_error(
                    2,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown flag `{other}` for `begin`"),
                );
                return 2;
            }
        }
    }

    let (Some(log_path), Some(roster_path), Some(run_id)) = (log_path, roster_path, run_id) else {
        print_error(
            2,
            Some("FQUARRY-REF-492"),
            "`begin` requires --log <FILE> --roster <FILE> --run-id <ID>",
        );
        return 2;
    };

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            print_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };
    let roster_digest = match roster.roster_digest(budget()) {
        Ok(d) => d,
        Err(e) => {
            print_error(e.exit_code, Some(&e.code), &e.message);
            return e.exit_code;
        }
    };
    let genesis_digest = match genesis_prev(&run_id, &roster_digest, budget()) {
        Ok(d) => d,
        Err(e) => {
            print_error(e.exit_code, Some(&e.code), &e.message);
            return e.exit_code;
        }
    };

    if let Some(parent) = log_path.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = fs::create_dir_all(parent)
    {
        print_error(5, None, &format!("failed creating parent dir: {e}"));
        return 5;
    }
    if let Err(e) = fs::write(&log_path, "") {
        print_error(5, None, &format!("failed initializing log file: {e}"));
        return 5;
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
    0
}

fn cmd_step(args: &[String]) -> u8 {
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
        let next = |idx: usize| -> Result<&str, u8> {
            args.get(idx + 1).map(String::as_str).ok_or_else(|| {
                print_error(
                    2,
                    Some("FQUARRY-REF-492"),
                    &format!("missing value for `{flag}`"),
                );
                2
            })
        };
        match flag {
            "--log" => {
                let Ok(v) = next(i) else { return 2 };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Ok(v) = next(i) else { return 2 };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--run-id" => {
                let Ok(v) = next(i) else { return 2 };
                run_id = Some(v.to_string());
                i += 2;
            }
            "--step" => {
                let Ok(v) = next(i) else { return 2 };
                step_name = Some(v.to_string());
                i += 2;
            }
            "--world" => {
                let Ok(v) = next(i) else { return 2 };
                match WorldRef::parse_tag(v) {
                    Ok(w) => world = Some(w),
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--command" => {
                let Ok(v) = next(i) else { return 2 };
                command = Some(v.to_string());
                i += 2;
            }
            "--argv-digest" => {
                let Ok(v) = next(i) else { return 2 };
                match WireDigest::parse_hex(v) {
                    Ok(d) => argv_digest = Some(d),
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--exit-code" => {
                let Ok(v) = next(i) else { return 2 };
                let parsed: u8 = match v.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        print_error(
                            2,
                            Some("FQUARRY-REF-492"),
                            &format!("invalid --exit-code `{v}`"),
                        );
                        return 2;
                    }
                };
                match ExitCode::from_u8(parsed) {
                    Ok(ec) => exit_code = Some(ec),
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--refusal-code" => {
                let Ok(v) = next(i) else { return 2 };
                if !v.is_empty() && v != "null" && v != "NONE" {
                    refusal_code = Some(v.to_string());
                }
                i += 2;
            }
            "--duration-ms" => {
                let Ok(v) = next(i) else { return 2 };
                match ExactU128::parse_canonical(v) {
                    Ok(d) => duration_ms = Some(d),
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--output-digest" => {
                let Ok(v) = next(i) else { return 2 };
                let Some((k, hex)) = v.split_once('=') else {
                    print_error(
                        2,
                        Some("FQUARRY-REF-492"),
                        "`--output-digest` expects KEY=64_HEX",
                    );
                    return 2;
                };
                match WireDigest::parse_hex(hex) {
                    Ok(d) => {
                        output_digests.insert(k.to_string(), d);
                    }
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--output-digests-json" => {
                let Ok(v) = next(i) else { return 2 };
                match from_strict_json::<BTreeMap<String, WireDigest>>(v.as_bytes(), budget()) {
                    Ok((map, _)) => output_digests.extend(map),
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            "--detail-json" => {
                let Ok(v) = next(i) else { return 2 };
                match from_strict_json::<BTreeMap<String, Value>>(v.as_bytes(), budget()) {
                    Ok((map, _)) => detail = map,
                    Err(e) => {
                        print_error(e.exit_code, Some(&e.code), &e.message);
                        return e.exit_code;
                    }
                }
                i += 2;
            }
            other => {
                print_error(
                    2,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown flag `{other}` for `step`"),
                );
                return 2;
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
        print_error(
            2,
            Some("FQUARRY-REF-492"),
            "`step` requires --log --roster --run-id --step --world --command --exit-code --duration-ms",
        );
        return 2;
    };

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            print_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };

    let existing_raw = if log_path.exists() {
        match fs::read_to_string(&log_path) {
            Ok(s) => s,
            Err(e) => {
                print_error(5, None, &format!("failed reading existing log: {e}"));
                return 5;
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
            print_error(5, None, &format!("failed opening log for append: {e}"));
            return 5;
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
            print_error(e.exit_code, Some(&e.code), &e.message);
            return e.exit_code;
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
            0
        }
        Err(e) => {
            print_error(e.exit_code, Some(&e.code), &e.message);
            e.exit_code
        }
    }
}

fn cmd_check(args: &[String]) -> u8 {
    let mut log_path: Option<PathBuf> = None;
    let mut roster_path: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--log" => {
                let Some(v) = args.get(i + 1) else {
                    print_error(2, Some("FQUARRY-REF-492"), "missing value for `--log`");
                    return 2;
                };
                log_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--roster" => {
                let Some(v) = args.get(i + 1) else {
                    print_error(2, Some("FQUARRY-REF-492"), "missing value for `--roster`");
                    return 2;
                };
                roster_path = Some(PathBuf::from(v));
                i += 2;
            }
            pos if !pos.starts_with('-') && log_path.is_none() => {
                log_path = Some(PathBuf::from(pos));
                i += 1;
            }
            other => {
                print_error(
                    2,
                    Some("FQUARRY-REF-492"),
                    &format!("unknown argument `{other}` for `check`"),
                );
                return 2;
            }
        }
    }

    let (Some(log_path), Some(roster_path)) = (log_path, roster_path) else {
        print_error(
            2,
            Some("FQUARRY-REF-492"),
            "`check` requires <LOG> --roster <FILE>",
        );
        return 2;
    };

    let roster = match load_roster(&roster_path) {
        Ok(r) => r,
        Err((code, msg)) => {
            print_error(code, Some("FQUARRY-REF-491"), &msg);
            return code;
        }
    };
    let content = match fs::read_to_string(&log_path) {
        Ok(s) => s,
        Err(e) => {
            print_error(
                5,
                None,
                &format!("failed reading log `{}`: {e}", log_path.display()),
            );
            return 5;
        }
    };

    match check_jsonl_str(&content, &roster, budget()) {
        Ok(summary) => {
            emit_json(&summary);
            0
        }
        Err(defect) => {
            emit_json(&defect);
            defect.exit_code
        }
    }
}

fn load_roster(path: &Path) -> Result<StepRoster, (u8, String)> {
    let raw = fs::read(path).map_err(|e| {
        (
            5u8,
            format!("failed reading roster `{}`: {e}", path.display()),
        )
    })?;
    StepRoster::from_strict_json(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))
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

fn print_error(exit_code: u8, refusal_code: Option<&str>, message: &str) {
    let obj = json!({
        "exit_code": exit_code,
        "refusal_code": refusal_code,
        "detail": message,
    });
    emit_json(&obj);
}
