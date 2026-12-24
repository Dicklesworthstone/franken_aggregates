//! `G-DATA-LIC` and `G-DATA-CONF` pure guards (`BD-019.02`, `ADR-DATA-01`, `ADR-DATA-03`,
//! `INV-DATA-1`, `INV-DATA-2`, App. F.2–F.4).
//!
//! Enforces:
//! - `G-DATA-LIC`: `T4Banned` absorbing (`FQUARRY-REF-251`), `T2` attribution & recipient-bound
//!   `FMT-NOTICE-1` + covering grants (`FQUARRY-REF-253`), `T3` zero raw/expressive export
//!   (`FQUARRY-REF-264`, incl. E791 NJ AG complaint).
//! - `G-DATA-CONF`: compositional `ConfidentialityPredicateSet` conjunctions (`ADJ-E1-17`),
//!   CA PRC §2207(g) `>= 3`-operation floor + subtraction/differencing audit (`90 - 35 - 25 = 30`,
//!   `FQUARRY-REF-252`), distinct TOARC municipal floor (`>= 3` clients, `>= 2` reporting,
//!   `FQUARRY-REF-252`), withheld table cells that the printed numbers give away
//!   (`contract::range_audit`, `FQUARRY-REF-252`), provenance-tag competition wall
//!   (`FQUARRY-REF-701`, field-rename immune), `DealCleanRoom` (`FQUARRY-REF-462`, disabled until
//!   `OPEN-CAP-4`, own-invoice exception), and `TwinCalibration` compartment isolation
//!   (`FQUARRY-REF-460`).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use crate::contract::range_audit::{
    Exposure, ExposureTolerance, RangeError, ReleasedSum, TableCell, TwoWayTable, table_exposure,
};
use crate::data_contract::rights::{
    CA_PRC_2207G_MIN_OPERATIONS, ConfidentialityPredicateKind, ConfidentialityPredicateSet,
    DataContractError, FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_253, FQUARRY_REF_264,
    FQUARRY_REF_460, FQUARRY_REF_462, FQUARRY_REF_701, IsolationBoundary, LicenceSet,
    LicenceTierKey, NoticeBundle, TOARC_MIN_CLIENTS, TOARC_MIN_REPORTING,
};
use crate::ids::TenantId;
use crate::refusal::RefusalCode;

/// Export mode requested at `G-DATA-LIC` (§38.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportMode {
    /// Raw or expressive table/PDF/filing redistribution — forbidden for `T3` and `T4`.
    RawOrExpressive,
    /// Cleared numeric `Claim`s / factual citations within `max_verbatim_bytes`.
    DerivedClaimsOnly,
}

/// Request context evaluated by `G-DATA-LIC`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceCheckRequest<'a> {
    pub corpus_id: &'a str,
    pub source_ids: &'a [String],
    pub licence_set: &'a LicenceSet,
    pub export_mode: ExportMode,
    pub artifact_class: &'a str,
    pub purpose: &'a str,
    pub recipient: &'a str,
    pub access_time: PosixNanos,
    pub notice_bundle: Option<&'a NoticeBundle>,
    pub verbatim_bytes: usize,
    pub max_t3_verbatim_bytes: usize,
    /// Per-record attribution requirements (e.g. Overture Places CDLA / Apache-2.0 / CC0).
    pub required_record_licences: &'a [(String, String)],
}

