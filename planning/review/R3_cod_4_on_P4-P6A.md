# Round 3 review by cod_4

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-cod_4-01 | P4:§29.3, §30.3; P6A:§35.3, §36.3, §37.3 | implementability | minor | Give each decision an explicit one-sentence reason |
| R3-cod_4-02 | P4:§28.4–28.5, §30.4 | seam | structural | Use the canonical time and traversal types before the twin crate splits |
| R3-cod_4-03 | P4:§28.8, §29.8, §30.8, §31.8 | seam | major | Keep twin integrity failures distinct from eligible narrower exits |
| R3-cod_4-04 | P4:§30.8, §31.3–31.8 | correctness | major | Separate disclosed fixtures from blind discovery and bind the comparison loss limit |
| R3-cod_4-05 | P6A:§35.3, §35.7; P4:§28.3 | implementability | structural | Break the candidate-build and live-runtime proof dependency |
| R3-cod_4-06 | P6A:§36.3–36.7 | implementability | major | Bind milestone scope to registered stage keys |
| R3-cod_4-07 | P6A:§39.1, §39.3–39.7 | correctness | major | Qualify FA branch, provenance and grant outcomes at the pin |
| R3-cod_4-08 | P6A:§35.7, §37.7 | implementability | major | Give compiled-pack and projection stages observable success criteria |
| R3-cod_4-09 | P4:§28.3, §29.1, §31.1; P6A:§36.1 | correctness | minor | Name observation, elapsed-time and fixture bases precisely |
| R3-cod_4-10 | P6A:§37.4 | correctness | major | Freeze the actual TxDOT comparison frame |

## Changes

Apply the diffs in order.

### R3-cod_4-01 Give each decision an explicit one-sentence reason

Eight of ten P4 ADRs and ten of twelve P6A-owned ADRs already contain an explicit reason. ADR-TWIN-03, ADR-TWIN-08 and ADR-SUB-01 have rationale embedded in their text. ADR-SCOPE-03 states the required disposition without its reason. Put each rationale on the decision itself. §37.3 also restates three decisions registered in §§16 and 18. Add a sentence at each restatement so a reader of the implementation handoff sees the reason with the choice.

````diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -263,5 +263,6 @@
 commercial commitments can change their relationship within a quarter. Preserve the operator and native reporting
 basis in every Claim. Publish national, state, metro, county and site claims only at their independently admitted
-supports. ADJ-X6-3/5, INV-P10.
+supports. *Why:* a change in stock or transfer can move reported sales while leaving extraction or capacity fixed.
+ADJ-X6-3/5, INV-P10.
 
 **ADR-TWIN-04** Freeze a no-hours exposure baseline and a simple hours model before trying partial pooling. Use the
@@ -520,6 +521,7 @@
 of county production alone leaves demand, opening stock, capacity and use eligibility underdetermined. Keep net
 inward transfer, eligible inventory service, displacement and residual shortfall distinct. An unmet demand variable
-makes infeasibility visible and an outside source has explicit cost, stock and deliverability limits. ADJ-X6-3/5,
-X6 §§2C/2D, B4 §6.4.
+makes infeasibility visible and an outside source has explicit cost, stock and deliverability limits.
+*Why:* opening stock and dated transfers can satisfy demand even when a local-production snapshot shows a deficit.
+ADJ-X6-3/5, X6 §§2C/2D, B4 §6.4.
 
 ### 30.4 Types and interfaces
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -30,6 +30,6 @@
 
 - **ADR-SUB-01. Assign a posture to each admitted use.** A foundation can have different postures for distinct
-  consumers. Compile-time dependencies, copied code, source cards and process receipts have different failure
-  and upgrade paths. One stack row per use preserves the exact evidence needed to change that decision.
+  consumers. Keep one stack row per admitted use. *Why:* a linked dependency, copied leaf, source card and worker
+  receipt each need a different upgrade test and failure disposition.
 - **ADR-SUB-02. Resolve closures independently, on demand.** Give each activated workspace its own lock and
   toolchain selection. Compile shared `fquarry-wire` from the same local source. Explicitly exclude the other
@@ -271,5 +271,6 @@
   five-state `GateVerdict` (`Pass`, `PassSelfVerified`, `Fail`, `Pending`, `Ineligible`; §40.5, ADJ-R1-3).
   A producer's own passing check records `PassSelfVerified` (the gate stays open; lesson L5). Only the
-  verifier's independent-rerun `Pass` closes a required gate stage (§S5, IW-13, ADJ-R1-2/3, §§40–41).
+  verifier's independent-rerun `Pass` qualifies a required stage (§S5, IW-13, ADJ-R1-2/3, §§40–41).
+  *Why:* an apparently passing run can omit a required route, calendar cut or negative control.
 
 ### 36.4 Types and interfaces
@@ -437,10 +438,13 @@
   law identities explicit. Send owner-routed data and independent checks only after scope, rights and parity
   pass. Compiled local pack bytes serve the admitted readers. The FrankenSim compiler runs in CI.
+  *Why:* the pinned compiler admits material and constitutive sources in different profiles, while local use can
+  be qualified independently of upstream acceptance.
 - **ADR-QUAL-04** (§18). Model precision as a statement about method and result range. A reading's uncertainty
   is a claim about that observation. Keep these inputs separately typed in `MethodPrecisionPack` and
-  `LotAssayRecord` so a reference card cannot clear a hold or supply a missing lot measurement.
+  `LotAssayRecord`. *Why:* published method precision cannot clear a lot hold or supply a missing measurement.
 - **ADR-PLANT-03** (§16). Keep the explicit fresh-feed bypass in the owned Whiten candidate and register the
   effect of T1 on a supported decision, alongside a paired compute budget. Validate the triangular internal
   solve with an independent dense oracle at the same frozen feed and class order.
