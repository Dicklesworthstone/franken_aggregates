//! Signs the first print of one forecast row (`xtask time-witness first-print`; BD-048, OPEN-FCST-1, ADR-FCST-02,
//! ADR-DATA-07).
//!
//! Two mirror runs, at most [`RUNS_TO_CAPTURE`] apart, show that a figure was not out in the earlier one and was in the
//! later one:
//! - A row about a month needs two runs that captured the same address. The earlier file answers for months before the
//!   row's month but not for that month, and the later file answers for it. Every run between them is shown, and none
//!   of them got the file.
//! - A row about a quarter needs the page on which the publisher lists its reports, because each report has its own
//!   address. In the earlier run that page names the report before, but not the one about the quarter. The later run
//!   has that report.
//!
//! The later file then holds the first print that the mirror could see. The claim is worked out here from the stored
//! rows; nobody hands this program a number.
//!
//! No claim:
//! - A figure that the publisher replaced between the two captures stays unseen.
//! - A report that USGS listed under a name of another form is not noticed on the earlier page.
//! - The times inside the run manifests come from the mirror host's clock and are not used. The order of forecast and
//!   runs is their order in the public log. A run stands there from the day on which it was handed in, so the log does
//!   not tell whether a run that was handed in late fetched its files before the forecast was made.
//! - The store is taken as `fquarry-ingest adopt` wrote it. Whoever runs this command must trust that account.
//!
//! A missed first print is not signed here, because it would close the row without a score.

use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::contract::ClaimError;
use fquarry_core::data_contract::sources::{SourceCatalogRow, decode_sources_registry_strict};
use fquarry_core::data_contract::table_claim::{
    TableClaim, TableClaimRequest, table_claims, table_measure,
};
use fquarry_ledger::adopted::{AdoptedError, AdoptedFile};
use fquarry_ledger::forecast_registry::{
    FORECAST_BUDGET, ForecastRegistryError, MirrorSnapshotOutcome, OpportunityRoster,
    PUBLICATION_SIGNING_PURPOSE, PublicationWitnessRecord, TimeProofSource,
    WITNESS_SIGNATURE_ALGORITHM_ED25519, WitnessSignature, WitnessTrustConfig,
    decode_archived_outcome, decode_commitment_strict, load_external_witness_trust_config,
    outcome_request,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{canonicalize_jcs, from_strict_json, to_jcs_bytes};
use fquarry_wire::commitment_log::{CommitmentKind, CommitmentLog};
use fquarry_wire::corpus::table_rows::AcceptedRowsReader;
use fquarry_wire::corpus::{ArtifactOriginWire, sha256_wire_digest};
use fquarry_wire::hex::{HexBytes, encode_hex};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use crate::forecast_day1::ForecastError;
use crate::time_witness::{RunKind, logged_evidence, verify_run, write_new};

const SOURCES_TOML: &str = include_str!("../../../registries/sources.toml");

/// The quarterly report of USGS, and the page that links to every issue of it.
const REPORT_AND_LIST: (&str, &str) = ("usgs.mis_conagg", "usgs.mis_conagg_hub");

/// How many runs after the one without the figure it may have been captured. Fetches fail (see CONTRACT.md), and the
/// mirror can take the address of a new report only in a run that got the page with the link (BD-018.05).
pub const RUNS_TO_CAPTURE: u64 = 7;

type Result<T, E = ForecastError> = std::result::Result<T, E>;

/// A document and its time evidence, as `time-witness complete` issued it.
#[derive(Clone, Debug)]
pub struct Proven {
    pub bytes: Vec<u8>,
    pub evidence: Vec<u8>,
}

pub struct FirstPrint<'a> {
    pub roster: &'a OpportunityRoster,
    pub opportunity: &'a str,
    pub commitment: Proven,
    /// Manifest of the last run in which the figure was not out.
    pub earlier: Proven,
    /// Manifest of the run whose file has it.
    pub later: Proven,
    /// For a row about a month: the runs between the two, if there are any.
    pub missed: MissedRuns,
    /// Where `fquarry-ingest adopt` put the captures: of both runs for a month, of the later one for a quarter.
    pub store: &'a Path,
    /// For a row about a quarter, and for no other.
    pub earlier_list: Option<ReportList>,
    pub log: &'a CommitmentLog,
}

/// The manifests of runs that did not get the file, and the receipts of those that tried. Digests tell what belongs
/// where, so the order says nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MissedRuns {
    pub manifests: Vec<Vec<u8>>,
    pub receipts: Vec<Vec<u8>>,
}

