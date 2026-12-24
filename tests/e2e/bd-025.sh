#!/usr/bin/env bash
# BD-025: the M0 milestone bundle, assembled by the shipped `fquarry-verify` from the signed collection receipt (§46.3).
# The required exits come from `registries/scope.toml` of the frozen tree. It issues no verdict on any stage.
#
# BD025_SOURCE_TREE      an export of the frozen release cut
# BD025_MANIFEST         its build manifest
# BD025_VERIFIER_KEY     the public key (64 hex digits) that signed the collection receipt
# BD025_ASSEMBLE_INPUT   {"collection_receipt": ..., "delivered_capabilities": ...}
# Optional: BD025_MILESTONE_RECEIPT_OUT (a new file), BD025_VERIFY_BIN, BD025_MILESTONE (M0).
# Exit: that of `fquarry-verify assemble`; 5 when something named here is missing.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
VERIFY_BIN="${BD025_VERIFY_BIN:-${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/fquarry-verify}"
for name in BD025_SOURCE_TREE BD025_MANIFEST BD025_VERIFIER_KEY BD025_ASSEMBLE_INPUT; do
  [[ -n "${!name:-}" ]] || { echo "$name is not set (see the head of this script)" >&2; exit 5; }
done
[[ -x "$VERIFY_BIN" ]] || { echo "missing $VERIFY_BIN; build fquarry-verify first" >&2; exit 5; }

out=()
[[ -z "${BD025_MILESTONE_RECEIPT_OUT:-}" ]] || out=(--out "$BD025_MILESTONE_RECEIPT_OUT")
exec "$VERIFY_BIN" assemble --milestone "${BD025_MILESTONE:-M0}" --source-tree "$BD025_SOURCE_TREE" \
  --manifest "$BD025_MANIFEST" --verifier-key "$BD025_VERIFIER_KEY" --input "$BD025_ASSEMBLE_INPUT" \
  ${out[@]+"${out[@]}"}
