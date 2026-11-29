# Open cross-part seams

Integrators: before writing your I-report, apply every `open` row for your part, then mark it `done (I<R>_<pane>)`
or `rejected: <reason>` in this file. Line numbers were correct when the row was written; search by the quoted text
if the text has moved. Run `python3 -I planning/tools/audit_surface.py` after editing; it must report no finding located
in your parts (exit 0 overall once every part is clean).

Remedy-hint rule for the SA rows (surface audit): a `Remedy`/next-command cell must be a complete, executable argv template
for its home verb, with every required selector as a placeholder (for example
`fquarry maintenance inspect --asset <id> --as-of <time>`). If the home intends a default, the home must state the
default and its authority instead.

## P2

| Seam | Source | Status |
|---|---|---|
| SA-05 `claim explain --show-flip`: P2.md:150 and :154 use the flag, which P5 §34.7 does not list (fix in P5, see below) | R2_cod_1 surface-05 | done (I3_agy_2, fixed in P5) |

## P3A

| Seam | Source | Status |
|---|---|---|
| GATE-PLANT-02 M1 (P3A.md:732 "`narrow: KILL-PLANT-PROMOTE`"): §45.3 now says `date moves (withhold the failed T0 trace or coverage/compute claim)`; KILL-PLANT-PROMOTE stays containment, triggered by GATE-PLANT-03 (R3_cod_4-01). `audit_fallbacks.py` NARROWS | R3_cod_4-01 | done (IE1_cod_3) |
| `QualificationReceipt` / `QualificationReceiptRef` defined in §18.4 for P3B §20.4 and P4 §30.4 consumers | I2_agy_2_P3B | done (struct present) |
| §17.4–17.5: `MaterialParcel`/custody projection exposes ordered intra-window unload/reclaim and held-lot occupancy for P3B §22.4 bin caps | I2_agy_2_P3B | done (I3_agy_1) |

## P3B

| Seam | Source | Status |
|---|---|---|
| §20.4 fulfilment/ticket handoff propagates the §33 `EffectTransitionKey` (effect, custody phase, ticket event/revision) on emitted custody movements (P3A §17.4 `CustodyTransferEvent::transition_key`) | I3_agy_1_P3A-P6B | done (I3_cod_2) |
| SA-12 `logistics lane` remedy (P3B.md:1219) lacks `--as-of <time>` | surface-12 | done (I3_cod_2) |
| SA-13 `maintenance inspect` remedies (P3B.md:194–195) lack `--as-of <time>` | surface-13 | done (I3_cod_2) |
| SA-14 `market compare-actions --explain` remedy (P3B.md:885) lacks `--baseline`, `--candidate`, `--as-of` | surface-14 | done (I3_cod_2) |
| SA-15 `market cost-floor` remedy (P3B.md:883) lacks `--window <window>` | surface-15 | done (I3_cod_2) |
| SA-22 FQUARRY-REF-310 (P3B.md:514) "Unsettled effect outcome" drifts from P5's `CommitStatusUnavailable` (commit status unknown); an independently known unsettled transaction stays in its settlement state | surface-22 | done (I3_cod_2) |
| Scoped geography: P3B.md:387 and :1073 need scope-matched FMT-GEO-1 evidence before a lane becomes a firm assessment | I2_cod_4_P2 | done (I3_cod_2) |

## P3C

