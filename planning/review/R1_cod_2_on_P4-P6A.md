# Round 1 · cod_2 · P4 and P6A

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-cod_2-01 | P4:28 | seam | major | Run the independent candidate and grade audit in M1 ingest and block promotion on missed controls. |
| R1-cod_2-02 | P4:29 | implementability | major | Make holdout admission fail closed on unresolved ancestry and freeze coverage before scoring. |
| R1-cod_2-03 | P4:30 | seam | structural | Bind use eligibility to the actual lot, project, specification and shipment date. |
| R1-cod_2-04 | P4:30 | correctness | major | Restrict price-based pruning to ranked search and preserve feasible outside supply in balance. |
| R1-cod_2-05 | P4:30 | implementability | major | Make Denison discovery auditable and keep known fixtures out of blind coverage. |
| R1-cod_2-06 | P4:31 | correctness | structural | Require a paired feasibility witness for every world and apply a typed materiality threshold. |
| R1-cod_2-07 | P6A:35 | seam | major | Keep the stable gate outcome distinct from fallback and bind the runtime witness to its stage. |
| R1-cod_2-08 | P6A:36 | seam | structural | Use §40's common gate schema and test the generated route inventory against dispatch. |
| R1-cod_2-09 | P6A:37 | implementability | structural | Bind categorical catalogue selectors to compiled claims with a verified bundle index. |
| R1-cod_2-10 | P6A:39 | correctness | major | Distinguish raw intake from the encoded feed cap and verify the actual boundary. |
| R1-cod_2-11 | P6A:39 | seam | structural | Reserve canonical book effects across posting modes, partitions and generations. |
| R1-cod_2-12 | P6A:39 | correctness | major | Keep unknown close amounts typed and require conclusive negative recovery evidence. |

## Changes

### R1-cod_2-01 · Give identity recall its own acceptance check

§28.8 would pass a linker that proposes only easy relations. Sixty correct accepted links can coexist with 60 missed
positives in a frozen 120-positive roster, for 50% candidate recall. ADJ-X6-2 requires auditing recall before grading.
WP-20 (§46) first assigns GATE-TWIN-02 to the M2 twin/geo crates, while the gate is due at M1 and §28.3 places the
spine in ingest. Run the M1 challenge in that module. WP-20 and BD-045 can reuse the receipt. Their holdouts qualify
their own targets. The 0/60 operating characteristic describes audited grade errors. Predeclare a finite must-find
control set and keep discovery coverage separately visible.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -178,5 +178,5 @@
 |---|---|
 | GATE-TWIN-01 · M0 semantics | All 12 base fixtures from B6 §6.9 and 3 added adversarial controls must pass, 15/15. |
-| GATE-TWIN-02 · M1 identity | Audit recall first. Require zero material errors in 60 A-grade link/gate audits. |
+| GATE-TWIN-02 · M1 identity | Recover frozen must-find controls, then require zero errors in 60 A-grade audits. |
 
 **DESIGN** The 12 base fixtures cover ID collision, permit versus measurement group, portable history, permit/county
@@ -188,8 +188,11 @@
 **DESIGN** For the M1 identity audit, use a separately sourced positive roster and negative controls. Candidate
 recall divides roster positives present in generated candidates by all in-scope roster positives, including those
-missed by blocking. Report grade acceptance, false certifications and abstentions by relation and time stratum.
+missed by blocking. Freeze a nonempty must-find positive control roster by claimed relation and time stratum.
+Any missed control blocks promotion of that stratum. Report grade acceptance, false certifications and abstentions.
 Challenge adjacent workings, shared addresses, changed ownership, border cases, portable histories and yards.
-At 0/60 material errors, the pooled one-sided 95% iid upper rate is `1 - 0.05^(1/60) = 4.87%`. A shared filing,
-operator or event is one dependent block. An untested class remains unqualified. B6 §6.9, X6 §4.
+At 0/60 material errors, the pooled one-sided 95% iid upper rate is `1 - 0.05^(1/60) = 4.87%`. Count shared filings,
+operators and events as dependent blocks. The pooled bound covers the audited grade errors. An untested class stays
+unqualified. Run the M1 audit in `fquarry-ingest::spine` with an independent verifier and pass its receipt to WP-20.
+B6 §6.9, X6 §4, ADJ-X6-2.
 
 **KILL-TWIN-1** A false merge, future-observation leak, reconstructable suppression or duplicated mass detaches
~~~

### R1-cod_2-02 · Admit the validation corpus before computing the score

§29 records a known unknown for MIS cell-level dependence. §38's FMT-CORPUS-1 and FQUARRY-REF-270 detect a
recorded shared ancestor. An unrecorded dependency for an unresolved publisher transformation can appear
disjoint. The PA diagnostic links 51/284 positives and 34.04% of candidate source tons, so the WAPE there is
conditional on a selected subset. GATE-TWIN-04 measures positive matched mass but leaves linkage completeness
undefined. Freeze linked-row and mass coverage requirements before seeing outcomes. Keep the adjudicated
25-of-30 transfer design pending. WP-20 can import that disposition while delivering tabular scope.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -301,4 +301,5 @@
     holdout_commitment: Digest,
     groups: MeasurementAndOwnerBlocks,
