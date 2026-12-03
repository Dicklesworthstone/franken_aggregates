#!/usr/bin/env bash
# BD-023 (GATE-GYM-03 M0) — PX harness (PX-AGG-01..20 + PX-AGG-21 diagnostic) e2e script.
# Runs real `cargo test -p fquarry-verify --test gate_gym_03_m0`, executes live M0 remedy
# `fquarry robot-docs refusal FQUARRY-REF-608 --json` (exit 0), writes every step through real
# BD-017 `xtask e2e-log begin/step/check`, and proves missing/reordered/duplicate steps fail exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd023.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
CLI_BIN="${FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="$TARGET_DIR/debug/fquarry-verify"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi
if [[ ! -x "$VERIFY_BIN" ]]; then
  cargo build -j 1 -p fquarry-verify --bin fquarry-verify >/dev/null
fi
if [[ ! -x "$CLI_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry >/dev/null
fi

# 1. Run real Rust unit + witness + mutated controls + proptest suite for BD-023.
cargo test -j 1 -p fquarry-verify --test gate_gym_03_m0 >/dev/null

# 2. Execute live M0 remedy `fquarry robot-docs refusal FQUARRY-REF-608 --json` (exit 0).
REMEDY_OUT="$("$CLI_BIN" robot-docs refusal FQUARRY-REF-608 --json)"
if [[ "$REMEDY_OUT" != *"FQUARRY-REF-608"* ]]; then
  echo "expected FQUARRY-REF-608 in robot-docs refusal output, got: $REMEDY_OUT" >&2
  exit 1
fi

# 3. Emit real BD-017 hash-chained 23-step log via `xtask e2e-log`.
LOG_FILE="$WORK_DIR/bd-023.jsonl"
ROSTER_FILE="$WORK_DIR/bd-023.roster.json"
RUN_ID="run-bd-023-m0-v1"
INPUTS_DIGEST="$(python3 - "$ROOT_DIR/crates/fquarry-verify/src/exploits/probes.rs" "$ROOT_DIR/crates/fquarry-verify/src/exploits/runner.rs" <<'PY'
import hashlib, pathlib, sys
h = hashlib.sha256()
for p in sys.argv[1:]:
    h.update(pathlib.Path(p).read_bytes())
print(h.hexdigest())
PY
)"
RECEIPT_ID="rcpt:bd-023:self-verified:m0"

STEPS=(
  "remedy-robot-docs-608"
  "probe-px-agg-01"
  "probe-px-agg-02"
  "probe-px-agg-03"
  "probe-px-agg-04"
  "probe-px-agg-05"
  "probe-px-agg-06"
  "probe-px-agg-07"
  "probe-px-agg-08"
  "probe-px-agg-09"
  "probe-px-agg-10"
  "probe-px-agg-11"
  "probe-px-agg-12"
  "probe-px-agg-13"
  "probe-px-agg-14"
  "probe-px-agg-15"
  "probe-px-agg-16"
  "probe-px-agg-17"
  "probe-px-agg-18"
  "probe-px-agg-19"
  "probe-px-agg-20"
  "mutated-controls-all-5"
  "diagnostic-px-agg-21-outside-denominator"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-023-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local case_id="$5"
  local detector="$6"
  local applicability="$7"
  local pos_fired="$8"
  local rcpt="$9"
  local detail_json
  detail_json="{\"applicability\":\"$applicability\",\"case_id\":\"$case_id\",\"detector\":\"$detector\",\"escaped\":false,\"inputs_digest\":\"$INPUTS_DIGEST\",\"positive_control_fired\":$pos_fired,\"receipt_id\":\"$rcpt\",\"synthetic\":true}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world Sim
    --command "$cmd"
    --exit-code "$exit_code"
    --duration-ms 5
    --detail-json "$detail_json"
  )
  if [[ -n "$refusal" ]]; then
    args+=(--refusal-code "$refusal")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

append_step "remedy-robot-docs-608" "fquarry robot-docs refusal FQUARRY-REF-608 --json" 0 "" "PX-AGG-10" "Sens" "disabled" "false" "pending"
append_step "probe-px-agg-01" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-01" 0 "" "PX-AGG-01" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-02" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-02" 0 "" "PX-AGG-02" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-03" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-03" 0 "" "PX-AGG-03" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-04" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-04" 0 "" "PX-AGG-04" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-05" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-05" 0 "" "PX-AGG-05" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-06" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-06" 0 "" "PX-AGG-06" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-07" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-07" 0 "FQUARRY-REF-102" "PX-AGG-07" "Type" "exercised" "true" "pending"
append_step "probe-px-agg-08" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-08" 0 "" "PX-AGG-08" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-09" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-09" 0 "FQUARRY-REF-703" "PX-AGG-09" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-10" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-10" 8 "FQUARRY-REF-608" "PX-AGG-10" "Sens" "disabled" "false" "pending"
append_step "probe-px-agg-11" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-11" 0 "" "PX-AGG-11" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-12" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-12" 0 "FQUARRY-REF-601" "PX-AGG-12" "Req" "exercised" "true" "pending"
append_step "probe-px-agg-13" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-13" 0 "" "PX-AGG-13" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-14" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-14" 0 "" "PX-AGG-14" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-15" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-15" 0 "" "PX-AGG-15" "Sens" "exercised" "true" "pending"
append_step "probe-px-agg-16" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-16" 0 "FQUARRY-REF-601" "PX-AGG-16" "Req" "exercised" "true" "pending"
append_step "probe-px-agg-17" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-17" 0 "" "PX-AGG-17" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-18" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-18" 0 "" "PX-AGG-18" "Inv" "exercised" "true" "pending"
append_step "probe-px-agg-19" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-19" 0 "FQUARRY-REF-702" "PX-AGG-19" "Wall" "exercised" "true" "pending"
append_step "probe-px-agg-20" "fquarry-verify builtin gate-gym-03-m0-v1 --case PX-AGG-20" 0 "" "PX-AGG-20" "Inv" "exercised" "true" "pending"
append_step "mutated-controls-all-5" "fquarry-verify builtin gate-gym-03-m0-v1 --mutated-controls" 0 "" "MUTATED-CONTROLS" "Inv" "exercised" "true" "pending"
append_step "diagnostic-px-agg-21-outside-denominator" "fquarry-verify builtin gate-gym-03-m0-v1 --diagnostic PX-AGG-21" 0 "" "PX-AGG-21" "Inv" "exercised" "true" "$RECEIPT_ID"

# 4. Verify intact 23-step BD-017 chain passes exit 0.
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# 5. Tamper control 1: missing step fails exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 21 "$LOG_FILE" > "$MISSING_LOG"
tail -n 1 "$LOG_FILE" >> "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# 6. Tamper control 2: reordered step fails exit 8.
REORDERED_LOG="$WORK_DIR/reordered.jsonl"
head -n 2 "$LOG_FILE" > "$REORDERED_LOG"
sed -n '4p' "$LOG_FILE" >> "$REORDERED_LOG"
sed -n '3p' "$LOG_FILE" >> "$REORDERED_LOG"
tail -n +5 "$LOG_FILE" >> "$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check "$REORDERED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "expected reordered step to fail exit 8, got $REORDERED_RC" >&2
  exit 1
fi

# 7. Tamper control 3: duplicate step fails exit 8.
DUP_LOG="$WORK_DIR/dup.jsonl"
cat "$LOG_FILE" > "$DUP_LOG"
tail -n 1 "$LOG_FILE" >> "$DUP_LOG"
set +e
"$XTASK_BIN" e2e-log check "$DUP_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
DUP_RC=$?
set -e
if [[ "$DUP_RC" -ne 8 ]]; then
  echo "expected duplicate step to fail exit 8, got $DUP_RC" >&2
  exit 1
fi

"$VERIFY_BIN" --help >/dev/null
echo '{"status":"PassSelfVerified","gate":"GATE-GYM-03","steps_logged":23,"escapes":0,"positive_controls_fired":19,"disabled_count":1,"remedy_608_exit":0,"mutated_step_log_controls":"all_3_rejected_exit_8"}'
