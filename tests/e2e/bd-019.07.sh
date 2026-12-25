#!/usr/bin/env bash
# BD-019.07 e2e: from a mirror receipt to a typed claim, with the shipped programs only.
#
#   bd-019.07.sh                                     three made-up files, captured from a server on 127.0.0.1. The steps
#                                                    `capture` to `adopt-unavailable` belong to the stage
#                                                    gate-data-03-readers, so this runs it: see bd-019.04.sh
#   bd-019.07.sh captured MIRROR MINES HOURS PA VA OK BRSQC CRSQC USGS QCEW PPI
#                                                    the captured files in the mirror's folder, each by the SHA-256 of
#                                                    its receipt: every source of MVC-0 whose capture our readers can
#                                                    read. Run it as a user that may read the mirror. The adopted
#                                                    store stays in the output folder on that host. The log holds
#                                                    digests and counts, and no name or permit.
#
# The captured files need prebuilt binaries of one commit, as absolute paths:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# and READER_TESTS_DIR, the folder with the test programs delimited_quarantine, json_quarantine, pdf_quarantine and
# xlsx_quarantine of fquarry-ingest.
# `xtask e2e-log run` executes each command and records what it observed. That run is a producer's own check
# (`PassSelfVerified`), never a gate `Pass`.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
case "${1:-invented}:$#" in
  invented:0 | invented:1)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.07-$(date -u +%Y%m%dT%H%M%SZ)}"
    exec bash tests/e2e/bd-019.04.sh
    ;;
  captured:12) ;;
  *) echo "usage: bd-019.07.sh [invented | captured MIRROR MINES HOURS PA VA OK BRSQC CRSQC USGS QCEW PPI]" >&2
    exit 5 ;;
