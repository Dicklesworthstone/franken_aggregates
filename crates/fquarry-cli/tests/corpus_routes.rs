//! Integration tests for `fquarry data catalog|verify|dialect list|quarantine` and
//! `fquarry corpus build|audit` (`BD-019.03`, §§38.6–38.8, `INV-SURF-11`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_cli::corpus_commands::DIALECTS_TOML;
use fquarry_cli::data_commands::SOURCES_TOML;
use fquarry_cli::envelope::decode_rendered_line;
use fquarry_cli::{encode, run};
use fquarry_core::data_contract::sources::decode_sources_registry_strict;
use fquarry_wire::WireDigest;
use fquarry_wire::corpus::{
    ArtifactOriginWire, LineageEdgeWire, LineageRoleWire, MeasurementLineageWire,
    QuarantineReportWire, ValidationCorpusManifest, decode_corpus_manifest_strict,
    sha256_wire_digest,
};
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
        "fquarry_bd019_03_{tag}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_bin(args: &[&str], envs: &[(&str, &str)]) -> (i32, Envelope<Value>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_fquarry"));
    cmd.args(args);
    cmd.env_remove("FQUARRY_STAGING_DIR");
    cmd.env_remove("FQUARRY_CORPUS_STAGE_DIR");
    cmd.env_remove("FQUARRY_CAS_DIR");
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

fn put_cas_blob(cas_root: &Path, subdir: &str, bytes: &[u8]) -> WireDigest {
    let dir = cas_root.join(subdir);
    fs::create_dir_all(&dir).unwrap();
    let dig = sha256_wire_digest(bytes);
    fs::write(dir.join(dig.as_str()), bytes).unwrap();
    dig
}

