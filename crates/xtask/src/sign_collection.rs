//! Out-of-process signer for unsigned stage, collection and milestone receipts as canonical JSON bytes
//! (`xtask sign-collection-receipt`, BD-068.01 / AC 3 and 10).
//!
//! Keeps `fquarry-verify` strictly verify-only (zero `SigningKey` or `Signer` anywhere in
//! `crates/fquarry-verify/src`): `fquarry-verify bundle --stage-receipt`, `collect` and `assemble`
//! emit an unsigned canonical JCS receipt (`signature_hex == ""`), this subcommand signs those exact
//! bytes using an Ed25519 key file validated under trust-root custody rules, and `fquarry-verify
//! collect` or `assemble` verifies the signature against the trusted `--verifier-key`.
//!
//! Custody checks on the signing key file (all refused with exit 7, `FQUARRY-REF-301`):
//! - path must not be a symlink (`lstat`); a directory or special file is `Invalid` (exit 8);
//! - on Unix, parent directory must be owned by the current effective uid and must not be
//!   group- or world-writable (`mode & 0o022 == 0`);
//! - file is opened once and checked via `fstat` on that handle: `(dev, ino)` must match the
//!   `lstat` result (no swap between check and open), file must be owned by the current
//!   effective uid, and file mode must be strictly owner-only (`0600` or `0400`, no group/other
//!   or exec/special bits); key bytes are read bounded from that same handle.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey};
use fquarry_wire::canonical::{DecodeBudget, StrictJsonValue, parse_strict_json};
use serde::Serialize;

use crate::canonical::to_canonical_json_string;

/// Canonical schema identifier for `CollectionReceipt` (must match `fquarry-verify::gates::collect`).
pub const COLLECTION_RECEIPT_SCHEMA_V1: &str = "fquarry.collection_receipt.v1";

/// Protocol domain tag for `CollectionReceipt` signatures (must match `fquarry-verify::gates::collect`).
pub const COLLECTION_SIGN_DOMAIN: &str = "fquarry.verify.collection_receipt.sig.v1";

/// Schema of the stage receipt that `fquarry-verify bundle --stage-receipt` writes for a `Pass` (must match
/// `fquarry-verify::gates::collect`).
pub const STAGE_RECEIPT_SCHEMA_V1: &str = "fquarry.stage_receipt.v1";

/// Protocol domain tag for stage receipt signatures (must match `fquarry-verify::gates::collect`).
pub const STAGE_RECEIPT_SIGN_DOMAIN: &str = "fquarry.verify.stage_receipt.sig.v1";

/// Schema of the milestone receipt that `fquarry-verify assemble` writes (must match `fquarry-verify::gates::collect`).
pub const MILESTONE_RECEIPT_SCHEMA_V1: &str = "fquarry.milestone_receipt.v1";

/// Protocol domain tag for milestone receipt signatures.
pub const MILESTONE_RECEIPT_SIGN_DOMAIN: &str = "fquarry.verify.milestone_receipt.sig.v1";

/// Bounded JSON decode budget for unsigned receipts (matches `VERIFY_BUDGET`).
pub const RECEIPT_DECODE_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 8 * 1024 * 1024, 32, 65_536);

/// Maximum allowed raw byte length for a 32-byte hex signing seed file.
pub const MAX_KEY_FILE_BYTES: u64 = 256;

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_IO: i32 = 5;
const EXIT_CUSTODY_DENIED: i32 = 7;
const EXIT_VERIFY_FAILURE: i32 = 8;

const REFUSAL_USAGE: &str = "FQUARRY-REF-492";
const REFUSAL_IO: &str = "FQUARRY-REF-235";
const REFUSAL_CUSTODY: &str = "FQUARRY-REF-301";
const REFUSAL_INVALID: &str = "FQUARRY-REF-232";

const NEXT_ACTION_USAGE: &str = "cargo run -p xtask -- sign-collection-receipt --help";
const NEXT_ACTION_CUSTODY: &str =
    "chmod 0600 <key-file> && chmod 0700 <key-dir> && rerun xtask sign-collection-receipt";
const NEXT_ACTION_RECOVER: &str = "re-emit the unsigned receipt via fquarry-verify bundle --stage-receipt, collect or assemble and sign it once";

/// A receipt that this command signs: its schema, its signature domain and exactly its fields. The domain follows the
/// schema, so a signature over one kind of receipt never verifies as another.
struct ReceiptForm {
    schema: &'static str,
    domain: &'static str,
    fields: &'static [&'static str],
}