| Seam | Source | Status |
|---|---|---|
| §24.8 GATE-AUTH-05 M2 (P3C.md:409–410 "A write or visibility breach moves the M2 exit date. Other stage failures admit only…"): match §45.3 — date moves on isolation or any mandatory fixture failure (coverage, correction, isolation controls); `narrow:` fixtures/Replay only after a connector-only shortfall | R3_cod_4-03 | done (I3_agy_1) |
| §27.8 GATE-SURF-02 DecisionCard ("A scope escape moves the date. For other service failures…"): match §45.3 — date moves on envelope, effect or scope failure; `narrow:` independently verified descriptive views only on a decision-evidence shortfall | R3_cod_4-03 | done (I3_agy_1) |
| §27.8 GATE-AUTH-06 M4: name the date-moving failures (authority, integrity or reconciliation breach: non-unique effects, open dispositions, unexplained USD) and confine `narrow:` desk tier to a company-only coverage shortfall; desk scope needs its own exact-scope receipt, and the FA book path its separate receipts | R3_cod_4-03 | done (I3_agy_1) |
| §25.4 `EconomicEvent` and `PostSlot` key derivation carry or compose `EffectTransitionKey`, so distinct authorized partial deliveries under one release do not collide in the book-writer fence | I3_agy_1_P3A-P6B | done (I3_agy_1) |
| SA-09 `acct close --explain` remedies (P3C.md:617, :619) lack `--as-of <cut>`; for a stale preparation cut, resolve the new cut first | surface-09 | done (I2_cod_2) |
| SA-11 `desk brief` remedy (P3C.md:1127) lacks `--as-of <cut>` | surface-11 | done (I2_cod_2) |
| Exact envelope codec: obligation, field, accounting, capital and card projections (P3C.md:187, :367, :636, :900, :1148) use the P2 §§9, 12 exact decimal-string codec for exact components | I2_cod_4_P2 | done (I2_cod_2) |
| §23: add 30 CFR 56.14105 (repair lockout; narrowly scoped motion-required adjustment/testing) to the Surface MNM pack and `ObligationCase` return-to-service predicates used by P3B §19.4 | I2_agy_2_P3B | done (I2_cod_2) |
| §25.4 exposure lineage commitment → shipped-unbilled → open receivable → discharge matches P3B §21.4, with no double count or early credit release | I2_agy_2_P3B | done (I2_cod_2) |
| §25 M2 Sim fold (`NotBookedInFA`) consumes P3B §22.5/22.8's FA-2 internal-transfer roster ($840 COGS, $560 stock, $200 carrier cash) at WP-21 under KAT-AGG-11, without waiting for M4 GATE-FA-01 | I2_agy_2_P3B | done (I2_cod_2) |

## P4

| Seam | Source | Status |
|---|---|---|
| §28.8 GATE-TWIN-02 M1 row (P4.md:184): add the §45.3 fallback — date moves on time leak, confidentiality (reconstructable suppression) or mass-integrity (duplicate mass) failure; `narrow:` proved `NativeRegistryView` after an identity/recall shortfall | R3_cod_4-03 | done (IE1_agy_1) |
| §31.8 GATE-TWIN-07 (P4.md:1001 "A sealer leak moves the date. Other failures may narrow…"): match §45.3 — date moves on custody or proof-integrity failure; `narrow:` proved analog only on a generator-coverage shortfall | R3_cod_4-03 | done (IE1_agy_1) |
| P4.md:398 (§29.7) `corpus audit --manifest <path> --require-noncircular … retains its §38.7 owner` reads as a second home; phrase it as a reuse of P6B §38.7's verb | I3_agy_1_P3A-P6B | done (IE1_agy_1) |
| SA-06/17 `twin balance` uses (P4.md:667–668) use the undeclared `--legal-only` and omit `--quarter`, `--support`, `--scenario` | surface-06, -17 | done (I2_cod_3) |
| SA-07/19 `twin coverage` use (P4.md:666) uses undeclared `--show-unverified`; omits `--product`, `--use`, `--as-of`, `--known-at` | surface-07, -19 | done (I2_cod_3) |
| SA-08/21 `twin rollup` use (P4.md:375) uses undeclared `--native-basis`, `--show-exclusions`; omits `--support`, `--vintage`, `--known-at` | surface-08, -21 | done (I2_cod_3) |
| SA-10 `corpus audit --require-noncircular` (P4.md:376, :389) lacks `--manifest <p>` (home P6B.md:456) | surface-10 | done (I2_cod_3) |
| SA-18 `twin bound` uses (P4.md:908–909): give the information-cut and proof-gap reads their own documented argv; full selectors for bound computation | surface-18 | done (I2_cod_3) |
| SA-20 `twin resolve` use (P4.md:153) lacks `--as-of`, `--known-at` | surface-20 | done (I2_cod_3) |
| Counted populations: P4.md:353 and :1017 say disjoint counted populations or an explicit reconciled allocation | I2_cod_4_P2 | done (I2_cod_3) |
| Scoped geography: P4.md:530 needs scope-matched evidence before a firm assessment | I2_cod_4_P2 | done (I2_cod_3) |
| Paired replay: P4.md:804 uses stable scenario opportunities and the pinned draw-slot mapping (`KernelCtl`, P2 §13.4) | I2_cod_4_P2 | done (I2_cod_3) |
| §30.4 `LaneAssessment` carries dated per-leg traversal and handoff witnesses (straddling-window restrictions) matching P3B §20.4 | I2_agy_2_P3B | done (I2_cod_3) |
| §30.5 `INV-TWIN-7` respects ordered intra-window bin peak-occupancy caps | I2_agy_2_P3B | done (I2_cod_3) |
| §30.4 `BalanceReceipt` binds an `AllocationObjectiveRef` / full service-and-candidate scope (P3B §22.4 `AllocationReceipt::objective_scope`), so a subset-graph bound never certifies whole-metro optimality | I2_agy_2_P3B | done (I2_cod_3) |

