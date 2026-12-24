#!/usr/bin/env bash
# BD-018.02 e2e: what became of the 20 claims taken from the owner document DR3.
#
#   bd-018.02.sh                  the committed record: the roster's digest, a step for each claim, the arithmetic, and
#                                 the mistakes that must be refused
#   bd-018.02.sh captured MIRROR  on the mirror host, as the mirror's own user: its store has each receipt and document
#
# The record is planning/research/dr3/claims.toml, and tests/e2e/lib/dr3_claims.py checks it. The first form reads
# committed receipts and asks no publisher for anything, so its records say `synthetic: true`. No independent Pass.
#   fact-without-evidence-row  a Confirmed row without the row it proposes for the register
#   vendor-claim-as-point      a low-authority claim given as one number
#   edited-receipt             a receipt with another content digest
#   agent-capture              the mirror asked by an agent account; it refuses before any request
#   flat-depletion             DR3's flat rate on the weak year of KAT-AGG-07, whose answer has the cap
#
# Needs xtask (BD01802_XTASK_BIN) and fquarry-mirror (BD01802_MIRROR_BIN).
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
CHECK=(python3 -I tests/e2e/lib/dr3_claims.py)
if [[ "${1:-}" == captured && $# == 2 ]]; then
  exec "${CHECK[@]}" store "$2/cas/sha256"
fi
[[ $# == 0 ]] || { echo "usage: bd-018.02.sh [captured MIRROR]" >&2; exit 5; }

XTASK="${BD01802_XTASK_BIN:-${CARGO_TARGET_DIR:-target}/debug/xtask}"
MIRROR="${BD01802_MIRROR_BIN:-${CARGO_TARGET_DIR:-ingest/target}/debug/fquarry-mirror}"
CLAIMS=planning/research/dr3/claims.toml
RECEIPTS=planning/research/dr3/receipts.jsonl
MANIFEST=registries/dr3_mirror.toml
RUN_ID="${BD01802_RUN_ID:-bd-018.02-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01802_OUT_DIR:-out/bd-018.02/$RUN_ID}"
for binary in "$XTASK" "$MIRROR"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/smoke_log.jsonl"
STEPS="$OUT/steps.json"

# The steps, and copies of the record with one mistake each.
python3 -I - "$OUT" "$CLAIMS" "$RECEIPTS" "$(id -un)" <<'PY' || exit 5
import json, pathlib, sys
out, claims, receipts, user = pathlib.Path(sys.argv[1]), *sys.argv[2:]
row = ["disposition", "e_row", "sources", "synthetic"]
steps = [("roster", ["roster_digest", "synthetic"])] + [(f"R{n}", row) for n in range(1, 21)]
steps += [("arithmetic", ["results", "synthetic"])]
steps += [(name, ["message", "synthetic"]) for name in
          ("fact-without-evidence-row", "vendor-claim-as-point", "edited-receipt", "agent-capture", "flat-depletion")]
(out / "steps.json").write_text(json.dumps({
    "schema": "fquarry.step_roster.v1", "roster_id": "bd-018.02.e2e.v1",
    "steps": [{"step": s, "world": "Reality", "required_detail_fields": d} for s, d in steps]}))
def once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)
text = pathlib.Path(claims).read_text()
second = text.index("\n[R2]\n")
start = text.index("e_row = ", second)
(out / "no-row.toml").write_text(text[:start] + text[text.index("\n", start) + 1:])
(out / "point.toml").write_text(once(text, 'range = { paper_scale_cycle_min = ["0", "15"] }',
                                     'facts = { paper_scale_cycle_min = "15" }'))
lines = pathlib.Path(receipts).read_text()
digest = next(json.loads(line) for line in lines.splitlines()
              if '"sec.edgar.vmc_10k_2025"' in line)["outcome"]["Live"]["content_sha256"]
(out / "edited.jsonl").write_text(lines.replace(digest, "0" * 64))
(out / "agent.toml").write_text(f'mirror_user = "{user}"\n')
PY

# step NAME EXPECTED_EXIT REFUSAL_CODE_OR_NONE DETAIL,... COMMAND...
step() {
  local name="$1" expected="$2" refusal="$3" options=() status key
  for key in ${4//,/ }; do options+=(--detail-from-stdout "$key"); done
  shift 4
  [[ "$refusal" == NONE ]] || options+=(--expect-refusal "$refusal")
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$STEPS" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "claims=$CLAIMS" --input "receipts=$RECEIPTS" --input "manifest=$MANIFEST" \
    --detail-json '{"synthetic":true}' "${options[@]}" -- "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}
# because NAME TEXT: the step was refused for this reason.
because() {
  grep -qF -- "$2" "$OUT/$1.json" || { echo "$1 was refused for another reason:" >&2; cat "$OUT/$1.json" >&2; exit 8; }
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$STEPS" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
step roster 0 NONE roster_digest "$MIRROR" roster-freeze --manifest "$MANIFEST"
for n in {1..20}; do
  step "R$n" 0 NONE disposition,e_row,sources "${CHECK[@]}" row "R$n"
done
step arithmetic 0 NONE results "${CHECK[@]}" arithmetic
step fact-without-evidence-row 8 NONE message "${CHECK[@]}" --claims "$OUT/no-row.toml" row R2
because fact-without-evidence-row "R2 is Confirmed without a proposed evidence row"
step vendor-claim-as-point 8 NONE message "${CHECK[@]}" --claims "$OUT/point.toml" row R20
because vendor-claim-as-point "offers a low-authority claim as a point"
step edited-receipt 8 FQUARRY-REF-267 message "${CHECK[@]}" --receipts "$OUT/edited.jsonl" row R2
because edited-receipt "no such receipt of sec.edgar.vmc_10k_2025"
export FQUARRY_PRINCIPAL=agent
step agent-capture 7 FQUARRY-REF-301 message "$MIRROR" fetch --manifest "$MANIFEST" --source usc.t26_s613 \
  --config "$OUT/agent.toml" --mirror-dir "$OUT/no-store"
unset FQUARRY_PRINCIPAL
because agent-capture "agent principal denied"
step flat-depletion 8 NONE message "${CHECK[@]}" depletion
because flat-depletion "DR3's flat rate gives 170000000 cents, and KAT-AGG-07 allows 100000000"
"$XTASK" e2e-log check --log "$LOG" --roster "$STEPS" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }
echo "BD-018.02: every step matched; log $LOG"
