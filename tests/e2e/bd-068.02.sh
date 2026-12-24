#!/usr/bin/env bash
# BD-068.02: a script's log holds what really ran, and nothing less becomes a verdict. One battery (BD-021.02,
# GATE-CAP-01) runs through lib/battery.sh three times:
#   run-ok         as it is: every step is logged and the verdict is Pass
#   run-fails      its case program is `false`: it ends with 8, and its log keeps the step before
#   interrupted    SIGKILL at its second case: its log keeps the steps before, and the check refuses that log
# Then the independent verifier judges bundles that the first run sealed:
#   dropped-step   without one step; swapped-steps, with two steps exchanged: exit 8, each for its own defect
#   verify         the whole one: exit 0, with the receipt
#
# Environment and OS users: as in lib/battery.sh, except BATTERY_OUT and BATTERY_RUN_ID, which name this script's own
# folder and run. Exit 0: every step matched. 8: a step differed. 5: it could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
SUBJECT=tests/e2e/bd-021.02.sh GATE=gate-cap-01 CASE=gate_cap_01_case
BIN_DIR="$(realpath "${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}")"
XTASK="$BIN_DIR/xtask"

if [[ "${1:-}" == interrupted ]]; then # the command of that step
  status=0
  bash -c 'echo $$ >"$BATTERY_OUT.pid"; exec bash "$1"' - "$SUBJECT" || status=$?
  [[ "$status" == 137 ]] || { echo "the battery was not killed but ended with $status" >&2; exit 5; }
  exec "$XTASK" e2e-log check --log "$BATTERY_OUT/smoke_log.jsonl" --roster "$BATTERY_OUT/roster.json" \
    --run-id "$BATTERY_RUN_ID" --require-observed
fi

RUN_ID="${BATTERY_RUN_ID:-bd-068.02-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BATTERY_OUT:-${TMPDIR:-/tmp}/$RUN_ID}"
for binary in "$XTASK" "$BIN_DIR/fquarry-verify" "$BIN_DIR/examples/$CASE"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/steps.jsonl" ROSTER="$OUT/roster.json"
python3 -I - "$ROSTER" <<'PY'
import json, sys
steps = [{"step": step, "world": "Replay", "required_detail_fields": ["inputs_digest"]} for step in
         ["run-ok", "run-fails", "interrupted", "dropped-step", "swapped-steps", "verify"]]
json.dump({"schema": "fquarry.step_roster.v1", "roster_id": "bd-068.02-e2e-v1", "steps": steps}, open(sys.argv[1], "x"))
PY
"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8

# step NAME EXPECTED_EXIT INPUT_FILE [logger options...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" expected="$2" input status
  input="$(python3 -I tests/e2e/lib/b3sum.py "$3")" || exit 5
  shift 3
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$expected" --stdout-file "$OUT/$name.out" --stderr-file "$OUT/$name.err" \
    --detail-json "{\"inputs_digest\":\"$input\"}" "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.out" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

# kept RUN STEP...: exactly these steps are in the log that RUN left behind.
kept() {
  local run="$1" found
  shift
  found="$(python3 -I -c 'import json,sys; print(*(json.loads(line)["step"] for line in open(sys.argv[1])))' \
    "$OUT/$run/smoke_log.jsonl")"
  [[ "$found" == "$*" ]] || { echo "$run left the steps '$found', not '$*'" >&2; exit 8; }
}

# broken NAME: a folder of the same programs, but with the case program that stdin holds.
broken() {
  mkdir -p "$OUT/$1-bin/examples"
  ln -s "$XTASK" "$BIN_DIR/fquarry-verify" "$OUT/$1-bin/"
  cat >"$OUT/$1-bin/examples/$CASE"
  chmod 755 "$OUT/$1-bin/examples/$CASE"
}

IFS=$'\t' read -r FIRST _ < <(python3 -I crates/fquarry-verify/fixtures/known_answers/derive_stages.py steps "$GATE")
step run-ok 0 "$SUBJECT" --output "log=$OUT/ok/smoke_log.jsonl" --output "bundle=$OUT/ok/producer/bundle.json" -- \
  env "BATTERY_OUT=$OUT/ok" "BATTERY_RUN_ID=$RUN_ID-ok" bash "$SUBJECT"

broken fails <<'SH'
#!/bin/sh
exec false
SH
step run-fails 8 "$SUBJECT" --output "log=$OUT/fails/smoke_log.jsonl" -- \
  env "BATTERY_OUT=$OUT/fails" "BATTERY_RUN_ID=$RUN_ID-fails" "BATTERY_BIN_DIR=$OUT/fails-bin" bash "$SUBJECT"
kept fails pins

broken interrupted <<SH
#!/bin/sh
for name; do :; done # the last word names the case
[ "\$name" = "$FIRST" ] && exec "$BIN_DIR/examples/$CASE" "\$@"
kill -9 "\$(cat "$OUT/interrupted.pid")"
SH
step interrupted 8 "$SUBJECT" --output "log=$OUT/interrupted/smoke_log.jsonl" -- \
  env "BATTERY_OUT=$OUT/interrupted" "BATTERY_RUN_ID=$RUN_ID-interrupted" "BATTERY_BIN_DIR=$OUT/interrupted-bin" \
  bash tests/e2e/bd-068.02.sh interrupted
kept interrupted pins "$FIRST"

# judge NAME EXPECTED_EXIT BUNDLE [logger options...]: the verifier, as its own OS user if there is one.
judge() {
  local name="$1" expected="$2" bundle="$OUT/ok/producer/$3" as=()
  shift 3
  [[ -z "${BATTERY_VERIFIER:-}" ]] || as=(sudo -n -u "$BATTERY_VERIFIER" --)
  step "$name" "$expected" "$bundle" --input "bundle=$bundle" "$@" -- ${as[@]+"${as[@]}"} env -i \
    "$BIN_DIR/fquarry-verify" bundle --trust "$OUT/ok/verifier/trust.json" \
    --source-tree "${BATTERY_TREE:-$OUT/ok/tree}" --json "$bundle"
}
judge dropped-step 8 omit-bundle.json --expect-refusal FQUARRY-REF-233
judge swapped-steps 8 reorder-bundle.json --expect-refusal FQUARRY-REF-233
judge verify 0 bundle.json --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun
for defect in dropped-step:OmittedStep swapped-steps:ReorderedStep; do
  grep -qF "step coverage failure (${defect#*:})" "$OUT/${defect%%:*}.out" || {
    echo "${defect%%:*} was refused for another reason: $(cat "$OUT/${defect%%:*}.out")" >&2
    exit 8
  }
done
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }
echo "BD-068.02: every step matched; log $LOG"
