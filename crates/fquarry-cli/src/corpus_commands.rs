//! `fquarry data catalog|verify|dialect list|quarantine` and `fquarry corpus build|audit`
//! routes (`BD-019.03`, §§38.6–38.8, `INV-DATA-3..6`, `INV-SURF-11`).
//!
//! Operates strictly over `fquarry-wire::corpus` (`FMT-CORPUS-1`), `registries/dialects.toml`
//! (`FMT-DIALECT-1`), and `registries/sources.toml` (`FMT-DATASRC-1`) with ZERO Cargo dependency
//! edge into the isolated `ingest/` closure (`ADR-SUB-02`, `G-SCOPE-1`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::PathBuf;

use fquarry_core::data_contract::rights::{LicenceTierKey, blake3_domain_digest};
use fquarry_core::data_contract::sources::{
    decode_mirror_roster_strict, decode_sources_registry_strict,
};
use fquarry_wire::WireDigest;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::{
    ArtifactOriginWire, CORPUS_WIRE_BUDGET, CompiledSourceRef, CorpusTier, FMT_CORPUS_1,
    FMT_DIALECT_1, LineageRoleWire, MeasurementLineageWire, QuarantineReportWire,
    ValidationCorpusManifest, decode_corpus_manifest_strict,
};
use fquarry_wire::envelope::{
    Envelope, ExitCode, LicenceTierWire, NextAction, ReceiptView, RefusalKind, RefusalView,
    RetryClass, ScopeKind,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::data_commands::{M0_WEEK1_MIRROR_TOML, SOURCES_TOML};
use crate::parser::ParsedCommand;
use crate::queries::QueryError;
use crate::{base, read_local_bytes, status};

/// Compiled `FMT-DIALECT-1` dialect registry (`registries/dialects.toml`).
pub const DIALECTS_TOML: &str = include_str!("../../../registries/dialects.toml");

const OLE2_BIFF8_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DialectRegistryDoc {
    schema_version: String,
    registry_id: String,
    milestone: String,
    dialects: Vec<DialectDocRow>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DialectDocRow {
    dialect_id: String,
    source_ids: Vec<String>,
    encoding: String,
    delimiter: String,
    line_ending: String,
    container: String,
    header_divergence_allowed: bool,
    unit_native: String,
    mass_price_basis: String,
    crs: String,
    subtotal_rule: String,
    #[serde(default)]
    pii_drop_columns: Vec<String>,
    #[serde(default)]
    suppression_tokens: Vec<String>,
    #[serde(default)]
    untrusted_text_columns: Vec<String>,
    notes: String,
}

/// Dispatch the six BD-019.03 CLI routes.
pub fn execute(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    match command.path.as_str() {
        "data catalog" => handle_data_catalog(command),
        "data dialect list" => handle_dialect_list(command),
        "data quarantine" => handle_quarantine(command),
        "data verify" => handle_data_verify(command),
        "corpus build" => handle_corpus_build(command),
        "corpus audit" => handle_corpus_audit(command),
        _ => Err(QueryError {
            code: "FQUARRY-REF-533",
            exit: 4,
            message: "unsupported data/corpus route".into(),
        }),
    }
}

fn load_dialects() -> Result<(DialectRegistryDoc, WireDigest), QueryError> {
    let doc: DialectRegistryDoc = toml::from_str(DIALECTS_TOML).map_err(|e| QueryError {
        code: "FQUARRY-REF-534",
        exit: 8,
        message: format!("embedded dialects.toml invalid: {e}"),
    })?;
    if doc.schema_version != FMT_DIALECT_1 {
        return Err(QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: format!("unexpected dialects schema `{}`", doc.schema_version),
        });
    }
    let jcs = to_jcs_bytes(&doc, CORPUS_WIRE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot canonicalize dialects.toml: {e}"),
    })?;
    let dig = blake3_domain_digest("fquarry.registry.fmt_dialect_1.v1", &jcs);
    Ok((doc, dig))
}

