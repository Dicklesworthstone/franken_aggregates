# Marching order: MOR claim normalizer (run 20261128T193000Z)

Project: `/Users/jemanuel/projects/franken_aggregates`. Run id: `20261128T193000Z`.
Inputs: `MOR_CASE.md` and the five raw files `.mor/run-20261128T193000Z/raw/{P00-BASELINE,P01-FQ-value-levers,
P02-SB-twin-identification,P03-ADV-gym-exploits,P04-ETH-competition-law-and-licences}.md`.
Schema (read it first, exactly): `/Users/jemanuel/.claude/skills/modes-of-reasoning-project-analysis/references/CLAIM_SCHEMA.md`.
Output: `/Users/jemanuel/projects/franken_aggregates/MOR_CLAIMS.next.jsonl`, then validate, then (only if valid)
`mv MOR_CLAIMS.next.jsonl MOR_CLAIMS.jsonl`. Also write `.mor/run-20261128T193000Z/NORMALIZER_NOTES.md` (parse
errors, merges with reasons, id map provisional → canonical). Do not read `planning/brenner/analyses/` (the audit must
stay independent of the design passes).

```text
EPISTEMIC INTEGRITY RULES
Your objective is the most truthful and decision-useful result supported by accessible evidence.
You are not required to disagree, criticize, produce a finding, be novel, or fill a quota.
Do not invent project facts, source content, commands, results, external facts, or authorities.
Do not treat confidence, labels, certificates, workflow state, agent agreement, or prose as evidence.
```

Prompt (normalizer):

Read MOR_CASE.md and all five raw files. Do not decide which author is correct. Write a complete candidate ledger to
MOR_CLAIMS.next.jsonl, one JSON object per line, no Markdown fences.

For every substantive assertion:
1. Split observation, inference, value, recommendation, option, and question.
2. Assign a globally unique canonical C### ID (C001, C002, …) in deterministic source order (P00, P01, P02, P03, P04;
   within a file, provisional-id order).
3. Preserve provisional IDs (e.g. `P01-FQ-value-levers-C04`) in `source_claim_ids` and the raw assignment in
   `assignment_id`.
4. Canonicalize definitions, scope, assumptions, and horizon (units: short tons vs metric tonnes named; $/st vs
   $/t; FOB vs delivered; reported vs organic ASP; cash vs standard gross profit).
5. Link exact E### evidence IDs (and any path:line@commit or URL anchors the raw claim gives).
6. Merge semantic duplicates without multiplying confidence (record the merge in NORMALIZER_NOTES.md).
7. Set novelty_class: UNASSESSED | CONFIRMED_KNOWN | ELABORATED_KNOWN | NOVEL.
8. Apply the claim-type resolution contract from CLAIM_SCHEMA.md.
9. Set material candidates to AUDIT_PENDING.
10. Use preliminary DUPLICATE, NON_MATERIAL, or SUPERSEDED only when structurally clear; write disposition_reason.
11. If a disposition is contestable, keep AUDIT_PENDING.
12. Never assign VERIFIED, PARTIALLY_SUPPORTED, HYPOTHESIS, or REJECTED.

Each record uses the canonical fields from CLAIM_SCHEMA.md, including: run_id, claim_id, source_claim_ids,
assignment_id, author_role, mode_code, status, disposition_reason, novelty_class, claim_type, statement, scope,
definitions, time_horizon, evidence_refs, supporting_claim_ids, inference, assumptions, alternative_or_defeater_check,
resolution_or_reversal, materiality, uncertainty, independence_groups, auditor, audit_record_refs.

Report parse errors explicitly. Do not silently drop malformed raw content. Validate before replacing:

```bash
cd /Users/jemanuel/projects/franken_aggregates
python3 -I /Users/jemanuel/.claude/skills/modes-of-reasoning-project-analysis/scripts/validate_mor_run.py \
  --project . --run-id 20261128T193000Z --phase normalized
```

(If the validator needs `MOR_CLAIMS.jsonl` to exist under that name, validate a copy in a scratch directory that
mirrors the layout, under `/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/<your pane>/`, then move.) Also write
an audit-batch plan to `.mor/run-20261128T193000Z/AUDIT_BATCHES.md`: group the AUDIT_PENDING claims into 4–6 batches by
evidence locality and claim type (e.g. A: unit economics and value levers; B: twin identification and statistics;
C: gym exploits and harness; D: legal, licence, competition; E: substrate and integration), listing claim ids per
batch and which raw assignment authored each (auditors must not audit their own author's claims).

Rules: never delete any file; no cargo; no Agent Mail. When done print exactly:
`DONE MOR-NORMALIZE claims=<n> pending=<n> batches=<n>`.
