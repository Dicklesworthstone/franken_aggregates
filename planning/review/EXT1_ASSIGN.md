# EXT1 — integration assignments for the external deep review

Input: `planning/review/EXT1_deep_review.md` (an external model's review of an earlier 10,878-line plan build; 55
items P01–P13, I01–I14, B01–B15, A01–A14; eight flagship programs; ten replacement clauses (§VII); an integrated
acceptance season (§VI); an implementation sequence (§VIII)). The owner directed that **all of it** be reflected in
the plan. The lead adjudicated it in `planning/brenner/analyses/ADJ_lead_X1-X8.md` §13 (**ADJ-E1-01 … ADJ-E1-50**)
and amended `planning/PLAN_SPINE.md` (v0.4: FP-1…FP-8, areas PROC and STUDY). The rulings are binding. Read §13
in full before editing.

## Rules for every integrator

1. Read `MO-PLAN-INTEGRATE.md`, `PLAN_SPINE.md`, the ADJ file (all of it; §13 is new), your part, and the E1 items
   assigned to it below (read each item in full in `EXT1_deep_review.md`, and §VI/§VII where your row cites them).
2. The review saw an older build. Check every premise against the current text first. Where the current text already
   does what the item asks, say so and add only what is still missing. Do not weaken anything the review says to
   preserve (its "What should be preserved" section).
3. Implement each ruling concretely, in the plan's own style:
   - typed Rust sketches for new contracts;
   - invariants (`INV-<AREA>-n`), guards, refusals inside your part's §S10 block (each stating its exit code),
     and verbs where the surface changes;
   - gates with a milestone on the defining line;
   - the item's acceptance tests as known answers or controls with exact arithmetic;
   - one *Why:* line per new decision.
   Expand ambition where the ruling does. Never present an extension as already demonstrated.
4. Use the IDs pre-allocated below exactly. If you need another ID, take the next free number in your area and
   check `GEN_registers.md` for collisions. Register every new ID in your PART-REGISTERS block.
5. Replace "CI" in your part with "the verification runner (`rch` workers; `dsr` for releases; no GitHub Actions)"
   wherever it names the runner (ADJ-E1-48).
6. Edit only your part. Write what other parts must do into the "Seams forwarded" section of your report, quoting
   text. The lead turns that into SEAMS_OPEN rows.
7. Under "P8 rows requested", list every new or changed §45.3 stage row your gates need:
   `| milestone | gate | stage and scope | exit/capability/monitor | fallback |`.
   The lead adds WP and bead ids, rows, work packages and beads.
8. Run `gen_registers.py`, `assemble_plan.py --draft --check`, `audit_surface.py` and `audit_fallbacks.py` (from
   the repository root, as in the MO), and fix what your part causes.
9. Write `planning/review/IE1_<pane>_<part>.md`. It contains:
   - a table `| Item | Decision (agree/partial/disagree) | What was done or why not |` with one row per assigned
     item (disagreement needs evidence and must not contradict a ruling);
   - "P8 rows requested";
   - "Seams forwarded".
   Finish by printing exactly `INTEGRATE E1 DONE <part> applied=<n> partial=<n> rejected=<n>`.

## Pre-allocated ids