esac
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.07: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
for name in delimited json pdf xlsx; do
  program="${READER_TESTS_DIR:-}/${name}_quarantine"
  if [[ "$program" != /*/* || ! -x "$program" ]]; then
    echo "bd-019.07: READER_TESTS_DIR must be the absolute path of a folder with ${name}_quarantine" >&2
    exit 5
  fi
done
ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_07_captured_roster.json"
RUN_ID="${RUN_ID:-bd-019.07-captured-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01907_OUT_DIR:-$REPO_ROOT/out/bd-019.07/$RUN_ID}"
LOG="$OUT/steps.jsonl"
STORE="$OUT/store"
[[ ! -e "$OUT" ]] || { echo "bd-019.07: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json" || exit 8

step() { # <name> <expected exit> [e2e-log options...] -- <command...>
  local name="$1" want="$2" options=()
  shift 2
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$want" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input dialects=registries/dialects.toml ${options[@]+"${options[@]}"} -- "$@" || {
    echo "bd-019.07: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
MIRROR="$2" MINES="$3" HOURS="$4" PA="$5" VA="$6" OK="$7" BRSQC="$8" CRSQC="$9" USGS="${10}" QCEW="${11}" PPI="${12}"
FIXTURES="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures"
adopt() { # <step> <source> <receipt> [adopt options...]
  local name="$1" source="$2" receipt="$3"
  shift 3
  step "$name" 0 --detail-from-stdout files_written=/files_written \
    --detail-from-stdout rows_sha256=/record/rows_sha256 \
    --detail-from-stdout content_sha256=/record/request/content_sha256 \
    --detail-from-stdout rows=/record/summary/report/rows_accepted -- \
    "$FQUARRY_INGEST_BIN" adopt --mirror-dir "$MIRROR" --store "$STORE" --source "$source" --receipt "$receipt" "$@"
}
pdf() { # <step> <source> <receipt> <table>
  adopt "$1" "$2" "$3" --pdf-table-json "$(<"$FIXTURES/$4.json")"
}
show() { # <step> <expected exit> [e2e-log options...]
  local name="$1" want="$2"
  shift 2
  step "$name" "$want" --input "query=$OUT/work/$name.json" "$@" -- \
    "$FQUARRY_BIN" claim show --input "$OUT/work/$name.json" --json
}
# Writes the query of a `show` step: the operation, then `claim receipt support period` for each claim, `-` for none.
query() { # <step> <operation> <claim...>
  python3 -I - "$OUT/work/$1.json" "$STORE" "${@:2}" <<'PY'
import json
import pathlib
import sys

path, store, operation, *claims = sys.argv[1:]
names = ("claim", "receipt_sha256", "support", "period")
rows = [dict(zip(names, claim.split())) for claim in claims]
rows = [{name: value for name, value in row.items() if value != "-"} for row in rows]
query = {"schema": "fquarry.table-claim-query.v1", "store": store, "claims": rows}
pathlib.Path(path).write_text(json.dumps(query | ({} if operation == "-" else {"operation": operation})))
PY
}

adopt adopt-mines msha.mines "$MINES"
adopt adopt-mines-again msha.mines "$MINES"
adopt adopt-pa pa.dep_im "$PA" --workbook-table-json "$(<"$FIXTURES/pa_dep_im_2025_tables.json")"
adopt adopt-va va.dmm "$VA" --workbook-table-json "$(<"$FIXTURES/va_dmm_2025_table.json")"
adopt adopt-hours msha.hours "$HOURS"
pdf adopt-ok ok.dom "$OK" ok_dom_2025_table
pdf adopt-brsqc txdot.brsqc "$BRSQC" txdot_brsqc_2026_tables_1_9
pdf adopt-crsqc txdot.crsqc "$CRSQC" txdot_crsqc_2026_table
pdf adopt-usgs usgs.mis_conagg "$USGS" usgs_mis_2026q2_table_2
adopt adopt-qcew bls.qcew "$QCEW"
adopt adopt-ppi bls.ppi "$PPI" --json-table-json "$(<"$FIXTURES/bls_series_table.json")"
step stage 0 --detail-from-stdout staged=/staged --detail-from-stdout missing=/missing \
  --detail-from-stdout synthetic=/synthetic -- "$FQUARRY_INGEST_BIN" stage --store "$STORE" --out "$OUT/stage"
# `corpus build` finds the folder `stage` beside the file it writes.
step corpus-build 0 --detail-from-stdout manifest_sha256=/data/manifest_sha256 \
  --detail-from-stdout source_count=/data/source_count --detail-from-stdout synthetic=/data/synthetic -- \
  "$FQUARRY_BIN" corpus build --tier mvc-0 --out "$OUT/mvc0.json" --json --real-only
STONE=msha.mines.stone_sand_gravel
# Every code in the file's STATE column, by a separate Python reader.
STATES=(AK AL AR AS AZ CA CO CT DE FL GA GU HI IA ID IL IN KS KY LA MA MD ME MI MN MO MP MS MT NC ND NE NH NJ NM NV
  NY OH OK OR PA PR RI SC SD TN TX UT VA VI VT WA WI WV WY)
query claim-show - "$STONE $MINES US -" "pa.dep_im.permits $PA PA 2025" "pa.dep_im.production $PA PA 2025" \
  "va.dmm.permits $VA VA 2025" "va.dmm.production $VA VA 2025"
show claim-show 0
query sum-of-states sum "${STATES[@]/#/$STONE $MINES }"
show sum-of-states 0 --detail-from-stdout value=/data/result/value
query mixed-kinds compare "$STONE $MINES PA -" "pa.dep_im.permits $PA PA 2025"
show mixed-kinds 3 --expect-refusal FQUARRY-REF-101
JOBS=bls.qcew.crushed_limestone.jobs_in_third_month
query quarry-jobs - "bls.qcew.crushed_limestone.establishments $QCEW US 2026-Q1" "$JOBS $QCEW US 2026-Q1" \
  "$JOBS $QCEW TX 2026-Q1" "$JOBS $QCEW AL 2026-Q1" "$JOBS $QCEW PA 2026-Q1" "$JOBS $QCEW 48091 2026-Q1"
show quarry-jobs 0
# BLS withholds the jobs of Puerto Rico's two quarries and prints a 0 there.
query withheld-jobs - "$JOBS $QCEW PR 2026-Q1"
show withheld-jobs 3 --expect-refusal FQUARRY-REF-201
SOLD=usgs.mis_conagg.crushed_stone.sold_or_used
FIVE=()
for place in TX PA MO FL OH; do FIVE+=("$SOLD $USGS $place 2026-Q2"); done
query stone-sold - "$SOLD $USGS US 2026-Q2" "$SOLD $USGS US 2025" "$SOLD $USGS AK 2025" "${FIVE[@]}"
show stone-sold 0
query stone-of-five sum "${FIVE[@]}"
show stone-of-five 0 --detail-from-stdout value=/data/result/value
# USGS withholds Delaware's figures.
query stone-withheld - "$SOLD $USGS DE 2026-Q2"
show stone-withheld 3 --expect-refusal FQUARRY-REF-201
# The same report's sand and gravel. A store keeps one table of a capture, so this one gets its own store.
SOLD=usgs.mis_conagg.sand_and_gravel.sold_or_used
GRAVEL="$OUT/store-gravel"
STORE="$GRAVEL" pdf adopt-gravel usgs.mis_conagg "$USGS" usgs_mis_2026q2_table_4
STORE="$GRAVEL" query gravel-sold - "$SOLD $USGS US 2025" "$SOLD $USGS US 2026-Q2" "$SOLD $USGS TX 2026-Q2" \
  "$SOLD $USGS TX 2026-Q1" "$SOLD $USGS CA 2025" "$SOLD $USGS MI 2026-Q2" "$SOLD $USGS AL 2025"
show gravel-sold 0
FIFTY=()
for place in "${STATES[@]}"; do
  [[ "$place" =~ ^(AS|GU|MP|PR|VI)$ ]] || FIFTY+=("$SOLD $USGS $place 2025")
done
STORE="$GRAVEL" query gravel-of-states sum "${FIFTY[@]}"
show gravel-of-states 0 --detail-from-stdout value=/data/result/value
# USGS does not survey Alabama's sand and gravel by quarter.
STORE="$GRAVEL" query gravel-not-surveyed - "$SOLD $USGS AL 2026-Q2"
show gravel-not-surveyed 3 --expect-refusal FQUARRY-REF-201
PRICE=bls.ppi.wpu1321
query stone-prices - "$PRICE $PPI US 2026-11" "$PRICE $PPI US 2026-08" "$PRICE $PPI US 2025" "$PRICE $PPI US 2024"
show stone-prices 0
# The readers' own tests on captured files, which stay out of the repository. Exactly seven have to run. What a test
# prints stays in this folder.
cat >"$OUT/work/reader_tests.sh" <<'SH'
set -euo pipefail
passed=0
for name in delimited json pdf xlsx; do
  log="$0.$name.log"
  "$1/${name}_quarantine" --ignored >"$log" 2>&1 || { grep '^test ' "$log" >&2; exit 8; }
  count="$(sed -n 's/^test result: ok\. \([0-9]*\) passed; 0 failed; 0 ignored;.*/\1/p' "$log")"
  passed=$((passed + ${count:-0}))
done
printf '{"tests_run":%s}\n' "$passed"
[[ "$passed" == 7 ]] || exit 8
SH
CAS="$MIRROR/cas/sha256"
WORKBOOK="$(python3 -I -c 'import json, sys
digest = json.load(open(sys.argv[1]))["record"]["request"]["content_sha256"]
print(digest[:2] + "/" + digest)' "$OUT/adopt-pa.json")" || exit 8
FQUARRY_MIRROR_CAS="$CAS" FQUARRY_PA_WORKBOOK="$CAS/$WORKBOOK" step reader-tests 0 \
  --detail-from-stdout tests_run -- bash "$OUT/work/reader_tests.sh" "$READER_TESTS_DIR"
"$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

# Expected values come from separate Python readers of the captured files, never from these programs.
python3 -I - "$OUT" <<'PY' || exit 8
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])


