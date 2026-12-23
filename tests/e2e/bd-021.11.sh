#!/usr/bin/env bash
# BD-021.11 (fq-93y), GATE-MKT-02 at M0: delivered cost and price against volume, per payable short ton.
#
# Steps: pins; ka-agg-01 (A at $24.72/st beats B at $25.60/st, although A's gate price is $2 higher); its mutations
# -expiry (A's approval has run out: FQUARRY-REF-870, B alone), -slot-exhausted (FQUARRY-REF-304, no ranking),
# -slot-unbound (no ranking) and -cycle (B ties at 109/60 h and wins at 1.80 h); ka-agg-03 ($5.00M, $5.34M repriced,
# $4.54M with the stranded shift); its mutations -b5-swap (other inputs that print similar dollars) and -step-unit
# (a dropped step, and a volume in tonnes against a price per short ton); mutated-controls (the digests of the six
# mutations); oracle (every answer worked out from the fixtures' inputs in exact fractions); bundle; verify (exit 0);
# verify-mutated-omit (without mutated-controls), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A mutation step ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# The cases run through the verifier's own evaluator. `fquarry-materials` and `fquarry-market` do not exist before M1.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-mkt-02 gate_mkt_02_case
