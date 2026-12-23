#![forbid(unsafe_code)]
//! Prebuilt deterministic `BD-054` (`INT-SLICE-001..005`) verifier entrypoint and signed
//! `VerifyBundle` emitter (`fq-82q`).
//!
//! Supports two modes:
//! 1. `--mode int-slices-m0-v1 --cut <CUT> --store <DIR> --receipt <SHA256>` — read-only
//!    deterministic `ExternalBinary` entrypoint invoked directly by `fquarry-verify bundle
//!    --trust` in a scrubbed `env -i` subprocess. Executes all five real M0 vertical slices
//!    (`run_all_m0_slices`), the first of them on the captured record named by `--store` and
//!    `--receipt`, plus every live negative control (`M0_SLICE_NEGATIVE_CONTROLS`), and prints
//!    canonical JCS `Vec<OutputDigestDto>` JSON to stdout.
//! 2. `emit-bundles --out-dir <DIR> --trust-out <FILE> --host <HOST> --case-bin <BIN>
//!    --verify-bin <BIN> --store <DIR> --receipt <SHA256> [--two-user]` — hashes real binaries
//!    on disk, computes canonical
//!    expected outputs, and emits Ed25519-signed `positive.json` + 5 mutated `VerifyBundle`
//!    files (`omit`, `reorder`, `duplicate`, `altered_expected`, `poisoned_input`) and
//!    verifier `trust_root.json` for live `fquarry-verify bundle --trust`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::Serialize;
use serde_json::{Value, json};
use xtask::canonical::Digest;
use xtask::slices::{
    CapturedRecord, M0_SLICE_NEGATIVE_CONTROLS, run_all_m0_slices, run_int_slice_001,
    run_slice_negative_control,
};

const GATE_SLICE_M0_ID: &str = "INT-SLICE-M0";
const INT_SLICES_M0_CUT: &str = "cut.bd054.int-slices.m0";
const INT_SLICES_ROSTER_ID: &str = "bd-054.verify-bundle.v1";
const CODEC_VERSION: &str = "rfc8785-jcs-v1";
const BUDGET: DecodeBudget = DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);

const DOMAIN_STEPS: [(&str, &str); 6] = [
    ("run-int-slice-001", "Replay"),
    ("run-int-slice-002", "Replay"),
    ("run-int-slice-003", "Replay"),
    ("run-int-slice-004", "Replay"),
    ("run-int-slice-005", "Replay"),
    ("negative-controls", "Replay"),
];

#[derive(Clone, Debug, Serialize)]
struct OutputDigestDto {
    name: String,
    digest: String,
}

#[derive(Clone, Debug, Serialize)]
struct NegativeControlOutcomeDto {
    name: String,
    refusal_code: String,
    exit_code: u8,
    failing_link: String,
    completed_links: Vec<String>,
}

