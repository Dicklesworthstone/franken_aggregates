#!/usr/bin/env bash
# Runs one known-answer battery from its pins to a verdict. Each tests/e2e/bd-021.NN.sh names its gate and case program:
#   battery.sh run GATE CASE_PROGRAM [STEPS PROGRAM ARG...]
# GATE is a folder of crates/fquarry-verify/fixtures/known_answers. STEPS are checks of the gate's own, one name or more
# joined by commas: after the cases, `PROGRAM ARG... NAME` runs for each, finds the cases' answers in
# $OUT/cases/*.answer and must end with exit 0.
#   battery.sh log GATE CASE_PROGRAM REGEX
# only runs and records the registered cases whose names match, for a second target of a gate: no bundle, no verdict.
#
# Steps: pins, every registered case and control, STEPS, oracle, bundle, verify, and verify-mutated-omit, -reorder,
# -duplicate and -alter. `xtask e2e-log run` runs and records each one. What a case must answer comes from the gate's
# stage.json, which derive_stages.py derives from the fixtures without product code.
#
# The bundle step runs the registered steps again in a log of their own, because a bundle holds those steps and nothing
# else. Then each principal does its part with its own key: the producer drafts and seals, the witness signs what it
# read in the log, and the verifier writes the trust root. For the bundle that passes, the verifier also writes
# $OUT/verifier/stage-receipt.json, unsigned: what `fquarry-verify collect` takes once the verifier's key signed it.
#
# For a gate whose entry point is `external_binary`, the verifier reruns the case program itself. The cases then get the
# exported commit and the measured runner instead of a fixture folder, and $OUT/stage.json adds these and the program's
# digest to the committed stage. BATTERY_PINS names the folder that build_pin.sh filled, for a gate that also starts
# pinned programs of other repositories: the cases get it as --pins, the log records each <component>.build.json as the
# input <component>-build, and the bundle's PinSet names each program with its own commit. BATTERY_ROWS names a folder
# of tables that `fquarry-ingest adopt` wrote and that may not leave their host: the cases get it as --rows, and the log
# records each of its files as an input, so the digests travel and the tables do not. BATTERY_ARCHIVES names the folder
# that `bd-057.sh prepare` filled: the cases get it as --archives, and the log records its inputs.json, which holds the
# digest of each archive, as the input `evidence`.
#
# Needs xtask, fquarry-verify and the case program, built from the commit under test.
#   BATTERY_BIN_DIR    the folder they were built in (default: $CARGO_TARGET_DIR/debug or target/debug)
#   BATTERY_COMMIT     the full commit id, and BATTERY_TREE an export of it (default: an export of HEAD)
#   BATTERY_MANIFEST   the CleanBuildManifest of that build (default: measured here)
#   BATTERY_OUT        a new output folder outside the tree; BATTERY_RUN_ID names the run
#   BATTERY_CASES_AS       the OS user of the cases in this script's own log (default: the caller). A gate about denied
#                          reads needs it where the caller is root, whom no file mode stops.
#   BATTERY_CASE_DETAILS   KEY=/json/pointer words: what each case's record copies out of what the case printed
#   BATTERY_STEP_DETAILS   the same for the gate's own STEPS
#   BATTERY_DETAILS        "KEY":VALUE members of JSON that the caller knows, for the records of all other steps
#   BATTERY_CASE_KNOWN     the same for the records of the cases
#   BATTERY_ALTERED        CONTROL=STEP words: for each, one more altered bundle and a step verify-mutated-CONTROL. In
#                          that bundle the answer of the registered control stands for STEP: in the place of STEP's own
#                          answer, or as one step more than the stage has
#   BATTERY_OMIT           the registered case or control that the bundle `omit` lacks (default: the last case)
#   BATTERY_PRODUCER, BATTERY_WITNESS, BATTERY_VERIFIER   OS users, for a caller that may `sudo -u` to them
# Without those users the caller plays all three parts. That shows that the mechanism works; it is no custody, and the
# verdict stays a self-check (ADR-VERIFY-06, ADJ-R1-3).
#
# Exit 0: verdict Pass, and each altered bundle refused for its own defect. 8: a step differed. 5: it could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
REPO="$PWD"
MODE="${1:?run, log or bundle}" GATE="${2:?gate folder}" CASE_PROGRAM="${3:?case program}"
OWN_STEPS="${4:-}"
shift $(($# < 4 ? $# : 4)) # what is left runs each of the gate's own steps
FIXTURES="crates/fquarry-verify/fixtures/known_answers"
STAGE="$REPO/$FIXTURES/$GATE/stage.json"
[[ "$MODE" != bundle ]] || STAGE="$BATTERY_STAGE"
BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-$REPO/target}/debug}"
XTASK="$BIN_DIR/xtask" VERIFY="$BIN_DIR/fquarry-verify" CASE="$BIN_DIR/examples/$CASE_PROGRAM"
PRODUCER="${BATTERY_PRODUCER:-}" WITNESS="${BATTERY_WITNESS:-}" VERIFIER="${BATTERY_VERIFIER:-}"
PINS="${BATTERY_PINS:+$(realpath "$BATTERY_PINS")}"
ROWS="${BATTERY_ROWS:+$(realpath "$BATTERY_ROWS")}"
ARCHIVES="${BATTERY_ARCHIVES:+$(realpath "$BATTERY_ARCHIVES")}"

