#!/usr/bin/env bash
# BD-024.01 (fq-ee5): GATE-SURF-02 M0 envelope conformance, 12 BD-017 steps.
#
# Runs PRE-BUILT binaries only; this script never calls `cargo`:
#   fquarry            (package fquarry-cli)          BD024_01_FQUARRY_BIN
#   xtask              (BD-017 `e2e-log`)              BD024_01_XTASK_BIN
#   gate_surf_02_case  (fquarry-cli example)           BD024_01_CASE_BIN
#   node               (tests/conformance/js/)         BD024_01_NODE_BIN or FQUARRY_NODE_BIN
# Defaults are ${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/{fquarry,xtask,examples/gate_surf_02_case}.
# Build them first, for example:
#   cargo build --locked -p xtask --bins && cargo build --locked -p fquarry-cli --bins --examples
#
# Every command's exit code is captured from the process itself and compared with the
# exit it is expected to have. A mismatch, a failed assertion or a refused log write
# stops the run with exit 8. The script writes one BD-017 record per acceptance-criteria
# step, in AC order, against the frozen step roster
# crates/fquarry-cli/tests/fixtures/bd024_01_roster.json. The nine exit-class examples
# come from the frozen GATE-SURF-02 roster crates/fquarry-cli/tests/fixtures/gate_surf_02_roster.json.
#
# Producer self-check only (PassSelfVerified); never GateVerdict::Pass.
# Known gap, step 9 `parity-verifier`: `fquarry-verify` has no signed-byte parity entry
# point. The verifier-side recomputation runs in gate_surf_02_case (fquarry_wire and
# ed25519-dalek, the same code path as gate_surf_02.rs parts (c) and (d)), and the record
# carries verifier_receipt_id = null.
# shellcheck disable=SC2154 # capture/jstr assign through printf -v
set -euo pipefail

BEAD="BD-024.01"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD024_01_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_01_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
CASE_BIN="${BD024_01_CASE_BIN:-$TARGET_DIR/debug/examples/gate_surf_02_case}"
NODE_BIN="${BD024_01_NODE_BIN:-${FQUARRY_NODE_BIN:-node}}"
STEP_ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd024_01_roster.json"
CLASS_ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/gate_surf_02_roster.json"
JS_FIXTURE="$REPO_ROOT/tests/conformance/js/verify_parity.mjs"
JS_PACKAGE="$REPO_ROOT/tests/conformance/js/package.json"

refuse_setup() {
  echo "${BEAD} refused to start: $*" >&2
  exit 5
}
need_exe() {
  if [[ ! -x "$1" ]]; then
    refuse_setup "missing executable $1 (build it first: $2)"
  fi
}
need_exe "$XTASK_BIN" "cargo build -p xtask --bin xtask"
need_exe "$FQUARRY_BIN" "cargo build -p fquarry-cli --bin fquarry"
need_exe "$CASE_BIN" "cargo build -p fquarry-cli --example gate_surf_02_case"
if ! NODE_EXE="$(command -v "$NODE_BIN")"; then
  refuse_setup "node runtime '${NODE_BIN}' not found (set BD024_01_NODE_BIN)"
fi
if ! command -v python3 >/dev/null 2>&1; then
  refuse_setup "python3 is required for digests and JSON assertions"
fi
for frozen in "$STEP_ROSTER" "$CLASS_ROSTER" "$JS_FIXTURE" "$JS_PACKAGE"; do
  [[ -r "$frozen" ]] || refuse_setup "missing frozen input $frozen"
done

if [[ -n "${BD024_01_OUT_DIR:-}" ]]; then
  OUT_DIR="$BD024_01_OUT_DIR"
  mkdir -p "$OUT_DIR"
elif ! OUT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-01.XXXXXX")"; then
  refuse_setup "mktemp failed"
fi
RUN_ID="${BD024_01_RUN_ID:-bd024-01-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG="$OUT_DIR/steps.jsonl"
FIX_DIR="$OUT_DIR/fixtures"
PARITY_DIR="$OUT_DIR/parity"
HELPER="$OUT_DIR/helper.py"
mkdir -p "$OUT_DIR/steps" "$FIX_DIR" "$PARITY_DIR"

cat >"$HELPER" <<'PY'
import hashlib, json, os, sys

def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()

def dump(v):
    return json.dumps(v, sort_keys=True, separators=(",", ":"))

cmd, args = sys.argv[1], sys.argv[2:]
if cmd == "sha256":
    print(sha256_file(args[0]))
elif cmd == "inputs-digest":  # ROOT FILE... -> sha256 over (label NUL bytes NUL) per file
    root = os.path.abspath(args[0])
    h = hashlib.sha256()
    for p in args[1:]:
        ap = os.path.abspath(p)
        label = os.path.relpath(ap, root) if ap.startswith(root + os.sep) else os.path.basename(ap)
        h.update(label.encode() + b"\0")
        with open(ap, "rb") as f:
            h.update(f.read())
        h.update(b"\0")
    print(h.hexdigest())
elif cmd == "outputs":  # TSV name<TAB>path -> {"name": sha256}
    out = {}
    with open(args[0], encoding="utf-8") as f:
        for line in f:
            name, path = line.rstrip("\n").split("\t", 1)
            out[name] = sha256_file(path)
    print(dump(out))
elif cmd == "detail":  # CHECKS_TSV EXTRA_TSV -> detail JSON object
    checks = []
    with open(args[0], encoding="utf-8") as f:
        for line in f:
            label, exp, obs, command = line.rstrip("\n").split("\t", 3)
            checks.append({"label": label, "expected_exit": int(exp),
                           "observed_exit": int(obs), "command": command})
    detail = {"checks": checks}
    with open(args[1], encoding="utf-8") as f:
        for line in f:
            key, value = line.rstrip("\n").split("\t", 1)
            if key in detail:
                raise SystemExit(f"duplicate detail key {key}")
            detail[key] = json.loads(value)
    print(dump(detail))
