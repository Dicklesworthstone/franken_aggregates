#!/usr/bin/env bash
# BD-019.01, GATE-LIC-01 M0: the suite's licence and the owner's dispositions (§38.4, §38.5, App. F.1, INV-LIC-1).
#
#   bd-019.01.sh prepare DIR   with a network: fetch the licence files of the pinned commits into DIR
#   bd-019.01.sh               run the battery; BATTERY_ARCHIVES is a DIR that `prepare` filled
#
# tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the OS users.
# The cases are in crates/xtask/examples/lic_case.rs, the workflows in gate-lic-01/cases.toml, and the answers in
# gate-lic-01/stage.json. The gate's own steps ask the commands that people use:
#   resolve        `xtask check-rider resolve` accepts the licence files of all targets, and refuses an altered one
#   rider-status   `fquarry policy rider-status` names their digests and says of each workflow what its case says
#   remedies       the next action of a refusal with FQUARRY-REF-269 runs and ends with 0
#
# The gate cannot pass before the owner has signed the rows with `xtask check-rider sign` (INV-LIC-1). No agent does
# that. Until then the run ends at the first `admit-` case, and the cases before it are the ones that need no signature.
#
# Needs xtask, fquarry, fquarry-verify and the xtask example lic_case. Exit codes are battery.sh's; 5 if a file cannot
# be fetched.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
CASES=crates/fquarry-verify/fixtures/known_answers/gate-lic-01/cases.toml

# pack REPOSITORY COMMIT GIT_DIR PACK: that commit, its top folder, LICENSE and Cargo.toml, and nothing else. Git names
# an object by the digest of its bytes, so these prove what the two files are at that commit.
pack() {
  git init -q --bare "$3"
  git -C "$3" remote add origin "https://github.com/Dicklesworthstone/$1.git"
  git -C "$3" config remote.origin.promisor true
  git -C "$3" fetch -q --depth 1 --no-tags --filter=tree:0 origin "$2"
  git -C "$3" rev-parse "$2" "$2^{tree}" "$2:LICENSE" "$2:Cargo.toml" >"$3.list"
  git -C "$3" pack-objects -q --stdout <"$3.list" >"$4"
}

