# I7 — integration of the beads R1 PLAN-DEFECTs

Inputs: `planning/review/BEADS_R1_{A,B1,B2,C,D,E}.md`. The PLAN-DEFECT lists hold 72 entries (A 18, B1 8, B2 26,
C 16, D 2, E 2). After deduplication they form the 63 rows below. Each entry was checked against the plan parts and
against the beads (`br show <id> --json`).

- **Plan edits.** These are in `planning/plan_parts` only: P2, P3A, P3B, P3C, P4, P5, P6A, P6B, P7_lead, P8_lead,
  PH_lead and PI_lead. The parent made the edits outside P3A–P3C. A forked sub-integrator handled the P3A–P3C
  defects with the Edit tool and returned the cross-part text, which the parent applied.
- **Bead edits.** All bead changes went through br, with `RUST_LOG=error` and `--lock-timeout 60000`:
  - each text was fetched into the scratch directory and edited there;
  - it was written back with `br update <id> --description-file <file>` or
    `--acceptance-criteria "$(cat <file>)"`;
  - text was only ever appended, so no content was dropped;
  - no status was changed.

  Every updated bead was re-read and checked: its stored text equals the edited file, it starts with the original
  text, and its status is unchanged.
- **Other changes.** One edge was added: `br dep add fq-oqo fq-51t` (BD-024.02 → BD-048).
- **Not changed or run.** `plan_to_beads.py` was not changed, and `apply_beads.py` was not run.

## Decisions

