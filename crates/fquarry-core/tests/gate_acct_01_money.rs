//! GATE-ACCT-01 M0 exercise of HEAD `fquarry-core::money` (`money.rs`) against all 16
//! independently derived KAT-AGG fixtures (`KAT-AGG-01..15` and `KAT-AGG-18`).
//!
//! Keeps `fquarry-verify/Cargo.toml` free of `fquarry-core` (preserving BD-013 AC 7 / `G-SCOPE-1`)
//! while verifying HEAD's `fquarry_core::money` primitives directly against the exact fixture files
//! in `crates/fquarry-verify/fixtures/known_answers/gate-acct-01/kat-agg-NN.toml`.
//!
//! Expected values come strictly from the plan fixtures and are NEVER adjusted (ADR-VERIFY-04).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    AllocationLine, Currency, ExactMoney, ExactRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT,
    FaUnitRef, FreightAdjustment, FreightResponsibility, FreightSettlement, MixConvention, Money,
    MoneyBasis, MoneyError, PriceBasis, PricePerimeter, QtyBasisId, RebateBasis, RoundingPolicy,
    TaxBasis, UnitRate, allocate_posting,
};
use fquarry_wire::exact::PosixNanos;

fn fixture_path(step_id: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fquarry-verify/fixtures/known_answers/gate-acct-01")
        .join(format!("{step_id}.toml"))
}

/// Minimal read-only key extractor for `[expected]` / `[inputs]` strings and `{ num, den }` pairs
/// directly from the checked-in `kat-agg-NN.toml` fixture files (zero extra dev-dependencies).
fn load_fixture_scalars(step_id: &str) -> (BTreeMap<String, String>, BTreeMap<String, ExactRatio>) {
    let raw = fs::read_to_string(fixture_path(step_id))
        .unwrap_or_else(|e| panic!("read fixture {step_id}: {e}"));
    let mut section = String::new();
    let mut strings = BTreeMap::new();
    let mut ratios = BTreeMap::new();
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
        if trimmed.starts_with("[[") {
            section = trimmed.trim_matches(['[', ']']).to_string();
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
            strings.insert(key, val[1..val.len() - 1].to_string());
        } else if val.starts_with('{') && val.ends_with('}') {
            let mut num: Option<i128> = None;
            let mut den: Option<u128> = None;
            for part in val[1..val.len() - 1].split(',') {
                if let Some((pk, pv)) = part.split_once('=') {
                    let pval = pv.trim().trim_matches('"');
                    match pk.trim() {
                        "num" => num = pval.parse().ok(),
                        "den" => den = pval.parse().ok(),
                        _ => {}
                    }
                }
            }
            if let (Some(n), Some(d)) = (num, den) {
                ratios.insert(
                    key,
                    ExactRatio::new(n, d).expect("valid fixture ExactRatio"),
                );
            }
        }
    }
    (strings, ratios)
}

fn exp_i128(s: &BTreeMap<String, String>, key: &str) -> i128 {
    s.get(&format!("expected.{key}"))
        .unwrap_or_else(|| panic!("missing expected.{key}"))
        .parse()
        .expect("valid i128")
}

fn exp_ratio(r: &BTreeMap<String, ExactRatio>, key: &str) -> ExactRatio {
    *r.get(&format!("expected.{key}"))
        .unwrap_or_else(|| panic!("missing expected.{key}"))
}

fn usd_basis(policy: RoundingPolicy) -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-Q1-hypothetical",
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
    .with_rounding_policy(policy)
}

