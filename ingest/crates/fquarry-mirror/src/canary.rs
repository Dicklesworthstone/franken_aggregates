//! Body canary predicates (`ADR-DATA-02`, `G-DATA-MIRROR`) and format/schema checks.
//!
//! Every HTTP 200 payload must pass its roster-declared `health_body_canary` predicate and
//! dialect format check before admission. A failed canary produces
//! `MirrorOutcome::Unavailable { reason: MirrorFailure::SoftError }` and `FQUARRY-REF-255`
//! (exit 5), defeating HTTP 200 soft-error traps (FHWA `SERVER ERROR` HTML, E937; HIFLD
//! JSON `"status":404`, E769).

use crate::roster::RosterEntry;
use crate::types::{Digest, MirrorError, RefusalCode};
use serde::Serialize;
use serde::de::IgnoredAny;
use std::collections::BTreeSet;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Successful canary + schema evaluation receipts bound into `AdmittedSnapshot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanaryEvaluation {
    pub canary_receipt: Digest,
    pub schema_receipt: Digest,
    pub canary_detail: String,
    pub schema_detail: String,
}

#[derive(Serialize)]
struct CanaryReceiptPayload<'a> {
    schema: &'static str,
    source_id: &'a str,
    canary_id: &'a str,
    content_sha256: String,
    reference_utc: i64,
    verdict: &'static str,
    detail: &'a str,
}

#[derive(Serialize)]
struct SchemaReceiptPayload<'a> {
    schema: &'static str,
    source_id: &'a str,
    dialect_id: &'a str,
    content_sha256: String,
    verdict: &'static str,
    detail: &'a str,
}

/// Evaluate both the named `health_body_canary` predicate and the dialect format check on
/// raw payload bytes, returning deterministic receipt digests on pass or `FQUARRY-REF-255`
/// (exit 5) on soft failure.
pub fn evaluate_canary_and_schema(
    entry: &RosterEntry,
    bytes: &[u8],
    reference_utc: i64,
) -> Result<CanaryEvaluation, MirrorError> {
    let source_id = entry.source_id.as_str();
    let canary_id = entry.health_body_canary.as_str();
    let dialect_id = entry.dialect_id.as_str();
    if bytes.is_empty() {
        return Err(soft_error(
            source_id,
            canary_id,
            "empty HTTP 200 payload rejected",
        ));
    }

    let canary_detail = run_canary_predicate(source_id, canary_id, bytes, reference_utc)?;
    let schema_detail = run_dialect_schema_check(source_id, dialect_id, bytes)?;
    check_fewer_rows_than_asked_for(entry, bytes)?;

    let content_digest = Digest::sha256(bytes);
    let canary_json = serde_json::to_vec(&CanaryReceiptPayload {
        schema: "fquarry.canary_receipt.v1",
        source_id,
        canary_id,
        content_sha256: content_digest.to_hex(),
        reference_utc,
        verdict: "pass",
        detail: &canary_detail,
    })
    .map_err(|e| {
        soft_error(
            source_id,
            canary_id,
            &format!("serialize canary receipt: {e}"),
        )
    })?;

    let schema_json = serde_json::to_vec(&SchemaReceiptPayload {
        schema: "fquarry.schema_receipt.v1",
        source_id,
        dialect_id,
        content_sha256: content_digest.to_hex(),
        verdict: "pass",
        detail: &schema_detail,
    })
    .map_err(|e| {
        soft_error(
            source_id,
            canary_id,
            &format!("serialize schema receipt: {e}"),
        )
    })?;

    Ok(CanaryEvaluation {
        canary_receipt: Digest::sha256(&canary_json),
        schema_receipt: Digest::sha256(&schema_json),
        canary_detail,
        schema_detail,
    })
}

/// A Socrata portal cuts its answer at the `$limit` in the address without a word. With exactly that many rows nobody
/// can tell whether there are more, so the answer counts as cut.
fn check_fewer_rows_than_asked_for(entry: &RosterEntry, bytes: &[u8]) -> Result<(), MirrorError> {
    let query = entry.canonical_url.split_once('?').map(|(_, query)| query);
    let limit = query.and_then(|all| all.split('&').find_map(|part| part.strip_prefix("$limit=")));
    let Some(limit) = limit else {
        return Ok(());
    };
    let rows: Option<Vec<IgnoredAny>> = serde_json::from_slice(bytes).ok();
    let asked: Option<usize> = limit.parse().ok();
    if rows
        .zip(asked)
        .is_some_and(|(rows, asked)| rows.len() < asked)
    {
        return Ok(());
    }
    Err(soft_error(
        &entry.source_id,
        &entry.health_body_canary,
        "the answer is no list with fewer rows than the address asks for ($limit), so rows may be missing",
    ))
}

/// Run a single `health_body_canary` predicate.
pub fn run_canary_predicate(
    source_id: &str,
    canary_id: &str,
    bytes: &[u8],
    reference_utc: i64,
) -> Result<String, MirrorError> {
    match canary_id {
        "msha_mine_id_latin1_pipe" => check_msha_mine_id_latin1_pipe(source_id, bytes),
        "usgs_t2_43_numeric_states" => check_usgs_t2_43_numeric_states(source_id, bytes),
        "va_biff8_ole2" => check_va_biff8_ole2(source_id, bytes),
        "eia_diesel_fresh_14d" => check_eia_diesel_fresh_14d(source_id, bytes, reference_utc),
        "bls_ppi_active_series" => check_bls_series(source_id, canary_id, bytes, true),
        "bls_series_with_data" => check_bls_series(source_id, canary_id, bytes, false),
        "fhwa_html_no_server_error" => check_fhwa_html_no_server_error(source_id, bytes),
        "arcgis_json_no_status_404" => check_arcgis_json_no_status_404(source_id, bytes),
        "pdf_magic_nonempty" => check_pdf_magic(source_id, canary_id, bytes),
        "zip_nonempty" => check_zip_nonempty(source_id, canary_id, bytes),
        "xlsx_nonempty" => check_xlsx_nonempty(source_id, canary_id, bytes),
        "csv_nonempty" => check_csv_nonempty(source_id, canary_id, bytes),
        "json_nonempty_no_soft_error" => check_arcgis_json_no_status_404(source_id, bytes),
        "html_nonempty_no_soft_error" => check_fhwa_html_no_server_error(source_id, bytes),
        "text_nonempty" => check_text_nonempty(source_id, canary_id, bytes),
        "sec_edgar_valid" => check_sec_edgar_valid(source_id, bytes),
        other => Err(soft_error(
            source_id,
            canary_id,
            &format!("unregistered health_body_canary predicate '{other}'"),
        )),
    }
}

/// Basic structural schema verification matching the registered `dialect_id`.
pub fn run_dialect_schema_check(
    source_id: &str,
    dialect_id: &str,
    bytes: &[u8],
) -> Result<String, MirrorError> {
    let lower = dialect_id.to_ascii_lowercase();
    if lower.contains("xls_biff8") {
        check_va_biff8_ole2(source_id, bytes)?;
        return Ok("dialect=xls_biff8:ole2_biff8_ok".to_string());
    }
    if lower.contains("xlsx") {
        check_xlsx_nonempty(source_id, dialect_id, bytes)?;
        return Ok("dialect=xlsx:ooxml_zip_ok".to_string());
    }
    if lower.contains("pdf") {
        check_pdf_magic(source_id, dialect_id, bytes)?;
        return Ok("dialect=pdf:magic_ok".to_string());
    }
    if lower.contains("zip") {
        // Allow either ZIP or raw text/pipe if MSHA unzipped fixture in unit tests when explicitly txt
        if bytes.starts_with(b"PK\x03\x04") {
            check_zip_nonempty(source_id, dialect_id, bytes)?;
            return Ok("dialect=zip:archive_ok".to_string());
        }
        if lower.contains("msha") {
            check_msha_mine_id_latin1_pipe(source_id, bytes)?;
            return Ok("dialect=msha_pipe:raw_latin1_ok".to_string());
        }
        return Err(soft_error(
            source_id,
            dialect_id,
            "expected ZIP archive signature PK\\x03\\x04",
        ));
    }
    if lower.contains("json") || lower.contains("arcgis") {
        check_arcgis_json_no_status_404(source_id, bytes)?;
        return Ok("dialect=json:valid_json_ok".to_string());
    }
    if lower.contains("csv") {
        check_csv_nonempty(source_id, dialect_id, bytes)?;
        return Ok("dialect=csv:nonempty_ok".to_string());
    }
    check_text_nonempty(source_id, dialect_id, bytes)?;
    Ok(format!("dialect={dialect_id}:nonempty_ok"))
}

fn soft_error(source_id: &str, predicate: &str, reason: &str) -> MirrorError {
    MirrorError::new(
        RefusalCode::EndpointOrCanaryUnavailable,
        format!("body canary '{predicate}' failed for source '{source_id}': {reason}"),
    )
}

fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn contains_html_soft_error(text_lower: &str) -> Option<&'static str> {
    if text_lower.contains("server error") {
        return Some("HTML body contains 'SERVER ERROR' (E937)");
    }
    if text_lower.contains("<title>404")
        || text_lower.contains("404 not found")
        || text_lower.contains("page not found")
        || text_lower.contains("http error 404")
    {
        return Some("HTML body contains soft 404 error page");
    }
    if text_lower.contains("undeclared automated tool")
        || text_lower.contains("request rate threshold exceeded")
    {
        return Some("SEC EDGAR rate-limit or undeclared-agent block page");
    }
    None
}

/// MSHA canary (§38.8): Header `MINE_ID` present; latin-1 pipe-delimited (raw text or inside ZIP).
fn check_msha_mine_id_latin1_pipe(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    let payload: Vec<u8> = if bytes.starts_with(b"PK\x03\x04") {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| {
            soft_error(
                source_id,
                "msha_mine_id_latin1_pipe",
                &format!("bad zip: {e}"),
            )
        })?;
        if archive.is_empty() {
            return Err(soft_error(
                source_id,
                "msha_mine_id_latin1_pipe",
                "MSHA ZIP archive contains zero entries",
            ));
        }
        let mut chosen = None;
        for idx in 0..archive.len() {
            let mut entry = archive.by_index(idx).map_err(|e| {
                soft_error(
                    source_id,
                    "msha_mine_id_latin1_pipe",
                    &format!("zip entry error: {e}"),
                )
            })?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_ascii_lowercase();
            if name.ends_with(".txt") || name.ends_with(".csv") || chosen.is_none() {
                // Cap header + sample read to 2 MiB to bound memory.
                let mut buf = Vec::new();
                entry
                    .by_ref()
                    .take(2 * 1024 * 1024)
                    .read_to_end(&mut buf)
                    .map_err(|e| {
                        soft_error(
                            source_id,
                            "msha_mine_id_latin1_pipe",
                            &format!("zip read error: {e}"),
                        )
                    })?;
                chosen = Some(buf);
                if name.ends_with(".txt") {
                    break;
                }
            }
        }
        chosen.ok_or_else(|| {
            soft_error(
                source_id,
                "msha_mine_id_latin1_pipe",
                "MSHA ZIP archive had no readable file entry",
            )
        })?
    } else {
        bytes.to_vec()
    };

    // Decode as ISO-8859-1 (latin-1) so bytes 0x80..=0xFF in operator names never fail decoding.
    let decoded = decode_latin1(&payload);
    let lower_head = decoded
        .chars()
        .take(4096)
        .collect::<String>()
        .to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower_head) {
        return Err(soft_error(source_id, "msha_mine_id_latin1_pipe", msg));
    }

    let first_line = decoded
        .lines()
        .find(|l| !l.trim().is_empty())
        .ok_or_else(|| {
            soft_error(
                source_id,
                "msha_mine_id_latin1_pipe",
                "MSHA payload has no non-empty header line",
            )
        })?;

    if !first_line.contains('|') {
        return Err(soft_error(
            source_id,
            "msha_mine_id_latin1_pipe",
            "MSHA header is not pipe-delimited",
        ));
    }

    let cols: Vec<String> = first_line
        .split('|')
        .map(|c| {
            c.trim()
                .trim_matches('"')
                .trim_start_matches('\u{feff}')
                .to_string()
        })
        .collect();
    if cols.len() < 2 || !cols.iter().any(|c| c == "MINE_ID") {
        return Err(soft_error(
            source_id,
            "msha_mine_id_latin1_pipe",
            "MSHA header missing exact 'MINE_ID' column",
        ));
    }

    Ok(format!(
        "msha_latin1_pipe:cols={}:MINE_ID_present",
        cols.len()
    ))
}

const US_STATES: [&str; 51] = [
    "alabama",
    "alaska",
    "arizona",
    "arkansas",
    "california",
    "colorado",
    "connecticut",
    "delaware",
    "district of columbia",
    "florida",
    "georgia",
    "hawaii",
    "idaho",
    "illinois",
    "indiana",
    "iowa",
    "kansas",
    "kentucky",
    "louisiana",
    "maine",
    "maryland",
    "massachusetts",
    "michigan",
    "minnesota",
    "mississippi",
    "missouri",
    "montana",
    "nebraska",
    "nevada",
    "new hampshire",
    "new jersey",
    "new mexico",
    "new york",
    "north carolina",
    "north dakota",
    "ohio",
    "oklahoma",
    "oregon",
    "pennsylvania",
    "rhode island",
    "south carolina",
    "south dakota",
    "tennessee",
    "texas",
    "utah",
    "vermont",
    "virginia",
    "washington",
    "west virginia",
    "wisconsin",
    "wyoming",
];

/// USGS MIS Table 2 canary (§38.8): requires `>= 43` distinct U.S. states with numeric tonnage
/// values (suppressed `"W"`/`"--"` rows do NOT count as numeric). Accepts XLSX or delimited text.
fn check_usgs_t2_43_numeric_states(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    let rows: Vec<Vec<String>> = if bytes.starts_with(b"PK\x03\x04") {
        extract_xlsx_text_rows(source_id, bytes)?
    } else {
        let text = decode_latin1(bytes);
        let lower = text.to_ascii_lowercase();
        if let Some(msg) = contains_html_soft_error(&lower) {
            return Err(soft_error(source_id, "usgs_t2_43_numeric_states", msg));
        }
        text.lines()
            .map(|line| {
                if line.contains('\t') {
                    line.split('\t').map(|s| s.trim().to_string()).collect()
                } else {
                    split_csv_line(line)
                }
            })
            .collect()
    };

    let mut numeric_states = BTreeSet::new();
    for row in &rows {
        let mut matched_state: Option<&'static str> = None;
        let mut has_numeric_val = false;
        for cell in row {
            let clean = cell.trim().trim_matches('"');
            if clean.is_empty() {
                continue;
            }
            let lower = clean.to_ascii_lowercase();
            if matched_state.is_none()
                && let Some(&st) = US_STATES
                    .iter()
                    .find(|&&s| lower == s || lower.starts_with(&format!("{s} ")))
            {
                matched_state = Some(st);
                continue;
            }
            if is_usgs_numeric_cell(clean) {
                has_numeric_val = true;
            }
        }
        if let (Some(st), true) = (matched_state, has_numeric_val) {
            numeric_states.insert(st);
        }
    }

    if numeric_states.len() < 43 {
        return Err(soft_error(
            source_id,
            "usgs_t2_43_numeric_states",
            &format!(
                "USGS T2 canary found only {} numeric states (required >= 43)",
                numeric_states.len()
            ),
        ));
    }

    Ok(format!("usgs_t2_numeric_states={}", numeric_states.len()))
}

fn is_usgs_numeric_cell(cell: &str) -> bool {
    let trimmed = cell.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("w")
        || trimmed.eq_ignore_ascii_case("na")
        || trimmed == "--"
        || trimmed == "-"
    {
        return false;
    }
    let normalized: String = trimmed.chars().filter(|&c| c != ',').collect();
    // Reject bare 4-digit years like "2026" or "2025" if someone only put a header year,
    // wait — tonnage values in thousands of metric tons can be 1..=999_999 (incl. 2025),
    // so accept any finite non-negative numeric token parsed as f64.
    normalized
        .parse::<f64>()
        .map(|v| v.is_finite())
        .unwrap_or(false)
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// Minimal pure-Rust OOXML worksheet text extractor for XLSX canaries (no unsafe).
fn extract_xlsx_text_rows(source_id: &str, bytes: &[u8]) -> Result<Vec<Vec<String>>, MirrorError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| {
        soft_error(
            source_id,
            "usgs_t2_43_numeric_states",
            &format!("invalid xlsx zip: {e}"),
        )
    })?;

    let mut shared_strings: Vec<String> = Vec::new();
    if let Ok(ss) = archive.by_name("xl/sharedStrings.xml") {
        let mut xml = String::new();
        let _ = ss.take(4 * 1024 * 1024).read_to_string(&mut xml);
        let mut rest = xml.as_str();
        while let Some(si_start) = rest.find("<si") {
            let after_si = &rest[si_start..];
            let Some(si_end) = after_si.find("</si>") else {
                break;
            };
            let si_block = &after_si[..si_end];
            let mut joined = String::new();
            let mut t_rest = si_block;
            while let Some(t_idx) = t_rest.find("<t") {
                let after_t = &t_rest[t_idx..];
                let Some(gt) = after_t.find('>') else {
                    break;
                };
                let content = &after_t[gt + 1..];
                let Some(end_t) = content.find("</t>") else {
                    break;
                };
                joined.push_str(&content[..end_t]);
                t_rest = &content[end_t + 4..];
            }
            shared_strings.push(joined);
            rest = &after_si[si_end + 5..];
        }
    }

    let mut sheet_names = Vec::new();
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name().to_string();
            if name.starts_with("xl/worksheets/") && name.ends_with(".xml") {
                sheet_names.push(name);
            }
        }
    }
    if sheet_names.is_empty() {
        return Err(soft_error(
            source_id,
            "usgs_t2_43_numeric_states",
            "XLSX archive has no xl/worksheets/*.xml entries",
        ));
    }

    let mut all_rows = Vec::new();
    for name in sheet_names {
        let mut entry = archive.by_name(&name).map_err(|e| {
            soft_error(
                source_id,
                "usgs_t2_43_numeric_states",
                &format!("failed opening worksheet '{name}': {e}"),
            )
        })?;
        let mut xml = String::new();
        entry
            .by_ref()
            .take(8 * 1024 * 1024)
            .read_to_string(&mut xml)
            .map_err(|e| {
                soft_error(
                    source_id,
                    "usgs_t2_43_numeric_states",
                    &format!("failed reading worksheet '{name}': {e}"),
                )
            })?;

        let mut rest = xml.as_str();
        while let Some(r_start) = rest.find("<row") {
            let after_r = &rest[r_start..];
            let Some(r_end) = after_r.find("</row>") else {
                break;
            };
            let row_xml = &after_r[..r_end];
            let mut cells = Vec::new();
            let mut c_rest = row_xml;
            while let Some(c_start) = c_rest.find("<c ") {
                let after_c = &c_rest[c_start..];
                let Some(tag_end) = after_c.find('>') else {
                    break;
                };
                // Skip self-closing empty cell tags like `<c r="A1" s="1"/>`.
                if tag_end > 0 && after_c.as_bytes()[tag_end - 1] == b'/' {
                    c_rest = &after_c[tag_end + 1..];
                    continue;
                }
                let Some(c_end) = after_c.find("</c>") else {
                    break;
                };
                let cell_xml = &after_c[..c_end];
                let is_shared = cell_xml.contains("t=\"s\"");
                let is_inline = cell_xml.contains("t=\"inlineStr\"");
                if is_inline {
                    if let Some(t_start) = cell_xml.find("<t") {
                        let after_t = &cell_xml[t_start..];
                        if let Some(gt) = after_t.find('>') {
                            let inner = &after_t[gt + 1..];
                            if let Some(t_end) = inner.find("</t>") {
                                cells.push(inner[..t_end].to_string());
                            }
                        }
                    }
                } else if let Some(v_start) = cell_xml.find("<v>") {
                    let inner = &cell_xml[v_start + 3..];
                    if let Some(v_end) = inner.find("</v>") {
                        let raw_val = &inner[..v_end];
                        if is_shared {
                            if let Ok(idx) = raw_val.trim().parse::<usize>()
                                && let Some(s) = shared_strings.get(idx)
                            {
                                cells.push(s.clone());
                            }
                        } else {
                            cells.push(raw_val.to_string());
                        }
                    }
                }
                c_rest = &after_c[c_end + 4..];
            }
            if !cells.is_empty() {
                all_rows.push(cells);
            }
            rest = &after_r[r_end + 6..];
        }
    }

    Ok(all_rows)
}

/// Pure safe Rust OLE2 Compound File Binary Format + BIFF8 `.xls` parser (`va_biff8_ole2`).
///
/// Verifies:
/// 1. OLE2 magic signature `D0 CF 11 E0 A1 B1 1A E1` and little-endian byte order `0xFFFE`.
/// 2. Valid sector geometry, FAT table, and acyclic directory sector chain.
/// 3. Presence of a `Workbook` (or `Book`) stream directory entry.
/// 4. Inside the stream, valid BIFF8 `BOF` (`0x0809`, version `0x0600`) and framed records
///    terminating in `EOF` (`0x000A`).
pub fn check_va_biff8_ole2(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    const OLE2_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
    const FREESECT: u32 = 0xFFFF_FFFF;

    if bytes.len() < 512 || bytes[..8] != OLE2_MAGIC {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "missing OLE2 Compound File Binary Format magic header",
        ));
    }
    let byte_order = read_u16_le(bytes, 28);
    if byte_order != 0xFFFE {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            &format!("unexpected OLE2 byte order 0x{byte_order:04X}"),
        ));
    }

    let sector_shift = read_u16_le(bytes, 30);
    let sector_size: usize = match sector_shift {
        9 => 512,
        12 => 4096,
        other => {
            return Err(soft_error(
                source_id,
                "va_biff8_ole2",
                &format!("unsupported OLE2 sector shift {other}"),
            ));
        }
    };
    let mini_sector_shift = read_u16_le(bytes, 32);
    let mini_sector_size: usize = match mini_sector_shift {
        6 => 64,
        other => {
            return Err(soft_error(
                source_id,
                "va_biff8_ole2",
                &format!("unsupported OLE2 mini-sector shift {other}"),
            ));
        }
    };
    let first_dir_sector = read_u32_le(bytes, 48);
    let mini_stream_cutoff = read_u32_le(bytes, 56) as usize;
    let first_mini_fat_sector = read_u32_le(bytes, 60);

    if bytes.len() < sector_size {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "OLE2 file truncated before end of header sector",
        ));
    }

    let sector_slice = |sec: u32| -> Result<&[u8], MirrorError> {
        let offset = (sec as usize)
            .checked_add(1)
            .and_then(|n| n.checked_mul(sector_size))
            .ok_or_else(|| soft_error(source_id, "va_biff8_ole2", "OLE2 sector offset overflow"))?;
        let end = offset
            .checked_add(sector_size)
            .ok_or_else(|| soft_error(source_id, "va_biff8_ole2", "OLE2 sector end overflow"))?;
        if end > bytes.len() {
            return Err(soft_error(
                source_id,
                "va_biff8_ole2",
                &format!("OLE2 sector {sec} out of bounds (len={})", bytes.len()),
            ));
        }
        Ok(&bytes[offset..end])
    };

    // Build FAT table from the 109 DIFAT header slots (offsets 76..512).
    let mut fat: Vec<u32> = Vec::new();
    for slot in 0..109 {
        let fat_sec = read_u32_le(bytes, 76 + slot * 4);
        if fat_sec == FREESECT || fat_sec == ENDOFCHAIN {
            continue;
        }
        let sec_bytes = sector_slice(fat_sec)?;
        let (chunks, _rem) = sec_bytes.as_chunks::<4>();
        for &chunk in chunks {
            fat.push(u32::from_le_bytes(chunk));
        }
    }
    if fat.is_empty() {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "OLE2 file contains an empty FAT",
        ));
    }

    let read_fat_chain = |start: u32, max_len: Option<usize>| -> Result<Vec<u8>, MirrorError> {
        let mut out = Vec::new();
        let mut visited = BTreeSet::new();
        let mut cur = start;
        let max_steps = fat.len().min(65_536);
        while cur != ENDOFCHAIN && cur != FREESECT {
            if !visited.insert(cur) || visited.len() > max_steps {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    "OLE2 FAT chain cycle or runaway length detected",
                ));
            }
            out.extend_from_slice(sector_slice(cur)?);
            if let Some(limit) = max_len
                && out.len() >= limit
            {
                out.truncate(limit);
                return Ok(out);
            }
            cur = *fat.get(cur as usize).ok_or_else(|| {
                soft_error(
                    source_id,
                    "va_biff8_ole2",
                    &format!("OLE2 FAT index {cur} out of bounds"),
                )
            })?;
        }
        if let Some(limit) = max_len {
            if out.len() < limit {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    "OLE2 stream truncated before declared byte length",
                ));
            }
            out.truncate(limit);
        }
        Ok(out)
    };

    let dir_bytes = read_fat_chain(first_dir_sector, None)?;
    if dir_bytes.len() < 128 {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "OLE2 directory stream smaller than one 128-byte entry",
        ));
    }

    let mut root_stream_start: Option<u32> = None;
    let mut root_stream_size: usize = 0;
    let mut workbook_entry: Option<(u32, usize)> = None;

    let (dir_entries, _rem) = dir_bytes.as_chunks::<128>();
    for entry in dir_entries {
        let name_len = read_u16_le(entry, 64) as usize;
        let obj_type = entry[66];
        if obj_type == 0 || !(2..=64).contains(&name_len) {
            continue;
        }
        let (utf16_chunks, _utf16_rem) = entry[..name_len - 2].as_chunks::<2>();
        let utf16_units: Vec<u16> = utf16_chunks
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        let name = String::from_utf16_lossy(&utf16_units);
        let start_sec = read_u32_le(entry, 116);
        let size_low = read_u32_le(entry, 120) as usize;

        if obj_type == 5 {
            root_stream_start = Some(start_sec);
            root_stream_size = size_low;
        } else if obj_type == 2
            && (name.eq_ignore_ascii_case("Workbook") || name.eq_ignore_ascii_case("Book"))
        {
            workbook_entry = Some((start_sec, size_low));
        }
    }

    let (wb_start, wb_size) = workbook_entry.ok_or_else(|| {
        soft_error(
            source_id,
            "va_biff8_ole2",
            "OLE2 directory missing 'Workbook' or 'Book' stream",
        )
    })?;
    if wb_size < 12 {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "OLE2 Workbook stream too small for BIFF8 BOF+EOF",
        ));
    }

    let workbook_bytes = if wb_size < mini_stream_cutoff
        && first_mini_fat_sector != ENDOFCHAIN
        && first_mini_fat_sector != FREESECT
    {
        let root_start = root_stream_start.ok_or_else(|| {
            soft_error(
                source_id,
                "va_biff8_ole2",
                "OLE2 mini-stream Workbook missing Root Entry container",
            )
        })?;
        let mini_container = read_fat_chain(root_start, Some(root_stream_size))?;
        let mini_fat_bytes = read_fat_chain(first_mini_fat_sector, None)?;
        let (mini_chunks, _mini_rem) = mini_fat_bytes.as_chunks::<4>();
        let mini_fat: Vec<u32> = mini_chunks.iter().map(|&c| u32::from_le_bytes(c)).collect();

        let mut out = Vec::with_capacity(wb_size);
        let mut visited = BTreeSet::new();
        let mut cur = wb_start;
        while cur != ENDOFCHAIN && cur != FREESECT && out.len() < wb_size {
            if !visited.insert(cur) {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    "OLE2 mini-FAT cycle detected",
                ));
            }
            let off = (cur as usize)
                .checked_mul(mini_sector_size)
                .ok_or_else(|| soft_error(source_id, "va_biff8_ole2", "mini-sector overflow"))?;
            let end = off.checked_add(mini_sector_size).ok_or_else(|| {
                soft_error(source_id, "va_biff8_ole2", "mini-sector end overflow")
            })?;
            if end > mini_container.len() {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    "OLE2 mini-sector out of Root Entry bounds",
                ));
            }
            out.extend_from_slice(&mini_container[off..end]);
            cur = *mini_fat.get(cur as usize).unwrap_or(&ENDOFCHAIN);
        }
        if out.len() < wb_size {
            return Err(soft_error(
                source_id,
                "va_biff8_ole2",
                "OLE2 mini-stream Workbook truncated",
            ));
        }
        out.truncate(wb_size);
        out
    } else {
        read_fat_chain(wb_start, Some(wb_size))?
    };

    // Parse BIFF8 record framing in Workbook stream.
    let mut pos = 0usize;
    let mut record_count = 0usize;
    let mut saw_biff8_bof = false;
    let mut saw_eof = false;
    while pos + 4 <= workbook_bytes.len() {
        let opcode = read_u16_le(&workbook_bytes, pos);
        let rec_len = read_u16_le(&workbook_bytes, pos + 2) as usize;
        pos += 4;
        if pos + rec_len > workbook_bytes.len() {
            return Err(soft_error(
                source_id,
                "va_biff8_ole2",
                &format!("BIFF8 record 0x{opcode:04X} extends past Workbook stream end"),
            ));
        }
        let payload = &workbook_bytes[pos..pos + rec_len];
        if record_count == 0 {
            if opcode != 0x0809 || rec_len < 4 {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    &format!(
                        "first Workbook record is 0x{opcode:04X}, expected BIFF8 BOF (0x0809)"
                    ),
                ));
            }
            let biff_version = read_u16_le(payload, 0);
            if biff_version != 0x0600 {
                return Err(soft_error(
                    source_id,
                    "va_biff8_ole2",
                    &format!("expected BIFF8 version 0x0600, found 0x{biff_version:04X}"),
                ));
            }
            saw_biff8_bof = true;
        }
        record_count += 1;
        pos += rec_len;
        if opcode == 0x000A {
            saw_eof = true;
            break;
        }
    }

    if !saw_biff8_bof || !saw_eof {
        return Err(soft_error(
            source_id,
            "va_biff8_ole2",
            "Workbook stream missing complete BIFF8 BOF..EOF framing",
        ));
    }

    Ok(format!(
        "va_biff8_ole2:records={record_count}:bytes={wb_size}"
    ))
}

fn read_u16_le(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

/// EIA diesel freshness canary (§38.8): the page must name the day its diesel prices were released, and that day must
/// be less than 14 days before `reference_utc`.
fn check_eia_diesel_fresh_14d(
    source_id: &str,
    bytes: &[u8],
    reference_utc: i64,
) -> Result<String, MirrorError> {
    let text = decode_latin1(bytes);
    let lower = text.to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower) {
        return Err(soft_error(source_id, "eia_diesel_fresh_14d", msg));
    }

    let release_day = diesel_release_day(&text, &lower).ok_or_else(|| {
        soft_error(
            source_id,
            "eia_diesel_fresh_14d",
            "no parseable release date found in EIA diesel payload",
        )
    })?;
    let ref_day = reference_utc.div_euclid(86_400);
    let age_days = ref_day - release_day;
    if age_days < -1 {
        return Err(soft_error(
            source_id,
            "eia_diesel_fresh_14d",
            &format!("EIA diesel date is implausibly in the future (age_days={age_days})"),
        ));
    }
    if age_days >= 14 {
        return Err(soft_error(
            source_id,
            "eia_diesel_fresh_14d",
            &format!("EIA diesel payload is stale: age_days={age_days} (must be < 14 d)"),
        ));
    }
    Ok(format!("eia_diesel_fresh:age_days={age_days}"))
}

/// The day behind the label `Release Date`. The page has four of them: `Gasoline Release Date`, `Diesel Fuel Release
/// Date`, and `Next Release Date` below each. The next release lies up to a week ahead and says nothing about the
/// prices on the page, and other dates on it belong to other reports. `lower` is `text` in lower case.
fn diesel_release_day(text: &str, lower: &str) -> Option<i64> {
    const LABEL: &str = "release date";
    let labels = lower.match_indices(LABEL).filter_map(|(at, _)| {
        let before = lower[..at].trim_end();
        if before.ends_with("next") || before.ends_with("gasoline") {
            return None;
        }
        // The date stands behind the label, or in an element of its own after it.
        let pieces = text[at + LABEL.len()..].split('<').take(3);
        let date: String = pieces
            .map(|piece| piece.split_once('>').map_or(piece, |(_, words)| words))
            .collect();
        extract_latest_date_day_ordinal(&date)
    });
    labels.max()
}

