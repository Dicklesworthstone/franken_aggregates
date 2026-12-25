#!/usr/bin/env bash
# BD-059.01, read freshness and the interrupted import (WP-03, §13.4, §13.7, G-READ-CUT-1).
#
# Steps, in this order. `xtask e2e-log run` starts each command and records the exit code that it saw.
#   decision-fixture   one event, observed at minute 0, available at 1, in the cell at 2
#   read-at-3          `fquarry ledger show` for a decision with a limit of 5 minutes: current, exit 0
#   read-at-8          the same head at minute 8: stale, FQUARRY-REF-238, exit 4
#   unknown-watermark  the source does not say how far it has seen: FQUARRY-REF-238, exit 4
#   offline-history    a historical read keeps its name, exit 0
#   import-cut-off     10, 12, 12: two events, one gap, no basis for a decision
#   import-resumed     11: three events, no gap
#   conflicting-reuse  12 with another content: FQUARRY-REF-306, exit 6, and still three events
#   burst              many events in one part
#   long-history       the same events in many parts
# The numbers are those of crates/fquarry-ledger/tests/fixtures/imports.json. Durations are recorded, not judged.
#
# Needs jq and, in BATTERY_BIN_DIR (default: the debug folder of the build), xtask, fquarry and
# examples/import_case. BD05901_OUT is a new folder for everything that the run writes. Exit 0: all steps as
# expected. 5: it could not start. Otherwise the exit code of the first check that failed. It issues no gate verdict.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
stop() { echo "bd-059.01: $1" >&2; exit "${2:-5}"; }

BIN="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-$PWD/target}/debug}"
CASE="$BIN/examples/import_case"
for program in "$BIN/xtask" "$BIN/fquarry" "$CASE"; do [[ -x "$program" ]] || stop "missing $program"; done
RUN_ID="bd-059.01-$(date -u +%Y%m%dT%H%M%SZ)"
OUT="${BD05901_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-059.01.XXXXXX")/out}"
mkdir -p "$(dirname "$OUT")" && mkdir "$OUT" "$OUT/answers" "$OUT/cells" || stop "$OUT is no new folder"
OUT="$(cd "$OUT" && pwd -P)"
FIXTURE=crates/fquarry-ledger/tests/fixtures/imports.json

STEPS=(decision-fixture read-at-3 read-at-8 unknown-watermark offline-history
  import-cut-off import-resumed conflicting-reuse burst long-history)
FIELDS='["head", "freshness", "age_ns", "processing_lag_ns", "events", "gaps", "missing"]'
printf '%s\n' "${STEPS[@]}" |
  jq -R --argjson fields "$FIELDS" '{step: ., world: "Sim", required_detail_fields: $fields}' |
  jq -s '{schema: "fquarry.step_roster.v1", roster_id: "bd-059.01", steps: .}' >"$OUT/roster.json"
LOG=(--log "$OUT/steps.jsonl" --roster "$OUT/roster.json" --run-id "$RUN_ID")
"$BIN/xtask" e2e-log begin "${LOG[@]}" >/dev/null || stop "the step log does not begin" 8

# step NAME EXIT CODE INPUT PROGRAM ARG...: CODE is the expected refusal or -
step() {
  local name="$1" exit="$2" code="$3" input="$4" head=/head evidence="" support="" source=""
  shift 4
  if [[ "$1" == "$BIN/fquarry" ]]; then
    head=/data/head/digest
    evidence=/data/read_evidence
    support=$evidence/supports/synthetic:dispatch
    source=/data/imports/synthetic:dispatch-export
  fi
  set -- -- "$@"
  [[ "$code" == - ]] || set -- --expect-refusal "$code" "$@"
  "$BIN/xtask" e2e-log run "${LOG[@]}" --step "$name" --world Sim --expect-exit "$exit" \
    --input "input=$input" --stdout-file "$OUT/answers/$name.json" --stderr-file "$OUT/answers/$name.err" \
    --detail-from-stdout "head=$head" --detail-from-stdout "freshness=$evidence/freshness" \
    --detail-from-stdout "age_ns=$support/age_ns" \
    --detail-from-stdout "processing_lag_ns=$support/processing_lag_ns" \
    --detail-from-stdout "events=$source/events" --detail-from-stdout "gaps=$source/gaps" \
    --detail-from-stdout "missing=$source/missing" \
    "$@" >"$OUT/answers/$name.log" || failed "$name" "$?" "the step did not end as expected"
}
# holds NAME FILTER: the answer of this step says so
holds() {
  jq -e --slurpfile own "$FIXTURE" "$2" "$OUT/answers/$1.json" >/dev/null || failed "$1" 8 "the answer is not $2"
}
failed() { # NAME EXIT WHY
  cat "$OUT/answers/$1".* >&2
  stop "step $1: $3" "$2"
}
MINUTE='def minutes: (. * 60000000000 | tostring);'
CELLS="$OUT/cells"

