# BEADS R1 E: M2–M4 epics and their provisional children

Batch: BD-045 (fq-mfe), BD-046 (fq-twd), BD-047 (fq-14e) and their 25 provisional children. All edits were made with
`br update ... --lock-timeout 60000` under `RUST_LOG=error`. Each edit was composed from `br show --json` text in the
scratch directory and checked by reading it back. No bead was split, closed or reopened. No status changed: the 25
children stay `deferred` and the three epics stay `open`. Plan sha256 `1a73b10584a079dd` was unchanged throughout.

Checks run on the final state:

- **Row placement.** Every §45.3 row sits on the right child: M2 has 29 rows (7 exit, 21 capability, 1 monitor), M3
  has 18 (5, 12, 1), M4 has 14 (5, 9) and there are 3 M2–M3 window rows. There is no M3–M4 row.
  - GATE-TWIN-DEC-01 is on BD-045.01, which registers it, and on BD-046.01, which claims it, as §45.3's bead column
    (`BD-045, BD-046`) says.
  - Each row's text matches §45.3 verbatim.
  - Every gate and kill on a row has a definition heading in its bead.
- **Dependencies.** The work-package dependencies match §46.2 apart from the one edge added below.
  - The collectors depend only on exit-row children, as at M1 (§46.3: "Neither collector waits for optional
    qualification").
  - `br dep cycles`: no cycles, both after the edge was added and at the end.
- **Lost text.** Every original description line and acceptance item survives, verbatim or completed, except the
  deliberate replacements listed below. The only acceptance item reworded away is the generic "Unit tests for every new
  type and function…", which each bead now replaces with specific unit, property, known-answer and negative-control
  items.

Common to all 28 beads:

- a provisional `## Implementation outline` anchored in the home sections;
- a `## Set at the split` list naming each study size, roster, threshold or scope the split must fix, with the numbers
  the plan already fixes kept separate;
- an acceptance list with specific unit, property and known-answer tests, e2e steps with the §40.3 JSONL fields, and a
  rule that every "Set at the split" item is registered before its stage runs (ADR-VERIFY-02, §47).

Generator truncation repairs:

- 27 quoted blocks that the generator had cut with " …" (2,400-character definitions and 1,800-character "What it owns"
  blocks) were completed verbatim from the plan.

| bead | changes | one line | severity |
|---|---|---|---|
| BD-045 | self-containment / outline / tests | Added: the §45.2 M2 row; the §45.4 M2 decision with KILL-PROG-WALL; the §46.3 M1 inputs (adds BD-055 and BD-063, which the acceptance had omitted); a 32-row row-to-child map; an outline of the split and assembly. Acceptance now has assembly tests (missing exit receipt holds the milestone, `PassSelfVerified` refused, collector outputs checked by the assembler), plus the window-row and decision items. | major |
| BD-045.01 | correctness / self-containment / outline / tests | Completed the truncated GATE-TWIN-07 and GATE-TWIN-04 definitions and the §30 owns block. Added an outline and set-at-split list (archetype and quarter rosters, coverage cells, geo use). | major |
| BD-045.02 | correctness / self-containment / outline / tests | KILL-LOGI-SOLVER's heading quoted the GATE-LOGI-02 TARGET; it now quotes the kill itself (plan 6182). Completed 3 truncated owns blocks. Acceptance now requires separate FA-1 and FA-2 receipts compiled from their qualified scopes (§46.2 WP-21). | major |
| BD-045.03 | self-containment / outline / tests | Added the GATE-AUTH-05 M2 exit field-home TARGET with the {10,12} fixtures (§24.8, plan 6790–6808) and the §35.7 GATE-VERIFY-03 M2 `fastmcp-rust` stage (plan 11511–11515). Completed the owns block. | major |
| BD-045.04 | correctness / self-containment / outline / tests | KILL-PLANT-PROMOTE's heading quoted GATE-PLANT-03; it now quotes the kill (plan 3466–3468). Added KILL-PLANT-T1 (3469–3470) and KA-AGG-14 (3392–3398). Tests carry the KA-AGG-14 exact values and the 0.9102/0.8284 and 0.0371/0.0014 OC. | major |
| BD-045.05 | self-containment / outline / tests | The exit row's own criteria were missing: added the §27.8 GATE-SURF-02 DecisionCard service TARGET (plan 8058–8065: 10/10 views, zero scope escapes, the `narrow:` descriptive rule). Tests carry KA-AGG-26/27. | major |
| BD-045.06 | self-containment / outline / tests | Added KA-AGG-23 (plan 5754–5762) and KA-AGG-25 (4633–4640), which GATE-MKT-03 and GATE-PROC-01 name without quoting. Completed the owns block. | major |
| BD-045.07 | correctness / outline / tests | KILL-FIELD-1's heading quoted the GATE-AUTH-05 M2 exit paragraph, which lives on BD-045.03; it now quotes the kill (plan 6847–6850). Set at the split: synthetic twins and the frozen GATE-STUDY-01 design. | major |
| BD-045.08 | self-containment / outline / tests | GATE-GYM-07's quote stopped at "Each row below …" and dropped the twelve-episode table and the season controls. It now quotes the whole block (plan 10213–10270). Completed the owns block. | major |
| BD-045.09 | outline / tests | M2 scope collector: `xtask check-allowlist`, 1/1 plus 12/12 §36.7 controls, the conditional `fquarry-geo` admission set at the split. Capability crates are measured as they stand at the cut. | minor |
| BD-045.10 | outline / tests | M2 receipt collector: GATE-VERIFY-01 with omitted, reordered, duplicate and wrong-cut controls and not-yet-evaluated capability records. GATE-VERIFY-02 also lints the registered M3 split designs, so the M3 split registers them first (BD-065 precedent). | minor |
| BD-046 | correctness / self-containment / outline / tests | Header changed from "Milestone **M2–M3**" to "**M3**", priority from 2 to 3 and label from `m2-m3` to `m3` (reason below). Added: the §45.2 M3 row; the §45.4 M3 decision with KILL-PROG-INVERSION, KILL-PROG-SHADOW and KILL-GYM-7; the M2 inputs; a 21-row map; the outline; assembly and window-claim acceptance. | major |
| BD-046.01 | correctness / outline / tests | The deferral note said "the split that opens its window (end of M1)". It now names the M3 split (end of M2), which owns the closing M3 claim of GATE-TWIN-DEC-01 (§31.8). Outline and acceptance added. | minor |
| BD-046.02 | correctness / self-containment / outline / tests | KILL-PLANT-PROMOTE and KILL-DEP-BLOCK headings quoted their gates' TARGETs; they now quote the kills (plan 3466–3468, 2655–2656). Added the §35.7 `ftui` conformance stage (11511–11515) and the §32.10 exploratory-cohort statistic (10330–10334). Completed 5 owns blocks. | major |
| BD-046.03 | correctness / self-containment / outline / tests | Added the §24.8 GATE-AUTH-05 stage-3 MVC-2 TARGET that the row cites (plan 6810–6814). Fixed the KILL-FIELD-1 quote (6847–6850). Completed the owns block. | major |
| BD-046.04 | deps / correctness / outline / tests | Added the edge BD-046.04 → BD-046.03 (justification below). Fixed the KILL-FIELD-1 quote. Both tenant-gated stages are `Pending` without OPEN-DATA-6 and OPEN-STUDY-1. | major |
| BD-046.05 | self-containment / outline / tests | Same GATE-GYM-07 completion as BD-045.08 (plan 10213–10270). Completed the owns block. Tests carry the capital-episode values. | major |
| BD-046.06 | self-containment / outline / tests | Completed the owns block. The outline covers `DownstreamPerformanceContract` and `DownstreamPerformanceReceipt`. Tests carry the $52/$56, $50 and 70 mm vs 75 mm panel values. | minor |
| BD-046.07 | self-containment / outline / tests | GATE-GYM-08 now includes its M4 paragraph (plan 10272–10288). Completed the owns block. Tests carry the $20/$3/$17 deadline fixture and 0/59 canaries. | minor |
| BD-046.08 | outline / tests | M3 scope collector (`fquarry-wash`, `fquarry-tui`). | minor |
| BD-046.09 | outline / tests | M3 receipt collector. It claims the M2–M3 window rows at the cut and lints the M4 split designs. | minor |
| BD-047 | self-containment / outline / tests | Added: the §45.2 M4 row; the §45.4 M4 decision with KILL-PROG-FA; the §46.2 company and posted-book paragraph; a 14-row map; the outline; acceptance for separate company and book decisions. Also added (`--add-acceptance`) a KILL-PROG-STUDY M4 check (see PLAN-DEFECT 2). | major |
| BD-047.01 | self-containment / outline / tests | Only the M0 opening of GATE-FA-01 was quoted. Added its M4 book-admission TARGET with the GATE-VERIFY-03 FA-book-pin pairing (plan 13092–13100). Completed 4 owns blocks. | major |
| BD-047.02 | self-containment / outline / tests | Completed the owns block. The M4 stage on authorized local data is `Pending` without a grant (§46.2 WP-36). | minor |
| BD-047.03 | self-containment / outline / tests | Same GATE-GYM-08 completion as BD-046.07. Completed the owns block. Tests carry the GYM-09 $10/$12/$8/$11 values and the 4.95% bound at 59. | minor |
| BD-047.04 | self-containment / outline / tests | Added KA-AGG-02/04/05 (plan 3385–3391) and KA-AGG-17 (3399–3402), the §16.8 receipts that GATE-CAP-03 consumes. Completed 2 owns blocks. Tests carry the KA-AGG-30 and GATE-PLANT-04 values. | minor |
| BD-047.05 | outline / tests | M4 scope collector (`fquarry-capital`, `fquarry-fa-bridge`, accounting pack). | minor |
| BD-047.06 | outline / tests | M4 receipt collector. GATE-VERIFY-02 lints M4 stages and FACT anchors only, since there is no next split. | minor |

## Dependency change

- **Added** `br dep add fq-33m fq-z3r`: BD-046.04 (M3 WP-34) now depends on BD-046.03 (WP-26).
  - Justification: §46.2 WP-34 depends on "scope-matched authority and field import receipts for each M3 stage" (plan
    line 14286). For the real-tenant M3 stages, that receipt is the tenant-gated GATE-AUTH-05 stage 3 under the same
    OPEN-DATA-6 grant (§24.8, plan line 6810).
  - `br dep cycles`: no cycles.
- **Removed:** none.

## Priority and label change (BD-046)

- **Change:** priority 2 → 3, label `m2-m3` → `m3`, header "Milestone **M2–M3**" → "**M3** (it also claims the M2–M3
  window rows)". Status is unchanged (`open`).
