# I3 — lead integration of R3-cod_4 into P01, P7, P8 and PD

Review: `planning/review/R3_cod_4_on_P01-P7-P8-PD.md` (11 changes). Integrator: lead operator. Reviewer cod_4 did
not author or integrate these parts. Backups are in the session scratchpad as `*.pre-r3cod4.md`, and the
pre-change generator is `plan_to_beads.pre-r3cod4.py`.

Premises checked:
- The home kill definitions behind every retagged §45.3 fallback (KILL-SUB-RUNTIME, KILL-TALLY-COV,
  KILL-BLAST-FRAG, KILL-PLANT-PROMOTE, KILL-MAINT-PROMOTE, KILL-DISP-SERVICE, KILL-WEDGE-DISC, KILL-PROG-LIC,
  KILL-PROG-MATDB, KILL-FA-BRIDGE).
- `MOR_CASE.md`: 983 distinct E-ids in table rows.
- `planning/research/` holds nine reports (R6 is split into R6a and R6b).
- B5 L68: S&G n = 113, p10/p90 3.8/28.6 st/h, 7.5×.
- B6 L132–139: 51 of 284 rows, 34.04 % of tons, 40.90 % under the fixed national prior.
- P3A §16.8 item 3 already carries X5's 21.12 and 52.44 m³/h open water balances.
- P01 L1 counts 59 crates planned before code; the old "forty crates" was wrong.
- PLAN_SPINE §S1 gives the `fquarry-` rationale (an `fa*` prefix would be ambiguous next to the FA binaries).
- Arithmetic, recomputed:
  - 2 × 4,096 × 60 × .0569 / 12 / 60 = 38.84 min.
  - The .1569 / 8 case gives 160.67 min.
  - 7,200 × $71.57 = $515,304.

How it was applied:
- `merge_review_diff.py` merged all eleven changes. It had applied every diff block to whichever part it was given,
  whatever the `+++ b/<path>` header said. It now skips hunks aimed at another file. The one polluted P8 write was
  restored from backup before the clean run.
- Four P8 hunks missed because R2 had refined their scope cells. They were applied by hand.
- Ragged lines left by the diffs were rejoined with the new `reflow.py --ragged 80`, which leaves deliberate breaks
  before a command span alone.

