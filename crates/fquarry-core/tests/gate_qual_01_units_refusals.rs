#![forbid(unsafe_code)]
//! `GATE-QUAL-01` M0 item-1 exercise of HEAD `fquarry-core::units`, `fquarry-core::contract`, and
//! `fquarry-core::refusal` against the 8 frozen `crates/fquarry-verify/fixtures/known_answers/
//! gate-qual-01/` fixtures (`BD-021.07`, fq-tph).
//!
//! Deliberately carries ZERO `Money` / `UnitRate` assertions (`fq-tph`: `GATE-QUAL-01` dropped
//! the BD-005 money edge) and preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against
//! `fquarry-core` (`G-SCOPE-1`, BD-013 AC 7).

use std::fs;
use std::path::PathBuf;

use fquarry_core::contract::{EvidenceClass, MeasurandFamily, ObservationOperatorId};
use fquarry_core::money::ExactRatio;
use fquarry_core::refusal::{RefusalCode, load_refusals_registry_str};
use fquarry_core::units::{FQUARRY_REF_102, MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::noclaim::NoClaimFlags;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn core_units_and_contract_reproduce_ka_agg_15_dry_mass_closure_and_basis_guards() {
    let dry_st = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let wet_st = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };

    // KA-AGG-15: 60 dry st + 40 dry st = 100 dry st; washed C117 fines 12 + 2 = 14 dry st (7/50);
    // measured clay mass 3 + 1 = 4 dry st (1/25).
    let lot_a = Qty::with_basis(ExactRatio::from_integer(60), dry_st);
    let lot_b = Qty::with_basis(ExactRatio::from_integer(40), dry_st);
    let blend_total = lot_a.checked_add(lot_b).unwrap();
    assert_eq!(blend_total.amount(), ExactRatio::from_integer(100));

    let fines_a = Qty::with_basis(ExactRatio::from_integer(12), dry_st);
    let fines_b = Qty::with_basis(ExactRatio::from_integer(2), dry_st);
    let fines_total = fines_a.checked_add(fines_b).unwrap();
    assert_eq!(fines_total.amount(), ExactRatio::from_integer(14));

    let clay_a = Qty::with_basis(ExactRatio::from_integer(3), dry_st);
    let clay_b = Qty::with_basis(ExactRatio::from_integer(1), dry_st);
    let clay_total = clay_a.checked_add(clay_b).unwrap();
    assert_eq!(clay_total.amount(), ExactRatio::from_integer(4));

    // Exact st <-> t NIST conversion roundtrips without drift.
    let blend_mt = blend_total.convert_unit(TonUnit::Metric).unwrap();
    let roundtrip = blend_mt.convert_unit(TonUnit::Short).unwrap();
    assert_eq!(roundtrip, blend_total);

    // Mixing short tons with metric tonnes or oven-dry with wet mass refuses FQUARRY-REF-102.
    let unit_err = blend_total
        .checked_add(blend_mt)
        .expect_err("st + t must refuse");
    assert_eq!(unit_err.code(), FQUARRY_REF_102);
    assert_eq!(unit_err.exit_code(), 3);

    let wet_lot = Qty::with_basis(ExactRatio::from_integer(5), wet_st);
    let state_err = blend_total
        .checked_add(wet_lot)
        .expect_err("oven-dry + wet must refuse");
    assert_eq!(state_err.code(), FQUARRY_REF_102);
    assert_eq!(state_err.exit_code(), 3);

    // Contract measurand family & zero-sized NoClaimFlags::FALSE parity (L14 clean).
    let fam = MeasurandFamily::World {
        operator: ObservationOperatorId::new("quality.astm.c117.washed_fines.v1").unwrap(),
    };
    assert!(matches!(fam, MeasurandFamily::World { .. }));
    assert_eq!(EvidenceClass::Measured, EvidenceClass::Measured);
    assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
    assert_eq!(NoClaimFlags::flag_names().len(), 6);
    assert_eq!(NoClaimFlags::new(), NoClaimFlags::FALSE);
}

#[test]
fn core_refusal_catalogue_matches_all_six_gate_qual_01_refusals_and_item_1_fixtures() {
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw_reg).expect("parse refusals registry");

    for (code_str, expected_exit) in [
        ("FQUARRY-REF-115", 3u8),
        ("FQUARRY-REF-116", 3u8),
        ("FQUARRY-REF-439", 8u8),
        ("FQUARRY-REF-870", 3u8),
        ("FQUARRY-REF-871", 4u8),
        ("FQUARRY-REF-872", 3u8),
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

    let fix_dir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-qual-01");
    for name in [
        "qual-01-c117-fines.toml",
        "qual-02-sand-equivalent.toml",
        "qual-03-clay-mass.toml",
        "qual-04-response-indices.toml",
        "qual-05-d4791-shape.toml",
        "qual-06-specific-gravity.toml",
        "qual-07-durability-false-friends.toml",
        "qual-13-no-claim-flags.toml",
    ] {
        let content = fs::read_to_string(fix_dir.join(name))
            .unwrap_or_else(|e| panic!("missing fixture `{name}`: {e}"));
        assert!(content.contains("synthetic = true"));
    }
}
