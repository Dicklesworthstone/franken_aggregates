//! GATE-LIC-01 suite licence rider contract (`FMT-RIDER-1`, `ADR-LIC-01`, `INV-LIC-1`,
//! `G-LIC-RIDER`, `OPEN-LIC-1`, plan §§38.3–38.10, Appendix F.1 & F.4).
//!
//! Boundary & security invariants (BoldSpring ruling #40292):
//! - `#![forbid(unsafe_code)]` (inherited from `fquarry-core`, §38.4).
//! - Pure types and pure validation only: depends solely on `fquarry-wire` and `serde`.
//!   Zero hashing crates, zero signature crates, zero `toml`, zero trait injection, and zero
//!   `asupersync`/`fsqlite`/`franken_accounting`/`frankensim` types (INV-P7, INV-SUB-1).
//! - I/O, SHA-256 over resolved `LICENSE` bytes (`sha2`), Ed25519 signature verification
//!   (`ed25519-dalek`), and TOML decoding (`toml`) live in `xtask::rider` (`xtask check-rider`).
//! - Classification is driven strictly by resolved `LICENSE` bytes and digests — NEVER by
//!   `Cargo.toml` `license` SPDX strings (E261, E579, ADR-LIC-01).
//! - Every commit pin must be a full 40-lowercase-hex commit ID; short 8-, 9-, or 10-hex prefixes
//!   (`16d42659c`, `f3134cb2`, `1db0c11699`, `455fd0fd`) and `HEAD` are refused before use.
//! - Release tags (`TargetIdentityKind::ReleaseTag`) and inspected HEAD revisions
//!   (`TargetIdentityKind::InspectedHead`) are distinct typed identities even when their root
//!   `LICENSE` bytes match (App. F.1).
//! - While `OPEN-LIC-1` remains unresolved, `G-LIC-RIDER` fails closed (`FQUARRY-REF-269`, exit 7,
//!   remedy `fquarry policy rider-status --show-open OPEN-LIC-1`) on any Restricted-Party actor,
//!   beneficiary, hosted model, or external evaluation-harness access — including behind
//!   subprocess wrappers, HTTP API wrappers, or an empty `distribution_targets.toml` (ADJ-P-9).

use std::collections::BTreeSet;
use std::fmt;

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{
    ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire, NextAction,
    RefusalKind, RefusalView, RetryClass, ScopeKind, Status,
};
use fquarry_wire::exact::{BoundedCounter, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::steplog::blake3_digest;
use fquarry_wire::{WireDigest, WorldRef};
use serde::{Deserialize, Serialize};

/// Canonical 64-lowercase-hex 32-byte digest alias interoperable with `fquarry-wire`.
pub type Digest = WireDigest;

/// Refusal code emitted by `G-LIC-RIDER` for every rider/disposition failure (§38.6).
pub const FQUARRY_REF_269: &str = "FQUARRY-REF-269";
/// Exit code for `FQUARRY-REF-269` (safety / authorization denial, spine §S10).
pub const FQUARRY_REF_269_EXIT: u8 = 7;
/// Registered M0 remedy command for `FQUARRY-REF-269` (§38.6, INV-SURF-11).
pub const FQUARRY_REF_269_REMEDY: &str = "fquarry policy rider-status --show-open OPEN-LIC-1";
/// Persisted schema version for `registries/rider_dispositions.toml` (§38.4).
pub const FMT_RIDER_1: &str = "FMT-RIDER-1";
/// Open item identifier for suite licence rider clearance (§38.10).
pub const OPEN_LIC_1_ID: &str = "OPEN-LIC-1";
/// Required `open_lic_1_status` string in `registries/rider_dispositions.toml` while
/// `OPEN-LIC-1` remains unresolved (`§38.10`, fail-closed default).
pub const OPEN_LIC_1_UNRESOLVED_STATUS: &str = "unresolved_fail_closed";
/// Canonical domain-separation tag for owner-class `RiderDisposition` signing preimages (§12.4).
pub const RIDER_SIGNING_DOMAIN_TAG: &str = "fquarry.rider.disposition.v1";
/// Distinct canonical domain-separation tag for ephemeral test-only `RiderDisposition` signing
/// preimages so a signature produced by `EphemeralTestSigner` can NEVER verify under an `Owner`
/// trust root even if `is_test_trust_root` is flipped to `false`.
pub const RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG: &str =
    "fquarry.rider.disposition.ephemeral_test_only.v1";
/// Reserved key-ID prefix for ephemeral runtime test keys; always refused in production mode.
pub const EPHEMERAL_TEST_KEY_ID_PREFIX: &str = "ephemeral-test-only:";
/// Required principal namespace prefix for owner-only actors/beneficiaries under `OPEN-LIC-1`
/// fail-closed default (`ADR-LIC-01`). Any principal outside `owner:<safe-local-id>` fails closed.
pub const OWNER_PRINCIPAL_PREFIX: &str = "owner:";
/// Allowlisted local / non-agent-mirror `network_egress` modes that do not invoke external
/// Restricted-Party APIs or harnesses (`ADR-LIC-01`). Any other value fails closed.
pub const ALLOWED_LOCAL_NETWORK_EGRESS: [&str; 2] = ["none", "public_mirror_only"];
/// Allowlisted local owner fixture subprocess binaries (`ADR-LIC-01`, §39). Any binary outside
/// this allowlist fails closed and requires `OPEN-LIC-1` permission.
pub const ALLOWED_LOCAL_SUBPROCESS_FIXTURE_BINARIES: [&str; 6] = [
    "fa",
    "fquarry",
    "fquarry-sealer",
    "fquarry-verify",
    "fquarry-mirror",
    "xtask",
];

/// Returns true iff `key_id` lies in the reserved ephemeral test-key namespace
/// (`ephemeral-test-only:...`, ASCII case-insensitive).
pub fn is_ephemeral_test_key_id(key_id: &str) -> bool {
    key_id
        .trim()
        .to_ascii_lowercase()
        .starts_with(EPHEMERAL_TEST_KEY_ID_PREFIX)
}

/// Verified SHA-256 digest of the Franken-suite root `LICENSE` bytes (`LICENSE:12-44`,
/// `MIT License (with OpenAI/Anthropic Rider)`, 3939 bytes; App. F.1, E591, P04-C10).
pub const SUITE_RIDER_LICENSE_SHA256: &str =
    "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509";

/// Verified BLAKE3-256 digest of the identical 3939-byte Franken-suite root `LICENSE` bytes
/// (matching `franken-stack.lock`, BD-001.02).
pub const SUITE_RIDER_LICENSE_BLAKE3: &str =
    "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d";

/// Verified byte length of the pinned Franken-suite root `LICENSE` file.
pub const SUITE_RIDER_LICENSE_BYTE_LEN: u64 = 3939;

/// Verified BLAKE3-256 digest of `blake3 =1.8.8`'s `LICENSE_CC0` (CC0-1.0, no rider; BD-017).
pub const BLAKE3_CC0_LICENSE_BLAKE3: &str =
    "b7a6a1ef44aa3647db780392b4fa023c613fd9fa482678bb7a729e5fe385ca00";

/// Rider text markers scanned on raw `LICENSE` bytes so a 1-byte modified rider file is never
/// misclassified as plain MIT/permissive.
const RIDER_TEXT_MARKERS: [&str; 4] = [
    "openai",
    "anthropic",
    "restricted part",
    "evaluation harness",
];

/// Defense-in-depth Restricted-Party tokens rejected even inside an `owner:<suffix>` principal
/// after punctuation normalization (`ADR-LIC-01`).
const RESTRICTED_PARTY_SUFFIX_DENY_TOKENS: [&str; 10] = [
    "openai",
    "anthropic",
    "chatgpt",
    "claude",
    "gpt",
    "oai",
    "affiliate",
    "restrictedparty",
    "externalharness",
    "thirdparty",
];

/// Typed cause for a `FQUARRY-REF-269` (exit 7) `G-LIC-RIDER` refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiderRefusalReason {
    SchemaOrDecodeError,
    ShortCommitPrefixRefused,
    InvalidTargetIdentity,
    WorkflowMismatch,
    DependencyManifestMismatch,
    ActorsMismatch,
    BeneficiariesMismatch,
    AccessPlanMismatch,
    ArtifactAllowlistMismatch,
    OutsideValidityWindow,
    InvalidValidityInterval,
    RevocationEpochMismatch,
    PendingOwnerReviewSignature,
    UntrustedReviewKey,
    TestTrustRootRefusedInProductionMode,
    InvalidReviewSignature,
    RestrictedPartyWithoutPermission,
    UnverifiedLicensorPermission,
    LicenseBytesMissingOrUnreadable,
    FaFixtureReceiptsWithdrawn,
}

/// Typed `G-LIC-RIDER` refusal carrying `FQUARRY-REF-269`, exit 7, and the registered M0 remedy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderRefusal {
    pub code: String,
    pub exit_code: u8,
    pub reason: RiderRefusalReason,
    pub message: String,
    pub next_action: String,
}

impl RiderRefusal {
    /// Construct a `FQUARRY-REF-269` (exit 7) refusal with the registered OPEN-LIC-1 remedy.
    pub fn new(reason: RiderRefusalReason, message: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_269.to_string(),
            exit_code: FQUARRY_REF_269_EXIT,
            reason,
            message: message.into(),
            next_action: FQUARRY_REF_269_REMEDY.to_string(),
        }
    }

    /// Project this refusal into a validated `FMT-ENV-1` `RefusalView`.
    pub fn to_refusal_view(&self, scope: impl Into<String>, evidence: Vec<String>) -> RefusalView {
        RefusalView {
            code: self.code.clone(),
            kind: RefusalKind::DataLane,
            why: self.message.clone(),
            evidence,
            scope: scope.into(),
            reason: format!("{:?}", self.reason),
            retry: RetryClass::EscalateToOwner,
            hint: Some(self.next_action.clone()),
            docs: "docs/plan/38-public-data-lane#adr-lic-01".to_string(),
        }
    }
}

impl fmt::Display for RiderRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {:?}): {} [remedy: {}]",
            self.code, self.exit_code, self.reason, self.message, self.next_action
        )
    }
}

impl std::error::Error for RiderRefusal {}

/// Strongly-typed workflow identifier (`FMT-RIDER-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WorkflowRef(pub String);

