//! Verifier-owned trust root and per-stage registrations (`gates::trust_root`, ADR-VERIFY-01, OPEN-SURF-13).
//!
//! The trust root lives outside the producer's write scope: the file and its parent directory
//! must be owned by the verifier user and must not be group- or world-writable (exit 7). For each registered gate stage, it binds scope, expected step roster,
//! terminal position, comparison rule, runner digest, allowed typed arguments, allowed oracles
//! and observations, registered entry point, trusted producer keys, trusted witness keys, and
//! independently derived expected output digests.
//!
//! External provenance (`ExternalProvenanceRef`) NEVER elevates scope to `"external trusted"`
//! on unauthenticated JSON metadata alone; elevation requires a valid Ed25519 `verify_strict`
//! signature over the entire trust root verified against an out-of-band authority key.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::canonical::{DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    BundleSignature, GateId, ObservationRef, OracleRef, OutputDigest, PrincipalId, RunnerKind,
    VERIFY_BUDGET, decode_fixed_hex,
};
use crate::gates::steplog_verify::{ExpectedStep, VerifierStepRoster};
use crate::gates::verdict::{
    EvidenceSupportLevel, OperatingCharacteristic, VerificationScopeLabel,
};
use crate::known_answers::blake3_wire_digest;
use crate::oracles::ComparisonRule;
use crate::scores::DeterminismClass;

/// Canonical schema identifier for a verifier-owned `TrustRoot`.
pub const TRUST_ROOT_SCHEMA_V1: &str = "fquarry.trust_root.v1";

/// Protocol domain tag for external-authority signatures over a `TrustRoot` (§12.4, OPEN-SURF-13).
pub const TRUST_ROOT_SIGN_DOMAIN_TAG: &str = "fquarry.verify.trust_root.sig.v1";

/// Registered signing purpose bound into `SignedJsonPayload` for external trust-root authentication.
pub const TRUST_ROOT_SIGN_PURPOSE: &str = "trust_root_external_provenance_v1";

/// External provenance attestation for a trust root (OPEN-SURF-13).
///
/// Even when present, `VerificationScopeLabel::ExternalTrusted` is ONLY granted when
/// `root_signature` is cryptographically verified via `Ed25519::verify_strict` against an
/// out-of-band pinned authority key supplied outside this JSON file; otherwise every
/// verdict emitted under this root stays `"local in scope"`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalProvenanceRef {
    pub authority: String,
    pub key_ceremony_digest: WireDigest,
    pub issued_at_utc: String,
    /// Optional detached Ed25519 signature over `TrustRoot::signing_preimage()`, verified against
    /// an out-of-band authority verifying key.
    #[serde(default)]
    pub root_signature: Option<BundleSignature>,
}

/// Trusted Ed25519 public key bound to an authenticated principal inside `TrustRoot`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustedPrincipalKey {
    pub principal: PrincipalId,
    pub key_id: String,
    pub algorithm: String,
    pub public_key_hex: String,
}

impl TrustedPrincipalKey {
    /// Parse the Ed25519 verifying key strictly (64 lowercase hex chars = 32 bytes).
    pub fn verifying_key(&self) -> Result<VerifyingKey, String> {
        if self.algorithm != "ed25519" {
            return Err(format!(
                "unsupported principal key algorithm `{}`; expected `ed25519`",
                self.algorithm
            ));
        }
        let bytes = decode_fixed_hex::<32>(&self.public_key_hex)?;
        VerifyingKey::from_bytes(&bytes).map_err(|e| format!("invalid Ed25519 public key: {e}"))
    }
}

/// Allowed typed argument specification bound by a `StageRegistration` (ADR-VERIFY-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypedArgRule {
    pub flag: String,
    pub allowed_values: Vec<String>,
}

