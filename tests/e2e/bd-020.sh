#!/usr/bin/env bash
# BD-020, GATE-FCST-01 M0: forecasts that a witness and Bitcoin date before their outcomes, and what a reporter could
# change about them afterwards (§11.4, §11.7). tests/e2e/lib/battery.sh runs it and describes the variables that choose
# the programs, the commit and the OS users.
#
# The cases are in crates/xtask/examples/fcst_case.rs, their inputs and outcomes in gate-fcst-01/cases.toml, and their
# answers in gate-fcst-01/stage.json. They call the registry. The gate's own steps then ask the program that people use:
#   original   it takes over the tape that BD-048 captured on Day 1: every forecast is registered with the digest and the
#              time bound that follow from the tape's files, no row is closed and no score exists. Without the trust file,
#              or with one changed byte, nothing is stored
#   tapes      the files of every case, as a forecaster, a witness and an archive would hand them over
#   commands   `fquarry forecast register`, `resolve` and `audit` come to the outcome of every case, or refuse it at
#              the same step for the same reason; what they refuse changes nothing
#   records    what register, due, show and score say about the tape whose rows are all closed, and that the monitor of
#              GATE-FCST-03 counts its one scored row as raw information only
#   remedies   the four refusals of §11.6, and the remedy of each run as the envelope words it
#
# Apart from the original tape, forecasts, releases and keys are made for this test; the Bitcoin proof is real. The rows
# of the original tape fall due from 1 January 2027 on. How they end is not shown here.
#
# Needs xtask, fquarry, fquarry-verify and the xtask example fcst_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

case "${1:-}" in
  "")
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-020-$(date -u +%Y%m%dT%H%M%SZ)}"
    export BATTERY_CASE_DETAILS="roster_digest=/report/roster_digest commitment_digest=/report/commitment_digest
      witness_id=/report/witness_id evidence_cut_id=/report/evidence_cut_id"
    exec bash tests/e2e/lib/battery.sh run gate-fcst-01 fcst_case original,tapes,commands,records,remedies \
      bash tests/e2e/bd-020.sh
    ;;
  tapes) exec "$BATTERY_BIN_DIR/examples/fcst_case" tapes "$TREE" "$OUT/tapes" ;;
esac

exec python3 -I - "$1" "$BATTERY_BIN_DIR/fquarry" "$OUT" <<'PY'
import json, re, shutil, subprocess, sys, tomllib
from collections import Counter
from pathlib import Path

step, program, out = sys.argv[1], sys.argv[2], Path(sys.argv[3])
given = tomllib.loads(Path("crates/fquarry-verify/fixtures/known_answers/gate-fcst-01/cases.toml").read_text())
rows = {row["opportunity"]: row for row in given["roster"]["rows"]}
index, bid_tab, gap = rows
trust = ["--witness-config", out / "tapes/trust.json"]


def tape(case):
    return ["--tape-dir", out / "tapes" / case / "tape"]


def expect(holds, *found):
    if not holds:
        sys.exit(f"{step}: {found}")


def run(words, exit_code=0, code=None, because=""):
    """The envelope of a forecast command that has to end like this. Its environment is empty."""
    argv = [program, "forecast", *map(str, words), "--json"]
    done = subprocess.run(argv, capture_output=True, text=True, env={})
    envelope = json.loads(done.stdout)
    refusal = envelope.get("refusal") or {"code": None, "why": ""}
    expect((done.returncode, refusal["code"]) == (exit_code, code) and because in refusal["why"], argv,
           done.returncode, refusal)
    return envelope


def data(*words):
    return run(words)["data"]


