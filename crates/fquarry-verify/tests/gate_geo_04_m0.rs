//! `BD-052` (`GATE-GEO-04` M0) verifier rerun, Defect #9 planted negatives, and single-type-owner checks.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::geo_m0::{
    GATE_GEO_04_M0_CUT, GATE_GEO_04_ROSTER_INPUT_NAME, gate_geo_04_m0_roster_digest,
    hash_exchange_dir, read_case_from_exchange_dir, rerun_gate_geo_04_m0_v1,
};
use fquarry_wire::exchange::geo::FQUARRY_REF_207;
use tempfile::tempdir;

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
        name: GATE_GEO_04_ROSTER_INPUT_NAME.into(),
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
    assert_eq!(o1.len(), 3);
    assert_eq!(o1[0].name, "gate_geo_04_exchange_pack");
    assert_eq!(o1[0].digest, gate_geo_04_m0_roster_digest());

    // Confirm on-disk fixture directory hashes identically to embedded exchange pack.
    let root = repo_root();
    let fix_dir = root.join("crates/fquarry-verify/fixtures/known_answers/gate-geo-04");
    assert_eq!(
        hash_exchange_dir(&fix_dir).expect("hash fixtures dir"),
        gate_geo_04_m0_roster_digest()
    );

    // BD-052 AC #10 single-type-owner checks across the entire repository!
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

#[test]
fn planted_negatives_for_bd052_defect9_extra_input_tampered_digest_and_body_byte_flip() {
    let argv = vec![
        "--mode".into(),
        "gate-geo-04-m0-v1".into(),
        "--cut".into(),
        GATE_GEO_04_M0_CUT.into(),
    ];

    // 1. Extra unexpected PinnedInput alongside valid roster MUST be rejected!
    let extra_inputs = vec![
        PinnedInput {
            name: GATE_GEO_04_ROSTER_INPUT_NAME.into(),
            digest: gate_geo_04_m0_roster_digest(),
            provenance: FixtureProvenance::SealedGenerated,
        },
        PinnedInput {
            name: "unexpected_extra_input".into(),
            digest: blake3_wire_digest(b"smuggled"),
            provenance: FixtureProvenance::SealedGenerated,
        },
    ];
    assert!(
        rerun_gate_geo_04_m0_v1(&extra_inputs, &argv).is_err(),
        "extra unexpected PinnedInput must fail closed"
    );

    // 2. Mismatched roster digest MUST fail!
    let bad_digest_inputs = vec![PinnedInput {
        name: GATE_GEO_04_ROSTER_INPUT_NAME.into(),
        digest: blake3_wire_digest(b"GATE-GEO-04:M0:P1,N1,N2,N3,N4"),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    assert!(
        rerun_gate_geo_04_m0_v1(&bad_digest_inputs, &argv).is_err(),
        "old static string digest must not satisfy real exchange-pack digest"
    );

    // 3. 1-byte tamper in on-disk p1.body.jcs.json MUST refuse FQUARRY-REF-207 (exit 8)!
    let root = repo_root();
    let src_dir = root.join("crates/fquarry-verify/fixtures/known_answers/gate-geo-04");
    let tmp = tempdir().expect("tempdir");
    for entry in fs::read_dir(&src_dir).expect("read fixtures dir") {
        let entry = entry.expect("entry");
        fs::copy(entry.path(), tmp.path().join(entry.file_name())).expect("copy fixture");
    }
    let body_path = tmp.path().join("p1.body.jcs.json");
    let mut tampered = fs::read(&body_path).expect("read p1 body");
    let last = tampered.len() - 2;
    tampered[last] ^= 0x01;
    fs::write(&body_path, tampered).expect("write tampered body");

    let out = read_case_from_exchange_dir(tmp.path(), "P1").expect("read tampered P1");
    assert_eq!(out.exit_code, 8);
    assert_eq!(
        out.refusal.as_ref().map(|r| r.refusal_code.as_str()),
        Some(FQUARRY_REF_207)
    );
}
