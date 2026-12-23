#!/usr/bin/env bash
# BD-009, GATE-AUTH-04 M0: a witness that the reporter does not control, against forecast journals that are cut short,
# rewritten, late, backdated, scored with a revision or missing a loss (§33.5, §33.9), and the scoped replay of
# GATE-LEDGER-01's shipment. tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the
# commit and the OS users.
#
# The cases are in crates/xtask/examples/auth_04_case.rs, their inputs and expected outcomes in gate-auth-04/cases.toml,
# and their answers in gate-auth-04/stage.json. Reporter, witness and verifier have separate folders and keys, and each
# verdict comes from a process that sees only these folders. Forecasts, releases and times are synthetic: nothing here
# shows that a real source published at a real time.
#
# Each record also holds the expected and the observed outcome, the digest of the roster, the head of the reporter's
# journal, the ids of the trust root and the two keys, and the digest of the verifier's report (receipt_id), or null
# where it refused.
#
# Needs xtask, fquarry-verify and the xtask example auth_04_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-009-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="expected_outcome=/report/expected observed_outcome=/report/observed
  roster_digest=/report/roster_digest journal_head=/report/journal_head trust_root=/report/trust_root
  producer_key=/report/producer_key witness_key=/report/witness_key receipt_id=/report/receipt_id"
bash tests/e2e/lib/battery.sh run gate-auth-04 auth_04_case
