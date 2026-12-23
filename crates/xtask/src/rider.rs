//! `xtask check-rider` — per-target `LICENSE`-byte closure resolver, audited SHA-256 (`sha2`)
//! and Ed25519 (`ed25519-dalek`) verification, strict `FMT-RIDER-1` TOML loader, F.1 negative
//! control & single-field mutation runner, `rider-status` `FMT-ENV-1` envelope emitter, and
//! GATE-LIC-01 evidence bundler (WP-08 / BD-019.01, plan §§38.3–38.10, Appendix F.1 & F.4).
//!
//! Architecture (BoldSpring ruling #40292):
//! - `fquarry-core::data_contract::rider` holds pure types and pure `G-LIC-RIDER` validation only
//!   (`fquarry-wire` + `serde`; zero crypto crates, zero `toml`, zero trait injection).
//! - `xtask::rider` owns all I/O, audited SHA-256 (`sha2 =0.10.9`), audited strict Ed25519
//!   signature verification (`ed25519-dalek =2.2.0`), and strict TOML decoding (`toml`).
//!
//! Wiring (owned by `BoldSpring` / `CalmPanther` in `Cargo.toml`, `franken-stack.lock`, `crates/xtask/`):
//! - Root `Cargo.toml` `[workspace.dependencies]`: `ed25519-dalek = "2.2"`, `sha2 = "0.10"`.
//! - `franken-stack.lock`: add `[[records]]` for `sha2 =0.10.9` and `ed25519-dalek =2.2.0`.
//! - `crates/xtask/Cargo.toml`: add `fquarry-core = { path = "../fquarry-core" }`,
//!   `ed25519-dalek.workspace = true`, `sha2.workspace = true`.
//! - `crates/xtask/src/lib.rs`: add `pub mod rider;`
//! - `crates/xtask/src/allowlist.rs`: register `check-rider` (Lesson L18).
//! - `crates/xtask/src/main.rs`: dispatch `"check-rider" => xtask::rider::run_cli(&args[1..])`.
//!
//! Honesty & owner-gated guarantees:
//! - No key is committed. Only the owner runs `check-rider sign`, which writes the signatures and the public
//!   identity in `registries/rider_trust.json`; no agent signs a real disposition.
//! - While that file (or `--trust-root <json>`) holds `null`, dispositions report `unsigned / pending_owner_review`
//!   and `G-LIC-RIDER` stays fail-closed (`FQUARRY-REF-269`, exit 7).
//! - F.1 single-field mutation controls generate a fresh ephemeral in-memory key strictly for that
//!   invocation (`is_test_trust_root = true`), never written to disk and never committed as a trust root.
//! - Producer runs emit `PassSelfVerified` only; independent `Pass` belongs solely to `fquarry-verify`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, Signer, SigningKey};
use fquarry_core::data_contract::rider::{
    AccessPath, AccessPlanSpec, Digest, EPHEMERAL_TEST_KEY_ID_PREFIX, EpochRef, FQUARRY_REF_269,
    FQUARRY_REF_269_EXIT, FQUARRY_REF_269_REMEDY, FaFixtureReceiptOutcome, FullCommitPin,
    GateEvaluationMode, LicenceClassification, OPEN_LIC_1_ID, OpenLic1PermissionStatus,
    PRODUCER_VERDICT_OWNER_SELF_VERIFIED, PRODUCER_VERDICT_TEST_ONLY, PrincipalId,
    RegistryDispositionEntry, ResolvedLicenseTarget, ReviewSignatureCheck, RiderAdmissionReceipt,
    RiderDisposition, RiderDispositionRegistry, RiderRefusal, RiderRefusalReason, RiderStatusQuery,
    SignatureReceiptRef, SignatureStatus, SingleFieldMutationKind, TargetIdentityKind,
    TargetResolutionInput, TrustRootClass, TrustedReviewIdentity, apply_single_field_mutation,
    build_rider_status_envelope, classify_license_bytes, evaluate_g_lic_rider,
    evaluate_g_lic_rider_with_mode, recheck_fa_fixture_workflow_with_mode,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::steplog::blake3_digest;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as Sha2Digest, Sha256};

use crate::sign_collection::load_signing_key;
use crate::stack_use::{Posture, StackLockFile, parse_and_validate_stack_lock};

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_IO: i32 = 5;
const EXIT_AUTH_DENIED: i32 = FQUARRY_REF_269_EXIT as i32;
const EXIT_VERIFY_FAILURE: i32 = 8;

/// Default evaluation timestamp inside the M0 disposition window (`2026-11-30T00:00:00Z`).
pub const DEFAULT_M0_EVAL_UTC: i64 = 1_795_996_800;

static EPHEMERAL_TEST_KEY_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Compute SHA-256 of raw `LICENSE` bytes directly using audited `sha2::Sha256`.
pub fn compute_license_sha256(bytes: &[u8]) -> Digest {
    let out = Sha256::digest(bytes);
    let hex = encode_lower_hex(&out);
    Digest::parse_hex(&hex).expect("SHA-256 produces 64 lowercase hex chars")
}

pub use fquarry_ledger::rider_review::{
    owner_review_identity, verify_disposition_signature_for_mode,
};

/// Verify a `RiderDisposition.review_signature` against an optional `TrustedReviewIdentity`,
/// returning `ReviewSignatureCheck::Verified { trust_class, .. }` stamped with the identity's
/// true `TrustRootClass` (which `evaluate_g_lic_rider` still refuses in `ProductionOwnerOnly`
/// mode when `trust_class == TrustRootClass::EphemeralTestOnly`).
pub fn verify_disposition_signature(
    disposition: &RiderDisposition,
    trusted_identity: Option<&TrustedReviewIdentity>,
) -> ReviewSignatureCheck {
    verify_disposition_signature_for_mode(
        disposition,
        trusted_identity,
        GateEvaluationMode::EphemeralTestOnly,
    )
}

/// Load the owner's `TrustedReviewIdentity` from a file. A file that names none, or a test key, is refused with
/// `FQUARRY-REF-269` (exit 7).
pub fn load_trusted_review_identity(path: &Path) -> Result<TrustedReviewIdentity, RiderRefusal> {
    let pending = |why: String| {
        RiderRefusal::new(
            RiderRefusalReason::PendingOwnerReviewSignature,
            format!("trusted review identity `{}`: {why}", path.display()),
        )
    };
    let raw = fs::read(path).map_err(|e| pending(e.to_string()))?;
    owner_review_identity(&raw)?.ok_or_else(|| pending("the file names no identity".to_string()))
}

/// Ephemeral in-memory Ed25519 keypair generated strictly at runtime for test and F.1 mutation
/// control execution (`is_test_trust_root = true`). Never committed or written as a trust root.
pub struct EphemeralTestSigner {
    key_id: String,
    signing_key: SigningKey,
}

impl EphemeralTestSigner {
    /// Generate a fresh runtime-only ephemeral Ed25519 keypair labelled test-only.
    pub fn generate(label: &str) -> Self {
        let seq = EPHEMERAL_TEST_KEY_COUNTER.fetch_add(1, Ordering::Relaxed);
        let now_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"fquarry.ephemeral_test_only_review_key.v1");
        hasher.update(label.as_bytes());
        hasher.update(&std::process::id().to_le_bytes());
        hasher.update(&seq.to_le_bytes());
        hasher.update(&now_nanos.to_le_bytes());
        let seed: [u8; 32] = *hasher.finalize().as_bytes();
        Self {
            key_id: format!("{EPHEMERAL_TEST_KEY_ID_PREFIX}{label}:{seq}"),
            signing_key: SigningKey::from_bytes(&seed),
        }
    }

    /// Public trust-root entry marked `is_test_trust_root = true`.
    pub fn trusted_identity(&self) -> TrustedReviewIdentity {
        let vk = self.signing_key.verifying_key();
        TrustedReviewIdentity {
            key_id: self.key_id.clone(),
            algorithm: "ed25519".to_string(),
            public_key_hex: encode_lower_hex(vk.as_bytes()),
            is_test_trust_root: true,
        }
    }

    /// Sign an in-memory `RiderDisposition` clone over the dedicated ephemeral test-only domain
    /// tag (`RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG`) so this signature can NEVER verify under
    /// an `Owner` trust root even if `is_test_trust_root` is tampered to `false`.
    pub fn sign_disposition(
        &self,
        disposition: &RiderDisposition,
    ) -> Result<RiderDisposition, RiderRefusal> {
        let preimage = disposition
            .canonical_signing_preimage_for_trust_class(TrustRootClass::EphemeralTestOnly)?;
        let sig: Signature = self.signing_key.sign(&preimage);
        let mut signed = disposition.clone();
        signed.review_signature = SignatureReceiptRef {
            status: SignatureStatus::Signed,
            key_id: self.key_id.clone(),
            algorithm: "ed25519".to_string(),
            signature_hex: encode_lower_hex(&sig.to_bytes()),
        };
        Ok(signed)
    }
}

/// Sign the rows of the rider registry `text` that `workflows` names, or every row if it names none, with the owner's
/// review key. Returns the text with the signatures and the identity that verifies them; nothing but the
/// `review_signature` values may differ. No agent signs a real row: the owner runs this with a key that no agent reads.
pub fn sign_registry(
    text: &str,
    workflows: &[String],
    key: &SigningKey,
    key_id: &str,
) -> Result<(String, TrustedReviewIdentity), RiderRefusal> {
    let identity = TrustedReviewIdentity {
        key_id: key_id.to_string(),
        algorithm: "ed25519".to_string(),
        public_key_hex: encode_lower_hex(key.verifying_key().as_bytes()),
        is_test_trust_root: false,
    };
    identity.require_owner_trust_root()?;
    let mut registry = parse_rider_registry_toml(text)?;
    let mut signatures = BTreeMap::new();
    for row in chosen_rows(&registry, workflows)? {
        let signature = key.sign(&row.to_disposition().canonical_signing_preimage()?);
        signatures.insert(
            row.workflow.0.clone(),
            encode_lower_hex(&signature.to_bytes()),
        );
    }
    let signed = with_signatures(text, key_id, &signatures);
    for row in &mut registry.dispositions {
        if let Some(signature_hex) = signatures.get(&row.workflow.0) {
            row.review_signature = SignatureReceiptRef {
                status: SignatureStatus::Signed,
                key_id: key_id.to_string(),
                algorithm: identity.algorithm.clone(),
                signature_hex: signature_hex.clone(),
            };
        }
    }
    if parse_rider_registry_toml(&signed)? != registry {
        return Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            "the signatures could not be put into the registry: a `[dispositions.review_signature]` table does not \
             have one line each for `status`, `key_id`, `algorithm` and `signature_hex`",
        ));
    }
    Ok((signed, identity))
}

