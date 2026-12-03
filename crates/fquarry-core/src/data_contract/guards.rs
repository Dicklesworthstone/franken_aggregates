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
//!   `FQUARRY-REF-252`), provenance-tag competition wall (`FQUARRY-REF-701`, field-rename immune),
//!   `DealCleanRoom` (`FQUARRY-REF-462`, disabled until `OPEN-CAP-4`, own-invoice exception),
//!   and `TwinCalibration` compartment isolation (`FQUARRY-REF-460`).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use crate::data_contract::rights::{
    CA_PRC_2207G_MIN_OPERATIONS, ConfidentialityPredicateKind, ConfidentialityPredicateSet,
    DataContractError, FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_253, FQUARRY_REF_264,
    FQUARRY_REF_460, FQUARRY_REF_462, FQUARRY_REF_701, LicenceSet, LicenceTierKey, NoticeBundle,
    TOARC_MIN_CLIENTS, TOARC_MIN_REPORTING,
};
use crate::ids::TenantId;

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

    // 2. T3IsolatedOrFactsOnly forbids raw or expressive redistribution (FQUARRY-REF-264, exit 7).
    if req.licence_set.tiers.contains(&LicenceTierKey::T3) {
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
        if req.verbatim_bytes > req.max_t3_verbatim_bytes {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t3_verbatim_cap_exceeded",
                format!(
                    "verbatim excerpt ({} bytes) exceeds T3 max_verbatim_bytes cap ({})",
                    req.verbatim_bytes, req.max_t3_verbatim_bytes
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
                format!("fquarry data notice --corpus {} --write-notices", req.corpus_id),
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
                    format!("fquarry data notice --corpus {} --write-notices", req.corpus_id),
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
                format!("fquarry data notice --corpus {} --write-notices", req.corpus_id),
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
    pub toarc_cells: &'a [ToarcMunicipalCell],
    pub clean_room_admission: Option<&'a CleanRoomAdmission>,
}

/// Evaluate `G-DATA-CONF` concurrently across EVERY predicate in `ConfidentialityPredicateSet`
/// (`ADR-DATA-03`, `INV-DATA-1`, `INV-DATA-2`, `ADJ-E1-17`, `ADJ-E1-22`, `ADJ-E1-24`).
///
/// Satisfying one predicate NEVER discharges another. Compartment escapes emit their owner's
/// exact code (`FQUARRY-REF-701`, `FQUARRY-REF-460`, `FQUARRY-REF-462`), never `252`.
pub fn evaluate_g_data_conf(req: &ConfCheckRequest<'_>) -> Result<(), DataContractError> {
    // 1. Compartment predicates first (return owner's exact refusal code: 462 / 460, never 252).
    let mut has_admitted_clean_room = false;
    for pred in &req.predicates.artifact_summary {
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
    for pred in &req.predicates.artifact_summary {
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
                        "FQUARRY-REF-265",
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

    Ok(())
}

/// Audit California SMARA `PRC §2207(g)` statutory count floor (`>= 3` mining operations) AND
/// joint-release / complementary-total / sequential-snapshot subtraction differencing (`P04-C08`,
/// `ADJ-X2-5`, `FQUARRY-REF-252`, exit 7).
///
/// Detects ANY subset subtraction isolating a single mining operation's value — including:
/// - Published 3-operation total (`90`) minus two independently known same-scope operations
///   (`35` and `25`) recovering `30`;
/// - Pairwise nested or sequential cell differences `A \ B` of cardinality 1 (`|A \ B| == 1`
///   where `B ⊂ A`, or `|B \ A| == 1` where `A ⊂ B`);
/// - Iterative elimination: once an operation becomes known (either externally or via an
///   earlier difference), subtracting newly known operations from remaining cells until fixed point.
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

    // 2. Group all prior + candidate cells by `scope_key` and run fixed-point subtraction
    //    differencing to catch single-operation recovery across complementary/nested/sequential cells.
    let mut by_scope: BTreeMap<&str, Vec<&OperationAggregateCell>> = BTreeMap::new();
    for cell in prior_released_cells.iter().chain(candidate_cells.iter()) {
        by_scope.entry(cell.scope_key.as_str()).or_default().push(cell);
    }

    for (scope, cells) in by_scope {
        let mut known_ops: BTreeSet<String> = known_single_operations.keys().cloned().collect();
        // Work on remaining unknown operation sets per cell.
        let mut reduced: Vec<(String, BTreeSet<String>)> = cells
            .iter()
            .map(|c| {
                let rem: BTreeSet<String> = c
                    .operation_ids
                    .iter()
                    .filter(|op| !known_ops.contains(*op))
                    .cloned()
                    .collect();
                (c.cell_id.clone(), rem)
            })
            .collect();

        loop {
            let mut progress = false;
            // (a) Check if any single cell reduces to exactly 1 unknown operation (e.g. 90 - 35 - 25 = 30).
            for (cell_id, rem) in &reduced {
                if rem.len() == 1 {
                    let recovered_op = rem.iter().next().expect("len == 1");
                    return Err(DataContractError::new(
                        FQUARRY_REF_252,
                        7,
                        "G-DATA-CONF",
                        "ca_prc_2207g_differencing_recovery",
                        format!(
                            "CA PRC §2207(g) subtraction/differencing audit in scope `{scope}` cell `{cell_id}` isolates single operation `{recovered_op}`"
                        ),
                        format!("fquarry data license-check --corpus {corpus_id} --check-joint-diff"),
                        None,
                    ));
                }
            }

            // (b) Check pairwise subset differences `B ⊂ A` with `|A \ B| == 1` (nested/complementary releases).
            let n = reduced.len();
            let mut newly_discovered = Vec::new();
            for i in 0..n {
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    let (ref id_a, ref set_a) = reduced[i];
                    let (ref id_b, ref set_b) = reduced[j];
                    if !set_b.is_empty() && set_b.is_subset(set_a) {
                        let diff: Vec<&String> = set_a.difference(set_b).collect();
                        if diff.len() == 1 {
                            return Err(DataContractError::new(
                                FQUARRY_REF_252,
                                7,
                                "G-DATA-CONF",
                                "ca_prc_2207g_complementary_differencing",
                                format!(
                                    "CA PRC §2207(g) complementary/nested differencing in scope `{scope}` between `{id_a}` and `{id_b}` isolates single operation `{}`",
                                    diff[0]
                                ),
                                format!(
                                    "fquarry data license-check --corpus {corpus_id} --check-joint-diff"
                                ),
                                None,
                            ));
                        }
                        if diff.len() == 2 && set_b.len() < set_a.len() {
                            let diff_set: BTreeSet<String> =
                                diff.into_iter().cloned().collect();
                            if !reduced.iter().any(|(_, s)| s == &diff_set)
                                && !newly_discovered.iter().any(|(_, s)| s == &diff_set)
                                && reduced.len() + newly_discovered.len() < 128
                            {
                                newly_discovered.push((format!("{id_a}\\{id_b}"), diff_set));
                            }
                        }
                    }
                }
            }
            if !newly_discovered.is_empty() {
                reduced.extend(newly_discovered);
                progress = true;
            }
            // Re-reduce against any known ops.
            for (_, rem) in &mut reduced {
                let before = rem.len();
                rem.retain(|op| !known_ops.contains(op));
                if rem.len() < before {
                    progress = true;
                }
            }
            if !progress {
                break;
            }
            // Keep known_ops untouched unless a single op was isolated (which already returned Err above).
            let _ = &mut known_ops;
        }
    }

    Ok(())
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