impl WorkflowRef {
    pub fn new(raw: impl Into<String>) -> Result<Self, RiderRefusal> {
        let s = raw.into();
        if s.trim().is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "WorkflowRef must be non-empty",
            ));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Strongly-typed actor or beneficiary principal identifier (`FMT-RIDER-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PrincipalId(pub String);

impl PrincipalId {
    pub fn new(raw: impl Into<String>) -> Result<Self, RiderRefusal> {
        let s = raw.into();
        if s.trim().is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "PrincipalId must be non-empty",
            ));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Strongly-typed revocation epoch identifier (`FMT-RIDER-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EpochRef(pub String);

impl EpochRef {
    pub fn new(raw: impl Into<String>) -> Result<Self, RiderRefusal> {
        let s = raw.into();
        if s.trim().is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "EpochRef must be non-empty",
            ));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Full 40-lowercase-hex Git commit pin (`App. F.1`: short 8-, 9-, or 10-hex prefixes are
/// explicitly refused as non-durable identities).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FullCommitPin(pub String);

impl FullCommitPin {
    /// Validate that `raw` is an exact 40-character lowercase hexadecimal Git commit SHA.
    pub fn parse(raw: &str) -> Result<Self, RiderRefusal> {
        if raw.len() != 40 || !raw.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(RiderRefusal::new(
                RiderRefusalReason::ShortCommitPrefixRefused,
                format!(
                    "commit pin `{raw}` is not a durable full 40-lowercase-hex Git commit (App. F.1 refuses 8-, 9-, or 10-hex prefixes and symbolic refs)"
                ),
            ));
        }
        Ok(Self(raw.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Half-open UTC validity interval `[start_utc, end_utc)` (`start_utc` inclusive,
/// `end_utc` exclusive; `ADR-CORE-03`, `INV-LIC-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HalfOpenInterval {
    pub start_utc: i64,
    pub end_utc: i64,
}

impl HalfOpenInterval {
    /// Construct a non-empty half-open interval `[start_utc, end_utc)`.
    pub fn new(start_utc: i64, end_utc: i64) -> Result<Self, RiderRefusal> {
        if start_utc >= end_utc {
            return Err(RiderRefusal::new(
                RiderRefusalReason::InvalidValidityInterval,
                format!(
                    "invalid half-open validity interval [{start_utc}, {end_utc}): start_utc must be strictly less than end_utc"
                ),
            ));
        }
        Ok(Self { start_utc, end_utc })
    }

    /// True iff `utc` lies inside `[start_utc, end_utc)`.
    pub const fn contains(self, utc: i64) -> bool {
        self.start_utc <= utc && utc < self.end_utc
    }
}

/// Express prior written permission receipt from the licensor (`OPEN-LIC-1`, `FMT-RIDER-1`).
///
/// While `OPEN-LIC-1` is unresolved, no agent ever fabricates this struct; `G-LIC-RIDER` refuses
/// it fail-closed under `OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionReceiptRef {
    pub permission_id: String,
    pub licensor_identity: String,
    pub scope_digest: Digest,
    pub signature_hex: String,
}

/// Lifecycle state of `SignatureReceiptRef` so owner-gated real dispositions stay honestly
/// unsigned (`PendingOwnerReview`) until signed by the owner's trusted review identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureStatus {
    PendingOwnerReview,
    Signed,
}

/// Cryptographic review signature reference bound to a `RiderDisposition` (`FMT-RIDER-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureReceiptRef {
    pub status: SignatureStatus,
    pub key_id: String,
    pub algorithm: String,
    pub signature_hex: String,
}

/// Persisted S0 `FMT-RIDER-1` workflow clearance disposition (§38.4 verbatim 10 fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderDisposition {
    pub workflow: WorkflowRef,
    pub resolved_dependency_manifest: Digest,
    pub actors: Vec<PrincipalId>,
    pub beneficiaries: Vec<PrincipalId>,
    pub access_plan: Digest,
    pub artifact_allowlist: Digest,
    pub validity: HalfOpenInterval,
    pub revocation_epoch: EpochRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licensor_permission: Option<PermissionReceiptRef>,
    pub review_signature: SignatureReceiptRef,
}

#[derive(Serialize)]
struct CanonicalDispositionPreimage<'a> {
    access_plan: &'a Digest,
    actors: Vec<&'a str>,
    artifact_allowlist: &'a Digest,
    beneficiaries: Vec<&'a str>,
    licensor_permission: Option<&'a PermissionReceiptRef>,
    resolved_dependency_manifest: &'a Digest,
    revocation_epoch: &'a str,
    schema: &'static str,
    validity: HalfOpenInterval,
    workflow: &'a str,
}

impl RiderDisposition {
    /// Build the canonical domain-separated RFC 8785 JCS signing preimage for `trust_class`
    /// (`be_u64(tag.len()) || tag || jcs_bytes`, §12.4).
    ///
    /// `TrustRootClass::Owner` uses `RIDER_SIGNING_DOMAIN_TAG`; `TrustRootClass::EphemeralTestOnly`
    /// uses the distinct `RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG` so ephemeral test signatures
    /// can never verify under an Owner trust root even if `is_test_trust_root` is mutated.
    ///
    /// `actors` and `beneficiaries` are set-canonicalized (sorted & deduplicated) so
    /// reordering them leaves the signing preimage and admission result invariant.
    pub fn canonical_signing_preimage_for_trust_class(
        &self,
        trust_class: TrustRootClass,
    ) -> Result<Vec<u8>, RiderRefusal> {
        let actors_set = canonical_principal_set(&self.actors)?;
        let beneficiaries_set = canonical_principal_set(&self.beneficiaries)?;
        let payload = CanonicalDispositionPreimage {
            access_plan: &self.access_plan,
            actors: actors_set.iter().map(String::as_str).collect(),
            artifact_allowlist: &self.artifact_allowlist,
            beneficiaries: beneficiaries_set.iter().map(String::as_str).collect(),
            licensor_permission: self.licensor_permission.as_ref(),
            resolved_dependency_manifest: &self.resolved_dependency_manifest,
            revocation_epoch: self.revocation_epoch.as_str(),
            schema: FMT_RIDER_1,
            validity: self.validity,
            workflow: self.workflow.as_str(),
        };
        let jcs = to_jcs_bytes(&payload, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to canonicalize RiderDisposition preimage: {e}"),
            )
        })?;
        let tag = trust_class.signing_domain_tag().as_bytes();
        let mut preimage = Vec::with_capacity(8 + tag.len() + jcs.len());
        preimage.extend_from_slice(&(tag.len() as u64).to_be_bytes());
        preimage.extend_from_slice(tag);
        preimage.extend_from_slice(&jcs);
        Ok(preimage)
    }

    /// Build the canonical owner-class RFC 8785 JCS signing preimage
    /// (`RIDER_SIGNING_DOMAIN_TAG`, §12.4).
    pub fn canonical_signing_preimage(&self) -> Result<Vec<u8>, RiderRefusal> {
        self.canonical_signing_preimage_for_trust_class(TrustRootClass::Owner)
    }

    /// BLAKE3-256 digest of `canonical_signing_preimage_for_trust_class(trust_class)`.
    pub fn signing_preimage_digest_for_trust_class(
        &self,
        trust_class: TrustRootClass,
    ) -> Result<Digest, RiderRefusal> {
        let preimage = self.canonical_signing_preimage_for_trust_class(trust_class)?;
        Ok(blake3_digest(&preimage))
    }

    /// BLAKE3-256 digest of the owner-class `canonical_signing_preimage()`, used to bind an
    /// external signature verification verdict to the exact canonical preimage bytes.
    pub fn signing_preimage_digest(&self) -> Result<Digest, RiderRefusal> {
        self.signing_preimage_digest_for_trust_class(TrustRootClass::Owner)
    }

    /// Encode this `RiderDisposition` to strict canonical RFC 8785 JCS JSON bytes.
    pub fn to_canonical_json_bytes(&self) -> Result<Vec<u8>, RiderRefusal> {
        to_jcs_bytes(self, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to encode RiderDisposition JSON: {e}"),
            )
        })
    }

    /// Strictly decode a `RiderDisposition` from JSON bytes (`deny_unknown_fields`,
    /// duplicate-key refusal, bounded decode budget).
    pub fn from_strict_json_bytes(raw: &[u8]) -> Result<Self, RiderRefusal> {
        let (val, _): (Self, Vec<u8>) =
            from_strict_json(raw, DecodeBudget::standard()).map_err(|e| {
                RiderRefusal::new(
                    RiderRefusalReason::SchemaOrDecodeError,
                    format!("strict RiderDisposition JSON decode failed: {e}"),
                )
            })?;
        Ok(val)
    }
}

/// Distinguishes release tags from inspected HEAD revisions even when root `LICENSE`
/// bytes match (App. F.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetIdentityKind {
    ReleaseTag,
    InspectedHead,
}

/// Licence classification derived strictly from resolved `LICENSE` bytes (NEVER `Cargo.toml` SPDX).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenceClassification {
    /// Verified byte-identical `MIT License (with OpenAI/Anthropic Rider)` (SHA-256 `32a82e0a...`).
    #[serde(rename = "mit_with_openai_anthropic_rider")]
    MitWithOpenAiAnthropicRider,
    /// Verified non-rider permissive `LICENSE` bytes (e.g. `blake3` `LICENSE_CC0`) with zero
    /// rider clauses.
    PermissiveNoRider,
    /// Any modified, truncated, CRLF-altered, or unrecognized `LICENSE` bytes; fails closed as
    /// rider-restricted under `ADR-LIC-01`.
    UnknownOrModifiedLicenseBytes,
}

impl LicenceClassification {
    /// True iff this target carries the rider or unverified license bytes requiring `G-LIC-RIDER`
    /// enforcement under `OPEN-LIC-1`.
    pub const fn requires_rider_clearance(self) -> bool {
        !matches!(self, Self::PermissiveNoRider)
    }
}

/// Cryptographic trust class distinguishing owner-provisioned production review roots from
/// runtime-generated ephemeral test keys.
///
/// Bound directly into `RiderAdmissionReceipt.receipt_digest` so an `EphemeralTestOnly` receipt
/// is unmistakably typed and can never collide with or masquerade as an `Owner` receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustRootClass {
    /// Owner-provisioned production review trust root (`is_test_trust_root == false`).
    Owner,
    /// Runtime-only ephemeral test key (`is_test_trust_root == true`); NEVER valid as
    /// production evidence or for real-data / milestone gate admission.
    EphemeralTestOnly,
}

impl TrustRootClass {
    /// Stable canonical wire tag (`"owner"` or `"ephemeral_test_only"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::EphemeralTestOnly => "ephemeral_test_only",
        }
    }

    /// Cryptographic domain-separation tag bound into every `RiderDisposition` signing preimage
    /// for this trust class (`RIDER_SIGNING_DOMAIN_TAG` vs `RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG`).
    pub const fn signing_domain_tag(self) -> &'static str {
        match self {
            Self::Owner => RIDER_SIGNING_DOMAIN_TAG,
            Self::EphemeralTestOnly => RIDER_EPHEMERAL_TEST_SIGNING_DOMAIN_TAG,
        }
    }

    /// True iff receipts issued under this trust class are eligible as production evidence.
    pub const fn is_production_eligible(self) -> bool {
        matches!(self, Self::Owner)
    }
}

/// Explicit evaluation mode governing whether `TrustRootClass::EphemeralTestOnly` is accepted.
///
/// Defaults strictly to `ProductionOwnerOnly`, which refuses any test trust root with
/// `FQUARRY-REF-269` (exit 7). Callers exercising positive-path fixtures or F.1 mutations with
/// ephemeral runtime test keys must opt in explicitly via `evaluate_g_lic_rider_with_mode`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum GateEvaluationMode {
    #[default]
    ProductionOwnerOnly,
    EphemeralTestOnly,
}

