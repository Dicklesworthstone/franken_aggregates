//! Comparison rules, ADR-VERIFY-06 independence claim validation, and BD-015 pin-build
//! conformance (`oracles`, §40.3, §40.5, §41.2).

#[path = "pin_build.rs"]
pub mod pin_build;

use fquarry_wire::WireDigest;
use fquarry_wire::exact::ExactRatio;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{IndependenceClaim, ObservationRef, OracleRef, PrincipalId};
use crate::gates::verdict::Ineligibility;

/// Registered output comparison rule bound by the verifier trust root (§41.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ComparisonRule {
    /// Portable-exact outputs compared byte-identically via BLAKE3-256 digest.
    ExactDigest,
    /// Numeric outputs compared within a registered exact rational tolerance.
    Tolerance { max_abs_error: ExactRatio },
    /// Sealed results compared via an authorized sealer attestation digest.
    SealedAttestation { required_sealer: PrincipalId },
}

/// Verified independence properties backed by concrete evidence in a bundle (ADR-VERIFY-06).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedIndependence {
    pub custody: bool,
    pub recomputation: bool,
    pub implementation: bool,
    pub empirical_measurement: bool,
}

/// Validate a bundle's declared `IndependenceClaim`s against INV-VERIFY-6 and ADR-VERIFY-06:
/// - `Custody` supplies independent custody ONLY (requires `principal != verifier` and non-empty
///   `storage`); a UID/principal difference never implies `implementation` or `empirical_measurement`.
/// - `Recomputation` requires a valid pinned-inputs digest matching the bundle's recomputation inputs.
/// - `Implementation` requires a non-empty `oracle` reference derived without producer code, a
///   non-placeholder `derivation` digest, AND membership in the trust-root-registered
///   `allowed_oracles` list; unregistered or missing oracles yield `Ineligibility`.
/// - `EmpiricalMeasurement` requires a non-empty external `observation` reference not produced by
///   the system under test AND membership in the trust-root-registered `allowed_observations` list;
///   unregistered or missing observations yield `Ineligibility`.
pub fn validate_independence_claims(
    claims: &[IndependenceClaim],
    verifier_principal: &PrincipalId,
    pinned_inputs_digest: &WireDigest,
    allowed_oracles: &[OracleRef],
    allowed_observations: &[ObservationRef],
) -> Result<VerifiedIndependence, Ineligibility> {
    if claims.is_empty() {
        return Err(Ineligibility::MissingIndependenceEvidence {
            claim_kind: "any".to_string(),
            detail: "bundle must declare at least one backed IndependenceClaim (ADR-VERIFY-06)"
                .to_string(),
        });
    }

    let mut verified = VerifiedIndependence::default();

    for claim in claims {
        match claim {
            IndependenceClaim::Custody { principal, storage } => {
                if principal.as_str().trim().is_empty() || storage.as_str().trim().is_empty() {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "Custody".to_string(),
                        detail: "Custody claim requires non-empty principal and storage ref"
                            .to_string(),
                    });
                }
                if principal == verifier_principal {
                    return Err(Ineligibility::SamePrincipal {
                        principal: principal.clone(),
                    });
                }
                // ADR-VERIFY-06: a different OS user / principal supplies custody ONLY.
                verified.custody = true;
            }
            IndependenceClaim::Recomputation { pinned_inputs } => {
                if pinned_inputs != pinned_inputs_digest {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "Recomputation".to_string(),
                        detail: format!(
                            "Recomputation pinned_inputs digest {} does not match bundle inputs digest {}",
                            pinned_inputs, pinned_inputs_digest
                        ),
                    });
                }
                verified.recomputation = true;
            }
            IndependenceClaim::Implementation { oracle, derivation } => {
                let oracle_trimmed = oracle.as_str().trim();
                if oracle_trimmed.is_empty()
                    || oracle_trimmed.starts_with("producer:")
                    || oracle_trimmed.eq_ignore_ascii_case("self")
                {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "Implementation".to_string(),
                        detail: "Implementation claim requires an independent oracle ref derived without producer code"
                            .to_string(),
                    });
                }
                if !allowed_oracles.contains(oracle) {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "Implementation".to_string(),
                        detail: format!(
                            "Implementation oracle `{}` is not registered in stage.allowed_oracles",
                            oracle.as_str()
                        ),
                    });
                }
                if derivation.as_str().bytes().all(|b| b == b'0') {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "Implementation".to_string(),
                        detail:
                            "Implementation claim derivation digest cannot be all-zero placeholder"
                                .to_string(),
                    });
                }
                verified.implementation = true;
            }
            IndependenceClaim::EmpiricalMeasurement { observation } => {
                let obs_trimmed = observation.as_str().trim();
                if obs_trimmed.is_empty()
                    || obs_trimmed.starts_with("sut:")
                    || obs_trimmed.starts_with("synthetic:")
                {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "EmpiricalMeasurement".to_string(),
                        detail: "EmpiricalMeasurement claim requires an external observation ref not produced by the SUT"
                            .to_string(),
                    });
                }
                if !allowed_observations.contains(observation) {
                    return Err(Ineligibility::MissingIndependenceEvidence {
                        claim_kind: "EmpiricalMeasurement".to_string(),
                        detail: format!(
                            "EmpiricalMeasurement observation `{}` is not registered in stage.allowed_observations",
                            observation.as_str()
                        ),
                    });
                }
                verified.empirical_measurement = true;
            }
        }
    }

    Ok(verified)
}

/// Check that a stage's required independence properties are satisfied by `verified`.
///
/// Explicitly enforces ADR-VERIFY-06: UID-only `Custody` satisfies custody requirements
/// only and NEVER satisfies required `implementation` or `empirical_measurement`.
pub fn check_required_independence(
    verified: VerifiedIndependence,
    require_custody: bool,
    require_recomputation: bool,
    require_implementation: bool,
    require_empirical_measurement: bool,
) -> Result<(), Ineligibility> {
    if require_custody && !verified.custody {
        return Err(Ineligibility::MissingIndependenceEvidence {
            claim_kind: "Custody".to_string(),
            detail: "stage requires independent Custody evidence".to_string(),
        });
    }
    if require_recomputation && !verified.recomputation {
        return Err(Ineligibility::MissingIndependenceEvidence {
            claim_kind: "Recomputation".to_string(),
            detail: "stage requires independent Recomputation evidence".to_string(),
        });
    }
    if require_implementation && !verified.implementation {
        return Err(Ineligibility::MissingIndependenceEvidence {
            claim_kind: "Implementation".to_string(),
            detail: "stage requires independent Implementation evidence (UID-only custody does not suffice)"
                .to_string(),
        });
    }
    if require_empirical_measurement && !verified.empirical_measurement {
        return Err(Ineligibility::MissingIndependenceEvidence {
            claim_kind: "EmpiricalMeasurement".to_string(),
            detail: "stage requires independent EmpiricalMeasurement evidence (UID-only custody does not suffice)"
                .to_string(),
        });
    }
    Ok(())
}

/// Compare two exact output digests under `ComparisonRule::ExactDigest`.
pub fn compare_exact_digest(expected: &WireDigest, actual: &WireDigest) -> bool {
    expected == actual
}