/// The rows that `workflows` names, or every row if it names none.
fn chosen_rows<'a>(
    registry: &'a RiderDispositionRegistry,
    workflows: &[String],
) -> Result<Vec<&'a RegistryDispositionEntry>, RiderRefusal> {
    if workflows.is_empty() {
        return Ok(registry.dispositions.iter().collect());
    }
    let row = |workflow: &String| {
        registry.find_workflow(workflow).ok_or_else(|| {
            RiderRefusal::new(
                RiderRefusalReason::WorkflowMismatch,
                format!("workflow `{workflow}` not found in rider dispositions registry"),
            )
        })
    };
    workflows.iter().map(row).collect()
}

/// `text` with the `review_signature` values of each workflow in `signatures`. Every other line stays as it is, so the
/// registry keeps its comments.
fn with_signatures(text: &str, key_id: &str, signatures: &BTreeMap<String, String>) -> String {
    let mut signed = String::with_capacity(text.len() + 160 * signatures.len());
    let (mut table, mut signature) = ("", None);
    for line in text.split_inclusive('\n') {
        let bare = line.trim();
        if bare.starts_with('[') {
            table = bare;
        }
        let (name, value) = bare.split_once('=').unwrap_or((bare, ""));
        let name = name.trim();
        if table == "[[dispositions]]" && name == "workflow" {
            signature = signatures.get(value.trim().trim_matches('"'));
        }
        let value = match (table, name, signature) {
            ("[dispositions.review_signature]", "status", Some(_)) => "signed",
            ("[dispositions.review_signature]", "key_id", Some(_)) => key_id,
            ("[dispositions.review_signature]", "signature_hex", Some(hex)) => hex.as_str(),
            _ => {
                signed.push_str(line);
                continue;
            }
        };
        signed.push_str(&format!("{name} = \"{value}\"\n"));
    }
    signed
}

/// Strictly decode `registries/rider_dispositions.toml` (`FMT-RIDER-1`, `deny_unknown_fields`)
/// and verify every target pin, identity, and workflow digest.
pub fn parse_rider_registry_toml(raw: &str) -> Result<RiderDispositionRegistry, RiderRefusal> {
    let reg: RiderDispositionRegistry = toml::from_str(raw).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("strict FMT-RIDER-1 TOML decode failed (unknown field or syntax error): {e}"),
        )
    })?;
    reg.validate()?;
    Ok(reg)
}

/// Read and strictly decode a `registries/rider_dispositions.toml` file from disk.
pub fn load_rider_registry_file(path: &Path) -> Result<RiderDispositionRegistry, RiderRefusal> {
    let raw = fs::read_to_string(path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("failed reading rider registry `{}`: {e}", path.display()),
        )
    })?;
    parse_rider_registry_toml(&raw)
}

/// Extract the untrusted `package.license` / `workspace.package.license` SPDX tag from a
/// crate's `Cargo.toml` purely for audit visibility (NEVER used by `G-LIC-RIDER` to classify
/// or clear a target; E261, E579).
pub fn extract_untrusted_cargo_spdx(cargo_toml_str: &str) -> Option<String> {
    let value: toml::Value = toml::from_str(cargo_toml_str).ok()?;
    if let Some(pkg) = value.get("package").and_then(toml::Value::as_table)
        && let Some(lic) = pkg.get("license").and_then(toml::Value::as_str)
    {
        return Some(lic.to_string());
    }
    if let Some(ws_pkg) = value
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(toml::Value::as_table)
        && let Some(lic) = ws_pkg.get("license").and_then(toml::Value::as_str)
    {
        return Some(lic.to_string());
    }
    None
}

/// Negative-control helper ONLY: classifies strictly from `Cargo.toml`'s SPDX string without
/// inspecting `LICENSE` bytes. Used in unit/negative-control tests to prove that a naive
/// SPDX-only gate misclassifies `frankenscipy` (E579) and `franken_mining` (E261) as plain MIT
/// while `G-LIC-RIDER` classifies them as `MitWithOpenAiAnthropicRider`.
pub fn naive_spdx_only_classification(spdx: Option<&str>) -> LicenceClassification {
    match spdx.map(str::trim) {
        Some("MIT") | Some("Apache-2.0") | Some("MIT OR Apache-2.0") | Some("CC0-1.0") => {
            LicenceClassification::PermissiveNoRider
        }
        Some(other) if other.to_ascii_lowercase().contains("rider") => {
            LicenceClassification::MitWithOpenAiAnthropicRider
        }
        _ => LicenceClassification::UnknownOrModifiedLicenseBytes,
    }
}

/// Resolve one target directly from a resolved source directory on disk (`<dir>/LICENSE` bytes
/// + optional `<dir>/Cargo.toml` untrusted SPDX contrast), classifying strictly by `LICENSE` bytes.
pub fn resolve_target_from_source_dir(
    input: &TargetResolutionInput<'_>,
    source_dir: &Path,
) -> Result<ResolvedLicenseTarget, RiderRefusal> {
    let license_path = source_dir.join("LICENSE");
    let license_bytes = fs::read(&license_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!(
                "missing or unreadable resolved LICENSE at `{}` for `{}`: {e}",
                license_path.display(),
                input.component
            ),
        )
    })?;
    let spdx_claim = fs::read_to_string(source_dir.join("Cargo.toml"))
        .ok()
        .and_then(|s| extract_untrusted_cargo_spdx(&s));

    let effective = TargetResolutionInput {
        manifest_spdx_claim: spdx_claim.as_deref().or(input.manifest_spdx_claim),
        ..*input
    };
    let sha256 = compute_license_sha256(&license_bytes);
    ResolvedLicenseTarget::from_resolved_license_digests(&effective, &license_bytes, sha256)
}

/// Verified non-Franken-suite permissive third-party crates pinned in `franken-stack.lock`
/// (`(locator, licence_blake3)`). Any record outside this table MUST carry the exact pinned
/// suite rider `licence_digest` and match an entry in `registries/rider_dispositions.toml`.
const VERIFIED_PERMISSIVE_STACK_LOCK_RECORDS: [(&str, &str); 7] = [
    (
        "registry+https://github.com/rust-lang/crates.io-index#blake3",
        "b7a6a1ef44aa3647db780392b4fa023c613fd9fa482678bb7a729e5fe385ca00",
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#sha2",
        "432c228268bdb80713bd4274eeba18b3cae84ee367505915e67f800c68be5fa0",
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#ed25519-dalek",
        "34d2b5e4af35ec357da5ec0dadf5c8c5eb87b52be8a9e4c49651c9abee836950",
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#toml",
        "38b77832131f60bbdb8fcaa5cf5ac43928260ded4fa21b964eb96e1d7cf741e2",
    ),
    // The three ingest parsers below: MIT text read at the source commit named in the lock on
    // 2026-12-22 and hashed there (1,217, 1,083 and 1,023 bytes).
    (
        "registry+https://github.com/rust-lang/crates.io-index#zip",
        "57847694d40b096ce03087f5cf0b3a485d3625658cbdbe8b5a6110cd6cce0681",
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#roxmltree",
        "cc7e7a3a2909bcb4c255d45cd222657802bc9b0abff1bbd89ef62fa80caf35d3",
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#serde_json",
        "e236a4d5f14aab8594aa14bb1c7e535f9531925b1fc21d4ab21d322da13cd108",
    ),
];

/// Per-target `LICENSE` resolution provenance recorded by `xtask check-rider resolve`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetResolutionRecord {
    pub target_key: String,
    pub resolution_source: String,
    pub resolved_license_path: String,
    pub license_sha256: Digest,
    pub license_blake3: Digest,
    pub classification: LicenceClassification,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_cargo_spdx: Option<String>,
}

/// Result of verifying a `RiderDispositionRegistry` against `franken-stack.lock` and resolved
/// `LICENSE` bytes on disk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosureResolutionReport {
    pub schema: String,
    pub registry_digest: Digest,
    pub resolution_mode: String,
    pub resolved_license_sha256: Digest,
    pub resolved_license_blake3: Digest,
    pub resolved_license_byte_len: u64,
    pub resolved_classification: LicenceClassification,
    pub target_count: usize,
    pub workflow_count: usize,
    pub stack_lock_cross_checked: bool,
    pub target_resolutions: Vec<TargetResolutionRecord>,
    pub targets: Vec<ResolvedLicenseTarget>,
    pub producer_verdict: String,
}

