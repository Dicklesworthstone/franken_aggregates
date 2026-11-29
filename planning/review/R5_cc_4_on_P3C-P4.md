# R5 review — cc_4 on P3C (§§23–27) and P4 (§§28–31)

Round 5, pane `cc_4`. Method: MO-PLAN-REVIEW plus MO-R5-NOTE. I read PLAN_SPINE, ADJ (incl. §13), MO-PLAN-WRITE,
P3C and P4 in full, P8 §45.3/§46.2/§47, the EXT1_ASSIGN rows, SEAMS_OPEN (P3C, P4 and E1 sections) and the I5 seam
log. I grepped every cross-part type, ID and verb these parts use. Every fixture was recomputed with `python3 -I`.
The two new E1 legal FACTs were checked against their URLs: the OSHA/MSHA MOU (¶B.6.b and App. A) and the FTC 2018
due-diligence note.

Verdict: both parts implement their assigned E1 rulings concretely, and every applied seam row landed. What
remains is four real seams or implementability gaps, each tied to an exit gate or the gym receipt path, plus small
alignment fixes. No structural change is needed. The parts are close to steady state.

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R5-cc_4-01 | P3C:§24.3, §24.5 (P5 §32.4, P4 §31.4) | seam | major | INV-STUDY-2 demands an `EstimandAdmission` on every evaluation; gym receipts and twin comparisons carry none |
| R5-cc_4-02 | P3C:§25.8 (P8 BD-062, P3B §§19.8, 21.8) | seam | major | GATE-ACCT-03's M1 exit text imports M2 liquidity/PROC controls absent from §45.3; fixture lacks conventions |
| R5-cc_4-03 | P4:§31.4, §31.8 | implementability | major | `BoundDisposition` "derived strictly" has no derivation rule; KA-AGG-32's exhaustive test has no oracle |
| R5-cc_4-04 | P3C:§26.8 (P8 §45.3 GATE-CAP-02) | seam | major | GATE-CAP-02 home requires an active clean room; §45.3 runs it only "when OPEN-CAP-4 admits it" |
| R5-cc_4-05 | P3B:§20.5 ↔ P3C:§24.5 | seam | minor | P3B cites INV-STUDY-1 and G-STUDY-1, which no part defines (P3C defines -2) |
| R5-cc_4-06 | P3C:§§23.8, 24.8, 26.8, 27.8; P8 §45.3 | seam | minor | E1 gate homes omit the §45.3 WP/bead and program kills; KA-AGG-29 has no count |
| R5-cc_4-07 | P3C:§25.5, §25.6 | ergonomics | minor | G-ACCT-5 refuses promotion with no refusal code, exit or next command |
| R5-cc_4-08 | P3C:§26.5, §26.6 | implementability | minor | The reserve-schedule and regime-path identity required by ADJ-E1-11/-34 is prose only; add a checked guard |
| R5-cc_4-09 | P4:§28.4, §28.8 | seam | minor | `IssuerPropertyDisclosure` stores issuer-reported reserves as a P3A internal `ReserveSnapshotId` |
| R5-cc_4-10 | P4:§28.8; P8 §45.3 | implementability | minor | GATE-TWIN-01 passes on 15/15 while its Item 1304 property-support controls go uncounted |
| R5-cc_4-11 | P3C:§27.7 | seam | minor | The applied §§24/27 `ReadCutEvidence` seam landed in §24 only; card reads omit freshness |

## Changes

### R5-cc_4-01 — Scope `EstimandAdmission` to the estimands that need it (P3C §24.3, §24.5; seam with P5, P4)

**Analysis.** ADJ-E1-31 separates two things. "Every evaluation binds `EvaluationDesign::{…}`", while "a narrow
estimand can be admitted through an `EstimandAdmission`". P3C went further on both counts:

- ADR-STUDY-01's title binds *every* evaluation to `EstimandAdmission`, `EvaluationDesign` and
  `CausalStudySpec`.
- INV-STUDY-2 (P3C.md:525–529) requires "a matching `EstimandAdmission`" on each evaluation and refuses a
  mismatch with FQUARRY-REF-461 (exit 3).

The P5 §32.4 `Receipt` cites INV-STUDY-2 for its variant match (P5.md:262), yet it carries no `EstimandAdmission`.
Its frozen protocol is the `ConfirmationRequest` (ADJ-P-4). The P4 §31.4 twin comparison freezes its protocol in
`ComparisonSpec`. `grep EstimandAdmission` finds the type only in P3C, in P3B's dispatch/pricing paths and in
narrative text.

Read literally, the invariant leaves an implementer two bad options. Either every sealed gym receipt refuses 461,
or authors invent intervention/authority/assignment records for sealed simulations, duplicating the
`ConfirmationRequest`. `CausalStudySpec` belongs only to operator-executed interventions; the ADR body already says
so, but its title does not.

