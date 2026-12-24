//! §38.4 persisted S0 rights, confidentiality, notice, and source-record schemas
//! (`BD-019.02`, `ADR-DATA-01`, `ADR-DATA-03`, `INV-DATA-1`, `INV-DATA-2`).
//!
//! Pure and zero-I/O (`#![forbid(unsafe_code)]`, zero `fsqlite` or `asupersync` types).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use crate::ids::{EvidenceCutId, TenantId};
use crate::refusal::{RefusalCode, robot_docs_next_action};
use crate::time::{AvailabilityBound, HalfOpenInterval};

/// Canonical statutory floor for California SMARA annual reports (`PRC §2207(g)`, E883).
/// Statutory constant — never an editable per-source field in `registries/sources.toml`.
pub const CA_PRC_2207G_MIN_OPERATIONS: u8 = 3;
/// Canonical minimum clients floor for TOARC Table 2 municipal reporting (E848).
pub const TOARC_MIN_CLIENTS: u8 = 3;
/// Canonical minimum reporting clients floor for TOARC Table 2 municipal reporting (E848).
pub const TOARC_MIN_REPORTING: u8 = 2;

/// Canonical format identifier for `FMT-DATASRC-1`.
pub const FMT_DATASRC_1: &str = "FMT-DATASRC-1";
/// Canonical format identifier for `FMT-NOTICE-1`.
pub const FMT_NOTICE_1: &str = "FMT-NOTICE-1";

/// Bounded decode/canonicalization budget for data-contract records (4 MiB).
pub const DATA_CONTRACT_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 8 * 1024 * 1024, 32, 32_768);

/// Alias for `PosixNanos` matching §38.4 `DataSourceRecord.retrieved_utc`.
pub type ObservationTime = PosixNanos;

/// Canonical refusal codes emitted by `G-DATA-LIC` and `G-DATA-CONF` (§38.6).
pub const FQUARRY_REF_251: &str = RefusalCode::Ref251.as_str();
pub const FQUARRY_REF_252: &str = RefusalCode::Ref252.as_str();
pub const FQUARRY_REF_253: &str = RefusalCode::Ref253.as_str();
pub const FQUARRY_REF_254: &str = RefusalCode::Ref254.as_str();
pub const FQUARRY_REF_264: &str = RefusalCode::Ref264.as_str();
pub const FQUARRY_REF_460: &str = RefusalCode::Ref460.as_str();
pub const FQUARRY_REF_462: &str = RefusalCode::Ref462.as_str();
pub const FQUARRY_REF_701: &str = RefusalCode::Ref701.as_str();

/// Typed refusal emitted by `fquarry-core::data_contract` rights and confidentiality guards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataContractError {
    pub code: String,
    pub exit_code: u8,
    pub guard: Box<str>,
    pub reason: String,
    pub message: Box<str>,
    pub fix_cmd: Box<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clean_alternative: Option<Box<str>>,
}

impl DataContractError {
    pub fn new(
        code: &'static str,
        exit_code: u8,
        guard: &'static str,
        reason: impl Into<String>,
        message: impl Into<String>,
        fix_cmd: impl Into<String>,
        clean_alternative: Option<String>,
    ) -> Self {
        Self {
            code: code.to_owned(),
            exit_code,
            guard: guard.into(),
            reason: reason.into(),
            message: message.into().into_boxed_str(),
            fix_cmd: fix_cmd.into().into_boxed_str(),
            clean_alternative: clean_alternative.map(String::into_boxed_str),
        }
    }