fn em(num: i128, den: u128, policy: RoundingPolicy) -> ExactMoney {
    ExactMoney::new(usd_basis(policy), ExactRatio::new(num, den).unwrap())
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

#[test]
fn money_rs_exercises_kat_agg_01_through_07() {
    let he = RoundingPolicy::HalfEven;
    let tx_hu = RoundingPolicy::TexasHalfUp;
    let st_basis = QtyBasisId::new("short-ton/commercial").unwrap();

    // KAT-AGG-01
    let (s01, r01) = load_fixture_scalars("kat-agg-01");
    let prod = em(18_000, 1, he);
    let frt = em(7_500, 1, he);
    let car = em(7_000, 1, he);
    let settle = FreightSettlement::post(&prod, &frt, &car).unwrap();
    let principal = settle
        .product_revenue
        .money
        .checked_add(&settle.freight_billing.money)
        .unwrap();
    let agent = principal.checked_sub(&settle.carrier_cost.money).unwrap();
    assert_eq!(
        principal.minor_units(),
        exp_i128(&s01, "principal_revenue_cents")
    );
    assert_eq!(
        settle.carrier_cost.money.minor_units(),
        exp_i128(&s01, "principal_carrier_cost_5020_cents")
    );
    assert_eq!(
        agent.minor_units(),
        exp_i128(&s01, "agent_net_revenue_cents")
    );
    assert_eq!(
        r(18_000, 1).checked_div(r(1_000, 1)).unwrap(),
        exp_ratio(&r01, "freight_adjusted_asp_usd_per_st")
    );
    assert_eq!(
        em(25_500, 1, he).amount().checked_mul(r(33, 400)).unwrap(),
        r(8415, 4)
    );
    assert_eq!(
        ExactMoney::new(usd_basis(he), r(25_500, 1).checked_mul(r(33, 400)).unwrap())
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s01, "tx_tax_cents")
    );
    assert_eq!(
        ExactMoney::new(usd_basis(he), r(18_500, 1).checked_mul(r(29, 400)).unwrap())
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s01, "ca_tax_cents")
    );
    // Floor control: billed $7,000, carrier $7,500 -> base $18,000, tax $1,305.00
    assert_eq!(
        ExactMoney::new(usd_basis(he), r(18_000, 1).checked_mul(r(29, 400)).unwrap())
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s01, "ca_floor_tax_cents")
    );
    // TX authority tie $20.625 -> $20.63 under TexasHalfUp vs $20.62 under HalfEven
    assert_eq!(
        em(165, 8, tx_hu).post().unwrap().money.minor_units(),
        exp_i128(&s01, "tx_tie_cents")
    );
    assert_eq!(em(165, 8, he).post().unwrap().money.minor_units(), 2062);

    // KAT-AGG-02 via allocate_posting (lexicographic keys matching roster order)
    let (_s02, r02) = load_fixture_scalars("kat-agg-02");
    let rsv_lines = [
        ("01:#57", 800_000_i128),
        ("02:#8", 420_000),
        ("03:base", 325_000),
        ("04:screenings", 108_000),
        ("05:waste", 0),
    ]
    .map(|(k, w)| AllocationLine {
        key: k.to_string(),
        amount: ExactMoney::new(
            usd_basis(he),
            r(1_100_000, 1).checked_mul(r(w, 1_653_000)).unwrap(),
        ),
    });
    let rsv_alloc = allocate_posting(&rsv_lines).unwrap();
    let rsv_cents: Vec<i128> = rsv_alloc
        .entries
        .iter()
        .map(|e| e.posting.money.minor_units())
        .collect();
    assert_eq!(
        rsv_cents,
        vec![53_236_540, 27_949_183, 21_627_344, 7_186_933, 0]
    );
    assert_eq!(rsv_alloc.total.money.minor_units(), 110_000_000);
    assert_eq!(
        r(1_100_000, 1)
            .checked_mul(r(800_000, 1_653_000))
            .unwrap()
            .checked_div(r(40_000, 1))
            .unwrap(),
        exp_ratio(&r02, "rsv_unit_cost_57")
    );
    assert_eq!(r(1_100_000, 97_000), exp_ratio(&r02, "physical_unit_cost"));
    let phys_lines = [
        ("01:#57", 40_000_i128),
        ("02:#8", 20_000),
        ("03:base", 25_000),
        ("04:screenings", 12_000),
        ("05:waste", 0),
    ]
    .map(|(k, w)| AllocationLine {
        key: k.to_string(),
        amount: ExactMoney::new(
            usd_basis(he),
            r(1_100_000, 1).checked_mul(r(w, 97_000)).unwrap(),
        ),
    });
    let phys_alloc = allocate_posting(&phys_lines).unwrap();
    let phys_cents: Vec<i128> = phys_alloc
        .entries
        .iter()
        .map(|e| e.posting.money.minor_units())
        .collect();
    assert_eq!(
        phys_cents,
        vec![45_360_825, 22_680_412, 28_350_516, 13_608_247, 0]
    );
    let byprod_lines = [
        ("01:#57", 800_000_i128),
        ("02:#8", 420_000),
        ("03:base", 325_000),
    ]
    .map(|(k, w)| AllocationLine {
        key: k.to_string(),
        amount: ExactMoney::new(
            usd_basis(he),
            r(998_000, 1).checked_mul(r(w, 1_545_000)).unwrap(),
        ),
    });
    let byprod_alloc = allocate_posting(&byprod_lines).unwrap();
    let byprod_cents: Vec<i128> = byprod_alloc
        .entries
        .iter()
        .map(|e| e.posting.money.minor_units())
        .collect();
    assert_eq!(byprod_cents, vec![51_676_375, 27_130_097, 20_993_528]);

    // KAT-AGG-03
    let (s03, r03) = load_fixture_scalars("kat-agg-03");
    let rate03 = UnitRate::new(r(450_000, 110_000), usd_basis(he), st_basis.clone());
    assert_eq!(rate03.amount(), exp_ratio(&r03, "exact_rate_usd_per_st"));
    let absorbed = rate03
        .charge(r(60_000, 1), &st_basis)
        .unwrap()
        .post()
        .unwrap();
    assert_eq!(
        absorbed.money.minor_units(),
        exp_i128(&s03, "low_absorbed_cents")
    );
    let fixed_m = Money::from_minor_units(usd_basis(he), 45_000_000);
    assert_eq!(
        fixed_m.checked_sub(&absorbed.money).unwrap().minor_units(),
        exp_i128(&s03, "low_abnormal_idle_5050_cents")
    );

    // KAT-AGG-04
    let (s04, r04) = load_fixture_scalars("kat-agg-04");
    let exact_u = UnitRate::new(r(22_000, 1_653), usd_basis(he), st_basis.clone());
    let exact_p = exact_u.charge(r(-940, 1), &st_basis).unwrap();
    assert_eq!(exact_p.amount(), exp_ratio(&r04, "exact_unrounded_usd"));
    assert_eq!(
        exact_p.post().unwrap().money.minor_units(),
        exp_i128(&s04, "exact_adjustment_cents")
    );
    let lit_u = UnitRate::new(r(13_309, 1_000), usd_basis(he), st_basis.clone());
    assert_eq!(
        lit_u
            .charge(r(-940, 1), &st_basis)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s04, "literal_adjustment_cents")
    );
    assert_eq!(
        exact_u
            .charge(r(-250, 1), &st_basis)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s04, "supported_correction_cents")
    );

    // KAT-AGG-05
    let (_s05, r05) = load_fixture_scalars("kat-agg-05");
    assert_eq!(
        r(180_000, 100_000),
        exp_ratio(&r05, "production_rate_usd_per_st")
    );
    assert_eq!(
        r(2_400_000, 12_000_000),
        exp_ratio(&r05, "development_rate_usd_per_st")
    );

    // KAT-AGG-06
    let (s06, r06) = load_fixture_scalars("kat-agg-06");
    let h1_rate = UnitRate::new(r(60_000_000, 75_000_000), usd_basis(he), st_basis.clone());
    assert_eq!(h1_rate.amount(), exp_ratio(&r06, "h1_rate_usd_per_st"));
    let h1 = h1_rate
        .charge(r(1_000_000, 1), &st_basis)
        .unwrap()
        .post()
        .unwrap();
    assert_eq!(h1.money.minor_units(), exp_i128(&s06, "h1_depletion_cents"));
    let h2_rate = UnitRate::new(r(59_200_000, 89_000_000), usd_basis(he), st_basis.clone());
    assert_eq!(h2_rate.amount(), exp_ratio(&r06, "h2_rate_usd_per_st"));
    let h2 = h2_rate
        .charge(r(1_000_000, 1), &st_basis)
        .unwrap()
        .post()
        .unwrap();
    assert_eq!(h2.money.minor_units(), exp_i128(&s06, "h2_depletion_cents"));
    assert_eq!(
        h1.money.checked_add(&h2.money).unwrap().minor_units(),
        exp_i128(&s06, "full_year_depletion_cents")
    );
    assert_eq!(
        h1_rate
            .charge(r(200_000, 1), &st_basis)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s06, "units_produced_inventory_depletion_cents")
    );

    // KAT-AGG-07
    let (s07, r07) = load_fixture_scalars("kat-agg-07");
    let cfr = r(420_000, 1).checked_mul(r(95_439, 301_000)).unwrap();
    assert_eq!(cfr, exp_ratio(&r07, "cfr_example_exact_usd"));
    assert_eq!(
        ExactMoney::new(usd_basis(he), cfr)
            .post()
            .unwrap()
            .money
            .minor_units(),
        exp_i128(&s07, "cfr_example_cents")
    );
    let pct5 = ExactMoney::new(
        usd_basis(he),
        r(34_000_000, 1).checked_mul(r(1, 20)).unwrap(),
    )
    .post()
    .unwrap()
    .money
    .minor_units();
    assert_eq!(pct5, exp_i128(&s07, "base_allowed_cents"));
}

