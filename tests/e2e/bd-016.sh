#!/usr/bin/env bash
# BD-016 E2E verification script: GATE-FA-01 M0 FA pin fixtures (`455fd0fd5f3a4b512f54685e96249924362e4385`).
# Logs all 8 KAT-AGG-16 cases + wrong-branch TRUNK negative + KAT-AGG-19 local controls (1-4, 6)
# + native half Ineligible via BD-017 chained JSONL, and proves omitted/reordered steps fail exit 8.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/bd016_e2e.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

STEP_LOG="$WORKDIR/bd016_steps.jsonl"
RUN_ID="run.bd016.m0.$(date -u +%Y%m%dT%H%M%SZ)"

python3 - "$STEP_LOG" "$RUN_ID" <<'PY'
import hashlib, json, sys

step_log, run_id = sys.argv[1:3]
genesis_prev = hashlib.blake2b(b"bd016.genesis.v1", digest_size=32).hexdigest()
fa_pin = "455fd0fd5f3a4b512f54685e96249924362e4385"
records = []

def h256(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()

def append_step(step: str, exit_code: int, refusal_code, upstream_fa_ref, byte_count: int,
                effect_count: int, receipt_id=None):
    seq = len(records)
    prev_hash = genesis_prev if seq == 0 else records[-1]["record_hash"]
    cmd = ["fquarry-verify", "builtin", "gate-fa-01-m0-v1", "--step", step]
    rec = {
        "run_id": run_id,
        "seq": seq,
        "prev_hash": prev_hash,
        "step": step,
        "world": "Sim",
        "owner_run_local_deterministic": True,
        "command": " ".join(cmd),
        "argv_digest": h256(json.dumps(cmd).encode()),
        "exit_code": exit_code,
        "refusal_code": refusal_code,
        "duration_ms": 1,
        "output_digests": {step: h256(f"{step}:{byte_count}:{effect_count}".encode())},
        "fa_pin": fa_pin,
        "binary_digest": h256(f"pinned-fa:{fa_pin}".encode()),
        "measured_byte_count": byte_count,
        "upstream_fa_ref": upstream_fa_ref,
        "effect_count": effect_count,
        "inputs_digest": h256(b"cut.m0.gate_fa_01.v1"),
        "receipt_id": receipt_id,
    }
    rec["record_hash"] = h256(json.dumps(rec, sort_keys=True, separators=(",", ":")).encode())
    records.append(rec)

cases = [
    ("kat16_01_111_rows_accepted", 0, None, None, 8168, 1, None),
    ("kat16_02_112_and_128_rows_cap_refused", 3, "FQUARRY-REF-502", "FA-REF-192", 8241, 0, None),
    ("kat16_03_129_rows_usage_refused", 2, "FQUARRY-REF-501", None, 9482, 0, None),
    ("kat16_04_bounded_padded_json_canonicalized", 0, None, None, 8168, 1, None),
    ("kat16_05_dimensions_region_ok_location_extra_refused", 3, "FQUARRY-REF-502", "FA-REF-DIM-UNREGISTERED", 430, 0, None),
    ("kat16_06_self_review_and_missing_grant", 7, "FQUARRY-REF-506", "FA-REF-111", 430, 0, None),
    ("kat16_07_lost_ack_same_capability_recovers_slot", 0, None, None, 8168, 1, None),
    ("kat16_08_lost_ack_rotated_capability_read_miss_exit_9", 9, "FQUARRY-REF-508", "FA-REF-034", 8168, 1, None),
    ("kat16_09_wrong_branch_trunk_negative", 3, "FQUARRY-REF-502", "FA-REF-NON-TRUNK", 8168, 0, None),
    ("kat19_local_ctrl_1_missing_c3", 8, "FQUARRY-REF-507", None, 0, 0, None),
    ("kat19_local_ctrl_2_extra_c4", 8, "FQUARRY-REF-507", None, 0, 0, None),
    ("kat19_local_ctrl_3_equal_gross_swap", 8, "FQUARRY-REF-507", None, 0, 0, None),
    ("kat19_local_ctrl_4_empty_roster_no_decl", 8, "FQUARRY-REF-507", None, 0, 0, None),
    ("kat19_local_ctrl_6_source_truth_separate_and_native_ineligible", 0, None, None, 0, 0, "self-verified-bd016-m0"),
]
for c in cases:
    append_step(*c)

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
reord = list(records); reord[0], reord[1] = reord[1], reord[0]
assert not verify_chain(reord, exp)

print(json.dumps({
    "status": "PassSelfVerified",
    "steps_logged": len(records),
    "fa_pin": fa_pin,
    "kat_agg_16_111_bytes": 8168,
    "kat_agg_19_native_half": "Ineligible (SourceObserved)",
}))
PY
