//! Integration tests for `fquarry data catalog|verify|dialect list|quarantine` and
//! `fquarry corpus build|audit` (`BD-019.03`, §§38.6–38.8, `INV-SURF-11`).

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_cli::{encode, run};
use fquarry_wire::corpus::{
    LineageEdgeWire, LineageRoleWire, MeasurementLineageWire, ValidationCorpusManifest,
    decode_corpus_manifest_strict,
};
use fquarry_wire::envelope::ExitCode;

fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| (*s).to_owned()).collect()
}

fn scratch_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "fquarry_bd019_03_{tag}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn data_catalog_dialect_list_and_quarantine_controls() {
    let cat = run(&argv(&[
        "data",
        "catalog",
        "--source",
        "pa.dep_im",
        "--show-status",
        "--json",
    ]));
    assert_eq!(cat.exit, ExitCode::Ok);
    assert_eq!(cat.data.as_ref().unwrap()["count"], 1);
    assert!(encode(&cat).is_ok());

    let dialects = run(&argv(&[
        "data",
        "dialect",
        "list",
        "--source",
        "pa.dep_im",
        "--json",
    ]));
    assert_eq!(dialects.exit, ExitCode::Ok);
    assert_eq!(dialects.data.as_ref().unwrap()["count"], 1);

    // Unregistered dialect refuses FQUARRY-REF-260 (exit 3) with dialect-list remedy.
    let dir = scratch_dir("quar");
    let pa_path = dir.join("pa_sample.csv");
    fs::write(
        &pa_path,
        "ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n\
         PERMIT,PA-001,Total Recycling Corp,Slag,425000,14200\n\
         PERMIT,PA-002,Gettysburg Stone Co,Crushed Stone,193414,9761\n\
         PERMIT,PA-003,Gettysburg Stone Co,Crushed Stone,193414,9761\n\
         SUBTOTAL,,SUMMARY,All,811828,33722\n",
    )
    .unwrap();

    let bad_dialect = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        pa_path.to_str().unwrap(),
        "--dialect",
        "bogus_dialect_v9",
        "--source",
        "pa.dep_im",
        "--json",
    ]));
    assert_eq!(bad_dialect.exit, ExitCode::DomainRefusal);
    assert_eq!(bad_dialect.refusal.as_ref().unwrap().code, "FQUARRY-REF-260");
    let remedy = &bad_dialect.next_actions[0].argv;
    assert_eq!(run(&remedy[1..]).exit, ExitCode::Ok);

    // Valid PA quarantine preserves Total Recycling Corp, tags structural subtotal, flags Gettysburg dups.
    let pa_ok = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        pa_path.to_str().unwrap(),
        "--dialect",
        "pa_dep_im_xlsx_v1",
        "--source",
        "pa.dep_im",
        "--emit-report",
        "--check-pii",
        "--json",
    ]));
    assert_eq!(pa_ok.exit, ExitCode::Ok);
    let r = &pa_ok.data.as_ref().unwrap()["report"];
    assert_eq!(r["rows_in"], 4);
    assert_eq!(r["rows_accepted"], 3);
    assert_eq!(r["rows_excluded"], 1);
    assert_eq!(r["rows_dropped"], 0);
    assert_eq!(r["structural_subtotals_tagged"], 1);
    assert_eq!(r["duplicate_candidates_flagged"], 2);

    // Planted FMCSA PII leak refuses FQUARRY-REF-265 (exit 7).
    let pii_path = dir.join("fmcsa_leak.csv");
    fs::write(
        &pii_path,
        "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n100,Carrier 555-867-5309,555-867-5309\n",
    )
    .unwrap();
    let pii_ref = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        pii_path.to_str().unwrap(),
        "--dialect",
        "fmcsa_census_csv_v1",
        "--source",
        "fmcsa.census",
        "--check-pii",
        "--json",
    ]));
    assert_eq!(pii_ref.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(pii_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-265");

    // Zero-coerced USGS W suppression refuses FQUARRY-REF-254 (exit 3).
    let supp_path = dir.join("usgs_zero.csv");
    fs::write(&supp_path, "STATE,SUPPRESSED_FLAG,TONS\nAK,W,0\n").unwrap();
    let supp_ref = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        supp_path.to_str().unwrap(),
        "--dialect",
        "usgs_agg_ts_xlsx_v1",
        "--source",
        "usgs.agg_ts",
        "--json",
    ]));
    assert_eq!(supp_ref.exit, ExitCode::DomainRefusal);
    assert_eq!(supp_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-254");
}