/// Stage real adopted CAS blobs, real CLI-generated quarantine reports, real grants, and real
/// non-circular lineage (`va.dmm` vs `pa.dep_im` & `ok.dom`) so `corpus build` runs with ZERO fabrication.
fn stage_real_mvc0_inputs(
    root: &Path,
    synthetic: bool,
    origin: ArtifactOriginWire,
) -> (PathBuf, PathBuf) {
    let stage_dir = root.join("stage");
    let cas_dir = root.join("cas");
    let raw_dir = stage_dir.join("raw");
    let quar_dir = stage_dir.join("quarantine");
    fs::create_dir_all(&raw_dir).unwrap();
    fs::create_dir_all(&quar_dir).unwrap();

    // 1. Legacy synthetic BIFF8TBL framing; this is not a native OLE2 workbook.
    let va_tsv = "PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\nVA-0001\tPiedmont Stone\tCrushed Stone\t500000\r\n";
    let mut va_bytes = Vec::new();
    va_bytes.extend_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    va_bytes.extend_from_slice(b"BIFF8TBL");
    va_bytes.extend_from_slice(&(va_tsv.len() as u32).to_le_bytes());
    va_bytes.extend_from_slice(va_tsv.as_bytes());
    let va_terms = b"VA Energy DMM public records terms snapshot (T3 facts only).\n";

    // 2. PA DEP CSV fixture (preserves Total Recycling Corp)
    let pa_bytes = b"ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n\
                     PERMIT,PA-001,Total Recycling Corp,Slag,425000,14200\n\
                     SUBTOTAL,,SUMMARY,All,425000,14200\n";
    let pa_terms = b"PA DEP industrial minerals terms snapshot (T3 facts only).\n";

    // 3. MSHA Mines latin-1 pipe fixture (unit_native = "hours", NOT "source_ton_unverified"!)
    let msha_bytes = b"MINE_ID|CURRENT_MINE_NAME|HOURS\r\n4100001|Granite Ridge|12500\r\n";
    let msha_terms = b"USDOL MSHA Open Government Data terms snapshot (T1PublicDomain).\n";

    struct StageFixture<'a> {
        sid: &'a str,
        did: &'a str,
        obj_b: &'a [u8],
        terms_b: &'a [u8],
        fname: &'a str,
    }
    let fixtures = [
        StageFixture {
            sid: "va.dmm",
            did: "va_dmm_xls_biff8_v1",
            obj_b: &va_bytes,
            terms_b: va_terms,
            fname: "va.xls",
        },
        StageFixture {
            sid: "pa.dep_im",
            did: "pa_dep_im_xlsx_v1",
            obj_b: pa_bytes,
            terms_b: pa_terms,
            fname: "pa.csv",
        },
        StageFixture {
            sid: "msha.mines",
            did: "msha_pipe_zip_v1",
            obj_b: msha_bytes,
            terms_b: msha_terms,
            fname: "msha.txt",
        },
    ];

    let mut staged_sources = Vec::new();
    let mut grants = Vec::new();
    for StageFixture {
        sid,
        did,
        obj_b,
        terms_b,
        fname,
    } in fixtures
    {
        let content_dig = put_cas_blob(&cas_dir, "objects", obj_b);
        let terms_dig = put_cas_blob(&cas_dir, "terms", terms_b);
        let raw_path = raw_dir.join(fname);
        fs::write(&raw_path, obj_b).unwrap();

        let (qcode, qenv) = run_bin(
            &[
                "data",
                "quarantine",
                "--file",
                raw_path.to_str().unwrap(),
                "--dialect",
                did,
                "--source",
                sid,
                "--emit-report",
                "--json",
            ],
            &[],
        );
        assert_eq!(qcode, 0, "quarantine failed for {sid}");
        let report: QuarantineReportWire =
            serde_json::from_value(qenv.data.as_ref().unwrap()["report"].clone()).unwrap();
        report
            .verify_digest()
            .expect("CLI quarantine report must carry canonical SHA-256 digest");
        let qpath = quar_dir.join(format!("{sid}.report.json"));
        fs::write(&qpath, serde_json::to_vec(&report).unwrap()).unwrap();

        staged_sources.push(json!({
            "source_id": sid,
            "dialect_id": did,
            "vintage_tag": "2026-11-30",
            "origin": origin,
            "content_sha256": content_dig,
            "terms_sha256": terms_dig,
            "quarantine_report_file": qpath.to_str().unwrap(),
            "suppressed_cells_count": 0,
            "zero_coerced_suppressions": 0,
        }));
        grants.push(json!({
            "grant_id": format!("grant.mvc0.{sid}"),
            "source_id": sid,
            "cut_id": "cut.m0.mvc0",
            "artifact_class": "derived_claims_projection",
            "purpose": "public_analysis",
            "recipient": "staged-human-review",
            "valid_start_ns": T_START,
            "valid_end_ns": T_END,
            "terms_sha256": terms_dig.as_str(),
        }));
    }

    let grants_path = stage_dir.join("grants.json");
    fs::write(&grants_path, serde_json::to_vec(&grants).unwrap()).unwrap();

    let inputs = json!({
        "schema": "fquarry.corpus-build-inputs.v1",
        "corpus_id": "mvc-0",
        "synthetic": synthetic,
        "cas_dir": cas_dir.to_str().unwrap(),
        "sources": staged_sources,
        "grants_file": grants_path.to_str().unwrap(),
        "calibration_nodes": ["va.dmm:2025:source_tons"],
        "holdout_nodes": ["pa.dep_im:2025:source_tons"],
        "lineage_graph": [
            {
                "field": "va.dmm:2025:source_tons",
                "measurement_group": "state-return-va",
                "edges": [],
                "ancestry_complete": true
            },
            {
                "field": "pa.dep_im:2025:source_tons",
                "measurement_group": "state-return-pa",
                "edges": [],
                "ancestry_complete": true
            }
        ],
        "compiled_geo_digests": []
    });
    fs::write(
        stage_dir.join("corpus_inputs.json"),
        serde_json::to_vec(&inputs).unwrap(),
    )
    .unwrap();
    (stage_dir, cas_dir)
}

