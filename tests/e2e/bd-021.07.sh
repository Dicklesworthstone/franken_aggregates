#!/usr/bin/env bash
# BD-021.07, GATE-QUAL-01: which blends of quality results are refused, and what the captured TxDOT, WSDOT and KYTC
# documents do and do not say (§18.4, §18.8). ADOT's list could not be captured, so of that one only its kind and the
# mirror's receipt of the attempt are here. tests/e2e/lib/battery.sh runs it and describes the variables that choose the
# programs, the commit and the OS users.
#
# It runs on the mirror host, because those documents are T3:
#   BATTERY_ROWS   crsqc, brsqc and brsqc_lightweight as `fquarry-ingest adopt` wrote them, <table>.adoption.json and
#                  <table>.rows, from the captures of gate-data-03/cases.toml. A user that may read the mirror fills this
#                  empty folder with
#                    BATTERY_BIN_DIR=… QUAL_CAS_DIR=… tests/e2e/bd-021.07.sh adopt FOLDER
#   QUAL_CAS_DIR   the mirror's object folder (…/cas/sha256)
#   QUAL_READER    an OS user that may read it, for a caller that may `sudo -u` to it (default: the caller)
# The gate's own steps:
#   tables   the tested commit's fquarry-ingest adopts the three tables again, and they have the bytes of BATTERY_ROWS
#   sources  the same documents are read a second time, without any product code, and every fact in
#            gate-qual-01/documents.toml agrees
#
# The cases are in crates/xtask/examples/qual_case.rs and their answers in gate-qual-01/stage.json. The world of a case
# is Sim if its data are made up, and Reality if it is about a captured document, which its record names.
#
# Needs xtask, fquarry-verify, fquarry-ingest and the xtask example qual_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[[ -n "${QUAL_CAS_DIR:-}" ]] || { echo "QUAL_CAS_DIR: name the mirror's object folder" >&2; exit 5; }
reader=()
[[ -z "${QUAL_READER:-}" ]] || reader=(sudo -n -u "$QUAL_READER")

# The registered receipt and not the newest one: since 2027-01-01 TxDOT refuses the mirror, and the receipt of a refusal
# has no file.
adopt() { # FOLDER NAME SOURCE TABLE
  local store="$1/stores/$2" receipt
  receipt="$(python3 -I -c 'import sys, tomllib
print(tomllib.load(open(sys.argv[1], "rb"))["captured"]["sources"][sys.argv[2]]["receipt"])' \
    crates/fquarry-verify/fixtures/known_answers/gate-data-03/cases.toml "$3")"
  "$BATTERY_BIN_DIR/fquarry-ingest" adopt --mirror-dir "${QUAL_CAS_DIR%/cas/sha256}" --store "$store" --source "$3" \
    --receipt "$receipt" \
    --pdf-table-json "$(<"ingest/crates/fquarry-ingest/tests/fixtures/$4.json")" >"$store.answer.json" || {
    echo "$2 was not adopted: $(<"$store.answer.json")" >&2
    return 8
  }
  cp "$store/adoptions/$3/"*.json "$1/$2.adoption.json"
  cp "$store/rows/"* "$1/$2.rows"
}

case "${1:-}" in
  "")
    [[ -n "${BATTERY_ROWS:-}" ]] || { echo "BATTERY_ROWS: name the folder with the adopted TxDOT tables" >&2; exit 5; }
    export BATTERY_ROWS
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-021.07-$(date -u +%Y%m%dT%H%M%SZ)}"
    export BATTERY_CASE_DETAILS="synthetic=/report/synthetic public_cut=/report/public_cut receipt=/report/receipt"
    exec bash tests/e2e/lib/battery.sh run gate-qual-01 qual_case tables,sources bash tests/e2e/bd-021.07.sh
    ;;
  adopt)
    [[ -x "${BATTERY_BIN_DIR:-}/fquarry-ingest" ]] || { echo "BATTERY_BIN_DIR has no fquarry-ingest" >&2; exit 5; }
    mkdir -m 700 "$2/stores"
    adopt "$2" crsqc txdot.crsqc txdot_crsqc_2026_table
    adopt "$2" brsqc txdot.brsqc txdot_brsqc_2026_tables_1_9
    adopt "$2" brsqc_lightweight txdot.brsqc txdot_brsqc_2026_table_11
    ;;
  tables)
    mkdir -m 700 "$OUT/tables"
    [[ -z "${QUAL_READER:-}" ]] || chown "$QUAL_READER" "$OUT/tables"
    "${reader[@]}" env BATTERY_BIN_DIR="$BATTERY_BIN_DIR" QUAL_CAS_DIR="$QUAL_CAS_DIR" \
      bash tests/e2e/bd-021.07.sh adopt "$OUT/tables"
    for table in crsqc brsqc brsqc_lightweight; do
      for file in "$table.adoption.json" "$table.rows"; do
        "${reader[@]}" cmp "$OUT/tables/$file" "$BATTERY_ROWS/$file" || exit 8
        "${reader[@]}" sha256sum "$OUT/tables/$file"
      done
    done
    ;;
  sources)
    exec "${reader[@]}" python3 -I "$PWD/crates/fquarry-verify/fixtures/known_answers/gate-qual-01/read_sources.py" \
      "$QUAL_CAS_DIR" sources
    ;;
  *) echo "unknown step $1" >&2; exit 2 ;;
esac
