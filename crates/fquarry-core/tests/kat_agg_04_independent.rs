//! Independent verification of origin's `fquarry-core::money` (BD-005 / `acbefd8`).
//!
//! Ports HazyMountain's independently derived `python3 -I fractions.Fraction`
//! KAT-AGG-04 fixtures (`b3sum`: `e61990c112f64ad073d6b7a9626bbb7df3e332331ac7d70df03fd781fccfd86d`),
//! rounding tie known answers, boundary/wire controls, negative controls, and
//! arbitrary-precision `RefBigRat` property & adversarial allocation suites
//! against origin's `fquarry_core::money` API without editing `money.rs` or
//! altering any expected value (ADR-VERIFY-04).

use std::cmp::Ordering;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    AllocatedPosting, AllocationLine, Currency, ExactMoney, ExactRatio, FQUARRY_REF_104,
    FQUARRY_REF_104_EXIT, FaUnitRef, FreightAdjustment, FreightResponsibility, FreightSettlement,
    MixConvention, Money, MoneyBasis, MoneyError, PriceBasis, PricePerimeter, QtyBasisId,
    RebateBasis, RoundingPolicy, TaxBasis, UnitRate, allocate_posting,
};
use fquarry_wire::FQUARRY_REF_491;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{PosixNanos, gcd_u128};
use proptest::prelude::*;
use serde_json::Value;

/// Expected BLAKE3-256 of the unmodified `python3 -I fractions.Fraction` fixture JSON.
const EXPECTED_FIXTURE_B3SUM: &str =
    "e61990c112f64ad073d6b7a9626bbb7df3e332331ac7d70df03fd781fccfd86d";

/// Exact byte-for-byte contents of `kat_agg_04_fixtures.json.moved-original`.
const FIXTURES_JSON: &str = r#"{
  "derivation_tool": "python3 -I fractions.Fraction (independent of fquarry-core)",
  "kat_agg_04": {
    "survey_st": {
      "num": "49560",
      "den": "1"
    },
    "book_close_st": {
      "num": "50500",
      "den": "1"
    },
    "delta_st": {
      "num": "-940",
      "den": "1"
    },
    "exact_rate_usd_per_st": {
      "num": "22000",
      "den": "1653"
    },
    "exact_unrounded_usd": {
      "num": "-20680000",
      "den": "1653"
    },
    "exact_minor_units_half_even": "-1251059",
    "exact_minor_units_half_up": "-1251059",
    "exact_residual_usd": {
      "num": "527",
      "den": "165300"
    },
    "truncation_negative_control_minor_units": "-1251058",
    "literal_rate_usd_per_st": {
      "num": "13309",
      "den": "1000"
    },
    "literal_unrounded_usd": {
      "num": "-625523",
      "den": "50"
    },
    "literal_minor_units": "-1251046",
    "literal_residual_usd": {
      "num": "0",
      "den": "1"
    },
    "early_rounding_gap_minor_units": "-13"
  },
  "rounding_known_answers": [
    {
      "name": "pos_20_625_tx_tie",
      "exact_usd": {
        "num": "165",
        "den": "8"
      },
      "half_even_minor": "2062",
      "half_even_residual": {
        "num": "1",
        "den": "200"
      },
      "half_up_minor": "2063",
      "half_up_residual": {
        "num": "-1",
        "den": "200"
      },
      "truncate_zero_minor": "2062"
    },
    {
      "name": "pos_20_635_even_tie",
      "exact_usd": {
        "num": "4127",
        "den": "200"
      },
      "half_even_minor": "2064",
      "half_even_residual": {
        "num": "-1",
        "den": "200"
      },
      "half_up_minor": "2064",
      "half_up_residual": {
        "num": "-1",
        "den": "200"
      },
      "truncate_zero_minor": "2063"
    },
    {
      "name": "neg_20_625_tie",
      "exact_usd": {
        "num": "-165",
        "den": "8"
      },
      "half_even_minor": "-2062",
      "half_even_residual": {
        "num": "-1",
        "den": "200"
      },
      "half_up_minor": "-2063",
      "half_up_residual": {
        "num": "1",
        "den": "200"
      },
      "truncate_zero_minor": "-2062"
    },
    {
      "name": "neg_20_635_tie",
      "exact_usd": {
        "num": "-4127",
        "den": "200"
      },
      "half_even_minor": "-2064",
      "half_even_residual": {
        "num": "1",
        "den": "200"
      },
      "half_up_minor": "-2064",
      "half_up_residual": {
        "num": "1",
        "den": "200"
      },
      "truncate_zero_minor": "-2063"
    },
    {
      "name": "kat_agg_04_exact",
      "exact_usd": {
        "num": "-20680000",
        "den": "1653"
      },
      "half_even_minor": "-1251059",
      "half_even_residual": {
        "num": "527",
        "den": "165300"
      },
      "half_up_minor": "-1251059",
      "half_up_residual": {
        "num": "527",
        "den": "165300"
      },
      "truncate_zero_minor": "-1251058"
    }
  ],
  "exact_ratio_boundaries": [
    {
      "name": "i128_min_over_1",
      "input_num": "-170141183460469231731687303715884105728",
      "input_den": "1",
      "expected": {
        "num": "-170141183460469231731687303715884105728",
        "den": "1"
      }
    },
    {
      "name": "i128_min_over_2",
      "input_num": "-170141183460469231731687303715884105728",
      "input_den": "2",
      "expected": {
        "num": "-85070591730234615865843651857942052864",
        "den": "1"
      }
    },
    {
      "name": "i128_min_over_2_pow_127",
      "input_num": "-170141183460469231731687303715884105728",
      "input_den": "170141183460469231731687303715884105728",
      "expected": {
        "num": "-1",
        "den": "1"
      }
    },
    {
      "name": "i128_max_over_1",
      "input_num": "170141183460469231731687303715884105727",
      "input_den": "1",
      "expected": {
        "num": "170141183460469231731687303715884105727",
        "den": "1"
      }
    },
    {
      "name": "one_over_u128_max",
      "input_num": "1",
      "input_den": "340282366920938463463374607431768211455",
      "expected": {
        "num": "1",
        "den": "340282366920938463463374607431768211455"
      }
    },
    {
      "name": "zero_over_u128_max",
      "input_num": "0",
      "input_den": "340282366920938463463374607431768211455",
      "expected": {
        "num": "0",
        "den": "1"
      }
    },
    {
      "name": "zero_over_42",
      "input_num": "0",
      "input_den": "42",
      "expected": {
        "num": "0",
        "den": "1"
      }
    }
  ],
  "arithmetic_reference": [
    {
      "name": "add_cross_den",
      "op": "add",
      "lhs": {
        "num": "22000",
        "den": "1653"
      },
      "rhs": {
        "num": "-13309",
        "den": "1000"
      },
      "expected": {
        "num": "223",
        "den": "1653000"
      }
    },
    {
      "name": "sub_signed",
      "op": "sub",
      "lhs": {
        "num": "-165",
        "den": "8"
      },
      "rhs": {
        "num": "4127",
        "den": "200"
      },
      "expected": {
        "num": "-2063",
        "den": "50"
      }
    },
    {
      "name": "mul_kat_agg_04",
      "op": "mul",
      "lhs": {
        "num": "22000",
        "den": "1653"
      },
      "rhs": {
        "num": "-940",
        "den": "1"
      },
      "expected": {
        "num": "-20680000",
        "den": "1653"
      }
    },
    {
      "name": "div_u128_max_cancel",
      "op": "div",
      "lhs": {
        "num": "1",
        "den": "340282366920938463463374607431768211455"
      },
      "rhs": {
        "num": "1",
        "den": "340282366920938463463374607431768211455"
      },
      "expected": {
        "num": "1",
        "den": "1"
      }
    },
    {
      "name": "add_i128_extremes_half",
      "op": "add",
      "lhs": {
        "num": "-85070591730234615865843651857942052864",
        "den": "1"
      },
      "rhs": {
        "num": "170141183460469231731687303715884105727",
        "den": "2"
      },
      "expected": {
        "num": "-1",
        "den": "2"
      }
    },
    {
      "name": "div_negative",
      "op": "div",
      "lhs": {
        "num": "-355",
        "den": "113"
      },
      "rhs": {
        "num": "-71",
        "den": "226"
      },
      "expected": {
        "num": "10",
        "den": "1"
      }
    }
  ]
}
"#;

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn load_fixture_root() -> Value {
    serde_json::from_str(FIXTURES_JSON).expect("parse embedded kat_agg_04_fixtures.json")
}

