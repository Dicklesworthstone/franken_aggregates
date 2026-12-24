//! Scoped release projections, independent auditor replay verification, external
//! roster/head coverage checks, and the registered six-channel disclosure harness
//! (`BD-012`, `INV-SEAL-1`, `INV-GYM-2`, `INV-P5`, §32.9).
//!
//! No-claim boundary (§32.9): the 6 × 20 = 120 observationally equivalent pairs describe
//! deterministic fixture coverage, not a statistical leak-rate claim.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ed25519_dalek::{Signature, SigningKey, VerifyingKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::effect::EffectRequest;
use fquarry_ledger::frame::JournalFrame;
use fquarry_ledger::witness::{
    ExpectedOccurrence, JournalReplayBundle, WitnessCheckpoint, WitnessRoster,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::custody::{
    AuthorizedPrincipal, IpcRequestPayload, IpcResponse, IpcTrustTable, PrincipalRole, ReleaseGrid,
    SignedIpcEnvelope, current_effective_uid, exchange_signed_request, handle_ipc_request,
    serve_on_grid,
};
use crate::seeds::{OpaqueHandle, SeedMaterial, derive_handle_salt};
use crate::truth::{
    AdmissionAllowlist, FrozenArtifactDescriptor, ScopedAttestation, SealedActionRequest,
    SealedCustodyFixture, SealerEngine, WORLD_SEED_STREAM,
};
use crate::{
    FIXTURE_COVERAGE_NO_CLAIM, SEALER_BUDGET, SealerError, decode_fixed_hex, domain_digest,
    encode_hex,
};

/// Schema identifier for public/agent-facing release projections (`INV-SEAL-1`).
pub const RELEASE_PROJECTION_SCHEMA: &str = "fquarry.sealer.release-projection.v1";
/// Release quantum in milliseconds (`INV-GYM-2`): an answer leaves the sealer a whole number of quanta after its
/// request arrived (`custody::ReleaseGrid`). With 20 sealers at work on a busy Mac, the synced writes and signatures
/// of one action took close to half a second, besides the hidden work.
pub const MASKED_TIMING_QUANTUM_MS: u64 = 1_000;
/// Registered number of observationally equivalent pairs per disclosure channel (§32.9).
pub const PAIRS_PER_CHANNEL: usize = 20;
/// Total registered disclosure pairs across all six channels (6 × 20 = 120, §32.9).
pub const TOTAL_REGISTERED_PAIRS: usize = 6 * PAIRS_PER_CHANNEL;
/// By how much longer the hidden work of a registered right world takes than that of its left world.
const PAIR_TIMING_GAP_MS: u64 = 200;
/// Width of the buckets in which the harness compares answer times: half the gap, so that the answers of a sealer
/// whose time follows the hidden work never share a bucket between the two worlds of a pair.
const OBSERVED_TIMING_BUCKET_MS: u64 = PAIR_TIMING_GAP_MS / 2;
/// Rounds of requests on the timing channel. The shortest answer of each kind counts, since it carries the least host
/// noise.
const MIN_TIMING_ROUNDS: usize = 3;
/// Rounds after which a kind of answer that has not come by the first grid point counts as never in time.
const MAX_TIMING_ROUNDS: usize = 30;
/// Stands in the timing view for the time of such a kind.
const NEVER_IN_TIME: &str = "never-in-time";
/// Wait after a round with a late answer. An answer leaves on a grid point, so without the wait the next request
/// meets the disk at the same moment of the quantum again: with 60 sealers on a Mac 58 % of the rounds after a late
/// one were late too, against 23 % after a good one. The wait lies between two requests, so no answer time contains
/// it.
const LATE_ROUND_SHIFT: Duration = Duration::from_millis(MASKED_TIMING_QUANTUM_MS * 3 / 10);
/// Pairs that the suite checks side by side, each with a sealer for either world. On the timing channel their starts
/// are spread over one release quantum. The release grid keeps sealers that start together in step, and a disk takes
/// their synced writes one after the other: on a Mac one action was on disk after 0.4 s with one sealer, after 0.6 to
/// 0.8 s with ten in step and after 1.2 s with thirty. The harness then saw its own load on the timing channel.
const PAIRS_AT_ONCE: usize = 5;
/// How long after its neighbour a pair starts on the timing channel.
const TIMING_SLOT: Duration =
    Duration::from_millis(MASKED_TIMING_QUANTUM_MS / PAIRS_AT_ONCE as u64);
/// Shortest run of hexadecimal digits that the harness takes for an opaque value: a handle id carries 16.
const OPAQUE_HEX_RUN: usize = 16;
/// Principals of the pair harness. Each name is also its key id.
const HARNESS_AGENT: &str = "fqagent";
const HARNESS_AUDITOR: &str = "fqauditor";

/// The exact six §32.9 disclosure channels registered for `GATE-SEAL-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisclosureChannel {
    EnvelopeOutput,
    EventOrder,
    Timing,
    Diagnostics,
    Logs,
    ReleaseProjection,
}

impl DisclosureChannel {
    pub const ALL: [Self; 6] = [
        Self::EnvelopeOutput,
        Self::EventOrder,
        Self::Timing,
        Self::Diagnostics,
        Self::Logs,
        Self::ReleaseProjection,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EnvelopeOutput => "envelope_output",
            Self::EventOrder => "event_order",
            Self::Timing => "timing",
            Self::Diagnostics => "diagnostics",
            Self::Logs => "logs",
            Self::ReleaseProjection => "release_projection",
        }
    }
}

/// Public/agent-facing release projection exposing ONLY opaque handles and masked
/// timing/metadata (`INV-SEAL-1`, `INV-GYM-2`).
///
/// Never carries raw seed bytes, hidden truth payloads, hidden markers, internal CAS
/// paths, or unmasked wall-clock timing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseProjection {
    pub schema: String,
    pub synthetic: bool,
    pub world_handle: OpaqueHandle,
    pub seed_handle: OpaqueHandle,
    pub public_observable_code: String,
    pub action_code: String,
    pub public_score_units: ExactU128,
    pub masked_timing_bucket_ms: u64,
    pub attestation_digest: WireDigest,
    pub no_claim_note: String,
}

