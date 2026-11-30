#![forbid(unsafe_code)]
//! `xtask` CLI binary for FrankenAggregates (WP-01 / BD-001.01).
//!
//! Dispatches only subcommands registered in `xtask::allowlist::ALLOWED_XTASK_COMMANDS`
//! (Lesson L18). Exit code 1 is never emitted (plan §12.4): 0 = OK, 2 = CLI usage
//! (`FQUARRY-REF-492`), 8 = verification / scope failure (`FQUARRY-REF-534`).

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use serde::Serialize;

use xtask::allowlist::{ALLOWED_XTASK_COMMANDS, lookup_command, validate_command_allowlist};
use xtask::canonical::{canonical_json_digest, to_canonical_json_string};
use xtask::controls::{run_all_frozen_controls, run_frozen_control};
use xtask::scope::{
    EXIT_OK, EXIT_USAGE, EXIT_VERIFY_FAILURE, Milestone, NEXT_ACTION_CLI_USAGE,
    NEXT_ACTION_SCOPE_DIVERGENCE, REFUSAL_CLI_USAGE, REFUSAL_SCOPE_DIVERGENCE, ScopeCheckOptions,
    TargetTriple, run_scope_check,
};

#[derive(Serialize)]
struct CliRefusalEnvelope<'a> {
    refusal_code: &'a str,
    exit_code: i32,
    why: String,
    next_action: &'a str,
    allowed_commands: Vec<&'static str>,
}

fn main() -> ExitCode {
    let code = run();
    ExitCode::from(code as u8)
}

fn run() -> i32 {
    if let Err(err) = validate_command_allowlist() {
        emit_refusal(
            REFUSAL_SCOPE_DIVERGENCE,
            EXIT_VERIFY_FAILURE,
            format!("internal xtask command allowlist invalid: {err}"),
            NEXT_ACTION_SCOPE_DIVERGENCE,
        );
        return EXIT_VERIFY_FAILURE;
    }

    let args: Vec<String> = env::args().skip(1).collect();
    let Some(subcmd) = args.first().map(String::as_str) else {
        emit_refusal(
            REFUSAL_CLI_USAGE,
            EXIT_USAGE,
            "missing xtask subcommand (expected one of the allowlisted commands)".to_string(),
            NEXT_ACTION_CLI_USAGE,
        );
        return EXIT_USAGE;
    };

    if subcmd == "--help" || subcmd == "-h" || subcmd == "help" {
        print_help();
        return EXIT_OK;
    }

    if lookup_command(subcmd).is_none() {
        emit_refusal(
            REFUSAL_CLI_USAGE,
            EXIT_USAGE,
            format!("subcommand `{subcmd}` is not in the xtask command allowlist (Lesson L18)"),
            NEXT_ACTION_CLI_USAGE,
        );
        return EXIT_USAGE;
    }

    match subcmd {
        "check-allowlist" => run_check_allowlist_cmd(&args[1..]),
        "forecast-day1" => xtask::forecast_day1::run_cli(&args[1..]),
        other => {
            emit_refusal(
                REFUSAL_CLI_USAGE,
                EXIT_USAGE,
                format!("allowlisted subcommand `{other}` has no active handler"),
                NEXT_ACTION_CLI_USAGE,
            );
            EXIT_USAGE
        }
    }
}