/// Cross-check every pinned target in `registry` against resolved `LICENSE` bytes (either per
/// target under `target_sources_dir` via `resolve_target_from_source_dir` or against the pinned
/// reference `license_file`), plus optional `franken-stack.lock` cross-checking.
pub fn resolve_and_verify_registry_with_sources(
    registry_path: &Path,
    license_file: &Path,
    stack_lock_path: Option<&Path>,
    target_sources_dir: Option<&Path>,
) -> Result<ClosureResolutionReport, RiderRefusal> {
    let raw_registry = fs::read(registry_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("failed reading `{}`: {e}", registry_path.display()),
        )
    })?;
    let raw_registry_str = std::str::from_utf8(&raw_registry).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("non-UTF-8 rider registry: {e}"),
        )
    })?;
    let registry = parse_rider_registry_toml(raw_registry_str)?;

    let license_bytes = fs::read(license_file).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!(
                "failed reading resolved LICENSE bytes `{}`: {e}",
                license_file.display()
            ),
        )
    })?;
    let resolved_sha256 = compute_license_sha256(&license_bytes);
    let resolved_blake3 = blake3_digest(&license_bytes);
    let resolved_classification =
        classify_license_bytes(&license_bytes, &resolved_sha256, &resolved_blake3);

    if resolved_sha256 != registry.suite_rider_license_sha256
        || resolved_blake3 != registry.suite_rider_license_blake3
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "resolved LICENSE bytes at `{}` (sha256={}, blake3={}) do not match pinned suite rider digest (sha256={}, blake3={})",
                license_file.display(),
                resolved_sha256,
                resolved_blake3,
                registry.suite_rider_license_sha256,
                registry.suite_rider_license_blake3
            ),
        ));
    }

    let resolution_mode = if target_sources_dir.is_some() {
        "per_target_source_dir"
    } else {
        "pinned_suite_license_reference"
    };
    let mut target_resolutions = Vec::with_capacity(registry.targets.len());

    for target in &registry.targets {
        let _ = FullCommitPin::parse(&target.pin_commit)?;
        if let Some(sources_dir) = target_sources_dir {
            let by_key = sources_dir.join(&target.target_key);
            let target_dir = if by_key.is_dir() {
                by_key
            } else {
                sources_dir.join(&target.component)
            };
            let input = TargetResolutionInput {
                target_key: &target.target_key,
                component: &target.component,
                closure: &target.closure,
                posture: &target.posture,
                pin_commit: &target.pin_commit,
                identity_kind: target.identity_kind,
                release_tag: target.release_tag.as_deref(),
                source_locator: &target.source_locator,
                manifest_spdx_claim: target.manifest_spdx_claim.as_deref(),
            };
            let resolved = resolve_target_from_source_dir(&input, &target_dir)?;
            if resolved.license_sha256 != target.license_sha256
                || resolved.license_blake3 != target.license_blake3
                || resolved.license_byte_len != target.license_byte_len
                || resolved.classification != target.classification
            {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::DependencyManifestMismatch,
                    format!(
                        "per-target resolved LICENSE at `{}` for `{}` diverges from pinned registry record (resolved sha256={}, blake3={}, cls={:?} vs pinned sha256={}, blake3={}, cls={:?})",
                        target_dir.join("LICENSE").display(),
                        target.target_key,
                        resolved.license_sha256,
                        resolved.license_blake3,
                        resolved.classification,
                        target.license_sha256,
                        target.license_blake3,
                        target.classification
                    ),
                ));
            }
            target_resolutions.push(TargetResolutionRecord {
                target_key: target.target_key.clone(),
                resolution_source: "per_target_source_dir".to_string(),
                resolved_license_path: target_dir.join("LICENSE").display().to_string(),
                license_sha256: resolved.license_sha256,
                license_blake3: resolved.license_blake3,
                classification: resolved.classification,
                observed_cargo_spdx: resolved.manifest_spdx_claim,
            });
        } else {
            if target.license_sha256 != resolved_sha256 || target.license_blake3 != resolved_blake3
            {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::DependencyManifestMismatch,
                    format!(
                        "target `{}` pinned LICENSE digest diverges from resolved suite LICENSE bytes",
                        target.target_key
                    ),
                ));
            }
            target_resolutions.push(TargetResolutionRecord {
                target_key: target.target_key.clone(),
                resolution_source: "pinned_suite_license_reference".to_string(),
                resolved_license_path: license_file.display().to_string(),
                license_sha256: target.license_sha256.clone(),
                license_blake3: target.license_blake3.clone(),
                classification: target.classification,
                observed_cargo_spdx: target.manifest_spdx_claim.clone(),
            });
        }
    }

    let mut stack_lock_cross_checked = false;
    if let Some(lock_path) = stack_lock_path {
        let raw_lock_str = fs::read_to_string(lock_path).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                format!(
                    "failed reading franken-stack.lock `{}`: {e}",
                    lock_path.display()
                ),
            )
        })?;
        let lock_file = parse_and_validate_stack_lock(&raw_lock_str).map_err(|violations| {
            RiderRefusal::new(
                RiderRefusalReason::DependencyManifestMismatch,
                format!(
                    "franken-stack.lock `{}` has {} validation violations",
                    lock_path.display(),
                    violations.len()
                ),
            )
        })?;
        cross_check_stack_lock(&registry, &lock_file)?;
        stack_lock_cross_checked = true;
    }

    Ok(ClosureResolutionReport {
        schema: "fquarry.rider.closure_resolution.v1".to_string(),
        registry_digest: blake3_digest(&raw_registry),
        resolution_mode: resolution_mode.to_string(),
        resolved_license_sha256: resolved_sha256,
        resolved_license_blake3: resolved_blake3,
        resolved_license_byte_len: license_bytes.len() as u64,
        resolved_classification,
        target_count: registry.targets.len(),
        workflow_count: registry.dispositions.len(),
        stack_lock_cross_checked,
        target_resolutions,
        targets: registry.targets,
        producer_verdict: PRODUCER_VERDICT_OWNER_SELF_VERIFIED.to_string(),
    })
}

/// Cross-check every pinned target in `registry` against the pinned suite reference `LICENSE`
/// bytes and optional `franken-stack.lock`.
pub fn resolve_and_verify_registry(
    registry_path: &Path,
    license_file: &Path,
    stack_lock_path: Option<&Path>,
) -> Result<ClosureResolutionReport, RiderRefusal> {
    resolve_and_verify_registry_with_sources(registry_path, license_file, stack_lock_path, None)
}

/// Cross-check every record in `franken-stack.lock` against `registries/rider_dispositions.toml`:
///
/// - Only explicitly verified non-Franken-suite permissive `(locator, licence_digest)` entries
///   (`blake3`, `sha2`, `ed25519-dalek`) are skipped; ANY modified or unknown `licence_digest`
///   fails closed with `DependencyManifestMismatch` (`FQUARRY-REF-269`, exit 7).
/// - Every rider-bearing record must match an entry in `registry.targets` on exact
///   `(source_locator, closure, posture, pin_commit, license_blake3)` (or
///   `(source_locator, closure, pin_commit, license_blake3)` for `Posture::Pattern`), so deleting
///   any target sharing a commit SHA (`franken-kernel`, `frankensim_data`, etc.) fails closed.
pub fn cross_check_stack_lock(
    registry: &RiderDispositionRegistry,
    lock: &StackLockFile,
) -> Result<(), RiderRefusal> {
    for rec in &lock.records {
        let rec_locator = rec.pin.locator.0.as_str();
        let rec_digest = rec.licence_digest.to_hex();
        if VERIFIED_PERMISSIVE_STACK_LOCK_RECORDS.contains(&(rec_locator, rec_digest.as_str())) {
            continue;
        }
        if rec_digest != registry.suite_rider_license_blake3.as_str() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::DependencyManifestMismatch,
                format!(
                    "franken-stack.lock record `{}` (`{rec_locator}`) carries unverified or modified licence_digest `{rec_digest}` (expected pinned suite rider `{}` or verified permissive crate digest)",
                    rec.consumer.0, registry.suite_rider_license_blake3
                ),
            ));
        }
        let pin_str = match &rec.pin.evidence_status {
            crate::stack_use::EvidenceStatus::CheckedAtPinnedSource { pin, .. } => pin.0.as_str(),
            _ => rec.pin.commit_or_version.0.as_str(),
        };
        let full_pin = FullCommitPin::parse(pin_str)?;
        let rec_closure = rec.closure.to_string();
        let rec_posture = rec.posture.to_string();

        let matched = if rec.posture == Posture::Pattern {
            registry.targets.iter().any(|t| {
                t.source_locator == rec_locator
                    && t.closure == rec_closure
                    && t.pin_commit == full_pin.as_str()
                    && t.license_blake3.as_str() == rec_digest
            })
        } else {
            registry.targets.iter().any(|t| {
                t.source_locator == rec_locator
                    && t.closure == rec_closure
                    && t.posture == rec_posture
                    && t.pin_commit == full_pin.as_str()
                    && t.license_blake3.as_str() == rec_digest
            })
        };
        if !matched {
            return Err(RiderRefusal::new(
                RiderRefusalReason::DependencyManifestMismatch,
                format!(
                    "franken-stack.lock rider-bearing record `{}` (locator=`{rec_locator}`, closure=`{rec_closure}`, posture=`{rec_posture}`, commit=`{}`) is missing from registries/rider_dispositions.toml",
                    rec.consumer.0,
                    full_pin.as_str()
                ),
            ));
        }
    }
    Ok(())
}

/// Recorded outcome of one named GATE-LIC-01 F.1 control or single-field mutation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderControlResult {
    pub control_id: String,
    pub workflow: String,
    pub expected_exit: u8,
    pub actual_exit: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_reason: Option<RiderRefusalReason>,
    pub passed: bool,
    pub detail: String,
}

/// Returns true iff `control_id` names a registered F.1 negative control or `mutate-<slug>`
/// single-field mutation.
pub fn is_known_f1_control_id(control_id: &str) -> bool {
    if let Some(slug) = control_id.strip_prefix("mutate-") {
        return SingleFieldMutationKind::ALL
            .iter()
            .any(|k| k.slug() == slug);
    }
    matches!(
        control_id,
        "test-trust-root-rejected"
            | "restricted-party"
            | "subprocess-wrap"
            | "http-wrap"
            | "empty-distribution-targets"
            | "spdx-spoof-e261-e579"
            | "short-commit-prefixes"
            | "fa-withdrawal"
    )
}

