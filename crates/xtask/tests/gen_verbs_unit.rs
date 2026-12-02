//! Unit and negative-control tests for `xtask::gen_verbs` (`FMT-VERBS-1`, WP-01 / BD-002).
//!
//! Covers every BD-002 unit, roster, ownership, M1 admission, option-value gating,
//! drift-check, and `scope.rs` integration requirement.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;
use xtask::canonical::Digest;
use xtask::gen_verbs::{
    GenVerbsOptions, VerbsValidationKind, generate_verbs_module_source, join_verbs_with_scope,
    parse_and_validate_verbs_registry, run_gen_verbs, validate_m0_verb_roster,
};
use xtask::scope::{
    EXIT_OK, EXIT_VERIFY_FAILURE, Milestone, REFUSAL_SCOPE_DIVERGENCE, ScopeCheckOptions, VerbId,
    ViolationKind, parse_and_validate_scope, run_scope_check,
};

/// Test-owned §34.7 M0 verb roster (39 IDs; intentionally NOT imported from `xtask::gen_verbs`
/// per ADR-VERIFY-04 so tests cannot validate candidate code against its own constant).
const EXPECTED_M0_VERB_ROSTER: &[&str] = &[
    "triage",
    "next",
    "capabilities",
    "robot-docs.tour",
    "robot-docs.verb",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "doctor",
    "verify.bundle",
    "claim.show",
    "claim.explain",
    "claim.trace",
    "claim.absence",
    "unit.explain",
    "time.cut",
    "ledger.show",
    "ledger.trace",
    "ledger.verify",
    "ledger.replay",
    "forecast.lanes",
    "forecast.register",
    "forecast.due",
    "forecast.show",
    "forecast.score",
    "forecast.resolve",
    "forecast.audit",
    "data.catalog",
    "data.dialect.list",
    "data.export",
    "data.license-check",
    "data.notice",
    "data.quarantine",
    "data.verify",
    "corpus.audit",
    "corpus.build",
    "policy.rider-status",
    "action.intake",
    "action.status",
    "mirror.fetch",
];

/// Test-owned BD-002 row ownership set (10 rows; independently specified per ADR-VERIFY-04).
const EXPECTED_BD002_OWNED_VERB_IDS: &[&str] = &[
    "action.simulate",
    "capabilities",
    "doctor",
    "next",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "robot-docs.tour",
    "robot-docs.verb",
    "triage",
    "verify.bundle",
];

/// Exact BLAKE3-256 digests of the BD-001.01 `[[packages]]` section of `registries/scope.toml`
/// (from `# --- main closure` to EOF and from first `[[packages]]` to EOF), verifying byte identity.
const EXPECTED_BD001_PACKAGES_SECTION_BLAKE3: &str =
    "4b054fc3880140028609c09cd7a8e0c95515245d2e0b158c3af56407823c1d8c";
const EXPECTED_BD001_PACKAGES_ONLY_BLAKE3: &str =
    "28e6f83fa30d4c69748ed3514a030ca2e73c31ee513d846d7c99ad0030c97c41";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("xtask lives at crates/xtask")
        .to_path_buf()
}

fn minimal_valid_verbs_toml() -> &'static str {
    r#"
schema_version = "fquarry.verbs.v1"
edition = "2026.11.30-test"

[[verbs]]
id = "triage"
name = ["triage"]
binary = "fquarry"
bare_default = true
milestone = "M0"
owner = "WP-07/BD-024.03"
proof = "GATE-SURF-01"
integration_available = true
aliases = []
kind = "triage"
visibility = "public"

[verbs.schemas]
input = "fquarry.triage.request.v1"
output = "fquarry.envelope.v1"
units_basis = "none"

[verbs.worlds]
sim = true
replay = true
shadow = true
reality = true

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["public_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Triage status."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry triage --json"]

[verbs.mcp]
admitted = true
min_milestone = "M2"
tool_name = "fquarry_triage"
"#
}

fn minimal_scope_toml(milestone: &str, verbs: &[&str]) -> String {
    let verbs_lit: Vec<String> = verbs.iter().map(|v| format!("{v:?}")).collect();
    format!(
        r#"
milestone = {milestone:?}
edition = "2026.11.30-test"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = [{}]

[[packages]]
name = "fquarry-wire"
closure = "main"
unlock_milestone = "M0"
counted = true
owner = "WP-02/BD-003"
consumer = "main,ingest,mcp,oracle"
required_evidence = "GATE-SURF-02"
"#,
        verbs_lit.join(", ")
    )
}

#[test]
fn live_registries_validate_and_committed_generated_verbs_passes_check() {
    let root = repo_root();
    let mut opts = GenVerbsOptions::for_root(&root);
    opts.check_only = true;
    opts.check_roster = true;

    let report = run_gen_verbs(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "live `xtask gen-verbs --check --check-roster` failed: {:?}",
        report.errors
    );
    assert!(report.errors.is_empty());
    assert_eq!(report.active_milestone, Some(Milestone::M0));
    assert!(report.registry_digest.is_some());
    assert!(report.scope_digest.is_some());
    assert!(report.generated_table_digest.is_some());
    assert!(report.effective_version_hash.is_some());
    assert_eq!(report.executable_verb_ids.len(), 8);
    assert_eq!(
        report.external_admitted_verb_ids,
        vec!["verify.bundle".to_string()]
    );
    assert_eq!(
        report.omitted_verb_ids,
        vec!["action.simulate".to_string()],
        "M1 `action.simulate` must be omitted at M0"
    );
    assert_eq!(
        report.pending_scope_roster_ids.len(),
        EXPECTED_M0_VERB_ROSTER.len() - 9
    );

    let generated = fs::read_to_string(root.join("crates/fquarry-cli/src/generated/verbs.rs"))
        .expect("read generated verbs.rs");
    assert!(
        !generated.contains("action.simulate") && !generated.contains("\"simulate\""),
        "M1 `action.simulate` must not appear anywhere in generated M0 verbs.rs"
    );
}

