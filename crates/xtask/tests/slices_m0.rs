//! `BD-054` (`INT-SLICE-001..005`) unit tests, single-owner checks, and all 4 required property tests.

use std::fs;
use std::path::PathBuf;

use fquarry_core::money::ExactRatio;
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::WireDigest;
use proptest::prelude::*;
use xtask::canonical::Digest;
use xtask::slices::{
    M0_SLICE_IDS, SliceRefusal, SliceRosterSpec, TicketRevisionEntry, conserve_parcel_mass,
    int_slice_001_fixture_bytes, price_quantity_on_basis, reconcile_ticket_population,
    run_all_m0_slices, run_int_slice_001, run_int_slice_002, run_int_slice_003, run_int_slice_004,
    run_int_slice_005, validate_slice_link_order,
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
    // INT-SLICE-001: USGS MCS 2025 $18.50/metric ton, no short-ton conversion, CAS tamper -> REF-267 exit 8.
    let raw = int_slice_001_fixture_bytes();
    let d = wire_digest_of(&raw);
    let s1 = run_int_slice_001(Some(&raw), &d).expect("slice 001");
    assert_eq!(s1.value_usd_per_metric_ton, "18.50");
    assert_eq!(s1.unit_as_published, "metric_ton");
    assert_eq!(s1.licence_tier, "T1PublicDomain");
    let mut bad = raw.clone();
    bad[5] ^= 0x01;
    assert!(matches!(
        run_int_slice_001(Some(&bad), &d),
        Err(SliceRefusal { refusal_code: "FQUARRY-REF-267", exit_code: 8, .. })
    ));
    assert!(matches!(
        run_int_slice_001(None, &d),
        Err(SliceRefusal { refusal_code: "FQUARRY-REF-267", exit_code: 8, .. })
    ));

    // INT-SLICE-002: 25 st @ 4% water -> 24 dry + 1 water, $450.00 (45000 minor), NotBookedInFA, idempotent retry.
    let s2 = run_int_slice_002().expect("slice 002");
    assert!(s2.mass_conserved_exact);
    assert_eq!(s2.invoice_minor_units, 45_000);
    assert!(!s2.retry_added_second_effect);
    assert_eq!(s2.book_status, "NotBookedInFA");

    // INT-SLICE-003: 50 st -> 48 st, adj -$36.00 (-3600), net $864.00 (86400), 73 st REF-101, alias exit 4.
    let s3 = run_int_slice_003().expect("slice 003");
    assert_eq!(s3.initial_population_centi_st, 5_000);
    assert_eq!(s3.reconciled_population_centi_st, 4_800);
    assert!(s3.original_kept_and_linked);
    assert_eq!(s3.adjustment_minor_units, -3_600);
    assert_eq!(s3.net_cash_minor_units, 86_400);
    assert!(s3.double_count_refused_ref_101);
    assert!(s3.unresolved_alias_degraded_exit_4);

    // INT-SLICE-004: KA-AGG-26 static DecisionCard (no-test $200, with-test $110, reduction $90, cost $50).
    let s4 = run_int_slice_004().expect("slice 004");
    assert_eq!(s4.card.evaluation.no_test_worst_state_regret.minor_units(), 20_000);
    assert_eq!(
        s4.card.evaluation.test_then_act_worst_state_expected_regret.minor_units(),
        11_000
    );
    assert_eq!(s4.card.evidence_cost.value_of_evidence.minor_units(), 9_000);
    assert!(!s4.card.authority.confers_side_effect_authority);
    assert!(s4.missing_witness_refused);
    assert!(s4.missing_cost_refused);

    // INT-SLICE-005: FIFO 45 vs ready-first 20, paired delta -25, tamper controls exit 8, INV-P1 clean.
    let s5 = run_int_slice_005().expect("slice 005");
    assert_eq!(s5.fifo_arm.total_waiting_truck_minutes, 45);
    assert_eq!(s5.ready_first_arm.total_waiting_truck_minutes, 20);
    assert_eq!(s5.paired_delta_truck_minutes, -25);
    assert!(s5.dropped_arm_refused_exit_8);
    assert!(s5.swapped_cut_refused_exit_8);
    assert!(s5.sealed_readiness_absent_from_trace);

    // Combined runner & link-roster validator.
    let summary = run_all_m0_slices(Digest::of_domain_bytes("build", b"m0"));
    assert!(summary.all_passed);
    let ids: Vec<&str> = summary.slices.iter().map(|s| s.slice_id.as_str()).collect();
    assert_eq!(ids, M0_SLICE_IDS);
}

#[test]
fn slice_roster_loader_rejects_missing_reordered_or_duplicate_links_and_single_type_owners() {
    let roster = SliceRosterSpec {
        slice_id: "INT-SLICE-002".into(),
        expected_links: vec!["a".into(), "b".into(), "c".into()],
    };
    assert!(validate_slice_link_order(&roster, &["a".into(), "b".into(), "c".into()]).is_ok());
    assert!(validate_slice_link_order(&roster, &["a".into(), "c".into()]).is_err()); // missing
    assert!(validate_slice_link_order(&roster, &["a".into(), "c".into(), "b".into()]).is_err()); // reordered
    assert!(validate_slice_link_order(&roster, &["a".into(), "b".into(), "b".into()]).is_err()); // duplicate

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
        // Exact minor units numerator = (wet_centi_st * rate_cents) / 100 with banker's HalfEven rounding!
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

    /// Property (d) (`INV-P5`): slice verdicts and output digests are invariant under rerun on the
    /// same build digest and inputs.
    #[test]
    fn prop_slice_verdicts_invariant_under_rerun(seed in any::<u64>()) {
        let bd = Digest::of_domain_bytes("build.prop", &seed.to_be_bytes());
        let r1 = run_all_m0_slices(bd);
        let r2 = run_all_m0_slices(bd);
        prop_assert_eq!(r1, r2);
    }
}

#[test]
fn pass1_audit_regressions_honest_synthetic_flag_and_supersession_cycles_and_forged_card_flags() {
    // 1. In-crate fixture INT-SLICE-001 MUST honestly report synthetic == true (ANTI-4 / RH-2)!
    let summary = run_all_m0_slices(Digest::of_domain_bytes("build", b"audit-pass1"));
    assert!(summary.slices[0].synthetic);

    // 2. Dangling supersedes target refuses REF-101!
    let dangling = vec![TicketRevisionEntry {
        ticket_activity_id: "tkt:1".into(),
        revision_id: "rev:2".into(),
        supersedes: Some("rev:nonexistent".into()),
        wet_centi_st: 2_300,
        unresolved_alias: false,
    }];
    assert!(reconcile_ticket_population(&dangling, false).is_err());

    // 3. Supersession cycle refuses REF-101!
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
    assert!(reconcile_ticket_population(&cycle, false).is_err());

    // 4. DecisionCard rejects invalid accuracy range and side-effect authority (`ADJ-P-4`).
    let mut bad_acc = run_int_slice_004().expect("slice 004").card;
    bad_acc.evidence_cost.accuracy = ExactRatio::new(105, 100).expect("105%");
    assert_eq!(
        bad_acc.validate(),
        Err(fquarry_core::contract::DecisionCardError::InvalidAccuracyRange)
    );
    let mut bad_auth = run_int_slice_004().expect("slice 004").card;
    bad_auth.authority.confers_side_effect_authority = true;
    assert_eq!(
        bad_auth.validate(),
        Err(fquarry_core::contract::DecisionCardError::SideEffectAuthorityForbidden)
    );
}