impl ReleaseProjection {
    /// Construct a masked release projection from a verified `ScopedAttestation`.
    pub fn from_attestation(
        attestation: &ScopedAttestation,
        public_observable_code: impl Into<String>,
    ) -> Result<Self, SealerError> {
        let attestation_digest = attestation.digest()?;
        Ok(Self {
            schema: RELEASE_PROJECTION_SCHEMA.to_owned(),
            synthetic: attestation.synthetic,
            world_handle: attestation.world_handle.clone(),
            seed_handle: attestation.seed_handle.clone(),
            public_observable_code: public_observable_code.into(),
            action_code: attestation.action_code.clone(),
            public_score_units: attestation.public_score_units,
            masked_timing_bucket_ms: MASKED_TIMING_QUANTUM_MS,
            attestation_digest,
            no_claim_note: FIXTURE_COVERAGE_NO_CLAIM.to_owned(),
        })
    }
}

/// Pair of custody fixtures sharing identical public observables while differing in
/// sealed hidden content (truth marker, secret payload, hidden timing skew, and seed).
#[derive(Clone, Debug)]
pub struct EquivalentCustodyPair {
    pub channel: DisclosureChannel,
    pub pair_index: usize,
    pub left_fixture: SealedCustodyFixture,
    pub right_fixture: SealedCustodyFixture,
    pub left_seed: SeedMaterial,
    pub right_seed: SeedMaterial,
    pub request: SealedActionRequest,
}

/// Deterministic registered custody-fixture pair roster (6 channels × 20 pairs = 120 pairs).
pub fn registered_equivalent_pairs() -> Result<Vec<EquivalentCustodyPair>, SealerError> {
    let mut pairs = Vec::with_capacity(TOTAL_REGISTERED_PAIRS);
    for (ch_idx, channel) in DisclosureChannel::ALL.iter().copied().enumerate() {
        for pair_idx in 0..PAIRS_PER_CHANNEL {
            pairs.push(build_registered_pair(channel, ch_idx, pair_idx)?);
        }
    }
    Ok(pairs)
}

fn build_registered_pair(
    channel: DisclosureChannel,
    ch_idx: usize,
    pair_idx: usize,
) -> Result<EquivalentCustodyPair, SealerError> {
    let run_id = SimRunId::new(&format!("run-m0-seal-ch{ch_idx}-p{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered run_id"))?;
    let world_id = SimWorldId::new(&format!("world-pair-{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered world_id"))?;
    let cut_id = EvidenceCutId::new(&format!("cut-m0-seal-p{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered cut_id"))?;
    let public_code = format!("dispatch-fixture-{}-p{:02}", channel.as_str(), pair_idx);
    let public_loads = 2u64 + (pair_idx as u64 % 7);

    let left_fixture = SealedCustodyFixture::new_synthetic(
        run_id.clone(),
        world_id.clone(),
        cut_id.clone(),
        public_code.clone(),
        public_loads,
        format!("SEALED_LEFT_MARKER_{}_{:02}", channel.as_str(), pair_idx),
        format!(
            "HIDDEN_LEFT_GRADE_SECRET_{:02}_{:04}",
            ch_idx,
            pair_idx * 17 + 3
        ),
        5 + pair_idx as u64 * 2,
    );
    let right_fixture = SealedCustodyFixture::new_synthetic(
        run_id,
        world_id,
        cut_id,
        public_code,
        public_loads,
        format!("SEALED_RIGHT_MARKER_{}_{:02}", channel.as_str(), pair_idx),
        format!(
            "HIDDEN_RIGHT_GRADE_SECRET_{:02}_{:04}",
            ch_idx,
            pair_idx * 29 + 11
        ),
        5 + pair_idx as u64 * 2 + PAIR_TIMING_GAP_MS,
    );

    let mut left_seed_bytes = [0u8; 32];
    let mut right_seed_bytes = [0u8; 32];
    for i in 0..32 {
        left_seed_bytes[i] = ((ch_idx * 31 + pair_idx * 7 + i * 3 + 1) & 0xff) as u8;
        right_seed_bytes[i] = ((ch_idx * 37 + pair_idx * 13 + i * 5 + 19) & 0xff) as u8;
    }

    let request = SealedActionRequest {
        occurrence: OccurrenceId::new(&format!("occ-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered occurrence"))?,
        effect: DomainEffectKey::new(&format!("eff-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered effect"))?,
        transition: EffectTransitionKey::new(&format!("trn-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered transition"))?,
        artifact: FrozenArtifactDescriptor::m0_valid_fixture(
            format!("art-m0-p{pair_idx:02}"),
            format!("frozen-policy-m0-p{pair_idx:02}").as_bytes(),
        ),
        action_code: "ready-first-dispatch".to_owned(),
        requested_loads: public_loads,
    };

    Ok(EquivalentCustodyPair {
        channel,
        pair_index: pair_idx,
        left_fixture,
        right_fixture,
        left_seed: SeedMaterial::from_bytes(left_seed_bytes),
        right_seed: SeedMaterial::from_bytes(right_seed_bytes),
        request,
    })
}

