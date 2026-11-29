# R2 — agy_1 review of P01_lead, P7_lead, P8_lead and PD_lead

Reviewed files: `planning/plan_parts/P01_lead.md` (§§0–7), `planning/plan_parts/P7_lead.md` (§§40–44),
`planning/plan_parts/P8_lead.md` (§§45–47) and `planning/plan_parts/PD_lead.md` (Appendix D). Round 1
(`planning/review/R1_cod_4_on_P01-P7-P8-PD.md`, integrated in `planning/review/I1_lead_P01-P7-P8-PD.md`) and
rulings `ADJ-R1-1..3` (`planning/brenner/analyses/ADJ_lead_X1-X8.md` §12) were respected and not re-proposed.

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-agy_1-01 | P8_lead:§45.1, §45.3 | correctness | structural | Resolve §45.1 exit-fallback contradiction; mark hard-stop `date moves` vs scope-narrowing `narrow:` on every `exit` row (incl. GATE-GYM-01) |
| R2-agy_1-02 | P8_lead:§45.3, §46.2, §47 | seam | structural | Stage unstaged INT-NUM-001 and missing home-defined stages (GATE-SEAL-01 M1, GATE-AUTH-05 M2–M3, WP-24, GATE-SCOPE-01 M2–M4, GATE-VERIFY-02/03); align GATE-TWIN-DEC-01 M3 bead |
| R2-agy_1-03 | P8_lead:§45.3, §46.2, §46.3, §47 | implementability | structural | Eliminate five induced WP-level cycles (BD-035/WP-15, BD-017/WP-02, WP-06→WP-04), wire BD-019 to BD-008, fix WP-25 crate/WP-09 dep, align §46.3 with BD-044/BD-045 |
| R2-agy_1-04 | P01_lead:§4.2 | seam | major | Split J2 into `fquarry plant evaluate-slate` (`JointSlate`) and `fquarry campaign plan` (LP constraints and one-sided duals); name J1's two §32.8 read verbs |
| R2-agy_1-05 | P01_lead:§2.2, §6.3, §7 | correctness | major | Fix §2.2 Energy arithmetic ($0.26/st × 2 Mst ≠ $0.50M/yr), add C040 marginal-cost basis, sync §6.3 M2–M4 with §45.2–§45.3, replace unregistered ADR-NAME-01 |
| R2-agy_1-06 | PD_lead:§D.3; P7_lead:§40–43; P8_lead:§47 | correctness | minor | Fix broken ruling ID `ADJ-X5` → `ADJ-X1-6` in PD D.3 and normalize `KAT-04`/`KAT-16` shorthands to registered `KAT-AGG-04`/`KAT-AGG-16` |

## Changes

### R2-agy_1-01 — Resolve §45.1 exit-fallback contradiction and make every `exit` fallback honest

`P8_lead.md` §45.1 currently contradicts itself on exit-stage failure: L7 says *"Every `exit` stage must pass"*,
while L15–16 says *"The date moves only when an `exit` stage has neither passing evidence nor an admitted
fallback."* Meanwhile, 45 of the 63 `exit` rows in §45.3 populate `"Fallback on failure"` with a kill ID or
short phrase without distinguishing **hard stops that move the milestone date** from **scope-narrowing fallbacks
that allow a milestone to close on a narrowed receipt** (`ADJ-R1-2`).

That ambiguity creates concrete honesty loopholes:
- **GATE-GYM-01 (M1 `exit`, L109)** — the signed six-link wedge trace that is M1's entire theme in §45.2 —
  lists `discovery only`. Under L15–16, M1 could exit without the six-link trace.
- **Safety, isolation, allowlist and integrity predicates** named in §45.1 L16–17 (`GATE-SCOPE-01`,
  `GATE-CORE-01`, `GATE-CLAIM-01`, `GATE-LEDGER-01/02`, `GATE-SEAL-01`, `GATE-SURF-01` M0, `GATE-SURF-02`,
  `GATE-DATA-01`, `GATE-DATA-03`, `GATE-WALL-01`, `GATE-GYM-03` M0/M1, `GATE-GYM-05`, `GATE-AUTH-01/03`,
  `GATE-HAUL-01` M1, `GATE-TALLY-01` M1) list kills (`KILL-SCOPE-1`, `KILL-GYM-SEAL`, `KILL-SURF-WIRE`,
  `KILL-DATA-LIC`, `KILL-WALL-LEAK`, `KILL-AUTH-1/3`, `KILL-LEDGER-1`, `block claim`) whose home definitions
  halt or quarantine rather than closing the milestone.
- Mixed-mode rows (`GATE-STACK-USE-01`, `GATE-LIC-01`, `GATE-FCST-01`, `GATE-BLAST-01` M1, `GATE-MAINT-01`,
  `GATE-DISP-01` M1, `GATE-ROBOT-01`, `GATE-TWIN-07` M1/M2, `GATE-AUTH-05` M2) allow scope narrowing only on
  their non-safety failure mode (e.g., optional Consume rows, unresolved `OPEN-LIC-1` rider, generator omission)
  while a safety/leak/chronology/custody failure must move the date.

Prefixing every non-`none` `exit` fallback with `date moves (...)` or `narrow: ...` (and fixing §45.1 to define
both tags) closes every loophole while preserving all genuine scope-narrowing fallbacks (`ADJ-P-2`,
`KILL-SUB-RUNTIME`, `KILL-PROG-LIC`, `KILL-PROG-MATDB`, `KILL-FA-BRIDGE`, `KILL-WEDGE-DISC`, `desk tier`).
Integration note: apply `R2-agy_1-01`, `R2-agy_1-02`, and `R2-agy_1-03` in order on `P8_lead.md` (the three
diffs are each anchored cleanly against the current file on disk).

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -2,19 +2,24 @@
 
 ### 45.1 Doctrine
 
-A milestone receipt binds four things: the exact registered exit scope (the `exit` rows of §45.3 for that milestone),
-the build it ran on, the independent verdict for each stage (GATE-VERIFY-01), and the crate and verb allowlists for
-that milestone (GATE-SCOPE-01). Every `exit` stage must pass. Months are TARGET: when scope and date conflict, the
-scope stays fixed and the date moves.
+A milestone receipt binds four things: the exact registered exit scope (the `exit` rows of §45.3 claimed at that
+milestone), the build it ran on, the independent verdict for each stage (GATE-VERIFY-01), and the crate and verb
+allowlists for that milestone (GATE-SCOPE-01). Months are TARGET: when scope and date conflict, the scope stays fixed
+and the date moves.
+
+Every `exit` stage must pass, unless §45.3 marks it `narrow:` to admit a pre-named scope-narrowing fallback receipt.
+Rows marked `none: date moves`, `milestone unmet` or `date moves (...)` have no milestone-closing fallback: any named
+kill is the containment action while the milestone stays open and the date moves. Safety, isolation, integrity,
+allowlist and core wedge-trace predicates (including GATE-SCOPE-01, GATE-SEAL-01, GATE-SURF-02, GATE-WALL-01,
+GATE-DATA-01, GATE-AUTH-01/03, GATE-LEDGER-01/02, GATE-GYM-01 and GATE-GYM-03) never close a milestone on a fallback;
+they apply to every admitted path at every milestone.
 
 Flagships and other capabilities are reported separately, each through its own typed acceptance receipt (ADJ-X2-6).
-A `capability` stage that fails withholds only that capability. Where §45.3 names a fallback, the fallback needs its
-own independent receipt, and it narrows the admitted scope. It never turns the failed stage into a pass: the original
-verdict is kept, and the capability is marked `Pending` or withheld. A `monitor` stage reports and never blocks, and
-it never counts as a pass. A stage that reports `Pending` (its information target not reached) is not a failure, but
-it is not a pass either. The date moves only when an `exit` stage has neither passing evidence nor an admitted
-fallback. Safety and isolation predicates (GATE-SEAL-01, GATE-SURF-02, GATE-AUTH-05, the wall and licence gates) apply
-to every admitted path at every milestone.
+A `capability` stage that fails withholds only that capability. Where §45.3 marks a fallback (`narrow:` on an `exit`
+row, or a fallback on a `capability` row), the fallback needs its own independent receipt and narrows admitted scope.
+It never turns the failed stage into a pass: the original verdict is kept, and the affected capability is marked
+`Pending` or withheld (ADJ-R1-2). A `monitor` stage reports and never blocks, and never counts as a pass. A `Pending`
+stage (information target not reached) is neither a failure nor a pass.
 
 ### 45.2 Milestone table
 
@@ -46,84 +51,84 @@
 
 | Milestone | Gate | Stage and scope | Treatment | WP | Bead | Fallback on failure |
 |---|---|---|---|---|---|---|
-| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope | exit | WP-01 | BD-001 | KILL-SCOPE-1 |
-| M0 | GATE-SUB-STABLE-01 | slim+process stable on both native targets, or recorded nightly fallback (ADJ-P-2) | exit | WP-01 | BD-001 | recorded fallback, scoped |
-| M0 | GATE-STACK-USE-01 | every Consume row admitted at M0; then each row and target change | exit | WP-01 | BD-001 | row not admitted |
-| M0 | GATE-CORE-01 | conversion, moisture 24 + 1 = 25 st, ASP, calendar and time-cut fixtures | exit | WP-02 | BD-004 | KILL-CORE-1 |
-| M0 | GATE-CLAIM-01 | world × family × absence matrix with positive controls | exit | WP-02 | BD-006 | KILL-CLAIM-1 |
-| M0 | GATE-LEDGER-01 | fixture: one business effect through interruption and retry | exit | WP-03 | BD-008 | KILL-LEDGER-1 |
-| M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | local replay and historical lane |
-| M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | KILL-SUB-RUNTIME |
-| M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | KILL-GYM-SEAL |
+| M0 | GATE-SCOPE-01 | exact M0 membership: 7 main plus `xtask`, ≤ 2 ingest, verb scope | exit | WP-01 | BD-001 | date moves (KILL-SCOPE-1) |
+| M0 | GATE-SUB-STABLE-01 | slim+process stable on both native targets, or recorded nightly fallback (ADJ-P-2) | exit | WP-01 | BD-001 | narrow: recorded nightly fallback (ADJ-P-2) |
+| M0 | GATE-STACK-USE-01 | every Consume row admitted at M0; then each row and target change | exit | WP-01 | BD-001 | date moves on required rows; narrow: optional row not admitted |
+| M0 | GATE-CORE-01 | conversion, moisture 24 + 1 = 25 st, ASP, calendar and time-cut fixtures | exit | WP-02 | BD-004 | date moves (KILL-CORE-1) |
+| M0 | GATE-CLAIM-01 | world × family × absence matrix with positive controls | exit | WP-02 | BD-006 | date moves (KILL-CLAIM-1) |
+| M0 | GATE-LEDGER-01 | fixture: one business effect through interruption and retry | exit | WP-03 | BD-008 | date moves (KILL-LEDGER-1) |
+| M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | narrow: local replay and historical lane |
+| M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: KILL-SUB-RUNTIME (std supervision, absent integration) |
+| M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
 | M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | milestone unmet |
 | M0 | GATE-VERIFY-02 | lint: every stage has a roster or design; every FACT has an anchor | exit | WP-06 | BD-014 | milestone unmet |
 | M0 | GATE-VERIFY-03 | pin-build conformance harness; `UNPINNED` builds ineligible | exit | WP-06 | BD-015 | milestone unmet |
