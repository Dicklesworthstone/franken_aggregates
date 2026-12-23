#!/usr/bin/env bash
# BD-021.09 (fq-xuq), GATE-HAUL-01 at M0: 24 legal-payload outcomes, with the FHWA bridge table in both directions.
#
# Steps: pins; haul-01 to -09 (bridge table, one-pound mutations and the consecutive-tandem exception of 23 CFR
# 658.17); haul-10 to -13 (payload by weight and by volume, tare, missing axle evidence); haul-14 to -24 (dated state
# row, permit scope, posting and detour, gate access, empty return, source approval, lot release, last load, full
# yard, unknown rule); mutated-controls (the digests of the six cases that a wrong evaluator would call legal);
# oracle (every answer worked out from the fixtures' inputs in exact fractions); bundle; verify (exit 0);
# verify-mutated-omit (without mutated-controls), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A refused truck ends with exit 0: its answer, which the record of its step holds, has the refusal's code and exit.
# The cases run through the verifier's own evaluator. No production payload kernel exists before BD-034.
set -euo pipefail
export BATTERY_CASE_DETAILS="answer="
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-haul-01 gate_haul_01_case