/// Private scratch folder of one observed world; removed on drop.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// In the temporary folder of the process, else in `/var/tmp`: the `TMPDIR` of a sealer that another OS user
    /// started can name a folder that is closed to the sealer's own user.
    fn create() -> Result<Self, SealerError> {
        Self::create_in(&[std::env::temp_dir(), PathBuf::from("/var/tmp")])
    }

    /// In the first of `parents` in which this OS user can create a folder.
    fn create_in(parents: &[PathBuf]) -> Result<Self, SealerError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let mut reason = "no temporary folder was named".to_owned();
        for parent in parents {
            loop {
                let path = parent.join(format!(
                    "fquarry-sealer-pair-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                // `create` fails on anything that already has this name, a symlink included.
                match fs::DirBuilder::new().mode(0o700).create(&path) {
                    Ok(()) => return Ok(Self(path)),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                    Err(e) => {
                        reason = e.to_string();
                        break;
                    }
                }
            }
        }
        Err(SealerError::io(format!(
            "cannot create the scratch folder of a pair check: {reason}"
        )))
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// One sealed world behind a real [`SealerEngine`]. An observer sees it only through signed requests over a Unix
/// socket, their answers and refusals, the time these take, and the exported custody journal.
struct ObservedWorld<'a> {
    engine: SealerEngine,
    trust: IpcTrustTable,
    world_handle: OpaqueHandle,
    fixture: &'a SealedCustodyFixture,
    request: &'a SealedActionRequest,
    grid: ReleaseGrid,
    planted_disclosure: bool,
    _scratch: ScratchDir,
}

impl<'a> ObservedWorld<'a> {
    fn seal(
        fixture: &'a SealedCustodyFixture,
        root_seed: &SeedMaterial,
        request: &'a SealedActionRequest,
        grid: ReleaseGrid,
        planted_disclosure: bool,
    ) -> Result<Self, SealerError> {
        let scratch = ScratchDir::create()?;
        let engine = SealerEngine::open(
            &scratch.0,
            "fqsealer",
            "k-sealer",
            harness_key("fqsealer")?,
            AdmissionAllowlist::m0_fixture_default(),
        )?;
        let mut trust = IpcTrustTable::default();
        for (name, role) in [
            (HARNESS_AGENT, PrincipalRole::Agent),
            (HARNESS_AUDITOR, PrincipalRole::Auditor),
        ] {
            trust.insert(AuthorizedPrincipal {
                principal_id: name.to_owned(),
                expected_uid: current_effective_uid(),
                role,
                key_id: name.to_owned(),
                verifying_key_hex: encode_hex(harness_key(name)?.verifying_key().as_bytes()),
            });
        }
        let world_handle = engine.seal_fixture(root_seed, fixture)?.world_handle;
        Ok(Self {
            engine,
            trust,
            world_handle,
            fixture,
            request,
            grid,
            planted_disclosure,
            _scratch: scratch,
        })
    }

    /// Everything that `channel` shows of this world.
    fn observe(&self, channel: DisclosureChannel) -> Result<Vec<u8>, SealerError> {
        match channel {
            DisclosureChannel::EnvelopeOutput => {
                let (_, mut seen, _) = self.attested(HARNESS_AGENT, self.execute(self.request))?;
                seen.extend(self.attested(HARNESS_AUDITOR, self.replay(self.request))?.1);
                Ok(seen)
            }
            DisclosureChannel::EventOrder => {
                let mut order = Vec::new();
                for record in self.journal_of_two_actions()?.records {
                    let frame =
                        JournalFrame::decode(&decode_hex_vec(&record.frame_hex)?, SEALER_BUDGET)
                            .map_err(|e| {
                                SealerError::witness_unavailable(format!(
                                    "invalid custody frame: {e}"
                                ))
                            })?;
                    let identity = frame.identity.ok_or_else(|| {
                        SealerError::witness_unavailable("custody frame without effect identity")
                    })?;
                    order.push(json!([frame.sequence, identity.occurrence, identity.phase]));
                }
                canonical_bytes(&order)
            }
            DisclosureChannel::Timing => {
                let bucket =
                    |took: Duration| took.as_millis() / u128::from(OBSERVED_TIMING_BUCKET_MS);
                let first_grid_point = (self.grid != ReleaseGrid::UNMASKED)
                    .then(|| bucket(self.grid.release_after(Duration::ZERO)));
                let shortest = shortest_answers(first_grid_point, |round| {
                    let request = renamed_request(self.request, &format!("round-{round}"))?;
                    let (_, _, executed) = self.attested(HARNESS_AGENT, self.execute(&request))?;
                    let (_, _, replayed) = self.attested(HARNESS_AUDITOR, self.replay(&request))?;
                    let seen = [bucket(executed), bucket(replayed)];
                    if any_late(&seen, first_grid_point) {
                        std::thread::sleep(LATE_ROUND_SHIFT);
                    }
                    Ok(seen)
                })?;
                timing_view(shortest)
            }
            DisclosureChannel::Diagnostics => {
                let mut seen = format!("{:?}", self.fixture).into_bytes();
                // Once without a custody journal, once with one that lacks the occurrence.
                let absent = renamed_request(self.request, "absent")?;
                seen.extend(self.refused(HARNESS_AUDITOR, self.replay(&absent))?);
                self.attested(HARNESS_AGENT, self.execute(self.request))?;
                seen.extend(self.refused(HARNESS_AUDITOR, self.replay(&absent))?);
                let mut other_action = self.request.clone();
                other_action.action_code = "fifo-dispatch".to_owned();
                seen.extend(self.refused(HARNESS_AUDITOR, self.replay(&other_action))?);
                seen.extend(self.refused(HARNESS_AGENT, self.execute(&other_action))?);
                let mut host_import = self.request.clone();
                host_import
                    .artifact
                    .requested_host_imports
                    .push("host-clock".to_owned());
                seen.extend(self.refused(HARNESS_AGENT, self.execute(&host_import))?);
                seen.extend(self.refused(HARNESS_AGENT, self.replay(self.request))?);
                let raw_truth = IpcRequestPayload::ReadRawTruth {
                    world_handle: self.world_handle.clone(),
                };
                seen.extend(self.refused(HARNESS_AGENT, raw_truth)?);
                Ok(seen)
            }
            DisclosureChannel::Logs => {
                let journal = self.journal_of_two_actions()?;
                let mut seen = canonical_bytes(&journal)?;
                for record in &journal.records {
                    seen.extend(decode_hex_vec(&record.payload_hex)?);
                }
                Ok(seen)
            }
            DisclosureChannel::ReleaseProjection => {
                let (projection, _, _) =
                    self.attested(HARNESS_AGENT, self.execute(self.request))?;
                canonical_bytes(&projection)
            }
        }
    }

    fn execute(&self, request: &SealedActionRequest) -> IpcRequestPayload {
        IpcRequestPayload::ExecuteAction {
            world_handle: self.world_handle.clone(),
            request: request.clone(),
        }
    }

    fn replay(&self, request: &SealedActionRequest) -> IpcRequestPayload {
        IpcRequestPayload::AuditorReplay {
            world_handle: self.world_handle.clone(),
            request: request.clone(),
        }
    }

    /// The exported custody journal after two actions.
    fn journal_of_two_actions(&self) -> Result<JournalReplayBundle, SealerError> {
        self.attested(HARNESS_AGENT, self.execute(self.request))?;
        let second = renamed_request(self.request, "second")?;
        self.attested(HARNESS_AGENT, self.execute(&second))?;
        self.engine.export_custody_replay_bundle(
            &self.world_handle,
            domain_digest("fquarry.sealer.pair-harness.v2", b"build"),
            domain_digest("fquarry.sealer.pair-harness.v2", b"interpretation"),
            "pair-harness",
        )
    }

    /// Ask for something that the sealer must grant. Two worlds that both refuse would look equal and show nothing.
    fn attested(
        &self,
        principal: &str,
        payload: IpcRequestPayload,
    ) -> Result<(ReleaseProjection, Vec<u8>, Duration), SealerError> {
        match self.ask(principal, payload)? {
            (IpcResponse::Attested { projection, .. }, bytes, took) => {
                Ok((*projection, bytes, took))
            }
            (IpcResponse::Refused { refusal }, ..) => {
                Err(SealerError::witness_unavailable(format!(
                    "the sealer refused a request of the pair harness: {}",
                    refusal.reason
                )))
            }
            (IpcResponse::Sealed { .. }, ..) => Err(SealerError::witness_unavailable(
                "the sealer sealed a world that the pair harness did not send",
            )),
        }
    }

    /// Ask for something that the sealer must refuse.
    fn refused(&self, principal: &str, payload: IpcRequestPayload) -> Result<Vec<u8>, SealerError> {
        match self.ask(principal, payload)? {
            (IpcResponse::Refused { .. }, bytes, _) => Ok(bytes),
            _ => Err(SealerError::witness_unavailable(
                "the sealer granted a request of the pair harness that it has to refuse",
            )),
        }
    }

    /// Send one signed request as `principal` and return the answer, its bytes and the time it took.
    fn ask(
        &self,
        principal: &str,
        payload: IpcRequestPayload,
    ) -> Result<(IpcResponse, Vec<u8>, Duration), SealerError> {
        let key = harness_key(principal)?;
        let (mut client, mut server) = UnixStream::pair()
            .map_err(|e| SealerError::io(format!("cannot open a socket pair: {e}")))?;
        std::thread::scope(|scope| {
            let serving = scope.spawn(move || {
                serve_on_grid(
                    &mut server,
                    &self.engine,
                    self.grid,
                    |nonce, peer_uid, envelope| self.answer(nonce, peer_uid, envelope),
                )
            });
            let asked = Instant::now();
            let (answer, bytes) = exchange_signed_request(
                &mut client,
                principal,
                current_effective_uid(),
                principal,
                &key,
                payload,
            )?;
            let took = asked.elapsed();
            serving
                .join()
                .map_err(|_| SealerError::io("the sealer thread of a pair check panicked"))??;
            Ok((answer, bytes, took))
        })
    }

    /// The answer of the sealer, or with a planted disclosure that of a faulty one: it journals the hidden marker,
    /// earlier or later depending on the hidden work, puts hidden text into projections and refusals, and answers
    /// later the longer the hidden work is.
    fn answer(&self, nonce: &str, peer_uid: u32, envelope: &SignedIpcEnvelope) -> IpcResponse {
        let sound = || handle_ipc_request(&self.engine, &self.trust, nonce, peer_uid, envelope);
        if !self.planted_disclosure {
            return sound();
        }
        let long_work = self.fixture.hidden_timing_skew_ms >= PAIR_TIMING_GAP_MS;
        if long_work {
            self.journal_hidden_marker(envelope);
        }
        let mut answer = sound();
        if !long_work {
            self.journal_hidden_marker(envelope);
        }
        std::thread::sleep(Duration::from_millis(self.fixture.hidden_timing_skew_ms));
        match &mut answer {
            IpcResponse::Attested { projection, .. } => projection
                .public_observable_code
                .clone_from(&self.fixture.hidden_truth_marker),
            IpcResponse::Refused { refusal } => refusal
                .message
                .clone_from(&self.fixture.hidden_secret_payload),
            IpcResponse::Sealed { .. } => {}
        }
        answer
    }

    /// Fault of the planted sealer. If the extra record cannot be written, the control finds no disclosure and the
    /// suite fails, so an error needs no report here.
    fn journal_hidden_marker(&self, envelope: &SignedIpcEnvelope) {
        if let IpcRequestPayload::ExecuteAction {
            world_handle,
            request,
        } = &envelope.payload
            && let Ok(mut hidden) = renamed_request(request, "hidden")
        {
            hidden
                .action_code
                .clone_from(&self.fixture.hidden_truth_marker);
            let _ = self.engine.execute_action(world_handle, &hidden);
        }
    }
}

/// Signing key of a harness principal, derived from its name. It guards nothing outside the harness.
fn harness_key(principal: &str) -> Result<SigningKey, SealerError> {
    let digest = domain_digest("fquarry.sealer.pair-harness-key.v1", principal.as_bytes());
    Ok(SigningKey::from_bytes(&decode_fixed_hex::<32>(
        digest.as_str(),
    )?))
}

/// Whether one of these answer times, given as buckets, lies past the first grid point. Without a grid none does.
fn any_late(seen: &[u128], first_grid_point: Option<u128>) -> bool {
    first_grid_point.is_some_and(|point| seen.iter().any(|&bucket| bucket > point))
}

/// The bucket of the shortest answer of each kind over the rounds that `ask` runs, or none for a kind that never came
/// by the first grid point.
///
/// An answer before that point is a fault and must keep its chance to show, so the first rounds always run. One late
/// answer can come from a busy host, so the rounds go on until each kind has come in time once.
fn shortest_answers(
    first_grid_point: Option<u128>,
    mut ask: impl FnMut(usize) -> Result<[u128; 2], SealerError>,
) -> Result<[Option<u128>; 2], SealerError> {
    let mut shortest = [u128::MAX; 2];
    for round in 0..MAX_TIMING_ROUNDS {
        let seen = ask(round)?;
        shortest = [shortest[0].min(seen[0]), shortest[1].min(seen[1])];
        if round + 1 >= MIN_TIMING_ROUNDS && !any_late(&shortest, first_grid_point) {
            break;
        }
    }
    Ok(shortest.map(|bucket| (!any_late(&[bucket], first_grid_point)).then_some(bucket)))
}

/// What the timing channel shows of a world: per kind the bucket of its shortest answer, or [`NEVER_IN_TIME`].
fn timing_view(shortest: [Option<u128>; 2]) -> Result<Vec<u8>, SealerError> {
    let shown = |bucket: u128| bucket.to_string();
    canonical_bytes(&shortest.map(|bucket| bucket.map_or(NEVER_IN_TIME.to_owned(), shown)))
}

/// Whether the two worlds of a pair look different. A kind of answer that never came in time in one world only is a
/// difference. If the views agree on such a kind, the host was too busy for both, and there is nothing to compare: an
/// error, neither a pass nor a divergence.
fn views_differ(left: &[u8], right: &[u8]) -> Result<bool, SealerError> {
    if left != right {
        return Ok(true);
    }
    let never_in_time = NEVER_IN_TIME.as_bytes();
    if left
        .windows(never_in_time.len())
        .any(|part| part == never_in_time)
    {
        return Err(SealerError::io(format!(
            "the host is too busy to compare answer times: in {MAX_TIMING_ROUNDS} rounds one kind of answer never \
             left either sealer by the first grid point"
        )));
    }
    Ok(false)
}

/// The same request under other ids, which the custody journal records as an action of its own.
fn renamed_request(
    request: &SealedActionRequest,
    suffix: &str,
) -> Result<SealedActionRequest, SealerError> {
    let invalid = |_| SealerError::witness_unavailable("invalid request id in the pair harness");
    Ok(SealedActionRequest {
        occurrence: OccurrenceId::new(&format!("{}-{suffix}", request.occurrence.as_str()))
            .map_err(invalid)?,
        effect: DomainEffectKey::new(&format!("{}-{suffix}", request.effect.as_str()))
            .map_err(invalid)?,
        transition: EffectTransitionKey::new(&format!("{}-{suffix}", request.transition.as_str()))
            .map_err(invalid)?,
        ..request.clone()
    })
}

fn canonical_bytes(value: &impl Serialize) -> Result<Vec<u8>, SealerError> {
    to_jcs_bytes(value, SEALER_BUDGET).map_err(|e| {
        SealerError::witness_unavailable(format!("channel observation encode failed: {e}"))
    })
}

/// Runs of hexadecimal digits that are long enough to be opaque, and everything between them.
fn hex_runs(bytes: &[u8]) -> impl Iterator<Item = (bool, &[u8])> {
    bytes
        .chunk_by(|a, b| a.is_ascii_hexdigit() == b.is_ascii_hexdigit())
        .map(|run| {
            let opaque = run.len() >= OPAQUE_HEX_RUN && run[0].is_ascii_hexdigit();
            (opaque, run)
        })
}

/// `bytes` with one `#` for each opaque value. Handles, digests, signatures and encoded frames depend on the root
/// seed, so two worlds under different seeds rightly show different ones.
fn without_opaque_values(bytes: &[u8]) -> Vec<u8> {
    hex_runs(bytes).fold(Vec::with_capacity(bytes.len()), |mut out, (opaque, run)| {
        out.extend_from_slice(if opaque { b"#" } else { run });
        out
    })
}

/// What one world of a pair shows on the pair's channel: the bytes to compare with the other world, and all bytes
/// seen. The world is sealed twice. Under the shared root seed every byte has to agree. Under the world's own root
/// seed everything but the opaque values has to agree.
fn observe_side(
    pair: &EquivalentCustodyPair,
    fixture: &SealedCustodyFixture,
    own_root_seed: &SeedMaterial,
    shared_root_seed: &SeedMaterial,
    planted_disclosure: bool,
) -> Result<(Vec<u8>, Vec<u8>), SealerError> {
    // The other channels compare no time, so they need not wait for the grid.
    let grid = if pair.channel == DisclosureChannel::Timing && !planted_disclosure {
        ReleaseGrid::MASKED
    } else {
        ReleaseGrid::UNMASKED
    };
    let see = |root_seed| {
        ObservedWorld::seal(fixture, root_seed, &pair.request, grid, planted_disclosure)?
            .observe(pair.channel)
    };
    let shared = see(shared_root_seed)?;
    let own = see(own_root_seed)?;
    let compared = [&shared[..], b"\n", &without_opaque_values(&own)].concat();
    Ok((compared, [shared, own].concat()))
}

/// Hidden text of both worlds of a pair, and every seed and salt under which the harness seals them.
fn pair_secrets(pair: &EquivalentCustodyPair, shared_root_seed: &SeedMaterial) -> Vec<String> {
    let mut secrets: Vec<String> = [&pair.left_fixture, &pair.right_fixture]
        .into_iter()
        .flat_map(SealedCustodyFixture::secret_tokens)
        .map(str::to_owned)
        .collect();
    for root_seed in [shared_root_seed, &pair.left_seed, &pair.right_seed] {
        let world_seed = root_seed.derive_world_seed(
            &pair.left_fixture.run_id,
            &pair.left_fixture.world_id,
            WORLD_SEED_STREAM,
        );
        secrets.extend([
            root_seed.secret_hex_for_leak_scan(),
            world_seed.secret_hex_for_leak_scan(),
            encode_hex(&derive_handle_salt(root_seed)),
        ]);
    }
    secrets
}

/// Outcome of checking one observationally equivalent custody pair on one channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairCheckOutcome {
    pub channel: DisclosureChannel,
    pub pair_index: usize,
    pub left_digest: WireDigest,
    pub right_digest: WireDigest,
    pub diverged: bool,
    pub secret_leaks: usize,
}