    /// M0-safe next action argv for `fquarry-wire` envelopes (`INV-SURF-11`).
    ///
    /// For `FQUARRY-REF-701`, `460`, and `462` at M0, returns `fquarry robot-docs refusal <code>`
    /// (`§21.6`, `§38.6`). For `251`/`252`/`253`/`264`, returns the corresponding M0 `fquarry data`
    /// route or `robot-docs refusal` fallback.
    pub fn m0_next_action(&self) -> fquarry_wire::envelope::NextAction {
        let code = self.code.as_str();
        if matches!(code, FQUARRY_REF_701 | FQUARRY_REF_460 | FQUARRY_REF_462)
            && let Some(rc) = RefusalCode::from_code_str(code)
        {
            return robot_docs_next_action(rc);
        }
        let argv: Vec<String> = self.fix_cmd.split_whitespace().map(str::to_owned).collect();
        if argv.len() >= 2 && argv[0] == "fquarry" {
            fquarry_wire::envelope::NextAction {
                argv,
                requires: fquarry_wire::envelope::ScopeKind::PublicRead,
            }
        } else if let Some(rc) = RefusalCode::from_code_str(code) {
            robot_docs_next_action(rc)
        } else {
            fquarry_wire::envelope::NextAction {
                argv: vec![
                    "fquarry".to_owned(),
                    "robot-docs".to_owned(),
                    "refusal".to_owned(),
                    code.to_owned(),
                ],
                requires: fquarry_wire::envelope::ScopeKind::PublicRead,
            }
        }
    }
}

impl fmt::Display for DataContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {}, {}): {}",
            self.code, self.exit_code, self.guard, self.reason, self.message
        )
    }
}

impl std::error::Error for DataContractError {}

/// Four-tier licence taxonomy (§38.4, `ADR-DATA-01`).
///
/// Tagged as `#[serde(tag = "tier", deny_unknown_fields)]` so `registries/m0_week1_mirror.toml`
/// and `registries/sources.toml` decode byte-identically.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tier", deny_unknown_fields)]
pub enum LicenceTier {
    /// T1: Verified U.S. federal work (17 U.S.C. §105, no third-party rights) or CC0.
    T1PublicDomain,
    /// T2: Open attribution/permissive (CC BY 4.0, OGL-CA/ON/BC/AB, StatCan Open,
    /// CDLA-Permissive-2.0, Apache-2.0); export requires deterministic FMT-NOTICE-1 bundle.
    T2OpenAttribution {
        licence_id: String,
        required_notice: String,
        change_note: bool,
    },
    /// T3: Public records without explicit reuse licence, copyrighted/internal-use reports
    /// (CGS MS 52, TOARC, BC Potential), private SEC filings, ASTM/AASHTO facts, oracle lane.
    T3IsolatedOrFactsOnly {
        boundary: IsolationBoundary,
        max_verbatim_bytes: usize,
    },
    /// T4: Banned from ingest/core/derived DBs (ODbL derived DBs, paid series, confidential waybills).
    T4Banned { reason: BanReason },
}

impl LicenceTier {
    pub const fn key(&self) -> LicenceTierKey {
        match self {
            Self::T1PublicDomain => LicenceTierKey::T1,
            Self::T2OpenAttribution { .. } => LicenceTierKey::T2,
            Self::T3IsolatedOrFactsOnly { .. } => LicenceTierKey::T3,
            Self::T4Banned { .. } => LicenceTierKey::T4,
        }
    }

    pub const fn is_banned(&self) -> bool {
        matches!(self, Self::T4Banned { .. })
    }
}

/// Ordered tier key (`T1 < T2 < T3 < T4`; `T4` is absorbing under `INV-DATA-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LicenceTierKey {
    T1,
    T2,
    T3,
    T4,
}

/// Isolation boundary for `T3IsolatedOrFactsOnly` sources (§38.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum IsolationBoundary {
    FactsOnlyNoRawExport,
    SubprocessOnly,
    OracleLaneTransferred,
}

/// Prohibition reason for `T4Banned` sources (§38.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BanReason {
    /// OSM ODbL (E763), Overture Base/Buildings/Transport (E765).
    ShareAlikeDatabaseTaint,
    /// Dodge, ConstructConnect, Fastmarkets, Regrid, AggFlow, Bruno.
    PaidProprietarySeries,
    /// CA PRC §2207(g) <3-operation / differencing recovery (E883).
    StatutoryConfidentiality,
    /// Non-public competitor price/quote/capacity input (INV-P8).
    AntitrustCompetitorData,
    /// Raw redistribution of TOARC (E849), CGS MS 52 (E885), BC Potential.
    AccessOnlyOrInternalUseRaw,
}

