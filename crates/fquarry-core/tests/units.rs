//! BD-004: the plan's independently derived 25-st moisture fixture and basis controls.

use fquarry_core::ids::{
    CardId, ClaimId, CountedFlowId, EvidenceCutId, MethodEditionId, SieveSeriesId, SupportId,
};
use fquarry_core::money::ExactRatio;
use fquarry_core::time::HalfOpenInterval;
use fquarry_core::units::{
    ConversionCard, MassBasisPair, MassState, MoistureBasisBridge, MoistureFraction,
    MoistureFractionBasis, Pounds, Qty, QtyBasis, QuantityRecord, RateBasis, SieveCrosswalk,
    SieveCrosswalkRegistry, SieveSpec, ThroughputRate, TonDenominator, TonUnit,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

fn basis(state: MassState) -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Short,
        state,
        denominator: TonDenominator::ShippedExternal,
    }
}

fn every_basis() -> Vec<QtyBasis> {
    let mut all = Vec::new();
    for unit in [TonUnit::Short, TonUnit::Metric] {
        for state in [MassState::AsWeighedWet, MassState::OvenDry, MassState::Ssd] {
            for denominator in [
                TonDenominator::Extracted,
                TonDenominator::RawFeed,
                TonDenominator::SaleableProduced,
                TonDenominator::ShippedExternal,
                TonDenominator::ShippedInternal,
                TonDenominator::Consumed,
            ] {
                all.push(QtyBasis {
                    unit,
                    state,
                    denominator,
                });
            }
        }
    }
    all
}

fn record(amount: ExactRatio, state: MassState) -> QuantityRecord {
    QuantityRecord {
        quantity: Qty::with_basis(amount, basis(state)),
        support: SupportId::new("synthetic-lot-1").unwrap(),
        cut: EvidenceCutId::new("synthetic-cut-1").unwrap(),
        counted_flow: CountedFlowId::new("synthetic-ticket-1").unwrap(),
    }
}

fn card(fraction: ExactRatio, fraction_basis: MoistureFractionBasis) -> ConversionCard {
    let scope = record(ratio(25, 1), MassState::AsWeighedWet);
    ConversionCard {
        id: CardId::new("synthetic-moisture-card-1").unwrap(),
        moisture_claim: ClaimId::new("synthetic-moisture-claim-1").unwrap(),
        method: MethodEditionId::new("synthetic-method-edition-1").unwrap(),
        valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
        support: scope.support,
        cut: scope.cut,
        counted_flow: scope.counted_flow,
        fraction: MoistureFraction::new(fraction, Some(fraction_basis)).unwrap(),
    }
}

fn pair_with(fraction: ExactRatio, fraction_basis: MoistureFractionBasis) -> MassBasisPair {
    let card = card(fraction, fraction_basis);
    let method = card.method.clone();
    MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card)
        .unwrap()
        .mass_pair(
            &record(ratio(25, 1), MassState::AsWeighedWet),
            &method,
            PosixNanos(10),
        )
        .unwrap()
}

#[test]
fn gate_core_01_moisture_and_metric_known_answers() {
    // Independent derivation: wet=25 st, water=25*(4/100)=1 st, dry=25-1=24 st.
    // 24*(45359237/50000000)=136077711/6250000 t, with no display rounding.
    let pair = pair_with(ratio(1, 25), MoistureFractionBasis::WetBasis);
    assert_eq!(pair.wet().quantity.amount(), ratio(25, 1));
    assert_eq!(pair.dry().quantity.amount(), ratio(24, 1));
    assert_eq!(pair.water_amount(), ratio(1, 1));
    assert_eq!(
        pair.dry()
            .quantity
            .amount()
            .checked_add(pair.water_amount())
            .unwrap(),
        ratio(25, 1)
    );
    let metric = pair.convert_unit(TonUnit::Metric).unwrap();
    assert_eq!(
        metric.dry().quantity.amount(),
        ratio(136_077_711, 6_250_000)
    );
    assert_eq!(metric.water_amount(), ratio(45_359_237, 50_000_000));
    assert_eq!(metric.wet().quantity.amount(), ratio(45_359_237, 2_000_000));
    assert_eq!(metric.convert_unit(TonUnit::Short).unwrap(), pair);
}