/// Evaluate `G-DATA-LIC` over `request` (`ADR-DATA-01`, `INV-DATA-1`).
pub fn evaluate_g_data_lic(req: &LicenceCheckRequest<'_>) -> Result<(), DataContractError> {
    // 1. T4Banned is absorbing across any join or export (FQUARRY-REF-251, exit 7).
    if req.licence_set.tiers.contains(&LicenceTierKey::T4) {
        let src = req
            .source_ids
            .first()
            .map(String::as_str)
            .unwrap_or("unknown");
        return Err(DataContractError::new(
            FQUARRY_REF_251,
            7,
            "G-DATA-LIC",
            "t4_banned_absorbing",
            format!(
                "corpus `{}` contains a T4Banned source (`{src}`); T4Banned is absorbing across all joins and exports",
                req.corpus_id
            ),
            format!("fquarry data license-check --source {src} --show-clean-alternative"),
            Some("NTAD/TIGER/3DEP/NLCD or Overture Places (T1/T2)".to_owned()),
        ));
    }

    // 1b. Non-empty declared source_ids are mandatory so grant coverage can never be skipped.
    if req.source_ids.is_empty() || req.source_ids.iter().any(|s| s.trim().is_empty()) {
        return Err(DataContractError::new(
            FQUARRY_REF_253,
            7,
            "G-DATA-LIC",
            "empty_source_ids",
            format!(
                "G-DATA-LIC for corpus `{}` requires non-empty declared source_ids for grant coverage",
                req.corpus_id
            ),
            format!(
                "fquarry data notice --corpus {} --write-notices",
                req.corpus_id
            ),
            None,
        ));
    }

    // 2. T3IsolatedOrFactsOnly enforces isolation boundaries, forbids raw/expressive
    //    redistribution, and enforces the monotone minimum source max_verbatim_bytes cap
    //    (FQUARRY-REF-264, exit 7).
    if req.licence_set.tiers.contains(&LicenceTierKey::T3) {
        if req
            .licence_set
            .t3_boundaries
            .contains(&IsolationBoundary::OracleLaneTransferred)
        {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t3_oracle_lane_export_forbidden",
                format!(
                    "corpus `{}` contains a T3 OracleLaneTransferred source that cannot be exported outside the dev-only oracle lane",
                    req.corpus_id
                ),
                format!(
                    "fquarry data export --corpus {} --mode derived-claims-only",
                    req.corpus_id
                ),
                None,
            ));
        }
        if req
            .licence_set
            .t3_boundaries
            .contains(&IsolationBoundary::SubprocessOnly)
        {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t3_subprocess_only_export_forbidden",
                format!(
                    "corpus `{}` contains a T3 SubprocessOnly source that cannot be exported directly",
                    req.corpus_id
                ),
                format!(
                    "fquarry data export --corpus {} --mode derived-claims-only",
                    req.corpus_id
                ),
                None,
            ));
        }
        if req.export_mode == ExportMode::RawOrExpressive {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t3_raw_export_forbidden",
                format!(
                    "corpus `{}` contains T3IsolatedOrFactsOnly inputs; raw or expressive export is refused (use --mode derived-claims-only)",
                    req.corpus_id
                ),
                format!(
                    "fquarry data export --corpus {} --mode derived-claims-only",
                    req.corpus_id
                ),
                None,
            ));
        }
        let effective_max_verbatim = req
            .licence_set
            .min_t3_max_verbatim_bytes
            .map_or(req.max_t3_verbatim_bytes, |source_cap| {
                source_cap.min(req.max_t3_verbatim_bytes)
            });
        if req.verbatim_bytes > effective_max_verbatim {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t3_verbatim_cap_exceeded",
                format!(
                    "verbatim excerpt ({} bytes) exceeds effective T3 max_verbatim_bytes cap ({effective_max_verbatim})",
                    req.verbatim_bytes
                ),
                format!(
                    "fquarry data export --corpus {} --mode derived-claims-only",
                    req.corpus_id
                ),
                None,
            ));
        }
    }

    // 3. T2OpenAttribution requires valid recipient-bound FMT-NOTICE-1 + complete per-record
    //    attribution (e.g. Overture Places CDLA / Apache-2.0 / CC0) + covering grants (FQUARRY-REF-253).
    if req.licence_set.tiers.contains(&LicenceTierKey::T2) {
        let Some(bundle) = req.notice_bundle else {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "missing_fmt_notice_1",
                format!(
                    "T2OpenAttribution export for corpus `{}` requires a verified FMT-NOTICE-1 bundle",
                    req.corpus_id
                ),
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    req.corpus_id
                ),
                None,
            ));
        };
        bundle.verify_for_recipient(req.recipient, req.licence_set)?;

        // Check every required per-record licence (e.g. Overture Places Apache-2.0 / CDLA / CC0).
        let covered_pairs: BTreeSet<(&str, &str)> = bundle
            .entries
            .iter()
            .map(|e| (e.source_id.as_str(), e.record_licence_id.as_str()))
            .collect();
        for (src, lic_id) in req.required_record_licences {
            if !covered_pairs.contains(&(src.as_str(), lic_id.as_str())) {
                return Err(DataContractError::new(
                    FQUARRY_REF_253,
                    7,
                    "G-DATA-LIC",
                    "missing_per_record_licence",
                    format!(
                        "FMT-NOTICE-1 is missing per-record attribution `{lic_id}` for source `{src}`"
                    ),
                    format!(
                        "fquarry data notice --corpus {} --write-notices",
                        req.corpus_id
                    ),
                    None,
                ));
            }
        }
    }

    // 4. Every source in `source_ids` must be covered by an explicit grant matching
    //    (artifact_class, purpose, recipient, access_time) (ADR-DATA-01).
    for source_id in req.source_ids {
        let covered = req.licence_set.grants.iter().any(|g| {
            g.covers(
                source_id,
                req.artifact_class,
                req.purpose,
                req.recipient,
                req.access_time,
            )
        });
        if !covered {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "uncovered_source_grant",
                format!(
                    "no valid SourceGrantRef covers source `{source_id}` for artifact_class=`{}`, purpose=`{}`, recipient=`{}` at requested access time",
                    req.artifact_class, req.purpose, req.recipient
                ),
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    req.corpus_id
                ),
                None,
            ));
        }
    }

    Ok(())
}

