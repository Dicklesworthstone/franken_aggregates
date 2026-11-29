# R6 review — agy_2 on P3C (§§23–27) and P4 (§§28–31)

Round 6 steady-state confirmation, pane `agy_2`. Read `PLAN_SPINE.md` v0.4, `ADJ_lead_X1-X8.md` (incl. §13),
`MO-PLAN-WRITE.md`, `MO-PLAN-REVIEW.md`, `MO-R6-NOTE.md`, `P3C.md` and `P4.md` in full, `R5_cc_4_on_P3C-P4.md`,
`R5_cc_1_on_P6A-P6B.md`, `I5_lead_R5_parts.md`, `I5_lead_P01-P7-P8-PD.md`, `SEAMS_OPEN.md`, and `P8_lead.md`
(§45.3, §46.2, §47). Generated the bead graph with `python3 -I tools/plan_to_beads.py` under scratch
(`/Volumes/SANDISK_SSD/tmp/franken_aggregates_review/agy_2/beads`) and audited all P3C/P4 bead bodies,
dependencies, cross-part Rust definitions, section references, and arithmetic fixtures with `python3 -I`.

Verdict: every R5 change targeting P3C and P4 landed as logged in `I5_lead_R5_parts.md`, all stage rows and
bead dependencies are consistent and cycle-free, and every recomputed numeric fixture matches its printed value.
Five implementation-changing seams remain (0 structural, 2 major, 3 minor), mostly from concurrent Round-5 or
E1 edits across parts: a three-way collision on `INV-STUDY-2` (P3C ↔ P4 ↔ P5), a duplicate field-incompatible
`SelectionCalibrationSupport` struct (P4 ↔ P2), one stray ID alias in `LiquidityCommitmentLedger` (P3C ↔ P3B),
the missing §25 side of R5-cc_1-01's `KAT-AGG-19` local roster half on `CloseCell.expected_effects`, and a
crate-DAG edge from `DisclosedReserveResourceTable` into `fquarry-plant` via `ReservePriceBasis`.

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R6-agy_2-01 | P3C:§24.4–24.5, P4:§31.4–31.5 (P5 §32.4) | seam | major | Reconcile `INV-STUDY-2` with `ComparisonSpec`/`TwinBoundProjection`, P5's season/research receipts and M1 core ownership |
| R6-agy_2-02 | P4:§29.4 (P2 §11.4) | seam | major | Remove duplicate, field-incompatible `SelectionCalibrationSupport` in P4 §29.4 and reuse P2 §11.4's canonical type |
| R6-agy_2-03 | P3C:§25.4 (P3B §21.4, P5 §32.5) | seam | minor | Use `DebtorRiskGroupId` instead of undefined `CommonRiskGroupRef` in `LiquidityCommitmentLedger` |
| R6-agy_2-04 | P3C:§25.8 (P6A §39.7, P8 §45.3) | seam | minor | Reflect R5-cc_1-01's `KAT-AGG-19` local roster half on `CloseCell.expected_effects` in §25.8 `GATE-FA-01` |
| R6-agy_2-05 | P4:§28.4, P3A:§14.4 | implementability | minor | Place `ReservePriceBasis` in `fquarry-core::contract` so §28 `DisclosedReserveResourceTable` does not pull `fquarry-plant` |

## Changes

### R6-agy_2-01 — Reconcile `INV-STUDY-2` with P4 §31.4, P5 §32.4 and M1 `fquarry-core::contract` ownership (P3C §24.4–24.5, P4 §31.4–31.5)

**Analysis.** Two concurrent Round-5 edits (`R5-cc_4-01` on P3C and `R5-cc_3-07` on P5) plus P4 §31.4 leave a
three-way implementation contradiction around `INV-STUDY-2`:

1. **P4 §31.4 lacks the fields `INV-STUDY-2` enforces.** `R5-cc_4-01` updated `INV-STUDY-2` (P3C.md:527–533) so
   that every evaluation declares one `EvaluationDesign`, links a variant-matching `EvaluationEvidence`, and
   binds a frozen protocol that explicitly includes *"the §31.4 `ComparisonSpec` for a twin comparison"*,
   refusing with `FQUARRY-REF-461` (exit 3) on any missing or mismatched design, evidence or protocol. Yet
   neither `ComparisonSpec` (P4.md:987–996), `TwinBoundProjection` (P4.md:1006–1010) nor `P2 §8.4`'s
   `BoundReceipt` / `NumericalProofReceipt` carries `EvaluationDesign` or `EvaluationEvidence`, and P4 never
   cites `INV-STUDY-2` or `FQUARRY-REF-461`. An implementer following both parts would either reject every
   `fquarry twin bound` call with 461 or invent undeclared fields.
2. **`INV-STUDY-2`'s closed three-protocol list rejects P5's season and research receipts.** Concurrently in
   Round 5, `R5-cc_3-07` added `evaluation_evidence: EvaluationEvidence // §24.4; variant equals evaluation
   (INV-STUDY-2)` to both `IntegratedSeasonReceipt` (P5.md:300–310) and `MultiFirmResearchAcceptanceReceipt`
   (P5.md:321–329). Neither receipt holds an `EstimandAdmission`, `ConfirmationRequest` or `ComparisonSpec`;
   their frozen protocols are `IntegratedSeasonManifest` (`manifest: IntegratedSeasonManifestRef`) and
   `ResearchCharter` / `MultiFirmResearchRequest` (`charter: ResearchCharterRef`). Read literally,
   `INV-STUDY-2` refuses both receipts with `FQUARRY-REF-461`.
3. **M1 crate ownership of §24.4's shared study types is unstated.** P3C.md:405 frames §24.4 under the M2
   `fquarry-field` unlock, and line 461 comments `EvaluationEvidence` as shared by `§§20–21 and §32` (omitting
   `§31`). Yet M1 crates `fquarry-market` (WP-15 `DispatchEvaluationReceipt`, WP-29 `ComparisonSpec` /
   `TwinBoundProjection`) and `fquarry-gym` (WP-16 `ConfirmationRequest` / `Receipt`) require `EvaluationDesign`,
   `EvaluationEvidence` and `EstimandAdmission` at M1, before `fquarry-field` or `fquarry-decide` unlock at M2
   (`GATE-SCOPE-01`, `P6A §36.4`).

**Rationale.** Placing `EvaluationDesign`, `EvaluationEvidence` and `EstimandAdmission` in
`fquarry-core::contract` (the same pattern P4 §30.4 uses for `DatedTraversalWitness` and P3C §27.4 uses for
`DecisionCard`) makes the M1 crate graph lawful. Adding `IntegratedSeasonManifest` and `ResearchCharter` /
`MultiFirmResearchRequest` to `INV-STUDY-2`'s protocol list aligns P3C with `R5-cc_3-07` in P5. Adding
`evaluation: EvaluationDesign` to `ComparisonSpec` and `evaluation` + `evaluation_evidence` to
`TwinBoundProjection` (mirroring P5 §32.4's `ConfirmationRequest`/`Receipt` and P3B §20.4's
`DispatchEvaluationReceipt`) makes `fquarry twin bound` satisfy ADJ-E1-31 and `INV-STUDY-2` without guessing.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -405,6 +405,9 @@
 **DESIGN.** Persist the §33 `FieldBatch` at the `fquarry-field` M2 unlock. Its manifest binds source and
 grant, schema/driver digest, payload digest and size, site/asset/sequence namespace, native unit and
 calibration, expected and observed windows, known and received cut, explicit misses, rejects and supersession.
+Shared evaluation types consumed at M1 (`EvaluationDesign`, `EvaluationEvidence` and `EstimandAdmission`;
+§§20, 31–32) live in `fquarry-core::contract`, while field batches, calibration artifacts and study specs
+unlock with `fquarry-field` and `fquarry-decide` at M2 (§36.4).
 CAS access follows §13. Custody outputs use §17 and the single §25 seam. Scope-aware readers get stable,
 projection-local IDs and source/evidence references. Every field and twin query projects P2 §13.4's
 `ReadCutEvidence`, and P5 §34's `QueryReadStamp` and `ServiceObjective` receipts reuse it. Observation age
@@ -458,7 +461,7 @@
     OperatorRandomizedTrial,
     QualifiedQuasiExperiment,
 }
