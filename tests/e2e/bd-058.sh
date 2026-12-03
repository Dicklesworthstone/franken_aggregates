#!/usr/bin/env bash
# BD-058 (GATE-LEDGER-03 M0 storage durability fault matrix, clean-host restore,
# versioned archival replay, and G-REPLAY-BUDGET-1 controls) 25-step BD-017
# hash-linked logged e2e harness: one step per scheduled fault case (F1-F5),
# plus F6, R1, R2, V1, B1-B4, and P1-P2, with every detail field parsed directly
# from actual command execution output (zero hardcoded outcome fields).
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

# Build the gate_ledger_03_m0 test binary once up front so per-step runs are fast and deterministic.
cargo test -p fquarry-ledger --test gate_ledger_03_m0 --no-run >"$OUT_DIR/build.log" 2>&1

RUN_ID="${BD058_RUN_ID:-bd058-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

sha256_file() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

SCHED_DIGEST="$(sha256_file "$SCHEDULE")"
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step_json() {
  local step="$1" world="$2" cmd_str="$3" out_file="$4" dur="$5" det_json="$6" obs_exit="$7" obs_ref="$8"
  local out_dig out_dig_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  local ref_args=()
  if [[ -n "$obs_ref" && "$obs_ref" != "None" && "$obs_ref" != "null" ]]; then
    ref_args=(--refusal-code "$obs_ref")
  fi
  "$XTASK_BIN" e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$obs_exit" \
    "${ref_args[@]}" --duration-ms "$dur" --output-digests-json "$out_dig_json" \
    --detail-json "$det_json" \
    >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

run_parsed_test_step() {
  local step="$1" world="$2" test_name="$3"
  local out_file="$OUT_DIR/${step}.log"
  local t0 t1 parsed_file det_json obs_exit obs_ref
  t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
  cargo test -j 1 -p fquarry-ledger --test gate_ledger_03_m0 "$test_name" -- --exact --nocapture >"$out_file" 2>&1
  t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
  parsed_file="$OUT_DIR/${step}.parsed.json"
  python3 -c '
import json, sys
lines = [l.strip() for l in open(sys.argv[1], "r", encoding="utf-8") if l.strip().startswith("BD058_STEP_JSON=")]
assert len(lines) == 1, f"expected exactly 1 BD058_STEP_JSON line in {sys.argv[1]}, found {len(lines)}"
obj = json.loads(lines[0].split("BD058_STEP_JSON=", 1)[1])
required = ["boundary","failure","head_after","head_before","inputs_digest","receipt_id","side","value_after","value_before"]
for k in required:
    assert k in obj, f"missing parsed field {k}"
json.dump(obj, open(sys.argv[2], "w", encoding="utf-8"), sort_keys=True, separators=(",", ":"))
' "$out_file" "$parsed_file"
  det_json="$(cat "$parsed_file")"
  obs_exit="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(int(d.get("observed_exit_code", 0)))' "$parsed_file")"
  obs_ref="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); v=d.get("observed_refusal_code"); print("" if v is None else v)' "$parsed_file")"
  log_step_json "$step" "$world" "cargo test -p fquarry-ledger --test gate_ledger_03_m0 $test_name -- --exact --nocapture" "$out_file" "$((t1 - t0))" "$det_json" "$obs_exit" "$obs_ref"
}

# Step 1: load-schedule (parsed directly from independent schedule JSON)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import json, sys
s = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert s["schema"] == "fquarry.ledger_fault_schedule.v1" and len(s["cases"]) == 13
out = {
    "boundary": "ScheduleLoad",
    "side": "All",
    "failure": "None",
    "head_before": "genesis",
    "head_after": "genesis",
    "value_before": 0,
    "value_after": len(s["cases"]),
    "inputs_digest": sys.argv[3],
    "receipt_id": "none",
    "schedule_id": s["schedule_id"],
    "case_count": len(s["cases"]),
}
json.dump(out, open(sys.argv[2], "w", encoding="utf-8"), sort_keys=True, separators=(",", ":"))
' "$SCHEDULE" "$OUT_DIR/load_schedule.json" "$SCHED_DIGEST"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step_json "load-schedule" "Replay" "load independent fault schedule" "$OUT_DIR/load_schedule.json" "$((t1 - t0))" "$(cat "$OUT_DIR/load_schedule.json")" 0 ""

# Steps 2-14: one logged step per scheduled fault case in bd058_fault_schedule.json (fresh fixture dir each)
while IFS= read -r case_id; do
  run_parsed_test_step "fault-${case_id}" "Sim" "e2e_fault_case_${case_id}"
done < <(python3 -c 'import json,sys; s=json.load(open(sys.argv[1])); print("\n".join(c["case_id"] for c in s["cases"]))' "$SCHEDULE")

# Step 15: F6 matrix completeness
run_parsed_test_step "matrix-completeness-f6" "Replay" "e2e_step_f6_matrix_completeness"

# Steps 16-18: clean-host backup/restore + R1 exact retry + R2 auth & gap
run_parsed_test_step "backup-and-restore-clean" "Sim" "e2e_step_r1_backup_and_restore_clean"
run_parsed_test_step "retry-after-restore-r1" "Sim" "e2e_step_r1_exact_retry_after_restore"
run_parsed_test_step "restore-auth-and-gap-r2" "Replay" "e2e_step_r2_restore_auth_and_gap"

# Step 19: V1 versioned archival replay (3 st -> 3 vs 6 quanta from real verified journal bytes)
run_parsed_test_step "versioned-replay-v1" "Replay" "e2e_step_v1_versioned_archival_replay"

# Steps 20-25: B1-B4 & P1-P2 replay budget controls
run_parsed_test_step "decode-limit-b1" "Replay" "e2e_step_b1_decode_limit"
run_parsed_test_step "reference-cycle-b2" "Replay" "e2e_step_b2_reference_cycle"
run_parsed_test_step "arithmetic-quota-b3" "Replay" "e2e_step_b3_arithmetic_quota"
run_parsed_test_step "overflow-separation-b4" "Replay" "e2e_step_b4_overflow_separation"
run_parsed_test_step "same-timestamp-cascade-p1" "Sim" "e2e_step_p1_same_timestamp_cascade"
run_parsed_test_step "pivot-budget-p2" "Replay" "e2e_step_p2_pivot_budget"

# Final BD-017 hash-chain + roster verification
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Negative controls: missing step and reordered step MUST fail check with exit 8!
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
python3 -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 25, f"expected 25 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-1])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG"

set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >"$OUT_DIR/check_missing.json" 2>&1
rc_missing=$?
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >"$OUT_DIR/check_reordered.json" 2>&1
rc_reordered=$?
set -e

if [[ "$rc_missing" -ne 8 ]]; then
  echo "expected missing-step e2e-log check exit 8, got $rc_missing" >&2
  cat "$OUT_DIR/check_missing.json" >&2
  exit 1
fi
if [[ "$rc_reordered" -ne 8 ]]; then
  echo "expected reordered-step e2e-log check exit 8, got $rc_reordered" >&2
  cat "$OUT_DIR/check_reordered.json" >&2
  exit 1
fi

echo "BD-058 e2e passed: 25/25 hash-linked steps verified + missing/reordered exit-8 controls proved ($SUMMARY_PATH)"
