//! Canonical §40.5 `EvidenceStatus` owner (`BD-015`) and strict verifier-side
//! `franken-stack.lock` (`fquarry.stack_lock.v1`) decoder (`§35.4`, `INV-SUB-4`, `INV-VERIFY-8`).
//!
//! Ownership (`§40.5 DESIGN`):
//! - `BD-015` defines `EvidenceStatus` once here in `fquarry-verify::plan_evidence`.
//! - `BD-057` builds `PlanEvidenceBundle` and `ReproduciblePin` on top of this same type.
//! - `BD-001.02` owns `franken-stack.lock`; this module is strictly read-only and refuses any
//!   variant outside the four §40.5 variants (`CheckedAtPinnedSource`, `ObservedWorkingTree`,
//!   `ReportedInCompanion`, `NotReproducedHere`).

pub mod assemble;
pub mod bundle;
pub use bundle::*;

use std::collections::BTreeMap;
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{PathDigest, VERIFY_BUDGET};
use crate::known_answers::blake3_wire_digest;

/// Expected schema version for `franken-stack.lock` (`BD-001.02`, §35.4).
pub const STACK_LOCK_SCHEMA_V1: &str = "fquarry.stack_lock.v1";

/// Canonical §40.5 `EvidenceStatus` (sole public definition in `fquarry-verify`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EvidenceStatus {
    CheckedAtPinnedSource {
        pin: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        archive: Option<WireDigest>,
    },
    ObservedWorkingTree {
        repo: String,
        tree: WireDigest,
    },
    ReportedInCompanion {
        doc: PathDigest,
    },
    NotReproducedHere {
        why: String,
    },
}

impl EvidenceStatus {
    /// `INV-VERIFY-8`: `ObservedWorkingTree` and `NotReproducedHere` NEVER support a `FACT`.
    pub const fn supports_fact(&self) -> bool {
        matches!(
            self,
            Self::CheckedAtPinnedSource { .. } | Self::ReportedInCompanion { .. }
        )
    }

    /// `ADR-VERIFY-03` / `INV-VERIFY-4`: only `CheckedAtPinnedSource` with a valid full
    /// 40-hex Git commit ID or 64-hex package checksum is eligible for sibling conformance.
    pub fn is_pinned_conformance_eligible(&self) -> bool {
        match self {
            Self::CheckedAtPinnedSource { pin, .. } => {
                is_valid_full_commit_hex(pin) || is_valid_64_hex(pin)
            }
            Self::ObservedWorkingTree { .. }
            | Self::ReportedInCompanion { .. }
            | Self::NotReproducedHere { .. } => false,
        }
    }

    pub const fn variant_name(&self) -> &'static str {
        match self {
            Self::CheckedAtPinnedSource { .. } => "CheckedAtPinnedSource",
            Self::ObservedWorkingTree { .. } => "ObservedWorkingTree",
            Self::ReportedInCompanion { .. } => "ReportedInCompanion",
            Self::NotReproducedHere { .. } => "NotReproducedHere",
        }
    }
}

/// Dependency posture (`§35.4` verbatim variants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Posture {
    Consume,
    Lift,
    Data,
    Worker,
    Oracle,
    Pattern,
}

impl Posture {
    pub fn parse_strict(s: &str) -> Result<Self, StackLockDecodeError> {
        match s {
            "Consume" => Ok(Self::Consume),
            "Lift" => Ok(Self::Lift),
            "Data" => Ok(Self::Data),
            "Worker" => Ok(Self::Worker),
            "Oracle" => Ok(Self::Oracle),
            "Pattern" => Ok(Self::Pattern),
            other => Err(StackLockDecodeError::InvalidField {
                field: "posture",
                detail: format!("unknown Posture `{other}`"),
            }),
        }
    }
}

/// Closure identifier (`§35.4`, `ADR-SUB-02`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ClosureId {
    Main,
    Ingest,
    Mcp,
    Oracle,
}

