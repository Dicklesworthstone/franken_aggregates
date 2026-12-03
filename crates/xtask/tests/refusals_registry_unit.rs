//! Unit, golden App. I.3 parity, byte-stability, negative-control, and scope-check
//! integration tests for `registries/refusals.toml`, `xtask gen-refusals`, and
//! `xtask registry-check` (WP-02 / BD-007, App. H.1, App. I, §12.5, §34.4).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::registry::{
    REFUSAL_REGISTRY_ID, REFUSAL_REGISTRY_SCHEMA_VERSION, load_refusals_registry_str,
};
use fquarry_wire::envelope::{ExitCode, RefusalKind, RetryClass, ScopeKind};
use tempfile::TempDir;
use xtask::allowlist::{lookup_command, validate_command_allowlist};
use xtask::canonical::Digest;
use xtask::gen_refusals::{
    DEFAULT_GENERATED_REFUSALS_REL, DEFAULT_REFUSALS_REGISTRY_REL, EXIT_9_MANDATED_REMEDIES,
    RefusalNegativeControlId, RefusalViolationKind, build_negative_control_toml,
    expected_kind_for_number, generate_refusals_module_source,
    parse_and_validate_refusals_registry, parse_refusal_code_number,
    run_all_refusal_negative_controls, run_refusal_negative_control, status_for_refusal_exit,
};
use xtask::scope::{ScopeCheckOptions, ViolationKind, run_scope_check};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/xtask sits two levels under repository root")
        .to_path_buf()
}

/// Independently parse every `| FQUARRY-REF-nnn | ... | §... |` row from Appendix I.3
/// of `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` (never derived from the registry
/// or generator implementation; ADR-VERIFY-04, BD-007 AC #2 & #11).
fn parse_app_i3_golden_from_plan(plan_text: &str) -> BTreeMap<u16, (String, u8, String)> {
    let mut in_i3 = false;
    let mut out: BTreeMap<u16, (String, u8, String)> = BTreeMap::new();

    for line in plan_text.lines() {
        if line.starts_with("### I.3 Catalogue") {
            in_i3 = true;
            continue;
        }
        if in_i3 && line.starts_with("## ") {
            break;
        }
        if !in_i3 || !line.starts_with("| FQUARRY-REF-") {
            continue;
        }
        let cols: Vec<&str> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        assert!(
            cols.len() >= 3,
            "unexpected App. I.3 table row shape: {line}"
        );
        let code = cols[0];
        let statement = cols[1];
        let defined_in = cols[2];
        let num = parse_refusal_code_number(code)
            .unwrap_or_else(|| panic!("invalid App. I.3 code `{code}`"));
        let exit = extract_exit_from_plan_statement(statement)
            .unwrap_or_else(|| panic!("missing exit in App. I.3 row `{code}`: `{statement}`"));
        let prev = out.insert(num, (code.to_owned(), exit, defined_in.to_owned()));
        assert!(prev.is_none(), "duplicate App. I.3 row `{code}` in plan");
    }

    out
}

fn extract_exit_from_plan_statement(statement: &str) -> Option<u8> {
    let bytes = statement.as_bytes();
    for (idx, _) in statement.char_indices() {
        let rem = &statement[idx..];
        let after = rem
            .strip_prefix("Exit ")
            .or_else(|| rem.strip_prefix("exit "));
        if let Some(rest) = after {
            let prev_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric();
            if !prev_ok {
                continue;
            }
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            if !digits.is_empty() {
                return digits.parse::<u8>().ok();
            }
        }
    }
    None
}

#[test]
fn xtask_allowlist_registers_gen_refusals_and_registry_check() {
    validate_command_allowlist().expect("xtask allowlist must be valid");
    let gen_cmd = lookup_command("gen-refusals").expect("gen-refusals must be allowlisted");
    assert_eq!(gen_cmd.owner, "WP-02/BD-007");
    let chk_cmd = lookup_command("registry-check").expect("registry-check must be allowlisted");
    assert_eq!(chk_cmd.owner, "WP-02/BD-007");
}