/// One published or candidate statistical aggregate cell over a set of distinct mining
/// operation IDs (used for CA PRC §2207(g) floor and joint-release subtraction differencing).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationAggregateCell {
    pub cell_id: String,
    /// What the total covers, named in a refusal. It never keeps two totals from being audited together.
    pub scope_key: String,
    pub operation_ids: BTreeSet<String>,
    pub total_value: i128,
}

/// TOARC Table 2 municipal cell summary (`E848`, kept strictly distinct from CA PRC §2207(g)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToarcMunicipalCell {
    pub municipality: String,
    pub client_count: u64,
    pub reporting_tonnage_count: u64,
}

/// A printed sum over cells of a [`PublishedTable`], each named by row and column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrintedSum {
    pub cells: Vec<(u32, u32)>,
    pub total: u64,
}

/// A two-way table as its readers see it. `None` is a withheld cell or a total that is not printed,
/// so a hidden value never enters the audit. Tables with one `table_id` count the same source rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishedTable {
    pub table_id: String,
    pub cells: Vec<Vec<Option<u64>>>,
    pub row_totals: Vec<Option<u64>>,
    pub col_totals: Vec<Option<u64>>,
    /// Further printed sums, the grand total included.
    #[serde(default)]
    pub sums: Vec<PrintedSum>,
}

impl PublishedTable {
    fn printed(&self) -> Result<TwoWayTable, RangeError> {
        let cell = |value: &Option<u64>| value.map_or(TableCell::Withheld, TableCell::Printed);
        let rows: Vec<Vec<_>> = self
            .cells
            .iter()
            .map(|row| row.iter().map(cell).collect())
            .collect();
        TwoWayTable::new(&rows, self.row_totals.clone(), self.col_totals.clone())
    }

    fn further_sums(&self) -> impl Iterator<Item = ReleasedSum> + '_ {
        self.sums.iter().map(|sum| ReleasedSum {
            cells: sum.cells.clone(),
            total: sum.total,
        })
    }

    fn line_totals(&self) -> impl Iterator<Item = ReleasedSum> + '_ {
        let (rows, cols) = (self.row_totals.len() as u32, self.col_totals.len() as u32);
        let by_row = (0..rows)
            .zip(&self.row_totals)
            .filter_map(move |(row, total)| {
                total.map(|total| ReleasedSum {
                    cells: (0..cols).map(|col| (row, col)).collect(),
                    total,
                })
            });
        let by_col = (0..cols)
            .zip(&self.col_totals)
            .filter_map(move |(col, total)| {
                total.map(|total| ReleasedSum {
                    cells: (0..rows).map(|row| (row, col)).collect(),
                    total,
                })
            });
        by_row.chain(by_col)
    }
}

/// Provenance tag carried on upstream and derived inputs for the competition wall (`INV-P8`, `ADJ-P-8`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProvenanceTag {
    PublicAgencyRecord,
    OwnAuthorizedTransactionFact {
        counterparty_also_competes: bool,
        instrument_id: String,
    },
    NonPublicCompetitorSignal {
        origin_ref: String,
    },
    DerivedFrom {
        upstream_tags: Vec<ProvenanceTag>,
    },
}

impl ProvenanceTag {
    /// Returns `true` if this tag or any transitive upstream ancestor carries a
    /// `NonPublicCompetitorSignal` (field-name-renaming immune, `ADJ-P-8`).
    pub fn has_competitor_private_taint(&self) -> bool {
        match self {
            Self::NonPublicCompetitorSignal { .. } => true,
            Self::DerivedFrom { upstream_tags } => {
                upstream_tags.iter().any(Self::has_competitor_private_taint)
            }
            Self::PublicAgencyRecord | Self::OwnAuthorizedTransactionFact { .. } => false,
        }
    }
}

/// Requested operational purpose evaluated against confidentiality compartments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleasePurpose {
    PublicExport,
    PublicGenerator,
    TenantInternalAnalysis,
    TwinCalibrationRun,
    CleanRoomReviewerValuation,
    CommercialPricing,
    ModelTraining,
}

/// Clean-room fixture authorization status (`§26.4`, `ADJ-E1-24`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanRoomAdmission {
    pub clean_room_id: String,
    /// Counsel disposition `OPEN-CAP-4` (default `false` through M3).
    pub open_cap_4_enabled: bool,
    pub active_not_withdrawn: bool,
    pub admitted_reviewer_principals: BTreeSet<String>,
}

