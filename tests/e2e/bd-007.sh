#!/usr/bin/env bash
# BD-007: the refusal registry generates `fquarry-core::refusal` byte for byte, every registered code goes through the
# reference wire decoder with the exit that the plan gives it, and each planted defect is refused (plan §12, §34.4
# and Appendix I). Every step is run and recorded by `xtask e2e-log run`; a passing run is the producer's own check.
#
# The codes and their exits come from the table in Appendix I.3 of the plan, not from the registry. The roster holds one
# step for each of them, so a code that is missing or new on either side stops the run.
#
# Run it on a worker; three steps are Cargo tests:
#   rch exec --clean-overlay --base <sha> --no-overlay -- cargo run --locked -p xtask --bin xtask -- \
#     e2e-log script -- tests/e2e/bd-007.sh
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
XTASK="${BD007_XTASK_BIN:-${CARGO_TARGET_DIR:-target}/debug/xtask}"
ROSTER=crates/xtask/tests/fixtures/bd007_roster.json
RUN_ID="${BD007_RUN_ID:-bd-007-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD007_OUT_DIR:-${TMPDIR:-/tmp}/$RUN_ID}"
[[ -x "$XTASK" ]] || { echo "missing executable $XTASK (see the head of this script)" >&2; exit 5; }
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/steps.jsonl"
PLAN=COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md
REGISTRY=registries/refusals.toml
GENERATED=crates/fquarry-core/src/refusal/generated.rs

# step NAME EXPECTED_EXIT REFUSAL|- [logger options...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" expected="$2" refusal=() status
  [[ "$3" == "-" ]] || refusal=(--expect-refusal "$3")
  shift 3
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$expected" --stdout-file "$OUT/$name.out" --stderr-file "$OUT/$name.err" \
    --input "registry=$REGISTRY" "${refusal[@]}" "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.out" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
REPORT=(--detail-from-stdout inputs_digest=/registry_canonical_digest)
for name in regen-first regen-second; do
  step "$name" 0 - "${REPORT[@]}" --output "generated=$OUT/$name.rs" \
    -- "$XTASK" gen-refusals --root . --registry "$REGISTRY" --out "$OUT/$name.rs" --json
done
step regen-parity 0 - "${REPORT[@]}" --output "generated=$GENERATED" \
  -- "$XTASK" gen-refusals --root . --registry "$REGISTRY" --out "$GENERATED" --check --json
step registry-check 0 - "${REPORT[@]}" -- "$XTASK" registry-check --root . --registry "$REGISTRY" --json
REGISTRY_DIGEST="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["registry_canonical_digest"])' \
  "$OUT/registry-check.out")"
DIGEST=(--detail-json "{\"inputs_digest\":\"$REGISTRY_DIGEST\"}")
TEST=("${CARGO:-cargo}" test --locked -j 1)
step app-i3-golden 0 - "${DIGEST[@]}" --input "plan=$PLAN" \
  -- "${TEST[@]}" -p xtask --test refusals_registry_unit -- --exact \
  golden_app_i3_parity_and_exit_histogram_re_derived_from_plan

python3 -I - "$PLAN" >"$OUT/codes.txt" <<'PY' || exit 5
import re, sys
catalogue = open(sys.argv[1], encoding="utf-8").read().split("\n### I.3 Catalogue\n")[1].split("\n## ")[0]
for code, statement in re.findall(r"(?m)^\| FQUARRY-REF-(\d+) \| (.*?) \|", catalogue):
    exits = set(re.findall(r"\b[Ee]xit (\d)\b", statement))
    if len(exits) != 1:
        sys.exit(f"FQUARRY-REF-{code}: no single exit in Appendix I.3")
    print(code, *exits)
PY
while read -r -u 3 number plan_exit; do
  step "code-fixture-$number" 0 - "${REPORT[@]}" --detail-from-stdout code_under_test \
    --detail-from-stdout observed_exit --detail-json "{\"expected_exit\":$plan_exit}" \
    -- "$XTASK" registry-check --root . --verify-fixture "FQUARRY-REF-$number" --json
done 3<"$OUT/codes.txt"

