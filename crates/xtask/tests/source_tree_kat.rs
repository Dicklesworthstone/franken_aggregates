#![forbid(unsafe_code)]
//! Producer side of the BD-001.01 `CleanBuildManifest.source_tree` known answer shared with the
//! independent verifier (`crates/fquarry-verify/tests/verify_unit.rs`,
//! `source_tree_digest_matches_bd001_producer_known_answer`). `fquarry-verify --source-tree`
//! re-hashes a clean tree and must reach the digest `hash_source_tree` wrote into the manifest;
//! pinning both implementations to one externally derived value (`b3sum`, derivation in
//! `crates/fquarry-verify/tests/fixtures/README.md`) keeps them from drifting apart.

use std::fs;
use std::path::Path;

use xtask::scope::hash_source_tree;

/// `BLAKE3(u64_be(34) || "fquarry.clean_build.source_tree.v1" || JCS(entries))` over the two
/// hashed files of `write_fixture`.
const SOURCE_TREE_KAT: &str = "0ff6e40c363c9e5c4c73b1e6d606f662ec86b8bcae059fc75e76282e46005891";

/// Two hashed files plus entries the skip rules must drop (top-level and nested skipped
/// directories, and a skipped file name). Identical to the verifier-side fixture.
fn write_fixture(root: &Path) {
    for (rel, bytes) in [
        ("Cargo.toml", &b"[workspace]\n"[..]),
        ("src/lib.rs", b"pub fn f() {}\n"),
        ("target/debug/junk", b"x"),
        ("data/raw.csv", b"1,2\n"),
        ("crates/a/runs/log.txt", b"nested skip"),
        (".DS_Store", b"ds"),
    ] {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, bytes).expect("write fixture file");
    }
}

#[test]
fn hash_source_tree_matches_shared_known_answer() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_fixture(tmp.path());
    let mut violations = Vec::new();
    let digest = hash_source_tree(tmp.path(), &mut violations);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(digest.to_hex(), SOURCE_TREE_KAT);

    // Planted negative: one more hashed file moves the digest off the known answer.
    fs::write(tmp.path().join("src/extra.rs"), b"// untracked\n").expect("write extra");
    let moved = hash_source_tree(tmp.path(), &mut violations);
    assert!(violations.is_empty(), "{violations:?}");
    assert_ne!(moved.to_hex(), SOURCE_TREE_KAT);
}

/// A clean build on an rch worker has rch's archive and scratch folders beside the commit's files. The digest must still
/// be the commit's, or no such build could be shown to come from it. Any other file still counts.
#[test]
fn what_rch_adds_to_a_clean_build_is_not_source() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_fixture(tmp.path());
    for (rel, bytes) in [
        (".rch-clean-overlay-base.tar", &b"the commit's archive"[..]),
        (".rch-tmp/rustc.tmp", b"scratch"),
        (".rch-go/cache/x", b"cache"),
    ] {
        let path = tmp.path().join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, bytes).expect("write");
    }
    let mut violations = Vec::new();
    let digest = hash_source_tree(tmp.path(), &mut violations);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(digest.to_hex(), SOURCE_TREE_KAT);

    fs::write(tmp.path().join(".rch-other"), b"not rch's").expect("write");
    let moved = hash_source_tree(tmp.path(), &mut violations);
    assert_ne!(moved.to_hex(), SOURCE_TREE_KAT);
}

/// The producer follows symlinks, so a symlinked skip lane (`target -> elsewhere`) is skipped and
/// the digest stays on the known answer; the verifier mirrors this
/// (`symlinked_skip_lane_is_skipped_like_the_producer`).
#[cfg(unix)]
#[test]
fn hash_source_tree_skips_symlinked_skip_lane() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let elsewhere = tempfile::tempdir().expect("tempdir");
    write_fixture(tmp.path());
    fs::remove_dir_all(tmp.path().join("target")).expect("drop real target dir");
    fs::write(elsewhere.path().join("junk"), b"x").expect("write junk");
    std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join("target")).expect("symlink");

    let mut violations = Vec::new();
    let digest = hash_source_tree(tmp.path(), &mut violations);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(digest.to_hex(), SOURCE_TREE_KAT);
}
