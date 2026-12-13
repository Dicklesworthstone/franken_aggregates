#!/usr/bin/env bash
# BD-024.03 (fq-27d): agent entry points, robot-docs, G-NEXT-1 remedy validation and
# the GATE-SURF-01 M0 CLI stage controls, 20 BD-017 steps.
#
# Runs PRE-BUILT binaries only; this script never calls `cargo`:
#   fquarry            (package fquarry-cli)          BD024_03_FQUARRY_BIN
#   xtask              (BD-017 `e2e-log`)              BD024_03_XTASK_BIN
#   gate_surf_02_case  (fquarry-cli example)           BD024_03_CASE_BIN
#   gen_completions    (fquarry-cli example)           BD024_03_GEN_COMPLETIONS_BIN
# Defaults are ${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/{fquarry,xtask,examples/...}.
# Build them first, for example:
#   cargo build --locked -p xtask --bins && cargo build --locked -p fquarry-cli --bins --examples
#
# Every command's exit code is captured from the process itself and compared with the
# exit it is expected to have. A mismatch, a failed assertion or a refused log write
# stops the run with exit 8. The script writes one BD-017 record per acceptance-criteria
# step, in AC order, against the frozen step roster
# crates/fquarry-cli/tests/fixtures/bd024_03_roster.json. Library checks (G-NEXT-1,
# registry join, 492 parity) run through gate_surf_02_case, which calls the same
# fquarry_cli::remedy functions as crates/fquarry-cli/tests/gate_surf_01.rs.
#
# Producer self-check only (PassSelfVerified); never GateVerdict::Pass.
# Step 20 (`verify-bundle`, submit the bundle to fquarry-verify) CANNOT run yet: no
# fquarry-verify stage is registered for GATE-SURF-01 and no producer bundle emitter
# exists for it. The script does not fake it: after step 19 it checks the 19-record log
# (truncated, exit 8) and the tamper controls, then stops with exit 8.
# shellcheck disable=SC2154 # capture/jstr assign through printf -v
set -euo pipefail

BEAD="BD-024.03"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD024_03_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_03_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
CASE_BIN="${BD024_03_CASE_BIN:-$TARGET_DIR/debug/examples/gate_surf_02_case}"
GEN_BIN="${BD024_03_GEN_COMPLETIONS_BIN:-$TARGET_DIR/debug/examples/gen_completions}"
STEP_ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd024_03_roster.json"
COMPLETIONS_DIR="$REPO_ROOT/crates/fquarry-cli/completions"
REG_FILES=("$REPO_ROOT/registries/verbs.toml" "$REPO_ROOT/registries/scope.toml"
  "$REPO_ROOT/registries/refusals.toml" "$REPO_ROOT/registries/forecast_lanes.toml")
ROLE_JSON='"local fquarry CLI invocation; no role or grant argument passed"'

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
need_exe "$GEN_BIN" "cargo build -p fquarry-cli --example gen_completions"
if ! command -v python3 >/dev/null 2>&1; then
  refuse_setup "python3 is required for digests and JSON assertions"
fi
for frozen in "$STEP_ROSTER" "${REG_FILES[@]}" "$COMPLETIONS_DIR/fquarry.bash" "$COMPLETIONS_DIR/fquarry.zsh"; do
  [[ -r "$frozen" ]] || refuse_setup "missing frozen input $frozen"
done

if [[ -n "${BD024_03_OUT_DIR:-}" ]]; then
  OUT_DIR="$BD024_03_OUT_DIR"
  mkdir -p "$OUT_DIR"
elif ! OUT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-03.XXXXXX")"; then
  refuse_setup "mktemp failed"
fi
RUN_ID="${BD024_03_RUN_ID:-bd024-03-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG="$OUT_DIR/steps.jsonl"
FIX_DIR="$OUT_DIR/fixtures"
HELPER="$OUT_DIR/helper.py"
mkdir -p "$OUT_DIR/steps" "$FIX_DIR"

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
  s="${s//"$GEN_BIN"/gen_completions}"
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


same_bytes() { # LABEL FILE_A FILE_B
  local a="${2##*/}" b="${3##*/}"
  expect 0 "$1" "$CUR_DIR/cmp_${a}_${b}" cmp "$2" "$3"
}

