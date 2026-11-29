# IE1 — lead integration of the external deep review (P01, P7, P8, PD, PG, PH, PJ, PC, tools)

Input: `planning/review/EXT1_deep_review.md`, adjudicated in ADJ §13 (ADJ-E1-01 … ADJ-E1-50). Also integrated in this
pass: `R3_agy_2_on_appendices.md` (R3-agy_2-01..07) and `R4_cod_1_on_P2.md` (R4-cod_1-01/02, lead-integrated so that
the integrator is neither the reviewer nor the reviewer's model family's P2 integrator). Part integrators' reports:
IE1_cod_4_P2, IE1_cod_3_P3A, IE1_cod_2_P3B, IE1_agy_1_P3C, IE1_agy_1_P4, IE1_cod_1_P5, IE1_agy_2_P6A, IE1_agy_2_P6B
(applied 16 + 23 + 12 + 17 + 13 + 18 + 14 + 11; partial 1; rejected 0).

## Items assigned to the lead

| Item | Decision | What was done or why not |
|---|---|---|
| B01 (E1-23) §1.3 | agree | Coverage statement: S-K 1300 (17 CFR 229.1304) property disclosures are a federal issuer-level source; `IssuerPropertyDisclosure` named; no claim of a complete federal production census. |
| B09 (E1-31) §2.3 | agree | Dispatch and pricing values are planning sensitivities until an `EstimandAdmission` and `EvaluationDesign` qualify them; consequence 2 rewritten. |
| A13 (E1-47) §6 | agree | §6.5 INT-SLICE-001…005 (capability rows, M0/M1), operator data-access program (WP-31); §6.6 delivered-capability report, now a §45.2 column and part of every milestone receipt (§45.1). |
| FP-1…FP-8 (E1-49) | agree | P01 §6.4 table with acceptance tasks, positive paths and the integrated-season list; spine v0.4 row; BET-9/10/11, GOAL-9/10/11, J7–J9 (with the P3C verbs at full argv). |
| NONGOAL-3 (E1-24) | agree | Amended: counsel-gated `DealCleanRoom` only, disabled until OPEN-CAP-4. |
| I01 (E1-13) §40.7 | agree | α keyed by `ClaimFamilyId` alone; D.8 counterexample 1 − .975¹⁰⁰ = .92048 vs .049505. |
| A07 (E1-41) §40.3 | agree | ADR-VERIFY-01 clean immutable source tree from M0; ADR-VERIFY-06 independence types. |
| A03 (E1-38) | agree | ADR-VERIFY-07 `PlanEvidenceBundle`, `EvidenceStatus`, GATE-VERIFY-04 (M0 exit, date moves), OPEN-PROG-3; P7 FACT now records full pin ids and that the manifest-capable FA commit `f32c64a6…` is on `origin/main` but does not descend from `455fd0fd` (checked read-only). |
| I14 (E1-22) RISK-09 | agree | Amended for `TwinCalibration`; KILL-PROG-FIELD-CAL added and reconciled with P3C's gate kill KILL-FIELD-1 (both named on the §45.3 rows). |
| A14 (E1-48) | agree | ADR-VERIFY-08: runner is `rch`/`dsr`, no `.github/workflows`; GATE-SCOPE-01 M0 checks the path; residual "CI" in P01 rule cells and the spine replaced. P01 L13 keeps "without CI": it is franken_mining history. |
| I03 (E1-15) §40 | agree | Null-scope bullets (`AverageUnderGenerator` vs `UniformOverRegisteredRegimes`), ever-alarm 1 − .97¹⁰⁰ = .95245. |
| A01 (E1-37) P8 | agree | M1 GATE-SCOPE-01 → BD-064, GATE-VERIFY-01/02 → BD-065 (collectors); BD-044 only assembles. BD-010 now depends on BD-008. `plan_to_beads.py` fails on a bundle self-edge and on a missing BD-010 → BD-008 path; both negative controls fired on the old rows. Epic splits keep the same collector rule. |
| New stages, WPs, beads | agree | §45.3 gained every requested E1 row (161 stage rows, 93 exit stages); WP-30…38; BD-054…066. GATE-PLANT-01 M2/M3 wet rows moved to GATE-WASH-02 (P3A request). §45.1's non-waivable list gained GATE-SEAL-02, GATE-LEDGER-03 and GATE-HAUL-02. |
| PD D.3/D.4/D.6/D.8, I02 | agree | Upper-triangular breakage (KA-AGG-14), realizability, reclaim, conditional promise, numerical conservation, EVSI vs prior-free regret (KA-AGG-26), coherent histories (KA-AGG-27), coverage composition (KA-AGG-31), orthogonal statuses (KA-AGG-32). |
| PG glossary | agree | Rows for the E1 contracts incl. `CapitalPortfolioGraph`, `SelectionCalibrationSupport`, `TwinBoundProjection`. |
| PH A02 | agree | H.1 inventory incl. `service_objectives.toml` and the "Not registries" list. |
| PJ P13 (E1-12) | agree | Royalty anchor $128.6M / 226.8M st = $0.567/st with the flow-share rule. |
| Tools: A02 registry check | agree | `assemble_plan.py` now checks every cited registry path and bare basename against H.1 (negative controls fired). A file named under "Not registries" may be cited by path in prose (P6B cites the rejected `distribution_targets.toml`). |

