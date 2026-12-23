//! INT-SLICE-001: a captured file, its licence, its accepted rows under a cut, a typed claim and a stored
//! receipt (BD-054, BD-019.07).
//!
//! The file is the USGS report on crushed stone in one quarter, as `fquarry-ingest adopt` took it over from the
//! mirror. The slice runs on such a capture only. If it is not named, is missing or has changed, the slice
//! refuses, and nothing stands in for it. The invented file below exists for the negative controls and is
//! refused as well.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use fquarry_core::data_contract::guards::{ExportMode, LicenceCheckRequest, evaluate_g_data_lic};
use fquarry_core::data_contract::rights::{
    BanReason, DataContractError, LicenceSet, LicenceTier, SourceGrantRef,
};
use fquarry_core::data_contract::sources::decode_sources_registry_strict;
use fquarry_core::data_contract::table_claim::{TableClaim, TableClaimRequest, table_claims};
use fquarry_core::ids::{EvidenceCutId, IdError, PublicCutRef, SiteCalendarId, WorldRef};
use fquarry_core::time::{AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields};
use fquarry_ledger::CasError;
use fquarry_ledger::adopted::{AdoptedError, AdoptedFile};
use fquarry_ledger::cas::{CasStore, ExchangeExpectation, StoreLimits};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::pdf_table::{
    PdfColumn, PdfColumnCount, PdfContent, PdfExtractorIdentity, PdfMarginEvidence,
    PdfMarginReport, PdfTableProvenance, PdfTableSelection,
};
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerSummary,
};
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, ADOPTION_BUDGET, ADOPTION_SCHEMA, AcceptedColumn, AcceptedRow,
    AcceptedRowsHeader, AcceptedRowsReader, AcceptedRowsWriter, AdoptionRecord, CellValue,
    Untrusted,
};
use fquarry_wire::corpus::{ArtifactOriginWire, QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use serde::Serialize;
use serde_json::json;

use super::{SliceError, SliceRefusal};
use crate::canonical::to_canonical_json_bytes;

const SOURCE: &str = "usgs.mis_conagg";
/// Crushed stone that producers in Texas sold or used in one quarter. The USGS prints it in thousands of metric
/// tons and calls it an estimate.
const CLAIM: &str = "usgs.mis_conagg.crushed_stone.sold_or_used";
const SUPPORT: &str = "TX";
const PERIOD: &str = "2026-Q2";
const SOURCES_TOML: &str = include_str!("../../../../registries/sources.toml");
const DAY_NANOS: i128 = 86_400_000_000_000;

const ARTIFACT_CLASS: &str = "slice001_public_claim_record";
const PURPOSE: &str = "int-slice-001-public-monitor";
const RECIPIENT: &str = "public-replay";

/// One captured file in a store that `fquarry-ingest adopt` wrote, named by its mirror receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturedRecord {
    pub store: PathBuf,
    pub receipt: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Slice001Result {
    /// Names the source, its licence, its capture time and the digests of the file, terms and rows.
    pub claim: TableClaim,
    pub evidence_cut_id: String,
    pub receipt_cas_digest: WireDigest,
}

/// The links that are done and the one at work.
struct Progress {
    done: Vec<String>,
    link: &'static str,
}

impl Progress {
    fn next(&mut self, link: &'static str) {
        self.done
            .push(std::mem::replace(&mut self.link, link).to_owned());
    }

    fn refuse(&self, code: &str, exit_code: u8, why: impl Into<String>) -> SliceError {
        SliceRefusal::new(code, exit_code, self.link, self.done.clone(), why)
    }

    fn store(&self, e: AdoptedError) -> SliceError {
        self.refuse(e.code(), e.exit_code(), e.to_string())
    }

    fn contract(&self, e: DataContractError) -> SliceError {
        self.refuse(&e.code, e.exit_code, &*e.message)
    }

    fn name(&self, e: IdError) -> SliceError {
        self.refuse("FQUARRY-REF-267", 8, e.to_string())
    }

    fn cas(&self, e: CasError) -> SliceError {
        self.refuse(e.code(), e.exit_code(), e.to_string())
    }
}

pub fn run_int_slice_001(
    captured: Option<&CapturedRecord>,
) -> Result<(Slice001Result, Vec<String>), SliceError> {
    slice_001(captured, None)
}

/// `licence` takes the place of the registered one in a negative control.
fn slice_001(
    captured: Option<&CapturedRecord>,
    licence: Option<LicenceTier>,
) -> Result<(Slice001Result, Vec<String>), SliceError> {
    let mut at = Progress {
        done: Vec::new(),
        link: "mirror-cas-store",
    };
    let captured = captured.ok_or_else(|| {
        let why = "no captured record was named (`--store DIR --receipt SHA256`); nothing stands in for it";
        at.refuse("FQUARRY-REF-267", 8, why)
    })?;
    let file =
        AdoptedFile::open(&captured.store, SOURCE, &captured.receipt).map_err(|e| at.store(e))?;
    let content = file.content().map_err(|e| at.store(e))?;
    file.terms().map_err(|e| at.store(e))?;
    let record = file.record();

    at.next("data-contract-licence");
    let (registry, _) = decode_sources_registry_strict(SOURCES_TOML).map_err(|e| at.contract(e))?;
    let source = registry
        .sources
        .into_iter()
        .find(|source| source.source_id == SOURCE)
        .ok_or_else(|| at.refuse("FQUARRY-REF-534", 8, "the slice's source is not registered"))?;
    let cut_name = format!("cut:{SOURCE}:{}", record.vintage_tag);
    let grant = SourceGrantRef {
        grant_id: format!("grant:{SOURCE}:terms-as-captured"),
        source_id: SOURCE.to_owned(),
        cut_id: EvidenceCutId::new(&cut_name).map_err(|e| at.name(e))?,
        artifact_class: ARTIFACT_CLASS.to_owned(),
        purpose: PURPOSE.to_owned(),
        recipient: RECIPIENT.to_owned(),
        valid_start_ns: record.retrieved_at,
        valid_end_ns: PosixNanos(record.retrieved_at.0.saturating_add(DAY_NANOS)),
        terms_sha256: record.terms_sha256.as_str().to_owned(),
    };
    let tier = licence.as_ref().unwrap_or(&source.licence);
    let licences = LicenceSet::try_from_source(SOURCE, tier, &source.terms_url, vec![grant], None)
        .map_err(|e| at.contract(e))?;
    evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "mvc-0",
        source_ids: &[SOURCE.to_owned()],
        licence_set: &licences,
        export_mode: ExportMode::RawOrExpressive,
        artifact_class: ARTIFACT_CLASS,
        purpose: PURPOSE,
        recipient: RECIPIENT,
        access_time: record.retrieved_at,
        notice_bundle: None,
        verbatim_bytes: content.len(),
        max_t3_verbatim_bytes: 0,
        required_record_licences: &[],
    })
    .map_err(|e| at.contract(e))?;

    at.next("dialect-parse-and-cut");
    if record.origin != ArtifactOriginWire::RealPublicCapture {
        let why =
            "the record is not a capture from its publisher, and a Reality cut admits nothing else";
        return Err(at.refuse("FQUARRY-REF-259", 8, why));
    }
    let rows = file.rows().map_err(|e| at.store(e))?;
    let rows = AcceptedRowsReader::open(&rows, &record.rows_sha256).map_err(|_| {
        let why = "the stored rows do not have the digest that was recorded";
        at.refuse("FQUARRY-REF-267", 8, why)
    })?;
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: WorldRef::Reality(PublicCutRef::new(&cut_name).map_err(|e| at.name(e))?),
        valid_at: record.retrieved_at,
        // The mirror's own clock proves neither when the file first appeared nor that nothing is missing.
        known_at: AvailabilityBound::Unknown,
        completeness: CutCompleteness::Unknown,
        recorded_head: record.receipt_sha256.clone(),
        calendar: SiteCalendarId::new("cal:utc").map_err(|e| at.name(e))?,
        source_cut: record.request.content_sha256.clone(),
    })
    .map_err(|e| at.refuse(e.code(), e.exit_code(), e.to_string()))?;

    at.next("typed-claim");
    let request = TableClaimRequest {
        claim: CLAIM.to_owned(),
        support: SUPPORT.to_owned(),
        period: Some(PERIOD.to_owned()),
    };
    let claim = table_claims(&source, record, rows, &[request])
        .map_err(|e| at.refuse(e.code(), e.exit_code(), e.to_string()))?
        .pop()
        .expect("one request has one claim");

    at.next("cas-receipt");
    let receipt = to_canonical_json_bytes(&json!({
        "schema": "fquarry.slice001.claim_receipt.v2",
        "claim": claim,
        "evidence_cut_id": cut.id().as_str(),
    }))
    .map_err(|e| at.refuse("FQUARRY-REF-491", 8, e))?;
    let folder = tempfile::tempdir()
        .map_err(|e| at.refuse("FQUARRY-REF-235", 5, format!("no temporary folder: {e}")))?;
    let cas =
        CasStore::open(folder.path().join("cas"), StoreLimits::default()).map_err(|e| at.cas(e))?;
    let expected = ExchangeExpectation::new(
        "slice001.claim_receipt.v2",
        cut.id(),
        ExpectedParent::Head(record.request.content_sha256.clone()),
        "xtask-slices-bd054",
        "public-t1-claim",
        BodyEncoding::CanonicalJson,
    )
    .map_err(|e| at.cas(e))?;
    let manifest = expected.manifest_for(&receipt).map_err(|e| at.cas(e))?;
    let stored = cas
        .put_exchange(&receipt, &manifest, &expected)
        .map_err(|e| at.cas(e))?;
    let read_back = cas
        .get_exchange(&stored, &expected)
        .map_err(|e| at.cas(e))?;
    if read_back.body != receipt {
        return Err(at.refuse(
            "FQUARRY-REF-267",
            8,
            "the stored receipt reads back changed",
        ));
    }

    at.done.push(at.link.to_owned());
    Ok((
        Slice001Result {
            claim,
            evidence_cut_id: cut.id().as_str().to_owned(),
            receipt_cas_digest: stored.digest().clone(),
        },
        at.done,
    ))
}