**Rationale.** Keep the variant match universal, which is the part ADJ-E1-31 makes universal. Require exactly one
frozen protocol per evaluation, and name which object it is in each world. P3B's GATE-DISP-02 and §21.3 own-price
paths keep their `EstimandAdmission`. The gym and the twin keep theirs. A missing or mismatched protocol still
refuses 461.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -377,3 +377,4 @@
-**ADR-STUDY-01 — Bind every evaluation to `EstimandAdmission`, `EvaluationDesign` and `CausalStudySpec`
-(FP-2).** No general pricing, reserve or capital *skill* claim is admitted on the horizon; narrow estimands
-enter through an explicit `EstimandAdmission` (ADJ-E1-31, ADJ-E1-49). Every evaluation declares one
+**ADR-STUDY-01 — Bind every evaluation to one `EvaluationDesign`; admit narrow estimands through
+`EstimandAdmission` and operator studies through `CausalStudySpec` (FP-2).** No general pricing, reserve or
+capital *skill* claim is admitted on the horizon; narrow estimands enter through an explicit `EstimandAdmission`
+(ADJ-E1-31, ADJ-E1-49). Every evaluation declares one
@@ -525,6 +526,9 @@
 - **INV-STUDY-2.** Each evaluation declares one `EvaluationDesign` (`SimulatorPairedContrast`,
-  `ObservationalConcordance`, `OperatorRandomizedTrial` or `QualifiedQuasiExperiment`) and a matching
-  `EstimandAdmission` (ADJ-E1-31, Clause 9), and links one `EvaluationEvidence` whose variant equals that design: a
-  scenario pair, an observation design or a `CausalEvidenceCard`. A mismatched pair refuses with FQUARRY-REF-461
-  (exit 3). A read-only collector records an operator-executed intervention
+  `ObservationalConcordance`, `OperatorRandomizedTrial` or `QualifiedQuasiExperiment`) and links one
+  `EvaluationEvidence` whose variant equals that design: a scenario pair, an observation design or a
+  `CausalEvidenceCard` (ADJ-E1-31, Clause 9). It binds exactly one frozen protocol: an `EstimandAdmission` for a
+  real-world operating estimand or a gate that registers one (P3B §20.8 GATE-DISP-02, §21.3), the §32
+  `ConfirmationRequest` for a sealed gym contrast, or the §31.4 `ComparisonSpec` for a twin comparison. A missing
+  or mismatched design, evidence or protocol refuses with FQUARRY-REF-461 (exit 3). A read-only collector records
+  an operator-executed intervention
   without manufacturing its counterfactual or adding actuators (NONGOAL-1). Unknown adherence never becomes
@@ -1918 +1922 @@
-ADR-STUDY-01 | Bind evaluations to EstimandAdmission, EvaluationDesign and CausalStudySpec (FP-2) | §24.3
+ADR-STUDY-01 | One EvaluationDesign per evaluation; EstimandAdmission and CausalStudySpec where they apply (FP-2) | §24.3
```

### R5-cc_4-02 — Keep GATE-ACCT-03 at its ruled M1 scope; move the liquidity fixture to M2 and state its conventions (P3C §25.8)

**Analysis.** ADJ-E1-35 makes GATE-ACCT-03 "an M1 exit on the wedge's events". §45.3 (P8.md:165) matches that:
"independent `AccountingPolicyOracle` on BD-041's frozen wedge event roster, including KAT-AGG-17". So does BD-062,
which runs only the entity/period, unresolved-policy and wrong-but-balanced controls. The home text
(P3C.md:1074–1079) goes further. It "pairs" the M1 exit with `LiquidityCommitmentLedger` controls: term-sale
discounting, common-debtor limits, procurement prepayments and due-date liquidity. Those belong to receivables
(GATE-MKT-03) and procurement (GATE-PROC-01), which are **M2 capabilities** in WP-33. P3B already defines their
known answers (KA-AGG-23 at §21.8, KA-AGG-25 at §19.8). The home text therefore disagrees with its own stage row.
A bead body generated from home prose would make a `date moves` M1 exit wait on M2 machinery that the M1 wedge does
not build.

The fixture is also not a known answer as written:

- **Discounting convention unstated.** I recomputed: annual compounding on actual/365 gives **$90,781.91**. The
  same inputs on actual/360 give $90,711.47, and simple interest on actual/365 gives $90,636.32. Only the first
  matches the printed value.
- **Cash price unstated.** "Losing to $10,000.00 cash terms" implies a $95,000 cash price, but the text never says
  so.

There are also two gaps in KAT-AGG-17:

- **(b) "fail scope" has no field.** `AccountingQualificationResult` has no `scope` field. The six fields are those
  of ADJ-E1-35, so (b) must fail one of them. Without a definition of `bridge_identity`, an implementer cannot tell
  which.
- **(c) has no verdict state.** It names none, though §25.5 needs a non-failure outcome.

**Rationale.**

- The M1 exit returns to the ruled scope, and the stage row, bead and home now agree.
- The `bridge_identity` definition (one posted effect per expected recognition at the oracle's entity, book and
  period) makes (b) separable from (a). In (a), classification fails while arithmetic, bridge identity and FA
  parity pass. In (b), bridge identity fails while arithmetic and parity pass. (c) uses the existing `Pending`
  verdict (ADJ-R1-3).
- The liquidity fixture moves to the M2 stages that own it. Its conventions are now explicit, so it is an exact
  known answer: `96,000/1.12^(180/365) = 90,781.91`.
- The diff also puts WP-17 / BD-062 on the defining line (see R5-cc_4-06).

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -1067,13 +1067,22 @@
-**TARGET (GATE-ACCT-03, M1 exit, verifier `GateVerdict::Pass`; `date moves` on failure; ADJ-E1-35).** Qualify
-domain accounting interpretation on the M1 wedge event corpus using an independently prepared
-`AccountingPolicyOracle` starting from original contracts, tickets, custody, invoices and statutory
-instruments, reporting all six `AccountingQualificationResult` fields separately. Include **KAT-AGG-17**
-(wrong-but-balanced classification): (a) inject a wrong-but-balanced revenue/expense or inward-freight
-misclassification and prove that FA posting parity (`GATE-FA-01`) still passes while `GATE-ACCT-03` fails
-`business_classification`; (b) post a correct balanced journal to the wrong legal entity or period and fail
-scope; and (c) inject an unresolved policy predicate and require preservation of the raw financial event with
-a scoped blocker rather than a posting failure. Pair with `LiquidityCommitmentLedger` controls (ADJ-E1-27/32):
-a $100,000 sale on 180-day terms at $85,000 day-0 cost ($15,000 nominal margin), 4% expected credit loss and
-12% annual financing yields $90,781.91 PV collection and $5,781.91 net contribution, losing to $10,000.00
-cash terms; two customer IDs under one debtor share one common-risk limit; a prepayment never enters inventory
-before custody; and identical dollar liabilities with different due dates yield distinct liquidity feasibility.
+**TARGET (GATE-ACCT-03, M1 exit `WP-17 / BD-062`, verifier `GateVerdict::Pass`; `date moves` on failure;
+ADJ-E1-35).** Qualify domain accounting interpretation on BD-041's frozen M1 wedge event roster using an
+independently prepared `AccountingPolicyOracle` starting from original contracts, tickets, custody, invoices and
+statutory instruments, reporting all six `AccountingQualificationResult` fields separately. `bridge_identity`
+passes only when each expected recognition maps to exactly one posted effect at the oracle's legal entity, book
+and period. Include **KAT-AGG-17** (wrong-but-balanced classification): (a) inject a wrong-but-balanced
+revenue/expense or inward-freight misclassification and prove that FA posting parity (`GATE-FA-01`) still passes
+while `GATE-ACCT-03` fails `business_classification`; (b) post a correct balanced journal to the wrong legal
+entity or period and require `bridge_identity = Fail` while `arithmetic` and FA parity pass; and (c) inject an
+unresolved policy predicate and require `business_classification = Pending`, with the raw financial event
+preserved under a scoped blocker and no posting failure. Liquidity, receivable and procurement controls are not
+part of this exit; they run at M2 below.
+
+**TARGET (§25 side of GATE-MKT-03 and GATE-PROC-01, M2 capability `WP-33 / BD-045`; ADJ-E1-27/32).** The
+`LiquidityCommitmentLedger` reproduces KA-AGG-23 (§21.8) and KA-AGG-25 (§19.8) by reference, without copying
+their claims, and adds one discounting fixture. A $100,000 invoice is collected on day 180 with a 4% expected
+credit loss on face, against $85,000 day-0 cost. At 12% annual financing compounded annually on an actual/365
+basis, `0.96 × $100,000 / 1.12^(180/365) = $90,781.91` PV collection and $5,781.91 net contribution. A $95,000
+cash-on-delivery price for the same load gives $10,000.00 and wins. Two customer IDs under one debtor share one
+common-risk limit. A prepayment never enters inventory before custody. Identical dollar liabilities with
+different due dates yield distinct liquidity feasibility. Failure applies the GATE-MKT-03 or GATE-PROC-01
+fallback (§45.3).
```