/// Registered rerun entry point permitted for a stage (ADR-VERIFY-01).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RegisteredEntryPoint {
    /// Built-in deterministic read-only BD-013 toy gate (`toy-gate-v1`).
    BuiltinToyGateV1,
    /// Built-in deterministic read-only BD-021.01 M0 finance battery (`GATE-ACCT-01`, 16/16 + controls).
    BuiltinGateAcct01V1,
    /// Built-in deterministic read-only BD-021.04 M0 blast battery (`GATE-BLAST-01`, PPV/Ds boundaries, KA-AGG-16 controls, extraction closure + mutated controls).
    BuiltinGateBlast01V1,
    /// Built-in deterministic read-only BD-021.02 M0 capital DCF battery (`GATE-CAP-01`, E020 + controls).
    BuiltinGateCap01V1,
    /// Built-in deterministic read-only BD-021.03 M0 deposit battery (`GATE-DEP-01`, DEP-01..06 + 13 negative controls).
    BuiltinGateDep01V1,
    /// Built-in deterministic read-only BD-021.10 M0 dispatch battery (`GATE-DISP-01`, KA-AGG-10/12/13 + 6 mutated controls).
    BuiltinGateDisp01V1,
    /// Built-in deterministic read-only BD-021.09 M0 haul battery (`GATE-HAUL-01`, 24/24 + mutated controls).
    BuiltinGateHaul01V1,
    /// Built-in deterministic read-only BD-021.12 M0 logistics battery (`GATE-LOGI-01`, KA-AGG-06/08/38 + controls).
    BuiltinGateLogi01V1,
    /// Built-in deterministic read-only BD-021.13 M0 integer logistics oracle battery (`GATE-LOGI-02`, F01..F12 + rounding adversary & mutated controls).
    BuiltinGateLogi02V1,
    /// Built-in deterministic read-only BD-021.11 M0 delivered-cost & price-volume battery (`GATE-MKT-02`, KA-AGG-01/03 + expiry/slot/cycle/B5-swap/step-unit controls).
    BuiltinGateMkt02V1,
    /// Built-in deterministic read-only BD-021.05 M0 plant oracle battery (`GATE-PLANT-01`, LP A..E, KA-AGG-02/04/05/14, refuters, conservation, E273 slate + 11 negative controls).
    BuiltinGatePlant01V1,
    /// Built-in deterministic read-only BD-021.07 M0 item-1 quality battery (`GATE-QUAL-01`, synthetic KA-AGG-15, blend/basis controls, SG/D4791/false-friends + 6 mutated controls; Item 2 real-bytes DOT fixtures deferred pending BD-018/BD-019).
    BuiltinGateQual01V1,
    /// Built-in deterministic read-only BD-021.06 M0 Tally battery (`GATE-TALLY-01`, TALLY-01..13, boundary `chi_bar^2` seeded MC + 20 negative/foil controls).
    BuiltinGateTally01V1,
    /// Built-in deterministic read-only BD-021.14 M0 twin battery (`GATE-TWIN-01`, TWIN-B01..B12, TWIN-A1..A3, TWIN-P1..P5 + mutated controls).
    BuiltinGateTwin01V1,
    /// Built-in deterministic read-only BD-021.15 M0 verifier-side numeric-integrity battery (`INT-NUM-001`, Parts Z/T/S/R/C/Q 53 fixtures + Part P serial-reference disposition + 7 mutated/refusal controls; `fquarry-oracles`/Part H/Part L deferred pending owner approval).
    BuiltinIntNum001V1,
    /// Built-in deterministic read-only BD-022 M0 competition-wall adversarial battery (`GATE-WALL-01`, W01..W16 + P1..P4 + C1..C4).
    BuiltinGateWall01V1,
    /// Built-in deterministic read-only BD-023 M0 PX regression harness (`GATE-GYM-03`, PX-AGG-01..20 + PX-AGG-21 diagnostic + mutated controls).
    BuiltinGateGym03M0V1,
    /// Built-in deterministic read-only BD-015 M0 pin-build conformance harness (`GATE-VERIFY-03`, pinned FA/FrankenSim positive + unpinned working-tree FA negative).
    BuiltinGateVerify03M0V1,
    /// Built-in deterministic read-only BD-021.08 M0 matdb dual-pack battery (`GATE-MATDB-01`, MATDB-01/02 + N1..N5 + I1 + mutated controls).
    BuiltinGateMatdb01V1,
    /// Built-in deterministic read-only BD-016 M0 FA pin battery (`GATE-FA-01`, KAT-AGG-16 + TRUNK negative + KAT-AGG-19 local half + native Ineligible).
    BuiltinGateFa01M0V1,
    /// Built-in deterministic read-only BD-057 M0 PlanEvidenceBundle clean-host reproduction (`GATE-VERIFY-04`, all 15 BD-021 M0 batteries + BD-016 + 3 mutated controls).
    BuiltinGateVerify04M0V1,
    /// Built-in deterministic read-only BD-052 M0 bounded geo oracle case (`GATE-GEO-04`, 1/1 positive P1 + 4/4 artifact negatives N1..N4).
    BuiltinGateGeo04M0V1,
    /// External read-only executable pinned by path and exact BLAKE3-256 binary digest.
    ExternalBinary {
        executable_path: String,
        binary_digest: WireDigest,
    },
}