| Change | Decision | What was done or why not |
|---|---|---|
| R3-cod_4-01 core wedge exits | agree | M1 retags applied: INT-AS-001, TALLY-01, BLAST-01, PLANT-02, MAINT-01, DISP-01 and GYM-02. Applied the M0 INT-AS-001 narrow, the §45.2 M1 cell, the §45.4 M1 row, the WP-17 SEAL-01 stage and the BD-035/BD-037 done-when cells. Every kill named as containment matches its home trigger. |
| R3-cod_4-02 licence, data, forecast, matdb, verifier and FA rows | agree | AUTH-04 and LIC-01 now move the date. DATA-02 and MATDB-01 M0/M1 are mixed. FCST-01 needs the original tape and a verified disposition per due row, which corrects my R2 `narrow:` tag (the disposition is part of the P2 pass rule). VERIFY-03 and FA-01 M1 narrow by withholding. P7 GATE-VERIFY-03 and BD-016/BD-042 were updated to match. |
| R3-cod_4-03 safety wording, M4, twin, field and card rows | agree | §45.1 now names failed field-boundary and licence proofs as safety failures. M4 cells require an exact-scope desk or company receipt. TWIN-02/-07, AUTH-05, AUTH-06, the WP-24 card row and §46.2 were retagged. The matching home edits are SEAMS_OPEN rows, because cod_1 (P3C) and cod_4 (P4) have those parts open: P3C §24.8, §27.8 card, §27.8 AUTH-06; P4 §28.8 TWIN-02, §31.8 TWIN-07. |
| R3-cod_4-04 Why lines, wording and normalization, bootstrap logging | agree (extended) | Why lines added to §45.1. `none: date moves` became `date moves` in P8 (3 rows by hand) and in four P3A prose mentions. The bead doctrine string was updated to match. P7 ADR-VERIFY-05 bootstrap writer, the GATE-VERIFY-01 wording, the §46.1/§46.3/§47 intros and BD-025/044/045 cells applied. The generator now emits the standalone-log line for the six beads BD-017 or BD-013 depend on (BD-001/003/004/006/008/017). It also writes the done-when line by treatment: exit rows cite `Pass` or the admitted `narrow:` receipt; capability and monitor rows cite `Pass`/`Pending`/`Ineligible`/`Fail`. |
| R3-cod_4-05 consumer and fixture edges | agree | GATE-GEO-04 is split into M0 artifact (WP-08/BD-052) and M1 routing-consumer readback (WP-15/BD-053, new bead after BD-052 and BD-034). The real consumers now depend on BD-021 and are retargeted to their own batteries: BD-027 → .07, BD-029 → .06/.15, BD-030 → .03/.04, BD-031 → .05/.15, BD-035 → .10/.11. M2–M4 epics now name the recurring WP-01/WP-06 exits and WP-20's TWIN-DEC-01. P2 §10.7 already says BD-052/BD-053. The P6B wording is a seam row. |
| R3-cod_4-06 wet-process proof | agree | Added capability stages of GATE-PLANT-01: the M2 FA-1 T0 recipe (WP-21/BD-045) and the M3 FA-3 mode-by-mode wash closure (WP-25/BD-046). Both are independent of fidelity promotion. P3A §16.8 already names both, so no home edit is needed. |
| R3-cod_4-07 value bases and arithmetic | agree | Applied the 983-row index and nine reports, plus MCS vs MIS vintages and E959's projected value. Portable-flag counts now have their numerators. B5's S&G p10/p90 is stated. B6 is restated as a retrospective diagnostic with its 40.90 % prior comparator. Also applied: C033's per-mile basis, the three B4 dispatch rates, C034 as an assumed scenario, whole shipping days 13/49, and the 2.85e−14 tph Whiten bound. |
| R3-cod_4-08 computed characteristics and verifier semantics | agree | INV-VERIFY-1 and the method row now say "qualifying `Pass`" (ADJ-R1-3). The FA working-tree note no longer cites a path count, which drifts and does not prove the binary's commit. V5 now has 20 named M0 regressions and 59 per applicable case. The α cap is registered. Plant-tier compute is labelled a sizing sensitivity with its formula. |
| R3-cod_4-09 math appendix preconditions | agree | WLS closure is required on the accepted state, not at every iterate. The campaign LP uses fixed lot shares and a constrained sink. The regret set is the eligible policy set on the same information basis. EVSI now carries its separability premise and the X7 $1.76M vs $2.40M example. The 26 CFR 1.611-2(a) cash/accrual unit rule is in, with Why lines. |
| R3-cod_4-10 rationales | agree | Why lines added to the thesis resolutions, change control, scope, rollout, program kills, the OPEN defaults (§44.2) and §45.4. The account-switch rationale is marked [U]. §1.3's directional claim now uses §31's certified bound and materiality margin. |
| R3-cod_4-11 complete gate contract in bead bodies | agree (implemented) | `plan_to_beads.py`: for the 23 gates defined by a home table row (§§28.8, 32.9, 33.9, 34.8, 35.7, 38.9), the body now quotes the complete home gate subsection, once per bead. Content probes fail generation if BD-043 lacks the §34.8 task budget or BD-041 lacks the §32.9 seal criteria (both present). `assemble_plan.py` now rejects an exit fallback that is not `date moves…`, `narrow:` or mixed, and any `narrow:` on a §45.1 non-waivable gate. That list is parsed from §45.1 itself. A scratch negative control fired both checks (a bare `KILL-GYM-X` fallback, a narrowed LEDGER-02). |

Results after integration:
- `gen_registers` problems=0.
- `assemble_plan --check` clean, 11,824 lines.
- `plan_to_beads`: beads=68, stage_rows=128, wps=29, edges=198, no sinks besides BD-047, no WP-owner or cycle
  diagnostics. This matches cod_4's scratch prediction.
- `audit_surface`: 5 findings, all in P3B and all already open SEAMS rows (SA-12–15, SA-22) for P3B's R3
  integrator.

**Wholeheartedly agree:** 01, 02, 03, 05, 06, 07, 08, 09, 10, 11. 06 and 11 found real gaps:
- No stage bound the wet-recipe proof, and fidelity alone cannot close an open water balance.
- Table-defined gates reached implementers without their criteria.

**Somewhat agree:** 04. The change was right but incomplete: the normalization also had to reach P3A and the
generator's doctrine text, and the bootstrap rule needed generator support.

**Disagree:** none.
