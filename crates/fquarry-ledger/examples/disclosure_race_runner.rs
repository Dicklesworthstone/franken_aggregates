#![forbid(unsafe_code)]
//! Pre-built executable runner for `BD-019.02` (`GATE-DATA-01`) E2E verification and
//! `fquarry-verify` `ExternalBinary` independent rerun (`--mode race` | `--mode verify-outputs`).

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::process::ExitCode;
use std::sync::{Arc, Barrier};
use std::thread;

use fquarry_core::data_contract::guards::{
    ConfCheckRequest, ExportMode, LicenceCheckRequest, OperationAggregateCell, ReleasePurpose,
    evaluate_g_data_conf, evaluate_g_data_lic,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, ColumnOrRecordLocator, ConfidentialityPredicate,
    ConfidentialityPredicateKind, ConfidentialityPredicateSet, FQUARRY_REF_251, FQUARRY_REF_252,
    FQUARRY_REF_253, FQUARRY_REF_264, FQUARRY_REF_460, IsolationBoundary, LeadAgencyGroupingRef,
    LicenceSet, LicenceTier, NoticeBundle, PredicateScopeRef, ReleaseContextRef, SourceGrantRef,
    SupportScopeRef, blake3_domain_digest,
};
use fquarry_core::data_contract::sources::{
    decode_mirror_roster_strict, decode_sources_registry_strict, is_private_or_nonfederal_source,
};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
    TenantId,
};
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalLimits, VerifiedJournal};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tempfile::TempDir;

const RACE_BUDGET: DecodeBudget = DecodeBudget::new(65_536, 65_536, 16, 1024);
const SOURCES_TOML: &str = include_str!("../../../registries/sources.toml");
const MIRROR_TOML: &str = include_str!("../../../registries/m0_week1_mirror.toml");
const T_NOW: PosixNanos = PosixNanos(1_795_996_800_000_000_000);
const T_START: PosixNanos = PosixNanos(1_767_225_600_000_000_000);
const T_END: PosixNanos = PosixNanos(1_893_456_000_000_000_000);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleasePayload {
    schema: String,
    cell: OperationAggregateCell,
}

#[derive(Debug, PartialEq, Eq)]
enum RaceOutcome {
    Admitted(String),
    Refused252 { code: String, exit: u8 },
}