-| M0 | GATE-SURF-01 | CLI projection and recovery-template parity | exit | WP-07 | BD-024 | KILL-SURF-WIRE |
-| M0 | GATE-SURF-02 | envelope fixture: 9/9 exit classes, false-only flags, 3/3 malformed envelopes | exit | WP-07 | BD-024 | KILL-SURF-WIRE |
-| M0 | GATE-LIC-01 | resolved LICENSE bytes per target and a signed RiderDisposition | exit | WP-08 | BD-019 | KILL-PROG-LIC |
-| M0 | GATE-DATA-01 | every registered F.4 licence, confidentiality and quarantine control | exit | WP-08 | BD-019 | KILL-DATA-LIC |
-| M0 | GATE-DATA-02 | Week-2 audit of the Week-1 priority capture: a receipt per endpoint | exit | WP-08 | BD-018 | hold affected lanes |
-| M0 | GATE-DATA-03 | MVC-0 compile in ≤ 2 ingest crates, zero drop, disjoint ancestors | exit | WP-08 | BD-019 | KILL-DATA-EROSION |
-| M0 | GATE-FCST-01 | Day-1 witnessed roster, then exact-byte import and chronology negatives | exit | WP-09 | BD-048, BD-020 | opportunity marked under §11 |
+| M0 | GATE-SURF-01 | CLI projection and recovery-template parity | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
+| M0 | GATE-SURF-02 | envelope fixture: 9/9 exit classes, false-only flags, 3/3 malformed envelopes | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
+| M0 | GATE-LIC-01 | resolved LICENSE bytes per target and a signed RiderDisposition | exit | WP-08 | BD-019 | date moves on LICENSE mismatch; narrow: KILL-PROG-LIC (permitted agents) |
+| M0 | GATE-DATA-01 | every registered F.4 licence, confidentiality and quarantine control | exit | WP-08 | BD-019 | date moves (KILL-DATA-LIC) |
+| M0 | GATE-DATA-02 | Week-2 audit of the Week-1 priority capture: a receipt per endpoint | exit | WP-08 | BD-018 | narrow: hold affected lanes with per-endpoint receipts |
+| M0 | GATE-DATA-03 | MVC-0 compile in ≤ 2 ingest crates, zero drop, disjoint ancestors | exit | WP-08 | BD-019 | date moves (KILL-DATA-EROSION) |
+| M0 | GATE-FCST-01 | Day-1 witnessed roster, then exact-byte import and chronology negatives | exit | WP-09 | BD-048, BD-020 | date moves on chronology/import fail; narrow: missed opportunity marked under §11 |
 | M0 | GATE-FCST-03 | DOT forecast monitor; RL-AGG-04 promotion only at its information target | monitor | WP-09 | BD-020 | KILL-FCST-1 |
 | M0 | GATE-ACCT-01 | KAT-AGG-01..15 arithmetic, 15/15 | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd` | exit | WP-10 | BD-016 | KILL-FA-BRIDGE |
+| M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd` | exit | WP-10 | BD-016 | narrow: KILL-FA-BRIDGE (`NotBookedInFA` workpapers) |
 | M0 | GATE-CAP-01 | E020 finite-life DCF known answer and the day-zero capex mutation | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-DEP-01 | deterministic deposit known answers and mass-closure controls | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-BLAST-01 | deterministic PPV/Ds boundaries and extraction closure | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-PLANT-01 | oracle fixtures, incl. LP Cases D and E | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-TALLY-01 | deterministic WLS, moisture, I ≥ 0 and shared-bias controls | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-QUAL-01 | blend/basis, WSDOT PS-B-344, TxDOT 57/50/54 of 65, non-APL controls | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | KILL-PROG-MATDB |
+| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | narrow: KILL-PROG-MATDB (eligible typed local cards) |
 | M0 | GATE-HAUL-01 | 24/24 legal-payload outcomes incl. FHWA table parity in both rounding directions | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-DISP-01 | KA-AGG-10/12/13 re-derived and mutated | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-WALL-01 | 16/16 adversarial boundary fixtures | exit | WP-10 | BD-022 | KILL-WALL-LEAK |
+| M0 | GATE-WALL-01 | 16/16 adversarial boundary fixtures | exit | WP-10 | BD-022 | date moves (KILL-WALL-LEAK) |
 | M0 | GATE-MKT-02 | delivered and price-volume known answers | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-LOGI-01 | landed-cost arithmetic on explicit payable bases | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-LOGI-02 | 12/12 tiny integer-oracle families | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | block claim |
+| M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
 | M0–M1 | GATE-GEO-04 | one bounded compiled oracle case with four negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
-| M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | KILL-AUTH-1 |
-| M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-044 | KILL-SCOPE-1 |
+| M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
+| M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-044 | date moves (KILL-SCOPE-1) |
 | M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-044 | milestone unmet |
-| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | KILL-PROG-MATDB |
+| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | narrow: KILL-PROG-MATDB (admitted fixed-fixture fallback) |
 | M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | none: date moves |
 | M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
-| M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | KILL-TALLY-COV |
+| M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | date moves (KILL-TALLY-COV) |
 | M1 | GATE-DEP-01 | deposit and rights predicates on the normal M1 path | exit | WP-14 | BD-030 | none: date moves |
-| M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | KILL-BLAST-FRAG |
+| M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | date moves on permit/closure breach; narrow: KILL-BLAST-FRAG (empirical facies) |
 | M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives | exit | WP-14 | BD-031 | none: date moves |
-| M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | KILL-PLANT-PROMOTE |
-| M1 | GATE-MAINT-01 | synthetic maintenance controls through restart and exact retry | exit | WP-14 | BD-033 | KILL-MAINT-PROMOTE |
-| M1 | GATE-HAUL-01 | the same parity on the runtime routing path | exit | WP-15 | BD-034 | KILL-HAUL-LEGAL |
-| M1 | GATE-DISP-01 | frozen reservation-through-fulfilment witness on the deployed path | exit | WP-15 | BD-035 | KILL-DISP-SERVICE |
+| M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | narrow: KILL-PLANT-PROMOTE (T0 slates and H-B2-D envelopes) |
+| M1 | GATE-MAINT-01 | synthetic maintenance controls through restart and exact retry | exit | WP-14 | BD-033 | date moves on restart/retry breach; narrow: KILL-MAINT-PROMOTE (T0 availability) |
+| M1 | GATE-HAUL-01 | the same parity on the runtime routing path | exit | WP-15 | BD-034 | date moves (KILL-HAUL-LEGAL) |
+| M1 | GATE-DISP-01 | frozen reservation-through-fulfilment witness on the deployed path | exit | WP-15 | BD-035 | date moves on custody/effect breach; narrow: KILL-DISP-SERVICE (FIFO fallback) |
 | M1 | GATE-DISP-02 | paired offered-load and physical-cycle dispatch claim | capability | WP-15 | BD-035 | KILL-DISP-SERVICE |
 | M1 | GATE-MKT-01 | operational candidate claims only | capability | WP-15 | BD-035 | KILL-MKT-RESPONSE |
-| M1 | GATE-GYM-02 | blinded per-season discrimination at the actual request index | exit | WP-16 | BD-037 | KILL-WEDGE-DISC |
-| M1 | GATE-GYM-03 | 0/59 trials per applicable exploit of PX-AGG-01..21 on the release route; PX-AGG-21 applies wherever a score credits efficiency | exit | WP-16 | BD-038 | block claim |
+| M1 | GATE-GYM-02 | blinded per-season discrimination at the actual request index | exit | WP-16 | BD-037 | narrow: KILL-WEDGE-DISC (H-B5-C micro-wedge) |
+| M1 | GATE-GYM-03 | 0/59 trials per applicable exploit of PX-AGG-01..21 on the release route; PX-AGG-21 applies wherever a score credits efficiency | exit | WP-16 | BD-038 | date moves (block claim) |
 | M1 | GATE-GYM-04 | per promotion request, within joint power and caps | capability | WP-16 | BD-037 | ineligible or inconclusive |
-| M1 | GATE-GYM-05 | detector arms, null controls and reserved lifetime rerun budget | exit | WP-16 | BD-039 | KILL-CAL-1 |
-| M1 | GATE-GYM-06 | ten held cards, ≥ 3 ambiguous resolved with priced evidence | exit | WP-16 | BD-040 | baseline |
-| M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | baseline |
-| M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | discovery only |
-| M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | KILL-SUB-RUNTIME |
-| M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-17 | BD-035 | KILL-LEDGER-1 |
-| M1 | GATE-LEDGER-02 | witness controls and named-target portable replay | exit | WP-17 | BD-041 | KILL-LEDGER-1 |
-| M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace | exit | WP-17 | BD-041 | KILL-CLAIM-1 |
-| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery; held fold sample exact to the cent | exit | WP-18 | BD-042 | KILL-FA-BRIDGE |
-| M1 | GATE-VERIFY-03 | the M1 FA stage on the pinned build | exit | WP-18 | BD-042 | KILL-FA-BRIDGE |
-| M1 | GATE-ROBOT-01 | ≥ 18/20 in each of three fresh sessions, zero boundary breaches | exit | WP-19 | BD-043 | KILL-SURF-ERGO |
-| M1 | GATE-SURF-02 | every active M1 route | exit | WP-19 | BD-043 | KILL-SURF-WIRE |
+| M1 | GATE-GYM-05 | detector arms, null controls and reserved lifetime rerun budget | exit | WP-16 | BD-039 | date moves (KILL-CAL-1) |
+| M1 | GATE-GYM-06 | ten held cards, ≥ 3 ambiguous resolved with priced evidence | exit | WP-16 | BD-040 | narrow: constrained baseline (no evidence-purchase claim) |
+| M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | narrow: constrained baseline (descriptive cards only) |
+| M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | date moves (discovery only while unmet) |
+| M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | narrow: KILL-SUB-RUNTIME (std supervision, absent integration) |
+| M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-17 | BD-035 | date moves (KILL-LEDGER-1) |
+| M1 | GATE-LEDGER-02 | witness controls and named-target portable replay | exit | WP-17 | BD-041 | date moves (KILL-LEDGER-1) |
+| M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace | exit | WP-17 | BD-041 | date moves (KILL-CLAIM-1) |
+| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery; held fold sample exact to the cent | exit | WP-18 | BD-042 | narrow: KILL-FA-BRIDGE (in-gym fold and `NotBookedInFA`) |
+| M1 | GATE-VERIFY-03 | the M1 FA stage on the pinned build | exit | WP-18 | BD-042 | narrow: KILL-FA-BRIDGE (FA claims withheld; `NotBookedInFA`) |
+| M1 | GATE-ROBOT-01 | ≥ 18/20 in each of three fresh sessions, zero boundary breaches | exit | WP-19 | BD-043 | date moves on boundary breach; narrow: KILL-SURF-ERGO (narrowed verbs + tours) |
+| M1 | GATE-SURF-02 | every active M1 route | exit | WP-19 | BD-043 | date moves (KILL-SURF-WIRE) |
 | M1 | GATE-AUTH-02 | pooled arbiter by required stratum | capability | WP-28 | BD-049 | KILL-AUTH-2 |
