#!/usr/bin/env bash
# BD-025: the M0 milestone receipt, assembled by the shipped `fquarry-verify` from the signed collection receipt
# (§46.3). Its log has a step for each required exit, which come from `registries/scope.toml` of the frozen tree. It
# issues no verdict on any stage.
#
# BD025_SOURCE_TREE      an export of the frozen release cut
# BD025_MANIFEST         its build manifest
# BD025_VERIFIER_KEY     the public key (64 hex digits) that signed the collection receipt
# BD025_SIGNING_KEY      its key file, in a folder that nobody else may write
# BD025_ASSEMBLE_INPUT   {"collection_receipt": ..., "statement": ...}: what bd-068.sh signed, and what a person states
#                        about the milestone (§6.6; the fields are those of `CapabilityStatement`)
# BD025_OUT              a new folder for the log and the receipts
# Optional: BD025_BIN_DIR, with xtask and fquarry-verify. BD025_MILESTONE (M0).
# Exit 0: milestone.signed.json is in BD025_OUT. 5: something named here is missing. Otherwise the exit and the answer
# of `fquarry-verify assemble`; nothing is signed then.
set -euo pipefail
umask 077
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=tests/e2e/lib/milestone.sh
. "$HERE/lib/milestone.sh"
prepare "${BD025_BIN_DIR:-${CARGO_TARGET_DIR:-$HERE/../../target}/debug}" "${BD025_OUT:-}" BD025_OUT \
  BD025_SOURCE_TREE BD025_MANIFEST BD025_VERIFIER_KEY BD025_SIGNING_KEY BD025_ASSEMBLE_INPUT
WHOLE=("$VERIFY_BIN" assemble --milestone "${BD025_MILESTONE:-M0}" --source-tree "$BD025_SOURCE_TREE"
  --manifest "$BD025_MANIFEST" --verifier-key "$BD025_VERIFIER_KEY" --input "$BD025_ASSEMBLE_INPUT")

# The first row is the collector's own, which the collection receipt fills; the others follow in roster order.
python3 -I - "$HERE/lib" "$BD025_SOURCE_TREE/registries" "$BD025_ASSEMBLE_INPUT" >"$OUT/rows" <<'PY' || held "the input"
import json, sys, tomllib
from pathlib import Path
sys.dont_write_bytecode = True
library, registries, given = sys.argv[1:]
sys.path.append(library)
from b3sum import blake3_hex


def digest(value):
    return blake3_hex(json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode())


required = tomllib.loads(Path(registries, "scope.toml").read_text())["required_exit_stages"]
gates = {row["stage_key"]: row["gate"]
         for row in tomllib.loads(Path(registries, "stage_designs.toml").read_text())["stages"]}
collection = json.loads(Path(given).read_text())["collection_receipt"]
own, whole = collection["collector_output_stage"] or "none", digest(collection)
details = {"case_id": own, "expected_digest": None, "inputs_digest": whole, "receipt_id": whole}
print("check-collection-receipt", own, json.dumps(details), sep="\t")
records = {record["stage_key"]: record for record in collection["stage_records"]}
for key in sorted(set(required) - {own}):
    record = records.get(key)
    outcome = record["outcome"] if record else {}
    receipts = [*outcome.get("receipt_ids", []),
                *(outcome[name] for name in ("failed_verdict_receipt_id", "narrow_receipt_id") if name in outcome)]
    details = {"case_id": key, "expected_digest": record and digest(record), "inputs_digest": whole,
               "receipt_id": ", ".join(receipts) or None}
    print(f"{gates[key]}.{key[:12]}", key, json.dumps(details), sep="\t")
PY
GIVEN="$("$XTASK" check-rider blake3 --file "$BD025_ASSEMBLE_INPUT")"

{
  echo record-cut
  cut -f1 "$OUT/rows"
  printf '%s\n' delivered-capabilities milestone sign-milestone-receipt
} >"$OUT/step-names"
begin <"$OUT/step-names"
plain record-cut -- "${WHOLE[@]}" --only cut
rows "$OUT/rows"
plain delivered-capabilities -- "${WHOLE[@]}" --only capabilities
seal milestone "$BD025_SIGNING_KEY"
