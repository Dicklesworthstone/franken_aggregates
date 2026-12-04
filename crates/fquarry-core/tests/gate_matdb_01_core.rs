//! Companion `fquarry-core` refusal-registry cross-check for BD-021.08 (`GATE-MATDB-01` M0).
//!
//! Verifies that every refusal code emitted by `fquarry-verify::known_answers::matdb`
//! (`FQUARRY-REF-204`, `210`, `872`, `873` at exit `3`, and `FQUARRY-REF-233` at exit `8`)
//! matches BOTH the compiled `RefusalCode` table AND raw `registries/refusals.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::refusal::RefusalCode;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn matdb_refusal_codes_match_generated_table_and_registries_refusals_toml() {
    let toml_path = repo_root().join("registries/refusals.toml");
    let raw = fs::read_to_string(&toml_path).expect("read registries/refusals.toml");

    let expected: &[(&str, u8)] = &[
        ("FQUARRY-REF-204", 3),
        ("FQUARRY-REF-210", 3),
        ("FQUARRY-REF-872", 3),
        ("FQUARRY-REF-873", 3),
        ("FQUARRY-REF-233", 8),
    ];

    for &(code, expected_exit) in expected {
        // 1. Check compiled generated table in fquarry-core::refusal.
        let rc = RefusalCode::from_code_str(code)
            .unwrap_or_else(|| panic!("missing {code} in RefusalCode"));
        assert_eq!(
            rc.exit().as_u8(),
            expected_exit,
            "generated refusal table exit code for {code} must be {expected_exit}"
        );
        assert_eq!(rc.spec().code.as_str(), code);

        // 2. Cross-check raw registries/refusals.toml stanza directly!
        let needle = format!("code = \"{code}\"");
        let start = raw
            .find(&needle)
            .unwrap_or_else(|| panic!("{code} missing from registries/refusals.toml"));
        let stanza_end = raw[start + needle.len()..]
            .find("\n[[refusals]]")
            .map(|rel| start + needle.len() + rel)
            .unwrap_or(raw.len());
        let stanza = &raw[start..stanza_end];
        let exit_line = format!("exit = {expected_exit}");
        assert!(
            stanza.contains(&exit_line),
            "registries/refusals.toml stanza for {code} must declare `{exit_line}`:\n{stanza}"
        );
    }
}