# envelope_extras BASE: committed head, freshness, completeness, lag, grant (mandate),
# degrade codes and world, as reported by the primary command's envelope.
envelope_extras() {
  pyassert "envelope projection fields in $1.out" "$1.out" "$CUR_DIR/extra.tsv" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
data = env["data"] if isinstance(env.get("data"), dict) else {}
evidence = data.get("read_evidence")
freshness = evidence.get("freshness") if isinstance(evidence, dict) else data.get("observation_freshness")
fields = {
    "committed_head": env["as_of"]["committed_head"],
    "freshness": freshness,
    "completeness": env["as_of"]["completeness"],
    "freshness_lag_ms": env["as_of"]["freshness_lag_ms"],
    "grant": env["mandate"],
    "degrade_codes": [w["code"] for w in env["warnings"]],
    "envelope_world": env["world"],
}
with open(sys.argv[2], "a", encoding="utf-8") as f:
    for key, value in fields.items():
        f.write(key + "\t" + json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

no_envelope_extras() { # GRANT_JSON: the primary command is a library case, not an envelope
  extra committed_head null
  extra freshness null
  extra grant "$1"
}

# log_controls_partial: the log lacks the final verify-bundle record. Check that the
# BD-017 checker rejects it as truncated and that each tamper control still fails.
log_controls_partial() {
  CUR_STEP="log-check"
  CUR_DIR="$OUT_DIR/steps/log-check"
  mkdir -p "$CUR_DIR"
  : >"$CUR_DIR/checks.tsv"
  expect 8 "e2e-log check: log without verify-bundle is truncated" "$CUR_DIR/partial" \
    "$XTASK_BIN" e2e-log check --log "$LOG" --roster "$STEP_ROSTER"
  assert_field "$CUR_DIR/partial.out" kind '"Truncated"'
  expect 0 "write tampered variants" "$CUR_DIR/tamper" python3 -I "$HELPER" tamper "$LOG" "$CUR_DIR"
  local pair variant kind
  for pair in drop_middle:Gap reordered:Reorder duplicate:Duplicate edited:BrokenLink; do
    variant="${pair%%:*}"
    kind="${pair##*:}"
    expect 8 "tamper control ${variant} -> ${kind}" "$CUR_DIR/check_${variant}" \
      "$XTASK_BIN" e2e-log check --log "$CUR_DIR/${variant}.jsonl" --roster "$STEP_ROSTER"
    assert_field "$CUR_DIR/check_${variant}.out" kind "\"${kind}\""
  done
}

# not_runnable STEP REASON: the AC step cannot be driven from a binary yet. Say why, run
# the log controls on the records written so far, and stop with exit 8.
not_runnable() {
  local step="$1" reason="$2" n
  echo "${BEAD} step ${step}: NOT RUN: ${reason}" >&2
  log_controls_partial
  n="$(wc -l <"$LOG")"
  die "step ${step} cannot be driven from a binary yet (${reason}). ${n// /} records written; the BD-017 checker rejects the log as truncated"
}

finish_step() { # WORLD INPUTS_DIGEST
  local v
  extra role "$ROLE_JSON"
  jstr v "$REG_DIGEST"
  extra registry_digest "$v"
  end_step "$1" "$2"
}

# gnext EXPECTED_EXIT LABEL BASE ACTION_JSON CONTEXT_ARGS... : G-NEXT-1 on one action.
gnext() {
  local exp="$1" label="$2" base="$3" action="$4"
  shift 4
  printf '%s' "$action" >"$base.action.json"
  expect "$exp" "$label" "$base" "$CASE_BIN" validate-next-action --action "$base.action.json" "$@"
}

# ---------------------------------------------------------------------------
# Setup: begin the BD-017 log against the frozen roster; prepare library fixtures.
# ---------------------------------------------------------------------------
expect 0 "e2e-log begin (frozen roster)" "$CUR_DIR/begin" \
  "$XTASK_BIN" e2e-log begin --log "$LOG" --roster "$STEP_ROSTER" --run-id "$RUN_ID"
expect 0 "prepare library-built fixtures" "$CUR_DIR/prepare" "$CASE_BIN" prepare --out-dir "$FIX_DIR"
inputs_digest REG_DIGEST "${REG_FILES[@]}"

# ---------------------------------------------------------------------------
# Step 1: triage; bare `fquarry` equals `fquarry triage --json`.
# ---------------------------------------------------------------------------
begin_step triage
fq 0 any "bare fquarry" "$CUR_DIR/bare"
fq 0 any "fquarry triage --json" "$CUR_DIR/triage" triage --json
primary_fq any
envelope_extras "$CUR_DIR/triage"
same_bytes "bare fquarry and triage --json are byte-identical" "$CUR_DIR/bare.canon" "$CUR_DIR/triage.canon"
assert_field "$CUR_DIR/triage.out" verb '"triage"'
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 2: next; one scoped next action or an explicit unavailable result.
# ---------------------------------------------------------------------------
begin_step next
fq 0 any "fquarry next --json" "$CUR_DIR/next" next --json
primary_fq any
envelope_extras "$CUR_DIR/next"
assert_field "$CUR_DIR/next.out" data.available true
pyassert "next carries at least one next action" "$CUR_DIR/next.out" <<'PY'
import json, sys
assert json.load(open(sys.argv[1], encoding="utf-8"))["next_actions"], "empty next_actions"
PY
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 3: capabilities at its admitted stage (M0).
# ---------------------------------------------------------------------------
begin_step capabilities
fq 0 any "fquarry capabilities --json" "$CUR_DIR/capabilities" capabilities --json
primary_fq any
envelope_extras "$CUR_DIR/capabilities"
pyassert "capabilities lists at least 20 verbs" "$CUR_DIR/capabilities.out" <<'PY'
import json, sys
verbs = json.load(open(sys.argv[1], encoding="utf-8"))["data"]["verbs"]
assert len(verbs) >= 20, len(verbs)
PY
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 4: doctor reports typed unavailable entries and changes no state.
# ---------------------------------------------------------------------------
begin_step doctor
inputs_digest DOCTOR_BEFORE "${REG_FILES[@]}"
fq 4 FQUARRY-REF-309 "fquarry doctor --json" "$CUR_DIR/doctor" doctor --json
primary_fq any
envelope_extras "$CUR_DIR/doctor"
assert_field "$CUR_DIR/doctor.out" data.gate_status '"Pending"'
assert_field "$CUR_DIR/doctor.out" data.source_authentication '"Unavailable"'
assert_field "$CUR_DIR/doctor.out" data.observation_freshness '"Unknown"'
inputs_digest DOCTOR_AFTER "${REG_FILES[@]}"
[[ "$DOCTOR_BEFORE" == "$DOCTOR_AFTER" ]] ||
  die "step ${CUR_STEP}: registry digest changed across doctor (${DOCTOR_BEFORE} -> ${DOCTOR_AFTER})"
jstr v "$DOCTOR_BEFORE"
extra registry_digest_before "$v"
jstr v "$DOCTOR_AFTER"
extra registry_digest_after "$v"
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 5: robot-docs tour.
# ---------------------------------------------------------------------------
begin_step robot-docs-tour
fq 0 any "fquarry robot-docs tour --json" "$CUR_DIR/tour" robot-docs tour --json
primary_fq any
envelope_extras "$CUR_DIR/tour"
pyassert "tour has at least 3 steps" "$CUR_DIR/tour.out" <<'PY'
import json, sys
assert len(json.load(open(sys.argv[1], encoding="utf-8"))["data"]["steps"]) >= 3
PY
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 6: robot-docs verb forecast lanes (and an unregistered path exits 2).
# ---------------------------------------------------------------------------
begin_step robot-docs-verb
fq 0 any "fquarry robot-docs verb forecast lanes --json" "$CUR_DIR/verb" robot-docs verb forecast lanes --json
primary_fq any
envelope_extras "$CUR_DIR/verb"
pyassert "full registered path, flags and effects" "$CUR_DIR/verb.out" <<'PY'
import json, sys
verb = json.load(open(sys.argv[1], encoding="utf-8"))["data"]["verb"]
assert verb["command"] == "forecast lanes", verb["command"]
assert isinstance(verb["flags"], list) and isinstance(verb["effects"], list), verb
PY
fq 2 FQUARRY-REF-492 "robot-docs verb no-such noun (unregistered)" "$CUR_DIR/verb_bad" robot-docs verb no-such noun --json
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 7: robot-docs refusal; 491 and the M0 remedies of BD-019.02, BD-022, BD-012,
# BD-023, BD-052 and BD-034 return their registered rows; an unknown code exits 2.
# ---------------------------------------------------------------------------
begin_step robot-docs-refusal
REFUSAL_ROWS=(FQUARRY-REF-491:8 FQUARRY-REF-701:7 FQUARRY-REF-702:7 FQUARRY-REF-704:7
  FQUARRY-REF-601:8 FQUARRY-REF-605:8 FQUARRY-REF-608:8 FQUARRY-REF-130:3
  FQUARRY-REF-206:4 FQUARRY-REF-207:8)
for row in "${REFUSAL_ROWS[@]}"; do
  code="${row%%:*}"
  row_exit="${row##*:}"
  fq 0 any "robot-docs refusal ${code}" "$CUR_DIR/refusal_${code}" robot-docs refusal "$code" --json
  if [[ "$code" == "FQUARRY-REF-491" ]]; then
    primary_fq any
    envelope_extras "$CUR_DIR/refusal_${code}"
  fi
  pyassert "${code} row: code, exit ${row_exit}, meaning and remedy" "$CUR_DIR/refusal_${code}.out" "$code" "$row_exit" <<'PY'
import json, sys
row = json.load(open(sys.argv[1], encoding="utf-8"))["data"]["refusal"]
assert row["code"] == sys.argv[2], row
assert row["exit"] == int(sys.argv[3]), row
assert row["meaning"] and row["remedy"], row
PY
done
fq 2 FQUARRY-REF-492 "robot-docs refusal FQUARRY-REF-999 (unregistered)" "$CUR_DIR/refusal_bad" \
  robot-docs refusal FQUARRY-REF-999 --json
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 8: robot-docs schemas.
# ---------------------------------------------------------------------------
begin_step robot-docs-schemas
fq 0 any "fquarry robot-docs schemas --json" "$CUR_DIR/schemas" robot-docs schemas --json
primary_fq any
envelope_extras "$CUR_DIR/schemas"
assert_field "$CUR_DIR/schemas.out" data.envelope '"fquarry.envelope.v1"'
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 9: forecast-lanes-parity; same lane visibility with and without power detail.
# ---------------------------------------------------------------------------
begin_step forecast-lanes-parity
fq 0 any "fquarry forecast lanes --json" "$CUR_DIR/lanes" forecast lanes --json
primary_fq any
envelope_extras "$CUR_DIR/lanes"
fq 0 any "fquarry forecast lanes --show-power --json" "$CUR_DIR/power" forecast lanes --show-power --json
fq 0 any "fquarry robot-docs verb forecast lanes --json" "$CUR_DIR/verb" robot-docs verb forecast lanes --json
assert_field "$CUR_DIR/verb.out" data.verb.command '"forecast lanes"'
pyassert "plain and --show-power list the same lanes" "$CUR_DIR/lanes.out" "$CUR_DIR/power.out" <<'PY'
import json, sys
ids = [[l["id"] for l in json.load(open(p, encoding="utf-8"))["data"]["lanes"]] for p in sys.argv[1:3]]
assert ids[0] == ids[1] and ids[0], ids
PY
finish_step Reality "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 10: simulate-absent; `action simulate` is not in the executable registry at M0.
# ---------------------------------------------------------------------------
begin_step simulate-absent
fq 2 FQUARRY-REF-492 "fquarry action simulate --json" "$CUR_DIR/simulate" action simulate --json
primary_fq FQUARRY-REF-492
envelope_extras "$CUR_DIR/simulate"
assert_field "$CUR_DIR/simulate.out" next_actions.0.argv '["fquarry","robot-docs","tour"]'
expect 8 "generated parser has no executable action simulate" "$CUR_DIR/simulate_parse" \
  "$CASE_BIN" remedy-parse -- action simulate
fq 0 any "robot-docs verb action simulate (INV-SCOPE-1)" "$CUR_DIR/simulate_doc" robot-docs verb action simulate --json
pyassert "future verb shown only as unavailable with milestone and tour" "$CUR_DIR/simulate_doc.out" <<'PY'
import json, sys
env = json.load(open(sys.argv[1], encoding="utf-8"))
d = env["data"]
assert (d["status"], d["available"], d["unlock_milestone"], d["active_milestone"]) == ("Unavailable", False, "M1", "M0"), d
assert env["next_actions"][0]["argv"] == ["fquarry", "robot-docs", "tour"], env["next_actions"]
PY
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 11: gym-status-absent.
# ---------------------------------------------------------------------------
begin_step gym-status-absent
fq 2 FQUARRY-REF-492 "fquarry gym confirm status --request req-1 --json" "$CUR_DIR/gym" \
  gym confirm status --request req-1 --json
primary_fq FQUARRY-REF-492
envelope_extras "$CUR_DIR/gym"
assert_field "$CUR_DIR/gym.out" next_actions.0.argv '["fquarry","robot-docs","tour"]'
expect 8 "generated parser has no executable gym confirm status" "$CUR_DIR/gym_parse" \
  "$CASE_BIN" remedy-parse -- gym confirm status --request req-1
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 12: ref202-remedy; the registered FQUARRY-REF-202 remedy parses at the receiving
# boundary and executes. At M0 `--ref` resolution is unavailable (FQUARRY-REF-533,
# crates/fquarry-cli/src/lib.rs `local_input`), so the admitted claim is supplied
# through the documented local-input contract.
# ---------------------------------------------------------------------------
begin_step ref202-remedy
fq 0 any "robot-docs refusal FQUARRY-REF-202" "$CUR_DIR/ref202_doc" robot-docs refusal FQUARRY-REF-202 --json
pyassert "registered REF-202 remedy is claim explain --show-flip" "$CUR_DIR/ref202_doc.out" "$CUR_DIR/remedy_argv.txt" <<'PY'
import json, sys
remedy = json.load(open(sys.argv[1], encoding="utf-8"))["data"]["refusal"]["remedy"]
tokens = remedy.split()
assert tokens[:3] == ["fquarry", "claim", "explain"] and "--show-flip" in tokens, remedy
args = ["claim-1" if t == "ID" else t for t in tokens[1:]]
open(sys.argv[2], "w", encoding="utf-8").write("\n".join(args) + "\n")
PY
mapfile -t REMEDY_ARGV <"$CUR_DIR/remedy_argv.txt"
expect 0 "registered REF-202 remedy parses and reaches its route" "$CUR_DIR/ref202_parse" \
  "$CASE_BIN" remedy-parse -- "${REMEDY_ARGV[@]}"
fq 4 FQUARRY-REF-533 "remedy argv executed by reference (stored-reference resolution unavailable at M0)" \
  "$CUR_DIR/ref202_by_ref" "${REMEDY_ARGV[@]}" --json
fq 0 any "claim explain --show-flip on an admitted claim (local input)" "$CUR_DIR/admitted" \
  claim explain --show-flip --input "$FIX_DIR/claim_admitted.json" --json
primary_fq any
envelope_extras "$CUR_DIR/admitted"
assert_field "$CUR_DIR/admitted.out" data.flip_analysis.requested true
assert_field "$CUR_DIR/admitted.out" data.flip_analysis.status '"Unavailable"'
extra admitted_reference_via '"--input local contract; --ref resolves to FQUARRY-REF-533 at M0"'
inputs_digest IN_DIG "$FIX_DIR/claim_admitted.json" "${REG_FILES[@]}"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 13: ref202-hidden; opaque denial on a hidden reference.
# ---------------------------------------------------------------------------
begin_step ref202-hidden
fq 4 FQUARRY-REF-533 "claim explain --ref hidden-secret-99 --show-flip" "$CUR_DIR/hidden" \
  claim explain --ref hidden-secret-99 --show-flip --json
primary_fq FQUARRY-REF-533
envelope_extras "$CUR_DIR/hidden"
fq 4 FQUARRY-REF-533 "claim explain --ref does-not-exist-00 --show-flip" "$CUR_DIR/absent" \
  claim explain --ref does-not-exist-00 --show-flip --json
same_bytes "hidden and nonexistent references give byte-identical denials" "$CUR_DIR/hidden.canon" "$CUR_DIR/absent.canon"
fq 0 any "claim explain --show-flip on restricted input" "$CUR_DIR/restricted" \
  claim explain --show-flip --input "$FIX_DIR/claim_restricted.json" --json
assert_field "$CUR_DIR/restricted.out" data '{"state":"Redacted"}'
assert_field "$CUR_DIR/restricted.out" as_of.committed_head null
inputs_digest IN_DIG "$FIX_DIR/claim_restricted.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 14: reduced-privilege; only permitted remedies survive, hidden refs redacted.
# ---------------------------------------------------------------------------
begin_step reduced-privilege
CANDIDATES='[{"argv":["fquarry","robot-docs","tour"],"requires":"public_read"},'
CANDIDATES+='{"argv":["fquarry","claim","explain","--ref","secret-obj-1"],"requires":"scoped_read"},'
CANDIDATES+='{"argv":["fquarry","forecast","lanes"],"requires":"public_read"}]'
printf '%s' "$CANDIDATES" >"$CUR_DIR/candidates.json"
expect 0 "G-NEXT-1 filter: public-read-only role, hidden secret-obj-1" "$CUR_DIR/filter" \
  "$CASE_BIN" filter-next-actions --actions "$CUR_DIR/candidates.json" --world Reality \
  --public-read-only --hide-ref secret-obj-1
primary_case none
assert_field "$CUR_DIR/filter.out" permitted '[["fquarry","robot-docs","tour"],["fquarry","forecast","lanes"]]'
gnext 8 "scoped remedy refused under public-read-only" "$CUR_DIR/scope_only" \
  '{"argv":["fquarry","claim","explain","--ref","visible-obj-2"],"requires":"scoped_read"}' \
  --world Sim --public-read-only
assert_field "$CUR_DIR/scope_only.out" rejection_kind '"ScopeNotPermitted"'
gnext 8 "remedy naming a hidden reference is redacted under full scope" "$CUR_DIR/hidden_only" \
  '{"argv":["fquarry","claim","explain","--ref","secret-obj-1"],"requires":"scoped_read"}' \
  --world Sim --hide-ref secret-obj-1
assert_field "$CUR_DIR/hidden_only.out" rejection_kind '"HiddenReferenceRedacted"'
no_envelope_extras '"RemedyScopeContext::public_read_only(Reality), hidden_refs={secret-obj-1}"'
inputs_digest IN_DIG "$CUR_DIR/candidates.json" "${REG_FILES[@]}"
finish_step Reality "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 15: disabled-route; a disabled route never appears as a remedy, and an alias
# pointing at an unavailable route is refused at registry load.
# ---------------------------------------------------------------------------
begin_step disabled-route
printf '%s' "$CANDIDATES" >"$CUR_DIR/candidates.json"
expect 0 "G-NEXT-1 filter: public-read-only, forecast lanes disabled, hidden secret-obj-1" "$CUR_DIR/filter" \
  "$CASE_BIN" filter-next-actions --actions "$CUR_DIR/candidates.json" --world Reality \
  --public-read-only --disable-route "forecast lanes" --hide-ref secret-obj-1
primary_case none
assert_field "$CUR_DIR/filter.out" permitted '[["fquarry","robot-docs","tour"]]'
gnext 8 "disabled route refused under full scope" "$CUR_DIR/disabled_only" \
  '{"argv":["fquarry","forecast","lanes"],"requires":"public_read"}' \
  --world Reality --disable-route "forecast lanes"
assert_field "$CUR_DIR/disabled_only.out" rejection_kind '"RouteDisabled"'
expect 0 "registry loads without the planted alias (control)" "$CUR_DIR/registry_ok" "$CASE_BIN" registry-load
expect 8 "alias to an unavailable route is refused at registry load" "$CUR_DIR/registry_bad_alias" \
  "$CASE_BIN" registry-load --extra-alias "broken shortcut" --alias-target no.such.verb
no_envelope_extras '"RemedyScopeContext::public_read_only(Reality), disabled_routes={forecast lanes}"'
inputs_digest IN_DIG "$CUR_DIR/candidates.json" "${REG_FILES[@]}"
finish_step Reality "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 16: remedy-join; every M0 refusal remedy parses and reaches its route; the
# FQUARRY-REF-310 remedy pins the original identity.
# ---------------------------------------------------------------------------
begin_step remedy-join
expect 0 "M0 refusal-remedy join under the generated parser" "$CUR_DIR/join" "$CASE_BIN" remedy-join
primary_case none
assert_field "$CUR_DIR/join.out" total_refusals 143
assert_field "$CUR_DIR/join.out" m0_remedies_checked 57
capture REMEDIES_CHECKED python3 -I "$HELPER" get "$CUR_DIR/join.out" m0_remedies_checked
extra remedies_checked "$REMEDIES_CHECKED"
fq 0 any "robot-docs refusal FQUARRY-REF-310" "$CUR_DIR/ref310" robot-docs refusal FQUARRY-REF-310 --json
assert_field "$CUR_DIR/ref310.out" data.refusal.remedy '"fquarry action status --occurrence ID"'
gnext 0 "exit-9 recovery on the original occurrence is accepted" "$CUR_DIR/e9_original" \
  '{"argv":["fquarry","action","status","--cell","/synthetic-cell","--occurrence","orig-occ-42"],"requires":"scoped_read"}' \
  --world Sim --pin-occurrence orig-occ-42 --pin-cell /synthetic-cell
gnext 8 "exit-9 recovery with a substituted occurrence is rejected" "$CUR_DIR/e9_substituted" \
  '{"argv":["fquarry","action","status","--cell","/synthetic-cell","--occurrence","forged-occ-99"],"requires":"scoped_read"}' \
  --world Sim --pin-occurrence orig-occ-42 --pin-cell /synthetic-cell
assert_field "$CUR_DIR/e9_substituted.out" rejection_kind '"Exit9SubstitutedIdentity"'
gnext 8 "operator text with shell syntax never passes G-NEXT-1" "$CUR_DIR/injection" \
  '{"argv":["fquarry","claim","explain","--ref","id;rm"],"requires":"scoped_read"}' --world Sim
assert_field "$CUR_DIR/injection.out" rejection_kind '"UntrustedTextInjection"'
no_envelope_extras null
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 17: planted-remedy; an unparseable remedy planted in the refusal table is caught.
# ---------------------------------------------------------------------------
begin_step planted-remedy
expect 8 "join with a planted unparseable FQUARRY-REF-102 remedy" "$CUR_DIR/planted" \
  "$CASE_BIN" remedy-join --plant-code FQUARRY-REF-102 --plant-remedy "fquarry unit explain --nonexistent-flag ID"
primary_case none
pyassert "exactly one failure, on FQUARRY-REF-102" "$CUR_DIR/planted.out" <<'PY'
import json, sys
failures = json.load(open(sys.argv[1], encoding="utf-8"))["failures"]
assert [f["code"] for f in failures] == ["FQUARRY-REF-102"], failures
PY
no_envelope_extras null
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 18: ref492-parity; the parser constant equals the registered 492 row.
# ---------------------------------------------------------------------------
begin_step ref492-parity
expect 0 "parser CLI_USAGE constant equals the refusals.toml 492 row" "$CUR_DIR/parity" "$CASE_BIN" ref492-parity
primary_case none
expect 8 "negative control: a 492 row with exit 4 fails parity" "$CUR_DIR/parity_planted" \
  "$CASE_BIN" ref492-parity --plant-exit 4
fq 2 FQUARRY-REF-492 "parser emits 492 for an unknown verb" "$CUR_DIR/parser_492" no-such-noun no-such-verb --json
assert_field "$CUR_DIR/parser_492.out" next_actions.0.argv '["fquarry","robot-docs","tour"]'
fq 0 any "robot-docs refusal FQUARRY-REF-492" "$CUR_DIR/row_492" robot-docs refusal FQUARRY-REF-492 --json
pyassert "shipped parser output agrees with the registered row" "$CUR_DIR/parser_492.out" "$CUR_DIR/row_492.out" <<'PY'
import json, sys
parser = json.load(open(sys.argv[1], encoding="utf-8"))
row = json.load(open(sys.argv[2], encoding="utf-8"))["data"]["refusal"]
assert parser["refusal"]["code"] == row["code"] == "FQUARRY-REF-492", (parser["refusal"], row)
assert parser["exit"] == row["exit"] == 2, (parser["exit"], row["exit"])
assert row["remedy"] == "fquarry robot-docs verb NAME", row["remedy"]
PY
no_envelope_extras null
finish_step Replay "$REG_DIGEST"

# ---------------------------------------------------------------------------
# Step 19: completion; generated from verbs.toml, byte-stable, equal to the checked-in
# files, free of absent verbs, and every completed path and flag agrees with the parser
# and with `robot-docs verb` (all paths, not a sample).
# ---------------------------------------------------------------------------
begin_step completion
for shell in bash zsh; do
  expect 0 "generate ${shell} completion" "$CUR_DIR/${shell}_1" "$GEN_BIN" "$shell"
  # gen_completions prints a script, not a JSON report: it carries no refusal code.
  if [[ "$shell" == "bash" ]]; then set_primary none ""; fi
  expect 0 "regenerate ${shell} completion" "$CUR_DIR/${shell}_2" "$GEN_BIN" "$shell"
  same_bytes "${shell} completion regenerates byte-stably" "$CUR_DIR/${shell}_1.out" "$CUR_DIR/${shell}_2.out"
  same_bytes "${shell} completion equals the checked-in file" "$CUR_DIR/${shell}_1.out" "$COMPLETIONS_DIR/fquarry.${shell}"
done
expect 0 "bash -n on the generated bash completion" "$CUR_DIR/bash_syntax" bash -n "$CUR_DIR/bash_1.out"
ZSH_CHECKED=false
if command -v zsh >/dev/null 2>&1; then
  expect 0 "zsh -n on the generated zsh completion" "$CUR_DIR/zsh_syntax" zsh -n "$CUR_DIR/zsh_1.out"
  ZSH_CHECKED=true
fi
pyassert "no absent verbs; multi-word prefixes present; no dead zsh array" "$CUR_DIR/bash_1.out" "$CUR_DIR/zsh_1.out" <<'PY'
import sys
bash, zsh = (open(p, encoding="utf-8").read() for p in sys.argv[1:3])
for forbidden in ("action simulate", "gym confirm status", "site cockpit"):
    assert forbidden not in bash and forbidden not in zsh, forbidden
for prefix in ('"data dialect"', '"forecast"', '"robot-docs"', '"ledger"'):
    assert prefix in bash and prefix in zsh, prefix
assert "local -a commands" not in zsh
PY
expect 0 "active completion entries from the registry" "$CUR_DIR/entries" "$CASE_BIN" completion-entries
pyassert "completion entries listed" "$CUR_DIR/entries.out" "$CUR_DIR/entries.tsv" <<'PY'
import json, sys
entries = json.load(open(sys.argv[1], encoding="utf-8"))
assert entries, "no completion entries"
with open(sys.argv[2], "w", encoding="utf-8") as f:
    for path, flags in entries.items():
        f.write(path + "\t" + json.dumps(sorted(flags)) + "\n")
PY
PATHS_CHECKED=0
while IFS=$'\t' read -r -u 3 path flags; do
  read -r -a words <<<"$path"
  b="$CUR_DIR/path_${path// /_}"
  expect 0 "completed path parses: ${path} --help" "$b.parse" \
    "$CASE_BIN" remedy-parse --parse-only -- "${words[@]}" --help
  fq 0 any "robot-docs verb ${path}" "$b" robot-docs verb "${words[@]}" --json
  pyassert "completion flags equal robot-docs flags for ${path}" "$b.out" "$flags" <<'PY'
import json, sys
verb = json.load(open(sys.argv[1], encoding="utf-8"))["data"]["verb"]
doc = set(verb["flags"]) | {"--" + o["name"] for o in verb["options"]}
assert doc == set(json.loads(sys.argv[2])), (sorted(doc), sys.argv[2])
PY
  PATHS_CHECKED=$((PATHS_CHECKED + 1))
done 3<"$CUR_DIR/entries.tsv"
extra paths_checked "$PATHS_CHECKED"
extra zsh_syntax_checked "$ZSH_CHECKED"
no_envelope_extras null
inputs_digest IN_DIG "$COMPLETIONS_DIR/fquarry.bash" "$COMPLETIONS_DIR/fquarry.zsh" "${REG_FILES[@]}"
finish_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 20: verify-bundle (submit the bundle to fquarry-verify): not runnable yet.
# ---------------------------------------------------------------------------
not_runnable verify-bundle "no fquarry-verify stage is registered for GATE-SURF-01 / BD-024.03 and no producer bundle emitter exists for it; a producer-minted trust root would only relabel this PassSelfVerified run"
