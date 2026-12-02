#![forbid(unsafe_code)]
//! GATE-BLAST-01 M0 exercise of HEAD `fquarry-core::units`, `fquarry-core::contract`, and
//! `fquarry-core::refusal` against the frozen `crates/fquarry-verify/fixtures/known_answers/
//! gate-blast-01/` fixtures (`BD-021.04`, fq-t1u).
//!
//! Deliberately carries ZERO `Money` / `UnitRate` assertions (§47: `GATE-BLAST-01` dropped the
//! BD-005 money edge) and preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against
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
fn core_units_and_contract_reproduce_extraction_dry_closure_and_basis_guards() {
    let dry_st = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::Extracted,
    };
    let wet_st = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::Extracted,
    };

    // Plan §15.8 Fixture 4: 100 bank dry st (95 host + 5 clay) == 90 ROM + 8 oversize + 2 spoil.
    let host_bank = Qty::with_basis(ExactRatio::from_integer(95), dry_st);
    let clay_bank = Qty::with_basis(ExactRatio::from_integer(5), dry_st);
    let total_debited = host_bank.checked_add(clay_bank).unwrap();
    assert_eq!(total_debited.amount(), ExactRatio::from_integer(100));

    let rom = Qty::with_basis(ExactRatio::from_integer(90), dry_st);
    let oversize = Qty::with_basis(ExactRatio::from_integer(8), dry_st);
    let spoil = Qty::with_basis(ExactRatio::from_integer(2), dry_st);
    let total_credited = rom
        .checked_add(oversize)
        .unwrap()
        .checked_add(spoil)
        .unwrap();
    assert_eq!(total_debited, total_credited);

    // Exact st <-> t roundtrip via NIST international pound factor preserves equality.
    let debited_mt = total_debited.convert_unit(TonUnit::Metric).unwrap();
    let roundtrip = debited_mt.convert_unit(TonUnit::Short).unwrap();
    assert_eq!(roundtrip, total_debited);

    // Mixing short tons and metric tonnes, or dry and wet mass, refuses FQUARRY-REF-102 (exit 3).
    let mix_unit_err = total_debited
        .checked_add(debited_mt)
        .expect_err("st + t must refuse");
    assert_eq!(mix_unit_err.code(), FQUARRY_REF_102);
    assert_eq!(mix_unit_err.exit_code(), 3);

    let wet_qty = Qty::with_basis(ExactRatio::from_integer(4), wet_st);
    let mix_state_err = total_debited
        .checked_add(wet_qty)
        .expect_err("dry + wet must refuse");
    assert_eq!(mix_state_err.code(), FQUARRY_REF_102);
    assert_eq!(mix_state_err.exit_code(), 3);

    // Contract measurand family & NoClaimFlags::FALSE parity.
    let fam = MeasurandFamily::World {
        operator: ObservationOperatorId::new("blast.seismograph.ppv.v1").unwrap(),
    };
    assert!(matches!(fam, MeasurandFamily::World { .. }));
    assert_eq!(EvidenceClass::Measured, EvidenceClass::Measured);
    assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
    assert_eq!(NoClaimFlags::flag_names().len(), 6);
    assert_eq!(NoClaimFlags::new(), NoClaimFlags::FALSE);
}

#[test]
fn core_refusal_catalogue_matches_all_six_gate_blast_01_refusals_and_fixtures() {
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw_reg).expect("parse refusals registry");

    for (code_str, expected_exit) in [
        ("FQUARRY-REF-117", 3u8),
        ("FQUARRY-REF-439", 8u8),
        ("FQUARRY-REF-815", 7u8),
        ("FQUARRY-REF-816", 4u8),
        ("FQUARRY-REF-817", 6u8),
        ("FQUARRY-REF-818", 4u8),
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

    let fix_dir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-blast-01");
    for name in [
        "blast-01-ref-boundaries.toml",
        "blast-02-ka16-window-4ms.toml",
        "blast-03-ka16-window-separated.toml",
        "blast-04-ka16-window-uncertainty.toml",
        "blast-05-ka16-airblast-basis.toml",
        "blast-06-ka16-flyrock-protrusion.toml",
        "blast-07-ka16-method-instrument.toml",
        "blast-08-extraction-closure.toml",
        "blast-09-extraction-negatives.toml",
    ] {
        let content = fs::read_to_string(fix_dir.join(name))
            .unwrap_or_else(|e| panic!("missing fixture `{name}`: {e}"));
        assert!(content.contains("synthetic = true"));
    }
}