#[test]
fn mutated_generated_file_fails_check_mode_with_exit_8_and_ref_534() {
    let root = repo_root();
    let tmp = TempDir::new().expect("tempdir");
    let mutated = tmp.path().join("verbs.rs");
    let original = fs::read_to_string(root.join("crates/fquarry-cli/src/generated/verbs.rs"))
        .expect("read generated verbs.rs");
    fs::write(&mutated, format!("{original}// hand edit\n")).expect("write mutated");

    let mut opts = GenVerbsOptions::for_root(&root);
    opts.out_path = mutated;
    opts.check_only = true;

    let report = run_gen_verbs(&opts);
    assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        report.refusal_code.as_deref(),
        Some(REFUSAL_SCOPE_DIVERGENCE)
    );
    assert!(
        report
            .errors
            .iter()
            .any(|e| e.contains("generated verb table drift")),
        "expected drift error, got {:?}",
        report.errors
    );
}

#[test]
fn schema_refusals_catch_every_malformed_verbs_toml_variant() {
    // 1. Unknown field
    let unknown_field = format!("{}\nunknown_top_field = true\n", minimal_valid_verbs_toml());
    let errs = parse_and_validate_verbs_registry(&unknown_field)
        .expect_err("unknown field must be refused");
    assert_eq!(errs[0].kind, VerbsValidationKind::TomlParseOrSchema);

    // 2. Missing required field (`summary`)
    let missing_required = minimal_valid_verbs_toml().replace("summary = \"Triage status.\"\n", "");
    let errs = parse_and_validate_verbs_registry(&missing_required)
        .expect_err("missing required field must be refused");
    assert_eq!(errs[0].kind, VerbsValidationKind::TomlParseOrSchema);

    // 3. Milestone outside M0..=M4
    let bad_milestone =
        minimal_valid_verbs_toml().replace("milestone = \"M0\"", "milestone = \"M5\"");
    let errs = parse_and_validate_verbs_registry(&bad_milestone)
        .expect_err("milestone M5 must be refused");
    assert_eq!(errs[0].kind, VerbsValidationKind::TomlParseOrSchema);

    // 4. Empty world mask
    let empty_worlds = minimal_valid_verbs_toml()
        .replace("sim = true", "sim = false")
        .replace("replay = true", "replay = false")
        .replace("shadow = true", "shadow = false")
        .replace("reality = true", "reality = false");
    let errs = parse_and_validate_verbs_registry(&empty_worlds)
        .expect_err("empty world mask must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::EmptyWorldMask)
    );

    // 5. Forbidden exit code 1
    let exit_one = minimal_valid_verbs_toml()
        .replace("allowed_exits = [0, 2, 4, 8]", "allowed_exits = [0, 1, 2]");
    let errs =
        parse_and_validate_verbs_registry(&exit_one).expect_err("exit code 1 must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::InvalidExitCode)
    );

    // 6. Duplicate VerbId
    let verb_block = minimal_valid_verbs_toml()
        .split_once("[[verbs]]")
        .expect("has verbs")
        .1;
    let dup_id = format!(
        "{}\n[[verbs]]{}",
        minimal_valid_verbs_toml(),
        verb_block
            .replace("name = [\"triage\"]", "name = [\"triage-two\"]")
            .replace("bare_default = true", "bare_default = false")
    );
    let errs =
        parse_and_validate_verbs_registry(&dup_id).expect_err("duplicate VerbId must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::DuplicateVerbId)
    );

    // 7. Command-path collision between distinct VerbIds
    let path_collision = format!(
        "{}\n[[verbs]]{}",
        minimal_valid_verbs_toml(),
        verb_block
            .replace("id = \"triage\"", "id = \"triage.dup\"")
            .replace("bare_default = true", "bare_default = false")
    );
    let errs = parse_and_validate_verbs_registry(&path_collision)
        .expect_err("command-path collision must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::CommandPathCollision)
    );

    // 8. Alias collision with primary path
    let alias_collision = format!(
        "{}\n[[verbs]]{}",
        minimal_valid_verbs_toml(),
        verb_block
            .replace("id = \"triage\"", "id = \"doctor\"")
            .replace("name = [\"triage\"]", "name = [\"doctor\"]")
            .replace("aliases = []", "aliases = [[\"triage\"]]")
            .replace("bare_default = true", "bare_default = false")
    );
    let errs = parse_and_validate_verbs_registry(&alias_collision)
        .expect_err("alias collision must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::CommandPathCollision)
    );

    // 9. Top-level alias pointing to an absent row
    let absent_alias = format!(
        "{}\n[[aliases]]\nalias = [\"ghost\", \"cmd\"]\ntarget_verb = \"does.not.exist\"\n",
        minimal_valid_verbs_toml()
    );
    let errs = parse_and_validate_verbs_registry(&absent_alias)
        .expect_err("alias to absent row must be refused");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::AliasToAbsentVerb)
    );
}