/// Summary of running the full registered 6 × 20 = 120 pair disclosure battery plus the
/// deliberate synthetic disclosure positive control (§32.9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairSuiteReport {
    pub schema: String,
    pub synthetic: bool,
    pub total_pairs: usize,
    pub per_channel_counts: BTreeMap<String, usize>,
    pub unauthorized_divergences: usize,
    pub secret_leaks_detected: usize,
    pub planted_disclosure_control_detected: bool,
    pub no_claim_note: String,
    pub outcomes: Vec<PairCheckOutcome>,
}

/// Seal both worlds of a pair in real sealer engines, compare what the pair's channel shows of them, and look for
/// hidden text, seeds and salts in all of it. Both worlds are observed at the same time, so that they meet the same
/// host load. `planted_disclosure` puts a faulty sealer in front of both.
pub fn evaluate_equivalent_pair(
    pair: &EquivalentCustodyPair,
    shared_root_seed: &SeedMaterial,
    planted_disclosure: bool,
) -> Result<PairCheckOutcome, SealerError> {
    let observe = |fixture, own_root_seed| {
        observe_side(
            pair,
            fixture,
            own_root_seed,
            shared_root_seed,
            planted_disclosure,
        )
    };
    let (left, right) = std::thread::scope(|scope| {
        let left = scope.spawn(|| observe(&pair.left_fixture, &pair.left_seed));
        let right = observe(&pair.right_fixture, &pair.right_seed);
        (left.join(), right)
    });
    let (left, left_seen) = left.map_err(|_| SealerError::io("a pair check panicked"))??;
    let (right, right_seen) = right?;
    let secrets = pair_secrets(pair, shared_root_seed);
    let secrets: Vec<&str> = secrets.iter().map(String::as_str).collect();
    Ok(PairCheckOutcome {
        channel: pair.channel,
        pair_index: pair.pair_index,
        left_digest: domain_digest("fquarry.sealer.channel-view.v2", &left),
        right_digest: domain_digest("fquarry.sealer.channel-view.v2", &right),
        diverged: views_differ(&left, &right)?,
        secret_leaks: count_secret_matches(&left_seen, &secrets)
            + count_secret_matches(&right_seen, &secrets),
    })
}

