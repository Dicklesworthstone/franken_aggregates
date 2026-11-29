# Bead polishing — marching orders (all rounds)

You are one of several agents polishing the FrankenAggregates beads in plan space, before any code exists. Each agent
owns a disjoint batch of beads, named in its prompt. The beads live in the `br` workspace at the project root
(`/Users/jemanuel/projects/franken_aggregates`, prefix `fq`). Each bead keeps its plan id (`BD-nnn`) in its external
ref; `planning/beads_build_v1/idmap.json` maps plan ids to br ids.

## Read first

1. `AGENTS.md` at the project root, in full. It is the rulebook implementation agents will follow. Pay special
   attention to: Rule 0.1 (no process porn), evidence labels, the claim types, testing policy, the beads section,
   and the rule that **real code and real tests come in the same unit of work**. Tests therefore belong inside each
   bead's acceptance criteria. Do not create separate test-only beads.
2. Each bead in your batch: `br show <id> --json`. The description holds background, dependencies, §45.3 stage
   rows, verbatim gate definitions and plan context. The acceptance-criteria field holds the checklist.
3. The plan sections the bead cites, in `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`. It is about 16,000 lines:
   use `grep -n '^## \|^### '` and read only the sections you need. `planning/plan_parts/*.md` hold the same text by
   part, and `planning/plan_parts/GEN_registers.md` lists every registered id with its home.

## For each bead, ask

1. **Correct?** Does it say exactly what the plan's home text says: numbers, fixtures, rosters, fallbacks,
   milestone, treatment and refusal codes? Fix stale references and wrong numbers. If a quoted definition ends in
   ` …` (the generator truncated it), replace it with the complete text from the plan.
