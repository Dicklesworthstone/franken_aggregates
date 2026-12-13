#!/usr/bin/env bash
# BD-024.02 (fq-oqo): M0 domain read routes (claim, unit explain, time cut, ledger,
# forecast lanes), 12 BD-017 steps.
#
# Runs PRE-BUILT binaries only; this script never calls `cargo`:
#   fquarry            (package fquarry-cli)          BD024_02_FQUARRY_BIN
#   xtask              (BD-017 `e2e-log`)              BD024_02_XTASK_BIN
#   gate_surf_02_case  (fquarry-cli example)           BD024_02_CASE_BIN
# Defaults are ${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/{fquarry,xtask,examples/gate_surf_02_case}.
# Build them first, for example:
#   cargo build --locked -p xtask --bins && cargo build --locked -p fquarry-cli --bins --examples
#
# Every command's exit code is captured from the process itself and compared with the
# exit it is expected to have. A mismatch, a failed assertion or a refused log write
# stops the run with exit 8. The script writes one BD-017 record per acceptance-criteria
# step, in AC order, against the frozen step roster
# crates/fquarry-cli/tests/fixtures/bd024_02_roster.json. Library-built inputs (claim
# payloads, ledger cells) come from `gate_surf_02_case prepare`, which uses the same
# builders as crates/fquarry-cli/tests/domain_routes_bd024_02.rs.
#
# Producer self-check only (PassSelfVerified); never GateVerdict::Pass.
# Step 12 (`verify-bundle`, submit the bundle to fquarry-verify) CANNOT run yet: no
# fquarry-verify stage is registered for BD-024.02 and no producer bundle emitter
# exists for it. The script does not fake it: after step 11 it checks the 11-record log
# (truncated, exit 8) and the tamper controls, then stops with exit 8.
# shellcheck disable=SC2154 # capture/jstr assign through printf -v
set -euo pipefail

BEAD="BD-024.02"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD024_02_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_02_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
CASE_BIN="${BD024_02_CASE_BIN:-$TARGET_DIR/debug/examples/gate_surf_02_case}"
STEP_ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd024_02_roster.json"
LANES_TOML="$REPO_ROOT/registries/forecast_lanes.toml"
VERBS_TOML="$REPO_ROOT/registries/verbs.toml"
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
if ! command -v python3 >/dev/null 2>&1; then
  refuse_setup "python3 is required for digests and JSON assertions"
fi
for frozen in "$STEP_ROSTER" "$LANES_TOML" "$VERBS_TOML"; do
  [[ -r "$frozen" ]] || refuse_setup "missing frozen input $frozen"
done

if [[ -n "${BD024_02_OUT_DIR:-}" ]]; then
  OUT_DIR="$BD024_02_OUT_DIR"
  mkdir -p "$OUT_DIR"
elif ! OUT_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-02.XXXXXX")"; then
  refuse_setup "mktemp failed"
fi
RUN_ID="${BD024_02_RUN_ID:-bd024-02-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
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
  extra role "$ROLE_JSON"
  end_step "$1" "$2"
}

# ---------------------------------------------------------------------------
# Setup: begin the BD-017 log against the frozen roster; prepare library fixtures.
# ---------------------------------------------------------------------------
expect 0 "e2e-log begin (frozen roster)" "$CUR_DIR/begin" \
  "$XTASK_BIN" e2e-log begin --log "$LOG" --roster "$STEP_ROSTER" --run-id "$RUN_ID"
expect 0 "prepare library-built fixtures" "$CUR_DIR/prepare" "$CASE_BIN" prepare --out-dir "$FIX_DIR"
MANIFEST="$CUR_DIR/prepare.out"
capture OK_STORE python3 -I "$HELPER" get "$MANIFEST" cells.ledger_ok.store
capture OK_TIP python3 -I "$HELPER" get "$MANIFEST" cells.ledger_ok.tip
capture CORRUPT_STORE python3 -I "$HELPER" get "$MANIFEST" cells.ledger_corrupt.store
capture CORRUPT_TIP python3 -I "$HELPER" get "$MANIFEST" cells.ledger_corrupt.tip

