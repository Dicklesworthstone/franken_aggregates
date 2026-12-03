//! Ordered offline verification pipeline (`gates::verify`, ADR-VERIFY-01..08, INV-VERIFY-1..7).

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use ed25519_dalek::VerifyingKey;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::ExitCode;
use serde::Serialize;

use crate::gates::bundle::{
    FixtureProvenance, OutputDigest, PrincipalId, VERIFY_BUDGET, VerifyBundle,
};
use crate::gates::steplog_verify::{verify_step_log_and_roster, verify_step_outputs_match_bundle};
use crate::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TrustRoot, TrustRootLoadError, load_trust_root,
};
use crate::gates::verdict::{
    EvidenceSupportLevel, FQUARRY_REF_232, FQUARRY_REF_235, FQUARRY_REF_301, GateVerdict,
    Ineligibility, ReceiptRef, VerificationReport, VerificationScopeLabel, VerifiedPassProof,
    VerifyFailure,
};
use crate::exploits::runner::rerun_gate_gym_03_m0_v1;
use crate::known_answers::acct::rerun_gate_acct_01_v1;
use crate::known_answers::blast::rerun_gate_blast_01_v1;
use crate::known_answers::cap::rerun_gate_cap_01_v1;
use crate::known_answers::dep::rerun_gate_dep_01_v1;
use crate::known_answers::disp::rerun_gate_disp_01_v1;
use crate::known_answers::fa_pin::rerun_gate_fa_01_m0_v1;
use crate::known_answers::geo_m0::rerun_gate_geo_04_m0_v1;
use crate::known_answers::haul::rerun_gate_haul_01_v1;
use crate::known_answers::int_num::rerun_int_num_001_v1;
use crate::known_answers::logi::rerun_gate_logi_01_v1;
use crate::known_answers::logi_int::rerun_gate_logi_02_v1;
use crate::known_answers::matdb::rerun_gate_matdb_01_v1;
use crate::known_answers::mkt::rerun_gate_mkt_02_v1;
use crate::known_answers::plant::rerun_gate_plant_01_v1;
use crate::known_answers::qual::rerun_gate_qual_01_v1;
use crate::known_answers::tally::rerun_gate_tally_01_v1;
use crate::known_answers::twin::rerun_gate_twin_01_v1;
use crate::known_answers::wall::rerun_gate_wall_01_v1;
use crate::known_answers::{blake3_wire_digest, compare_known_answer_outputs, rerun_toy_gate_v1};
use crate::monitors::{
    WitnessCheckOutcome, check_coverage_witness, check_witness_content_binding,
    check_witness_run_binding,
};
use crate::oracles::pin_build::rerun_gate_verify_03_m0_v1;
use crate::plan_evidence::rerun_gate_verify_04_m0_v1;
use crate::oracles::{
    ComparisonRule, VerifiedIndependence, check_required_independence, validate_independence_claims,
};
use crate::scores::validate_operating_characteristic;

/// Default wall-clock deadline for an external registered rerun binary (30 seconds).
pub const DEFAULT_RERUN_TIMEOUT: Duration = Duration::from_secs(30);

/// Upper bound on registered external binary size read during digest verification (64 MiB).
const MAX_EXTERNAL_BINARY_BYTES: u64 = 64 * 1024 * 1024;

/// Highest support a bundle with synthetic inputs may claim: `ExternalEmpirical` requires pinned
/// non-synthetic data (INV-CLAIM-1; synthetic output never upgrades to empirical evidence).
const SYNTHETIC_SUPPORT_CEILING: EvidenceSupportLevel =
    EvidenceSupportLevel::ExternalDeterministicControl;

/// Optional runtime context passed into `verify_bundle` / `verify_bundle_file`.
///
/// Note (INV-VERIFY-1): there is intentionally NO override for `verifier_principal`;
/// the verifier identity ALWAYS comes solely from `trust_root.verifier_principal`.
#[derive(Clone, Debug, Default)]
pub struct VerifyContext {
    /// Optional clean source-tree directory verified against `CleanBuildManifest.source_tree` (INV-VERIFY-7).
    pub source_tree_root: Option<PathBuf>,
    /// Optional out-of-band external authority verifying key (supplied outside `TrustRoot` JSON)
    /// required to elevate scope from `"local in scope"` to `"external trusted"` (OPEN-SURF-13).
    pub pinned_authority_key: Option<VerifyingKey>,
    /// Optional timeout for `RegisteredEntryPoint::ExternalBinary` execution (defaults to 30s).
    pub rerun_timeout: Option<Duration>,
    /// Decode budget (defaults to `VERIFY_BUDGET`).
    pub budget: Option<DecodeBudget>,
}

/// Pre-verdict operational failure preventing bundle evaluation (maps to exits 5, 7, or 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyError {
    /// Missing bundle file or foundation I/O failure (exit 5).
    Io(String),
    /// Unreadable or custody-unsafe trust root (exit 7).
    PermissionDenied(String),
    /// Malformed wire encoding / non-canonical JSON / budget exceeded (exit 8).
    WireInvalid(String),
}

