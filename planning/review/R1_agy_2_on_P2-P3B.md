# R1 review of P2 and P3B — agy_2

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-agy_2-01 | P2:§8.4, §9.4, §12.4, §13.4 | seam | structural | Unify core types across P2→P3A–P6A (`Claim<T>`, `EvidenceCut`, split `MassState`/`MoistureFractionBasis`, `Qty`/`MassBasisPair`/`MoistureBasisBridge`, exact `ExactRatio`, `KernelCtl`, and `fquarry-wire` DTO layering). |
| R1-agy_2-02 | P2:§8.6, §11.6, §13.6 | ergonomics | major | Reconcile cross-part CLI verb and exit-6 conflict seams (`claim explain` vs `claim why`, `forecast due` for `REF-308`, and `REF-203`/`231`/`302` dispatch boundaries). |
| R1-agy_2-03 | P2:§10.4, §10.7 | implementability | major | Complete `FMT-GEO-1` (`CompiledGeoArtifact` CRS/datum/geoid/validity fields and `CertificateState` variants) and align `GATE-GEO-04` across M0 oracle (`WP-08`) and M1 routing (`WP-15`). |
| R1-agy_2-04 | P2:§11.4, §11.7 | correctness | major | Publish `GATE-FCST-02`'s exact operating characteristic (a nominal 5% monitor fails 98.0% on look 1 unless tuned to `≤3.0%` or given a non-inferiority margin) and complete `ForecastRegistration`. |
| R1-agy_2-05 | P2:§8.7, §13.4, §13.7 | correctness | structural | Add `EffectPhase`, framing, disposition and checksum fields to `JournalFrame`, and decouple M0 standalone ledger/claim gates from M1 cross-crate traces to eliminate a circular M0 exit blocker. |
| R1-agy_2-06 | P2:§8.4, §9.4, §10.4, §11.4, §11.7 | over-reach | minor | Replace stale `(P02/P03, unaudited)` labels and process-history prose with verified MOR claim IDs (`C001`, `C079`, `C086`, `C089–C090`, `C111`, `C117`, `C119–C120`, `C124`). |
| R1-agy_2-07 | P3B:§19.3–§19.8 | value | structural | Model peak electrical kW demand/ratchet intervals and CSS-wear/screen-changeover downtime, split safety (`REF-305`, exit 7) and resource (`REF-304`, exit 6) holds out of `REF-431`, and wire `fquarry-plant::maint` / `GATE-MAINT-01` into M1. |
| R1-agy_2-08 | P3B:§20.3–§20.8 | correctness | structural | Enforce weight-vs-volume cube-out physics, unambiguous adjacent axle spacings/lift axles/tire-width/GVWR/frost postings, scale-house `TrimBack`/`Reweigh` loops, and FOB-vs-arranged-vs-affiliate cohort stratification in `INV-DISP-3`/`GATE-DISP-02`. |
| R1-agy_2-09 | P3B:§21.5–§21.7 | correctness | structural | Remove `--strip-competitor-private` field-scrubbing from `FQUARRY-REF-701` (contradicting `INV-WALL-1` and `ADJ-P-8`) and enforce wholesale provenance-tainted rejection/tombstoning. |
| R1-agy_2-10 | P3B:§21.2–§21.4, §21.8 | value | major | Supply the missing `$18` vs `$20` FOB corridor inputs so §21.4 reproduces, add multi-year quote price-lock/escalation/credit fields to `QuoteVersion`, and cite audited MOR IDs (`C129–C134`, `C163`). |
| R1-agy_2-11 | P3B:§22.3–§22.5 | value | major | Add unit-train equipment ownership, free-time/constructive-placement demurrage and empty-turn clocks to `BatchRevision`, plus transload handling degradation (fines generation) linked to §18 yard re-qualification. |
| R1-agy_2-12 | P3B:§20.8, §21.8, §22.8 | seam | structural | Decouple M0 static `KA-AGG`/tiny-oracle fixtures (`WP-10`) from M1 (`GATE-DISP-01`) and M2 (`GATE-MKT-02`, `GATE-LOGI-01/02`) operational gates to fix §45.3's circular M0 blockers. |

## Changes

### R1-agy_2-01 — Unify core contracts across P2 and downstream parts (`Claim<T>`, `EvidenceCut`, units/money bases, `KernelCtl`, `fquarry-wire` DTO layering)

Cross-part inspection of `P2.md` against `P3A.md`, `P3B.md`, `P3C.md`, `P4.md`, `P5.md`, `P6A.md`, `P6B.md`, `PLAN_SPINE.md §S9`, and `WP-02` (`BD-003`–`BD-006`) exposes five structural type gaps that prevent a fresh agent from compiling downstream crates against `fquarry-wire` and `fquarry-core`:

1. **`ClaimRecord` vs `Claim<T>`.** `P2 §8.4` defines only the non-generic persisted `ClaimRecord` (used 17 times in `P3A`), while `P3B` (14 sites) and `P4` (§30.4) use typed generic `Claim<T>` (`Claim<Hours>`, `Claim<DryShortTons>`, `Claim<Pounds>`, `Claim<QtyRange>`, `Claim<DeliveredCostRange>`). Defining `struct Claim<T>` as the typed in-memory projection over a verified `ClaimRecord` (carrying `id: ClaimId`, `value: T`, `state: KnowledgeState`, `evidence: ComputedEvidence`, `support: SupportRef`, `cut: EvidenceCutId`) lets both `P3A` storage records and `P3B`/`P4` kernel signatures share one compile-checked contract.
2. **`EvidenceCut` undefined and `BitemporalCut` aliased.** `P2` references `EvidenceCutId` (5 times), `EvidenceCutRef` (§12.4), and `fquarry time cut` (§9.6), while `P3B`/`P4` write `EvidenceCut` and `BitemporalCut`, yet `struct EvidenceCut` is never defined anywhere in `P2`. Defining `EvidenceCut` (binding `valid_at`, `known_at`, `recorded_head`, `calendar`, `world`, `source_cut`, `completeness`) and stating that `TemporalStamp` is the sole persisted bitemporal interval type eliminates the drift.
3. **`MoistureBasis` conflates two physical axes, and `Qty` / `MassBasisPair` / `MoistureBasisBridge` / `ExactRatio` layout are missing.** `enum MoistureBasis { AsWeighed, Dry, WetBasisFraction, DryBasisFraction }` puts mass measurement state (`AsWeighed`, `Dry`) and moisture-fraction convention (`WetBasisFraction`, `DryBasisFraction`) in the same enum, making nonsensical pairs (like tonnage tagged `WetBasisFraction`) syntactically valid and omitting `Ssd` (saturated surface-dry, needed by §18 `G_sb,SSD`, `ADJ-X5-6`). Splitting it into `MassState { AsWeighedWet, OvenDry, Ssd }` and `MoistureFractionBasis { WetBasis, DryBasis }` fixes the type law. Defining `Qty`, `MassBasisPair` (`ADJ-X5-3/7`), `MoistureBasisBridge` (`ADJ-X7-9`), and checked canonical `ExactRatio { num: i128, den: u128 }` (`den > 0`, `gcd(|num|, den) == 1`) makes `BD-004`/`BD-005` (`KAT-04` exact rational chain) directly implementable.
4. **`KernelCtl` is never defined anywhere in the plan.** `INV-P5`, `PLAN_SPINE §S9` (`fquarry-core::kernelctl`), `P2 §13.3`, `P4 §31.4`, `P5 §32.4`, and `P6A §35.4` all require pure kernels to take `KernelCtl`, yet no section sketches its fields. Defining `KernelCtl` in `P2 §13.4` (owned by `fquarry-core::kernelctl`, carrying `determinism`, `clock_time`, `rng_namespace`, `budget`, `tie_break`, `max_threads` forced to `1` for `Exact`/`BitwisePortable`) unblocks `WP-02` and `WP-14`–`WP-16`.
5. **`fquarry-wire` vs `fquarry-core` layering and missing `FMT-ENV-1` fields.** `P2 §12.4` sketches `Envelope<T>` without stating that `Envelope<T>`, `RefusalView`, `NextAction`, and `NoClaimFlags` live in leaf crate `fquarry-wire` (`std + serde` only, shared by all four closures per `PLAN_SPINE §S9`, carrying wire DTOs so `fquarry-wire` never depends on `fquarry-core`). It also omits `why: String` on `RefusalView` (required by Appendix I §I.1 and `P5 §34.4`) and envelope-level `notices` / `licence_ceiling` / `synthetic` provenance flags (required by `P5 §34.4` and `P6B §38` `FMT-NOTICE-1`).

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -69,6 +69,10 @@
     lane: ClaimLane, determinism: DeterminismClass, forecast: Option<ForecastId>,
     lineage: ProvenanceRef, access: AccessClass, supersedes: Option<ClaimId>,
 }
+struct Claim<T> { // typed in-memory kernel view projected from a verified ClaimRecord
+    id: ClaimId, value: T, state: KnowledgeState, evidence: ComputedEvidence,
+    support: SupportRef, cut: EvidenceCutId,
+}
 struct DecisionClaim { claim: ClaimId, uu: UuTerm, evidence_cut: EvidenceCutId }
 ```
 
@@ -196,22 +200,34 @@
 
 ### 9.4 Types and interfaces
 
-**DESIGN.** `QuantityRecord`, `ConversionCard`, `MoneyBasis`, `TemporalStamp` and `SiteCalendar` are persisted
-contracts. Units are dimensional and registry-versioned. `TonDenominator` includes extracted, raw feed,
-saleable produced, shipped external, shipped internal and consumed. `RateBasis` names elapsed, staffed or
-running time. Every price carries currency and ton denominator, freight responsibility and adjustment,
-reported/organic perimeter, mix convention, rebates, and applicable tax and period basis.
+**DESIGN.** `Qty`, `MassBasisPair`, `MoistureBasisBridge`, `ConversionCard`, `MoneyBasis`, `TemporalStamp`,
+`EvidenceCut` and `SiteCalendar` are persisted contracts in `fquarry-core::{units,money,time}`. Units are
+dimensional and registry-versioned. `TonDenominator` includes extracted, raw feed, saleable produced, shipped
+external, shipped internal and consumed. `RateBasis` names elapsed, staffed or running time. Every price carries
+currency and ton denominator, freight responsibility and adjustment, reported/organic perimeter, mix convention,
+rebates, and applicable tax and period basis. Mass state and moisture-fraction convention are distinct types so
+a tonnage cannot carry a ratio convention. `ExactRatio` stores checked `i128` numerator and nonzero `u128`
+denominator reduced by `gcd` (`den > 0`), refusing overflow rather than truncating.
 
 ```rust
 enum TonUnit { Short, Metric }
-enum MoistureBasis { AsWeighed, Dry, WetBasisFraction, DryBasisFraction }
+enum MassState { AsWeighedWet, OvenDry, Ssd } // distinct from moisture-ratio basis (ADJ-X5-6)
+enum MoistureFractionBasis { WetBasis, DryBasis } // M_water/M_wet vs M_water/M_dry
+struct Qty { amount: ExactRatio, unit: UnitId, state: Option<MassState>, denominator: Option<TonDenominator> }
+struct MassBasisPair { wet: Qty, dry: Qty, moisture: ClaimId } // paired wet/dry mass (ADJ-X5-3/7)
+struct MoistureBasisBridge { from: MassState, to: MassState, fraction_basis: MoistureFractionBasis, card: CardId }
 enum AggClock { Event, Hour, Day, Week, Quarter, Year }
 struct AggTime { tick: LogicalTick, phase: EventPhase, sequence: EventSequence }
 struct TemporalStamp {
     valid: HalfOpenInterval, observed_at: ObservationTime,
     first_available: AvailabilityBound, recorded_at: JournalPosition,
 }
+struct EvidenceCut {
+    id: EvidenceCutId, world: WorldRef, valid_at: ObservationTime, known_at: AvailabilityBound,
+    recorded_head: JournalDigest, calendar: SiteCalendarId, source_cut: CasRef, complete: bool,
+}
 struct Money { unit: FaUnitRef, minor_units: i128 }
+struct ExactRatio { num: i128, den: u128 } // invariant: den > 0, gcd(|num|, den) == 1; checked ops only
 struct UnitRate { amount: ExactRatio, money_basis: MoneyBasisId, quantity: QtyBasisId }
 struct SieveSpec { aperture: Length, series: SieveSeriesId, method: MethodEditionId }
 ```
@@ -594,11 +610,13 @@
 
 ### 12.4 Types and interfaces
 
-**DESIGN.** **FMT-ENV-1** is `fquarry.envelope.v1`, a single versioned JSON object on stdout per request.
-In the optional local MCP closure use the same wire object through framed NDJSON. Keep diagnostics bounded
-and policy-filtered on stderr. The canonical fields follow the wire type. Success with partial evidence
-includes explicit reasons. A refusal carries a stable code and bounded context. Sinks and renderers consume
-typed messages, so client-supplied prose cannot masquerade as a system certification.
+**DESIGN.** **FMT-ENV-1** is `fquarry.envelope.v1`, owned by leaf crate `fquarry-wire` (`std + serde` only,
+shared across all four closures with zero dependency on `fquarry-core`; domain crates convert into its wire
+DTO views). Emit one versioned JSON object on stdout per request; in the optional local MCP closure use the
+same wire object through framed NDJSON. Keep diagnostics bounded and policy-filtered on stderr. Success with
+partial evidence includes explicit reasons. A refusal carries a stable code, one-line `why`, bounded context
+and permitted `next_actions`. Carry `notices`, `licence_ceiling` and `synthetic` on every projection (§34,
+§38). Sinks and renderers consume typed messages, so client-supplied prose cannot masquerade as certification.
 
 ```rust
 struct NoClaimFlags; // wire-owned custom codec, false-only