stages() { python3 -I "$FIXTURES/derive_stages.py" "$1" "$GATE"; }
stop() { echo "$GATE: $1" >&2; exit "${2:-8}"; }

# by OS_USER PROGRAM ARG...: run the program as that user, or as the caller if the user is empty. A host may give every
# login a TMPDIR that only its owner can write to, so the user gets the caller's.
by() {
  local user="$1"
  shift
  if [[ -n "$user" ]]; then sudo -n -u "$user" -- env TMPDIR="${TMPDIR:-/tmp}" "$@"; else "$@"; fi
}

# log_step OS_USER LOG ROSTER RUN_ID STEP EXIT REFUSAL|- WORLD DETAIL_JSON [e2e-log options...] -- PROGRAM ARG...
log_step() {
  local user="$1" log="$2" roster="$3" run="$4" step="$5" expected="$6" refusal="$7" world="$8" detail="$9" status
  shift 9
  [[ "$refusal" == - ]] || set -- --expect-refusal "$refusal" "$@"
  status="$(by "$user" "$XTASK" e2e-log run --log "$log" --roster "$roster" --run-id "$run" --step "$step" \
    --world "$world" --expect-exit "$expected" --detail-json "$detail" "$@")" || stop "step $step differed: $status"
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

# log_cases OS_USER LOG ROSTER RUN_ID FOLDER [e2e-log options...]: every registered case and control, in order.
log_cases() {
  local user="$1" log="$2" roster="$3" run="$4" folder="$5" step expected refusal answer inputs world
  local kind input options detail case_options=() as=()
  shift 5
  [[ -n "$user" || -z "${BATTERY_CASES_AS:-}" ]] ||
    as=(sudo -n -u "$BATTERY_CASES_AS" -- env "TMPDIR=${TMPDIR:-/tmp}")
  while IFS= read -r input; do case_options+=("$input"); done <"$OUT/case-options"
  while IFS=$'\t' read -r step expected refusal answer inputs world; do
    options=()
    while read -r input; do options+=(--input "$input"); done <"$OUT/inputs"
    for detail in ${BATTERY_CASE_DETAILS:-}; do options+=(--detail-from-stdout "$detail"); done
    if [[ "$refusal" == - ]]; then kind=case; else kind=control; fi
    detail="\"case_id\":\"$step\",\"cut\":\"$CUT\",\"expected_digest\":\"$answer\",\"inputs_digest\":\"$inputs\""
    detail+="${BATTERY_CASE_KNOWN:+,$BATTERY_CASE_KNOWN}"
    # Made-up data are marked as such in the record, by the case itself where it reports that.
    [[ "$world" != Sim || "${BATTERY_CASE_DETAILS:-}" == *synthetic=* ]] || detail+=",\"synthetic\":true"
    log_step "$user" "$log" "$roster" "$run" "$step" "$expected" "$refusal" "$world" "{$detail}" \
      "${options[@]}" "$@" --output "$step=$folder/$step.answer" --stdout-file "$folder/$step.out" \
      --stderr-file "$folder/$step.err" -- \
      ${as[@]+"${as[@]}"} "$CASE" "${case_options[@]}" --cut "$CUT" --output "$folder/$step.answer" "$kind" "$step"
    [[ "$(python3 -I tests/e2e/lib/b3sum.py "$folder/$step.answer")" == "$answer" ]] ||
      stop "$step answered $(cat "$folder/$step.answer"), which is not the answer derived from the fixtures"
  done <"$OUT/steps"
}

oracle_of() { # STAGE_FILE: its oracle, or nothing
  python3 -I -c 'import json,sys; print(*json.load(open(sys.argv[1]))["registration"]["allowed_oracles"][:1])' "$1"
}

public_key() { # OS_USER KEY_FILE
  by "$1" "$XTASK" verify-bundle public-key --key "$2" |
    python3 -I -c 'import json,sys; print(json.load(sys.stdin)["public_key_hex"])'
}

bundle() {
  local p="$OUT/producer" w="$OUT/witness" v="$OUT/verifier" oracle oracle_input=() claims=() start end change
  local altered=() producer_key witness_key producer_id witness_id
  local producer="${PRODUCER:-local-producer}" witness="${WITNESS:-local-witness}"
  [[ -z "$PINS" ]] || claims=(--pins "$PINS")
  oracle="$(oracle_of "$STAGE")"
  if [[ -n "$oracle" ]]; then
    oracle_input=(--input "oracle=$OUT/oracle.out") claims+=(--oracle "$oracle=oracle")
  fi
  start="$(python3 -I -c 'import time; print(time.time_ns())')"
  end="$((start + 3600000000000))"
  by "$PRODUCER" "$XTASK" verify-bundle keygen --key "$p/key"
  by "$WITNESS" "$XTASK" verify-bundle keygen --key "$w/key"
  # Every run makes new keys. A key id with digits of its key lets one trust root hold the keys of many runs.
  producer_key="$(public_key "$PRODUCER" "$p/key")"
  witness_key="$(public_key "$WITNESS" "$w/key")"
  producer_id="$producer-${producer_key:0:16}" witness_id="$witness-${witness_key:0:16}"

  by "$PRODUCER" "$XTASK" verify-bundle roster --stage "$STAGE" --out "$p/roster.json"
  by "$PRODUCER" "$XTASK" e2e-log begin --log "$p/log.jsonl" --roster "$p/roster.json" --run-id "$RUN_ID-registered"
  log_cases "$PRODUCER" "$p/log.jsonl" "$p/roster.json" "$RUN_ID-registered" "$p" \
    ${oracle_input[@]+"${oracle_input[@]}"}
  by "$PRODUCER" "$XTASK" verify-bundle draft --stage "$STAGE" --manifest "$MANIFEST" --log "$p/log.jsonl" \
    --commit "$COMMIT" --commit-tree "$TREE" --bin-dir "$BIN_DIR" --producer "$producer" \
    --storage "file://$p" ${claims[@]+"${claims[@]}"} --out "$p/draft.json"
  by "$WITNESS" "$XTASK" verify-bundle witness --draft "$p/draft.json" --stage "$STAGE" --log "$p/log.jsonl" \
    --window-start "$start" --window-end "$end" --principal "$witness" --key-id "$witness_id" --key "$w/key" \
    --out "$w/witness.json"
  by "$PRODUCER" "$XTASK" verify-bundle seal --draft "$p/draft.json" --witness "$w/witness.json" \
    --key-id "$producer_id" --key "$p/key" --out "$p/bundle.json"

  # What a producer would send that changes the run and signs the result: without one step, with the first two steps
  # swapped, with the first step twice, and with another answer to the last case; and what BATTERY_ALTERED names.
  while IFS= read -r change; do altered+=("$change"); done <"$OUT/altered"
  by "$PRODUCER" python3 -I -c 'import json,sys
folder, last, omitted, *more = sys.argv[1:]
draft = json.load(open(f"{folder}/draft.json"))
steps, outputs = draft["steps"], draft["outputs"]
def answer(name, digest):
    return {"outputs": [{**each, "digest": digest} if each["name"] == name else each for each in outputs]}
changes = {
    "omit": {"steps": [step for step in steps if step["step"] != omitted]},
    "reorder": {"steps": [steps[1], steps[0], *steps[2:]]},
    "duplicate": {"steps": [steps[0], *steps]},
    "alter": answer(last, "0" * 64),
}
for change, step, digest, _ in (line.split("\t") for line in more):
    if any(each["name"] == step for each in outputs):
        changes[change] = answer(step, digest)
    else:
        changes[change] = {"steps": [*steps, {**steps[-1], "step": step}],
                           "outputs": [*outputs, {"name": step, "digest": digest}]}
for change, altered in changes.items():
    json.dump({**draft, **altered}, open(f"{folder}/{change}-draft.json", "x"))' "$p" "$LAST_CASE" \
    "${BATTERY_OMIT:-$LAST_CASE}" ${altered[@]+"${altered[@]}"}
  for change in omit reorder duplicate alter $(cut -f1 "$OUT/altered"); do
    by "$PRODUCER" "$XTASK" verify-bundle seal --draft "$p/$change-draft.json" --witness "$w/witness.json" \
      --key-id "$producer_id" --key "$p/key" --out "$p/$change-bundle.json"
  done

  by "$VERIFIER" "$XTASK" verify-bundle trust-root --id "$GATE-trust-root" --verifier "${VERIFIER:-local-verifier}" \
    --stage "$STAGE" --manifest "$MANIFEST" --producer "$producer:$producer_id:$producer_key" \
    --witness "$witness:$witness_id:$witness_key" --out "$v/trust.json"
}

if [[ "$MODE" == bundle ]]; then
  bundle
  exit 0
fi
[[ "$MODE" == run || "$MODE" == log ]] || stop "unknown mode $MODE" 2
ONLY="" # every registered case
[[ "$MODE" == run ]] || { ONLY="${OWN_STEPS:?the cases to log}" OWN_STEPS=""; }

for binary in "$XTASK" "$VERIFY" "$CASE"; do
  [[ -x "$binary" ]] || stop "missing $binary; build xtask, fquarry-verify and the example $CASE_PROGRAM first" 5
done
RUN_ID="${BATTERY_RUN_ID:-$GATE-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BATTERY_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-battery.XXXXXX")/$RUN_ID}"
[[ ! -e "$OUT" ]] || stop "the output folder $OUT exists" 5
mkdir -p "$OUT" || exit 5
for part in "producer $PRODUCER" "witness $WITNESS" "verifier $VERIFIER"; do
  mkdir -m 755 "$OUT/${part%% *}" # holds a key, so no group may write there, whatever the umask
  [[ -z "${part#* }" ]] || chown "${part#* }" "$OUT/${part%% *}"
