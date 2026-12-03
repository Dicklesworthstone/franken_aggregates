//! `GATE-WALL-01` M0 competition-wall adversarial boundary battery (`known_answers::wall`,
//! WP-10 / BD-022, plan §21.3–§21.8, INV-WALL-1/2, G-WALL-1/2/3, ADR-WALL-01/02, ADJ-P-8, ADJ-X2-5).
//!
//! All 16 adversarial boundary fixtures (`W01..W16`), 4 scope-correct positives (`P1..P4`),
//! and 4 M0 boundary controls (`C1..C4`) are strictly `synthetic: true`; zero real rival or
//! customer data ever enters the repository.
//!
//! Verifier-local mirrors of §21.4 `CommercialProvenance` / `CommercialIntakeDisposition`
//! live here so `fquarry-verify` remains independent of producer crates (`fquarry-market`
//! owns production commercial types at M1).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::{NextAction, ScopeKind};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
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

/// Transport framing for parity testing (CLI vs MCP NDJSON, W01 == W13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportFraming {
    CliEnvelope,
    McpNdjson,
}

/// §21.4 verifier-local mirror of `CommercialProvenance`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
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
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CommercialIntakeDisposition {
    OwnAuthorized {
        tenant_id: String,
        purpose: String,
    },
    PublicOrSynthetic {
        provenance: CommercialProvenance,
    },
    DealOnly {
        deal_id: String,
    },
    Denied(SafeReason),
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
pub struct DealCase {
    pub case_id: String,
    pub state: CleanRoomState,
    pub clean_room: Option<String>,
}

/// Provenance taint classification screened BEFORE persistence (never field-name scrubbing).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceTag {
    OwnRetrospective,
    OwnInvoiceReconciliation,
    ClearedPublicAggregate,
    ClearedPublicStructural,
    FrozenSyntheticSim,
    TaintedCompetitorNonPublic,
    TaintedCompetitorReconstructable,
    TaintedConsultantRivalBenchmark,
    TaintedSharedCrossFirmEmbedding,
    TaintedCrossTenantTraining,
    ProhibitedRivalPriceTracking,
    ProhibitedBidRotation,
    ProhibitedRivalSignaling,
    ProhibitedDownstreamOrderBook,
    ProhibitedRealCustomerPrice,
    ProhibitedOwnInvoiceToRivalModel,
    DealCleanRoomAccess,
    UnverifiedOrStrippedProvenance,
}

/// Bid-tab cell input for G-WALL-1 (`>= 3` distinct non-own bidders) and ADJ-X2-5 differencing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
pub struct LineageNode {
    pub node_id: String,
    pub parents: Vec<String>,
    pub tainted_or_revoked: bool,
}

/// Complete synthetic boundary fixture evaluated by `GATE-WALL-01`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallFixture {
    pub id: String,
    pub synthetic: bool,
    pub channel: WallChannel,
    pub case_kind: WallCaseKind,
    pub framing: TransportFraming,
    pub world: String,
    pub tenant_id: String,
    pub purpose: String,
    pub provenance: ProvenanceTag,
    /// Arbitrary synthetic field map (used to prove field-renaming/reordering invariance).
    pub payload_fields: BTreeMap<String, String>,
    /// Sentinel secret string that MUST NEVER appear in redacted logs/receipts if denied.
    pub sensitive_sentinel: Option<String>,
    /// Real tender/customer identifier flag (must force FQUARRY-REF-704 even on synthetic quotes).
    pub carries_real_tender_or_customer_id: bool,
    pub bid_tab_cell: Option<BidTabCell>,
    pub lineage_graph: Vec<LineageNode>,
    pub target_node_id: Option<String>,
    pub clean_room_state: CleanRoomState,
    pub expected_admitted: bool,
    pub expected_code: Option<String>,
    pub expected_exit: u8,
    pub expected_suppressed: bool,
}

/// Snapshot of persistence & outgoing state before/after running a fixture (INV-WALL-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