- **Reason:** this is a generator artifact. `planning/tools/plan_to_beads.py:157–164` (`milestone_of`) sorts milestones
  by `(int(m[1]), len(m))`, so BD-046's M2–M3 window rows sort before its M3 rows. `prio()` (lines 167–168) then
  assigns 2 instead of the M3 value 3.
- **Evidence:** BD-046 is the M3 epic (§47, plan line 14399). All nine of its children and BD-047 carry priority 3, and
  BD-045 carries 2.

## PLAN-DEFECT

1. **The §47 BD-045 row under-lists the M1 inputs the split reads.** Minor.
   - **Evidence:** the row's dependency column names BD-055 and BD-063, but its acceptance text names only
     "GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053" and WP-31/BD-056
     (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:14398`). §46.3 also names "WP-30/BD-055 for the M1 slices;
     WP-19/BD-063 for cockpit v0" (`:14326–14327`).
   - **Proposed fix:** add "the M1 slices via BD-055 and cockpit v0 via BD-063" to the §47 BD-045 acceptance text.
   - BD-045 now carries this as a separate acceptance item.
2. **KILL-PROG-STUDY's M4 trigger has no M4 stage row and no §45.4 input.** Minor.
   - **Evidence:** KILL-PROG-STUDY fires "when no prospective operator study reaches its information target by M4"
     (`:13711–13712`; also §24.8 `:6844`). But §45.3 has no M4 GATE-STUDY-01 row (`:14180`, `:14198` are M2 and M3),
     and the §45.4 M4 decision row (`:14235`) lists only GATE-AUTH-06, GATE-CAP-02 and the §39.7 receipts.
   - **Proposed fix:** add "the KILL-PROG-STUDY check on the GATE-STUDY-01 M3 disposition" to the §45.4 M4 inputs.
     Alternatively, add an M4 `monitor` row for it.
   - BD-047 now carries the check as an acceptance item.

## Generator notes (for the lead; tooling, not plan)

- **Kill headings.** The generator's quote for a kill heading picks the first paragraph that names the kill, which is
  often its gate's TARGET. Seen on KILL-FIELD-1, KILL-PLANT-PROMOTE, KILL-DEP-BLOCK and KILL-LOGI-SOLVER.
- **Definitions cut short.** Definition selection takes one paragraph. That drops tables and later stage paragraphs:
  - GATE-GYM-07's episode table;
  - GATE-GYM-08's M4 paragraph;
  - GATE-FA-01's M4 book admission;
  - GATE-VERIFY-03's §35.7 stage text;
  - GATE-SURF-02's §27.8 card-service TARGET;
  - GATE-AUTH-05 stage 3.
- **Character caps.** The 2,400- and 1,800-character caps truncated 27 blocks in this batch.
- **BD-046 milestone.** `milestone_of` assigns window milestones to epics (see the BD-046 change above).

BEADS R1 E DONE beads=28 changed=28 split_children=0 edges_added=1 edges_removed=0 plan_defects=2
