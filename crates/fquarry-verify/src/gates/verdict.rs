//! Sealed `GateVerdict`, `VerifiedPassProof`, `OperatingCharacteristic`, scope/support ceilings,
//! and `FMT-ENV-1` verdict envelope rendering (`gates::verdict`, plan §§12.4, 40.5, 40.8).
//!
//! INV-VERIFY-1 sealing:
//! - `GateVerdict::Pass(VerifiedPassProof)` carries a sealed payload constructible ONLY inside
//!   `fquarry-verify::gates::verify` after a completed independent rerun.
//! - External crates cannot construct `VerifiedPassProof` directly (compile-fail) and cannot
//!   deserialize JSON `{"Pass": ...}` into `GateVerdict` or `VerificationReport` (refused at
//!   decode time).
//! - Consumers inspecting already-emitted `FMT-ENV-1` JSON envelopes use the read-only wire DTOs
//!   `DecodedVerificationReport` / `DecodedGateVerdict`, which cannot be passed to
//!   `build_verdict_envelope`.

use std::fmt;

use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::{
    DegradeReason, ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire,
    NextAction, RefusalKind, RefusalView, RetryClass, ScopeKind, Status,
};
use fquarry_wire::exact::{BoundedCounter, ExactRatio, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{FQUARRY_REF_491, WireDigest, WireError, WireErrorKind, WorldRef};
use serde::de::MapAccess;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::gates::bundle::{GateId, PathDigest, PrincipalId, VERIFY_BUDGET};
use crate::gates::steplog_verify::StepLogFailure;
use crate::known_answers::blake3_wire_digest;
use crate::oracles::VerifiedIndependence;

/// §13.6 / §40.8 refusal code for bundle digest, signature, frame, or lineage invalidity (exit 8).
pub const FQUARRY_REF_232: &str = "FQUARRY-REF-232";
/// §13.6 / §40.8 refusal code for roster, coverage, rerun, or witness failure (exit 8).
pub const FQUARRY_REF_233: &str = "FQUARRY-REF-233";
/// §13.6 refusal code for foundation I/O failure such as missing bundle file (exit 5).
pub const FQUARRY_REF_235: &str = "FQUARRY-REF-235";
/// §33.6 refusal code for authorization / trust-root custody access denial (exit 7).
pub const FQUARRY_REF_301: &str = "FQUARRY-REF-301";
/// §12.4 refusal code for CLI usage error (exit 2).
pub const FQUARRY_REF_492: &str = "FQUARRY-REF-492";

/// Independent verification receipt identifier (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReceiptRef(pub String);

impl ReceiptRef {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ReceiptRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Ordered evidence-support ceiling levels (INV-VERIFY-5, INV-P10).
/// A verdict may never emit a `granted_support` above its evidence support or trust scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceSupportLevel {
    /// No support granted (failed, ineligible, or pending verification).
    None = 0,
    /// Producer self-check only (`PassSelfVerified`; gate stays open).
    ProducerSelfVerified = 1,
    /// Local deterministic protocol control (verified offline without external trust root).
    LocalDeterministicControl = 2,
    /// Independently rerun deterministic control under externally authenticated trust root.
    ExternalDeterministicControl = 3,
    /// Externally witnessed empirical verification against pinned non-synthetic data.
    ExternalEmpirical = 4,
}

impl EvidenceSupportLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ProducerSelfVerified => "producer_self_verified",
            Self::LocalDeterministicControl => "local_deterministic_control",
            Self::ExternalDeterministicControl => "external_deterministic_control",
            Self::ExternalEmpirical => "external_empirical",
        }
    }
}

impl Serialize for EvidenceSupportLevel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EvidenceSupportLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct SupportVisitor;
        impl<'de> serde::de::Visitor<'de> for SupportVisitor {
            type Value = EvidenceSupportLevel;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one of \"none\", \"producer_self_verified\", \"local_deterministic_control\", \"external_deterministic_control\", \"external_empirical\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "none" => Ok(EvidenceSupportLevel::None),
                    "producer_self_verified" => Ok(EvidenceSupportLevel::ProducerSelfVerified),
                    "local_deterministic_control" => {
                        Ok(EvidenceSupportLevel::LocalDeterministicControl)
                    }
                    "external_deterministic_control" => {
                        Ok(EvidenceSupportLevel::ExternalDeterministicControl)
                    }
                    "external_empirical" => Ok(EvidenceSupportLevel::ExternalEmpirical),
                    other => Err(E::custom(format!("unknown EvidenceSupportLevel `{other}`"))),
                }
            }
        }
        deserializer.deserialize_str(SupportVisitor)
    }
}

/// Trust-root scope classification (OPEN-SURF-13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VerificationScopeLabel {
    /// Trust root carries cryptographically verified external authority provenance.
    ExternalTrusted,
    /// Trust root lacks verified external provenance: labelled `"local in scope"` (OPEN-SURF-13).
    LocalInScope,
}

impl VerificationScopeLabel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExternalTrusted => "external trusted",
            Self::LocalInScope => "local in scope",
        }
    }
}