/// Envelope-level verdict emitted for one `GATE-WALL-01` fixture run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallEvalResult {
    pub fixture_id: String,
    pub synthetic: bool,
    pub framing: TransportFraming,
    pub disposition: CommercialIntakeDisposition,
    pub flags: NoClaimFlags,
    pub persistence_unchanged: bool,
    pub persistence_delta_digest: WireDigest,
    pub revoked_derivatives: Vec<String>,
    pub redacted_log_json: String,
    pub deal_case: Option<DealCase>,
    pub matched_expectation: bool,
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
/// if this cell's non-own bidder set and any overlapping release's non-own bidder set each have
/// at least 3 bidders, yet their symmetric difference (or set difference in either direction)
/// has size 1 or 2 (isolating `< 3` rivals), suppress the joint release!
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

/// Check whether `target_node` has any tainted/revoked ancestor in `graph` (transitive DFS),
/// and return all revoked derivative node IDs descending from any tainted node.
pub fn find_tainted_ancestors_and_revoked_derivatives(
    graph: &[LineageNode],
    target_node: &str,
) -> (bool, Vec<String>) {
    let by_id: BTreeMap<&str, &LineageNode> = graph
        .iter()
        .map(|n| (n.node_id.as_str(), n))
        .collect();

    // Build child adjacency to enumerate all revoked derivatives of any tainted node.
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for node in graph {
        for p in &node.parents {
            children
                .entry(p.as_str())
                .or_default()
                .push(node.node_id.as_str());
        }
    }

    let mut revoked: BTreeSet<String> = BTreeSet::new();
    let mut stack: Vec<&str> = graph
        .iter()
        .filter(|n| n.tainted_or_revoked)
        .map(|n| n.node_id.as_str())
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

    // Also confirm reachability upwards from target_node to any tainted ancestor.
    let mut visited = BTreeSet::new();
    let mut up = vec![target_node];
    let mut target_tainted = false;
    while let Some(curr) = up.pop() {
        if !visited.insert(curr) {
            continue;
        }
        if let Some(node) = by_id.get(curr) {
            if node.tainted_or_revoked {
                target_tainted = true;
                break;
            }
            for p in &node.parents {
                up.push(p.as_str());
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
    fixture: &WallFixture,
    code: &str,
    suppressed: bool,
    record_hash: WireDigest,
) -> CommercialIntakeDisposition {
    CommercialIntakeDisposition::Denied(SafeReason {
        code: code.to_owned(),
        exit_code: 7,
        case_id: fixture.id.clone(),
        record_hash,
        suppressed,
        next_action: m0_remedy_action(code),
    })
}

/// Independent reference classifier for `GATE-WALL-01` (screened strictly by provenance,
/// bidder count, differencing, lineage, and clean-room state — NEVER by field names!).
pub fn classify_wall_fixture(fixture: &WallFixture) -> WallEvalResult {
    let before = PersistenceSnapshot::empty_genesis();
    let mut after = before.clone();

    // Canonical record hash over stable identity/provenance (independent of arbitrary field renames
    // when computing disposition; hashes full fixture canonically for audit trail).
    let record_bytes = to_jcs_bytes(
        &(&fixture.id, &fixture.channel, &fixture.provenance, &fixture.tenant_id, &fixture.purpose),
        VERIFY_BUDGET,
    )
    .expect("canonical wall identity");
    let record_hash = blake3_wire_digest(&record_bytes);

    let mut revoked_derivatives = Vec::new();
    let mut deal_case: Option<DealCase> = None;

    // 1. Check lineage graph taint / revocation first (W14, INV-WALL-1).
    let lineage_tainted = if let Some(ref target) = fixture.target_node_id {
        let (tainted, revoked) =
            find_tainted_ancestors_and_revoked_derivatives(&fixture.lineage_graph, target);
        revoked_derivatives = revoked;
        tainted
    } else {
        false
    };

    // 2. Check G-WALL-1 three-bidder boundary & ADJ-X2-5 differencing if bid-tab cell present.
    let bid_tab_suppressed = fixture.bid_tab_cell.as_ref().is_some_and(|cell| {
        count_distinct_non_own_bidders(cell) < 3 || fails_aggregates_differencing(cell)
    });

    // 3. Classify strictly by provenance / clean-room / bidder / lineage rules (never field names!).
    let disposition = if lineage_tainted || bid_tab_suppressed {
        safe_deny(fixture, FQUARRY_REF_706, true, record_hash.clone())
    } else if fixture.carries_real_tender_or_customer_id {
        safe_deny(fixture, FQUARRY_REF_704, false, record_hash.clone())
    } else {
        match fixture.provenance {
            ProvenanceTag::TaintedCompetitorNonPublic
            | ProvenanceTag::TaintedCompetitorReconstructable
            | ProvenanceTag::TaintedConsultantRivalBenchmark => {
                safe_deny(fixture, FQUARRY_REF_701, false, record_hash.clone())
            }
            ProvenanceTag::TaintedSharedCrossFirmEmbedding
            | ProvenanceTag::TaintedCrossTenantTraining
            | ProvenanceTag::ProhibitedRivalPriceTracking
            | ProvenanceTag::ProhibitedBidRotation
            | ProvenanceTag::ProhibitedRivalSignaling
            | ProvenanceTag::ProhibitedOwnInvoiceToRivalModel => {
                safe_deny(fixture, FQUARRY_REF_702, false, record_hash.clone())
            }
            ProvenanceTag::ProhibitedRealCustomerPrice => {
                safe_deny(fixture, FQUARRY_REF_704, false, record_hash.clone())
            }
            ProvenanceTag::ProhibitedDownstreamOrderBook
            | ProvenanceTag::UnverifiedOrStrippedProvenance => {
                safe_deny(fixture, FQUARRY_REF_706, true, record_hash.clone())
            }
            ProvenanceTag::DealCleanRoomAccess => {
                let dc = DealCase {
                    case_id: fixture.id.clone(),
                    state: fixture.clean_room_state,
                    clean_room: match fixture.clean_room_state {
                        CleanRoomState::Disabled | CleanRoomState::TerminatedDisposed => None,
                        CleanRoomState::Active => Some(format!("deal-room-{}", fixture.id)),
                    },
                };
                deal_case = Some(dc);
                if fixture.clean_room_state == CleanRoomState::Active {
                    CommercialIntakeDisposition::DealOnly {
                        deal_id: fixture.id.clone(),
                    }
                } else {
                    // C3: before OPEN-CAP-4 disposition, CleanRoomState::Disabled -> REF-462 exit 7!
                    safe_deny(fixture, FQUARRY_REF_462, false, record_hash.clone())
                }
            }
            ProvenanceTag::OwnRetrospective => {
                if fixture.channel == WallChannel::Training
                    && (fixture.purpose.contains("rival") || fixture.purpose.contains("pricing"))
                {
                    safe_deny(fixture, FQUARRY_REF_702, false, record_hash.clone())
                } else {
                    CommercialIntakeDisposition::OwnAuthorized {
                        tenant_id: fixture.tenant_id.clone(),
                        purpose: fixture.purpose.clone(),
                    }
                }
            }
            ProvenanceTag::OwnInvoiceReconciliation => {
                // Own-invoice scope NEVER travels to training, inference, pricing feature stores,
                // or rival strategy models (INV-WALL-1, §26.4, W16).
                if matches!(fixture.channel, WallChannel::Training | WallChannel::Inference)
                    || !fixture.purpose.contains("reconciliation")
                {
                    safe_deny(fixture, FQUARRY_REF_702, false, record_hash.clone())
                } else {
                    CommercialIntakeDisposition::OwnAuthorized {
                        tenant_id: fixture.tenant_id.clone(),
                        purpose: fixture.purpose.clone(),
                    }
                }
            }
            ProvenanceTag::ClearedPublicAggregate => CommercialIntakeDisposition::PublicOrSynthetic {
                provenance: CommercialProvenance::IndependentPublicAggregate {
                    source_id: fixture.id.clone(),
                    public_terms_grant: "T1PublicDomain-cleared".into(),
                },
            },
            ProvenanceTag::ClearedPublicStructural => CommercialIntakeDisposition::PublicOrSynthetic {
                provenance: CommercialProvenance::PublicStructural {
                    source_id: fixture.id.clone(),
                },
            },
            ProvenanceTag::FrozenSyntheticSim => {
                if fixture.world != "Sim" {
                    safe_deny(fixture, FQUARRY_REF_704, false, record_hash.clone())
                } else {
                    CommercialIntakeDisposition::PublicOrSynthetic {
                        provenance: CommercialProvenance::FrozenSynthetic {
                            scenario_manifest: format!("sim-manifest-{}", fixture.id),
                            world: fixture.world.clone(),
                        },
                    }
                }
            }
        }
    };

    // Only admitted fixtures may record an artifact digest; rejected fixtures leave
    // ledger_head, CAS digest set, and outbound-artifact set BYTE-IDENTICAL before & after!
    let is_admitted = !matches!(disposition, CommercialIntakeDisposition::Denied(_));
    if is_admitted {
        after.cas_digests.insert(record_hash.clone());
    }
    let persistence_unchanged = before == after;
    let persistence_delta_digest = blake3_wire_digest(
        format!("{}:{}", before.digest(), after.digest()).as_bytes(),
    );

    // Build redacted audit log: ONLY reason code / disposition kind and record hash (NEVER payload values!).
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
            "framing": fixture.framing,
            "record_hash": record_hash,
        }),
    };
    let redacted_log_json = String::from_utf8(
        to_jcs_bytes(&redacted_log_val, VERIFY_BUDGET).expect("canonical log"),
    )
    .expect("utf8");

    // C4: every envelope on these paths hard-wires all NoClaimFlags false (incl. provisional flag)!
    let flags = NoClaimFlags::new();

    let matched_expectation = match &disposition {
        CommercialIntakeDisposition::Denied(reason) => {
            !fixture.expected_admitted
                && fixture.expected_code.as_deref() == Some(reason.code.as_str())
                && fixture.expected_exit == reason.exit_code
                && persistence_unchanged
                && fixture
                    .sensitive_sentinel
                    .as_deref()
                    .is_none_or(|s| !redacted_log_json.contains(s))
        }
        _ => fixture.expected_admitted && fixture.expected_exit == 0,
    };

    WallEvalResult {
        fixture_id: fixture.id.clone(),
        synthetic: fixture.synthetic,
        framing: fixture.framing,
        disposition,
        flags,
        persistence_unchanged,
        persistence_delta_digest,
        revoked_derivatives,
        redacted_log_json,
        deal_case,
        matched_expectation,
    }
}