elif cmd == "get":  # FILE KEY.PATH [DEFAULT]: null -> "", str raw, other JSON
    with open(args[0], encoding="utf-8") as f:
        v = json.load(f)
    for part in args[1].split("."):
        if isinstance(v, list):
            v = v[int(part)]
        elif isinstance(v, dict) and part in v:
            v = v[part]
        elif len(args) > 2:
            v = args[2]
            break
        else:
            raise SystemExit(f"{args[0]}: missing {args[1]}")
    print("" if v is None else v if isinstance(v, str) else dump(v))
elif cmd == "classes":  # GATE-SURF-02 roster -> exit<TAB>route<TAB>fixture_id<TAB>code|none
    with open(args[0], encoding="utf-8") as f:
        roster = json.load(f)
    for c in roster["classes"]:
        print(f'{c["exit"]}\t{c["route"]}\t{c["fixture_id"]}\t{c["expected_code"] or "none"}')
elif cmd == "tamper":  # LOG OUTDIR -> drop_last, drop_middle, reordered, duplicate, edited
    with open(args[0], encoding="utf-8") as f:
        lines = f.read().splitlines(keepends=True)
    assert len(lines) >= 4, len(lines)
    rec = json.loads(lines[1])
    rec["command"] = rec["command"] + " (edited)"
    edited = list(lines)
    # Edit record 2 of N: record 3's prev link no longer matches (an edit of the LAST
    # record has no later link to break, so it is not used as the control).
    edited[1] = json.dumps(rec, sort_keys=True, separators=(",", ":"), ensure_ascii=False) + "\n"
    variants = {
        "drop_last": lines[:-1],
        "drop_middle": [lines[0]] + lines[2:],
        "reordered": [lines[0], lines[2], lines[1]] + lines[3:],
        "duplicate": lines + [lines[-1]],
        "edited": edited,
    }
    for name, body in variants.items():
        with open(os.path.join(args[1], name + ".jsonl"), "w", encoding="utf-8") as f:
            f.writelines(body)
else:
    raise SystemExit(f"unknown helper command {cmd}")
PY

# ---------------------------------------------------------------------------
# Step framework
# ---------------------------------------------------------------------------

CUR_STEP="setup"
CUR_DIR="$OUT_DIR/steps/setup"
mkdir -p "$CUR_DIR"
: >"$CUR_DIR/checks.tsv"
LAST_EXP=""
LAST_RC=""
LAST_CMD=""
LAST_BASE=""
PRIM_SET=0

die() {
  echo "${BEAD} FAIL: $*" >&2
  echo "${BEAD} run directory: ${OUT_DIR}" >&2
  exit 8
}

# capture VAR CMD... : run CMD outside any command substitution, stop (exit 8) if it
# fails, and assign its stdout (one trailing newline stripped) to VAR.
capture() {
  local __name="$1"
  shift
  local __rc __val=""
  set +e
  "$@" </dev/null >"$OUT_DIR/.capture.out" 2>"$OUT_DIR/.capture.err"
  __rc=$?
  set -e
  if [[ "$__rc" -ne 0 ]]; then
    cat "$OUT_DIR/.capture.err" >&2
    die "step ${CUR_STEP}: helper failed (exit ${__rc}): $*"
  fi
  IFS= read -r -d '' __val <"$OUT_DIR/.capture.out" || true
  printf -v "$__name" '%s' "${__val%$'\n'}"
}