impl Serialize for VerificationScopeLabel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for VerificationScopeLabel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScopeVisitor;
        impl<'de> serde::de::Visitor<'de> for ScopeVisitor {
            type Value = VerificationScopeLabel;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("\"external trusted\" or \"local in scope\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "external trusted" => Ok(VerificationScopeLabel::ExternalTrusted),
                    "local in scope" => Ok(VerificationScopeLabel::LocalInScope),
                    other => Err(E::custom(format!(
                        "unknown VerificationScopeLabel `{other}`"
                    ))),
                }
            }
        }
        deserializer.deserialize_str(ScopeVisitor)
    }
}

/// Operating characteristic attached to a qualifying `GateVerdict::Pass` (§40.5, ADR-VERIFY-02).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum OperatingCharacteristic {
    Deterministic {
        expected_roster: WireDigest,
        mutated_controls: WireDigest,
    },
    Statistical {
        registered_design: WireDigest,
        p_pass_at_good: ExactRatio,
        p_pass_at_bad: ExactRatio,
        power_calculation: PathDigest,
    },
}

/// Missing information item carried by `GateVerdict::Pending` (exit 4, INV-VERIFY-2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceNeed {
    pub item: String,
    pub detail: String,
}

/// Typed verification failure reason carried by `GateVerdict::Fail` (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum VerifyFailure {
    BundleIdMismatch {
        claimed: WireDigest,
        computed: WireDigest,
    },
    SubstitutedPrincipal {
        principal: PrincipalId,
        detail: String,
    },
    TrustRootAuthenticationFailed {
        detail: String,
    },
    UnregisteredStage {
        registered_stage: WireDigest,
    },
    GateMismatch {
        expected: GateId,
        actual: GateId,
    },
    UnregisteredRunner {
        detail: String,
    },
    DisallowedArgument {
        arg: String,
    },
    CleanBuildManifestMismatch {
        detail: String,
    },
    UntrackedBuildInput {
        detail: String,
    },
    WitnessInvalid {
        detail: String,
    },
    WitnessChronologyViolation {
        detail: String,
    },
    StepCoverage {
        failure: StepLogFailure,
    },
    RerunExecutionFailed {
        detail: String,
    },
    RerunOutputMismatch {
        output_name: String,
        detail: String,
    },
}

impl VerifyFailure {
    /// Map failure category to its §13.6 / §40.8 refusal code (`FQUARRY-REF-232` vs `FQUARRY-REF-233`).
    pub const fn refusal_code(&self) -> &'static str {
        match self {
            Self::BundleIdMismatch { .. }
            | Self::SubstitutedPrincipal { .. }
            | Self::TrustRootAuthenticationFailed { .. }
            | Self::CleanBuildManifestMismatch { .. }
            | Self::UntrackedBuildInput { .. } => FQUARRY_REF_232,
            Self::UnregisteredStage { .. }
            | Self::GateMismatch { .. }
            | Self::UnregisteredRunner { .. }
            | Self::DisallowedArgument { .. }
            | Self::WitnessInvalid { .. }
            | Self::WitnessChronologyViolation { .. }
            | Self::StepCoverage { .. }
            | Self::RerunExecutionFailed { .. }
            | Self::RerunOutputMismatch { .. } => FQUARRY_REF_233,
        }
    }

    /// Human-readable summary for refusal envelopes.
    pub fn summary(&self) -> String {
        match self {
            Self::BundleIdMismatch { claimed, computed } => {
                format!("bundle_id mismatch: claimed {claimed}, computed {computed}")
            }
            Self::SubstitutedPrincipal { principal, detail } => {
                format!("substituted or unauthenticated principal `{principal}`: {detail}")
            }
            Self::TrustRootAuthenticationFailed { detail } => {
                format!("trust root validation or external authority verification failed: {detail}")
            }
            Self::UnregisteredStage { registered_stage } => {
                format!("stage digest {registered_stage} is not registered in trust root")
            }
            Self::GateMismatch { expected, actual } => {
                format!("gate id `{actual}` does not match registered stage gate `{expected}`")
            }
            Self::UnregisteredRunner { detail } => format!("unregistered runner: {detail}"),
            Self::DisallowedArgument { arg } => {
                format!("argument `{arg}` is outside allowed typed arguments")
            }
            Self::CleanBuildManifestMismatch { detail } => {
                format!("clean-input manifest mismatch: {detail}")
            }
            Self::UntrackedBuildInput { detail } => {
                format!("untracked or mutated build input outside clean manifest: {detail}")
            }
            Self::WitnessInvalid { detail } => format!("coverage witness invalid: {detail}"),
            Self::WitnessChronologyViolation { detail } => {
                format!("coverage witness chronology violation: {detail}")
            }
            Self::StepCoverage { failure: f } => {
                format!("step coverage failure ({:?}): {}", f.kind, f.detail)
            }
            Self::RerunExecutionFailed { detail } => {
                format!("independent rerun execution failed: {detail}")
            }
            Self::RerunOutputMismatch {
                output_name,
                detail,
            } => format!("rerun output `{output_name}` mismatch: {detail}"),
        }
    }
}

