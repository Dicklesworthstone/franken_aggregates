#!/usr/bin/env bash
# BD-066: which rows of franken-stack.lock do the M0 builds and runs admit? (GATE-SUB-STABLE-01, GATE-STACK-USE-01)
#
#   bd-066.sh here                 On each native target: build all that is needed (BD066_JOBS at a time, 1 by default),
#                                  run bd-010.sh, bd-011.sh and `native`, and print their evidence as a tar in base64.
#                                  A build worker that takes only cargo commands for its own target T runs it so:
#     cargo run --locked --target T --config 'target.T.runner=["bash","tests/e2e/bd-066.sh","here"]' -p xtask
#   bd-066.sh native DIR           The part of `here` after bd-010.sh, whose output directory DIR is: build the runtime
#                                  from the locked graph and run one ordinary command through every other required crate.
#   bd-066.sh evidence DIR LOG LOG Unpack what `here` printed on the two targets into the new folder DIR.
#   bd-066.sh                      Judge the lock by it: one battery for each gate. BATTERY_ARCHIVES is that DIR.
#
# `xtask e2e-log run` starts each native command and records what it saw. Each record names both Cargo.lock files as
# inputs, so evidence from another dependency set admits nothing.
# tests/e2e/lib/battery.sh runs the two batteries and describes the variables that choose the programs, the commit and
# the OS users. The cases are in crates/xtask/examples/stack_admission_case.rs and accept only evidence of the tree
# under test, their controls are in gate-sub-stable-01/cases.toml, and the answers in the stage.json of each gate.
# The nightly fallback needs a stable build that failed. If one did, `native` stops with exit 8 at `build`.
#
# The batteries need xtask, fquarry-verify and the xtask example stack_admission_case. `native` needs prebuilt binaries
# of this commit: XTASK_BIN, FQUARRY_BIN, FQUARRY_VERIFY_BIN, FQUARRY_SEALER_BIN and FQUARRY_INGEST_BIN, and
# examples/fcst_case of xtask in the folder of XTASK_BIN and FQUARRY_VERIFY_BIN: the battery of GATE-FCST-01 makes the
# signed bundle that `verify-bundle` checks.
# Exit 0: every step matched. 8: a step differed. 5: it could not start.
set -euo pipefail
umask 022 # Ubuntu's is 002, and the verifier refuses a case program, key folder or trust root that a group may write
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
MODE="${1:-}"
case "$MODE:$#" in
  :0 | here:1 | native:2 | evidence:4) ;;
  here:2) ;; # cargo adds the path of the program that it built to its runner's words
  *) echo "usage: bd-066.sh [here | native BD010_DIR | evidence NEW_DIR LOG LOG]" >&2; exit 5 ;;
esac

if [[ -z "$MODE" ]]; then
  [[ -f "${BATTERY_ARCHIVES:-}/inputs.json" ]] ||
    { echo "bd-066: BATTERY_ARCHIVES is no folder that \`evidence\` filled" >&2; exit 5; }
  RUN_ID="${BATTERY_RUN_ID:-bd-066-$(date -u +%Y%m%dT%H%M%SZ)}"
  OUT="${BATTERY_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-066.XXXXXX")/$RUN_ID}"
  [[ ! -e "$OUT" ]] || { echo "bd-066: output directory exists: $OUT" >&2; exit 5; }
  mkdir -p "$OUT" || exit 5
  BATTERY_CASE_DETAILS="found=/found"
  for field in target toolchain lock_digest graph_digest feature_union_digest runtime_package_ids receipt_id rows; do
    BATTERY_CASE_DETAILS+=" $field=/report/$field"
  done
  export BATTERY_CASE_DETAILS
  for gate in gate-sub-stable-01 gate-stack-use-01; do
    BATTERY_OUT="$OUT/$gate" BATTERY_RUN_ID="$RUN_ID-$gate" \
      bash tests/e2e/lib/battery.sh run "$gate" stack_admission_case
  done
  exit 0
fi

if [[ "$MODE" == evidence ]]; then
  python3 -I - "${@:2}" <<'PY' || exit 5
import base64, io, json, pathlib, sys, tarfile
folder, *logs = map(pathlib.Path, sys.argv[1:])
folder.mkdir()
for log in logs:
    packed = log.read_text(errors="replace").rpartition("--- evidence\n")[2].partition("--- end\n")[0]
    with tarfile.open(fileobj=io.BytesIO(base64.b64decode(packed)), mode="r:gz") as tar:
        target = json.load(tar.extractfile("native/graph.json"))["target_graphs"][0]["target"]
        (folder / target).mkdir()
        tar.extractall(folder / target, filter="data")