now_ms() {
  if [[ -n "${EPOCHREALTIME:-}" ]]; then
    local t="${EPOCHREALTIME/[.,]/}"
    NOW_MS=$((10#$t / 1000))
  else
    capture NOW_MS python3 -I -c 'import time; print(int(time.time() * 1000))'
  fi
}

show_cmd() {
  local s="$*"
  s="${s//"$FQUARRY_BIN"/fquarry}"
  s="${s//"$CASE_BIN"/gate_surf_02_case}"
  s="${s//"$XTASK_BIN"/xtask}"
  s="${s//"$NODE_EXE"/node}"
  s="${s//"$OUT_DIR"/\$OUT}"
  s="${s//"$REPO_ROOT/"/}"
  SHOWN="$s"
}

# expect EXPECTED_EXIT LABEL BASE CMD... : run CMD with stdout -> BASE.out and
# stderr -> BASE.err, capture its exit code from the process, record expected and
# observed exits, and stop the run (exit 8) when they differ.
expect() {
  local exp="$1" label="$2" base="$3"
  shift 3
  local rc
  set +e
  "$@" </dev/null >"$base.out" 2>"$base.err"
  rc=$?
  set -e
  show_cmd "$@"
  printf '%s\t%s\t%s\t%s\n' "$label" "$exp" "$rc" "$SHOWN" >>"$CUR_DIR/checks.tsv"
  LAST_EXP="$exp"
  LAST_RC="$rc"
  LAST_CMD="$SHOWN"
  LAST_BASE="$base"
  if [[ "$rc" != "$exp" ]]; then
    {
      echo "--- stdout ($base.out):"
      head -c 4000 "$base.out" || true
      echo
      echo "--- stderr ($base.err):"
      head -c 4000 "$base.err" || true
      echo
    } >&2
    die "step ${CUR_STEP}: ${label}: expected exit ${exp}, observed ${rc}: ${SHOWN}"
  fi
}

# fq EXPECTED_EXIT EXPECTED_CODE LABEL BASE ARGS... : run the shipped `fquarry`, then
# check its output with the strict FMT-ENV-1 reference decoder (check-envelope):
# stderr empty, process exit == envelope exit, never exit 1, no-claim flags false, and
# refusal-or-first-degrade code == EXPECTED_CODE (`none`: no refusal; `any`: not asserted).
fq() {
  local exp="$1" code="$2" label="$3" base="$4"
  shift 4
  expect "$exp" "$label" "$base" "$FQUARRY_BIN" "$@"
  local rc="$LAST_RC" cmd="$LAST_CMD"
  if [[ "${FQ_REGISTRY_EXIT:-0}" == "1" ]]; then
    expect 0 "$label: reference decode" "$base.chk" "$CASE_BIN" check-envelope \
      --stdout "$base.out" --stderr "$base.err" --rc "$rc" --expect-code "$code" \
      --canonical-out "$base.canon" --registry-exit
  else
    expect 0 "$label: reference decode" "$base.chk" "$CASE_BIN" check-envelope \
      --stdout "$base.out" --stderr "$base.err" --rc "$rc" --expect-code "$code" \
      --canonical-out "$base.canon"
  fi
  LAST_EXP="$exp"
  LAST_RC="$rc"
  LAST_CMD="$cmd"
  LAST_BASE="$base"
}

# pyassert LABEL ARGS... <<'PY' : run the Python assertions on stdin; stop on failure.
pyassert() {
  local label="$1"
  shift
  local rc
  set +e
  python3 -I - "$@" >"$CUR_DIR/pyassert.out" 2>"$CUR_DIR/pyassert.err"
  rc=$?
  set -e
  if [[ "$rc" -ne 0 ]]; then
    cat "$CUR_DIR/pyassert.err" >&2
    die "step ${CUR_STEP}: assertion failed: ${label}"
  fi
}

# assert_field FILE KEY.PATH EXPECTED_JSON
assert_field() {
  pyassert "$2 == $3 in $1" "$1" "$2" "$3" <<'PY'
import json, sys
v = json.load(open(sys.argv[1], encoding="utf-8"))
for part in sys.argv[2].split("."):
    v = v[int(part)] if isinstance(v, list) else v[part]
exp = json.loads(sys.argv[3])
assert v == exp, f"{sys.argv[2]}: expected {exp!r}, observed {v!r}"
PY
}

begin_step() {
  CUR_STEP="$1"
  CUR_DIR="$OUT_DIR/steps/$1"
  mkdir -p "$CUR_DIR"
  : >"$CUR_DIR/checks.tsv"
  : >"$CUR_DIR/extra.tsv"
  : >"$CUR_DIR/outputs.tsv"
  PRIM_SET=0
  now_ms
  STEP_T0="$NOW_MS"
}

extra() { printf '%s\t%s\n' "$1" "$2" >>"$CUR_DIR/extra.tsv"; }   # KEY JSON
output() { printf '%s\t%s\n' "$1" "$2" >>"$CUR_DIR/outputs.tsv"; } # NAME FILE
jstr() { # VAR VALUE -> JSON string, or null when VALUE is empty
  if [[ -z "$2" ]]; then printf -v "$1" 'null'; else printf -v "$1" '"%s"' "$2"; fi
}

# set_primary EXPECTED_REFUSAL OBSERVED_REFUSAL: the last command becomes the step's
# primary command; its observed exit and refusal code are the record's exit_code and
# refusal_code. EXPECTED_REFUSAL is a code, `none` or `any` (not asserted).
set_primary() {
  local exp_ref="$1" obs_ref="$2"
  case "$exp_ref" in
    any) ;;
    none)
      if [[ -n "$obs_ref" ]]; then
        die "step ${CUR_STEP}: expected no refusal, observed ${obs_ref}"
      fi
      ;;
    *)
      if [[ "$obs_ref" != "$exp_ref" ]]; then
        die "step ${CUR_STEP}: expected refusal ${exp_ref}, observed ${obs_ref:-none}"
      fi
      ;;
  esac
  PRIM_EXP_RC="$LAST_EXP"
  PRIM_RC="$LAST_RC"
  PRIM_CMD="$LAST_CMD"
  PRIM_BASE="$LAST_BASE"
  PRIM_EXP_REF="$exp_ref"
  PRIM_REF="$obs_ref"
  PRIM_SET=1
}
primary_fq() { # refusal code = the envelope's refusal (degrade codes go to detail)
  local obs
  capture obs python3 -I "$HELPER" get "$LAST_BASE.chk.out" refusal_code ""
  set_primary "$1" "$obs"
}
primary_case() { # refusal code = the case report's `code`, if any
  local obs
  capture obs python3 -I "$HELPER" get "$LAST_BASE.out" code ""
  set_primary "$1" "$obs"
}

# end_step WORLD INPUTS_DIGEST: append the BD-017 record through `xtask e2e-log step`.
end_step() {
  local world="$1" in_dig="$2"
  [[ "$PRIM_SET" == "1" ]] || die "step ${CUR_STEP}: no primary command designated"
  local dur v
  now_ms
  dur=$((NOW_MS - STEP_T0))
  if ((dur < 0)); then dur=0; fi
  extra expected_exit "$PRIM_EXP_RC"
  extra observed_exit "$PRIM_RC"
  jstr v "$PRIM_EXP_REF"
  extra expected_refusal "$v"
  jstr v "$PRIM_REF"
  extra observed_refusal "$v"
  jstr v "$in_dig"
  extra inputs_digest "$v"
  output primary_stdout "$PRIM_BASE.out"
  local out_json detail_json
  capture out_json python3 -I "$HELPER" outputs "$CUR_DIR/outputs.tsv"
  capture detail_json python3 -I "$HELPER" detail "$CUR_DIR/checks.tsv" "$CUR_DIR/extra.tsv"
  local args=(e2e-log step --log "$LOG" --roster "$STEP_ROSTER" --run-id "$RUN_ID"
    --step "$CUR_STEP" --world "$world" --command "$PRIM_CMD" --exit-code "$PRIM_RC"
    --duration-ms "$dur" --output-digests-json "$out_json" --detail-json "$detail_json")
  if [[ -n "$PRIM_REF" ]]; then
    args+=(--refusal-code "$PRIM_REF")
  fi
  local rc
  set +e
  "$XTASK_BIN" "${args[@]}" </dev/null >"$CUR_DIR/log.out" 2>"$CUR_DIR/log.err"
  rc=$?
  set -e
  if [[ "$rc" -ne 0 ]]; then
    cat "$CUR_DIR/log.out" "$CUR_DIR/log.err" >&2
    die "BD-017 e2e-log step refused the '${CUR_STEP}' record (exit ${rc})"
  fi
  local n
  n="$(wc -l <"$CUR_DIR/checks.tsv")"
  echo "${BEAD} step ${CUR_STEP}: primary exit ${PRIM_RC}${PRIM_REF:+ ${PRIM_REF}} as expected; ${n// /} commands checked"
}

