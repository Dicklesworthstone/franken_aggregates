//! Synthetic arithmetic example, not an admitted `fquarry` command or FA posting.
//! Usage: exact_settlement RATE_NUM RATE_DEN QTY_NUM QTY_DEN [half-even|texas-half-up]
//!        exact_settlement boundary FIXTURE.json   (BD-005 `ExactRatio` boundary cases)
//!        exact_settlement mixed-currency          (G-MONEY-1 mixed sums; refuses 104)

use std::process::ExitCode;

use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    MoneyBasis, MoneyError, PriceBasis, PricePerimeter, QtyBasisId, RebateBasis, RoundingPolicy,
    TaxBasis, UnitRate,
};
use fquarry_core::money::{ExactMoney, Money};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use serde_json::{Value, json};

fn calculate(args: &[String]) -> Result<serde_json::Value, MoneyError> {
    let integer = |value: &str| {
        ExactI128::parse_canonical(value)
            .map(|v| v.0)
            .map_err(|_| MoneyError::InvalidBasis("invalid integer input"))
    };
    let unsigned = |value: &str| {
        ExactU128::parse_canonical(value)
            .map(|v| v.0)
            .map_err(|_| MoneyError::InvalidBasis("invalid denominator input"))
    };
    let rate = ExactRatio::new(integer(&args[0])?, unsigned(&args[1])?)?;
    let quantity = ExactRatio::new(integer(&args[2])?, unsigned(&args[3])?)?;
    let policy = match args.get(4).map(String::as_str).unwrap_or("half-even") {
        "half-even" => RoundingPolicy::HalfEven,
        "texas-half-up" => RoundingPolicy::TexasHalfUp,
        _ => return Err(MoneyError::UnknownRoundingPolicy),
    };
    let basis = MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1")?,
        Currency::new("USD")?,
        2,
        PosixNanos(0),
        "synthetic-demonstration",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )?
    .with_rounding_policy(policy);
    let quantity_basis = QtyBasisId::new("synthetic/short-ton/oven-dry/stock-adjustment")?;
    let exact =
        UnitRate::new(rate, basis, quantity_basis.clone()).charge(quantity, &quantity_basis)?;
    let posting = exact.post()?;
    Ok(json!({
        "schema": "fquarry.example.settlement.v1",
        "synthetic": true,
        "book_status": "NotBookedInFA",
        "rate_usd_per_short_ton": rate,
        "quantity_oven_dry_short_tons": quantity,
        "exact_usd": exact.amount(),
        "posted_minor_units": posting.money.minor_units().to_string(),
        "residual_usd": posting.residual_major,
        "basis": posting.money.basis(),
    }))
}

/// One synthetic basis; `currency`, `unit` and `price_date` vary for the mixed-sum controls.
fn synthetic_basis(currency: &str, unit: &str, price_date: i128) -> Result<MoneyBasis, MoneyError> {
    MoneyBasis::new(
        FaUnitRef::new(unit, "v1")?,
        Currency::new(currency)?,
        2,
        PosixNanos(price_date),
        "synthetic-demonstration",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
}

/// BD-005 AC3: each fixture boundary ratio is constructed by the production `ExactRatio`,
/// compared with the independently derived reduced value and wire bytes, and round-tripped
/// through BD-003's strict decimal-string codec. Exit 0 when every case matches, 8 otherwise.
fn boundary(path: &str) -> ExitCode {
    let fixture: Value = match std::fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|raw| serde_json::from_slice(&raw).map_err(|e| e.to_string()))
    {
        Ok(v) => v,
        Err(e) => {
            eprintln!("cannot read boundary fixture {path}: {e}");
            return ExitCode::from(5);
        }
    };
    let Some(cases) = fixture["exact_ratio_boundaries"]["cases"].as_array() else {
        eprintln!("fixture {path} has no exact_ratio_boundaries.cases");
        return ExitCode::from(5);
    };
    let budget = DecodeBudget::standard();
    let mut results = Vec::new();
    let mut all = !cases.is_empty();
    for case in cases {
        let parsed = (
            case["input_num"]
                .as_str()
                .and_then(|n| n.parse::<i128>().ok()),
            case["input_den"]
                .as_str()
                .and_then(|d| d.parse::<u128>().ok()),
        );
        let (Some(num), Some(den)) = parsed else {
            all = false;
            results.push(json!({"name": case["name"], "error": "unparseable input"}));
            continue;
        };
        let outcome = ExactRatio::new(num, den)
            .map_err(|e| e.to_string())
            .and_then(|ratio| {
                let jcs = to_jcs_bytes(&ratio, budget).map_err(|e| e.message)?;
                let (decoded, _) =
                    from_strict_json::<ExactRatio>(&jcs, budget).map_err(|e| e.message)?;
                Ok((
                    ratio,
                    String::from_utf8_lossy(&jcs).into_owned(),
                    decoded == ratio,
                ))
            });
        match outcome {
            Ok((ratio, jcs, round_trip)) => {
                let matches = json!(ratio) == case["expected"]
                    && case["expected_jcs"].as_str() == Some(jcs.as_str())
                    && round_trip;
                all &= matches;
                results.push(json!({
                    "name": case["name"], "observed": ratio, "observed_jcs": jcs,
                    "wire_round_trip": round_trip, "matches": matches,
                }));
            }
            Err(e) => {
                all = false;
                results.push(json!({"name": case["name"], "error": e, "matches": false}));
            }
        }
    }
    println!(
        "{}",
        json!({
            "schema": "fquarry.example.settlement.v1", "synthetic": true,
            "mode": "boundary", "cases": results, "all_match": all, "refusal_code": null,
        })
    );
    ExitCode::from(if all { 0 } else { 8 })
}