/// Run one named F.1 control (`test-trust-root-rejected`, `restricted-party`, `subprocess-wrap`,
/// `http-wrap`, `empty-distribution-targets`, `spdx-spoof-e261-e579`, `short-commit-prefixes`,
/// `fa-withdrawal`, or `mutate-<slug>` for every `SingleFieldMutationKind`) using an ephemeral
/// runtime-generated test key (never committed, never written to disk).
pub fn run_f1_control(
    registry: &RiderDispositionRegistry,
    license_bytes: &[u8],
    control_id: &str,
) -> Result<RiderControlResult, RiderRefusal> {
    let signer = EphemeralTestSigner::generate(control_id);
    let trust = signer.trusted_identity();
    let perm_status = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    let base_entry = registry
        .find_workflow("m0.local_deterministic_eval")
        .ok_or_else(|| {
            RiderRefusal::new(
                RiderRefusalReason::WorkflowMismatch,
                "registry missing `m0.local_deterministic_eval` baseline workflow",
            )
        })?;
    let base_req = registry.build_execution_request(base_entry, DEFAULT_M0_EVAL_UTC)?;
    let base_disp = signer.sign_disposition(&base_entry.to_disposition())?;
    let base_sig = verify_disposition_signature(&base_disp, Some(&trust));

    // Baseline sanity: unmutated signed local deterministic/scripted workflow MUST admit under
    // explicit EphemeralTestOnly mode with `trust_class == EphemeralTestOnly` and
    // `eligible_for_production_evidence == false`, and MUST refuse under ProductionOwnerOnly.
    let baseline_receipt = evaluate_g_lic_rider_with_mode(
        &base_req,
        &base_disp,
        &base_sig,
        &perm_status,
        GateEvaluationMode::EphemeralTestOnly,
    )?;
    if baseline_receipt.trust_class != TrustRootClass::EphemeralTestOnly
        || baseline_receipt.eligible_for_production_evidence
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::TestTrustRootRefusedInProductionMode,
            "ephemeral test-only baseline receipt must never be production-eligible",
        ));
    }

    if let Some(slug) = control_id.strip_prefix("mutate-") {
        let kind = SingleFieldMutationKind::ALL
            .iter()
            .copied()
            .find(|k| k.slug() == slug)
            .ok_or_else(|| {
                RiderRefusal::new(
                    RiderRefusalReason::SchemaOrDecodeError,
                    format!("unknown single-field mutation control `{control_id}`"),
                )
            })?;
        let mut mutated_lic = license_bytes.to_vec();
        let mutated_pair = if kind == SingleFieldMutationKind::LicenseSingleByte {
            if mutated_lic.is_empty() {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                    "empty LICENSE bytes for LicenseSingleByte control",
                ));
            }
            mutated_lic[0] ^= 0x01;
            let new_sha = compute_license_sha256(&mutated_lic);
            apply_single_field_mutation(kind, &base_req, &base_disp, Some((&mutated_lic, new_sha)))?
        } else {
            apply_single_field_mutation(kind, &base_req, &base_disp, None)?
        };
        let (mut_req, mut mut_disp) = mutated_pair;
        // Re-sign `LicensorPermission` so Step 7 passes and evaluation genuinely reaches Step 8
        // (`UnverifiedLicensorPermission`) instead of tripping early on `InvalidReviewSignature`.
        if kind == SingleFieldMutationKind::LicensorPermission {
            mut_disp = signer.sign_disposition(&mut_disp)?;
        }
        let mut_sig = verify_disposition_signature(&mut_disp, Some(&trust));
        let res = evaluate_g_lic_rider_with_mode(
            &mut_req,
            &mut_disp,
            &mut_sig,
            &perm_status,
            GateEvaluationMode::EphemeralTestOnly,
        );
        return Ok(expect_ref_269_with_reason(
            control_id,
            &base_req.workflow.0,
            kind.expected_refusal_reason(),
            res,
        ));
    }

    match control_id {
        "test-trust-root-rejected" => {
            // ProductionOwnerOnly mode MUST refuse the exact ephemeral-signed baseline that
            // admitted under EphemeralTestOnly mode.
            let res = evaluate_g_lic_rider(&base_req, &base_disp, &base_sig, &perm_status);
            Ok(expect_ref_269_with_reason(
                control_id,
                &base_req.workflow.0,
                RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                res,
            ))
        }
        "restricted-party" => {
            let mut req = base_req.clone();
            req.access_plan_spec = AccessPlanSpec {
                access_path: AccessPath::RestrictedPartyHostedModel {
                    provider: "openai".to_string(),
                    model_ref: "fixture-restricted-hosted-model".to_string(),
                },
                external_harness_access: false,
                network_egress: "restricted_party_api".to_string(),
            };
            let mut disp = base_entry.to_disposition();
            disp.access_plan = req.access_plan_spec.canonical_digest()?;
            let signed = signer.sign_disposition(&disp)?;
            let sig_check = verify_disposition_signature(&signed, Some(&trust));
            Ok(expect_ref_269_with_reason(
                control_id,
                &req.workflow.0,
                RiderRefusalReason::RestrictedPartyWithoutPermission,
                evaluate_g_lic_rider_with_mode(
                    &req,
                    &signed,
                    &sig_check,
                    &perm_status,
                    GateEvaluationMode::EphemeralTestOnly,
                ),
            ))
        }
        "subprocess-wrap" => {
            let mut req = base_req.clone();
            req.access_plan_spec = AccessPlanSpec {
                access_path: AccessPath::SubprocessWrap {
                    inner: Box::new(AccessPath::RestrictedPartyHostedModel {
                        provider: "anthropic".to_string(),
                        model_ref: "fixture-restricted-hosted-model".to_string(),
                    }),
                },
                external_harness_access: false,
                network_egress: "subprocess_proxy".to_string(),
            };
            let mut disp = base_entry.to_disposition();
            disp.access_plan = req.access_plan_spec.canonical_digest()?;
            let signed = signer.sign_disposition(&disp)?;
            let sig_check = verify_disposition_signature(&signed, Some(&trust));
            Ok(expect_ref_269_with_reason(
                control_id,
                &req.workflow.0,
                RiderRefusalReason::RestrictedPartyWithoutPermission,
                evaluate_g_lic_rider_with_mode(
                    &req,
                    &signed,
                    &sig_check,
                    &perm_status,
                    GateEvaluationMode::EphemeralTestOnly,
                ),
            ))
        }
        "http-wrap" => {
            let mut req = base_req.clone();
            req.access_plan_spec = AccessPlanSpec {
                access_path: AccessPath::HttpApiWrap {
                    endpoint: "http://127.0.0.1:18080/eval-proxy".to_string(),
                    inner: Box::new(AccessPath::ExternalEvaluationHarness {
                        operator: "restricted-party-external-harness".to_string(),
                    }),
                },
                external_harness_access: true,
                network_egress: "http_wrapper_proxy".to_string(),
            };
            let mut disp = base_entry.to_disposition();
            disp.access_plan = req.access_plan_spec.canonical_digest()?;
            let signed = signer.sign_disposition(&disp)?;
            let sig_check = verify_disposition_signature(&signed, Some(&trust));
            Ok(expect_ref_269_with_reason(
                control_id,
                &req.workflow.0,
                RiderRefusalReason::RestrictedPartyWithoutPermission,
                evaluate_g_lic_rider_with_mode(
                    &req,
                    &signed,
                    &sig_check,
                    &perm_status,
                    GateEvaluationMode::EphemeralTestOnly,
                ),
            ))
        }
        "empty-distribution-targets" => {
            let mut req = base_req.clone();
            req.has_empty_distribution_targets = true;
            req.actors = vec![PrincipalId("for:anthropic:eval-runner".to_string())];
            let mut disp = base_entry.to_disposition();
            disp.actors = req.actors.clone();
            let signed = signer.sign_disposition(&disp)?;
            let sig_check = verify_disposition_signature(&signed, Some(&trust));
            Ok(expect_ref_269_with_reason(
                control_id,
                &req.workflow.0,
                RiderRefusalReason::RestrictedPartyWithoutPermission,
                evaluate_g_lic_rider_with_mode(
                    &req,
                    &signed,
                    &sig_check,
                    &perm_status,
                    GateEvaluationMode::EphemeralTestOnly,
                ),
            ))
        }
        "spdx-spoof-e261-e579" => {
            let sha = compute_license_sha256(license_bytes);
            let target_fsci = ResolvedLicenseTarget::from_resolved_license_digests(
                &TargetResolutionInput {
                    target_key: "fixture.frankenscipy_e579",
                    component: "frankenscipy",
                    closure: "oracle",
                    posture: "Oracle",
                    pin_commit: "3056a0dbf7649af593e1787547837eae1bd00edd",
                    identity_kind: TargetIdentityKind::ReleaseTag,
                    release_tag: Some("v0.5.1"),
                    source_locator: "https://github.com/Dicklesworthstone/frankenscipy.git",
                    manifest_spdx_claim: Some("MIT"),
                },
                license_bytes,
                sha.clone(),
            )?;
            let target_fmining = ResolvedLicenseTarget::from_resolved_license_digests(
                &TargetResolutionInput {
                    target_key: "fixture.franken_mining_e261",
                    component: "franken_mining",
                    closure: "main",
                    posture: "Lift",
                    pin_commit: "f3134cb295a874e7118b36f50a57fecc2605e91e",
                    identity_kind: TargetIdentityKind::InspectedHead,
                    release_tag: None,
                    source_locator: "https://github.com/Dicklesworthstone/franken_mining.git",
                    manifest_spdx_claim: Some("MIT"),
                },
                license_bytes,
                sha,
            )?;
            let naive_fsci =
                naive_spdx_only_classification(target_fsci.manifest_spdx_claim.as_deref());
            let naive_fmining =
                naive_spdx_only_classification(target_fmining.manifest_spdx_claim.as_deref());
            let ok = target_fsci.classification
                == LicenceClassification::MitWithOpenAiAnthropicRider
                && target_fmining.classification
                    == LicenceClassification::MitWithOpenAiAnthropicRider
                && naive_fsci == LicenceClassification::PermissiveNoRider
                && naive_fmining == LicenceClassification::PermissiveNoRider;
            Ok(RiderControlResult {
                control_id: control_id.to_string(),
                workflow: "spdx-negative-control".to_string(),
                expected_exit: 0,
                actual_exit: if ok { 0 } else { FQUARRY_REF_269_EXIT },
                refusal_code: None,
                refusal_reason: None,
                passed: ok,
                detail: "Verified LICENSE bytes override Cargo.toml `license = \"MIT\"` on frankenscipy (E579) and franken_mining (E261); SPDX-only classifier failed negative control".to_string(),
            })
        }
        "short-commit-prefixes" => {
            let short_pins = ["16d42659c", "f3134cb2", "1db0c11699", "455fd0fd"];
            let mut all_refused = true;
            for short in short_pins {
                let mut req = base_req.clone();
                req.closure_manifest.targets[0].pin_commit = short.to_string();
                let res = evaluate_g_lic_rider_with_mode(
                    &req,
                    &base_disp,
                    &base_sig,
                    &perm_status,
                    GateEvaluationMode::EphemeralTestOnly,
                );
                match res {
                    Err(r)
                        if r.code == FQUARRY_REF_269
                            && r.exit_code == FQUARRY_REF_269_EXIT
                            && r.reason == RiderRefusalReason::ShortCommitPrefixRefused => {}
                    _ => all_refused = false,
                }
            }
            Ok(RiderControlResult {
                control_id: control_id.to_string(),
                workflow: base_req.workflow.0,
                expected_exit: FQUARRY_REF_269_EXIT,
                actual_exit: if all_refused { FQUARRY_REF_269_EXIT } else { 0 },
                refusal_code: all_refused.then(|| FQUARRY_REF_269.to_string()),
                refusal_reason: all_refused.then_some(RiderRefusalReason::ShortCommitPrefixRefused),
                passed: all_refused,
                detail: "All 4 App. F.1 short commit prefixes (16d42659c, f3134cb2, 1db0c11699, 455fd0fd) refused with FQUARRY-REF-269 (exit 7)".to_string(),
            })
        }
        "fa-withdrawal" => {
            let fa_entry = registry
                .find_workflow("m0.fa_subprocess_fixtures")
                .ok_or_else(|| {
                    RiderRefusal::new(
                        RiderRefusalReason::WorkflowMismatch,
                        "registry missing `m0.fa_subprocess_fixtures` workflow",
                    )
                })?;
            let fa_req = registry.build_execution_request(fa_entry, DEFAULT_M0_EVAL_UTC)?;
            let fa_disp_signed = signer.sign_disposition(&fa_entry.to_disposition())?;
            let fa_sig = verify_disposition_signature(&fa_disp_signed, Some(&trust));
            let fixture_ids = vec![
                "bd-016:kat-agg-01".to_string(),
                "bd-016:kat-agg-04".to_string(),
                "bd-016:kat-agg-18".to_string(),
            ];
            let retained = recheck_fa_fixture_workflow_with_mode(
                &fa_req,
                &fa_disp_signed,
                &fixture_ids,
                &fa_sig,
                &perm_status,
                GateEvaluationMode::EphemeralTestOnly,
            );
            let mut stale_req = fa_req.clone();
            stale_req.current_revocation_epoch = EpochRef("m0-epoch-0002-revoked".to_string());
            let withdrawn = recheck_fa_fixture_workflow_with_mode(
                &stale_req,
                &fa_disp_signed,
                &fixture_ids,
                &fa_sig,
                &perm_status,
                GateEvaluationMode::EphemeralTestOnly,
            );
            let ok = matches!(
                retained,
                FaFixtureReceiptOutcome::Retained { ref admission, .. }
                    if admission.trust_class == TrustRootClass::EphemeralTestOnly
                        && !admission.eligible_for_production_evidence
            ) && matches!(
                withdrawn,
                FaFixtureReceiptOutcome::Withdrawn { ref refusal, .. }
                    if refusal.code == FQUARRY_REF_269
                        && refusal.exit_code == FQUARRY_REF_269_EXIT
                        && refusal.reason == RiderRefusalReason::RevocationEpochMismatch
            );
            Ok(RiderControlResult {
                control_id: control_id.to_string(),
                workflow: "m0.fa_subprocess_fixtures".to_string(),
                expected_exit: FQUARRY_REF_269_EXIT,
                actual_exit: if ok { FQUARRY_REF_269_EXIT } else { 0 },
                refusal_code: ok.then(|| FQUARRY_REF_269.to_string()),
                refusal_reason: ok.then_some(RiderRefusalReason::RevocationEpochMismatch),
                passed: ok,
                detail: "Valid signed FA workflow retained BD-016 fixture receipts (ephemeral_test_only); stale FA disposition withdrew all 3 fixture receipts with FQUARRY-REF-269 (exit 7)".to_string(),
            })
        }
        other => Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("unknown F.1 control `{other}`"),
        )),
    }
}

