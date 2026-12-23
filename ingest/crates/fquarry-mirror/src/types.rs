//! Owned §38.4 mirror types, refusal taxonomy, snapshot-lane time bounds, and digest helpers.
//!
//! No-claim boundary: `fquarry-mirror` captures and verifies raw public-data bytes and
//! produces `PassSelfVerified` producer audits only. It never issues independent `Pass`
//! gate verdicts (`fquarry-verify` owns `Pass`) and never fabricates availability bounds
//! from host wall-clock timestamps (`ADR-DATA-07`, `INV-P4`).

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};
use std::fmt;

/// Maximum admitted HTTP payload size per fetch (§38.4 `TooLarge`). It equals the archive limit of `fquarry-ingest`:
/// a larger capture could not be read. The largest Week-1 file is `MinesProdQuarterly.zip`, about 54 MB (R6a).
pub const MAX_FETCH_BYTES: u64 = 64 * 1024 * 1024;

/// 32-byte SHA-256 digest serialized canonically as 64 lowercase hexadecimal characters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest(pub [u8; 32]);

impl Digest {
    /// Compute SHA-256 over raw bytes.
    pub fn sha256(bytes: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        let out = hasher.finalize();
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&out);
        Self(arr)
    }

    /// Lowercase 64-char hex string.
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    /// Parse a strict 64-char lowercase or uppercase hex string into a 32-byte digest.
    pub fn from_hex(s: &str) -> Result<Self, MirrorError> {
        if s.len() != 64 {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!(
                    "expected 64-character sha256 hex digest, got {} bytes",
                    s.len()
                ),
            ));
        }
        let decoded = hex::decode(s).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("invalid hex digest: {e}"),
            )
        })?;
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&decoded);
        Ok(Self(arr))
    }

    /// Raw 32-byte array.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Digest({})", self.to_hex())
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl Serialize for Digest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Digest::from_hex(&s).map_err(serde::de::Error::custom)
    }
}

/// Serde helper for `[u8; 32]` fields (`content_sha256`, `terms_sha256`) encoded as canonical
/// 64-character lowercase hex strings in JSON/TOML.
pub mod hex32 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 32], D::Error> {
        let s = String::deserialize(deserializer)?;
        if s.len() != 64 {
            return Err(serde::de::Error::custom(format!(
                "expected 64-char sha256 hex string, got {} chars",
                s.len()
            )));
        }
        let decoded = hex::decode(&s).map_err(serde::de::Error::custom)?;
        let mut out = [0u8; 32];
        out.copy_from_slice(&decoded);
        Ok(out)
    }
}

/// Licence tier taxonomy (§38.4, App. E.1). Canonical Rust owner in `main` is
/// `fquarry-core::data_contract` (BD-019.02); ingest mirrors the exact FMT-DATASRC-1 wire shape.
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

/// Isolation boundary for `T3IsolatedOrFactsOnly` sources (§38.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolationBoundary {
    FactsOnlyNoRawExport,
    SubprocessOnly,
    OracleLaneTransferred,
}

/// Prohibition reason for `T4Banned` sources (§38.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BanReason {
    ShareAlikeDatabaseTaint,
    PaidProprietarySeries,
    StatutoryConfidentiality,
    AntitrustCompetitorData,
    AccessOnlyOrInternalUseRaw,
}

/// Explicit endpoint status semantics (§38.4, ADR-DATA-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndpointStatus {
    Live,
    ArchivedSubstitute,
    Unavailable,
}

impl EndpointStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            EndpointStatus::Live => "Live",
            EndpointStatus::ArchivedSubstitute => "ArchivedSubstitute",
            EndpointStatus::Unavailable => "Unavailable",
        }
    }
}

/// Per-attempt mirror receipt owned by `fquarry-mirror` (§38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorReceipt {
    pub source_id: String,
    pub requested_url: String,
    pub attempted_utc: i64,
    pub http_status: Option<u16>,
    pub outcome: MirrorOutcome,
}

impl MirrorReceipt {
    /// Endpoint status corresponding to this receipt's outcome.
    pub fn endpoint_status(&self) -> EndpointStatus {
        match &self.outcome {
            MirrorOutcome::Live(_) => EndpointStatus::Live,
            MirrorOutcome::ArchivedSubstitute { .. } => EndpointStatus::ArchivedSubstitute,
            MirrorOutcome::Unavailable { .. } => EndpointStatus::Unavailable,
        }
    }

