#!/usr/bin/env bash
# BD-021.02 (fq-7el), GATE-CAP-01: the E020 finite-life DCF, its land variant and its mutated controls.
#
# Steps: pins; e020-dcf; e020-land; e020-day-zero-mutation; mutation-drop-closure; mutation-move-day-zero;
# ranking-diagnostic (FQUARRY-REF-440, exit 4); oracle (b8_money_checks.py); bundle; verify (exit 0);
# verify-mutated-omit, -reorder, -duplicate and -alter (exit 8 each). lib/battery.sh describes the run, its environment
# and what it does not show.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-cap-01 gate_cap_01_case