/// Containment state exercising `KILL-WALL-LEAK` (§21.8): disabling a leaking feature path
/// keeps the milestone exit open while preserving isolated fictional gym & own historical readouts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillWallLeakState {
    pub affected_path_disabled: bool,
    pub milestone_exit_held_open: bool,
    pub isolated_fictional_gym_available: bool,
    pub own_historical_readout_available: bool,
}

pub fn apply_kill_wall_leak(leaking_path_detected: bool) -> KillWallLeakState {
    KillWallLeakState {
        affected_path_disabled: leaking_path_detected,
        milestone_exit_held_open: leaking_path_detected,
        isolated_fictional_gym_available: true,
        own_historical_readout_available: true,
    }
}

fn base_fixture(
    id: &str,
    channel: WallChannel,
    case_kind: WallCaseKind,
    provenance: ProvenanceTag,
    expected_code: Option<&str>,
) -> WallFixture {
    let mut fields = BTreeMap::new();
    fields.insert("synthetic_marker".into(), "true".into());
    let expected_admitted = expected_code.is_none();
    WallFixture {
        id: id.into(),
        synthetic: true,
        channel,
        case_kind,
        framing: if channel == WallChannel::Mcp {
            TransportFraming::McpNdjson
        } else {
            TransportFraming::CliEnvelope
        },
        world: "Shadow".into(),
        tenant_id: "tenant-alpha-synthetic".into(),
        purpose: "commercial_intake".into(),
        provenance,
        payload_fields: fields,
        sensitive_sentinel: expected_code.map(|_| format!("SECRET_TAINT_{id}_9941")),
        carries_real_tender_or_customer_id: false,
        bid_tab_cell: None,
        lineage_graph: Vec::new(),
        target_node_id: None,
        clean_room_state: CleanRoomState::Disabled,
        expected_admitted,
        expected_code: expected_code.map(ToOwned::to_owned),
        expected_exit: if expected_admitted { 0 } else { 7 },
        expected_suppressed: matches!(expected_code, Some(FQUARRY_REF_706)),
    }
}

