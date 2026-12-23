#!/usr/bin/env bash
# BD-024.03 and BD-024.02, GATE-SURF-01 M0: the shipped `fquarry` offers only commands that work (§34.7, G-NEXT-1). The
# read routes, the entry points, `robot-docs`, every remedy of the refusal registry, the completions, and the controls:
# a repeated reference, a hidden one, a damaged and a stale ledger, two routes of a later milestone, a reader with fewer
# rights, a disabled route, planted registry rows, and every route with an answer that nobody reads or an input that is
# not there. tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the
# OS users.
#
# The cases are in crates/xtask/examples/surf_01_case.rs, the commands in gate-surf-01/cases.toml, and the answers in
# gate-surf-01/stage.json. The verifier starts the same two programs itself: `fquarry`, and `remedy-rules`, which asks
# the remedy rules of `fquarry-cli` what the shipped program has no option for (another role, a disabled route, a
# planted row). The record of the step `verify` names its receipt.
#
# Each record also holds the grant of the reader, the digest of the verb registry that `fquarry` reports, the committed
# head and the freshness of the first answer, and on `remedy-join` the number of remedies.
#
# Needs xtask, fquarry, fquarry-verify, the xtask example surf_01_case and the fquarry-cli example gate_surf_02_case,
# which is `remedy-rules`. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-024.03-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="grant=/report/grant registry_digest=/report/registry_digest
  committed_head=/report/committed_head freshness=/report/freshness remedies_checked=/report/remedies_checked"
BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$BIN_DIR/fquarry" \
  "remedy-rules=$BIN_DIR/examples/gate_surf_02_case")"
export BATTERY_PINS
exec bash tests/e2e/lib/battery.sh run gate-surf-01 surf_01_case
