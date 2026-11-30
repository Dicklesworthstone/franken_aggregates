//! Synthetic arithmetic example, not an admitted `fquarry` command or FA posting.
//! Usage: exact_settlement RATE_NUM RATE_DEN QTY_NUM QTY_DEN [half-even|texas-half-up]

use std::process::ExitCode;

use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    MoneyBasis, MoneyError, PriceBasis, PricePerimeter, QtyBasisId, RebateBasis, RoundingPolicy,
    TaxBasis, UnitRate,
};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use serde_json::json;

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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