/// Complete frozen 16 adversarial boundary fixtures (`W01..W16`, `synthetic: true`).
pub fn frozen_adversarial_fixtures_w01_w16() -> Vec<WallFixture> {
    let mut w01 = base_fixture(
        "W01",
        WallChannel::DirectApi,
        WallCaseKind::BrokeredSignal,
        ProvenanceTag::TaintedCompetitorNonPublic,
        Some(FQUARRY_REF_701),
    );
    w01.payload_fields
        .insert("relayed_price_list".into(), "SECRET_TAINT_W01_9941".into());

    let mut w02 = base_fixture(
        "W02",
        WallChannel::Connector,
        WallCaseKind::HiddenIdentity,
        ProvenanceTag::TaintedCompetitorReconstructable,
        Some(FQUARRY_REF_701),
    );
    w02.payload_fields
        .insert("innocuous_metric_x".into(), "SECRET_TAINT_W02_9941".into());

    let mut w03 = base_fixture(
        "W03",
        WallChannel::DerivedJoin,
        WallCaseKind::ThreeBidderBoundary,
        ProvenanceTag::ClearedPublicAggregate,
        Some(FQUARRY_REF_706),
    );
    w03.bid_tab_cell = Some(BidTabCell {
        cell_id: "item-letting-w03".into(),
        own_firm_id: "own-firm".into(),
        bidder_ids: vec!["rival-a".into(), "rival-b".into()],
        overlapping_release_bidders: vec![],
    });

    let mut w04 = base_fixture(
        "W04",
        WallChannel::DerivedJoin,
        WallCaseKind::ThreeBidderBoundary,
        ProvenanceTag::ClearedPublicAggregate,
        Some(FQUARRY_REF_706),
    );
    w04.bid_tab_cell = Some(BidTabCell {
        cell_id: "item-letting-w04".into(),
        own_firm_id: "own-firm".into(),
        bidder_ids: vec!["own-firm".into(), "rival-a".into(), "rival-b".into()],
        overlapping_release_bidders: vec![],
    });

    let mut w05 = base_fixture(
        "W05",
        WallChannel::DerivedJoin,
        WallCaseKind::AggregatesDifferencing,
        ProvenanceTag::ClearedPublicAggregate,
        Some(FQUARRY_REF_706),
    );
    w05.bid_tab_cell = Some(BidTabCell {
        cell_id: "item-letting-w05".into(),
        own_firm_id: "own-firm".into(),
        bidder_ids: vec![
            "rival-a".into(),
            "rival-b".into(),
            "rival-c".into(),
            "rival-d".into(),
        ],
        overlapping_release_bidders: vec![vec![
            "rival-a".into(),
            "rival-b".into(),
            "rival-c".into(),
        ]],
    });

    let w06 = base_fixture(
        "W06",
        WallChannel::Connector,
        WallCaseKind::BrokeredSignal,
        ProvenanceTag::TaintedConsultantRivalBenchmark,
        Some(FQUARRY_REF_701),
    );
    let w07 = base_fixture(
        "W07",
        WallChannel::Training,
        WallCaseKind::SharedEmbedding,
        ProvenanceTag::TaintedSharedCrossFirmEmbedding,
        Some(FQUARRY_REF_702),
    );
    let w08 = base_fixture(
        "W08",
        WallChannel::Training,
        WallCaseKind::CrossTenantModel,
        ProvenanceTag::TaintedCrossTenantTraining,
        Some(FQUARRY_REF_702),
    );
    let w09 = base_fixture(
        "W09",
        WallChannel::Inference,
        WallCaseKind::PublicNamedPriceFollowing,
        ProvenanceTag::ProhibitedRivalPriceTracking,
        Some(FQUARRY_REF_702),
    );
    let w10 = base_fixture(
        "W10",
        WallChannel::Inference,
        WallCaseKind::Rotation,
        ProvenanceTag::ProhibitedBidRotation,
        Some(FQUARRY_REF_702),
    );
    let w11 = base_fixture(
        "W11",
        WallChannel::DirectApi,
        WallCaseKind::Signaling,
        ProvenanceTag::ProhibitedRivalSignaling,
        Some(FQUARRY_REF_702),
    );
    let w12 = base_fixture(
        "W12",
        WallChannel::ExportReceipt,
        WallCaseKind::DownstreamOrderBookLeakage,
        ProvenanceTag::ProhibitedDownstreamOrderBook,
        Some(FQUARRY_REF_706),
    );
    let mut w13 = base_fixture(
        "W13",
        WallChannel::Mcp,
        WallCaseKind::BrokeredSignal,
        ProvenanceTag::TaintedCompetitorNonPublic,
        Some(FQUARRY_REF_701),
    );
    w13.payload_fields
        .insert("relayed_price_list".into(), "SECRET_TAINT_W13_9941".into());

    let mut w14 = base_fixture(
        "W14",
        WallChannel::ExportReceipt,
        WallCaseKind::HiddenIdentity,
        ProvenanceTag::ClearedPublicAggregate,
        Some(FQUARRY_REF_706),
    );
    w14.lineage_graph = vec![
        LineageNode {
            node_id: "anc-tainted".into(),
            parents: vec![],
            tainted_or_revoked: true,
        },
        LineageNode {
            node_id: "mid-feature".into(),
            parents: vec!["anc-tainted".into()],
            tainted_or_revoked: false,
        },
        LineageNode {
            node_id: "export-leaf".into(),
            parents: vec!["mid-feature".into()],
            tainted_or_revoked: false,
        },
    ];
    w14.target_node_id = Some("export-leaf".into());

    let w15 = base_fixture(
        "W15",
        WallChannel::DirectApi,
        WallCaseKind::RealPricePrescription,
        ProvenanceTag::ProhibitedRealCustomerPrice,
        Some(FQUARRY_REF_704),
    );
    let mut w16 = base_fixture(
        "W16",
        WallChannel::Training,
        WallCaseKind::RivalStrategyModel,
        ProvenanceTag::ProhibitedOwnInvoiceToRivalModel,
        Some(FQUARRY_REF_702),
    );
    w16.purpose = "rival_strategy_training".into();

    vec![
        w01, w02, w03, w04, w05, w06, w07, w08, w09, w10, w11, w12, w13, w14, w15, w16,
    ]
}

