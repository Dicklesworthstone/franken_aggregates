//! FMT-ENV-1 (`fquarry.envelope.v1`) versioned wire envelope, `RefusalView`,
//! `NextAction`, `ExitCode` (0 and 2..=9; 1 unrepresentable), `Status`, and
//! `G-ENV-1` validation (§12.4, §12.5, ADR-SURF-01/02/03).

use std::fmt;

use serde::de::{DeserializeOwned, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::{BoundedCounter, PosixNanos};
use crate::noclaim::NoClaimFlags;
use crate::{WireDigest, WireError, WireErrorKind, WorldRef};

/// Canonical schema identifier for `FMT-ENV-1` (§12.4).
pub const ENVELOPE_SCHEMA_V1: &str = "fquarry.envelope.v1";

/// Registered FrankenAggregates exit codes (§12.4, spine §S10).
///
/// Exit code `1` is unassigned and unrepresentable by this type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ExitCode {
    /// 0 — OK, including a complete `Indeterminate` claim.
    Ok = 0,
    /// 2 — Usage (`FQUARRY-REF-492` or `FQUARRY-REF-501`).
    Usage = 2,
    /// 3 — Domain-law refusal.
    DomainRefusal = 3,
    /// 4 — Degraded with reasons and usable scoped information.
    Degraded = 4,
    /// 5 — Foundation I/O failure without established commit ambiguity.
    FoundationIo = 5,
    /// 6 — Conflict or stale basis.
    ConflictOrStale = 6,
    /// 7 — Safety or authorization denial.
    SafetyOrAuthDenied = 7,
    /// 8 — Verification failure (including `FQUARRY-REF-491`).
    VerificationFailure = 8,
    /// 9 — Durable outcome unknown; query owning route on original identity.
    DurableOutcomeUnknown = 9,
}

impl ExitCode {
    /// All nine valid exit codes in ascending numeric order.
    pub const ALL: [ExitCode; 9] = [
        ExitCode::Ok,
        ExitCode::Usage,
        ExitCode::DomainRefusal,
        ExitCode::Degraded,
        ExitCode::FoundationIo,
        ExitCode::ConflictOrStale,
        ExitCode::SafetyOrAuthDenied,
        ExitCode::VerificationFailure,
        ExitCode::DurableOutcomeUnknown,
    ];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn from_u8(raw: u8) -> Result<Self, WireError> {
        match raw {
            0 => Ok(ExitCode::Ok),
            2 => Ok(ExitCode::Usage),
            3 => Ok(ExitCode::DomainRefusal),
            4 => Ok(ExitCode::Degraded),
            5 => Ok(ExitCode::FoundationIo),
            6 => Ok(ExitCode::ConflictOrStale),
            7 => Ok(ExitCode::SafetyOrAuthDenied),
            8 => Ok(ExitCode::VerificationFailure),
            9 => Ok(ExitCode::DurableOutcomeUnknown),
            1 => Err(WireError::new(
                WireErrorKind::InvalidExitCode,
                "exit code 1 is unassigned and forbidden by FMT-ENV-1 (§12.4)",
            )),
            other => Err(WireError::new(
                WireErrorKind::InvalidExitCode,
                format!("unregistered exit code {other}; valid values are 0 and 2..=9"),
            )),
        }
    }
}

impl fmt::Display for ExitCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_u8())
    }
}

impl Serialize for ExitCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for ExitCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExitCodeVisitor;
        impl<'de> Visitor<'de> for ExitCodeVisitor {
            type Value = ExitCode;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a registered FMT-ENV-1 exit code integer (0 or 2..=9; never 1)")
            }

            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                let b = u8::try_from(v).map_err(|_| {
                    E::custom(WireError::new(
                        WireErrorKind::InvalidExitCode,
                        format!("exit code {v} out of range"),
                    ))
                })?;
                ExitCode::from_u8(b).map_err(E::custom)
            }

            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                let b = u8::try_from(v).map_err(|_| {
                    E::custom(WireError::new(
                        WireErrorKind::InvalidExitCode,
                        format!("exit code {v} out of range"),
                    ))
                })?;
                ExitCode::from_u8(b).map_err(E::custom)
            }
        }
        deserializer.deserialize_any(ExitCodeVisitor)
    }
}

