#!/usr/bin/env bash
# BD-021.05 (fq-hbb), GATE-PLANT-01 at M0: what a crushing plant should make, and what its numbers cannot decide
# (synthetic).
#
# Steps: pins (the fixtures, the report with the plant's numbers and the three research scripts); lp-case-a to -e (2,000
# hours between a coarse setting and one with the VSI on, under four sales caps: $4,607,692.31, $5,156,796.12,
# $5,700,000.00, $4,631,310.68 and $4,500,000.00, each with what one more and one less hour or ton is worth, taken from
# exact fractions before any cent; D and E also with free and with $500 overflow); ka-agg-02-04-05 (fines that cost
# money, a temporary peak project, a crusher behind a full screen); refuters-b2-b1 (wet and dry reverse the better
# setting, the order of arrival decides what ships, a crusher model without its bypass loses 28% and 21% of the feed);
# ka-agg-14-whiten (the coarse class is solved first); conservation-px-agg-23 (100,000 errors of 9 g are 900 kg);
# reported-slate-e273 (a million tons of which 50,000 are called moisture/loss); neg-01 to neg-11, refused with
# FQUARRY-REF-117, -831 or -833; oracle (every answer and refusal worked out from the fixtures' inputs in exact
# fractions, and the three research scripts still say the same); bundle; verify (exit 0); verify-mutated-omit (without
# neg-11), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A control ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# The cases run through the verifier's own evaluator. The product's plant model comes with BD-031 (M1), which also owns
# fixtures 4, 5 and 8 of plan §16.8; GATE-PLANT-03 (M2) checks the crusher cases again on the product's crusher.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-plant-01 gate_plant_01_case
