#!/usr/bin/env bash
# BD-021.10 (fq-9sq), GATE-DISP-01 at M0: what hauling, a shorter wait and a dispatch pilot are worth (synthetic).
#
# Steps: pins (the fixtures and both research reports they come from); ka-agg-12 ($4.91, $7.53 and $12.77 a ton at 10,
# 20 and 40 miles, 24 tons a load) and -mut-25st (25 tons a load is another case: FQUARRY-REF-439); ka-agg-13 (10
# minutes less waiting: $20.00 a load, $0.80 a ton, and no cash from a carrier on a fixed rate), -mut-missing-payer
# (no cash answer without a payer: FQUARRY-REF-433) and -mut-input-swap (other inputs that print the same dollars:
# FQUARRY-REF-439); ka-agg-10 (80,000 loads, $480,000 a year, paid back in 2.5 years), -mut-zero-capture and
# -mut-offsite-staging (both lose $400,000 a year); the six mut-* controls over the same fixtures; oracle (every answer
# worked out from the fixtures' inputs in exact fractions); bundle; verify (exit 0); verify-mutated-omit (without the
# last control), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A mutation ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# The cases run through the verifier's own evaluator. The product's dispatch comes with BD-035 (M1).
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-disp-01 gate_disp_01_case