PY
  FILES=("$2"/*/*/*)
  python3 -I tests/e2e/lib/b3sum.py "${FILES[@]}" >"$2/digests" || exit 5
  python3 -I - "$2" "${FILES[@]}" <<'PY'
import json, pathlib, sys
folder, *files = map(pathlib.Path, sys.argv[1:])
digests = (folder / "digests").read_text().split()
listed = {str(file.relative_to(folder)): digest for file, digest in zip(files, digests, strict=True)}
(folder / "inputs.json").write_text(json.dumps({"files": listed}, indent=1) + "\n")
print(f"bd-066: {folder} holds the evidence of", ", ".join(sorted({name.split("/")[0] for name in listed})))
PY
  exit 0
fi

if [[ "$MODE" == here ]]; then
  OUT="$(mktemp -d /var/tmp/bd066.XXXXXX)" || exit 5
  # `native` runs a battery, whose derivation the Python 3.9 of macOS cannot read. A build worker's PATH may lack
  # Homebrew's, which then comes in alone, so that no other program changes.
  STAGES=crates/fquarry-verify/fixtures/known_answers/derive_stages.py
  reads_stages() { python3 -I -c 'import ast, sys, tomllib; ast.parse(open(sys.argv[1]).read())' "$STAGES"; }
  if ! reads_stages 2>/dev/null; then
    mkdir "$OUT/bin" && ln -s /opt/homebrew/bin/python3 "$OUT/bin" && PATH="$OUT/bin:$PATH"
    reads_stages || { echo "bd-066 here: this python3 cannot read $STAGES" >&2; exit 5; }
  fi
  build() { cargo build --quiet --locked -j "${BD066_JOBS:-1}" "$@" || exit 8; }
  build -p xtask -p fquarry-cli -p fquarry-verify -p fquarry-sealer
  build -p fquarry-runtime --bin fquarry-test-worker
  build -p xtask --example fcst_case
  build --release -p fquarry-runtime --example intake_schedules
  build --manifest-path ingest/Cargo.toml -p fquarry-ingest
  folder() { # the target folder of the workspace with this manifest
    cargo metadata --no-deps --format-version 1 --manifest-path "$1" |
      python3 -I -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])'
  }
  MAIN="$(folder Cargo.toml)" INGEST="$(folder ingest/Cargo.toml)" LAB=release/examples/intake_schedules
  export XTASK_BIN="$MAIN/debug/xtask" FQUARRY_BIN="$MAIN/debug/fquarry" FQUARRY_VERIFY_BIN="$MAIN/debug/fquarry-verify"
  export FQUARRY_SEALER_BIN="$MAIN/debug/fquarry-sealer" FQUARRY_INGEST_BIN="$INGEST/debug/fquarry-ingest"
  chmod go-w "$MAIN/debug/examples/fcst_case" # cargo keeps a program that it built under another umask
  # The stores need a file system with real locks. A worker's own TMPDIR may be on a network share.
  mkdir "$OUT/tmp" && export TMPDIR="$OUT/tmp"
  FAILED=()
  BD010_XTASK_BIN="$XTASK_BIN" BD010_FQUARRY_BIN="$FQUARRY_BIN" BD010_LAB_BIN="$MAIN/$LAB" \
    BD010_OUT_DIR="$OUT/intake" bash tests/e2e/bd-010.sh || FAILED+=(bd-010)
  BD011_XTASK_BIN="$XTASK_BIN" BD011_FQUARRY_BIN="$FQUARRY_BIN" BD011_LAB_BIN="$MAIN/$LAB" \
    BD011_WORKER_BIN="$MAIN/debug/fquarry-test-worker" BD011_OUT_DIR="$OUT/supervise" \
    bash tests/e2e/bd-011.sh || FAILED+=(bd-011)
  BD066_OUT_DIR="$OUT/native" bash tests/e2e/bd-066.sh native "$OUT/intake" || FAILED+=(native)
  [[ ${#FAILED[@]} == 0 ]] || { echo "bd-066 here: ${FAILED[*]} failed" >&2; exit 8; }
  echo "--- evidence"
  tar -cz -C "$OUT" intake/{smoke_log.jsonl,steps-before-witness.jsonl,normal.json} supervise/smoke_log.jsonl \
    native/{graph,candidate,witness}.json native/steps.jsonl | base64 | fold -w 120
  echo "--- end"
  exit 0
fi

for name in XTASK_BIN FQUARRY_BIN FQUARRY_VERIFY_BIN FQUARRY_SEALER_BIN FQUARRY_INGEST_BIN; do
  [[ "${!name:-}" == /* && -x "${!name}" ]] || {
    echo "bd-066: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  }
done
RUN_ID="${BD066_RUN_ID:-bd-066-native-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD066_OUT_DIR:-out/bd-066/$RUN_ID}"
[[ ! -e "$OUT" ]] || { echo "bd-066: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5
OUT="$(cd "$OUT" && pwd)"
LOG="$OUT/steps.jsonl"
ROSTER="crates/xtask/tests/fixtures/bd066_native_roster.json"
LOCKS=(--input lock=Cargo.lock --input ingest_lock=ingest/Cargo.lock)
"$XTASK_BIN" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8

# step NAME WORLD EXPECTED_EXIT REFUSAL|- [logger options...] -- COMMAND...
step() {
  local name="$1" world="$2" expected="$3" refusal="$4" options=()
  shift 4
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$refusal" == "-" ]] || options+=(--expect-refusal "$refusal")
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world "$world" \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" "${LOCKS[@]}" \
    --detail-json "$DETAIL" ${options[@]+"${options[@]}"} -- "$@" >"$OUT/$name.status" || {
    echo "$name differed: $(cat "$OUT/$name.status")" >&2
    tail -c 4000 "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  echo "$name: exit $expected ${refusal#-}"
}

INTAKE="$(cd "$2" && pwd)"
WORK="$OUT/work"
TARGET="$(rustc -vV | sed -n 's/^host: //p')" || exit 5
RUNNER=(--runner-kind "${BD066_RUNNER_KIND:-rch}" --runner-host "${BD066_RUNNER_HOST:-$(hostname -s)}")
"$XTASK_BIN" check-stack-use --target "$TARGET" "${RUNNER[@]}" >"$OUT/graph.json" || exit 8
# What each record repeats from the live graph of this target.
DETAIL="$(python3 -I -c 'import json,sys
graph = json.load(open(sys.argv[1]))["target_graphs"][0]
detail = {key: graph[key] for key in ("target", "toolchain", "lock_digest", "graph_digest", "feature_union_digest")}
print(json.dumps(detail | {"runtime_package_ids": len(graph["runtime_package_ids"])}))' "$OUT/graph.json")"
cp "$INTAKE/witness.json" "$OUT/witness.json"

step build Reality 0 - -- cargo build --locked -j 2 -p fquarry-runtime
step candidate Reality 0 - --detail-from-stdout status=/receipt/status \
  -- "$XTASK_BIN" check-stack-use --target "$TARGET" "${RUNNER[@]}" --candidate-receipt --build-status succeeded

# Fixtures: RFC 8032 test 1, a workbook and a JSON response with invented permits of 25 + 7 tons, a signed forecast
# tape and the signed bundle of a GATE-FCST-01 run (BD-020). That run names no commit, and one user plays all its
# parts, so its verdict says only that this verifier reads and reruns a bundle.
python3 -I - "$WORK" <<'PY'
import json, pathlib, sys, zipfile
work = pathlib.Path(sys.argv[1])
(work / "rfc8032.key").write_text("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60\n")
HEADER, ROWS = ("PERMIT_ID", "TONS", "NAME"), (("P1", 25, "Invented Pit"), ("P2", 7, "Invented Bank"))
def cell(at, value):
    if isinstance(value, int):
        return f'<c r="{at}"><v>{value}</v></c>'
    return f'<c r="{at}" t="inlineStr"><is><t>{value}</t></is></c>'
body = "".join(f'<row r="{n}">' + "".join(cell(f"{'ABC'[i]}{n}", v) for i, v in enumerate(row)) + "</row>"
               for n, row in enumerate((HEADER, *ROWS), 1))
MAIN = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml"
parts = {
    "[Content_Types].xml": f'<Types xmlns="{PACKAGE}/content-types"><Default Extension="rels" '
    'ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
    f'<Override PartName="/xl/workbook.xml" ContentType="{TYPE}.sheet.main+xml"/>'
    f'<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{TYPE}.worksheet+xml"/></Types>',
    "_rels/.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="book" '
    f'Type="{OFFICE}/officeDocument" Target="xl/workbook.xml"/></Relationships>',
    "xl/workbook.xml": f'<workbook xmlns="{MAIN}" xmlns:r="{OFFICE}"><sheets>'
    '<sheet name="2025" sheetId="1" r:id="sheet"/></sheets></workbook>',
    "xl/_rels/workbook.xml.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="sheet" '
    f'Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
    "xl/worksheets/sheet1.xml": f'<worksheet xmlns="{MAIN}"><sheetData>{body}</sheetData></worksheet>',
}
with zipfile.ZipFile(work / "permits.xlsx", "x", zipfile.ZIP_DEFLATED) as archive:
    for path, content in parts.items():
        archive.writestr(path, content)
(work / "workbook-table.json").write_text(json.dumps({
    "sheet": "2025", "header_row": 1, "first_data_row": 2, "last_data_row": 3,
    "columns": [{"column": c, "expected_header": h, "output_header": h} for c, h in zip("ABC", HEADER)]}))
fields = ("id", "value", "note")
(work / "permits.json").write_text(json.dumps({"records": [dict(zip(fields, row)) for row in ROWS]}))
(work / "json-table.json").write_text(json.dumps({"pointer": "/records", "shape": "record_array",
    "columns": [{"field": f, "output_header": h} for f, h in zip(fields, HEADER)]}))
PY
BIN_DIR="$(dirname "$XTASK_BIN")"
BATTERY_BIN_DIR="$BIN_DIR" BATTERY_COMMIT="$(printf '0%.0s' {1..40})" BATTERY_TREE="$PWD" \
  BATTERY_OUT="$WORK/battery" bash tests/e2e/lib/battery.sh run gate-fcst-01 fcst_case >"$OUT/battery.out" || exit 8
"$BIN_DIR/examples/fcst_case" tapes "$PWD" "$WORK/tapes" || exit 8
INTAKE_RUN="$(python3 -I -c 'import json,sys
print(json.loads(open(sys.argv[1]).readline())["run_id"])' "$INTAKE/smoke_log.jsonl")"
TAPE="$WORK/tapes/p1-resolved/tape" OPPORTUNITY=opp.bls.wpu1321.2026-12

step step-log Reality 0 - --input "log=$INTAKE/smoke_log.jsonl" \
  -- "$XTASK_BIN" e2e-log check --log "$INTAKE/smoke_log.jsonl" --run-id "$INTAKE_RUN" --require-observed \
  --roster crates/fquarry-runtime/tests/fixtures/bd010_roster.json
step commitment-log Reality 0 - --input log=registries/commitment_log.jsonl -- "$XTASK_BIN" time-witness check-log \
  --log registries/commitment_log.jsonl --witness-config registries/witness_trust.json
step refusal-registry Reality 0 - --input registry=registries/refusals.toml \
  -- "$XTASK_BIN" registry-check --registry registries/refusals.toml
step licence-digests Reality 0 - --input licence=LICENSE -- "$XTASK_BIN" check-rider resolve \
  --registry registries/rider_dispositions.toml --license-file LICENSE --stack-lock franken-stack.lock
step sealer-digests Sim 0 - -- "$FQUARRY_SEALER_BIN" fixture-digests
step sealer-key Sim 0 - -- "$FQUARRY_SEALER_BIN" pubkey --signing-key "$WORK/rfc8032.key"
step forecast-register Replay 0 - -- "$FQUARRY_BIN" forecast register --opportunity "$OPPORTUNITY" \
  --dist "$TAPE/commitments/$OPPORTUNITY/distribution.bin" --baseline seasonal_persistence_v1 \
  --tape-dir "$TAPE" --witness-config "$WORK/tapes/trust.json" --json
step verify-bundle Replay 0 - -- env -i "$FQUARRY_VERIFY_BIN" bundle --trust "$WORK/battery/verifier/trust.json" \
  --source-tree "$PWD" --json "$WORK/battery/producer/bundle.json"
step workbook Replay 0 - -- "$FQUARRY_BIN" data quarantine --file "$WORK/permits.xlsx" \
  --workbook-table "$WORK/workbook-table.json" --dialect pa_dep_im_xlsx_v1 --source pa.dep_im \
  --worker-bin "$FQUARRY_INGEST_BIN" --emit-report --check-pii --json
step json Replay 0 - -- "$FQUARRY_BIN" data quarantine --file "$WORK/permits.json" \
  --json-table "$WORK/json-table.json" --dialect sec_edgar_json_v1 --source sec.edgar \
  --worker-bin "$FQUARRY_INGEST_BIN" --emit-report --check-pii --json
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
public = (out / "sealer-key.json").read_text().strip()
assert public == "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a", "RFC 8032 test 1"
for name in ("workbook", "json"):
    assert json.loads((out / f"{name}.json").read_bytes())["data"]["accepted_tons_sum"] == "32", name
PY
TAIL="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["record_digest"])' "$OUT/json.status")"
"$XTASK_BIN" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" \
  --require-observed >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }
echo "bd-066 native on $TARGET: every step matched; evidence in $OUT"
