# Marching order: idea wizard 30 → 5 → 15 for FrankenAggregates

Project: `/Users/jemanuel/projects/franken_aggregates` (planning stage; no code yet). Output:
`/Users/jemanuel/projects/franken_aggregates/planning/idea_wizard/IDEA_WIZARD_30_5_15.md`.

## Ground yourself first (Phase 1)
Read: `~/projects/AGENTS.md` (workspace rules); the owner's request and decision contract at the top of
`/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md` (header through "Pivotal Unknowns"; skim Parts A–I);
`planning/brenner/intake/question_of_record.md` (flagships FA-1…FA-5); the owner's documents
`deep_research_prompt.md`, `deep-research-results-chatgpt.md`, `deep-research-results-chatgpt-jeprompt.md`; and the
executive summaries (section 1) of `planning/research/R1…R8*.md`. Skim the model project's idea-wizard appendix for
the house style: `grep -n 'Appendix C' /Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`
and read that range (never the whole 811 KB file). Do not read `planning/brenner/analyses/` or `.mor/` (keep your
ideas independent of the design passes).

## Phase 2 — generate 30, winnow to 5
"Come up with your very best ideas for improving this project to make it more robust, reliable, performant,
intuitive, user-friendly, ergonomic, useful, compelling, etc. while still being obviously accretive and pragmatic.
Come up with 30 ideas and then really think through each idea carefully, how it would work, how users are likely to
perceive it, how we would implement it, etc; then winnow that list down to your VERY best 5 ideas. Explain each of the
5 ideas in order from best to worst and give your full, detailed rationale and justification for how and why it would
make the project obviously better and why you're confident of that assessment."

Here "the project" is the FrankenAggregates system being planned: the bottom-up aggregates simulation, the national
and metro twin, the agent gym, and the agent-operable operating layer that later shadows real companies. "Users" are
AI agents running aggregates assets and companies, and the humans who authorize and audit them (quarry and plant
managers, sales and dispatch, geologists, controllers, executives, regulators). Ideas must be grounded in the evidence
(cite MOR_CASE E### where a fact matters) and must respect the hard boundaries (read-only toward real control systems,
no non-public competitor data, no legal or investment advice, sibling repos read-only).

## Phase 3 — expand
"ok and your next best 10 and why" — ideas 6–15, each with rationale.

## Output format
1. The full list of 30 (one line each: name — mechanism — who benefits — rough cost S/M/L).
2. The top 5, best to worst, each with: mechanism and how it works; how users would perceive it; implementation sketch
   (crates/types/verbs/registries, which sibling it consumes); evidence (E###); what would make it fail and the
   cheapest test; which flagship (FA-1…FA-5) and milestone it lands in.
3. Ideas 6–15 in the same format, shorter.
4. A short table mapping each of the 15 to the pivotal unknowns PU-1…PU-9 it reduces.

Rules: no cargo builds; never delete any file; write only your output file; no Agent Mail. Mark unverified facts [U].
When finished print exactly: `DONE IDEA-WIZARD planning/idea_wizard/IDEA_WIZARD_30_5_15.md`.
