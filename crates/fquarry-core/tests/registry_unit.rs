//! Unit and property tests for `fquarry_core::registry` (WP-02 / BD-007, App. H.1).
//!
//! Covers every BD-007 registry loader acceptance criterion:
//! - Positive load into typed rows with canonical `RegistryCutRef` digest;
//! - Stability across repeated loads and 1-byte semantic mutation sensitivity;
//! - Documented whitespace- and comment-only neutrality rule (canonical RFC 8785 JCS);
//! - Independent BLAKE3-256 preimage verification (`be_u64(tag.len()) || tag || jcs_bytes`);
//! - All 5 required negative controls: unknown field, duplicate key, table defined twice,
//!   missing schema version, unsupported schema version (plus invalid schema type, invalid
//!   UTF-8, and input size bound);
//! - Live `registries/scope.toml` strict parsing into `ActiveScope`;
//! - Property test: parse -> serialize -> re-parse identity and digest stability.

use std::fs;
use std::path::PathBuf;

use fquarry_core::registry::{
    ActiveScope, MAX_REGISTRY_BYTES, REFUSAL_REGISTRY_ID, REFUSAL_REGISTRY_SCHEMA_VERSION,
    REGISTRY_CUT_DOMAIN, RefusalRegistryFile, RegistryCutRef, RegistryLoadErrorKind,
    ScopeMilestone, VersionedRegistry, load_refusals_registry_str, load_registry_toml_bytes,
    load_registry_toml_str,
};
use fquarry_wire::envelope::{RefusalKind, RetryClass, ScopeKind};
use proptest::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SampleMeta {
    owner: String,
    revision: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SampleRow {
    id: String,
    exit: u8,
    summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SampleRegistry {
    schema_version: String,
    meta: SampleMeta,
    rows: Vec<SampleRow>,
}

impl VersionedRegistry for SampleRegistry {
    const REGISTRY_ID: &'static str = "sample_test";
    const EXPECTED_SCHEMA_VERSION: &'static str = "fquarry.sample.v1";

    fn schema_version(&self) -> &str {
        &self.schema_version
    }
}

const VALID_SAMPLE_TOML: &str = r#"
schema_version = "fquarry.sample.v1"

[meta]
owner = "wp-02"
revision = 1

[[rows]]
id = "ROW-001"
exit = 3
summary = "First typed row"

[[rows]]
id = "ROW-002"
exit = 8
summary = "Second typed row"
"#;

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/fquarry-core sits two levels under repo root")
        .to_path_buf()
}

#[test]
fn loads_versioned_registry_stably_and_detects_single_byte_row_change() {
    let loaded_a = load_registry_toml_str::<SampleRegistry>(VALID_SAMPLE_TOML)
        .expect("valid versioned TOML loads cleanly");
    let loaded_b = load_registry_toml_bytes::<SampleRegistry>(VALID_SAMPLE_TOML.as_bytes())
        .expect("raw UTF-8 bytes load identically");

    assert_eq!(loaded_a.data.schema_version, "fquarry.sample.v1");
    assert_eq!(loaded_a.data.meta.owner, "wp-02");
    assert_eq!(loaded_a.data.meta.revision, 1);
    assert_eq!(loaded_a.data.rows.len(), 2);
    assert_eq!(loaded_a.data.rows[0].id, "ROW-001");
    assert_eq!(loaded_a.data.rows[1].exit, 8);

    // Stability across two loads (str vs bytes).
    assert_eq!(loaded_a.cut, loaded_b.cut);
    assert_eq!(loaded_a.canonical_jcs_bytes, loaded_b.canonical_jcs_bytes);
    assert_eq!(loaded_a.cut.registry_id, "sample_test");
    assert_eq!(loaded_a.cut.schema_version, "fquarry.sample.v1");

    // Independent preimage verification: be_u64(tag.len()) || tag || canonical_jcs_bytes.
    let mut expected_preimage = Vec::new();
    expected_preimage.extend_from_slice(&(REGISTRY_CUT_DOMAIN.len() as u64).to_be_bytes());
    expected_preimage.extend_from_slice(REGISTRY_CUT_DOMAIN.as_bytes());
    expected_preimage.extend_from_slice(&loaded_a.canonical_jcs_bytes);
    let expected_hex = blake3::hash(&expected_preimage).to_hex().to_string();
    assert_eq!(loaded_a.cut.content_digest.as_str(), expected_hex);

    // Single-byte mutation in a row changes content_digest.
    let mutated = VALID_SAMPLE_TOML.replacen("ROW-002", "ROW-003", 1);
    assert_ne!(mutated, VALID_SAMPLE_TOML);
    let loaded_mut =
        load_registry_toml_str::<SampleRegistry>(&mutated).expect("mutated valid row still loads");
    assert_ne!(
        loaded_mut.cut.content_digest, loaded_a.cut.content_digest,
        "one-byte row change must change RegistryCutRef.content_digest"
    );
}

#[test]
fn whitespace_and_comment_only_edits_are_digest_neutral_per_contract() {
    let base =
        load_registry_toml_str::<SampleRegistry>(VALID_SAMPLE_TOML).expect("base registry loads");

    let reformatted = r#"
# Leading comment explaining the registry cut.
schema_version   =   "fquarry.sample.v1"   # trailing comment

# Extra blank lines and reordered fields within a table are JCS-normalized.
[meta]
revision = 1
owner    = "wp-02"


[[rows]]
summary = "First typed row"
exit    = 3
id      = "ROW-001"

# Second row comment
[[rows]]
id      = "ROW-002"
summary = "Second typed row"
exit    = 8
"#;

    let reloaded = load_registry_toml_str::<SampleRegistry>(reformatted)
        .expect("whitespace/comment/key-order variant loads");
    assert_eq!(reloaded.data, base.data);
    assert_eq!(reloaded.canonical_jcs_bytes, base.canonical_jcs_bytes);
    assert_eq!(
        reloaded.cut, base.cut,
        "whitespace- and comment-only edits must be digest-neutral under canonical JCS"
    );

    // Array row reordering IS semantic and MUST change content_digest.
    let reordered_rows = r#"
schema_version = "fquarry.sample.v1"

[meta]
owner = "wp-02"
revision = 1

[[rows]]
id = "ROW-002"
exit = 8
summary = "Second typed row"

[[rows]]
id = "ROW-001"
exit = 3
summary = "First typed row"
"#;
    let reloaded_reordered = load_registry_toml_str::<SampleRegistry>(reordered_rows)
        .expect("reordered rows still load");
    assert_ne!(
        reloaded_reordered.cut.content_digest, base.cut.content_digest,
        "changing row array order must change RegistryCutRef.content_digest"
    );
}

#[test]
fn negative_control_unknown_field_top_level_and_nested_refused() {
    let top_unknown = format!("{VALID_SAMPLE_TOML}\nsneaky_extra = true\n");
    let err_top = load_registry_toml_str::<SampleRegistry>(&top_unknown)
        .expect_err("unknown top-level field must fail");
    assert_eq!(err_top.kind, RegistryLoadErrorKind::UnknownField);
    assert_eq!(err_top.registry_id, "sample_test");

    let nested_unknown = VALID_SAMPLE_TOML.replacen(
        "summary = \"First typed row\"",
        "summary = \"First typed row\"\nunexpected_col = 42",
        1,
    );
    let err_nested = load_registry_toml_str::<SampleRegistry>(&nested_unknown)
        .expect_err("unknown nested row field must fail");
    assert_eq!(err_nested.kind, RegistryLoadErrorKind::UnknownField);
}

#[test]
fn negative_control_duplicate_key_refused() {
    let dup_top = r#"
schema_version = "fquarry.sample.v1"
schema_version = "fquarry.sample.v1"

[meta]
owner = "wp-02"
revision = 1
rows = []
"#;
    let err_top = load_registry_toml_str::<SampleRegistry>(dup_top)
        .expect_err("duplicate top-level key must fail");
    assert_eq!(err_top.kind, RegistryLoadErrorKind::DuplicateKey);

    let dup_nested = VALID_SAMPLE_TOML.replacen("exit = 3", "exit = 3\nexit = 4", 1);
    let err_nested = load_registry_toml_str::<SampleRegistry>(&dup_nested)
        .expect_err("duplicate row key must fail");
    assert_eq!(err_nested.kind, RegistryLoadErrorKind::DuplicateKey);
}

#[test]
fn negative_control_table_defined_twice_refused() {
    let dup_table = format!("{VALID_SAMPLE_TOML}\n[meta]\nowner = \"wp-02\"\nrevision = 2\n");
    let err = load_registry_toml_str::<SampleRegistry>(&dup_table)
        .expect_err("table defined twice must fail");
    assert_eq!(err.kind, RegistryLoadErrorKind::DuplicateTable);
}

#[test]
fn negative_control_missing_schema_version_refused() {
    let missing_ver = VALID_SAMPLE_TOML.replacen("schema_version = \"fquarry.sample.v1\"\n", "", 1);
    let err = load_registry_toml_str::<SampleRegistry>(&missing_ver)
        .expect_err("missing schema_version must fail");
    assert_eq!(err.kind, RegistryLoadErrorKind::MissingSchemaVersion);

    let non_string_ver = VALID_SAMPLE_TOML.replacen(
        "schema_version = \"fquarry.sample.v1\"",
        "schema_version = 1",
        1,
    );
    let err_type = load_registry_toml_str::<SampleRegistry>(&non_string_ver)
        .expect_err("non-string schema_version must fail");
    assert_eq!(
        err_type.kind,
        RegistryLoadErrorKind::InvalidSchemaVersionType
    );
}

#[test]
fn negative_control_unsupported_schema_version_refused_even_with_v2_fields() {
    let v2_with_extra_field = r#"
schema_version = "fquarry.sample.v2"
future_v2_header = "added-in-v2"

[meta]
owner = "wp-02"
revision = 2
rows = []
"#;
    let err = load_registry_toml_str::<SampleRegistry>(v2_with_extra_field)
        .expect_err("unsupported schema_version must fail");
    assert_eq!(
        err.kind,
        RegistryLoadErrorKind::UnsupportedSchemaVersion {
            expected: "fquarry.sample.v1".to_owned(),
            found: "fquarry.sample.v2".to_owned(),
        }
    );
}

#[test]
fn negative_controls_invalid_utf8_and_oversize_input_and_invalid_cut_ref() {
    let err_utf8 = load_registry_toml_bytes::<SampleRegistry>(&[0xFF, 0xFE, 0x00])
        .expect_err("invalid UTF-8 bytes must fail");
    assert_eq!(err_utf8.kind, RegistryLoadErrorKind::InvalidUtf8);

    let oversized = vec![b' '; MAX_REGISTRY_BYTES + 1];
    let err_size = load_registry_toml_bytes::<SampleRegistry>(&oversized)
        .expect_err("oversized input must fail");
    assert_eq!(
        err_size.kind,
        RegistryLoadErrorKind::InputTooLarge {
            byte_len: MAX_REGISTRY_BYTES + 1,
            max_bytes: MAX_REGISTRY_BYTES,
        }
    );

    let loaded = load_registry_toml_str::<SampleRegistry>(VALID_SAMPLE_TOML).unwrap();
    let bad_cut = RegistryCutRef::new("bad id", "fquarry.sample.v1", loaded.cut.content_digest);
    assert_eq!(
        bad_cut.expect_err("whitespace registry_id must fail").kind,
        RegistryLoadErrorKind::InvalidRegistryId
    );
}

#[test]
fn active_scope_parses_live_registries_scope_toml_and_gates_milestones() {
    let scope_path = repo_root().join("registries/scope.toml");
    let raw = fs::read_to_string(&scope_path).expect("read live registries/scope.toml");
    let scope = ActiveScope::from_scope_toml_str(&raw).expect("parse live registries/scope.toml");

    assert_eq!(scope.milestone(), ScopeMilestone::M0);
    assert!(scope.is_verb_bound("robot-docs.refusal"));
    assert!(scope.is_verb_bound("action.status"));
    assert!(scope.is_route_available("robot-docs.refusal", ScopeMilestone::M0));
    assert!(!scope.is_route_available("gym.policy.check", ScopeMilestone::M1));
    assert!(!scope.is_route_available("market.fence-audit", ScopeMilestone::M1));
    assert!(!scope.is_route_available("geo.show", ScopeMilestone::M1));

    // Unknown field in scope.toml is refused strictly.
    let bad_scope = format!("{raw}\nrogue_key = \"nope\"\n");
    let err = ActiveScope::from_scope_toml_str(&bad_scope)
        .expect_err("unknown field in scope.toml must fail");
    assert_eq!(err.kind, RegistryLoadErrorKind::UnknownField);

    // Synthetic M1 scope fixture binding `gym.policy.check`.
    let m1 = ActiveScope::new(
        ScopeMilestone::M1,
        "2026.12.02-m1-fixture",
        ["robot-docs.refusal", "gym.policy.check"],
    )
    .expect("construct M1 fixture");
    assert!(m1.is_route_available("gym.policy.check", ScopeMilestone::M1));
    assert!(!m1.is_route_available("gym.policy.check", ScopeMilestone::M2));
}

#[test]
fn refusal_registry_schema_loads_strictly_through_registry_loader() {
    let sample_refusals = r#"
schema_version = "fquarry.refusals.v1"
edition = "2026.12.02-m0"

[[refusals]]
code = "FQUARRY-REF-310"
statement = "Exit 9, durable action outcome unknown"
defined_in = "§33.7"
kind = "authority"
exit = 9
retry = "reconcile_original_identity"
remedy = "fquarry action status --occurrence ID"
remedy_route = "action.status"
remedy_scope = "scoped_read"
remedy_min_milestone = "M0"
remedy_args = ["ID|occurrence|identifier"]
docs = "fquarry robot-docs refusal FQUARRY-REF-310"

[[refusals]]
code = "FQUARRY-REF-601"
statement = "Exit 7, sealed-world or policy-artifact rule violated"
defined_in = "§32.7"
kind = "gym"
exit = 7
retry = "fix_input_and_retry"
remedy = "fquarry gym policy check --artifact <ref> --task <id>"
remedy_route = "gym.policy.check"
remedy_scope = "scoped_read"
remedy_min_milestone = "M1"
remedy_args = ["<ref>|artifact|identifier", "<id>|task|identifier"]
docs = "fquarry robot-docs refusal FQUARRY-REF-601"
"#;

    let loaded = load_refusals_registry_str(sample_refusals)
        .expect("valid refusals registry loads strictly");
    assert_eq!(loaded.cut.registry_id, REFUSAL_REGISTRY_ID);
    assert_eq!(loaded.cut.schema_version, REFUSAL_REGISTRY_SCHEMA_VERSION);
    assert_eq!(loaded.data.edition, "2026.12.02-m0");
    assert_eq!(loaded.data.refusals.len(), 2);
    assert_eq!(loaded.data.refusals[0].kind, RefusalKind::Authority);
    assert_eq!(loaded.data.refusals[0].exit, 9);
    assert_eq!(
        loaded.data.refusals[0].retry,
        RetryClass::ReconcileOriginalIdentity
    );
    assert_eq!(loaded.data.refusals[0].remedy_scope, ScopeKind::ScopedRead);
    assert_eq!(
        loaded.data.refusals[1].remedy_min_milestone,
        ScopeMilestone::M1
    );

    // Round-trip through toml::to_string preserves exact RegistryCutRef.
    let reserialized = toml::to_string(&loaded.data).expect("serialize RefusalRegistryFile");
    let reloaded: fquarry_core::registry::LoadedRegistry<RefusalRegistryFile> =
        load_refusals_registry_str(&reserialized).expect("re-load serialized RefusalRegistryFile");
    assert_eq!(reloaded.data, loaded.data);
    assert_eq!(reloaded.cut, loaded.cut);

    // Unknown row key fails strictly.
    let bad = format!("{sample_refusals}\nextra_row_key = \"nope\"\n");
    assert_eq!(
        load_refusals_registry_str(&bad).unwrap_err().kind,
        RegistryLoadErrorKind::UnknownField
    );
}

#[test]
fn live_registries_refusals_toml_loads_strictly_with_stable_digest() {
    let refusals_path = repo_root().join("registries/refusals.toml");
    let raw = fs::read_to_string(&refusals_path).expect("read live registries/refusals.toml");

    let loaded_a = load_refusals_registry_str(&raw).expect("load live registries/refusals.toml");
    let loaded_b = load_refusals_registry_str(&raw).expect("second load of live refusals.toml");
    assert_eq!(loaded_a.cut, loaded_b.cut);
    assert_eq!(loaded_a.cut.registry_id, REFUSAL_REGISTRY_ID);
    assert_eq!(loaded_a.cut.schema_version, REFUSAL_REGISTRY_SCHEMA_VERSION);
    assert_eq!(loaded_a.data.refusals.len(), 143);

    // Comment- and whitespace-only edit is digest-neutral per CONTRACT.md.
    let commented = format!("# comment-only prefix\n\n{raw}\n# trailing comment\n");
    let loaded_commented =
        load_refusals_registry_str(&commented).expect("commented live refusals.toml loads");
    assert_eq!(loaded_commented.cut, loaded_a.cut);

    // 1-byte semantic change in a row changes content_digest.
    let mutated = raw.replacen("FQUARRY-REF-101", "FQUARRY-REF-199", 1);
    assert_ne!(mutated, raw);
    let loaded_mutated =
        load_refusals_registry_str(&mutated).expect("mutated refusals.toml parses");
    assert_ne!(
        loaded_mutated.cut.content_digest,
        loaded_a.cut.content_digest
    );
}

proptest! {
    #[test]
    fn prop_registry_parse_serialize_reparse_is_identity(
        owner in "[a-z][a-z0-9_-]{0,15}",
        revision in 0u32..10_000,
        rows in proptest::collection::vec(
            ("[A-Z]{2,4}-[0-9]{3}", 2u8..=9u8, "[A-Za-z0-9 .,_-]{1,40}"),
            0..25
        )
    ) {
        let reg = SampleRegistry {
            schema_version: SampleRegistry::EXPECTED_SCHEMA_VERSION.to_owned(),
            meta: SampleMeta { owner, revision },
            rows: rows
                .into_iter()
                .map(|(id, exit, summary)| SampleRow { id, exit, summary })
                .collect(),
        };

        let serialized_1 = toml::to_string(&reg).expect("serialize registry to TOML");
        let loaded_1 = load_registry_toml_str::<SampleRegistry>(&serialized_1)
            .expect("load serialized TOML");
        prop_assert_eq!(&loaded_1.data, &reg);

        let serialized_2 = toml::to_string(&loaded_1.data).expect("re-serialize registry to TOML");
        let loaded_2 = load_registry_toml_str::<SampleRegistry>(&serialized_2)
            .expect("re-load serialized TOML");

        prop_assert_eq!(loaded_2.data, loaded_1.data);
        prop_assert_eq!(loaded_2.cut, loaded_1.cut);
        prop_assert_eq!(loaded_2.canonical_jcs_bytes, loaded_1.canonical_jcs_bytes);
    }
}
