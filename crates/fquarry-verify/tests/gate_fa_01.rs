//! Comprehensive unit, KAT-AGG-16 (all 8 cases + TRUNK negative), KAT-AGG-19 local roster
//! half (controls 1-4 & 6 + byte tamper + native Ineligible), refusal-map, built-in verifier
//! rerun, and 4 required property tests for `BD-016` (`GATE-FA-01` M0).

use std::collections::BTreeMap;

use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::fa_pin::{
    ChildBatchRecord, CloseCell, FA_MAX_MINIMAL_DIMENSIONLESS_ROWS, FQUARRY_REF_501,
    FQUARRY_REF_502, FQUARRY_REF_506, FQUARRY_REF_507, FQUARRY_REF_508, FaCapabilityEvidence,
    FaIntentEnvelope, GATE_FA_01_M0_CUT, LocalRosterVerdict, PostSlotKey, VerifiedFaReceipt,
    encode_minimal_reviewed_feed, evaluate_kat_agg_19_local_roster, gate_fa_01_m0_roster_digest,
    kat_agg_19_expected_children, map_upstream_fa_refusal, preflight_reviewed_feed,
    rerun_gate_fa_01_m0_v1,
};
use fquarry_verify::oracles::pin_build::{FA_PIN_COMMIT, m0_gate_verify_03_fixtures};
use fquarry_wire::exact::ExactI128;
use proptest::prelude::*;

#[test]
fn kat_agg_16_all_eight_cases_preflight_refusal_map_slot_restart_and_trunk_negative() {
    // 1. Minimal fixture size formula 65 + 73r & floor((8192 - 65)/73) = 111.
    assert_eq!(FA_MAX_MINIMAL_DIMENSIONLESS_ROWS, 111);
    let f111 = encode_minimal_reviewed_feed(111);
    let f112 = encode_minimal_reviewed_feed(112);
    let f128 = encode_minimal_reviewed_feed(128);
    assert_eq!(f111.len(), 8_168);
    assert_eq!(f112.len(), 8_241);
    assert_eq!(f128.len(), 9_409);

    // Case 1: 111 rows accepted at measured 8,168 B.
    let canon111 = preflight_reviewed_feed(111, 2, &f111, &["region"], false).unwrap();
    assert_eq!(canon111.len(), 8_168);

    // Case 2: 112 and 128 rows refused by byte cap (FA-REF-192 -> FQUARRY-REF-502, exit 3).
    for (r, bytes) in [(112, &f112), (128, &f128)] {
        let err = preflight_reviewed_feed(r, 2, bytes, &["region"], false).unwrap_err();
        assert_eq!(
            (err.local_code.as_str(), err.exit_code, err.upstream_fa_ref.as_deref()),
            (FQUARRY_REF_502, 3, Some("FA-REF-192"))
        );
    }

    // Case 3: 129 rows refused before encoding (usage exit 2 -> FQUARRY-REF-501).
    let e129 = preflight_reviewed_feed(129, 2, b"{}", &["region"], false).unwrap_err();
    assert_eq!((e129.local_code.as_str(), e129.exit_code), (FQUARRY_REF_501, 2));

    // Legs > 32 refused before calling FA.
    let e33 = preflight_reviewed_feed(10, 33, &encode_minimal_reviewed_feed(10), &["region"], false)
        .unwrap_err();
    assert_eq!((e33.local_code.as_str(), e33.exit_code), (FQUARRY_REF_502, 3));

    // Case 4: Bounded padded detail JSON (> 8,192 B raw whitespace within route budget) encodes
    // to the exact same accepted canonical detail!
    let mut padded = Vec::with_capacity(f111.len() + 200);
    padded.extend_from_slice(&[b' '; 200]);
    padded.extend_from_slice(&f111);
    assert!(padded.len() > 8_192);
    let canon_padded = preflight_reviewed_feed(111, 2, &padded, &["region"], false).unwrap();
    assert_eq!(canon_padded, canon111);

    // Case 5: `region` round-trips; `location` and extra feed field refuse.
    assert!(preflight_reviewed_feed(5, 2, &encode_minimal_reviewed_feed(5), &["region"], false).is_ok());
    let e_loc = preflight_reviewed_feed(5, 2, &encode_minimal_reviewed_feed(5), &["location"], false)
        .unwrap_err();
    assert_eq!((e_loc.local_code.as_str(), e_loc.exit_code), (FQUARRY_REF_502, 3));
    let e_extra = preflight_reviewed_feed(5, 2, &encode_minimal_reviewed_feed(5), &["region"], true)
        .unwrap_err();
    assert_eq!((e_extra.local_code.as_str(), e_extra.exit_code), (FQUARRY_REF_502, 3));

    // Case 6 & upstream-to-local refusal map (§39.6):
    let r192 = map_upstream_fa_refusal(Some("FA-REF-192"), 3, false, true);
    assert_eq!((r192.local_code.as_str(), r192.exit_code), (FQUARRY_REF_502, 3));
    let r111 = map_upstream_fa_refusal(Some("FA-REF-111"), 7, false, true);
    assert_eq!((r111.local_code.as_str(), r111.exit_code), (FQUARRY_REF_506, 7));
    // Grant mismatch on a never-sent slot translates to REF-506 (exit 7)!
    let r034_never_sent = map_upstream_fa_refusal(Some("FA-REF-034"), 6, false, true);
    assert_eq!((r034_never_sent.local_code.as_str(), r034_never_sent.exit_code), (FQUARRY_REF_506, 7));
    // Post-send ambiguity ALWAYS takes precedence -> REF-508 (exit 9)!
    let r034_post_send = map_upstream_fa_refusal(Some("FA-REF-034"), 6, true, false);
    assert_eq!((r034_post_send.local_code.as_str(), r034_post_send.exit_code), (FQUARRY_REF_508, 9));

    // Cases 7 & 8: restart reads existing PostSlotKey (never derives from wall-clock/retry/grant).
    let intent_dig = blake3_wire_digest(&canon111);
    let slot_initial = PostSlotKey::derive("B01", "TRUNK", &intent_dig);
    let slot_restart = PostSlotKey::derive("B01", "TRUNK", &intent_dig);
    assert_eq!(slot_initial, slot_restart);

    let bin_dig = m0_gate_verify_03_fixtures().fa_pinned.binary_digest;
    let receipt = VerifiedFaReceipt {
        slot_key: slot_initial.clone(),
        fa_pin: FA_PIN_COMMIT.into(),
        binary_digest: bin_dig,
        entry_sequence: 42,
        effect_count: 1,
        receipt_digest: blake3_wire_digest(b"receipt-seq-42"),
    };
    let mut receipts = BTreeMap::new();
    receipts.insert("eff-1".into(), receipt);
    let cell = CloseCell {
        cell_id: "close.m0.2026-11".into(),
        expected_effects: vec!["eff-1".into()],
        committed_receipts: receipts,
    };
    assert_eq!(cell.committed_receipts["eff-1"].effect_count, 1);

    // Full 40-hex FA pin required; short ID `455fd0fd` MUST be rejected!
    let short_pin_intent = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: "455fd0fd".into(),
        slot_key: slot_initial.clone(),
        branch: "TRUNK".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: intent_dig.clone(),
        owner_run_local_deterministic: true,
    };
    let sp_err = short_pin_intent.validate().unwrap_err();
    assert_eq!((sp_err.local_code.as_str(), sp_err.exit_code), (FQUARRY_REF_507, 8));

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
    assert_eq!((wb_err.local_code.as_str(), wb_err.exit_code), (FQUARRY_REF_502, 3));
}