/// BD-005 AC4 / G-MONEY-1: summing across currency, FA unit or price period without a dated
/// rate or price-level claim refuses 104 before any rounding. Exit 3 when all three refuse
/// (the production refusal's own exit code), 8 if any sum is accepted.
fn mixed_currency() -> ExitCode {
    let date = 1_796_011_200_000_000_000;
    let pairs = [
        (
            "currency",
            ("USD", "synthetic/USD", date),
            ("CAD", "synthetic/USD", date),
        ),
        (
            "fa_unit",
            ("USD", "synthetic/USD", date),
            ("USD", "synthetic/USD-alt", date),
        ),
        (
            "price_period",
            ("USD", "synthetic/USD", date),
            ("USD", "synthetic/USD", date + 1),
        ),
    ];
    let mut cases = serde_json::Map::new();
    let mut refusals = Vec::new();
    for (name, (c1, u1, d1), (c2, u2, d2)) in pairs {
        let sum = synthetic_basis(c1, u1, d1).and_then(|left| {
            let right = synthetic_basis(c2, u2, d2)?;
            let money = Money::from_minor_units(left.clone(), 100)
                .checked_add(&Money::from_minor_units(right.clone(), 100));
            let exact = ExactMoney::new(left, ExactRatio::from_integer(1))
                .checked_add(&ExactMoney::new(right, ExactRatio::from_integer(1)));
            Ok((money.err(), exact.err()))
        });
        let observed = match sum {
            Ok((Some(money), Some(exact))) => {
                refusals.push(money);
                json!({"money_refusal": money.code(), "exact_money_refusal": exact.code(),
                       "why": money.to_string()})
            }
            Ok((money, exact)) => json!({
                "accepted": true,
                "money_refusal": money.map(MoneyError::code),
                "exact_money_refusal": exact.map(MoneyError::code),
            }),
            Err(e) => json!({"basis_error": e.to_string()}),
        };
        cases.insert(name.to_string(), observed);
    }
    let all_refused = refusals.len() == pairs.len();
    let first = refusals.first().copied();
    println!(
        "{}",
        json!({
            "schema": "fquarry.example.settlement.v1", "synthetic": true, "mode": "mixed-currency",
            "cases": cases,
            "refusal_code": first.filter(|_| all_refused).map(MoneyError::code),
            "exit_code": first.filter(|_| all_refused).map(MoneyError::exit_code),
        })
    );
    match first {
        Some(error) if all_refused => ExitCode::from(error.exit_code()),
        _ => ExitCode::from(8),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match (args.first().map(String::as_str), args.len()) {
        (Some("boundary"), 2) => return boundary(&args[1]),
        (Some("mixed-currency"), 1) => return mixed_currency(),
        _ => {}
    }
    if !(4..=5).contains(&args.len()) {
        eprintln!(
            "usage: exact_settlement RATE_NUM RATE_DEN QTY_NUM QTY_DEN [half-even|texas-half-up]"
        );
        return ExitCode::from(2);
    }
    match calculate(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!(
                "{}",
                json!({
                    "schema": "fquarry.example.settlement.v1",
                    "synthetic": true,
                    "refusal_code": error.code(),
                    "exit_code": error.exit_code(),
                    "why": error.to_string(),
                })
            );
            ExitCode::from(error.exit_code())
        }
    }
}
