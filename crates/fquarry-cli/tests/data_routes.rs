//! Integration tests for `fquarry data license-check|notice|export` and M0 `market` refusal
//! (`BD-019.02`, §§38.6–38.7, §21.6, INV-SURF-11).

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_cli::{encode, run};
use fquarry_wire::envelope::ExitCode;
use serde_json::json;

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

#[test]
fn data_license_check_t4_refusal_and_remedy_chain() {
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
}

#[test]
fn data_notice_and_export_raw_refusal_and_derived_remedy() {
    let out_dir = scratch_dir("notice");
    let notice_env = run(&argv(&[
        "data",
        "notice",
        "--corpus",
        "overture-places-t2",
        "--write-notices",
        "--out",
        out_dir.to_str().unwrap(),
        "--json",
    ]));
    assert_eq!(notice_env.exit, ExitCode::Ok);
    assert!(out_dir.join("NOTICE.txt").is_file());
    assert!(out_dir.join("attribution_map.json").is_file());
    let notice_txt = fs::read_to_string(out_dir.join("NOTICE.txt")).unwrap();
    assert!(notice_txt.contains("Apache-2.0"));
    assert!(notice_txt.contains("CDLA-Permissive-2.0"));

    // Raw export of E791 NJ AG complaint inside federal display group -> FQUARRY-REF-264 (exit 7).
    let raw_env = run(&argv(&[
        "data",
        "export",
        "--corpus",
        "nj-ag-e791-t3",
        "--mode",
        "raw",
        "--json",
    ]));
    assert_eq!(raw_env.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(raw_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-264");
    assert_eq!(raw_env.next_actions.len(), 1);
    let remedy = &raw_env.next_actions[0].argv;

    // Execute emitted remedy (--mode derived-claims-only) -> exit 0 + review_receipt.
    let export_ok = run(&remedy[1..]);
    assert_eq!(export_ok.exit, ExitCode::Ok);
    assert!(!export_ok.receipts.is_empty());
    let data = export_ok.data.as_ref().unwrap();
    assert_eq!(data["review_status"], "PendingHumanReview");
    assert_eq!(data["external_release_cleared"], false);

    // Joint-diff license check on mvc-0 exits 0 with provenance & digests.
    let mvc0 = run(&argv(&[
        "data",
        "license-check",
        "--corpus",
        "mvc-0",
        "--check-joint-diff",
        "--json",
    ]));
    assert_eq!(mvc0.exit, ExitCode::Ok);
    assert!(mvc0.data.as_ref().unwrap()["predicate_set_digest"].is_string());
    assert!(mvc0.data.as_ref().unwrap()["notice_digest"].is_string());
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
