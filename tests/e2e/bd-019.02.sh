#!/usr/bin/env bash
# BD-019.02, GATE-DATA-01 M0, licences and confidentiality: which exports are cleared, and which are refused for which
# reason (§38.4, §38.6, §38.7, §21). tests/e2e/lib/battery.sh runs it and describes the variables that choose the
# programs, the commit and the OS users.
#
# The cases are in crates/xtask/examples/data_01_case.rs, their requests in gate-data-01/cases.toml, and their answers
# in gate-data-01/stage.json. They call the two guards. The gate's own steps then ask the program that people use:
#   documents   the request of every case as a file
#   commands    `fquarry data license-check` and `data export` come to the answer of every case that is one request;
#               the step also counts the controls of each row of Appendix F.4
#   routes      `data notice --write-notices`, `data license-check --check-joint-diff` and `data export` on named
#               corpora with a staging folder: an export needs its notice, its grants and a clean joint check
#   remedies    the next action that each refusal names runs and ends with 0; `market fence-audit` does not exist at M0
#   raw-read    the agent's OS user cannot read the restricted documents that the mirror holds
#
# raw-read needs the mirror host:
#   MIRROR_DIR      the mirror's folder, with receipts/ and cas/
#   MIRROR_READER   an OS user that may read it, for a caller that may `sudo -u` to it
# The agent is BATTERY_PRODUCER, or the caller without one. The documents are hashed there and never printed.
#
# Needs xtask, fquarry, fquarry-verify and the xtask example data_01_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

case "${1:-}" in
  "")
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.02-$(date -u +%Y%m%dT%H%M%SZ)}"
    export BATTERY_CASE_DETAILS="guard=/report/guard predicate_set_digest=/report/predicate_set_digest
      notice_digest=/report/notice_digest"
    exec bash tests/e2e/lib/battery.sh run gate-data-01 data_01_case documents,commands,routes,remedies,raw-read \
      bash tests/e2e/bd-019.02.sh
    ;;
  documents) exec "$BATTERY_BIN_DIR/examples/data_01_case" documents "$TREE" "$OUT/documents" ;;
esac

exec python3 -I - "$1" "$BATTERY_BIN_DIR/fquarry" "$OUT" <<'PY'
import json, os, re, subprocess, sys, tomllib
from collections import Counter
from pathlib import Path

step, program, out = sys.argv[1], sys.argv[2], Path(sys.argv[3])
documents = {path.stem: path for path in sorted((out / "documents").glob("*.json"))}


def expect(holds, *found):
    if not holds:
        sys.exit(f"{step}: {found}")


def run(*words, **env):
    """The exit code and the envelope of a command. Its environment holds nothing else."""
    argv = [program, *map(str, words), "--json"]
    done = subprocess.run(argv, capture_output=True, text=True, env={key: str(value) for key, value in env.items()})
    return done.returncode, json.loads(done.stdout)


def answer(case):
    said = json.loads((out / f"cases/{case}.answer").read_text())
    return said["exit_code"], said["refusal_code"], said["found"]


def words(end):
    """A command's end in the terms of an answer."""
    exit_code, envelope = end
    refusal, data = envelope.get("refusal"), envelope.get("data")
    if not refusal:
        notice = f", notice {data['notice_digest']}" if data["notice_digest"] else ""
        return exit_code, None, f"cleared, predicates {data['predicate_set_digest']}{notice}"
    reason, why = refusal["reason"], refusal["why"]
    names = (f"use {refusal['hint']}" if reason.startswith("t4_banned_")
             else why.split("`")[-2] if reason.endswith("differencing_recovery")
             else re.search(r"row \d+, column \d+", why)[0] if reason == "withheld_cell_exposed" else "")
    return exit_code, refusal["code"], f"{refusal['scope']}: {reason}" + f", {names}" * bool(names)