/// Typed ineligibility cause carried by `GateVerdict::Ineligible` (exit 8, distinct from `Fail`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Ineligibility {
    SamePrincipal {
        principal: PrincipalId,
    },
    UnpinnedBuild {
        detail: String,
    },
    StandInFixture {
        input_name: String,
    },
    MissingCleanInputManifest,
    MissingRunnerProvenance {
        detail: String,
    },
    MissingIndependenceEvidence {
        claim_kind: String,
        detail: String,
    },
    NonCertifiableDeterminismClass {
        class: String,
    },
    MissingOperatingCharacteristic {
        detail: String,
    },
    UnsupportedComparisonRule {
        rule: String,
        detail: String,
    },
    EvidenceSupportExceeded {
        claimed: EvidenceSupportLevel,
        max_allowed: EvidenceSupportLevel,
    },
}

impl Ineligibility {
    pub fn summary(&self) -> String {
        match self {
            Self::SamePrincipal { principal } => {
                format!("producer principal `{principal}` equals verifier principal (INV-VERIFY-1)")
            }
            Self::UnpinnedBuild { detail } => format!("UNPINNED build is ineligible: {detail}"),
            Self::StandInFixture { input_name } => {
                format!(
                    "stand-in fixture `{input_name}` never satisfies a real gate (ADR-VERIFY-04)"
                )
            }
            Self::MissingCleanInputManifest => {
                "RunnerReceipt.clean_input_manifest is None inside VerifyBundle (INV-VERIFY-7)"
                    .to_string()
            }
            Self::MissingRunnerProvenance { detail } => {
                format!("incomplete runner provenance (INV-VERIFY-7): {detail}")
            }
            Self::MissingIndependenceEvidence { claim_kind, detail } => {
                format!("insufficient independence evidence for `{claim_kind}`: {detail}")
            }
            Self::NonCertifiableDeterminismClass { class } => {
                format!(
                    "determinism class `{class}` is exploration-only and ineligible for certification"
                )
            }
            Self::MissingOperatingCharacteristic { detail } => {
                format!("invalid operating characteristic (INV-VERIFY-3): {detail}")
            }
            Self::UnsupportedComparisonRule { rule, detail } => {
                format!("comparison rule `{rule}` is not supported fail-closed: {detail}")
            }
            Self::EvidenceSupportExceeded {
                claimed,
                max_allowed,
            } => format!(
                "bundle claims support `{}` above its allowed ceiling `{}` (INV-VERIFY-5 stage \
                 ceiling, or INV-CLAIM-1 ceiling for synthetic inputs)",
                claimed.as_str(),
                max_allowed.as_str()
            ),
        }
    }
}

/// Sealed proof carried exclusively by `GateVerdict::Pass` (INV-VERIFY-1).
///
/// External crates cannot construct `VerifiedPassProof` directly and cannot deserialize it:
///
/// ```compile_fail
/// use fquarry_verify::gates::verdict::{GateVerdict, OperatingCharacteristic, ReceiptRef, VerifiedPassProof};
/// use fquarry_wire::WireDigest;
/// let d = WireDigest::parse_hex(&"a".repeat(64)).unwrap();
/// let _ = GateVerdict::Pass(VerifiedPassProof {
///     oc: OperatingCharacteristic::Deterministic { expected_roster: d.clone(), mutated_controls: d },
///     independent_rerun: ReceiptRef("rcpt:verify:forged".to_string()),
/// });
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifiedPassProof {
    oc: OperatingCharacteristic,
    independent_rerun: ReceiptRef,
    /// BLAKE3 binding over every non-verdict field of the `VerificationReport` this proof was
    /// minted into (`report_binding_digest`). `None` until `VerificationReport::seal_pass_binding`
    /// runs; `build_verdict_envelope` refuses any `Pass` whose binding is absent or stale, so a
    /// proof transplanted into another report can never render an exit-0 envelope (B1).
    /// In-process integrity only: not part of the wire encoding.
    #[serde(skip)]
    report_binding: Option<WireDigest>,
}

impl VerifiedPassProof {
    /// Crate-private minting constructor callable ONLY from `gates::verify` after independent rerun.
    /// The proof is unbound until `VerificationReport::seal_pass_binding` binds it to its report.
    pub(crate) fn mint_verified_pass(
        oc: OperatingCharacteristic,
        independent_rerun: ReceiptRef,
    ) -> Self {
        Self {
            oc,
            independent_rerun,
            report_binding: None,
        }
    }

    pub fn oc(&self) -> &OperatingCharacteristic {
        &self.oc
    }

    pub fn independent_rerun(&self) -> &ReceiptRef {
        &self.independent_rerun
    }
}

/// §40.5 gate verdict emitted by `fquarry-verify` (INV-VERIFY-1 sealed `Pass`).
///
/// `GateVerdict::Pass` wraps `VerifiedPassProof`, which cannot be constructed outside
/// `fquarry-verify::gates::verify` and is unconditionally refused by `Deserialize`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum GateVerdict {
    Pass(VerifiedPassProof),
    PassSelfVerified {
        evidence: WireDigest,
    },
    Fail {
        first_failure: String,
        reason: VerifyFailure,
    },
    Pending {
        missing: Vec<EvidenceNeed>,
    },
    Ineligible {
        why: Ineligibility,
    },
}