fn parse_ratio(val: &Value) -> ExactRatio {
    let num: i128 = val["num"].as_str().unwrap().parse().unwrap();
    let den: u128 = val["den"].as_str().unwrap().parse().unwrap();
    ExactRatio::new(num, den).expect("valid fixture ratio")
}

fn default_price_basis() -> PriceBasis {
    PriceBasis {
        freight: FreightResponsibility::FobPlant,
        freight_adjustment: FreightAdjustment::FreightSeparated,
        perimeter: PricePerimeter::Reported,
        mix: MixConvention::Observed,
        rebates: RebateBasis::Net,
        tax: TaxBasis::Exclusive,
    }
}

fn usd_basis(policy: RoundingPolicy) -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("USD:cent", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-Q4",
        default_price_basis(),
    )
    .expect("valid USD MoneyBasis")
    .with_rounding_policy(policy)
}

/// Intentional truncating-toward-zero negative control (MUST fail KAT-AGG-04).
fn truncate_toward_zero_minor(exact: ExactRatio, scale: i128) -> i128 {
    let scaled_num = exact.num() * scale;
    scaled_num / (exact.den() as i128)
}

// ---------------------------------------------------------------------------
// 1. Cryptographic fixture integrity check
// ---------------------------------------------------------------------------

#[test]
fn independent_fixture_digest_matches_python_derivation() {
    let actual = blake3::hash(FIXTURES_JSON.as_bytes()).to_hex().to_string();
    assert_eq!(
        actual, EXPECTED_FIXTURE_B3SUM,
        "embedded fixture bytes must match kat_agg_04_fixtures.json.moved-original identically"
    );
}

// ---------------------------------------------------------------------------
// 2. KAT-AGG-04 exact chain (-$12,510.59) vs literal chain (-$12,510.46)
// ---------------------------------------------------------------------------

