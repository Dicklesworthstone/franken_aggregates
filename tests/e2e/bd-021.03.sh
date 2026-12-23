#!/usr/bin/env bash
# BD-021.03 (fq-bm6), GATE-DEP-01 at M0: how much of a deposit can be sold, and what it costs to reach (synthetic).
#
# Steps: pins (the fixtures); dep-01-legacy-scenario (255 million tons in place after five losses: 178.50 million when
# they are added, 186.78 million when they are multiplied); dep-02-ka-agg-21 (two stones that fail alone and pass as a
# blend, one market for two sites, a royalty that ends a tranche); dep-03-royalty-basis ($0.567 a ton shipped);
# dep-04-layer-projection (10 tons leave the bank, 63 stay saleable); dep-05-ka-agg-07 (a deeper quarry costs $3.75 a
# ton more); dep-06-ghall4-and-rights (a complete reserve summary, digging inside the permit); neg-01 to neg-13, each
# with one input changed and refused with FQUARRY-REF-110, -111, -801, -803 or -804; oracle (every answer and refusal
# worked out from the fixtures' inputs in exact fractions); bundle; verify (exit 0); verify-mutated-omit (without
# neg-13), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A control ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# The cases run through the verifier's own evaluator. The product's deposit model comes with BD-030 (M1).
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-dep-01 gate_dep_01_case