/// Full confidentiality evaluation context for `G-DATA-CONF` (`ADR-DATA-03`, `INV-DATA-2`).
#[derive(Clone, Debug)]
pub struct ConfCheckRequest<'a> {
    pub corpus_id: &'a str,
    pub predicates: &'a ConfidentialityPredicateSet,
    pub provenance_tags: &'a [ProvenanceTag],
    pub purpose: ReleasePurpose,
    pub recipient_principal: &'a str,
    pub recipient_tenant: Option<&'a TenantId>,
    pub recipient_compartment: Option<&'a str>,
    pub pii_stripped_clean: bool,
    pub prior_released_cells: &'a [OperationAggregateCell],
    pub candidate_cells: &'a [OperationAggregateCell],
    pub known_single_operations: &'a BTreeMap<String, i128>,
    pub prior_released_tables: &'a [PublishedTable],
    pub candidate_tables: &'a [PublishedTable],
    pub toarc_cells: &'a [ToarcMunicipalCell],
    pub clean_room_admission: Option<&'a CleanRoomAdmission>,
}

/// Evaluate `G-DATA-CONF` concurrently across EVERY predicate in `ConfidentialityPredicateSet`
/// (`ADR-DATA-03`, `INV-DATA-1`, `INV-DATA-2`, `ADJ-E1-17`, `ADJ-E1-22`, `ADJ-E1-24`).
///
/// Satisfying one predicate NEVER discharges another. Compartment escapes emit their owner's
/// exact code (`FQUARRY-REF-701`, `FQUARRY-REF-460`, `FQUARRY-REF-462`), never `252`.
pub fn evaluate_g_data_conf(req: &ConfCheckRequest<'_>) -> Result<(), DataContractError> {
    // Evaluate the complete union of `artifact_summary` AND all `scoped_predicates` so no
    // deserialized or manually constructed predicate set can hide a restriction in a scoped map.
    let all_predicates = req.predicates.all_predicates();

    // 1. Compartment predicates first (return owner's exact refusal code: 462 / 460, never 252).
    let mut has_admitted_clean_room = false;
    for pred in &all_predicates {
        match &pred.kind {
            ConfidentialityPredicateKind::DealCleanRoom { clean_room } => {
                let Some(adm) = req.clean_room_admission else {
                    return Err(DataContractError::new(
                        FQUARRY_REF_462,
                        7,
                        "G-DATA-CONF",
                        "deal_clean_room_disabled_open_cap_4",
                        format!(
                            "DealCleanRoom `{}` is disabled by default pending counsel disposition OPEN-CAP-4",
                            clean_room.as_str()
                        ),
                        "fquarry robot-docs refusal FQUARRY-REF-462",
                        None,
                    ));
                };
                if !adm.open_cap_4_enabled
                    || adm.clean_room_id != clean_room.as_str()
                    || !adm.active_not_withdrawn
                {
                    return Err(DataContractError::new(
                        FQUARRY_REF_462,
                        7,
                        "G-DATA-CONF",
                        "deal_clean_room_disabled_or_withdrawn",
                        format!(
                            "DealCleanRoom `{}` is disabled, mismatched, or withdrawn/expired (access revoked)",
                            clean_room.as_str()
                        ),
                        "fquarry robot-docs refusal FQUARRY-REF-462",
                        None,
                    ));
                }
                if req.purpose != ReleasePurpose::CleanRoomReviewerValuation
                    || !adm
                        .admitted_reviewer_principals
                        .contains(req.recipient_principal)
                {
                    return Err(DataContractError::new(
                        FQUARRY_REF_462,
                        7,
                        "G-DATA-CONF",
                        "deal_clean_room_scope_escape",
                        format!(
                            "DealCleanRoom `{}` forbids purpose `{:?}` or non-reviewer principal `{}` (only CleanRoomReviewerValuation permitted)",
                            clean_room.as_str(),
                            req.purpose,
                            req.recipient_principal
                        ),
                        "fquarry robot-docs refusal FQUARRY-REF-462",
                        None,
                    ));
                }
                has_admitted_clean_room = true;
            }
            ConfidentialityPredicateKind::TenantOperatorOnly {
                tenant_id,
                compartment,
            } => {
                let is_twin_cal = compartment.as_str() == "TwinCalibration"
                    || compartment.as_str().starts_with("TwinCalibration:");
                let allowed_tenant = req.recipient_tenant == Some(tenant_id);
                let allowed_compartment = req
                    .recipient_compartment
                    .is_some_and(|c| c == compartment.as_str());
                let public_escape = matches!(
                    req.purpose,
                    ReleasePurpose::PublicExport | ReleasePurpose::PublicGenerator
                );
                if is_twin_cal {
                    if public_escape || !allowed_tenant || !allowed_compartment {
                        return Err(DataContractError::new(
                            FQUARRY_REF_460,
                            7,
                            "G-DATA-CONF",
                            "twin_calibration_compartment_escape",
                            format!(
                                "TwinCalibration derivative for tenant `{}` compartment `{}` refused for recipient `{}` purpose `{:?}` (ADJ-E1-22)",
                                tenant_id.as_str(),
                                compartment.as_str(),
                                req.recipient_principal,
                                req.purpose
                            ),
                            "fquarry robot-docs refusal FQUARRY-REF-460",
                            None,
                        ));
                    }
                } else if public_escape || !allowed_tenant || !allowed_compartment {
                    return Err(DataContractError::new(
                        FQUARRY_REF_252,
                        7,
                        "G-DATA-CONF",
                        "tenant_operator_only_blocked",
                        format!(
                            "TenantOperatorOnly predicate for tenant `{}` compartment `{}` blocks recipient `{}` purpose `{:?}` (satisfying PII stripping never discharges TenantOperatorOnly, ADJ-E1-17)",
                            tenant_id.as_str(),
                            compartment.as_str(),
                            req.recipient_principal,
                            req.purpose
                        ),
                        format!(
                            "fquarry data license-check --corpus {} --check-joint-diff",
                            req.corpus_id
                        ),
                        None,
                    ));
                }
            }
            _ => {}
        }
    }

    // 2. Competition-law provenance wall (FQUARRY-REF-701, exit 7, INV-P8, ADJ-P-8).
    //    Outside an admitted DealCleanRoom, any upstream or derived NonPublicCompetitorSignal
    //    refuses FQUARRY-REF-701 with M0 remedy `fquarry robot-docs refusal FQUARRY-REF-701`.
    //    An OwnAuthorizedTransactionFact with a competing counterparty passes (ADJ-E1-24).
    if !has_admitted_clean_room
        && req
            .provenance_tags
            .iter()
            .any(ProvenanceTag::has_competitor_private_taint)
    {
        return Err(DataContractError::new(
            FQUARRY_REF_701,
            7,
            "Fence",
            "non_public_competitor_provenance",
            "upstream or derived NonPublicCompetitorSignal blocked by provenance-tag competition wall (INV-P8, ADJ-P-8)",
            "fquarry robot-docs refusal FQUARRY-REF-701",
            None,
        ));
    }

    // 3. Remaining confidentiality predicates evaluated concurrently (ADJ-E1-17).
    for pred in &all_predicates {
        match &pred.kind {
            ConfidentialityPredicateKind::AgencySuppression { code } => {
                // Agency suppression (USGS "W", NRCan "x", QCEW/CBP) stays blocked from raw
                // public disclosure even if a co-occurring CaPrc2207g >=3-operation floor passes.
                if matches!(
                    req.purpose,
                    ReleasePurpose::PublicExport | ReleasePurpose::PublicGenerator
                ) {
                    return Err(DataContractError::new(
                        FQUARRY_REF_252,
                        7,
                        "G-DATA-CONF",
                        "agency_suppression_active",
                        format!(
                            "AgencySuppression (`{code}`) remains active and blocks public release even when >=3 operations are present (ADJ-E1-17)"
                        ),
                        format!(
                            "fquarry data license-check --corpus {} --check-joint-diff",
                            req.corpus_id
                        ),
                        None,
                    ));
                }
            }
            ConfidentialityPredicateKind::PiiStripRequired => {
                if !req.pii_stripped_clean {
                    return Err(DataContractError::new(
                        RefusalCode::Ref265.as_str(),
                        7,
                        "G-DATA-CONF",
                        "pii_strip_not_verified",
                        "PiiStripRequired predicate requires verified PII stripping and zero residual tokens before release",
                        format!(
                            "fquarry data quarantine --file <p> --dialect <id> --source {} --check-pii",
                            req.corpus_id
                        ),
                        None,
                    ));
                }
            }
            ConfidentialityPredicateKind::CaPrc2207g { .. } => {
                audit_ca_prc_2207g_differencing(
                    req.corpus_id,
                    req.prior_released_cells,
                    req.candidate_cells,
                    req.known_single_operations,
                )?;
            }
            ConfidentialityPredicateKind::ToarcMunicipal { .. } => {
                audit_toarc_municipal_cells(req.corpus_id, req.toarc_cells)?;
            }
            ConfidentialityPredicateKind::TenantOperatorOnly { .. }
            | ConfidentialityPredicateKind::DealCleanRoom { .. } => {}
        }
    }

    // 4. A withheld cell stays withheld whichever predicate or agency withheld it.
    audit_published_tables(
        req.corpus_id,
        req.prior_released_tables,
        req.candidate_tables,
    )?;

    // 5. Enforce structural invariant `scoped_predicates ⊆ artifact_summary` even when every
    //    individual predicate is otherwise satisfied.
    req.predicates.validate()?;

    Ok(())
}

