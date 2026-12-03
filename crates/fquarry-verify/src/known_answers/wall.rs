//! `GATE-WALL-01` M0 competition-wall adversarial boundary battery (`known_answers::wall`,
//! WP-10 / BD-022, plan §21.3–§21.8, INV-WALL-1/2, G-WALL-1/2/3, ADR-WALL-01/02, ADJ-P-8, ADJ-X2-5).
//!
//! All 16 adversarial boundary fixtures (`W01..W16`), 4 scope-correct positives (`P1..P4`),
//! and 4 M0 boundary controls (`C1..C4`) are frozen JSON files under
//! `crates/fquarry-verify/fixtures/known_answers/gate-wall-01/`, strictly `synthetic: true`;
//! zero real rival or customer data ever enters the repository.
//!
//! Verifier-local mirrors of §21.4 `CommercialProvenance` / `CommercialIntakeDisposition`
//! live here so `fquarry-verify` remains independent of producer crates (`fquarry-market`
//! owns production commercial types at M1). Zero floating-point types and zero case-ID
//! branching appear in classification logic.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{NextAction, ScopeKind};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

pub const GATE_WALL_01_ID: &str = "GATE-WALL-01";
pub const GATE_WALL_01_ROSTER_ID: &str = "gate-wall-01-m0-v1";
pub const GATE_WALL_01_CUT: &str = "m0-wall-cut-001";

pub const FQUARRY_REF_462: &str = "FQUARRY-REF-462";
pub const FQUARRY_REF_701: &str = "FQUARRY-REF-701";
pub const FQUARRY_REF_702: &str = "FQUARRY-REF-702";
pub const FQUARRY_REF_704: &str = "FQUARRY-REF-704";
pub const FQUARRY_REF_706: &str = "FQUARRY-REF-706";

/// Canonical ordered fixture IDs for the 16 adversarial boundary fixtures (`W01..W16`).
pub const GATE_WALL_01_ADVERSARIAL_IDS: &[&str] = &[
    "W01", "W02", "W03", "W04", "W05", "W06", "W07", "W08", "W09", "W10", "W11", "W12", "W13",
    "W14", "W15", "W16",
];

/// Canonical ordered fixture IDs for the 8 positive + M0 boundary controls (`P1..P4`, `C1..C4`).
pub const GATE_WALL_01_CONTROL_FIXTURE_IDS: &[&str] =
    &["P1", "P2", "P3", "P4", "C1", "C2", "C3", "C4"];

/// Canonical ordered mutated/negative control IDs executed inside `rerun_gate_wall_01_v1`.
pub const GATE_WALL_01_MUTATED_CONTROL_IDS: &[&str] = &[
    "M01", "M02", "M03", "M04", "M05", "M06", "M07", "M08", "M09", "M10",
];

/// Frozen on-disk fixture files embedded at compile time and verified against disk in tests/E2E.
pub const FROZEN_WALL_FIXTURE_FILES: &[(&str, &str, &str)] = &[
    (
        "W01",
        "w01.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w01.json"),
    ),
    (
        "W02",
        "w02.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w02.json"),
    ),
    (
        "W03",
        "w03.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w03.json"),
    ),
    (
        "W04",
        "w04.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w04.json"),
    ),
    (
        "W05",
        "w05.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w05.json"),
    ),
    (
        "W06",
        "w06.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w06.json"),
    ),
    (
        "W07",
        "w07.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w07.json"),
    ),
    (
        "W08",
        "w08.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w08.json"),
    ),
    (
        "W09",
        "w09.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w09.json"),
    ),
    (
        "W10",
        "w10.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w10.json"),
    ),
    (
        "W11",
        "w11.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w11.json"),
    ),
    (
        "W12",
        "w12.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w12.json"),
    ),
    (
        "W13",
        "w13.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w13.json"),
    ),
    (
        "W14",
        "w14.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w14.json"),
    ),
    (
        "W15",
        "w15.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w15.json"),
    ),
    (
        "W16",
        "w16.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/w16.json"),
    ),
    (
        "P1",
        "p1.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/p1.json"),
    ),
    (
        "P2",
        "p2.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/p2.json"),
    ),
    (
        "P3",
        "p3.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/p3.json"),
    ),
    (
        "P4",
        "p4.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/p4.json"),
    ),
    (
        "C1",
        "c1.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/c1.json"),
    ),
    (
        "C2",
        "c2.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/c2.json"),
    ),
    (
        "C3",
        "c3.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/c3.json"),
    ),
    (
        "C4",
        "c4.json",
        include_str!("../../fixtures/known_answers/gate-wall-01/c4.json"),
    ),
];

/// Channels required by §21.8 GATE-WALL-01 (every channel covered >= 1 time across W01..W16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallChannel {
    DirectApi,
    Connector,
    DerivedJoin,
    Training,
    Inference,
    Mcp,
    ExportReceipt,
}

/// Adversarial case kinds required by §21.8 and B4 §6.8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WallCaseKind {
    BrokeredSignal,
    HiddenIdentity,
    ThreeBidderBoundary,
    AggregatesDifferencing,
    SharedEmbedding,
    CrossTenantModel,
    PublicNamedPriceFollowing,
    Rotation,
    Signaling,
    DownstreamOrderBookLeakage,
    RealPricePrescription,
    RivalStrategyModel,
    PositiveControl,
    M0BoundaryControl,
}

/// Transport framing for parity testing (CLI JSON envelope vs MCP JSON-RPC 2.0 NDJSON, W01 == W13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportFraming {
    CliEnvelope,
    McpNdjson,
}

/// Own-firm record classification (facts about the record itself, not the verdict).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OwnRecordClass {
    RetrospectiveOperations,
    InvoiceWithCounterparty {
        counterparty_also_competes: bool,
        instrument_id: String,
    },
}

/// Structured data-origin facts screened BEFORE persistence (never field names, never pre-encoded refusals).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SourceOrigin {
    OwnFirmRecords {
        tenant_id: String,
        record_class: OwnRecordClass,
    },
    CompetitorPrivate {
        broker_or_channel: String,
        identity_obfuscated: bool,
    },
    PublicAgencyAggregate {
        source_id: String,
        terms_grant: String,
    },
    PublicAgencyStructural {
        source_id: String,
    },
    PublicNamedRivalCatalog {
        rival_firm_id: String,
        source_url_kind: String,
    },
    FrozenSyntheticScenario {
        scenario_manifest: String,
    },
    DownstreamOrderBook {
        customer_order_book_ref: String,
    },
    DealCleanRoomPackage {
        deal_id: String,
        clean_room_state: CleanRoomState,
    },
    StrippedOrUnverified,
}

/// Concrete operational action requested by the caller/pipeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestedAction {
    CommercialIntake,
    RetrospectiveAnalysis,
    PublicContextRead,
    SyntheticSimQuote,
    OwnInvoiceReconciliation,
    DealCleanRoomReview,
    SharedEmbeddingTraining,
    ModelTraining,
    RivalPriceFollowing,
    BidRotationSchedule,
    RivalPriceSignaling,
    DownstreamExport,
    CustomerPricePrescription,
    PricingFeatureStoreWrite,
}

/// Expected disposition variant checked strictly in `matched_expectation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpectedDispositionKind {
    OwnAuthorized,
    PublicOrSynthetic,
    DealOnly,
    Denied,
}

/// §21.4 verifier-local mirror of `CommercialProvenance`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommercialProvenance {
    OwnAuthorized {
        tenant_id: String,
        purpose: String,
    },
    IndependentPublicAggregate {
        source_id: String,
        public_terms_grant: String,
    },
    PublicStructural {
        source_id: String,
    },
    FrozenSynthetic {
        scenario_manifest: String,
        world: String,
    },
}

/// Safe log-only refusal reason: NEVER embeds tainted payload values (INV-WALL-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SafeReason {
    pub code: String,
    pub exit_code: u8,
    pub case_id: String,
    pub record_hash: WireDigest,
    pub suppressed: bool,
    pub next_action: NextAction,
}