# ---------------------------------------------------------------------------
# Step 1: claim-forms, the three spellings (and the two local-input forms).
# By-reference reads resolve to FQUARRY-REF-533 (exit 4) at M0: stored-reference
# resolution is unavailable (crates/fquarry-cli/src/lib.rs `local_input`).
# ---------------------------------------------------------------------------
begin_step claim-forms
fq 4 FQUARRY-REF-533 "claim explain --ref claim-42" "$CUR_DIR/by_flag" claim explain --ref claim-42 --json
primary_fq FQUARRY-REF-533
envelope_extras "$CUR_DIR/by_flag"
fq 4 FQUARRY-REF-533 "claim explain claim-42 (positional)" "$CUR_DIR/by_pos" claim explain claim-42 --json
fq 4 FQUARRY-REF-533 "claim why claim-42 (alias)" "$CUR_DIR/by_alias" claim why claim-42 --json
same_bytes "--ref and positional envelopes are byte-identical" "$CUR_DIR/by_flag.canon" "$CUR_DIR/by_pos.canon"
same_bytes "positional and alias envelopes are byte-identical" "$CUR_DIR/by_pos.canon" "$CUR_DIR/by_alias.canon"
fq 0 any "claim explain --show-flip (admitted local input)" "$CUR_DIR/input_explain" \
  claim explain --show-flip --input "$FIX_DIR/claim_admitted.json" --json
fq 0 any "claim why --show-flip (admitted local input)" "$CUR_DIR/input_why" \
  claim why --show-flip --input "$FIX_DIR/claim_admitted.json" --json
same_bytes "local-input explain and why are byte-identical" "$CUR_DIR/input_explain.canon" "$CUR_DIR/input_why.canon"
assert_field "$CUR_DIR/input_explain.out" data.flip_analysis.requested true
assert_field "$CUR_DIR/input_explain.out" data.flip_analysis.status '"Unavailable"'
inputs_digest IN_DIG "$FIX_DIR/claim_admitted.json" "$VERBS_TOML"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 2: claim-dup-ref, the reference supplied twice exits 2 with FQUARRY-REF-492.
# ---------------------------------------------------------------------------
begin_step claim-dup-ref
fq 2 FQUARRY-REF-492 "claim explain --ref x y" "$CUR_DIR/dup_explain" claim explain --ref x y --json
primary_fq FQUARRY-REF-492
envelope_extras "$CUR_DIR/dup_explain"
assert_field "$CUR_DIR/dup_explain.out" next_actions.0.argv '["fquarry","robot-docs","verb","claim","explain"]'
fq 2 FQUARRY-REF-492 "claim why x --ref y" "$CUR_DIR/dup_why" claim why x --ref y --json
assert_field "$CUR_DIR/dup_why.out" next_actions.0.argv '["fquarry","robot-docs","verb","claim","explain"]'
inputs_digest IN_DIG "$VERBS_TOML"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 3: claim-hidden, opaque denial indistinguishable from an absent reference.
# ---------------------------------------------------------------------------
begin_step claim-hidden
fq 4 FQUARRY-REF-533 "claim explain --ref hidden-secret-99" "$CUR_DIR/hidden" \
  claim explain --ref hidden-secret-99 --json
primary_fq FQUARRY-REF-533
envelope_extras "$CUR_DIR/hidden"
fq 4 FQUARRY-REF-533 "claim explain --ref does-not-exist-00" "$CUR_DIR/absent" \
  claim explain --ref does-not-exist-00 --json
same_bytes "hidden and nonexistent references give byte-identical denials" "$CUR_DIR/hidden.canon" "$CUR_DIR/absent.canon"
fq 0 any "claim explain --show-flip on restricted input" "$CUR_DIR/restricted" \
  claim explain --show-flip --input "$FIX_DIR/claim_restricted.json" --json
assert_field "$CUR_DIR/restricted.out" data '{"state":"Redacted"}'
assert_field "$CUR_DIR/restricted.out" as_of.committed_head null
inputs_digest IN_DIG "$FIX_DIR/claim_restricted.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 4: unit-explain --show-card on the catalog example input.
# ---------------------------------------------------------------------------
begin_step unit-explain
fq 0 any "unit explain --show-card" "$CUR_DIR/unit" \
  unit explain --show-card --input "$FIX_DIR/unit_example.json" --json
primary_fq any
envelope_extras "$CUR_DIR/unit"
assert_field "$CUR_DIR/unit.out" data.conversion_card.id '"example-card"'
inputs_digest IN_DIG "$FIX_DIR/unit_example.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 5: time-cut, an incomplete source cut degrades with FQUARRY-REF-309 (exit 4).
# ---------------------------------------------------------------------------
begin_step time-cut
fq 4 FQUARRY-REF-309 "time cut (incomplete source cut)" "$CUR_DIR/time_cut" \
  time cut --input "$FIX_DIR/time_cut_incomplete_bd024_02.json" --json
