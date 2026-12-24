//! Integration tests for `fquarry data license-check|notice|export` and M0 `market` refusal
//! (`BD-019.02`, §§38.6–38.7, §21.6, INV-SURF-11).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_cli::envelope::decode_rendered_line;
use fquarry_cli::{encode, run};
use fquarry_wire::envelope::{Envelope, ExitCode};
use serde_json::{Value, json};

const T_START: &str = "1767225600000000000";
const T_END: &str = "1893456000000000000";

fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_owned()).collect()
}

fn scratch_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "fquarry_bd019_02_{tag}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_bin(args: &[&str], envs: &[(&str, &str)]) -> (i32, Envelope<Value>) {
    run_in(Path::new("."), args, envs)
}

fn run_in(folder: &Path, args: &[&str], envs: &[(&str, &str)]) -> (i32, Envelope<Value>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fquarry"));
    cmd.args(args).current_dir(folder);
    cmd.env_remove("FQUARRY_STAGING_DIR");
    cmd.env_remove("FQUARRY_EXPORT_RECIPIENT");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("spawn fquarry");
    assert!(
        out.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = out.status.code().expect("exit code");
    let (env, _) = decode_rendered_line(&out.stdout).expect("strict FMT-ENV-1 decode");
    assert_eq!(code, i32::from(env.exit.as_u8()));
    (code, env)
}

fn grant_json(source_id: &str, recipient: &str, terms_sha: &str) -> Value {
    json!({
        "grant_id": format!("grant.test.{source_id}"),
        "source_id": source_id,
        "cut_id": "cut.m0.test",
        "artifact_class": "derived_claims_projection",
        "purpose": "public_analysis",
        "recipient": recipient,
        "valid_start_ns": T_START,
        "valid_end_ns": T_END,
        "terms_sha256": terms_sha,
    })
}

#[test]
fn data_license_check_t4_refusal_remedy_and_honest_terms_status() {
    // T4 source without --show-clean-alternative refuses FQUARRY-REF-251 (exit 7).
    let ref_env = run(&argv(&[
        "data",
        "license-check",
        "--source",
        "osm.landuse_quarry",
        "--json",
    ]));
    assert_eq!(ref_env.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(ref_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-251");
    assert_eq!(ref_env.next_actions.len(), 1);
    let remedy_argv = &ref_env.next_actions[0].argv;
    assert_eq!(remedy_argv[0], "fquarry");
    assert!(remedy_argv.iter().any(|a| a == "--show-clean-alternative"));

    // Execute the emitted next_action verbatim -> exit 0 with clean_alternative.
    let ok_env = run(&remedy_argv[1..]);
    assert_eq!(ok_env.exit, ExitCode::Ok);
    let data = ok_env.data.as_ref().unwrap();
    assert!(
        data["clean_alternative"]
            .as_str()
            .unwrap()
            .contains("msha.mines")
    );
    assert!(encode(&ok_env).is_ok());

    // Defect 1(d) planted negative: uncaptured `terms_sha256` MUST emit `null` + `UncapturedPendingMirror`,
    // NEVER a fabricated BLAKE3 URL hash with `CatalogVerified`.
    let src_env = run(&argv(&[
        "data",
        "license-check",
        "--source",
        "msha.mines",
        "--json",
    ]));
    assert_eq!(src_env.exit, ExitCode::Ok);
    let sdata = src_env.data.as_ref().unwrap();
    assert!(
        sdata["terms_sha256"].is_null(),
        "uncaptured terms_sha256 must be null"
    );
    assert_eq!(sdata["terms_capture_status"], "UncapturedPendingMirror");
    assert_eq!(sdata["review_status"], "CatalogUncapturedTerms");
}

#[test]
fn data_notice_export_g_data_lic_and_g_data_conf_enforcement() {
    let stage = scratch_dir("export_stage");
    let stage_str = stage.to_str().unwrap();
    let grants_dir = stage.join("grants");
    fs::create_dir_all(&grants_dir).unwrap();

    // 1. `data notice --write-notices` writes NOTICE.txt, attribution_map.json, AND notice_bundle.json.
    let (nc, notice_env) = run_bin(
        &[
            "data",
            "notice",
            "--corpus",
            "overture-places-t2",
            "--write-notices",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(nc, 0);
    let notice_dir = stage.join("notices").join("overture-places-t2");
    assert!(notice_dir.join("NOTICE.txt").is_file());
    assert!(notice_dir.join("attribution_map.json").is_file());
    assert!(notice_dir.join("notice_bundle.json").is_file());
    let notice_txt = fs::read_to_string(notice_dir.join("NOTICE.txt")).unwrap();
    assert!(notice_txt.contains("Apache-2.0"));
    assert!(notice_txt.contains("CDLA-Permissive-2.0"));
    assert_eq!(notice_env.data.as_ref().unwrap()["entry_count"], 3);

    // 2. Defect 1(b) planted negative: `data export` WITHOUT staged grants refuses FQUARRY-REF-253 (exit 7)!
    let (no_grant_code, no_grant_env) = run_bin(
        &[
            "data",
            "export",
            "--corpus",
            "nj-ag-e791-t3",
            "--mode",
            "derived-claims-only",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(no_grant_code, 7);
    assert_eq!(
        no_grant_env.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-253"
    );

    // 3. Raw export of E791 NJ AG complaint -> FQUARRY-REF-264 (exit 7).
    let (raw_code, raw_env) = run_bin(
        &[
            "data",
            "export",
            "--corpus",
            "nj-ag-e791-t3",
            "--mode",
            "raw",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(raw_code, 7);
    assert_eq!(raw_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-264");

    // Stage REAL grants for `nj-ag-e791-t3`, then execute emitted remedy -> exit 0 + review_receipt!
    let nj_grants = vec![
        grant_json(
            "doj_ftc.doc_1999_2492",
            "staged-human-review",
            &"a".repeat(64),
        ),
        grant_json(
            "doj_ftc.doc_nj_asphalt",
            "staged-human-review",
            &"b".repeat(64),
        ),
    ];
    fs::write(
        grants_dir.join("nj-ag-e791-t3.json"),
        serde_json::to_vec(&nj_grants).unwrap(),
    )
    .unwrap();
    let remedy: Vec<&str> = raw_env.next_actions[0]
        .argv
        .iter()
        .skip(1)
        .map(String::as_str)
        .collect();
    let (ok_code, export_ok) = run_bin(&remedy, &[("FQUARRY_STAGING_DIR", stage_str)]);
    assert_eq!(ok_code, 0);
    assert!(!export_ok.receipts.is_empty());
    let data = export_ok.data.as_ref().unwrap();
    assert_eq!(data["review_status"], "PendingHumanReview");
    assert_eq!(data["external_release_cleared"], false);
    assert_eq!(data["guards_passed"], json!(["G-DATA-LIC", "G-DATA-CONF"]));

    // 4. Defect 1(b) planted negative: T2 `ca-dmr-t2` with grants but WITHOUT staged notice refuses REF-253!
    let ca_grants = vec![grant_json(
        "ca.dmr_mines",
        "staged-human-review",
        &"c".repeat(64),
    )];
    fs::write(
        grants_dir.join("ca-dmr-t2.json"),
        serde_json::to_vec(&ca_grants).unwrap(),
    )
    .unwrap();
    let (t2_no_notice_code, t2_no_notice_env) = run_bin(
        &[
            "data",
            "export",
            "--corpus",
            "ca-dmr-t2",
            "--mode",
            "derived-claims-only",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(t2_no_notice_code, 7);
    assert_eq!(
        t2_no_notice_env.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-253"
    );

    // 5. Defect 1(a) planted negative: `data export --corpus mvc-0` EVEN WITH full grants & staged notices
    //    MUST REFUSE via `G-DATA-CONF` (AgencySuppression / PiiStripRequired active on mvc-0)!
    let (mvc0_notice_code, _) = run_bin(
        &[
            "data",
            "notice",
            "--corpus",
            "mvc-0",
            "--write-notices",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(mvc0_notice_code, 0);
    let (cat_code, cat_env) = run_bin(&["data", "catalog", "--json"], &[]);
    assert_eq!(cat_code, 0);
    let mvc0_grants: Vec<Value> = cat_env.data.as_ref().unwrap()["sources"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["tier_key"] != "T4")
        .map(|s| {
            grant_json(
                s["source_id"].as_str().unwrap(),
                "staged-human-review",
                &"d".repeat(64),
            )
        })
        .collect();
    fs::write(
        grants_dir.join("mvc-0.json"),
        serde_json::to_vec(&mvc0_grants).unwrap(),
    )
    .unwrap();
    let (mvc0_exp_code, mvc0_exp_env) = run_bin(
        &[
            "data",
            "export",
            "--corpus",
            "mvc-0",
            "--mode",
            "derived-claims-only",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(
        mvc0_exp_code, 7,
        "mvc-0 export must refuse under G-DATA-CONF"
    );
    let refused_code = mvc0_exp_env.refusal.as_ref().unwrap().code.as_str();
    assert!(
        matches!(refused_code, "FQUARRY-REF-252" | "FQUARRY-REF-265"),
        "expected G-DATA-CONF refusal 252 or 265, got {refused_code}"
    );

    // 6. Defect 1(c) planted negative: `data license-check --corpus mvc-0 --check-joint-diff`
    //    WITHOUT staged cells reports `joint_differencing_checked == false`, `"NoCellsSupplied"`,
    //    and catches conflict when conflicting cells ARE staged!
    let (lc_code, lc_env) = run_bin(
        &[
            "data",
            "license-check",
            "--corpus",
            "mvc-0",
            "--check-joint-diff",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(lc_code, 0);
    assert_eq!(
        lc_env.data.as_ref().unwrap()["joint_differencing_checked"],
        false
    );
    assert_eq!(
        lc_env.data.as_ref().unwrap()["joint_differencing_status"],
        "NoCellsSupplied"
    );

    let cells_dir = stage.join("disclosure_cells");
    fs::create_dir_all(&cells_dir).unwrap();
    fs::write(
        cells_dir.join("mvc-0.json"),
        serde_json::to_vec(&json!({
            "prior_released_cells": [
                {"cell_id": "U", "scope_key": "ca-kern", "operation_ids": ["op1","op2","op3","op4","op5","op6","op7"], "total_value": 700},
                {"cell_id": "A", "scope_key": "ca-kern", "operation_ids": ["op1","op2","op3","op4"], "total_value": 400}
            ],
            "candidate_cells": [
                {"cell_id": "B", "scope_key": "ca-kern", "operation_ids": ["op4","op5","op6","op7"], "total_value": 400}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let (diff_code, diff_env) = run_bin(
        &[
            "data",
            "license-check",
            "--corpus",
            "mvc-0",
            "--check-joint-diff",
            "--json",
        ],
        &[("FQUARRY_STAGING_DIR", stage_str)],
    );
    assert_eq!(diff_code, 7);
    assert_eq!(diff_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-252");
}

/// Each refusal names a command that leads on: to the notice, then to the guide, whose files and fields are enough for a
/// release that waits for a person. The grant itself is the owner's act; this one is made up.
#[test]
fn a_refused_export_leads_to_a_release_that_waits_for_review() {
    let dir = scratch_dir("notice_folder");
    let notice = ["data", "notice", "--corpus", "ca-dmr-t2", "--write-notices"];
    let (exit, refused) = run_in(&dir, &notice, &[]);
    assert_eq!(
        (exit, refused.refusal.unwrap().code.as_str()),
        (2, "FQUARRY-REF-492")
    );
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);

    let export = ["data", "export", "--corpus", "ca-dmr-t2"];
    let (_, refused) = run_in(&dir, &export, &[]);
    let why = refused.refusal.unwrap();
    assert_eq!(why.reason, "missing_fmt_notice_1");
    assert!(why.hint.unwrap().contains("FQUARRY_STAGING_DIR"));
    let next: Vec<&str> = refused.next_actions[0].argv[1..]
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(run_in(&dir, &next, &[]).0, 0, "{next:?}");
    assert!(
        dir.join("staging/notices/ca-dmr-t2/notice_bundle.json")
            .is_file()
    );
    let staged = [("FQUARRY_STAGING_DIR", "staging")];
    let (_, refused) = run_in(&dir, &export, &staged);
    assert_eq!(refused.refusal.unwrap().reason, "uncovered_source_grant");

    let guide = run(&refused.next_actions[0].argv[1..]).data.unwrap();
    let guide = &guide["data_export"];
    let values = grant_json(
        "ca.dmr_mines",
        guide["default_recipient"].as_str().unwrap(),
        &"c".repeat(64),
    );
    let mut grant = json!({});
    for field in guide["grant_fields"].as_array().unwrap() {
        let field = field.as_str().unwrap();
        grant[field] = values[field].clone();
    }
    fs::create_dir(dir.join("staging/grants")).unwrap();
    fs::write(
        dir.join("staging/grants/ca-dmr-t2.json"),
        json!([grant]).to_string(),
    )
    .unwrap();
    let (exit, release) = run_in(&dir, &export, &staged);
    assert_eq!(exit, 0, "{:?}", release.refusal);
    let release = release.data.unwrap();
    assert_eq!(release["review_status"], "PendingHumanReview");
    assert_eq!(release["external_release_cleared"], false);
}

#[test]
fn data_export_fixture_ref_701_m0_remedy_and_market_fence_audit_exit_2() {
    let dir = scratch_dir("fixture701");
    let fixture_path = dir.join("rival_quote.json");
    let fixture = json!({
        "schema": "fquarry.export-check.v1",
        "corpus_id": "rival-test",
        "synthetic": true,
        "source_ids": ["msha.mines"],
        "export_mode": "derived_claims_only",
        "artifact_class": "derived_claims_projection",
        "purpose": "public_analysis",
        "release_purpose": "tenant_internal_analysis",
        "recipient": "operator-1",
        "grants": [grant_json("msha.mines", "operator-1", &"a".repeat(64))],
        "provenance_tags": [
            {
                "kind": "derived_from",
                "upstream_tags": [
                    {
                        "kind": "non_public_competitor_signal",
                        "origin_ref": "renamed_market_index_col"
                    }
                ]
            }
        ]
    });
    fs::write(&fixture_path, serde_json::to_vec(&fixture).unwrap()).unwrap();

    let env = run(&argv(&[
        "data",
        "license-check",
        "--export-path",
        fixture_path.to_str().unwrap(),
        "--json",
    ]));
    assert_eq!(env.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-701");
    assert_eq!(env.next_actions.len(), 1);
    assert_eq!(
        env.next_actions[0].argv,
        vec!["fquarry", "robot-docs", "refusal", "FQUARRY-REF-701"]
    );

    // Execute the M0 remedy verbatim -> exit 0.
    let docs_env = run(&env.next_actions[0].argv[1..]);
    assert_eq!(docs_env.exit, ExitCode::Ok);
    assert_eq!(
        docs_env.data.as_ref().unwrap()["refusal"]["code"],
        "FQUARRY-REF-701"
    );

    // Direct `fquarry market fence-audit` at M0 MUST exit 2 with FQUARRY-REF-492 (§21.6).
    let market_env = run(&argv(&["market", "fence-audit", "--json"]));
    assert_eq!(market_env.exit, ExitCode::Usage);
    assert_eq!(market_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
}