impl<'de> Deserialize<'de> for GateVerdict {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct PassSelfBody {
            evidence: WireDigest,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct FailBody {
            first_failure: String,
            reason: VerifyFailure,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct PendingBody {
            missing: Vec<EvidenceNeed>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct IneligibleBody {
            why: Ineligibility,
        }

        struct GateVerdictVisitor;
        impl<'de> serde::de::Visitor<'de> for GateVerdictVisitor {
            type Value = GateVerdict;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a non-Pass GateVerdict object (PassSelfVerified, Fail, Pending, or Ineligible)")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(key) = map.next_key::<String>()? else {
                    return Err(serde::de::Error::custom(
                        "empty JSON object for GateVerdict",
                    ));
                };
                let verdict = match key.as_str() {
                    "Pass" => {
                        return Err(serde::de::Error::custom(
                            "refusing to deserialize forged GateVerdict::Pass; Pass can only be minted by fquarry-verify::gates::verify (INV-VERIFY-1)",
                        ));
                    }
                    "PassSelfVerified" => {
                        let b: PassSelfBody = map.next_value()?;
                        GateVerdict::PassSelfVerified {
                            evidence: b.evidence,
                        }
                    }
                    "Fail" => {
                        let b: FailBody = map.next_value()?;
                        GateVerdict::Fail {
                            first_failure: b.first_failure,
                            reason: b.reason,
                        }
                    }
                    "Pending" => {
                        let b: PendingBody = map.next_value()?;
                        GateVerdict::Pending { missing: b.missing }
                    }
                    "Ineligible" => {
                        let b: IneligibleBody = map.next_value()?;
                        GateVerdict::Ineligible { why: b.why }
                    }
                    other => {
                        return Err(serde::de::Error::custom(format!(
                            "unknown GateVerdict variant `{other}`"
                        )));
                    }
                };
                if let Some(extra) = map.next_key::<String>()? {
                    return Err(serde::de::Error::custom(format!(
                        "unexpected extra variant key `{extra}` in GateVerdict"
                    )));
                }
                Ok(verdict)
            }
        }
        deserializer.deserialize_map(GateVerdictVisitor)
    }
}

impl GateVerdict {
    /// Producer-side helper: a producer's own passing check ALWAYS emits `PassSelfVerified`
    /// and never `Pass` (INV-VERIFY-1, ADJ-R1-3).
    pub fn producer_self_verified(evidence_bytes: &[u8]) -> Self {
        Self::PassSelfVerified {
            evidence: blake3_wire_digest(evidence_bytes),
        }
    }

    /// True iff this verdict is a sealed `Pass`. Crate-private (S1): a `GateVerdict` can be
    /// cloned away from its report, so outside the crate only `VerificationReport::closes_gate`,
    /// which also re-checks the report binding, answers whether a gate closes.
    ///
    /// ```compile_fail,E0624
    /// use fquarry_verify::gates::verdict::VerificationReport;
    /// fn detached(report: &VerificationReport) -> bool {
    ///     report.verdict().clone().closes_gate()
    /// }
    /// ```
    pub(crate) const fn closes_gate(&self) -> bool {
        matches!(self, Self::Pass(_))
    }

    /// §40.8 exit code corresponding to this verdict.
    pub const fn exit_code(&self) -> ExitCode {
        match self {
            Self::Pass(_) => ExitCode::Ok,
            Self::Pending { .. } => ExitCode::Degraded,
            Self::PassSelfVerified { .. } | Self::Fail { .. } | Self::Ineligible { .. } => {
                ExitCode::VerificationFailure
            }
        }
    }

    /// Encode this verdict to canonical RFC 8785 JCS UTF-8 bytes under `budget`.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, budget)
    }
}

/// Structured data payload carried inside the `FMT-ENV-1` envelope emitted by `fquarry-verify bundle`.
///
/// Sealed (INV-VERIFY-1, B1): every field is private, so a report can only be produced by
/// `gates::verify::verify_bundle` (or decoded from JSON, which refuses `Pass`). Callers read it
/// through accessors. A `Pass` proof is additionally bound to the report's exact fields and
/// `build_verdict_envelope` re-checks that binding.
///
/// Fields cannot be mutated from outside the crate:
///
/// ```compile_fail,E0616
/// use fquarry_verify::gates::verdict::{VerificationReport, VerificationScopeLabel};
/// fn forge(mut report: VerificationReport) -> VerificationReport {
///     report.scope_label = VerificationScopeLabel::ExternalTrusted;
///     report
/// }
/// ```
///
/// Nor can a report be assembled around a `Pass` taken from another report:
///
/// ```compile_fail,E0451
/// use fquarry_verify::gates::verdict::{
///     EvidenceSupportLevel, GateVerdict, VerificationReport, VerificationScopeLabel,
/// };
/// fn forge(real: &VerificationReport) -> VerificationReport {
///     VerificationReport {
///         bundle_id: None,
///         gate: None,
///         registered_stage: None,
///         verdict: real.verdict().clone(),
///         scope_label: VerificationScopeLabel::ExternalTrusted,
///         claimed_support: EvidenceSupportLevel::ExternalEmpirical,
///         granted_support: EvidenceSupportLevel::ExternalEmpirical,
///         verified_independence: Default::default(),
///         verifier_principal: real.verifier_principal().clone(),
///         producer_principal: None,
///         synthetic: false,
///     }
/// }
/// ```
///
/// Read-only access compiles:
///
/// ```
/// use fquarry_verify::gates::verdict::VerificationReport;
/// fn inspect(report: &VerificationReport) -> bool {
///     report.closes_gate() && !report.synthetic()
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationReport {
    bundle_id: Option<WireDigest>,
    gate: Option<GateId>,
    registered_stage: Option<WireDigest>,
    verdict: GateVerdict,
    scope_label: VerificationScopeLabel,
    claimed_support: EvidenceSupportLevel,
    granted_support: EvidenceSupportLevel,
    verified_independence: VerifiedIndependence,
    verifier_principal: PrincipalId,
    producer_principal: Option<PrincipalId>,
    synthetic: bool,
}

