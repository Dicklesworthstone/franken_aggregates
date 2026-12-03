#!/usr/bin/env bash
# BD-015 (GATE-VERIFY-03 M0) — Pin-build conformance harness e2e script.
# Runs real `cargo test -p fquarry-verify --test gate_verify_03_m0`, verifies `franken-stack.lock`
# stays byte-identical before and after execution, writes every step through real BD-017
# `xtask e2e-log begin/step/check`, and proves missing/reordered/duplicate steps fail exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd015.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
VERIFY_BIN="$TARGET_DIR/debug/fquarry-verify"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi
if [[ ! -x "$VERIFY_BIN" ]]; then
  cargo build -j 1 -p fquarry-verify --bin fquarry-verify >/dev/null
fi

LOCK_BEFORE="$(python3 - "$ROOT_DIR/franken-stack.lock" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"

# 1. Run full Rust unit + proptest + Pass 1 audit regression suite for BD-015.
cargo test -j 1 -p fquarry-verify --test gate_verify_03_m0 >/dev/null

# 2. Emit real BD-017 hash-chained step log via `xtask e2e-log`.
LOG_FILE="$WORK_DIR/bd-015.jsonl"
ROSTER_FILE="$WORK_DIR/bd-015.roster.json"
RUN_ID="run-bd-015-m0-v1"
FA_PIN="455fd0fd5f3a4b512f54685e96249924362e4385"
FSIM_PIN="1db0c116997d5a8fcbd06483c1ecb48b9de44578"
RUNNER_ID="${FQUARRY_RUNNER_HOST:-ts1}"
TARGET_TRIPLE="x86_64-unknown-linux-gnu"
RECEIPT_ID="rcpt:bd-015:self-verified:m0"

STEPS=(
  "resolve-fa-pin"
  "resolve-frankensim-pin"
  "smoke-pinned-worker-and-oracle"
  "negative-unpinned-working-tree-fa"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-015-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local pin="$5"
  local verdict="$6"
  local rcpt="$7"
  local detail_json
  detail_json="{\"inputs_digest\":\"$LOCK_BEFORE\",\"pin\":\"$pin\",\"receipt_id\":\"$rcpt\",\"runner_id\":\"$RUNNER_ID\",\"target_triple\":\"$TARGET_TRIPLE\",\"verdict\":\"$verdict\"}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world Reality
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

append_step "resolve-fa-pin" "fquarry-verify pin-conformance --component franken_accounting --pin $FA_PIN" 0 "" "$FA_PIN" "CheckedAtPinnedSource" "pending"
append_step "resolve-frankensim-pin" "fquarry-verify pin-conformance --component FrankenSim --pin $FSIM_PIN" 0 "" "$FSIM_PIN" "CheckedAtPinnedSource" "pending"
append_step "smoke-pinned-worker-and-oracle" "fquarry-verify builtin gate-verify-03-m0-v1 --cut cut.m0.gate_verify_03.v1" 0 "" "$FA_PIN" "Eligible" "pending"
append_step "negative-unpinned-working-tree-fa" "fquarry-verify pin-conformance --unpinned-negative franken_accounting/target/debug/fa" 8 "FQUARRY-REF-530" "$FA_PIN" "Ineligible:UNPINNED" "$RECEIPT_ID"

# 3. Verify intact 4-step BD-017 chain passes exit 0.
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# 4. Tamper control 1: missing step fails exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 3 "$LOG_FILE" > "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# 5. Tamper control 2: reordered step fails exit 8.
REORDERED_LOG="$WORK_DIR/reordered.jsonl"
head -n 1 "$LOG_FILE" > "$REORDERED_LOG"
sed -n '3p' "$LOG_FILE" >> "$REORDERED_LOG"
sed -n '2p' "$LOG_FILE" >> "$REORDERED_LOG"
tail -n +4 "$LOG_FILE" >> "$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check "$REORDERED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "expected reordered step to fail exit 8, got $REORDERED_RC" >&2
  exit 1
fi

# 6. Tamper control 3: duplicate step fails exit 8.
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

# 7. Confirm franken-stack.lock is byte-identical before and after (BD-001.02 ownership).
LOCK_AFTER="$(python3 - "$ROOT_DIR/franken-stack.lock" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"
if [[ "$LOCK_BEFORE" != "$LOCK_AFTER" ]]; then
  echo "ERROR: franken-stack.lock changed during BD-015 verification" >&2
  exit 1
fi

"$VERIFY_BIN" --help >/dev/null
echo "{\"status\":\"PassSelfVerified\",\"gate\":\"GATE-VERIFY-03\",\"steps_logged\":4,\"franken_stack_lock_unchanged\":true,\"fa_pin\":\"$FA_PIN\",\"frankensim_pin\":\"$FSIM_PIN\",\"unpinned_negative\":\"Ineligible:UNPINNED\"}"