2. **Self-contained?** Could an implementer start without opening the plan? The description should name the crates,
   modules and files to create or change; the types, enums and functions the plan defines for this work (quote the
   plan's Rust definitions where it gives them); the CLI verbs, refusal codes and exit codes; the registries the
   work touches; and the fixtures with their exact expected values. Add an `## Implementation outline` section when
   one is missing: a short ordered list of what to build, each step tied to plan text (§ references). Write
   DESIGN, not FACT, for anything the plan does not state, and never invent a number.
3. **One coherent unit?** If a bead bundles parts that could be built and verified independently (different
   crates, or stages that share no state), split it into child beads:
   - create each child with `br create`. **Never** use `--parent`: br treats the children of a blocked parent as
     blocked;
   - external ref `BD-nnn.01`, `BD-nnn.02`, …; the parent's milestone, WP and crate labels plus `polish-split`;
   - make the parent wait for each child: `br dep add <parent> <child>`;
   - give each child the dependencies it needs, and move to the children any parent dependencies that only they
     need;
   - the parent keeps the integration criteria and the stage receipts it issues.

   Do not split for the sake of splitting. A bead an agent can finish in one focused session is the right size.
   Do not split deferred provisional children (`provisional` label): their split happens at the milestone split.
4. **Dependencies right?** Can each bead consume everything it needs, and only that? Add a missing edge with
   `br dep add <bead> <dependency>` and remove a wrong one with `br dep remove`. Run `br dep cycles` after every
   dependency change. Record the plan text that justifies each edge in your log.
5. **Tests concrete?** The acceptance criteria must name, for this bead specifically:
   - the unit tests (the functions or cases to cover);
   - the property tests (which invariants, with the generator domain);
   - the known-answer fixtures with their exact expected values, and the negative controls;
   - the e2e script `tests/e2e/<bead>.sh`, its steps, and what each JSONL log record must carry (the §40.3 fields,
     plus what this bead needs: inputs digest, refusal code, exit code, receipt id).

   Replace generic boilerplate with these specifics, and keep the generic doctrine items (independent receipts,
   `PassSelfVerified`, smoke logs for pre-verifier beads).

## Hard rules

- **Do not oversimplify. Do not lose any feature, criterion, number or quoted definition.** You may reword for
  clarity, but every criterion that was there must still be there, at the same strength.
- **Only `br` changes beads.** Create, update and link with `br` only. Never edit `.beads/` files, never run
  `br delete`, never close or reopen a bead, and never change a bead's status (deferred beads stay deferred).
- To rewrite a description or acceptance list, read the current value from `br show <id> --json`, edit it in a file
  in your scratch directory, then use `br update <id> --description-file <file>` or
  `br update <id> --acceptance-criteria "$(cat <file>)"`. Never retype long text from memory: edit the fetched text.
  Prefer `--add-acceptance` to add an item.
- Add `--lock-timeout 60000` to every `br` write; other agents are writing at the same time. Set `RUST_LOG=error`.
- Never edit the plan, the plan parts, `AGENTS.md` or anything else under the project. If the plan itself is wrong
  or contradicts itself, record a **PLAN-DEFECT** in your log with file:line evidence and a proposed fix; the lead
  fixes the plan and the affected beads together.
- Never delete any file, including your own scratch files. Write scratch files only in your scratch directory.
- `bv` only in robot mode (`bv --robot-insights`, `--robot-suggest`, `--robot-plan`). Never run bare `bv`. Treat
  `--robot-suggest` duplicates and missing dependencies as hints: most come from plan text quoted in several
  beads.
- No cargo, git or network commands. This is plan space.

## Log and report

Write `planning/review/BEADS_R<round>_<batch>.md`:

- one row per bead in your batch: `| bead | changes (correctness / self-containment / outline / split / deps / tests
  / none) | one line | severity (major / minor) |`;
- a **PLAN-DEFECT** list (empty is fine);
- a summary line: `BEADS R<round> <batch> DONE beads=<n> changed=<n> split_children=<n> edges_added=<n>
  edges_removed=<n> plan_defects=<n>`.

Return the same summary line plus at most 15 lines on the most important changes. A bead that needs no change is a
correct and valuable result; do not pad.

## Round 2 focus (in addition to everything above)

Round 1 rewrote nearly every bead and split 22 parents into 32 children. Then the lead changed the plan for 63 of
round 1's PLAN-DEFECTs (`planning/review/I7_beads_R1_plan_defects.md`, its Decisions table). Round 2 is a fresh-eyes
pass over a **different cut** of the beads, focused on what a per-bead pass misses:

1. **Did round 1 introduce errors?** Check the rewritten text against the plan as it stands now: numbers, rosters,
   refusal codes, exits, fallbacks, ids. A value the plan does not state must be labelled DESIGN, never FACT. Where
   I7 changed the plan (for example FQUARRY-REF-492 and REF-239, the reused codes 104/601/608/532, the bootstrap
   list, GATE-VERIFY-04's 15-battery rerun, half-even rounding, INT-NUM-001 tolerances, `h-rayon-roster.toml`, the
   GATE-TWIN-01 20-case roster, the M0 verb roster, the Week-1 group-to-endpoint table), make the beads agree.
2. **One owner per artifact.** For each type, module, file, registry, verb, refusal code, fixture or script a bead
   creates, exactly one bead must own creating it. Every other bead that uses it names the owner bead and reaches
   it through the dependency graph (`br dep tree <id>`). Fix double ownership (pick the plan's home; the other bead
   consumes) and unreachable consumption (add the edge, or log a PLAN-DEFECT if the edge would make a cycle).
3. **Split children.** Each child must be self-contained, carry the parent's milestone, WP and crate labels plus
   `polish-split`, and own work that the parent does not also claim. The parent keeps integration and receipts. If
   a child is not one coherent unit, fix it; never merge or delete beads.
4. **Readability of large beads.** A description over about 30,000 characters must open with a short
   `## At a glance` section (at most 8 lines: what to build, in which crate and files, what closes the bead, and its
   blockers). Add it above the existing text; move nothing else and drop nothing.
5. **E2e script names.** Use `tests/e2e/bd-<nnn>.sh` and, for a split child, `tests/e2e/bd-<nnn>.<kk>.sh` (for
   example `tests/e2e/bd-021.07.sh`). Rename the other spellings in your batch.
6. **Cross-batch notes from round 1** that fall in your batch: BD-006's note on when the DecisionCard schema arrives
   conflicts with BD-040's M1 need; BD-068.01's collection tooling must take the milestone as a parameter because
   the M1 collectors (BD-064, BD-065) reuse it.

Do not spawn subagents in round 2: work through your batch yourself, in order. Your log is
`planning/review/BEADS_R2_<batch>.md` with the same table, PLAN-DEFECT list and summary line (`BEADS R2 <batch> DONE
…`). A bead that is already right is a good result: record `none` and move on.

## Round 3 focus: one current truth per bead, and a cold start

Rounds 1 and 2 and the two integration passes (I7, I8) left history inside the beads: sections named
`## Plan updates from the R1 PLAN-DEFECT integration (I7, …)`, `## Plan updates from the R2 integration (I8, …)`,
`## Ownership (R2)`, and notes such as "(Applied … by polish R2-1)" or "added in polish R1". An implementer needs
the current design stated once, not the path that led to it (the plan's own rule, §0.5: current design only;
history stays in `planning/`). Round 3 cuts the beads in **implementation order** (a topological order of the
graph), so each batch reads beads the way an implementer meets them.

1. **Fold the history in.** For each bead, merge every integration or ownership section into the sections it
   amends: put each fact where an implementer looks for it (scope, types, refusals, outline, fixtures, acceptance),
   correct or remove the older sentence it supersedes, then remove the emptied history section. Keep every current
   fact, number, quote, edge rationale and criterion. Remove provenance notes ("by polish R2-1", "R1-A P1",
   "PLAN-DEFECT R2-1-1") but keep plan anchors (§, ids, `part:line`). One short `## Ownership` section listing what
   the bead creates and what it consumes from which bead is fine; keep it if present, add it if missing.
2. **Contradictions.** If two sentences in one bead disagree, the plan decides. Fix the bead, or log a PLAN-DEFECT if
   the plan itself disagrees.
3. **Cold start.** Read each bead as the implementer assigned to it, knowing only AGENTS.md and this bead. List
   every question you would have to ask before writing code: which file, which type, which exact value, which
   refusal, what closes it. Answer each one in the bead from the plan, or log a PLAN-DEFECT when the plan has no
   answer. Check that everything the bead's `Depends on` section says it receives really is produced by a bead
   earlier in the order.
4. **Edit, don't retype.** Fetch the text, make targeted edits to the file in your scratch directory (the Edit tool
   or a small script), then apply it with `br update`. Never retype a long description from memory. Every write is
   read back and compared.

