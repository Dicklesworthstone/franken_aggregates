#!/usr/bin/env bash
# BD-005 standalone logged e2e smoke script (ADR-VERIFY-05, plan §40.3, §47).
#
# Writes one JSONL record per step with its own standalone writer (BD-005 precedes the BD-017
# library and the BD-013 verifier). Every step EXECUTES a command and records what it observed:
# exit code, the refusal code the command printed, the observed amounts, and BLAKE3 digests of
# stdout and of the fixture. Expectations come from crates/fquarry-core/tests/fixtures/
# bd005_smoke.json, derived with python3 -I fractions before the implementation runs
# (ADR-VERIFY-04), and sit in `detail.expected`.
#
# Steps (preregistered order, BD-005 AC7):
#   1 kat-agg-04-exact       22000/1653 USD/st x -940 st -> -1251059 minor units, residual 527/165300
#   2 kat-agg-04-literal     13.309 USD/st x -940 st     -> -1251046 minor units, residual 0
#   3 exact-ratio-boundaries i128::MIN, 1/u128::MAX, 0/den, -6/4: reduced value, wire bytes, round trip
#   4 zero-denominator       rate 1/0                     -> FQUARRY-REF-104, exit 3
#   5 overflow               i128::MAX x 2                -> FQUARRY-REF-104, exit 3
#   6 mixed-currency         USD+CAD, two FA units, two price periods -> FQUARRY-REF-104, exit 3
#   7 property-suite         `cargo test --locked -p fquarry-core --lib --test kat_agg_04_independent`
#
# Run at an exact commit (the example must be built first; step 7 needs cargo):
#   rch exec --clean-overlay --base <sha> --no-overlay -- env CARGO_TARGET_DIR=<dir> \
#     cargo run -p xtask -- e2e-log script --package fquarry-core --example exact_settlement -- tests/e2e/bd-005.sh
# The log (steps.jsonl) and summary.json stay under $BD005_OUT_DIR (default under $TMPDIR).
# Exit 0 only when all 7 steps pass; 8 otherwise; 5 when the example binary is missing.
# A producer run earns PassSelfVerified at most; BD-068 checks the log at M0 receipt collection.

set -uo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

FIXTURE="crates/fquarry-core/tests/fixtures/bd005_smoke.json"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
CASE_BIN="${BD005_CASE_BIN:-$TARGET_DIR/debug/examples/exact_settlement}"
CARGO_CMD="${CARGO:-cargo}"
RUN_ID="${BD005_RUN_ID:-bd-005-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
OUT_DIR="${BD005_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd005_e2e_$$}"
LOG="$OUT_DIR/steps.jsonl"
SUMMARY="$OUT_DIR/summary.json"

if [[ ! -x "$CASE_BIN" ]]; then
  echo "bd-005.sh: missing executable $CASE_BIN (build it: cargo build -p fquarry-core --example exact_settlement)" >&2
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
FAILED_STEPS=()

# fixture_argv SECTION -> the section's argv, one per line.
fixture_argv() {
  python3 -I -c 'import json, sys; [print(a) for a in json.load(open(sys.argv[1]))[sys.argv[2]]["argv"]]' \
    "$FIXTURE" "$1"
}