/// Extract the maximum valid calendar date (as days since 1970-01-01) from `YYYY-MM-DD`,
/// `MM/DD/YYYY`, or `Month DD, YYYY` occurrences in `text`.
fn extract_latest_date_day_ordinal(text: &str) -> Option<i64> {
    let mut best: Option<i64> = None;
    let mut consider = |y: i32, m: u32, d: u32| {
        if let Some(ord) = days_from_civil_checked(y, m, d) {
            best = Some(best.map_or(ord, |cur| cur.max(ord)));
        }
    };

    let bytes = text.as_bytes();
    let n = bytes.len();

    // Scan YYYY-MM-DD and MM/DD/YYYY safely (require all 10 bytes ASCII so UTF-8 slicing cannot panic).
    for i in 0..n {
        if i + 10 <= n && bytes[i..i + 10].iter().all(|b| b.is_ascii()) {
            let slice = &bytes[i..i + 10];
            if slice[0..4].iter().all(u8::is_ascii_digit)
                && slice[4] == b'-'
                && slice[5..7].iter().all(u8::is_ascii_digit)
                && slice[7] == b'-'
                && slice[8..10].iter().all(u8::is_ascii_digit)
            {
                if let (Ok(y), Ok(m), Ok(d)) = (
                    text[i..i + 4].parse::<i32>(),
                    text[i + 5..i + 7].parse::<u32>(),
                    text[i + 8..i + 10].parse::<u32>(),
                ) {
                    consider(y, m, d);
                }
            } else if slice[0..2].iter().all(u8::is_ascii_digit)
                && slice[2] == b'/'
                && slice[3..5].iter().all(u8::is_ascii_digit)
                && slice[5] == b'/'
                && slice[6..10].iter().all(u8::is_ascii_digit)
                && let (Ok(m), Ok(d), Ok(y)) = (
                    text[i..i + 2].parse::<u32>(),
                    text[i + 3..i + 5].parse::<u32>(),
                    text[i + 6..i + 10].parse::<i32>(),
                )
            {
                consider(y, m, d);
            }
        }
    }

    // Scan "Nov 23, 2026" / "November 23, 2026"
    let tokens: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    for win in tokens.windows(3) {
        if let Some(m) = parse_month_name(win[0])
            && let (Ok(d), Ok(y)) = (win[1].parse::<u32>(), win[2].parse::<i32>())
        {
            consider(y, m, d);
        }
    }

    best
}

