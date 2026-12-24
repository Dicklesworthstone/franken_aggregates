#!/usr/bin/env bash
# BD-021: its fifteen batteries once more, all from one build and in one bundle (§47). Each battery also has a script,
# controls, an oracle and a verdict of its own (bd-021.01.sh to bd-021.15.sh); here one that no longer gives its
# registered answers beside the others ends the run with exit 8, by its name and the names of the cases.
#
# It runs on the mirror host, because of the tables, and needs xtask, fquarry-verify, fquarry-oracles and the xtask
# examples combined_case, qual_case, matdb_case and int_num_case of one build in BATTERY_BIN_DIR, and
#   BATTERY_PINS   the folder with the pinned FrankenSim program and nothing else, as for bd-021.08.sh
#   BATTERY_ROWS   the folder with the adopted TxDOT tables, as for bd-021.07.sh
#
# Steps: pins (the build and the registered answers); bd-021.01 to bd-021.15; known-answers (each KA and KAT id of M0,
# E020 and the LP Cases D and E have one battery and one registered case); three controls (a battery is missing, there
# twice, or registers another answer), exit 8 each; bundle; verify (exit 0); and the altered bundles of lib/battery.sh,
# with one more in which another answer stands for that of bd-021.01 (exit 8 each).
#
# The cases are in crates/xtask/examples/combined_case.rs and their answers in known_answers/bd-021/stage.json.
# lib/battery.sh describes the run, its environment and what it does not show.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -n "${BATTERY_PINS:-}" ]] || { echo "BATTERY_PINS: name the folder with the pinned FrankenSim program" >&2; exit 5; }
[[ -n "${BATTERY_ROWS:-}" ]] || { echo "BATTERY_ROWS: name the folder with the adopted TxDOT tables" >&2; exit 5; }
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-021-$(date -u +%Y%m%dT%H%M%SZ)}"
BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
shipped="$(bash tests/e2e/lib/ship.sh "fquarry-oracles=$BIN_DIR/fquarry-oracles")"
cp -R "$BATTERY_PINS/." "$shipped"
export BATTERY_PINS="$shipped" BATTERY_ROWS
export BATTERY_ALTERED="neg-altered-answer=bd-021.01"
exec bash tests/e2e/lib/battery.sh run bd-021 combined_case
