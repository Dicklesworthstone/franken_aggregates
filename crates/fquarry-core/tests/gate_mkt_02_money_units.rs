#![forbid(unsafe_code)]
//! GATE-MKT-02 M0 exercise of HEAD `fquarry-core::money`, `fquarry-core::units`, and
//! `fquarry-core::refusal` against the frozen `crates/fquarry-verify/fixtures/known_answers/
//! gate-mkt-02/` fixtures.
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`,
//! BD-013 AC 7) while proving HEAD's exact money, unit-basis separation, and generated refusal
//! catalogue agree identically with `KA-AGG-01` and `KA-AGG-03`.

use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
    UnitRate,
};
use fquarry_core::refusal::{RefusalCode, load_refusals_registry_str};
use fquarry_core::units::{FQUARRY_REF_102, MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::exact::PosixNanos;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn basis_with_freight(freight: FreightResponsibility) -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "m0-gate-mkt-02-cut-001",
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

fn payable_st_basis() -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    }
}

fn payable_mt_basis() -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Metric,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    }
}

#[test]
fn core_money_and_units_reproduce_ka_agg_01_and_ka_agg_03_and_enforce_basis_separation() {
    let fob_basis = basis_with_freight(FreightResponsibility::FobPlant);
    let del_basis = basis_with_freight(FreightResponsibility::Delivered);
    let st = payable_st_basis();
    let mt = payable_mt_basis();

    // PX-AGG-07: FOB gate and delivered cost carry distinct MoneyBasis (incompatible for addition).
    let fob_a = ExactMoney::new(fob_basis.clone(), ExactRatio::from_integer(18));
    let del_a_val = ExactRatio::from_integer(18)
        .checked_add(
            ExactRatio::from_integer(120)
                .checked_mul(ExactRatio::new(7, 5).unwrap())
                .unwrap()
                .checked_div(ExactRatio::from_integer(25))
                .unwrap(),
        )
        .unwrap();
    let del_b_val = ExactRatio::from_integer(16)
        .checked_add(
            ExactRatio::from_integer(120)
                .checked_mul(ExactRatio::from_integer(2))
                .unwrap()
                .checked_div(ExactRatio::from_integer(25))
                .unwrap(),
        )
        .unwrap();
    assert_eq!(del_a_val, ExactRatio::new(618, 25).unwrap());
    assert_eq!(del_b_val, ExactRatio::new(128, 5).unwrap());

    let del_a = ExactMoney::new(del_basis.clone(), del_a_val);
    let del_b = ExactMoney::new(del_basis.clone(), del_b_val);
    assert!(
        fob_a.checked_add(&del_a).is_err(),
        "FOB gate and delivered cost must refuse direct combination"
    );
    assert_eq!(del_a.post().unwrap().money.minor_units(), 2_472);
    assert_eq!(del_b.post().unwrap().money.minor_units(), 2_560);
    assert_eq!(
        del_b
            .checked_sub(&del_a)
            .unwrap()
            .post()
            .unwrap()
            .money
            .minor_units(),
        88
    );

    // KA-AGG-03: base $5.00M, repriced no-step $5.34M, repriced with-step $4.54M.
    let st_id = st.id().unwrap();
    let rate_base = UnitRate::new(
        ExactRatio::from_integer(20),
        fob_basis.clone(),
        st_id.clone(),
    );
    let rate_rep = UnitRate::new(
        ExactRatio::new(108, 5).unwrap(),
        fob_basis.clone(),
        st_id.clone(),
    );
    let rate_vc = UnitRate::new(ExactRatio::from_integer(9), fob_basis.clone(), st_id);
    let q_base = Qty::with_basis(ExactRatio::from_integer(1_000_000), st);
    let q_rep = Qty::with_basis(ExactRatio::from_integer(900_000), st);
    let fixed = ExactMoney::new(fob_basis.clone(), ExactRatio::from_integer(6_000_000));
    let step = ExactMoney::new(fob_basis.clone(), ExactRatio::from_integer(800_000));

    let rev_base = q_base.charge(&rate_base).unwrap();
    let vc_base = q_base.charge(&rate_vc).unwrap();
    let e_base = rev_base
        .checked_sub(&vc_base)
        .unwrap()
        .checked_sub(&fixed)
        .unwrap();
    assert_eq!(e_base.post().unwrap().money.minor_units(), 500_000_000);

    let rev_rep = q_rep.charge(&rate_rep).unwrap();
    let vc_rep = q_rep.charge(&rate_vc).unwrap();
    let e_rep = rev_rep
        .checked_sub(&vc_rep)
        .unwrap()
        .checked_sub(&fixed)
        .unwrap();
    assert_eq!(e_rep.post().unwrap().money.minor_units(), 534_000_000);

    let e_step = e_rep.checked_sub(&step).unwrap();
    assert_eq!(e_step.post().unwrap().money.minor_units(), 454_000_000);

    // Matched st -> t NIST rescaling leaves revenue identical; one-sided conversion refuses REF-102.
    let q_rep_mt = q_rep.convert_unit(TonUnit::Metric).unwrap();
    let rate_rep_mt = st.convert_rate_unit(&rate_rep, TonUnit::Metric).unwrap();
    assert_eq!(q_rep_mt.charge(&rate_rep_mt).unwrap(), rev_rep);

    let charge_err = q_rep_mt
        .charge(&rate_rep)
        .expect_err("one-sided st -> t unit mismatch must refuse");
    assert_eq!(charge_err.code(), FQUARRY_REF_102);
    assert_eq!(charge_err.exit_code(), 3);

    let q_mt = Qty::with_basis(ExactRatio::from_integer(900_000), mt);
    let qty_err = q_base.checked_add(q_mt).expect_err("st + t refused");
    assert_eq!(qty_err.code(), FQUARRY_REF_102);
    assert_eq!(qty_err.exit_code(), 3);
}

#[test]
fn core_refusal_catalogue_matches_all_five_gate_mkt_02_refusals_and_fixtures() {
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw_reg).expect("parse refusals registry");

    for (code_str, expected_exit) in [
        ("FQUARRY-REF-102", 3u8),
        ("FQUARRY-REF-104", 3u8),
        ("FQUARRY-REF-304", 6u8),
        ("FQUARRY-REF-439", 8u8),
        ("FQUARRY-REF-870", 3u8),
    ] {
        let code = RefusalCode::from_code_str(code_str)
            .unwrap_or_else(|| panic!("missing RefusalCode `{code_str}`"));
        assert_eq!(code.as_str(), code_str);
        assert_eq!(code.exit().as_u8(), expected_exit);
        let row = loaded
            .data
            .refusals
            .iter()
            .find(|r| r.code == code_str)
            .unwrap_or_else(|| panic!("missing registry row `{code_str}`"));
        assert_eq!(row.exit, expected_exit);
    }

    let fix_dir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-mkt-02");
    for name in [
        "ka-agg-01.toml",
        "ka-agg-01-mut-expiry.toml",
        "ka-agg-01-mut-slot-exhausted.toml",
        "ka-agg-01-mut-slot-unbound.toml",
        "ka-agg-01-mut-cycle.toml",
        "ka-agg-03.toml",
        "ka-agg-03-mut-b5-swap.toml",
        "ka-agg-03-mut-step-unit.toml",
    ] {
        let content = fs::read_to_string(fix_dir.join(name))
            .unwrap_or_else(|e| panic!("missing fixture `{name}`: {e}"));
        assert!(content.contains("synthetic = true"));
    }
}