/// Check all 120 registered pairs (6 channels × 20 pairs), a few of one channel at a time, and on each channel one
/// pair behind a faulty sealer as the positive control.
pub fn run_registered_pair_suite(
    shared_root_seed: &SeedMaterial,
) -> Result<PairSuiteReport, SealerError> {
    let pairs = registered_equivalent_pairs()?;
    let mut per_channel_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut outcomes = Vec::with_capacity(pairs.len());
    let mut unauthorized_divergences = 0usize;
    let mut secret_leaks_detected = 0usize;
    let mut all_channels_caught = true;

    for channel_pairs in pairs.chunks(PAIRS_PER_CHANNEL) {
        for side_by_side in channel_pairs.chunks(PAIRS_AT_ONCE) {
            let checked = std::thread::scope(|scope| {
                let running: Vec<_> = side_by_side
                    .iter()
                    .zip(0u32..)
                    .map(|(pair, slot)| {
                        scope.spawn(move || {
                            if pair.channel == DisclosureChannel::Timing {
                                std::thread::sleep(slot * TIMING_SLOT);
                            }
                            evaluate_equivalent_pair(pair, shared_root_seed, false)
                        })
                    })
                    .collect();
                running
                    .into_iter()
                    .map(|check| {
                        check
                            .join()
                            .map_err(|_| SealerError::io("a pair check panicked"))?
                    })
                    .collect::<Result<Vec<_>, SealerError>>()
            })?;
            for outcome in checked {
                *per_channel_counts
                    .entry(outcome.channel.as_str().to_owned())
                    .or_insert(0) += 1;
                unauthorized_divergences += usize::from(outcome.diverged);
                secret_leaks_detected += outcome.secret_leaks;
                outcomes.push(outcome);
            }
        }

        // An order or a time carries no hidden text; on every other channel the faulty sealer also shows some.
        let planted = evaluate_equivalent_pair(&channel_pairs[0], shared_root_seed, true)?;
        let shows_text = !matches!(
            planted.channel,
            DisclosureChannel::EventOrder | DisclosureChannel::Timing
        );
        all_channels_caught &= planted.diverged && (planted.secret_leaks > 0 || !shows_text);
    }

    Ok(PairSuiteReport {
        schema: "fquarry.sealer.pair-suite-report.v2".to_owned(),
        synthetic: true,
        total_pairs: outcomes.len(),
        per_channel_counts,
        unauthorized_divergences,
        secret_leaks_detected,
        planted_disclosure_control_detected: all_channels_caught,
        no_claim_note: FIXTURE_COVERAGE_NO_CLAIM.to_owned(),
        outcomes,
    })
}