def commands():
    for case, path in documents.items():
        raw = json.loads(path.read_text())["export_mode"] == "raw_or_expressive"
        for argv in (["license-check", "--export-path", path],
                     ["export", "--corpus", path, "--mode", "raw" if raw else "derived-claims-only"]):
            end = run("data", *argv)
            expect(words(end) == answer(case) and end[1]["synthetic"] is True, case, argv[0], end)

    rows = {"251": "banned", "253": "notice and grant", "264": "restricted", "252": "confidentiality",
            "701": "competition wall", "462": "deal room", "460": "twin calibration"}
    cleared = {"federal-records-as-they-are": "251", "places-with-every-notice": "253", "quotation-of-128-bytes": "264",
               "own-invoice-of-a-buyer-who-also-competes": "701", "valuation-in-the-deal-room": "462",
               "twin-in-its-own-compartment": "460"}
    counts = Counter()
    for line in (out / "steps").read_text().splitlines():
        case, _, code, *_ = line.split("\t")
        counts[(cleared.get(case, "252"), "cleared") if code == "-" else (code[-3:], "refused")] += 1
    controls = {row: {end: counts[code, end] for end in ("cleared", "refused")} for code, row in rows.items()}
    expect(all(min(row.values()) > 0 for row in controls.values()), controls)
    return {"documents": len(documents), "controls": controls}


def stage(folder, part, corpus, content):
    path = folder / part / f"{corpus}.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(content))


def routes():
    staging = out / "staging"
    env = {"FQUARRY_STAGING_DIR": staging, "FQUARRY_EXPORT_RECIPIENT": "public"}

    def notice(corpus):
        exit_code, envelope = run("data", "notice", "--corpus", corpus, "--write-notices", **env)
        data, folder = envelope["data"], staging / "notices" / corpus
        expect(exit_code == 0 and (folder / "NOTICE.txt").read_text() == data["notice_txt"], corpus, envelope)
        bundle = json.loads((folder / "notice_bundle.json").read_text())
        expect(bundle["bundle_digest"] == data["notice_digest"], corpus, "another bundle was written")
        return data

    places = notice("overture-places-t2")
    licences = {entry["record_licence_id"] for entry in places["entries"]}
    expect(licences == {"CDLA-Permissive-2.0", "Apache-2.0", "CC0-1.0"}, licences)
    expect(answer("places-with-every-notice")[2].endswith(f", notice {places['notice_digest']}"), places)

    def export(corpus, mode="derived-claims-only", **other):
        end = run("data", "export", "--corpus", corpus, "--mode", mode, **env | other)
        if not end[0]:
            data = end[1]["data"]
            expect(data["review_status"] == "PendingHumanReview" and data["external_release_cleared"] is False, data)
        return words(end)

    def refused(code, because):
        return 7, f"FQUARRY-REF-{code}", f"G-DATA-LIC: {because}"

    corpus = "ca-dmr-t2"
    ends = [export(corpus)]
    notice(corpus)
    ends.append(export(corpus))
    stage(staging, "grants", corpus, json.loads(documents["three-operations"].read_text())["grants"])
    ends += [export(corpus, FQUARRY_EXPORT_RECIPIENT="another-recipient"), export(corpus)]
    expect(ends == [refused(253, "missing_fmt_notice_1"), refused(253, "uncovered_source_grant"),
                    refused(253, "notice_recipient_changed"), answer("three-operations")], ends)
    for corpus in ("cgs-ms52-t3", "toarc-t3", "nj-ag-e791-t3"):
        expect(export(corpus, "raw") == refused(264, "t3_raw_export_forbidden"), corpus)

    # The joint check over what is staged as already released and about to be released.
    joint = {
        "ca-dmr-t2": ["three-operations", "neg-two-operations", "neg-two-of-the-three-are-known",
                      "neg-later-total-with-one-more", "neg-three-totals-that-overlap"],
        "cgs-ms52-t3": ["withheld-cells-that-stay-hidden", "neg-withheld-cell-that-can-be-worked-out",
                        "neg-withheld-cell-pinned-down-by-two-releases", "neg-three-way-table"],
        "toarc-t3": ["three-clients-of-whom-two-report", "neg-two-clients", "neg-one-client-reports"],
    }
    keys = ["prior_released_cells", "candidate_cells", "known_single_operations", "prior_released_tables",
            "candidate_tables", "toarc_cells"]
    for corpus, cases in joint.items():
        check = ["data", "license-check", "--corpus", corpus, "--check-joint-diff"]
        exit_code, envelope = run(*check, **env)
        expect((exit_code, envelope["data"]["joint_differencing_status"]) == (0, "NoCellsSupplied"), corpus, envelope)
        for case in cases:
            request = json.loads(documents[case].read_text())
            stage(staging, "disclosure_cells", corpus, {key: request[key] for key in keys})
            end, answered = run(*check, **env), answer(case)
            if answered[0]:
                expect(words(end) == answered, case, end)
            else:
                expect((end[0], end[1]["data"]["joint_differencing_status"]) == (0, "AuditedCellsPassed"), case, end)
            if corpus == "ca-dmr-t2":
                expect(export(corpus) == answered, case, "export")
    return {"exports": ends, "joint": {corpus: len(cases) for corpus, cases in joint.items()}}


