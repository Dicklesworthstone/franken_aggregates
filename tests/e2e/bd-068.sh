#!/usr/bin/env bash
# BD-068: the M0 whole-milestone collection, by the shipped `fquarry-verify` as the verifier's user (§46.3). It names
# files only: the rows come from the frozen tree, the stages and the verifier from the trust root, and the cut from the
# build manifest that describes the tree.
#
# BD068_TRUST_ROOT       the verifier's trust root, with every stage of the milestone
# BD068_SOURCE_TREE      an export of the frozen release cut
# BD068_MANIFEST         its build manifest
# BD068_VERIFIER_KEY     the public key (64 hex digits) that signed the stage receipts
# BD068_COLLECT_INPUT    {"receipts": [...]}: signed stage receipts, from `fquarry-verify bundle --stage-receipt`
# Optional: BD068_COLLECTION_RECEIPT_OUT (a new file), BD068_VERIFY_BIN, BD068_MILESTONE (M0).
# Exit: that of `fquarry-verify collect`; 5 when something named here is missing.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERIFY_BIN="${BD068_VERIFY_BIN:-${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/fquarry-verify}"
for name in BD068_TRUST_ROOT BD068_SOURCE_TREE BD068_MANIFEST BD068_VERIFIER_KEY BD068_COLLECT_INPUT; do
  [[ -n "${!name:-}" ]] || { echo "$name is not set (see the head of this script)" >&2; exit 5; }
done
[[ -x "$VERIFY_BIN" ]] || { echo "missing $VERIFY_BIN; build fquarry-verify first" >&2; exit 5; }

out=()
[[ -z "${BD068_COLLECTION_RECEIPT_OUT:-}" ]] || out=(--out "$BD068_COLLECTION_RECEIPT_OUT")
exec "$VERIFY_BIN" collect --milestone "${BD068_MILESTONE:-M0}" --trust "$BD068_TRUST_ROOT" \
  --source-tree "$BD068_SOURCE_TREE" --manifest "$BD068_MANIFEST" --verifier-key "$BD068_VERIFIER_KEY" \
  --input "$BD068_COLLECT_INPUT" ${out[@]+"${out[@]}"}
