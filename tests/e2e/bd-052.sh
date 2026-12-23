#!/usr/bin/env bash
# BD-052 (fq-x81), GATE-GEO-04 at M0: a reader without GIS code admits one compiled yard-to-gate lane and withholds four
# defective exchanges (the geography is synthetic).
#
# Steps: pins (the exchange files); P1 (exit 0: the yard's lane qualifies, the shorter origin without approvals does
# not); N1 (wrong datum: exit 3, FQUARRY-REF-130); N2 (reversed) and N3 (another purpose), each with a valid digest
# (exit 8, 207); N4 (a stale bridge posting: exit 4, 206); M01 to M11 (one change to one exchange each; M02 to M05
# repair the only defect of N1 to N4, which then qualify); compile (fquarry-oracles compiles the exchanges again, byte
# for byte the same); remedies (every refusal's next action runs, and the geo commands of M1 do not exist yet); oracle
# (lengths, error bounds, digests and outcomes again from the survey points and the plan's rules); bundle; verify
# (exit 0); verify-mutated-omit (without M06), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show. This gate also needs fquarry, built from
# the same commit into the same folder, and the producer:
#   BD052_COMPILER   the example geo_m0_compile of the oracle closure (default: oracle/target/debug/examples/)
set -euo pipefail

FIXTURES="crates/fquarry-verify/fixtures/known_answers/gate-geo-04"
case "${1:-}" in
  compile) # from battery.sh, which gives OUT
    compiler="${BD052_COMPILER:-oracle/target/debug/examples/geo_m0_compile}"
    [[ -x "$compiler" ]] || { echo "missing $compiler; build it in oracle/ first" >&2; exit 5; }
    "$compiler" --out-dir "$OUT/compiled"
    [[ "$(find "$OUT/compiled" -type f | wc -l)" -eq 11 ]] || { echo "not 11 files" >&2; exit 8; }
    for file in "$OUT/compiled"/*; do cmp "$file" "$FIXTURES/${file##*/}" || exit 8; done
    exit 0
    ;;
  remedies) # from battery.sh, which gives OUT and BATTERY_BIN_DIR (plan §10.6, INV-SURF-11)
    exec python3 -I - "$BATTERY_BIN_DIR/fquarry" "$OUT/cases" <<'PY'
import json, subprocess, sys
from pathlib import Path

fquarry, cases = sys.argv[1:]


def run(argv):
    done = subprocess.run([fquarry, *argv, "--json"], capture_output=True, text=True)
    return done.returncode, json.loads(done.stdout)


ran = set()
for file in sorted(Path(cases).glob("*.answer")):
    answer = json.loads(file.read_text())
    code = answer["refusal_code"]
    if bool(code) != bool(answer["next_actions"]):
        sys.exit(f"{file.stem}: refusal {code} with next actions {answer['next_actions']}")
    for action in answer["next_actions"]:
        program, *argv = action.split()
        status, envelope = run(argv)
        says = (program, status, envelope["data"]["refusal"]["code"])
        if says != ("fquarry", 0, code):
            sys.exit(f"{file.stem}: {action} gave {says}")
        ran.add(code)
if ran != {f"FQUARRY-REF-{code}" for code in (130, 206, 207)}:
    sys.exit(f"the refused exchanges have remedies for {sorted(ran)} only")
for verb in ("show", "explain", "verify"):
    status, envelope = run(["geo", verb, "--artifact", "geo:m0:dfw-bounded:v1"])
    if (status, envelope["refusal"]["code"]) != (2, "FQUARRY-REF-492"):
        sys.exit(f"geo {verb} gave exit {status} and {envelope['refusal']}")
print(json.dumps({"remedies_run": sorted(ran), "refused_until_m1": ["geo show", "geo explain", "geo verify"]}))
PY
    ;;
esac
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-geo-04 gate_geo_04_case \
  compile,remedies bash tests/e2e/bd-052.sh