/// Verifier-owned registration for a single gate stage, looked up by `registered_stage` digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRegistration {
    pub registered_stage: WireDigest,
    pub gate: GateId,
    pub scope: String,
    pub determinism_class: DeterminismClass,
    pub operating_characteristic: OperatingCharacteristic,
    pub expected_roster: VerifierStepRoster,
    pub expected_steps: Vec<ExpectedStep>,
    pub terminal_position: ExactU128,
    pub comparison_rule: ComparisonRule,
    pub runner_digest: WireDigest,
    pub allowed_runner_kinds: Vec<RunnerKind>,
    pub allowed_runner_hosts: Vec<String>,
    pub allowed_args: Vec<TypedArgRule>,
    #[serde(default)]
    pub allowed_oracles: Vec<OracleRef>,
    #[serde(default)]
    pub allowed_observations: Vec<ObservationRef>,
    pub registered_entrypoint: RegisteredEntryPoint,
    pub expected_outputs: Vec<OutputDigest>,
    pub require_custody: bool,
    pub require_recomputation: bool,
    pub require_implementation: bool,
    pub require_empirical_measurement: bool,
    pub max_support_level: EvidenceSupportLevel,
}

impl StageRegistration {
    /// Compute canonical stage definition digest excluding `registered_stage` itself.
    pub fn compute_stage_digest(&self) -> Result<WireDigest, String> {
        #[derive(Serialize)]
        struct StageBody<'a> {
            allowed_args: &'a [TypedArgRule],
            allowed_observations: &'a [ObservationRef],
            allowed_oracles: &'a [OracleRef],
            allowed_runner_hosts: &'a [String],
            allowed_runner_kinds: &'a [RunnerKind],
            comparison_rule: &'a ComparisonRule,
            determinism_class: DeterminismClass,
            expected_outputs: &'a [OutputDigest],
            expected_roster: &'a VerifierStepRoster,
            expected_steps: &'a [ExpectedStep],
            gate: &'a GateId,
            max_support_level: EvidenceSupportLevel,
            operating_characteristic: &'a OperatingCharacteristic,
            registered_entrypoint: &'a RegisteredEntryPoint,
            require_custody: bool,
            require_empirical_measurement: bool,
            require_implementation: bool,
            require_recomputation: bool,
            runner_digest: &'a WireDigest,
            scope: &'a str,
            terminal_position: ExactU128,
        }
        let body = StageBody {
            allowed_args: &self.allowed_args,
            allowed_observations: &self.allowed_observations,
            allowed_oracles: &self.allowed_oracles,
            allowed_runner_hosts: &self.allowed_runner_hosts,
            allowed_runner_kinds: &self.allowed_runner_kinds,
            comparison_rule: &self.comparison_rule,
            determinism_class: self.determinism_class,
            expected_outputs: &self.expected_outputs,
            expected_roster: &self.expected_roster,
            expected_steps: &self.expected_steps,
            gate: &self.gate,
            max_support_level: self.max_support_level,
            operating_characteristic: &self.operating_characteristic,
            registered_entrypoint: &self.registered_entrypoint,
            require_custody: self.require_custody,
            require_empirical_measurement: self.require_empirical_measurement,
            require_implementation: self.require_implementation,
            require_recomputation: self.require_recomputation,
            runner_digest: &self.runner_digest,
            scope: &self.scope,
            terminal_position: self.terminal_position,
        };
        let jcs = to_jcs_bytes(&body, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Validate that `argv` consists strictly of registered `(flag, value)` pairs allowed by `allowed_args`,
    /// with no unknown flags, no duplicate flags, and no values outside each flag's typed allowlist.
    pub fn validate_argv(&self, argv: &[String]) -> Result<(), String> {
        let (pairs, remainder) = argv.as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(format!(
                "argv must consist of `--flag value` pairs, got {} tokens",
                argv.len()
            ));
        }
        let mut seen_flags = Vec::new();
        for [flag, val] in pairs {
            if seen_flags.contains(flag) {
                return Err(format!("duplicate argument flag `{flag}`"));
            }
            let Some(rule) = self.allowed_args.iter().find(|r| &r.flag == flag) else {
                return Err(format!(
                    "argument flag `{flag}` is not registered in trust root"
                ));
            };
            if !rule.allowed_values.iter().any(|allowed| allowed == val) {
                return Err(format!(
                    "argument `{flag} {val}` is outside allowed typed values {:?}",
                    rule.allowed_values
                ));
            }
            seen_flags.push(flag.clone());
        }
        Ok(())
    }
}