/// The page that lists the publisher's reports, as the earlier run captured it, and the mirror's receipt for it.
#[derive(Clone, Debug)]
pub struct ReportList {
    pub page: Vec<u8>,
    pub receipt: Vec<u8>,
}

/// What `fquarry forecast resolve` reads: the snapshot with its signed witness, and the archived claim beside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedFirstPrint {
    pub snapshot: MirrorSnapshotOutcome,
    pub artifact: Vec<u8>,
}

/// The parts of a mirror run manifest that link it to the run before and to the receipts. `fquarry-mirror` owns the
/// format.
#[derive(Deserialize)]
struct RunLinks {
    previous: Option<HexBytes<32>>,
    receipts: Vec<RunReceipt>,
}

#[derive(Deserialize)]
struct RunReceipt {
    source_id: String,
    receipt: WireDigest,
}

impl RunLinks {
    fn read(run: &[u8]) -> Result<Self> {
        serde_json::from_slice(run).map_err(|e| refuse(format!("not a mirror run manifest: {e}")))
    }

    fn receipt_of(&self, source_id: &str) -> Result<&WireDigest> {
        let mut of_source = self
            .receipts
            .iter()
            .filter(|receipt| receipt.source_id == source_id);
        match (of_source.next(), of_source.next()) {
            (Some(only), None) => Ok(&only.receipt),
            _ => Err(refuse(
                "a run does not name exactly one receipt of the source",
            )),
        }
    }
}

/// What a receipt of the mirror says about its fetch.
fn outcome(receipt: &[u8]) -> Result<serde_json::Value> {
    let receipt: serde_json::Value = serde_json::from_slice(receipt)
        .map_err(|e| refuse(format!("not a mirror receipt: {e}")))?;
    let outcome = receipt.get("outcome").cloned();
    outcome.ok_or_else(|| refuse("not a mirror receipt: it states no outcome"))
}

impl MissedRuns {
    /// How many runs lie between the two, if none of them got the file of `source_id`.
    ///
    /// Each manifest names the one before it by its digest. So this walks back from the later run to the earlier one,
    /// and a run that did get the file cannot be left out.
    fn count(&self, earlier: &[u8], later: &RunLinks, source_id: &str) -> Result<u64> {
        let digest = |run: &[u8]| Some(HexBytes(Sha256::digest(run).into()));
        let (mut previous, mut count) = (later.previous, 0);
        while previous != digest(earlier) {
            let run = self.manifests.iter().find(|run| digest(run) == previous);
            let run = run.ok_or_else(|| {
                refuse("the two runs do not follow each other, and a run between them is not shown")
            })?;
            let links = RunLinks::read(run)?;
            let named = links.receipts.iter();
            for tried in named.filter(|named| named.source_id == source_id) {
                let mut receipts = self.receipts.iter();
                let receipt = receipts.find(|own| sha256_wire_digest(own) == tried.receipt);
                let receipt = receipt.ok_or_else(|| {
                    refuse("a run between the two names a receipt that is not shown")
                })?;
                if outcome(receipt)?.get("Unavailable").is_none() {
                    return Err(refuse("a run between the two got a file"));
                }
            }
            (previous, count) = (links.previous, count + 1);
        }
        Ok(count)
    }
}

impl ReportList {
    /// The text of the page in lower case, if the run that names `receipt` got this page.
    fn text(&self, receipt: &WireDigest) -> Result<String> {
        if sha256_wire_digest(&self.receipt) != *receipt {
            return Err(refuse("the earlier run names another receipt of the list"));
        }
        let outcome = outcome(&self.receipt)?;
        let page = outcome
            .pointer("/Live/content_sha256")
            .ok_or_else(|| refuse("the earlier run did not get the list from its publisher"))?;
        if page.as_str() != Some(sha256_wire_digest(&self.page).as_str()) {
            return Err(refuse("the page is not the one that the receipt names"));
        }
        Ok(String::from_utf8_lossy(&self.page).to_ascii_lowercase())
    }
}

/// The capture of one source in one run, as `adopt` stored it.
struct Capture<'a> {
    source: &'a SourceCatalogRow,
    file: AdoptedFile,
    rows: Vec<u8>,
}

impl<'a> Capture<'a> {
    fn of_run(
        links: &RunLinks,
        store: &Path,
        source: &'a SourceCatalogRow,
        synthetic_roster: bool,
    ) -> Result<Self> {
        let receipt = links.receipt_of(&source.source_id)?;
        let file = AdoptedFile::open(store, &source.source_id, receipt).map_err(unusable)?;
        let rows = file.rows().map_err(unusable)?;
        let record = file.record();
        if record.endpoint_status != "Live" {
            return Err(refuse("a run did not get the file from its publisher"));
        }
        if record.origin != ArtifactOriginWire::RealPublicCapture && !synthetic_roster {
            return Err(refuse("an invented capture says nothing about a real row"));
        }
        Ok(Self { source, file, rows })
    }

