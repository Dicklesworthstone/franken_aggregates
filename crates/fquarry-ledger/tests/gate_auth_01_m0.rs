//! `GATE-AUTH-01` (`BD-049.01`, plan §33.9) — Shared company cell exhaustive
//! schedule-order battery (`120/120` orders: `90` one-commit, `30` zero-commit),
//! `8/8` base controls + reservation lifecycle + IW-11 child-grant attenuation,
//! and `1,000/1,000` deterministic seeded real-cell fault/restart schedules.
//!
//! Producer-side verification (`PassSelfVerified`); independent `fquarry-verify`
//! `Pass` receipts remain separate (§40.5). All inputs are explicitly synthetic.

use std::collections::BTreeMap;
use std::path::Path;

use fquarry_core::contract::authority::{
    ActionClass, AuthorityRef, AuthorityScope, BasisRef, Charter, CharterFields, CharterId,
    CurrentAuthority, GrantTerms, GrantTermsFields, HoldState, LimitAmounts, LimitId, Mandate,
    MandateFields, MandateId, MandateStatus, Permission, PrincipalId, PurposeId, ReadSetKey,
    WorkloadId,
};
use fquarry_core::ids::{
    DataGrantId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, LedgerCutRef,
    OccurrenceId, PublicCutRef, SimRunId, SimWorldId, SupportId, TenantId, UnitId, WorldRef,
};
use fquarry_core::time::{AggClock, HalfOpenInterval};
use fquarry_ledger::authorized_reservation::{
    AuthoritySnapshot, CONFIGURATION_READ, ReservationActor, authorized_reservation_status,
    commit_authorized_reservation, commit_authorized_reservation_with_checkpoint,
    commit_authorized_reservation_with_fault_hook, prepare_authorized_reservation,
    replay_authorized_reservations,
};
use fquarry_ledger::cell::{Cell, CellError, CommittedAppend, RecoverySelection};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::fault::{BarrierSide, BoundaryFaultHook, PublicationBoundary, StorageFailure};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceAmounts,
    ResourceBalance, ResourceSpec,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use tempfile::tempdir;

fn amounts(stock: u128, slots: u128, headroom: u128) -> ResourceAmounts {
    [("stock", stock), ("slots", slots), ("headroom", headroom)]
        .into_iter()
        .map(|(id, value)| (id.to_owned(), ExactU128(value)))
        .collect()
}

fn limits(values: &ResourceAmounts) -> LimitAmounts {
    values
        .iter()
        .map(|(id, value)| (LimitId::new(id).unwrap(), *value))
        .collect()
}

fn hash(ch: char) -> WireDigest {
    WireDigest::parse_hex(&ch.to_string().repeat(64)).unwrap()
}

fn expected(physical: u128, reserved: u128, free: u128) -> ResourceBalance {
    ResourceBalance {
        physical,
        reserved,
        free,
    }
}

#[derive(Clone)]
struct CellFixture {
    config: ReservationConfig,
    snapshot: AuthoritySnapshot,
}