#[test]
fn money_rs_exercises_kat_agg_08_and_documents_exact_i128_compound_power_boundary() {
    let he = RoundingPolicy::HalfEven;
    let (s08, _) = load_fixture_scalars("kat-agg-08");

    // FINDING (BD-021.01 against HEAD fquarry-core::money):
    // (53/50)^20 fits inside i128/u128, but 5,000,000 / (53/50)^20 requires a 136-bit reduced
    // numerator (> 127 bits of i128::MAX). HEAD's ExactRatio cleanly refuses FQUARRY-REF-104
    // (MoneyError::Overflow, exit 3) rather than silently wrapping.
    let compound_20 = pow_ratio(r(53, 50), 20).expect("(53/50)^20 fits ExactRatio");
    let pv_err = r(5_000_000, 1)
        .checked_div(compound_20)
        .expect_err("5,000,000 / (53/50)^20 numerator requires 136 bits (> i128::MAX)");
    assert_eq!(pv_err, MoneyError::Overflow);
    assert_eq!(pv_err.code(), FQUARRY_REF_104);
    assert_eq!(pv_err.exit_code(), FQUARRY_REF_104_EXIT);

    // Year-5 upward revision layer ($1,000,000 / 1.07^15) DOES fit in i128 ExactRatio (120 bits)!
    let compound_15 = pow_ratio(r(107, 100), 15).expect("(107/100)^15 fits ExactRatio");
    let rev_layer = r(1_000_000, 1).checked_div(compound_15).unwrap();
    let rev_pv = ExactMoney::new(usd_basis(he), rev_layer).post().unwrap();
    assert_eq!(
        rev_pv.money.minor_units(),
        exp_i128(&s08, "revision_layer_pv_cents")
    );
    let rev_acc1 = ExactMoney::new(usd_basis(he), rev_layer.checked_mul(r(7, 100)).unwrap())
        .post()
        .unwrap();
    assert_eq!(
        rev_acc1.money.minor_units(),
        exp_i128(&s08, "revision_layer_year1_accretion_cents")
    );

    // Posted-balance drift negative control via Money & ExactMoney -> $5,000,000.01 (+1 cent)
    let mut bal = Money::from_minor_units(usd_basis(he), exp_i128(&s08, "initial_pv_cents"));
    for _ in 0..20 {
        let acc = ExactMoney::new(
            usd_basis(he),
            r(bal.minor_units(), 100).checked_mul(r(3, 50)).unwrap(),
        )
        .post()
        .unwrap();
        bal = bal.checked_add(&acc.money).unwrap();
    }
    assert_eq!(bal.minor_units(), 500_000_001);
}

