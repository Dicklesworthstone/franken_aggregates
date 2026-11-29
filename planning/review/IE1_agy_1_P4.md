# External Deep Review E1 + R3 integration · agy_1 · P4

Source reviews: `planning/review/EXT1_deep_review.md` (treated as review data; E1 items `I02`, `I07`, `I09`, `I13`, `I10`, `I11`, `B01`) and `planning/review/R3_cod_4_on_P4-P6A.md` (P4 changes `R3-cod_4-01..05`, `R3-cod_4-09`).
Binding rulings: `planning/brenner/analyses/ADJ_lead_X1-X8.md` §13 (`ADJ-E1-14`, `-19`, `-20`, `-21`, `-23`, `-48`) and `planning/PLAN_SPINE.md` v0.4.
Part edited: `planning/plan_parts/P4.md` only.
Open `SEAMS_OPEN.md` rows for `P4`: 3 open rows applied and marked `done (IE1_agy_1)`.
"CI" runner audit (ADJ-E1-48): 0 occurrences of `\bCI\b` in `P4.md`.

## Decisions

| Item | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| I02 (ADJ-E1-14) | agree | Wired §31.4 `ObservationConstraintSet` to §8.4 `CoverageContract` and separated `BoundReceipt` into `NumericalProofReceipt` + `SetCoverageReceipt` (exact physical bounds require zero statistical `α`; estimated constraints require simultaneous construction, explicit allocation or validated joint model else `ConditionalOnly`; one jointly valid world set protects deterministic functionals; combined failure guarantee `α + β` recorded when policy testing also spends `α`). Froze pre-allocated `KA-AGG-31` in §31.8 `GATE-TWIN-07` (100 independent marginal 95% intervals yield `0.95^100 = 0.0059205` whole-world coverage; fails 95% `SetCoverageReceipt` while marginal checks pass; passes under joint allocation/region; exact-to-estimated constraint mutation revokes stronger certificate). |
| I07 (ADJ-E1-14) | agree | Adopted §8.4's five orthogonal status fields (`FeasibilityStatus`, `DirectionStatus`, `MaterialityStatus`, `CoverageStatus`, `NumericalProofStatus` in `BoundStatuses`) on `BoundReceipt` / `TwinBoundProjection` (§31.4), deriving compact `BoundDisposition` strictly from them while keeping material superiority at `L > m`. Froze pre-allocated `KA-AGG-32` in §31.8 `GATE-TWIN-07`: at `m = $3`, `[1, 4]` preserves `PairedThroughout`, `Positive`, `Unresolved` materiality, complete coverage and `VerifiedOuter` (routing `EnclosureUnresolved`); `[1, 2]` and `[−2, −1]` preserve direction with `WithinMargin`; `[0, 0]` gives `ExactZero`; sign-crossing outer bounds without opposite-sign witnesses stay distinct from `FeasibleReversal`. |
| I09 (ADJ-E1-19) | agree | Added `ADR-TWIN-11` (§31.3) and bound `WorldSeedSpec::ambiguity: AmbiguitySemanticsRef` (§31.4, harmonized with §27.4) so multistage robust evaluation preserves coherent complete histories and requires proof or explicit disclosure (value penalty + fabricated witnesses) for any rectangular dynamic-programming relaxation. Verified coherent-history controls in §31.8 `GATE-TWIN-07`. |
| I13 (ADJ-E1-19) | agree | Added `ADR-TWIN-11` (§31.3) and typed `RegimePathSpec` / `RegimeKind::{WeatherResampling, StructuralStressPath, CalibratedProjection}` wired into `WorldSeedSpec` (§31.4) with `resample_at_annual_close = false` and shared `shared_scope` across sites, demand cells, water constraints and transport nodes. Added the identical-past / divergent-persistent-regime control (short-horizon dispatch agrees while water-dependent expansion or terminal commitment reverses, with zero sampling-frequency probability invented) to §31.8 `GATE-TWIN-07`. |
| I10 (ADJ-E1-20) | agree | Added `SelectionCalibrationSupport` wired into `ValidationSplit` (§29.4) naming action-selection rule, protected economic strata (near-spec quality, saturated terminal, wet feed, peak windows, unseen regimes, small high-consequence reserve phases), benefit range, binding constraint, tail and sharpness/width control. Updated §29.8 `GATE-TWIN-04` and §31.8 `GATE-TWIN-DEC-01` to report full-roster and policy-selected cohort coverage/loss with width control, fresh holdouts for adaptively discovered subgroups, no unrestricted conditional-coverage promise, WAPE-vs-decision-loss separation, and the planted 90%/10% bottleneck control (`KA-AGG-37`, §11.7). |
| I11 (ADJ-E1-21) | agree | Updated §29.4 `SeriesManifest::lineage` and §29.5 `INV-TWIN-5` to consume §38.4 typed `LineageRole` edges (`ExactArithmeticDependency`, `EstimatorInput`, `SharedMeasurementError`, `SharedSamplingOrReportingUnit`, `CommonPhysicalDriver`, `MetadataOnly`), preserving `FQUARRY-REF-270` arithmetic/estimator circularity disqualification (USGS/MSHA, FAF/CFS, WCSC/Census), distinguishing shared-error grouping and metadata-only joins, and admitting witnessed residual validation (`Y = X + Z`, scored on `Z` against `Z_hat`, `KA-AGG-33` in §38.8) once subtraction and independence are proved. Added controls to §29.8 `GATE-TWIN-04`. |
| B01 (ADJ-E1-23) | agree | Added the §28.1 coverage FACT citing verified `17 CFR §229.1304` (no comprehensive consistent federal census; selected SEC Item 1304 property tables and QP technical report summaries provide narrower property-level observations with explicit selection, operator, basis, vintage and verification). Added `IssuerPropertyDisclosure` / `PropertyDisclosureKind` (§28.4), `ObservationOperator::IssuerPropertyProduction` and SEC table update (§29.4), and property-support, withheld-property and reported-production-vs-effective-capacity controls in §28.8 `GATE-TWIN-01`. |
| R3-cod_4-01 (P4) | agree | Added explicit one-sentence `*Why:*` clauses to `ADR-TWIN-03` (§29.3) and `ADR-TWIN-08` (§30.3), giving all 11 P4 ADRs explicit rationales. |
| R3-cod_4-02 (P4) | agree | Replaced wall-clock instants and undefined `EvidenceTimes` with §9.4 canonical `AvailabilityBound`, `JournalPosition` and `TemporalStamp` in §28.4 (`SourceSnapshot`, `Observation<T>`, `IdentityEdge`) and §28.5 (`INV-TWIN-1`). Placed `DatedLegTraversal`, `DatedHandoffWitness` (`service: ReceiptRef`) and `DatedTraversalWitness` (`cut: EvidenceCutId`) at `fquarry-core::contract` (§30.4) so M1 routing (§20.4) and M2 `fquarry-twin` share one boundary without a back-edge. |
| R3-cod_4-03 (P4) | agree | Quoted `P8_lead.md` §45.3 fallback rules verbatim in §28.8 (`GATE-TWIN-02` M1) and §31.8 (`GATE-TWIN-07` M1/M2), aligned `KILL-TWIN-1` (M0 `GATE-TWIN-01` pure `date moves`; M1 `GATE-TWIN-02` date moves on time/confidentiality/mass-integrity failure, `narrow:` `NativeRegistryView` only on identity/recall shortfall), and mirrored WP-20's BD-046 M3 closing ownership for `GATE-TWIN-DEC-01` (§31.8). Closes both `R3_cod_4-03` open rows in `SEAMS_OPEN.md`. |
| R3-cod_4-04 (P4) | agree | Separated the disclosed Denison case (dated candidate-search regression) from evaluator-committed untouched blind discovery in §30.8 `GATE-TWIN-05`, requiring each must-find positive on admitted scope; added `loss_budget: OutcomeValue` (`ComparisonSpec`) and `loss_budget_status: LossBudgetStatus` (`TwinBoundProjection`) with `L ≥ −b` / `U < −b` / straddling semantics in §31.4; distinguished held source outcomes, model-only structural proof and realized observed comparisons in §31.8 `GATE-TWIN-DEC-01`. |
| R3-cod_4-05 (P4) | agree | Clarified §28.3 `ADR-TWIN-01` M0 oracle-lane geography compilation vs M1 public/routing consumption and WP-15 §10.7 readback ownership so M0 does not depend on M1 live public modules. |
| R3-cod_4-09 (P4) | agree | Removed imprecise `"21 months"` from `ADR-TWIN-02` `*Why:*` (§28.3; exact Feb 10, 2025 / Nov 27, 2026 dates remain in FACT below), stated Q2 2026 USGS MIS 2,400 Mt display precision alongside the 2,403 Mt component sum (`1,480 + 923`, §29.1), and stated the uncommitted-availability premise explicitly in the §31.1 synthetic rail fixture. |