#[test]
fn independent_kat_agg_04_exact_and_literal_chains() {
    let root = load_fixture_root();
    let k = &root["kat_agg_04"];

    let survey_st = parse_ratio(&k["survey_st"]);
    let book_st = parse_ratio(&k["book_close_st"]);
    let delta_st = survey_st.checked_sub(book_st).unwrap();
    assert_eq!(delta_st, parse_ratio(&k["delta_st"]));
    assert_eq!(delta_st, ExactRatio::from_integer(-940));

    let basis_he = usd_basis(RoundingPolicy::HalfEven);
    let basis_hu = usd_basis(RoundingPolicy::TexasHalfUp);
    assert_eq!(basis_he.rounding_policy(), RoundingPolicy::default());

    let qty_basis = QtyBasisId::new("short_ton:oven_dry").unwrap();

    // Exact chain: 22000/1653 USD/st * (-940 st) = -20,680,000/1653 USD -> -1,251,059 minor units
    let exact_rate_he = UnitRate::new(
        parse_ratio(&k["exact_rate_usd_per_st"]),
        basis_he.clone(),
        qty_basis.clone(),
    );
    let exact_product_he = exact_rate_he.charge(delta_st, &qty_basis).unwrap();
    assert_eq!(
        exact_product_he.amount(),
        parse_ratio(&k["exact_unrounded_usd"])
    );

    let posted_he = exact_product_he.post().unwrap();
    let expected_exact_minor: i128 = k["exact_minor_units_half_even"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(posted_he.money.minor_units(), -1_251_059);
    assert_eq!(posted_he.money.minor_units(), expected_exact_minor);
    assert_eq!(
        posted_he.residual_major,
        parse_ratio(&k["exact_residual_usd"])
    );

    // Conservation check: posted_major + residual == exact_amount identically
    let posted_major = ExactRatio::new(posted_he.money.minor_units(), 100).unwrap();
    assert_eq!(
        posted_major.checked_add(posted_he.residual_major).unwrap(),
        exact_product_he.amount()
    );

    // Half-up mode produces identical -1,251,059 on KAT-AGG-04 because -12,510.5868... is not a tie
    let exact_rate_hu = UnitRate::new(
        parse_ratio(&k["exact_rate_usd_per_st"]),
        basis_hu,
        qty_basis.clone(),
    );
    let posted_hu = exact_rate_hu
        .charge(delta_st, &qty_basis)
        .unwrap()
        .post()
        .unwrap();
    assert_eq!(posted_hu.money.minor_units(), -1_251_059);
    assert_eq!(
        posted_hu.money.minor_units(),
        k["exact_minor_units_half_up"]
            .as_str()
            .unwrap()
            .parse::<i128>()
            .unwrap()
    );
    assert_eq!(
        posted_hu.residual_major,
        parse_ratio(&k["exact_residual_usd"])
    );

    // Negative control: truncating rounder gives -1,251,058 (-$12,510.58) and fails KAT-AGG-04
    let trunc_minor = truncate_toward_zero_minor(exact_product_he.amount(), 100);
    assert_eq!(trunc_minor, -1_251_058);
    assert_eq!(
        trunc_minor,
        k["truncation_negative_control_minor_units"]
            .as_str()
            .unwrap()
            .parse::<i128>()
            .unwrap()
    );
    assert_ne!(trunc_minor, posted_he.money.minor_units());

    // Literal chain: 13.309 USD/st * (-940 st) = -12,510.46 USD -> -1,251,046 minor units
    let literal_rate = UnitRate::new(
        parse_ratio(&k["literal_rate_usd_per_st"]),
        basis_he,
        qty_basis.clone(),
    );
    let literal_product = literal_rate.charge(delta_st, &qty_basis).unwrap();
    assert_eq!(
        literal_product.amount(),
        parse_ratio(&k["literal_unrounded_usd"])
    );
    let posted_lit = literal_product.post().unwrap();
    assert_eq!(posted_lit.money.minor_units(), -1_251_046);
    assert_eq!(posted_lit.residual_major, ExactRatio::from_integer(0));

    // Early-rounding gap is -$0.13 (-13 minor units)
    let gap = posted_he.money.checked_sub(&posted_lit.money).unwrap();
    assert_eq!(gap.minor_units(), -13);
    assert_eq!(
        gap.minor_units(),
        k["early_rounding_gap_minor_units"]
            .as_str()
            .unwrap()
            .parse::<i128>()
            .unwrap()
    );
}

// ---------------------------------------------------------------------------
// 3. Rounding tie known answers (ADR-CORE-02 default half-even & TX half-up)
// ---------------------------------------------------------------------------

#[test]
fn independent_rounding_known_answers_and_unregistered_policy_refusal() {
    let root = load_fixture_root();
    let cases = root["rounding_known_answers"].as_array().unwrap();
    assert_eq!(cases.len(), 5);

    let b_he = usd_basis(RoundingPolicy::default());
    let b_hu = usd_basis(RoundingPolicy::TexasHalfUp);

    for case in cases {
        let name = case["name"].as_str().unwrap();
        let exact = parse_ratio(&case["exact_usd"]);
        let exp_he: i128 = case["half_even_minor"].as_str().unwrap().parse().unwrap();
        let exp_hu: i128 = case["half_up_minor"].as_str().unwrap().parse().unwrap();

        let p_he = ExactMoney::new(b_he.clone(), exact).post().unwrap();
        assert_eq!(
            p_he.money.minor_units(),
            exp_he,
            "half-even mismatch on `{name}`"
        );
        assert_eq!(
            p_he.residual_major,
            parse_ratio(&case["half_even_residual"]),
            "half-even residual mismatch on `{name}`"
        );

        let p_hu = ExactMoney::new(b_hu.clone(), exact).post().unwrap();
        assert_eq!(
            p_hu.money.minor_units(),
            exp_hu,
            "half-up mismatch on `{name}`"
        );
        assert_eq!(
            p_hu.residual_major,
            parse_ratio(&case["half_up_residual"]),
            "half-up residual mismatch on `{name}`"
        );
    }

    // Unregistered rounding mode refuses FQUARRY-REF-104 (exit 3)
    let err = RoundingPolicy::from_id("truncate_toward_zero").unwrap_err();
    assert_eq!(err, MoneyError::UnknownRoundingPolicy);
    assert_eq!(err.code(), FQUARRY_REF_104);
    assert_eq!(err.exit_code(), FQUARRY_REF_104_EXIT);
    assert!(serde_json::from_str::<RoundingPolicy>("\"Truncate\"").is_err());
}

// ---------------------------------------------------------------------------
// 4. ExactRatio boundaries, independent Python arithmetic refs & wire codec
// ---------------------------------------------------------------------------

#[test]
fn independent_exact_ratio_boundaries_arithmetic_reference_and_wire_codec() {
    let root = load_fixture_root();

    // Boundary fixtures (i128::MIN, 1/u128::MAX, 0/den -> 0/1)
    for case in root["exact_ratio_boundaries"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let in_num: i128 = case["input_num"].as_str().unwrap().parse().unwrap();
        let in_den: u128 = case["input_den"].as_str().unwrap().parse().unwrap();
        let expected = parse_ratio(&case["expected"]);

        let got = ExactRatio::new(in_num, in_den).expect("boundary ratio valid");
        assert_eq!(got, expected, "boundary mismatch on `{name}`");

        // Round-trip through BD-003 canonical decimal-string JCS wire codec
        let jcs = to_jcs_bytes(&got, budget()).unwrap();
        let (decoded, _): (ExactRatio, _) = from_strict_json(&jcs, budget()).unwrap();
        assert_eq!(decoded, got, "wire round-trip mismatch on `{name}`");
    }

    // Wire decoder rejects non-canonical wire spelling with FQUARRY-REF-491 (exit 8)
    let wire_err =
        from_strict_json::<ExactRatio>(br#"{"num":"2","den":"4"}"#, budget()).unwrap_err();
    assert_eq!(wire_err.code, FQUARRY_REF_491);
    assert_eq!(wire_err.exit_code, 8);

    // Independent python3 -I fractions arithmetic reference cases
    for case in root["arithmetic_reference"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let op = case["op"].as_str().unwrap();
        let lhs = parse_ratio(&case["lhs"]);
        let rhs = parse_ratio(&case["rhs"]);
        let expected = parse_ratio(&case["expected"]);
        let got = match op {
            "add" => lhs.checked_add(rhs).unwrap(),
            "sub" => lhs.checked_sub(rhs).unwrap(),
            "mul" => lhs.checked_mul(rhs).unwrap(),
            "div" => lhs.checked_div(rhs).unwrap(),
            other => panic!("unexpected op `{other}`"),
        };
        assert_eq!(got, expected, "arithmetic mismatch on `{name}`");
    }

    // Negating i128::MIN refuses FQUARRY-REF-104 (never wraps)
    let neg_min_err = ExactRatio::new(i128::MIN, 1)
        .unwrap()
        .checked_neg()
        .unwrap_err();
    assert_eq!(neg_min_err.code(), FQUARRY_REF_104);
    assert_eq!(neg_min_err.exit_code(), 3);
}

// ---------------------------------------------------------------------------
// 5. Negative controls (FQUARRY-REF-104 exit 3), freight settlement & no-float
// ---------------------------------------------------------------------------

#[test]
fn independent_negative_controls_freight_settlement_and_no_float_check() {
    // Zero denominator & division by zero -> FQUARRY-REF-104 (exit 3)
    let err_zero = ExactRatio::new(1, 0).unwrap_err();
    assert_eq!(err_zero.code(), FQUARRY_REF_104);
    assert_eq!(err_zero.exit_code(), 3);

    let err_div_zero = ExactRatio::from_integer(1)
        .checked_div(ExactRatio::from_integer(0))
        .unwrap_err();
    assert_eq!(err_div_zero.code(), FQUARRY_REF_104);
    assert_eq!(err_div_zero.exit_code(), 3);

    // Overflowing sum & product -> FQUARRY-REF-104 (exit 3)
    let err_add = ExactRatio::from_integer(i128::MAX)
        .checked_add(ExactRatio::from_integer(1))
        .unwrap_err();
    assert_eq!(err_add.code(), FQUARRY_REF_104);
    assert_eq!(err_add.exit_code(), 3);

    let err_mul = ExactRatio::from_integer(i128::MAX)
        .checked_mul(ExactRatio::from_integer(2))
        .unwrap_err();
    assert_eq!(err_mul.code(), FQUARRY_REF_104);
    assert_eq!(err_mul.exit_code(), 3);

    // Differing currency, FA unit, period -> FQUARRY-REF-104 (exit 3)
    let usd_q4 = usd_basis(RoundingPolicy::HalfEven);
    let eur_q4 = MoneyBasis::new(
        FaUnitRef::new("EUR:cent", "v1").unwrap(),
        Currency::new("EUR").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-Q4",
        default_price_basis(),
    )
    .unwrap();
    let usd_q3 = MoneyBasis::new(
        FaUnitRef::new("USD:cent", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_790_726_400_000_000_000),
        "2026-Q3",
        default_price_basis(),
    )
    .unwrap();

    let m_usd = ExactMoney::new(usd_q4.clone(), ExactRatio::from_integer(100));
    let m_eur = ExactMoney::new(eur_q4.clone(), ExactRatio::from_integer(100));
    let m_q3 = ExactMoney::new(usd_q3, ExactRatio::from_integer(50));

    let err_curr = m_usd.checked_add(&m_eur).unwrap_err();
    assert_eq!(err_curr.code(), FQUARRY_REF_104);
    assert_eq!(err_curr.exit_code(), 3);

    let err_period = m_usd.checked_add(&m_q3).unwrap_err();
    assert_eq!(err_period.code(), FQUARRY_REF_104);
    assert_eq!(err_period.exit_code(), 3);

    // Money minor-unit overflow and differing-currency refusal -> FQUARRY-REF-104 (exit 3)
    let money_max = Money::from_minor_units(usd_q4.clone(), i128::MAX);
    let money_one = Money::from_minor_units(usd_q4.clone(), 1);
    let money_eur = Money::from_minor_units(eur_q4, 1);
    let err_money_ovf = money_max.checked_add(&money_one).unwrap_err();
    assert_eq!(err_money_ovf.code(), FQUARRY_REF_104);
    assert_eq!(err_money_ovf.exit_code(), 3);
    let err_money_unit = money_one.checked_add(&money_eur).unwrap_err();
    assert_eq!(err_money_unit.code(), FQUARRY_REF_104);
    assert_eq!(err_money_unit.exit_code(), 3);
    let money_jcs = to_jcs_bytes(&money_one, budget()).unwrap();
    let (money_rt, _): (Money, _) = from_strict_json(&money_jcs, budget()).unwrap();
    assert_eq!(money_rt, money_one);

    // FreightSettlement keeps product revenue, freight billing, and carrier cost separate
    let rev = ExactMoney::new(usd_q4.clone(), ExactRatio::from_integer(1_500));
    let frt = ExactMoney::new(usd_q4.clone(), ExactRatio::from_integer(425));
    let car = ExactMoney::new(usd_q4.clone(), ExactRatio::from_integer(380));
    let settlement = FreightSettlement::post(&rev, &frt, &car).unwrap();
    assert_eq!(settlement.product_revenue.money.minor_units(), 150_000);
    assert_eq!(settlement.freight_billing.money.minor_units(), 42_500);
    assert_eq!(settlement.carrier_cost.money.minor_units(), 38_000);

    // Single-round allocation check: 3 legs of $0.004 ($1/250 each) round individually to 0,
    // while exact sum is $0.012 -> rounds ONCE to 1 cent allocated to leg-00.
    let tiny = ExactRatio::new(1, 250).unwrap();
    let lines: Vec<AllocationLine> = (0..3)
        .map(|i| AllocationLine {
            key: format!("leg-{i:02}"),
            amount: ExactMoney::new(usd_q4.clone(), tiny),
        })
        .collect();
    let alloc = allocate_posting(&lines).unwrap();
    assert_eq!(alloc.total.money.minor_units(), 1);
    let alloc_sum: i128 = alloc
        .entries
        .iter()
        .map(|e| e.posting.money.minor_units())
        .sum();
    assert_eq!(alloc_sum, 1);
    assert_eq!(alloc.entries[0].posting.money.minor_units(), 1);
    assert_eq!(alloc.entries[1].posting.money.minor_units(), 0);
    assert_eq!(alloc.entries[2].posting.money.minor_units(), 0);

    // Static check: zero f32/f64 tokens outside comments in crates/fquarry-core/src/money.rs
    let money_src = fs::read_to_string(crate_root().join("src/money.rs")).unwrap();
    let code_only: String = money_src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !code_only.contains("f64") && !code_only.contains("f32"),
        "origin money.rs must never use floating-point f32/f64 types (INV-CORE-2)"
    );
}

// ---------------------------------------------------------------------------
// 6. Independent arbitrary-precision reference (`BigUint` / `RefBigRat`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct BigUint {
    limbs: Vec<u32>, // little-endian, no trailing zero limbs
}

