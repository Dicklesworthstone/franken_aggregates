//! `BD-054` (`INT-SLICE-001..005`) unit tests, single-owner checks, all 4 required property tests,
//! and planted negatives built directly from review `#43482` Defects #1–#6 and BD-006 Defect #11.

use std::fs;
use std::path::PathBuf;

use ed25519_dalek::SigningKey;
use fquarry_core::contract::{DecisionCardError, EvidenceValueCriterion};
use fquarry_core::money::{ExactRatio, Money};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::ExactU128;
use proptest::prelude::*;
use tempfile::tempdir;
use xtask::canonical::{Digest, canonical_json_digest};
use xtask::slices::{
    M0_SLICE_IDS, SliceRosterSpec, TicketRevisionEntry, compute_real_build_digest,
    conserve_parcel_mass, int_slice_001_fixture_bytes, m0_slice_roster, price_quantity_on_basis,
    reconcile_ticket_population, run_all_m0_slices, run_int_slice_001, run_int_slice_002,
    run_int_slice_003, run_int_slice_004, run_int_slice_005, run_slice_negative_control,
    validate_slice_link_order, verify_paired_arms,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn wire_digest_of(bytes: &[u8]) -> WireDigest {
    let hex = blake3::hash(bytes).to_hex().to_string();
    WireDigest::parse_hex(&hex).expect("valid digest")
}

#[test]
fn all_five_m0_slices_exact_derivations_and_negative_controls_pass() {
    // INT-SLICE-001: USGS MCS 2025 CSV dialect -> CasStore -> G-DATA-LIC -> EvidenceCut -> Claim -> CAS receipt.
    let raw = int_slice_001_fixture_bytes();
    let d = wire_digest_of(&raw);
    let (s1, s1_links) = run_int_slice_001(Some(&raw), &d).expect("slice 001");
    assert_eq!(s1.value_usd_per_metric_ton, "18.50");
    assert_eq!(s1.unit_as_published, "metric_ton");
    assert_eq!(s1.licence_tier, "T1PublicDomain");
    assert_eq!(s1.value_state, "Known");
    assert_eq!(
        s1_links,
        m0_slice_roster("INT-SLICE-001").unwrap().expected_links
    );
    let mut bad = raw.clone();
    bad[5] ^= 0x01;
    assert!(matches!(
        run_int_slice_001(Some(&bad), &d),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-267" && e.exit_code == 8
    ));
    assert!(matches!(
        run_int_slice_001(None, &d),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-267" && e.exit_code == 8
    ));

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
    assert!(s3.unresolved_alias_degraded_exit_4);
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
    let summary = run_all_m0_slices(bd);
    assert!(summary.all_passed);
    let ids: Vec<&str> = summary.slices.iter().map(|s| s.slice_id.as_str()).collect();
    assert_eq!(ids, M0_SLICE_IDS);
}

#[test]
fn planted_negatives_for_bd054_defects_1_through_6_and_bd006_defect_11() {
    // Defect #1a: INT-SLICE-001 output_digest MUST actually hash Slice001Result (NEVER constant empty digest!).
    let bd = Digest::of_domain_bytes("build.test", b"def1");
    let summary = run_all_m0_slices(bd);
    let empty_fallback = Digest::of_domain_bytes("slice001", b"");
    assert_ne!(
        summary.slices[0].output_digest, empty_fallback,
        "INT-SLICE-001 output_digest must never fall back to constant empty-bytes digest"
    );
    let raw1 = int_slice_001_fixture_bytes();
    let (res1, _) = run_int_slice_001(Some(&raw1), &wire_digest_of(&raw1)).unwrap();
    let expected_s1_digest =
        canonical_json_digest(&res1).expect("Slice001Result must canonicalize cleanly under JCS");
    assert_eq!(summary.slices[0].output_digest, expected_s1_digest);
    let raw_alt = String::from_utf8(raw1)
        .unwrap()
        .replace(",1850,", ",1950,")
        .into_bytes();
    let (res_alt, _) = run_int_slice_001(Some(&raw_alt), &wire_digest_of(&raw_alt)).unwrap();
    let alt_digest = canonical_json_digest(&res_alt).unwrap();
    assert_ne!(
        expected_s1_digest, alt_digest,
        "changing Slice001Result price must change output_digest"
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

    // Defect #2 + #6: G-DATA-LIC rejects T2 without FMT-NOTICE-1 (REF-253), T3 (REF-264),
    // T4Banned (REF-251), and unknown tier string (REF-251), AND reports ONLY completed links!
    for (tier_str, exp_code, exp_exit) in [
        ("T2OpenAttribution", "FQUARRY-REF-253", 7u8),
        ("T3IsolatedOrFactsOnly", "FQUARRY-REF-264", 7u8),
        ("T4Banned", "FQUARRY-REF-251", 7u8),
        ("NotATier", "FQUARRY-REF-251", 7u8),
    ] {
        let csv = String::from_utf8(int_slice_001_fixture_bytes())
            .unwrap()
            .replace("T1PublicDomain", tier_str)
            .into_bytes();
        let err = run_int_slice_001(Some(&csv), &wire_digest_of(&csv))
            .expect_err(&format!("tier {tier_str} must refuse"));
        assert_eq!(err.refusal_code, exp_code, "tier={tier_str}: {err:?}");
        assert_eq!(err.exit_code, exp_exit);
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
            unresolved_alias: false,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:unique:2".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
            unresolved_alias: false,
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
            unresolved_alias: false,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:fork".into(),
            revision_id: "rev:2".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_300,
            unresolved_alias: false,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:fork".into(),
            revision_id: "rev:3".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_200,
            unresolved_alias: false,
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

    // AC #10: confirm `slices.rs` defines NO local `FaIntentEnvelope` or `DecisionCard` type!
    let slices_src =
        fs::read_to_string(repo_root().join("crates/xtask/src/slices.rs")).expect("read slices.rs");
    assert!(!slices_src.contains("struct FaIntentEnvelope"));
    assert!(!slices_src.contains("struct DecisionCard"));
    assert!(!slices_src.contains("struct PostSlotKey"));
    assert!(!slices_src.contains("enum EvidenceValueCriterion"));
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
    /// ticket and never double counts (1–20 tickets with optional linked revisions).
    #[test]
    fn prop_counted_population_equals_latest_revisions_never_double_counts(
        tickets in prop::collection::vec((100u64..=6_000u64, prop::option::of(100u64..=6_000u64)), 1..=20)
    ) {
        let mut entries = Vec::new();
        let mut expected_sum: u64 = 0;
        for (idx, (orig_mass, maybe_rev)) in tickets.iter().enumerate() {
            let act = format!("tkt:prop:{idx}");
            entries.push(TicketRevisionEntry {
                ticket_activity_id: act.clone(),
                revision_id: "rev:1".into(),
                supersedes: None,
                wet_centi_st: *orig_mass,
                unresolved_alias: false,
            });
            if let Some(rev_mass) = maybe_rev {
                entries.push(TicketRevisionEntry {
                    ticket_activity_id: act,
                    revision_id: "rev:2".into(),
                    supersedes: Some("rev:1".into()),
                    wet_centi_st: *rev_mass,
                    unresolved_alias: false,
                });
                expected_sum += *rev_mass;
            } else {
                expected_sum += *orig_mass;
            }
        }
        let reconciled = reconcile_ticket_population(&entries, false).expect("reconcile");
        prop_assert_eq!(reconciled, expected_sum);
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
        let r1 = run_all_m0_slices(bd);
        let r2 = run_all_m0_slices(bd);
        prop_assert!(r1.all_passed);
        prop_assert_eq!(r1, r2);
    }
}

#[test]
fn pass1_audit_regressions_honest_synthetic_flag_and_supersession_cycles_and_forged_card_flags() {
    let summary = run_all_m0_slices(Digest::of_domain_bytes("build", b"audit-pass1"));
    assert!(summary.slices[0].synthetic);

    let dangling = vec![TicketRevisionEntry {
        ticket_activity_id: "tkt:1".into(),
        revision_id: "rev:2".into(),
        supersedes: Some("rev:nonexistent".into()),
        wet_centi_st: 2_300,
        unresolved_alias: false,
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
            unresolved_alias: false,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:1".into(),
            revision_id: "rev:2".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_300,
            unresolved_alias: false,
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
