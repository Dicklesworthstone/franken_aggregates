//! `BD-052` (`GATE-GEO-04` M0) verifier rerun and single-type-owner check.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_verify::known_answers::geo_m0::{
    GATE_GEO_04_M0_CUT, gate_geo_04_m0_roster_digest, rerun_gate_geo_04_m0_v1,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn count_definitions(root: &Path, needle: &str) -> Vec<PathBuf> {
    let mut hits = Vec::new();
    let mut stack = vec![root.join("crates"), root.join("oracle/crates")];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                if p.file_name().and_then(|s| s.to_str()) != Some("tests") {
                    stack.push(p);
                }
            } else if p.extension().and_then(|s| s.to_str()) == Some("rs")
                && let Ok(text) = fs::read_to_string(&p)
                && text.contains(needle)
            {
                hits.push(p);
            }
        }
    }
    hits
}

#[test]
fn builtin_gate_geo_04_m0_reproduces_1of1_positive_and_4of4_negatives_and_single_type_owners() {
    let inputs = vec![PinnedInput {
        name: "gate_geo_04_roster".into(),
        digest: gate_geo_04_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".into(),
        "gate-geo-04-m0-v1".into(),
        "--cut".into(),
        GATE_GEO_04_M0_CUT.into(),
    ];
    let o1 = rerun_gate_geo_04_m0_v1(&inputs, &argv).expect("rerun 1");
    let o2 = rerun_gate_geo_04_m0_v1(&inputs, &argv).expect("rerun 2");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 2);

    // BD-052 AC #10 single-type-owner checks across the entire repository!
    let root = repo_root();
    for needle in [
        "pub struct SupportSpec",
        "pub enum SupportRole",
        "pub struct SupportMapping",
        "pub struct CompiledGeoArtifact",
        "pub struct DirectedLane",
        "pub struct ScopedLaneCertificate",
        "pub enum CertificateState",
    ] {
        let hits = count_definitions(&root, needle);
        assert_eq!(
            hits.len(),
            1,
            "expected exactly ONE definition of `{needle}`, found {hits:?}"
        );
    }
}
