#![forbid(unsafe_code)]
//! Unit, KAT-AGG-16 (all 8 cases + TRUNK negative), KAT-AGG-19 local roster half
//! (controls 1-4 & 6 + byte tamper + native Ineligible), refusal-map, `verify_bundle`
//! positive + mutated bundles, planted negatives for all 7 BD-016 review fixes, and
//! all 4 required property tests for `BD-016` (`GATE-FA-01` M0).

use std::collections::BTreeMap;
use std::process::Command;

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
use fquarry_verify::gates::verdict::{EvidenceSupportLevel, GateVerdict, OperatingCharacteristic};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::fa_pin::{
    ChildBatchRecord, CloseCell, FA_MAX_MINIMAL_DIMENSIONLESS_ROWS, FQUARRY_REF_501,
    FQUARRY_REF_502, FQUARRY_REF_506, FQUARRY_REF_507, FQUARRY_REF_508, FaCapabilityEvidence,
    FaIntentEnvelope, GATE_FA_01_ID, GATE_FA_01_M0_CUT, GATE_FA_01_ROSTER_ID, LiveFaPinStatus,
    LocalRosterVerdict, PostSlotKey, ReviewedFeedInput, ReviewedFeedRow, SlotSendState,
    VerifiedFaReceipt, build_kat_agg_19_close_cell, build_minimal_balanced_feed,
    encode_fa_detail_binary, encode_minimal_reviewed_feed_json, evaluate_kat_agg_19_local_roster,
    gate_fa_01_m0_argv, gate_fa_01_m0_pinned_inputs, kat_agg_19_expected_children,
    map_upstream_fa_refusal, preflight_reviewed_feed_json, qualify_live_fa_binary,
    rerun_gate_fa_01_m0_v1,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::oracles::pin_build::FA_PIN_COMMIT;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use proptest::prelude::*;
use serde_json::Value;
use tempfile::tempdir;

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn current_runtime_hostname() -> String {
    if let Ok(h) = std::env::var("HOSTNAME") {
        let trimmed = h.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Ok(out) = Command::new("hostname").output()
        && out.status.success()
    {
        let h = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !h.is_empty() {
            return h;
        }
    }
    "localhost".to_string()
}

fn deterministic_test_bin_digest() -> fquarry_wire::WireDigest {
    blake3_wire_digest(
        format!("gate-fa-01.test-bin:{FA_PIN_COMMIT}:{GATE_FA_01_M0_CUT}").as_bytes(),
    )
}

#[test]
fn kat_agg_16_all_eight_cases_preflight_refusal_map_slot_restart_and_trunk_negative() {
    // 1. Minimal fixture size formula 65 + 73r & floor((8192 - 65)/73) = 111 on real FA detail layout.
    assert_eq!(FA_MAX_MINIMAL_DIMENSIONLESS_ROWS, 111);
    let b111 = encode_fa_detail_binary(&build_minimal_balanced_feed(111)).unwrap();
    let b112 = encode_fa_detail_binary(&build_minimal_balanced_feed(112)).unwrap();
    let b128 = encode_fa_detail_binary(&build_minimal_balanced_feed(128)).unwrap();
    assert_eq!(b111.len(), 8_168);
    assert_eq!(b112.len(), 8_241);
    assert_eq!(b128.len(), 9_409);

    // Case 1: 111 balanced rows parsed from real JSON -> accepted at measured 8,168 B, 2 legs, balanced.
    let f111_json = encode_minimal_reviewed_feed_json(111);
    let p111 = preflight_reviewed_feed_json(&f111_json).unwrap();
    assert_eq!(p111.canonical_detail_bytes.len(), 8_168);
    assert_eq!(p111.row_count, 111);
    assert_eq!(p111.summary_leg_count, 2);
    assert_eq!(p111.gross_debits_cents, ExactI128(11_000));
    assert_eq!(p111.gross_credits_cents, ExactI128(11_000));

    // Case 2: 112 and 128 balanced rows refused by 8,192 B byte cap (FA-REF-192 -> REF-502, exit 3).
    for r in [112usize, 128] {
        let err = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(r)).unwrap_err();
        assert_eq!(
            (
                err.local_code.as_str(),
                err.exit_code,
                err.upstream_fa_ref.as_deref()
            ),
            (FQUARRY_REF_502, 3, Some("FA-REF-192"))
        );
    }

    // Case 3: 129 rows refused before encoding (usage exit 2 -> FQUARRY-REF-501).
    let e129 = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(129)).unwrap_err();
    assert_eq!(
        (e129.local_code.as_str(), e129.exit_code),
        (FQUARRY_REF_501, 2)
    );

    // Legs > 32 refused from real parsed JSON fold before calling FA.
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
    let json_33 = to_jcs_bytes(
        &ReviewedFeedInput {
            feed: "a".into(),
            batch_key: "b".into(),
            effective_date: "2026-03-15".into(),
            rows: rows_33,
        },
        VERIFY_BUDGET,
    )
    .unwrap();
    let e33 = preflight_reviewed_feed_json(&json_33).unwrap_err();
    assert_eq!(
        (
            e33.local_code.as_str(),
            e33.exit_code,
            e33.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-192"))
    );

    // Case 4: Bounded padded JSON (> 8,192 B raw whitespace within route budget) yields exact same
    // canonical JSON and canonical detail bytes!
    let mut padded = vec![b' '; 256];
    padded.extend_from_slice(&f111_json);
    assert!(padded.len() > 8_192);
    let p_padded = preflight_reviewed_feed_json(&padded).unwrap();
    assert_eq!(p_padded.canonical_json_bytes, p111.canonical_json_bytes);
    assert_eq!(p_padded.canonical_detail_bytes, p111.canonical_detail_bytes);

    // Case 5: `region` round-trips from JSON; `location` and extra feed/row fields refuse from JSON!
    let mut feed_reg = build_minimal_balanced_feed(3);
    feed_reg.rows[0]
        .dimensions
        .insert("region".into(), "DFW".into());
    let reg_json = to_jcs_bytes(&feed_reg, VERIFY_BUDGET).unwrap();
    assert!(preflight_reviewed_feed_json(&reg_json).is_ok());

    let mut feed_loc = build_minimal_balanced_feed(3);
    feed_loc.rows[0]
        .dimensions
        .insert("location".into(), "DFW-QUARRY".into());
    let loc_json = to_jcs_bytes(&feed_loc, VERIFY_BUDGET).unwrap();
    let e_loc = preflight_reviewed_feed_json(&loc_json).unwrap_err();
    assert_eq!(
        (
            e_loc.local_code.as_str(),
            e_loc.exit_code,
            e_loc.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-DIM-UNREGISTERED"))
    );

    let mut extra_val: Value = serde_json::from_slice(&reg_json).unwrap();
    extra_val
        .as_object_mut()
        .unwrap()
        .insert("extra_field".into(), Value::String("unregistered".into()));
    let e_extra =
        preflight_reviewed_feed_json(&serde_json::to_vec(&extra_val).unwrap()).unwrap_err();
    assert_eq!(
        (
            e_extra.local_code.as_str(),
            e_extra.exit_code,
            e_extra.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-UNKNOWN-FIELD"))
    );

    // Case 6 & upstream-to-local refusal map (§39.6):
    let r192 = map_upstream_fa_refusal(Some("FA-REF-192"), 3, SlotSendState::NeverSent);
    assert_eq!(
        (r192.local_code.as_str(), r192.exit_code),
        (FQUARRY_REF_502, 3)
    );
    let r111 = map_upstream_fa_refusal(Some("FA-REF-111"), 7, SlotSendState::NeverSent);
    assert_eq!(
        (r111.local_code.as_str(), r111.exit_code),
        (FQUARRY_REF_506, 7)
    );
    let r034_never = map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::NeverSent);
    assert_eq!(
        (r034_never.local_code.as_str(), r034_never.exit_code),
        (FQUARRY_REF_506, 7)
    );
    let r034_post =
        map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::SendAttemptedUnknown);
    assert_eq!(
        (r034_post.local_code.as_str(), r034_post.exit_code),
        (FQUARRY_REF_508, 9)
    );

    // Cases 7 & 8: deterministic PostSlotKey + real receipt/CloseCell validation + honest live status.
    let intent_dig = blake3_wire_digest(&p111.canonical_detail_bytes);
    let slot_initial = PostSlotKey::derive("B01", "TRUNK", &intent_dig);
    let slot_restart = PostSlotKey::derive("B01", "TRUNK", &intent_dig);
    assert_eq!(slot_initial, slot_restart);

    let bin_dig = deterministic_test_bin_digest();
    let receipt = VerifiedFaReceipt {
        slot_key: slot_initial.clone(),
        fa_pin: FA_PIN_COMMIT.into(),
        binary_digest: bin_dig.clone(),
        entry_sequence: 42,
        effect_count: 1,
        receipt_digest: blake3_wire_digest(b"receipt-seq-42"),
    };
    receipt.validate(&bin_dig).unwrap();
    let mut receipts = BTreeMap::new();
    receipts.insert("eff-1".into(), receipt);
    let cell = CloseCell {
        cell_id: "close.m0.2026-11".into(),
        expected_effects: vec!["eff-1".into()],
        committed_receipts: receipts,
    };
    cell.validate(&bin_dig).unwrap();

    // Honest live binary qualification when no pinned 455fd0fd binary is supplied.
    let td = tempdir().unwrap();
    let live_status = qualify_live_fa_binary(None, td.path()).unwrap();
    assert!(matches!(
        live_status,
        LiveFaPinStatus::IneligibleUnpinned { .. }
    ));

    // Full 40-hex FA pin required; short ID `455fd0fd` MUST be rejected!
    let short_pin_intent = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: "455fd0fd".into(),
        slot_key: slot_initial,
        branch: "TRUNK".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: intent_dig.clone(),
        owner_run_local_deterministic: true,
    };
    let sp_err = short_pin_intent.validate().unwrap_err();
    assert_eq!(
        (sp_err.local_code.as_str(), sp_err.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Wrong-branch TRUNK negative: non-TRUNK coordinate refused with zero effects.
    let wrong_branch = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: FA_PIN_COMMIT.into(),
        slot_key: PostSlotKey::derive("B01", "DEV_BRANCH", &intent_dig),
        branch: "DEV_BRANCH".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: intent_dig,
        owner_run_local_deterministic: true,
    };
    let wb_err = wrong_branch.validate().unwrap_err();
    assert_eq!(
        (
            wb_err.local_code.as_str(),
            wb_err.exit_code,
            wb_err.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-NON-TRUNK"))
    );
}

#[test]
fn kat_agg_19_local_roster_all_controls_native_ineligible_and_builtin_rerun() {
    let bin_dig = deterministic_test_bin_digest();
    let complete_cell = build_kat_agg_19_close_cell(&bin_dig, false);
    let incomplete_cell = build_kat_agg_19_close_cell(&bin_dig, true);
    let empty_cell = CloseCell {
        cell_id: "close.m0.empty".into(),
        expected_effects: Vec::new(),
        committed_receipts: BTreeMap::new(),
    };
    let exp = kat_agg_19_expected_children();

    // Exact positive: C1 125,000 + C2 40,000 + C3 7,500 = 172,500.
    let pos = evaluate_kat_agg_19_local_roster(&exp, &exp, None, &complete_cell, &bin_dig).unwrap();
    assert_eq!(pos.gross_debits_cents, ExactI128(172_500));
    assert_eq!(pos.gross_credits_cents, ExactI128(172_500));
    assert_eq!(pos.manifest_equality, LocalRosterVerdict::Pass);
    assert_eq!(pos.source_coverage, LocalRosterVerdict::Pass);
    assert_eq!(pos.native_half_verdict, LocalRosterVerdict::Ineligible);
    assert_eq!(
        pos.native_manifest_evidence,
        FaCapabilityEvidence::SourceObserved
    );

    // Control 1: C1 + C2 only -> gross 165,000 != 172,500, key C3 missing -> Fail.
    let c1 =
        evaluate_kat_agg_19_local_roster(&exp, &exp[0..2], None, &complete_cell, &bin_dig).unwrap();
    assert_eq!(c1.gross_debits_cents, ExactI128(165_000));
    assert_eq!(c1.manifest_equality, LocalRosterVerdict::Fail);

    // Control 2: add unexpected C4 (6,000) -> gross 178,500, key C4 extra -> Fail.
    let mut with_extra = exp.clone();
    with_extra.push(ChildBatchRecord::balanced(
        "C4",
        6_000,
        b"kat-agg-19:C4:6000",
    ));
    let c2 = evaluate_kat_agg_19_local_roster(&exp, &with_extra, None, &complete_cell, &bin_dig)
        .unwrap();
    assert_eq!(c2.gross_debits_cents, ExactI128(178_500));
    assert_eq!(c2.manifest_equality, LocalRosterVerdict::Fail);

    // Control 3: drop C3 (7,500), add C4 (7,500) -> gross & net BOTH equal 172,500/0, caught by key roster!
    let swap = vec![
        exp[0].clone(),
        exp[1].clone(),
        ChildBatchRecord::balanced("C4", 7_500, b"kat-agg-19:C4:7500"),
    ];
    let c3 = evaluate_kat_agg_19_local_roster(&exp, &swap, None, &complete_cell, &bin_dig).unwrap();
    assert_eq!(c3.gross_debits_cents, ExactI128(172_500));
    assert_eq!(c3.gross_credits_cents, ExactI128(172_500));
    assert_eq!(c3.manifest_equality, LocalRosterVerdict::Fail);

    // Control 4: empty roster without zero-population declaration -> refuses FQUARRY-REF-507 (exit 8)!
    let c4_err =
        evaluate_kat_agg_19_local_roster(&[], &[], None, &empty_cell, &bin_dig).unwrap_err();
    assert_eq!(
        (c4_err.local_code.as_str(), c4_err.exit_code),
        (FQUARRY_REF_507, 8)
    );
    let c4_ok = evaluate_kat_agg_19_local_roster(
        &[],
        &[],
        Some(blake3_wire_digest(b"zero-pop-witness")),
        &empty_cell,
        &bin_dig,
    )
    .unwrap();
    assert_eq!(c4_ok.manifest_equality, LocalRosterVerdict::Pass);

    // Control 6: manifest_equality Pass + computed source_coverage Fail stay strictly distinct!
    let c6 =
        evaluate_kat_agg_19_local_roster(&exp, &exp, None, &incomplete_cell, &bin_dig).unwrap();
    assert_eq!(c6.manifest_equality, LocalRosterVerdict::Pass);
    assert_eq!(c6.source_coverage, LocalRosterVerdict::Fail);

    // Built-in verifier rerun executes all 15 controls deterministically.
    let inputs = gate_fa_01_m0_pinned_inputs();
    let argv = gate_fa_01_m0_argv();
    let o1 = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("builtin fa rerun ok");
    let o2 = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 15);
}

/// Planted negatives for Defect #2: real JSON preflight rejects unbalanced rows, extra row fields,
/// non-increasing source digests, and oversized raw JSON strictly from JSON bytes (no trusted flags).
#[test]
fn planted_negative_defect2_real_json_preflight_rejects_malformed_and_extra_row_fields() {
    // Unbalanced JSON feed (single debit row, zero credits) refuses FA-REF-UNBALANCED / REF-502 exit 3.
    let unbalanced_json = encode_minimal_reviewed_feed_json(1);
    let err_unbal = preflight_reviewed_feed_json(&unbalanced_json).unwrap_err();
    assert_eq!(
        (
            err_unbal.local_code.as_str(),
            err_unbal.exit_code,
            err_unbal.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-UNBALANCED"))
    );

    // Extra unknown field inside a row object refuses FA-REF-UNKNOWN-FIELD / REF-502 exit 3.
    let base_json = encode_minimal_reviewed_feed_json(2);
    let mut row_extra: Value = serde_json::from_slice(&base_json).unwrap();
    row_extra["rows"][0]
        .as_object_mut()
        .unwrap()
        .insert("region".into(), Value::String("DFW".into()));
    let err_row_extra =
        preflight_reviewed_feed_json(&serde_json::to_vec(&row_extra).unwrap()).unwrap_err();
    assert_eq!(
        (
            err_row_extra.local_code.as_str(),
            err_row_extra.exit_code,
            err_row_extra.upstream_fa_ref.as_deref()
        ),
        (FQUARRY_REF_502, 3, Some("FA-REF-UNKNOWN-FIELD"))
    );

    // Duplicate/non-increasing source_digest refuses REF-502 exit 3.
    let mut dup_src = build_minimal_balanced_feed(2);
    dup_src.rows[1].source_digest = dup_src.rows[0].source_digest.clone();
    let err_dup =
        preflight_reviewed_feed_json(&to_jcs_bytes(&dup_src, VERIFY_BUDGET).unwrap()).unwrap_err();
    assert_eq!(
        (err_dup.local_code.as_str(), err_dup.exit_code),
        (FQUARRY_REF_502, 3)
    );

    // Route raw JSON > 64 KiB refuses REF-501 exit 2.
    let huge = vec![b' '; 65 * 1024];
    let err_huge = preflight_reviewed_feed_json(&huge).unwrap_err();
    assert_eq!(
        (err_huge.local_code.as_str(), err_huge.exit_code),
        (FQUARRY_REF_501, 2)
    );
}

/// Planted negatives for Defect #5: unbound `slot_key`, empty `book_id`, negative amounts,
/// non-owner-run flag, short-pin `VerifiedFaReceipt` (AC #14), `effect_count != 1`, and
/// incomplete `CloseCell` MUST all refuse.
#[test]
fn planted_negative_defect5_envelope_slot_binding_receipt_and_close_cell_validation() {
    let digest = blake3_wire_digest(b"sample-intent-d5");
    let valid_slot = PostSlotKey::derive("B01", "TRUNK", &digest);
    let base_env = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: FA_PIN_COMMIT.into(),
        slot_key: valid_slot.clone(),
        branch: "TRUNK".into(),
        gross_debits_cents: ExactI128(1_000),
        gross_credits_cents: ExactI128(1_000),
        source_root_digest: digest.clone(),
        owner_run_local_deterministic: true,
    };
    base_env.validate().unwrap();

    // Forged wall-clock slot_digest while branch=="TRUNK" refuses REF-507 exit 8.
    let mut forged_slot = base_env.clone();
    forged_slot.slot_key.slot_digest = blake3_wire_digest(b"wall-clock-nonce");
    let e_forged = forged_slot.validate().unwrap_err();
    assert_eq!(
        (e_forged.local_code.as_str(), e_forged.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Slot branch mismatch refuses REF-507 exit 8.
    let mut mismatch_branch = base_env.clone();
    mismatch_branch.slot_key = PostSlotKey::derive("B01", "SIDE_BRANCH", &digest);
    let e_branch = mismatch_branch.validate().unwrap_err();
    assert_eq!(
        (e_branch.local_code.as_str(), e_branch.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Empty book_id refuses REF-507 exit 8.
    let mut empty_book = base_env.clone();
    empty_book.slot_key = PostSlotKey::derive("", "TRUNK", &digest);
    let e_book = empty_book.validate().unwrap_err();
    assert_eq!(
        (e_book.local_code.as_str(), e_book.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Negative balanced amounts refuse REF-502 exit 3.
    let mut neg_env = base_env.clone();
    neg_env.gross_debits_cents = ExactI128(-500);
    neg_env.gross_credits_cents = ExactI128(-500);
    let e_neg = neg_env.validate().unwrap_err();
    assert_eq!(
        (e_neg.local_code.as_str(), e_neg.exit_code),
        (FQUARRY_REF_502, 3)
    );

    // Non-owner-run M0 fixture before GATE-LIC-01 refuses REF-507 exit 8.
    let mut non_owner = base_env;
    non_owner.owner_run_local_deterministic = false;
    let e_owner = non_owner.validate().unwrap_err();
    assert_eq!(
        (e_owner.local_code.as_str(), e_owner.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // VerifiedFaReceipt: short commit ID, wrong binary digest, effect_count != 1, non-TRUNK branch.
    let bin_dig = deterministic_test_bin_digest();
    let valid_receipt = VerifiedFaReceipt {
        slot_key: valid_slot,
        fa_pin: FA_PIN_COMMIT.into(),
        binary_digest: bin_dig.clone(),
        entry_sequence: 1,
        effect_count: 1,
        receipt_digest: blake3_wire_digest(b"rcpt-1"),
    };
    valid_receipt.validate(&bin_dig).unwrap();

    let mut short_rcpt = valid_receipt.clone();
    short_rcpt.fa_pin = "455fd0fd".into();
    assert_eq!(
        (
            short_rcpt
                .validate(&bin_dig)
                .unwrap_err()
                .local_code
                .as_str(),
            short_rcpt.validate(&bin_dig).unwrap_err().exit_code
        ),
        (FQUARRY_REF_507, 8)
    );

    let mut dup_effect = valid_receipt.clone();
    dup_effect.effect_count = 2;
    assert_eq!(dup_effect.validate(&bin_dig).unwrap_err().exit_code, 8);

    let mut wrong_bin = valid_receipt.clone();
    wrong_bin.binary_digest = blake3_wire_digest(b"other-binary");
    assert_eq!(wrong_bin.validate(&bin_dig).unwrap_err().exit_code, 8);

    let mut wrong_branch_rcpt = valid_receipt;
    wrong_branch_rcpt.slot_key.branch = "SIDE_BRANCH".into();
    assert_eq!(
        wrong_branch_rcpt.validate(&bin_dig).unwrap_err().exit_code,
        8
    );

    // CloseCell missing a receipt fails strict validate() with REF-507 exit 8.
    let incomplete = build_kat_agg_19_close_cell(&bin_dig, true);
    let e_cell = incomplete.validate(&bin_dig).unwrap_err();
    assert_eq!(
        (e_cell.local_code.as_str(), e_cell.exit_code),
        (FQUARRY_REF_507, 8)
    );
}

/// Planted negatives for Defect #6: `FA-REF-034`/6 on non-`NeverSent` slots MUST NOT downgrade to
/// definite-no-effect `FQUARRY-REF-505` (exit 6), and anomalous upstream exit codes on registered
/// `FA-REF-*` codes MUST fail with `FQUARRY-REF-507` (exit 8).
#[test]
fn planted_negative_defect6_refusal_map_post_send_034_and_exit_table_mismatch() {
    let post_unknown =
        map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::SendAttemptedUnknown);
    assert_eq!(
        (post_unknown.local_code.as_str(), post_unknown.exit_code),
        (FQUARRY_REF_508, 9)
    );
    let post_resolved_034 =
        map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::PostSendReadResolved);
    assert_eq!(
        (
            post_resolved_034.local_code.as_str(),
            post_resolved_034.exit_code
        ),
        (FQUARRY_REF_508, 9)
    );
    // Anomalous exit codes for known FA-REF codes refuse REF-507 exit 8.
    for (code, bad_exit) in [
        ("FA-REF-192", 0u8),
        ("FA-REF-111", 2u8),
        ("FA-REF-034", 7u8),
    ] {
        let r = map_upstream_fa_refusal(Some(code), bad_exit, SlotSendState::NeverSent);
        assert_eq!((r.local_code.as_str(), r.exit_code), (FQUARRY_REF_507, 8));
    }
}

/// Planted negatives for Defect #7: forged `expected_children` commitment, unbalanced/negative
/// children, asymmetric empty roster, contradictory `zero_population_declaration`, `i128` sum
/// overflow, and input permutation invariance.
#[test]
fn planted_negative_defect7_kat_agg_19_integrity_and_permutation_invariance() {
    let bin_dig = deterministic_test_bin_digest();
    let complete_cell = build_kat_agg_19_close_cell(&bin_dig, false);
    let exp = kat_agg_19_expected_children();

    // Forged expected_children commitment_digest mismatching payload_bytes refuses REF-507 exit 8.
    let mut forged_exp = exp.clone();
    forged_exp[0].payload_bytes[0] ^= 0xFF;
    let e_exp_commit =
        evaluate_kat_agg_19_local_roster(&forged_exp, &exp, None, &complete_cell, &bin_dig)
            .unwrap_err();
    assert_eq!(
        (e_exp_commit.local_code.as_str(), e_exp_commit.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Unbalanced delivered child refuses REF-502 exit 3.
    let mut del_unbal = exp.clone();
    del_unbal[0].gross_credits_cents = ExactI128(del_unbal[0].gross_debits_cents.0 - 1);
    let e_unbal =
        evaluate_kat_agg_19_local_roster(&exp, &del_unbal, None, &complete_cell, &bin_dig)
            .unwrap_err();
    assert_eq!(
        (e_unbal.local_code.as_str(), e_unbal.exit_code),
        (FQUARRY_REF_502, 3)
    );

    // Negative balanced amounts refuse REF-502 exit 3.
    let neg_child = vec![ChildBatchRecord::balanced("C1", -100, b"neg")];
    let e_neg =
        evaluate_kat_agg_19_local_roster(&neg_child, &neg_child, None, &complete_cell, &bin_dig)
            .unwrap_err();
    assert_eq!(
        (e_neg.local_code.as_str(), e_neg.exit_code),
        (FQUARRY_REF_502, 3)
    );

    // Asymmetric empty expected with non-empty delivered and None declaration refuses REF-507 exit 8.
    let e_asym =
        evaluate_kat_agg_19_local_roster(&[], &exp, None, &complete_cell, &bin_dig).unwrap_err();
    assert_eq!(
        (e_asym.local_code.as_str(), e_asym.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Contradictory zero_population_declaration on non-empty expected refuses REF-507 exit 8.
    let e_contra = evaluate_kat_agg_19_local_roster(
        &exp,
        &exp,
        Some(blake3_wire_digest(b"bogus-zero-decl")),
        &complete_cell,
        &bin_dig,
    )
    .unwrap_err();
    assert_eq!(
        (e_contra.local_code.as_str(), e_contra.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // i128 overflow refuses REF-507 exit 8 without panicking.
    let ovf = vec![
        ChildBatchRecord::balanced("A", i128::MAX, b"a"),
        ChildBatchRecord::balanced("B", 1, b"b"),
    ];
    let e_ovf =
        evaluate_kat_agg_19_local_roster(&ovf, &ovf, None, &complete_cell, &bin_dig).unwrap_err();
    assert_eq!(
        (e_ovf.local_code.as_str(), e_ovf.exit_code),
        (FQUARRY_REF_507, 8)
    );

    // Permutation invariance: [C3, C2, C1] emits identical FaPopulationManifestEval as [C1, C2, C3].
    let rev_del = vec![exp[2].clone(), exp[1].clone(), exp[0].clone()];
    let eval_fwd =
        evaluate_kat_agg_19_local_roster(&exp, &exp, None, &complete_cell, &bin_dig).unwrap();
    let eval_rev =
        evaluate_kat_agg_19_local_roster(&exp, &rev_del, None, &complete_cell, &bin_dig).unwrap();
    assert_eq!(eval_fwd, eval_rev);
}

#[derive(Clone, Copy)]
enum BundleMutation {
    None,
    OmitStep,
    ReorderSteps,
    DuplicateStep,
    AlterExpectedOutput,
    PoisonExtraInput,
    WrongCutArg,
}

fn build_signed_fa_bundle(mutation: BundleMutation) -> (TrustRoot, VerifyBundle, VerifyContext) {
    let prod_sk = SigningKey::from_bytes(&[31u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[47u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());
    let runner_host = current_runtime_hostname();

    let mut inputs = gate_fa_01_m0_pinned_inputs();
    let mut argv = gate_fa_01_m0_argv();
    let expected_outputs = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("canonical rerun");

    let base_steps: Vec<String> = vec![
        "kat16-01-111-rows-accepted".into(),
        "kat16-02-112-and-128-rows-cap-refused".into(),
        "kat16-09-wrong-branch-trunk-negative".into(),
        "kat19-local-positive-and-controls-1-to-6".into(),
    ];
    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".into(),
        roster_id: GATE_FA_01_ROSTER_ID.into(),
        steps: base_steps
            .iter()
            .map(|s| VerifierDeclaredStep {
                step: s.clone(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".into()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");
    let expected_steps: Vec<ExpectedStep> = base_steps
        .iter()
        .map(|s| ExpectedStep {
            step: s.clone(),
            expected_cut: GATE_FA_01_M0_CUT.into(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".into(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd016-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".into(), "never".into())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: runner_host.clone(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: runner_host.clone(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner_receipt.identity_digest().expect("runner id");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_FA_01_ID).unwrap(),
        scope: "bd-016-gate-fa-01-m0".into(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: blake3_wire_digest(b"gate-fa-01-mutated-controls-v1"),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(base_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![runner_host],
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
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
    let stage_digest = stage.registered_stage.clone();

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.into(),
        trust_root_id: "bd-016-unit-trust-root".into(),
        verifier_principal: PrincipalId::new("fquarry-verifier-fa").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-fa").unwrap(),
            key_id: "prod-fa-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-fa").unwrap(),
            key_id: "wit-fa-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };

    let mut step_names = base_steps.clone();
    let mut bundle_outputs = expected_outputs;
    match mutation {
        BundleMutation::None => {}
        BundleMutation::OmitStep => {
            step_names.pop();
        }
        BundleMutation::ReorderSteps => {
            step_names.swap(1, 2);
        }
        BundleMutation::DuplicateStep => {
            let last = step_names.last().unwrap().clone();
            step_names.push(last);
        }
        BundleMutation::AlterExpectedOutput => {
            bundle_outputs[0].digest = blake3_wire_digest(b"tampered-fa-output");
        }
        BundleMutation::PoisonExtraInput => {
            inputs.push(PinnedInput {
                name: "poisoned_extra_input".into(),
                digest: blake3_wire_digest(b"poison"),
                provenance: FixtureProvenance::SealedGenerated,
            });
        }
        BundleMutation::WrongCutArg => {
            argv[3] = "cut.m0.wrong.v1".into();
        }
    }

    let run_id = "bd-016-unit-verify-run".to_string();
    let mut prev = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut steps = Vec::with_capacity(step_names.len());
    for (seq, name) in step_names.iter().enumerate() {
        let mut detail = BTreeMap::new();
        detail.insert("cut".into(), Value::String(GATE_FA_01_M0_CUT.into()));
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: name.clone(),
            world: WorldRef::Replay,
            command: format!("gate_fa_01_case step {name}"),
            argv_digest: blake3_wire_digest(name.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1),
            output_digests: BTreeMap::new(),
            detail,
            seq: ExactU128(seq as u128),
            prev: prev.clone(),
        };
        prev = blake3_wire_digest(&to_jcs_bytes(&rec, VERIFY_BUDGET).expect("rec jcs"));
        steps.push(rec);
    }

    let step_log_head = compute_step_log_head(&steps, VERIFY_BUDGET).expect("step head");
    let inputs_vec_digest =
        blake3_wire_digest(&to_jcs_bytes(&inputs, VERIFY_BUDGET).expect("inputs jcs"));

    let mut witness = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.into(),
        expected_roster_digest: roster_digest,
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(base_steps.len() as u128),
        information_target: ExactU128(base_steps.len() as u128),
        information_observed: ExactU128(base_steps.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-fa").unwrap(),
        pending_needs: Vec::new(),
        run_id,
        step_log_head,
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".into(),
            key_id: "wit-fa-1".into(),
            signature_hex: "0".repeat(128),
        },
    };

    let mut bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".into(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_FA_01_ID).unwrap(),
        registered_stage: stage_digest,
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".into(),
                commit: FA_PIN_COMMIT.into(),
                binary_digest: Some(deterministic_test_bin_digest()),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: bundle_outputs,
        producer: PrincipalId::new("fquarry-producer-fa").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-fa").unwrap(),
                storage: StorageRef("file:///spool/bd-016.json".into()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("gate-fa-01-pin-455fd0fd-v1".into()),
                derivation: blake3_wire_digest(b"gate-fa-01-derivation"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".into(),
            key_id: "prod-fa-1".into(),
            signature_hex: "0".repeat(128),
        },
    };

    witness.bundle_content_digest = bundle.compute_content_digest().expect("content digest");
    let wit_preimage = witness.signing_preimage().expect("wit preimage");
    witness.signature.signature_hex = hex_encode(&wit_sk.sign(&wit_preimage).to_bytes());
    bundle.coverage_witness = witness.digest().expect("wit digest");
    bundle.witness_payload = witness;
    bundle.bundle_id = bundle.compute_bundle_id().expect("bundle id");
    let bundle_preimage = bundle.signing_preimage().expect("bundle preimage");
    bundle.signature.signature_hex = hex_encode(&prod_sk.sign(&bundle_preimage).to_bytes());

    let ctx = VerifyContext::default();
    (trust_root, bundle, ctx)
}

/// Planted negatives for Defect #3 & #4: exercise `BuiltinGateFa01M0V1` end-to-end through
/// `verify_bundle` on a signed positive bundle (`Pass` with real rerun receipt) plus 6 mutated
/// bundles (omitted, reordered, duplicated, altered-expected, poisoned extra input, wrong cut).
#[test]
fn verify_bundle_gate_fa_01_positive_and_six_mutated_negatives() {
    let (trust, pos_bundle, ctx) = build_signed_fa_bundle(BundleMutation::None);
    let report = verify_bundle(&trust, &pos_bundle, &ctx);
    match report.verdict() {
        GateVerdict::Pass(proof) => {
            assert!(!proof.independent_rerun().as_str().is_empty());
            assert!(
                !proof
                    .independent_rerun()
                    .as_str()
                    .starts_with("self-verified-")
            );
        }
        other => panic!("expected GateVerdict::Pass on valid GATE-FA-01 bundle, got {other:?}"),
    }

    for mutation in [
        BundleMutation::OmitStep,
        BundleMutation::ReorderSteps,
        BundleMutation::DuplicateStep,
        BundleMutation::AlterExpectedOutput,
        BundleMutation::PoisonExtraInput,
        BundleMutation::WrongCutArg,
    ] {
        let (tr, bad_bundle, vctx) = build_signed_fa_bundle(mutation);
        let rep = verify_bundle(&tr, &bad_bundle, &vctx);
        assert!(
            matches!(rep.verdict(), GateVerdict::Fail { .. }),
            "mutated GATE-FA-01 bundle MUST fail closed, got {:?}",
            rep.verdict()
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): for any r in 2..=200 balanced dimensionless rows (and 0..=1 degenerate),
    /// canonical FA binary detail length is EXACTLY 65 + 73r bytes, and JSON preflight accepts
    /// iff 2 <= r <= 111 (since r == 0 is empty and r == 1 is unbalanced).
    #[test]
    fn prop_minimal_feed_encoding_and_preflight_threshold(r in 0usize..=200usize) {
        let feed = build_minimal_balanced_feed(r);
        let bin = encode_fa_detail_binary(&feed).unwrap();
        prop_assert_eq!(bin.len(), 65 + 73 * r);
        let json_bytes = encode_minimal_reviewed_feed_json(r);
        let res = preflight_reviewed_feed_json(&json_bytes);
        prop_assert_eq!(res.is_ok(), (2..=111).contains(&r));
    }

    /// Property (b): for any balanced child set and any delivered set differing by at least one
    /// key (missing, extra, or equal-gross swap), local roster check fails even when gross & net match!
    #[test]
    fn prop_key_mutation_missing_extra_or_equal_gross_swap_always_fails_roster_check(
        amounts in prop::collection::vec(1i128..1_000_000i128, 2..10),
        swap_idx in 0usize..10usize,
        mutation_kind in 0u8..3u8,
    ) {
        let bin_dig = deterministic_test_bin_digest();
        let exp: Vec<ChildBatchRecord> = amounts
            .iter()
            .enumerate()
            .map(|(i, &amt)| {
                ChildBatchRecord::balanced(format!("K{i}"), amt, format!("p:{i}:{amt}").as_bytes())
            })
            .collect();
        let cell = CloseCell {
            cell_id: "close.prop.b".into(),
            expected_effects: Vec::new(),
            committed_receipts: BTreeMap::new(),
        };
        let idx = swap_idx % exp.len();
        let mut delivered = exp.clone();
        match mutation_kind {
            0 => {
                // Missing key
                delivered.remove(idx);
            }
            1 => {
                // Extra unexpected key
                delivered.push(ChildBatchRecord::balanced("EXTRA", 500, b"extra:500"));
            }
            _ => {
                // Equal-gross key swap
                delivered[idx] = ChildBatchRecord::balanced(
                    format!("SWAPPED_{idx}"),
                    amounts[idx],
                    format!("swapped:{idx}:{}", amounts[idx]).as_bytes(),
                );
            }
        }
        let eval =
            evaluate_kat_agg_19_local_roster(&exp, &delivered, None, &cell, &bin_dig).unwrap();
        if mutation_kind == 2 {
            let exp_gross: i128 = amounts.iter().sum();
            prop_assert_eq!(eval.gross_debits_cents, ExactI128(exp_gross));
        }
        prop_assert_eq!(eval.manifest_equality, LocalRosterVerdict::Fail);
    }

    /// Property (c): changing any 1 byte of any delivered child fails commitment check with REF-507 (exit 8).
    #[test]
    fn prop_one_byte_child_tamper_fails_ref_507(
        payload in prop::collection::vec(any::<u8>(), 1..128),
        flip_pos in 0usize..128usize,
        xor_mask in 1u8..=255u8,
    ) {
        let bin_dig = deterministic_test_bin_digest();
        let cell = CloseCell {
            cell_id: "close.prop.c".into(),
            expected_effects: Vec::new(),
            committed_receipts: BTreeMap::new(),
        };
        let orig = ChildBatchRecord::balanced("C1", 50_000, &payload);
        let mut tampered = orig.clone();
        let idx = flip_pos % tampered.payload_bytes.len();
        tampered.payload_bytes[idx] ^= xor_mask;
        let err =
            evaluate_kat_agg_19_local_roster(&[orig], &[tampered], None, &cell, &bin_dig)
                .unwrap_err();
        prop_assert_eq!(err.local_code, FQUARRY_REF_507);
        prop_assert_eq!(err.exit_code, 8);
    }

    /// Property (d): manifest_equality and computed CloseCell source_coverage stay independent.
    #[test]
    fn prop_manifest_equality_and_source_coverage_stay_independent(
        manifest_matches in any::<bool>(),
        source_complete in any::<bool>(),
    ) {
        let bin_dig = deterministic_test_bin_digest();
        let cell = build_kat_agg_19_close_cell(&bin_dig, !source_complete);
        let exp = kat_agg_19_expected_children();
        let del = if manifest_matches {
            exp.clone()
        } else {
            exp[0..2].to_vec()
        };
        let eval =
            evaluate_kat_agg_19_local_roster(&exp, &del, None, &cell, &bin_dig).unwrap();
        prop_assert_eq!(
            eval.manifest_equality,
            if manifest_matches {
                LocalRosterVerdict::Pass
            } else {
                LocalRosterVerdict::Fail
            }
        );
        prop_assert_eq!(
            eval.source_coverage,
            if source_complete {
                LocalRosterVerdict::Pass
            } else {
                LocalRosterVerdict::Fail
            }
        );
        prop_assert_eq!(eval.native_half_verdict, LocalRosterVerdict::Ineligible);
    }
}
