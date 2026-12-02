#!/usr/bin/env bash
# Synthetic fenced authority/obligation/resource smoke; no independent gate Pass.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
for required in python3 rch b3sum; do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
RUN_ID="${BD049_RUN_ID:-bd-049.01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD049_OUT_DIR:-${REPO_ROOT}/runs/bd-049.01/${RUN_ID}}"
TARGET_DIR="${BD049_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd049}"
python3 -I - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" <<'PY'
import json, pathlib, shlex, subprocess, sys, time
run_id, destination, target = sys.argv[1:]
out = pathlib.Path(destination)
try:
    out.mkdir(parents=True, exist_ok=False)
    (out / "cell").mkdir(mode=0o700)
except OSError as error:
    print(f"cannot create new smoke output directory: {error}", file=sys.stderr)
    raise SystemExit(5)
argv = ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}",
        "cargo", "run", "--quiet", "--locked", "-p", "fquarry-ledger",
        "--example", "reservation_round_trip", "--", str(out / "cell")]
def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
def digest(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
# §33.9: a corrected shipment restores both stock and its outstanding promise.
expected = [
    ("reserve", "Committed", "100", "60", "40"),
    ("ticket-1", "Committed", "80", "40", "40"),
    ("ticket-2", "Committed", "40", "0", "40"),
    ("ticket-2-r2", "Compensated", "45", "5", "40"),
    ("discharge", "Committed", "45", "0", "45"),
]
started = time.monotonic_ns()
process = subprocess.run(argv, capture_output=True)
duration_ms = (time.monotonic_ns() - started) // 1_000_000
for name, data in [("stdout", process.stdout), ("stderr", process.stderr)]:
    (out / f"reservation-round-trip.{name}").write_bytes(data)
errors = []
try:
    assert process.returncode == 0, f"process exit {process.returncode}"
    value = json.loads(process.stdout)
    assert value["schema"] == "fquarry.example.reservation-round-trip.v3", "schema"
    assert value["synthetic"] is True, "synthetic label"
    assert value["surface"] == "standalone-example-not-a-registered-command", "surface"
    assert value["scope"] == "fenced-authority-obligations-and-resources-with-stipulated-inputs", "scope"
    assert value["opening"] == "100" and value["unit"] == "dry-short-ton", "opening and basis"
    actual = [tuple(row[key] for key in ["step", "disposition", "physical", "reserved", "free"])
              for row in value["steps"]]
    assert actual == expected, f"resource lifecycle differs: {actual!r}"
    assert value["entries"] == 6, "five original effects and one alias"
    assert value["correction_alias_matched"] is True and value["exact_retry_unchanged"] is True, "retry identity"
    assert value["final"] == {"physical": "45", "reserved": "0", "free": "45"}, "final balance"
    # The original 60-st commitment remains charged through both shipments and
    # correction; only the explicit 5-st discharge credits authority: 60 - 5 = 55.
    assert value["charter_exposure"] == "55", "cumulative authority exposure"
    assert value["held_receipt_readable"] is True, "held disposition recovery"
    assert value["held_obligation_refusal"] == "FQUARRY-REF-305", "held obligation"
    assert value["missing_obligation_refusal"] == "FQUARRY-REF-305", "missing obligation"
    assert value["obligation_denials_preserved_head"] is True, "denials must not publish effects"
    assert value["revoked_receipt_refusal"] == "FQUARRY-REF-303", "current receipt access"
except (AssertionError, ValueError, KeyError, TypeError) as error:
    errors.append(str(error))
record = {"run_id": run_id, "step": "reservation-round-trip", "world": "Sim", "synthetic": True,
          "command": shlex.join(argv), "argv_digest": digest(encoded(argv)),
          "exit_code": process.returncode, "refusal_code": None, "duration_ms": duration_ms,
          "output_digests": {"stdout": digest(process.stdout), "stderr": digest(process.stderr)},
          "detail": {"inputs_digest": digest(pathlib.Path("crates/fquarry-ledger/examples/reservation_round_trip.rs").read_bytes()),
                     "expected": expected, "matched_expected": not errors, "errors": errors}}
(out / "smoke_log.jsonl").write_bytes(encoded(record) + b"\n")
print(f"BD-049.01: {'matched expected outputs' if not errors else '; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
raise SystemExit(8 if errors else 0)
PY
