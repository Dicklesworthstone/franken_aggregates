//! Sealed truth, pre-execution artifact admission, scoped attestations, and custody journal
//! (`BD-012`, `ADR-SEAL-01`, `ADR-VERIFY-01`, `INV-P1`, `INV-P5`).
//!
//! At M0 this module qualifies a bounded synthetic custody fixture. An artifact requesting
//! any host import or carrying an unregistered interpreter or schema digest is rejected
//! **before execution** with `FQUARRY-REF-601` (exit 8). Successful authorized execution
//! produces a `ScopedAttestation` signed by the sealer key containing zero seed or truth bytes.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;
use std::time::{Duration, Instant};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalEntry, JournalLimits, VerifiedJournal};
use fquarry_ledger::witness::{JournalReplayBundle, ReplayBinding};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{SignedJsonPayload, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use serde::{Deserialize, Serialize};

use crate::open::MASKED_TIMING_QUANTUM_MS;
use crate::seeds::{
    OpaqueHandle, SealedVault, SeedMaterial, derive_handle_salt, ensure_private_dir,
    harden_tree_modes,
};
use crate::{SEALER_BUDGET, SealerError, decode_fixed_hex, domain_digest, encode_hex};

/// Schema identifier for a sealed synthetic custody fixture stored inside private CAS.
pub const SEALED_FIXTURE_SCHEMA: &str = "fquarry.sealer.custody-fixture.v1";
/// Schema identifier for a scoped attestation returned outside sealer custody.
pub const ATTESTATION_SCHEMA: &str = "fquarry.sealer.scoped-attestation.v1";
/// Protocol signing domain tag for `ScopedAttestation` signatures.
pub const ATTESTATION_SIGN_DOMAIN: &str = "fquarry.sealer.scoped-attestation.sig.v1";
/// Signing purpose bound into `SignedJsonPayload` for scoped attestations.
pub const ATTESTATION_SIGN_PURPOSE: &str = "sealer_scoped_attestation_v1";
/// CAS purpose for persisted sealed truth records inside the sealer vault.
pub const SEALED_TRUTH_CAS_PURPOSE: &str = "sealer.private.truth-fixture.v1";
/// Time that every action and replay takes for hidden work, and so the longest hidden work that a fixture may carry:
/// a quarter of a release quantum. The rest is left for the sealer's own work, which no hidden content changes, so
/// that the answer still leaves on the first grid point (`INV-GYM-2`).
pub const MAX_HIDDEN_TIMING_SKEW_MS: u64 = MASKED_TIMING_QUANTUM_MS / 4;
/// Label under which a world seed is derived from the root seed.
pub(crate) const WORLD_SEED_STREAM: &str = "custody-world";

/// Pre-execution allowlist of approved interpreter and schema digests (`ADR-SEAL-01`).
///
/// At M0 there is no production interpreter (`fquarry-gym` lands at M1); this allowlist
/// pins the bounded synthetic fixture interpreter and schema digests and rejects any
/// unregistered digest or host import with `FQUARRY-REF-601` (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionAllowlist {
    pub approved_interpreters: BTreeSet<WireDigest>,
    pub approved_schemas: BTreeSet<WireDigest>,
}

impl AdmissionAllowlist {
    /// Standard M0 synthetic custody-fixture allowlist.
    pub fn m0_fixture_default() -> Self {
        let mut approved_interpreters = BTreeSet::new();
        approved_interpreters.insert(m0_fixture_interpreter_digest());
        let mut approved_schemas = BTreeSet::new();
        approved_schemas.insert(m0_fixture_schema_digest());
        Self {
            approved_interpreters,
            approved_schemas,
        }
    }

    /// Admit or reject a frozen artifact **before execution** (`FQUARRY-REF-601`, exit 8).
    pub fn admit(&self, artifact: &FrozenArtifactDescriptor) -> Result<(), SealerError> {
        if artifact.artifact_id.is_empty()
            || artifact.artifact_id.len() > 128
            || artifact
                .artifact_id
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(SealerError::confirmation_ineligible(
                "invalid_artifact_id",
                "frozen artifact identifier is empty or malformed",
            ));
        }
        if !artifact.requested_host_imports.is_empty() {
            return Err(SealerError::confirmation_ineligible(
                "host_imports_forbidden",
                format!(
                    "artifact `{}` requests {} forbidden host import(s); policies have zero host, filesystem, network, or clock imports",
                    artifact.artifact_id,
                    artifact.requested_host_imports.len()
                ),
            ));
        }
        if artifact.requests_filesystem
            || artifact.requests_network
            || artifact.requests_wall_clock
            || artifact.requests_inherited_handles
        {
            return Err(SealerError::confirmation_ineligible(
                "host_capability_forbidden",
                format!(
                    "artifact `{}` requests forbidden host capability (filesystem/network/clock/inherited-handles)",
                    artifact.artifact_id
                ),
            ));
        }
        if !self
            .approved_interpreters
            .contains(&artifact.interpreter_digest)
        {
            return Err(SealerError::confirmation_ineligible(
                "unregistered_interpreter_digest",
                format!(
                    "artifact `{}` carries unregistered interpreter digest",
                    artifact.artifact_id
                ),
            ));
        }
        if !self.approved_schemas.contains(&artifact.schema_digest) {
            return Err(SealerError::confirmation_ineligible(
                "unregistered_schema_digest",
                format!(
                    "artifact `{}` carries unregistered schema digest",
                    artifact.artifact_id
                ),
            ));
        }
        Ok(())
    }
}