primary_fq any
envelope_extras "$CUR_DIR/time_cut"
assert_field "$CUR_DIR/time_cut.out" warnings.0.code '"FQUARRY-REF-309"'
inputs_digest IN_DIG "$FIX_DIR/time_cut_incomplete_bd024_02.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 6: ledger-show; every M0 ledger route carries BD-009 ReadCutEvidence unchanged.
# ---------------------------------------------------------------------------
begin_step ledger-show
LEDGER_ROUTES=("show" "trace" "verify" "replay --explain")
for route in "${LEDGER_ROUTES[@]}"; do
  read -r -a words <<<"$route"
  name="${route%% *}"
  fq 0 any "ledger ${route}" "$CUR_DIR/ledger_${name}" ledger "${words[@]}" --input "$FIX_DIR/ledger_ok_query.json" --json
  if [[ "$name" == "show" ]]; then
    primary_fq any
    envelope_extras "$CUR_DIR/ledger_show"
  fi
  expect 0 "BD-009 ReadCutEvidence parity: ledger ${route}" "$CUR_DIR/parity_${name}" \
    "$CASE_BIN" read-cut-parity --store "$OK_STORE" --tip "$OK_TIP" --route-out "$CUR_DIR/ledger_${name}.out"
  assert_field "$CUR_DIR/parity_${name}.out" library_freshness '"Unknown"'
done
expect 8 "negative control: a forged Current freshness fails parity" "$CUR_DIR/parity_forged" \
  "$CASE_BIN" read-cut-parity --store "$OK_STORE" --tip "$OK_TIP" \
  --route-out "$CUR_DIR/ledger_show.out" --forge-freshness Current
pyassert "forged reply fails on the freshness field" "$CUR_DIR/parity_forged.out" <<'PY'
import json, sys
r = json.load(open(sys.argv[1], encoding="utf-8"))
assert any("freshness mismatch" in f for f in r["failed"]), r["failed"]
PY
inputs_digest IN_DIG "$FIX_DIR/ledger_ok_query.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 7: ledger-verify-corrupt, a corrupted stored frame gives FQUARRY-REF-232 (exit 8).
# ---------------------------------------------------------------------------
begin_step ledger-verify-corrupt
fq 0 any "ledger verify before tampering (control)" "$CUR_DIR/verify_before" \
  ledger verify --input "$FIX_DIR/ledger_corrupt_query.json" --json
expect 0 "overwrite the committed tip object with 'corrupt'" "$CUR_DIR/tamper" \
  python3 -I -c 'import os, sys; p = sys.argv[1]; assert os.path.isfile(p), p; open(p, "wb").write(b"corrupt")' \
  "$CORRUPT_STORE/objects/$CORRUPT_TIP"
fq 8 FQUARRY-REF-232 "ledger verify after corrupting the tip frame" "$CUR_DIR/verify_after" \
  ledger verify --input "$FIX_DIR/ledger_corrupt_query.json" --json
primary_fq FQUARRY-REF-232
envelope_extras "$CUR_DIR/verify_after"
jstr v "objects/$CORRUPT_TIP"
extra tampered_object "$v"
inputs_digest IN_DIG "$FIX_DIR/ledger_corrupt_query.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 8: ledger-stale, a fresh-purpose read at a stale head refuses 238 (exit 4)
# while still serving the scoped historical read.
# ---------------------------------------------------------------------------
begin_step ledger-stale
fq 4 FQUARRY-REF-238 "ledger show --require-current" "$CUR_DIR/stale" \
  ledger show --require-current --input "$FIX_DIR/ledger_ok_query.json" --json
primary_fq FQUARRY-REF-238
envelope_extras "$CUR_DIR/stale"
assert_field "$CUR_DIR/stale.out" warnings.0.code '"FQUARRY-REF-238"'
assert_field "$CUR_DIR/stale.out" data.frames '"1"'
assert_field "$CUR_DIR/stale.out" data.current_decision_admission '"Withheld"'
fq 2 FQUARRY-REF-492 "ledger show --require-current --historical (usage)" "$CUR_DIR/exclusive" \
  ledger show --require-current --historical --input "$FIX_DIR/ledger_ok_query.json" --json