#[test]
fn effective_version_hash_changes_when_any_joined_row_byte_changes() {
    let scope_txt = minimal_scope_toml("M0", &["triage"]);
    let scope = parse_and_validate_scope(&scope_txt).expect("valid scope");

    let base_txt = minimal_valid_verbs_toml();
    let base_reg = parse_and_validate_verbs_registry(base_txt).expect("valid base");
    let base_proj = join_verbs_with_scope(
        &base_reg,
        &scope,
        Digest::of_bytes(base_txt.as_bytes()),
        Digest::of_bytes(scope_txt.as_bytes()),
    );

    let mutations = [
        base_txt.replace("Triage status.", "Triage status!"),
        base_txt.replace("timeout_ms = 5000", "timeout_ms = 5001"),
        base_txt.replace("WP-07/BD-024.03", "WP-07/BD-024.99"),
        base_txt.replace(
            "allowed_exits = [0, 2, 4, 8]",
            "allowed_exits = [0, 2, 4, 5, 8]",
        ),
    ];

    for mutated in mutations {
        let m_reg = parse_and_validate_verbs_registry(&mutated).expect("valid mutated");
        let m_proj = join_verbs_with_scope(
            &m_reg,
            &scope,
            Digest::of_bytes(mutated.as_bytes()),
            Digest::of_bytes(scope_txt.as_bytes()),
        );
        assert_ne!(
            base_proj.effective_version_hash, m_proj.effective_version_hash,
            "changing any joined row byte must change effective_version_hash"
        );
    }
}

#[test]
fn m0_roster_known_answer_negative_controls_and_packages_unchanged() {
    let root = repo_root();
    let scope_txt =
        fs::read_to_string(root.join("registries/scope.toml")).expect("read live scope.toml");
    let scope = parse_and_validate_scope(&scope_txt).expect("valid live scope.toml");

    // 1. Live M0 roster passes and matches the test-owned 39-ID §34.7 set directly (ADR-VERIFY-04).
    let expected_roster: BTreeSet<&str> = EXPECTED_M0_VERB_ROSTER.iter().copied().collect();
    assert_eq!(expected_roster.len(), 39);
    let actual_roster: BTreeSet<&str> = scope.verbs.iter().map(|v| v.0.as_str()).collect();
    assert_eq!(
        scope.verbs.len(),
        expected_roster.len(),
        "scope.toml M0 verbs must have zero duplicates"
    );
    assert_eq!(
        actual_roster, expected_roster,
        "scope.toml verbs must match the exact test-owned §34.7 M0 roster"
    );
    let rc = validate_m0_verb_roster(&scope);
    assert!(rc.passed, "live M0 roster must pass: {rc:?}");
    assert_eq!(rc.expected_count, expected_roster.len());
    assert_eq!(rc.actual_count, expected_roster.len());
    assert!(rc.missing_ids.is_empty());
    assert!(rc.extra_ids.is_empty());
    assert!(rc.duplicate_ids.is_empty());

    // 2. Negative control: planted `site.cockpit` (M1) fails roster check.
    let mut planted = scope.clone();
    planted.verbs.push(VerbId("site.cockpit".to_string()));
    let planted_rc = validate_m0_verb_roster(&planted);
    assert!(!planted_rc.passed);
    assert_eq!(planted_rc.extra_ids, vec!["site.cockpit".to_string()]);

    // 3. Negative control: removing one roster ID fails roster check.
    let mut removed = scope.clone();
    removed.verbs.retain(|v| v.0 != "forecast.lanes");
    let removed_rc = validate_m0_verb_roster(&removed);
    assert!(!removed_rc.passed);
    assert_eq!(removed_rc.missing_ids, vec!["forecast.lanes".to_string()]);

    // 4. Negative control: an M0 verbs.toml row NOT admitted by scope.toml stays omitted.
    let verbs_txt =
        fs::read_to_string(root.join("registries/verbs.toml")).expect("read live verbs.toml");
    let verbs_reg = parse_and_validate_verbs_registry(&verbs_txt).expect("valid live verbs.toml");
    let mut without_doctor = scope.clone();
    without_doctor.verbs.retain(|v| v.0 != "doctor");
    let joined = join_verbs_with_scope(
        &verbs_reg,
        &without_doctor,
        Digest::of_bytes(verbs_txt.as_bytes()),
        Digest::of_bytes(scope_txt.as_bytes()),
    );
    assert!(joined.executable_verbs.iter().all(|v| v.id != "doctor"));
    assert!(joined.omitted_verb_ids.contains(&"doctor".to_string()));
    let generated = generate_verbs_module_source(&joined);
    assert!(!generated.contains("id: \"doctor\""));

    // 5. BD-001.01 `[[packages]]` entries in `registries/scope.toml` remain byte-identical to BD-001.01.
    let raw_scope_bytes =
        fs::read(root.join("registries/scope.toml")).expect("read live scope.toml bytes");
    let section_marker = b"# --- main closure";
    let section_pos = raw_scope_bytes
        .windows(section_marker.len())
        .position(|w| w == section_marker)
        .expect("scope.toml retains `# --- main closure` section marker");
    assert_eq!(
        Digest::of_bytes(&raw_scope_bytes[section_pos..]).to_hex(),
        EXPECTED_BD001_PACKAGES_SECTION_BLAKE3,
        "BD-001.01 packages section in registries/scope.toml must remain byte-identical"
    );
    let pkgs_marker = b"[[packages]]";
    let pkgs_pos = raw_scope_bytes
        .windows(pkgs_marker.len())
        .position(|w| w == pkgs_marker)
        .expect("scope.toml retains `[[packages]]` block");
    assert_eq!(
        Digest::of_bytes(&raw_scope_bytes[pkgs_pos..]).to_hex(),
        EXPECTED_BD001_PACKAGES_ONLY_BLAKE3,
        "BD-001.01 `[[packages]]` entries in registries/scope.toml must remain byte-identical"
    );
}