def output(step):
    return json.loads((out / f"{step}.json").read_text())


mines, again = output("adopt-mines"), output("adopt-mines-again")
assert mines["record"]["request"]["content_sha256"].startswith("44ba4e7fb0fc324e"), "another file of MSHA"
assert mines["record"]["summary"]["report"]["rows_accepted"] == 92167
assert (mines["files_written"], again["files_written"]) == (4, 0) and mines["record"] == again["record"]
accepted = {
    "hours": ("msha.hours", 659493), "pa": ("pa.dep_im", 898), "va": ("va.dmm", 422), "ok": ("ok.dom", 11),
    "brsqc": ("txdot.brsqc", 122), "crsqc": ("txdot.crsqc", 205), "usgs": ("usgs.mis_conagg", 50),
    "qcew": ("bls.qcew", 762), "ppi": ("bls.ppi", 37),
}
for step, expected in accepted.items():
    record = output(f"adopt-{step}")["record"]
    report = record["summary"]["report"]
    assert (record["request"]["source_id"], report["rows_accepted"]) == expected, step
    assert (report["rows_quarantined"], report["rows_dropped"]) == (0, 0), step


def rows(step):
    """The rows in the store, each as a dict of its cells."""
    (path,) = (out / "store").rglob(output(step)["record"]["rows_sha256"])
    header, *lines = map(json.loads, path.read_text().splitlines())
    names = [column["name"] for column in header["columns"]]
    return [dict(zip(names, line[2:], strict=True)) for line in lines]


