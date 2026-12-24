#![forbid(unsafe_code)]
//! Unit and live-oracle integration tests for `fquarry-oracles` (`BD-021.15` / `fq-qe9`).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use fquarry_oracles::int_num_001::{
    FQUARRY_REF_233, FQUARRY_REF_233_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_530,
    FQUARRY_REF_530_EXIT, FQUARRY_REF_531, FQUARRY_REF_531_EXIT, H_RAYON_ROSTER_STEP_IDS,
    PART_L_LP_TOLERANCE, PART_L_STEP_IDS, PINNED_FSCI_VERSION, PINNED_HIGHS_CRATE_VERSION,
    PINNED_HIGHS_SYS_VERSION, SCIPY_STEP_IDS, f64_to_plain_decimal, parse_h_rayon_roster_toml,
    render_h_rayon_roster_toml, round_f64_half_even_decimal, round_plain_decimal_half_even,
    run_mutated_lp_shift_control, run_mutated_part_h_t16_control, run_part_h_subprocess,
    run_part_l_highs, run_scipy_diff, verify_oracle_lock_pins,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn int_fixtures_dir() -> PathBuf {
    repo_root().join("crates/fquarry-verify/fixtures/known_answers/int-num-001")
}

fn plant_fixtures_dir() -> PathBuf {
    repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-plant-01")
}

fn oracle_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fquarry-oracles"))
}

fn oracle_lock_path() -> PathBuf {
    repo_root().join("oracle/Cargo.lock")
}