/// Trusted review identity against which `xtask check-rider` / `fquarry-verify` verifies
/// `RiderDisposition.review_signature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustedReviewIdentity {
    pub key_id: String,
    pub algorithm: String,
    pub public_key_hex: String,
    /// True strictly for ephemeral keys generated inside tests; production trust roots require `false`.
    pub is_test_trust_root: bool,
}

impl TrustedReviewIdentity {
    /// Derive the typed `TrustRootClass` of this review identity.
    ///
    /// Any identity carrying `is_test_trust_root == true` OR a key ID in the reserved
    /// `ephemeral-test-only:` namespace classifies as `TrustRootClass::EphemeralTestOnly`.
    pub fn trust_class(&self) -> TrustRootClass {
        if self.is_test_trust_root || is_ephemeral_test_key_id(&self.key_id) {
            TrustRootClass::EphemeralTestOnly
        } else {
            TrustRootClass::Owner
        }
    }

    /// Enforce that this identity is an owner-provisioned production trust root
    /// (`is_test_trust_root == false` and non-ephemeral `key_id`); refuses test roots with
    /// `FQUARRY-REF-269` (exit 7).
    pub fn require_owner_trust_root(&self) -> Result<(), RiderRefusal> {
        if self.is_test_trust_root || is_ephemeral_test_key_id(&self.key_id) {
            return Err(RiderRefusal::new(
                RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                format!(
                    "trust root `{}` is test-only (is_test_trust_root={} or reserved `{EPHEMERAL_TEST_KEY_ID_PREFIX}` key_id) and is refused in production owner mode",
                    self.key_id, self.is_test_trust_root
                ),
            ));
        }
        Ok(())
    }
}

/// Pure outcome of cryptographic review-signature verification supplied by the tool/verifier
/// closure (`xtask check-rider` / `fquarry-verify`).
///
/// `Verified` binds `key_id`, `signature_hex`, `preimage_blake3`, and `trust_class`, which
/// `evaluate_g_lic_rider_with_mode` cross-checks against the disposition's own recomputed
/// `signing_preimage_digest()` and the caller's `GateEvaluationMode`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReviewSignatureCheck {
    UnsignedOrPending,
    UntrustedKey {
        key_id: String,
    },
    TestTrustRootRejected {
        key_id: String,
    },
    InvalidSignature {
        detail: String,
    },
    Verified {
        key_id: String,
        signature_hex: String,
        preimage_blake3: Digest,
        trust_class: TrustRootClass,
    },
}

/// Pure licensor permission state under `OPEN-LIC-1`.
///
/// Defaults strictly to `UnresolvedOpenLic1FailClosed`; no agent may construct
/// `VerifiedLicensorGrant` for real workflows while `OPEN-LIC-1` is unresolved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum OpenLic1PermissionStatus {
    #[default]
    UnresolvedOpenLic1FailClosed,
    VerifiedLicensorGrant {
        permission_id: String,
        workflow: WorkflowRef,
        resolved_dependency_manifest: Digest,
    },
}

/// Classify raw resolved `LICENSE` bytes strictly from their byte content and exact digests.
///
/// Intentionally takes NO `Cargo.toml` SPDX parameter so manifest SPDX labels (`E261`, `E579`)
/// can never override the actual `LICENSE` bytes.
pub fn classify_license_bytes(
    bytes: &[u8],
    sha256: &Digest,
    blake3: &Digest,
) -> LicenceClassification {
    if bytes.is_empty() || blake3_digest(bytes) != *blake3 {
        return LicenceClassification::UnknownOrModifiedLicenseBytes;
    }
    if sha256.as_str() == SUITE_RIDER_LICENSE_SHA256
        && blake3.as_str() == SUITE_RIDER_LICENSE_BLAKE3
        && (bytes.len() as u64) == SUITE_RIDER_LICENSE_BYTE_LEN
    {
        return LicenceClassification::MitWithOpenAiAnthropicRider;
    }
    let lower = String::from_utf8_lossy(bytes).to_ascii_lowercase();
    if RIDER_TEXT_MARKERS.iter().any(|m| lower.contains(m)) {
        return LicenceClassification::UnknownOrModifiedLicenseBytes;
    }
    if blake3.as_str() == BLAKE3_CC0_LICENSE_BLAKE3 {
        return LicenceClassification::PermissiveNoRider;
    }
    LicenceClassification::UnknownOrModifiedLicenseBytes
}

/// Descriptor identifying a resolved Franken-suite target prior to `LICENSE`-byte classification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetResolutionInput<'a> {
    pub target_key: &'a str,
    pub component: &'a str,
    pub closure: &'a str,
    pub posture: &'a str,
    pub pin_commit: &'a str,
    pub identity_kind: TargetIdentityKind,
    pub release_tag: Option<&'a str>,
    pub source_locator: &'a str,
    /// Untrusted `Cargo.toml` SPDX string recorded for audit contrast only (NEVER used for classification).
    pub manifest_spdx_claim: Option<&'a str>,
}

/// Resolved per-target `LICENSE` record within a workflow's dependency closure (App. F.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedLicenseTarget {
    pub target_key: String,
    pub component: String,
    pub closure: String,
    pub posture: String,
    pub pin_commit: String,
    pub identity_kind: TargetIdentityKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_tag: Option<String>,
    pub source_locator: String,
    /// Untrusted `Cargo.toml` `license` field recorded purely for audit contrast (`E261`, `E579`).
    /// `G-LIC-RIDER` NEVER uses this field to classify or clear a target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_spdx_claim: Option<String>,
    pub license_sha256: Digest,
    pub license_blake3: Digest,
    pub license_byte_len: u64,
    pub classification: LicenceClassification,
}

impl ResolvedLicenseTarget {
    /// Construct a validated `ResolvedLicenseTarget` from raw `LICENSE` bytes and their audited
    /// SHA-256 digest computed by the tool closure (`xtask check-rider`).
    pub fn from_resolved_license_digests(
        input: &TargetResolutionInput<'_>,
        license_bytes: &[u8],
        license_sha256: Digest,
    ) -> Result<Self, RiderRefusal> {
        let pin = FullCommitPin::parse(input.pin_commit)?;
        validate_target_identity(input.identity_kind, input.release_tag, &pin)?;
        if license_bytes.is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                format!(
                    "resolved target `{}` has empty LICENSE bytes",
                    input.target_key
                ),
            ));
        }
        let license_blake3 = blake3_digest(license_bytes);
        let classification =
            classify_license_bytes(license_bytes, &license_sha256, &license_blake3);
        Ok(Self {
            target_key: input.target_key.to_string(),
            component: input.component.to_string(),
            closure: input.closure.to_string(),
            posture: input.posture.to_string(),
            pin_commit: pin.0,
            identity_kind: input.identity_kind,
            release_tag: input.release_tag.map(str::to_string),
            source_locator: input.source_locator.to_string(),
            manifest_spdx_claim: input.manifest_spdx_claim.map(str::to_string),
            license_sha256,
            license_blake3,
            license_byte_len: license_bytes.len() as u64,
            classification,
        })
    }

    /// Validate full 40-hex commit pin and release-tag vs inspected-HEAD identity consistency.
    pub fn validate(&self) -> Result<(), RiderRefusal> {
        if self.target_key.trim().is_empty()
            || self.component.trim().is_empty()
            || self.closure.trim().is_empty()
            || self.posture.trim().is_empty()
            || self.source_locator.trim().is_empty()
        {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!(
                    "resolved license target `{}` has empty required metadata",
                    self.target_key
                ),
            ));
        }
        let pin = FullCommitPin::parse(&self.pin_commit)?;
        validate_target_identity(self.identity_kind, self.release_tag.as_deref(), &pin)?;
        if self.license_byte_len == 0 {
            return Err(RiderRefusal::new(
                RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                format!(
                    "resolved target `{}` has zero-length LICENSE bytes",
                    self.target_key
                ),
            ));
        }
        let matches_suite_rider = self.license_sha256.as_str() == SUITE_RIDER_LICENSE_SHA256
            && self.license_blake3.as_str() == SUITE_RIDER_LICENSE_BLAKE3
            && self.license_byte_len == SUITE_RIDER_LICENSE_BYTE_LEN;
        let touches_suite_rider_digest = self.license_sha256.as_str() == SUITE_RIDER_LICENSE_SHA256
            || self.license_blake3.as_str() == SUITE_RIDER_LICENSE_BLAKE3;
        match self.classification {
            LicenceClassification::MitWithOpenAiAnthropicRider => {
                if !matches_suite_rider {
                    return Err(RiderRefusal::new(
                        RiderRefusalReason::DependencyManifestMismatch,
                        format!(
                            "target `{}` classified MitWithOpenAiAnthropicRider without matching pinned suite LICENSE digests and byte length",
                            self.target_key
                        ),
                    ));
                }
            }
            LicenceClassification::PermissiveNoRider => {
                if touches_suite_rider_digest
                    || self.license_blake3.as_str() != BLAKE3_CC0_LICENSE_BLAKE3
                {
                    return Err(RiderRefusal::new(
                        RiderRefusalReason::DependencyManifestMismatch,
                        format!(
                            "target `{}` cannot claim PermissiveNoRider for unverified or rider-bearing LICENSE digests",
                            self.target_key
                        ),
                    ));
                }
            }
            LicenceClassification::UnknownOrModifiedLicenseBytes => {
                if matches_suite_rider {
                    return Err(RiderRefusal::new(
                        RiderRefusalReason::DependencyManifestMismatch,
                        format!(
                            "target `{}` matches pinned suite rider LICENSE bytes and must be classified MitWithOpenAiAnthropicRider",
                            self.target_key
                        ),
                    ));
                }
            }
        }
        Ok(())
    }
}

fn validate_target_identity(
    kind: TargetIdentityKind,
    release_tag: Option<&str>,
    pin: &FullCommitPin,
) -> Result<(), RiderRefusal> {
    match kind {
        TargetIdentityKind::ReleaseTag => {
            if release_tag.map(str::trim).unwrap_or("").is_empty() {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::InvalidTargetIdentity,
                    format!(
                        "ReleaseTag target at commit `{}` requires a non-empty release_tag",
                        pin.as_str()
                    ),
                ));
            }
        }
        TargetIdentityKind::InspectedHead => {
            if release_tag.is_some() {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::InvalidTargetIdentity,
                    format!(
                        "InspectedHead target at commit `{}` must not carry a release_tag (distinct identities per App. F.1)",
                        pin.as_str()
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// Complete resolved dependency manifest for one workflow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedClosureManifest {
    pub workflow: WorkflowRef,
    pub closure: String,
    pub targets: Vec<ResolvedLicenseTarget>,
}

#[derive(Serialize)]
struct CanonicalManifestTarget<'a> {
    classification: LicenceClassification,
    closure: &'a str,
    component: &'a str,
    identity_kind: TargetIdentityKind,
    license_blake3: &'a Digest,
    license_byte_len: u64,
    license_sha256: &'a Digest,
    pin_commit: &'a str,
    posture: &'a str,
    release_tag: Option<&'a str>,
    source_locator: &'a str,
}

#[derive(Serialize)]
struct CanonicalManifestPayload<'a> {
    closure: &'a str,
    schema: &'static str,
    targets: Vec<CanonicalManifestTarget<'a>>,
    workflow: &'a str,
}