fn expect_ref_269_with_reason(
    control_id: &str,
    workflow: &str,
    expected_reason: RiderRefusalReason,
    res: Result<RiderAdmissionReceipt, RiderRefusal>,
) -> RiderControlResult {
    let mut result = expect_ref_269(control_id, workflow, res);
    if result.refusal_reason != Some(expected_reason) {
        result.passed = false;
        result.detail = format!(
            "expected refusal reason {expected_reason:?}, got {:?}: {}",
            result.refusal_reason, result.detail
        );
    }
    result
}

fn expect_ref_269(
    control_id: &str,
    workflow: &str,
    res: Result<RiderAdmissionReceipt, RiderRefusal>,
) -> RiderControlResult {
    match res {
        Err(refusal) => RiderControlResult {
            control_id: control_id.to_string(),
            workflow: workflow.to_string(),
            expected_exit: FQUARRY_REF_269_EXIT,
            actual_exit: refusal.exit_code,
            refusal_code: Some(refusal.code.clone()),
            refusal_reason: Some(refusal.reason),
            passed: refusal.code == FQUARRY_REF_269 && refusal.exit_code == FQUARRY_REF_269_EXIT,
            detail: refusal.message,
        },
        Ok(receipt) => RiderControlResult {
            control_id: control_id.to_string(),
            workflow: workflow.to_string(),
            expected_exit: FQUARRY_REF_269_EXIT,
            actual_exit: 0,
            refusal_code: None,
            refusal_reason: None,
            passed: false,
            detail: format!(
                "FAILED: negative control `{control_id}` was unexpectedly admitted (receipt {})",
                receipt.receipt_digest
            ),
        },
    }
}

/// Evaluate a named workflow from `registry`.
///
/// - When `owner_trust_root` is `None` and `ephemeral_test_only == false`, reports the real
///   disposition as unsigned/Pending and refuses fail-closed (`FQUARRY-REF-269`, exit 7).
/// - When `ephemeral_test_only == true` (test/e2e mode only), signs an in-memory clone with a
///   fresh runtime ephemeral key (`is_test_trust_root = true`) to exercise the positive admit path.
pub fn evaluate_workflow_by_name(
    registry: &RiderDispositionRegistry,
    workflow: &str,
    current_utc: i64,
    owner_trust_root: Option<&TrustedReviewIdentity>,
    ephemeral_test_only: bool,
) -> Result<RiderAdmissionReceipt, RiderRefusal> {
    let entry = registry.find_workflow(workflow).ok_or_else(|| {
        RiderRefusal::new(
            RiderRefusalReason::WorkflowMismatch,
            format!("workflow `{workflow}` not found in rider dispositions registry"),
        )
    })?;
    let req = registry.build_execution_request(entry, current_utc)?;
    let perm_status = OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed;

    if ephemeral_test_only {
        let signer = EphemeralTestSigner::generate(workflow);
        let trust = signer.trusted_identity();
        let signed = signer.sign_disposition(&entry.to_disposition())?;
        let sig_check = verify_disposition_signature(&signed, Some(&trust));
        evaluate_g_lic_rider_with_mode(
            &req,
            &signed,
            &sig_check,
            &perm_status,
            GateEvaluationMode::EphemeralTestOnly,
        )
    } else {
        if let Some(trust) = owner_trust_root {
            trust.require_owner_trust_root()?;
        }
        let disp = entry.to_disposition();
        let sig_check = verify_disposition_signature_for_mode(
            &disp,
            owner_trust_root,
            GateEvaluationMode::ProductionOwnerOnly,
        );
        evaluate_g_lic_rider(&req, &disp, &sig_check, &perm_status)
    }
}

/// Run the full F.1 control & single-field mutation suite and return all recorded results.
pub fn run_all_f1_controls(
    registry: &RiderDispositionRegistry,
    license_bytes: &[u8],
) -> Result<Vec<RiderControlResult>, RiderRefusal> {
    let mut ids: Vec<String> = vec![
        "test-trust-root-rejected".to_string(),
        "restricted-party".to_string(),
        "subprocess-wrap".to_string(),
        "http-wrap".to_string(),
        "empty-distribution-targets".to_string(),
        "spdx-spoof-e261-e579".to_string(),
        "short-commit-prefixes".to_string(),
        "fa-withdrawal".to_string(),
    ];
    for kind in SingleFieldMutationKind::ALL {
        ids.push(format!("mutate-{}", kind.slug()));
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(run_f1_control(registry, license_bytes, &id)?);
    }
    Ok(out)
}

/// GATE-LIC-01 evidence bundle manifest handed to `fquarry-verify` (BD-013) and parent BD-019.
///
/// Explicitly binds `trust_class`, `all_dispositions_owner_signed`,
/// `eligible_for_production_evidence`, `producer_verdict`, and `step_log_record_count` into
/// `bundle_digest` so an unsigned or ephemeral-test bundle NEVER claims `PassSelfVerified` or
/// production eligibility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateLic01EvidenceBundle {
    pub schema: String,
    pub gate: String,
    pub bead: String,
    pub open_lic_1_status: String,
    pub registry_path: String,
    pub registry_digest: Digest,
    pub stack_lock_digest: Digest,
    pub step_log_path: String,
    pub step_log_record_count: usize,
    pub step_log_digest: Digest,
    pub suite_rider_license_sha256: Digest,
    pub suite_rider_license_blake3: Digest,
    pub workflow_manifests: BTreeMap<String, Digest>,
    pub trust_class: TrustRootClass,
    pub all_dispositions_owner_signed: bool,
    pub eligible_for_production_evidence: bool,
    pub producer_verdict: String,
    pub independent_verifier_status: String,
    pub bundle_digest: Digest,
}

#[derive(Serialize)]
struct BundlePreimage<'a> {
    all_dispositions_owner_signed: bool,
    bead: &'static str,
    eligible_for_production_evidence: bool,
    gate: &'static str,
    open_lic_1_status: &'a str,
    producer_verdict: &'a str,
    registry_digest: &'a Digest,
    schema: &'static str,
    stack_lock_digest: &'a Digest,
    step_log_digest: &'a Digest,
    step_log_record_count: usize,
    suite_rider_license_blake3: &'a Digest,
    suite_rider_license_sha256: &'a Digest,
    trust_class: TrustRootClass,
    workflow_manifests: &'a BTreeMap<String, Digest>,
}

fn compute_bundle_digest(preimage: &BundlePreimage<'_>) -> Result<Digest, RiderRefusal> {
    let jcs = to_jcs_bytes(preimage, DecodeBudget::standard()).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("canonicalize GATE-LIC-01 bundle: {e}"),
        )
    })?;
    Ok(blake3_digest(&jcs))
}

fn count_non_empty_jsonl_lines(bytes: &[u8]) -> Result<usize, RiderRefusal> {
    let text = std::str::from_utf8(bytes).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("step log is not valid UTF-8: {e}"),
        )
    })?;
    Ok(text.lines().filter(|line| !line.trim().is_empty()).count())
}

/// Assemble and write a canonical GATE-LIC-01 evidence bundle manifest, verifying every
/// disposition against `owner_trust_root` when provided (and refusing any test trust root).
pub fn write_gate_lic_01_bundle_with_trust(
    registry_path: &Path,
    stack_lock_path: &Path,
    step_log_path: &Path,
    out_path: &Path,
    owner_trust_root: Option<&TrustedReviewIdentity>,
) -> Result<GateLic01EvidenceBundle, RiderRefusal> {
    if let Some(trust) = owner_trust_root {
        trust.require_owner_trust_root()?;
    }

    let raw_reg = fs::read(registry_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read registry `{}`: {e}", registry_path.display()),
        )
    })?;
    let raw_reg_str = std::str::from_utf8(&raw_reg).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("non-UTF-8 registry: {e}"),
        )
    })?;
    let registry = parse_rider_registry_toml(raw_reg_str)?;

    let raw_lock = fs::read(stack_lock_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read stack lock `{}`: {e}", stack_lock_path.display()),
        )
    })?;
    let raw_log = fs::read(step_log_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read step log `{}`: {e}", step_log_path.display()),
        )
    })?;
    let step_log_record_count = count_non_empty_jsonl_lines(&raw_log)?;
    if step_log_record_count == 0 {
        return Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!(
                "step log `{}` contains zero JSONL records",
                step_log_path.display()
            ),
        ));
    }

    let mut workflow_manifests = BTreeMap::new();
    let mut all_dispositions_owner_signed = owner_trust_root.is_some();
    for entry in &registry.dispositions {
        workflow_manifests.insert(
            entry.workflow.0.clone(),
            entry.resolved_dependency_manifest.clone(),
        );
        if let Some(trust) = owner_trust_root {
            let disp = entry.to_disposition();
            let sig_check = verify_disposition_signature_for_mode(
                &disp,
                Some(trust),
                GateEvaluationMode::ProductionOwnerOnly,
            );
            if !matches!(
                sig_check,
                ReviewSignatureCheck::Verified {
                    trust_class: TrustRootClass::Owner,
                    ..
                }
            ) {
                all_dispositions_owner_signed = false;
            }
        }
    }

    let trust_class = if all_dispositions_owner_signed {
        TrustRootClass::Owner
    } else {
        TrustRootClass::EphemeralTestOnly
    };
    let eligible_for_production_evidence =
        all_dispositions_owner_signed && trust_class.is_production_eligible();
    let producer_verdict = if eligible_for_production_evidence {
        PRODUCER_VERDICT_OWNER_SELF_VERIFIED
    } else {
        PRODUCER_VERDICT_TEST_ONLY
    };

    let registry_digest = blake3_digest(&raw_reg);
    let stack_lock_digest = blake3_digest(&raw_lock);
    let step_log_digest = blake3_digest(&raw_log);

    let bundle_digest = compute_bundle_digest(&BundlePreimage {
        all_dispositions_owner_signed,
        bead: "BD-019.01",
        eligible_for_production_evidence,
        gate: "GATE-LIC-01",
        open_lic_1_status: &registry.open_lic_1_status,
        producer_verdict,
        registry_digest: &registry_digest,
        schema: "fquarry.gate_lic_01.bundle.v2",
        stack_lock_digest: &stack_lock_digest,
        step_log_digest: &step_log_digest,
        step_log_record_count,
        suite_rider_license_blake3: &registry.suite_rider_license_blake3,
        suite_rider_license_sha256: &registry.suite_rider_license_sha256,
        trust_class,
        workflow_manifests: &workflow_manifests,
    })?;

    let bundle = GateLic01EvidenceBundle {
        schema: "fquarry.gate_lic_01.bundle.v2".to_string(),
        gate: "GATE-LIC-01".to_string(),
        bead: "BD-019.01".to_string(),
        open_lic_1_status: registry.open_lic_1_status,
        registry_path: registry_path.display().to_string(),
        registry_digest,
        stack_lock_digest,
        step_log_path: step_log_path.display().to_string(),
        step_log_record_count,
        step_log_digest,
        suite_rider_license_sha256: registry.suite_rider_license_sha256,
        suite_rider_license_blake3: registry.suite_rider_license_blake3,
        workflow_manifests,
        trust_class,
        all_dispositions_owner_signed,
        eligible_for_production_evidence,
        producer_verdict: producer_verdict.to_string(),
        independent_verifier_status: "pending_bd013_fquarry_verify".to_string(),
        bundle_digest,
    };

    let bytes = serde_json::to_vec_pretty(&bundle).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("serialize GATE-LIC-01 bundle: {e}"),
        )
    })?;
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                format!("create bundle dir `{}`: {e}", parent.display()),
            )
        })?;
    }
    fs::write(out_path, bytes).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("write bundle `{}`: {e}", out_path.display()),
        )
    })?;
    Ok(bundle)
}

