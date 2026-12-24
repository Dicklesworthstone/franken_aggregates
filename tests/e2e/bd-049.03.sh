#!/usr/bin/env bash
# BD-049.03 — GATE-AUTH-03 minimum synthetic obligation pack & KA-AGG-29 E2E runner
# (25 BD-017 hash-chained steps enforcing all §40.3 + BD-049.03 detail fields +
# omitted-step and reordered-step tamper controls exit 8).
# Producer self-check only (PassSelfVerified); never mints independent GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd049-03.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-${ROOT_DIR}/target}"

# This script builds nothing. On a worker, `xtask e2e-log script --package fquarry-wire --package fquarry-ledger
# --example bd017_steplog_cli --example bd049_03_obligation_cli -- tests/e2e/bd-049.03.sh` builds its programs and runs it.
STEPLOG_BIN="${TARGET_DIR}/debug/examples/bd017_steplog_cli"
OBL_BIN="${TARGET_DIR}/debug/examples/bd049_03_obligation_cli"
[[ -x "$STEPLOG_BIN" ]] || { echo "missing $STEPLOG_BIN" >&2; exit 5; }
[[ -x "$OBL_BIN" ]] || { echo "missing $OBL_BIN" >&2; exit 5; }

ROSTER_FILE="$RUN_DIR/roster.json"
LOG_FILE="$RUN_DIR/bd-049.03.jsonl"
RUN_ID="run-bd-049-03-gate-auth-03-v1"

python3 - "$ROSTER_FILE" <<'PY'
import json, pathlib, sys
req = [
    "obligation_case_id",
    "instrument_revision",
    "jurisdiction_packs",
    "held_scope",
    "released_scope",
    "water_m3",
    "acres",
    "usd",
    "disposition",
    "inputs_digest",
    "receipt_id",
]
steps = [
    "load-minimum-pack",
    "held-01-hold",
    "held-02-amendment",
    "held-03-boundary-move",
    "held-04-bond-missing",
    "held-05-changed-operator",
    "held-06-expired-lab",
    "held-07-expired-permit",
    "held-08-disputed-evidence",
    "adv-01-distinct-limit-types",
    "adv-02-msgp-operator-change",
    "adv-03-process-vs-stormwater",
    "adv-04-portable-relocation",
    "adv-05-late-known-at",
    "adv-06-liability-after-sale",
    "repair-hold-control",
    "duty-clock-0802-control",
    "examination-control",
    "profitable-infeasible-alt",
    "ka-agg-29a-stockpile-boundary",
    "ka-agg-29b-portable-move",
    "ka-agg-29c-construction-to-op",
    "ka-agg-29d-worker-vs-asset",
    "mutated-predicate-kill-auth-3",
    "exact-independent-replay",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-049.03-gate-auth-03-v1",
    "steps": [{"step": s, "world": "Sim", "required_detail_fields": req} for s in steps],
}
pathlib.Path(sys.argv[1]).write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$STEPLOG_BIN" begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

run_step() {
  local step="$1"
  shift
  local out_file="$RUN_DIR/out_${step}.json"
  local t0 t1 dur out_digest detail_json
  t0="$(python3 -c 'import time; print(int(time.monotonic()*1000))')"
  "$OBL_BIN" "$step" "$@" > "$out_file"
  t1="$(python3 -c 'import time; print(int(time.monotonic()*1000))')"
  dur=$((t1 - t0)); (( dur < 1 )) && dur=1
  out_digest="$("$OBL_BIN" digest "$out_file")"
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
    --command "bd049_03_obligation_cli ${step}" >/dev/null
}

for step in \
  load-minimum-pack \
  held-01-hold \
  held-02-amendment \
  held-03-boundary-move \
  held-04-bond-missing \
  held-05-changed-operator \
  held-06-expired-lab \
  held-07-expired-permit \
  held-08-disputed-evidence \
  adv-01-distinct-limit-types \
  adv-02-msgp-operator-change \
  adv-03-process-vs-stormwater \
  adv-04-portable-relocation \
  adv-05-late-known-at \
  adv-06-liability-after-sale \
  repair-hold-control \
  duty-clock-0802-control \
  examination-control \
  profitable-infeasible-alt \
  ka-agg-29a-stockpile-boundary \
  ka-agg-29b-portable-move \
  ka-agg-29c-construction-to-op \
  ka-agg-29d-worker-vs-asset \
  mutated-predicate-kill-auth-3
do
  run_step "$step"
done

run_step exact-independent-replay "$RUN_DIR/replay-cell"

# Verify complete 25-step hash-chained log + all 11 required detail fields exit 0.
"$STEPLOG_BIN" check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper control 1: omitted step MUST fail with exit 8.
OMIT_LOG="$RUN_DIR/omitted.jsonl"
head -n 24 "$LOG_FILE" > "$OMIT_LOG"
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

printf '{"status":"PassSelfVerified","bead":"BD-049.03","gate":"GATE-AUTH-03","steps_logged":25,"tamper_controls":"2/2 exit 8"}\n'
