#!/usr/bin/env bash
# BD-058, GATE-LEDGER-03 M0: process and storage faults at every boundary of a publication, the restore on a clean host,
# the versioned replay and the replay budgets (§13.7). tests/e2e/lib/battery.sh runs it and describes the variables that
# choose the programs, the commit and the OS users.
#
# The cases are in crates/xtask/examples/ledger_03_case.rs, their inputs in gate-ledger-03/cases.toml and the fault
# schedule, and their answers in gate-ledger-03/stage.json. Every commit runs in a process of its own, and a
# `ProcessCrash` kills that process at its boundary. ENOSPC and I/O errors are injected at the boundary, not raised by a
# full or broken disk. Nothing here shows a kernel crash, a power cut or a lost disk (BD-059).
#
# Each record also holds the injected boundary, its side and the failure, the head and the value before the fault and
# after the recovery, and the ledger's receipt for the effect (the frame that holds it), or null where the case has none.
#
# Needs xtask, fquarry-verify and the xtask example ledger_03_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-058-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="boundary=/report/boundary side=/report/side failure=/report/failure
  head_before=/report/head_before value_before=/report/value_before
  head_after=/report/head_after value_after=/report/value_after recovery=/report/recovery
  receipt_id=/report/receipt"
bash tests/e2e/lib/battery.sh run gate-ledger-03 ledger_03_case