#[derive(Serialize)]
struct OutputDigestWire {
    name: String,
    digest: WireDigest,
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

fn submit_release_draft(
    cell: &Cell,
    draft_id: &str,
    draft: OperationAggregateCell,
    barrier: &Barrier,
) -> RaceOutcome {
    let preds = ca_predicate_set();
    let empty_known = BTreeMap::new();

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
    let payload_bytes = to_jcs_bytes(&payload, RACE_BUDGET).expect("encode payload");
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
    .expect("construct effect request");

    barrier.wait();

    for _attempt in 0..8 {
        let mut writer = match cell.claim_writer() {
            Ok(w) => w,
            Err(_) => continue,
        };
        let mut refused_252: Option<(String, u8)> = None;
        let commit_res = writer.commit_scoped(
            &request,
            |verified_prefix, _| {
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
            Err(err) if err.exit_code() == 6 => continue,
            Err(other) => panic!("unexpected cell error during disclosure race: {other}"),
        }
    }
    panic!("draft `{draft_id}` failed to settle within 8 fenced attempts");
}

fn run_10_trial_disclosure_race() -> Result<WireDigest, String> {
    for trial in 0..10usize {
        let tmp = TempDir::new().map_err(|e| format!("tempdir: {e}"))?;
        let ctx = JournalContext::new(
            &format!("disclosure-history-trial-{trial}"),
            SimRunId::new(&format!("run-race-{trial}")).map_err(|e| e.to_string())?,
            SimWorldId::new("world-disclosure").map_err(|e| e.to_string())?,
            EvidenceCutId::new("cut.m0.disclosure").map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let cell =
            Cell::open(tmp.path(), ctx, JournalLimits::default()).map_err(|e| e.to_string())?;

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
        let bar_a = Arc::clone(&barrier);
        let h_a = thread::spawn(move || submit_release_draft(&cell_a, "draft-a", draft_a, &bar_a));
        let cell_b = cell.clone();
        let bar_b = Arc::clone(&barrier);
        let h_b = thread::spawn(move || submit_release_draft(&cell_b, "draft-b", draft_b, &bar_b));

        let res_a = h_a.join().map_err(|_| "thread A panicked".to_owned())?;
        let res_b = h_b.join().map_err(|_| "thread B panicked".to_owned())?;
        let outcomes = [res_a, res_b];
        let admitted = outcomes
            .iter()
            .filter(|o| matches!(o, RaceOutcome::Admitted(_)))
            .count();
        let refused = outcomes
            .iter()
            .filter(|o| {
                matches!(
                    o,
                    RaceOutcome::Refused252 { code, exit }
                        if code == FQUARRY_REF_252 && *exit == 7
                )
            })
            .count();
        if admitted != 1 || refused != 1 {
            return Err(format!(
                "trial {trial}: expected (1 admitted, 1 refused_252), got {outcomes:?}"
            ));
        }
        let final_journal = cell.read().map_err(|e| e.to_string())?;
        let committed = committed_history_cells(&final_journal);
        if committed.len() != 1 {
            return Err(format!(
                "trial {trial}: expected 1 committed cell, found {}",
                committed.len()
            ));
        }
    }
    let summary = json!({
        "schema": "fquarry.bd019_02.disclosure_race.v1",
        "trials": 10,
        "admitted_per_trial": 1,
        "refused_252_per_trial": 1,
        "refusal_code": FQUARRY_REF_252,
        "refusal_exit": 7,
    });
    let bytes = to_jcs_bytes(&summary, RACE_BUDGET).map_err(|e| e.to_string())?;
    Ok(blake3_domain_digest(
        "fquarry.bd019_02.disclosure_race.v1",
        &bytes,
    ))
}

fn run_data_contract_controls() -> Result<WireDigest, String> {
    let (sources_reg, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| e.to_string())?;
    let (_, mirror_digest) = decode_mirror_roster_strict(MIRROR_TOML).map_err(|e| e.to_string())?;

    // Verify scoped_predicates enforcement (Defect 2).
    let mut scoped_twin = ConfidentialityPredicateSet::empty();
    scoped_twin
        .scoped_predicates
        .entry(ColumnOrRecordLocator("col:cal".into()))
        .or_default()
        .insert(ConfidentialityPredicate {
            kind: ConfidentialityPredicateKind::TenantOperatorOnly {
                tenant_id: TenantId::new("tenant-alpha").unwrap(),
                compartment: fquarry_core::data_contract::rights::CompartmentId(
                    "TwinCalibration:plant-1".into(),
                ),
            },
            support: SupportScopeRef("mvc-2".into()),
            applicability: PredicateScopeRef("column".into()),
            authority: AuthorityInstrumentRef("FP-1".into()),
            release_context: ReleaseContextRef("verify".into()),
        });
    let empty_known = BTreeMap::new();
    let e_twin = evaluate_g_data_conf(&ConfCheckRequest {
        corpus_id: "verify-scoped",
        predicates: &scoped_twin,
        provenance_tags: &[],
        purpose: ReleasePurpose::PublicExport,
        recipient_principal: "public",
        recipient_tenant: None,
        recipient_compartment: None,
        pii_stripped_clean: true,
        prior_released_cells: &[],
        candidate_cells: &[],
        known_single_operations: &empty_known,
        toarc_cells: &[],
        clean_room_admission: None,
    })
    .unwrap_err();
    if e_twin.code != FQUARRY_REF_460 {
        return Err(format!(
            "expected 460 for scoped TwinCalibration, got {}",
            e_twin.code
        ));
    }

    // Verify exact rational RREF non-nested & 3-cell differencing (Defect 2).
    let ca_preds = ca_predicate_set();
    let prior_3c = [
        OperationAggregateCell {
            cell_id: "A".into(),
            scope_key: "ca-rref".into(),
            operation_ids: ["op1", "op2", "op3"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            total_value: 100,
        },
        OperationAggregateCell {
            cell_id: "B".into(),
            scope_key: "ca-rref".into(),
            operation_ids: ["op1", "op4", "op5"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            total_value: 120,
        },
    ];
    let cand_3c = [OperationAggregateCell {
        cell_id: "C".into(),
        scope_key: "ca-rref".into(),
        operation_ids: ["op2", "op3", "op4", "op5"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        total_value: 160,
    }];
    let e_rref = evaluate_g_data_conf(&ConfCheckRequest {
        corpus_id: "verify-rref",
        predicates: &ca_preds,
        provenance_tags: &[],
        purpose: ReleasePurpose::PublicExport,
        recipient_principal: "public",
        recipient_tenant: None,
        recipient_compartment: None,
        pii_stripped_clean: true,
        prior_released_cells: &prior_3c,
        candidate_cells: &cand_3c,
        known_single_operations: &empty_known,
        toarc_cells: &[],
        clean_room_admission: None,
    })
    .unwrap_err();
    if e_rref.code != FQUARRY_REF_252 {
        return Err(format!("expected 252 for 3-cell RREF, got {}", e_rref.code));
    }

    // Verify T3 verbatim cap preserved on LicenceSet & empty source_ids refused (Defect 3).
    let g = SourceGrantRef {
        grant_id: "grant.cgs".into(),
        source_id: "ca.cgs".into(),
        cut_id: EvidenceCutId::new("cut.m0.verify").unwrap(),
        artifact_class: "derived_claims".into(),
        purpose: "public_analysis".into(),
        recipient: "public".into(),
        valid_start_ns: T_START,
        valid_end_ns: T_END,
        terms_sha256: "a".repeat(64),
    };
    let set_cgs = LicenceSet::try_from_source(
        "ca.cgs",
        &LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 128,
        },
        "https://www.conservation.ca.gov/cgs",
        vec![g],
        None,
    )
    .map_err(|e| e.to_string())?;
    let e_cap = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "verify-t3-cap",
        source_ids: &["ca.cgs".into()],
        licence_set: &set_cgs,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "public",
        access_time: T_NOW,
        notice_bundle: None,
        verbatim_bytes: 129,
        max_t3_verbatim_bytes: usize::MAX,
        required_record_licences: &[],
    })
    .unwrap_err();
    if e_cap.code != FQUARRY_REF_264 {
        return Err(format!(
            "expected 264 for T3 verbatim cap, got {}",
            e_cap.code
        ));
    }
    let e_empty = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "verify-empty",
        source_ids: &[],
        licence_set: &set_cgs,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "public",
        access_time: T_NOW,
        notice_bundle: None,
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[],
    })
    .unwrap_err();
    if e_empty.code != FQUARRY_REF_253 {
        return Err(format!(
            "expected 253 for empty source_ids, got {}",
            e_empty.code
        ));
    }

    // Verify T4Banned constructor refusal & T1 sec.gov host check (Defects 3 & 4).
    let osm = sources_reg
        .sources
        .iter()
        .find(|s| s.source_id == "osm.landuse_quarry")
        .ok_or("missing osm.landuse_quarry")?;
    let e_t4 = LicenceSet::try_from_source(
        &osm.source_id,
        &osm.licence,
        &osm.terms_url,
        vec![],
        osm.clean_alternative.clone(),
    )
    .unwrap_err();
    if e_t4.code != FQUARRY_REF_251 {
        return Err(format!("expected 251 for T4Banned, got {}", e_t4.code));
    }
    if !is_private_or_nonfederal_source(
        "issuer.xbrl_rule_bypass",
        "https://data.sec.gov/api/xbrl/companyfacts/CIK0001.json?ref=ecfr.gov",
        "U.S. SEC",
    ) {
        return Err("sec.gov private-filer guard failed".into());
    }
    // Verify NoticeBundle rejects empty T2.
    let mut t2_empty = LicenceSet::empty();
    t2_empty
        .tiers
        .insert(fquarry_core::data_contract::rights::LicenceTierKey::T2);
    if NoticeBundle::build("t2-empty", "public", &t2_empty)
        .unwrap_err()
        .code
        != FQUARRY_REF_253
    {
        return Err("empty T2 NoticeBundle did not refuse 253".into());
    }

    let summary = json!({
        "schema": "fquarry.bd019_02.controls.v1",
        "sources_count": sources_reg.sources.len(),
        "sources_digest": sources_digest,
        "mirror_digest": mirror_digest,
        "scoped_twin_refusal": e_twin.code,
        "rref_3cell_refusal": e_rref.code,
        "t3_cap_refusal": e_cap.code,
        "empty_source_ids_refusal": e_empty.code,
        "t4_refusal": e_t4.code,
    });
    let bytes = to_jcs_bytes(&summary, RACE_BUDGET).map_err(|e| e.to_string())?;
    Ok(blake3_domain_digest("fquarry.bd019_02.controls.v1", &bytes))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut mode = "race".to_owned();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--mode" && i + 1 < args.len() {
            mode = args[i + 1].clone();
            i += 2;
        } else {
            i += 1;
        }
    }

    match mode.as_str() {
        "race" => match run_10_trial_disclosure_race() {
            Ok(dig) => {
                let out = json!({
                    "schema": "fquarry.bd019_02.disclosure_race_run.v1",
                    "trials": 10,
                    "all_trials_exact_one_admitted_one_refused_252": true,
                    "race_digest": dig,
                });
                println!("{}", serde_json::to_string(&out).unwrap());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("disclosure_race_runner failed: {e}");
                ExitCode::from(8)
            }
        },
        "verify-outputs" => {
            let controls_dig = match run_data_contract_controls() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("controls failed: {e}");
                    return ExitCode::from(8);
                }
            };
            let race_dig = match run_10_trial_disclosure_race() {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("race failed: {e}");
                    return ExitCode::from(8);
                }
            };
            let outputs = vec![
                OutputDigestWire {
                    name: "bd019_02:data_contract_controls".to_owned(),
                    digest: controls_dig,
                },
                OutputDigestWire {
                    name: "bd019_02:disclosure_race_10_trials".to_owned(),
                    digest: race_dig,
                },
            ];
            println!("{}", serde_json::to_string(&outputs).unwrap());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unsupported --mode `{other}`; expected `race` or `verify-outputs`");
            ExitCode::from(2)
        }
    }
}