### R5-cc_4-03 — Give `BoundDisposition` a total, ordered derivation (P4 §31.4, §31.8)

**Analysis.** P4 owns the compact routing enum `BoundDisposition`. It says the enum is "derived strictly from"
the five orthogonal `BoundStatuses` fields (P4.md:975, :985, :1021), per ADJ-E1-14. Neither P4, P2 §8.4 nor PD D.8
gives the rule. They give three examples ([1, 4], [1, 2] and the witnessed reversal), and a fresh agent cannot
build the function from those. Many combinations are open questions:

- `feasibility = Open`;
- `proof = Unverified`;
- a beyond-margin sign under `coverage = ConditionalOnly`;
- a sign-crossing enclosure that also lies inside ±m;
- the strict boundary `L = m`.

The derived enum feeds routing (cards, promotion, KILL-TWIN-4). So does GATE-TWIN-07, an **M1 exit** whose
KA-AGG-32 control says to "exhaustively test intervals around `0` and `±m`, outer gaps and infeasibility" with
"the correct … disposition". As written, that test has no oracle. KA-AGG-32 also says "complete coverage". That is
not a `CoverageStatus` value, and P2 §8.4 explicitly separates set coverage from "complete variant coverage in the
solver". §31.4 already uses the correct value, `ExactPhysicalScope`.

**Rationale.** I checked the ordered table below against every example in P4, P2 §8.4 and PD D.8. [1, 4] at m = 3
goes to row 7. [1, 2] and [−2, −1] go to row 5. [0, 0] goes to row 4, and the paired-world `ProposedInfeasible`
control goes to row 2. The table is total over the enum values P2 defines. Combinations that cannot occur, such as
`Positive` with `BeyondNegativeMargin`, fall through harmlessly.

Only row 8 grants `CertifiedSign`, so `ConditionalOnly` coverage can never promote. That matches P2's INV-CLAIM-5
("missing or expired target coverage leaves a conditional result").

Rows 5 and 6 are ordered so that a witnessed reversal entirely inside ±m routes as immaterial. The `direction`
field still records `FeasibleReversal`, so KA-AGG-32's "stays distinct" assertion holds at the field level.

The boundary rows test the strict `L > m` of P2 §8.4 and ADJ-E1-14.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -1028,3 +1028,23 @@
 sign-crossing outer bound without opposite-sign feasible witnesses (`DirectionStatus::Unresolved`) distinct from a
 witnessed reversal (`FeasibleReversal` → `FeasibleSignFlip`). Retain any conditional deltas and show worlds with
 infeasible policies or unresolved feasibility in the audit.