impl VerifyError {
    pub const fn exit_code(&self) -> ExitCode {
        match self {
            Self::Io(_) => ExitCode::FoundationIo,
            Self::PermissionDenied(_) => ExitCode::SafetyOrAuthDenied,
            Self::WireInvalid(_) => ExitCode::VerificationFailure,
        }
    }

    pub const fn refusal_code(&self) -> &'static str {
        match self {
            Self::Io(_) => FQUARRY_REF_235,
            Self::PermissionDenied(_) => FQUARRY_REF_301,
            Self::WireInvalid(_) => FQUARRY_REF_232,
        }
    }
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "foundation I/O failure (exit 5): {msg}"),
            Self::PermissionDenied(msg) => write!(f, "access denied (exit 7): {msg}"),
            Self::WireInvalid(msg) => write!(f, "invalid wire encoding (exit 8): {msg}"),
        }
    }
}

impl std::error::Error for VerifyError {}

/// Load a verifier-owned trust root and a `VerifyBundle` from disk and verify offline.
pub fn verify_bundle_file(
    trust_root_path: &Path,
    bundle_path: &Path,
    ctx: &VerifyContext,
) -> Result<VerificationReport, VerifyError> {
    let budget = ctx.budget.unwrap_or(VERIFY_BUDGET);

    let trust_root = load_trust_root(trust_root_path, budget).map_err(|e| match e {
        TrustRootLoadError::PermissionDenied(msg) => VerifyError::PermissionDenied(msg),
        TrustRootLoadError::Io(msg) => VerifyError::Io(msg),
        TrustRootLoadError::Invalid(msg) => VerifyError::WireInvalid(msg),
    })?;

    let bundle_meta = match fs::symlink_metadata(bundle_path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(VerifyError::PermissionDenied(format!(
                "permission denied reading bundle `{}`: {e}",
                bundle_path.display()
            )));
        }
        Err(e) => {
            return Err(VerifyError::Io(format!(
                "cannot stat bundle `{}`: {e}",
                bundle_path.display()
            )));
        }
    };
    if !bundle_meta.file_type().is_file() {
        return Err(VerifyError::WireInvalid(format!(
            "bundle `{}` must be a regular file",
            bundle_path.display()
        )));
    }
    if bundle_meta.len() > budget.max_encoded_bytes as u64 {
        return Err(VerifyError::WireInvalid(format!(
            "bundle `{}` size {} exceeds budget {}",
            bundle_path.display(),
            bundle_meta.len(),
            budget.max_encoded_bytes
        )));
    }
    let raw_bundle = match fs::read(bundle_path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(VerifyError::PermissionDenied(format!(
                "permission denied reading bundle `{}`: {e}",
                bundle_path.display()
            )));
        }
        Err(e) => {
            return Err(VerifyError::Io(format!(
                "failed reading bundle `{}`: {e}",
                bundle_path.display()
            )));
        }
    };

    let bundle = VerifyBundle::decode_strict(&raw_bundle, budget)
        .map_err(|e| VerifyError::WireInvalid(e.to_string()))?;

    Ok(verify_bundle(&trust_root, &bundle, ctx))
}

