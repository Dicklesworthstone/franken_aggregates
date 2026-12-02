#![forbid(unsafe_code)]
//! GATE-PLANT-01 M0 exercise of HEAD `fquarry-core::units` and `fquarry-core::money` against
//! the frozen fixtures under `crates/fquarry-verify/fixtures/known_answers/gate-plant-01/`.
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`,
//! BD-013 AC 7) while proving that HEAD's `Qty`, `QtyBasis`, `TonUnit`, `MassState`,
//! `TonDenominator`, `ExactRatio`, `UnitRate`, and `ExactMoney` reproduce exact `GATE-PLANT-01`
//! LP objective recomputation, half-even cents quantization AFTER exact certification, KA-AGG-02/04/05
//! arithmetic, KA-AGG-14 Whiten closure, E273 slate closure, and basis-separation refusals
//! (`FQUARRY-REF-102`, `BD-021.05` / `fq-hbb`).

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
        .join("../fquarry-verify/fixtures/known_answers/gate-plant-01")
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

fn parse_ratio_array(raw: &str) -> Vec<ExactRatio> {
    let inner = raw
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .expect("array brackets")
        .trim();
    let mut items = Vec::new();
    let mut in_single = false;
    let mut start = 0usize;
    for (idx, ch) in inner.char_indices() {
        if ch == '\'' {
            if !in_single {
                start = idx + 1;
                in_single = true;
            } else {
                items.push(parse_canonical_ratio(&inner[start..idx]));
                in_single = false;
            }
        }
    }
    items
}

fn usd_fob_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-M0-GATE-PLANT-01",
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
fn core_money_and_units_recompute_lp_cases_a_through_e_and_post_cents_after_exact_eval() {
    for case in [
        "lp-case-a",
        "lp-case-b",
        "lp-case-c",
        "lp-case-d",
        "lp-case-e",
    ] {
        let fix = load_fixture_scalars(case);
        let t1 = parse_canonical_ratio(&fix["expected.t1_hours"]);
        let t2 = parse_canonical_ratio(&fix["expected.t2_hours"]);
        let m_cost = parse_canonical_ratio(&fix["inputs.feed_cost_usd_per_st"]);
        let f1 = parse_canonical_ratio(&fix["inputs.s1_feed_tph"]);
        let f2 = parse_canonical_ratio(&fix["inputs.s2_feed_tph"]);
        let r1 = parse_ratio_array(&fix["inputs.s1_product_tph"]);
        let r2 = parse_ratio_array(&fix["inputs.s2_product_tph"]);
        let c = parse_ratio_array(&fix["inputs.contributions_usd_per_st"]);
        let d = parse_ratio_array(&fix["inputs.overflow_costs_usd_per_st"]);
        let sold = parse_ratio_array(&fix["expected.sold_dry_st"]);
        let ovf = parse_ratio_array(&fix["expected.overflow_dry_st"]);
        let prod = parse_ratio_array(&fix["expected.produced_dry_st"]);

        let feed_basis = QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::RawFeed,
        };
        let sale_basis = QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::SaleableProduced,
        };

        // Recompute feed cost via UnitRate + Qty::charge.
        let feed_total = qty_dry_st(
            f1.checked_mul(t1)
                .unwrap()
                .checked_add(f2.checked_mul(t2).unwrap())
                .unwrap(),
            TonDenominator::RawFeed,
        );
        let feed_rate = UnitRate::new(m_cost, usd_fob_basis(), feed_basis.id().unwrap());
        let feed_spend = feed_total.charge(&feed_rate).unwrap();

        // Recompute exact product revenue minus overflow cost via UnitRate + Qty::charge.
        let mut net_exact = ExactMoney::new(usd_fob_basis(), ExactRatio::from_integer(0))
            .checked_sub(&feed_spend)
            .unwrap();
        for j in 0..4 {
            let p_j = r1[j]
                .checked_mul(t1)
                .unwrap()
                .checked_add(r2[j].checked_mul(t2).unwrap())
                .unwrap();
            assert_eq!(p_j, prod[j], "{case} prod[{j}] mismatch");
            let s_qty = qty_dry_st(sold[j], TonDenominator::SaleableProduced);
            let o_qty = qty_dry_st(ovf[j], TonDenominator::SaleableProduced);
            assert_eq!(
                s_qty.checked_add(o_qty).unwrap().amount(),
                prod[j],
                "{case} balance[{j}] mismatch"
            );
            let c_rate = UnitRate::new(c[j], usd_fob_basis(), sale_basis.id().unwrap());
            let d_rate = UnitRate::new(d[j], usd_fob_basis(), sale_basis.id().unwrap());
            net_exact = net_exact
                .checked_add(&s_qty.charge(&c_rate).unwrap())
                .unwrap()
                .checked_sub(&o_qty.charge(&d_rate).unwrap())
                .unwrap();
        }

        let expected_obj = parse_canonical_ratio(&fix["expected.objective_usd"]);
        assert_eq!(
            net_exact.amount(),
            expected_obj,
            "{case} exact obj mismatch"
        );
        let posted = net_exact.post().unwrap();
        assert_eq!(
            posted.money.minor_units(),
            fix["expected.objective_cents_half_even"]
                .parse::<i128>()
                .unwrap(),
            "{case} half-even cents mismatch"
        );
    }
}

#[test]
fn core_units_and_money_reproduce_ka02_ka04_ka05_ka14_and_e273_with_basis_guards() {
    // KA-AGG-02 mass closure + carry/disposal via Qty and UnitRate.
    let fix2 = load_fixture_scalars("ka-agg-02-04-05");
    let feed = qty_dry_st(
        parse_canonical_ratio(&fix2["inputs.ka02_feed_dry_st"]),
        TonDenominator::RawFeed,
    );
    let prem = qty_dry_st(
        parse_canonical_ratio(&fix2["inputs.ka02_premium_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    let fines = qty_dry_st(
        parse_canonical_ratio(&fix2["inputs.ka02_fines_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    let loss = qty_dry_st(
        parse_canonical_ratio(&fix2["inputs.ka02_loss_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    assert_eq!(
        prem.checked_add(fines)
            .unwrap()
            .checked_add(loss)
            .unwrap()
            .amount(),
        feed.amount()
    );
    // Basis separation guard: cannot directly add RawFeed and SaleableProduced Qty (FQUARRY-REF-102).
    let mix_err = feed.checked_add(prem).unwrap_err();
    assert!(matches!(mix_err, UnitsError::IncompatibleBasis(_)));
    assert_eq!(mix_err.code(), FQUARRY_REF_102);
    assert_eq!(mix_err.exit_code(), 3);

    let sale_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::SaleableProduced,
    };
    let prem_rate = UnitRate::new(
        parse_canonical_ratio(&fix2["inputs.ka02_premium_margin_usd_per_st"]),
        usd_fob_basis(),
        sale_basis.id().unwrap(),
    );
    let carry_rate = UnitRate::new(
        parse_canonical_ratio(&fix2["inputs.ka02_fines_carry_usd_per_st"]),
        usd_fob_basis(),
        sale_basis.id().unwrap(),
    );
    let disp_rate = UnitRate::new(
        parse_canonical_ratio(&fix2["inputs.ka02_fines_disposal_usd_per_st"]),
        usd_fob_basis(),
        sale_basis.id().unwrap(),
    );
    let gross = prem.charge(&prem_rate).unwrap();
    assert_eq!(
        gross.amount(),
        parse_canonical_ratio(&fix2["expected.ka02_gross_usd"])
    );
    assert_eq!(
        gross
            .checked_sub(&fines.charge(&carry_rate).unwrap())
            .unwrap()
            .amount(),
        parse_canonical_ratio(&fix2["expected.ka02_net_carry_usd"])
    );
    assert_eq!(
        gross
            .checked_sub(&fines.charge(&disp_rate).unwrap())
            .unwrap()
            .amount(),
        parse_canonical_ratio(&fix2["expected.ka02_net_disposal_usd"])
    );

    // KA-AGG-14 Whiten product sum closure + ShortTon <-> MetricTonne exact round-trip.
    let fix14 = load_fixture_scalars("ka-agg-14-whiten");
    let p14 = parse_ratio_array(&fix14["expected.p_ascending"]);
    let p_sum = qty_dry_st(p14[0], TonDenominator::SaleableProduced)
        .checked_add(qty_dry_st(p14[1], TonDenominator::SaleableProduced))
        .unwrap();
    assert_eq!(
        p_sum.amount(),
        parse_canonical_ratio(&fix14["expected.total_product_tph"])
    );
    let metric = p_sum.convert_unit(TonUnit::Metric).unwrap();
    assert_eq!(metric.convert_unit(TonUnit::Short).unwrap(), p_sum);

    // E273 reported slate: 950,000 named dry + 50,000 named dest = 1,000,000 dry st; wet vs dry refused.
    let fix7 = load_fixture_scalars("reported-slate-e273");
    let named = parse_ratio_array(&fix7["inputs.named_output_dry_st"]);
    let mut sum_qty = qty_dry_st(
        ExactRatio::from_integer(0),
        TonDenominator::SaleableProduced,
    );
    for v in named {
        sum_qty = sum_qty
            .checked_add(qty_dry_st(v, TonDenominator::SaleableProduced))
            .unwrap();
    }
    assert_eq!(
        sum_qty.amount(),
        parse_canonical_ratio(&fix7["expected.e273_named_dry_total_st"])
    );
    let dest = qty_dry_st(
        parse_canonical_ratio(&fix7["inputs.stipulated_named_dest_dry_st"]),
        TonDenominator::SaleableProduced,
    );
    assert_eq!(
        sum_qty.checked_add(dest).unwrap().amount(),
        parse_canonical_ratio(&fix7["expected.stipulated_dry_total_st"])
    );
    let wet_water = Qty::with_basis(
        parse_canonical_ratio(&fix7["inputs.water_in_st"]),
        QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::SaleableProduced,
        },
    );
    assert_eq!(
        sum_qty.checked_add(wet_water).unwrap_err().code(),
        FQUARRY_REF_102
    );
}
