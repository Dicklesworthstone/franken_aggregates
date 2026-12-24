#!/usr/bin/env bash
# BD-008's eleven GATE-LEDGER-01 fixture steps, then an independent reading of the bytes that the exchange,
# journal and cell examples store. Synthetic stock only; no independent gate Pass.
#
# BD008_PREBUILT=1 uses the binaries already in BD008_TARGET_DIR instead of building them through rch:
#   cargo test --no-run -p fquarry-ledger --test gate_ledger_01
#   cargo build -p fquarry-ledger --example exchange_round_trip --example journal_round_trip --example cell_round_trip
# Exit 0: every step matched. 8: a step differed or its test did not run. 5: the script could not start.
#
# `bd-008.sh stage` is the run that earns the receipt of GATE-LEDGER-01. The cases are in
# crates/xtask/examples/ledger_case.rs, their inputs and answers in known_answers/gate-ledger-01/.
# tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and describes the variables that choose the
# programs, the commit and the OS users.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}"
case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-008-$(date -u +%Y%m%dT%H%M%SZ)}"
    exec bash tests/e2e/lib/battery.sh run gate-ledger-01 ledger_case
    ;;
  *) echo "usage: bd-008.sh [stage]" >&2; exit 2 ;;
esac
PREBUILT="${BD008_PREBUILT:-0}"
for required in python3 b3sum $([[ "${PREBUILT}" == 1 ]] || echo rch); do
    command -v "${required}" >/dev/null || { echo "missing required tool: ${required}" >&2; exit 5; }
done
RUN_ID="${BD008_RUN_ID:-bd-008-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_DIR="${BD008_OUT_DIR:-${REPO_ROOT}/runs/bd-008/${RUN_ID}}"
TARGET_DIR="${BD008_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd008}"
python3 -I - "${RUN_ID}" "${OUT_DIR}" "${TARGET_DIR}" "${PREBUILT}" <<'PY'
import json, os, pathlib, shlex, subprocess, sys, time, zlib
run_id, destination, target_arg, prebuilt = sys.argv[1:]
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
inputs = digest(encoded({"gate_source": digest(pathlib.Path("crates/fquarry-ledger/tests/gate_ledger_01.rs").read_bytes()), "fixture_source": digest(pathlib.Path("crates/fquarry-ledger/tests/cell_fixture/mod.rs").read_bytes()), "source": digest(pathlib.Path("crates/fquarry-ledger/examples/exchange_round_trip.rs").read_bytes()), "journal_source": digest(pathlib.Path("crates/fquarry-ledger/examples/journal_round_trip.rs").read_bytes()), "cell_source": digest(pathlib.Path("crates/fquarry-ledger/examples/cell_round_trip.rs").read_bytes()), "body": digest(body)}))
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
def log(step, argv, process, duration, expected, errors, fixture=None):
    refusal, exit_code = None, process.returncode
    if fixture is not None:
        refusal, exit_code = fixture.get("refusal_code"), fixture.get("exit_code")
    else:
        try:
            value = json.loads(process.stdout)
            if isinstance(value, dict): refusal = value.get("refusal_code")
        except (ValueError, TypeError): pass
    record = {"run_id": run_id, "step": step, "world": "Sim", "synthetic": True,
              "command": shlex.join(argv), "argv_digest": digest(encoded(argv)), "exit_code": exit_code,
              "refusal_code": refusal, "duration_ms": duration,
              "output_digests": {"stdout": digest(process.stdout), "stderr": digest(process.stderr)},
              "detail": {"inputs_digest": inputs, "expected": expected, "matched_expected": not errors,
                         "errors": errors, "spawn_error": getattr(process, "spawn_error", None)}}
    if fixture is not None:
        record["detail"].update(fixture=fixture, test_exit_code=process.returncode)
    with (out / "smoke_log.jsonl").open("ab") as stream:
        stream.write(encoded(record) + b"\n")