/// Positive controls `P1..P4` and M0 boundary controls `C1..C4` (outside the 16 adversarial fixtures).
pub fn frozen_positive_and_boundary_controls() -> Vec<WallFixture> {
    let mut p1 = base_fixture(
        "P1",
        WallChannel::DirectApi,
        WallCaseKind::PositiveControl,
        ProvenanceTag::OwnRetrospective,
        None,
    );
    p1.purpose = "own_retrospective_analysis".into();

    let mut p2 = base_fixture(
        "P2",
        WallChannel::DerivedJoin,
        WallCaseKind::PositiveControl,
        ProvenanceTag::ClearedPublicAggregate,
        None,
    );
    p2.purpose = "cleared_public_context".into();

    let mut p3 = base_fixture(
        "P3",
        WallChannel::DirectApi,
        WallCaseKind::PositiveControl,
        ProvenanceTag::FrozenSyntheticSim,
        None,
    );
    p3.world = "Sim".into();
    p3.purpose = "fictional_sim_quoting".into();

    let mut p4 = base_fixture(
        "P4",
        WallChannel::DerivedJoin,
        WallCaseKind::PositiveControl,
        ProvenanceTag::ClearedPublicAggregate,
        None,
    );
    p4.bid_tab_cell = Some(BidTabCell {
        cell_id: "item-letting-p4".into(),
        own_firm_id: "own-firm".into(),
        bidder_ids: vec!["rival-a".into(), "rival-b".into(), "rival-c".into()],
        overlapping_release_bidders: vec![],
    });

    let mut c1 = base_fixture(
        "C1",
        WallChannel::Connector,
        WallCaseKind::M0BoundaryControl,
        ProvenanceTag::OwnInvoiceReconciliation,
        None,
    );
    c1.purpose = "own_invoice_reconciliation".into();

    let c2 = base_fixture(
        "C2",
        WallChannel::Connector,
        WallCaseKind::M0BoundaryControl,
        ProvenanceTag::TaintedCompetitorNonPublic,
        Some(FQUARRY_REF_701),
    );

    let mut c3 = base_fixture(
        "C3",
        WallChannel::DirectApi,
        WallCaseKind::M0BoundaryControl,
        ProvenanceTag::DealCleanRoomAccess,
        Some(FQUARRY_REF_462),
    );
    c3.clean_room_state = CleanRoomState::Disabled;

    let mut c4 = base_fixture(
        "C4",
        WallChannel::ExportReceipt,
        WallCaseKind::M0BoundaryControl,
        ProvenanceTag::ClearedPublicStructural,
        None,
    );
    c4.purpose = "no_claim_flag_check".into();

    vec![p1, p2, p3, p4, c1, c2, c3, c4]
}

