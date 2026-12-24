//! Constant-binding parity tests verifying that every `FQUARRY-REF-*` constant and
//! domain error emitter already on `HEAD` matches the generated `fquarry_core::refusal`
//! catalogue (`RefusalCode` string, exit code, status, and remedy), plus planted
//! negative controls (WP-02 / BD-007 AC #6 & #13).

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::authz::arbiter::ArbiterError;
use fquarry_core::authz::lane::LaneSelectionError;
use fquarry_core::authz::obligation::PackError;
use fquarry_core::contract::authority::AuthorityError;
use fquarry_core::contract::obligation::ObligationError;
use fquarry_core::contract::uncertainty::UncertaintyError;
use fquarry_core::contract::{
    ClaimError, EconomicEventError, EvaluationDesign, EvaluationMismatch, EvidenceValueError,
    FQUARRY_REF_101, FQUARRY_REF_201, FQUARRY_REF_203, FQUARRY_REF_234, FQUARRY_REF_307,
};
use fquarry_core::data_contract::rider::{
    FQUARRY_REF_269, FQUARRY_REF_269_EXIT, FQUARRY_REF_269_REMEDY,
};
use fquarry_core::money::{FQUARRY_REF_104, FQUARRY_REF_104_EXIT, MoneyError};
use fquarry_core::refusal::{
    REFUSAL_CODE_COUNT, REFUSAL_REGISTRY_CANONICAL_DIGEST, REFUSAL_REGISTRY_SCHEMA_VERSION,
    RefusalCode,
};
use fquarry_core::registry::load_refusals_registry_str;
use fquarry_core::time::{FQUARRY_REF_205, FQUARRY_REF_309, TimeError};
use fquarry_core::units::{FQUARRY_REF_102, FQUARRY_REF_103, UnitsError};
use fquarry_wire::{
    FQUARRY_REF_491, FQUARRY_REF_491_EXIT, FQUARRY_REF_491_NEXT_ACTION, WireError, WireErrorKind,
};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/fquarry-core sits two levels under repository root")
        .to_path_buf()
}

/// Pure binding verification predicate checked on every positive constant and planted negative.
fn check_constant_binding(
    emitted_code: &str,
    emitted_exit: u8,
    emitted_remedy: Option<&str>,
) -> Result<RefusalCode, String> {
    let resolved = RefusalCode::from_code_str(emitted_code)
        .ok_or_else(|| format!("emitted code `{emitted_code}` is not registered in RefusalCode"))?;
    if resolved.as_str() != emitted_code {
        return Err(format!(
            "code string mismatch: emitted `{emitted_code}`, registered `{}`",
            resolved.as_str()
        ));
    }
    let registered_exit = resolved.exit().as_u8();
    if registered_exit != emitted_exit {
        return Err(format!(
            "exit mismatch for `{emitted_code}`: emitted exit {emitted_exit}, registered exit {registered_exit}"
        ));
    }
    if !resolved.status().matches_exit(resolved.exit()) {
        return Err(format!(
            "G-ENV-1 status-to-exit mismatch for `{emitted_code}`: status={:?}, exit={:?}",
            resolved.status(),
            resolved.exit()
        ));
    }
    if let Some(remedy) = emitted_remedy
        && resolved.remedy() != remedy
    {
        return Err(format!(
            "remedy mismatch for `{emitted_code}`: emitted `{remedy}`, registered `{}`",
            resolved.remedy()
        ));
    }
    Ok(resolved)
}

#[test]
fn fquarry_wire_491_constant_and_error_match_generated_registry_row() {
    let code = check_constant_binding(
        FQUARRY_REF_491,
        FQUARRY_REF_491_EXIT,
        Some(FQUARRY_REF_491_NEXT_ACTION),
    )
    .expect("fquarry-wire FQUARRY_REF_491 must match generated RefusalCode::Ref491");
    assert_eq!(code, RefusalCode::Ref491);
    assert_eq!(code.as_u16(), 491);
    assert_eq!(code.exit().as_u8(), 8);

    let wire_err = WireError::new(
        WireErrorKind::EnvelopeContractViolation,
        "binding parity probe",
    );
    let err_code = check_constant_binding(
        &wire_err.code,
        wire_err.exit_code,
        Some(&wire_err.next_action),
    )
    .expect("WireError payload must match generated RefusalCode::Ref491");
    assert_eq!(err_code, RefusalCode::Ref491);
}

