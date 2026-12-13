use std::fs;
use std::path::Path;
use std::sync::{Arc, Barrier};
use std::thread;

use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::{CasError, CasStore, ExchangeExpectation, ExchangeRef, StoreLimits};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::{BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent};
use tempfile::TempDir;

fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}

fn expectation(encoding: BodyEncoding) -> ExchangeExpectation {
    ExchangeExpectation::new(
        "synthetic_ticket_v1",
        &EvidenceCutId::new("cut-001").unwrap(),
        ExpectedParent::Head(WireDigest::parse_hex(&"a".repeat(64)).unwrap()),
        "fixture-producer-v1",
        "project-authored-access-v1",
        encoding,
    )
    .unwrap()
}

fn fixture(encoding: BodyEncoding) -> (TempDir, CasStore, ExchangeExpectation) {
    let directory = tempfile::tempdir().unwrap();
    let store = CasStore::open(directory.path(), StoreLimits::default()).unwrap();
    (directory, store, expectation(encoding))
}

fn assert_refusal<T: std::fmt::Debug>(result: Result<T, CasError>, code: &str, exit: u8) {
    let error = result.expect_err("operation must refuse");
    assert_eq!(error.code(), code, "{error}");
    assert_eq!(error.exit_code(), exit, "{error}");
}

fn object_path(root: &Path, manifest: &ExchangeManifest) -> std::path::PathBuf {
    root.join("objects").join(manifest.body.as_str())
}

fn manifest_path(root: &Path, reference: &ExchangeRef) -> std::path::PathBuf {
    root.join("exchanges").join(reference.digest().as_str())
}

/// Install a deliberately untrusted fixture under its true digest, so tests reach
/// canonical/DTO verification instead of merely failing the outer digest check.
fn untrusted_manifest(root: &Path, bytes: &[u8]) -> ExchangeRef {
    let reference = ExchangeRef::from_digest(digest(bytes));
    fs::write(manifest_path(root, &reference), bytes).unwrap();
    reference
}

#[test]
fn opaque_source_bytes_survive_reopen_and_exact_retry() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let body = b"\0ticket\r\n{\"mass\":\"25\"}\xff";
    let manifest = expected.manifest_for(body).unwrap();
    let first = store.put_exchange(body, &manifest, &expected).unwrap();
    let retry = store.put_exchange(body, &manifest, &expected).unwrap();
    assert_eq!(first, retry);
    assert_eq!(
        fs::read(object_path(directory.path(), &manifest)).unwrap(),
        body
    );
    drop(store);

    let reopened = CasStore::open(directory.path(), StoreLimits::default()).unwrap();
    let loaded = reopened.get_exchange(&first, &expected).unwrap();
    assert_eq!(loaded.body, body);
    assert_eq!(loaded.manifest, manifest);
    assert_eq!(
        reopened.put_exchange(body, &manifest, &expected).unwrap(),
        first
    );
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(manifest_path(directory.path(), &first)).unwrap())
            .unwrap();
    assert_eq!(json["bytes"], body.len().to_string());
    assert_eq!(json["body_encoding"], "opaque");
}

#[test]
fn full_blake3_body_address_has_a_fixed_known_answer() {
    let (_directory, store, expected) = fixture(BodyEncoding::Opaque);
    let manifest = expected.manifest_for(b"abc").unwrap();
    assert_eq!(
        manifest.body.as_str(),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85",
    );
    let reference = store.put_exchange(b"abc", &manifest, &expected).unwrap();
    assert_eq!(
        store.get_exchange(&reference, &expected).unwrap().body,
        b"abc"
    );
    let empty = expected.manifest_for(b"").unwrap();
    let empty_ref = store.put_exchange(b"", &empty, &expected).unwrap();
    assert!(
        store
            .get_exchange(&empty_ref, &expected)
            .unwrap()
            .body
            .is_empty()
    );
}

#[test]
fn identical_body_bytes_do_not_authorize_a_different_context() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let other = ExchangeExpectation::new(
        "synthetic_forecast_v1",
        &EvidenceCutId::new("cut-001").unwrap(),
        ExpectedParent::Head(WireDigest::parse_hex(&"a".repeat(64)).unwrap()),
        "fixture-producer-v1",
        "project-authored-access-v1",
        BodyEncoding::Opaque,
    )
    .unwrap();
    let body = b"same underlying bytes";
    let manifest = expected.manifest_for(body).unwrap();
    let other_manifest = other.manifest_for(body).unwrap();
    assert_eq!(manifest.body, other_manifest.body);
    let reference = store.put_exchange(body, &manifest, &expected).unwrap();
    let other_reference = store.put_exchange(body, &other_manifest, &other).unwrap();
    assert_ne!(reference, other_reference);
    assert_refusal(store.get_exchange(&reference, &other), "FQUARRY-REF-231", 6);
    assert_eq!(
        fs::read_dir(directory.path().join("objects"))
            .unwrap()
            .count(),
        1
    );
    assert_eq!(
        fs::read_dir(directory.path().join("exchanges"))
            .unwrap()
            .count(),
        2
    );
}

