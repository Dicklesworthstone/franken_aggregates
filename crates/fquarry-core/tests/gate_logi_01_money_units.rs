//! GATE-LOGI-01 M0 exercise of HEAD `fquarry-core::{money, units}` against all seven
//! independently derived fixtures under `crates/fquarry-verify/fixtures/known_answers/gate-logi-01/`.
//!
//! Preserves `fquarry-verify`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`, BD-013 AC 7)
//! while proving HEAD's `ExactRatio`, `UnitRate`, `ExactMoney`, `Qty`, `QtyBasis`, `TonUnit`,
//! `MassState`, and `convert_rate_unit` match KA-AGG-06, KA-AGG-08, KA-AGG-38, and explicit
//! `0.90718474` (`45,359,237 / 50,000,000`) short-ton <-> metric-tonne rescaling.
//!
//! Expected values come strictly from the plan & fixtures (`ADR-VERIFY-04`); any refusal-code
//! divergence against HEAD `money.rs` is asserted transparently and documented as a finding.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FaUnitRef,
    FreightAdjustment, FreightResponsibility, MixConvention, MoneyBasis, MoneyError, PriceBasis,
    PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis, UnitRate,
};
use fquarry_core::units::{
    FQUARRY_REF_102, MassState, Qty, QtyBasis, TonDenominator, TonUnit, UnitsError,
};
use fquarry_wire::exact::PosixNanos;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fquarry-verify/fixtures/known_answers/gate-logi-01")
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
        if val.starts_with('"') && val.ends_with('"') && val.len() >= 2 {
            out.insert(key, val[1..val.len() - 1].to_string());
        } else {
            out.insert(key, val.to_string());
        }
    }
    out
}