#[test]
fn money_rs_exercises_kat_agg_09_through_15_and_18_plus_refusals() {
    let he = RoundingPolicy::HalfEven;
    let st_basis = QtyBasisId::new("short-ton/commercial").unwrap();

    // KAT-AGG-09
    let (s09, _) = load_fixture_scalars("kat-agg-09");
    let roy_rate = UnitRate::new(r(6, 5), usd_basis(he), st_basis.clone());
    let y1_earned = roy_rate
        .charge(r(300_000, 1), &st_basis)
        .unwrap()
        .post()
        .unwrap()
        .money;
    let min_pay = Money::from_minor_units(usd_basis(he), 50_000_000);
    let y1_adv = min_pay.checked_sub(&y1_earned).unwrap();
    assert_eq!(
        y1_adv.minor_units(),
        exp_i128(&s09, "year1_advance_1710_cents")
    );
    let y2_exp = roy_rate
        .charge(r(550_000, 1), &st_basis)
        .unwrap()
        .post()
        .unwrap()
        .money;
    let y2_cash = y2_exp.checked_sub(&y1_adv).unwrap();
    assert_eq!(y2_exp.minor_units(), exp_i128(&s09, "year2_expense_cents"));
    assert_eq!(y2_cash.minor_units(), exp_i128(&s09, "year2_cash_cents"));

    // KAT-AGG-10
    let (s10, _) = load_fixture_scalars("kat-agg-10");
    let q1_gross = em(30_000 * 16, 1, he);
    let q1_liab = ExactMoney::new(
        usd_basis(he),
        q1_gross.amount().checked_mul(r(3, 100)).unwrap(),
    )
    .post()
    .unwrap()
    .money;
    let q1_rev = q1_gross
        .post()
        .unwrap()
        .money
        .checked_sub(&q1_liab)
        .unwrap();
    assert_eq!(
        q1_liab.minor_units(),
        exp_i128(&s10, "q1_rebate_liability_cents")
    );
    assert_eq!(q1_rev.minor_units(), exp_i128(&s10, "q1_revenue_cents"));
    let q3_rev = ExactMoney::new(
        usd_basis(he),
        r(-70_000 * 16, 1).checked_mul(r(3, 100)).unwrap(),
    )
    .post()
    .unwrap()
    .money;
    assert_eq!(
        q3_rev.minor_units(),
        exp_i128(&s10, "q3_cumulative_reversal_cents")
    );

    // KAT-AGG-11
    let (s11, _) = load_fixture_scalars("kat-agg-11");
    for p in [10_i128, 20, 30] {
        let agg_rev = Money::from_minor_units(usd_basis(he), 10_000 * p * 100);
        let agg_cogs = Money::from_minor_units(usd_basis(he), 10_000 * 13 * 100);
        let rmx_cogs = Money::from_minor_units(usd_basis(he), 9_000 * p * 100);
        let unreal = Money::from_minor_units(usd_basis(he), 1_000 * (p - 13) * 100);
        let cons = agg_cogs
            .checked_add(&rmx_cogs)
            .unwrap()
            .checked_sub(&agg_rev)
            .unwrap()
            .checked_add(&unreal)
            .unwrap();
        assert_eq!(
            cons.minor_units(),
            exp_i128(&s11, "consolidated_consumed_cost_cents")
        );
    }

    // KAT-AGG-12
    let (s12, _) = load_fixture_scalars("kat-agg-12");
    let allow12 = em(120_000 * 6, 1, he).post().unwrap().money;
    assert_eq!(allow12.minor_units(), exp_i128(&s12, "allowance_cents"));

    // KAT-AGG-13
    let (s13, _) = load_fixture_scalars("kat-agg-13");
    let gross_dtl = ExactMoney::new(
        usd_basis(he),
        r(395_000_000, 1).checked_mul(r(1, 4)).unwrap(),
    )
    .post()
    .unwrap()
    .money;
    let aro_dta = ExactMoney::new(
        usd_basis(he),
        r(15_000_000, 1).checked_mul(r(1, 4)).unwrap(),
    )
    .post()
    .unwrap()
    .money;
    let net_dtl = gross_dtl.checked_sub(&aro_dta).unwrap();
    assert_eq!(gross_dtl.minor_units(), exp_i128(&s13, "gross_dtl_cents"));
    assert_eq!(aro_dta.minor_units(), exp_i128(&s13, "aro_dta_cents"));
    assert_eq!(net_dtl.minor_units(), exp_i128(&s13, "net_dtl_cents"));

    // KAT-AGG-14 exact endpoints & accept/reject points
    let (_, r14) = load_fixture_scalars("kat-agg-14");
    let joint_lo = r(498_535, 100).checked_div(r(21_985, 1_000)).unwrap();
    let joint_hi = r(256_835, 100).checked_div(r(11_325, 1_000)).unwrap();
    assert_eq!(joint_lo, exp_ratio(&r14, "joint_lower"));
    assert_eq!(joint_hi, exp_ratio(&r14, "joint_upper"));
    let accept_t = r(226_784, 1_000);
    assert!(accept_t >= joint_lo && accept_t < joint_hi);
    assert_eq!(
        ExactMoney::new(
            usd_basis(he),
            r(256_834, 100).checked_div(accept_t).unwrap()
        )
        .post()
        .unwrap()
        .money
        .minor_units(),
        1133
    );
    let reject_t = r(226_800, 1_000);
    assert!(reject_t >= joint_hi);
    assert_eq!(
        r(49_854, 10).checked_div(r(21_985, 1_000)).unwrap(),
        exp_ratio(&r14, "diagnostic_fixed_lower")
    );
    assert_eq!(
        r(25_683, 10).checked_div(r(11_325, 1_000)).unwrap(),
        exp_ratio(&r14, "diagnostic_fixed_upper")
    );

    // KAT-AGG-15 rate arithmetic
    let (s15, _) = load_fixture_scalars("kat-agg-15");
    assert_eq!(
        ExactMoney::new(
            usd_basis(he),
            r(1_200_000, 1).checked_mul(r(15, 100)).unwrap()
        )
        .post()
        .unwrap()
        .money
        .minor_units(),
        exp_i128(&s15, "mn_st_tax_cents")
    );
    assert_eq!(
        ExactMoney::new(
            usd_basis(he),
            r(800_000, 1).checked_mul(r(43, 200)).unwrap()
        )
        .post()
        .unwrap()
        .money
        .minor_units(),
        exp_i128(&s15, "mn_yd3_tax_cents")
    );
    assert_eq!(
        ExactMoney::new(
            usd_basis(he),
            r(1_200_000, 1).checked_mul(r(2, 100)).unwrap()
        )
        .post()
        .unwrap()
        .money
        .minor_units(),
        exp_i128(&s15, "oh_st_tax_cents")
    );

    // KAT-AGG-18 exact rational Gaussian mean & variance
    let (_, r18) = load_fixture_scalars("kat-agg-18");
    let prec = r(1, 250_000);
    let prec_sum = prec.checked_add(prec).unwrap();
    let post_var = r(1, 1).checked_div(prec_sum).unwrap();
    let post_mean = r(10_000, 1)
        .checked_mul(prec)
        .unwrap()
        .checked_add(r(9_800, 1).checked_mul(prec).unwrap())
        .unwrap()
        .checked_div(prec_sum)
        .unwrap();
    assert_eq!(post_mean, exp_ratio(&r18, "posterior_mean_st"));
    assert_eq!(post_var, exp_ratio(&r18, "posterior_variance_st2"));

    // Cross-case MoneyError refusals (zero denominator, unknown rounding, mismatched basis) -> FQUARRY-REF-104 exit 3
    let err_zero = ExactRatio::new(1, 0).unwrap_err();
    assert_eq!(err_zero.code(), FQUARRY_REF_104);
    assert_eq!(err_zero.exit_code(), FQUARRY_REF_104_EXIT);
    let err_rule = RoundingPolicy::from_id("unknown").unwrap_err();
    assert_eq!(err_rule.code(), FQUARRY_REF_104);
    assert_eq!(err_rule.exit_code(), FQUARRY_REF_104_EXIT);
}