+
+**DESIGN (derivation order).** `BoundDisposition` is a total function of `BoundStatuses`. Apply the rows in order;
+the first match wins.
+
+| Order | Condition on `BoundStatuses` | `BoundDisposition` |
+|---|---|---|
+| 1 | `feasibility` is `AllInfeasible` or `Conflict` | `AllActionsInfeasible` or `ModelConflict` |
+| 2 | `feasibility` is `ProposedInfeasible` or `BaselineUnavailable` | the same-named disposition |
+| 3 | `feasibility = Open` or `proof = Unverified` | `EnclosureUnresolved` |
+| 4 | `direction = ExactZero` | `ExactIndifference` |
+| 5 | `materiality = WithinMargin` | `BelowMateriality` |
+| 6 | `direction = FeasibleReversal` | `FeasibleSignFlip` |
+| 7 | `direction = Unresolved` or `materiality = Unresolved` | `EnclosureUnresolved` |
+| 8 | beyond-margin sign with `coverage` `ExactPhysicalScope` or `JointStatisticalScope` | `CertifiedSign` |
+| 9 | beyond-margin sign with `coverage = ConditionalOnly` | `EnclosureUnresolved` |
+
+*Why:* routing must be reproducible from the receipt alone, and only row 8 can feed a promotion, so every weaker
+combination takes a non-promoting route. The orthogonal fields stay authoritative for every other use. With
+`m = 3`: `[3, 4]` routes `EnclosureUnresolved` (`L > m` is strict), `[−3, 3]` routes `BelowMateriality`, and
+`[−4, 4]` routes `EnclosureUnresolved` without opposite-sign feasible witnesses and `FeasibleSignFlip` with them.
@@ -1115,6 +1135,8 @@
 `SetCoverageReceipt` is supplied. Add **KA-AGG-32** (orthogonal disposition; ADJ-E1-14): in a paired feasible USD
-comparison with margin `m = $3`, `[1, 4]` reports `PairedThroughout`, `Positive`, `Unresolved` materiality,
-complete coverage and `VerifiedOuter` (derived routing `EnclosureUnresolved`, preserving direction without promoting
-materiality), `[1, 2]` and `[−2, −1]` preserve `Positive`/`Negative` with `WithinMargin` (`BelowMateriality`),
-singleton `[0, 0]` returns `ExactZero`, and a sign-crossing outer bound without opposite-sign witnesses stays
-distinct from `FeasibleReversal`; exhaustively test intervals around `0` and `±m`, outer gaps and infeasibility.
+comparison with margin `m = $3`, `[1, 4]` reports `PairedThroughout`, `Positive`, `Unresolved` materiality,
+`ExactPhysicalScope` coverage and `VerifiedOuter` (derived routing `EnclosureUnresolved`, preserving direction
+without promoting materiality), `[1, 2]` and `[−2, −1]` preserve `Positive`/`Negative` with `WithinMargin`
+(`BelowMateriality`), singleton `[0, 0]` returns `ExactZero`, and a sign-crossing outer bound without opposite-sign
+witnesses stays distinct from `FeasibleReversal`; exhaustively test intervals around `0` and `±m`, outer gaps and
+infeasibility against the §31.4 derivation table, with one case per row and the `[3, 4]`, `[−3, 3]` and `[−4, 4]`
+boundary cases.
```

### R5-cc_4-04 — GATE-CAP-02's clean-room controls follow OPEN-CAP-4's state, as §45.3 says (P3C §26.8)

**Analysis.** GATE-CAP-02 is an M4 **exit** that moves the date on failure. Its home text (P3C.md:1458–1463)
unconditionally requires "an authorized clean-room reviewer computes the underwriting workpaper". That needs an
`Active` `DealCleanRoom`. OPEN-CAP-4 (owner and counsel, M4) has the fail-closed default "`DealCleanRoom` stays
disabled", and ADJ-E1-24 says the room "stays disabled until counsel disposition".

The §45.3 row (P8.md:223) already scopes these controls "when OPEN-CAP-4 admits it". The home text and the stage
row disagree. §47 builds bead bodies from home acceptance text, so the BD-047 child for GATE-CAP-02 would tell an
agent to exercise an active clean room. Under the default, the agent can either stall the M4 exit indefinitely or
enable a counsel-gated compartment to pass a gate. The second is exactly the governance breach the ruling exists
to prevent.

**Rationale.** Make the controls depend on the state OPEN-CAP-4 leaves at the cut, and say outright that the gate
never requires admitting a room. The disabled branch is a real test. Every access path refuses 462. The `DealCase`
field stays `None`. The own-transaction control still runs, because ADJ-E1-24 says an own transaction with a
competitor is an own fact. The active branch keeps all of the existing controls. The home text now matches §45.3,
and GATE-DATA-01's M0 disabled-diligence control is reused rather than contradicted.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -1458,6 +1458,9 @@
-documented topology. Unresolved effective date, substitution or remedy cases stay conditional. Also run
-`DealCleanRoom` controls (`OPEN-CAP-4`, ADJ-E1-24): under one target ledger, an authorized clean-room reviewer
-computes the underwriting workpaper while a commercial desk, model-training job and public export receive
-`FQUARRY-REF-462`; withdrawing the deal terminates access and prevents derivatives from entering operational
-features; no joint operating decision is admitted prior to the control date; and an own-authorized supply
-invoice with a competitor passes for its stated purpose without leaking into rival-strategy models.
+documented topology. Unresolved effective date, substitution or remedy cases stay conditional. Run the
+`DealCleanRoom` controls (ADJ-E1-24) in the state that `OPEN-CAP-4` leaves at the M4 cut; the gate never requires
+admitting a clean room. While the room is `Disabled` (the fail-closed default), every clean-room read, export and
+admission refuses `FQUARRY-REF-462`, `DealCase.clean_room` stays `None`, diligence uses public screening, and an
+own-authorized supply invoice with a competitor passes for its stated purpose without leaking into rival-strategy
+models. Only after counsel admits the room, add the active controls: under one target ledger, an authorized
+clean-room reviewer computes the underwriting workpaper while a commercial desk, model-training job and public
+export receive `FQUARRY-REF-462`; withdrawing the deal terminates access and prevents derivatives from entering
+operational features; and no joint operating decision is admitted before the control date.
```