#[test]
fn cross_registry_sources_dialects_golden_and_sha256_nist_vectors() {
    // Defect 6 golden test: EVERY non-banned row in `registries/sources.toml` resolves in `registries/dialects.toml`.
    let (sources_reg, _) = decode_sources_registry_strict(SOURCES_TOML).unwrap();
    let dialects_doc: toml::Value = toml::from_str(DIALECTS_TOML).unwrap();
    let dialects = dialects_doc["dialects"].as_array().unwrap();

    let mut non_banned = 0usize;
    for row in &sources_reg.sources {
        if row.licence.is_banned() {
            continue;
        }
        non_banned += 1;
        let found = dialects.iter().any(|d| {
            d["dialect_id"].as_str() == Some(row.dialect_id.as_str())
                && d["source_ids"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|s| s.as_str() == Some(row.source_id.as_str()))
        });
        assert!(
            found,
            "sources.toml row `{}` declares unregistered dialect `{}`",
            row.source_id, row.dialect_id
        );
    }
    assert_eq!(non_banned, 42);

    // NIST FIPS 180-4 SHA-256 vectors for `fquarry_wire::corpus::sha256_wire_digest`.
    assert_eq!(
        sha256_wire_digest(b"").as_str(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_wire_digest(b"abc").as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_wire_digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").as_str(),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn data_catalog_dialect_list_and_quarantine_controls_plus_defect7_planted_negatives() {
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
    // Defect 1(d): uncaptured `terms_sha256` MUST be `null` (never a fabricated URL hash).
    assert!(cat.data.as_ref().unwrap()["sources"][0]["terms_sha256"].is_null());
    assert_eq!(
        cat.data.as_ref().unwrap()["sources"][0]["terms_capture_status"],
        "UncapturedPendingMirror"
    );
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
    assert_eq!(
        bad_dialect.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-260"
    );
    let remedy = &bad_dialect.next_actions[0].argv;
    assert_eq!(run(&remedy[1..]).exit, ExitCode::Ok);

    // Valid PA quarantine preserves Total Recycling Corp, tags structural subtotal, flags Gettysburg dups,
    // and emits canonical SHA-256 `quarantine_sha256`.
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
    let wire_report: QuarantineReportWire = serde_json::from_value(r.clone()).unwrap();
    wire_report.verify_digest().unwrap();

    // Native OLE2 decoding belongs to the isolated worker and needs an explicit table.
    let raw_ole2_path = dir.join("va_raw_ole2.xls");
    let mut raw_ole2 = vec![0u8; 512];
    raw_ole2[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    fs::write(&raw_ole2_path, &raw_ole2).unwrap();
    let ole2_ref = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        raw_ole2_path.to_str().unwrap(),
        "--dialect",
        "va_dmm_xls_biff8_v1",
        "--source",
        "va.dmm",
        "--json",
    ]));
    assert_eq!(ole2_ref.exit.as_u8(), 4);
    assert_eq!(ole2_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-531");

    // Defect 7(d) planted negative: FMCSA PII leak refuses FQUARRY-REF-265 EVEN WITHOUT `--check-pii`!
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
        "--json",
    ]));
    assert_eq!(pii_ref.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(pii_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-265");

    // Defect 7(d) planted negative: malformed row on PII-bearing dialect refuses REF-265!
    let pii_mal_path = dir.join("fmcsa_malformed.csv");
    fs::write(
        &pii_mal_path,
        "DOT_NUMBER,LEGAL_NAME,TELEPHONE\n100,Bad,Extra,555-867-5309,Col\n",
    )
    .unwrap();
    let pii_mal = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        pii_mal_path.to_str().unwrap(),
        "--dialect",
        "fmcsa_census_csv_v1",
        "--source",
        "fmcsa.census",
        "--json",
    ]));
    assert_eq!(pii_mal.exit, ExitCode::SafetyOrAuthDenied);
    assert_eq!(pii_mal.refusal.as_ref().unwrap().code, "FQUARRY-REF-265");

    // Defect 7(b) planted negative: `W+0.00` AND `N+EMPL=0` refuse FQUARRY-REF-254 (exit 3)!
    let supp_dec_path = dir.join("usgs_zero_dec.csv");
    fs::write(&supp_dec_path, "STATE,SUPPRESSED_FLAG,TONS\nAK,W,0.00\n").unwrap();
    let supp_dec = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        supp_dec_path.to_str().unwrap(),
        "--dialect",
        "usgs_agg_ts_xlsx_v1",
        "--source",
        "usgs.agg_ts",
        "--json",
    ]));
    assert_eq!(supp_dec.exit, ExitCode::DomainRefusal);
    assert_eq!(supp_dec.refusal.as_ref().unwrap().code, "FQUARRY-REF-254");

    let qcew_empl_path = dir.join("qcew_empl_zero.csv");
    fs::write(
        &qcew_empl_path,
        "AREA_TITLE,DISCLOSURE_CODE,ANNUAL_AVG_EMPLVL\nWise,N,0\n",
    )
    .unwrap();
    let qcew_ref = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        qcew_empl_path.to_str().unwrap(),
        "--dialect",
        "bls_qcew_csv_v1",
        "--source",
        "bls.qcew",
        "--json",
    ]));
    assert_eq!(qcew_ref.exit, ExitCode::DomainRefusal);
    assert_eq!(qcew_ref.refusal.as_ref().unwrap().code, "FQUARRY-REF-254");
    // No manifest exists yet, so the next step cannot be an audit of one.
    let remedy = &qcew_ref.next_actions[0].argv;
    assert_eq!(run(&remedy[1..]).exit, ExitCode::Ok);

    // With the publisher's own flag column the zeros are absences, and only the ingest worker makes them so.
    fs::write(
        &qcew_empl_path,
        "area_fips,disclosure_code,month3_emplvl\n48497,N,0\n",
    )
    .unwrap();
    let flagged = run(&argv(&[
        "data",
        "quarantine",
        "--file",
        qcew_empl_path.to_str().unwrap(),
        "--dialect",
        "bls_qcew_csv_v1",
        "--source",
        "bls.qcew",
        "--json",
    ]));
    assert_eq!(flagged.exit, ExitCode::Degraded);
    assert_eq!(flagged.refusal.as_ref().unwrap().code, "FQUARRY-REF-531");
}