/// Machine-readable envelope disposition paired with `ExitCode` under `G-ENV-1` (§12.4, §34.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    Ok,
    Indeterminate,
    Prepared,
    CommittedSim,
    UsageRefused,
    DomainRefused,
    Degraded,
    FoundationIoFailed,
    ConflictOrStale,
    AuthorizationDenied,
    VerificationFailed,
    OutcomeUnknown,
}

impl Status {
    /// Canonical default `ExitCode` for this `Status`.
    pub const fn default_exit_code(self) -> ExitCode {
        match self {
            Status::Ok | Status::Indeterminate | Status::Prepared | Status::CommittedSim => {
                ExitCode::Ok
            }
            Status::UsageRefused => ExitCode::Usage,
            Status::DomainRefused => ExitCode::DomainRefusal,
            Status::Degraded => ExitCode::Degraded,
            Status::FoundationIoFailed => ExitCode::FoundationIo,
            Status::ConflictOrStale => ExitCode::ConflictOrStale,
            Status::AuthorizationDenied => ExitCode::SafetyOrAuthDenied,
            Status::VerificationFailed => ExitCode::VerificationFailure,
            Status::OutcomeUnknown => ExitCode::DurableOutcomeUnknown,
        }
    }

    /// True iff `(self, exit)` obeys G-ENV-1 status-to-exit agreement (§12.4).
    pub const fn matches_exit(self, exit: ExitCode) -> bool {
        matches!(
            (self, exit),
            (
                Status::Ok | Status::Prepared | Status::CommittedSim,
                ExitCode::Ok
            ) | (Status::Indeterminate, ExitCode::Ok | ExitCode::Degraded)
                | (Status::UsageRefused, ExitCode::Usage)
                | (Status::DomainRefused, ExitCode::DomainRefusal)
                | (Status::Degraded, ExitCode::Degraded)
                | (Status::FoundationIoFailed, ExitCode::FoundationIo)
                | (Status::ConflictOrStale, ExitCode::ConflictOrStale)
                | (Status::AuthorizationDenied, ExitCode::SafetyOrAuthDenied)
                | (Status::VerificationFailed, ExitCode::VerificationFailure)
                | (Status::OutcomeUnknown, ExitCode::DurableOutcomeUnknown)
        )
    }
}

/// Wire classification for refusal kinds (§12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalKind {
    Usage,
    DomainLaw,
    Evidence,
    DataLane,
    Authority,
    ClaimLimit,
    WireValidation,
    Integration,
    Gym,
    CompetitionWall,
    PlantAndQuality,
}

/// Wire retry classification consumed by agents (§12.4, ADR-SURF-01).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryClass {
    NeverBlindRetry,
    FixInputAndRetry,
    RefreshCutAndRetry,
    ReconcileOriginalIdentity,
    EscalateToOwner,
    TransientAfterBackoff,
}

/// Required scope kind for a typed recovery `NextAction` (§12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScopeKind {
    PublicRead,
    ScopedRead,
    TenantRead,
    SimMandate,
    OwnerAction,
}

/// Typed licence ceiling projected into every envelope (§12.4, §38).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LicenceTierWire {
    T1PublicDomain,
    T2OpenAttribution,
    T3IsolatedOrFactsOnly,
    T4Banned,
}

/// Typed `as_of` evidence cut projection (§12.4, §13.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCutView {
    #[serde(deserialize_with = "required_option")]
    pub cut_id: Option<String>,
    #[serde(deserialize_with = "required_option")]
    pub committed_head: Option<String>,
    #[serde(deserialize_with = "required_option")]
    pub valid_at: Option<PosixNanos>,
    #[serde(deserialize_with = "required_option")]
    pub known_at: Option<PosixNanos>,
    #[serde(deserialize_with = "required_option")]
    pub freshness_lag_ms: Option<BoundedCounter>,
    pub completeness: String,
}

// An explicit null is absence. Omitting a required projection field is malformed.
fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

impl EvidenceCutView {
    /// Metadata commands and pre-read failures cannot attest a head or time.
    /// Nulls retain that absence without inventing an epoch, watermark or zero lag.
    pub fn unavailable() -> Self {
        Self {
            cut_id: None,
            committed_head: None,
            valid_at: None,
            known_at: None,
            freshness_lag_ms: None,
            completeness: "Unavailable".to_owned(),
        }
    }