# append_record STEP COMMAND ARGV_JSON EXIT DURATION_MS STDOUT_FILE SECTION KIND
#   KIND: settle (compare amounts), refuse (compare refusal), boundary, suite
append_record() {
  local out_digest argv_digest
  out_digest="$(b3_file "$6")"
  argv_digest="$(printf '%s' "$3" | "${B3SUM[@]}" --no-names)"
  python3 -I - "$LOG" "$RUN_ID" "$FIXTURE" "$INPUTS_DIGEST" "$1" "$2" "$3" "$argv_digest" "$4" "$5" \
    "$6" "$out_digest" "$7" "$8" <<'PY'
import json, re, sys
(log, run_id, fixture, inputs_digest, step, command, argv_json, argv_digest, exit_s, dur_s,
 out_path, out_digest, section, kind) = sys.argv[1:]
seq = sum(1 for line in open(log, encoding="utf-8") if line.strip()) + 1
exit_code = int(exit_s)
text = open(out_path, encoding="utf-8", errors="replace").read()
fx = json.load(open(fixture, encoding="utf-8"))
expected = fx.get(section) if section else None
payload = {}
lines = text.strip().splitlines()
if kind != "suite" and lines:
    try:
        payload = json.loads(lines[-1])
    except json.JSONDecodeError:
        payload = {}
if not isinstance(payload, dict):
    payload = {}
errors = []
refusal = payload.get("refusal_code")
observed = None
if kind == "settle":
    observed = {k: payload.get(k) for k in ("posted_minor_units", "exact_usd", "residual_usd")}
    if exit_code != 0:
        errors.append(f"exit {exit_code}, expected 0")
    for key, value in observed.items():
        if value != expected[key]:
            errors.append(f"{key}: {value!r}, expected {expected[key]!r}")
    if payload.get("book_status") != "NotBookedInFA" or refusal is not None:
        errors.append("a computed amount must stay NotBookedInFA with no refusal")
elif kind == "refuse":
    observed = {"refusal_code": refusal, "exit_code": exit_code, "cases": payload.get("cases")}
    if exit_code != expected["exit"]:
        errors.append(f"exit {exit_code}, expected {expected['exit']}")
    if refusal != expected["refusal"]:
        errors.append(f"refusal {refusal!r}, expected {expected['refusal']!r}")
    if "posted_minor_units" in payload:
        errors.append("a refusal also returned a posted amount")
    for case in expected.get("cases", []):
        if (payload.get("cases") or {}).get(case, {}).get("money_refusal") != expected["refusal"]:
            errors.append(f"sub-case {case} did not refuse {expected['refusal']}")
elif kind == "boundary":
    cases = payload.get("cases") or []
    observed = {c.get("name"): c.get("observed_jcs") for c in cases}
    want = [c["name"] for c in expected["cases"]]
    if exit_code != 0 or payload.get("all_match") is not True:
        errors.append(f"exit {exit_code}, all_match {payload.get('all_match')!r}")
    if [c.get("name") for c in cases] != want:
        errors.append("boundary case list differs from the fixture")
    for case, fixture_case in zip(cases, expected["cases"]):
        if case.get("observed_jcs") != fixture_case["expected_jcs"] or not case.get("wire_round_trip"):
            errors.append(f"{fixture_case['name']}: {case.get('observed_jcs')!r}")
elif kind == "suite":
    results = re.findall(r"test result: (\w+)\. (\d+) passed; (\d+) failed", text)
    passed_n = sum(int(p) for _, p, _ in results)
    failed_n = sum(int(f) for _, _, f in results)
    observed = {"result_lines": len(results), "passed": passed_n, "failed": failed_n}
    if exit_code != 0 or len(results) < 2 or passed_n == 0 or failed_n or any(s != "ok" for s, _, _ in results):
        errors.append(f"suite exit {exit_code}, {observed}")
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
        "expected": expected,
        "observed": observed,
        "errors": errors,
        "passed": not errors,
    },
}
with open(log, "a", encoding="utf-8") as fh:
    fh.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")
print("PASS" if not errors else "FAIL: " + "; ".join(errors))
PY
}

# run_case STEP SECTION KIND ARG... -> runs the example once and records it.
run_case() {
  local step="$1" section="$2" kind="$3"
  shift 3
  local out="$OUT_DIR/$step.stdout" t0 t1 rc verdict argv_json
  argv_json="$(python3 -I -c 'import json, sys; print(json.dumps(["exact_settlement", *sys.argv[1:]], separators=(",", ":")))' "$@")"
  t0="$(now_ms)"
  "$CASE_BIN" "$@" >"$out" 2>"$OUT_DIR/$step.stderr"
  rc=$?
  t1="$(now_ms)"
  verdict="$(append_record "$step" "exact_settlement $*" "$argv_json" "$rc" "$((t1 - t0))" "$out" "$section" "$kind")"
  echo "bd-005 step $step: exit $rc -> $verdict"
  [[ "$verdict" == "PASS" ]] || FAILED_STEPS+=("$step")
}