@@ -608,10 +626,11 @@
     data: Option<T>, claims: Vec<ClaimView>, effect: Option<AuthenticatedEffectView>,
     refusal: Option<RefusalView>, warnings: Vec<DegradeReason>,
     certificate: Option<CertificateSummary>, receipts: Vec<ReceiptView>,
+    notices: Vec<NoticeRef>, licence_ceiling: LicenceTierWire, synthetic: bool,
     next_actions: Vec<NextAction>, flags: NoClaimFlags,
 }
 struct RefusalView {
-    code: RefusalCode, kind: RefusalKind, evidence: Vec<VisibleRef>,
+    code: RefusalCode, kind: RefusalKind, why: String, evidence: Vec<VisibleRef>,
     scope: VisibleScope, reason: RefusalReason, retry: RetryClass,
     hint: Option<BoundedHint>, docs: RobotDocRef,
 }
@@ -744,6 +763,11 @@
 struct ReplayReceipt {
     input_cut: EvidenceCutId, build: BuildDigest, class: DeterminismClass,
     target: RuntimeTarget, disposition: ReplayDisposition, output: Option<CasRef>,
+}
+struct KernelCtl { // owned by fquarry-core::kernelctl; sole non-data input to pure kernels (INV-P5)
+    determinism: DeterminismClass, time: AggTime, calendar: SiteCalendarId,
+    rng_namespace: RngNamespaceId, budget: ComputeBudget, tie_break: TieBreakPolicy,
+    max_threads: u16, // forced to 1 for Exact and BitwisePortable
 }
 ```
 
```

### R1-agy_2-02 — Reconcile cross-part CLI verb, flag, and exit-6 conflict seams

Grepping every `fquarry` command across all parts exposes three agent-ergonomics seams that will fail `GATE-SURF-01` / `INV-SURF-11` ("Every documented fix parses, is typed and is reachable") if left unreconciled:

1. **`claim why --id` vs `claim explain --ref`.** `P2 §8.6` registers `fquarry claim why --id ID`, while `P5 §33.7` (L751), `P5 §34.7` (L1036), and `P3C §23.6` (L158) emit `fquarry claim explain --ref <id>` as the authoritative recovery verb for `FQUARRY-REF-309`. Standardizing on `fquarry claim explain --id ID` with `why` as a registered verb alias and `--ref` as a registered flag alias in `registries/verbs.toml` keeps every existing refusal hint across `P2`, `P3C`, and `P5` valid without breaking `GATE-SURF-01`.
2. **`FQUARRY-REF-308` recovery mismatch.** `P2 §11.6` (L512) directs `FQUARRY-REF-308` (`Intake unwitnessed or late`) to `fquarry forecast lanes`, whereas `P5 §32.7` (L270) and `P5 §33.7` (L750) direct it to `fquarry forecast due --lane <id>` (which `P2 §11.6` prose mentions only as bare `due` without flags). Aligning `P2 §11.6` to `fquarry forecast due --lane L` gives the agent the exact next intake cutoff.
3. **Ambiguous exit-6 conflict codes (`203` vs `231` vs `302`).** Three exit-6 codes describe staleness/conflicts: `FQUARRY-REF-203` (§8.6, conflicting observations or stale revision), `FQUARRY-REF-231` (§13.6, stale parent/head or missing authorized dependency), and `FQUARRY-REF-302` (§33.7, `StaleBasis`). Without an explicit dispatch boundary, an `--expect-head` mismatch on a Sim action could return `231` from `fquarry-ledger` instead of `302` expected by `P5 §33.7` and `GATE-SURF-02`. Stating the crisp boundary (`203` = evidential claim conflict/expiry at read/derivation; `231` = structural ledger/CAS parent or missing dependency outside Sim action admission; `302` = stale `--expect-head` or basis at §33 Sim action admission) prevents inconsistent refusal routing.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -132,16 +132,18 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-101 | 3 | Measurand operator, family, support or edition mismatch | `fquarry claim why --id ID` |
+| FQUARRY-REF-101 | 3 | Measurand operator, family, support or edition mismatch | `fquarry claim explain --id ID` |
 | FQUARRY-REF-201 | 3 | A verb demands a number where the support is unobservable | `fquarry claim absence --id ID` |
-| FQUARRY-REF-202 | 3 | UU term or qualifying reference class missing | `fquarry claim why --id ID --show-flip` |
+| FQUARRY-REF-202 | 3 | UU term or qualifying reference class missing | `fquarry claim explain --id ID --show-flip` |
 | FQUARRY-REF-203 | 6 | Conflicting observations or stale revision | `fquarry claim trace --id ID --known-at T` |
 
 `fquarry claim show --id ID --valid-at T --known-at K [--card]` exposes support, class, state, cutoff and a
-flip margin on the compact card. `why` identifies the limiting input or evidence gap and provides typed
-`next_actions`. `trace` follows authorized parents. `absence` returns effort and expiry. Sim can derive claims
-from admitted observations. Replay rematerializes recorded claims. Shadow serves scoped private evidence and
-drafts. Reality serves permissible public evidence and bounded analyses. All four use the §12 envelope.
+flip margin on the compact card. `claim explain --id ID [--show-flip]` (registered alias `claim why`; `--ref`
+registered flag alias for `--id` in `registries/verbs.toml` per §34) identifies the limiting input or evidence
+gap and provides typed `next_actions`. `trace` follows authorized parents. `absence` returns effort and expiry.
+Sim can derive claims from admitted observations. Replay rematerializes recorded claims. Shadow serves scoped
+private evidence and drafts. Reality serves permissible public evidence and bounded analyses. All four use
+the §12 envelope.
 
 ### 8.7 Gates, kills, OPEN and what it does not claim
 
@@ -509,12 +511,13 @@
 | FQUARRY-REF-221 | 6 | Frozen opportunity conflicts | `fquarry forecast show --opportunity ID` |
 | FQUARRY-REF-222 | 8 | Edition, roster or chronology unverified | `fquarry forecast audit --lane L --show-vintages` |
 | FQUARRY-REF-223 | 4 | Required coverage, information or test missing | `fquarry forecast lanes --show-power` |
-| FQUARRY-REF-308 | 8 | Intake unwitnessed or late | `fquarry forecast lanes` (§33) |
+| FQUARRY-REF-308 | 8 | Intake unwitnessed or late | `fquarry forecast due --lane L` (§33) |
 
 `fquarry forecast register --opportunity ID --dist FILE --baseline ID` takes a scoped registration and emits
-the frozen digest, effective cutoff and witness disposition. `due`, `show`, `score --lane L --author A` and
-`lanes --show-power` expose resolver status, denominators and pending reasons. The independently scoped resolver
-uses `fquarry forecast resolve --lane L --snapshot DIGEST`. `audit` checks budget and closure. Reality permits
+the frozen digest, effective cutoff and witness disposition. `due --lane L`, `show --opportunity ID`,
+`score --lane L --author A` and `lanes --show-power` expose cutoffs, resolver status, denominators and pending
+reasons. The independently scoped resolver uses `fquarry forecast resolve --lane L --snapshot DIGEST`. `audit`
+checks budget and closure. Reality permits
 scoped registration and public reads. Shadow can keep authorized private forecast drafts. Replay reads frozen
 vintages, and Sim scores model-conditional forecasts. Agents cannot edit witness or outcome records.
 
@@ -653,7 +656,7 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-490 | 3 | Wording exceeds supported assurance or scope | `fquarry claim why --id ID` |
+| FQUARRY-REF-490 | 3 | Wording exceeds supported assurance or scope | `fquarry claim explain --id ID` |
 | FQUARRY-REF-491 | 8 | Wire, flag or status invalid | `fquarry robot-docs refusal FQUARRY-REF-491` |
 | FQUARRY-REF-310 | 9 | Sim commit status temporarily unavailable (§33) | `fquarry action status --occurrence ID` |
 
@@ -782,11 +785,15 @@
 
 | Code | Exit | Trigger | Next action |
 |---|---:|---|---|
-| FQUARRY-REF-231 | 6 | Stale parent/head or missing authorized dependency | `fquarry ledger show --head HEAD` |
+| FQUARRY-REF-231 | 6 | Structural CAS/journal parent or dependency mismatch | `fquarry ledger show --head HEAD` |
 | FQUARRY-REF-232 | 8 | Digest, signature, frame or lineage invalid | `fquarry ledger verify --head HEAD` |
 | FQUARRY-REF-233 | 8 | Coverage or replay witness fails | `fquarry ledger replay --receipt ID --explain` |
 | FQUARRY-REF-306 | 6 | Occurrence conflicts with payload (§33) | `fquarry action status --occurrence ID` |
 | FQUARRY-REF-310 | 9 | Sim commit outcome unknown (§33) | `fquarry action status --occurrence ID` |
+
+Exit-6 boundary: emit `FQUARRY-REF-203` for evidential claim conflicts or stale observations at read/derivation
+(§8), `FQUARRY-REF-231` for structural ledger/CAS parent or dependency mismatches outside action admission, and
+`FQUARRY-REF-302` (`StaleBasis`, §33) for a stale `--expect-head` or basis during Sim action admission.
 
 `fquarry ledger show --head HEAD`, `ledger trace --receipt ID`, `ledger verify --head HEAD` and
 `ledger replay --receipt ID [--explain]` return the applicable cut, completeness scope, class, first visible
```

### R1-agy_2-03 — Complete `FMT-GEO-1` (`CompiledGeoArtifact`, `CertificateState`) and align `GATE-GEO-04` across M0 and M1

`P2 §10.4` prose mandates preserving horizontal and vertical coordinate reference systems, transforms, geoid grids, validity intervals, and declared error bounds (and `GATE-GEO-04` specifically tests a "wrong datum" refusal), yet `struct CompiledGeoArtifact` omits all CRS/datum/grid/validity fields. Likewise, `DirectedLane` references `CertificateState` without specifying its variants, even though `ADJ-X6-5` rules that a documented unknown must never read as a verified positive and `P4 §30.4` (`LaneAssessment`) and `P3B §20.4`/`§22.4` (`ReachAssessmentRefs`) depend on four-label predicate states.

Additionally, `GATE-GEO-04` is tagged `(M0–M1 TARGET)` and auto-collected under `M0` in §45.3, yet it appears in zero work packages or beads in `P8_lead.md` (whereas `P6B` `GATE-DATA-03` tests the oracle `FMT-GEO-1` artifact at M0). Explicitly separating M0 oracle-artifact verification (`WP-08` / `GATE-DATA-03`) from M1 `fquarry-market::routing` consumption (`WP-15`) eliminates the orphan gate and makes `FMT-GEO-1` directly implementable in `fquarry-wire`.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -332,7 +332,16 @@
 enum SupportRole { Origin, Destination, Custody, Qualification, ObservationFrame }
 struct CompiledGeoArtifact {
     manifest: ExchangeManifestId, support_map: SupportMappingId, producer: GeoProducerRef,
+    crs_horizontal: CrsRef, crs_vertical: Option<VerticalDatumRef>,
+    geoid_grid: Option<GridDigest>, transform_digest: Digest, valid: HalfOpenInterval,
     nodes: Vec<GeoNode>, lanes: Vec<DirectedLane>, surveys: Vec<VolumeEnclosure>,
+}
+enum CertificateState {
+    VerifiedTrue { witness: EvidenceRef, valid: HalfOpenInterval },
+    VerifiedFalse { rule: RuleRef, reason: RefusalReason },
+    UnknownUnchecked { missing: Vec<EvidenceNeed> }, // never treated as verified positive (ADJ-X6-5)
+    Expired { expired_at: ObservationTime, prior_witness: EvidenceRef },
+    NotApplicable,
 }
 struct DirectedLane {
     from: GateOrNodeId, to: GateOrNodeId, metrics: LaneQuantityRefs,
@@ -379,10 +388,12 @@
 
 ### 10.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-GEO-04 (M0–M1 TARGET).** Compile and independently read one bounded case through the oracle lane.
-  The directed fixture connects a yard and a truck gate and excludes an otherwise shorter unqualified origin.
-  Require 1/1 expected qualified connection plus 4/4 designated refusals for wrong datum, reversed direction,
-  stale restriction and wrong purpose. Log each predicate. Wrong-purpose bytes have a valid body digest.
+- **GATE-GEO-04 (M0 oracle artifact via WP-08 / GATE-DATA-03; M1 consumer parity via WP-15 TARGET).** Compile
+  and independently read one bounded `FMT-GEO-1` case through the oracle lane at M0, then exercise the same
+  artifact in `fquarry-market::routing` at M1. The directed fixture connects a yard and a truck gate and
+  excludes an otherwise shorter unqualified origin. Require 1/1 expected qualified connection plus 4/4 designated
+  refusals for wrong datum, reversed direction, stale restriction and wrong purpose (with valid body digest).
+  Log all four `CertificateState` predicates and assert `UnknownUnchecked` never admits firm supply.
 - **KILL-GEO-1.** A native producer that fails its use-specific oracle, volume or route parity remains outside
   the admitted lane. Fall back to the qualified external compiler, or to tabular candidate topology where the
   external artifact fails. The associated spatial claim stays pending (B1 §6.7, X2, ADJ-X1-7).
```

