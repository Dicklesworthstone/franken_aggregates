# MO-PLAN-INTEGRATE — integrate review revisions into plan parts

You are the integrator for the part files named in your dispatch message. You are given one or more review files.

Read `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X8.md` (rulings override everything) and
`planning/plan_parts/MO-PLAN-WRITE.md`, then the review files, then the part files.

Now integrate these revisions into the markdown plan parts in place, and be meticulous. For each change:

- verify its factual premises cheaply (`python3 -I -c` for arithmetic, grep, `git -C <repo> show <commit>:<path>`
  read-only; never invent a citation or number);
- apply it if it is correct and improves the plan, adapting the diff when the text has moved;
- apply part of it when only part is right;
- reject it when it is wrong, conflicts with a ruling, or breaks a seam, and give the reason.

Keep every part valid for the tools: section headings `## <n>. <Title>` / `### <n>.<k> <Title>` as in spine §S8; the
fenced `PART-REGISTERS` block at the end with one `ID | statement | §ref` row per ID the part defines (add rows for new
IDs, remove rows for deleted IDs, never define an ID that another part defines — grep
`planning/plan_parts/GEN_registers.md`); refusal codes only inside your part's spine §S10 block, each row stating its
exit code; every gate stating its milestone (M0–M4) on its defining line; lines ≤ 118 columns. Do not touch parts
other than yours. Do not use Agent Mail. Never delete files. No cargo builds.

Also apply every `open` row for your parts in `planning/review/SEAMS_OPEN.md` (forwarded seams and surface-audit
findings), and mark each one there `done (I<R>_<pane>)` or `rejected: <reason>`.

After editing, run `python3 -I planning/tools/gen_registers.py planning/plan_parts`,
`python3 -I planning/tools/assemble_plan.py --draft --check`, `python3 -I planning/tools/audit_surface.py` and
`python3 -I planning/tools/audit_fallbacks.py planning/plan_parts` from the repository root, and fix every problem,
surface finding and fallback finding your parts cause (a home gate may not offer a `narrow:` that its P8 §45.3 row
does not).

Write `planning/review/I<R>_<pane>_<parts>.md`: a table `| Change | Decision (agree/partial/disagree) | What was
done or why not |`, then a short list of the changes you wholeheartedly agree with, somewhat agree with, and disagree
with.

Finish by printing exactly: `INTEGRATE R<R> DONE <parts> applied=<n> partial=<n> rejected=<n>`
