#!/usr/bin/env bash
# BD-015, GATE-VERIFY-03: the pinned builds of `fa` and of FrankenSim's `xtask`, judged by the verifier.
# tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the OS users.
#
# BATTERY_PINS is the folder with both programs, made on a verification runner:
#   tests/e2e/lib/build_pin.sh fa WORK_FA PINS
#   tests/e2e/lib/build_pin.sh frankensim WORK_FS PINS
#   and PINS/fa.working-tree, a copy of franken_accounting/target/debug/fa, the unpinned program of ADR-VERIFY-03.
#
# The cases are in crates/xtask/examples/pinned_builds_case.rs and their answers in gate-verify-03/stage.json. The log
# also holds lock-unchanged: the run wrote no row of franken-stack.lock, which BD-001.02 owns. Each case's record names
# the pin, the digest, the target and the runner of the build that the case is about.
#
# Needs xtask, fquarry-verify and the xtask example pinned_builds_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
lock_digest() { python3 -I tests/e2e/lib/b3sum.py franken-stack.lock; }

if [[ "${1:-}" == lock-unchanged ]]; then
  after="$(lock_digest)"
  echo "{\"before\":\"$LOCK_BEFORE\",\"after\":\"$after\"}"
  [[ "$after" == "$LOCK_BEFORE" ]] || exit 8
  exit 0
fi

[[ -n "${BATTERY_PINS:-}" ]] || { echo "BATTERY_PINS: name the folder with the two pinned programs" >&2; exit 5; }
LOCK_BEFORE="$(lock_digest)"
export LOCK_BEFORE BATTERY_PINS
export BATTERY_CASE_DETAILS="pin=/report/pin pinned_binary_digest=/report/pinned_binary_digest
  target_triple=/report/target_triple runner_id=/report/runner_id"
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-015-$(date -u +%Y%m%dT%H%M%SZ)}"
bash tests/e2e/lib/battery.sh run gate-verify-03 pinned_builds_case lock-unchanged bash tests/e2e/bd-015.sh