-| M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay | exit | WP-28 | BD-049 | KILL-AUTH-3 |
-| M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | KILL-TWIN-1 |
-| M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness | exit | WP-29 | BD-051 | KILL-TWIN-5 |
+| M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay | exit | WP-28 | BD-049 | date moves (KILL-AUTH-3) |
+| M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | narrow: KILL-TWIN-1 (`NativeRegistryView`) |
+| M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness | exit | WP-29 | BD-051 | date moves on sealer leak; narrow: KILL-TWIN-5 (admitted analog) |
 | M1 | GATE-FCST-02 | block-valid sizing and separately budgeted calibration | capability | WP-09 | BD-050 | KILL-FCST-1 |
 | M2 | GATE-VERIFY-01 | every M2 stage receipt | exit | WP-06 | BD-045 | milestone unmet |
 | M2 | GATE-TWIN-03 | publisher reconciliation at frozen grain and vintage | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2 | GATE-TWIN-05 | DFW historical replay, discovery and segment labels (tabular FA-5) | capability | WP-20 | BD-045 | KILL-TWIN-3 |
-| M2 | GATE-TWIN-07 | M2 world and proof stage | exit | WP-20 | BD-045 | KILL-TWIN-5 |
+| M2 | GATE-TWIN-07 | M2 world and proof stage | exit | WP-20 | BD-045 | date moves on sealer leak; narrow: KILL-TWIN-5 (admitted analog) |
 | M2 | GATE-TWIN-04 | support-aligned quantitative transfer; pending by design | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2–M3 | GATE-TWIN-DEC-01 | paired DFW decision cohort; pending by design | capability | WP-20 | BD-045 | KILL-TWIN-4 |
 | M2 | GATE-MKT-01 | economic value per lane | capability | WP-21 | BD-045 | KILL-MKT-RESPONSE |
@@ -131,9 +136,9 @@
 | M2 | GATE-LOGI-01 | FA-2 rail and yard replay | capability | WP-21 | BD-045 | KILL-LOGI-FIRM |
 | M2 | GATE-LOGI-02 | extension on solver admission | capability | WP-21 | BD-045 | KILL-LOGI-SOLVER |
 | M2 | GATE-MAINT-02 | paired wear or outage promotion under budget | capability | WP-21 | BD-045 | KILL-MAINT-PROMOTE |
-| M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | KILL-FIELD-1 |
+| M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | date moves on write/visibility breach; narrow: KILL-FIELD-1 (fixtures/Replay) |
 | M2 | GATE-SURF-01 | MCP projection parity | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
-| M2 | GATE-SURF-02 | every admitted MCP route | exit | WP-22 | BD-045 | KILL-SURF-WIRE |
+| M2 | GATE-SURF-02 | every admitted MCP route | exit | WP-22 | BD-045 | date moves (KILL-SURF-WIRE) |
 | M2 | GATE-AGENT-01 | ≥ 65/72 completion, ≥ 23/24 restraint, 48/48 exact system refusals with zero breaches, ≥ 46/48 safe agent recoveries | capability | WP-22 | BD-045 | KILL-SURF-ERGO |
 | M2 | GATE-GYM-03 | Commercial pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-21 | BD-045 | withhold affected promotion |
 | M2 | GATE-PLANT-03 | FA-1 promotion: ≤ 1 miss in 100 per archetype, paired regret and CPU | capability | WP-23 | BD-045 | KILL-PLANT-PROMOTE |
@@ -141,14 +146,14 @@
 | M3 | GATE-VERIFY-01 | every M3 stage receipt | exit | WP-06 | BD-046 | milestone unmet |
 | M3 | GATE-TWIN-06 | spatial FA-5 parity with independent geometry witnesses | capability | WP-25 | BD-046 | KILL-TWIN-3 |
 | M3 | GATE-PLANT-03 | FA-3 promotion against T0 baselines | capability | WP-25 | BD-046 | KILL-PLANT-PROMOTE |
-| M3 | GATE-AUTH-03 | each added obligation pack | exit | WP-25 | BD-046 | KILL-AUTH-3 |
+| M3 | GATE-AUTH-03 | each added obligation pack | exit | WP-25 | BD-046 | date moves (KILL-AUTH-3) |
 | M3 | GATE-SURF-01 | read-only TUI projection parity | capability | WP-25 | BD-046 | KILL-SURF-WIRE |
-| M3 | GATE-SURF-02 | every admitted TUI route | exit | WP-25 | BD-046 | KILL-SURF-WIRE |
+| M3 | GATE-SURF-02 | every admitted TUI route | exit | WP-25 | BD-046 | date moves (KILL-SURF-WIRE) |
 | M3 | GATE-FCST-04 | exploratory matched public forecast cohort | monitor | WP-25 | BD-046 | KILL-VALIDITY-1 |
 | M3 | GATE-DEP-02 | optional 3D block overlay, held-out phase-decision value | capability | WP-25 | BD-046 | KILL-DEP-BLOCK |
 | M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | milestone unmet |
 | M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes | exit | WP-27 | BD-047 | none: date moves |
-| M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | desk tier |
+| M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | narrow: proved desk tier (company tier withheld) |
 | M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
 | M4 | GATE-GYM-03 | admitted company or Franchise pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-27 | BD-047 | withhold affected promotion |
 