assert_field "$CUR_DIR/exclusive.out" next_actions.0.argv '["fquarry","robot-docs","verb","ledger","show"]'
inputs_digest IN_DIG "$FIX_DIR/ledger_ok_query.json"
finish_step Sim "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 9: forecast-lanes over registries/forecast_lanes.toml (RL-AGG-01..05).
# ---------------------------------------------------------------------------
begin_step forecast-lanes
fq 0 any "forecast lanes" "$CUR_DIR/lanes" forecast lanes --json
primary_fq any
envelope_extras "$CUR_DIR/lanes"
LANES_PLAIN="$CUR_DIR/lanes.out"
pyassert "exactly RL-AGG-01..05" "$LANES_PLAIN" <<'PY'
import json, sys
ids = [l["id"] for l in json.load(open(sys.argv[1], encoding="utf-8"))["data"]["lanes"]]
assert ids == ["RL-AGG-01", "RL-AGG-02", "RL-AGG-03", "RL-AGG-04", "RL-AGG-05"], ids
PY
extra lanes '["RL-AGG-01","RL-AGG-02","RL-AGG-03","RL-AGG-04","RL-AGG-05"]'
inputs_digest IN_DIG "$LANES_TOML"
finish_step Reality "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 10: forecast-lanes-power, the same lane set, typed pending power only.
# ---------------------------------------------------------------------------
begin_step forecast-lanes-power
fq 0 any "forecast lanes --show-power" "$CUR_DIR/power" forecast lanes --show-power --json
primary_fq any
envelope_extras "$CUR_DIR/power"
pyassert "same lanes as step 9; power Pending with no numeric figure" "$LANES_PLAIN" "$CUR_DIR/power.out" <<'PY'
import json, sys
plain = [l["id"] for l in json.load(open(sys.argv[1], encoding="utf-8"))["data"]["lanes"]]
lanes = json.load(open(sys.argv[2], encoding="utf-8"))["data"]["lanes"]
assert [l["id"] for l in lanes] == plain, ([l["id"] for l in lanes], plain)
for lane in lanes:
    assert lane["power"]["status"] == "Pending", lane
    assert lane["power"]["effective_sample_size"] is None, lane
    assert lane["power"]["qualification_receipt"] is None, lane
PY
extra lanes '["RL-AGG-01","RL-AGG-02","RL-AGG-03","RL-AGG-04","RL-AGG-05"]'
inputs_digest IN_DIG "$LANES_TOML"
finish_step Reality "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 11: remedy-reachability; every tabled next action (§§8.6, 9.6, 13.6 and
# FQUARRY-REF-223) parses under the generated parser and reaches a registered route.
# ---------------------------------------------------------------------------
begin_step remedy-reachability
TABLED_REMEDIES=(
  "claim explain --ref claim-1"
  "claim explain --ref claim-1 --show-flip"
  "claim absence --ref claim-1"
  "claim trace --ref claim-1"
  "unit explain --claim claim-1"
  "unit explain --claim claim-1 --show-card"
  "ledger show --head head-1"
  "ledger verify --head head-1"
  "ledger replay --receipt rec-1 --explain"
  "doctor --json"
  "forecast lanes --show-power"
)
for i in "${!TABLED_REMEDIES[@]}"; do
  read -r -a words <<<"${TABLED_REMEDIES[$i]}"
  expect 0 "fquarry ${TABLED_REMEDIES[$i]} parses and reaches its route" "$CUR_DIR/remedy_$i" \
    "$CASE_BIN" remedy-parse -- "${words[@]}"
  assert_field "$CUR_DIR/remedy_$i.out" handler_available true
done
primary_case none
expect 8 "negative control: an unparseable remedy is caught" "$CUR_DIR/remedy_planted" \
  "$CASE_BIN" remedy-parse -- unit explain --nonexistent-flag ID
no_envelope_extras null
extra remedies_checked "${#TABLED_REMEDIES[@]}"
printf '%s\n' "${TABLED_REMEDIES[@]}" >"$CUR_DIR/remedies.txt"
inputs_digest IN_DIG "$CUR_DIR/remedies.txt" "$VERBS_TOML"
finish_step Replay "$IN_DIG"

# ---------------------------------------------------------------------------
# Step 12: verify-bundle (submit the bundle to fquarry-verify): not runnable yet.
# ---------------------------------------------------------------------------
not_runnable verify-bundle "no fquarry-verify stage is registered for BD-024.02 and no producer bundle emitter exists for it; a producer-minted trust root would only relabel this PassSelfVerified run"