+    ancestry_audit: CorpusAuditReceiptRef,
     baseline: BaselineSlateId,
     scoring: ScoringProtocolId,
@@ -345,4 +346,7 @@
   transitive estimator overlap as shared lineage. Group common operator reporting even when two agencies use
   different forms. USGS/MSHA, FAF/CFS and WCSC/Census overlap flags are attached by series and vintage.
+  Require an FMT-CORPUS-1 audit that records supported disjointness, shared lineage or unresolved ancestry for
+  each scored field and vintage. Shared lineage triggers FQUARRY-REF-270. Unresolved ancestry holds the
+  structural gate pending and can support a named-publication diagnostic at its declared scope.
 - **G-TWIN-2** Freeze unit, population, link rules and label boundaries before scoring. Matching uses coordinates,
   names, dates and roles available at cut. Outcome magnitude and residuals are unavailable to the linker. Report
@@ -404,4 +408,8 @@
 25 successes. Each success has ≥75% coverage of registered 80% intervals, WIS (weighted interval score) at or below
 the frozen hours baseline, and WAPE ≤25% on positive matched mass. WAPE is `sum(abs(y - prediction))/sum(abs(y))`.
+Register the independent assigned block roster, minimum row and mass coverage per stratum, link rules and the common
+baseline roster before opening outcomes. Preserve unmatched, suppressed and ancestry-unresolved blocks in assigned
+coverage. A block with incomplete ancestry or below-target coverage cannot count as a success. If its mass denominator
+cannot be verified, scope the result to the determinable cohort and keep the broader transfer gate pending.
 Publication/issuer controls and after-fit USGS scaling run outside this score. Report bias, interval width,
 improvement uncertainty and size/portable strata against both frozen baselines. B6 §6.9, P02 §C04, ADJ-X6-5.
~~~

### R1-cod_2-03 · Carry lot qualification independently of source approval

The §30 field `eligible: Assessed<ApprovalRevisionId>` can hold an approval and appear verified without naming
a lot or proving an assay. §18 INV-QUAL-1 and G-QUAL-1 require both a valid approval and passing lot evidence,
including the applicable project tests. Two lots sharing one source, program and product can have different
test outcomes. Keep source/use eligibility reusable for candidate search and bind each qualified flow to §18's
`QualificationReceipt`, which already carries the exact request, versions, cited evidence and expiry. Use §22's
transfer chain to preserve that binding.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -511,5 +511,5 @@
     physical: Assessed<PhysicalPathWitness>,
     legal: Assessed<AccessWitness>,
-    eligible: Assessed<ApprovalRevisionId>,
+    source_use: Assessed<ApprovalRevisionId>,
     operable: Assessed<ServiceWitness>,
     cut: EvidenceCut,
@@ -527,8 +527,14 @@
 }
 
