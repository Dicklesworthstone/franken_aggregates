#![forbid(unsafe_code)]
//! `GATE-TWIN-01` M0 exercise of HEAD `fquarry-core::money`, `fquarry-core::units`, and
//! `fquarry-core::contract` against the frozen fixtures under
//! `crates/fquarry-verify/fixtures/known_answers/gate-twin-01/` (`BD-021.14` / `fq-gwx`).
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`)
//! while verifying that HEAD's `ExactRatio`, `UnitRate`, `ExactMoney`, `Qty`, `TonUnit`,
//! `QuantityClaim`, `MissingValue`, and `AbsenceRecord` reproduce `TWIN-B07`, `TWIN-B08`,
//! `TWIN-B10`, `TWIN-A1`, `TWIN-A3`, and `TWIN-P3` without floats or silent zero-coercion.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use fquarry_core::contract::{
    AbsenceClass, AbsenceRecord, ClaimError, ClaimScope, DerivationRecipeId, EvidenceClass,
    KnowledgeState, MeasurandFamily, MeasurandId, MissingValue, ObservationOperatorId,
    QuantityClaim, SourceEvidence, SourceRecordId, SumRecipe, aggregate_quantities,
};
use fquarry_core::ids::{
    CountedFlowId, MethodEditionId, SimRunId, SimWorldId, SiteCalendarId, SupportId, WitnessRef,
    WorldRef,
};
use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
    UnitRate,
};
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_core::units::{
    FQUARRY_REF_102, MassState, Qty, QtyBasis, TonDenominator, TonUnit, UnitsError,
};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fquarry-verify/fixtures/known_answers/gate-twin-01")
        .join(format!("{name}.toml"))
}

fn load_fixture_scalars(name: &str) -> BTreeMap<String, String> {
    let raw = fs::read_to_string(fixture_path(name))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"));
    let mut section = String::new();
    let mut out = BTreeMap::new();
    let mut in_multiline = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if in_multiline {
            if trimmed.contains("\"\"\"") {
                in_multiline = false;
            }
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') && !trimmed.starts_with("[[") {
            section = trimmed[1..trimmed.len() - 1].trim().to_string();
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = if section.is_empty() {
            k.trim().to_string()
        } else {
            format!("{section}.{}", k.trim())
        };
        let val = v.trim();
        if let Some(rest) = val.strip_prefix("\"\"\"") {
            if !rest.contains("\"\"\"") {
                in_multiline = true;
            }
            continue;
        }
        if ((val.starts_with('\'') && val.ends_with('\''))
            || (val.starts_with('"') && val.ends_with('"')))
            && val.len() >= 2
        {
            out.insert(key, val[1..val.len() - 1].to_string());
        } else {
            out.insert(key, val.to_string());
        }
    }
    out
}

fn parse_canonical_ratio(s: &str) -> ExactRatio {
    let rest = s
        .strip_prefix(r#"{"num":""#)
        .unwrap_or_else(|| panic!("expected canonical ExactRatio JSON, got `{s}`"));
    let (n, rest) = rest
        .split_once(r#"","den":""#)
        .unwrap_or_else(|| panic!("expected den separator in `{s}`"));
    let d = rest
        .strip_suffix(r#""}"#)
        .unwrap_or_else(|| panic!("expected closing brace in `{s}`"));
    let num: i128 = n.parse().expect("valid i128 num");
    let den: u128 = d.parse().expect("valid u128 den");
    ExactRatio::new(num, den).expect("valid ExactRatio")
}

fn usd_delivered_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-M0-GATE-TWIN-01",
        PriceBasis {
            freight: FreightResponsibility::Delivered,
            freight_adjustment: FreightAdjustment::Unadjusted,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap()
    .with_rounding_policy(RoundingPolicy::HalfEven)
}

fn dry_st_basis() -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    }
}

#[test]
fn core_money_and_units_reproduce_twin_b07_b08_a1_and_a3() {
    let basis = usd_delivered_basis();
    let q_basis = dry_st_basis();

    // 1. TWIN-B07 delivered cost ($22.80/st direct vs $26.20/st via yard, gap $3.40/st).
    let b07 = load_fixture_scalars("twin-b07-omitted-route");
    let fob = parse_canonical_ratio(&b07["inputs.fob_usd_per_st"]);
    let road_rate = parse_canonical_ratio(&b07["inputs.road_rate_usd_per_st_mi"]);
    let rail = parse_canonical_ratio(&b07["inputs.yard_rail_usd_per_st"]);
    let handling = parse_canonical_ratio(&b07["inputs.yard_handling_usd_per_st"]);
    let direct_mi = parse_canonical_ratio(&b07["inputs.direct_local_miles"]);
    let yard_mi = parse_canonical_ratio(&b07["inputs.yard_last_mile_miles"]);

    let direct_per_st = fob
        .checked_add(road_rate.checked_mul(direct_mi).unwrap())
        .unwrap();
    let yard_per_st = fob
        .checked_add(road_rate.checked_mul(yard_mi).unwrap())
        .unwrap()
        .checked_add(rail)
        .unwrap()
        .checked_add(handling)
        .unwrap();
    let gap_per_st = yard_per_st.checked_sub(direct_per_st).unwrap();

    let one_st = Qty::with_basis(ExactRatio::from_integer(1), q_basis);
    let direct_money = one_st
        .charge(&UnitRate::new(
            direct_per_st,
            basis.clone(),
            q_basis.id().unwrap(),
        ))
        .unwrap();
    let yard_money = one_st
        .charge(&UnitRate::new(
            yard_per_st,
            basis.clone(),
            q_basis.id().unwrap(),
        ))
        .unwrap();
    let gap_money = yard_money.checked_sub(&direct_money).unwrap();

    assert_eq!(
        direct_per_st,
        parse_canonical_ratio(&b07["expected.direct_delivered_usd_per_st"])
    );
    assert_eq!(direct_money.post().unwrap().money.minor_units(), 2280);
    assert_eq!(
        yard_per_st,
        parse_canonical_ratio(&b07["expected.yard_delivered_usd_per_st"])
    );
    assert_eq!(yard_money.post().unwrap().money.minor_units(), 2620);
    assert_eq!(
        gap_per_st,
        parse_canonical_ratio(&b07["expected.cost_gap_usd_per_st"])
    );
    assert_eq!(gap_money.post().unwrap().money.minor_units(), 340);

    // 2. TWIN-B08 exact verified st <-> t conversion (0.90718474) and mixed-unit refusal (REF-102).
    let b08 = load_fixture_scalars("twin-b08-unit-mismatch");
    let st_qty = Qty::with_basis(
        parse_canonical_ratio(&b08["inputs.verified_short_tons"]),
        q_basis,
    );
    let mt_qty = st_qty.convert_unit(TonUnit::Metric).unwrap();
    assert_eq!(
        mt_qty.amount(),
        parse_canonical_ratio(&b08["expected.verified_metric_tonnes"])
    );
    let rt_st = mt_qty.convert_unit(TonUnit::Short).unwrap();
    assert_eq!(rt_st.amount(), st_qty.amount());
    let mix_err = st_qty.checked_add(mt_qty).unwrap_err();
    assert!(matches!(mix_err, UnitsError::IncompatibleBasis(_)));
    assert_eq!(mix_err.code(), FQUARRY_REF_102);

    // 3. TWIN-A1 rail option value V(A) = 3 * min(max(0, 35,000 - A), yard_cap) - 18,000 + mutations.
    let a1 = load_fixture_scalars("twin-a1-opposite-decisions");
    let disp_rate = UnitRate::new(
        parse_canonical_ratio(&a1["inputs.displacement_usd_per_st"]),
        basis.clone(),
        q_basis.id().unwrap(),
    );
    let opt_cost = ExactMoney::new(
        basis.clone(),
        parse_canonical_ratio(&a1["inputs.rail_option_cost_usd"]),
    );
    let eval_v = |avail: i128, cap: i128| -> ExactMoney {
        let displaced = (35_000 - avail).max(0).min(cap);
        let q = Qty::with_basis(ExactRatio::from_integer(displaced), q_basis);
        q.charge(&disp_rate)
            .unwrap()
            .checked_sub(&opt_cost)
            .unwrap()
    };
    assert_eq!(
        eval_v(20_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.v_at_20k_usd"])
    );
    assert_eq!(
        eval_v(30_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.v_at_30k_usd"])
    );
    assert_eq!(
        eval_v(40_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.v_at_40k_usd"])
    );
    assert_eq!(
        eval_v(31_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.mut_lb_31k_usd"])
    );
    assert_eq!(
        eval_v(31_000 - 7_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.mut_31k_7k_committed_usd"])
    );
    assert_eq!(
        eval_v(25_000, 15_000).amount(),
        parse_canonical_ratio(&a1["expected.mut_ub_25k_sufficient_yard_usd"])
    );
    assert_eq!(
        eval_v(25_000, 5_000).amount(),
        parse_canonical_ratio(&a1["expected.mut_ub_25k_5k_yard_usd"])
    );

    // 4. TWIN-A3 dispatch recourse cash advantages ($5 - $3 = $2; $10 - $3 = $7).
    let a3 = load_fixture_scalars("twin-a3-dispatch-information-cut");
    let guar = ExactMoney::new(
        basis.clone(),
        parse_canonical_ratio(&a3["inputs.guaranteed_lane_cost_usd"]),
    );
    let rand_mm = ExactMoney::new(
        basis.clone(),
        parse_canonical_ratio(&a3["expected.randomized_minimax_usd"]),
    );
    let fixed_wc = ExactMoney::new(
        basis,
        parse_canonical_ratio(&a3["expected.fixed_worst_case_usd"]),
    );
    assert_eq!(
        rand_mm.checked_sub(&guar).unwrap().amount(),
        parse_canonical_ratio(&a3["expected.advantage_vs_randomized_usd"])
    );
    assert_eq!(
        fixed_wc.checked_sub(&guar).unwrap().amount(),
        parse_canonical_ratio(&a3["expected.advantage_vs_fixed_usd"])
    );
}

#[test]
fn core_contract_preserves_suppressed_and_typed_absence_without_zero_coercion() {
    let world = WorldRef::Sim(
        SimRunId::new("twin-m0-run").unwrap(),
        SimWorldId::new("twin-m0-world").unwrap(),
    );
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(1_767_225_600_000_000_000),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(1_772_323_200_000_000_000),
            witness: WitnessRef::new("twin-m0-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"a".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("twin-cal-v1").unwrap(),
        source_cut: WireDigest::parse_hex(&"b".repeat(64)).unwrap(),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("twin-cov-witness").unwrap(),
        },
    })
    .unwrap();

    let scope = ClaimScope {
        cut: cut.id().clone(),
        world,
        measurand: MeasurandId::new("reported-annual-tonnage").unwrap(),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("issuer-property-production-v1").unwrap(),
        },
        method_edition: MethodEditionId::new("sec-item-1304-v1").unwrap(),
        support: SupportId::new("site:withheld-01:2025").unwrap(),
        counted_flow: CountedFlowId::new("annual-production").unwrap(),
        basis: dry_st_basis(),
    };
    let ev = SourceEvidence {
        record: SourceRecordId::new("src:twin-b10-w-cell").unwrap(),
        class: EvidenceClass::Measured,
        restrictions: BTreeSet::new(),
        calibration: None,
    };

    // TWIN-B10: Suppressed W cell projects as Redacted with value=None (never 0) and refuses aggregation.
    let w_claim =
        QuantityClaim::without_value(scope.clone(), MissingValue::Suppressed, ev.clone()).unwrap();
    let granted = BTreeSet::new();
    let proj_w = w_claim.project_at_cut(&scope, &cut, &granted).unwrap();
    assert_eq!(proj_w.state, KnowledgeState::Redacted);
    assert_eq!(proj_w.value, None);

    let recipe = SumRecipe {
        id: DerivationRecipeId::new("recipe:twin-sum").unwrap(),
        scope: scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    };
    let agg_w_err = aggregate_quantities(&recipe, &[&w_claim]).unwrap_err();
    assert_eq!(agg_w_err, ClaimError::ScopeUnavailable);

    // TWIN-P3: Typed selection absence stays AbsenceRecord (NotObservable, value=None), never coerced to 0.
    let abs_rec = AbsenceRecord::uninformative(scope.clone(), AbsenceClass::A1).unwrap();
    let abs_claim = QuantityClaim::without_value(
        scope.clone(),
        MissingValue::absence(abs_rec),
        SourceEvidence {
            record: SourceRecordId::new("src:twin-p3-none-mat").unwrap(),
            ..ev
        },
    )
    .unwrap();
    let proj_abs = abs_claim.project_at_cut(&scope, &cut, &granted).unwrap();
    assert_eq!(proj_abs.state, KnowledgeState::NotObservable);
    assert_eq!(proj_abs.value, None);
    assert_eq!(
        aggregate_quantities(&recipe, &[&abs_claim]).unwrap_err(),
        ClaimError::NoNumericRepresentation
    );
}
