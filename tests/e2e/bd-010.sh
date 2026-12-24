#!/usr/bin/env bash
# BD-010: the registered `intake` verb commits one modelled effect through the runtime's single `Cx`, loses an
# acknowledgement and recovers it, and the run is bound to the live dependency graph by a `RuntimeWitness`.
# Run it once on each native target. Every step is run and recorded by `xtask e2e-log run`; the cells are
# synthetic, and a passing run is the producer's own check, not an independent gate Pass.
#
# Each step on a cell names the cell's HEAD file as an input and as an output, so its record holds the journal head
# before and after the command. Exits 3 (102) and 4 (309) are not here: no input reaches them through `intake`.
#
# Needs three built binaries:
#   cargo build -p xtask -p fquarry-cli                                     (BD010_XTASK_BIN, BD010_FQUARRY_BIN)
#   cargo build --release -p fquarry-runtime --example intake_schedules     (BD010_LAB_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
#
# `bd-010.sh stage` is the run that earns the receipt of this bead's INT-AS-001 stage. The cases are in
# crates/xtask/examples/intake_case.rs, their inputs in int-as-001-intake/cases.toml and their answers in its
# stage.json. tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and describes the variables that choose
# the programs, the commit and the OS users. All programs have to be release builds: the verifier admits 64 MiB. The
# records hold the target graph and the witness's receipt id, which tell the runs on the two targets apart.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-010-$(date -u +%Y%m%dT%H%M%SZ)}"
    export BATTERY_CASE_DETAILS="witness=/report/witness"
    BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/release}"
    export BATTERY_BIN_DIR="$BIN_DIR"
    BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$BIN_DIR/fquarry" "xtask=$BIN_DIR/xtask")"
    export BATTERY_PINS
    exec bash tests/e2e/lib/battery.sh run int-as-001-intake intake_case
    ;;
  *) echo "usage: bd-010.sh [stage]" >&2; exit 2 ;;
esac
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
XTASK="${BD010_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY="${BD010_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
LAB="${BD010_LAB_BIN:-$TARGET_DIR/release/examples/intake_schedules}"
ROSTER=crates/fquarry-runtime/tests/fixtures/bd010_roster.json
RUN_ID="${BD010_RUN_ID:-bd-010-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD010_OUT_DIR:-out/bd-010/$RUN_ID}"
for binary in "$XTASK" "$FQUARRY" "$LAB"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
OUT="$(cd "$OUT" && pwd)"
LOG="$OUT/smoke_log.jsonl"
TARGET="$(rustc -vV | sed -n 's/^host: //p')" || exit 5
case "$TARGET" in
  x86_64-unknown-linux-gnu) OTHER_TARGET=aarch64-apple-darwin ;;
  aarch64-apple-darwin) OTHER_TARGET=x86_64-unknown-linux-gnu ;;
  *) echo "$TARGET is not a registered target" >&2; exit 5 ;;
esac
RUNNER=(--runner-kind "${BD010_RUNNER_KIND:-rch}" --runner-host "${BD010_RUNNER_HOST:-$(hostname -s)}")
DETAIL='{}'

