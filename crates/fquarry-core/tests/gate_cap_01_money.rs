//! GATE-CAP-01 M0 exercise of HEAD `fquarry-core::money` (`money.rs`) against all four
//! independently derived fixtures under `crates/fquarry-verify/fixtures/known_answers/gate-cap-01/`.
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`,
//! BD-013 AC 7) while proving that HEAD's `ExactRatio` and `ExactMoney` reproduce every exact
//! E020 DCF, land, day-zero mutation, mutated-control, and B8 terminal-vs-rail rational and
//! half-even cent posting with zero floating point and zero overflow (`ADR-VERIFY-04`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FaUnitRef,
    FreightAdjustment, FreightResponsibility, MixConvention, MoneyBasis, MoneyError, PriceBasis,
    PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
};
use fquarry_wire::exact::PosixNanos;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fquarry-verify/fixtures/known_answers/gate-cap-01")
        .join(format!("{name}.toml"))
}

/// Minimal read-only scalar extractor from the checked-in `gate-cap-01/*.toml` fixtures
/// (zero extra dev-dependencies).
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
    let num: i128 = n.parse().expect("valid i128 numerator");
    let den: u128 = d.parse().expect("valid u128 denominator");
    ExactRatio::new(num, den).expect("valid ExactRatio")
}

fn r(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

fn pow_ratio(base: ExactRatio, exp: u32) -> Result<ExactRatio, MoneyError> {
    let mut acc = ExactRatio::from_integer(1);
    for _ in 0..exp {
        acc = acc.checked_mul(base)?;
    }
    Ok(acc)
}

fn usd_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-M0-GATE-CAP-01",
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

fn post_millions_to_cents(amount_m: ExactRatio) -> i128 {
    let usd = amount_m
        .checked_mul(ExactRatio::from_integer(1_000_000))
        .expect("E020/B8 USD amount fits ExactRatio");
    ExactMoney::new(usd_basis(), usd)
        .post()
        .expect("half-even posting succeeds")
        .money
        .minor_units()
}

fn post_millions_to_2dp_string(amount_m: ExactRatio) -> String {
    // Round $M to 2 decimal places (hundredths of $M) via ExactMoney with minor_scale = 2.
    let minor = ExactMoney::new(usd_basis(), amount_m)
        .post()
        .expect("half-even 2dp $M rounding succeeds")
        .money
        .minor_units();
    let sign = if minor < 0 { "-" } else { "" };
    let mag = minor.unsigned_abs();
    format!("{sign}{}.{:02}", mag / 100, mag % 100)
}

fn e020_year_cash_flows(
    day0: ExactRatio,
    closure_y10: ExactRatio,
    land_y10: ExactRatio,
) -> Vec<(u32, ExactRatio)> {
    let mut flows = Vec::with_capacity(12);
    flows.push((0, day0));
    let two = r(2, 1);
    let p0 = r(22, 1);
    let c0 = r(12, 1);
    let gp = r(51, 50);
    let gc = r(41, 40);
    let sust = r(2, 1);
    for y in 1..=10u32 {
        let price = p0.checked_mul(pow_ratio(gp, y - 1).unwrap()).unwrap();
        let cost = c0.checked_mul(pow_ratio(gc, y - 1).unwrap()).unwrap();
        let margin = two.checked_mul(price.checked_sub(cost).unwrap()).unwrap();
        let mut cf = margin.checked_sub(sust).unwrap();
        if y == 10 {
            cf = cf.checked_add(closure_y10).unwrap();
        }
        flows.push((y, cf));
    }
    if land_y10.num() != 0 {
        flows.push((10, land_y10));
    }
    flows
}

fn npv_end_year(flows: &[(u32, ExactRatio)], rate: ExactRatio) -> ExactRatio {
    let one_plus_r = ExactRatio::from_integer(1).checked_add(rate).unwrap();
    let mut total = ExactRatio::from_integer(0);
    for &(y, amt) in flows {
        let df = pow_ratio(one_plus_r, y).unwrap();
        total = total.checked_add(amt.checked_div(df).unwrap()).unwrap();
    }
    total
}

fn eaa_exact(npv: ExactRatio, rate: ExactRatio, life_years: u32) -> ExactRatio {
    let one_plus_r = ExactRatio::from_integer(1).checked_add(rate).unwrap();
    let pow_n = pow_ratio(one_plus_r, life_years).unwrap();
    let af = pow_n
        .checked_sub(ExactRatio::from_integer(1))
        .unwrap()
        .checked_div(rate.checked_mul(pow_n).unwrap())
        .unwrap();
    npv.checked_div(af).unwrap()
}

#[test]
fn money_rs_exercises_e020_dcf_land_mutation_and_controls() {
    let rate = r(1, 10);

    // Exact rational powers for k = 0..=10 (no floating point)
    assert_eq!(
        pow_ratio(r(51, 50), 10).unwrap(),
        r(119_042_423_827_613_001, 97_656_250_000_000_000)
    );
    assert_eq!(
        pow_ratio(r(41, 40), 10).unwrap(),
        r(13_422_659_310_152_401, 10_485_760_000_000_000)
    );
    assert_eq!(
        pow_ratio(r(11, 10), 10).unwrap(),
        r(25_937_424_601, 10_000_000_000)
    );

    // 1. E020 DCF ($104.07M, $104,069,166.20) + all 10 year cash flows
    let dcf_fix = load_fixture_scalars("e020-dcf");
    let dcf_flows = e020_year_cash_flows(r(-10, 1), r(-8, 1), r(0, 1));
    for (idx, &(_, amt)) in dcf_flows.iter().enumerate() {
        let key = format!("dated_cash_flows[{idx}].amount_m");
        assert_eq!(amt, parse_ratio(&dcf_fix[&key]), "mismatch at {key}");
    }
    let e020_npv = npv_end_year(&dcf_flows, rate);
    assert_eq!(e020_npv, parse_ratio(&dcf_fix["expected.npv_exact_ratio"]));
    assert_eq!(
        post_millions_to_2dp_string(e020_npv),
        dcf_fix["expected.npv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(e020_npv),
        dcf_fix["expected.npv_cents"].parse::<i128>().unwrap()
    );

    // 2. Land variant (+$5.78M PV -> $109.85M, $109,852,315.54)
    let land_fix = load_fixture_scalars("e020-land");
    let land_pv = r(15, 1)
        .checked_div(pow_ratio(r(11, 10), 10).unwrap())
        .unwrap();
    assert_eq!(
        land_pv,
        parse_ratio(&land_fix["expected.land_pv_exact_ratio"])
    );
    assert_eq!(
        post_millions_to_2dp_string(land_pv),
        land_fix["expected.land_pv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(land_pv),
        land_fix["expected.land_pv_cents"].parse::<i128>().unwrap()
    );
    let land_flows = e020_year_cash_flows(r(-10, 1), r(-8, 1), r(15, 1));
    let land_npv = npv_end_year(&land_flows, rate);
    assert_eq!(land_npv, e020_npv.checked_add(land_pv).unwrap());
    assert_eq!(land_npv, parse_ratio(&land_fix["expected.npv_exact_ratio"]));
    assert_eq!(
        post_millions_to_2dp_string(land_npv),
        land_fix["expected.npv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(land_npv),
        land_fix["expected.npv_cents"].parse::<i128>().unwrap()
    );

    // 3. Labelled day-zero omission mutation diagnostic ($114.07M; land+mutation $119.85M)
    let mut_fix = load_fixture_scalars("e020-day-zero-mutation");
    let mut_flows = e020_year_cash_flows(r(0, 1), r(-8, 1), r(0, 1));
    let mut_npv = npv_end_year(&mut_flows, rate);
    assert_eq!(mut_npv, parse_ratio(&mut_fix["expected.npv_exact_ratio"]));
    assert_eq!(
        post_millions_to_2dp_string(mut_npv),
        mut_fix["expected.npv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(mut_npv),
        mut_fix["expected.npv_cents"].parse::<i128>().unwrap()
    );
    let mut_land_npv = mut_npv.checked_add(land_pv).unwrap();
    assert_eq!(
        mut_land_npv,
        parse_ratio(&mut_fix["expected.land_plus_mutation_exact_ratio"])
    );
    assert_eq!(
        post_millions_to_2dp_string(mut_land_npv),
        mut_fix["expected.land_plus_mutation_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(mut_land_npv),
        mut_fix["expected.land_plus_mutation_cents"]
            .parse::<i128>()
            .unwrap()
    );

    // 4. Mutated controls (distinct from $104.07M per INV-CAP-1)
    let drop_closure_flows = e020_year_cash_flows(r(-10, 1), r(0, 1), r(0, 1));
    let drop_closure_npv = npv_end_year(&drop_closure_flows, rate);
    assert_eq!(
        drop_closure_npv,
        parse_ratio(&dcf_fix["negative_controls[0].expected_npv_exact_ratio"])
    );
    assert_eq!(
        post_millions_to_2dp_string(drop_closure_npv),
        dcf_fix["negative_controls[0].expected_npv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(drop_closure_npv),
        dcf_fix["negative_controls[0].expected_npv_cents"]
            .parse::<i128>()
            .unwrap()
    );
    assert_ne!(drop_closure_npv, e020_npv);

    let mut moved_day0_flows = dcf_flows.clone();
    moved_day0_flows[0].0 = 1;
    let moved_day0_npv = npv_end_year(&moved_day0_flows, rate);
    assert_eq!(
        moved_day0_npv,
        parse_ratio(&dcf_fix["negative_controls[1].expected_npv_exact_ratio"])
    );
    assert_eq!(
        post_millions_to_2dp_string(moved_day0_npv),
        dcf_fix["negative_controls[1].expected_npv_display_m"]
    );
    assert_eq!(
        post_millions_to_cents(moved_day0_npv),
        dcf_fix["negative_controls[1].expected_npv_cents"]
            .parse::<i128>()
            .unwrap()
    );
    assert_ne!(moved_day0_npv, e020_npv);
}

#[test]
fn money_rs_exercises_b8_ranking_diagnostic_and_ref_104_guards() {
    let rank_fix = load_fixture_scalars("b8-terminal-vs-rail-diagnostic");
    let rate = r(1, 10);

    let term_flows: Vec<(u32, ExactRatio)> = [-8, 3, 3, 3, 3, 2]
        .into_iter()
        .enumerate()
        .map(|(y, v)| (y as u32, r(v, 1)))
        .collect();
    let rail_flows: Vec<(u32, ExactRatio)> = [-15, 0, 0, 6, 6, 6, 6, 4]
        .into_iter()
        .enumerate()
        .map(|(y, v)| (y as u32, r(v, 1)))
        .collect();
    let exp_flows: Vec<(u32, ExactRatio)> = [-12, 0, 5, 5, 5, 5, 2]
        .into_iter()
        .enumerate()
        .map(|(y, v)| (y as u32, r(v, 1)))
        .collect();

    let term_npv = npv_end_year(&term_flows, rate);
    let rail_npv = npv_end_year(&rail_flows, rate);
    let exp_npv = npv_end_year(&exp_flows, rate);

    assert_eq!(
        term_npv,
        parse_ratio(&rank_fix["options[0].expected_npv_exact_ratio"])
    );
    assert_eq!(post_millions_to_2dp_string(term_npv), "2.75");
    assert_eq!(
        rail_npv,
        parse_ratio(&rank_fix["options[1].expected_npv_exact_ratio"])
    );
    assert_eq!(post_millions_to_2dp_string(rail_npv), "2.77");
    assert_eq!(
        exp_npv,
        parse_ratio(&rank_fix["options[2].expected_npv_exact_ratio"])
    );
    assert_eq!(post_millions_to_2dp_string(exp_npv), "3.54");

    let term_eaa = eaa_exact(term_npv, rate, 5);
    let rail_eaa = eaa_exact(rail_npv, rate, 7);
    let exp_eaa = eaa_exact(exp_npv, rate, 6);
    assert_eq!(
        term_eaa,
        parse_ratio(&rank_fix["options[0].expected_eaa_exact_ratio"])
    );
    assert_eq!(
        rail_eaa,
        parse_ratio(&rank_fix["options[1].expected_eaa_exact_ratio"])
    );
    assert_eq!(
        exp_eaa,
        parse_ratio(&rank_fix["options[2].expected_eaa_exact_ratio"])
    );

    // Rank reversal: raw NPV favors rail_yard, EAA favors terminal by 27.5% exact.
    assert!(rail_npv > term_npv);
    assert!(term_eaa > rail_eaa);
    assert_eq!(
        rail_npv.checked_sub(term_npv).unwrap(),
        parse_ratio(&rank_fix["expected.rail_minus_terminal_raw_npv_exact_ratio"])
    );
    assert_eq!(
        term_eaa
            .checked_sub(rail_eaa)
            .unwrap()
            .checked_div(rail_eaa)
            .unwrap(),
        parse_ratio(&rank_fix["expected.terminal_eaa_lead_exact_ratio"])
    );

    // NPV / capex checks
    assert_eq!(
        term_npv.checked_div(r(8, 1)).unwrap(),
        parse_ratio(&rank_fix["options[0].expected_npv_over_capex_exact_ratio"])
    );
    assert_eq!(
        rail_npv.checked_div(r(15, 1)).unwrap(),
        parse_ratio(&rank_fix["options[1].expected_npv_over_capex_exact_ratio"])
    );
    assert_eq!(
        exp_npv.checked_div(r(12, 1)).unwrap(),
        parse_ratio(&rank_fix["options[2].expected_npv_over_capex_exact_ratio"])
    );

    // FQUARRY-REF-104 (exit 3) on zero denominator and ratio overflow in HEAD money.rs
    let err_zero = ExactRatio::new(10, 0).unwrap_err();
    assert_eq!(err_zero, MoneyError::ZeroDenominator);
    assert_eq!(err_zero.code(), FQUARRY_REF_104);
    assert_eq!(err_zero.exit_code(), FQUARRY_REF_104_EXIT);

    let err_overflow = pow_ratio(r(51, 50), 25).unwrap_err();
    assert_eq!(err_overflow, MoneyError::Overflow);
    assert_eq!(err_overflow.code(), FQUARRY_REF_104);
    assert_eq!(err_overflow.exit_code(), FQUARRY_REF_104_EXIT);
}