#[test]
fn every_scope_axis_is_checked_before_put_and_on_read() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let body = b"abc";
    let manifest = expected.manifest_for(body).unwrap();
    let mut mutations = Vec::new();
    let mut m = manifest.clone();
    m.purpose = "other-purpose".to_owned();
    mutations.push(m);
    let mut m = manifest.clone();
    m.cut = "cut-002".to_owned();
    mutations.push(m);
    let mut m = manifest.clone();
    m.parent = ExpectedParent::Genesis;
    mutations.push(m);
    let mut m = manifest.clone();
    m.producer = "other-producer".to_owned();
    mutations.push(m);
    let mut m = manifest.clone();
    m.source_access = "other-access".to_owned();
    mutations.push(m);
    let mut m = manifest.clone();
    m.body_encoding = BodyEncoding::CanonicalJson;
    mutations.push(m);
    for altered in mutations {
        assert_refusal(
            store.put_exchange(body, &altered, &expected),
            "FQUARRY-REF-231",
            6,
        );
    }
    assert_eq!(
        fs::read_dir(directory.path().join("objects"))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(
        fs::read_dir(directory.path().join("exchanges"))
            .unwrap()
            .count(),
        0
    );

    let reference = store.put_exchange(body, &manifest, &expected).unwrap();
    for axis in 0..6 {
        let other = ExchangeExpectation::new(
            if axis == 0 {
                "other-purpose"
            } else {
                "synthetic_ticket_v1"
            },
            &EvidenceCutId::new(if axis == 1 { "cut-002" } else { "cut-001" }).unwrap(),
            if axis == 2 {
                ExpectedParent::Genesis
            } else {
                manifest.parent.clone()
            },
            if axis == 3 {
                "other-producer"
            } else {
                "fixture-producer-v1"
            },
            if axis == 4 {
                "other-access"
            } else {
                "project-authored-access-v1"
            },
            if axis == 5 {
                BodyEncoding::CanonicalJson
            } else {
                BodyEncoding::Opaque
            },
        )
        .unwrap();
        assert_refusal(store.get_exchange(&reference, &other), "FQUARRY-REF-231", 6);
    }
}