# BLS, crushed limestone quarries by county, state and nation, first quarter of 2026. BLS prints 0 for a figure that
# it withholds. Those cells hold no figure here, and a 0 without a mark stays a 0.
qcew = rows("adopt-qcew")
absent = [cell for row in qcew for cell in row.values() if isinstance(cell, dict)]
withheld, unexplained = ({"absent": reason, "printed": "0"} for reason in ("agency_suppressed", "not_observable"))
assert (absent.count(withheld), absent.count(unexplained), len(absent)) == (20125, 119, 20244)
assert output("adopt-qcew")["record"]["summary"]["suppressed_cells_count"] == 20125
areas = {row["area_fips"]: row for row in qcew}
assert len(areas) == 762
for area, expected in {"US000": (1181, 23500, 1636), "48000": (68, 1728, 2181), "42000": (88, 2052, 1487)}.items():
    assert tuple(areas[area][name] for name in ("qtrly_estabs", "month3_emplvl", "avg_wkly_wage")) == expected, area
states, counties = {}, {}
for row in qcew:
    if row["agglvl_code"] == "58":
        states[row["area_fips"][:2]] = row["qtrly_estabs"]
    elif row["agglvl_code"] == "78":
        counties[row["area_fips"][:2]] = counties.get(row["area_fips"][:2], 0) + row["qtrly_estabs"]
assert states == counties and (len(states), sum(states.values())) == (41, 1183)
# BLS, price index of construction sand, gravel and crushed stone. The last four months are preliminary.
ppi = [tuple(row[name] for name in ("YEAR", "PERIOD", "VALUE", "FOOTNOTE_CODE")) for row in rows("adopt-ppi")]
assert ppi[:4] == [("2026", "M11", "563.250", "P"), ("2026", "M10", "563.105", "P"), ("2026", "M09", "562.974", "P"),
                   ("2026", "M08", "562.137", "P")]
assert [row[:3] for row in ppi if row[1] == "M13"] == [("2025", "M13", "526.841"), ("2024", "M13", "492.475")]
assert {row[3] for row in ppi[4:]} == {None}
stage = output("stage")
assert sorted(stage["staged"]) == sorted(["msha.mines", *(source for source, _ in accepted.values())]), stage
assert not stage["synthetic"] and stage["not_in_corpus"] == []
# No capture of these is a table that our readers can read: a web page, a refused request or a file of another form.
assert stage["missing"] == [
    "atri.costs", "doj_ftc.doc_1999_2492", "doj_ftc.doc_cemex_rinker", "doj_ftc.doc_nj_asphalt", "eia.diesel",
    "ia.dot_t203", "nc.deq_dot", "or.odot_dogami", "sc.scdot_qpl2", "sec.edgar", "sec.edgar.rule_1304",
    "sec.edgar.sk1304", "tceq.apo", "txdot.bids", "usgs.agg_ts", "wa.wsdot",
], stage["missing"]
built = output("corpus-build")["data"]
assert (built["synthetic"], built["real_only"], built["source_count"]) == (False, True, 10)
assert not output("claim-show")["synthetic"]

nation, permits, tons, permits_va, tons_va = output("claim-show")["data"]["claims"]
assert (nation["value"], nation["unit"], nation["counted"]) == ("10306", "count", "mine_id")
assert (nation["method"]["rows_total"], nation["method"]["rows_excluded"]) == (92167, 92167 - 10306)
codes = nation["method"]["by"]
assert (codes["142200"], codes["144200"], codes["324100"], codes["327400"]) == ("1906", "5523", "98", "70")
assert sum(map(int, codes.values())) == 10306
states = output("sum-of-states")["data"]
assert states["result"]["value"] == "10306" and states["result"]["method"]["by"] == codes
by_state = {claim["support"][0]: claim["value"] for claim in states["claims"]}
some = {"PA": "389", "TX": "798", "MN": "587", "WI": "578", "NY": "489", "MI": "434", "CA": "343", "VA": "153"}
assert len(by_state) == 55 and some.items() <= by_state.items(), by_state