#[test]
fn dry_basis_uses_water_over_dry_and_produces_the_same_pair() {
    // Same independently specified load: water/dry=1/24, not 1/25.
    assert_eq!(
        pair_with(ratio(1, 24), MoistureFractionBasis::DryBasis),
        pair_with(ratio(1, 25), MoistureFractionBasis::WetBasis)
    );
    let wet_fraction =
        MoistureFraction::new(ratio(1, 25), Some(MoistureFractionBasis::WetBasis)).unwrap();
    assert_eq!(
        wet_fraction
            .to_basis(MoistureFractionBasis::DryBasis)
            .unwrap()
            .amount(),
        ratio(1, 24)
    );
}

#[test]
fn missing_mass_axes_and_moisture_basis_refuse_102() {
    for (unit, state, denominator) in [
        (
            None,
            Some(MassState::OvenDry),
            Some(TonDenominator::RawFeed),
        ),
        (Some(TonUnit::Short), None, Some(TonDenominator::RawFeed)),
        (Some(TonUnit::Short), Some(MassState::OvenDry), None),
    ] {
        let refusal = Qty::new(ratio(1, 1), unit, state, denominator).unwrap_err();
        assert_eq!(refusal.code(), "FQUARRY-REF-102");
        assert_eq!(refusal.exit_code(), 3);
    }
    let refusal = MoistureFraction::new(ratio(1, 25), None).unwrap_err();
    assert_eq!(refusal.code(), "FQUARRY-REF-102");
    assert_eq!(refusal.exit_code(), 3);
}

#[test]
fn every_mass_basis_axis_is_checked_before_arithmetic() {
    let original = Qty::with_basis(ratio(25, 1), basis(MassState::AsWeighedWet));
    for changed in [
        QtyBasis {
            unit: TonUnit::Metric,
            ..original.basis()
        },
        QtyBasis {
            state: MassState::OvenDry,
            ..original.basis()
        },
        QtyBasis {
            denominator: TonDenominator::ShippedInternal,
            ..original.basis()
        },
    ] {
        let other = Qty::with_basis(ratio(1, 1), changed);
        assert_eq!(
            original.checked_add(other).unwrap_err().code(),
            "FQUARRY-REF-102"
        );
        assert_eq!(
            original.checked_sub(other).unwrap_err().code(),
            "FQUARRY-REF-102"
        );
    }
    let converted = original.convert_unit(TonUnit::Metric).unwrap();
    assert_eq!(converted.basis().state, MassState::AsWeighedWet);
    assert_eq!(
        converted.basis().denominator,
        TonDenominator::ShippedExternal
    );
}

#[test]
fn card_scope_method_and_expiry_are_enforced() {
    let card = card(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let method = card.method.clone();
    let bridge =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card).unwrap();
    let source = record(ratio(25, 1), MassState::AsWeighedWet);
    for at in [PosixNanos(9), PosixNanos(20)] {
        assert_eq!(
            bridge.convert(&source, &method, at).unwrap_err().code(),
            "FQUARRY-REF-103"
        );
    }
    assert!(bridge.convert(&source, &method, PosixNanos(19)).is_ok());
    let wrong_method = MethodEditionId::new("synthetic-method-edition-2").unwrap();
    assert_eq!(
        bridge
            .convert(&source, &wrong_method, PosixNanos(10))
            .unwrap_err()
            .code(),
        "FQUARRY-REF-103"
    );
    let mut wrong_support = source.clone();
    wrong_support.support = SupportId::new("synthetic-lot-2").unwrap();
    let mut wrong_cut = source.clone();
    wrong_cut.cut = EvidenceCutId::new("synthetic-cut-2").unwrap();
    let mut wrong_flow = source.clone();
    wrong_flow.counted_flow = CountedFlowId::new("synthetic-ticket-2").unwrap();
    for changed in [wrong_support, wrong_cut, wrong_flow] {
        assert_eq!(
            bridge
                .convert(&changed, &method, PosixNanos(10))
                .unwrap_err()
                .code(),
            "FQUARRY-REF-102"
        );
    }
    let dry_source = record(ratio(24, 1), MassState::OvenDry);
    assert_eq!(
        bridge
            .convert(&dry_source, &method, PosixNanos(10))
            .unwrap_err()
            .code(),
        "FQUARRY-REF-102"
    );
}

