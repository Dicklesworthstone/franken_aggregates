#!/usr/bin/env bash
# BD-011 (INT-AS-001 subprocess supervision, budgets, timeout/reap, and cancellation)
# 9-step BD-017 hash-linked logged e2e harness (zero bash heredocs).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD011_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd011_e2e_$$}"
mkdir -p "$OUT_DIR/cells"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD011_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD011_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
WORKER_BIN="${BD011_WORKER_BIN:-$TARGET_DIR/debug/fquarry-test-worker}"
ROSTER="$REPO_ROOT/crates/fquarry-runtime/tests/fixtures/bd011_roster.json"

for bin in "$XTASK_BIN" "$FQUARRY_BIN" "$WORKER_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry, and fquarry-test-worker first)" >&2
    exit 8
  fi
done

RUN_ID="${BD011_RUN_ID:-bd011-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"
RUNNER_KIND="${BD011_RUNNER_KIND:-rch}"
RUNNER_HOST="${BD011_RUNNER_HOST:-$(hostname -s)}"

TARGET_TRIPLE="$(rustc -vV 2>/dev/null | awk '/^host:/{print $2}')"
TARGET_TRIPLE="${TARGET_TRIPLE:-unknown-target}"

sha256_file() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

GRAPH_DIGEST="uncomputed"

