#![forbid(unsafe_code)]
//! `xtask` CLI binary for FrankenAggregates (WP-01 / BD-001.01).
//!
//! Dispatches only subcommands registered in `xtask::allowlist::ALLOWED_XTASK_COMMANDS`
//! (Lesson L18). Exit code 1 is never emitted (plan §12.4): 0 = OK, 2 = CLI usage
//! (`FQUARRY-REF-492`), 8 = verification / scope failure (`FQUARRY-REF-534`).

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::str::FromStr;

use fquarry_wire::WireDigest;
use serde::Serialize;

use xtask::allowlist::{ALLOWED_XTASK_COMMANDS, lookup_command, validate_command_allowlist};
use xtask::canonical::{canonical_json_digest, to_canonical_json_string};
use xtask::controls::{run_all_frozen_controls, run_frozen_control};
use xtask::scope::{
    ClosureId, EXIT_OK, EXIT_USAGE, EXIT_VERIFY_FAILURE, Milestone, NEXT_ACTION_CLI_USAGE,
    NEXT_ACTION_SCOPE_DIVERGENCE, REFUSAL_CLI_USAGE, REFUSAL_SCOPE_DIVERGENCE, ScopeCheckOptions,
    TargetTriple, run_scope_check,
};
use xtask::slices::{
    CapturedRecord, compute_real_build_digest, run_all_m0_slices, run_slice_negative_control,
};
use xtask::stack_admission::{
    LiveStackAdmissionInput, RuntimeWitness, evaluate_live_stack_admission,
};
use xtask::stack_use::{
    ALLOWED_CANDIDATE_TARGETS, CandidateBuildStatus, NEXT_ACTION_STACK_USE_FAILED,
    REFUSAL_STACK_USE_FAILED, StackCheckOptions, StackCheckReport, TargetGraph,
    build_candidate_receipt_with_options, evaluate_candidate_receipt,
    extract_offline_workspace_graph, parse_candidate_build_status, run_all_stack_negative_controls,
    run_stack_negative_control, run_stack_use_check,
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
        "check-stack-use" => run_check_stack_use_cmd(&args[1..]),
        "e2e-log" => xtask::e2e_log::run_cli(&args[1..]),
        "forecast-day1" => xtask::forecast_day1::run_cli(&args[1..]),
        "check-rider" => xtask::rider::run_cli(&args[1..]),
        "gen-refusals" => xtask::gen_refusals::run_gen_refusals_cli(&args[1..]),
        "gen-verbs" => xtask::gen_verbs::run_cli(&args[1..]),
        "registry-check" => xtask::gen_refusals::run_registry_check_cli(&args[1..]),
        "slices" => run_slices_cmd(&args[1..]),
        "sign-collection-receipt" => xtask::sign_collection::run_cli(&args[1..]),
        "time-witness" => xtask::time_witness::run_cli(&args[1..]),
        "verify-bundle" => xtask::verify_bundle::run_cli(&args[1..]),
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

fn run_check_stack_use_cmd(args: &[String]) -> i32 {
    let env_map: BTreeMap<String, String> = env::vars().collect();
    let default_target = env_map
        .get("FQUARRY_TARGET")
        .cloned()
        .unwrap_or_else(|| "x86_64-unknown-linux-gnu".to_string());
    let mut opts =
        StackCheckOptions::for_repo(PathBuf::from("."), TargetTriple(default_target), env_map);
    let mut explicit_lock_path: Option<PathBuf> = None;
    let mut output_path: Option<PathBuf> = None;
    let mut controls_dir = PathBuf::from("crates/xtask/tests/fixtures/stack_use_controls");
    let mut single_control: Option<String> = None;
    let mut run_controls = false;
    let mut candidate_receipt = false;
    let mut build_status_raw: Option<String> = None;
    let mut admit_input_path: Option<PathBuf> = None;
    let mut witness_answer: Option<PathBuf> = None;
    let mut witness_log: Option<PathBuf> = None;
    let mut check_witness: Option<PathBuf> = None;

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
            "--lock" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--lock`");
                };
                explicit_lock_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--target" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--target`");
                };
                opts.target = TargetTriple(val.clone());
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
            "--metadata-json" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--metadata-json`");
                };
                opts.metadata_json_path = Some(PathBuf::from(val));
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
            "--run-controls" => {
                run_controls = true;
                idx += 1;
            }
            "--candidate-receipt" => {
                candidate_receipt = true;
                idx += 1;
            }
            "--build-status" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--build-status`");
                };
                build_status_raw = Some(val.clone());
                idx += 2;
            }
            "--admit-input" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--admit-input`");
                };
                admit_input_path = Some(PathBuf::from(val));
                idx += 2;
            }
            flag @ ("--witness-answer" | "--witness-log" | "--check-witness") => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error(&format!("missing value for `{flag}`"));
                };
                let path = match flag {
                    "--witness-answer" => &mut witness_answer,
                    "--witness-log" => &mut witness_log,
                    _ => &mut check_witness,
                };
                *path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--allow-fallback-nightly" => {
                opts.allow_fallback_nightly = true;
                idx += 1;
            }
            "--toolchain-override" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--toolchain-override`");
                };
                opts.fallback_toolchain_override = Some(val.clone());
                idx += 2;
            }
            "--output" => {
                let Some(val) = args.get(idx + 1) else {
                    return usage_error("missing value for `--output`");
                };
                output_path = Some(PathBuf::from(val));
                idx += 2;
            }
            unknown => {
                return usage_error(&format!("unknown flag `{unknown}` for `check-stack-use`"));
            }
        }
    }

    opts.lock_path = explicit_lock_path.unwrap_or_else(|| opts.root.join("franken-stack.lock"));

    if run_controls {
        return match run_all_stack_negative_controls(&opts.root, &controls_dir) {
            Ok(controls) => {
                let all_passed = controls.iter().all(|c| c.passed);
                #[derive(Serialize)]
                struct StackControlSuiteOutput {
                    all_passed: bool,
                    controls: Vec<xtask::stack_use::StackNegativeControlExecution>,
                }
                let out = StackControlSuiteOutput {
                    all_passed,
                    controls,
                };
                let json = match to_canonical_json_string(&out) {
                    Ok(j) => j,
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_STACK_USE_FAILED,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_STACK_USE_FAILED,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                };
                if let Err(code) = write_optional_file_with_refusal(
                    output_path.as_ref(),
                    &json,
                    REFUSAL_STACK_USE_FAILED,
                    NEXT_ACTION_STACK_USE_FAILED,
                ) {
                    return code;
                }
                println!("{json}");
                if all_passed {
                    EXIT_OK
                } else {
                    EXIT_VERIFY_FAILURE
                }
            }
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    if let Some(cid) = single_control {
        return match run_stack_negative_control(&opts.root, &controls_dir, &cid) {
            Ok(exec) => {
                let json = match to_canonical_json_string(&exec) {
                    Ok(j) => j,
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_STACK_USE_FAILED,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_STACK_USE_FAILED,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                };
                if let Err(code) = write_optional_file_with_refusal(
                    output_path.as_ref(),
                    &json,
                    REFUSAL_STACK_USE_FAILED,
                    NEXT_ACTION_STACK_USE_FAILED,
                ) {
                    return code;
                }
                println!("{json}");
                exec.report.exit_code
            }
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    if let Some(admit_path) = admit_input_path {
        let raw = match fs::read_to_string(&admit_path) {
            Ok(s) => s,
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    format!(
                        "failed reading `--admit-input` `{}`: {e}",
                        admit_path.display()
                    ),
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                return EXIT_VERIFY_FAILURE;
            }
        };
        let input: LiveStackAdmissionInput = match serde_json::from_str(&raw) {
            Ok(inp) => inp,
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    format!("invalid LiveStackAdmissionInput JSON: {e}"),
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                return EXIT_VERIFY_FAILURE;
            }
        };
        // One lockfile per closure: which target is named changes no direct dependency.
        let target = TargetTriple(ALLOWED_CANDIDATE_TARGETS[0].to_owned());
        let live = match [ClosureId::Main, ClosureId::Ingest]
            .into_iter()
            .map(|closure| extract_offline_workspace_graph(&opts.root, closure, target.clone()))
            .collect::<Result<Vec<_>, _>>()
        {
            Ok(live) => live,
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                return EXIT_VERIFY_FAILURE;
            }
        };
        let report = evaluate_live_stack_admission(&input, &live);
        let json = match to_canonical_json_string(&report) {
            Ok(j) => j,
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                return EXIT_VERIFY_FAILURE;
            }
        };
        if let Err(code) = write_optional_file_with_refusal(
            output_path.as_ref(),
            &json,
            REFUSAL_STACK_USE_FAILED,
            NEXT_ACTION_STACK_USE_FAILED,
        ) {
            return code;
        }
        println!("{json}");
        return report.exit_code;
    }

    if candidate_receipt {
        let status = match build_status_raw.as_deref() {
            Some(raw) => match parse_candidate_build_status(raw) {
                Ok(s) => s,
                Err(e) => return usage_error(&e),
            },
            None => CandidateBuildStatus::PendingRunnerBuild {
                why: "candidate receipt generated without `--build-status`".to_string(),
            },
        };
        return match build_candidate_receipt_with_options(&opts, status) {
            Ok(receipt) => {
                let report = evaluate_candidate_receipt(receipt);
                let json = match to_canonical_json_string(&report) {
                    Ok(j) => j,
                    Err(e) => {
                        emit_refusal(
                            REFUSAL_STACK_USE_FAILED,
                            EXIT_VERIFY_FAILURE,
                            e,
                            NEXT_ACTION_STACK_USE_FAILED,
                        );
                        return EXIT_VERIFY_FAILURE;
                    }
                };
                if let Err(code) = write_optional_file_with_refusal(
                    output_path.as_ref(),
                    &json,
                    REFUSAL_STACK_USE_FAILED,
                    NEXT_ACTION_STACK_USE_FAILED,
                ) {
                    return code;
                }
                println!("{json}");
                report.exit_code
            }
            Err(e) => {
                emit_refusal(
                    REFUSAL_STACK_USE_FAILED,
                    EXIT_VERIFY_FAILURE,
                    e,
                    NEXT_ACTION_STACK_USE_FAILED,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    if witness_answer.is_some() != witness_log.is_some()
        || (witness_answer.is_some() && check_witness.is_some())
    {
        return usage_error(
            "a runtime witness needs `--witness-answer` with `--witness-log`, or `--check-witness` alone",
        );
    }

    let report = run_stack_use_check(&opts);
    let answered = match (&witness_answer, &witness_log, &check_witness) {
        // A live graph that fails its own check is reported as such, whatever the witness says.
        _ if report.exit_code != EXIT_OK => to_canonical_json_string(&report),
        (Some(answer), Some(log), _) => new_runtime_witness(&report, answer, log)
            .and_then(|witness| to_canonical_json_string(&witness)),
        (_, _, Some(witness)) => {
            check_runtime_witness(&report, witness).and_then(|()| to_canonical_json_string(&report))
        }
        _ => to_canonical_json_string(&report),
    };
    let json = match answered {
        Ok(j) => j,
        Err(e) => {
            emit_refusal(
                REFUSAL_STACK_USE_FAILED,
                EXIT_VERIFY_FAILURE,
                e,
                NEXT_ACTION_STACK_USE_FAILED,
            );
            return EXIT_VERIFY_FAILURE;
        }
    };
    if let Err(code) = write_optional_file_with_refusal(
        output_path.as_ref(),
        &json,
        REFUSAL_STACK_USE_FAILED,
        NEXT_ACTION_STACK_USE_FAILED,
    ) {
        return code;
    }
    println!("{json}");
    report.exit_code
}

fn read_witness_input(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("failed reading `{}`: {e}", path.display()))
}

fn only_graph(report: &StackCheckReport) -> Result<&TargetGraph, String> {
    match report.target_graphs.as_slice() {
        [graph] => Ok(graph),
        graphs => Err(format!(
            "expected one live target graph, found {}",
            graphs.len()
        )),
    }
}

fn new_runtime_witness(
    report: &StackCheckReport,
    answer: &Path,
    log: &Path,
) -> Result<RuntimeWitness, String> {
    let log = String::from_utf8(read_witness_input(log)?).map_err(|e| e.to_string())?;
    RuntimeWitness::from_run(only_graph(report)?, &read_witness_input(answer)?, &log)
}

fn check_runtime_witness(report: &StackCheckReport, path: &Path) -> Result<(), String> {
    let witness: RuntimeWitness = serde_json::from_slice(&read_witness_input(path)?)
        .map_err(|e| format!("`{}` is not a runtime witness: {e}", path.display()))?;
    let differences = witness.differences(only_graph(report)?);
    if differences.is_empty() {
        return Ok(());
    }
    let details: Vec<_> = differences.into_iter().map(|d| d.detail).collect();
    Err(details.join("; "))
}

fn write_optional_file(path: Option<&PathBuf>, content: &str) -> Result<(), i32> {
    write_optional_file_with_refusal(
        path,
        content,
        REFUSAL_SCOPE_DIVERGENCE,
        NEXT_ACTION_SCOPE_DIVERGENCE,
    )
}

fn write_optional_file_with_refusal(
    path: Option<&PathBuf>,
    content: &str,
    refusal_code: &str,
    next_action: &str,
) -> Result<(), i32> {
    let Some(p) = path else {
        return Ok(());
    };
    if let Some(parent) = p.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = fs::create_dir_all(parent)
    {
        emit_refusal(
            refusal_code,
            EXIT_VERIFY_FAILURE,
            format!("failed creating output parent `{}`: {e}", parent.display()),
            next_action,
        );
        return Err(EXIT_VERIFY_FAILURE);
    }
    if let Err(e) = fs::write(p, content) {
        emit_refusal(
            refusal_code,
            EXIT_VERIFY_FAILURE,
            format!("failed writing `{}`: {e}", p.display()),
            next_action,
        );
        return Err(EXIT_VERIFY_FAILURE);
    }
    Ok(())
}

fn run_slices_cmd(args: &[String]) -> i32 {
    let mut root_dir = PathBuf::from(".");
    let mut output_path: Option<PathBuf> = None;
    let mut only_slice: Option<String> = None;
    let mut negative_name: Option<String> = None;
    let mut store: Option<PathBuf> = None;
    let mut receipt: Option<WireDigest> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return EXIT_OK;
            }
            "--root" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("missing value for `--root`");
                };
                root_dir = PathBuf::from(v);
                i += 2;
            }
            "--output" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("missing value for `--output`");
                };
                output_path = Some(PathBuf::from(v));
                i += 2;
            }
            "--store" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("missing value for `--store`");
                };
                store = Some(PathBuf::from(v));
                i += 2;
            }
            "--receipt" => {
                let Some(v) = args.get(i + 1).and_then(|v| WireDigest::parse_hex(v).ok()) else {
                    return usage_error("`--receipt` takes the SHA-256 of a mirror receipt");
                };
                receipt = Some(v);
                i += 2;
            }
            "--slice" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("missing value for `--slice`");
                };
                only_slice = Some(v.clone());
                i += 2;
            }
            "--negative" => {
                let Some(v) = args.get(i + 1) else {
                    return usage_error("missing value for `--negative`");
                };
                negative_name = Some(v.clone());
                i += 2;
            }
            other => return usage_error(&format!("unknown flag `{other}` for `slices`")),
        }
    }
    let captured = match (store, receipt) {
        (Some(store), Some(receipt)) => Some(CapturedRecord { store, receipt }),
        (None, None) => None,
        _ => return usage_error("`--store` and `--receipt` name one captured record together"),
    };

    if let Some(ref neg) = negative_name {
        return match run_slice_negative_control(neg) {
            Err(refusal) => {
                let json = match to_canonical_json_string(&refusal) {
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
                let _ = write_optional_file_with_refusal(
                    output_path.as_ref(),
                    &json,
                    REFUSAL_SCOPE_DIVERGENCE,
                    NEXT_ACTION_SCOPE_DIVERGENCE,
                );
                println!("{json}");
                i32::from(refusal.exit_code)
            }
            Ok(()) => {
                emit_refusal(
                    REFUSAL_SCOPE_DIVERGENCE,
                    EXIT_VERIFY_FAILURE,
                    format!("negative control `{neg}` unexpectedly succeeded without refusal"),
                    NEXT_ACTION_SCOPE_DIVERGENCE,
                );
                EXIT_VERIFY_FAILURE
            }
        };
    }

    let build_digest = match compute_real_build_digest(&root_dir) {
        Ok(d) => d,
        Err(e) => {
            emit_refusal(
                REFUSAL_SCOPE_DIVERGENCE,
                EXIT_VERIFY_FAILURE,
                format!("failed computing real build_digest for slices: {e}"),
                NEXT_ACTION_SCOPE_DIVERGENCE,
            );
            return EXIT_VERIFY_FAILURE;
        }
    };
    let mut summary = run_all_m0_slices(build_digest, captured.as_ref());
    if let Some(ref sid) = only_slice {
        summary.slices.retain(|s| &s.slice_id == sid);
        if summary.slices.is_empty() {
            return usage_error(&format!("unknown M0 slice `{sid}`"));
        }
        summary.all_passed = summary
            .slices
            .iter()
            .all(|s| s.disposition == "PassSelfVerified" && s.negative_controls_passed);
    }
    let json = match to_canonical_json_string(&summary) {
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
    if let Err(code) = write_optional_file_with_refusal(
        output_path.as_ref(),
        &json,
        REFUSAL_SCOPE_DIVERGENCE,
        NEXT_ACTION_SCOPE_DIVERGENCE,
    ) {
        return code;
    }
    println!("{json}");
    if summary.all_passed {
        EXIT_OK
    } else {
        EXIT_VERIFY_FAILURE
    }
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
    println!("  xtask check-stack-use [--root <dir>] [--lock <path>] [--target <triple>]");
    println!(
        "                        [--runner-kind <rch|dsr>] [--runner-host <host>] [--metadata-json <path>]"
    );
    println!(
        "                        [--candidate-receipt --build-status <succeeded|failed:...|pending:...>]"
    );
    println!(
        "                        [--allow-fallback-nightly] [--toolchain-override <nightly-2026-08-31>]"
    );
    println!(
        "                        [--witness-answer <intake.json> --witness-log <steps.jsonl> | --check-witness <path>]"
    );
    println!(
        "                        [--controls-dir <dir>] [--control <NC1..NC6>] [--run-controls] [--output <path>]"
    );
    println!("  xtask e2e-log         <begin|step|check> [--log <path>] --roster <path> [args...]");
    println!(
        "  xtask forecast-day1   <check-lanes|freeze-roster|write-commitment|check-witness|record-disposition|seal-tape> [args...]"
    );
    println!(
        "  xtask gen-refusals    [--root <dir>] [--registry <path>] [--out <path>] [--check] [--output <path>]"
    );
    println!(
        "  xtask gen-verbs       [--root <dir>] [--registry <path>] [--scope <path>] [--out <path>] [--check]"
    );
    println!(
        "  xtask registry-check  [--root <dir>] [--registry <path>] [--run-controls | --control <NC1..NC5>] [--output <path>]"
    );
    println!(
        "  xtask sign-collection-receipt --key <0600-seed-file> --input <unsigned-receipt.json> [--out <signed-receipt.json>]"
    );
    println!(
        "  xtask slices          [--root <dir>] [--store <dir> --receipt <sha256>] [--slice <INT-SLICE-001..005> | --negative <name>] [--output <path>]"
    );
}