#[test]
fn unphysical_moisture_and_ssd_are_refused_not_clamped() {
    for (amount, fraction_basis) in [
        (ratio(-1, 25), MoistureFractionBasis::WetBasis),
        (ratio(1, 1), MoistureFractionBasis::WetBasis),
        (ratio(26, 25), MoistureFractionBasis::WetBasis),
        (ratio(-1, 24), MoistureFractionBasis::DryBasis),
    ] {
        let err = MoistureFraction::new(amount, Some(fraction_basis)).unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));
    }
    assert!(MoistureFraction::new(ratio(2, 1), Some(MoistureFractionBasis::DryBasis)).is_ok());
    for (from, to) in [
        (MassState::Ssd, MassState::OvenDry),
        (MassState::OvenDry, MassState::Ssd),
        (MassState::AsWeighedWet, MassState::AsWeighedWet),
    ] {
        let err = MoistureBasisBridge::new(
            from,
            to,
            card(ratio(1, 25), MoistureFractionBasis::WetBasis),
        )
        .unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-103", 3));
    }
    let card = card(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let method = card.method.clone();
    let bridge =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card).unwrap();
    let neg_err = bridge
        .convert(
            &record(ratio(-25, 1), MassState::AsWeighedWet),
            &method,
            PosixNanos(10),
        )
        .unwrap_err();
    assert_eq!(
        (neg_err.code(), neg_err.exit_code()),
        ("FQUARRY-REF-102", 3)
    );
}

#[test]
fn moisture_full_denominator_range_and_zero_load_never_spuriously_overflow() {
    // Regression (BD-004 review #6): p = i128::MAX, q = u128::MAX -> q - p = 2^127.
    // Dry-basis fraction p/(q-p) is representable without forming 1 - w in i128!
    let huge_wet = MoistureFraction::new(
        ratio(i128::MAX, u128::MAX),
        Some(MoistureFractionBasis::WetBasis),
    )
    .unwrap();
    let huge_dry = huge_wet.to_basis(MoistureFractionBasis::DryBasis).unwrap();
    assert_eq!(huge_dry.amount(), ratio(i128::MAX, (i128::MAX as u128) + 1));
    assert_eq!(
        huge_dry.to_basis(MoistureFractionBasis::WetBasis).unwrap(),
        huge_wet
    );

    // Zero-ton load must succeed under extreme denominator fractions on BOTH bases.
    for frac in [huge_wet, huge_dry] {
        let c = ConversionCard {
            fraction: frac,
            ..card(ratio(1, 25), MoistureFractionBasis::WetBasis)
        };
        let method = c.method.clone();
        let w2d = MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, c.clone())
            .unwrap();
        let d2w = MoistureBasisBridge::new(MassState::OvenDry, MassState::AsWeighedWet, c).unwrap();
        let zero_wet = record(ratio(0, 1), MassState::AsWeighedWet);
        let zero_dry = w2d.convert(&zero_wet, &method, PosixNanos(10)).unwrap();
        assert_eq!(zero_dry.quantity.amount(), ratio(0, 1));
        assert_eq!(
            d2w.convert(&zero_dry, &method, PosixNanos(10))
                .unwrap()
                .quantity
                .amount(),
            ratio(0, 1)
        );
    }
}