| id(s) and source log | decision | plan fix (part:§) | beads updated |
|---|---|---|---|
| A-P1, C #2 (receipt-citing beads with no path to BD-013) | agree: L5 needs a verifier receipt; the rule fits better than edges that would serialize work | P8:§47 intro: L5 rule; BD-002/007/010/011/066 land code first and close on a BD-013 receipt; BD-013 entries are verification edges, named after the ";" inside WP-02–WP-04; BD-009/019/024/028/049/059 rows gain BD-013 | none (the five beads already carry the R1-A P1 sentence) |
| A-P2 (short pins) | agree: INV-SUB-4 needs reachable full commits | P6B:App F.1 rows and rule (mining `f3134cb295a874e7118b36f50a57fecc2605e91e`, networkx lift `16d42659c99c5dca6112ca64de8dd6a3c0365a6f`; FACT); P6A:§35.4 rows point to F.1; P6A:§37.4 volcert sentence uses the full mining commit | BD-001.02 |
| A-P3 (no core exit-2 code) | agree: exit 2 had no registered code or remedy | P2:§12.5 new FQUARRY-REF-492 (exit 2) row and DESIGN with *Why*, P2 PART-REGISTERS, §12.4 exit table, §8.6; PI:I.1 example, I.2 490–499 row; P5:§34.8; P8:§47 BD-002 | BD-002, BD-007, BD-024.02 |
| A-P4 (`forecast_lanes.toml` owner) | agree: owner named; BD-048, not BD-024.02, writes it, because the Day-1 roster binds the lanes | P8:§46.3, §47 BD-024 row (reads it; dep BD-048); PH:H.1 row | BD-024.02, plus edge fq-oqo → fq-51t |
| A-P5 (M0 read routes unwired) | agree: INV-SURF-11 needs reachable remedies | P8:§47 BD-024 title "CLI forms, M0 read routes and remedy validation" and done-when; §46.2 WP-07 scope and deps | none (BD-024.02 already wires them) |
| A-P6, A-C1 (no owner for `kernelctl`, `time`, `ids`, `registry`, `data_contract`) | agree: every core module needs one owning bead | P6A:§36.4 DESIGN module owners (BD-004, BD-007, BD-019, BD-036 keyed draws); P8:§46.2 WP-02 scope; §47 BD-004 (units, time, ids, kernelctl; +BD-005), BD-007, BD-036 rows | BD-007 (BD-004, BD-019.02 and BD-036 already reflect) |
| A-P7 (no M0 verb roster) | partial: the roster is stated as route families with their wiring beads, not as an id-by-id list | P5:§34.7 DESIGN M0 verb roster with *Why*; PH:H.1 scope row; P8:§47 BD-002 row | BD-002 |
| A-P8, C #15, C #16, B1 #8 (§47 omits edges in br) | agree: the edges are right | P8:§47 rows BD-004, 010, 019, 022, 023, 024, 027–037, 039, 041, 042, 049, 058, 059 (see "Dependency alignment") | none (br already holds the edges) |
| A-C2, B1 #6 (bootstrap list incomplete) | agree: BD-004 → BD-005 makes BD-005 bootstrap; the two clock beads also close on smoke logs | P8:§45.3 GATE-VERIFY-01 row, §46.3, §47 intro and BD-068 row: BD-001/003/004/005/006/008/017 plus the BD-018 capture and BD-048 | BD-005 (BD-068 and BD-068.01 already reflect) |
| A-C3 (rounding mode) | partial: mode named; the literal −$12,510.46 stays, because it is 13.309 × 940 at the printed rate, not the exact chain | P2:§9 ADR-CORE-02: half-even to the cent unless a registered authority policy prescribes another mode (FACT R4 §3.10; B8:339) | BD-005 |
| A-L1 (232/267 overlap) | agree | P2:§13.6 precedence prose with *Why*; P6B:§38.6 267 row | BD-008 |
| A-L2 (replay overflow code) | partial: the existing 104 fits, so no new code | P2:§13.7 version controls: overflow → 104 (exit 3), quota → 237 | BD-058 |
| A-RT-1 (two beads on one stage key) | agree: took the per-bead sub-roster option | P8:§45.3 DESIGN shared-row rule with *Why* (INT-AS-001, GATE-FCST-01, GATE-TWIN-DEC-01) | BD-020 (BD-010, BD-011 and BD-048 already reflect) |
| A-RT-2 (required/optional rows) | agree | P6A:§35.7 DESIGN classification with *Why* | BD-066 |
| A-RT-3 (deadline abort code) | agree: extended 532 | P6A:§35.6 532 row and PART-REGISTERS | BD-011 |
| A-RT-4 (GATE-SEAL-01 channels) | agree | P5:§32.9 Seal: six channels, 6 × 20 = 120 pairs | BD-012 (note; it already lists them) |
| A-RT-5 (host-import code) | partial: existing 601 `ConfirmationIneligible` covers it, so no new code | P5:§32.7 601 row, §32.9 Seal, PART-REGISTERS | BD-012 |
| B1 #1, B1 #2 (BD-018/019 rows) | agree | P8:§47 BD-018 row (BD-013; capture needs none; BD-019 adopts), BD-019 row (+BD-007, BD-013); §46.3 | BD-018 |
| B1 #3 (group ids ≠ App E ids) | agree | P6B:§38.8 DESIGN group-to-endpoint table with *Why* | BD-018 (note; BD-018.01 carries the table) |
| B1 #4 (MVC-0 vs priority table) | agree | P6B:§38.8 MVC-0 cell reworded ("plus `sc.scdot_qpl2`, `ia.dot_t203`, `atri.costs`, T3 facts only") | none |
| B1 #5 (FCST-01 negatives differ) | agree | P2:§11.7 and P6B:§38.9 carry one 7/7 list; archive recovery is a separate control outside it | BD-020 |
| B1 #7 (rider gate vs FA fixtures) | agree: took the say-so option, with no edge | P6B:App F.1: owner-run local deterministic runs before GATE-LIC-01; GATE-LIC-01 re-check; withdrawal; *Why* | BD-016, BD-019.01 |
| B2 #1 (WALL-01 16 fixtures) | partial (fork): roster registered in the trust root, not tabled | P3B:§21.8 | none (BD-022 W01–W16) |
| B2 #2 (GYM-03 M0 applicability) | partial: code named; per-probe tags frozen in the trust root by BD-023, not tabled | P5:§32.9 Exploit denominators: applicability frozen; disabled class → 608 (exit 8) | none (BD-023 already) |
| B2 #3 (M0 duplicate-slot control) | agree | P6A:§36.7 GATE-SCOPE-01: GATE-PLANT-01 receipt in both slots, GATE-TALLY-01 held omitted (exit 8) | none (BD-067 already) |
| B2 #4, D #2 (collection code after the measured cut; M1 drivers) | agree | P8:§46.3 DESIGN: BD-068.01 before BD-067 at M0; BD-064 commits M1 drivers before measuring; *Why*; §47 BD-067 row and split sentence | none (BD-068.01, BD-067, BD-064 already) |
| B2 #5 (what a collector cites) | agree | P8:§46.3 DESIGN (collector closes on its signed receipt; assembler is its independent check; failure holds the exit and reruns); §47 BD-068 row | none (BD-068, BD-025 already) |
| B2 #6 (VERIFY-04 roster KA/KAT only) | agree | P7:§41.2 GATE-VERIFY-04 (all 15 batteries, non-KA cases listed, *Why*); P8:§45.3 row, §47 BD-057 row | BD-057 |
| B2 #7 (TX tie) | agree (fork) | P3C:§25.8 | none (BD-021.01) |
| B2 #8 (§25.8 cites only B8) | partial (fork): per-case input rule rather than a column | P3C:§25.8 | none (BD-021.01) |
| B2 #9 (§16.8 stage tags) | agree (fork) | P3A:§16.8 | none (BD-021.05) |
| B2 #10, C #10 (rank-1 split code) | agree (fork) | P3A:§16.8 fixture 2 → 833/4; fixture 8 → 117/3 | none (BD-021.05) |
| B2 #11 (§15.8 codes) | agree (fork) | P3A:§15.8 815/818/117/817 | none (BD-021.04) |
| B2 #12 (TALLY null law) | agree (fork) | P3A:§17.8 χ̄² = ½χ²₁ + ½χ²₂, p = 0.569104 | BD-021.06 (fork) |
| B2 #13 (MATDB swapped mapping in the 5/5) | agree (fork) | P3A:§18.8; P6A:§37.7 (cross-part) | none (BD-021.08) |
| B2 #14 (MATDB M0 positive) | agree (fork) | P3A:§18.8; P6A:§37.7 (cross-part) | none (BD-021.08) |
| B2 #15 (MATDB M0 readback) | agree (fork) | P3A:§18.8; P6A:§37.7 (cross-part) | none (BD-021.08) |
| B2 #16 (ss.pdf anchor) | agree (fork) | P3A:§18.3; P6B:App E `wa.wsdot` (cross-part) | none (BD-021.07) |
| B2 #17 (HAUL 24 roster) | partial (fork): categories plus trust-root registration | P3B:§20.8 | none (BD-021.09) |
| B2 #18 (DISP-01, MKT-02 outcomes) | agree (fork) | P3B:§20.8, §21.8 | none (BD-021.10, .11) |
| B2 #19 (LOGI-02 families) | partial (fork): mapped synonyms plus registration | P3B:§22.8 | none (BD-021.13) |
| B2 #20 (LOGI-02 gap boundary) | agree (fork) | P3B:§22.8 | none (BD-021.13) |
| B2 #21 (KA-AGG-06/38 values) | agree (fork) | P3B:§22.8 | none (BD-021.12) |
| B2 #22 (50 H-RAYON ids unlisted) | partial: the registry file is named; the ids are chosen by the battery (B1:374 names none) | P6A:§35.7 DESIGN `h-rayon-roster.toml` in the trust root | BD-021.15 |
| B2 #23 (no tolerance vs SciPy) | agree | P6A:§35.7 DESIGN tolerance by output class with arithmetic (both sides round to the printed figure: 0.551135 allows ≤ 1e-6) and *Why* | BD-021.15 |
| B2 #24 (TWIN-01 roster) | partial: roster rule and fixture contents stated; inputs stay with the battery's derivations | P4:§28.8 DESIGN 20-case roster (15 + 5) with *Why* | BD-021.14 |
| B2 #25 (PA unit label) | agree | P6B:§38.3 ADR-DATA-05 duplicate-candidate text and §38.9 control (6): "source tons" | BD-021.14 (note) |
| B2 #26 (ADJ-E1-42 controls) | agree | P6A:§35.7 DESIGN result/refusal/draw/cost mapping; "serial reference retained" | BD-021.15 (note) |
| C #1 (`DepositDomainId` placement) | agree (fork) | P3A:§14.4 | none (BD-027.02, BD-030.01/.03) |
| C #3 (`LiftRecord` needs bundle digest) | agree: took the `Option` option; an edge to BD-057 would wait on all 15 batteries | P6A:§35.4 and §37.4 `plan_evidence_bundle: Option<Digest>` and DESIGN with *Why* | BD-026, BD-001.02 |
| C #4 (`ConditionalPromise` owner) | agree (fork) | P3A:§18.3; P3B:§20.4 | BD-035 (fork) |
| C #5 (WLS oracle) | agree | P7:§40.4 V4 row: SciPy is the oracle; `fmine-recon` is a bounded cross-check owned by BD-029 | BD-029 |
| C #6 (survey inputs) | agree (fork) | P3A:§17.4; P6A:§37.4 volcert (cross-part) | BD-029 (fork) |
| C #7 (WP-14 omits WP-28) | agree | P8:§46.2 WP-14 deps +WP-28; §47 BD-030 +BD-049 | none (edge exists) |
| C #8 (calendar replay owner) | agree (fork) | P3A:§16.3/16.4/INV-PLANT-4; P3B:§22.4; P8:§46.2 WP-14 scope, §47 BD-031 done-when (cross-part) | BD-031 (fork) |
| C #9 (PLANT-02 tiers) | agree (fork) | P3A:§16.8 | BD-033.01 (fork) |
| C #11 (KA-AGG-22 code) | agree (fork) | P3B:§20.8 443 vs 442 | none (BD-061) |
| C #12 (DISP-01 trace owner) | agree (fork) | P3B:§20.8 | none (BD-035) |
| C #13 (MKT-01 M1 cycle) | agree (fork) | P3B:§21.8 | none (BD-035.02) |
| C #14 (adversarial count) | agree | P5:§33.9 obligation negatives: §23.8's six, incl. operator change under MSGP | none (BD-049.03 already lists six) |
| D #1 (G-COMMITMENT-1 code) | agree | P2:§13.6 new FQUARRY-REF-239 (exit 8) row, PART-REGISTERS, INV-LEDGER-5, §13.4 scheme, §13.6 prose | BD-060, BD-007 |
| E #1 (BD-045 done-when) | agree | P8:§47 BD-045 done-when adds the M1 slices (BD-055) and cockpit v0 (BD-063) | none (BD-045 already) |
| E #2 (KILL-PROG-STUDY M4 input) | agree | P8:§45.4 M4 row adds the KILL-PROG-STUDY check on the GATE-STUDY-01 M3 disposition | none (BD-047 already) |

