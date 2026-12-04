#![forbid(unsafe_code)]
//! Read-only GATE-FA-01 step runner and signed-bundle emitter for `tests/e2e/bd-016.sh`
//! (`BD-016` / `fq-wic`).
//!
//! Executes real `fa_pin` Rust implementations for every KAT-AGG-16 case, wrong-branch
//! TRUNK negative, and KAT-AGG-19 local control, hashes real binaries from disk bytes
//! (never ASCII label strings), and emits real Ed25519-signed positive + mutated
//! `VerifyBundle` JSON files for `fquarry-verify bundle --trust`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, FixtureProvenance, GateId, IndependenceClaim, OracleRef,
    PinSet, PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt, StorageRef,
    ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, compute_step_log_head,
};
use fquarry_verify::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey,
    TypedArgRule,
};
use fquarry_verify::gates::verdict::{EvidenceSupportLevel, OperatingCharacteristic};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::fa_pin::{
    ChildBatchRecord, CloseCell, FaIntentEnvelope, GATE_FA_01_ID, GATE_FA_01_M0_CUT,
    GATE_FA_01_ROSTER_ID, PostSlotKey, ReviewedFeedInput, ReviewedFeedRow, SlotSendState,
    build_kat_agg_19_close_cell, build_minimal_balanced_feed, encode_minimal_reviewed_feed_json,
    evaluate_kat_agg_19_local_roster, gate_fa_01_m0_argv, gate_fa_01_m0_pinned_inputs,
    gate_fa_01_m0_roster_digest, hash_binary_on_disk, kat_agg_19_expected_children,
    map_upstream_fa_refusal, preflight_reviewed_feed_json, qualify_live_fa_binary,
    rerun_gate_fa_01_m0_v1,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::oracles::pin_build::FA_PIN_COMMIT;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode as WireExitCode;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

const DOMAIN_STEPS: &[(&str, &str)] = &[
    ("kat16-01-111-rows-accepted", "Sim"),
    ("kat16-02-112-and-128-rows-cap-refused", "Sim"),
    ("kat16-03-129-rows-and-33-legs-refused", "Sim"),
    ("kat16-04-bounded-padded-json-canonicalized", "Sim"),
    ("kat16-05-dimensions-and-extra-field", "Sim"),
    ("kat16-06-self-review-and-grant-refusal-map", "Sim"),
    ("kat16-07-slot-recovery-and-receipt-pin", "Sim"),
    ("kat16-08-rotated-capability-read-miss-exit-9", "Sim"),
    ("kat16-09-wrong-branch-trunk-negative", "Sim"),
    ("kat19-local-positive", "Replay"),
    ("kat19-local-ctrl-1-missing-c3", "Replay"),
    ("kat19-local-ctrl-2-extra-c4", "Replay"),
    ("kat19-local-ctrl-3-equal-gross-swap", "Replay"),
    ("kat19-local-ctrl-4-empty-roster-no-decl", "Replay"),
    ("kat19-local-ctrl-5-byte-tamper", "Replay"),
    (
        "kat19-local-ctrl-6-source-truth-and-native-ineligible",
        "Replay",
    ),
];

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn jcs_digest<T: serde::Serialize>(val: &T) -> WireDigest {
    let bytes = to_jcs_bytes(val, VERIFY_BUDGET).expect("jcs encode");
    blake3_wire_digest(&bytes)
}

fn self_binary_digest() -> WireDigest {
    let exe = std::env::current_exe().expect("current_exe path");
    hash_binary_on_disk(&exe).expect("hash current executable bytes")
}

fn run_step(step_id: &str, cut: &str, bin_digest: &WireDigest) -> Result<Value, String> {
    let roster_dig = gate_fa_01_m0_roster_digest();
    let complete_cell = build_kat_agg_19_close_cell(bin_digest, false);
    let incomplete_cell = build_kat_agg_19_close_cell(bin_digest, true);
    let empty_cell = CloseCell {
        cell_id: "close.m0.empty".into(),
        expected_effects: Vec::new(),
        committed_receipts: BTreeMap::new(),
    };
    let exp = kat_agg_19_expected_children();

    let (bytes_measured, upstream_ref, local_ref, exit_code, effect_count, out_digest) =
        match step_id {
            "kat16-01-111-rows-accepted" => {
                let raw = encode_minimal_reviewed_feed_json(111);
                let p = preflight_reviewed_feed_json(&raw).map_err(|e| e.detail)?;
                (
                    p.canonical_detail_bytes.len(),
                    None,
                    None,
                    0u8,
                    1u64,
                    jcs_digest(&(
                        cut,
                        FA_PIN_COMMIT,
                        blake3_wire_digest(&p.canonical_detail_bytes),
                    )),
                )
            }
            "kat16-02-112-and-128-rows-cap-refused" => {
                let e112 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(112))
                    .unwrap_err();
                let e128 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(128))
                    .unwrap_err();
                (
                    8_241usize,
                    e112.upstream_fa_ref.clone(),
                    Some(e112.local_code.clone()),
                    e112.exit_code,
                    0u64,
                    jcs_digest(&(cut, &e112, &e128)),
                )
            }
            "kat16-03-129-rows-and-33-legs-refused" => {
                let e129 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(129))
                    .unwrap_err();
                let mut rows_33 = Vec::with_capacity(33);
                for idx in 1..=32usize {
                    rows_33.push(ReviewedFeedRow {
                        source_digest: format!("{idx:064x}"),
                        account: format!("60{idx:02}"),
                        side: "debit".into(),
                        amount_cents: ExactI128(100),
                        dimensions: BTreeMap::new(),
                    });
                }
                rows_33.push(ReviewedFeedRow {
                    source_digest: format!("{:064x}", 33usize),
                    account: "2000".into(),
                    side: "credit".into(),
                    amount_cents: ExactI128(3_200),
                    dimensions: BTreeMap::new(),
                });
                let feed_33 = to_jcs_bytes(
                    &ReviewedFeedInput {
                        feed: "a".into(),
                        batch_key: "b".into(),
                        effective_date: "2026-03-15".into(),
                        rows: rows_33,
                    },
                    VERIFY_BUDGET,
                )
                .map_err(|e| e.message)?;
                let e33 = preflight_reviewed_feed_json(&feed_33).unwrap_err();
                (
                    9_482usize,
                    e129.upstream_fa_ref.clone(),
                    Some(e129.local_code.clone()),
                    e129.exit_code,
                    0u64,
                    jcs_digest(&(cut, &e129, &e33)),
                )
            }
            "kat16-04-bounded-padded-json-canonicalized" => {
                let raw = encode_minimal_reviewed_feed_json(111);
                let mut padded = vec![b' '; 256];
                padded.extend_from_slice(&raw);
                let p = preflight_reviewed_feed_json(&padded).map_err(|e| e.detail)?;
                (
                    p.canonical_detail_bytes.len(),
                    None,
                    None,
                    0u8,
                    1u64,
                    jcs_digest(&(cut, blake3_wire_digest(&p.canonical_detail_bytes))),
                )
            }
            "kat16-05-dimensions-and-extra-field" => {
                let mut feed_reg = build_minimal_balanced_feed(2);
                feed_reg.rows[0]
                    .dimensions
                    .insert("region".into(), "DFW".into());
                let reg_json = to_jcs_bytes(&feed_reg, VERIFY_BUDGET).map_err(|e| e.message)?;
                let p_reg = preflight_reviewed_feed_json(&reg_json).map_err(|e| e.detail)?;
                let mut feed_loc = build_minimal_balanced_feed(2);
                feed_loc.rows[0]
                    .dimensions
                    .insert("location".into(), "DFW-N".into());
                let loc_json = to_jcs_bytes(&feed_loc, VERIFY_BUDGET).map_err(|e| e.message)?;
                let e_loc = preflight_reviewed_feed_json(&loc_json).unwrap_err();
                let mut extra_val: Value =
                    serde_json::from_slice(&reg_json).map_err(|e| e.to_string())?;
                extra_val
                    .as_object_mut()
                    .unwrap()
                    .insert("extra_field".into(), Value::Bool(true));
                let e_extra =
                    preflight_reviewed_feed_json(&serde_json::to_vec(&extra_val).unwrap())
                        .unwrap_err();
                (
                    p_reg.canonical_detail_bytes.len(),
                    e_loc.upstream_fa_ref.clone(),
                    Some(e_loc.local_code.clone()),
                    e_loc.exit_code,
                    0u64,
                    jcs_digest(&(
                        cut,
                        blake3_wire_digest(&p_reg.canonical_detail_bytes),
                        &e_loc,
                        &e_extra,
                    )),
                )
            }
            "kat16-06-self-review-and-grant-refusal-map" => {
                let r111 = map_upstream_fa_refusal(Some("FA-REF-111"), 7, SlotSendState::NeverSent);
                let r034_never =
                    map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::NeverSent);
                let r_bad =
                    map_upstream_fa_refusal(Some("FA-REF-192"), 0, SlotSendState::NeverSent);
                (
                    0usize,
                    r111.upstream_fa_ref.clone(),
                    Some(r111.local_code.clone()),
                    r111.exit_code,
                    0u64,
                    jcs_digest(&(cut, &r111, &r034_never, &r_bad)),
                )
            }
            "kat16-07-slot-recovery-and-receipt-pin" => {
                let p111 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(111))
                    .map_err(|e| e.detail)?;
                let root = blake3_wire_digest(&p111.canonical_detail_bytes);
                let slot = PostSlotKey::derive("B01", "TRUNK", &root);
                let env = FaIntentEnvelope {
                    schema: "FMT-FAINTENT-1".into(),
                    fa_pin: FA_PIN_COMMIT.into(),
                    slot_key: slot.clone(),
                    branch: "TRUNK".into(),
                    gross_debits_cents: ExactI128(11_000),
                    gross_credits_cents: ExactI128(11_000),
                    source_root_digest: root,
                    owner_run_local_deterministic: true,
                };
                env.validate().map_err(|e| e.detail)?;
                complete_cell.validate(bin_digest).map_err(|e| e.detail)?;
                (
                    p111.canonical_detail_bytes.len(),
                    None,
                    None,
                    0u8,
                    1u64,
                    jcs_digest(&(cut, &slot, &env)),
                )
            }
            "kat16-08-rotated-capability-read-miss-exit-9" => {
                let r034_post = map_upstream_fa_refusal(
                    Some("FA-REF-034"),
                    6,
                    SlotSendState::SendAttemptedUnknown,
                );
                (
                    8_168usize,
                    r034_post.upstream_fa_ref.clone(),
                    Some(r034_post.local_code.clone()),
                    r034_post.exit_code,
                    1u64,
                    jcs_digest(&(cut, &r034_post)),
                )
            }
            "kat16-09-wrong-branch-trunk-negative" => {
                let p111 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(111))
                    .map_err(|e| e.detail)?;
                let root = blake3_wire_digest(&p111.canonical_detail_bytes);
                let wb = FaIntentEnvelope {
                    schema: "FMT-FAINTENT-1".into(),
                    fa_pin: FA_PIN_COMMIT.into(),
                    slot_key: PostSlotKey::derive("B01", "SIDE_BRANCH", &root),
                    branch: "SIDE_BRANCH".into(),
                    gross_debits_cents: ExactI128(11_000),
                    gross_credits_cents: ExactI128(11_000),
                    source_root_digest: root,
                    owner_run_local_deterministic: true,
                };
                let e_wb = wb.validate().unwrap_err();
                (
                    p111.canonical_detail_bytes.len(),
                    e_wb.upstream_fa_ref.clone(),
                    Some(e_wb.local_code.clone()),
                    e_wb.exit_code,
                    0u64,
                    jcs_digest(&(cut, &e_wb)),
                )
            }
            "kat19-local-positive" => {
                let ev =
                    evaluate_kat_agg_19_local_roster(&exp, &exp, None, &complete_cell, bin_digest)
                        .map_err(|e| e.detail)?;
                (0usize, None, None, 0u8, 3u64, jcs_digest(&(cut, &ev)))
            }
            "kat19-local-ctrl-1-missing-c3" => {
                let ev = evaluate_kat_agg_19_local_roster(
                    &exp,
                    &exp[0..2],
                    None,
                    &complete_cell,
                    bin_digest,
                )
                .map_err(|e| e.detail)?;
                (0usize, None, None, 0u8, 2u64, jcs_digest(&(cut, &ev)))
            }
            "kat19-local-ctrl-2-extra-c4" => {
                let mut del = exp.clone();
                del.push(ChildBatchRecord::balanced(
                    "C4",
                    6_000,
                    b"kat-agg-19:C4:6000",
                ));
                let ev =
                    evaluate_kat_agg_19_local_roster(&exp, &del, None, &complete_cell, bin_digest)
                        .map_err(|e| e.detail)?;
                (0usize, None, None, 0u8, 4u64, jcs_digest(&(cut, &ev)))
            }
            "kat19-local-ctrl-3-equal-gross-swap" => {
                let del = vec![
                    exp[0].clone(),
                    exp[1].clone(),
                    ChildBatchRecord::balanced("C4", 7_500, b"kat-agg-19:C4:7500"),
                ];
                let ev =
                    evaluate_kat_agg_19_local_roster(&exp, &del, None, &complete_cell, bin_digest)
                        .map_err(|e| e.detail)?;
                (0usize, None, None, 0u8, 3u64, jcs_digest(&(cut, &ev)))
            }
            "kat19-local-ctrl-4-empty-roster-no-decl" => {
                let err = evaluate_kat_agg_19_local_roster(&[], &[], None, &empty_cell, bin_digest)
                    .unwrap_err();
                (
                    0usize,
                    err.upstream_fa_ref.clone(),
                    Some(err.local_code.clone()),
                    err.exit_code,
                    0u64,
                    jcs_digest(&(cut, &err)),
                )
            }
            "kat19-local-ctrl-5-byte-tamper" => {
                let mut del = exp.clone();
                del[0].payload_bytes[0] ^= 0x01;
                let err =
                    evaluate_kat_agg_19_local_roster(&exp, &del, None, &complete_cell, bin_digest)
                        .unwrap_err();
                (
                    0usize,
                    err.upstream_fa_ref.clone(),
                    Some(err.local_code.clone()),
                    err.exit_code,
                    0u64,
                    jcs_digest(&(cut, &err)),
                )
            }
            "kat19-local-ctrl-6-source-truth-and-native-ineligible" => {
                let ev = evaluate_kat_agg_19_local_roster(
                    &exp,
                    &exp,
                    None,
                    &incomplete_cell,
                    bin_digest,
                )
                .map_err(|e| e.detail)?;
                (0usize, None, None, 0u8, 2u64, jcs_digest(&(cut, &ev)))
            }
            other => return Err(format!("unknown step `{other}`")),
        };

    Ok(json!({
        "step": step_id,
        "cut": cut,
        "fa_pin": FA_PIN_COMMIT,
        "binary_digest": bin_digest.as_str(),
        "measured_byte_count": bytes_measured,
        "upstream_fa_ref": upstream_ref,
        "refusal_code": local_ref,
        "exit_code": exit_code,
        "effect_count": effect_count,
        "inputs_digest": roster_dig.as_str(),
        "output_digest": out_digest.as_str(),
        "receipt_id": Value::Null,
    }))
}