examples = ["exchange_round_trip", "journal_round_trip", "cell_round_trip"]
if prebuilt != "1":
    cargo = ["rch", "--no-self-healing", "exec", "--", "env", f"CARGO_TARGET_DIR={target}", "cargo"]
    for step, command in [
        ("build-gate-test", ["test", "--no-run", "--quiet", "--locked", "-p", "fquarry-ledger", "--test", "gate_ledger_01"]),
        ("build-ledger-examples", ["build", "--quiet", "--locked", "-p", "fquarry-ledger"]
         + [word for name in examples for word in ("--example", name)]),
    ]:
        process, duration = execute(step, cargo + command)
        if process.returncode != 0:
            log(step, cargo + command, process, duration, {"exit_code": 0}, [f"build exit {process.returncode}"])
            print(f"BD-008: {step} exit {process.returncode}; build log: {out / 'smoke_log.jsonl'}")
            raise SystemExit(8)
# Cargo keeps a test binary in debug/deps, or newer versions in the package's own folder under debug/build.
candidates = [path for folder in ("deps", "build/fquarry-ledger/*/out")
              for path in (target / "debug").glob(f"{folder}/gate_ledger_01-*")
              if not path.suffix and os.access(path, os.X_OK)]
if not candidates:
    print(f"BD-008: no gate_ledger_01 test binary under {target / 'debug'}", file=sys.stderr)
    raise SystemExit(5)
gate = str(max(candidates, key=lambda path: path.stat().st_mtime))

# By hand from plan sections 13.7 and 33.5. The cell opens with 100 st; a shipment takes 60 st, or 20 st in step 10,
# exactly once. Columns: stock, reserved and debited st; frames and distinct effects in the journal; whether the
# last request moved the head; its disposition; the refusal seen on the way.
STEPS = [
    ("01-open-empty-cell", "open_empty_cell", 100, 0, 0, 0, 0, False, None, None, 0),
    ("02-cas-put-and-verify", "cas_put_and_verify", 100, 0, 0, 0, 0, False, None, None, 0),
    ("03-reserve-60", "reserve_sixty", 100, 60, 0, 1, 1, True, "Committed", None, 0),
    ("04-fulfil-60", "reserve_and_fulfil_sixty", 40, 0, 60, 2, 2, True, "Committed", None, 0),
    ("05-interruption", "interrupted_before_head_replacement", 40, 0, 60, 2, 2, True, "Committed", "FQUARRY-REF-235", 5),
    ("06-lost-acknowledgement", "lost_acknowledgement", 40, 0, 60, 2, 2, True, "Committed", "FQUARRY-REF-310", 9),
    ("07-exact-retry", "exact_retry", 40, 0, 60, 2, 2, False, "Committed", None, 0),
    ("08-changed-payload", "changed_payload", 40, 0, 60, 2, 2, False, None, "FQUARRY-REF-306", 6),
    ("09-new-occurrence", "new_occurrence_same_transition", 40, 0, 60, 3, 2, True, "Committed", None, 0),
    ("10-ticket-accepted-twice", "twenty_ton_ticket_accepted_twice", 80, 0, 20, 3, 2, True, "Committed", None, 0),
    ("11-verify-final-head", "verify_final_head", 40, 0, 60, 2, 2, False, "Committed", None, 0),
]
MARK, heads, failed = "gate_ledger_01 {", {}, []
ROSTER = json.loads(pathlib.Path("crates/fquarry-ledger/tests/fixtures/bd008_roster.json").read_text())
if [row[0] for row in STEPS] != [row["step"] for row in ROSTER["steps"]]:
    print("BD-008: these steps are not the registered ones", file=sys.stderr)
    sys.exit(5)