### Dependency alignment (§47 vs br)

- **Method.** All 140 beads were dumped with `br show --json`, with polish children collapsed into their parents.
  The result was compared with `plan_to_beads.py` output.
- **Rows aligned.** These rows now carry every br edge the polishers added: BD-004, 009, 010, 018, 019, 022, 023,
  024, 027, 028, 029, 030, 031, 032, 033, 034, 035, 036, 037, 039, 041, 042, 049, 058 and 059.
- **Edges named only after the ";".** Some edges in WP-02 to WP-04 are named after the ";" in the deps column, so
  they induce no work-package edge or cycle:
  - BD-002 → BD-017;
  - BD-009 → BD-013;
  - BD-059 → BD-013.

  As parsed edges, these three would create the WP cycles WP-01↔WP-02 and WP-03↔WP-06.
- **New WP-06 dependencies.** WP-07, WP-08 and WP-28 now declare WP-06 for the stage receipt.
- **New package dependencies in §46.2.** These were added so the induced edges are declared:
  - WP-07: WP-03, WP-04, WP-09;
  - WP-10: WP-08;
  - WP-12: WP-13, WP-28;
  - WP-14: WP-28;
  - WP-16: WP-07, WP-09.
- **Polish splits.** A §47 sentence lists the 16 beads split in polishing (32 children). It also names the two edges
  that no table row carries: BD-067 → BD-068.01 and BD-033's GATE-PLANT-02 child → BD-036.
