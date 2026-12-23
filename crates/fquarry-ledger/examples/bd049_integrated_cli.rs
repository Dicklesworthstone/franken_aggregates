//! Standalone CLI driver for parent `BD-049` (`WP-28`) used by `tests/e2e/bd-049.sh`.
//!
//! Subcommands:
//! - `digest <file>`
//! - `read-g2-disposition [--receipt <file>]`
//! - `select-lane --build-01 <hex> --build-03 <hex> --cut-01 <id> --cut-03 <id>
//!                --receipt-01 <id> --receipt-03 <id> [--g2-json <file>]
//!                [--disjoint-verified true|false]`
//! - `composed-release-replay --cell <dir> --lane-json <file>`
//! - `check-build-binding --build-01 <hex> --build-03 <hex> --cut-01 <id> --cut-03 <id>
//!                        [--g2-build <hex>]`
//!
//! Producer self-check only (`PassSelfVerified`); independent `fquarry-verify`
//! receipts remain separate (§40.5).

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_core::authz::arbiter::{
    AllocationLane, ArbiterDispositionKind, ArbiterOpportunity, BatchPool, FrozenTrace,
    PriorityClass, ResourceVector, allocate_disjoint, allocate_parent_fifo, allocate_pooled,
    b7_fixed_vs_pooled_known_answer_trace,
};
use fquarry_core::authz::lane::{
    AdmittedLaneRecord, ChildStageReceipt, FallbackIntegrationReceipt,
    GateAuth02RecordedDisposition, LaneSelectionInput, RecordedStratumVerdict,
    select_admitted_lane,
};
use fquarry_core::authz::obligation::{FQUARRY_REF_305, frozen_eight_held_cases};
use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::obligation_store::{
    ObligationStoreState, commit_obligation_release, commit_upsert_case,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::steplog::blake3_digest;
use serde_json::json;

fn required_strata() -> Vec<String> {
    vec![
        "firm-contract".into(),
        "desk-a-routine".into(),
        "desk-b-routine".into(),
        "rare-specialty".into(),
    ]
}

fn flag_val(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: bd049_integrated_cli <digest|read-g2-disposition|select-lane|composed-release-replay|check-build-binding>"
        );
        return ExitCode::from(2);
    };

    match cmd {
        "digest" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: bd049_integrated_cli digest <file>");
                return ExitCode::from(2);
            };
            let bytes = match fs::read(path) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("failed reading `{path}`: {e}");
                    return ExitCode::from(5);
                }
            };
            println!("{}", blake3_digest(&bytes).as_str());
            ExitCode::SUCCESS
        }
        "read-g2-disposition" => {
            let rest = &args[1..];
            if let Some(path) = flag_val(rest, "--receipt") {
                let raw = match fs::read(&path) {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!("failed reading BD-049.02 receipt `{path}`: {e}");
                        return ExitCode::from(5);
                    }
                };
                let (rec, _): (GateAuth02RecordedDisposition, _) =
                    match from_strict_json(&raw, DecodeBudget::standard()) {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("invalid BD-049.02 receipt JSON: {e}");
                            return ExitCode::from(8);
                        }
                    };
                let out = json!({
                    "present": true,
                    "disposition": rec,
                });
                println!("{}", serde_json::to_string(&out).unwrap());
                ExitCode::SUCCESS
            } else {
                let mut strata = BTreeMap::new();
                for s in required_strata() {
                    strata.insert(s, RecordedStratumVerdict::Pending);
                }
                let out = json!({
                    "present": false,
                    "disposition": Option::<GateAuth02RecordedDisposition>::None,
                    "effective_strata": strata,
                });
                println!("{}", serde_json::to_string(&out).unwrap());
                ExitCode::SUCCESS
            }
        }
        "select-lane" => {
            let rest = &args[1..];
            let (Some(b1), Some(b3), Some(c1), Some(c3), Some(r1), Some(r3)) = (
                flag_val(rest, "--build-01"),
                flag_val(rest, "--build-03"),
                flag_val(rest, "--cut-01"),
                flag_val(rest, "--cut-03"),
                flag_val(rest, "--receipt-01"),
                flag_val(rest, "--receipt-03"),
            ) else {
                eprintln!("select-lane missing required flags");
                return ExitCode::from(2);
            };
            let Ok(build_01) = WireDigest::parse_hex(&b1) else {
                eprintln!("invalid --build-01 digest");
                return ExitCode::from(8);
            };
            let Ok(build_03) = WireDigest::parse_hex(&b3) else {
                eprintln!("invalid --build-03 digest");
                return ExitCode::from(8);
            };
            let Ok(cut_01) = EvidenceCutId::new(&c1) else {
                eprintln!("invalid --cut-01");
                return ExitCode::from(8);
            };
            let Ok(cut_03) = EvidenceCutId::new(&c3) else {
                eprintln!("invalid --cut-03");
                return ExitCode::from(8);
            };
            let g2 = if let Some(path) = flag_val(rest, "--g2-json") {
                let raw = match fs::read(&path) {
                    Ok(b) => b,
                    Err(e) => {
                        eprintln!("failed reading --g2-json `{path}`: {e}");
                        return ExitCode::from(5);
                    }
                };
                let val: serde_json::Value = match serde_json::from_slice(&raw) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("invalid --g2-json: {e}");
                        return ExitCode::from(8);
                    }
                };
                let disp_val = val
                    .get("disposition")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                if disp_val.is_null() {
                    None
                } else {
                    match serde_json::from_value::<GateAuth02RecordedDisposition>(disp_val) {
                        Ok(d) => Some(d),
                        Err(e) => {
                            eprintln!("invalid disposition payload in --g2-json: {e}");
                            return ExitCode::from(8);
                        }
                    }
                }
            } else {
                None
            };
            let disjoint_verified = match flag_val(rest, "--disjoint-verified").as_deref() {
                None | Some("true") => true,
                Some("false") => false,
                Some(other) => {
                    eprintln!("invalid --disjoint-verified value `{other}` (expected true|false)");
                    return ExitCode::from(2);
                }
            };

            let input = LaneSelectionInput {
                required_strata: required_strata(),
                gate_auth_01: ChildStageReceipt {
                    bead_id: "BD-049.01".into(),
                    gate_id: "GATE-AUTH-01".into(),
                    receipt_id: r1,
                    build_digest: build_01,
                    evidence_cut: cut_01,
                    verdict: RecordedStratumVerdict::PassSelfVerified,
                },
                gate_auth_03: ChildStageReceipt {
                    bead_id: "BD-049.03".into(),
                    gate_id: "GATE-AUTH-03".into(),
                    receipt_id: r3,
                    build_digest: build_03,
                    evidence_cut: cut_03,
                    verdict: RecordedStratumVerdict::PassSelfVerified,
                },
                gate_auth_02: g2,
                fallback: FallbackIntegrationReceipt {
                    disjoint_verified,
                    integration_receipt_id: "producer-self-verified:bd049-step5-integration".into(),
                    integration_verdict: RecordedStratumVerdict::PassSelfVerified,
                },
            };

            match select_admitted_lane(&input) {
                Ok(record) => {
                    let jcs = to_jcs_bytes(&record, DecodeBudget::standard()).unwrap();
                    println!("{}", String::from_utf8(jcs).unwrap());
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code())
                }
            }
        }
        "composed-release-replay" => {
            let rest = &args[1..];
            let (Some(cell_arg), Some(lane_arg)) =
                (flag_val(rest, "--cell"), flag_val(rest, "--lane-json"))
            else {
                eprintln!("composed-release-replay requires --cell <dir> --lane-json <file>");
                return ExitCode::from(2);
            };
            let raw_lane = match fs::read(&lane_arg) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("failed reading --lane-json: {e}");
                    return ExitCode::from(5);
                }
            };
            let (lane_record, _): (AdmittedLaneRecord, _) =
                match from_strict_json(&raw_lane, DecodeBudget::standard()) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("invalid AdmittedLaneRecord JSON: {e}");
                        return ExitCode::from(8);
                    }
                };
            if let Err(e) = lane_record.validate() {
                eprintln!("{e}");
                return ExitCode::from(e.exit_code());
            }
            let lane_digest = lane_record.digest().unwrap();

            // 1. Run held control + clear release + exact idempotent retry through a real
            //    fenced Cell with the BD-049.03 obligation pack first.
            let cell_dir = PathBuf::from(&cell_arg);
            let ctx = JournalContext::new(
                "cell-bd049-integrated",
                SimRunId::new("sim-run-auth03").unwrap(),
                SimWorldId::new("sim-world-auth03").unwrap(),
                lane_record.pinned_evidence_cut.clone(),
            )
            .unwrap();
            let cell = Cell::open(&cell_dir, ctx.clone(), JournalLimits::default()).unwrap();
            let mut writer = cell.claim_writer().unwrap();

            let fx = &frozen_eight_held_cases()[0];
            commit_upsert_case(&mut writer, None, "occ:bd049-u0", fx.cases[0].clone()).unwrap();
            let tip1 = cell.read().unwrap().tip().cloned();
            commit_upsert_case(
                &mut writer,
                tip1.as_ref(),
                "occ:bd049-u1",
                fx.cases[1].clone(),
            )
            .unwrap();

            let tip2 = cell.read().unwrap().tip().cloned();
            let held = commit_obligation_release(
                &mut writer,
                tip2.as_ref(),
                "occ:bd049-held",
                "eff:bd049-held",
                fx.affected_request.clone(),
            )
            .unwrap();
            assert_eq!(held.append.result.disposition, FrameDisposition::Refused);
            assert_eq!(
                held.outcome.as_ref().unwrap().refusal_code.as_deref(),
                Some(FQUARRY_REF_305)
            );

            let tip3 = cell.read().unwrap().tip().cloned();
            let released = commit_obligation_release(
                &mut writer,
                tip3.as_ref(),
                "occ:bd049-release",
                "eff:bd049-release",
                fx.unaffected_control_request.clone(),
            )
            .unwrap();
            assert_eq!(
                released.append.result.disposition,
                FrameDisposition::Committed
            );
            assert!(released.outcome.as_ref().unwrap().released);

            // Exact idempotent retry leaves state unchanged.
            let retry = commit_obligation_release(
                &mut writer,
                tip3.as_ref(),
                "occ:bd049-release",
                "eff:bd049-release",
                fx.unaffected_control_request.clone(),
            )
            .unwrap();
            assert_eq!(retry.outcome, released.outcome);

            // 2. Drive the admitted-lane allocator directly from the live Cell dispositions:
            //    the obligation-held request stays Held (0 resources consumed), while the
            //    Cell-released request allocates on the admitted lane.
            let held_by_cell = held.append.result.disposition != FrameDisposition::Committed;
            let clear_held_by_cell =
                released.append.result.disposition != FrameDisposition::Committed;
            assert!(held_by_cell);
            assert!(!clear_held_by_cell);
            let coupled_trace = FrozenTrace {
                trace_id: "bd049-step5-cell-coupled".into(),
                synthetic: true,
                deadline_rule: "arrival + 5m".into(),
                tie_order_rule: "stable".into(),
                required_strata: vec!["firm-contract".into(), "desk-a-routine".into()],
                batches: vec![BatchPool {
                    batch_id: "shift-0".into(),
                    pooled_capacity: ResourceVector::new(100, 100, 100),
                    disjoint_quotas: BTreeMap::from([
                        ("desk-a".into(), ResourceVector::new(50, 50, 50)),
                        ("desk-b".into(), ResourceVector::new(50, 50, 50)),
                    ]),
                }],
                opportunities: vec![
                    ArbiterOpportunity {
                        id: "opp-cell-held".into(),
                        batch_id: "shift-0".into(),
                        desk: "desk-a".into(),
                        stratum: "firm-contract".into(),
                        priority: PriorityClass::FirmContract,
                        demand: ResourceVector::new(40, 40, 40),
                        unit_contribution_cents: ExactU128(900),
                        arrival_ns: PosixNanos(1_000_000_000),
                        deadline_ns: PosixNanos(301_000_000_000),
                        disposition_ns: PosixNanos(61_000_000_000),
                        held: held_by_cell,
                        ineligible_reason: None,
                    },
                    ArbiterOpportunity {
                        id: "opp-cell-clear".into(),
                        batch_id: "shift-0".into(),
                        desk: "desk-b".into(),
                        stratum: "desk-a-routine".into(),
                        priority: PriorityClass::Discretionary,
                        demand: ResourceVector::new(40, 40, 40),
                        unit_contribution_cents: ExactU128(700),
                        arrival_ns: PosixNanos(2_000_000_000),
                        deadline_ns: PosixNanos(302_000_000_000),
                        disposition_ns: PosixNanos(62_000_000_000),
                        held: clear_held_by_cell,
                        ineligible_reason: None,
                    },
                ],
            };
            let coupled_outcome = match lane_record.selected_lane {
                AllocationLane::Pooled => allocate_pooled(&coupled_trace).unwrap(),
                AllocationLane::Disjoint => allocate_disjoint(&coupled_trace).unwrap(),
                AllocationLane::ParentFifo => allocate_parent_fifo(&coupled_trace).unwrap(),
            };
            let held_dec = coupled_outcome
                .decisions
                .iter()
                .find(|d| d.id == "opp-cell-held")
                .unwrap();
            let clear_dec = coupled_outcome
                .decisions
                .iter()
                .find(|d| d.id == "opp-cell-clear")
                .unwrap();
            assert_eq!(held_dec.disposition, ArbiterDispositionKind::HeldObligation);
            assert_eq!(held_dec.disposition.refusal_code(), Some(FQUARRY_REF_305));
            assert_eq!(clear_dec.disposition, ArbiterDispositionKind::Committed);
            assert_eq!(coupled_outcome.total_fulfilled_dry_st.value(), 40);

            // Also verify the admitted lane on the synthetic B7 known-answer trace.
            let b7_trace = b7_fixed_vs_pooled_known_answer_trace();
            let lane_outcome = match lane_record.selected_lane {
                AllocationLane::Pooled => allocate_pooled(&b7_trace).unwrap(),
                AllocationLane::Disjoint => allocate_disjoint(&b7_trace).unwrap(),
                AllocationLane::ParentFifo => allocate_parent_fifo(&b7_trace).unwrap(),
            };

            let live_digest = ObligationStoreState::replay(&cell.read().unwrap())
                .unwrap()
                .digest()
                .unwrap();
            drop(writer);
            drop(cell);

            // Reopen from disk independently and verify exact replay parity!
            let reopened = Cell::open(&cell_dir, ctx, JournalLimits::default()).unwrap();
            let replayed = ObligationStoreState::replay(&reopened.read().unwrap()).unwrap();
            let replay_digest = replayed.digest().unwrap();
            assert_eq!(replay_digest, live_digest);
            assert_eq!(replayed.release_receipts.len(), 2);

            let out = json!({
                "admitted_lane": format!("{:?}", lane_record.selected_lane),
                "lane_record_digest": lane_digest.as_str(),
                "lane_fulfilled_dry_st": lane_outcome.total_fulfilled_dry_st.value().to_string(),
                "held_refusal": FQUARRY_REF_305,
                "release_committed": true,
                "exact_retry_matched": true,
                "replay_state_digest": replay_digest.as_str(),
                "held_water_m3": replayed.held_quantities.water_m3.value().to_string(),
                "released_water_m3": replayed.released_quantities.water_m3.value().to_string(),
            });
            println!("{}", serde_json::to_string(&out).unwrap());
            ExitCode::SUCCESS
        }
        "check-build-binding" => {
            let rest = &args[1..];
            let (Some(b1), Some(b3), Some(c1), Some(c3)) = (
                flag_val(rest, "--build-01"),
                flag_val(rest, "--build-03"),
                flag_val(rest, "--cut-01"),
                flag_val(rest, "--cut-03"),
            ) else {
                eprintln!("check-build-binding requires --build-01 --build-03 --cut-01 --cut-03");
                return ExitCode::from(2);
            };
            let g2_build = flag_val(rest, "--g2-build");
            if WireDigest::parse_hex(&b1).is_err()
                || WireDigest::parse_hex(&b3).is_err()
                || EvidenceCutId::new(&c1).is_err()
                || EvidenceCutId::new(&c3).is_err()
                || g2_build
                    .as_deref()
                    .is_some_and(|g| WireDigest::parse_hex(g).is_err())
            {
                eprintln!("FQUARRY-REF-491 (exit 8): malformed digest or evidence cut identifier");
                return ExitCode::from(8);
            }
            if b1 != b3 || c1 != c3 {
                eprintln!(
                    "FQUARRY-REF-491 (exit 8): BD-049.01 ({b1}, {c1}) != BD-049.03 ({b3}, {c3})"
                );
                return ExitCode::from(8);
            }
            let out = json!({
                "build_binding_matched": true,
                "pinned_build_digest": b1,
                "pinned_evidence_cut": c1,
                "bd049_02_build_recorded_not_compared": g2_build,
            });
            println!("{}", serde_json::to_string(&out).unwrap());
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown subcommand `{other}`");
            ExitCode::from(2)
        }
    }
}
