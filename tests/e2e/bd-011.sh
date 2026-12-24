#!/usr/bin/env bash
# BD-011: the registered `intake` verb runs a worker process under a deadline, stops and reaps it, and keeps a proven
# abort before publication apart from an unknown outcome after it (INT-AS-001, plan sections 35.6 and 35.7).
# Run it once on each native target. Every step is run and recorded by `xtask e2e-log run`; the cells are
# synthetic, and a passing run is the producer's own check, not an independent gate Pass.
#
# Two things are seen from outside the program under test: an observer reads the process table while the worker
# runs, and the unknown outcome comes from a real `intake` that is killed once its recovery marker is on disk.
#
# Needs four built binaries:
#   cargo build -p xtask -p fquarry-cli                                     (BD011_XTASK_BIN, BD011_FQUARRY_BIN)
#   cargo build -p fquarry-runtime --bin fquarry-test-worker                (BD011_WORKER_BIN)
#   cargo build --release -p fquarry-runtime --example intake_schedules     (BD011_LAB_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
#
# `bd-011.sh stage` is the run that earns the receipt of this bead's INT-AS-001 stage. The cases are in
# crates/xtask/examples/worker_case.rs, their inputs in int-as-001-worker/cases.toml and their answers in its
# stage.json. tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and describes the variables that choose
# the programs, the commit and the OS users. BD011_LAB_BIN has to be the release build: a case has ten seconds.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-011-$(date -u +%Y%m%dT%H%M%SZ)}"
    BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
    BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$BIN_DIR/fquarry" \
      "fquarry-test-worker=$BIN_DIR/fquarry-test-worker" \
      "intake-schedules=${BD011_LAB_BIN:-$BIN_DIR/../release/examples/intake_schedules}")"
    export BATTERY_PINS
    exec bash tests/e2e/lib/battery.sh run int-as-001-worker worker_case
    ;;
  *) echo "usage: bd-011.sh [stage]" >&2; exit 2 ;;