/// Explicit endpoint status semantics (§38.4, `ADR-DATA-02`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EndpointStatus {
    Live,
    ArchivedSubstitute,
    Unavailable,
}

/// Typed opaque reference strings used in `ConfidentialityPredicate` (§38.4).
macro_rules! contract_ref_type {
    ($($name:ident),+ $(,)?) => {
        $(
            #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
            #[serde(transparent)]
            pub struct $name(pub String);

            impl $name {
                pub fn new(v: impl Into<String>) -> Result<Self, DataContractError> {
                    let s = v.into();
                    if s.trim().is_empty() || s.len() > 256 || s.chars().any(char::is_control) {
                        return Err(DataContractError::new(
                            FQUARRY_REF_252,
                            7,
                            "G-DATA-CONF",
                            "invalid_reference",
                            format!("{} must be non-empty, <=256 bytes, without control chars", stringify!($name)),
                            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                            None,
                        ));
                    }
                    Ok(Self(s))
                }

                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }
        )+
    };
}

contract_ref_type! {
    LeadAgencyGroupingRef,
    ToarcGroupingRuleRef,
    CompartmentId,
    DealCleanRoomRef,
    SupportScopeRef,
    PredicateScopeRef,
    AuthorityInstrumentRef,
    ReleaseContextRef,
    ColumnOrRecordLocator,
    MeasurementNodeRef,
    MeasurementGroupId,
    ResidualDecompositionRef,
}

/// Typed confidentiality predicate kind (§38.4, `ADR-DATA-03`, `ADJ-E1-17`).
///
/// Notice neither `CaPrc2207g` nor `ToarcMunicipal` carries a mutable count floor or
/// differencing toggle: statutory floors are fixed constants (`CA_PRC_2207G_MIN_OPERATIONS`,
/// `TOARC_MIN_CLIENTS`, `TOARC_MIN_REPORTING`) and differencing always runs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum ConfidentialityPredicateKind {
    CaPrc2207g {
        lead_agency_grouping: LeadAgencyGroupingRef,
    },
    ToarcMunicipal {
        grouping: ToarcGroupingRuleRef,
    },
    AgencySuppression {
        code: String,
    },
    PiiStripRequired,
    TenantOperatorOnly {
        tenant_id: TenantId,
        compartment: CompartmentId,
    },
    DealCleanRoom {
        clean_room: DealCleanRoomRef,
    },
}

/// Single compositional confidentiality predicate (`ADJ-E1-17`: never an ordinal "strictest wins").
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfidentialityPredicate {
    pub kind: ConfidentialityPredicateKind,
    pub support: SupportScopeRef,
    pub applicability: PredicateScopeRef,
    pub authority: AuthorityInstrumentRef,
    pub release_context: ReleaseContextRef,
}

/// Canonical confidentiality conjunction (`ADR-DATA-03`, `INV-DATA-1`, `ADJ-E1-17`).
///
/// - Joining two inputs takes the exact set union of predicates (commutative, associative,
///   idempotent in join order).
/// - Satisfying one predicate (e.g. stripping PII) NEVER discharges another (`TenantOperatorOnly`).
/// - Narrowing any predicate requires an explicit versioned `revision_witness` digest.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfidentialityPredicateSet {
    pub artifact_summary: BTreeSet<ConfidentialityPredicate>,
    pub scoped_predicates: BTreeMap<ColumnOrRecordLocator, BTreeSet<ConfidentialityPredicate>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_witness: Option<WireDigest>,
}

impl ConfidentialityPredicateSet {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn with_artifact_predicate(mut self, predicate: ConfidentialityPredicate) -> Self {
        self.artifact_summary.insert(predicate);
        self
    }

    pub fn insert_scoped(
        &mut self,
        locator: ColumnOrRecordLocator,
        predicate: ConfidentialityPredicate,
    ) {
        self.artifact_summary.insert(predicate.clone());
        self.scoped_predicates
            .entry(locator)
            .or_default()
            .insert(predicate);
    }