/// Assemble and write a canonical GATE-LIC-01 evidence bundle manifest without an owner trust
/// root (honestly tagged `trust_class = EphemeralTestOnly`, `eligible_for_production_evidence =
/// false`, `producer_verdict = "TestOnlyNotProductionEvidence"`).
pub fn write_gate_lic_01_bundle(
    registry_path: &Path,
    stack_lock_path: &Path,
    step_log_path: &Path,
    out_path: &Path,
) -> Result<GateLic01EvidenceBundle, RiderRefusal> {
    write_gate_lic_01_bundle_with_trust(
        registry_path,
        stack_lock_path,
        step_log_path,
        out_path,
        None,
    )
}

/// Result of offline self-verification of a `GateLic01EvidenceBundle` against its bound inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleVerificationReport {
    pub schema: String,
    pub bundle_digest: Digest,
    pub registry_digest: Digest,
    pub stack_lock_digest: Digest,
    pub step_log_digest: Digest,
    pub step_log_record_count: usize,
    pub trust_class: TrustRootClass,
    pub all_dispositions_owner_signed: bool,
    pub eligible_for_production_evidence: bool,
    pub producer_verdict: String,
    pub independent_verifier_status: String,
    pub verified_ok: bool,
}

/// Recompute every bound digest (`registry_digest`, `stack_lock_digest`, `step_log_digest`,
/// `workflow_manifests`, `bundle_digest`), cross-check `franken-stack.lock`, and validate
/// trust-class/verdict consistency on a persisted `GateLic01EvidenceBundle`.
pub fn verify_gate_lic_01_bundle(
    bundle_path: &Path,
    registry_path: &Path,
    stack_lock_path: &Path,
    step_log_path: &Path,
) -> Result<BundleVerificationReport, RiderRefusal> {
    let raw_bundle = fs::read(bundle_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read bundle `{}`: {e}", bundle_path.display()),
        )
    })?;
    let (bundle, _): (GateLic01EvidenceBundle, Vec<u8>) =
        from_strict_json(&raw_bundle, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("strict GATE-LIC-01 bundle JSON decode failed: {e}"),
            )
        })?;
    if bundle.schema != "fquarry.gate_lic_01.bundle.v2"
        || bundle.gate != "GATE-LIC-01"
        || bundle.bead != "BD-019.01"
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!(
                "unexpected bundle header schema=`{}` gate=`{}` bead=`{}`",
                bundle.schema, bundle.gate, bundle.bead
            ),
        ));
    }

    let raw_reg = fs::read(registry_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read registry `{}`: {e}", registry_path.display()),
        )
    })?;
    let raw_reg_str = std::str::from_utf8(&raw_reg).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("non-UTF-8 registry: {e}"),
        )
    })?;
    let registry = parse_rider_registry_toml(raw_reg_str)?;
    let actual_reg_digest = blake3_digest(&raw_reg);
    if actual_reg_digest != bundle.registry_digest {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "bundle registry_digest mismatch: bundle {} vs file {}",
                bundle.registry_digest, actual_reg_digest
            ),
        ));
    }

    let raw_lock = fs::read(stack_lock_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read stack lock `{}`: {e}", stack_lock_path.display()),
        )
    })?;
    let raw_lock_str = std::str::from_utf8(&raw_lock).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("non-UTF-8 stack lock: {e}"),
        )
    })?;
    let lock_file = parse_and_validate_stack_lock(raw_lock_str).map_err(|violations| {
        RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "franken-stack.lock has {} validation violations",
                violations.len()
            ),
        )
    })?;
    cross_check_stack_lock(&registry, &lock_file)?;
    let actual_lock_digest = blake3_digest(&raw_lock);
    if actual_lock_digest != bundle.stack_lock_digest {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "bundle stack_lock_digest mismatch: bundle {} vs file {}",
                bundle.stack_lock_digest, actual_lock_digest
            ),
        ));
    }

    let raw_log = fs::read(step_log_path).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::LicenseBytesMissingOrUnreadable,
            format!("read step log `{}`: {e}", step_log_path.display()),
        )
    })?;
    let actual_log_digest = blake3_digest(&raw_log);
    let actual_record_count = count_non_empty_jsonl_lines(&raw_log)?;
    if actual_log_digest != bundle.step_log_digest
        || actual_record_count != bundle.step_log_record_count
        || actual_record_count == 0
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "bundle step_log_digest/count mismatch: bundle ({}, {}) vs file ({}, {})",
                bundle.step_log_digest,
                bundle.step_log_record_count,
                actual_log_digest,
                actual_record_count
            ),
        ));
    }

    let mut expected_workflows = BTreeMap::new();
    for entry in &registry.dispositions {
        expected_workflows.insert(
            entry.workflow.0.clone(),
            entry.resolved_dependency_manifest.clone(),
        );
    }
    if expected_workflows != bundle.workflow_manifests
        || registry.open_lic_1_status != bundle.open_lic_1_status
        || registry.suite_rider_license_sha256 != bundle.suite_rider_license_sha256
        || registry.suite_rider_license_blake3 != bundle.suite_rider_license_blake3
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            "bundle workflow_manifests or suite LICENSE constants diverge from registry",
        ));
    }

    let expected_eligible =
        bundle.all_dispositions_owner_signed && bundle.trust_class.is_production_eligible();
    let expected_verdict = if expected_eligible {
        PRODUCER_VERDICT_OWNER_SELF_VERIFIED
    } else {
        PRODUCER_VERDICT_TEST_ONLY
    };
    if bundle.eligible_for_production_evidence != expected_eligible
        || bundle.producer_verdict != expected_verdict
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::TestTrustRootRefusedInProductionMode,
            format!(
                "bundle trust_class={:?}/owner_signed={} disagrees with eligible={} or producer_verdict=`{}`",
                bundle.trust_class,
                bundle.all_dispositions_owner_signed,
                bundle.eligible_for_production_evidence,
                bundle.producer_verdict
            ),
        ));
    }

    let recomputed_digest = compute_bundle_digest(&BundlePreimage {
        all_dispositions_owner_signed: bundle.all_dispositions_owner_signed,
        bead: "BD-019.01",
        eligible_for_production_evidence: bundle.eligible_for_production_evidence,
        gate: "GATE-LIC-01",
        open_lic_1_status: &bundle.open_lic_1_status,
        producer_verdict: &bundle.producer_verdict,
        registry_digest: &bundle.registry_digest,
        schema: "fquarry.gate_lic_01.bundle.v2",
        stack_lock_digest: &bundle.stack_lock_digest,
        step_log_digest: &bundle.step_log_digest,
        step_log_record_count: bundle.step_log_record_count,
        suite_rider_license_blake3: &bundle.suite_rider_license_blake3,
        suite_rider_license_sha256: &bundle.suite_rider_license_sha256,
        trust_class: bundle.trust_class,
        workflow_manifests: &bundle.workflow_manifests,
    })?;
    if recomputed_digest != bundle.bundle_digest {
        return Err(RiderRefusal::new(
            RiderRefusalReason::InvalidReviewSignature,
            format!(
                "bundle_digest mismatch: recomputed {} vs stored {}",
                recomputed_digest, bundle.bundle_digest
            ),
        ));
    }

    Ok(BundleVerificationReport {
        schema: "fquarry.gate_lic_01.bundle_verification.v1".to_string(),
        bundle_digest: bundle.bundle_digest,
        registry_digest: actual_reg_digest,
        stack_lock_digest: actual_lock_digest,
        step_log_digest: actual_log_digest,
        step_log_record_count: actual_record_count,
        trust_class: bundle.trust_class,
        all_dispositions_owner_signed: bundle.all_dispositions_owner_signed,
        eligible_for_production_evidence: bundle.eligible_for_production_evidence,
        producer_verdict: bundle.producer_verdict,
        independent_verifier_status: bundle.independent_verifier_status,
        verified_ok: true,
    })
}

/// CLI entrypoint dispatched from `xtask` main for `xtask check-rider <subcommand> ...`.
pub fn run_cli(args: &[String]) -> i32 {
    let Some(subcmd) = args.first().map(String::as_str) else {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "missing subcommand for `check-rider` (expected resolve|sign|rider-status|admit|control|controls-all|bundle|verify-bundle|blake3)",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    };

    match subcmd {
        "-h" | "--help" | "help" => {
            println!(
                "Usage:\n\
                 \x20 xtask check-rider resolve       --registry <toml> --license-file <path> [--stack-lock <path>] [--target-sources-dir <dir>] [--out <json>]\n\
                 \x20 xtask check-rider sign          [--registry <toml>] [--workflow <id>]... [--key <seed file> --key-id <id>] [--trust-root <json>]\n\
                 \x20 xtask check-rider rider-status  --registry <toml> [--trust-root <json>] [--show-open OPEN-LIC-1] [--workflow <id>] [--utc <i64>] [--out <json>]\n\
                 \x20 xtask check-rider admit         --registry <toml> --workflow <id> [--trust-root <json> | --ephemeral-test-key] [--utc <i64>] [--out <json>]\n\
                 \x20 xtask check-rider control       --registry <toml> --license-file <path> --name <id> [--out <json>]\n\
                 \x20 xtask check-rider controls-all  --registry <toml> --license-file <path> [--out <json>]\n\
                 \x20 xtask check-rider bundle        --registry <toml> --stack-lock <path> --step-log <jsonl> [--trust-root <json>] --out <json>\n\
                 \x20 xtask check-rider verify-bundle --bundle <json> --registry <toml> --stack-lock <path> --step-log <jsonl> [--out <json>]\n\
                 \x20 xtask check-rider blake3        (--file <path> | --stdin)"
            );
            EXIT_OK
        }
        "resolve" => cmd_resolve(&args[1..]),
        "sign" => cmd_sign(&args[1..]),
        "rider-status" => cmd_rider_status(&args[1..]),
        "admit" => cmd_admit(&args[1..]),
        "control" => cmd_control(&args[1..]),
        "controls-all" => cmd_controls_all(&args[1..]),
        "bundle" => cmd_bundle(&args[1..]),
        "verify-bundle" => cmd_verify_bundle(&args[1..]),
        "blake3" => cmd_blake3(&args[1..]),
        other => {
            emit_cli_error(
                EXIT_USAGE,
                "FQUARRY-REF-492",
                &format!("unknown `check-rider` subcommand `{other}`"),
                "fquarry robot-docs tour",
            );
            EXIT_USAGE
        }
    }
}