## P5

| Seam | Source | Status |
|---|---|---|
| §33.9 GATE-AUTH-04 M0 row (P5.md:941 `narrow: local replay/history`): §45.3 says `date moves (qualified local replay/history may continue)`; keep replay/history as containment only (R3_cod_4-02, I3_cod_2_P2). `audit_fallbacks.py` NARROWS | R3_cod_4-02 | done (IE1_cod_1) |
| SA-04 `forecast lanes` projection (P5.md:320) adds the optional `--show-power` form from P2 §11.6, under the same visibility check | surface-04 | done (I3_agy_2) |
| SA-05 §34.7 `claim explain` row lists the optional `--show-flip` flag; argv parity includes P2 §8.6's remedy | surface-05 | done (I3_agy_2) |
| SA-11 FQUARRY-REF-303 remedy (P5.md:858) uses `fquarry desk brief --as-of <cut>` | surface-11 | done (I3_agy_2) |
| Exact envelope codec: P5.md:1036, :1074, :1164 generate schemas and fixtures for exact integers across CLI, MCP and admitted projections | I2_cod_4_P2 | done (I3_agy_2) |
| Forecast intake: P5.md:101, :321 consume the commitment-bearing record and the design's asserted `--baseline`; the Day-1 handoff (P5.md:632) carries original capture, commitment and independent witness | I2_cod_4_P2 | done (I3_agy_2) |
| Paired replay: P5.md:211 stable scenario opportunities and pinned draw-slot mapping | I2_cod_4_P2 | done (I3_agy_2) |
| §33.9 records GATE-AUTH-05 stage 3 (M2–M3 tenant capability, WP-26/BD-046) and the mixed M2 exit rule; §34.8 adds the WP-24 GATE-SURF-02 DecisionCard exit beside the WP-22 MCP exit | I2_cod_2_P3C | done (I3_agy_2) |

## P6A