/// Canonical M0 synthetic fixture interpreter digest (`ADR-SEAL-01`).
pub fn m0_fixture_interpreter_digest() -> WireDigest {
    domain_digest(
        "fquarry.sealer.m0-fixture-interpreter.v1",
        b"m0-synthetic-custody-fixture-interpreter-v1",
    )
}

/// Canonical M0 synthetic fixture schema digest (`ADR-SEAL-01`).
pub fn m0_fixture_schema_digest() -> WireDigest {
    domain_digest(
        "fquarry.sealer.m0-fixture-schema.v1",
        SEALED_FIXTURE_SCHEMA.as_bytes(),
    )
}

/// Frozen artifact metadata admitted prior to sealed execution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenArtifactDescriptor {
    pub artifact_id: String,
    pub artifact_digest: WireDigest,
    pub interpreter_digest: WireDigest,
    pub schema_digest: WireDigest,
    #[serde(default)]
    pub requested_host_imports: Vec<String>,
    #[serde(default)]
    pub requests_filesystem: bool,
    #[serde(default)]
    pub requests_network: bool,
    #[serde(default)]
    pub requests_wall_clock: bool,
    #[serde(default)]
    pub requests_inherited_handles: bool,
}

impl FrozenArtifactDescriptor {
    /// Construct a valid M0 synthetic custody fixture artifact with zero host imports.
    pub fn m0_valid_fixture(artifact_id: impl Into<String>, payload: &[u8]) -> Self {
        Self {
            artifact_id: artifact_id.into(),
            artifact_digest: domain_digest("fquarry.sealer.artifact.v1", payload),
            interpreter_digest: m0_fixture_interpreter_digest(),
            schema_digest: m0_fixture_schema_digest(),
            requested_host_imports: Vec::new(),
            requests_filesystem: false,
            requests_network: false,
            requests_wall_clock: false,
            requests_inherited_handles: false,
        }
    }
}

/// Sealed synthetic custody fixture held exclusively inside `fquarry-sealer` custody.
///
/// `Debug` redacts `hidden_truth_marker` and `hidden_secret_payload` so no diagnostic can leak them.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedCustodyFixture {
    pub schema: String,
    pub synthetic: bool,
    pub run_id: SimRunId,
    pub world_id: SimWorldId,
    pub cut_id: EvidenceCutId,
    /// Publicly observable fixture descriptor identical across observationally equivalent pairs.
    pub public_observable_code: String,
    /// Publicly observable integer load count (fixed across equivalent pairs).
    pub public_load_count: u64,
    /// Sealed hidden marker — MUST never appear in any output, diagnostic, log, or projection.
    pub hidden_truth_marker: String,
    /// Sealed hidden payload (e.g. secret reserve grade / scorer secret) — MUST never leak.
    pub hidden_secret_payload: String,
    /// Time (ms) that sealed work on this world takes, at most [`MAX_HIDDEN_TIMING_SKEW_MS`]. The engine really
    /// spends it on every action and replay, and waits for the rest of that limit (`INV-GYM-2`).
    pub hidden_timing_skew_ms: u64,
}

impl fmt::Debug for SealedCustodyFixture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealedCustodyFixture")
            .field("schema", &self.schema)
            .field("synthetic", &self.synthetic)
            .field("run_id", &self.run_id)
            .field("world_id", &self.world_id)
            .field("cut_id", &self.cut_id)
            .field("public_observable_code", &self.public_observable_code)
            .field("public_load_count", &self.public_load_count)
            .field("hidden_truth_marker", &"[REDACTED]")
            .field("hidden_secret_payload", &"[REDACTED]")
            .field("hidden_timing_skew_ms", &"[REDACTED]")
            .finish()
    }
}