#[test]
fn bd004_bd005_bd006_and_bd019_01_core_emitters_match_generated_registry_rows() {
    // BD-004: fquarry-core::units (102/3, 103/3) and UnitsError variants.
    assert_eq!(
        check_constant_binding(FQUARRY_REF_102, 3, None).unwrap(),
        RefusalCode::Ref102
    );
    assert_eq!(
        check_constant_binding(FQUARRY_REF_103, 3, None).unwrap(),
        RefusalCode::Ref103
    );
    for err in [
        UnitsError::MissingBasis("missing"),
        UnitsError::IncompatibleBasis("mismatch"),
        UnitsError::InvalidMoisture("invalid"),
        UnitsError::UnqualifiedConversion("unqualified"),
        UnitsError::Arithmetic(MoneyError::Overflow),
    ] {
        check_constant_binding(err.code(), err.exit_code(), None)
            .unwrap_or_else(|msg| panic!("UnitsError::{err:?} binding failed: {msg}"));
    }

    // BD-004: fquarry-core::time (205/8, 309/4) and TimeError variants.
    assert_eq!(
        check_constant_binding(FQUARRY_REF_205, 8, None).unwrap(),
        RefusalCode::Ref205
    );
    assert_eq!(
        check_constant_binding(FQUARRY_REF_309, 4, None).unwrap(),
        RefusalCode::Ref309
    );
    for err in [
        TimeError::Unverified("unverified"),
        TimeError::Invalid("invalid".to_owned()),
        TimeError::Incomplete,
    ] {
        check_constant_binding(err.code(), err.exit_code(), None)
            .unwrap_or_else(|msg| panic!("TimeError::{err:?} binding failed: {msg}"));
    }

    // BD-005: fquarry-core::money (104/3) and MoneyError variants.
    assert_eq!(
        check_constant_binding(FQUARRY_REF_104, FQUARRY_REF_104_EXIT, None).unwrap(),
        RefusalCode::Ref104
    );
    for err in [
        MoneyError::ZeroDenominator,
        MoneyError::Overflow,
        MoneyError::InvalidBasis("invalid"),
        MoneyError::IncompatibleBasis,
        MoneyError::QuantityBasisMismatch,
        MoneyError::UnknownRoundingPolicy,
        MoneyError::InvalidAllocation("invalid"),
    ] {
        check_constant_binding(err.code(), err.exit_code(), None)
            .unwrap_or_else(|msg| panic!("MoneyError::{err:?} binding failed: {msg}"));
    }

    // BD-006: fquarry-core::contract (101/3, 201/3, 202/3, 203/6, 234/8, 307/7) and ClaimError.
    for (c, exit, expected) in [
        (FQUARRY_REF_101, 3u8, RefusalCode::Ref101),
        (FQUARRY_REF_201, 3, RefusalCode::Ref201),
        ("FQUARRY-REF-202", 3, RefusalCode::Ref202),
        (FQUARRY_REF_203, 6, RefusalCode::Ref203),
        (FQUARRY_REF_234, 8, RefusalCode::Ref234),
        (FQUARRY_REF_307, 7, RefusalCode::Ref307),
    ] {
        assert_eq!(check_constant_binding(c, exit, None).unwrap(), expected);
    }
    for err in [
        ClaimError::IncompatibleScope,
        ClaimError::DuplicateActivity,
        ClaimError::EmptyPopulation,
        ClaimError::NoNumericRepresentation,
        ClaimError::ConflictOrStale,
        ClaimError::ScopeUnavailable,
        ClaimError::InvalidWitness("bad"),
        ClaimError::Units(UnitsError::MissingBasis("missing")),
        ClaimError::Time(TimeError::Incomplete),
    ] {
        check_constant_binding(err.code(), err.exit_code(), None)
            .unwrap_or_else(|msg| panic!("ClaimError::{err:?} binding failed: {msg}"));
    }

    // BD-006: fquarry-core::contract::authority (301/7, 302/6, 303/7, 304/6, 305/7, 307/7).
    for err in [
        AuthorityError::WorldEffectDenied,
        AuthorityError::StaleBasis("stale"),
        AuthorityError::MandateUnavailable("missing"),
        AuthorityError::Invalid("invalid"),
        AuthorityError::SharedResourceUnavailable,
        AuthorityError::ObligationEvidenceRequired,
        AuthorityError::ScopeUnavailable,
    ] {
        check_constant_binding(err.code(), err.exit_code(), None)
            .unwrap_or_else(|msg| panic!("AuthorityError::{err:?} binding failed: {msg}"));
    }

    // BD-019.01: fquarry-core::data_contract::rider (269/7 + OPEN-LIC-1 remedy).
    let rider_code = check_constant_binding(
        FQUARRY_REF_269,
        FQUARRY_REF_269_EXIT,
        Some(FQUARRY_REF_269_REMEDY),
    )
    .expect("G-LIC-RIDER FQUARRY_REF_269 must match generated RefusalCode::Ref269");
    assert_eq!(rider_code, RefusalCode::Ref269);
}