impl ClosureId {
    pub fn parse_strict(s: &str) -> Result<Self, StackLockDecodeError> {
        match s {
            "main" => Ok(Self::Main),
            "ingest" => Ok(Self::Ingest),
            "mcp" => Ok(Self::Mcp),
            "oracle" => Ok(Self::Oracle),
            other => Err(StackLockDecodeError::InvalidField {
                field: "closure",
                detail: format!("unknown closure `{other}`"),
            }),
        }
    }
}

/// Row criticality classification in `franken-stack.lock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FallbackRowClass {
    Required,
    Optional,
}

/// Fallback / kill disposition attached to a `StackUseRecord` (`§35.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DispositionRef {
    pub row_class: FallbackRowClass,
    pub fallback: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill_ref: Option<String>,
}

/// Pinned dependency source (`§35.4`, `INV-SUB-4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePin {
    pub locator: String,
    /// Full 40-hex commit ID OR exact crate version (`=X.Y.Z`); never a short commit or HEAD!
    pub commit_or_version: String,
    /// Optional git-bundle or source-archive digest for pins absent from remotes (`OPEN-PROG-3`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_bundle: Option<WireDigest>,
    pub evidence_status: EvidenceStatus,
}

impl SourcePin {
    /// Validate that `commit_or_version` is either a full 40-hex lowercase commit ID or an
    /// exact pinned crate version (`=MAJOR.MINOR.PATCH...`), never a short hash or HEAD ref.
    pub fn validate(&self) -> Result<(), StackLockDecodeError> {
        if self.locator.trim().is_empty() {
            return Err(StackLockDecodeError::InvalidField {
                field: "pin.locator",
                detail: "locator must be non-empty".into(),
            });
        }
        if !is_valid_commit_or_exact_version(&self.commit_or_version) {
            return Err(StackLockDecodeError::InvalidField {
                field: "pin.commit_or_version",
                detail: format!(
                    "commit_or_version `{}` must be a full 40-hex lowercase commit ID or exact `=X.Y.Z` version (never short commit or HEAD)",
                    self.commit_or_version
                ),
            });
        }
        if let EvidenceStatus::CheckedAtPinnedSource { pin, archive } = &self.evidence_status {
            if !is_valid_full_commit_hex(pin) && !is_valid_64_hex(pin) {
                return Err(StackLockDecodeError::InvalidField {
                    field: "pin.evidence_status.CheckedAtPinnedSource.pin",
                    detail: format!(
                        "CheckedAtPinnedSource.pin `{pin}` must be a full 40-hex commit or 64-hex checksum"
                    ),
                });
            }
            if is_valid_full_commit_hex(&self.commit_or_version) && pin != &self.commit_or_version {
                return Err(StackLockDecodeError::InvalidField {
                    field: "pin.evidence_status.CheckedAtPinnedSource.pin",
                    detail: format!(
                        "CheckedAtPinnedSource.pin `{pin}` disagrees with commit_or_version `{}`",
                        self.commit_or_version
                    ),
                });
            }
            if let (Some(status_arch), Some(bundle_arch)) = (archive, &self.archive_bundle)
                && status_arch != bundle_arch
            {
                return Err(StackLockDecodeError::InvalidField {
                    field: "pin.evidence_status.CheckedAtPinnedSource.archive",
                    detail: format!(
                        "CheckedAtPinnedSource.archive `{status_arch}` disagrees with pin.archive_bundle `{bundle_arch}`"
                    ),
                });
            }
        }
        Ok(())
    }
}

/// Bound target build graph summary attached to a `StackUseRecord` (`§35.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetGraphSummary {
    pub target_triple: String,
    pub toolchain: String,
    pub lock_digest: WireDigest,
    pub graph_digest: WireDigest,
    pub feature_union: Vec<String>,
    pub build_digest: WireDigest,
}

/// One admitted or candidate dependency use record (`§35.4`, `franken-stack.lock`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackUseRecord {
    pub consumer: String,
    pub posture: Posture,
    pub closure: ClosureId,
    pub pin: SourcePin,
    /// `None` at M0 until `BD-057` assembles `PlanEvidenceBundle` (§35.4 DESIGN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_evidence_bundle: Option<WireDigest>,
    pub source_digest: WireDigest,
    pub licence_digest: WireDigest,
    pub use_scope: String,
    #[serde(default)]
    pub targets: Vec<TargetGraphSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_site: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admission_witness: Option<String>,
    pub fallback: DispositionRef,
}