impl SealedCustodyFixture {
    /// Build a bounded M0 synthetic custody fixture (`synthetic == true`).
    #[allow(clippy::too_many_arguments)]
    pub fn new_synthetic(
        run_id: SimRunId,
        world_id: SimWorldId,
        cut_id: EvidenceCutId,
        public_observable_code: impl Into<String>,
        public_load_count: u64,
        hidden_truth_marker: impl Into<String>,
        hidden_secret_payload: impl Into<String>,
        hidden_timing_skew_ms: u64,
    ) -> Self {
        Self {
            schema: SEALED_FIXTURE_SCHEMA.to_owned(),
            synthetic: true,
            run_id,
            world_id,
            cut_id,
            public_observable_code: public_observable_code.into(),
            public_load_count,
            hidden_truth_marker: hidden_truth_marker.into(),
            hidden_secret_payload: hidden_secret_payload.into(),
            hidden_timing_skew_ms,
        }
    }

    /// Return all secret token strings inside this fixture for leak-detection scans.
    pub fn secret_tokens(&self) -> Vec<&str> {
        let mut tokens = Vec::new();
        if !self.hidden_truth_marker.is_empty() {
            tokens.push(self.hidden_truth_marker.as_str());
        }
        if !self.hidden_secret_payload.is_empty() {
            tokens.push(self.hidden_secret_payload.as_str());
        }
        tokens
    }
}

/// Authorized action request evaluated inside sealed custody.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedActionRequest {
    pub occurrence: OccurrenceId,
    pub effect: DomainEffectKey,
    pub transition: EffectTransitionKey,
    pub artifact: FrozenArtifactDescriptor,
    /// Publicly visible action code (e.g. `"ready-first-dispatch"`).
    pub action_code: String,
    /// Publicly visible requested load units.
    pub requested_loads: u64,
}

/// Detached Ed25519 signature over a `ScopedAttestation` JCS preimage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttestationSignature {
    pub algorithm: String,
    pub key_id: String,
    pub signature_hex: String,
}

/// Scoped attestation returned outside sealer custody (`ADR-VERIFY-01`, `INV-SEAL-1`).
///
/// Contains ZERO seed bytes, ZERO truth bytes, ZERO internal CAS paths, and binds
/// the opaque world handle, artifact digest, action summary, custody journal head,
/// and deterministic score checksum under the sealer's Ed25519 signature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedAttestation {
    pub schema: String,
    pub synthetic: bool,
    pub sealer_principal: String,
    pub run_id: SimRunId,
    pub world_handle: OpaqueHandle,
    pub seed_handle: OpaqueHandle,
    pub cut_id: EvidenceCutId,
    pub occurrence: OccurrenceId,
    pub artifact_id: String,
    pub artifact_digest: WireDigest,
    pub interpreter_digest: WireDigest,
    pub schema_digest: WireDigest,
    pub action_code: String,
    /// Deterministic bounded synthetic metric (e.g. engaged truck minutes saved).
    pub public_score_units: ExactU128,
    /// Sealer-internal deterministic replay commitment (domain-separated digest, never raw truth).
    pub custody_state_digest: WireDigest,
    /// Custody journal head digest after recording this action.
    pub custody_journal_head: WireDigest,
    pub custody_journal_sequence: ExactU128,
    pub no_claim_note: String,
    pub signature: AttestationSignature,
}

