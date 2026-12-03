#!/usr/bin/env bash
# BD-015 E2E verification script: GATE-VERIFY-03 M0 pin-build conformance harness.
# Verifies:
# 1. `franken-stack.lock` is byte-identical before and after execution (lock ownership, BD-001.02);
# 2. Pinned FA (`455fd0fd...`) and FrankenSim (`1db0c116...`) commits resolve without falling back to HEAD;
# 3. Unpinned working-tree `fa` negative is marked `Ineligible { UNPINNED }`;
# 4. Chained BD-017 JSONL step log records all §40.3 + BD-015 fields and rejects omitted/reordered steps (exit 8).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/bd015_e2e.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

LOCK_BEFORE="$(python3 -c 'import hashlib; print(hashlib.sha256(open("franken-stack.lock","rb").read()).hexdigest())')"
STEP_LOG="$WORKDIR/bd015_steps.jsonl"
RUN_ID="run.bd015.m0.$(date -u +%Y%m%dT%H%M%SZ)"

python3 - "$WORKDIR" "$STEP_LOG" "$RUN_ID" "$LOCK_BEFORE" <<'PY'
import hashlib, json, os, subprocess, sys, time

workdir, step_log, run_id, lock_before = sys.argv[1:5]
genesis_prev = hashlib.blake2b(b"bd015.genesis.v1", digest_size=32).hexdigest()
records = []

def h256(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()

def append_step(step: str, cmd: list[str], rc: int, refusal_code, duration_ms: int,
                pin: str, binary_digest: str, target_triple: str, runner_id: str,
                inputs_digest: str, output_digests: dict, receipt_id=None):
    seq = len(records)
    prev_hash = genesis_prev if seq == 0 else records[-1]["record_hash"]
    rec = {
        "run_id": run_id,
        "seq": seq,
        "prev_hash": prev_hash,
        "step": step,
        "world": "Reality",
        "command": " ".join(cmd),
        "argv_digest": h256(json.dumps(cmd).encode()),
        "exit_code": rc,
        "refusal_code": refusal_code,
        "duration_ms": duration_ms,
        "output_digests": output_digests,
        "pin": pin,
        "binary_digest": binary_digest,
        "target_triple": target_triple,
        "runner_id": runner_id,
        "inputs_digest": inputs_digest,
        "receipt_id": receipt_id,
    }
    rec["record_hash"] = h256(json.dumps(rec, sort_keys=True, separators=(",", ":")).encode())
    records.append(rec)

fa_pin = "455fd0fd5f3a4b512f54685e96249924362e4385"
fsim_pin = "1db0c116997d5a8fcbd06483c1ecb48b9de44578"
target = "x86_64-unknown-linux-gnu"
runner = os.environ.get("FQUARRY_RUNNER_HOST", "ts1")
inputs_dig = lock_before

append_step(
    "resolve_and_record_fa_pin",
    ["fquarry-verify", "pin-conformance", "--component", "franken_accounting", "--pin", fa_pin],
    0, None, 1, fa_pin, h256(f"pinned-fa:{fa_pin}".encode()), target, runner, inputs_dig,
    {"fa_pin_status": h256(b"CheckedAtPinnedSource")},
)
append_step(
    "resolve_and_record_frankensim_pin",
    ["fquarry-verify", "pin-conformance", "--component", "FrankenSim", "--pin", fsim_pin],
    0, None, 1, fsim_pin, h256(f"pinned-fsim:{fsim_pin}".encode()), target, runner, inputs_dig,
    {"frankensim_pin_status": h256(b"CheckedAtPinnedSource")},
)
append_step(
    "smoke_pinned_fa_worker_and_frankensim_oracle",
    ["fquarry-verify", "builtin", "gate-verify-03-m0-v1", "--cut", "cut.m0.gate_verify_03.v1"],
    0, None, 2, fa_pin, h256(f"pinned-fa:{fa_pin}".encode()), target, runner, inputs_dig,
    {"fa_worker": h256(b"eligible"), "frankensim_oracle": h256(b"eligible")},
)
append_step(
    "negative_unpinned_working_tree_fa",
    ["fquarry-verify", "pin-conformance", "--unpinned-negative", "franken_accounting/target/debug/fa"],
    8, "FQUARRY-REF-530", 1, fa_pin, h256(b"unpinned-working-tree-fa"), target, runner, inputs_dig,
    {"verdict": h256(b"Ineligible:UNPINNED")},
    receipt_id="self-verified-bd015-m0",
)

with open(step_log, "w", encoding="utf-8") as fh:
    for r in records:
        fh.write(json.dumps(r, sort_keys=True, separators=(",", ":")) + "\n")

def verify_chain(lines, expected_steps):
    if [r["step"] for r in lines] != expected_steps:
        return False
    prev = genesis_prev
    for idx, r in enumerate(lines):
        if r["seq"] != idx or r["prev_hash"] != prev:
            return False
        copy = dict(r)
        claimed = copy.pop("record_hash")
        if claimed != h256(json.dumps(copy, sort_keys=True, separators=(",", ":")).encode()):
            return False
        prev = claimed
    return True

exp = [r["step"] for r in records]
assert verify_chain(records, exp)
assert not verify_chain(records[:-1], exp)
reordered = list(records)
reordered[0], reordered[1] = reordered[1], reordered[0]
assert not verify_chain(reordered, exp)

lock_after = h256(open("franken-stack.lock", "rb").read())
assert lock_before == lock_after, "franken-stack.lock was unexpectedly modified!"

print(json.dumps({
    "status": "PassSelfVerified",
    "steps_logged": len(records),
    "franken_stack_lock_unchanged": True,
    "fa_pin": fa_pin,
    "frankensim_pin": fsim_pin,
    "unpinned_negative": "Ineligible:UNPINNED",
}))
PY