/// The bytes of an invented report and its table, in thousands of metric tons. No figure is from the USGS.
const INVENTED: &str = "An invented report: Ohio 20, Texas 40.";
const INVENTED_TONS: [(&str, i128); 2] = [("Ohio", 20), ("Texas", 40)];
const INVENTED_UNIT: &str = "thousand_mt";

/// Where the invented table would stand on its page, and what a reader of it would have reported.
fn invented_page() -> (PdfTableSelection, PdfTableProvenance) {
    let column = |left: u32, name: &str, content: PdfContent, unit: Option<&str>| PdfColumn {
        left,
        right: left + 1,
        content,
        output_header: Some(name.to_owned()),
        unit: unit.map(str::to_owned),
    };
    let columns = vec![
        column(0, "STATE", PdfContent::Label, None),
        column(1, "QTY_2026_Q2", PdfContent::Integer, Some(INVENTED_UNIT)),
    ];
    let rows = INVENTED_TONS.len() as u64;
    let invented = sha256_wire_digest(b"invented");
    let report = PdfTableProvenance {
        document_sha256: sha256_wire_digest(INVENTED.as_bytes()),
        extractor: PdfExtractorIdentity {
            version: "invented".to_owned(),
            program_sha256: invented.clone(),
            library_sha256: invented.clone(),
        },
        text_sha256: invented,
        rows_per_page: vec![rows],
        words_not_extracted: 0,
        columns: ["STATE", "QTY_2026_Q2"]
            .map(|name| PdfColumnCount {
                column: name.to_owned(),
                printed: rows,
                withheld: 0,
                no_figure: 0,
            })
            .into(),
        margins: PdfMarginReport {
            evidence: PdfMarginEvidence::NoMarginEvidence,
            lines: Vec::new(),
            suspect: None,
        },
    };
    let selection = PdfTableSelection {
        first_page: 1,
        last_page: 1,
        heading: "Crushed stone sold or used by producers".to_owned(),
        first_number: None,
        header_end: "STATE".to_owned(),
        ends: Vec::new(),
        columns,
        row_column: "QTY_2026_Q2".to_owned(),
        row_tolerance: 1,
        no_figure: Vec::new(),
        flag: None,
        totals: None,
    };
    (selection, report)
}

