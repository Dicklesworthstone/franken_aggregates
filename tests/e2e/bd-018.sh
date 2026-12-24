#!/usr/bin/env bash
# BD-018 e2e, the exit of GATE-DATA-02 M0: the audit of the Week-1 capture, one step for each endpoint of the frozen
# roster, up to the verdict of the independent verifier.
#
#   bd-018.sh                  the stage gate-data-02 on the committed receipts and digests
#   bd-018.sh captured MIRROR  on the mirror host, as the mirror's own user: export the same run from the mirror again,
#                              let the mirror audit it, and compare each file with the committed one
#
# gate-data-02/cases.toml says which run this is, how it was exported and what nobody claims about it. The cases are in
# crates/xtask/examples/data_02_case.rs. tests/e2e/lib/battery.sh describes the steps after them and the variables that
# choose the programs, the commit and the OS users. This gate's own steps:
#   inputs                           what the stage takes from BD-018.01: the digest of the frozen roster, of the
#                                    receipts and of the first capture's step log
#   verify-mutated-omit              a bundle without the receipt of the roster's last endpoint
#   verify-mutated-<altered capture> bundles that answer for an archive substitute without its original failure, for a
#                                    live receipt with another content digest, and for an endpoint off the roster
# Each record has the digest of the roster, and that of the step `verify` the receipt.
#
# Needs xtask, fquarry-verify, the xtask example data_02_case, and fquarry-mirror of the ingest workspace. With
# BATTERY_BIN_DIR, all of them are there. `captured` needs FQUARRY_MIRROR_BIN and a new folder BD018_OUT_DIR.
# Exit codes are battery.sh's; for `captured`, 0: every file is the committed one, 8: one differs, 5: it did not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
STAGE=crates/fquarry-verify/fixtures/known_answers/gate-data-02
ROSTER=registries/m0_week1_mirror.toml
FROZEN="$(python3 -I -c 'import sys, tomllib
print(tomllib.load(open(sys.argv[1], "rb"))["frozen_roster"])' "$STAGE/cases.toml")"

if [[ "${1:-}" == captured && $# == 2 ]]; then
  MIRROR="$2" OUT="${BD018_OUT_DIR:?a new folder}" PROGRAM="${FQUARRY_MIRROR_BIN:?the program fquarry-mirror}"
  mkdir "$OUT" || exit 5
  [[ -x "$PROGRAM" && -d "$MIRROR/runs" ]] || { echo "bd-018: no $PROGRAM or no runs in $MIRROR" >&2; exit 5; }
  sequence="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["sequence"])' "$STAGE/run.json")"
  python3 -I tests/e2e/lib/capture_evidence.py export "$MIRROR" "$sequence" "$OUT"
  "$PROGRAM" audit --manifest "$ROSTER" --mirror-dir "$OUT/view" --frozen-digest "$FROZEN" >"$OUT/audit.json" || exit 8
  "$PROGRAM" verify-runs --mirror-dir "$MIRROR" >"$OUT/verify-runs.json" || exit 8
  for file in run.json receipts.jsonl blobs.json terms.json audit.json; do
    cmp "$OUT/$file" "$STAGE/$file" || exit 8
  done
  echo "bd-018 captured: run $sequence in $MIRROR is the committed one, and the mirror's audit says the same"
  exit 0
fi
[[ $# == 0 ]] || { echo "usage: bd-018.sh [captured MIRROR]" >&2; exit 5; }

export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-018-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="found=/found roster_digest=/report/roster_digest"
export BATTERY_STEP_DETAILS="roster_digest receipt_set_digest first_log_digest"
export BATTERY_DETAILS="\"roster_digest\":\"$FROZEN\""
export BATTERY_ALTERED="substitute-without-failure=epa.ejscreen_pedp other-content=msha.mines"
BATTERY_ALTERED+=" off-roster-endpoint=made.endpoint"
INGEST="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-ingest/target}/debug}"
BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry-mirror=$INGEST/fquarry-mirror")"
export BATTERY_PINS
exec bash tests/e2e/lib/battery.sh run gate-data-02 data_02_case inputs \
  python3 -I tests/e2e/lib/capture_evidence.py
