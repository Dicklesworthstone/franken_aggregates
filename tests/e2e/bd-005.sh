#!/usr/bin/env bash
# BD-005 synthetic bootstrap smoke: build plus six exact_settlement executions.
# Fixed roster: exact KAT-AGG-04, early-rounded literal, half-even tie, Texas tie,
# zero denominator and overflow. This is producer evidence, never a gate Pass,
# an FA booking receipt, or an independently witnessed clock (plan §§40.3, 47).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
for required in python3 rch b3sum; do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
RUN_ID="${BD005_RUN_ID:-bd-005-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD005_OUT_DIR:-${REPO_ROOT}/runs/bd-005/${RUN_ID}}"
TARGET_DIR="${BD005_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd005}"

python3 - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" <<'PY'
import json
import pathlib
import shlex
import subprocess
import sys
import time

run_id, output_path, target = sys.argv[1:]
output = pathlib.Path(output_path)
try:
    output.mkdir(parents=True, exist_ok=False)  # Never overwrite a previous run.
except OSError as error:
    print(f"cannot create a new smoke output directory: {error}", file=sys.stderr)
    raise SystemExit(5)
prefix = ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}", "cargo"]
build = prefix + ["build", "--locked", "-p", "fquarry-core", "--example", "exact_settlement"]
invoke = prefix + ["run", "--quiet", "--locked", "-p", "fquarry-core", "--example", "exact_settlement", "--"]

# DERIVATION: -940 * 22000/1653 = -20680000/1653 USD; cent rounding
# gives -1251059, with +527/165300 USD residual. The literal 13.309
# instead gives exactly -1251046 cents. 165/8 USD is 2062.5 cents.
cases = [
    ("kat-agg-04-exact", ["22000", "1653", "-940", "1"], "-1251059", ("-20680000", "1653"), ("527", "165300")),
    ("kat-agg-04-literal", ["13309", "1000", "-940", "1"], "-1251046", ("-625523", "50"), ("0", "1")),
    ("half-even-tie", ["165", "8", "1", "1", "half-even"], "2062", ("165", "8"), ("1", "200")),
    ("texas-half-up-tie", ["165", "8", "1", "1", "texas-half-up"], "2063", ("165", "8"), ("-1", "200")),
    ("zero-denominator", ["1", "0", "1", "1"], None, None, None),
    ("overflow", ["170141183460469231731687303715884105727", "1", "2", "1"], None, None, None),
]

def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()

def digest(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()

def run_step(log, step, argv, expected):
    started = time.monotonic_ns()
    process = subprocess.run(argv, capture_output=True)
    duration_ms = (time.monotonic_ns() - started) // 1_000_000
    (output / f"{step}.stdout").write_bytes(process.stdout)
    (output / f"{step}.stderr").write_bytes(process.stderr)
    errors = []
    payload = {}
    if process.returncode != expected["exit_code"]:
        errors.append(f"exit {process.returncode}, expected {expected['exit_code']}")
    if step != "build":
        try:
            payload = json.loads(process.stdout)
            if not isinstance(payload, dict):
                raise ValueError("stdout must contain one JSON object")
            if payload.get("schema") != "fquarry.example.settlement.v1" or payload.get("synthetic") is not True:
                errors.append("missing synthetic example schema")
            if expected["exit_code"] == 3:
                if payload.get("refusal_code") != "FQUARRY-REF-104" or payload.get("exit_code") != 3:
                    errors.append("expected FQUARRY-REF-104 / exit 3")
                if "posted_minor_units" in payload:
                    errors.append("refusal also returned a posted amount")
            else:
                for field in ["posted_minor_units", "exact_usd", "residual_usd"]:
                    if payload.get(field) != expected[field]:
                        errors.append(f"{field}: {payload.get(field)!r}, expected {expected[field]!r}")
                if payload.get("book_status") != "NotBookedInFA" or payload.get("refusal_code") is not None:
                    errors.append("successful arithmetic must remain NotBookedInFA without a refusal")
        except (ValueError, UnicodeDecodeError) as error:
            payload = {}
            errors.append(str(error))
    record = {
        "run_id": run_id, "step": step, "world": "Sim", "synthetic": True,
        "command": shlex.join(argv), "argv_digest": digest(encoded(argv)),
        "exit_code": process.returncode, "refusal_code": payload.get("refusal_code"),
        "duration_ms": duration_ms,
        "output_digests": {"stdout": digest(process.stdout), "stderr": digest(process.stderr)},
        "detail": {"inputs_digest": digest(encoded({"argv": argv, "expected": expected})),
                   "expected": expected, "matched_expected": not errors, "errors": errors},
    }
    log.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")
    log.flush()
    if errors:
        print(f"BD-005 {step} failed: {'; '.join(errors)}; see {output}", file=sys.stderr)
        raise SystemExit(8)

with (output / "smoke_log.jsonl").open("x", encoding="utf-8") as log:
    run_step(log, "build", build, {"exit_code": 0})
    for name, args, cents, exact, residual in cases:
        expected = {"exit_code": 0 if cents is not None else 3}
        if cents is not None:
            expected.update(posted_minor_units=cents,
                            exact_usd={"num": exact[0], "den": exact[1]},
                            residual_usd={"num": residual[0], "den": residual[1]})
        else:
            expected["refusal_code"] = "FQUARRY-REF-104"
        run_step(log, name, invoke + args, expected)
print(f"BD-005: six expected outcomes matched; producer smoke log: {output / 'smoke_log.jsonl'}")
PY