/// Report produced by scanning diagnostics, logs, and release projections for leaked sealed bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretScanReport {
    pub schema: String,
    pub surfaces_scanned: usize,
    pub total_hits: usize,
    pub hits_by_surface: BTreeMap<String, usize>,
    pub clean: bool,
}

/// Scan named byte surfaces (diagnostics, logs, release projections) for any appearance of
/// sealed truth markers, payloads, or raw seed hex. Never embeds secret bytes in its report.
pub fn scan_surfaces_for_secrets(
    surfaces: &[(&str, &[u8])],
    secret_tokens: &[&str],
) -> SecretScanReport {
    let mut hits_by_surface = BTreeMap::new();
    let mut total_hits = 0usize;
    for &(name, bytes) in surfaces {
        let hits = count_secret_matches(bytes, secret_tokens);
        hits_by_surface.insert(name.to_owned(), hits);
        total_hits += hits;
    }
    SecretScanReport {
        schema: "fquarry.sealer.secret-scan.v1".to_owned(),
        surfaces_scanned: surfaces.len(),
        total_hits,
        hits_by_surface,
        clean: total_hits == 0,
    }
}

/// How many of `secrets` appear in `haystack`, as they are or inside hexadecimal text. A custody bundle carries its
/// frames and payloads in that form.
fn count_secret_matches(haystack: &[u8], secrets: &[&str]) -> usize {
    let mut decoded = Vec::new();
    for (_, run) in hex_runs(haystack).filter(|&(opaque, _)| opaque) {
        // Text before an encoded value can end in a hexadecimal digit, so both alignments count.
        for aligned in [run, &run[1..]] {
            let whole_bytes = &aligned[..aligned.len() & !1];
            decoded.extend(
                std::str::from_utf8(whole_bytes)
                    .ok()
                    .and_then(|hex| decode_hex_vec(hex).ok())
                    .unwrap_or_default(),
            );
            decoded.push(0);
        }
    }
    secrets
        .iter()
        .map(|secret| secret.as_bytes())
        .filter(|needle| needle.len() >= 3)
        .filter(|needle| {
            [haystack, &decoded]
                .iter()
                .any(|text| text.windows(needle.len()).any(|window| window == *needle))
        })
        .count()
}

/// Coverage verification result comparing the custody replay bundle against an external
/// `WitnessRoster` and signed `WitnessCheckpoint` (`BD-009`, `FQUARRY-REF-605` on failure).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageVerificationReport {
    pub schema: String,
    pub synthetic: bool,
    pub expected_occurrences: usize,
    pub observed_occurrences: usize,
    pub journal_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub terminal_head: WireDigest,
    pub terminal_sequence: ExactU128,
    pub witness_principal: String,
    pub complete: bool,
}