#[test]
fn mass_pair_refuses_different_context_and_manufactured_water() {
    let wet = record(ratio(25, 1), MassState::AsWeighedWet);
    let dry = record(ratio(24, 1), MassState::OvenDry);
    let moisture = ClaimId::new("synthetic-moisture-claim-1").unwrap();
    let mut other_support = dry.clone();
    other_support.support = SupportId::new("synthetic-other-lot").unwrap();
    let mut other_cut = dry.clone();
    other_cut.cut = EvidenceCutId::new("synthetic-other-cut").unwrap();
    let mut other_flow = dry.clone();
    other_flow.counted_flow = CountedFlowId::new("synthetic-other-ticket").unwrap();
    for wrong in [other_support, other_cut, other_flow] {
        let err = MassBasisPair::new(wet.clone(), wrong, moisture.clone()).unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));
    }

    let err = MassBasisPair::new(
        wet.clone(),
        record(ratio(26, 1), MassState::OvenDry),
        moisture.clone(),
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));

    let err = MassBasisPair::new(
        wet.clone(),
        record(ratio(-1, 1), MassState::OvenDry),
        moisture.clone(),
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));

    // Regression (BD-004 review #7): sign check MUST run before checked_sub so
    // `wet=i128::MAX, dry=-1` refuses FQUARRY-REF-102 (not FQUARRY-REF-104 overflow!).
    let err = MassBasisPair::new(
        record(ratio(i128::MAX, 1), MassState::AsWeighedWet),
        record(ratio(-1, 1), MassState::OvenDry),
        moisture.clone(),
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));

    // Regression (BD-004 review #8): positive wet mass with zero oven-dry solids
    // contradicts MoistureFraction's water/wet < 1 rule and MUST refuse FQUARRY-REF-102!
    let err = MassBasisPair::new(
        wet.clone(),
        record(ratio(0, 1), MassState::OvenDry),
        moisture.clone(),
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));

    // Zero wet + zero dry remains valid as an empty load.
    let zero_pair = MassBasisPair::new(
        record(ratio(0, 1), MassState::AsWeighedWet),
        record(ratio(0, 1), MassState::OvenDry),
        moisture.clone(),
    )
    .unwrap();
    assert_eq!(zero_pair.water_amount(), ratio(0, 1));

    let mut wrong = dry.clone();
    wrong.quantity = wrong.quantity.convert_unit(TonUnit::Metric).unwrap();
    let err = MassBasisPair::new(wet.clone(), wrong, moisture.clone()).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));

    let mut wrong = dry;
    wrong.quantity = Qty::with_basis(
        ratio(24, 1),
        QtyBasis {
            denominator: TonDenominator::RawFeed,
            ..wrong.quantity.basis()
        },
    );
    let err = MassBasisPair::new(wet, wrong, moisture).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));
}

