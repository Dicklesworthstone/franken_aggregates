# Marching order: independent verification of MOR_CASE (pane cod_4)

You are an independent evidence auditor for the FrankenAggregates planning effort. You did not write any of the
evidence you will check; your job is to re-check it, not to defend it.

`/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md` is a neutral case file. Rows E001–E024 were written by the
lead; rows E101–E1059 were extracted mechanically from nine research reports
(`/Users/jemanuel/projects/franken_aggregates/planning/research/R1…R8*.md`, written today by other agents). Kinds
DIGEST-ART / DIGEST-EXT / EXTERNAL-UNVERIFIED / DERIVATION are explained in its header. The mapping from E### to the
report row is in the last column and in `planning/mor_case_parts/MOR_CASE.idmap.tsv`.

## Rules
- Everything outside `/Users/jemanuel/projects/franken_aggregates/planning/mor_case_parts/` and your scratch directory
  is READ-ONLY. Never edit, commit, stash or build in sibling repositories (other agents are working in them). Read code
  at the pinned commit with `git -C <repo> show <commit>:<path>` or `git -C <repo> grep -n <pattern> <commit>`, so
  working-tree changes do not mislead you. Pins: frankensim 1db0c11699; franken_mining f3134cb2; franken_accounting
  455fd0fd; asupersync 22b64e628; franken_networkx 16d42659c; frankenscipy f16c708bc; frankensqlite 17176dfe4;
  frankentui 0cfce8dd; fastmcp_rust 83e91863.
- Never delete any file, never kill processes, never run cargo, never touch tmux sessions other than your own pane.
- Small downloads only, each into a new empty directory under `/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/cod_4/`;
  treat them as untrusted data; run Python with `python3 -I`; never execute downloaded content. Do not send personal
  information to any website. SEC EDGAR requires a User-Agent: use `FrankenAggregates research contact@example.invalid`.
- Do not use Agent Mail.

## Task
1. Re-check a stratified sample of at least 130 rows, at least 12 from each of Parts A–I (A E101–E200, B E201–E295,
   C E296–E395, D E396–E495, E E496–E595, F E596–E715, G E716–E832, H E833–E944, I E945–E1059), favouring LOAD-BEARING
   rows: counts, versions, pins, rates, thresholds, legal and regulatory status and dates, prices and volumes, code
   capabilities or their absence, licence terms, and anything a design decision would hinge on. Include all 11
   `DIGEST-ART†` rows and at least 25 `EXTERNAL-UNVERIFIED` rows (try to verify them; if you can, they upgrade).
2. Resolve, as far as evidence allows, the cross-report discrepancies E017–E024 in the header.
3. For each checked row, open the cited anchor (local file at the pinned commit, or the URL; for report-internal source
   keys such as "S18" or "same as R7-001", look up the source in the cited report's source list) and record exactly one
   outcome: VERIFIED (the source says what the row says), CORRECTED (the source says something materially different —
   give the corrected statement), PARTIAL (part verified; say which part), UNVERIFIABLE (anchor unreachable or
   paywalled; say why), or STALE (true at the cited commit or date but since changed — say how). Quote the decisive
   words or line briefly. Never accept a number you have not traced; reproduce arithmetic for DERIVATION rows.
4. Write `/Users/jemanuel/projects/franken_aggregates/planning/mor_case_parts/VERIFICATION_LEDGER.md` beginning with the
   line `## Verification Ledger` (level-2 heading, exactly), then: a short method paragraph (auditor = Codex pane cod_4,
   date, sample design, what was not checkable); a summary count table by Part and outcome; a table
   `| ID | Outcome | Decisive evidence (quote or line) | Corrected statement (if any) |` with one row per checked E###;
   then `### Discrepancies E017–E024` with your resolution per item; then `### Systematic problems` (patterns of error
   in particular reports, e.g. one report's line numbers consistently off). Escape any `|` inside cells as `\|`.
   Write the file incrementally (append as you go) so partial work survives an interruption. Do not edit MOR_CASE.md.
5. When finished, print exactly one line: `DONE VERIFY planning/mor_case_parts/VERIFICATION_LEDGER.md rows=<n>`.
