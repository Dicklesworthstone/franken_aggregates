# shellcheck shell=bash
# What bd-068.sh (collection) and bd-025.sh (assembly) share: a step log by `xtask e2e-log` with a step for each row of
# the milestone, and the signature under the result. Sourced. After `prepare` the caller sets WHOLE: its `fquarry-verify`
# command without `--only` and `--out`.

# prepare BIN_DIR NEW_FOLDER NAME...: every NAME is a variable that the caller of the script has to set.
prepare() {
  local bin="$1" folder="$2" name
  shift 2
  for name in "$@"; do
    [[ -n "${!name:-}" ]] || { echo "$name is not set (see the head of this script)" >&2; exit 5; }
  done
  XTASK="$bin/xtask" VERIFY_BIN="$bin/fquarry-verify"
  for name in "$XTASK" "$VERIFY_BIN"; do
    [[ -x "$name" ]] || { echo "missing $name; build xtask and fquarry-verify first" >&2; exit 5; }
  done
  [[ ! -e "$folder" ]] || { echo "the output folder exists: $folder" >&2; exit 5; }
  mkdir -p "$folder/steps" || exit 5
  OUT="$(cd "$folder" && pwd)" ID="$(basename "$0" .sh)"
  LOG="$OUT/steps.jsonl" ROSTER="$OUT/step-roster.json" RUN_ID="$ID-$(date -u +%Y%m%dT%H%M%SZ)"
}

# held WHAT: something did not hold, so nothing is signed. A step's own answer says why; the whole command says what
# stands and what to reproduce.
held() {
  local status=0 why="$OUT/steps/$1.out"
  [[ -s "$why" ]] || why="$OUT"
  echo "$1 did not hold; see $why" >&2
  "${WHOLE[@]}" >"$OUT/held.json" || status=$?
  if ((status == 0)); then
    cat "$OUT/steps/$1.out" "$OUT/steps/$1.err" >&2 || true
    exit 8
  fi
  cat "$OUT/held.json"
  ((status >= 2 && status <= 9)) || status=8 # a crash or a signal is not an answer of `fquarry-verify`
  exit "$status"
}

# begin: start the log for the steps whose names come on standard input.
begin() {
  local name comma=""
  {
    printf '{"schema":"fquarry.step_roster.v1","roster_id":"%s.v1","steps":[' "$ID"
    while read -r name; do
      printf '%s{"step":"%s","world":"Replay","required_detail_fields":' "$comma" "$name"
      printf '["case_id","expected_digest","inputs_digest","receipt_id"]}'
      comma=","
    done
    echo ']}'
  } >"$ROSTER"
  "$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || {
    cat "$OUT/begin.json" >&2
    exit 8
  }
}

# step NAME DETAILS [e2e-log option...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" details="$2" status
  shift 2
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit 0 --stdout-file "$OUT/steps/$name.out" --stderr-file "$OUT/steps/$name.err" \
    --detail-json "$details" "$@")" || held "$name"
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

# plain NAME [e2e-log option...] -- PROGRAM ARGUMENT...: a step that judges no single row. GIVEN is the input's digest.
plain() {
  local name="$1"
  shift
  step "$name" "{\"case_id\":\"$name\",\"expected_digest\":null,\"inputs_digest\":\"$GIVEN\",\"receipt_id\":null}" "$@"
}

# rows FILE: a step for each line, which has a name, the key of a row, and the details.
rows() {
  local name key details
  while IFS=$'\t' read -r -u 3 name key details; do
    step "$name" "$details" -- "${WHOLE[@]}" --only "$key"
  done 3<"$1"
}

# seal WHAT KEY_FILE: write WHAT.json with the whole command, sign it, and check the log.
seal() {
  local receipt="$OUT/$1.json" signed="$OUT/$1.signed.json"
  plain "$1" --output "receipt=$receipt" -- "${WHOLE[@]}" --out "$receipt"
  plain "sign-$1-receipt" --output "receipt=$signed" -- "$XTASK" sign-collection-receipt --key "$2" \
    --input "$receipt" --out "$signed" --json
  "$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" \
    --require-observed >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }
  echo "$ID: signed receipt $signed; log $LOG"
}
