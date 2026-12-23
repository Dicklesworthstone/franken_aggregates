#!/usr/bin/env bash
# BD-016, GATE-FA-01: the pinned `fa` on the plan's KAT-AGG-16 table, the off-trunk negative and the local roster half of
# KAT-AGG-19 (§39.7). tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit
# and the OS users.
#
# BATTERY_PINS is a folder with that program and nothing else, made on a verification runner:
#   tests/e2e/lib/build_pin.sh fa WORK PINS
#
# The cases are in crates/xtask/examples/fa_pin_case.rs, their inputs in gate-fa-01/cases.toml and their answers in
# gate-fa-01/stage.json. Each case makes its own synthetic books. Each record also holds what §39.7 asks of a case: the
# pin, the program's digest, the measured bytes, the upstream FA-REF code, the number of effects and the receipt, or
# null where the case has none.
#
# Needs xtask, fquarry-verify and the xtask example fa_pin_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -n "${BATTERY_PINS:-}" ]] || { echo "BATTERY_PINS: name the folder with the pinned fa" >&2; exit 5; }
export BATTERY_PINS
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-016-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="fa_pin=/report/fa_commit binary_digest=/report/fa_sha256
  measured_byte_count=/report/bytes upstream_fa_ref=/report/fa_ref effect_count=/report/effects
  receipt_id=/report/receipt calls=/report/calls"
bash tests/e2e/lib/battery.sh run gate-fa-01 fa_pin_case
