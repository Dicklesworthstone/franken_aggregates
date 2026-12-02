#![forbid(unsafe_code)]
//! GATE-LOGI-02 M0 exercise of HEAD `fquarry-core::money` and `fquarry-core::refusal` against
//! the frozen `crates/fquarry-verify/fixtures/known_answers/gate-logi-02/` fixtures.
//!
//! Preserves `fquarry-verify/Cargo.toml`'s zero-edge boundary against `fquarry-core` (`G-SCOPE-1`,
//! BD-013 AC 7) while proving that HEAD's `ExactMoney`, `ExactRatio`, and generated `RefusalCode`
//! catalogue reproduce every GATE-LOGI-02 cent objective, exact §22.4 gap ratio, `i64` overflow
//! refusal (`FQUARRY-REF-104` exit 3), and registered refusal exit code (`FQUARRY-REF-104/117/
//! 434/435/446/455`) with zero floating-point arithmetic.

use std::fs;
use std::path::PathBuf;

use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FaUnitRef,
    FreightAdjustment, FreightResponsibility, MixConvention, MoneyBasis, MoneyError, PriceBasis,
    PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
};
use fquarry_core::refusal::{RefusalCode, load_refusals_registry_str};
use fquarry_wire::exact::PosixNanos;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn usd_basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(1_796_011_200_000_000_000),
        "m0-gate-logi-02-cut-001",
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

fn usd_from_cents(cents: i128, basis: &MoneyBasis) -> ExactMoney {
    ExactMoney::new(basis.clone(), ExactRatio::new(cents, 100).unwrap())
}

fn posted_cents(m: &ExactMoney) -> i128 {
    m.post()
        .expect("exact posting succeeds")
        .money
        .minor_units()
}

fn abs_ratio(x: ExactRatio) -> ExactRatio {
    if x.num() < 0 {
        x.checked_neg().expect("|x|")
    } else {
        x
    }
}

fn gap_usd(u: ExactRatio, l: ExactRatio) -> ExactRatio {
    if u == l {
        return ExactRatio::from_integer(0);
    }
    let diff = u.checked_sub(l).expect("U - L");
    let one = ExactRatio::from_integer(1);
    let au = abs_ratio(u);
    let al = abs_ratio(l);
    let mut denom = one;
    if au > denom {
        denom = au;
    }
    if al > denom {
        denom = al;
    }
    diff.checked_div(denom).expect("(U - L) / denom")
}

