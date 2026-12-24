#!/usr/bin/env bash
# BD-019.04 to .09: how the shipped programs read, check, keep and refuse the kinds of files behind GATE-DATA-03, up to
# the verdict of the independent verifier. The six beads share one stage, which has one roster and one verdict, so the
# script of each runs all of it, except bd-019.08.sh, which is a log of its own:
#   .04  accept-bare-quote to rfc4180-unchanged: MSHA files, which do not escape the quotes inside a cell
#   .05  two-tables to operator-named-total: workbooks with one table per county, each with its printed subtotal
#   .06  extract to wrong-digest: tables on the pages of a PDF, read by the pinned extractor
#   .07  capture to adopt-unavailable: from a receipt of the mirror to a typed claim
#   .08  whole-document to arcgis-cut-off: the table in a JSON document that a pointer names
#   .09  planted-leak to too-large: what a table with withheld cells, or a plant with missing meters, still gives away
# Every file is made up. So this is not the exit of GATE-DATA-03, which bd-019.03.sh produces. The captured files of
# the agencies are read by the `captured` modes of bd-019.05.sh, bd-019.06.sh and bd-019.07.sh.
#
# The cases are in crates/xtask/examples/data_03_readers_case.rs, the files and the commands in
# gate-data-03-readers/cases.toml, and the answers in gate-data-03-readers/stage.json. tests/e2e/lib/battery.sh
# describes the variables that choose the programs, the commit and the OS users. Each record also holds what the case
# found. The record of the step `verify` names the receipt.
#
# Needs xtask, fquarry, fquarry-verify, the xtask example data_03_readers_case, the fquarry-core example
# range_audit_case, and fquarry-ingest and fquarry-mirror of the ingest workspace. With BATTERY_BIN_DIR, all of them are
# there. The host needs the PDF extractor that registries/dialects.toml pins. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.04-$(date -u +%Y%m%dT%H%M%SZ)}" BATTERY_CASE_DETAILS="found=/found"
MAIN="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
INGEST="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-ingest/target}/debug}"
BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$MAIN/fquarry" "fquarry-ingest=$INGEST/fquarry-ingest" \
  "fquarry-mirror=$INGEST/fquarry-mirror" "range-audit=$MAIN/examples/range_audit_case")"
BATTERY_ARCHIVES="${BATTERY_PINS%.pins}.files"
export BATTERY_PINS BATTERY_ARCHIVES
python3 -I tests/e2e/lib/reader_files.py \
  crates/fquarry-verify/fixtures/known_answers/gate-data-03-readers/cases.toml "$BATTERY_ARCHIVES" || exit 5
exec bash tests/e2e/lib/battery.sh run gate-data-03-readers data_03_readers_case
