//! Concurrent joint-release disclosure-history race test (`BD-019.02`, `GATE-DATA-01`, §38.7).
//!
//! Two individually admissible California SMARA release drafts (`Draft A`: `{op-1, op-2, op-3} = 90`;
//! `Draft B`: `{op-1, op-2, op-3, op-4} = 120`, whose combined release isolates `op-4 = 30`) race
//! concurrently against ONE fenced `fquarry-ledger::cell::Cell` disclosure-history head.
//!
//! Invariant proven: at most one (here, exactly one) draft is admitted to the journal, and the
//! competing draft gets a fresh joint-release check against the updated disclosure-history head
//! and refuses `FQUARRY-REF-252` (exit 7).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};
use std::thread;

use fquarry_core::data_contract::guards::{
    ConfCheckRequest, OperationAggregateCell, ReleasePurpose, evaluate_g_data_conf,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, ConfidentialityPredicate, ConfidentialityPredicateKind,
    ConfidentialityPredicateSet, FQUARRY_REF_252, LeadAgencyGroupingRef, PredicateScopeRef,
    ReleaseContextRef, SupportScopeRef,
};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalLimits, VerifiedJournal};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

const RACE_BUDGET: DecodeBudget = DecodeBudget::new(65_536, 65_536, 16, 1024);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleasePayload {
    schema: String,
    cell: OperationAggregateCell,
}

fn ca_predicate_set() -> ConfidentialityPredicateSet {
    ConfidentialityPredicateSet::empty().with_artifact_predicate(ConfidentialityPredicate {
        kind: ConfidentialityPredicateKind::CaPrc2207g {
            lead_agency_grouping: LeadAgencyGroupingRef("ca-smara-3plus".into()),
        },
        support: SupportScopeRef("ca.dmr_mines".into()),
        applicability: PredicateScopeRef("artifact".into()),
        authority: AuthorityInstrumentRef("CA PRC 2207(g)".into()),
        release_context: ReleaseContextRef("disclosure-history".into()),
    })
}

fn committed_history_cells(journal: &VerifiedJournal) -> Vec<OperationAggregateCell> {
    let mut cells = Vec::new();
    for entry in journal.entries() {
        if entry.frame().disposition == FrameDisposition::Committed {
            let (payload, _): (ReleasePayload, _) =
                from_strict_json(entry.request().body(), RACE_BUDGET)
                    .expect("committed disclosure-history frame carries valid ReleasePayload");
            cells.push(payload.cell);
        }
    }
    cells
}

#[derive(Debug, PartialEq, Eq)]
enum RaceOutcome {
    Admitted(String),
    Refused252 { code: String, exit: u8 },
}

fn submit_release_draft(
    cell: &Cell,
    draft_id: &str,
    draft: OperationAggregateCell,
    barrier: &Barrier,
) -> RaceOutcome {
    let preds = ca_predicate_set();
    let empty_known = BTreeMap::new();

    // 1. Both threads read the SAME initial disclosure-history head and confirm their own
    //    draft is individually admissible before racing on the barrier.
    let initial_journal = cell.read().expect("initial disclosure-history read");
    let initial_history = committed_history_cells(&initial_journal);
    let initial_check = ConfCheckRequest {
        corpus_id: "ca-dmr-race",
        predicates: &preds,
        provenance_tags: &[],
        purpose: ReleasePurpose::PublicExport,
        recipient_principal: "public",
        recipient_tenant: None,
        recipient_compartment: None,
        pii_stripped_clean: true,
        prior_released_cells: &initial_history,
        candidate_cells: std::slice::from_ref(&draft),
        known_single_operations: &empty_known,
        toarc_cells: &[],
        clean_room_admission: None,
    };
    evaluate_g_data_conf(&initial_check).expect("each draft is individually admissible alone");

    let payload = ReleasePayload {
        schema: "fquarry.disclosure-release.v1".to_owned(),
        cell: draft.clone(),
    };
    let payload_bytes = to_jcs_bytes(&payload, RACE_BUDGET).unwrap();
    let request = EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(&format!("occ-{draft_id}")).unwrap(),
            effect: DomainEffectKey::new(&format!("disclosure.{draft_id}")).unwrap(),
            transition: EffectTransitionKey::new(&format!("publish.{draft_id}")).unwrap(),
            phase: EffectPhase::Settled,
            predecessor: None,
        },
        &payload_bytes,
        RACE_BUDGET,
    )
    .unwrap();

    // Synchronize both threads so both start from the same initial head concurrently.
    barrier.wait();

    // 2. Race against the single fenced disclosure-history head; any stale writer/head triggers
    //    a fresh joint-release check against the updated committed head before retrying.
    for _attempt in 0..8 {
        let mut writer = match cell.claim_writer() {
            Ok(w) => w,
            Err(_) => continue,
        };
        let mut refused_252: Option<(String, u8)> = None;
        let commit_res = writer.commit_scoped(
            &request,
            |verified_prefix, _| {
                // Fresh joint-release check runs atomically under the exclusive cell lock
                // against the exact current committed disclosure-history head (§38.7).
                let history = committed_history_cells(verified_prefix);
                let check = ConfCheckRequest {
                    corpus_id: "ca-dmr-race",
                    predicates: &preds,
                    provenance_tags: &[],
                    purpose: ReleasePurpose::PublicExport,
                    recipient_principal: "public",
                    recipient_tenant: None,
                    recipient_compartment: None,
                    pii_stripped_clean: true,
                    prior_released_cells: &history,
                    candidate_cells: std::slice::from_ref(&draft),
                    known_single_operations: &empty_known,
                    toarc_cells: &[],
                    clean_room_admission: None,
                };
                if let Err(err) = evaluate_g_data_conf(&check) {
                    refused_252 = Some((err.code.clone(), err.exit_code));
                    return Err(CellError::PrePublicationAborted {
                        reason: "joint_release_differencing_refused",
                    });
                }
                Ok(())
            },
            |_verified_prefix, _req| Ok(FrameDisposition::Committed),
        );

        if let Some((code, exit)) = refused_252 {
            return RaceOutcome::Refused252 { code, exit };
        }

        match commit_res {
            Ok(committed) => {
                assert_eq!(committed.result.disposition, FrameDisposition::Committed);
                return RaceOutcome::Admitted(draft_id.to_owned());
            }
            Err(err) if err.exit_code() == 6 => {
                // Stale head or fenced epoch: loop and re-check against updated head.
                continue;
            }
            Err(other) => {
                panic!("unexpected cell error during disclosure race: {other}");
            }
        }
    }

    panic!("draft `{draft_id}` failed to settle within 8 fenced attempts");
}

