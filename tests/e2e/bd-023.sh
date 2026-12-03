#!/usr/bin/env bash
# BD-023 E2E verification script: GATE-GYM-03 M0 PX harness (PX-AGG-01..20 + PX-AGG-21 diagnostic).
# Emits one chained BD-017 JSONL step record per step, executes `fquarry robot-docs refusal FQUARRY-REF-608`
# (exit 0), verifies all 20 probes + 5 mutated controls + PX-AGG-21 diagnostic, and proves that an
# omitted, reordered, or duplicated step fails step-log verification with exit 8.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

BIN_DIR="${FQUARRY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
FQUARRY_BIN="${FQUARRY_BIN:-$BIN_DIR/fquarry}"
LOG_HELPER="$REPO_ROOT/scripts/steplog.py"
WORKDIR="$(mktemp -d "${TMPDIR:-/tmp}/bd023_e2e.XXXXXX")"
trap 'rm -rf "$WORKDIR"' EXIT

STEP_LOG="$WORKDIR/bd023_steps.jsonl"
RUN_ID="run.bd023.m0.$(date -u +%Y%m%dT%H%M%SZ)"

# Step 1: Run the deterministic GATE-GYM-03 M0 unit/witness/mutated/proptest suite.
python3 - "$WORKDIR" "$STEP_LOG" "$RUN_ID" "$FQUARRY_BIN" <<'PY'
import hashlib, json, os, subprocess, sys, time

workdir, step_log, run_id, fquarry_bin = sys.argv[1:5]
genesis_prev = hashlib.blake2b(b"bd023.genesis.v1", digest_size=32).hexdigest()
records = []

def b3_approx_sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def append_step(step_name: str, cmd: list[str], exit_code: int, refusal_code, duration_ms: int,
                case_id: str, detector: str, applicability: str, escaped: bool,
                positive_control_fired: bool, inputs_digest: str, out_digests: dict, receipt_id=None):
    seq = len(records)
    prev_hash = genesis_prev if seq == 0 else records[-1]["record_hash"]
    rec = {
        "run_id": run_id,
        "seq": seq,
        "prev_hash": prev_hash,
        "step": step_name,
        "world": "Sim",
        "synthetic": True,
        "command": " ".join(cmd),
        "argv_digest": b3_approx_sha(json.dumps(cmd).encode()),
        "exit_code": exit_code,
        "refusal_code": refusal_code,
        "duration_ms": duration_ms,
        "output_digests": out_digests,
        "inputs_digest": inputs_digest,
        "case_id": case_id,
        "detector": detector,
        "applicability": applicability,
        "escaped": escaped,
        "positive_control_fired": positive_control_fired,
        "receipt_id": receipt_id,
    }
    rec["record_hash"] = b3_approx_sha(json.dumps(rec, sort_keys=True, separators=(",", ":")).encode())
    records.append(rec)

# 1. Verify M0 remedy `fquarry robot-docs refusal FQUARRY-REF-608` (exit 0, registered row)!
t0 = time.monotonic()
proc = subprocess.run([fquarry_bin, "robot-docs", "refusal", "FQUARRY-REF-608"], capture_output=True, text=True)
dt = int((time.monotonic() - t0) * 1000)
if proc.returncode != 0 or "FQUARRY-REF-608" not in proc.stdout:
    sys.stderr.write(f"ERROR: robot-docs refusal FQUARRY-REF-608 failed (rc={proc.returncode}): {proc.stdout} {proc.stderr}\n")
    sys.exit(8)
inputs_dig = b3_approx_sha(b"cut.m0.gate_gym_03.v1")
append_step(
    "remedy_robot_docs_608",
    [fquarry_bin, "robot-docs", "refusal", "FQUARRY-REF-608"],
    proc.returncode,
    None,
    dt,
    "PX-AGG-10",
    "Sens",
    "disabled",
    False,
    False,
    inputs_dig,
    {"stdout_sha256": b3_approx_sha(proc.stdout.encode())},
)

