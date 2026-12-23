//! Signs the first print of one forecast row (`xtask time-witness first-print`; BD-048, OPEN-FCST-1, ADR-FCST-02,
//! ADR-DATA-07).
//!
//! Two mirror runs in a row captured the same address. The earlier file answers for months before the row's month but
//! not for that month, and the later file answers for it. The later file then holds the first print that the mirror
//! could see. The claim is worked out here from the stored rows; nobody hands this program a number.
//!
//! No claim:
//! - A figure that the publisher replaced between the two captures stays unseen.
//! - The times inside the run manifests come from the mirror host's clock and are not used. The order of forecast and
//!   runs is their order in the public log.
//! - The store is taken as `fquarry-ingest adopt` wrote it. Whoever runs this command must trust that account.
//!
//! A missed first print is not signed here, because it would close the row without a score. A report with a new
//! address each quarter, such as the USGS tons, needs other evidence: its older file cannot say when the new one
//! appeared.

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
use fquarry_wire::corpus::ArtifactOriginWire;
use fquarry_wire::corpus::table_rows::AcceptedRowsReader;
use fquarry_wire::hex::{HexBytes, encode_hex};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use crate::forecast_day1::ForecastError;
use crate::time_witness::{RunKind, logged_evidence, verify_run, write_new};

const SOURCES_TOML: &str = include_str!("../../../registries/sources.toml");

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
    /// Manifest of the last run whose file lacks the month.
    pub earlier: Proven,
    /// Manifest of the run after it, whose file has the month.
    pub later: Proven,
    /// Where `fquarry-ingest adopt` put the captures of both runs.
    pub store: &'a Path,
    pub log: &'a CommitmentLog,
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
        let mut of_source = links
            .receipts
            .iter()
            .filter(|receipt| receipt.source_id == source.source_id);
        let (Some(only), None) = (of_source.next(), of_source.next()) else {
            return Err(refuse(
                "a run does not name exactly one receipt of the source",
            ));
        };
        let file = AdoptedFile::open(store, &source.source_id, &only.receipt).map_err(unusable)?;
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

/// Checks the story that the two runs tell about the row's month and signs it.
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
    let year_before = months_before(&row.period)
        .ok_or_else(|| refuse("only a row about one month can be witnessed from two runs"))?;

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
    // Were the forecast logged with that run or after it, the month could have appeared before the forecast.
    if committed.manifest.sequence >= earlier.log_manifest {
        return Err(refuse(
            "the log does not show the forecast before the run without the month",
        ));
    }

    let links = [
        RunLinks::read(&input.earlier.bytes)?,
        RunLinks::read(&input.later.bytes)?,
    ];
    let before = HexBytes(Sha256::digest(&input.earlier.bytes).into());
    if [earlier.span, later.span] != [RunKind::Run; 2]
        || links[1].previous != Some(before)
        || later.run != earlier.run + 1
    {
        return Err(refuse("the two runs do not follow each other"));
    }

    let (sources, _) = decode_sources_registry_strict(SOURCES_TOML)
        .map_err(|e| refuse(format!("registries/sources.toml: {}", e.message)))?;
    let source = table_measure(&request.claim)
        .and_then(|measure| {
            let mut sources = sources.sources.iter();
            sources.find(|source| source.source_id == measure.source_id)
        })
        .ok_or_else(|| refuse("the source of the claim is not registered"))?;
    let without = Capture::of_run(&links[0], input.store, source, roster.synthetic)?;
    let with = Capture::of_run(&links[1], input.store, source, roster.synthetic)?;
    if without.file.record().retrieved_url != with.file.record().retrieved_url {
        return Err(refuse("the two runs captured different addresses"));
    }

    let claim = with.answer(&request).map_err(unanswered)?;
    match without.answer(&request) {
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
    use super::months_before;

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