log_step() {
  local step="$1" world="$2" exp_exit="$3" exp_ref="$4" cmd_str="$5" out_file="$6" in_dig="$7" act_exit="$8" dur="$9" verb_id="${10}" occ_id="${11}" cls_hint="${12}"
  if [[ "$act_exit" != "$exp_exit" ]]; then
    echo "FAIL step=$step expected exit=$exp_exit got=$act_exit" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi
  local parsed
  parsed="$(python3 -c '
import json, sys
exp_ref, cls_hint = sys.argv[1], sys.argv[2]
raw = open(sys.argv[3], "rb").read()
ref = ""
pid = 0
deadline = 0
sig = -1
wait_st = "none"
reap_obs = False
rel_seq = 0
frame_delta = 0
cls = cls_hint
rcpt = "none"
try:
    d = json.loads(raw)
    if isinstance(d, dict):
        if isinstance(d.get("refusal"), dict):
            ref = str(d["refusal"].get("code") or "")
        data = d.get("data") or {}
        if isinstance(data, dict):
            cls = str(data.get("classification") or cls)
            if "committed_frame_delta" in data and data["committed_frame_delta"] is not None:
                frame_delta = int(data["committed_frame_delta"])
            pw = data.get("process_witness") or {}
            if isinstance(pw, dict):
                pid = int(pw.get("pid") or 0)
                deadline = int(pw.get("deadline_ms") or 0)
                if pw.get("signal_sent") is not None:
                    sig = int(pw["signal_sent"])
                wc = pw.get("wait_exit_code")
                ws = pw.get("wait_signal")
                wait_st = f"code={wc},sig={ws}"
                reap_obs = bool(pw.get("reap_observed", False))
                rel_seq = int(pw.get("reservation_release_seq") or 0)
        rcpts = d.get("receipts") or []
        if rcpts and isinstance(rcpts[0], dict):
            rcpt = str(rcpts[0].get("digest") or "none")
except Exception:
    pass
if exp_ref and ref != exp_ref:
    sys.stderr.write(f"step refusal mismatch: expected {exp_ref}, got {ref}\n")
    sys.exit(1)
print(f"{ref}|{pid}|{deadline}|{sig}|{wait_st}|{reap_obs}|{rel_seq}|{frame_delta}|{cls}|{rcpt}")
' "$exp_ref" "$cls_hint" "$out_file")"
  local ref pid deadline sig wait_st reap_obs rel_seq frame_delta cls rcpt
  IFS='|' read -r ref pid deadline sig wait_st reap_obs rel_seq frame_delta cls rcpt <<< "$parsed"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -c 'import json,sys; print(json.dumps({"classification":sys.argv[1],"committed_frame_delta":int(sys.argv[2]),"deadline":int(sys.argv[3]),"graph_digest":sys.argv[4],"inputs_digest":sys.argv[5],"occurrence_id":sys.argv[6],"reap_observation":sys.argv[7]=="True","receipt_id":sys.argv[8],"reservation_release_sequence":int(sys.argv[9]),"signal_sent":int(sys.argv[10]),"target_triple":sys.argv[11],"verb_id":sys.argv[12],"wait_status":sys.argv[13],"worker_pid":int(sys.argv[14])}, sort_keys=True))' \
    "$cls" "$frame_delta" "$deadline" "$GRAPH_DIGEST" "$in_dig" "$occ_id" "$reap_obs" "$rcpt" "$rel_seq" "$sig" "$TARGET_TRIPLE" "$verb_id" "$wait_st" "$pid")"
  local args=(e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$act_exit"
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json")
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: graph (check-stack-use on pinned asupersync=0.7.0 slim+process)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
"$XTASK_BIN" check-stack-use --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST" >"$OUT_DIR/graph.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
GRAPH_DIGEST="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(d["target_graphs"][0]["graph_digest"])' "$OUT_DIR/graph.json")"
log_step "graph" "Reality" 0 "" "xtask check-stack-use" "$OUT_DIR/graph.json" "$(sha256_file "$REPO_ROOT/franken-stack.lock")" 0 "$((t1 - t0))" "intake" "none" "GraphVerified"

# Step 2: lab-cancel (registered 1,000-seed LabRuntime protocol + cancellation/obligation schedules)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-runtime --test supervise_and_lab lab_runtime_1000_seed_determinism_protocol_and_all_adverse_schedules -- --nocapture >"$OUT_DIR/lab_cancel.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "lab-cancel" "Sim" 0 "" "cargo test -p fquarry-runtime lab_runtime_1000_seed" "$OUT_DIR/lab_cancel.log" "$GRAPH_DIGEST" 0 "$((t1 - t0))" "intake" "lab-occ-1" "LabDeterministic1000Seeds"

# Prepare synthetic Sim scenario & bound request JSON (zero heredocs)
python3 -c '
import json, sys
scenario = {
  "schema": "fquarry.synthetic-scenario.v1",
  "synthetic": True,
  "world": {"Sim": ["bd011-run", "bd011-world"]},
  "company": "synthetic-company",
  "evidence_cut": "synthetic-cut",
  "scope": {"asset": "synthetic-quarry", "support": "synthetic-shift", "interval": {"start": "0", "end": "1000"}},
  "evaluated_at": "100",
  "resources": [
    {"id": "stock", "unit": "dry-short-ton", "quantum": "one-dry-short-ton", "opening": "100", "authority_ceiling": "100"},
    {"id": "slots", "unit": "minute", "quantum": "one-loading-minute", "opening": "80", "authority_ceiling": "80"},
    {"id": "headroom", "unit": "cubic-metre", "quantum": "one-cubic-metre", "opening": "12", "authority_ceiling": "12"}
  ],
  "permit_coverage": "Authorized",
  "permit_enforcement": "NoActiveHold",
  "mandate_revoked": False
}
json.dump(scenario, open(sys.argv[1], "w"), sort_keys=True)
' "$OUT_DIR/scenario.json"

init_cell() {
  local cdir="$1" rfile="$2"
  "$FQUARRY_BIN" intake --cell "$cdir" --initialize "$OUT_DIR/scenario.json" --json >"$OUT_DIR/init_$(basename "$cdir").json"
  python3 -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]["next_request"]; json.dump(d, open(sys.argv[2], "w"), sort_keys=True)' \
    "$OUT_DIR/init_$(basename "$cdir").json" "$rfile"
}

# Step 3: timeout-reap — fixture worker exceeds deadline through ordinary `fquarry intake`
init_cell "$OUT_DIR/cells/c_timeout" "$OUT_DIR/req_timeout.json"
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
set +e
"$FQUARRY_BIN" intake --cell "$OUT_DIR/cells/c_timeout" --input "$OUT_DIR/req_timeout.json" \
  --worker-bin "$WORKER_BIN" --worker-mode sleep --worker-sleep-ms 5000 --timeout-ms 80 --json >"$OUT_DIR/timeout_reap.json" 2>"$OUT_DIR/timeout_reap.err"