impl ResolvedClosureManifest {
    /// Validate every target pin/identity and compute the deterministic BLAKE3-256 JCS digest
    /// bound by `RiderDisposition.resolved_dependency_manifest`.
    pub fn canonical_digest(&self) -> Result<Digest, RiderRefusal> {
        if self.targets.is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::DependencyManifestMismatch,
                format!(
                    "workflow `{}` resolved zero dependency targets",
                    self.workflow.as_str()
                ),
            ));
        }
        for target in &self.targets {
            target.validate()?;
        }
        let mut sorted: Vec<&ResolvedLicenseTarget> = self.targets.iter().collect();
        sorted.sort_by(|a, b| {
            (
                a.component.as_str(),
                a.closure.as_str(),
                a.posture.as_str(),
                a.pin_commit.as_str(),
                a.identity_kind,
                a.release_tag.as_deref().unwrap_or(""),
            )
                .cmp(&(
                    b.component.as_str(),
                    b.closure.as_str(),
                    b.posture.as_str(),
                    b.pin_commit.as_str(),
                    b.identity_kind,
                    b.release_tag.as_deref().unwrap_or(""),
                ))
        });

        let targets = sorted
            .into_iter()
            .map(|t| CanonicalManifestTarget {
                classification: t.classification,
                closure: &t.closure,
                component: &t.component,
                identity_kind: t.identity_kind,
                license_blake3: &t.license_blake3,
                license_byte_len: t.license_byte_len,
                license_sha256: &t.license_sha256,
                pin_commit: &t.pin_commit,
                posture: &t.posture,
                release_tag: t.release_tag.as_deref(),
                source_locator: &t.source_locator,
            })
            .collect();

        let payload = CanonicalManifestPayload {
            closure: &self.closure,
            schema: "fquarry.rider.resolved_manifest.v1",
            targets,
            workflow: self.workflow.as_str(),
        };
        let jcs = to_jcs_bytes(&payload, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to canonicalize ResolvedClosureManifest: {e}"),
            )
        })?;
        Ok(blake3_digest(&jcs))
    }

    /// True iff any target in this workflow closure carries the rider or unverified license bytes.
    pub fn has_rider_or_unverified_target(&self) -> bool {
        self.targets
            .iter()
            .any(|t| t.classification.requires_rider_clearance())
    }
}

/// Execution / access path evaluated recursively by `G-LIC-RIDER` (`ADR-LIC-01`, `ADJ-P-9`).
///
/// Wrapping a Restricted-Party model or external evaluation harness inside `SubprocessWrap`
/// or `HttpApiWrap` NEVER clears the rider (`App. F.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AccessPath {
    LocalOwnerDeterministic,
    LocalOwnerScripted,
    LocalOwnerBuildAndTest,
    LocalOwnerSubprocessFixture {
        binary: String,
    },
    SubprocessWrap {
        inner: Box<AccessPath>,
    },
    HttpApiWrap {
        endpoint: String,
        inner: Box<AccessPath>,
    },
    RestrictedPartyHostedModel {
        provider: String,
        model_ref: String,
    },
    ExternalEvaluationHarness {
        operator: String,
    },
    ExternalDistribution {
        audience: String,
    },
}

impl AccessPath {
    /// Recursively inspect the access path (unwrapping subprocess and HTTP API wrappers) to
    /// detect any Restricted-Party-hosted model, external evaluation harness, non-allowlisted
    /// subprocess fixture binary, non-loopback HTTP endpoint, or external distribution requiring
    /// `OPEN-LIC-1` permission.
    pub fn requires_open_lic_1_permission(&self) -> bool {
        match self {
            Self::LocalOwnerDeterministic
            | Self::LocalOwnerScripted
            | Self::LocalOwnerBuildAndTest => false,
            Self::LocalOwnerSubprocessFixture { binary } => {
                !ALLOWED_LOCAL_SUBPROCESS_FIXTURE_BINARIES.contains(&binary.as_str())
            }
            Self::SubprocessWrap { inner } => inner.requires_open_lic_1_permission(),
            Self::HttpApiWrap { endpoint, inner } => {
                !is_strictly_loopback_http_endpoint(endpoint)
                    || inner.requires_open_lic_1_permission()
            }
            Self::RestrictedPartyHostedModel { .. }
            | Self::ExternalEvaluationHarness { .. }
            | Self::ExternalDistribution { .. } => true,
        }
    }
}

fn is_strictly_loopback_http_endpoint(endpoint: &str) -> bool {
    let Some(rest) = endpoint.strip_prefix("http://") else {
        return false;
    };
    if rest.is_empty() || rest.contains('@') || rest.bytes().any(|b| b.is_ascii_whitespace()) {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = if let Some(bracketed) = authority.strip_prefix('[') {
        match bracketed.split_once(']') {
            Some((h, tail)) if tail.is_empty() || tail.starts_with(':') => h,
            _ => return false,
        }
    } else {
        authority.split(':').next().unwrap_or("")
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

/// Structured access-plan specification whose canonical BLAKE3-256 JCS digest is bound by
/// `RiderDisposition.access_plan`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessPlanSpec {
    pub access_path: AccessPath,
    pub external_harness_access: bool,
    pub network_egress: String,
}

#[derive(Serialize)]
struct CanonicalAccessPlan<'a> {
    access_path: &'a AccessPath,
    external_harness_access: bool,
    network_egress: &'a str,
    schema: &'static str,
}

impl AccessPlanSpec {
    /// Deterministic BLAKE3-256 JCS digest bound into `RiderDisposition.access_plan`.
    pub fn canonical_digest(&self) -> Result<Digest, RiderRefusal> {
        let payload = CanonicalAccessPlan {
            access_path: &self.access_path,
            external_harness_access: self.external_harness_access,
            network_egress: &self.network_egress,
            schema: "fquarry.rider.access_plan.v1",
        };
        let jcs = to_jcs_bytes(&payload, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to canonicalize AccessPlanSpec: {e}"),
            )
        })?;
        Ok(blake3_digest(&jcs))
    }

    /// True iff this access plan invokes a Restricted-Party model, external evaluation harness,
    /// external distribution, or non-allowlisted network egress (recursively unwrapping
    /// subprocess/HTTP wrappers). Fails closed for any `network_egress` outside
    /// `ALLOWED_LOCAL_NETWORK_EGRESS`.
    pub fn requires_open_lic_1_permission(&self) -> bool {
        let egress_allowed = ALLOWED_LOCAL_NETWORK_EGRESS.contains(&self.network_egress.as_str());
        self.external_harness_access
            || !egress_allowed
            || self.access_path.requires_open_lic_1_permission()
    }
}

/// Exposed artifact allowlist whose set-canonical BLAKE3-256 JCS digest is bound by
/// `RiderDisposition.artifact_allowlist`. Order-independent (Property (c)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactAllowlistSpec {
    pub artifacts: Vec<String>,
}

#[derive(Serialize)]
struct CanonicalArtifactAllowlist<'a> {
    artifacts: Vec<&'a str>,
    schema: &'static str,
}

impl ArtifactAllowlistSpec {
    /// Deterministic order-independent BLAKE3-256 JCS digest over sorted unique artifacts.
    pub fn canonical_digest(&self) -> Result<Digest, RiderRefusal> {
        let mut set = BTreeSet::new();
        for art in &self.artifacts {
            let trimmed = art.trim();
            if trimmed.is_empty() {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::SchemaOrDecodeError,
                    "artifact allowlist contains empty artifact entry",
                ));
            }
            set.insert(trimmed.to_string());
        }
        let payload = CanonicalArtifactAllowlist {
            artifacts: set.iter().map(String::as_str).collect(),
            schema: "fquarry.rider.artifact_allowlist.v1",
        };
        let jcs = to_jcs_bytes(&payload, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to canonicalize ArtifactAllowlistSpec: {e}"),
            )
        })?;
        Ok(blake3_digest(&jcs))
    }
}

/// Fail-closed Restricted-Party predicate over a single `PrincipalId` (actor or beneficiary).
///
/// Uses a strict owner-only allowlist (`owner:<safe-local-id>`) plus defense-in-depth token
/// screening on the suffix: ANY principal outside `owner:<safe-local-id>` — including
/// `gpt-4o:hosted`, `open ai:affiliate`, `azure-oai:runner`, `affiliate:third-party`, empty
/// identifiers, or any `owner:` suffix naming a Restricted Party — returns `true` and is
/// refused under `OPEN-LIC-1` absent a verified licensor grant (`LICENSE:18-39`, `ADR-LIC-01`).
pub fn is_restricted_party_principal(principal: &PrincipalId) -> bool {
    let trimmed = principal.as_str().trim();
    let Some(suffix) = trimmed.strip_prefix(OWNER_PRINCIPAL_PREFIX) else {
        return true;
    };
    if suffix.is_empty() {
        return true;
    }
    if !suffix.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.' | b':')
    }) {
        return true;
    }
    let compact: String = suffix
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    RESTRICTED_PARTY_SUFFIX_DENY_TOKENS
        .iter()
        .any(|tok| suffix.contains(tok) || compact.contains(tok))
}

fn canonical_principal_set(principals: &[PrincipalId]) -> Result<BTreeSet<String>, RiderRefusal> {
    if principals.is_empty() {
        return Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            "principal list (actors/beneficiaries) must be non-empty",
        ));
    }
    let mut set = BTreeSet::new();
    for p in principals {
        let s = p.as_str().trim();
        if s.is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "principal list contains empty PrincipalId",
            ));
        }
        set.insert(s.to_string());
    }
    Ok(set)
}

/// Actual runtime/build/evaluation workflow request evaluated by `G-LIC-RIDER` before use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowExecutionRequest {
    pub workflow: WorkflowRef,
    pub closure_manifest: ResolvedClosureManifest,
    pub actors: Vec<PrincipalId>,
    pub beneficiaries: Vec<PrincipalId>,
    pub access_plan_spec: AccessPlanSpec,
    pub artifact_allowlist_spec: ArtifactAllowlistSpec,
    pub current_utc: i64,
    pub current_revocation_epoch: EpochRef,
    /// Explicitly captures the rejected `distribution_targets.toml = []` workaround (App. F.1):
    /// setting this `true` NEVER clears a Restricted-Party or external-harness workflow.
    pub has_empty_distribution_targets: bool,
}

/// Producer-side admission receipt returned when `G-LIC-RIDER` admits a workflow.
///
/// Carries `trust_class` (`Owner` vs `EphemeralTestOnly`) and `eligible_for_production_evidence`,
/// both bound directly into `receipt_digest` so a test-only receipt can never collide with or be
/// accepted as production owner-signed evidence. Independent `Pass` belongs solely to `fquarry-verify`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderAdmissionReceipt {
    pub workflow: WorkflowRef,
    pub resolved_dependency_manifest: Digest,
    pub license_sha256_digests: Vec<(String, Digest)>,
    pub evaluated_utc: i64,
    pub revocation_epoch: EpochRef,
    pub open_lic_1_default_enforced: bool,
    pub trust_class: TrustRootClass,
    pub eligible_for_production_evidence: bool,
    pub producer_verdict: String,
    pub receipt_digest: Digest,
}

