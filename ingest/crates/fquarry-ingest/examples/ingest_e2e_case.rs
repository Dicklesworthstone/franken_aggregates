#![forbid(unsafe_code)]
//! Pre-built executable runner in the isolated `ingest/` closure for `BD-019.03` E2E verification
//! and live `fquarry-verify` `ExternalBinary` rerun (`--mode adopt|ka33|mutate-manifest|verify-outputs`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_ingest::cas_adopt::AdoptedCasStore;
use fquarry_ingest::corpus::{
    CorpusCompileInput, audit_corpus_manifest, compile_corpus_manifest, non_real_source_ref,
};
use fquarry_ingest::dialect::DialectRegistryFile;
use fquarry_ingest::lineage::{SplitEvaluationPurpose, prove_lineage_split};
use fquarry_ingest::quarantine::{OLE2_BIFF8_MAGIC, QuarantineOptions, quarantine_bytes};
use fquarry_ingest::{
    FQUARRY_REF_251, FQUARRY_REF_254, FQUARRY_REF_259, FQUARRY_REF_261, FQUARRY_REF_265,
    FQUARRY_REF_267, FQUARRY_REF_270, sha256_wire_digest,
};
use fquarry_mirror::{
    AdmittedSnapshot, Digest as MirrorDigest, ExecutionPrincipal, MirrorCas, MirrorConfig,
    MirrorFailure, MirrorOutcome, MirrorReceipt, NON_WEEK1_MVC0_EXCLUDED_IDS,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::{
    ArtifactOriginWire, CORPUS_WIRE_BUDGET, CompiledSourceRef, CorpusTier, LineageEdgeWire,
    LineageRoleWire, MeasurementLineageWire, ResidualWitnessWire, decode_corpus_manifest_strict,
};
use serde::Serialize;
use serde_json::{Value, json};
use tempfile::TempDir;

const DIALECTS_TOML: &str = include_str!("../../../../registries/dialects.toml");
const SOURCES_TOML: &str = include_str!("../../../../registries/sources.toml");
const T_START: &str = "1767225600000000000";
const T_END: &str = "1893456000000000000";

#[derive(Serialize)]
struct OutputDigestWire {
    name: String,
    digest: WireDigest,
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

/// Invented permits in the BIFF8TBL test framing, sized to add up to the total Virginia prints.
fn synthetic_va_rows() -> Vec<u8> {
    let mut va_tsv = String::from("PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\n");
    for i in 1..=421 {
        va_tsv.push_str(&format!(
            "VA-{i:04}\tOperator {i}\tCrushed Stone\t163000\r\n"
        ));
    }
    va_tsv.push_str("VA-0422\tOperator 422\tCrushed Stone\t304119\r\n");
    let mut ole2 = Vec::new();
    ole2.extend_from_slice(&OLE2_BIFF8_MAGIC);
    ole2.extend_from_slice(b"BIFF8TBL");
    ole2.extend_from_slice(&(va_tsv.len() as u32).to_le_bytes());
    ole2.extend_from_slice(va_tsv.as_bytes());
    ole2
}

fn run_adopt_and_stage(out_dir: &Path) -> Result<Value, String> {
    let mirror_dir = out_dir.join("mirror_cas");
    let cas_dir = out_dir.join("cas");
    let stage_dir = out_dir.join("stage");
    let quar_dir = stage_dir.join("quarantine");
    let scratch_dir = out_dir.join("perturb_scratch");
    fs::create_dir_all(&quar_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&scratch_dir).map_err(|e| e.to_string())?;

    for sid in ["sc.scdot_qpl2", "ia.dot_t203", "atri.costs"] {
        if !NON_WEEK1_MVC0_EXCLUDED_IDS.contains(&sid) {
            return Err(format!("missing non-Week-1 source {sid} in exclusion set"));
        }
    }

    let (dialects_reg, _) =
        DialectRegistryFile::decode_strict(DIALECTS_TOML).map_err(|e| e.to_string())?;
    let mirror_cas = MirrorCas::new(&mirror_dir);
    let adopted = AdoptedCasStore::open(&cas_dir).map_err(|e| e.to_string())?;
    let principal = ExecutionPrincipal::OsUser {
        username: "fquarry-mirror-e2e".to_owned(),
    };
    let config = MirrorConfig {
        mirror_user: Some("fquarry-mirror-e2e".to_owned()),
        sec_user_agent: None,
        bls_user_agent: None,
        loopback_test_mode: true,
        timeout_ms: Some(1_000),
    };

    // Synthetic rows. PA, VA and OK are sized to add up to the totals those states print, so a
    // matching sum shows correct adding and says nothing about the publishers' files.
    let pa_bytes =
        b"ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINE_NAME,COUNTY,MINERAL,PRODUCTION_TONS,HOURS\n\
        PERMIT,PA-001,Total Recycling Corp,Fullerton Slag Bank,Lehigh,Slag,425000,14200\n\
        PERMIT,PA-002,Gettysburg Stone Co,Gettysburg Quarry,Adams,Crushed Stone,193414,9761\n\
        PERMIT,PA-003,Gettysburg Stone Co,Gettysburg Quarry North,Adams,Crushed Stone,193414,9761\n\
        PERMIT,PA-004,Keystone Aggregates,State Rest,Potter,Crushed Stone,103135375,880000\n\
        SUBTOTAL,,COUNTY_WORKSHEET_SUM,,All,All,103947203,913722\n\
        STATEWIDE_SUMMARY,,PRINTED_STATEWIDE_SUMMARY,,All,All,103945203,913722\n"
            .to_vec();
    let va_bytes = synthetic_va_rows();
    let ok_bytes = b"ROW_KIND,PERMIT_ID,OPERATOR,COUNTY,MINERAL,SOURCE_TONS\n\
        PERMIT,OK-101,Red River Quarry,Murray,Limestone,45110302\n\
        PERMIT,OK-102,Tulsa Stone Co,Tulsa,Limestone,44000000\n\
        COUNTY_MARGIN,,,Murray,Limestone,45110302\n\
        COUNTY_MARGIN,,,Tulsa,Limestone,44000000\n"
        .to_vec();
    let msha_bytes =
        b"MINE_ID|CURRENT_MINE_NAME|HOURS\r\n4100001|San Jos\xe9 Quarry|12500\r\n".to_vec();
    let atri_bytes = b"COST_CATEGORY,EDITION,USD_PER_MILE\nFuel,2025,65\n".to_vec();

    struct StagedItem<'a> {
        sid: &'a str,
        did: &'a str,
        url: &'a str,
        payload: Vec<u8>,
        terms: &'a [u8],
    }
    let items = [
        StagedItem {
            sid: "atri.costs",
            did: "atri_costs_pdf_v1",
            url: "https://truckingresearch.org/atri-research/operational-costs-of-trucking/",
            payload: atri_bytes,
            terms: b"ATRI Terms: T3 facts only, zero raw redistribution.\n",
        },
        StagedItem {
            sid: "va.dmm",
            did: "va_dmm_xls_biff8_v1",
            url: "https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls",
            payload: va_bytes,
            terms: b"VA Energy DMM public records terms snapshot.\n",
        },
        StagedItem {
            sid: "pa.dep_im",
            did: "pa_dep_im_xlsx_v1",
            url: "https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx",
            payload: pa_bytes,
            terms: b"PA DEP industrial minerals public records terms snapshot.\n",
        },
        StagedItem {
            sid: "ok.dom",
            did: "ok_dom_pdf_v1",
            url: "https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf",
            payload: ok_bytes,
            terms: b"OK DOM annual production summary terms snapshot.\n",
        },
        StagedItem {
            sid: "msha.mines",
            did: "msha_pipe_zip_v1",
            url: "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip",
            payload: msha_bytes,
            terms: b"USDOL MSHA Open Government Data T1 public domain terms.\n",
        },
    ];

    let mut staged_sources = Vec::new();
    let mut grants = Vec::new();
    let mut atri_content_sha = String::new();
    let mut perturb_summary = Value::Null;

    for StagedItem {
        sid,
        did,
        url,
        payload,
        terms,
    } in items
    {
        let (content_dig, cas_uri) = mirror_cas
            .put_bytes_verified(&payload, &principal, &config)
            .map_err(|e| e.to_string())?;
        let (terms_dig, _) = mirror_cas
            .put_bytes_verified(terms, &principal, &config)
            .map_err(|e| e.to_string())?;
        let snap = AdmittedSnapshot {
            retrieved_url: url.to_owned(),
            retrieved_utc: 1_795_996_800,
            raw_bytes: payload.len() as u64,
            content_sha256: content_dig.0,
            terms_sha256: terms_dig.0,
            cas_uri,
            canary_receipt: MirrorDigest::sha256(b"canary-ok"),
            schema_receipt: MirrorDigest::sha256(b"schema-ok"),
        };
        let receipt = MirrorReceipt {
            source_id: sid.to_owned(),
            requested_url: url.to_owned(),
            attempted_utc: 1_795_996_800,
            http_status: Some(200),
            outcome: MirrorOutcome::Live(snap),
        };
        let rec = adopted
            .adopt_from_mirror(&mirror_cas, &receipt, "2026-11-30")
            .map_err(|e| e.to_string())?;
        let read_back = adopted
            .read_verified(&rec.source_id, &rec.content_sha256, &rec.terms_sha256)
            .map_err(|e| e.to_string())?;
        if read_back != payload {
            return Err(format!("adopted read_back mismatch for {sid}"));
        }

        if sid == "atri.costs" {
            atri_content_sha = rec.content_sha256.as_str().to_owned();
            let perturb = adopted
                .run_perturb_check(&scratch_dir, &rec)
                .map_err(|e| e.to_string())?;
            if perturb.one_byte_tamper_refusal != FQUARRY_REF_267
                || perturb.missing_blob_refusal != FQUARRY_REF_267
            {
                return Err("AdoptedCasStore perturb check failed".into());
            }
            // Verify unavailable mirror receipt refuses FQUARRY-REF-267.
            let unavail = MirrorReceipt {
                outcome: MirrorOutcome::Unavailable {
                    reason: MirrorFailure::NotFound,
                },
                ..receipt
            };
            let unavail_err = adopted
                .adopt_from_mirror(&mirror_cas, &unavail, "2026-11-30")
                .unwrap_err();
            if unavail_err.code != FQUARRY_REF_267 {
                return Err("unavailable receipt did not refuse FQUARRY-REF-267".into());
            }
            perturb_summary = json!({
                "one_byte_tamper_refusal": perturb.one_byte_tamper_refusal,
                "one_byte_tamper_exit": perturb.one_byte_tamper_exit,
                "missing_blob_refusal": perturb.missing_blob_refusal,
                "missing_blob_exit": perturb.missing_blob_exit,
                "unavailable_receipt_refusal": unavail_err.code,
            });
        }

        let dialect = dialects_reg
            .require_dialect(did, sid)
            .map_err(|e| e.to_string())?;
        let qout = quarantine_bytes(sid, dialect, &read_back, &QuarantineOptions::default())
            .map_err(|e| e.to_string())?;
        let qpath = quar_dir.join(format!("{sid}.report.json"));
        fs::write(&qpath, serde_json::to_vec(&qout.report).unwrap()).map_err(|e| e.to_string())?;

        staged_sources.push(json!({
            "source_id": sid,
            "dialect_id": did,
            "vintage_tag": "2026-11-30",
            "origin": "RealPublicCapture",
            "content_sha256": rec.content_sha256,
            "terms_sha256": rec.terms_sha256,
            "quarantine_report_file": qpath.to_string_lossy(),
            "suppressed_cells_count": qout.suppressed_cells_count,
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
            "terms_sha256": rec.terms_sha256.as_str(),
        }));
    }

    let grants_path = stage_dir.join("grants.json");
    fs::write(&grants_path, serde_json::to_vec(&grants).unwrap()).map_err(|e| e.to_string())?;

    let inputs = json!({
        "schema": "fquarry.corpus-build-inputs.v1",
        "corpus_id": "mvc-0",
        "synthetic": false,
        "cas_dir": cas_dir.to_string_lossy(),
        "sources": staged_sources,
        "grants_file": grants_path.to_string_lossy(),
        "calibration_nodes": ["va.dmm:2025:source_tons"],
        "holdout_nodes": ["pa.dep_im:2025:source_tons", "ok.dom:2025:source_tons"],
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
            },
            {
                "field": "ok.dom:2025:source_tons",
                "measurement_group": "state-return-ok",
                "edges": [],
                "ancestry_complete": true
            }
        ],
        "compiled_geo_digests": []
    });
    fs::write(
        stage_dir.join("corpus_inputs.json"),
        serde_json::to_vec_pretty(&inputs).unwrap(),
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "schema": "fquarry.bd019_03.adopt.v1",
        "adopted_sources": 5,
        "atri_content_sha256": atri_content_sha,
        "cas_dir": cas_dir.to_string_lossy(),
        "stage_dir": stage_dir.to_string_lossy(),
        "perturb": perturb_summary,
    }))
}

