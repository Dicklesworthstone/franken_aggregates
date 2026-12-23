#!/usr/bin/env bash
# BD-010.01: tries the schedules of the small intake program under the registered limits, one adverse schedule
# point at a time, then shows that the search finds a planted ordering bug and that its saved schedule replays.
# Every step is run and recorded by `xtask e2e-log run`. Synthetic lab runs only; no independent gate Pass.
#
# Needs two built binaries:
#   cargo build -p xtask                                                    (BD01001_XTASK_BIN)
#   cargo build --release -p fquarry-runtime --example intake_schedules     (BD01001_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
XTASK="${BD01001_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
BIN="${BD01001_BIN:-$TARGET_DIR/release/examples/intake_schedules}"
ROSTER=crates/fquarry-runtime/tests/fixtures/bd010_01_roster.json
RUN_ID="${BD01001_RUN_ID:-bd-010.01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01001_OUT_DIR:-out/bd-010.01/$RUN_ID}"
for binary in "$XTASK" "$BIN"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/smoke_log.jsonl"
SOURCES=()
for source in src/lab_harness.rs src/lab_search.rs examples/intake_schedules.rs; do
  SOURCES+=(--input "${source##*/}=crates/fquarry-runtime/$source")
done

# step NAME EXPECTED_EXIT [logger options...] -- [intake_schedules arguments...]
step() {
  local name="$1" expected="$2" options=() status
  shift 2
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$expected" == 0 ]] || options+=(--expect-refusal FQUARRY-REF-530)
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Sim \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    "${SOURCES[@]}" ${options[@]+"${options[@]}"} -- "$BIN" "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
LIMITS="$OUT/limits.json"
step register-limits 0 --detail-from-stdout limits --detail-from-stdout limits_digest -- limits
python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["limits"]))' \
  "$OUT/register-limits.json" >"$LIMITS"

# The nine points of plan section 35.7.
POINTS=(NormalCommit CancelBeforeScenarioLoad CancelBeforePrepare CancelBeforeWriterClaim CancelAtPublishBarrier
  TimeoutBeforePublishBarrier CancelAfterPublishWitnessWithheld TimeoutAfterPublishWitnessWithheld LostAckExactRetry)
RESULTS=()
for point in "${POINTS[@]}"; do
  step "point-$point" 0 --input "limits=$LIMITS" --detail-from-stdout limits_digest --detail-from-stdout search \
    --detail-from-stdout distinct_orders -- search "$point" "$LIMITS"
  RESULTS+=("$OUT/point-$point.json")
done

SCHEDULE="$OUT/planted-order-bug.schedule"
step planted-order-bug 8 --input "limits=$LIMITS" --output "schedule=$SCHEDULE" --detail-from-stdout violated \
  --detail-from-stdout search --detail-from-stdout decisions -- planted "$LIMITS" "$SCHEDULE"
step replay-failure 8 --input "schedule=$SCHEDULE" --detail-from-stdout violated -- replay "$SCHEDULE" planted
step replay-without-the-planted-bug 0 --input "schedule=$SCHEDULE" -- replay "$SCHEDULE" healthy
step seed-report 0 --detail-from-stdout protocol --detail-from-stdout planted -- seeds 1000
step search-report 0 --input "limits=$LIMITS" --detail-from-stdout report_digest -- report "$LIMITS" "${RESULTS[@]}"
step search-report-missing-point 8 --input "limits=$LIMITS" --detail-from-stdout violated \
  -- report "$LIMITS" "${RESULTS[@]:1}"
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What the outputs must say, written by hand from the bead and plan section 35.7.
python3 -I - "$OUT" "${POINTS[@]}" <<'PY'
import json, pathlib, sys
out, points = pathlib.Path(sys.argv[1]), sys.argv[2:]
def output(step):
    return json.loads((out / f"{step}.json").read_bytes())
errors = []
def require(holds, text):
    if not holds:
        errors.append(text)
registered = output("register-limits")
require(registered["limits"]["max_runs"] == 200_000, "the registered run limit is not 200,000")
for point in points:
    found = output(f"point-{point}")
    search = found["search"]
    all_ran = (search["termination"], search["pending_prefixes"], search["omitted_prefixes"]) == ("SearchExhausted", 0, 0)
    require(found["point"] == point and found["fault_injection"] == "None", f"{point}: another program was searched")
    require(found["limits_digest"] == registered["limits_digest"], f"{point}: searched under unregistered limits")
    require(search["completed_schedules"] > 0, f"{point}: no schedule completed")
    require(search["completed_schedules"] + sum(search["incomplete_runs"].values()) == search["runs"], f"{point}: runs lost")
    require(search["coverage"] == ("exhausted" if all_ran else "bounded"), f"{point}: the coverage claim does not follow")
    print(f"{point}: {search['coverage']}, {search['completed_schedules']} schedules, {found['distinct_orders']} orders of "
          f"recorded steps, {search['pending_prefixes']} pending, {search['omitted_prefixes']} omitted")
violated = "NormalCommit: G-RT-1: the reservation was released before the worker was reaped"
require(output("planted-order-bug")["violated"] == violated, "the planted bug failed another check")
require(output("replay-failure")["violated"] == violated, "the replay failed another check")
seeds, planted = output("seed-report")["protocol"], output("seed-report")["planted"]
require(seeds["replay_pairs_passed"] == 1000, "not every seed replayed")
require(seeds["one_sided_95_zero_miss_bound"] == "0.0029912", "1 - 0.05^(1/1000) is 0.0029912")
require(seeds["bound_scope"] == "over random seeds", "the seed bound does not say what it covers")
require([p["point"] for p in seeds["distinct_orders"]] == points, "a point has no order count")
require(all(p["distinct_orders"] > 1 for p in seeds["distinct_orders"]), "seeds saw a single order")
require(planted["seeds"] == 1000, "the planted bug did not run through the seeds")
print(f"planted bug: found by the search in run {output('planted-order-bug')['search']['runs']}, "
      f"by {planted['failing_seeds']} of 1000 seeds")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-010.01: every step matched; smoke log $LOG"
