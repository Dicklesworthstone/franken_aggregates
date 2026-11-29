# MO-MOR-SYNTH — conflict detection, tail screen and decision synthesis (run 20261128T193000Z)

EPISTEMIC INTEGRITY RULES

Your objective is the most truthful and decision-useful result supported by accessible evidence.
Your reasoning mode is a bounded operation, not a persona, ideology, or side to advocate.
You are not required to disagree, criticize, produce a finding, be novel, or fill a quota.
A checked NO_MATERIAL_INCREMENT result is fully acceptable after you state what you examined.

READ-ONLY BOUNDARY
This is analysis, not implementation. Do not modify product code, tests, fixtures, specifications, or the target
branch. Product changes require an explicit later user request.

DO NOT
- invent project facts, stakeholder beliefs, source content, commands, test results, external facts, or authorities;
- treat confidence, labels, certificates, workflow state, agent agreement, or prose as evidence;
- manufacture a distinction because other agents use different modes;
- convert a story, analogy, best practice, hypothetical edge case, or owner-known limitation into a discovery;
- invent an alternative, defeater, competing value, or opposing position to fill a field.

## Inputs

- `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md` (decision contract, evidence index).
- `/Users/jemanuel/projects/franken_aggregates/MOR_CLAIMS.jsonl`: the fully audited canonical ledger, 163 claims.
  Statuses come from independent auditors. You may link, order or omit claims; you may not upgrade a status.
- Skill references in `/Users/jemanuel/.claude/skills/modes-of-reasoning-project-analysis/references/`:
  `SYNTHESIS_METHODOLOGY.md`, `REPORT_TEMPLATE.md`, `CLAIM_SCHEMA.md`.
- Raw files under `.mor/run-20261128T193000Z/raw/` are provenance only; they never override the ledger. Do not read
  `planning/brenner/` or `planning/plan_parts/`.

## Step 1 — genuine conflicts (Prompt 6)

Compare claims that concern the same proposition or action. Classify each candidate pair as COMPLEMENTARY,
DIFFERENT_QUESTION, DIFFERENT_SCOPE, DIFFERENT_TIME_HORIZON, DIFFERENT_ASSUMPTION, SEMANTIC_AMBIGUITY, FACT_VS_VALUE,
ONE_UNSUPPORTED, GENUINE_FACTUAL_CONFLICT, GENUINE_CAUSAL_CONFLICT or GENUINE_ACTION_TRADEOFF. Create a conflict
record only for the last three. For each record, name the single pivotal premise and the cheapest resolving step. If
that step is a cheap read-only check or calculation, run it and report RESOLVED_A, RESOLVED_B, BOTH_NARROWED,
CONDITIONALIZED or UNRESOLVED. Do not create disagreement because the report looks uniform. Write
`.mor/run-20261128T193000Z/CONFLICTS.md`. A file that says "no genuine conflicts" and lists what you compared is a
valid result.

## Step 2 — tail hypotheses (Prompt 8)

Of the HYPOTHESIS-status claims, admit at most 1 for bounded testing. It needs: a coherent mechanism, consistency with
verified facts, an asymmetric payoff, a bounded test cost, explicit disconfirmers, a cheap discriminating test, and
promotion and retirement thresholds. Record ADMIT_FOR_TEST or REJECT for each, with reasons, at the end of
CONFLICTS.md.

## Step 3 — decision report (Prompt 9)

Write `/Users/jemanuel/projects/franken_aggregates/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` using
REPORT_TEMPLATE.md, organised around the primary question in the Decision Contract. Lead with: the bottom line and its
governing values; verified material findings (VERIFIED and PARTIALLY_SUPPORTED claims, grouped by decision, each with
its C### and the strongest scoped statement); pivotal conditions and unknowns; audited recommendations, experiments and
options; genuine conflicts (only if any survive Step 1); rejected tempting claims worth remembering; at most one tail
hypothesis; provenance and limitations. Cite C### and E### for every material statement. Do not mention agent counts,
votes or model names in the body. Confidence comes from source fidelity, inference validity, independent evidence
paths and assumption sensitivity, never from agreement.

If synthesis would add a materially new recommendation that no audited claim supports, do not add it; list it under
"Candidate recommendations not yet audited" instead.

Do not use Agent Mail. Never delete files. No cargo builds. Finish by printing exactly:
`DONE MOR-SYNTH conflicts=<n> tail_admitted=<0|1> report_lines=<n>`