- **BD-021 children.** A §47 sentence records the polish refinements of the generator's BD-021 child table: .04,
  .07, .08 and .09 dropped BD-005, and .08 waits on BD-015.
- **Remaining compare differences.** Each one is documented in §47:
  - BD-002, 009 and 059: their after-";" edges;
  - BD-021.04, .07, .08 and .09: the hard-coded child table;
  - BD-032 and 042: they point at the BD-021.05 and .01 children;
  - BD-033: it reaches BD-032 through BD-031, and its child depends on BD-036;
  - BD-067: its edge runs through BD-068.01.

## Tool results

All checks were run from `planning/` with `python3 -I`, after the last edit.

- `tools/gen_registers.py plan_parts`: `parts=19 ids=965 problems=0` (the baseline had 963 ids; +2 are
  FQUARRY-REF-239 and FQUARRY-REF-492; FQUARRY=143).
- `tools/plan_to_beads.py plan_parts <scratch>/gen`: exit 0, `beads=108 stage_rows=165 wps=38 edges=444`. It prints
  one note, which was already there before this pass: `WP-22->WP-31 (BD-045.03->BD-056); WP-24->WP-19
  (BD-045.05->BD-063)`. Both come from provisional M2 children.
- `tools/audit_fallbacks.py plan_parts`: `exit_stages=93 findings=0`.
- `tools/audit_surface.py --parts plan_parts`: `commands=456 refusal_entries=757 findings=0 structural=0 major=0`.
- `tools/check_adr_rationale.py plan_parts`: `ADRs=164 flagged=0`.
- `tools/reflow.py <part> --check`:
  - 0 flagged: P2, P3B, P5, P7_lead, P8_lead, PH_lead and PI_lead.
  - Pre-existing blocks only:
    - P3A 9 (the fork touched none of them);
    - P3C 2;
    - P4 5, at the same blocks as the baseline, shifted 7 lines;
    - P6A 1, the baseline block at line 212, now at 218;
    - P6B 3, the baseline blocks at 154 and at 935/947, now at 954/966.
  - The baseline P6B block at 177 contained an edited line and was reflowed.
  - Every other touched block was reflowed with reflow.py's own algorithm, applied to that block only.