| Family | Allocation |
|---|---|
| KA-AGG | P3A: 14 crusher order, 15 blend law, 16 blast window, 17 campaign sequence, 18 reclaim, 19 conditional promise vs release, 20 storm and clarification, 21 joint reserve bridge, 28 quality-incident population · P3B: 22 driver tour, 23 receivable lifecycle, 24 commercial package, 25 procurement · P3C: 26 prior-free evidence value (I08), 27 coherent histories (I09), 29 jurisdiction, 30 capital portfolio · P2: 34 rare-regime null mixture, 36 joint uncertainty Δ = 100 − x − y, 37 selected-cohort calibration · P4: 31 100-interval coverage, 32 orthogonal disposition [1, 4] · P6B: 33 typed lineage Y = X + Z |
| KAT-AGG | P3C: 17 wrong-but-balanced classification, 18 estimate revision vs residual attribution · P6A: 19 FA manifest missing or unexpected child batch |
| PX-AGG | P5 defines all: 22 policy-digest α reset, 23 max-event-count mass minting, 24 dictionary attack on unsalted world commitments, 25 hidden-world canary in a model prompt |
| GATE (new) | P3A: GATE-WASH-02 (M2 cap FA-1 site water; M3 cap FA-3), GATE-QUAL-02 (M3 cap synthetic panel; M4 cap authorized local data), GATE-QUAL-03 (M2 cap quality incidents), GATE-PLANT-04 (M4 cap circular materials) · P3B: GATE-HAUL-02 (M1 exit tour legality incl. driver duty), GATE-MKT-03 (M2 cap receivables), GATE-PROC-01 (M2 cap procurement) · P3C: GATE-ACCT-03 (M1 exit domain classification on wedge events), GATE-FIELD-01 (M2 cap synthetic-tenant calibration; M3 cap real tenant), GATE-STUDY-01 (M2 cap simulated recovery; M3 cap prospective study), GATE-DEC-02 (M2 cap evidence portfolio), GATE-CAP-03 (M4 cap portfolio and topology) · P2: GATE-LEDGER-03 (M0 exit; M1 exit) · P5: GATE-SEAL-02 (M1 exit), GATE-GYM-07 (M2 cap; M3 cap), GATE-GYM-08 (M3 cap; M4 cap), GATE-GYM-09 (M4 cap), GATE-SURF-03 (M1 cap v0; M2 cap; M3 cap) · lead P7: GATE-VERIFY-04 (M0 exit) |
| OPEN | lead: OPEN-PROG-3 (pins), OPEN-CAP-4 (clean-room counsel disposition; P3C defines it in §26.9) |
| FP | FP-1…FP-8 are defined by the lead in P01 §6. Parts cite them. |

## Assignments

