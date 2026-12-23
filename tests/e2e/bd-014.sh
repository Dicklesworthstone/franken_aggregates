#!/usr/bin/env bash
# BD-014 (fq-rez), GATE-VERIFY-02 at M0: the plan lint on the real plan, and on copies with one planted defect each.
# Every step is run and recorded by `xtask e2e-log run`; the log holds the digests of the scripts, the plan, the
# registries and MOR_CASE.md. No independent gate Pass: the producer ran it.
#
# Steps: run-oc-suite (the known answers of tools/oc/oc_suite.py); lint-m0-plan-cut (exit 0: each M0 stage's committed
# roster and controls, each later stage's producer, and the FACT anchors of the assembled plan); neg-* (exit 8 each,
# and the report must name the planted defect and nothing else).
# Needs one built binary: cargo build -p xtask   (BD014_XTASK_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
XTASK="${BD014_XTASK_BIN:-${CARGO_TARGET_DIR:-target}/debug/xtask}"
ROSTER=crates/fquarry-verify/tests/fixtures/bd014_roster.json
RUN_ID="${BD014_RUN_ID:-bd-014-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD014_OUT_DIR:-out/bd-014/$RUN_ID}"
[[ -x "$XTASK" ]] || { echo "missing executable $XTASK; build it first (see the head of this script)" >&2; exit 5; }
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/smoke_log.jsonl"
PLAN=COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md
DESIGNS=registries/stage_designs.toml
POWER=registries/power_register.toml

# step NAME EXPECTED_EXIT [logger options...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" expected="$2" status
  shift 2
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}

# lint NAME EXPECTED_EXIT PLAN DESIGNS
lint() {
  step "$1" "$2" --input script=tools/oc/plan_lint.py --input "plan=$3" --input "designs=$4" --input "power=$POWER" \
    --input mor_case=MOR_CASE.md -- python3 -I tools/oc/plan_lint.py --plan "$3" --designs "$4" --power "$POWER" \
    --mor-case MOR_CASE.md --repo-root . --milestone M0 --check-facts
}

# One change to the real file each; a passage that is not there exactly once stops the script.
python3 -I - "$PLAN" "$DESIGNS" "$OUT" <<'PY' || exit 5
import re, sys
from pathlib import Path

plan, designs = (Path(name).read_text() for name in sys.argv[1:3])
out = Path(sys.argv[3])


def copy(name, text, old, new):
    if text.count(old) != 1 or new == old:
        sys.exit(f"{name}: {text.count(old)} passages to change, and the change is {'none' if new == old else 'real'}")
    (out / name).write_text(text.replace(old, new))


def table(gate, bead):
    found = [t for t in designs.split("[[stages]]\n") if f'gate = "{gate}"' in t and f'bead = "{bead}"' in t]
    return found[0]


slot = next(t for t in designs.split("[[stages]]\n") if 'kind = "producer_slot"' in t)
anchors = "; each row names its own anchors, from E017 to E963"
copy("neg-unanchored-fact.md", plan, anchors, "")
copy("neg-bad-mor-case-e-id.md", plan, anchors, anchors.replace("E963", "E000"))
source = "usgs-aggregates-time-series-data-state-type-and-end-use)"
copy("neg-undated-url.md", plan, f"{source},\naccessed 2026-11-28.", f"{source}.")
copy("neg-removed-stage-design.toml", designs, "[[stages]]\n" + table("GATE-SCOPE-01", "BD-067"), "")
statistical = table("GATE-FCST-03", "BD-020")
digest = re.search(r'script_digest = "(\w+)"', statistical)[1]
wrong = ("1" if digest[0] == "0" else "0") + digest[1:]
copy("neg-script-digest-mismatch.toml", designs, statistical, statistical.replace(digest, wrong))
scope = table("GATE-SCOPE-01", "BD-067")
copy("neg-missing-roster.toml", designs, scope, scope.replace("bd067_roster.json", "bd067_absent.json"))
named = table("GATE-VERIFY-01", "BD-013")
copy("neg-unknown-control.toml", designs, named, named.replace("verify-omitted-step", "verify-absent-step"))
for field, name in [("producer", "producer"), ("design_milestone", "milestone")]:
    changed = re.sub(rf'(?m)^{field} = ".*"$', f'{field} = ""', slot)
    copy(f"neg-later-stage-without-{name}.toml", designs, slot, changed)
PY

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
step run-oc-suite 0 --input script=tools/oc/oc_suite.py -- python3 -I tools/oc/oc_suite.py --check
lint lint-m0-plan-cut 0 "$PLAN" "$DESIGNS"
for name in neg-unanchored-fact neg-bad-mor-case-e-id neg-undated-url; do
  lint "$name" 8 "$OUT/$name.md" "$DESIGNS"
done
for name in neg-removed-stage-design neg-script-digest-mismatch neg-missing-roster neg-unknown-control \
  neg-later-stage-without-producer neg-later-stage-without-milestone; do
  lint "$name" 8 "$PLAN" "$OUT/$name.toml"
done
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# What each report must say: the planted defect once, and no other.
python3 -I - "$OUT" <<'PY' || exit 8
import json, sys
from pathlib import Path

LISTS = ["duplicate_design_keys", "invalid_designs", "missing_producer_registrations", "power_errors",
         "script_digest_mismatches", "uncovered_keys"]
EXPECTED = {
    "lint-m0-plan-cut": None,
    "neg-unanchored-fact": ("fact_failures", "lacks any valid anchor"),
    "neg-bad-mor-case-e-id": ("fact_failures", "nonexistent MOR_CASE anchor(s): E000"),
    "neg-undated-url": ("fact_failures", "URL anchor without an access date"),
    "neg-removed-stage-design": ("uncovered_keys", "GATE-SCOPE-01"),
    "neg-script-digest-mismatch": ("script_digest_mismatches", "GATE-FCST-03"),
    "neg-missing-roster": ("invalid_designs", "cannot read roster `crates/xtask/tests/fixtures/bd067_absent.json`"),
    "neg-unknown-control": ("invalid_designs", "no step of the roster: verify-absent-step"),
    "neg-later-stage-without-producer": ("invalid_designs", "requires both producer and design_milestone"),
    "neg-later-stage-without-milestone": ("invalid_designs", "requires both producer and design_milestone"),
}
for name, wanted in EXPECTED.items():
    report = json.loads((Path(sys.argv[1]) / f"{name}.json").read_text())
    found = [("fact_failures", json.dumps(f)) for f in report["fact_failures"]]
    found += [(key, text) for key in LISTS for text in report["stage_report"][key]]
    as_planted = not found if wanted is None else (
        len(found) == 1 and found[0][0] == wanted[0] and wanted[1] in found[0][1])
    if not as_planted or report["passed"] != (wanted is None) or not report["fact_check_enabled"]:
        sys.exit(f"{name}: expected {wanted}, the report says {found}")
PY
echo "BD-014: every step matched; smoke log $LOG"