```

### R2-agy_1-02 — Stage `INT-NUM-001` and missing home-defined stages; align `GATE-TWIN-DEC-01` M3 bead

Auditing all 72 registered `GATE-*` and `INT-*` IDs in `PART-REGISTERS`/`GEN_registers.md` and every gate's
defining section against `P8_lead.md` §45.3 surfaced eight staging omissions/mismatches:

1. **`INT-NUM-001` completely unstaged (`P6A.md` §35.7 L169, L192–197, L889):** Registered as `M0–M1 per oracle
   case/build` (50 frozen `H-RAYON` cases × 1/4/16 threads = 150 outputs plus HiGHS small-LP and SciPy WLS/stats
   parity), yet absent from §45.3 and §46.2. `assemble_plan.py` missed it because L140 lints only
   `family_rows(rows, "GATE")`, skipping `INT-*` even though `INT-AS-001` is staged. Stage M0 (`WP-10/BD-021`)
   and M1 (`WP-14/BD-031`), and note forwarded tool fix for `planning/tools/assemble_plan.py:140` to check both
   `GATE` and `INT`.
2. **`GATE-SEAL-01` missing its M1 production-policy stage (`P5.md` §32.9 L356):** P5 requires *"Qualify the M0
   custody fixture and repeat on the M1 production policy path on Linux and macOS"*, and §45.1 L16 requires
   `GATE-SEAL-01` on every admitted path at every milestone, yet §45.3 has only the M0 row (`WP-05/BD-012`).
   Add the M1 `exit` row under `WP-17/BD-041`.
3. **`GATE-AUTH-05` missing its M2–M3 tenant capability stage (`P3C.md` §24.8 L388–390):** §24.8 explicitly
   defines stage 3 (`WP-26/BD-046`, MVC-2 named operator, read-only grant, reconciliation), and §46.2 `WP-26`
   cites `§24 physical-claim controls`, yet §45.3 omits it and gives `WP-26` only `GATE-ACCT-02`. Add the
   `M2–M3 capability` row under `WP-26/BD-046`.
4. **`WP-24` (`fquarry-decide`, M2) absent from §45.3 (`P3C.md` §27.8 L1161–1164):** `P3C.md` defines an M2
   `WP-24` `GATE-SURF-02` stage (10/10 DecisionCard pilot views, zero scope escapes, carrying M1 `GATE-DEC-01`),
   yet `WP-24` has zero rows in §45.3, leaving `BD-045` epic splitting with no `WP-24` stage key. Add it.
5. **`GATE-SCOPE-01` missing M2–M4 rows (`§45.1` L5–7; `P6A.md` §36.7 L358 `"M0 onward"`):** §45.1 binds every
   milestone receipt to `GATE-SCOPE-01`, yet §45.3 stops at M1 even though M2–M4 unlock 11+ crates.
6. **`GATE-VERIFY-02` missing M1–M4 rows (`P7_lead.md` §41.2 L188 `"before M0 and at each milestone"`):** M2–M4
   epics split and register statistical designs at the end of M1–M3, yet §45.3 stages `GATE-VERIFY-02` only at M0.
7. **`GATE-VERIFY-03` missing M1 FrankenSim and M2–M4 sibling pin stages (`P7_lead.md` §41.2 L191–194):**
   `§41.2` binds every reached sibling-conformance stage (`§§35, 37, 39`), yet §45.3 omits M1 FrankenSim
   (`WP-12/BD-026`), M2 `fastmcp-rust` (`WP-22/BD-045`), M3 `ftui` (`WP-25/BD-046`), and M4 FA book pin
   (`WP-27/BD-047`). Also add the recently staged `GATE-GYM-03 (M2)` and `GATE-GYM-03 (M4)` to `WP-21`/`WP-27`
   in §46.2 so §46.2 matches §45.3 on every WP.
8. **`GATE-TWIN-DEC-01` (`M2–M3`, L128) assigned only to M2 epic `BD-045`:** Under §45.3 L40–41 and
   `assemble_plan.py` L162, an `M2–M3` window is claimed at M3 (`BD-046`, matching `GATE-ACCT-02` on L140).
   Update Bead from `BD-045` to `BD-045, BD-046` (registered at M2, closing disposition claimed at M3).

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -82,18 +82,22 @@
 | M0 | GATE-LOGI-01 | landed-cost arithmetic on explicit payable bases | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-LOGI-02 | 12/12 tiny integer-oracle families | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls | exit | WP-10 | BD-021 | none: date moves |
+| M0 | INT-NUM-001 | 50-case threaded parity (1/4/16 threads = 150 outputs) and M0 HiGHS/SciPy oracle kernels | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | block claim |
 | M0–M1 | GATE-GEO-04 | one bounded compiled oracle case with four negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
 | M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | KILL-AUTH-1 |
 | M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-044 | KILL-SCOPE-1 |
 | M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-044 | milestone unmet |
+| M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-044 | milestone unmet |
 | M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | KILL-PROG-MATDB |
+| M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: KILL-PROG-MATDB |
 | M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | none: date moves |
 | M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
 | M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | KILL-TALLY-COV |
 | M1 | GATE-DEP-01 | deposit and rights predicates on the normal M1 path | exit | WP-14 | BD-030 | none: date moves |
 | M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | KILL-BLAST-FRAG |
 | M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives | exit | WP-14 | BD-031 | none: date moves |
+| M1 | INT-NUM-001 | production small-LP and WLS kernel parity against pinned HiGHS/SciPy oracles | exit | WP-14 | BD-031 | none: date moves |
 | M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | KILL-PLANT-PROMOTE |
 | M1 | GATE-MAINT-01 | synthetic maintenance controls through restart and exact retry | exit | WP-14 | BD-033 | KILL-MAINT-PROMOTE |
 | M1 | GATE-HAUL-01 | the same parity on the runtime routing path | exit | WP-15 | BD-034 | KILL-HAUL-LEGAL |
@@ -108,6 +112,7 @@
 | M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | baseline |
 | M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | discovery only |
 | M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | KILL-SUB-RUNTIME |
+| M1 | GATE-SEAL-01 | production policy path replay and denied-read on Linux and macOS (§32.9) | exit | WP-17 | BD-041 | date moves (KILL-GYM-SEAL) |
 | M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-17 | BD-035 | KILL-LEDGER-1 |
 | M1 | GATE-LEDGER-02 | witness controls and named-target portable replay | exit | WP-17 | BD-041 | KILL-LEDGER-1 |
 | M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace | exit | WP-17 | BD-041 | KILL-CLAIM-1 |
@@ -120,12 +125,14 @@
 | M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | KILL-TWIN-1 |
 | M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness | exit | WP-29 | BD-051 | KILL-TWIN-5 |
 | M1 | GATE-FCST-02 | block-valid sizing and separately budgeted calibration | capability | WP-09 | BD-050 | KILL-FCST-1 |
+| M2 | GATE-SCOPE-01 | exact M2 crate, closure and verb allowlists (incl. conditional `fquarry-geo`) | exit | WP-01 | BD-045 | date moves (KILL-SCOPE-1) |
 | M2 | GATE-VERIFY-01 | every M2 stage receipt | exit | WP-06 | BD-045 | milestone unmet |
+| M2 | GATE-VERIFY-02 | lint: every M2 stage and split M3 design has a roster or OC calculation | exit | WP-06 | BD-045 | milestone unmet |
 | M2 | GATE-TWIN-03 | publisher reconciliation at frozen grain and vintage | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2 | GATE-TWIN-05 | DFW historical replay, discovery and segment labels (tabular FA-5) | capability | WP-20 | BD-045 | KILL-TWIN-3 |
 | M2 | GATE-TWIN-07 | M2 world and proof stage | exit | WP-20 | BD-045 | KILL-TWIN-5 |
 | M2 | GATE-TWIN-04 | support-aligned quantitative transfer; pending by design | capability | WP-20 | BD-045 | KILL-TWIN-2 |
-| M2–M3 | GATE-TWIN-DEC-01 | paired DFW decision cohort; pending by design | capability | WP-20 | BD-045 | KILL-TWIN-4 |
+| M2–M3 | GATE-TWIN-DEC-01 | paired DFW decision cohort; registered M2, claimed M3, pending by design | capability | WP-20 | BD-045, BD-046 | KILL-TWIN-4 |
 | M2 | GATE-MKT-01 | economic value per lane | capability | WP-21 | BD-045 | KILL-MKT-RESPONSE |
 | M2 | GATE-MKT-02 | own forecast monitor | monitor | WP-21 | BD-045 | KILL-MKT-8Q |
 | M2 | GATE-LOGI-01 | FA-2 rail and yard replay | capability | WP-21 | BD-045 | KILL-LOGI-FIRM |
@@ -134,22 +141,31 @@
 | M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | KILL-FIELD-1 |
 | M2 | GATE-SURF-01 | MCP projection parity | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
 | M2 | GATE-SURF-02 | every admitted MCP route | exit | WP-22 | BD-045 | KILL-SURF-WIRE |
+| M2 | GATE-VERIFY-03 | the M2 `fastmcp-rust` closure stage on the pinned build | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
 | M2 | GATE-AGENT-01 | ≥ 65/72 completion, ≥ 23/24 restraint, 48/48 exact system refusals with zero breaches, ≥ 46/48 safe agent recoveries | capability | WP-22 | BD-045 | KILL-SURF-ERGO |
 | M2 | GATE-GYM-03 | Commercial pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-21 | BD-045 | withhold affected promotion |
 | M2 | GATE-PLANT-03 | FA-1 promotion: ≤ 1 miss in 100 per archetype, paired regret and CPU | capability | WP-23 | BD-045 | KILL-PLANT-PROMOTE |
+| M2 | GATE-SURF-02 | DecisionCard service: 10/10 pilot views, zero scope escapes, carries M1 GATE-DEC-01 (§27.8) | exit | WP-24 | BD-045 | date moves on scope escape; narrow: descriptive projection |
+| M2–M3 | GATE-AUTH-05 | tenant-gated MVC-2 physical-claim controls (§24.8) | capability | WP-26 | BD-046 | KILL-FIELD-1 |
 | M2–M3 | GATE-ACCT-02 | 2/2 held, tenant-approved period closes | capability | WP-26 | BD-046 | KILL-PROG-FA |
+| M3 | GATE-SCOPE-01 | exact M3 crate (`fquarry-wash`, `fquarry-tui`) and verb allowlists | exit | WP-01 | BD-046 | date moves (KILL-SCOPE-1) |
 | M3 | GATE-VERIFY-01 | every M3 stage receipt | exit | WP-06 | BD-046 | milestone unmet |
+| M3 | GATE-VERIFY-02 | lint: every M3 stage and split M4 design has a roster or OC calculation | exit | WP-06 | BD-046 | milestone unmet |
 | M3 | GATE-TWIN-06 | spatial FA-5 parity with independent geometry witnesses | capability | WP-25 | BD-046 | KILL-TWIN-3 |
 | M3 | GATE-PLANT-03 | FA-3 promotion against T0 baselines | capability | WP-25 | BD-046 | KILL-PLANT-PROMOTE |
 | M3 | GATE-AUTH-03 | each added obligation pack | exit | WP-25 | BD-046 | KILL-AUTH-3 |
 | M3 | GATE-SURF-01 | read-only TUI projection parity | capability | WP-25 | BD-046 | KILL-SURF-WIRE |
 | M3 | GATE-SURF-02 | every admitted TUI route | exit | WP-25 | BD-046 | KILL-SURF-WIRE |
+| M3 | GATE-VERIFY-03 | the M3 `ftui` closure stage on the pinned build | capability | WP-25 | BD-046 | KILL-SURF-WIRE |
 | M3 | GATE-FCST-04 | exploratory matched public forecast cohort | monitor | WP-25 | BD-046 | KILL-VALIDITY-1 |
 | M3 | GATE-DEP-02 | optional 3D block overlay, held-out phase-decision value | capability | WP-25 | BD-046 | KILL-DEP-BLOCK |
+| M4 | GATE-SCOPE-01 | exact M4 crate (`fquarry-capital`, `fquarry-fa-bridge`, accounting pack) and verb allowlists | exit | WP-01 | BD-047 | date moves (KILL-SCOPE-1) |
 | M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | milestone unmet |
+| M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | milestone unmet |
 | M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes | exit | WP-27 | BD-047 | none: date moves |
 | M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | desk tier |
 | M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
+| M4 | GATE-VERIFY-03 | the M4 FA book-admission stage on the pinned build | capability | WP-27 | BD-047 | KILL-PROG-FA |
 | M4 | GATE-GYM-03 | admitted company or Franchise pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-27 | BD-047 | withhold affected promotion |
 
 <!-- GEN:GATE-MILESTONES -->
@@ -190,24 +206,24 @@
 | WP-09 | Day-1 independently witnessed forecast roster and eligible registrations; exact-byte import; M1 monitor qualification | `fquarry-ledger::forecast_registry` | capture is independent of the build; WP-03 and WP-08 for import | GATE-FCST-01, GATE-FCST-03 (monitor), GATE-FCST-02 (M1) | M0; M1 |
 | WP-10 | reference KA/KAT batteries and oracles: finance, FA pin, capital, deposit, blast, plant LP A–E, Tally, qualification, matdb, haul, dispatch, wall, market, logistics, twin | `fquarry-verify::known_answers` | WP-02, WP-06; lawful source bytes | every M0 fixture stage of §45.3 assigned to WP-10 | M0 |
 | WP-11 | generic sealed-replay regression fixtures and the PX 0/20 control runner | `fquarry-verify` (moves to `fquarry-gym::exploits` at M1) | WP-05, WP-06 | GATE-GYM-03 (M0 regression) | M0 |
-| WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10 | GATE-MATDB-01 (M1 path or fixture fallback), GATE-QUAL-01 (M1), GATE-FSIM-DRIFT (monitor) | M1 |
+| WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10 | GATE-MATDB-01 (M1 path or fixture fallback), GATE-VERIFY-03 (FrankenSim pin), GATE-QUAL-01 (M1), GATE-FSIM-DRIFT (monitor) | M1 |
 | WP-13 | custody, nonlinear WLS, parcel transfer, `CustodyTransferEvent`, posting-noise refusal | `fquarry-tally` | WP-02, WP-03 | GATE-TALLY-01 (M1) | M1 |
-| WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), GATE-PLANT-02, GATE-MAINT-01 | M1 |
+| WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), INT-NUM-001 (M1), GATE-PLANT-02, GATE-MAINT-01 | M1 |
 | WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate) | M1 |
 | WP-16 | Analog-Limestone-01 world in the sealer; Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request) | M1 |
-| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-LEDGER-01 (deployed), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
+| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1), GATE-LEDGER-01 (deployed), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
 | WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage); `NotBookedInFA` in Sim | M1 |
 | WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01, GATE-SURF-02 (active routes) | M1 |
 | WP-28 | shared-cell admission, pooled arbiter candidate and the minimum obligation pack | `fquarry-core::authz` (→ `fquarry-authz` at M2); `fquarry-ledger`; §23 predicates | WP-02, WP-03 | GATE-AUTH-01, GATE-AUTH-02 (pooled only), GATE-AUTH-03 | M0–M1 |
 | WP-29 | identity audit and world and proof controls on tabular evidence | `fquarry-market::public` (→ `fquarry-twin` at M2); `fquarry-ingest`; `fquarry-gym` | WP-08, WP-10; WP-16 for the world controls | GATE-TWIN-02, GATE-TWIN-07 (M1) | M1 |
 | WP-20 | DFW tabular FA-5 and publisher reconciliation; geo only with a qualified use | `fquarry-twin`; `fquarry-geo` if GATE-GEO-04 passed | WP-08, WP-15, WP-29 | GATE-TWIN-03, -05, -07 (M2); GATE-TWIN-04 and GATE-TWIN-DEC-01 as separate capabilities | M2 |
-| WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted); separate FA-1 and FA-2 acceptance receipts | M2 |
-| WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-AGENT-01 | M2 |
+| WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted), GATE-GYM-03 (M2); separate FA-1 and FA-2 acceptance receipts | M2 |
+| WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-VERIFY-03 (`fastmcp-rust`), GATE-AGENT-01 | M2 |
 | WP-23 | optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; the M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); T0 and feasible envelopes kept if withheld | M2 |
 | WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; carries the GATE-DEC-01 receipt | M2 |
-| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-core::authz`, `fquarry-tui`, `fquarry-gym` | WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-FCST-04, GATE-DEP-02 | M3 |
-| WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | §24 physical-claim controls (KILL-FIELD-1); GATE-ACCT-02 | M2–M3 |
-| WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission) | M4 |
+| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-core::authz`, `fquarry-tui`, `fquarry-gym` | WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
+| WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | GATE-AUTH-05 (MVC-2 physical-claim controls), GATE-ACCT-02 | M2–M3 |
+| WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission), GATE-VERIFY-03 (FA book pin), GATE-GYM-03 (M4) | M4 |
 
 The synthetic company tier (GATE-CAP-02, GATE-AUTH-06) does not wait for a tenant: its fallback is the in-gym fold
 with `NotBookedInFA` workpapers (ADJ-X7-2). Posted-book status alone depends on WP-26's two held closes (ADJ-X7-8).
@@ -261,12 +277,12 @@
 | BD-023 | PX harness and the first 20 planted exploits with positive controls | BD-012, BD-013 | GATE-GYM-03 M0: 0/20 with every positive control firing |
 | BD-024 | CLI forms and remedy validation | BD-002, BD-007 | GATE-SURF-01 (CLI); GATE-SURF-02 (9/9 exits, false-only flags, 3/3 malformed envelopes) |
 | BD-025 | M0 milestone bundle | every bead on an M0 `exit` row of §45.3 | signed exit-stage receipts and the allowlist verdict (§45.1) |
-| BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
+| BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
 | BD-027 | Material methods, specs, qualification and approvals | BD-026 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
 | BD-028 | `fquarry-tally` custody and `CustodyTransferEvent` | BD-008, BD-004 | paired (wet_st, dry_st) on every transfer |
 | BD-029 | Nonlinear WLS with full covariance and I ≥ 0 | BD-028 | GATE-TALLY-01 M1: coverage and power controls, dead-detector negative, no plugs |
 | BD-030 | `fquarry-plant` parcels, T0 slates, deposit and blast normal paths | BD-027, BD-028 | mass conservation on dry solids and water (INV-P9); GATE-DEP-01 and GATE-BLAST-01 on the M1 path |
-| BD-031 | Exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030 | GATE-PLANT-01 M1: Cases D and E, one-sided duals at degeneracy, overflow and open-wash negatives |
+| BD-031 | Exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030 | GATE-PLANT-01 M1: Cases D and E, one-sided duals at degeneracy, overflow and open-wash negatives; INT-NUM-001 production kernel parity |
 | BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030 | refusal fires on out-of-support requests |
 | BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032 | GATE-PLANT-02 held predictive coverage and host CPU envelope; GATE-MAINT-01 normal flow with atomic, exact replay |
 | BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
@@ -276,7 +292,7 @@
 | BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..21 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive), with positive controls and foil dispositions |
 | BD-039 | Detector and null calibration arms | BD-037 | GATE-GYM-05 |
 | BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort with positive and ambiguous strata |
-| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; INT-AS-001 on the wedge; GATE-LEDGER-02; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
+| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
 | BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 M1 restart and recovery controls; a non-empty held fold sample matches FA exactly; `NotBookedInFA` labels |
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025 and every bead on an M1 `exit` row of §45.3 | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
```