def original():
    """The registry keeps its store inside the tape's folder, so it gets a copy of the original tape."""
    derived = json.loads((out / "cases/original-tape.answer").read_text())["found"]
    roster = re.match("roster ([0-9a-f]{64}): ", derived)[1]
    forecasts = re.findall(r"(\S+) ([0-9a-f]{64}) before (\d+)", derived)
    sealed, witness = Path("registries/day1_tape"), ["--witness-config", "registries/witness_trust.json"]
    whole, changed = (shutil.copytree(sealed, out / name) for name in ("day1-tape", "day1-tape-changed"))
    stream = changed / "commitments" / forecasts[-1][0] / "distribution.bin"
    first, *rest = stream.read_bytes()
    stream.write_bytes(bytes([first ^ 1, *rest]))

    register = ["register", "--opportunity", forecasts[0][0]]
    run([*register, "--tape-dir", whole], 8, "FQUARRY-REF-308", "trust root not configured")
    run([*register, "--tape-dir", changed, *witness], 8, "FQUARRY-REF-308", "pinned Distribution stream BLAKE3")
    for folder in (whole, changed):
        expect("journal_head" not in data("due", "--tape-dir", folder), folder, "a refused tape was stored")

    there = ["--tape-dir", whole, *witness]
    for opportunity, commitment, bound in forecasts:
        entry = data("register", "--opportunity", opportunity, *there)
        expect((entry["roster_digest"], entry["frozen_commitment_digest"], entry["witness_upper_bound_ns"],
                entry["registration_action"]) == (roster, commitment, bound, "ImportedRegistration"), entry)
    count = data("audit", "--show-vintages", *there)["coverage"]
    expect(derived.endswith(f"; {count['closed_dispositions']} of {count['due_roster_rows']} due rows closed")
           and count["is_original_capture"] is True, count)
    lane_of = {row["opportunity"]: row["lane"] for row in json.loads((sealed / "roster.json").read_text())["rows"]}
    lanes = Counter(lane_of[opportunity] for opportunity, _, _ in forecasts)
    for lane, count in lanes.items():
        score = data("score", "--lane", lane, *there)
        expect((score["witness_verified"], score["registered_count"], score["pending_count"], score["scored_count"])
               == (True, count, count, 0), score)
    return {"registered": len(forecasts), "lanes": lanes}


def words_of(receipt):
    values = [receipt[key] for key in ("actual_value_scaled", "abs_error_forecast_scaled", "abs_error_baseline_scaled")]
    if receipt["scored"] or values != [None] * 3:
        return "{}: misses {} by {}, the baseline by {}".format(receipt["closure"].capitalize(), *values)
    return f"{receipt['closure'].capitalize()}: score withheld"


def command_case(case, exit_code):
    name, refused = case["name"], case.get("refused", {})
    told = [] if case.get("change") == "no-trust-file" else trust
    if not told:
        # A trust file that the tape itself brings counts for nothing.
        shutil.copy(trust[1], out / "tapes" / name / "tape/trust_root.json")

    def ends(at, last=True):
        if last and refused.get("step") == at:
            return exit_code, f"FQUARRY-REF-{refused['code']}", refused["because"]
        return 0, None, ""

    run(["register", "--opportunity", index, *tape(name), *told], *ends("import"))
    if refused.get("step") == "import":
        expect("journal_head" not in data("due", *tape(name)), name, "a refused tape was stored")
        return f"import refused: {refused['because']}"
    found = ""
    for number, release in enumerate(case.get("releases", []), 1):
        row = given["releases"][release]["opportunity"]
        before = data("show", "--opportunity", row, *tape(name))
        end = ends("resolve", number == len(case["releases"]))
        release = out / "tapes" / name / f"release-{number}.json"
        done = run(["resolve", "--lane", rows[row]["lane"], "--snapshot-file", release, *tape(name), *told], *end)
        if end[0]:
            expect(data("show", "--opportunity", row, *tape(name)) == before, name, "a refused release was recorded")
            return f"resolve refused: {refused['because']}"
        found = words_of(done["data"]["receipt"])
    if case.get("audit"):
        audit = run(["audit", "--show-vintages", *tape(name), *told], *ends("audit"))
        if refused:
            return f"audit refused: {refused['because']}"
        count = audit["data"]["coverage"]
        expect(count["closed_ratio_equals_one"] is True and count["is_original_capture"] is True, name, count)
        found = "{} of {} due rows closed: {}".format(
            count["closed_dispositions"], count["due_roster_rows"],
            ", ".join(row["disposition"].capitalize() for row in audit["data"]["vintages"]))
    expect(found == case["outcome"], name, found)
    return found


def commands():
    exits = {line.split("\t")[0]: int(line.split("\t")[1]) for line in (out / "steps").read_text().splitlines()}
    return {case["name"]: command_case(case, exits[case["name"]]) for case in given["cases"]}


