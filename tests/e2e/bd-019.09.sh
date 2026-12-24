#!/usr/bin/env bash
# BD-019.09: what a table with withheld cells, or a plant with missing meters, still gives away. Its steps,
# `planted-leak` to `too-large`, belong to the stage gate-data-03-readers, which has one roster and one verdict. So
# this runs that stage, as BD-019.04 does; see tests/e2e/bd-019.04.sh.
set -euo pipefail
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.09-$(date -u +%Y%m%dT%H%M%SZ)}"
exec bash "$(dirname "${BASH_SOURCE[0]}")/bd-019.04.sh"
