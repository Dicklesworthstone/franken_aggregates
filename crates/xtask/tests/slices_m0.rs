//! `BD-054` (`INT-SLICE-001..005`) unit tests, single-owner checks, all 4 required property tests,
//! and planted negatives built directly from review `#43482` Defects #1–#6 and BD-006 Defect #11.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::SigningKey;
use fquarry_core::contract::{DecisionCard, DecisionCardError, EvidenceValueCriterion};
use fquarry_core::data_contract::rights::UnitBasisSpec;
use fquarry_core::money::{ExactRatio, Money};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::exact::{ExactI128, ExactU128};
use fquarry_wire::fa_intent::decode_fa_intent_strict;
use proptest::prelude::*;
use tempfile::tempdir;
use xtask::canonical::{Digest, canonical_json_digest};
use xtask::slices::{
    CapturedRecord, M0_SLICE_IDS, SliceRosterSpec, TicketRevisionEntry, bound_ticket_population,
    compute_real_build_digest, conserve_parcel_mass, m0_slice_roster, price_quantity_on_basis,
    reconcile_ticket_population, run_all_m0_slices, run_int_slice_001, run_int_slice_002,
    run_int_slice_003, run_int_slice_004, run_int_slice_005, run_parcel_to_cash,
    run_slice_negative_control, validate_slice_link_order, verify_paired_arms,
    write_invented_record,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn adoption_path(record: &CapturedRecord) -> PathBuf {
    let name = format!("{}.json", record.receipt.as_str());
    record.store.join("adoptions/usgs.mis_conagg").join(name)
}

fn edit_adoption(record: &CapturedRecord, from: &str, to: &str) {
    let path = adoption_path(record);
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from}");
    fs::write(path, text.replace(from, to)).unwrap();
}

/// The invented record with the label of a capture, in a test's own folder. It shows that the links
/// work. Only the end-to-end script runs the slice on a report from the USGS.
fn relabelled_record(store: &Path) -> CapturedRecord {
    let record = write_invented_record(store).unwrap();
    edit_adoption(&record, "\"SyntheticFixture\"", "\"RealPublicCapture\"");
    record
}

#[test]
fn slice_001_needs_every_piece_of_a_captured_record() {
    let folder = tempdir().unwrap();
    let record = write_invented_record(folder.path()).unwrap();
    let refused = |record: Option<&CapturedRecord>| {
        let e = run_int_slice_001(record).expect_err("the slice has to refuse");
        (e.refusal_code, e.exit_code, e.failing_link)
    };
    let at = |code: &str, link: &str| (format!("FQUARRY-REF-{code}"), 8, link.to_owned());

    assert_eq!(refused(None), at("267", "mirror-cas-store"));
    assert_eq!(refused(Some(&record)), at("259", "dialect-parse-and-cut"));
    edit_adoption(&record, "\"SyntheticFixture\"", "\"RealPublicCapture\"");
    run_int_slice_001(Some(&record)).expect("the relabelled record passes");

    let elsewhere = CapturedRecord {
        store: record.store.clone(),
        receipt: sha256_wire_digest(b"another receipt"),
    };
    assert_eq!(refused(Some(&elsewhere)), at("267", "mirror-cas-store"));

    for (kind, link) in [
        ("objects", "mirror-cas-store"),
        ("terms", "mirror-cas-store"),
        ("rows", "dialect-parse-and-cut"),
    ] {
        let mut stored = fs::read_dir(folder.path().join(kind)).unwrap();
        let path = stored.next().unwrap().unwrap().path();
        let bytes = fs::read(&path).unwrap();
        let mut changed = bytes.clone();
        changed[5] ^= 1;
        fs::write(&path, changed).unwrap();
        assert_eq!(refused(Some(&record)), at("267", link), "{kind} changed");
        fs::remove_file(&path).unwrap();
        assert_eq!(refused(Some(&record)), at("267", link), "{kind} missing");
        fs::write(&path, bytes).unwrap();
    }
    run_int_slice_001(Some(&record)).expect("the restored record passes");
}