- `tools/assemble_plan.py`: wrote `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`; `sections=48 appendices=10
  missing=[]`.
- `br dep cycles`: `✓ No dependency cycles detected.`

## Beads updated (24)

- **Updated by the parent (20).** All are additive: an "I7" description section, plus acceptance items where a check
  changed.
  - BD-001.02 fq-9fw
  - BD-002 fq-hxk
  - BD-005 fq-4qv
  - BD-007 fq-ue0
  - BD-008 fq-q4m
  - BD-011 fq-f23
  - BD-012 fq-2su
  - BD-016 fq-wic
  - BD-018 fq-9v7
  - BD-019.01 fq-eig
  - BD-020 fq-fys
  - BD-021.14 fq-gwx
  - BD-021.15 fq-qe9
  - BD-024.02 fq-oqo (plus the edge to BD-048 fq-51t)
  - BD-026 fq-tl7
  - BD-029 fq-sz0
  - BD-057 fq-34p
  - BD-058 fq-oxn
  - BD-060 fq-ts6
  - BD-066 fq-ohm
- **Updated by the fork (5).**
  - BD-021.06 fq-caz
  - BD-033.01 fq-byi
  - BD-035 fq-j8c
  - BD-031 fq-e4j
  - BD-029 fq-sz0 (also in the parent's list)

## AGENTS.md changes recommended (not made)

- **Pins (line 311).**
  - Change `franken_mining | Lift and Pattern at f3134cb2` to the full commit
    `f3134cb295a874e7118b36f50a57fecc2605e91e`.
  - Add a row: `franken_networkx | simplex lift at 16d42659c99c5dca6112ca64de8dd6a3c0365a6f; oracle =0.4.1`.
- **Exit codes (line 489).** Change "2 usage" to "2 usage (FQUARRY-REF-492; FA caller input FQUARRY-REF-501)".
- **Order of work (lines 619–624).**
  - Change "BD-018 has none to start" to "BD-018's capture child BD-018.01 has none to start; BD-018 waits on BD-013
    for the GATE-DATA-02 receipt".
  - Change "BD-018 (Week-1 capture)" to "BD-018.01 (Week-1 capture)".
  - Say that BD-048 and BD-018.01 close on smoke logs like the bootstrap beads BD-001/003/004/005/006/008/017.
  - Say that BD-002/007/010/011/066 close on a BD-013 receipt without a blocking edge (§47).

## Notes outside this pass's edit scope

- **Evidence row for `ss.pdf`.** The WSDOT `ss.pdf` locator (B2:512) was added to the App E `wa.wsdot` row and
  marked as not fetched. The fork proposed a DIGEST-EXT/MOR_CASE evidence row on the next free E-number. That row
  belongs to the evidence register, which is not a plan part, and its access date needs a network fetch; neither was
  done here.
- **No change to `plan_to_beads.py`.** No hard-coded table failed. Its BD-021 child table still gives BD-005 to
  .04, .07, .08 and .09 and omits .08 → BD-015. §47 records the refinement, and the generator is not used to
  rewrite beads.
- **R1-C note on `registries/lifts.toml` at M0.** No M0 kernel draws. P6A §36.4 now gives the keyed draw boundary
  and the Philox mapping pin to BD-036 at M1, on BD-026's lift registry. The M0 `kernelctl` types (BD-004) carry the
  fields only.

INTEGRATE BEADS-R1 DEFECTS DONE accepted=52 partial=11 rejected=0 beads_updated=24