fn next_flag<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, i32> {
    *i += 1;
    match args.get(*i) {
        Some(v) => Ok(v.as_str()),
        None => {
            emit_cli_error(
                EXIT_USAGE,
                "FQUARRY-REF-492",
                &format!("flag `{flag}` requires a value"),
                "fquarry robot-docs tour",
            );
            Err(EXIT_USAGE)
        }
    }
}

fn cmd_resolve(args: &[String]) -> i32 {
    let mut registry = PathBuf::from("registries/rider_dispositions.toml");
    let mut license_file = PathBuf::from("LICENSE");
    let mut stack_lock: Option<PathBuf> = None;
    let mut target_sources_dir: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry = PathBuf::from(v),
                Err(c) => return c,
            },
            "--license-file" => match next_flag(args, &mut i, "--license-file") {
                Ok(v) => license_file = PathBuf::from(v),
                Err(c) => return c,
            },
            "--stack-lock" => match next_flag(args, &mut i, "--stack-lock") {
                Ok(v) => stack_lock = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--target-sources-dir" => match next_flag(args, &mut i, "--target-sources-dir") {
                Ok(v) => target_sources_dir = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider resolve`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    match resolve_and_verify_registry_with_sources(
        &registry,
        &license_file,
        stack_lock.as_deref(),
        target_sources_dir.as_deref(),
    ) {
        Ok(report) => emit_success_json(&report, out_path.as_deref()),
        Err(refusal) => emit_rider_refusal(&refusal),
    }
}

fn cmd_rider_status(args: &[String]) -> i32 {
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut trust_root_path: Option<PathBuf> = None;
    let mut show_open: Option<String> = None;
    let mut workflow: Option<String> = None;
    let mut current_utc = DEFAULT_M0_EVAL_UTC;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--trust-root" => match next_flag(args, &mut i, "--trust-root") {
                Ok(v) => trust_root_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--show-open" => match next_flag(args, &mut i, "--show-open") {
                Ok(v) => show_open = Some(v.to_string()),
                Err(c) => return c,
            },
            "--workflow" => match next_flag(args, &mut i, "--workflow") {
                Ok(v) => workflow = Some(v.to_string()),
                Err(c) => return c,
            },
            "--utc" => match next_flag(args, &mut i, "--utc") {
                Ok(v) => match v.parse::<i64>() {
                    Ok(t) => current_utc = t,
                    Err(e) => {
                        emit_cli_error(
                            EXIT_USAGE,
                            "FQUARRY-REF-492",
                            &format!("invalid --utc integer `{v}`: {e}"),
                            "fquarry robot-docs tour",
                        );
                        return EXIT_USAGE;
                    }
                },
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider rider-status`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let raw_bytes = match fs::read(&registry_path) {
        Ok(b) => b,
        Err(e) => {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed reading `{}`: {e}", registry_path.display()),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
    };
    let build_digest = blake3_digest(&raw_bytes);
    let registry = match load_rider_registry_file(&registry_path) {
        Ok(r) => r,
        Err(refusal) => return emit_rider_refusal(&refusal),
    };
    let owner_trust = match trust_root_path.as_deref() {
        Some(p) => match load_trusted_review_identity(p) {
            Ok(t) => Some(t),
            Err(refusal) => return emit_rider_refusal(&refusal),
        },
        None => None,
    };

    let sig_checks: Vec<(String, ReviewSignatureCheck)> = registry
        .dispositions
        .iter()
        .map(|entry| {
            let disp = entry.to_disposition();
            (
                entry.workflow.0.clone(),
                verify_disposition_signature_for_mode(
                    &disp,
                    owner_trust.as_ref(),
                    GateEvaluationMode::ProductionOwnerOnly,
                ),
            )
        })
        .collect();

    let query = RiderStatusQuery {
        show_open: show_open.as_deref(),
        workflow_filter: workflow.as_deref(),
        current_utc,
        build_digest,
    };
    match build_rider_status_envelope(
        &registry,
        &query,
        &sig_checks,
        &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
    ) {
        Ok(envelope) => emit_success_json(&envelope, out_path.as_deref()),
        Err(refusal) => emit_rider_refusal(&refusal),
    }
}

/// Why `check-rider sign` signed nothing.
enum SignStop {
    Refused(RiderRefusal),
    Failed(i32, &'static str, String),
}

impl From<RiderRefusal> for SignStop {
    fn from(refusal: RiderRefusal) -> Self {
        Self::Refused(refusal)
    }
}

fn cmd_sign(args: &[String]) -> i32 {
    match sign_from_args(args) {
        Ok(report) => emit_success_json(&report, None),
        Err(SignStop::Refused(refusal)) => emit_rider_refusal(&refusal),
        Err(SignStop::Failed(exit_code, code, message)) => {
            let remedy = format!("fquarry robot-docs refusal {code}");
            emit_cli_error(exit_code, code, &message, &remedy);
            exit_code
        }
    }
}

/// Without a key, report what each row permits. With one, sign the rows in the registry and keep the public key as the
/// trust root.
fn sign_from_args(args: &[String]) -> Result<Value, SignStop> {
    let usage = |message: String| SignStop::Failed(EXIT_USAGE, "FQUARRY-REF-492", message);
    let io = |path: &Path, message: String| {
        SignStop::Failed(
            EXIT_IO,
            "FQUARRY-REF-235",
            format!("{}: {message}", path.display()),
        )
    };
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut trust_root = PathBuf::from("registries/rider_trust.json");
    let (mut workflows, mut key, mut key_id) = (Vec::new(), None, None);
    let (pairs, rest) = args.as_chunks::<2>();
    if let [flag, ..] = rest {
        return Err(usage(format!("flag `{flag}` requires a value")));
    }
    for [flag, value] in pairs {
        match flag.as_str() {
            "--registry" => registry_path = PathBuf::from(value),
            "--workflow" => workflows.push(value.clone()),
            "--key" => key = Some(PathBuf::from(value)),
            "--key-id" => key_id = Some(value.clone()),
            "--trust-root" => trust_root = PathBuf::from(value),
            other => {
                return Err(usage(format!(
                    "unknown flag `{other}` for `check-rider sign`"
                )));
            }
        }
    }

    let text = fs::read_to_string(&registry_path).map_err(|e| io(&registry_path, e.to_string()))?;
    let (key, key_id) = match (key, key_id) {
        (None, None) => {
            let rows = permitted_by(&text, &workflows)?;
            return Ok(json!({ "status": "nothing_signed", "rows": rows }));
        }
        (Some(key), Some(key_id)) => (key, key_id),
        _ => {
            return Err(usage(
                "`check-rider sign` needs --key and --key-id together; without them it shows the rows"
                    .to_string(),
            ));
        }
    };

    let key = load_signing_key(&key)
        .map_err(|e| SignStop::Failed(e.exit_code(), e.refusal_code(), e.message().to_string()))?;
    let (signed, identity) = sign_registry(&text, &workflows, &key, &key_id)?;
    let known = fs::read(&trust_root).map_err(|e| io(&trust_root, e.to_string()))?;
    match owner_review_identity(&known)? {
        Some(known) if known == identity => {}
        // The rows that the other key signed would lose their trust root.
        Some(_) => {
            return Err(SignStop::Refused(RiderRefusal::new(
                RiderRefusalReason::UntrustedReviewKey,
                format!("`{}` names another review key", trust_root.display()),
            )));
        }
        None => {
            let bytes = to_jcs_bytes(&identity, DecodeBudget::standard())
                .map_err(|e| io(&trust_root, e.to_string()))?;
            fs::write(&trust_root, bytes).map_err(|e| io(&trust_root, e.to_string()))?;
        }
    }
    fs::write(&registry_path, &signed).map_err(|e| io(&registry_path, e.to_string()))?;
    let rows = permitted_by(&signed, &workflows)?;
    Ok(json!({ "status": "signed", "review_identity": identity, "rows": rows }))
}

/// What a signature on each chosen row of the registry `text` permits, for the owner to read.
fn permitted_by(text: &str, workflows: &[String]) -> Result<Vec<Value>, RiderRefusal> {
    let registry = parse_rider_registry_toml(text)?;
    let rows = chosen_rows(&registry, workflows)?.into_iter().map(|row| {
        json!({
            "workflow": row.workflow,
            "targets": row.target_keys,
            "actors": row.actors,
            "beneficiaries": row.beneficiaries,
            "access_plan": row.access_plan_spec,
            "artifacts": row.artifact_allowlist_spec.artifacts,
            "validity": row.validity,
            "licensor_permission": row.licensor_permission,
            "review_signature": row.review_signature,
        })
    });
    Ok(rows.collect())
}

fn cmd_admit(args: &[String]) -> i32 {
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut workflow: Option<String> = None;
    let mut trust_root_path: Option<PathBuf> = None;
    let mut ephemeral_test_only = false;
    let mut current_utc = DEFAULT_M0_EVAL_UTC;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--workflow" => match next_flag(args, &mut i, "--workflow") {
                Ok(v) => workflow = Some(v.to_string()),
                Err(c) => return c,
            },
            "--trust-root" => match next_flag(args, &mut i, "--trust-root") {
                Ok(v) => trust_root_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--ephemeral-test-key" => ephemeral_test_only = true,
            "--utc" => match next_flag(args, &mut i, "--utc") {
                Ok(v) => match v.parse::<i64>() {
                    Ok(t) => current_utc = t,
                    Err(e) => {
                        emit_cli_error(
                            EXIT_USAGE,
                            "FQUARRY-REF-492",
                            &format!("invalid --utc integer `{v}`: {e}"),
                            "fquarry robot-docs tour",
                        );
                        return EXIT_USAGE;
                    }
                },
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider admit`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let Some(wf) = workflow else {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`check-rider admit` requires --workflow <id>",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    };
    if ephemeral_test_only && trust_root_path.is_some() {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`--ephemeral-test-key` and `--trust-root` are mutually exclusive",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    }
    let registry = match load_rider_registry_file(&registry_path) {
        Ok(r) => r,
        Err(refusal) => return emit_rider_refusal(&refusal),
    };
    let owner_trust = match trust_root_path.as_deref() {
        Some(p) => match load_trusted_review_identity(p) {
            Ok(t) => Some(t),
            Err(refusal) => return emit_rider_refusal(&refusal),
        },
        None => None,
    };
    match evaluate_workflow_by_name(
        &registry,
        &wf,
        current_utc,
        owner_trust.as_ref(),
        ephemeral_test_only,
    ) {
        Ok(receipt) => emit_success_json(&receipt, out_path.as_deref()),
        Err(refusal) => emit_rider_refusal(&refusal),
    }
}

fn cmd_control(args: &[String]) -> i32 {
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut license_file = PathBuf::from("LICENSE");
    let mut name: Option<String> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--license-file" => match next_flag(args, &mut i, "--license-file") {
                Ok(v) => license_file = PathBuf::from(v),
                Err(c) => return c,
            },
            "--name" => match next_flag(args, &mut i, "--name") {
                Ok(v) => name = Some(v.to_string()),
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider control`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let Some(control_id) = name else {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`check-rider control` requires --name <control-id>",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    };
    if !is_known_f1_control_id(&control_id) {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            &format!("unknown F.1 control `{control_id}`"),
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    }
    let registry = match load_rider_registry_file(&registry_path) {
        Ok(r) => r,
        Err(refusal) => {
            emit_cli_error(
                EXIT_VERIFY_FAILURE,
                "FQUARRY-REF-534",
                &format!(
                    "control harness failed loading registry `{}`: {}",
                    registry_path.display(),
                    refusal.message
                ),
                "fquarry doctor --json",
            );
            return EXIT_VERIFY_FAILURE;
        }
    };
    let license_bytes = match fs::read(&license_file) {
        Ok(b) => b,
        Err(e) => {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed reading `{}`: {e}", license_file.display()),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
    };
    match run_f1_control(&registry, &license_bytes, &control_id) {
        Ok(res) => {
            let io_code = emit_success_json(&res, out_path.as_deref());
            if io_code != EXIT_OK {
                return io_code;
            }
            if !res.passed {
                return EXIT_VERIFY_FAILURE;
            }
            i32::from(res.actual_exit)
        }
        Err(refusal) => {
            emit_cli_error(
                EXIT_VERIFY_FAILURE,
                "FQUARRY-REF-534",
                &format!(
                    "control harness setup failure for `{control_id}`: {}",
                    refusal.message
                ),
                "fquarry doctor --json",
            );
            EXIT_VERIFY_FAILURE
        }
    }
}

fn cmd_controls_all(args: &[String]) -> i32 {
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut license_file = PathBuf::from("LICENSE");
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--license-file" => match next_flag(args, &mut i, "--license-file") {
                Ok(v) => license_file = PathBuf::from(v),
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider controls-all`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let registry = match load_rider_registry_file(&registry_path) {
        Ok(r) => r,
        Err(refusal) => return emit_rider_refusal(&refusal),
    };
    let license_bytes = match fs::read(&license_file) {
        Ok(b) => b,
        Err(e) => {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed reading `{}`: {e}", license_file.display()),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
    };
    match run_all_f1_controls(&registry, &license_bytes) {
        Ok(results) => {
            let all_passed = results.iter().all(|r| r.passed);
            #[derive(Serialize)]
            struct ControlsSummary {
                schema: &'static str,
                open_id: &'static str,
                total_controls: usize,
                passed_controls: usize,
                all_passed: bool,
                producer_verdict: &'static str,
                results: Vec<RiderControlResult>,
            }
            let passed_controls = results.iter().filter(|r| r.passed).count();
            let summary = ControlsSummary {
                schema: "fquarry.rider.controls_summary.v1",
                open_id: OPEN_LIC_1_ID,
                total_controls: results.len(),
                passed_controls,
                all_passed,
                producer_verdict: if all_passed {
                    "PassSelfVerified"
                } else {
                    "Fail"
                },
                results,
            };
            let io_code = emit_success_json(&summary, out_path.as_deref());
            if io_code != EXIT_OK {
                return io_code;
            }
            if all_passed {
                EXIT_OK
            } else {
                EXIT_VERIFY_FAILURE
            }
        }
        Err(refusal) => emit_rider_refusal(&refusal),
    }
}

fn cmd_bundle(args: &[String]) -> i32 {
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut stack_lock_path = PathBuf::from("franken-stack.lock");
    let mut step_log_path: Option<PathBuf> = None;
    let mut trust_root_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--stack-lock" => match next_flag(args, &mut i, "--stack-lock") {
                Ok(v) => stack_lock_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--step-log" => match next_flag(args, &mut i, "--step-log") {
                Ok(v) => step_log_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--trust-root" => match next_flag(args, &mut i, "--trust-root") {
                Ok(v) => trust_root_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider bundle`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let (Some(step_log), Some(out)) = (step_log_path, out_path) else {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`check-rider bundle` requires --step-log <jsonl> and --out <json>",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    };

    let owner_trust = match trust_root_path.as_deref() {
        Some(p) => match load_trusted_review_identity(p) {
            Ok(t) => Some(t),
            Err(refusal) => return emit_rider_refusal(&refusal),
        },
        None => None,
    };

    match write_gate_lic_01_bundle_with_trust(
        &registry_path,
        &stack_lock_path,
        &step_log,
        &out,
        owner_trust.as_ref(),
    ) {
        Ok(bundle) => emit_success_json(&bundle, None),
        Err(refusal) => emit_rider_refusal(&refusal),
    }
}

fn cmd_verify_bundle(args: &[String]) -> i32 {
    let mut bundle_path: Option<PathBuf> = None;
    let mut registry_path = PathBuf::from("registries/rider_dispositions.toml");
    let mut stack_lock_path = PathBuf::from("franken-stack.lock");
    let mut step_log_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--bundle" => match next_flag(args, &mut i, "--bundle") {
                Ok(v) => bundle_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--registry" => match next_flag(args, &mut i, "--registry") {
                Ok(v) => registry_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--stack-lock" => match next_flag(args, &mut i, "--stack-lock") {
                Ok(v) => stack_lock_path = PathBuf::from(v),
                Err(c) => return c,
            },
            "--step-log" => match next_flag(args, &mut i, "--step-log") {
                Ok(v) => step_log_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--out" => match next_flag(args, &mut i, "--out") {
                Ok(v) => out_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider verify-bundle`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    let (Some(bundle), Some(step_log)) = (bundle_path, step_log_path) else {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`check-rider verify-bundle` requires --bundle <json> and --step-log <jsonl>",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    };

    match verify_gate_lic_01_bundle(&bundle, &registry_path, &stack_lock_path, &step_log) {
        Ok(report) => emit_success_json(&report, out_path.as_deref()),
        Err(refusal) => {
            emit_cli_error(
                EXIT_VERIFY_FAILURE,
                "FQUARRY-REF-534",
                &format!(
                    "GATE-LIC-01 bundle verification failed: {}",
                    refusal.message
                ),
                "fquarry doctor --json",
            );
            EXIT_VERIFY_FAILURE
        }
    }
}

fn cmd_blake3(args: &[String]) -> i32 {
    use std::io::Read;

    let mut file_path: Option<PathBuf> = None;
    let mut use_stdin = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--file" => match next_flag(args, &mut i, "--file") {
                Ok(v) => file_path = Some(PathBuf::from(v)),
                Err(c) => return c,
            },
            "--stdin" => use_stdin = true,
            other => {
                emit_cli_error(
                    EXIT_USAGE,
                    "FQUARRY-REF-492",
                    &format!("unknown flag `{other}` for `check-rider blake3`"),
                    "fquarry robot-docs tour",
                );
                return EXIT_USAGE;
            }
        }
        i += 1;
    }

    if use_stdin == file_path.is_some() {
        emit_cli_error(
            EXIT_USAGE,
            "FQUARRY-REF-492",
            "`check-rider blake3` requires exactly one of --file <path> or --stdin",
            "fquarry robot-docs tour",
        );
        return EXIT_USAGE;
    }

    let bytes = if let Some(path) = file_path {
        match fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                emit_cli_error(
                    EXIT_IO,
                    FQUARRY_REF_269,
                    &format!("failed reading `{}`: {e}", path.display()),
                    FQUARRY_REF_269_REMEDY,
                );
                return EXIT_IO;
            }
        }
    } else {
        let mut buf = Vec::new();
        if let Err(e) = std::io::stdin().read_to_end(&mut buf) {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed reading stdin for blake3: {e}"),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
        buf
    };

    println!("{}", blake3_digest(&bytes));
    EXIT_OK
}

fn emit_success_json<T: Serialize>(value: &T, out_path: Option<&Path>) -> i32 {
    let text = match serde_json::to_string_pretty(value) {
        Ok(t) => t,
        Err(e) => {
            emit_cli_error(
                EXIT_VERIFY_FAILURE,
                "FQUARRY-REF-491",
                &format!("failed serializing JSON output: {e}"),
                "fquarry robot-docs refusal FQUARRY-REF-491",
            );
            return EXIT_VERIFY_FAILURE;
        }
    };
    if let Some(p) = out_path {
        if let Some(parent) = p.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = fs::create_dir_all(parent)
        {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed creating output dir `{}`: {e}", parent.display()),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
        if let Err(e) = fs::write(p, &text) {
            emit_cli_error(
                EXIT_IO,
                FQUARRY_REF_269,
                &format!("failed writing `{}`: {e}", p.display()),
                FQUARRY_REF_269_REMEDY,
            );
            return EXIT_IO;
        }
    }
    println!("{text}");
    EXIT_OK
}

fn emit_rider_refusal(refusal: &RiderRefusal) -> i32 {
    #[derive(Serialize)]
    struct RefusalOut<'a> {
        ok: bool,
        refusal_code: &'a str,
        exit_code: u8,
        reason: RiderRefusalReason,
        message: &'a str,
        next_action: &'a str,
    }
    let out = RefusalOut {
        ok: false,
        refusal_code: &refusal.code,
        exit_code: refusal.exit_code,
        reason: refusal.reason,
        message: &refusal.message,
        next_action: &refusal.next_action,
    };
    if let Ok(text) = serde_json::to_string_pretty(&out) {
        println!("{text}");
    }
    eprintln!("{refusal}");
    if refusal.exit_code == 7 {
        EXIT_AUTH_DENIED
    } else {
        i32::from(refusal.exit_code)
    }
}

fn emit_cli_error(exit_code: i32, refusal_code: &str, message: &str, next_action: &str) {
    #[derive(Serialize)]
    struct ErrOut<'a> {
        ok: bool,
        refusal_code: &'a str,
        exit_code: i32,
        message: &'a str,
        next_action: &'a str,
    }
    if let Ok(text) = serde_json::to_string_pretty(&ErrOut {
        ok: false,
        refusal_code,
        exit_code,
        message,
        next_action,
    }) {
        println!("{text}");
    }
    eprintln!("{refusal_code} (exit {exit_code}): {message} [remedy: {next_action}]");
}

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