#[test]
fn slices_command_takes_a_store_and_a_receipt_together() {
    let folder = tempdir().unwrap();
    let record = relabelled_record(folder.path());
    let (store, receipt) = (record.store.to_str().unwrap(), record.receipt.as_str());
    let root = repo_root();
    let run = |more: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["slices", "--slice", "INT-SLICE-001", "--root"])
            .arg(&root)
            .args(more)
            .output()
            .unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        (output.status.code().unwrap(), text)
    };
    for half in [
        ["--store", store],
        ["--receipt", receipt],
        ["--receipt", "abc"],
    ] {
        assert_eq!(run(&half).0, 2, "{half:?}");
    }
    let (exit, text) = run(&[]);
    let summary: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(exit, 8);
    assert_eq!(
        summary["slices"][0]["first_failing_link"],
        "mirror-cas-store"
    );
    assert_eq!(summary["slices"][0]["synthetic"], true);

    let (exit, text) = run(&["--store", store, "--receipt", receipt]);
    let summary: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(exit, 0, "{text}");
    assert_eq!(summary["slices"][0]["synthetic"], false);
}

#[test]
fn all_five_m0_slices_exact_derivations_and_negative_controls_pass() {
    // INT-SLICE-001: the invented report prints 40 thousand metric tons for Texas and 20 for Ohio.
    let folder = tempdir().unwrap();
    let record = relabelled_record(folder.path());
    let (s1, s1_links) = run_int_slice_001(Some(&record)).expect("slice 001");
    assert_eq!(s1.claim.value, ExactI128(40_000));
    assert_eq!(s1.claim.unit, UnitBasisSpec::Mt);
    assert_eq!(s1.claim.method.printed_in.as_deref(), Some("thousand_mt"));
    assert_eq!(s1.claim.method.rows_total, 2);
    assert_eq!(s1.claim.method.rows_excluded, 1);
    assert_eq!(s1.claim.source.receipt_sha256, record.receipt);
    assert_eq!(
        s1_links,
        m0_slice_roster("INT-SLICE-001").unwrap().expected_links
    );

    // INT-SLICE-002: real Cell reservation + ticket + exact retry + conflict + CAS FA outbox.
    let (s2, s2_links) = run_int_slice_002().expect("slice 002");
    assert!(s2.mass_conserved_exact);
    assert_eq!(s2.invoice_minor_units.value(), 45_000);
    assert_eq!(s2.remaining_physical_centi_st, 7_500);
    assert!(!s2.retry_added_second_effect);
    assert!(s2.conflict_refused);
    assert_eq!(s2.book_status, "NotBookedInFA");
    assert_eq!(s2.fa_outbox_intent.source_root, s2.journal_tip_digest);
    assert!(
        s2.fa_outbox_intent
            .intent_body
            .contains(s2.journal_tip_digest.as_str())
    );
    assert_eq!(
        s2_links,
        m0_slice_roster("INT-SLICE-002").unwrap().expected_links
    );

    // INT-SLICE-003: real Cell correction (original kept) + reconciliation + -$36.00 FA adj intent.
    let (s3, s3_links) = run_int_slice_003().expect("slice 003");
    assert_eq!(s3.initial_population_centi_st, 5_000);
    assert_eq!(s3.reconciled_population_centi_st, 4_800);
    assert!(s3.original_kept_in_journal);
    assert_eq!(s3.custody_physical_after_correction_centi_st, 5_200);
    assert_eq!(s3.custody_reserved_after_correction_centi_st, 200);
    assert_eq!(s3.adjustment_minor_units.value(), -3_600);
    assert_eq!(s3.net_cash_minor_units.value(), 86_400);
    assert_eq!(s3.adjustment_fa_intent.key.part, "002");
    assert_eq!(
        s3.adjustment_fa_intent.source_root,
        s3.custody_journal_tip_digest
    );
    assert!(s3.double_count_refused_ref_101);
    assert!(s3.partial_cycle_refused_ref_101);
    // One load of 25.00 st if the two names are one, 50.00 st if they are two.
    assert_eq!(s3.aliased_tickets.lower_centi_st, 2_500);
    assert_eq!(s3.aliased_tickets.upper_centi_st, 5_000);
    assert_eq!(s3.aliased_tickets.exit_code, 4);
    assert_eq!(s3.aliased_tickets.reasons.len(), 1);
    assert_eq!(
        s3_links,
        m0_slice_roster("INT-SLICE-003").unwrap().expected_links
    );

    // INT-SLICE-004: KA-AGG-26 static DecisionCard + hardened validate().
    let (s4, s4_links) = run_int_slice_004().expect("slice 004");
    assert_eq!(
        s4.card.evaluation.no_test_worst_state_regret.minor_units(),
        20_000
    );
    assert_eq!(
        s4.card
            .evaluation
            .test_then_act_worst_state_expected_regret
            .minor_units(),
        11_000
    );
    assert_eq!(s4.card.evidence_cost.value_of_evidence.minor_units(), 9_000);
    assert!(!s4.card.authority.confers_side_effect_authority);
    assert!(s4.missing_witness_refused);
    assert!(s4.missing_cost_refused);
    assert!(s4.forged_residual_regret_refused);
    assert!(s4.negative_cost_refused);
    assert!(s4.unknown_adverse_action_refused);
    assert_eq!(
        s4_links,
        m0_slice_roster("INT-SLICE-004").unwrap().expected_links
    );

    // INT-SLICE-005: real SealerEngine paired trial + Ed25519 attestations + ReleaseProjection.
    let (s5, s5_links) = run_int_slice_005().expect("slice 005");
    assert_eq!(s5.fifo_arm.total_waiting_truck_minutes, 45);
    assert_eq!(s5.ready_first_arm.total_waiting_truck_minutes, 20);
    assert_eq!(s5.paired_delta_truck_minutes, -25);
    assert_eq!(s5.attested_score_delta_units, 30);
    assert!(s5.auditor_replay_matched);
    assert!(s5.host_import_rejected_ref_601);
    assert!(s5.dropped_arm_refused_exit_8);
    assert!(s5.swapped_cut_refused_exit_8);
    assert!(s5.swapped_order_refused_exit_8);
    assert!(s5.wrong_key_refused_exit_8);
    assert!(s5.tampered_score_refused_exit_8);
    assert!(s5.sealed_secrets_absent_from_release);
    assert_eq!(
        s5_links,
        m0_slice_roster("INT-SLICE-005").unwrap().expected_links
    );

    // Combined runner & link-roster validator.
    let bd = compute_real_build_digest(&repo_root()).expect("real build digest");
    let summary = run_all_m0_slices(bd, Some(&record));
    assert!(summary.all_passed);
    let ids: Vec<&str> = summary.slices.iter().map(|s| s.slice_id.as_str()).collect();
    assert_eq!(ids, M0_SLICE_IDS);
}

