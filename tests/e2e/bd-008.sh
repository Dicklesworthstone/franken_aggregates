#!/usr/bin/env bash
# Synthetic persisted-artifact smoke; no registered command or ledger gate Pass.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
for required in python3 rch b3sum; do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
RUN_ID="${BD008_RUN_ID:-bd-008-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD008_OUT_DIR:-${REPO_ROOT}/runs/bd-008/${RUN_ID}}"
TARGET_DIR="${BD008_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd008}"
python3 -I - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" <<'PY'
import json, pathlib, shlex, subprocess, sys, time, zlib
run_id, destination, target_arg = sys.argv[1:]
out, target = pathlib.Path(destination).resolve(), pathlib.Path(target_arg).resolve()
try:
    out.mkdir(parents=True, exist_ok=False)
except OSError as error:
    print(f"cannot create new smoke output directory: {error}", file=sys.stderr)
    raise SystemExit(5)
def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()
def digest(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
body = b'{"mass_short_tons":"25","ticket":"fixture-001"}'
inputs = digest(encoded({"source": digest(pathlib.Path("crates/fquarry-ledger/examples/exchange_round_trip.rs").read_bytes()), "journal_source": digest(pathlib.Path("crates/fquarry-ledger/examples/journal_round_trip.rs").read_bytes()), "body": digest(body)}))
def execute(step, argv):
    started = time.monotonic_ns()
    try:
        process = subprocess.run(argv, capture_output=True)
    except OSError as error:
        process = subprocess.CompletedProcess(argv, 5, b"", f"process could not start: {error}".encode())
        process.spawn_error = str(error)
    duration = (time.monotonic_ns() - started) // 1_000_000
    for name, data in [("stdout", process.stdout), ("stderr", process.stderr)]:
        (out / f"{step}.{name}").write_bytes(data)
    return process, duration
def log(step, argv, process, duration, expected, errors):
    refusal = None
    try:
        value = json.loads(process.stdout)
        if isinstance(value, dict): refusal = value.get("refusal_code")
    except (ValueError, TypeError): pass
    record = {"run_id": run_id, "step": step, "world": "Sim", "synthetic": True,
              "command": shlex.join(argv), "argv_digest": digest(encoded(argv)), "exit_code": process.returncode,
              "refusal_code": refusal, "duration_ms": duration,
              "output_digests": {"stdout": digest(process.stdout), "stderr": digest(process.stderr)},
              "detail": {"inputs_digest": inputs, "expected": expected, "matched_expected": not errors,
                         "errors": errors, "spawn_error": getattr(process, "spawn_error", None)}}
    with (out / "smoke_log.jsonl").open("ab") as stream:
        stream.write(encoded(record) + b"\n")
build = ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}",
         "cargo", "build", "--quiet", "--locked", "-p", "fquarry-ledger", "--example", "exchange_round_trip", "--example", "journal_round_trip"]
process, duration = execute("build-ledger-examples", build)
errors = [] if process.returncode == 0 else [f"build exit {process.returncode}"]
log("build-ledger-examples", build, process, duration, {"exit_code": 0}, errors)
if errors:
    print(f"BD-008: {errors[0]}; build log: {out / 'smoke_log.jsonl'}")
    raise SystemExit(8)
argv = [str(target / "debug/examples/exchange_round_trip"), str(out / "store")]
process, duration = execute("exchange-round-trip", argv)
expected = {"body_bytes": str(len(body)), "body_digest": digest(body), "exact_retry_matched": True}
errors = []
try:
    assert process.returncode == 0, f"example exit {process.returncode}"
    value = json.loads(process.stdout)
    assert value["schema"] == "fquarry.example.exchange-round-trip.v1" and value["synthetic"] is True, "synthetic schema"
    assert value["surface"] == "standalone-example-not-a-registered-command", "example surface"
    assert value["status"] == "ok" and value["exit_code"] == 0 and value["refusal_code"] is None, "successful disposition"
    assert value["reopened"] is True and all(value[k] == v for k, v in expected.items()), "reopen and exact retry"
    manifest_path = out / "store/exchanges" / value["manifest_digest"]
    raw = manifest_path.read_bytes()
    assert digest(raw) == value["manifest_digest"], "full persisted manifest digest"
    manifest = json.loads(raw)
    assert raw == encoded(manifest), "canonical ASCII fixture manifest"
    assert manifest == {"schema": "fquarry.exchange.v1", "bytes": str(len(body)), "body": digest(body),
                        "purpose": "synthetic_ticket_v1", "cut": "synthetic-cut-001", "parent": {"kind": "genesis"},
                        "producer": "project-authored-example-v1", "source_access": "project-authored-fixture-access-v1",
                        "body_encoding": "canonical_json"}, "complete trusted manifest context"
    assert (out / "store/objects" / manifest["body"]).read_bytes() == body, "original persisted bytes"
    assert len(list((out / "store/objects").iterdir())) == 1 and len(list((out / "store/exchanges").iterdir())) == 1, "one immutable body and manifest"