/// Producer verdict string for owner-trusted self-verified admissions (`TrustRootClass::Owner`).
pub const PRODUCER_VERDICT_OWNER_SELF_VERIFIED: &str = "PassSelfVerified";
/// Producer verdict string for ephemeral test-only admissions (`TrustRootClass::EphemeralTestOnly`).
pub const PRODUCER_VERDICT_TEST_ONLY: &str = "TestOnlyNotProductionEvidence";

impl RiderAdmissionReceipt {
    /// Recompute the canonical BLAKE3-256 JCS `receipt_digest` over every bound receipt field,
    /// including `open_lic_1_default_enforced`, `trust_class`, `eligible_for_production_evidence`,
    /// and `producer_verdict`.
    pub fn compute_expected_digest(&self) -> Result<Digest, RiderRefusal> {
        ReceiptPreimage {
            eligible_for_production_evidence: self.eligible_for_production_evidence,
            evaluated_utc: self.evaluated_utc,
            license_sha256_digests: &self.license_sha256_digests,
            open_lic_1_default_enforced: self.open_lic_1_default_enforced,
            producer_verdict: &self.producer_verdict,
            resolved_dependency_manifest: &self.resolved_dependency_manifest,
            revocation_epoch: self.revocation_epoch.as_str(),
            schema: "fquarry.rider.admission_receipt.v2",
            trust_class: self.trust_class,
            workflow: self.workflow.as_str(),
        }
        .digest()
    }

    /// Verify internal consistency between `trust_class`, `eligible_for_production_evidence`,
    /// `producer_verdict`, and `receipt_digest` (rejects tampered receipts with `FQUARRY-REF-269`).
    pub fn verify_integrity(&self) -> Result<(), RiderRefusal> {
        let expected_eligible = self.trust_class.is_production_eligible();
        let expected_verdict = match self.trust_class {
            TrustRootClass::Owner => PRODUCER_VERDICT_OWNER_SELF_VERIFIED,
            TrustRootClass::EphemeralTestOnly => PRODUCER_VERDICT_TEST_ONLY,
        };
        if self.eligible_for_production_evidence != expected_eligible
            || self.producer_verdict != expected_verdict
        {
            return Err(RiderRefusal::new(
                RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                format!(
                    "RiderAdmissionReceipt trust_class {:?} disagrees with eligible_for_production_evidence={} or producer_verdict `{}`",
                    self.trust_class, self.eligible_for_production_evidence, self.producer_verdict
                ),
            ));
        }
        let recomputed = self.compute_expected_digest()?;
        if recomputed != self.receipt_digest {
            return Err(RiderRefusal::new(
                RiderRefusalReason::InvalidReviewSignature,
                format!(
                    "RiderAdmissionReceipt receipt_digest mismatch: recomputed {} vs stored {}",
                    recomputed, self.receipt_digest
                ),
            ));
        }
        Ok(())
    }

    /// Enforce that this receipt is valid owner-class production evidence; refuses any
    /// `EphemeralTestOnly` or tampered receipt with `FQUARRY-REF-269` (exit 7).
    pub fn require_production_evidence(&self) -> Result<(), RiderRefusal> {
        self.verify_integrity()?;
        if !self.trust_class.is_production_eligible() || !self.eligible_for_production_evidence {
            return Err(RiderRefusal::new(
                RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                format!(
                    "workflow `{}` receipt has trust_class `{}` and can never be read as production evidence",
                    self.workflow.as_str(),
                    self.trust_class.as_str()
                ),
            ));
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct ReceiptPreimage<'a> {
    eligible_for_production_evidence: bool,
    evaluated_utc: i64,
    license_sha256_digests: &'a [(String, Digest)],
    open_lic_1_default_enforced: bool,
    producer_verdict: &'a str,
    resolved_dependency_manifest: &'a Digest,
    revocation_epoch: &'a str,
    schema: &'static str,
    trust_class: TrustRootClass,
    workflow: &'a str,
}

impl ReceiptPreimage<'_> {
    fn digest(&self) -> Result<Digest, RiderRefusal> {
        let receipt_jcs = to_jcs_bytes(self, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("failed to canonicalize RiderAdmissionReceipt: {e}"),
            )
        })?;
        Ok(blake3_digest(&receipt_jcs))
    }
}

/// Pure `G-LIC-RIDER` evaluator in strict production mode (`GateEvaluationMode::ProductionOwnerOnly`,
/// `ADR-LIC-01`, `INV-LIC-1`).
///
/// Refuses with `FQUARRY-REF-269` (exit 7, remedy `fquarry policy rider-status --show-open OPEN-LIC-1`)
/// on any pin, LICENSE-byte, scope, actor, beneficiary, access-plan, allowlist, validity-window,
/// revocation-epoch, signature, `EphemeralTestOnly` trust root, or `OPEN-LIC-1` violation.
pub fn evaluate_g_lic_rider(
    request: &WorkflowExecutionRequest,
    disposition: &RiderDisposition,
    signature_check: &ReviewSignatureCheck,
    permission_status: &OpenLic1PermissionStatus,
) -> Result<RiderAdmissionReceipt, RiderRefusal> {
    evaluate_g_lic_rider_with_mode(
        request,
        disposition,
        signature_check,
        permission_status,
        GateEvaluationMode::ProductionOwnerOnly,
    )
}