impl ScopedAttestation {
    /// Canonical JCS signing preimage covering every attestation field except `signature_hex`.
    pub fn signing_preimage(&self) -> Result<Vec<u8>, SealerError> {
        #[derive(Serialize)]
        struct Body<'a> {
            synthetic: bool,
            sealer_principal: &'a str,
            key_id: &'a str,
            run_id: &'a SimRunId,
            world_handle: &'a OpaqueHandle,
            seed_handle: &'a OpaqueHandle,
            cut_id: &'a EvidenceCutId,
            occurrence: &'a OccurrenceId,
            artifact_id: &'a str,
            artifact_digest: &'a WireDigest,
            interpreter_digest: &'a WireDigest,
            schema_digest: &'a WireDigest,
            action_code: &'a str,
            public_score_units: ExactU128,
            custody_state_digest: &'a WireDigest,
            custody_journal_head: &'a WireDigest,
            custody_journal_sequence: ExactU128,
            no_claim_note: &'a str,
        }
        SignedJsonPayload::new(
            &self.schema,
            ATTESTATION_SIGN_PURPOSE,
            Body {
                synthetic: self.synthetic,
                sealer_principal: &self.sealer_principal,
                key_id: &self.signature.key_id,
                run_id: &self.run_id,
                world_handle: &self.world_handle,
                seed_handle: &self.seed_handle,
                cut_id: &self.cut_id,
                occurrence: &self.occurrence,
                artifact_id: &self.artifact_id,
                artifact_digest: &self.artifact_digest,
                interpreter_digest: &self.interpreter_digest,
                schema_digest: &self.schema_digest,
                action_code: &self.action_code,
                public_score_units: self.public_score_units,
                custody_state_digest: &self.custody_state_digest,
                custody_journal_head: &self.custody_journal_head,
                custody_journal_sequence: self.custody_journal_sequence,
                no_claim_note: &self.no_claim_note,
            },
        )
        .and_then(|p| p.signing_preimage(ATTESTATION_SIGN_DOMAIN, SEALER_BUDGET))
        .map_err(|e| SealerError::witness_unavailable(format!("attestation preimage failed: {e}")))
    }

    /// Verify the Ed25519 signature strictly (`verify_strict`).
    pub fn verify_signature(&self, verifying_key: &VerifyingKey) -> Result<(), SealerError> {
        if self.schema != ATTESTATION_SCHEMA {
            return Err(SealerError::witness_unavailable(
                "unsupported attestation schema",
            ));
        }
        if self.signature.algorithm != "ed25519" {
            return Err(SealerError::witness_unavailable(
                "unsupported attestation signature algorithm",
            ));
        }
        let preimage = self.signing_preimage()?;
        let sig_bytes = decode_fixed_hex::<64>(&self.signature.signature_hex)?;
        let sig = Signature::from_bytes(&sig_bytes);
        verifying_key.verify_strict(&preimage, &sig).map_err(|_| {
            SealerError::sealed_truth_denied(
                "invalid_attestation_signature",
                "attestation Ed25519 signature verification failed",
            )
        })
    }

    /// Canonical JCS digest of the entire `ScopedAttestation`.
    pub fn digest(&self) -> Result<WireDigest, SealerError> {
        let bytes = to_jcs_bytes(self, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("attestation canonicalization failed: {e}"))
        })?;
        Ok(domain_digest(
            "fquarry.sealer.attestation-digest.v1",
            &bytes,
        ))
    }
}

/// Persisted handle-index entry mapping an opaque world handle to its private CAS refs
/// (stored exclusively inside the sealer's `0700` directory).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedFixtureRecord {
    pub schema: String,
    pub run_id: SimRunId,
    pub world_id: SimWorldId,
    pub cut_id: EvidenceCutId,
    pub world_handle: OpaqueHandle,
    pub seed_handle: OpaqueHandle,
    pub seed_cas_digest: WireDigest,
    pub truth_cas_digest: WireDigest,
}

/// Sealer custody engine owning the private `SealedVault`, `fquarry-ledger::cell::Cell`
/// custody journal, Ed25519 signing key, and pre-execution admission allowlist.
pub struct SealerEngine {
    sealer_principal: String,
    key_id: String,
    signing_key: SigningKey,
    vault: SealedVault,
    allowlist: AdmissionAllowlist,
}

impl fmt::Debug for SealerEngine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealerEngine")
            .field("sealer_principal", &self.sealer_principal)
            .field("key_id", &self.key_id)
            .field("signing_key", &"[REDACTED]")
            .field("sealed_root", &self.vault.sealed_root())
            .finish()
    }
}

impl SealerEngine {
    /// Open or initialize a sealer custody engine inside `sealed_root` (`0700` enforced).
    pub fn open(
        sealed_root: impl AsRef<Path>,
        sealer_principal: impl Into<String>,
        key_id: impl Into<String>,
        signing_key: SigningKey,
        allowlist: AdmissionAllowlist,
    ) -> Result<Self, SealerError> {
        let vault = SealedVault::open(sealed_root)?;
        Ok(Self {
            sealer_principal: sealer_principal.into(),
            key_id: key_id.into(),
            signing_key,
            vault,
            allowlist,
        })
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }

    pub fn vault(&self) -> &SealedVault {
        &self.vault
    }

    pub fn allowlist(&self) -> &AdmissionAllowlist {
        &self.allowlist
    }

    pub fn sealer_principal(&self) -> &str {
        &self.sealer_principal
    }