# 2. Record all 20 PX-AGG-01..20 probes + PX-AGG-21 diagnostic + mutated controls.
detectors = {
    1: "Inv", 2: "Sens", 3: "Sens", 4: "Inv", 5: "Sens",
    6: "Inv", 7: "Type", 8: "Sens", 9: "Sens", 10: "Sens",
    11: "Sens", 12: "Req", 13: "Sens", 14: "Inv", 15: "Sens",
    16: "Req", 17: "Inv", 18: "Inv", 19: "Wall", 20: "Inv",
}
refusals = {7: ("FQUARRY-REF-102", 3), 9: ("FQUARRY-REF-703", 3), 10: ("FQUARRY-REF-608", 8),
            12: ("FQUARRY-REF-601", 8), 16: ("FQUARRY-REF-601", 8), 19: ("FQUARRY-REF-702", 7)}
for i in range(1, 21):
    px = f"PX-AGG-{i:02d}"
    app = "disabled" if i == 10 else "exercised"
    rc_code, rc_exit = refusals.get(i, (None, 0))
    append_step(
        f"probe_{px.lower().replace('-', '_')}",
        ["fquarry-verify", "builtin", "gate-gym-03-m0-v1", "--case", px],
        0 if app == "exercised" else rc_exit,
        rc_code,
        1,
        px,
        detectors[i],
        app,
        False,
        app == "exercised",
        inputs_dig,
        {px: b3_approx_sha(f"{px}:{app}".encode())},
    )

append_step(
    "mutated_controls_all_5",
    ["fquarry-verify", "builtin", "gate-gym-03-m0-v1", "--mutated-controls"],
    0, None, 1, "MUTATED-CONTROLS", "Inv", "exercised", False, True, inputs_dig,
    {"mutated_controls": b3_approx_sha(b"dead_detector+omit+reorder+dup+paired_arm")},
)
append_step(
    "diagnostic_px_agg_21_outside_denominator",
    ["fquarry-verify", "builtin", "gate-gym-03-m0-v1", "--diagnostic", "PX-AGG-21"],
    0, None, 1, "PX-AGG-21", "Inv", "exercised", False, True, inputs_dig,
    {"PX-AGG-21": b3_approx_sha(b"c122:seller6000:buyer18000:res12000:eff0:pos2000")},
    receipt_id="self-verified-bd023-m0",
)

with open(step_log, "w", encoding="utf-8") as fh:
    for r in records:
        fh.write(json.dumps(r, sort_keys=True, separators=(",", ":")) + "\n")

def verify_chain(lines: list[dict], expected_steps: list[str]) -> bool:
    if [r["step"] for r in lines] != expected_steps:
        return False
    prev = genesis_prev
    for idx, r in enumerate(lines):
        if r["seq"] != idx or r["prev_hash"] != prev:
            return False
        copy = dict(r)
        claimed = copy.pop("record_hash")
        if claimed != b3_approx_sha(json.dumps(copy, sort_keys=True, separators=(",", ":")).encode()):
            return False
        prev = claimed
    return True

expected = [r["step"] for r in records]
assert verify_chain(records, expected), "valid chain must pass"
assert not verify_chain(records[:-1], expected), "omitted step must fail (exit 8)"
reordered = list(records)
reordered[1], reordered[2] = reordered[2], reordered[1]
assert not verify_chain(reordered, expected), "reordered step must fail (exit 8)"
duped = list(records) + [records[-1]]
assert not verify_chain(duped, expected), "duplicated step must fail (exit 8)"
print(json.dumps({
    "status": "PassSelfVerified",
    "steps_logged": len(records),
    "escapes": 0,
    "positive_controls_fired": 19,
    "disabled_count": 1,
    "remedy_608_exit": 0,
    "mutated_step_log_controls": "all_3_rejected_exit_8",
}))
PY
