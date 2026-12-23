#!/usr/bin/env bash
# BD-021.12 (fq-87d), GATE-LOGI-01: landed cost, affiliate sourcing and yard break-even (KA-AGG-06, -08 and -38).
#
# Steps: pins; ka-agg-06, -tie and -caps; ka-agg-08 and -transfer-mutation; ka-agg-38 and -throughput-period; four
# basis controls (FQUARRY-REF-102, exit 3); ratio-invalid-or-overflow (FQUARRY-REF-104, exit 3); mutation-b5-input-swap
# (FQUARRY-REF-439, exit 8); oracle (every answer worked out from the fixtures' inputs in exact fractions); bundle;
# verify, which runs the registered entry point (exit 0); verify-mutated-omit, -reorder, -duplicate and -alter (exit 8
# each). lib/battery.sh describes the run, its environment and what it does not show.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-logi-01 gate_logi_01_case