static RECEIPT_FORMS: [ReceiptForm; 3] = [
    ReceiptForm {
        schema: MILESTONE_RECEIPT_SCHEMA_V1,
        domain: MILESTONE_RECEIPT_SIGN_DOMAIN,
        fields: &[
            "build_cut_digest",
            "collection_receipt_digest",
            "delivered_capabilities",
            "issues_stage_verdicts",
            "milestone",
            "narrowed_stages",
            "required_exit_stages",
            "schema",
            "scope_allowlist_digest",
            "signature_hex",
        ],
    },
    ReceiptForm {
        schema: COLLECTION_RECEIPT_SCHEMA_V1,
        domain: COLLECTION_SIGN_DOMAIN,
        fields: &[
            "bootstrap_checks",
            "build_cut_digest",
            "collector_output_stage",
            "milestone",
            "roster_digest",
            "schema",
            "signature_hex",
            "stage_records",
            "verifier_principal",
        ],
    },
    ReceiptForm {
        schema: STAGE_RECEIPT_SCHEMA_V1,
        domain: STAGE_RECEIPT_SIGN_DOMAIN,
        fields: &[
            "build_cut_digest",
            "gate",
            "independence",
            "narrow_fallback",
            "observed_micro_units",
            "output_digests",
            "producer",
            "receipt_id",
            "registered_stage",
            "runner_host",
            "runner_kind",
            "schema",
            "scope",
            "sealed_attestation_digest",
            "sealer_key_id",
            "signature_hex",
            "status",
            "step_log_order",
            "verifier",
        ],
    },
];

#[derive(Serialize)]
struct SignRefusalEnvelope<'a> {
    refusal_code: &'a str,
    exit_code: i32,
    why: String,
    next_action: &'a str,
}

/// Failure loading the Ed25519 signing key file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyLoadError {
    /// Missing file or OS I/O error (exit 5).
    Io(String),
    /// Custody or permission violation (exit 7, `FQUARRY-REF-301`).
    PermissionDenied(String),
    /// Non-regular file, oversized file, or malformed 64-hex seed (exit 8, `FQUARRY-REF-232`).
    Invalid(String),
}

impl KeyLoadError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Io(_) => EXIT_IO,
            Self::PermissionDenied(_) => EXIT_CUSTODY_DENIED,
            Self::Invalid(_) => EXIT_VERIFY_FAILURE,
        }
    }

    pub fn refusal_code(&self) -> &'static str {
        match self {
            Self::Io(_) => REFUSAL_IO,
            Self::PermissionDenied(_) => REFUSAL_CUSTODY,
            Self::Invalid(_) => REFUSAL_INVALID,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::Io(m) | Self::PermissionDenied(m) | Self::Invalid(m) => m,
        }
    }
}

/// Failure validating or signing an unsigned receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignReceiptError {
    /// Receipt decode/schema/already-signed/signature-check failure (exit 8).
    Invalid(String),
}

impl SignReceiptError {
    pub fn message(&self) -> &str {
        match self {
            Self::Invalid(m) => m,
        }
    }
}

/// Load a 32-byte lowercase-hex Ed25519 signing seed from `path` under strict custody checks.
pub fn load_signing_key(path: &Path) -> Result<SigningKey, KeyLoadError> {
    load_signing_key_observed(path, || {})
}