except (AssertionError, ValueError, KeyError, TypeError, OSError) as error:
    errors.append(str(error))
log("exchange-round-trip", argv, process, duration, expected, errors)
if errors:
    print(f"BD-008: {'; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
    raise SystemExit(8)
argv = [str(target / "debug/examples/journal_round_trip"), str(out / "journal-store")]
process, duration = execute("journal-round-trip", argv)
expected = {"stock_dry_short_tons": "40", "reserved_dry_short_tons": "0", "free_dry_short_tons": "40",
            "entries": 3, "original_effects": 2, "tip_sequence": "2"}
errors = []
try:
    assert process.returncode == 0, f"journal example exit {process.returncode}"
    value = json.loads(process.stdout)
    assert value["schema"] == "fquarry.example.journal-round-trip.v1" and value["synthetic"] is True, "journal synthetic schema"
    assert value["surface"] == "standalone-example-not-a-registered-command", "journal example surface"
    assert value["scope"] == "immutable-preparation-not-activated", "prepared journal scope"
    assert value["status"] == "ok" and value["exit_code"] == 0 and value["refusal_code"] is None, "journal disposition"
    assert value["opening_dry_short_tons"] == "100" and all(value[k] == v for k, v in expected.items()), "journal known answer"
    assert all(value[k] is True for k in ["reopened", "alias_original_matched", "exact_retry_unchanged"]), "journal reopen and retries"
    cursor, records = value["tip_digest"], []
    objects = out / "journal-store/objects"
    for sequence in [2, 1, 0]:
        raw = (objects / cursor).read_bytes()
        assert digest(raw) == cursor and raw[:6] == b"FQRY\x00\x01", "frame identity and header"
        length = int.from_bytes(raw[6:14], "big")
        assert len(raw) == length + 18, "frame exact length"
        assert zlib.crc32(raw[:-4]) == int.from_bytes(raw[-4:], "big"), "independent frame CRC"
        frame = json.loads(raw[14:-4])
        assert raw[14:-4] == encoded(frame) and frame["schema"] == "fquarry.journal-frame.v1", "canonical frame"
        assert frame["sequence"] == str(sequence) and frame["epoch"] == "1", "frame sequence and epoch"
        assert frame["cell"] == "synthetic-company-001" and frame["cut"] == "synthetic-cut-001", "frame context"
        assert frame["world"] == {"Sim": ["synthetic-run-001", "synthetic-world-001"]}, "frame world"
        body = (objects / frame["body"]).read_bytes()
        assert len(body) == int(frame["body_bytes"]) and digest(body) == frame["body"], "journal body integrity"
        payload = json.loads(body)
        assert body == encoded(payload) and payload["schema"] == "fquarry.journal-effect.v1", "canonical journal payload"
        records.append((cursor, frame, payload))
        if sequence:
            assert frame["previous"]["kind"] == "head", "frame parent"
            cursor = frame["previous"]["digest"]
        else:
            assert frame["previous"] == {"kind": "genesis"}, "explicit journal genesis"
    stock, reserved, originals = 100, 0, []
    for digest_value, frame, payload in reversed(records):
        if payload["original"] is not None:
            assert payload["original"] == originals[-1], "alias binds exact original receipt"
            continue
        semantic = json.loads(payload["semantics"])
        assert semantic["unit"] == "dry-short-ton" and semantic["synthetic"] is True, "synthetic mass basis"
        assert semantic["event"] == frame["identity"]["transition"], "authoritative event identity"
        assert frame["disposition"] == "Committed" and semantic["quantity"] == "60", "original effect"
        if frame["identity"]["phase"] == "Reserved":
            reserved += 60
        else:
            assert frame["identity"]["phase"] == "Fulfilled", "fulfilment phase"
            reserved -= 60
            stock -= 60
        originals.append({"frame": digest_value, "sequence": frame["sequence"], "disposition": "Committed"})
    assert (stock, reserved, stock - reserved) == (40, 0, 40), "independent 100 minus 60 arithmetic"
except (AssertionError, ValueError, KeyError, TypeError, OSError, IndexError) as error:
    errors.append(str(error))
log("journal-round-trip", argv, process, duration, expected, errors)
print(f"BD-008: {'matched exchange and prepared journal bytes' if not errors else '; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
raise SystemExit(8 if errors else 0)
PY