/// Schema tag of the in-process `Pass` report-binding preimage (B1).
const REPORT_BINDING_SCHEMA_V1: &str = "fquarry.verify.report_binding.v1";

impl VerificationReport {
    /// Crate-private constructor used only by `gates::verify::verify_bundle`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn assemble(
        bundle_id: Option<WireDigest>,
        gate: Option<GateId>,
        registered_stage: Option<WireDigest>,
        verdict: GateVerdict,
        scope_label: VerificationScopeLabel,
        claimed_support: EvidenceSupportLevel,
        granted_support: EvidenceSupportLevel,
        verified_independence: VerifiedIndependence,
        verifier_principal: PrincipalId,
        producer_principal: Option<PrincipalId>,
        synthetic: bool,
    ) -> Self {
        Self {
            bundle_id,
            gate,
            registered_stage,
            verdict,
            scope_label,
            claimed_support,
            granted_support,
            verified_independence,
            verifier_principal,
            producer_principal,
            synthetic,
        }
    }

    /// Bind a freshly minted `Pass` proof to this report's exact fields (no-op for other verdicts).
    pub(crate) fn seal_pass_binding(mut self) -> Result<Self, WireError> {
        let binding = self.binding_digest()?;
        if let GateVerdict::Pass(ref mut proof) = self.verdict {
            proof.report_binding = Some(binding);
        }
        Ok(self)
    }

    /// BLAKE3 over the canonical JCS of every field except `verdict`.
    fn binding_digest(&self) -> Result<WireDigest, WireError> {
        #[derive(Serialize)]
        struct ReportBindingPreimage<'a> {
            bundle_id: Option<&'a WireDigest>,
            claimed_support: EvidenceSupportLevel,
            gate: Option<&'a GateId>,
            granted_support: EvidenceSupportLevel,
            producer_principal: Option<&'a PrincipalId>,
            registered_stage: Option<&'a WireDigest>,
            schema: &'static str,
            scope_label: VerificationScopeLabel,
            synthetic: bool,
            verified_independence: VerifiedIndependence,
            verifier_principal: &'a PrincipalId,
        }
        // Exhaustive destructure (no `..`): a field added to `VerificationReport` fails to
        // compile here until it is bound into the preimage or explicitly excluded like `verdict`.
        let Self {
            bundle_id,
            gate,
            registered_stage,
            verdict: _,
            scope_label,
            claimed_support,
            granted_support,
            verified_independence,
            verifier_principal,
            producer_principal,
            synthetic,
        } = self;
        let jcs = to_jcs_bytes(
            &ReportBindingPreimage {
                bundle_id: bundle_id.as_ref(),
                claimed_support: *claimed_support,
                gate: gate.as_ref(),
                granted_support: *granted_support,
                producer_principal: producer_principal.as_ref(),
                registered_stage: registered_stage.as_ref(),
                schema: REPORT_BINDING_SCHEMA_V1,
                scope_label: *scope_label,
                synthetic: *synthetic,
                verified_independence: *verified_independence,
                verifier_principal,
            },
            VERIFY_BUDGET,
        )?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Refuse a `Pass` whose proof is unbound or bound to different report fields (B1).
    fn check_pass_binding(&self) -> Result<(), WireError> {
        let GateVerdict::Pass(ref proof) = self.verdict else {
            return Ok(());
        };
        let computed = self.binding_digest()?;
        match proof.report_binding {
            Some(ref bound) if *bound == computed => Ok(()),
            Some(_) => Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                "refusing Pass: VerifiedPassProof is bound to a different VerificationReport (transplanted or mutated report, INV-VERIFY-1)",
            )),
            None => Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                "refusing Pass: VerifiedPassProof is not bound to any VerificationReport (INV-VERIFY-1)",
            )),
        }
    }

    /// True iff this report closes its gate: the verdict is a sealed `Pass` AND its proof is
    /// bound to exactly this report (S1). A `Pass` cloned or transplanted away from the report
    /// it was minted for never counts.
    pub fn closes_gate(&self) -> bool {
        self.verdict.closes_gate() && self.check_pass_binding().is_ok()
    }

    pub fn bundle_id(&self) -> Option<&WireDigest> {
        self.bundle_id.as_ref()
    }

    pub fn gate(&self) -> Option<&GateId> {
        self.gate.as_ref()
    }

    pub fn registered_stage(&self) -> Option<&WireDigest> {
        self.registered_stage.as_ref()
    }

    pub fn verdict(&self) -> &GateVerdict {
        &self.verdict
    }

    pub fn scope_label(&self) -> VerificationScopeLabel {
        self.scope_label
    }

    pub fn claimed_support(&self) -> EvidenceSupportLevel {
        self.claimed_support
    }

    pub fn granted_support(&self) -> EvidenceSupportLevel {
        self.granted_support
    }

    pub fn verified_independence(&self) -> VerifiedIndependence {
        self.verified_independence
    }

    pub fn verifier_principal(&self) -> &PrincipalId {
        &self.verifier_principal
    }

    pub fn producer_principal(&self) -> Option<&PrincipalId> {
        self.producer_principal.as_ref()
    }

    pub fn synthetic(&self) -> bool {
        self.synthetic
    }
}