    /// Complete predicate conjunction covering both `artifact_summary` and every entry of
    /// `scoped_predicates` (`ADR-DATA-03`, `ADJ-E1-17`).
    ///
    /// Guards iterate over `all_predicates()` so a deserialized or manually constructed
    /// `ConfidentialityPredicateSet` can never hide a predicate inside `scoped_predicates`.
    pub fn all_predicates(&self) -> BTreeSet<ConfidentialityPredicate> {
        let mut all = self.artifact_summary.clone();
        for preds in self.scoped_predicates.values() {
            all.extend(preds.iter().cloned());
        }
        all
    }

    /// Enforce the structural invariant `scoped_predicates ⊆ artifact_summary` (`ADR-DATA-03`).
    pub fn validate(&self) -> Result<(), DataContractError> {
        for (locator, preds) in &self.scoped_predicates {
            for pred in preds {
                if !self.artifact_summary.contains(pred) {
                    return Err(DataContractError::new(
                        FQUARRY_REF_252,
                        7,
                        "G-DATA-CONF",
                        "scoped_predicate_missing_from_summary",
                        format!(
                            "ConfidentialityPredicateSet scoped locator `{}` carries predicate `{:?}` absent from artifact_summary",
                            locator.as_str(),
                            pred.kind
                        ),
                        "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                        None,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Order-invariant commutative, associative, idempotent set union (`INV-DATA-1`, `ADJ-E1-17`).
    pub fn join(&self, other: &Self) -> Self {
        let mut artifact_summary = self.artifact_summary.clone();
        artifact_summary.extend(other.artifact_summary.iter().cloned());

        let mut scoped_predicates = self.scoped_predicates.clone();
        for (loc, preds) in &other.scoped_predicates {
            scoped_predicates
                .entry(loc.clone())
                .or_default()
                .extend(preds.iter().cloned());
        }

        // Joining preserves predicates monotonically; revision_witness is only carried if identical.
        let revision_witness = match (&self.revision_witness, &other.revision_witness) {
            (Some(a), Some(b)) if a == b => Some(a.clone()),
            _ => None,
        };

        Self {
            artifact_summary,
            scoped_predicates,
            revision_witness,
        }
    }

    /// Narrow this predicate set to `target` ONLY when an explicit versioned scope/authority
    /// `revision_witness` is supplied; otherwise refuse `FQUARRY-REF-252` (exit 7, `ADJ-E1-17`).
    pub fn narrow(
        &self,
        target: &Self,
        revision_witness: Option<WireDigest>,
    ) -> Result<Self, DataContractError> {
        let removes_artifact = !self.artifact_summary.is_subset(&target.artifact_summary);
        let removes_scoped = self.scoped_predicates.iter().any(|(loc, preds)| {
            target
                .scoped_predicates
                .get(loc)
                .is_none_or(|t_preds| !preds.is_subset(t_preds))
        });

        if (removes_artifact || removes_scoped) && revision_witness.is_none() {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "predicate_narrowing_without_revision",
                "narrowing any predicate in ConfidentialityPredicateSet requires an explicit versioned scope/authority revision_witness (ADJ-E1-17)",
                "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                None,
            ));
        }

        let mut narrowed = target.clone();
        narrowed.revision_witness = revision_witness;
        narrowed.validate()?;
        Ok(narrowed)
    }

    /// Canonical BLAKE3-256 digest of the RFC 8785 JCS encoding of this predicate set.
    pub fn canonical_digest(&self) -> Result<WireDigest, DataContractError> {
        let bytes = to_jcs_bytes(self, DATA_CONTRACT_BUDGET).map_err(|e| {
            DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "predicate_encode_failed",
                format!("failed to canonicalize ConfidentialityPredicateSet: {e}"),
                "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                None,
            )
        })?;
        Ok(blake3_domain_digest(
            "fquarry.data_contract.predicate_set.v1",
            &bytes,
        ))
    }
}

/// Record-level attribution notice entry (`FMT-NOTICE-1`, §38.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeEntry {
    pub source_id: String,
    pub record_licence_id: String,
    pub attribution_text: String,
    pub terms_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_note: Option<String>,
}

/// Authoritative source grant reference binding source/cut, purpose, recipient, artifact
/// class, validity window, and captured terms digest (`ADR-DATA-01`, P04-C15).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceGrantRef {
    pub grant_id: String,
    pub source_id: String,
    pub cut_id: EvidenceCutId,
    pub artifact_class: String,
    pub purpose: String,
    pub recipient: String,
    pub valid_start_ns: PosixNanos,
    pub valid_end_ns: PosixNanos,
    pub terms_sha256: String,
}

/// Returns `true` iff `s` is a canonical 64-character lowercase hexadecimal digest
/// that is NOT the all-zero placeholder digest (`ADR-DATA-01`).
pub fn is_valid_non_zero_64_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && s.bytes().any(|b| b != b'0')
}