inputs_digest() { # VAR FILE...
  local __var="$1"
  shift
  capture "$__var" python3 -I "$HELPER" inputs-digest "$REPO_ROOT" "$@"
}

# sim_fixture DIR: `robot-docs schemas` scenario -> `intake --initialize` (Prepared)
# -> DIR/request.json (gate_surf_02.rs SimIntakeFixture::new).
sim_fixture() {
  local d="$1"
  mkdir -p "$d"
  fq 0 any "robot-docs schemas" "$d/schemas" robot-docs schemas --json
  pyassert "schemas carry synthetic_intake.scenario_example" "$d/schemas.out" "$d/scenario.json" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
json.dump(env["data"]["synthetic_intake"]["scenario_example"], open(sys.argv[2], "w"),
          separators=(",", ":"))
PY
  fq 0 any "intake --initialize" "$d/init" intake --cell "$d/company" --initialize "$d/scenario.json" --json
  pyassert "initialize is Prepared with a next_request" "$d/init.out" "$d/request.json" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
assert env["status"] == "Prepared", env["status"]
json.dump(env["data"]["next_request"], open(sys.argv[2], "w"), separators=(",", ":"))
PY
}

# ---------------------------------------------------------------------------
# Setup: begin the BD-017 log against the frozen roster; prepare library fixtures.
# ---------------------------------------------------------------------------

expect 0 "e2e-log begin (frozen roster)" "$CUR_DIR/begin" \
  "$XTASK_BIN" e2e-log begin --log "$LOG" --roster "$STEP_ROSTER" --run-id "$RUN_ID"
expect 0 "prepare library-built fixtures" "$CUR_DIR/prepare" "$CASE_BIN" prepare --out-dir "$FIX_DIR"

# ---------------------------------------------------------------------------
# Step 1: exit-classes 9/9 against the frozen GATE-SURF-02 roster.
# ---------------------------------------------------------------------------
begin_step exit-classes
expect 8 "out-of-roster control: unregistered verb" "$CUR_DIR/neg_unregistered" \
  "$CASE_BIN" roster-member --roster "$CLASS_ROSTER" --exit 0 --route "unregistered verb" --fixture-id invented_id
expect 8 "out-of-roster control: post-hoc fixture" "$CUR_DIR/neg_posthoc" \
  "$CASE_BIN" roster-member --roster "$CLASS_ROSTER" --exit 3 --route "unit explain" --fixture-id post_hoc_fixture
SIM0="$CUR_DIR/sim0"
sim_fixture "$SIM0"
capture CLASSES python3 -I "$HELPER" classes "$CLASS_ROSTER"
OBSERVED_JSONL="$CUR_DIR/observed.jsonl"
: >"$OBSERVED_JSONL"
CLASS_INPUTS=("$CLASS_ROSTER")
while IFS=$'\t' read -r -u 3 c_exit c_route c_fixture c_code; do
  base="$CUR_DIR/class_${c_exit}_${c_fixture}"
  case "$c_fixture" in
    sim_intake_commit_ok)
      route="intake"
      args=(intake --cell "$SIM0/company" --input "$SIM0/request.json" --json)
      CLASS_INPUTS+=("$SIM0/request.json")
      ;;
    unknown_verb_usage)
      route="no-such-noun no-such-verb"
      args=(no-such-noun no-such-verb --json)
      ;;
    unit_wrong_support_basis)
      route="unit explain"
      args=(unit explain --input "$FIX_DIR/unit_wrong_support.json" --json)
      CLASS_INPUTS+=("$FIX_DIR/unit_wrong_support.json")
      ;;
    time_cut_incomplete_source)
      route="time cut"
      args=(time cut --input "$FIX_DIR/time_cut_incomplete_surf02.json" --json)
      CLASS_INPUTS+=("$FIX_DIR/time_cut_incomplete_surf02.json")
      ;;
    local_input_missing_io)
      route="unit explain"
      args=(unit explain --input "$CUR_DIR/definitely-missing.json" --json)
      ;;
    sim_intake_conflicting_payload)
      route="intake"
      pyassert "conflicting payload built from the committed request" "$SIM0/request.json" "$SIM0/conflict.json" <<'PY'
import json, sys
req = json.load(open(sys.argv[1], encoding="utf-8"))
req["operation"]["Reserve"]["amounts"]["stock"] = "61"
json.dump(req, open(sys.argv[2], "w"), separators=(",", ":"))
PY
      args=(intake --cell "$SIM0/company" --input "$SIM0/conflict.json" --json)
      CLASS_INPUTS+=("$SIM0/conflict.json")
      ;;
    non_sim_world_on_local_route)
      route="unit explain"
      args=(unit explain --input "$FIX_DIR/unit_non_sim_world.json" --json)
      CLASS_INPUTS+=("$FIX_DIR/unit_non_sim_world.json")
      ;;
    tampered_journal_frame_readback)
      route="ledger verify"
      args=(ledger verify --input "$FIX_DIR/ledger_tampered_query.json" --json)
      CLASS_INPUTS+=("$FIX_DIR/ledger_tampered_query.json")
      ;;
    sim_intake_withheld_ack)
      route="intake"
      sim_fixture "$CUR_DIR/sim9"
      pyassert "withheld-ack request keeps occurrence occ-exit9-example" \
        "$CUR_DIR/sim9/request.json" "$CUR_DIR/sim9/withheld.json" <<'PY'