# step NAME WORLD EXPECTED_EXIT REFUSAL|- [logger options...] -- COMMAND...
step() {
  local name="$1" world="$2" expected="$3" refusal="$4" options=() status
  shift 4
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$refusal" == "-" ]] || options+=(--expect-refusal "$refusal")
  [[ "$name" == graph ]] || options+=(--detail-json "$DETAIL")
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world "$world" \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" "${options[@]}" \
    -- "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected ${refusal#-}"
}

# value FILE KEY...: one string of a JSON file
value() {
  python3 -I -c 'import functools,json,sys
print(functools.reduce(lambda d, k: d[k], sys.argv[2:], json.load(open(sys.argv[1]))))' "$@"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
GRAPH=/target_graphs/0
step graph Reality 0 - --input lock=Cargo.lock --input stack=franken-stack.lock \
  --detail-from-stdout "target=$GRAPH/target" --detail-from-stdout "toolchain=$GRAPH/toolchain" \
  --detail-from-stdout "runner=$GRAPH/runner" --detail-from-stdout "graph_digest=$GRAPH/graph_digest" \
  --detail-from-stdout "lock_digest=$GRAPH/lock_digest" \
  --detail-from-stdout "runtime_package_ids=$GRAPH/runtime_package_ids" \
  -- "$XTASK" check-stack-use --target "$TARGET" "${RUNNER[@]}"

# details [KEY=VALUE...]: what every later record repeats from the graph, and the given strings
details() {
  python3 -I -c 'import json,sys
graph = json.load(open(sys.argv[1]))["target_graphs"][0]
detail = {key: graph[key] for key in ("target", "toolchain", "runner", "graph_digest")}
print(json.dumps(detail | dict(pair.split("=", 1) for pair in sys.argv[2:])))' "$OUT/graph.json" "$@"
}
DETAIL="$(details)"
SOURCES=(--input lab_harness.rs=crates/fquarry-runtime/src/lab_harness.rs
  --input intake_schedules.rs=crates/fquarry-runtime/examples/intake_schedules.rs)
step lab-seeds Sim 0 - "${SOURCES[@]}" --detail-from-stdout protocol -- "$LAB" seeds 1000
step lab-adverse Sim 0 - "${SOURCES[@]}" --detail-from-stdout points -- "$LAB" adverse None 100
step lab-adverse-root-first Sim 8 FQUARRY-REF-530 "${SOURCES[@]}" --detail-from-stdout violated \
  -- "$LAB" adverse PlantedRootFirst 100
step lab-adverse-double-commit Sim 8 FQUARRY-REF-530 "${SOURCES[@]}" --detail-from-stdout violated \
  -- "$LAB" adverse PlantedDoubleCommit 100

# Two cells opened from the scenario that `robot-docs` shows, and the request that each cell proposes for itself.
"$FQUARRY" robot-docs schemas --json >"$OUT/schemas.json" || { echo "no scenario from robot-docs" >&2; exit 8; }
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
scenario = json.loads((out / "schemas.json").read_bytes())["data"]["synthetic_intake"]["scenario_example"]
(out / "scenario.json").write_text(json.dumps(scenario))
(out / "real.json").write_text(json.dumps(scenario | {"synthetic": False}))
PY
for cell in first lost; do
  "$FQUARRY" intake --cell "$OUT/$cell" --initialize "$OUT/scenario.json" --json >"$OUT/$cell-opened.json" ||
    { cat "$OUT/$cell-opened.json" >&2; exit 8; }
done
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
opened = [json.loads((out / f"{cell}-opened.json").read_bytes()) for cell in ("first", "lost")]
first, lost = (answer["data"]["next_request"] for answer in opened)
assert first == lost, "the same scenario proposed two requests"
(out / "request.json").write_text(json.dumps(first))
first["operation"]["Reserve"]["amounts"]["stock"] = "61"
(out / "changed.json").write_text(json.dumps(first))
PY
OCCURRENCE="$(value "$OUT/request.json" identity occurrence)"
EFFECT="$(value "$OUT/request.json" identity effect)"

# on CELL REQUEST: the logger options of a step on that cell
on() { ON=(--input "head=$OUT/$1/cell/HEAD" --output "head=$OUT/$1/cell/HEAD" --input "request=$OUT/$2.json"); }
FRAMES=(--detail-from-stdout committed_frames=/data/appended_frames)
NEXT=(--detail-from-stdout next_action=/next_actions/0/argv)
DETAIL="$(details "verb=intake" "occurrence=$OCCURRENCE" "effect=$EFFECT")"
on first request
step normal Sim 0 - "${ON[@]}" "${FRAMES[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/first" --input "$OUT/request.json" --json
on lost request
step lost-ack Sim 9 FQUARRY-REF-310 "${ON[@]}" "${NEXT[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/lost" --input "$OUT/request.json" --withhold-ack --json
DETAIL="$(details "verb=action status" "occurrence=$OCCURRENCE" "effect=$EFFECT")"
step status Sim 0 - "${ON[@]}" "${FRAMES[@]}" \
  -- "$FQUARRY" action status --cell "$OUT/lost" --occurrence "$OCCURRENCE" --json
DETAIL="$(details "verb=intake" "occurrence=$OCCURRENCE" "effect=$EFFECT")"
step exact-retry Sim 0 - "${ON[@]}" "${FRAMES[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/lost" --input "$OUT/request.json" --json
on lost changed
step changed-payload Sim 6 FQUARRY-REF-306 "${ON[@]}" "${NEXT[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/lost" --input "$OUT/changed.json" --json

# The other exits that an input to this verb reaches, and a verb that the registry does not hold.
cp -R "$OUT/first" "$OUT/damaged"
printf 'damaged' >"$OUT/damaged/cell/objects/$(value "$OUT/normal.json" data head digest)"
on damaged request
step missing-cell Sim 5 FQUARRY-REF-235 --input "request=$OUT/request.json" \
  -- "$FQUARRY" intake --cell "$OUT/absent" --input "$OUT/request.json" --json
step scenario-not-synthetic Sim 7 FQUARRY-REF-301 --input "scenario=$OUT/real.json" \
  -- "$FQUARRY" intake --cell "$OUT/absent" --initialize "$OUT/real.json" --json
step damaged-frame Sim 8 FQUARRY-REF-232 "${ON[@]}" \
  -- "$FQUARRY" intake --cell "$OUT/damaged" --input "$OUT/request.json" --json
DETAIL="$(details)"
step unregistered-verb Sim 2 FQUARRY-REF-492 --input verbs=registries/verbs.toml \
  -- "$FQUARRY" intake-everything --cell "$OUT/lost" --input "$OUT/request.json" --json

cp "$LOG" "$OUT/steps-before-witness.jsonl"
WITNESS="$OUT/witness.json"
step witness Reality 0 - --input "answer=$OUT/normal.json" --input "steps=$OUT/steps-before-witness.jsonl" \
  --detail-from-stdout receipt_id --detail-from-stdout observed \
  -- "$XTASK" check-stack-use --target "$TARGET" "${RUNNER[@]}" \
  --witness-answer "$OUT/normal.json" --witness-log "$OUT/steps-before-witness.jsonl"
DETAIL="$(details "receipt_id=$(value "$WITNESS" receipt_id)")"
step witness-holds Reality 0 - --input "witness=$WITNESS" \
  -- "$XTASK" check-stack-use --target "$TARGET" "${RUNNER[@]}" --check-witness "$WITNESS"
# Both native targets resolve the same graph today, so a witness of the other one differs in its target alone.
# tests/stack_admission.rs changes the graph digest and every other field.
step witness-of-another-target Reality 8 FQUARRY-REF-530 --input "witness=$WITNESS" \
  -- "$XTASK" check-stack-use --target "$OTHER_TARGET" "${RUNNER[@]}" --check-witness "$WITNESS"
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What the outputs must say, written by hand from the bead and plan section 35.7.
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
def output(step):
    return json.loads((out / f"{step}.json").read_bytes())
records = {r["step"]: r for r in map(json.loads, (out / "smoke_log.jsonl").read_text().splitlines())}
def heads(step):
    record = records[step]
    return record["detail"]["observation"]["input_digests"]["head"], record["output_digests"]["head"]
errors = []
def require(holds, text):
    if not holds:
        errors.append(text)

require(len(output("graph")["target_graphs"][0]["runtime_package_ids"]) == 1, "not exactly one runtime package id")
seeds = output("lab-seeds")["protocol"]
require(seeds["replay_pairs_passed"] == 1000, "not every seed replayed")
require(seeds["one_sided_95_zero_miss_bound"] == "0.0029912", "1 - 0.05^(1/1000) is 0.0029912")
require(all(p["first_failing"] is None for p in output("lab-adverse")["points"]), "an adverse schedule failed")
require(len(output("lab-adverse")["points"]) == 9, "not the nine points of plan section 35.7")
for step, violated in (("lab-adverse-root-first", "NormalCommit: the head was not written last"),
                       ("lab-adverse-double-commit", "NormalCommit: wrong number of committed effects")):
    require(output(step)["violated"] == violated, f"{step}: caught by another requirement: {output(step)['violated']}")

request = json.loads((out / "request.json").read_bytes())
normal, status, retry = (output(step) for step in ("normal", "status", "exact-retry"))
require(request["operation"]["Reserve"]["amounts"]["stock"] == "60", "the request is not for 60 short tons")
require(normal["status"] == "CommittedSim" and normal["data"]["appended_frames"] == "1", "normal: not one frame")
require(normal["data"]["runtime"]["live_cx"] is True, "normal: no live Cx")
# The same request on an equal cell gives the same frame, so the lost answer is known from the first cell.
for step, answer in (("status", status), ("exact-retry", retry)):
    data, stock = answer["data"], answer["data"]["balances"]["stock"]
    require(data["appended_frames"] == "0", f"{step}: appended a frame")
    require(data["head"] == normal["data"]["head"], f"{step}: another head")
    require(data["receipt"] == normal["data"]["receipt"], f"{step}: another disposition")
    require((stock["physical"], stock["reserved"], stock["free"]) == ("100", "60", "40"), f"{step}: a second debit")
require(retry["data"]["append_kind"] == "ExactRetry" and retry["data"]["new_effect"] is False, "the retry was new")
for step in ("lost-ack", "changed-payload"):
    actions = [action["argv"] for action in output(step)["next_actions"]]
    named = [word for argv in actions for word in argv if request["identity"]["occurrence"] in word]
    require(len(actions) == 1 and actions[0][:3] == ["fquarry", "action", "status"] and named,
            f"{step}: its only next action is not the original occurrence's status")
for step in ("normal", "lost-ack"):
    require(heads(step)[0] != heads(step)[1], f"{step}: the head did not move")
require(heads("normal") == heads("lost-ack"), "the two cells moved between different heads")
for step in ("status", "exact-retry", "changed-payload", "damaged-frame"):
    require(heads(step)[0] == heads(step)[1], f"{step}: the head moved")
require(not (out / "absent").exists(), "a refused command created a cell")

witness = output("witness")
require(witness["observed"] == records["witness"]["prev"], "the witness does not name the record before it")
identity = request["identity"]
require((witness["command"], witness["occurrence"], witness["effect"])
        == ("intake", identity["occurrence"], identity["effect"]), "the witness names another run")
require("witness target" in output("witness-of-another-target")["why"], "refused for another reason than the target")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-010 on $TARGET: every step matched; smoke log $LOG"