/// `code()` and `exit_code()` are separate matches in these types, so an exit can still drift from
/// the code even though the code itself comes from the catalogue.
#[test]
fn every_other_core_error_type_emits_its_registered_exit() {
    let economic = [
        EconomicEventError::InvalidEvent("invalid"),
        EconomicEventError::Money(MoneyError::Overflow),
        EconomicEventError::Wire("wire".to_owned()),
    ];
    let evidence_value = [
        EvidenceValueError::InvalidModel("invalid"),
        EvidenceValueError::UnsupportedCriterion,
        EvidenceValueError::BudgetExceeded("budget"),
        EvidenceValueError::Money(MoneyError::Overflow),
    ];
    let uncertainty = [
        UncertaintyError::InvalidRoot("invalid"),
        UncertaintyError::Claim(ClaimError::ConflictOrStale),
    ];
    let obligation = [
        ObligationError::Invalid("invalid"),
        ObligationError::Integrity,
        ObligationError::WorldEffectDenied,
        ObligationError::ScopeUnavailable,
        ObligationError::StaleBasis,
    ];
    let arbiter = [
        ArbiterError::InvalidTrace("invalid"),
        ArbiterError::Overflow("overflow"),
        ArbiterError::BatchTooLargeForExactOracle {
            batch_id: "batch-1".to_owned(),
            count: 21,
        },
        ArbiterError::Wire("wire".to_owned()),
    ];
    let lane = [
        LaneSelectionError::InvalidInput("invalid"),
        LaneSelectionError::BuildOrCutMismatch("mismatch".to_owned()),
        LaneSelectionError::Wire("wire".to_owned()),
    ];
    let pack = [
        PackError::WorldEffectDenied("denied".to_owned()),
        PackError::ObligationEvidenceRequired {
            case: None,
            reason: "missing".to_owned(),
        },
        PackError::SourceCutUnavailable("cut".to_owned()),
        PackError::LegalConstraintPricedAway("priced".to_owned()),
        PackError::InvalidPack("invalid".to_owned()),
        PackError::Overflow("overflow"),
    ];
    let mismatch = [EvaluationMismatch {
        declared: EvaluationDesign::OperatorRandomizedTrial,
        supplied: EvaluationDesign::ObservationalConcordance,
    }];

    let emitted = economic
        .iter()
        .map(|e| (e.code(), e.exit_code()))
        .chain(evidence_value.iter().map(|e| (e.code(), e.exit_code())))
        .chain(uncertainty.iter().map(|e| (e.code(), e.exit_code())))
        .chain(obligation.iter().map(|e| (e.code(), e.exit_code())))
        .chain(arbiter.iter().map(|e| (e.code(), e.exit_code())))
        .chain(lane.iter().map(|e| (e.code(), e.exit_code())))
        .chain(pack.iter().map(|e| (e.code(), e.exit_code())))
        .chain(mismatch.iter().map(|e| (e.code(), e.exit_code())));
    for (code, exit) in emitted {
        check_constant_binding(code, exit, None).unwrap_or_else(|msg| panic!("{msg}"));
    }
}

/// Line numbers of quoted codes such as `"FQUARRY-REF-232"` in production code. A trailing test
/// module is left out: a test spells its expected code itself.
fn hand_written_codes(source: &str) -> Vec<usize> {
    let production = source
        .split("\n#[cfg(test)]\nmod tests {")
        .next()
        .unwrap_or(source);
    production
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            line.split("\"FQUARRY-REF-").skip(1).any(|rest| {
                rest.split_once('"').is_some_and(|(digits, _)| {
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                })
            })
        })
        .map(|(index, _)| index + 1)
        .collect()
}

fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("read source folder") {
        let path = entry.expect("read folder entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// BD-007 AC #14: every code in `fquarry-core` comes from the generated catalogue.
#[test]
fn no_hand_written_refusal_code_is_left_in_fquarry_core() {
    let source_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let generated = source_root.join("refusal/generated.rs");
    let mut files = Vec::new();
    rust_files(&source_root, &mut files);
    assert!(
        files.contains(&generated),
        "the walk must reach nested modules"
    );

    let mut left = Vec::new();
    for file in files.iter().filter(|file| **file != generated) {
        let source = fs::read_to_string(file).expect("read source file");
        for line in hand_written_codes(&source) {
            left.push(format!("{}:{line}", file.display()));
        }
    }
    assert!(left.is_empty(), "hand-written refusal codes: {left:?}");

    // Planted: a constant and a match arm are found; a comment, a remedy command and the expected
    // value of a test are not.
    let planted = "pub const PLANTED: &str = \"FQUARRY-REF-232\";\n\
                   /// Refuses with `FQUARRY-REF-232`.\n\
                   let remedy = \"fquarry robot-docs refusal FQUARRY-REF-232\";\n\
                   _ => \"FQUARRY-REF-104\",\n\
                   #[cfg(test)]\nmod tests {\n    let expected = \"FQUARRY-REF-104\";\n}\n";
    assert_eq!(hand_written_codes(planted), [1, 4]);
}

#[test]
fn bd002_and_bd008_sibling_crate_codes_are_registered_with_exact_exits() {
    // BD-002 CLI parser & xtask codes + BD-008 fquarry-ledger six codes (231/6, 232/8, 235/5,
    // 267/8, 306/6, 310/9) + 236/8, 238/4, 239/8.
    let cases: &[(&str, u8, Option<&str>)] = &[
        ("FQUARRY-REF-492", 2, Some("fquarry robot-docs verb NAME")),
        ("FQUARRY-REF-530", 8, Some("fquarry doctor --json")),
        ("FQUARRY-REF-533", 4, Some("fquarry robot-docs tour")),
        ("FQUARRY-REF-534", 8, Some("fquarry doctor --json")),
        ("FQUARRY-REF-231", 6, None),
        ("FQUARRY-REF-232", 8, None),
        ("FQUARRY-REF-235", 5, None),
        ("FQUARRY-REF-236", 8, None),
        ("FQUARRY-REF-238", 4, None),
        ("FQUARRY-REF-239", 8, None),
        ("FQUARRY-REF-267", 8, None),
        ("FQUARRY-REF-306", 6, None),
        (
            "FQUARRY-REF-310",
            9,
            Some("fquarry action status --occurrence ID"),
        ),
        (
            "FQUARRY-REF-508",
            9,
            Some("fquarry acct reconcile --slot ID --json"),
        ),
        (
            "FQUARRY-REF-606",
            9,
            Some("fquarry gym confirm status --request ID"),
        ),
    ];

    for &(code_str, exit, remedy) in cases {
        check_constant_binding(code_str, exit, remedy)
            .unwrap_or_else(|msg| panic!("sibling code binding failed: {msg}"));
    }
}

#[test]
fn negative_control_planted_wrong_exit_or_remedy_fails_binding_check() {
    // BD-007 AC #13 explicit negative control: 232 with wrong exit 6 (registered exit is 8).
    let err_232 = check_constant_binding("FQUARRY-REF-232", 6, None)
        .expect_err("planted wrong exit (232 with exit 6) must fail binding check");
    assert!(
        err_232.contains("exit mismatch"),
        "unexpected error: {err_232}"
    );

    // Wrong exit on 491 (registered exit is 8, planted 3).
    let err_491 = check_constant_binding(FQUARRY_REF_491, 3, None)
        .expect_err("planted wrong exit on 491 must fail binding check");
    assert!(err_491.contains("exit mismatch"));

    // Forbidden exit 1 on 104.
    let err_104 = check_constant_binding(FQUARRY_REF_104, 1, None)
        .expect_err("planted exit 1 on 104 must fail binding check");
    assert!(err_104.contains("exit mismatch"));

    // Unregistered code FQUARRY-REF-999.
    let err_unknown = check_constant_binding("FQUARRY-REF-999", 8, None)
        .expect_err("unregistered code must fail binding check");
    assert!(err_unknown.contains("not registered"));

    // Wrong remedy on FQUARRY-REF-269.
    let err_remedy = check_constant_binding(FQUARRY_REF_269, 7, Some("fquarry doctor --json"))
        .expect_err("wrong remedy on 269 must fail binding check");
    assert!(err_remedy.contains("remedy mismatch"));
}

#[test]
fn generated_canonical_digest_matches_live_registry_loader_cut_ref() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read live registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw).expect("load live registries/refusals.toml");

    assert_eq!(loaded.cut.schema_version, REFUSAL_REGISTRY_SCHEMA_VERSION);
    assert_eq!(
        loaded.cut.content_digest.as_str(),
        REFUSAL_REGISTRY_CANONICAL_DIGEST
    );
    assert_eq!(loaded.data.refusals.len(), REFUSAL_CODE_COUNT);
    assert_eq!(RefusalCode::ALL.len(), REFUSAL_CODE_COUNT);
    assert_eq!(RefusalCode::SPECS.len(), REFUSAL_CODE_COUNT);
}