const MAX_RREF_UNKNOWN_OPS: usize = 128;
const MAX_RREF_CELLS: usize = 256;

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Exact reduced rational number over `i128` (zero floats, checked overflow).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    const ZERO: Self = Self { num: 0, den: 1 };
    const ONE: Self = Self { num: 1, den: 1 };

    const fn is_zero(self) -> bool {
        self.num == 0
    }

    fn from_parts(mut num: i128, mut den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        if num == 0 {
            return Some(Self::ZERO);
        }
        if den < 0 {
            num = num.checked_neg()?;
            den = den.checked_neg()?;
        }
        let g = gcd_u128(num.unsigned_abs(), den.unsigned_abs());
        let g_i128 = i128::try_from(g).ok()?;
        Some(Self {
            num: num / g_i128,
            den: den / g_i128,
        })
    }

    fn checked_add(self, rhs: Self) -> Option<Self> {
        if self.is_zero() {
            return Some(rhs);
        }
        if rhs.is_zero() {
            return Some(self);
        }
        let g = i128::try_from(gcd_u128(self.den.unsigned_abs(), rhs.den.unsigned_abs())).ok()?;
        let self_den_r = self.den / g;
        let rhs_den_r = rhs.den / g;
        let a = self.num.checked_mul(rhs_den_r)?;
        let b = rhs.num.checked_mul(self_den_r)?;
        let num = a.checked_add(b)?;
        let den = self_den_r.checked_mul(rhs.den)?;
        Self::from_parts(num, den)
    }

    fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.checked_add(Self {
            num: rhs.num.checked_neg()?,
            den: rhs.den,
        })
    }

    fn checked_mul(self, rhs: Self) -> Option<Self> {
        if self.is_zero() || rhs.is_zero() {
            return Some(Self::ZERO);
        }
        let g1 = i128::try_from(gcd_u128(self.num.unsigned_abs(), rhs.den.unsigned_abs())).ok()?;
        let g2 = i128::try_from(gcd_u128(rhs.num.unsigned_abs(), self.den.unsigned_abs())).ok()?;
        let num = (self.num / g1).checked_mul(rhs.num / g2)?;
        let den = (self.den / g2).checked_mul(rhs.den / g1)?;
        Self::from_parts(num, den)
    }

    fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.is_zero() {
            return None;
        }
        let inv = Self::from_parts(rhs.den, rhs.num)?;
        self.checked_mul(inv)
    }
}