### R5-cc_4-05 — Repair the dangling study IDs (P3B §20.5 ↔ P3C §24.5)

**Analysis.** P3B's INV-DISP-5 (P3B.md:748) ends "Apply INV-STUDY-1 and G-STUDY-1." No part defines either ID.
P3C §24.5 defines INV-STUDY-2 and G-STUDY-2, and GEN_registers lists only those. P3B's own
`DispatchEvaluationReceipt` (P3B.md:596) and P5's `Receipt` (P5.md:262) already cite INV-STUDY-2. I scanned every
part for registry-family IDs (ADR, INV, G-, GATE, KILL, OPEN, KA/KAT/PX, BET, FMT, UA) that are referenced but never
defined (scratch script `cc_4/dangling.py`, `python3 -I`). Apart from the spine's `INV-P<n>` and two generator
markers, this pair is the only hit. `gen_registers.py` does not check references, so `problems=0` cannot catch it.

**Rationale.** Pointing P3B at the defined IDs is a one-line fix; renumbering P3C would touch three parts. I also
recommend, outside the part files, that `gen_registers.py` fail on a referenced-but-undefined registry ID, the
same way `audit_surface.py` already fails on an undefined refusal.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -748,1 +748,1 @@
-  information for its scoped §24.4 estimand. Apply INV-STUDY-1 and G-STUDY-1.
+  information for its scoped §24.4 estimand. Apply INV-STUDY-2 and G-STUDY-2.
```

### R5-cc_4-06 — Align the E1 gate homes with their §45.3 rows (P3C §§23.8, 24.8, 26.8, 27.8; P8 §45.3)

**Analysis.** I checked every P3C and P4 gate against its §45.3 rows and §47 beads for milestone, treatment,
fallback, WP and bead. The pre-E1 gates all match, including GATE-AUTH-03/05/06, GATE-ACCT-01/02, GATE-FA-01,
GATE-CAP-01/02, GATE-DEC-01, GATE-SURF-02, GATE-LOGI-01 and GATE-TWIN-01…07/DEC-01. The E1 gates match on milestone
and treatment, but their homes omit things that §45.3 states. Both sides:

| Gate | §45.3 (P8) | Home (P3C) |
|---|---|---|
| GATE-FIELD-01 | WP-34 / BD-045 (M2), BD-046 (M3); KILL-FIELD-1 plus KILL-PROG-FIELD-CAL (M2 failed pair or leak; M3 leak) | no WP/bead; KILL-FIELD-1 only |
| GATE-STUDY-01 | WP-34; KILL-PROG-STUDY at its M2 and M4 triggers | no WP/bead; no kill |
| GATE-CAP-03 | WP-38 / BD-047; KILL-PROG-PORTFOLIO on its trigger | no WP/bead; no kill |
| GATE-DEC-02 | WP-24 / BD-045 | no WP/bead |
| GATE-ACCT-03 | WP-17 / BD-062 | no WP/bead (fixed in R5-cc_4-02) |
| GATE-AUTH-03 M1 | "minimum obligation pack …" (no KA-AGG-29) | KA-AGG-29 (a)–(d) with no pass count |

P7 §42.2 defines the three program kills and says "both are named on the §45.3 rows". The home sections are where
an agent reads the gate (`fquarry robot-docs`, the bead bodies), and they do not name them. KA-AGG-29 is an
ADJ-E1-26 known answer inside a `date moves` M1 exit, but it has no pass threshold, unlike the neighbouring "six of
six" counts.

**Rationale.** These are one-line additions, quoting P7's triggers, so the home text, the stage row and the bead
agree. The KA-AGG-29 count follows the gate's existing paired-control convention. The §45.3 row names KA-AGG-29 so
the generated BD-049 body carries it.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -287,1 +287,2 @@
-eligibility stays held while unaffected crews proceed.
+eligibility stays held while unaffected crews proceed.
+Require 4/4 expected KA-AGG-29 outcomes, each with its paired unaffected control.
@@ -620,1 +621,2 @@
-uncalibrated public/fixture analogs (`KILL-FIELD-1`).
+uncalibrated public/fixture analogs (`KILL-FIELD-1`). A failed M2 pair or any leaked derivative also fires
+`KILL-PROG-FIELD-CAL` (§42.2). Receipts: `WP-34 / BD-045` at M2 and `WP-34 / BD-046` at M3 (§45.3).
@@ -635,1 +637,3 @@
-`SimulatorPairedContrast` only.
+`SimulatorPairedContrast` only. A failed M2 planted recovery or confounding exposure, or no prospective
+study at its information target by M4, also fires `KILL-PROG-STUDY` (§42.2). Receipts: `WP-34 / BD-045` at
+M2 and `WP-34 / BD-046` at M3 (§45.3).
@@ -1478,1 +1482,3 @@
-coproduct slate enter the same scenario and cash ledger as the portfolio.
+coproduct slate enter the same scenario and cash ledger as the portfolio. Receipt: `WP-38 / BD-047` (§45.3).
+`KILL-PROG-PORTFOLIO` (§42.2) also fires when joint search never changes the chosen action beyond the
+materiality margin, or cannot return a feasible incumbent and bound inside the decision deadline.
@@ -1840,1 +1846,1 @@
-`GATE-DEC-01`.
+`GATE-DEC-01`. Receipt: `WP-24 / BD-045` (§45.3).
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -158,1 +158,1 @@
-| M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay | exit | WP-28 | BD-049 | date moves (KILL-AUTH-3) |
+| M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay; KA-AGG-29 jurisdiction and worker-eligibility controls | exit | WP-28 | BD-049 | date moves (KILL-AUTH-3) |
```

