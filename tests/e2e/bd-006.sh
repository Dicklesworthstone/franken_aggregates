#!/usr/bin/env bash
# Synthetic producer smoke, not a registered command, authority witness or gate Pass.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
for required in python3 rch b3sum; do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
RUN_ID="${BD006_RUN_ID:-bd-006-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD006_OUT_DIR:-${REPO_ROOT}/runs/bd-006/${RUN_ID}}"
TARGET_DIR="${BD006_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd006}"
python3 -I - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" <<'PY'
import json, pathlib, shlex, subprocess, sys, time
run_id, destination, target = sys.argv[1:]
out = pathlib.Path(destination)
try:
    out.mkdir(parents=True, exist_ok=False)
except OSError as error:
    print(f"cannot create new smoke output directory: {error}", file=sys.stderr)
    raise SystemExit(5)
argv = ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}",
        "cargo", "run", "--quiet", "--locked", "-p", "fquarry-core", "--example", "claim_rollup"]
def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
def digest(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
expected = {"initial": "50", "corrected": "48", "duplicate": {"refusal_code": "FQUARRY-REF-101", "exit_code": 3},
            "suppressed": "Redacted", "current": "ConditionalNegative", "expired": "A1"}
started = time.monotonic_ns()
process = subprocess.run(argv, capture_output=True)
duration_ms = (time.monotonic_ns() - started) // 1_000_000
for name, data in [("stdout", process.stdout), ("stderr", process.stderr)]:
    (out / f"claim-rollup.{name}").write_bytes(data)
errors = []
try:
    assert process.returncode == 0, f"process exit {process.returncode}"
    value = json.loads(process.stdout)
    assert value["schema"] == "fquarry.example.claim-rollup.v1" and value["synthetic"] is True, "synthetic schema"
    assert value["surface"] == "standalone-example-not-a-registered-command", "example surface"
    for key in ["initial", "corrected"]:
        projection = value[key]["projection"]
        assert projection["value"]["amount"] == {"num": expected[key], "den": "1"}, f"{key} mass"
        assert projection["state"] == "Known" and projection["evidence"] == "Derived", f"{key} evidence/state"
    assert value["initial"]["scope"]["cut"] != value["corrected"]["scope"]["cut"], "distinct resolved cuts"
    assert value["duplicate"] == expected["duplicate"], "duplicate activity refusal"
    hidden = value["suppressed"]
    assert hidden["state"] == "Redacted" and all(hidden[k] is None for k in ["id", "value", "evidence", "absence"]), "opaque suppression"
    current, expired = [value["sensitive_search"][key] for key in ["within_validity", "at_expiry"]]
    assert current["cut"]["fields"]["valid_at"] == "15" and expired["cut"]["fields"]["valid_at"] == "20", "resolved query instants"
    active = current["projection"]["absence"]["ConditionalNegative"]
    assert active["effort"] == {"num": "12", "den": "1"} and active["sensitivity"] == {"num": "4", "den": "5"}, "search effort/sensitivity"
    assert current["projection"]["value"] is None and expired["projection"]["value"] is None, "absence cannot be zero"
    assert expired["projection"]["state"] == "NotObservable" and expired["projection"]["absence"] == {"NoLikelihood": {"effective_class": "A1"}}, "expired search"
except (AssertionError, ValueError, KeyError, TypeError) as error:
    errors.append(str(error))
record = {"run_id": run_id, "step": "claim-rollup", "world": "Sim", "synthetic": True,
          "command": shlex.join(argv), "argv_digest": digest(encoded(argv)), "exit_code": process.returncode, "refusal_code": None,
          "duration_ms": duration_ms, "output_digests": {"stdout": digest(process.stdout), "stderr": digest(process.stderr)},
          "detail": {"inputs_digest": digest(pathlib.Path("crates/fquarry-core/examples/claim_rollup.rs").read_bytes()),
                     "expected": expected, "matched_expected": not errors, "errors": errors}}
(out / "smoke_log.jsonl").write_bytes(encoded(record) + b"\n")
print(f"BD-006: {'matched expected outputs' if not errors else '; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
raise SystemExit(8 if errors else 0)
PY