#[test]
fn golden_app_i3_parity_and_exit_histogram_re_derived_from_plan() {
    let root = repo_root();
    let plan_text = fs::read_to_string(root.join("COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"))
        .expect("read plan constitution");
    let plan_rows = parse_app_i3_golden_from_plan(&plan_text);
    assert_eq!(
        plan_rows.len(),
        143,
        "App. I.3 in plan must hold exactly 143 unique FQUARRY-REF rows"
    );

    let raw_toml = fs::read_to_string(root.join(DEFAULT_REFUSALS_REGISTRY_REL))
        .expect("read registries/refusals.toml");
    let validated = parse_and_validate_refusals_registry(&raw_toml)
        .expect("live registries/refusals.toml must pass registry-check");

    assert_eq!(
        validated.loaded.cut.registry_id, REFUSAL_REGISTRY_ID,
        "registry_id must be `refusals`"
    );
    assert_eq!(
        validated.loaded.cut.schema_version, REFUSAL_REGISTRY_SCHEMA_VERSION,
        "schema_version must be `fquarry.refusals.v1`"
    );
    assert_eq!(validated.sorted_rows.len(), 143);

    // 1-to-1 parity between App. I.3 and registries/refusals.toml for every code, exit, and section.
    let reg_map: BTreeMap<u16, _> = validated
        .sorted_rows
        .iter()
        .map(|r| (r.numeric, r))
        .collect();
    assert_eq!(
        reg_map.keys().copied().collect::<BTreeSet<_>>(),
        plan_rows.keys().copied().collect::<BTreeSet<_>>(),
        "registries/refusals.toml code set must equal App. I.3 verbatim"
    );

    for (&num, (plan_code, plan_exit, plan_sec)) in &plan_rows {
        let reg_row = reg_map[&num];
        assert_eq!(reg_row.row.code, *plan_code);
        assert_eq!(
            reg_row.row.exit, *plan_exit,
            "exit mismatch on {plan_code}: registry={}, plan={plan_exit}",
            reg_row.row.exit
        );
        assert_eq!(
            reg_row.row.defined_in, *plan_sec,
            "defined_in section mismatch on {plan_code}"
        );
        assert_eq!(
            reg_row.row.docs,
            format!("fquarry robot-docs refusal {plan_code}")
        );
        assert_eq!(
            Some(reg_row.row.kind),
            expected_kind_for_number(num),
            "App. I.2 block-to-kind mismatch on {plan_code}"
        );
        assert_eq!(
            Some(reg_row.status),
            status_for_refusal_exit(reg_row.exit),
            "G-ENV-1 status-to-exit agreement violated on {plan_code}"
        );
    }

    // Exact exit histogram asserted by BD-007 AC #2 & #11.
    let expected_histogram = BTreeMap::from([
        (2u8, 2usize),
        (3, 35),
        (4, 39),
        (5, 4),
        (6, 15),
        (7, 21),
        (8, 24),
        (9, 3),
    ]);
    assert_eq!(validated.exit_histogram, expected_histogram);
    assert_eq!(
        validated.exit_histogram.values().sum::<usize>(),
        143,
        "exit counts must sum to 143"
    );

    // Exact exit-2 set (492, 501) and exit-9 set (310, 508, 606).
    let exit_2_nums: Vec<u16> = validated
        .sorted_rows
        .iter()
        .filter(|r| r.row.exit == 2)
        .map(|r| r.numeric)
        .collect();
    assert_eq!(exit_2_nums, vec![492, 501]);

    let exit_9_nums: Vec<u16> = validated
        .sorted_rows
        .iter()
        .filter(|r| r.row.exit == 9)
        .map(|r| r.numeric)
        .collect();
    assert_eq!(exit_9_nums, vec![310, 508, 606]);

    // Exact exit-9 mandated read-side status remedies (§12.5, INV-SURF-3, BD-007 AC #4).
    for &(num, expected_route, expected_remedy) in EXIT_9_MANDATED_REMEDIES {
        let row = &reg_map[&num].row;
        assert_eq!(row.exit, 9);
        assert_eq!(row.retry, RetryClass::ReconcileOriginalIdentity);
        assert_eq!(row.remedy_route, expected_route);
        assert_eq!(row.remedy, expected_remedy);
    }

    // Specific codes called out by BD-007 AC #6, #11, #13:
    // - 239 (exit 8, §13.6) and 492 (exit 2, §12.5)
    assert_eq!(reg_map[&239].row.exit, 8);
    assert_eq!(reg_map[&239].row.defined_in, "§13.6");
    assert_eq!(reg_map[&492].row.exit, 2);
    assert_eq!(reg_map[&492].row.defined_in, "§12.5");
    assert_eq!(reg_map[&492].row.kind, RefusalKind::Usage);

    // - BD-008 fquarry-ledger six codes (231/6, 232/8, 235/5, 267/8, 306/6, 310/9) + 238/4
    for (num, expected_exit) in [
        (231u16, 6u8),
        (232, 8),
        (235, 5),
        (238, 4),
        (267, 8),
        (306, 6),
        (310, 9),
        // BD-003, BD-004, BD-005, BD-006, BD-019.01
        (101, 3),
        (102, 3),
        (103, 3),
        (104, 3),
        (201, 3),
        (202, 3),
        (203, 6),
        (205, 8),
        (234, 8),
        (269, 7),
        (309, 4),
        (491, 8),
        (533, 4),
    ] {
        assert_eq!(
            reg_map[&num].row.exit, expected_exit,
            "golden code FQUARRY-REF-{num} exit mismatch"
        );
    }
}