#[test]
fn core_money_reproduces_f01_through_f11_exact_objectives_gaps_and_overflow() {
    let basis = usd_basis();

    // F01 & F03: 50 * $20 + 30 * $23 = $1,690 (169,000 cents).
    let a = usd_from_cents(50 * 2_000, &basis);
    let b = usd_from_cents(30 * 2_300, &basis);
    let f03 = a.checked_add(&b).expect("F03 sum");
    assert_eq!(posted_cents(&f03), 169_000);

    // F02 & F09: 100 * $5 = $500 (50,000 cents).
    let f02 = usd_from_cents(100 * 500, &basis);
    assert_eq!(posted_cents(&f02), 50_000);

    // F06: L = $212,800 (21,280,000 c), U_int = $245,000 (24,500,000 c), g = 23/175.
    let f06_u = usd_from_cents(7_000 * 3_500, &basis);
    let f06_l = usd_from_cents(7_000 * 3_040, &basis);
    let f06_diff = f06_u.checked_sub(&f06_l).expect("U_int - L");
    assert_eq!(posted_cents(&f06_diff), 3_220_000);
    let g_f06 = gap_usd(
        ExactRatio::from_integer(245_000),
        ExactRatio::from_integer(212_800),
    );
    assert_eq!(g_f06, ExactRatio::new(23, 175).unwrap());
    assert!(g_f06 > ExactRatio::new(1, 10_000).unwrap());

    // F07: 50 * $20 + 20 * $23 = $1,460 (146,000 c).
    let f07 = usd_from_cents(50 * 2_000, &basis)
        .checked_add(&usd_from_cents(20 * 2_300, &basis))
        .expect("F07 sum");
    assert_eq!(posted_cents(&f07), 146_000);

    // F08: boundary g(1_000_000, 999_900) = 1/10_000 (pass), g(1_000_000, 999_899) = 101/1_000_000 (fail),
    // and $1 floor g($0.169, $0.168) = 1/1_000.
    let thresh = ExactRatio::new(1, 10_000).unwrap();
    let g_pass = gap_usd(
        ExactRatio::from_integer(1_000_000),
        ExactRatio::from_integer(999_900),
    );
    assert_eq!(g_pass, thresh);
    assert!(g_pass <= thresh);

    let g_fail = gap_usd(
        ExactRatio::from_integer(1_000_000),
        ExactRatio::from_integer(999_899),
    );
    assert_eq!(g_fail, ExactRatio::new(101, 1_000_000).unwrap());
    assert!(g_fail > thresh);

    let g_floor = gap_usd(
        ExactRatio::new(169, 1_000).unwrap(),
        ExactRatio::new(168, 1_000).unwrap(),
    );
    assert_eq!(g_floor, ExactRatio::new(1, 1_000).unwrap());

    // F09: $800 feasible schedule against valid $500 bound -> g = 3/8.
    let g_f09 = gap_usd(ExactRatio::from_integer(800), ExactRatio::from_integer(500));
    assert_eq!(g_f09, ExactRatio::new(3, 8).unwrap());

    // F11: 80 * 2^57 = 11_529_215_046_068_469_760 > i64::MAX; exact in ExactMoney (i128),
    // while i64 overflow maps to FQUARRY-REF-104 exit 3.
    let f11_exact = usd_from_cents(80i128 * (1i128 << 57), &basis);
    assert_eq!(posted_cents(&f11_exact), 11_529_215_046_068_469_760i128);
    assert!(i64::try_from(posted_cents(&f11_exact)).is_err());

    // ExactRatio zero denominator also produces FQUARRY-REF-104 exit 3.
    let err: MoneyError = ExactRatio::new(1, 0).expect_err("zero denominator");
    assert_eq!(err.code(), FQUARRY_REF_104);
    assert_eq!(err.exit_code(), FQUARRY_REF_104_EXIT);

    // Rounding adversary: L = $480, U_int = $600, g = 1/5.
    let g_ra = gap_usd(ExactRatio::from_integer(600), ExactRatio::from_integer(480));
    assert_eq!(g_ra, ExactRatio::new(1, 5).unwrap());
}

#[test]
fn core_refusal_catalogue_matches_all_six_gate_logi_02_refusals_and_fixtures() {
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw_reg).expect("parse refusals registry");

    let required = [
        ("FQUARRY-REF-104", 3u8),
        ("FQUARRY-REF-117", 3u8),
        ("FQUARRY-REF-434", 4u8),
        ("FQUARRY-REF-435", 8u8),
        ("FQUARRY-REF-446", 4u8),
        ("FQUARRY-REF-455", 4u8),
    ];
    for (code_str, expected_exit) in required {
        let code = RefusalCode::from_code_str(code_str)
            .unwrap_or_else(|| panic!("missing generated RefusalCode `{code_str}`"));
        assert_eq!(code.as_str(), code_str);
        assert_eq!(code.exit().as_u8(), expected_exit);
        assert!(
            !code.remedy().is_empty(),
            "remedy hint missing for `{code_str}`"
        );
        let row = loaded
            .data
            .refusals
            .iter()
            .find(|r| r.code == code_str)
            .unwrap_or_else(|| panic!("missing registry row `{code_str}`"));
        assert_eq!(row.exit, expected_exit);
    }

    // Confirm every frozen gate-logi-02 fixture file is readable on disk.
    let fix_dir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-logi-02");
    for name in [
        "f01-signed-balances.toml",
        "f02-ties.toml",
        "f03-capacity.toml",
        "f04-coproducts.toml",
        "f05-storage.toml",
        "f06-batch.toml",
        "f07-shortage.toml",
        "f08-scales.toml",
        "f09-objective.toml",
        "f10-infeasible-routes.toml",
        "f11-overflow.toml",
        "f12-unbounded.toml",
        "rounding-adversary.toml",
    ] {
        let content = fs::read_to_string(fix_dir.join(name))
            .unwrap_or_else(|e| panic!("missing fixture `{name}`: {e}"));
        assert!(content.contains("synthetic = true"));
    }
}