rc=$?
set -e
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
# Independent OS verification that the spawned PID is gone AND reap_seq < release_seq
python3 -c '
import json, os, sys
d = json.load(open(sys.argv[1]))["data"]
pw = d["process_witness"]
pid = int(pw["pid"])
assert pid > 0, "expected nonzero pid"
assert pw["reap_observed"] is True, "expected reap_observed=true"
assert pw["pgid_gone"] is True, "expected pgid_gone=true"
assert int(pw["reap_seq"]) < int(pw["reservation_release_seq"]), "G-RT-1 reap must precede release"
assert d["committed_frame_delta"] == 0
try:
    os.kill(pid, 0)
    sys.stderr.write(f"FAIL: pid {pid} still alive after timeout/reap\n")
    sys.exit(1)
except ProcessLookupError:
    pass
' "$OUT_DIR/timeout_reap.json"
log_step "timeout-reap" "Sim" 5 "FQUARRY-REF-532" "fquarry intake --worker-mode sleep --timeout-ms 80" "$OUT_DIR/timeout_reap.json" "$(sha256_file "$OUT_DIR/req_timeout.json")" "$rc" "$((t1 - t0))" "intake" "reserve-1" "ProvenPreCommitAbort"

# Step 4: cancel-pre — zero-ms deadline / cancel before publication -> zero effects, exit 5, FQUARRY-REF-532
init_cell "$OUT_DIR/cells/c_cancel_pre" "$OUT_DIR/req_cancel_pre.json"
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
set +e
"$FQUARRY_BIN" intake --cell "$OUT_DIR/cells/c_cancel_pre" --input "$OUT_DIR/req_cancel_pre.json" --timeout-ms 0 --json >"$OUT_DIR/cancel_pre.json" 2>"$OUT_DIR/cancel_pre.err"
rc=$?
set -e
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "cancel-pre" "Sim" 5 "FQUARRY-REF-532" "fquarry intake --timeout-ms 0" "$OUT_DIR/cancel_pre.json" "$(sha256_file "$OUT_DIR/req_cancel_pre.json")" "$rc" "$((t1 - t0))" "intake" "reserve-1" "ProvenPreCommitAbort"

# Step 5: cancel-post — interruption after publication with witness withheld -> exit 9, FQUARRY-REF-310
init_cell "$OUT_DIR/cells/c_cancel_post" "$OUT_DIR/req_cancel_post.json"
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
set +e
"$FQUARRY_BIN" intake --cell "$OUT_DIR/cells/c_cancel_post" --input "$OUT_DIR/req_cancel_post.json" \
  --worker-bin "$WORKER_BIN" --worker-mode ok --withhold-ack --json >"$OUT_DIR/cancel_post.json" 2>"$OUT_DIR/cancel_post.err"
rc=$?
set -e
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import json, sys
env = json.load(open(sys.argv[1]))
acts = env["next_actions"]
assert len(acts) == 1 and acts[0]["argv"][1:3] == ["action", "status"], f"expected ONLY action status next_action, got {acts}"
' "$OUT_DIR/cancel_post.json"
log_step "cancel-post" "Sim" 9 "FQUARRY-REF-310" "fquarry intake --worker-mode ok --withhold-ack" "$OUT_DIR/cancel_post.json" "$(sha256_file "$OUT_DIR/req_cancel_post.json")" "$rc" "$((t1 - t0))" "intake" "reserve-1" "PostCommitUnknown"

# Step 6: recover — action status on original occurrence resolves to exact 1 effect
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
"$FQUARRY_BIN" action status --cell "$OUT_DIR/cells/c_cancel_post" --occurrence reserve-1 --json >"$OUT_DIR/recover.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]
assert d["status"] == "Recorded" and d["balances"]["stock"]["reserved"] == "60"
' "$OUT_DIR/recover.json"
log_step "recover" "Sim" 0 "" "fquarry action status --occurrence reserve-1" "$OUT_DIR/recover.json" "$(sha256_file "$OUT_DIR/cancel_post.json")" 0 "$((t1 - t0))" "action.status" "reserve-1" "PostCommitWitnessed"