impl StackUseRecord {
    /// Canonical BLAKE3-256 digest of this record.
    pub fn digest(&self) -> Result<WireDigest, String> {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        Ok(blake3_wire_digest(&jcs))
    }
}

/// Complete decoded `franken-stack.lock` document (`fquarry.stack_lock.v1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackLockDocument {
    pub schema_version: String,
    pub records: Vec<StackUseRecord>,
}

/// Typed error returned by the strict `franken-stack.lock` decoder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StackLockDecodeError {
    Syntax {
        line: usize,
        detail: String,
    },
    UnsupportedSchema(String),
    UnknownEvidenceStatusVariant(String),
    InvalidField {
        field: &'static str,
        detail: String,
    },
    MissingField {
        record_index: usize,
        field: &'static str,
    },
}

impl fmt::Display for StackLockDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { line, detail } => {
                write!(f, "lock syntax error at line {line}: {detail}")
            }
            Self::UnsupportedSchema(s) => write!(f, "unsupported stack lock schema `{s}`"),
            Self::UnknownEvidenceStatusVariant(v) => {
                write!(f, "unknown §40.5 EvidenceStatus variant `{v}`")
            }
            Self::InvalidField { field, detail } => write!(f, "invalid field `{field}`: {detail}"),
            Self::MissingField {
                record_index,
                field,
            } => {
                write!(f, "record #{record_index} missing required field `{field}`")
            }
        }
    }
}

impl std::error::Error for StackLockDecodeError {}

