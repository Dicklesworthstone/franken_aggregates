//! BD-004: the plan's independently derived 25-st moisture fixture and basis controls.

use fquarry_core::ids::{
    CardId, ClaimId, CountedFlowId, EvidenceCutId, MethodEditionId, SupportId,
};
use fquarry_core::money::ExactRatio;
use fquarry_core::time::HalfOpenInterval;
use fquarry_core::units::{
    ConversionCard, MassBasisPair, MassState, MoistureBasisBridge, MoistureFraction,
    MoistureFractionBasis, Pounds, Qty, QtyBasis, QuantityRecord, RateBasis, TonDenominator,
    TonUnit,
};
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
        assert!(MoistureFraction::new(amount, Some(fraction_basis)).is_err());
    }
    assert!(MoistureFraction::new(ratio(2, 1), Some(MoistureFractionBasis::DryBasis)).is_ok());
    for (from, to) in [
        (MassState::Ssd, MassState::OvenDry),
        (MassState::OvenDry, MassState::Ssd),
        (MassState::AsWeighedWet, MassState::AsWeighedWet),
    ] {
        assert_eq!(
            MoistureBasisBridge::new(
                from,
                to,
                card(ratio(1, 25), MoistureFractionBasis::WetBasis),
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-103"
        );
    }
    let card = card(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let method = card.method.clone();
    let bridge =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card).unwrap();
    assert!(
        bridge
            .convert(
                &record(ratio(-25, 1), MassState::AsWeighedWet),
                &method,
                PosixNanos(10),
            )
            .is_err()
    );
}

#[test]
fn mass_pair_refuses_different_context_and_manufactured_water() {
    let wet = record(ratio(25, 1), MassState::AsWeighedWet);
    let dry = record(ratio(24, 1), MassState::OvenDry);
    let moisture = ClaimId::new("synthetic-moisture-claim-1").unwrap();
    let mut wrong = dry.clone();
    wrong.cut = EvidenceCutId::new("synthetic-other-cut").unwrap();
    assert!(MassBasisPair::new(wet.clone(), wrong, moisture.clone()).is_err());
    assert!(
        MassBasisPair::new(
            wet.clone(),
            record(ratio(26, 1), MassState::OvenDry),
            moisture.clone(),
        )
        .is_err()
    );
    assert!(
        MassBasisPair::new(
            wet.clone(),
            record(ratio(-1, 1), MassState::OvenDry),
            moisture.clone(),
        )
        .is_err()
    );
    let mut wrong = dry.clone();
    wrong.quantity = wrong.quantity.convert_unit(TonUnit::Metric).unwrap();
    assert!(MassBasisPair::new(wet.clone(), wrong, moisture.clone()).is_err());
    let mut wrong = dry;
    wrong.quantity = Qty::with_basis(
        ratio(24, 1),
        QtyBasis {
            denominator: TonDenominator::RawFeed,
            ..wrong.quantity.basis()
        },
    );
    assert!(MassBasisPair::new(wet, wrong, moisture).is_err());
}

#[test]
fn serde_preserves_exact_values_and_rechecks_physical_constraints() {
    let pair = pair_with(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let text = serde_json::to_string(&pair).unwrap();
    assert_eq!(serde_json::from_str::<MassBasisPair>(&text).unwrap(), pair);
    let mut corrupted = serde_json::to_value(&pair).unwrap();
    corrupted["water"] = serde_json::json!({"num":"2", "den":"1"});
    assert!(serde_json::from_value::<MassBasisPair>(corrupted).is_err());
    assert!(
        serde_json::from_str::<MoistureFraction>(
            r#"{"amount":{"num":"2","den":"1"},"basis":"WetBasis"}"#
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<MoistureFraction>(r#"{"amount":{"num":"1","den":"25"}}"#).is_err()
    );
    let card = card(ratio(1, 25), MoistureFractionBasis::WetBasis);
    let bridge =
        MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card).unwrap();
    assert_eq!(
        serde_json::from_str::<MoistureBasisBridge>(&serde_json::to_string(&bridge).unwrap())
            .unwrap(),
        bridge
    );
    let mut corrupted = serde_json::to_value(bridge).unwrap();
    corrupted["from"] = serde_json::json!("Ssd");
    assert!(serde_json::from_value::<MoistureBasisBridge>(corrupted).is_err());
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
    assert_eq!(
        serde_json::from_str::<Pounds>(&serde_json::to_string(&pounds).unwrap()).unwrap(),
        pounds
    );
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
    fn ton_unit_round_trip_is_exact(
        num in -1_000_000_000_000_i128..=1_000_000_000_000_i128,
        den in 1_u128..=1_000_000,
    ) {
        let input = ratio(num, den);
        let metric = TonUnit::Short.convert(input, TonUnit::Metric).unwrap();
        prop_assert_eq!(
            TonUnit::Metric.convert(metric, TonUnit::Short).unwrap(),
            input
        );
    }

    #[test]
    fn moisture_round_trip_conserves_mass(
        wet_num in 0_i128..=1_000_000_000,
        wet_den in 1_u128..=1_000,
        denominator in 1_u128..=10_000,
        numerator_seed in 0_u128..=10_000,
    ) {
        let fraction = ratio((numerator_seed % denominator) as i128, denominator);
        let card = card(fraction, MoistureFractionBasis::WetBasis);
        let method = card.method.clone();
        let source = record(ratio(wet_num, wet_den), MassState::AsWeighedWet);
        let wet_to_dry = MoistureBasisBridge::new(
            MassState::AsWeighedWet, MassState::OvenDry, card.clone(),
        ).unwrap();
        let dry_to_wet = MoistureBasisBridge::new(
            MassState::OvenDry, MassState::AsWeighedWet, card.clone(),
        ).unwrap();
        let pair = wet_to_dry.mass_pair(&source, &method, PosixNanos(10)).unwrap();
        let restored = dry_to_wet.convert(pair.dry(), &method, PosixNanos(10)).unwrap();
        prop_assert_eq!(&restored, &source);
        prop_assert_eq!(
            pair.dry().quantity.amount().checked_add(pair.water_amount()).unwrap(),
            source.quantity.amount()
        );
        let dry_fraction = card.fraction.to_basis(MoistureFractionBasis::DryBasis).unwrap();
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
        whole_num in 0_i128..=1_000_000_000,
        whole_den in 1_u128..=1_000,
        split_num in 0_i128..=1_000,
    ) {
        let whole = Qty::with_basis(ratio(whole_num, whole_den), basis(MassState::OvenDry));
        let split = ratio(split_num, 1_000);
        let first = Qty::with_basis(whole.amount().checked_mul(split).unwrap(), whole.basis());
        let second = whole.checked_sub(first).unwrap();
        prop_assert_eq!(first.checked_add(second).unwrap(), whole);
        prop_assert_eq!(second.checked_add(first).unwrap(), whole);
        let first_metric = first.convert_unit(TonUnit::Metric).unwrap();
        let second_metric = second.convert_unit(TonUnit::Metric).unwrap();
        prop_assert_eq!(
            first_metric.checked_add(second_metric).unwrap(),
            whole.convert_unit(TonUnit::Metric).unwrap()
        );
    }
}
