#!/usr/bin/env bash
# BD-021.04 (fq-t1u), GATE-BLAST-01 at M0: blast limits by distance, the 8 ms charge window and extraction closure.
#
# Steps: pins; blast-01 (scaled distance, airblast and flyrock limits of 30 CFR 816.67 as a synthetic reference);
# blast-02 to -07 (KA-AGG-16: charge windows, timing uncertainty, airblast basis, flyrock areas, method and permit);
# blast-08 and -09 (100 dry tons debited and credited, an exact retry, and four refused events); mutated-controls (the
# digests of the six cases that hold controls, and the refusal to promote the PA prior); oracle (every answer worked
# out from the fixtures' inputs in exact fractions, and each refusal's exit read from the registry); bundle; verify
# (exit 0); verify-mutated-omit (without mutated-controls), -reorder, -duplicate and -alter (exit 8 each).
# lib/battery.sh describes the run, its environment and what it does not show.
#
# Fixture 3 of plan section 15.8 (same median, different fines) belongs to BD-030 at M1 and is not claimed here.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-blast-01 gate_blast_01_case