    /// Borrow the admitted snapshot if this receipt admitted bytes (`Live` or `ArchivedSubstitute`).
    pub fn admitted_snapshot(&self) -> Option<&AdmittedSnapshot> {
        match &self.outcome {
            MirrorOutcome::Live(snap) => Some(snap),
            MirrorOutcome::ArchivedSubstitute { archive, .. } => Some(archive),
            MirrorOutcome::Unavailable { .. } => None,
        }
    }

    /// Deterministic SHA-256 digest of the canonical JSON serialization of this receipt.
    pub fn receipt_digest(&self) -> Result<Digest, MirrorError> {
        let bytes = serde_json::to_vec(self).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to serialize MirrorReceipt: {e}"),
            )
        })?;
        Ok(Digest::sha256(&bytes))
    }
}

/// Three mutually exclusive mirror attempt outcomes (§38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MirrorOutcome {
    Live(AdmittedSnapshot),
    ArchivedSubstitute {
        original_failure: MirrorFailure,
        archive: AdmittedSnapshot,
    },
    Unavailable {
        reason: MirrorFailure,
    },
}

/// One variant per App. E.1 `Unavailable` cause and GATE-DATA-02 failure outcome (§38.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MirrorFailure {
    NotFound,
    Blocked,
    TooLarge,
    SoftError,
    Timeout,
    OtherStatus(u16),
    TermsUnverified,
    /// The original passed the canary, invalidating the frozen archive substitution.
    OriginalAvailable,
}

impl MirrorFailure {
    /// Map an HTTP non-200 status code to its exact `MirrorFailure` variant (§38.4).
    pub fn from_http_status(status: u16) -> Self {
        match status {
            404 => MirrorFailure::NotFound,
            403 => MirrorFailure::Blocked,
            other => MirrorFailure::OtherStatus(other),
        }
    }
}

/// Admitted raw payload metadata pinned by content hash, terms hash, canary and schema (§38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdmittedSnapshot {
    pub retrieved_url: String,
    pub retrieved_utc: i64,
    pub raw_bytes: u64,
    #[serde(with = "hex32")]
    pub content_sha256: [u8; 32],
    #[serde(with = "hex32")]
    pub terms_sha256: [u8; 32],
    pub cas_uri: String,
    pub canary_receipt: Digest,
    pub schema_receipt: Digest,
}

/// Five registered Day-1 public monitor lanes (`RL-AGG-01..05`, ADR-DATA-07, §11.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SnapshotLane {
    #[serde(rename = "RL-AGG-01")]
    RlAgg01,
    #[serde(rename = "RL-AGG-02")]
    RlAgg02,
    #[serde(rename = "RL-AGG-03")]
    RlAgg03,
    #[serde(rename = "RL-AGG-04")]
    RlAgg04,
    #[serde(rename = "RL-AGG-05")]
    RlAgg05,
}

impl SnapshotLane {
    pub fn parse(s: &str) -> Result<Self, MirrorError> {
        match s {
            "RL-AGG-01" => Ok(Self::RlAgg01),
            "RL-AGG-02" => Ok(Self::RlAgg02),
            "RL-AGG-03" => Ok(Self::RlAgg03),
            "RL-AGG-04" => Ok(Self::RlAgg04),
            "RL-AGG-05" => Ok(Self::RlAgg05),
            other => Err(MirrorError::new(
                RefusalCode::UsageError,
                format!("unknown snapshot lane '{other}'; expected one of RL-AGG-01..RL-AGG-05"),
            )),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RlAgg01 => "RL-AGG-01",
            Self::RlAgg02 => "RL-AGG-02",
            Self::RlAgg03 => "RL-AGG-03",
            Self::RlAgg04 => "RL-AGG-04",
            Self::RlAgg05 => "RL-AGG-05",
        }
    }
}

/// Real-world half-open validity interval `[start_utc, end_utc)` (§9, ADR-DATA-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HalfOpenInterval {
    pub start_utc: i64,
    pub end_utc: i64,
}

impl HalfOpenInterval {
    pub fn new(start_utc: i64, end_utc: i64) -> Result<Self, MirrorError> {
        if start_utc >= end_utc {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "invalid validity interval: start_utc ({start_utc}) must be strictly less than end_utc ({end_utc})"
                ),
            ));
        }
        Ok(Self { start_utc, end_utc })
    }
}

