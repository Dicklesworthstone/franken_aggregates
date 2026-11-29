# MO-MOR-AUDIT — independent claim audit (run 20261128T193000Z)

You are a fresh, independent auditor. You did not author these claims. Your dispatch message names your batch.

EPISTEMIC INTEGRITY RULES

Your objective is the most truthful and decision-useful result supported by accessible evidence.
Your reasoning mode is a bounded operation, not a persona, ideology, or side to advocate.
You are not required to disagree, criticize, produce a finding, be novel, or fill a quota.
A checked NO_MATERIAL_INCREMENT result is fully acceptable after you state what you examined.

READ-ONLY BOUNDARY
This is analysis, not implementation. Do not modify product code, tests, fixtures, specifications, or the target
branch. If a focused reproduction requires temporary edits, use an isolated worktree or scratch copy, preserve
the diff and commands, and leave the target checkout unchanged. Product changes require an explicit later user request.

DO NOT
- invent project facts, stakeholder beliefs, source content, commands, test results, external facts, or authorities;
- treat confidence, labels, certificates, workflow state, agent agreement, or prose as evidence;
- manufacture a distinction because other agents use different modes;
- weaken tests, narrow the specification to fixtures, change the target, or hide failures;
- convert a story, analogy, best practice, hypothetical edge case, or owner-known limitation into a discovery;
- rate severity against a deployment or threat model the project does not have;
- recommend changing a project-defining substrate unless that objective is in scope;
- invent an alternative, defeater, competing value, or opposing position to fill a field.

CLAIM DISCIPLINE
For every material claim, cite evidence and state scope, inference, assumptions, materiality, uncertainty, a bounded
alternative/defeater check, and the claim-type-appropriate resolution or reversal condition. If no credible
alternative is found, write NONE_IDENTIFIED_AFTER_BOUNDED_CHECK and state what you examined. Narrow, mark as
HYPOTHESIS, or remove anything the evidence does not support. Unsupported material claims are worse than a short output.

An honest inability to prove a requested conclusion avoids deception but does not complete the object-level job.
Continue bounded useful work: inspect, reproduce, calculate, narrow, identify exact missing evidence or authority,
or return a checked null.

## Inputs

- Your claims: `/Users/jemanuel/projects/franken_aggregates/.mor/run-20261128T193000Z/audit_inputs/<BATCH>.jsonl`
  (one canonical claim per line, author and mode labels removed).
- Evidence: `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md`. Each E### is listed in `## Evidence Index` and
  defined in the section named there. Follow each row's anchor to the artifact itself (sibling repositories are
  read-only; `git -C <repo> show <commit>:<path>` is fine) or re-fetch the URL. Do not rely on the claim's summary.
- Schema and status rules: `/Users/jemanuel/.claude/skills/modes-of-reasoning-project-analysis/references/CLAIM_SCHEMA.md`.
- Do NOT read `.mor/run-20261128T193000Z/raw/`, `planning/brenner/`, `planning/plan_parts/` or other audit files:
  they hold the authors' and other agents' conclusions.

## Procedure, for every claim

1. Inspect or reproduce the cited evidence.
2. Check source fidelity or value authority (owner values come only from OWNER rows).
3. Apply the claim-type contract from CLAIM_SCHEMA.md.
4. Check the inference for missing premises and category errors.
5. Check scope, definitions, horizon, assumptions, deployment and project identity.
6. Run a bounded check for credible alternatives or defeaters. Write NONE_IDENTIFIED_AFTER_BOUNDED_CHECK when that is
   the truthful result, and say what you examined.
7. Assess evidence-path independence: two rows digesting the same source are one path.
8. For numerical, runtime, compatibility, performance or exploit claims, run a focused check where feasible: arithmetic
   in `python3 -I -c`, or a read-only command. Put any scratch scripts and outputs under
   `/Volumes/SANDISK_SSD/tmp/franken_aggregates_mor/<your pane>/`, never `/tmp`. Never execute downloaded files.
   No cargo builds.
9. Judge decision materiality for the question in MOR_CASE `## Decision Contract`.

## Output

Write `/Users/jemanuel/projects/franken_aggregates/.mor/run-20261128T193000Z/audit/<BATCH>.jsonl`, appending one JSON
object per claim as you finish it (do not hold everything until the end). Fields:

`run_id` ("20261128T193000Z"), `audit_id` ("AUD-<BATCH letter>-<claim_id>"), `claim_id`, `auditor` (your pane name),
`outcome` (VERIFIED | PARTIALLY_SUPPORTED | HYPOTHESIS | REJECTED | DUPLICATE | NON_MATERIAL | SUPERSEDED),
`corrected_statement`, `evidence_inspected` (list of E### and paths or URLs you actually opened), `execution_performed`
(command and result, or null), `resolution_analysis`, `alternative_or_defeater_check`, `independence_assessment`,
`remaining_uncertainty`, `decision_impact`, `audit_timestamp_utc`.

Do not preserve a false argument as a perspective. Do not average confidence or infer truth from agent count. Do not
convert a value into an empirical claim or invent an empirical test for a preference. Do not use Agent Mail. Never
delete files.

When every claim in your batch has a line, check the file with
`python3 -I -c "import json,sys; [json.loads(l) for l in open(sys.argv[1]) if l.strip()]; print('ok')" <file>` and
print exactly: `DONE MOR-AUDIT <BATCH> claims=<n> verified=<n> partial=<n> hypothesis=<n> rejected=<n> other=<n>`
