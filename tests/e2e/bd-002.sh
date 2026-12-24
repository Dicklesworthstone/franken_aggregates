#!/usr/bin/env bash
# BD-002: `xtask gen-verbs` writes the command table of the `fquarry` program byte for byte from registries/verbs.toml
# and registries/scope.toml, a changed table is found, and what the table does not hold ends as an unknown command
# (plan §34.3, §34.7, §34.8). Every step is run and recorded by `xtask e2e-log run`; a passing run is the producer's
# own check.
#
# Each record holds the digest of the registry, of the table and of the effective view.
#
# Run it on a worker; the last step is a Cargo test:
#   rch exec --clean-overlay --base <sha> --no-overlay -- cargo run --locked -p xtask --bin xtask -- \
#     e2e-log script --package fquarry-cli --bin fquarry -- tests/e2e/bd-002.sh
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
BIN_DIR="${CARGO_TARGET_DIR:-target}/debug"
XTASK="${BD002_XTASK_BIN:-$BIN_DIR/xtask}"
FQUARRY="${BD002_FQUARRY_BIN:-$BIN_DIR/fquarry}"
ROSTER=crates/xtask/tests/fixtures/bd002_roster.json
RUN_ID="${BD002_RUN_ID:-bd-002-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD002_OUT_DIR:-${TMPDIR:-/tmp}/$RUN_ID}"
for program in "$XTASK" "$FQUARRY"; do
  [[ -x "$program" ]] || { echo "missing executable $program (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/elsewhere" || exit 5
OUT="$(cd "$OUT" && pwd)"
XTASK="$(cd "$(dirname "$XTASK")" && pwd)/xtask"
LOG="$OUT/steps.jsonl"
REGISTRY=registries/verbs.toml
SCOPE=registries/scope.toml
TABLE=crates/fquarry-cli/src/registry/generated.rs

# step NAME EXPECTED_EXIT REFUSAL|- [logger options...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" expected="$2" refusal=() status
  [[ "$3" == "-" ]] || refusal=(--expect-refusal "$3")
  shift 3
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$expected" --stdout-file "$OUT/$name.out" --stderr-file "$OUT/$name.err" \
    --input "registry=$REGISTRY" --input "scope=$SCOPE" ${refusal[@]+"${refusal[@]}"} "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.out" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
REPORT=(--detail-from-stdout registry_digest --detail-from-stdout table_digest --detail-from-stdout effective_digest)
for name in gen regen; do
  step "$name" 0 - "${REPORT[@]}" --output "table=$OUT/$name.rs" -- "$XTASK" gen-verbs --root . --out "$OUT/$name.rs"
done
ROOT="$PWD"
step env-varied 0 - "${REPORT[@]}" --output "table=$OUT/env-varied.rs" \
  -- env -C "$OUT/elsewhere" TZ=Pacific/Kiritimati LANG=tr_TR.UTF-8 LC_ALL=tr_TR.UTF-8 \
  "$XTASK" gen-verbs --root "$ROOT" --out "$OUT/env-varied.rs"
step check-clean 0 - "${REPORT[@]}" --input "table=$TABLE" -- "$XTASK" gen-verbs --root . --check

# Someone makes the M1 command reachable by hand: the row moves from the second list of the table into the first.
python3 -I - "$OUT/gen.rs" "$OUT/mutated.rs" <<'PY' || exit 5
import sys
text = open(sys.argv[1], encoding="utf-8").read()
reachable, later = text.split("        future_verbs: vec![\n")
row, end = later.split("            },\n", 1)
if 'id: "action.simulate"' not in row or not reachable.endswith("        ],\n"):
    sys.exit("the table has another shape")
moved = reachable[: -len("        ],\n")] + row + "            },\n        ],\n        future_verbs: vec![\n" + end
open(sys.argv[2], "w", encoding="utf-8").write(moved)
PY
step check-mutated 8 FQUARRY-REF-534 "${REPORT[@]}" --input "table=$OUT/mutated.rs" \
  -- "$XTASK" gen-verbs --root . --out "$OUT/mutated.rs" --check

KNOWN=(--detail-json "$(python3 -I -c 'import json,sys
report = json.load(open(sys.argv[1]))
print(json.dumps({key: report[key] for key in ("registry_digest", "table_digest", "effective_digest")}))' "$OUT/gen.out")")
step unknown-verb 2 FQUARRY-REF-492 "${KNOWN[@]}" -- "$FQUARRY" no-such-noun no-such-verb --json
step above-milestone 2 FQUARRY-REF-492 "${KNOWN[@]}" -- "$FQUARRY" action simulate --json
step registered 0 - "${KNOWN[@]}" -- "$FQUARRY" robot-docs verb claim why --json
step scope-roster 0 - "${KNOWN[@]}" -- "${CARGO:-cargo}" test --locked -j 1 -p xtask --test gen_verbs
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What the outputs must say, written by hand from the bead and from §34.8 and §12.5.
python3 -I - "$OUT" "$TABLE" <<'PY' || exit 8
import json, re, sys
from pathlib import Path

out, table = Path(sys.argv[1]), Path(sys.argv[2]).read_bytes()
records = [json.loads(line) for line in (out / "steps.jsonl").read_text().splitlines()]
errors = []


def require(holds, text):
    if not holds:
        errors.append(text)


def said(step):
    return json.loads((out / f"{step}.out").read_text())


for step in ("gen", "regen", "env-varied"):
    require((out / f"{step}.rs").read_bytes() == table, f"{step}: not the committed table")
for key in ("registry_digest", "table_digest", "effective_digest"):
    require(len({record["detail"][key] for record in records}) == 1, f"the steps saw more than one {key}")
require(said("check-mutated")["status"] == "drift", "the changed table was refused for another reason")
require(said("gen")["missing_bindings"] == [], "the scope admits a command without a row")

flags = {"execution_authorized", "regulatory_compliance_claim", "reserve_disclosure_claim", "geotechnical_signoff",
         "source_qualification_claim"}
for step in ("unknown-verb", "above-milestone"):
    reply = said(step)
    text = json.dumps(reply)
    require('"FQUARRY-REF-492"' in text, f"{step}: another refusal")
    actions = [action["argv"] for action in reply["next_actions"]]
    require(["fquarry", "robot-docs", "tour"] in actions, f"{step}: next actions {actions}")
    require(flags <= reply["flags"].keys(), f"{step}: a claim flag is missing")
    require(all(value is False for value in reply["flags"].values()), f"{step}: a claim flag is not false")
verb = said("registered")["data"]
require(verb["verb"]["id"] == "claim.explain", "`claim why` is another command")
require(verb["registry"] == said("gen")["effective_digest"], "the program holds another table")

passed = re.findall(r"(?m)^test (\S+) \.\.\. ok$", (out / "scope-roster.out").read_text())
wanted = {"the_scope_binds_the_roster_of_the_plan", "each_row_belongs_to_the_bead_that_wires_it",
          "the_table_in_the_tree_is_the_one_of_the_registries", "the_order_of_the_rows_changes_no_byte",
          "ten_runs_under_other_environments_write_the_same_bytes"}
require(wanted <= set(passed), f"scope-roster: did not run {sorted(wanted - set(passed))}")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(bool(errors))
PY
echo "BD-002: every step matched; smoke log $LOG"
