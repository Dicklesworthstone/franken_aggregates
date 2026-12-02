//! GATE-TALLY-01 M0 exercise of HEAD `fquarry-core::{money, units, contract, registry}` against
//! the frozen fixtures under `crates/fquarry-verify/fixtures/known_answers/gate-tally-01/` and
//! `registries/refusals.toml`.
//!
//! Preserves `fquarry-verify`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`, BD-013 AC 7)
//! while proving HEAD's `UnitRate`, `ExactMoney`, `Qty::convert_unit`, `AbsenceRecord`, and
//! `load_refusals_registry_str` agree with BD-021.06 (`fq-caz`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_core::contract::{
    AbsenceClass, AbsenceRecord, AbsenceTreatment, ClaimScope, MeasurandFamily, MeasurandId,
    ObservationOperatorId,
};
use fquarry_core::ids::{
    CountedFlowId, EvidenceCutId, MethodEditionId, SimRunId, SimWorldId, SupportId, WorldRef,
};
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
        .join("crates/fquarry-verify/fixtures/known_answers/gate-tally-01")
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

#[test]
fn tally_12_kat_agg_04_supported_correction_matches_head_money_and_units() {
    let f12 = fixture_scalars("tally-12");
    let survey = parse_ratio(&f12["inputs.kat04_survey_st"]);
    let book = parse_ratio(&f12["inputs.kat04_book_st"]);
    let rate = parse_ratio(&f12["inputs.kat04_unit_rate_usd_per_st"]);
    let delta = survey.checked_sub(book).unwrap();
    assert_eq!(delta, parse_ratio(&f12["expected.kat04_delta_exact"]));

    let mb = MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "2026-annual",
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
    .with_rounding_policy(RoundingPolicy::HalfEven);
    let qb = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let ur = UnitRate::new(rate, mb, qb.id().unwrap());
    let charged = Qty::with_basis(delta, qb).charge(&ur).unwrap();
    assert_eq!(
        charged.amount(),
        parse_ratio(&f12["expected.kat04_value_exact"])
    );
    let posted = charged.post().unwrap();
    assert_eq!(
        posted.money.minor_units(),
        f12["expected.kat04_value_cents"].parse::<i128>().unwrap()
    );

    // Exact 0.90718474 (45,359,237 / 50,000,000) short-ton <-> metric-tonne rescaling on TALLY-01
    let f01 = fixture_scalars("tally-01");
    let p_st = Qty::with_basis(parse_ratio(&f01["inputs.production_obs"]), qb);
    let p_mt = p_st.convert_unit(TonUnit::Metric).unwrap();
    let expected_mt = parse_ratio(&f01["inputs.production_obs"])
        .checked_mul(ExactRatio::new(45_359_237, 50_000_000).unwrap())
        .unwrap();
    assert_eq!(p_mt.amount(), expected_mt);
    let p_back = p_mt.convert_unit(TonUnit::Short).unwrap();
    assert_eq!(p_back.amount(), p_st.amount());
}

#[test]
fn tally_10_unweighed_internal_absence_and_refusal_registry_rows_match_head() {
    // 1. TALLY-10 unweighed internal leg uses typed AbsenceRecord (A1, NoLikelihood, never 0)
    let scope = ClaimScope {
        world: WorldRef::Sim(
            SimRunId::new("run-gate-tally-01").unwrap(),
            SimWorldId::new("world-synth-01").unwrap(),
        ),
        measurand: MeasurandId::new("scale-weight-wet-st").unwrap(),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("scale-house-ticket").unwrap(),
        },
        method_edition: MethodEditionId::new("nist-h44-2.20-v1").unwrap(),
        support: SupportId::new("site:synth-01/leg:internal").unwrap(),
        cut: EvidenceCutId::new("m0-gate-tally-01-cut-001").unwrap(),
        counted_flow: CountedFlowId::new("internal-transfer").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::AsWeighedWet,
            denominator: TonDenominator::ShippedExternal,
        },
    };
    let absence = AbsenceRecord::uninformative(scope, AbsenceClass::A1).unwrap();
    assert_eq!(absence.class(), AbsenceClass::A1);
    assert_eq!(
        absence.treatment_at(PosixNanos(1_796_011_200_000_000_000)),
        AbsenceTreatment::NoLikelihood {
            effective_class: AbsenceClass::A1
        }
    );

    // 2. Every refusal code and exit frozen by GATE-TALLY-01 matches registries/refusals.toml
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw_reg).expect("strict load refusals.toml");
    let by_code: BTreeMap<&str, u8> = loaded
        .data
        .refusals
        .iter()
        .map(|row| (row.code.as_str(), row.exit))
        .collect();

    let expected_rows = [
        ("FQUARRY-REF-117", 3u8),
        ("FQUARRY-REF-201", 3u8),
        ("FQUARRY-REF-302", 6u8),
        ("FQUARRY-REF-306", 6u8),
        ("FQUARRY-REF-850", 6u8),
        ("FQUARRY-REF-851", 4u8),
        ("FQUARRY-REF-852", 6u8),
        ("FQUARRY-REF-853", 3u8),
        ("FQUARRY-REF-854", 4u8),
    ];
    for (code, exit) in expected_rows {
        assert_eq!(
            by_code.get(code).copied(),
            Some(exit),
            "refusal `{code}` exit mismatch in registries/refusals.toml"
        );
    }
}
