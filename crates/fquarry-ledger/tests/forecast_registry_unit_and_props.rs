//! Unit tests, GATE-FCST-01 controls (P1 + N1–N8), GATE-FCST-03 DOT monitor,
//! shared inferential/alarm type tests, exact-binomial cutoff tests, and property
//! tests for `fquarry-ledger::forecast_registry` (BD-020).

use std::collections::BTreeMap;
use std::num::NonZeroU64;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cas::{CasStore, StoreLimits};
use fquarry_ledger::forecast_registry::{
    AlarmEventSpec, ByteManifestDigest, CalibrationEligibility, CalibrationRecord,
    CalibrationRegistry, ClaimFamilyId, ClaimFamilyRegistry, ClaimFamilySpec,
    COMMITMENT_SIGNING_PURPOSE, EProcessSpec, ExternalAvailabilityBound,
    FORECAST_COMMITMENT_SCHEMA, FORECAST_ROSTER_SCHEMA, ForecastCommitment, ForecastInvestigation,
    InferentialDisposition, IntakeWitnessRecord, LeadClass, MirrorSnapshotOutcome, NullFamilySpec,
    NullScope, OpportunityDisposition, OpportunityRoster, OpportunityRow, RawDay1Tape,
    RawTapeEntry, SelectionCalibrationSupport, SpendEntry, StreamRole, TimeProofSource,
    WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519, WitnessSignature,
    WitnessTrustConfig, alpha_for_index, audit_roster_coverage, binomial_cdf,
    decode_commitment_strict, dot_effective_observations, dot_min_monthly_items,
    dual_chronology_eligible, exact_binomial_cutoff, import_day1_tape_into_cas,
    register_gate_fcst_03_dot_monitor, resolve_against_snapshot, FrozenScoringBaseline,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use proptest::prelude::*;
use tempfile::tempdir;

fn digest_of(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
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

fn fixture_keypair() -> (SigningKey, WitnessTrustConfig) {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let vk = sk.verifying_key();
    let trust = WitnessTrustConfig {
        trust_root_id: "trust.independent.day1.v1".into(),
        witness_principal: "independent-witness-principal".into(),
        verification_endpoint_or_key: format!(
            "{WITNESS_KEY_PREFIX_ED25519}{}",
            hex_encode(vk.as_bytes())
        ),
        synthetic_fixture_only: false,
    };
    (sk, trust)
}

fn build_signed_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    witness_upper_ns: i128,
    deadline_ns: i128,
    disclosure_lo_ns: Option<i128>,
    known_at_upper_ns: Option<i128>,
) -> (RawDay1Tape, WireDigest, WireDigest) {
    let row = OpportunityRow {
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        lane: "RL-AGG-03".into(),
        publisher: "BLS".into(),
        series: "WPU1321".into(),
        period: "2026-12".into(),
        support: "US".into(),
        publisher_unit: "index_points".into(),
        outcome_vintage: "preliminary_first_print".into(),
        coverage: "full".into(),
        missingness_policy: "withheld_never_imputed".into(),
        scoring_baseline: FrozenScoringBaseline {
            baseline_id: "seasonal_persistence_v1".into(),
            scoring_rule: "mae_exact_scaled".into(),
            description: "12-month seasonal persistence".into(),
        },
        lead_class: LeadClass::RegisteredNowcast,
        intake_deadline_ns: PosixNanos(deadline_ns),
        earliest_disclosure_lower_bound_ns: disclosure_lo_ns.map(PosixNanos),
        resolver: "resolver.bls.wpu1321.v1".into(),
        due: true,
    };
    let roster = OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.into(),
        roster_id: "roster.day1.fixture.v1".into(),
        roster_principal: "independent-roster-fixer".into(),
        lanes_file_digest: digest_of(b"lanes-v1"),
        synthetic: false,
        rows: vec![row],
    };
    let (roster_raw_bytes, roster_digest) = roster.canonical_bytes_and_digest().unwrap();

    let dist_bytes = b"{\"median_scaled\":\"31250\"}".to_vec();
    let base_bytes = b"{\"median_scaled\":\"31000\"}".to_vec();
    let input_bytes = b"{\"as_of\":\"2026-11-30\"}".to_vec();

    let commitment = ForecastCommitment {
        schema: FORECAST_COMMITMENT_SCHEMA.into(),
        roster_digest: roster_digest.clone(),
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        author: "forecaster-alpha".into(),
        lane: "RL-AGG-03".into(),
        segment: "seg.2026.q4".into(),
        lead_class: LeadClass::RegisteredNowcast,
        unit: "index_points".into(),
        target_vintage: "preliminary_first_print".into(),
        model: digest_of(b"model-v1"),
        distribution_manifest: ByteManifestDigest::from_bytes(StreamRole::Distribution, &dist_bytes),
        baseline: "seasonal_persistence_v1".into(),
        baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base_bytes),
        input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &input_bytes),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        known_at: ExternalAvailabilityBound {
            lower_bound_ns: Some(PosixNanos(50)),
            upper_bound_ns: known_at_upper_ns.map(PosixNanos),
        },
        resolver: "resolver.bls.wpu1321.v1".into(),
    };
    let (commitment_raw_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();

    let mut witness = IntakeWitnessRecord {
        witness_id: "wit.day1.001".into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: commitment_digest.clone(),
        purpose: COMMITMENT_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(PosixNanos(witness_upper_ns)),
        proof_digest: digest_of(b"rfc3161-proof-bytes"),
        signature: None,
    };
    let preimage = witness.signing_preimage().unwrap();
    let sig = sk.sign(&preimage);
    witness.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sig.to_bytes()),
    });
    let witness_raw_bytes =
        to_jcs_bytes(&witness, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();

    let tape = RawDay1Tape {
        roster_raw_bytes,
        entries: vec![RawTapeEntry {
            commitment_raw_bytes,
            distribution_bytes: dist_bytes,
            baseline_bytes: base_bytes,
            input_bytes,
            witness_raw_bytes,
        }],
        explicit_dispositions: BTreeMap::new(),
        is_original_capture: true,
    };
    (tape, roster_digest, commitment_digest)
}