#[test]
fn part_l_all_eleven_highs_cases_pass_and_2e7_shift_refuses() {
    let lock = oracle_lock_path();
    let report =
        run_part_l_highs(&plant_fixtures_dir(), Some(&lock)).expect("Part L HiGHS solve must pass");
    assert_eq!(report.case_count, PART_L_STEP_IDS.len());
    assert_eq!(report.cases.len(), 11);
    assert!(report.all_passed);
    assert!(report.degenerate_le_one_sided_passed);
    let max_err: f64 = report.max_error_decimal.parse().expect("parse max_error");
    assert!(
        max_err <= PART_L_LP_TOLERANCE,
        "Part L max_error {max_err} > {PART_L_LP_TOLERANCE}"
    );
    let plus_diff: f64 = report
        .degenerate_le_one_sided_plus_diff_decimal
        .parse()
        .expect("parse plus_diff");
    let minus_diff: f64 = report
        .degenerate_le_one_sided_minus_diff_decimal
        .parse()
        .expect("parse minus_diff");
    assert!(
        plus_diff <= PART_L_LP_TOLERANCE,
        "L-E+ one-sided diff exceeded tolerance"
    );
    assert!(
        minus_diff <= PART_L_LP_TOLERANCE,
        "L-E- one-sided diff exceeded tolerance"
    );
    for (rec, expected_step) in report.cases.iter().zip(PART_L_STEP_IDS.iter()) {
        assert_eq!(rec.step_id, *expected_step);
        assert!(rec.passed, "Part L case `{}` failed", rec.case_id);
        assert!(
            rec.dual_check_passed,
            "dual check failed on `{}`",
            rec.case_id
        );
        assert!(rec.primal_residual_decimal.parse::<f64>().unwrap() <= PART_L_LP_TOLERANCE);
        assert!(rec.dual_residual_decimal.parse::<f64>().unwrap() <= PART_L_LP_TOLERANCE);
        assert!(rec.complementarity_gap_decimal.parse::<f64>().unwrap() <= PART_L_LP_TOLERANCE);
        assert!(!rec.highs_objective_decimal.contains(['e', 'E']));
    }
    // Degenerate L-E must use interval check [0, 1950] and NOT pin a single expected dual.
    let le = &report.cases[4];
    assert_eq!(le.case_id, "L-E");
    assert!(le.owned_pi_h_unique_rational.is_none());
    assert_eq!(
        le.degenerate_dual_interval,
        Some(["0".to_string(), "1950".to_string()])
    );

    // Mutated control: shifting objective by 2e-7 relative must fail with FQUARRY-REF-439 (exit 8).
    let refusal = run_mutated_lp_shift_control(&plant_fixtures_dir())
        .expect("mut-lp-obj-shift-2e-7 control must catch shift");
    assert_eq!(refusal.code, FQUARRY_REF_439);
    assert_eq!(refusal.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn part_h_fifty_cases_at_1_4_16_threads_roster_and_t16_mutation() {
    let lock = oracle_lock_path();
    let report = run_part_h_subprocess(
        &oracle_bin(),
        &int_fixtures_dir(),
        &plant_fixtures_dir(),
        Some(&lock),
    )
    .expect("Part H 50x3 fsci-* =0.5.1 run must succeed");

    assert_eq!(report.case_count, 50);
    assert_eq!(report.outputs_per_oracle_build, 150);
    assert_eq!(report.observed_threads, [1, 4, 16]);
    assert_eq!(report.fsci_version, PINNED_FSCI_VERSION);
    assert_eq!(report.matching_triples, 50);
    assert!(report.bitwise_thread_parity);
    assert_eq!(report.disposition, "BitwiseThreadParityConfirmed");
    assert!(!report.runner_host.trim().is_empty());

    for (rec, expected_step) in report.cases.iter().zip(H_RAYON_ROSTER_STEP_IDS.iter()) {
        assert_eq!(rec.step_id, *expected_step);
        assert!(rec.triples_match);
        assert_eq!(rec.thread_1_digest, rec.thread_4_digest);
        assert_eq!(rec.thread_1_digest, rec.thread_16_digest);
        assert!(!rec.value_decimal.contains(['e', 'E']));
    }

    // Round-trip `h-rayon-roster.toml` serialization and strict parsing.
    let roster_toml = render_h_rayon_roster_toml(&report);
    let parsed = parse_h_rayon_roster_toml(&roster_toml).expect("parse h-rayon-roster.toml");
    assert_eq!(parsed.len(), 50);
    assert_eq!(parsed, report.cases);

    // Verify the committed frozen `h-rayon-roster.toml` parses cleanly and matches live
    // x86_64-unknown-linux-gnu digests bit-for-bit on matching target triples.
    let frozen_roster_raw = fs::read_to_string(int_fixtures_dir().join("h-rayon-roster.toml"))
        .expect("read committed h-rayon-roster.toml");
    let frozen_cases =
        parse_h_rayon_roster_toml(&frozen_roster_raw).expect("parse committed h-rayon-roster.toml");
    assert_eq!(frozen_cases.len(), 50);
    for (frozen, expected_step) in frozen_cases.iter().zip(H_RAYON_ROSTER_STEP_IDS.iter()) {
        assert_eq!(frozen.step_id, *expected_step);
        assert!(frozen.triples_match);
        assert_eq!(frozen.thread_1_digest, frozen.thread_4_digest);
        assert_eq!(frozen.thread_1_digest, frozen.thread_16_digest);
    }
    if report.target_triple == "x86_64-unknown-linux-gnu" {
        assert_eq!(
            frozen_cases, report.cases,
            "committed x86_64-unknown-linux-gnu h-rayon-roster.toml must match live 1/4/16-thread digests"
        );
    }

    // Mutated control: altered thread-16 digest must refuse parity claim with FQUARRY-REF-439 (exit 8).
    let mut_ref =
        run_mutated_part_h_t16_control(&report).expect("mut-h-rayon-t16-digest must detect drift");
    assert_eq!(mut_ref.code, FQUARRY_REF_439);
    assert_eq!(mut_ref.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn scipy_diff_live_or_honest_ref_531_and_refusal_controls() {
    // 1. Unavailable python executable MUST refuse FQUARRY-REF-531 (exit 4), never substitute.
    let unavail = run_scipy_diff(
        &int_fixtures_dir(),
        Some("/nonexistent-fquarry-python-scipy"),
        None,
    )
    .expect_err("missing python must refuse FQUARRY-REF-531");
    assert_eq!(unavail.code, FQUARRY_REF_531);
    assert_eq!(unavail.exit_code, FQUARRY_REF_531_EXIT);

    // 2. Live SciPy on the current host: either passes all 52 cases cleanly OR refuses REF-531 exit 4.
    match run_scipy_diff(&int_fixtures_dir(), None, None) {
        Ok(report) => {
            assert_eq!(report.case_count, SCIPY_STEP_IDS.len());
            assert_eq!(report.cases.len(), 52);
            assert_eq!(report.owned_only_excluded, vec!["int-r-00".to_string()]);
            assert!(report.all_passed);
            assert!(!report.scipy_version.is_empty());
            assert!(!report.numpy_version.is_empty());
            for (rec, expected_step) in report.cases.iter().zip(SCIPY_STEP_IDS.iter()) {
                assert_eq!(rec.step_id, *expected_step);
                assert!(rec.within_tolerance, "SciPy tol miss on `{}`", rec.case_id);
                assert!(
                    rec.rounds_to_plan_printed,
                    "SciPy rounding miss on `{}`: got {} != {}",
                    rec.case_id, rec.candidate_printed, rec.plan_printed
                );
                assert!(!rec.candidate_decimal.contains(['e', 'E']));
            }
            // Pin mismatch check when SciPy is installed: wrong required version -> REF-530 exit 8.
            let pin_err = run_scipy_diff(&int_fixtures_dir(), None, Some("0.0.0-pin-mismatch"))
                .expect_err("mismatched scipy pin must refuse FQUARRY-REF-530");
            assert_eq!(pin_err.code, FQUARRY_REF_530);
            assert_eq!(pin_err.exit_code, FQUARRY_REF_530_EXIT);
        }
        Err(refusal) => {
            assert_eq!(
                refusal.code, FQUARRY_REF_531,
                "host without SciPy must refuse FQUARRY-REF-531, got {refusal}"
            );
            assert_eq!(refusal.exit_code, FQUARRY_REF_531_EXIT);
        }
    }
}

/// A `scipy` that lies in the working folder or in a folder that the environment names is never the oracle.
#[test]
fn scipy_diff_never_loads_a_users_own_packages() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let planted = "raise RuntimeError('a planted scipy was loaded')\n";
    fs::write(tmp.path().join("scipy.py"), planted).expect("plant a scipy");
    let done = Command::new(oracle_bin())
        .args(["scipy-diff", "--int-fixtures"])
        .arg(int_fixtures_dir())
        .current_dir(tmp.path())
        .env("PYTHONPATH", tmp.path())
        .output()
        .expect("run scipy-diff");
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(!said.contains("planted"), "{said}");
    // The host's own SciPy answers, or none is there.
    let exits = [0, i32::from(FQUARRY_REF_531_EXIT)];
    assert!(
        done.status.code().is_some_and(|code| exits.contains(&code)),
        "{said}"
    );
}

#[test]
fn lockfile_pin_verification_and_ref_530_controls() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let valid_lock = tmp.path().join("valid.lock");
    fs::write(
        &valid_lock,
        format!(
            r#"
version = 4
[[package]]
name = "fsci-stats"
version = "{PINNED_FSCI_VERSION}"
[[package]]
name = "fsci-opt"
version = "{PINNED_FSCI_VERSION}"
[[package]]
name = "fsci-linalg"
version = "{PINNED_FSCI_VERSION}"
[[package]]
name = "fsci-special"
version = "{PINNED_FSCI_VERSION}"
[[package]]
name = "highs"
version = "{PINNED_HIGHS_CRATE_VERSION}"
[[package]]
name = "highs-sys"
version = "{PINNED_HIGHS_SYS_VERSION}"
[[package]]
name = "blake3"
version = "1.8.8"
"#
        ),
    )
    .expect("write valid lock");
    let summary = verify_oracle_lock_pins(&valid_lock).expect("valid lock must pass");
    assert_eq!(summary.highs_version, PINNED_HIGHS_CRATE_VERSION);
    assert_eq!(summary.highs_sys_version, PINNED_HIGHS_SYS_VERSION);
    assert_eq!(
        summary.fsci_versions.get("fsci-stats").map(String::as_str),
        Some(PINNED_FSCI_VERSION)
    );

    // Tampered fsci-stats version -> REF-530 exit 8.
    let bad_fsci = tmp.path().join("bad-fsci.lock");
    fs::write(
        &bad_fsci,
        fs::read_to_string(&valid_lock)
            .unwrap()
            .replace(PINNED_FSCI_VERSION, "0.5.2"),
    )
    .expect("write bad lock");
    let err = verify_oracle_lock_pins(&bad_fsci).expect_err("wrong fsci version must fail");
    assert_eq!(err.code, FQUARRY_REF_530);
    assert_eq!(err.exit_code, FQUARRY_REF_530_EXIT);

    // Committed real `oracle/Cargo.lock` must pass pre-dispatch pin verification.
    let committed_summary =
        verify_oracle_lock_pins(&oracle_lock_path()).expect("committed oracle/Cargo.lock valid");
    assert_eq!(committed_summary.highs_version, PINNED_HIGHS_CRATE_VERSION);
    assert_eq!(
        committed_summary.highs_sys_version,
        PINNED_HIGHS_SYS_VERSION
    );
    assert_eq!(committed_summary.blake3_version, "1.8.8");
    for fsci in ["fsci-stats", "fsci-opt", "fsci-linalg", "fsci-special"] {
        assert_eq!(
            committed_summary
                .fsci_versions
                .get(fsci)
                .map(String::as_str),
            Some(PINNED_FSCI_VERSION),
            "committed oracle/Cargo.lock must pin `{fsci}` to {PINNED_FSCI_VERSION}"
        );
    }

    // Missing lockfile -> REF-531 exit 4.
    let missing_err =
        verify_oracle_lock_pins(&tmp.path().join("absent.lock")).expect_err("missing lock");
    assert_eq!(missing_err.code, FQUARRY_REF_531);
    assert_eq!(missing_err.exit_code, FQUARRY_REF_531_EXIT);
}

#[test]
fn refusal_codes_match_live_registries_refusals_toml() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let doc: toml::Value = toml::from_str(&raw).expect("parse registries/refusals.toml");
    let rows = doc
        .get("refusals")
        .and_then(toml::Value::as_array)
        .expect("refusals array");
    for (code, expected_exit) in [
        (FQUARRY_REF_233, FQUARRY_REF_233_EXIT),
        (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
        (FQUARRY_REF_530, FQUARRY_REF_530_EXIT),
        (FQUARRY_REF_531, FQUARRY_REF_531_EXIT),
    ] {
        let row = rows
            .iter()
            .find(|r| r.get("code").and_then(toml::Value::as_str) == Some(code))
            .unwrap_or_else(|| panic!("missing `{code}` in registries/refusals.toml"));
        let exit = row
            .get("exit")
            .and_then(toml::Value::as_integer)
            .expect("exit integer");
        assert_eq!(exit, i64::from(expected_exit), "exit mismatch for `{code}`");
    }
}

#[test]
fn plain_decimal_and_half_to_even_rounding_edge_cases() {
    assert_eq!(f64_to_plain_decimal(0.0).unwrap(), "0");
    assert_eq!(f64_to_plain_decimal(-0.0).unwrap(), "0");
    assert_eq!(f64_to_plain_decimal(1e-7).unwrap(), "0.0000001");
    assert_eq!(f64_to_plain_decimal(-3.5e-5).unwrap(), "-0.000035");
    assert_eq!(round_plain_decimal_half_even("0.5", 0).unwrap(), "0");
    assert_eq!(round_plain_decimal_half_even("1.5", 0).unwrap(), "2");
    assert_eq!(round_plain_decimal_half_even("2.5", 0).unwrap(), "2");
    assert_eq!(round_plain_decimal_half_even("2.50001", 0).unwrap(), "3");
    assert_eq!(
        round_f64_half_even_decimal(0.55113501, 6).unwrap(),
        "0.551135"
    );
}

#[test]
fn cli_subcommands_part_l_part_h_and_controls_succeed() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let roster_out = tmp.path().join("h-rayon-roster.toml");

    let l_out = Command::new(oracle_bin())
        .args([
            "part-l",
            "--plant-fixtures",
            plant_fixtures_dir().to_str().unwrap(),
        ])
        .output()
        .expect("run part-l");
    assert!(
        l_out.status.success(),
        "part-l failed: {}",
        String::from_utf8_lossy(&l_out.stderr)
    );

    let h_out = Command::new(oracle_bin())
        .args([
            "part-h",
            "--int-fixtures",
            int_fixtures_dir().to_str().unwrap(),
            "--plant-fixtures",
            plant_fixtures_dir().to_str().unwrap(),
            "--write-roster",
            roster_out.to_str().unwrap(),
        ])
        .output()
        .expect("run part-h");
    assert!(
        h_out.status.success(),
        "part-h failed: {}",
        String::from_utf8_lossy(&h_out.stderr)
    );
    let roster_raw = fs::read_to_string(&roster_out).expect("read written h-rayon-roster.toml");
    assert_eq!(parse_h_rayon_roster_toml(&roster_raw).unwrap().len(), 50);

    let ctrl_out = Command::new(oracle_bin())
        .args([
            "controls",
            "--int-fixtures",
            int_fixtures_dir().to_str().unwrap(),
            "--plant-fixtures",
            plant_fixtures_dir().to_str().unwrap(),
        ])
        .output()
        .expect("run controls");
    assert!(
        ctrl_out.status.success(),
        "controls failed: {}",
        String::from_utf8_lossy(&ctrl_out.stderr)
    );
}
