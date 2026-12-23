#!/usr/bin/env bash
# BD-066: which rows of franken-stack.lock do the M0 builds and runs admit? (GATE-SUB-STABLE-01, GATE-STACK-USE-01)
#
#   bd-066.sh native DIR           On each native target, after bd-010.sh: build the runtime from the locked graph and
#                                  run one ordinary command through every other required crate of the lock.
#                                  DIR is the output directory of that bd-010.sh run, with its runtime witness.
#   bd-066.sh admit AARCH64 X86_64 On any machine: judge the lock against the two output directories of `native`.
#   bd-066.sh here                 On each native target: build all that is needed (BD066_JOBS at a time, 1 by default),
#                                  run bd-010.sh, bd-011.sh and `native`, and print their evidence as a tar in base64.
#                                  A build worker that takes only cargo commands for its own target T runs it so:
#     cargo run --locked --target T --config 'target.T.runner=["bash","tests/e2e/bd-066.sh","here"]' -p xtask
#
# `xtask e2e-log run` starts each command and records what it saw. Each native step names both Cargo.lock files as
# inputs, so evidence from another dependency set admits nothing. The admission extracts the graphs from this tree.
# The nightly fallback needs a stable build that failed. If one did, `native` stops with exit 8 and says so.
#
# Needs prebuilt binaries of this commit: XTASK_BIN in both modes; for `native` also FQUARRY_BIN, FQUARRY_VERIFY_BIN,
# FQUARRY_SEALER_BIN and FQUARRY_INGEST_BIN, and examples/fcst_case of xtask in the folder of XTASK_BIN and
# FQUARRY_VERIFY_BIN: the battery of GATE-FCST-01 makes the signed bundle that `verify-bundle` checks.
# Exit 0: every step matched, which is the producer's own check and no gate Pass. 8: a step differed. 5: no start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
MODE="${1:-}"
if [[ "$MODE" == here ]]; then
  OUT="$(mktemp -d /var/tmp/bd066.XXXXXX)" || exit 5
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
  FAILED=()
  BD010_XTASK_BIN="$XTASK_BIN" BD010_FQUARRY_BIN="$FQUARRY_BIN" BD010_LAB_BIN="$MAIN/$LAB" \
    BD010_OUT_DIR="$OUT/intake" bash tests/e2e/bd-010.sh || FAILED+=(bd-010)
  BD011_XTASK_BIN="$XTASK_BIN" BD011_FQUARRY_BIN="$FQUARRY_BIN" BD011_LAB_BIN="$MAIN/$LAB" \
    BD011_WORKER_BIN="$MAIN/debug/fquarry-test-worker" BD011_OUT_DIR="$OUT/supervise" \
    bash tests/e2e/bd-011.sh || FAILED+=(bd-011)
  BD066_OUT_DIR="$OUT/native" bash tests/e2e/bd-066.sh native "$OUT/intake" || FAILED+=(native)
  [[ ${#FAILED[@]} == 0 ]] || { echo "bd-066 here: ${FAILED[*]} failed" >&2; exit 8; }
  echo "--- evidence"
  tar -cz -C "$OUT" intake/smoke_log.jsonl supervise/smoke_log.jsonl \
    native/{graph,candidate,witness,summary}.json native/steps.jsonl | base64 | fold -w 120
  echo "--- end"
  exit 0
fi
NEEDED=(XTASK_BIN)
case "$MODE:$#" in
  native:2) NEEDED+=(FQUARRY_BIN FQUARRY_VERIFY_BIN FQUARRY_SEALER_BIN FQUARRY_INGEST_BIN) ;;
  admit:3) ;;
  *) echo "usage: bd-066.sh native BD010_DIR | admit AARCH64_DIR X86_64_DIR | here" >&2; exit 5 ;;