#[test]
fn wrong_schema_length_and_digest_are_refused_without_storing_bodies() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let body = b"abc";
    let valid = expected.manifest_for(body).unwrap();
    let mut bad = valid.clone();
    bad.schema = "fquarry.exchange.v999".to_owned();
    assert_refusal(
        store.put_exchange(body, &bad, &expected),
        "FQUARRY-REF-232",
        8,
    );
    let mut bad = valid.clone();
    bad.bytes = ExactU128(4);
    assert_refusal(
        store.put_exchange(body, &bad, &expected),
        "FQUARRY-REF-232",
        8,
    );
    let mut bad = valid;
    bad.body = digest(b"different");
    assert_refusal(
        store.put_exchange(body, &bad, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_eq!(
        fs::read_dir(directory.path().join("objects"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn canonical_json_bodies_are_checked_without_reserializing_source_bytes() {
    let (_directory, store, expected) = fixture(BodyEncoding::CanonicalJson);
    let valid = br#"{"a":"1","b":"2"}"#;
    let manifest = expected.manifest_for(valid).unwrap();
    let reference = store.put_exchange(valid, &manifest, &expected).unwrap();
    assert_eq!(
        store.get_exchange(&reference, &expected).unwrap().body,
        valid
    );
    for invalid in [
        br#"{ "b":"2", "a":"1" }"#.as_slice(),
        br#"{"a":1,"a":2}"#.as_slice(),
        br#"{"a":-0}"#.as_slice(),
        br#"{"a":"\u0061"}"#.as_slice(),
        br#"{"a":1.5}"#.as_slice(),
    ] {
        let manifest = expected.manifest_for(invalid).unwrap();
        assert_refusal(
            store.put_exchange(invalid, &manifest, &expected),
            "FQUARRY-REF-232",
            8,
        );
    }

    let raw_expected = expectation(BodyEncoding::Opaque);
    let raw = br#"{ "b":"2", "a":"1" }"#;
    let raw_manifest = raw_expected.manifest_for(raw).unwrap();
    let raw_ref = store
        .put_exchange(raw, &raw_manifest, &raw_expected)
        .unwrap();
    assert_eq!(
        store.get_exchange(&raw_ref, &raw_expected).unwrap().body,
        raw
    );
}

#[test]
fn persisted_manifest_decoder_refuses_noncanonical_and_invalid_wire_forms() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let manifest = expected.manifest_for(b"abc").unwrap();
    store.put_exchange(b"abc", &manifest, &expected).unwrap();
    let canonical = manifest
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .unwrap();
    let value: serde_json::Value = serde_json::from_slice(&canonical).unwrap();
    let mut invalid = vec![
        [b" ".as_slice(), canonical.as_slice()].concat(),
        String::from_utf8(canonical.clone())
            .unwrap()
            .replacen("{", &format!(r#"{{"schema":"{EXCHANGE_SCHEMA_V1}","#), 1)
            .into_bytes(),
    ];
    for case in 0..10 {
        let mut changed = value.clone();
        match case {
            0 => {
                changed["bytes"] = serde_json::json!(3);
            }
            1 => {
                changed["bytes"] = serde_json::json!("18446744073709551616");
            }
            2 => {
                changed["schema"] = serde_json::json!("fquarry.exchange.v2");
            }
            3 => {
                changed.as_object_mut().unwrap().remove("parent");
            }
            4 => {
                changed["source_access"] = serde_json::json!("");
            }
            5 => {
                changed["unexpected"] = serde_json::json!("field");
            }
            6 => {
                changed["parent"]["extra"] = serde_json::json!("field");
            }
            7 => {
                changed["parent"] = serde_json::json!({"kind":"genesis","digest":null});
            }
            8 => {
                changed["parent"] = serde_json::json!(["head", manifest.body.as_str()]);
            }
            9 => {
                changed["parent"] = serde_json::json!(["genesis", null]);
            }
            _ => unreachable!(),
        }
        invalid.push(to_jcs_bytes(&changed, DecodeBudget::standard()).unwrap());
    }
    let positional = serde_json::json!([
        value["schema"],
        value["bytes"],
        value["body"],
        value["purpose"],
        value["cut"],
        value["parent"],
        value["producer"],
        value["source_access"],
        value["body_encoding"]
    ]);
    invalid.push(to_jcs_bytes(&positional, DecodeBudget::standard()).unwrap());
    for bytes in invalid {
        let reference = untrusted_manifest(directory.path(), &bytes);
        assert_refusal(
            store.get_exchange(&reference, &expected),
            "FQUARRY-REF-232",
            8,
        );
    }
    // Explicit genesis has one accepted object shape, too. A null payload is
    // refused even when the consumer expects genesis rather than a head.
    let genesis = ExchangeExpectation::new(
        manifest.purpose.clone(),
        &EvidenceCutId::new(&manifest.cut).unwrap(),
        ExpectedParent::Genesis,
        manifest.producer.clone(),
        manifest.source_access.clone(),
        BodyEncoding::Opaque,
    )
    .unwrap();
    let genesis_manifest = genesis.manifest_for(b"abc").unwrap();
    let reference = store
        .put_exchange(b"abc", &genesis_manifest, &genesis)
        .unwrap();
    assert_eq!(
        store.get_exchange(&reference, &genesis).unwrap().manifest,
        genesis_manifest
    );
    let mut alias = serde_json::to_value(&genesis_manifest).unwrap();
    alias["parent"]["digest"] = serde_json::Value::Null;
    let bytes = to_jcs_bytes(&alias, DecodeBudget::standard()).unwrap();
    let reference = untrusted_manifest(directory.path(), &bytes);
    assert_refusal(
        store.get_exchange(&reference, &genesis),
        "FQUARRY-REF-232",
        8,
    );
}

#[test]
fn manifest_hash_is_rechecked_after_reopen_and_retry_cannot_repair_it() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let manifest = expected.manifest_for(b"abc").unwrap();
    let reference = store.put_exchange(b"abc", &manifest, &expected).unwrap();
    let path = manifest_path(directory.path(), &reference);
    let mut altered = fs::read(&path).unwrap();
    altered.push(b'\n');
    fs::write(&path, &altered).unwrap();
    drop(store);
    let reopened = CasStore::open(directory.path(), StoreLimits::default()).unwrap();
    assert_refusal(
        reopened.get_exchange(&reference, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_refusal(
        reopened.put_exchange(b"abc", &manifest, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_eq!(fs::read(path).unwrap(), altered);
}

#[test]
fn changed_truncated_or_missing_body_is_refused_and_never_implicitly_repaired() {
    for damage in 0..3 {
        let (directory, store, expected) = fixture(BodyEncoding::Opaque);
        let manifest = expected.manifest_for(b"abc").unwrap();
        let reference = store.put_exchange(b"abc", &manifest, &expected).unwrap();
        let path = object_path(directory.path(), &manifest);
        match damage {
            0 => fs::write(&path, b"abd").unwrap(),
            1 => fs::write(&path, b"ab").unwrap(),
            2 => fs::remove_file(&path).unwrap(),
            _ => unreachable!(),
        }
        let reopened = CasStore::open(directory.path(), StoreLimits::default()).unwrap();
        assert_refusal(
            reopened.get_exchange(&reference, &expected),
            "FQUARRY-REF-232",
            8,
        );
        assert_refusal(
            reopened.put_exchange(b"abc", &manifest, &expected),
            "FQUARRY-REF-232",
            8,
        );
        if damage == 2 {
            assert!(!path.exists());
        } else {
            assert_ne!(fs::read(path).unwrap(), b"abc");
        }
    }
}

#[test]
fn unreferenced_complete_body_is_verified_and_reused_but_corrupt_one_is_not() {
    for corrupt in [false, true] {
        let (directory, store, expected) = fixture(BodyEncoding::Opaque);
        let manifest = expected.manifest_for(b"abc").unwrap();
        let path = object_path(directory.path(), &manifest);
        fs::write(&path, if corrupt { b"abd" } else { b"abc" }).unwrap();
        if corrupt {
            assert_refusal(
                store.put_exchange(b"abc", &manifest, &expected),
                "FQUARRY-REF-232",
                8,
            );
            assert_eq!(fs::read(&path).unwrap(), b"abd");
            assert_eq!(
                fs::read_dir(directory.path().join("exchanges"))
                    .unwrap()
                    .count(),
                0
            );
        } else {
            let reference = store.put_exchange(b"abc", &manifest, &expected).unwrap();
            assert_eq!(
                store.get_exchange(&reference, &expected).unwrap().body,
                b"abc"
            );
        }
    }
}

#[test]
fn missing_exchange_is_an_exchange_integrity_refusal() {
    let (_directory, store, expected) = fixture(BodyEncoding::Opaque);
    let missing = ExchangeRef::from_digest(digest(b"not stored"));
    assert_refusal(
        store.get_exchange(&missing, &expected),
        "FQUARRY-REF-232",
        8,
    );
}

#[test]
fn byte_budgets_bound_writes_declared_lengths_and_actual_persisted_reads() {
    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let body = b"12345678";
    let manifest = expected.manifest_for(body).unwrap();
    let reference = store.put_exchange(body, &manifest, &expected).unwrap();
    let small = StoreLimits {
        body: DecodeBudget::new(4, 16, 4, 4),
        ..StoreLimits::default()
    };
    let bounded = CasStore::open(directory.path(), small).unwrap();
    assert_refusal(
        bounded.put_exchange(body, &manifest, &expected),
        "FQUARRY-REF-236",
        8,
    );
    assert_refusal(
        bounded.get_exchange(&reference, &expected),
        "FQUARRY-REF-236",
        8,
    );

    let small_manifest = CasStore::open(
        directory.path(),
        StoreLimits {
            manifest: DecodeBudget::new(8, 16, 4, 4),
            ..StoreLimits::default()
        },
    )
    .unwrap();
    assert_refusal(
        small_manifest.get_exchange(&reference, &expected),
        "FQUARRY-REF-236",
        8,
    );
    assert_refusal(
        small_manifest.put_exchange(body, &manifest, &expected),
        "FQUARRY-REF-236",
        8,
    );

    let small_body = b"abc";
    let small_body_manifest = expected.manifest_for(small_body).unwrap();
    let small_ref = store
        .put_exchange(small_body, &small_body_manifest, &expected)
        .unwrap();
    fs::write(
        object_path(directory.path(), &small_body_manifest),
        b"far too many bytes",
    )
    .unwrap();
    // A stored object longer than its manifest declares is corrupt: the same integrity
    // refusal (232) whether or not the overrun also exceeds the reader's body budget
    // (review #26(3): this was 236 under the small budget and 232 under the default one).
    assert_refusal(
        bounded.get_exchange(&small_ref, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_refusal(
        store.get_exchange(&small_ref, &expected),
        "FQUARRY-REF-232",
        8,
    );
    // One byte over the declared length, well inside both budgets, is the same defect.
    fs::write(object_path(directory.path(), &small_body_manifest), b"abcd").unwrap();
    for reader in [&bounded, &store] {
        assert_refusal(
            reader.get_exchange(&small_ref, &expected),
            "FQUARRY-REF-232",
            8,
        );
    }
    // Control: the intact body still loads under the small budget.
    fs::write(
        object_path(directory.path(), &small_body_manifest),
        small_body,
    )
    .unwrap();
    assert_eq!(
        bounded.get_exchange(&small_ref, &expected).unwrap().body,
        small_body
    );
}

#[test]
fn canonical_body_decoding_has_structural_and_decoded_string_budgets() {
    for budget in [
        DecodeBudget::new(1024, 1024, 1, 16),
        DecodeBudget::new(1024, 1024, 16, 1),
        DecodeBudget::new(1024, 2, 16, 16),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = CasStore::open(
            directory.path(),
            StoreLimits {
                body: budget,
                ..StoreLimits::default()
            },
        )
        .unwrap();
        let expected = expectation(BodyEncoding::CanonicalJson);
        let body = br#"{"a":{"b":"long"}}"#;
        let manifest = expected.manifest_for(body).unwrap();
        assert_refusal(
            store.put_exchange(body, &manifest, &expected),
            "FQUARRY-REF-236",
            8,
        );
        assert_eq!(
            fs::read_dir(directory.path().join("objects"))
                .unwrap()
                .count(),
            0
        );
    }
}

#[test]
fn parallel_puts_from_independent_handles_are_immutable_exact_retries() {
    let (directory, _store, expected) = fixture(BodyEncoding::CanonicalJson);
    let body = br#"{"mass":"25","ticket":"001"}"#;
    let manifest = expected.manifest_for(body).unwrap();
    let barrier = Arc::new(Barrier::new(8));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let path = directory.path().to_owned();
        let barrier = Arc::clone(&barrier);
        let expected = expected.clone();
        let manifest = manifest.clone();
        handles.push(thread::spawn(move || {
            let store = CasStore::open(path, StoreLimits::default()).unwrap();
            barrier.wait();
            store.put_exchange(body, &manifest, &expected).unwrap()
        }));
    }
    let references: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(
        references
            .iter()
            .all(|reference| reference == &references[0])
    );
    let reopened = CasStore::open(directory.path(), StoreLimits::default()).unwrap();
    assert_eq!(
        reopened
            .get_exchange(&references[0], &expected)
            .unwrap()
            .body,
        body
    );
    assert_eq!(
        fs::read_dir(directory.path().join("objects"))
            .unwrap()
            .count(),
        1
    );
    assert_eq!(
        fs::read_dir(directory.path().join("exchanges"))
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn invalid_limits_and_non_directory_roots_are_refused() {
    let directory = tempfile::tempdir().unwrap();
    let mut limits = StoreLimits::default();
    limits.body.max_encoded_bytes = usize::MAX;
    assert_refusal(
        CasStore::open(directory.path(), limits),
        "FQUARRY-REF-235",
        5,
    );
    let file = directory.path().join("not-a-directory");
    fs::write(&file, b"existing user bytes").unwrap();
    assert_refusal(
        CasStore::open(&file, StoreLimits::default()),
        "FQUARRY-REF-232",
        8,
    );
    assert_eq!(fs::read(file).unwrap(), b"existing user bytes");
}

#[cfg(unix)]
#[test]
fn symlink_namespaces_and_objects_are_refused_without_touching_the_target() {
    use std::os::unix::fs::symlink;
    let outer = tempfile::tempdir().unwrap();
    let namespace_target = outer.path().join("target");
    fs::create_dir(&namespace_target).unwrap();
    let root = outer.path().join("cas");
    fs::create_dir(&root).unwrap();
    symlink(&namespace_target, root.join("objects")).unwrap();
    assert_refusal(
        CasStore::open(&root, StoreLimits::default()),
        "FQUARRY-REF-232",
        8,
    );

    let (directory, store, expected) = fixture(BodyEncoding::Opaque);
    let manifest = expected.manifest_for(b"abc").unwrap();
    let reference = store.put_exchange(b"abc", &manifest, &expected).unwrap();
    let target = outer.path().join("source");
    fs::write(&target, b"abc").unwrap();
    let object = object_path(directory.path(), &manifest);
    fs::remove_file(&object).unwrap();
    symlink(&target, &object).unwrap();
    assert_refusal(
        store.get_exchange(&reference, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_refusal(
        store.put_exchange(b"abc", &manifest, &expected),
        "FQUARRY-REF-232",
        8,
    );
    assert_eq!(fs::read(target).unwrap(), b"abc");
}