#[test]
fn sieve_spec_crosswalk_and_throughput_rate_basis_enforce_g_basis_1() {
    let astm = SieveSeriesId::new("ASTM-E11").unwrap();
    let iso = SieveSeriesId::new("ISO-3310-1").unwrap();
    let method = MethodEditionId::new("ASTM-C136-2019").unwrap();
    let wrong_method = MethodEditionId::new("AASHTO-T27-2022").unwrap();
    let valid = HalfOpenInterval::new(PosixNanos(100), PosixNanos(200)).unwrap();

    let s_no4 = SieveSpec::new(astm.clone(), 4_750, "No. 4").unwrap();
    let s_4mm = SieveSpec::new(iso, 4_000, "4.0 mm").unwrap();
    let s_no8 = SieveSpec::new(astm.clone(), 2_360, "No. 8").unwrap();
    let bad_sieve = SieveSpec::new(astm.clone(), 0, "Zero").unwrap_err();
    assert_eq!(
        (bad_sieve.code(), bad_sieve.exit_code()),
        ("FQUARRY-REF-102", 3)
    );
    for bad_label in ["", " No. 4", "No. 4 ", "No.\n4"] {
        let err = SieveSpec::new(astm.clone(), 4_750, bad_label).unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-102", 3));
    }

    let reg = SieveCrosswalkRegistry::new(vec![SieveCrosswalk {
        card: CardId::new("sieve-cw-1").unwrap(),
        method: method.clone(),
        valid,
        from: s_no4.clone(),
        to: s_4mm.clone(),
    }]);

    // Identity needs no crosswalk; registered crosswalk resolves within [100, 200).
    assert!(
        reg.lookup(&s_no4, &s_no4, &method, PosixNanos(150))
            .unwrap()
            .is_none()
    );
    let found = reg
        .lookup(&s_no4, &s_4mm, &method, PosixNanos(150))
        .unwrap()
        .unwrap();
    assert_eq!(found.card.as_str(), "sieve-cw-1");

    // Overlapping/ambiguous crosswalks active at the same instant refuse FQUARRY-REF-103.
    let ambig_reg = SieveCrosswalkRegistry::new(vec![
        SieveCrosswalk {
            card: CardId::new("sieve-cw-1").unwrap(),
            method: method.clone(),
            valid,
            from: s_no4.clone(),
            to: s_4mm.clone(),
        },
        SieveCrosswalk {
            card: CardId::new("sieve-cw-2").unwrap(),
            method: method.clone(),
            valid,
            from: s_no4.clone(),
            to: s_4mm.clone(),
        },
    ]);
    let ambig_err = ambig_reg
        .lookup(&s_no4, &s_4mm, &method, PosixNanos(150))
        .unwrap_err();
    assert_eq!(
        (ambig_err.code(), ambig_err.exit_code()),
        ("FQUARRY-REF-103", 3)
    );

    // Fresh-eyes cross-cancellation regression:
    // 1) dry = 1/2, w = 1 / (2^127 + 2) => wet = (2^126 + 1) / (2^127 + 1) (fits cleanly!)
    let q_even = (1_u128 << 127) + 2;
    let w_even = card(ratio(1, q_even), MoistureFractionBasis::WetBasis);
    let w_even_method = w_even.method.clone();
    let b_d2w =
        MoistureBasisBridge::new(MassState::OvenDry, MassState::AsWeighedWet, w_even).unwrap();
    let half_dry = record(ratio(1, 2), MassState::OvenDry);
    let converted_wet = b_d2w
        .convert(&half_dry, &w_even_method, PosixNanos(15))
        .unwrap();
    assert_eq!(
        converted_wet.quantity.amount(),
        ratio((1_i128 << 126) + 1, (1_u128 << 127) + 1)
    );
    // 2) wet = 2/3, d = 1 / u128::MAX (q + p = 2^128 overflows u128!) =>
    //    dry = (2/3) * (2^128 - 1) / 2^128 = ((2^128 - 1) / 3) / 2^127 (fits cleanly!)
    let d_umax = card(ratio(1, u128::MAX), MoistureFractionBasis::DryBasis);
    let d_umax_method = d_umax.method.clone();
    let b_w2d =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, d_umax).unwrap();
    let two_thirds_wet = record(ratio(2, 3), MassState::AsWeighedWet);
    let converted_dry = b_w2d
        .convert(&two_thirds_wet, &d_umax_method, PosixNanos(15))
        .unwrap();
    assert_eq!(
        converted_dry.quantity.amount(),
        ratio((u128::MAX / 3) as i128, 1_u128 << 127)
    );

    // Unregistered pair, wrong method, and expired instant all refuse FQUARRY-REF-103 (exit 3).
    for err in [
        reg.lookup(&s_no4, &s_no8, &method, PosixNanos(150))
            .unwrap_err(),
        reg.lookup(&s_no4, &s_4mm, &wrong_method, PosixNanos(150))
            .unwrap_err(),
        reg.lookup(&s_no4, &s_4mm, &method, PosixNanos(200))
            .unwrap_err(),
    ] {
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-103", 3));
    }

    // ThroughputRate enforces BOTH QtyBasis and RateBasis (Elapsed vs Staffed vs Running).
    let b = basis(MassState::OvenDry);
    let miss_rb = ThroughputRate::new(ratio(500, 1), Some(b), None).unwrap_err();
    assert_eq!(
        (miss_rb.code(), miss_rb.exit_code()),
        ("FQUARRY-REF-102", 3)
    );

    let run_rate = ThroughputRate::with_bases(ratio(500, 1), b, RateBasis::Running);
    let staff_rate = ThroughputRate::with_bases(ratio(400, 1), b, RateBasis::Staffed);
    let elap_rate = ThroughputRate::with_bases(ratio(300, 1), b, RateBasis::Elapsed);
    assert_eq!(
        run_rate.checked_add(staff_rate).unwrap_err().code(),
        "FQUARRY-REF-102"
    );
    assert_eq!(
        staff_rate.checked_sub(elap_rate).unwrap_err().code(),
        "FQUARRY-REF-102"
    );
    assert_eq!(
        run_rate
            .tons_over_hours(ratio(8, 1), RateBasis::Staffed)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-102"
    );
    let produced = run_rate
        .tons_over_hours(ratio(8, 1), RateBasis::Running)
        .unwrap();
    assert_eq!(produced.amount(), ratio(4_000, 1));
    assert_eq!(
        run_rate
            .convert_unit(TonUnit::Metric)
            .unwrap()
            .tons_per_hour(),
        ratio(45_359_237, 100_000)
    );
}