impl SourceGrantRef {
    pub fn covers(
        &self,
        source_id: &str,
        artifact_class: &str,
        purpose: &str,
        recipient: &str,
        access_time: PosixNanos,
    ) -> bool {
        !self.grant_id.trim().is_empty()
            && is_valid_non_zero_64_hex(&self.terms_sha256)
            && self.valid_start_ns < self.valid_end_ns
            && self.source_id == source_id
            && self.artifact_class == artifact_class
            && self.purpose == purpose
            && self.recipient == recipient
            && access_time >= self.valid_start_ns
            && access_time < self.valid_end_ns
    }
}

/// Monotone union of licence tiers, `T3` isolation boundaries and verbatim byte caps,
/// per-record notices, and source grants (`INV-DATA-1`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicenceSet {
    pub tiers: BTreeSet<LicenceTierKey>,
    #[serde(default)]
    pub t3_boundaries: BTreeSet<IsolationBoundary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_t3_max_verbatim_bytes: Option<usize>,
    pub notices: Vec<NoticeEntry>,
    pub grants: BTreeSet<SourceGrantRef>,
}

impl LicenceSet {
    pub fn empty() -> Self {
        Self::default()
    }

    /// Construct a `LicenceSet` from a single source tier, refusing `T4Banned` at the
    /// constructor (`FQUARRY-REF-251`, exit 7, `ADR-DATA-01`, `G-DATA-LIC`).
    pub fn try_from_source(
        source_id: &str,
        tier: &LicenceTier,
        terms_url: &str,
        grants: Vec<SourceGrantRef>,
        clean_alternative: Option<String>,
    ) -> Result<Self, DataContractError> {
        if let LicenceTier::T4Banned { reason } = tier {
            let alt = clean_alternative
                .unwrap_or_else(|| "NTAD/TIGER/3DEP/NLCD or Overture Places (T1/T2)".to_owned());
            return Err(DataContractError::new(
                FQUARRY_REF_251,
                7,
                "G-DATA-LIC",
                format!("t4_banned_{reason:?}"),
                format!(
                    "source `{source_id}` is T4Banned ({reason:?}) and cannot enter ingest, core, or derived exports; clean alternative: {alt}"
                ),
                format!("fquarry data license-check --source {source_id} --show-clean-alternative"),
                Some(alt),
            ));
        }
        let mut tiers = BTreeSet::new();
        tiers.insert(tier.key());
        let mut t3_boundaries = BTreeSet::new();
        let mut min_t3_max_verbatim_bytes = None;
        let mut notices = Vec::new();
        match tier {
            LicenceTier::T2OpenAttribution {
                licence_id,
                required_notice,
                change_note,
            } => {
                notices.push(NoticeEntry {
                    source_id: source_id.to_owned(),
                    record_licence_id: licence_id.clone(),
                    attribution_text: required_notice.clone(),
                    terms_url: terms_url.to_owned(),
                    change_note: change_note
                        .then(|| "Modified/derived for FrankenAggregates".to_owned()),
                });
            }
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes,
            } => {
                t3_boundaries.insert(*boundary);
                min_t3_max_verbatim_bytes = Some(*max_verbatim_bytes);
            }
            LicenceTier::T1PublicDomain | LicenceTier::T4Banned { .. } => {}
        }
        let mut set = Self {
            tiers,
            t3_boundaries,
            min_t3_max_verbatim_bytes,
            notices,
            grants: grants.into_iter().collect(),
        };
        set.canonicalize_notices();
        Ok(set)
    }

    /// Ensure `notices` are canonically sorted and deduplicated so `join` and `FMT-NOTICE-1`
    /// generation are strictly order-invariant.
    pub fn canonicalize_notices(&mut self) {
        self.notices.sort();
        self.notices.dedup();
    }

    /// Commutative, associative, idempotent monotone union (`INV-DATA-1`).
    ///
    /// Preserves `T4` if present on either side so `T4Banned` remains absorbing when checked
    /// by `G-DATA-LIC`, unions all `T3` isolation boundaries, and takes the monotone minimum of
    /// `max_verbatim_bytes`.
    pub fn join(&self, other: &Self) -> Self {
        let mut tiers = self.tiers.clone();
        tiers.extend(other.tiers.iter().copied());
        let mut t3_boundaries = self.t3_boundaries.clone();
        t3_boundaries.extend(other.t3_boundaries.iter().copied());
        let min_t3_max_verbatim_bytes = match (
            self.min_t3_max_verbatim_bytes,
            other.min_t3_max_verbatim_bytes,
        ) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) | (None, Some(a)) => Some(a),
            (None, None) => None,
        };
        let mut notices = self.notices.clone();
        notices.extend(other.notices.iter().cloned());
        let mut grants = self.grants.clone();
        grants.extend(other.grants.iter().cloned());
        let mut out = Self {
            tiers,
            t3_boundaries,
            min_t3_max_verbatim_bytes,
            notices,
            grants,
        };
        out.canonicalize_notices();
        out
    }

    /// Effective ceiling tier (`T4` absorbing > `T3` > `T2` > `T1`).
    pub fn ceiling(&self) -> Option<LicenceTierKey> {
        self.tiers.iter().next_back().copied()
    }
}

