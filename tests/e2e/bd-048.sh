#!/usr/bin/env bash
# BD-048 standalone smoke log: the Day-1 forecast tape, rebuilt from its stored parts (WP-09, plan §11, §40.3, §47).
#
# `registries/day1_tape` holds the frozen roster, the commitments with their three byte streams, the witness records
# with their time evidence, and the source dispositions. This script passes every part through `xtask` again, writes a
# second tape and compares it byte for byte. Offline: the public trust root and the public log are in the repository.
#
# Preregistered steps, in this order; a step with <row> runs once per row, in roster order:
#   1. check-lanes                the five lanes and their golden digest
#   2. freeze-roster              the roster digest, before any forecast is read
#   3. write-commitment/<row>     every row with a forecast
#   4. check-witness/<row>        record, time proof and both time inequalities of the same rows
#   5. record-disposition/<row>   every row without a forecast
#   6. check-log                  how many manifests and entries the public log holds
#   7. seal-tape                  codec version, digest algorithm and lanes digest in the header
#   8. verify-tape                the stored tape itself
# It stops at the first step that fails, with that step's exit code. A row with neither part stops it at step 7.
# Needs XTASK_BIN, a prebuilt `xtask` for this host. It never signs and writes no verdict: BD-068 checks the log.
#
# `bd-048.sh stage` is the run that earns the receipt of the Day-1 half of GATE-FCST-01. The commands and their answers
# are in known_answers/gate-fcst-01-day1/. tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and
# describes the variables that choose the programs, the commit and the OS users.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-048-$(date -u +%Y%m%dT%H%M%SZ)}"
    BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "xtask=${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}/xtask")"
    export BATTERY_PINS
    exec bash tests/e2e/lib/battery.sh run gate-fcst-01-day1 program_case
    ;;
  *) echo "usage: bd-048.sh [stage]" >&2; exit 2 ;;
esac
XTASK_BIN="${XTASK_BIN:?set XTASK_BIN to a prebuilt xtask}"
LANES=registries/forecast_lanes.toml
LANES_DIGEST="59b249eedb483ccad820b331c23adf5f39929309ab7a21a29c4edbb822651d6a"
TRUST=registries/witness_trust.json
TAPE=registries/day1_tape
RUN_ID="${BD048_RUN_ID:-bd-048-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD048_OUT_DIR:-out/bd-048/$RUN_ID}"
LOG="$OUT/smoke.jsonl"
NEW="$OUT/tape"
if [[ -e "$OUT" ]]; then
  echo "bd-048: $OUT exists; use a new BD048_RUN_ID" >&2
  exit 5
fi
mkdir -p "$OUT/answers" "$NEW/witnesses"
ROSTER_DIGEST=null

now_ms() { python3 -c 'import time; print(time.time_ns() // 1000000)'; }

# step <name> <command...>: run it, log what happened, stop if it failed. The answer is one JSON object on stdout.
step() {
  local name="$1" answer="$OUT/answers/${1//\//.}.json" start ms code=0
  shift
  start="$(now_ms)"
  "$@" >"$answer" 2>"$answer.stderr" || code=$?
  ms=$(($(now_ms) - start))
  jq -c --arg run_id "$RUN_ID" --arg step "$name" --arg command "$*" --argjson roster "$ROSTER_DIGEST" \
    --arg argv_digest "$(printf '%s\0' "$@" | b3sum --no-names)" --arg lanes "$LANES_DIGEST" \
    --argjson exit_code "$code" --argjson duration_ms "$ms" --arg output "$(b3sum --no-names "$answer")" \
    '{run_id: $run_id, step: $step, world: "Reality", command: $command, argv_digest: $argv_digest,
      exit_code: $exit_code, refusal_code: (.refusal_code // null), duration_ms: $duration_ms,
      output_digests: {stdout: $output}, lanes_file_digest: $lanes, roster_digest: (.roster_digest // $roster),
      commitment_digest: (.commitment_digest // null), witness_id: (.witness_id // null),
      time_bounds: (if .witness_upper_bound_ns then {witness_upper_bound_ns, intake_deadline_ns,
        earliest_disclosure_lower_bound_ns} else null end),
      answer: .}' "$answer" >>"$LOG"
  if [[ "$code" -ne 0 ]]; then
    echo "bd-048: step $name failed with exit $code; see $answer" >&2
    exit "$code"
  fi
}

# same <path in the tape>: the rebuilt file must equal the stored one.
same() {
  if ! cmp -s "$TAPE/$1" "$NEW/$1"; then
    echo "bd-048: the rebuilt $1 differs from the stored one" >&2
    exit 8
  fi
}

step check-lanes "$XTASK_BIN" forecast-day1 check-lanes --file "$LANES" --expected-digest "$LANES_DIGEST"
step freeze-roster "$XTASK_BIN" forecast-day1 freeze-roster --lanes "$LANES" --roster "$TAPE/roster.json" \
  --out "$NEW/roster.json"
same roster.json
ROSTER_DIGEST="$(jq .roster_digest "$OUT/answers/freeze-roster.json")"

mapfile -t ROWS < <(jq -r '.rows[].opportunity' "$TAPE/roster.json")
for row in "${ROWS[@]}"; do
  part="commitments/$row"
  [[ -d "$TAPE/$part" ]] || continue
  step "write-commitment/$row" "$XTASK_BIN" forecast-day1 write-commitment --roster "$NEW/roster.json" \
    --spec "$TAPE/$part/commitment.json" --dist "$TAPE/$part/distribution.bin" --baseline "$TAPE/$part/baseline.bin" \
    --inputs "$TAPE/$part/as_of_inputs.bin" --out-dir "$NEW"
  for file in commitment.json distribution.bin baseline.bin as_of_inputs.bin; do same "$part/$file"; done
done
for row in "${ROWS[@]}"; do
  [[ -d "$TAPE/commitments/$row" ]] || continue
  step "check-witness/$row" "$XTASK_BIN" forecast-day1 check-witness --roster "$NEW/roster.json" \
    --commitment "$NEW/commitments/$row/commitment.json" --witness-config "$TRUST" \
    --witness-record "$TAPE/witnesses/$row.json" --time-evidence "$TAPE/witnesses/$row.time.json"
  cp "$TAPE/witnesses/$row.json" "$TAPE/witnesses/$row.time.json" "$NEW/witnesses/"
done
for row in "${ROWS[@]}"; do
  [[ -e "$TAPE/dispositions/$row.json" ]] || continue
  step "record-disposition/$row" "$XTASK_BIN" forecast-day1 record-disposition --roster "$NEW/roster.json" \
    --disposition "$TAPE/dispositions/$row.json" --out "$NEW/dispositions/$row.json"
  same "dispositions/$row.json"
done
step check-log "$XTASK_BIN" time-witness check-log --log registries/commitment_log.jsonl --witness-config "$TRUST"
step seal-tape "$XTASK_BIN" forecast-day1 seal-tape --lanes "$LANES" --tape-dir "$NEW" --witness-config "$TRUST"
same tape_header.json
step verify-tape "$XTASK_BIN" forecast-day1 verify-tape --lanes "$LANES" --tape-dir "$TAPE" --witness-config "$TRUST"
echo "bd-048: $(wc -l <"$LOG" | tr -d ' ') steps passed; log $LOG"