+  *Why:* fresh feed can bypass the breakage zone and must remain in the discharged mass.
 
 ### 37.4 Types, formats and interfaces
````

### R3-cod_4-02 Use the canonical time and traversal types before the twin crate splits

P4’s two optional wall-clock instants and undefined `EvidenceTimes` omit §9.4’s typed availability bound, observation time and journal position. Equal timestamps cannot distinguish two ledger revisions, and a purported first-availability timestamp provides no witness. Reuse `TemporalStamp` and the recorded head. §20.4's M1 `RoadRouteAssessment` already consumes `DatedTraversalWitnessRef`, while P4 sketches the witness and the twin crate only unlocks at M2. Leaving the definition with the M2 consumer invites a back-edge or two incompatible geometry formats. Place the traversal contract at the already allowed core boundary backed by §10 scopes, with loading and market ownership of the witnesses that populate it.

````diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -60,4 +60,5 @@
 **DESIGN** Persist these records in the CAS and append-only journal. Reuse §8's Claim, §9's time types,
 §10's compiled geography and §13's receipt types. Readers receive compiled object handles with source receipts.
+Use §9.4's availability and journal coordinates so corrections can share a clock time without sharing a cut.
 
 ```rust
@@ -66,6 +67,6 @@
     digest: Digest,
     schema: SchemaId,
-    first_available: Option<Instant>,
-    recorded_at: Instant,
+    first_available: AvailabilityBound,
+    recorded_at: JournalPosition,
     access: ArtifactAccessRef,
     coverage: CoverageReceiptId,
@@ -76,7 +77,5 @@
     source: SourceSnapshotId,
     native_row: RowLocator,
-    valid: TimeInterval,
-    first_available: Option<Instant>,
-    recorded_at: Instant,
+    time: TemporalStamp,
     support: Support,
     basis: Basis,
@@ -91,5 +90,5 @@
     from: TypedElementId,
     to: TypedElementId,
-    time: EvidenceTimes,
+    time: TemporalStamp,
     purpose: RelationPurpose,
     grade: RelationGrade,
@@ -136,5 +135,6 @@
 - **INV-TWIN-1** Evidence time has a validity interval, first availability and recording time. A prospective cut
   binds a witnessed first-availability bound and the captured inputs at lock. Select revisions valid at the date
-  and known in that cut. A backfill serves a labelled retrospective replay. A correction supersedes an assertion
+  and admitted by both the availability cutoff and the recorded head in the immutable cut. Keep unresolved
+  availability typed. A backfill serves a labelled retrospective replay. A correction supersedes an assertion
   from the correction's own availability time. ADJ-X6-1, INV-P4.
 - **INV-TWIN-2** Every certified relation has the correct subject, predicate, purpose and time. Transitive fuzzy
@@ -530,4 +530,6 @@
 geography, §18 qualification evidence, §20 legal payloads and §22 schedules/capacities to their immutable
 revisions. The twin consumes those contracts and reuses the market and logistics kernels.
+The traversal types below are the shared `fquarry-core::contract` boundary for §20.4's M1 routing path and the
+later twin. §10 supplies scoped certificates. Routing and logistics fill the traversal and handoff evidence.
 
 ```rust
@@ -549,5 +551,5 @@
     custody_node: CustodyNodeId,
     window: HalfOpenInterval,