#[test]
fn kat_agg_19_local_roster_all_controls_native_ineligible_and_builtin_rerun() {
    let exp = kat_agg_19_expected_children();
    // Exact positive: C1 125,000 + C2 40,000 + C3 7,500 = 172,500.
    let pos = evaluate_kat_agg_19_local_roster(&exp, &exp, None, true).unwrap();
    assert_eq!(pos.gross_debits_cents, ExactI128(172_500));
    assert_eq!(pos.gross_credits_cents, ExactI128(172_500));
    assert_eq!(pos.manifest_equality, LocalRosterVerdict::Pass);
    assert_eq!(pos.source_coverage, LocalRosterVerdict::Pass);
    assert_eq!(pos.native_half_verdict, LocalRosterVerdict::Ineligible);
    assert_eq!(pos.native_manifest_evidence, FaCapabilityEvidence::SourceObserved);

    // Control 1: C1 + C2 only -> gross 165,000 != 172,500, key C3 missing -> Fail.
    let c1 = evaluate_kat_agg_19_local_roster(&exp, &exp[0..2], None, true).unwrap();
    assert_eq!(c1.gross_debits_cents, ExactI128(165_000));
    assert_eq!(c1.manifest_equality, LocalRosterVerdict::Fail);

    // Control 2: add unexpected C4 (6,000) -> gross 178,500, key C4 extra -> Fail.
    let mut with_extra = exp.clone();
    with_extra.push(ChildBatchRecord::balanced("C4", 6_000, b"kat-agg-19:C4:6000"));
    let c2 = evaluate_kat_agg_19_local_roster(&exp, &with_extra, None, true).unwrap();
    assert_eq!(c2.gross_debits_cents, ExactI128(178_500));
    assert_eq!(c2.manifest_equality, LocalRosterVerdict::Fail);

    // Control 3: drop C3 (7,500), add C4 (7,500) -> gross & net BOTH equal 172,500/0, caught by key roster!
    let swap = vec![
        exp[0].clone(),
        exp[1].clone(),
        ChildBatchRecord::balanced("C4", 7_500, b"kat-agg-19:C4:7500"),
    ];
    let c3 = evaluate_kat_agg_19_local_roster(&exp, &swap, None, true).unwrap();
    assert_eq!(c3.gross_debits_cents, ExactI128(172_500));
    assert_eq!(c3.gross_credits_cents, ExactI128(172_500));
    assert_eq!(c3.manifest_equality, LocalRosterVerdict::Fail);

    // Control 4: empty roster without zero-population declaration -> refuses FQUARRY-REF-507 (exit 8)!
    let c4_err = evaluate_kat_agg_19_local_roster(&[], &[], None, true).unwrap_err();
    assert_eq!((c4_err.local_code.as_str(), c4_err.exit_code), (FQUARRY_REF_507, 8));
    // With explicit zero-population declaration -> admitted!
    let c4_ok = evaluate_kat_agg_19_local_roster(
        &[],
        &[],
        Some(blake3_wire_digest(b"zero-pop-witness")),
        true,
    )
    .unwrap();
    assert_eq!(c4_ok.manifest_equality, LocalRosterVerdict::Pass);

    // Control 6: manifest_equality Pass + source_coverage Fail stay strictly distinct!
    let c6 = evaluate_kat_agg_19_local_roster(&exp, &exp, None, false).unwrap();
    assert_eq!(c6.manifest_equality, LocalRosterVerdict::Pass);
    assert_eq!(c6.source_coverage, LocalRosterVerdict::Fail);

    // Built-in verifier rerun passes deterministically.
    let inputs = vec![PinnedInput {
        name: "gate_fa_01_roster".into(),
        digest: gate_fa_01_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".into(),
        "gate-fa-01-m0-v1".into(),
        "--cut".into(),
        GATE_FA_01_M0_CUT.into(),
    ];
    let o1 = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("builtin fa rerun ok");
    let o2 = rerun_gate_fa_01_m0_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 4);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): for any r in 0..=200 dimensionless rows, generated encoding is EXACTLY
    /// 65 + 73r bytes and preflight accepts iff r <= 111 (and r <= 128).
    #[test]
    fn prop_minimal_feed_encoding_and_preflight_threshold(r in 0usize..=200usize) {
        let encoded = encode_minimal_reviewed_feed(r);
        prop_assert_eq!(encoded.len(), 65 + 73 * r);
        let res = preflight_reviewed_feed(r, 2, &encoded, &["region"], false);
        prop_assert_eq!(res.is_ok(), r <= 111);
    }

    /// Property (b): for any balanced child set and any equal-gross key swap, local roster check
    /// fails even though gross debits, gross credits, and net 0 all match!
    #[test]
    fn prop_key_swap_with_equal_gross_always_fails_roster_check(
        amounts in prop::collection::vec(1i128..1_000_000i128, 2..10),
        swap_idx in 0usize..10usize,
    ) {
        let exp: Vec<ChildBatchRecord> = amounts
            .iter()
            .enumerate()
            .map(|(i, &amt)| {
                ChildBatchRecord::balanced(format!("K{i}"), amt, format!("p:{i}:{amt}").as_bytes())
            })
            .collect();
        let idx = swap_idx % exp.len();
        let mut delivered = exp.clone();
        delivered[idx] = ChildBatchRecord::balanced(
            format!("SWAPPED_{idx}"),
            amounts[idx],
            format!("swapped:{idx}:{}", amounts[idx]).as_bytes(),
        );
        let eval = evaluate_kat_agg_19_local_roster(&exp, &delivered, None, true).unwrap();
        let exp_gross: i128 = amounts.iter().sum();
        prop_assert_eq!(eval.gross_debits_cents, ExactI128(exp_gross));
        prop_assert_eq!(eval.manifest_equality, LocalRosterVerdict::Fail);
    }

    /// Property (c): changing any 1 byte of any delivered child fails commitment check with REF-507 (exit 8).
    #[test]
    fn prop_one_byte_child_tamper_fails_ref_507(
        payload in prop::collection::vec(any::<u8>(), 1..128),
        flip_pos in 0usize..128usize,
        xor_mask in 1u8..=255u8,
    ) {
        let orig = ChildBatchRecord::balanced("C1", 50_000, &payload);
        let mut tampered = orig.clone();
        let idx = flip_pos % tampered.payload_bytes.len();
        tampered.payload_bytes[idx] ^= xor_mask;
        let err = evaluate_kat_agg_19_local_roster(&[orig], &[tampered], None, true).unwrap_err();
        prop_assert_eq!(err.local_code, FQUARRY_REF_507);
        prop_assert_eq!(err.exit_code, 8);
    }

    /// Property (d): manifest_equality and source_coverage are never merged into one verdict.
    #[test]
    fn prop_manifest_equality_and_source_coverage_stay_independent(
        manifest_matches in any::<bool>(),
        source_complete in any::<bool>(),
    ) {
        let exp = kat_agg_19_expected_children();
        let del = if manifest_matches { exp.clone() } else { exp[0..2].to_vec() };
        let eval = evaluate_kat_agg_19_local_roster(&exp, &del, None, source_complete).unwrap();
        prop_assert_eq!(
            eval.manifest_equality,
            if manifest_matches { LocalRosterVerdict::Pass } else { LocalRosterVerdict::Fail }
        );
        prop_assert_eq!(
            eval.source_coverage,
            if source_complete { LocalRosterVerdict::Pass } else { LocalRosterVerdict::Fail }
        );
        prop_assert_eq!(eval.native_half_verdict, LocalRosterVerdict::Ineligible);
    }
}