fn parse_month_name(tok: &str) -> Option<u32> {
    match tok.to_ascii_lowercase().as_str() {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "sept" | "september" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => None,
    }
}

/// Howard Hinnant civil-to-days algorithm (returns days since 1970-01-01) with calendar validation.
fn days_from_civil_checked(y: i32, m: u32, d: u32) -> Option<i64> {
    if !(1970..=2100).contains(&y) || !(1..=12).contains(&m) || d == 0 {
        return None;
    }
    let is_leap = (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    let max_d = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if d > max_d {
        return None;
    }
    let y_adj = i64::from(y) - if m <= 2 { 1 } else { 0 };
    let era = y_adj.div_euclid(400);
    let yoe = (y_adj - era * 400) as u64;
    let m64 = u64::from(m);
    let d64 = u64::from(d);
    let doy = (153 * (if m64 > 2 { m64 - 3 } else { m64 + 9 }) + 2) / 5 + d64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe as i64 - 719_468)
}

/// Discontinued BLS PPI IDs (App. E.5, E823): Oct 2025 discontinued series MUST be rejected.
const DISCONTINUED_BLS_PPI_LONGS: [&str; 4] = ["212311", "212313", "212319", "132101213"];

/// A BLS API answer (E822–E825): the request succeeded, and every series it lists has an id and at least one data
/// point. For a series it does not know, the service answers with status 200 and an empty list. With `reject_retired`,
/// a discontinued PPI series is refused too.
fn check_bls_series(
    source_id: &str,
    canary_id: &str,
    bytes: &[u8],
    reject_retired: bool,
) -> Result<String, MirrorError> {
    let refuse = |detail: &str| soft_error(source_id, canary_id, detail);
    let answer: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|error| refuse(&format!("the answer is not JSON: {error}")))?;
    let status = answer["status"].as_str().unwrap_or("absent");
    if status != "REQUEST_SUCCEEDED" {
        return Err(refuse(&format!("BLS API status '{status}'")));
    }
    let series = answer["Results"]["series"]
        .as_array()
        .filter(|series| !series.is_empty())
        .ok_or_else(|| refuse("the answer lists no series"))?;
    let mut points = 0;
    for item in series {
        let id = item["seriesID"].as_str().unwrap_or_default();
        if let Some(bad) = find_discontinued_ppi_id(id).filter(|_| reject_retired) {
            return Err(refuse(&format!(
                "discontinued BLS PPI series '{id}' matched banned id '{bad}' (E823)"
            )));
        }
        let data = item["data"].as_array().map_or(0, Vec::len);
        if id.is_empty() || data == 0 {
            return Err(refuse(&format!("series '{id}' has no data")));
        }
        points += data;
    }
    Ok(format!(
        "bls_series:series_count={},data_points={points}",
        series.len()
    ))
}