-enum EvaluationEvidence { // shared by §§20–21 and §32; its variant must equal the declared design
+enum EvaluationEvidence { // fquarry-core::contract; shared by §§20–21, §31 and §32; variant equals design
     SimulatorPairedContrast(ScenarioPairSpecRef),
     ObservationalConcordance(ObservationDesignRef),
     OperatorRandomizedTrial(CausalEvidenceCardRef),
@@ -527,10 +530,12 @@
 - **INV-STUDY-2.** Each evaluation declares one `EvaluationDesign` (`SimulatorPairedContrast`,
   `ObservationalConcordance`, `OperatorRandomizedTrial` or `QualifiedQuasiExperiment`) and links one
   `EvaluationEvidence` whose variant equals that design: a scenario pair, an observation design or a
-  `CausalEvidenceCard` (ADJ-E1-31, Clause 9). It binds exactly one frozen protocol: an `EstimandAdmission` for a
-  real-world operating estimand or a gate that registers one (P3B §20.8 GATE-DISP-02, §21.3), the §32
-  `ConfirmationRequest` for a sealed gym contrast, or the §31.4 `ComparisonSpec` for a twin comparison. A missing
-  or mismatched design, evidence or protocol refuses with FQUARRY-REF-461 (exit 3). A read-only collector records
+  `CausalEvidenceCard` (ADJ-E1-31, Clause 9). It binds exactly one frozen protocol: an `EstimandAdmission` for
+  a real-world operating estimand or a gate that registers one (P3B §20.8 GATE-DISP-02, §21.3), the §32.4
+  `ConfirmationRequest` for a sealed gym contrast, `IntegratedSeasonManifest` for an integrated season,
+  `ResearchCharter` / `MultiFirmResearchRequest` for fictional multi-firm research, or the §31.4
+  `ComparisonSpec` for a twin comparison. A missing or mismatched design, evidence or protocol refuses with
+  FQUARRY-REF-461 (exit 3). A read-only collector records
   an operator-executed intervention
   without manufacturing its counterfactual or adding actuators (NONGOAL-1). Unknown adherence never becomes
   treatment compliance, retrospective replay never emits a field-causal receipt, and null or adverse findings
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -989,6 +989,7 @@
     proposed: PolicyArtifactId,
     comparator: PolicyArtifactId,
     information: InformationContractId,
+    evaluation: EvaluationDesign,        // §24.4 (fquarry-core::contract); bound by INV-STUDY-2
     outcome: ValueMeasurand,
     minimum_margin: OutcomeValue,
     loss_budget: OutcomeValue,
@@ -1005,6 +1006,8 @@
 // NumericalProofStatus) and BoundReceipt; TwinBoundProjection adds derived routing + loss budget.
 struct TwinBoundProjection {
     receipt: BoundReceipt,               // §8.4: numerical + coverage + orthogonal BoundStatuses
+    evaluation: EvaluationDesign,        // must match ComparisonSpec::evaluation (INV-STUDY-2)
+    evaluation_evidence: EvaluationEvidence, // §24.4; variant equals `evaluation` (INV-STUDY-2)
     disposition: BoundDisposition,       // derived strictly from receipt.statuses
     loss_budget_status: LossBudgetStatus, // Satisfied, Breached or Unresolved at the registered cut
 }
@@ -1083,5 +1086,7 @@
 - **INV-TWIN-8** Identical observations at the action cut imply an identical decision rule for every admitted
   latent world. Nonemptiness, full variant coverage, paired feasibility and independent proof are prerequisites
-  to universal comparisons. Observation equivalence is tested even for exact enumerators.
+  to universal comparisons. Observation equivalence is tested even for exact enumerators. Every `ComparisonSpec`
+  and `TwinBoundProjection` also satisfies §24.5 `INV-STUDY-2` (one `EvaluationDesign` and variant-matching
+  `EvaluationEvidence`; missing or mismatched design/evidence refuses §24.6 `FQUARRY-REF-461`, exit 3).
 - **INV-TWIN-9** Published inputs, sealed generation, evaluation receipts and announced public outcomes have
   their own evidence and custody. Keep seeds, full world variants and scorer truth inside `fquarry-sealer`.
```

### R6-agy_2-02 — Remove duplicate, field-incompatible `SelectionCalibrationSupport` in P4 §29.4 (P4 §29.4; seam with P2 §11.4)

**Analysis.** An automated scan of every Rust code block across all 19 plan files shows that
`SelectionCalibrationSupport` is the **only** duplicate Rust struct definition in the entire plan, and its two
definitions are incompatible on every field:

| Aspect | P2 §11.4 (`P2.md:726–730`, M0/M1 owner) | P4 §29.4 (`P4.md:368–375`, M2 twin) |
|---|---|---|
| Rule | `selection_rule: FrozenSelectionRuleRef` | `selection_rule: PolicyArtifactId` |
| Benefit | `benefit_band: OutcomeRangeRef` | `claimed_benefit_range: OutcomeEnclosure` |
| Constraints | `binding_constraints: ConstraintPopulationRef` | `binding_constraint: ConstraintKind` |
| Strata | `protected_strata: EconomicStrataRef` | `protected_strata: Vec<EconomicStratumId>` |
| Tail | `tail: TailSpec` | `relevant_tail: TailSpecRef` |
| Width | `width_control: WidthRuleRef` | `width_control: SharpnessBudgetRef` |
| Evaluation | `evaluation: HeldEvaluationRef` | *(omitted)* |

`P2 §11.4` is the canonical M0/M1 owner already consumed by `P2.md:734` (`CalibrationRecord`), `P5.md:231`
(`PromotionSupport`, citing `§11.4`) and P3A §§16–17. Moreover, P4's `selection_rule: PolicyArtifactId` cannot
represent a non-policy national transfer rule in `GATE-TWIN-04`, whereas P2's `FrozenSelectionRuleRef` covers
both policy artifacts and twin transfer selection rules.

**Rationale.** Deleting P4's duplicate definition and typing `ValidationSplit.selection_support` with P2 §11.4's
`SelectionCalibrationSupportRef` gives `fquarry-ledger`, `fquarry-gym` and `fquarry-twin` one schema and matches
the reuse convention P4 §31.4 already uses for P2 §8.4's `BoundReceipt`.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -365,21 +365,14 @@
     discrepancies: Vec<ReconciliationIssue>,
 }
 
-struct SelectionCalibrationSupport {
-    selection_rule: PolicyArtifactId,
-    protected_strata: Vec<EconomicStratumId>, // near-spec, saturated terminal, wet feed, peak window
-    claimed_benefit_range: OutcomeEnclosure,
-    binding_constraint: ConstraintKind,
-    relevant_tail: TailSpecRef,
-    width_control: SharpnessBudgetRef,
-}
-
+// Reuses §11.4 SelectionCalibrationSupport / SelectionCalibrationSupportRef (ADJ-E1-20), covering
+// protected strata (near-spec, saturated terminal, wet feed, peak window, unseen regimes, reserve phases).
 struct ValidationSplit {
     input: FrozenCorpusId,
     holdout_commitment: Digest, // private custody; a published form is a §13.4 PublicHidingCommitment
     groups: MeasurementAndOwnerBlocks,
     ancestry_audit: ValidationAncestryReceiptRef,
     baseline: BaselineSlateId,
     scoring: ScoringProtocolId,
-    selection_support: Option<SelectionCalibrationSupport>, // ADJ-E1-20
+    selection_support: Option<SelectionCalibrationSupportRef>, // §11.4 SelectionCalibrationSupport (ADJ-E1-20)
 }
```

### R6-agy_2-03 — Use `DebtorRiskGroupId` in `LiquidityCommitmentLedger` (P3C §25.4; seam with P3B §21.4, P5 §32.5)

**Analysis.** `P3B.md:1119` (`ReceivableClaim.common_risk`) and `P5.md:493` (`ReceivableContinuationMark.debtor_group`)
both identify a common-risk debtor exposure group with `DebtorRiskGroupId`, and `P3B.md:1242` states that P3C §§25–26
read `ReceivableClaimRef` and `ProcurementCommitmentRef` without copying them. In `P3C.md:811`, however,
`LiquidityCommitmentLedger` declares `common_risk_groups: Vec<CommonRiskGroupRef>`. `CommonRiskGroupRef` appears
nowhere else in the plan. Following `P3C.md:811` literally causes an implementer to mint a second incompatible ID
type for the same debtor-group cap, breaking ADJ-P-4's single typed ID namespace.

**Rationale.** Replacing `CommonRiskGroupRef` with `DebtorRiskGroupId` binds §25's liquidity ledger directly to
the debtor-group key that §21 and §32 already use.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -808,7 +808,7 @@
 struct LiquidityCommitmentLedger {
     horizon: EffectiveInterval,
     receivables: Vec<ReceivableClaimRef>, // §21.4 GrossDue/Disputed/Collectible/Allowance
-    common_risk_groups: Vec<CommonRiskGroupRef>,
+    common_risk_groups: Vec<DebtorRiskGroupId>, // §21.4 common-risk debtor caps (shared with §32.5)
     procurement_commitments: Vec<ProcurementCommitmentRef>, // area PROC (§§19, 21)
     dated_cash_flows: DatedCashFlowRef,
 }
```

### R6-agy_2-04 — Reflect R5-cc_1-01's `KAT-AGG-19` local roster half on `CloseCell.expected_effects` in §25.8 (P3C §25.8; seam with P6A §39.7, P8 §45.3)

**Analysis.** `R5-cc_1-01` split `KAT-AGG-19` so its *local roster half* (controls 1–4 and 6, including the
equal-gross 172,500-cent child swap and the empty-roster zero-population declaration) runs at `455fd0fd` in M0
(`BD-016`) and M1 (`BD-042`), while its *native half* stays `Ineligible` until a manifest-capable FA pin is
admitted. `P6A.md:1020–1022` specifies that the local roster half runs directly against *§25's
`CloseCell.expected_effects`* (as well as `FaPopulationManifestEval.expected_roster` and the slot roster under
`G-ACCT-4`). `P6A.md`, `P7_lead.md` and `P8_lead.md` all carry this split, but `P3C.md` — which owns
`CloseCell.expected_effects` (§25.4) and restates the M0 `BD-016` and M1 `BD-042` `GATE-FA-01` acceptance terms
at §25.8 (lines 1100–1118) — never mentions `KAT-AGG-19`. An implementer designing `CloseCell.expected_effects`
(`EffectManifestRef`) from §25 alone would miss that M0 `BD-016` and M1 `BD-042` require key-level child rosters,
child commitments and an explicit supported zero-population declaration rather than totals alone.

**Rationale.** Cross-referencing §39.7's `KAT-AGG-19` split in §25.8's M0 and M1 `GATE-FA-01` paragraphs keeps
the §25 owner of `CloseCell.expected_effects` aligned with `P6A`, `P7` and `P8` without duplicating the fixture.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -1106,12 +1106,17 @@
 tuple, and read-side lookup after lost acknowledgment and grant rotation. The X7 binary differed from the
 pin. Reproduce the diagnostics at the pin and measure encoded bytes, rows and summary legs. The canonical
 detail cap is 8,192 B (E414, ADJ-X7-1/8).
+Also run §39.7 `KAT-AGG-19`'s local roster half (controls 1–4 and 6, including the equal-gross child swap and
+supported zero-population declaration) against `CloseCell.expected_effects` at `455fd0fd`; its native half
+stays `Ineligible` until `OPEN-PROG-3` admits a manifest-capable pin.
 
 At M1 exit (`WP-18 / BD-042`), pair the runtime checks with the M1 exit `GATE-VERIFY-03` for the same pinned
 build. Exercise abort, restart, exact recovery, duplicate balanced journals and wrong receipts through the
 normal runtime command. Require a nonempty held fold sample tied exactly to the cent and account for its
-source roster. Lose the acknowledgment for a native AR item, then move the cutoff and offer that item under
-a different summary part. Require zero second sends, one original entry after recovery and close blocked
-while that entry's status is unknown. A separately owed carrier AP item remains eligible. Also recognize two
+source roster, including §39.7 `KAT-AGG-19`'s local roster half on the runtime path (native half only on an
+admitted manifest-capable pin). Lose the acknowledgment for a native AR item, then move the cutoff and offer
+that item under a different summary part. Require zero second sends, one original entry after recovery and
+close blocked while that entry's status is unknown. A separately owed carrier AP item remains eligible. Also
+recognize two
 custody transitions of 35 and 25 dry st against one 60-st release. Require two AR recognition effects in all,
 with zero additional effects when the first transition is presented again in a summary slot.
```

### R6-agy_2-05 — Place `ReservePriceBasis` in `fquarry-core::contract` so §28 does not depend on `fquarry-plant` (P4 §28.4, P3A §14.4)

**Analysis.** `R5-cc_4-09` added `DisclosedReserveResourceTable` to `P4.md:117–124` (§28.4) with
`price_basis: Vec<ReservePriceBasis>, // the disclosed price (P3A §14.4 type)`. `ReservePriceBasis` is currently
defined in `P3A.md:122–125` (`fquarry-plant::deposit`, M1 `WP-14`). However, `DisclosedReserveResourceTable` is
exercised at M0 in `GATE-TWIN-01` (`WP-10 / BD-021.14`, `fquarry-verify::known_answers`), at M1 in `WP-29 / BD-051`
(`fquarry-market::public` and `fquarry-ingest::spine`), and at M2 in `WP-20` (`fquarry-twin`). None of `WP-10`,
`WP-08` (`fquarry-ingest`, separate closure), `WP-29` or `WP-20` depends on `WP-14` (`fquarry-plant`, P8 §46.2).
Importing `ReservePriceBasis` from `fquarry-plant` therefore creates a forbidden cross-domain / cross-milestone
dependency under `GATE-SCOPE-01` and `P6A §36.4` ("Domain packages share interfaces through core"). Every field
of `ReservePriceBasis` (`ProductCategoryId`, `RegionId`, `UnitRate`, `FreightBasis`, `AggTime`, `PriceAuthority`)
is already a `fquarry-core` type.

**Rationale.** Placing `ReservePriceBasis` in `fquarry-core::contract` (the same rule ADJ-X5-7 already uses for
qualification types and P4 §30.4 uses for `DatedTraversalWitness`) lets `fquarry-verify` (M0), `fquarry-plant`
(§14), `fquarry-market::public` / `fquarry-twin` (§28) and `fquarry-capital` (§26) share one definition with zero
illegal crate edges.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -117,7 +117,7 @@
 struct DisclosedReserveResourceTable { // Item 1304(d) Tables 1–2 as filed
     as_of: AggTime,                      // end of the most recent fiscal year, ¶(d)(1)
     point_of_reference: String,          // selected by a qualified person, ¶(d)(1)
-    price_basis: Vec<ReservePriceBasis>, // the disclosed price (P3A §14.4 type)
+    price_basis: Vec<ReservePriceBasis>, // fquarry-core::contract (shared with §§14, 26)
     rows: Vec<(SkMaterialClass, QuantityRange)>, // resources exclusive of reserves, ¶(d)(2)
     royalty_portion_only: bool,          // ¶(d)(3)
     technical_report_summary: Option<SourceSnapshotId>, // ¶(f)
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -119,7 +119,7 @@
     EconomicallyRecoverableFeed, SpecCompliantSaleable, MarketAbsorbable,
 }
 pub enum BridgeFormula { AdditiveSequential, Multiplicative }
-pub struct ReservePriceBasis {
+pub struct ReservePriceBasis { // fquarry-core::contract (shared with §§26, 28)
     pub product_category: ProductCategoryId, pub region: RegionId, pub price_per_st: UnitRate,
     pub freight_basis: FreightBasis, pub effective_fy_end: AggTime, pub authority: PriceAuthority,
 }
```

## Rulings challenged

None. All five changes tighten cross-part type ownership and Round-5 integration under existing rulings
(`ADJ-P-1`, `ADJ-P-4`, `ADJ-E1-20`, `ADJ-E1-23`, `ADJ-E1-27`, `ADJ-E1-31`, `ADJ-E1-36`).

## Checked and fine

- **R5 landing audit (`I5_lead_R5_parts.md`).** Verified all 11 items from `R5_cc_4_on_P3C-P4.md` and the P4/P6B
  hunks from `R5_cc_1_on_P6A-P6B.md` (`R5-cc_1-02/-03/-04`) directly against `P3C.md`, `P4.md`, `P3B.md`,
  `P6B.md` and `P8_lead.md`: `ADR-STUDY-01` & `INV-STUDY-2` (`-01`, seam tightened above); `GATE-ACCT-03` M1
  scope, `bridge_identity`, `KAT-AGG-17` (a)/(b)/(c) and the M2 liquidity discounting fixture (`-02`); the
  9-row `BoundDisposition` derivation table and `KA-AGG-32` `ExactPhysicalScope`/boundary cases (`-03`,
  exhaustively checked across all 1,080 `BoundStatuses` tuples with `python3 -I`); `GATE-CAP-02` `DealCleanRoom`
  controls conditioned on `OPEN-CAP-4` (`-04`); `P3B §20.5` `INV-STUDY-2`/`G-STUDY-2` (`-05`); E1 gate WP/bead
  and program-kill alignment (`KILL-PROG-FIELD-CAL`, `KILL-PROG-STUDY`, `KILL-PROG-PORTFOLIO`) plus `KA-AGG-29`
  4/4 (`-06`); `G-ACCT-5` refusals 439/438 (`-07`); `G-CAP-4` reserve-schedule and regime-path checks verified
  against `P3A §14.4/§16.4` and `P4 §31.4` (`-08`); `DisclosedReserveResourceTable`, `PropertySelectionScope`
  and `IssuerDisclosureSelection` (`-09` + `cc_1-03`, crate placement tightened above); `GATE-TWIN-01` 5/5
  property-support controls in P4 and P8 (`-10`); §27 `ReadCutEvidence` projection and 302 refusal (`-11`);
  `SharedSamplingUnit` and `KA-AGG-33` controls (`cc_1-04`); and P6B's `FQUARRY-REF-460/462` parity (`cc_1-02`).
- **Stage register, WPs and beads (`P8_lead.md`, `plan_to_beads.py`).** Ran `python3 -I tools/plan_to_beads.py`
  under scratch (`beads=81 stage_rows=164 wps=38 edges=293 sinks_besides_BD-047=[]`, zero cycles). Every P3C/P4
  home and touched gate matches `P8 §45.3` on milestone, treatment, fallback, WP and bead; all M0 (`BD-021.01`,
  `BD-021.02`, `BD-021.14`, `BD-016`) and M1 (`BD-040`, `BD-042`, `BD-049`, `BD-051`, `BD-062`) exit beads reach
  `BD-025`, `BD-064`, `BD-065` and `BD-044` with all required dependencies.
- **Validators and arithmetic.** Read-only runs of `audit_fallbacks.py` (93 exit stages, 0 findings),
  `audit_surface.py` (453 commands, 722 refusal entries, 0 findings), `check_adr_rationale.py` (164/164),
  `assemble_plan.py --check` (15,998 lines, 0 missing) and a full `GEN_registers.md` ID check all passed. Every
  numeric fixture in P3C and P4 recomputed cleanly with `python3 -I` (ARO $1,559,023.63 / $5,000,000.01 / $0.03;
  KAT-04 −$12,510.59 / −$12,510.46; KAT-18 353.55 st / z = −0.283; liquidity $90,781.91 / $5,781.91; GATE-CAP-01
  $104.07M / $109.85M / $114.07M; permit mask +$2.96M; EVSI $1.76M / $4.63M and $65 / 6/7 / .24; KA-AGG-26 $110,
  $171.4286, $98, $73.4286; MSHA 24.43% / 49.15%; 0/60 4.87%; USGS 6.09%; GATE-TWIN-04 0.92681 / 0.02326 / 63.16%;
  E714 2,268.44 st / 2,057.90 mt; GATE-TWIN-05 0.84742 / 0.01718; KA-AGG-31 0.0059205; GATE-TWIN-DEC-01 0.60352 /
  0.89427).

REVIEW R6 DONE planning/review/R6_agy_2_on_P3C-P4.md changes=5 structural=0 major=2
