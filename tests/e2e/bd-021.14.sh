#!/usr/bin/env bash
# BD-021.14 (fq-gwx), GATE-TWIN-01 at M0: what separate public records about quarries may say together, and what they
# may not (synthetic, with a few facts quoted from the plan).
#
# Steps: pins (the fixtures and the two research scripts); twin-b01 to -b12 (one number in two registries is two
# quarries, two permits with the same 193,414 tons may be one measurement, a portable plant has one site at a time, a
# permit that changed county needs a dated link, a buyer owns a quarry from the day it closes and only once that is
# public, an approval ends on its last day, $22.80 against $26.20 a ton with the nearest quarry not approved, tons that
# nobody verified are not added, a lot that moves twice is used once, a withheld number stays withheld, a model is not
# tested on data made from its own source, 2,000 tons that a state's total lost stay visible); twin-a1 to -a3 (the same
# records allow a gain of $27,000 and a loss of $18,000, stone sold from stock is not stone dug, a choice may not know
# of an outage before it happens); twin-p1 to -p5 (what a mining company tells its investors about one quarry stays
# there); mut-01 and mut-02 (a wrong break-even of 30,000 tons and a doubled leg, refused with FQUARRY-REF-439); oracle
# (every number and refusal worked out from the fixtures' inputs in exact fractions, and both research scripts still say
# the same); bundle; verify (exit 0); verify-mutated-omit (without mut-02), -reorder, -duplicate and -alter (exit 8
# each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A control ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# The cases run through the verifier's own model. The product's comes with BD-051.01 and BD-051.02 (M1), which repeat
# these cases on it.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-twin-01 gate_twin_01_case