/// Detect discontinued BLS PPI series IDs without falsely rejecting active `PCU212312` or `PCU212321`.
fn find_discontinued_ppi_id(series_token: &str) -> Option<&'static str> {
    let upper = series_token.trim().to_ascii_uppercase();
    for &bad in &DISCONTINUED_BLS_PPI_LONGS {
        if upper.contains(bad) {
            return Some(bad);
        }
    }
    // Check 5-digit industry group `21231` (discontinued) without matching 6-digit active `212312`.
    let stripped = upper
        .strip_prefix("PCU")
        .or_else(|| upper.strip_prefix("WPU"))
        .unwrap_or(&upper);
    if stripped == "21231"
        || stripped.starts_with("21231-")
        || stripped.starts_with("2123121231")
        || stripped == "21231--"
    {
        return Some("21231");
    }
    None
}

/// FHWA / HTML soft-error canary (defeats E937 HTTP 200 `SERVER ERROR` HTML).
fn check_fhwa_html_no_server_error(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    let text = decode_latin1(bytes);
    let lower = text.to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower) {
        return Err(soft_error(source_id, "fhwa_html_no_server_error", msg));
    }
    if text.trim().is_empty() {
        return Err(soft_error(
            source_id,
            "fhwa_html_no_server_error",
            "the page is blank",
        ));
    }
    Ok(format!("html_ok:bytes={}", bytes.len()))
}

