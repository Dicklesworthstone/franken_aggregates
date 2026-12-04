#!/usr/bin/env bash
# BD-049.01 — GATE-AUTH-01 synthetic fenced authority/obligation/resource smoke
# and exhaustive 120-order / 8-control / 1,000-fault battery.
# Producer self-check only (PassSelfVerified); no independent gate Pass.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"

USE_DIRECT="${BD049_DIRECT_CARGO:-0}"
if [[ "${USE_DIRECT}" != "1" ]] && ! command -v rch >/dev/null 2>&1; then
    USE_DIRECT="1"
fi

for required in python3; do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
if [[ "${USE_DIRECT}" == "1" ]]; then
    command -v cargo >/dev/null || { echo "missing required tool: cargo" >&2; exit 5; }
else
    command -v rch >/dev/null || { echo "missing required tool: rch" >&2; exit 5; }
fi

RUN_ID="${BD049_RUN_ID:-bd-049.01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD049_OUT_DIR:-${REPO_ROOT}/runs/bd-049.01/${RUN_ID}}"
TARGET_DIR="${BD049_TARGET_DIR:-${CARGO_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd049}}"

python3 -I - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" "${USE_DIRECT}" <<'PY'
import hashlib, json, os, pathlib, re, shlex, subprocess, sys, time

run_id, destination, target, use_direct = sys.argv[1:]
direct = use_direct == "1"
out = pathlib.Path(destination)
try:
    out.mkdir(parents=True, exist_ok=False)
    (out / "cell").mkdir(mode=0o700)
except OSError as error:
    print(f"cannot create new smoke output directory: {error}", file=sys.stderr)
    raise SystemExit(5)

def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode("utf-8")

def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def cargo_argv(args):
    if direct:
        return ["cargo", *args]
    return ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}", "cargo", *args]

env = os.environ.copy()
if direct:
    env["CARGO_TARGET_DIR"] = target

records = []
prev_hash = "0" * 64
all_errors = []

def record_step(step_name, argv, proc, duration_ms, detail, errors):
    global prev_hash
    seq = len(records) + 1
    (out / f"{step_name}.stdout").write_bytes(proc.stdout)
    (out / f"{step_name}.stderr").write_bytes(proc.stderr)
    rec = {
        "schema": "fquarry.e2e_step.v1",
        "run_id": run_id,
        "seq": seq,
        "prev_record_sha256": prev_hash,
        "step": step_name,
        "world": "Sim",
        "synthetic": True,
        "command": shlex.join(argv),
        "argv_digest": sha256_hex(encoded(argv)),
        "exit_code": proc.returncode,
        "refusal_code": None,
        "duration_ms": max(1, int(duration_ms)),
        "output_digests": {
            "stdout": sha256_hex(proc.stdout),
            "stderr": sha256_hex(proc.stderr),
        },
        "detail": {**detail, "matched_expected": not errors, "errors": errors},
    }
    line = encoded(rec)
    prev_hash = sha256_hex(line)
    records.append(line)
    if errors:
        all_errors.extend([f"{step_name}: {e}" for e in errors])
        sys.stderr.write(f"Step {step_name} failed: {errors}\n")
        if proc.stderr:
            sys.stderr.buffer.write(proc.stderr)

# Step 1: reservation_round_trip example (§33.9 lifecycle known answer).
argv1 = cargo_argv([
    "run", "--quiet", "--locked", "-p", "fquarry-ledger",
    "--example", "reservation_round_trip", "--", str(out / "cell"),
])
expected = [
    ("reserve", "Committed", "100", "60", "40"),
    ("ticket-1", "Committed", "80", "40", "40"),
    ("ticket-2", "Committed", "40", "0", "40"),
    ("ticket-2-r2", "Compensated", "45", "5", "40"),
    ("discharge", "Committed", "45", "0", "45"),
]
t0 = time.monotonic_ns()
p1 = subprocess.run(argv1, capture_output=True, env=env)
d1 = (time.monotonic_ns() - t0) // 1_000_000
errs1 = []
try:
    assert p1.returncode == 0, f"process exit {p1.returncode}"
    value = json.loads(p1.stdout)
    assert value["schema"] == "fquarry.example.reservation-round-trip.v3", "schema"
    assert value["synthetic"] is True, "synthetic label"
    assert value["surface"] == "standalone-example-not-a-registered-command", "surface"
    assert value["scope"] == "fenced-authority-obligations-and-resources-with-stipulated-inputs", "scope"
    assert value["opening"] == "100" and value["unit"] == "dry-short-ton", "opening and basis"
    actual = [
        tuple(row[key] for key in ["step", "disposition", "physical", "reserved", "free"])
        for row in value["steps"]
    ]
    assert actual == expected, f"resource lifecycle differs: {actual!r}"
    assert value["entries"] == 6, "five original effects and one alias"
    assert value["correction_alias_matched"] is True and value["exact_retry_unchanged"] is True, "retry identity"
    assert value["final"] == {"physical": "45", "reserved": "0", "free": "45"}, "final balance"
    assert value["charter_exposure"] == "55", "cumulative authority exposure"
    assert value["held_receipt_readable"] is True, "held disposition recovery"
    assert value["held_obligation_refusal"] == "FQUARRY-REF-305", "held obligation"
    assert value["missing_obligation_refusal"] == "FQUARRY-REF-305", "missing obligation"
    assert value["obligation_denials_preserved_head"] is True, "denials must not publish effects"
    assert value["revoked_receipt_refusal"] == "FQUARRY-REF-303", "current receipt access"