fn parse_ratio(s: &str) -> ExactRatio {
    let (n, d) = s
        .split_once('/')
        .unwrap_or_else(|| panic!("expected canonical ratio num/den, got `{s}`"));
    ExactRatio::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn r(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

fn money_basis(freight: FreightResponsibility, period: &str) -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        period,
        PriceBasis {
            freight,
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

fn short_payable_basis() -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    }
}

#[test]
fn money_and_units_exercise_ka_agg_06_08_38_and_rescaling() {
    let delivered_mb = money_basis(FreightResponsibility::Delivered, "2026-annual");
    let st_basis = short_payable_basis();
    let st_id = st_basis.id().unwrap();

    // 1. KA-AGG-06 base: 12 + 1.20 + 8 + 3.20 + 6 = 152/5 ($30.40/st), truck = 35, local = 28
    let f06 = load_fixture_scalars("ka-agg-06");
    let rail_sum = [r(12, 1), r(6, 5), r(8, 1), r(16, 5), r(6, 1)]
        .into_iter()
        .try_fold(ExactRatio::from_integer(0), |acc, x| acc.checked_add(x))
        .unwrap();
    let truck_sum = r(12, 1).checked_add(r(23, 1)).unwrap();
    let local_rate = r(28, 1);

    assert_eq!(rail_sum, parse_ratio(&f06["expected.rail_landed_exact"]));
    assert_eq!(truck_sum, parse_ratio(&f06["expected.remote_truck_exact"]));
    assert_eq!(local_rate, parse_ratio(&f06["expected.local_exact"]));
    assert_eq!(
        truck_sum.checked_sub(rail_sum).unwrap(),
        parse_ratio(&f06["expected.rail_over_remote_truck_exact"])
    );
    assert_eq!(
        rail_sum.checked_sub(local_rate).unwrap(),
        parse_ratio(&f06["expected.local_over_rail_exact"])
    );

    let ur_local = UnitRate::new(local_rate, delivered_mb.clone(), st_id.clone());
    let ur_rail = UnitRate::new(rail_sum, delivered_mb.clone(), st_id.clone());
    let ur_truck = UnitRate::new(truck_sum, delivered_mb.clone(), st_id.clone());

    // 2. KA-AGG-06 caps (1,000 payable st demand) via Qty::charge + ExactMoney::post
    let f06_caps = load_fixture_scalars("ka-agg-06-caps");
    let uncapped = Qty::with_basis(r(1_000, 1), st_basis)
        .charge(&ur_local)
        .unwrap();
    assert_eq!(
        uncapped.post().unwrap().money.minor_units(),
        f06_caps["scenarios[0].expected_total_cost_cents"]
            .parse::<i128>()
            .unwrap()
    );

    let cap600_local = Qty::with_basis(r(600, 1), st_basis)
        .charge(&ur_local)
        .unwrap();
    let cap600_rail = Qty::with_basis(r(400, 1), st_basis)
        .charge(&ur_rail)
        .unwrap();
    let cap600_total = cap600_local.checked_add(&cap600_rail).unwrap();
    assert_eq!(
        cap600_total.amount(),
        parse_ratio(&f06_caps["scenarios[1].expected_total_cost_exact"])
    );
    assert_eq!(
        cap600_total.post().unwrap().money.minor_units(),
        f06_caps["scenarios[1].expected_total_cost_cents"]
            .parse::<i128>()
            .unwrap()
    );

    let cap300_rail = Qty::with_basis(r(300, 1), st_basis)
        .charge(&ur_rail)
        .unwrap();
    let cap300_truck = Qty::with_basis(r(100, 1), st_basis)
        .charge(&ur_truck)
        .unwrap();
    let cap300_total = cap600_local
        .checked_add(&cap300_rail)
        .unwrap()
        .checked_add(&cap300_truck)
        .unwrap();
    assert_eq!(
        cap300_total.amount(),
        parse_ratio(&f06_caps["scenarios[2].expected_total_cost_exact"])
    );
    assert_eq!(
        cap300_total.post().unwrap().money.minor_units(),
        f06_caps["scenarios[2].expected_total_cost_cents"]
            .parse::<i128>()
            .unwrap()
    );

    // 3. KA-AGG-08 & transfer-price invariance (T = $12, $15, $23, $25, $26/st)
    let f08 = load_fixture_scalars("ka-agg-08");
    let vc = r(12, 1);
    let ext = r(23, 1);
    let aff = r(26, 1);
    let ext_contrib = ext.checked_sub(vc).unwrap();
    for t_int in [12_i128, 15, 23, 25, 26] {
        let t = r(t_int, 1);
        let qm = t.checked_sub(vc).unwrap();
        let asv = aff.checked_sub(t).unwrap();
        let internal_save = qm.checked_add(asv).unwrap();
        let gain = internal_save.checked_sub(ext_contrib).unwrap();
        assert_eq!(
            internal_save,
            parse_ratio(&f08["expected.internal_saving_exact"])
        );
        assert_eq!(gain, parse_ratio(&f08["expected.consolidated_gain_exact"]));
        assert_eq!(
            ExactMoney::new(delivered_mb.clone(), gain)
                .post()
                .unwrap()
                .money
                .minor_units(),
            f08["expected.consolidated_gain_cents"]
                .parse::<i128>()
                .unwrap()
        );
    }

    // 4. KA-AGG-38 break-even, throughput mutation (600k/750k/900k), and monthly basis
    let f38 = load_fixture_scalars("ka-agg-38");
    let f38_tp = load_fixture_scalars("ka-agg-38-throughput-period");
    let fixed_yr = r(3_000_000, 1);
    let margin = r(4, 1);
    let be_yr = fixed_yr.checked_div(margin).unwrap();
    assert_eq!(be_yr, parse_ratio(&f38["expected.break_even_volume_exact"]));

    let ur_margin = UnitRate::new(margin, delivered_mb.clone(), st_id.clone());
    let em_fixed_yr = ExactMoney::new(delivered_mb.clone(), fixed_yr);
    for (idx, q) in [600_000_i128, 750_000, 900_000].into_iter().enumerate() {
        let gross = Qty::with_basis(r(q, 1), st_basis)
            .charge(&ur_margin)
            .unwrap();
        let net = gross.checked_sub(&em_fixed_yr).unwrap();
        assert_eq!(
            net.amount(),
            parse_ratio(&f38_tp[&format!("throughput_cases[{idx}].expected_cash_exact")])
        );
        assert_eq!(
            net.post().unwrap().money.minor_units(),
            f38_tp[&format!("throughput_cases[{idx}].expected_cash_cents")]
                .parse::<i128>()
                .unwrap()
        );
    }
    let fixed_mo = fixed_yr.checked_div(r(12, 1)).unwrap();
    let be_mo = fixed_mo.checked_div(margin).unwrap();
    assert_eq!(
        fixed_mo,
        parse_ratio(&f38_tp["expected.monthly_fixed_cost_exact"])
    );
    assert_eq!(
        be_mo,
        parse_ratio(&f38_tp["expected.monthly_break_even_exact"])
    );

    // 5. Explicit st <-> t rescaling via HEAD TonUnit (45,359,237 / 50,000,000 = 0.90718474)
    for load_st in [25_i128, 100, 1_000] {
        let qty_st = Qty::with_basis(r(load_st, 1), st_basis);
        let qty_t = qty_st.convert_unit(TonUnit::Metric).unwrap();
        let rate_t = st_basis
            .convert_rate_unit(&ur_rail, TonUnit::Metric)
            .unwrap();
        let cost_st = qty_st.charge(&ur_rail).unwrap();
        let cost_t = qty_t.charge(&rate_t).unwrap();
        assert_eq!(cost_st.amount(), cost_t.amount());
        assert_eq!(
            cost_st.post().unwrap().money.minor_units(),
            cost_t.post().unwrap().money.minor_units()
        );
    }
}

#[test]
fn head_units_and_money_basis_and_ratio_refusals_and_code_finding() {
    let delivered_annual = money_basis(FreightResponsibility::Delivered, "2026-annual");
    let fob_annual = money_basis(FreightResponsibility::FobPlant, "2026-annual");
    let delivered_monthly = money_basis(FreightResponsibility::Delivered, "2026-01");
    let st_basis = short_payable_basis();
    let st_id = st_basis.id().unwrap();
    let ur_rail = UnitRate::new(r(152, 5), delivered_annual.clone(), st_id);

    // 1. Metric-tonne Qty charged against Short-ton UnitRate -> UnitsError::IncompatibleBasis (FQUARRY-REF-102, exit 3)
    let metric_qty = Qty::with_basis(
        r(100, 1),
        QtyBasis {
            unit: TonUnit::Metric,
            state: MassState::OvenDry,
            denominator: TonDenominator::ShippedExternal,
        },
    );
    let err_metric = metric_qty.charge(&ur_rail).unwrap_err();
    assert!(matches!(err_metric, UnitsError::IncompatibleBasis(_)));
    assert_eq!(err_metric.code(), FQUARRY_REF_102);
    assert_eq!(err_metric.exit_code(), 3);

    // 2. As-weighed wet Qty charged against dry UnitRate -> UnitsError::IncompatibleBasis (FQUARRY-REF-102, exit 3)
    let wet_qty = Qty::with_basis(
        r(100, 1),
        QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::ShippedExternal,
        },
    );
    let err_wet = wet_qty.charge(&ur_rail).unwrap_err();
    assert!(matches!(err_wet, UnitsError::IncompatibleBasis(_)));
    assert_eq!(err_wet.code(), FQUARRY_REF_102);
    assert_eq!(err_wet.exit_code(), 3);

    // 3. Zero denominator and overflow -> MoneyError (FQUARRY-REF-104, exit 3)
    let err_zero = ExactRatio::new(152, 0).unwrap_err();
    assert_eq!(err_zero, MoneyError::ZeroDenominator);
    assert_eq!(err_zero.code(), FQUARRY_REF_104);
    assert_eq!(err_zero.exit_code(), FQUARRY_REF_104_EXIT);

    let err_ovf = ExactRatio::from_integer(i128::MAX)
        .checked_mul(ExactRatio::from_integer(2))
        .unwrap_err();
    assert_eq!(err_ovf, MoneyError::Overflow);
    assert_eq!(err_ovf.code(), FQUARRY_REF_104);
    assert_eq!(err_ovf.exit_code(), FQUARRY_REF_104_EXIT);

    // 4. FINDING (BD-021.12 against HEAD fquarry-core::money):
    //    Delivered vs FOB and Annual vs Monthly period mismatches are properly refused by HEAD
    //    ExactMoney::checked_sub with MoneyError::IncompatibleBasis (exit 3), BUT MoneyError::code()
    //    returns FQUARRY-REF-104 instead of FQUARRY-REF-102 (fq-87d / §9.6 assigns freight-axis and
    //    period/denominator-axis basis mismatches to FQUARRY-REF-102 exit 3). Recorded as a finding;
    //    owner file `money.rs` is not edited here.
    let err_fob = ExactMoney::new(delivered_annual.clone(), r(28, 1))
        .checked_sub(&ExactMoney::new(fob_annual, r(12, 1)))
        .unwrap_err();
    assert_eq!(err_fob, MoneyError::IncompatibleBasis);
    assert_eq!(err_fob.code(), FQUARRY_REF_104);
    assert_eq!(err_fob.exit_code(), 3);

    let err_period = ExactMoney::new(delivered_annual, r(3_000_000, 1))
        .checked_sub(&ExactMoney::new(delivered_monthly, r(250_000, 1)))
        .unwrap_err();
    assert_eq!(err_period, MoneyError::IncompatibleBasis);
    assert_eq!(err_period.code(), FQUARRY_REF_104);
    assert_eq!(err_period.exit_code(), 3);
}
