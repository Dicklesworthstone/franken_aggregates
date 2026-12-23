#!/usr/bin/env bash
# BD-054, INT-SLICE-001 to 005 at M0 (§6.5). Each slice is a gate of its own. tests/e2e/lib/battery.sh runs it and
# describes the variables that choose the programs, the commit and the OS users.
#
# BD054_STORE is a store that `fquarry-ingest adopt` wrote, with the captured file that int-slice-001/cases.toml
# names. The producer's and the verifier's user have to be able to read it. Without it the script exits 5: no other
# file can stand in for it. BD054_OUT is a new folder for everything that the run writes.
#
# The cases are in crates/xtask/examples/int_slices_case.rs, their inputs in int-slice-00N/cases.toml and their
# answers in int-slice-00N/stage.json. Each log also has a step INT-SLICE-00N, which is `xtask slices` on that slice.
# A slice that fails does not stop the others. $OUT/dispositions.json then says of each slice, for this build, what
# was found, the verifier's receipt and the first link that failed.
#
# Needs xtask, fquarry-verify and the xtask example int_slices_case. The verifier runs no case program above 64 MiB,
# so build the example without debug information, for instance with --release.
# Exit 0: all five slices passed. 8: one did not. 5: it could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
stop() { echo "bd-054: $1" >&2; exit "${2:-5}"; }

STORE="$(realpath "${BD054_STORE:-/dev/null}")"
OUT="${BD054_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-054.XXXXXX")/out}"
RUN_ID="${BATTERY_RUN_ID:-bd-054-$(date -u +%Y%m%dT%H%M%SZ)}"
XTASK="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/xtask"
[[ -x "$XTASK" ]] || stop "missing $XTASK; build xtask first"
mkdir -p "$(dirname "$OUT")" && mkdir "$OUT" "$OUT/captured" || stop "$OUT is no new folder"

# The five runs share one export of the commit.
if [[ -z "${BATTERY_COMMIT:-}" ]]; then
  export BATTERY_COMMIT BATTERY_TREE="$OUT/tree"
  BATTERY_COMMIT="$(git rev-parse HEAD)"
  mkdir "$BATTERY_TREE"
  git archive "$BATTERY_COMMIT" | tar -x -C "$BATTERY_TREE"
fi

# What INT-SLICE-001 gets as --archives.
RECEIPT="$(python3 -I - "$STORE" "$OUT/captured/inputs.json" <<'PY'
import hashlib, json, pathlib, sys, tomllib
store, inputs = map(pathlib.Path, sys.argv[1:])
fixtures = pathlib.Path("crates/fquarry-verify/fixtures/known_answers")
given = tomllib.loads((fixtures / "int-slice-001/cases.toml").read_text())
source, receipt = given["source"], given["receipt_sha256"]
record = (store / "adoptions" / source / f"{receipt}.json").read_bytes()
inputs.write_text(json.dumps({"source_id": source, "receipt_sha256": receipt,
                              "adoption_sha256": hashlib.sha256(record).hexdigest()}, indent=1) + "\n")
print(receipt)
PY
)" || stop "BD054_STORE is no store with the captured file of int-slice-001/cases.toml"
ln -s "$STORE" "$OUT/captured/store"
CAPTURED=(--store "$STORE" --receipt "$RECEIPT")

"$XTASK" slices --root "$BATTERY_TREE" "${CAPTURED[@]}" >"$OUT/slices.json" 2>"$OUT/slices.err" ||
  [[ "$?" == 8 ]] || stop "\`xtask slices\` did not run: $(cat "$OUT/slices.err")"
BUILD_DIGEST="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["build_digest"])' \
  "$OUT/slices.json")" || stop "\`xtask slices\` named no build digest" 8

export BATTERY_CASE_DETAILS="slice_id=/report/slice_id link=/report/link build_digest=/report/build_digest
  disposition=/report/disposition"
export BATTERY_STEP_DETAILS="slice_id=/slices/0/slice_id link=/slices/0/first_failing_link build_digest=/build_digest
  disposition=/slices/0/disposition"
for number in 001 002 003 004 005; do
  export BATTERY_ARCHIVES="" BATTERY_OUT="$OUT/$number" BATTERY_RUN_ID="$RUN_ID-$number"
  # The steps of the bundle belong to no single link. battery.sh adds the verifier's disposition to them.
  export BATTERY_DETAILS="\"slice_id\":\"INT-SLICE-$number\",\"link\":null,\"build_digest\":\"$BUILD_DIGEST\""
  captured=()
  [[ "$number" != 001 ]] || BATTERY_ARCHIVES="$OUT/captured" captured=("${CAPTURED[@]}")
  status=0
  bash tests/e2e/lib/battery.sh run "int-slice-$number" int_slices_case "INT-SLICE-$number" \
    "$XTASK" slices --root "$BATTERY_TREE" ${captured[@]+"${captured[@]}"} --slice \
    >"$OUT/$number.out" 2>"$OUT/$number.err" || status=$?
  echo "$status" >"$OUT/$number.exit"
done

CUSTODY="one OS user"
[[ -z "${BATTERY_PRODUCER:-}" || -z "${BATTERY_VERIFIER:-}" || "$BATTERY_PRODUCER" == "$BATTERY_VERIFIER" ]] ||
  CUSTODY="$BATTERY_PRODUCER and $BATTERY_VERIFIER"
python3 -I - "$OUT" "$BATTERY_COMMIT" "$CUSTODY" <<'PY' || exit 8
import json, pathlib, sys
out, commit, custody = pathlib.Path(sys.argv[1]), *sys.argv[2:]
ran = json.loads((out / "slices.json").read_text())
passed = "PassSelfVerified" if custody == "one OS user" else "Pass"
slices = []
for own in ran["slices"]:
    number = own["slice_id"].removeprefix("INT-SLICE-")
    slices.append({"slice_id": own["slice_id"], "disposition": "Fail", "receipt_id": None,
                   "first_failing_link": own["first_failing_link"], "log": f"{number}/smoke_log.jsonl"})
    if (out / f"{number}.exit").read_text() != "0\n":
        slices[-1]["why"] = (out / f"{number}.err").read_text()[-600:]
    elif own["disposition"] == "PassSelfVerified" and own["negative_controls_passed"]:
        verdict = json.loads((out / number / "verify.out").read_text())["data"]["verdict"]
        slices[-1] |= {"disposition": passed, "receipt_id": verdict["Pass"]["independent_rerun"]}
found = {"commit": commit, "build_digest": ran["build_digest"], "custody": custody, "slices": slices}
(out / "dispositions.json").write_text(json.dumps(found, indent=1) + "\n")
for each in slices:
    print(each["slice_id"], each["disposition"], each["receipt_id"] or each.get("why") or each["first_failing_link"])
print(f"bd-054: {out / 'dispositions.json'} ({custody})")
sys.exit(0 if len(slices) == 5 and all(each["disposition"] == passed for each in slices) else 8)
PY
