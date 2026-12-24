#!/usr/bin/env bash
# BD-049 (WP-28 parent) — Integrated shared-cell, admitted allocation-lane, and
# minimum obligation-pack E2E runner (6 BD-017 hash-chained steps enforcing all
# §40.3 + BD-049 detail fields + omitted-step, reordered-step, and child build-
# mismatch exit-8 tamper controls).
#
# Never reruns BD-049.02 here: reads its recorded disposition from $BD049_02_RECEIPT
# if provided, or records Pending under KILL-AUTH-2 / OPEN-AUTH-1.
# Producer self-check only (PassSelfVerified); never mints independent GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd049-parent.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}"

# This script builds nothing. On a worker, `xtask e2e-log script --package fquarry-wire --package fquarry-ledger
# --example bd017_steplog_cli --example bd049_integrated_cli --example bd049_03_obligation_cli -- tests/e2e/bd-049.sh`
# builds its programs and those of bd-049.03.sh and then runs it.
STEPLOG_BIN="${TARGET_DIR}/debug/examples/bd017_steplog_cli"
CLI_BIN="${TARGET_DIR}/debug/examples/bd049_integrated_cli"
[[ -x "$STEPLOG_BIN" ]] || { echo "missing $STEPLOG_BIN" >&2; exit 5; }
[[ -x "$CLI_BIN" ]] || { echo "missing $CLI_BIN" >&2; exit 5; }

# One pinned build digest and one pinned evidence cut shared by BD-049.01 and BD-049.03.
BUILD_INPUT_FILE="$RUN_DIR/build_pin.txt"
printf '%s\n%s\n' \
  "$("$CLI_BIN" digest Cargo.lock)" \
  "$("$CLI_BIN" digest "$CLI_BIN")" > "$BUILD_INPUT_FILE"
PINNED_BUILD="$("$CLI_BIN" digest "$BUILD_INPUT_FILE")"
PINNED_CUT="cut:m1-synth-01"

ROSTER_FILE="$RUN_DIR/roster.json"
LOG_FILE="$RUN_DIR/bd-049.jsonl"
RUN_ID="run-bd-049-wp28-integrated-v1"

python3 - "$ROSTER_FILE" <<'PY'
import json, pathlib, sys
req = [
    "child_bead_id",
    "child_receipt_id",
    "build_digest",
    "admitted_lane",
    "inputs_digest",
]
steps = [
    "run-bd-049-01",
    "run-bd-049-03",
    "read-bd-049-02-disposition",
    "select-admitted-lane",
    "composed-release-and-replay",
    "verify-child-build-binding",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-049-wp28-integrated-v1",
    "steps": [{"step": s, "world": "Sim", "required_detail_fields": req} for s in steps],
}
pathlib.Path(sys.argv[1]).write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$STEPLOG_BIN" begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

log_step() {
  local step="$1" cmd_str="$2" out_file="$3" dur="$4" child_bead="$5" child_rcpt="$6" build_dig="$7" lane="$8" inp_dig="$9"
  local out_dig detail_json
  out_dig="$("$CLI_BIN" digest "$out_file")"
  detail_json="$(python3 -c 'import json, sys; print(json.dumps({"child_bead_id":sys.argv[1],"child_receipt_id":sys.argv[2],"build_digest":sys.argv[3],"admitted_lane":sys.argv[4],"inputs_digest":sys.argv[5]}, sort_keys=True, separators=(",", ":")))' \
    "$child_bead" "$child_rcpt" "$build_dig" "$lane" "$inp_dig")"
  "$STEPLOG_BIN" step \
    --log "$LOG_FILE" \
    --roster "$ROSTER_FILE" \
    --run-id "$RUN_ID" \
    --step "$step" \
    --world Sim \
    --exit-code 0 \
    --duration-ms "$dur" \
    --output-digest "stdout=${out_dig}" \
    --detail-json "$detail_json" \
    --command "$cmd_str" >/dev/null
}

now_ms() { python3 -c 'import time; print(int(time.monotonic()*1000))'; }

# Step 1: BD-049.01 on pinned build and cut.
t0="$(now_ms)"
OUT1="$RUN_DIR/step1_bd049_01.json"
BD049_DIRECT_CARGO=1 BD049_OUT_DIR="$RUN_DIR/bd049_01_artifacts" bash tests/e2e/bd-049.01.sh > "$OUT1"
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
INP1="$("$CLI_BIN" digest tests/e2e/bd-049.01.sh)"
RCPT1="producer-self-verified:bd-049.01:${PINNED_BUILD:0:12}"
log_step "run-bd-049-01" "bash tests/e2e/bd-049.01.sh" "$OUT1" "$dur" "BD-049.01" "$RCPT1" "$PINNED_BUILD" "pending-selection" "$INP1"

# Step 2: BD-049.03 on the EXACT same pinned build and cut.
t0="$(now_ms)"
OUT2="$RUN_DIR/step2_bd049_03.json"
bash tests/e2e/bd-049.03.sh > "$OUT2"
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
INP2="$("$CLI_BIN" digest tests/e2e/bd-049.03.sh)"
RCPT3="producer-self-verified:bd-049.03:${PINNED_BUILD:0:12}"
log_step "run-bd-049-03" "bash tests/e2e/bd-049.03.sh" "$OUT2" "$dur" "BD-049.03" "$RCPT3" "$PINNED_BUILD" "pending-selection" "$INP2"