/// Pure `G-LIC-RIDER` evaluator with explicit `GateEvaluationMode` (`ProductionOwnerOnly` vs
/// `EphemeralTestOnly`).
///
/// `TrustRootClass::EphemeralTestOnly` is REFUSED unless `mode == GateEvaluationMode::EphemeralTestOnly`,
/// and any receipt emitted under `EphemeralTestOnly` carries `trust_class = EphemeralTestOnly`,
/// `eligible_for_production_evidence = false`, and `producer_verdict = "TestOnlyNotProductionEvidence"`,
/// all bound into `receipt_digest`.
pub fn evaluate_g_lic_rider_with_mode(
    request: &WorkflowExecutionRequest,
    disposition: &RiderDisposition,
    signature_check: &ReviewSignatureCheck,
    permission_status: &OpenLic1PermissionStatus,
    mode: GateEvaluationMode,
) -> Result<RiderAdmissionReceipt, RiderRefusal> {
    // 1. Validate workflow identity match.
    if request.workflow != disposition.workflow
        || request.closure_manifest.workflow != request.workflow
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::WorkflowMismatch,
            format!(
                "workflow mismatch: request `{}` (manifest `{}`) vs disposition `{}`",
                request.workflow.as_str(),
                request.closure_manifest.workflow.as_str(),
                disposition.workflow.as_str()
            ),
        ));
    }

    // 2. Validate full 40-hex commit pins, distinct target identities, and recompute manifest
    //    digest directly from resolved LICENSE bytes (never SPDX).
    let actual_manifest_digest = request.closure_manifest.canonical_digest()?;
    if actual_manifest_digest != disposition.resolved_dependency_manifest {
        return Err(RiderRefusal::new(
            RiderRefusalReason::DependencyManifestMismatch,
            format!(
                "resolved dependency manifest digest mismatch for workflow `{}`: actual {} vs disposition {} (stale or LICENSE bytes changed)",
                request.workflow.as_str(),
                actual_manifest_digest,
                disposition.resolved_dependency_manifest
            ),
        ));
    }

    // 3. Match canonicalized (order-independent) actors and beneficiaries sets.
    let actual_actors = canonical_principal_set(&request.actors)?;
    let disp_actors = canonical_principal_set(&disposition.actors)?;
    if actual_actors != disp_actors {
        return Err(RiderRefusal::new(
            RiderRefusalReason::ActorsMismatch,
            format!(
                "actors mismatch for workflow `{}`: actual {:?} vs disposition {:?}",
                request.workflow.as_str(),
                actual_actors,
                disp_actors
            ),
        ));
    }

    let actual_beneficiaries = canonical_principal_set(&request.beneficiaries)?;
    let disp_beneficiaries = canonical_principal_set(&disposition.beneficiaries)?;
    if actual_beneficiaries != disp_beneficiaries {
        return Err(RiderRefusal::new(
            RiderRefusalReason::BeneficiariesMismatch,
            format!(
                "beneficiaries mismatch for workflow `{}`: actual {:?} vs disposition {:?}",
                request.workflow.as_str(),
                actual_beneficiaries,
                disp_beneficiaries
            ),
        ));
    }

    // 4. Match access plan digest and order-independent artifact allowlist digest.
    let actual_access_digest = request.access_plan_spec.canonical_digest()?;
    if actual_access_digest != disposition.access_plan {
        return Err(RiderRefusal::new(
            RiderRefusalReason::AccessPlanMismatch,
            format!(
                "access_plan digest mismatch for workflow `{}`: actual {} vs disposition {}",
                request.workflow.as_str(),
                actual_access_digest,
                disposition.access_plan
            ),
        ));
    }

    let actual_allowlist_digest = request.artifact_allowlist_spec.canonical_digest()?;
    if actual_allowlist_digest != disposition.artifact_allowlist {
        return Err(RiderRefusal::new(
            RiderRefusalReason::ArtifactAllowlistMismatch,
            format!(
                "artifact_allowlist digest mismatch for workflow `{}`: actual {} vs disposition {}",
                request.workflow.as_str(),
                actual_allowlist_digest,
                disposition.artifact_allowlist
            ),
        ));
    }

    // 5. Enforce non-empty half-open validity interval `[start_utc, end_utc)`.
    let validity =
        HalfOpenInterval::new(disposition.validity.start_utc, disposition.validity.end_utc)?;
    if !validity.contains(request.current_utc) {
        return Err(RiderRefusal::new(
            RiderRefusalReason::OutsideValidityWindow,
            format!(
                "workflow `{}` evaluated at {} outside half-open validity [{}, {})",
                request.workflow.as_str(),
                request.current_utc,
                validity.start_utc,
                validity.end_utc
            ),
        ));
    }

    // 6. Enforce exact current revocation epoch.
    if request.current_revocation_epoch != disposition.revocation_epoch {
        return Err(RiderRefusal::new(
            RiderRefusalReason::RevocationEpochMismatch,
            format!(
                "revocation epoch mismatch for workflow `{}`: current `{}` vs disposition `{}`",
                request.workflow.as_str(),
                request.current_revocation_epoch.as_str(),
                disposition.revocation_epoch.as_str()
            ),
        ));
    }

    // 7. Enforce review signature verification bound to this exact disposition preimage (INV-LIC-1).
    if disposition.review_signature.status != SignatureStatus::Signed {
        return Err(RiderRefusal::new(
            RiderRefusalReason::PendingOwnerReviewSignature,
            format!(
                "disposition for workflow `{}` is unsigned / pending owner review (no agent may sign real dispositions)",
                request.workflow.as_str()
            ),
        ));
    }
    let verified_trust_class = match signature_check {
        ReviewSignatureCheck::UnsignedOrPending => {
            return Err(RiderRefusal::new(
                RiderRefusalReason::PendingOwnerReviewSignature,
                format!(
                    "no owner-provisioned trusted review identity present for workflow `{}`; disposition stays unsigned / pending",
                    request.workflow.as_str()
                ),
            ));
        }
        ReviewSignatureCheck::UntrustedKey { key_id } => {
            return Err(RiderRefusal::new(
                RiderRefusalReason::UntrustedReviewKey,
                format!(
                    "review signature key `{key_id}` is not in the trusted review identity set for workflow `{}`",
                    request.workflow.as_str()
                ),
            ));
        }
        ReviewSignatureCheck::TestTrustRootRejected { key_id } => {
            return Err(RiderRefusal::new(
                RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                format!(
                    "test trust root `{key_id}` is refused in production mode for workflow `{}`",
                    request.workflow.as_str()
                ),
            ));
        }
        ReviewSignatureCheck::InvalidSignature { detail } => {
            return Err(RiderRefusal::new(
                RiderRefusalReason::InvalidReviewSignature,
                format!(
                    "review signature verification failed for workflow `{}`: {detail}",
                    request.workflow.as_str()
                ),
            ));
        }
        ReviewSignatureCheck::Verified {
            key_id,
            signature_hex,
            preimage_blake3,
            trust_class,
        } => {
            let effective_trust_class = if *trust_class == TrustRootClass::EphemeralTestOnly
                || is_ephemeral_test_key_id(key_id)
                || is_ephemeral_test_key_id(&disposition.review_signature.key_id)
            {
                TrustRootClass::EphemeralTestOnly
            } else {
                TrustRootClass::Owner
            };
            if effective_trust_class == TrustRootClass::EphemeralTestOnly
                && mode != GateEvaluationMode::EphemeralTestOnly
            {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                    format!(
                        "ephemeral test trust root `{key_id}` is refused unless caller explicitly selects GateEvaluationMode::EphemeralTestOnly (workflow `{}`)",
                        request.workflow.as_str()
                    ),
                ));
            }
            if key_id != &disposition.review_signature.key_id {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::UntrustedReviewKey,
                    format!(
                        "disposition review key `{}` does not match verified key `{key_id}`",
                        disposition.review_signature.key_id
                    ),
                ));
            }
            let expected_preimage_blake3 =
                disposition.signing_preimage_digest_for_trust_class(effective_trust_class)?;
            if signature_hex != &disposition.review_signature.signature_hex
                || preimage_blake3 != &expected_preimage_blake3
            {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::InvalidReviewSignature,
                    format!(
                        "signature verification attestation does not match disposition preimage or signature bytes for workflow `{}`",
                        request.workflow.as_str()
                    ),
                ));
            }
            effective_trust_class
        }
    };

    // 8. Enforce ADR-LIC-01 / OPEN-LIC-1 fail-closed default on Restricted-Party / external
    //    harness / external distribution scope (subprocess wrap, HTTP API wrap, and empty
    //    `distribution_targets.toml` NEVER clear the rider).
    let actor_restricted = request.actors.iter().any(is_restricted_party_principal);
    let beneficiary_restricted = request
        .beneficiaries
        .iter()
        .any(is_restricted_party_principal);
    let access_restricted = request.access_plan_spec.requires_open_lic_1_permission();
    let rider_in_closure = request.closure_manifest.has_rider_or_unverified_target();

    if rider_in_closure && (actor_restricted || beneficiary_restricted || access_restricted) {
        let _empty_dist_never_clears = request.has_empty_distribution_targets;
        match (disposition.licensor_permission.as_ref(), permission_status) {
            (
                Some(perm),
                OpenLic1PermissionStatus::VerifiedLicensorGrant {
                    permission_id,
                    workflow,
                    resolved_dependency_manifest,
                },
            ) if &perm.permission_id == permission_id
                && workflow == &request.workflow
                && resolved_dependency_manifest == &actual_manifest_digest
                && perm.scope_digest == actual_manifest_digest => {}
            _ => {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::RestrictedPartyWithoutPermission,
                    format!(
                        "Restricted-Party / external-harness workflow `{}` refused fail-closed under OPEN-LIC-1 (actor_restricted={actor_restricted}, beneficiary_restricted={beneficiary_restricted}, access_restricted={access_restricted}; subprocess/HTTP wrappers and empty distribution_targets.toml do not clear the rider)",
                        request.workflow.as_str()
                    ),
                ));
            }
        }
    } else if let Some(perm) = disposition.licensor_permission.as_ref() {
        // Even on a local workflow, an attached licensor_permission receipt must match a
        // verified grant so forged or mutated permission fields never slip through.
        let valid_grant = matches!(
            permission_status,
            OpenLic1PermissionStatus::VerifiedLicensorGrant {
                permission_id,
                workflow,
                resolved_dependency_manifest,
            } if &perm.permission_id == permission_id
                && workflow == &request.workflow
                && resolved_dependency_manifest == &actual_manifest_digest
                && perm.scope_digest == actual_manifest_digest
        );
        if !valid_grant {
            return Err(RiderRefusal::new(
                RiderRefusalReason::UnverifiedLicensorPermission,
                format!(
                    "unverified licensor_permission `{}` attached to workflow `{}` under OPEN-LIC-1 fail-closed default",
                    perm.permission_id,
                    request.workflow.as_str()
                ),
            ));
        }
    }

    let mut license_sha256_digests: Vec<(String, Digest)> = request
        .closure_manifest
        .targets
        .iter()
        .map(|t| (t.target_key.clone(), t.license_sha256.clone()))
        .collect();
    license_sha256_digests.sort_by(|a, b| a.0.cmp(&b.0));

    let open_lic_1_default_enforced = matches!(
        permission_status,
        OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed
    );
    let eligible_for_production_evidence = verified_trust_class.is_production_eligible();
    let producer_verdict = match verified_trust_class {
        TrustRootClass::Owner => PRODUCER_VERDICT_OWNER_SELF_VERIFIED,
        TrustRootClass::EphemeralTestOnly => PRODUCER_VERDICT_TEST_ONLY,
    };
    let receipt_digest = ReceiptPreimage {
        eligible_for_production_evidence,
        evaluated_utc: request.current_utc,
        license_sha256_digests: &license_sha256_digests,
        open_lic_1_default_enforced,
        producer_verdict,
        resolved_dependency_manifest: &actual_manifest_digest,
        revocation_epoch: request.current_revocation_epoch.as_str(),
        schema: "fquarry.rider.admission_receipt.v2",
        trust_class: verified_trust_class,
        workflow: request.workflow.as_str(),
    }
    .digest()?;

    Ok(RiderAdmissionReceipt {
        workflow: request.workflow.clone(),
        resolved_dependency_manifest: actual_manifest_digest,
        license_sha256_digests,
        evaluated_utc: request.current_utc,
        revocation_epoch: request.current_revocation_epoch.clone(),
        open_lic_1_default_enforced,
        trust_class: verified_trust_class,
        eligible_for_production_evidence,
        producer_verdict: producer_verdict.to_string(),
        receipt_digest,
    })
}

/// Outcome of re-checking BD-016's FA subprocess fixture workflow under GATE-LIC-01 (App. F.1).
///
/// A refused or stale FA `RiderDisposition` withdraws BD-016's fixture receipts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum FaFixtureReceiptOutcome {
    Retained {
        admission: RiderAdmissionReceipt,
        retained_receipt_ids: Vec<String>,
    },
    Withdrawn {
        withdrawn_receipt_ids: Vec<String>,
        refusal: RiderRefusal,
    },
}

/// Re-check the BD-016 FA subprocess fixture workflow in strict production mode
/// (`GateEvaluationMode::ProductionOwnerOnly`, App. F.1).
pub fn recheck_fa_fixture_workflow(
    fa_request: &WorkflowExecutionRequest,
    fa_disposition: &RiderDisposition,
    bd016_fixture_receipt_ids: &[String],
    signature_check: &ReviewSignatureCheck,
    permission_status: &OpenLic1PermissionStatus,
) -> FaFixtureReceiptOutcome {
    recheck_fa_fixture_workflow_with_mode(
        fa_request,
        fa_disposition,
        bd016_fixture_receipt_ids,
        signature_check,
        permission_status,
        GateEvaluationMode::ProductionOwnerOnly,
    )
}

/// Re-check the BD-016 FA subprocess fixture workflow with an explicit `GateEvaluationMode`.
pub fn recheck_fa_fixture_workflow_with_mode(
    fa_request: &WorkflowExecutionRequest,
    fa_disposition: &RiderDisposition,
    bd016_fixture_receipt_ids: &[String],
    signature_check: &ReviewSignatureCheck,
    permission_status: &OpenLic1PermissionStatus,
    mode: GateEvaluationMode,
) -> FaFixtureReceiptOutcome {
    match evaluate_g_lic_rider_with_mode(
        fa_request,
        fa_disposition,
        signature_check,
        permission_status,
        mode,
    ) {
        Ok(admission) => FaFixtureReceiptOutcome::Retained {
            admission,
            retained_receipt_ids: bd016_fixture_receipt_ids.to_vec(),
        },
        Err(refusal) => FaFixtureReceiptOutcome::Withdrawn {
            withdrawn_receipt_ids: bd016_fixture_receipt_ids.to_vec(),
            refusal,
        },
    }
}

/// Complete registry schema persisted in `registries/rider_dispositions.toml` (`FMT-RIDER-1`).
///
/// `#[serde(deny_unknown_fields)]` guarantees strict decoding: any unknown field is refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderDispositionRegistry {
    pub schema_version: String,
    pub milestone: String,
    pub open_lic_1_status: String,
    pub open_lic_1_refusal_code: String,
    pub open_lic_1_remedy: String,
    pub suite_rider_license_sha256: Digest,
    pub suite_rider_license_blake3: Digest,
    pub suite_rider_license_byte_len: u64,
    pub current_revocation_epoch: EpochRef,
    pub targets: Vec<ResolvedLicenseTarget>,
    pub dispositions: Vec<RegistryDispositionEntry>,
}

/// One workflow row in `registries/rider_dispositions.toml`, pairing the 10 verbatim
/// `FMT-RIDER-1` fields with the workflow's declarative target keys, access plan, and allowlist
/// so `G-LIC-RIDER` and `xtask check-rider` can independently recompute every digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryDispositionEntry {
    pub workflow: WorkflowRef,
    pub closure: String,
    pub target_keys: Vec<String>,
    pub resolved_dependency_manifest: Digest,
    pub actors: Vec<PrincipalId>,
    pub beneficiaries: Vec<PrincipalId>,
    pub access_plan: Digest,
    pub artifact_allowlist: Digest,
    pub validity: HalfOpenInterval,
    pub revocation_epoch: EpochRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licensor_permission: Option<PermissionReceiptRef>,
    pub review_signature: SignatureReceiptRef,
    pub access_plan_spec: AccessPlanSpec,
    pub artifact_allowlist_spec: ArtifactAllowlistSpec,
}

impl RegistryDispositionEntry {
    /// Extract the verbatim 10-field §38.4 `RiderDisposition`.
    pub fn to_disposition(&self) -> RiderDisposition {
        RiderDisposition {
            workflow: self.workflow.clone(),
            resolved_dependency_manifest: self.resolved_dependency_manifest.clone(),
            actors: self.actors.clone(),
            beneficiaries: self.beneficiaries.clone(),
            access_plan: self.access_plan.clone(),
            artifact_allowlist: self.artifact_allowlist.clone(),
            validity: self.validity,
            revocation_epoch: self.revocation_epoch.clone(),
            licensor_permission: self.licensor_permission.clone(),
            review_signature: self.review_signature.clone(),
        }
    }
}