/// Returns `true` iff `s` is an exact 40-character lowercase hexadecimal Git commit ID.
pub fn is_valid_full_commit_hex(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Returns `true` iff `s` is an exact 64-character lowercase hexadecimal digest.
pub fn is_valid_64_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Returns `true` iff `s` is either a full 40-hex commit ID or an exact `=MAJOR.MINOR.PATCH` version.
pub fn is_valid_commit_or_exact_version(s: &str) -> bool {
    if is_valid_full_commit_hex(s) {
        return true;
    }
    if let Some(ver) = s.strip_prefix('=') {
        let parts: Vec<&str> = ver.split('.').collect();
        return parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    }
    false
}

/// `§35.4` drift-reopening check: returns `true` iff any change to source, graph, feature,
/// build, licence, protocol (`use_scope`), or target requires reopening the affected row.
pub fn record_reopens_on_drift(prev: &StackUseRecord, next: &StackUseRecord) -> bool {
    prev.pin.locator != next.pin.locator
        || prev.pin.commit_or_version != next.pin.commit_or_version
        || prev.pin.archive_bundle != next.pin.archive_bundle
        || prev.source_digest != next.source_digest
        || prev.licence_digest != next.licence_digest
        || prev.use_scope != next.use_scope
        || prev.posture != next.posture
        || prev.closure != next.closure
        || prev.targets != next.targets
}

/// Strict std-only decoder for `franken-stack.lock` (`fquarry.stack_lock.v1`, `BD-001.02` / `BD-015`).
///
/// Accepts ONLY the four §40.5 `EvidenceStatus` variants and rejects any fifth variant name,
/// any short commit or HEAD ref, or any malformed digest.
pub fn decode_stack_lock_toml(input: &str) -> Result<StackLockDocument, StackLockDecodeError> {
    #[derive(Default)]
    struct RawRecord {
        top: BTreeMap<String, String>,
        pin: BTreeMap<String, String>,
        ev_variant: Option<String>,
        ev_fields: BTreeMap<String, String>,
        ev_doc_fields: BTreeMap<String, String>,
        fallback: BTreeMap<String, String>,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Section {
        Root,
        Record,
        Pin,
        EvidenceStatus,
        EvidenceStatusDoc,
        Fallback,
    }

    let mut schema_version: Option<String> = None;
    let mut raw_records: Vec<RawRecord> = Vec::new();
    let mut section = Section::Root;

    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line == "[[records]]" {
            raw_records.push(RawRecord::default());
            section = Section::Record;
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let header = line[1..line.len() - 1].trim();
            if header == "records.pin" {
                if raw_records.is_empty() {
                    return Err(StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "[records.pin] outside [[records]]".into(),
                    });
                }
                section = Section::Pin;
            } else if header == "records.fallback" {
                if raw_records.is_empty() {
                    return Err(StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "[records.fallback] outside [[records]]".into(),
                    });
                }
                section = Section::Fallback;
            } else if let Some(rest) = header.strip_prefix("records.pin.evidence_status.") {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "evidence_status table outside [[records]]".into(),
                    })?;
                if let Some(variant) = rest.strip_suffix(".doc") {
                    if variant != "ReportedInCompanion" {
                        return Err(StackLockDecodeError::UnknownEvidenceStatusVariant(
                            rest.to_owned(),
                        ));
                    }
                    if let Some(existing) = &rec.ev_variant
                        && existing != variant
                    {
                        return Err(StackLockDecodeError::Syntax {
                            line: line_no,
                            detail: format!(
                                "conflicting evidence_status `{variant}` after `{existing}`"
                            ),
                        });
                    }
                    rec.ev_variant = Some(variant.to_owned());
                    section = Section::EvidenceStatusDoc;
                } else {
                    match rest {
                        "CheckedAtPinnedSource"
                        | "ObservedWorkingTree"
                        | "ReportedInCompanion"
                        | "NotReproducedHere" => {
                            if rec.ev_variant.is_some() {
                                return Err(StackLockDecodeError::Syntax {
                                    line: line_no,
                                    detail: format!("duplicate evidence_status section `{rest}`"),
                                });
                            }
                            rec.ev_variant = Some(rest.to_owned());
                            section = Section::EvidenceStatus;
                        }
                        other => {
                            return Err(StackLockDecodeError::UnknownEvidenceStatusVariant(
                                other.to_owned(),
                            ));
                        }
                    }
                }
            } else {
                return Err(StackLockDecodeError::Syntax {
                    line: line_no,
                    detail: format!("unexpected TOML section `[{header}]`"),
                });
            }
            continue;
        }

        let Some((k_raw, v_raw)) = line.split_once('=') else {
            return Err(StackLockDecodeError::Syntax {
                line: line_no,
                detail: format!("expected key = value, got `{line}`"),
            });
        };
        let key = k_raw.trim().to_owned();
        let val = v_raw.trim().to_owned();

        let insert_unique = |map: &mut BTreeMap<String, String>,
                             k: String,
                             v: String,
                             ln: usize|
         -> Result<(), StackLockDecodeError> {
            if map.insert(k.clone(), v).is_some() {
                return Err(StackLockDecodeError::Syntax {
                    line: ln,
                    detail: format!("duplicate key `{k}`"),
                });
            }
            Ok(())
        };

        match section {
            Section::Root => {
                if key == "schema_version" {
                    if schema_version.is_some() {
                        return Err(StackLockDecodeError::Syntax {
                            line: line_no,
                            detail: "duplicate root key `schema_version`".into(),
                        });
                    }
                    schema_version = Some(parse_toml_string(&val, line_no)?);
                } else {
                    return Err(StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: format!("unexpected root key `{key}`"),
                    });
                }
            }
            Section::Record => {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "field outside [[records]]".into(),
                    })?;
                insert_unique(&mut rec.top, key, val, line_no)?;
            }
            Section::Pin => {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "pin field outside [[records]]".into(),
                    })?;
                insert_unique(&mut rec.pin, key, val, line_no)?;
            }
            Section::EvidenceStatus => {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "evidence_status field outside [[records]]".into(),
                    })?;
                insert_unique(&mut rec.ev_fields, key, val, line_no)?;
            }
            Section::EvidenceStatusDoc => {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "doc field outside [[records]]".into(),
                    })?;
                insert_unique(&mut rec.ev_doc_fields, key, val, line_no)?;
            }
            Section::Fallback => {
                let rec = raw_records
                    .last_mut()
                    .ok_or_else(|| StackLockDecodeError::Syntax {
                        line: line_no,
                        detail: "fallback field outside [[records]]".into(),
                    })?;
                insert_unique(&mut rec.fallback, key, val, line_no)?;
            }
        }
    }

    let schema_version = schema_version.ok_or(StackLockDecodeError::MissingField {
        record_index: 0,
        field: "schema_version",
    })?;
    if schema_version != STACK_LOCK_SCHEMA_V1 {
        return Err(StackLockDecodeError::UnsupportedSchema(schema_version));
    }

    let mut records = Vec::with_capacity(raw_records.len());
    for (rec_idx, raw) in raw_records.into_iter().enumerate() {
        let req_str = |map: &BTreeMap<String, String>,
                       field: &'static str|
         -> Result<String, StackLockDecodeError> {
            let v = map.get(field).ok_or(StackLockDecodeError::MissingField {
                record_index: rec_idx,
                field,
            })?;
            parse_toml_string(v, rec_idx + 1)
        };
        let opt_str = |map: &BTreeMap<String, String>,
                       field: &'static str|
         -> Result<Option<String>, StackLockDecodeError> {
            match map.get(field) {
                Some(v) => Ok(Some(parse_toml_string(v, rec_idx + 1)?)),
                None => Ok(None),
            }
        };
        let req_digest = |map: &BTreeMap<String, String>,
                          field: &'static str|
         -> Result<WireDigest, StackLockDecodeError> {
            let s = req_str(map, field)?;
            WireDigest::parse_hex(&s).map_err(|e| StackLockDecodeError::InvalidField {
                field,
                detail: e.to_string(),
            })
        };
        let opt_digest = |map: &BTreeMap<String, String>,
                          field: &'static str|
         -> Result<Option<WireDigest>, StackLockDecodeError> {
            match opt_str(map, field)? {
                Some(s) => WireDigest::parse_hex(&s).map(Some).map_err(|e| {
                    StackLockDecodeError::InvalidField {
                        field,
                        detail: e.to_string(),
                    }
                }),
                None => Ok(None),
            }
        };

        let reject_unknown = |map: &BTreeMap<String, String>,
                              allowed: &[&str],
                              field: &'static str|
         -> Result<(), StackLockDecodeError> {
            for k in map.keys() {
                if !allowed.contains(&k.as_str()) {
                    return Err(StackLockDecodeError::InvalidField {
                        field,
                        detail: format!("unknown key `{k}` in record #{rec_idx}"),
                    });
                }
            }
            Ok(())
        };

        reject_unknown(
            &raw.top,
            &[
                "consumer",
                "posture",
                "closure",
                "source_digest",
                "licence_digest",
                "use_scope",
                "call_site",
                "plan_evidence_bundle",
                "admission_witness",
                "targets",
            ],
            "records",
        )?;
        if let Some(tval) = raw.top.get("targets")
            && tval.trim() != "[]"
        {
            return Err(StackLockDecodeError::InvalidField {
                field: "records.targets",
                detail: format!("M0 stack lock expects `targets = []`, got `{tval}`"),
            });
        }
        reject_unknown(
            &raw.pin,
            &["locator", "commit_or_version", "archive_bundle"],
            "records.pin",
        )?;
        reject_unknown(
            &raw.fallback,
            &["row_class", "fallback", "kill_ref"],
            "records.fallback",
        )?;

        let consumer = req_str(&raw.top, "consumer")?;
        let posture = Posture::parse_strict(&req_str(&raw.top, "posture")?)?;
        let closure = ClosureId::parse_strict(&req_str(&raw.top, "closure")?)?;
        let source_digest = req_digest(&raw.top, "source_digest")?;
        let licence_digest = req_digest(&raw.top, "licence_digest")?;
        let use_scope = req_str(&raw.top, "use_scope")?;
        let call_site = opt_str(&raw.top, "call_site")?;
        let plan_evidence_bundle = opt_digest(&raw.top, "plan_evidence_bundle")?;
        let admission_witness = opt_str(&raw.top, "admission_witness")?;

        let locator = req_str(&raw.pin, "locator")?;
        let commit_or_version = req_str(&raw.pin, "commit_or_version")?;
        let archive_bundle = opt_digest(&raw.pin, "archive_bundle")?;

        let ev_variant = raw
            .ev_variant
            .as_deref()
            .ok_or(StackLockDecodeError::MissingField {
                record_index: rec_idx,
                field: "pin.evidence_status",
            })?;
        let evidence_status = match ev_variant {
            "CheckedAtPinnedSource" => {
                reject_unknown(&raw.ev_fields, &["pin", "archive"], "evidence_status")?;
                reject_unknown(&raw.ev_doc_fields, &[], "evidence_status.doc")?;
                EvidenceStatus::CheckedAtPinnedSource {
                    pin: req_str(&raw.ev_fields, "pin")?,
                    archive: opt_digest(&raw.ev_fields, "archive")?,
                }
            }
            "ObservedWorkingTree" => {
                reject_unknown(&raw.ev_fields, &["repo", "tree"], "evidence_status")?;
                reject_unknown(&raw.ev_doc_fields, &[], "evidence_status.doc")?;
                EvidenceStatus::ObservedWorkingTree {
                    repo: req_str(&raw.ev_fields, "repo")?,
                    tree: req_digest(&raw.ev_fields, "tree")?,
                }
            }
            "ReportedInCompanion" => {
                reject_unknown(&raw.ev_fields, &[], "evidence_status")?;
                reject_unknown(
                    &raw.ev_doc_fields,
                    &["path", "digest"],
                    "evidence_status.doc",
                )?;
                EvidenceStatus::ReportedInCompanion {
                    doc: PathDigest {
                        path: req_str(&raw.ev_doc_fields, "path")?,
                        digest: req_digest(&raw.ev_doc_fields, "digest")?,
                    },
                }
            }
            "NotReproducedHere" => {
                reject_unknown(&raw.ev_fields, &["why"], "evidence_status")?;
                reject_unknown(&raw.ev_doc_fields, &[], "evidence_status.doc")?;
                EvidenceStatus::NotReproducedHere {
                    why: req_str(&raw.ev_fields, "why")?,
                }
            }
            other => {
                return Err(StackLockDecodeError::UnknownEvidenceStatusVariant(
                    other.to_owned(),
                ));
            }
        };

        let pin = SourcePin {
            locator,
            commit_or_version,
            archive_bundle,
            evidence_status,
        };
        pin.validate()?;

        let row_class = match req_str(&raw.fallback, "row_class")?.as_str() {
            "Required" => FallbackRowClass::Required,
            "Optional" => FallbackRowClass::Optional,
            other => {
                return Err(StackLockDecodeError::InvalidField {
                    field: "fallback.row_class",
                    detail: format!("unknown row_class `{other}`"),
                });
            }
        };
        let fallback = DispositionRef {
            row_class,
            fallback: req_str(&raw.fallback, "fallback")?,
            kill_ref: opt_str(&raw.fallback, "kill_ref")?,
        };

        records.push(StackUseRecord {
            consumer,
            posture,
            closure,
            pin,
            plan_evidence_bundle,
            source_digest,
            licence_digest,
            use_scope,
            targets: Vec::new(),
            call_site,
            admission_witness,
            fallback,
        });
    }

    Ok(StackLockDocument {
        schema_version,
        records,
    })
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
        } else if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

fn parse_toml_string(raw: &str, line: usize) -> Result<String, StackLockDecodeError> {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner = &trimmed[1..trimmed.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        return Err(StackLockDecodeError::Syntax {
                            line,
                            detail: format!("unsupported escape `\\{other}`"),
                        });
                    }
                    None => {
                        return Err(StackLockDecodeError::Syntax {
                            line,
                            detail: "trailing backslash in string".into(),
                        });
                    }
                }
            } else if c == '"' {
                return Err(StackLockDecodeError::Syntax {
                    line,
                    detail: "unescaped quote inside TOML string".into(),
                });
            } else {
                out.push(c);
            }
        }
        Ok(out)
    } else {
        Err(StackLockDecodeError::Syntax {
            line,
            detail: format!("expected quoted TOML string, got `{trimmed}`"),
        })
    }
}
