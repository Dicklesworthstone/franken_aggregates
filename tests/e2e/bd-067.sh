#!/usr/bin/env bash
# BD-067, GATE-SCOPE-01: the M0 scope of one commit, judged by the verifier. tests/e2e/lib/battery.sh runs it and
# describes the variables that choose the programs, the commit and the OS users.
#
# Its log holds, in this order, the 18 steps that the bead registers, and BD-002's d2 (both are in
# crates/xtask/tests/fixtures/bd067_roster.json):
#   pins                  records the cut: the build manifest, with its source-tree digest, and the registered stage
#   tree-check            the exact M0 scope of that commit's export
#   p1, n1 to n12         the frozen controls of plan §36.7
#   d1                    one receipt in the slots of GATE-PLANT-01 and GATE-TALLY-01: GATE-TALLY-01 is omitted
#   d2                    one changed word in the generated command table of the `fquarry` program: it has drifted
#   bundle, verify
# It also holds same-cut (tree-check measured the manifest that pins recorded) and, at the end, four altered bundles.
#
# Needs xtask, fquarry-verify and the xtask example gate_scope_01_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

if [[ "${1:-}" == same-cut ]]; then
  exec python3 -I - "$OUT/cases/tree-check.out" "$MANIFEST" <<'PY'
import json, sys
measured = json.load(open(sys.argv[1]))["report"]["evidence"]["build_manifest"]
recorded = json.load(open(sys.argv[2]))
differing = [key for key in recorded.keys() | measured.keys() if recorded.get(key) != measured.get(key)]
print(json.dumps({"source_tree": measured["source_tree"], "differing": sorted(differing)}))
sys.exit(8 if differing else 0)
PY
fi

export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-067-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_OUT="${BATTERY_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-067.XXXXXX")/$BATTERY_RUN_ID}"
bash tests/e2e/lib/battery.sh run gate-scope-01 gate_scope_01_case same-cut bash tests/e2e/bd-067.sh
python3 -I - "$BATTERY_OUT/smoke_log.jsonl" crates/xtask/tests/fixtures/bd067_roster.json <<'PY'
import json, sys
logged = iter([json.loads(line)["step"] for line in open(sys.argv[1])])
absent = [step["step"] for step in json.load(open(sys.argv[2]))["steps"] if step["step"] not in logged]
if absent:
    print(f"BD-067: not logged in the registered order: {', '.join(absent)}", file=sys.stderr)
    sys.exit(8)
PY