prepare() {
  local dir="$1" repository commit job jobs=()
  export GIT_TERMINAL_PROMPT=0 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
  mkdir "$dir" "$dir/packs" "$dir.work" || exit 5
  python3 -I - "$CASES" >"$dir.work/commits" <<'PY'
import sys, tomllib
for name, commit in tomllib.load(open(sys.argv[1], "rb"))["commits"].items():
    print(name.split()[0], commit["id"])
PY
  while read -r repository commit; do
    pack "$repository" "$commit" "$dir.work/$repository-$commit.git" "$dir/packs/$repository-${commit:0:8}.pack" &
    jobs+=("$!")
  done <"$dir.work/commits"
  for job in "${jobs[@]}"; do wait "$job" || { echo "bd-019.01: a commit could not be fetched" >&2; exit 5; }; done
  python3 -I tests/e2e/lib/b3sum.py "$dir"/packs/*.pack >"$dir.work/digests"
  python3 -I - "$dir" "$dir.work/digests" "$dir"/packs/*.pack <<'PY'
import json, pathlib, sys
folder, digests, *packs = map(pathlib.Path, sys.argv[1:])
listed = {f"packs/{pack.name}": {"digest": digest}
          for pack, digest in zip(packs, digests.read_text().split(), strict=True)}
(folder / "inputs.json").write_text(json.dumps({"archives": listed}, indent=1) + "\n")
print(f"bd-019.01: {folder} holds the licence files of {len(packs)} commits")
PY
}

case "${1:-}" in
  prepare) prepare "$2"; exit ;;
  "")
    [[ -f "${BATTERY_ARCHIVES:-}/inputs.json" ]] ||
      { echo "bd-019.01: BATTERY_ARCHIVES is no folder that \`prepare\` filled" >&2; exit 5; }
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.01-$(date -u +%Y%m%dT%H%M%SZ)}"
    export BATTERY_CASE_DETAILS="workflow=/report/workflow license_sha256=/report/license_sha256
      receipt_digest=/report/receipt_digest"
    # One more altered bundle: what a disposition answers that was widened after its signature, for the signed one.
    export BATTERY_ALTERED="neg-row-widened-after-signing=admit-m0.main_build"
    exec bash tests/e2e/lib/battery.sh run gate-lic-01 lic_case resolve,rider-status,remedies bash tests/e2e/bd-019.01.sh
    ;;
esac

exec python3 -I - "$1" "$BATTERY_BIN_DIR" "$OUT" "$TREE" "$BATTERY_ARCHIVES" <<'PY'
import json, shlex, shutil, subprocess, sys
from pathlib import Path

step, programs, out, tree, archives = sys.argv[1], *map(Path, sys.argv[2:])
answers = {path.stem: json.loads(path.read_text()) for path in (out / "cases").glob("*.answer")}


def expect(holds, *found):
    if not holds:
        sys.exit(f"{step}: {found}")


def run(program, *words):
    """The exit code and the JSON of a command. It gets no environment."""
    done = subprocess.run([programs / program, *words], capture_output=True, text=True, env={})
    return done.returncode, json.loads(done.stdout)


def licences():
    return {case.removeprefix("licence-"): said["found"].split(" by LICENSE ")[1].split(",")[0]
            for case, said in answers.items() if case.startswith("licence-")}


def resolve():
    sources, altered = out / "sources", out / "altered"
    subprocess.run([programs / "examples/lic_case", "sources", tree, archives, sources], check=True)
    command = ["check-rider", "resolve", "--registry", tree / "registries/rider_dispositions.toml",
               "--license-file", tree / "LICENSE", "--stack-lock", tree / "franken-stack.lock", "--target-sources-dir"]
    exit_code, report = run("xtask", *command, sources)
    resolved = {each["target_key"]: each["license_sha256"] for each in report["target_resolutions"]}
    expect(exit_code == 0 and report["stack_lock_cross_checked"] and resolved == licences(), exit_code, report)
    for each in report["target_resolutions"]:
        expect(Path(each["resolved_license_path"]) == sources / each["target_key"] / "LICENSE", each)
    shutil.copytree(sources, altered)
    licence = altered / "frankensim_data/LICENSE"
    licence.write_bytes(licence.read_bytes().replace(b"MIT", b"BSD", 1))
    exit_code, refused = run("xtask", *command, altered)
    expect((exit_code, refused["refusal_code"], refused["reason"])
           == (7, "FQUARRY-REF-269", "dependency_manifest_mismatch"), refused)
    return {"targets": len(resolved), "license_sha256": resolved}


def rider_status():
    exit_code, envelope = run("fquarry", "policy", "rider-status", "--show-open", "OPEN-LIC-1", "--json")
    data = envelope["data"]
    pinned = {each["target_key"]: each["license_sha256"] for each in data["pinned_targets"]}
    expect(exit_code == 0 and pinned == licences(), exit_code, pinned)
    expect(data["open_lic_1"]["fail_closed_refusal"] == "FQUARRY-REF-269", data["open_lic_1"])
    owner = json.loads((tree / "registries/rider_trust.json").read_text())["key_id"]
    admitted = {row["workflow"]: row["resolved_dependency_manifest"] for row in data["workflows"]
                if (row["admitted"], row["signature_status"], row["signature_key_id"]) == (True, "signed", owner)}
    by_case = {case.removeprefix("admit-") for case, said in answers.items()
               if case.startswith("admit-m0.") and said["exit_code"] == 0}
    expect(admitted.keys() == by_case and len(by_case) == len(data["workflows"]), data["workflows"])
    return {"admitted": admitted, "license_sha256": pinned}


def remedies():
    exit_code, unknown = run("fquarry", "policy", "rider-status", "--workflow", "m0.release_build", "--json")
    expect((exit_code, unknown["refusal"]["code"]) == (7, "FQUARRY-REF-269"), unknown)
    exit_code, late = run("xtask", "check-rider", "admit", "--registry", tree / "registries/rider_dispositions.toml",
                          "--trust-root", tree / "registries/rider_trust.json", "--workflow", "m0.main_build",
                          "--utc", "1827446400")
    expect((exit_code, late["refusal_code"]) == (7, "FQUARRY-REF-269"), late)
    ran = []
    for name, *remedy in (unknown["next_actions"][0]["argv"], shlex.split(late["next_action"])):
        done, shown = run("fquarry", *remedy, *["--json"][:"--json" not in remedy])
        expect(name == "fquarry" and done == 0 and not shown.get("refusal"), remedy, shown)
        ran.append(" ".join(remedy))
    return {"ran": ran}


print(json.dumps({"resolve": resolve, "rider-status": rider_status, "remedies": remedies}[step](), sort_keys=True))
PY
