//! Admission of a release against everything released before it (§38.7, ADR-DATA-03, BD-019.02).
//!
//! Two releases that are harmless alone can give a withheld number away together. [`admit`] checks a
//! release together with the whole committed history and commits it under one hold of the cell's lock,
//! so no other release can come between the check and the commit. The bytes may become visible only
//! after it has returned.
//!
//! A cell serves a Sim world, so this admits modelled releases. A Reality release also needs the named
//! human review of §38.7, which no route supplies yet: `fquarry data export` stages a review and
//! releases nothing.

use std::fmt;

use fquarry_core::data_contract::guards::{
    ConfCheckRequest, OperationAggregateCell, PublishedTable, evaluate_g_data_conf,
};
use fquarry_core::data_contract::rights::DataContractError;
use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, OccurrenceId};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::cell::{Cell, CellError, CommittedAppend};
use crate::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use crate::journal::VerifiedJournal;
use crate::{CasError, FQUARRY_REF_231};

const SCHEMA: &str = "fquarry.disclosure-release.v1";
const BUDGET: DecodeBudget = DecodeBudget::new(512 * 1024, 512 * 1024, 32, 16_384);
/// A rival that claims the cell between our claim and our commit fences us out, and we claim again.
const ATTEMPTS: usize = 64;

/// What one release prints, or everything that a history has printed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Released {
    schema: String,
    pub cells: Vec<OperationAggregateCell>,
    pub tables: Vec<PublishedTable>,
}

impl Released {
    fn new(cells: &[OperationAggregateCell], tables: &[PublishedTable]) -> Self {
        Self {
            schema: SCHEMA.to_owned(),
            cells: cells.to_vec(),
            tables: tables.to_vec(),
        }
    }
}

/// Why a release was not admitted.
#[derive(Debug)]
pub enum DisclosureError {
    /// `G-DATA-CONF` refuses the release, alone or together with the history.
    Refused(DataContractError),
    /// The history could not be read or written. Exit 9 means that the outcome is unknown.
    Ledger(CellError),
}

impl DisclosureError {
    pub fn code(&self) -> &str {
        match self {
            Self::Refused(error) => &error.code,
            Self::Ledger(error) => error.code(),
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Refused(error) => error.exit_code,
            Self::Ledger(error) => error.exit_code(),
        }
    }
}

impl fmt::Display for DisclosureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(error) => error.fmt(f),
            Self::Ledger(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for DisclosureError {}

impl From<CellError> for DisclosureError {
    fn from(error: CellError) -> Self {
        Self::Ledger(error)
    }
}

/// Everything that the committed releases of `journal` have printed.
pub fn history(journal: &VerifiedJournal) -> Result<Released, CellError> {
    let mut all = Released::new(&[], &[]);
    for entry in journal.entries() {
        if entry.frame().disposition != FrameDisposition::Committed {
            continue;
        }
        let (release, _): (Released, _) = from_strict_json(entry.request().body(), BUDGET)?;
        if release.schema != SCHEMA {
            let reason = "the journal holds something other than releases";
            return Err(CasError::Integrity(reason).into());
        }
        all.cells.extend(release.cells);
        all.tables.extend(release.tables);
    }
    Ok(all)
}

/// Admit the candidate cells and tables of `request` as release `release_id`.
///
/// The `prior_released_*` fields of `request` name releases that this cell does not hold; the cell's
/// own history is always added to them. An exact retry returns the stored disposition, and the same id
/// with other content refuses FQUARRY-REF-306.
pub fn admit(
    cell: &Cell,
    release_id: &str,
    request: &ConfCheckRequest<'_>,
) -> Result<CommittedAppend, DisclosureError> {
    let record = record(release_id, request)?;
    let mut attempts_left = ATTEMPTS;
    loop {
        attempts_left -= 1;
        let mut refusal = None;
        let committed = cell.claim_writer()?.commit_scoped(
            &record,
            |journal, _| {
                let mut known = history(journal)?;
                known.cells.extend_from_slice(request.prior_released_cells);
                known
                    .tables
                    .extend_from_slice(request.prior_released_tables);
                let joint = ConfCheckRequest {
                    prior_released_cells: &known.cells,
                    prior_released_tables: &known.tables,
                    ..request.clone()
                };
                evaluate_g_data_conf(&joint).map_err(|error| {
                    refusal = Some(error);
                    CellError::PrePublicationAborted {
                        reason: "the joint release check refused",
                    }
                })
            },
            |_, _| Ok(FrameDisposition::Committed),
        );
        if let Some(refusal) = refusal {
            return Err(DisclosureError::Refused(refusal));
        }
        match committed {
            Err(error) if error.code() == FQUARRY_REF_231 && attempts_left > 0 => {}
            settled => return settled.map_err(DisclosureError::Ledger),
        }
    }
}

fn record(release_id: &str, request: &ConfCheckRequest<'_>) -> Result<EffectRequest, CellError> {
    let invalid = |_| CasError::InvalidConfiguration("the release id is not a valid identifier");
    let identity = EffectIdentity {
        occurrence: OccurrenceId::new(release_id).map_err(invalid)?,
        effect: DomainEffectKey::new(release_id).map_err(invalid)?,
        transition: EffectTransitionKey::new(release_id).map_err(invalid)?,
        phase: EffectPhase::Settled,
        predecessor: None,
    };
    let release = Released::new(request.candidate_cells, request.candidate_tables);
    let body = to_jcs_bytes(&release, BUDGET)?;
    Ok(EffectRequest::new(identity, &body, BUDGET)?)
}
