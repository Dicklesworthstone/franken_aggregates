#![forbid(unsafe_code)]
//! CLI driver for the dev-only `oracle` closure (`fquarry-oracles`, `BD-021.15` / `fq-qe9`).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_oracles::int_num_001::{
    FQUARRY_REF_530, FQUARRY_REF_530_EXIT, FQUARRY_REF_531, FQUARRY_REF_531_EXIT,
    render_h_rayon_roster_toml, run_mutated_lp_shift_control, run_mutated_part_h_t16_control,
    run_part_h_subprocess, run_part_h_worker_pass, run_part_l_highs, run_scipy_diff,
};

fn usage() -> ExitCode {
    eprintln!(
        "usage: fquarry-oracles <part-h | part-h-worker | part-l | scipy-diff | controls | run-all | dump-exchange> [options]"
    );
    ExitCode::from(2)
}

fn next_arg(args: &[String], idx: &mut usize) -> Option<String> {
    let v = args.get(*idx + 1).cloned()?;
    *idx += 2;
    Some(v)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        return usage();
    };

    let mut int_fixtures: Option<PathBuf> = None;
    let mut plant_fixtures: Option<PathBuf> = None;
    let mut lock_path: Option<PathBuf> = None;
    let mut write_roster: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut python_bin: Option<String> = None;
    let mut require_scipy: Option<String> = None;
    let mut threads: Option<usize> = None;

    let mut i = 1usize;
    while i < args.len() {
        match args[i].as_str() {
            "--int-fixtures" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                int_fixtures = Some(PathBuf::from(v));
            }
            "--plant-fixtures" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                plant_fixtures = Some(PathBuf::from(v));
            }
            "--lock" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                lock_path = Some(PathBuf::from(v));
            }
            "--write-roster" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                write_roster = Some(PathBuf::from(v));
            }
            "--out-dir" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                out_dir = Some(PathBuf::from(v));
            }
            "--python" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                python_bin = Some(v);
            }
            "--require-scipy-version" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                require_scipy = Some(v);
            }
            "--threads" => {
                let Some(v) = next_arg(&args, &mut i) else {
                    return usage();
                };
                let Ok(n) = v.parse::<usize>() else {
                    return usage();
                };
                threads = Some(n);
            }
            _ => return usage(),
        }
    }

    match cmd {
        "part-h-worker" => {
            let (Some(t), Some(int_dir), Some(plant_dir)) = (threads, int_fixtures, plant_fixtures)
            else {
                return usage();
            };
            match run_part_h_worker_pass(t, &int_dir, &plant_dir) {
                Ok(pass) => {
                    println!(
                        "{}",
                        serde_json::to_string(&pass).expect("serialize PartHThreadPassOutput")
                    );
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "part-h" => {
            let (Some(int_dir), Some(plant_dir)) = (int_fixtures, plant_fixtures) else {
                return usage();
            };
            let exe = std::env::current_exe().expect("resolve current fquarry-oracles binary");
            match run_part_h_subprocess(&exe, &int_dir, &plant_dir, lock_path.as_deref()) {
                Ok(report) => {
                    if let Some(roster_path) = write_roster {
                        let toml_text = render_h_rayon_roster_toml(&report);
                        if let Err(e) = fs::write(&roster_path, toml_text) {
                            eprintln!("failed writing roster `{}`: {e}", roster_path.display());
                            return ExitCode::from(5);
                        }
                    }
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&report).expect("serialize PartHReport")
                    );
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "part-l" => {
            let Some(plant_dir) = plant_fixtures else {
                return usage();
            };
            match run_part_l_highs(&plant_dir, lock_path.as_deref()) {
                Ok(report) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&report).expect("serialize PartLHighsReport")
                    );
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "scipy-diff" => {
            let Some(int_dir) = int_fixtures else {
                return usage();
            };
            match run_scipy_diff(&int_dir, python_bin.as_deref(), require_scipy.as_deref()) {
                Ok(report) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&report).expect("serialize ScipyDiffReport")
                    );
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "controls" => {
            let (Some(int_dir), Some(plant_dir)) = (int_fixtures, plant_fixtures) else {
                return usage();
            };
            let exe = std::env::current_exe().expect("resolve current fquarry-oracles binary");
            let part_h =
                match run_part_h_subprocess(&exe, &int_dir, &plant_dir, lock_path.as_deref()) {
                    Ok(r) => r,
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                };
            let mut_h = match run_mutated_part_h_t16_control(&part_h) {
                Ok(refusal) => refusal,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let mut_l = match run_mutated_lp_shift_control(&plant_dir) {
                Ok(refusal) => refusal,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let ref_531 = match run_scipy_diff(&int_dir, Some("/nonexistent-python-scipy"), None) {
                Err(err)
                    if err.code == FQUARRY_REF_531 && err.exit_code == FQUARRY_REF_531_EXIT =>
                {
                    err
                }
                other => {
                    eprintln!("ref-531 control failed: {other:?}");
                    return ExitCode::from(8);
                }
            };
            let ref_530 =
                match run_scipy_diff(&int_dir, python_bin.as_deref(), Some("0.0.0-invalid-pin")) {
                    Err(err)
                        if err.code == FQUARRY_REF_530 && err.exit_code == FQUARRY_REF_530_EXIT =>
                    {
                        Some(err)
                    }
                    Err(err) if err.code == FQUARRY_REF_531 => Some(err),
                    other => {
                        eprintln!("ref-530 control failed: {other:?}");
                        return ExitCode::from(8);
                    }
                };
            let out = serde_json::json!({
                "mut_h_rayon_t16_digest": mut_h,
                "mut_lp_obj_shift_2e_7": mut_l,
                "ref_531_scipy_unavailable": ref_531,
                "ref_530_scipy_pin_mismatch": ref_530,
            });
            println!("{}", serde_json::to_string_pretty(&out).expect("json"));
            ExitCode::from(0)
        }
        "run-all" => {
            let (Some(int_dir), Some(plant_dir)) = (int_fixtures, plant_fixtures) else {
                return usage();
            };
            let exe = std::env::current_exe().expect("resolve current fquarry-oracles binary");
            let part_h =
                match run_part_h_subprocess(&exe, &int_dir, &plant_dir, lock_path.as_deref()) {
                    Ok(r) => r,
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                };
            let part_l = match run_part_l_highs(&plant_dir, lock_path.as_deref()) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let scipy_res =
                run_scipy_diff(&int_dir, python_bin.as_deref(), require_scipy.as_deref());

            if let Some(roster_path) = write_roster {
                let toml_text = render_h_rayon_roster_toml(&part_h);
                if let Err(e) = fs::write(&roster_path, toml_text) {
                    eprintln!("failed writing roster `{}`: {e}", roster_path.display());
                    return ExitCode::from(5);
                }
            }
            if let Some(dir) = out_dir {
                if let Err(e) = fs::create_dir_all(&dir) {
                    eprintln!("failed creating `{}`: {e}", dir.display());
                    return ExitCode::from(5);
                }
                let _ = fs::write(
                    dir.join("h-rayon-roster.toml"),
                    render_h_rayon_roster_toml(&part_h),
                );
                let _ = fs::write(
                    dir.join("part-h-report.json"),
                    serde_json::to_string_pretty(&part_h).expect("json"),
                );
                let _ = fs::write(
                    dir.join("part-l-highs-report.json"),
                    serde_json::to_string_pretty(&part_l).expect("json"),
                );
                match &scipy_res {
                    Ok(sr) => {
                        let _ = fs::write(
                            dir.join("scipy-diff-report.json"),
                            serde_json::to_string_pretty(sr).expect("json"),
                        );
                    }
                    Err(refusal) => {
                        let _ = fs::write(
                            dir.join("scipy-diff-refusal.json"),
                            serde_json::to_string_pretty(refusal).expect("json"),
                        );
                    }
                }
            }

            let summary = serde_json::json!({
                "part_h": {
                    "case_count": part_h.case_count,
                    "outputs_per_oracle_build": part_h.outputs_per_oracle_build,
                    "observed_threads": part_h.observed_threads,
                    "matching_triples": part_h.matching_triples,
                    "bitwise_thread_parity": part_h.bitwise_thread_parity,
                    "roster_digest": part_h.roster_digest.as_str(),
                    "target_triple": part_h.target_triple,
                    "runner_host": part_h.runner_host,
                },
                "part_l": {
                    "case_count": part_l.case_count,
                    "all_passed": part_l.all_passed,
                    "max_error_decimal": part_l.max_error_decimal,
                    "degenerate_le_one_sided_passed": part_l.degenerate_le_one_sided_passed,
                    "report_digest": part_l.report_digest.as_str(),
                },
                "scipy_diff": match &scipy_res {
                    Ok(sr) => serde_json::json!({
                        "status": "ok",
                        "oracle_build": sr.oracle_build,
                        "case_count": sr.case_count,
                        "all_passed": sr.all_passed,
                        "max_error_decimal": sr.max_error_decimal,
                        "report_digest": sr.report_digest.as_str(),
                    }),
                    Err(err) => serde_json::json!({
                        "status": "refused",
                        "code": err.code,
                        "exit_code": err.exit_code,
                        "detail": err.detail,
                    }),
                }
            });
            println!("{}", serde_json::to_string_pretty(&summary).expect("json"));
            match scipy_res {
                Ok(_) => ExitCode::from(0),
                Err(err) => ExitCode::from(err.exit_code),
            }
        }
        "dump-exchange" => {
            let (Some(int_dir), Some(plant_dir)) = (int_fixtures, plant_fixtures) else {
                return usage();
            };
            let exe = std::env::current_exe().expect("resolve current fquarry-oracles binary");
            let lock_text = lock_path
                .as_deref()
                .and_then(|p| fs::read_to_string(p).ok());
            let part_h =
                match run_part_h_subprocess(&exe, &int_dir, &plant_dir, lock_path.as_deref()) {
                    Ok(r) => r,
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                };
            let part_l = match run_part_l_highs(&plant_dir, lock_path.as_deref()) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let scipy_res =
                run_scipy_diff(&int_dir, python_bin.as_deref(), require_scipy.as_deref());
            let roster_toml = render_h_rayon_roster_toml(&part_h);
            let bundle = serde_json::json!({
                "oracle_cargo_lock": lock_text,
                "h_rayon_roster_toml": roster_toml,
                "part_h": part_h,
                "part_l": part_l,
                "scipy_diff": match &scipy_res {
                    Ok(sr) => serde_json::to_value(sr).expect("scipy json"),
                    Err(err) => serde_json::json!({ "refused": err }),
                },
            });
            println!("===FQUARRY_ORACLE_EXCHANGE_BEGIN===");
            println!("{}", serde_json::to_string(&bundle).expect("bundle json"));
            println!("===FQUARRY_ORACLE_EXCHANGE_END===");
            match scipy_res {
                Ok(_) => ExitCode::from(0),
                Err(err) => ExitCode::from(err.exit_code),
            }
        }
        _ => usage(),
    }
}