### R1-agy_2-04 — Publish `GATE-FCST-02`'s operating characteristic (fixing the 98% rejection trap for nominal 5% monitors) and complete `ForecastRegistration`

Recomputing `GATE-FCST-02` (`P2 §11.7`, lines 530–534) in `python3 -I` reveals a serious operating-characteristic omission that violates `ADR-VERIFY-02` / `INV-VERIFY-3` and traps implementers:

- `P2 §11.7` states: *"For null false-alarm probability ≤ .05 require the one-sided exact upper bound ≤ .05, equivalently `P(Bin(2000,.05) ≤ observed_alarms) ≤ α_j`. The first two allowances are ≤80 and ≤76 alarms respectively."*
- The cutoffs `80` (`j=1`, `α₁ = 0.025`, `CDF = 0.020088`, `CDF(81) = 0.026047`) and `76` (`j=2`, `α₂ = 0.008333`, `CDF = 0.006305`, `CDF(77) = 0.008580`) are arithmetically exact, **but their pass probabilities under the true alarm rate are completely omitted**:
  - A **perfectly calibrated nominal 5.0% monitor** (`p_true = 0.05`, `E[alarms] = 100`) passes with probability **`0.0201`** on look 1 (rejected **98.0%** of the time!) and **`0.0063`** on look 2 (rejected **99.4%** of the time!). Even `p_true = 0.04` passes only **`0.5297`** / **`0.3503`**.
  - As originally derived in `B5 §6.6` (`GATE-AGG-CAL-02`), this gate only has high power for a **conservatively tuned monitor** (`p_design ≤ 0.030`: `P(pass) = 0.9950` on look 1, `0.9820` on look 2; `p_design = 0.035`: `0.8974` / `0.7876`), testing against the bad ceiling `p_bad = 0.050` (`0.0201` / `0.0063`).
  - Conversely, if an implementer registers a **nominal 5.0%** monitor (`p_design = 0.050`), proving it below a bad ceiling requires a non-zero equivalence margin (e.g., `p_bad = 0.070`, where `≤ 117` on look 1 and `≤ 112` on look 2 give `P(pass | 0.050) = 0.9611` / `0.8986` and `P(pass | 0.070) = 0.0221` / `0.0066`).

Without stating both `p_design` and `p_bad` (and the exact OC), an implementer building a nominal 5% monitor will hit `KILL-CAL-1` almost deterministically. Also, `struct ForecastRegistration` (§11.4) omits `lead_class: LeadClass` (`StrictForesight | RegisteredNowcast`), `segment: ForecastSegmentId`, `outcome_vintage: OutcomeVintage`, and `unit: UnitId`, all of which `ADR-FCST-01` and `CalibrationRecord` explicitly require.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -447,8 +447,10 @@
 suppressed, out-of-frame, unresolved and resolved dispositions against the roster.
 
 ```rust
+enum LeadClass { StrictForesight, RegisteredNowcast } // distinct segment IDs per ADR-FCST-01
 struct ForecastRegistration {
     id: ForecastId, opportunity: OpportunityId, author: ForecasterId, lane: LaneId,
+    segment: ForecastSegmentId, lead_class: LeadClass, unit: UnitId, target_vintage: OutcomeVintage,
     model: ModelDigest, distribution: DistributionRef, baseline: ForecastBaselineId,
     inputs: EvidenceCutId, resolver: ResolverSpecId, witness: IntakeWitnessId,
 }
@@ -529,9 +531,14 @@
   or another justified shared-shock block. Permute paired losses only under valid exchangeability. As an
   illustrative calibration-monitor qualification, use 2,000 independent null simulations per fresh
   validation, and a reserved lifetime in-gate budget `.05` with `α_j=.05/[j(j+1)]`. For null false-alarm
-  probability ≤ .05 require the one-sided exact upper bound ≤ .05, equivalently
+  ceiling `p_bad = .05` require the one-sided exact upper bound ≤ .05, equivalently
   `P(Bin(2000,.05)≤ observed_alarms) ≤ α_j`. The first two allowances are ≤80 and ≤76 alarms respectively.
-  Measure detection and sharpness separately. Failed calibration leaves the lane descriptive (ADJ-X2-6).
+  Operating characteristic (`python3 -I`, ADR-VERIFY-02): tune the monitor to `p_design ≤ .030` (`P(pass)`
+  = 0.9950 at `j=1`, 0.9820 at `j=2`; at `p_design = .035`, 0.8974 / 0.7876), rejecting `p_bad = .05` with
+  false-pass `0.0201` / `0.0063` (a nominal `.05` monitor would fail 98.0% on `j=1`). To qualify a nominal
+  `.05` monitor instead, register an explicit non-inferiority ceiling (e.g. `p_bad = .07`: ≤117 / ≤112 gives
+  `P(pass | .05)` = 0.9611 / 0.8986 and `P(pass | .07)` = 0.0221 / 0.0066). Measure detection and sharpness
+  separately. Failed calibration leaves the lane descriptive (ADJ-X2-6).
 - **DERIVATION.** DOT sensitivity assumes equal monthly clusters, negligible intermonth dependence, `m` qualifying
   items per month and within-month loss ICC `ρ=.05`. Thus `n_eff(T)=T×m/[1+(m−1)ρ]`. At 25 to 50 items/month:
   204.55–260.87 effective observations by month 18 and 272.73–347.83 by month 24. The provisional sizing input
```

### R1-agy_2-05 — Add `EffectPhase` and framing fields to `JournalFrame`, and decouple M0 ledger/claim gates from M1 multi-crate traces

Two structural issues block M0 implementation of `WP-02` (`BD-006`) and `WP-03` (`BD-008`–`BD-009`):

1. **Missing `EffectPhase` and framing fields on `JournalFrame` (§13.4).** `INV-LEDGER-2` requires that `G-EFFECT-1` *"keys domain debits by the business effect, with its authorized phase"* so reserving 60 st and fulfilling that same 60 st share one `DomainEffectKey` without double-debiting (`ADJ-X8-1`), and §13.4 prose specifies canonical version, byte length, checksummed framing, and disposition. Yet `struct JournalFrame` omits `schema`, `body_bytes`, `effect_phase: Option<EffectPhase>`, `disposition: FrameDisposition`, and `frame_crc`. Without `effect_phase` (`Reserved | Fulfilled | Settled | Released | Corrected`), `G-EFFECT-1` cannot distinguish an idempotent retry of `(key, Reserved)` from a lawful transition `(key, Fulfilled)` or an illegal duplicate debit.
2. **Circular M0 milestone dependency in `GATE-LEDGER-01` and `GATE-CLAIM-01`.** In `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md §45.3`, both `GATE-CLAIM-01` and `GATE-LEDGER-01` are listed as **M0 exit criteria** (because their headers carry `M0` / `M0–M1`). Yet `GATE-CLAIM-01` requires auditing *"the frozen M1 trace"* (`single_valid_uu / all_decision_claims = 1`), and `GATE-LEDGER-01` requires *"In the frozen Sim trace, reserve and fulfill the same 60 st"* plus `INT-AS-001` (`WP-04`). Under `§45.1` (*"A milestone is met when every gate it lists returns `Pass`"*), M0 cannot pass while its gates depend on M1 crates (`fquarry-tally`, `fquarry-market`, `fquarry-gym`, `WP-17`). Decoupling the M0 standalone unit/fixture pass (`WP-02`/`BD-006` and `WP-03`/`BD-008`, with a synthetic 60-unit reserve→fulfill state-machine fixture inside `fquarry-ledger`) from the M1 end-to-end wedge trace verification (`WP-17`/`BD-041`, `GATE-GYM-01`) — and anchoring `GATE-LEDGER-02`'s witness controls to M0 (`BD-009`) with cross-target parity at M1 — makes M0 cleanly closeable.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -145,9 +145,10 @@
 
 ### 8.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-CLAIM-01 (M0 TARGET).** Run the 4 world × 3 family matrix and 5 absence classes at eligible and
-  ineligible boundaries. Require 12/12 family-world and 10/10 absence outcomes, including positive controls.
-  For the frozen M1 trace, require `single_valid_uu / all_decision_claims = 1` and zero unauthorized class upgrades.
+- **GATE-CLAIM-01 (M0 TARGET, WP-02 / BD-006; extended to M1 trace at WP-17).** At M0 run the 4 world × 3
+  family matrix, 5 absence classes at eligible/ineligible boundaries, and synthetic decision-claim UU fixtures:
+  require 12/12 family-world, 10/10 absence outcomes, `single_valid_uu / all_decision_claims = 1` and zero
+  unauthorized class upgrades. Re-assert the same UU and class invariants on the frozen M1 trace at `GATE-GYM-01`.
 - **KILL-CLAIM-1.** One leaked value or unsupported upgrade disables the affected renderer. Serve state and
   visible provenance only through `claim show` and `claim why` until positive and negative controls pass.
 - **OPEN-CLAIM-1.** Evidence lead with quality staff, M1. Register site/lot absence sensitivity and expiry plus
@@ -737,9 +738,13 @@
     cut: EvidenceCutId, parent: ExpectedParent, producer: ProducerIdentity,
     source_access: AccessManifestId,
 }