/// Deterministic `FMT-NOTICE-1` bundle containing `NOTICE.txt`, record-level JSON
/// attribution map, bound recipient, and canonical BLAKE3 digest (§38.4, App. F.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeBundle {
    pub format: String,
    pub corpus_id: String,
    pub recipient: String,
    pub notice_txt: String,
    pub attribution_map_json: String,
    pub entries: Vec<NoticeEntry>,
    pub bundle_digest: WireDigest,
}

impl NoticeBundle {
    /// Deterministically generate an `FMT-NOTICE-1` bundle for a `LicenceSet` and recipient.
    ///
    /// Order-invariant: any permutation of `licence_set.notices` produces byte-identical
    /// `notice_txt`, `attribution_map_json`, and `bundle_digest`.
    pub fn build(
        corpus_id: impl Into<String>,
        recipient: impl Into<String>,
        licence_set: &LicenceSet,
    ) -> Result<Self, DataContractError> {
        let corpus_id = corpus_id.into();
        let recipient = recipient.into();
        if recipient.trim().is_empty() {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "missing_notice_recipient",
                "FMT-NOTICE-1 bundle requires an explicit bound recipient",
                format!("fquarry data notice --corpus {corpus_id} --write-notices"),
                None,
            ));
        }
        let mut entries = licence_set.notices.clone();
        entries.sort();
        entries.dedup();

        if licence_set.tiers.contains(&LicenceTierKey::T2) && entries.is_empty() {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "missing_t2_notice_entries",
                format!(
                    "FMT-NOTICE-1 bundle for T2OpenAttribution corpus `{corpus_id}` cannot be empty"
                ),
                format!("fquarry data notice --corpus {corpus_id} --write-notices"),
                None,
            ));
        }

        // Validate every T2 notice carries non-empty source_id, record_licence_id, attribution_text, terms_url.
        for entry in &entries {
            if entry.source_id.trim().is_empty()
                || entry.record_licence_id.trim().is_empty()
                || entry.attribution_text.trim().is_empty()
                || entry.terms_url.trim().is_empty()
            {
                return Err(DataContractError::new(
                    FQUARRY_REF_253,
                    7,
                    "G-DATA-LIC",
                    "incomplete_notice_entry",
                    format!(
                        "FMT-NOTICE-1 notice entry for source `{}` is missing licence id, attribution text, or terms_url",
                        entry.source_id
                    ),
                    format!("fquarry data notice --corpus {corpus_id} --write-notices"),
                    None,
                ));
            }
        }

        let mut txt = String::new();
        txt.push_str("# FrankenAggregates FMT-NOTICE-1 Attribution Notice\n");
        txt.push_str(&format!("corpus_id: {corpus_id}\n"));
        txt.push_str(&format!("recipient: {recipient}\n"));
        txt.push_str(&format!("entry_count: {}\n\n", entries.len()));
        for entry in &entries {
            txt.push_str(&format!(
                "- source_id: {}\n  licence_id: {}\n  attribution: {}\n  terms_url: {}\n",
                entry.source_id, entry.record_licence_id, entry.attribution_text, entry.terms_url
            ));
            if let Some(ref note) = entry.change_note {
                txt.push_str(&format!("  change_note: {note}\n"));
            }
        }

        #[derive(Serialize)]
        struct AttributionMap<'a> {
            format: &'static str,
            corpus_id: &'a str,
            recipient: &'a str,
            entries: &'a [NoticeEntry],
        }
        let map_bytes = to_jcs_bytes(
            &AttributionMap {
                format: FMT_NOTICE_1,
                corpus_id: &corpus_id,
                recipient: &recipient,
                entries: &entries,
            },
            DATA_CONTRACT_BUDGET,
        )
        .map_err(|e| {
            DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "notice_map_encode_failed",
                format!("failed to encode FMT-NOTICE-1 attribution map: {e}"),
                format!("fquarry data notice --corpus {corpus_id} --write-notices"),
                None,
            )
        })?;
        let attribution_map_json = String::from_utf8(map_bytes.clone()).map_err(|_| {
            DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "notice_utf8_failed",
                "FMT-NOTICE-1 map is not UTF-8",
                format!("fquarry data notice --corpus {corpus_id} --write-notices"),
                None,
            )
        })?;

        let mut preimage = Vec::with_capacity(txt.len() + map_bytes.len() + 1);
        preimage.extend_from_slice(txt.as_bytes());
        preimage.push(0);
        preimage.extend_from_slice(&map_bytes);
        let bundle_digest =
            blake3_domain_digest("fquarry.data_contract.fmt_notice_1.v1", &preimage);

        Ok(Self {
            format: FMT_NOTICE_1.to_owned(),
            corpus_id,
            recipient,
            notice_txt: txt,
            attribution_map_json,
            entries,
            bundle_digest,
        })
    }

    /// Re-verify bundle digest and bound recipient; any tampering or changed recipient
    /// refuses `FQUARRY-REF-253` (exit 7, GATE-DATA-01).
    pub fn verify_for_recipient(
        &self,
        expected_recipient: &str,
        required_licence_set: &LicenceSet,
    ) -> Result<(), DataContractError> {
        if self.format != FMT_NOTICE_1 {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "invalid_notice_format",
                "expected FMT-NOTICE-1 notice bundle",
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    self.corpus_id
                ),
                None,
            ));
        }
        if self.recipient != expected_recipient {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "notice_recipient_changed",
                format!(
                    "FMT-NOTICE-1 bundle is bound to recipient `{}`, refused for changed recipient `{expected_recipient}`",
                    self.recipient
                ),
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    self.corpus_id
                ),
                None,
            ));
        }
        if required_licence_set.tiers.contains(&LicenceTierKey::T2) && self.entries.is_empty() {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "empty_t2_notice_bundle",
                format!(
                    "FMT-NOTICE-1 bundle for T2OpenAttribution corpus `{}` must contain at least one attribution entry",
                    self.corpus_id
                ),
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    self.corpus_id
                ),
                None,
            ));
        }
        let recomputed = Self::build(
            &self.corpus_id,
            &self.recipient,
            &LicenceSet {
                tiers: BTreeSet::new(),
                t3_boundaries: BTreeSet::new(),
                min_t3_max_verbatim_bytes: None,
                notices: self.entries.clone(),
                grants: BTreeSet::new(),
            },
        )?;
        if recomputed.bundle_digest != self.bundle_digest
            || recomputed.notice_txt != self.notice_txt
            || recomputed.attribution_map_json != self.attribution_map_json
        {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "notice_digest_mismatch",
                "FMT-NOTICE-1 bundle digest or bytes do not match canonical entries",
                format!(
                    "fquarry data notice --corpus {} --write-notices",
                    self.corpus_id
                ),
                None,
            ));
        }
        let present: BTreeSet<&NoticeEntry> = self.entries.iter().collect();
        for needed in &required_licence_set.notices {
            if !present.contains(needed) {
                return Err(DataContractError::new(
                    FQUARRY_REF_253,
                    7,
                    "G-DATA-LIC",
                    "missing_required_notice",
                    format!(
                        "FMT-NOTICE-1 bundle is missing required attribution for source `{}` ({})",
                        needed.source_id, needed.record_licence_id
                    ),
                    format!(
                        "fquarry data notice --corpus {} --write-notices",
                        self.corpus_id
                    ),
                    None,
                ));
            }
        }
        Ok(())
    }
}

