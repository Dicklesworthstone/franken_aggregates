//! Public data-quarantine regressions using the same synthetic known answers as ingest.

use std::fs;

use fquarry_cli::run;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::{CORPUS_WIRE_BUDGET, QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::envelope::{Envelope, ExitCode};
use serde_json::{Value, json};
use tempfile::TempDir;

const CASES: &str = include_str!("../../fquarry-wire/tests/fixtures/delimited_quarantine.json");

fn fixture() -> Value {
    let value: Value = serde_json::from_str(CASES).unwrap();
    assert_eq!(value["synthetic"], true);
    value
}

fn quarantine(text: &str, dialect: &str, source: &str) -> Envelope<Value> {
    let temp = TempDir::new().unwrap();
    let input = temp.path().join("input.csv");
    fs::write(&input, text.as_bytes()).unwrap();
    run(&[
        "data".into(),
        "quarantine".into(),
        "--file".into(),
        input.to_str().unwrap().into(),
        "--dialect".into(),
        dialect.into(),
        "--source".into(),
        source.into(),
        "--emit-report".into(),
        "--json".into(),
    ])
}

fn expected_report(case: &Value) -> QuarantineReportWire {
    // Both closures compare the complete wire report, including its canonical digest.
    let mut expected = case["report"].clone();
    let bytes = to_jcs_bytes(&expected, CORPUS_WIRE_BUDGET).unwrap();
    expected["quarantine_sha256"] = json!(sha256_wire_digest(&bytes).as_str());
    serde_json::from_value(expected).unwrap()
}

#[test]
fn public_quarantine_matches_ingest_known_answers_and_original_content_digest() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        let output = quarantine(
            text,
            case["dialect_id"].as_str().unwrap(),
            case["source_id"].as_str().unwrap(),
        );
        assert_eq!(output.exit, ExitCode::Ok, "case {}", case["id"]);
        let data = output.data.as_ref().unwrap();
        let report: QuarantineReportWire = serde_json::from_value(data["report"].clone()).unwrap();
        assert_eq!(report, expected_report(case), "case {}", case["id"]);
        report.verify_digest().unwrap();
        assert!(report.conserves_rows());
        assert_eq!(data["accepted_tons_sum"], case["accepted_tons_sum"]);
        assert_eq!(
            data["content_digest"],
            sha256_wire_digest(text.as_bytes()).as_str()
        );
        if case["id"] == "multiline_phantom_row" {
            assert_eq!(report.rows_in, 1);
            assert_eq!(report.rows_accepted, 1);
            assert_eq!(data["accepted_tons_sum"], "25");
        }
    }
}

#[test]
fn public_quarantine_refuses_malformed_quotes_and_colliding_headers() {
    let fixture = fixture();
    for case in fixture["refusals"].as_array().unwrap() {
        let output = quarantine(
            case["text"].as_str().unwrap(),
            "pa_dep_im_xlsx_v1",
            "pa.dep_im",
        );
        assert_eq!(
            output.exit,
            ExitCode::VerificationFailure,
            "case {}",
            case["id"]
        );
        let refusal = output.refusal.as_ref().unwrap();
        assert_eq!(refusal.code, "FQUARRY-REF-261");
        assert_eq!(refusal.reason, case["reason"].as_str().unwrap());
        assert!(!refusal.why.contains("sensitive"));
        assert!(output.data.is_none());
    }
}

#[test]
fn public_quarantine_scans_complete_malformed_multiline_pii_records() {
    let fixture = fixture();
    let clean = quarantine(
        fixture["pii"]["clean_malformed"].as_str().unwrap(),
        "fmcsa_census_csv_v1",
        "fmcsa.census",
    );
    assert_eq!(clean.exit, ExitCode::Ok);
    let report = &clean.data.as_ref().unwrap()["report"];
    assert_eq!(report["rows_in"], 1);
    assert_eq!(report["rows_quarantined"], 1);
    assert_eq!(report["rows_dropped"], 0);

    let denied = quarantine(
        fixture["pii"]["leak"].as_str().unwrap(),
        "fmcsa_census_csv_v1",
        "fmcsa.census",
    );
    assert_eq!(denied.exit, ExitCode::SafetyOrAuthDenied);
    let refusal = denied.refusal.as_ref().unwrap();
    assert_eq!(refusal.code, "FQUARRY-REF-265");
    assert_eq!(refusal.reason, "pii_residual_token_survived_quarantine");
    assert!(!refusal.why.contains("5558675309"));
    assert!(denied.data.is_none());
}

#[test]
fn accepted_tons_totals_refuse_overflow_and_preserve_exact_boundaries() {
    for (first, second) in [(i128::MAX, 1i128), (i128::MIN, -1i128)] {
        let text = format!("PERMIT_ID,TONS,NOTES\nP1,{first},\nP2,{second},\n");
        let output = quarantine(&text, "pa_dep_im_xlsx_v1", "pa.dep_im");
        assert_eq!(output.exit, ExitCode::VerificationFailure);
        let refusal = output.refusal.as_ref().unwrap();
        assert_eq!(refusal.code, "FQUARRY-REF-261");
        assert_eq!(refusal.reason, "accepted_tons_sum_overflow");
        assert!(refusal.why.contains("data record 2, source line 3"));
        assert!(output.data.is_none());
    }
    for value in [i128::MAX, i128::MIN] {
        let text = format!("PERMIT_ID,TONS,NOTES\nP1,{value},\nP2,0,\n");
        let output = quarantine(&text, "pa_dep_im_xlsx_v1", "pa.dep_im");
        assert_eq!(output.exit, ExitCode::Ok);
        assert_eq!(
            output.data.as_ref().unwrap()["accepted_tons_sum"],
            value.to_string(),
        );
    }
}

#[test]
fn synthetic_biff8_framing_refuses_undeclared_trailing_bytes() {
    // A nominally valid table prefix must not silently discard appended bytes.
    // Every byte of the declared local source belongs to the quarantine decision.
    let temp = TempDir::new().unwrap();
    let input = temp.path().join("table.xls");
    // Only `va_dmm_xls_biff8_v1` declares this container in `registries/dialects.toml`.
    let payload = b"PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\nVA-0001\tPiedmont Stone\tCrushed Stone\t25\r\n";
    let mut framed = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    framed.extend_from_slice(b"BIFF8TBL");
    framed.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    framed.extend_from_slice(payload);

    let run_file = || {
        run(&[
            "data".into(),
            "quarantine".into(),
            "--file".into(),
            input.to_str().unwrap().into(),
            "--dialect".into(),
            "va_dmm_xls_biff8_v1".into(),
            "--source".into(),
            "va.dmm".into(),
            "--json".into(),
        ])
    };

    fs::write(&input, &framed).unwrap();
    let valid = run_file();
    assert_eq!(valid.exit, ExitCode::Ok);
    assert_eq!(valid.data.as_ref().unwrap()["accepted_tons_sum"], "25");

    framed.extend_from_slice(b"VA-0002\tPiedmont Stone\tCrushed Stone\t999999\r\n");
    fs::write(&input, &framed).unwrap();
    let refused = run_file();
    assert_eq!(refused.exit, ExitCode::VerificationFailure);
    assert_eq!(refused.refusal.as_ref().unwrap().code, "FQUARRY-REF-261");
    assert_eq!(
        refused.refusal.as_ref().unwrap().reason,
        "trailing_biff8_stream_data"
    );
    assert!(refused.data.is_none());
}