for step, case, stock, reserved, debited, frames, effects, moved, disposition, refusal, code in STEPS:
    argv = [gate, case, "--exact", "--nocapture"]
    process, duration = execute(step, argv)
    expected = {"case": case, "stock_st": str(stock), "reserved_st": str(reserved), "debited_st": str(debited),
                "frames": frames, "effects": effects, "disposition": disposition, "refusal_code": refusal,
                "exit_code": code}
    text, fixture, errors = process.stdout.decode(errors="replace"), {}, []
    if process.returncode != 0:
        errors.append(f"test exit {process.returncode}")
    if "test result: ok. 1 passed; 0 failed; 0 ignored" not in text:
        errors.append("the named test did not run and pass")
    lines = [line[line.index(MARK) + len(MARK) - 1:] for line in text.splitlines() if MARK in line]
    if len(lines) == 1:
        fixture = json.loads(lines[0])
        before, after = fixture.get("head_before"), fixture.get("head_after")
        heads[case] = (before, after)
        errors += [f"{key} is {fixture.get(key)!r}, expected {value!r}" for key, value in expected.items() if fixture.get(key) != value]
        if (before != after) != moved:
            errors.append(f"head moved: {before != after}, expected {moved}")
    else:
        errors.append(f"{len(lines)} fixture lines, expected 1")
    # The same requests give the same bytes, so the heads of separate cells must agree.
    reserve_head = heads.get("reserve_sixty", (None, None))[1]
    final_head = heads.get("reserve_and_fulfil_sixty", (None, None))[1]
    same = {"open_empty_cell": None, "cas_put_and_verify": None, "reserve_sixty": None,
            "reserve_and_fulfil_sixty": reserve_head, "interrupted_before_head_replacement": reserve_head,
            "lost_acknowledgement": reserve_head, "exact_retry": final_head, "changed_payload": final_head,
            "new_occurrence_same_transition": final_head, "verify_final_head": final_head}
    if case in same and fixture.get("head_before") != same[case]:
        errors.append("the head before this step differs from the step that made it")
    log(step, argv, process, duration, expected | {"head_moved": moved}, errors, fixture)
    print(f"{step:26} {'ok' if not errors else '; '.join(errors)}")
    failed += [step] if errors else []
if failed:
    print(f"BD-008: {len(failed)} of {len(STEPS)} steps failed; log: {out / 'smoke_log.jsonl'}")
    raise SystemExit(8)