/// `load_signing_key` with `before_open` invoked after `lstat`/parent checks and immediately
/// before the single `open` call, enabling deterministic TOCTOU `(dev, ino)` swap tests.
pub fn load_signing_key_observed(
    path: &Path,
    before_open: impl FnOnce(),
) -> Result<SigningKey, KeyLoadError> {
    let link_meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(KeyLoadError::PermissionDenied(format!(
                "signing key `{}` is not accessible to signer: {e}",
                path.display()
            )));
        }
        Err(e) => {
            return Err(KeyLoadError::Io(format!(
                "cannot stat signing key `{}`: {e}",
                path.display()
            )));
        }
    };
    if link_meta.file_type().is_symlink() {
        return Err(KeyLoadError::PermissionDenied(format!(
            "signing key `{}` is a symlink; refused for custody safety",
            path.display()
        )));
    }
    if !link_meta.file_type().is_file() {
        return Err(KeyLoadError::Invalid(format!(
            "signing key `{}` must be a regular file (not a directory or special file)",
            path.display()
        )));
    }

    #[cfg(unix)]
    let signer_uid = signer_uid()?;
    #[cfg(unix)]
    check_parent_dir_custody(path, signer_uid)?;

    before_open();
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(KeyLoadError::PermissionDenied(format!(
                "permission denied opening signing key `{}`: {e}",
                path.display()
            )));
        }
        Err(e) => {
            return Err(KeyLoadError::Io(format!(
                "failed opening signing key `{}`: {e}",
                path.display()
            )));
        }
    };
    let meta = file.metadata().map_err(|e| {
        KeyLoadError::Io(format!(
            "cannot fstat opened signing key `{}`: {e}",
            path.display()
        ))
    })?;
    if !meta.is_file() {
        return Err(KeyLoadError::Invalid(format!(
            "opened signing key `{}` is not a regular file",
            path.display()
        )));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (meta.dev(), meta.ino()) != (link_meta.dev(), link_meta.ino()) {
            return Err(KeyLoadError::PermissionDenied(format!(
                "signing key `{}` changed between lstat and open; refused for custody safety",
                path.display()
            )));
        }
        let perm = meta.mode() & 0o7777;
        if perm != 0o600 && perm != 0o400 {
            return Err(KeyLoadError::PermissionDenied(format!(
                "signing key `{}` must be owner-only mode 0600 or 0400 (got {:04o}); refused for custody safety",
                path.display(),
                perm
            )));
        }
        if meta.uid() != signer_uid {
            return Err(KeyLoadError::PermissionDenied(format!(
                "signing key `{}` is owned by uid {}, not by signer (uid {signer_uid}); refused for custody safety",
                path.display(),
                meta.uid()
            )));
        }
    }

    if meta.len() > MAX_KEY_FILE_BYTES {
        return Err(KeyLoadError::Invalid(format!(
            "signing key `{}` size {} exceeds maximum {} bytes",
            path.display(),
            meta.len(),
            MAX_KEY_FILE_BYTES
        )));
    }

    let mut raw = Vec::new();
    if let Err(e) = (&mut file)
        .take(MAX_KEY_FILE_BYTES.saturating_add(1))
        .read_to_end(&mut raw)
    {
        return Err(if e.kind() == io::ErrorKind::PermissionDenied {
            KeyLoadError::PermissionDenied(format!(
                "permission denied reading signing key `{}`: {e}",
                path.display()
            ))
        } else {
            KeyLoadError::Io(format!(
                "failed reading signing key `{}`: {e}",
                path.display()
            ))
        });
    }
    if raw.len() as u64 > MAX_KEY_FILE_BYTES {
        return Err(KeyLoadError::Invalid(format!(
            "signing key `{}` grew beyond maximum {} bytes while reading",
            path.display(),
            MAX_KEY_FILE_BYTES
        )));
    }

    let text = std::str::from_utf8(&raw).map_err(|e| {
        KeyLoadError::Invalid(format!(
            "signing key `{}` is not valid UTF-8: {e}",
            path.display()
        ))
    })?;
    let trimmed = text.trim_end_matches(['\r', '\n']);
    let seed = decode_lower_hex_32(trimmed).map_err(|e| {
        KeyLoadError::Invalid(format!(
            "invalid Ed25519 signing seed in `{}`: {e}",
            path.display()
        ))
    })?;
    Ok(SigningKey::from_bytes(&seed))
}