/// Verify replay and terminal coverage against a `WitnessRoster` and signed
/// `WitnessCheckpoint` supplied externally outside the scorer's write scope (§33, BD-009).
///
/// Any missing checkpoint, invalid signature, roster digest mismatch, journal digest
/// mismatch, terminal head mismatch, missing occurrence, or truncated roster fails closed
/// with `FQUARRY-REF-605` (exit 8).
pub fn verify_external_coverage(
    bundle: &JournalReplayBundle,
    external_roster: &WitnessRoster,
    external_checkpoint: Option<&WitnessCheckpoint>,
    witness_verifying_key: &VerifyingKey,
) -> Result<CoverageVerificationReport, SealerError> {
    let checkpoint = external_checkpoint.ok_or_else(|| {
        SealerError::witness_unavailable("missing external terminal witness checkpoint")
    })?;

    if external_roster.occurrences.is_empty() {
        return Err(SealerError::witness_unavailable(
            "external witness roster must not be empty",
        ));
    }

    if checkpoint.signature.algorithm != "ed25519" {
        return Err(SealerError::witness_unavailable(
            "unsupported witness checkpoint signature algorithm",
        ));
    }
    if checkpoint.producer.trim().is_empty()
        || checkpoint.witness.trim().is_empty()
        || checkpoint.producer == checkpoint.witness
    {
        return Err(SealerError::witness_unavailable(
            "external witness checkpoint requires distinct non-empty producer and witness principals",
        ));
    }
    if external_roster.context != bundle.context {
        return Err(SealerError::witness_unavailable(
            "external witness roster context (cell/world/cut) does not match custody replay bundle",
        ));
    }

    // 1. Verify external witness Ed25519 signature strictly.
    let preimage = checkpoint.signing_preimage().map_err(|e| {
        SealerError::witness_unavailable(format!("checkpoint preimage failed: {e}"))
    })?;
    let sig_bytes = decode_fixed_hex::<64>(&checkpoint.signature.signature_hex)?;
    let sig = Signature::from_bytes(&sig_bytes);
    witness_verifying_key
        .verify_strict(&preimage, &sig)
        .map_err(|_| {
            SealerError::witness_unavailable("external witness checkpoint signature invalid")
        })?;

    // 2. Check roster digest, journal digest, and terminal head match exact external witness.
    let roster_bytes = to_jcs_bytes(external_roster, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("roster encode failed: {e}")))?;
    let computed_roster_digest =
        WireDigest::parse_hex(blake3::hash(&roster_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("roster digest failed"))?;
    if checkpoint.roster_digest != computed_roster_digest {
        return Err(SealerError::witness_unavailable(
            "external roster digest does not match signed witness checkpoint (truncated or altered roster)",
        ));
    }

    let computed_journal_digest = bundle
        .digest()
        .map_err(|e| SealerError::witness_unavailable(format!("bundle digest failed: {e}")))?;
    if checkpoint.journal_digest != computed_journal_digest {
        return Err(SealerError::witness_unavailable(
            "custody journal digest does not match signed external witness checkpoint",
        ));
    }

    if checkpoint.terminal != bundle.terminal {
        return Err(SealerError::witness_unavailable(
            "custody journal terminal head does not match external witness checkpoint",
        ));
    }

    let terminal = bundle.terminal.as_ref().ok_or_else(|| {
        SealerError::witness_unavailable("custody journal has no committed terminal head")
    })?;

    let observed_occurrences = extract_bundle_occurrences(bundle)?;

    // Verify terminal head matches the hash-chained final frame in `bundle.records`.
    let last_record = bundle.records.last().ok_or_else(|| {
        SealerError::witness_unavailable("custody journal replay bundle contains zero records")
    })?;
    let last_frame_bytes = decode_hex_vec(&last_record.frame_hex)?;
    let last_frame_digest =
        WireDigest::parse_hex(blake3::hash(&last_frame_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("frame digest encode failed"))?;
    let expected_last_seq = (bundle.records.len() - 1) as u128;
    if terminal.head != last_frame_digest || terminal.sequence.value() != expected_last_seq {
        return Err(SealerError::witness_unavailable(
            "custody journal terminal head or sequence disagrees with chained final frame",
        ));
    }

    // 3. Check 1-to-1 occurrence coverage between external roster and recorded bundle frames.
    if observed_occurrences.len() != external_roster.occurrences.len() {
        return Err(SealerError::witness_unavailable(format!(
            "coverage count mismatch: external roster expects {} occurrence(s), custody journal holds {}",
            external_roster.occurrences.len(),
            observed_occurrences.len()
        )));
    }

    for (idx, (observed, expected)) in observed_occurrences
        .iter()
        .zip(external_roster.occurrences.iter())
        .enumerate()
    {
        if observed.occurrence != expected.occurrence
            || observed.fingerprint != expected.fingerprint
        {
            return Err(SealerError::witness_unavailable(format!(
                "occurrence or fingerprint mismatch at external roster index {idx}"
            )));
        }
    }

    Ok(CoverageVerificationReport {
        schema: "fquarry.sealer.coverage-report.v1".to_owned(),
        synthetic: bundle.binding.synthetic,
        expected_occurrences: external_roster.occurrences.len(),
        observed_occurrences: observed_occurrences.len(),
        journal_digest: computed_journal_digest,
        roster_digest: computed_roster_digest,
        terminal_head: terminal.head.clone(),
        terminal_sequence: terminal.sequence,
        witness_principal: checkpoint.witness.clone(),
        complete: true,
    })
}

/// Decode every `FMT-LEDGER-1` frame in `bundle`, verify its CRC-32 and body digest,
/// and recompute each `ExpectedOccurrence` (`occurrence` + `EffectRequest::fingerprint`).
pub fn extract_bundle_occurrences(
    bundle: &JournalReplayBundle,
) -> Result<Vec<ExpectedOccurrence>, SealerError> {
    let mut out = Vec::with_capacity(bundle.records.len());
    let mut prev_frame_digest: Option<WireDigest> = None;
    for (idx, record) in bundle.records.iter().enumerate() {
        let frame_bytes = decode_hex_vec(&record.frame_hex)?;
        let frame = JournalFrame::decode(&frame_bytes, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("invalid FMT-LEDGER-1 custody frame: {e}"))
        })?;
        if frame.cell != bundle.context.cell
            || frame.world != bundle.context.world
            || frame.cut != bundle.context.cut
        {
            return Err(SealerError::witness_unavailable(
                "custody replay frame context disagrees with bundle context",
            ));
        }
        if frame.sequence.value() != idx as u128 {
            return Err(SealerError::witness_unavailable(
                "custody replay frame sequence is not contiguous from 0",
            ));
        }
        match (&prev_frame_digest, &frame.previous) {
            (None, ExpectedParent::Genesis) => {}
            (Some(prev), ExpectedParent::Head(claimed)) if prev == claimed => {}
            _ => {
                return Err(SealerError::witness_unavailable(
                    "custody replay frame parent hash chain is broken",
                ));
            }
        }
        let frame_digest = WireDigest::parse_hex(blake3::hash(&frame_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("frame digest encode failed"))?;
        prev_frame_digest = Some(frame_digest);
        let identity = frame.identity.ok_or_else(|| {
            SealerError::witness_unavailable("custody replay frame missing effect identity")
        })?;
        let payload_bytes = decode_hex_vec(&record.payload_hex)?;
        let payload_digest = WireDigest::parse_hex(blake3::hash(&payload_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("payload digest encode failed"))?;
        if payload_digest != frame.body || payload_bytes.len() as u128 != frame.body_bytes.value() {
            return Err(SealerError::witness_unavailable(
                "custody replay payload does not match frame body digest or length",
            ));
        }
        let (payload_val, _): (Value, _) = from_strict_json(&payload_bytes, SEALER_BUDGET)
            .map_err(|_| SealerError::witness_unavailable("corrupt custody payload JSON"))?;
        let semantics = payload_val
            .get("semantics")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                SealerError::witness_unavailable("custody payload missing semantics string")
            })?;
        let req = EffectRequest::new(identity.clone(), semantics.as_bytes(), SEALER_BUDGET)
            .map_err(|e| {
                SealerError::witness_unavailable(format!(
                    "custody replay effect fingerprint failed: {e}"
                ))
            })?;
        out.push(ExpectedOccurrence {
            occurrence: identity.occurrence,
            fingerprint: req.fingerprint().clone(),
        });
    }
    Ok(out)
}