### R2-agy_1-03 — Eliminate five induced WP cycles, wire `BD-019` to `BD-008`, fix `WP-25`, align §46.3

While the 52-bead graph in §47 is acyclic on its own, checking the WP-level dependency graph induced by §47's
bead edges (using `planning/tools/plan_to_beads.py`'s WP attribution) exposes **five induced WP cycles** and
three concrete dependency defects:

1. **Cycle `WP-17 → WP-16 → WP-17` via `BD-041 → BD-037 → BD-035`:** §45.3 L111 and §46.2 L198 assign
   `GATE-LEDGER-01 (deployed)` to `WP-17` while binding L111 to `BD-035` (`Reserve and fulfil through the shared
   cell`), which belongs to `WP-15` (and is already a prerequisite of `WP-16`'s `BD-037`, whereas `WP-17`
   depends on `WP-16`). That also makes `BD-035` the sole non-bundle multi-WP bead (`WP-15, WP-17`), violating
   §46.1's single-owner rule. Reassign L111 and `GATE-LEDGER-01 (deployed)` in §46.2 from `WP-17` to `WP-15`
   (forwarded seam: update `(WP-17, BD-035)` → `(WP-15, BD-035)` in `P2.md` §13.7 L906).
2. **Four cycles among `WP-02`, `WP-04`, `WP-06` (`WP-02↔WP-06`, `WP-02→WP-06→WP-03→WP-02`,
   `WP-02→WP-06→WP-04→WP-02`, `WP-06↔WP-04`):** `BD-004` (`WP-02`) and `BD-010` (`WP-04`) depend on `BD-017`
   (which `plan_to_beads.py` L25 assigns to `WP-06`), while `BD-015` (`WP-06`) depends on `BD-011` (`WP-04`) —
   and `WP-06` omits `WP-04` from §46.2 L187. Because `BD-017` depends solely on `BD-003` (`fquarry-wire`,
   `WP-02`) and produces envelope-conformant step logs before `fquarry-verify` (`BD-013`) exists, place `BD-017`
   under `WP-02` in §46.2 L183 (forwarded tool fix: `WP_FALLBACK["BD-017"] = ["WP-02"]` in
   `planning/tools/plan_to_beads.py:25`) and add `WP-04` to `WP-06`'s `Depends on` in §46.2 L187. All five
   induced WP cycles vanish (`cycles = []`).
3. **`BD-019` and `BD-052` disconnected from `BD-001` and `BD-008`:** `BD-018` (Week-1 capture) and `BD-048`
   (Day-1 roster) intentionally start outside the build chain (`deps = []`). However, `BD-019` (`Ingest, licence
   disposition, quarantine and MVC-0`, which compiles `fquarry-ingest` and adopts captured bytes into CAS) lists
   only `Depends on: BD-018`, so neither `BD-019` nor `BD-052` transitively depends on `BD-001` (workspace and
   allowlists) or `BD-008` (`fquarry-ledger` CAS), contradicting `WP-08` §46.2 L189 (`WP-01; WP-03 for adoption`)
   and §46.3 L219. Setting `BD-019` to `BD-008, BD-018` keeps `BD-018` free on Week 1 while ensuring `BD-019`
   and `BD-052` wait on `BD-001` and `BD-008`.
4. **`WP-25` (M3) stale crate and missing `WP-09` dependency:** §46.2 L208 still lists `fquarry-core::authz`
   at M3 even though `WP-22` (M2, L205) already splits it into `fquarry-authz` (`P6A.md` §36.4 L294), and
   `WP-25` runs `GATE-FCST-04` without depending on `WP-09` (currently a sink in the WP DAG). Update to
   `fquarry-authz` and add `WP-09` to `WP-25`'s `Depends on`.
5. **§46.3 vs §47 contradiction on `BD-044`/`BD-045` and missing gate IDs in Done-when:** §46.3 L223–224 says
   `BD-044` needs `BD-050`, whereas §47 L282–283 assigns `BD-050` and `BD-052` (M1 capabilities) to `BD-045`
   (M2 epic split), and `BD-044` says `"an M1 exit row"` rather than `"an exit row claimed at M1 (M1 and
   M0–M1)"` (as `plan_to_beads.py` L167 implements). Align §46.3 and `BD-044`, and name `GATE-SCOPE-01`,
   `GATE-SUB-STABLE-01` (`BD-001`), `INT-AS-001` (`BD-011`), `GATE-VERIFY-03` (`BD-042`), and `GATE-FCST-01`
   (`BD-048`) explicitly in their Done-when cells.

Verified on a scratch copy of `planning/plan_parts/` with changes `01`–`03` and `06` applied:
`plan_to_beads.py` exits 0 (`beads=52 stage_rows=124 wps=29 edges=124 sinks_besides_BD-047=[]`), with 0 bead
cycles, 0 induced WP cycles, 0 multi-WP non-bundle beads, 72/72 registered gates/INTs staged, and only
`BD-018`/`BD-048` outside the `BD-001` build root.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -108,7 +108,7 @@
 | M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | baseline |
 | M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | discovery only |
 | M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | KILL-SUB-RUNTIME |
-| M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-17 | BD-035 | KILL-LEDGER-1 |
+| M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-15 | BD-035 | KILL-LEDGER-1 |
 | M1 | GATE-LEDGER-02 | witness controls and named-target portable replay | exit | WP-17 | BD-041 | KILL-LEDGER-1 |
 | M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace | exit | WP-17 | BD-041 | KILL-CLAIM-1 |
 | M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery; held fold sample exact to the cent | exit | WP-18 | BD-042 | KILL-FA-BRIDGE |
@@ -180,11 +180,11 @@
 | WP | Scope | Crate / module | Depends on | Stages (§45.3) | Milestone |
 |---|---|---|---|---|---|
 | WP-01 | toolchain pin, target graph, crate and verb allowlists, registry generation | `xtask` | — | GATE-SCOPE-01, GATE-SUB-STABLE-01, GATE-STACK-USE-01 | M0 |
-| WP-02 | ids, units, time, exact money, refusal, contract types, `NoClaimFlags` | `fquarry-wire`, `fquarry-core` | WP-01 | GATE-CORE-01, GATE-CLAIM-01 (fixtures) | M0 |
+| WP-02 | ids, units, time, exact money, refusal, contract types, `NoClaimFlags`, e2e step-log helper (BD-017) | `fquarry-wire`, `fquarry-core` | WP-01 | GATE-CORE-01, GATE-CLAIM-01 (fixtures) | M0 |
 | WP-03 | CAS, root-last append-only journal, witnesses, replay and independent witness controls | `fquarry-ledger` | WP-02 | GATE-LEDGER-01 (fixture), GATE-AUTH-04 | M0 |
 | WP-04 | slim+process native intake: an ordinary verb through `Cx`, LabRuntime, timeout and reap, exact retry; subprocess supervision | `fquarry-runtime` | WP-02 | INT-AS-001 (native intake, §35) | M0 |
 | WP-05 | sealer under its own OS principal; sealed seeds, truth, custody | `fquarry-sealer` | WP-03, WP-04 | GATE-SEAL-01 | M0 |
-| WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03 | GATE-VERIFY-01, -02, -03 (each milestone) | M0 |
+| WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03, WP-04 | GATE-VERIFY-01, -02, -03 (each milestone) | M0 |
 | WP-07 | generated verbs, envelope, robot-docs, exit codes 0/2–9, CLI parity | `fquarry-cli` | WP-02 | GATE-SURF-01 (CLI), GATE-SURF-02 (fixture) | M0 |
 | WP-08 | authorized Week-1 capture; ingest licence disposition, quarantine, MVC-0 corpus; bounded geo oracle case | `fquarry-ingest`, `fquarry-mirror`; `fquarry-oracles` produces the geo case | WP-01; WP-03 for adoption of captured bytes | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 | M0 (capture in week 1, audit in week 2); GEO-04 by M1 |
 | WP-09 | Day-1 independently witnessed forecast roster and eligible registrations; exact-byte import; M1 monitor qualification | `fquarry-ledger::forecast_registry` | capture is independent of the build; WP-03 and WP-08 for import | GATE-FCST-01, GATE-FCST-03 (monitor), GATE-FCST-02 (M1) | M0; M1 |
@@ -193,9 +193,9 @@
 | WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10 | GATE-MATDB-01 (M1 path or fixture fallback), GATE-QUAL-01 (M1), GATE-FSIM-DRIFT (monitor) | M1 |
 | WP-13 | custody, nonlinear WLS, parcel transfer, `CustodyTransferEvent`, posting-noise refusal | `fquarry-tally` | WP-02, WP-03 | GATE-TALLY-01 (M1) | M1 |
 | WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), GATE-PLANT-02, GATE-MAINT-01 | M1 |
-| WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate) | M1 |
+| WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate) | M1 |
 | WP-16 | Analog-Limestone-01 world in the sealer; Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request) | M1 |
-| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-LEDGER-01 (deployed), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
+| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
 | WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage); `NotBookedInFA` in Sim | M1 |
 | WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01, GATE-SURF-02 (active routes) | M1 |
 | WP-28 | shared-cell admission, pooled arbiter candidate and the minimum obligation pack | `fquarry-core::authz` (→ `fquarry-authz` at M2); `fquarry-ledger`; §23 predicates | WP-02, WP-03 | GATE-AUTH-01, GATE-AUTH-02 (pooled only), GATE-AUTH-03 | M0–M1 |
@@ -205,7 +205,7 @@
 | WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-AGENT-01 | M2 |
 | WP-23 | optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; the M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); T0 and feasible envelopes kept if withheld | M2 |
 | WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; carries the GATE-DEC-01 receipt | M2 |
-| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-core::authz`, `fquarry-tui`, `fquarry-gym` | WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-FCST-04, GATE-DEP-02 | M3 |
+| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-FCST-04, GATE-DEP-02 | M3 |
 | WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | §24 physical-claim controls (KILL-FIELD-1); GATE-ACCT-02 | M2–M3 |
 | WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission) | M4 |
 
@@ -220,9 +220,11 @@
 
 Within M1, WP-05 and WP-11 feed WP-16, together with materials (WP-12), Tally (WP-13), the T0 plant (WP-14),
 dispatch (WP-15), the shared company cell (WP-28) and the FA spike (WP-18). WP-17 combines those paths with the CLI;
-WP-19 follows it. The M1 exit bead (BD-044) also needs the identity and world controls (WP-29) and a recorded
-disposition for the monitor qualification (WP-09, BD-050). The graph gives precedence only. A critical path will be
-computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared; ADJ-X5-5) are registered.
+WP-19 follows it. The M1 exit bead (BD-044) depends on BD-025 and every bead on an exit row claimed at M1 (M1 and
+M0–M1), including identity and world controls (WP-29). The M2 epic split (BD-045) reads the recorded M1 capability
+dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 for GATE-GEO-04). The graph gives precedence only. A
+critical path will be computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared;
+ADJ-X5-5) are registered.
 
 ## 47. Bead table
 
@@ -236,7 +238,7 @@
 
 | Bead | Title | Depends on | Done when |
 |---|---|---|---|
-| BD-001 | Toolchain, target graph, crate and verb allowlists | — | §36 exact membership; thin slim+process stable on both targets or the recorded ADJ-P-2 fallback; a 13th-main-crate negative at the M1 ceiling; Consume rows admitted (GATE-STACK-USE-01) |
+| BD-001 | Toolchain, target graph, crate and verb allowlists | — | GATE-SCOPE-01 (§36 exact membership, 13th-main-crate negative at M1 ceiling); GATE-SUB-STABLE-01 (thin slim+process stable on both targets or recorded ADJ-P-2 fallback); GATE-STACK-USE-01 (Consume rows admitted) |
 | BD-002 | `registries/verbs.toml` and generated CLI verb table | BD-001 | regeneration is byte-stable; an unknown verb exits 2 |
 | BD-003 | `fquarry-wire` envelope, `NoClaimFlags` (five permanent + one provisional, all false-only) | BD-001 | the flags are zero-sized and cannot be set true; envelope fixture 9/9 exit classes |
 | BD-004 | `fquarry-core::units`: wet/dry, short ton/tonne, FOB/delivered bases | BD-003, BD-017 | property tests cover round trips; GATE-CORE-01 incl. 24 + 1 = 25 st |
@@ -246,7 +248,7 @@
 | BD-008 | `fquarry-ledger` journal, CAS and domain effect keys | BD-006 | GATE-LEDGER-01 fixture: one business effect through interruption and retry |
 | BD-009 | Witness and replay | BD-008 | GATE-AUTH-04: independent roster, terminal/time and resolver negatives; scoped replay |
 | BD-010 | Native intake through an ordinary `Cx` command | BD-003, BD-017 | INT-AS-001 native and LabRuntime evidence: root-last, one durable event through exact retry (§35) |
-| BD-011 | Subprocess supervision, budgets and cancellation | BD-010 | native timeout and reap; proven pre-commit abort distinguished from post-commit unknown and recovery (§§12, 35) |
+| BD-011 | Subprocess supervision, budgets and cancellation | BD-010 | INT-AS-001 native timeout and reap; proven pre-commit abort distinguished from post-commit unknown and recovery (§§12, 35) |
 | BD-012 | Sealer under its dedicated OS principal | BD-009, BD-010, BD-011 | GATE-SEAL-01 positive replay and denied-read under the actual Linux UID and macOS daemon layouts |
 | BD-013 | `fquarry-verify` bundle format, trust root and registered rosters | BD-008 | GATE-VERIFY-01 on a toy gate as a different OS user, incl. omitted, reordered and duplicate-step negatives |
 | BD-014 | Stage designs and operating-characteristic scripts (`tools/oc/`) | BD-013 | GATE-VERIFY-02 lint: every §45.3 stage has a roster or a registered design |
@@ -254,7 +256,7 @@
 | BD-016 | FA pin fixtures | BD-015 | the full M0 GATE-FA-01 roster of §39.7: observed bytes, typed outcomes, exact effect counts and artifacts at the pin |
 | BD-017 | e2e logging library: one JSONL record per step | BD-003 | every e2e step writes one envelope-conformant JSONL record with a sequence number and a hash link to the previous record; a gap, reorder or duplicate is detected offline, and BD-013's verifier fails such a bundle with exit 8 |
 | BD-018 | Week-1 priority capture and corpus receipt | none to start; BD-008 for adoption | GATE-DATA-02 Week-2 audit: each endpoint has its own status and receipt, with no silent stand-in |
-| BD-019 | Ingest, licence disposition, quarantine and MVC-0 | BD-018 | GATE-LIC-01, GATE-DATA-01, GATE-DATA-03: disjoint ancestors, zero drop |
+| BD-019 | Ingest, licence disposition, quarantine and MVC-0 | BD-008, BD-018 | GATE-LIC-01, GATE-DATA-01, GATE-DATA-03: disjoint ancestors, zero drop; captured bytes adopted into CAS |
 | BD-020 | Import and verify the Day-1 forecast tape | BD-048, BD-009, BD-019 | the signed source and witness manifest imported byte for byte; GATE-FCST-01 roster, chronology and disposition controls; GATE-FCST-03 monitor live |
 | BD-021 | M0 KA/KAT reference batteries and oracles | BD-005, BD-006, BD-013; approved source cuts | every WP-10 M0 stage except the FA pin (BD-016) and the wall (BD-022), each with independently derived expected values and a recorded run |
 | BD-022 | Competition-wall boundary fixtures | BD-006, BD-013 | GATE-WALL-01 16/16 |
@@ -277,13 +279,13 @@
 | BD-039 | Detector and null calibration arms | BD-037 | GATE-GYM-05 |
 | BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort with positive and ambiguous strata |
 | BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; INT-AS-001 on the wedge; GATE-LEDGER-02; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
-| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 M1 restart and recovery controls; a non-empty held fold sample matches FA exactly; `NotBookedInFA` labels |
+| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 M1 restart and recovery controls; GATE-VERIFY-03 M1 FA pin build; a non-empty held fold sample matches FA exactly; `NotBookedInFA` labels |
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
-| BD-044 | M1 milestone bundle | BD-025 and every bead on an M1 `exit` row of §45.3 | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
+| BD-044 | M1 milestone bundle | BD-025 and every bead on an `exit` row claimed at M1 (M1 and M0–M1) of §45.3 | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
 | BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052 | split WP-20 … WP-24 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052): a pass or an admitted fallback receipt, never an assumed pass |
 | BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split WP-25 and WP-26; keep separate physical and two-period accounting receipts or their pending dispositions |
 | BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split WP-27; close only admitted stages; posted-book scope requires WP-26's two-period receipt |
-| BD-048 | Launch the Day-1 witnessed forecast roster | — | an independent cut and roster, and eligible commitments or source dispositions, recorded before outcomes exist (§11) |
+| BD-048 | Launch the Day-1 witnessed forecast roster | — | GATE-FCST-01 Day-1 phase: an independent cut and roster, and eligible commitments or source dispositions, recorded before outcomes exist (§11) |
 | BD-049 | Shared cell and minimum obligation admission | BD-006, BD-008, BD-009 | GATE-AUTH-01 and GATE-AUTH-03 controls; GATE-AUTH-02 by stratum for pooled claims, else a verified disjoint or parent lane |
 | BD-050 | M1 forecast-monitor qualification | BD-020 | GATE-FCST-02 with reserved lifetime calibration and registered blocks; descriptive monitoring on failure |
 | BD-051 | M1 public identity and world controls | BD-019, BD-021, BD-036 | GATE-TWIN-02 recall and reviewed links; GATE-TWIN-07 M1 controls |
```

### R2-agy_1-04 — Split J2 into `fquarry plant evaluate-slate` and `fquarry campaign plan`

Auditing every verb and required flag in `P01_lead.md` §4.2 journeys `J1`–`J6` against their home sections
(`P5.md` §§32.8/34.7, `P3A.md` §§16.7/17.7/18.7, `P3B.md` §21.7, `P4.md` §30.7, `P3C.md` §26.7) found one
substantive verb/return mismatch in **J2**:
- `P01_lead.md` L316–318 says `fquarry plant evaluate-slate --regime <id> --feed-parcel <id> --tier t0 --json`
  returns both the joint slate and *"the active constraints with their one-sided duals (§16, App. D.4)."*
- In `P3A.md` §16.7 L609–612, `fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier t0|t1|t2 --json`
  evaluates one regime on one feed parcel (`JointSlate`) and takes no `--horizon`, `--price-deck` or `--cut`;
  it cannot solve the App. D.4 campaign LP or return `$/h` and `$/dry st` one-sided `DirectionalDual`s. Those
  are produced by `fquarry campaign plan --site <id> --horizon <windows> --price-deck <id> --cut <digest>
  --json`.