/// Strictly validate an unsigned stage, collection or milestone receipt, compute the exact signing preimage
/// (domain of its schema + RFC 8785 JCS), sign with `sk`, verify the generated signature with
/// `verify_strict`, and return canonical JCS UTF-8 bytes.
pub fn sign_unsigned_receipt_bytes(
    raw: &[u8],
    sk: &SigningKey,
) -> Result<Vec<u8>, SignReceiptError> {
    let val = parse_strict_json(raw, RECEIPT_DECODE_BUDGET)
        .map_err(|e| SignReceiptError::Invalid(format!("invalid receipt JSON: {}", e.message)))?;

    let StrictJsonValue::Object(mut entries) = val else {
        return Err(SignReceiptError::Invalid(
            "receipt must be a JSON object".to_owned(),
        ));
    };

    let schema = entries
        .iter()
        .find_map(|(k, v)| match (k.as_str(), v) {
            ("schema", StrictJsonValue::String(schema)) => Some(schema.as_str()),
            _ => None,
        })
        .ok_or_else(|| SignReceiptError::Invalid("receipt has no `schema` string".to_owned()))?;
    let form = RECEIPT_FORMS
        .iter()
        .find(|form| form.schema == schema)
        .ok_or_else(|| {
            SignReceiptError::Invalid(format!(
                "unsupported receipt schema `{schema}`; expected `{STAGE_RECEIPT_SCHEMA_V1}`, `{COLLECTION_RECEIPT_SCHEMA_V1}` or `{MILESTONE_RECEIPT_SCHEMA_V1}`"
            ))
        })?;

    let expected_keys: BTreeSet<&str> = form.fields.iter().copied().collect();
    let mut present_keys: BTreeSet<&str> = BTreeSet::new();
    for (k, _) in &entries {
        if !expected_keys.contains(k.as_str()) {
            return Err(SignReceiptError::Invalid(format!(
                "unexpected field `{k}` in a receipt of schema `{schema}`"
            )));
        }
        present_keys.insert(k.as_str());
    }
    if present_keys != expected_keys {
        let missing: Vec<&str> = expected_keys.difference(&present_keys).copied().collect();
        return Err(SignReceiptError::Invalid(format!(
            "receipt of schema `{schema}` misses required fields: {missing:?}"
        )));
    }

    // Validate top-level invariants and refuse already-signed receipts.
    for (k, v) in &entries {
        match k.as_str() {
            "milestone" => match v {
                StrictJsonValue::String(m)
                    if matches!(m.as_str(), "M0" | "M1" | "M2" | "M3" | "M4") => {}
                _ => {
                    return Err(SignReceiptError::Invalid(
                        "collection receipt `milestone` must be one of M0..M4".to_owned(),
                    ));
                }
            },
            "verifier_principal" | "verifier" | "producer" | "receipt_id" | "registered_stage"
            | "build_cut_digest" | "roster_digest" => match v {
                StrictJsonValue::String(s) if !s.trim().is_empty() => {}
                _ => {
                    return Err(SignReceiptError::Invalid(format!(
                        "receipt field `{k}` must be a non-empty string"
                    )));
                }
            },
            "collector_output_stage" => match v {
                StrictJsonValue::Null => {}
                StrictJsonValue::String(s) if !s.trim().is_empty() => {}
                _ => {
                    return Err(SignReceiptError::Invalid(
                        "collection receipt `collector_output_stage` must be null or a non-empty digest string"
                            .to_owned(),
                    ));
                }
            },
            "stage_records" | "bootstrap_checks" => {
                if !matches!(v, StrictJsonValue::Array(_)) {
                    return Err(SignReceiptError::Invalid(format!(
                        "collection receipt `{k}` must be a JSON array"
                    )));
                }
            }
            "signature_hex" => match v {
                StrictJsonValue::String(s) if s.is_empty() => {}
                StrictJsonValue::String(_) => {
                    return Err(SignReceiptError::Invalid(
                        "receipt is already signed (`signature_hex` is non-empty); refusing to overwrite"
                            .to_owned(),
                    ));
                }
                _ => {
                    return Err(SignReceiptError::Invalid(
                        "receipt `signature_hex` must be an empty string before signing".to_owned(),
                    ));
                }
            },
            _ => {}
        }
    }

    // Build exact signing preimage matching the receipt's own `signing_preimage()`:
    // `be_u64(domain.len()) || domain || JCS(body_without_signature_hex)`.
    let unsigned_body_entries: Vec<(String, StrictJsonValue)> = entries
        .iter()
        .filter(|(k, _)| k != "signature_hex")
        .cloned()
        .collect();
    let body_jcs = StrictJsonValue::Object(unsigned_body_entries).to_jcs_bytes();
    let preimage = domain_prefixed(form.domain, &body_jcs);

    let sig: Signature = sk.sign(&preimage);
    sk.verifying_key()
        .verify_strict(&preimage, &sig)
        .map_err(|_| {
            SignReceiptError::Invalid(
                "self-verification of freshly generated Ed25519 signature failed".to_owned(),
            )
        })?;
    let sig_hex = encode_lower_hex(&sig.to_bytes());

    for (k, v) in &mut entries {
        if k == "signature_hex" {
            *v = StrictJsonValue::String(sig_hex.clone());
        }
    }
    Ok(StrictJsonValue::Object(entries).to_jcs_bytes())
}