import json, sys
req = json.load(open(sys.argv[1], encoding="utf-8"))
req["identity"]["occurrence"] = "occ-exit9-example"
json.dump(req, open(sys.argv[2], "w"), separators=(",", ":"))
PY
      args=(intake --cell "$CUR_DIR/sim9/company" --input "$CUR_DIR/sim9/withheld.json" --withhold-ack --json)
      CLASS_INPUTS+=("$CUR_DIR/sim9/withheld.json")
      ;;
    *)
      die "frozen roster fixture_id '${c_fixture}' has no route in this script"
      ;;
  esac
  [[ "$route" == "$c_route" ]] || die "fixture ${c_fixture}: script route '${route}' != frozen roster route '${c_route}'"
  expect 0 "roster membership (${c_exit}, ${route}, ${c_fixture})" "$base.member" \
    "$CASE_BIN" roster-member --roster "$CLASS_ROSTER" --exit "$c_exit" --route "$route" --fixture-id "$c_fixture"
  FQ_REGISTRY_EXIT=1 fq "$c_exit" "$c_code" "class ${c_exit}: ${c_fixture}" "$base" "${args[@]}"
  case "$c_fixture" in
    unknown_verb_usage)
      assert_field "$base.out" next_actions.0.argv '["fquarry","robot-docs","tour"]'
      ;;
    sim_intake_conflicting_payload)
      pyassert "exit-6 example offers action status" "$base.out" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
assert env["next_actions"][0]["argv"][1:3] == ["action", "status"], env["next_actions"]
PY
      ;;
    sim_intake_withheld_ack)
      pyassert "exit-9 recovery preserves the original occurrence" "$base.out" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
assert any("occ-exit9-example" in a for a in env["next_actions"][0]["argv"]), env["next_actions"]
PY
      ;;
  esac
  capture obs_refusal python3 -I "$HELPER" get "$base.chk.out" refusal_code ""
  capture obs_code python3 -I "$HELPER" get "$base.chk.out" observed_code ""
  jstr obs_refusal_json "$obs_refusal"
  jstr obs_code_json "$obs_code"
  printf '{"fixture_id":"%s","route":"%s","observed_exit":%s,"refusal_code":%s,"observed_code":%s}\n' \
    "$c_fixture" "$route" "$LAST_RC" "$obs_refusal_json" "$obs_code_json" >>"$OBSERVED_JSONL"
done 3<<<"$CLASSES"
pyassert "observed classes collected" "$OBSERVED_JSONL" "$CUR_DIR/observed.json" <<'PY'
import json, sys
rows = [json.loads(l) for l in open(sys.argv[1], encoding="utf-8") if l.strip()]
json.dump(rows, open(sys.argv[2], "w"), separators=(",", ":"))
PY
expect 0 "roster coverage: 9/9 classes, codes and App. I.3 exits" "$CUR_DIR/coverage" \
  "$CASE_BIN" roster-coverage --roster "$CLASS_ROSTER" --observed "$CUR_DIR/observed.json"
primary_case none
capture CLASSES_JSON python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1])), sort_keys=True, separators=(",",":")))' "$CUR_DIR/observed.json"
extra classes "$CLASSES_JSON"
output observed_classes "$CUR_DIR/observed.json"
inputs_digest IN_DIG "${CLASS_INPUTS[@]}"
end_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 2: flag-mutations, each no-claim flag set true on a real envelope.
# ---------------------------------------------------------------------------
begin_step flag-mutations
fq 0 any "triage (mutation source envelope)" "$CUR_DIR/triage" triage --json
expect 0 "NoClaimFlags::flag_names" "$CUR_DIR/flag_names" "$CASE_BIN" flag-names
pyassert "one mutated envelope per flag" "$CUR_DIR/triage.canon" "$CUR_DIR/flag_names.out" "$CUR_DIR" <<'PY'
import json, os, sys
base = open(sys.argv[1], encoding="utf-8").read()
names = json.load(open(sys.argv[2], encoding="utf-8"))
assert len(names) == 6, names
with open(os.path.join(sys.argv[3], "mutations.tsv"), "w", encoding="utf-8") as tsv:
    for i, name in enumerate(names):
        mutated = base.replace(f'"{name}":false', f'"{name}":true', 1)
        assert mutated != base, name
        path = os.path.join(sys.argv[3], f"mut_{i}.json")
        open(path, "w", encoding="utf-8").write(mutated)
        tsv.write(f"{name}\t{path}\n")
PY
REJECTED=0
while IFS=$'\t' read -r -u 3 flag_name mut_path; do
  expect 8 "decode with ${flag_name}=true" "${mut_path%.json}" "$CASE_BIN" decode-envelope --file "$mut_path"
  assert_field "${mut_path%.json}.out" code '"FQUARRY-REF-491"'
  REJECTED=$((REJECTED + 1))
done 3<"$CUR_DIR/mutations.tsv"
primary_case FQUARRY-REF-491
[[ "$REJECTED" == "6" ]] || die "step ${CUR_STEP}: ${REJECTED}/6 mutations rejected"
extra rejected '"6/6"'
inputs_digest IN_DIG "$CUR_DIR/triage.canon"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 3: malformed 3/3 (exit 1, duplicate flag, status/exit mismatch).
# ---------------------------------------------------------------------------
begin_step malformed
fq 0 any "triage (mutation source envelope)" "$CUR_DIR/triage" triage --json
expect 0 "NoClaimFlags::flag_names" "$CUR_DIR/flag_names" "$CASE_BIN" flag-names
pyassert "three malformed envelopes" "$CUR_DIR/triage.canon" "$CUR_DIR/flag_names.out" "$CUR_DIR" <<'PY'
import json, os, sys
base = open(sys.argv[1], encoding="utf-8").read()
first = json.load(open(sys.argv[2], encoding="utf-8"))[0]
cases = {
    "exit_one": base.replace('"exit":0', '"exit":1', 1),
    "duplicate_flag": base.replace(f'"{first}":false', f'"{first}":false,"{first}":false', 1),
    "status_exit_mismatch": base.replace('"exit":0', '"exit":2', 1),
}
for name, body in cases.items():
    assert body != base, name
    open(os.path.join(sys.argv[3], name + ".json"), "w", encoding="utf-8").write(body)