/// Writes a store below `store` that holds the invented report, labelled as synthetic.
pub fn write_invented_record(store: &Path) -> io::Result<CapturedRecord> {
    let invalid = |e: fquarry_wire::WireError| io::Error::other(e.to_string());
    let (page, page_report) = invented_page();
    let columns = page
        .columns
        .iter()
        .map(|column| AcceptedColumn {
            name: column.output_header.clone().unwrap_or_default(),
            unit_native: column.unit.clone(),
        })
        .collect();
    let rows: Vec<_> = (1..)
        .zip(INVENTED_TONS)
        .map(|(row_number, (state, value))| AcceptedRow {
            row_number,
            is_duplicate_candidate: false,
            cells: vec![
                CellValue::Text {
                    value: Untrusted::new(state.to_owned()),
                },
                CellValue::Integer {
                    value,
                    unit_native: INVENTED_UNIT.to_owned(),
                },
            ],
        })
        .collect();
    let count = rows.len() as u64;
    let dialect_id = "usgs_mis_pdf_v1";
    let mut report = QuarantineReportWire {
        source_id: SOURCE.to_owned(),
        dialect_id: dialect_id.to_owned(),
        rows_in: count,
        rows_accepted: count,
        rows_quarantined: 0,
        rows_excluded: 0,
        rows_dropped: 0,
        structural_subtotals_tagged: 0,
        duplicate_candidates_flagged: 0,
        pii_tokens_detected: 0,
        quarantine_sha256: sha256_wire_digest(b"replaced on the next line"),
    };
    report.quarantine_sha256 = report.compute_report_sha256().map_err(invalid)?;
    let content_sha256 = sha256_wire_digest(INVENTED.as_bytes());
    let mut writer = AcceptedRowsWriter::new(
        Vec::new(),
        AcceptedRowsHeader {
            schema: ACCEPTED_ROWS_SCHEMA.to_owned(),
            source_id: SOURCE.to_owned(),
            dialect_id: dialect_id.to_owned(),
            content_sha256: content_sha256.clone(),
            report_sha256: report.quarantine_sha256.clone(),
            columns,
            rows: count,
        },
    )?;
    for row in &rows {
        writer.push(row)?;
    }
    let rows = writer.finish()?;
    let terms = b"invented terms".as_slice();
    let receipt = sha256_wire_digest(b"invented receipt");
    let record = AdoptionRecord {
        schema: ADOPTION_SCHEMA.to_owned(),
        receipt_sha256: receipt.clone(),
        retrieved_url: "http://127.0.0.1/invented/report.pdf".to_owned(),
        // 2026-11-30T00:00:00Z.
        retrieved_at: PosixNanos(1_795_996_800_000_000_000),
        endpoint_status: "Live".to_owned(),
        origin: ArtifactOriginWire::SyntheticFixture,
        vintage_tag: "2026-11-30".to_owned(),
        terms_sha256: sha256_wire_digest(terms),
        rows_sha256: sha256_wire_digest(&rows),
        request: QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.to_owned(),
            source_id: SOURCE.to_owned(),
            dialect_id: dialect_id.to_owned(),
            content_sha256: content_sha256.clone(),
            dialect_registry_sha256: sha256_wire_digest(b"invented registry"),
            check_pii: true,
            workbook: None,
            json_table: None,
            pdf_table: Some(page),
        },
        summary: QuarantineWorkerSummary {
            report,
            suppressed_cells_count: 0,
            accepted_tons_sum: "0".to_owned(),
            parsed_ole2_biff8: false,
            zip_member: None,
            workbook: None,
            biff8_workbook: None,
            json_table: None,
            pdf_table: Some(page_report),
            unescaped_quoting: None,
        },
    };
    let encoded = to_jcs_bytes(&record, ADOPTION_BUDGET).map_err(invalid)?;
    let adoption = format!("{}.json", receipt.as_str());
    for (folder, name, bytes) in [
        ("objects", content_sha256.as_str(), INVENTED.as_bytes()),
        ("terms", record.terms_sha256.as_str(), terms),
        ("rows", record.rows_sha256.as_str(), rows.as_slice()),
        (
            "adoptions/usgs.mis_conagg",
            adoption.as_str(),
            encoded.as_slice(),
        ),
    ] {
        let folder = store.join(folder);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(name), bytes)?;
    }
    Ok(CapturedRecord {
        store: store.to_owned(),
        receipt,
    })
}