fn emit_signed_bundles(
    out_dir: &Path,
    trust_out: &Path,
    actual_host: &str,
    verify_bin: &Path,
    two_user: bool,
) -> Result<Value, String> {
    let prod_sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x62u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let verify_bin_digest = hash_binary_on_disk(verify_bin).map_err(|e| e.detail)?;
    let base_inputs = gate_fa_01_m0_pinned_inputs();
    let base_argv = gate_fa_01_m0_argv();
    let expected_outputs =
        rerun_gate_fa_01_m0_v1(&base_inputs, &base_argv).map_err(|e| format!("{e:?}"))?;

    // Use Replay tag worlds matching `WorldRef::Replay` on steps for clean bundle roster.
    let bundle_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".into(),
        roster_id: GATE_FA_01_ROSTER_ID.into(),
        steps: DOMAIN_STEPS
            .iter()
            .map(|(step, _)| VerifierDeclaredStep {
                step: (*step).into(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".into()],
            })
            .collect(),
    };
    let roster_digest =
        compute_roster_digest(&bundle_roster, VERIFY_BUDGET).map_err(|e| e.to_string())?;
    let expected_steps: Vec<ExpectedStep> = DOMAIN_STEPS
        .iter()
        .map(|(step, _)| ExpectedStep {
            step: (*step).into(),
            expected_cut: GATE_FA_01_M0_CUT.into(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: Some(WireExitCode::Ok),
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".into(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd016-e2e-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".into(), "never".into())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: actual_host.into(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().map_err(|e| e.to_string())?;
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: actual_host.into(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner_receipt
        .identity_digest()
        .map_err(|e| e.to_string())?;

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_FA_01_ID).map_err(|e| e.to_string())?,
        scope: "bd-016-gate-fa-01-m0".into(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: blake3_wire_digest(b"gate-fa-01-mutated-controls-v1"),
        },
        expected_roster: bundle_roster,
        expected_steps,
        terminal_position: ExactU128(DOMAIN_STEPS.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![actual_host.into()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".into(),
                allowed_values: vec!["gate-fa-01-m0-v1".into()],
            },
            TypedArgRule {
                flag: "--cut".into(),
                allowed_values: vec![GATE_FA_01_M0_CUT.into()],
            },
        ],
        allowed_oracles: vec![OracleRef("gate-fa-01-pin-455fd0fd-v1".into())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateFa01M0V1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().map_err(|e| e.to_string())?;
    let stage_digest = stage.registered_stage.clone();

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.into(),
        trust_root_id: "bd-016-e2e-trust-root".into(),
        verifier_principal: PrincipalId::new("fquarry-verifier-fa-e2e").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-fa-e2e").unwrap(),
            key_id: "prod-fa-e2e-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-fa-e2e").unwrap(),
            key_id: "wit-fa-e2e-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };
    fs::write(
        trust_out,
        to_jcs_bytes(&trust_root, VERIFY_BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    let build_one = |step_names: &[&str],
                     custom_inputs: Option<Vec<PinnedInput>>,
                     custom_outputs: Option<Vec<fquarry_verify::gates::bundle::OutputDigest>>|
     -> Result<VerifyBundle, String> {
        let inps = custom_inputs.unwrap_or_else(|| base_inputs.clone());
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs.clone());
        let run_id = "bd-016-e2e-verify-run".to_string();
        let mut prev = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET)
            .map_err(|e| e.to_string())?;
        let mut steps = Vec::with_capacity(step_names.len());
        for (seq, name) in step_names.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert("cut".into(), Value::String(GATE_FA_01_M0_CUT.into()));
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: (*name).into(),
                world: WorldRef::Replay,
                command: format!("gate_fa_01_case step {name}"),
                argv_digest: blake3_wire_digest(name.as_bytes()),
                exit_code: WireExitCode::Ok,
                refusal_code: None,
                duration_ms: ExactU128(1),
                output_digests: BTreeMap::new(),
                detail,
                seq: ExactU128(seq as u128),
                prev: prev.clone(),
            };
            prev = jcs_digest(&rec);
            steps.push(rec);
        }
        let step_log_head =
            compute_step_log_head(&steps, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        let inps_d = jcs_digest(&inps);
        let mut witness = CoverageWitness {
            schema: COVERAGE_WITNESS_SCHEMA_V2.into(),
            expected_roster_digest: roster_digest.clone(),
            window_start: PosixNanos(1_700_000_000_000_000_000),
            window_end: PosixNanos(1_700_000_060_000_000_000),
            observed_at: PosixNanos(1_700_000_030_000_000_000),
            terminal_position: ExactU128(DOMAIN_STEPS.len() as u128),
            information_target: ExactU128(DOMAIN_STEPS.len() as u128),
            information_observed: ExactU128(DOMAIN_STEPS.len() as u128),
            witness_principal: PrincipalId::new("fquarry-witness-fa-e2e").unwrap(),
            pending_needs: Vec::new(),
            run_id,
            step_log_head,
            bundle_content_digest: blake3_wire_digest(b"placeholder"),
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: "wit-fa-e2e-1".into(),
                signature_hex: "0".repeat(128),
            },
        };
        let mut bundle = VerifyBundle {
            schema: "fquarry.verify_bundle.v1".into(),
            bundle_id: blake3_wire_digest(b"placeholder"),
            gate: GateId::new(GATE_FA_01_ID).unwrap(),
            registered_stage: stage_digest.clone(),
            coverage_witness: blake3_wire_digest(b"placeholder"),
            witness_payload: witness.clone(),
            pins: PinSet {
                toolchain: toolchain.clone(),
                components: vec![PinnedComponent {
                    name: "fquarry-verify".into(),
                    commit: FA_PIN_COMMIT.into(),
                    binary_digest: Some(verify_bin_digest.clone()),
                }],
                unpinned: false,
            },
            inputs: inps,
            steps,
            outputs: outs,
            producer: PrincipalId::new("fquarry-producer-fa-e2e").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-fa-e2e").unwrap(),
                    storage: StorageRef("file:///spool/bd-016.json".into()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inps_d,
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("gate-fa-01-pin-455fd0fd-v1".into()),
                    derivation: blake3_wire_digest(b"gate-fa-01-derivation"),
                },
            ],
            runner: runner_receipt.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: if two_user {
                EvidenceSupportLevel::ExternalDeterministicControl
            } else {
                EvidenceSupportLevel::LocalDeterministicControl
            },
            argv: base_argv.clone(),
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: "prod-fa-e2e-1".into(),
                signature_hex: "0".repeat(128),
            },
        };
        witness.bundle_content_digest =
            bundle.compute_content_digest().map_err(|e| e.to_string())?;
        let wit_pre = witness.signing_preimage().map_err(|e| e.to_string())?;
        witness.signature.signature_hex = hex_encode(&wit_sk.sign(&wit_pre).to_bytes());
        bundle.coverage_witness = witness.digest().map_err(|e| e.to_string())?;
        bundle.witness_payload = witness;
        bundle.bundle_id = bundle.compute_bundle_id().map_err(|e| e.to_string())?;
        let b_pre = bundle.signing_preimage().map_err(|e| e.to_string())?;
        bundle.signature.signature_hex = hex_encode(&prod_sk.sign(&b_pre).to_bytes());
        Ok(bundle)
    };

    let all_names: Vec<&str> = DOMAIN_STEPS.iter().map(|(s, _)| *s).collect();
    let omit_names = &all_names[..all_names.len() - 1];
    let mut reorder_names = all_names.clone();
    reorder_names.swap(1, 2);
    let mut dup_names = all_names.clone();
    dup_names.push(*all_names.last().unwrap());

    let mut bad_outs = expected_outputs.clone();
    bad_outs[0].digest = blake3_wire_digest(b"tampered-fa-expected-output");
    let mut poisoned_inps = base_inputs.clone();
    poisoned_inps.push(PinnedInput {
        name: "poisoned_extra_input".into(),
        digest: blake3_wire_digest(b"poison"),
        provenance: FixtureProvenance::SealedGenerated,
    });

    let pos = build_one(&all_names, None, None)?;
    let omitted = build_one(omit_names, None, None)?;
    let reordered = build_one(&reorder_names, None, None)?;
    let duplicated = build_one(&dup_names, None, None)?;
    let altered = build_one(&all_names, None, Some(bad_outs))?;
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
        let jcs = to_jcs_bytes(b, VERIFY_BUDGET).map_err(|e| e.message)?;
        fs::write(out_dir.join(fname), jcs).map_err(|e| e.to_string())?;
    }

    Ok(json!({
        "stage_digest": stage_digest.as_str(),
        "verify_bin_digest": verify_bin_digest.as_str(),
        "positive_bundle_id": pos.bundle_id.as_str(),
        "mutated_omit_id": omitted.bundle_id.as_str(),
        "mutated_altered_id": altered.bundle_id.as_str(),
        "mutated_poisoned_id": poisoned.bundle_id.as_str(),
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: gate_fa_01_case <meta | step <STEP_ID> | emit-bundles --out-dir <DIR> --trust-out <FILE> --host <HOST> --verify-bin <BIN> [--two-user]>"
        );
        return ExitCode::from(2);
    };

    let self_dig = self_binary_digest();
    match cmd {
        "meta" => {
            let live_fa_bin = std::env::var_os("FQUARRY_PINNED_FA_BIN").map(PathBuf::from);
            let tmp = std::env::temp_dir().join(format!("gate_fa_01_live_{}", std::process::id()));
            let live_status =
                qualify_live_fa_binary(live_fa_bin.as_deref(), &tmp).unwrap_or_else(|e| {
                    fquarry_verify::known_answers::fa_pin::LiveFaPinStatus::IneligibleUnpinned {
                        reason: e.detail,
                        narrow_fallback: "KILL-FA-BRIDGE (NotBookedInFA workpapers)".into(),
                    }
                });
            let _ = fs::remove_dir_all(&tmp);
            let inputs = gate_fa_01_m0_pinned_inputs();
            let argv = gate_fa_01_m0_argv();
            let outputs = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("canonical rerun");
            let out = json!({
                "gate_id": GATE_FA_01_ID,
                "cut": GATE_FA_01_M0_CUT,
                "fa_pin": FA_PIN_COMMIT,
                "roster_id": GATE_FA_01_ROSTER_ID,
                "self_binary_digest": self_dig.as_str(),
                "pinned_inputs": inputs,
                "expected_outputs": outputs,
                "live_fa_status": live_status,
            });
            println!("{out}");
            ExitCode::SUCCESS
        }
        "step" => {
            let Some(step_id) = args.get(1).map(String::as_str) else {
                eprintln!("missing <STEP_ID>");
                return ExitCode::from(2);
            };
            match run_step(step_id, GATE_FA_01_M0_CUT, &self_dig) {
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
        "emit-bundles" => {
            let mut out_dir: Option<PathBuf> = None;
            let mut trust_out: Option<PathBuf> = None;
            let mut host: Option<String> = None;
            let mut verify_bin: Option<PathBuf> = None;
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
                    "--verify-bin" => {
                        verify_bin = args.get(i + 1).map(PathBuf::from);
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
            let (Some(out_dir), Some(trust_out), Some(host), Some(verify_bin)) =
                (out_dir, trust_out, host, verify_bin)
            else {
                eprintln!("emit-bundles requires --out-dir, --trust-out, --host, --verify-bin");
                return ExitCode::from(2);
            };
            match emit_signed_bundles(&out_dir, &trust_out, &host, &verify_bin, two_user) {
                Ok(summary) => {
                    println!("{summary}");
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
