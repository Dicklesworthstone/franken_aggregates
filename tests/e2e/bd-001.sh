#!/usr/bin/env bash
# BD-001 standalone smoke log: both graph checks on one clean tree, the scope controls and the BD-066 hand-off set.
#
# Preregistered steps, in this order (plan sections 36.7, 40.3 and 47):
#   1. allowlist       `xtask check-allowlist` on an export of one commit; exit 0
#   2. stack-use       `xtask check-stack-use` on the same export; exit 0
#   3. manifest-match  for each target, `check-allowlist` run again with the runner and the environment that
#                      BD-001.02's build receipt records gives the clean build manifest digest inside that receipt,
#                      and the receipt's graph was resolved from the Cargo.lock of this commit
#   4. controls        the 1 + 12 frozen scope controls; 13/13 expected outcomes
#   5. handoff         one digest over the lock and the two receipts, whose rows and builds are not admitted
#
# Run bd-001.02.sh first, on the same commit, and give the path of its log in BD001_STACK_LOG: its two
# `*.receipt.json` files lie beside that log. Needs XTASK_BIN, a prebuilt `xtask` for this host.
# Exit 0: every step matched. 8: a step differed. 5: an input is missing. It writes no verdict: BD-068 checks the
# log at M0.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
XTASK_BIN="${XTASK_BIN:?set XTASK_BIN to a prebuilt xtask}"
STACK_LOG="${BD001_STACK_LOG:?set BD001_STACK_LOG to the log of bd-001.02.sh}"
COMMIT="$(git rev-parse --verify "${BD001_COMMIT:-HEAD}^{commit}")"
RUN_ID="${RUN_ID:-bd-001-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD001_OUT_DIR:-out/bd-001/$RUN_ID}"
RUNNER=(--runner-kind "${FQUARRY_RUNNER_KIND:-DsrHost}" --runner-host "${FQUARRY_RUNNER_HOST:-$(hostname -s)}")
[[ ! -e "$OUT" ]] || { echo "bd-001: $OUT exists; use a new RUN_ID" >&2; exit 5; }
mkdir -p "$OUT"
for step in build-aarch64 build-x86_64; do
  cp "${STACK_LOG%.jsonl}.$step.receipt.json" "$OUT/$step.receipt.json" || exit 5
done
TREE="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-001.XXXXXX")"
git archive "$COMMIT" | tar -xf - -C "$TREE"

# step NAME -- COMMAND...   Runs COMMAND, checks what it printed and appends one record.
step() {
  python3 -I - "$OUT" "$TREE" "$RUN_ID" "$COMMIT" "$@" <<'PY'
import json, os, pathlib, subprocess, sys, time
out, tree = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
run_id, commit, name, dashes, *command = sys.argv[3:]
def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, stdout=subprocess.PIPE, check=True).stdout.decode().strip()
def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
def run(argv, env=None):
    done = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
    try:
        return done.returncode, done.stdout, json.loads(done.stdout)
    except ValueError:
        return done.returncode, done.stdout + done.stderr, {}
receipts = {s: json.loads((out / f"build-{s}.receipt.json").read_bytes())["receipt"] for s in ("aarch64", "x86_64")}
targets = {"aarch64": "aarch64-apple-darwin", "x86_64": "x86_64-unknown-linux-gnu"}
stack_lock = (tree / "franken-stack.lock").read_bytes()
started, problems, detail, code, raw = time.monotonic_ns(), [], {}, 0, b""
def require(holds, problem):
    if not holds:
        problems.append(problem)

if name in ("allowlist", "stack-use", "controls"):
    code, raw, report = run(command)
    require(code == 0, f"exit {code}, expected 0")
if name == "allowlist":
    detail["build_manifest_digest"] = report.get("build_manifest_digest")
    require(report.get("report", {}).get("violations") == [], "the scope check reports violations")
elif name == "stack-use":
    detail["stack_lock_digest"], detail["admission_state"] = report.get("lock_digest"), report.get("admission_state")
    require(report.get("violations") == [], "the stack check reports violations")
    require(detail["admission_state"] == "CandidateOnly", "the candidate claims admission")
elif name == "controls":
    seen = {e["control_id"]: (e["report"]["exit_code"], e["report"]["refusal_code"]) for e in report.get("executions", [])}
    expected = {"P1": (0, None), **{f"N{i}": (8, "FQUARRY-REF-534") for i in range(1, 13)}}
    detail["outcomes"] = {control: list(outcome) for control, outcome in seen.items()}
    detail["matched"] = sum(seen.get(c) == o for c, o in expected.items())
    require(seen == expected, "a control ended with another outcome")