/// ArcGIS / HIFLD JSON soft-error canary (defeats E769 HTTP 200 JSON `"status":404`).
fn check_arcgis_json_no_status_404(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    let text = std::str::from_utf8(bytes).map_err(|e| {
        soft_error(
            source_id,
            "arcgis_json_no_status_404",
            &format!("expected UTF-8 JSON payload: {e}"),
        )
    })?;
    let val: serde_json::Value = serde_json::from_str(text).map_err(|e| {
        soft_error(
            source_id,
            "arcgis_json_no_status_404",
            &format!("invalid JSON body (possible HTML error page): {e}"),
        )
    })?;

    if let Some(obj) = val.as_object() {
        if let Some(status) = obj.get("status") {
            let is_soft_404 = status.as_u64() == Some(404)
                || status.as_str().map(|s| s.trim() == "404").unwrap_or(false)
                || status
                    .as_str()
                    .map(|s| s.eq_ignore_ascii_case("error"))
                    .unwrap_or(false);
            if is_soft_404 {
                return Err(soft_error(
                    source_id,
                    "arcgis_json_no_status_404",
                    "JSON soft error: top-level status indicates 404/error (E769)",
                ));
            }
        }
        if let Some(err) = obj.get("error")
            && !err.is_null()
            && err.as_bool() != Some(false)
        {
            return Err(soft_error(
                source_id,
                "arcgis_json_no_status_404",
                &format!("JSON soft error: payload returned error object ({err})"),
            ));
        }
        // A map server cuts at its own limit of rows and still answers with status 200.
        if let Some(cut) = obj.get("exceededTransferLimit")
            && cut.as_bool() != Some(false)
        {
            return Err(soft_error(
                source_id,
                "arcgis_json_no_status_404",
                "the map server left out rows beyond its limit (exceededTransferLimit)",
            ));
        }
    }
    let rows = val.get("features").unwrap_or(&val).as_array();
    if rows.is_some_and(Vec::is_empty) {
        return Err(soft_error(
            source_id,
            "arcgis_json_no_status_404",
            "the answer has no rows",
        ));
    }

    Ok(format!("json_ok:bytes={}", bytes.len()))
}

