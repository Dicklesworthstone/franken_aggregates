#!/usr/bin/env bash
# BD-019, GATE-DATA-01 M0 as one suite: every control of the rows of Appendix F.4 that name this gate, from one build
# (§38.9). gate-data-01-suite/controls.toml gives each row its controls, which are cases of BD-019.02 and BD-019.03;
# the program crates/xtask/examples/data_01_suite_case.rs runs both and counts them by guard in the last case,
# `by-guard`. tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the
# OS users.
#
#   BD019_RUNS      the output folders of bd-018.sh, bd-019.01.sh, bd-019.02.sh and bd-019.03.sh at the same commit,
#                   with spaces between. The suite uses the programs, the made-up files and the captured corpus that the
#                   last one left beside its folder.
#   MIRROR_READER   the OS user of the run of bd-019.03.sh, which alone can read the staged captures
#
# The gate's own steps:
#   inputs           each of the four runs has a receipt, and all of them have this run's source tree
#   license-check    `data license-check --corpus mvc-0 --check-joint-diff` gives each source of the compiled corpus the
#                    tier that its manifest has, and nothing of the corpus is about to be released
#   corpus-grants    the command of the case `corpus-audit`, now beside the staged grants of the captured corpus: its
#                    grants, its predicate set and its lineage proof are the manifest's; one changed grant ends with 7
#   rider-status-main, rider-status-ingest    the owner has signed for the two builds whose programs made the evidence
#   verify-lic-01, verify-data-02, verify-data-03    the verifier's answer to the bundles of those runs, once more: the
#                    same receipts. The licence run also has a bundle with a disposition that was changed after its
#                    signature, which ends with 8.
# `verify` is the verdict on the suite itself. Of its altered bundles, `omit` lacks a planted negative and `synthetic`
# has the audit of a corpus with `synthetic: true` in the place of the right one.
#
# Needs xtask, fquarry, fquarry-verify and the xtask example data_01_suite_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