## Adaptations of integrator requests

| Request | Decision | Why |
|---|---|---|
| IE1_agy_2_P6A: a WP-01 bead for live GATE-SUB-STABLE-01/GATE-STACK-USE-01 admission after BD-010/011 | partial | Added BD-066, but under WP-04: a WP-01 bead that waits on BD-010 closes a WP-01 → WP-04 → WP-02 → WP-01 cycle. BD-001 still publishes the candidate graph and build. |
| IE1_cod_1_P5: GATE-SEAL-02 on the sealer WP | partial | Placed on WP-16 (gym; the sealer contributes): BD-060 needs the PX harness (WP-11) and the world (WP-16), both downstream of WP-05. |
| IE1_cod_4_P2: GATE-LEDGER-03 M1 with import controls | partial | BD-059 runs the interrupted-import control on a ledger-level fixture import; depending on BD-019 or BD-035 would close a WP-03 cycle. |
| IE1_agy_1_P3C: GATE-ACCT-03 on WP-10 | partial | Placed on WP-18 (the M1 FA path whose events it classifies); WP-10 is the M0 battery package. |
| IE1_agy_1_P4: optional `loss_budget_status` on the core `BoundReceipt` | disagree | `TwinBoundProjection` carries it; the core receipt stays domain-neutral. Recorded as rejected in SEAMS_OPEN. |
| IE1_cod_4_P2: replace `UuTerm` in P01 | partial | P01 L15's `UuTerm` is franken_mining history (grep of franken_mining confirms) and stays; the rule cell now names `UncertaintySpecRef`. |
| Fallback wording conflicts (FIELD-01, STUDY-01, CAP-03) | merged | Rows name the gate fallback from the defining part and the program kill from P7 §42.2 together. |

## Other reviews integrated here

| Change | Decision | What was done |
|---|---|---|
| R3-agy_2-01…07 | agree | Merged into PA, PB, PC, PG, PH, PI, PJ (07's PJ cash-GP row applied by hand; band 226.761428–226.785872 Mst). |
| R4-cod_1-01 | agree | KILL-CLAIM-1 now blocks failed claims and derivatives at decision admission and release, not only the renderer. |
| R4-cod_1-02 | agree | Exit 9 routes to the owning route's read-side query (§33 occurrence, §32 request, §39 slot); verbs checked in P5 and P6A. |

## Seams

35 E1 seam rows written to `SEAMS_OPEN.md` (per part); lead-part rows closed; four legacy P6B rows closed after
`audit_fallbacks.py` reported 0 findings on 93 exit stages. Open for the next round: P2 ×3, P3A ×5, P3B ×6, P3C ×7,
P4 ×4, P5 ×5, P6A ×2, P6B ×1.

## Checks (repository root)

`gen_registers.py` problems=0 (961 ids) · `assemble_plan.py --check` exit 0, 48 sections, 10 appendices, 15,731
lines, no stage notes · `audit_surface.py` 0 findings (446 commands) · `audit_fallbacks.py` 0 findings (93 exit
stages) · `plan_to_beads.py` beads=81, stage_rows=161, wps=38, edges=286, no cycles, no orphan sinks. Plan file
rewritten.

INTEGRATE E1 DONE lead applied=26 partial=6 rejected=1