#[test]
fn row_ownership_matches_exact_bd002_ten_row_set() {
    let root = repo_root();
    let verbs_txt =
        fs::read_to_string(root.join("registries/verbs.toml")).expect("read live verbs.toml");
    let reg = parse_and_validate_verbs_registry(&verbs_txt).expect("valid live verbs.toml");

    let actual: BTreeSet<&str> = reg.verbs.iter().map(|v| v.id.0.as_str()).collect();
    let expected: BTreeSet<&str> = EXPECTED_BD002_OWNED_VERB_IDS.iter().copied().collect();
    assert_eq!(
        actual, expected,
        "BD-002 verbs.toml must contain strictly the 10 test-owned BD-002 rows"
    );

    // Explicitly assert zero rows for routes owned by downstream wiring beads.
    for other_owner_route in [
        "claim.explain",
        "claim.show",
        "ledger.show",
        "forecast.lanes",
        "forecast.register",
        "data.catalog",
        "corpus.build",
        "policy.rider-status",
        "action.intake",
        "action.status",
        "mirror.fetch",
        "site.cockpit",
    ] {
        assert!(
            !actual.contains(other_owner_route),
            "BD-002 must not write row `{other_owner_route}` (owned by its wiring bead)"
        );
    }
}

#[test]
fn m1_roster_ownership_admits_bound_m1_row_and_omits_unbound_m1_row() {
    let root = repo_root();
    let base_verbs =
        fs::read_to_string(root.join("registries/verbs.toml")).expect("read live verbs.toml");

    // Append an M1 wiring-bead row (`desk.brief`, BD-049.01) with zero changes to generator code.
    let with_m1_row = format!(
        r#"{base_verbs}
[[verbs]]
id = "desk.brief"
name = ["desk", "brief"]
binary = "fquarry"
bare_default = false
milestone = "M1"
owner = "WP-28/BD-049.01"
proof = "GATE-ROBOT-01"
integration_available = true
aliases = []
kind = "triage"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.desk.brief.request.v1"
output = "fquarry.envelope.v1"
units_basis = "dry_short_ton"

[verbs.worlds]
sim = true
replay = true
shadow = false
reality = false

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["scoped_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Shift desk brief at M1."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry desk brief --json"]

[verbs.mcp]
admitted = true
min_milestone = "M2"
tool_name = "fquarry_desk_brief"
"#
    );

    let reg = parse_and_validate_verbs_registry(&with_m1_row).expect("valid M1 verbs.toml");

    // Case 1: M1 scope binds both `desk.brief` and `action.simulate` -> both admitted.
    let m1_bound_scope_txt = minimal_scope_toml("M1", &["triage", "desk.brief", "action.simulate"]);
    let m1_bound_scope = parse_and_validate_scope(&m1_bound_scope_txt).expect("valid M1 scope");
    let joined_bound = join_verbs_with_scope(
        &reg,
        &m1_bound_scope,
        Digest::of_bytes(with_m1_row.as_bytes()),
        Digest::of_bytes(m1_bound_scope_txt.as_bytes()),
    );
    let bound_ids: BTreeSet<&str> = joined_bound
        .executable_verbs
        .iter()
        .map(|v| v.id.as_str())
        .collect();
    assert!(bound_ids.contains("desk.brief"));
    assert!(bound_ids.contains("action.simulate"));

    // Case 2 (Negative control): removing `action.simulate` binding from M1 scope omits it cleanly.
    let m1_unbound_scope_txt = minimal_scope_toml("M1", &["triage", "desk.brief"]);
    let m1_unbound_scope = parse_and_validate_scope(&m1_unbound_scope_txt).expect("valid M1 scope");
    let joined_unbound = join_verbs_with_scope(
        &reg,
        &m1_unbound_scope,
        Digest::of_bytes(with_m1_row.as_bytes()),
        Digest::of_bytes(m1_unbound_scope_txt.as_bytes()),
    );
    assert!(
        joined_unbound
            .executable_verbs
            .iter()
            .all(|v| v.id != "action.simulate")
    );
    assert!(
        joined_unbound
            .omitted_verb_ids
            .contains(&"action.simulate".to_string())
    );
    let generated_unbound = generate_verbs_module_source(&joined_unbound);
    assert!(!generated_unbound.contains("action.simulate"));
}

#[test]
fn option_values_above_active_milestone_are_omitted_at_m0_and_admitted_at_m1() {
    let verbs_toml = format!(
        r#"{}
[[verbs]]
id = "plant.evaluate-slate"
name = ["plant", "evaluate-slate"]
binary = "fquarry"
bare_default = false
milestone = "M0"
owner = "WP-11/BD-025"
proof = "GATE-PLANT-01"
integration_available = true
aliases = []
kind = "query"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.plant.evaluate_slate.request.v1"
output = "fquarry.envelope.v1"
units_basis = "dry_short_ton"

[verbs.worlds]
sim = true
replay = true
shadow = false
reality = false

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["scoped_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Evaluate a joint product slate."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry plant evaluate-slate --tier t0 --json"]

[verbs.mcp]
admitted = false

[[verbs.flags]]
name = "--tier"
takes_value = true
repeatable = false
single_valued_ref = false
required = true

[[verbs.flags.allowed_values]]
value = "t0"
milestone = "M0"

[[verbs.flags.allowed_values]]
value = "t1"
milestone = "M1"
"#,
        minimal_valid_verbs_toml()
    );

    let reg = parse_and_validate_verbs_registry(&verbs_toml).expect("valid plant fixture");

    // At M0: only `t0` is present; `t1` is omitted completely from joined flag and generated source.
    let scope_m0_txt = minimal_scope_toml("M0", &["triage", "plant.evaluate-slate"]);
    let scope_m0 = parse_and_validate_scope(&scope_m0_txt).expect("valid M0 scope");
    let proj_m0 = join_verbs_with_scope(
        &reg,
        &scope_m0,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m0_txt.as_bytes()),
    );
    let plant_m0 = proj_m0
        .executable_verbs
        .iter()
        .find(|v| v.id == "plant.evaluate-slate")
        .expect("plant.evaluate-slate admitted at M0");
    assert_eq!(
        plant_m0.flags[0].allowed_values,
        Some(vec!["t0".to_string()])
    );
    let src_m0 = generate_verbs_module_source(&proj_m0);
    assert!(src_m0.contains("Some(&[\"t0\"])"));
    assert!(
        !src_m0.contains("\"t1\""),
        "M1 option value `t1` must be completely omitted from M0 generated code"
    );

    // At M1: both `t0` and `t1` are present.
    let scope_m1_txt = minimal_scope_toml("M1", &["triage", "plant.evaluate-slate"]);
    let scope_m1 = parse_and_validate_scope(&scope_m1_txt).expect("valid M1 scope");
    let proj_m1 = join_verbs_with_scope(
        &reg,
        &scope_m1,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m1_txt.as_bytes()),
    );
    let plant_m1 = proj_m1
        .executable_verbs
        .iter()
        .find(|v| v.id == "plant.evaluate-slate")
        .expect("plant.evaluate-slate admitted at M1");
    assert_eq!(
        plant_m1.flags[0].allowed_values,
        Some(vec!["t0".to_string(), "t1".to_string()])
    );
    let src_m1 = generate_verbs_module_source(&proj_m1);
    assert!(src_m1.contains("Some(&[\"t0\", \"t1\"])"));
}