    fn answer(&self, request: &TableClaimRequest) -> Result<TableClaim, ClaimError> {
        let record = self.file.record();
        let rows = AcceptedRowsReader::open(&self.rows, &record.rows_sha256)
            .map_err(|_| ClaimError::InvalidWitness("the stored rows have another digest"))?;
        table_claims(self.source, record, rows, std::slice::from_ref(request))?
            .pop()
            .ok_or(ClaimError::EmptyPopulation)
    }
}

/// The claim about a month that the file of the earlier run lacks and the file of the later run has.
fn month_that_appeared(
    without: &Capture<'_>,
    with: &Capture<'_>,
    request: &TableClaimRequest,
    year_before: Vec<String>,
) -> Result<TableClaim> {
    if without.file.record().retrieved_url != with.file.record().retrieved_url {
        return Err(refuse("the two runs captured different addresses"));
    }
    let claim = with.answer(request).map_err(unanswered)?;
    match without.answer(request) {
        // No row for the month. A withheld or unreadable figure is another error: the month was out by then.
        Err(ClaimError::EmptyPopulation) => {}
        Ok(_) => return Err(refuse("the earlier run already has the month")),
        Err(error) => return Err(unanswered(error)),
    }
    // An empty file or one about another series would lack the month as well.
    let known_before = year_before.into_iter().any(|month| {
        let request = TableClaimRequest {
            period: Some(month),
            ..request.clone()
        };
        without.answer(&request).is_ok()
    });
    if !known_before {
        return Err(refuse(
            "the earlier file has no month of the year before, so what it lacks says nothing",
        ));
    }
    Ok(claim)
}

/// The claim about a quarter from the publisher's report on it, which the list of the earlier run does not name.
fn report_that_appeared(
    list: &str,
    with: &Capture<'_>,
    request: &TableClaimRequest,
    quarter: Quarter,
) -> Result<TableClaim> {
    let address = with.file.record().retrieved_url.to_ascii_lowercase();
    if !address.contains(&quarter.report()) {
        return Err(refuse(
            "the later run captured the report on another quarter",
        ));
    }
    if list.contains(&quarter.report()) {
        return Err(refuse("the earlier list already names the report"));
    }
    // An error page or another list would lack the report as well.
    if !list.contains(&quarter.before().report()) {
        return Err(refuse(
            "the earlier list does not name the report before, so what it lacks says nothing",
        ));
    }
    with.answer(request).map_err(unanswered)
}

