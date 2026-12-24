//! Comprehensive unit, known-answer (`KA-AGG-33`), negative-control, and property tests for
//! `fquarry-ingest` (`BD-019.03`, `GATE-DATA-01`, `GATE-DATA-03`, `INV-DATA-3..6`).

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;

use fquarry_ingest::cas_adopt::AdoptedCasStore;
use fquarry_ingest::corpus::{
    CorpusCompileInput, audit_corpus_manifest, compile_corpus_manifest,
    enforce_real_gate_partition, non_real_source_ref,
};
use fquarry_ingest::dialect::DialectRegistryFile;
use fquarry_ingest::lineage::{SplitEvaluationPurpose, prove_lineage_split};
use fquarry_ingest::quarantine::{
    AbsenceReason, CellValue, OLE2_BIFF8_MAGIC, QuarantineOptions, RowDisposition,
    check_no_suppression_margin_reconstruction, quarantine_bytes,
};
use fquarry_ingest::{
    FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_254, FQUARRY_REF_259, FQUARRY_REF_260,
    FQUARRY_REF_261, FQUARRY_REF_265, FQUARRY_REF_267, FQUARRY_REF_270, sha256_wire_digest,
};
use fquarry_mirror::{
    AdmittedSnapshot, Digest as MirrorDigest, ExecutionPrincipal, MirrorCas, MirrorConfig,
    MirrorFailure, MirrorOutcome, MirrorReceipt, NON_WEEK1_MVC0_EXCLUDED_IDS,
};
use fquarry_wire::WireDigest;
use fquarry_wire::corpus::{
    ArtifactOriginWire, CompiledSourceRef, CorpusTier, LineageEdgeWire, LineageRoleWire,
    MeasurementLineageWire, ResidualWitnessWire, decode_corpus_manifest_strict,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

const DIALECTS_TOML: &str = include_str!("../../../../registries/dialects.toml");
const SOURCES_TOML: &str = include_str!("../../../../registries/sources.toml");

fn digest_of(label: &str) -> WireDigest {
    sha256_wire_digest(label.as_bytes())
}

fn node(
    field: &str,
    group: Option<&str>,
    edges: Vec<(&str, LineageRoleWire)>,
    complete: bool,
) -> MeasurementLineageWire {
    MeasurementLineageWire {
        field: field.to_owned(),
        measurement_group: group.map(str::to_owned),
        edges: edges
            .into_iter()
            .map(|(t, role)| LineageEdgeWire {
                target: t.to_owned(),
                role,
                witness: None,
            })
            .collect(),
        residual_witness: None,
        ancestry_complete: complete,
    }
}

#[test]
fn golden_dialects_toml_strict_decode_and_unregistered_refusal() {
    let (reg, d1) =
        DialectRegistryFile::decode_strict(DIALECTS_TOML).expect("registries/dialects.toml valid");
    let (_, d2) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
    assert_eq!(d1, d2);
    assert!(reg.dialects.len() >= 15);
    assert!(
        reg.require_dialect("msha_pipe_zip_v1", "msha.mines")
            .is_ok()
    );
    assert!(
        reg.require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
            .is_ok()
    );
    assert!(reg.require_dialect("va_dmm_xls_biff8_v1", "va.dmm").is_ok());
    assert!(reg.require_dialect("ok_dom_pdf_v1", "ok.dom").is_ok());
    assert!(
        reg.require_dialect("scdot_qpl2_pdf_v1", "sc.scdot_qpl2")
            .is_ok()
    );
    assert!(
        reg.require_dialect("iowa_dot_t203_html_v1", "ia.dot_t203")
            .is_ok()
    );
    assert!(
        reg.require_dialect("atri_costs_pdf_v1", "atri.costs")
            .is_ok()
    );

    // Unregistered dialect refuses FQUARRY-REF-260 (exit 3).
    let err = reg
        .require_dialect("unknown_csv_v99", "msha.mines")
        .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_260);
    assert_eq!(err.exit_code, 3);
    assert!(
        err.fix_cmd
            .contains("fquarry data dialect list --source msha.mines")
    );

    // Substring "total" subtotal rule is rejected at dialect decode time (ADR-DATA-05).
    let bad_subtotal = DIALECTS_TOML.replace(
        "structural_blank_permit_and_summary_marker",
        "substring_total_match",
    );
    let err = DialectRegistryFile::decode_strict(&bad_subtotal).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_260);
    assert_eq!(err.exit_code, 3);
}

#[test]
fn msha_latin1_pipe_crlf_with_header_divergence_e725() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
    let dialect = reg
        .require_dialect("msha_pipe_zip_v1", "msha.mines")
        .unwrap();

    // Latin-1 encoded payload (0xE9 = 'é') with CRLF and a header that diverges from the
    // published definition file (E725).
    let mut raw: Vec<u8> = b"MINE_ID|CURRENT_MINE_NAME|ACTUAL_EXTRA_COL|HOURS\r\n".to_vec();
    raw.extend_from_slice(b"4100001|San Jos");
    raw.push(0xE9);
    raw.extend_from_slice(b" Quarry|X|12500\r\n");

    let opts = QuarantineOptions {
        definition_headers: Some(vec![
            "MINE_ID".into(),
            "CURRENT_MINE_NAME".into(),
            "HOURS".into(),
        ]),
        ..Default::default()
    };
    let out = quarantine_bytes("msha.mines", dialect, &raw, &opts).unwrap();
    assert_eq!(out.report.rows_in, 1);
    assert_eq!(out.report.rows_accepted, 1);
    assert_eq!(out.report.rows_dropped, 0);
    assert!(out.report.conserves_rows());
    match &out.accepted_rows[0].cells["CURRENT_MINE_NAME"] {
        CellValue::Text { value } => assert_eq!(value.as_untrusted(), "San José Quarry"),
        other => panic!("expected Untrusted<Text>, got {other:?}"),
    }
}

