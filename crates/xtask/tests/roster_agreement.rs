//! The roster rule of `xtask registry-check` (BD-019.07), on the repository's own registries and on copies
//! of them with one change each.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use tempfile::TempDir;
use xtask::gen_refusals::run_registry_check_cli;
use xtask::roster_agreement::check;

const DIALECTS: &str = "registries/dialects.toml";
const ROSTER: &str = "registries/m0_week1_mirror.toml";
/// Of the roster frozen on 2026-11-29 (BD-018.01).
const FROZEN_SHA256: &str = "5bbc1a498f00faaa9fbe1955a0c1d85821a27614baaf83844ed01f5faacf2cc4";
const REVISED: &str = "registries/m0_week1_mirror_r2.toml";
/// Of its revision (BD-018.04).
const REVISED_SHA256: &str = "ba0230d540905d9ac8242e06ea9a80a4a106c68f5620af34dddf370c25a4371a";
const WITH_ROWS: &str = "registries/m0_week1_mirror_r3.toml";
/// Of its second revision (BD-018.06).
const WITH_ROWS_SHA256: &str = "cbc9211dc7b47772fc1e63e99b8b3ecd9e4f187c6306dd5c2e9e9b1fb8ded6ae";
const WITH_LINKED_FILES: &str = "registries/m0_week1_mirror_r4.toml";
/// Of its third revision (BD-018.07).
const WITH_LINKED_FILES_SHA256: &str =
    "704d5f96479e77cff2a1c41391a7778188b1721c1046bcbdcd347276332fc89b";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder with the registries that `registry-check` reads.
fn copy() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("registries")).unwrap();
    for file in [
        DIALECTS,
        ROSTER,
        REVISED,
        WITH_ROWS,
        WITH_LINKED_FILES,
        "registries/refusals.toml",
    ] {
        fs::copy(repository().join(file), dir.path().join(file)).unwrap();
    }
    dir
}

/// Replaces the one place where `file` has `old`.
fn change(dir: &TempDir, file: &str, old: &str, new: &str) {
    let path = dir.path().join(file);
    let text = fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches(old).count(), 1, "`{old}` in {file}");
    fs::write(path, text.replace(old, new)).unwrap();
}

fn exit_code(root: &Path) -> i32 {
    run_registry_check_cli(&["--root".into(), root.to_str().unwrap().into()])
}

#[test]
fn every_entry_of_both_rosters_resolves() {
    let report = check(&repository()).unwrap();
    // Counted from the five files with a separate reader: 104 entries, 111 in each of two revisions, and 114.
    let entries = 104 + 111 + 111 + 114;
    assert_eq!(
        (report.entries, report.with_dialect),
        (entries, 37 + 40 + 40 + 43)
    );
    let expected = [
        ("Document", 16 + 19 + 19 + 19),
        ("IndexPage", 18 + 19 + 19 + 19),
        ("NoFile", 32 + 32 + 32 + 32),
        ("ServiceDescription", 1 + 1 + 1 + 1),
    ];
    assert_eq!(report.not_tabular, BTreeMap::from(expected));
    let pins = [
        (ROSTER, FROZEN_SHA256),
        (REVISED, REVISED_SHA256),
        (WITH_ROWS, WITH_ROWS_SHA256),
        (WITH_LINKED_FILES, WITH_LINKED_FILES_SHA256),
    ];
    let pins = pins.map(|(path, sha256)| (path.to_owned(), sha256.to_owned()));
    assert_eq!(report.rosters, BTreeMap::from(pins));
    assert_eq!(exit_code(&repository()), 0);
}

#[test]
fn a_removed_or_wrong_mapping_fails_the_registry_check() {
    let cases = [
        (
            DIALECTS,
            "\"eia.diesel\" = \"eia_macro_csv_v1\"\n",
            "",
            "`eia.diesel` names `eia_diesel_html_v1`, which is not registered for it",
        ),
        (
            DIALECTS,
            "\"eia.power\" = \"eia_macro_csv_v1\"",
            "\"eia.power\" = \"eia_power_v9\"",
            "`eia.power` is read as `eia_power_v9`, which is not a registered dialect",
        ),
        (
            DIALECTS,
            "  \"va.dmm.hub\",\n",
            "",
            "`va.dmm.hub` names `va_dmm_hub_html_v1`, which is not registered for it",
        ),
        (
            DIALECTS,
            "source_ids = [\"msha.mines\", ",
            "source_ids = [",
            "`msha.mines` names `msha_pipe_zip_v1`, which is not registered for it",
        ),
        (
            DIALECTS,
            "  \"pa.dep_im.2012\",\n",
            "  \"pa.dep_im.2012\",\n  \"msha.mines\",\n",
            "`msha.mines` is listed as having no file, but a roster can fetch it",
        ),
        (
            ROSTER,
            "milestone = \"M0\"\n",
            "milestone = \"M0\"\n\n",
            "`registries/m0_week1_mirror.toml` has SHA-256",
        ),
    ];
    for (file, old, new, expected) in cases {
        let dir = copy();
        assert_eq!(exit_code(dir.path()), 0);
        change(&dir, file, old, new);
        let found = check(dir.path()).unwrap_err();
        assert!(
            found.iter().any(|line| line.contains(expected)),
            "{expected}: {found:?}"
        );
        assert_eq!(exit_code(dir.path()), 8, "{expected}");
    }
}