+struct QualifiedLotUseWitness {
+    flow: FlowCellId,
+    qualification: QualificationReceipt,
+}
+
 struct BalanceReceipt {
     manifest: MetroManifestId,
     matched_stock: Vec<InventoryCellId>,
     flows: Vec<FlowCellId>,
+    qualified_lot_uses: Vec<QualifiedLotUseWitness>,
     net_inward: Vec<Claim<QuantityRange>>,
     eligible_stock_service: Vec<Claim<QuantityRange>>,
@@ -611,5 +617,7 @@
 
 - **INV-TWIN-6** A qualified movement requires compatible dated assessments for physical, legal, eligible and
-  operable status on every leg and transfer. A verified unknown-class label counts as unknown for qualification.
+  operable status on each leg and transfer. A source/use assessment admits a candidate. Qualifying a flow also
+  requires §18 G-QUAL-1's passing lot evidence for the exact shipment, project, specification and approval revision.
+  Preserve the lot and evidence across yard transfers. Unknowns remain unknown for qualification.
 - **INV-TWIN-7** Balance consumes only available quantity after commitments and holds. Movement IDs link each
   transfer and parcel. Closing stock, in-transit stock and fulfilled quantities reconcile at the stated time
@@ -660,5 +668,7 @@
 
 **TARGET** Audit 30 independent directed gate-to-destination challenge blocks, including terminal transfers,
-wrong-use/expired-approval, vehicle-prohibited and unknown cases. Report positives, negatives, unknowns,
+wrong-use/expired-approval, vehicle-prohibited and unknown cases. Include two lots at one rated source with
+different project-assay outcomes and a passing receipt at the wrong project or shipment cut.
+Report positives, negatives, unknowns,
 abstentions and misses for each physical/legal/eligible/operable dimension. Require zero false certifications for
 contradicted or unknown facts. Require ≥24/30 cases correct on the applicable dimensions, and route-length error
~~~

### R1-cod_2-04 · Use separate exclusion proofs for ranked routes and feasible supply

§30 ADR-TWIN-06 and G-TWIN-3 admit cost-bound truncation without specifying its query. In a one-period
fixture requesting 100 st, a $10/st source with 40 st available beats a $20/st outside source in a
cheapest-route query. The outside source's 60 st can still remove a 60-st shortfall. §22's allocation
preserves outside supply and shortage independently. Bind every omission to the specific query and proof.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -471,5 +471,5 @@
 evidence. County and CBSA vintages define reporting and destinations. Reverse-search road gates, yards and
 upstream rail and water origins across state and national boundaries. Preserve the outside-origin and unknown
-classes until a cost lower bound and coverage evidence justify truncation. Retain excluded candidates and reasons.
+classes until a query-specific proof and coverage evidence justify truncation. Retain excluded candidates and reasons.
 One historical replay and one withheld contemporary discovery case exercise different failures. Defer any second
 metro until a version is frozen and the target support can be tested on a different geography or mode mix.
@@ -615,6 +615,10 @@
   transfer and parcel. Closing stock, in-transit stock and fulfilled quantities reconcile at the stated time
   cut and mass basis. Keep unknown quantities and unserved demand explicit. INV-P9.
-- **G-TWIN-3** Candidate coverage starts from destinations and preserves external origins. A dropped candidate
-  has a witnessed reason, a cost exclusion with bound, or an unresolved origin bucket.
+- **G-TWIN-3** Candidate coverage starts from destinations and preserves external origins. A cost lower bound can
+  prune a ranked route query against a compatible incumbent, with ties preserved. Coverage, balance and bounds keep
+  feasible outside supply unless a scoped proof shows its exclusion cannot change the reported measure. An
+  unsupported origin remains an unresolved bucket. Record the query, omitted origin and exclusion proof.
+  In the regression, 100 st of demand and 40 st of cheaper local capacity can use 60 st of dearer outside supply.
+  The cheapest route stays local and the network shortfall is zero.
 - **G-TWIN-4** Public fixed-price and cost scenarios obey the competition wall, including provenance and derived
   projections. Own-site decisions use the applicable authorized inputs. Preserve §21's bidder threshold for
~~~

### R1-cod_2-05 · Freeze discovery before the evaluator opens the terminal labels

§30 already discloses Denison and its carrier notice. Freezing thresholds after an implementation starts from
the disclosed terminal can award a discovery hit to a hardcoded seed. ADJ-X6-6 keeps Denison as the blind
candidate-discovery target, with no delivered-contract credit. Give the candidate search the general
dated corpus and destination roster. Place target labels and lookalikes under an independent evaluator,
require provenance from the ordinary search, and hold the blind component pending if it used a
target-specific seed or manual graph edit. WP-20 can still consume the known North Troy replay receipt.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -655,7 +655,11 @@
 
 **TARGET · GATE-TWIN-05 (M2 tabular)** Replay North Troy and both yards with historical dates and an out-of-scope
-control. Freeze discovery search, eligibility and service thresholds before a withheld set that includes the
-Denison terminal evidence and lookalikes. Score independent evidence for the four labels. The Denison discovery
-scores a found candidate, with independent service, flow and rights remaining unknown until proved. ADJ-X6-5/6.
+control. An independent evaluator commits the Denison target and the lookalike labels before opening results.
+Freeze the general source corpus, destination roster, code, seed list and scoring rules. Run the ordinary
+candidate search against that corpus without target-specific seeds, labels or manual graph edits. The receipt
+cites the input rows and search rule that produced the candidate. If target material guided implementation or a
+seed, use the result for regression and hold blind discovery pending an untouched evaluation. Score Denison as
+candidate discovery. Service, flow and rights require independent witnesses. Score the four assessment labels
+separately. ADJ-X6-5/6.
 
 **TARGET** Audit 30 independent directed gate-to-destination challenge blocks, including terminal transfers,
~~~

### R1-cod_2-06 · Make universal policy certificates total over the registered worlds

§31 checks model nonemptiness and variant coverage, but the proof sketch permits an optimizer to calculate
the difference on just the common feasible subset. In a synthetic two-world comparison, a legal baseline
costs $10 in both worlds, while a candidate costs $0 in the first and is infeasible in the second. Skipping
the second yields a spurious +$10 lower bound. Checking exclusions before the objective preserves ADJ-X6 and
§27's minimax regret and flip margins. The sketch also accepts a generic ValueMeasurand with a Money-only
margin and enclosure. Bind both to the same unit, support and horizon and distinguish a resolved subthreshold
direction from indifference, a true sign flip and a proof gap.

~~~diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -791,11 +791,11 @@
     information: InformationContractId,
     outcome: ValueMeasurand,
-    minimum_margin: Money,
+    minimum_margin: OutcomeValue, // nonnegative and in the outcome's registered unit and basis
     limits: SolverBudget,
 }
 
 enum BoundDisposition {
-    CertifiedSign, ExactIndifference, FeasibleSignFlip, EnclosureUnresolved,
-    AllActionsInfeasible, BaselineUnavailable, ModelConflict,
+    CertifiedSign, ExactIndifference, FeasibleSignFlip, BelowMateriality, EnclosureUnresolved,
+    ProposedInfeasible, AllActionsInfeasible, BaselineUnavailable, ModelConflict,
 }
 
@@ -803,5 +803,6 @@
     spec: ComparisonSpecId,
     disposition: BoundDisposition,