except (AssertionError, ValueError, KeyError, TypeError) as error:
    errs1.append(str(error))

record_step(
    "reservation-round-trip",
    argv1,
    p1,
    d1,
    {
        "inputs_digest": sha256_hex(
            pathlib.Path("crates/fquarry-ledger/examples/reservation_round_trip.rs").read_bytes()
        ),
        "expected": expected,
    },
    errs1,
)

# Steps 2-5: GATE-AUTH-01 8/8 base controls, 120/120 schedule orders, 1,000/1,000 faults,
# and authorized_reservations integration controls (anti-zero-run-green enforced).
test_steps = [
    (
        "gate-auth-01-8-controls",
        "gate_auth_01_m0",
        "gate_auth_01_8_of_8_base_controls_lifecycle_and_iw11_attenuation",
        1,
    ),
    (
        "gate-auth-01-120-orders",
        "gate_auth_01_m0",
        "gate_auth_01_120_of_120_schedule_orders_exact_90_one_commit_and_30_zero_commit",
        1,
    ),
    (
        "gate-auth-01-1000-faults",
        "gate_auth_01_m0",
        "gate_auth_01_1000_seeded_real_cell_fault_restart_and_attenuation_schedules",
        1,
    ),
    (
        "authorized-reservations",
        "authorized_reservations",
        "",
        16,
    ),
]
pass_re = re.compile(rb"test result: ok\. ([0-9]+) passed; 0 failed")

for step_name, test_target, filter_name, min_passed in test_steps:
    cargs = ["test", "-j", "1", "--locked", "-p", "fquarry-ledger", "--test", test_target]
    if filter_name:
        cargs.extend(["--", filter_name, "--exact"])
    argv = cargo_argv(cargs)
    t0 = time.monotonic_ns()
    proc = subprocess.run(argv, capture_output=True, env=env)
    dur = (time.monotonic_ns() - t0) // 1_000_000
    errs = []
    if proc.returncode != 0:
        errs.append(f"cargo test exited {proc.returncode}")
    m = pass_re.search(proc.stdout)
    passed_count = int(m.group(1)) if m else 0
    if passed_count < min_passed:
        errs.append(f"expected >= {min_passed} passed tests, observed {passed_count} (zero-run green refused)")
    record_step(
        step_name,
        argv,
        proc,
        dur,
        {
            "test_target": test_target,
            "filter": filter_name,
            "passed_count": passed_count,
            "inputs_digest": sha256_hex(
                pathlib.Path(f"crates/fquarry-ledger/tests/{test_target}.rs").read_bytes()
            ),
        },
        errs,
    )

log_path = out / "smoke_log.jsonl"
log_path.write_bytes(b"\n".join(records) + b"\n")

# Independent hash-chain self-check over the written log.
lines = [ln for ln in log_path.read_bytes().splitlines() if ln.strip()]
assert len(lines) == 5, f"expected 5 chained steps, got {len(lines)}"
check_prev = "0" * 64
for idx, ln in enumerate(lines, start=1):
    obj = json.loads(ln)
    assert obj["seq"] == idx
    assert obj["prev_record_sha256"] == check_prev
    check_prev = sha256_hex(ln)

status = "PassSelfVerified" if not all_errors else "Fail"
print(json.dumps({
    "status": status,
    "bead": "BD-049.01",
    "gate": "GATE-AUTH-01",
    "steps_logged": len(lines),
    "smoke_log": str(log_path),
    "errors": all_errors,
}))
raise SystemExit(8 if all_errors else 0)
PY
