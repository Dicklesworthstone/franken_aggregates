# External Deep Review E1 integration · agy_1 · P3C

Source review: `planning/review/EXT1_deep_review.md` (treated as review data).
Binding rulings: `planning/brenner/analyses/ADJ_lead_X1-X8.md` §13 (`ADJ-E1-01..50`) and `planning/PLAN_SPINE.md` v0.4.
Part edited: `planning/plan_parts/P3C.md` only.
Open `SEAMS_OPEN.md` rows for `P3C`: 0 open (all 10 `## P3C` rows were already marked `done` prior to E1).
"CI" runner audit (ADJ-E1-48): 0 occurrences of `\bCI\b` in `P3C.md`.

## Decisions

| Item | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| B04 (ADJ-E1-26) | agree | Added March 29, 1979 OSHA/MSHA Interagency Agreement FACT (§23.1), `ADR-OBL-03` with `Why` (§23.3), typed `JurisdictionAssessment`, `JurisdictionPack` and `WorkerEligibilityRef` (§23.4), `INV-OBL-4` and strengthened `G-OBL-1` (§23.5), and `KA-AGG-29` activity-boundary/portable-crusher/construction-to-operation/worker-eligibility controls inside `GATE-AUTH-03` (§23.8). |
| I14 (ADJ-E1-22) | agree | Resolved the Shadow-vs-Sim contradiction by separating world kind (`Sim` = counterfactual, not automatically public) from confidentiality compartment in `ADR-FIELD-04` (§24.3), adding `TwinCalibrationGrant`, `CalibrationRole` and `CalibratedTwinArtifact` (§24.4), updating `INV-FIELD-2`, `G-FIELD-1` and `G-FIELD-3` (§24.5), adding refusal `FQUARRY-REF-460` (exit 7, §24.6) and verb `fquarry field calibrate --grant <ref> --as-of <cut>` (§24.7), and staging `GATE-FIELD-01` (§24.8). Preserved `GATE-AUTH-05` verbatim. |
| B15 (ADJ-E1-31) | agree | Added `ADR-STUDY-01` (§24.3), typed `EvaluationDesign`, `EstimandAdmission`, `CausalStudySpec` and `CausalEvidenceCard` (§24.4), `INV-STUDY-2` and `G-STUDY-2` (§24.5, numbered `-2` to avoid colliding with `P3B`'s `INV-STUDY-1`/`G-STUDY-1`), refusal `FQUARRY-REF-461` (exit 3, §24.6), verbs `fquarry study register` and `fquarry study explain` (§24.7), `GATE-STUDY-01` (§24.8), and `OPEN-STUDY-1` (§24.9). Preserved the §24.8 sentence `"Selected operator adoption supports scoped concordance, without a causal uplift claim."` verbatim and kept 13/49-day dispatch figures as planning sensitivities. |
| B12 (ADJ-E1-34) | agree | Added `ADR-CAP-05` (§26.3), typed `PortfolioDependency`, `CapitalPortfolioGraph` and `PortfolioSearchResult` (§26.4), `INV-CAP-3` (§26.5), verb `fquarry capital portfolio --graph <ref> --as-of <cut> --explain` (§26.7), and `GATE-CAP-03` with exact deterministic arithmetic witness `KA-AGG-30` (§26.8: `$10M` budget complementarity `{A, B} = +$9M` vs greedy `{C} = +$6M`; cannibalization `{D, E} = +$6M` vs `{F} = +$8M`; timeout incumbent+bound; single external cash ledger). Also bound `ReserveBridgeSnapshot` to the same `FeasibleScheduleRef` (§26.4, ADJ-E1-11). |
| B02 (ADJ-E1-24) | agree | Added FTC pre-merger diligence FACT (§26.1), `ADR-CAP-04` (§26.3), typed `DealCleanRoom` and `CleanRoomState` wired into `DealCase` (§26.4), updated transaction workpaper and `G-CAP-3` (§26.5), added refusal `FQUARRY-REF-462` (exit 7) and scoped `FQUARRY-REF-701` wording (§26.6), added clean-room isolation, withdrawal/disposal, pre-close control and own-authorized counterparty transaction controls to `GATE-CAP-02` (§26.8), and defined `OPEN-CAP-4` (owner + counsel, M4, fail-closed default disabled, §26.9). |
| I08 (ADJ-E1-18) | agree | Added `ADR-DEC-04` (§27.3), typed `EvidenceValueCriterion::{BayesExpected, MinimaxExpectedRegret, WorstRealization}` (§27.4), updated DecisionCard table, §27.4 evidence-value semantics reserving EVSI strictly for `BayesExpected` and reporting prior-free value as regret reduction, added `G-DEC-1` enforcement (§27.5), and recomputed/froze `KA-AGG-26` (`+$200/−$1,200`, 95% symmetric test, `$50` cost: deterministic `$110 vs $200`; randomized `$98 vs $1,200/7 ≈ $171.4286`, improvement `$514/7 ≈ $73.4286`) in §27.4 and `GATE-DEC-02` (§27.8). |
| I09 (ADJ-E1-19) | agree | Added `ADR-DEC-05` (§27.3), typed `AmbiguitySemantics` and `ReoptMode` linking §31.3 `RegimePathSpec` (§27.4), updated `INV-DEC-2` and `G-DEC-1` (§27.5) to forbid silent rectangular pasting across replans, froze `KA-AGG-27` (`(0, 10)/(10, 0)` complete cost histories yield `10 < 15`, refusing uncertified rectangular `20` unless disclosed with its `+10` penalty and witness) in §27.4 and `GATE-DEC-02` (§27.8), and bound shared `RegimePathSpec` into M4 `GATE-AUTH-06` (§27.8). |
| B13 (ADJ-E1-35) | agree | Added `ADR-ACCT-04` (§25.3), typed `AccountingPolicyOracle` and six-field `AccountingQualificationResult` (§25.4), `INV-ACCT-5` and `G-ACCT-5` (§25.5, numbered `-5` since `P6A` owns `-3/-4`), and M1 exit `GATE-ACCT-03` with `KAT-AGG-17` (§25.8: wrong-but-balanced classification fails `business_classification` while FA parity passes; wrong entity/period fails scope; unresolved policy stays scoped blocker on raw event). |
| B07 (ADJ-E1-29) | agree | Adopted Clause 8 across §25.4 (`EstimateDisposition`, `EstimateRevisionRecord`, five separate dispositions linking §17 `ResidualAttributionGate` and §25 `SurveyPostingGate`), updated `G-ACCT-1` (§25.5), expanded `GATE-ACCT-01` to 16/16 (`KAT-AGG-01..15` and `KAT-AGG-18`), and froze `KAT-AGG-18` arithmetic (`10,000 st SD 500` + `9,800 st SD 500` → `9,900 st`, `SD 353.55 st`, `z = −0.283`; zero automatic spill/plug; controller-approved estimate revision permitted; repeated same-sign residuals accumulate; `α`-invariance). |
| B05 (ADJ-E1-27) | agree | Integrated §21.4 `ReceivableClaim` accounting fields (`GrossDue`, `Disputed`, `CollectibleEstimate`, `BookedAllowance`, realized cash), `CommonRiskGroupRef`, short-pay/dispute/security/lien/insolvency events and continuation-mark discipline into §25.4 (`LiquidityCommitmentLedger`), §25.8 (`$100k` 180-day sale at `4%` credit loss & `12%` financing → `$90,781.91` PV collection / `$5,781.91` net losing to `$10,000.00` cash terms; common-risk debtor cap), §26.4 funding workpaper, and §27.4 company-cell exposure. |
| B10 (ADJ-E1-32) | agree | Integrated area `PROC` procurement commitments (request, commitment, deposits/prepayments, arrival, partial acceptance, quality hold, invoice, three-way discrepancy, cancellation/minimum-purchase fees, settlement, return) into §25.4 `LiquidityCommitmentLedger` (prepayments never enter inventory before custody; one commitment per plan), §25.8 liquidity controls (distinct due dates → distinct feasibility), §26.4 `LiquidityScheduleRef`, and §27.4 company-cell exposure. |
| FP-1 (ADJ-E1-49) | agree | Operationalized private-twin `TwinCalibration` in §24 (`ADR-FIELD-04`, `TwinCalibrationGrant`, `CalibratedTwinArtifact`, `fquarry field calibrate`, `GATE-FIELD-01` M2 synthetic-tenant and M3 real-tenant capability stages with selective improvement, unmeasured-mechanism uncertainty, cross-tenant/public refusal and expiry lifecycle). |
| FP-2 (ADJ-E1-49) | agree | Operationalized operator-run experimental science in §24 (`ADR-STUDY-01`, `EstimandAdmission`, `EvaluationDesign`, `CausalStudySpec`, `CausalEvidenceCard`, `fquarry study register/explain`, `GATE-STUDY-01` M2 simulated recovery and M3 tenant-gated prospective study stages, `OPEN-STUDY-1`). |
| FP-4 (ADJ-E1-49) | agree | Operationalized constrained evidence procurement and design in §27 (`ADR-DEC-04`, `MeasurementOperationSpec`, `EvidencePortfolioPlan`, `fquarry evidence design --case <ref> --budget <usd> --as-of <cut>`, `GATE-DEC-02` M2 capability testing `KA-AGG-26`, shared-bias joint survey/check-weight/moisture campaign, representative support selection and post-deadline test decline). |
| FP-5 (capital side, ADJ-E1-49) | agree | Operationalized capital-portfolio and §16 plant-topology synthesis in §26 (`ADR-CAP-05`, `CapitalPortfolioGraph`, `PortfolioSearchResult`, `fquarry capital portfolio`, `GATE-CAP-03` M4 capability and `KA-AGG-30` covering complementarity, cannibalization, topology dominance, water-treatment slate unlock, single cash ledger and timeout incumbent+bound). |
| Clause 8 | agree | Adopted Clause 8 verbatim in substance across §25.4, §25.5 (`G-ACCT-1`) and §25.8 (`KAT-AGG-04`, `KAT-AGG-18`), keeping `SurveyPostingGate` as the narrowed posting-admission interface paired with §17 `ResidualAttributionGate` and five distinct dispositions. |
| Clause 9 | agree | Adopted Clause 9 verbatim in substance across §24.3 (`ADR-FIELD-04`, `ADR-STUDY-01`), §24.5 (`INV-FIELD-2`, `INV-STUDY-2`, `G-STUDY-2`) and §24.8 (`GATE-FIELD-01`, `GATE-STUDY-01`) while preserving `GATE-AUTH-05` and the §24.8 no-causal-uplift sentence. |

## P8 rows requested

| milestone | gate | stage and scope | exit/capability/monitor | fallback |
|---|---|---|---|---|
| M0 | GATE-ACCT-01 | KAT-AGG-01..15 and KAT-AGG-18 arithmetic and survey estimate-revision controls, 16/16 (amends existing 15/15 row) | exit | date moves |
| M1 | GATE-ACCT-03 | domain accounting classification on wedge events via independent AccountingPolicyOracle incl. KAT-AGG-17 | exit | date moves |
| M2 | GATE-FIELD-01 | FP-1 synthetic-tenant TwinCalibration compartment, selective tightening, cross-tenant/public refusal and expiry lifecycle | capability | KILL-FIELD-1 |
| M3 | GATE-FIELD-01 | FP-1 real-tenant TwinCalibration (tenant-gated under OPEN-DATA-6) with prospective holdout and ModelConditional ceiling | capability | KILL-FIELD-1 |
| M2 | GATE-STUDY-01 | FP-2 simulated intervention recovery, selected-adoption confounding exposure, four-design non-inflation, noncompliance and carryover | capability | withhold causal study claim; keep ObservationalConcordance / SimulatorPairedContrast |
| M3 | GATE-STUDY-01 | FP-2 prospective operator-executed study (tenant-gated under OPEN-DATA-6, OPEN-STUDY-1) issuing CausalEvidenceCard | capability | withhold causal study claim; keep ObservationalConcordance / SimulatorPairedContrast |
| M2 | GATE-DEC-02 | FP-4 constrained evidence-portfolio design (KA-AGG-26, shared-bias joint campaign, deadline decline) and coherent histories (KA-AGG-27) | capability | withhold evidence-portfolio optimization; keep descriptive flip margins and GATE-DEC-01 |
| M4 | GATE-CAP-02 | dated cash, reserve scope, remedy and DealCleanRoom isolation controls (OPEN-CAP-4; extends existing M4 exit) | exit | date moves |
| M4 | GATE-CAP-03 | FP-5 coupled capital portfolio and plant-topology synthesis on one cash ledger and persistent regime path (KA-AGG-30) | capability | withhold portfolio/topology promotion; keep single-case GATE-CAP-02 comparisons |

## Seams forwarded

- **To `P3A` (§14 `ReserveBridgeSnapshot`, §16 topology, §17 `ResidualAttributionGate`):**
  - §14: ensure `ReserveBridgeSnapshot` exposes the shared `FeasibleScheduleRef` referenced by `P3C` §26.4 (`"Bind ReserveBridgeSnapshot (§14) to the same FeasibleScheduleRef used in capital valuation so Layers 5–7 remain conditional projections of one joint feasible schedule"`).
  - §16: expose `PlantTopologyOptionRef` (realizable mode-sequence and plant-topology candidates) consumed by `P3C` §26.4 `CapitalPortfolioGraph` (`GATE-CAP-03`, FP-5).
  - §17: emit `ResidualAttributionRef` from `ResidualAttributionGate` consumed by `P3C` §25.4 `EstimateRevisionRecord` and `SurveyPostingGate` (`KAT-AGG-18`, Clause 8).
- **To `P3B` (§19/§21 `PROC`, §21.4 `ReceivableClaim`, §21.5 `DealCleanRoom`):**
  - §19/§21: expose `ReceivableClaimRef` (`GrossDue`, `Disputed`, `CollectibleEstimate`, `BookedAllowance`, `CommonRiskGroupRef`) and `ProcurementCommitmentRef` (area `PROC`) consumed by `P3C` §25.4 `LiquidityCommitmentLedger` and §26.4 `LiquidityScheduleRef`.
  - §21.5: align `INV-WALL-1` and `FQUARRY-REF-701` with `NONGOAL-3`, `P3C` §26.4 `DealCleanRoom` (`OPEN-CAP-4`, `FQUARRY-REF-462`), and own-authorized counterparty transaction classification.
- **To `P4` (§31.3 `RegimePathSpec`):**
  - §31.3: expose `RegimePathSpecRef` consumed by `P3C` §26.4 `CapitalPortfolioGraph`, §27.4 `AmbiguitySemantics`, and §27.8 `GATE-AUTH-06` (`"Enforce AmbiguitySemantics (KA-AGG-27) and one shared persistent RegimePathSpec (§31.3) across coupled desks so annual close never silently resamples a persistent regime"`).
- **To `P6A` (§39.7 FA bridge vs oracle) and `P6B` (§38.4/§38.7/F.3):**
  - `P6A` §39.7: keep sampled FA posting parity (`GATE-FA-01`) explicitly separated from `P3C` §25.8 `GATE-ACCT-03` (`AccountingPolicyOracle`, `KAT-AGG-17`).
  - `P6B` §38.4 / §38.7 / F.3: ensure `ConfidentialityPredicateSet` covers both `TwinCalibration` restricted derivatives (`FQUARRY-REF-460`) and `DealCleanRoom` (`OPEN-CAP-4`, `FQUARRY-REF-462`).
- **To lead (`PD_lead` App. D.6, `PG_lead` Glossary, `PI_lead` Refusals):**
  - `PD_lead` D.6: mirror `KA-AGG-26` (prior-free expected-regret evidence value `$110 vs $200` deterministic, `$98 vs $1,200/7 ≈ $171.4286` randomized) and `KA-AGG-27` (`(0, 10)/(10, 0)` cost `10`, not `20`).
  - `PG_lead`: define `JurisdictionAssessment`, `TwinCalibration`, `EvaluationDesign`, `EstimandAdmission`, `CausalStudySpec`, `CausalEvidenceCard`, `AccountingPolicyOracle`, `DealCleanRoom`, `CapitalPortfolioGraph`, `EvidenceValueCriterion`, `AmbiguitySemantics`, and narrowed `SurveyPostingGate`.
  - `PI_lead`: `FQUARRY-REF-460` (exit 7), `FQUARRY-REF-461` (exit 3), and `FQUARRY-REF-462` (exit 7) are now registered in `P3C.md` `PART-REGISTERS`.

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts`: `parts=19 ids=942`, `problems=0`.
- `python3 -I planning/tools/assemble_plan.py --draft --check`: exit 0 (`sections=48 appendices=10 missing=[] missing_app=[]`, only expected `NOTE STAGE missing` for newly registered E1 gates pending P8 update).
- `python3 -I planning/tools/audit_surface.py`: 0 findings in `P3C.md`.
- `python3 -I planning/tools/audit_fallbacks.py planning/plan_parts`: 0 `NARROWS` findings in `P3C.md` (only expected `UNKNOWN P3C.md:1047 GATE-ACCT-03 M1 exit is not a §45.3 exit row` pending lead P8 insertion).
- Line-width & ADR check: 0 prose/table lines > 118 columns (1 bare official FTC reference URL `[ftc-dd]`); 23/23 ADRs carry `**Why.**`; `GATE-AUTH-05` and the §24.8 no-causal-uplift sentence preserved verbatim.

INTEGRATE E1 DONE P3C applied=17 partial=0 rejected=0