-    delta_outer: Option<MoneyEnclosure>,
+    delta_outer: Option<OutcomeEnclosure>,
+    paired_feasibility: PairedFeasibilityProofId,
     witnesses: Vec<FeasibleWitnessRef>,
     nonempty_set: Option<FeasibleWitnessRef>,
@@ -821,10 +822,15 @@
 **DESIGN** For each joint state and registered information sequence, evaluate `Δ = value(proposed) - value(baseline)`
 on the same dates, serviced quantity, transition cost and cash/physical basis. Keep legal feasibility ahead of
-the objective. Apply exact enumeration where small, or independent outer certificates with feasible witnesses.
+the objective. The verifier must cover both policies in every admitted world, including any fallback frozen in
+the policy. A known infeasible proposal or unavailable baseline receives its own disposition and witness. An
+unknown feasibility result leaves a proof gap. Keep these worlds in the receipt and withhold the universal sign.
+Apply exact enumeration where small, or independent outer certificates with feasible witnesses.
 Verify balance, integrality where applicable, quantization/rounding enclosure, cost and rollout over the complete
 registered variant set. Check that decisions are identical for identical available histories. Only allow recourse
 after the registered observation arrives. Use an outer lower bound strictly above the stated positive margin for
 a favorable certification. Reverse the comparison for a certified unfavorable result. Treat exact equality,
-both signs witnessed and a solver interval crossing the margin as separate outcomes.
+both signs witnessed, a certified nonzero direction within the materiality threshold, and a solver interval
+crossing the threshold as separate outcomes. For example, a candidate saving $10 in one world and failing a
+hard access constraint in another returns `ProposedInfeasible` with the failed world's witness.
 
 **DESIGN** A `DecisionCard` shows the paired delta, coverage, worst-case regret, affected volume/cost basis,
~~~

### R1-cod_2-07 · Preserve the actual build and runtime dispositions

§35.7's “2/2 ... or recorded nightly fallback” merges the stable measurement with the independent alternative
release path that ADJ-P-2 permits. §45 and BD-001 currently require green on the stable gate, so neither
silently green-lighting nightly nor silently vetoing the ruling is correct. Record stable results and the
selected toolchain witness separately. §35's runtime report also mixes the M0 fixture route and M1 wedge.
At asupersync v0.7.0, `src/lab/oracle/determinism.rs:769–798` uses `LabConfig::new(seed)` and repeats each
seed twice. Passing it alone exercises default configurations. Explicitly register lifecycle coverage,
record it by stage/target/build, and have WP-04/BD-010–011 consume the M0 witness and WP-17/BD-041 the
normal M1 trace. Pin acceptance remains [U] until those target builds and runs occur.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -167,5 +167,5 @@
 | Gate | Milestone and denominator | Acceptance and fallback |
 |---|---|---|
-| GATE-SUB-STABLE-01 | M0, both native targets | 2/2 slim+process stable builds or recorded nightly fallback |
+| GATE-SUB-STABLE-01 | M0, both native targets | 2/2 slim+process stable builds for stable Pass |
 | GATE-STACK-USE-01 | M0, then every Consume row and target change | All graph, rights, use, behavior and feature checks pass |
 | INT-AS-001 | M0 native intake, M1 normal wedge | One runtime ID, live context, lab/native lifecycle controls |
@@ -173,10 +173,13 @@
 
 The two native targets are `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`. For GATE-SUB-STABLE-01
-both runs use the same package release and effective profile. An optional Consume row with a missing or
-failed witness stays candidate (ADJ-P-2/3).
+both runs use the same package release and effective profile. A stable failure remains in the gate record.
+The release may take the ADJ-P-2 nightly fallback only with separate 2/2 native build receipts for the same profile,
+the selected exact nightly pin, and the matching INT-AS-001 witness. Record the selected path in §45 and BD-001.
+An optional Consume row with a missing or failed witness stays candidate (ADJ-P-2/3).
 
 **TARGET.** In INT-AS-001 run `assert_deterministic_for_seeds` with the registered 1,000-seed LabRuntime protocol
-at the pinned profile (E510–E511, B1 §6.1). Require 1,000/1,000 expected traces and zero divergence on replay.
-Each trace verifies normal-route cancellation/obligation outcomes, effect order and the root-last invariant.
+at the pinned profile (E510–E511, B1 §6.1). Require replay parity for 1,000/1,000 seed pairs. The helper uses
+`LabConfig::new(seed)` at the pin. Run explicit adverse schedules with a registered config and assertions for
+cancellation/obligation outcomes, effect order and the root-last invariant. Record coverage by scheduled case.
 For the seeded ensemble, the one-sided 95% zero-miss bound is `1 − 0.05^(1/1000) ≈ 0.2991%` under independent
 sampling. Record coverage of scheduled cases directly. Repetition of a deterministic schedule provides replay
@@ -184,5 +187,7 @@
 exact retry through an ordinary registered command. A pre-publication cancel leaves zero committed effects.
 The lost-ack path yields one durable effect and one terminal head, with zero second debits on retry (§13,
-GATE-LEDGER-01, ADJ-X1-3, ADJ-X8-1). Store command, target/build, trace, process witness and terminal receipt.
+GATE-LEDGER-01, ADJ-X1-3, ADJ-X8-1). For each stage store command, target/build, trace, process witness and terminal
+receipt. WP-04 supplies the M0 ordinary-route intake fixture. WP-17 must repeat the relevant assertions through
+the M1 wedge command before its integration witness qualifies.
 
 **TARGET.** INT-NUM-001 records oracle build, cases, tolerances, residuals and maximum error. For a threaded