/// Availability bound for prospective resolution (`ADR-DATA-07`, §9, `INV-P4`).
///
/// A host wall-clock timestamp NEVER stands in for an availability bound. Unless an
/// independent external witness supplies explicit bounds, a capture is recorded as
/// `UnknownRetrospectiveOnly`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum AvailabilityBound {
    /// Independent publication witness with explicit lower and upper UTC bounds.
    Witnessed {
        earliest_utc: i64,
        latest_utc: i64,
        witness_id: String,
    },
    /// No independent witness supplied; strictly retrospective until externally witnessed.
    UnknownRetrospectiveOnly,
}

impl AvailabilityBound {
    pub fn witnessed(
        earliest_utc: i64,
        latest_utc: i64,
        witness_id: impl Into<String>,
    ) -> Result<Self, MirrorError> {
        let witness_id = witness_id.into();
        if witness_id.trim().is_empty() {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "witness_id must be non-empty for AvailabilityBound::Witnessed",
            ));
        }
        if earliest_utc > latest_utc {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "invalid availability bound: earliest_utc ({earliest_utc}) > latest_utc ({latest_utc})"
                ),
            ));
        }
        Ok(Self::Witnessed {
            earliest_utc,
            latest_utc,
            witness_id,
        })
    }
}

/// Immutable bitemporal snapshot-lane archive record (`ADR-DATA-07`).
/// Later revisions append higher `revision_seq` files and never overwrite earlier vintages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneSnapshotRecord {
    pub lane: SnapshotLane,
    pub source_id: String,
    pub vintage_tag: String,
    pub validity: HalfOpenInterval,
    pub first_available: AvailabilityBound,
    pub recorded_utc: i64,
    pub revision_seq: u64,
    pub snapshot: AdmittedSnapshot,
    pub receipt_digest: Digest,
}

/// Persisted terms capture receipt (`P04-C15`: terms snapshot captured before first payload).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TermsReceipt {
    pub source_id: String,
    pub terms_url: String,
    pub captured_utc: i64,
    pub http_status: u16,
    pub raw_bytes: u64,
    #[serde(with = "hex32")]
    pub terms_sha256: [u8; 32],
    pub cas_uri: String,
}

/// Schema of [`MirrorRunManifest`].
pub const MIRROR_RUN_SCHEMA: &str = "fquarry.mirror_run.v1";

/// What a run manifest covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum MirrorRunSpan {
    /// One complete pass over the roster. The times come from the host clock and are not evidence of
    /// when the run happened; only a time proof of the manifest digest is.
    Run {
        roster_digest: Digest,
        started_utc: i64,
        ended_utc: i64,
    },
    /// The receipts that earlier runs had already stored. They existed by the day this manifest is
    /// anchored; nothing here says since when.
    Backfill,
}

/// One receipt of a run, by its [`MirrorReceipt::receipt_digest`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunReceipt {
    pub source_id: String,
    pub receipt: Digest,
}

/// The receipts of one mirror run, chained to the run before it (BD-018.03).
///
/// The chain shows that no manifest in the middle changed or went missing. It cannot show when a run
/// happened or that the newest manifests were removed: the public commitment log covers both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRunManifest {
    pub schema: String,
    /// 1 for the first manifest, then one more each time.
    pub sequence: u64,
    /// SHA-256 of the bytes of the manifest before this one.
    pub previous: Option<Digest>,
    pub span: MirrorRunSpan,
    /// `Run`: one per roster entry, in roster order. `Backfill`: by attempt time, then source.
    pub receipts: Vec<RunReceipt>,
}

impl MirrorRunManifest {
    pub fn to_bytes(&self) -> Result<Vec<u8>, MirrorError> {
        serde_json::to_vec(self).map_err(|e| Self::invalid(format!("encoding: {e}")))
    }