#[test]
fn another_slate_changes_every_later_link_of_slice_002() {
    // 30 st at 5 % water hold 30 * 0.05 = 1.5 st of it. The 10 st from before stay, and 30 * $18.00 = $540.00.
    let (slice, links) = run_parcel_to_cash(3_000, 500, 1_000).expect("another parcel");
    assert_eq!(
        [&slice.wet_st, &slice.dry_st, &slice.water_st],
        ["30/1", "57/2", "3/2"]
    );
    assert_eq!(slice.remaining_physical_centi_st, 1_000);
    assert_eq!(slice.invoice_minor_units.value(), 54_000);
    let body: serde_json::Value =
        serde_json::from_str(&slice.fa_outbox_intent.intent_body).expect("intent body");
    assert_eq!(
        body,
        serde_json::json!({
            "amount_minor_units": "54000",
            "book_status": "NotBookedInFA",
            "currency": "USD",
            "effect_key": "eff:m0:slice-002:ticket-0001",
            "journal_tip": slice.journal_tip_digest.as_str(),
            "remaining_physical_centi_st": "1000",
            "synthetic": true,
        })
    );
    assert_eq!(
        links,
        m0_slice_roster("INT-SLICE-002").unwrap().expected_links
    );

    let (fixture, _) = run_int_slice_002().expect("the fixture");
    assert_ne!(slice.journal_tip_digest, fixture.journal_tip_digest);
    assert_ne!(
        slice.fa_outbox_intent.gross_fold,
        fixture.fa_outbox_intent.gross_fold
    );

    // A parcel of nothing but water has no dry solids to conserve.
    let refused = run_parcel_to_cash(2_500, 10_000, 0).unwrap_err();
    assert_eq!(
        (refused.refusal_code.as_str(), refused.exit_code),
        ("FQUARRY-REF-102", 3)
    );
    assert_eq!(refused.failing_link, "fixture-slate-mass");
    assert!(refused.completed_links.is_empty());
}