-    service: ServiceWitness,
+    service: ReceiptRef,
 }
 struct DatedTraversalWitness {
@@ -555,5 +557,5 @@
     empty_return_legs: Vec<DatedLegTraversal>,
     handoffs: Vec<DatedHandoffWitness>,
-    cut: EvidenceCut,
+    cut: EvidenceCutId,
 }
 struct LaneAssessment {
````

### R3-cod_4-03 Keep twin integrity failures distinct from eligible narrower exits

The M0 semantics row has no closing fallback. The M1 identity row may use a separately witnessed native registry. §31.8 currently lets every non-leak failure narrow to the analog, which can let a broken proof or a custody failure close the M1/M2 exit contrary to §45.1. State what a valid fallback actually proves. The current P8 BD-046 split already assigns WP-20's closing disposition for GATE-TWIN-DEC-01. Mirror that assignment in the gate home. All three other M2 Twin capabilities and the M3 spatial capability continue to withhold only their own claim.

````diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -184,7 +184,7 @@
 | GATE-TWIN-02 · M1 exit (WP-29/BD-051) | Recover frozen must-find controls and record 0/60 material A-grade errors. |
 
-The §45.3 stage register governs exit and capability scope. Only an independent `Pass` closes those stages.
-`PassSelfVerified` leaves it open. An independently admitted fallback narrows scope and keeps the original
-stage verdict (§§40.5, 45.1, ADJ-R1-2/3).
+The §45.3 stage register governs exit and capability scope. An independent `Pass` qualifies the original scope.
+`PassSelfVerified` leaves it open. A narrower exit requires its own independent proof and preserves the original
+verdict (§§40.5, 45.1, ADJ-R1-2/3).
 
 **DESIGN** The 12 base fixtures cover ID collision, permit versus measurement group, portable history, permit/county
@@ -209,6 +209,7 @@
 **KILL-TWIN-1** A false merge, future-observation leak, reconstructable suppression or duplicated mass detaches
 the affected projection pending a fresh witness. Fallback is `NativeRegistryView`, with native rows, disputed links
-and coverage gaps at their permitted grain. Use that fallback if an M1 A-grade class fails its audit. The M0
-semantics stage has no milestone fallback (§45.3).
+and coverage gaps at their permitted grain. The M0 semantics exit is `date moves`. The M1 exit can `narrow:` to an
+independently verified registry view for an identity or recall shortfall, with unresolved links quarantined.
+Any failed time, confidentiality or movement-integrity predicate keeps the relevant exit open (§45.1).
 
 ### 28.9 OPEN
@@ -1003,7 +1004,8 @@
 
 **TARGET · GATE-TWIN-07 (M1 exit WP-29/BD-051; M2 exit WP-20/BD-045)** Independently pass 5/5 fixed oracle controls
-at each stage. A sealer leak moves the date. Other failures may narrow to an independently admitted analog (§45.3).
-Cover paired worlds, sold/use, the information
-cut, the rail throughput flip and stock service without extraction. Require correct feasible set, disposition
+at each stage. Custody, proof-integrity or sealer failure is `date moves`. For a generator coverage shortfall,
+`narrow:` retain the independently qualified analog trace with its own verified scope and receipt (§§45.1, 45.3).
+Cover paired worlds, sold/use, the information cut, the rail throughput flip and stock service without extraction.
+Require the correct feasible set, disposition
 and feasibility/stock witness in each control. The paired-world control includes a baseline costing $10 in
 each of two synthetic worlds and a proposal costing $0 in one and failing access in the other. It must return
@@ -1015,5 +1017,7 @@
 
 **TARGET · GATE-TWIN-DEC-01 (M2–M3 `capability`, WP-20 / BD-045, BD-046, pending)** Register 30 DFW
-decision-opportunity blocks at M2 and claim the closing disposition at M3 (§45.3). Freeze minimum
+decision-opportunity blocks at M2. WP-20 owns the closing M3 disposition in the BD-046 split (§45.3).
+Where the information target is unmet, carry a pending disposition and structural workbench without blocking M3.
+Freeze minimum
 affected volume, evidence, baseline, action timing, cost/horizon and outcome expiry before recruitment. Include
 independently settled route changes, expiry and supply/demand cases. Compare paired actual alternatives with
````

### R3-cod_4-04 Separate disclosed fixtures from blind discovery and bind the comparison loss limit

Denison is named and described in §§30.1 and 30.8, so a run written by a reader of the plan cannot establish blind discovery of that example. Preserve the useful dated regression and have an evaluator commit a genuinely withheld case and lookalikes. The bound command requires `--loss-budget` and its refusal promises to preserve that budget, but `ComparisonSpec` has only materiality and compute limits. The loss constraint can be omitted from the proof or confused with the significance margin. Freeze it with the common policy basis and keep a case with known budget failure visible. The 30-block empirical cohort should distinguish measured held outcomes, independent deterministic fixture checks and unobserved causal effects. ADJ-X6-5/6 does not let a named discovery or simulated outcome qualify empirical capacity. [Union Pacific notice](https://www.up.com/news/growth/dolese-denison-rock-terminal-260409)

````diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -738,11 +738,10 @@
 
 **TARGET · GATE-TWIN-05 (M2 tabular FA-5 `capability`, WP-20/BD-045)** Replay North Troy and both yards at
-historical dates, with an out-of-scope control. For discovery, an independent evaluator commits the Denison and
-lookalike labels before the run. Freeze the dated corpus, destination roster, code, seeds and scoring rules.
-Run ordinary candidate search without target-specific seeds, manual graph edits or evaluator labels. Cite the
-input rows and
-search rules that produced each candidate. If target knowledge guided implementation or seeding, score that run
-as regression and hold the blind component pending an untouched evaluation. A Denison hit earns candidate discovery
-credit. Assess physical, legal, eligible and operable labels independently. Separate evidence is required for
+historical dates, with an out-of-scope control. Use the disclosed Denison case as a dated candidate-search
+regression. For blind discovery, a separate evaluator commits an untouched eligible terminal and lookalikes
+from the frozen source frame. Freeze the corpus, destination roster, code, seeds and scoring before the run.
+Run ordinary candidate search without target-specific seeds, manual graph edits or evaluator labels. Cite the input
+rows and search rules for each candidate. An untouched hit earns candidate discovery credit.
+Assess physical, legal, eligible and operable labels independently. Require separate evidence for
 service, rights and delivered flows. The historical replay retains its own witnessed scope. ADJ-X6-5/6.
 
@@ -754,5 +753,6 @@
 ≤max(2 mi, 10% of measured path miles) in those cases with an independent route measurement on matching endpoints.
 Documented unknowns stay in the denominator and earn zero verified-positive credit. Test verified-positive
-coverage against a separate predeclared positive roster. A stratum without admissible independent cases is pending.
+coverage against a separate predeclared positive roster. Require each must-find positive on the admitted
+scope. A stratum without admissible independent cases remains pending.
 
 **DERIVATION** The planning tail `sum(k=24..30, choose(30,k) p^k (1-p)^(30-k))` is 0.84742 at `p=.85`
@@ -887,4 +887,5 @@
     outcome: ValueMeasurand,
     minimum_margin: OutcomeValue,
+    loss_budget: OutcomeValue,
     limits: SolverBudget,
 }
@@ -899,4 +900,5 @@
     disposition: BoundDisposition,
     delta_outer: Option<OutcomeEnclosure>,
+    loss_budget_status: LossBudgetStatus, // Satisfied, Breached or Unresolved at the registered cut
     paired_feasibility: PairedFeasibilityAuditRef,
     witnesses: Vec<FeasibleWitnessRef>,
@@ -922,6 +924,9 @@
 
 Evaluate `Δ = value(proposed) - value(baseline)` on the registered basis, with higher value preferred. Match
-dates, service, transition costs and the registered cash or physical measurand. The enclosure and nonnegative
-materiality margin `m` use the same unit, basis, support and horizon. Verify balance, integrality where
+dates, service, transition costs and the registered cash or physical measurand. Bind the enclosure, nonnegative
+materiality margin `m` and loss budget `b` to the same unit, basis, support and horizon. Before recommending a route,
+require a certified lower bound `L ≥ −b` relative to its comparator. If the certified upper bound is below `−b`,
+show the budget breach. Otherwise report unresolved budget status if the enclosure straddles its limit.
+Verify balance, integrality where
 applicable, rounding enclosure and rollout over all registered variants. Identical available histories
 give identical decision rules. Allow recourse only after the registered observation arrives.
@@ -1021,6 +1026,8 @@
 Freeze minimum
 affected volume, evidence, baseline, action timing, cost/horizon and outcome expiry before recruitment. Include
-independently settled route changes, expiry and supply/demand cases. Compare paired actual alternatives with
-held outcomes or independent recomputation at identical support. Score ≥24 actionable and ≥20 material wins
+independently settled route changes, expiry and supply/demand cases. Use held outcomes or independent recomputation
+from held source evidence at identical support. Model-only controls qualify structural proof. A realized effect
+requires observed comparison evidence and the registered identification rule.
+Score ≥24 actionable and ≥20 material wins
 out of all 30 assigned, including unresolved responses and abstentions. A material win exceeds the registered
 error allowance and $0.05 per eligible st net of transition costs on the comparison's basis. Report
````

### R3-cod_4-05 Break the candidate-build and live-runtime proof dependency

§35.7 requires a matching INT-AS-001 witness before the nightly fallback can close GATE-SUB-STABLE-01 at BD-001. The required Consume row also needs a live behavior witness. But BD-010 takes BD-003 and BD-017, whose ancestry includes BD-001. The printed DAG passes a cycle check while the evidence requirements create a logical cycle. Let BD-001 publish a pinned candidate graph/artifact for a verifier-authorized run. Keep all required admission receipts in BD-025 after BD-010/011. In §45.3, keep WP-01 as owner and assign the final two admission receipts to BD-025. In §47, BD-001 finishes the candidate pin and graph controls without waiting on them. The std supervisor can keep qualified local work going after the §35.7 fix cycle. It cannot close M1's mandatory GATE-GYM-01 path without an ordinary-route `Cx` witness (ADJ-X2-1). The current §45.3 already tags that M1 stage `date moves`. §28.3's live public market module also starts at M1, so do not require it during the M0 artifact proof.

````diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -178,6 +178,6 @@
 | Gate | Milestone and denominator | Acceptance and fallback |
 |---|---|---|
-| GATE-SUB-STABLE-01 | M0 exit, WP-01/BD-001 | 2/2 stable native builds or the separately witnessed nightly fallback |
-| GATE-STACK-USE-01 | M0 exit, WP-01/BD-001 | Qualify each Consume row initially and on affected changes |
+| GATE-SUB-STABLE-01 | M0 exit, WP-01/BD-001 then BD-025 | 2/2 stable native builds; narrow: verified nightly |
+| GATE-STACK-USE-01 | M0 exit, WP-01/BD-001 then BD-025 | date moves on required rows; narrow: optional row withheld |
 | INT-AS-001 | M0 exit WP-04/BD-010, BD-011; M1 exit WP-17/BD-041 | One runtime ID, live context and retry |
 | INT-NUM-001 | M0 exit WP-10/BD-021; M1 exits WP-14/BD-031 and WP-13/BD-029 | Pinned oracle parity |
@@ -187,6 +187,8 @@
 The release may take the ADJ-P-2 nightly fallback only with separate 2/2 native build receipts for the same
 profile, the selected exact nightly pin and the matching INT-AS-001 witness. Record the selected path in
-§45 and BD-001 (ADJ-R1-2). A required Consume row failure moves the date. An optional row with a missing or failed
-witness stays candidate under the narrower scope (ADJ-P-2/3, §45.3).
+§45 and BD-001 (ADJ-R1-2). BD-001 makes the pinned candidate and graph evidence available for native intake
+without promising admission. WP-01 sends the graph proof to BD-025, which also checks the required live behavior
+and matching INT-AS-001 receipt after BD-010/011. A required Consume failure moves the date. Optional failed
+or missing rows stay candidate with an independently witnessed narrower scope (ADJ-P-2/3, §45.3).
 
 **TARGET.** In INT-AS-001 run `assert_deterministic_for_seeds` with the registered 1,000-seed LabRuntime protocol
@@ -211,10 +213,13 @@
 while thread divergence narrows to a fixed witnessed thread configuration with no thread-parity claim (ADJ-R1-2).
 Sparse PDLP also needs an independently verified feasible incumbent and certified bound (§§16, 21, ADJ-X4-2,
-ADJ-X5-4). Only an independent verifier `Pass` closes any §35.7 stage (ADJ-R1-3).
+ADJ-X5-4). Only an independent verifier `Pass` qualifies the original stage scope (ADJ-R1-3). For a registered
+`narrow:` exit, retain the original verdict and require independent proof of the reduced scope (§45.1).
 
 - **KILL-SUB-RUNTIME.** If INT-AS-001 still fails after one M0 fix cycle (BET-4), use the bounded std
   threads/sockets supervisor for authorized local work with the same owned obligation and recovery contract.