if [[ $# == 0 ]]; then
  READERS=""
  for run in ${BD019_RUNS:-}; do
    if [[ -d "$run.captured" ]]; then READERS="$(realpath "$run")"; fi
  done
  [[ -n "$READERS" ]] || { echo "BD019_RUNS: no run of bd-019.03.sh among them" >&2; exit 5; }
  export READERS BATTERY_PINS="$READERS.pins" BATTERY_ARCHIVES="$READERS.files"
  export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019-$(date -u +%Y%m%dT%H%M%SZ)}" BATTERY_CASE_DETAILS="found=/found"
  export BATTERY_STEP_DETAILS="gate_id roster_digest receipt_id found"
  export BATTERY_OMIT="neg-openstreetmap-quarries" BATTERY_ALTERED="synthetic=corpus-audit"
  BATTERY_DETAILS="$(python3 -I -c 'import json, sys
stage = json.load(open(sys.argv[1]))["registration"]
roster = stage["operating_characteristic"]["Deterministic"]["expected_roster"]
print(json.dumps({"gate_id": stage["gate"], "roster_digest": roster})[1:-1])' \
    crates/fquarry-verify/fixtures/known_answers/gate-data-01-suite/stage.json)"
  export BATTERY_DETAILS BATTERY_CASE_KNOWN="$BATTERY_DETAILS"
  steps="inputs,license-check,corpus-grants,rider-status-main,rider-status-ingest"
  steps+=",verify-lic-01,verify-data-02,verify-data-03"
  exec bash tests/e2e/lib/battery.sh run gate-data-01-suite data_01_suite_case "$steps" bash tests/e2e/bd-019.sh
fi

exec python3 -I - "$1" "$BATTERY_BIN_DIR" "$TREE" "$MANIFEST" "$READERS" <<'PY'
import json, os, subprocess, sys
from pathlib import Path

step, programs, tree, manifest, readers = sys.argv[1], *map(Path, sys.argv[2:])
corpus = json.loads(Path(f"{readers}.files/captured.json").read_text())


def expect(holds, *found):
    if not holds:
        sys.exit(f"{step}: {found}")


def run(program, *words, user=None, **env):
    """The exit code and the JSON of a command. Its environment holds nothing else."""
    given = ["env", "-i", *(f"{name}={value}" for name, value in env.items()), programs / program, *words]
    done = subprocess.run([*(["sudo", "-n", "-u", user, "--"] if user else []), *given], capture_output=True, text=True)
    return done.returncode, json.loads(done.stdout)


def runs():
    """The bundle of each run by its gate, with the run's folder and the receipt that its script recorded."""
    found = {}
    for folder in map(Path, os.environ["BD019_RUNS"].split()):
        bundle = json.loads((folder / "producer/bundle.json").read_text())
        recorded = folder / "verify.out"
        expect(recorded.is_file(), folder, "it ended before the verifier saw its bundle")
        verdict = json.loads(recorded.read_text())["data"]["verdict"]
        expect(bundle["gate"] not in found and "Pass" in verdict, folder, verdict)
        found[bundle["gate"]] = folder, bundle, verdict["Pass"]["independent_rerun"]
    return found


def inputs():
    given, here = runs(), json.loads(manifest.read_text())["source_tree"]
    expect(given.keys() == {"GATE-LIC-01", "GATE-DATA-01", "GATE-DATA-02", "GATE-DATA-03"}, list(given))
    for gate, (_, bundle, _) in given.items():
        expect(bundle["clean_build_manifest"]["source_tree"] == here, gate, "it ran on another source tree")
    return {"found": {gate: receipt for gate, (_, _, receipt) in given.items()}}


def license_check():
    exit_code, envelope = run("fquarry", "data", "license-check", "--corpus", "mvc-0", "--check-joint-diff", "--json")
    data = envelope["data"]
    expect((exit_code, data["joint_differencing_status"]) == (0, "NoCellsSupplied"), envelope)
    tiers = {row["source_id"]: row["licence_tier"]["tier"][:2] for row in data["provenance"]}  # T1PublicDomain: T1
    compiled = {row["source_id"]: row["licence_tier"] for row in corpus["sources"]}
    expect(compiled.items() <= tiers.items() and "T4" not in tiers.values(), compiled, tiers)
    return {"found": {"ceiling": data["licence_ceiling"], "tiers": compiled}}


def corpus_grants():
    reader, stage = os.environ.get("MIRROR_READER"), f"{readers}.captured/first/stage"

    def audit(stage):
        return run("fquarry", "corpus", "audit", "--manifest", f"{readers}.files/captured.json",
                   "--require-noncircular", "--check-absences", "--json", user=reader, FQUARRY_CORPUS_STAGE_DIR=stage)

    exit_code, envelope = audit(stage)
    data = envelope["data"] or {}
    expect((exit_code, data.get("grants_checked"), data.get("synthetic")) == (0, True, False), envelope)
    same = {name: corpus[name] for name in ("grants_digest", "predicate_set_digest", "lineage_proof")}
    expect(same.items() <= data.items(), same, data)

    # The staged grants name sources and digests and hold nothing of the captures. One of them for another recipient:
    as_reader = ["sudo", "-n", "-u", reader, "--"] if reader else []
    inputs = json.loads(subprocess.check_output([*as_reader, "cat", f"{stage}/corpus_inputs.json"]))
    grants = json.loads(subprocess.check_output([*as_reader, "cat", f"{stage}/{inputs['grants_file']}"]))
    changed = Path(os.environ["OUT"]) / step
    changed.mkdir()
    (changed / "corpus_inputs.json").write_text(json.dumps(inputs))
    grants[0]["recipient"] = "another-recipient"
    (changed / inputs["grants_file"]).write_text(json.dumps(grants))
    exit_code, envelope = audit(changed)
    refusal = envelope["refusal"] or {}
    expect((exit_code, refusal.get("code"), refusal.get("reason"))
           == (7, "FQUARRY-REF-253", "grants_digest_mismatch"), envelope)
    return {"found": same | {"grants": len(grants)}}


def rider_status(closure):
    workflow = {"main": "m0.main_build", "ingest": "m0.ingest_closure"}[closure]
    exit_code, envelope = run("fquarry", "policy", "rider-status", "--workflow", workflow, "--json")
    [row] = envelope["data"]["workflows"]
    owner = json.loads((tree / "registries/rider_trust.json").read_text())
    expect(owner is not None, "the owner has signed no disposition yet", row)
    said = row["workflow"], row["admitted"], row["signature_status"], row["signature_key_id"]
    expect(exit_code == 0 and said == (workflow, True, "signed", owner["key_id"]), row)
    return {"found": {workflow: row["resolved_dependency_manifest"]}}


def verify(gate):
    folder, _, receipt = runs()[gate]

    def judge(bundle):
        return run("fquarry-verify", "bundle", "--trust", folder / "verifier/trust.json", "--source-tree", tree,
                   "--json", folder / f"producer/{bundle}.json", user=os.environ.get("BATTERY_VERIFIER"))

    exit_code, envelope = judge("bundle")
    verdict = envelope["data"]["verdict"]
    expect(exit_code == 0 and verdict["Pass"]["independent_rerun"] == receipt, verdict)
    if gate == "GATE-LIC-01":
        change = "neg-row-widened-after-signing"
        exit_code, envelope = judge(f"{change}-bundle")
        expect(exit_code == 8 and "Pass" not in envelope["data"]["verdict"], change, envelope)
    roster = verdict["Pass"]["oc"]["Deterministic"]["expected_roster"]
    return {"gate_id": gate, "roster_digest": roster, "receipt_id": receipt}


steps = {"inputs": inputs, "license-check": license_check, "corpus-grants": corpus_grants,
         "rider-status-main": lambda: rider_status("main"), "rider-status-ingest": lambda: rider_status("ingest"),
         "verify-lic-01": lambda: verify("GATE-LIC-01"), "verify-data-02": lambda: verify("GATE-DATA-02"),
         "verify-data-03": lambda: verify("GATE-DATA-03")}
suite = json.loads(f"{{{os.environ['BATTERY_DETAILS']}}}")  # the gate and the digest of its roster
print(json.dumps(suite | {"receipt_id": None, "found": None} | steps[step](), sort_keys=True))
PY