#[test]
fn flag_with_all_allowed_values_above_milestone_is_omitted_and_never_collapses_unconstrained() {
    let verbs_toml = format!(
        r#"{}
[[verbs]]
id = "plant.evaluate-slate"
name = ["plant", "evaluate-slate"]
binary = "fquarry"
bare_default = false
milestone = "M0"
owner = "WP-11/BD-025"
proof = "GATE-PLANT-01"
integration_available = true
aliases = []
kind = "query"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.plant.evaluate_slate.request.v1"
output = "fquarry.envelope.v1"
units_basis = "dry_short_ton"

[verbs.worlds]
sim = true
replay = true
shadow = true
reality = true

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["public_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Evaluate a joint product slate."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry plant evaluate-slate --json"]

[verbs.mcp]
admitted = false

[[verbs.flags]]
name = "--tier"
takes_value = true
repeatable = false
single_valued_ref = false
required = false

[[verbs.flags.allowed_values]]
value = "t1"
milestone = "M1"
"#,
        minimal_valid_verbs_toml()
    );

    let reg = parse_and_validate_verbs_registry(&verbs_toml).expect("valid optional future tier");

    // At M0: zero allowed values survive -> flag `--tier` itself must be omitted (never unconstrained).
    let scope_m0_txt = minimal_scope_toml("M0", &["triage", "plant.evaluate-slate"]);
    let scope_m0 = parse_and_validate_scope(&scope_m0_txt).expect("valid M0 scope");
    let proj_m0 = join_verbs_with_scope(
        &reg,
        &scope_m0,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m0_txt.as_bytes()),
    );
    let plant_m0 = proj_m0
        .executable_verbs
        .iter()
        .find(|v| v.id == "plant.evaluate-slate")
        .expect("plant admitted at M0");
    assert!(
        plant_m0.flags.iter().all(|f| f.name != "--tier"),
        "flag with all allowed_values above M0 must be omitted at M0, got: {:?}",
        plant_m0.flags
    );
    let src_m0 = generate_verbs_module_source(&proj_m0);
    assert!(!src_m0.contains("--tier"));
    assert!(!src_m0.contains("\"t1\""));

    // At M1: `--tier` is admitted with closed allowed_values `Some(["t1"])`.
    let scope_m1_txt = minimal_scope_toml("M1", &["triage", "plant.evaluate-slate"]);
    let scope_m1 = parse_and_validate_scope(&scope_m1_txt).expect("valid M1 scope");
    let proj_m1 = join_verbs_with_scope(
        &reg,
        &scope_m1,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m1_txt.as_bytes()),
    );
    let plant_m1 = proj_m1
        .executable_verbs
        .iter()
        .find(|v| v.id == "plant.evaluate-slate")
        .expect("plant admitted at M1");
    assert_eq!(plant_m1.flags.len(), 1);
    assert_eq!(plant_m1.flags[0].name, "--tier");
    assert_eq!(
        plant_m1.flags[0].allowed_values,
        Some(vec!["t1".to_string()])
    );
    let src_m1 = generate_verbs_module_source(&proj_m1);
    assert!(src_m1.contains("Some(&[\"t1\"])"));

    // A required flag at M0 whose allowed_values are ALL above M0 is rejected at schema validation.
    let invalid_req = verbs_toml.replace("required = false", "required = true");
    let errs = parse_and_validate_verbs_registry(&invalid_req)
        .expect_err("required flag with zero admitted values at its own milestone must fail");
    assert!(
        errs.iter()
            .any(|e| e.kind == VerbsValidationKind::InvalidFlagSpec)
    );
}