### R5-cc_4-07 — Give G-ACCT-5 a refusal code, an exit and a next command (P3C §25.5, §25.6)

**Analysis.** G-ACCT-5 is the guard behind GATE-ACCT-03 (ADJ-E1-35). It "refuses promotion" on an oracle
mismatch and "preserves unresolved accounting policy as a scoped blocker", but it names no refusal. MO-R5-NOTE asks
for each new guard or refusal to carry its exit code. An agent that hits an oracle mismatch today gets no stable
code, no exit class and no remedy. That is exactly the gap MO-PLAN-REVIEW's ergonomics item targets.

The part already owns two fitting codes. FQUARRY-REF-439 (exit 8, "independent … proof fails") is the
verification-failure class: an independent oracle disagreeing with the producer is a verification failure.
FQUARRY-REF-438 (exit 4, "basis incomplete") fits an unresolved policy predicate, which degrades rather than fails.

**Rationale.** Reusing the existing codes keeps the §S10 400-block unchanged. It also distinguishes "your
classification is wrong" (exit 8) from "the policy needed to classify is missing" (exit 4), which is the
distinction KAT-AGG-17 (a)/(b) versus (c) tests. The remedies are the full argv templates already declared in
§25.7, so `audit_surface.py` needs no new home.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -961,3 +961,5 @@
-- **G-ACCT-5.** Refuse promotion on any `AccountingPolicyOracle` mismatch in classification, legal entity or
-  period even when journals balance and FA parity passes; preserve unresolved accounting policy as a scoped
-  blocker on the raw financial event rather than misclassifying it as a posting failure (ADJ-E1-35).
+- **G-ACCT-5.** Refuse promotion on any `AccountingPolicyOracle` mismatch in classification, legal entity or
+  period even when journals balance and FA parity passes (FQUARRY-REF-439, exit 8). Its remedy
+  `fquarry acct verify --close <ref>` names the failed `AccountingQualificationResult` field. Preserve unresolved
+  accounting policy as a scoped blocker on the raw financial event rather than misclassifying it as a posting
+  failure (FQUARRY-REF-438, exit 4; `fquarry acct close --period <period> --as-of <cut> --explain`; ADJ-E1-35).
@@ -972,1 +974,1 @@
-| FQUARRY-REF-439 | 8 | Independent money/mass proof fails | `fquarry acct verify --close <ref>` |
+| FQUARRY-REF-439 | 8 | Independent money, mass or policy proof fails | `fquarry acct verify --close <ref>` |
```

### R5-cc_4-08 — Make the reserve-schedule and regime-path identities a checked guard (P3C §26.5, §26.6)

**Analysis.** ADJ-E1-11 requires the reserve bridge's layers 5–7 to be conditional views of the *same*
`FeasibleScheduleRef` that capital valuation uses. ADJ-E1-34 requires a capital portfolio on one cash ledger and
one shared scenario path. P3C states both in prose (§26.4 "reserve-to-cash"; INV-CAP-3), and the I5 seam pass
aligned the names. The types do not enforce either rule:

- `CapitalCandidate` carries `reserve_bridge: Option<ReserveSnapshotId>` and `operating_schedule:
  FeasibleScheduleRef` as independent fields.
- P3A's `ReserveBridgeSnapshot` keeps its schedule inside `joint: Option<JointReserveProjection>`. The value is
  `None` for "layers 1–4 only" (P3A.md:140).
- P3A's `PlantTopologyCandidate`, which is embedded in each `PlantTopologyWitness`, carries its own
  `world_path: WorldRef` (P3A.md:805). `CapitalPortfolioGraph` carries `regime_path: RegimePathSpecRef`, and P4's
  `WorldSeedSpec.regime_path` is an `Option` (P4.md:957).

Nothing checks that the snapshot's schedule is the candidate's schedule, or that a topology witness's world was
generated under the portfolio's regime path. A layer-5–7 valuation on a different schedule, or a topology option
priced on a resampled path, would pass silently. That is the double-count and incoherent-history failure the two
rulings exist to stop.

**Rationale.** One guard turns both identities into checks, using the existing FQUARRY-REF-440 (exit 4) and its
existing remedy. A snapshot without a joint projection gets an explicit rule: it contributes no layer 5–7 cash, so
the "None" case cannot be read as permission. The guard is stated in the consumer part. It needs no P3A change,
because every field it compares already exists.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -1400,1 +1400,8 @@
   the effective control date and own-transaction classification follow P3B §21.5's INV-WALL-1.
+- **G-CAP-4.** Check identities before valuing. A `CapitalCandidate` with `reserve_bridge` cites a
+  `ReserveBridgeSnapshot` whose `joint.schedule` equals its `operating_schedule` (§14.4, ADJ-E1-11). A
+  snapshot with `joint: None` supports layers 1–4 only and contributes no layer 5–7 cash. Each
+  `PlantTopologyWitness` in a `CapitalPortfolioGraph` has a `candidate.world_path` whose §31.4
+  `WorldSeedSpec.regime_path` is `Some` and equals the graph's `regime_path`, and its `cash_inputs` post to
+  the graph's `external_cash_ledger` (ADJ-E1-34). A mismatch refuses FQUARRY-REF-440 (exit 4) and names
+  both references.
@@ -1406,1 +1413,1 @@
-| FQUARRY-REF-440 | 4 | Common horizon/scope missing | `fquarry capital explain --case <ref>` when visible |
+| FQUARRY-REF-440 | 4 | Common basis missing or mismatched | `fquarry capital explain --case <ref>` when visible |
@@ -1984,1 +1991,2 @@
 G-CAP-3 | Guard deal evidence, DealCleanRoom boundaries, remedy status and audience | §26.5
+G-CAP-4 | Reserve schedule and topology regime path match the capital candidate and portfolio | §26.5
```

