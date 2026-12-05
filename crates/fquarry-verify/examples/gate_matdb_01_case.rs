#![forbid(unsafe_code)]
//! Read-only `GATE-MATDB-01` step runner helper for `tests/e2e/bd-021.08.sh` (`BD-021.08 / fq-cqi`).
//!
//! Keeps `fquarry-verify` strictly on its registered CLI verbs while letting the logged E2E
//! script execute the frozen disk fixtures, positive dual-pack build & `MATDB-02` readbacks,
//! all 5 negatives (`MATDB-N1..N5`), the date-moving `MATDB-I1` integrity control, all 7
//! mutated controls (`M01..M07`), and the registered offline `rerun_gate_matdb_01_v1` entry point
//! with real canonical JCS digests (zero post-hoc stdout self-echoing).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::matdb::{
    FQUARRY_REF_204, FQUARRY_REF_210, FQUARRY_REF_872, FQUARRY_REF_873, FROZEN_MATDB_FIXTURE_FILES,
    GATE_MATDB_01_ID, GATE_MATDB_01_M0_CUT, GATE_MATDB_01_MUTATED_CONTROL_IDS,
    GATE_MATDB_01_ROSTER_ID, MatdbAnswerClass, ReadbackMode, SourceProfile,
    build_m0_positive_dual_pack_from_records, canonicalize_selector_index,
    classify_manifest_header_and_profiles, cut_bound_digest, gate_matdb_01_expected_outputs,
    gate_matdb_01_pinned_inputs, load_matdb_fixtures_from_dir, readback_and_verify,
    rerun_gate_matdb_01_v1, run_mutated_control_on, verify_constitutive_pack_bytes,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_matdb_01_case --fixtures <dir> [--cut <cut>] <meta | positive | negatives | integrity | control <M01..M07> | rerun>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_MATDB_01_M0_CUT.to_string();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--fixtures" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                fixtures_dir = Some(PathBuf::from(v));
                i += 2;
            }
            "--cut" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                cut = v.clone();
                i += 2;
            }
            _ => break,
        }
    }
    let Some(dir) = fixtures_dir else {
        return usage();
    };
    let Some(cmd) = args.get(i).map(String::as_str) else {
        return usage();
    };

    match cmd {
        "meta" => {
            let (_mat_recs, mat_disk_digest, _const_recs, const_disk_digest) =
                match load_matdb_fixtures_from_dir(&dir) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(8);
                    }
                };
            let pinned_inputs = gate_matdb_01_pinned_inputs();
            let expected_outputs = match gate_matdb_01_expected_outputs(&cut) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("failed to compute expected outputs: {e:?}");
                    return ExitCode::from(8);
                }
            };
            let disk_digests = [&mat_disk_digest, &const_disk_digest];
            let mut disk_matches_embedded = true;
            let mut fixture_files = Vec::new();
            for (idx, &(id, file_name, embedded_raw)) in
                FROZEN_MATDB_FIXTURE_FILES.iter().enumerate()
            {
                let disk_d = disk_digests[idx];
                let embedded_d = blake3_wire_digest(embedded_raw.as_bytes());
                if disk_d != &embedded_d {
                    disk_matches_embedded = false;
                }
                fixture_files.push(serde_json::json!({
                    "id": id,
                    "file": file_name,
                    "disk_digest": disk_d.as_str(),
                    "embedded_digest": embedded_d.as_str(),
                }));
            }
            // BLAKE3 over the RFC 8785 JCS bytes of each list, so a step log can record them
            // from this output instead of a script re-deriving them.
            let (Ok(inputs_jcs), Ok(outputs_jcs)) = (
                to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET),
                to_jcs_bytes(&expected_outputs, VERIFY_BUDGET),
            ) else {
                eprintln!("failed to canonicalize pinned inputs or expected outputs");
                return ExitCode::from(8);
            };
            let out = serde_json::json!({
                "gate_id": GATE_MATDB_01_ID,
                "roster_id": GATE_MATDB_01_ROSTER_ID,
                "cut": cut,
                "mutated_control_ids": GATE_MATDB_01_MUTATED_CONTROL_IDS,
                "disk_matches_embedded": disk_matches_embedded,
                "fixture_files": fixture_files,
                "pinned_inputs": pinned_inputs,
                "pinned_inputs_digest": blake3_wire_digest(&inputs_jcs).as_str(),
                "expected_outputs": expected_outputs,
                "expected_outputs_digest": blake3_wire_digest(&outputs_jcs).as_str(),
            });
            println!("{out}");
            if disk_matches_embedded {
                ExitCode::from(0)
            } else {
                ExitCode::from(8)
            }
        }
        "positive" => {
            let (mat_recs, mat_d, const_recs, const_d) = match load_matdb_fixtures_from_dir(&dir) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(8);
                }
            };
            let (manifest, index, pack, const_bytes, records) =
                match build_m0_positive_dual_pack_from_records(&mat_recs, &const_recs) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(e.exit_code);
                    }
                };
            if let Err(e) = verify_constitutive_pack_bytes(&manifest, &const_bytes) {
                eprintln!("{e}");
                return ExitCode::from(e.exit_code);
            }
            let r_brsqc = match readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &records[0].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code);
                }
            };
            let r_crsqc = match readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &records[1].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code);
                }
            };
            let r_cote_raw = match readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &records[2].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(e.exit_code);
                }
            };
            let const_pack_d = blake3_wire_digest(&const_bytes);
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&(&mat_d, &const_d), VERIFY_BUDGET).expect("jcs inputs"),
            );
            let mut output_digests = BTreeMap::new();
            output_digests.insert(
                "case:matdb-01-manifest",
                cut_bound_digest(
                    &cut,
                    &(&manifest, &index.selector_index_digest, &const_pack_d),
                )
                .expect("digest")
                .as_str()
                .to_owned(),
            );
            output_digests.insert(
                "case:matdb-02-brsqc",
                cut_bound_digest(&cut, &r_brsqc)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-02-crsqc",
                cut_bound_digest(&cut, &r_crsqc)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-n4-cote-raw-positive",
                cut_bound_digest(&cut, &r_cote_raw)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            let out = serde_json::json!({
                "case_id": "MATDB-01+MATDB-02+COTE-RAW",
                "cut": cut,
                "synthetic": manifest.synthetic,
                "dual_build_execution_mode": manifest.dual_build_execution_mode,
                "compiler_semantics_version": manifest.compiler_semantics_version,
                "inputs_digest": inputs_digest.as_str(),
                "manifest_digest": manifest.digest().as_str(),
                "output_digests": output_digests,
                "brsqc_value_raw": r_brsqc.value_raw,
                "brsqc_project_flag": r_brsqc.project_flag,
                "crsqc_value_raw": r_crsqc.value_raw,
                "crsqc_project_flag": r_crsqc.project_flag,
                "cote_raw_value": r_cote_raw.value_raw,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "negatives" => {
            let (mat_recs, mat_d, const_recs, const_d) = match load_matdb_fixtures_from_dir(&dir) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(8);
                }
            };
            let (manifest, index, pack, _const_bytes, records) =
                match build_m0_positive_dual_pack_from_records(&mat_recs, &const_recs) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(8);
                    }
                };
            let mut n1_refusals = Vec::with_capacity(9);
            for ver in 2..=9u32 {
                let hdr = format!("frankensim.matdb-manifest.v{ver}");
                let Err(e) = classify_manifest_header_and_profiles(
                    &hdr,
                    &[SourceProfile::ConstitutiveV1],
                    "permitted",
                ) else {
                    eprintln!("MATDB-N1 ({hdr}) unexpectedly succeeded");
                    return ExitCode::from(8);
                };
                if e.code != FQUARRY_REF_873 || e.exit_code != 3 {
                    eprintln!("MATDB-N1 ({hdr}) unexpected refusal: {e}");
                    return ExitCode::from(8);
                }
                n1_refusals.push(e);
            }
            let Err(n1_mixed) = classify_manifest_header_and_profiles(
                "frankensim.matdb-manifest.v3",
                &[SourceProfile::MaterialTsvV1, SourceProfile::ConstitutiveV1],
                "permitted",
            ) else {
                eprintln!("MATDB-N1 mixed unexpectedly succeeded");
                return ExitCode::from(8);
            };
            if n1_mixed.code != FQUARRY_REF_873 || n1_mixed.exit_code != 3 {
                eprintln!("MATDB-N1 mixed unexpected refusal: {n1_mixed}");
                return ExitCode::from(8);
            }
            n1_refusals.push(n1_mixed);

            let mut wrong_prog = records[0].identity.clone();
            wrong_prog.agency_catalog_program = "UNREGISTERED_PROG".into();
            let Err(n2) = readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &wrong_prog,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) else {
                eprintln!("MATDB-N2 unexpectedly succeeded");
                return ExitCode::from(8);
            };
            let mut missing_sel = records[0].identity.clone();
            missing_sel.agency_catalog_program.clear();
            let Err(n3) = readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &missing_sel,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) else {
                eprintln!("MATDB-N3 unexpectedly succeeded");
                return ExitCode::from(8);
            };
            let Err(n4) = readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &records[2].identity,
                ReadbackMode::NumericInterpretation,
                MatdbAnswerClass::Estimated,
            ) else {
                eprintln!("MATDB-N4 unexpectedly succeeded");
                return ExitCode::from(8);
            };
            let Err(n5) = readback_and_verify(
                &manifest,
                &index,
                &pack,
                &records,
                &records[0].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Validated,
            ) else {
                eprintln!("MATDB-N5 unexpectedly succeeded");
                return ExitCode::from(8);
            };
            if n2.code != FQUARRY_REF_872
                || n2.exit_code != 3
                || n3.code != FQUARRY_REF_872
                || n3.exit_code != 3
                || n4.code != FQUARRY_REF_204
                || n4.exit_code != 3
                || n5.code != FQUARRY_REF_210
                || n5.exit_code != 3
            {
                eprintln!("unexpected refusal code/exit in N2..N5");
                return ExitCode::from(8);
            }
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&(&mat_d, &const_d, "N1..N5"), VERIFY_BUDGET).expect("jcs"),
            );
            let mut output_digests = BTreeMap::new();
            output_digests.insert(
                "case:matdb-n1",
                cut_bound_digest(&cut, &n1_refusals)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-n2",
                cut_bound_digest(&cut, &n2)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-n3",
                cut_bound_digest(&cut, &n3)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-n4",
                cut_bound_digest(&cut, &n4)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            output_digests.insert(
                "case:matdb-n5",
                cut_bound_digest(&cut, &n5)
                    .expect("digest")
                    .as_str()
                    .to_owned(),
            );
            let out = serde_json::json!({
                "case_id": "MATDB-N1..N5",
                "cut": cut,
                "synthetic": true,
                "negatives_checked": 5,
                "n1_subcases_checked": n1_refusals.len(),
                "inputs_digest": inputs_digest.as_str(),
                "output_digests": output_digests,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "integrity" => {
            let (mat_recs, _mat_d, const_recs, _const_d) = match load_matdb_fixtures_from_dir(&dir)
            {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(8);
                }
            };
            let (manifest, index, pack, _const_bytes, records) =
                match build_m0_positive_dual_pack_from_records(&mat_recs, &const_recs) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(8);
                    }
                };
            let mut swapped = index.entries.clone();
            let idx_b = swapped
                .iter()
                .position(|e| e.identity == records[0].identity)
                .expect("BRSQC entry");
            let idx_c = swapped
                .iter()
                .position(|e| e.identity == records[1].identity)
                .expect("CRSQC entry");
            let tmp = swapped[idx_b].claim_id.clone();
            swapped[idx_b].claim_id = swapped[idx_c].claim_id.clone();
            swapped[idx_c].claim_id = tmp;
            let swapped_idx = canonicalize_selector_index(&swapped).expect("swapped index");
            let mut swapped_manifest = manifest.clone();
            swapped_manifest.selector_index_digest = swapped_idx.selector_index_digest.clone();
            swapped_manifest.usage_receipt_blake3 = swapped_manifest.compute_usage_receipt_blake3();
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&(&swapped_manifest, &swapped_idx), VERIFY_BUDGET).expect("jcs I1"),
            );
            let Err(i1) = readback_and_verify(
                &swapped_manifest,
                &swapped_idx,
                &pack,
                &records,
                &records[0].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            ) else {
                eprintln!("MATDB-I1 unexpectedly succeeded");
                return ExitCode::from(8);
            };
            if i1.code != FQUARRY_REF_872 || i1.exit_code != 3 || !i1.date_moving_integrity_failure
            {
                eprintln!("MATDB-I1 unexpected refusal: {i1}");
                return ExitCode::from(8);
            }
            let out_d = cut_bound_digest(&cut, &i1).expect("digest");
            let out = serde_json::json!({
                "case_id": "MATDB-I1",
                "cut": cut,
                "synthetic": true,
                "refusal_code": i1.code,
                "exit_code": i1.exit_code,
                "date_moving_integrity_failure": i1.date_moving_integrity_failure,
                "reason": i1.reason,
                "inputs_digest": inputs_digest.as_str(),
                "output_digest": out_d.as_str(),
            });
            println!("{out}");
            ExitCode::from(i1.exit_code)
        }
        "control" => {
            let Some(ctrl_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            let (mat_recs, _mat_d, const_recs, _const_d) = match load_matdb_fixtures_from_dir(&dir)
            {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::from(8);
                }
            };
            let (manifest, index, pack, const_bytes, records) =
                match build_m0_positive_dual_pack_from_records(&mat_recs, &const_recs) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::from(8);
                    }
                };
            match run_mutated_control_on(&manifest, &index, &pack, &const_bytes, &records, ctrl_id)
            {
                Ok(report) => {
                    let out_digest = cut_bound_digest(&cut, &report).expect("digest");
                    let out = serde_json::json!({
                        "control_id": report.control_id,
                        "cut": cut,
                        "synthetic": report.synthetic,
                        "expected_refusal_code": report.expected_refusal_code,
                        "expected_exit_code": report.expected_exit_code,
                        "observed_refusal_code": report.observed_refusal_code,
                        "observed_exit_code": report.observed_exit_code,
                        "observed_reason": report.observed_reason,
                        "passed_as_expected": report.passed_as_expected,
                        "inputs_digest": report.inputs_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                    });
                    println!("{out}");
                    if report.passed_as_expected {
                        ExitCode::from(0)
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(8)
                }
            }
        }
        "rerun" => {
            let inputs = gate_matdb_01_pinned_inputs();
            let argv = vec![
                "--mode".into(),
                "gate-matdb-01-m0-v1".into(),
                "--cut".into(),
                cut,
            ];
            match rerun_gate_matdb_01_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_MATDB_01_ID,
                        "synthetic": true,
                        "output_count": outputs.len(),
                        "outputs_digest": digest.as_str(),
                        "outputs": outputs,
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err:?}");
                    ExitCode::from(8)
                }
            }
        }
        _ => usage(),
    }
}