/// Verify an in-memory `VerifyBundle` against a verifier-owned `TrustRoot` in the strict
/// ADR-VERIFY-01..08 / INV-VERIFY-1..7 order.
///
/// Only this function's verified independent-rerun completion path mints sealed
/// `GateVerdict::Pass(VerifiedPassProof)`.
pub fn verify_bundle(
    trust_root: &TrustRoot,
    bundle: &VerifyBundle,
    ctx: &VerifyContext,
) -> VerificationReport {
    let verifier_principal = trust_root.verifier_principal.clone();
    let budget = ctx.budget.unwrap_or(VERIFY_BUDGET);
    let timeout = ctx.rerun_timeout.unwrap_or(DEFAULT_RERUN_TIMEOUT);
    let mut is_synthetic = bundle.inputs.iter().any(|inp| {
        matches!(
            inp.provenance,
            FixtureProvenance::ProtocolControl
                | FixtureProvenance::SealedGenerated
                | FixtureProvenance::StandIn
        )
    });

    let build_report = |verdict: GateVerdict,
                        scope_label: VerificationScopeLabel,
                        granted_support: EvidenceSupportLevel,
                        verified_independence: VerifiedIndependence,
                        synthetic: bool| {
        let capped_support = granted_support.min(bundle.declared_support);
        VerificationReport::assemble(
            Some(bundle.bundle_id.clone()),
            Some(bundle.gate.clone()),
            Some(bundle.registered_stage.clone()),
            verdict,
            scope_label,
            bundle.declared_support,
            capped_support,
            verified_independence,
            verifier_principal.clone(),
            Some(bundle.producer.clone()),
            synthetic,
        )
    };

    // 0. Validate trust root invariants (key uniqueness, stage uniqueness, ceremony digest)
    //    and resolve scope_label cryptographically against optional out-of-band authority key.
    if let Err(detail) = trust_root.validate() {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<trust_root>".to_string(),
                reason: VerifyFailure::TrustRootAuthenticationFailed { detail },
            },
            VerificationScopeLabel::LocalInScope,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    let scope_label = match trust_root.resolve_scope_label(ctx.pinned_authority_key.as_ref()) {
        Ok(label) => label,
        Err(detail) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<trust_root>".to_string(),
                    reason: VerifyFailure::TrustRootAuthenticationFailed { detail },
                },
                VerificationScopeLabel::LocalInScope,
                EvidenceSupportLevel::None,
                VerifiedIndependence::default(),
                is_synthetic,
            );
        }
    };

    // 1. Recompute `bundle_id` = BLAKE3(JCS(payload excluding id and signature)).
    let computed_id = match bundle.compute_bundle_id() {
        Ok(id) => id,
        Err(e) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<bundle_id>".to_string(),
                    reason: VerifyFailure::WitnessInvalid {
                        detail: format!("failed canonicalizing bundle payload: {e}"),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                VerifiedIndependence::default(),
                is_synthetic,
            );
        }
    };
    if computed_id != bundle.bundle_id {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<bundle_id>".to_string(),
                reason: VerifyFailure::BundleIdMismatch {
                    claimed: bundle.bundle_id.clone(),
                    computed: computed_id,
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }

    // 2. INV-VERIFY-1: producer principal must differ from trust-root verifier principal -> else Ineligible.
    if bundle.producer == verifier_principal {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::SamePrincipal {
                    principal: bundle.producer.clone(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }

    // 3. Authenticate producer signature against verifier-owned trusted principal keys (Ed25519 verify_strict).
    let Some(principal_key) =
        trust_root.lookup_principal_key(&bundle.producer, &bundle.signature.key_id)
    else {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<producer_auth>".to_string(),
                reason: VerifyFailure::SubstitutedPrincipal {
                    principal: bundle.producer.clone(),
                    detail: format!(
                        "principal `{}` with key_id `{}` is not registered in trust root",
                        bundle.producer, bundle.signature.key_id
                    ),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    };
    let verifying_key = match principal_key.verifying_key() {
        Ok(k) => k,
        Err(detail) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<producer_auth>".to_string(),
                    reason: VerifyFailure::SubstitutedPrincipal {
                        principal: bundle.producer.clone(),
                        detail,
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                VerifiedIndependence::default(),
                is_synthetic,
            );
        }
    };
    if let Err(detail) = bundle.verify_signature(&verifying_key) {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<producer_auth>".to_string(),
                reason: VerifyFailure::SubstitutedPrincipal {
                    principal: bundle.producer.clone(),
                    detail,
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }

    // 4. Resolve registered stage from the verifier trust root (ADR-VERIFY-01).
    let Some(stage) = trust_root.lookup_stage(&bundle.registered_stage) else {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<registered_stage>".to_string(),
                reason: VerifyFailure::UnregisteredStage {
                    registered_stage: bundle.registered_stage.clone(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    };
    if matches!(
        stage.registered_entrypoint,
        RegisteredEntryPoint::BuiltinToyGateV1
            | RegisteredEntryPoint::BuiltinGateAcct01V1
            | RegisteredEntryPoint::BuiltinGateBlast01V1
            | RegisteredEntryPoint::BuiltinGateCap01V1
            | RegisteredEntryPoint::BuiltinGateDep01V1
            | RegisteredEntryPoint::BuiltinGateDisp01V1
            | RegisteredEntryPoint::BuiltinGateHaul01V1
            | RegisteredEntryPoint::BuiltinGateLogi01V1
            | RegisteredEntryPoint::BuiltinGateLogi02V1
            | RegisteredEntryPoint::BuiltinGateMkt02V1
            | RegisteredEntryPoint::BuiltinGatePlant01V1
            | RegisteredEntryPoint::BuiltinGateQual01V1
            | RegisteredEntryPoint::BuiltinGateTally01V1
            | RegisteredEntryPoint::BuiltinGateTwin01V1
            | RegisteredEntryPoint::BuiltinIntNum001V1
            | RegisteredEntryPoint::BuiltinGateWall01V1
            | RegisteredEntryPoint::BuiltinGateGym03M0V1
            | RegisteredEntryPoint::BuiltinGateVerify03M0V1
            | RegisteredEntryPoint::BuiltinGateMatdb01V1
            | RegisteredEntryPoint::BuiltinGateFa01M0V1
            | RegisteredEntryPoint::BuiltinGateVerify04M0V1
            | RegisteredEntryPoint::BuiltinGateGeo04M0V1
    ) {
        is_synthetic = true;
    }
    if bundle.gate != stage.gate {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<registered_stage>".to_string(),
                reason: VerifyFailure::GateMismatch {
                    expected: stage.gate.clone(),
                    actual: bundle.gate.clone(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    if !stage.determinism_class.is_certifiable() {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::NonCertifiableDeterminismClass {
                    class: stage.determinism_class.as_str().to_string(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    if let Err(why) = validate_operating_characteristic(&stage.operating_characteristic) {
        return build_report(
            GateVerdict::Ineligible { why },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }

    // 5. Qualification / Ineligibility gates (ADR-VERIFY-03, ADR-VERIFY-04, INV-VERIFY-5, -6, -7).
    if !bundle.pins.is_fully_pinned() {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::UnpinnedBuild {
                    detail: "PinSet is marked unpinned, has empty components, or carries a non-pinned component/toolchain"
                        .to_string(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    if bundle.pins.toolchain != bundle.runner.toolchain {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::UnpinnedBuild {
                    detail: format!(
                        "PinSet.toolchain ({}:{}) differs from RunnerReceipt.toolchain ({}:{})",
                        bundle.pins.toolchain.channel,
                        bundle.pins.toolchain.digest,
                        bundle.runner.toolchain.channel,
                        bundle.runner.toolchain.digest
                    ),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    if let Some(stand_in) = bundle
        .inputs
        .iter()
        .find(|inp| inp.provenance == FixtureProvenance::StandIn)
    {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::StandInFixture {
                    input_name: stand_in.name.clone(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    if bundle.runner.host.trim().is_empty() || bundle.runner.toolchain.channel.trim().is_empty() {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::MissingRunnerProvenance {
                    detail: "RunnerReceipt requires non-empty host and toolchain.channel"
                        .to_string(),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    }
    let Some(ref manifest_digest) = bundle.runner.clean_input_manifest else {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::MissingCleanInputManifest,
            },
            scope_label,
            EvidenceSupportLevel::None,
            VerifiedIndependence::default(),
            is_synthetic,
        );
    };

    // High #7: --source-tree verification MUST NOT be silently skipped when clean_build_manifest is None;
    // when present, embedded CleanBuildManifest must cross-check against bundle.runner and bundle.pins.
    match &bundle.clean_build_manifest {
        None => {
            if ctx.source_tree_root.is_some() {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<clean_input_manifest>".to_string(),
                        reason: VerifyFailure::CleanBuildManifestMismatch {
                            detail: "--source-tree was requested, but bundle.clean_build_manifest is absent"
                                .to_string(),
                        },
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    VerifiedIndependence::default(),
                    is_synthetic,
                );
            }
        }
        Some(cbm) => {
            if cbm.runner.clean_input_manifest.is_some() {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<clean_input_manifest>".to_string(),
                        reason: VerifyFailure::CleanBuildManifestMismatch {
                            detail: "embedded CleanBuildManifest.runner.clean_input_manifest must be null"
                                .to_string(),
                        },
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    VerifiedIndependence::default(),
                    is_synthetic,
                );
            }
            if cbm.runner.kind != bundle.runner.kind
                || cbm.runner.host != bundle.runner.host
                || cbm.runner.toolchain != bundle.runner.toolchain
                || cbm.toolchain != bundle.runner.toolchain
                || cbm.toolchain != bundle.pins.toolchain
            {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<clean_input_manifest>".to_string(),
                        reason: VerifyFailure::CleanBuildManifestMismatch {
                            detail: "embedded CleanBuildManifest runner/toolchain metadata disagrees with bundle.runner or bundle.pins.toolchain"
                                .to_string(),
                        },
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    VerifiedIndependence::default(),
                    is_synthetic,
                );
            }
            match cbm.digest() {
                Ok(computed) if &computed == manifest_digest => {}
                Ok(computed) => {
                    return build_report(
                        GateVerdict::Fail {
                            first_failure: "<clean_input_manifest>".to_string(),
                            reason: VerifyFailure::CleanBuildManifestMismatch {
                                detail: format!(
                                    "RunnerReceipt.clean_input_manifest ({manifest_digest}) != CleanBuildManifest digest ({computed})"
                                ),
                            },
                        },
                        scope_label,
                        EvidenceSupportLevel::None,
                        VerifiedIndependence::default(),
                        is_synthetic,
                    );
                }
                Err(e) => {
                    return build_report(
                        GateVerdict::Fail {
                            first_failure: "<clean_input_manifest>".to_string(),
                            reason: VerifyFailure::CleanBuildManifestMismatch {
                                detail: e.to_string(),
                            },
                        },
                        scope_label,
                        EvidenceSupportLevel::None,
                        VerifiedIndependence::default(),
                        is_synthetic,
                    );
                }
            }
            if let Some(ref tree_root) = ctx.source_tree_root
                && let Err(detail) = cbm.verify_directory_tree(tree_root)
            {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<clean_input_manifest>".to_string(),
                        reason: VerifyFailure::UntrackedBuildInput { detail },
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    VerifiedIndependence::default(),
                    is_synthetic,
                );
            }
        }
    }

    let pinned_inputs_digest = match bundle.compute_pinned_inputs_digest() {
        Ok(d) => d,
        Err(e) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<inputs>".to_string(),
                    reason: VerifyFailure::WitnessInvalid {
                        detail: format!("failed hashing bundle inputs: {e}"),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                VerifiedIndependence::default(),
                is_synthetic,
            );
        }
    };
    let verified_ind = match validate_independence_claims(
        &bundle.independence,
        &verifier_principal,
        &pinned_inputs_digest,
        &stage.allowed_oracles,
        &stage.allowed_observations,
    ) {
        Ok(v) => v,
        Err(why) => {
            return build_report(
                GateVerdict::Ineligible { why },
                scope_label,
                EvidenceSupportLevel::None,
                VerifiedIndependence::default(),
                is_synthetic,
            );
        }
    };
    if let Err(why) = check_required_independence(
        verified_ind,
        stage.require_custody,
        stage.require_recomputation,
        stage.require_implementation,
        stage.require_empirical_measurement,
    ) {
        return build_report(
            GateVerdict::Ineligible { why },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // INV-VERIFY-5: reject bundles claiming support above the stage's evidence ceiling.
    if bundle.declared_support > stage.max_support_level {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::EvidenceSupportExceeded {
                    claimed: bundle.declared_support,
                    max_allowed: stage.max_support_level,
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }
    // L2 / INV-CLAIM-1: `ExternalEmpirical` means pinned non-synthetic data. A bundle with any
    // synthetic input (or run by a synthetic entry point) that claims it is refused like any
    // other overclaim, never clamped.
    if is_synthetic && bundle.declared_support > SYNTHETIC_SUPPORT_CEILING {
        return build_report(
            GateVerdict::Ineligible {
                why: Ineligibility::EvidenceSupportExceeded {
                    claimed: bundle.declared_support,
                    max_allowed: SYNTHETIC_SUPPORT_CEILING,
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 6. Runner identity & allowed typed argv checks (ADR-VERIFY-01).
    let runner_id_digest = match bundle.runner.identity_digest() {
        Ok(d) => d,
        Err(e) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<runner>".to_string(),
                    reason: VerifyFailure::UnregisteredRunner {
                        detail: e.to_string(),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                verified_ind,
                is_synthetic,
            );
        }
    };
    if !stage.allowed_runner_kinds.contains(&bundle.runner.kind)
        || !stage.allowed_runner_hosts.contains(&bundle.runner.host)
        || runner_id_digest != stage.runner_digest
    {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<runner>".to_string(),
                reason: VerifyFailure::UnregisteredRunner {
                    detail: format!(
                        "runner ({:?}, host=`{}`, digest={runner_id_digest}) does not match registered stage runner {}",
                        bundle.runner.kind, bundle.runner.host, stage.runner_digest
                    ),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }
    if let Err(detail) = stage.validate_argv(&bundle.argv) {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<argv>".to_string(),
                reason: VerifyFailure::DisallowedArgument { arg: detail },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 7. Cryptographically authenticated CoverageWitness chronology, terminal position,
    //    and witnessed shortfall (Critical #6, INV-VERIFY-2). An invalid witness fails here;
    //    a witnessed shortfall is only recorded, and becomes `Pending` after every integrity
    //    check below has passed, so `Fail` always wins over `Pending` (M1).
    let expected_roster_digest = match crate::gates::steplog_verify::compute_roster_digest(
        &stage.expected_roster,
        VERIFY_BUDGET,
    ) {
        Ok(d) => d,
        Err(e) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<coverage_witness>".to_string(),
                    reason: VerifyFailure::WitnessInvalid {
                        detail: e.to_string(),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                verified_ind,
                is_synthetic,
            );
        }
    };
    let witness_vk: Option<VerifyingKey> = match trust_root.lookup_witness_key(
        &bundle.witness_payload.witness_principal,
        &bundle.witness_payload.signature.key_id,
    ) {
        Some(entry) => match entry.verifying_key() {
            Ok(vk) => Some(vk),
            Err(detail) => {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<coverage_witness>".to_string(),
                        reason: VerifyFailure::WitnessInvalid { detail },
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    verified_ind,
                    is_synthetic,
                );
            }
        },
        None => None,
    };
    let witness_outcome = match check_coverage_witness(
        &bundle.witness_payload,
        &bundle.producer,
        witness_vk.as_ref(),
        &bundle.coverage_witness,
        &expected_roster_digest,
        stage.terminal_position.value(),
    ) {
        Ok(outcome) => outcome,
        Err(reason) => {
            return build_report(
                GateVerdict::Fail {
                    first_failure: "<coverage_witness>".to_string(),
                    reason,
                },
                scope_label,
                EvidenceSupportLevel::None,
                verified_ind,
                is_synthetic,
            );
        }
    };

    // 8. Independent step-log hash chain and roster coverage check (ADR-VERIFY-05, INV-VERIFY-2).
    if let Err(step_fail) = verify_step_log_and_roster(
        &bundle.steps,
        &stage.expected_roster,
        &stage.expected_steps,
        true,
    ) {
        let first_failure = step_fail.first_failure_step.clone();
        return build_report(
            GateVerdict::Fail {
                first_failure,
                reason: VerifyFailure::StepCoverage { failure: step_fail },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 8b. The witness must attest THIS run (B2): its signed `run_id` and `step_log_head` must
    //     equal the run identity and hash-chain head of the step log just verified, so a witness
    //     signed for another run cannot be replayed into this bundle.
    if let Err(reason) = check_witness_run_binding(&bundle.witness_payload, &bundle.steps) {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<coverage_witness>".to_string(),
                reason,
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 9. Dispatch explicitly on `stage.comparison_rule` (Critical #4) and run registered offline rerun (§41.2).
    let rerun_outputs = match &stage.comparison_rule {
        ComparisonRule::ExactDigest => {
            let outputs = match execute_registered_rerun(stage, bundle, budget, timeout) {
                Ok(outputs) => outputs,
                Err(reason) => {
                    return build_report(
                        GateVerdict::Fail {
                            first_failure: "<rerun>".to_string(),
                            reason,
                        },
                        scope_label,
                        EvidenceSupportLevel::None,
                        verified_ind,
                        is_synthetic,
                    );
                }
            };
            if let Err(reason) =
                compare_known_answer_outputs(&stage.expected_outputs, &bundle.outputs, &outputs)
            {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<rerun_output>".to_string(),
                        reason,
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    verified_ind,
                    is_synthetic,
                );
            }
            outputs
        }
        ComparisonRule::Tolerance { max_abs_error } => {
            return build_report(
                GateVerdict::Ineligible {
                    why: Ineligibility::UnsupportedComparisonRule {
                        rule: "tolerance".to_string(),
                        detail: format!(
                            "ComparisonRule::Tolerance (max_abs_error={max_abs_error}) is not implemented in BD-013; refusing fail-closed"
                        ),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                verified_ind,
                is_synthetic,
            );
        }
        ComparisonRule::SealedAttestation { required_sealer } => {
            return build_report(
                GateVerdict::Ineligible {
                    why: Ineligibility::UnsupportedComparisonRule {
                        rule: "sealed_attestation".to_string(),
                        detail: format!(
                            "ComparisonRule::SealedAttestation (required_sealer={required_sealer}) is not implemented in BD-013; refusing fail-closed"
                        ),
                    },
                },
                scope_label,
                EvidenceSupportLevel::None,
                verified_ind,
                is_synthetic,
            );
        }
    };

    // 9a. The step log must describe the run whose outputs this bundle carries (B2): any output
    //     a step logged under a declared output name must have the declared (and now
    //     rerun-matched) digest.
    if let Err(step_fail) = verify_step_outputs_match_bundle(&bundle.steps, &bundle.outputs) {
        let first_failure = step_fail.first_failure_step.clone();
        return build_report(
            GateVerdict::Fail {
                first_failure,
                reason: VerifyFailure::StepCoverage { failure: step_fail },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 9b. The witness must attest THIS bundle's content (B2): pins, inputs, steps, outputs,
    //     producer, independence, runner, manifest, declared support and argv. A witness and
    //     step log lifted from another bundle (whose run and rerun both check out) fail here.
    //     It is the last integrity check, after the more specific step-log and rerun checks,
    //     and it precedes both `Pending` and `Pass`, so `Fail` still wins over `Pending` (M1).
    if let Err(reason) = check_witness_content_binding(&bundle.witness_payload, bundle) {
        return build_report(
            GateVerdict::Fail {
                first_failure: "<coverage_witness>".to_string(),
                reason,
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 9c. Every integrity check passed: an authentic witnessed shortfall now yields `Pending`
    //     (exit 4), never `Pass` (INV-VERIFY-2).
    if let WitnessCheckOutcome::PendingShortfall(missing) = witness_outcome {
        return build_report(
            GateVerdict::Pending { missing },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        );
    }

    // 10. Mint sealed independent Pass verdict with deterministic ReceiptRef and capped support ceiling.
    let receipt_ref =
        match compute_receipt_ref(trust_root, bundle, &verifier_principal, &rerun_outputs) {
            Ok(r) => r,
            Err(reason) => {
                return build_report(
                    GateVerdict::Fail {
                        first_failure: "<receipt>".to_string(),
                        reason,
                    },
                    scope_label,
                    EvidenceSupportLevel::None,
                    verified_ind,
                    is_synthetic,
                );
            }
        };
    let scope_ceiling = match scope_label {
        VerificationScopeLabel::LocalInScope => EvidenceSupportLevel::LocalDeterministicControl,
        VerificationScopeLabel::ExternalTrusted => stage.max_support_level,
    };
    let granted_support = bundle
        .declared_support
        .min(stage.max_support_level)
        .min(scope_ceiling);

    let sealed_pass =
        VerifiedPassProof::mint_verified_pass(stage.operating_characteristic.clone(), receipt_ref);
    // B1: bind the proof to this report's exact fields; `build_verdict_envelope` re-checks it.
    match build_report(
        GateVerdict::Pass(sealed_pass),
        scope_label,
        granted_support,
        verified_ind,
        is_synthetic,
    )
    .seal_pass_binding()
    {
        Ok(report) => report,
        Err(e) => build_report(
            GateVerdict::Fail {
                first_failure: "<receipt>".to_string(),
                reason: VerifyFailure::WitnessInvalid {
                    detail: format!("failed binding Pass proof to its report: {e}"),
                },
            },
            scope_label,
            EvidenceSupportLevel::None,
            verified_ind,
            is_synthetic,
        ),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FileIdentity {
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    len: u64,
    modified: Option<SystemTime>,
}

fn capture_file_identity(meta: &fs::Metadata) -> FileIdentity {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        FileIdentity {
            dev: meta.dev(),
            ino: meta.ino(),
            len: meta.len(),
            modified: meta.modified().ok(),
        }
    }
    #[cfg(not(unix))]
    {
        FileIdentity {
            len: meta.len(),
            modified: meta.modified().ok(),
        }
    }
}

fn execute_registered_rerun(
    stage: &StageRegistration,
    bundle: &VerifyBundle,
    budget: DecodeBudget,
    timeout: Duration,
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    match &stage.registered_entrypoint {
        RegisteredEntryPoint::BuiltinToyGateV1 => rerun_toy_gate_v1(&bundle.inputs, &bundle.argv),
        RegisteredEntryPoint::BuiltinGateAcct01V1 => {
            rerun_gate_acct_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateBlast01V1 => {
            rerun_gate_blast_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateCap01V1 => {
            rerun_gate_cap_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateDep01V1 => {
            rerun_gate_dep_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateDisp01V1 => {
            rerun_gate_disp_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateHaul01V1 => {
            rerun_gate_haul_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateLogi01V1 => {
            rerun_gate_logi_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateLogi02V1 => {
            rerun_gate_logi_02_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateMkt02V1 => {
            rerun_gate_mkt_02_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGatePlant01V1 => {
            rerun_gate_plant_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateQual01V1 => {
            rerun_gate_qual_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateTally01V1 => {
            rerun_gate_tally_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateTwin01V1 => {
            rerun_gate_twin_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinIntNum001V1 => {
            rerun_int_num_001_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateWall01V1 => {
            rerun_gate_wall_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateGym03M0V1 => {
            rerun_gate_gym_03_m0_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateVerify03M0V1 => {
            rerun_gate_verify_03_m0_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateMatdb01V1 => {
            rerun_gate_matdb_01_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateFa01M0V1 => {
            rerun_gate_fa_01_m0_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateVerify04M0V1 => {
            rerun_gate_verify_04_m0_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::BuiltinGateGeo04M0V1 => {
            rerun_gate_geo_04_m0_v1(&bundle.inputs, &bundle.argv)
        }
        RegisteredEntryPoint::ExternalBinary {
            executable_path,
            binary_digest,
        } => execute_external_binary(
            executable_path,
            binary_digest,
            &bundle.argv,
            budget,
            timeout,
        ),
    }
}

fn execute_external_binary(
    executable_path: &str,
    binary_digest: &WireDigest,
    argv: &[String],
    budget: DecodeBudget,
    timeout: Duration,
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let path = Path::new(executable_path);
    let sym_meta = fs::symlink_metadata(path).map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("cannot stat registered binary `{executable_path}`: {e}"),
    })?;
    if !sym_meta.file_type().is_file() {
        return Err(VerifyFailure::UnregisteredRunner {
            detail: format!(
                "registered binary `{executable_path}` must be a regular non-symlink file"
            ),
        });
    }

    // Single open handle held across digest verification and child execution to detect any path swap.
    let mut file = File::open(path).map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("cannot open registered binary `{executable_path}`: {e}"),
    })?;
    let open_meta = file
        .metadata()
        .map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("cannot inspect opened binary `{executable_path}`: {e}"),
        })?;
    if !open_meta.is_file() {
        return Err(VerifyFailure::UnregisteredRunner {
            detail: format!("opened binary `{executable_path}` is not a regular file"),
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = open_meta.permissions().mode();
        if (mode & 0o022) != 0 {
            return Err(VerifyFailure::UnregisteredRunner {
                detail: format!(
                    "registered binary `{executable_path}` is group- or world-writable (mode {:04o})",
                    mode & 0o7777
                ),
            });
        }
    }
    if open_meta.len() > MAX_EXTERNAL_BINARY_BYTES {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "registered binary `{executable_path}` size {} exceeds 64 MiB limit",
                open_meta.len()
            ),
        });
    }
    let pre_identity = capture_file_identity(&open_meta);
    if capture_file_identity(&sym_meta) != pre_identity {
        return Err(VerifyFailure::UnregisteredRunner {
            detail: format!("registered binary `{executable_path}` changed between stat and open"),
        });
    }

    // Stream-hash bounded binary bytes directly from the held File handle.
    let mut hasher = blake3::Hasher::new();
    let mut total_read = 0u64;
    let mut buf = [0u8; 16 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| VerifyFailure::RerunExecutionFailed {
                detail: format!("failed reading registered binary `{executable_path}`: {e}"),
            })?;
        if n == 0 {
            break;
        }
        total_read = total_read.saturating_add(n as u64);
        if total_read > MAX_EXTERNAL_BINARY_BYTES {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!(
                    "registered binary `{executable_path}` exceeded 64 MiB while hashing"
                ),
            });
        }
        hasher.update(&buf[..n]);
    }
    let actual_bin_digest = WireDigest::parse_hex(&hasher.finalize().to_hex()).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;
    if &actual_bin_digest != binary_digest {
        return Err(VerifyFailure::UnregisteredRunner {
            detail: format!(
                "binary digest {actual_bin_digest} differs from trust root {binary_digest}"
            ),
        });
    }

    // Offline isolation (ADR-SURF-14): clear environment, null stdin/stderr, bounded stdout + timeout.
    let mut child = Command::new(path)
        .env_clear()
        .args(argv)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed spawning `{executable_path}`: {e}"),
        })?;

    let max_stdout = budget.max_encoded_bytes;
    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| VerifyFailure::RerunExecutionFailed {
            detail: "failed capturing stdout pipe of registered binary".to_string(),
        })?;
    let reader = thread::spawn(move || -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        stdout_pipe
            .take((max_stdout as u64).saturating_add(1))
            .read_to_end(&mut out)?;
        Ok(out)
    });

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    // Detach reader thread rather than blocking if a grandchild kept stdout open.
                    drop(reader);
                    return Err(VerifyFailure::RerunExecutionFailed {
                        detail: format!(
                            "registered entry point `{executable_path}` exceeded timeout ({}ms)",
                            timeout.as_millis()
                        ),
                    });
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                drop(reader);
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: format!("failed waiting for `{executable_path}`: {e}"),
                });
            }
        }
    };

    // Confirm path inode/length/mtime did not swap while our File handle was held across exec.
    let post_meta = fs::symlink_metadata(path).map_err(|e| VerifyFailure::UnregisteredRunner {
        detail: format!("registered binary `{executable_path}` disappeared during rerun: {e}"),
    })?;
    drop(file);
    if !post_meta.file_type().is_file() || capture_file_identity(&post_meta) != pre_identity {
        return Err(VerifyFailure::UnregisteredRunner {
            detail: format!(
                "registered binary `{executable_path}` changed identity during execution"
            ),
        });
    }

    // A background process that inherited stdout can hold the pipe open after the child exits;
    // bound the reader by the same deadline rather than joining it unconditionally (which would
    // block until that process exits).
    while !reader.is_finished() {
        if Instant::now() >= deadline {
            drop(reader);
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!(
                    "stdout of registered entry point `{executable_path}` stayed open past the timeout ({}ms) after it exited",
                    timeout.as_millis()
                ),
            });
        }
        thread::sleep(Duration::from_millis(10));
    }
    let stdout_bytes = reader
        .join()
        .map_err(|_| VerifyFailure::RerunExecutionFailed {
            detail: "stdout reader thread panicked".to_string(),
        })?
        .map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed reading stdout of `{executable_path}`: {e}"),
        })?;

    if stdout_bytes.len() > max_stdout {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "stdout from registered entry point `{executable_path}` exceeded decode budget ({max_stdout} bytes)"
            ),
        });
    }
    if !status.success() {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("registered entry point `{executable_path}` exited with {status}"),
        });
    }

    let (outputs, _): (Vec<OutputDigest>, Vec<u8>) = from_strict_json(&stdout_bytes, budget)
        .map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("invalid output digest JSON from rerun: {e}"),
        })?;
    Ok(outputs)
}

fn compute_receipt_ref(
    trust_root: &TrustRoot,
    bundle: &VerifyBundle,
    verifier_principal: &PrincipalId,
    rerun_outputs: &[OutputDigest],
) -> Result<ReceiptRef, VerifyFailure> {
    #[derive(Serialize)]
    struct ReceiptPreimage<'a> {
        bundle_id: &'a str,
        registered_stage: &'a str,
        rerun_outputs: &'a [OutputDigest],
        trust_root_id: &'a str,
        verifier_principal: &'a str,
    }
    let pre = ReceiptPreimage {
        bundle_id: bundle.bundle_id.as_str(),
        registered_stage: bundle.registered_stage.as_str(),
        rerun_outputs,
        trust_root_id: &trust_root.trust_root_id,
        verifier_principal: verifier_principal.as_str(),
    };
    let jcs = to_jcs_bytes(&pre, VERIFY_BUDGET).map_err(|e| VerifyFailure::WitnessInvalid {
        detail: format!("failed canonicalizing receipt preimage: {e}"),
    })?;
    let digest = blake3_wire_digest(&jcs);
    Ok(ReceiptRef(format!("rcpt:verify:{}", digest.as_str())))
}