-  Record missing asupersync integration. Preserve unqualified or unavailable paths when the fallback has no
-  independent witness. A stable-only failure may use the pinned toolchain fallback under ADR-SUB-03.
+  At M0, `narrow:` independently witness local std supervision and record absent asupersync integration.
+  Every required row still needs its own proof. At M1, `date moves` when the wedge lacks live `Cx`
+  (ADJ-X2-1, GATE-GYM-01). A stable-only failure with working runtime may use the separately witnessed
+  pinned nightly configuration under ADR-SUB-03.
 - **KILL-GEO-1** (§10) applies to unqualified native GIS. **KILL-SURF-WIRE** (§12) applies to projection drift.
   The rights gate applies to the actual build, actor, beneficiary, access and workflow (ADJ-P-9, §38).
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -30,6 +30,7 @@
 A steward can correct a relation once while every receipt remains pinned to the revision it used. The ingest closure
 owns parsing, spine and projection modules, licence checks and content-addressed exchange manifests. Compile one
-bounded external-producer geography case through the oracle lane in M0–M1. Through M1 the consumer is
-`fquarry-market::public` when admitted. M2 unlocks `fquarry-twin` on a qualified use and the §36 allowlist.
+bounded geography case through the M0 oracle lane. In M1 the admitted public and routing modules consume
+compiled inputs; the normal-route readback belongs to WP-15 under §10.7.
+M2 unlocks `fquarry-twin` on a qualified use and the §36 allowlist.
 Apply §13 exchange integrity checks, including context binding and root-last publication. *Why:* one shared spine
 prevents divergent corrections while separate national and metro views keep state totals from silently promoting