| Part | Integrator | E1 items (rulings) | Notes |
|---|---|---|---|
| P3A §§14–18 | cod_3 | P01 (E1-01), P02 (-02), P03 (-03), P04 (-04), P05, P06 (-05), P07 (-06; plant side), P08 (-07; stock side), P09 (-08; capability and release objects), P10 (-09), P11 (-10), P12 (-11), P13 (-12), B06 (-28), B07 (-29; §17 `ResidualAttributionGate`, narrowed `SurveyPostingGate`), B11 (-33), FP-3, FP-5 (plant topology side), FP-7 (-49), Clauses 1, 2, 6, 8 | INV-P9 / G-P9 text in §§16–17 becomes exact custody quanta plus a numerical-conservation account. Mirror D.3/D.4 changes as seams for the lead (PD). |
| P3B §§19–22 | cod_2 (after its R3 P3B integration) | B03 (E1-25), B05 (-27), B08 (-30), B10 (-32), P07 (-06; §19 changeovers, §22 calendar validator), P08 (-07; dispatch consumes `ReclaimableInventoryView`), P09 (-08; ATP / `ConditionalPromise`), B02 (-24; §21.5 wall side), B09/B15 (-31; §20.8 GATE-DISP-02 and §21.8 own-price variation become `EstimandAdmission` + `EvaluationDesign`), B06 (credits and replacements in §21/§22), Clause 7 | 13/49-day pilot figures become planning sensitivities. |
| P3C §§23–27 | agy_1 | B04 (E1-26), I14 (-22; §24.5 `TwinCalibration` compartment), B15 (-31; §24.8 `CausalStudySpec`, `CausalEvidenceCard`), B12 (-34), B02 (-24; `DealCleanRoom`, OPEN-CAP-4), I08 (-18; §27.4), I09 (-19; §27.4 policies), B13 (-35), B07 (-29; §25 estimate-revision workflow), B05 (-27; §§25–26 liquidity and allowance), B10 (-32; §§25–26 liquidity), FP-1, FP-2, FP-4, FP-5 (capital side), Clauses 8, 9 | GATE-AUTH-05 and the §24.8 no-causal-uplift sentence are preserved. |
| P2 §§8–13 | cod_4 | I04, I05 (E1-16; §8, INV-CLAIM-1 replacement sentence), I02/I07 type side (-14; §8.4 `BoundReceipt` fields), I03 (-15; §11.7 `NullFamilySpec`, `AlarmEventSpec`), I10 (-20; §11.4), I01 (-13; §11 wherever α families appear), A04 (confirm §12.4; add signed-byte, duplicate-key and timestamp rules if missing), A05 (-39), A09 (-43), A08 (-42; §13.4 `KernelCtl`), A06 (-40; §13 CAS identifiers never fingerprint hidden truth publicly), A12 (-46; committed head and freshness on every read), Clauses 4 (types), 5, 10 | Do not apply `R4_cod_1_on_P2.md`; the lead integrates it separately. |
| P5 §§32–34 | cod_1 | I01 (E1-13), I03 (-15; gym gates), I09 and I13 (-19; baselines and long horizons), I10 (-20; selected cohorts in promotion), A06 (-40; GATE-SEAL-02), A10 (-44), A11 (-45), A12 (-46; §34 `ServiceObjective`), B05 (-27; §32.5 continuation marks), B15 (-31; gym receipts carry `EvaluationDesign::SimulatorPairedContrast`), the §VI integrated season (-50; GATE-GYM-07), FP-6, FP-8 (GATE-SURF-03, v0 at M1 inside `fquarry-cli`), PX-AGG-22…25 | The M1 interpreter path is preserved, as is BL-A8 as a diagnostic. |
| P4 §§28–31 | agy_1 (after P3C) | I02, I07 (E1-14; §31.4 `BoundReceipt`, orthogonal fields, derived disposition), I09, I13 (-19; §31.3 `RegimePathSpec`, `AmbiguitySemantics`), I10 (-20; §29.8), I11 (-21; §29.5), B01 (-23; §28 `IssuerPropertyDisclosure` observation class) | Also integrate `planning/review/R3_cod_4_on_P4-P6A.md` (its P4 changes) in the same pass, with its own rows in the report. |
| P6A §§35–37, 39 | agy_2 (after its appendix review) | A03 (E1-38; pins, `PlanEvidenceBundle` consumers), A07 (-41; §36 build manifest), A08 (-42; §35.7), A14 (-48), B13 (-35; §39 bridge vs oracle), B14 (-36), P01 (FrankenSim `circuit.rs` decreasing-order convention in §37), A10 (local model workers) | Also integrate the P6A changes of `R3_cod_4_on_P4-P6A.md`. |
| P6B §38, App. E–F | agy_2 (with P6A) | I06 (E1-17; §38.4, F.3), I11 (-21; ADR-DATA-04, `MeasurementLineage`, INV-DATA-5), B01 (-23; S-K 1304 sources), B02 (-24; F.3 clean-room predicate), I14 (-22; §38.7), B09/B15 (-31; MVC-2 wording), A02 (-37; registry paths in §38), the open P6B SEAMS rows | — |
| P01, P7, P8, PD, PG, PH, PJ, PC | lead | B01 §1.3, B09 §2.3, A13 §6, FP-1…FP-8 definitions, NONGOAL-3 (E1-24) · P7: I01 §40.7, A07 §40.3, A03 GATE-VERIFY-04, I14 RISK-09, A14, I03 §40, OPEN-PROG-3 · P8: A01, new stages, WPs and beads for every new gate and flagship, A13 vertical slices · PD: D.3 (P01), D.4 (P07 / P09 / P11), D.6 (I08, I09), D.8 (I01), I02 · PG: glossary for new terms · PH: A02 inventory · PJ: P13 royalty anchor · tools: A01 self-edge check, A02 registry check | — |
