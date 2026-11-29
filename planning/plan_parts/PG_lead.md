## Appendix G — Glossary

### G.1 Aggregates vocabulary

| Term | Meaning in this plan |
|---|---|
| Aggregates | granular mineral construction material: crushed stone, construction sand and gravel, and recycled or manufactured substitutes; sold mainly by the short ton |
| Crushed stone | quarried rock (mostly limestone and dolomite, also granite, trap rock, sandstone) drilled, blasted, crushed and screened |
| Construction sand and gravel (S&G) | unconsolidated natural deposits excavated from pits or dredged, then screened and often washed |
| Quarry / pit | a hard-rock extraction site / an S&G extraction site; agent vocabulary uses "quarry" for both (spine §S1) |
| Portable plant | a crushing or screening spread that moves between sites; one reason an MSHA mine ID is not a physical site (E023) |
| Overburden, stripping ratio | material removed to reach saleable rock; its ratio to saleable tons |
| Bench, face, burden, spacing | the geometry of a blast: bench height, the working face, and the drill-hole pattern |
| Powder factor | explosive mass per unit of rock broken in a shot; Pennsylvania's annual explosives-per-reported-ton ratio is a weak prior only, in publisher source tons (OPEN-TWIN-3, ADJ-X5-6, App. J.5) |
| PPV | peak particle velocity of ground vibration at a structure; a real site's limit comes from its dated permit or jurisdiction instrument (§23); 30 CFR 816.67 is a synthetic reference only |
| Primary, secondary, tertiary crushing | successive size-reduction stages (jaw or gyratory; cone; impactors) |
| VSI, HSI | vertical- and horizontal-shaft impactors; VSI shapes particles and makes manufactured sand |
| CSS | closed-side setting of a cone or jaw crusher; a principal plant control |
| tph | short tons per hour, the plant throughput unit |
| Closed circuit | a crusher whose screen oversize returns to it |
| Gradation | particle-size distribution, read against sieve sizes; product specs bound it |
| Minus-#200 | fines passing the 75 µm (#200) sieve; often the binding wash and spec constraint |
| Saleable yield | the fraction of plant feed that leaves as sellable products |
| Co-product slate | the joint set of products one feed and plant setting produce; prices interact through it |
| Manufactured sand | fine aggregate made by crushing (often VSI) rather than dug |
| #57, base, screenings, rip-rap | common products: a coarse concrete size number, dense-graded road base, crusher fines, large armour stone |
| Wash plant, fines ponds | water-washing to remove clay and fines; ponds settle the washed fines and limit operation when full |
| LA abrasion, Micro-Deval, soundness | durability tests (percent loss); DOT source approvals rate sources on them |
| RSLA, RSMD, RSAI | TxDOT rated-source Los Angeles abrasion, Micro-Deval and acid-insoluble values (program scope is measured, §18) |
| ASR | alkali–silica reaction; a concrete-aggregate qualification concern |
| Bulk specific gravity (SSD), absorption | density and water uptake properties used in mix design; G_sb,SSD uses M_SSD in its numerator (ADJ-X5-6) |
| Flat and elongated (ASTM D4791) | particle-shape limits, reported on a mass or count basis |
| Source approval | a DOT's dated admission of a source (often a ledge or a product) for a use; it expires and is re-tested, and a shipment also needs passing lot or project evidence (§18) |
| Letting | a DOT's opening of contract bids; installed-bid item prices are not FOB aggregate prices (E872–E873) |
| FOB / delivered | price at the plant gate / price including freight to the job |
| Freight-adjusted ASP | Vulcan's average selling price excluding freight and delivery revenue; other issuers' ASPs (MLM reported vs organic, Knife River incl. freight) are different measurands (App. J.2) |
| Haul cycle | load, loaded travel, dump, empty return and queueing time for one truck trip |
| Legal payload | the heaviest lawful load for an axle configuration and route (bridge formula, state rules) |
| Scale house, scale ticket, load-out | the weighing point, its per-load record, and the act of loading trucks |
| Yard / terminal | a distribution point fed by rail, barge or ship from a distant quarry |
| Unit train | a train carrying one commodity between one origin and one destination; in the TXI case the receiving yards took 75–100-car trains (E1031), which is not a fleet-wide figure |
| Stockpile survey | volumetric measurement (often drone or LiDAR) converted to tons through bulk density and moisture |
| Reconciliation | a weighted least-squares estimate of stock that joins tickets, belt scales, moisture, bulk density and surveys with their shared-bias covariance, holds inventory ≥ 0 and never plugs a difference (§17, ADJ-X5-3) |
| Resources, reserves | distinct S-K 1300 evidence layers: reserves additionally require modifying factors and economics (§14); this plan never makes a reserve-disclosure claim |
| QP | the qualified person under S-K 1300 |
| Depletion | cost recovery of the mineral property as tons are produced or sold (cost or statutory percentage method) |
| ARO | asset retirement obligation: the present value of required reclamation |
| Severance tax | a state tax on extracted or removed material; its trigger is typed (`SeveranceTrigger`) and differs by state (Minnesota ordinary operator base under verified Minn. Stat. §298.75 subd. 2(a)/1(d): excavated quantity triggered at the first of removal from the extraction site, including contiguous operator stockpiling property, or sale, with a separate qualifying in-state stockpile branch; actual county imposition, importer/multimodal apportionment and production-pack freeze stay scoped/OPEN; ADJ-X7-3, §25.3) |
| MSHA mine ID, controller | MSHA's identifier for a mine or portable operation and the entity recorded as controlling it |

