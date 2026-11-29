# Round 3 integration · cod_2 · P3B

Integrated `R3_agy_1_on_P3B.md` and closed all seven P3B rows in `SEAMS_OPEN.md` as `done (I3_cod_2)`.
Review tally is 4 applied, 1 partial, 0 rejected. The seam tally is 7 of 7 closed.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R3-agy_1-01 | agree | Completed the four remedy argv templates and aligned exit 9 with §33.7. |
| R3-agy_1-02 | partial | Aligned 16 stage rows and linked M2 `GATE-GYM-03`. Used the current §45.3 M1 exit rules. |
| R3-agy_1-03 | agree | Carried `EffectTransitionKey` from dispatch fulfilment into movements and `TripTrace`. |
| R3-agy_1-04 | agree | Bound lane certificate operands, bin occupancy, exact JSON components and efficiency credit. |
| R3-agy_1-05 | agree | Added an explicit rationale to the 13 ADRs identified in the review. |

- **Wholeheartedly agree.** `01` restores executable remedies and correctly limits exit 9 to unknown commit
  status after a possible Sim commit. `03` allows separate authorized partials under one reservation and gives
  the deployed witness exact retry, fresh-occurrence and changed-payload controls. `04` binds road and modal
  assessments to scope-matched `FMT-GEO-1` evidence, uses §17.4's `CustodyBinProjection`, and applies the
  §§9.4/12.4 decimal-string codec to §§19.7–22.7. It links transfer-versus-efficiency separation to §32.9
  `PX-AGG-21`. `05` states why each of the 13 reviewed decisions serves its operating contract.
- **Somewhat agree.** `02` correctly requires independent exit verdicts and identifies the missing stage and
  capability links. Current §45.3 makes all failures of M1 `GATE-MAINT-01` and `GATE-DISP-01` date-moving.
  Maintenance holds the failed asset and work scope. Deployed dispatch requires a repaired, independently passing
  witness even on a retained FIFO path. Proved T0 availability remains the M2 maintenance capability fallback,
  and the proved FIFO/parent path remains the M1 dispatch service capability fallback. M0 fixture-only exits
  express the register's date move as `date moves (rerun the fixtures)`. The M1 geography readback controls retain
  the separate `GATE-GEO-04` capability under `WP-15 / BD-053`.
- **Disagree.** No full change rejected.

## Closed seams

- §20.4 binds the effect, custody phase and authoritative ticket event/revision to the same transition key in
  the movement and trip trace. The M1 control splits 60 dry st as 35 and 25 dry st with two durable movements.
- `SA-12` and `SA-13` add `--as-of` to the logistics and maintenance remedies. `SA-14` adds `--baseline`,
  `--candidate` and `--as-of` to the comparison remedy. `SA-15` adds `--window` to the cost-floor remedy.
- `SA-22` preserves the settlement state for a known unsettled transaction and directs unknown Sim commits to
  the original occurrence on the same cell.
- §§20.4 and 22.4 require matching directed scope, equipment, use, qualification and time evidence before a
  firm lane assessment. M1 routing exercises the matched control and both operand mismatches.

## Verification

- Checked the contract premises against §§10.4, 10.7, 17.4–17.8, 32.9, 33.5, 33.7 and 45.1–45.3, and against
  the registered work packages and beads. Recomputed the split residuals of 25 and 0 dry st, 40 dry st after
  settlement, and the referenced haul, credit, ratchet, exploit and terminal arithmetic with `python3 -I`.
- `python3 -I planning/tools/gen_registers.py planning/plan_parts` passed with 740 IDs across 19 parts and 0 problems.
- `python3 -I planning/tools/assemble_plan.py --draft --check` passed with 48 sections and 10 appendices.
- `python3 -I planning/tools/audit_surface.py` passed with 0 findings, including 0 P3B findings.
- Checked all 10 P3B gate headings, all 16 stage rows, all 9 exit fallback clauses and all seven seam statuses.
  `P3B.md` has 1,491 lines and a maximum width of 118 columns.