/// Verifier-owned trust root binding trusted principal keys, witness keys, and registered stages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustRoot {
    pub schema: String,
    pub trust_root_id: String,
    pub verifier_principal: PrincipalId,
    pub external_provenance: Option<ExternalProvenanceRef>,
    pub trusted_principals: Vec<TrustedPrincipalKey>,
    /// Independent coverage-witness verifying keys (must not share key bytes with producer keys).
    #[serde(default)]
    pub trusted_witness_keys: Vec<TrustedPrincipalKey>,
    pub stages: Vec<StageRegistration>,
}

/// Canonical unsigned payload of `TrustRoot` covered by `ExternalProvenanceRef.root_signature`.
#[derive(Serialize)]
struct TrustRootSignBody<'a> {
    external_authority: &'a str,
    external_issued_at_utc: &'a str,
    external_key_ceremony_digest: &'a WireDigest,
    schema: &'a str,
    stages: &'a [StageRegistration],
    trust_root_id: &'a str,
    trusted_principals: &'a [TrustedPrincipalKey],
    trusted_witness_keys: &'a [TrustedPrincipalKey],
    verifier_principal: &'a PrincipalId,
}

impl TrustRoot {
    /// Build the protocol-domain-tagged signing preimage binding all trust-root fields
    /// (excluding `external_provenance.root_signature`) for external authority verification.
    pub fn external_provenance_signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        let Some(ref ext) = self.external_provenance else {
            return Err(WireError::new(
                fquarry_wire::WireErrorKind::InvalidPayloadHeader,
                "external_provenance is absent; no external authority preimage exists",
            ));
        };
        let body = TrustRootSignBody {
            external_authority: &ext.authority,
            external_issued_at_utc: &ext.issued_at_utc,
            external_key_ceremony_digest: &ext.key_ceremony_digest,
            schema: &self.schema,
            stages: &self.stages,
            trust_root_id: &self.trust_root_id,
            trusted_principals: &self.trusted_principals,
            trusted_witness_keys: &self.trusted_witness_keys,
            verifier_principal: &self.verifier_principal,
        };
        let payload = SignedJsonPayload::new(TRUST_ROOT_SCHEMA_V1, TRUST_ROOT_SIGN_PURPOSE, body)?;
        payload.signing_preimage(TRUST_ROOT_SIGN_DOMAIN_TAG, VERIFY_BUDGET)
    }

    /// Resolve the honest `VerificationScopeLabel` for this trust root (OPEN-SURF-13):
    /// - If `authority_key` is `None`: ALWAYS returns `Ok(VerificationScopeLabel::LocalInScope)`
    ///   (unauthenticated `external_provenance` JSON metadata never elevates scope).
    /// - If `authority_key` is `Some(vk)` and equals a registered producer or witness key: `Err`
    ///   (self-attestation, M3).
    /// - If `authority_key` is `Some(vk)`: requires `external_provenance.root_signature` to verify
    ///   strictly (`VerifyingKey::verify_strict`) over `external_provenance_signing_preimage()`,
    ///   returning `Ok(ExternalTrusted)` only on valid signature and `Err` on missing/invalid sig.
    pub fn resolve_scope_label(
        &self,
        authority_key: Option<&VerifyingKey>,
    ) -> Result<VerificationScopeLabel, String> {
        let Some(vk) = authority_key else {
            return Ok(VerificationScopeLabel::LocalInScope);
        };
        // M3: an authority key that is also a registered producer or witness key lets that
        // principal sign its own trust root, so "external trusted" would be self-attested.
        if let Some(k) = self
            .trusted_principals
            .iter()
            .chain(&self.trusted_witness_keys)
            .find(|k| k.verifying_key().is_ok_and(|pk| pk == *vk))
        {
            return Err(format!(
                "pinned authority key equals registered key `{}` of principal `{}`; the external \
                 authority must hold a key no producer or witness holds",
                k.key_id, k.principal
            ));
        }
        let Some(ref ext) = self.external_provenance else {
            return Err(
                "pinned authority key was provided, but trust_root.external_provenance is absent"
                    .to_string(),
            );
        };
        let Some(ref sig) = ext.root_signature else {
            return Err(
                "pinned authority key was provided, but external_provenance.root_signature is absent"
                    .to_string(),
            );
        };
        if sig.algorithm != "ed25519" {
            return Err(format!(
                "unsupported trust root signature algorithm `{}`; expected `ed25519`",
                sig.algorithm
            ));
        }
        let sig_bytes = decode_fixed_hex::<64>(&sig.signature_hex)?;
        let signature = Signature::from_bytes(&sig_bytes);
        let preimage = self
            .external_provenance_signing_preimage()
            .map_err(|e| e.to_string())?;
        vk.verify_strict(&preimage, &signature).map_err(|e| {
            format!("trust root external authority Ed25519 verify_strict failed: {e}")
        })?;
        Ok(VerificationScopeLabel::ExternalTrusted)
    }

    /// Look up a registered stage by its `registered_stage` digest.
    pub fn lookup_stage(&self, stage_digest: &WireDigest) -> Option<&StageRegistration> {
        self.stages
            .iter()
            .find(|s| &s.registered_stage == stage_digest)
    }

    /// Look up a trusted producer principal's Ed25519 key by principal id and key id.
    pub fn lookup_principal_key(
        &self,
        principal: &PrincipalId,
        key_id: &str,
    ) -> Option<&TrustedPrincipalKey> {
        self.trusted_principals
            .iter()
            .find(|k| &k.principal == principal && k.key_id == key_id)
    }

    /// Look up a trusted coverage-witness principal's Ed25519 key by principal id and key id.
    pub fn lookup_witness_key(
        &self,
        principal: &PrincipalId,
        key_id: &str,
    ) -> Option<&TrustedPrincipalKey> {
        self.trusted_witness_keys
            .iter()
            .find(|k| &k.principal == principal && k.key_id == key_id)
    }

    /// Encode this trust root to canonical RFC 8785 JCS UTF-8 bytes.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, String> {
        self.validate()?;
        to_jcs_bytes(self, budget).map_err(|e| e.to_string())
    }

    /// Validate structural and cryptographic key-isolation invariants on the trust root before use:
    /// - Valid schema, non-empty `trust_root_id`, non-empty `verifier_principal`.
    /// - If `external_provenance` is present: non-empty `authority`/`issued_at_utc` and non-zero
    ///   `key_ceremony_digest`.
    /// - Every Ed25519 public key in `trusted_principals` and `trusted_witness_keys` parses cleanly.
    /// - No duplicate `(principal, key_id)` within `trusted_principals` or `trusted_witness_keys`.
    /// - No shared 32-byte Ed25519 public key across any two registered key entries (prevents
    ///   key aliasing between producer/verifier or producer/witness principals).
    /// - No duplicate `registered_stage` digests across `stages`.
    /// - Each stage has non-empty unique `expected_outputs`, matching `expected_steps`/`expected_roster`,
    ///   and exact self-consistent `registered_stage` digest.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != TRUST_ROOT_SCHEMA_V1 {
            return Err(format!(
                "unsupported trust root schema `{}`; expected `{TRUST_ROOT_SCHEMA_V1}`",
                self.schema
            ));
        }
        if self.trust_root_id.trim().is_empty() {
            return Err("trust_root_id must be non-empty".to_string());
        }
        if self.verifier_principal.as_str().trim().is_empty() {
            return Err("verifier_principal must be non-empty".to_string());
        }
        if let Some(ext) = &self.external_provenance {
            if ext.authority.trim().is_empty() || ext.issued_at_utc.trim().is_empty() {
                return Err(
                    "external_provenance requires non-empty authority and issued_at_utc"
                        .to_string(),
                );
            }
            if ext.key_ceremony_digest.as_str().bytes().all(|b| b == b'0') {
                return Err(
                    "external_provenance.key_ceremony_digest cannot be all-zero placeholder"
                        .to_string(),
                );
            }
        }

        let mut seen_principal_key_ids: BTreeSet<(&str, &str)> = BTreeSet::new();
        let mut seen_witness_key_ids: BTreeSet<(&str, &str)> = BTreeSet::new();
        let mut seen_key_bytes: BTreeSet<[u8; 32]> = BTreeSet::new();

        for key in &self.trusted_principals {
            if key.key_id.trim().is_empty() {
                return Err(format!(
                    "trusted principal `{}` has empty key_id",
                    key.principal
                ));
            }
            if !seen_principal_key_ids.insert((key.principal.as_str(), key.key_id.as_str())) {
                return Err(format!(
                    "duplicate trusted_principals entry for ({}, {})",
                    key.principal, key.key_id
                ));
            }
            let vk = key.verifying_key()?;
            if !seen_key_bytes.insert(vk.to_bytes()) {
                return Err(format!(
                    "duplicate Ed25519 public key bytes in trust root (principal `{}`, key_id `{}`)",
                    key.principal, key.key_id
                ));
            }
        }

        for key in &self.trusted_witness_keys {
            if key.key_id.trim().is_empty() {
                return Err(format!(
                    "trusted witness `{}` has empty key_id",
                    key.principal
                ));
            }
            if !seen_witness_key_ids.insert((key.principal.as_str(), key.key_id.as_str())) {
                return Err(format!(
                    "duplicate trusted_witness_keys entry for ({}, {})",
                    key.principal, key.key_id
                ));
            }
            let vk = key.verifying_key()?;
            if !seen_key_bytes.insert(vk.to_bytes()) {
                return Err(format!(
                    "duplicate Ed25519 public key bytes across trust root keys (witness `{}`, key_id `{}`)",
                    key.principal, key.key_id
                ));
            }
        }

        let mut seen_stages: BTreeSet<&str> = BTreeSet::new();
        for stage in &self.stages {
            if !seen_stages.insert(stage.registered_stage.as_str()) {
                return Err(format!(
                    "duplicate registered_stage `{}` in trust root",
                    stage.registered_stage
                ));
            }
            if stage.scope.trim().is_empty() {
                return Err(format!("stage {} scope must be non-empty", stage.gate));
            }
            if stage.expected_steps.is_empty() {
                return Err(format!(
                    "stage {} expected_steps must be non-empty",
                    stage.gate
                ));
            }
            if stage.expected_outputs.is_empty() {
                return Err(format!(
                    "stage {} expected_outputs must be non-empty",
                    stage.gate
                ));
            }
            let mut seen_outputs: BTreeSet<&str> = BTreeSet::new();
            for out in &stage.expected_outputs {
                if out.name.trim().is_empty() {
                    return Err(format!(
                        "stage {} expected_outputs contains empty output name",
                        stage.gate
                    ));
                }
                if !seen_outputs.insert(out.name.as_str()) {
                    return Err(format!(
                        "stage {} expected_outputs contains duplicate output name `{}`",
                        stage.gate, out.name
                    ));
                }
            }
            stage
                .expected_roster
                .validate()
                .map_err(|e| e.to_string())?;
            if stage.expected_steps.len() != stage.expected_roster.steps.len() {
                return Err(format!(
                    "stage {} expected_steps length ({}) != expected_roster length ({})",
                    stage.gate,
                    stage.expected_steps.len(),
                    stage.expected_roster.steps.len()
                ));
            }
            for (idx, (exp, decl)) in stage
                .expected_steps
                .iter()
                .zip(stage.expected_roster.steps.iter())
                .enumerate()
            {
                if exp.step != decl.step {
                    return Err(format!(
                        "stage {} step {idx} mismatch between expected_steps (`{}`) and expected_roster (`{}`)",
                        stage.gate, exp.step, decl.step
                    ));
                }
            }
            let computed = stage.compute_stage_digest()?;
            if computed != stage.registered_stage {
                return Err(format!(
                    "stage {} registered_stage digest {} does not match computed stage digest {}",
                    stage.gate, stage.registered_stage, computed
                ));
            }
        }
        Ok(())
    }
}

