#!/usr/bin/env python3
"""Apply reviewer diffs from a review file to a plan part, merging table rows cell by cell.

Usage: python3 -I planning/tools/merge_review_diff.py <review.md> <part.md> <CHANGE-ID>[,<CHANGE-ID>...] [--dry]

Reviewers write each diff against the file as they saw it, so two diffs on the same table can overlap. This tool
applies them in the order given without reverting each other: a removed/added row pair is matched in the current
file by its key (stage rows: milestone, gate, scope; WP/BD rows: the id) and only the changed cells are written;
an inserted row goes after its anchor row (located by key); non-table blocks are replaced only on an exact match.
Hunks under a `+++ b/<path>` header that names a different file than <part.md> are skipped.
Prints every action and every miss. Exit codes: 0 all applied; 3 at least one miss (file still written unless --dry).
"""
import pathlib
import re
import sys

review = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
part_path = pathlib.Path(sys.argv[2])
changes = sys.argv[3].split(",")
DRY = "--dry" in sys.argv
lines = part_path.read_text(encoding="utf-8").split("\n")
misses = []


def cells(row):
    return [c.strip() for c in row.strip().strip("|").split("|")]


def is_row(s):
    return s.startswith("| ") and s.rstrip().endswith("|")


def key(row):
    c = cells(row)
    if re.match(r"M[0-4]", c[0]) and len(c) >= 3:
        return ("stage", c[0], c[1], c[2])
    return ("id", c[0])


def find_row(k):
    hits = [i for i, ln in enumerate(lines) if is_row(ln) and key(ln) == k]
    return hits[0] if len(hits) == 1 else (None if not hits else -len(hits))


def hunks_for(cid):
    m = re.search(rf"^### {re.escape(cid)}\b.*?$(.*?)(?=^### |\Z)", review, re.M | re.S)
    if not m:
        misses.append(f"{cid}: section not found")
        return []
    out = []
    for blk in re.findall(r"^(?:```|~~~)diff\n(.*?)^(?:```|~~~)", m.group(1), re.M | re.S):
        cur, target = None, None
        for ln in blk.split("\n"):
            if ln.startswith("+++ "):
                target = ln[4:].strip().split("/")[-1]
                cur = None
            elif ln.startswith("@@"):
                if target is not None and target != part_path.name:
                    cur = None
                    continue
                cur = []
                out.append(cur)
            elif cur is not None and ln[:1] in (" ", "-", "+") and not ln.startswith(("---", "+++")):
                cur.append(ln)
            elif cur is not None and ln == "":
                cur.append(" ")
    return out


def apply_hunk(h, cid):
    global lines
    i, anchor = 0, None
    while i < len(h):
        tag, body = h[i][0], h[i][1:]
        if tag == " ":
            anchor = body if body.strip() else anchor
            i += 1
            continue
        minus, plus = [], []
        while i < len(h) and h[i][0] == "-":
            minus.append(h[i][1:])
            i += 1
        while i < len(h) and h[i][0] == "+":
            plus.append(h[i][1:])
            i += 1
        if minus and len(minus) == len(plus) and all(is_row(x) for x in minus + plus) \
                and all(key(a) == key(b) for a, b in zip(minus, plus)):
            for a, b in zip(minus, plus):
                j = find_row(key(a))
                if j is None or j < 0:
                    misses.append(f"{cid}: row {key(a)} not uniquely found ({j})")
                    continue
                ca, cb, cur = cells(a), cells(b), cells(lines[j])
                if len(ca) != len(cb) or len(cur) != len(ca):
                    misses.append(f"{cid}: cell count differs for {key(a)}")
                    continue
                for n in range(len(ca)):
                    if ca[n] != cb[n]:
                        if cur[n] != ca[n]:
                            print(f"  note {cid}: {key(a)[1:3]} cell {n} was {cur[n]!r}, reviewer saw {ca[n]!r}")
                        cur[n] = cb[n]
                lines[j] = "| " + " | ".join(cur) + " |"
                print(f"  merged {cid}: {key(a)[1:4] if key(a)[0]=='stage' else key(a)[1]}")
            anchor = plus[-1]
            continue
        if not minus and plus and anchor is not None:
            j = find_row(key(anchor)) if is_row(anchor) else None
            if j is None and not is_row(anchor):
                idx = [k for k, ln in enumerate(lines) if ln == anchor]
                j = idx[0] if len(idx) == 1 else None
            if j is None or j < 0:
                misses.append(f"{cid}: anchor not found for insert {plus[0][:50]!r}")
                continue
            for p in plus:
                if is_row(p) and find_row(key(p)) not in (None,):
                    misses.append(f"{cid}: insert would duplicate {key(p)}")
                    break
            else:
                lines[j + 1:j + 1] = plus
                print(f"  inserted {cid}: {len(plus)} line(s) after {anchor[:50]!r}")
                anchor = plus[-1]
            continue
        # block replacement on exact match
        text = "\n".join(lines)
        old, new = "\n".join(minus), "\n".join(plus)
        if minus and text.count(old) == 1:
            lines = text.replace(old, new).split("\n")
            print(f"  replaced {cid}: block of {len(minus)} line(s)")
            anchor = plus[-1] if plus else anchor
        else:
            misses.append(f"{cid}: block not found exactly once ({text.count(old) if minus else 'no minus'}): "
                          f"{(minus or plus)[0][:60]!r}")


for cid in changes:
    for h in hunks_for(cid):
        apply_hunk(h, cid)
if not DRY:
    part_path.write_text("\n".join(lines), encoding="utf-8")
print("misses:", len(misses))
for m in misses:
    print("  MISS", m)
sys.exit(3 if misses else 0)