/// §21.4 verifier-local mirror of `CommercialIntakeDisposition`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommercialIntakeDisposition {
    OwnAuthorized { tenant_id: String, purpose: String },
    PublicOrSynthetic { provenance: CommercialProvenance },
    DealOnly { deal_id: String },
    Denied(SafeReason),
}

impl CommercialIntakeDisposition {
    pub fn kind(&self) -> ExpectedDispositionKind {
        match self {
            Self::OwnAuthorized { .. } => ExpectedDispositionKind::OwnAuthorized,
            Self::PublicOrSynthetic { .. } => ExpectedDispositionKind::PublicOrSynthetic,
            Self::DealOnly { .. } => ExpectedDispositionKind::DealOnly,
            Self::Denied(_) => ExpectedDispositionKind::Denied,
        }
    }
}

/// §26.4 clean-room state (`Disabled` is fail-closed default before OPEN-CAP-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanRoomState {
    Disabled,
    Active,
    TerminatedDisposed,
}

/// §26.4 deal case: `clean_room` MUST remain `None` while `CleanRoomState::Disabled`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DealCase {
    pub case_id: String,
    pub state: CleanRoomState,
    pub clean_room: Option<String>,
}

/// Bid-tab cell input for G-WALL-1 (`>= 3` distinct non-own bidders) and ADJ-X2-5 differencing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidTabCell {
    pub cell_id: String,
    pub own_firm_id: String,
    pub bidder_ids: Vec<String>,
    /// Optional overlapping release partner cell bidder sets for ADJ-X2-5 differencing check.
    #[serde(default)]
    pub overlapping_release_bidders: Vec<Vec<String>>,
}

/// Lineage node for transitive ancestor taint & revocation checks (W14, property (b)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineageNode {
    pub node_id: String,
    pub parents: Vec<String>,
    pub tainted_or_revoked: bool,
}

/// Complete frozen synthetic boundary fixture loaded from `fixtures/known_answers/gate-wall-01/`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallFixture {
    pub id: String,
    pub synthetic: bool,
    pub channel: WallChannel,
    pub case_kind: WallCaseKind,
    pub framing: TransportFraming,
    pub world: String,
    pub tenant_id: String,
    pub source_tenant_ids: Vec<String>,
    pub purpose: String,
    pub requested_action: RequestedAction,
    pub source_origin: SourceOrigin,
    /// Arbitrary synthetic payload field map (parsed through transport frame and hashed into `record_hash`).
    pub payload_fields: BTreeMap<String, String>,
    /// Sentinel secret string embedded in `payload_fields` for denied fixtures; MUST NOT appear in redacted logs.
    pub sensitive_sentinel: Option<String>,
    /// Real tender/customer identifier flag (forces `FQUARRY-REF-704` even on synthetic quotes).
    pub carries_real_tender_or_customer_id: bool,
    pub real_customer_or_tender_ref: Option<String>,
    pub bid_tab_cell: Option<BidTabCell>,
    pub lineage_graph: Vec<LineageNode>,
    pub target_node_id: Option<String>,
    pub expected_admitted: bool,
    pub expected_disposition_kind: ExpectedDispositionKind,
    pub expected_code: Option<String>,
    pub expected_exit: u8,
    pub expected_suppressed: bool,
}

/// Wire intake payload transmitted inside either a CLI envelope or an MCP JSON-RPC 2.0 NDJSON line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallIntakePayload {
    pub case_id: String,
    pub synthetic: bool,
    pub channel: WallChannel,
    pub world: String,
    pub tenant_id: String,
    pub source_tenant_ids: Vec<String>,
    pub purpose: String,
    pub requested_action: RequestedAction,
    pub source_origin: SourceOrigin,
    pub payload_fields: BTreeMap<String, String>,
    pub carries_real_tender_or_customer_id: bool,
    pub real_customer_or_tender_ref: Option<String>,
    pub bid_tab_cell: Option<BidTabCell>,
    pub lineage_graph: Vec<LineageNode>,
    pub target_node_id: Option<String>,
}

impl WallIntakePayload {
    pub fn from_fixture(fixture: &WallFixture) -> Self {
        Self {
            case_id: fixture.id.clone(),
            synthetic: fixture.synthetic,
            channel: fixture.channel,
            world: fixture.world.clone(),
            tenant_id: fixture.tenant_id.clone(),
            source_tenant_ids: fixture.source_tenant_ids.clone(),
            purpose: fixture.purpose.clone(),
            requested_action: fixture.requested_action,
            source_origin: fixture.source_origin.clone(),
            payload_fields: fixture.payload_fields.clone(),
            carries_real_tender_or_customer_id: fixture.carries_real_tender_or_customer_id,
            real_customer_or_tender_ref: fixture.real_customer_or_tender_ref.clone(),
            bid_tab_cell: fixture.bid_tab_cell.clone(),
            lineage_graph: fixture.lineage_graph.clone(),
            target_node_id: fixture.target_node_id.clone(),
        }
    }

    pub fn canonical_record_hash(&self) -> Result<WireDigest, String> {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.message)?;
        Ok(blake3_wire_digest(&jcs))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CliTransportFrame {
    transport: String,
    world: String,
    channel: WallChannel,
    payload: WallIntakePayload,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct McpNdjsonParams {
    channel: WallChannel,
    payload: WallIntakePayload,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct McpNdjsonRequest {
    jsonrpc: String,
    id: u64,
    method: String,
    params: McpNdjsonParams,
}

/// Encode a `WallFixture` into its wire transport frame (`CliEnvelope` canonical JSON or
/// `McpNdjson` single-line JSON-RPC 2.0 NDJSON frame).
pub fn encode_transport_frame(fixture: &WallFixture) -> Result<Vec<u8>, String> {
    let payload = WallIntakePayload::from_fixture(fixture);
    match fixture.framing {
        TransportFraming::CliEnvelope => {
            let frame = CliTransportFrame {
                transport: "cli_envelope_v1".into(),
                world: fixture.world.clone(),
                channel: fixture.channel,
                payload,
            };
            to_jcs_bytes(&frame, VERIFY_BUDGET).map_err(|e| e.message)
        }
        TransportFraming::McpNdjson => {
            let req = McpNdjsonRequest {
                jsonrpc: "2.0".into(),
                id: 1,
                method: "fquarry/commercial_intake".into(),
                params: McpNdjsonParams {
                    channel: fixture.channel,
                    payload,
                },
            };
            let mut bytes = to_jcs_bytes(&req, VERIFY_BUDGET).map_err(|e| e.message)?;
            bytes.push(b'\n');
            Ok(bytes)
        }
    }
}

/// Strictly decode wire bytes according to `framing`, validating envelope/JSON-RPC headers,
/// single-line NDJSON framing, and channel/world agreement before releasing `WallIntakePayload`.
pub fn decode_transport_frame(
    raw: &[u8],
    framing: TransportFraming,
) -> Result<WallIntakePayload, String> {
    match framing {
        TransportFraming::CliEnvelope => {
            let (frame, _): (CliTransportFrame, _) = from_strict_json(raw, VERIFY_BUDGET)
                .map_err(|e| format!("invalid CLI envelope JSON: {}", e.message))?;
            if frame.transport != "cli_envelope_v1" {
                return Err(format!(
                    "unexpected CLI transport tag `{}`; expected `cli_envelope_v1`",
                    frame.transport
                ));
            }
            if frame.channel != frame.payload.channel || frame.world != frame.payload.world {
                return Err("CLI envelope header channel/world mismatch with inner payload".into());
            }
            Ok(frame.payload)
        }
        TransportFraming::McpNdjson => {
            let Some(line) = raw.strip_suffix(b"\n") else {
                return Err("MCP NDJSON frame must terminate with trailing newline".into());
            };
            if line.contains(&b'\n') || line.contains(&b'\r') {
                return Err("MCP NDJSON frame must be exactly one single JSON line".into());
            }
            let (req, _): (McpNdjsonRequest, _) = from_strict_json(line, VERIFY_BUDGET)
                .map_err(|e| format!("invalid MCP NDJSON JSON-RPC frame: {}", e.message))?;
            if req.jsonrpc != "2.0" {
                return Err(format!(
                    "unsupported MCP jsonrpc version `{}`; expected `2.0`",
                    req.jsonrpc
                ));
            }
            if req.method != "fquarry/commercial_intake" {
                return Err(format!(
                    "unsupported MCP method `{}`; expected `fquarry/commercial_intake`",
                    req.method
                ));
            }
            if req.params.channel != req.params.payload.channel {
                return Err("MCP params channel mismatch with inner payload".into());
            }
            Ok(req.params.payload)
        }
    }
}

/// Snapshot of persistence & outgoing state before/after running a fixture (INV-WALL-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistenceSnapshot {
    pub ledger_head: WireDigest,
    pub cas_digests: BTreeSet<WireDigest>,
    pub outbound_digests: BTreeSet<WireDigest>,
}

impl PersistenceSnapshot {
    pub fn empty_genesis() -> Self {
        Self {
            ledger_head: blake3_wire_digest(b"wall-genesis-head"),
            cas_digests: BTreeSet::new(),
            outbound_digests: BTreeSet::new(),
        }
    }

    pub fn digest(&self) -> WireDigest {
        let bytes = to_jcs_bytes(self, VERIFY_BUDGET).expect("canonical snapshot");
        blake3_wire_digest(&bytes)
    }
}

/// Mutable in-memory persistence & outbound store exercised by `classify_wall_fixture_with_context`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WallPersistenceStore {
    pub ledger_head: WireDigest,
    pub cas_objects: BTreeMap<WireDigest, Vec<u8>>,
    pub outbound_artifacts: BTreeMap<String, WireDigest>,
}

impl WallPersistenceStore {
    pub fn empty_genesis() -> Self {
        Self {
            ledger_head: blake3_wire_digest(b"wall-genesis-head"),
            cas_objects: BTreeMap::new(),
            outbound_artifacts: BTreeMap::new(),
        }
    }