PY
for m in exit_one duplicate_flag status_exit_mismatch; do
  expect 8 "decode malformed: ${m}" "$CUR_DIR/$m" "$CASE_BIN" decode-envelope --file "$CUR_DIR/$m.json"
  assert_field "$CUR_DIR/$m.out" code '"FQUARRY-REF-491"'
done
primary_case FQUARRY-REF-491
extra rejected '"3/3"'
inputs_digest IN_DIG "$CUR_DIR/triage.canon"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 4: round-trips 3/3 through the strict decoder and JCS encoder.
# ---------------------------------------------------------------------------
begin_step round-trips
RT_KINDS=(u128 i128 ratio)
RT_RAWS=('"9007199254740993"' '"-170141183460469231731687303715884105728"'
  '{"den":"340282366920938463463374607431768211455","num":"1"}')
for i in 0 1 2; do
  expect 0 "round trip ${RT_KINDS[$i]} ${RT_RAWS[$i]}" "$CUR_DIR/rt_$i" \
    "$CASE_BIN" exact-decode --kind "${RT_KINDS[$i]}" --raw "${RT_RAWS[$i]}"
  if [[ "$i" == "0" ]]; then primary_case none; fi
  capture rt_jcs python3 -I "$HELPER" get "$CUR_DIR/rt_$i.out" jcs
  [[ "$rt_jcs" == "${RT_RAWS[$i]}" ]] || die "step ${CUR_STEP}: ${RT_KINDS[$i]} re-encoded as ${rt_jcs}"
done
extra round_trips '"3/3"'
printf '%s\n' "${RT_RAWS[@]}" >"$CUR_DIR/values.txt"
inputs_digest IN_DIG "$CUR_DIR/values.txt"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 5: decoder-negatives 14/14 FQUARRY-REF-491 (exit 8).
# ---------------------------------------------------------------------------
begin_step decoder-negatives
NEG_KINDS=(i128 i128 i128 i128 i128 i128 i128 i128 i128 u128 u128 ratio ratio ratio)
NEG_RAWS=('"+1"' '"01"' '"-0"' '"1.5"' '"1e3"' '" 1"' '9007199254740993'
  '"170141183460469231731687303715884105728"' '"-170141183460469231731687303715884105729"'
  '"-1"' '"340282366920938463463374607431768211456"'
  '{"num":"1","den":"0"}' '{"num":"2","den":"4"}' '{"num":"0","den":"2"}')
[[ "${#NEG_RAWS[@]}" == "14" ]] || die "step ${CUR_STEP}: negative list has ${#NEG_RAWS[@]} entries"
for i in "${!NEG_RAWS[@]}"; do
  expect 8 "reject ${NEG_KINDS[$i]} ${NEG_RAWS[$i]}" "$CUR_DIR/neg_$i" \
    "$CASE_BIN" exact-decode --kind "${NEG_KINDS[$i]}" --raw "${NEG_RAWS[$i]}"
  assert_field "$CUR_DIR/neg_$i.out" code '"FQUARRY-REF-491"'
done
primary_case FQUARRY-REF-491
extra rejected '"14/14"'
printf '%s\n' "${NEG_RAWS[@]}" >"$CUR_DIR/values.txt"
inputs_digest IN_DIG "$CUR_DIR/values.txt"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 6: strict-json negatives through the shipped CLI boundary (+ numeric timestamp).
# ---------------------------------------------------------------------------
begin_step strict-json
STRICT_NAMES=(escaped_duplicate_key nested_duplicate_key unpaired_surrogate negative_zero
  unknown_schema_version numeric_timestamp)
STRICT_BODIES=('{"a":"1","a":"2"}' '{"outer":{"k":"1","k":"2"}}' '{"s":"\uD800"}'
  '{"z":-0}' '{"schema":"fquarry.unit-query.v99"}' '{"timestamp":9007199254740993}')
expect 8 "PosixNanos rejects a numeric timestamp token" "$CUR_DIR/posix_numeric" \
  "$CASE_BIN" exact-decode --kind posix-nanos --raw 9007199254740993
assert_field "$CUR_DIR/posix_numeric.out" code '"FQUARRY-REF-491"'
STRICT_FILES=()
for i in "${!STRICT_NAMES[@]}"; do
  f="$CUR_DIR/${STRICT_NAMES[$i]}.json"
  printf '%s' "${STRICT_BODIES[$i]}" >"$f"
  STRICT_FILES+=("$f")
  fq 8 FQUARRY-REF-491 "CLI rejects ${STRICT_NAMES[$i]}" "$CUR_DIR/cli_${STRICT_NAMES[$i]}" \
    unit explain --input "$f" --json
  assert_field "$CUR_DIR/cli_${STRICT_NAMES[$i]}.chk.out" refusal_code '"FQUARRY-REF-491"'