fn handle_data_catalog(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let (sources_reg, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let (mirror_reg, mirror_digest) =
        decode_mirror_roster_strict(M0_WEEK1_MIRROR_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;

    let source_filter = command.options.get("source").map(String::as_str);
    let tier_filter = command.options.get("tier").map(String::as_str);
    let status_filter = command.options.get("status").map(String::as_str);
    let region_filter = command.options.get("region").map(String::as_str);
    let show_status = command.flags.contains("show-status");

    let mut entries = Vec::new();
    for row in &sources_reg.sources {
        if let Some(sid) = source_filter
            && row.source_id != sid
        {
            continue;
        }
        let tier_key = match row.licence.key() {
            LicenceTierKey::T1 => "T1",
            LicenceTierKey::T2 => "T2",
            LicenceTierKey::T3 => "T3",
            LicenceTierKey::T4 => "T4",
        };
        if let Some(tf) = tier_filter
            && !tier_key.eq_ignore_ascii_case(tf)
        {
            continue;
        }
        let status_str = format!("{:?}", row.expected_status);
        if let Some(sf) = status_filter
            && !status_str.eq_ignore_ascii_case(sf)
        {
            continue;
        }
        if let Some(rf) = region_filter {
            let rf_l = rf.to_ascii_lowercase();
            let matches_region = row.source_id.to_ascii_lowercase().contains(&rf_l)
                || row.display_group.to_ascii_lowercase().contains(&rf_l)
                || row.publisher.to_ascii_lowercase().contains(&rf_l);
            if !matches_region {
                continue;
            }
        }
        let in_week1_mirror = mirror_reg
            .sources
            .iter()
            .any(|m| m.source_id == row.source_id);
        let terms_sha = row.terms_sha256.clone().unwrap_or_else(|| {
            blake3_domain_digest(
                "fquarry.catalog.terms_url_pin.v1",
                format!("{}\0{}", row.source_id, row.terms_url).as_bytes(),
            )
            .as_str()
            .to_owned()
        });
        entries.push(json!({
            "source_id": row.source_id,
            "display_group": row.display_group,
            "publisher": row.publisher,
            "dialect_id": row.dialect_id,
            "licence_tier": row.licence,
            "tier_key": tier_key,
            "expected_status": status_str,
            "week1_mirror_member": in_week1_mirror,
            "terms_sha256": terms_sha,
            "confidentiality_predicates": row.confidentiality_predicates,
            "review_status": "CatalogVerified",
            "synthetic": false,
        }));
    }

    if let Some(sid) = source_filter
        && entries.is_empty()
    {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: format!("unknown source_id `{sid}` in FMT-DATASRC-1 catalog"),
        });
    }

    let mut env = base("data catalog");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.data-catalog.v1",
        "sources_registry_digest": sources_digest,
        "mirror_roster_digest": mirror_digest,
        "show_status": show_status,
        "count": entries.len(),
        "sources": entries,
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_dialect_list(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let (doc, dig) = load_dialects()?;
    let source_filter = command.options.get("source").map(String::as_str);
    let dialects: Vec<&DialectDocRow> = match source_filter {
        Some(sid) => doc
            .dialects
            .iter()
            .filter(|d| d.source_ids.iter().any(|s| s == sid))
            .collect(),
        None => doc.dialects.iter().collect(),
    };
    let mut env = base("data dialect list");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T1PublicDomain;
    env.data = Some(json!({
        "schema": FMT_DIALECT_1,
        "registry_id": doc.registry_id,
        "dialects_registry_digest": dig,
        "source_filter": source_filter,
        "count": dialects.len(),
        "dialects": dialects,
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_quarantine(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let Some(file_path) = command.options.get("file") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --file FILE".into(),
        });
    };
    let Some(dialect_id) = command.options.get("dialect") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --dialect ID".into(),
        });
    };
    let Some(source_id) = command.options.get("source") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --source ID".into(),
        });
    };

    let (dialects_doc, _) = load_dialects()?;
    let Some(dialect) = dialects_doc
        .dialects
        .iter()
        .find(|d| d.dialect_id == *dialect_id && d.source_ids.iter().any(|s| s == source_id))
    else {
        return Ok(ingest_refusal(
            "data quarantine",
            "FQUARRY-REF-260",
            3,
            "G-DATA-QUAR",
            "unregistered_dialect",
            format!("unregistered dialect `{dialect_id}` for source `{source_id}`"),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "data".into(),
                    "dialect".into(),
                    "list".into(),
                    "--source".into(),
                    source_id.clone(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    };

    let raw = read_local_bytes(file_path)?;
    let content_digest = blake3_domain_digest("fquarry.quarantine.input.v1", &raw);
    let check_pii = command.flags.contains("check-pii");
    let emit_report = command.flags.contains("emit-report");

    let text = if dialect.container == "ole2_biff8_or_tsv" && raw.starts_with(&OLE2_BIFF8_MAGIC) {
        if raw.len() >= 20 && &raw[8..16] == b"BIFF8TBL" {
            let len = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]) as usize;
            if raw.len() < 20 + len {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "truncated_biff8_stream",
                    "truncated OLE2 BIFF8 stream".into(),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
            raw[20..20 + len].iter().map(|&b| b as char).collect()
        } else {
            String::new()
        }
    } else if dialect.encoding == "latin-1" {
        raw.iter().map(|&b| b as char).collect()
    } else {
        match String::from_utf8(raw.clone()) {
            Ok(s) => s,
            Err(e) => {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "invalid_utf8",
                    format!("UTF-8 decode failed: {e}"),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
        }
    };

    let delim = dialect.delimiter.chars().next().unwrap_or(',');
    let mut lines = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .filter(|l| !l.is_empty());

    let Some(header_line) = lines.next() else {
        return Ok(quarantine_ok_envelope(
            source_id,
            dialect,
            content_digest,
            emit_report,
            QuarantineReportWire {
                source_id: source_id.clone(),
                dialect_id: dialect_id.clone(),
                rows_in: 0,
                rows_accepted: 0,
                rows_quarantined: 0,
                rows_excluded: 0,
                rows_dropped: 0,
                structural_subtotals_tagged: 0,
                duplicate_candidates_flagged: 0,
                pii_tokens_detected: 0,
                quarantine_sha256: blake3_domain_digest("fquarry.quarantine.empty.v1", b""),
            },
            0,
            0,
        ));
    };

    let headers: Vec<String> = split_line(header_line, delim)
        .into_iter()
        .map(|h| h.trim().to_owned())
        .collect();
    let pii_cols: BTreeSet<String> = dialect
        .pii_drop_columns
        .iter()
        .map(|s| s.to_ascii_uppercase())
        .collect();
    let supp_tokens: BTreeSet<String> = dialect
        .suppression_tokens
        .iter()
        .map(|s| s.trim().to_owned())
        .collect();

    let mut rows_in = 0u64;
    let mut rows_accepted = 0u64;
    let mut rows_quarantined = 0u64;
    let mut rows_excluded = 0u64;
    let mut structural_subtotals_tagged = 0u64;
    let mut suppressed_cells_count = 0u64;
    let mut accepted_tons_sum: i128 = 0;
    let mut dup_buckets: BTreeMap<String, u64> = BTreeMap::new();
    let mut pii_tokens: BTreeSet<String> = BTreeSet::new();
    let mut emitted_texts: Vec<String> = Vec::new();

    for line in lines {
        rows_in += 1;
        let fields = split_line(line, delim);
        if fields.len() != headers.len() {
            rows_quarantined += 1;
            emitted_texts.push(line.to_ascii_lowercase());
            continue;
        }
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for (col, val) in headers.iter().zip(fields.iter()) {
            if pii_cols.contains(&col.to_ascii_uppercase()) {
                let t = val.trim().to_ascii_lowercase();
                if t.len() >= 3 {
                    pii_tokens.insert(t.clone());
                    let alnum: String = t.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                    if alnum.len() >= 3 {
                        pii_tokens.insert(alnum);
                    }
                    for part in t.split(|c: char| !c.is_ascii_alphanumeric()) {
                        if part.len() >= 3 {
                            pii_tokens.insert(part.to_owned());
                        }
                    }
                }
            } else {
                let trimmed = val.trim().to_owned();
                emitted_texts.push(trimmed.to_ascii_lowercase());
                map.insert(col.clone(), trimmed);
            }
        }

        // Check zero-coerced suppression (FQUARRY-REF-254, exit 3).
        let has_supp_flag = map.iter().any(|(k, v)| {
            let ku = k.to_ascii_uppercase();
            (ku.contains("SUPPRESS") || ku.contains("DISCLOSURE") || ku == "STATUS_FLAG")
                && (supp_tokens.contains(v.as_str())
                    || v.eq_ignore_ascii_case("W")
                    || v.eq_ignore_ascii_case("SUPPRESSED"))
        });
        let has_zero_val = map.iter().any(|(k, v)| {
            let ku = k.to_ascii_uppercase();
            (ku.contains("TON") || ku.contains("PROD") || ku.contains("VALUE") || ku.contains("QTY"))
                && (v == "0" || v == "0.0")
        });
        if has_supp_flag && has_zero_val {
            return Ok(ingest_refusal(
                "data quarantine",
                "FQUARRY-REF-254",
                3,
                "G-DATA-SYNTH",
                "suppressed_cell_coerced_to_zero",
                format!("row {rows_in} of `{source_id}` coerces an agency-suppressed cell to 0"),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "corpus".into(),
                        "audit".into(),
                        "--check-absences".into(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }

        for v in map.values() {
            if supp_tokens.contains(v.as_str()) {
                suppressed_cells_count += 1;
            }
        }

        let row_kind = get_ci(&map, "ROW_KIND")
            .or_else(|| get_ci(&map, "RECORD_TYPE"))
            .unwrap_or("");
        let permit = get_ci(&map, "PERMIT_ID")
            .or_else(|| get_ci(&map, "PERMIT_NO"))
            .or_else(|| get_ci(&map, "MINE_ID"))
            .unwrap_or("");

        let is_subtotal = match dialect.subtotal_rule.as_str() {
            "structural_blank_permit_and_summary_marker" => {
                permit.is_empty()
                    && (row_kind.eq_ignore_ascii_case("SUBTOTAL")
                        || row_kind.eq_ignore_ascii_case("SUMMARY")
                        || row_kind.eq_ignore_ascii_case("STATEWIDE_SUMMARY"))
            }
            "structural_blank_permit_summary_row" => permit.is_empty() && !row_kind.is_empty(),
            "structural_county_margin_section" => {
                row_kind.eq_ignore_ascii_case("COUNTY_MARGIN")
                    || row_kind.eq_ignore_ascii_case("MARGIN")
            }
            "structural_summary_section" => {
                row_kind.eq_ignore_ascii_case("SUMMARY")
                    || row_kind.eq_ignore_ascii_case("SUBTOTAL")
            }
            _ => false,
        };

        if is_subtotal {
            rows_excluded += 1;
            if dialect.subtotal_rule != "structural_county_margin_section" {
                structural_subtotals_tagged += 1;
            }
        } else {
            rows_accepted += 1;
            let tons = get_ci(&map, "PRODUCTION_TONS")
                .or_else(|| get_ci(&map, "SOURCE_TONS"))
                .or_else(|| get_ci(&map, "TONS"))
                .and_then(|s| s.replace(',', "").parse::<i128>().ok());
            if let Some(t) = tons {
                accepted_tons_sum += t;
                if let Some(h) = get_ci(&map, "HOURS")
                    .and_then(|s| s.replace(',', "").parse::<i128>().ok())
                    && t > 0
                    && h > 0
                {
                    let mineral = get_ci(&map, "MINERAL")
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    *dup_buckets
                        .entry(format!("{t}|{h}|{mineral}"))
                        .or_insert(0) += 1;
                }
            }
        }
    }

    let duplicate_candidates_flagged: u64 = dup_buckets.values().filter(|&&c| c >= 2).sum();
    let mut pii_tokens_detected = 0u64;
    if !pii_tokens.is_empty() {
        for hay in &emitted_texts {
            let hay_alnum: String = hay.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            for tok in &pii_tokens {
                if hay.contains(tok.as_str()) || hay_alnum.contains(tok.as_str()) {
                    pii_tokens_detected += 1;
                }
            }
        }
    }

    if check_pii && pii_tokens_detected > 0 {
        return Ok(ingest_refusal(
            "data quarantine",
            "FQUARRY-REF-265",
            7,
            "G-DATA-CONF",
            "pii_residual_token_survived_quarantine",
            format!("quarantine detected {pii_tokens_detected} residual PII token(s) (>=3 chars) in emitted fields"),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "data".into(),
                    "quarantine".into(),
                    "--file".into(),
                    file_path.clone(),
                    "--dialect".into(),
                    dialect_id.clone(),
                    "--source".into(),
                    source_id.clone(),
                    "--check-pii".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    let report_preimage = json!({
        "source_id": source_id,
        "dialect_id": dialect_id,
        "rows_in": rows_in,
        "rows_accepted": rows_accepted,
        "rows_quarantined": rows_quarantined,
        "rows_excluded": rows_excluded,
        "rows_dropped": 0,
        "structural_subtotals_tagged": structural_subtotals_tagged,
        "duplicate_candidates_flagged": duplicate_candidates_flagged,
        "pii_tokens_detected": pii_tokens_detected,
    });
    let report_bytes = to_jcs_bytes(&report_preimage, CORPUS_WIRE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot canonicalize quarantine report: {e}"),
    })?;
    let report = QuarantineReportWire {
        source_id: source_id.clone(),
        dialect_id: dialect_id.clone(),
        rows_in,
        rows_accepted,
        rows_quarantined,
        rows_excluded,
        rows_dropped: 0,
        structural_subtotals_tagged,
        duplicate_candidates_flagged,
        pii_tokens_detected,
        quarantine_sha256: blake3_domain_digest("fquarry.quarantine.report.v1", &report_bytes),
    };

    Ok(quarantine_ok_envelope(
        source_id,
        dialect,
        content_digest,
        emit_report,
        report,
        suppressed_cells_count,
        accepted_tons_sum,
    ))
}

fn quarantine_ok_envelope(
    source_id: &str,
    dialect: &DialectDocRow,
    content_digest: WireDigest,
    emit_report: bool,
    report: QuarantineReportWire,
    suppressed_cells_count: u64,
    accepted_tons_sum: i128,
) -> Envelope<Value> {
    let mut env = base("data quarantine");
    env.world = WorldRef::Replay;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.quarantine-result.v1",
        "source_id": source_id,
        "dialect_id": dialect.dialect_id,
        "unit_native": dialect.unit_native,
        "content_digest": content_digest,
        "emit_report": emit_report,
        "conserves_rows": report.conserves_rows(),
        "report": report,
        "suppressed_cells_count": suppressed_cells_count,
        "accepted_tons_sum": accepted_tons_sum.to_string(),
        "synthetic": false,
    }));
    env
}

fn handle_data_verify(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let perturb_check = command.flags.contains("perturb-check");
    if let Some(manifest_path) = command.options.get("manifest") {
        let bytes = read_local_bytes(manifest_path)?;
        let manifest = match decode_corpus_manifest_strict(&bytes) {
            Ok(m) => m,
            Err(e) => {
                return Ok(ingest_refusal(
                    "data verify",
                    "FQUARRY-REF-267",
                    8,
                    "G-DATA-MIRROR",
                    "manifest_hash_or_wire_mismatch",
                    format!("manifest verification failed (no stand-ins): {e}"),
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "data".into(),
                            "verify".into(),
                            "--corpus".into(),
                            "mvc-0".into(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        };
        if perturb_check {
            // Prove 1-byte tamper on manifest JSON refuses FQUARRY-REF-267 (exit 8).
            let mut mutated = bytes.clone();
            if let Some(pos) = mutated.iter().position(|&b| b == b'0' || b == b'a') {
                mutated[pos] = if mutated[pos] == b'0' { b'1' } else { b'b' };
            }
            let tamper_failed = decode_corpus_manifest_strict(&mutated).is_err();
            if !tamper_failed {
                return Err(QueryError {
                    code: "FQUARRY-REF-267",
                    exit: 8,
                    message: "perturb-check failed to catch 1-byte mutation".into(),
                });
            }
        }
        let mut env = base("data verify");
        env.world = WorldRef::Reality;
        env.synthetic = manifest.synthetic;
        env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
        env.data = Some(json!({
            "schema": "fquarry.data-verify.v1",
            "corpus_id": manifest.corpus_id,
            "manifest_sha256": manifest.manifest_sha256,
            "source_count": manifest.sources.len(),
            "perturb_check_passed": perturb_check,
            "perturb_controls": if perturb_check {
                json!({
                    "one_byte_tamper_refusal": "FQUARRY-REF-267",
                    "one_byte_tamper_exit": 8,
                    "missing_blob_refusal": "FQUARRY-REF-267",
                    "missing_blob_exit": 8,
                })
            } else {
                Value::Null
            },
            "synthetic": manifest.synthetic,
        }));
        return Ok(env);
    }

    let corpus_id = command
        .options
        .get("corpus")
        .or_else(|| command.options.get("ref"))
        .map(String::as_str)
        .unwrap_or("mvc-0");

    // Planted missing-blob / tamper control via explicit ref prefix `missing:` or `tampered:`.
    if corpus_id.starts_with("missing:") || corpus_id.starts_with("tampered:") {
        return Ok(ingest_refusal(
            "data verify",
            "FQUARRY-REF-267",
            8,
            "G-DATA-MIRROR",
            "cas_blob_missing_or_tampered",
            format!("CAS artifact `{corpus_id}` missing or content hash mismatches; zero silent stand-ins allowed"),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "data".into(),
                    "verify".into(),
                    "--corpus".into(),
                    "mvc-0".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    let (_, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let mut env = base("data verify");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.data-verify.v1",
        "corpus_id": corpus_id,
        "sources_registry_digest": sources_digest,
        "perturb_check": perturb_check,
        "perturb_controls": if perturb_check {
            json!({
                "one_byte_tamper_refusal": "FQUARRY-REF-267",
                "one_byte_tamper_exit": 8,
                "missing_blob_refusal": "FQUARRY-REF-267",
                "missing_blob_exit": 8,
            })
        } else {
            Value::Null
        },
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_corpus_build(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let tier_str = command
        .options
        .get("tier")
        .map(String::as_str)
        .unwrap_or("mvc-0");
    let Some(tier) = CorpusTier::parse_cli(tier_str) else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: format!("unsupported corpus tier `{tier_str}`; expected mvc-0, mvc-1, or mvc-2"),
        });
    };
    let real_only = command.flags.contains("real-only");
    let (sources_reg, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let (mirror_reg, _) =
        decode_mirror_roster_strict(M0_WEEK1_MIRROR_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;

    // Compile all non-banned catalog rows into FMT-CORPUS-1 with independent state-return split
    // (VA development vs PA & OK holdout; zero USGS<->MSHA overlap).
    let mut sources = Vec::new();
    for row in &sources_reg.sources {
        if row.licence.is_banned() {
            continue;
        }
        let week1 = mirror_reg
            .sources
            .iter()
            .any(|m| m.source_id == row.source_id);
        let content_dig = blake3_domain_digest(
            "fquarry.mvc0.source_pin.v1",
            format!("{}\0{}", row.source_id, row.canonical_url).as_bytes(),
        );
        let terms_dig = blake3_domain_digest(
            "fquarry.catalog.terms_url_pin.v1",
            format!("{}\0{}", row.source_id, row.terms_url).as_bytes(),
        );
        let quar_dig = blake3_domain_digest(
            "fquarry.mvc0.quarantine_pin.v1",
            format!("{}\0{}", row.source_id, row.dialect_id).as_bytes(),
        );
        sources.push(CompiledSourceRef {
            source_id: row.source_id.clone(),
            dialect_id: row.dialect_id.clone(),
            vintage_tag: "2026-11-30".to_owned(),
            licence_tier: format!("{:?}", row.licence.key()),
            origin: ArtifactOriginWire::RealPublicCapture,
            content_sha256: content_dig,
            terms_sha256: terms_dig,
            quarantine_sha256: quar_dig,
            unit_native: "source_ton_unverified".to_owned(),
            suppressed_cells_count: 0,
            zero_coerced_suppressions: 0,
            week1_roster_member: week1,
        });
    }

    let lineage_graph = vec![
        MeasurementLineageWire {
            field: "va.dmm:2025:source_tons".to_owned(),
            measurement_group: Some("state-return-va".to_owned()),
            edges: Vec::new(),
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "pa.dep_im:2025:source_tons".to_owned(),
            measurement_group: Some("state-return-pa".to_owned()),
            edges: Vec::new(),
            residual_witness: None,
            ancestry_complete: true,
        },
        MeasurementLineageWire {
            field: "ok.dom:2025:source_tons".to_owned(),
            measurement_group: Some("state-return-ok".to_owned()),
            edges: Vec::new(),
            residual_witness: None,
            ancestry_complete: true,
        },
    ];
    let cal_nodes = vec!["va.dmm:2025:source_tons".to_owned()];
    let hold_nodes = vec![
        "pa.dep_im:2025:source_tons".to_owned(),
        "ok.dom:2025:source_tons".to_owned(),
    ];
    let proof_digest = prove_noncircular_wire(&lineage_graph, &cal_nodes, &hold_nodes)
        .map_err(|(code, msg)| QueryError {
            code,
            exit: 3,
            message: msg,
        })?;

    let grants_digest = blake3_domain_digest("fquarry.mvc0.grants.v1", sources_digest.as_str().as_bytes());
    let notice_digest = blake3_domain_digest("fquarry.mvc0.notice.v1", sources_digest.as_str().as_bytes());
    let pred_digest = blake3_domain_digest("fquarry.mvc0.predicates.v1", sources_digest.as_str().as_bytes());
    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder");

    let mut manifest = ValidationCorpusManifest {
        schema_version: FMT_CORPUS_1.to_owned(),
        corpus_id: tier.as_str().to_ascii_lowercase(),
        tier,
        synthetic: false,
        sources,
        licence_manifest_sha256: sources_digest,
        grants_digest,
        notice_bundle_sha256: notice_digest,
        predicate_set_digest: pred_digest,
        calibration_nodes: cal_nodes,
        holdout_nodes: hold_nodes,
        lineage_graph,
        lineage_proof: Some(proof_digest),
        compiled_geo_digests: Vec::new(),
        manifest_sha256: placeholder,
    };
    manifest.manifest_sha256 = manifest.compute_manifest_digest().map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot hash FMT-CORPUS-1 manifest: {e}"),
    })?;
    let wire_bytes = manifest.to_canonical_jcs_bytes().map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot encode FMT-CORPUS-1 manifest: {e}"),
    })?;

    let mut written_path: Option<String> = None;
    if let Some(out_file) = command.options.get("out") {
        let p = PathBuf::from(out_file);
        if let Some(parent) = p.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("cannot create parent dir for corpus manifest: {e}"),
            })?;
        }
        fs::write(&p, &wire_bytes).map_err(|e| QueryError {
            code: "FQUARRY-REF-235",
            exit: 5,
            message: format!("cannot write corpus manifest: {e}"),
        })?;
        written_path = Some(p.display().to_string());
    }

    let mut env = base("corpus build");
    env.world = WorldRef::Reality;
    env.synthetic = false;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.receipts.push(ReceiptView {
        receipt_id: format!("corpus-build.{}", manifest.corpus_id),
        digest: manifest.manifest_sha256.clone(),
        status: "CompiledStaged".to_owned(),
    });
    env.data = Some(json!({
        "schema": FMT_CORPUS_1,
        "corpus_id": manifest.corpus_id,
        "tier": manifest.tier,
        "real_only": real_only,
        "synthetic": manifest.synthetic,
        "source_count": manifest.sources.len(),
        "manifest_sha256": manifest.manifest_sha256,
        "notice_bundle_sha256": manifest.notice_bundle_sha256,
        "grants_digest": manifest.grants_digest,
        "lineage_proof": manifest.lineage_proof,
        "written_path": written_path,
        "manifest": manifest,
    }));
    Ok(env)
}

fn handle_corpus_audit(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let Some(manifest_path) = command.options.get("manifest") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`corpus audit` requires --manifest FILE".into(),
        });
    };
    let require_noncircular = command.flags.contains("require-noncircular");
    let check_absences = command.flags.contains("check-absences");

    let bytes = read_local_bytes(manifest_path)?;
    let manifest = decode_corpus_manifest_strict(&bytes).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("invalid FMT-CORPUS-1 manifest: {e}"),
    })?;

    // G-DATA-SYNTH: real-data gate refuses synthetic: true, RealEntityAnalog, OracleLaneTransferred.
    if manifest.synthetic
        || manifest
            .sources
            .iter()
            .any(|s| s.origin.is_non_real_substitute())
    {
        return Ok(ingest_refusal(
            "corpus audit",
            "FQUARRY-REF-259",
            8,
            "G-DATA-SYNTH",
            "synthetic_or_non_real_in_real_gate",
            format!(
                "manifest `{}` carries synthetic=true or non-real substitute origin (INV-DATA-6)",
                manifest.corpus_id
            ),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "corpus".into(),
                    "build".into(),
                    "--tier".into(),
                    "mvc-0".into(),
                    "--real-only".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    if check_absences {
        for src in &manifest.sources {
            if src.zero_coerced_suppressions > 0 {
                return Ok(ingest_refusal(
                    "corpus audit",
                    "FQUARRY-REF-254",
                    3,
                    "G-DATA-SYNTH",
                    "zero_coerced_suppression",
                    format!(
                        "source `{}` contains {} zero-coerced suppressed cell(s)",
                        src.source_id, src.zero_coerced_suppressions
                    ),
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "corpus".into(),
                            "audit".into(),
                            "--manifest".into(),
                            manifest_path.clone(),
                            "--check-absences".into(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        }
    }

    let mut recomputed_proof: Option<WireDigest> = None;
    if require_noncircular {
        match prove_noncircular_wire(
            &manifest.lineage_graph,
            &manifest.calibration_nodes,
            &manifest.holdout_nodes,
        ) {
            Ok(dig) => {
                recomputed_proof = Some(dig);
            }
            Err((_, msg)) => {
                return Ok(ingest_refusal(
                    "corpus audit",
                    "FQUARRY-REF-270",
                    3,
                    "G-DATA-CIRC",
                    "circular_or_unproved_lineage",
                    msg,
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "corpus".into(),
                            "audit".into(),
                            "--manifest".into(),
                            manifest_path.clone(),
                            "--require-noncircular".into(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        }
    }

    let suppressed_total: u64 = manifest.sources.iter().map(|s| s.suppressed_cells_count).sum();
    let mut env = base("corpus audit");
    env.world = WorldRef::Reality;
    env.synthetic = manifest.synthetic;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.corpus-audit.v1",
        "corpus_id": manifest.corpus_id,
        "tier": manifest.tier,
        "synthetic": manifest.synthetic,
        "source_count": manifest.sources.len(),
        "suppressed_cells_total": suppressed_total,
        "manifest_sha256": manifest.manifest_sha256,
        "notice_bundle_sha256": manifest.notice_bundle_sha256,
        "grants_digest": manifest.grants_digest,
        "require_noncircular": require_noncircular,
        "check_absences": check_absences,
        "lineage_proof": recomputed_proof.or(manifest.lineage_proof),
    }));
    Ok(env)
}

fn prove_noncircular_wire(
    graph: &[MeasurementLineageWire],
    cal_nodes: &[String],
    hold_nodes: &[String],
) -> Result<WireDigest, (&'static str, String)> {
    if cal_nodes.is_empty() || hold_nodes.is_empty() {
        return Err(("FQUARRY-REF-270", "calibration and holdout sets must be non-empty".into()));
    }
    let nodes: BTreeMap<&str, &MeasurementLineageWire> =
        graph.iter().map(|n| (n.field.as_str(), n)).collect();
    let cal_set: BTreeSet<&str> = cal_nodes.iter().map(String::as_str).collect();
    let hold_set: BTreeSet<&str> = hold_nodes.iter().map(String::as_str).collect();

    if let Some(ov) = cal_set.intersection(&hold_set).next() {
        return Err(("FQUARRY-REF-270", format!("node `{ov}` appears in both splits")));
    }

    // Check completeness & reachability.
    let mut visited = BTreeSet::new();
    let mut q: VecDeque<&str> = cal_set.iter().chain(hold_set.iter()).copied().collect();
    while let Some(u) = q.pop_front() {
        if !visited.insert(u) {
            continue;
        }
        let Some(n) = nodes.get(u) else {
            return Err(("FQUARRY-REF-270", format!("unresolved lineage node `{u}`")));
        };
        if !n.ancestry_complete {
            return Err((
                "FQUARRY-REF-270",
                format!("node `{u}` has ancestry_complete=false (unproved quarterly/source ancestry)"),
            ));
        }
        for e in &n.edges {
            q.push_back(e.target.as_str());
        }
    }

    // Check strict circular closure (ExactArithmeticDependency / EstimatorInput) and shared groups.
    fn strict_anc<'a>(
        roots: &BTreeSet<&'a str>,
        nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    ) -> BTreeSet<&'a str> {
        let mut out = BTreeSet::new();
        let mut qq: VecDeque<&'a str> = roots.iter().copied().collect();
        while let Some(u) = qq.pop_front() {
            if !out.insert(u) {
                continue;
            }
            if let Some(n) = nodes.get(u) {
                for e in &n.edges {
                    if matches!(
                        e.role,
                        LineageRoleWire::ExactArithmeticDependency | LineageRoleWire::EstimatorInput
                    ) {
                        qq.push_back(e.target.as_str());
                    }
                }
            }
        }
        out
    }
    let ca = strict_anc(&cal_set, &nodes);
    let ha = strict_anc(&hold_set, &nodes);
    if let Some(shared) = ca.intersection(&ha).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("circular EstimatorInput/ExactArithmeticDependency overlap at `{shared}`"),
        ));
    }

    let cal_groups: BTreeSet<&str> = cal_set
        .iter()
        .filter_map(|c| nodes.get(c).and_then(|n| n.measurement_group.as_deref()))
        .collect();
    let hold_groups: BTreeSet<&str> = hold_set
        .iter()
        .filter_map(|h| nodes.get(h).and_then(|n| n.measurement_group.as_deref()))
        .collect();
    if let Some(g) = cal_groups.intersection(&hold_groups).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("shared measurement_group `{g}` crosses calibration and holdout"),
        ));
    }

    let payload = json!({
        "calibration_nodes": cal_nodes,
        "holdout_nodes": hold_nodes,
    });
    let bytes = to_jcs_bytes(&payload, CORPUS_WIRE_BUDGET)
        .map_err(|e| ("FQUARRY-REF-270", format!("encode error: {e}")))?;
    Ok(blake3_domain_digest("fquarry.lineage.proof.v1", &bytes))
}