### R5-cc_4-09 — Type issuer-reported reserves as a filed claim, not a P3A bridge snapshot (P4 §28.4, §28.8)

**Analysis.** ADJ-E1-23 adds `IssuerPropertyDisclosure` "at property support, with its selection, basis and
vintage", and P4 §28.1 forbids treating it as "an interchangeable sample". Its `reported_reserves_resources` field
is typed
`Option<ReserveSnapshotId>` (P4.md:103). That is the key of P3A §14.4's `ReserveBridgeSnapshot`, FA's *own*
seven-layer bridge. That snapshot carries FA's evidence cut, FA's `joint` schedule projection and
`no_claim.reserve_disclosure_claim = false` (P3A.md:138–143). A filed Item 1304 table is a different object:

- the issuer's estimate as of its fiscal year end;
- at a point of reference a qualified person selects;
- at a disclosed price;
- with resources reported exclusive of reserves.

Typed as written, a fresh agent must either mint a FA bridge snapshot from an issuer's filing, which breaks P3A's
no-claim flag and §28.8's control against "overwriting independently measured data", or leave the field
permanently `None`.
The neighbouring field (`reported_production: Option<Claim<QuantityRange>>`) already shows the right pattern.

I checked the Item 1304 content against 17 CFR §229.1304 (LII mirror, 2026-11-28; eCFR blocked automated
fetch):

- ¶(d)(1): summary as of the most recent fiscal year end, at a point of reference selected by a qualified person,
  with a reasonable and justifiable price that must be disclosed.
- ¶(d)(2): resources must be exclusive of reserves.
- ¶(d)(3): a royalty holder reports only the royalty-subject portion.
- ¶(f): a technical report summary is required for first or materially changed estimates.

**Rationale.** Add a small filed-claim type built from those paragraphs. It reuses P3A's `ReservePriceBasis` for
the price. The property-support controls gain the matching assertion, so the separation is tested, not just
typed. I did not add an "attributable interest" field: the LII text did not show that requirement in Item 1304
itself, so it is [U] and left out.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -103,1 +103,1 @@
-    reported_reserves_resources: Option<ReserveSnapshotId>,
+    reported_reserves_resources: Option<Claim<DisclosedReserveResourceTable>>, // as filed, never §14
@@ -106,1 +106,11 @@
 }
+
+enum SkMaterialClass { Measured, Indicated, Inferred, Probable, Proven } // S-K 1300 categories
+struct DisclosedReserveResourceTable { // Item 1304(d) Tables 1–2 as filed
+    as_of: AggTime,                      // end of the most recent fiscal year, ¶(d)(1)
+    point_of_reference: String,          // selected by a qualified person, ¶(d)(1)
+    price_basis: Vec<ReservePriceBasis>, // the disclosed price (P3A §14.4 type)
+    rows: Vec<(SkMaterialClass, QuantityRange)>, // resources exclusive of reserves, ¶(d)(2)
+    royalty_portion_only: bool,          // ¶(d)(3)
+    technical_report_summary: Option<SourceSnapshotId>, // ¶(f)
+}
@@ -219,2 +229,3 @@
-a withheld-property control keeps inference wider on sites lacking the disclosure; and issuer-reported production
-stays distinct from effective capacity. X6 §4.
+a withheld-property control keeps inference wider on sites lacking the disclosure; issuer-reported production
+stays distinct from effective capacity; and a disclosed reserve table stays an issuer claim at its own price
+basis and point of reference, never populating or overwriting a §14 `ReserveBridgeSnapshot`. X6 §4.
```

### R5-cc_4-10 — Count GATE-TWIN-01's property-support controls (P4 §28.8; P8 §45.3)

**Analysis.** GATE-TWIN-01 is an M0 exit with a `date moves` fallback. Its acceptance row says "Pass 15/15
controls: 12 B6 §6.9 fixtures and 3 adversarial cases" (P4.md:204). The E1 seam pass then added the ADJ-E1-23
`IssuerPropertyDisclosure` controls to the DESIGN text (P4.md:216–220) and to the §45.3 row ("15/15 … plus
`IssuerPropertyDisclosure` … property-support controls", P8.md:109). Neither place counts them.

Those controls are three today, and four with R5-cc_4-09: actual-support entry, withheld-property widening,
production versus capacity, and the filed reserve table. Because they are uncounted, a verifier can return `Pass`
on 15/15 with none of them run. That defeats the reason the seam added them.

**Rationale.** Keep the existing fifteen intact so the register line and §45.3 wording stay valid, and add the
property-support count beside it. (P8's "BD-021's fifteen M0 batteries" counts stage rows, not these controls,
and is unaffected.) If R5-cc_4-09 is rejected, use 3/3.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -204,1 +204,1 @@
-| GATE-TWIN-01 · M0 exit (WP-10/BD-021) | Pass 15/15 controls: 12 B6 §6.9 fixtures and 3 adversarial cases. |
+| GATE-TWIN-01 · M0 exit (WP-10/BD-021) | Pass 15/15 controls (12 B6 §6.9 fixtures and 3 adversarial cases) and 4/4 `IssuerPropertyDisclosure` controls. |
@@ -1216,1 +1216,1 @@
-GATE-TWIN-01 | Fifteen cross-support semantic and decision controls | §28.8
+GATE-TWIN-01 | Fifteen cross-support semantic and decision controls plus four property-support controls | §28.8
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -109,1 +109,1 @@
-| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls, plus `IssuerPropertyDisclosure` (S-K Item 1304) property-support controls | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls, plus 4/4 `IssuerPropertyDisclosure` (S-K Item 1304) property-support controls | exit | WP-10 | BD-021 | date moves |
```