    /// Read the exact bytes that [`Self::to_bytes`] writes. Any other spelling is refused, because the
    /// digest that gets anchored covers bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, MirrorError> {
        let manifest: Self =
            serde_json::from_slice(bytes).map_err(|e| Self::invalid(format!("decoding: {e}")))?;
        if manifest.schema != MIRROR_RUN_SCHEMA {
            return Err(Self::invalid("unknown schema"));
        }
        if manifest.sequence == 0 || (manifest.sequence == 1) != manifest.previous.is_none() {
            return Err(Self::invalid("only manifest 1 has no predecessor"));
        }
        if manifest.span == MirrorRunSpan::Backfill && manifest.sequence != 1 {
            return Err(Self::invalid("only manifest 1 can be a backfill"));
        }
        if manifest.to_bytes()? != bytes {
            return Err(Self::invalid("not in its canonical spelling"));
        }
        Ok(manifest)
    }

    fn invalid(message: impl fmt::Display) -> MirrorError {
        MirrorError::new(
            RefusalCode::CasIntegrityFailed,
            format!("mirror run manifest: {message}"),
        )
    }
}

/// Artifact lane classification for the no-stand-in guard (`G-DATA-SYNTH`, `FQUARRY-REF-259`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactOriginKind {
    RealPublic,
    Synthetic,
    RealEntityAnalog,
    OracleTransferred,
}

/// Typed refusal codes emitted by `fquarry-mirror` (§38.6, §33, spine §S10).
/// Exit 1 is never emitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RefusalCode {
    /// Usage / invalid CLI arguments (exit 2).
    UsageError,
    /// `FQUARRY-REF-255` (exit 5): Endpoint, SEC budget, SEC User-Agent, or body canary unavailable.
    EndpointOrCanaryUnavailable,
    /// `FQUARRY-REF-259` (exit 8): Synthetic, analog or oracle substitute offered to a real-data gate.
    SyntheticStandInRefused,
    /// `FQUARRY-REF-267` (exit 8): CAS artifact missing or content/terms hash mismatches.
    CasIntegrityFailed,
    /// `FQUARRY-REF-301` (exit 7): Agent principal denied write to `mirror/` or `fquarry-mirror fetch`.
    CustodyPrincipalDenied,
}

impl RefusalCode {
    pub fn code_str(&self) -> &'static str {
        match self {
            Self::UsageError => "FQUARRY-REF-492",
            Self::EndpointOrCanaryUnavailable => "FQUARRY-REF-255",
            Self::SyntheticStandInRefused => "FQUARRY-REF-259",
            Self::CasIntegrityFailed => "FQUARRY-REF-267",
            Self::CustodyPrincipalDenied => "FQUARRY-REF-301",
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Self::UsageError => 2,
            Self::EndpointOrCanaryUnavailable => 5,
            Self::SyntheticStandInRefused => 8,
            Self::CasIntegrityFailed => 8,
            Self::CustodyPrincipalDenied => 7,
        }
    }

    pub fn remedy_hint(&self) -> &'static str {
        match self {
            Self::UsageError => "fquarry-mirror --help",
            Self::EndpointOrCanaryUnavailable => {
                "fquarry data catalog --source <id> --show-status (requires_input: fquarry-mirror)"
            }
            Self::SyntheticStandInRefused => {
                "fquarry corpus build --tier mvc-0 --real-only --out <manifest>"
            }
            Self::CasIntegrityFailed => {
                "fquarry data verify --corpus <id> (requires_input: fquarry-mirror fetch)"
            }
            Self::CustodyPrincipalDenied => {
                "Run fquarry-mirror only under the owner-provisioned non-agent mirror OS user"
            }
        }
    }
}

/// Structured mirror error carrying typed refusal code, exit code, and diagnostic message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MirrorError {
    pub refusal_code: String,
    pub exit_code: i32,
    pub message: String,
    pub remedy: String,
    #[serde(skip)]
    pub kind: Option<RefusalCode>,
}

impl MirrorError {
    pub fn new(code: RefusalCode, message: impl Into<String>) -> Self {
        Self {
            refusal_code: code.code_str().to_string(),
            exit_code: code.exit_code(),
            message: message.into(),
            remedy: code.remedy_hint().to_string(),
            kind: Some(code),
        }
    }

    pub fn code(&self) -> &str {
        &self.refusal_code
    }
}

impl fmt::Display for MirrorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {} [remedy: {}]",
            self.refusal_code, self.exit_code, self.message, self.remedy
        )
    }
}

impl std::error::Error for MirrorError {}

/// Current UNIX timestamp in seconds (recording clock only; never an `AvailabilityBound`).
pub fn now_utc_secs() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Current UNIX timestamp in milliseconds.
pub fn now_utc_millis() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