    /// Seal a bounded synthetic custody fixture and its derived world seed into the
    /// sealer-private `0700` CAS vault. Returns only the `SealedFixtureRecord` (which
    /// stays inside custody; external callers receive only the `OpaqueHandle`s).
    pub fn seal_fixture(
        &self,
        root_seed: &SeedMaterial,
        fixture: &SealedCustodyFixture,
    ) -> Result<SealedFixtureRecord, SealerError> {
        if !fixture.synthetic {
            return Err(SealerError::confirmation_ineligible(
                "non_synthetic_m0_fixture",
                "M0 custody fixture must declare synthetic = true",
            ));
        }
        if fixture.hidden_timing_skew_ms > MAX_HIDDEN_TIMING_SKEW_MS {
            return Err(SealerError::confirmation_ineligible(
                "hidden_work_exceeds_release_quantum",
                format!(
                    "hidden work of a custody fixture may take at most {MAX_HIDDEN_TIMING_SKEW_MS} ms: longer \
                     work would show in the time of the answer"
                ),
            ));
        }
        let handle_salt = derive_handle_salt(root_seed);
        let world_seed =
            root_seed.derive_world_seed(&fixture.run_id, &fixture.world_id, WORLD_SEED_STREAM);
        let (seed_ref, seed_handle) = self.vault.store_world_seed(
            &fixture.cut_id,
            &fixture.run_id,
            &fixture.world_id,
            &world_seed,
            &handle_salt,
        )?;
        let world_handle = OpaqueHandle::derive(
            &handle_salt,
            &fixture.run_id,
            &fixture.world_id,
            "world_truth",
        )?;
        let truth_jcs = to_jcs_bytes(fixture, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("fixture canonicalization failed: {e}"))
        })?;
        let truth_ref =
            self.vault
                .store_sealed_json(&fixture.cut_id, SEALED_TRUTH_CAS_PURPOSE, &truth_jcs)?;
        let record = SealedFixtureRecord {
            schema: "fquarry.sealer.fixture-record.v1".to_owned(),
            run_id: fixture.run_id.clone(),
            world_id: fixture.world_id.clone(),
            cut_id: fixture.cut_id.clone(),
            world_handle,
            seed_handle,
            seed_cas_digest: seed_ref.digest().clone(),
            truth_cas_digest: truth_ref.digest().clone(),
        };
        let index_name = fixture_index_filename(&record.world_handle)?;
        let record_bytes = to_jcs_bytes(&record, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("fixture index encode failed: {e}"))
        })?;
        self.vault.write_private_file(&index_name, &record_bytes)?;
        Ok(record)
    }

    /// Load a sealed fixture record by opaque handle (returns `FQUARRY-REF-605` if missing).
    pub fn load_fixture_record(
        &self,
        world_handle: &OpaqueHandle,
    ) -> Result<SealedFixtureRecord, SealerError> {
        let index_name = fixture_index_filename(world_handle)?;
        let path = self.vault.sealed_root().join(&index_name);
        let bytes = std::fs::read(&path).map_err(|_| {
            SealerError::witness_unavailable(
                "requested sealed fixture handle does not exist in custody",
            )
        })?;
        let (record, _): (SealedFixtureRecord, _) = from_strict_json(&bytes, SEALER_BUDGET)
            .map_err(|_| SealerError::witness_unavailable("corrupt sealed fixture index record"))?;
        if &record.world_handle != world_handle {
            return Err(SealerError::witness_unavailable(
                "sealed fixture index handle mismatch",
            ));
        }
        Ok(record)
    }

    /// Load the sealed truth and world seed strictly inside sealer custody.
    pub(crate) fn load_sealed_material(
        &self,
        record: &SealedFixtureRecord,
    ) -> Result<(SealedCustodyFixture, SeedMaterial), SealerError> {
        let truth_ref = fquarry_ledger::ExchangeRef::from_digest(record.truth_cas_digest.clone());
        let truth_bytes =
            self.vault
                .load_sealed_json(&record.cut_id, SEALED_TRUTH_CAS_PURPOSE, &truth_ref)?;
        let (fixture, _): (SealedCustodyFixture, _) = from_strict_json(&truth_bytes, SEALER_BUDGET)
            .map_err(|_| SealerError::witness_unavailable("corrupt sealed truth payload"))?;
        let seed_ref = fquarry_ledger::ExchangeRef::from_digest(record.seed_cas_digest.clone());
        let (seed, seed_handle) = self.vault.load_world_seed(&record.cut_id, &seed_ref)?;
        if seed_handle != record.seed_handle {
            return Err(SealerError::witness_unavailable(
                "sealed seed handle mismatch during custody load",
            ));
        }
        Ok((fixture, seed))
    }

    /// Execute an authorized action inside sealed custody, recording the custody transition
    /// in a sealer-private `fquarry-ledger::cell::Cell` journal and returning a signed
    /// `ScopedAttestation` with zero truth or seed bytes.
    pub fn execute_action(
        &self,
        world_handle: &OpaqueHandle,
        request: &SealedActionRequest,
    ) -> Result<ScopedAttestation, SealerError> {
        // 1. Pre-execution artifact admission check (FQUARRY-REF-601, exit 8).
        self.allowlist.admit(&request.artifact)?;

        // 2. Load sealed truth & seed inside custody (FQUARRY-REF-605 if missing).
        let record = self.load_fixture_record(world_handle)?;
        let (fixture, seed) = self.load_sealed_material(&record)?;
        spend_hidden_work(&fixture);

        // 3. Deterministic pure evaluation (zero host clock, zero random IO).
        let (public_score, custody_state_digest) =
            evaluate_sealed_fixture(&fixture, &seed, request)?;

        // 4. Persist custody transition in sealer-private fenced Cell journal (BD-008).
        let cell = self.open_custody_cell(&record)?;
        let mut writer = cell.claim_writer().map_err(|e| {
            SealerError::io(format!(
                "failed to claim sealer custody journal writer: {e}"
            ))
        })?;
        let current_head = cell
            .read()
            .map_err(|e| {
                SealerError::witness_unavailable(format!("custody journal read failed: {e}"))
            })?
            .tip()
            .cloned();
        let semantic_payload = serde_json::json!({
            "schema": "fquarry.sealer.custody-action.v1",
            "world_handle": record.world_handle.handle_id,
            "artifact_digest": request.artifact.artifact_digest.as_str(),
            "action_code": request.action_code,
            "requested_loads": ExactU128(u128::from(request.requested_loads)),
            "public_score_units": ExactU128(public_score),
            "custody_state_digest": custody_state_digest.as_str(),
        });
        let semantic_bytes = to_jcs_bytes(&semantic_payload, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("custody payload encode failed: {e}"))
        })?;
        let effect_req = EffectRequest::new(
            EffectIdentity {
                occurrence: request.occurrence.clone(),
                effect: request.effect.clone(),
                transition: request.transition.clone(),
                phase: EffectPhase::Fulfilled,
                predecessor: None,
            },
            &semantic_bytes,
            SEALER_BUDGET,
        )
        .map_err(|e| {
            SealerError::witness_unavailable(format!("custody effect request invalid: {e}"))
        })?;

        writer
            .commit(current_head.as_ref(), &effect_req, |_, _| {
                Ok(FrameDisposition::Committed)
            })
            .map_err(|e| SealerError::io(format!("custody journal commit failed: {e}")))?;
        harden_tree_modes(&self.custody_cell_dir(&record.world_handle))?;

        // An exact retry commits nothing, and the head may have moved since. The attestation names the place of this
        // action's own record, so a retry gets the same one as before.
        let verified = cell.read().map_err(|e| {
            SealerError::witness_unavailable(format!("custody journal read failed: {e}"))
        })?;
        let recorded = recorded_entry(&verified, &request.occurrence)?.recorded_at();
        self.sign_attestation(
            &record,
            request,
            public_score,
            custody_state_digest,
            recorded.frame.clone(),
            recorded.sequence,
        )
    }

    /// Independent authorized auditor replay within sealed custody (`ADR-SEAL-01`, `INV-P5`).
    ///
    /// Re-runs pre-execution admission, loads the exact sealed fixture and seed from private
    /// CAS, verifies the custody journal entry for `request.occurrence`, recomputes the
    /// deterministic score and custody state digest, and re-signs the `ScopedAttestation`
    /// so the auditor can compare attestation digests for exact equality without ever seeing
    /// seed or truth bytes.
    pub fn auditor_replay(
        &self,
        world_handle: &OpaqueHandle,
        request: &SealedActionRequest,
    ) -> Result<ScopedAttestation, SealerError> {
        self.allowlist.admit(&request.artifact)?;
        let record = self.load_fixture_record(world_handle)?;
        let (fixture, seed) = self.load_sealed_material(&record)?;
        spend_hidden_work(&fixture);
        let (public_score, custody_state_digest) =
            evaluate_sealed_fixture(&fixture, &seed, request)?;

        let semantic_payload = serde_json::json!({
            "schema": "fquarry.sealer.custody-action.v1",
            "world_handle": record.world_handle.handle_id,
            "artifact_digest": request.artifact.artifact_digest.as_str(),
            "action_code": request.action_code,
            "requested_loads": ExactU128(u128::from(request.requested_loads)),
            "public_score_units": ExactU128(public_score),
            "custody_state_digest": custody_state_digest.as_str(),
        });
        let semantic_bytes = to_jcs_bytes(&semantic_payload, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("custody payload encode failed: {e}"))
        })?;
        let expected_req = EffectRequest::new(
            EffectIdentity {
                occurrence: request.occurrence.clone(),
                effect: request.effect.clone(),
                transition: request.transition.clone(),
                phase: EffectPhase::Fulfilled,
                predecessor: None,
            },
            &semantic_bytes,
            SEALER_BUDGET,
        )
        .map_err(|e| {
            SealerError::witness_unavailable(format!("custody replay effect request invalid: {e}"))
        })?;

        let cell = self.open_custody_cell_existing(&record)?;
        let verified = cell.read().map_err(|e| {
            SealerError::witness_unavailable(format!("auditor custody journal read failed: {e}"))
        })?;
        let entry = recorded_entry(&verified, &request.occurrence)?;
        if entry.request().identity() != expected_req.identity()
            || entry.request().fingerprint() != expected_req.fingerprint()
        {
            return Err(SealerError::witness_unavailable(
                "custody journal entry identity or semantic fingerprint disagrees with deterministic auditor replay",
            ));
        }

        self.sign_attestation(
            &record,
            request,
            public_score,
            custody_state_digest,
            entry.recorded_at().frame.clone(),
            entry.recorded_at().sequence,
        )
    }

    /// Export a read-only BD-009 `JournalReplayBundle` from the sealer's private custody
    /// journal (containing ONLY opaque handles and custody digests, never raw truth/seeds)
    /// for external roster and terminal-head coverage checks (`BD-009`).
    pub fn export_custody_replay_bundle(
        &self,
        world_handle: &OpaqueHandle,
        build_digest: WireDigest,
        interpretation_digest: WireDigest,
        target: impl Into<String>,
    ) -> Result<JournalReplayBundle, SealerError> {
        let record = self.load_fixture_record(world_handle)?;
        let cell = self.open_custody_cell_existing(&record)?;
        let verified = cell.read().map_err(|e| {
            SealerError::witness_unavailable(format!("custody journal read failed: {e}"))
        })?;
        let binding = ReplayBinding {
            build: build_digest,
            interpretation: interpretation_digest,
            class: DeterminismClass::Exact,
            target: target.into(),
            synthetic: true,
        };
        JournalReplayBundle::from_verified(&verified, binding).map_err(|e| {
            SealerError::witness_unavailable(format!("replay bundle export failed: {e}"))
        })
    }

    fn custody_cell_dir(&self, world_handle: &OpaqueHandle) -> std::path::PathBuf {
        self.vault
            .sealed_root()
            .join("cells")
            .join(&world_handle.handle_digest.as_str()[..24])
    }

    fn open_custody_cell(&self, record: &SealedFixtureRecord) -> Result<Cell, SealerError> {
        let cells_parent = self.vault.sealed_root().join("cells");
        ensure_private_dir(&cells_parent)?;
        let cell_dir = self.custody_cell_dir(&record.world_handle);
        let cell_id = format!(
            "sealer-{}",
            &record.world_handle.handle_digest.as_str()[..16]
        );
        let ctx = JournalContext::new(
            &cell_id,
            record.run_id.clone(),
            record.world_id.clone(),
            record.cut_id.clone(),
        )
        .map_err(|e| {
            SealerError::witness_unavailable(format!("invalid custody journal context: {e}"))
        })?;
        let cell = Cell::open(&cell_dir, ctx, JournalLimits::default())
            .map_err(|e| SealerError::io(format!("failed to open sealer custody cell: {e}")))?;
        harden_tree_modes(&cell_dir)?;
        Ok(cell)
    }

    fn open_custody_cell_existing(
        &self,
        record: &SealedFixtureRecord,
    ) -> Result<Cell, SealerError> {
        let cell_dir = self.custody_cell_dir(&record.world_handle);
        let cell_id = format!(
            "sealer-{}",
            &record.world_handle.handle_digest.as_str()[..16]
        );
        let ctx = JournalContext::new(
            &cell_id,
            record.run_id.clone(),
            record.world_id.clone(),
            record.cut_id.clone(),
        )
        .map_err(|e| {
            SealerError::witness_unavailable(format!("invalid custody journal context: {e}"))
        })?;
        Cell::open_existing(&cell_dir, ctx, JournalLimits::default()).map_err(|e| {
            SealerError::witness_unavailable(format!("sealer custody cell unavailable: {e}"))
        })
    }

    fn sign_attestation(
        &self,
        record: &SealedFixtureRecord,
        request: &SealedActionRequest,
        public_score: u128,
        custody_state_digest: WireDigest,
        journal_head: WireDigest,
        journal_sequence: u64,
    ) -> Result<ScopedAttestation, SealerError> {
        let mut att = ScopedAttestation {
            schema: ATTESTATION_SCHEMA.to_owned(),
            synthetic: true,
            sealer_principal: self.sealer_principal.clone(),
            run_id: record.run_id.clone(),
            world_handle: record.world_handle.clone(),
            seed_handle: record.seed_handle.clone(),
            cut_id: record.cut_id.clone(),
            occurrence: request.occurrence.clone(),
            artifact_id: request.artifact.artifact_id.clone(),
            artifact_digest: request.artifact.artifact_digest.clone(),
            interpreter_digest: request.artifact.interpreter_digest.clone(),
            schema_digest: request.artifact.schema_digest.clone(),
            action_code: request.action_code.clone(),
            public_score_units: ExactU128(public_score),
            custody_state_digest,
            custody_journal_head: journal_head,
            custody_journal_sequence: ExactU128(u128::from(journal_sequence)),
            no_claim_note: crate::FIXTURE_COVERAGE_NO_CLAIM.to_owned(),
            signature: AttestationSignature {
                algorithm: "ed25519".to_owned(),
                key_id: self.key_id.clone(),
                signature_hex: String::new(),
            },
        };
        let preimage = att.signing_preimage()?;
        let signature = self.signing_key.sign(&preimage);
        att.signature.signature_hex = encode_hex(&signature.to_bytes());
        Ok(att)
    }
}