# control STEP NAME CODE: one planted defect in the row of CODE
control() {
  step "$1" 8 FQUARRY-REF-534 --detail-from-stdout observed_exit=/exit_code \
    --detail-json "{\"code_under_test\":\"$3\",\"expected_exit\":8,\"inputs_digest\":\"$REGISTRY_DIGEST\"}" \
    -- "$XTASK" registry-check --root . --registry "$REGISTRY" --control "$2" --json
}
control neg-control-nc1-exit-1 NC1 FQUARRY-REF-101
control neg-control-nc2-duplicate-code NC2 FQUARRY-REF-101
control neg-control-nc3-outside-block NC3 FQUARRY-REF-101
control neg-control-nc4-exit9-non-read NC4 FQUARRY-REF-310
control neg-control-nc5-free-text-argv NC5 FQUARRY-REF-101
step neg-control-wire-exit-mismatch 8 FQUARRY-REF-491 "${REPORT[@]}" --detail-from-stdout code_under_test \
  --detail-from-stdout expected_exit --detail-from-stdout observed_exit \
  -- "$XTASK" registry-check --root . --verify-wire-exit-mismatch --json
step registry-loader 0 - "${DIGEST[@]}" -- "${TEST[@]}" -p fquarry-core --test registry_unit
step constant-binding 0 - "${DIGEST[@]}" -- "${TEST[@]}" -p fquarry-core --test refusal_binding
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What the outputs must say, written by hand from the bead and from Appendix I.
python3 -I - "$OUT" <<'PY' || exit 8
import json, re, sys
from pathlib import Path

out = Path(sys.argv[1])
records = {r["step"]: r for r in map(json.loads, (out / "steps.jsonl").read_text().splitlines())}
errors = []


def require(holds, text):
    if not holds:
        errors.append(text)


def report(step):
    return json.loads((out / f"{step}.out").read_text())


sources = {records[f"regen-{name}"]["output_digests"]["generated"] for name in ("first", "second", "parity")}
require(len(sources) == 1, "two generations or the committed file differ")
digests = {r["detail"]["inputs_digest"] for r in records.values()}
require(len(digests) == 1, "the steps saw different registries")

plan = dict(line.split() for line in (out / "codes.txt").read_text().splitlines())
exits = {n: list(plan.values()).count(n) for n in sorted(set(plan.values()))}
require(exits == {"2": 2, "3": 35, "4": 39, "5": 4, "6": 15, "7": 21, "8": 24, "9": 3}, f"exits in the plan: {exits}")
require(report("registry-check")["exit_histogram"] == exits, "the registry counts other exits than the plan")
for number, plan_exit in plan.items():
    code, found = f"FQUARRY-REF-{number}", report(f"code-fixture-{number}")
    require(found["code_under_test"] == code and str(found["observed_exit"]) == plan_exit, f"{code}: not {plan_exit}")
    require(found["docs"] == f"fquarry robot-docs refusal {code}", f"{code}: docs {found['docs']}")

planted = {
    "nc1-exit-1": ("forbidden_exit_code", "101"),
    "nc2-duplicate-code": ("duplicate_code", "101"),
    "nc3-outside-block": ("code_outside_block", "101"),
    "nc4-exit9-non-read": ("invalid_exit9_remedy", "310"),
    "nc5-free-text-argv": ("free_text_remedy_interpolation", "101"),
}
for name, (kind, number) in planted.items():
    found = {(v["kind"], v.get("code")) for v in report(f"neg-control-{name}")["violations"]}
    require((kind, f"FQUARRY-REF-{number}") in found, f"{name}: refused for {sorted(map(str, found))}")

# A test program that runs no test also ends with 0.
for step, names in {
    "app-i3-golden": ["golden_app_i3_parity_and_exit_histogram_re_derived_from_plan"],
    "registry-loader": ["loads_versioned_registry_stably_and_detects_single_byte_row_change",
                        "whitespace_and_comment_only_edits_are_digest_neutral_per_contract",
                        "negative_control_unknown_field_top_level_and_nested_refused",
                        "negative_control_duplicate_key_refused", "negative_control_table_defined_twice_refused",
                        "negative_control_missing_schema_version_refused",
                        "negative_control_unsupported_schema_version_refused_even_with_v2_fields",
                        "live_registries_refusals_toml_loads_strictly_with_stable_digest"],
    "constant-binding": ["fquarry_wire_491_constant_and_error_match_generated_registry_row",
                         "bd004_bd005_bd006_and_bd019_01_core_emitters_match_generated_registry_rows",
                         "bd002_and_bd008_sibling_crate_codes_are_registered_with_exact_exits",
                         "every_other_core_error_type_emits_its_registered_exit",
                         "no_hand_written_refusal_code_is_left_in_fquarry_core",
                         "negative_control_planted_wrong_exit_or_remedy_fails_binding_check"],
}.items():
    passed = re.findall(r"(?m)^test (\S+) \.\.\. ok$", (out / f"{step}.out").read_text())
    require(set(names) <= set(passed), f"{step}: did not run {sorted(set(names) - set(passed))}")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(bool(errors))
PY
echo "BD-007: every step matched; smoke log $LOG"