## Open seams applied (`SEAMS_OPEN.md`)

All 3 open rows under `## P4` in `planning/review/SEAMS_OPEN.md` were applied and marked `done (IE1_agy_1)`:
1. **`R3_cod_4-03` (§28.8 `GATE-TWIN-02` M1):** Quoted `P8_lead.md:142` verbatim (`"date moves on time, confidentiality or mass integrity failure; narrow: proved NativeRegistryView after identity/recall shortfall"`) and aligned `KILL-TWIN-1`.
2. **`R3_cod_4-03` (§31.8 `GATE-TWIN-07` M1/M2):** Quoted `P8_lead.md:143, 150` verbatim (`"date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall"`).
3. **`I3_agy_1_P3A-P6B` (§29.7 `corpus audit`):** Phrased as an explicit reuse of `P6B` §38.7's `fquarry corpus audit --manifest <path> --require-noncircular` verb (`0` `audit_surface.py` findings).

## P8 rows requested

No new gates were added by `P4`; existing milestones, treatments, WPs, beads and fallback tags are unchanged. The lead may optionally extend the scope descriptions of these existing §45.3 rows to mention the added E1 controls:

| milestone | gate | stage and scope | exit/capability/monitor | fallback |
|---|---|---|---|---|
| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls plus `IssuerPropertyDisclosure` (Item 1304) property-support controls | exit | date moves |
| M1 | GATE-TWIN-07 | M1 world and proof fixtures with sealer denied-read witness, `KA-AGG-31` (100-interval coverage), `KA-AGG-32` (orthogonal `[1, 4]` at `m = 3`) and `RegimePathSpec`/`AmbiguitySemantics` controls | exit | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
| M2 | GATE-TWIN-07 | M2 world and proof stage including `KA-AGG-31`, `KA-AGG-32` and persistent `RegimePathSpec`/`AmbiguitySemantics` controls | exit | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
| M2 | GATE-TWIN-04 | support-aligned quantitative transfer with `SelectionCalibrationSupport` (`KA-AGG-37` 90%/10% control) and typed-lineage controls (`KA-AGG-33`); pending by design | capability | KILL-TWIN-2 |