    pub fn validate(&self) -> Result<(), WireError> {
        if self.cut_id.as_ref().is_some_and(|id| id.trim().is_empty())
            || self
                .committed_head
                .as_ref()
                .is_some_and(|id| id.trim().is_empty())
            || self.completeness.trim().is_empty()
        {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "EvidenceCutView requires non-empty supplied identifiers and completeness",
            ));
        }
        if self.completeness == "Unavailable" {
            if self.cut_id.is_some()
                || self.committed_head.is_some()
                || self.valid_at.is_some()
                || self.known_at.is_some()
                || self.freshness_lag_ms.is_some()
            {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    "an unavailable cut must not attest a head, time or freshness lag",
                ));
            }
        } else if self.cut_id.is_none() || self.committed_head.is_none() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "a served cut requires its identifier and actual committed head",
            ));
        }
        Ok(())
    }
}

/// Minimal versioned DTO for an active mandate projection (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandateView {
    pub mandate_id: String,
    pub principal: String,
    pub scope: String,
}

/// Minimal versioned DTO for an emitted claim projection (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimView {
    pub claim_id: String,
    pub measurand_family: String,
    pub evidence_class: String,
    pub support: String,
    pub state: String,
}

/// Minimal versioned DTO for an authenticated Sim effect (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthenticatedEffectView {
    pub occurrence_id: String,
    pub domain_effect_key: String,
    pub disposition: String,
}

/// Structured degradation reason carried on exit-4 / partial responses (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DegradeReason {
    pub code: String,
    pub summary: String,
}

/// Minimal versioned DTO for a certificate summary (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertificateSummary {
    pub certificate_id: String,
    pub digest: WireDigest,
    pub scope: String,
}

/// Minimal versioned DTO for a receipt reference (§12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptView {
    pub receipt_id: String,
    pub digest: WireDigest,
    pub status: String,
}

/// Source attribution notice reference (`FMT-NOTICE-1`, §12.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoticeRef {
    pub notice_id: String,
    pub notice_digest: WireDigest,
}

/// First-class refusal projection (`FMT-ENV-1`, §12.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalView {
    pub code: String,
    pub kind: RefusalKind,
    pub why: String,
    pub evidence: Vec<String>,
    pub scope: String,
    pub reason: String,
    pub retry: RetryClass,
    pub hint: Option<String>,
    pub docs: String,
}

impl RefusalView {
    /// Validate canonical refusal code syntax (`FQUARRY-REF-nnn`) and required text fields.
    pub fn validate(&self) -> Result<(), WireError> {
        if !is_valid_refusal_code(&self.code) {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "invalid refusal code `{}`; expected `FQUARRY-REF-nnn`",
                    self.code
                ),
            ));
        }
        if self.why.trim().is_empty()
            || self.scope.trim().is_empty()
            || self.reason.trim().is_empty()
            || self.docs.trim().is_empty()
        {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "RefusalView `{}` requires non-empty why, scope, reason, and docs",
                    self.code
                ),
            ));
        }
        Ok(())
    }
}

/// Check `FQUARRY-REF-nnn` syntax (3 ASCII digits).
pub fn is_valid_refusal_code(code: &str) -> bool {
    let Some(suffix) = code.strip_prefix("FQUARRY-REF-") else {
        return false;
    };
    suffix.len() == 3 && suffix.bytes().all(|b| b.is_ascii_digit())
}

/// Typed executable recovery command (`FMT-ENV-1`, §12.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NextAction {
    pub argv: Vec<String>,
    pub requires: ScopeKind,
}

impl NextAction {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.argv.is_empty() || self.argv.iter().any(|a| a.trim().is_empty()) {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "NextAction.argv must be non-empty with non-empty arguments",
            ));
        }
        Ok(())
    }
}

/// Versioned `FMT-ENV-1` envelope (`fquarry.envelope.v1`, §12.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope<T> {
    pub schema: String,
    pub verb: String,
    pub world: WorldRef,
    pub status: Status,
    pub exit: ExitCode,
    pub as_of: EvidenceCutView,
    pub build: WireDigest,
    pub mandate: Option<MandateView>,
    pub data: Option<T>,
    pub claims: Vec<ClaimView>,
    pub effect: Option<AuthenticatedEffectView>,
    pub refusal: Option<RefusalView>,
    pub warnings: Vec<DegradeReason>,
    pub certificate: Option<CertificateSummary>,
    pub receipts: Vec<ReceiptView>,
    pub notices: Vec<NoticeRef>,
    pub licence_ceiling: LicenceTierWire,
    pub synthetic: bool,
    pub next_actions: Vec<NextAction>,
    pub flags: NoClaimFlags,
}