````

### R3-cod_4-06 Bind milestone scope to registered stage keys

§36.4 persists only bare `GateId` values. The same ID can name more than one stage within a milestone, such as M1 INT-NUM-001 for LP and WLS, and GATE-SURF-02's M2 MCP and DecisionCard routes. One genuine pass could be credited twice despite §45.3 and §40.5. Store the immutable registered stage digests and require scope matching. Remove the duplicate verdict sketch and reference the canonical §40.5 type. Run a negative with one required stage omitted while another carries the same gate ID. This tests milestone bundle completeness under GATE-VERIFY-01 rather than adding a numerical threshold to scope checks.

````diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -333,14 +333,9 @@
 struct MilestoneScope {
     milestone: Milestone, edition: Edition, packages: Vec<ClosurePackage>,
-    verbs: Vec<VerbId>, required_gates: Vec<GateId>, approved_change: DecisionRef,
+    verbs: Vec<VerbId>,
+    required_exit_stages: Vec<Digest>, // §40.5 registered_stage, one per §45.3 exit row in this scope
+    approved_change: DecisionRef,
 }
-// Canonical five-state verdict defined by fquarry-verify in §40.5 (ADJ-R1-3)
-enum GateVerdict {
-    Pass { oc: OperatingCharacteristic, independent_rerun: ReceiptRef },
-    PassSelfVerified { evidence: Digest },
-    Fail { first_failure: StepId, reason: VerifyFailure },
-    Pending { missing: Vec<EvidenceNeed> },
-    Ineligible { why: Ineligibility },
-}
+// Reuse the canonical GateVerdict defined in §40.5 (ADJ-R1-3).
 struct ScopeCheckEvidence { // scope payload bound into a §40.5 VerifyBundle
     scope: Digest, target: TargetTriple,
@@ -358,5 +353,7 @@
 - **INV-SCOPE-2.** A gate can close a milestone only with an independent rerun of the declared claim and controls
   against the exact release evidence manifest. A synthetic substitute is identified as such at ingestion,
-  execution and rendering. A missing required input makes the real-evidence gate incomplete.
+  execution and rendering. A missing required input makes the real-evidence gate incomplete. Reconcile each
+  receipt to its registered stage digest, milestone and release scope. A narrower receipt names its approved
+  fallback and preserves the original stage verdict under §45.1.
 - **G-SCOPE-1.** `xtask check-allowlist` resolves local members and package edges per closure, compares registry
   and generated projections, and checks planned vs active routes. Verify the actual parser and dispatch inventory,
@@ -389,5 +386,6 @@
   and unparseable refusal remedy. The unscheduled crate control includes a 13th main member at the M1 ceiling.
   A failure moves the milestone date under KILL-SCOPE-1 (§45.3, ADJ-R1-2). Only an independent verifier `Pass`
-  closes a stage; `PassSelfVerified` leaves it open (IW-13, ADJ-R1-3).
+  closes this stage; `PassSelfVerified` leaves it open (IW-13, ADJ-R1-3). In the independent milestone bundle
+  control, supply one of the two M1 INT-NUM-001 production receipts in both slots. The omitted stage holds exit.
 - **KILL-SCOPE-1.** Stop promoting the offending package or route on any active scope or evidence-identity breach.
   Use the last qualified allowlist and registered wedge command. If its required evidence is unavailable, keep
````

### R3-cod_4-07 Qualify FA branch, provenance and grant outcomes at the pin

The pinned plan API tests the certificate’s branch against `Id128::TRUNK` before it looks up an already recorded plan (455fd0fd, `crates/fa-journal/src/plan.rs:584–624`). The bridge exposes a generic branch coordinate, so admitting it across every branch can produce a refusal after a retry and misreport the status of an original send. Scope planned writes to the witnessed branch and add a wrong-branch control. X7 observed refusal 034/6 when validation ran against a changed capability. This refusal does not prove absence of a prior commit. Distinguish the leading grant diagnostic from a read-side sequence witness. X1 also found the README’s historical RED status is for revision `46e48c36102d`, so calling the `455fd0fd` binary RED overstates the checker’s evidence. Keep the M0 pin, M1 native, M2–M3 Shadow and M4 book stages unchanged, with the two different narrowed M0/M1 receipts explicit.

````diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -651,6 +651,6 @@
 (E418). `fa consolidate` is a read over supported book scope and omits unrealized profit in inventory
 (E421–E424). FA excludes tax/GAAP policy inference and ERP inventory from its own scope (E397, E440).
-The pinned README gives RED as its verified status and the plan records SoD partial and V34/V38 unproven
-(E398–E400, E443). Source inspection, a native fixture and operator evidence have different coverage.
+The README at this pin reports RED for revision `46e48c36102d`. Its plan records SoD partial and V34/V38
+unproven (E398–E400, E443, X1 audit of B1:94–95). Runtime conformance at `455fd0fd` is pending.
 
 ### 39.2 Verdicts on method
@@ -689,6 +689,5 @@
   after independent admission. A Shadow close reconciles against operator-provided evidence read-only
   (ADJ-X7-8, §§24–25, 33). Any local write capability is confined to an admitted disposable Sim book. *Why:*
-  staging isolates pin conformance and retry safety on a RED-status upstream binary (`455fd0fd`) before tenant
-  closes or posted-book claims depend on it.
+  staging isolates pin conformance and retry safety before tenant closes or posted-book claims depend on them.
 
 ### 39.4 Types and subprocess interface
@@ -751,5 +750,7 @@
 **DESIGN.** Verify the exact `455fd0fd` build, binary digest, exit/refusal registry and recognized response
 schema. Supervise `fa --json` by exact argv in a fresh bounded workdir, with allowlisted environment, explicit
-book/branch and a supervised file root. Qualify any `fad` route and daemon digest separately if used. Use
+book/branch and a supervised file root. At this pin admit exact-plan posting only on TRUNK, as required by
+`crates/fa-journal/src/plan.rs:584–624@455fd0fd`. Any other write coordinate needs separate admitted support.
+Qualify any `fad` route and daemon digest separately if used. Use
 `post --intent ... --dry-run --plan-out ...` or reviewed `subledger feed --dry-run --plan-out ...` as admitted.
 Commit via `commit --plan` under the original still-valid capability, including its exact grant arguments
@@ -761,6 +762,6 @@
 An authorized same-capability recovery can replay the exact plan and match `already_recorded` to the original
 entry/sequence. On expiry or rotation, use a scoped read-side lookup of the exact intent and reconcile with
-verified receipt effects. A diagnostic such as `FA-REF-034` with a sequence is a lead to the read side.
-It provides no substitute for the terminal effect verification. Absent a conclusive outcome the slot stays
+verified receipt effects. `FA-REF-034` is a plan/capability diagnostic. Recover the original sequence and effects
+from authorized read evidence before resolving that earlier send. Absent a conclusive outcome the slot stays
 `Unknown` (exit 9), including when the rotated grant only proves the original plan can no longer be used
 (`crates/fa-journal/src/plan.rs:584–624@455fd0fd` checks capability before recorded-plan lookup). A definitive
@@ -805,11 +806,14 @@
 | FQUARRY-REF-503 | 4 | Exit 4, admitted book or worker unavailable before effect | `fquarry doctor --json` |
 | FQUARRY-REF-504 | 5 | Exit 5, foundation failure before possible effect | `fquarry doctor --json` |
-| FQUARRY-REF-505 | 6 | Exit 6, definite stale plan or intent conflict | `fquarry acct status --slot ID` |
-| FQUARRY-REF-506 | 7 | Exit 7, review, grant, period or SoD block before effect | `fquarry acct status --slot ID` |
+| FQUARRY-REF-505 | 6 | Exit 6, stale plan or definite no-effect conflict | `fquarry acct status --slot ID` |
+| FQUARRY-REF-506 | 7 | Review, grant, period or SoD block with no possible effect | `fquarry acct status --slot ID` |
 | FQUARRY-REF-507 | 8 | Exit 8, pin/schema or receipt check fails | `fquarry acct verify --close REF` |
 | FQUARRY-REF-508 | 9 | Outcome unknown after possible send | `fquarry acct reconcile --slot ID --json` |
 
 Malformed internally generated argv or unexpected upstream exit/code combinations signal adapter verification
-failure before effect. Exit 9 remains distinct from FQUARRY-REF-310 and from domain `Indeterminate` 0/4 (§§12,
+failure before effect. Translate a positively diagnosed grant mismatch on a never-sent slot as an authorization
+block. After any earlier possible send, an upstream conflict or grant refusal leaves the slot at exit 9 until
+its original effect is verified. Exit 9 remains distinct from FQUARRY-REF-310 and
+from domain `Indeterminate` 0/4 (§§12,
 25, 33). Unknowns surface through `acct status --slot ID --json`, which is a read, and `acct reconcile --slot
 ID --json`, whose default is scoped read-side resolution. Exact-capability retry is a dedicated admitted
@@ -844,5 +848,5 @@
 exit and envelope, body and binary digests, receipts and effect-count oracle.
 
-**TARGET (GATE-FA-01; §45.3 stages).** M0 `exit` (`WP-10/BD-016`, narrow fallback KILL-FA-BRIDGE) runs
+**TARGET (GATE-FA-01; §45.3 stages).** M0 `exit` (`WP-10/BD-016`; `narrow:` independently proved workpapers) runs
 KAT-AGG-16 at the pinned `455fd0fd` build (alongside GATE-ACCT-01 KAT-AGG-01..15 in `BD-021`).
 Register the KAT-AGG-16 observations below. Use the source arithmetic and working-tree observations to set
@@ -861,7 +865,11 @@
 
 At M1 `exit` (`WP-18/BD-042`, paired with `GATE-VERIFY-03` on the pinned build; narrow fallback KILL-FA-BRIDGE),
-extend through the runtime module's normal command. Register abort before send, after-persist/before-send
+extend through the runtime module's normal command. Independently verify any `narrow:` `NotBookedInFA` scope;
+keep the fold promotion held when its exact-cent sample is unqualified.
+Register abort before send, after-persist/before-send
 restart, lost receipt after commit, unchanged and rotated grants, duplicate delivery, changed bytes under the
-same key, wrong book/effect receipt and close restart. Race a native invoice and a reviewed summary containing
+same key, wrong book/effect receipt, wrong branch and close restart. Assert that a refused wrong-branch plan
+has no effect on its attempted coordinate and does not resolve any ambiguous prior TRUNK send.
+Race a native invoice and a reviewed summary containing
 the same economic effect; repeat with a second partition or generation while the first is unknown, and assert
 the second worker never starts. A pre-send abort has 0 posts. Exact authorized recovery
@@ -886,6 +894,7 @@
 held closes, independently witnessed authenticated review/recovery, release receipts and measured operating
 budget. A narrowed M0 or M1 workpaper receipt proves only its own scope. GATE-AUTH-06 (§33) covers
-the synthetic company exit independently of book admission. Only an independent verifier `Pass` closes any stage
-(§40.5, ADJ-R1-2/3). The aggregate of all posted claims traces to matching receipts. Any unsupported
+the synthetic company exit independently of book admission. Only an independent verifier `Pass` qualifies the
+claimed original scope. A narrowed exit receipt keeps the original gate verdict and only admits its own scope
+(§§40.5, 45.1, ADJ-R1-2/3). The aggregate of all posted claims traces to matching receipts. Any unsupported
 consolidation remains a separately scoped worksheet.
 
````

### R3-cod_4-08 Give compiled-pack and projection stages observable success criteria

§37.7 names two independently built packs, but the roster has two different formats and requires reproduction of each from the same bytes. A producer can read one material and one constitutive output and report 2/2 without verifying an independent reproduction. A swapped index mapping is an additional integrity mutation mentioned in prose outside the five named negatives. Make its count explicit while retaining the §45.3 five-negative denominator, and keep a successful local fallback separate from pinned conformance. P8 also assigns GATE-VERIFY-03 capability stages to M2 MCP and M3 ftui. Tie the substrate’s actual target graphs and §34 controls to those records so a build graph cannot imply transport parity.

````diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -216,4 +216,9 @@
 `narrow:` exit, retain the original verdict and require independent proof of the reduced scope (§45.1).
 
+At M2, `GATE-VERIFY-03` is a capability under WP-22/BD-045 for the admitted `fastmcp-rust` closure; at M3 it
+is a capability under WP-25/BD-046 for the admitted `ftui` graph. Bind the build, selected features and targets
+and the scoped §34 route proof. A failed conformance capability invokes KILL-SURF-WIRE and keeps only the
+verified CLI scope (§45.3).
+
 - **KILL-SUB-RUNTIME.** If INT-AS-001 still fails after one M0 fix cycle (BET-4), use the bounded std
   threads/sockets supervisor for authorized local work with the same owned obligation and recovery contract.
@@ -579,15 +584,18 @@
 
 - **GATE-MATDB-01 (M0 `exit` WP-10/BD-021; M1 `exit` WP-12/BD-026, §18, ADJ-X1-1).** M0 requires a lawful
-  positive, 2/2 independently built packs, exact claim IDs, canonical values, unit mappings, full usage digests
-  and refusal readback, plus 5/5 registered negatives (mixed v3/constitutive profile, wrong program, missing
+  positive dual-pack bundle. Independently build both component packs twice from the pinned inputs and compare
+  output digests and the local reader's exact claim IDs, values, units, full usage digests and refusal readback.
+  Run the 5/5 registered negatives (mixed v3/constitutive profile, wrong program, missing
   selector, numeric CoTE, unsupported `Validated` promotion). Exercise two rows with identical
   producer/material/property and different programs, values and project flags; bind the index digest, refuse a
-  swapped claim mapping, and compare both scoped readbacks before bulk authoring. M1 qualifies the loader path on
-  the pinned FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`) or closes on an independently receipted
-  fixed-fixture fallback under KILL-PROG-MATDB (§42.2, §45.3, ADJ-R1-2/3). Each admitted family then requires
+  swapped claim mapping in a separate integrity control, and compare both scoped readbacks before bulk authoring.
+  M1 qualifies the loader path on
+  the pinned FrankenSim build (`GATE-VERIFY-03`, `WP-12/BD-026`). For failed pack parity, `narrow:` release
+  independently verified fixed fixtures and withhold the failed pin/pack claims under KILL-PROG-MATDB
+  (§42.2, §45.3, ADJ-R1-2/3). Each admitted family then requires
   100% independent transcription agreement and 100% reader, identity and false-friend controls on a nonempty
   roster. Reuse GATE-QUAL-01 for method and true catalogue controls. Synthetic positive parity does not supply a
-  lawful catalogue release. If M0 qualification fails, scope may narrow to independently admitted typed local
-  cards (§45.3). The M1 exit fallback has the separate fixed-fixture scope above.
+  lawful catalogue release. At M0, `narrow:` retain independently admitted typed local cards after pack parity
+  failure (§45.3). A licence, custody or integrity breach keeps the applicable exit open (§45.1).
 - **GATE-FSIM-DRIFT (M1 `monitor`, WP-12/BD-026; quarterly and every affected pin change).** Non-blocking monitor
   (§45.3, ADJ-R1-2): require 1 FrankenSim git revision across readers, registered lifts and parity tools, matching
````

### R3-cod_4-09 Name observation, elapsed-time and fixture bases precisely

The Summit dates are 655 days apart, or 21 calendar months plus 17 days. The displayed USGS commodity terms sum to 2,403 Mt versus the published 2,400 Mt total at its coarser precision. MIS tonnage and projected values are different inputs, so the tonnage should be described by its rounding grain. In the rail fixture the X6 value function takes uncommitted qualified availability, which equals A's production only under a stated assumption. Calling it capacity would permit a wrong decision at 31,000 st of production with 7,000 st committed. The mining snapshot counts 44 crate directories and 583,867 nonblank Rust source lines. Counting the 1,011 tracked Rust files in `git archive f3134cb2 crates` gives 612 fewer lines than E103's count. [USGS crushed stone publications](https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information)

````diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -43,6 +43,5 @@
 announcement, legal closing, operational handover and registry updates on their own dates. Preserve competing readings
 of a historical operating perimeter until scoped evidence resolves them. *Why:* administrative keys lag M&A and
-collapse distinct physical roles (Summit still appears on 57 MSHA IDs 21 months post-close), so mutating or
-merging them corrupts historical perimeters. ADJ-X6-1/2, IW-06.
+collapse distinct physical roles, so mutating or merging them corrupts historical perimeters. ADJ-X6-1/2, IW-06.
 
 **FACT** The Summit closing exhibit dates completion to February 10, 2025. The November 27, 2026 MSHA snapshot
@@ -239,5 +238,6 @@
 **FACT** The Q2 2026 USGS Minerals Industry Surveys (MIS) gives 2025 U.S. estimates of 1,480 million metric tonnes
 of crushed stone and 923 million metric tonnes of construction sand and gravel sold or used by producers. The
-published combined total is 2,400 million metric tonnes on the bulletin's rounding and projection basis. Mineral
+published combined total is 2,400 million metric tonnes at its display precision. The displayed components
+sum to 2,403 million metric tonnes. Mineral
 Commodity Summaries (MCS) 2026 separately gives 870 million metric tonnes of 2025 domestic construction sand and
 gravel production. The 53 million metric tonne display gap is 6.09% of the MCS estimate. Its causal attribution
@@ -799,6 +799,7 @@
 
 **FACT · synthetic known answer** Two quarry IDs each have 10,000 annual operator-hours. An observed state-quarter
-fixture total is 60,000 st of production. Both sites can produce 20,000–40,000 st in the quarter. Only A supplies
-eligible incremental material to a destination requiring 35,000 st that quarter. With no opening stock or
+fixture total is 60,000 st of production. The compatible quarterly production is 20,000–40,000 st per site.
+A's production in this fixture is fully available, uncommitted and qualified for a 35,000 st quarterly order.
+B is ineligible there. With no opening stock or
 other available local supply, a rail option costs $18,000 per quarter and displaces emergency supply at $3/st
 of qualified incremental delivery. Monotone quarter net value is `3 × max(0, 35,000 - A) - 18,000` USD when
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -251,6 +251,6 @@
 which crate owns it and which evidence justifies activation (§§32, 34, 45).
 
-**FACT.** Mining's post-mortem records 44 packages and about 584k LOC with M0 open at the inspected early
-milestone snapshot, and documents gates that accepted missing-source substitutions (E101–E106, E142–E145,
+**FACT.** Mining's pinned snapshot counts 44 crate directories and 583,867 nonblank Rust lines with M0 still
+open. It records gates that accepted missing-source substitutions (E101–E106, E142–E145,
 IW-13). The count is a historical project observation. Scope is governed by explicit packages, interfaces and
 reachable verbs for the current milestone (§S7, §S9, ADR-WEDGE-01).
````

### R3-cod_4-10 Freeze the actual TxDOT comparison frame

I reparsed the cached June 30 catalogues using the corresponding program columns. Full concrete CRSQC crossed with the first nine **bituminous** tables yields 65 shared keys, 57/50/54 differences in RSLA/RSMD/RSAI and 64 differing on at least one of those three fields. Truncating **both** catalogues to Tables 1–9 yields just 36 pairs, 30/26/29 differences and 35 keys with any difference. The wording currently instructs an implementer to truncate both, which would fail the registered known answer. This is the X1 frame behind ADJ R12, with no threshold change. P3A §18.8 repeats the ambiguous table wording; its companion correction should retain the existing 57/50/54-of-65 P8 stage. [TxDOT CRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf), [TxDOT BRSQC](https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf)

````diff
--- a/planning/plan_parts/P6A.md
+++ b/planning/plan_parts/P6A.md
@@ -533,7 +533,8 @@
 agency-level result to fill a required project test (§18, E339–E343).
 
-**FACT.** The June 30, 2026 TxDOT CRSQC and BRSQC comparisons over Tables 1–9 find 65 shared producer/material
-keys. Differences arise on 57/65 RSLA, 50/65 RSMD, 54/65 RSAI and 64/65 on at least one measured field
-(ADJ R12, E390, GATE-QUAL-01). For `0050317/018` use the distinct program columns and preserve
+**FACT.** Join the full June 30, 2026 concrete CRSQC to BRSQC Tables 1–9 (hot-mix and surface treatment) on
+producer/material. The 65 matched keys differ on 57 RSLA, 50 RSMD and 54 RSAI values, with 64 keys differing
+on at least one of those three comparable numeric fields (X1, ADJ R12, E390, GATE-QUAL-01).
+For `0050317/018` use the distinct program columns and preserve
 per-cell flags. CoTE number strings are inspectable as source records. Numeric use requires the independently
 verified reporting unit and specimen context (OPEN-MATDB-1, ADJ-X1-2).
````

## Checked and fine

I checked nine Twin and eighteen substrate-owned stage rows against current §45.3, including the drift monitor, and checked the referenced pin and close stages. The exact surface audit reported zero findings in P4 and P6A. Its final global exit was 3 for five findings with P3B use sites. All ten diffs applied in scratch, preserved zero findings in the two parts, and left explicit Whys for ten P4 ADRs, twelve P6A ADRs and three restatements. Python, pinned-source reads and the frozen publisher files reproduced the MSHA and Exhibit 95 counts, PA diagnostics, forecast and binomial denominators, route and rail fixtures, native target and pack counts, and FA byte, rate and conversion arithmetic apart from the corrected scope and count above. The FA pin and native runtime qualification remain pending. [ECCC reporting guide](https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/reporting-guide.html), [DOJ final judgment](https://www.justice.gov/atr/case-document/file/502321/dl), [NIST conversion tables](https://www.nist.gov/system/files/documents/2025/12/23/2026_NIST_HB133_AppendixE-20251222.pdf?v=8).