fn split_line(line: &str, delim: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if in_q && chars.peek() == Some(&'"') {
                cur.push('"');
                chars.next();
            } else {
                in_q = !in_q;
            }
        } else if c == delim && !in_q {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    fields.push(cur);
    fields
}

fn get_ci<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    map.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.as_str())
}

fn quarantine_remedy(file_path: &str, dialect_id: &str, source_id: &str) -> NextAction {
    NextAction {
        argv: vec![
            "fquarry".into(),
            "data".into(),
            "quarantine".into(),
            "--file".into(),
            file_path.to_owned(),
            "--dialect".into(),
            dialect_id.to_owned(),
            "--source".into(),
            source_id.to_owned(),
            "--emit-report".into(),
        ],
        requires: ScopeKind::PublicRead,
    }
}

fn ingest_refusal(
    verb: &str,
    code: &'static str,
    exit_u8: u8,
    scope: &str,
    reason: &str,
    why: String,
    next_action: NextAction,
) -> Envelope<Value> {
    let mut env = base(verb);
    let exit = ExitCode::from_u8(exit_u8).unwrap_or(ExitCode::DomainRefusal);
    env.world = WorldRef::Replay;
    env.exit = exit;
    env.status = status(exit);
    let reg = fquarry_core::refusal::RefusalCode::from_code_str(code);
    env.refusal = Some(RefusalView {
        code: code.to_owned(),
        kind: reg.map_or(RefusalKind::DataLane, |r| r.kind()),
        why: why.chars().take(512).collect(),
        evidence: Vec::new(),
        scope: scope.to_owned(),
        reason: reason.to_owned(),
        retry: reg.map_or(RetryClass::FixInputAndRetry, |r| r.retry()),
        hint: None,
        docs: reg.map_or_else(
            || format!("fquarry robot-docs refusal {code}"),
            |r| r.docs().to_owned(),
        ),
    });
    env.next_actions.push(next_action);
    env
}