/// A refused build leaves no manifest behind, so the next step that it names has to run without one.
#[test]
fn a_refused_corpus_build_names_a_next_step_that_runs() {
    let dir = scratch_dir("corpus_next_step");
    let (stage, _) = stage_real_mvc0_inputs(&dir, true, ArtifactOriginWire::SyntheticFixture);
    let inputs = stage.join("corpus_inputs.json");
    let staged: Value = serde_json::from_slice(&fs::read(&inputs).unwrap()).unwrap();

    let mut zeros = staged.clone();
    zeros["sources"][0]["zero_coerced_suppressions"] = json!(1);
    let mut circular = staged;
    circular["lineage_graph"][1]["edges"] = json!([
        {"target": "va.dmm:2025:source_tons", "role": "EstimatorInput"}
    ]);
    for (broken, code) in [(zeros, "FQUARRY-REF-254"), (circular, "FQUARRY-REF-270")] {
        fs::write(&inputs, serde_json::to_vec(&broken).unwrap()).unwrap();
        let out = dir.join("mvc0.json");
        let (exit, refused) = run_bin(
            &[
                "corpus",
                "build",
                "--tier",
                "mvc-0",
                "--out",
                out.to_str().unwrap(),
                "--json",
            ],
            &[("FQUARRY_CORPUS_STAGE_DIR", stage.to_str().unwrap())],
        );
        assert_eq!((exit, refused.refusal.unwrap().code.as_str()), (3, code));
        assert!(!out.exists());
        let next = &refused.next_actions[0].argv;
        assert_eq!(run(&next[1..]).exit, ExitCode::Ok, "{next:?}");
    }
}

