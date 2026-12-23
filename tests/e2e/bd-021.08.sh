#!/usr/bin/env bash
# BD-021.08, GATE-MATDB-01: two packs of the pinned `matdb-pack`, read back against the records they were written from
# (§18.8, §37.4). tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and
# the OS users.
#
# BATTERY_PINS is a folder with that program and nothing else, made on a verification runner:
#   tests/e2e/lib/build_pin.sh frankensim WORK PINS
#
# The cases are in crates/xtask/examples/matdb_case.rs, their sources and records in gate-matdb-01/ and their answers,
# with the identities of both packs, in gate-matdb-01/stage.json. Every row is synthetic. Each record also holds the pin,
# the compiler's digest and the reason of a refusal, or null where the case has none.
#
# Needs xtask, fquarry-verify and the xtask example matdb_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -n "${BATTERY_PINS:-}" ]] || { echo "BATTERY_PINS: name the folder with the pinned FrankenSim program" >&2; exit 5; }
export BATTERY_PINS
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-021.08-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="frankensim_pin=/report/frankensim_commit compiler_binary_digest=/report/compiler_sha256
  synthetic=/report/synthetic refusal_reason=/report/refusal"
bash tests/e2e/lib/battery.sh run gate-matdb-01 matdb_case