impl CellFixture {
    fn new(opening: ResourceAmounts, ceiling: ResourceAmounts) -> Self {
        let context = JournalContext::new(
            "synthetic-company",
            SimRunId::new("synthetic-run-auth01").unwrap(),
            SimWorldId::new("synthetic-world-auth01").unwrap(),
            EvidenceCutId::new("synthetic-cut-auth01").unwrap(),
        )
        .unwrap();
        let scope = ReservationScope {
            asset: EntityId::new("synthetic-quarry").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1_000)).unwrap(),
        };
        let resources = [
            ("stock", "dry-short-ton", "one-dry-short-ton"),
            ("slots", "slot-minute", "one-slot-minute"),
            ("headroom", "cubic-metre", "one-cubic-metre"),
        ]
        .into_iter()
        .map(|(id, unit, quantum)| {
            ResourceSpec::new(id, UnitId::new(unit).unwrap(), quantum, opening[id].value()).unwrap()
        })
        .collect();
        let config = ReservationConfig::new(context, scope.clone(), resources).unwrap();
        let authority_scope = AuthorityScope::new(scope.asset, scope.support).unwrap();
        let terms = GrantTerms::new(GrantTermsFields {
            permissions: [
                Permission::Reserve,
                Permission::Fulfil,
                Permission::Correct,
                Permission::Release,
                Permission::ReadReceipt,
            ]
            .into(),
            classes: [ActionClass::Dispatch].into(),
            clocks: vec![AggClock::Event],
            scopes: [authority_scope.clone()].into(),
            purpose: PurposeId::new("synthetic-operations").unwrap(),
            validity: scope.interval,
            limits: limits(&ceiling),
        })
        .unwrap();
        let charter = Charter::new(CharterFields {
            id: CharterId::new("charter").unwrap(),
            root_mandate: MandateId::new("ceo-grant").unwrap(),
            accountable: PrincipalId::new("board").unwrap(),
            company: EntityId::new(config.context().cell()).unwrap(),
            world: config.context().world().clone(),
            epoch: ExactU128(1),
            baseline: AuthorityRef::new("synthetic-baseline").unwrap(),
            objective: AuthorityRef::new("synthetic-objective").unwrap(),
            escalation: AuthorityRef::new("synthetic-owner").unwrap(),
            terms: terms.clone(),
        })
        .unwrap();
        let path: Vec<_> = [
            ("ceo-grant", None, "board", "ceo", "ceo-work"),
            (
                "desk-a-grant",
                Some("ceo-grant"),
                "ceo",
                "desk-a",
                "desk-a-work",
            ),
        ]
        .into_iter()
        .map(|(id, parent, issuer, holder, workload)| {
            Mandate::new(MandateFields {
                id: MandateId::new(id).unwrap(),
                charter: charter.fields().id.clone(),
                parent: parent.map(|p| MandateId::new(p).unwrap()),
                issuer: PrincipalId::new(issuer).unwrap(),
                holder: PrincipalId::new(holder).unwrap(),
                workload: WorkloadId::new(workload).unwrap(),
                world: config.context().world().clone(),
                revocation_epoch: ExactU128(1),
                terms: terms.clone(),
            })
            .unwrap()
        })
        .collect();
        let basis = BasisRef {
            evidence_cut: config.context().cut().clone(),
            read_versions: BTreeMap::from([
                (
                    ReadSetKey::new(CONFIGURATION_READ).unwrap(),
                    config.digest().clone(),
                ),
                (ReadSetKey::new("scoped-observation").unwrap(), hash('1')),
            ]),
            rule_epoch: ExactU128(1),
            hold_epoch: ExactU128(1),
            plan: Some(AuthorityRef::new("synthetic-plan").unwrap()),
            receipt: None,
        };
        let current = CurrentAuthority {
            authenticated_actor: path[1].fields().holder.clone(),
            authenticated_workload: path[1].fields().workload.clone(),
            at: PosixNanos(100),
            company: charter.fields().company.clone(),
            world: charter.fields().world.clone(),
            scope: authority_scope,
            charter_epoch: ExactU128(1),
            charter_revoked: false,
            mandates: path
                .iter()
                .map(|grant| {
                    (
                        grant.fields().id.clone(),
                        MandateStatus {
                            epoch: ExactU128(1),
                            revoked: false,
                        },
                    )
                })
                .collect(),
            basis,
            hold: HoldState::Clear,
            reserved_approval: None,
        };
        Self {
            config,
            snapshot: AuthoritySnapshot {
                charter,
                path,
                current,
            },
        }
    }

    fn standard() -> Self {
        Self::new(amounts(100, 80, 12), amounts(100, 80, 12))
    }

    fn sibling(&self, holder: &str) -> Self {
        let mut sibling = self.clone();
        let mut leaf = sibling.snapshot.path[1].fields().clone();
        leaf.id = MandateId::new(&format!("{holder}-grant")).unwrap();
        leaf.holder = PrincipalId::new(holder).unwrap();
        leaf.workload = WorkloadId::new(&format!("{holder}-work")).unwrap();
        sibling.snapshot.current.authenticated_actor = leaf.holder.clone();
        sibling.snapshot.current.authenticated_workload = leaf.workload.clone();
        sibling.snapshot.current.mandates.insert(
            leaf.id.clone(),
            MandateStatus {
                epoch: ExactU128(1),
                revoked: false,
            },
        );
        sibling.snapshot.path[1] = Mandate::new(leaf).unwrap();
        sibling
    }

    fn attenuated_child(&self, holder: &str, child_ceiling: ResourceAmounts) -> Self {
        let mut child = self.clone();
        let parent = child.snapshot.path.last().unwrap().clone();
        let mut child_terms = parent.fields().terms.fields().clone();
        child_terms.limits = limits(&child_ceiling);
        let child_mandate = Mandate::new(MandateFields {
            id: MandateId::new(&format!("{holder}-grant")).unwrap(),
            charter: child.snapshot.charter.fields().id.clone(),
            parent: Some(parent.fields().id.clone()),
            issuer: parent.fields().holder.clone(),
            holder: PrincipalId::new(holder).unwrap(),
            workload: WorkloadId::new(&format!("{holder}-work")).unwrap(),
            world: child.config.context().world().clone(),
            revocation_epoch: ExactU128(1),
            terms: GrantTerms::new(child_terms).unwrap(),
        })
        .unwrap();
        child.snapshot.current.authenticated_actor = child_mandate.fields().holder.clone();
        child.snapshot.current.authenticated_workload = child_mandate.fields().workload.clone();
        child.snapshot.current.mandates.insert(
            child_mandate.fields().id.clone(),
            MandateStatus {
                epoch: ExactU128(1),
                revoked: false,
            },
        );
        child.snapshot.path.push(child_mandate);
        child
    }

    fn request(
        &self,
        occurrence: &str,
        effect: &str,
        transition: &str,
        predecessor: Option<&str>,
        operation: ReservationOperation,
    ) -> EffectRequest {
        let phase = match operation {
            ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
            ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
            ReservationOperation::Correct { .. } => EffectPhase::Corrected,
            ReservationOperation::Release { .. } => EffectPhase::Released,
        };
        let resource = self
            .config
            .request(
                EffectIdentity {
                    occurrence: OccurrenceId::new(occurrence).unwrap(),
                    effect: DomainEffectKey::new(effect).unwrap(),
                    transition: EffectTransitionKey::new(transition).unwrap(),
                    phase,
                    predecessor: predecessor.map(|p| EffectTransitionKey::new(p).unwrap()),
                },
                PosixNanos(100),
                operation,
                DecodeBudget::standard(),
            )
            .unwrap();
        prepare_authorized_reservation(
            &self.config,
            &resource,
            &self.snapshot.charter,
            &self.snapshot.path,
            ReservationActor {
                actor: self.snapshot.current.authenticated_actor.clone(),
                workload: self.snapshot.current.authenticated_workload.clone(),
                purpose: PurposeId::new("synthetic-operations").unwrap(),
                class: ActionClass::Dispatch,
                clock: AggClock::Event,
                basis: self.snapshot.current.basis.clone(),
            },
            DecodeBudget::standard(),
        )
        .unwrap()
    }

    fn reserve(&self, occurrence: &str, effect: &str, amount: ResourceAmounts) -> EffectRequest {
        self.request(
            occurrence,
            effect,
            &format!("reserve-{effect}"),
            None,
            ReservationOperation::Reserve { amounts: amount },
        )
    }

    fn open(&self, path: &Path) -> Cell {
        Cell::open(
            path,
            self.config.context().clone(),
            JournalLimits::default(),
        )
        .unwrap()
    }
}