/// CLI entrypoint for `xtask sign-collection-receipt`.
pub fn run_cli(args: &[String]) -> i32 {
    let mut key_path: Option<PathBuf> = None;
    let mut input_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return EXIT_OK;
            }
            "--key" => {
                if key_path.is_some() {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "flag `--key` may be specified only once".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "missing value for `--key`".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                };
                key_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--input" => {
                if input_path.is_some() {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "flag `--input` may be specified only once".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "missing value for `--input`".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                };
                input_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--out" => {
                if out_path.is_some() {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "flag `--out` may be specified only once".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_refusal(
                        REFUSAL_USAGE,
                        EXIT_USAGE,
                        "missing value for `--out`".to_owned(),
                        NEXT_ACTION_USAGE,
                    );
                };
                out_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--json" => {
                i += 1;
            }
            other => {
                return emit_refusal(
                    REFUSAL_USAGE,
                    EXIT_USAGE,
                    format!("unknown argument `{other}` for `xtask sign-collection-receipt`"),
                    NEXT_ACTION_USAGE,
                );
            }
        }
    }

    let Some(key_path) = key_path else {
        return emit_refusal(
            REFUSAL_USAGE,
            EXIT_USAGE,
            "missing required `--key <key-file>` for `xtask sign-collection-receipt`".to_owned(),
            NEXT_ACTION_USAGE,
        );
    };
    let Some(input_path) = input_path else {
        return emit_refusal(
            REFUSAL_USAGE,
            EXIT_USAGE,
            "missing required `--input <unsigned-receipt.json>` for `xtask sign-collection-receipt`"
                .to_owned(),
            NEXT_ACTION_USAGE,
        );
    };

    let sk = match load_signing_key(&key_path) {
        Ok(k) => k,
        Err(e) => {
            let next = match e {
                KeyLoadError::PermissionDenied(_) => NEXT_ACTION_CUSTODY,
                _ => NEXT_ACTION_RECOVER,
            };
            return emit_refusal(
                e.refusal_code(),
                e.exit_code(),
                e.message().to_owned(),
                next,
            );
        }
    };

    let raw = match read_bounded_file(&input_path, RECEIPT_DECODE_BUDGET.max_encoded_bytes as u64) {
        Ok(bytes) => bytes,
        Err(ReadFileError::Io(msg)) => {
            return emit_refusal(REFUSAL_IO, EXIT_IO, msg, NEXT_ACTION_RECOVER);
        }
        Err(ReadFileError::Invalid(msg)) => {
            return emit_refusal(
                REFUSAL_INVALID,
                EXIT_VERIFY_FAILURE,
                msg,
                NEXT_ACTION_RECOVER,
            );
        }
    };

    let signed_jcs = match sign_unsigned_receipt_bytes(&raw, &sk) {
        Ok(bytes) => bytes,
        Err(e) => {
            return emit_refusal(
                REFUSAL_INVALID,
                EXIT_VERIFY_FAILURE,
                e.message().to_owned(),
                NEXT_ACTION_RECOVER,
            );
        }
    };

    // The file must not exist yet: no signed receipt replaces another one, as in `fquarry-verify`.
    if let Some(out) = out_path
        && let Err(e) = File::create_new(&out).and_then(|mut file| file.write_all(&signed_jcs))
    {
        return emit_refusal(
            REFUSAL_IO,
            EXIT_IO,
            format!("failed writing signed receipt `{}`: {e}", out.display()),
            NEXT_ACTION_RECOVER,
        );
    }

    let mut stdout = io::stdout().lock();
    if stdout.write_all(&signed_jcs).is_err() || stdout.write_all(b"\n").is_err() {
        return EXIT_IO;
    }
    EXIT_OK
}

enum ReadFileError {
    Io(String),
    Invalid(String),
}