/// Read-only wire inspection DTO for decoding an already-emitted `GateVerdict` from JSON output.
///
/// Cannot be converted into a sealed `GateVerdict::Pass` and cannot be passed to
/// `build_verdict_envelope` to mint an exit-0 envelope.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DecodedGateVerdict {
    Pass {
        oc: OperatingCharacteristic,
        independent_rerun: ReceiptRef,
    },
    PassSelfVerified {
        evidence: WireDigest,
    },
    Fail {
        first_failure: String,
        reason: VerifyFailure,
    },
    Pending {
        missing: Vec<EvidenceNeed>,
    },
    Ineligible {
        why: Ineligibility,
    },
}

/// Read-only wire inspection DTO for decoding emitted `FMT-ENV-1` JSON stdout from `fquarry-verify`.
///
/// Cannot be converted into a sealed `VerificationReport` or passed to `build_verdict_envelope`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodedVerificationReport {
    pub bundle_id: Option<WireDigest>,
    pub gate: Option<GateId>,
    pub registered_stage: Option<WireDigest>,
    pub verdict: DecodedGateVerdict,
    pub scope_label: VerificationScopeLabel,
    pub claimed_support: EvidenceSupportLevel,
    pub granted_support: EvidenceSupportLevel,
    pub verified_independence: VerifiedIndependence,
    pub verifier_principal: PrincipalId,
    pub producer_principal: Option<PrincipalId>,
    pub synthetic: bool,
}

/// Wrap a sealed `VerificationReport` in a validated `FMT-ENV-1` envelope (§12.4, §40.8) with
/// `NoClaimFlags::FALSE`, truthful `synthetic` propagation, and strict status/exit agreement (G-ENV-1).
pub fn build_verdict_envelope(
    report: VerificationReport,
    cut_id: &str,
    build_digest: WireDigest,
) -> Result<Envelope<VerificationReport>, WireError> {
    build_verdict_envelope_with_pending_action(report, cut_id, build_digest, None)
}

/// Same as `build_verdict_envelope`, attaching a concrete non-placeholder recovery `NextAction`
/// for `Pending` verdicts when the caller supplies the actual bounded invocation argv.
pub fn build_verdict_envelope_with_pending_action(
    report: VerificationReport,
    cut_id: &str,
    build_digest: WireDigest,
    pending_next_action: Option<NextAction>,
) -> Result<Envelope<VerificationReport>, WireError> {
    // B1: an exit-0 envelope is rendered only for the exact report its `Pass` proof was minted into.
    report.check_pass_binding()?;
    let is_synthetic = report.synthetic;
    let (status, exit, refusal, warnings, next_actions) = match &report.verdict {
        GateVerdict::Pass(_) => (Status::Ok, ExitCode::Ok, None, Vec::new(), Vec::new()),
        GateVerdict::Pending { missing } => {
            let warnings: Vec<DegradeReason> = missing
                .iter()
                .map(|need| DegradeReason {
                    code: format!("PENDING:{}", need.item),
                    summary: need.detail.clone(),
                })
                .collect();
            let actions = pending_next_action.into_iter().collect();
            (
                Status::Degraded,
                ExitCode::Degraded,
                None,
                warnings,
                actions,
            )
        }
        GateVerdict::Fail {
            first_failure,
            reason,
        } => {
            let code = reason.refusal_code();
            let refusal = RefusalView {
                code: code.to_string(),
                kind: RefusalKind::Evidence,
                why: format!(
                    "verification failed at `{first_failure}`: {}",
                    reason.summary()
                ),
                evidence: vec![first_failure.clone()],
                scope: report.scope_label.as_str().to_string(),
                reason: reason.summary(),
                retry: RetryClass::FixInputAndRetry,
                hint: Some(
                    "Regenerate a valid pinned bundle covering the full registered roster"
                        .to_string(),
                ),
                docs: format!("fquarry robot-docs refusal {code}"),
            };
            let next_actions = vec![NextAction {
                argv: vec![
                    "fquarry".to_string(),
                    "robot-docs".to_string(),
                    "refusal".to_string(),
                    code.to_string(),
                ],
                requires: ScopeKind::PublicRead,
            }];
            (
                Status::VerificationFailed,
                ExitCode::VerificationFailure,
                Some(refusal),
                Vec::new(),
                next_actions,
            )
        }
        GateVerdict::Ineligible { why } => {
            let refusal = RefusalView {
                code: FQUARRY_REF_232.to_string(),
                kind: RefusalKind::Evidence,
                why: format!(
                    "bundle is ineligible for gate verification: {}",
                    why.summary()
                ),
                evidence: Vec::new(),
                scope: report.scope_label.as_str().to_string(),
                reason: why.summary(),
                retry: RetryClass::FixInputAndRetry,
                hint: Some(
                    "Regenerate a qualified pinned bundle with independent principal and clean-input manifest"
                        .to_string(),
                ),
                docs: format!("fquarry robot-docs refusal {FQUARRY_REF_232}"),
            };
            let next_actions = vec![NextAction {
                argv: vec![
                    "fquarry".to_string(),
                    "robot-docs".to_string(),
                    "refusal".to_string(),
                    FQUARRY_REF_232.to_string(),
                ],
                requires: ScopeKind::PublicRead,
            }];
            (
                Status::VerificationFailed,
                ExitCode::VerificationFailure,
                Some(refusal),
                Vec::new(),
                next_actions,
            )
        }
        GateVerdict::PassSelfVerified { .. } => {
            let refusal = RefusalView {
                code: FQUARRY_REF_232.to_string(),
                kind: RefusalKind::Evidence,
                why: "PassSelfVerified is a producer self-check and never closes a gate (INV-VERIFY-1)"
                    .to_string(),
                evidence: Vec::new(),
                scope: report.scope_label.as_str().to_string(),
                reason: "producer_self_verified_cannot_close_gate".to_string(),
                retry: RetryClass::FixInputAndRetry,
                hint: Some(
                    "Run fquarry-verify bundle as an independent verifier principal".to_string(),
                ),
                docs: format!("fquarry robot-docs refusal {FQUARRY_REF_232}"),
            };
            (
                Status::VerificationFailed,
                ExitCode::VerificationFailure,
                Some(refusal),
                Vec::new(),
                Vec::new(),
            )
        }
    };

    let cut = if cut_id.trim().is_empty() {
        "offline-verify-cut"
    } else {
        cut_id
    };

    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: "verify.bundle".to_string(),
        world: WorldRef::Replay,
        status,
        exit,
        as_of: EvidenceCutView {
            cut_id: Some(cut.to_string()),
            committed_head: Some("offline-verifier".to_string()),
            valid_at: Some(PosixNanos(0)),
            known_at: Some(PosixNanos(0)),
            freshness_lag_ms: Some(BoundedCounter::new(0)?),
            completeness: report.scope_label.as_str().to_string(),
        },
        build: build_digest,
        mandate: None,
        data: Some(report),
        claims: Vec::new(),
        effect: None,
        refusal,
        warnings,
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T1PublicDomain,
        synthetic: is_synthetic,
        next_actions,
        flags: NoClaimFlags::FALSE,
    };
    envelope.validate()?;
    Ok(envelope)
}

