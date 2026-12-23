//! Strict `FMT-DIALECT-1` (`registries/dialects.toml`) decoder and lookup (`BD-019.03`,
//! `ADR-DATA-05`, `INV-DATA-4`).

use std::collections::BTreeSet;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::delimited::QuoteRule;
use fquarry_wire::corpus::pdf_table::PdfExtractorPin;
use fquarry_wire::corpus::roster::RosterAgreement;
use fquarry_wire::corpus::table_rows::WithheldByFlag;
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_extractor: Option<PdfExtractorPin>,
    pub dialects: Vec<DialectRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roster_agreement: Option<RosterAgreement>,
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
    #[serde(default)]
    pub quote_rule: QuoteRule,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withheld_by_flag: Vec<WithheldByFlag>,
    pub notes: String,
}

impl DialectRow {
    /// Every rule names a flag, marks and columns. No column has two rules, is a flag itself or is
    /// dropped before the rules apply.
    fn flag_rules_are_sound(&self) -> bool {
        let mut names = BTreeSet::new();
        self.withheld_by_flag.iter().all(|rule| {
            let mut marks = BTreeSet::new();
            let mut all_marks = rule.withheld.iter().chain(&rule.unexplained);
            let mut columns = rule.columns.iter().chain([&rule.flag]);
            !rule.withheld.is_empty()
                && !rule.columns.is_empty()
                && all_marks.all(|mark| {
                    !mark.is_empty() && mark.trim() == mark.as_str() && marks.insert(mark)
                })
                && columns.all(|name| {
                    let mut dropped = self.pii_drop_columns.iter();
                    !name.is_empty()
                        && name.trim() == name.as_str()
                        && names.insert(name.to_ascii_uppercase())
                        && !dropped.any(|pii| pii.eq_ignore_ascii_case(name))
                })
        })
    }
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
            if !row.flag_rules_are_sound() {
                return Err(IngestError::new(
                    FQUARRY_REF_260,
                    3,
                    "G-DATA-QUAR",
                    "invalid_withheld_by_flag",
                    format!(
                        "dialect `{}` needs a flag, marks and columns in every withheld_by_flag rule, each named once",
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

/// Operator data-access package (`BD-056` / WP-31) synthetic schema maps,
/// join-key resolution checks, and repository zero-PII hygiene guard.
pub mod partner {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{DialectRow, QuoteRule};
    use crate::{FQUARRY_REF_261, FQUARRY_REF_265, IngestError};

    /// Static schema map entry for one of the seven §6.5 synthetic operator export families.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct PartnerExportSchema {
        pub family: &'static str,
        pub source_id: &'static str,
        pub dialect_id: &'static str,
        pub example_rel_path: &'static str,
        pub unit_native: &'static str,
        pub mass_price_basis: &'static str,
        pub crs: &'static str,
        pub subtotal_rule: &'static str,
        pub required_columns: &'static [&'static str],
        pub join_keys: &'static [&'static str],
        pub pii_drop_columns: &'static [&'static str],
        pub suppression_tokens: &'static [&'static str],
        pub untrusted_text_columns: &'static [&'static str],
        pub notes: &'static str,
    }

    impl PartnerExportSchema {
        /// Construct the canonical `FMT-DIALECT-1` `DialectRow` for this synthetic export family.
        pub fn to_dialect_row(&self) -> DialectRow {
            DialectRow {
                dialect_id: self.dialect_id.to_owned(),
                source_ids: vec![self.source_id.to_owned()],
                encoding: "utf-8".to_owned(),
                delimiter: ",".to_owned(),
                line_ending: "lf".to_owned(),
                container: "csv".to_owned(),
                header_divergence_allowed: false,
                unit_native: self.unit_native.to_owned(),
                mass_price_basis: self.mass_price_basis.to_owned(),
                crs: self.crs.to_owned(),
                subtotal_rule: self.subtotal_rule.to_owned(),
                pii_drop_columns: self
                    .pii_drop_columns
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
                suppression_tokens: self
                    .suppression_tokens
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
                untrusted_text_columns: self
                    .untrusted_text_columns
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
                quote_rule: QuoteRule::Rfc4180,
                withheld_by_flag: Vec::new(),
                notes: self.notes.to_owned(),
            }
        }
    }

    /// All seven §6.5 synthetic operator export families (`BD-056`, WP-31).
    pub const PARTNER_EXPORT_SCHEMAS: [PartnerExportSchema; 7] = [
        PartnerExportSchema {
            family: "tickets",
            source_id: "synthetic.partner.tickets",
            dialect_id: "synthetic_partner_tickets_v1",
            example_rel_path: "docs/partner/examples/tickets.csv",
            unit_native: "st",
            mass_price_basis: "as_weighed_wet_short_tons_synthetic",
            crs: "none",
            subtotal_rule: "structural_summary_section",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "SHIFT_ID",
                "TICKET_ID",
                "SCALE_EVENT_ID",
                "LOT_ID",
                "PRODUCT_CODE",
                "CUSTOMER_ACCOUNT_ID",
                "QUOTE_ID",
                "INVOICE_ID",
                "NET_WET_ST",
                "MOISTURE_BASIS_TAG",
                "STATUS_FLAG",
                "DISPATCH_NOTE",
            ],
            join_keys: &[
                "SITE_ID",
                "SHIFT_ID",
                "TICKET_ID",
                "SCALE_EVENT_ID",
                "LOT_ID",
                "PRODUCT_CODE",
                "CUSTOMER_ACCOUNT_ID",
                "QUOTE_ID",
                "INVOICE_ID",
            ],
            pii_drop_columns: &["CONTACT_REF_DROP"],
            suppression_tokens: &["NA", "W", "SUPPRESSED"],
            untrusted_text_columns: &["DISPATCH_NOTE"],
            notes: "Synthetic BD-056 operator scale/custody tickets example export (synthetic only; zero real operator or personal data).",
        },
        PartnerExportSchema {
            family: "scale",
            source_id: "synthetic.partner.scale",
            dialect_id: "synthetic_partner_scale_v1",
            example_rel_path: "docs/partner/examples/scale.csv",
            unit_native: "st",
            mass_price_basis: "as_weighed_wet_short_tons_synthetic",
            crs: "EPSG:4326",
            subtotal_rule: "none",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "SHIFT_ID",
                "SCALE_EVENT_ID",
                "TICKET_ID",
                "EQUIPMENT_ID",
                "GROSS_WET_ST",
                "TARE_ST",
                "NET_WET_ST",
                "EVENT_EPOCH_UTC_NS",
                "LAT_E6",
                "LON_E6",
                "SCALE_NOTE",
            ],
            join_keys: &[
                "SITE_ID",
                "SHIFT_ID",
                "SCALE_EVENT_ID",
                "TICKET_ID",
                "EQUIPMENT_ID",
            ],
            pii_drop_columns: &["CONTACT_REF_DROP"],
            suppression_tokens: &["NA", "W"],
            untrusted_text_columns: &["SCALE_NOTE"],
            notes: "Synthetic BD-056 scale-house weighment example export (EPSG:4326 synthetic coordinates; zero personal data).",
        },
        PartnerExportSchema {
            family: "plant_historian",
            source_id: "synthetic.partner.plant_historian",
            dialect_id: "synthetic_partner_plant_historian_v1",
            example_rel_path: "docs/partner/examples/plant_historian.csv",
            unit_native: "st",
            mass_price_basis: "belt_scale_wet_short_tons_synthetic",
            crs: "none",
            subtotal_rule: "structural_summary_section",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "SHIFT_ID",
                "LOT_ID",
                "PRODUCT_CODE",
                "EQUIPMENT_ID",
                "BELT_WET_ST",
                "RUN_MINUTES",
                "POWER_KWH",
                "STATUS_FLAG",
                "HISTORIAN_NOTE",
            ],
            join_keys: &[
                "SITE_ID",
                "SHIFT_ID",
                "LOT_ID",
                "PRODUCT_CODE",
                "EQUIPMENT_ID",
            ],
            pii_drop_columns: &[],
            suppression_tokens: &["NA", "W"],
            untrusted_text_columns: &["HISTORIAN_NOTE"],
            notes: "Synthetic BD-056 plant historian belt-scale throughput example export; offline sensors stay typed Absence.",
        },
        PartnerExportSchema {
            family: "lab",
            source_id: "synthetic.partner.lab",
            dialect_id: "synthetic_partner_lab_v1",
            example_rel_path: "docs/partner/examples/lab.csv",
            unit_native: "pct_bp",
            mass_price_basis: "oven_dry_moisture_and_gradation_synthetic",
            crs: "none",
            subtotal_rule: "none",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "SHIFT_ID",
                "LOT_ID",
                "PRODUCT_CODE",
                "SAMPLE_ID",
                "TEST_METHOD_ID",
                "MOISTURE_WET_BP",
                "PASSING_NO200_BP",
                "STATUS_FLAG",
                "LAB_NOTE",
            ],
            join_keys: &["SITE_ID", "SHIFT_ID", "LOT_ID", "PRODUCT_CODE"],
            pii_drop_columns: &[],
            suppression_tokens: &["NA", "W"],
            untrusted_text_columns: &["LAB_NOTE"],
            notes: "Synthetic BD-056 quality/lab moisture and gradation example export; pending tests stay typed Absence.",
        },
        PartnerExportSchema {
            family: "maintenance",
            source_id: "synthetic.partner.maintenance",
            dialect_id: "synthetic_partner_maintenance_v1",
            example_rel_path: "docs/partner/examples/maintenance.csv",
            unit_native: "minutes",
            mass_price_basis: "equipment_downtime_minutes_synthetic",
            crs: "none",
            subtotal_rule: "none",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "SHIFT_ID",
                "EQUIPMENT_ID",
                "WORK_ORDER_ID",
                "EVENT_KIND",
                "DOWNTIME_MINUTES",
                "SAFETY_HOLD_FLAG",
                "STATUS_FLAG",
                "MAINT_NOTE",
            ],
            join_keys: &["SITE_ID", "SHIFT_ID", "EQUIPMENT_ID"],
            pii_drop_columns: &[],
            suppression_tokens: &["NA", "W"],
            untrusted_text_columns: &["MAINT_NOTE"],
            notes: "Synthetic BD-056 maintenance, downtime, and scale calibration example export.",
        },
        PartnerExportSchema {
            family: "quotes",
            source_id: "synthetic.partner.quotes",
            dialect_id: "synthetic_partner_quotes_v1",
            example_rel_path: "docs/partner/examples/quotes.csv",
            unit_native: "synthetic_cents_per_st",
            mass_price_basis: "fob_plant_synthetic_placeholder",
            crs: "none",
            subtotal_rule: "none",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "QUOTE_ID",
                "CUSTOMER_ACCOUNT_ID",
                "PRODUCT_CODE",
                "PRICE_BASIS",
                "SYNTHETIC_CENTS_PER_ST",
                "VALID_FROM_UTC_NS",
                "VALID_TO_UTC_NS",
                "STATUS_FLAG",
                "QUOTE_NOTE",
            ],
            join_keys: &["SITE_ID", "QUOTE_ID", "CUSTOMER_ACCOUNT_ID", "PRODUCT_CODE"],
            pii_drop_columns: &["CONTACT_REF_DROP"],
            suppression_tokens: &["NA", "W", "SUPPRESSED"],
            untrusted_text_columns: &["QUOTE_NOTE"],
            notes: "Synthetic BD-056 quote example export with placeholder integer cents only (zero real market prices; OPEN-PROG-1 applies).",
        },
        PartnerExportSchema {
            family: "ar",
            source_id: "synthetic.partner.ar",
            dialect_id: "synthetic_partner_ar_v1",
            example_rel_path: "docs/partner/examples/ar.csv",
            unit_native: "synthetic_cents",
            mass_price_basis: "invoice_extended_synthetic_placeholder",
            crs: "none",
            subtotal_rule: "structural_summary_section",
            required_columns: &[
                "ROW_KIND",
                "SITE_ID",
                "INVOICE_ID",
                "TICKET_ID",
                "QUOTE_ID",
                "CUSTOMER_ACCOUNT_ID",
                "BILLED_ST",
                "SYNTHETIC_EXTENDED_CENTS",
                "ADJUSTMENT_KIND",
                "STATUS_FLAG",
                "AR_NOTE",
            ],
            join_keys: &[
                "SITE_ID",
                "INVOICE_ID",
                "TICKET_ID",
                "QUOTE_ID",
                "CUSTOMER_ACCOUNT_ID",
            ],
            pii_drop_columns: &["CONTACT_REF_DROP"],
            suppression_tokens: &["NA", "W", "SUPPRESSED"],
            untrusted_text_columns: &["AR_NOTE"],
            notes: "Synthetic BD-056 AR/invoice example export with placeholder cents and immutable original + credit-adjustment lines.",
        },
    ];

    /// Cross-family referential join rule matching `docs/partner/join_key_map.md`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct JoinKeyRule {
        pub key_column: &'static str,
        pub owner_family: &'static str,
        pub referencing_families: &'static [&'static str],
    }

    pub const PARTNER_JOIN_KEY_RULES: [JoinKeyRule; 10] = [
        JoinKeyRule {
            key_column: "SITE_ID",
            owner_family: "tickets",
            referencing_families: &[
                "scale",
                "plant_historian",
                "lab",
                "maintenance",
                "quotes",
                "ar",
            ],
        },
        JoinKeyRule {
            key_column: "SHIFT_ID",
            owner_family: "tickets",
            referencing_families: &["scale", "plant_historian", "lab", "maintenance"],
        },
        JoinKeyRule {
            key_column: "TICKET_ID",
            owner_family: "tickets",
            referencing_families: &["scale", "ar"],
        },
        JoinKeyRule {
            key_column: "SCALE_EVENT_ID",
            owner_family: "scale",
            referencing_families: &["tickets"],
        },
        JoinKeyRule {
            key_column: "LOT_ID",
            owner_family: "plant_historian",
            referencing_families: &["lab", "tickets"],
        },
        JoinKeyRule {
            key_column: "PRODUCT_CODE",
            owner_family: "quotes",
            referencing_families: &["tickets", "plant_historian", "lab"],
        },
        JoinKeyRule {
            key_column: "EQUIPMENT_ID",
            owner_family: "maintenance",
            referencing_families: &["scale", "plant_historian"],
        },
        JoinKeyRule {
            key_column: "QUOTE_ID",
            owner_family: "quotes",
            referencing_families: &["tickets", "ar"],
        },
        JoinKeyRule {
            key_column: "INVOICE_ID",
            owner_family: "ar",
            referencing_families: &["tickets"],
        },
        JoinKeyRule {
            key_column: "CUSTOMER_ACCOUNT_ID",
            owner_family: "quotes",
            referencing_families: &["tickets", "ar"],
        },
    ];

    /// Summary emitted after checking every join key across all seven synthetic exports.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct PartnerJoinReport {
        pub families_checked: usize,
        pub rules_checked: usize,
        pub total_foreign_key_links_verified: usize,
    }

    /// Return the seven canonical `FMT-DIALECT-1` rows for `BD-056`.
    pub fn synthetic_partner_dialect_rows() -> Vec<DialectRow> {
        PARTNER_EXPORT_SCHEMAS
            .iter()
            .map(PartnerExportSchema::to_dialect_row)
            .collect()
    }

    /// Verify that every join key in `PARTNER_JOIN_KEY_RULES` exists as a column
    /// in every family declared to carry it and that every referencing foreign-key
    /// value resolves in its owner family's accepted rows.
    pub fn verify_partner_join_keys(
        accepted_tables: &BTreeMap<String, Vec<BTreeMap<String, String>>>,
    ) -> Result<PartnerJoinReport, IngestError> {
        for schema in &PARTNER_EXPORT_SCHEMAS {
            let Some(rows) = accepted_tables.get(schema.family) else {
                return Err(IngestError::new(
                    FQUARRY_REF_261,
                    8,
                    "G-DATA-QUAR",
                    "missing_partner_family",
                    format!(
                        "missing accepted rows for partner family `{}`",
                        schema.family
                    ),
                    "fquarry data dialect list",
                ));
            };
            if rows.is_empty() {
                return Err(IngestError::new(
                    FQUARRY_REF_261,
                    8,
                    "G-DATA-QUAR",
                    "empty_partner_family",
                    format!("partner family `{}` has zero accepted rows", schema.family),
                    "fquarry data dialect list",
                ));
            }
            for row in rows {
                for &col in schema.required_columns {
                    if !row.contains_key(col) {
                        return Err(IngestError::new(
                            FQUARRY_REF_261,
                            8,
                            "G-DATA-QUAR",
                            "missing_required_column",
                            format!(
                                "partner family `{}` is missing required column `{col}`",
                                schema.family
                            ),
                            "fquarry data dialect list",
                        ));
                    }
                }
            }
        }

        let mut links_verified = 0usize;
        for rule in &PARTNER_JOIN_KEY_RULES {
            let owner_rows = accepted_tables.get(rule.owner_family).ok_or_else(|| {
                IngestError::new(
                    FQUARRY_REF_261,
                    8,
                    "G-DATA-QUAR",
                    "missing_join_owner",
                    format!("join owner family `{}` absent", rule.owner_family),
                    "fquarry data dialect list",
                )
            })?;
            let owner_keys: BTreeSet<&str> = owner_rows
                .iter()
                .filter_map(|r| r.get(rule.key_column).map(String::as_str))
                .filter(|v| !v.is_empty())
                .collect();
            if owner_keys.is_empty() {
                return Err(IngestError::new(
                    FQUARRY_REF_261,
                    8,
                    "G-DATA-QUAR",
                    "empty_join_owner_keys",
                    format!(
                        "owner family `{}` has zero non-empty `{}` values",
                        rule.owner_family, rule.key_column
                    ),
                    "fquarry data dialect list",
                ));
            }

            for &ref_family in rule.referencing_families {
                let ref_rows = accepted_tables.get(ref_family).ok_or_else(|| {
                    IngestError::new(
                        FQUARRY_REF_261,
                        8,
                        "G-DATA-QUAR",
                        "missing_join_ref_family",
                        format!("referencing family `{ref_family}` absent"),
                        "fquarry data dialect list",
                    )
                })?;
                for (row_idx, row) in ref_rows.iter().enumerate() {
                    let Some(val) = row.get(rule.key_column) else {
                        return Err(IngestError::new(
                            FQUARRY_REF_261,
                            8,
                            "G-DATA-QUAR",
                            "missing_join_key_column",
                            format!(
                                "family `{ref_family}` row {} lacks declared join key `{}`",
                                row_idx + 1,
                                rule.key_column
                            ),
                            "fquarry data dialect list",
                        ));
                    };
                    if val.is_empty() || !owner_keys.contains(val.as_str()) {
                        return Err(IngestError::new(
                            FQUARRY_REF_261,
                            8,
                            "G-DATA-QUAR",
                            "unresolved_join_key",
                            format!(
                                "family `{ref_family}` row {} has unresolved {} `{val}` not found in owner `{}`",
                                row_idx + 1,
                                rule.key_column,
                                rule.owner_family
                            ),
                            "fquarry data dialect list",
                        ));
                    }
                    links_verified += 1;
                }
            }
        }

        Ok(PartnerJoinReport {
            families_checked: PARTNER_EXPORT_SCHEMAS.len(),
            rules_checked: PARTNER_JOIN_KEY_RULES.len(),
            total_foreign_key_links_verified: links_verified,
        })
    }

    /// Reject any email-like token (`user@domain.tld`), 10-digit US phone pattern
    /// (`NNN-NNN-NNNN`, `NNN.NNN.NNNN`, or `(NNN) NNN-NNNN`), or SSN pattern
    /// (`NNN-NN-NNNN`) in `docs/partner/` files (`AGENTS.md`).
    pub fn verify_no_personal_data_markers(
        rel_path: &str,
        content: &str,
    ) -> Result<(), IngestError> {
        for (line_no, line) in content.lines().enumerate() {
            // Check parenthesized phone forms `(NNN) NNN-NNNN` / `(NNN)NNN-NNNN`
            // before token splitting strips parentheses.
            let line_bytes = line.as_bytes();
            for i in 0..line_bytes.len() {
                if line_bytes[i] == b'('
                    && i + 5 <= line_bytes.len()
                    && line_bytes[i + 4] == b')'
                    && line_bytes[i + 1..i + 4].iter().all(u8::is_ascii_digit)
                {
                    let mut j = i + 5;
                    while j < line_bytes.len() && matches!(line_bytes[j], b' ' | b'-' | b'.') {
                        j += 1;
                    }
                    if j + 8 <= line_bytes.len()
                        && line_bytes[j..j + 3].iter().all(u8::is_ascii_digit)
                        && matches!(line_bytes[j + 3], b'-' | b'.')
                        && line_bytes[j + 4..j + 8].iter().all(u8::is_ascii_digit)
                    {
                        return Err(IngestError::new(
                            FQUARRY_REF_265,
                            7,
                            "G-DATA-CONF",
                            "personal_identifier_in_partner_package",
                            format!(
                                "detected parenthesized phone pattern in `{rel_path}` line {} (no personal data permitted in repo)",
                                line_no + 1
                            ),
                            "fquarry data quarantine --check-pii",
                        ));
                    }
                }
            }

            for raw_token in line.split(|c: char| {
                c.is_whitespace()
                    || matches!(
                        c,
                        ',' | ';'
                            | '"'
                            | '\''
                            | '('
                            | ')'
                            | '['
                            | ']'
                            | '<'
                            | '>'
                            | '|'
                            | '='
                            | '/'
                    )
            }) {
                let trimmed =
                    raw_token.trim_matches(|c| matches!(c, '.' | ':' | '!' | '?' | '`' | '+'));
                let token = trimmed
                    .strip_prefix("mailto:")
                    .or_else(|| trimmed.strip_prefix("MAILTO:"))
                    .or_else(|| trimmed.strip_prefix("tel:"))
                    .or_else(|| trimmed.strip_prefix("TEL:"))
                    .unwrap_or(trimmed)
                    .trim_start_matches('+');
                if let Some((local, domain)) = token.split_once('@')
                    && !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
                {
                    return Err(IngestError::new(
                        FQUARRY_REF_265,
                        7,
                        "G-DATA-CONF",
                        "personal_email_in_partner_package",
                        format!(
                            "detected email-like token in `{rel_path}` line {} (no personal data permitted in repo)",
                            line_no + 1
                        ),
                        "fquarry data quarantine --check-pii",
                    ));
                }
                let bytes = token.as_bytes();
                let phone_bytes =
                    if bytes.len() == 14 && bytes[0] == b'1' && matches!(bytes[1], b'-' | b'.') {
                        &bytes[2..]
                    } else {
                        bytes
                    };
                let is_phone = phone_bytes.len() == 12
                    && ((phone_bytes[3] == b'-' && phone_bytes[7] == b'-')
                        || (phone_bytes[3] == b'.' && phone_bytes[7] == b'.'))
                    && phone_bytes[..3].iter().all(u8::is_ascii_digit)
                    && phone_bytes[4..7].iter().all(u8::is_ascii_digit)
                    && phone_bytes[8..12].iter().all(u8::is_ascii_digit);
                let is_ssn = bytes.len() == 11
                    && bytes[3] == b'-'
                    && bytes[6] == b'-'
                    && bytes[..3].iter().all(u8::is_ascii_digit)
                    && bytes[4..6].iter().all(u8::is_ascii_digit)
                    && bytes[7..11].iter().all(u8::is_ascii_digit);
                if is_phone || is_ssn {
                    return Err(IngestError::new(
                        FQUARRY_REF_265,
                        7,
                        "G-DATA-CONF",
                        "personal_identifier_in_partner_package",
                        format!(
                            "detected phone/SSN pattern in `{rel_path}` line {} (no personal data permitted in repo)",
                            line_no + 1
                        ),
                        "fquarry data quarantine --check-pii",
                    ));
                }
            }
        }
        Ok(())
    }
}
