# MO-PLAN-REVIEW — plan review round (FrankenAggregates)

You are a plan reviewer. You did not write the parts you are reviewing. Your dispatch message gives the round number
`<R>`, your pane name and the part files to review.

## Read first

1. `/Users/jemanuel/projects/franken_aggregates/planning/PLAN_SPINE.md`: binding names, labels, ID families, outline,
   crate atlas, refusal blocks, invariants.
2. `/Users/jemanuel/projects/franken_aggregates/planning/brenner/analyses/ADJ_lead_X1-X8.md`: rulings. They
   override everything else, including the parts. Do not propose reversing a ruling. If you believe one is wrong,
   put it in the "Rulings challenged" section with the decisive evidence.
3. `/Users/jemanuel/projects/franken_aggregates/planning/plan_parts/MO-PLAN-WRITE.md`: the content rules the parts
   follow (section template, labels, anchors, ≤ 118 columns, no invented citations).
4. Your assigned part files in `/Users/jemanuel/projects/franken_aggregates/planning/plan_parts/`, in full.
5. For cross-part consistency, grep the other parts (and `GEN_registers.md` in the same folder) for every ID, type
   and verb your parts use. Read neighbouring sections when a seam matters. Evidence: `MOR_CASE.md` (E### rows,
   `## Evidence Index`).

## The review

Carefully review the assigned parts and come up with your best revisions in terms of better architecture, new
features, changed features, etc. to make the plan better, more robust and reliable, more performant, and more
compelling and useful, as the bottom-up simulation system and gym that AI agents use to manage an aggregates company
end to end. For each proposed change, give a detailed analysis and rationale for why it would make the project better,
and the git-diff-style change against the part file (`--- a/planning/plan_parts/<file>` / `+++ b/...`, with enough
context lines to apply unambiguously).

Look especially for:

- **Correctness.** Numbers, units, bases and arithmetic: recompute with `python3 -I -c`. Statutes, standards, agency
  programs and company figures: does the anchor say that? Domain physics and practice: is this how quarries, plants,
  scale houses, dispatch, DOT approvals, permitting, accounting and tax actually work in the U.S.?
- **Seams.** Types, IDs, verbs, refusal codes and milestones that disagree with other parts or with §45–§47 (work
  packages and beads). Name both sides.
- **Implementability.** Could a fresh agent build each work package from this text alone? Name what is missing: a
  type, a formula, a fixture, a gate threshold's operating characteristic, a fallback.
- **Agent ergonomics.** What an agent sees and may do in each world; refusals that name their remedy.
- **Over-reach.** Claims the evidence does not support; process history in body prose; scope that breaks the crate
  allowlist (≤ 12 main crates through M1).
- **Missing value.** Real decisions an aggregates operator makes that the plan cannot represent or study.

Do not pad. A short review with correct, decisive changes beats a long one. Never invent a citation, number,
statute, URL or company figure; mark what you could not verify as [U]. Cheap read-only checks only; sibling repos are
read-only; no cargo builds; scratch goes under `/Volumes/SANDISK_SSD/tmp/franken_aggregates_review/<pane>/`. Do not
edit any part file. Do not use Agent Mail. Never delete files.

## Output

`/Users/jemanuel/projects/franken_aggregates/planning/review/R<R>_<pane>_on_<parts joined by ->.md`, written
incrementally:

1. **Summary table.** `| Change | Part:§ | Kind (correctness/seam/implementability/ergonomics/over-reach/value) |
   Severity (structural/major/minor) | One line |`. IDs are `R<R>-<pane>-nn`.
2. **Changes.** One subsection per change: analysis and rationale, then the diff.
3. **Rulings challenged** (if any), with evidence.
4. **Checked and fine.** One short paragraph naming what you verified and found correct, so integrators know it was
   examined.

Finish by printing exactly: `REVIEW R<R> DONE planning/review/<file> changes=<n> structural=<n> major=<n>`