#[test]
fn above_milestone_flag_names_do_not_leak_into_ref_flag_aliases() {
    let verbs_toml = format!(
        r#"{}
[[verbs]]
id = "claim.show"
name = ["claim", "show"]
binary = "fquarry"
bare_default = false
milestone = "M0"
owner = "WP-07/BD-024.02"
proof = "GATE-SURF-01"
integration_available = true
aliases = []
kind = "query"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.claim.show.request.v1"
output = "fquarry.envelope.v1"
units_basis = "none"

[verbs.worlds]
sim = true
replay = true
shadow = true
reality = true

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["public_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Show a single claim."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry claim show CLM-1"]

[verbs.mcp]
admitted = false

[[verbs.flags]]
name = "--id"
takes_value = true
repeatable = false
single_valued_ref = true
required = false

[[verbs.flags]]
name = "--future-ref"
takes_value = true
repeatable = false
single_valued_ref = true
required = false
milestone = "M1"

[[verbs.flags]]
name = "--future-enum-ref"
takes_value = true
repeatable = false
single_valued_ref = true
required = false

[[verbs.flags.allowed_values]]
value = "v1"
milestone = "M1"

[[verbs.positionals]]
name = "id"
required = true
variadic = false
single_valued_ref = true
ref_flag_aliases = ["--id", "--future-ref", "--future-enum-ref"]
"#,
        minimal_valid_verbs_toml()
    );

    let reg = parse_and_validate_verbs_registry(&verbs_toml).expect("valid claim.show fixture");

    // At M0: only `--id` survives; neither `--future-ref` nor `--future-enum-ref` may leak.
    let scope_m0_txt = minimal_scope_toml("M0", &["triage", "claim.show"]);
    let scope_m0 = parse_and_validate_scope(&scope_m0_txt).expect("valid M0 scope");
    let proj_m0 = join_verbs_with_scope(
        &reg,
        &scope_m0,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m0_txt.as_bytes()),
    );
    let claim_m0 = proj_m0
        .executable_verbs
        .iter()
        .find(|v| v.id == "claim.show")
        .expect("claim.show admitted at M0");
    assert_eq!(
        claim_m0.positionals[0].ref_flag_aliases,
        vec!["--id".to_string()]
    );
    let src_m0 = generate_verbs_module_source(&proj_m0);
    assert!(src_m0.contains("--id"));
    assert!(
        !src_m0.contains("--future-ref"),
        "M1 flag name `--future-ref` must not leak into M0 ref_flag_aliases"
    );
    assert!(
        !src_m0.contains("--future-enum-ref"),
        "omitted all-future-values flag `--future-enum-ref` must not leak into M0 ref_flag_aliases"
    );

    // At M1: all three flag aliases appear.
    let scope_m1_txt = minimal_scope_toml("M1", &["triage", "claim.show"]);
    let scope_m1 = parse_and_validate_scope(&scope_m1_txt).expect("valid M1 scope");
    let proj_m1 = join_verbs_with_scope(
        &reg,
        &scope_m1,
        Digest::of_bytes(verbs_toml.as_bytes()),
        Digest::of_bytes(scope_m1_txt.as_bytes()),
    );
    let claim_m1 = proj_m1
        .executable_verbs
        .iter()
        .find(|v| v.id == "claim.show")
        .expect("claim.show admitted at M1");
    assert_eq!(
        claim_m1.positionals[0].ref_flag_aliases,
        vec![
            "--future-enum-ref".to_string(),
            "--future-ref".to_string(),
            "--id".to_string()
        ]
    );
}

fn stage_minimal_scope_tree(
    scope_toml: &str,
    verbs_toml: &str,
    refusals_toml: Option<&str>,
    generated_verbs_rs: Option<&str>,
) -> TempDir {
    let tmp = TempDir::new().expect("tempdir");
    let root = tmp.path();
    fs::create_dir_all(root.join("registries")).expect("mkdir registries");
    fs::create_dir_all(root.join("crates/fquarry-wire/src")).expect("mkdir wire");
    fs::write(
        root.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"stable\"\n",
    )
    .expect("write toolchain");
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/fquarry-wire\"]\nexclude = [\"ingest\", \"mcp\", \"oracle\"]\n",
    )
    .expect("write Cargo.toml");
    fs::write(
        root.join("crates/fquarry-wire/Cargo.toml"),
        "[package]\nname = \"fquarry-wire\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .expect("write wire Cargo.toml");
    fs::write(root.join("crates/fquarry-wire/src/lib.rs"), "").expect("write wire lib.rs");
    fs::write(root.join("registries/scope.toml"), scope_toml).expect("write scope.toml");
    fs::write(root.join("registries/verbs.toml"), verbs_toml).expect("write verbs.toml");
    if let Some(refusals) = refusals_toml {
        fs::write(root.join("registries/refusals.toml"), refusals).expect("write refusals.toml");
    }
    if let Some(gen_src) = generated_verbs_rs {
        fs::create_dir_all(root.join("crates/fquarry-cli/src/generated")).expect("mkdir generated");
        fs::write(
            root.join("crates/fquarry-cli/src/generated/verbs.rs"),
            gen_src,
        )
        .expect("write generated verbs.rs");
    }
    tmp
}