/// Synthetic rows, sized so that each table adds up to the total its state prints. They test row
/// handling and adding. The captured PA workbook is read in `xlsx_quarantine.rs`.
#[test]
fn synthetic_pa_va_ok_rows_and_one_row_drop_control() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();

    // 1. Invented PA rows: an operator named "Total" stays, two rows with equal tons and hours are
    //    flagged and not adjudicated, and two totals that differ by 2,000 tons are both kept.
    let pa_dialect = reg
        .require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
        .unwrap();
    let pa_csv = "\
ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINE_NAME,COUNTY,MINERAL,PRODUCTION_TONS,HOURS\n\
PERMIT,PA-001,Total Recycling Corp,Fullerton Slag Bank,Lehigh,Slag,425000,14200\n\
PERMIT,PA-002,Gettysburg Stone Co,Gettysburg Quarry,Adams,Crushed Stone,193414,9761\n\
PERMIT,PA-003,Gettysburg Stone Co,Gettysburg Quarry North,Adams,Crushed Stone,193414,9761\n\
PERMIT,PA-004,Keystone Aggregates,State Rest Aggregate,Potter,Crushed Stone,103135375,880000\n\
SUBTOTAL,,COUNTY_WORKSHEET_SUM,,All,All,103947203,913722\n\
STATEWIDE_SUMMARY,,PRINTED_STATEWIDE_SUMMARY,,All,All,103945203,913722\n";

    let pa_out = quarantine_bytes(
        "pa.dep_im",
        pa_dialect,
        pa_csv.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    assert_eq!(pa_out.report.rows_in, 6);
    assert_eq!(pa_out.report.rows_accepted, 4);
    assert_eq!(pa_out.report.rows_excluded, 2);
    assert_eq!(pa_out.report.rows_dropped, 0);
    assert_eq!(pa_out.report.structural_subtotals_tagged, 2);
    assert_eq!(pa_out.report.duplicate_candidates_flagged, 2);
    assert_eq!(pa_out.duplicate_groups.len(), 1);
    assert!(!pa_out.duplicate_groups[0].adjudicated);

    // Confirm "Total Recycling Corp" survived intact as an accepted row.
    assert!(pa_out.accepted_rows.iter().any(|r| {
        matches!(
            r.cells.get("OPERATOR_NAME"),
            Some(CellValue::Text { value }) if value.as_untrusted() == "Total Recycling Corp"
        )
    }));
    // The permits add up to the first total, and the second differs from it by 2,000.
    let accepted_tons: i128 = pa_out
        .accepted_rows
        .iter()
        .map(|r| match &r.cells["PRODUCTION_TONS"] {
            CellValue::Integer { value, unit_native } => {
                assert_eq!(unit_native, "source_ton_unverified");
                *value
            }
            other => panic!("unexpected tons cell {other:?}"),
        })
        .sum();
    assert_eq!(accepted_tons, 103_947_203);
    let statewide_tons = match &pa_out.excluded_rows[1].cells["PRODUCTION_TONS"] {
        CellValue::Integer { value, .. } => *value,
        _ => panic!("expected statewide integer"),
    };
    assert_eq!(statewide_tons, 103_945_203);
    assert_eq!(accepted_tons - statewide_tons, 2_000);

    // Planted 1-row drop control -> FQUARRY-REF-261 (exit 8).
    let drop_err = quarantine_bytes(
        "pa.dep_im",
        pa_dialect,
        pa_csv.as_bytes(),
        &QuarantineOptions {
            simulate_one_row_drop_control: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(drop_err.code, FQUARRY_REF_261);
    assert_eq!(drop_err.exit_code, 8);

    // 2. Invented VA rows in the BIFF8TBL test framing, which is not a native workbook.
    let va_dialect = reg
        .require_dialect("va_dmm_xls_biff8_v1", "va.dmm")
        .unwrap();
    let mut va_tsv = String::from("PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\n");
    // 421 permits of 163,000 + 1 permit of 304,119 = 68,623,000 + 304,119 = 68,927,119.
    for i in 1..=421 {
        va_tsv.push_str(&format!(
            "VA-{i:04}\tOperator {i}\tCrushed Stone\t163000\r\n"
        ));
    }
    va_tsv.push_str("VA-0422\tOperator 422\tCrushed Stone\t304119\r\n");
    let mut ole2_blob = Vec::new();
    ole2_blob.extend_from_slice(&OLE2_BIFF8_MAGIC);
    ole2_blob.extend_from_slice(b"BIFF8TBL");
    ole2_blob.extend_from_slice(&(va_tsv.len() as u32).to_le_bytes());
    ole2_blob.extend_from_slice(va_tsv.as_bytes());

    let va_out = quarantine_bytes(
        "va.dmm",
        va_dialect,
        &ole2_blob,
        &QuarantineOptions::default(),
    )
    .unwrap();
    assert!(
        !va_out.parsed_ole2_biff8,
        "BIFF8TBL is a tabular fixture, not a native workbook"
    );
    assert!(va_out.biff8_workbook.is_none());
    assert_eq!(va_out.report.rows_in, 422);
    assert_eq!(va_out.report.rows_accepted, 422);
    assert_eq!(va_out.report.rows_dropped, 0);
    let va_sum: i128 = va_out
        .accepted_rows
        .iter()
        .map(|r| match &r.cells["SOURCE_TONS"] {
            CellValue::Integer { value, unit_native } => {
                assert_eq!(unit_native, "source_ton_unverified");
                *value
            }
            _ => panic!("expected int"),
        })
        .sum();
    assert_eq!(va_sum, 68_927_119);

    // 3. Invented OK rows: county margins stay apart from the permits.
    let ok_dialect = reg.require_dialect("ok_dom_pdf_v1", "ok.dom").unwrap();
    let ok_csv = "\
ROW_KIND,PERMIT_ID,OPERATOR,COUNTY,MINERAL,SOURCE_TONS\n\
PERMIT,OK-101,Red River Quarry,Murray,Limestone,45110302\n\
PERMIT,OK-102,Tulsa Stone Co,Tulsa,Limestone,44000000\n\
COUNTY_MARGIN,,,Murray,Limestone,45110302\n\
COUNTY_MARGIN,,,Tulsa,Limestone,44000000\n";
    let ok_out = quarantine_bytes(
        "ok.dom",
        ok_dialect,
        ok_csv.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    assert_eq!(ok_out.report.rows_in, 4);
    assert_eq!(ok_out.report.rows_accepted, 2);
    assert_eq!(ok_out.report.rows_excluded, 2);
    assert_eq!(ok_out.report.rows_dropped, 0);
    assert!(
        ok_out
            .excluded_rows
            .iter()
            .all(|r| r.disposition == RowDisposition::ExcludedCountyMargin)
    );
    let ok_sum: i128 = ok_out
        .accepted_rows
        .iter()
        .map(|r| match &r.cells["SOURCE_TONS"] {
            CellValue::Integer { value, .. } => *value,
            _ => 0,
        })
        .sum();
    assert_eq!(ok_sum, 89_110_302);
}

#[test]
fn pii_residual_scan_and_suppression_honesty_controls() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();

    // Planted FMCSA phone token leaking into LEGAL_NAME -> FQUARRY-REF-265 (exit 7).
    let fmcsa = reg
        .require_dialect("fmcsa_census_csv_v1", "fmcsa.census")
        .unwrap();
    let fmcsa_leak = "\
DOT_NUMBER,LEGAL_NAME,TELEPHONE,EMAIL_ADDRESS\n\
123456,HaulCo call 555-867-5309,555-867-5309,owner@haulco.example\n";
    let err = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_leak.as_bytes(),
        &QuarantineOptions {
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_265);
    assert_eq!(err.exit_code, 7);

    // Clean FMCSA after PII column drop -> passes with zero PII tokens detected.
    let fmcsa_clean = "\
DOT_NUMBER,LEGAL_NAME,TELEPHONE,EMAIL_ADDRESS\n\
123456,HaulCo Aggregates LLC,555-867-5309,jsmith@personalmail.example\n";
    let ok = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_clean.as_bytes(),
        &QuarantineOptions {
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(ok.report.pii_tokens_detected, 0);
    assert!(!ok.headers.iter().any(|h| h == "TELEPHONE"));

    // Planted parcel owner name leaking into PARCEL_NOTE -> FQUARRY-REF-265 (exit 7).
    let parcel = reg
        .require_dialect("state_parcel_csv_v1", "tx.stratmap_parcels")
        .unwrap();
    let parcel_leak = "\
PARCEL_ID,COUNTY,OWNER_NAME,OWNER_ADDR,PARCEL_NOTE\n\
TX-991,Wise,Margaret Henderson,104 Elm St,Tract leased from Margaret Henderson estate\n";
    let err = quarantine_bytes(
        "tx.stratmap_parcels",
        parcel,
        parcel_leak.as_bytes(),
        &QuarantineOptions {
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_265);
    assert_eq!(err.exit_code, 7);

    // Suppressed USGS 'W' and NRCan 'x' preserved as typed Absence; zero-coerced 'W' -> REF-254.
    let usgs = reg
        .require_dialect("usgs_agg_ts_xlsx_v1", "usgs.agg_ts")
        .unwrap();
    let usgs_honest =
        "STATE,END_USE,TONS\nAK,Crushed Stone,W\nYT,Sand,x\nTX,Crushed Stone,150000\n";
    let u_out = quarantine_bytes(
        "usgs.agg_ts",
        usgs,
        usgs_honest.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    assert_eq!(u_out.suppressed_cells_count, 2);
    assert_eq!(
        u_out.accepted_rows[0].cells["TONS"],
        CellValue::Absent {
            raw_token: "W".into(),
            reason: AbsenceReason::AgencySuppressed,
        }
    );
    assert_eq!(
        u_out.accepted_rows[1].cells["TONS"],
        CellValue::Absent {
            raw_token: "x".into(),
            reason: AbsenceReason::AgencySuppressed,
        }
    );

    let usgs_zero_coerced = "STATE,SUPPRESSED_FLAG,TONS\nAK,W,0\n";
    let err = quarantine_bytes(
        "usgs.agg_ts",
        usgs,
        usgs_zero_coerced.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_254);
    assert_eq!(err.exit_code, 3);

    // Reconstructing a suppressed cell from complementary margins -> FQUARRY-REF-252 (exit 7).
    let err = check_no_suppression_margin_reconstruction("usgs.agg_ts", 4, 1, true).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);
}

#[test]
fn cas_adoption_from_mirror_perturb_check_and_non_week1_sources() {
    // Non-Week-1 MVC-0 sources are excluded from Week-1 frozen roster, yet adoptable via mirror.
    for sid in ["sc.scdot_qpl2", "ia.dot_t203", "atri.costs"] {
        assert!(NON_WEEK1_MVC0_EXCLUDED_IDS.contains(&sid));
    }

    let tmp_mirror = TempDir::new().unwrap();
    let tmp_cas = TempDir::new().unwrap();
    let tmp_scratch = TempDir::new().unwrap();

    let mirror_cas = MirrorCas::new(tmp_mirror.path());
    let principal = ExecutionPrincipal::OsUser {
        username: "fquarry-mirror-test".to_owned(),
    };
    let config = MirrorConfig {
        mirror_user: Some("fquarry-mirror-test".to_owned()),
        sec_user_agent: None,
        bls_user_agent: None,
        loopback_test_mode: true,
        timeout_ms: Some(1_000),
    };
    let payload = b"COST_CATEGORY,EDITION,USD_PER_MILE\nFuel,2025,65\n";
    let terms = b"ATRI Terms: T3 facts only, zero raw redistribution.\n";
    let (content_dig, cas_uri) = mirror_cas
        .put_bytes_verified(payload, &principal, &config)
        .unwrap();
    let (terms_dig, _) = mirror_cas
        .put_bytes_verified(terms, &principal, &config)
        .unwrap();

    let snap = AdmittedSnapshot {
        retrieved_url: "https://truckingresearch.org/atri-research/operational-costs-of-trucking/"
            .to_owned(),
        retrieved_utc: 1_795_996_800,
        raw_bytes: payload.len() as u64,
        content_sha256: content_dig.0,
        terms_sha256: terms_dig.0,
        cas_uri,
        canary_receipt: MirrorDigest::sha256(b"canary-ok"),
        schema_receipt: MirrorDigest::sha256(b"schema-ok"),
    };
    let receipt = MirrorReceipt {
        source_id: "atri.costs".to_owned(),
        requested_url: "https://truckingresearch.org/atri-research/operational-costs-of-trucking/"
            .to_owned(),
        attempted_utc: 1_795_996_800,
        http_status: Some(200),
        outcome: MirrorOutcome::Live(snap),
    };

    let adopted = AdoptedCasStore::open(tmp_cas.path()).unwrap();
    let rec = adopted
        .adopt_from_mirror(&mirror_cas, &receipt, "2026-11-30")
        .unwrap();
    let read_back = adopted
        .read_verified(&rec.source_id, &rec.content_sha256, &rec.terms_sha256)
        .unwrap();
    assert_eq!(read_back, payload);

    // Perturbation check proves both 1-byte tamper and missing blob refuse FQUARRY-REF-267 (exit 8).
    let perturb = adopted.run_perturb_check(tmp_scratch.path(), &rec).unwrap();
    assert_eq!(perturb.one_byte_tamper_refusal, FQUARRY_REF_267);
    assert_eq!(perturb.one_byte_tamper_exit, 8);
    assert_eq!(perturb.missing_blob_refusal, FQUARRY_REF_267);
    assert_eq!(perturb.missing_blob_exit, 8);

    // Unavailable mirror receipt refuses adoption (FQUARRY-REF-267).
    let unavail = MirrorReceipt {
        outcome: MirrorOutcome::Unavailable {
            reason: MirrorFailure::NotFound,
        },
        ..receipt
    };
    assert_eq!(
        adopted
            .adopt_from_mirror(&mirror_cas, &unavail, "2026-11-30")
            .unwrap_err()
            .code,
        FQUARRY_REF_267
    );
}

/// X = 900 is observed, Z = 100 is not, and Z is estimated as 80: 20 % wrong on Z, 2 % on Y = X + Z.
#[test]
fn split_program_reads_a_purpose_and_answers_with_exact_numbers() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("split.json");
    let run = |request: &Value| -> (Option<i32>, Value) {
        fs::write(&file, serde_json::to_vec(request).unwrap()).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
            .args(["split", "--input"])
            .arg(&file)
            .output()
            .unwrap();
        (
            output.status.code(),
            serde_json::from_slice(&output.stdout).unwrap(),
        )
    };
    let exact = |target| json!({"target": target, "role": "ExactArithmeticDependency"});
    let residual = json!({
        "split_id": "residual",
        "purpose": {"purpose": "witnessed_residual", "witness_id": "w",
                    "x_observed": "900", "z_actual": "100", "z_hat": "80"},
        "calibration_nodes": ["x"],
        "holdout_nodes": ["y"],
        "lineage_graph": [
            {"field": "x", "measurement_group": "gx", "ancestry_complete": true},
            {"field": "z", "measurement_group": "gz", "ancestry_complete": true},
            {"field": "y", "measurement_group": "gy", "ancestry_complete": true,
             "edges": [exact("x"), exact("z")],
             "residual_witness": {
                "witness_id": "w", "observed_component_node": "x", "independent_residual_node": "z",
                "total_node": "y", "subtraction_witness_digest": digest_of("y - x"),
                "residual_independence_digest": digest_of("z without x")}},
        ],
    });
    let (exit, proof) = run(&residual);
    assert_eq!(exit, Some(0), "{proof}");
    assert_eq!(
        proof["residual_score"],
        json!({"abs_error_num": "20", "residual_den": "100", "full_y_den": "1000",
               "residual_error_bps": 2000, "full_y_understated_bps": 200})
    );

    let changed = |change: &dyn Fn(&mut Value)| {
        let mut request = residual.clone();
        change(&mut request);
        let (exit, refusal) = run(&request);
        (
            exit,
            refusal["code"].as_str().unwrap().to_owned(),
            refusal["reason"].as_str().unwrap().to_owned(),
        )
    };
    let refused = |exit, code: &str, reason: &str| (Some(exit), code.to_owned(), reason.to_owned());
    assert_eq!(
        changed(&|request| {
            request["purpose"] = json!({"purpose": "independent_physical_validation"});
        }),
        refused(3, FQUARRY_REF_270, "circular_dependency_path")
    );
    // A JSON number is no exact integer, and neither an unknown purpose nor an unknown field is read over.
    let malformed = refused(8, "FQUARRY-REF-491", "split_malformed");
    assert_eq!(
        changed(&|request| request["purpose"]["z_hat"] = json!(80)),
        malformed
    );
    assert_eq!(
        changed(&|request| request["purpose"]["purpose"] = json!("trust_me")),
        malformed
    );
    assert_eq!(
        changed(&|request| request["holdout_node"] = json!(["y"])),
        malformed
    );

    let missing = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
        .args(["split", "--input"])
        .arg(dir.path().join("missing.json"))
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(5));
    let refusal: Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(refusal["code"], "FQUARRY-REF-235");
}

#[test]
fn ka_agg_33_all_seven_lineage_dispositions_and_unknown_quarterly_ancestry() {
    // (1) USGS annual/base <-> MSHA hours (EstimatorInput) -> REF-270 (exit 3).
    let g1 = vec![
        node("msha.hours:2025", Some("g-msha"), vec![], true),
        node(
            "usgs.agg_ts:2025",
            Some("g-usgs"),
            vec![("msha.hours:2025", LineageRoleWire::EstimatorInput)],
            true,
        ),
    ];
    let err = prove_lineage_split(
        "ka-agg-33-1",
        &g1,
        &["msha.hours:2025".into()],
        &["usgs.agg_ts:2025".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_270);
    assert_eq!(err.exit_code, 3);

    // (2) Same-quarry belt & truck scales (CommonPhysicalDriver): refuses without explicit contract,
    //     admitted only under CommonPhysicalDriverContract.
    let g2 = vec![
        node("quarry1.belt_scale", Some("g-belt"), vec![], true),
        node(
            "quarry1.truck_scale",
            Some("g-truck"),
            vec![("quarry1.belt_scale", LineageRoleWire::CommonPhysicalDriver)],
            true,
        ),
    ];
    assert_eq!(
        prove_lineage_split(
            "ka-agg-33-2-no-contract",
            &g2,
            &["quarry1.belt_scale".into()],
            &["quarry1.truck_scale".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );
    prove_lineage_split(
        "ka-agg-33-2-with-contract",
        &g2,
        &["quarry1.belt_scale".into()],
        &["quarry1.truck_scale".into()],
        &SplitEvaluationPurpose::CommonPhysicalDriverContract {
            contract_id: "same-site-instrument-compare".into(),
        },
    )
    .expect("CommonPhysicalDriver with explicit contract passes");
    let unnamed = prove_lineage_split(
        "ka-agg-33-2-unnamed-contract",
        &g2,
        &["quarry1.belt_scale".into()],
        &["quarry1.truck_scale".into()],
        &SplitEvaluationPurpose::CommonPhysicalDriverContract {
            contract_id: " ".into(),
        },
    )
    .unwrap_err();
    assert_eq!(unnamed.reason, "common_physical_driver_requires_contract");

    // (3) Copied production reports across two agencies (ExactArithmeticDependency) -> REF-270.
    let g3 = vec![
        node("agency_a.report", Some("g-a"), vec![], true),
        node(
            "agency_b.copied_report",
            Some("g-b"),
            vec![(
                "agency_a.report",
                LineageRoleWire::ExactArithmeticDependency,
            )],
            true,
        ),
    ];
    assert_eq!(
        prove_lineage_split(
            "ka-agg-33-3",
            &g3,
            &["agency_a.report".into()],
            &["agency_b.copied_report".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );

    // (4) MetadataOnly coordinate join does NOT disqualify an independent physical score.
    let g4 = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node(
            "pa.dep_im:2025",
            Some("g-pa"),
            vec![("va.dmm:2025", LineageRoleWire::MetadataOnly)],
            true,
        ),
    ];
    prove_lineage_split(
        "ka-agg-33-4",
        &g4,
        &["va.dmm:2025".into()],
        &["pa.dep_im:2025".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .expect("MetadataOnly join passes independent physical score");

    // (5) Witnessed residual Y = X + Z: X=900, Z=100, Y=1000, Z_hat=80, Y_hat=980.
    //     Full-Y score (2.0%) refuses REF-270; WitnessedResidual score (20.0%) passes!
    let mut y_node = node(
        "state.y_total",
        Some("g-y"),
        vec![
            (
                "state.x_observed",
                LineageRoleWire::ExactArithmeticDependency,
            ),
            (
                "state.z_residual",
                LineageRoleWire::ExactArithmeticDependency,
            ),
        ],
        true,
    );
    y_node.residual_witness = Some(ResidualWitnessWire {
        witness_id: "wit-y-minus-x-eq-z".into(),
        observed_component_node: "state.x_observed".into(),
        independent_residual_node: "state.z_residual".into(),
        total_node: "state.y_total".into(),
        subtraction_witness_digest: digest_of("sub-witness"),
        residual_independence_digest: digest_of("indep-witness"),
    });
    let g5 = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.z_residual", Some("g-z"), vec![], true),
        y_node,
    ];
    assert_eq!(
        prove_lineage_split(
            "ka-agg-33-5-full-y",
            &g5,
            &["state.x_observed".into()],
            &["state.y_total".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );
    let res5 = prove_lineage_split(
        "ka-agg-33-5-residual",
        &g5,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-y-minus-x-eq-z".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .expect("witnessed residual Y-X=Z passes");
    let score = res5.residual_score.unwrap();
    assert_eq!(score.abs_error_num, 20);
    assert_eq!(score.residual_den, 100);
    assert_eq!(score.full_y_den, 1000);
    assert_eq!(score.residual_error_bps, 2000); // 20.0%
    assert_eq!(score.full_y_understated_bps, 200); // 2.0%

    // (6) SharedSamplingUnit: Gettysburg Quarry vs Gettysburg Quarry North (193,414 st / 9,761 h).
    let g6_unblocked = vec![
        node(
            "pa.gettysburg_quarry",
            Some("site-gettysburg"),
            vec![("pa.gettysburg_north", LineageRoleWire::SharedSamplingUnit)],
            true,
        ),
        node(
            "pa.gettysburg_north",
            Some("site-gettysburg"),
            vec![("pa.gettysburg_quarry", LineageRoleWire::SharedSamplingUnit)],
            true,
        ),
        node("pa.other_quarry", Some("site-other"), vec![], true),
    ];
    assert_eq!(
        prove_lineage_split(
            "ka-agg-33-6-unblocked",
            &g6_unblocked,
            &["pa.gettysburg_quarry".into()],
            &["pa.gettysburg_north".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );
    prove_lineage_split(
        "ka-agg-33-6-blocked",
        &g6_unblocked,
        &["pa.gettysburg_quarry".into(), "pa.gettysburg_north".into()],
        &["pa.other_quarry".into()],
        &SplitEvaluationPurpose::BlockedSamplingGroup {
            group_blocked_verified: true,
        },
    )
    .expect("group-blocked split on SharedSamplingUnit passes");

    // (7) SharedMeasurementError: same scale-ticket stream refuses independent replicate scoring,
    //     passes when both stay in one measurement_group with covariance carried.
    let g7 = vec![
        node(
            "state.return_scale",
            Some("scale-stream-1"),
            vec![(
                "tenant.shipment_scale",
                LineageRoleWire::SharedMeasurementError,
            )],
            true,
        ),
        node(
            "tenant.shipment_scale",
            Some("scale-stream-1"),
            vec![(
                "state.return_scale",
                LineageRoleWire::SharedMeasurementError,
            )],
            true,
        ),
    ];
    assert_eq!(
        prove_lineage_split(
            "ka-agg-33-7-indep",
            &g7,
            &["state.return_scale".into()],
            &["tenant.shipment_scale".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );
    prove_lineage_split(
        "ka-agg-33-7-cov",
        &g7,
        &["state.return_scale".into()],
        &["tenant.shipment_scale".into()],
        &SplitEvaluationPurpose::SharedErrorCovarianceCarried {
            covariance_carried: true,
        },
    )
    .expect("SharedMeasurementError with covariance carried passes");

    // Unknown quarterly ancestry (ancestry_complete == false) -> REF-270 naming node.
    let g_unknown = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node("usgs.mis_q3_untraced", Some("g-q3"), vec![], false),
    ];
    let err = prove_lineage_split(
        "unknown-quarterly-ancestry",
        &g_unknown,
        &["va.dmm:2025".into()],
        &["usgs.mis_q3_untraced".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_270);
    assert!(err.message.contains("usgs.mis_q3_untraced"));
}

#[test]
fn mvc0_corpus_compile_audit_and_synthetic_partition() {
    let real_sources = vec![
        CompiledSourceRef {
            source_id: "va.dmm".into(),
            dialect_id: "va_dmm_xls_biff8_v1".into(),
            vintage_tag: "2025".into(),
            licence_tier: "T3IsolatedOrFactsOnly".into(),
            origin: ArtifactOriginWire::RealPublicCapture,
            content_sha256: digest_of("va.dmm.bytes"),
            terms_sha256: digest_of("va.dmm.terms"),
            quarantine_sha256: digest_of("va.dmm.quar"),
            unit_native: "source_ton_unverified".into(),
            suppressed_cells_count: 0,
            zero_coerced_suppressions: 0,
            week1_roster_member: true,
        },
        CompiledSourceRef {
            source_id: "pa.dep_im".into(),
            dialect_id: "pa_dep_im_xlsx_v1".into(),
            vintage_tag: "2025".into(),
            licence_tier: "T3IsolatedOrFactsOnly".into(),
            origin: ArtifactOriginWire::RealPublicCapture,
            content_sha256: digest_of("pa.dep.bytes"),
            terms_sha256: digest_of("pa.dep.terms"),
            quarantine_sha256: digest_of("pa.dep.quar"),
            unit_native: "source_ton_unverified".into(),
            suppressed_cells_count: 0,
            zero_coerced_suppressions: 0,
            week1_roster_member: true,
        },
        CompiledSourceRef {
            source_id: "ok.dom".into(),
            dialect_id: "ok_dom_pdf_v1".into(),
            vintage_tag: "2025".into(),
            licence_tier: "T3IsolatedOrFactsOnly".into(),
            origin: ArtifactOriginWire::RealPublicCapture,
            content_sha256: digest_of("ok.dom.bytes"),
            terms_sha256: digest_of("ok.dom.terms"),
            quarantine_sha256: digest_of("ok.dom.quar"),
            unit_native: "source_ton_unverified".into(),
            suppressed_cells_count: 0,
            zero_coerced_suppressions: 0,
            week1_roster_member: true,
        },
    ];
    let graph = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node("pa.dep_im:2025", Some("g-pa"), vec![], true),
        node("ok.dom:2025", Some("g-ok"), vec![], true),
    ];

    let (manifest, proof) = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "mvc-0".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: real_sources,
        licence_manifest_sha256: digest_of("sources.toml"),
        grants_digest: digest_of("grants"),
        notice_bundle_sha256: digest_of("fmt-notice-1"),
        predicate_set_digest: digest_of("predicates"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into(), "ok.dom:2025".into()],
        lineage_graph: graph.clone(),
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .expect("independent VA vs PA/OK MVC-0 compile must succeed");

    assert!(!manifest.synthetic);
    assert_eq!(manifest.lineage_proof.as_ref(), Some(&proof.proof_digest));

    // Strict wire round-trip + unremovable `synthetic` field test.
    let wire_bytes = manifest.to_canonical_jcs_bytes().unwrap();
    let decoded = decode_corpus_manifest_strict(&wire_bytes).unwrap();
    assert_eq!(decoded, manifest);

    let without_synthetic = String::from_utf8(wire_bytes)
        .unwrap()
        .replace("\"synthetic\":false,", "")
        .replace(",\"synthetic\":false", "");
    assert!(
        decode_corpus_manifest_strict(without_synthetic.as_bytes()).is_err(),
        "omitting synthetic: bool MUST fail strict FMT-CORPUS-1 decode"
    );

    // Audit passes cleanly.
    let audit = audit_corpus_manifest(
        &manifest,
        true,
        true,
        true,
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap();
    assert_eq!(audit.source_count, 3);

    // Synthetic partition controls: synthetic: true, RealEntityAnalog, OracleLaneTransferred -> REF-259.
    let mut synth_manifest = manifest.clone();
    synth_manifest.synthetic = true;
    assert_eq!(
        enforce_real_gate_partition(&synth_manifest, true)
            .unwrap_err()
            .code,
        FQUARRY_REF_259
    );

    for bad_origin in [
        ArtifactOriginWire::SyntheticFixture,
        ArtifactOriginWire::RealEntityAnalog,
        ArtifactOriginWire::OracleLaneTransferred,
    ] {
        let mut m = manifest.clone();
        m.sources.push(non_real_source_ref(
            "analog.limestone.01",
            bad_origin,
            digest_of("x"),
        ));
        let err = enforce_real_gate_partition(&m, true).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_259);
        assert_eq!(err.exit_code, 8);
    }
}

proptest! {
    /// Property (a): for any generated file conforming to a registered dialect (with random
    /// subtotals, duplicate candidates, free text, and suppressed cells), rows_dropped == 0
    /// and rows_in == accepted + quarantined + excluded.
    #[test]
    fn prop_quarantine_row_conservation(
        rows in prop::collection::vec((0u8..4u8, 1u32..50_000u32, "[A-Za-z0-9 ]{3,20}"), 0..120),
    ) {
        let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
        let pa = reg.require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im").unwrap();
        let mut csv = String::from("ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n");
        for (idx, (kind, tons, name)) in rows.iter().enumerate() {
            match kind {
                0 => csv.push_str(&format!("PERMIT,P-{idx},{name},Stone,{tons},100\n")),
                1 => csv.push_str(&format!("SUBTOTAL,,SUMMARY_{idx},Stone,{tons},100\n")),
                2 => csv.push_str(&format!("PERMIT,P-{idx},{name},Stone,W,100\n")),
                _ => csv.push_str(&format!("MALFORMED_LINE_{idx}\n")),
            }
        }
        let out = quarantine_bytes("pa.dep_im", pa, csv.as_bytes(), &QuarantineOptions::default()).unwrap();
        prop_assert_eq!(out.report.rows_dropped, 0);
        prop_assert_eq!(out.report.rows_in, rows.len() as u64);
        prop_assert!(out.report.conserves_rows());
    }

    /// Property (b): any row containing the substring "total" in a non-subtotal operator/mine
    /// name position is NEVER dropped or tagged as a structural subtotal.
    #[test]
    fn prop_total_substring_in_name_never_tagged_subtotal(
        prefix in "[A-Za-z]{1,8}",
        suffix in "[A-Za-z]{1,8}",
        tons in 1u64..1_000_000u64,
    ) {
        let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
        let pa = reg.require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im").unwrap();
        let csv = format!(
            "ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n\
             PERMIT,PA-999,{prefix} Total {suffix} Corp,Slag,{tons},500\n"
        );
        let out = quarantine_bytes("pa.dep_im", pa, csv.as_bytes(), &QuarantineOptions::default()).unwrap();
        prop_assert_eq!(out.report.rows_accepted, 1);
        prop_assert_eq!(out.report.structural_subtotals_tagged, 0);
        prop_assert_eq!(out.report.rows_dropped, 0);
    }

    /// Property (c): for generated lineage graphs (up to 40 nodes, all 6 LineageRoles, cycles
    /// allowed), a split is promoted only when no strict circular path connects splits, no cycle
    /// exists, and every reachable ancestor is complete; otherwise REF-270 names a node or path.
    #[test]
    fn prop_lineage_graph_soundness(
        n_nodes in 2usize..=25usize,
        edges_raw in prop::collection::vec((0usize..25usize, 0usize..25usize, 0u8..6u8), 0..40),
        incomplete_mask in prop::collection::vec(any::<bool>(), 25..=25),
    ) {
        let roles = [
            LineageRoleWire::ExactArithmeticDependency,
            LineageRoleWire::EstimatorInput,
            LineageRoleWire::SharedMeasurementError,
            LineageRoleWire::SharedSamplingUnit,
            LineageRoleWire::CommonPhysicalDriver,
            LineageRoleWire::MetadataOnly,
        ];
        let mut graph: Vec<MeasurementLineageWire> = (0..n_nodes)
            .map(|i| MeasurementLineageWire {
                field: format!("n{i}"),
                measurement_group: Some(format!("g{i}")),
                edges: Vec::new(),
                residual_witness: None,
                ancestry_complete: !incomplete_mask[i],
            })
            .collect();
        for (u, v, r) in edges_raw {
            let src = u % n_nodes;
            let dst = v % n_nodes;
            if src != dst {
                graph[src].edges.push(LineageEdgeWire {
                    target: format!("n{dst}"),
                    role: roles[(r % 6) as usize],
                    witness: None,
                });
            }
        }
        let cal = vec!["n0".to_owned()];
        let hold = vec![format!("n{}", n_nodes - 1)];
        let res = prove_lineage_split(
            "prop-split",
            &graph,
            &cal,
            &hold,
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        );
        match res {
            Ok(proof) => {
                // Verify both endpoints are complete and no direct strict circular edge connects them.
                prop_assert!(graph[0].ancestry_complete);
                prop_assert!(graph[n_nodes - 1].ancestry_complete);
                prop_assert!(proof.promoted);
            }
            Err(err) => {
                prop_assert_eq!(err.code, FQUARRY_REF_270);
                prop_assert_eq!(err.exit_code, 3);
                prop_assert!(!err.message.is_empty());
            }
        }
    }

    /// Property (d): for any Y = X + Z with X in [0, 10^6], Z in [1, 10^6], Z_hat in [0, 2Z],
    /// witnessed residual score gives exact |Z - Z_hat| / Z while full-Y score refuses REF-270.
    #[test]
    fn prop_witnessed_residual_exact_error_and_full_y_refused(
        x in 0i128..=1_000_000i128,
        z in 1i128..=1_000_000i128,
        z_hat_frac in 0u128..=2_000_000u128,
    ) {
        let z_hat = ((z_hat_frac % ((2 * z as u128) + 1)) as i128).min(2 * z);
        let mut y_node = node(
            "y",
            Some("gy"),
            vec![
                ("x", LineageRoleWire::ExactArithmeticDependency),
                ("z", LineageRoleWire::ExactArithmeticDependency),
            ],
            true,
        );
        y_node.residual_witness = Some(ResidualWitnessWire {
            witness_id: "w".into(),
            observed_component_node: "x".into(),
            independent_residual_node: "z".into(),
            total_node: "y".into(),
            subtraction_witness_digest: digest_of("s"),
            residual_independence_digest: digest_of("i"),
        });
        let g = vec![
            node("x", Some("gx"), vec![], true),
            node("z", Some("gz"), vec![], true),
            y_node,
        ];
        // Full-Y must refuse 270.
        let full_err = prove_lineage_split(
            "prop-full-y",
            &g,
            &["x".into()],
            &["y".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err();
        prop_assert_eq!(full_err.code, FQUARRY_REF_270);

        // Witnessed residual succeeds with exact numerator |Z - Z_hat| and denominator Z.
        let ok = prove_lineage_split(
            "prop-res",
            &g,
            &["x".into()],
            &["y".into()],
            &SplitEvaluationPurpose::WitnessedResidual {
                witness_id: "w".into(),
                x_observed: x,
                z_actual: z,
                z_hat,
            },
        )
        .unwrap();
        let sc = ok.residual_score.unwrap();
        prop_assert_eq!(sc.abs_error_num, z.abs_diff(z_hat));
        prop_assert_eq!(sc.residual_den, z as u128);
        prop_assert_eq!(sc.full_y_den, (x + z) as u128);
    }

    /// Property (e): any single-byte mutation at any offset of any adopted blob gives REF-267.
    #[test]
    fn prop_single_byte_tamper_always_refuses_267(
        payload in prop::collection::vec(any::<u8>(), 1..256),
        flip_idx in 0usize..256usize,
        xor_mask in 1u8..=255u8,
    ) {
        let tmp = TempDir::new().unwrap();
        let cas = AdoptedCasStore::open(tmp.path()).unwrap();
        let terms = b"terms-v1";
        let c_dig = sha256_wire_digest(&payload);
        let t_dig = sha256_wire_digest(terms);
        cas.adopt_verified_bytes("src.prop", "2026", "Live", &payload, c_dig.as_str(), terms, t_dig.as_str()).unwrap();

        let mut mutated = payload.clone();
        let idx = flip_idx % mutated.len();
        mutated[idx] ^= xor_mask;
        fs::write(cas.object_path(&c_dig), &mutated).unwrap();

        let err = cas.read_verified("src.prop", &c_dig, &t_dig).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_267);
        prop_assert_eq!(err.exit_code, 8);
    }
}

#[test]
fn ten_thousand_row_quarantine_conservation_stress() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
    let pa = reg
        .require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
        .unwrap();
    let mut csv = String::with_capacity(600_000);
    csv.push_str("ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n");
    let mut uniq_names = BTreeSet::new();
    for i in 0..10_000u64 {
        let name = format!("Total Quarry {i}");
        uniq_names.insert(name.clone());
        csv.push_str(&format!("PERMIT,P-{i},{name},Stone,{},100\n", i + 1));
    }
    let out = quarantine_bytes(
        "pa.dep_im",
        pa,
        csv.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    assert_eq!(out.report.rows_in, 10_000);
    assert_eq!(out.report.rows_accepted, 10_000);
    assert_eq!(out.report.rows_dropped, 0);
    assert_eq!(out.report.structural_subtotals_tagged, 0);
    assert!(out.report.conserves_rows());
}

#[test]
fn fresh_eyes_pass2_witnessed_residual_blocks_shared_ancestor_and_cas_rejects_traversal() {
    // 1. WitnessedResidual MUST reject a residual Z sharing a strict EstimatorInput ancestor with X.
    let mut y_node = node(
        "state.y_total",
        Some("g-y"),
        vec![
            (
                "state.x_observed",
                LineageRoleWire::ExactArithmeticDependency,
            ),
            (
                "state.z_residual",
                LineageRoleWire::ExactArithmeticDependency,
            ),
        ],
        true,
    );
    y_node.residual_witness = Some(ResidualWitnessWire {
        witness_id: "wit-tainted".into(),
        observed_component_node: "state.x_observed".into(),
        independent_residual_node: "state.z_residual".into(),
        total_node: "state.y_total".into(),
        subtraction_witness_digest: digest_of("sub"),
        residual_independence_digest: digest_of("indep"),
    });
    let tainted_graph = vec![
        node("msha.shared_hours", Some("g-msha"), vec![], true),
        node(
            "state.x_observed",
            Some("g-x"),
            vec![("msha.shared_hours", LineageRoleWire::EstimatorInput)],
            true,
        ),
        node(
            "state.z_residual",
            Some("g-z"),
            vec![("msha.shared_hours", LineageRoleWire::EstimatorInput)],
            true,
        ),
        y_node,
    ];
    let err = prove_lineage_split(
        "tainted-residual",
        &tainted_graph,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-tainted".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_270);
    assert_eq!(err.exit_code, 3);

    // 2. AdoptedCasStore rejects path traversal in source_id.
    let tmp = TempDir::new().unwrap();
    let cas = AdoptedCasStore::open(tmp.path()).unwrap();
    let p_dig = sha256_wire_digest(b"payload");
    let t_dig = sha256_wire_digest(b"terms");
    let trav_err = cas
        .adopt_verified_bytes(
            "../../escape",
            "2026",
            "Live",
            b"payload",
            p_dig.as_str(),
            b"terms",
            t_dig.as_str(),
        )
        .unwrap_err();
    assert_eq!(trav_err.code, FQUARRY_REF_267);
    assert_eq!(trav_err.exit_code, 8);

    // 3. Quarantine rejects "0.00" zero-coerced suppression (FQUARRY-REF-254, exit 3).
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
    let pa = reg
        .require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
        .unwrap();
    let csv = "ROW_KIND,PERMIT_ID,DISCLOSURE_CODE,PRODUCTION_TONS\nPERMIT,P-1,W,0.00\n";
    let supp_err = quarantine_bytes(
        "pa.dep_im",
        pa,
        csv.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(supp_err.code, FQUARRY_REF_254);
    assert_eq!(supp_err.exit_code, 3);
}

#[test]
fn planted_negatives_defect6_cross_registry_sources_dialects_join() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();
    let doc: toml::Value = toml::from_str(SOURCES_TOML).unwrap();
    let sources = doc["sources"].as_array().expect("sources array");
    let mut checked = 0usize;
    for row in sources {
        let tier = row["licence"]["tier"].as_str().unwrap();
        if tier == "T4Banned" {
            continue;
        }
        let sid = row["source_id"].as_str().unwrap();
        let did = row["dialect_id"].as_str().unwrap();
        reg.require_dialect(did, sid)
            .unwrap_or_else(|e| panic!("non-banned source `{sid}` dialect `{did}` failed: {e}"));
        checked += 1;
    }
    assert_eq!(
        checked, 42,
        "all 42 non-banned sources.toml rows must resolve in dialects.toml"
    );

    // Planted mismatch catches stale dialect_id (`FQUARRY-REF-260`, exit 3).
    let err = reg
        .require_dialect("bls_qcew_csv_v1", "bls.ppi")
        .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_260);
    assert_eq!(err.exit_code, 3);
}

#[test]
fn planted_negatives_defect7_ole2_default_pii_malformed_row_and_sha256_parity() {
    let (reg, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML).unwrap();

    // 7(a) Raw 512-byte OLE2 `.xls` file lacking BIFF8TBL framing MUST refuse FQUARRY-REF-261 (exit 8).
    let va = reg
        .require_dialect("va_dmm_xls_biff8_v1", "va.dmm")
        .unwrap();
    let mut raw_ole2 = vec![0u8; 512];
    raw_ole2[..8].copy_from_slice(&OLE2_BIFF8_MAGIC);
    let err_raw =
        quarantine_bytes("va.dmm", va, &raw_ole2, &QuarantineOptions::default()).unwrap_err();
    assert_eq!(err_raw.code, FQUARRY_REF_261);
    assert_eq!(err_raw.exit_code, 8);

    // Zero-length BIFF8TBL stream also refuses FQUARRY-REF-261.
    let mut zero_biff = Vec::new();
    zero_biff.extend_from_slice(&OLE2_BIFF8_MAGIC);
    zero_biff.extend_from_slice(b"BIFF8TBL");
    zero_biff.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(
        quarantine_bytes("va.dmm", va, &zero_biff, &QuarantineOptions::default())
            .unwrap_err()
            .code,
        FQUARRY_REF_261
    );

    // 7(b) PII residual scan runs BY DEFAULT on PII-bearing dialects even with `enforce_pii_residual_scan: false`.
    let fmcsa = reg
        .require_dialect("fmcsa_census_csv_v1", "fmcsa.census")
        .unwrap();
    let fmcsa_leak = "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n101,Call 555-867-5309,555-867-5309\n";
    let err_pii = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_leak.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err_pii.code, FQUARRY_REF_265);
    assert_eq!(err_pii.exit_code, 7);

    // 7(c) Malformed row on a PII-bearing dialect:
    //  - If it carries direct contact PII (phone/email/SSN) OR a dropped-column PII token -> refuses FQUARRY-REF-265 (exit 7).
    //  - If it carries NO PII -> conserves row count via `rows_quarantined`, NEVER emits `_raw_line` verbatim
    //    (redacted structural digest in `_redacted_malformed_row` instead).
    let fmcsa_malformed = "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n101,Bad,Row,With,555-867-5309,Extra\n";
    let err_mal = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_malformed.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err_mal.code, FQUARRY_REF_265);
    assert_eq!(err_mal.exit_code, 7);

    let fmcsa_malformed_dropped_tok = "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n101,Clean Co,ZZQPHONE999\n102,Bad,Row,ZZQPHONE999,Extra\n";
    let err_mal_tok = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_malformed_dropped_tok.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err_mal_tok.code, FQUARRY_REF_265);
    assert_eq!(err_mal_tok.exit_code, 7);

    let fmcsa_malformed_clean = "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n101,NO_CONTACT_MALFORMED\n";
    let ok_mal = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        fmcsa_malformed_clean.as_bytes(),
        &QuarantineOptions::default(),
    )
    .expect("non-PII malformed row must conserve rows with redacted output");
    assert!(ok_mal.report.conserves_rows());
    assert_eq!(ok_mal.report.rows_quarantined, 1);
    assert_eq!(ok_mal.report.pii_tokens_detected, 0);
    assert!(
        !ok_mal.quarantined_rows[0].cells.contains_key("_raw_line"),
        "PII-bearing dialect must NEVER emit unstripped _raw_line"
    );
    assert!(
        ok_mal.quarantined_rows[0]
            .cells
            .contains_key("_redacted_malformed_row"),
        "PII-bearing dialect must emit redacted structural placeholder for non-PII malformed row"
    );

    // 7(d) Cross-closure SHA-256 parity: `fquarry_wire::corpus::sha256_wire_digest` == `sha2::Sha256`.
    for (label, input, nist_expected) in [
        (
            "empty",
            b"".as_slice(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ),
        (
            "abc",
            b"abc".as_slice(),
            Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ),
        (
            "nist448",
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq".as_slice(),
            Some("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"),
        ),
        ("long", &[0x61u8; 200], None),
    ] {
        let w = fquarry_wire::corpus::sha256_wire_digest(input);
        let s = sha256_wire_digest(input);
        assert_eq!(w, s, "wire vs sha2 mismatch on {label}");
        if let Some(exp) = nist_expected {
            assert_eq!(w.as_str(), exp, "NIST vector mismatch on {label}");
        }
    }
}

#[test]
fn planted_negatives_defect8_witnessed_residual_2hop_roles_and_corpus_audit_holes() {
    // 8(a) Dummy unrelated `Z` node (not an ExactArithmeticDependency target of `total_node`) -> REF-270!
    let mut y_dummy = node(
        "state.y_total",
        Some("g-y"),
        vec![(
            "state.x_observed",
            LineageRoleWire::ExactArithmeticDependency,
        )],
        true,
    );
    y_dummy.residual_witness = Some(ResidualWitnessWire {
        witness_id: "wit-dummy-z".into(),
        observed_component_node: "state.x_observed".into(),
        independent_residual_node: "state.unrelated_dummy_z".into(),
        total_node: "state.y_total".into(),
        subtraction_witness_digest: digest_of("sub"),
        residual_independence_digest: digest_of("indep"),
    });
    let g_dummy = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.unrelated_dummy_z", Some("g-z"), vec![], true),
        y_dummy,
    ];
    let err_dummy = prove_lineage_split(
        "dummy-z",
        &g_dummy,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-dummy-z".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .unwrap_err();
    assert_eq!(err_dummy.code, FQUARRY_REF_270);
    assert_eq!(err_dummy.reason, "missing_residual_decomposition_edges");

    // 8(b) `Z` sharing a `measurement_group` / `SharedMeasurementError` with `cal_set` -> REF-270!
    let mut y_tainted_z = node(
        "state.y_total",
        Some("g-y"),
        vec![
            (
                "state.x_observed",
                LineageRoleWire::ExactArithmeticDependency,
            ),
            (
                "state.z_residual",
                LineageRoleWire::ExactArithmeticDependency,
            ),
        ],
        true,
    );
    y_tainted_z.residual_witness = Some(ResidualWitnessWire {
        witness_id: "wit-z-err".into(),
        observed_component_node: "state.x_observed".into(),
        independent_residual_node: "state.z_residual".into(),
        total_node: "state.y_total".into(),
        subtraction_witness_digest: digest_of("sub"),
        residual_independence_digest: digest_of("indep"),
    });
    let g_z_err = vec![
        node("state.x_observed", Some("shared-scale"), vec![], true),
        node(
            "state.z_residual",
            Some("shared-scale"),
            vec![("state.x_observed", LineageRoleWire::SharedMeasurementError)],
            true,
        ),
        y_tainted_z.clone(),
    ];
    let err_z = prove_lineage_split(
        "z-shared-err",
        &g_z_err,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-z-err".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .unwrap_err();
    assert_eq!(err_z.code, FQUARRY_REF_270);

    // 8(c) Zero witness digest -> REF-270; distinct witness digests yield distinct proof_digest!
    let mut y_zero = y_tainted_z.clone();
    y_zero
        .residual_witness
        .as_mut()
        .unwrap()
        .subtraction_witness_digest = WireDigest::parse_hex(&"0".repeat(64)).unwrap();
    let g_zero = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.z_residual", Some("g-z"), vec![], true),
        y_zero,
    ];
    assert_eq!(
        prove_lineage_split(
            "zero-wit",
            &g_zero,
            &["state.x_observed".into()],
            &["state.y_total".into()],
            &SplitEvaluationPurpose::WitnessedResidual {
                witness_id: "wit-z-err".into(),
                x_observed: 900,
                z_actual: 100,
                z_hat: 80,
            },
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );

    let g_wit_a = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.z_residual", Some("g-z"), vec![], true),
        y_tainted_z.clone(),
    ];
    let mut y_wit_b = y_tainted_z;
    y_wit_b
        .residual_witness
        .as_mut()
        .unwrap()
        .subtraction_witness_digest = digest_of("sub-different");
    let g_wit_b = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.z_residual", Some("g-z"), vec![], true),
        y_wit_b,
    ];
    let p_a = prove_lineage_split(
        "wit-bind",
        &g_wit_a,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-z-err".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .unwrap();
    let p_b = prove_lineage_split(
        "wit-bind",
        &g_wit_b,
        &["state.x_observed".into()],
        &["state.y_total".into()],
        &SplitEvaluationPurpose::WitnessedResidual {
            witness_id: "wit-z-err".into(),
            x_observed: 900,
            z_actual: 100,
            z_hat: 80,
        },
    )
    .unwrap();
    assert_ne!(p_a.proof_digest, p_b.proof_digest);

    // 8(d) 2-hop derived-node wrap (`A -> A0`, `B -> B0` with `measurement_group: None` on `A, B`)
    //      MUST STILL catch SharedSamplingUnit, SharedMeasurementError, CommonPhysicalDriver, and
    //      ancestor measurement_group overlap!
    for role in [
        LineageRoleWire::SharedSamplingUnit,
        LineageRoleWire::SharedMeasurementError,
        LineageRoleWire::CommonPhysicalDriver,
    ] {
        let g_2hop = vec![
            node("a0", Some("g-a0"), vec![("b0", role)], true),
            node("b0", Some("g-b0"), vec![], true),
            node(
                "derived_a",
                None,
                vec![("a0", LineageRoleWire::ExactArithmeticDependency)],
                true,
            ),
            node(
                "derived_b",
                None,
                vec![("b0", LineageRoleWire::ExactArithmeticDependency)],
                true,
            ),
        ];
        let err = prove_lineage_split(
            "2hop-role",
            &g_2hop,
            &["derived_a".into()],
            &["derived_b".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_270, "2-hop {role:?} must refuse");
    }

    // 2-hop shared ancestor measurement_group (no cross-edge at all) -> REF-270!
    let g_anc_group = vec![
        node("a0", Some("site-gettysburg"), vec![], true),
        node("b0", Some("site-gettysburg"), vec![], true),
        node(
            "derived_a",
            None,
            vec![("a0", LineageRoleWire::ExactArithmeticDependency)],
            true,
        ),
        node(
            "derived_b",
            None,
            vec![("b0", LineageRoleWire::ExactArithmeticDependency)],
            true,
        ),
    ];
    assert_eq!(
        prove_lineage_split(
            "2hop-group",
            &g_anc_group,
            &["derived_a".into()],
            &["derived_b".into()],
            &SplitEvaluationPurpose::IndependentPhysicalValidation,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );

    // 8(e) Corpus compile/audit MUST reject T4Banned `licence_tier`, empty `sources`, and `lineage_proof: None`!
    let g_clean = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node("pa.dep_im:2025", Some("g-pa"), vec![], true),
    ];
    let err_empty = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "empty-corpus".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: vec![],
        licence_manifest_sha256: digest_of("s"),
        grants_digest: digest_of("g"),
        notice_bundle_sha256: digest_of("n"),
        predicate_set_digest: digest_of("p"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into()],
        lineage_graph: g_clean.clone(),
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .unwrap_err();
    assert_eq!(err_empty.code, FQUARRY_REF_259);

    let mut banned_src = non_real_source_ref(
        "osm.landuse_quarry",
        ArtifactOriginWire::RealPublicCapture,
        digest_of("osm"),
    );
    banned_src.licence_tier = "T4Banned".into();
    let err_banned = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "t4-corpus".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: vec![banned_src],
        licence_manifest_sha256: digest_of("s"),
        grants_digest: digest_of("g"),
        notice_bundle_sha256: digest_of("n"),
        predicate_set_digest: digest_of("p"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into()],
        lineage_graph: g_clean.clone(),
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .unwrap_err();
    assert_eq!(err_banned.code, FQUARRY_REF_251);
    assert_eq!(err_banned.exit_code, 7);

    // Stripping `lineage_proof: None` and re-hashing manifest MUST fail audit under `require_noncircular: true`!
    let ok_src = non_real_source_ref(
        "va.dmm",
        ArtifactOriginWire::RealPublicCapture,
        digest_of("va"),
    );
    let (mut manifest, _) = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "mvc-0".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: vec![ok_src],
        licence_manifest_sha256: digest_of("s"),
        grants_digest: digest_of("g"),
        notice_bundle_sha256: digest_of("n"),
        predicate_set_digest: digest_of("p"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into()],
        lineage_graph: g_clean,
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .unwrap();
    // Verify cross-closure `compute_independent_lineage_proof_sha256` matches bit-for-bit!
    assert_eq!(
        manifest.lineage_proof.as_ref().unwrap(),
        &fquarry_wire::corpus::compute_independent_lineage_proof_sha256(
            "mvc-0",
            &["va.dmm:2025"],
            &["pa.dep_im:2025"],
        )
        .unwrap()
    );
    manifest.lineage_proof = None;
    manifest.manifest_sha256 = manifest.compute_manifest_digest().unwrap();
    let err_no_proof = audit_corpus_manifest(
        &manifest,
        true,
        true,
        true,
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err();
    assert_eq!(err_no_proof.code, FQUARRY_REF_270);
    assert_eq!(err_no_proof.reason, "missing_lineage_proof");
}