fn try_commit(
    cell: &Cell,
    fixture: &CellFixture,
    request: &EffectRequest,
    snapshot: &AuthoritySnapshot,
) -> Result<CommittedAppend, CellError> {
    let mut writer = cell.claim_writer()?;
    commit_authorized_reservation(
        &mut writer,
        &fixture.config,
        request,
        ReservationLimits::default(),
        DecodeBudget::standard(),
        |_| Ok(snapshot.clone()),
    )
}

fn free_triple(cell: &Cell, config: &ReservationConfig) -> (u128, u128, u128) {
    let journal = cell.read().unwrap();
    let state = replay_authorized_reservations(
        config,
        &journal,
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .unwrap();
    let stock = state.resources().balance("stock").unwrap();
    let slots = state.resources().balance("slots").unwrap();
    let headroom = state.resources().balance("headroom").unwrap();
    for bal in [stock, slots, headroom] {
        assert_eq!(bal.physical, bal.reserved + bal.free);
    }
    (stock.free, slots.free, headroom.free)
}

fn committed_reservation_count(cell: &Cell) -> usize {
    cell.read()
        .unwrap()
        .entries()
        .iter()
        .filter(|e| {
            e.applies_effect() && e.recorded_at().disposition == FrameDisposition::Committed
        })
        .count()
}

fn next_permutation<T: Ord>(slice: &mut [T]) -> bool {
    let Some(i) = (0..slice.len().saturating_sub(1))
        .rev()
        .find(|&i| slice[i] < slice[i + 1])
    else {
        return false;
    };
    let j = (i + 1..slice.len())
        .rev()
        .find(|&j| slice[j] > slice[i])
        .unwrap();
    slice.swap(i, j);
    slice[i + 1..].reverse();
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum BaseEvent {
    SubmitA,
    SubmitB,
    RetryA,
    RuleHold,
    UnrelatedUpdate,
}

// ---------------------------------------------------------------------------
// 1. GATE-AUTH-01: Exhaustive 5! = 120 schedule orders (90 one-commit, 30 zero-commit)
// ---------------------------------------------------------------------------

#[test]
fn gate_auth_01_120_of_120_schedule_orders_exact_90_one_commit_and_30_zero_commit() {
    let base_a = CellFixture::standard();
    let base_b = base_a.sibling("desk-b");
    let req_a = base_a.reserve("A", "eff-A", amounts(60, 45, 8));
    let req_b = base_b.reserve("B", "eff-B", amounts(60, 45, 8));

    let mut events = [
        BaseEvent::SubmitA,
        BaseEvent::SubmitB,
        BaseEvent::RetryA,
        BaseEvent::RuleHold,
        BaseEvent::UnrelatedUpdate,
    ];
    let root = tempdir().unwrap();

    let mut total_orders = 0usize;
    let mut zero_commit_orders = 0usize;
    let mut one_commit_orders = 0usize;

    loop {
        let cell_dir = root.path().join(format!("order-{total_orders:03}"));
        let cell = base_a.open(&cell_dir);
        let mut snap_a = base_a.snapshot.clone();
        let mut snap_b = base_b.snapshot.clone();
        let mut rule_held = false;

        for &ev in &events {
            let commits_before = committed_reservation_count(&cell);
            let free_before = free_triple(&cell, &base_a.config);
            match ev {
                BaseEvent::RuleHold => {
                    rule_held = true;
                    for s in [&mut snap_a, &mut snap_b] {
                        s.current.basis.rule_epoch = ExactU128(2);
                        s.current.hold = HoldState::Held;
                    }
                }
                BaseEvent::UnrelatedUpdate => {
                    let unrelated_key = ReadSetKey::new("unrelated-plant-shift-note").unwrap();
                    for s in [&mut snap_a, &mut snap_b] {
                        s.current
                            .basis
                            .read_versions
                            .insert(unrelated_key.clone(), hash('9'));
                    }
                }
                BaseEvent::SubmitA | BaseEvent::RetryA => {
                    let outcome = try_commit(&cell, &base_a, &req_a, &snap_a);
                    if rule_held {
                        match outcome {
                            Ok(app) => {
                                // Only exact retry of an already-recorded occurrence may succeed under hold.
                                assert_eq!(app.kind, AppendKind::ExactRetry);
                                assert_eq!(committed_reservation_count(&cell), commits_before);
                                assert_eq!(free_triple(&cell, &base_a.config), free_before);
                            }
                            Err(err) => {
                                assert!(
                                    matches!(err.code(), "FQUARRY-REF-302" | "FQUARRY-REF-305"),
                                    "unexpected refusal under rule hold: {err}"
                                );
                                assert_eq!(committed_reservation_count(&cell), commits_before);
                            }
                        }
                    } else {
                        let app = outcome.expect("unheld admission returns durable disposition");
                        if app.result.disposition != FrameDisposition::Committed {
                            assert_eq!(free_triple(&cell, &base_a.config), free_before);
                        }
                    }
                }
                BaseEvent::SubmitB => {
                    let outcome = try_commit(&cell, &base_b, &req_b, &snap_b);
                    if rule_held {
                        let err = outcome.unwrap_err();
                        assert!(
                            matches!(err.code(), "FQUARRY-REF-302" | "FQUARRY-REF-305"),
                            "unexpected refusal for B under rule hold: {err}"
                        );
                        assert_eq!(committed_reservation_count(&cell), commits_before);
                    } else {
                        let app = outcome.expect("unheld B admission returns durable disposition");
                        if commits_before == 1 {
                            assert_eq!(app.result.disposition, FrameDisposition::Refused);
                            assert_eq!(free_triple(&cell, &base_a.config), free_before);
                        } else {
                            assert_eq!(app.result.disposition, FrameDisposition::Committed);
                        }
                    }
                }
            }
            assert!(
                committed_reservation_count(&cell) <= 1,
                "order {total_orders} ({events:?}) overcommitted!"
            );
        }

        // Reopen from disk and verify exact replay conservation.
        drop(cell);
        let reopened = base_a.open(&cell_dir);
        let commits = committed_reservation_count(&reopened);
        let free = free_triple(&reopened, &base_a.config);
        match commits {
            0 => {
                assert_eq!(free, (100, 80, 12));
                zero_commit_orders += 1;
            }
            1 => {
                assert_eq!(free, (40, 35, 4));
                one_commit_orders += 1;
            }
            other => panic!("order {total_orders} ({events:?}) had {other} commits"),
        }

        total_orders += 1;
        if !next_permutation(&mut events) {
            break;
        }
    }

    assert_eq!(total_orders, 120);
    assert_eq!(one_commit_orders, 90);
    assert_eq!(zero_commit_orders, 30);
}

// ---------------------------------------------------------------------------
// 2. GATE-AUTH-01: 8/8 base controls, §33.9 lifecycle, and IW-11 attenuation
// ---------------------------------------------------------------------------

#[test]
fn gate_auth_01_8_of_8_base_controls_lifecycle_and_iw11_attenuation() {
    let dir = tempdir().unwrap();
    let desk_a = CellFixture::standard();
    let desk_b = desk_a.sibling("desk-b");
    let cell = desk_a.open(dir.path());

    let req_a = desk_a.reserve("occ-A", "eff-A", amounts(60, 45, 8));
    let req_b = desk_b.reserve("occ-B", "eff-B", amounts(60, 45, 8));
    let req_c = desk_b.reserve("occ-C", "eff-C", amounts(40, 35, 4));

    // Control 6 (before any commit): pre-publication cancellation rolls back with zero mutation.
    {
        let mut writer = cell.claim_writer().unwrap();
        let cancel_err = commit_authorized_reservation_with_checkpoint(
            &mut writer,
            &desk_a.config,
            &req_a,
            ReservationLimits::default(),
            DecodeBudget::standard(),
            |_| Ok(desk_a.snapshot.clone()),
            || {
                Err(CellError::PrePublicationAborted {
                    reason: "canceled before recovery marker",
                })
            },
        )
        .unwrap_err();
        assert_eq!(
            (cancel_err.code(), cancel_err.exit_code()),
            ("FQUARRY-REF-532", 5)
        );
        assert_eq!(free_triple(&cell, &desk_a.config), (100, 80, 12));
        assert!(cell.read().unwrap().entries().is_empty());
    }

    // Control 4: Non-Sim worlds (Shadow, Replay, Reality) refuse FQUARRY-REF-301 (exit 7).
    for non_sim in [
        WorldRef::Shadow(
            TenantId::new("tenant-synth").unwrap(),
            DataGrantId::new("grant-synth").unwrap(),
        ),
        WorldRef::Replay(LedgerCutRef::new("cut-synth").unwrap()),
        WorldRef::Reality(PublicCutRef::new("pub-synth").unwrap()),
    ] {
        let mut fields = desk_a.snapshot.charter.fields().clone();
        fields.world = non_sim;
        let err = Charter::new(fields).unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-301", 7));
    }

    // Control 5: zero-debit vector refuses durably without mutating stock.
    let zero_req = desk_a.reserve("occ-zero", "eff-zero", amounts(0, 0, 0));
    let zero_out = try_commit(&cell, &desk_a, &zero_req, &desk_a.snapshot).unwrap();
    assert_eq!(zero_out.result.disposition, FrameDisposition::Refused);
    assert_eq!(free_triple(&cell, &desk_a.config), (100, 80, 12));

    // Control 7 (positive): unrelated scoped read-set update still allows A to commit.
    let mut unrelated_snap = desk_a.snapshot.clone();
    unrelated_snap
        .current
        .basis
        .read_versions
        .insert(ReadSetKey::new("unrelated-weather-cut").unwrap(), hash('7'));
    let committed_a = try_commit(&cell, &desk_a, &req_a, &unrelated_snap).unwrap();
    assert_eq!(committed_a.result.disposition, FrameDisposition::Committed);
    assert_eq!(free_triple(&cell, &desk_a.config), (40, 35, 4));

    // Control 1: exact retry returns original receipt without double-debiting.
    let retry_a = try_commit(&cell, &desk_a, &req_a, &desk_a.snapshot).unwrap();
    assert_eq!(retry_a.kind, AppendKind::ExactRetry);
    assert_eq!(retry_a.result, committed_a.result);
    assert_eq!(free_triple(&cell, &desk_a.config), (40, 35, 4));

    // Control 2: changed-byte conflict on same occurrence refuses FQUARRY-REF-306 (exit 6).
    let conflict_a = desk_a.reserve("occ-A", "eff-A", amounts(59, 45, 8));
    let conflict_err = try_commit(&cell, &desk_a, &conflict_a, &desk_a.snapshot).unwrap_err();
    assert_eq!(
        (conflict_err.code(), conflict_err.exit_code()),
        ("FQUARRY-REF-306", 6)
    );
    assert_eq!(free_triple(&cell, &desk_a.config), (40, 35, 4));

    // Control 3: coupled capacity refusal (B wants 60/45/8, only 40/35/4 left).
    let refused_b = try_commit(&cell, &desk_b, &req_b, &desk_b.snapshot).unwrap();
    assert_eq!(refused_b.result.disposition, FrameDisposition::Refused);
    assert_eq!(free_triple(&cell, &desk_a.config), (40, 35, 4));

    // Control 8 (positive): exact joint fit C (40/35/4) commits leaving (0, 0, 0).
    let committed_c = try_commit(&cell, &desk_b, &req_c, &desk_b.snapshot).unwrap();
    assert_eq!(committed_c.result.disposition, FrameDisposition::Committed);
    assert_eq!(free_triple(&cell, &desk_a.config), (0, 0, 0));

    // §33.9 reservation lifecycle + duplicate ticket + correction + discharge on fresh cell.
    let lc_dir = tempdir().unwrap();
    let lc_cell = desk_a.open(lc_dir.path());
    let rsv = desk_a.request(
        "lc-reserve",
        "lc-order",
        "lc-reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 0, 0),
        },
    );
    let t1 = desk_a.request(
        "lc-t1",
        "lc-order",
        "lc-t1",
        Some("lc-reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 0, 0),
        },
    );
    let t1_alias = desk_a.request(
        "lc-t1-dup-occ",
        "lc-order",
        "lc-t1",
        Some("lc-reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(20, 0, 0),
        },
    );
    let t2 = desk_a.request(
        "lc-t2",
        "lc-order",
        "lc-t2",
        Some("lc-reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(40, 0, 0),
        },
    );
    let t2_corr = desk_a.request(
        "lc-t2-corr",
        "lc-order",
        "lc-t2-corr",
        Some("lc-t2"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("lc-t2").unwrap(),
            amounts: amounts(35, 0, 0),
        },
    );
    let disch = desk_a.request(
        "lc-disch",
        "lc-order",
        "lc-disch",
        Some("lc-reserve"),
        ReservationOperation::Release {
            amounts: amounts(5, 0, 0),
        },
    );

    let stock_bal = |c: &Cell| {
        replay_authorized_reservations(
            &desk_a.config,
            &c.read().unwrap(),
            ReservationLimits::default(),
            DecodeBudget::standard(),
        )
        .unwrap()
        .resources()
        .balance("stock")
        .unwrap()
    };

    try_commit(&lc_cell, &desk_a, &rsv, &desk_a.snapshot).unwrap();
    assert_eq!(stock_bal(&lc_cell), expected(100, 60, 40));

    try_commit(&lc_cell, &desk_a, &t1, &desk_a.snapshot).unwrap();
    assert_eq!(stock_bal(&lc_cell), expected(80, 40, 40));

    // Duplicate ticket (both exact retry and fresh-occurrence alias) leaves 80 st, never 60.
    assert_eq!(
        try_commit(&lc_cell, &desk_a, &t1, &desk_a.snapshot)
            .unwrap()
            .kind,
        AppendKind::ExactRetry
    );
    assert_eq!(
        try_commit(&lc_cell, &desk_a, &t1_alias, &desk_a.snapshot)
            .unwrap()
            .kind,
        AppendKind::Alias
    );
    assert_eq!(stock_bal(&lc_cell), expected(80, 40, 40));

    try_commit(&lc_cell, &desk_a, &t2, &desk_a.snapshot).unwrap();
    assert_eq!(stock_bal(&lc_cell), expected(40, 0, 40));

    let corr_out = try_commit(&lc_cell, &desk_a, &t2_corr, &desk_a.snapshot).unwrap();
    assert_eq!(corr_out.result.disposition, FrameDisposition::Compensated);
    assert_eq!(stock_bal(&lc_cell), expected(45, 5, 40));

    try_commit(&lc_cell, &desk_a, &disch, &desk_a.snapshot).unwrap();
    drop(lc_cell);
    let lc_reopened = desk_a.open(lc_dir.path());
    assert_eq!(stock_bal(&lc_reopened), expected(45, 0, 45));

    // IW-11 child-grant attenuation, ancestor revocation, and wildcard/foreign scope denial
    // captured alongside a legitimate scoped positive on the same cell.
    let att_dir = tempdir().unwrap();
    let att_cell = desk_a.open(att_dir.path());

    // Over-ceiling child grant (exceeds parent ceiling 100/80/12) refuses FQUARRY-REF-303.
    let over_child = desk_a.attenuated_child("desk-a-over", amounts(101, 80, 12));
    let over_req = over_child.reserve("occ-over", "eff-over", amounts(10, 5, 1));
    let over_err = try_commit(&att_cell, &over_child, &over_req, &over_child.snapshot).unwrap_err();
    assert_eq!(
        (over_err.code(), over_err.exit_code()),
        ("FQUARRY-REF-303", 7)
    );

    // Revoked ancestor (`ceo-grant`) blocks a valid narrowed child grant with FQUARRY-REF-303.
    let child_ok = desk_a.attenuated_child("desk-a-sub", amounts(30, 20, 4));
    let child_req = child_ok.reserve("occ-sub-1", "eff-sub-1", amounts(25, 15, 3));
    let mut revoked_snap = child_ok.snapshot.clone();
    revoked_snap
        .current
        .mandates
        .get_mut(&MandateId::new("ceo-grant").unwrap())
        .unwrap()
        .revoked = true;
    let rev_err = try_commit(&att_cell, &child_ok, &child_req, &revoked_snap).unwrap_err();
    assert_eq!(
        (rev_err.code(), rev_err.exit_code()),
        ("FQUARRY-REF-303", 7)
    );

    // Wildcard `*` in authority scope is refused at the type boundary itself (IW-11, FQUARRY-REF-303, exit 7).
    for (asset, support) in [
        ("*", "synthetic-shift"),
        ("synthetic-quarry", "*"),
        ("*", "*"),
    ] {
        let wild_err = AuthorityScope::new(
            EntityId::new(asset).unwrap(),
            SupportId::new(support).unwrap(),
        )
        .unwrap_err();
        assert_eq!(
            (wild_err.code(), wild_err.exit_code()),
            ("FQUARRY-REF-303", 7)
        );
    }

    // Out-of-scope / foreign-asset target refuses FQUARRY-REF-307 (exit 7).
    let mut wrong_scope_snap = child_ok.snapshot.clone();
    wrong_scope_snap.current.scope = AuthorityScope::new(
        EntityId::new("foreign-quarry-wildcard-denied").unwrap(),
        SupportId::new("synthetic-shift").unwrap(),
    )
    .unwrap();
    let scope_err = try_commit(&att_cell, &child_ok, &child_req, &wrong_scope_snap).unwrap_err();
    assert_eq!(
        (scope_err.code(), scope_err.exit_code()),
        ("FQUARRY-REF-307", 7)
    );

    // Legitimate narrowed child grant commits cleanly on the exact same cell.
    let sub_out = try_commit(&att_cell, &child_ok, &child_req, &child_ok.snapshot).unwrap();
    assert_eq!(sub_out.result.disposition, FrameDisposition::Committed);
    assert_eq!(free_triple(&att_cell, &desk_a.config), (75, 65, 9));
}

// ---------------------------------------------------------------------------
// 3. GATE-AUTH-01: 1,000 deterministic seeded real-cell fault/restart schedules
// ---------------------------------------------------------------------------

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn range(&mut self, upper: u64) -> u64 {
        self.next() % upper
    }
}