#[test]
fn serde_preserves_exact_values_and_rechecks_physical_constraints() {
    let pair = pair_with(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let jcs = to_jcs_bytes(&pair, DecodeBudget::standard()).unwrap();
    let (decoded_pair, _): (MassBasisPair, _) =
        from_strict_json(&jcs, DecodeBudget::standard()).unwrap();
    assert_eq!(decoded_pair, pair);

    let mut corrupted = serde_json::to_value(&pair).unwrap();
    corrupted["water"] = serde_json::json!({"num":"2", "den":"1"});
    let corrupted_bytes = serde_json::to_vec(&corrupted).unwrap();
    let err =
        from_strict_json::<MassBasisPair>(&corrupted_bytes, DecodeBudget::standard()).unwrap_err();
    assert_eq!((err.code.as_str(), err.exit_code), ("FQUARRY-REF-491", 8));

    for bad_frac in [
        br#"{"amount":{"num":"2","den":"1"},"basis":"WetBasis"}"#.as_slice(),
        br#"{"amount":{"num":"1","den":"25"}}"#.as_slice(),
    ] {
        let err =
            from_strict_json::<MoistureFraction>(bad_frac, DecodeBudget::standard()).unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), ("FQUARRY-REF-491", 8));
    }

    let card = card(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let bridge =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card).unwrap();
    let bridge_jcs = to_jcs_bytes(&bridge, DecodeBudget::standard()).unwrap();
    let (decoded_bridge, _): (MoistureBasisBridge, _) =
        from_strict_json(&bridge_jcs, DecodeBudget::standard()).unwrap();
    assert_eq!(decoded_bridge, bridge);

    let mut corrupted = serde_json::to_value(bridge).unwrap();
    corrupted["from"] = serde_json::json!("Ssd");
    let corrupted_bytes = serde_json::to_vec(&corrupted).unwrap();
    let err = from_strict_json::<MoistureBasisBridge>(&corrupted_bytes, DecodeBudget::standard())
        .unwrap_err();
    assert_eq!((err.code.as_str(), err.exit_code), ("FQUARRY-REF-491", 8));
}