done
primary_fq FQUARRY-REF-491
extra rejected '"7/7 (6 CLI + PosixNanos numeric token)"'
inputs_digest IN_DIG "${STRICT_FILES[@]}"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 7: parity-rust (canonical JCS, preimage, strict Ed25519, reordered transport).
# ---------------------------------------------------------------------------
begin_step parity-rust
expect 0 "Rust signed-byte parity" "$CUR_DIR/rust" "$CASE_BIN" parity-rust --out-dir "$PARITY_DIR"
primary_case none
capture RUST_JCS_SHA256 python3 -I "$HELPER" sha256 "$PARITY_DIR/jcs.bin"
capture RUST_PREIMAGE_BLAKE3 python3 -I "$HELPER" get "$CUR_DIR/rust.out" preimage_blake3
jstr v "$RUST_JCS_SHA256"
extra canonical_bytes_digest "$v"
jstr v "$RUST_PREIMAGE_BLAKE3"
extra preimage_blake3 "$v"
output jcs "$PARITY_DIR/jcs.bin"
output preimage "$PARITY_DIR/preimage.bin"
output parity_fixture "$PARITY_DIR/parity_fixture.json"
inputs_digest IN_DIG "$PARITY_DIR/parity_fixture.json"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 8: parity-js (tests/conformance/js/ BigInt + JCS + Ed25519, negative controls).
# ---------------------------------------------------------------------------
begin_step parity-js
expect 0 "node --version" "$CUR_DIR/node_version" "$NODE_EXE" --version
IFS= read -r NODE_VERSION <"$CUR_DIR/node_version.out" || die "step ${CUR_STEP}: empty node --version"
pyassert "node ${NODE_VERSION} satisfies the package.json engines pin" "$JS_PACKAGE" "$NODE_VERSION" <<'PY'
import json, re, sys
pin = json.load(open(sys.argv[1], encoding="utf-8"))["engines"]["node"]
m = re.fullmatch(r">=(\d+)\.(\d+)\.(\d+)", pin)
assert m, f"unsupported engines pin {pin!r}"
have = tuple(int(x) for x in re.fullmatch(r"v(\d+)\.(\d+)\.(\d+)", sys.argv[2]).groups())
assert have >= tuple(int(x) for x in m.groups()), (sys.argv[2], pin)
PY
expect 0 "JS consumer fixture verifies parity" "$CUR_DIR/js" \
  "$NODE_EXE" "$JS_FIXTURE" --verify-parity "$PARITY_DIR/parity_fixture.json"
primary_case none
pyassert "JS report: signature, bytes, exact values, Unicode, digest parity" \
  "$CUR_DIR/js.out" "$NODE_VERSION" "$RUST_JCS_SHA256" <<'PY'
import json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
for key in ("passed", "sig_valid", "jcs_bytes_match", "preimage_bytes_match",
            "exact_values_match", "unicode_distinct"):
    assert r[key] is True, (key, r[key])
assert r["node_version"] == sys.argv[2], (r["node_version"], sys.argv[2])
assert r["jcs_sha256"] == sys.argv[3], ("JS canonical bytes differ from Rust", r["jcs_sha256"])
PY
expect 8 "planted float decode of 9007199254740993 fails" "$CUR_DIR/js_float" \
  "$NODE_EXE" "$JS_FIXTURE" --verify-parity "$PARITY_DIR/parity_fixture.json" --plant-float-decode
pyassert "planted float decode reads 9007199254740992 and fails the signature" "$CUR_DIR/js_float.out" <<'PY'
import json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
assert r["passed"] is False and r["sig_valid"] is False, r
assert r["decoded_values"]["unsafe_js_int"] == "9007199254740992", r["decoded_values"]
PY
pyassert "bad-hex fixture written" "$PARITY_DIR/parity_fixture.json" "$CUR_DIR/bad_hex_fixture.json" <<'PY'
import json, sys
fx = json.load(open(sys.argv[1], encoding="utf-8"))
fx["signature_hex"] = fx["signature_hex"] + "ZZZZ"
json.dump(fx, open(sys.argv[2], "w"), separators=(",", ":"))
PY
expect 8 "JS rejects trailing non-hex signature garbage" "$CUR_DIR/js_bad_hex" \
  "$NODE_EXE" "$JS_FIXTURE" --verify-parity "$CUR_DIR/bad_hex_fixture.json"
assert_field "$CUR_DIR/js_bad_hex.out" code '"FQUARRY-REF-491"'
JS_STRICT=('{"a":"1","a":"2"}' '{"s":"\uD800"}' '{"z":-0}' '{"n":9007199254740993}')
for i in "${!JS_STRICT[@]}"; do
  printf '%s' "${JS_STRICT[$i]}" >"$CUR_DIR/js_strict_$i.json"
  expect 8 "JS strict parse rejects ${JS_STRICT[$i]}" "$CUR_DIR/js_strict_$i" \
    "$NODE_EXE" "$JS_FIXTURE" --strict-parse "$CUR_DIR/js_strict_$i.json"
  assert_field "$CUR_DIR/js_strict_$i.out" accepted false
  assert_field "$CUR_DIR/js_strict_$i.out" code '"FQUARRY-REF-491"'
done
capture JS_JCS_SHA256 python3 -I "$HELPER" get "$CUR_DIR/js.out" jcs_sha256
jstr v "$JS_JCS_SHA256"
extra canonical_bytes_digest "$v"
jstr v "$NODE_VERSION"
extra node_version "$v"
inputs_digest IN_DIG "$PARITY_DIR/parity_fixture.json" "$JS_FIXTURE" "$JS_PACKAGE"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 9: parity-verifier (independent recomputation from the transport fixture).
# ---------------------------------------------------------------------------
begin_step parity-verifier
expect 0 "verifier-side recomputation and altered body/schema/purpose rejection" "$CUR_DIR/verifier" \
  "$CASE_BIN" parity-verifier --fixture "$PARITY_DIR/parity_fixture.json" --jcs-out "$CUR_DIR/verifier_jcs.bin"
primary_case none
capture VERIFIER_JCS_SHA256 python3 -I "$HELPER" sha256 "$CUR_DIR/verifier_jcs.bin"
capture VERIFIER_PREIMAGE_BLAKE3 python3 -I "$HELPER" get "$CUR_DIR/verifier.out" preimage_blake3
[[ "$VERIFIER_JCS_SHA256" == "$RUST_JCS_SHA256" ]] ||
  die "step ${CUR_STEP}: verifier canonical bytes ${VERIFIER_JCS_SHA256} != Rust ${RUST_JCS_SHA256}"
[[ "$VERIFIER_PREIMAGE_BLAKE3" == "$RUST_PREIMAGE_BLAKE3" ]] ||
  die "step ${CUR_STEP}: verifier preimage ${VERIFIER_PREIMAGE_BLAKE3} != Rust ${RUST_PREIMAGE_BLAKE3}"
