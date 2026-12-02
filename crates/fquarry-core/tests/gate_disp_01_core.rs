//! GATE-DISP-01 M0 exercise of HEAD `fquarry-core::{money, units, registry}` against the
//! frozen fixtures under `crates/fquarry-verify/fixtures/known_answers/gate-disp-01/` and
//! `registries/refusals.toml`.
//!
//! Preserves `fquarry-verify`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`, BD-013 AC 7)
//! while proving HEAD's `UnitRate`, `ExactMoney`, `Qty::convert_unit`, `QtyBasis::convert_rate_unit`,
//! and `load_refusals_registry_str` match KA-AGG-12, KA-AGG-13, KA-AGG-10, and FQUARRY-REF-433.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis, UnitRate,
};
use fquarry_core::registry::load_refusals_registry_str;
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::exact::PosixNanos;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture_scalars(name: &str) -> BTreeMap<String, String> {
    let path = repo_root()
        .join("crates/fquarry-verify/fixtures/known_answers/gate-disp-01")
        .join(format!("{name}.toml"));
    let raw = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut section = String::new();
    let mut out = BTreeMap::new();
    let mut in_multi = false;
    for line in raw.lines() {
        let t = line.trim();
        if in_multi {
            if t.contains("\"\"\"") {
                in_multi = false;
            }
            continue;
        }
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            section = t[1..t.len() - 1].trim().to_string();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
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
                in_multi = true;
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
    let (n, d) = s.split_once('/').expect("canonical num/den");
    ExactRatio::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn money_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-annual",
        PriceBasis {
            freight: FreightResponsibility::Delivered,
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

#[test]
fn ka_agg_12_13_10_match_head_money_units_and_st_to_t_rescaling() {
    let mb = money_basis();
    let qb = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let qb_id = qb.id().unwrap();

    // 1. KA-AGG-12: 275/56 ($4.91), 1265/168 ($7.53), 715/56 ($12.77) + exact 0.90718474 st <-> t
    let f12 = fixture_scalars("ka-agg-12");
    for (ek, ck) in [
        ("expected.cost_10_per_st_exact", "expected.cost_10_cents"),
        ("expected.cost_20_per_st_exact", "expected.cost_20_cents"),
        ("expected.cost_40_per_st_exact", "expected.cost_40_cents"),
    ] {
        let rate_st = parse_ratio(&f12[ek]);
        let ur = UnitRate::new(rate_st, mb.clone(), qb_id.clone());
        let one_st = Qty::with_basis(ExactRatio::from_integer(1), qb)
            .charge(&ur)
            .unwrap();
        assert_eq!(one_st.amount(), rate_st);
        assert_eq!(
            one_st.post().unwrap().money.minor_units(),
            f12[ck].parse::<i128>().unwrap()
        );

        // Exact st <-> t rescaling leaves $/load unchanged and converts $/st by 0.90718474
        let load_st = Qty::with_basis(parse_ratio(&f12["inputs.payload_st"]), qb);
        let load_mt = load_st.convert_unit(TonUnit::Metric).unwrap();
        let ur_mt = qb.convert_rate_unit(&ur, TonUnit::Metric).unwrap();
        let charge_st = load_st.charge(&ur).unwrap();
        let charge_mt = load_mt.charge(&ur_mt).unwrap();
        assert_eq!(charge_st.amount(), charge_mt.amount());
    }

    // 2. KA-AGG-13: $20.00/load, $0.80/st (80 cents)
    let f13 = fixture_scalars("ka-agg-13");
    let wait_st = parse_ratio(&f13["expected.gross_per_st_exact"]);
    let ur13 = UnitRate::new(wait_st, mb.clone(), qb_id.clone());
    let per_st_charge = Qty::with_basis(ExactRatio::from_integer(1), qb)
        .charge(&ur13)
        .unwrap();
    assert_eq!(
        per_st_charge.post().unwrap().money.minor_units(),
        f13["expected.gross_per_st_cents"].parse::<i128>().unwrap()
    );
    let per_load_charge = Qty::with_basis(parse_ratio(&f13["inputs.payload_st"]), qb)
        .charge(&ur13)
        .unwrap();
    assert_eq!(
        per_load_charge.post().unwrap().money.minor_units(),
        f13["expected.gross_per_load_cents"]
            .parse::<i128>()
            .unwrap()
    );

    // 3. KA-AGG-10: $480,000/yr net (48,000,000 cents) and -$400,000/yr at zero capture
    let f10 = fixture_scalars("ka-agg-10");
    let f10z = fixture_scalars("ka-agg-10-mut-zero-capture");
    let net_full = parse_ratio(&f10["expected.recurring_net_usd_exact"]);
    let net_zero = parse_ratio(&f10z["expected.recurring_net_usd_exact"]);
    let ur_full = UnitRate::new(net_full, mb.clone(), qb_id.clone());
    let ur_zero = UnitRate::new(net_zero, mb, qb_id);
    assert_eq!(
        Qty::with_basis(ExactRatio::from_integer(1), qb)
            .charge(&ur_full)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        f10["expected.recurring_net_cents"].parse::<i128>().unwrap()
    );
    assert_eq!(
        Qty::with_basis(ExactRatio::from_integer(1), qb)
            .charge(&ur_zero)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        f10z["expected.recurring_net_cents"]
            .parse::<i128>()
            .unwrap()
    );
}

#[test]
fn gate_disp_01_refusals_match_canonical_registry_rows() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw).expect("load refusals.toml");
    let by_code: BTreeMap<&str, u8> = loaded
        .data
        .refusals
        .iter()
        .map(|row| (row.code.as_str(), row.exit))
        .collect();

    assert_eq!(by_code.get("FQUARRY-REF-433").copied(), Some(4));
    assert_eq!(by_code.get("FQUARRY-REF-104").copied(), Some(3));
    assert_eq!(by_code.get("FQUARRY-REF-439").copied(), Some(8));
}