done
if [[ -n "${BATTERY_COMMIT:-}" ]]; then
  COMMIT="$BATTERY_COMMIT" TREE="${BATTERY_TREE:?BATTERY_COMMIT needs BATTERY_TREE}"
else
  COMMIT="$(git rev-parse HEAD)" TREE="$OUT/tree"
  mkdir "$TREE"
  git archive "$COMMIT" | tar -x -C "$TREE"
fi
MANIFEST="${BATTERY_MANIFEST:-$OUT/manifest.json}"
if [[ -z "${BATTERY_MANIFEST:-}" ]]; then
  "$XTASK" check-allowlist --runner-kind rch --runner-host "$(hostname)" --manifest-out "$MANIFEST" \
    >"$OUT/check-allowlist.out" || stop "no build manifest: $(tail -c 600 "$OUT/check-allowlist.out")"
fi
CUT="$(python3 -I -c 'import json,sys
print(json.load(open(sys.argv[1]))["registration"]["expected_steps"][0]["expected_cut"])' "$STAGE")"
stages steps | awk -F '\t' -v only="$ONLY" '$1 ~ only' >"$OUT/steps"
[[ -s "$OUT/steps" ]] || stop "no registered case matches $ONLY" 2
stages inputs >"$OUT/inputs"
if [[ -n "$PINS" ]]; then
  for record in "$PINS"/*.build.json; do
    echo "$(basename "$record" .build.json)-build=$record" >>"$OUT/inputs"
  done
fi
if [[ -n "$ROWS" ]]; then
  for record in "$ROWS"/*.adoption.json "$ROWS"/*.rows; do
    [[ -f "$record" ]] || stop "BATTERY_ROWS has no $(basename "$record")" 5
    echo "$(basename "$record")=$record" >>"$OUT/inputs"
  done
fi
[[ -z "$ARCHIVES" ]] || echo "evidence=$ARCHIVES/inputs.json" >>"$OUT/inputs"
# A line for each word of BATTERY_ALTERED: the control, the step, the digest of the control's answer, and what the
# verifier says about a bundle with that change.
python3 -I - "$OUT/steps" ${BATTERY_ALTERED:-} >"$OUT/altered" <<'PY' || stop "a wrong word in BATTERY_ALTERED" 5
import sys
steps = {line[0]: line for line in (line.rstrip("\n").split("\t") for line in open(sys.argv[1]))}
answers, taken = {name: line[3] for name, line in steps.items()}, ["omit", "reorder", "duplicate", "alter"]
for word in sys.argv[2:]:
    control, _, step = word.partition("=")
    if control not in steps or steps[control][2] == "-":
        sys.exit(f"{word}: the stage has no control `{control}`")
    if control in taken:
        sys.exit(f"{word}: there is a bundle `{control}` already")
    if not step or answers.get(step) == answers[control]:
        sys.exit(f"{word}: the bundle would not differ from the right one")
    taken.append(control)
    defect = f"rerun output `{step}` mismatch" if step in steps else (
        f"step coverage failure (ExtraStep): unexpected trailing step `{step}`")
    print(control, step, answers[control], defect, sep="\t")
PY
LAST_CASE="$(awk -F '\t' '$3 == "-" {last = $1} END {print last}' "$OUT/steps")"
printf '%s\n' --fixtures "$FIXTURES/$GATE" >"$OUT/case-options"
if grep -q '"kind": "external_binary"' "$STAGE"; then
  python3 -I - "$STAGE" "$MANIFEST" "$OUT" "$CASE" "$("$XTASK" check-rider blake3 --file "$CASE")" "$TREE" \
    "--pins=$PINS" "--rows=$ROWS" "--archives=$ARCHIVES" <<'PY'
import json, os, sys
stage, manifest, out, program, digest, tree, *folders = sys.argv[1:]
stage, runner = json.load(open(stage)), json.load(open(manifest))["runner"]
options = {"--fixtures": os.path.abspath(tree), "--runner-kind": runner["kind"], "--runner-host": runner["host"]}
options |= {flag: folder for flag, _, folder in (each.partition("=") for each in folders) if folder}
stage["registration"]["allowed_args"] += [
    {"flag": flag, "allowed_values": [value]} for flag, value in options.items()]
stage["registration"]["registered_entrypoint"] |= {"executable_path": os.path.abspath(program), "binary_digest": digest}
json.dump(stage, open(f"{out}/stage.json", "x"), indent=2)
open(f"{out}/case-options", "w").writelines(f"{word}\n" for option in options.items() for word in option)
PY
  STAGE="$OUT/stage.json"
fi
export BATTERY_BIN_DIR="$BIN_DIR" BATTERY_STAGE="$STAGE" RUN_ID OUT COMMIT TREE MANIFEST CUT LAST_CASE

LOG="$OUT/smoke_log.jsonl" ROSTER="$OUT/roster.json"
ORACLE="$(oracle_of "$STAGE")"
python3 -I - "$OUT/steps" "$GATE" "$ROSTER" "$MODE" "$OWN_STEPS${ORACLE:+,oracle}" $(cut -f1 "$OUT/altered") <<'PY'
import json, sys
lines = [line.rstrip("\n").split("\t") for line in open(sys.argv[1])]
worlds = {line[0]: line[5] for line in lines}
fields = ["case_id", "expected_digest", "inputs_digest"]
after = [] if sys.argv[4] == "log" else [
    *filter(None, sys.argv[5].split(",")), "bundle", "verify",
    *(f"verify-mutated-{change}" for change in ["omit", "reorder", "duplicate", "alter", *sys.argv[6:]])]
steps = [
    {"step": step, "world": worlds.get(step, "Replay"),
     "required_detail_fields": fields + (["receipt_id"] if step == "verify" else [])}
    for step in ["pins", *worlds, *after]
]
roster = {"schema": "fquarry.step_roster.v1", "roster_id": f"{sys.argv[2]}-e2e-v2", "steps": steps}
json.dump(roster, open(sys.argv[3], "x"))
PY
"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.out" || stop "no log" 5

INPUTS="$(head -1 "$OUT/steps" | cut -f5)" KNOWN="${BATTERY_DETAILS:-}"
# step NAME EXIT REFUSAL|- [e2e-log options...] -- PROGRAM ARG...: a step of this script's own log.
step() {
  local name="$1" expected="$2" refusal="$3"
  shift 3
  log_step "" "$LOG" "$ROSTER" "$RUN_ID" "$name" "$expected" "$refusal" Replay \
    "{\"case_id\":\"$GATE\",\"expected_digest\":null,\"inputs_digest\":\"$INPUTS\"${KNOWN:+,$KNOWN}}" "$@"
}
step pins 0 - --input "stage=$STAGE" --input "manifest=$MANIFEST" --stdout-file "$OUT/pins.out" \
  --stderr-file "$OUT/pins.err" -- python3 -I "$FIXTURES/derive_stages.py" check "$GATE"
mkdir "$OUT/cases"
[[ -z "${BATTERY_CASES_AS:-}" ]] || chown "$BATTERY_CASES_AS" "$OUT/cases"
log_cases "" "$LOG" "$ROSTER" "$RUN_ID" "$OUT/cases"
finish() { # WHAT: check the whole log, and say what it shows
  "$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
    >"$OUT/check.out" || stop "the log does not check: $(cat "$OUT/check.out")"
  echo "$GATE: $1; log $LOG"
}
if [[ "$MODE" == log ]]; then
  finish "$(grep -c '' "$OUT/steps") cases answered as registered at commit $COMMIT, without bundle or verdict"
  exit 0
fi
own_options=()
while read -r input; do own_options+=(--input "$input"); done <"$OUT/inputs"
for detail in ${BATTERY_STEP_DETAILS:-}; do own_options+=(--detail-from-stdout "$detail"); done
for own in ${OWN_STEPS//,/ }; do
  KNOWN="" step "$own" 0 - ${own_options[@]+"${own_options[@]}"} --stdout-file "$OUT/$own.out" \
    --stderr-file "$OUT/$own.err" -- "$@" "$own"
done
[[ -z "$ORACLE" ]] || step oracle 0 - --stdout-file "$OUT/oracle.out" --stderr-file "$OUT/oracle.err" -- \
  python3 -I "$FIXTURES/derive_stages.py" oracle "$GATE"
more=()
for change in $(cut -f1 "$OUT/altered"); do more+=(--output "$change=$OUT/producer/$change-bundle.json"); done
step bundle 0 - --stdout-file "$OUT/bundle.out" --stderr-file "$OUT/bundle.err" \
  --output "bundle=$OUT/producer/bundle.json" --output "omit=$OUT/producer/omit-bundle.json" \
  --output "reorder=$OUT/producer/reorder-bundle.json" --output "duplicate=$OUT/producer/duplicate-bundle.json" \
  --output "alter=$OUT/producer/alter-bundle.json" --output "trust-root=$OUT/verifier/trust.json" \
  ${more[@]+"${more[@]}"} -- bash tests/e2e/lib/battery.sh bundle "$GATE" "$CASE_PROGRAM"

AS_VERIFIER=()
[[ -z "$VERIFIER" ]] || AS_VERIFIER=(sudo -n -u "$VERIFIER" --)
judge() { # BUNDLE [OPTION...]: the verifier's command, one word per line
  local bundle="$1"
  shift
  printf '%s\n' ${AS_VERIFIER[@]+"${AS_VERIFIER[@]}"} env -i "$VERIFY" bundle --trust "$OUT/verifier/trust.json" \
    --source-tree "$TREE" "$@" --json "$OUT/producer/$bundle"
}
RECEIPT="$OUT/verifier/stage-receipt.json"
COMMAND=()
while IFS= read -r word; do COMMAND+=("$word"); done < <(judge bundle.json --stage-receipt "$RECEIPT")
step verify 0 - --input "bundle=$OUT/producer/bundle.json" --output "stage-receipt=$RECEIPT" \
  --stdout-file "$OUT/verify.out" --stderr-file "$OUT/verify.err" \
  --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun \
  --detail-from-stdout disposition=/data/verdict -- "${COMMAND[@]}"
for change in omit reorder duplicate alter $(cut -f1 "$OUT/altered"); do
  case "$change" in
    omit) defect="step coverage failure (OmittedStep)" ;;
    reorder) defect="step coverage failure (ReorderedStep)" ;;
    duplicate) defect="step coverage failure (DuplicateStep)" ;;
    alter) defect="rerun output \`$LAST_CASE\` mismatch" ;;
    *) defect="$(awk -F '\t' -v change="$change" '$1 == change {print $4}' "$OUT/altered")" ;;
  esac
  COMMAND=()
  while IFS= read -r word; do COMMAND+=("$word"); done < <(judge "$change-bundle.json")
  step "verify-mutated-$change" 8 FQUARRY-REF-233 --input "bundle=$OUT/producer/$change-bundle.json" \
    --stdout-file "$OUT/$change.out" --stderr-file "$OUT/$change.err" \
    --detail-from-stdout disposition=/data/verdict -- "${COMMAND[@]}"
  grep -qF "$defect" "$OUT/$change.out" ||
    stop "the $change bundle was refused for another reason: $(cat "$OUT/$change.out")"
done

custody="one OS user, self-check only"
[[ -z "$PRODUCER" || -z "$VERIFIER" ]] || custody="$PRODUCER and $VERIFIER"
refused="$((4 + ${#more[@]} / 2))"
finish "verdict Pass at commit $COMMIT ($custody); the $refused altered bundles were refused"
