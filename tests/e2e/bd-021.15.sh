#!/usr/bin/env bash
# BD-021.15 (fq-qe9), INT-NUM-001 at M0: the statistics that the gates rely on, computed exactly and without floating
# point (synthetic).
#
# Steps: pins (the fixtures); int-z-01 to -08 (what no failure in n tries still allows: 63.16 % after 3 tries, 4.95 %
# after 59); int-t-01 to -07 (the chance of 25 good results in 30, and of enough active and winning ones together);
# int-s-01 to -10 (at most 1 failure in 100, by one panel and by two); int-r-00 to -03 (how repeated tests share a 5 %
# error budget: the first 100 spend 5/101); int-c-01 to -15 (how many failures in 2,000 a test may still pass: 80, then
# 76); int-q-01 to -09 (the p-values, quantiles and power of GATE-TALLY-01, each inside a proven range);
# int-p-00-serial-reference-retained (no parallel kernel is proposed at M0); five mut-* and two ref-* controls (a
# chance worked out for 0.89 and not 0.90, a case left out, a step done twice, a difference above the tolerance,
# another result with 16 threads, an oracle that is not there or has another pin); oracle (all of it worked out again
# from the fixtures' inputs, with fractions and 60 digits); bundle; verify (exit 0); verify-mutated-omit (without
# ref-530), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# A control ends with exit 0: its answer records the refusal that the evaluator gave, with its code and exit.
# Not here: part H (50 cases at 1, 4 and 16 threads), part L (linear programs against HiGHS) and the comparison with
# SciPy. They run in oracle/crates/fquarry-oracles, and crates/fquarry-verify/tests/int_num_001_oracle_exchange.rs
# checks their recorded reports.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run int-num-001 int_num_001_case