/// Audit California SMARA `PRC §2207(g)` statutory count floor (`>= 3` mining operations) AND
/// exact rational linear-recovery differencing (`P04-C08`, `ADJ-X2-5`, `FQUARRY-REF-252`, exit 7).
///
/// Uses exact `i128` rational Gauss-Jordan elimination (RREF) over the cell-operation incidence matrix
/// of all totals that share operations, whatever their `scope_key`. By linear algebra, an unknown
/// operation `x_k` is linearly recoverable from the published + candidate cells and
/// `known_single_operations` iff the unique RREF contains a unit row `e_k` (exactly one non-zero
/// entry). Catches:
/// - Published 3-operation total (`90`) minus two independently known operations (`35`, `25`);
/// - Pairwise nested/sequential differences (`{1,2,3}` and `{1,2,3,4}`);
/// - Non-nested linear combinations (`U={1..7}`, `A={1..4}`, `B={4..7}` => `op4 = A + B - U`);
/// - Multi-cell rational combinations (`A={1,2,3}`, `B={1,4,5}`, `C={2,3,4,5}` => `op1 = (A+B-C)/2`).
///
/// Fails closed with `FQUARRY-REF-252` on recovery, budget overflow (`>128` ops or `>256` cells),
/// or exact-arithmetic overflow.
pub fn audit_ca_prc_2207g_differencing(
    corpus_id: &str,
    prior_released_cells: &[OperationAggregateCell],
    candidate_cells: &[OperationAggregateCell],
    known_single_operations: &BTreeMap<String, i128>,
) -> Result<(), DataContractError> {
    // 1. Direct statutory >= 3 mining operations floor on every candidate cell.
    for cell in candidate_cells {
        if cell.operation_ids.len() < usize::from(CA_PRC_2207G_MIN_OPERATIONS) {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "ca_prc_2207g_below_min_operations",
                format!(
                    "CA PRC §2207(g) cell `{}` covers {} mining operation(s); statutory minimum is {}",
                    cell.cell_id,
                    cell.operation_ids.len(),
                    CA_PRC_2207G_MIN_OPERATIONS
                ),
                format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                None,
            ));
        }
    }

    // 2. Group the totals by the unknown operations that they share, directly or through other totals. Only
    //    totals of one group can be combined. `scope_key` does not separate them: a county's total and its
    //    state's total differ by the rest of the state (INV-DATA-2, nested releases).
    let mut groups: Vec<(BTreeSet<&str>, Vec<&OperationAggregateCell>)> = Vec::new();
    for cell in prior_released_cells.iter().chain(candidate_cells) {
        let mut unknown: BTreeSet<&str> = cell
            .operation_ids
            .iter()
            .map(String::as_str)
            .filter(|op| !known_single_operations.contains_key(*op))
            .collect();
        if unknown.is_empty() {
            continue;
        }
        if unknown.len() == 1 {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "ca_prc_2207g_differencing_recovery",
                format!(
                    "CA PRC §2207(g) subtraction/differencing audit in scope `{}` cell `{}` isolates single operation `{}`",
                    cell.scope_key,
                    cell.cell_id,
                    unknown.into_iter().collect::<String>()
                ),
                format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                None,
            ));
        }
        let mut cells = Vec::new();
        groups.retain_mut(|(operations, members)| {
            let apart = operations.is_disjoint(&unknown);
            if !apart {
                unknown.append(operations);
                cells.append(members);
            }
            apart
        });
        cells.push(cell);
        groups.push((unknown, cells));
    }

    // 3. Exact rational RREF over each group.
    for (unknown_ops_set, active_cells) in groups {
        let scopes: BTreeSet<&str> = active_cells.iter().map(|c| c.scope_key.as_str()).collect();
        let scope = scopes.into_iter().collect::<Vec<_>>().join("` and `");
        if unknown_ops_set.len() > MAX_RREF_UNKNOWN_OPS || active_cells.len() > MAX_RREF_CELLS {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "ca_prc_2207g_differencing_budget_exceeded",
                format!(
                    "CA PRC §2207(g) differencing audit in scope `{scope}` exceeds exact RREF budget ({} ops > {MAX_RREF_UNKNOWN_OPS} or {} cells > {MAX_RREF_CELLS}); failing closed",
                    unknown_ops_set.len(),
                    active_cells.len()
                ),
                format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                None,
            ));
        }

        let unknown_ops: Vec<&str> = unknown_ops_set.into_iter().collect();
        let col_index: BTreeMap<&str, usize> = unknown_ops
            .iter()
            .enumerate()
            .map(|(i, op)| (*op, i))
            .collect();
        let num_cols = unknown_ops.len();
        let num_rows = active_cells.len();

        let mut matrix: Vec<Vec<Rat>> = Vec::with_capacity(num_rows);
        for cell in &active_cells {
            let mut row = vec![Rat::ZERO; num_cols];
            for op in &cell.operation_ids {
                if let Some(&col) = col_index.get(op.as_str()) {
                    row[col] = Rat::ONE;
                }
            }
            matrix.push(row);
        }

        // Exact Gauss-Jordan elimination to Reduced Row Echelon Form (RREF).
        let mut pivot_row = 0usize;
        for col in 0..num_cols {
            if pivot_row >= num_rows {
                break;
            }
            let Some(found) = (pivot_row..num_rows).find(|&r| !matrix[r][col].is_zero()) else {
                continue;
            };
            matrix.swap(pivot_row, found);
            let pivot_val = matrix[pivot_row][col];
            for cell_val in &mut matrix[pivot_row][col..num_cols] {
                *cell_val = cell_val.checked_div(pivot_val).ok_or_else(|| {
                    DataContractError::new(
                        FQUARRY_REF_252,
                        7,
                        "G-DATA-CONF",
                        "ca_prc_2207g_rref_overflow",
                        format!("exact rational RREF overflow in scope `{scope}`; failing closed"),
                        format!(
                            "fquarry data license-check --corpus {corpus_id} --check-joint-diff"
                        ),
                        None,
                    )
                })?;
            }
            // The pivot row is fixed while the other rows are eliminated against it.
            let pivot_tail = matrix[pivot_row][col..num_cols].to_vec();
            for (r, row) in matrix.iter_mut().enumerate() {
                if r == pivot_row || row[col].is_zero() {
                    continue;
                }
                let factor = row[col];
                for (cell, &pivot_cell) in row[col..num_cols].iter_mut().zip(&pivot_tail) {
                    let prod = factor.checked_mul(pivot_cell).ok_or_else(|| {
                        DataContractError::new(
                            FQUARRY_REF_252,
                            7,
                            "G-DATA-CONF",
                            "ca_prc_2207g_rref_overflow",
                            format!(
                                "exact rational RREF overflow in scope `{scope}`; failing closed"
                            ),
                            format!(
                                "fquarry data license-check --corpus {corpus_id} --check-joint-diff"
                            ),
                            None,
                        )
                    })?;
                    *cell = cell.checked_sub(prod).ok_or_else(|| {
                        DataContractError::new(
                            FQUARRY_REF_252,
                            7,
                            "G-DATA-CONF",
                            "ca_prc_2207g_rref_overflow",
                            format!(
                                "exact rational RREF overflow in scope `{scope}`; failing closed"
                            ),
                            format!(
                                "fquarry data license-check --corpus {corpus_id} --check-joint-diff"
                            ),
                            None,
                        )
                    })?;
                }
            }
            pivot_row += 1;
        }

        // Theorem: unit vector `e_k` lies in `rowspace(M)` over Q iff RREF(M) has a weight-1 row at col k.
        for row in &matrix[..pivot_row] {
            let mut non_zero_col: Option<usize> = None;
            let mut count = 0usize;
            for (c, val) in row.iter().enumerate() {
                if !val.is_zero() {
                    non_zero_col = Some(c);
                    count += 1;
                    if count > 1 {
                        break;
                    }
                }
            }
            if count == 1
                && let Some(c) = non_zero_col
            {
                return Err(DataContractError::new(
                    FQUARRY_REF_252,
                    7,
                    "G-DATA-CONF",
                    "ca_prc_2207g_linear_differencing_recovery",
                    format!(
                        "CA PRC §2207(g) exact linear-recovery RREF audit in scope `{scope}` isolates single operation `{}`",
                        unknown_ops[c]
                    ),
                    format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                    None,
                ));
            }
        }
    }

    Ok(())
}