step decision-fixture 0 - "$FIXTURE" "$CASE" decision "$FIXTURE" "$CELLS"
show() { # NAME EXIT CODE QUERY FLAG
  step "$1" "$2" "$3" "$CELLS/$4.json" "$BIN/fquarry" ledger show --input "$CELLS/$4.json" "$5" --json
}
show read-at-3 0 - fresh --require-current
show read-at-8 4 FQUARRY-REF-238 old --require-current
show unknown-watermark 4 FQUARRY-REF-238 unknown --require-current
show offline-history 0 - history --historical
# shellcheck disable=SC2016 # $read and $support are jq's
EVIDENCE='.data.read_evidence as $read | $read.supports["synthetic:dispatch"] as $support |'
holds read-at-3 "$MINUTE $EVIDENCE \$read.freshness == \"Current\" and (\$support.age_ns == (3 | minutes))
  and (\$support.processing_lag_ns == (1 | minutes)) and .data.current_decision_admission == \"Eligible\""
holds read-at-8 "$MINUTE $EVIDENCE \$read.freshness == \"Stale\" and (\$support.age_ns == (8 | minutes))
  and (\$support.processing_lag_ns == (1 | minutes)) and .data.current_decision_admission == \"Withheld\"
  and .data.imports[\"synthetic:dispatch-export\"].events == \"1\""
holds unknown-watermark "$EVIDENCE \$read.freshness == \"Unknown\" and \$support.age_ns == null
  and .data.current_decision_admission == \"Withheld\""
holds offline-history "$EVIDENCE \$read.freshness == \"Historical\"
  and (.data | has(\"current_decision_admission\") | not)"
heads="$(jq -r '.data.head.digest' "$OUT"/answers/{read-at-3,read-at-8,offline-history}.json | sort -u)"
[[ "$heads" == "$(jq -r .head "$OUT/answers/decision-fixture.json")" ]] || stop "the reads served other heads" 8

step import-cut-off 0 - "$FIXTURE" "$CASE" cut-off "$FIXTURE" "$CELLS"
step import-resumed 0 - "$FIXTURE" "$CASE" resumed "$FIXTURE" "$CELLS"
step conflicting-reuse 6 FQUARRY-REF-306 "$FIXTURE" "$CASE" reused "$FIXTURE" "$CELLS"
holds import-cut-off '.events == "2" and .gaps == "1" and .first_gaps == [["11", "11"]] and .resume_at == "11"
  and .brought == {new: "2", repeated: "1", conflicts: []} and .degradation == "CoverageGap"'
holds import-resumed '.events == "3" and .missing == "0" and .gaps == "0" and .freshness == "Current"'
holds conflicting-reuse '.events == "3" and .brought == {new: "0", repeated: "0", conflicts: ["12"]}
  and .degradation == "CoverageGap"'

step burst 0 - "$FIXTURE" "$CASE" burst "$FIXTURE" "$CELLS"
step long-history 0 - "$FIXTURE" "$CASE" long-history "$FIXTURE" "$CELLS"
for load in burst long-history; do
  # shellcheck disable=SC2016 # $own and $load are jq's
  holds "$load" "\$own[0].${load/-/_}"' as $load | .events == ($load.parts * $load.events_per_part | tostring)
    and .missing == "0" and .frames == ($load.parts | tostring) and .freshness == "Current"'
done

"$BIN/xtask" e2e-log check "$OUT/steps.jsonl" --roster "$OUT/roster.json" --run-id "$RUN_ID" --require-observed \
  >"$OUT/log-check.json" || stop "the step log does not check out" "$?"
echo "bd-059.01: ${#STEPS[@]} steps passed; log $OUT/steps.jsonl"