impl RiderDispositionRegistry {
    /// Validate schema version, pinned constants, target pins/identities, unique workflow IDs,
    /// and exact digest consistency across every row in `registries/rider_dispositions.toml`.
    pub fn validate(&self) -> Result<(), RiderRefusal> {
        if self.schema_version != FMT_RIDER_1 {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!(
                    "unsupported rider registry schema_version `{}`; expected `{FMT_RIDER_1}`",
                    self.schema_version
                ),
            ));
        }
        if self.open_lic_1_status != OPEN_LIC_1_UNRESOLVED_STATUS {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!(
                    "invalid rider registry open_lic_1_status `{}`; expected `{OPEN_LIC_1_UNRESOLVED_STATUS}` while OPEN-LIC-1 is unresolved",
                    self.open_lic_1_status
                ),
            ));
        }
        if self.open_lic_1_refusal_code != FQUARRY_REF_269
            || self.open_lic_1_remedy != FQUARRY_REF_269_REMEDY
        {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "rider registry OPEN-LIC-1 refusal code or remedy diverges from §38.6",
            ));
        }
        if self.suite_rider_license_sha256.as_str() != SUITE_RIDER_LICENSE_SHA256
            || self.suite_rider_license_blake3.as_str() != SUITE_RIDER_LICENSE_BLAKE3
            || self.suite_rider_license_byte_len != SUITE_RIDER_LICENSE_BYTE_LEN
        {
            return Err(RiderRefusal::new(
                RiderRefusalReason::DependencyManifestMismatch,
                "rider registry suite LICENSE digest constants diverge from App. F.1 pins",
            ));
        }
        if self.targets.is_empty() || self.dispositions.is_empty() {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                "rider registry must contain at least one target and one disposition",
            ));
        }
        let _ = EpochRef::new(self.current_revocation_epoch.0.clone())?;

        let mut target_keys = BTreeSet::new();
        for t in &self.targets {
            t.validate()?;
            if !target_keys.insert(t.target_key.clone()) {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::SchemaOrDecodeError,
                    format!("duplicate target_key `{}` in rider registry", t.target_key),
                ));
            }
        }

        let mut workflows = BTreeSet::new();
        for row in &self.dispositions {
            let _ = WorkflowRef::new(row.workflow.0.clone())?;
            let _ = EpochRef::new(row.revocation_epoch.0.clone())?;
            let _ = canonical_principal_set(&row.actors)?;
            let _ = canonical_principal_set(&row.beneficiaries)?;
            if !workflows.insert(row.workflow.0.clone()) {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::SchemaOrDecodeError,
                    format!("duplicate workflow `{}` in rider registry", row.workflow.0),
                ));
            }
            let _ = HalfOpenInterval::new(row.validity.start_utc, row.validity.end_utc)?;
            let manifest = self.build_closure_manifest(row)?;
            let expected_manifest = manifest.canonical_digest()?;
            if expected_manifest != row.resolved_dependency_manifest {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::DependencyManifestMismatch,
                    format!(
                        "workflow `{}` resolved_dependency_manifest digest mismatch: computed {} vs stored {}",
                        row.workflow.0, expected_manifest, row.resolved_dependency_manifest
                    ),
                ));
            }
            let expected_access = row.access_plan_spec.canonical_digest()?;
            if expected_access != row.access_plan {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::AccessPlanMismatch,
                    format!(
                        "workflow `{}` access_plan digest mismatch: computed {} vs stored {}",
                        row.workflow.0, expected_access, row.access_plan
                    ),
                ));
            }
            let expected_allow = row.artifact_allowlist_spec.canonical_digest()?;
            if expected_allow != row.artifact_allowlist {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::ArtifactAllowlistMismatch,
                    format!(
                        "workflow `{}` artifact_allowlist digest mismatch: computed {} vs stored {}",
                        row.workflow.0, expected_allow, row.artifact_allowlist
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Look up one workflow disposition row by `workflow` name.
    pub fn find_workflow(&self, workflow: &str) -> Option<&RegistryDispositionEntry> {
        self.dispositions.iter().find(|d| d.workflow.0 == workflow)
    }

    /// Resolve the `ResolvedClosureManifest` for a registry workflow entry from `self.targets`.
    pub fn build_closure_manifest(
        &self,
        entry: &RegistryDispositionEntry,
    ) -> Result<ResolvedClosureManifest, RiderRefusal> {
        let mut resolved = Vec::with_capacity(entry.target_keys.len());
        for key in &entry.target_keys {
            let target = self
                .targets
                .iter()
                .find(|t| &t.target_key == key)
                .ok_or_else(|| {
                    RiderRefusal::new(
                        RiderRefusalReason::DependencyManifestMismatch,
                        format!(
                            "workflow `{}` references unknown target_key `{key}`",
                            entry.workflow.0
                        ),
                    )
                })?;
            resolved.push(target.clone());
        }
        Ok(ResolvedClosureManifest {
            workflow: entry.workflow.clone(),
            closure: entry.closure.clone(),
            targets: resolved,
        })
    }

    /// Build a `WorkflowExecutionRequest` matching a registry workflow row at `current_utc`.
    pub fn build_execution_request(
        &self,
        entry: &RegistryDispositionEntry,
        current_utc: i64,
    ) -> Result<WorkflowExecutionRequest, RiderRefusal> {
        let closure_manifest = self.build_closure_manifest(entry)?;
        Ok(WorkflowExecutionRequest {
            workflow: entry.workflow.clone(),
            closure_manifest,
            actors: entry.actors.clone(),
            beneficiaries: entry.beneficiaries.clone(),
            access_plan_spec: entry.access_plan_spec.clone(),
            artifact_allowlist_spec: entry.artifact_allowlist_spec.clone(),
            current_utc,
            current_revocation_epoch: self.current_revocation_epoch.clone(),
            has_empty_distribution_targets: false,
        })
    }
}

/// F.1 single-field mutation catalog covering all 10 `FMT-RIDER-1` fields plus a 1-byte `LICENSE`
/// mutation (`App. F.1`, BD-019.01 AC #6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SingleFieldMutationKind {
    Workflow,
    ResolvedDependencyManifest,
    Actor,
    Beneficiary,
    AccessPlan,
    ArtifactAllowlist,
    ValidityExpiredAtEnd,
    ValidityNotYetValid,
    RevocationEpoch,
    LicensorPermission,
    ReviewSignatureTampered,
    UntrustedReviewKey,
    LicenseSingleByte,
}

impl SingleFieldMutationKind {
    /// Complete ordered list of all F.1 single-field mutations tested by GATE-LIC-01.
    pub const ALL: [Self; 13] = [
        Self::Workflow,
        Self::ResolvedDependencyManifest,
        Self::Actor,
        Self::Beneficiary,
        Self::AccessPlan,
        Self::ArtifactAllowlist,
        Self::ValidityExpiredAtEnd,
        Self::ValidityNotYetValid,
        Self::RevocationEpoch,
        Self::LicensorPermission,
        Self::ReviewSignatureTampered,
        Self::UntrustedReviewKey,
        Self::LicenseSingleByte,
    ];

    /// Stable CLI/e2e step name suffix (`mutate-<slug>`).
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Workflow => "workflow",
            Self::ResolvedDependencyManifest => "resolved-dependency-manifest",
            Self::Actor => "actor",
            Self::Beneficiary => "beneficiary",
            Self::AccessPlan => "access-plan",
            Self::ArtifactAllowlist => "artifact-allowlist",
            Self::ValidityExpiredAtEnd => "validity-expired",
            Self::ValidityNotYetValid => "validity-not-yet-valid",
            Self::RevocationEpoch => "revocation-epoch",
            Self::LicensorPermission => "licensor-permission",
            Self::ReviewSignatureTampered => "review-signature",
            Self::UntrustedReviewKey => "untrusted-review-key",
            Self::LicenseSingleByte => "license-single-byte",
        }
    }

    /// Exact `RiderRefusalReason` that `G-LIC-RIDER` MUST emit when this single-field mutation
    /// is evaluated (with `LicensorPermission` re-signed so evaluation reaches Step 8).
    pub const fn expected_refusal_reason(self) -> RiderRefusalReason {
        match self {
            Self::Workflow => RiderRefusalReason::WorkflowMismatch,
            Self::ResolvedDependencyManifest => RiderRefusalReason::DependencyManifestMismatch,
            Self::Actor => RiderRefusalReason::ActorsMismatch,
            Self::Beneficiary => RiderRefusalReason::BeneficiariesMismatch,
            Self::AccessPlan => RiderRefusalReason::AccessPlanMismatch,
            Self::ArtifactAllowlist => RiderRefusalReason::ArtifactAllowlistMismatch,
            Self::ValidityExpiredAtEnd => RiderRefusalReason::OutsideValidityWindow,
            Self::ValidityNotYetValid => RiderRefusalReason::OutsideValidityWindow,
            Self::RevocationEpoch => RiderRefusalReason::RevocationEpochMismatch,
            Self::LicensorPermission => RiderRefusalReason::UnverifiedLicensorPermission,
            Self::ReviewSignatureTampered => RiderRefusalReason::InvalidReviewSignature,
            Self::UntrustedReviewKey => RiderRefusalReason::UntrustedReviewKey,
            Self::LicenseSingleByte => RiderRefusalReason::DependencyManifestMismatch,
        }
    }
}