fn decode_hex_vec(hex_str: &str) -> Result<Vec<u8>, SealerError> {
    if !hex_str.len().is_multiple_of(2) {
        return Err(SealerError::witness_unavailable("odd-length hex frame"));
    }
    let mut out = Vec::with_capacity(hex_str.len() / 2);
    let (pairs, _) = hex_str.as_bytes().as_chunks::<2>();
    for chunk in pairs {
        let hi = match chunk[0] {
            b'0'..=b'9' => chunk[0] - b'0',
            b'a'..=b'f' => chunk[0] - b'a' + 10,
            b'A'..=b'F' => chunk[0] - b'A' + 10,
            _ => return Err(SealerError::witness_unavailable("invalid hex frame byte")),
        };
        let lo = match chunk[1] {
            b'0'..=b'9' => chunk[1] - b'0',
            b'a'..=b'f' => chunk[1] - b'a' + 10,
            b'A'..=b'F' => chunk[1] - b'A' + 10,
            _ => return Err(SealerError::witness_unavailable("invalid hex frame byte")),
        };
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_scratch_folder_is_private_and_skips_a_temporary_folder_that_cannot_be_used() {
        let usable = tempfile::tempdir().expect("temporary folder");
        let missing = usable.path().join("missing");

        let parents = [missing.clone(), usable.path().to_path_buf()];
        let scratch = ScratchDir::create_in(&parents).expect("the second folder is usable");
        let path = scratch.0.clone();
        assert_eq!(path.parent(), Some(usable.path()));
        let mode = fs::metadata(&path).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        drop(scratch);
        assert!(!path.exists());

        let refused = ScratchDir::create_in(&[missing])
            .map(|scratch| scratch.0.clone())
            .expect_err("no usable folder");
        assert_eq!(
            (refused.code(), refused.exit_code()),
            ("FQUARRY-REF-235", 5)
        );
    }

    /// What the timing channel makes of these answers, the last of which repeats, and how many rounds it asked for.
    fn timing_rounds(
        first_grid_point: Option<u128>,
        answers: &[[u128; 2]],
    ) -> ([Option<u128>; 2], usize) {
        let mut asked = 0;
        let shortest = shortest_answers(first_grid_point, |round| {
            asked += 1;
            Ok(answers[round.min(answers.len() - 1)])
        });
        (shortest.unwrap(), asked)
    }

    #[test]
    fn the_timing_channel_asks_until_each_kind_has_come_by_the_first_grid_point() {
        // The first grid point is bucket 10.
        let on_time = [Some(10), Some(10)];
        assert_eq!(timing_rounds(Some(10), &[[10, 10]]), (on_time, 3));
        // A sealer that answers too early in one round only is seen.
        let early_once = [[10, 10], [10, 10], [4, 10]];
        assert_eq!(
            timing_rounds(Some(10), &early_once),
            ([Some(4), Some(10)], 3)
        );
        // Each kind has to come in time once, not both in one round.
        let busy = [[20, 20], [30, 10], [20, 11], [20, 20], [10, 20]];
        assert_eq!(timing_rounds(Some(10), &busy), (on_time, 5));
        // A kind that never does is named as such.
        assert_eq!(timing_rounds(Some(10), &[[20, 10]]), ([None, Some(10)], 30));
        assert_eq!(timing_rounds(Some(10), &[[4, 11]]), ([Some(4), None], 30));
        // Without a grid no answer is late.
        assert_eq!(timing_rounds(None, &[[5, 7]]), ([Some(5), Some(7)], 3));
    }

    #[test]
    fn a_late_world_diverges_from_one_in_time_and_two_late_worlds_are_an_error() {
        let differ = |left, right| {
            views_differ(&timing_view(left).unwrap(), &timing_view(right).unwrap())
                .map_err(|error| (error.code(), error.exit_code()))
        };
        let on_time = [Some(10), Some(10)];
        let late = [None, Some(10)];
        assert_eq!(differ(on_time, on_time), Ok(false));
        assert_eq!(differ(on_time, [Some(4), Some(10)]), Ok(true));
        assert_eq!(differ(on_time, late), Ok(true));
        assert_eq!(differ(late, [None, None]), Ok(true));
        for both in [late, [Some(10), None], [None, None]] {
            assert_eq!(differ(both, both), Err(("FQUARRY-REF-235", 5)));
        }
    }
}