esac
TARGET_DIR="$(cd "${CARGO_TARGET_DIR:-target}" 2>/dev/null && pwd || true)"
XTASK="${BD011_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY="${BD011_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
WORKER="${BD011_WORKER_BIN:-$TARGET_DIR/debug/fquarry-test-worker}"
LAB="${BD011_LAB_BIN:-$TARGET_DIR/release/examples/intake_schedules}"
ROSTER=crates/fquarry-runtime/tests/fixtures/bd011_roster.json
RUN_ID="${BD011_RUN_ID:-bd-011-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD011_OUT_DIR:-out/bd-011/$RUN_ID}"
for binary in "$XTASK" "$FQUARRY" "$WORKER" "$LAB"; do
  [[ "$binary" == /* && -x "$binary" ]] || {
    echo "not the absolute path of an executable: $binary; build it first (see the head of this script)" >&2
    exit 5
  }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
OUT="$(cd "$OUT" && pwd)"
LOG="$OUT/smoke_log.jsonl"
TARGET="$(rustc -vV | sed -n 's/^host: //p')" || exit 5
RUNNER=(--runner-kind "${BD011_RUNNER_KIND:-rch}" --runner-host "${BD011_RUNNER_HOST:-$(hostname -s)}")
DETAIL='{}'

# step NAME WORLD EXPECTED_EXIT REFUSAL|- [logger options...] -- COMMAND...
step() {
  local name="$1" world="$2" expected="$3" refusal="$4" options=()
  shift 4
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$refusal" == "-" ]] || options+=(--expect-refusal "$refusal")
  "$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world "$world" \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --detail-json "$DETAIL" "${options[@]}" -- "$@" >"$OUT/$name.status" || {
    echo "$name differed: $(cat "$OUT/$name.status")" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  echo "$name: exit $expected ${refusal#-}"
}

# details [KEY=VALUE...]: what every record after the first repeats from the graph, and the given strings
details() {
  python3 -I -c 'import json,sys
graph = json.load(open(sys.argv[1]))["target_graphs"][0]
detail = {key: graph[key] for key in ("target", "graph_digest")}
print(json.dumps(detail | dict(pair.split("=", 1) for pair in sys.argv[2:])))' "$OUT/graph.json" "$@"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
GRAPH=/target_graphs/0
step graph Reality 0 - --input lock=Cargo.lock --input stack=franken-stack.lock \
  --detail-from-stdout "target=$GRAPH/target" --detail-from-stdout "graph_digest=$GRAPH/graph_digest" \
  --detail-from-stdout "runtime_package_ids=$GRAPH/runtime_package_ids" \
  -- "$XTASK" check-stack-use --target "$TARGET" "${RUNNER[@]}"
DETAIL="$(details)"
SOURCES=(--input lab_harness.rs=crates/fquarry-runtime/src/lab_harness.rs
  --input intake_schedules.rs=crates/fquarry-runtime/examples/intake_schedules.rs)
step lab-cancel Sim 0 - "${SOURCES[@]}" --detail-from-stdout points -- "$LAB" adverse None 100
"$LAB" limits >"$OUT/registered-limits.json"
python3 -I -c 'import json,sys
print(json.dumps(json.load(open(sys.argv[1]))["limits"] | {"max_runs": 3000}))' "$OUT/registered-limits.json" \
  >"$OUT/limits.json"
step lab-release-before-reap Sim 8 FQUARRY-REF-530 "${SOURCES[@]}" --input "limits=$OUT/limits.json" \
  --detail-from-stdout violated -- "$LAB" planted "$OUT/limits.json" "$OUT/release-before-reap.schedule"

# One cell for each way to stop, all opened from the scenario that `robot-docs` shows, and their one request.
"$FQUARRY" robot-docs schemas --json >"$OUT/schemas.json"
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
scenario = json.loads((out / "schemas.json").read_bytes())["data"]["synthetic_intake"]["scenario_example"]
(out / "scenario.json").write_text(json.dumps(scenario))
PY
for cell in timed-out cancelled withheld failed to-crash; do
  "$FQUARRY" intake --cell "$OUT/$cell" --initialize "$OUT/scenario.json" --json >"$OUT/$cell-opened.json"
done
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
request = json.loads((out / "timed-out-opened.json").read_bytes())["data"]["next_request"]
(out / "request.json").write_text(json.dumps(request))
request["identity"]["occurrence"] = "another-occurrence"
(out / "fresh.json").write_text(json.dumps(request))
PY
OCCURRENCE="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["identity"]["occurrence"])' \
  "$OUT/request.json")"

# on CELL REQUEST: the logger options of a step on that cell; its record holds the journal head before and after
on() { ON=(--input "head=$1/cell/HEAD" --output "head=$1/cell/HEAD" --input "request=$OUT/$2.json"); }
supervised() { # CELL REQUEST [options of the worker or the verb...]
  COMMAND=("$FQUARRY" intake --cell "$1" --input "$OUT/$2.json" --worker-bin "$WORKER" "${@:3}" --json)
}
STOPPED=(--detail-from-stdout classification=/data/classification
  --detail-from-stdout committed_frames=/data/committed_frame_delta)
PROCESS=(--detail-from-stdout process=/data/process_witness)
DETAIL="$(details "verb=intake" "occurrence=$OCCURRENCE")"

# The observer sees the worker in the process table, then sees it gone. The odd number names this worker only.
python3 -I - "$WORKER" 60011 >"$OUT/observed.json" <<'PY' &
import json, subprocess, sys, time
worker, token = sys.argv[1:]
seen, gone, end = None, False, time.monotonic() + 180
while not gone and time.monotonic() < end:
    table = subprocess.run(["ps", "-axww", "-o", "pid=", "-o", "pgid=", "-o", "command="],
                           capture_output=True, text=True, check=True).stdout
    rows = [row for row in (line.split(None, 2) for line in table.splitlines()) if len(row) == 3]
    running = [{"pid": int(pid), "pgid": int(pgid)} for pid, pgid, command in rows
               if command.startswith(worker) and token in command]
    gone = seen is not None and not running
    seen = running[0] if running else seen
print(json.dumps({"seen": seen, "gone": gone}))
PY
OBSERVER=$!
on "$OUT/timed-out" request
supervised "$OUT/timed-out" request --worker-mode sleep --worker-sleep-ms 60011 --timeout-ms 5000
step timeout-reap Sim 5 FQUARRY-REF-532 "${ON[@]}" "${STOPPED[@]}" "${PROCESS[@]}" -- "${COMMAND[@]}"
wait "$OBSERVER"

on "$OUT/cancelled" request
step cancel-pre Sim 5 FQUARRY-REF-532 "${ON[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/cancelled" --input "$OUT/request.json" --timeout-ms 0 --json
on "$OUT/withheld" request
supervised "$OUT/withheld" request --worker-mode ok --withhold-ack
step cancel-post Sim 9 FQUARRY-REF-310 "${ON[@]}" "${STOPPED[@]}" "${PROCESS[@]}" -- "${COMMAND[@]}"
DETAIL="$(details "verb=action status" "occurrence=$OCCURRENCE")"
step recover Sim 0 - "${ON[@]}" --detail-from-stdout status=/data/status \
  -- "$FQUARRY" action status --cell "$OUT/withheld" --occurrence "$OCCURRENCE" --json

# Kill a real publication after its recovery marker is on disk. The process may be faster, so try on fresh copies.
python3 -I - "$OUT" "$FQUARRY" <<'PY' || { echo "no publication could be interrupted" >&2; exit 8; }
import pathlib, shutil, subprocess, sys
out, fquarry = pathlib.Path(sys.argv[1]), sys.argv[2]
for attempt in range(200):
    cell = out / "crashes" / str(attempt)
    shutil.copytree(out / "to-crash", cell)
    marker = cell / "cell" / "RECOVERY"
    intake = subprocess.Popen([fquarry, "intake", "--cell", str(cell), "--input", str(out / "request.json"), "--json"],
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    while intake.poll() is None and not marker.exists():
        pass
    intake.kill()
    intake.wait()
    if marker.exists():
        (out / "crashed.txt").write_text(str(cell))
        raise SystemExit(0)
raise SystemExit(8)
PY
CRASHED="$(cat "$OUT/crashed.txt")"
DETAIL="$(details "verb=intake" "occurrence=another-occurrence")"
on "$CRASHED" fresh
supervised "$CRASHED" fresh --worker-mode ok
step fresh-while-unknown Sim 9 FQUARRY-REF-310 "${ON[@]}" "${STOPPED[@]}" --input "marker=$CRASHED/cell/RECOVERY" \
  --detail-from-stdout next_action=/next_actions/0/argv -- "${COMMAND[@]}"
DETAIL="$(details "verb=intake" "occurrence=$OCCURRENCE")"
on "$CRASHED" request
step recover-crash Sim 0 - "${ON[@]}" --detail-from-stdout recovery=/data/recovery \
  -- "$FQUARRY" intake --cell "$CRASHED" --recover --occurrence "$OCCURRENCE" --json
step retry-after-crash Sim 0 - "${ON[@]}" --detail-from-stdout committed_frames=/data/appended_frames \
  -- "$FQUARRY" intake --cell "$CRASHED" --input "$OUT/request.json" --json

on "$OUT/failed" request
supervised "$OUT/failed" request --worker-mode io-fail
step io-failure Sim 5 FQUARRY-REF-532 "${ON[@]}" "${STOPPED[@]}" "${PROCESS[@]}" -- "${COMMAND[@]}"
on "$OUT/timed-out" request
DETAIL="$(details "verb=action status" "occurrence=$OCCURRENCE")"
step aggtime Sim 0 - "${ON[@]}" --detail-from-stdout at=/data/at --detail-from-stdout evidence_cut=/data/evidence_cut \
  -- "$FQUARRY" action status --cell "$OUT/timed-out" --occurrence "$OCCURRENCE" --json
DETAIL="$(details "verb=intake" "occurrence=$OCCURRENCE")"
supervised "$OUT/timed-out" request --worker-mode ok
step commit-after-abort Sim 0 - "${ON[@]}" "${PROCESS[@]}" \
  --detail-from-stdout committed_frames=/data/appended_frames -- "${COMMAND[@]}"

cp "$LOG" "$OUT/steps-before-witness.jsonl"
step witness Reality 0 - --input "answer=$OUT/commit-after-abort.json" --input "steps=$OUT/steps-before-witness.jsonl" \
  --detail-from-stdout receipt_id -- "$XTASK" check-stack-use --target "$TARGET" "${RUNNER[@]}" \
  --witness-answer "$OUT/commit-after-abort.json" --witness-log "$OUT/steps-before-witness.jsonl"
TAIL="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["record_digest"])' "$OUT/witness.status")"
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What the outputs must say, written by hand from the bead and plan sections 33.5, 35.6 and 35.7.
python3 -I - "$OUT" <<'PY'
import json, os, pathlib, sys
out = pathlib.Path(sys.argv[1])
def output(step):
    return json.loads((out / f"{step}.json").read_bytes())
records = {r["step"]: r for r in map(json.loads, (out / "smoke_log.jsonl").read_text().splitlines())}
def head_moved(step):
    record = records[step]
    return record["detail"]["observation"]["input_digests"]["head"] != record["output_digests"]["head"]
errors = []
def require(holds, text):
    if not holds:
        errors.append(text)
def alive(signal_to, number):
    try:
        signal_to(number, 0)
    except ProcessLookupError:
        return False
    return True

points = output("lab-cancel")["points"]
require(len(points) == 9 and all(p["first_failing"] is None for p in points), "lab: not nine correct points")
require("released before the worker was reaped" in output("lab-release-before-reap")["violated"],
        "the planted supervisor was caught by another requirement")

timed_out = output("timeout-reap")["data"]["process_witness"]
observed = json.loads((out / "observed.json").read_bytes())
require(observed["seen"] == {"pid": timed_out["pid"], "pgid": timed_out["pgid"]}, "the observer saw another worker")
require(observed["gone"] is True, "the observer did not see the worker go")
require(not alive(os.kill, timed_out["pid"]) and not alive(os.killpg, timed_out["pgid"]), "a process is left")
require(timed_out["deadline_ms"] <= 5000 and timed_out["signal_sent"] in (15, 9), "no deadline signal")
require(timed_out["wait_signal"] in (15, 9), "the worker did not end by a signal")
order = [event["event"] for event in sorted(timed_out["events"], key=lambda event: int(event["seq"]))]
wanted = ["ReservationAcquired", "ChildSpawned", "InterruptionTriggered", "SignalSent", "WaitStatusCaptured",
          "ReapObserved", "ReservationReleased"]
require([event for event in wanted if event in order] == list(dict.fromkeys(order)) and order[-1] == wanted[-1],
        f"events out of order: {order}")

for step in ("timeout-reap", "io-failure"):
    data = output(step)["data"]
    require((data["classification"], data["committed_frame_delta"]) == ("ProvenPreCommitAbort", 0), f"{step}: {data}")
    require(data["head_before"] is None and data["head_after"] is None, f"{step}: the journal is not empty")
require(output("io-failure")["data"]["process_witness"]["wait_exit_code"] == 66, "not the worker's own I/O failure")
for step in ("timeout-reap", "cancel-pre", "io-failure", "recover", "fresh-while-unknown", "aggtime"):
    require(not head_moved(step), f"{step}: the head moved")
require(head_moved("cancel-post") and head_moved("commit-after-abort"), "a commit did not move the head")

original = json.loads((out / "request.json").read_bytes())["identity"]["occurrence"]
for step in ("cancel-post", "fresh-while-unknown"):
    actions = [action["argv"] for action in output(step)["next_actions"]]
    require(output(step)["data"]["classification"] == "PostCommitUnknown", f"{step}: not unknown")
    require(len(actions) == 1 and actions[0][:3] == ["fquarry", "action", "status"]
            and f"--occurrence={original}" in actions[0], f"{step}: next actions {actions}")

def stock(step):
    balance = output(step)["data"]["balances"]["stock"]
    return balance["physical"], balance["reserved"], balance["free"]
ONE_EFFECT, NO_EFFECT = ("100", "60", "40"), ("100", "0", "100")
require(output("recover")["data"]["status"] == "Recorded" and stock("recover") == ONE_EFFECT, "recover: not one effect")
settled = {"CandidateHead": ("Recorded", ONE_EFFECT, "0"), "OldHead": ("AbsentAtHead", NO_EFFECT, "1")}
selection = output("recover-crash")["data"]["recovery"]["selection"]
status, balance, frames = settled.get(selection, (None, None, None))
require((output("recover-crash")["data"]["status"], stock("recover-crash")) == (status, balance),
        f"recover-crash: {selection} with another state")
require(output("retry-after-crash")["data"]["appended_frames"] == frames and stock("retry-after-crash") == ONE_EFFECT,
        f"retry-after-crash: not exactly one effect after {selection}")

scenario = json.loads((out / "scenario.json").read_bytes())
after = output("aggtime")["data"]
require((after["at"], after["evidence_cut"]) == (scenario["evaluated_at"], scenario["evidence_cut"]),
        "the host timeout changed AggTime or the evidence cut")
require(after["status"] == "AbsentAtHead", "aggtime: the aborted occurrence is recorded")
require(output("commit-after-abort")["data"]["appended_frames"] == "1" and stock("commit-after-abort") == ONE_EFFECT,
        "commit-after-abort: not one effect")
print(f"killed publication: the recovery selected {selection}")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-011 on $TARGET: every step matched; smoke log $LOG"