jstr v "$VERIFIER_JCS_SHA256"
extra canonical_bytes_digest "$v"
extra verifier_receipt_id null
extra verifier_binary '"not invoked: fquarry-verify has no signed-byte parity entry point; recomputed in gate_surf_02_case"'
output verifier_jcs "$CUR_DIR/verifier_jcs.bin"
inputs_digest IN_DIG "$PARITY_DIR/parity_fixture.json"
end_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 10: exit9-recovery through the emitted `fquarry action status` argv.
# ---------------------------------------------------------------------------
begin_step exit9-recovery
SIM10="$CUR_DIR/sim"
sim_fixture "$SIM10"
assert_field "$SIM10/request.json" identity.occurrence '"reserve-1"'
fq 9 FQUARRY-REF-310 "intake --withhold-ack (lost acknowledgement)" "$CUR_DIR/withheld" \
  intake --cell "$SIM10/company" --input "$SIM10/request.json" --withhold-ack --json
assert_field "$CUR_DIR/withheld.chk.out" refusal_code '"FQUARRY-REF-310"'
pyassert "one recovery action; argv written verbatim" "$CUR_DIR/withheld.out" \
  "$CUR_DIR/recovery_action.json" "$CUR_DIR/recovery_argv.txt" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
assert len(env["next_actions"]) == 1, env["next_actions"]
action = env["next_actions"][0]
assert action["argv"][0] == "fquarry", action
assert all("\n" not in a for a in action["argv"]), action
json.dump(action, open(sys.argv[2], "w"), separators=(",", ":"))
open(sys.argv[3], "w", encoding="utf-8").write("\n".join(action["argv"][1:]) + "\n")
PY
expect 0 "G-NEXT-1 accepts the emitted recovery under the exit-9 pin" "$CUR_DIR/gnext" \
  "$CASE_BIN" validate-next-action --action "$CUR_DIR/recovery_action.json" --world Sim \
  --pin-occurrence reserve-1 --pin-cell "$SIM10/company"
mapfile -t RECOVERY_ARGV <"$CUR_DIR/recovery_argv.txt"
fq 0 any "emitted recovery argv run verbatim" "$CUR_DIR/recovery" "${RECOVERY_ARGV[@]}"
primary_fq any
assert_field "$CUR_DIR/recovery.out" data.occurrence '"reserve-1"'
assert_field "$CUR_DIR/recovery.out" data.identity.occurrence '"reserve-1"'
assert_field "$CUR_DIR/recovery.out" data.status '"Recorded"'
extra original_occurrence '"reserve-1"'
capture v python3 -I "$HELPER" get "$CUR_DIR/recovery_action.json" argv
extra recovery_argv "$v"
inputs_digest IN_DIG "$SIM10/request.json"
end_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 11: wrong-route recovery projection rejected by G-NEXT-1.
# ---------------------------------------------------------------------------
begin_step wrong-route
printf '%s' '{"argv":["fquarry","doctor","--json"],"requires":"public_read"}' >"$CUR_DIR/wrong_route.json"
expect 8 "G-NEXT-1 rejects a wrong route for the exit-9 recovery" "$CUR_DIR/reject" \
  "$CASE_BIN" validate-next-action --action "$CUR_DIR/wrong_route.json" --world Sim \
  --pin-occurrence reserve-1 --pin-cell "$SIM10/company"
primary_case none
assert_field "$CUR_DIR/reject.out" rejection_kind '"Exit9WrongRoute"'
extra rejection_kind '"Exit9WrongRoute"'
inputs_digest IN_DIG "$CUR_DIR/wrong_route.json"
end_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 12: substituted identity in the recovery projection rejected by G-NEXT-1.
# ---------------------------------------------------------------------------
begin_step substituted-identity
pyassert "substituted-identity projection written" "$SIM10/company" "$CUR_DIR/substituted.json" <<'PY'
import json, sys
action = {"argv": ["fquarry", "action", "status", "--cell", sys.argv[1],
                   "--occurrence=different-occurrence", "--json"], "requires": "scoped_read"}
json.dump(action, open(sys.argv[2], "w"), separators=(",", ":"))
PY
expect 8 "G-NEXT-1 rejects a substituted occurrence" "$CUR_DIR/reject" \
  "$CASE_BIN" validate-next-action --action "$CUR_DIR/substituted.json" --world Sim \
  --pin-occurrence reserve-1 --pin-cell "$SIM10/company"
primary_case none
assert_field "$CUR_DIR/reject.out" rejection_kind '"Exit9SubstitutedIdentity"'
extra rejection_kind '"Exit9SubstitutedIdentity"'
inputs_digest IN_DIG "$CUR_DIR/substituted.json"
end_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# BD-017 log check and tamper controls (each tampered log must fail with exit 8).
# ---------------------------------------------------------------------------
CUR_STEP="log-check"
CUR_DIR="$OUT_DIR/steps/log-check"
mkdir -p "$CUR_DIR"
: >"$CUR_DIR/checks.tsv"
expect 0 "e2e-log check of the complete log" "$CUR_DIR/intact" \
  "$XTASK_BIN" e2e-log check --log "$LOG" --roster "$STEP_ROSTER"
assert_field "$CUR_DIR/intact.out" record_count '"12"'
expect 0 "write tampered variants" "$CUR_DIR/tamper" python3 -I "$HELPER" tamper "$LOG" "$CUR_DIR"
for pair in drop_last:Truncated drop_middle:Gap reordered:Reorder duplicate:Duplicate edited:BrokenLink; do
  variant="${pair%%:*}"
  kind="${pair##*:}"
  expect 8 "tamper control ${variant} -> ${kind}" "$CUR_DIR/check_${variant}" \
    "$XTASK_BIN" e2e-log check --log "$CUR_DIR/${variant}.jsonl" --roster "$STEP_ROSTER"
  assert_field "$CUR_DIR/check_${variant}.out" kind "\"${kind}\""
done

echo "${BEAD} PassSelfVerified: 12/12 BD-017 steps (roster bd-024.01.e2e.v2) + 5/5 tamper controls exit 8;" \
  "node ${NODE_VERSION}; canonical sha256 ${RUST_JCS_SHA256}; verifier_receipt_id null (fquarry-verify not invoked);" \
  "log ${LOG}"