/// Typed trust-root load error distinguishing access denial (exit 7) from I/O (exit 5) and wire/digest errors (exit 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrustRootLoadError {
    /// Unreadable or custody-unsafe (group/world-writable) trust root (exit 7).
    PermissionDenied(String),
    /// Missing trust root or foundation I/O failure (exit 5).
    Io(String),
    /// Malformed, non-object, or schema/digest-invalid trust root (exit 8).
    Invalid(String),
}

/// Load and strictly validate a verifier-owned `TrustRoot` from disk under `budget`.
///
/// Custody checks (M2), all refused with `PermissionDenied` (exit 7, `FQUARRY-REF-301`):
/// - the path must not be a symlink (`lstat`); a directory or special file is instead
///   `Invalid` (exit 8);
/// - on Unix, its parent directory must be owned by the current (effective) verifier user and
///   must not be group- or world-writable (`mode & 0o022 == 0`), so no other user can replace
///   or relink the entry;
/// - the file is opened exactly once and every further check uses `fstat` on that same handle:
///   its `(dev, ino)` must equal the `lstat` result (no swap between check and open), it must be
///   owned by the current verifier user and must not be group- or world-writable; the bytes are
///   then read from that handle, never by re-opening the path.
///
/// Missing trust root or other I/O failures map to exit 5; schema/JSON/digest errors to exit 8.
/// Residual (documented, not checked): ancestors above the parent directory are not walked.
pub fn load_trust_root(path: &Path, budget: DecodeBudget) -> Result<TrustRoot, TrustRootLoadError> {
    load_trust_root_observed(path, budget, || {})
}