fn check_pdf_magic(source_id: &str, predicate: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    if bytes.len() < 8 || !bytes.starts_with(b"%PDF-") {
        return Err(soft_error(
            source_id,
            predicate,
            "payload missing '%PDF-' magic header",
        ));
    }
    Ok(format!("pdf_magic_ok:bytes={}", bytes.len()))
}

fn check_zip_nonempty(
    source_id: &str,
    predicate: &str,
    bytes: &[u8],
) -> Result<String, MirrorError> {
    let archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| soft_error(source_id, predicate, &format!("invalid ZIP archive: {e}")))?;
    if archive.is_empty() {
        return Err(soft_error(source_id, predicate, "ZIP archive is empty"));
    }
    Ok(format!("zip_ok:entries={}", archive.len()))
}

fn check_xlsx_nonempty(
    source_id: &str,
    predicate: &str,
    bytes: &[u8],
) -> Result<String, MirrorError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|e| soft_error(source_id, predicate, &format!("invalid XLSX ZIP: {e}")))?;
    if archive.by_name("xl/workbook.xml").is_err() {
        return Err(soft_error(
            source_id,
            predicate,
            "XLSX archive missing xl/workbook.xml",
        ));
    }
    let mut sheet_count = 0usize;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i)
            && entry.name().starts_with("xl/worksheets/")
            && entry.name().ends_with(".xml")
        {
            sheet_count += 1;
        }
    }
    if sheet_count == 0 {
        return Err(soft_error(
            source_id,
            predicate,
            "XLSX archive contains no worksheets",
        ));
    }
    Ok(format!("xlsx_ok:sheets={sheet_count}"))
}