/// Refuse a table whose readers could work out a withheld cell, or pin it down too closely, once they
/// have also read every table released earlier over the same source rows (BD-019.09). A table that
/// cannot be audited is not cleared. The refusal names a cell and never a number or a range.
pub fn audit_published_tables(
    corpus_id: &str,
    prior_released_tables: &[PublishedTable],
    candidate_tables: &[PublishedTable],
) -> Result<(), DataContractError> {
    let mut editions: BTreeMap<&str, Vec<&PublishedTable>> = BTreeMap::new();
    for table in prior_released_tables.iter().chain(candidate_tables) {
        editions
            .entry(table.table_id.as_str())
            .or_default()
            .push(table);
    }
    for (table_id, tables) in editions {
        let (reason, message) = match exposed_cell(&tables) {
            Ok(None) => continue,
            Ok(Some((row, col))) => (
                "withheld_cell_exposed",
                format!(
                    "the numbers printed in table `{table_id}` and its earlier releases give away the withheld cell in row {row}, column {col}, counted from 0"
                ),
            ),
            Err(error) => (
                "withheld_cells_not_auditable",
                format!("the withheld cells of table `{table_id}` cannot be audited: {error}"),
            ),
        };
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            reason,
            message,
            format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
            None,
        ));
    }
    Ok(())
}

