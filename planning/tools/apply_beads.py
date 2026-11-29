#!/usr/bin/env python3
"""Create beads from plan_to_beads.py output with `br`, then add dependency edges.

Usage: python3 -I planning/tools/apply_beads.py <build dir> <workspace dir> [--init --prefix fq]

<workspace dir> is where `.beads/` lives (br runs with that cwd). The BD-nnn -> br id map is kept in
<build dir>/idmap.json so a rerun skips beads and edges already created. Exit codes: 0 ok; 2 usage; 4 br failure.
"""
import json
import os
import pathlib
import subprocess
import sys

args = sys.argv[1:]
if len(args) < 2:
    print(__doc__, file=sys.stderr)
    sys.exit(2)
BUILD, WS = pathlib.Path(args[0]).resolve(), pathlib.Path(args[1]).resolve()
INIT = "--init" in args
PREFIX = args[args.index("--prefix") + 1] if "--prefix" in args else "fq"
manifest = json.loads((BUILD / "manifest.json").read_text(encoding="utf-8"))
idmap_path = BUILD / "idmap.json"
state = json.loads(idmap_path.read_text(encoding="utf-8")) if idmap_path.exists() else {"ids": {}, "edges": []}


def br(*a):
    r = subprocess.run(["br", "--lock-timeout", "60000", *a], cwd=WS, capture_output=True, text=True,
                       env={**os.environ, "RUST_LOG": "error"})
    if r.returncode != 0:
        print(f"br {' '.join(a[:3])} … failed ({r.returncode}): {r.stderr.strip()[:400]}", file=sys.stderr)
        save()
        sys.exit(4)
    return r.stdout


def save():
    idmap_path.write_text(json.dumps(state, indent=1), encoding="utf-8")


if INIT and not (WS / ".beads").exists():
    br("init", "--prefix", PREFIX)

for m in manifest:
    if m["id"] in state["ids"]:
        continue
    extra = []
    if m.get("acceptance"):
        extra += ["--acceptance-criteria", (BUILD / m["acceptance"]).read_text(encoding="utf-8").rstrip("\n")]
    if m.get("prereq"):
        extra += ["--prerequisites", f"- [ ] {m['prereq']}"]
    if m.get("status", "open") != "open":
        extra += ["-s", m["status"]]
    out = br("create", "--title", m["title"], "-t", m["type"], "-p", str(m["priority"]),
             "-l", ",".join(m["labels"]), "--external-ref", m["id"],
             "--description-file", str(BUILD / m["body"]), *extra, "--json")
    obj = json.loads(out)
    if isinstance(obj, list):
        obj = obj[0]
    state["ids"][m["id"]] = obj.get("id") or obj.get("issue", {}).get("id")
    save()

done = {tuple(e) for e in state["edges"]}
for m in manifest:
    for d in m["deps"]:
        e = (m["id"], d)
        if e in done:
            continue
        br("dep", "add", state["ids"][m["id"]], state["ids"][d], "--json")
        state["edges"].append(list(e))
        done.add(e)
        save()
print(f"beads={len(state['ids'])} edges={len(state['edges'])} workspace={WS}")