#[test]
fn corpus_build_audit_verify_no_fabrication_and_defect5_8_planted_negatives() {
    let empty_dir = scratch_dir("corpus_empty");
    let empty_out = empty_dir.join("unbacked.json");

    // Defect 5(a) planted negative: `corpus build` WITHOUT adopted CAS/quarantine refuses REF-267 (exit 8)!
    let (unbacked_code, unbacked_env) = run_bin(
        &[
            "corpus",
            "build",
            "--tier",
            "mvc-0",
            "--real-only",
            "--out",
            empty_out.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(unbacked_code, 8);
    assert_eq!(
        unbacked_env.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-267"
    );
    assert!(!empty_out.exists());

    // Defect 5(a) planted negative: `--tier mvc-2` refuses REF-253 (exit 7, OPEN-DATA-6)!
    let (mvc2_code, mvc2_env) = run_bin(&["corpus", "build", "--tier", "mvc-2", "--json"], &[]);
    assert_eq!(mvc2_code, 7);
    assert_eq!(mvc2_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-253");

    // Defect 5(b) planted negative: bare `data verify --corpus mvc-0 --perturb-check` refuses REF-267 (exit 8)!
    let (bare_ver_code, bare_ver_env) = run_bin(
        &[
            "data",
            "verify",
            "--corpus",
            "mvc-0",
            "--perturb-check",
            "--json",
        ],
        &[],
    );
    assert_eq!(bare_ver_code, 8);
    assert_eq!(
        bare_ver_env.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-267"
    );

    // None of these refusals names a command that leads back to it.
    let (_, no_file) = run_bin(&["data", "verify", "--ref", "mvc-0", "--json"], &[]);
    for refused in [&unbacked_env, &mvc2_env, &bare_ver_env, &no_file] {
        let next = &refused.next_actions[0].argv;
        let guide = run(&next[1..]);
        assert_eq!(guide.exit, ExitCode::Ok, "{next:?}");
        let stage = &guide.data.unwrap()["corpus"]["stage"];
        assert!(stage.as_str().unwrap().starts_with("fquarry-ingest stage"));
    }

    // Defect 5(a) planted negative: `--real-only` refuses synthetic=true / RealEntityAnalog inputs (REF-259, exit 8)!
    let synth_root = scratch_dir("corpus_synth_build");
    let (synth_stage, _) =
        stage_real_mvc0_inputs(&synth_root, false, ArtifactOriginWire::RealEntityAnalog);
    let (synth_build_code, synth_build_env) = run_bin(
        &[
            "corpus",
            "build",
            "--tier",
            "mvc-0",
            "--real-only",
            "--json",
        ],
        &[("FQUARRY_CORPUS_STAGE_DIR", synth_stage.to_str().unwrap())],
    );
    assert_eq!(synth_build_code, 8);
    assert_eq!(
        synth_build_env.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-259"
    );

    // Positive path: stage real adopted CAS blobs + real CLI quarantine reports + real grants + real lineage!
    let dir = scratch_dir("corpus_real");
    let (stage_dir, cas_dir) =
        stage_real_mvc0_inputs(&dir, false, ArtifactOriginWire::RealPublicCapture);
    let manifest_path = dir.join("mvc0.json");
    let (built_code, built_env) = run_bin(
        &[
            "corpus",
            "build",
            "--tier",
            "mvc-0",
            "--real-only",
            "--out",
            manifest_path.to_str().unwrap(),
            "--json",
        ],
        &[("FQUARRY_CORPUS_STAGE_DIR", stage_dir.to_str().unwrap())],
    );
    assert_eq!(built_code, 0, "real staged corpus build must succeed");
    assert!(manifest_path.is_file());
    // Verify real dialect `unit_native` was populated (`msha.mines` == `"hours"`, NOT `"source_ton_unverified"`!).
    let raw = fs::read(&manifest_path).unwrap();
    let built_manifest = decode_corpus_manifest_strict(&raw).unwrap();
    let msha_src = built_manifest
        .sources
        .iter()
        .find(|s| s.source_id == "msha.mines")
        .unwrap();
    assert_eq!(msha_src.unit_native, "hours");
    assert_eq!(built_env.data.as_ref().unwrap()["source_count"], 3);

    // Audit compiled manifest -> exit 0!
    let (aud_code, _) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--require-noncircular",
            "--check-absences",
            "--json",
        ],
        &[],
    );
    assert_eq!(aud_code, 0);

    // Real `data verify --manifest ... --ref <cas_dir> --perturb-check` -> exit 0 with 6 verified CAS blobs!
    let (ver_code, ver_env) = run_bin(
        &[
            "data",
            "verify",
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--ref",
            cas_dir.to_str().unwrap(),
            "--perturb-check",
            "--json",
        ],
        &[],
    );
    assert_eq!(ver_code, 0);
    assert_eq!(ver_env.data.as_ref().unwrap()["perturb_check_passed"], true);
    assert_eq!(ver_env.data.as_ref().unwrap()["verified_cas_blobs"], 6);

    // Defect 5(b) planted negative: real 1-byte disk tamper on a CAS object blob -> REF-267 (exit 8)!
    let tampered_cas = dir.join("cas_tampered");
    fs::create_dir_all(tampered_cas.join("objects")).unwrap();
    fs::create_dir_all(tampered_cas.join("terms")).unwrap();
    for src in &built_manifest.sources {
        let mut obj = fs::read(cas_dir.join("objects").join(src.content_sha256.as_str())).unwrap();
        if src.source_id == "msha.mines" {
            obj[0] ^= 0x01; // real 1-byte tamper on disk!
        }
        fs::write(
            tampered_cas
                .join("objects")
                .join(src.content_sha256.as_str()),
            &obj,
        )
        .unwrap();
        let terms = fs::read(cas_dir.join("terms").join(src.terms_sha256.as_str())).unwrap();
        fs::write(
            tampered_cas.join("terms").join(src.terms_sha256.as_str()),
            &terms,
        )
        .unwrap();
    }
    let (tamp_code, tamp_env) = run_bin(
        &[
            "data",
            "verify",
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--ref",
            tampered_cas.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(tamp_code, 8);
    assert_eq!(tamp_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-267");

    // Real missing CAS blob on disk -> REF-267 (exit 8)!
    let missing_cas = dir.join("cas_missing");
    fs::create_dir_all(missing_cas.join("objects")).unwrap();
    fs::create_dir_all(missing_cas.join("terms")).unwrap();
    let (miss_code, miss_env) = run_bin(
        &[
            "data",
            "verify",
            "--manifest",
            manifest_path.to_str().unwrap(),
            "--ref",
            missing_cas.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(miss_code, 8);
    assert_eq!(miss_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-267");

    // Mutate manifest to synthetic: true (re-hashed) -> corpus audit refuses FQUARRY-REF-259 (exit 8).
    let mut synth: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    synth.synthetic = true;
    synth.manifest_sha256 = synth.compute_manifest_digest().unwrap();
    let synth_path = dir.join("mvc0_synth.json");
    fs::write(&synth_path, synth.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (sa_code, sa_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            synth_path.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(sa_code, 8);
    assert_eq!(sa_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-259");

    // Defect 8 planted negatives on CLI `corpus audit`:
    // (a) 2-hop SharedSamplingUnit behind derived nodes -> REF-270 (exit 3)!
    let mut twohop: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    twohop.lineage_graph = vec![
        MeasurementLineageWire {
            field: "a0".into(),
            measurement_group: Some("g-a".into()),
            edges: vec![LineageEdgeWire {
                target: "b0".into(),
                role: LineageRoleWire::SharedSamplingUnit,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "b0".into(),
            measurement_group: Some("g-b".into()),
            edges: vec![],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "derived_a".into(),
            measurement_group: None,
            edges: vec![LineageEdgeWire {
                target: "a0".into(),
                role: LineageRoleWire::ExactArithmeticDependency,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "derived_b".into(),
            measurement_group: None,
            edges: vec![LineageEdgeWire {
                target: "b0".into(),
                role: LineageRoleWire::ExactArithmeticDependency,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
    ];
    twohop.calibration_nodes = vec!["derived_a".into()];
    twohop.holdout_nodes = vec!["derived_b".into()];
    twohop.manifest_sha256 = twohop.compute_manifest_digest().unwrap();
    let twohop_path = dir.join("mvc0_2hop.json");
    fs::write(&twohop_path, twohop.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (th_code, th_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            twohop_path.to_str().unwrap(),
            "--require-noncircular",
            "--json",
        ],
        &[],
    );
    assert_eq!(th_code, 3);
    assert_eq!(th_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-270");

    // (b) Strict dependency cycle (`x -> y -> x`) -> REF-270 (exit 3)!
    let mut cyc: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    cyc.lineage_graph = vec![
        MeasurementLineageWire {
            field: "c1".into(),
            measurement_group: Some("g1".into()),
            edges: vec![LineageEdgeWire {
                target: "c2".into(),
                role: LineageRoleWire::EstimatorInput,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "c2".into(),
            measurement_group: Some("g1".into()),
            edges: vec![LineageEdgeWire {
                target: "c1".into(),
                role: LineageRoleWire::EstimatorInput,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "h1".into(),
            measurement_group: Some("g2".into()),
            edges: vec![],
            residual_witness: None,
            ancestry_complete: true,
        },
    ];
    cyc.calibration_nodes = vec!["c1".into()];
    cyc.holdout_nodes = vec!["h1".into()];
    cyc.manifest_sha256 = cyc.compute_manifest_digest().unwrap();
    let cyc_path = dir.join("mvc0_cycle.json");
    fs::write(&cyc_path, cyc.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (cyc_code, cyc_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            cyc_path.to_str().unwrap(),
            "--require-noncircular",
            "--json",
        ],
        &[],
    );
    assert_eq!(cyc_code, 3);
    assert_eq!(cyc_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-270");

    // (c) Tampered/missing `lineage_proof` on otherwise clean manifest -> REF-270 (exit 3)!
    let mut bad_proof: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    bad_proof.lineage_proof = None;
    bad_proof.manifest_sha256 = bad_proof.compute_manifest_digest().unwrap();
    let bp_path = dir.join("mvc0_no_proof.json");
    fs::write(&bp_path, bad_proof.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (bp_code, bp_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            bp_path.to_str().unwrap(),
            "--require-noncircular",
            "--json",
        ],
        &[],
    );
    assert_eq!(bp_code, 3);
    assert_eq!(bp_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-270");

    // (d) `T4Banned` source inside manifest -> REF-251 (exit 7)!
    let mut t4_m: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    t4_m.sources[0].licence_tier = "T4Banned".into();
    t4_m.manifest_sha256 = t4_m.compute_manifest_digest().unwrap();
    let t4_path = dir.join("mvc0_t4.json");
    fs::write(&t4_path, t4_m.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (t4_code, t4_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            t4_path.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(t4_code, 7);
    assert_eq!(t4_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-251");

    // (e) Empty `sources` -> REF-259 (exit 8)!
    let mut empty_m: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    empty_m.sources.clear();
    empty_m.manifest_sha256 = empty_m.compute_manifest_digest().unwrap();
    let empty_m_path = dir.join("mvc0_empty_sources.json");
    fs::write(&empty_m_path, empty_m.to_canonical_jcs_bytes().unwrap()).unwrap();
    let (em_code, em_env) = run_bin(
        &[
            "corpus",
            "audit",
            "--manifest",
            empty_m_path.to_str().unwrap(),
            "--json",
        ],
        &[],
    );
    assert_eq!(em_code, 8);
    assert_eq!(em_env.refusal.as_ref().unwrap().code, "FQUARRY-REF-259");

    // (f) What is no usable manifest, and a stage or a manifest without a quarantine report -> REF-267 (exit 8)! The next
    // step is the guide. `data verify --ref` takes the digest of a file, not a path, a corpus or a source.
    let broken_path = dir.join("mvc0_broken.json");
    fs::write(&broken_path, b"").unwrap();
    let mut zero: ValidationCorpusManifest = decode_corpus_manifest_strict(&raw).unwrap();
    zero.sources[0].quarantine_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap();
    zero.manifest_sha256 = zero.compute_manifest_digest().unwrap();
    let zero_path = dir.join("mvc0_zero.json");
    fs::write(&zero_path, zero.to_canonical_jcs_bytes().unwrap()).unwrap();
    let no_report = scratch_dir("corpus_no_report");
    let (no_report_stage, _) =
        stage_real_mvc0_inputs(&no_report, false, ArtifactOriginWire::RealPublicCapture);
    let inputs_path = no_report_stage.join("corpus_inputs.json");
    let mut inputs: Value = serde_json::from_slice(&fs::read(&inputs_path).unwrap()).unwrap();
    inputs["sources"][0]["quarantine_report_file"] = json!("absent.json");
    fs::write(&inputs_path, serde_json::to_vec(&inputs).unwrap()).unwrap();
    let verify = |path: &Path| {
        let path = path.to_str().unwrap();
        run_bin(&["data", "verify", "--manifest", path, "--json"], &[])
    };
    let zero_path = zero_path.to_str().unwrap();
    let audit = ["corpus", "audit", "--manifest", zero_path, "--json"];
    let build = ["corpus", "build", "--tier", "mvc-0", "--json"];
    let stage = [(
        "FQUARRY_CORPUS_STAGE_DIR",
        no_report_stage.to_str().unwrap(),
    )];
    let answers = [
        (verify(&broken_path), "manifest_hash_or_wire_mismatch"),
        (verify(&empty_m_path), "empty_manifest_sources"),
        (run_bin(&audit, &[]), "zero_source_digest_in_corpus"),
        (run_bin(&build, &stage), "missing_quarantine_report"),
    ];
    for ((code, refused), reason) in &answers {
        let refusal = refused.refusal.as_ref().unwrap();
        assert_eq!((*code, refusal.reason.as_str()), (8, *reason));
        assert_eq!(refusal.code, "FQUARRY-REF-267");
        let next = &refused.next_actions[0].argv;
        assert_eq!(next, &["fquarry", "robot-docs", "schemas"]);
        assert_eq!(run(&next[1..]).exit, ExitCode::Ok);
    }
}

/// The boundary checks of §38.4: a manifest with a correct digest of its own, whose grants, predicate set or node sets
/// are not those that it was compiled from.
#[test]
fn the_audit_compares_a_manifest_with_what_it_was_compiled_from() {
    let dir = scratch_dir("corpus_boundary");
    let (stage, _) = stage_real_mvc0_inputs(&dir, false, ArtifactOriginWire::RealPublicCapture);
    let named = [("FQUARRY_CORPUS_STAGE_DIR", stage.to_str().unwrap())];
    let out = dir.join("mvc0.json");
    let build = [
        "corpus",
        "build",
        "--real-only",
        "--out",
        out.to_str().unwrap(),
        "--json",
    ];
    assert_eq!(run_bin(&build, &named).0, 0);
    let compiled = decode_corpus_manifest_strict(&fs::read(&out).unwrap()).unwrap();

    let audited = |mut manifest: ValidationCorpusManifest, envs: &[(&str, &str)]| {
        manifest.manifest_sha256 = manifest.compute_manifest_digest().unwrap();
        let path = dir.join("audited.json");
        fs::write(&path, manifest.to_canonical_jcs_bytes().unwrap()).unwrap();
        let path = path.to_str().unwrap();
        let audit = ["corpus", "audit", "--manifest", path];
        run_bin(
            &[&audit[..], &["--require-noncircular", "--json"]].concat(),
            envs,
        )
    };
    let refused = |manifest, envs: &[(&str, &str)], exit, code: &str, reason: &str| {
        let (status, envelope) = audited(manifest, envs);
        let refusal = envelope.refusal.unwrap();
        assert_eq!(
            (status, refusal.code.as_str(), refusal.reason.as_str()),
            (exit, code, reason)
        );
        if code != "FQUARRY-REF-270" {
            let guide = run(&envelope.next_actions[0].argv[1..]);
            assert_eq!(guide.exit, ExitCode::Ok);
        }
    };

    // Without a named stage the audit says that it did not see the grants.
    for (envs, seen) in [(&named[..0], false), (&named[..], true)] {
        let (status, envelope) = audited(compiled.clone(), envs);
        assert_eq!(status, 0);
        assert_eq!(envelope.data.unwrap()["grants_checked"], seen);
    }

    let mut other = compiled.clone();
    other.grants_digest = sha256_wire_digest(b"other grants");
    assert_eq!(audited(other.clone(), &[]).0, 0);
    refused(
        other,
        &named,
        7,
        "FQUARRY-REF-253",
        "grants_digest_mismatch",
    );

    let mut other = compiled.clone();
    other.predicate_set_digest = sha256_wire_digest(b"other predicates");
    refused(
        other,
        &[],
        7,
        "FQUARRY-REF-252",
        "predicate_set_digest_mismatch",
    );

    // Another source changes the conjunction even if nobody touches the digest.
    let mut other = compiled.clone();
    other.sources[0].source_id = "usgs.mis_conagg".into();
    refused(
        other,
        &[],
        7,
        "FQUARRY-REF-252",
        "predicate_set_digest_mismatch",
    );

    let mut other = compiled.clone();
    other.sources[0].source_id = "nobody.knows".into();
    refused(
        other,
        &[],
        7,
        "FQUARRY-REF-252",
        "source_without_registered_predicates",
    );

    // The same grants no longer cover a source whose terms are others than those captured.
    let mut other = compiled.clone();
    other.sources[0].terms_sha256 = sha256_wire_digest(b"later terms");
    refused(
        other,
        &named,
        7,
        "FQUARRY-REF-253",
        "missing_covering_source_grant",
    );

    let mut other = compiled;
    other.holdout_nodes = other.calibration_nodes.clone();
    other.calibration_nodes = vec!["pa.dep_im:2025:source_tons".into()];
    refused(
        other,
        &named,
        3,
        "FQUARRY-REF-270",
        "lineage_proof_digest_mismatch",
    );
}