/// `load_trust_root` with `before_open` run after the path-based custody checks and immediately
/// before the single `open`. `load_trust_root` passes a no-op; the hook exists so tests can
/// replace the file inside exactly the window the `(dev, ino)` check guards.
pub(crate) fn load_trust_root_observed(
    path: &Path,
    budget: DecodeBudget,
    before_open: impl FnOnce(),
) -> Result<TrustRoot, TrustRootLoadError> {
    let link_meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "trust root `{}` is not readable by verifier: {e}",
                path.display()
            )));
        }
        Err(e) => {
            return Err(TrustRootLoadError::Io(format!(
                "cannot stat trust root `{}`: {e}",
                path.display()
            )));
        }
    };
    // A symlink lets whoever controls its target swap the root: a custody refusal (exit 7).
    if link_meta.file_type().is_symlink() {
        return Err(TrustRootLoadError::PermissionDenied(format!(
            "trust root `{}` is a symlink; refused for custody safety",
            path.display()
        )));
    }
    if !link_meta.file_type().is_file() {
        return Err(TrustRootLoadError::Invalid(format!(
            "trust root `{}` must be a regular file (not a directory or special file)",
            path.display()
        )));
    }
    #[cfg(unix)]
    let verifier_uid = current_effective_uid().map_err(|e| {
        TrustRootLoadError::PermissionDenied(format!(
            "cannot determine the verifier's effective uid to check trust-root custody: {e}"
        ))
    })?;
    #[cfg(unix)]
    check_parent_dir_custody(path, verifier_uid)?;

    before_open();
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "permission denied reading trust root `{}`: {e}",
                path.display()
            )));
        }
        Err(e) => {
            return Err(TrustRootLoadError::Io(format!(
                "failed opening trust root `{}`: {e}",
                path.display()
            )));
        }
    };
    let meta = file.metadata().map_err(|e| {
        TrustRootLoadError::Io(format!(
            "cannot fstat opened trust root `{}`: {e}",
            path.display()
        ))
    })?;
    if !meta.is_file() {
        return Err(TrustRootLoadError::Invalid(format!(
            "opened trust root `{}` is not a regular file",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (meta.dev(), meta.ino()) != (link_meta.dev(), link_meta.ino()) {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "trust root `{}` changed between lstat and open; refused for custody safety",
                path.display()
            )));
        }
        let mode = meta.mode();
        if (mode & 0o022) != 0 {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "trust root `{}` is group- or world-writable (mode {:04o}); refused for custody safety",
                path.display(),
                mode & 0o7777
            )));
        }
        if meta.uid() != verifier_uid {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "trust root `{}` is owned by uid {}, not by the verifier (uid {verifier_uid}); refused for custody safety",
                path.display(),
                meta.uid()
            )));
        }
    }
    let max = budget.max_encoded_bytes as u64;
    if meta.len() > max {
        return Err(TrustRootLoadError::Invalid(format!(
            "trust root `{}` size {} exceeds budget {}",
            path.display(),
            meta.len(),
            budget.max_encoded_bytes
        )));
    }
    let mut raw = Vec::new();
    if let Err(e) = (&mut file)
        .take(max.saturating_add(1))
        .read_to_end(&mut raw)
    {
        return Err(if e.kind() == io::ErrorKind::PermissionDenied {
            TrustRootLoadError::PermissionDenied(format!(
                "permission denied reading trust root `{}`: {e}",
                path.display()
            ))
        } else {
            TrustRootLoadError::Io(format!(
                "failed reading trust root `{}`: {e}",
                path.display()
            ))
        });
    }
    if raw.len() as u64 > max {
        return Err(TrustRootLoadError::Invalid(format!(
            "trust root `{}` grew beyond budget {} while reading",
            path.display(),
            budget.max_encoded_bytes
        )));
    }
    decode_trust_root_strict(&raw, budget)
}