# `read -a` rather than mapfile so bash 3.2 (macOS) runs the script too.
IFS=$'\n' read -r -d '' -a EXACT_ARGV < <(fixture_argv kat_agg_04_exact)
IFS=$'\n' read -r -d '' -a LITERAL_ARGV < <(fixture_argv kat_agg_04_literal)
IFS=$'\n' read -r -d '' -a ZERO_ARGV < <(fixture_argv zero_denominator)
IFS=$'\n' read -r -d '' -a OVERFLOW_ARGV < <(fixture_argv overflow)

run_case kat-agg-04-exact kat_agg_04_exact settle "${EXACT_ARGV[@]}"
run_case kat-agg-04-literal kat_agg_04_literal settle "${LITERAL_ARGV[@]}"
run_case exact-ratio-boundaries exact_ratio_boundaries boundary boundary "$FIXTURE"
run_case zero-denominator zero_denominator refuse "${ZERO_ARGV[@]}"
run_case overflow overflow refuse "${OVERFLOW_ARGV[@]}"
run_case mixed-currency mixed_currency refuse mixed-currency

# Step 7: the property suite (lib money proptests plus the independent RefBigRat suites in
# tests/kat_agg_04_independent.rs). Zero-run green is refused by the record's suite check.
PROP_OUT="$OUT_DIR/property-suite.stdout"
t0="$(now_ms)"
"$CARGO_CMD" test --locked -p fquarry-core --lib --test kat_agg_04_independent >"$PROP_OUT" 2>&1
prop_rc=$?
t1="$(now_ms)"
verdict="$(append_record property-suite \
  "cargo test --locked -p fquarry-core --lib --test kat_agg_04_independent" \
  "[\"cargo\",\"test\",\"--locked\",\"-p\",\"fquarry-core\",\"--lib\",\"--test\",\"kat_agg_04_independent\"]" \
  "$prop_rc" "$((t1 - t0))" "$PROP_OUT" "" suite)"
echo "bd-005 step property-suite: exit $prop_rc -> $verdict"
grep -E '^test result:' "$PROP_OUT" | sed 's/^/  /'
[[ "$verdict" == "PASS" ]] || FAILED_STEPS+=(property-suite)

python3 -I - "$LOG" "$SUMMARY" "$RUN_ID" ${FAILED_STEPS[@]+"${FAILED_STEPS[@]}"} <<'PY'
import json, sys
log, summary, run_id, *failed = sys.argv[1:]
expected = ["kat-agg-04-exact", "kat-agg-04-literal", "exact-ratio-boundaries", "zero-denominator",
            "overflow", "mixed-currency", "property-suite"]
records = [json.loads(l) for l in open(log, encoding="utf-8")]
order_ok = [r["step"] for r in records] == expected and [r["seq"] for r in records] == list(range(1, 8))
json.dump({
    "run_id": run_id,
    "bead": "BD-005",
    "verdict_class": "PassSelfVerified" if (order_ok and not failed) else "Fail",
    "steps_logged": len(records),
    "steps_passed": sum(1 for r in records if r["detail"]["passed"]),
    "preregistered_order": order_ok,
    "failed_steps": failed,
}, open(summary, "w"), sort_keys=True, indent=2)
PY
echo "bd-005 log: $LOG ($(wc -c <"$LOG" | tr -d ' ') bytes, blake3 $(b3_file "$LOG"))"
cat "$SUMMARY"
echo
cat "$LOG"
if ((${#FAILED_STEPS[@]} > 0)); then
  echo "bd-005: FAIL (${FAILED_STEPS[*]})" >&2
  exit 8
fi
echo "bd-005: all 7 steps passed (PassSelfVerified)"