#[test]
fn corpus_build_audit_verify_and_ref_259_267_270_controls() {
    let dir = scratch_dir("corpus");
    let manifest_path = dir.join("mvc0.json");

    let built = run(&argv(&[
        "corpus",
        "build",
        "--tier",
        "mvc-0",
        "--real-only",
        "--out",
        manifest_path.to_str().unwrap(),
        "--json",
    ]));
    assert_eq!(built.exit, ExitCode::Ok);
    assert!(manifest_path.is_file());

    // Audit the compiled MVC-0 manifest -> exit 0.
    let audited = run(&argv(&[
        "corpus",
        "audit",
        "--manifest",
        manifest_path.to_str().unwrap(),
        "--require-noncircular",
        "--check-absences",
        "--json",
    ]));
    assert_eq!(audited.exit, ExitCode::Ok);

    // Verify with --perturb-check -> exit 0 + missing ref refuses FQUARRY-REF-267 (exit 8).
    let verified = run(&argv(&[
        "data",
        "verify",
        "--manifest",
        manifest_path.to_str().unwrap(),
        "--perturb-check",
        "--json",
    ]));
    assert_eq!(verified.exit, ExitCode::Ok);
    assert_eq!(verified.data.as_ref().unwrap()["perturb_check_passed"], true);

    let missing_ref = run(&argv(&[
        "data",
        "verify",
        "--corpus",
        "missing:msha.mines",
        "--json",
    ]));
    assert_eq!(missing_ref.exit, ExitCode::VerificationFailure);
    assert_eq!(missing_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-267");

    // Mutate manifest to synthetic: true (re-hashed) -> corpus audit refuses FQUARRY-REF-259 (exit 8).
    let raw = fs::read(&manifest_path).unwrap();
    let mut synth: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    synth.synthetic = true;
    synth.manifest_sha256 = synth.compute_manifest_digest().unwrap();
    let synth_path = dir.join("mvc0_synth.json");
    fs::write(&synth_path, synth.to_canonical_jcs_bytes().unwrap()).unwrap();
    let synth_audit = run(&argv(&[
        "corpus",
        "audit",
        "--manifest",
        synth_path.to_str().unwrap(),
        "--json",
    ]));
    assert_eq!(synth_audit.exit, ExitCode::VerificationFailure);
    assert_eq!(synth_audit.refusal.as_ref().unwrap().code, "FQUARRY-REF-259");

    // Mutate manifest to circular USGS -> MSHA EstimatorInput -> corpus audit refuses FQUARRY-REF-270 (exit 3).
    let mut circ: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    circ.lineage_graph = vec![
        MeasurementLineageWire {
            field: "msha.hours:2025".into(),
            measurement_group: Some("g-msha".into()),
            edges: vec![],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "usgs.agg_ts:2025".into(),
            measurement_group: Some("g-usgs".into()),
            edges: vec![LineageEdgeWire {
                target: "msha.hours:2025".into(),
                role: LineageRoleWire::EstimatorInput,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
    ];
    circ.calibration_nodes = vec!["msha.hours:2025".into()];
    circ.holdout_nodes = vec!["usgs.agg_ts:2025".into()];
    circ.manifest_sha256 = circ.compute_manifest_digest().unwrap();
    let circ_path = dir.join("mvc0_circ.json");
    fs::write(&circ_path, circ.to_canonical_jcs_bytes().unwrap()).unwrap();
    let circ_audit = run(&argv(&[
        "corpus",
        "audit",
        "--manifest",
        circ_path.to_str().unwrap(),
        "--require-noncircular",
        "--json",
    ]));
    assert_eq!(circ_audit.exit, ExitCode::DomainRefusal);
    assert_eq!(circ_audit.refusal.as_ref().unwrap().code, "FQUARRY-REF-270");
}