/// Runs the slice on the invented record with one thing wrong. Each of these has to refuse.
pub(super) fn negative_control(name: &str) -> Result<(), SliceError> {
    let failed = |e: io::Error| {
        let why = format!("the invented record could not be written: {e}");
        SliceRefusal::new("FQUARRY-REF-235", 5, "negative-dispatch", Vec::new(), why)
    };
    let folder = tempfile::tempdir().map_err(failed)?;
    let record = write_invented_record(folder.path()).map_err(failed)?;
    let outcome = match name {
        "slice001-cas-missing" => slice_001(None, None),
        "slice001-cas-tamper" => {
            let digest = sha256_wire_digest(INVENTED.as_bytes());
            let mut changed = INVENTED.as_bytes().to_vec();
            changed[5] ^= 1;
            let path = folder.path().join("objects").join(digest.as_str());
            fs::write(path, changed).map_err(failed)?;
            slice_001(Some(&record), None)
        }
        "slice001-t2-no-notice" => slice_001(Some(&record), Some(open_attribution())),
        "slice001-t4-banned" => {
            let reason = BanReason::ShareAlikeDatabaseTaint;
            slice_001(Some(&record), Some(LicenceTier::T4Banned { reason }))
        }
        // `slice001-invented-record`: the label alone keeps it out.
        _ => slice_001(Some(&record), None),
    };
    outcome.map(|_| ())
}

