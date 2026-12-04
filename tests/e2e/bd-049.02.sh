#!/usr/bin/env bash
# BD-049.02 — GATE-AUTH-02 pooled arbiter capability E2E runner (9 BD-017 chained steps
# enforcing all §40.3 + BD-049.02 detail fields + missing/reordered tamper controls exit 8).
# Producer self-check only (PassSelfVerified); never mints independent GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd049-02.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}"

# Build the BD-017 step-log CLI and the BD-049.02 arbiter CLI cleanly (stderr visible on error).
cargo build -j 1 --locked -p fquarry-wire --example bd017_steplog_cli >/dev/null
cargo build -j 1 --locked -p fquarry-core --example bd049_02_arbiter_cli >/dev/null

STEPLOG_BIN="${TARGET_DIR}/debug/examples/bd017_steplog_cli"
ARBITER_BIN="${TARGET_DIR}/debug/examples/bd049_02_arbiter_cli"
[[ -x "$STEPLOG_BIN" ]] || { echo "missing $STEPLOG_BIN" >&2; exit 5; }
[[ -x "$ARBITER_BIN" ]] || { echo "missing $ARBITER_BIN" >&2; exit 5; }

ROSTER_FILE="$RUN_DIR/roster.json"
LOG_FILE="$RUN_DIR/bd-049.02.jsonl"
RUN_ID="run-bd-049-02-gate-auth-02-v1"

python3 - "$ROSTER_FILE" <<'PY'
import json, pathlib, sys
req = [
    "trace_id", "stratum", "denominator", "oracle_dry_st",
    "fulfilled_dry_st", "timely_count", "p95_minutes",
    "inputs_digest", "receipt_id",
]
steps = [
    "load-traces",
    "trace-1-pooled",
    "trace-2-pooled",
    "disjoint-baselines",
    "parent-baselines",
    "per-stratum-fractions",
    "rare-stratum-control",
    "known-answer-320-vs-400",
    "record-disposition",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-049.02-gate-auth-02-v1",
    "steps": [{"step": s, "world": "Sim", "required_detail_fields": req} for s in steps],
}
pathlib.Path(sys.argv[1]).write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$STEPLOG_BIN" begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

run_step() {
  local step="$1"
  local out_file="$RUN_DIR/out_${step}.json"
  local t0 t1 dur out_digest detail_json
  t0="$(python3 -c 'import time; print(int(time.monotonic()*1000))')"
  "$ARBITER_BIN" "$step" > "$out_file"
  t1="$(python3 -c 'import time; print(int(time.monotonic()*1000))')"
  dur=$((t1 - t0)); (( dur < 1 )) && dur=1
  out_digest="$("$ARBITER_BIN" digest "$out_file")"
  detail_json="$(python3 -c 'import json, pathlib, sys; print(json.dumps(json.loads(pathlib.Path(sys.argv[1]).read_text())["step_detail"], sort_keys=True, separators=(",", ":")))' "$out_file")"
  "$STEPLOG_BIN" step \
    --log "$LOG_FILE" \
    --roster "$ROSTER_FILE" \
    --run-id "$RUN_ID" \
    --step "$step" \
    --world Sim \
    --exit-code 0 \
    --duration-ms "$dur" \
    --output-digest "stdout=${out_digest}" \
    --detail-json "$detail_json" \
    --command "bd049_02_arbiter_cli ${step}" >/dev/null
}

for step in \
  load-traces \
  trace-1-pooled \
  trace-2-pooled \
  disjoint-baselines \
  parent-baselines \
  per-stratum-fractions \
  rare-stratum-control \
  known-answer-320-vs-400 \
  record-disposition
do
  run_step "$step"
done

# Verify complete 9-step hash-chained log + all required detail fields exit 0.
"$STEPLOG_BIN" check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper control 1: omitted step MUST fail with exit 8.
OMIT_LOG="$RUN_DIR/omitted.jsonl"
head -n 8 "$LOG_FILE" > "$OMIT_LOG"
set +e
"$STEPLOG_BIN" check "$OMIT_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
rc_omit=$?
set -e
[[ "$rc_omit" -eq 8 ]] || { echo "omitted-step tamper control exited $rc_omit, expected 8" >&2; exit 8; }

# Tamper control 2: reordered steps MUST fail with exit 8.
REORDER_LOG="$RUN_DIR/reordered.jsonl"
python3 - "$LOG_FILE" "$REORDER_LOG" <<'PY'
import pathlib, sys
lines = pathlib.Path(sys.argv[1]).read_text().splitlines()
lines[1], lines[2] = lines[2], lines[1]
pathlib.Path(sys.argv[2]).write_text("\n".join(lines) + "\n")
PY
set +e
"$STEPLOG_BIN" check "$REORDER_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
rc_reorder=$?
set -e
[[ "$rc_reorder" -eq 8 ]] || { echo "reordered-step tamper control exited $rc_reorder, expected 8" >&2; exit 8; }

printf '{"status":"PassSelfVerified","bead":"BD-049.02","gate":"GATE-AUTH-02","steps_logged":9,"tamper_controls":"2/2 exit 8"}\n'
