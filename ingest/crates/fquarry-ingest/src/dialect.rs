//! Strict `FMT-DIALECT-1` (`registries/dialects.toml`) decoder and lookup (`BD-019.03`,
//! `ADR-DATA-05`, `INV-DATA-4`).

use std::collections::BTreeSet;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::{CORPUS_WIRE_BUDGET, FMT_DIALECT_1};
use serde::{Deserialize, Serialize};

use crate::{FQUARRY_REF_260, IngestError, sha256_wire_digest};

/// Allowed structural subtotal detection rules (substring `"total"` is NEVER permitted).
pub const ALLOWED_SUBTOTAL_RULES: [&str; 5] = [
    "none",
    "structural_summary_section",
    "structural_blank_permit_summary_row",
    "structural_blank_permit_and_summary_marker",
    "structural_county_margin_section",
];

/// Top-level `FMT-DIALECT-1` registry file (`registries/dialects.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialectRegistryFile {
    pub schema_version: String,
    pub registry_id: String,
    pub milestone: String,
    pub dialects: Vec<DialectRow>,
}

/// Single registered inbound dialect contract (`FMT-DIALECT-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DialectRow {
    pub dialect_id: String,
    pub source_ids: Vec<String>,
    pub encoding: String,
    pub delimiter: String,
    pub line_ending: String,
    pub container: String,
    pub header_divergence_allowed: bool,
    pub unit_native: String,
    pub mass_price_basis: String,
    pub crs: String,
    pub subtotal_rule: String,
    #[serde(default)]
    pub pii_drop_columns: Vec<String>,
    #[serde(default)]
    pub suppression_tokens: Vec<String>,
    #[serde(default)]
    pub untrusted_text_columns: Vec<String>,
    pub notes: String,
}

impl DialectRegistryFile {
    /// Strictly decode and validate `registries/dialects.toml` (`FMT-DIALECT-1`).
    pub fn decode_strict(toml_str: &str) -> Result<(Self, WireDigest), IngestError> {
        let parsed: Self = toml::from_str(toml_str).map_err(|err| {
            IngestError::new(
                FQUARRY_REF_260,
                3,
                "G-DATA-QUAR",
                "dialect_registry_decode_failed",
                format!("strict FMT-DIALECT-1 decode failed: {err}"),
                "fquarry data dialect list",
            )
        })?;
        if parsed.schema_version != FMT_DIALECT_1 {
            return Err(IngestError::new(
                FQUARRY_REF_260,
                3,
                "G-DATA-QUAR",
                "unsupported_dialect_schema",
                format!(
                    "expected schema_version `{FMT_DIALECT_1}`, found `{}`",
                    parsed.schema_version
                ),
                "fquarry data dialect list",
            ));
        }

        let mut seen = BTreeSet::new();
        for row in &parsed.dialects {
            if row.dialect_id.trim().is_empty()
                || row
                    .dialect_id
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control())
            {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "invalid_dialect_id",
                    "dialect_id must be non-empty without whitespace or control chars",
                    "fquarry data dialect list",
                ));
            }
            if !seen.insert(row.dialect_id.clone()) {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "duplicate_dialect_id",
                    format!("duplicate dialect_id `{}` in FMT-DIALECT-1", row.dialect_id),
                    "fquarry data dialect list",
                ));
            }
            if !matches!(row.encoding.as_str(), "utf-8" | "latin-1") {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "unsupported_encoding",
                    format!(
                        "dialect `{}` has unsupported encoding `{}` (expected utf-8 or latin-1)",
                        row.dialect_id, row.encoding
                    ),
                    "fquarry data dialect list",
                ));
            }
            if !ALLOWED_SUBTOTAL_RULES.contains(&row.subtotal_rule.as_str()) {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "invalid_subtotal_rule",
                    format!(
                        "dialect `{}` has forbidden or unknown subtotal_rule `{}` (substring 'total' rules are banned by ADR-DATA-05)",
                        row.dialect_id, row.subtotal_rule
                    ),
                    "fquarry data dialect list",
                ));
            }
            if row.source_ids.is_empty() || row.unit_native.trim().is_empty() {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "incomplete_dialect_row",
                    format!(
                        "dialect `{}` requires non-empty source_ids and unit_native",
                        row.dialect_id
                    ),
                    "fquarry data dialect list",
                ));
            }
        }

        let jcs = to_jcs_bytes(&parsed, CORPUS_WIRE_BUDGET).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_260,
                3,
                "G-DATA-QUAR",
                "dialect_canonicalize_failed",
                format!("cannot canonicalize FMT-DIALECT-1 registry: {e}"),
                "fquarry data dialect list",
            )
        })?;
        Ok((parsed, sha256_wire_digest(&jcs)))
    }

    /// Look up a registered dialect for `source_id`; refuse unregistered dialects with
    /// `FQUARRY-REF-260` (exit 3) and remedy `fquarry data dialect list --source <id>`.
    pub fn require_dialect(
        &self,
        dialect_id: &str,
        source_id: &str,
    ) -> Result<&DialectRow, IngestError> {
        let Some(row) = self.dialects.iter().find(|d| d.dialect_id == dialect_id) else {
            return Err(IngestError::new(
                FQUARRY_REF_260,
                3,
                "G-DATA-QUAR",
                "unregistered_dialect",
                format!(
                    "inbound file for source `{source_id}` uses unregistered dialect `{dialect_id}` (INV-DATA-4)"
                ),
                format!("fquarry data dialect list --source {source_id}"),
            ));
        };
        if !row.source_ids.iter().any(|s| s == source_id) {
            return Err(IngestError::new(
                FQUARRY_REF_260,
                3,
                "G-DATA-QUAR",
                "dialect_source_mismatch",
                format!(
                    "dialect `{dialect_id}` is not registered for source `{source_id}` (registered sources: {:?})",
                    row.source_ids
                ),
                format!("fquarry data dialect list --source {source_id}"),
            ));
        }
        Ok(row)
    }

    /// List all dialects registered for `source_id` (or all dialects if `source_id` is `None`).
    pub fn list_for_source(&self, source_id: Option<&str>) -> Vec<&DialectRow> {
        match source_id {
            Some(sid) => self
                .dialects
                .iter()
                .filter(|d| d.source_ids.iter().any(|s| s == sid))
                .collect(),
            None => self.dialects.iter().collect(),
        }
    }
}