/// Effective uid of this process, without `unsafe` or an extra dependency: the kernel stamps a
/// freshly created anonymous pipe with the creating process's effective (fs)uid (Linux
/// `get_pipe_inode`: `current_fsuid()`; XNU `pipe_stat`: `kauth_getuid()`), and `fstat` reports it.
#[cfg(unix)]
fn current_effective_uid() -> io::Result<u32> {
    use std::os::unix::fs::MetadataExt;
    let (reader, _writer) = io::pipe()?;
    let probe = File::from(std::os::fd::OwnedFd::from(reader));
    Ok(probe.metadata()?.uid())
}

/// Require the trust root's parent directory to be owned by the verifier and not group- or
/// world-writable (M2).
#[cfg(unix)]
fn check_parent_dir_custody(path: &Path, verifier_uid: u32) -> Result<(), TrustRootLoadError> {
    use std::os::unix::fs::MetadataExt;
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let meta = match fs::metadata(parent) {
        Ok(m) => m,
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            return Err(TrustRootLoadError::PermissionDenied(format!(
                "trust root directory `{}` is not accessible to the verifier: {e}",
                parent.display()
            )));
        }
        Err(e) => {
            return Err(TrustRootLoadError::Io(format!(
                "cannot stat trust root directory `{}`: {e}",
                parent.display()
            )));
        }
    };
    let mode = meta.mode();
    if (mode & 0o022) != 0 {
        return Err(TrustRootLoadError::PermissionDenied(format!(
            "trust root directory `{}` is group- or world-writable (mode {:04o}); refused for custody safety",
            parent.display(),
            mode & 0o7777
        )));
    }
    if meta.uid() != verifier_uid {
        return Err(TrustRootLoadError::PermissionDenied(format!(
            "trust root directory `{}` is owned by uid {}, not by the verifier (uid {verifier_uid}); refused for custody safety",
            parent.display(),
            meta.uid()
        )));
    }
    Ok(())
}

