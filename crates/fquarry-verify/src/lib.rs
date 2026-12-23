#![forbid(unsafe_code)]
//! `fquarry-verify` — independent offline verifier, bundle format, trust root,
//! and registered-roster gate evaluator (WP-06 / BD-013, plan §§40–41).
//!
//! Boundary invariants (§40.5, ADR-SURF-14, ADR-VERIFY-06):
//! - Read-only offline verification with zero write access to `fquarry-ledger` and
//!   zero dependency on `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`,
//!   `fquarry-sealer`, `fquarry-cli`, or networking crates.
//! - Uses audited Rust primitives (`blake3`, `ed25519-dalek::VerifyingKey::verify_strict`,
//!   `serde`, `serde_json`) and `fquarry-wire`'s strict JCS / `FMT-ENV-1` envelope codecs.
//!   Production source is verify-only (zero `SigningKey` or `Signer`).
//! - Implements its own independent §40.3 JSONL step-log hash-chain and roster-coverage
//!   checker; NEVER imports or links `fquarry_wire::steplog::check_log`.
//! - Only `fquarry-verify::gates::verify`'s independent rerun path can mint sealed
//!   `GateVerdict::Pass(VerifiedPassProof)`; producer checks remain `PassSelfVerified`
//!   (INV-VERIFY-1, ADJ-R1-3).

pub mod authority_replay;
pub mod exploits;
pub mod forecast_replay;
pub mod gates;
pub mod journal_replay;
pub mod known_answers;
pub mod monitors;
pub mod oracles;
pub mod plan_evidence;
pub mod resource_replay;
pub mod scores;

pub use gates::bundle::{
    BUNDLE_CONTENT_SCHEMA_V1, BUNDLE_SCHEMA_V1, BUNDLE_SIGN_DOMAIN_TAG, BundleSignature,
    CleanBuildManifest, FixtureProvenance, GateId, IndependenceClaim, ObservationRef, OracleRef,
    OutputDigest, PathDigest, PinSet, PinnedComponent, PinnedInput, PrincipalId, RunnerKind,
    RunnerReceipt, StorageRef, ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
    VerifyBundleContentPayload, VerifyBundlePayload,
};
pub use gates::steplog_verify::{
    ExpectedStep, StepLogFailure, StepLogFailureKind, VerifierDeclaredStep, VerifierStepRecord,
    VerifierStepRoster, compute_genesis_prev, compute_roster_digest, compute_step_log_head,
    parse_jsonl_records, verify_step_log_and_roster, verify_step_outputs_match_bundle,
};
pub use gates::trust_root::{
    ExternalProvenanceRef, RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1,
    TRUST_ROOT_SIGN_DOMAIN_TAG, TRUST_ROOT_SIGN_PURPOSE, TrustRoot, TrustRootLoadError,
    TrustedPrincipalKey, TypedArgRule, decode_trust_root_strict, load_trust_root,
};
pub use gates::verdict::{
    DecodedGateVerdict, DecodedVerificationReport, EvidenceNeed, EvidenceSupportLevel,
    FQUARRY_REF_232, FQUARRY_REF_233, FQUARRY_REF_235, FQUARRY_REF_301, FQUARRY_REF_492,
    GateVerdict, Ineligibility, OperatingCharacteristic, ReceiptRef, VerificationReport,
    VerificationScopeLabel, VerifiedPassProof, VerifyFailure, build_operational_error_envelope,
    build_verdict_envelope, build_verdict_envelope_with_pending_action,
};
pub use gates::verify::{VerifyContext, VerifyError, verify_bundle, verify_bundle_file};
pub use monitors::{
    COVERAGE_WITNESS_SCHEMA_V2, COVERAGE_WITNESS_SIGN_DOMAIN_TAG, COVERAGE_WITNESS_SIGN_PURPOSE,
    CoverageWitness, CoverageWitnessPayload, WitnessCheckOutcome, check_coverage_witness,
    check_witness_content_binding, check_witness_run_binding,
};
pub use oracles::{ComparisonRule, VerifiedIndependence};
pub use scores::DeterminismClass;