def remedies():
    staging = out / "remedies"
    for case, corpus in (("neg-raw-map-sheet-52", "cgs-ms52-t3"), ("neg-quotation-of-129-bytes", "cgs-ms52-t3"),
                         ("neg-raw-toarc-statistics", "toarc-t3"), ("neg-raw-state-complaint", "nj-ag-e791-t3")):
        stage(staging, "grants", corpus, json.loads(documents[case].read_text())["grants"])
    verbs = {"251": "data license-check", "252": "data license-check", "253": "data notice", "264": "data export"}
    ran = Counter()
    for case, path in documents.items():
        exit_code, envelope = run("data", "license-check", "--export-path", path)
        if not exit_code:
            continue
        code = envelope["refusal"]["code"]
        name, *remedy = envelope["next_actions"][0]["argv"]
        verb = verbs.get(code[-3:], "robot-docs refusal")
        expect(name == "fquarry" and " ".join(remedy[:2]) == verb, case, remedy)
        expect(verb.startswith("data") or remedy[2:] == [code], case, remedy)
        expect("raw" not in remedy, case, remedy)
        done, shown = run(*remedy, FQUARRY_STAGING_DIR=staging, FQUARRY_EXPORT_RECIPIENT="public")
        expect(done == 0 and not shown.get("refusal"), case, remedy, shown)
        if code.endswith("251"):
            expect(answer(case)[2].endswith(f"use {shown['data']['clean_alternative']}"), case, shown)
        ran[f"{code}: {verb}"] += 1
    exit_code, envelope = run("market", "fence-audit")
    expect((exit_code, envelope["refusal"]["code"]) == (2, "FQUARRY-REF-492"), envelope)
    return {"ran": ran, "market fence-audit": exit_code}


def raw_read():
    if not {"MIRROR_DIR", "MIRROR_READER"} <= os.environ.keys():
        print("raw-read: MIRROR_DIR and MIRROR_READER name the mirror and a user that may read it", file=sys.stderr)
        sys.exit(5)
    mirror = os.environ["MIRROR_DIR"]
    agent = ["sudo", "-n", "-u", os.environ["BATTERY_PRODUCER"], "--"] if os.environ.get("BATTERY_PRODUCER") else []

    def read(*argv):
        argv = ["sudo", "-n", "-u", os.environ["MIRROR_READER"], "--", *argv]
        return subprocess.run(argv, capture_output=True, text=True, check=True).stdout

    rows = tomllib.loads(Path("registries/sources.toml").read_text())["sources"]
    restricted = [row["source_id"] for row in rows if row["licence"]["tier"] == "T3IsolatedOrFactsOnly"]
    denied = []
    for receipt in read("ls", f"{mirror}/receipts").split():
        source = receipt.removesuffix(".json")
        outcome = json.loads(read("cat", f"{mirror}/receipts/{receipt}"))["outcome"]
        if "Live" not in outcome or not any(f"{source}.".startswith(f"{each}.") for each in restricted):
            continue
        digest = outcome["Live"]["content_sha256"]
        path = f"{mirror}/cas/sha256/{digest[:2]}/{digest}"
        expect(read("sha256sum", path).split()[0] == digest, source, "the object is not the captured one")
        tried = subprocess.run([*agent, "cat", path], capture_output=True, text=True, env={"LC_ALL": "C"})
        closed = tried.returncode != 0 and not tried.stdout and "Permission denied" in tried.stderr
        expect(closed, source, "the agent could read it, or could not even try")
        denied.append(source)
    expect({"on.toarc", "ca.cgs"} & set(denied), "no restricted document was tried", denied)
    return {"readable_by_the_mirror_only": denied}


steps = {"commands": commands, "routes": routes, "remedies": remedies, "raw-read": raw_read}
print(json.dumps(steps[step](), sort_keys=True))
PY
