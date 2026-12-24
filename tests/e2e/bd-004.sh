#!/usr/bin/env bash
# BD-004 GATE-CORE-01 standalone logged e2e smoke script (ADR-VERIFY-05, plan §40.3, §47).
#
# Writes one JSONL record per step with its own standalone writer (BD-004 precedes the BD-017
# library and the BD-013 verifier). Every step EXECUTES a command and records what it observed:
# the exit code, the refusal code the command printed, a BLAKE3 digest of its stdout, and on
# steps 6-10 the EvidenceCutIds the implementation selected. Nothing in a record is copied from
# this script's own arguments except the expectations, which sit in `detail.expected_*`.
#
# Steps (preregistered order; expectations from crates/fquarry-core/tests/fixtures/gate_core_01.json,
# written by hand before the implementation runs, ADR-VERIFY-04):
#    1 moisture                 25 st at 4 % wet-basis water = 24 st dry + 1 st water, exit 0
#    2 metric                   24 st = 136077711/6250000 t exactly, exit 0
#    3 asp                      C111: ASP $17 -> $22/st, matched change -$1/st, contribution -$280000, exit 0
#    4 moisture-missing-basis   FQUARRY-REF-102, exit 3
#    5 asp-missing-basis        FQUARRY-REF-102, exit 3
#    6 cut-dst-first            fall-back first fold maps to the hand-derived UTC instant, exit 0
#    7 cut-dst-second           second fold, exit 0
#    8 cut-late-recovery        prospective excluded, retrospective included, exit 0
#    9 cut-superseded-approval  predecessor stays queryable at valid time 49, exit 0
#   10 cut-replay               steps 6-9 rerun; every selected cut id must equal the first replay
#   11 property-suite           `cargo test --locked -p fquarry-core --lib --test units --test asp_cohort`
#
# Record fields (§40.3): run_id, seq, step, world, command, argv_digest (BLAKE3 of the compact JSON
# argv array), exit_code, refusal_code, duration_ms, output_digests, plus detail.inputs_digest
# (BLAKE3 of the fixture), detail.expected_digest (BLAKE3 of the step's compact sorted-key fixture
# section), detail.selected_cut_ids, detail.expected_exit/expected_refusal and detail.passed.
#
# Run at an exact commit (the example must be built first; the property suite needs cargo):
#   rch exec --clean-overlay --base <sha> --no-overlay -- env CARGO_TARGET_DIR=<dir> \
#     cargo run -p xtask -- e2e-log script --package fquarry-core --example gate_core_01_case -- tests/e2e/bd-004.sh
# The log (steps.jsonl) and summary.json are kept under $BD004_OUT_DIR (default under $TMPDIR).
# Exit 0 only when all 11 steps pass; 8 otherwise; 5 when the example binary is missing.
# A producer run earns PassSelfVerified at most; BD-068 checks the log at M0 receipt collection.
#
# `bd-004.sh stage` is the run that earns the receipt of GATE-CORE-01, with BD-005's money check in it. The commands and
# their answers are in known_answers/gate-core-01/. tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and
# describes the variables that choose the programs, the commit and the OS users.

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-004-$(date -u +%Y%m%dT%H%M%SZ)}"
    BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
    BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "gate-core-01-case=$BIN_DIR/examples/gate_core_01_case" \
      "exact-settlement=$BIN_DIR/examples/exact_settlement")" || exit 5
    export BATTERY_PINS
    exec bash tests/e2e/lib/battery.sh run gate-core-01 program_case
    ;;
  *) echo "usage: bd-004.sh [stage]" >&2; exit 2 ;;
esac

FIXTURE="crates/fquarry-core/tests/fixtures/gate_core_01.json"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
CASE_BIN="${BD004_CASE_BIN:-$TARGET_DIR/debug/examples/gate_core_01_case}"
CARGO_CMD="${CARGO:-cargo}"
RUN_ID="${BD004_RUN_ID:-bd-004-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
OUT_DIR="${BD004_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd004_e2e_$$}"
LOG="$OUT_DIR/steps.jsonl"
SUMMARY="$OUT_DIR/summary.json"

if [[ ! -x "$CASE_BIN" ]]; then
  echo "bd-004.sh: missing executable $CASE_BIN (build it: cargo build -p fquarry-core --example gate_core_01_case)" >&2
  exit 5
fi
mkdir -p "$OUT_DIR" || exit 5
: >"$LOG"

if command -v b3sum >/dev/null 2>&1; then
  B3SUM=(b3sum)
else
  B3SUM=(python3 -I "$REPO_ROOT/tests/e2e/lib/b3sum.py")
fi
b3_file() { "${B3SUM[@]}" --no-names "$1"; }
now_ms() { python3 -I -c 'import time; print(time.time_ns() // 1_000_000)'; }

INPUTS_DIGEST="$(b3_file "$FIXTURE")"
SEQ=0
FAILED_STEPS=()