@@ -849,5 +854,5 @@
 FQUARRY-REF-531 | Optional closure or worker unavailable before dispatch, exit 4 | §35.6
 FQUARRY-REF-532 | Worker spawn or I/O failure before effect, exit 5 | §35.6
-GATE-SUB-STABLE-01 | Witness two native stable slim-plus-process builds or record fallback | §35.7
+GATE-SUB-STABLE-01 | Witness two native stable slim-plus-process builds with a separate fallback record | §35.7
 GATE-STACK-USE-01 | Admit Consume rows only with build and behavioral evidence | §35.7
 INT-AS-001 | Prove normal-route Cx use, single effect through retry, native timeout and reap | §35.7
~~~

### R1-cod_2-08 · Use one verifier verdict and test the actual route inventory

§36.4 defines `GateVerdict` with `PassSelfVerified` and an independent receipt in `Pass`. §40.5 defines a
different `GateVerdict` with `Ineligible` and a different `Pass` payload, and §45/WP-06 consume that common
verdict. Two shapes leave writers and gate consumers free to treat a producer run as a different kind of
qualification. Let §36 provide a scope-run payload in the common verifier bundle. §34's dispatch contract
also has aliases, transports and refusal remedies. Comparing generated files to each other can miss an
out-of-milestone handler reachable through an alias, or a remedy that omits a required flag. Compare the
executed route and remedy inventory too. The stale SPINE-CONFLICT preamble can go because current §S1, §S9 and
ADJ-P-1 all agree on the M0 sealer package.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -1,5 +1,2 @@
-SPINE-CONFLICT: §S1 places the sealer binary under `fquarry-gym`. §S9 and ADJ-P-1 govern. The M0
-sealer owns a dedicated package and binary under its own OS user. ADJ-X7-8 governs the FA bridge schedule.
-
 ## 35. Postures, closures, pins, one `Cx`
 
@@ -244,7 +241,8 @@
   for the route definitions (§34). A package budget is enforced through exact membership plus the count ceiling.
   Approval of the scope change and any newly required graph or surface evidence precedes activation.
-- **ADR-SCOPE-03. Separate measurement from milestone disposition.** `GateVerdict` carries the actual denominator,
-  controls and independent rerun receipt. A self-run or source inspection can support development. Only a qualified
-  `Pass` closes a gate that is required for milestone release (§S5, IW-13, §§40–41).
+- **ADR-SCOPE-03. Separate measurement from milestone disposition.** Store denominators and controls in a
+  §40.5 `VerifyBundle` for GATE-SCOPE-01. `fquarry-verify` issues the common `GateVerdict` with the independent
+  rerun receipt bound to the bundle. A producer run is evidence for development. Only the common verifier's
+  qualified `Pass` closes a required gate (§S5, IW-13, §§40–41).
 
 ### 36.4 Types and interfaces
@@ -304,12 +302,8 @@
     verbs: Vec<VerbId>, required_gates: Vec<GateId>, approved_change: DecisionRef,
 }
