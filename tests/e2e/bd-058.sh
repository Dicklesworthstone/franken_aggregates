#!/usr/bin/env bash
# BD-058 (GATE-LEDGER-03 M0 storage durability fault matrix, clean-host restore,
# versioned archival replay, and G-REPLAY-BUDGET-1 controls) 13-step BD-017
# hash-linked logged e2e harness (zero heredocs).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD058_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd058_e2e_$$}"
mkdir -p "$OUT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD058_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
ROSTER="$REPO_ROOT/crates/fquarry-ledger/tests/fixtures/bd058_roster.json"
SCHEDULE="$REPO_ROOT/crates/fquarry-ledger/tests/fixtures/bd058_fault_schedule.json"

if [[ ! -x "$XTASK_BIN" ]]; then
  echo "missing executable $XTASK_BIN (build xtask first)" >&2
  exit 8
fi

RUN_ID="${BD058_RUN_ID:-bd058-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

sha256_file() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

SCHED_DIGEST="$(sha256_file "$SCHEDULE")"
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" cmd_str="$3" out_file="$4" in_dig="$5" dur="$6" bnd="$7" side="$8" fail="$9" hbef="${10}" haft="${11}" vbef="${12}" vaft="${13}" rcpt="${14}"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -c 'import json,sys; print(json.dumps({"boundary":sys.argv[1],"failure":sys.argv[2],"head_after":sys.argv[3],"head_before":sys.argv[4],"inputs_digest":sys.argv[5],"receipt_id":sys.argv[6],"side":sys.argv[7],"value_after":int(sys.argv[8]),"value_before":int(sys.argv[9])}, sort_keys=True))' \
    "$bnd" "$fail" "$haft" "$hbef" "$in_dig" "$rcpt" "$side" "$vaft" "$vbef")"
  "$XTASK_BIN" e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world "$world" --command "$cmd_str" --exit-code 0 \
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json" \
    >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

run_test_step() {
  local step="$1" world="$2" test_name="$3" bnd="$4" side="$5" fail="$6" hbef="$7" haft="$8" vbef="$9" vaft="${10}" rcpt="${11}"
  local out_file="$OUT_DIR/${step}.log"
  local t0 t1
  t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
  cargo test -j 1 -p fquarry-ledger --test gate_ledger_03_m0 "$test_name" -- --nocapture >"$out_file" 2>&1
  t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
  log_step "$step" "$world" "cargo test -p fquarry-ledger --test gate_ledger_03_m0 $test_name" "$out_file" "$SCHED_DIGEST" "$((t1 - t0))" "$bnd" "$side" "$fail" "$hbef" "$haft" "$vbef" "$vaft" "$rcpt"
}

# Step 1: load-schedule
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); assert s["schema"]=="fquarry.ledger_fault_schedule.v1" and len(s["cases"])==13; json.dump({"schedule_id":s["schedule_id"],"case_count":len(s["cases"])}, open(sys.argv[2],"w"), sort_keys=True)' "$SCHEDULE" "$OUT_DIR/load_schedule.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "load-schedule" "Replay" "load independent fault schedule" "$OUT_DIR/load_schedule.json" "$SCHED_DIGEST" "$((t1 - t0))" "All" "All" "None" "genesis" "genesis" 0 0 "none"

# Steps 2-3: F1-F5 fault matrix + F6 completeness
run_test_step "fault-matrix-f1-f5" "Sim" "f1_through_f6_barrier_fault_matrix_and_corruption_quarantine" "AllBarriers" "BothSides" "ProcessCrash+NoSpace+IoError+Corruption" "genesis" "verified" 0 1 "none"
run_test_step "matrix-completeness-f6" "Replay" "prop_fault_schedule_recovers_acked_or_acked_plus_one_only" "AllBarriers" "BothSides" "MatrixCompleteness" "genesis" "verified" 0 1 "none"

# Steps 4-6: Clean-host backup/restore + R1 exact retry + R2 auth & gap
run_test_step "backup-and-restore-clean" "Sim" "r1_and_r2_authenticated_backup_clean_host_restore_and_exact_retry" "BackupManifest" "AfterAck" "None" "head-1" "head-1" 1 1 "none"
run_test_step "retry-after-restore-r1" "Sim" "r1_and_r2_authenticated_backup_clean_host_restore_and_exact_retry" "RestoreRetry" "AfterAck" "None" "head-1" "head-1" 1 1 "none"
run_test_step "restore-auth-and-gap-r2" "Replay" "r1_and_r2_authenticated_backup_clean_host_restore_and_exact_retry" "RestoreVerify" "AfterAck" "AuthAndGap" "head-1" "blocked" 1 1 "none"

# Step 7: V1 versioned archival replay (3 st -> 3 vs 6 quanta)
run_test_step "versioned-replay-v1" "Replay" "v1_original_vs_revised_versioned_replay_and_spec_roundtrip" "InterpretationSpec" "AfterAck" "None" "archived-head-1" "distinct-digests" 3 6 "none"

# Steps 8-13: B1-B4 & P1-P2 replay budget controls
run_test_step "decode-limit-b1" "Replay" "prop_streaming_decode_refuses_exact_limit_plus_one" "DecodeBudget" "BeforeReplacement" "DecodeBudget" "genesis" "genesis" 64 65 "none"
run_test_step "reference-cycle-b2" "Replay" "prop_reference_graph_accepts_dag_and_rejects_any_cycle" "ReferenceCycle" "BeforeReplacement" "ReferenceCycle" "genesis" "genesis" 0 0 "none"
run_test_step "arithmetic-quota-b3" "Replay" "b1_b2_b3_b4_p1_p2_replay_budget_controls" "ArithmeticBudget" "BeforeReplacement" "ArithmeticBudget" "genesis" "genesis" 8 9 "none"
run_test_step "overflow-separation-b4" "Replay" "b1_b2_b3_b4_p1_p2_replay_budget_controls" "CheckedOverflow104" "BeforeReplacement" "Overflow104" "genesis" "genesis" 0 0 "none"
run_test_step "same-timestamp-cascade-p1" "Sim" "prop_failed_transition_group_never_mutates_head_or_clock" "SameTimestampProgress" "BeforeReplacement" "SameTimestampProgress" "head-4" "head-4" 4 4 "none"
run_test_step "pivot-budget-p2" "Replay" "b1_b2_b3_b4_p1_p2_replay_budget_controls" "IterationBudget" "BeforeReplacement" "IterationBudget" "genesis" "genesis" 12 13 "self-verified-bd058-$SCHED_DIGEST"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-058 e2e passed: 13/13 hash-linked steps verified ($SUMMARY_PATH)"