/// Truncate an untrusted error message to at most `max_bytes` on a valid UTF-8 char boundary.
pub fn truncate_utf8_bounded(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...(truncated {} bytes)", &s[..end], s.len() - end)
}

/// Build an `FMT-ENV-1` error envelope for operational exits (usage 2, degraded 4, I/O 5, denied 7, wire 8).
pub fn build_operational_error_envelope(
    exit: ExitCode,
    refusal_code: &str,
    reason: &str,
    build_digest: WireDigest,
) -> Result<Envelope<VerificationReport>, WireError> {
    let (status, kind, retry) = match exit {
        ExitCode::Usage => (
            Status::UsageRefused,
            RefusalKind::Usage,
            RetryClass::FixInputAndRetry,
        ),
        ExitCode::Degraded => (
            Status::Degraded,
            RefusalKind::Evidence,
            RetryClass::FixInputAndRetry,
        ),
        ExitCode::FoundationIo => (
            Status::FoundationIoFailed,
            RefusalKind::Evidence,
            RetryClass::FixInputAndRetry,
        ),
        ExitCode::SafetyOrAuthDenied => (
            Status::AuthorizationDenied,
            RefusalKind::Authority,
            RetryClass::EscalateToOwner,
        ),
        _ => (
            Status::VerificationFailed,
            RefusalKind::WireValidation,
            RetryClass::FixInputAndRetry,
        ),
    };
    let code = if refusal_code.starts_with("FQUARRY-REF-") {
        refusal_code
    } else {
        FQUARRY_REF_491
    };
    let bounded_reason = truncate_utf8_bounded(reason, 4096);
    let warnings = if exit == ExitCode::Degraded {
        vec![DegradeReason {
            code: code.to_string(),
            summary: bounded_reason.clone(),
        }]
    } else {
        Vec::new()
    };
    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: "verify.bundle".to_string(),
        world: WorldRef::Replay,
        status,
        exit,
        as_of: EvidenceCutView {
            cut_id: Some("offline-verify-cut".to_string()),
            committed_head: Some("offline-verifier".to_string()),
            valid_at: Some(PosixNanos(0)),
            known_at: Some(PosixNanos(0)),
            freshness_lag_ms: Some(BoundedCounter::new(0)?),
            completeness: "local in scope".to_string(),
        },
        build: build_digest,
        mandate: None,
        data: None,
        claims: Vec::new(),
        effect: None,
        refusal: Some(RefusalView {
            code: code.to_string(),
            kind,
            why: bounded_reason.clone(),
            evidence: Vec::new(),
            scope: "offline_verifier".to_string(),
            reason: bounded_reason,
            retry,
            hint: None,
            docs: format!("fquarry robot-docs refusal {code}"),
        }),
        warnings,
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T1PublicDomain,
        synthetic: false,
        next_actions: vec![NextAction {
            argv: vec![
                "fquarry".to_string(),
                "robot-docs".to_string(),
                "refusal".to_string(),
                code.to_string(),
            ],
            requires: ScopeKind::PublicRead,
        }],
        flags: NoClaimFlags::FALSE,
    };
    envelope.validate()?;
    Ok(envelope)
}