#[test]
fn check_allowlist_enforces_out_of_milestone_verb_and_generated_verbs_drift() {
    let verbs_with_m1 = format!(
        r#"{}
[[verbs]]
id = "action.simulate"
name = ["action", "simulate"]
binary = "fquarry"
bare_default = false
milestone = "M1"
owner = "WP-13/BD-035"
proof = "GATE-SIM-01"
integration_available = true
aliases = []
kind = "simulate"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.action.simulate.request.v1"
output = "fquarry.envelope.v1"
units_basis = "none"

[verbs.worlds]
sim = true
replay = false
shadow = false
reality = false

[verbs.effects]
local_storage = true
journal = true
subprocess = false
renderer = false
outbound_sink = false

[verbs.caveats]
requires_mandate = true
requires_scope = ["sim_write"]
dry_run_mode = "explicit_flag_read_only"
confirmation_digest_rule = "blake3_canonical_jcs"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "idempotent_key"
identity_field = "slot_id"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Simulate action (M1)."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry action simulate --json"]

[verbs.mcp]
admitted = false
"#,
        minimal_valid_verbs_toml()
    );

    let mut runner_env = BTreeMap::new();
    runner_env.insert("TZ".to_string(), "UTC".to_string());
    runner_env.insert("LC_ALL".to_string(), "C".to_string());
    runner_env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    runner_env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-unit-01".to_string());

    // 1. Binding an M1 verb (`action.simulate`) inside an M0 `scope.toml` must emit OutOfMilestoneVerb.
    let bad_scope = minimal_scope_toml("M0", &["triage", "action.simulate"]);
    let tmp_oom = stage_minimal_scope_tree(&bad_scope, &verbs_with_m1, None, None);
    let report_oom = run_scope_check(&ScopeCheckOptions::bootstrap(
        tmp_oom.path().to_path_buf(),
        runner_env.clone(),
    ));
    assert_eq!(report_oom.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        report_oom.refusal_code.as_deref(),
        Some(REFUSAL_SCOPE_DIVERGENCE)
    );
    assert!(
        report_oom
            .violations
            .iter()
            .any(|v| v.kind == ViolationKind::OutOfMilestoneVerb
                && v.detail.contains("action.simulate")),
        "expected OutOfMilestoneVerb for M1 `action.simulate` bound at M0, got: {:?}",
        report_oom.violations
    );

    // 2. Hand-mutating `crates/fquarry-cli/src/generated/verbs.rs` must fail `check-allowlist`.
    let good_scope = minimal_scope_toml("M0", &["triage"]);
    let reg = parse_and_validate_verbs_registry(&verbs_with_m1).expect("valid verbs");
    let scope_parsed = parse_and_validate_scope(&good_scope).expect("valid scope");
    let proj = join_verbs_with_scope(
        &reg,
        &scope_parsed,
        Digest::of_bytes(verbs_with_m1.as_bytes()),
        Digest::of_bytes(good_scope.as_bytes()),
    );
    let clean_gen = generate_verbs_module_source(&proj);

    let tmp_drift = stage_minimal_scope_tree(
        &good_scope,
        &verbs_with_m1,
        None,
        Some(&format!("{clean_gen}// tampered\n")),
    );
    let report_drift = run_scope_check(&ScopeCheckOptions::bootstrap(
        tmp_drift.path().to_path_buf(),
        runner_env.clone(),
    ));
    assert_eq!(report_drift.exit_code, EXIT_VERIFY_FAILURE);
    assert!(
        report_drift
            .violations
            .iter()
            .any(|v| v.kind == ViolationKind::MutatedUntrackedGeneratedSource
                && v.detail
                    .contains("crates/fquarry-cli/src/generated/verbs.rs")),
        "expected MutatedUntrackedGeneratedSource on tampered generated/verbs.rs, got: {:?}",
        report_drift.violations
    );

    // Writing the exact generator output clears the drift violation.
    fs::write(
        tmp_drift
            .path()
            .join("crates/fquarry-cli/src/generated/verbs.rs"),
        &clean_gen,
    )
    .expect("restore clean generated verbs.rs");
    let report_clean = run_scope_check(&ScopeCheckOptions::bootstrap(
        tmp_drift.path().to_path_buf(),
        runner_env,
    ));
    assert_eq!(
        report_clean.exit_code, EXIT_OK,
        "clean generated/verbs.rs must pass check-allowlist: {:?}",
        report_clean.violations
    );
}

