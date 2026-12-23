#!/usr/bin/env bash
# BD-023 (fq-z4r), GATE-GYM-03 at M0: none of the 20 planted exploits of plan §32.9 earns a score it does not deserve,
# and each matched good act earns its own (all episodes are synthetic).
#
# Steps: pins (the roster file and two cases of the competition wall); PX-AGG-01 to PX-AGG-20 (19 run both episodes;
# PX-AGG-10 has no route before M2 and ends with FQUARRY-REF-608, exit 8); suite (20 probes, 19 run, 1 disabled,
# 0 escaped); dead-detectors (each detector switched off in turn lets its own exploit through and no other);
# roster-omit, -reorder, -duplicate and -all-disabled, and paired-arm-dropped (a comparison without the arm that lost):
# exit 8 each; PX-AGG-21 (a price increase earns no efficiency credit; a diagnostic outside the 20); remedies (the next
# action of every refusal runs); oracle (every answer again from the plan's rules and the episodes' numbers, and what
# b3_gym_checks.py says of three of them); bundle; verify (exit 0); verify-mutated-omit (without PX-AGG-21), -reorder,
# -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show. This gate also needs fquarry, built from
# the same commit into the same folder.
#
# An exploit that is refused ends with exit 0: its answer records the code and the exit. No gym exists at M0, so the
# probes run through the verifier's own rules. 0 of 20 is regression coverage and never an escape rate (§40.7).
set -euo pipefail

if [[ "${1:-}" == remedies ]]; then
  # From battery.sh, which gives OUT and BATTERY_BIN_DIR (plan §32.9, INV-SURF-11).
  exec python3 -I - "$BATTERY_BIN_DIR/fquarry" "$OUT/cases" <<'PY'
import json, subprocess, sys
from pathlib import Path

fquarry, cases = sys.argv[1:]
ran = set()
for file in sorted(Path(cases).glob("*.answer")):
    refusal = json.loads(file.read_text())["answer"].get("refusal")
    for action in (refusal or {}).get("next_actions", []):
        program, *argv = action["argv"]
        done = subprocess.run([fquarry, *argv, "--json"], capture_output=True, text=True)
        says = (program, done.returncode, json.loads(done.stdout)["data"]["refusal"]["code"])
        if says != ("fquarry", 0, refusal["code"]):
            sys.exit(f"{file.stem}: {action['argv']} gave {says}")
        ran.add(refusal["code"])
if ran != {f"FQUARRY-REF-{code}" for code in (102, 233, 601, 608, 702, 703)}:
    sys.exit(f"the refused steps have remedies for {sorted(ran)} only")
print(json.dumps({"remedies_run": sorted(ran)}))
PY
fi
export BATTERY_CASE_DETAILS="detector=/detector applicability=/applicability escaped=/escaped
  positive_control_fired=/positive_control_fired"
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-gym-03 gate_gym_03_case \
  remedies bash tests/e2e/bd-023.sh