fn run_ka33_suite() -> Result<Value, String> {
    // (1) EstimatorInput (USGS <-> MSHA) -> REF-270
    let g1 = vec![
        node("msha.hours:2025", Some("g-msha"), vec![], true),
        node(
            "usgs.agg_ts:2025",
            Some("g-usgs"),
            vec![("msha.hours:2025", LineageRoleWire::EstimatorInput)],
            true,
        ),
    ];
    let e1 = prove_lineage_split(
        "ka-agg-33-1",
        &g1,
        &["msha.hours:2025".into()],
        &["usgs.agg_ts:2025".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err();
    if e1.code != FQUARRY_REF_270 {
        return Err("KA-AGG-33 (1) failed".into());
    }

    // (2) CommonPhysicalDriver: refuses without contract, passes with contract
    let g2 = vec![
        node("q.belt", Some("g-b"), vec![], true),
        node(
            "q.truck",
            Some("g-t"),
            vec![("q.belt", LineageRoleWire::CommonPhysicalDriver)],
            true,
        ),
    ];
    if prove_lineage_split(
        "ka-agg-33-2-no",
        &g2,
        &["q.belt".into()],
        &["q.truck".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err()
    .code
        != FQUARRY_REF_270
    {
        return Err("KA-AGG-33 (2) refusal failed".into());
    }
    let p2 = prove_lineage_split(
        "ka-agg-33-2-ok",
        &g2,
        &["q.belt".into()],
        &["q.truck".into()],
        &SplitEvaluationPurpose::CommonPhysicalDriverContract {
            contract_id: "same-site".into(),
        },
    )
    .map_err(|e| e.to_string())?;

    // (3) ExactArithmeticDependency -> REF-270
    let g3 = vec![
        node("a.rep", Some("g-a"), vec![], true),
        node(
            "b.rep",
            Some("g-b"),
            vec![("a.rep", LineageRoleWire::ExactArithmeticDependency)],
            true,
        ),
    ];
    if prove_lineage_split(
        "ka-agg-33-3",
        &g3,
        &["a.rep".into()],
        &["b.rep".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err()
    .code
        != FQUARRY_REF_270
    {
        return Err("KA-AGG-33 (3) failed".into());
    }

    // (4) MetadataOnly -> pass
    let g4 = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node(
            "pa.dep_im:2025",
            Some("g-pa"),
            vec![("va.dmm:2025", LineageRoleWire::MetadataOnly)],
            true,
        ),
    ];
    let p4 = prove_lineage_split(
        "ka-agg-33-4",
        &g4,
        &["va.dmm:2025".into()],
        &["pa.dep_im:2025".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .map_err(|e| e.to_string())?;

    // (5) WitnessedResidual Y = X + Z + planted dummy-Z refusal
    let mut y = node(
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
    y.residual_witness = Some(ResidualWitnessWire {
        witness_id: "wit-y-minus-x-eq-z".into(),
        observed_component_node: "state.x_observed".into(),
        independent_residual_node: "state.z_residual".into(),
        total_node: "state.y_total".into(),
        subtraction_witness_digest: sha256_wire_digest(b"sub-witness"),
        residual_independence_digest: sha256_wire_digest(b"indep-witness"),
    });
    let g5 = vec![
        node("state.x_observed", Some("g-x"), vec![], true),
        node("state.z_residual", Some("g-z"), vec![], true),
        y,
    ];
    let p5 = prove_lineage_split(
        "ka-agg-33-5",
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
    .map_err(|e| e.to_string())?;
    if p5.residual_score.as_ref().map(|s| s.residual_error_bps) != Some(2000) {
        return Err("KA-AGG-33 (5) bps mismatch".into());
    }

    // (6) SharedSamplingUnit unblocked (incl. 2-hop derived wrap!) -> REF-270; group-blocked -> pass
    let g6_2hop = vec![
        node(
            "g.q1",
            Some("site-g"),
            vec![("g.q2", LineageRoleWire::SharedSamplingUnit)],
            true,
        ),
        node("g.q2", Some("site-g"), vec![], true),
        node(
            "d.q1",
            None,
            vec![("g.q1", LineageRoleWire::ExactArithmeticDependency)],
            true,
        ),
        node(
            "d.q2",
            None,
            vec![("g.q2", LineageRoleWire::ExactArithmeticDependency)],
            true,
        ),
    ];
    if prove_lineage_split(
        "ka-agg-33-6-2hop",
        &g6_2hop,
        &["d.q1".into()],
        &["d.q2".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err()
    .code
        != FQUARRY_REF_270
    {
        return Err("KA-AGG-33 (6) 2-hop refusal failed".into());
    }

    // (7) SharedMeasurementError: independent -> REF-270, covariance carried -> pass
    let g7 = vec![
        node(
            "s.scale",
            Some("scale-1"),
            vec![("t.scale", LineageRoleWire::SharedMeasurementError)],
            true,
        ),
        node(
            "t.scale",
            Some("scale-1"),
            vec![("s.scale", LineageRoleWire::SharedMeasurementError)],
            true,
        ),
    ];
    if prove_lineage_split(
        "ka-agg-33-7-indep",
        &g7,
        &["s.scale".into()],
        &["t.scale".into()],
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err()
    .code
        != FQUARRY_REF_270
    {
        return Err("KA-AGG-33 (7) refusal failed".into());
    }
    let p7 = prove_lineage_split(
        "ka-agg-33-7-cov",
        &g7,
        &["s.scale".into()],
        &["t.scale".into()],
        &SplitEvaluationPurpose::SharedErrorCovarianceCarried {
            covariance_carried: true,
        },
    )
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "schema": "fquarry.bd019_03.ka33_suite.v1",
        "dispositions_verified": 7,
        "two_hop_closure_verified": true,
        "proof_2": p2.proof_digest,
        "proof_4": p4.proof_digest,
        "proof_5": p5.proof_digest,
        "proof_7": p7.proof_digest,
    }))
}

fn mutate_manifest(base_path: &Path, kind: &str, out_path: &Path) -> Result<Value, String> {
    let raw = fs::read(base_path).map_err(|e| e.to_string())?;
    let mut m = decode_corpus_manifest_strict(&raw).map_err(|e| e.to_string())?;
    match kind {
        "unknown-ancestry" => {
            m.lineage_graph.push(MeasurementLineageWire {
                field: "usgs.mis_q3_untraced".to_owned(),
                measurement_group: Some("g-q3".to_owned()),
                edges: Vec::new(),
                residual_witness: None,
                ancestry_complete: false,
            });
            m.holdout_nodes.push("usgs.mis_q3_untraced".to_owned());
        }
        "synthetic" => {
            m.synthetic = true;
            m.sources.push(non_real_source_ref(
                "analog.limestone.01",
                ArtifactOriginWire::RealEntityAnalog,
                sha256_wire_digest(b"analog-limestone-01"),
            ));
        }
        other => return Err(format!("unknown mutation kind `{other}`")),
    }
    m.manifest_sha256 = m.compute_manifest_digest().map_err(|e| e.to_string())?;
    let wire = m.to_canonical_jcs_bytes().map_err(|e| e.to_string())?;
    fs::write(out_path, &wire).map_err(|e| e.to_string())?;
    Ok(json!({
        "schema": "fquarry.bd019_03.mutated_manifest.v1",
        "kind": kind,
        "out_path": out_path.to_string_lossy(),
        "manifest_sha256": m.manifest_sha256,
    }))
}

fn run_verify_outputs() -> Result<Vec<OutputDigestWire>, String> {
    let (reg, dialects_digest) =
        DialectRegistryFile::decode_strict(DIALECTS_TOML).map_err(|e| e.to_string())?;
    let sources_doc: toml::Value = toml::from_str(SOURCES_TOML).map_err(|e| e.to_string())?;
    let mut non_banned_checked = 0usize;
    for row in sources_doc["sources"].as_array().ok_or("sources array")? {
        if row["licence"]["tier"].as_str() == Some("T4Banned") {
            continue;
        }
        let sid = row["source_id"].as_str().ok_or("source_id")?;
        let did = row["dialect_id"].as_str().ok_or("dialect_id")?;
        reg.require_dialect(did, sid).map_err(|e| e.to_string())?;
        non_banned_checked += 1;
    }

    // Raw 512-byte OLE2 negative (REF-261), default PII negative (REF-265), zero-coerced decimal negative (REF-254).
    let va = reg
        .require_dialect("va_dmm_xls_biff8_v1", "va.dmm")
        .unwrap();
    let mut raw_ole2 = vec![0u8; 512];
    raw_ole2[..8].copy_from_slice(&OLE2_BIFF8_MAGIC);
    let e_ole2 =
        quarantine_bytes("va.dmm", va, &raw_ole2, &QuarantineOptions::default()).unwrap_err();
    if e_ole2.code != FQUARRY_REF_261 {
        return Err("raw OLE2 did not refuse 261".into());
    }
    let fmcsa = reg
        .require_dialect("fmcsa_census_csv_v1", "fmcsa.census")
        .unwrap();
    let e_pii = quarantine_bytes(
        "fmcsa.census",
        fmcsa,
        b"DOT_NUMBER,LEGAL_NAME,TELEPHONE\n1,Call 555-867-5309,555-867-5309\n",
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    if e_pii.code != FQUARRY_REF_265 {
        return Err("default PII scan did not refuse 265".into());
    }
    let usgs = reg
        .require_dialect("usgs_agg_ts_xlsx_v1", "usgs.agg_ts")
        .unwrap();
    let e_zero = quarantine_bytes(
        "usgs.agg_ts",
        usgs,
        b"STATE,SUPPRESSED_FLAG,TONS\nAK,W,0.00\n",
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    if e_zero.code != FQUARRY_REF_254 {
        return Err("0.00 suppression did not refuse 254".into());
    }

    let tmp = TempDir::new().map_err(|e| e.to_string())?;
    let adopt_val = run_adopt_and_stage(tmp.path())?;
    let ka33_val = run_ka33_suite()?;

    // Verify compile + audit + T4Banned + empty sources + missing lineage_proof negatives.
    let g_clean = vec![
        node("va.dmm:2025", Some("g-va"), vec![], true),
        node("pa.dep_im:2025", Some("g-pa"), vec![], true),
    ];
    let ok_src = CompiledSourceRef {
        source_id: "va.dmm".into(),
        dialect_id: "va_dmm_xls_biff8_v1".into(),
        vintage_tag: "2026-11-30".into(),
        licence_tier: "T3".into(),
        origin: ArtifactOriginWire::RealPublicCapture,
        content_sha256: sha256_wire_digest(b"va-obj"),
        terms_sha256: sha256_wire_digest(b"va-terms"),
        quarantine_sha256: sha256_wire_digest(b"va-quar"),
        unit_native: "source_ton_unverified".into(),
        suppressed_cells_count: 0,
        zero_coerced_suppressions: 0,
        week1_roster_member: true,
    };
    let (mut manifest, _) = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "mvc-0".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: vec![ok_src.clone()],
        licence_manifest_sha256: sha256_wire_digest(b"s"),
        grants_digest: sha256_wire_digest(b"g"),
        notice_bundle_sha256: sha256_wire_digest(b"n"),
        predicate_set_digest: sha256_wire_digest(b"p"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into()],
        lineage_graph: g_clean.clone(),
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .map_err(|e| e.to_string())?;
    let audit = audit_corpus_manifest(
        &manifest,
        true,
        true,
        true,
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .map_err(|e| e.to_string())?;

    let mut t4_src = ok_src;
    t4_src.licence_tier = "T4Banned".into();
    let e_t4 = compile_corpus_manifest(CorpusCompileInput {
        corpus_id: "t4".into(),
        tier: CorpusTier::Mvc0,
        synthetic: false,
        real_only: true,
        sources: vec![t4_src],
        licence_manifest_sha256: sha256_wire_digest(b"s"),
        grants_digest: sha256_wire_digest(b"g"),
        notice_bundle_sha256: sha256_wire_digest(b"n"),
        predicate_set_digest: sha256_wire_digest(b"p"),
        calibration_nodes: vec!["va.dmm:2025".into()],
        holdout_nodes: vec!["pa.dep_im:2025".into()],
        lineage_graph: g_clean,
        evaluation_purpose: SplitEvaluationPurpose::IndependentPhysicalValidation,
        compiled_geo_digests: vec![],
    })
    .unwrap_err();
    if e_t4.code != FQUARRY_REF_251 {
        return Err("T4Banned corpus compile did not refuse 251".into());
    }
    manifest.synthetic = true;
    manifest.manifest_sha256 = manifest.compute_manifest_digest().unwrap();
    let e_synth = audit_corpus_manifest(
        &manifest,
        true,
        false,
        false,
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
    )
    .unwrap_err();
    if e_synth.code != FQUARRY_REF_259 {
        return Err("synthetic corpus audit did not refuse 259".into());
    }

    let d1_payload = json!({
        "dialects_digest": dialects_digest,
        "non_banned_sources_resolved": non_banned_checked,
        "atri_content_sha256": adopt_val["atri_content_sha256"],
        "perturb": adopt_val["perturb"],
        "negatives": [e_ole2.code, e_pii.code, e_zero.code],
    });
    let d1_bytes = to_jcs_bytes(&d1_payload, CORPUS_WIRE_BUDGET).map_err(|e| e.to_string())?;
    let d2_payload = json!({
        "ka33": ka33_val,
        "audit_manifest_sha256": audit.manifest_sha256,
        "negatives": [e_t4.code, e_synth.code],
    });
    let d2_bytes = to_jcs_bytes(&d2_payload, CORPUS_WIRE_BUDGET).map_err(|e| e.to_string())?;

    Ok(vec![
        OutputDigestWire {
            name: "bd019_03:dialect_quarantine_and_cas".to_owned(),
            digest: sha256_wire_digest(&d1_bytes),
        },
        OutputDigestWire {
            name: "bd019_03:ka_agg_33_and_corpus".to_owned(),
            digest: sha256_wire_digest(&d2_bytes),
        },
    ])
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut mode = String::new();
    let mut out_dir: Option<PathBuf> = None;
    let mut base_path: Option<PathBuf> = None;
    let mut kind = String::new();
    let mut out_file: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" if i + 1 < args.len() => {
                mode = args[i + 1].clone();
                i += 2;
            }
            "--out-dir" if i + 1 < args.len() => {
                out_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--base" if i + 1 < args.len() => {
                base_path = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--kind" if i + 1 < args.len() => {
                kind = args[i + 1].clone();
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_file = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            _ => i += 1,
        }
    }

    match mode.as_str() {
        "adopt" => {
            let Some(dir) = out_dir else {
                eprintln!("--mode adopt requires --out-dir DIR");
                return ExitCode::from(2);
            };
            match run_adopt_and_stage(&dir) {
                Ok(v) => {
                    println!("{}", serde_json::to_string(&v).unwrap());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("adopt failed: {e}");
                    ExitCode::from(8)
                }
            }
        }
        "ka33" => match run_ka33_suite() {
            Ok(v) => {
                println!("{}", serde_json::to_string(&v).unwrap());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ka33 failed: {e}");
                ExitCode::from(8)
            }
        },
        "mutate-manifest" => {
            let (Some(base), Some(out)) = (base_path, out_file) else {
                eprintln!("--mode mutate-manifest requires --base FILE --kind KIND --out FILE");
                return ExitCode::from(2);
            };
            match mutate_manifest(&base, &kind, &out) {
                Ok(v) => {
                    println!("{}", serde_json::to_string(&v).unwrap());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("mutate-manifest failed: {e}");
                    ExitCode::from(8)
                }
            }
        }
        "verify-outputs" => match run_verify_outputs() {
            Ok(v) => {
                println!("{}", serde_json::to_string(&v).unwrap());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("verify-outputs failed: {e}");
                ExitCode::from(8)
            }
        },
        other => {
            eprintln!("unsupported --mode `{other}`");
            ExitCode::from(2)
        }
    }
}