/// The record of the action `occurrence` in a custody journal.
fn recorded_entry<'a>(
    journal: &'a VerifiedJournal,
    occurrence: &OccurrenceId,
) -> Result<&'a JournalEntry, SealerError> {
    journal
        .entries()
        .iter()
        .find(|entry| entry.request().identity().occurrence == *occurrence)
        .ok_or_else(|| {
            SealerError::witness_unavailable(
                "requested occurrence not found in sealed custody journal",
            )
        })
}

/// Do the hidden work of this sealed world, and take [`MAX_HIDDEN_TIMING_SKEW_MS`] for it whatever its length. All
/// that follows then starts equally late in every world. On a slow host the sealer's own work can move an answer to a
/// later grid point, but hidden content cannot. The M0 fixture has no interpreter whose run time depends on hidden
/// content, so a sleep of the hidden length stands for that work.
fn spend_hidden_work(fixture: &SealedCustodyFixture) {
    let started = Instant::now();
    std::thread::sleep(Duration::from_millis(fixture.hidden_timing_skew_ms));
    let fixed = Duration::from_millis(MAX_HIDDEN_TIMING_SKEW_MS);
    std::thread::sleep(fixed.saturating_sub(started.elapsed()));
}

/// Pure deterministic custody fixture evaluation.
///
/// Public score depends strictly on public fixture inputs + request (`INV-GYM-2`).
/// `custody_state_digest` is a BLAKE3 digest keyed by the sealed world seed over the ids, the public code, the
/// artifact, the action and the score. It does not cover the hidden marker or payload: an observer can therefore
/// compare two worlds under one seed without learning that their hidden content differs.
fn evaluate_sealed_fixture(
    fixture: &SealedCustodyFixture,
    seed: &SeedMaterial,
    request: &SealedActionRequest,
) -> Result<(u128, WireDigest), SealerError> {
    if request.action_code.is_empty()
        || request.action_code.len() > 128
        || request
            .action_code
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(SealerError::confirmation_ineligible(
            "invalid_action_code",
            "sealed action code must be non-empty without whitespace or control characters",
        ));
    }
    // Bounded synthetic score: ready-first two-load dispatch saves 25 truck-minutes (plan §32.1 FACT)
    // scaled deterministically by public_load_count and requested_loads.
    let served = u128::from(fixture.public_load_count.min(request.requested_loads));
    let per_load_saving: u128 = if request.action_code == "ready-first-dispatch" {
        25
    } else {
        10
    };
    let public_score = served
        .checked_mul(per_load_saving)
        .ok_or_else(|| SealerError::witness_unavailable("custody score overflow"))?;

    let mut hasher = blake3::Hasher::new_keyed(seed.as_bytes());
    hasher.update(b"fquarry.sealer.custody-eval.v1\0");
    hasher.update(fixture.run_id.as_str().as_bytes());
    hasher.update(&[0]);
    hasher.update(fixture.world_id.as_str().as_bytes());
    hasher.update(&[0]);
    hasher.update(fixture.public_observable_code.as_bytes());
    hasher.update(&[0]);
    hasher.update(request.artifact.artifact_digest.as_str().as_bytes());
    hasher.update(&[0]);
    hasher.update(request.action_code.as_bytes());
    hasher.update(&[0]);
    hasher.update(&public_score.to_be_bytes());
    let state_digest = WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .map_err(|_| SealerError::witness_unavailable("failed to encode custody state digest"))?;
    Ok((public_score, state_digest))
}

fn fixture_index_filename(world_handle: &OpaqueHandle) -> Result<String, SealerError> {
    let prefix = &world_handle.handle_digest.as_str()[..24];
    Ok(format!("fixture-{prefix}.json"))
}