### G.2 System vocabulary

| Term | Meaning |
|---|---|
| Sim, Replay, Shadow, Reality | worlds (§33): Sim admits modelled effects through `action simulate`; Replay is read-only reconstruction; Shadow shows governed tenant claims and optional private drafts; Reality holds public claims and scoped forecast registration; no world has a live actuator |
| Sealer, sealed truth | the separate process and OS user that holds world seeds, hidden parameters and scorer secrets |
| Misspecification family | the declared set of ways a sealed world may differ from the model under test |
| PolicyArtifact | a frozen, content-addressed policy submitted for evaluation |
| ConfirmationRequest | a frozen evaluation protocol: worlds, stresses, metrics, α sequence |
| Receipt | the record of one evaluation, signed by the sealer |
| DecisionCard | one schema for a decision: options, minimax regret, flip margins, evidence and value of information, `WorldRef`, no-claim flags, authority reference |
| Charter, Mandate, PlanOfRecord | the authority chain: who may decide what, delegated and attenuated, and the adopted plan |
| Envelope, `next_actions` | the common FMT-ENV-1 response wrapper (encoding exact `i128`/`u128` money and quantity components as canonical decimal strings, §12.4) and the scoped commands that lead from a result or refusal |
| Refusal | a typed, coded outcome with an exit code, a bounded explanation, its visible scope and any permitted recovery (App. I); an exit-4 result can still carry admitted claims |
| No-claim flags | zero-sized, always-false markers that a release can never assert: five permanent (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification) and one provisional pending M0 schema ratification (OPEN-SURF-1, §12.6) and M2 competition-law counsel review (competition-law clearance; ADJ-P-10, OPEN-PROG-1, §44.2) |
| Tally | the custody and reconciliation subsystem |
| Parcel | a support-typed quantity of material with its properties and their uncertainty |
| T0 / T1 / T2 | plant fidelity tiers: regime-conditioned slates, paired at M0–M1 with H-B2-D empirical feasible sets (ADJ-X5-1) / unit models (Whiten crusher, screens), M2 by gated promotion / dynamic bins, ponds and outages, only where timing reverses a decision (ADJ-P-12) |
| Monitor lane | a registered public forecast series scored as it resolves; it supports no operating-skill claim (ADJ-P-6) |
| Qualified reach | which sources can lawfully and physically serve a demand cell with an approved product, witnessed by scoped lane certificates (`ScopedLaneCertificate`: `physical`, `legal`, `eligible`, `operable`) bound to operands and evidence cut (§10.4, §30) |
| Support, Measurand | the typed spatial grain, temporal grain and counted population of a quantity, and its family (`World`, `Contract`, `Counterfactual`); additive rollups require disjoint counted populations or an explicit allocation (§§8, 10) |
| EvidenceCut | the valid-time, first-availability and recorded-journal cutoffs, with a completeness witness, that a result was computed under; it prevents retrospective leakage (§9) |
| KernelCtl | the deterministic control handle (domain time, calendar, keyed randomness, budget, tie-break) passed to pure domain kernels in place of `Cx` (§13, §35) |
| DomainEffectKey | the stable business identity of one consumption of stock, slot or obligation across its authorized phases; admission keys on it (§33, ADJ-X8-1) |
| EffectTransitionKey | the domain effect plus phase and authoritative event or revision identity, which fences each transition (§33) |
| OccurrenceId | the exact identity of one request, used for retry and status lookup (§33) |
| PreparedEffect | a preview of a proposed effect with its delta, basis and validity; only the authorized Sim route (`action simulate`) can commit one, and no route reaches a real actuator (§33) |
| CustodyTransferEvent | the single B2 → B4 → B8 hand-off carrying `DomainEffectKey`, `EffectTransitionKey`, lot, origin legal entity, wet tons, moisture, reconciled dry tons, stripping phase and normal/actual capacity hours (§17.4, ADJ-X5-7, ADJ-P-5) |
| SurveyPostingGate, ResidualAttributionGate | the rule that a statistically unresolved survey residual never creates a named loss or a plug, and that changing α alone never changes the books; a controller-approved estimate revision moves the books under its own evidence and policy. Estimation, attribution, valuation, recognition and posting have separate dispositions (§17, §25, ADJ-X7-9 as narrowed by ADJ-E1-29) |
| ApprovalRevision | an effective-dated revision of a DOT source approval, distinct from per-lot test results (§18) |
| PostSlot | the fenced FA bridge slot that freezes payload bytes, idempotency key and the original grant tuple across retries (§39, ADJ-X7-1) |
| LicenceTier, RiderDisposition | the four data-rights tiers (`T1PublicDomain` … `T4Banned`) and the per-workflow suite-rider clearance record (§38, ADJ-P-9) |
| Wedge, MVC-0, Analog-Limestone-01 | the first build: a signed end-to-end trace on a synthetic limestone quarry, plus the mirror and forecast clock spine |
| Bundle, GateVerdict, OC | the evidence package for a gate, the verifier's ruling, and the threshold's operating characteristic (§40) |
| `NotBookedInFA` | label on figures from the in-gym accounting fold that were not posted through franken_accounting |
| KA-AGG, KAT-AGG, PX-AGG | domain known answers, accounting and tax known answers, planted exploits |
| `Cx` | asupersync's capability context, confined to the `fquarry-runtime` supervisor (ADR-RT-01, INV-RT-1); domain kernels never see it and receive `KernelCtl` |
| aggdb | the aggregates materials bundle in FrankenSim formats (v3 material + v1 constitutive packs) |
| `fa`, `fad` | the franken_accounting CLI and daemon; `fa --json` at pin `455fd0fd` is the one admitted Worker subprocess (§39); a `fad` route needs its own qualification |
| UNPINNED | a build or result from a working tree that differs from its pin; never counts toward a gate |
| FA-n, FP-n | flagship archetypes (where the system must work: FA-1…FA-5) and flagship programs (cross-archetype capabilities with their own acceptance receipts: FP-1…FP-8, §6.4) |
| INT-SLICE-nnn | the five executable vertical slices kept green on every verification-runner build from M0 (§6.5) |
| Verification runner | `rch` build workers and `dsr` release hosts invoked by repository scripts; no GitHub Actions workflows (ADR-VERIFY-08) |
| PlanEvidenceBundle, EvidenceStatus | the released archive that makes the plan's premises reproducible (pins, archives of unpushed commits, locks, scripts, case file), and each premise's tag: `CheckedAtPinnedSource`, `ObservedWorkingTree`, `ReportedInCompanion`, `NotReproducedHere` (§40.3) |
| IndependenceClaim | which of independent custody, recomputation, implementation or empirical measurement a receipt claims; a UID change supplies custody only (ADR-VERIFY-06) |
| ClaimFamilyId | the sole key of lifetime α spending; a new policy digest, alias, author, checkpoint, comparator or analysis is the next request in the same family (§§11, 32, 40.7, D.8) |
| NumericalProofReceipt, SetCoverageReceipt | the two certificates in a `BoundReceipt`: what was proved over the declared set, and whether (and under what assumptions) the set covers its target (§8, §31) |
| NullFamilySpec, AlarmEventSpec | the registered null family, filtration, stopping, horizon and alarm event of a monitor or null gate, with its scope `AverageUnderGenerator`, `UniformOverRegisteredRegimes` or `UniformOverNullFamily` (§11.7, §40.7) |
| UncertaintySpecRef | the one required uncertainty root of a decision claim; it owns a graph of components, shared latents, coupling constraints, structural alternatives and a residual term (§8) |
| ConfidentialityPredicateSet | the conjunction of typed confidentiality predicates on a column, record or artifact; joins take the union, and satisfying one never discharges another (§38.4) |
| EvidenceValueCriterion | `BayesExpected` (EVSI), `MinimaxExpectedRegret` (regret reduction) or `WorstRealization`, registered per DecisionCard (§27.4, D.6) |
| AmbiguitySemantics, RegimePathSpec | how a robust optimizer treats persistent latents, transitions and replanning; and the single long-horizon regime path shared by every affected site, cell and node (§31.3, D.6) |
| LineageRole | the typed role of a lineage edge: exact arithmetic dependency, estimator input, shared measurement error, shared sampling unit, common physical driver or metadata-only (§29.5, §38) |
| TwinCalibration | the admitted tenant-local purpose under which a tenant's authorized evidence fits its own restricted simulator; fitted state is a restricted derivative (§24.5, FP-1) |
| EstimandAdmission, EvaluationDesign | the contract that admits a narrow real-world estimand (intervention, authority, unit, horizon, assignment, interference, counterfactual, information target), and the declared design of every evaluation: `SimulatorPairedContrast`, `ObservationalConcordance`, `OperatorRandomizedTrial`, `QualifiedQuasiExperiment` (§24.8) |
| CausalStudySpec, CausalEvidenceCard | the frozen design of an operator-run study and its result, binding assignment, adherence, interference, carryover, outcomes and analysis population (§24.8, FP-2) |
| SelectionCalibrationSupport | the frozen protected strata and selection-aware calibration evidence a transfer claim needs when selection used the same outcomes (§29.8, KA-AGG-37) |
| TwinBoundProjection | a twin comparison's projection of a `BoundReceipt` plus its loss budget and `LossBudgetStatus` at the registered cut (§31.4) |
| IssuerPropertyDisclosure | the observation class for S-K 1304 property tables and technical report summaries, entered only at its property and period support (§28) |
| CapitalPortfolioGraph | the capital hypergraph of candidates and their dependencies (prerequisite, exclusion, joint fixed cost, shared upside cap, shared resource window, deferral or abandonment), optimized on one cash ledger and a shared regime path (§26, FP-5) |
| DealCleanRoom | the counsel-gated transaction compartment for non-public target data, with its own identity, process, storage, reviewed outputs, expiry and disposal; disabled until OPEN-CAP-4 (§26) |
| DriverDutyState | a driver's qualification and remaining duty under the dated FMCSA part 395 edition; part of the tour certificate, never reset by changing trucks (§20) |
| JurisdictionAssessment | the activity × workplace × operator × equipment × phase × date determination of which safety, road, rail and marine packs apply (§23) |
| ReceivableClaim | gross due, disputed, collectible estimate, booked allowance and cash for one customer claim, with its common-risk debtor group (§21, §25) |
| QualityIncident, AffectedPopulation | a post-release quality failure and the shipped parcels it touches (suspected, supported, excluded), derived from genealogy; remedies are new events (§18) |
| CommercialDecisionPackage | the coupled lines, terms, horizon, campaign and outside option to which the delivered-cost floor applies (§21) |
| ProcurementCommitment | a purchase commitment through request, arrival, partial acceptance, hold, invoice, three-way match, settlement and return; it serves one plan (§19, §25) |
| DownstreamPerformanceContract | the purpose-limited link from a product slate to the receiving mix's supported response and total functional cost (§18, FP-3) |
| AccountingPolicyOracle | an independently prepared domain-accounting answer from contracts, tickets, custody, invoices and instruments, scored separately from FA parity (§39) |
| StorageDurabilityProfile | the barriers, acknowledgement point and failure classes of one admitted filesystem and backend, with restore, checkpoint, GC and erasure semantics (§13) |
| InferencePolicyArtifact | the recorded protocol of a model-in-the-loop agent: requested model, observed service fingerprint, prompts, context, memory, tools, sampling and budget (§32–§33, FP-6) |
| SyntheticMultiFirmResearch | the fictional multi-firm research lane with adapting rivals, no real identities and no route to tenant or commercial decisions (§32, ADJ-E1-45) |
| ServiceObjective | a registered latency, freshness, throughput, storage or restore-time objective derived from a decision deadline (§34) |
| ReclaimableInventoryView, ConditionalPromise, LotReleaseCertificate | stock that can be reclaimed on time (as distinct from physical balance); a capacity-backed promise on future production; and the dated release of an existing lot (§§16–18, D.4) |
| MixtureLaw, NumericalConservationAccount | the declared blend law and support of a property key; and a solver's signed residual account per component, path and episode, closed before custody promotion (§§16–18, D.1) |
