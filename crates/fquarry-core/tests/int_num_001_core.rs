//! Cross-check tests between `fquarry-core` (`registries/refusals.toml`, `ExactRatio`) and the
//! `BD-021.15` (`fq-qe9`, `INT-NUM-001` M0 verifier-side slice) refusal codes and exact rationals.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_core::money::ExactRatio;
use fquarry_core::registry::load_refusals_registry_str;

const EXPECTED_INT_NUM_CASE_FIXTURES: usize = 53;
const INT_NUM_CASE_FIXTURE_SCHEMA: &str = "fquarry.int_num_001.fixture.v1";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn is_int_num_case_fixture(path: &Path) -> Result<bool, String> {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return Ok(false);
    };
    if !name.starts_with("int-") || !name.ends_with(".toml") {
        return Ok(false);
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("read `{}`: {e}", path.display()))?;
    let doc: toml::Value =
        toml::from_str(&raw).map_err(|e| format!("parse TOML `{}`: {e}", path.display()))?;
    Ok(
        doc.get("schema_version").and_then(toml::Value::as_str)
            == Some(INT_NUM_CASE_FIXTURE_SCHEMA),
    )
}

fn count_int_num_case_fixtures(dir: &Path) -> Result<usize, String> {
    let mut count = 0usize;
    for entry in fs::read_dir(dir).map_err(|e| format!("read dir `{}`: {e}", dir.display()))? {
        let path = entry
            .map_err(|e| format!("dir entry in `{}`: {e}", dir.display()))?
            .path();
        if path.is_file() && is_int_num_case_fixture(&path)? {
            count += 1;
        }
    }
    Ok(count)
}

fn verify_int_num_case_fixture_count(dir: &Path) -> Result<usize, String> {
    let count = count_int_num_case_fixtures(dir)?;
    if count != EXPECTED_INT_NUM_CASE_FIXTURES {
        return Err(format!(
            "expected {EXPECTED_INT_NUM_CASE_FIXTURES} INT-NUM-001 case fixtures (`int-*.toml` with schema_version `{INT_NUM_CASE_FIXTURE_SCHEMA}`) in `{}`, found {count}",
            dir.display()
        ));
    }
    Ok(count)
}

struct TempFixtureCopy {
    path: PathBuf,
}

impl TempFixtureCopy {
    fn from_dir(src: &Path) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock after epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "fquarry_int_num_001_core_neg_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("create temp fixture copy dir");
        for entry in fs::read_dir(src).expect("read source fixture dir") {
            let entry = entry.expect("source dir entry");
            let path = entry.path();
            if path.is_file() {
                let dst = dir.join(entry.file_name());
                fs::copy(&path, &dst).expect("copy fixture file to temp dir");
            }
        }
        Self { path: dir }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempFixtureCopy {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn int_num_001_refusal_codes_match_canonical_registry_rows() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    let reg = load_refusals_registry_str(&raw).expect("parse refusals registry");

    for (code, expected_exit) in [
        ("FQUARRY-REF-530", 8u8),
        ("FQUARRY-REF-531", 4u8),
        ("FQUARRY-REF-439", 8u8),
        ("FQUARRY-REF-233", 8u8),
    ] {
        let row = reg
            .data
            .refusals
            .iter()
            .find(|r| r.code == code)
            .unwrap_or_else(|| panic!("missing `{code}` in registries/refusals.toml"));
        assert_eq!(
            row.exit, expected_exit,
            "unexpected exit code for `{code}` in registries/refusals.toml"
        );
    }
}

#[test]
fn alpha_spending_and_ka_agg_34_mixture_match_core_exact_ratio() {
    // Superiority alpha_i = 0.05 / [i(i+1)] and sum_{i=1..=100} = 5/101
    let mut sum = ExactRatio::from_integer(0);
    for i in 1u128..=100 {
        let term = ExactRatio::new(1, 20 * i * (i + 1)).unwrap();
        if i == 1 {
            assert_eq!(term, ExactRatio::new(1, 40).unwrap());
        } else if i == 2 {
            assert_eq!(term, ExactRatio::new(1, 120).unwrap());
        } else if i == 3 {
            assert_eq!(term, ExactRatio::new(1, 240).unwrap());
        } else if i == 4 {
            assert_eq!(term, ExactRatio::new(1, 400).unwrap());
        } else if i == 10 {
            assert_eq!(term, ExactRatio::new(1, 2200).unwrap());
        }
        sum = sum.checked_add(term).unwrap();
    }
    assert_eq!(sum, ExactRatio::new(5, 101).unwrap());

    // KA-AGG-34 two-component mixture: 0.98 * 0.01 + 0.02 * 0.90 = 139/5000 = 0.0278 exactly
    let w1 = ExactRatio::new(98, 100).unwrap();
    let p1 = ExactRatio::new(1, 100).unwrap();
    let w2 = ExactRatio::new(2, 100).unwrap();
    let p2 = ExactRatio::new(9, 10).unwrap();
    let mix = w1
        .checked_mul(p1)
        .unwrap()
        .checked_add(w2.checked_mul(p2).unwrap())
        .unwrap();
    assert_eq!(mix, ExactRatio::new(139, 5000).unwrap());

    // Verify all 53 int-num-001 case fixture files exist on disk (excluding roster/non-case TOMLs
    // such as h-rayon-roster.toml).
    let fdir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/int-num-001");
    let case_count = verify_int_num_case_fixture_count(&fdir)
        .expect("expected exactly 53 INT-NUM-001 case fixtures in int-num-001/");
    assert_eq!(case_count, EXPECTED_INT_NUM_CASE_FIXTURES);
}

#[test]
fn planted_negative_extra_non_case_toml_ignored_and_removed_case_fails() {
    let fdir = repo_root().join("crates/fquarry-verify/fixtures/known_answers/int-num-001");
    let copy = TempFixtureCopy::from_dir(&fdir);

    // Baseline temp copy (which includes h-rayon-roster.toml alongside the 53 case fixtures)
    // must still count exactly 53 case fixtures.
    assert_eq!(
        verify_int_num_case_fixture_count(copy.path()),
        Ok(EXPECTED_INT_NUM_CASE_FIXTURES)
    );

    // Planted negative 1: adding extra non-case `.toml` files (both non-`int-` and `int-`-prefixed
    // with a non-case schema_version) must NOT alter the 53 case fixture count.
    fs::write(
        copy.path().join("extra-non-case.toml"),
        "schema_version = \"fquarry.non_case.v1\"\nnote = \"ignored\"\n",
    )
    .expect("write extra-non-case.toml");
    fs::write(
        copy.path().join("int-extra-non-case.toml"),
        "schema_version = \"fquarry.int_num_001.h_rayon_roster.v1\"\nnote = \"ignored\"\n",
    )
    .expect("write int-extra-non-case.toml");
    assert_eq!(
        verify_int_num_case_fixture_count(copy.path()),
        Ok(EXPECTED_INT_NUM_CASE_FIXTURES),
        "extra non-case TOML files must not change the INT-NUM-001 case fixture count"
    );

    // Planted negative 2: removing one real case fixture must drop the count to 52 and fail.
    fs::remove_file(copy.path().join("int-z-01.toml")).expect("remove int-z-01.toml from copy");
    assert_eq!(count_int_num_case_fixtures(copy.path()), Ok(52));
    let err = verify_int_num_case_fixture_count(copy.path())
        .expect_err("removing a case fixture must fail the 53-case check");
    assert!(
        err.contains("expected 53") && err.contains("found 52"),
        "unexpected error detail: {err}"
    );
}