-enum GateVerdict {
-    Pending, Fail(GateEvidence), PassSelfVerified(GateEvidence),
-    Pass { evidence: GateEvidence, independent_rerun: ReceiptRef },
-}
-struct GateEvidence {
-    command: CommandRef, build: Digest, inputs: Digest, target: TargetTriple,
+struct ScopeCheckEvidence {
+    scope: Digest, target: TargetTriple,
     passed: u64, attempted: u64, required: u64, controls: Vec<ControlResult>,
-    transcript: TraceRef,
+    route_inventory: Digest,
 }
 ```
@@ -325,6 +319,7 @@
   execution and rendering. A missing required input makes the real-evidence gate incomplete.
 - **G-SCOPE-1.** `xtask check-allowlist` resolves local members and package edges per closure, compares registry
-  and generated projections, and checks planned vs active routes. Reject early splits, back-edges, undeclared
-  features on a release path and active verbs missing a proof or owner.
+  and generated projections, and checks planned vs active routes. Verify the actual parser and dispatch inventory,
+  including aliases and each active transport. Parse each executable refusal remedy at its admitted milestone and
+  scope. Reject early splits, back-edges, undeclared features, and active verbs missing a proof or owner.
 - **G-SCOPE-2.** Compare resolved graph and surface to `franken-stack.lock`, `registries/verbs.toml`, gate receipts
   and delivery docs. Require deliberate failing controls and equivalent independent rerun input and build scope.
@@ -348,6 +343,7 @@
   excluding `xtask`, and `≤ 2` ingest through M1), zero undeclared releases or dependency back-edges and zero active
   routes outside the scope/verb intersection. On a frozen control suite, accept 1/1 known-good scope and
-  detect all 5 negatives: unscheduled local crate, out-of-milestone verb, forbidden edge, drifted feature
-  manifest, silent stand-in for a missing real input. Include a rejected 13th main member at the M1 ceiling.
+  detect all 7 negatives: unscheduled local crate, out-of-milestone verb, forbidden edge, drifted feature
+  manifest, silent stand-in for a missing real input, active alias to an unavailable route, and unparseable
+  refusal remedy. The unscheduled crate control includes a 13th main member at the M1 ceiling.
   Require authored receipts and independently reproduced dispositions before marking Pass (IW-13).
 - **KILL-SCOPE-1.** Stop promoting the offending package or route on any active scope or evidence-identity breach.
~~~

### R1-cod_2-09 · Bind categorical selectors to exact compiled claims

§18's CatalogClaimIdentity and §37's mandatory `agency_catalog_program` are categorical. The pinned
`frankensim@1db0c11699:xtask/src/matdb_pack.rs:17–34,2183–2192` defines v3 axes for typed curve and
validity coordinates, with numeric lower/upper endpoints. It does not carry a string-valued TxDOT program,
method edition or project flag on a material claim. §37 mentions a bundle mapping but does not specify
its authority, cardinality or readback. A correct hash on each component would still allow an
RSLA value to be retrieved under another program if the join were loose. Bind a canonical selector index
into FMT-AGGDB-1, require exact local lookup before reading the compiled claim and independently verify
the join under G-QUAL-3. Preserve the ruled v3/v1 compiler pair and both review stages. Add the index digest
to §18's `AggdbBundleManifest` sketch at integration. WP-12 and BD-026 supply the selector-binding receipt,
and BD-027 supplies the real catalogue check where admitted.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -420,5 +420,5 @@
 | Material pack | `frankensim.matdb-manifest.v3`, source `material-tsv-v1` | Individually compiled and byte-pinned |
 | Constitutive pack | `frankensim.matdb-manifest.v1`, `constitutive-v1` | Law, units and operating limits |
-| Bundle | Source/compiled roots, compiler identity, edition, rights | Verify each component before publish |
+| Bundle | Source/compiled roots, selector-index digest, compiler, edition, rights | Verify before publish |
 | Usage receipt | Claim, query, source locator, bundle and full BLAKE3 | Scoped FMT-EXCHANGE-1 |
 
@@ -431,7 +431,12 @@
 The material manifest names the source path and `material-tsv-v1` profile. Its `frankensim.matdb-source.v1`
 TSV rows pair observation and source locator with stable claim IDs, typed scalar or curve values, and
-uncertainty and validity records. Keep the method and selector identity in the bundle mapping and prove
-round-trip selection on both readers. The separate constitutive source binds model, parameter and validity.
-Canonical units carry an audited conversion from the original reporting basis (R3 §§3.2–3.5).
+uncertainty and validity records. Native v3 axes carry typed numerical coordinates. Store categorical program,
+method and project flags in a canonical index bound into `AggdbBundleManifest`. Key the index by the complete
+`CatalogClaimIdentity` and property. Each entry names the compiled material-pack digest and exact claim ID.
+Reject duplicate or ambiguous keys, absent required selector fields and dangling claim references.
+The local reader resolves that exact key before loading the claim. CI reads the referenced native claim and
+independently validates its ID, source, value and unit against the index and original record. The separate
+constitutive source binds model, parameter and validity. Canonical units retain their audited conversions
+(R3 §§3.2–3.5, ADJ-X1-1/2).
 
 ```rust
@@ -524,6 +529,8 @@
 - **GATE-MATDB-01 (M0–M1 TARGET, §18, ADJ-X1-1).** Require a lawful positive, 2/2 independently built packs,
   exact claim IDs, canonical values, unit mappings, full usage digests and refusal readback. Require 5/5
-  registered negatives (mixed v3/constitutive profile, wrong program, missing axis, numeric CoTE, unsupported
-  `Validated` promotion). Hold bulk authoring until this minimum passes. Each admitted family then requires
+  registered negatives (mixed v3/constitutive profile, wrong program, missing selector, numeric CoTE, unsupported
+  `Validated` promotion). Exercise two rows with identical producer/material/property and different programs,
+  values and project flags. Bind the index digest, refuse a swapped claim mapping, and compare both scoped
+  readbacks before promotion. Hold bulk authoring until this minimum passes. Each admitted family then requires
   100% independent transcription agreement and 100% reader, identity and false-friend controls on a nonempty
   roster. Reuse GATE-QUAL-01 for method and true catalogue controls. Synthetic positive parity does not supply a
~~~

### R1-cod_2-10 · Measure the canonical feed cap and raw intake separately

§39.7 calls `BUFFER_BYTES` a second 8,192-byte intake limit. At FA `455fd0fd`,
`crates/fa-cli/src/intake.rs:14–19,70–101,133–139` allocates an 8,192-byte read buffer and loops up to an
operation-specific budget. The 64 MiB intake-batch ceiling and document registry limit apply to that intake path.
`crates/fa-cli/src/external_subledger.rs:165–180` calls `Files::read_text` for detail JSON, then encodes it.
`crates/fa-journal/src/external_subledger.rs:38–40,132–163` applies the 8,192-byte cap to that canonical detail.
ADJ R5 records the buffer and ADJ-X7-1 keeps the measured 111/112-row KAT.
Useful preflight counts real encoded dimensions and identifiers. A valid padded JSON input above 8,192 B
with a valid smaller encoded payload distinguishes the two limits. §25's wording and §46 WP-10/WP-18 and
§47 BD-016/BD-042 should import the full grouped §39 KAT roster; “all six” in BD-016 leaves room to omit cases.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -745,9 +745,11 @@
 ### 39.7 Gates and kills
 
-**FACT (source pin).** The native reviewed-feed row and summary-leg caps are 128 and 32, the encoded detail
-cap and separate intake-buffer limit are each 8,192 bytes (E414, `crates/fa-cli/src/intake.rs:19@455fd0fd`,
-ADJ R5). For the deliberately minimal fixture encoding, 65 header bytes plus 73 bytes per dimensionless row
-implies `floor((8192 − 65)/73) = 111` rows. At 111/112/128 rows the sizes are 8,168/8,241/9,409 bytes. A larger
-header or dimensions reduce the feasible count. Preflight actual bytes and legs in addition to row count.
+**FACT (source pin).** The native reviewed-feed caps are 128 rows, 32 summary legs and 8,192 canonical detail
+bytes (E414, `crates/fa-journal/src/external_subledger.rs:132–163@455fd0fd`). The 8,192-byte intake buffer is a read
+chunk. The operation's registered budget separately limits input (`crates/fa-cli/src/intake.rs:70–101@455fd0fd`).
+For the minimal fixture, 65 header bytes plus 73 bytes per dimensionless row gives
+`floor((8192 − 65)/73) = 111` rows. At 111/112/128 rows the sizes are 8,168/8,241/9,409 bytes. A larger header
+or dimensions reduce the feasible count. Preflight canonical detail bytes, legs and rows, and bound raw JSON under the
+bridge's route budget.
 The gross fold and independent review are separately required (E419–E420, B8 §3.2, X7 §1).
 
@@ -768,4 +770,5 @@
 | 112 and 128 minimal rows | Refuse both by byte cap (`FA-REF-192`, exit 3) |
 | 129 rows | Refuse before encoding or effect (usage exit 2) |
+| Bounded padded detail JSON | Raw input over 8,192 B in budget encodes to the same accepted detail. |
 | `region`, `location`, extra feed field | Ordinary `region` round-trips. Other two refuse. |
 | Self-review and missing grant | `FA-REF-111`/7 and `FA-REF-034`/6, both with zero effects |
~~~

### R1-cod_2-11 · Fence canonical economic effects across slots and posting modes

§25 INV-ACCT-1 and ADJ-P-5 impose one book outcome per business effect. §39's durable `PostSlotKey` includes
the mutable batch coordinates `family`, `generation` and `part`. Two disjoint-looking slots can contain the
same effect, including a native invoice and a reviewed summary, with each individually balancing. A single
book writer merely serializes those two posts unless it tests an invariant across their effect rosters. Use
the existing §13 domain-effect identity, namespace it by book and branch and atomically reserve the entire
roster before send. Hold those reservations through unknown outcomes and keep committed ownership durable.
A correction gets linked effects; changing how a batch is cut does not create a new business effect.
This gives WP-18/BD-042 a discriminating adversarial fixture with no new crate.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -645,4 +645,5 @@
     key: PostSlotKey, revision: Revision, outbox_key: IdempotencyKey,
     worker_pin: FaPinRef, binding: OriginalGrantTuple, intent: ArtifactRef,
+    effect_reservation: BookEffectReservationRef,
     review: Option<ReviewRef>, plan: Option<PlanRef>, state: PostSlotState,
 }
