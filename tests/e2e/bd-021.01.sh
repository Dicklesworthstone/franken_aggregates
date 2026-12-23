#!/usr/bin/env bash
# BD-021.01 (fq-0c6), GATE-ACCT-01: the accounting answers KAT-AGG-01 to -15 and -18, and their negative controls.
#
# Steps: pins; kat-agg-01 to kat-agg-15 and kat-agg-18; the eleven controls, each with its own refusal code and exit;
# oracle (b8_money_checks.py and section 2 of x7_agy2_b8_audit.py); bundle; verify (exit 0); verify-mutated-omit
# (without kat-agg-18), -reorder, -duplicate and -alter (exit 8 each). lib/battery.sh describes the run, its environment
# and what it does not show.
set -euo pipefail
exec bash "$(dirname "${BASH_SOURCE[0]}")/lib/battery.sh" run gate-acct-01 gate_acct_01_case
