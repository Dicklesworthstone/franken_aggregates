#!/usr/bin/env bash
# BD-019.09: what a table with withheld cells, or a plant with missing meters, still gives away. Runs the
# `range_audit_case` example over cases written below. Every step is run and recorded by `xtask e2e-log run`.
# All cases are synthetic, and the expected answers are worked by hand. No independent gate Pass: the bead's
# `bundle` and `verify` steps need its BD-013 receipt and are not here yet.
#
# Needs two built binaries:
#   cargo build --locked -p xtask                                        (BD01909_XTASK_BIN)
#   cargo build --locked -p fquarry-core --example range_audit_case      (BD01909_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
XTASK="${BD01909_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
BIN="${BD01909_BIN:-$TARGET_DIR/debug/examples/range_audit_case}"
ROSTER=crates/fquarry-core/tests/fixtures/bd019_09_roster.json
RUN_ID="${BD01909_RUN_ID:-bd-019.09-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01909_OUT_DIR:-out/bd-019.09/$RUN_ID}"
for binary in "$XTASK" "$BIN"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/smoke_log.jsonl"

python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])


def case(name, **fields):
    (out / f"{name}.case.json").write_text(json.dumps(fields))


def table(name, values, hidden):
    """What a publisher would print: every line total, and the cells of `hidden` withheld."""
    case(name, cells=[[None if (r, c) in hidden else v for c, v in enumerate(row)] for r, row in enumerate(values)],
         row_totals=[sum(row) for row in values], col_totals=[sum(col) for col in zip(*values)], released=[])


# Row 1 withholds one cell, so its total gives the cell away: 5,300,021 less 1,100,007 is 4,200,014.
table("planted-leak", [[2_000_003, 3_000_017], [1_100_007, 4_200_014]], {(1, 1)})
# No line withholds exactly one cell. Rows 0 and 1 hide columns 0 and 1, rows 2 and 3 hide columns 2 and 3, and
# (0,2) is the only withheld cell that joins the two blocks.
hidden = {(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (2, 2), (2, 3), (3, 2), (3, 3)}
for line in (0, 1):
    counts = [sum(cell[line] == at for cell in hidden) for at in range(4)]
    assert 1 not in counts, "the one-line rule would have caught this table"
table("one-line-rule-misses-it", [[4_000_037, 5_000_011, 6_000_011, 7], [7_000_003, 8_000_009, 8, 9],
                                  [5, 6, 9_000_011, 3_000_029], [3, 4, 2_000_003, 1_000_003]], hidden)
# Feed 100 into the crusher (node 1), which takes at most 180. The screen (node 2) returns 40 and sends out 100.
# The meters on the crushed flow and on the return are missing.
case("flow-sheet", hidden=[[1, 2, 180], [2, 1, None]], balance=[0, 100, -100])
case("meters", nodes=3, measured=[[0, 1], [2, 0]], hidden=[[1, 2], [2, 1]])
# Two by two by two, every cell 1, with all three margins printed. The columns are the pairs (b, c).
margins = [[[[a, x], [a, y]], 2] for a in (0, 1) for x, y in ((0, 1), (2, 3), (0, 2), (1, 3))]
case("three-way-refused", cells=[[None] * 4] * 2, row_totals=[None] * 2, col_totals=[2] * 4, released=margins)
# The rows add to 20 and the columns to 21.
case("rounded-refused", cells=[[None] * 2] * 2, row_totals=[10, 10], col_totals=[10, 11], released=[])
case("too-large", cells=[[None] * 4097], row_totals=[None], col_totals=[None] * 4097, released=[])
PY

# step NAME KIND EXPECTED_EXIT OUTPUT_FIELD
step() {
  local name="$1" kind="$2" expected="$3" field="$4" options=() status
  [[ "$expected" == 0 ]] || options+=(--expect-refusal FQUARRY-REF-252)
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Sim \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "case=$OUT/$name.case.json" --input range_audit.rs=crates/fquarry-core/src/contract/range_audit.rs \
    --detail-from-stdout "$field" ${options[@]+"${options[@]}"} -- "$BIN" "$kind" "$OUT/$name.case.json")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
step planted-leak table 7 exact
step one-line-rule-misses-it table 7 exact
step flow-sheet flows 0 ranges
step meters meters 0 checkable
step three-way-refused table 7 error
step rounded-refused table 7 error
step too-large table 7 error
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

python3 -I - "$OUT" <<'PY' || exit 8
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
refused = {"refusal_code": "FQUARRY-REF-252"}
expected = {
    "planted-leak": {"exact": [[1, 1]], "narrow": [], "wide": 0, **refused},
    # Every other withheld cell lies on a cycle of four, and moves by a million or more either way.
    "one-line-rule-misses-it": {"exact": [[0, 2]], "narrow": [], "wide": 8, **refused},
    # The crushed flow is the return plus 100, and the crusher takes 180 at most.
    "flow-sheet": {"ranges": [[100, 180], [0, 80]]},
    # Feed and product check each other: what enters the loop leaves it.
    "meters": {"checkable": [True, True]},
    "three-way-refused": {"error": "NotTwoWay", **refused},
    "rounded-refused": {"error": "Inconsistent", **refused},
    "too-large": {"error": "TooLarge", **refused},
}
errors = []
for step, wanted in expected.items():
    text = (out / f"{step}.json").read_text()
    if json.loads(text) != wanted:
        errors.append(f"{step}: {text.strip()[:400]}, expected {wanted}")
# No audit of a table prints a withheld number: all of them have seven digits, and no output has that many.
for step in ("planted-leak", "one-line-rule-misses-it"):
    digits = "".join(c if c.isdigit() else " " for c in (out / f"{step}.json").read_text()).split()
    if any(len(number) >= 7 for number in digits):
        errors.append(f"{step}: the output holds a number of seven digits")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-019.09: every step matched; smoke log $LOG"
