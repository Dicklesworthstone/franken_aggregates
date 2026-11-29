#!/usr/bin/env python3
"""Reflow only the prose paragraphs and bullets that have a line over the width (default 118).

Usage: python3 -I planning/tools/reflow.py <file.md> [--width 118] [--ragged N] [--check]
Tables, code fences, headings and HTML comments are left alone. --check reports and exits 3 if anything is long.
--ragged N also reflows a block whose non-final line is shorter than N columns (left by merged review diffs).
"""
import pathlib
import re
import sys
import textwrap

path = pathlib.Path(sys.argv[1])
W = int(sys.argv[sys.argv.index("--width") + 1]) if "--width" in sys.argv else 118
CHECK = "--check" in sys.argv
RAG = int(sys.argv[sys.argv.index("--ragged") + 1]) if "--ragged" in sys.argv else 0
lines = path.read_text(encoding="utf-8").split("\n")
out, i, fence, changed, longs = [], 0, False, 0, []


def is_block_start(ln):
    return re.match(r"^\s*(?:[-*]|\d+\.) ", ln) is not None


while i < len(lines):
    ln = lines[i]
    if ln.lstrip().startswith("```"):
        fence = not fence
        out.append(ln)
        i += 1
        continue
    if fence or not ln.strip() or ln.lstrip().startswith(("|", "#", "<!--", ">")):
        out.append(ln)
        i += 1
        continue
    # gather one paragraph or one bullet item (with its continuation lines)
    blk = [ln]
    i += 1
    while i < len(lines) and lines[i].strip() and not is_block_start(lines[i]) \
            and not lines[i].lstrip().startswith(("|", "#", "```", "<!--", ">")):
        blk.append(lines[i])
        i += 1
    split_span = any(x.count("`") % 2 for x in blk)
    # a short line before a line that opens with a code span is a deliberate break before a command
    ragged = RAG and any(len(x) < RAG and not blk[j + 1].lstrip().startswith("`") for j, x in enumerate(blk[:-1]))
    if max(len(x) for x in blk) <= W and not split_span and not ragged:
        out.extend(blk)
        continue
    longs.append(len(out) + 1)
    m = re.match(r"^(\s*(?:[-*]|\d+\.) )", blk[0])
    first = m.group(1) if m else re.match(r"^(\s*)", blk[0]).group(1)
    rest = " " * len(first) if m else first
    text = " ".join(x.strip() for x in blk)
    if m:
        text = text[len(first.strip()):].strip()
    NB = "\u2063"  # keep inline code spans unbroken: protect their spaces during wrapping
    text = re.sub(r"`[^`]*`", lambda m: m.group(0).replace(" ", NB), text)
    wrapped = textwrap.wrap(text, width=W, initial_indent=first, subsequent_indent=rest,
                            break_on_hyphens=False, break_long_words=False)
    out.extend(w.replace(NB, " ") for w in wrapped)
    changed += 1

if CHECK:
    print(f"{path.name}: {len(longs)} long block(s) at output lines {longs[:12]}")
    sys.exit(3 if longs else 0)
path.write_text("\n".join(out), encoding="utf-8")
print(f"{path.name}: reflowed {changed} block(s)")