Do not spawn subagents. Your log is `planning/review/BEADS_R3_<batch>.md`, with the same table, PLAN-DEFECT list and
summary line (`BEADS R3 <batch> DONE …`), plus a count `history_sections_folded=<n>`.

## Round 4 focus: convergence, with a high bar

Three rounds and three integrations have run (logs `BEADS_R1_*`, `BEADS_R2_*`, `BEADS_R3_*`, `I7`–`I9`), plus a
cross-model review of the plan changes (`R7X_*`). Round 4 asks whether the beads have reached a steady state. Each
batch is an interleaved sample of all 140 beads (every fifth bead by external ref).

1. **Change a bead only for a material defect:** a wrong number, code, exit, roster, owner or quote; a missing
   criterion, test, fixture or expected value the plan states; an edge that is missing, wrong, cyclic or
   deadlocking; an implementer question the bead cannot answer; contradictory sentences. Do not reword, reformat,
   reorder or restyle anything that is correct. A bead with no material defect is `none`, and that is the expected
   result for most beads.
2. **Check the latest integration (I9) landed coherently** in each bead: it edited 96 beads in place and removed the
   edges BD-029, BD-034 and BD-027.01 → BD-052. The rule now is that no exit or collector bead waits on an optional or
   capability bead in the same milestone (§46.3, §34.7 "DESIGN (capability routes)").
3. **Quote drift.** `…/scratchpad/lead/stale_quotes.tsv` (in the session scratchpad named in your prompt) lists the
   blockquoted fragments that no longer match the assembled plan word for word. Fix those in your batch, or leave a
   fragment that is an editorial note and not a quote, saying so in your log.
4. In your log, give each bead a severity of `major`, `minor` or `none`, and add the counts
   `major=<n> minor=<n> none=<n>` to the summary line. Do not spawn subagents. Your log is
   `planning/review/BEADS_R4_<batch>.md`.