assert (permits["method"]["rows_used"], tons["value"], tons["unit"]) == (898, "103947203", "source_ton_unverified")
# Two permits stand on two rows each, with different tons. So the 898 rows name 896 permits.
assert (permits["value"], permits["counted"]) == ("896", "permit"), permits
assert {"finding": "repeated_identifiers", "rows": 2} in permits["findings"], permits
differs = [found for found in tons["findings"] if found["finding"] == "printed_total_differs"]
assert len(differs) == 1 and "Potter" in differs[0]["table"], differs
assert [differs[0][name] for name in ("header_row", "row_sum", "printed", "difference")] == [
    974, "128800", "126800", "2000"], differs
assert (permits_va["method"]["rows_used"], permits_va["value"], tons_va["value"]) == (422, "422", "68927119")

quarries = output("quarry-jobs")["data"]["claims"]
assert [(claim["counted"], claim["support"], claim["value"]) for claim in quarries] == [
    ("establishment", ["US"], "1181"), ("job", ["US"], "23500"), ("job", ["TX"], "1728"), ("job", ["AL"], "821"),
    ("job", ["PA"], "2052"), ("job", ["48091"], "371")], quarries
assert {claim["period"] for claim in quarries} == {"2026-Q1"}
assert [claim["findings"] for claim in quarries] == [[{"finding": "territories_not_included"}]] * 2 + [[]] * 4

# USGS, crushed stone sold or used, read by eye from a picture of the page. It prints thousands of metric tons.
sold = output("stone-sold")["data"]["claims"]
assert [(*claim["support"], claim["period"], claim["value"]) for claim in sold] == [
    ("US", "2026-Q2", "413000000"), ("US", "2025", "1480000000"), ("AK", "2025", "485000"),
    ("TX", "2026-Q2", "46400000"), ("PA", "2026-Q2", "27400000"), ("MO", "2026-Q2", "23500000"),
    ("FL", "2026-Q2", "21200000"), ("OH", "2026-Q2", "21000000")], sold
assert {(claim["unit"], claim["method"]["printed_in"]) for claim in sold} == {("mt", "thousand_mt")}
estimate = {"finding": "estimated_by_publisher", "rounding": {"significant_digits": 3}}
states_only, unchecked, preliminary, later = ({"finding": name} for name in (
    "territories_not_included", "total_not_checked", "preliminary", "later_periods_in_file"))
assert [claim["findings"] for claim in sold] == [
    [states_only, estimate, unchecked], [states_only, later, estimate, unchecked], [later, estimate],
    *[[estimate]] * 5], sold
# The report's text calls these five the leading states and gives them 139 million together, before rounding.
assert output("stone-of-five")["data"]["result"]["value"] == "139500000"

# USGS, sand and gravel, read by eye from a picture of the page. All 50 states have a figure for 2025. They add up to
# 3 thousand tons less than the printed total, which rounding explains, so that total was checked.
assert output("adopt-gravel")["record"]["summary"]["report"]["rows_accepted"] == 50
gravel = output("gravel-sold")["data"]["claims"]
assert [(*claim["support"], claim["period"], claim["value"]) for claim in gravel] == [
    ("US", "2025", "923000000"), ("US", "2026-Q2", "261000000"), ("TX", "2026-Q2", "24700000"),
    ("TX", "2026-Q1", "25100000"), ("CA", "2025", "88300000"), ("MI", "2026-Q2", "10800000"),
    ("AL", "2025", "13200000")], gravel
assert [claim["findings"] for claim in gravel] == [
    [states_only, later, estimate], [states_only, estimate, unchecked], [estimate], [later, estimate],
    [later, estimate], [estimate], [later, estimate]], gravel
assert len(output("gravel-of-states")["data"]["claims"]) == 50
assert output("gravel-of-states")["data"]["result"]["value"] == "922997000"

# The same index as above, as claims in thousandths of a point. November was the newest month.
prices = output("stone-prices")["data"]["claims"]
assert [(claim["period"], claim["value"]) for claim in prices] == [
    ("2026-11", "563250"), ("2026-08", "562137"), ("2025", "526841"), ("2024", "492475")], prices
assert {(claim["unit"], claim["parts_per_unit"], claim["method"]["printed_in"]) for claim in prices} == {
    ("index", 1000, "points, 1982 = 100")}
estimate = {"finding": "estimated_by_publisher"}
assert [claim["findings"] for claim in prices] == [
    [preliminary, estimate], [preliminary, later, estimate], [later, estimate], [later, estimate]], prices
PY
echo "bd-019.07: the captured files matched; step log: $LOG"