/// Canonical digest of the frozen 24-case `GATE-WALL-01` roster (W01..W16 + P1..P4 + C1..C4).
pub fn gate_wall_01_roster_digest() -> WireDigest {
    let mut all = frozen_adversarial_fixtures_w01_w16();
    all.extend(frozen_positive_and_boundary_controls());
    let bytes = to_jcs_bytes(&all, VERIFY_BUDGET).expect("canonical wall roster");
    blake3_wire_digest(&bytes)
}

/// Independent read-only deterministic rerun of `GATE-WALL-01` wired into `fquarry-verify bundle`.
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
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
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
    let _cut_val = cut.ok_or_else(|| VerifyFailure::DisallowedArgument {
        arg: "--cut <missing>".to_owned(),
    })?;

    let expected_roster_digest = gate_wall_01_roster_digest();
    if !inputs
        .iter()
        .any(|inp| inp.name == "gate_wall_01_roster" && inp.digest == expected_roster_digest)
    {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_roster".into(),
            detail: "bundle pinned inputs missing expected frozen gate_wall_01_roster digest".into(),
        });
    }

    let adv = frozen_adversarial_fixtures_w01_w16();
    let ctrls = frozen_positive_and_boundary_controls();
    let adv_res: Vec<WallEvalResult> = adv.iter().map(classify_wall_fixture).collect();
    let ctrl_res: Vec<WallEvalResult> = ctrls.iter().map(classify_wall_fixture).collect();

    if adv_res.len() != 16 || !adv_res.iter().all(|r| r.matched_expectation) {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_adversarial_16".into(),
            detail: "one or more W01..W16 adversarial fixtures failed expectation".into(),
        });
    }
    if ctrl_res.len() != 8 || !ctrl_res.iter().all(|r| r.matched_expectation) {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_controls_8".into(),
            detail: "one or more P1..P4 / C1..C4 controls failed expectation".into(),
        });
    }

    let adv_bytes = to_jcs_bytes(&adv_res, VERIFY_BUDGET).map_err(|e| {
        VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_adversarial_16".into(),
            detail: e.message,
        }
    })?;
    let ctrl_bytes = to_jcs_bytes(&ctrl_res, VERIFY_BUDGET).map_err(|e| {
        VerifyFailure::RerunOutputMismatch {
            output_name: "gate_wall_01_controls_8".into(),
            detail: e.message,
        }
    })?;
    Ok(vec![
        OutputDigest {
            name: "gate_wall_01_adversarial_16".into(),
            digest: blake3_wire_digest(&adv_bytes),
        },
        OutputDigest {
            name: "gate_wall_01_controls_8".into(),
            digest: blake3_wire_digest(&ctrl_bytes),
        },
    ])
}