#[test]
fn planted_negatives_for_bd054_defects_1_through_6_and_bd006_defect_11() {
    // Defect #1a: INT-SLICE-001 output_digest MUST actually hash Slice001Result (NEVER constant empty digest!).
    let bd = Digest::of_domain_bytes("build.test", b"def1");
    let folder = tempdir().unwrap();
    let record = relabelled_record(folder.path());
    let summary = run_all_m0_slices(bd, Some(&record));
    let empty_fallback = Digest::of_domain_bytes("slice001", b"");
    assert_ne!(
        summary.slices[0].output_digest, empty_fallback,
        "INT-SLICE-001 output_digest must never fall back to constant empty-bytes digest"
    );
    let (res1, _) = run_int_slice_001(Some(&record)).unwrap();
    let expected_s1_digest =
        canonical_json_digest(&res1).expect("Slice001Result must canonicalize cleanly under JCS");
    assert_eq!(summary.slices[0].output_digest, expected_s1_digest);
    edit_adoption(&record, "1795996800000000000", "1795996800000000001");
    let (res_alt, _) = run_int_slice_001(Some(&record)).unwrap();
    let alt_digest = canonical_json_digest(&res_alt).unwrap();
    assert_ne!(
        expected_s1_digest, alt_digest,
        "another capture time must change output_digest"
    );

    // Defect #1b: real build_digest MUST change when a workspace source file changes!
    let ws = tempdir().unwrap();
    fs::create_dir_all(ws.path().join("crates/demo")).unwrap();
    fs::write(ws.path().join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(
        ws.path().join("crates/demo/lib.rs"),
        "pub fn v() -> u32 { 1 }\n",
    )
    .unwrap();
    let d1 = compute_real_build_digest(ws.path()).unwrap();
    fs::write(
        ws.path().join("crates/demo/lib.rs"),
        "pub fn v() -> u32 { 2 }\n",
    )
    .unwrap();
    let d2 = compute_real_build_digest(ws.path()).unwrap();
    assert_ne!(d1, d2, "build_digest must reflect real source-tree changes");

    // Defect #2 + #6: G-DATA-LIC rejects T2 without FMT-NOTICE-1 (REF-253) and T4Banned (REF-251),
    // AND reports ONLY completed links! T3 is tested beside the slice; the registry supplies the tier.
    for (control, exp_code) in [
        ("slice001-t2-no-notice", "FQUARRY-REF-253"),
        ("slice001-t4-banned", "FQUARRY-REF-251"),
    ] {
        let err = run_slice_negative_control(control).expect_err(control);
        assert_eq!(err.refusal_code, exp_code, "{control}: {err:?}");
        assert_eq!(err.exit_code, 7);
        assert_eq!(err.failing_link, "data-contract-licence");
        assert_eq!(err.completed_links, vec!["mirror-cas-store".to_owned()]);
    }

    // Defect #4a: `include_superseded_raw == true` MUST NOT fabricate FQUARRY-REF-101 when
    // PopulationManifest::digest() genuinely succeeds (unique activities return Ok(5000))!
    let unique_entries = vec![
        TicketRevisionEntry {
            ticket_activity_id: "tkt:unique:1".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:unique:2".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
        },
    ];
    assert_eq!(
        reconcile_ticket_population(&unique_entries, true),
        Ok(5_000),
        "include_superseded_raw must not manufacture REF-101 when PopulationManifest accepts unique activities"
    );

    // Defect #4b: Partial cycle (cycle on tkt:1 alongside active tkt:2) MUST refuse REF-101!
    let partial_cycle_err =
        run_slice_negative_control("slice003-partial-cycle").expect_err("partial cycle must fail");
    assert_eq!(partial_cycle_err.refusal_code, "FQUARRY-REF-101");
    assert_eq!(partial_cycle_err.exit_code, 3);

    // Defect #4c: Supersession fork (rev:2 and rev:3 both superseding rev:1) MUST refuse REF-101!
    let fork = vec![
        TicketRevisionEntry {
            ticket_activity_id: "tkt:fork".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:fork".into(),
            revision_id: "rev:2".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_300,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:fork".into(),
            revision_id: "rev:3".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_200,
        },
    ];
    assert!(matches!(
        reconcile_ticket_population(&fork, false),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-101" && e.exit_code == 3
    ));

    // Defect #5: verify_paired_arms rejects wrong sealer key, tampered score, swapped arm order,
    // and secret-token leaks into ReleaseProjection!
    let (s5, _) = run_int_slice_005().expect("slice 005");
    let vk = SigningKey::from_bytes(&[0x55u8; 32]).verifying_key();
    let wrong_vk = SigningKey::from_bytes(&[0x11u8; 32]).verifying_key();
    assert!(matches!(
        verify_paired_arms(&[s5.fifo_arm.clone(), s5.ready_first_arm.clone()], &s5.paired_cut_id, &wrong_vk, &[]),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-232" && e.exit_code == 8
    ));
    assert!(matches!(
        verify_paired_arms(&[s5.ready_first_arm.clone(), s5.fifo_arm.clone()], &s5.paired_cut_id, &vk, &[]),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-232" && e.exit_code == 8
    ));
    let mut tampered = s5.ready_first_arm.clone();
    tampered.attestation.public_score_units = ExactU128(12345);
    assert!(matches!(
        verify_paired_arms(&[s5.fifo_arm.clone(), tampered], &s5.paired_cut_id, &vk, &[]),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-232" && e.exit_code == 8
    ));
    // Secret leak token check: injecting a secret token into ReleaseProjection public_observable_code -> REF-601!
    let mut leaked = s5.fifo_arm.clone();
    leaked.release.public_observable_code = "a_rdy=20,b_rdy=0".into();
    assert!(matches!(
        verify_paired_arms(&[leaked, s5.ready_first_arm], &s5.paired_cut_id, &vk, &["a_rdy=20"]),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-601" && e.exit_code == 8
    ));

    // Defect #11: DecisionCard::validate rejects WorstRealization forged VoE & negative cost & bad residual!
    let (s4, _) = run_int_slice_004().expect("slice 004");
    let mut worst_forged = s4.card.clone();
    worst_forged.evidence_cost.criterion = EvidenceValueCriterion::WorstRealization;
    worst_forged.evidence_cost.value_of_evidence = Money::from_minor_units(
        s4.card
            .evaluation
            .no_test_worst_state_regret
            .basis()
            .clone(),
        777_700,
    );
    assert!(matches!(
        worst_forged.validate(),
        Err(DecisionCardError::InconsistentRegretReduction { .. })
    ));
}

#[test]
fn slice_roster_loader_rejects_missing_reordered_or_duplicate_links_and_single_type_owners() {
    let roster = SliceRosterSpec {
        slice_id: "INT-SLICE-002".into(),
        expected_links: vec!["a".into(), "b".into(), "c".into()],
    };
    assert!(validate_slice_link_order(&roster, &["a".into(), "b".into(), "c".into()]).is_ok());
    assert!(validate_slice_link_order(&roster, &["a".into(), "c".into()]).is_err());
    assert!(validate_slice_link_order(&roster, &["a".into(), "c".into(), "b".into()]).is_err());
    assert!(validate_slice_link_order(&roster, &["a".into(), "b".into(), "b".into()]).is_err());

    // The bead's code defines no intent or card type of its own: what the slices make is BD-003's and BD-006's.
    for file in [
        "crates/xtask/src/slices.rs",
        "crates/xtask/examples/int_slices_case.rs",
    ] {
        let source = fs::read_to_string(repo_root().join(file)).expect(file);
        for owned in [
            "struct FaIntentEnvelope",
            "struct DecisionCard",
            "struct PostSlotKey",
            "enum EvidenceValueCriterion",
        ] {
            assert!(!source.contains(owned), "{file} has its own `{owned}`");
        }
    }
    let budget = DecodeBudget::standard();
    let (parcel, _) = run_int_slice_002().expect("slice 002");
    let intent = parcel.fa_outbox_intent;
    let bytes = intent.to_canonical_jcs_bytes(budget).expect("intent bytes");
    assert_eq!(
        decode_fa_intent_strict(&bytes, budget).expect("an FaIntentEnvelope"),
        (intent, bytes)
    );
    let (decision, _) = run_int_slice_004().expect("slice 004");
    let bytes = to_jcs_bytes(&decision.card, budget).expect("card bytes");
    let (card, canonical): (DecisionCard, _) =
        from_strict_json(&bytes, budget).expect("a DecisionCard");
    card.validate().expect("a valid card");
    assert_eq!((card, canonical), (decision.card, bytes));
}

proptest! {
    /// Property (a): mass is conserved (`dry + water == wet`) for any wet mass 1–60 st
    /// in 0.01-st quanta (`100..=6000`) and water fraction 0–12% by wet mass (`0..=1200` bps).
    #[test]
    fn prop_mass_conserved_for_any_parcel(
        wet_centi_st in 100u64..=6_000u64,
        water_bps in 0u64..=1_200u64,
    ) {
        let pair = conserve_parcel_mass(wet_centi_st, water_bps).expect("conserve mass");
        let wet = pair.wet().quantity.amount();
        let dry = pair.dry().quantity.amount();
        let water = pair.water_amount();
        prop_assert_eq!(dry.checked_add(water).expect("add"), wet);
    }

    /// Property (b): counted population equals the sum of the latest revision of each distinct
    /// ticket and never double counts (1–20 tickets, each with a chain of 0–3 linked corrections). While two of
    /// the tickets may be one load, that sum is the upper bound, and the lower one lacks the heavier.
    #[test]
    fn prop_counted_population_equals_latest_revisions_never_double_counts(
        tickets in prop::collection::vec(prop::collection::vec(100u64..=6_000u64, 1..=4), 1..=20),
        alias in prop::option::of(any::<(prop::sample::Index, prop::sample::Index)>()),
    ) {
        let mut entries = Vec::new();
        let mut latest = Vec::new();
        for (idx, weights) in tickets.iter().enumerate() {
            for (revision, weight) in weights.iter().enumerate() {
                entries.push(TicketRevisionEntry {
                    ticket_activity_id: format!("tkt:prop:{idx}"),
                    revision_id: format!("rev:{revision}"),
                    supersedes: revision.checked_sub(1).map(|earlier| format!("rev:{earlier}")),
                    wet_centi_st: *weight,
                });
            }
            latest.push(weights[weights.len() - 1]);
        }
        let expected_sum: u64 = latest.iter().sum();
        let reconciled = reconcile_ticket_population(&entries, false).expect("reconcile");
        prop_assert_eq!(reconciled, expected_sum);

        let pair = alias.map(|(a, b)| (a.index(latest.len()), b.index(latest.len())));
        if let Some((a, b)) = pair.filter(|(a, b)| a != b) {
            let names = [a, b].map(|idx| format!("tkt:prop:{idx}"));
            let bounded = bound_ticket_population(&entries, &[[names[0].as_str(), names[1].as_str()]])
                .expect("bounds");
            prop_assert_eq!(bounded.lower_centi_st, expected_sum - latest[a].max(latest[b]));
            prop_assert_eq!(bounded.upper_centi_st, expected_sum);
            prop_assert_eq!(bounded.exit_code, 4);
        }
    }

    /// Property (c): invoice cents equal BD-005 HalfEven rounding of exact quantity * rate
    /// applied once at the posting boundary (rates $0.01–$100.00/st, quantities 1–60 st).
    #[test]
    fn prop_invoice_cents_equal_exact_half_even_posting_once(
        wet_centi_st in 100u64..=6_000u64,
        rate_cents in 1i128..=10_000i128,
    ) {
        let basis = QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::ShippedExternal,
        };
        let qty = Qty::with_basis(ExactRatio::new(wet_centi_st as i128, 100).expect("r"), basis);
        let posted = price_quantity_on_basis(&qty, rate_cents, basis).expect("price");
        let num = (wet_centi_st as i128) * rate_cents;
        let q = num / 100;
        let rem = num % 100;
        let expected_cents = if rem < 50 {
            q
        } else if rem > 50 {
            q + 1
        } else if q % 2 == 0 {
            q
        } else {
            q + 1
        };
        prop_assert_eq!(posted.minor_units(), expected_cents);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Property (d) (`INV-P5`): slice verdicts and output digests are invariant under rerun on the
    /// same build digest and inputs, and every slice passes.
    #[test]
    fn prop_slice_verdicts_invariant_under_rerun(seed in any::<u64>()) {
        let bd = Digest::of_domain_bytes("build.prop", &seed.to_be_bytes());
        let folder = tempdir().unwrap();
        let record = relabelled_record(folder.path());
        let r1 = run_all_m0_slices(bd, Some(&record));
        let r2 = run_all_m0_slices(bd, Some(&record));
        prop_assert!(r1.all_passed);
        prop_assert_eq!(r1, r2);
    }
}

#[test]
fn pass1_audit_regressions_honest_synthetic_flag_and_supersession_cycles_and_forged_card_flags() {
    // Without a captured record the first slice fails, and the other four keep their own verdicts.
    let summary = run_all_m0_slices(Digest::of_domain_bytes("build", b"audit-pass1"), None);
    assert!(!summary.all_passed);
    assert_eq!(summary.slices[0].disposition, "Fail");
    assert!(summary.slices.iter().all(|slice| slice.synthetic));
    let others = &summary.slices[1..];
    assert!(
        others
            .iter()
            .all(|slice| slice.disposition == "PassSelfVerified")
    );

    let dangling = vec![TicketRevisionEntry {
        ticket_activity_id: "tkt:1".into(),
        revision_id: "rev:2".into(),
        supersedes: Some("rev:nonexistent".into()),
        wet_centi_st: 2_300,
    }];
    assert!(matches!(
        reconcile_ticket_population(&dangling, false),
        Err(e) if e.exit_code == 3
    ));

    let cycle = vec![
        TicketRevisionEntry {
            ticket_activity_id: "tkt:1".into(),
            revision_id: "rev:1".into(),
            supersedes: Some("rev:2".into()),
            wet_centi_st: 2_500,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:1".into(),
            revision_id: "rev:2".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_300,
        },
    ];
    assert!(matches!(
        reconcile_ticket_population(&cycle, false),
        Err(e) if e.exit_code == 3
    ));

    let mut bad_acc = run_int_slice_004().expect("slice 004").0.card;
    bad_acc.evidence_cost.accuracy = ExactRatio::new(105, 100).expect("105%");
    assert_eq!(
        bad_acc.validate(),
        Err(DecisionCardError::InvalidAccuracyRange)
    );
    let mut bad_auth = run_int_slice_004().expect("slice 004").0.card;
    bad_auth.authority.confers_side_effect_authority = true;
    assert_eq!(
        bad_auth.validate(),
        Err(DecisionCardError::SideEffectAuthorityForbidden)
    );
}
