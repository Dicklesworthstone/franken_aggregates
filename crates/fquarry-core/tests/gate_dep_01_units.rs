#![forbid(unsafe_code)]
//! GATE-DEP-01 M0 exercise of HEAD `fquarry-core::units` and `fquarry-core::money` against
//! all six independently derived frozen fixtures under
//! `crates/fquarry-verify/fixtures/known_answers/gate-dep-01/`.
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`,
//! BD-013 AC 7) while proving that HEAD's `Qty`, `QtyBasis`, `TonUnit`, `MassState`,
//! `TonDenominator`, `ExactRatio`, `UnitRate`, and `ExactMoney` reproduce every exact `GATE-DEP-01`
//! rational, unit conversion, basis-separation refusal (`FQUARRY-REF-102`), and half-even cent
//! posting with zero floating point (`ADR-VERIFY-04`, `BD-021.03` / `fq-bm6`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
    UnitRate,
};
use fquarry_core::units::{
    FQUARRY_REF_102, MassState, Qty, QtyBasis, TonDenominator, TonUnit, UnitsError,
};
use fquarry_wire::exact::PosixNanos;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fquarry-verify/fixtures/known_answers/gate-dep-01")
        .join(format!("{name}.toml"))
}

fn load_fixture_scalars(name: &str) -> BTreeMap<String, String> {
    let raw = fs::read_to_string(fixture_path(name))
        .unwrap_or_else(|e| panic!("read fixture {name}: {e}"));
    let mut section = String::new();
    let mut array_idx: BTreeMap<String, usize> = BTreeMap::new();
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
        if trimmed.starts_with("[[") && trimmed.ends_with("]]") {
            let base = trimmed[2..trimmed.len() - 2].trim().to_string();
            let idx = *array_idx.entry(base.clone()).or_insert(0);
            *array_idx.get_mut(&base).unwrap() = idx + 1;
            section = format!("{base}[{idx}]");
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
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

fn r(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

fn usd_fob_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-M0-GATE-DEP-01",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap()
    .with_rounding_policy(RoundingPolicy::HalfEven)
}

fn qty_dry_st(amount: ExactRatio, denominator: TonDenominator) -> Qty {
    Qty::with_basis(
        amount,
        QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator,
        },
    )
}

#[test]
fn core_units_reproduces_dep01_legacy_scenario_and_enforces_basis_separation() {
    let fix = load_fixture_scalars("dep-01-legacy-scenario");
    let vol_yd3 = parse_canonical_ratio(&fix["inputs.volume_bank_yd3"]);
    let density = parse_canonical_ratio(&fix["inputs.bank_density_st_per_yd3"]);
    let gross_st = vol_yd3.checked_mul(density).unwrap();
    assert_eq!(
        gross_st,
        parse_canonical_ratio(&fix["expected.gross_in_place_dry_st"])
    );

    let gross_qty = qty_dry_st(gross_st, TonDenominator::Extracted);
    // Exact short-ton <-> metric-tonne round-trip through HEAD fquarry-core::units.
    let metric_qty = gross_qty.convert_unit(TonUnit::Metric).unwrap();
    assert_eq!(metric_qty.convert_unit(TonUnit::Short).unwrap(), gross_qty);

    // Exact AdditiveSequential (178.50 Mst = 178,500,000 dry st) and Multiplicative (186.7828896 Mst).
    let fractions: Vec<ExactRatio> = (0..5)
        .map(|i| parse_canonical_ratio(&fix[&format!("inputs.masks[{i}].loss_fraction")]))
        .collect();
    let sum_loss = fractions
        .iter()
        .try_fold(ExactRatio::from_integer(0), |acc, &f| acc.checked_add(f))
        .unwrap();
    let add_st = gross_st
        .checked_mul(ExactRatio::from_integer(1).checked_sub(sum_loss).unwrap())
        .unwrap();
    assert_eq!(
        add_st,
        parse_canonical_ratio(&fix["expected.additive_remaining_dry_st"])
    );
    assert_eq!(
        add_st
            .checked_div(ExactRatio::from_integer(1_000_000))
            .unwrap(),
        parse_canonical_ratio(&fix["expected.additive_remaining_mst"])
    );

    let mult_share = fractions
        .iter()
        .try_fold(ExactRatio::from_integer(1), |acc, &f| {
            acc.checked_mul(ExactRatio::from_integer(1).checked_sub(f).unwrap())
        })
        .unwrap();
    assert_eq!(
        mult_share,
        parse_canonical_ratio(&fix["expected.multiplicative_share"])
    );
    let mult_st = gross_st.checked_mul(mult_share).unwrap();
    assert_eq!(
        mult_st,
        parse_canonical_ratio(&fix["expected.multiplicative_remaining_dry_st"])
    );
    assert_eq!(
        mult_st
            .checked_div(ExactRatio::from_integer(1_000_000))
            .unwrap(),
        parse_canonical_ratio(&fix["expected.multiplicative_remaining_mst"])
    );

    // HEAD fquarry-core::units refuses adding Extracted (bank) and SaleableProduced quantities!
    let saleable_qty = qty_dry_st(r(10, 1), TonDenominator::SaleableProduced);
    let err = gross_qty.checked_add(saleable_qty).unwrap_err();
    assert!(matches!(err, UnitsError::IncompatibleBasis(_)));
    assert_eq!(err.code(), FQUARRY_REF_102);
    assert_eq!(err.exit_code(), 3);

    // HEAD fquarry-core::units also refuses mixing OvenDry with AsWeighedWet!
    let wet_qty = Qty::with_basis(
        r(10, 1),
        QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::Extracted,
        },
    );
    assert_eq!(
        gross_qty.checked_add(wet_qty).unwrap_err().code(),
        FQUARRY_REF_102
    );
}

#[test]
fn core_units_and_money_reproduce_dep02_ka_agg_21() {
    let fix = load_fixture_scalars("dep-02-ka-agg-21");
    let a_qty = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.source_a_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    let b_qty = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.source_b_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    let blend_qty = a_qty.checked_add(b_qty).unwrap();
    assert_eq!(
        blend_qty.amount(),
        parse_canonical_ratio(&fix["expected.blend_yield_dry_st"])
    );

    let a_c117 = parse_canonical_ratio(&fix["inputs.source_a_c117"]);
    let b_c117 = parse_canonical_ratio(&fix["inputs.source_b_c117"]);
    let fines = a_qty
        .amount()
        .checked_mul(a_c117)
        .unwrap()
        .checked_add(b_qty.amount().checked_mul(b_c117).unwrap())
        .unwrap()
        .checked_div(blend_qty.amount())
        .unwrap();
    assert_eq!(fines, parse_canonical_ratio(&fix["expected.blend_c117"]));

    // Royalty mutation via UnitRate + ExactMoney::post() (-$0.50/st -> -50 cents).
    let base_margin = parse_canonical_ratio(&fix["inputs.tranche_base_margin_usd_per_st"]);
    let roy_inc = parse_canonical_ratio(&fix["inputs.royalty_increase_usd_per_st"]);
    let mut_margin = base_margin.checked_sub(roy_inc).unwrap();
    assert_eq!(
        mut_margin,
        parse_canonical_ratio(&fix["expected.mutated_margin_usd_per_st"])
    );
    let posted = ExactMoney::new(usd_fob_basis(), mut_margin).post().unwrap();
    assert_eq!(
        posted.money.minor_units(),
        fix["expected.mutated_margin_cents"]
            .parse::<i128>()
            .unwrap()
    );

    // Rights horizon conservation via Qty::checked_add / checked_sub on Extracted dry short tons.
    let open = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.rights_opening_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let acq = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.rights_acquired_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let div = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.rights_divested_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let close = open.checked_add(acq).unwrap().checked_sub(div).unwrap();
    assert_eq!(
        close.amount(),
        parse_canonical_ratio(&fix["expected.rights_closing_bank_dry_st"])
    );
}

#[test]
fn core_units_and_money_reproduce_dep03_royalty_basis_and_refuse_wrong_denominator() {
    let fix = load_fixture_scalars("dep-03-royalty-basis");
    let roy_m = parse_canonical_ratio(&fix["inputs.royalties_usd_m"]);
    let ship_mst = parse_canonical_ratio(&fix["inputs.shipments_mst"]);
    let strip_m = parse_canonical_ratio(&fix["inputs.stripping_usd_m"]);

    let exact_rate = roy_m.checked_div(ship_mst).unwrap();
    assert_eq!(
        exact_rate,
        parse_canonical_ratio(&fix["expected.exact_royalty_rate_usd_per_st"])
    );
    let stripping_rate = strip_m.checked_div(ship_mst).unwrap();
    assert_eq!(
        stripping_rate,
        parse_canonical_ratio(&fix["expected.stripping_diagnostic_usd_per_st"])
    );

    // Preserved rounded sensitivities from $0.567/shipped st.
    let rounded_headline = parse_canonical_ratio(&fix["expected.headline_rounded_rate_usd_per_st"]);
    let s20 = parse_canonical_ratio(&fix["inputs.sensitivity_share_low"]);
    let s60 = parse_canonical_ratio(&fix["inputs.sensitivity_share_high"]);
    assert_eq!(
        rounded_headline.checked_div(s20).unwrap(),
        parse_canonical_ratio(&fix["expected.rounded_sensitivity_s20_usd_per_st"])
    );
    assert_eq!(
        rounded_headline.checked_div(s60).unwrap(),
        parse_canonical_ratio(&fix["expected.rounded_sensitivity_s60_usd_per_st"])
    );

    // Bind exact royalty UnitRate strictly to ShippedExternal short tons; charging Extracted bank tons fails FQUARRY-REF-102!
    let shipped_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let roy_unit_rate = UnitRate::new(exact_rate, usd_fob_basis(), shipped_basis.id().unwrap());
    let shipped_qty = Qty::with_basis(
        ship_mst
            .checked_mul(ExactRatio::from_integer(1_000_000))
            .unwrap(),
        shipped_basis,
    );
    let charged = shipped_qty.charge(&roy_unit_rate).unwrap().post().unwrap();
    // $128.6M = 12,860,000,000 cents exactly.
    assert_eq!(charged.money.minor_units(), 12_860_000_000);

    let bank_qty = qty_dry_st(r(100, 1), TonDenominator::Extracted);
    let wrong_den = bank_qty.charge(&roy_unit_rate).unwrap_err();
    assert_eq!(wrong_den.code(), FQUARRY_REF_102);
    assert_eq!(wrong_den.exit_code(), 3);
}

#[test]
fn core_units_reproduces_dep04_layer_projection() {
    let fix = load_fixture_scalars("dep-04-layer-projection");
    let open_bank = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.opening_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let ext_bank = qty_dry_st(
        parse_canonical_ratio(&fix["inputs.extracted_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let close_bank = open_bank.checked_sub(ext_bank).unwrap();
    assert_eq!(
        close_bank.amount(),
        parse_canonical_ratio(&fix["expected.closing_bank_dry_st"])
    );

    let open_yield = parse_canonical_ratio(&fix["inputs.opening_saleable_yield"]);
    let rev_yield = parse_canonical_ratio(&fix["inputs.revised_saleable_yield"]);
    let open_sale = qty_dry_st(
        open_bank.amount().checked_mul(open_yield).unwrap(),
        TonDenominator::SaleableProduced,
    );
    let ext_sale = qty_dry_st(
        ext_bank.amount().checked_mul(open_yield).unwrap(),
        TonDenominator::SaleableProduced,
    );
    let close_sale = qty_dry_st(
        close_bank.amount().checked_mul(rev_yield).unwrap(),
        TonDenominator::SaleableProduced,
    );
    let rem_pre_rev = open_sale.checked_sub(ext_sale).unwrap();
    let signed_rev = close_sale.checked_sub(rem_pre_rev).unwrap();
    assert_eq!(
        signed_rev.amount(),
        parse_canonical_ratio(&fix["expected.saleable_signed_revision_dry_st"])
    );
    assert_eq!(
        close_sale.amount(),
        parse_canonical_ratio(&fix["expected.closing_saleable_equiv_dry_st"])
    );
}

#[test]
fn core_units_and_money_reproduce_dep05_ka_agg_07_and_dep06_ghall4() {
    // DEP-05 KA-AGG-07
    let fix5 = load_fixture_scalars("dep-05-ka-agg-07");
    let base_op = parse_canonical_ratio(&fix5["inputs.base_haul_pumping_usd_per_st"]);
    let deep_op = parse_canonical_ratio(&fix5["inputs.deepened_haul_pumping_usd_per_st"]);
    let capex = parse_canonical_ratio(&fix5["inputs.development_capex_usd"]);
    let recov_st = parse_canonical_ratio(&fix5["inputs.recoverable_tonnage_st"]);
    let inc_op = deep_op.checked_sub(base_op).unwrap();
    let dev_unit = capex.checked_div(recov_st).unwrap();
    let total = inc_op.checked_add(dev_unit).unwrap();
    assert_eq!(
        total,
        parse_canonical_ratio(&fix5["expected.total_pre_discount_burden_usd_per_st"])
    );
    assert_eq!(
        ExactMoney::new(usd_fob_basis(), total)
            .post()
            .unwrap()
            .money
            .minor_units(),
        fix5["expected.total_pre_discount_burden_cents"]
            .parse::<i128>()
            .unwrap()
    );

    // Check all 4 recoverable-tonnage mutation points with ExactMoney half-even cents!
    for i in 0..4 {
        let r_st = parse_canonical_ratio(
            &fix5[&format!("expected.recoverable_mutations[{i}].recoverable_dry_st")],
        );
        let exp_b = parse_canonical_ratio(
            &fix5[&format!("expected.recoverable_mutations[{i}].burden_usd_per_st")],
        );
        let exp_cents: i128 = fix5
            [&format!("expected.recoverable_mutations[{i}].burden_cents_half_even")]
            .parse()
            .unwrap();
        let got = inc_op
            .checked_add(capex.checked_div(r_st).unwrap())
            .unwrap();
        assert_eq!(got, exp_b);
        assert_eq!(
            ExactMoney::new(usd_fob_basis(), got)
                .post()
                .unwrap()
                .money
                .minor_units(),
            exp_cents
        );
    }

    // DEP-06 G-HALL-4-AGG tenure conservation and FY-end price basis charge.
    let fix6 = load_fixture_scalars("dep-06-ghall4-and-rights");
    let owned = qty_dry_st(
        parse_canonical_ratio(&fix6["inputs.owned_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let leased = qty_dry_st(
        parse_canonical_ratio(&fix6["inputs.leased_bank_dry_st"]),
        TonDenominator::Extracted,
    );
    let total_bank = owned.checked_add(leased).unwrap();
    assert_eq!(
        total_bank.amount(),
        parse_canonical_ratio(&fix6["inputs.total_bank_dry_st"])
    );

    let fy_price = parse_canonical_ratio(&fix6["inputs.fy_end_price_usd_per_st"]);
    assert_eq!(
        ExactMoney::new(usd_fob_basis(), fy_price)
            .post()
            .unwrap()
            .money
            .minor_units(),
        fix6["inputs.fy_end_price_cents"].parse::<i128>().unwrap()
    );
}