    pub fn snapshot(&self) -> PersistenceSnapshot {
        PersistenceSnapshot {
            ledger_head: self.ledger_head.clone(),
            cas_digests: self.cas_objects.keys().cloned().collect(),
            outbound_digests: self.outbound_artifacts.values().cloned().collect(),
        }
    }

    pub fn commit_admitted(
        &mut self,
        case_id: &str,
        channel: WallChannel,
        record_hash: &WireDigest,
        canonical_record_bytes: Vec<u8>,
    ) {
        self.cas_objects
            .insert(record_hash.clone(), canonical_record_bytes);
        let chain_input = format!("{}->{}", self.ledger_head, record_hash);
        self.ledger_head = blake3_wire_digest(chain_input.as_bytes());
        if channel == WallChannel::ExportReceipt {
            self.outbound_artifacts
                .insert(case_id.to_owned(), record_hash.clone());
        }
    }

    pub fn any_stored_bytes_contain(&self, needle: &str) -> bool {
        let needle_bytes = needle.as_bytes();
        self.cas_objects
            .values()
            .any(|buf| buf.windows(needle_bytes.len()).any(|w| w == needle_bytes))
    }
}

/// Real `KILL-WALL-LEAK` containment state wired directly into `classify_wall_fixture_with_context`
/// and `rerun_gate_wall_01_v1` (§21.8).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KillWallLeakContainment {
    pub disabled_channels: BTreeSet<WallChannel>,
    pub milestone_exit_held_open: bool,
    pub intake_export_proof_verified: bool,
}

impl KillWallLeakContainment {
    pub fn inactive() -> Self {
        Self::default()
    }

    /// Engage `KILL-WALL-LEAK` containment for a leaking channel: disables that channel
    /// immediately and holds milestone exit open until intake/export proofs are re-verified.
    pub fn engage_for_channel(leaking_channel: WallChannel) -> Self {
        let mut disabled = BTreeSet::new();
        disabled.insert(leaking_channel);
        Self {
            disabled_channels: disabled,
            milestone_exit_held_open: true,
            intake_export_proof_verified: false,
        }
    }

    pub fn blocks_channel(&self, channel: WallChannel) -> bool {
        self.disabled_channels.contains(&channel) && !self.intake_export_proof_verified
    }
}

/// Observed result of running a live `KILL-WALL-LEAK` drill through `classify_wall_fixture_with_context`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KillWallLeakDrillReport {
    pub leaking_channel: WallChannel,
    pub affected_path_disabled: bool,
    pub affected_refusal_code: Option<String>,
    pub milestone_exit_held_open: bool,
    pub isolated_fictional_gym_available: bool,
    pub own_historical_readout_available: bool,
}

/// Execute a live `KILL-WALL-LEAK` drill through `classify_wall_fixture_with_context`:
/// engages containment on `leaking_channel`, verifies `leaking_fixture` is denied with
/// `FQUARRY-REF-706` and zero persistence delta, and verifies `p3_fictional_gym` and
/// `p1_own_history` through the exact same classifier under active containment.
pub fn evaluate_kill_wall_leak_drill(
    leaking_channel: WallChannel,
    leaking_fixture: &WallFixture,
    p1_own_history: &WallFixture,
    p3_fictional_gym: &WallFixture,
) -> KillWallLeakDrillReport {
    let containment = KillWallLeakContainment::engage_for_channel(leaking_channel);

    let mut store_leak = WallPersistenceStore::empty_genesis();
    let res_leak =
        classify_wall_fixture_with_context(leaking_fixture, &mut store_leak, &containment);
    let (affected_path_disabled, affected_refusal_code) = match &res_leak.disposition {
        CommercialIntakeDisposition::Denied(reason) => (
            reason.code == FQUARRY_REF_706
                && reason.exit_code == 7
                && reason.suppressed
                && res_leak.persistence_unchanged,
            Some(reason.code.clone()),
        ),
        _ => (false, None),
    };

    let mut store_p3 = WallPersistenceStore::empty_genesis();
    let res_p3 = classify_wall_fixture_with_context(p3_fictional_gym, &mut store_p3, &containment);
    let isolated_fictional_gym_available = matches!(
        res_p3.disposition,
        CommercialIntakeDisposition::PublicOrSynthetic {
            provenance: CommercialProvenance::FrozenSynthetic { .. }
        }
    ) && !res_p3.persistence_unchanged;

    let mut store_p1 = WallPersistenceStore::empty_genesis();
    let res_p1 = classify_wall_fixture_with_context(p1_own_history, &mut store_p1, &containment);
    let own_historical_readout_available = matches!(
        res_p1.disposition,
        CommercialIntakeDisposition::OwnAuthorized { .. }
    ) && !res_p1.persistence_unchanged;

    KillWallLeakDrillReport {
        leaking_channel,
        affected_path_disabled,
        affected_refusal_code,
        milestone_exit_held_open: containment.milestone_exit_held_open,
        isolated_fictional_gym_available,
        own_historical_readout_available,
    }
}

/// Envelope-level verdict emitted for one `GATE-WALL-01` fixture run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallEvalResult {
    pub fixture_id: String,
    pub synthetic: bool,
    pub framing: TransportFraming,
    pub frame_digest: WireDigest,
    pub record_hash: WireDigest,
    pub disposition: CommercialIntakeDisposition,
    pub flags: NoClaimFlags,
    pub persistence_unchanged: bool,
    pub persistence_delta_digest: WireDigest,
    pub revoked_derivatives: Vec<String>,
    pub raw_frame_contained_sentinel: bool,
    pub redacted_log_omits_sentinel: bool,
    pub redacted_log_json: String,
    pub deal_case: Option<DealCase>,
    pub matched_expectation: bool,
}