| Seam | Source | Status |
|---|---|---|
| SA-01 FQUARRY-REF-531/533 remedies (P6A.md:151, :347) and P6A.md:157 use `fquarry robot-docs tour` (P5 §34.7) | surface-01 | done (I2_cod_3) |
| SA-02 §37.6 `aggdb compile-pack` (P6A.md:532) labelled as the bridge workflow, pointing to P3A §18.7's full argv | surface-02 | done (I2_cod_3) |
| SA-03 §37.6 `aggdb query` (P6A.md:531) labelled as one of two forms, pointing to P3A §18.7 | surface-03 | done (I2_cod_3) |
| SA-09 FQUARRY-REF-502 remedy (P6A.md:752) passes `--as-of <cut>` | surface-09 | done (I2_cod_3) |
| SA-16 FQUARRY-REF-210 remedy (P6A.md:525) passes `--ship-at <time> --cut <digest>` | surface-16 | done (I2_cod_3) |
| Exact envelope codec: P6A.md:127, :129, :647, :772 consume the same codec on the external envelope | I2_cod_4_P2 | done (I2_cod_3) |
| Scoped geography: P6A.md:84, :126 need producer and readback evidence for scoped FMT-GEO-1 certificates | I2_cod_4_P2 | done (I2_cod_3) |
| Paired replay: P6A.md:38, :120, :471 stable scenario opportunities and pinned draw-slot mapping | I2_cod_4_P2 | done (I2_cod_3) |
| §39.7 prior-gate language keeps separately qualifying pin, spike, tenant-close and release receipts for M4 book status; an M0/M1 narrowed workpaper receipt proves only its own scope | I2_cod_2_P3C | done (I2_cod_3) |

## P6B

| Seam | Source | Status |
|---|---|---|
| §38.9 GATE-DATA-02 M0 (P6B.md:550 `narrow: hold affected lanes…`): §45.3 says `date moves on failed audit; hold unavailable lanes whose attempts were verified` (holding is containment) | R3_cod_4-02 | done (IE1_agy_2; audit_fallbacks 0/93) |
| §38.9 GATE-LIC-01 M0 (P6B.md:552 `narrow: KILL-PROG-LIC`): §45.3 says `date moves (require a valid disposition and all mutations for permitted workflows; refuse unresolved hosting)`; LIC-01 failure is a §45.1 safety failure | R3_cod_4-02/03 | done (IE1_agy_2; audit_fallbacks 0/93) |
| §38.9 GATE-FCST-01 M0 (P6B.md:554 `narrow: §11 disposition`): §45.3 says `date moves (require the original tape, passing controls and a verified disposition per due row)`; the disposition is part of the pass rule (P2 §11.7) | R3_cod_4-02, I3_cod_2_P2 | done (IE1_agy_2; audit_fallbacks 0/93) |
| GATE-GEO-04 stage now split (P8 §45.3, R3_cod_4-05): P6B.md:553 and :592 say `M0–M1 capability, WP-08 / BD-052`; use M0 artifact (WP-08/BD-052) and M1 routing-consumer readback (WP-15/BD-053), as P2 §10.7 already does | R3_cod_4-05 | done (IE1_agy_2; audit_fallbacks 0/93) |
| Exact envelope codec: data projection at P6B.md:442 | I2_cod_4_P2 | done (I3_agy_1) |
| Scoped geography: P6B.md:14, :323, :582 producer and readback evidence for scoped FMT-GEO-1 certificates | I2_cod_4_P2 | done (I3_agy_1) |
| Forecast intake: data-lane stage and controls (P6B.md:546, :578) carry original capture, commitment and independent witness | I2_cod_4_P2 | done (I3_agy_1) |

## E1 seams (external deep review integration)

Forwarded by the IE1 integrators. Apply the rows for your part in the next round; quote-search if text moved.

### P2

| Seam | Source | Status |
|---|---|---|
| §8.4: list the shared traversal types `DatedLegTraversal`, `DatedHandoffWitness` (`service: ReceiptRef`) and `DatedTraversalWitness` (`cut: EvidenceCutId`) in `fquarry-core::contract`, as P4 §30.4 places them | IE1_agy_1_P4 | done (I5_lead) |
| §12–13: "Scoped heads expose opaque identifiers where an underlying digest could disclose sealed or restricted state"; serve `ReadCutEvidence` at every boundary and hold objects under the §13.4 `PublicHidingCommitment` | IE1_cod_1_P5 | done (I5_lead) |
| §§9, 12: INV-P9/G-P9 use exact integer dry and water quanta at custody; approximate physics binds a signed component/path/episode `NumericalConservationAccount` and earns no stock or cash (ADJ-E1-10) | IE1_cod_3_P3A | done (I5_lead) |
| §8.4: should `BoundReceipt` carry `loss_budget_status`? Lead ruling: no; P4's `TwinBoundProjection` carries it and the core receipt stays domain-neutral | IE1_agy_1_P4 | rejected: lead keeps it in `TwinBoundProjection` (P4 §31.4) |

