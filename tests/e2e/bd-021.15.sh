#!/usr/bin/env bash
# BD-021.15 (fq-qe9), INT-NUM-001 at M0: the statistics and linear programs that the gates rely on, computed exactly
# and without floating point, against fsci-* 0.5.1, HiGHS and SciPy (synthetic).
#
# The program of the `oracle` closure and the xtask example that asks it, from this commit, both built on a
# verification runner:
#   cargo build --locked --manifest-path oracle/Cargo.toml -p fquarry-oracles     into BATTERY_BIN_DIR
#
# Steps: pins (the fixtures); oracle-builds (which builds answer); part H: 50 cases, each on 1, 4 and 16 threads, as
# `<case>-t1`, `-t4` and `-t16` (the figure, and the digest of every bit that came out); part L: `<case>-highs` (eleven
# campaigns of GATE-PLANT-01: HiGHS meets the exact dollars, hours and price of an hour within 1e-7); then the exact
# answers, each part followed by `scipy-<part>`: int-z-01 to -08 (what no failure in n tries still allows: 63.16 %
# after 3 tries, 4.95 % after 59); int-t-01 to -07 (the chance of 25 good results in 30, and of enough active and
# winning ones together); int-s-01 to -10 (at most 1 failure in 100, by one panel and by two); int-r-00 to -03 (how
# repeated tests share a 5 % error budget: the first 100 spend 5/101); int-c-01 to -15 (how many failures in 2,000 a
# test may still pass: 80, then 76); int-q-01 to -09 (the p-values, quantiles and power of GATE-TALLY-01, each inside a
# proven range); int-p-00-serial-reference-retained (no parallel kernel is proposed at M0).
# Controls, each refused with its own code and exit: a chance worked out for 0.89 and not 0.90, a case left out, a step
# done twice, a difference above the tolerance, another digest from 16 threads, dollars that are 2e-7 off, a Python that
# is not there (exit 4), and a lock file with another version of an oracle.
# Then oracle (all of it worked out again from the fixtures' inputs, with fractions and 60 digits); bundle; verify (exit
# 0); verify-mutated-omit, -reorder, -duplicate and -alter, and one more for each of the first, fifth and sixth control,
# in which its answer stands for that of the case it alters (exit 8 each).
#
# `bd-021.15.sh threads` logs the 150 steps of part H alone. That is the run for aarch64-apple-darwin: the figures and
# digests have to be the registered ones there too, while the answers of `oracle-builds` name the SciPy of the runner.
#
# lib/battery.sh describes the run, its environment and what it does not show. SciPy runs in the host's `python3`; its
# version is one of the three that `oracle-builds` answers with.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-021.15-$(date -u +%Y%m%dT%H%M%SZ)}"
BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry-oracles=$BIN_DIR/fquarry-oracles")"
export BATTERY_PINS
export BATTERY_CASE_DETAILS="threads=/report/threads target=/report/target oracle_build=/report/oracle_build"
[[ "${1:-}" != threads ]] || exec bash tests/e2e/lib/battery.sh log int-num-001 int_num_case '^int-.*-t(1|4|16)$'
BATTERY_CASE_DETAILS+=" comparisons=/report/comparisons"
export BATTERY_ALTERED="mut-thread-16-digest=int-l-a-t16 mut-lp-objective=int-l-a-highs mut-tail-p-089=int-t-01"
exec bash tests/e2e/lib/battery.sh run int-num-001 int_num_case
