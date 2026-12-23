#!/usr/bin/env bash
# BD-024.02: the M0 read routes `claim`, `unit explain`, `time cut`, `ledger` and `forecast lanes`, each reachable from
# the refusals that name it. Its steps, `claim-forms` to `remedy-reachability`, belong to GATE-SURF-01, whose stage has
# one roster and one verdict. So this runs that gate, as BD-024.03 does; see tests/e2e/bd-024.03.sh.
set -euo pipefail
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-024.02-$(date -u +%Y%m%dT%H%M%SZ)}"
exec bash "$(dirname "${BASH_SOURCE[0]}")/bd-024.03.sh"