impl BigUint {
    fn from_u128(mut v: u128) -> Self {
        let mut limbs = Vec::new();
        while v > 0 {
            limbs.push(v as u32);
            v >>= 32;
        }
        Self { limbs }
    }

    fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    fn cmp_val(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => {
                for idx in (0..self.limbs.len()).rev() {
                    match self.limbs[idx].cmp(&other.limbs[idx]) {
                        Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
                Ordering::Equal
            }
            ord => ord,
        }
    }

    fn add(&self, other: &Self) -> Self {
        let n = self.limbs.len().max(other.limbs.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let a = u64::from(*self.limbs.get(i).unwrap_or(&0));
            let b = u64::from(*other.limbs.get(i).unwrap_or(&0));
            let s = a + b + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry > 0 {
            out.push(carry as u32);
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    /// Requires `self >= other`.
    fn sub_ge(&self, other: &Self) -> Self {
        let mut out = Vec::with_capacity(self.limbs.len());
        let mut borrow = 0i64;
        for (i, &limb_a) in self.limbs.iter().enumerate() {
            let a = i64::from(limb_a);
            let b = i64::from(*other.limbs.get(i).unwrap_or(&0)) + borrow;
            if a >= b {
                out.push((a - b) as u32);
                borrow = 0;
            } else {
                out.push(((1i64 << 32) + a - b) as u32);
                borrow = 1;
            }
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self { limbs: Vec::new() };
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let p = u64::from(a) * u64::from(b) + u64::from(out[i + j]) + carry;
                out[i + j] = p as u32;
                carry = p >> 32;
            }
            out[i + other.limbs.len()] = carry as u32;
        }
        let mut res = Self { limbs: out };
        res.trim();
        res
    }

    fn bit_len(&self) -> usize {
        let Some(&top) = self.limbs.last() else {
            return 0;
        };
        (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize)
    }

    fn get_bit(&self, bit: usize) -> bool {
        let limb = bit / 32;
        let shift = bit % 32;
        self.limbs
            .get(limb)
            .is_some_and(|&w| ((w >> shift) & 1) == 1)
    }

    fn set_bit(&mut self, bit: usize) {
        let limb = bit / 32;
        if self.limbs.len() <= limb {
            self.limbs.resize(limb + 1, 0);
        }
        self.limbs[limb] |= 1u32 << (bit % 32);
    }

    fn shl1_with_bit(&mut self, in_bit: bool) {
        let mut carry = u32::from(in_bit);
        for w in &mut self.limbs {
            let next_carry = *w >> 31;
            *w = (*w << 1) | carry;
            carry = next_carry;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    fn div_rem(&self, d: &Self) -> (Self, Self) {
        assert!(!d.is_zero());
        let mut q = Self { limbs: Vec::new() };
        let mut r = Self { limbs: Vec::new() };
        for bit in (0..self.bit_len()).rev() {
            r.shl1_with_bit(self.get_bit(bit));
            if r.cmp_val(d) != Ordering::Less {
                r = r.sub_ge(d);
                q.set_bit(bit);
            }
        }
        q.trim();
        r.trim();
        (q, r)
    }

    fn gcd(mut a: Self, mut b: Self) -> Self {
        while !b.is_zero() {
            let (_, r) = a.div_rem(&b);
            a = b;
            b = r;
        }
        a
    }

    fn to_u128(&self) -> Option<u128> {
        if self.limbs.len() > 4 {
            return None;
        }
        let mut v = 0u128;
        for (i, &w) in self.limbs.iter().enumerate() {
            v |= u128::from(w) << (32 * i);
        }
        Some(v)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RefBigRat {
    neg: bool,
    num: BigUint,
    den: BigUint,
}

impl RefBigRat {
    fn from_exact(r: ExactRatio) -> Self {
        Self {
            neg: r.num() < 0,
            num: BigUint::from_u128(r.num().unsigned_abs()),
            den: BigUint::from_u128(r.den()),
        }
    }

    fn reduce(neg: bool, num: BigUint, den: BigUint) -> Self {
        if num.is_zero() {
            return Self {
                neg: false,
                num: BigUint::from_u128(0),
                den: BigUint::from_u128(1),
            };
        }
        let g = BigUint::gcd(num.clone(), den.clone());
        let (rn, _) = num.div_rem(&g);
        let (rd, _) = den.div_rem(&g);
        Self {
            neg,
            num: rn,
            den: rd,
        }
    }

    fn add(&self, other: &Self) -> Self {
        let t1 = self.num.mul(&other.den);
        let t2 = other.num.mul(&self.den);
        let den = self.den.mul(&other.den);
        if self.neg == other.neg {
            Self::reduce(self.neg, t1.add(&t2), den)
        } else {
            match t1.cmp_val(&t2) {
                Ordering::Equal => {
                    Self::reduce(false, BigUint::from_u128(0), BigUint::from_u128(1))
                }
                Ordering::Greater => Self::reduce(self.neg, t1.sub_ge(&t2), den),
                Ordering::Less => Self::reduce(other.neg, t2.sub_ge(&t1), den),
            }
        }
    }

    fn sub(&self, other: &Self) -> Self {
        let neg_other = Self {
            neg: !other.num.is_zero() && !other.neg,
            num: other.num.clone(),
            den: other.den.clone(),
        };
        self.add(&neg_other)
    }

    fn mul(&self, other: &Self) -> Self {
        Self::reduce(
            self.neg ^ other.neg,
            self.num.mul(&other.num),
            self.den.mul(&other.den),
        )
    }

    fn div(&self, other: &Self) -> Option<Self> {
        if other.num.is_zero() {
            return None;
        }
        Some(Self::reduce(
            self.neg ^ other.neg,
            self.num.mul(&other.den),
            self.den.mul(&other.num),
        ))
    }

    fn to_exact(&self) -> Option<ExactRatio> {
        let den = self.den.to_u128()?;
        let mag = self.num.to_u128()?;
        let num = signed_from_mag_opt(self.neg, mag)?;
        ExactRatio::new(num, den).ok()
    }

    /// Independent exact rounding of `self * scale` to `i128` minor units.
    fn round_to_minor_units(&self, scale: u128, half_up: bool) -> Option<i128> {
        if self.num.is_zero() {
            return Some(0);
        }
        let scaled_num = self.num.mul(&BigUint::from_u128(scale));
        let (mut q, rem) = scaled_num.div_rem(&self.den);
        if !rem.is_zero() {
            let d_minus_rem = self.den.sub_ge(&rem);
            let round_away = match rem.cmp_val(&d_minus_rem) {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => half_up || (q.limbs.first().copied().unwrap_or(0) & 1) == 1,
            };
            if round_away {
                q = q.add(&BigUint::from_u128(1));
            }
        }
        let q_mag = q.to_u128()?;
        signed_from_mag_opt(self.neg, q_mag)
    }
}

fn signed_from_mag_opt(neg: bool, mag: u128) -> Option<i128> {
    if mag == 0 {
        Some(0)
    } else if neg {
        if mag == i128::MIN.unsigned_abs() {
            Some(i128::MIN)
        } else if mag < i128::MIN.unsigned_abs() {
            Some(-(mag as i128))
        } else {
            None
        }
    } else if mag <= i128::MAX as u128 {
        Some(mag as i128)
    } else {
        None
    }
}

fn arb_weighted_i128() -> impl Strategy<Value = i128> {
    prop_oneof![
        3 => Just(0i128),
        2 => Just(1i128),
        2 => Just(-1i128),
        2 => Just(i128::MIN),
        2 => Just(i128::MAX),
        4 => -1_000_000i128..=1_000_000i128,
        8 => any::<i128>(),
    ]
}

fn arb_weighted_pos_u128() -> impl Strategy<Value = u128> {
    prop_oneof![
        3 => Just(1u128),
        2 => Just(2u128),
        2 => Just(u128::MAX),
        4 => 1u128..=1_000_000u128,
        8 => 1u128..=u128::MAX,
    ]
}

fn arb_ratio_moderate_and_wide() -> impl Strategy<Value = ExactRatio> {
    (arb_weighted_i128(), arb_weighted_pos_u128()).prop_map(|(n, d)| ExactRatio::new(n, d).unwrap())
}

fn arb_adversarial_leg_ratio() -> impl Strategy<Value = ExactRatio> {
    (-10_000_000i128..=10_000_000i128, 1u128..=10_000u128)
        .prop_map(|(n, d)| ExactRatio::new(n, d).unwrap())
}

/// Realistic posting legs (1..=64): either one shared exact rate denominator
/// (e.g. `1653` in KAT-AGG-04) times fractional quantities, or powers of 2 and 5/10.
fn arb_realistic_posting_legs() -> impl Strategy<Value = Vec<ExactRatio>> {
    let shared_rate_legs = (1u128..=10_000u128).prop_flat_map(|rate_den| {
        let leg_strat = (
            -10_000_000i128..=10_000_000i128,
            prop::sample::select(vec![1u128, 2, 4, 5, 8, 10, 20, 25, 50, 100]),
        )
            .prop_map(move |(n, qty_den)| ExactRatio::new(n, rate_den * qty_den).unwrap());
        prop::collection::vec(leg_strat, 1..=64)
    });

    let decimal_binary_legs = prop::collection::vec(
        (-10_000_000i128..=10_000_000i128, 0u32..=6u32, 0u32..=6u32).prop_map(|(n, p2, p5)| {
            let den = 2u128.pow(p2) * 5u128.pow(p5);
            ExactRatio::new(n, den).unwrap()
        }),
        1..=64,
    );

    prop_oneof![
        2 => shared_rate_legs,
        2 => decimal_binary_legs,
    ]
}

fn build_lines(legs: &[ExactRatio], basis: &MoneyBasis) -> Vec<AllocationLine> {
    legs.iter()
        .enumerate()
        .map(|(idx, &amt)| AllocationLine {
            key: format!("leg-{idx:02}"),
            amount: ExactMoney::new(basis.clone(), amt),
        })
        .collect()
}

fn verify_conserving_allocation(
    legs: &[ExactRatio],
    basis: &MoneyBasis,
    use_half_up: bool,
    posted: &AllocatedPosting,
) -> Result<(), TestCaseError> {
    // Conservation: allocated minor units sum identically to single rounded total
    let allocated_sum: i128 = posted
        .entries
        .iter()
        .map(|e| e.posting.money.minor_units())
        .sum();
    prop_assert_eq!(allocated_sum, posted.total.money.minor_units());
    prop_assert_eq!(posted.entries.len(), legs.len());

    // Independent arbitrary-precision sum & rounding match posted total identically
    let mut big_sum = RefBigRat::from_exact(ExactRatio::from_integer(0));
    let mut exact_sum = ExactRatio::from_integer(0);
    for &l in legs {
        big_sum = big_sum.add(&RefBigRat::from_exact(l));
        exact_sum = exact_sum.checked_add(l).unwrap();
    }
    prop_assert_eq!(Some(exact_sum), big_sum.to_exact());
    let expected_minor = big_sum
        .round_to_minor_units(100, use_half_up)
        .expect("bounded legs fit minor i128");
    prop_assert_eq!(posted.total.money.minor_units(), expected_minor);

    // Rounding happened ONCE as round(sum exact), never sum(round)
    let direct_rounded = ExactMoney::new(basis.clone(), exact_sum).post().unwrap();
    prop_assert_eq!(&posted.total.money, &direct_rounded.money);
    prop_assert_eq!(posted.total.residual_major, direct_rounded.residual_major);

    // Residual reconciles exact_sum identically
    let posted_major = ExactRatio::new(posted.total.money.minor_units(), 100).unwrap();
    prop_assert_eq!(
        posted_major
            .checked_add(posted.total.residual_major)
            .unwrap(),
        exact_sum
    );

    // Per-entry residual closure: entry_major + entry.residual_major == leg
    for (entry, &leg) in posted.entries.iter().zip(legs.iter()) {
        let entry_major = ExactRatio::new(entry.posting.money.minor_units(), 100).unwrap();
        prop_assert_eq!(
            entry_major
                .checked_add(entry.posting.residual_major)
                .unwrap(),
            leg
        );
    }

    // Reversed input order yields byte-identical allocation (key-sorted independence)
    let mut rev_lines = build_lines(legs, basis);
    rev_lines.reverse();
    let rev_posted = allocate_posting(&rev_lines).unwrap();
    prop_assert_eq!(&rev_posted, posted);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn prop_exact_ratio_reduction_is_always_canonical(
        num in arb_weighted_i128(),
        den in arb_weighted_pos_u128(),
    ) {
        let r = ExactRatio::new(num, den).expect("den >= 1 always constructs");
        prop_assert!(r.den() > 0);
        if r.num() == 0 {
            prop_assert_eq!(r.den(), 1);
        } else {
            prop_assert_eq!(gcd_u128(r.num().unsigned_abs(), r.den()), 1);
            prop_assert_eq!(r.num() < 0, num < 0);
        }
    }

    #[test]
    fn prop_checked_arithmetic_matches_independent_big_rational_or_refuses_104(
        a in arb_ratio_moderate_and_wide(),
        b in arb_ratio_moderate_and_wide(),
    ) {
        let ra = RefBigRat::from_exact(a);
        let rb = RefBigRat::from_exact(b);

        // Add
        let ref_add = ra.add(&rb).to_exact();
        match (a.checked_add(b), ref_add) {
            (Ok(got), Some(exp)) => prop_assert_eq!(got, exp),
            (Err(err), None) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
            }
            (got, exp) => {
                return Err(TestCaseError::fail(format!(
                    "add mismatch on a={a}, b={b}: got={got:?} exp={exp:?}"
                )));
            }
        }

        // Sub
        let ref_sub = ra.sub(&rb).to_exact();
        match (a.checked_sub(b), ref_sub) {
            (Ok(got), Some(exp)) => prop_assert_eq!(got, exp),
            (Err(err), None) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
            }
            (got, exp) => {
                return Err(TestCaseError::fail(format!(
                    "sub mismatch on a={a}, b={b}: got={got:?} exp={exp:?}"
                )));
            }
        }

        // Mul
        let ref_mul = ra.mul(&rb).to_exact();
        match (a.checked_mul(b), ref_mul) {
            (Ok(got), Some(exp)) => prop_assert_eq!(got, exp),
            (Err(err), None) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
            }
            (got, exp) => {
                return Err(TestCaseError::fail(format!(
                    "mul mismatch on a={a}, b={b}: got={got:?} exp={exp:?}"
                )));
            }
        }

        // Div
        let ref_div = ra.div(&rb).and_then(|v| v.to_exact());
        match (a.checked_div(b), ref_div) {
            (Ok(got), Some(exp)) => prop_assert_eq!(got, exp),
            (Err(err), None) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
            }
            (got, exp) => {
                return Err(TestCaseError::fail(format!(
                    "div mismatch on a={a}, b={b}: got={got:?} exp={exp:?}"
                )));
            }
        }

        // Neg
        let ref_neg = RefBigRat {
            neg: !ra.num.is_zero() && !ra.neg,
            num: ra.num.clone(),
            den: ra.den.clone(),
        }
        .to_exact();
        match (a.checked_neg(), ref_neg) {
            (Ok(got), Some(exp)) => prop_assert_eq!(got, exp),
            (Err(err), None) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
            }
            (got, exp) => {
                return Err(TestCaseError::fail(format!(
                    "neg mismatch on a={a}: got={got:?} exp={exp:?}"
                )));
            }
        }

        // Exact Ord agrees with sign of (a - b) in RefBigRat
        let diff = ra.sub(&rb);
        let expected_ord = if diff.num.is_zero() {
            Ordering::Equal
        } else if diff.neg {
            Ordering::Less
        } else {
            Ordering::Greater
        };
        prop_assert_eq!(a.cmp(&b), expected_ord);
        prop_assert_eq!(a.checked_cmp(b).unwrap(), expected_ord);
    }

    #[test]
    fn prop_allocation_realistic_posting_denominators_always_conserve_and_round_once(
        legs in arb_realistic_posting_legs(),
        use_half_up in any::<bool>(),
    ) {
        let policy = if use_half_up {
            RoundingPolicy::TexasHalfUp
        } else {
            RoundingPolicy::HalfEven
        };
        let basis = usd_basis(policy);
        let lines = build_lines(&legs, &basis);
        let posted = allocate_posting(&lines)
            .expect("realistic same-rate or decimal/binary posting legs must allocate cleanly");
        verify_conserving_allocation(&legs, &basis, use_half_up, &posted)?;
    }

    #[test]
    fn prop_allocation_adversarial_coprime_denominators_conserve_or_refuse_104(
        legs in prop::collection::vec(arb_adversarial_leg_ratio(), 1..=64),
        use_half_up in any::<bool>(),
    ) {
        let policy = if use_half_up {
            RoundingPolicy::TexasHalfUp
        } else {
            RoundingPolicy::HalfEven
        };
        let basis = usd_basis(policy);
        let lines = build_lines(&legs, &basis);

        // Independently check whether sequential ExactRatio accumulation (or exact residual
        // against scale=100) overflows i128/u128 via RefBigRat.
        let mut seq_big = RefBigRat::from_exact(ExactRatio::from_integer(0));
        let mut seq_fits_exact = true;
        for &l in &legs {
            seq_big = seq_big.add(&RefBigRat::from_exact(l));
            if seq_big.to_exact().is_none() {
                seq_fits_exact = false;
                break;
            }
        }

        match allocate_posting(&lines) {
            Ok(posted) => {
                prop_assert!(
                    seq_fits_exact,
                    "allocation succeeded despite RefBigRat overflow"
                );
                verify_conserving_allocation(&legs, &basis, use_half_up, &posted)?;
            }
            Err(err) => {
                prop_assert_eq!(err.code(), FQUARRY_REF_104);
                prop_assert_eq!(err.exit_code(), 3);
                // If sequential sum fit, verify that exact scaled total or exact residual
                // (sum - minor/100) genuinely overflowed ExactRatio { i128, u128 }.
                if seq_fits_exact {
                    let minor = seq_big
                        .round_to_minor_units(100, use_half_up)
                        .expect("bounded legs fit minor i128");
                    let posted_major = RefBigRat::from_exact(ExactRatio::new(minor, 100).unwrap());
                    let residual_big = seq_big.sub(&posted_major);
                    let scaled_big = seq_big.mul(&RefBigRat::from_exact(ExactRatio::from_integer(100)));
                    prop_assert!(
                        residual_big.to_exact().is_none() || scaled_big.to_exact().is_none(),
                        "spurious FQUARRY-REF-104 refusal when sequential sum ({:?}), scaled total, and residual all fit ExactRatio: {err}",
                        seq_big.to_exact()
                    );
                }
            }
        }
    }
}