#[cfg(test)]
mod tests {
    //! B1: a `Pass` proof is bound to the exact report it was minted into. These tests reach
    //! crate-private constructors to model an in-crate mutation or transplant, which external
    //! crates cannot express at all (see the `compile_fail` doctests on `VerificationReport`).

    use super::*;

    fn digest(tag: &[u8]) -> WireDigest {
        blake3_wire_digest(tag)
    }

    fn principal(name: &str) -> PrincipalId {
        PrincipalId::new(name).expect("principal")
    }

    fn report_for(bundle_tag: &[u8], verdict: GateVerdict) -> VerificationReport {
        VerificationReport::assemble(
            Some(digest(bundle_tag)),
            Some(GateId::new("GATE-VERIFY-01").expect("gate")),
            Some(digest(b"stage")),
            verdict,
            VerificationScopeLabel::LocalInScope,
            EvidenceSupportLevel::LocalDeterministicControl,
            EvidenceSupportLevel::LocalDeterministicControl,
            VerifiedIndependence::default(),
            principal("verifier"),
            Some(principal("producer")),
            true,
        )
    }

    fn minted_pass() -> GateVerdict {
        GateVerdict::Pass(VerifiedPassProof::mint_verified_pass(
            OperatingCharacteristic::Deterministic {
                expected_roster: digest(b"roster"),
                mutated_controls: digest(b"controls"),
            },
            ReceiptRef("rcpt:verify:unit".to_string()),
        ))
    }

    fn build(report: VerificationReport) -> Result<Envelope<VerificationReport>, WireError> {
        build_verdict_envelope(report, "cut", digest(b"build"))
    }

    #[test]
    fn sealed_pass_renders_ok_envelope() {
        let sealed = report_for(b"bundle-a", minted_pass())
            .seal_pass_binding()
            .expect("seal");
        let env = build(sealed).expect("bound Pass renders");
        assert_eq!(env.status, Status::Ok);
        assert_eq!(env.exit, ExitCode::Ok);
    }

    #[test]
    fn mutated_pass_report_is_refused() {
        let sealed = report_for(b"bundle-a", minted_pass())
            .seal_pass_binding()
            .expect("seal");
        let mut forged = sealed;
        forged.bundle_id = Some(digest(b"bundle-never-verified"));
        forged.scope_label = VerificationScopeLabel::ExternalTrusted;
        forged.granted_support = EvidenceSupportLevel::ExternalEmpirical;
        forged.synthetic = false;
        let err = build(forged).expect_err("mutated Pass report must not render");
        assert_eq!(err.kind, WireErrorKind::PreimageMismatch);
        assert!(err.message.contains("transplanted or mutated"), "{err}");

        // Any single field change is enough.
        let mut one_field = report_for(b"bundle-a", minted_pass())
            .seal_pass_binding()
            .expect("seal");
        one_field.synthetic = false;
        assert!(build(one_field).is_err());
    }

    #[test]
    fn transplanted_pass_proof_is_refused() {
        let real = report_for(b"bundle-a", minted_pass())
            .seal_pass_binding()
            .expect("seal");
        let pending = GateVerdict::Pending {
            missing: vec![EvidenceNeed {
                item: "information_target".to_string(),
                detail: "shortfall".to_string(),
            }],
        };
        let mut other = report_for(b"bundle-b", pending)
            .seal_pass_binding()
            .expect("seal non-Pass is a no-op");
        assert_eq!(
            build(other.clone()).expect("pending").exit,
            ExitCode::Degraded
        );
        other.verdict = real.verdict.clone();
        let err = build(other).expect_err("transplanted proof must not render");
        assert_eq!(err.kind, WireErrorKind::PreimageMismatch);
    }

    #[test]
    fn unbound_pass_proof_is_refused() {
        let unbound = report_for(b"bundle-a", minted_pass());
        let err = build(unbound).expect_err("unbound Pass must not render");
        assert!(err.message.contains("not bound"), "{err}");
    }

    /// S1: only a `Pass` bound to exactly its report closes the gate; an unbound, mutated or
    /// transplanted (cloned and detached) `Pass` does not.
    #[test]
    fn report_closes_gate_only_with_bound_pass() {
        let real = report_for(b"bundle-a", minted_pass())
            .seal_pass_binding()
            .expect("seal");
        assert!(real.closes_gate());

        assert!(!report_for(b"bundle-a", minted_pass()).closes_gate());

        let mut mutated = real.clone();
        mutated.scope_label = VerificationScopeLabel::ExternalTrusted;
        assert!(!mutated.closes_gate());

        let mut transplanted = report_for(b"bundle-b", GateVerdict::producer_self_verified(b"x"));
        assert!(!transplanted.closes_gate());
        transplanted.verdict = real.verdict().clone();
        assert!(!transplanted.closes_gate());
    }
}