impl<T> Envelope<T> {
    /// Enforce `G-ENV-1` / `INV-SURF-1` on this envelope:
    /// - schema version equals `fquarry.envelope.v1`;
    /// - non-empty verb;
    /// - status-to-exit agreement (`Status::matches_exit`);
    /// - `CommittedSim` allowed only in `WorldRef::Sim`;
    /// - `refusal` absent on exit 0, required on exits 2, 3, 5, 6, 7, 8, 9;
    /// - degraded exit 4 carries at least one warning or refusal;
    /// - exit 9 carries at least one read-side recovery `NextAction`;
    /// - `as_of`, `refusal`, and every `next_actions` entry are valid.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != ENVELOPE_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported envelope schema `{}`; expected `{ENVELOPE_SCHEMA_V1}`",
                    self.schema
                ),
            ));
        }
        if self.verb.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "envelope `verb` must be non-empty",
            ));
        }
        if !self.status.matches_exit(self.exit) {
            return Err(WireError::new(
                WireErrorKind::StatusExitMismatch,
                format!(
                    "G-ENV-1 status/exit mismatch: status {:?} is incompatible with exit {}",
                    self.status, self.exit
                ),
            ));
        }
        if self.status == Status::CommittedSim && self.world != WorldRef::Sim {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "CommittedSim status is only permitted in Sim world, got {}",
                    self.world
                ),
            ));
        }
        self.as_of.validate()?;

        match self.exit {
            ExitCode::Ok => {
                if self.refusal.is_some() {
                    return Err(WireError::new(
                        WireErrorKind::EnvelopeContractViolation,
                        "exit 0 envelope must not carry a `refusal` object",
                    ));
                }
            }
            ExitCode::Degraded => {
                if self.warnings.is_empty() && self.refusal.is_none() {
                    return Err(WireError::new(
                        WireErrorKind::EnvelopeContractViolation,
                        "exit 4 degraded envelope must carry at least one warning or refusal",
                    ));
                }
            }
            ExitCode::Usage
            | ExitCode::DomainRefusal
            | ExitCode::FoundationIo
            | ExitCode::ConflictOrStale
            | ExitCode::SafetyOrAuthDenied
            | ExitCode::VerificationFailure => {
                if self.refusal.is_none() {
                    return Err(WireError::new(
                        WireErrorKind::EnvelopeContractViolation,
                        format!("exit {} envelope must carry a `refusal` object", self.exit),
                    ));
                }
            }
            ExitCode::DurableOutcomeUnknown => {
                if self.refusal.is_none() {
                    return Err(WireError::new(
                        WireErrorKind::EnvelopeContractViolation,
                        "exit 9 outcome-unknown envelope must carry a `refusal` object",
                    ));
                }
                if self.next_actions.is_empty() {
                    return Err(WireError::new(
                        WireErrorKind::EnvelopeContractViolation,
                        "exit 9 outcome-unknown envelope must carry a scoped read-side recovery NextAction",
                    ));
                }
            }
        }

        if let Some(ref refusal) = self.refusal {
            refusal.validate()?;
        }
        for action in &self.next_actions {
            action.validate()?;
        }
        Ok(())
    }
}

impl<T: Serialize> Envelope<T> {
    /// Validate `G-ENV-1` and encode this envelope to canonical RFC 8785 JCS UTF-8 bytes.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, budget)
    }
}

/// Reference strict decoder for `FMT-ENV-1` envelopes (§12.4, G-ENV-1).
///
/// Enforces bounded strict JSON decoding (duplicate keys, escaped duplicates,
/// negative zero, unpaired surrogates, unknown fields, `NoClaimFlags` strict
/// false-only codec, unrepresentable exit 1) followed by `Envelope::validate()`.
pub fn decode_envelope_strict<T: DeserializeOwned>(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<(Envelope<T>, Vec<u8>), WireError> {
    let (envelope, jcs): (Envelope<T>, Vec<u8>) = from_strict_json(raw, budget)?;
    envelope.validate()?;
    Ok((envelope, jcs))
}