@@ -661,5 +662,5 @@
 | Step | Durable record and required check |
 |---|---|
-| Prepare | Freeze book scope, source cut, policy, ordered detail root, gross fold and one effect owner |
+| Prepare | Freeze the source cut, policy, detail root and gross fold. Atomically reserve the book effect roster. |
 | Review | Bind the exact source document/intent to an authorized reviewer distinct from the uploader |
 | Plan | Bind exact dry-run plan bytes, original grant tuple and idempotency key |
@@ -698,7 +699,11 @@
 ### 39.5 Invariants and guards
 
-- **INV-ACCT-3.** A sent slot freezes effect coordinate, bytes, key, pinned route and grant tuple. At most one
-  post can fulfill the same book effect. A retry keeps the evidence, payload and identity. Outbox history and
-  the original acknowledgment, if any, remain auditable (§25 INV-ACCT-1, §13 INV-LEDGER-2).
+- **INV-ACCT-3.** Under the fenced writer, index `(BookId, BranchId, DomainEffectKey)` to one posting owner.
+  Check and reserve the complete roster in the same ledger transition that creates its slot. A collision
+  returns the recorded owner or a conflict. Keep ownership across native and summary modes, family, part,
+  generation and retry. Retain reservations through unknown outcomes and mark fulfilled effects permanently.
+  A verified non-effect permits an explicit linked replacement. A committed correction names its predecessor
+  and has distinct reversal or replacement effects. A send freezes bytes, key, pinned route and grant tuple.
+  Outbox history and acknowledgment remain auditable (§25 INV-ACCT-1, §13 INV-LEDGER-2, ADJ-P-5).
 - **INV-ACCT-4.** A mere `Sent`, worker exit 0, unverified receipt or local fold yields zero posted amount in
   book-status reporting. Book status follows the verified FA receipt. An unresolved committed-or-unknown slot