/// Strictly decode and validate a `TrustRoot` from UTF-8 JSON bytes under `budget`.
pub fn decode_trust_root_strict(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<TrustRoot, TrustRootLoadError> {
    let trimmed = raw
        .iter()
        .copied()
        .find(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'));
    if trimmed != Some(b'{') {
        return Err(TrustRootLoadError::Invalid(
            "trust root must be a JSON object".to_string(),
        ));
    }
    let (root, _jcs): (TrustRoot, Vec<u8>) =
        from_strict_json(raw, budget).map_err(|e| TrustRootLoadError::Invalid(e.to_string()))?;
    root.validate().map_err(TrustRootLoadError::Invalid)?;
    Ok(root)
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::{TrustRootLoadError, load_trust_root_observed};
    use crate::gates::bundle::VERIFY_BUDGET;

    /// M2: a trust root replaced between the `lstat` custody checks and the `open` is refused
    /// with exit 7 by the `(dev, ino)` comparison, even though the replacement is itself
    /// verifier-owned and mode 0600 (so no other custody check would catch it).
    #[test]
    fn trust_root_swapped_between_lstat_and_open_is_refused() {
        let tmp = tempfile::tempdir().expect("tempdir");
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).expect("chmod dir");
        let path = tmp.path().join("trust_root.json");
        let swap = tmp.path().join("replacement.json");
        for (p, bytes) in [(&path, &b"{}"[..]), (&swap, &b"replacement-not-json"[..])] {
            fs::write(p, bytes).expect("write");
            fs::set_permissions(p, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
        }

        // Control: without a swap the same file gets past every custody check (and then fails
        // to decode, which is exit 8, not a custody refusal).
        let control = load_trust_root_observed(&swap, VERIFY_BUDGET, || {})
            .expect_err("replacement bytes are not a trust root");
        assert!(
            matches!(control, TrustRootLoadError::Invalid(_)),
            "{control:?}"
        );

        let err = load_trust_root_observed(&path, VERIFY_BUDGET, || {
            fs::rename(&swap, &path).expect("swap trust root");
        })
        .expect_err("swapped trust root must be refused");
        assert!(
            matches!(err, TrustRootLoadError::PermissionDenied(ref m)
                if m.contains("changed between lstat and open")),
            "{err:?}"
        );
    }

    /// M2: a symlinked trust root is a custody refusal (exit 7), even when its target is a
    /// verifier-owned 0600 file in a 0700 directory that would otherwise pass every check.
    #[test]
    fn symlinked_trust_root_is_refused_as_custody_violation() {
        let tmp = tempfile::tempdir().expect("tempdir");
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).expect("chmod dir");
        let target = tmp.path().join("real.json");
        fs::write(&target, b"not-json").expect("write target");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).expect("chmod 0600");

        // Control: the target itself passes custody and only fails to decode (exit 8).
        let control =
            load_trust_root_observed(&target, VERIFY_BUDGET, || {}).expect_err("not a root");
        assert!(
            matches!(control, TrustRootLoadError::Invalid(_)),
            "{control:?}"
        );

        let link = tmp.path().join("trust_root.json");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        let err = load_trust_root_observed(&link, VERIFY_BUDGET, || {})
            .expect_err("symlinked trust root must be refused");
        assert!(
            matches!(err, TrustRootLoadError::PermissionDenied(ref m) if m.contains("is a symlink")),
            "{err:?}"
        );
    }
}
