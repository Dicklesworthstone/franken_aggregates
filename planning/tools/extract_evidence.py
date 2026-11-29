#!/usr/bin/env python3
"""Extract the 'Evidence rows' tables from planning/research/R*.md into one TSV.

Usage: python3 -I extract_evidence.py <research_dir> <out.tsv>
Columns: src, tmp_id, statement, anchor, label.
Refuses to overwrite an existing output file.
"""
import csv
import pathlib
import re
import sys
from collections import Counter

rdir = pathlib.Path(sys.argv[1])
out = pathlib.Path(sys.argv[2])
if out.exists():
    sys.exit(f"refusing to overwrite {out}")
rows = []
for f in sorted(rdir.glob('R*.md')):
    lines = f.read_text(encoding='utf-8').splitlines()
    start = None
    for i, line in enumerate(lines):
        if re.match(r'^#{1,3}\s*\d*\.?\s*Evidence rows', line, re.I):
            start = i
    if start is None:
        print('NO EVIDENCE SECTION', f.name, file=sys.stderr)
        continue
    hdr_seen = False
    for line in lines[start + 1:]:
        if line.startswith('#'):
            break
        if not line.startswith('|'):
            continue
        cells = [c.strip() for c in re.split(r'(?<!\\)\|', line.strip())[1:-1]]
        if not hdr_seen:
            if cells and cells[0].lower().startswith('tmp'):
                hdr_seen = True
            continue
        if set(''.join(cells)) <= set('-: '):
            continue
        if len(cells) < 4:
            print('SHORT', f.name, line[:80], file=sys.stderr)
            continue
        if len(cells) > 4:  # unescaped pipes inside the statement
            cells = [cells[0], ' | '.join(cells[1:-2]), cells[-2], cells[-1]]
        rows.append([f.name.split('_')[0]] + cells)
with open(out, 'x', newline='', encoding='utf-8') as fh:
    w = csv.writer(fh, delimiter='\t', quoting=csv.QUOTE_MINIMAL)
    w.writerow(['src', 'tmp_id', 'statement', 'anchor', 'label'])
    w.writerows(rows)
print(len(rows), dict(Counter(r[0] for r in rows)))
print(Counter(re.sub(r'[\s(].*', '', r[4]).strip('*') for r in rows).most_common(20))