@@ -775,5 +780,7 @@
 At M1, extend through the runtime module's normal command. Register abort before send, after-persist/before-send
 restart, lost receipt after commit, unchanged and rotated grants, duplicate delivery, changed bytes under the
-same key, wrong book/effect receipt and close restart. A pre-send abort has 0 posts. Exact authorized recovery
+same key, wrong book/effect receipt and close restart. Race a native invoice and a reviewed summary containing
+the same economic effect. Repeat with a second partition or generation while the first is unknown, and assert
+the second worker never starts. A pre-send abort has 0 posts. Exact authorized recovery
 has 1 original post. All races and replays must have 0 duplicate effects, 0 unexplained cents and 0 close
 publications with unresolved slots. Check the one book-writer fence and native timeout/reap under INT-AS-001.
~~~

### R1-cod_2-12 · Keep an unknown posting visible until an authoritative cut resolves it

§39 INV-ACCT-4 says “yields zero posted amount” even for a sent slot with a lost acknowledgment. The book
could already contain the amount, so a numeric zero in a roll-up or export understates booked money before
close status is examined. §25 requires an explicit blocker. The FA pin validates the acting capability before
reading back a recorded plan (`crates/fa-journal/src/plan.rs:584–624@455fd0fd`). FA-REF-034 after rotation can
therefore coexist with a committed effect. A read miss at a stale cut has the same problem. Specify what
evidence closes the slot negatively. Keep the ADJ-X7-1 rotation path read-only and OPEN-ACCT-21 fail closed
when the pin or credentials cannot prove absence.

~~~diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -692,6 +692,9 @@
 It provides no substitute for the terminal effect verification. Absent a conclusive outcome the slot stays
 `Unknown` (exit 9), including when the rotated grant only proves the original plan can no longer be used.
-A definite recorded non-effect permits an explicitly re-reviewed stale-plan replacement under the registered
-recovery protocol. An economic correction after a resolved commit needs linked reversal/supersession. The
+A definitive non-effect requires either proof no commit-capable dispatch occurred, or an authoritative lookup
+covering the exact original intent and effect roster at a book cut after the last possible commit, with the
+original worker reaped and the writer fenced. A stale snapshot, partial lookup, generic conflict or mere
+absence of a receipt leaves the slot unknown. Only a verified non-effect permits a re-reviewed replacement.
+An economic correction after a resolved commit needs linked reversal/supersession. The
 unknown predecessor remains fenced in both cases until resolved (ADJ-X7-1, X7 §2.1, INV-LEDGER-2).
 
@@ -701,7 +704,8 @@
   post can fulfill the same book effect. A retry keeps the evidence, payload and identity. Outbox history and
   the original acknowledgment, if any, remain auditable (§25 INV-ACCT-1, §13 INV-LEDGER-2).
-- **INV-ACCT-4.** A mere `Sent`, worker exit 0, unverified receipt or local fold yields zero posted amount in
-  book-status reporting. Book status follows the verified FA receipt. An unresolved committed-or-unknown slot
-  blocks closure until reconciled under the same effect coordinates (ADJ-X7-1/2).
+- **INV-ACCT-4.** Book status follows the verified FA receipt. Report a verified booked subtotal and separately
+  list unresolved slots and their planned amounts when authorized. `Sent` and `Unknown` contribute a typed
+  unresolved amount to total book status. Only a verified non-effect contributes a resolved zero for the slot.
+  A local fold stays `NotBookedInFA`. An unresolved slot blocks close (ADJ-X7-1/2).
 - **G-ACCT-3.** Bind quantization and scope, enforced byte/row/leg limits, review independence, exact plan and
   grant before spawn. Validate receipt fields and effect coverage before posting status. Preserve `Unknown`
@@ -771,5 +775,5 @@
 | Self-review and missing grant | `FA-REF-111`/7 and `FA-REF-034`/6, both with zero effects |
 | Lost ack, same capability | Exact plan recovers original entry/sequence, one effect |
-| Lost ack, rotated capability | Read side yields matching receipt and one effect. Unresolved exits 9. |
+| Lost ack, rotated capability | Matching receipt proves one effect. Read miss at a stale or partial cut exits 9. |
 
 At M1, extend through the runtime module's normal command. Register abort before send, after-persist/before-send
~~~

## Checked and fine

The PA workbook reproduces the 2,000-source-ton Potter County discrepancy and the subtotal-name trap. Python
recomputed the 2,268.44-short-ton lane-mile fixture, the rail and recourse controls, the twin gate tails, the
111/112/128-row FA byte counts and the gym worker estimate. The pinned source confirms the v3 material/v1
constitutive split and the capability check before exact-plan recognition. The Whiten control closes mass with
the bypass on both fixtures. The atlas totals seven M0 and twelve M1 main packages excluding `xtask`, with two
named ingest packages. Pinned native admission, lawful pack readback and field validation remain [U] in this review.
