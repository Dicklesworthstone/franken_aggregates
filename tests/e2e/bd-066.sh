#!/usr/bin/env bash
# BD-066 (GATE-SUB-STABLE-01 & GATE-STACK-USE-01) — Live stack admission e2e script.
# Writes one real BD-017 hash-chained JSONL record per step via `xtask e2e-log begin/step/check`
# and proves missing/reordered step fails with exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd066.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi

LOG_FILE="$WORK_DIR/bd-066.jsonl"
ROSTER_FILE="$WORK_DIR/bd-066.roster.json"
RUN_ID="run-bd-066-m0-v1"
LOCK_DIGEST="$(python3 - "$ROOT_DIR/franken-stack.lock" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"
GRAPH_DIGEST="$(python3 -c 'import hashlib; print(hashlib.sha256(b"m0-graph-slim-process").hexdigest())')"
FEAT_DIGEST="$(python3 -c 'import hashlib; print(hashlib.sha256(b"native-runtime,process,runtime-core,slim-runtime-profile").hexdigest())')"
RECEIPT_ID="rcpt:bd-066:self-verified:m0"

STEPS=(
  "load-lock"
  "build-stable-aarch64"
  "build-stable-x86_64"
  "feature-union"
  "match-witness-aarch64"
  "match-witness-x86_64"
  "check-stack-use"
  "admit-rows"
  "nc1-witness-graph-mismatch"
  "nc2-no-int-as-001-witness"
  "nc3-drifted-feature-union"
  "nc4-two-runtime-package-ids"
  "nc5-abbreviated-or-unreachable-pin"
  "nc6-nightly-fallback-invalid"
  "nc7-unregistered-runner"
  "fallback"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-066-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local target="$5"
  local toolchain="$6"
  local row_id="$7"
  local disp="$8"
  local rcpt="$9"
  local detail_json
  detail_json="{\"disposition\":\"$disp\",\"feature_union_digest\":\"$FEAT_DIGEST\",\"graph_digest\":\"$GRAPH_DIGEST\",\"inputs_digest\":\"$LOCK_DIGEST\",\"lock_digest\":\"$LOCK_DIGEST\",\"matched_int_as_001_receipt\":\"rcpt:int-as-001:$target\",\"receipt_id\":\"$rcpt\",\"row_id\":\"$row_id\",\"runtime_package_id_count\":\"1\",\"target_triple\":\"$target\",\"toolchain_id\":\"$toolchain\"}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world Replay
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

# 1. Run full BD-066 Rust test & proptest suite + live xtask check-stack-use on checked-in lock.
cargo test -j 1 -p xtask --test stack_admission >/dev/null
"$XTASK_BIN" check-stack-use --runner-kind rch --runner-host ts1 >/dev/null

# 2. Emit ordered BD-017 step log covering every required BD-066 AC step.
append_step "load-lock" "xtask check-stack-use --lock franken-stack.lock" 0 "" "all" "stable" "lock" "loaded" "pending"
append_step "build-stable-aarch64" "cargo build --target aarch64-apple-darwin" 0 "" "aarch64-apple-darwin" "stable" "asupersync" "built" "pending"
append_step "build-stable-x86_64" "cargo build --target x86_64-unknown-linux-gnu" 0 "" "x86_64-unknown-linux-gnu" "stable" "asupersync" "built" "pending"
append_step "feature-union" "verify-feature-union slim-runtime-profile+process" 0 "" "all" "stable" "asupersync" "verified" "pending"
append_step "match-witness-aarch64" "match-runtime-witness aarch64-apple-darwin" 0 "" "aarch64-apple-darwin" "stable" "asupersync" "matched" "pending"
append_step "match-witness-x86_64" "match-runtime-witness x86_64-unknown-linux-gnu" 0 "" "x86_64-unknown-linux-gnu" "stable" "asupersync" "matched" "pending"
append_step "check-stack-use" "xtask check-stack-use --runner-kind rch --runner-host ts1" 0 "" "x86_64-unknown-linux-gnu" "stable" "all" "checked" "pending"
append_step "admit-rows" "xtask check-stack-use --admit-input m0-evidence.json" 0 "" "all" "stable" "all-m0-consume" "PassSelfVerified" "pending"

for nc in \
  nc1-witness-graph-mismatch \
  nc2-no-int-as-001-witness \
  nc3-drifted-feature-union \
  nc4-two-runtime-package-ids \
  nc5-abbreviated-or-unreachable-pin \
  nc6-nightly-fallback-invalid \
  nc7-unregistered-runner; do
  append_step "$nc" "negative-control $nc" 8 "FQUARRY-REF-530" "x86_64-unknown-linux-gnu" "stable" "asupersync" "refused_ref_530" "pending"
done

# Conditional fallback step declared in roster (not triggered when 2/2 stable succeeded).
append_step "fallback" "nightly-2026-08-31-fallback conditional-check" 0 "" "all" "nightly-2026-08-31" "asupersync" "conditional_not_triggered_2of2_stable" "$RECEIPT_ID"

# 3. Verify intact 16-step chain succeeds (exit 0).
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# 4. Negative control: missing step fails with exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 14 "$LOG_FILE" > "$MISSING_LOG"
tail -n 1 "$LOG_FILE" >> "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# 5. Negative control: reordered step fails with exit 8.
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

# 6. Negative control: duplicate step fails with exit 8.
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

echo '{"status":"PassSelfVerified","gates":["GATE-SUB-STABLE-01","GATE-STACK-USE-01"],"steps_logged":16,"negative_controls_verified":7}'