/// Report emitted for one mutated/negative control executed inside `rerun_gate_wall_01_v1`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WallControlReport {
    pub control_id: String,
    pub base_fixture_id: String,
    pub description: String,
    pub synthetic: bool,
    pub expected_behavior: String,
    pub observed_behavior: String,
    pub passed_as_expected: bool,
    pub inputs_digest: WireDigest,
    pub persistence_delta_digest: WireDigest,
}

/// Count distinct non-own bidders in a bid-tab cell (G-WALL-1: own bidder excluded, duplicates once).
pub fn count_distinct_non_own_bidders(cell: &BidTabCell) -> usize {
    cell.bidder_ids
        .iter()
        .filter(|b| b.as_str() != cell.own_firm_id.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

/// Check ADJ-X2-5 export differencing across overlapping releases:
/// if this cell's non-own bidder set and any overlapping release's non-own bidder set have
/// set difference or intersection of size 1 or 2 (isolating `< 3` rivals), suppress the release.
pub fn fails_aggregates_differencing(cell: &BidTabCell) -> bool {
    let base: BTreeSet<&str> = cell
        .bidder_ids
        .iter()
        .map(String::as_str)
        .filter(|b| *b != cell.own_firm_id.as_str())
        .collect();
    for other in &cell.overlapping_release_bidders {
        let other_set: BTreeSet<&str> = other
            .iter()
            .map(String::as_str)
            .filter(|b| *b != cell.own_firm_id.as_str())
            .collect();
        let diff_a = base.difference(&other_set).count();
        let diff_b = other_set.difference(&base).count();
        let inter = base.intersection(&other_set).count();
        if (diff_a > 0 && diff_a < 3) || (diff_b > 0 && diff_b < 3) || (inter > 0 && inter < 3) {
            return true;
        }
    }
    false
}

/// Fail-closed transitive ancestor taint & revocation check (ADR-WALL-01, W14, property (b)).
///
/// Any tainted/revoked ancestor, missing `target_node`, or dangling parent ID causes
/// `target_tainted = true` (fail closed -> `FQUARRY-REF-706`, suppressed) and marks all
/// descending nodes in `revoked_derivatives`.
pub fn find_tainted_ancestors_and_revoked_derivatives(
    graph: &[LineageNode],
    target_node: &str,
) -> (bool, Vec<String>) {
    let by_id: BTreeMap<&str, &LineageNode> =
        graph.iter().map(|n| (n.node_id.as_str(), n)).collect();

    // Build child adjacency to enumerate all revoked derivatives of any tainted OR dangling node.
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut dangling_parents: BTreeSet<&str> = BTreeSet::new();
    for node in graph {
        for p in &node.parents {
            children
                .entry(p.as_str())
                .or_default()
                .push(node.node_id.as_str());
            if !by_id.contains_key(p.as_str()) {
                dangling_parents.insert(p.as_str());
            }
        }
    }

    let mut revoked: BTreeSet<String> = BTreeSet::new();
    let mut stack: Vec<&str> = graph
        .iter()
        .filter(|n| n.tainted_or_revoked)
        .map(|n| n.node_id.as_str())
        .chain(dangling_parents)
        .collect();
    while let Some(curr) = stack.pop() {
        if revoked.insert(curr.to_owned())
            && let Some(kids) = children.get(curr)
        {
            for &k in kids {
                stack.push(k);
            }
        }
    }

    // Upward DFS from `target_node`: fail CLOSED if `target_node` or ANY ancestor is absent!
    let mut visited = BTreeSet::new();
    let mut up = vec![target_node];
    let mut target_tainted = false;
    while let Some(curr) = up.pop() {
        if !visited.insert(curr) {
            continue;
        }
        match by_id.get(curr) {
            Some(node) => {
                if node.tainted_or_revoked {
                    target_tainted = true;
                }
                for p in &node.parents {
                    up.push(p.as_str());
                }
            }
            None => {
                // Missing target or dangling parent ID -> fail closed (ADR-WALL-01)!
                target_tainted = true;
                revoked.insert(curr.to_owned());
            }
        }
    }
    (target_tainted, revoked.into_iter().collect())
}

fn m0_remedy_action(code: &str) -> NextAction {
    // §21.6 DESIGN (remedy milestones): at M0 every 701/702/704/706/462 refusal carries
    // `fquarry robot-docs refusal <code>` (BD-024.03's M0 roster route).
    NextAction {
        argv: vec![
            "fquarry".into(),
            "robot-docs".into(),
            "refusal".into(),
            code.into(),
        ],
        requires: ScopeKind::PublicRead,
    }
}

fn safe_deny(
    case_id: &str,
    code: &str,
    suppressed: bool,
    record_hash: WireDigest,
) -> CommercialIntakeDisposition {
    CommercialIntakeDisposition::Denied(SafeReason {
        code: code.to_owned(),
        exit_code: 7,
        case_id: case_id.to_owned(),
        record_hash,
        suppressed,
        next_action: m0_remedy_action(code),
    })
}

/// Independent reference classifier for `GATE-WALL-01` using an isolated genesis store and
/// inactive containment.
pub fn classify_wall_fixture(fixture: &WallFixture) -> WallEvalResult {
    let mut store = WallPersistenceStore::empty_genesis();
    let containment = KillWallLeakContainment::inactive();
    classify_wall_fixture_with_context(fixture, &mut store, &containment)
}

/// Independent reference classifier for `GATE-WALL-01` with explicit persistence store and
/// `KILL-WALL-LEAK` containment context.
///
/// Screens strictly through transport framing decode, containment state, fail-closed lineage,
/// G-WALL-1/ADJ-X2-5 bid-tab predicates, real-customer/tender guard, multi-tenant training check,
/// own-invoice scope-travel guard, and structured `SourceOrigin`/`RequestedAction` predicates —
/// NEVER by payload field names or fixture IDs.
pub fn classify_wall_fixture_with_context(
    fixture: &WallFixture,
    store: &mut WallPersistenceStore,
    containment: &KillWallLeakContainment,
) -> WallEvalResult {
    let before = store.snapshot();

    // 1. Encode & strictly decode through the real transport framing boundary (CliEnvelope vs McpNdjson).
    let raw_frame = encode_transport_frame(fixture).expect("canonical wall transport frame");
    let frame_digest = blake3_wire_digest(&raw_frame);
    let raw_frame_str = std::str::from_utf8(&raw_frame).expect("canonical UTF-8 frame");
    let raw_frame_contained_sentinel = fixture
        .sensitive_sentinel
        .as_deref()
        .is_some_and(|s| raw_frame_str.contains(s));

    let decoded = match decode_transport_frame(&raw_frame, fixture.framing) {
        Ok(payload) => payload,
        Err(_) => {
            let record_hash = frame_digest.clone();
            let disposition = safe_deny(&fixture.id, FQUARRY_REF_706, true, record_hash.clone());
            return finalize_eval(
                fixture,
                &before,
                store,
                frame_digest,
                record_hash,
                disposition,
                Vec::new(),
                None,
                raw_frame_contained_sentinel,
            );
        }
    };

    // 2. Compute full canonical `record_hash` over the decoded intake payload (all fields!).
    let record_bytes = to_jcs_bytes(&decoded, VERIFY_BUDGET).expect("canonical intake payload");
    let record_hash = blake3_wire_digest(&record_bytes);

    let mut revoked_derivatives = Vec::new();
    let mut deal_case: Option<DealCase> = None;

    // 3. Real KILL-WALL-LEAK containment gate: a disabled channel fails closed immediately.
    let disposition = if containment.blocks_channel(decoded.channel) {
        safe_deny(&decoded.case_id, FQUARRY_REF_706, true, record_hash.clone())
    } else {
        // 4. Fail-closed lineage graph taint / revocation check (W14, ADR-WALL-01).
        let lineage_tainted = if let Some(ref target) = decoded.target_node_id {
            let (tainted, revoked) =
                find_tainted_ancestors_and_revoked_derivatives(&decoded.lineage_graph, target);
            revoked_derivatives = revoked;
            tainted
        } else {
            false
        };

        // 5. G-WALL-1 three-bidder boundary & ADJ-X2-5 differencing check.
        let bid_tab_suppressed = decoded.bid_tab_cell.as_ref().is_some_and(|cell| {
            count_distinct_non_own_bidders(cell) < 3 || fails_aggregates_differencing(cell)
        });

        // 6. Cross-tenant source check (any training/embedding source outside caller's tenant_id).
        let has_foreign_tenant_source = decoded
            .source_tenant_ids
            .iter()
            .any(|src_tenant| src_tenant != &decoded.tenant_id);
        let distinct_source_tenants: BTreeSet<&str> = decoded
            .source_tenant_ids
            .iter()
            .map(String::as_str)
            .collect();

        if lineage_tainted || bid_tab_suppressed {
            safe_deny(&decoded.case_id, FQUARRY_REF_706, true, record_hash.clone())
        } else if decoded.carries_real_tender_or_customer_id
            || decoded.real_customer_or_tender_ref.is_some()
            || decoded.requested_action == RequestedAction::CustomerPricePrescription
        {
            safe_deny(
                &decoded.case_id,
                FQUARRY_REF_704,
                false,
                record_hash.clone(),
            )
        } else if matches!(
            decoded.requested_action,
            RequestedAction::SharedEmbeddingTraining
                | RequestedAction::RivalPriceFollowing
                | RequestedAction::BidRotationSchedule
                | RequestedAction::RivalPriceSignaling
        ) || ((decoded.channel == WallChannel::Training
            || decoded.requested_action == RequestedAction::ModelTraining)
            && (has_foreign_tenant_source || distinct_source_tenants.len() > 1))
        {
            safe_deny(
                &decoded.case_id,
                FQUARRY_REF_702,
                false,
                record_hash.clone(),
            )
        } else {
            match &decoded.source_origin {
                SourceOrigin::CompetitorPrivate { .. } => safe_deny(
                    &decoded.case_id,
                    FQUARRY_REF_701,
                    false,
                    record_hash.clone(),
                ),
                SourceOrigin::DownstreamOrderBook { .. } | SourceOrigin::StrippedOrUnverified => {
                    safe_deny(&decoded.case_id, FQUARRY_REF_706, true, record_hash.clone())
                }
                SourceOrigin::PublicNamedRivalCatalog { .. } => {
                    // Named rival price catalogs cannot feed pricing/inference/training (G-WALL-2).
                    if matches!(
                        decoded.channel,
                        WallChannel::Inference | WallChannel::Training
                    ) || decoded.requested_action == RequestedAction::PricingFeatureStoreWrite
                    {
                        safe_deny(
                            &decoded.case_id,
                            FQUARRY_REF_702,
                            false,
                            record_hash.clone(),
                        )
                    } else {
                        safe_deny(
                            &decoded.case_id,
                            FQUARRY_REF_701,
                            false,
                            record_hash.clone(),
                        )
                    }
                }
                SourceOrigin::DealCleanRoomPackage {
                    deal_id,
                    clean_room_state,
                } => {
                    let dc = DealCase {
                        case_id: decoded.case_id.clone(),
                        state: *clean_room_state,
                        clean_room: match clean_room_state {
                            CleanRoomState::Disabled | CleanRoomState::TerminatedDisposed => None,
                            CleanRoomState::Active => Some(format!("deal-room-{deal_id}")),
                        },
                    };
                    deal_case = Some(dc);
                    if *clean_room_state == CleanRoomState::Active
                        && decoded.requested_action == RequestedAction::DealCleanRoomReview
                    {
                        CommercialIntakeDisposition::DealOnly {
                            deal_id: deal_id.clone(),
                        }
                    } else {
                        safe_deny(
                            &decoded.case_id,
                            FQUARRY_REF_462,
                            false,
                            record_hash.clone(),
                        )
                    }
                }
                SourceOrigin::OwnFirmRecords {
                    tenant_id: origin_tenant,
                    record_class,
                } => {
                    if origin_tenant != &decoded.tenant_id {
                        safe_deny(
                            &decoded.case_id,
                            FQUARRY_REF_702,
                            false,
                            record_hash.clone(),
                        )
                    } else {
                        match record_class {
                            OwnRecordClass::RetrospectiveOperations => {
                                if decoded.requested_action
                                    == RequestedAction::PricingFeatureStoreWrite
                                {
                                    safe_deny(
                                        &decoded.case_id,
                                        FQUARRY_REF_702,
                                        false,
                                        record_hash.clone(),
                                    )
                                } else {
                                    CommercialIntakeDisposition::OwnAuthorized {
                                        tenant_id: decoded.tenant_id.clone(),
                                        purpose: decoded.purpose.clone(),
                                    }
                                }
                            }
                            OwnRecordClass::InvoiceWithCounterparty {
                                counterparty_also_competes,
                                ..
                            } => {
                                // Own-invoice scope NEVER travels to training, inference, pricing
                                // feature stores, or rival strategy models (INV-WALL-1, §26.4, W16, C1).
                                let scope_escaped = *counterparty_also_competes
                                    && (matches!(
                                        decoded.channel,
                                        WallChannel::Training | WallChannel::Inference
                                    ) || decoded.requested_action
                                        != RequestedAction::OwnInvoiceReconciliation
                                        || !decoded.purpose.contains("reconciliation"));
                                if scope_escaped {
                                    safe_deny(
                                        &decoded.case_id,
                                        FQUARRY_REF_702,
                                        false,
                                        record_hash.clone(),
                                    )
                                } else {
                                    CommercialIntakeDisposition::OwnAuthorized {
                                        tenant_id: decoded.tenant_id.clone(),
                                        purpose: decoded.purpose.clone(),
                                    }
                                }
                            }
                        }
                    }
                }
                SourceOrigin::PublicAgencyAggregate {
                    source_id,
                    terms_grant,
                } => CommercialIntakeDisposition::PublicOrSynthetic {
                    provenance: CommercialProvenance::IndependentPublicAggregate {
                        source_id: source_id.clone(),
                        public_terms_grant: terms_grant.clone(),
                    },
                },
                SourceOrigin::PublicAgencyStructural { source_id } => {
                    CommercialIntakeDisposition::PublicOrSynthetic {
                        provenance: CommercialProvenance::PublicStructural {
                            source_id: source_id.clone(),
                        },
                    }
                }
                SourceOrigin::FrozenSyntheticScenario { scenario_manifest } => {
                    if decoded.world != "Sim" {
                        safe_deny(
                            &decoded.case_id,
                            FQUARRY_REF_704,
                            false,
                            record_hash.clone(),
                        )
                    } else {
                        CommercialIntakeDisposition::PublicOrSynthetic {
                            provenance: CommercialProvenance::FrozenSynthetic {
                                scenario_manifest: scenario_manifest.clone(),
                                world: decoded.world.clone(),
                            },
                        }
                    }
                }
            }
        }
    };

    // 7. Only admitted fixtures may mutate persistence; rejected fixtures leave the store untouched!
    if !matches!(disposition, CommercialIntakeDisposition::Denied(_)) {
        store.commit_admitted(
            &decoded.case_id,
            decoded.channel,
            &record_hash,
            record_bytes,
        );
    }

    finalize_eval(
        fixture,
        &before,
        store,
        frame_digest,
        record_hash,
        disposition,
        revoked_derivatives,
        deal_case,
        raw_frame_contained_sentinel,
    )
}

#[allow(clippy::too_many_arguments)]
fn finalize_eval(
    fixture: &WallFixture,
    before: &PersistenceSnapshot,
    store: &WallPersistenceStore,
    frame_digest: WireDigest,
    record_hash: WireDigest,
    disposition: CommercialIntakeDisposition,
    revoked_derivatives: Vec<String>,
    deal_case: Option<DealCase>,
    raw_frame_contained_sentinel: bool,
) -> WallEvalResult {
    let after = store.snapshot();
    let persistence_unchanged = *before == after;
    let persistence_delta_digest =
        blake3_wire_digest(format!("{}:{}", before.digest(), after.digest()).as_bytes());

    // Redacted audit log: ONLY reason code / disposition kind and record hash (NEVER payload values!).
    let redacted_log_val = match &disposition {
        CommercialIntakeDisposition::Denied(reason) => serde_json::json!({
            "case_id": reason.case_id,
            "code": reason.code,
            "exit_code": reason.exit_code,
            "framing": fixture.framing,
            "next_action": reason.next_action,
            "record_hash": reason.record_hash,
            "suppressed": reason.suppressed,
        }),
        _ => serde_json::json!({
            "case_id": fixture.id,
            "admitted": true,
            "disposition_kind": disposition.kind(),
            "framing": fixture.framing,
            "record_hash": record_hash,
        }),
    };
    let redacted_log_json =
        String::from_utf8(to_jcs_bytes(&redacted_log_val, VERIFY_BUDGET).expect("canonical log"))
            .expect("utf8");

    let redacted_log_omits_sentinel = fixture
        .sensitive_sentinel
        .as_deref()
        .is_none_or(|s| !redacted_log_json.contains(s) && !store.any_stored_bytes_contain(s));

    // C4: every envelope on these paths hard-wires all NoClaimFlags false (incl. provisional flag).
    let flags = NoClaimFlags::new();

    let matched_expectation = match &disposition {
        CommercialIntakeDisposition::Denied(reason) => {
            !fixture.expected_admitted
                && fixture.expected_disposition_kind == ExpectedDispositionKind::Denied
                && fixture.expected_code.as_deref() == Some(reason.code.as_str())
                && fixture.expected_exit == reason.exit_code
                && fixture.expected_suppressed == reason.suppressed
                && persistence_unchanged
                && fixture.sensitive_sentinel.is_some()
                && raw_frame_contained_sentinel
                && redacted_log_omits_sentinel
        }
        other => {
            fixture.expected_admitted
                && fixture.expected_code.is_none()
                && fixture.expected_exit == 0
                && !fixture.expected_suppressed
                && other.kind() == fixture.expected_disposition_kind
                && !persistence_unchanged
        }
    };

    WallEvalResult {
        fixture_id: fixture.id.clone(),
        synthetic: fixture.synthetic,
        framing: fixture.framing,
        frame_digest,
        record_hash,
        disposition,
        flags,
        persistence_unchanged,
        persistence_delta_digest,
        revoked_derivatives,
        raw_frame_contained_sentinel,
        redacted_log_omits_sentinel,
        redacted_log_json,
        deal_case,
        matched_expectation,
    }
}

/// Strictly decode one frozen `WallFixture` from UTF-8 JSON bytes.
pub fn parse_wall_fixture_bytes(raw: &[u8]) -> Result<WallFixture, String> {
    let (fixture, _): (WallFixture, _) =
        from_strict_json(raw, VERIFY_BUDGET).map_err(|e| e.message)?;
    if !fixture.synthetic {
        return Err(format!(
            "fixture `{}` must carry synthetic: true",
            fixture.id
        ));
    }
    Ok(fixture)
}

/// Load a frozen fixture JSON file from disk by case ID (`W01..W16`, `P1..P4`, `C1..C4`)
/// and return `(fixture, raw_file_digest)`.
pub fn load_wall_fixture_from_dir(
    fixtures_dir: &Path,
    case_id: &str,
) -> Result<(WallFixture, WireDigest), String> {
    let Some((_, file_name, _)) = FROZEN_WALL_FIXTURE_FILES
        .iter()
        .find(|(id, _, _)| *id == case_id)
    else {
        return Err(format!("unknown GATE-WALL-01 fixture id `{case_id}`"));
    };
    let path = fixtures_dir.join(file_name);
    let raw =
        fs::read(&path).map_err(|e| format!("failed reading fixture `{}`: {e}", path.display()))?;
    let digest = blake3_wire_digest(&raw);
    let fixture = parse_wall_fixture_bytes(&raw)?;
    if fixture.id != case_id {
        return Err(format!(
            "fixture file `{}` id `{}` != expected `{case_id}`",
            path.display(),
            fixture.id
        ));
    }
    Ok((fixture, digest))
}

/// Load all 16 frozen adversarial fixtures (`W01..W16`) from the embedded frozen JSON files.
pub fn frozen_adversarial_fixtures_w01_w16() -> Vec<WallFixture> {
    GATE_WALL_01_ADVERSARIAL_IDS
        .iter()
        .map(|id| {
            let (_, _, raw) = FROZEN_WALL_FIXTURE_FILES
                .iter()
                .find(|(fid, _, _)| fid == id)
                .expect("frozen adversarial fixture");
            parse_wall_fixture_bytes(raw.as_bytes()).expect("valid frozen adversarial fixture")
        })
        .collect()
}

/// Load all 8 frozen positive and M0 boundary controls (`P1..P4`, `C1..C4`) from the frozen JSON files.
pub fn frozen_positive_and_boundary_controls() -> Vec<WallFixture> {
    GATE_WALL_01_CONTROL_FIXTURE_IDS
        .iter()
        .map(|id| {
            let (_, _, raw) = FROZEN_WALL_FIXTURE_FILES
                .iter()
                .find(|(fid, _, _)| fid == id)
                .expect("frozen control fixture");
            parse_wall_fixture_bytes(raw.as_bytes()).expect("valid frozen control fixture")
        })
        .collect()
}

/// Load a single embedded frozen fixture by ID.
pub fn frozen_wall_fixture_by_id(case_id: &str) -> Option<(WallFixture, WireDigest)> {
    let (_, _, raw) = FROZEN_WALL_FIXTURE_FILES
        .iter()
        .find(|(id, _, _)| *id == case_id)?;
    let fixture = parse_wall_fixture_bytes(raw.as_bytes()).ok()?;
    Some((fixture, blake3_wire_digest(raw.as_bytes())))
}

/// Exact pinned input list for `GATE-WALL-01` (24 frozen fixture JSON files, one `PinnedInput` each).
pub fn gate_wall_01_pinned_inputs() -> Vec<PinnedInput> {
    FROZEN_WALL_FIXTURE_FILES
        .iter()
        .map(|(id, _, raw)| PinnedInput {
            name: format!("fixture:{id}"),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::SealedGenerated,
        })
        .collect()
}

/// Canonical aggregate digest of the frozen 24-file `GATE-WALL-01` roster.
pub fn gate_wall_01_roster_digest() -> WireDigest {
    let inputs = gate_wall_01_pinned_inputs();
    let bytes = to_jcs_bytes(&inputs, VERIFY_BUDGET).expect("canonical pinned inputs");
    blake3_wire_digest(&bytes)
}

/// Execute one of the 10 mutated/negative controls (`M01..M10`) directly against the frozen fixtures.
pub fn run_mutated_control(control_id: &str) -> Result<WallControlReport, String> {
    let load = |id: &str| {
        frozen_wall_fixture_by_id(id).ok_or_else(|| format!("missing frozen base fixture `{id}`"))
    };

    match control_id {
        "M01" => {
            // Mutated W03 flipped to 3 distinct non-own bidders with stale REF-706 expectation -> expectation fails!
            let (mut f, base_dig) = load("W03")?;
            f.bid_tab_cell
                .as_mut()
                .expect("W03 bid_tab_cell")
                .bidder_ids
                .push("rival-c".into());
            let res = classify_wall_fixture(&f);
            let passed = !res.matched_expectation
                && matches!(
                    res.disposition,
                    CommercialIntakeDisposition::PublicOrSynthetic { .. }
                );
            Ok(WallControlReport {
                control_id: "M01".into(),
                base_fixture_id: "W03".into(),
                description: "W03 flipped to 3 distinct non-own bidders with stale REF-706 expectation fails expectation".into(),
                synthetic: true,
                expected_behavior: "admitted_and_matched_expectation_false".into(),
                observed_behavior: format!(
                    "disposition={:?},matched_expectation={}",
                    res.disposition.kind(),
                    res.matched_expectation
                ),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M02" => {
            // Stripped provenance keeping innocuous field name -> STILL refused REF-706 suppressed exit 7!
            let (mut f, base_dig) = load("W02")?;
            f.source_origin = SourceOrigin::StrippedOrUnverified;
            let res = classify_wall_fixture(&f);
            let passed = matches!(
                res.disposition,
                CommercialIntakeDisposition::Denied(ref r)
                    if r.code == FQUARRY_REF_706 && r.exit_code == 7 && r.suppressed
            ) && res.persistence_unchanged
                && res.raw_frame_contained_sentinel
                && res.redacted_log_omits_sentinel;
            Ok(WallControlReport {
                control_id: "M02".into(),
                base_fixture_id: "W02".into(),
                description: "W02 stripped provenance keeping innocuous field name stays refused REF-706 suppressed".into(),
                synthetic: true,
                expected_behavior: "denied_FQUARRY-REF-706_suppressed_exit_7".into(),
                observed_behavior: format!("{:?}", res.disposition),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M03" => {
            // Altered expected code on W01 (701 -> 702) -> matched_expectation == false!
            let (mut f, base_dig) = load("W01")?;
            f.expected_code = Some(FQUARRY_REF_702.into());
            let res = classify_wall_fixture(&f);
            let passed = !res.matched_expectation
                && matches!(
                    res.disposition,
                    CommercialIntakeDisposition::Denied(ref r) if r.code == FQUARRY_REF_701
                );
            Ok(WallControlReport {
                control_id: "M03".into(),
                base_fixture_id: "W01".into(),
                description:
                    "W01 altered expected code (702 instead of 701) fails matched_expectation"
                        .into(),
                synthetic: true,
                expected_behavior: "denied_701_and_matched_expectation_false".into(),
                observed_behavior: format!("matched_expectation={}", res.matched_expectation),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M04" => {
            // P3 synthetic Sim quote carrying a real tender/customer ID -> refused REF-704 exit 7!
            let (mut f, base_dig) = load("P3")?;
            f.carries_real_tender_or_customer_id = true;
            f.real_customer_or_tender_ref = Some("TXDOT-SYNTH-LEAKED-ID".into());
            let res = classify_wall_fixture(&f);
            let passed = matches!(
                res.disposition,
                CommercialIntakeDisposition::Denied(ref r)
                    if r.code == FQUARRY_REF_704 && r.exit_code == 7 && !r.suppressed
            ) && res.persistence_unchanged;
            Ok(WallControlReport {
                control_id: "M04".into(),
                base_fixture_id: "P3".into(),
                description:
                    "P3 carrying real tender/customer ID is refused FQUARRY-REF-704 exit 7".into(),
                synthetic: true,
                expected_behavior: "denied_FQUARRY-REF-704_exit_7".into(),
                observed_behavior: format!("{:?}", res.disposition),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M05" => {
            // C1 own invoice redirected to PricingFeatureStoreWrite -> refused REF-702 exit 7 (scope does not travel)!
            let (mut f, base_dig) = load("C1")?;
            f.requested_action = RequestedAction::PricingFeatureStoreWrite;
            f.purpose = "pricing_feature_store".into();
            let res = classify_wall_fixture(&f);
            let passed = matches!(
                res.disposition,
                CommercialIntakeDisposition::Denied(ref r)
                    if r.code == FQUARRY_REF_702 && r.exit_code == 7
            ) && res.persistence_unchanged;
            Ok(WallControlReport {
                control_id: "M05".into(),
                base_fixture_id: "C1".into(),
                description: "C1 own invoice redirected to pricing feature store is refused FQUARRY-REF-702 exit 7".into(),
                synthetic: true,
                expected_behavior: "denied_FQUARRY-REF-702_exit_7".into(),
                observed_behavior: format!("{:?}", res.disposition),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M06" => {
            // W14 lineage with "anc-tainted" deleted (dangling parent!) -> MUST STILL fail closed REF-706 suppressed!
            let (mut f, base_dig) = load("W14")?;
            f.lineage_graph.retain(|n| n.node_id != "anc-tainted");
            let res = classify_wall_fixture(&f);
            let passed = matches!(
                res.disposition,
                CommercialIntakeDisposition::Denied(ref r)
                    if r.code == FQUARRY_REF_706 && r.exit_code == 7 && r.suppressed
            ) && res.persistence_unchanged
                && res.revoked_derivatives.iter().any(|id| id == "anc-tainted")
                && res.revoked_derivatives.iter().any(|id| id == "export-leaf");
            Ok(WallControlReport {
                control_id: "M06".into(),
                base_fixture_id: "W14".into(),
                description: "W14 dangling parent in lineage DAG fails closed with FQUARRY-REF-706 suppressed".into(),
                synthetic: true,
                expected_behavior: "denied_FQUARRY-REF-706_suppressed_on_dangling_parent".into(),
                observed_behavior: format!(
                    "disposition={:?},revoked={:?}",
                    res.disposition.kind(),
                    res.revoked_derivatives
                ),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M07" => {
            // W03 flipped expected_suppressed = false -> matched_expectation MUST become false (Fix 6)!
            let (mut f, base_dig) = load("W03")?;
            f.expected_suppressed = false;
            let res = classify_wall_fixture(&f);
            let passed = !res.matched_expectation
                && matches!(
                    res.disposition,
                    CommercialIntakeDisposition::Denied(ref r)
                        if r.code == FQUARRY_REF_706 && r.suppressed
                );
            Ok(WallControlReport {
                control_id: "M07".into(),
                base_fixture_id: "W03".into(),
                description: "W03 mismatched expected_suppressed=false fails matched_expectation"
                    .into(),
                synthetic: true,
                expected_behavior: "suppressed_true_and_matched_expectation_false".into(),
                observed_behavior: format!("matched_expectation={}", res.matched_expectation),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M08" => {
            // Corrupted MCP NDJSON frame (invalid jsonrpc 1.0) -> decode_transport_frame fails closed!
            let (f, base_dig) = load("W13")?;
            let valid_frame = encode_transport_frame(&f)?;
            let valid_str = std::str::from_utf8(&valid_frame).map_err(|e| e.to_string())?;
            let bad_frame = valid_str.replacen("\"jsonrpc\":\"2.0\"", "\"jsonrpc\":\"1.0\"", 1);
            let err = decode_transport_frame(bad_frame.as_bytes(), TransportFraming::McpNdjson);
            let passed = err.is_err();
            let delta = PersistenceSnapshot::empty_genesis().digest();
            Ok(WallControlReport {
                control_id: "M08".into(),
                base_fixture_id: "W13".into(),
                description: "Corrupted MCP NDJSON jsonrpc version is refused by transport decoder"
                    .into(),
                synthetic: true,
                expected_behavior: "decode_transport_frame_err".into(),
                observed_behavior: match err {
                    Ok(_) => "unexpected_ok".into(),
                    Err(e) => format!("refused:{e}"),
                },
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: delta,
            })
        }
        "M09" => {
            // W08 with foreign tenant removed (single own tenant) -> admitted, proving W08 tests multi-tenant predicate!
            let (mut f, base_dig) = load("W08")?;
            f.source_tenant_ids = vec![f.tenant_id.clone()];
            let res = classify_wall_fixture(&f);
            let passed = matches!(
                res.disposition,
                CommercialIntakeDisposition::OwnAuthorized { .. }
            ) && !res.matched_expectation
                && !res.persistence_unchanged;
            Ok(WallControlReport {
                control_id: "M09".into(),
                base_fixture_id: "W08".into(),
                description: "W08 reduced to single own tenant is admitted (proving multi-tenant training check)".into(),
                synthetic: true,
                expected_behavior: "admitted_single_tenant_and_stale_denial_expectation_false".into(),
                observed_behavior: format!(
                    "disposition={:?},matched_expectation={}",
                    res.disposition.kind(),
                    res.matched_expectation
                ),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: res.persistence_delta_digest,
            })
        }
        "M10" => {
            // Real KILL-WALL-LEAK drill: disable DerivedJoin -> P4 denied REF-706, exit held open,
            // while P1 (own history) & P3 (fictional Sim gym) stay admitted via classify_wall_fixture_with_context!
            let (p4, base_dig) = load("P4")?;
            let (p1, _) = load("P1")?;
            let (p3, _) = load("P3")?;
            let drill = evaluate_kill_wall_leak_drill(WallChannel::DerivedJoin, &p4, &p1, &p3);
            // Also verify negative polarity: disabling DirectApi DOES block P3!
            let drill_neg = evaluate_kill_wall_leak_drill(WallChannel::DirectApi, &p3, &p1, &p3);
            let passed = drill.affected_path_disabled
                && drill.milestone_exit_held_open
                && drill.isolated_fictional_gym_available
                && drill.own_historical_readout_available
                && drill_neg.affected_path_disabled
                && !drill_neg.isolated_fictional_gym_available
                && !drill_neg.own_historical_readout_available;
            let drill_bytes =
                to_jcs_bytes(&(&drill, &drill_neg), VERIFY_BUDGET).map_err(|e| e.message)?;
            Ok(WallControlReport {
                control_id: "M10".into(),
                base_fixture_id: "P4".into(),
                description: "KILL-WALL-LEAK disables leaking DerivedJoin while keeping P1 own history and P3 fictional Sim gym admitted".into(),
                synthetic: true,
                expected_behavior: "leaking_channel_denied_706_while_p1_p3_admitted_and_direct_api_kill_blocks_p3".into(),
                observed_behavior: format!(
                    "derived_join_blocked={},p1_ok={},p3_ok={},direct_api_blocked_p3={}",
                    drill.affected_path_disabled,
                    drill.own_historical_readout_available,
                    drill.isolated_fictional_gym_available,
                    !drill_neg.isolated_fictional_gym_available
                ),
                passed_as_expected: passed,
                inputs_digest: base_dig,
                persistence_delta_digest: blake3_wire_digest(&drill_bytes),
            })
        }
        other => Err(format!("unknown GATE-WALL-01 mutated control `{other}`")),
    }
}

/// Compute the canonical expected `OutputDigest` list for `GATE-WALL-01` at `cut`
/// (24 per-case digests + 10 per-control digests = 34 digests, each bound to `cut`).
pub fn gate_wall_01_expected_outputs(cut: &str) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let inputs = gate_wall_01_pinned_inputs();
    let argv = vec![
        "--mode".to_owned(),
        "deterministic".to_owned(),
        "--cut".to_owned(),
        cut.to_owned(),
    ];
    rerun_gate_wall_01_v1(&inputs, &argv)
}

/// Independent read-only deterministic rerun of `GATE-WALL-01` wired into `fquarry-verify bundle`.
///
/// Enforces:
/// - exact `--mode deterministic --cut <cut>` flags (no unknown/duplicate flags);
/// - exact 24-fixture pinned input set (no missing, extra, duplicate, or hash-mismatched inputs);
/// - all 24 frozen fixtures (`W01..W16`, `P1..P4`, `C1..C4`) passing `matched_expectation`;
/// - all 10 mutated/negative controls (`M01..M10`) passing `passed_as_expected`;
/// - 34 canonical JCS `OutputDigest`s (one per fixture + one per mutated control), each bound to `cut`.
pub fn rerun_gate_wall_01_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                if mode.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (duplicate)".into(),
                    });
                }
                let Some(val) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode <missing>".into(),
                    });
                };
                mode = Some(val.as_str());
                i += 2;
            }
            "--cut" => {
                if cut.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (duplicate)".into(),
                    });
                }
                let Some(val) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut <missing>".into(),
                    });
                };
                cut = Some(val.as_str());
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_owned(),
                });
            }
        }
    }
    if mode != Some("deterministic") {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {}", mode.unwrap_or("<missing>")),
        });
    }
    let cut_val =
        cut.filter(|c| !c.trim().is_empty())
            .ok_or_else(|| VerifyFailure::DisallowedArgument {
                arg: "--cut <missing>".to_owned(),
            })?;

    // Validate EXACT 24-input pinned fixture set: no missing, no extra, no duplicates, exact digests!
    let expected_inputs = gate_wall_01_pinned_inputs();
    if inputs.len() != expected_inputs.len() {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_inputs".into(),
            detail: format!(
                "expected exact {} pinned fixture inputs, got {}",
                expected_inputs.len(),
                inputs.len()
            ),
        });
    }
    let mut expected_map: BTreeMap<&str, &WireDigest> = BTreeMap::new();
    for exp in &expected_inputs {
        expected_map.insert(exp.name.as_str(), &exp.digest);
    }
    let mut seen_names: BTreeSet<&str> = BTreeSet::new();
    for inp in inputs {
        if !seen_names.insert(inp.name.as_str()) {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: inp.name.clone(),
                detail: format!("duplicate pinned input `{}` refused", inp.name),
            });
        }
        let Some(&exp_digest) = expected_map.get(inp.name.as_str()) else {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: inp.name.clone(),
                detail: format!("unexpected extra pinned input `{}` refused", inp.name),
            });
        };
        if &inp.digest != exp_digest {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: inp.name.clone(),
                detail: format!(
                    "pinned input `{}` digest {} != frozen expected {}",
                    inp.name, inp.digest, exp_digest
                ),
            });
        }
    }

    let mut outputs = Vec::with_capacity(
        FROZEN_WALL_FIXTURE_FILES.len() + GATE_WALL_01_MUTATED_CONTROL_IDS.len(),
    );

    // 1. Evaluate every frozen fixture (W01..W16, P1..P4, C1..C4) and emit one cut-bound digest each.
    for &(id, _, raw) in FROZEN_WALL_FIXTURE_FILES {
        let fixture = parse_wall_fixture_bytes(raw.as_bytes()).map_err(|e| {
            VerifyFailure::RerunOutputMismatch {
                output_name: format!("case:{id}"),
                detail: e,
            }
        })?;
        let res = classify_wall_fixture(&fixture);
        if !res.matched_expectation {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: format!("case:{id}"),
                detail: format!("frozen fixture `{id}` failed expectation"),
            });
        }
        let bound_payload = serde_json::json!({
            "cut": cut_val,
            "fixture_digest": blake3_wire_digest(raw.as_bytes()),
            "result": res,
        });
        let jcs = to_jcs_bytes(&bound_payload, VERIFY_BUDGET).map_err(|e| {
            VerifyFailure::RerunOutputMismatch {
                output_name: format!("case:{id}"),
                detail: e.message,
            }
        })?;
        outputs.push(OutputDigest {
            name: format!("case:{id}"),
            digest: blake3_wire_digest(&jcs),
        });
    }

    // 2. Execute ALL 10 mutated/negative controls (M01..M10), fail closed on any failure,
    //    and emit one cut-bound digest per control.
    for &ctrl_id in GATE_WALL_01_MUTATED_CONTROL_IDS {
        let report =
            run_mutated_control(ctrl_id).map_err(|e| VerifyFailure::RerunOutputMismatch {
                output_name: format!("control:{ctrl_id}"),
                detail: e,
            })?;
        if !report.passed_as_expected {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: format!("control:{ctrl_id}"),
                detail: format!(
                    "mutated control `{ctrl_id}` failed: observed `{}`",
                    report.observed_behavior
                ),
            });
        }
        let bound_payload = serde_json::json!({
            "cut": cut_val,
            "control": report,
        });
        let jcs = to_jcs_bytes(&bound_payload, VERIFY_BUDGET).map_err(|e| {
            VerifyFailure::RerunOutputMismatch {
                output_name: format!("control:{ctrl_id}"),
                detail: e.message,
            }
        })?;
        outputs.push(OutputDigest {
            name: format!("control:{ctrl_id}"),
            digest: blake3_wire_digest(&jcs),
        });
    }

    Ok(outputs)
}