/// Checks the story that the two runs tell about the row's period and signs it.
pub fn witness_first_print(
    input: &FirstPrint<'_>,
    key: &SigningKey,
    trust: &WitnessTrustConfig,
) -> Result<SignedFirstPrint> {
    let roster = input.roster;
    let row = roster
        .row_by_id(input.opportunity)
        .ok_or_else(|| refuse("the roster has no such row"))?;
    let request =
        outcome_request(row).ok_or_else(|| refuse("no typed claim is known for this row"))?;

    let (commitment, _, digest) =
        decode_commitment_strict(&input.commitment.bytes).map_err(registry)?;
    let (_, roster_digest) = roster.canonical_bytes_and_digest(None).map_err(registry)?;
    if commitment.opportunity != row.opportunity || commitment.roster_digest != roster_digest {
        return Err(refuse("the commitment is about another row or roster"));
    }
    let digest = HexBytes::parse(digest.as_str()).map_err(|e| refuse(e.message))?;
    let policy = &trust.anchor_policy;
    let (committed, _) = logged_evidence(
        &input.commitment.evidence,
        CommitmentKind::Forecast,
        &digest,
        input.log,
        policy,
    )?;
    let proven_run = |run: &Proven| verify_run(&run.bytes, &run.evidence, input.log, policy);
    let earlier = proven_run(&input.earlier)?;
    let later = proven_run(&input.later)?;
    // Were the forecast logged with that run or after it, the figure could have appeared before the forecast.
    if committed.manifest.sequence >= earlier.log_manifest {
        return Err(refuse(
            "the log does not show the forecast before the run without the figure",
        ));
    }

    let links = [
        RunLinks::read(&input.earlier.bytes)?,
        RunLinks::read(&input.later.bytes)?,
    ];
    if [earlier.span, later.span] != [RunKind::Run; 2] {
        return Err(refuse("a backfill does not say when it saw a file"));
    }

    let (sources, _) = decode_sources_registry_strict(SOURCES_TOML)
        .map_err(|e| refuse(format!("registries/sources.toml: {}", e.message)))?;
    let source = table_measure(&request.claim)
        .and_then(|measure| {
            let mut sources = sources.sources.iter();
            sources.find(|source| source.source_id == measure.source_id)
        })
        .ok_or_else(|| refuse("the source of the claim is not registered"))?;
    let capture = |links: &RunLinks| Capture::of_run(links, input.store, source, roster.synthetic);
    let (year_before, quarter) = (months_before(&row.period), Quarter::of(&row.period));
    if quarter.is_some() && input.missed != MissedRuns::default() {
        return Err(ForecastError::cli_usage(
            "--missed-run and --missed-receipt are for a row about a month",
        ));
    }
    let in_time = earlier.run + 1..=earlier.run + RUNS_TO_CAPTURE;
    if !in_time.contains(&later.run) {
        return Err(refuse(format!(
            "the figure was not captured within {RUNS_TO_CAPTURE} runs after the run without it"
        )));
    }
    let claim = match (year_before, quarter, &input.earlier_list) {
        (Some(year_before), _, None) => {
            let missed = &input.missed;
            let missed = missed.count(&input.earlier.bytes, &links[1], &source.source_id)?;
            if later.run != earlier.run + 1 + missed {
                return Err(refuse("the two runs do not follow each other"));
            }
            let (without, with) = (capture(&links[0])?, capture(&links[1])?);
            month_that_appeared(&without, &with, &request, year_before)?
        }
        (_, Some(quarter), Some(list)) if source.source_id == REPORT_AND_LIST.0 => {
            let list = list.text(links[0].receipt_of(REPORT_AND_LIST.1)?)?;
            report_that_appeared(&list, &capture(&links[1])?, &request, quarter)?
        }
        (None, None, _) => return Err(refuse("the row is about neither a month nor a quarter")),
        _ => {
            return Err(ForecastError::cli_usage(
                "a row about a quarter, and no other, needs --earlier-list and --earlier-list-receipt",
            ));
        }
    };

    let artifact = to_jcs_bytes(&claim, FORECAST_BUDGET).map_err(|e| refuse(e.message))?;
    let actual = decode_archived_outcome(&artifact, row, roster.synthetic).map_err(registry)?;
    let artifact_digest = wire_digest(&blake3::hash(&artifact).to_hex())?;
    let proof = input
        .log
        .proof_digest(later.log_manifest)
        .ok_or_else(|| refuse("the log names no proof for the later run"))?;
    let mut witness = PublicationWitnessRecord {
        witness_id: format!("first-print.{}.run-{:06}", row.opportunity, later.run),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        opportunity: row.opportunity.clone(),
        cell: format!("{}:{}:{}", request.claim, request.support, row.period),
        artifact_digest: artifact_digest.clone(),
        edition: row.outcome_vintage.clone(),
        first_print_available: true,
        purpose: PUBLICATION_SIGNING_PURPOSE.to_owned(),
        time_proof_source: TimeProofSource::IndependentWitness,
        // The bound of the frozen row applies. These runs prove no other one.
        earliest_disclosure_lower_bound_ns: None,
        proof_digest: wire_digest(&proof.to_string())?,
        signature: None,
    };
    let preimage = witness.signing_preimage().map_err(registry)?;
    witness.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.to_owned(),
        signature_hex: encode_hex(&key.sign(&preimage).to_bytes()),
    });
    let snapshot = MirrorSnapshotOutcome {
        opportunity: row.opportunity.clone(),
        lane: row.lane.clone(),
        edition: row.outcome_vintage.clone(),
        artifact_digest,
        cell: witness.cell.clone(),
        publication_witness_id: witness.witness_id.clone(),
        publication_witness: Some(witness.clone()),
        earliest_disclosure_lower_bound_ns: None,
        first_print_available: true,
        actual_value_scaled: Some(actual),
        input_ancestor_upper_bound_ns: None,
    };
    witness
        .verify_against_trust_root(trust, &snapshot, false, &row.lane)
        .map_err(registry)?;
    Ok(SignedFirstPrint { snapshot, artifact })
}

/// The roster and the trust root as the ledger reads them. A trust root for fixtures is refused.
pub(crate) fn read_roster_and_trust(
    roster: &[u8],
    trust: &Path,
) -> Result<(OpportunityRoster, WitnessTrustConfig)> {
    let roster = canonicalize_jcs(roster, FORECAST_BUDGET).map_err(|e| refuse(e.message))?;
    let (roster, _) = from_strict_json(&roster, FORECAST_BUDGET).map_err(|e| refuse(e.message))?;
    let trust = load_external_witness_trust_config(Some(trust), None, false, "first print")
        .map_err(registry)?;
    Ok((roster, trust))
}