# append_record STEP COMMAND ARGV_JSON EXIT DURATION_MS STDOUT_FILE EXPECT_EXIT EXPECT_REFUSAL
#               SECTION EXTRA_PASS(true|false) CUT_IDS_JSON|""
append_record() {
  local section_digest
  section_digest="$(python3 -I -c '
import json, sys
fx = json.load(open(sys.argv[1]))
node = fx
for part in sys.argv[2].split("."):
    node = node.get(part, {}) if part else node
sys.stdout.write(json.dumps(node, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
' "$FIXTURE" "$9" | "${B3SUM[@]}" --no-names)"
  local out_digest
  out_digest="$(b3_file "$6")"
  local argv_digest
  argv_digest="$(printf '%s' "$3" | "${B3SUM[@]}" --no-names)"
  python3 -I - "$LOG" "$RUN_ID" "$1" "$2" "$3" "$argv_digest" "$4" "$5" "$6" "$out_digest" \
    "$7" "$8" "$INPUTS_DIGEST" "$section_digest" "${10}" "${11}" <<'PY'
import json, sys
(log, run_id, step, command, argv_json, argv_digest, exit_s, dur_s, out_path, out_digest,
 expect_exit, expect_refusal, inputs_digest, expected_digest, extra_pass, cut_ids_json) = sys.argv[1:]
# seq comes from the log itself (this helper runs in a subshell, so no shell counter survives).
seq = sum(1 for line in open(log, encoding="utf-8") if line.strip()) + 1
exit_code = int(exit_s)
stdout = open(out_path, encoding="utf-8", errors="replace").read().strip().splitlines()
payload = {}
if stdout:
    try:
        payload = json.loads(stdout[-1])
    except json.JSONDecodeError:
        payload = {}
refusal = payload.get("refusal") if isinstance(payload, dict) else None
if cut_ids_json:
    # A replay step passes its ids explicitly; its stdout holds several cases, so no single
    # `observed` block describes it (each replayed case is checked by its own exit code).
    cut_ids = json.loads(cut_ids_json)
    payload = {}
else:
    cut_ids = payload.get("selected_cut_ids", []) if isinstance(payload, dict) else []
expected_refusal = expect_refusal or None
passed = (
    exit_code == int(expect_exit)
    and refusal == expected_refusal
    and extra_pass == "true"
    and (expected_refusal is not None or payload.get("matches_fixture", True) is True)
)
record = {
    "run_id": run_id,
    "seq": seq,
    "step": step,
    "world": "Sim",
    "command": command,
    "argv_digest": argv_digest,
    "exit_code": exit_code,
    "refusal_code": refusal,
    "duration_ms": max(int(dur_s), 0),
    "output_digests": {"stdout": out_digest},
    "detail": {
        "inputs_digest": inputs_digest,
        "expected_digest": expected_digest,
        "expected_exit": int(expect_exit),
        "expected_refusal": expected_refusal,
        "selected_cut_ids": cut_ids,
        "observed": payload.get("observed") if isinstance(payload, dict) else None,
        "mismatches": payload.get("mismatches") if isinstance(payload, dict) else None,
        "passed": passed,
    },
}
with open(log, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")
print("PASS" if passed else "FAIL")
PY
}

# run_case STEP EXPECT_EXIT EXPECT_REFUSAL SECTION -> runs the example once, records it.
run_case() {
  local step="$1" expect_exit="$2" expect_refusal="$3" section="$4"
  local out="$OUT_DIR/$step.stdout" err="$OUT_DIR/$step.stderr"
  local argv_json="[\"gate_core_01_case\",\"$FIXTURE\",\"$step\"]"
  local t0 t1 rc verdict
  t0="$(now_ms)"
  "$CASE_BIN" "$FIXTURE" "$step" >"$out" 2>"$err"
  rc=$?
  t1="$(now_ms)"
  verdict="$(append_record "$step" "gate_core_01_case $FIXTURE $step" "$argv_json" "$rc" \
    "$((t1 - t0))" "$out" "$expect_exit" "$expect_refusal" "$section" true "")"
  SEQ=$((SEQ + 1))
  echo "bd-004 step $SEQ $step: exit $rc -> $verdict"
  [[ "$verdict" == "PASS" ]] || FAILED_STEPS+=("$step")
}

run_case moisture 0 "" moisture
run_case metric 0 "" metric
run_case asp 0 "" asp
run_case moisture-missing-basis 3 FQUARRY-REF-102 missing_basis.moisture
run_case asp-missing-basis 3 FQUARRY-REF-102 missing_basis.asp
CUT_STEPS=(cut-dst-first cut-dst-second cut-late-recovery cut-superseded-approval)
for step in "${CUT_STEPS[@]}"; do
  run_case "$step" 0 "" time_cuts
done

# Step 10: rerun the four cut cases; every selected id must equal the first replay's.
REPLAY_OUT="$OUT_DIR/cut-replay.stdout"
: >"$REPLAY_OUT"
t0="$(now_ms)"
replay_rc=0
for step in "${CUT_STEPS[@]}"; do
  "$CASE_BIN" "$FIXTURE" "$step" >>"$REPLAY_OUT" 2>>"$OUT_DIR/cut-replay.stderr"
  rc=$?
  ((rc > replay_rc)) && replay_rc=$rc
done
t1="$(now_ms)"
COMPARE="$(python3 -I - "$LOG" "$REPLAY_OUT" "${CUT_STEPS[@]}" <<'PY'
import json, sys
log, replay_path, *steps = sys.argv[1:]
first = {}
for line in open(log, encoding="utf-8"):
    rec = json.loads(line)
    if rec["step"] in steps:
        first[rec["step"]] = rec["detail"]["selected_cut_ids"]
second = {}
for line in open(replay_path, encoding="utf-8"):
    line = line.strip()
    if line:
        rec = json.loads(line)
        second[rec["step"]] = rec.get("selected_cut_ids", [])
ids = [i for s in steps for i in second.get(s, [])]
same = all(first.get(s) and first.get(s) == second.get(s) for s in steps)
print(("true" if same else "false") + "|" + json.dumps(ids, separators=(",", ":")))
PY
)"
REPLAY_SAME="${COMPARE%%|*}"
REPLAY_IDS="${COMPARE#*|}"
REPLAY_CMD=""
for step in "${CUT_STEPS[@]}"; do
  REPLAY_CMD+="${REPLAY_CMD:+ && }gate_core_01_case $FIXTURE $step"
done
verdict="$(append_record cut-replay "$REPLAY_CMD" \
  "[\"replay\",\"cut-dst-first\",\"cut-dst-second\",\"cut-late-recovery\",\"cut-superseded-approval\"]" \
  "$replay_rc" "$((t1 - t0))" "$REPLAY_OUT" 0 "" time_cuts "$REPLAY_SAME" "$REPLAY_IDS")"
SEQ=$((SEQ + 1))
echo "bd-004 step $SEQ cut-replay: exit $replay_rc, ids identical=$REPLAY_SAME -> $verdict"
[[ "$verdict" == "PASS" ]] || FAILED_STEPS+=(cut-replay)

# Step 11: the property suite (proptest generators in tests/units.rs, tests/asp_cohort.rs and
# the time/kernelctl lib tests). Zero-run green is refused: at least one test must pass.
PROP_OUT="$OUT_DIR/property-suite.stdout"
t0="$(now_ms)"
"$CARGO_CMD" test --locked -p fquarry-core --lib --test units --test asp_cohort >"$PROP_OUT" 2>&1
prop_rc=$?
t1="$(now_ms)"
PROP_OK="$(python3 -I - "$PROP_OUT" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
results = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed", text)
passed = sum(int(p) for _, p, _ in results)
failed = sum(int(f) for _, _, f in results)
ok = len(results) >= 3 and passed > 0 and failed == 0 and all(s == "ok" for s, _, _ in results)
print("true" if ok else "false")
PY
)"
verdict="$(append_record property-suite \
  "cargo test --locked -p fquarry-core --lib --test units --test asp_cohort" \
  "[\"cargo\",\"test\",\"--locked\",\"-p\",\"fquarry-core\",\"--lib\",\"--test\",\"units\",\"--test\",\"asp_cohort\"]" \
  "$prop_rc" "$((t1 - t0))" "$PROP_OUT" 0 "" "" "$PROP_OK" "")"
SEQ=$((SEQ + 1))
echo "bd-004 step $SEQ property-suite: exit $prop_rc, $(grep -c 'test result: ok' "$PROP_OUT") ok result lines -> $verdict"
grep -E '^test result:' "$PROP_OUT" | sed 's/^/  /'
[[ "$verdict" == "PASS" ]] || FAILED_STEPS+=(property-suite)

python3 -I - "$LOG" "$SUMMARY" "$RUN_ID" ${FAILED_STEPS[@]+"${FAILED_STEPS[@]}"} <<'PY'
import json, sys
log, summary, run_id, *failed = sys.argv[1:]
expected = [s["step"] for s in json.load(open("crates/fquarry-core/tests/fixtures/bd004_roster.json"))["steps"]]
records = [json.loads(l) for l in open(log, encoding="utf-8")]
steps = [r["step"] for r in records]
order_ok = steps == expected and [r["seq"] for r in records] == list(range(1, len(expected) + 1))
json.dump({
    "run_id": run_id,
    "bead": "BD-004",
    "gate": "GATE-CORE-01",
    "verdict_class": "PassSelfVerified" if (order_ok and not failed) else "Fail",
    "steps_logged": len(records),
    "steps_passed": sum(1 for r in records if r["detail"]["passed"]),
    "preregistered_order": order_ok,
    "failed_steps": failed,
}, open(summary, "w"), sort_keys=True, indent=2)
PY
echo "bd-004 log: $LOG ($(wc -c <"$LOG" | tr -d ' ') bytes, blake3 $(b3_file "$LOG"))"
cat "$SUMMARY"
echo
if ((${#FAILED_STEPS[@]} > 0)); then
  echo "bd-004: FAIL (${FAILED_STEPS[*]})" >&2
  exit 8
fi
echo "bd-004: all 11 steps passed (PassSelfVerified)"
