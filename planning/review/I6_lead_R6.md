# I6 — lead integration of the R6 confirmation reviews (agy_1, agy_2)

Inputs: `R6_agy_1_on_P01-P7-P8-PD.md` (4 changes: 1 structural, 2 major, 1 minor) and `R6_agy_2_on_P3C-P4.md`
(5 changes: 0 structural, 2 major, 3 minor). Reviewers were Gemini 4 Neon panes with fresh contexts, which made this a
cross-family pass after the Claude R5 round. Diffs were applied with `merge_review_diff.py` (0 misses), and the two
ragged paragraphs the diffs left in P3C were rewrapped by hand.

| Change | Decision | Notes |
|---|---|---|
| R6-agy_1-01 | agree | M0 had no finished-tree GATE-SCOPE-01 or whole-milestone GATE-VERIFY-01 collector, although §45.1 binds both into every milestone receipt. New collectors BD-067 (scope, WP-01) and BD-068 (receipt collection incl. the bootstrap logs, WP-06). BD-001 keeps the tooling and the standalone §36.7 fixtures; BD-025 only assembles. Generator: `COLLECTORS["M0"]`, `WP_FALLBACK["BD-001"]`. |
| R6-agy_1-02 | agree | BD-026 depends on BD-015: the M1 FrankenSim GATE-VERIFY-03 stage needs the pin-build harness. |
| R6-agy_1-03 | agree | KA-AGG-09, -11 and -35 do not exist (checked against GEN_registers). GATE-VERIFY-04 and BD-057 now rerun BD-021's registered M0 known answers and reproduce BD-016's GATE-FA-01 run and disposition, including the KAT-AGG-19 halves. |
| R6-agy_1-04 | agree | GATE-CAP-02 row follows P3C §26.8 (own-transaction control always; clean-room controls in OPEN-CAP-4's state). BD-045 tracks the WP-31 partner-review disposition. |
| R6-agy_2-01 | agree | Shared evaluation types live in `fquarry-core::contract` (M1 crates consume them). INV-STUDY-2's protocol list adds `IntegratedSeasonManifest` and `ResearchCharter`/`MultiFirmResearchRequest`, matching R5-cc_3-07. `ComparisonSpec.evaluation`, plus `evaluation`/`evaluation_evidence` on `TwinBoundProjection`; INV-TWIN-8 cites INV-STUDY-2. |
| R6-agy_2-02 | agree | P4's duplicate, field-incompatible `SelectionCalibrationSupport` removed; `ValidationSplit` reuses P2 §11.4's type by ref. |
| R6-agy_2-03 | agree | `CommonRiskGroupRef` (defined nowhere) becomes `DebtorRiskGroupId`. |
| R6-agy_2-04 | agree | P3C §25.8 names KAT-AGG-19's local roster half at M0 and M1 against `CloseCell.expected_effects`. |
| R6-agy_2-05 | agree | `ReservePriceBasis` lives in `fquarry-core::contract`, so §28's reserve table does not pull `fquarry-plant`. |

## Lead additions

- P01 §7 L4 said "a missing file exits 5", while §38.6 refuses a missing registered CAS artifact with
  FQUARRY-REF-267 (exit 8). The two cover different failures; L4 now names both (found while drafting AGENTS.md).
- `plan_to_beads.py`: beads that precede the verifier (BD-001/003/004/006/008/017 and their ancestors) no longer tell
  the agent to cite an independent `Pass` receipt that cannot exist yet. They close on their smoke log; BD-068 issues
  the stage receipts during M0 collection (§47).

## Checks

registers problems=0 (963 ids); beads=83 stage_rows=165 wps=38 edges=340, no cycles; audit_fallbacks 93 exit stages, 0
findings; audit_surface 453 commands, 0 findings; ADR rationale 164/164; assemble 48 sections + 10 appendices, 16,012
lines. Plan file rewritten.

## Convergence

Structural findings per round: R1 28, R2 17, R3 10, R4 0, R5 2 (lead) / 0 (parts), R6 1. The R6 structural finding
was §47 bead-graph bookkeeping (M0 lacked the collectors M1 already had), not architecture. The plan is final for
bead conversion. The bead polishing rounds re-read every M0–M1 bead against its home text; a plan defect they find is
fixed in the part, the plan and the bead together.

INTEGRATE R6 DONE applied=9 partial=0 rejected=0 duplicate=0