# Step 7: fresh-while-unknown — install pending RECOVERY marker & verify fresh occurrence held (exit 9, 0 second effects)
python3 -c '
import json, os, sys
cell = os.path.join(sys.argv[1], "cell")
head = json.load(open(os.path.join(cell, "HEAD")))
fence = json.load(open(os.path.join(cell, "FENCE")))
marker = {"candidate": head["tip"], "epoch": fence["epoch"], "occurrence": "reserve-1", "old": None, "schema": "fquarry.cell-recovery.v1"}
with open(os.path.join(cell, "RECOVERY"), "w") as f:
    f.write(json.dumps(marker, separators=(",", ":"), sort_keys=True))
req = json.load(open(sys.argv[2]))
req["identity"]["occurrence"] = "fresh-occ-2"
json.dump(req, open(sys.argv[3], "w"), sort_keys=True)
' "$OUT_DIR/cells/c_cancel_post" "$OUT_DIR/req_cancel_post.json" "$OUT_DIR/req_fresh.json"

t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
set +e
"$FQUARRY_BIN" intake --cell "$OUT_DIR/cells/c_cancel_post" --input "$OUT_DIR/req_fresh.json" \
  --worker-bin "$WORKER_BIN" --worker-mode ok --json >"$OUT_DIR/fresh_while_unknown.json" 2>"$OUT_DIR/fresh_while_unknown.err"
rc=$?
set -e
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import json, sys
env = json.load(open(sys.argv[1]))
acts = env["next_actions"]
assert len(acts) == 1 and acts[0]["argv"][1:3] == ["action", "status"], f"expected ONLY action status next_action, got {acts}"
assert "--occurrence=reserve-1" in acts[0]["argv"], f"expected --occurrence=reserve-1 in {acts[0]}"
assert not any("fresh-occ-2" in tok for tok in acts[0]["argv"]), f"must not echo fresh-occ-2 in {acts[0]}"
' "$OUT_DIR/fresh_while_unknown.json"
log_step "fresh-while-unknown" "Sim" 9 "FQUARRY-REF-310" "fquarry intake fresh occurrence while Unknown" "$OUT_DIR/fresh_while_unknown.json" "$(sha256_file "$OUT_DIR/req_fresh.json")" "$rc" "$((t1 - t0))" "intake" "fresh-occ-2" "PostCommitUnknown"

# Step 8: io-failure — worker I/O failure before effect -> exit 5, FQUARRY-REF-532
init_cell "$OUT_DIR/cells/c_io_fail" "$OUT_DIR/req_io_fail.json"
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
set +e
"$FQUARRY_BIN" intake --cell "$OUT_DIR/cells/c_io_fail" --input "$OUT_DIR/req_io_fail.json" \
  --worker-bin "$WORKER_BIN" --worker-mode io-fail --json >"$OUT_DIR/io_failure.json" 2>"$OUT_DIR/io_failure.err"
rc=$?
set -e
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "io-failure" "Sim" 5 "FQUARRY-REF-532" "fquarry intake --worker-mode io-fail" "$OUT_DIR/io_failure.json" "$(sha256_file "$OUT_DIR/req_io_fail.json")" "$rc" "$((t1 - t0))" "intake" "reserve-1" "ProvenPreCommitAbort"

# Step 9: aggtime — INV-CORE-3 check that AggTime and evidence_cut are unchanged by host timeout
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
"$FQUARRY_BIN" action status --cell "$OUT_DIR/cells/c_timeout" --occurrence reserve-1 --json >"$OUT_DIR/aggtime.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import json, sys
t = json.load(open(sys.argv[1]))["data"]
s = json.load(open(sys.argv[2]))["data"]
assert t["agg_time_at_head"] == "100" and s["at"] == "100"
assert t["evidence_cut_at_head"] == "synthetic-cut" and s["evidence_cut"] == "synthetic-cut"
assert s["head"] is None and s["status"] == "AbsentAtHead"
' "$OUT_DIR/timeout_reap.json" "$OUT_DIR/aggtime.json"
log_step "aggtime" "Sim" 0 "" "verify INV-CORE-3 AggTime and evidence_cut unchanged after host timeout" "$OUT_DIR/aggtime.json" "$(sha256_file "$OUT_DIR/timeout_reap.json")" 0 "$((t1 - t0))" "action.status" "reserve-1" "InvCore3Verified"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-011 e2e passed: 9/9 hash-linked steps verified on $TARGET_TRIPLE ($SUMMARY_PATH)"