fn jcs_digest<T: Serialize>(v: &T) -> Result<String, String> {
    let bytes = to_jcs_bytes(v, BUDGET).map_err(|e| format!("jcs encode failed: {}", e.message))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hash_file_on_disk(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("unable to read `{}`: {e}", path.display()))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn build_digest_from_binary(path: &Path) -> Result<Digest, String> {
    let bytes = fs::read(path).map_err(|e| format!("unable to read `{}`: {e}", path.display()))?;
    Ok(Digest::of_domain_bytes(
        "fquarry.bd054.int_slices_case.exe",
        &bytes,
    ))
}

fn captured_record(store: &str, receipt: &str) -> Result<CapturedRecord, String> {
    Ok(CapturedRecord {
        store: PathBuf::from(store),
        receipt: WireDigest::parse_hex(receipt).map_err(|e| e.message)?,
    })
}

fn compute_slice_outputs(
    cut: &str,
    exe_path: &Path,
    captured: &CapturedRecord,
) -> Result<Vec<OutputDigestDto>, String> {
    if cut != INT_SLICES_M0_CUT {
        return Err(format!(
            "unsupported cut `{cut}` (expected `{INT_SLICES_M0_CUT}`)"
        ));
    }
    let build_digest = build_digest_from_binary(exe_path)?;
    let summary = run_all_m0_slices(build_digest, Some(captured));
    if !summary.all_passed {
        let failed: Vec<String> = summary
            .slices
            .iter()
            .filter(|s| s.disposition != "PassSelfVerified" || !s.negative_controls_passed)
            .map(|s| {
                format!(
                    "{}(disposition={}, first_failing_link={:?})",
                    s.slice_id, s.disposition, s.first_failing_link
                )
            })
            .collect();
        return Err(format!(
            "one or more M0 slices failed: {}",
            failed.join(", ")
        ));
    }
    if summary.slices.len() != 5 {
        return Err(format!(
            "expected 5 M0 slices, got {}",
            summary.slices.len()
        ));
    }

    let mut neg_outcomes = Vec::with_capacity(M0_SLICE_NEGATIVE_CONTROLS.len());
    for &name in M0_SLICE_NEGATIVE_CONTROLS {
        match run_slice_negative_control(name) {
            Err(refusal) => {
                neg_outcomes.push(NegativeControlOutcomeDto {
                    name: name.to_owned(),
                    refusal_code: refusal.refusal_code,
                    exit_code: refusal.exit_code,
                    failing_link: refusal.failing_link,
                    completed_links: refusal.completed_links,
                });
            }
            Ok(()) => {
                return Err(format!(
                    "negative control `{name}` unexpectedly passed without refusal"
                ));
            }
        }
    }

    let mut outputs = Vec::with_capacity(7);
    for slice in &summary.slices {
        outputs.push(OutputDigestDto {
            name: slice.slice_id.to_ascii_lowercase().replace('-', "_"),
            digest: slice.output_digest.to_hex(),
        });
    }
    outputs.push(OutputDigestDto {
        name: "negative_controls".to_owned(),
        digest: jcs_digest(&neg_outcomes)?,
    });
    outputs.push(OutputDigestDto {
        name: "slices_summary".to_owned(),
        digest: jcs_digest(&summary)?,
    });
    Ok(outputs)
}

fn signed_json_preimage(
    domain_tag: &[u8],
    schema: &str,
    purpose: &str,
    body: &Value,
) -> Result<Vec<u8>, String> {
    let payload = json!({
        "codec": CODEC_VERSION,
        "schema": schema,
        "purpose": purpose,
        "body": body,
    });
    let jcs = to_jcs_bytes(&payload, BUDGET).map_err(|e| e.message)?;
    let mut out = Vec::with_capacity(8 + domain_tag.len() + jcs.len());
    out.extend_from_slice(&(domain_tag.len() as u64).to_be_bytes());
    out.extend_from_slice(domain_tag);
    out.extend_from_slice(&jcs);
    Ok(out)
}

fn emit_signed_bundles(
    out_dir: &Path,
    trust_out: &Path,
    actual_host: &str,
    case_bin: &Path,
    verify_bin: &Path,
    captured: &CapturedRecord,
    two_user: bool,
) -> Result<Value, String> {
    let prod_sk = SigningKey::from_bytes(&[0x64u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x75u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let case_bin_canon = fs::canonicalize(case_bin)
        .map_err(|e| format!("canonicalize case_bin `{}`: {e}", case_bin.display()))?;
    let case_bin_digest = hash_file_on_disk(&case_bin_canon)?;
    let verify_bin_digest = hash_file_on_disk(verify_bin)?;
    let expected_outputs = compute_slice_outputs(INT_SLICES_M0_CUT, &case_bin_canon, captured)?;
    let store = captured
        .store
        .to_str()
        .ok_or("the store's path is not UTF-8")?;
    let expected_outputs_val =
        serde_json::to_value(&expected_outputs).map_err(|e| e.to_string())?;

    let bundle_roster = json!({
        "schema": "fquarry.step_roster.v1",
        "roster_id": INT_SLICES_ROSTER_ID,
        "steps": DOMAIN_STEPS.iter().map(|(s, _)| json!({
            "step": s,
            "world": "Replay",
            "required_detail_fields": ["cut"],
        })).collect::<Vec<_>>(),
    });
    let roster_digest = jcs_digest(&bundle_roster)?;
    let expected_steps: Vec<Value> = DOMAIN_STEPS
        .iter()
        .map(|(s, _)| {
            json!({
                "step": s,
                "expected_cut": INT_SLICES_M0_CUT,
                "expected_world": "Replay",
                "expected_exit_code": 0,
            })
        })
        .collect();

    let toolchain = json!({
        "channel": "stable",
        "digest": blake3::hash(b"rust-toolchain:stable:m0").to_hex().to_string(),
    });
    let manifest = json!({
        "source_tree": blake3::hash(b"bd054-e2e-clean-tree").to_hex().to_string(),
        "generated_sources": [],
        "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
        "build_scripts_and_proc_macros": [],
        "toolchain": toolchain,
        "lock_checksums": blake3::hash(b"Cargo.lock:m0").to_hex().to_string(),
        "feature_union": blake3::hash(b"features:default").to_hex().to_string(),
        "runner": {
            "kind": "RchWorker",
            "host": actual_host,
            "toolchain": toolchain,
            "clean_input_manifest": null,
        }
    });
    let manifest_digest = jcs_digest(&manifest)?;
    let runner_receipt = json!({
        "kind": "RchWorker",
        "host": actual_host,
        "toolchain": toolchain,
        "clean_input_manifest": manifest_digest,
    });
    let runner_id_digest = jcs_digest(&json!({
        "host": actual_host,
        "kind": "RchWorker",
        "toolchain": toolchain,
    }))?;

    let entrypoint = json!({
        "kind": "external_binary",
        "executable_path": case_bin_canon.to_string_lossy(),
        "binary_digest": case_bin_digest,
    });
    let stage_body = json!({
        "allowed_args": [
            {"flag": "--mode", "allowed_values": ["int-slices-m0-v1"]},
            {"flag": "--cut", "allowed_values": [INT_SLICES_M0_CUT]},
            {"flag": "--store", "allowed_values": [store]},
            {"flag": "--receipt", "allowed_values": [captured.receipt.as_str()]},
        ],
        "allowed_observations": [],
        "allowed_oracles": ["int-slices-m0-bd054-v1"],
        "allowed_runner_hosts": [actual_host],
        "allowed_runner_kinds": ["RchWorker"],
        "comparison_rule": {"kind": "exact_digest"},
        "determinism_class": "BitwisePortable",
        "expected_outputs": expected_outputs_val,
        "expected_roster": bundle_roster,
        "expected_steps": expected_steps,
        "gate": GATE_SLICE_M0_ID,
        "max_support_level": "external_deterministic_control",
        "operating_characteristic": {
            "Deterministic": {
                "expected_roster": roster_digest,
                "mutated_controls": blake3::hash(b"int-slices-m0-mutated-controls-v1").to_hex().to_string(),
            }
        },
        "registered_entrypoint": entrypoint,
        "require_custody": true,
        "require_empirical_measurement": false,
        "require_implementation": true,
        "require_recomputation": true,
        "runner_digest": runner_id_digest,
        "scope": "bd-054-int-slices-m0",
        "terminal_position": DOMAIN_STEPS.len().to_string(),
    });
    let stage_digest = jcs_digest(&stage_body)?;
    let mut stage = stage_body;
    stage.as_object_mut().unwrap().insert(
        "registered_stage".into(),
        Value::String(stage_digest.clone()),
    );

    let trust_root = json!({
        "schema": "fquarry.trust_root.v1",
        "trust_root_id": "bd-054-e2e-trust-root",
        "verifier_principal": "fquarry-verifier-slices-e2e",
        "external_provenance": null,
        "trusted_principals": [{
            "principal": "fquarry-producer-slices-e2e",
            "key_id": "prod-slices-e2e-1",
            "algorithm": "ed25519",
            "public_key_hex": prod_pk_hex,
        }],
        "trusted_witness_keys": [{
            "principal": "fquarry-witness-slices-e2e",
            "key_id": "wit-slices-e2e-1",
            "algorithm": "ed25519",
            "public_key_hex": wit_pk_hex,
        }],
        "stages": [stage],
    });
    fs::write(
        trust_out,
        to_jcs_bytes(&trust_root, BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    let (first, _) = run_int_slice_001(Some(captured)).map_err(|e| e.detail)?;
    let base_inputs = vec![
        json!({
            "name": "int_slice_001_msha_mines",
            "digest": first.claim.source.content_sha256,
            "provenance": "pinned_empirical",
        }),
        // The other four slices run on worlds built into this program, so the bundle stays synthetic.
        json!({
            "name": "int_slices_002_005_built_in_worlds",
            "digest": case_bin_digest,
            "provenance": "sealed_generated",
        }),
    ];
    let base_argv = [
        "--mode",
        "int-slices-m0-v1",
        "--cut",
        INT_SLICES_M0_CUT,
        "--store",
        store,
        "--receipt",
        captured.receipt.as_str(),
    ];

    let build_one = |step_names: &[&str],
                     custom_inputs: Option<Vec<Value>>,
                     custom_outputs: Option<Value>|
     -> Result<Value, String> {
        let inps = custom_inputs.unwrap_or_else(|| base_inputs.clone());
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs_val.clone());
        let run_id = "bd-054-e2e-verify-run";
        let mut prev = jcs_digest(&json!({
            "roster_digest": roster_digest,
            "run_id": run_id,
            "schema": "fquarry.steplog.genesis.v1",
        }))?;
        let mut steps = Vec::with_capacity(step_names.len());
        for (seq, name) in step_names.iter().enumerate() {
            let rec = json!({
                "run_id": run_id,
                "step": name,
                "world": "Replay",
                "command": format!("xtask slices --step {name}"),
                "argv_digest": blake3::hash(name.as_bytes()).to_hex().to_string(),
                "exit_code": 0,
                "refusal_code": null,
                "duration_ms": "1",
                "output_digests": {},
                "detail": {"cut": INT_SLICES_M0_CUT},
                "seq": seq.to_string(),
                "prev": prev,
            });
            prev = jcs_digest(&rec)?;
            steps.push(rec);
        }
        let step_log_head = prev;
        let inps_d = jcs_digest(&inps)?;
        let mut wit_body = json!({
            "schema": "fquarry.coverage_witness.v2",
            "expected_roster_digest": roster_digest,
            "window_start": "1700000000000000000",
            "window_end": "1700000060000000000",
            "observed_at": "1700000030000000000",
            "terminal_position": DOMAIN_STEPS.len().to_string(),
            "information_target": DOMAIN_STEPS.len().to_string(),
            "information_observed": DOMAIN_STEPS.len().to_string(),
            "witness_principal": "fquarry-witness-slices-e2e",
            "pending_needs": [],
            "run_id": run_id,
            "step_log_head": step_log_head,
        });

        let declared_support = if two_user {
            "external_deterministic_control"
        } else {
            "local_deterministic_control"
        };
        let pins = json!({
            "toolchain": toolchain,
            "components": [
                {
                    "name": "fquarry-verify",
                    "commit": "7ab53f6000000000000000000000000000000000",
                    "binary_digest": verify_bin_digest,
                },
                {
                    "name": "int_slices_case",
                    "commit": "7ab53f6000000000000000000000000000000000",
                    "binary_digest": case_bin_digest,
                }
            ],
            "unpinned": false,
        });
        let independence = json!([
            {"Custody": {"principal": "fquarry-producer-slices-e2e", "storage": "file:///spool/bd-054.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "int-slices-m0-bd054-v1", "derivation": blake3::hash(b"int-slices-m0-derivation").to_hex().to_string()}},
        ]);
        let content_obj = json!({
            "content_schema": "fquarry.verify_bundle.content.v1",
            "schema": "fquarry.verify_bundle.v1",
            "gate": GATE_SLICE_M0_ID,
            "registered_stage": stage_digest,
            "pins": pins,
            "inputs": inps,
            "steps": steps,
            "outputs": outs,
            "producer": "fquarry-producer-slices-e2e",
            "independence": independence,
            "runner": runner_receipt,
            "clean_build_manifest": manifest,
            "declared_support": declared_support,
            "argv": base_argv,
        });
        let content_digest = jcs_digest(&content_obj)?;
        wit_body.as_object_mut().unwrap().insert(
            "bundle_content_digest".into(),
            Value::String(content_digest),
        );
        let wit_pre = signed_json_preimage(
            b"fquarry.verify.coverage_witness.sig.v1",
            "fquarry.coverage_witness.v2",
            "coverage_witness_attestation_v1",
            &wit_body,
        )?;
        let wit_sig_hex = hex_encode(&wit_sk.sign(&wit_pre).to_bytes());
        let mut witness = wit_body;
        witness.as_object_mut().unwrap().insert(
            "signature".into(),
            json!({"algorithm": "ed25519", "key_id": "wit-slices-e2e-1", "signature_hex": wit_sig_hex}),
        );
        let cov_wit_digest = jcs_digest(&witness)?;

        let bundle_no_id_sig = json!({
            "schema": "fquarry.verify_bundle.v1",
            "gate": GATE_SLICE_M0_ID,
            "registered_stage": stage_digest,
            "coverage_witness": cov_wit_digest,
            "witness_payload": witness,
            "pins": pins,
            "inputs": inps,
            "steps": steps,
            "outputs": outs,
            "producer": "fquarry-producer-slices-e2e",
            "independence": independence,
            "runner": runner_receipt,
            "clean_build_manifest": manifest,
            "declared_support": declared_support,
            "argv": base_argv,
        });
        let bundle_id = jcs_digest(&bundle_no_id_sig)?;
        let b_pre = signed_json_preimage(
            b"fquarry.verify.bundle.sig.v1",
            "fquarry.verify_bundle.v1",
            "verify_bundle_producer_attestation_v1",
            &json!({
                "bundle_id": bundle_id,
                "gate": GATE_SLICE_M0_ID,
                "producer": "fquarry-producer-slices-e2e",
                "registered_stage": stage_digest,
            }),
        )?;
        let b_sig_hex = hex_encode(&prod_sk.sign(&b_pre).to_bytes());
        let mut bundle = bundle_no_id_sig;
        let obj = bundle.as_object_mut().unwrap();
        obj.insert("bundle_id".into(), Value::String(bundle_id));
        obj.insert(
            "signature".into(),
            json!({"algorithm": "ed25519", "key_id": "prod-slices-e2e-1", "signature_hex": b_sig_hex}),
        );
        Ok(bundle)
    };

    let all_names: Vec<&str> = DOMAIN_STEPS.iter().map(|(s, _)| *s).collect();
    let omit_names = &all_names[..all_names.len() - 1];
    let mut reorder_names = all_names.clone();
    reorder_names.swap(1, 2);
    let mut dup_names = all_names.clone();
    dup_names.push(*all_names.last().unwrap());

    let mut bad_outs = expected_outputs;
    bad_outs[0].digest = blake3::hash(b"tampered-int-slice-expected")
        .to_hex()
        .to_string();
    let bad_outs_val = serde_json::to_value(&bad_outs).map_err(|e| e.to_string())?;

    let mut poisoned_inps = base_inputs.clone();
    poisoned_inps.push(json!({
        "name": "standin_poisoned_slice_fixture",
        "digest": blake3::hash(b"poison").to_hex().to_string(),
        "provenance": "stand_in",
    }));

    let pos = build_one(&all_names, None, None)?;
    let omitted = build_one(omit_names, None, None)?;
    let reordered = build_one(&reorder_names, None, None)?;
    let duplicated = build_one(&dup_names, None, None)?;
    let altered = build_one(&all_names, None, Some(bad_outs_val))?;
    let poisoned = build_one(&all_names, Some(poisoned_inps), None)?;

    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    for (fname, b) in [
        ("positive.json", &pos),
        ("mutated_omit.json", &omitted),
        ("mutated_reorder.json", &reordered),
        ("mutated_duplicate.json", &duplicated),
        ("mutated_altered_expected.json", &altered),
        ("mutated_poisoned_input.json", &poisoned),
    ] {
        let jcs = to_jcs_bytes(b, BUDGET).map_err(|e| e.message)?;
        fs::write(out_dir.join(fname), jcs).map_err(|e| e.to_string())?;
    }

    Ok(json!({
        "stage_digest": stage_digest,
        "case_bin_digest": case_bin_digest,
        "verify_bin_digest": verify_bin_digest,
        "positive_bundle_id": pos["bundle_id"],
        "mutated_omit_id": omitted["bundle_id"],
        "mutated_altered_id": altered["bundle_id"],
        "mutated_poisoned_id": poisoned["bundle_id"],
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let [
        "--mode",
        "int-slices-m0-v1",
        "--cut",
        cut,
        "--store",
        store,
        "--receipt",
        receipt,
    ] = words[..]
    {
        let exe = match std::env::current_exe().and_then(fs::canonicalize) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("current_exe canonicalize failed: {e}");
                return ExitCode::from(8);
            }
        };
        let outputs = captured_record(store, receipt)
            .and_then(|captured| compute_slice_outputs(cut, &exe, &captured));
        return match outputs {
            Ok(outputs) => {
                let jcs = to_jcs_bytes(&outputs, BUDGET).expect("outputs jcs");
                println!("{}", String::from_utf8(jcs).expect("utf8"));
                ExitCode::SUCCESS
            }
            Err(msg) => {
                eprintln!("{msg}");
                ExitCode::from(8)
            }
        };
    }

    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: int_slices_case <--mode int-slices-m0-v1 --cut CUT --store DIR --receipt SHA256 \
             | emit-bundles ...>"
        );
        return ExitCode::from(2);
    };
    match cmd {
        "emit-bundles" => {
            let mut out_dir: Option<PathBuf> = None;
            let mut trust_out: Option<PathBuf> = None;
            let mut host: Option<String> = None;
            let mut case_bin: Option<PathBuf> = None;
            let mut verify_bin: Option<PathBuf> = None;
            let mut store: Option<&str> = None;
            let mut receipt: Option<&str> = None;
            let mut two_user = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--out-dir" => {
                        out_dir = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--trust-out" => {
                        trust_out = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--host" => {
                        host = args.get(i + 1).cloned();
                        i += 2;
                    }
                    "--case-bin" => {
                        case_bin = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--verify-bin" => {
                        verify_bin = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--store" => {
                        store = words.get(i + 1).copied();
                        i += 2;
                    }
                    "--receipt" => {
                        receipt = words.get(i + 1).copied();
                        i += 2;
                    }
                    "--two-user" => {
                        two_user = true;
                        i += 1;
                    }
                    other => {
                        eprintln!("unknown flag `{other}`");
                        return ExitCode::from(2);
                    }
                }
            }
            let (Some(out_dir), Some(trust_out), Some(host), Some(case_bin), Some(verify_bin)) =
                (out_dir, trust_out, host, case_bin, verify_bin)
            else {
                eprintln!(
                    "emit-bundles requires --out-dir --trust-out --host --case-bin --verify-bin"
                );
                return ExitCode::from(2);
            };
            let captured = store
                .zip(receipt)
                .and_then(|(store, receipt)| captured_record(store, receipt).ok());
            let Some(captured) = captured else {
                eprintln!("emit-bundles requires --store DIR and --receipt SHA256");
                return ExitCode::from(2);
            };
            match emit_signed_bundles(
                &out_dir,
                &trust_out,
                &host,
                &case_bin,
                &verify_bin,
                &captured,
                two_user,
            ) {
                Ok(val) => {
                    println!("{val}");
                    ExitCode::SUCCESS
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(8)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand `{other}`");
            ExitCode::from(2)
        }
    }
}