### P3A

| Seam | Source | Status |
|---|---|---|
| §18.8: mirror the exact TxDOT frame: "Join the full June 30, 2026 concrete CRSQC to BRSQC Tables 1–9 (hot-mix and surface treatment) on producer/material. The 65 matched keys differ on 57 RSLA, 50 RSMD and 54 RSAI values, with 64 keys differing on at least one" | IE1_agy_2_P6A | done (I5_lead) |
| §§16–18, D.4: P3B §20.4 owns `ConditionalPromise`; a manufactured promise carries `ProductionCapabilityCertificateRef`, `FeasibleScheduleRef` and the encumbered slot, and converts only with the dated `LotReleaseCertificate` under the same key; use the same KA-AGG-18/19 cuts | IE1_cod_2_P3B | done (I5_lead) |
| §18.8: KA-AGG-28 covers a 10-dry-st return and separate replacement, a $50 credit leaving $250 of the original $300, and continuation exposure for 60 dry st installed; a qualified exculpatory test revises the incident without rewriting observed events | IE1_cod_2_P3B | done (I5_lead) |
| §14: `ReserveBridgeSnapshot` exposes the same `FeasibleScheduleRef` that P3C §26.4 uses for layers 5–7; §16 exposes `PlantTopologyOptionRef`; §17 emits `ResidualAttributionRef` for P3C §25.4 (KAT-AGG-18) | IE1_agy_1_P3C | done (I5_lead) |
| §§16–17: reference P2 §11's selection, economic-stratum, loss-tail and width support when plant and Tally coverage is used for promotion; reuse P2 §8's coverage distinction for jointly uncertain state | IE1_cod_4_P2 | done (I5_lead) |

### P3B

| Seam | Source | Status |
|---|---|---|
| §§19–22: replay the emitted initial configuration, transitions, resource calendars and transient dispositions; dispatch and terminals consume the dated reclaim view; one effect key through conditional capacity and lot release | IE1_cod_3_P3A | done (I5_lead) |
| §§21–22: credits, replacements, claim, insurance and reverse custody attach to the scoped incident/remedy history; installed material keeps a contingent obligation | IE1_cod_3_P3A | done (I5_lead) |
| §20.4 `RoadRouteAssessment`: consume `DatedLegTraversal`, `DatedHandoffWitness` and `DatedTraversalWitness` from `fquarry-core::contract` (P4 §30.4) | IE1_agy_1_P4 | done (I5_lead) |
| §§20, 24 (with P3C): one shared `EvaluationDesign`; the §20 and §24 sketches give the enum different payload shapes. Link each variant's proof; keep the 13/49-day figures as sensitivities | IE1_cod_1_P5 | done (I5_lead: shared `EvaluationEvidence` in P3C §24.4; P3B §20 and the P5 Receipt link it) |
| §21: match remittances to the same claim and consume limits jointly across `DebtorRiskGroupId`; expose `ReceivableClaimRef` and `ProcurementCommitmentRef` to P3C §§25–26 | IE1_cod_1_P5, IE1_agy_1_P3C | done (I5_lead) |
| §21.5: align INV-WALL-1 and FQUARRY-REF-701 with NONGOAL-3, P3C §26.4 `DealCleanRoom` (OPEN-CAP-4, FQUARRY-REF-462) and own-transaction classification; tenant, commercial and training sinks deny research receipts (GATE-GYM-09) | IE1_agy_1_P3C, IE1_cod_1_P5 | done (I5_lead) |

### P3C