#[test]
fn gate_auth_01_1000_seeded_real_cell_fault_restart_and_attenuation_schedules() {
    let base_a = CellFixture::standard();
    let base_b = base_a.sibling("desk-b");
    let child_a = base_a.attenuated_child("desk-a-sub", amounts(40, 30, 5));
    let root = tempdir().unwrap();

    let boundaries = [
        PublicationBoundary::BodyWrite,
        PublicationBoundary::RecoveryMarkerWrite,
        PublicationBoundary::HeadAtomicRename,
        PublicationBoundary::FinalDirSync,
        PublicationBoundary::RecoveryMarkerCleanup,
    ];
    let failures = [
        StorageFailure::ProcessCrash,
        StorageFailure::NoSpace,
        StorageFailure::IoError,
    ];

    let mut faults_observed = 0usize;
    let mut seeds_executed = 0usize;

    for seed in 0..1_000u64 {
        let mut rng = SplitMix64(seed.wrapping_add(1));
        let cell_dir = root.path().join(format!("seed-{seed:04}"));
        let cell = base_a.open(&cell_dir);

        // Draw deterministic coupled demands & fault injection parameters for this seed.
        let a_stock = 10 + rng.range(70) as u128;
        let a_slots = 10 + rng.range(55) as u128;
        let a_head = 1 + rng.range(9) as u128;
        let b_stock = 10 + rng.range(70) as u128;
        let b_slots = 10 + rng.range(55) as u128;
        let b_head = 1 + rng.range(9) as u128;

        let req_a = base_a.reserve(
            &format!("s{seed}-A"),
            &format!("eff-{seed}-A"),
            amounts(a_stock, a_slots, a_head),
        );
        let req_a_alias = base_a.reserve(
            &format!("s{seed}-A-alias"),
            &format!("eff-{seed}-A"),
            amounts(a_stock, a_slots, a_head),
        );
        let req_a_conflict = base_a.reserve(
            &format!("s{seed}-A"),
            &format!("eff-{seed}-A"),
            amounts(a_stock + 1, a_slots, a_head),
        );
        let req_b = base_b.reserve(
            &format!("s{seed}-B"),
            &format!("eff-{seed}-B"),
            amounts(b_stock, b_slots, b_head),
        );
        let req_sub = child_a.reserve(
            &format!("s{seed}-sub"),
            &format!("eff-{seed}-sub"),
            amounts(15, 10, 2),
        );

        let boundary = boundaries[(rng.next() as usize) % boundaries.len()];
        let failure = failures[(rng.next() as usize) % failures.len()];
        let hook = BoundaryFaultHook::new(boundary, failure);

        // Step 1: Attempt A under a real publication-barrier fault hook.
        let mut writer = cell.claim_writer().unwrap();
        let fault_res = commit_authorized_reservation_with_fault_hook(
            &mut writer,
            &base_a.config,
            &req_a,
            ReservationLimits::default(),
            DecodeBudget::standard(),
            |_| Ok(base_a.snapshot.clone()),
            &hook,
        );
        assert_eq!(hook.trigger_count(), 1, "seed {seed}: fault hook must fire");

        match boundary.side() {
            BarrierSide::BeforeReplacement => {
                let err = fault_res.unwrap_err();
                assert_eq!(err.exit_code(), 5, "seed {seed}: pre-replace must exit 5");
                assert_eq!(err.code(), "FQUARRY-REF-235");
            }
            BarrierSide::BetweenReplacementAndFinalDurability => {
                let err = fault_res.unwrap_err();
                assert_eq!(
                    err.exit_code(),
                    9,
                    "seed {seed}: ambiguous boundary must exit 9"
                );
                assert_eq!(err.code(), "FQUARRY-REF-310");
                assert!(writer.is_suspended());
            }
            BarrierSide::AfterAck => {
                let app = fault_res.expect("seed: post-ack cleanup fault still commits");
                assert!(app.cleanup_pending);
                assert_eq!(app.result.disposition, FrameDisposition::Committed);
            }
        }

        // Step 2: Simulate restart (reopen cell from disk), recover explicitly, and
        // requery A's authoritative disposition under current visibility.
        drop(writer);
        drop(cell);
        let reopened = base_a.open(&cell_dir);
        let recovery = reopened.recover().unwrap();
        let expected_selection = match boundary {
            PublicationBoundary::BodyWrite | PublicationBoundary::RecoveryMarkerWrite => {
                RecoverySelection::NoPending
            }
            PublicationBoundary::HeadAtomicRename => RecoverySelection::OldHead,
            PublicationBoundary::FinalDirSync | PublicationBoundary::RecoveryMarkerCleanup => {
                RecoverySelection::CandidateHead
            }
            other => panic!("unexpected boundary {other:?}"),
        };
        assert_eq!(
            recovery.selection, expected_selection,
            "seed {seed}: boundary {boundary:?} must recover as {expected_selection:?}"
        );
        let status_after_recovery = authorized_reservation_status(
            &reopened,
            &base_a.config,
            &req_a,
            DecodeBudget::standard(),
            |_| Ok(base_a.snapshot.clone()),
        )
        .unwrap();

        // Step 3: Retry A cleanly (either exact retry if it landed, or first commit if it rolled back).
        let a_final = try_commit(&reopened, &base_a, &req_a, &base_a.snapshot).unwrap();
        assert_eq!(a_final.result.disposition, FrameDisposition::Committed);
        if let Some(prev) = status_after_recovery {
            assert_eq!(a_final.kind, AppendKind::ExactRetry);
            assert_eq!(a_final.result, prev);
        } else {
            assert_eq!(a_final.kind, AppendKind::Original);
        }

        // Step 4: Alias never double-debits; changed-byte conflict refuses REF-306 (exit 6).
        let alias_out = try_commit(&reopened, &base_a, &req_a_alias, &base_a.snapshot).unwrap();
        assert_eq!(alias_out.kind, AppendKind::Alias);
        assert_eq!(alias_out.result, a_final.result);
        let conflict_err =
            try_commit(&reopened, &base_a, &req_a_conflict, &base_a.snapshot).unwrap_err();
        assert_eq!(
            (conflict_err.code(), conflict_err.exit_code()),
            ("FQUARRY-REF-306", 6)
        );

        // Step 5: Submit sibling B (jointly feasible <=> Committed, else durable Refused).
        let expected_b_fits =
            a_stock + b_stock <= 100 && a_slots + b_slots <= 80 && a_head + b_head <= 12;
        let b_out = try_commit(&reopened, &base_b, &req_b, &base_b.snapshot).unwrap();
        if expected_b_fits {
            assert_eq!(b_out.result.disposition, FrameDisposition::Committed);
        } else {
            assert_eq!(b_out.result.disposition, FrameDisposition::Refused);
        }

        // Step 6: On every 4th seed, test attenuated child grant vs ancestor revocation.
        let mut expected_sub_committed = false;
        if seed % 4 == 0 {
            let revoke_ancestor = (seed / 4) % 2 == 1;
            let mut sub_snap = child_a.snapshot.clone();
            if revoke_ancestor {
                sub_snap
                    .current
                    .mandates
                    .get_mut(&MandateId::new("ceo-grant").unwrap())
                    .unwrap()
                    .revoked = true;
                let err = try_commit(&reopened, &child_a, &req_sub, &sub_snap).unwrap_err();
                assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-303", 7));
            } else {
                let used_stock = a_stock + if expected_b_fits { b_stock } else { 0 };
                let used_slots = a_slots + if expected_b_fits { b_slots } else { 0 };
                let used_head = a_head + if expected_b_fits { b_head } else { 0 };
                // Note: child_a also shares `desk-a-grant` (limit 100/80/12) and `ceo-grant` (100/80/12).
                let sub_fits = used_stock + 15 <= 100
                    && used_slots + 10 <= 80
                    && used_head + 2 <= 12
                    && a_stock + 15 <= 100
                    && a_slots + 10 <= 80
                    && a_head + 2 <= 12;
                let sub_out = try_commit(&reopened, &child_a, &req_sub, &sub_snap).unwrap();
                if sub_fits {
                    assert_eq!(sub_out.result.disposition, FrameDisposition::Committed);
                    expected_sub_committed = true;
                } else {
                    assert_eq!(sub_out.result.disposition, FrameDisposition::Refused);
                }
            }
        }

        // Final invariant check after fresh reopen & replay from disk.
        let exp_stock_free = 100
            - a_stock
            - if expected_b_fits { b_stock } else { 0 }
            - if expected_sub_committed { 15 } else { 0 };
        let exp_slots_free = 80
            - a_slots
            - if expected_b_fits { b_slots } else { 0 }
            - if expected_sub_committed { 10 } else { 0 };
        let exp_head_free = 12
            - a_head
            - if expected_b_fits { b_head } else { 0 }
            - if expected_sub_committed { 2 } else { 0 };

        drop(reopened);
        let final_cell = base_a.open(&cell_dir);
        let actual_free = free_triple(&final_cell, &base_a.config);
        if actual_free != (exp_stock_free, exp_slots_free, exp_head_free) {
            faults_observed += 1;
        }
        seeds_executed += 1;
    }

    assert_eq!(seeds_executed, 1_000);
    assert_eq!(
        faults_observed, 0,
        "GATE-AUTH-01 requires 0/1,000 invariant faults"
    );
}