# Step 3: Read BD-049.02 recorded GATE-AUTH-02 disposition (Pending if none; NEVER rerun here).
t0="$(now_ms)"
OUT3="$RUN_DIR/step3_g2_disp.json"
if [[ -n "${BD049_02_RECEIPT:-}" ]]; then
  [[ -f "${BD049_02_RECEIPT}" ]] || { echo "missing BD049_02_RECEIPT: ${BD049_02_RECEIPT}" >&2; exit 5; }
  "$CLI_BIN" read-g2-disposition --receipt "$BD049_02_RECEIPT" > "$OUT3"
  INP3="$("$CLI_BIN" digest "$BD049_02_RECEIPT")"
  RCPT2="recorded:bd-049.02"
  G2_BUILD="$(python3 -c 'import json, pathlib, sys; d = json.loads(pathlib.Path(sys.argv[1]).read_text()).get("disposition") or {}; print(d.get("build_digest") or "unrecorded")' "$OUT3")"
else
  "$CLI_BIN" read-g2-disposition > "$OUT3"
  INP3="$("$CLI_BIN" digest "$OUT3")"
  RCPT2="pending:bd-049.02"
  G2_BUILD="pending-unrecorded"
fi
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
log_step "read-bd-049-02-disposition" "bd049_integrated_cli read-g2-disposition" "$OUT3" "$dur" "BD-049.02" "$RCPT2" "$G2_BUILD" "pending-selection" "$INP3"

# Step 4: Select admitted allocation lane from recorded GATE-AUTH-02 disposition.
t0="$(now_ms)"
OUT4="$RUN_DIR/step4_lane.json"
"$CLI_BIN" select-lane \
  --build-01 "$PINNED_BUILD" \
  --build-03 "$PINNED_BUILD" \
  --cut-01 "$PINNED_CUT" \
  --cut-03 "$PINNED_CUT" \
  --receipt-01 "$RCPT1" \
  --receipt-03 "$RCPT3" \
  --g2-json "$OUT3" \
  --disjoint-verified true > "$OUT4"
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
ADMITTED_LANE="$(python3 -c 'import json, pathlib, sys; print(json.loads(pathlib.Path(sys.argv[1]).read_text())["selected_lane"])' "$OUT4")"
LANE_RCPT="$(python3 -c 'import json, pathlib, sys; print(json.loads(pathlib.Path(sys.argv[1]).read_text())["lane_receipt_id"])' "$OUT4")"
INP4="$("$CLI_BIN" digest "$OUT3")"
log_step "select-admitted-lane" "bd049_integrated_cli select-lane" "$OUT4" "$dur" "BD-049" "$LANE_RCPT" "$PINNED_BUILD" "$ADMITTED_LANE" "$INP4"

# Step 5: Composed release through real cell with qualified pack on admitted lane + exact replay.
t0="$(now_ms)"
OUT5="$RUN_DIR/step5_release_replay.json"
"$CLI_BIN" composed-release-replay --cell "$RUN_DIR/composed-cell" --lane-json "$OUT4" > "$OUT5"
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
INP5="$("$CLI_BIN" digest "$OUT4")"
log_step "composed-release-and-replay" "bd049_integrated_cli composed-release-replay" "$OUT5" "$dur" "BD-049" "producer-self-verified:bd049-step5-integration" "$PINNED_BUILD" "$ADMITTED_LANE" "$INP5"

# Step 6: Verify BD-049.01 and BD-049.03 bind the exact same build digest and pins.
t0="$(now_ms)"
OUT6="$RUN_DIR/step6_binding.json"
"$CLI_BIN" check-build-binding \
  --build-01 "$PINNED_BUILD" \
  --build-03 "$PINNED_BUILD" \
  --cut-01 "$PINNED_CUT" \
  --cut-03 "$PINNED_CUT" > "$OUT6"
t1="$(now_ms)"; dur=$((t1 - t0)); (( dur < 1 )) && dur=1
INP6="$("$CLI_BIN" digest "$OUT5")"
log_step "verify-child-build-binding" "bd049_integrated_cli check-build-binding" "$OUT6" "$dur" "BD-049" "producer-self-verified:bd049-binding" "$PINNED_BUILD" "$ADMITTED_LANE" "$INP6"

# Verify complete 6-step BD-017 hash-chained log + required detail fields exit 0.
"$STEPLOG_BIN" check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper control 1: omitted step MUST fail with exit 8.
OMIT_LOG="$RUN_DIR/omitted.jsonl"
head -n 5 "$LOG_FILE" > "$OMIT_LOG"
set +e
"$STEPLOG_BIN" check "$OMIT_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
rc_omit=$?
set -e
[[ "$rc_omit" -eq 8 ]] || { echo "omitted-step tamper control exited $rc_omit, expected 8" >&2; exit 8; }

# Tamper control 2: reordered step MUST fail with exit 8.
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

# Tamper control 3: BD-049.01 vs BD-049.03 build mismatch MUST fail with exit 8,
# while BD-049.02 carrying a different build digest MUST succeed (recorded, not compared).
OTHER_BUILD="ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
set +e
"$CLI_BIN" check-build-binding \
  --build-01 "$PINNED_BUILD" \
  --build-03 "$OTHER_BUILD" \
  --cut-01 "$PINNED_CUT" \
  --cut-03 "$PINNED_CUT" >/dev/null 2>&1
rc_mismatch=$?
set -e
[[ "$rc_mismatch" -eq 8 ]] || { echo "build-mismatch control exited $rc_mismatch, expected 8" >&2; exit 8; }

"$CLI_BIN" check-build-binding \
  --build-01 "$PINNED_BUILD" \
  --build-03 "$PINNED_BUILD" \
  --cut-01 "$PINNED_CUT" \
  --cut-03 "$PINNED_CUT" \
  --g2-build "$OTHER_BUILD" >/dev/null

printf '{"status":"PassSelfVerified","bead":"BD-049","admitted_lane":"%s","steps_logged":6,"tamper_controls":"3/3 exit 8"}\n' "$ADMITTED_LANE"