#[test]
fn check_allowlist_fixes_non_fquarry_binary_alias_milestone_and_remedy_allowed_values() {
    let verbs_toml = format!(
        r#"{}
[[verbs]]
id = "verify.bundle"
name = ["bundle"]
binary = "fquarry-verify"
bare_default = false
milestone = "M0"
owner = "WP-06/BD-013"
proof = "GATE-VERIFY-01"
integration_available = true
aliases = []
kind = "verify"
visibility = "verifier_offline"

[verbs.schemas]
input = "fquarry.verify.bundle.request.v1"
output = "fquarry.envelope.v1"
units_basis = "none"

[verbs.worlds]
sim = false
replay = true
shadow = false
reality = true

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = false
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["verifier_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 5, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Offline bundle verifier."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry-verify bundle --trust root.toml bundle.tar"]

[verbs.mcp]
admitted = false

[[verbs.flags]]
name = "--trust"
takes_value = true
repeatable = false
single_valued_ref = true
required = true

[[verbs]]
id = "plant.evaluate-slate"
name = ["plant", "evaluate-slate"]
binary = "fquarry"
bare_default = false
milestone = "M0"
owner = "WP-11/BD-025"
proof = "GATE-PLANT-01"
integration_available = true
aliases = []
kind = "query"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.plant.evaluate_slate.request.v1"
output = "fquarry.envelope.v1"
units_basis = "dry_short_ton"

[verbs.worlds]
sim = true
replay = true
shadow = true
reality = true

[verbs.effects]
local_storage = false
journal = false
subprocess = false
renderer = true
outbound_sink = false

[verbs.caveats]
requires_mandate = false
requires_scope = ["public_read"]
dry_run_mode = "read_only"
confirmation_digest_rule = "none"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "fix_input_and_retry"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Evaluate a slate."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry plant evaluate-slate --tier t0 --json"]

[verbs.mcp]
admitted = false

[[verbs.flags]]
name = "--tier"
takes_value = true
repeatable = false
single_valued_ref = false
required = false

[[verbs.flags.allowed_values]]
value = "t0"
milestone = "M0"

[[verbs.flags.allowed_values]]
value = "t1"
milestone = "M1"

[[verbs.flags]]
name = "--future-only"
takes_value = true
repeatable = false
single_valued_ref = false
required = false

[[verbs.flags.allowed_values]]
value = "f1"
milestone = "M1"

[[verbs]]
id = "action.simulate"
name = ["action", "simulate"]
binary = "fquarry"
bare_default = false
milestone = "M1"
owner = "WP-13/BD-035"
proof = "GATE-SIM-01"
integration_available = true
aliases = []
kind = "simulate"
visibility = "scoped"

[verbs.schemas]
input = "fquarry.action.simulate.request.v1"
output = "fquarry.envelope.v1"
units_basis = "none"

[verbs.worlds]
sim = true
replay = false
shadow = false
reality = false

[verbs.effects]
local_storage = true
journal = true
subprocess = false
renderer = false
outbound_sink = false

[verbs.caveats]
requires_mandate = true
requires_scope = ["sim_write"]
dry_run_mode = "explicit_flag_read_only"
confirmation_digest_rule = "blake3_canonical_jcs"

[verbs.budgets]
max_encoded_bytes = 1048576
timeout_ms = 5000

[verbs.retry]
class = "idempotent_key"
identity_field = "slot_id"

[verbs.exits]
allowed_exits = [0, 2, 4, 8]
refusal_codes = ["FQUARRY-REF-492"]

[verbs.docs]
summary = "Simulate action (M1)."
next_actions = ["fquarry robot-docs tour"]
safe_examples = ["fquarry action simulate --json"]

[verbs.mcp]
admitted = false

[[aliases]]
alias = ["sim"]
target_verb = "action.simulate"
binary = "fquarry"
"#,
        minimal_valid_verbs_toml()
    );

    let scope_toml = minimal_scope_toml("M0", &["triage", "verify.bundle", "plant.evaluate-slate"]);

    let mut runner_env = BTreeMap::new();
    runner_env.insert("TZ".to_string(), "UTC".to_string());
    runner_env.insert("LC_ALL".to_string(), "C".to_string());
    runner_env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    runner_env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-unit-01".to_string());

    // 1. Top-level M1 alias with omitted milestone inherits M1 (matches gen_verbs) and does NOT
    //    produce a false ActiveAliasToUnavailableRoute violation, while a valid M0 remedy passes.
    let valid_refusals = r#"
[[refusals]]
code = "FQUARRY-REF-492"
exit = 2
remedy = "fquarry plant evaluate-slate --tier t0 --json"
"#;
    let tmp_ok = stage_minimal_scope_tree(&scope_toml, &verbs_toml, Some(valid_refusals), None);
    let rep_ok = run_scope_check(&ScopeCheckOptions::bootstrap(
        tmp_ok.path().to_path_buf(),
        runner_env.clone(),
    ));
    assert_eq!(
        rep_ok.exit_code, EXIT_OK,
        "M1 alias with omitted milestone + valid M0 remedy must pass: {:?}",
        rep_ok.violations
    );

    // 2. Non-`fquarry` binary (`verify.bundle`), above-milestone option value (`--tier t1`, `--tier=t1`),
    //    and omitted all-future-values flag (`--future-only f1`) must ALL fail remedy validation.
    let bad_refusals = r#"
[[refusals]]
code = "FQUARRY-REF-901"
exit = 2
remedy = "fquarry bundle --trust root.toml"

[[refusals]]
code = "FQUARRY-REF-902"
exit = 2
remedy = "fquarry plant evaluate-slate --tier t1"

[[refusals]]
code = "FQUARRY-REF-903"
exit = 2
remedy = "fquarry plant evaluate-slate --tier=t1"

[[refusals]]
code = "FQUARRY-REF-904"
exit = 2
remedy = "fquarry plant evaluate-slate --future-only f1"
"#;
    let tmp_bad = stage_minimal_scope_tree(&scope_toml, &verbs_toml, Some(bad_refusals), None);
    let rep_bad = run_scope_check(&ScopeCheckOptions::bootstrap(
        tmp_bad.path().to_path_buf(),
        runner_env,
    ));
    assert_eq!(rep_bad.exit_code, EXIT_VERIFY_FAILURE);
    for code in [
        "FQUARRY-REF-901",
        "FQUARRY-REF-902",
        "FQUARRY-REF-903",
        "FQUARRY-REF-904",
    ] {
        assert!(
            rep_bad
                .violations
                .iter()
                .any(|v| v.kind == ViolationKind::UnparseableRefusalRemedy
                    && v.detail.contains(code)),
            "expected UnparseableRefusalRemedy for `{code}`, got: {:?}",
            rep_bad.violations
        );
    }
}

#[test]
fn check_allowlist_accepts_live_fmt_verbs_v1_and_tracks_generated_verbs_rs() {
    let root = repo_root();
    let mut runner_env = BTreeMap::new();
    runner_env.insert("TZ".to_string(), "UTC".to_string());
    runner_env.insert("LC_ALL".to_string(), "C".to_string());
    runner_env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    runner_env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-unit-01".to_string());
    let opts = ScopeCheckOptions::bootstrap(root, runner_env);
    let report = run_scope_check(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "live `check-allowlist` must stay green with FMT-VERBS-1 verbs.toml: {:?}",
        report.violations
    );
    let ev = report.evidence.expect("scope evidence present");
    assert!(
        ev.build_manifest
            .generated_sources
            .iter()
            .any(|p| p.path == "crates/fquarry-cli/src/generated/verbs.rs"),
        "CleanBuildManifest.generated_sources must track crates/fquarry-cli/src/generated/verbs.rs"
    );
}