esac
for name in "${NEEDED[@]}"; do
  [[ "${!name:-}" == /* && -x "${!name}" ]] || {
    echo "bd-066: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  }
done
RUN_ID="${BD066_RUN_ID:-bd-066-$MODE-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD066_OUT_DIR:-out/bd-066/$RUN_ID}"
[[ ! -e "$OUT" ]] || { echo "bd-066: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5
OUT="$(cd "$OUT" && pwd)"
LOG="$OUT/steps.jsonl"
ROSTER="crates/xtask/tests/fixtures/bd066_${MODE}_roster.json"
LOCKS=(--input lock=Cargo.lock --input ingest_lock=ingest/Cargo.lock)
DETAIL='{}'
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
    --detail-json "$DETAIL" "${options[@]}" -- "$@" >"$OUT/$name.status" || {
    echo "$name differed: $(cat "$OUT/$name.status")" >&2
    tail -c 4000 "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  echo "$name: exit $expected ${refusal#-}"
}

# details GRAPH_JSON [KEY=VALUE...]: what the records of one target repeat from its live graph
details() {
  python3 -I -c 'import json,sys
graph = json.load(open(sys.argv[1]))["target_graphs"][0]
detail = {key: graph[key] for key in ("target", "toolchain", "lock_digest", "graph_digest", "feature_union_digest")}
detail["runtime_package_ids"] = len(graph["runtime_package_ids"])
print(json.dumps(detail | dict(pair.split("=", 1) for pair in sys.argv[2:])))' "$@"
}

# finish: check the log, and write what `admit` needs to find each record again
finish() {
  local tail
  tail="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["record_digest"])' "$OUT/$1.status")"
  "$XTASK_BIN" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$tail" \
    --require-observed >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }
  python3 -I - "$OUT" "$RUN_ID" "$tail" <<'PY'
import json, pathlib, sys
out, run_id, tail = pathlib.Path(sys.argv[1]), *sys.argv[2:]
digests = {path.stem: json.loads(path.read_bytes())["record_digest"] for path in out.glob("*.status")}
(out / "summary.json").write_text(json.dumps({"run_id": run_id, "tail": tail, "record_digests": digests}))
PY
}

if [[ "$MODE" == native ]]; then
  INTAKE="$(cd "$2" && pwd)"
  WORK="$OUT/work"
  TARGET="$(rustc -vV | sed -n 's/^host: //p')" || exit 5
  RUNNER=(--runner-kind "${BD066_RUNNER_KIND:-rch}" --runner-host "${BD066_RUNNER_HOST:-$(hostname -s)}")
  "$XTASK_BIN" check-stack-use --target "$TARGET" "${RUNNER[@]}" >"$OUT/graph.json" || exit 8
  DETAIL="$(details "$OUT/graph.json")"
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
  finish json
  echo "bd-066 native on $TARGET: every step matched; evidence in $OUT"
  exit 0
fi

AARCH64="$(cd "$2" && pwd)"
X86_64="$(cd "$3" && pwd)"
step load-lock Reality 0 - --input stack=franken-stack.lock --output "rows=$OUT/load-lock.json" -- python3 -I -c \
  'import json, sys, tomllib; json.dump(tomllib.load(open("franken-stack.lock", "rb")), sys.stdout)'

native_log() { # STEP DIR: check the native log again, from its first record to the last one it reported
  local run_id tail
  IFS=' ' read -r run_id tail <<<"$(python3 -I -c 'import json,sys
found = json.load(open(sys.argv[1])); print(found["run_id"], found["tail"])' "$2/summary.json")"
  DETAIL="$(details "$2/graph.json")"
  step "$1" Reality 0 - --input "log=$2/steps.jsonl" -- "$XTASK_BIN" e2e-log check --log "$2/steps.jsonl" \
    --roster crates/xtask/tests/fixtures/bd066_native_roster.json --run-id "$run_id" --expect-tail "$tail" \
    --require-observed
}
live() { # STEP DIR TARGET [witness]: the live graph of a target, and whether the witness from there is for it
  local host options=()
  host="$(python3 -I -c 'import json,sys
print(json.load(open(sys.argv[1]))["target_graphs"][0]["runner"]["host"])' "$2/graph.json")"
  DETAIL="$(details "$2/graph.json")"
  if [[ "${4:-}" == witness ]]; then
    options=(--check-witness "$2/witness.json")
    DETAIL="$(details "$2/graph.json" "receipt_id=$(python3 -I -c 'import json,sys
print(json.load(open(sys.argv[1]))["receipt_id"])' "$2/witness.json")")"
  fi
  step "$1" Reality 0 - --input "evidence=$2/graph.json" \
    --detail-from-stdout live_features=/target_graphs/0/feature_union_digest \
    -- "$XTASK_BIN" check-stack-use --target "$3" --runner-kind "${BD066_RUNNER_KIND:-rch}" --runner-host "$host" \
    "${options[@]}"
}
native_log build-stable-aarch64 "$AARCH64"
native_log build-stable-x86_64 "$X86_64"
live feature-union "$AARCH64" aarch64-apple-darwin
live match-witness-aarch64 "$AARCH64" aarch64-apple-darwin witness
live match-witness-x86_64 "$X86_64" x86_64-unknown-linux-gnu witness
live check-stack-use "$X86_64" x86_64-unknown-linux-gnu

# The admission input, and one copy with one fault for each negative control.
python3 -I - "$OUT" "$AARCH64" "$X86_64" <<'PY'
import copy, json, pathlib, sys
out, *natives = map(pathlib.Path, sys.argv[1:])
def load(path):
    return json.loads(path.read_bytes())
receipts = [load(native / "candidate.json")["receipt"] for native in natives]
steps = load(natives[1] / "summary.json")["record_digests"]
CITED = {
    "fquarry-wire:blake3": "step-log", "fquarry-wire:sha2": "commitment-log", "fquarry-core:toml": "refusal-registry",
    "xtask:sha2": "licence-digests", "xtask:ed25519-dalek": "commitment-log",
    "fquarry-sealer:blake3": "sealer-digests", "fquarry-sealer:ed25519-dalek": "sealer-key",
    "fquarry-ledger:ed25519-dalek": "forecast-register", "fquarry-verify:blake3": "verify-bundle",
    "fquarry-verify:ed25519-dalek": "verify-bundle", "fquarry-ingest:zip": "workbook",
    "fquarry-ingest:roxmltree": "workbook", "fquarry-ingest:serde_json": "json",
}
good = {
    "lock": load(out / "load-lock.json"),
    "stable_receipts": receipts,
    "stable_witnesses": [load(native / "witness.json") for native in natives],
    "row_evidence": [{"row_id": row, "behavior_witness": f"step:{steps[step]}"} for row, step in CITED.items()],
    "step_logs": [(native / "steps.jsonl").read_text() for native in natives],
    "registered_runner_hosts": sorted({receipt["runner"]["host"] for receipt in receipts}),
}
def write(name, change=lambda case: None):
    case = copy.deepcopy(good)
    change(case)
    (out / "work" / f"{name}.json").write_text(json.dumps(case))
def other_graph(case):
    case["stable_witnesses"][1]["graph"] = "0" * 64
def no_witness(case):
    case["stable_witnesses"] = []
def feature_drift(case):
    case["stable_receipts"][1]["target_graph"]["feature_union"]["asupersync"].append("simd-intrinsics")
def two_runtimes(case):
    ids = case["stable_receipts"][1]["target_graph"]["runtime_package_ids"]
    ids.append(ids[0].replace("@0.7.0", "@0.6.0"))
def short_pin(case):
    row = next(r for r in case["lock"]["records"] if r["pin"]["locator"].endswith("#asupersync"))
    row["pin"]["commit_or_version"] = "0.7"
def fallback_without_witness(case):
    case["nightly_fallback_receipts"] = copy.deepcopy(case["stable_receipts"])
    for receipt in case["nightly_fallback_receipts"]:
        receipt["toolchain"]["channel"] = "nightly-2026-08-31"
    case["stable_receipts"][1]["status"] = {"Failed": {"reason": "planted for this control"}}
def unregistered_runner(case):
    case["registered_runner_hosts"] = ["another-host"]
write("admit-rows")
for control in (other_graph, no_witness, feature_drift, two_runtimes, short_pin, fallback_without_witness,
                unregistered_runner):
    write("nc-" + control.__name__.replace("_", "-"), control)
PY
DETAIL="$(details "$X86_64/graph.json")"
RUNNER=(--runner-kind "${BD066_RUNNER_KIND:-rch}" --runner-host "$(hostname -s)")
admission() { # STEP EXIT REFUSAL [logger options...]
  step "$1" Reality "$2" "$3" --input "case=$OUT/work/$1.json" "${@:4}" \
    -- "$XTASK_BIN" check-stack-use "${RUNNER[@]}" --admit-input "$OUT/work/$1.json"
}
admission admit-rows 0 - --detail-from-stdout decisions=/gate_stack_use_01/decisions \
  --detail-from-stdout receipt_ids=/gate_sub_stable_01/matched_witness_ids
CONTROLS=(other-graph no-witness feature-drift two-runtimes short-pin fallback-without-witness unregistered-runner)
for control in "${CONTROLS[@]}"; do
  admission "nc-$control" 8 FQUARRY-REF-530
done

# What the outputs must say, written by hand from the bead and the lock.
python3 -I - "$OUT" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
def report(step):
    return json.loads((out / f"{step}.json").read_bytes())
gates = report("admit-rows")
stable, use = gates["gate_sub_stable_01"], gates["gate_stack_use_01"]
assert sorted(stable["matched_targets"]) == ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"]
states = {decision["row_id"]: next(iter(decision["state"])) for decision in use["decisions"]}
narrowed = {"fquarry-core:franken-kernel", "fquarry-core:franken-evidence", "fquarry-core:franken-decision",
            "fquarry-ingest:fsqlite"}
assert {row for row, state in states.items() if state != "Admitted"} == narrowed, states
assert len(states) == 18, states
assert all(decision["plan_evidence_bundle"] is None for decision in use["decisions"])
assert use["archive_check_gate"] == "GATE-VERIFY-04"
WHY = {
    "nc-other-graph": "witness graph digest", "nc-no-witness": "without matching INT-AS-001 RuntimeWitness",
    "nc-feature-drift": "asupersync feature `simd-intrinsics`", "nc-two-runtimes": "resolved 2 runtime package IDs",
    "nc-short-pin": "abbreviated or unpinned commit/version `0.7`",
    "nc-fallback-without-witness": "without matching INT-AS-001 RuntimeWitness",
    "nc-unregistered-runner": "not in the registered verification runner allowlist",
}
for step, reason in WHY.items():
    found = report(step)
    said = [v["detail"] for gate in ("gate_sub_stable_01", "gate_stack_use_01") for v in found[gate]["violations"]]
    assert any(reason in detail for detail in said), (step, said)
PY
finish "nc-${CONTROLS[-1]}"
cp "$LOG" "$OUT/smoke_log.jsonl"
echo "bd-066: both stable targets matched, so the nightly fallback was not run; smoke log $OUT/smoke_log.jsonl"