/// The first withheld cell that these editions of one table give away together.
fn exposed_cell(editions: &[&PublishedTable]) -> Result<Option<(u32, u32)>, RangeError> {
    let withholds = |table: &&PublishedTable| table.cells.iter().flatten().any(Option::is_none);
    let Some((first, others)) = editions.split_first() else {
        return Ok(None);
    };
    if !editions.iter().any(withholds) {
        return Ok(None);
    }
    let table = first.printed()?;
    let mut released: Vec<ReleasedSum> = first.further_sums().collect();
    for other in others {
        other.printed()?;
        if (other.row_totals.len(), other.col_totals.len())
            != (first.row_totals.len(), first.col_totals.len())
        {
            return Err(RangeError::Malformed);
        }
        for (row, (ours, theirs)) in (0_u32..).zip(first.cells.iter().zip(&other.cells)) {
            for (col, pair) in (0_u32..).zip(ours.iter().zip(theirs)) {
                match pair {
                    (Some(a), Some(b)) if a != b => return Err(RangeError::Inconsistent),
                    // One edition prints what the other withholds.
                    (Some(_), None) | (None, Some(_)) => return Ok(Some((row, col))),
                    _ => {}
                }
            }
        }
        released.extend(other.line_totals().chain(other.further_sums()));
    }
    let verdict = table_exposure(&table, &released, ExposureTolerance::REGISTERED)?;
    let exposed = verdict.cells.iter().find(|cell| cell.2 != Exposure::Wide);
    Ok(exposed.map(|&(row, col, _)| (row, col)))
}

/// Audit TOARC Table 2 municipal confidentiality (`>= 3` clients AND `>= 2` reporting tonnage,
/// `E848`, kept strictly distinct from California PRC §2207(g)).
pub fn audit_toarc_municipal_cells(
    corpus_id: &str,
    cells: &[ToarcMunicipalCell],
) -> Result<(), DataContractError> {
    for cell in cells {
        if cell.client_count < u64::from(TOARC_MIN_CLIENTS)
            || cell.reporting_tonnage_count < u64::from(TOARC_MIN_REPORTING)
        {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "toarc_municipal_threshold_breach",
                format!(
                    "TOARC municipality `{}` has {} client(s) and {} reporting tonnage (requires >={} clients and >={} reporting, E848)",
                    cell.municipality,
                    cell.client_count,
                    cell.reporting_tonnage_count,
                    TOARC_MIN_CLIENTS,
                    TOARC_MIN_REPORTING
                ),
                format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                None,
            ));
        }
    }
    Ok(())
}