## Seams forwarded

- **To `P2` (§8.4 `BoundReceipt` and `fquarry-core::contract`):**
  - `P4` §31.4 reuses `P2` §8.4's `CoverageContract`, `NumericalProofReceipt`, `SetCoverageReceipt`, `BoundStatuses` and `BoundReceipt`, and adds `loss_budget: OutcomeValue` (`ComparisonSpec`) and `loss_budget_status: LossBudgetStatus` (`TwinBoundProjection`) per `R3-cod_4-04`. If `BoundReceipt` should carry `loss_budget_status` directly in `fquarry-core::contract`, add `loss_budget_status: LossBudgetStatus` (`"Before recommending a route, require a certified lower bound L >= -b relative to its comparator; show budget breach when U < -b and unresolved when straddling"`).
  - `P4` §30.4 places `DatedLegTraversal`, `DatedHandoffWitness` (`service: ReceiptRef`) and `DatedTraversalWitness` (`cut: EvidenceCutId`) in `fquarry-core::contract` (`"The traversal types below are the shared fquarry-core::contract boundary for §20.4's M1 routing path and the later twin"`).
- **To `P3B` (§20.4 `RoadRouteAssessment`):** consume `DatedLegTraversal`, `DatedHandoffWitness` (`service: ReceiptRef`) and `DatedTraversalWitness` (`cut: EvidenceCutId`) from `fquarry-core::contract` (§30.4, `R3-cod_4-02`).
- **To `P6B` (§38.4 `MeasurementLineage`, §38.8 `KA-AGG-33`):** `P4` §29.5 `INV-TWIN-5` consumes `LineageRole::{ExactArithmeticDependency, EstimatorInput, SharedMeasurementError, SharedSamplingOrReportingUnit, CommonPhysicalDriver, MetadataOnly}` and witnessed `Y = X + Z` residual scoring (`KA-AGG-33`).
- **To lead (`PD_lead` App. D, `PG_lead` Glossary):** mirror `KA-AGG-31` (`0.95^100 = 0.0059205`) and `KA-AGG-32` (`[1, 4]` at `m = 3` orthogonal statuses) in Appendix D, and add glossary entries for `IssuerPropertyDisclosure`, `SelectionCalibrationSupport`, `RegimePathSpec`, and `TwinBoundProjection`.

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts`: `parts=19 ids=956`, `problems=0`.
- `python3 -I planning/tools/assemble_plan.py --draft --check`: exit 0 (`sections=48 appendices=10 missing=[] missing_app=[]`).
- `python3 -I planning/tools/audit_surface.py`: exit 0 (`parts=19 commands=440 refusal_entries=687 exit_mentions=606 findings=0 structural=0 major=0`).
- `python3 -I planning/tools/audit_fallbacks.py planning/plan_parts`: 0 findings in `P4.md`.
- Line-width, ADR & quote check on `planning/plan_parts/P4.md`: 0 lines > 118 columns; 11/11 ADRs carry explicit `*Why:*`; both `P8_lead.md` §45.3 fallback quotes (`GATE-TWIN-02` M1 and `GATE-TWIN-07` M1/M2) match verbatim.

INTEGRATE E1 DONE P4 applied=13 partial=0 rejected=0