fn run_check_allowlist_cmd(args: &[String]) -> i32 {
    let env_map: BTreeMap<String, String> = env::vars().collect();
    let mut opts = ScopeCheckOptions::bootstrap(PathBuf::from("."), env_map);
    let mut output_path: Option<PathBuf> = None;
    let mut manifest_out: Option<PathBuf> = None;
    let mut controls_dir = PathBuf::from("crates/xtask/tests/scope_controls");
    let mut single_control: Option<String> = None;
    let mut run_controls = false;
    let mut p1_manifest_override: Option<xtask::canonical::Digest> = None;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--help" | "-h" => {
                print_help();
                return EXIT_OK;
            }
            "--root" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--root`");
                };
                opts.root = PathBuf::from(val);
                idx += 2;
            }
            "--milestone" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--milestone`");
                };
                match Milestone::from_str(val) {
                    Ok(m) => opts.exact_milestone = Some(m),
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_SCOPE_DIVERGENCE,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_SCOPE_DIVERGENCE,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                }
                idx += 2;
            }
            "--stage-registry" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--stage-registry`");
                };
                opts.stage_registry_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--context" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--context`");
                };
                opts.context_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--runner-kind" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--runner-kind`");
                };
                opts.runner_kind_raw = val.clone();
                idx += 2;
            }
            "--runner-host" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--runner-host`");
                };
                opts.runner_host = val.clone();
                idx += 2;
            }
            "--target" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--target`");
                };
                opts.target = TargetTriple(val.clone());
                idx += 2;
            }
            "--output" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--output`");
                };
                output_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--manifest-out" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--manifest-out`");
                };
                manifest_out = Some(PathBuf::from(val));
                idx += 2;
            }
            "--controls-dir" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--controls-dir`");
                };
                controls_dir = PathBuf::from(val);
                idx += 2;
            }
            "--control" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--control`");
                };
                single_control = Some(val.clone());
                idx += 2;
            }
            "--p1-manifest-digest" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--p1-manifest-digest`");
                };
                match xtask::canonical::Digest::parse_hex(val) {
                    Ok(d) => p1_manifest_override = Some(d),
                    Err(e) => return usage_error(&format!("invalid `--p1-manifest-digest`: {e}")),
                }
                idx += 2;
            }
            "--run-controls" => {
                run_controls = true;
                idx += 1;
            }
            "--strict-env" => {
                opts.strict_env_allowlist = true;
                idx += 1;
            }
            "--allow-fallback-nightly" => {
                opts.allow_fallback_nightly = true;
                idx += 1;
            }
            unknown => {
                return usage_error(&format!("unknown flag `{unknown}` for `check-allowlist`"));
            }
        }
    }

    if run_controls {
        return match run_all_frozen_controls(&controls_dir) {
            Ok(suite) => {
                let json = match to_canonical_json_string(&suite) {
                    Ok(j) => j,
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_SCOPE_DIVERGENCE,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_SCOPE_DIVERGENCE,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                };
                if let Err(code) = write_optional_file(output_path.as_ref(), &json) {
                    return code;
                }
                println!("{json}");
                if suite.all_passed {
                    EXIT_OK
                } else {
                    EXIT_VERIFY_FAILURE
                }
            }
            Err(e) => {
                emit_refusal(
                    REFUSAL_SCOPE_DIVERGENCE,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_SCOPE_DIVERGENCE,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    if let Some(cid) = single_control {
        return match run_frozen_control(&controls_dir, &cid, p1_manifest_override) {
            Ok(exec) => {
                let json = match to_canonical_json_string(&exec) {
                    Ok(j) => j,
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_SCOPE_DIVERGENCE,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_SCOPE_DIVERGENCE,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                };
                if let Err(code) = write_optional_file(output_path.as_ref(), &json) {
                    return code;
                }
                if let Some(ref mpath) = manifest_out
                    && let Some(ref ev) = exec.report.evidence
                    && let Ok(mjson) = to_canonical_json_string(&ev.build_manifest)
                    && let Err(code) = write_optional_file(Some(mpath), &mjson)
                {
                    return code;
                }
                println!("{json}");
                exec.report.exit_code
            }
            Err(e) => {
                emit_refusal(
                    REFUSAL_SCOPE_DIVERGENCE,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_SCOPE_DIVERGENCE,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    let report = run_scope_check(&opts);
    let build_manifest_digest = report
        .evidence
        .as_ref()
        .and_then(|e| canonical_json_digest(&e.build_manifest).ok());
    let scope_evidence_digest = report
        .evidence
        .as_ref()
        .and_then(|e| canonical_json_digest(e).ok());

    #[derive(Serialize)]
    struct TreeCheckOutput<'a> {
        build_manifest_digest: Option<xtask::canonical::Digest>,
        scope_evidence_digest: Option<xtask::canonical::Digest>,
        report: &'a xtask::scope::ScopeCheckReport,
    }

    let out = TreeCheckOutput {
        build_manifest_digest,
        scope_evidence_digest,
        report: &report,
    };

    let json = match to_canonical_json_string(&out) {
        Ok(j) => j,
        Err(e) => {
            emit_refusal(
                REFUSAL_SCOPE_DIVERGENCE,
                EXIT_VERIFY_FAILURE,
                e,
                NEXT_ACTION_SCOPE_DIVERGENCE,
            );
            return EXIT_VERIFY_FAILURE;
        }
    };

    if let Err(code) = write_optional_file(output_path.as_ref(), &json) {
        return code;
    }
    if let Some(ref mpath) = manifest_out
        && let Some(ref ev) = report.evidence
        && let Ok(mjson) = to_canonical_json_string(&ev.build_manifest)
        && let Err(code) = write_optional_file(Some(mpath), &mjson)
    {
        return code;
    }

    println!("{json}");
    report.exit_code
}

fn write_optional_file(path: Option<&PathBuf>, content: &str) -> Result<(), i32> {
    let Some(p) = path else {
        return Ok(());
    };
    if let Some(parent) = p.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = fs::create_dir_all(parent)
    {
        emit_refusal(
            REFUSAL_SCOPE_DIVERGENCE,
            EXIT_VERIFY_FAILURE,
            format!("failed creating output parent `{}`: {e}", parent.display()),
            NEXT_ACTION_SCOPE_DIVERGENCE,
        );
        return Err(EXIT_VERIFY_FAILURE);
    }
    if let Err(e) = fs::write(p, content) {
        emit_refusal(
            REFUSAL_SCOPE_DIVERGENCE,
            EXIT_VERIFY_FAILURE,
            format!("failed writing `{}`: {e}", p.display()),
            NEXT_ACTION_SCOPE_DIVERGENCE,
        );
        return Err(EXIT_VERIFY_FAILURE);
    }
    Ok(())
}

fn usage_error(msg: &str) -> i32 {
    emit_refusal(
        REFUSAL_CLI_USAGE,
        EXIT_USAGE,
        msg.to_string(),
        NEXT_ACTION_CLI_USAGE,
    );
    EXIT_USAGE
}

fn emit_refusal(code: &str, exit_code: i32, why: String, next_action: &str) {
    let env = CliRefusalEnvelope {
        refusal_code: code,
        exit_code,
        why,
        next_action,
        allowed_commands: ALLOWED_XTASK_COMMANDS.iter().map(|c| c.name).collect(),
    };
    match to_canonical_json_string(&env) {
        Ok(json) => println!("{json}"),
        Err(_) => println!(
            "{{\"exit_code\":{exit_code},\"next_action\":\"{next_action}\",\"refusal_code\":\"{code}\"}}"
        ),
    }
}

fn print_help() {
    println!("xtask — FrankenAggregates build and scope verification tooling (WP-01)");
    println!("Allowed subcommands (Lesson L18):");
    for cmd in ALLOWED_XTASK_COMMANDS {
        println!("  {}  [owner={}, gate={}]", cmd.name, cmd.owner, cmd.gate);
    }
    println!();
    println!("Usage:");
    println!(
        "  xtask check-allowlist [--root <dir>] [--milestone <M0..M4>] [--stage-registry <path>]"
    );
    println!(
        "                        [--context <path>] [--runner-kind <rch|dsr>] [--runner-host <host>]"
    );
    println!(
        "                        [--target <triple>] [--output <path>] [--manifest-out <path>]"
    );
    println!(
        "                        [--controls-dir <dir>] [--control <P1|N1..N12>] [--run-controls]"
    );
    println!(
        "  xtask forecast-day1   <check-lanes|freeze-roster|write-commitment|check-witness|record-disposition|seal-tape> [args...]"
    );
}
