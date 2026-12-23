#!/usr/bin/env bash
# BD-021.13 (fq-rmp), GATE-LOGI-02 at M0: twelve tiny whole-ton allocation problems whose best answer is known exactly.
#
# Steps: pins (the fixtures, B4's analysis and its known-answer script); f01-signed-balances (A 50, B 30 at $1,690);
# f02-ties (101 equal splits at $500, lane 1 loaded first); f03-capacity ($1,690, one feasible split); f04-coproducts
# (feed 5, coarse 3, fines 2); f05-storage (the bad order overfills the bin by 1,000: FQUARRY-REF-434); f06-batch (no
# train, all truck at $245,000 over a bound of $212,800: gap 23/175); f07-shortage (70 of 80 shipped, 10 short);
# f08-scales (gap 1/10,000 passes, 101/1,000,000 does not); f09-objective ($500; a bound of $800 is refused);
# f10-infeasible-routes (80 from a quarry that releases 50); f11-overflow (80 x 2^57 needs more than 64 bits:
# FQUARRY-REF-104); f12-unbounded (no demand bound: FQUARRY-REF-455; a paying cycle has no best answer, so its cost,
# bound and gap are null and not 0); mutated-controls
# (a dropped family, a changed cost, the $800 bound, a repeated family, and two products rounded into the last truck);
# oracle (every answer found again by trying all whole-ton plans, and B4's script on f03 and f04); bundle; verify
# (exit 0); verify-mutated-omit (without mutated-controls), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A family ends with exit 0: its answer records the refusal that its wrong claim got, with code and exit. The record of
# its step holds the whole answer: tons, cost, bound, gap, status and refusal. The families run through the verifier's
# own exhaustive solver. No product solver exists before `fquarry-logistics` (M2).
set -euo pipefail
export BATTERY_CASE_DETAILS="answer="
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-logi-02 gate_logi_02_case