#[test]
fn regeneration_is_byte_stable_comment_neutral_and_matches_committed_generated_rs() {
    let root = repo_root();
    let raw_toml = fs::read_to_string(root.join(DEFAULT_REFUSALS_REGISTRY_REL))
        .expect("read registries/refusals.toml");

    let run1 = parse_and_validate_refusals_registry(&raw_toml).expect("first load");
    let run2 = parse_and_validate_refusals_registry(&raw_toml).expect("second load");

    let src1 = generate_refusals_module_source(&run1);
    let src2 = generate_refusals_module_source(&run2);
    assert_eq!(src1, src2, "double regeneration must be byte-identical");
    assert_eq!(
        Digest::of_bytes(src1.as_bytes()),
        Digest::of_bytes(src2.as_bytes())
    );
    assert_eq!(run1.loaded.cut, run2.loaded.cut);

    // Whitespace- and comment-only TOML edits preserve RegistryCutRef and generated.rs bytes.
    let commented =
        format!("# Extra comment line for neutrality check\n\n{raw_toml}\n# Trailing\n");
    let run_commented =
        parse_and_validate_refusals_registry(&commented).expect("commented registry loads");
    assert_eq!(run_commented.loaded.cut, run1.loaded.cut);
    assert_eq!(generate_refusals_module_source(&run_commented), src1);

    // Direct load through fquarry_core::registry produces the exact embedded canonical digest.
    let direct = load_refusals_registry_str(&raw_toml).expect("direct registry loader");
    let digest_line = format!(
        "pub const REFUSAL_REGISTRY_CANONICAL_DIGEST: &str =\n    \"{}\";",
        direct.cut.content_digest.as_str()
    );
    assert!(
        src1.contains(&digest_line),
        "generated.rs must embed exact RegistryCutRef.content_digest"
    );

    // Committed crates/fquarry-core/src/refusal/generated.rs matches generator output byte-for-byte.
    let committed_path = root.join(DEFAULT_GENERATED_REFUSALS_REL);
    let committed = fs::read_to_string(&committed_path)
        .expect("read crates/fquarry-core/src/refusal/generated.rs");
    assert_eq!(
        committed, src1,
        "committed crates/fquarry-core/src/refusal/generated.rs drifted from xtask gen-refusals"
    );
}