#[test]
fn pounds_and_basis_variants_round_trip() {
    // 48,000 international pounds = 24 short tons exactly.
    let pounds = Pounds(ratio(48_000, 1));
    assert_eq!(pounds.to_tons(TonUnit::Short).unwrap(), ratio(24, 1));
    assert_eq!(
        pounds.to_tons(TonUnit::Metric).unwrap(),
        ratio(136_077_711, 6_250_000)
    );
    assert_eq!(
        Pounds::from_tons(ratio(24, 1), TonUnit::Short).unwrap(),
        pounds
    );
    let bytes = to_jcs_bytes(&pounds, DecodeBudget::standard()).unwrap();
    assert_eq!(bytes, br#"{"den":"1","num":"48000"}"#);
    let (decoded, canonical): (Pounds, _) =
        from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
    assert_eq!((decoded, canonical), (pounds, bytes));
    for denominator in [
        TonDenominator::Extracted,
        TonDenominator::RawFeed,
        TonDenominator::SaleableProduced,
        TonDenominator::ShippedExternal,
        TonDenominator::ShippedInternal,
        TonDenominator::Consumed,
    ] {
        let qty = Qty::with_basis(
            ratio(1, 1),
            QtyBasis {
                denominator,
                ..basis(MassState::OvenDry)
            },
        );
        assert_eq!(
            serde_json::from_str::<Qty>(&serde_json::to_string(&qty).unwrap()).unwrap(),
            qty
        );
    }
    for rate_basis in [RateBasis::Elapsed, RateBasis::Staffed, RateBasis::Running] {
        assert_eq!(
            serde_json::from_str::<RateBasis>(&serde_json::to_string(&rate_basis).unwrap())
                .unwrap(),
            rate_basis
        );
    }
}

#[test]
fn overflow_is_a_typed_refusal_and_does_not_saturate() {
    let largest = Qty::with_basis(ratio(i128::MAX, 1), basis(MassState::OvenDry));
    let one = Qty::with_basis(ratio(1, 1), basis(MassState::OvenDry));
    let refusal = largest.checked_add(one).unwrap_err();
    assert_eq!(refusal.code(), "FQUARRY-REF-104");
    assert_eq!(refusal.exit_code(), 3);
    assert_eq!(largest.amount(), ratio(i128::MAX, 1));
}

proptest! {
    #[test]
    fn ton_unit_round_trip_and_exact_pound_factor_hold(
        num in -1_000_000_000_000_i128..=1_000_000_000_000_i128,
        den in 1_u128..=1_000_000,
    ) {
        let input = ratio(num, den);
        let metric = TonUnit::Short.convert(input, TonUnit::Metric).unwrap();
        // Non-tautological independent check against international pound ratio 45359237/50000000.
        prop_assert_eq!(
            metric.checked_mul(ratio(50_000_000, 1)).unwrap(),
            input.checked_mul(ratio(45_359_237, 1)).unwrap()
        );
        prop_assert_eq!(
            TonUnit::Metric.convert(metric, TonUnit::Short).unwrap(),
            input
        );
    }

    #[test]
    fn moisture_round_trip_and_independent_water_dry_equations_hold(
        wet_num in 0_i128..=1_000_000_000_000,
        wet_den in 1_u128..=1_000_000,
        denominator in 1_u128..=10_000,
        numerator_seed in 0_u128..=10_000,
    ) {
        let p = (numerator_seed % denominator) as i128;
        let q = denominator;
        let fraction = ratio(p, q);
        let card = card(fraction, MoistureFractionBasis::WetBasis);
        let method = card.method.clone();
        let wet_amount = ratio(wet_num, wet_den);
        let source = record(wet_amount, MassState::AsWeighedWet);
        let wet_to_dry = MoistureBasisBridge::new(
            MassState::AsWeighedWet, MassState::OvenDry, card.clone(),
        ).unwrap();
        let dry_to_wet = MoistureBasisBridge::new(
            MassState::OvenDry, MassState::AsWeighedWet, card.clone(),
        ).unwrap();
        let pair = wet_to_dry.mass_pair(&source, &method, PosixNanos(10)).unwrap();

        // Non-tautological independent equations: dry*q == wet*(q-p) and water*q == wet*p.
        prop_assert_eq!(
            pair.dry().quantity.amount().checked_mul(ratio(q as i128, 1)).unwrap(),
            wet_amount.checked_mul(ratio((q as i128) - p, 1)).unwrap()
        );
        prop_assert_eq!(
            pair.water_amount().checked_mul(ratio(q as i128, 1)).unwrap(),
            wet_amount.checked_mul(ratio(p, 1)).unwrap()
        );

        let restored = dry_to_wet.convert(pair.dry(), &method, PosixNanos(10)).unwrap();
        prop_assert_eq!(&restored, &source);

        let dry_fraction = card.fraction.to_basis(MoistureFractionBasis::DryBasis).unwrap();
        prop_assert_eq!(dry_fraction.amount(), ratio(p, q - (p as u128)));
        prop_assert_eq!(
            dry_fraction.to_basis(MoistureFractionBasis::WetBasis).unwrap(),
            card.fraction
        );
        let dry_card = ConversionCard { fraction: dry_fraction, ..card };
        let dry_basis_bridge = MoistureBasisBridge::new(
            MassState::AsWeighedWet, MassState::OvenDry, dry_card,
        ).unwrap();
        prop_assert_eq!(
            dry_basis_bridge.mass_pair(&source, &method, PosixNanos(10)).unwrap(),
            pair
        );
    }

    #[test]
    fn lot_splitting_and_ticket_reordering_preserve_same_basis_sum(
        a_num in 0_i128..=1_000_000,
        b_num in 0_i128..=1_000_000,
        c_num in 0_i128..=1_000_000,
        den in 1_u128..=1_000,
    ) {
        let b = basis(MassState::OvenDry);
        let qa = Qty::with_basis(ratio(a_num, den), b);
        let qb = Qty::with_basis(ratio(b_num, den), b);
        let qc = Qty::with_basis(ratio(c_num, den), b);
        let expected_short = Qty::with_basis(ratio(a_num + b_num + c_num, den), b);

        let sum_abc = qa.checked_add(qb).unwrap().checked_add(qc).unwrap();
        let sum_cab = qc.checked_add(qa).unwrap().checked_add(qb).unwrap();
        prop_assert_eq!(sum_abc, expected_short);
        prop_assert_eq!(sum_cab, expected_short);

        let metric_sum = qa
            .convert_unit(TonUnit::Metric)
            .unwrap()
            .checked_add(qb.convert_unit(TonUnit::Metric).unwrap())
            .unwrap()
            .checked_add(qc.convert_unit(TonUnit::Metric).unwrap())
            .unwrap();
        prop_assert_eq!(metric_sum, expected_short.convert_unit(TonUnit::Metric).unwrap());
    }

    /// One basis against all 36. Only equal bases combine as they stand. The exact ton factor then carries the unit
    /// over, and a moisture card carries wet to dry and back. Nothing carries SSD or the counted flow.
    #[test]
    fn prop_any_basis_axis_mismatch_refuses_102(
        a in 1_i128..=1_000_000,
        b in 1_i128..=1_000_000,
        left in 0_usize..36,
        percent_water in 0_i128..100,
    ) {
        let bases = every_basis();
        prop_assert_eq!(bases.len(), 36);
        let left = bases[left];
        let q1 = Qty::with_basis(ratio(a, 1), left);
        for right in bases {
            let q2 = Qty::with_basis(ratio(b, 1), right);
            if left == right {
                prop_assert_eq!(q1.checked_add(q2).unwrap().amount(), ratio(a + b, 1));
                prop_assert_eq!(q1.checked_sub(q2).unwrap().amount(), ratio(a - b, 1));
                continue;
            }
            for refusal in [q1.checked_add(q2).unwrap_err(), q1.checked_sub(q2).unwrap_err()] {
                prop_assert_eq!((refusal.code(), refusal.exit_code()), ("FQUARRY-REF-102", 3));
            }

            let same_flow = left.denominator == right.denominator;
            let same_unit = q2.convert_unit(left.unit).unwrap();
            prop_assert_eq!(
                q1.checked_add(same_unit).is_ok(),
                same_flow && left.state == right.state
            );
            if left.state == right.state {
                continue;
            }
            let card = card(ratio(percent_water, 100), MoistureFractionBasis::WetBasis);
            let method = card.method.clone();
            let bridge = MoistureBasisBridge::new(right.state, left.state, card);
            if left.state == MassState::Ssd || right.state == MassState::Ssd {
                let refusal = bridge.unwrap_err();
                prop_assert_eq!((refusal.code(), refusal.exit_code()), ("FQUARRY-REF-103", 3));
                continue;
            }
            let source = QuantityRecord {
                quantity: same_unit,
                ..record(ratio(0, 1), right.state)
            };
            let converted = bridge.unwrap().convert(&source, &method, PosixNanos(10)).unwrap();
            prop_assert_eq!(q1.checked_add(converted.quantity).is_ok(), same_flow);
        }
    }
}