#[test]
fn concurrent_joint_release_race_admits_at_most_one_and_refuses_252() {
    for trial in 0..10 {
        let tmp = TempDir::new().unwrap();
        let ctx = JournalContext::new(
            &format!("disclosure-history-trial-{trial}"),
            SimRunId::new(&format!("run-race-{trial}")).unwrap(),
            SimWorldId::new("world-disclosure").unwrap(),
            EvidenceCutId::new("cut.m0.disclosure").unwrap(),
        )
        .unwrap();
        let cell = Cell::open(tmp.path(), ctx, JournalLimits::default()).unwrap();

        let draft_a = OperationAggregateCell {
            cell_id: "draft-a".to_owned(),
            scope_key: "ca-county-kern".to_owned(),
            operation_ids: ["op-1", "op-2", "op-3"]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
            total_value: 90,
        };
        let draft_b = OperationAggregateCell {
            cell_id: "draft-b".to_owned(),
            scope_key: "ca-county-kern".to_owned(),
            operation_ids: ["op-1", "op-2", "op-3", "op-4"]
                .into_iter()
                .map(str::to_owned)
                .collect::<BTreeSet<_>>(),
            total_value: 120,
        };

        let barrier = Arc::new(Barrier::new(2));
        let cell_a = cell.clone();
        let barrier_a = Arc::clone(&barrier);
        let handle_a =
            thread::spawn(move || submit_release_draft(&cell_a, "draft-a", draft_a, &barrier_a));

        let cell_b = cell.clone();
        let barrier_b = Arc::clone(&barrier);
        let handle_b =
            thread::spawn(move || submit_release_draft(&cell_b, "draft-b", draft_b, &barrier_b));

        let res_a = handle_a.join().unwrap();
        let res_b = handle_b.join().unwrap();

        let outcomes = [res_a, res_b];
        let admitted_count = outcomes
            .iter()
            .filter(|o| matches!(o, RaceOutcome::Admitted(_)))
            .count();
        let refused_count = outcomes
            .iter()
            .filter(|o| {
                matches!(
                    o,
                    RaceOutcome::Refused252 { code, exit }
                        if code == FQUARRY_REF_252 && *exit == 7
                )
            })
            .count();

        assert_eq!(
            admitted_count, 1,
            "trial {trial}: expected exactly 1 admitted draft, got {outcomes:?}"
        );
        assert_eq!(
            refused_count, 1,
            "trial {trial}: expected losing draft to refuse FQUARRY-REF-252 (exit 7), got {outcomes:?}"
        );

        // Verify persisted disclosure-history journal contains strictly 1 committed release.
        let final_journal = cell.read().unwrap();
        let committed = committed_history_cells(&final_journal);
        assert_eq!(
            committed.len(),
            1,
            "trial {trial}: disclosure-history head must contain strictly 1 admitted release"
        );
    }
}