#[test]
fn commitment_jcs_recomputation_key_order_invariant_and_one_byte_sensitive() {
    let (sk, trust) = fixture_keypair();
    let (tape, _, orig_digest) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let raw = &tape.entries[0].commitment_raw_bytes;

    // Reordered-key JSON copy must yield the EXACT same 32-byte BLAKE3 commitment digest!
    let val: serde_json::Value = serde_json::from_slice(raw).unwrap();
    let mut keys: Vec<(String, serde_json::Value)> = val
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    keys.reverse();
    let mut reordered = String::from("{");
    for (idx, (k, v)) in keys.iter().enumerate() {
        if idx > 0 {
            reordered.push(',');
        }
        reordered.push_str(&format!("\"{k}\":{}", serde_json::to_string(v).unwrap()));
    }
    reordered.push('}');
    let (_, _, reordered_digest) = decode_commitment_strict(reordered.as_bytes()).unwrap();
    assert_eq!(reordered_digest, orig_digest);

    // One-byte change to a bound field (`segment`) changes commitment digest.
    let mut mutated = String::from_utf8(raw.clone()).unwrap();
    mutated = mutated.replacen("seg.2026.q4", "seg.2026.q5", 1);
    let (_, _, mutated_digest) = decode_commitment_strict(mutated.as_bytes()).unwrap();
    assert_ne!(mutated_digest, orig_digest);
}