impl SignedFirstPrint {
    /// Writes the snapshot, and the claim under the name that `forecast resolve` looks for beside it.
    pub fn write(&self, dir: &Path) -> Result<PathBuf> {
        let archived = dir.join(format!("{}.json", self.snapshot.artifact_digest));
        write_new(&archived, &self.artifact, 0o644)?;
        let snapshot =
            to_jcs_bytes(&self.snapshot, FORECAST_BUDGET).map_err(|e| refuse(e.message))?;
        let path = dir.join(format!("{}.snapshot.json", self.snapshot.opportunity));
        write_new(&path, &snapshot, 0o644)?;
        Ok(path)
    }
}

/// The twelve months before a month such as `2026-12`, newest first. `None` for a year or a quarter.
fn months_before(month: &str) -> Option<Vec<String>> {
    let (year, month) = month.split_once('-')?;
    let year = i32::from(year.parse::<u16>().ok()?);
    let this = year * 12 + i32::from(month.parse::<u8>().ok()?) - 1;
    let name = |month: i32| format!("{}-{:02}", month.div_euclid(12), month.rem_euclid(12) + 1);
    Some((1..=12).map(|back| name(this - back)).collect())
}

/// A quarter such as `2026-Q4`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Quarter {
    year: u16,
    number: u8,
}

impl Quarter {
    fn of(period: &str) -> Option<Self> {
        let (year, number) = period.split_once("-Q")?;
        let number = number.parse().ok().filter(|n| (1..=4).contains(n))?;
        let year = year.parse().ok()?;
        Some(Self { year, number })
    }

    fn before(self) -> Self {
        match self.number {
            1 => Self {
                year: self.year - 1,
                number: 4,
            },
            number => Self {
                number: number - 1,
                ..self
            },
        }
    }

    /// How the file name of the report begins, in lower case. USGS ends it in `-conag` or `-conagg`.
    fn report(self) -> String {
        format!("mis-{}q{}", self.year, self.number)
    }
}

fn wire_digest(hex: &str) -> Result<WireDigest> {
    WireDigest::parse_hex(hex).map_err(|e| refuse(e.message))
}

fn refuse(why: impl Into<String>) -> ForecastError {
    ForecastError::chronology_or_roster(why)
}

/// A refusal of the ledger or of the claim, with the code and exit that it has there.
fn passed_on(code: &str, exit_code: u8, message: String) -> ForecastError {
    ForecastError {
        code: Some(code.to_owned()),
        exit_code: exit_code.into(),
        message,
        next_action: format!("fquarry robot-docs refusal {code}"),
    }
}

fn registry(error: ForecastRegistryError) -> ForecastError {
    passed_on(error.code(), error.exit_code(), error.message().to_owned())
}

fn unusable(error: AdoptedError) -> ForecastError {
    passed_on(error.code(), error.exit_code(), error.to_string())
}

fn unanswered(error: ClaimError) -> ForecastError {
    passed_on(error.code(), error.exit_code(), error.to_string())
}

#[cfg(test)]
mod tests {
    use super::{Quarter, months_before};

    #[test]
    fn a_report_is_named_as_in_the_links_of_usgs() {
        let quarter = |period| Quarter::of(period).unwrap();
        // Two links of the page as captured on 2026-12-22.
        let page = r#"<a href="https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf">Second Quarter</a>&nbsp;| <a href="https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q3-conag.pdf"><strong>Third Quarter</strong></a>"#;
        for (period, listed) in [("2026-Q2", true), ("2026-Q3", true), ("2026-Q4", false)] {
            assert_eq!(page.contains(&quarter(period).report()), listed);
        }
        assert_eq!(quarter("2026-Q4").before(), quarter("2026-Q3"));
        assert_eq!(quarter("2027-Q1").before(), quarter("2026-Q4"));
        for other in ["2026", "2026-12", "2026-Q0", "2026-Q5", "-Q1", ""] {
            assert_eq!(Quarter::of(other), None, "{other}");
        }
    }

    #[test]
    fn the_year_before_a_month_crosses_new_year() {
        let months = months_before("2027-02").unwrap();
        assert_eq!(months.len(), 12);
        assert_eq!(months[..3], ["2027-01", "2026-12", "2026-11"]);
        assert_eq!(months[11], "2026-02");
        for other in ["2026", "2026-Q4", "", "-", "2026-"] {
            assert_eq!(months_before(other), None, "{other}");
        }
    }
}