#[test]
fn all_five_registry_check_negative_controls_fail_with_expected_kind() {
    let root = repo_root();
    let raw_toml = fs::read_to_string(root.join(DEFAULT_REFUSALS_REGISTRY_REL))
        .expect("read registries/refusals.toml");

    let suite = run_all_refusal_negative_controls(&raw_toml)
        .expect("negative-control suite runs against valid live registry");
    assert!(suite.live_registry_valid);
    assert!(suite.all_controls_detected);
    assert_eq!(suite.exit_code, 0);
    assert_eq!(suite.controls.len(), 5);

    for outcome in &suite.controls {
        assert!(
            outcome.rejected_as_expected,
            "control {} failed to reject with {:?}",
            outcome.control_id, outcome.expected_violation
        );
        assert_eq!(outcome.exit_code, 8);
        assert_eq!(outcome.refusal_code, "FQUARRY-REF-534");
    }

    // Exercise individual negative control variants + extra edge cases.
    let base = load_refusals_registry_str(&raw_toml)
        .expect("load base registry")
        .data;

    for cid in RefusalNegativeControlId::ALL {
        let mutated_toml = build_negative_control_toml(&base, cid).expect("build mutated TOML");
        let errs = parse_and_validate_refusals_registry(&mutated_toml)
            .expect_err("mutated negative control must fail validation");
        assert!(
            errs.iter().any(|v| v.kind == cid.expected_violation()),
            "control {} missing expected violation {:?}; got {:?}",
            cid.as_str(),
            cid.expected_violation(),
            errs
        );
        let outcome = run_refusal_negative_control(&base, cid).expect("single control");
        assert!(outcome.rejected_as_expected);
    }

    // Extra NC1: exit 0 and exit 10 rejected.
    for bad_exit in [0u8, 1, 10] {
        let mut m = base.clone();
        m.refusals[0].exit = bad_exit;
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::ForbiddenExitCode),
            "exit {bad_exit} must fail with ForbiddenExitCode"
        );
    }

    // Extra NC3: code outside 100..=899 (e.g. FQUARRY-REF-950) rejected.
    {
        let mut m = base.clone();
        m.refusals[0].code = "FQUARRY-REF-950".to_owned();
        m.refusals[0].docs = "fquarry robot-docs refusal FQUARRY-REF-950".to_owned();
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::CodeOutsideBlock)
        );
    }

    // Extra NC4: mutating FQUARRY-REF-508 remedy to doctor --json OR changing 606 retry fails.
    {
        let mut m = base.clone();
        let row508 = m
            .refusals
            .iter_mut()
            .find(|r| r.code == "FQUARRY-REF-508")
            .unwrap();
        row508.remedy = "fquarry doctor --json".to_owned();
        row508.remedy_route = "doctor".to_owned();
        row508.remedy_args.clear();
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::InvalidExit9Remedy)
        );
    }
    {
        let mut m = base.clone();
        let row606 = m
            .refusals
            .iter_mut()
            .find(|r| r.code == "FQUARRY-REF-606")
            .unwrap();
        row606.retry = RetryClass::FixInputAndRetry;
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::InvalidExit9Remedy)
        );
    }

    // Extra NC5: sneaky free-text interpolation without declaring in remedy_args (`{why}`, `;`, `$WHY`, `--message <msg>`).
    for sneaky_remedy in [
        "fquarry doctor --json --reason {why}",
        "fquarry doctor --json; echo pwned",
        "fquarry doctor --json --note $UNTRUSTED",
        "fquarry doctor --json --message <msg>",
    ] {
        let mut m = base.clone();
        let row = m
            .refusals
            .iter_mut()
            .find(|r| r.code == "FQUARRY-REF-235")
            .unwrap();
        row.remedy = sneaky_remedy.to_owned();
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::FreeTextRemedyInterpolation),
            "sneaky remedy `{sneaky_remedy}` must fail with FreeTextRemedyInterpolation; got {errs:?}"
        );
    }

    // Extra NC5: exit-9 read-only scope check.
    {
        let mut m = base.clone();
        let row310 = m
            .refusals
            .iter_mut()
            .find(|r| r.code == "FQUARRY-REF-310")
            .unwrap();
        row310.remedy_scope = ScopeKind::SimMandate;
        let toml = toml::to_string(&m).unwrap();
        let errs = parse_and_validate_refusals_registry(&toml).unwrap_err();
        assert!(
            errs.iter()
                .any(|v| v.kind == RefusalViolationKind::InvalidExit9Remedy)
        );
    }
}

fn copy_file(src: &Path, dst: &Path) {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).expect("create parent dirs");
    }
    fs::copy(src, dst).expect("copy file");
}

