#!/usr/bin/env bash
# BD-021.06 (fq-caz), GATE-TALLY-01 at M0: what a balance of quarry tons can and cannot say (synthetic).
#
# Steps: pins (the fixtures); tally-01 (a gap of 2,000 tons that the measuring errors allow) and -02 (a gap of 12,000
# that they do not); -03 (two biases that monthly totals cannot tell apart); -04 (the moisture of wet tickets makes
# the dry tons eight times less certain); -05 (a nearly empty pile that a fit may not make negative) and its simulation
# of 20,000 draws; -06 (two products weighed on one biased scale); -07 (a gap is not booked without a basis); -08 and
# -09 (60 tons leave once, in one load or two, even when an answer gets lost); -10 (stale stock, a changed ticket,
# unweighed tons); -11 (stone buried under other stone); -12 (a survey is an estimate, not a loss); -13 (whole
# thousandths of a ton add up in any order); twenty neg-* and foil-* controls over the same fixtures; oracle (every
# answer worked out from the fixtures' inputs, exactly where they are fractions); bundle; verify (exit 0);
# verify-mutated-omit (without the last control), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A control ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit. The
# record of its step holds the whole answer.
# The cases run through the verifier's own evaluator. The product's reconciliation comes with BD-028 and BD-029 (M1).
set -euo pipefail
export BATTERY_CASE_DETAILS="answer="
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-tally-01 gate_tally_01_case