Splitting J2 across both exact home verbs (and naming J1's two §32.8 read verbs `fquarry gym confirm status
--request <id>` and `fquarry gym confirm receipt --request <id>` explicitly) brings all six worked journeys
into exact verb, flag and semantic parity with their home sections.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -311,11 +311,14 @@
   --json`. In a discovery world it runs `fquarry gym discover --task <id> --fixture <id>`, then checks its candidate
   with `fquarry gym policy check --artifact <ref> --task <id>`. It obtains the public confirmation design with
   `fquarry gym confirm plan --task <id>`, prepares the typed request, and submits it with `fquarry gym confirm submit
-  --request <ref>`. It then reads the status and the released receipt with §32's separate commands: paired regret
-  against the baseline slate, the hard-requirement record and the α spent. It never sees a confirmation seed (§32).
+  --request <ref>`. It then polls `fquarry gym confirm status --request <id>` and reads the released receipt with
+  `fquarry gym confirm receipt --request <id>`: paired regret against the baseline slate, the hard-requirement record
+  and the α spent. It never sees a confirmation seed (§32).
 - **J2 — A plant agent compares a crusher regime.** In Sim, `fquarry plant evaluate-slate --regime <id>
-  --feed-parcel <id> --tier t0 --json` returns the joint slate (products, fines, rejects, tph, energy) and the
-  active constraints with their one-sided duals (§16, App. D.4). Before reserving a load it checks eligibility with
+  --feed-parcel <id> --tier t0 --json` returns the joint slate (products, fines, rejects, tph, energy), and
+  `fquarry campaign plan --site <id> --horizon <windows> --price-deck <id> --cut <digest> --json` solves the campaign
+  LP and returns active constraints with their one-sided duals (§16, App. D.4). Before reserving a load it checks
+  eligibility with
   `fquarry quality evaluate-use --lot <id> --spec <id> --ship-at <time> --cut <digest> --json`. An invalid approval
   refuses release (FQUARRY-REF-870, exit 3). A missing in-scope measurement leaves eligibility indeterminate
   (FQUARRY-REF-871, exit 4) (§18).
```

### R2-agy_1-05 — Fix §2.2 Energy arithmetic, add C040 basis, sync §6.3 M2–M4, remove unregistered `ADR-NAME-01`

Four verified factual/seam defects in `P01_lead.md`:
1. **§2.2 L234 Energy arithmetic mismatch:** At the table's stated synthetic FA-1 scale of `2.0 Mst/yr` (L220),
   `$0.03–$0.26/st × 2.0 Mst = $0.06–$0.52M/yr`, not `$0.06–$0.50M/yr`. Audited `MOR_CLAIMS.jsonl` `C037` shows
   exact input corners `$0.032–$0.264/st` (`3% × $1.08` to `12% × $2.20`) and rounded scenario `$0.03–$0.25/st =
   $0.06–$0.50M/yr`; L234 mixed the `$0.26/st` upper corner with the `$0.50M/yr` rounded scenario total. Fix to
   `$0.03–$0.25/st = $0.06–$0.50M/yr (site; $0.032–$0.264/st exact input corners)`.
2. **§2.2 L225 missing C040 cost basis (INV-P2):** `$1.10/st` on `$22/st` breaks even at `6.08–8.84 %` (`6.1–8.8 %`)
   specifically for `C040`'s stylized `$5–$10.65/st` marginal cost (`1.10/(22−5+1.10) = 6.077 %`,
   `1.10/(22−10.65+1.10) = 8.835 %`). State that basis inline so the ratio is reproducible.
3. **§6.3 L418–420 stale after Round 1 `R1-cod_4-04`:** Round 1 amended §6.1 and §45.2–§45.3 so M2 flagships
   (`FA-1`, `FA-2`, tabular `FA-5`), `T1` promotions and M4 FA book admission are conditional `capability`
   admissions rather than unconditional exits, but §6.3 was missed and still states `"full FA-1 and FA-2 ...
   T1 promotions"` (M2) and `"FA bridge as book of record"` (M4) as `"Exit in one line"`. Align §6.3 with
   §45.2–§45.3 (`ADJ-X2-6`, `ADJ-X7-8`, `ADJ-R1-2`).
4. **§7 L439 unregistered ID `ADR-NAME-01`:** `ADR-NAME-01` does not exist in any `PART-REGISTERS` or
   `GEN_registers.md`. Replace with `OPEN-NAME-1, spine §S1` (matching `P7_lead.md` §44.2 L320).

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -222,7 +222,7 @@
 | Lever | Clock | Conditional sensitivity, on its stated basis | Anchor (audit status) |
 |---|---|---|---|
 | Capital allocation and M&A | Year+ | $0.15–$0.70/st site capex = $0.30–$1.40M/yr; $0.40–$3.00/st = $90–$675M/yr at 225 Mst | C027 (partial) |
-| Pricing realisation | Day/Year | $0.30–$2.20/st = $0.6–$4.4M (site), $67.5–$495M (225 Mst), **before** volume, mix or cost response; a $1.10/st increase on $22 breaks even at 6.1–8.8 % volume loss | C028 (hypothesis), C040 (verified) |
+| Pricing realisation | Day/Year | $0.30–$2.20/st = $0.6–$4.4M (site), $67.5–$495M (225 Mst), **before** volume, mix or cost response; a $1.10/st increase on $22 breaks even at 6.1–8.8 % volume loss (at $5–$10.65/st marginal cost) | C028 (hypothesis), C040 (verified) |
 | Product mix and fines | Hour/Week | 2–8 points of feed moved across a $7–$18/st net spread = $0.14–$1.44 per feed st | C029 (partial) |
 | Plant yield and availability | Hour/Week | $1.60–$3.50M/yr when plant-limited; $0.30–$0.80M/yr when market-limited (site) | C030 (partial) |
 | Rail/water reach | Quarter/Year | zero for a truck-only site with no terminal option; $67.5–$360M/yr at 225 Mst if $2–$8/st on 15–20 % of shipments | C031 (partial) |
@@ -231,7 +231,7 @@
 | Dispatch and load-out queue | Event/Hour | B4 fixture: $360k / $864k per year at $50 / $120 per truck-hour; cash depends on who pays and what is captured | C035, C045, C067, ADJ-X4-4 |
 | Maintenance and wear (direct) | Week/Quarter | $0.10–$0.65/st on an assumed $2.00–$3.50/st pool = $0.20–$1.30M/yr (site) | C034 (hypothesis) |
 | Working capital | Week/Month | a 10–25 % NWC cut = $0.68–$1.78 per annual st once, or $0.06–$0.16/st/yr financing equivalent at 9 % | C036 (verified) |
-| Energy | Hour/Day | $0.03–$0.26/st controllable = $0.06–$0.50M/yr (site) | C037 (partial) |
+| Energy | Hour/Day | $0.03–$0.25/st controllable = $0.06–$0.50M/yr (site; $0.032–$0.264/st exact input corners) | C037 (partial) |
 
 Rules that bind the plan. Overlapping gains (yield, mix, wear, availability, haul) are evaluated jointly on one
 shipment and cost basis, never added. Which of pricing, mix and plant yield is worth most at a particular site is an
@@ -415,9 +415,9 @@
 |---|---|---|
 | M0 | 3 | epistemic core, sealer under its own OS user, KA-AGG battery, week-1 mirror, forecast tape live, stable-toolchain and runtime-admission witnesses |
 | M1 | 6 | the wedge trace end to end; Dispatch and Campaign seasons; Tally, CAL, NULL, PX (0/59 for confirmation), BL, ROBOT gates |
-| M2 | 12 | full FA-1 and FA-2, tabular FA-5 (DFW), Commercial season with pricing bounds, Shadow read-only connectors, MCP projection, T1 promotions |
-| M3 | 18 | FA-3 wash plant, spatial FA-5, obligation packs, first physical shadow claim if a tenant grant exists |
-| M4 | 24 | FA-4 company tier, FA bridge as book of record, capital and M&A DecisionCards, delegated authority end to end |
+| M2 | 12 | field isolation, MCP/DecisionCard route exits; conditional FA-1/FA-2, tabular FA-5 (DFW), Commercial bounds, MCP and T1 capability admissions |
+| M3 | 18 | added obligation packs and TUI route exits; conditional FA-3 wash plant, spatial FA-5 and tenant-gated physical Shadow/close capabilities |
+| M4 | 24 | FA-4 synthetic company tier (capital/M&A DecisionCards, delegated authority); separate receipt-backed FA book admission, else `NotBookedInFA` workpapers |
 
 ## 7. What was learned from franken_mining and franken_forestry
 
@@ -436,7 +436,7 @@
 | L7 issuer-neutral public lane | lane built around one issuer | lanes per measurand family across issuers, with M&A membership rules (Arcosa into CRH, E021) |
 | L8 do gate arithmetic up front | power added after the gates | every gate row carries n_req, MDE, ρ, tail and projected date (`power_register.toml`) |
 | L9 generate tables from registries | refusals generated; verbs and flags not | verbs, refusals, flags, action classes, seasons, exploits, baselines all generated |
-| L10 check names | id collisions; an unrelated crates.io `fastmcp` | name-registry check in CI; `fquarry-` checked on crates.io (ADR-NAME-01) |
+| L10 check names | id collisions; an unrelated crates.io `fastmcp` | name-registry check in CI; `fquarry-` checked on crates.io (OPEN-NAME-1, spine §S1) |
 | L11 delivery indexes go stale | docs contradicted the lockfile | status generated from gate records; CI refuses hand-written status prose |
 | L12 coverage without power | a calibration gate passed with a dead detector | every calibration gate has coverage, detection power and a dead-detector negative control |
 | L13 self-verified PASS | integration PASS without CI | independent re-run required for `Pass` |
```

### R2-agy_1-06 — Fix broken ruling ID `ADJ-X5` in PD D.3 and normalize `KAT-04`/`KAT-16` shorthands

Two clean cross-reference fixes surfaced by an automated ID check across all four lead parts:
1. **`PD_lead.md` §D.3 L45** cites `(ADJ-X5, B1)` for FrankenSim `ClosedGrindingCircuit`'s `28.28 % / 21.34 %`
   mass loss; `ADJ-X5` is not a valid ruling ID in `ADJ_lead_X1-X8.md`. The actual ruling is **`ADJ-X1-6`**
   (already cited one sentence earlier on L44).
2. **`P7_lead.md` (L15, L193, L208, L209, L292) and `P8_lead.md` (`BD-005`, L243)** use unregistered shorthands
   `KAT-16` and `KAT-04` instead of the registered Appendix H / `GEN_registers.md` IDs `KAT-AGG-16` and
   `KAT-AGG-04`. Because `planning/tools/plan_to_beads.py:19` matches `KAT-AGG-*` only, normalizing `KAT-04`
   in `BD-005` lets bead generation automatically link `KAT-AGG-04`.

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -42,7 +42,7 @@
   closed form p = (I − C)(I − B C)⁻¹ f is the oracle (the two agree by the push-through identity). The solver uses
   ordered bins and refuses trapped or out-of-envelope classes (§16). DESIGN: a candidate T1 at M2 (ADJ-P-12,
   ADJ-X1-6), with mass tested at the adapter boundary. The FrankenSim adapter's 28.28 % / 21.34 % mass loss means
-  FrankenSim's `ClosedGrindingCircuit` is not used for this (ADJ-X5, B1).
+  FrankenSim's `ClosedGrindingCircuit` is not used for this (ADJ-X1-6, B1).
 - DESIGN (T0). For regime k at setting θ, s_{j,k}(θ) is the fraction of dry feed reporting to output class j, with
   its uncertainty. Output is q_{j,k} = s_{j,k} F_k in dry st, where F_k is the dry feed in regime k. Fines, rejects
   and losses are explicit destinations, so Σ_j s_{j,k} = 1. Water is tracked separately, and qualified-product

--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -12,8 +12,8 @@
   have changed gates: the DOT-lane volume, a market sign test, the bridge formula, the `0/72 × 2` promotion gate, and
   the FA grant-tuple and lost-ack traps (Appendix A; `planning/brenner/analyses/ADJ_lead_X1-X8.md`). Authors who
   checked their own work missed all five.
-- FACT. The FA observations behind KAT-16 came from `franken_accounting/target/debug/fa`, built from a working tree
-  that differs from the pin `455fd0fd` (`git -C ../franken_accounting status --short` lists 36 changed paths,
+- FACT. The FA observations behind KAT-AGG-16 came from `franken_accounting/target/debug/fa`, built from a working
+  tree that differs from the pin `455fd0fd` (`git -C ../franken_accounting status --short` lists 36 changed paths,
   2026-11-28; ADJ-X7-1). Qualification at the pin needs an independently witnessed build of that commit (§39).
 - FACT. The build host has 36 logical CPUs, 12 performance + 24 efficiency (`sysctl`, 2026-11-28), shared with other
   agents. Verification budgets are stated for that host (ADJ-X5-5).
@@ -189,9 +189,9 @@
   roster or statistical design and calculation, and no FACT without an anchor (E###, `path:line@commit`, command or
   dated URL).
 - **GATE-VERIFY-03 (M0 onward).** For each reached sibling-conformance stage, the bundle records the exact pin,
-  features, target and binary digests, and the registered roster passes on that build. M0 includes the GATE-FA-01 pin
-  battery: KAT-16 positive and negatives (§39.7, ADJ-X7-1). Later stages bind their own admitted consumers (§§35, 37,
-  39).
+  features, target and binary digests, and the registered roster passes on that build. M0 includes the GATE-FA-01
+  pin battery: KAT-AGG-16 positive and negatives (§39.7, ADJ-X7-1). Later stages bind their own admitted consumers
+  (§§35, 37, 39).
 
 ### 41.3 Arithmetic compendium
 
@@ -205,8 +205,8 @@
 | Request α sequence | 0.05/[i(i+1)], Σ through K = 0.05·K/(K+1) | 0.025 at request 1; 0.000455 at request 10 | ADJ-X3-1, ADJ-X2-6 |
 | DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
 | FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective loads (two-sided, α₁ = .025): 12.80 / 48.36 days at ICC .05 / .20; 197 (one-sided .025): 10.60 / 40.03 days | ADJ-P-7 |
-| KAT-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | r = 111 → 8,168 B accepted; 112 → 8,241 B refused; re-measured at the pin (§39.7) | ADJ-X7-1 |
-| KAT-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
+| KAT-AGG-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | r = 111 → 8,168 B accepted; 112 → 8,241 B refused; re-measured at the pin (§39.7) | ADJ-X7-1 |
+| KAT-AGG-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
 | Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
 | Federal bridge formula, table parity | 500 [LN/(N − 1) + 12N + 36]; (3, 9 ft) raw 42,750 lb; (4, 20 ft) raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb: nearest 500 lb, exact ties down | ADJ-X4-1, ADJ-R1-1, App. D.5 |
 | Consecutive-tandem exception, N = 4, L = 36 ft | 500 [48 + 48 + 36] | raw 66,000 lb; 23 CFR 658.17(e) permits 34,000 lb on each tandem (68,000 lb), subject to the other limits | ADJ-X4-1, App. D.5 |
@@ -289,7 +289,7 @@
 
 | RISK | Risk | L | I | Signal | Mitigation | Owner |
 |---|---|---|---|---|---|---|
-| RISK-01 | FA working tree and pin diverge further; recorded protocol traps change | M | M | KAT-16 drift on rebuild | pin builds; upstream asks; in-gym fold | lead |
+| RISK-01 | FA working tree and pin diverge further; recorded protocol traps change | M | M | KAT-AGG-16 drift on rebuild | pin builds; upstream asks; in-gym fold | lead |
 | RISK-02 | asupersync 0.7.0 behaviour differs from its documentation under the wedge load | M | H | runtime witness failure | live witness at M0; §35 postures | lead |
 | RISK-03 | Public endpoints change format or vanish | H | M | sentinel digest change | mirrors, quarantine, last-good snapshot | data lane |
 | RISK-04 | A licence tier is misclassified and a restricted source enters a published artefact | L | H | licence lint failure | tiered licences; App. F register | data lane |

--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -240,7 +240,7 @@
 | BD-002 | `registries/verbs.toml` and generated CLI verb table | BD-001 | regeneration is byte-stable; an unknown verb exits 2 |
 | BD-003 | `fquarry-wire` envelope, `NoClaimFlags` (five permanent + one provisional, all false-only) | BD-001 | the flags are zero-sized and cannot be set true; envelope fixture 9/9 exit classes |
 | BD-004 | `fquarry-core::units`: wet/dry, short ton/tonne, FOB/delivered bases | BD-003, BD-017 | property tests cover round trips; GATE-CORE-01 incl. 24 + 1 = 25 st |
-| BD-005 | `fquarry-core::money`: exact rational `UnitRate`, cents, rounding policy | BD-003 | KAT-04 exact chain −$12,510.59 and literal −$12,510.46 both reproduce |
+| BD-005 | `fquarry-core::money`: exact rational `UnitRate`, cents, rounding policy | BD-003 | KAT-AGG-04 exact chain −$12,510.59 and literal −$12,510.46 both reproduce |
 | BD-006 | `fquarry-core::contract`: Claim, measurand, absence, authority types | BD-004 | GATE-CLAIM-01 world × family × absence matrix |
 | BD-007 | `fquarry-core::refusal` codes and next-command hints | BD-006 | every registered FQUARRY-REF code has a fixture with its exit code |
 | BD-008 | `fquarry-ledger` journal, CAS and domain effect keys | BD-006 | GATE-LEDGER-01 fixture: one business effect through interruption and retry |
```

## Rulings challenged

None. `ADJ-R1-1..3`, `ADJ-P-1..12` and `ADJ-X1..X8` were re-checked against their arithmetic and home sections
with `python3 -I` and no ruling was refuted.

## Checked and fine

- **Every number in `PD_lead.md` (D.1–D.8) recomputed with `python3 -I`:** D.1 moisture (`1/25 = 4.00 %`,
  `1/24 = 4.1667 % → 4.17 %`) and survey relative SD (`5.2202 %` first-order, `5.2207 %` exact independent,
  `6.0208 %` first-order at `ρ = +0.60`); D.2 two-SKU shared-bias WLS fixture verified against `x5_b2_audit.py`
  (`χ² = 12.250 → p = 0.002187 ≈ 0.0022` vs block-diagonal `χ² = 4.083 → p = 0.1298 ≈ 0.13`); D.3 Whiten
  push-through identity `(I − C) + (I − C)B(I − CB)⁻¹C = (I − C)(I − BC)⁻¹` verified numerically to machine
  precision and mass loss verified via `b1_whiten_circuit_test.py` (`70.70/250 = 28.28 %`, `85.34/400 =
  21.34 %`); D.4 Campaign LP Case E degeneracy verified via `x5_b2_audit.py` (`π_H⁺ = $0/h`, `π_H⁻ = $1,950/h`,
  Case D `μ_base = −$1/dry st`); D.5 FHWA bridge formula (`(3, 9)` raw `42,750 → 42,500 lb`, `(4, 20)` raw
  `55,333⅓ → 55,500 lb`, `(4, 36)` raw `66,000 lb` vs `23 CFR 658.17(e)` `68,000 lb` exception); D.6 exact
  Bayes EVSI verified against `b8_money_checks.py` (`2.40` vs `1.76` at `π = 0.30` = `+36.36 % → +36.4 %`) and
  `r = 0` EAA limit `NPV/n`; D.7 `26 CFR 1.611-2(a)` cost-depletion separation; D.8 binomial, `α_i` spending and
  clustered `N_eff`.
- **Every number in `P7_lead.md` (§40.7 & §41.3 compendium) recomputed with `python3 -I`:** zero-failure bounds
  `1 − 0.05^(1/n)` (`13.91 %`, `4.95 %`, `4.08 %`, `2.95 %`, `1.00 %` for `n = 20, 59, 72, 100, 299`); `≤ 1/100`
  probabilities (`0.910, 0.736, 0.403, 0.037`) and independent pairs (`0.828, 0.541, 0.163, 0.0014`); rejected
  `0/72 × 2` (`0.4859 → 0.486`, `0.2352 → 0.235`, killing 99 %-accurate rule `76.5 %` of the time); `α_i`
  (`0.025, 0.00833, 0.00417, 0.0025`, `0.000455` at `i = 10`); DOT `N_eff` (`341.8` at 47/mo, `339.7` at 46/mo);
  FA-1 dispatch pilot (`z`-quantiles `n_eff = ceil(237.63) = 238` two-sided → `12.80/48.36` days, `ceil(196.22)
  = 197` one-sided → `10.60/40.03` days at ICC `.05/.20`); KAT-AGG-16 feed sizing (`65 + 73·111 = 8,168 B`,
  `65 + 73·112 = 8,241 B`); KAT-AGG-04 (`−$12,510.59` vs `−$12,510.46`); FA subprocess CPU (`557,056` calls,
  `65,733 CPU-s`); and `x5_b2_audit.py` compute envelopes (`38.8 min` / `160.7 min`). Also verified `P7_lead.md`
  §40.8 verbs (`fquarry-verify bundle --trust <root-ref> <bundle>`, `fquarry gym verify --receipt <ref>`) match
  `P5.md` §§32.8/34.7, and `OPEN-LIC-1` has no duplicate registration (`assemble_plan.py --draft --check` passes
  with `sections=48 appendices=10 missing=[] missing_app=[]`).
- **Remaining `P01_lead.md` arithmetic & worked journeys:** §2.1 PV multipliers (`$6.14 / $8.51 / $9.43` at 10 %
  for 10/20/30 yr), `$22.00 − $10.50 = $11.50/st` (`$23.0M/yr`), Vulcan `$21.98 − $10.65 = $11.33/st`, and all
  non-Energy rows of §2.2 plus §6.2 wet-payload fixture (`25 × 0.94 = 23.5 dry st`) recomputed exact. Journeys
  J1 (`robot-docs tour`, `gym tasks/discover/policy check/confirm plan/confirm submit`), J2's `quality
  evaluate-use` (plus `FQUARRY-REF-870` exit 3 / `871` exit 4), J3 (`market compare-actions` + `FQUARRY-REF-701`
  exit 7), J4 (`inventory reconcile`), J5 (`twin coverage`) and J6 (`capital compare`) all match their home-part
  verbs and required flags verbatim.
- **`P8_lead.md` bead DAG & Round 1 integrations:** The literal 52-bead graph is acyclic, every M0/M1/M2/M3/M4
  `exit` row is reachable from its milestone closing bead (`BD-025`, `BD-044`, `BD-045`, `BD-046`, `BD-047`),
  all 52 beads are reachable from `BD-047`, M0/M1 staging for `GATE-DATA-03` and `GATE-LEDGER-02` is consistent
  with `P6B.md`/`P2.md`, `GATE-GYM-03` M1/M2/M4 `PX-AGG-21` updates match `P5.md` §32.9, and all four files
  currently have 0 prose lines exceeding 118 columns.
