#!/usr/bin/env bash
# BD-021.07, GATE-QUAL-01: which blends of quality results are refused, and what the captured TxDOT, WSDOT and KYTC
# documents do and do not say (§18.4, §18.8). ADOT's list could not be captured, so of that one only its kind and the
# mirror's receipt of the attempt are here. tests/e2e/lib/battery.sh runs it and describes the variables that choose the
# programs, the commit and the OS users.
#
# It runs on the mirror host, because those documents are T3:
#   BATTERY_ROWS   crsqc, brsqc and brsqc_lightweight as `fquarry-ingest adopt` wrote them, <table>.adoption.json and
#                  <table>.rows
#   QUAL_CAS_DIR   the mirror's object folder (…/cas/sha256)
#   QUAL_READER    an OS user that may read it, for a caller that may `sudo -u` to it (default: the caller)
# The step `sources` reads the same documents a second time, without any product code, and compares every fact in
# gate-qual-01/documents.toml.
#
# The cases are in crates/xtask/examples/qual_case.rs and their answers in gate-qual-01/stage.json. Each record says
# whether the case is synthetic or, if not, which document it is about.
#
# Needs xtask, fquarry-verify and the xtask example qual_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -n "${BATTERY_ROWS:-}" && -n "${QUAL_CAS_DIR:-}" ]] || {
  echo "BATTERY_ROWS and QUAL_CAS_DIR: name the folder with the adopted TxDOT tables and the mirror's object folder" >&2
  exit 5
}
export BATTERY_ROWS
export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-021.07-$(date -u +%Y%m%dT%H%M%SZ)}"
export BATTERY_CASE_DETAILS="synthetic=/report/synthetic public_cut=/report/public_cut receipt=/report/receipt"
reader=()
[[ -z "${QUAL_READER:-}" ]] || reader=(sudo -n -u "$QUAL_READER")
bash tests/e2e/lib/battery.sh run gate-qual-01 qual_case sources "${reader[@]}" python3 -I \
  "$PWD/crates/fquarry-verify/fixtures/known_answers/gate-qual-01/read_sources.py" "$QUAL_CAS_DIR"
