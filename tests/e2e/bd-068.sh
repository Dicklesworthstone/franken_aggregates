#!/usr/bin/env bash
# BD-068: the M0 whole-milestone collection, by the shipped `fquarry-verify` as the verifier's user (§46.3). Its log has
# a step for each row of the frozen roster. This script names files only: the rows come from the frozen tree, the
# stages and the verifier from the trust root, and the cut from the build manifest that describes the tree.
#
# BD068_TRUST_ROOT       the verifier's trust root, with every stage of the milestone
# BD068_SOURCE_TREE      an export of the frozen release cut
# BD068_MANIFEST         its build manifest
# BD068_VERIFIER_KEY     the public key (64 hex digits) that signed the stage receipts
# BD068_SIGNING_KEY      its key file, in a folder that nobody else may write
# BD068_COLLECT_INPUT    {"receipts": [...], "bootstrap_logs": {"BD-001": "...", ...}}: signed stage receipts, from
#                        `fquarry-verify bundle --stage-receipt`, and the text of each log that
#                        registries/bootstrap_logs.json of the tree names
# BD068_OUT              a new folder for the log and the receipts
# Optional: BD068_BOOTSTRAP_BUNDLES, a folder of NAME.json: the sealed bundles of the beads that precede the verifier,
# which are rerun and get their receipts here (§47). BD068_BIN_DIR, with xtask and fquarry-verify. BD068_MILESTONE (M0).
# Exit 0: collection.signed.json is in BD068_OUT. 5: something named here is missing. Otherwise the exit and the answer
# of `fquarry-verify collect`, which says what to reproduce and what stays valid; nothing is signed then.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=tests/e2e/lib/milestone.sh
. "$HERE/lib/milestone.sh"
prepare "${BD068_BIN_DIR:-${CARGO_TARGET_DIR:-$HERE/../../target}/debug}" "${BD068_OUT:-}" BD068_OUT BD068_TRUST_ROOT \
  BD068_SOURCE_TREE BD068_MANIFEST BD068_VERIFIER_KEY BD068_SIGNING_KEY BD068_COLLECT_INPUT
BUNDLES=()
if [[ -n "${BD068_BOOTSTRAP_BUNDLES:-}" ]]; then
  BUNDLES=("$BD068_BOOTSTRAP_BUNDLES"/*.json)
  [[ -f "${BUNDLES[0]}" ]] || { echo "no bundle in $BD068_BOOTSTRAP_BUNDLES" >&2; exit 5; }
fi
COLLECT=("$VERIFY_BIN" collect --milestone "${BD068_MILESTONE:-M0}" --trust "$BD068_TRUST_ROOT"
  --source-tree "$BD068_SOURCE_TREE" --manifest "$BD068_MANIFEST" --verifier-key "$BD068_VERIFIER_KEY")
WHOLE=("${COLLECT[@]}" --input "$BD068_COLLECT_INPUT")
"${WHOLE[@]}" --only roster >"$OUT/roster.json" || held "the roster"

# rows_with INPUT [SIGNED_RECEIPT...]: add the receipts to the input as $OUT/given.json, and write the rows: the exits
# in roster order, then the optional ones.
rows_with() {
  python3 -I - "$HERE/lib" "$OUT" "$@" <<'PY'
import json, sys
from pathlib import Path
sys.dont_write_bytecode = True
library, out, given, *signed = sys.argv[1:]
sys.path.append(library)
from b3sum import blake3_hex


def digest(value):
    return blake3_hex(json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode())


out, given = Path(out), json.loads(Path(given).read_text())
given["receipts"] += [json.loads(Path(path).read_text()) for path in signed]
(out / "given.json").write_text(json.dumps(given, ensure_ascii=False))
with open(out / "rows", "w") as file:
    for row in sorted(json.loads((out / "roster.json").read_text())["input_slots"],
                      key=lambda row: row["treatment"] != "exit"):
        stages = [*row["stages"], *filter(None, [row["fallback"].get("stage")])]
        stages = {stage["registered_stage"] for stage in stages}
        own = [receipt for receipt in given["receipts"] if receipt["registered_stage"] in stages]
        details = {"case_id": row["stage_key"], "expected_digest": digest(row), "inputs_digest": digest(own),
                   "receipt_id": ", ".join(receipt["receipt_id"] for receipt in own) or None}
        print(f'{row["gate"]}.{row["stage_key"][:12]}', row["stage_key"], json.dumps(details), sep="\t", file=file)
PY
}
rows_with "$BD068_COLLECT_INPUT" || held "the input"
GIVEN="$("$XTASK" check-rider blake3 --file "$OUT/given.json")"

{
  printf '%s\n' record-cut freeze-roster check-bootstrap-logs
  for bundle in ${BUNDLES[@]+"${BUNDLES[@]}"}; do
    name="$(basename "$bundle" .json)"
    printf '%s\n' "rerun-$name" "sign-$name"
  done
  cut -f1 "$OUT/rows"
  printf '%s\n' collection sign-collection-receipt
} >"$OUT/step-names"
begin <"$OUT/step-names"
plain record-cut -- "${WHOLE[@]}" --only cut
plain freeze-roster -- "${WHOLE[@]}" --only roster
plain check-bootstrap-logs -- "${WHOLE[@]}" --only bootstrap-logs

SIGNED=()
for bundle in ${BUNDLES[@]+"${BUNDLES[@]}"}; do
  name="$(basename "$bundle" .json)"
  mkdir -p "$OUT/issued"
  digest="$("$XTASK" check-rider blake3 --file "$bundle")"
  step "rerun-$name" "{\"case_id\":\"$name\",\"expected_digest\":null,\"inputs_digest\":\"$digest\"}" \
    --input "bundle=$bundle" --output "receipt=$OUT/issued/$name.json" \
    --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun -- env -i "$VERIFY_BIN" bundle \
    --trust "$BD068_TRUST_ROOT" --source-tree "$BD068_SOURCE_TREE" --stage-receipt "$OUT/issued/$name.json" --json \
    "$bundle"
  SIGNED+=("$OUT/issued/$name.signed.json")
  plain "sign-$name" --output "receipt=$OUT/issued/$name.signed.json" -- "$XTASK" sign-collection-receipt \
    --key "$BD068_SIGNING_KEY" --input "$OUT/issued/$name.json" --out "$OUT/issued/$name.signed.json" --json
  # Now, so that a later bundle that fails is reported next to the stages that already stand.
  rows_with "$BD068_COLLECT_INPUT" "${SIGNED[@]}" || held "the input"
  GIVEN="$("$XTASK" check-rider blake3 --file "$OUT/given.json")"
  WHOLE=("${COLLECT[@]}" --input "$OUT/given.json")
done
WHOLE=("${COLLECT[@]}" --input "$OUT/given.json")

rows "$OUT/rows"
seal collection "$BD068_SIGNING_KEY"