#[test]
fn gate_fcst_01_controls_p1_n1_through_n8_and_baseline_conflict_221() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.test").unwrap();

    // P1: exact-byte CAS import + first-print resolution -> 1/1 scored & closed_ratio == 1!
    let cas_p1 = CasStore::open(dir.path().join("cas_p1"), StoreLimits::default()).unwrap();
    let (tape_p1, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imported = import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None).unwrap();
    let snap_p1 = MirrorSnapshotOutcome {
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        lane: "RL-AGG-03".into(),
        edition: "preliminary_first_print".into(),
        artifact_digest: digest_of(b"bls-first-print-2026-12"),
        cell: "WPU1321:2026-12".into(),
        publication_witness_id: "pub.bls.2026-12.first".into(),
        earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
        first_print_available: true,
        actual_value_scaled: Some(31_200),
        forecast_value_scaled: Some(31_250),
        baseline_value_scaled: Some(31_000),
        input_ancestor_upper_bound_ns: Some(PosixNanos(90)),
    };
    let receipt_p1 = resolve_against_snapshot(&mut imported, &snap_p1).unwrap();
    assert!(receipt_p1.scored);
    assert_eq!(receipt_p1.closure, OpportunityDisposition::Resolved);
    assert_eq!(receipt_p1.edition, "preliminary_first_print");
    assert_eq!(receipt_p1.abs_error_forecast_scaled, Some(50));
    assert_eq!(receipt_p1.abs_error_baseline_scaled, Some(200));
    let cov_p1 = audit_roster_coverage(&imported, true).unwrap();
    assert!(cov_p1.closed_ratio_equals_one);
    assert_eq!((cov_p1.closed_dispositions, cov_p1.due_roster_rows), (1, 1));

    // --baseline conflict -> FQUARRY-REF-221 (exit 6).
    let err_221 = import_day1_tape_into_cas(
        &cas_p1,
        &tape_p1,
        &trust,
        &cut,
        Some("alternate_comparator_v2"),
    )
    .unwrap_err();
    assert_eq!((err_221.code(), err_221.exit_code()), ("FQUARRY-REF-221", 6));

    // N1: late intake (witness_upper == deadline) -> FQUARRY-REF-308 (exit 8).
    let (tape_n1, _, _) = build_signed_tape(&sk, &trust, 200, 200, Some(300), Some(90));
    let err_n1 = import_day1_tape_into_cas(&cas_p1, &tape_n1, &trust, &cut, None).unwrap_err();
    assert_eq!((err_n1.code(), err_n1.exit_code()), ("FQUARRY-REF-308", 8));

    // N2: valid time proof over different inputs (input stream altered after signing) -> REF-308 (exit 8).
    let (mut tape_n2, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    tape_n2.entries[0].input_bytes = b"{\"as_of\":\"2026-12-99\"}".to_vec();
    let err_n2 = import_day1_tape_into_cas(&cas_p1, &tape_n2, &trust, &cut, None).unwrap_err();
    assert_eq!((err_n2.code(), err_n2.exit_code()), ("FQUARRY-REF-308", 8));

    // N3: valid time proof signed for a DIFFERENT opportunity -> REF-308 (exit 8).
    let (mut tape_n3, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut other_c = String::from_utf8(tape_n3.entries[0].commitment_raw_bytes.clone()).unwrap();
    other_c = other_c.replacen("seg.2026.q4", "seg.other.opp", 1);
    tape_n3.entries[0].commitment_raw_bytes = other_c.into_bytes();
    let err_n3 = import_day1_tape_into_cas(&cas_p1, &tape_n3, &trust, &cut, None).unwrap_err();
    assert_eq!((err_n3.code(), err_n3.exit_code()), ("FQUARRY-REF-308", 8));

    // N4: pre-capture omission (due roster row omitted from entries & dispositions) -> REF-222 (exit 8).
    let (mut tape_n4, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    tape_n4.entries.clear();
    let imported_n4 = import_day1_tape_into_cas(&cas_p1, &tape_n4, &trust, &cut, None).unwrap();
    let err_n4 = audit_roster_coverage(&imported_n4, true).unwrap_err();
    assert_eq!((err_n4.code(), err_n4.exit_code()), ("FQUARRY-REF-222", 8));

    // N5: early publication (slipped release published before forecast intake) -> REF-222 (exit 8).
    let (tape_n5, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(95), Some(80));
    let err_n5 = import_day1_tape_into_cas(&cas_p1, &tape_n5, &trust, &cut, None).unwrap_err();
    assert_eq!((err_n5.code(), err_n5.exit_code()), ("FQUARRY-REF-222", 8));

    // N6: wrong revision (4-month revised edition offered for preliminary target) -> REF-222 (exit 8).
    let mut snap_n6 = snap_p1.clone();
    snap_n6.edition = "revised_4m_print".into();
    let err_n6 = resolve_against_snapshot(&mut imported, &snap_n6).unwrap_err();
    assert_eq!((err_n6.code(), err_n6.exit_code()), ("FQUARRY-REF-222", 8));

    // N7: future ancestor (known_at upper > witness upper) -> REF-222 (exit 8).
    let (tape_n7, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(150));
    let err_n7 = import_day1_tape_into_cas(&cas_p1, &tape_n7, &trust, &cut, None).unwrap_err();
    assert_eq!((err_n7.code(), err_n7.exit_code()), ("FQUARRY-REF-222", 8));

    // N8 (separate control outside 7/7): archive recovery missing first print -> Unresolved, score withheld!
    let mut imported_n8 = import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None).unwrap();
    let mut snap_n8 = snap_p1;
    snap_n8.first_print_available = false;
    let rec_n8 = resolve_against_snapshot(&mut imported_n8, &snap_n8).unwrap();
    assert!(!rec_n8.scored);
    assert_eq!(rec_n8.closure, OpportunityDisposition::Unresolved);
    assert!(rec_n8.abs_error_forecast_scaled.is_none());
}

#[test]
fn shared_types_exact_binomial_cutoffs_and_gate_fcst_03_dot_monitor() {
    // Exact-binomial cutoffs (§11.4, §11.7 acceptance criteria):
    // n=2000, p_bad=0.05 -> j=1: (80, 1/40), j=2: (76, 1/120)
    // n=2000, p_bad=0.07 -> j=1: (117, 1/40), j=2: (112, 1/120)
    let p05 = ExactRatio::reduced(5, 100).unwrap();
    let p07 = ExactRatio::reduced(7, 100).unwrap();
    let (c05_1, a1) = exact_binomial_cutoff(2_000, p05, NonZeroU64::new(1).unwrap()).unwrap();
    let (c05_2, a2) = exact_binomial_cutoff(2_000, p05, NonZeroU64::new(2).unwrap()).unwrap();
    let (c07_1, _) = exact_binomial_cutoff(2_000, p07, NonZeroU64::new(1).unwrap()).unwrap();
    let (c07_2, _) = exact_binomial_cutoff(2_000, p07, NonZeroU64::new(2).unwrap()).unwrap();
    assert_eq!((c05_1, a1.num(), a1.den()), (80, 1, 40));
    assert_eq!((c05_2, a2.num(), a2.den()), (76, 1, 120));
    assert_eq!((c07_1, c07_2), (117, 112));

    // GATE-FCST-03 DOT monitor sizing & KILL-FCST-1
    assert_eq!(dot_min_monthly_items(341.0, 24, 0.05), Some(47));
    assert!(dot_effective_observations(24, 47, 0.05) >= 341.0);
    let monitor = register_gate_fcst_03_dot_monitor(180).unwrap();
    assert_eq!(monitor.lane, "RL-AGG-04");
    assert_eq!(monitor.target_effective_items, 341);
    assert_eq!(monitor.min_monthly_items_required, 47);
    assert_eq!(monitor.first_panel_cutoff_j1, 80);
    assert_eq!(monitor.first_panel_cutoff_j2, 76);
    assert_eq!(monitor.skill_claim_status, "Pending");
    assert!(!monitor.monitor_blocks_milestone);

    // Missing witness blocks prospective score immediately (308/8); unmet target refuses promotion (223/4).
    let err_no_wit = monitor.evaluate_promotion_eligibility(false).unwrap_err();
    assert_eq!((err_no_wit.code(), err_no_wit.exit_code()), ("FQUARRY-REF-308", 8));
    let err_info = monitor.evaluate_promotion_eligibility(true).unwrap_err();
    assert_eq!((err_info.code(), err_info.exit_code()), ("FQUARRY-REF-223", 4));

    // Shared types canonical JCS round-trip & registry checks:
    let (nf_bytes, _) = monitor.null_family.to_canonical_jcs().unwrap();
    let (nf_rt, _): (NullFamilySpec, _) =
        from_strict_json(&nf_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(nf_rt, monitor.null_family);
    assert_eq!(nf_rt.scope, NullScope::UniformOverRegisteredRegimes);

    let (ae_bytes, _) = monitor.alarm_event.to_canonical_jcs().unwrap();
    let (ae_rt, _): (AlarmEventSpec, _) =
        from_strict_json(&ae_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(ae_rt, monitor.alarm_event);

    let (ep_bytes, _) = monitor.e_process.to_canonical_jcs().unwrap();
    let (ep_rt, _): (EProcessSpec, _) =
        from_strict_json(&ep_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(ep_rt, monitor.e_process);

    let (cf_bytes, _) = monitor.claim_family.to_canonical_jcs().unwrap();
    let (cf_rt, _): (ClaimFamilySpec, _) =
        from_strict_json(&cf_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(cf_rt, monitor.claim_family);

    // SpendEntry::family refuses unregistered ClaimFamilyId.
    let mut cf_reg = ClaimFamilyRegistry::default();
    let unreg_id = ClaimFamilyId::new("cf.unregistered").unwrap();
    let bad_spend = SpendEntry {
        family: unreg_id,
        index: NonZeroU64::new(1).unwrap(),
        request: "req-1".into(),
        canonical_request: digest_of(b"req-1"),
        alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
        disposition: InferentialDisposition::Admitted,
    };
    assert_eq!(cf_reg.record_spend(bad_spend).unwrap_err().code(), "FQUARRY-REF-222");
    cf_reg.register_family(monitor.claim_family.clone()).unwrap();
    cf_reg
        .record_spend(SpendEntry {
            family: monitor.claim_family.id.clone(),
            index: NonZeroU64::new(1).unwrap(),
            request: "req-1".into(),
            canonical_request: digest_of(b"req-1"),
            alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
            disposition: InferentialDisposition::Admitted,
        })
        .unwrap();
    assert_eq!(cf_reg.spends_for(&monitor.claim_family.id).len(), 1);

    // SelectionCalibrationSupport 7-field round-trip + CalibrationRecord refuses unregistered ref.
    let sup = SelectionCalibrationSupport {
        selection_rule: "top_decile_bottleneck_v1".into(),
        benefit_band: "0..500_usd_per_load".into(),
        binding_constraints: "plant_hours_and_pond_headroom".into(),
        protected_strata: "near_spec_wet_feed_bottleneck".into(),
        tail: "upper_95_cvar".into(),
        width_control: "max_halfwidth_2pct".into(),
        evaluation: "held_season_blocks_200".into(),
    };
    let (sup_bytes, _) = sup.to_canonical_jcs().unwrap();
    let (sup_rt, _): (SelectionCalibrationSupport, _) =
        from_strict_json(&sup_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(sup_rt, sup);

    let mut cal_reg = CalibrationRegistry::default();
    let rec = CalibrationRecord {
        segment: "seg.2026.q4".into(),
        score: "mae_exact_scaled".into(),
        roster: "roster.day1.fixture.v1".into(),
        results: "vec.001".into(),
        selection: "sel.support.001".into(),
        full_roster: "cov_90_of_100".into(),
        selected_cohort: "cov_9_of_10".into(),
        by_stratum: "strata.summary.001".into(),
        dependence: "block_design.monthly_icc".into(),
        eligibility: CalibrationEligibility::Pending,
    };
    assert_eq!(cal_reg.record_calibration(rec.clone()).unwrap_err().code(), "FQUARRY-REF-222");
    cal_reg.register_support("sel.support.001", sup).unwrap();
    cal_reg.record_calibration(rec).unwrap();
    assert_eq!(cal_reg.records().len(), 1);

    // ForecastInvestigation round-trip (ADR-FCST-04).
    let inv = ForecastInvestigation {
        investigation_id: "inv.001".into(),
        lane: "RL-AGG-04".into(),
        segment: "seg.2026.q4".into(),
        alarm_event_ref: "alarm.rl_agg_04.dot_monitor.v1".into(),
        opened_at_cut: EvidenceCutId::new("cut.bd020.inv").unwrap(),
        preserve_prior_alarm: true,
        fresh_prospective_segment: "seg.2027.q1".into(),
        summary: "preserve prior alarm and open fresh prospective correction segment".into(),
    };
    let inv_bytes = to_jcs_bytes(&inv, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    let (inv_rt, _): (ForecastInvestigation, _) =
        from_strict_json(&inv_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(inv_rt, inv);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): any single-byte tamper to a pinned stream, manifest, or witness fails import BEFORE chronology.
    #[test]
    fn prop_single_byte_tamper_always_fails_import(
        target_slot in 0usize..5,
        flip_pos_pct in 0usize..100,
    ) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let (sk, trust) = fixture_keypair();
        let (mut tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
        let buf = match target_slot {
            0 => &mut tape.entries[0].commitment_raw_bytes,
            1 => &mut tape.entries[0].distribution_bytes,
            2 => &mut tape.entries[0].baseline_bytes,
            3 => &mut tape.entries[0].input_bytes,
            _ => &mut tape.entries[0].witness_raw_bytes,
        };
        let idx = (flip_pos_pct * buf.len()) / 100;
        let idx = idx.min(buf.len() - 1);
        buf[idx] ^= 0x01;
        let cut = EvidenceCutId::new("cut.prop.tamper").unwrap();
        let res = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None);
        prop_assert!(res.is_err());
    }

    // Property (b): resolver scores iff intake_upper < deadline AND intake_upper < disclosure_lower.
    #[test]
    fn prop_dual_chronology_exact_strict_inequality(
        intake in -1000i128..1000,
        deadline in -1000i128..1000,
        disc_lo in -1000i128..1000,
    ) {
        let eligible = dual_chronology_eligible(intake, deadline, Some(disc_lo));
        prop_assert_eq!(eligible, intake < deadline && intake < disc_lo);
        prop_assert!(!dual_chronology_eligible(intake, deadline, None));
    }

    // Property (c): later revision editions never overwrite initial target_vintage (always REF-222).
    #[test]
    fn prop_later_revisions_never_overwrite_initial_target(rev_num in 1u32..100) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let (sk, trust) = fixture_keypair();
        let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
        let cut = EvidenceCutId::new("cut.prop.rev").unwrap();
        let mut imported = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None).unwrap();
        let snap = MirrorSnapshotOutcome {
            opportunity: "opp.bls.wpu1321.2026-12".into(),
            lane: "RL-AGG-03".into(),
            edition: format!("revised_print_v{rev_num}"),
            artifact_digest: digest_of(format!("rev-{rev_num}").as_bytes()),
            cell: "WPU1321:2026-12".into(),
            publication_witness_id: "pub.rev".into(),
            earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
            first_print_available: true,
            actual_value_scaled: Some(31_200),
            forecast_value_scaled: Some(31_250),
            baseline_value_scaled: Some(31_000),
            input_ancestor_upper_bound_ns: Some(PosixNanos(90)),
        };
        let err = resolve_against_snapshot(&mut imported, &snap).unwrap_err();
        prop_assert_eq!(err.code(), "FQUARRY-REF-222");
        prop_assert_eq!(err.exit_code(), 8);
    }

    // Property (d): omitted and open due rows keep closed_ratio_equals_one == false; closing all gives true.
    #[test]
    fn prop_roster_disposition_ratio_equals_one_iff_every_due_row_closed(
        states in prop::collection::vec(0u8..3, 1..12),
    ) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let (_, trust) = fixture_keypair();
        let mut rows = Vec::new();
        let mut disps = BTreeMap::new();
        for (i, &st) in states.iter().enumerate() {
            let opp = format!("opp.row.{i}");
            rows.push(OpportunityRow {
                opportunity: opp.clone(),
                lane: "RL-AGG-04".into(),
                publisher: "TxDOT".into(),
                series: format!("ITEM-{i}"),
                period: "2026-12".into(),
                support: "TX".into(),
                publisher_unit: "USD/short_ton".into(),
                outcome_vintage: "first_bid_tab".into(),
                coverage: "full".into(),
                missingness_policy: "withheld".into(),
                scoring_baseline: FrozenScoringBaseline {
                    baseline_id: "base".into(),
                    scoring_rule: "mae".into(),
                    description: "base".into(),
                },
                lead_class: LeadClass::StrictForesight,
                intake_deadline_ns: PosixNanos(200),
                earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
                resolver: "res.dot".into(),
                due: true,
            });
            match st {
                0 => { disps.insert(opp, OpportunityDisposition::Resolved); }
                1 => { disps.insert(opp, OpportunityDisposition::Pending); }
                _ => {} // omitted (N4)
            }
        }
        let roster = OpportunityRoster {
            schema: FORECAST_ROSTER_SCHEMA.into(),
            roster_id: "roster.prop".into(),
            roster_principal: "fixer".into(),
            lanes_file_digest: digest_of(b"lanes"),
            synthetic: true,
            rows,
        };
        let (roster_raw_bytes, _) = roster.canonical_bytes_and_digest().unwrap();
        let tape = RawDay1Tape {
            roster_raw_bytes,
            entries: vec![],
            explicit_dispositions: disps,
            is_original_capture: true,
        };
        let cut = EvidenceCutId::new("cut.prop.cov").unwrap();
        let imported = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None).unwrap();
        let audit = audit_roster_coverage(&imported, false).unwrap();
        let all_closed = states.iter().all(|&s| s == 0);
        prop_assert_eq!(audit.closed_ratio_equals_one, all_closed);
        prop_assert_eq!(audit_roster_coverage(&imported, true).is_ok(), all_closed);
    }

    // Property (e): exact binomial cutoff satisfies P(Bin(n, p_bad) <= a_j) <= alpha_j < P(Bin(n, p_bad) <= a_j + 1)
    // for j in 1..=50 and n in {500, 1000, 2000}.
    #[test]
    fn prop_exact_binomial_cutoff_bracket(
        j_raw in 1u64..=50,
        n_idx in 0usize..3,
        p_pct in prop::sample::select(vec![5i128, 7i128]),
    ) {
        let n = [500u64, 1_000, 2_000][n_idx];
        let p_bad = ExactRatio::reduced(p_pct, 100).unwrap();
        let j = NonZeroU64::new(j_raw).unwrap();
        let (a_j, alpha) = exact_binomial_cutoff(n, p_bad, j).unwrap();
        let alpha_f = (alpha.num() as f64) / (alpha.den() as f64);
        let cdf_a = binomial_cdf(n, p_bad, a_j).unwrap();
        let cdf_next = binomial_cdf(n, p_bad, a_j + 1).unwrap();
        prop_assert!(cdf_a <= alpha_f + 1e-15);
        prop_assert!(cdf_next > alpha_f - 1e-15);
    }
}

#[test]
fn fresh_eyes_pass2_rejects_duplicate_tape_entry_lane_mismatch_and_overwrite_resolved() {
    let dir = tempdir().unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
    let (sk, trust) = fixture_keypair();
    let (mut dup_tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cloned = dup_tape.entries[0].clone();
    dup_tape.entries.push(cloned);
    let cut = EvidenceCutId::new("cut.pass2.dup").unwrap();
    let dup_err = import_day1_tape_into_cas(&cas, &dup_tape, &trust, &cut, None).unwrap_err();
    assert_eq!((dup_err.code(), dup_err.exit_code()), ("FQUARRY-REF-222", 8));

    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imported = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None).unwrap();

    // Snapshot with mismatched lane refuses FQUARRY-REF-222.
    let bad_lane = MirrorSnapshotOutcome {
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        lane: "RL-AGG-01".into(),
        edition: "preliminary_first_print".into(),
        artifact_digest: digest_of(b"snap-bad-lane"),
        cell: "WPU1321:2026-12".into(),
        publication_witness_id: "pub.1".into(),
        earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
        first_print_available: true,
        actual_value_scaled: Some(31_200),
        forecast_value_scaled: Some(31_250),
        baseline_value_scaled: Some(31_000),
        input_ancestor_upper_bound_ns: Some(PosixNanos(90)),
    };
    let lane_err = resolve_against_snapshot(&mut imported, &bad_lane).unwrap_err();
    assert_eq!((lane_err.code(), lane_err.exit_code()), ("FQUARRY-REF-222", 8));

    // First valid resolution succeeds; second attempt cannot overwrite Resolved receipt.
    let mut good = bad_lane;
    good.lane = "RL-AGG-03".into();
    let r1 = resolve_against_snapshot(&mut imported, &good).unwrap();
    assert_eq!(r1.closure, OpportunityDisposition::Resolved);
    let overwrite_err = resolve_against_snapshot(&mut imported, &good).unwrap_err();
    assert_eq!(
        (overwrite_err.code(), overwrite_err.exit_code()),
        ("FQUARRY-REF-222", 8)
    );
}