fn open_attribution() -> LicenceTier {
    LicenceTier::T2OpenAttribution {
        licence_id: "CC-BY-4.0".to_owned(),
        required_notice: "Attribution required via FMT-NOTICE-1".to_owned(),
        change_note: false,
    }
}

#[cfg(test)]
mod tests {
    use fquarry_core::data_contract::rights::IsolationBoundary;

    use super::*;

    #[test]
    fn a_licence_that_does_not_allow_the_record_stops_the_slice_at_its_link() {
        let folder = tempfile::tempdir().unwrap();
        let record = write_invented_record(folder.path()).unwrap();
        let facts_only = LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 0,
        };
        let banned = LicenceTier::T4Banned {
            reason: BanReason::ShareAlikeDatabaseTaint,
        };
        for (tier, code) in [
            (open_attribution(), "FQUARRY-REF-253"),
            (facts_only, "FQUARRY-REF-264"),
            (banned, "FQUARRY-REF-251"),
        ] {
            let refusal = slice_001(Some(&record), Some(tier)).unwrap_err();
            assert_eq!(
                (refusal.refusal_code.as_str(), refusal.exit_code),
                (code, 7)
            );
            assert_eq!(refusal.failing_link, "data-contract-licence");
            assert_eq!(refusal.completed_links, ["mirror-cas-store"]);
        }
    }
}