| Seam | Source | Status |
|---|---|---|
| §§24–26: use the shared `EvaluationDesign` and `EstimandAdmission` for P3B §20.8 and §21; treasury consumes `ReceivableClaim` and `ProcurementCommitment`; carry recovery net of collection cost, remittance and allowance separately; deposits never provide accepted stock | IE1_cod_2_P3B | done (I5_lead) |
| §26, F.3: `DealCleanRoom` conjunctive predicate; reviewed outputs only to the named audience; withdrawal, effective control date and own-transaction controls against P3B §21.5 | IE1_cod_2_P3B | done (I5_lead) |
| §§23, 25–26: bind withdrawal and discharge permissions to dated instruments and meter locations; keep survey estimation, attribution, valuation, recognition and posting separate; §26 uses the same `FeasibleScheduleRef` for layers 5–7 | IE1_cod_3_P3A | done (I5_lead) |
| GATE-CAP-03: consume P3A's topology/sequence receipt incl. commissioning outage, resource use, procurement and coproducts on the shared scenario and cash ledger | IE1_cod_3_P3A | done (I5_lead) |
| §25 costing: keep the $124.6M production-stripping flow and the period-end excess/obsolete allowance apart from unit-cost or marginal-disposal calibration; a royalty-bearing rate needs a matched flow share ($0.567/s) | IE1_cod_3_P3A | done (I5_lead) |
| §§24, 27: project P2 §13 `ReadCutEvidence` on every query; reuse it for `QueryReadStamp` and the `ServiceObjective` receipt; distinguish observation age from processing lag; reconcile reconnect gaps with original ticket identities | IE1_cod_4_P2, IE1_cod_1_P5 | done (I5_lead) |
| §27.4: BL-A4 and any robust candidate consume the same `AmbiguitySemantics`; one `RegimePathSpec` per coupled history across annual closes | IE1_cod_1_P5 | done (I5_lead) |

### P4

| Seam | Source | Status |
|---|---|---|
| §29.5, §29.8 (P4.md:414, :490): KA-AGG-33 is defined in §38.9, not §38.8 | IE1_agy_2_P6B | done (I5_lead) |
| §31.3: expose `RegimePathSpecRef` for P3C §26.4, §27.4 and §27.8; use §13.4 commitments if a `holdout_commitment` leaves private custody | IE1_agy_1_P3C, IE1_cod_1_P5 | done (I5_lead) |
| §30: firm final-dray service uses P3B §20.4 `TourCertificate` | IE1_cod_2_P3B | done (I5_lead) |
| §§29.8, 31.4–31.8: construct the §8.4 `BoundReceipt` with both proof receipts and all five status fields; require L > m for material superiority; register selection support for transfer and promotion | IE1_cod_4_P2 | done (I5_lead) |

### P5

| Seam | Source | Status |
|---|---|---|
| §§32, 34.4: bind local-worker GATE-GYM-08 dispatch to P6A §35.4 `LocalModelWorkerSpec` and cite FQUARRY-REF-535 (exit 7, `fquarry doctor --json`) | IE1_agy_2_P6A | done (I5_lead) |
| §32.5: KA-AGG-28 credit, replacement and installed-continuation exposure in the continuation marks | IE1_cod_2_P3B | done (I5_lead) |
| §32: `EvaluationDesign::SimulatorPairedContrast` payload matches the shared P3C shape | IE1_cod_1_P5 (self), IE1_cod_2_P3B | done (I5_lead: shared `EvaluationEvidence` in P3C §24.4; P3B §20 and the P5 Receipt link it) |
| GATE-GYM-07: the season consumes P3A's opening reclaim, production sequence, shared storm, promise, survey, incident and capital witnesses with positive paths | IE1_cod_3_P3A | done (I5_lead) |
| §32.4: sealer-owned `WorldCommitment` for public hidden truth, holdout assignments and sensitive transcripts; §13 CAS projection guard on public links and diagnostics; PX-AGG-24 controls feed GATE-SEAL-02 | IE1_cod_4_P2 | done (I5_lead) |

### P6A