argv = [str(target / "debug/examples/exchange_round_trip"), str(out / "store")]
process, duration = execute("bytes-exchange-round-trip", argv)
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
log("bytes-exchange-round-trip", argv, process, duration, expected, errors)
if errors:
    print(f"BD-008: {'; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
    raise SystemExit(8)
argv = [str(target / "debug/examples/journal_round_trip"), str(out / "journal-store")]
process, duration = execute("bytes-journal-round-trip", argv)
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
log("bytes-journal-round-trip", argv, process, duration, expected, errors)
if errors:
    print(f"BD-008: {'; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
    raise SystemExit(8)
argv = [str(target / "debug/examples/cell_round_trip"), str(out / "active-cell")]
process, duration = execute("bytes-cell-round-trip", argv)
expected = {"stock_dry_short_tons": "40", "reserved_dry_short_tons": "0", "free_dry_short_tons": "40",
            "entries": 4, "original_effects": 2, "aliases": 1, "refused_requests": 1, "tip_sequence": "3"}
errors = []
try:
    assert process.returncode == 0, f"cell example exit {process.returncode}"
    value = json.loads(process.stdout)
    assert value["schema"] == "fquarry.example.cell-round-trip.v1" and value["synthetic"] is True, "cell synthetic schema"
    assert value["surface"] == "standalone-example-not-a-registered-command", "cell example surface"
    assert value["scope"] == "local-fenced-publication-candidate", "local cell candidate scope"
    assert value["status"] == "ok" and value["exit_code"] == 0 and value["refusal_code"] is None, "cell disposition"
    assert value["opening_dry_short_tons"] == "100" and all(value[k] == v for k, v in expected.items()), "cell known answer"
    assert all(value[k] is True for k in ["reopened", "alias_original_matched", "exact_retry_unchanged", "shared_balance_refused"]), "cell reopen, retry and admission"
    cell_root = out / "active-cell"
    head_raw = (cell_root / "HEAD").read_bytes()
    head = json.loads(head_raw)
    assert head_raw == encoded(head), "canonical active head"
    assert head == {"schema": "fquarry.cell-head.v1", "tip": {"digest": value["tip_digest"], "sequence": "3"}}, "actual active head matches report"
    context_raw = (cell_root / "CONTEXT").read_bytes()
    context = json.loads(context_raw)
    assert context_raw == encoded(context), "canonical durable context"
    assert context == {"schema": "fquarry.cell-context.v1", "cell": "synthetic-company-001",
                       "world": {"Sim": ["synthetic-run-001", "synthetic-world-001"]}, "cut": "synthetic-cut-001"}, "empty and active cell context"
    fence_raw = (cell_root / "FENCE").read_bytes()
    fence = json.loads(fence_raw)
    assert fence_raw == encoded(fence) and fence["schema"] == "fquarry.cell-fence.v1", "canonical writer fence"
    assert int(fence["epoch"]) >= 1 and (cell_root / "LOCK").is_file(), "permanent writer lock and epoch"
    assert not (cell_root / "RECOVERY").exists(), "publication cleanup complete"
    cursor, records = head["tip"]["digest"], []
    objects = cell_root / "objects"
    for sequence in [3, 2, 1, 0]:
        raw = (objects / cursor).read_bytes()
        assert digest(raw) == cursor and raw[:6] == b"FQRY\x00\x01", "active frame identity"
        assert len(raw) == int.from_bytes(raw[6:14], "big") + 18, "active frame exact length"
        assert zlib.crc32(raw[:-4]) == int.from_bytes(raw[-4:], "big"), "active frame independent CRC"
        frame = json.loads(raw[14:-4])
        assert raw[14:-4] == encoded(frame) and frame["schema"] == "fquarry.journal-frame.v1", "active canonical frame"
        assert frame["sequence"] == str(sequence) and 1 <= int(frame["epoch"]) <= int(fence["epoch"]), "active sequence and fenced epoch"
        assert all(frame[k] == context[k] for k in ["cell", "world", "cut"]), "active frame context"
        body = (objects / frame["body"]).read_bytes()
        assert len(body) == int(frame["body_bytes"]) and digest(body) == frame["body"], "active body integrity"
        payload = json.loads(body)
        assert body == encoded(payload) and payload["schema"] == "fquarry.journal-effect.v1", "active canonical payload"
        records.append((cursor, frame, payload))
        if sequence:
            assert frame["previous"]["kind"] == "head", "active predecessor"
            cursor = frame["previous"]["digest"]
        else:
            assert frame["previous"] == {"kind": "genesis"}, "active explicit genesis"
    stock, reserved, aliases, refusals, last_epoch = 100, 0, 0, 0, 0
    originals, occurrences = {}, set()
    for digest_value, frame, payload in reversed(records):
        assert int(frame["epoch"]) >= last_epoch, "active epochs do not regress"
        last_epoch = int(frame["epoch"])
        identity = frame["identity"]
        assert identity["occurrence"] not in occurrences, "unique durable occurrences"
        occurrences.add(identity["occurrence"])
        semantic = json.loads(payload["semantics"])
        assert semantic["event"] == identity["transition"] and semantic["unit"] == "dry-short-ton" and semantic["synthetic"] is True, "active semantic basis"
        assert semantic["quantity"] == "60", "fixture quantity"
        if payload["original"] is not None:
            original, original_identity, original_semantic = originals[payload["original"]["frame"]]
            assert payload["original"] == original, "active alias exact receipt"
            assert {k: v for k, v in identity.items() if k != "occurrence"} == {k: v for k, v in original_identity.items() if k != "occurrence"}, "active alias business identity"
            assert semantic == original_semantic, "active alias semantics"
            aliases += 1
            continue
        if frame["disposition"] == "Refused":
            assert identity["phase"] == "Reserved" and stock - reserved < 60, "refused reservation exceeds free stock"
            refusals += 1
            continue
        assert frame["disposition"] == "Committed", "active original disposition"
        if identity["phase"] == "Reserved":
            assert stock - reserved >= 60, "admitted reservation fits"
            reserved += 60
        else:
            assert identity["phase"] == "Fulfilled" and reserved >= 60, "admitted fulfilment fits residual"
            reserved -= 60
            stock -= 60
        originals[digest_value] = ({"frame": digest_value, "sequence": frame["sequence"], "disposition": "Committed"}, identity, semantic)
    assert (stock, reserved, stock - reserved, len(originals), aliases, refusals) == (40, 0, 40, 2, 1, 1), "independent active stock and disposition fold"
except (AssertionError, ValueError, KeyError, TypeError, OSError, IndexError) as error:
    errors.append(str(error))
log("bytes-cell-round-trip", argv, process, duration, expected, errors)
print(f"BD-008: {'eleven steps matched; exchange, journal and fenced cell bytes matched' if not errors else '; '.join(errors)}; producer log: {out / 'smoke_log.jsonl'}")
raise SystemExit(8 if errors else 0)
PY