def records():
    closed = tape("every-due-row-closed")
    derived = json.loads((out / "cases/provisioned-tape.answer").read_text())["found"]
    roster, *commitments, _manifest = re.findall("[0-9a-f]{64}", derived)
    streams = closed[1] / "commitments" / index

    register = ["register", "--opportunity", index, *closed, *trust]
    entry = data(*register, "--dist", streams / "distribution.bin", "--baseline", "seasonal_persistence_v1")
    expect((entry["roster_digest"], entry["frozen_commitment_digest"], entry["witness_id"],
            entry["witness_upper_bound_ns"], entry["registration_action"])
           == (roster, commitments[0], f"wit.{index}", given["proof"]["upper_bound"], "ImportedRegistration"), entry)
    run([*register, "--dist", streams / "baseline.bin"], 8, "FQUARRY-REF-308", "does not match committed")

    due = data("due", "--lane", "RL-AGG-03", *closed)
    expect((due["due_count"], due["roster_digest"]) == (2, roster), due)
    for opportunity, commitment in zip(rows, commitments, strict=True):
        row = data("show", "--opportunity", opportunity, *closed)
        expect(row["registration"]["commitment"] == commitment and row["roster_digest"] == roster, row)
        expect(row["witness_editable_by_agent"] is False and row["outcome_editable_by_agent"] is False, row)
    run(["show", "--opportunity", index], 8, "FQUARRY-REF-222", "without --tape-dir")

    release = ["resolve", *closed, *trust, "--snapshot-file", closed[1].parent / "release-1.json"]
    run([*release, "--lane", "RL-AGG-01"], 8, "FQUARRY-REF-222", "disagrees with snapshot lane")
    run([*release, "--snapshot", "0" * 64], 8, "FQUARRY-REF-222", "does not match archived artifact bytes")
    run(["score", "--lane", "RL-AGG-04", "--tape-dir", out / "no-such-tape"], 5, "FQUARRY-REF-235")

    # Two series are two cohorts, so their losses are never added up. Without the trust file the scores are still
    # shown, but as they were recorded at import.
    author = ["--author", given["commitment"]["author"]]
    prices = data("score", "--lane", "RL-AGG-03", *author, *closed)
    net = {cohort["scope"]["series"]: (cohort["scored_count"], cohort["net_mae_improvement_scaled"])
           for cohort in prices["score_cohorts"]}
    expect(net == {"WPU1321": (1, "150"), "WPU1321-N8": (0, None)}, net)
    expect((prices["scored_count"], prices["net_mae_improvement_scaled"], prices["dot_monitor"],
            prices["witness_verified"], prices["witness_assurance"])
           == (1, None, None, False, "RecordedAtImportNotReverified"), prices)

    # GATE-FCST-03. A scored row adds nothing to the effective count before its dependence is audited.
    bids = data("score", "--lane", "RL-AGG-04", *author, *closed, *trust)
    counted = [bids[key] for key in ("witness_verified", "raw_scored_items", "audited_effective_items")]
    expect(counted == [True, 1, None], bids)
    monitor = {"gate_id": "GATE-FCST-03", "lane": "RL-AGG-04", "target_effective_items": 341,
               "min_monthly_items_required": 47, "first_panel_cutoff_j1": 80, "first_panel_cutoff_j2": 76,
               "audited_effective_items": 0, "skill_claim_status": "Pending", "kill_rule": "KILL-FCST-1"}
    expect({key: bids["dot_monitor"][key] for key in monitor} == monitor, bids["dot_monitor"])
    return {"net_improvement": net, "monitor": monitor}


def remedies():
    closed, late, revised = map(tape, ("every-due-row-closed", "n1-late-intake", "n6-wrong-revision"))
    refusals = {
        "FQUARRY-REF-221": (6, "show", ["register", "--opportunity", index, "--baseline", "another", *closed, *trust]),
        "FQUARRY-REF-222": (8, "audit", ["resolve", *revised, *trust, "--snapshot-file",
                                         revised[1].parent / "release-1.json"]),
        "FQUARRY-REF-223": (4, "lanes", ["score", "--lane", "RL-AGG-04", "--require-promoted", *closed, *trust]),
        "FQUARRY-REF-308": (8, "due", ["register", "--opportunity", index, *late, *trust]),
    }
    ran = {}
    for code, (exit_code, verb, words) in refusals.items():
        name, group, *remedy = run(words, exit_code, code)["next_actions"][0]["argv"]
        expect((name, group, remedy[0]) == ("fquarry", "forecast", verb), code, remedy)
        run(remedy)
        ran[code] = {"exit": exit_code, "remedy": f"forecast {verb}", "remedy_exit": 0}
    return ran


print(json.dumps({"original": original, "commands": commands, "records": records, "remedies": remedies}[step]()))
PY