#[test]
fn scope_check_validates_live_refusals_and_catches_generated_rs_drift() {
    let root = repo_root();
    let tmp = TempDir::new().expect("create tempdir");
    let dst = tmp.path();

    // Minimal clean workspace tree with live scope.toml, verbs.toml, refusals.toml, and generated.rs.
    fs::write(
        dst.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/fquarry-wire\", \"crates/fquarry-core\"]\nexclude = [\"ingest\", \"mcp\", \"oracle\"]\nresolver = \"3\"\n",
    )
    .unwrap();
    fs::write(
        dst.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\n",
    )
    .unwrap();
    fs::create_dir_all(dst.join("crates/fquarry-wire/src")).unwrap();
    fs::write(
        dst.join("crates/fquarry-wire/Cargo.toml"),
        "[package]\nname = \"fquarry-wire\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(dst.join("crates/fquarry-wire/src/lib.rs"), "").unwrap();

    fs::create_dir_all(dst.join("crates/fquarry-core/src")).unwrap();
    fs::write(
        dst.join("crates/fquarry-core/Cargo.toml"),
        "[package]\nname = \"fquarry-core\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\nfquarry-wire = { path = \"../fquarry-wire\" }\n",
    )
    .unwrap();
    fs::write(dst.join("crates/fquarry-core/src/lib.rs"), "").unwrap();

    copy_file(
        &root.join("registries/scope.toml"),
        &dst.join("registries/scope.toml"),
    );
    copy_file(
        &root.join("registries/verbs.toml"),
        &dst.join("registries/verbs.toml"),
    );
    copy_file(
        &root.join(DEFAULT_REFUSALS_REGISTRY_REL),
        &dst.join(DEFAULT_REFUSALS_REGISTRY_REL),
    );
    copy_file(
        &root.join(DEFAULT_GENERATED_REFUSALS_REL),
        &dst.join(DEFAULT_GENERATED_REFUSALS_REL),
    );

    let clean_env = BTreeMap::from([("LANG".to_owned(), "C".to_owned())]);
    let make_opts = || {
        let mut opts = ScopeCheckOptions::bootstrap(dst.to_path_buf(), clean_env.clone());
        opts.runner_kind_raw = "RchWorker".to_owned();
        opts.runner_host = "vmi1153651".to_owned();
        opts
    };
    let report = run_scope_check(&make_opts());
    assert_eq!(
        report.exit_code, 0,
        "clean tree with live refusals.toml + generated.rs must pass check-allowlist; violations={:?}",
        report.violations
    );
    assert!(report.violations.is_empty());
    let manifest = &report.evidence.as_ref().unwrap().build_manifest;
    assert!(
        manifest
            .generated_sources
            .iter()
            .any(|p| p.path == DEFAULT_GENERATED_REFUSALS_REL),
        "CleanBuildManifest.generated_sources must track refusal/generated.rs"
    );

    // Mutate 1 byte of generated.rs -> must fail with MutatedUntrackedGeneratedSource.
    let gen_path = dst.join(DEFAULT_GENERATED_REFUSALS_REL);
    let orig = fs::read_to_string(&gen_path).unwrap();
    fs::write(&gen_path, format!("{orig}\n// drifted comment\n")).unwrap();

    let drifted = run_scope_check(&make_opts());
    assert_eq!(drifted.exit_code, 8);
    assert!(
        drifted
            .violations
            .iter()
            .any(|v| v.kind == ViolationKind::MutatedUntrackedGeneratedSource),
        "drifted generated.rs must trigger MutatedUntrackedGeneratedSource; got {:?}",
        drifted.violations
    );

    // Restore generated.rs, then mutate refusals.toml to exit 1 -> must fail with UnparseableRefusalRemedy.
    fs::write(&gen_path, &orig).unwrap();
    let bad_toml = fs::read_to_string(dst.join(DEFAULT_REFUSALS_REGISTRY_REL))
        .unwrap()
        .replacen("exit = 3", "exit = 1", 1);
    fs::write(dst.join(DEFAULT_REFUSALS_REGISTRY_REL), bad_toml).unwrap();

    let bad_report = run_scope_check(&make_opts());
    assert_eq!(bad_report.exit_code, 8);
    assert!(
        bad_report
            .violations
            .iter()
            .any(|v| v.kind == ViolationKind::UnparseableRefusalRemedy),
        "exit=1 in refusals.toml must trigger UnparseableRefusalRemedy; got {:?}",
        bad_report.violations
    );

    // Also verify status_for_refusal_exit rejects ExitCode::Ok.
    assert_eq!(status_for_refusal_exit(ExitCode::Ok), None);
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerRefusalDocsFile {
    schema: String,
    refusals: Vec<OwnerRefusalDocRow>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct OwnerRefusalDocRow {
    code: String,
    kind: RefusalKind,
    exit: u8,
    meaning: String,
    retry: RetryClass,
    docs: String,
    defined_in: String,
}

/// Bidirectional binding check between BD-007's `registries/refusals.toml` and the owner's
/// `registries/refusal_docs.toml` (BoldSpring #41829): verifies zero missing/extra codes in
/// either direction and exact equality across `code`, `kind`, `exit`, `retry`, `defined_in`,
/// and `docs`.
fn compare_refusals_with_owner_docs(
    refusals_toml: &str,
    owner_docs_toml: &str,
) -> Result<(), Vec<String>> {
    let validated = parse_and_validate_refusals_registry(refusals_toml)
        .map_err(|errs| vec![format!("refusals.toml invalid: {errs:?}")])?;
    let owner: OwnerRefusalDocsFile = toml::from_str(owner_docs_toml)
        .map_err(|e| vec![format!("refusal_docs.toml invalid: {e}")])?;

    let mut diffs = Vec::new();
    if owner.schema != "fquarry.refusal-docs.v1" {
        diffs.push(format!(
            "unexpected refusal_docs.toml schema `{}`; expected `fquarry.refusal-docs.v1`",
            owner.schema
        ));
    }

    let mine: BTreeMap<&str, _> = validated
        .sorted_rows
        .iter()
        .map(|r| (r.row.code.as_str(), &r.row))
        .collect();
    let mut theirs: BTreeMap<&str, &OwnerRefusalDocRow> = BTreeMap::new();
    for row in &owner.refusals {
        if row.meaning.trim().is_empty() {
            diffs.push(format!(
                "empty meaning for `{}` in refusal_docs.toml",
                row.code
            ));
        }
        if theirs.insert(row.code.as_str(), row).is_some() {
            diffs.push(format!(
                "duplicate code `{}` in refusal_docs.toml",
                row.code
            ));
        }
    }

    for code in theirs.keys() {
        if !mine.contains_key(code) {
            diffs.push(format!("missing code `{code}` in registries/refusals.toml"));
        }
    }
    for code in mine.keys() {
        if !theirs.contains_key(code) {
            diffs.push(format!(
                "extra code `{code}` absent from registries/refusal_docs.toml"
            ));
        }
    }

    for (&code, m) in &mine {
        let Some(t) = theirs.get(code) else {
            continue;
        };
        if m.kind != t.kind {
            diffs.push(format!(
                "{code}: kind mismatch (refusals={:?} vs refusal_docs={:?})",
                m.kind, t.kind
            ));
        }
        if m.exit != t.exit {
            diffs.push(format!(
                "{code}: exit mismatch (refusals={} vs refusal_docs={})",
                m.exit, t.exit
            ));
        }
        if m.retry != t.retry {
            diffs.push(format!(
                "{code}: retry mismatch (refusals={:?} vs refusal_docs={:?})",
                m.retry, t.retry
            ));
        }
        if m.defined_in != t.defined_in {
            diffs.push(format!(
                "{code}: defined_in mismatch (refusals={} vs refusal_docs={})",
                m.defined_in, t.defined_in
            ));
        }
        if m.docs != t.docs {
            diffs.push(format!(
                "{code}: docs mismatch (refusals={} vs refusal_docs={})",
                m.docs, t.docs
            ));
        }
    }

    if diffs.is_empty() { Ok(()) } else { Err(diffs) }
}

#[test]
fn binding_against_owner_refusal_docs_toml() {
    let root = repo_root();
    let owner_path = std::env::var_os("FQUARRY_OWNER_REFUSAL_DOCS")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("registries/refusal_docs.toml"));

    let owner_raw = fs::read_to_string(&owner_path).unwrap_or_else(|err| {
        panic!(
            "strict binding check failed: required owner registry `{}` is absent or unreadable: {err}",
            owner_path.display()
        )
    });
    let refusals_raw = fs::read_to_string(root.join(DEFAULT_REFUSALS_REGISTRY_REL))
        .expect("read registries/refusals.toml");
    if let Err(diffs) = compare_refusals_with_owner_docs(&refusals_raw, &owner_raw) {
        panic!(
            "registries/refusals.toml disagrees with `{}` ({} diffs):\n{}",
            owner_path.display(),
            diffs.len(),
            diffs.join("\n")
        );
    }
}

#[test]
fn owner_refusal_docs_binding_helper_checks_all_fields_and_both_directions() {
    let refusals_raw = fs::read_to_string(repo_root().join(DEFAULT_REFUSALS_REGISTRY_REL))
        .expect("read registries/refusals.toml");
    let validated = parse_and_validate_refusals_registry(&refusals_raw).expect("valid refusals");

    // Build an exact matching synthetic refusal_docs.toml from the validated rows.
    let mut owner_buf = String::from("schema = \"fquarry.refusal-docs.v1\"\n");
    for item in &validated.sorted_rows {
        let r = &item.row;
        let kind_str = serde_json::to_value(r.kind).unwrap();
        let retry_str = serde_json::to_value(r.retry).unwrap();
        owner_buf.push_str(&format!(
            "\n[[refusals]]\ncode = {:?}\nkind = {}\nexit = {}\nmeaning = {:?}\nretry = {}\ndocs = {:?}\ndefined_in = {:?}\n",
            r.code,
            kind_str,
            r.exit,
            r.statement,
            retry_str,
            r.docs,
            r.defined_in
        ));
    }

    compare_refusals_with_owner_docs(&refusals_raw, &owner_buf)
        .expect("exact matching refusal_docs.toml must pass bidirectional binding check");

    // Planted negative 1: exit mismatch.
    let bad_exit = owner_buf.replacen("exit = 3", "exit = 8", 1);
    let errs = compare_refusals_with_owner_docs(&refusals_raw, &bad_exit)
        .expect_err("exit mismatch must fail");
    assert!(errs.iter().any(|e| e.contains("exit mismatch")));

    // Planted negative 2: retry mismatch.
    let bad_retry = owner_buf.replacen(
        "retry = \"fix_input_and_retry\"",
        "retry = \"escalate_to_owner\"",
        1,
    );
    let errs = compare_refusals_with_owner_docs(&refusals_raw, &bad_retry)
        .expect_err("retry mismatch must fail");
    assert!(errs.iter().any(|e| e.contains("retry mismatch")));

    // Planted negative 3: kind mismatch.
    let bad_kind = owner_buf.replacen("kind = \"domain_law\"", "kind = \"gym\"", 1);
    let errs = compare_refusals_with_owner_docs(&refusals_raw, &bad_kind)
        .expect_err("kind mismatch must fail");
    assert!(errs.iter().any(|e| e.contains("kind mismatch")));

    // Planted negative 4: missing row in refusal_docs.toml.
    let missing_last_idx = owner_buf.rfind("\n[[refusals]]").unwrap();
    let truncated = &owner_buf[..missing_last_idx];
    let errs = compare_refusals_with_owner_docs(&refusals_raw, truncated)
        .expect_err("missing code in refusal_docs.toml must fail");
    assert!(errs.iter().any(|e| e.contains("extra code")));

    // Planted negative 5: extra row in refusal_docs.toml absent from refusals.toml.
    let with_extra = format!(
        "{owner_buf}\n[[refusals]]\ncode = \"FQUARRY-REF-899\"\nkind = \"plant_and_quality\"\nexit = 3\nmeaning = \"extra\"\nretry = \"fix_input_and_retry\"\ndocs = \"fquarry robot-docs refusal FQUARRY-REF-899\"\ndefined_in = \"§18.6\"\n"
    );
    let errs = compare_refusals_with_owner_docs(&refusals_raw, &with_extra)
        .expect_err("extra code in refusal_docs.toml must fail");
    assert!(errs.iter().any(|e| e.contains("missing code")));
}

#[test]
fn e2e_bd007_script_passes_all_154_hash_linked_steps_and_bundle_negatives() {
    let root = repo_root();
    let script = root.join("tests/e2e/bd-007.sh");
    assert!(script.is_file(), "missing {}", script.display());

    let out_dir = TempDir::new().expect("create bd-007 e2e output dir");
    let step_log = out_dir.path().join("step_log.jsonl");

    let self_bin = std::env::current_exe().expect("locate current test executable");
    let output = std::process::Command::new("bash")
        .arg(&script)
        .current_dir(&root)
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("BD007_SELF_TEST_BIN", &self_bin)
        .env("BD007_ISOLATE_CARGO_TARGET", "1")
        .env("BD007_RUN_ID", "bd-007-unit-verify")
        .env("BD007_OUT_DIR", out_dir.path())
        .env("BD007_STEP_LOG", &step_log)
        .output()
        .expect("execute tests/e2e/bd-007.sh");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "tests/e2e/bd-007.sh failed (status={:?})\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains("154/154 hash-linked steps verified"),
        "expected 154/154 pass summary in stdout, got:\n{stdout}"
    );

    let log_text = fs::read_to_string(&step_log).expect("read step_log.jsonl");
    let line_count = log_text.lines().count();
    assert_eq!(
        line_count, 154,
        "step_log.jsonl must contain exactly 154 hash-linked step records"
    );
}