| Seam | Source | Status |
|---|---|---|
| §35.7 (P6A.md:222–223): GATE-SUB-STABLE-01 and GATE-STACK-USE-01 live admission is WP-04 / BD-066 (P8 §45.3); BD-001 (WP-01) publishes the candidate graph and build only | R5_cod_4 (-05) | done (I5_lead) |
| §§35–37: a supervised local worker uses the same bounded broker protocol with network disabled (GATE-GYM-08) | IE1_cod_1_P5 | done (IE1_agy_2: `LocalModelWorkerSpec`, FQUARRY-REF-535) |
| §§36–37: shared material-state, capability and lot-release references live in the contract/exchange layer; the FrankenSim decreasing-order example is an ordering check (KA-AGG-14) | IE1_cod_3_P3A | done (I5_lead) |
| §§35.7, 36, 39: reuse P2 §13 durability and bounded-reader contracts at the runtime and exchange seams; INT-NUM-001 optional 1/4/16 parallel admission against the serial reference; exact decimal strings and signed bytes on admitted schemas | IE1_cod_4_P2 | done (I5_lead) |
| §39.7: keep sampled FA posting parity (GATE-FA-01) separate from GATE-ACCT-03 (`AccountingPolicyOracle`, KAT-AGG-17) | IE1_agy_1_P3C | done (IE1_agy_2) |

### P6B

| Seam | Source | Status |
|---|---|---|
| §38.1 (P6B.md:29): the annual yard break-even fixture is KA-AGG-38 (P3B §22.8); KA-AGG-15 now names P3A's mixture-law fixture | IE1_cod_2_P3B, IE1_cod_3_P3A | done (I5_lead) |
| §38.4: `MeasurementLineage` uses `LineageRole` (exact arithmetic dependency, estimator input, shared measurement error, shared sampling or reporting unit, common physical driver, metadata only) and the witnessed Y = X + Z scoring (KA-AGG-33) | IE1_agy_1_P4 | done (IE1_agy_2) |
| §38.4, §38.7, F.3: `ConfidentialityPredicateSet` covers `TwinCalibration` restricted derivatives (FQUARRY-REF-460) and `DealCleanRoom` (FQUARRY-REF-462); propagate through cancelled inputs and grant-bound derivatives; tombstone metadata for authorized payload retirement | IE1_agy_1_P3C, IE1_cod_4_P2 | done (IE1_agy_2) |

### Lead parts

| Seam | Source | Status |
|---|---|---|
| P7 §40.7, D.8, registries: `ClaimFamilyId` is the sole lifetime spend key; pooled and uniform null scope stated separately | IE1_cod_1_P5, IE1_cod_4_P2 | done (IE1_lead) |
| PH H.1: `registries/service_objectives.toml` inventoried; the assembler's registry check enforces H.1 | IE1_cod_1_P5 | done (IE1_lead) |
| P01, PG, spine: `UuTerm` → `UncertaintySpecRef`. P01's L15 cell is franken_mining history and keeps `UuTerm`; its rule now names `UncertaintySpecRef` | IE1_cod_4_P2 | done (IE1_lead) |
| PD D.6 KA-AGG-26/27, D.8 KA-AGG-31/32; PG glossary for the E1 contracts (incl. `CapitalPortfolioGraph`, `SelectionCalibrationSupport`, `TwinBoundProjection`) | IE1_agy_1_P3C, IE1_agy_1_P4 | done (IE1_lead) |
| PD D.3/D.4/D.1: upper-triangular breakage, realizability, reclaim, conditional promise and the numerical-conservation account | IE1_cod_3_P3A | done (IE1_lead) |
| P7 RISK-08: an observed model fingerprint change is a new policy version in the same `ClaimFamilyId` with family spend and rider | IE1_cod_1_P5 | done (IE1_lead) |
| P8 §45.3: every requested E1 row; GATE-PLANT-01 M2/M3 wet rows moved to GATE-WASH-02; GATE-SEAL-02 on WP-16 | all IE1 reports | done (IE1_lead) |