fn read_bounded_file(path: &Path, max_bytes: u64) -> Result<Vec<u8>, ReadFileError> {
    let mut file = File::open(path)
        .map_err(|e| ReadFileError::Io(format!("cannot open receipt `{}`: {e}", path.display())))?;
    let meta = file
        .metadata()
        .map_err(|e| ReadFileError::Io(format!("cannot stat receipt `{}`: {e}", path.display())))?;
    if !meta.is_file() {
        return Err(ReadFileError::Invalid(format!(
            "receipt `{}` must be a regular file",
            path.display()
        )));
    }
    if meta.len() > max_bytes {
        return Err(ReadFileError::Invalid(format!(
            "receipt `{}` size {} exceeds decode budget {max_bytes}",
            path.display(),
            meta.len()
        )));
    }
    let mut buf = Vec::new();
    (&mut file)
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| {
            ReadFileError::Io(format!("failed reading receipt `{}`: {e}", path.display()))
        })?;
    if buf.len() as u64 > max_bytes {
        return Err(ReadFileError::Invalid(format!(
            "receipt `{}` grew beyond decode budget {max_bytes} while reading",
            path.display()
        )));
    }
    Ok(buf)
}

#[cfg(unix)]
fn signer_uid() -> Result<u32, KeyLoadError> {
    current_effective_uid().map_err(|e| {
        KeyLoadError::PermissionDenied(format!(
            "cannot determine signer effective uid to check key custody: {e}"
        ))
    })
}

/// Refuse a new key file in a folder from which [`load_signing_key`] would later refuse to read it.
#[cfg(unix)]
pub(crate) fn check_new_key_location(path: &Path) -> Result<(), KeyLoadError> {
    check_parent_dir_custody(path, signer_uid()?)
}

#[cfg(unix)]
fn current_effective_uid() -> io::Result<u32> {
    use std::os::unix::fs::MetadataExt;
    let (reader, _writer) = io::pipe()?;
    let probe = File::from(std::os::fd::OwnedFd::from(reader));
    Ok(probe.metadata()?.uid())
}

#[cfg(unix)]
fn check_parent_dir_custody(path: &Path, signer_uid: u32) -> Result<(), KeyLoadError> {
    use std::os::unix::fs::MetadataExt;
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let meta = match fs::metadata(parent) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(KeyLoadError::PermissionDenied(format!(
                "signing key directory `{}` is not accessible to signer: {e}",
                parent.display()
            )));
        }
        Err(e) => {
            return Err(KeyLoadError::Io(format!(
                "cannot stat signing key directory `{}`: {e}",
                parent.display()
            )));
        }
    };
    let mode = meta.mode();
    if (mode & 0o022) != 0 {
        return Err(KeyLoadError::PermissionDenied(format!(
            "signing key directory `{}` is group- or world-writable (mode {:04o}); refused for custody safety",
            parent.display(),
            mode & 0o7777
        )));
    }
    if meta.uid() != signer_uid {
        return Err(KeyLoadError::PermissionDenied(format!(
            "signing key directory `{}` is owned by uid {}, not by signer (uid {signer_uid}); refused for custody safety",
            parent.display(),
            meta.uid()
        )));
    }
    Ok(())
}

fn decode_lower_hex_32(hex: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!(
            "expected 64 lowercase hex chars (32-byte seed), got {}",
            hex.len()
        ));
    }
    let mut out = [0u8; 32];
    let raw = hex.as_bytes();
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(raw[2 * i])?;
        let lo = hex_nibble(raw[2 * i + 1])?;
        *slot = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err("invalid lowercase hex digit (expected 0-9 or a-f)".to_owned()),
    }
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

fn domain_prefixed(domain: &str, payload: &[u8]) -> Vec<u8> {
    let tag = domain.as_bytes();
    let mut out = Vec::with_capacity(8 + tag.len() + payload.len());
    out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(payload);
    out
}

fn emit_refusal(code: &str, exit_code: i32, why: String, next_action: &str) -> i32 {
    let env = SignRefusalEnvelope {
        refusal_code: code,
        exit_code,
        why,
        next_action,
    };
    match to_canonical_json_string(&env) {
        Ok(json) => println!("{json}"),
        Err(_) => println!(
            "{{\"exit_code\":{exit_code},\"next_action\":\"{next_action}\",\"refusal_code\":\"{code}\"}}"
        ),
    }
    exit_code
}

fn print_help() {
    println!(
        "xtask sign-collection-receipt — out-of-process Ed25519 signer for stage, collection and milestone receipts (BD-068.01)"
    );
    println!();
    println!("Usage:");
    println!(
        "  xtask sign-collection-receipt --key <0600-seed-hex-file> --input <unsigned-receipt.json> [--out <signed-receipt.json>] [--json]"
    );
    println!();
    println!(
        "Exit codes (never 1): 0=ok, 2=usage, 5=I/O, 7=key custody refused, 8=invalid receipt/key"
    );
}