elif name == "manifest-match":
    lock_digest = b3((tree / "Cargo.lock").read_bytes())
    for short, receipt in receipts.items():
        runner, recorded = receipt["build_manifest"]["runner"], dict(receipt["build_manifest"]["allowlisted_env"])
        # The manifest also covers the build's own variables, so the caller's LANG or runner name must not enter it.
        exit_code, output, report = run(command + ["--target", targets[short], "--runner-kind", runner["kind"],
                                                   "--runner-host", runner["host"]],
                                        {"PATH": os.environ["PATH"], **recorded})
        raw, code = raw + output, max(code, exit_code)
        digest, graph = report.get("build_manifest_digest"), receipt["target_graph"]
        detail[short] = {"build_manifest_digest": digest, "graph_digest": graph["graph_digest"],
                         "feature_union_digest": graph["feature_union_digest"], "runner": runner["host"],
                         "build_env": recorded}
        require(exit_code == 0, f"{short}: exit {exit_code}, expected 0")
        require(digest is not None and digest == receipt["runner"]["clean_input_manifest"],
                f"{short}: the receipt describes another clean build manifest than {digest}")
        require(graph["lock_digest"] == lock_digest, f"{short}: the graph comes from another Cargo.lock")
        require(len(graph["runtime_package_ids"]) == 1, f"{short}: not exactly one asupersync package")
elif name == "handoff":
    files = {"franken-stack.lock": stack_lock,
             **{f"build-{s}.receipt.json": (out / f"build-{s}.receipt.json").read_bytes() for s in receipts}}
    detail["files"] = {path: b3(data) for path, data in files.items()}
    detail["handoff_digest"] = b3(canonical(detail["files"]))
    raw = canonical(detail)
    require(not any(line.startswith(b"admission_witness") for line in stack_lock.splitlines()), "a lock row is admitted")
    for short, receipt in receipts.items():
        require(receipt["target"] == targets[short] == receipt["target_graph"]["target"], f"{short}: wrong target")
        require(receipt["status"] == "Succeeded", f"{short}: the build did not succeed")
        require(receipt["admitted"] is False, f"{short}: a producer's receipt claims admission")
else:
    raise SystemExit(f"unknown step {name}")
# Every record names the same inputs: the clean build manifest that the first step printed for this tree.
if name != "allowlist":
    try:
        report = json.loads((out / "allowlist.json").read_bytes())
    except ValueError:
        report = {}
manifest = report.get("build_manifest_digest")
require(manifest is not None, "the first step printed no clean build manifest digest")
if problems:
    code = code or 8
record = {
    "run_id": run_id, "step": name, "world": "Reality", "command": " ".join(command),
    "argv_digest": b3("\0".join(command).encode()), "exit_code": code,
    "refusal_code": "FQUARRY-REF-534" if problems and name in ("allowlist", "controls") else
                    "FQUARRY-REF-530" if problems else None,
    "duration_ms": (time.monotonic_ns() - started) // 1_000_000, "output_digests": {"stdout": b3(raw)},
    "detail": {"commit": commit, "inputs_digest": manifest, "problems": problems, **detail},
}
(out / f"{name}.json").write_bytes(raw)
with open(out / "smoke.jsonl", "ab") as log:
    log.write(canonical(record) + b"\n")
print(f"{name}: exit {code} {'; '.join(problems)}")
raise SystemExit(8 if problems else 0)
PY
}

FAILED=0
step allowlist -- "$XTASK_BIN" check-allowlist --root "$TREE" "${RUNNER[@]}" || FAILED=8
step stack-use -- "$XTASK_BIN" check-stack-use --root "$TREE" "${RUNNER[@]}" || FAILED=8
step manifest-match -- "$XTASK_BIN" check-allowlist --root "$TREE" || FAILED=8
step controls -- "$XTASK_BIN" check-allowlist --controls-dir "$TREE/crates/xtask/tests/scope_controls" --run-controls ||
  FAILED=8
step handoff -- b3sum franken-stack.lock build-aarch64.receipt.json build-x86_64.receipt.json || FAILED=8
STEPS="$(jq -r .step "$OUT/smoke.jsonl" | paste -sd, -)"
[[ "$STEPS" == "allowlist,stack-use,manifest-match,controls,handoff" ]] || { echo "wrong steps: $STEPS" >&2; FAILED=8; }
echo "smoke log: $OUT/smoke.jsonl (exported tree: $TREE)"
exit "$FAILED"