fn check_csv_nonempty(
    source_id: &str,
    predicate: &str,
    bytes: &[u8],
) -> Result<String, MirrorError> {
    let text = decode_latin1(bytes);
    let lower = text.to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower) {
        return Err(soft_error(source_id, predicate, msg));
    }
    if lower.trim_start().starts_with("<!doctype html") || lower.trim_start().starts_with("<html") {
        return Err(soft_error(
            source_id,
            predicate,
            "received HTML document where CSV was expected",
        ));
    }
    let line_count = text.lines().filter(|l| !l.trim().is_empty()).count();
    if line_count == 0 {
        return Err(soft_error(
            source_id,
            predicate,
            "CSV payload has zero lines",
        ));
    }
    Ok(format!("csv_ok:lines={line_count}"))
}

fn check_text_nonempty(
    source_id: &str,
    predicate: &str,
    bytes: &[u8],
) -> Result<String, MirrorError> {
    let text = decode_latin1(bytes);
    let lower = text.to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower) {
        return Err(soft_error(source_id, predicate, msg));
    }
    if text.trim().is_empty() {
        return Err(soft_error(
            source_id,
            predicate,
            "text payload is whitespace-only",
        ));
    }
    Ok(format!("text_ok:bytes={}", bytes.len()))
}

fn check_sec_edgar_valid(source_id: &str, bytes: &[u8]) -> Result<String, MirrorError> {
    if bytes.starts_with(b"PK\x03\x04") {
        return check_zip_nonempty(source_id, "sec_edgar_valid", bytes);
    }
    let text = decode_latin1(bytes);
    let lower = text.to_ascii_lowercase();
    if let Some(msg) = contains_html_soft_error(&lower) {
        return Err(soft_error(source_id, "sec_edgar_valid", msg));
    }
    if text.trim_start().starts_with('{') || text.trim_start().starts_with('[') {
        return check_arcgis_json_no_status_404(source_id, bytes);
    }
    Ok(format!("sec_edgar_ok:bytes={}", bytes.len()))
}