/// Native unit basis specification carried by `DataSourceRecord` (§38.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitBasisSpec {
    St,
    Mt,
    SourceTonUnverified,
    Cy,
    UsdPerSt,
    UsdPerMt,
    Index,
    Count,
    Hours,
}

/// Source observation class (§38.4, `ADJ-E1-23`; never widens the source's own support).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SourceObservationClass {
    PublisherSeries,
    IssuerCompanyMetric,
    IssuerSummaryReserveTable,
    IssuerPropertyDisclosure,
    IssuerSelectionStatement,
    ContractMeasurand,
}

/// Typed measurement-lineage edge role (§38.4, `ADR-DATA-04`, `ADJ-E1-21`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LineageRole {
    ExactArithmeticDependency,
    EstimatorInput,
    SharedMeasurementError,
    SharedSamplingUnit,
    CommonPhysicalDriver,
    MetadataOnly,
}

/// Typed directed measurement-lineage edge (§38.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineageEdge {
    pub target: MeasurementNodeRef,
    pub role: LineageRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<WireDigest>,
}

/// Measurement lineage declaration for a series field (`ADR-DATA-04`, `KA-AGG-33`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementLineage {
    pub field: MeasurementNodeRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measurement_group: Option<MeasurementGroupId>,
    pub edges: Vec<LineageEdge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual_witness: Option<ResidualDecompositionRef>,
    pub ancestry_complete: bool,
}