### R5-cc_4-11 — Land the §27 half of the `ReadCutEvidence` seam (P3C §27.7)

**Analysis.** The SEAMS_OPEN row (SEAMS_OPEN.md:156) reads "§§24, 27: project P2 §13 `ReadCutEvidence` on every
query", and I5 marks it done. The §24 half landed (P3C.md:407–410). §27 is not covered. Its envelope paragraph (P3C.md:1800–
1804) lists FMT-ENV-1 fields only. FMT-ENV-1 itself (P2 §12.4) carries `as_of: EvidenceCutView` but no freshness,
observed-through watermarks or processing lag. Those live only in `ReadCutEvidence`.

`fquarry decision inspect`, `plan show` and `capital compare` are the reads a company acts on. Without freshness on them, a cached
card built on a stale weighbridge or price feed looks current. The §27.6 refusal FQUARRY-REF-302 ("plan basis
stale") then has no field to test.

**Rationale.** One sentence projects the P2 type that already exists, and a second ties a stale support to the
existing refusal 302 and its existing remedy. INV-DEC-1 already says a card is evidence without permission, so
reading a stale card stays allowed and only dependent admission is held. No new type, code or verb.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -1800,5 +1800,8 @@
 **DESIGN.** Sim may execute admitted company actions. Replay serves pinned traces and dispositions.
 Shadow shows eligible tenant evidence and private draft revisions/card analyses. Reality serves
 public evidence and scope-safe bounds. Each response carries FMT-ENV-1 with evidence class,
 assumptions, closure/time basis, authority state, no-claim flags and `next_actions`. Exact cash, regret
-and quantity components use the §§9.4 and 12.4 decimal-string codec.
+and quantity components use the §§9.4 and 12.4 decimal-string codec. Every card, plan and capital read also
+projects P2 §13.4's `ReadCutEvidence`, as §24.4 does for field and twin queries. A card on a `Stale` or `Unknown`
+support stays readable, with that support named, but a plan or action admission that depends on it refuses
+FQUARRY-REF-302 (exit 6) until `fquarry plan check --ref <ref>` passes on a current cut.
```

## Rulings challenged

None. Every change above implements an existing ruling more precisely (ADJ-E1-11, -14, -23, -24, -31, -34, -35;
ADJ-R1-2/3). None reopens one.

## Checked and fine

**E1 rulings.** P3C implements its assigned rulings concretely, and only the gaps listed above remain:

- jurisdiction routing and worker eligibility (ADJ-E1-26, KA-AGG-29);
- `TwinCalibration` compartments, refusal 460 and the grant lifecycle (-22);
- `EvidenceValueCriterion` and withheld EVSI (-18);
- `AmbiguitySemantics` and `RegimePathSpec` across replans and closes (-19, KA-AGG-27);
- survey estimate kept separate from attribution (-29);
- the receivable and procurement ledgers (-27, -32);
- the `AccountingPolicyOracle` and its six separate fields (-35);
- the `DealCleanRoom` compartment and NONGOAL-3 amendment (-24);
- the capital hypergraph with incumbent and bound on timeout (-34);
- `EstimandAdmission`/`EvaluationDesign`/`CausalStudySpec` (-31).

P4 implements:

- orthogonal `BoundStatuses` with strict `L > m` (-14);
- `SelectionCalibrationSupport` (-20);
- `LineageRole` (-21);
- `IssuerPropertyDisclosure` at property support (-23);
- the shared `RegimePathSpec` in `WorldSeedSpec` (-19).

**Arithmetic and FACTs.** Every numeric fixture in both parts recomputes as printed with `python3 -I`, including
the liquidity fixture (under the conventions R5-cc_4-02 states) and the KA-AGG-32 intervals. The OSHA/MSHA MOU and
FTC 2018 FACTs match their sources. P4 §28.1's Item 1304 FACT agrees with the regulation text I read for
R5-cc_4-09. Labels are used correctly: no TARGET is stated as FACT. The only [U] I needed is the
attributable-interest point in R5-cc_4-09.

**Seams.** The I5 "E1 seam pass" rows for P3C and P4 landed in the part text, apart from the §27 half of
`ReadCutEvidence` (R5-cc_4-11). That covers shared `EvaluationEvidence` replacing P3B's `EvaluationBasis`,
treasury three-value recovery, conjunctive clean-room admission, GATE-CAP-03 consuming `PlantTopologyWitness`,
dated withdrawal/discharge meter binding, the $124.6M stripping and E/O allowance kept out of calibration, BL-A4
under the same `AmbiguitySemantics`, one `RegimePathSpec` across closes, and the P3A name alignment.

**Stage register, beads and refusals.**

- Every other P3C/P4 gate matches its §45.3 row on milestone, treatment, fallback form (`date moves` or
  `narrow:` with its own proof, per ADJ-R1-2), WP and bead, and §46.2/§47 carry the same owners.
- GATE-TWIN-02/07's narrow fallbacks keep the original verdict as ADJ-R1-3 requires.
- P3C's refusal codes stay inside the §S10 400-block, each with its exit and an argv-complete remedy.
- Apart from P3B's INV-STUDY-1/G-STUDY-1 (R5-cc_4-05), I found no dangling registry ID.

Outside the changes above, both parts are at steady state.

REVIEW R5 DONE planning/review/R5_cc_4_on_P3C-P4.md changes=11 structural=0 major=4
