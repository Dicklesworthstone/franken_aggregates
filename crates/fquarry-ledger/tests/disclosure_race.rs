//! `disclosure::admit` (`BD-019.02`, `GATE-DATA-01`, §38.7): a release joins the history only after a fresh
//! check together with everything released before it, also when two of them race.

use std::collections::BTreeMap;
use std::sync::Barrier;
use std::thread;

use fquarry_core::data_contract::guards::{
    ConfCheckRequest, OperationAggregateCell, PrintedSum, PublishedTable, ReleasePurpose,
    evaluate_g_data_conf,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, ConfidentialityPredicate, ConfidentialityPredicateKind,
    ConfidentialityPredicateSet, FQUARRY_REF_252, LeadAgencyGroupingRef, PredicateScopeRef,
    ReleaseContextRef, SupportScopeRef,
};
use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::disclosure::{DisclosureError, admit, history};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits};
use tempfile::TempDir;

fn california() -> ConfidentialityPredicateSet {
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

fn public_release<'a>(
    predicates: &'a ConfidentialityPredicateSet,
    known: &'a BTreeMap<String, i128>,
) -> ConfCheckRequest<'a> {
    ConfCheckRequest {
        corpus_id: "disclosure-history",
        predicates,
        provenance_tags: &[],
        purpose: ReleasePurpose::PublicExport,
        recipient_principal: "public",
        recipient_tenant: None,
        recipient_compartment: None,
        pii_stripped_clean: true,
        prior_released_cells: &[],
        candidate_cells: &[],
        known_single_operations: known,
        prior_released_tables: &[],
        candidate_tables: &[],
        toarc_cells: &[],
        clean_room_admission: None,
    }
}

fn empty_history(dir: &TempDir) -> Cell {
    let context = JournalContext::new(
        "disclosure-history",
        SimRunId::new("run-disclosure").unwrap(),
        SimWorldId::new("world-disclosure").unwrap(),
        EvidenceCutId::new("cut.m0.disclosure").unwrap(),
    )
    .unwrap();
    Cell::open(dir.path(), context, JournalLimits::default()).unwrap()
}

fn county_total(id: &str, operations: &[&str], total_value: i128) -> OperationAggregateCell {
    OperationAggregateCell {
        cell_id: id.to_owned(),
        scope_key: "ca-county-kern".to_owned(),
        operation_ids: operations.iter().map(|id| (*id).to_owned()).collect(),
        total_value,
    }
}

#[track_caller]
fn assert_refused(outcome: Result<(), DisclosureError>, reason: &str) {
    match outcome {
        Err(DisclosureError::Refused(error)) => {
            assert_eq!((error.code.as_str(), error.exit_code), (FQUARRY_REF_252, 7));
            assert_eq!(error.reason, reason);
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// `op-1..op-3` sum to 90 and `op-1..op-4` to 120. Each total may be released alone. Together they show
/// that `op-4` is 30.
#[test]
fn of_two_racing_releases_that_give_an_operation_away_exactly_one_is_admitted() {
    let (predicates, known) = (california(), BTreeMap::new());
    let drafts = [
        county_total("three", &["op-1", "op-2", "op-3"], 90),
        county_total("four", &["op-1", "op-2", "op-3", "op-4"], 120),
    ];
    for trial in 0..10 {
        let dir = TempDir::new().unwrap();
        let cell = empty_history(&dir);
        let start = Barrier::new(drafts.len());
        let outcomes = thread::scope(|scope| {
            let runs = drafts.each_ref().map(|draft| {
                let (cell, start) = (cell.clone(), &start);
                let request = ConfCheckRequest {
                    candidate_cells: std::slice::from_ref(draft),
                    ..public_release(&predicates, &known)
                };
                evaluate_g_data_conf(&request).expect("harmless alone");
                scope.spawn(move || {
                    start.wait();
                    admit(&cell, &draft.cell_id, &request).map(drop)
                })
            });
            runs.map(|run| run.join().unwrap())
        });
        let admitted = outcomes.iter().filter(|outcome| outcome.is_ok()).count();
        assert_eq!(admitted, 1, "trial {trial}: {outcomes:?}");
        for outcome in outcomes.into_iter().filter(Result::is_err) {
            assert_refused(outcome, "ca_prc_2207g_linear_differencing_recovery");
        }
        assert_eq!(history(&cell.read().unwrap()).unwrap().cells.len(), 1);
    }
}

/// Withheld: 86 6 22 18 | 4 4 8 12. The line totals leave 62 to 90 for the first value. Once the first two are
/// known to sum to 92, and the second is at most 10, it is 82 to 90.
#[test]
fn a_table_is_checked_against_the_tables_released_before_it() {
    let (predicates, known) = (ConfidentialityPredicateSet::empty(), BTreeMap::new());
    let dir = TempDir::new().unwrap();
    let cell = empty_history(&dir);
    let lines = PublishedTable {
        table_id: "sales".to_owned(),
        cells: vec![vec![None; 4]; 2],
        row_totals: vec![Some(132), Some(28)],
        col_totals: vec![Some(90), Some(10), Some(30), Some(30)],
        sums: Vec::new(),
    };
    let pair = PublishedTable {
        row_totals: vec![None; 2],
        col_totals: vec![None; 4],
        sums: vec![PrintedSum {
            cells: vec![(0, 0), (0, 1)],
            total: 92,
        }],
        ..lines.clone()
    };
    let release = |table| ConfCheckRequest {
        candidate_tables: std::slice::from_ref(table),
        ..public_release(&predicates, &known)
    };

    // A release that is known from elsewhere counts as well, and nothing is committed by a refusal.
    let known_from_elsewhere = ConfCheckRequest {
        prior_released_tables: std::slice::from_ref(&lines),
        ..release(&pair)
    };
    assert_refused(
        admit(&cell, "pair", &known_from_elsewhere).map(drop),
        "withheld_cell_exposed",
    );
    assert!(cell.read().unwrap().entries().is_empty());

    let first = admit(&cell, "pair", &release(&pair)).unwrap();
    assert_eq!(first.kind, AppendKind::Original);
    assert_refused(
        admit(&cell, "lines", &release(&lines)).map(drop),
        "withheld_cell_exposed",
    );

    // The same release again is the same entry. The same id with other content is not.
    let again = admit(&cell, "pair", &release(&pair)).unwrap();
    assert_eq!((again.kind, again.tip), (AppendKind::ExactRetry, first.tip));
    let other = PublishedTable {
        table_id: "stocks".to_owned(),
        ..lines.clone()
    };
    let clash = admit(&cell, "pair", &release(&other)).unwrap_err();
    assert_eq!((clash.code(), clash.exit_code()), ("FQUARRY-REF-306", 6));
    admit(&cell, "stocks", &release(&other)).unwrap();
    assert_eq!(
        history(&cell.read().unwrap()).unwrap().tables,
        [pair, other]
    );
}