/// Admitted data-source snapshot record (`FMT-DATASRC-1`, §38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataSourceRecord {
    pub source_id: String,
    pub canonical_url: String,
    pub publisher: String,
    pub snapshot_receipt: WireDigest,
    pub valid_range: HalfOpenInterval,
    pub first_available: AvailabilityBound,
    pub retrieved_utc: ObservationTime,
    pub content_sha256: [u8; 32],
    pub terms_url: String,
    pub terms_sha256: [u8; 32],
    pub vintage_tag: String,
    pub is_observation: bool,
    pub observation_class: SourceObservationClass,
    pub measurement_lineage: Vec<MeasurementLineage>,
    pub unit_native: UnitBasisSpec,
    pub licence: LicenceTier,
    pub grants: Vec<SourceGrantRef>,
    pub confidentiality: ConfidentialityPredicateSet,
    pub dialect_id: String,
    pub health_body_canary: String,
}

/// Domain-separated BLAKE3-256 digest helper for `data_contract`.
pub fn blake3_domain_digest(domain: &str, bytes: &[u8]) -> WireDigest {
    let mut hasher = blake3::Hasher::new();
    let len = u64::try_from(domain.len()).unwrap_or(u64::MAX);
    hasher.update(&len.to_be_bytes());
    hasher.update(domain.as_bytes());
    hasher.update(bytes);
    WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .expect("BLAKE3 produces canonical 64-char hex")
}
