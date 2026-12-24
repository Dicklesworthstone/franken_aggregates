#!/usr/bin/env bash
# BD-022 (fq-a51), GATE-WALL-01 at M0: what a competitor, a customer or another tenant told us in confidence never gets
# into prices, models or publications (all cases are synthetic).
#
# Steps: pins (the fixtures); W01 to W16 (a rival's price book, the same under a harmless name, a bid table with too few
# rivals or one that a second table gives away, a rumor from a broker, a model trained on several tenants, following or
# signaling prices, taking turns at bids, a customer's order book, a tainted ancestor, a real tender in a simulation,
# an own invoice turned against the rival who sent it: each refused with exit 7 and its own code); P1 to P4 and C1 to C4
# (own history, public data, a fictional quote and an own invoice pass; a clean room stays closed); M01 to M10 (one
# change to a case each: a third rival, a missing ancestor, a real tender's number, a stale expectation, and
# KILL-WALL-LEAK, which stops the leaking channel only); remedies (every refusal's next action runs, and the market
# commands of M1 do not exist yet); oracle (every answer again from the plan's rules and the case's facts); bundle;
# verify (exit 0); verify-mutated-omit (without M10), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show. This gate also needs fquarry, built from
# the same commit into the same folder.
#
# A refused case ends with exit 0: its answer records the code, the exit, the safe reason and the store's digests.
# The cases run through the verifier's own model of the wall. The paths that refuse real data at M0 are BD-019.02's.
set -euo pipefail

if [[ "${1:-}" == remedies ]]; then
  # From battery.sh, which gives OUT and BATTERY_BIN_DIR (plan §21.6, INV-SURF-11).
  exec python3 -I - "$BATTERY_BIN_DIR/fquarry" "$OUT/cases" <<'PY'
import json, subprocess, sys
from pathlib import Path

fquarry, cases = sys.argv[1:]


def run(argv):
    done = subprocess.run([fquarry, *argv, "--json"], capture_output=True, text=True)
    return done.returncode, json.loads(done.stdout)


ran = set()
for file in sorted(Path(cases).glob("*.answer")):
    denied = json.loads(file.read_text()).get("result", {}).get("disposition", {})
    if denied.get("kind") != "denied":
        continue
    program, *argv = denied["next_action"]["argv"]
    status, envelope = run(argv)
    says = (program, status, envelope["data"]["refusal"]["code"])
    if says != ("fquarry", 0, denied["code"]):
        sys.exit(f"{file.stem}: {denied['next_action']['argv']} gave {says}")
    ran.add(denied["code"])
if ran != {f"FQUARRY-REF-{code}" for code in (462, 701, 702, 704, 706)}:
    sys.exit(f"the refused cases have remedies for {sorted(ran)} only")
for route in ("fence-audit", "scope"):
    status, envelope = run(["market", route])
    if (status, envelope["refusal"]["code"]) != (2, "FQUARRY-REF-492"):
        sys.exit(f"market {route} gave exit {status} and {envelope['refusal']}")
print(json.dumps({"remedies_run": sorted(ran), "refused_until_m1": ["market fence-audit", "market scope"]}))
PY
fi
export BATTERY_CASE_DETAILS="persistence_delta_digest=/persistence_delta_digest answer="
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-wall-01 gate_wall_01_case \
  remedies bash tests/e2e/bd-022.sh