+enum EffectPhase { Reserved, Fulfilled, Settled, Released, Corrected }
+enum FrameDisposition { Committed, Refused, Compensated }
 struct JournalFrame {
-    cell: CellId, epoch: WriterEpoch, sequence: Sequence, previous: JournalDigest,
-    body: CasRef, occurrence: Option<OccurrenceId>, effect: Option<DomainEffectKey>,
+    schema: FormatVersion, cell: CellId, epoch: WriterEpoch, sequence: Sequence,
+    previous: JournalDigest, body: CasRef, body_bytes: u64, disposition: FrameDisposition,
+    occurrence: Option<OccurrenceId>, effect: Option<DomainEffectKey>,
+    effect_phase: Option<EffectPhase>, frame_crc: u32,
 }
 struct ReplayReceipt {
     input_cut: EvidenceCutId, build: BuildDigest, class: DeterminismClass,
@@ -796,17 +801,18 @@
 
 ### 13.7 Gates, kills, OPEN and what it does not claim
 
-- **GATE-LEDGER-01 (M0–M1 TARGET).** In the frozen Sim trace, reserve and fulfill the same 60 st. The custody
-  decrement is 60 st with zero unclosed reservation and zero duplicate debit. Exercise normal path,
-  interruption before publication, lost acknowledgment after commit, exact retry, changed payload and new
-  occurrence for the same effect, and require 6/6 expected dispositions. Closure admission also needs an
-  ordinary verb reaching `Cx`, durable single effect through retry, root-last ordering and independently
-  observed native timeout/reap (INT-AS-001, ADJ-X1-3, ADJ-X8-1).
-- **GATE-LEDGER-02 (M1 TARGET).** Retain a complete roster and signed terminal expectation separately.
-  Verify 1/1 valid control and detect 4/4 negatives: truncated committed range, pre-capture omission, wrong-purpose
-  valid bytes, and divergent checkpoint. For each declared portable fixture require the same digest on both
-  targets, `portable_matches / portable_fixtures = 1` with a nonempty registry. Record missing target runs
-  as pending. Truth custody also requires GATE-SEAL-01, including positive replay and denied-read evidence.
+- **GATE-LEDGER-01 (M0 TARGET, WP-03 / BD-008; M1 cross-crate witness at WP-17).** At M0 run the standalone
+  60-unit `Reserved -> Fulfilled` state-machine fixture in `fquarry-ledger`: single 60-unit net debit, zero
+  unclosed reservation, zero duplicate debit, and 6/6 expected dispositions across normal path, pre-publication
+  interruption, lost acknowledgment after commit, exact retry, changed payload and new occurrence for the same
+  `(DomainEffectKey, EffectPhase)`. Pair with `WP-04` (`INT-AS-001` live `Cx`, root-last ordering, native
+  timeout/reap; ADJ-X1-3, ADJ-X8-1). Re-run across `fquarry-tally` and `fquarry-market` in the M1 wedge trace.
+- **GATE-LEDGER-02 (M0 witness controls via BD-009; M1 cross-target parity TARGET).** Retain a complete roster
+  and signed terminal expectation separately. At M0 verify 1/1 valid control and detect 4/4 negatives: truncated
+  committed range, pre-capture omission, wrong-purpose valid bytes and divergent checkpoint. By M1 require
+  `portable_matches / portable_fixtures = 1` across macOS arm64 and Linux x86-64 on a nonempty fixture registry
+  (recording missing target runs as pending). Truth custody also requires GATE-SEAL-01 (positive replay +
+  denied-read evidence).
 - **KILL-LEDGER-1.** Any duplicate business effect, published corrupted artifact or verified incomplete
   witness halts that lane's promotion. Fall back to read-only audit at the last independently verified head or
   a fresh synthetic discovery branch. Preserve the incident and requalify before re-enabling mutations.
```

### R1-agy_2-06 — Replace stale `(P02/P03, unaudited)` labels and process-history prose with verified MOR `C###` IDs

Inspection of `.mor/run-20261128T193000Z/audit/*.jsonl` and `MOR_CLAIMS.jsonl` confirms that all 163/163 MOR claims have completed audit, and every one of the six `P2` derivations/hypotheses currently tagged `(P02, unaudited)` or `(P03, unaudited)` is backed by audited `VERIFIED` claims: `C117`/`C118` (§8.4 break-even), `C111` (§9.4 ASP mix), `C086` (§10.4 multi-epoch elevation alignment), `C001`/`C079` (§10.4 2×2 margin non-identifiability), `C124`/`C119`/`C120` (§11.4 vintage Brier polarity flip and 14-look alpha spending), and `C089`/`C090` (§11.7 38-state USGS effective equivalents). Updating these labels removes false "unaudited" caveats and removes body-prose process history (*"P02's alignment proposal"*) per `PLAN_SPINE §S6` and `MO-PLAN-WRITE.md`.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -110,7 +110,7 @@
 current lineage, such as a later survey or an unjoined scale export. Show the first admissible collection step,
 its cost and delay where known, and the decision margin it could resolve.
 
-**DERIVATION (P03, unaudited).** In a synthetic site-commitment comparison, the same public 1.0 million st of
+**DERIVATION (C117, C118).** In a synthetic site-commitment comparison, the same public 1.0 million st of
 shipments admits two splits and two independently stipulated capacity states. Paying $8,000 yields +$12,000
 where the order earns $20,000 and −$8,000 where it cannot be served. Against rejection, expected value is
 `$20,000 × p − $8,000`, with a 0.40 break-even weight on the first state. With no independent weight, display
@@ -231,7 +231,7 @@
 are measured or assumed cards at their own support, with covariance when shared. They are dimensional bridges
 with error, independent of the exact unit conversion.
 
-**DERIVATION (P03, unaudited).** In one synthetic 100,000-st sales cohort, external shipped tons move from
+**DERIVATION (C111).** In one synthetic 100,000-st sales cohort, external shipped tons move from
 80,000/20,000 at $15/$25 per st to 20,000/80,000 at $14/$24 per st on the same freight and settlement basis.
 ASP moves from `(80,000×15+20,000×25)/100,000 = $17/st` to `$22/st`. At original weights price realization is
 `.8×(−$1)+.2×(−$1) = −$1/st`. With respective variable costs of $10/$23 per st, contribution moves from
@@ -345,10 +345,11 @@
 software/version, transformation options and region of applicability. A one-epoch surface supports geometry at its
 date. A two-epoch enclosure requires a common footprint, ground alignment, compatible datums, exclusions, error
 bounds and an auditable difference operation. Water, fill, extraction and stock changes can yield similar surface
-signals. Density, recovery and custody evidence are separate (§§9, 17). P02's alignment proposal is a **HYPOTHESIS
-(unaudited)** for affected observation methods and must pass an independently surveyed control.
-
-**DERIVATION (P02, unaudited).** In a synthetic 100-st shipment matrix with two 50-st origin totals and two 50-st
+signals. Density, recovery and custody evidence are separate (§§9, 17). Multi-epoch datum alignment for
+detectable surface volume change (`C086`) remains a **HYPOTHESIS** per site method until it passes an
+independently surveyed control.
+
+**DERIVATION (C001, C079).** In a synthetic 100-st shipment matrix with two 50-st origin totals and two 50-st
 destination totals, both `[[40,10],[10,40]]` and `[[10,40],[40,10]]` st satisfy all four margins if every lane is
 feasible. One lane differs by 30 st at the same support and period. A support change cannot recover the flows
 when only the margins are observed. Report bounds, a compatible alternative and the identifying lane evidence.
@@ -483,7 +484,7 @@
 Segment the results by author, publisher target, origin, horizon, vintage, regime and model version. Track
 persistence, seasonal-naive and a same-cut public reference where available.
 
-**DERIVATION (P03, unaudited).** A synthetic forecast of a print above 100 with `p=.90` against a `.50` baseline
+**DERIVATION (C119, C120, C124).** A synthetic forecast of a print above 100 with `p=.90` against a `.50` baseline
 gets `d=.25−.81=−.56` Brier points when the first print is 98. Choosing the revision of 102 gives
 `d=.25−.01=+.24`. The polarity change comes entirely from the vintage. With fourteen independent true-null
 looks at 5%, false promotion at least once is `1−.95^14 = 51.23%`. At request `i`, reserved
@@ -538,7 +539,7 @@
   of 341 at month 24 requires `ceil(341×.95/(24−341×.05))=47` eligible items every month. B5's multiplier
   `155×2.2=341` is a planning sensitivity. A registered block-valid test and actual information are separate
   prerequisites (ADJ-P-6, ADJ R6, X2, `planning/brenner/deliverables/scripts/x2_cod2_refuters.py`).
-- **DERIVATION (P02, unaudited).** A hypothetical 38-state combined USGS panel has `4×38=152` state-quarter
+- **DERIVATION (C089, C090).** A hypothetical 38-state combined USGS panel has `4×38=152` state-quarter
   rows/yr. With assumed within-quarter loss ICC .30 and AR(1) lag-one .30, a balanced separable planning model
   gives `152/(1+37×.30) × (1−.30)/(1+.30) = 6.76` independent equivalents/yr. Measure actual vintage masks,
   temporal and cross-section dependence and MDE. Effective counts from unrelated lanes never combine.
```

### R1-agy_2-07 — Model peak electrical demand ratchets and changeover/CSS-wear drift, split safety/resource hold exits out of `REF-431`, and wire `fquarry-plant::maint` into M1

Three structural defects limit §19's realism, safety contract, and implementability:

1. **Missing high-ROI quarry energy & plant-wear dynamics.** Although §19.1 mentions *"demand and time-of-use charges where applicable"*, `MeterWindow` (§19.4) only captures integrated energy (`consumed: Claim<ResourceQty>`) and `GATE-MAINT-01` (§19.8) only checks flat `$0.10/kWh`. In real U.S. hard-rock quarries, 15-minute **peak kW demand charges and seasonal utility demand ratchets** often drive a major share of electric expense [U] (tariff-specific): simultaneously starting a jaw, cone, VSI, and wash pumps during an on-peak interval sets a monthly/seasonal billing ratchet, so staggering equipment starts and shifting crushing off-peak is a primary plant-manager lever. Similarly, manganese liner wear causes **progressive CSS drift** (requiring periodic hydraulic CSS reset/calibration that alters gradation and circulating load between liner swaps), and switching campaigns incurs **screen-deck changeover downtime** (`WorkWindow` currently omits changeover/CSS-reset work kinds and tariff peak-kW demand intervals).
2. **Exit-code / safety-contract mismatch on `FQUARRY-REF-431`.** `P3B §19.6` assigns `FQUARRY-REF-431` (exit **3**, domain law) to *"Work, safety or resource hold"*. Under `PLAN_SPINE §S10`, `P3A §15.6` (`FQUARRY-REF-815`), `P3C §23.6` (`FQUARRY-REF-305`), and `P5 §33.7` (`FQUARRY-REF-304`/`305`), **safety/MSHA lockout and permit holds** MUST exit **7** (`FQUARRY-REF-305`) and **shared crew/equipment contention at admission** MUST exit **6** (`FQUARRY-REF-304`), reserving `FQUARRY-REF-431` (exit 3) strictly for maintenance domain-law infeasibility (overlapping exclusive hours on one asset, missing required parts, or operating beyond hard wear limits).
3. **Orphaned module & gate wiring + type-name alignment.** `P3B §19.4` places §19 in `fquarry-plant`, yet `PLAN_SPINE §S9` and `P6A §36.4` omit `maint` from `fquarry-plant`'s module list, and `P8_lead.md` omits `GATE-MAINT-01` (M1) and `GATE-MAINT-02` (M2) from every WP and bead. Explicitly naming `fquarry-plant::maint` (M1, coupled to `WP-14`/`BD-030`–`BD-031`, and `GATE-MAINT-02` to `WP-23` at M2) and aligning `BitemporalCut`/`EvidenceCut` to §8–§9's `TemporalStamp`/`EvidenceCutId` closes the seam.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -44,23 +44,27 @@
 abrasive exposure, feed size and moisture, CSS or aperture, speed and maintenance history. Begin with
 bounded exposure increments and piecewise service windows. Fit a local survival or renewal response only
 with matched events, censoring and documented inspections. Carry changed capacity, fines, shape bounds and
-energy through a new slate revision. An Archard calculation can challenge a local fit in the oracle lane,
-subject to §37 lift and rights checks. Physical consumption, condition and risk keep their own units.
-B2 §6.2, X5 §3, E642, E362, IW-21.
+energy—including progressive CSS wear drift between hydraulic resets and screen-deck changeover downtime—
+through a new slate revision and coupled `WorkWindow`. An Archard calculation can challenge a local fit in
+the oracle lane, subject to §37 lift and rights checks. Physical consumption, condition and risk keep their
+own units. B2 §6.2, X5 §3, E642, E362, IW-21.
 
 **ADR-MAINT-03 · Meter a resource once at its boundary.** Match motor, auxiliary and pump integration windows
-to fresh feed and saleable output. Mark inclusive submeter trees before aggregation. Keep idle energy,
-loader and pit-truck fuel and service parts in the same operating cut with dedicated subaccounts. Send
-observed usage and model cash deltas to §25 on separate bases. For recurring fleet decisions, bind loaded
-and empty travel to pit, road grade and equipment duty, then expose queue, hands-on workload, reliability
-and duty costs. An owned highway truck uses the §20 contract-cost branch after the pit boundary. B2 §§6.2,
-6.5, R2 fleet/reliability survey, ADJ-P-5.
+to fresh feed and saleable output. Mark inclusive submeter trees before aggregation. Track electrical energy
+(kWh) separately from tariff peak-demand intervals (e.g. 15-min peak kW), time-of-use windows and ratchet
+billing floors so staggered equipment starts and off-peak crushing are priceable on actual tariff rules.
+Keep idle energy, loader and pit-truck fuel and service parts in the same operating cut with dedicated
+subaccounts. Send observed usage and model cash deltas to §25 on separate bases. For recurring fleet
+decisions, bind loaded and empty travel to pit, road grade and equipment duty, then expose queue, hands-on
+workload, reliability and duty costs. An owned highway truck uses the §20 contract-cost branch after the
+pit boundary. B2 §§6.2, 6.5, R2 fleet/reliability survey, ADJ-P-5.
 
 ### 19.4 Types and interfaces
 
-**DESIGN.** Start in `fquarry-plant` as modules behind the plant contract. Persist the asset and meter
-revisions, events, obligation references and work windows in the journal. Use computed views for the
-ranking and derived exposure. `Qty`, time, costs and claim references come from §§8–9.
+**DESIGN.** Live in `fquarry-plant::maint` at M1 (add `maint` to `PLAN_SPINE §S9`/`§36.4` `fquarry-plant`
+module allowlist; implemented under `WP-14` at M1 and extended under `WP-23` at M2). Persist asset and meter
+revisions, events, obligation references and work windows in the journal. Use computed views for ranking and
+derived exposure. `Qty`, `TemporalStamp`, `EvidenceCutId`, `Claim<T>` and `Money` come from §§8–9.
 
 ```rust
 struct AssetConfiguration {
@@ -70,7 +74,7 @@
     components: Vec<ComponentRevision>,
     meters: Vec<MeterBoundary>,
     crew_classes: Vec<CrewClass>,
-    validity: BitemporalCut,
+    validity: TemporalStamp,
 }
 
 enum EquipmentDuty {
@@ -80,7 +84,7 @@
 struct ConditionRevision {
     asset: EquipmentId,
     configuration: RevisionId,
-    observation_cut: EvidenceCut,
+    observation_cut: EvidenceCutId,
     operating_hours: Claim<Hours>,
     fresh_dry_feed: Claim<DryShortTons>,
     abrasive_domain: Claim<MaterialDomain>,
@@ -98,9 +102,11 @@
     ReturnedToService(ReleaseRef),
 }
 
+enum WorkKind { LinerChange, ScreenDeckChangeover, CssReset, PreventiveService, UnplannedRepair }
 struct WorkWindow {
     work: WorkOrderId,
     asset: EquipmentId,
+    kind: WorkKind,
     expected_condition_head: RevisionId,
     planned: TimeWindow,
     crew: CrewClass,
@@ -114,6 +120,8 @@
     asset: EquipmentId,
     window: TimeWindow,
     consumed: Claim<ResourceQty>,
+    peak_demand_kw: Option<Claim<Kilowatts>>,
+    demand_interval_min: Option<u16>, // e.g. 15-min utility billing window; ratchet tracked via tariff
     denominator: MeterDenominator,
     tariff: Option<TariffRevisionId>,
     readings: Vec<ClaimId>,
@@ -122,7 +130,7 @@
 enum MeterDenominator { Time, FreshDryFeed, DrySaleableOutput, EquipmentDuty }
 
 struct MaintenanceImpact {
-    common_cut: EvidenceCut,
+    common_cut: EvidenceCutId,
     campaign: CampaignPlanId,
     affected_slots: Vec<ResourceWindow>,
     lost_shipments: Vec<UseShortfall>,
@@ -165,10 +173,12 @@
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
 | FQUARRY-REF-430 | 4 | Unmatched condition, meter or denominator | `fquarry maintenance inspect --asset ID` |
-| FQUARRY-REF-431 | 3 | Work, safety or resource hold | `fquarry maintenance plan --asset ID --explain` |
-
-Route stale heads through §33 conflict handling, and real action requests through its world refusals.
-Return the affected work, asset and competing obligation refs without exposing a restricted source.
+| FQUARRY-REF-431 | 3 | Wear limit, bad window or missing parts | `fquarry maintenance plan --asset ID --explain` |
+| FQUARRY-REF-304 | 6 | Shared crew, bay or equipment slot exhausted (§33) | `fquarry plan check --ref ID` |
+| FQUARRY-REF-305 | 7 | Safety lockout, MSHA or permit hold (§23/§33) | `fquarry obligation explain --case ID` |
+
+Route stale heads through `FQUARRY-REF-302` (§33), and real action requests through `FQUARRY-REF-301` (§33).
+Return affected work, asset and competing obligation refs without exposing a restricted source.
 
 ### 19.7 Verbs
 
@@ -188,10 +198,10 @@
 
 ### 19.8 Gates and kills
 
-**TARGET · GATE-MAINT-01 (M1)** Evaluate the following synthetic controls at the declared fixture cut.
-Require exact time/cash accounting on declared fixed-point bases, mass conservation at each event and zero
-invalid admissions. Run the same operator entry point after restart and exact retry. Controls are M1
-qualification targets for this synthetic support.
+**TARGET · GATE-MAINT-01 (M1, wired to WP-14)** Evaluate the following synthetic controls at the declared
+fixture cut. Require exact time/cash accounting on declared fixed-point bases, mass conservation at each
+event and zero invalid admissions. Run the same operator entry point after restart and exact retry. Controls
+are M1 qualification targets for this synthetic support.
 
 | Control | Independent expected result |
 |---|---|
@@ -201,13 +211,16 @@
 | Stock cover, 200 dry st due and zero production | Cover 200 or 50 dry st leaves 0 or 150 dry st short. |
 | Shared fleet, one shift | Refuse 5 h + 5 h exclusive work against one loader's 8 h. |
 | Service retry, one installation | Two submissions leave one installed/consumed part set and one outage. |
+| Peak kW demand ratchet (assumed $15/kW-mo) | 800 kW on-peak spike adds $12,000/mo vs 500 kW staggered ($7,500/mo). |
 
 Re-run meter controls with a missing meter interval and a repeated inclusive submeter. Refuse complete usage
 or a certified rate in both cases. Replay the stock-cover control with a qualification hold on the 200 dry st.
 No offered load may spend held stock. The independent ledger verifies recorded decline in condition even when
-the season ends before any failure. Assert the actual registered PX conditions under §32.
-
-**TARGET · GATE-MAINT-02 (M2 candidate)** Freeze matched windows across whole liner lives, shifts and
+the season ends before any failure. Verify a safety/MSHA lockout exits 7 (`FQUARRY-REF-305`), never 3.
+Assert the actual registered PX conditions under §32.
+
+**TARGET · GATE-MAINT-02 (M2 candidate, wired to WP-23)** Freeze matched windows across whole liner lives,
+shifts and
 abrasive domains. Compare the same feasible maintenance alternatives under T0 and a richer local card on
 held-out histories with registered observation and compute budgets. A promotion requires a supported loss
 or feasibility flip, `min(score_new − score_T0) > 0` for the registered consequential fixture, and zero hard
@@ -1143,7 +1156,7 @@
 G-LOGI-1 | Exclude unresolved through service from firm fulfilment | §22.5
 G-LOGI-2 | Require separately valid continuous and discrete solver evidence | §22.5
 FQUARRY-REF-430 | Condition, meter or denominator support missing, exit 4 | §19.6
-FQUARRY-REF-431 | Work, safety or resource hold, exit 3 | §19.6
+FQUARRY-REF-431 | Asset wear limit, invalid work window or missing parts, exit 3 | §19.6
 FQUARRY-REF-432 | Road load or return breaches supported route rule, exit 3 | §20.6
 FQUARRY-REF-433 | Haul term or payer evidence missing, exit 4 | §20.6
 FQUARRY-REF-434 | Transport right, handling or batch headroom unresolved, exit 4 | §22.6
```

### R1-agy_2-08 — Complete legal payload/cube-out physics, scale-house `TrimBack`/`Reweigh` loops, and FOB-vs-arranged-vs-affiliate cohort stratification in §20

Four concrete domain-physics and anti-gaming flaws affect §20 (`Load-out, scale house, dispatch and haul`):

1. **Weight-limited vs volume-limited ("cube-out") payload missing from the formula.** `TruckConfig` includes `volume_limit: Claim<CubicYards>`, and `ADR-HAUL-01` mentions *"wet mass and volume"*, yet §20.4 (lines 404–406) calculates payload solely as `(80,000 − 30,000)/2,000 = 25 wet st`. For lighter coarse or washed stone (e.g., 16 yd³ dump body × 1.35 st/yd³ loose wet bulk density = **21.60 wet st**; at 6% moisture = **20.304 dry st**, **−13.60%** below the 23.50 dry st weight limit!), volume binds before bridge weight. Explicitly defining `max_wet_payload_st = min((max_legal_gross_lb − tare_lb) / 2,000, volume_limit_cy × loose_wet_bulk_density)` closes this physics gap.
2. **Ambiguous axle spacing & missing real U.S. dump-truck compliance fields.** `axle_spans: Vec<Feet>` does not state whether entries are adjacent inter-axle spacings (from which every consecutive axle group span `L_{i,j}` is summed) or pre-enumerated spans; nor does `TruckConfig` encode `axle_kinds` (steer vs fixed vs steerable lift/pusher/tag axle — ubiquitous on U.S. super-dumps and multi-axle aggregate straight dumps), `tire_widths_in` (state lb/inch-of-tire-width caps), or manufacturer `gvwr_lb`/`gawr_lb` limits, and `WeightRuleRevision` omits seasonal frost-law/spring-thaw weight postings.
3. **Missing scale-house overweight `TrimBack` / `Reweigh` loop.** Real quarry scale houses routinely weigh a truck gross, find it overweight on gross or an axle group, send it back to the loader/dump-off pad to trim or top off, and re-weigh before `Release` — adding 8–15 minutes of yard cycle time and generating a superseded draft gross reading without creating a custody transfer. `TripStage` currently jumps straight from `Gross` to `Release`.
4. **Exploit vector in `INV-DISP-3` and `GATE-DISP-02`: starving FOB customer-pickup haulers to cut producer-arranged wait.** Because producer-arranged hauling is typically ~40% of loads (`KA-AGG-10`) and FOB customer-pickup haulers share the same wheel loaders and scales (often alongside owned affiliate ready-mix/asphalt trucks), a Sim dispatch policy can slash producer-paid truck-hours by deprioritizing FOB walk-up trucks while holding aggregate OTIF within 1 percentage point! Stratifying P90 cycle time, wait, and OTIF separately across `CustomerFob`, `ProducerArranged`, and `InternalAffiliate` cohorts in `INV-DISP-3` and `GATE-DISP-02` neutralizes this exploit and also adds `GATE-DISP-02`'s missing physical sizing OC (e.g., 1-sided `α₁ = 0.025`, 80% power: standardized effect `δ = 0.25` needs `n_eff = 126`, i.e., `6.99 / 25.78` shipping days at `m = 172.8` seller-haul loads/day and `ρ = 0.05 / 0.20`, or `6.78 / 25.60` days at `m = 250`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -267,11 +267,12 @@
 ### 20.3 Decisions
 
 **ADR-DISP-01 · Track the trip from first required staging.** Record approach or required remote staging,
-check-in/tare, load, gross/release, road, jobsite wait/unload and empty return. Allow configured sites to reuse
-a tare under a versioned policy with vehicle and age conditions. Preserve raw readings and links to reissues.
-Log attempted, refused and abandoned loads with their eligibility and reason on the original offered cohort.
-This exposes tail waits transferred to the road or gate and lets dispatch control arrivals without erasing
-service failures. B4 §6.5, ADJ-X3-6, ADJ-X8-5, PX-AGG-08.
+check-in/tare, load, gross, any overweight/underweight trim-back and re-weigh loop, release, road, jobsite
+wait/unload and empty return. Allow configured sites to reuse a tare under a versioned policy with vehicle and
+age conditions. Preserve raw readings and links to reissues. Log attempted, refused and abandoned loads with
+their eligibility, cohort (`CustomerFob`, `ProducerArranged`, `InternalAffiliate`) and reason on the original
+offered cohort. This exposes tail waits shifted to the road, gate or FOB customers without erasing service
+failures. B4 §6.5, ADJ-X3-6, ADJ-X8-5, PX-AGG-08.
 
 **ADR-DISP-02 · Reserve once against one site/company cut.** Admission checks the coupled lot, stock, slot,
 route and downstream hold for a given firm release. Use the domain effect key, expected head and
@@ -281,11 +282,12 @@
 selling the same last truckload. ADJ-X8-1/2, ADJ-P-4/5, INV-P9.
 
 **ADR-HAUL-01 · Read legal payload by vehicle and segment.** Evaluate axle spacing and weights, all required
-consecutive groups, equipment and tire ratings, wet mass and volume, route direction, postings, turn and
-gate access, date/time and permitted scope. Check empty return independently. Qualify the load against
-§18 for the material and actual use/window. Use §10's compiled geography contract, preserving physical,
-legal, eligible and operable assessment identities from §30. A candidate nearest gate can fail any of
-these checks. ADJ-X1-7, ADJ-X4-1, INV-TWIN-6, IW-07, IW-10.
+consecutive groups (from adjacent inter-axle spacings), axle kinds (steer, fixed, steerable lift/tag),
+manufacturer GVWR/GAWR and tire-width ratings, binding weight-vs-volume cube-out, route direction, bridge and
+seasonal frost-law postings, turn and gate access, date/time and permitted scope. Check empty return
+independently. Qualify the load against §18 for the material and actual use/window. Use §10's compiled
+geography contract, preserving physical, legal, eligible and operable assessment identities from §30. A
+candidate nearest gate can fail any of these checks. ADJ-X1-7, ADJ-X4-1, INV-TWIN-6, IW-07, IW-10.
 
 **ADR-HAUL-02 · Price actual cycles on the contract basis.** Use the vehicle and lane-specific loaded and
 empty mile rates, cycle/idle hours, detention resets, tolls and load minima where charged. A bundled rate
@@ -305,13 +307,18 @@
 and consult `fquarry-materials` for the decision. ADJ-X5-7. Sketches omit wire metadata (§13).
 
 ```rust
+enum AxleKind { Steer, FixedDriveOrTrailer, LiftPusherOrTag { steerable: bool } }
 struct TruckConfig {
     truck: VehicleId,
     revision: RevisionId,
     tare: Claim<Pounds>,
-    axle_spans: Vec<Feet>,
+    axle_spacings_ft: Vec<ExactRatio>, // N-1 adjacent center-to-center spans; L_{i,j} = sum_{k=i}^{j-1}
+    axle_kinds: Vec<AxleKind>,         // length N; lift/drop axle legality is state- and posting-scoped
     axle_load_model: Claim<AxleDistribution>,
+    gvwr_lb: Pounds,
+    gawr_lb: Vec<Pounds>,
     tire_ratings: Vec<Pounds>,
+    tire_widths_in: Vec<ExactRatio>,   // supports state lb/inch-of-tire-width caps
     volume_limit: Claim<CubicYards>,
     body: EquipmentClass,
     access_rights: Vec<PermitRef>,
@@ -323,8 +330,9 @@
     scoped_segments: Vec<SegmentId>,
     applicable_layout: AxleLayout,
     conditions: RulePredicates,
+    seasonal_posting: Option<SeasonalWeightOverride>, // spring-thaw / frost-law percentage or axle caps
     authority: Citation,
-    time: BitemporalCut,
+    time: TemporalStamp,
 }
 
 struct RoadRouteAssessment {
@@ -359,13 +367,15 @@
 }
 
 enum TripStage {
-    Offered, Staging, CheckIn, Tare, Load, Gross, Release,
+    Offered, Staging, CheckIn, Tare, Load, Gross, TrimBack, Reweigh, Release,
     Outbound, Receive, Unload, Return, Closed,
 }
+enum DispatchCohort { CustomerFob, ProducerArranged, InternalAffiliate }
 
 struct TripTrace {
     trip: TripId,
     offered: OfferedLoadId,
+    cohort: DispatchCohort,
     reservation: ReservationId,
     stage_events: Vec<StageEventRef>,
     raw_tickets: Vec<TicketRevisionId>,
@@ -402,9 +412,13 @@
 Use dated state and grandfather rows with source authority, geometry, vehicle class, effective dates and
 conditions. A restricted highway permit for nondivisible cargo cannot stand in for a load of bulk stone.
 An assumed 80,000 lb allowable gross and 30,000 lb tare imply `50,000 / 2,000 = 25` wet st maximum before
-stricter clauses. With 6% moisture on a wet basis the load carries 23.50 dry st and 1.50 st of water.
-Convert the dry demand to loads using that pair, with rounding and remainder explicit. ADJ-X4-1, X4 §2.2,
-INV-P9. Actual payload waits for supported axle/tare and site acceptance.
+stricter axle, tire-width, GVWR or cube-out limits. Binding wet payload is
+`min((max_legal_gross_lb − tare_lb) / 2,000, volume_limit_cy × loose_wet_bulk_density)`. For example, with
+6% moisture on a wet basis, a weight-limited 25.00 wet st load carries 23.50 dry st and 1.50 st of water;
+a 16-yd³ dump body hauling 1.35 st/yd³ washed coarse stone cubes out at `16 × 1.35 = 21.60` wet st
+(`20.304` dry st, `−13.60%` fewer dry tons per trip). Convert dry demand to integer loads using the binding
+wet/dry pair, with rounding and remainder explicit. ADJ-X4-1, X4 §2.2, INV-P9. Actual payload waits for
+supported axle/tare, loose density and site acceptance.
 
 A queue replay takes the exogenous arrivals, service clocks, lot readiness and downstream calendar.
 Keep dispatcher information limited to the same predecision history. Under stationary independent
@@ -420,7 +434,9 @@
 - **INV-DISP-2** Timed reservations, fulfilled custody and invoiced settlement have distinct state. Reserving
   and fulfilling the same 60 st encumbers then spends 60 st total. Earmarks and capacity share the §33 head.
 - **INV-DISP-3** Score the offered cohort from first required wait. A deferred, rejected, diverted or
-  abandoned load remains in the offered denominator. Distinguish late, short and unobserved outcomes.
+  abandoned load remains in the offered denominator, stratified by `DispatchCohort` (`CustomerFob`,
+  `ProducerArranged`, `InternalAffiliate`) so optimizing paid carrier hours cannot silently starve FOB or
+  merchant haulers. Distinguish late, short, trim-back and unobserved outcomes.
 - **INV-HAUL-1** Every firm movement has a legal payload and eligible lot over the entire usable round trip,
   with the required slot and right. Recompute on equipment changes, holds, posting changes or expiry.
 - **G-HAUL-1** Keep road weights and contractual price bounds separate. Pricing a forbidden edge or hiding
@@ -481,16 +497,20 @@
 ADJ-X2-1, ADJ-X8-1, INT-AS-001.
 
 **TARGET · GATE-DISP-02 (M1 candidate).** On paired day/shared-shock blocks, compare a registered physical
-10-min advantage in cycle-wait/load, no worse P90 cycle, ≤1 percentage-point on-time-in-full loss and
-zero missed mandatory commitments. Include offered load served and carryover through the common cutoff.
-Use `n_eff = Dm/[1+(m−1)ρ]` for `D` days and `m` observed eligible loads/day as the sizing approximation
-and model clustering at analysis. ADJ-P-7's two-sided request-one comparator uses a 2-min effect at $120/truck-h,
-a 25-st load, $0.80/st SD and 250 loads/day. At α₁=.025 and 238 effective loads, it implies 12.80/48.36 shipping
-days at ICC .05/.20. The 10-min gate registers its own design. Recompute for actual `m`, ICC, request
-index and registered effect and tail. A one-sided superiority design uses its own sizing (197 effective
-loads in the recorded comparator design). Report the achieved denominator and payer evidence. At the
-cash readout retain $50/$71.57/$120 per truck-h sensitivities (E679, ADJ-X3-6, ADJ-X4-4). A shortfall in
-service or power leaves the value claim pending or failed under its registered protocol.
+10-min advantage in cycle-wait/load, no worse P90 cycle and ≤1 percentage-point on-time-in-full loss **both
+overall and within each active `DispatchCohort` (`CustomerFob`, `ProducerArranged`, `InternalAffiliate`)**,
+plus zero missed mandatory commitments. Include offered load served, overweight trim-backs and carryover
+through the common cutoff. Use `n_eff = Dm/[1+(m−1)ρ]` for `D` days and `m` observed eligible loads/day as
+the sizing approximation and model clustering at analysis. ADJ-P-7's two-sided request-one comparator uses a
+2-min effect at $120/truck-h, a 25-st load, $0.80/st SD (`δ = 0.20`) and 250 loads/day: at `α₁=.025` and 238
+effective loads, it implies 12.80/48.36 shipping days at ICC .05/.20 (one-sided superiority: 197 effective
+loads → 10.60/40.03 days at `m=250`, or 10.93/40.31 days at `m=172.8`). For the physical 10-min target under
+one-sided `α₁=.025` and 80% power (`python3 -I`, ADR-VERIFY-02), standardized effect `δ = 0.25` needs
+`n_eff = 126` (`6.99/25.78` days at `m=172.8`, `6.78/25.60` days at `m=250` for ICC .05/.20) and `δ = 0.50`
+needs `n_eff = 32` (`1.78/6.55` and `1.72/6.50` days). Recompute for actual `m`, ICC, request index and
+registered effect and tail. Report the achieved denominator by cohort and payer evidence. At the cash readout
+retain $50/$71.57/$120 per truck-h sensitivities (E679, ADJ-X3-6, ADJ-X4-4). A shortfall in service, cohort
+fairness or power leaves the value claim pending or failed under its registered protocol.
 
 **KILL-HAUL-LEGAL** A false-legal route suspends the affected regime. Fall back to a candidate map with
 the failed rule and a verified manual fixture list. **KILL-DISP-SERVICE** If waiting is displaced, service
```

### R1-agy_2-09 — Remove `--strip-competitor-private` field-scrubbing from `FQUARRY-REF-701` (fixing direct contradiction with `INV-WALL-1` and `ADJ-P-8`)

`P3B §21.5` (`INV-WALL-1`, lines 730–732) explicitly forbids persisting or laundering non-public competitor data: *"Non-public competitor data are refused before persistence, including relayed, anonymized but reconstructable, encrypted, embedded or consultant-supplied data... Do not commit the payload, its reversible transform or private hints."* `ADJ-P-8` further mandates: *"provenance tags checked upstream and on derived outputs, **not by field-name scrub**."*

Yet `P3B §21.6` (line 755) and `§21.7` (line 774) — echoed into `P6B §38.6` (line 370) — prescribe **`fquarry market fence-audit --strip-competitor-private`** as the recovery command for `FQUARRY-REF-701`! A `--strip-competitor-private` flag implies accepting a contaminated payload/dataset, scrubbing competitor-private columns by field name, and continuing — the exact laundering vector `ADJ-P-8` and `INV-WALL-1` prohibit. Replacing it with a read-only provenance/lineage audit (`fquarry market fence-audit --lineage ID --show-provenance` / `--exclude-unadmitted-sources` over clean registered datasets, while contaminated payloads remain refused pre-persistence and any derived artifact carrying tainted lineage is tombstoned wholesale) resolves the contradiction. *(Integrator seam note: update the mirrored `FQUARRY-REF-701` next command in `P6B.md:370` to match.)*

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -730,6 +730,8 @@
 - **INV-WALL-1** Non-public competitor data are refused before persistence, including relayed,
   anonymized but reconstructable, encrypted, embedded or consultant-supplied data. Log the safe reason
   and independent case identity. Do not commit the payload, its reversible transform or private hints.
+  Never launder a contaminated record or dataset by field-name stripping (ADJ-P-8); reject tainted inputs
+  wholesale and tombstone any derived artifact carrying prohibited lineage.
 - **INV-WALL-2** One agent-controlled firm in Sim. Rival policies are frozen and fictional. Share no
   private training, pricing, benchmark or adaptive signals across tenants or firms. ADJ-X3-3, ADJ-P-8.
 - **G-WALL-1** Bid-tab pricing-context joins require ≥3 distinct non-own bidders per item-letting cell.
@@ -752,7 +754,7 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-701 | 7 | Private competitor signal | `fquarry market fence-audit --strip-competitor-private` |
+| FQUARRY-REF-701 | 7 | Private competitor signal | `fquarry market fence-audit --lineage ID --show-provenance` |
 | FQUARRY-REF-702 | 7 | Joint pricing, tracking, training or signaling | `fquarry market scope --json` |
 | FQUARRY-REF-703 | 3 | Sim quote below admitted own-side floor | `fquarry market cost-floor --offer ID` |
 | FQUARRY-REF-704 | 7 | Real quote, bid or customer-specific price prescription | `fquarry market scope --json` |
@@ -771,7 +773,7 @@
 fquarry market cost-floor --offer ID --window WINDOW --json
 fquarry market realize --contract ID --as-of TIME --basis FOB|delivered --json
 fquarry market scope --json
-fquarry market fence-audit --strip-competitor-private --json
+fquarry market fence-audit --lineage ID --show-provenance --json
 fquarry market quote --synthetic --opportunity ID --expect-head DIGEST --mandate ID --json
 ```
 
@@ -781,8 +783,9 @@
 reports from the dated cut. Shadow permits internal retrospective authorized own analysis and scope-safe
 feasibility drafts without customer-specific price prescriptions. Reality projects public scenarios and
 approved forecast monitors only. Individual simulated policies and own histories stay inside their lane.
-The fence audit inspects public/own feature lineage and reports an admissible projection. Private rival
-payloads are rejected at intake.
+`fence-audit` is read-only: it inspects upstream and derived `CommercialProvenance` lineage, identifies
+tainted sources for wholesale exclusion or tombstoning, and never strips fields from a contaminated record
+or payload (ADJ-P-8, INV-WALL-1). Private rival payloads are rejected at intake before persistence.
 
 ### 21.8 Gates and kills
 
```

### R1-agy_2-10 — Supply missing corridor inputs in §21.4, model multi-year quote price-lock/escalation/credit terms, and cite audited MOR `C###` IDs

Three issues weaken §21's reproducibility, real-world commercial modeling, and citation discipline:

1. **Unreproducible corridor derivation in §21.4.** Lines 716–720 state *"With the $50/h corridor rate and $0.188/(st·one-way mi) slope, the fixed-price match moves from 30.3191 to 28.9894 mi on a 50-mi corridor"* without stating the starting FOB prices (`Source A $18.00/st at mi 0`, `Source B $20.00/st at mi 50`, `$1.00/st` load-out intercept). Without `18 + 1 + 0.188x = 20 + 1 + 0.188(50 − x)` (`x₀ = 30.3191 mi`; at `$18.50/st`, `x₁ = 28.9894 mi`), no fresh reader or implementer can verify `30.3191`, `28.9894`, `+$152,632/yr` (1D), or `−$275,115/yr` (2D), violating `PLAN_SPINE §S2` (*"DERIVATION (inputs shown)"*).
2. **Missing multi-year quote price-protection lock-in, escalation clauses, and credit exposure.** In U.S. aggregates sales, one of the largest real commercial P&L risks is issuing a fixed-price quote on a multi-year highway/infrastructure project (locking FOB price for 12–36 months while plant costs, diesel, and annual list prices climb) versus including an annual escalator (fixed %, CPI/WPU1321 index) or fuel-surcharge rider, and guarding against contractor credit/retainage exposure. `QuoteVersion` currently has only `valid: TimeWindow` (conflating quote acceptance deadline with shipment price-lock duration) and omits `price_lock`, `escalation`, and `credit_cut`.
3. **Raw `P04-C##` anchors instead of audited MOR `C###` IDs.** `MO-PLAN-WRITE.md` instructs citing audited `C###` IDs (`C129–C130` for `P04-C01`, `C131–C132` for `P04-C02`, `C133` for `P04-C03`, `C134` for `P04-C04` — noting `C135` is `NON_MATERIAL` — and `C163` `VERIFIED` for `P04-C15`). Replacing raw `P04-C##` tags aligns §21 (and `BitemporalCut`/`EvidenceCut` in §21.4) with the audited ledger.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -537,10 +537,10 @@
 |---|---|---|
 | Fixed-price qualified reach (H-B4-A, ADJ-X4-1) | DOWNGRADE | Benchmark for who could serve a use. |
 | Capacitated market clearing (H-B4-B, ADJ-X4-2) | AMEND | Conditional fulfilment with shortages. |
-| Public local elasticity and rival strategy (H-B4-C, ADJ-X4, P04-C01/C03) | KILL | Public context only. |
+| Public local elasticity and rival strategy (H-B4-C, ADJ-X4, C129–C130, C133) | KILL | Public context only. |
 | Own routing, feasibility and cost floor (H-B4-D1, ADJ-X4) | SURVIVE | Scoped evidence and use. |
 | Own above-floor price choice (H-B4-D2, ADJ-X4-3/5) | DOWNGRADE | Sim and bounded response sensitivity. |
-| Shared adaptive firms (H-B4-C, ADJ-X3-3, ADJ-P-8, P04-C03) | KILL | Frozen rivals in a single-firm gym. |
+| Shared adaptive firms (H-B4-C, ADJ-X3-3, ADJ-P-8, C133) | KILL | Frozen rivals in a single-firm gym. |
 
 ### 21.3 Decisions
 
@@ -559,12 +559,14 @@
 separate assumptions with independent validation by level. B4 §6.3, E714, E740, ADJ-X6-1/3/5, IW-25.
 
 **ADR-MKT-03 · Keep quote terms, shipping and cash attached to the opportunity.** A project quote and
-annual price schedule each have a start and expiry, amendment chain, contract currency, FOB/delivered
-basis, payer, use, volume tier and customer/site perimeter. One opportunity can have several offers,
-a partial award, multiple releases, tickets and disputes. Only accepted firm releases and binding
-minimum commitments can consume capacity. Bill freight separately from carrier settlement and retain
-title/cutoff, delivery sales tax and rebate brackets for §25. Compare net external cash after avoidable
-and displaced contribution once. B4 §§6.1–6.2, ADJ-X4-6, ADJ-P-5.
+annual price schedule each carry distinct quote acceptance expiry and multi-year shipment price-lock
+windows, escalation and fuel-surcharge clauses, credit-limit cut, amendment chain, contract currency,
+FOB/delivered basis, payer, use, volume tier and customer/site perimeter. Separating acceptance deadline
+from price-protection duration exposes fixed-price lock-in risk across annual list-price increases. One
+opportunity can have several offers, a partial award, multiple releases, tickets and disputes. Only
+accepted firm releases and binding minimum commitments can consume capacity. Bill freight separately from
+carrier settlement and retain title/cutoff, delivery sales tax and rebate brackets for §25. Compare net
+external cash after avoidable and displaced contribution once. B4 §§6.1–6.2, ADJ-X4-6, ADJ-P-5.
 
 **ADR-MKT-04 · Bound price response and allow abstention.** Use a versioned own-side floor and comparable
 delivered alternatives on matching terms. Use an identified price-response model only in its demonstrated
@@ -574,7 +576,7 @@
 capacity or cost, return `Indeterminate` and the decisive observation. Compare minimax regret and flip margins
 on the compatible set under §27. Report EVSI only with registered priors and test accuracy. Synthetic policies
 can exercise competing buyer models. Shadow handles own historical realization and private retrospective
-analysis. ADJ-X4-3, ADJ-X3-2, ADJ-X7-5/6, ADJ-P-4, P04-C03/C04.
+analysis. ADJ-X4-3, ADJ-X3-2, ADJ-X7-5/6, ADJ-P-4, C133–C134.
 
 **ADR-WALL-01 · Preserve provenance across all commercial data flows.** Input constructors require
 authorized purpose, tenant and complete provenance. Screen before persistence, features, training,
@@ -582,7 +584,7 @@
 limits an owned downstream buyer to own receiving, aggregate use and decisions for its business. Merchant
 customers' order books, independent buyers' nominations and confidential terms stay inaccessible to the
 downstream desk. To serve both branches, the company arbiter consumes only the minimum obligation and
-capacity facts it needs. Human publication review is scoped to the artifact. P04-C01/C03/C15,
+capacity facts it needs. Human publication review is scoped to the artifact. C129–C130, C133, C163,
 ADJ-X4-5, ADJ-P-8, INV-P8, IW-05.
 
 ### 21.4 Types and interfaces
@@ -598,7 +600,7 @@
     destination: SpatialSupport,
     use_spec: ProductUseId,
     delivery_window: TimeWindow,
-    as_of: EvidenceCut,
+    as_of: EvidenceCutId,
     activity_and_lags: Vec<DemandInputRef>,
     desired: Claim<QtyRange>,
     expected_roster: Option<ExpectedRosterId>,
@@ -619,15 +621,23 @@
     Open, Won, Partial, Lost, Expired, NoDecisionObserved, NoBid, Cancelled,
 }
 
+enum EscalationClause {
+    FixedPrice,
+    AnnualPercent { rate_bps: i32, reset_dates: Vec<AggTime> },
+    IndexLinked { series: SeriesId, lag_months: u8, cap_bps: Option<i32>, floor_bps: Option<i32> },
+}
 struct QuoteVersion {
     id: QuoteVersionId,
     supersedes: Option<QuoteVersionId>,
     opportunity: OpportunityId,
-    valid: TimeWindow,
+    acceptance_window: TimeWindow,
+    price_lock_window: TimeWindow, // shipment period over which quoted price binds (multi-year DOT lock-in)
+    escalation: EscalationClause,
     terms: TermsRevisionId,
     basis: FreightBasis,
     offered: Claim<QtyRange>,
-    own_cost_cut: EvidenceCut,
+    credit_cut: CreditLimitCutRef,
+    own_cost_cut: EvidenceCutId,
 }
 
 enum CommercialEvent {
@@ -713,13 +723,15 @@
 
 For a 10-min shorter wait, `(1.08M/25) × 10/60 = 7,200` truck-h/yr. Full capture yields
 $360,000, $515,304 and $864,000/yr at $50, $71.57 and $120/truck-h respectively. Use §20 settlement
-to attribute actual capture. With the $50/h corridor rate and $0.188/(st·one-way mi) slope, the
-fixed-price match moves from 30.3191 to 28.9894 mi on a 50-mi corridor. Under uniform linear demand,
-`1−28.9894/30.3191 = 4.386%` volume loss reduces the price gain to approximately $153,000/yr.
-Under uniform areal demand with that radius contraction the loss is `1−(28.9894/30.3191)^2 ≈ 8.58%`,
-about −$275,000/yr. These are contrasting demand assumptions on the fixture, with no site elasticity
-identified. Respect capacity displacement, affected lots and actual payer when the changes interact.
-B4 §6.7, E679, X4 §2.3, ADJ-X4-4, P01 §2.
+to attribute actual capture. On B4 §6.7's flat 50-mi corridor (Source A FOB $18.00/st at mi 0, Source B
+FOB $20.00/st at mi 50, haul `$1.00/st + $0.188/(st·one-way mi) × d` at $50/h), equating
+`18 + 1 + 0.188x = 20 + 1 + 0.188(50 − x)` puts A's initial boundary at `x₀ = 30.3191 mi`; raising A by
++$0.50/st to $18.50/st moves the match to `x₁ = 28.9894 mi`. Under uniform linear demand,
+`1 − 28.9894/30.3191 = 4.3860%` volume loss cuts the price gain to `$152,632/yr` (`≈ $153k`). Under
+uniform 2D circular demand with that radius contraction, the loss is `1 − (28.9894/30.3191)^2 = 8.5796%`,
+yielding `−$275,115/yr` (`≈ −$275k`). These are contrasting demand assumptions on the fixture, with no
+site elasticity identified. Respect capacity displacement, affected lots and actual payer when the changes
+interact. B4 §6.7, E679, X4 §2.3, ADJ-X4-4, P01 §2.
 
 ### 21.5 Invariants and guards
 
@@ -745,7 +757,7 @@
 Use these as dated scenarios. The DOJ RealPage case materials document an enforcement theory involving
 shared commercial inputs in rental housing. Public record and case-specific thresholds support a
 test suite. Current market definition and legal consequences depend on the actual conduct and evidence.
-E785–E786, E794, E1030–E1034, P04-C01/C02 (2026-11-28).
+E785–E786, E794, E1030–E1034, C129–C132 (2026-11-28).
 [DOJ RealPage case docket](https://www.justice.gov/atr/case/us-and-plaintiff-states-v-realpage-inc).
 
 ### 21.6 Refusals
```

### R1-agy_2-11 — Model unit-train equipment ownership, free-time/constructive-placement demurrage and empty-turn clocks, plus transload fines degradation in §22

Two core realities of FA-2 quarry-to-yard rail and barge logistics cannot currently be represented cleanly by `BatchRevision` and `TerminalCell` (§22.4):

1. **Equipment ownership, free-time/constructive-placement demurrage, and round-trip trainset turn cycles.** In U.S. quarry-to-yard unit-train operations (such as the 75–100-car unit trains over 100–200 rail miles documented in E785/E1031), capacity and cash depend on whether cars/barges are `PrivateLeased` (fixed monthly lease; throughput bounded by round-trip empty-turn cycle time!) or `CarrierSupplied` (bounded by load/unload `free_time_hours` before demurrage accrues, plus `constructive_placement` charges when full yard bins prevent spotting a train on the siding!). `BatchRevision` currently tracks only `planned_arrival: TimeWindow` and `unloading_capacity`, omitting `equipment_ownership`, `free_time_hours`, `constructive_placement_at`, `spotted_at`, and `released_empty_at` — making trainset turn utilization and constructive-placement demurrage uncomputable.
2. **Transload handling degradation (minus-#200 fines generation and segregation) at the yard.** Moving stone from quarry stockpile → railcar/barge → dump hopper → stacker → yard pile → loader → customer truck creates not only mass shrink (which §22.4's balance equation already names) but also **physical degradation (fines generation / minus-#200 increase and segregation)** that can cause a lot that passed DOT gradation/cleanliness at the quarry to fail at the yard gate (`INV-LOGI-1` already requires rechecking qualifying use at release/support change, but `TerminalCell` lacks `handling_degradation_card` and `yard_recheck_assay` to trigger §18's `SpecCheck` when degradation pushes a lot inside the `1.96 s_R` or spec-failure band).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -889,10 +889,14 @@
 
 **ADR-LOGI-02 · Model stock and timed batch occupancy at the yard.** A train or tow consumes a receiving
 window, available equipment, unloading capacity, storage and blocked tracks or berths while in progress.
-A delayed batch changes available-to-promise and fleet cycles jointly. Release dry solids and water to each
-custody location with §17 movement references and §18 use approval. Keep origin/lot known through
-transload and prepare paired receipts for internal transfers. This exposes arrival bunching, stranded
-stock, loss and last-mile limits before they affect promises or results. B4 §6.4, ADJ-X8-1, ADJ-P-5.
+Distinguish private-leased carsets/barges (where round-trip empty-turn cycle bounds weekly throughput) from
+carrier-supplied equipment (where free-time expiry and constructive placement trigger demurrage when bins or
+sidings are full). A delayed batch changes available-to-promise and fleet cycles jointly. Release dry solids
+and water to each custody location with §17 movement references and §18 use approval, applying transload
+handling degradation (fines generation and segregation) before yard release so borderline quarry lots cannot
+silently ship out-of-spec at the terminal. Keep origin/lot known through transload and prepare paired
+receipts for internal transfers. This exposes arrival bunching, demurrage, stranded stock, degradation loss
+and last-mile limits before they affect promises or results. B4 §6.4, ADJ-X8-1, ADJ-P-5.
 
 **ADR-LOGI-03 · Price service and commitment on their own bases.** Compare gate or opportunity cost,
 origin handling, line haul, equipment hire/turn, switching, demurrage, unload, loss, storage, working
@@ -932,6 +936,7 @@
     tariff: Option<TariffRevisionId>,
 }
 
+enum EquipmentOwnership { PrivateLeased { lease_id: LeaseId }, CarrierSupplied }
 struct TerminalCell {
     terminal: TerminalId,
     origin: MaterialSourceId,
@@ -940,14 +945,21 @@
     bin: StorageCellId,
     on_hand: CustodyProjectionId,
     available_from: AggTime,
+    handling_degradation: Option<DegradationCardId>, // fines/minus-#200 shift across transload rehandling
+    yard_recheck_assay: Option<ClaimId>,             // §18 lot re-qualification at terminal custody
     eligible_for: Vec<UseAssessmentId>,
 }
 
 struct BatchRevision {
     batch: BatchId,
     modal_legs: Vec<LaneLegId>,
+    equipment_ownership: EquipmentOwnership,
     reserved_equipment: Vec<EquipmentId>,
     planned_arrival: TimeWindow,
+    free_time_hours: ExactRatio,
+    constructive_placement_at: Option<AggTime>,      // siding/bin full; demurrage clock starts
+    spotted_at: Option<AggTime>,
+    released_empty_at: Option<AggTime>,              // closes round-trip turn cycle for leased sets
     unloading_capacity: Claim<RateRange>,
     stock_required: MassBasisPair,
     commitment: Option<TransportContractRevisionId>,
@@ -965,7 +977,7 @@
 }
 
 struct AllocationReceipt {
-    evidence_cut: EvidenceCut,
+    evidence_cut: EvidenceCutId,
     solver: SolverProvenance,
     independent_verifier: VerifierReceiptId,
     physical: FeasibilityReport,
@@ -1020,9 +1032,12 @@
 ### 22.5 Invariants and guards
 
 - **INV-LOGI-1** The physical movement carries immutable lot/origin, mode and windows to each custody
-  and obligation transition. Qualifying use is rechecked at any release or product/support change.
+  and obligation transition. Qualifying use is rechecked via §18 at any release, transload degradation
+  shift or product/support change; a lot passing at the quarry cannot auto-clear at the yard if handling
+  degradation puts its fines or gradation inside the §18 `Indeterminate`/fail band.
 - **INV-LOGI-2** Railcar, tow, berth, track, bin and truck-out commitments use shared capacity on the
-  same cut. Scheduled arrivals provision conditional stock, and accepted arrivals enter on-hand once.
+  same cut. Scheduled arrivals provision conditional stock, accepted arrivals enter on-hand once, and a
+  leased carset or tow cannot start a second cycle before `released_empty_at` plus empty return.
 - **INV-LOGI-3** Internal transfer price changes leave same-basis external contribution invariant with
   identical physical, tax and outside transactions. §25 posts and eliminates paired internal entries.
 - **G-LOGI-1** An unknown through-leg excludes firm fulfilment. A public topology claim stays within
```

### R1-agy_2-12 — Decouple M0 static `KA-AGG`/oracle arithmetic (`WP-10`) from M1/M2 operational gates (`GATE-DISP-01`, `GATE-MKT-02`, `GATE-LOGI-01`, `GATE-LOGI-02`)

Inspecting `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md §45.3` (`Gates by milestone`) alongside `P8_lead.md §46.2` reveals an acute milestone-dependency defect created by multi-milestone parenthetical tags in `P3B`:

- Because `P3B` wrote `GATE-DISP-01 (M0–M1)`, `GATE-MKT-02 (M0 known answers, M2 monitor)`, `GATE-LOGI-01 (M0 arithmetic, M2 FA-2)`, and `GATE-LOGI-02 (M0 oracle, extend on solver admission)`, the generator (`gen_registers.py`) places **all four gates in M0**.
- Yet `P8_lead.md §46.2` assigns `GATE-DISP-01` to **M1** (`WP-15`), and `GATE-MKT-02`, `GATE-LOGI-01`, and `GATE-LOGI-02` to **M2** (`WP-21`), while `WP-10` (M0) owns the standalone `KA-AGG` arithmetic and tiny oracle batteries (`fquarry-verify::known_answers`) before `fquarry-market` (M1) or `fquarry-logistics` (M2) even exist!
- Under `§45.1` (*"A milestone is met when every gate it lists returns `Pass`"*), keeping M1 signed traces (`GATE-DISP-01`) and M2 FA-2 rail/yard replays (`GATE-LOGI-01`) inside M0-tagged gates creates an impossible circular M0 exit blocker.

Cleanly labeling each operational gate with its true delivery milestone (`GATE-DISP-01` = **M1** `WP-15`, `GATE-MKT-02` = **M2** `WP-21`, `GATE-LOGI-01` = **M2** `WP-21`, `GATE-LOGI-02` = **M2** `WP-21`) while explicitly routing their deterministic `KA-AGG-01/03/06/08/10/12/13/15` arithmetic and tiny integer-simplex controls to **M0 `WP-10` / `BD-021`** aligns `P3B`, `P8_lead.md`, and `§45.3` with zero circularity.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -467,9 +467,10 @@
 independence. Publish clustering and downgrade where effective coverage falls short. B4 §6.8, X4 §2.4,
 ADJ-X4-1, GATE-TWIN-05/06.
 
-**TARGET · GATE-DISP-01 (M0–M1).** Re-derive and mutate KA-AGG-10, KA-AGG-12 and KA-AGG-13 on the source basis
-(ADJ-X2-3). For KA-AGG-12, `(2d/35 mph + 0.5 h) × $110/h ÷ 24 st` at `d = 10/20/40 mi` gives
-$4.91/$7.53/$12.77 per payable st for the synthetic trip. KA-AGG-13 is `10/60 × 120 / 25 = $0.80/st`
+**TARGET · GATE-DISP-01 (M1, WP-15; M0 arithmetic fixtures in WP-10 / BD-021).** Freeze and mutate KA-AGG-10,
+KA-AGG-12 and KA-AGG-13 on the source basis at M0 (`WP-10`, ADJ-X2-3), then verify them through
+`fquarry-market::dispatch` at M1. For KA-AGG-12, `(2d/35 mph + 0.5 h) × $110/h ÷ 24 st` at `d = 10/20/40 mi`
+gives $4.91/$7.53/$12.77 per payable st for the synthetic trip. KA-AGG-13 is `10/60 × 120 / 25 = $0.80/st`
 gross wait cost. With a fixed-rate carrier and unchanged loads/terms its producer savings is $0. Re-price
 KA-AGG-10 from DR1:342 using 5M assumed payable st/yr × 40% arranged ÷ 25 st/load = 80,000 loads/yr.
 At 6 min/load and $110/truck-h, full capture gives $0.88M/yr. Add `0.2% × $100M = $0.20M/yr`
@@ -808,8 +809,9 @@
 on that aggregate loss. Report lower bound, actual power and stratum denominators. ADJ-X4-3 R7,
 ADJ-P-7, X4 §2.1, GATE-TWIN-DEC-01 for the different DFW cohort.
 
-**TARGET · GATE-MKT-02 (M0 known answers, M2 monitor).** On explicit payable short-ton assumptions,
-re-derive KA-AGG-01 from DR1:332: `18 + 120×1.40/25 = $24.72/st` and
+**TARGET · GATE-MKT-02 (M2, WP-21; M0 KA-AGG-01/03 arithmetic in WP-10 / BD-021).** On explicit payable
+short-ton assumptions, verify KA-AGG-01 and KA-AGG-03 at M0 (`WP-10`), then exercise them through
+`fquarry-market::commercial` at M2: KA-AGG-01 (DR1:332) gives `18 + 120×1.40/25 = $24.72/st` and
 `16 + 120×2.00/25 = $25.60/st` at the same use. Mutate source expiry and truck slot binding.
 For KA-AGG-03 (DR1:334), the year opens at `1.0M × ($20−$9) − $6M = $5M` modeled EBITDA.
 Reprice to `0.9M × ($21.60−$9) − $6M = $5.34M`, or $4.54M with a further $0.8M stranded shift
@@ -1057,8 +1059,9 @@
 
 ### 22.8 Gates and kills
 
-**TARGET · GATE-LOGI-01 (M0 arithmetic, M2 FA-2).** Freeze DR1 conditional scenarios on explicit payable
-short-ton assumptions. For KA-AGG-06 (DR1:337), reproduce source components
+**TARGET · GATE-LOGI-01 (M2, WP-21; M0 KA-AGG-06/08/15 arithmetic in WP-10 / BD-021).** Freeze DR1 conditional
+scenarios on explicit payable short-ton assumptions at M0 (`WP-10`), then close the FA-2 timed rail/barge/yard
+controls in `fquarry-logistics` at M2. For KA-AGG-06 (DR1:337), reproduce source components
 `12 + 1.20 + 8 + 3.20 + 6 = $30.40/st` versus `12 + 23 = $35/st` direct truck and $28/st local.
 Then cap the local source and verify rail takes only feasible residual. For KA-AGG-08 (DR1:340),
 `($26 − $12) − ($23 − $12) = +$3/st` on the assumed affiliate alternative at equal service and tax
@@ -1074,9 +1077,10 @@
 mile. Include a ship-to-yard replay under GATE-TWIN-05, with historically correct North Troy, Dallas and
 Frisco candidates and an alternate-feed removal/replacement test. ADJ-X6-5/6, B4 §§6.4, 6.8, P04-C02.
 
-**TARGET · GATE-LOGI-02 (M0 oracle, extend on solver admission).** Require 12/12 fixed tiny families
-covering signed balances, ties, capacity, co-products, storage, batch, shortage, scales, objective,
-infeasible routes, overflow and unbounded inputs. Compare exact integer solutions and checked costs.
+**TARGET · GATE-LOGI-02 (M2, WP-21; M0 tiny integer-simplex oracle in WP-10 / BD-021).** Run 12/12 fixed tiny
+oracle families at M0 (`WP-10`), then enforce full continuous/discrete solver certification at M2 on
+`fquarry-logistics` admission: signed balances, ties, capacity, co-products, storage, batch, shortage, scales,
+objective, infeasible routes, overflow and unbounded inputs. Compare exact integer solutions and checked costs.
 For dense scaling see `planning/brenner/deliverables/scripts/x4_b4_audit.py` §8
 (`rows × cols × 8 bytes`, approximately 5.1 GiB of dense coefficients for the 30-day FA-1 example).
 An admitted continuous sparse result requires `g≤10⁻⁴` ($100 at a $1M denominator) and a valid primal
```

## Rulings challenged

None. All adjudicated rulings in `ADJ_lead_X1-X8.md` (`ADJ-X1`–`ADJ-X8`, `ADJ-P-1`–`ADJ-P-12`) governing P2 and P3B held under independent recomputation (`python3 -I`) and cross-part verification.

## Checked and fine

Independently verified and found accurate without requiring edits:

- **Line-width and register hygiene:** 0 lines > 118 columns in both `P2.md` (920 lines) and `P3B.md` (1,194 lines); 0 duplicate IDs across all `PART-REGISTERS`; 0 undefined ID references in either file; crate placement respects the ≤ 12 main-crate M1 allowlist (`ADJ-P-1`).
- **Evidence anchors:** All 43 `E###` citations in `P2.md` and all 42 `E###` citations in `P3B.md` verified against `MOR_CASE.md` (including Verification Ledger statuses: `E018`, `E116`, `E118`, `E119`, `E190`, `E642`, `E675–E676`, `E679–E680`, `E700–E701`, `E714`, `E716–E721`, `E724–E726`, `E735`, `E740`, `E953–E954`, `E976`, `E1018`); all 7 `DR1` lines (`DR1:57–63`, `156`, `332`, `334`, `337`, `340`, `342`) match `deep-research-results-chatgpt.md`.
- **Arithmetic recomputed in `python3 -I`:** P2 §8.4 break-even `8,000/20,000 = 0.40`; §9.4 moisture `25×0.96 = 24 st`, `24×0.90718474 = 21.77243376 t`, ASP `$17 → $22/st`, matched `−$1/st`, contribution `$440k → $160k` (`−$280k`); §11.4 Brier `−0.56` vs `+0.24`, 14 looks `1 − 0.95^14 = 51.23%`; §11.7 DOT `n_eff` (`204.55–260.87` at M18, `272.73–347.83` at M24, `ceil = 47/mo`) and USGS 38-state `6.76/yr`; P3B §19.8 energy (`2.40` / `2.5263 kWh/dry st`, `$2,360/day`) and promotion OC (`0.8284` at `0.005`, `0.0014` at `0.05`); §20.1 ATRI `2×2.336/25 = $0.1869/st-mi`; §20.4 bridge formula (`42,750` vs FHWA `42,500 lb` at `N=3, L=9 ft`; `66,000` vs 23 CFR 658.17(e) `68,000 lb` at `N=4, L=36 ft`); §20.8 `1−0.05^(1/299) = 0.00997`, `KA-AGG-12` (`$4.91/$7.53/$12.77`), `KA-AGG-13` (`$0.80/st`), `KA-AGG-10` (`80,000` loads, `$0.88M+$0.20M−$0.60M = $0.48M/yr`, `2.5 yr` payback, `−$0.40M/yr` at 0 capture), `GATE-DISP-02` comparator (`238` / `197` eff. loads → `12.80`/`48.36` days); §21.4 lane-mile `2,268.44 st`, FA-1 ceilings (`$240k`/`$600k`/`$360k`/`$515,304`/`$864k`, `5.8824%` break-even, `−$420k` at 10% loss); §21.8 `GATE-MKT-01` `−$0.2667/st`, `KA-AGG-01` (`$24.72`/`$25.60`), `KA-AGG-03` (`$5.0M`/`$5.34M`/`$4.54M`), `KILL-MKT-8Q` `P(Bin(8,0.6) ≥ 6) = 0.3154`; §22.8 `KA-AGG-06` (`$30.40` vs `$35` vs `$28`), `KA-AGG-08` (`+$3/st`), `KA-AGG-15` (`750,000 st/yr`), and dense LP `~5.1 GiB` (`x4_b4_audit.py §8`).
- **Core epistemic architecture:** P2's separation of `World`/`Contract`/`Counterfactual` measurands, A0–A4 absence classes, `NoClaimFlags` ZST false-only codec, `RL-AGG-01..05` monitor-lane framing, and P3B's three-interface market architecture (`ADR-MKT-01`), competition-wall scope, and separate continuous/discrete solver optimality gaps (`ADR-LOGI-04`) are sound and well-anchored.