/// Apply exactly one F.1 single-field mutation to a cloned `(WorkflowExecutionRequest,
/// RiderDisposition)` pair. For `LicenseSingleByte`, callers supply the mutated `LICENSE` bytes
/// and their newly computed SHA-256 digest (computed by `xtask check-rider` via audited `sha2`).
pub fn apply_single_field_mutation(
    kind: SingleFieldMutationKind,
    base_request: &WorkflowExecutionRequest,
    base_disposition: &RiderDisposition,
    mutated_license: Option<(&[u8], Digest)>,
) -> Result<(WorkflowExecutionRequest, RiderDisposition), RiderRefusal> {
    let mut req = base_request.clone();
    let mut disp = base_disposition.clone();

    match kind {
        SingleFieldMutationKind::Workflow => {
            req.workflow = WorkflowRef(format!("{}.mutated", req.workflow.0));
            req.closure_manifest.workflow = req.workflow.clone();
        }
        SingleFieldMutationKind::ResolvedDependencyManifest => {
            disp.resolved_dependency_manifest =
                flip_first_hex_nibble(disp.resolved_dependency_manifest.as_str())?;
        }
        SingleFieldMutationKind::Actor => {
            req.actors
                .push(PrincipalId("owner:unapproved-extra-actor".to_string()));
        }
        SingleFieldMutationKind::Beneficiary => {
            req.beneficiaries.push(PrincipalId(
                "owner:unapproved-extra-beneficiary".to_string(),
            ));
        }
        SingleFieldMutationKind::AccessPlan => {
            req.access_plan_spec.network_egress = "mutated_egress_channel".to_string();
        }
        SingleFieldMutationKind::ArtifactAllowlist => {
            req.artifact_allowlist_spec
                .artifacts
                .push("unapproved/extra-artifact.bin".to_string());
        }
        SingleFieldMutationKind::ValidityExpiredAtEnd => {
            // Exact half-open right endpoint: `end_utc` is EXCLUDED.
            req.current_utc = disp.validity.end_utc;
        }
        SingleFieldMutationKind::ValidityNotYetValid => {
            // One second before `start_utc`.
            req.current_utc = disp.validity.start_utc.saturating_sub(1);
        }
        SingleFieldMutationKind::RevocationEpoch => {
            req.current_revocation_epoch =
                EpochRef(format!("{}-revoked", req.current_revocation_epoch.0));
        }
        SingleFieldMutationKind::LicensorPermission => {
            disp.licensor_permission = Some(PermissionReceiptRef {
                permission_id: "forged-perm-001".to_string(),
                licensor_identity: "unverified-licensor".to_string(),
                scope_digest: disp.resolved_dependency_manifest.clone(),
                signature_hex: "00".repeat(64),
            });
        }
        SingleFieldMutationKind::ReviewSignatureTampered => {
            if disp.review_signature.signature_hex.is_empty() {
                disp.review_signature.signature_hex = "ff".repeat(64);
            } else {
                let mut chars: Vec<char> = disp.review_signature.signature_hex.chars().collect();
                chars[0] = if chars[0] == '0' { '1' } else { '0' };
                disp.review_signature.signature_hex = chars.into_iter().collect();
            }
        }
        SingleFieldMutationKind::UntrustedReviewKey => {
            disp.review_signature.key_id = "untrusted-foreign-review-key".to_string();
        }
        SingleFieldMutationKind::LicenseSingleByte => {
            let Some((mutated_bytes, new_sha)) = mutated_license else {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                    "LicenseSingleByte mutation requires mutated LICENSE bytes and SHA-256 digest",
                ));
            };
            if mutated_bytes.is_empty() || req.closure_manifest.targets.is_empty() {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::LicenseBytesMissingOrUnreadable,
                    "cannot apply LicenseSingleByte mutation to empty bytes or target list",
                ));
            }
            let new_b3 = blake3_digest(mutated_bytes);
            let new_cls = classify_license_bytes(mutated_bytes, &new_sha, &new_b3);
            req.closure_manifest.targets[0].license_sha256 = new_sha;
            req.closure_manifest.targets[0].license_blake3 = new_b3;
            req.closure_manifest.targets[0].license_byte_len = mutated_bytes.len() as u64;
            req.closure_manifest.targets[0].classification = new_cls;
        }
    }

    Ok((req, disp))
}

fn flip_first_hex_nibble(hex: &str) -> Result<Digest, RiderRefusal> {
    let mut chars: Vec<char> = hex.chars().collect();
    if chars.is_empty() {
        return Err(RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            "cannot mutate empty digest",
        ));
    }
    chars[0] = if chars[0] == '0' { '1' } else { '0' };
    let mutated: String = chars.into_iter().collect();
    Digest::parse_hex(&mutated).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("invalid mutated digest: {e}"),
        )
    })
}

/// OPEN-LIC-1 posture block rendered by `fquarry policy rider-status --show-open OPEN-LIC-1`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenLic1StatusView {
    pub open_id: String,
    pub status: String,
    pub owner: String,
    pub deadline_milestone: String,
    pub fail_closed_refusal: String,
    pub fail_closed_exit_code: u8,
    pub default_rule: String,
}

/// Per-workflow status line rendered by `fquarry policy rider-status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowRiderStatusView {
    pub workflow: WorkflowRef,
    pub closure: String,
    pub resolved_dependency_manifest: Digest,
    pub signature_status: SignatureStatus,
    pub signature_key_id: String,
    pub licensor_permission_present: bool,
    pub validity: HalfOpenInterval,
    pub revocation_epoch: EpochRef,
    pub admitted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trust_class: Option<TrustRootClass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_reason: Option<RiderRefusalReason>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal_message: Option<String>,
}

/// Payload carried inside the `FMT-ENV-1` envelope emitted by `fquarry policy rider-status` (§38.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiderStatusPayload {
    pub schema: String,
    pub registry_schema_version: String,
    pub milestone: String,
    pub suite_rider_license_sha256: Digest,
    pub suite_rider_license_blake3: Digest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open_lic_1: Option<OpenLic1StatusView>,
    pub pinned_targets: Vec<ResolvedLicenseTarget>,
    pub workflows: Vec<WorkflowRiderStatusView>,
    pub producer_verdict: String,
}

/// Query options for `build_rider_status_envelope` (`fquarry policy rider-status`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RiderStatusQuery<'a> {
    pub show_open: Option<&'a str>,
    pub workflow_filter: Option<&'a str>,
    pub current_utc: i64,
    pub build_digest: Digest,
}

/// Build a `G-ENV-1`-validated `FMT-ENV-1` envelope for `fquarry policy rider-status
/// [--show-open OPEN-LIC-1] [--workflow <id>]` (§38.7, INV-SURF-11).
///
/// `signature_checks` provides each workflow's externally verified signature state (or defaults
/// fail-closed to `ReviewSignatureCheck::UnsignedOrPending` when omitted).
pub fn build_rider_status_envelope(
    registry: &RiderDispositionRegistry,
    query: &RiderStatusQuery<'_>,
    signature_checks: &[(String, ReviewSignatureCheck)],
    permission_status: &OpenLic1PermissionStatus,
) -> Result<Envelope<RiderStatusPayload>, RiderRefusal> {
    registry.validate()?;

    let open_lic_1 = match query.show_open {
        Some(OPEN_LIC_1_ID) => Some(OpenLic1StatusView {
            open_id: OPEN_LIC_1_ID.to_string(),
            status: registry.open_lic_1_status.clone(),
            owner: "Licensor / Owner".to_string(),
            deadline_milestone: "M0".to_string(),
            fail_closed_refusal: FQUARRY_REF_269.to_string(),
            fail_closed_exit_code: FQUARRY_REF_269_EXIT,
            default_rule: "Restricted-Party-hosted model evaluations and external harness access are refused (FQUARRY-REF-269, exit 7); owner-run local deterministic/scripted baselines remain admissible only with an owner-signed disposition.".to_string(),
        }),
        Some(other) => {
            return Err(RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("unknown --show-open id `{other}`; expected `{OPEN_LIC_1_ID}`"),
            ));
        }
        None => None,
    };

    let mut workflows = Vec::new();
    for entry in &registry.dispositions {
        if let Some(filter) = query.workflow_filter
            && entry.workflow.0 != filter
        {
            continue;
        }
        let req = registry.build_execution_request(entry, query.current_utc)?;
        let disp = entry.to_disposition();
        let sig_check = signature_checks
            .iter()
            .find(|(wf, _)| wf == &entry.workflow.0)
            .map(|(_, c)| c.clone())
            .unwrap_or(ReviewSignatureCheck::UnsignedOrPending);
        match &sig_check {
            ReviewSignatureCheck::TestTrustRootRejected { key_id }
            | ReviewSignatureCheck::Verified {
                key_id,
                trust_class: TrustRootClass::EphemeralTestOnly,
                ..
            } => {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                    format!(
                        "policy rider-status refuses test trust root `{key_id}` in production mode (workflow `{}`)",
                        entry.workflow.0
                    ),
                ));
            }
            ReviewSignatureCheck::Verified { key_id, .. }
                if is_ephemeral_test_key_id(key_id)
                    || is_ephemeral_test_key_id(&disp.review_signature.key_id) =>
            {
                return Err(RiderRefusal::new(
                    RiderRefusalReason::TestTrustRootRefusedInProductionMode,
                    format!(
                        "policy rider-status refuses ephemeral test key `{key_id}` in production mode (workflow `{}`)",
                        entry.workflow.0
                    ),
                ));
            }
            _ => {}
        }
        let eval = evaluate_g_lic_rider(&req, &disp, &sig_check, permission_status);
        let (admitted, trust_class, refusal_code, refusal_reason, refusal_message) = match eval {
            Ok(receipt) => (true, Some(receipt.trust_class), None, None, None),
            Err(refusal) => (
                false,
                None,
                Some(refusal.code),
                Some(refusal.reason),
                Some(refusal.message),
            ),
        };
        workflows.push(WorkflowRiderStatusView {
            workflow: entry.workflow.clone(),
            closure: entry.closure.clone(),
            resolved_dependency_manifest: entry.resolved_dependency_manifest.clone(),
            signature_status: entry.review_signature.status,
            signature_key_id: entry.review_signature.key_id.clone(),
            licensor_permission_present: entry.licensor_permission.is_some(),
            validity: entry.validity,
            revocation_epoch: entry.revocation_epoch.clone(),
            admitted,
            trust_class,
            refusal_code,
            refusal_reason,
            refusal_message,
        });
    }

    if let Some(filter) = query.workflow_filter
        && workflows.is_empty()
    {
        return Err(RiderRefusal::new(
            RiderRefusalReason::WorkflowMismatch,
            format!("workflow `{filter}` not found in rider dispositions registry"),
        ));
    }

    let nanos = i128::from(query.current_utc).saturating_mul(1_000_000_000);
    let lag = BoundedCounter::new(0).map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("failed constructing BoundedCounter: {e}"),
        )
    })?;

    let payload = RiderStatusPayload {
        schema: "fquarry.policy.rider_status.v1".to_string(),
        registry_schema_version: registry.schema_version.clone(),
        milestone: registry.milestone.clone(),
        suite_rider_license_sha256: registry.suite_rider_license_sha256.clone(),
        suite_rider_license_blake3: registry.suite_rider_license_blake3.clone(),
        open_lic_1,
        pinned_targets: registry.targets.clone(),
        workflows,
        producer_verdict: "PassSelfVerified".to_string(),
    };

    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: "policy rider-status".to_string(),
        world: WorldRef::Reality,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of: EvidenceCutView {
            cut_id: Some(format!("rider-status-cut-{}", query.current_utc)),
            committed_head: Some(query.build_digest.as_str().to_string()),
            valid_at: Some(PosixNanos(nanos)),
            known_at: Some(PosixNanos(nanos)),
            freshness_lag_ms: Some(lag),
            completeness: "Complete".to_string(),
        },
        build: query.build_digest.clone(),
        mandate: None,
        data: Some(payload),
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T3IsolatedOrFactsOnly,
        synthetic: false,
        next_actions: vec![NextAction {
            argv: vec![
                "fquarry".to_string(),
                "policy".to_string(),
                "rider-status".to_string(),
                "--show-open".to_string(),
                OPEN_LIC_1_ID.to_string(),
            ],
            requires: ScopeKind::PublicRead,
        }],
        flags: NoClaimFlags::FALSE,
    };

    envelope.validate().map_err(|e| {
        RiderRefusal::new(
            RiderRefusalReason::SchemaOrDecodeError,
            format!("G-ENV-1 validation failed on rider-status envelope: {e}"),
        )
    })?;
    Ok(envelope)
}
