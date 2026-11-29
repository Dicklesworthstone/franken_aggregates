# R1 plan review · cod_2 · P3A and P6B

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-cod_2-01 | P3A:§14 | correctness | major | Reconcile each reserve layer on its own basis and correct the exact fixture. |
| R1-cod_2-02 | P3A:§15 | correctness | major | Bind extraction to sourced dry solids and water and make blast applicability explicit. |
| R1-cod_2-03 | P3A:§16 | correctness | structural | Correct the LP oracle values and keep the open wash balance out of the physics gate. |
| R1-cod_2-04 | P3A:§§16–17 | seam | structural | Establish one-way parcel ownership and a replay-safe custody lifecycle. |
| R1-cod_2-05 | P3A:§18 | implementability | major | Bind qualification to the lot revision, project, use, date and evidence cut. |
| R1-cod_2-06 | P6B:§38, Appendix E | implementability | structural | Make endpoint failure representable without fake payloads or false coverage. |
| R1-cod_2-07 | P6B:§38, Appendix F | seam | structural | Enforce grants on actual artifact access and serialize disclosure review. |
| R1-cod_2-08 | P6B:§38 | correctness | major | Require field-level lineage and witnessed first-publication bounds. |
| R1-cod_2-09 | P6B:Appendix E | correctness | major | Preserve source tons and the unresolved statewide reconciliation. |
| R1-cod_2-10 | P6B:§38, Appendix F | implementability | major | Bind rider disposition to the exact workflow and admitted dependency bytes. |

## Changes

### R1-cod_2-01 — Keep bank debits on the bank basis and reconcile downstream layer equivalents

§14.4 declares four different mass bases while INV-DEP-1 directly subtracts bank mass from every layer. That double-counts losses when the physical extraction and expiry or yield revision touch the same parcel, and can misstate the layer-5 basis passed to §25 under ADJ-X7-7. The snapshot also has one formula while ADR-DEP-02 promises edge-level formulas. Resolve this by using one explicitly defined scenario convention, making edge contributions traceable to the same parcel and separating physical depletion from output-equivalent projections. The §14.5 summary screen additionally needs separate registrant-level resource and reserve denominators under §229.1303(b)(3). Regional pricing and freight basis are plan audit fields. [Item 1303](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1303) and [Item 1302](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1302), accessed 2026-11-28. Exact rational arithmetic in `python3 -I -c` yields 186.7828896 Mst. WP-10/BD-021 can check the arithmetic using the offline verifier before WP-14 ships the evaluator.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -51,6 +51,8 @@
 Saleable Product, and (7) Market-Absorbable Product (DR1:81–93, E279, B8 §6.5, IW-15). Track mineral title/lease
 expiry, royalty terms, permit polygon/depth/rate caps, setbacks, overburden stripping and haul-depth cost curves on
-separate masks so no ton is deducted twice. Every bridge edge declares `BridgeFormula::{AdditiveSequential,
-Multiplicative}` to eliminate the 4.6% formula ambiguity (E280, KA-AGG-14). Layer-5 economic revisions feed
+separate masks so no ton is deducted twice. Each transition records its loss-mask or rate provenance and input/output
+basis. The snapshot selects one `BridgeFormula` for percentage-based scenario losses. `AdditiveSequential` uses
+fractions of the same opening mass and requires disjoint loss masks. `Multiplicative` uses each stage's remaining
+mass as the denominator. Keep both conventions explicit (E280, KA-AGG-14). Layer-5 economic revisions feed
 prospective unit-of-production depletion and an ASC 360 impairment trigger scoped to the market graph (ADJ-X7-7).
 
@@ -107,5 +109,5 @@
     pub evidence_cut: EvidenceCutId, pub formula: BridgeFormula,
     pub price_basis: Vec<ReservePriceBasis>, pub layers: Vec<ReserveLayerEntry>,
-    pub owned_vs_leased_split: (Qty, Qty), pub material_property_10pct_flag: bool,
+    pub owned_vs_leased_split: (Qty, Qty), pub sk1300_summary_review: Option<Sk1300AuditReceiptRef>,
     pub no_claim: NoClaimFlags, // reserve_disclosure_claim = false, geotechnical_signoff = false
 }
@@ -125,7 +127,9 @@
 ### 14.5 Invariants and guards
 
-- **INV-DEP-1 (Independent rights, permit and extraction conservation).** Opening eligible bank dry mass + signed
-  geological/permit/economic revisions + acquisitions − extracted bank mass − expiries/divestitures = closing
-  eligible mass at every layer on a declared basis; no single setback or loss mask may be deducted twice (B8 §6.5).
+- **INV-DEP-1 (Independent rights, permit and extraction conservation).** Debit extracted bank dry mass once in
+  §15. Each layer reconciles opening + revisions + acquisitions − extraction equivalent − expiries/divestitures
+  on its own declared basis. Compute the extraction equivalent by applying the opening-cut layer projection to
+  the extracted portion of each still-eligible source parcel. Apply revised masks, yields and demand to the
+  remaining parcels and post the resulting difference as a signed revision. Keep §17 custody separate (B8 §6.5).
 - **INV-DEP-2 (Support-honest geology).** Sample-level assays retain sample support; projecting a sample onto a
   bench or facies domain attaches change-of-support uncertainty and never promotes `Inferred` rock into
@@ -139,4 +143,7 @@
   E487, E658), (3) owned-vs-leased split (E660), (4) the 10% individual-property summary materiality check
   (`§229.1303(b)(3)`, E666–E667), and (5) `NoClaimFlags` with `reserve_disclosure_claim = false` (IW-15, B8 §6.5).
+  Bind the check to the same registrant, fiscal year-end and qualified-person summary. Evaluate separate company
+  denominators for combined measured-and-indicated resources and combined reserves. A site-only snapshot has
+  unknown materiality when that perimeter is absent. Regional and freight bases are program audit fields.
 - **G-DEP-1 (Extraction admissibility guard).** Verifies active `MineralRightParcel`, valid `PermitEnvelopeRevision`
   covering polygon and depth, satisfied bench precedence, and `OperationEpisodeId` linkage before admitting any
@@ -175,6 +182,9 @@
   - **KA-AGG-14** (`DR1:89`, B5 Test 4): from 255.0 Mst gross in-place with sequential losses −10%, −8%, −5%, −4%,
     −3%, `BridgeFormula::AdditiveSequential` yields exactly `255.0 × 0.70 = 178.50 Mst` and
-    `BridgeFormula::Multiplicative` yields `255.0 × 0.90 × 0.92 × 0.95 × 0.96 × 0.97 = 186.7834368 Mst` (`186.78
-    Mst`, `73.25%`); omitting `formula` triggers `FQUARRY-REF-110`.
+    `BridgeFormula::Multiplicative` yields `255.0 × 0.90 × 0.92 × 0.95 × 0.96 × 0.97 = 186.7828896 Mst`
+    (`186.78 Mst`, `73.25%`). Omitting `formula` or reapplying a consumed mask triggers `FQUARRY-REF-110`.
+  - **Layer projection fixture:** extract 10 dry st from 100 bank dry st with opening saleable yield 80%. Debit
+    10 bank dry st and 8 saleable-equivalent dry st. Revise the remaining yield to 70% and verify that closing
+    saleable-equivalent mass is `80 − 8 − 9 = 63 dry st`, with §17 custody accounted for independently.
   - **KA-AGG-07** (`DR1:338`, B5 Test 4): overburden ratio `0.75 cy/st` × `$5.00/cy` = exactly `$3.75/st`.
   - **G-HALL-4-AGG & rights fixtures:** missing FY-end price basis or spec basis fires `FQUARRY-REF-111`; crossing
~~~

### R1-cod_2-02 — Make extraction inputs conserved and bind the governing instrument

§15 adds a clay quantity to the extracted bank mass while only one source debit is typed. If the clay is already inside that domain it can be counted twice. If it comes from a separate domain, that domain is never depleted. The event also has no water inputs even though §17 and INV-P9 conserve water separately. Bind every input to the debited revision and split its mass explicitly. Separately, §15's blanket federal applicability and OPEN-BLAST-1's statutory fallback are unsupported for non-coal aggregate quarries. Part 816 belongs to the surface coal mining regulatory chapter. Keep the hard-limit ruling ADJ-X5-6 and distinguish a synthetic reference instrument from a dated, documented local obligation as required by §23 and ADJ-X8-4. General state/local adoption remains [U]. [eCFR Chapter VII](https://www.ecfr.gov/current/title-30/chapter-VII) and [30 CFR §816.1](https://www.ecfr.gov/current/title-30/chapter-VII/subchapter-K/part-816/section-816.1).

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -224,7 +224,6 @@
 
-**FACT** Federal blast-vibration rules (30 CFR §816.67, E607–E610; widely adopted as state/local metro-fringe
-quarry constraints) cap peak particle velocity (PPV) at `1.25 in/s` (0–300 ft), `1.00 in/s` (301–5,000 ft) and
-`0.75 in/s` (>5,000 ft), with scaled-distance factors `Ds = 50 / 55 / 65` giving maximum explosive weight per
-8-ms delay `W = (D / Ds)²`; airblast is capped at `134 / 133 / 129 dB` peak (0.1 / 2 / 6 Hz flat) or `105 dBC`
-slow, and flyrock may not cross half the distance to the nearest dwelling or the permit boundary. **FACT** Across
+**FACT** Federal surface coal mining supplies a synthetic reference instrument (30 CFR Part 816, E607–E610).
+**DESIGN** Actual quarry applicability requires a dated jurisdictional or permit instrument under §23.
+
+**FACT** Across
 12 limestone-quarry blasts, uncalibrated Kuz–Ram over-predicted median fragment size `X50` by `32.6–39.9%` versus
@@ -242,3 +241,3 @@
 | Uncalibrated Kuz–Ram as transferable predictor (Tosun 2014, E612–E616) | KILL | Sealed generator family only. |
-| Hard 30 CFR §816.67 PPV / Ds / airblast / flyrock (E607–E610) | SURVIVE | Mandatory hard filter; never priced. |
+| Dated instrument limits on vibration, airblast and flyrock (ADJ-X5-6) | SURVIVE | Hard filter; never priced. |
 | Facies ROM sampling for unblasted S&G pits (B2 §6.2, FA-3) | SURVIVE | Direct dragline/dredge branch (M3). |
@@ -264,3 +263,3 @@
 **ADR-BLAST-03 · Record extraction, dilution, oversize rehandle and `stripping_phase_tag` in one ledger.** Every
-shot or pit-excavation event consumes its parent `DepositDomainRevision` bank mass exactly once, splits material
+shot or pit-excavation event debits each contributing deposit revision once and splits material
 into plant-ready ROM, oversize requiring hydraulic-breaker rehandling, and waste/overburden sent to a named spoil
@@ -298,4 +297,4 @@
     pub event_id: ExtractionEventId, pub domain_id: DepositDomainId, pub expected_head: RevisionId,
-    pub shot_id: Option<ShotId>, pub occurred_at: AggTime, pub bank_dry_st_consumed: Qty,
-    pub dilution_clay_dry_st: Qty, pub rom_parcel_id: ParcelId,
+    pub shot_id: Option<ShotId>, pub occurred_at: AggTime, pub source_debits: Vec<ExtractionSourceDebit>,
+    pub rom_parcel_id: ParcelId,
     pub oversize_parcel_id: Option<ParcelId>, pub waste_spoil_parcel_id: Option<ParcelId>,
@@ -305,2 +304,7 @@
 }
+pub enum ExtractionMaterialRole { HostRock, ClayDilution, Overburden }
+pub struct ExtractionSourceDebit {
+    pub domain_id: DepositDomainId, pub expected_revision: RevisionId,
+    pub bank_dry_st: Qty, pub bank_water_st: Qty, pub material_role: ExtractionMaterialRole,
+}
 pub trait ExtractionService {
@@ -313,6 +317,6 @@
 
-- **INV-BLAST-1 (Strict extraction mass balance).** For every `ExtractionEvent`, `bank_dry_st_consumed +
-  dilution_clay_dry_st == rom_dry_st + oversize_dry_st + waste_spoil_dry_st` on a dry-solids basis within
-  `max(0.001 kg, 1e-8 × largest term)` (INV-P9); parent reserve balance decrements once per domain effect key
-  (ADJ-X8-1).
+- **INV-BLAST-1 (Strict extraction mass balance).** Sum the unique source debits by dry solids and water, and
+  balance each sum against ROM, oversize and spoil plus any named water-only movement under INV-P9. A clay role
+  tags a subset of bank dry mass or a separately debited source. Verify all source revisions and §14 masks, then
+  commit all debits and parcel credits atomically under one domain effect key (§33, ADJ-X8-1).
 - **INV-BLAST-2 (Hard vibration, airblast and setback envelope).** No shot may execute in `Sim` or pass planning
@@ -325,2 +329,5 @@
   flyrock half-distance/permit-boundary rule, and §14 permit/setback mask before admitting a shot.
+  The certificate binds the §23 instrument revision, validity, applicable source domain and evidence cut. A coal
+  reference card can serve a synthetic fixture. Unverified actual-site applicability prevents an actionable
+  assessment (§23), including when site monitoring evidence is missing.
 - **G-BLAST-2 (Image-censoring fines guard).** Inspects `FragmentationEvidence` before ROM parcels feed T1
@@ -364,5 +371,6 @@
      submitting `OpticalOnlyCensored` without a fines sample triggers `FQUARRY-REF-816`.
-  3. *Extraction conservation & retry:* `bank_dry + dilution == rom + oversize + waste` to `≤ max(0.001 kg, 1e-8 ×
-     max term)`; duplicate `ExtractionEvent` retry hits domain-effect idempotency (§13) and decrements reserve
-     once; `KA-AGG-07` (`$3.75/st`) and PA DEP prior (`0.517 / 0.650 / 0.924 lb/st`) load cleanly as tagged priors.
+  3. *Extraction conservation & retry:* a synthetic event debits 100 bank dry st including 5 dry st of clay and
+     credits 90 dry st ROM, 8 dry st oversize and 2 dry st spoil. Balance source and destination water separately.
+     Move the clay to a second domain and require its debit in the same commit. Refuse a stale second revision
+     before any debit and replay an exact retry without another debit (§13). Verify KA-AGG-07 and the tagged PA prior.
 - **KILL-BLAST-FRAG.** If calibrated Swebrec/Kuz–Ram fragmentation models fail to beat empirical facies ROM priors
@@ -376,3 +384,3 @@
 |---|---|---|---|
-| OPEN-BLAST-1 | Mining lead | M2 | Site `(k, β)` needs seismograph logs; else statutory `Ds = 50/55/65`. |
+| OPEN-BLAST-1 | Mining lead | M2 | Unknown instrument or site evidence holds affected real-site decisions. |
 | OPEN-BLAST-2 | Plant lead | M2 | Powder-factor→fines stays prior range; image-only ROM refused for fines. |
@@ -1145,3 +1153,3 @@
 ADR-BLAST-03 | Single extraction ledger for dilution, oversize rehandle and stripping phase | §15.3
-INV-BLAST-1 | Bank dry mass + clay dilution equals ROM + oversize + waste once per effect | §15.5
+INV-BLAST-1 | Typed source debits balance every dry-solids and water credit once per effect | §15.5
 INV-BLAST-2 | Hard PPV/Ds, airblast and flyrock limits enforced on every shot proposal | §15.5
@@ -1155,3 +1163,3 @@
 KILL-BLAST-FRAG | Fall back to empirical facies ROM envelopes if parametric blasting fails | §15.8
-OPEN-BLAST-1 | Site seismograph (k, beta) PPV attenuation (fail-closed: statutory Ds=50/55/65) | §15.9
+OPEN-BLAST-1 | Dated blast instrument and site monitoring evidence (fail-closed: actual-site decision held) | §15.9
 OPEN-BLAST-2 | Powder-factor-to-ROM-fines transfer (fail-closed: prior ranges, no optical tail) | §15.9
~~~

### R1-cod_2-03 — Use net Case D/E oracle values and treat the wash fixture as an open balance

Both advertised objectives can pass an erroneous implementation that drops part of the fixture's costs. The exact Fraction enumerator in `planning/brenner/deliverables/scripts/x5_b2_audit.py` subtracts feed and disposal from sales. It produces $4,631,310.68 in D and $4,500,000.00 in E, with the printed hour duals unchanged. The same script reports positive unaccounted water of 21.12 and 52.44 m³/h for the two FA-3 recipes. A standalone LP arithmetic witness can reproduce the wash-day duals, while promotion in WP-25 requires metered or explicitly modeled closure. WP-10/BD-021 own the M0 offline fixture rerun. WP-14/BD-031 own production LP parity at M1, and WP-23 owns T1 admission at M2 under ADJ-X1-6 and ADJ-P-12.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -598,7 +598,9 @@
 ### 16.8 Gates and kills
 
-- **TARGET · GATE-PLANT-01 (M0, deterministic physics, LP & refuter controls).** Verified via `B2_refuters.py`,
-  `x5_b2_audit.py` and `b1_whiten_circuit_test.py` (`≤ 1e-7` LP residual, `≤ $0.01/h` and `$0.01/dry st`
-  finite-difference check, dry/water closure `≤ max(0.001 kg, 1e-8 × max term)`):
+- **TARGET · GATE-PLANT-01 (M0 oracle fixtures; M1 T0 and campaign parity).** WP-10/BD-021 run the M0 controls
+  offline. WP-14/BD-031 require parity for the production T0 and campaign path at M1. Whiten product admission
+  remains in WP-23 at M2 and wash admission in WP-25 at M3. Use `B2_refuters.py`, `x5_b2_audit.py` and
+  `b1_whiten_circuit_test.py` for the corresponding fixtures. The fixture LP checks `≤ 1e-7` residual and
+  finite differences within $0.01/h or $0.01/dry st of the dual. Open physical balances fail closure.
   1. *R2 §2.17 LP Cases A–C + X5 Cases D–E (ADJ-X5-4):*
 
@@ -608,12 +610,16 @@
 | B | 300/250/300/300 | 786.41/1213.59 | 5,156,796.12 | 1,763.5922 | `κ_p=5.4320`, `μ_p=6.5680` |
 | C | unconstrained | 2000.00/0.00 | 5,700,000.00 | 2,850.0000 | `κ=0`, `μ_j=c_j` |
-| D | 300/250/300/50 | 786.41/1213.59 | 5,051,699.03 | 1,712.6214 | 105.1k ovfl; `μ_b=−1`, `κ_b=5`, `κ_p=3.1869` |
-| E | 400/250/50/300 | 2000.00/0.00 | 5,500,000.00 | `0 / 1,950` | 100k ovfl; `μ_s=−2`, `κ_s=12` (degenerate) |
+| D | 300/250/300/50 | 786.41/1213.59 | 4,631,310.68 | 1,712.6214 | 105.1k ovfl; `μ_b=−1`, `κ_b=5`, `κ_p=3.1869` |
+| E | 400/250/50/300 | 2000.00/0.00 | 4,500,000.00 | `π⁺=0, π⁻=1950` | 100k ovfl; `μ_s=−2`, `κ_s=12` (degenerate) |
 
   2. *KA-AGG-02, KA-AGG-05 & refuters:* reproduce `$1.13M / $0.92M` screenings drag (`KA-AGG-02`), `36,000 st/yr`
      screen cap (`KA-AGG-05`), wet/dry rank flip (`$960/$920` → `$840/$900/h`), arrival-order `80 vs 0 dry st`
      shipment, rank-1 split refusal, Whiten bypass closure (`≤ 1e-12` rel vs dense; trapped class triggers
-     `FQUARRY-REF-831`), and FA-3 wash-day duals (`$4,704` with `π_H = $428/h, π_water = $3.20/m³`; `$4,222.50`
-     with `π_H = $0/h, π_water = $6.7667/m³, π_pond = $17.8333/dry st`) on closed water balances.
+     `FQUARRY-REF-831`). Mutate overflow cost in Cases D and E and verify that the net objective responds.
+  3. *FA-3 LP arithmetic and negative water control:* reproduce `$4,704` with `π_H = $428/h, π_water = $3.20/m³`
+     and `$4,222.50` with `π_H = $0/h, π_water = $6.7667/m³, π_pond = $17.8333/dry st`. The recipe fixture
+     leaves 21.12 and 52.44 m³/h unaccounted for, respectively in Selective and Recovery mode (`x5_b2_audit.py` §2).
+     Require refusal of both open balances. WP-25 supplies a separate mode-by-mode water closure fixture before
+     FA-3 admission, with every stream and state change declared and no residual sink.
 - **TARGET · GATE-PLANT-02 (M1, wedge T0 trace, predictive coverage & microbenchmark).** Close the signed M1
   `Analog-Limestone-01` 4-SKU T0 trace (ADJ-X2-1); freeze a 90% joint predictive slate region achieving `170–190`
@@ -1175,5 +1181,5 @@
 KA-AGG-02 | Co-product slate screenings drag $1.20M -> $1.13M / $0.92M (DR1:333) | §16.8
 KA-AGG-05 | Plant bottleneck +80 tph capped at +20 tph = 36,000 st/yr (DR1:336) | §16.8
-GATE-PLANT-01 | M0 R2 LP Cases A-E, KA-AGG-02/05, Whiten bypass, FA-3 wash and refuters | §16.8
+GATE-PLANT-01 | M0 oracle fixtures and M1 T0/LP parity, including overflow and open-wash negatives | §16.8
 GATE-PLANT-02 | M1 wedge T0 trace, 90% coverage [170,190]/200 and 12-P-core CPU benchmark | §16.8
 GATE-PLANT-03 | M2 FA-1 / M3 FA-3 promotion <= 1/100 misses per archetype + paired regret/CPU | §16.8
~~~

### R1-cod_2-04 — Give Tally a one-way parcel dependency and explicit transfer evidence

The `MaterialParcel` type in Tally embeds plant-local `StreamComposition`, and its custody event depends on a plant-local stripping tag. Plant already consumes Tally lot state, and §46 WP-14 depends on WP-13. This creates a Rust package cycle under the fixed ADJ-P-1 crate cap. Move shared, inert record types to the existing core contract, leaving algorithms with their owners. The §17 custody tuple also has to survive §20 dispatch and §25 accounting after a retry. In particular an internal conveyor or unweighed ROM movement cannot truthfully synthesize a scale reading. Keep the field under ADJ-X5-7 using a typed absence and preserve the exact parcel movements and release receipts. This also makes the 60-st retry proof in BD-028/BD-041 test the business effect under §33 instead of only replaying a request ID.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -493,5 +493,8 @@
 `fquarry-wash` at M3 per ADJ-P-1). Consumes `ClaimRecord`, `Qty`, `AggTime`, `Money` and `UnitRate` from
 `fquarry-core` (§§8–9), asset availability from §19 (`WorkWindow`), lot stock from §17 and spec gates from §18.
-Persisted records are `ProcessRegime`, `JointSlate`, `CampaignPlan`, `CampaignDualCertificate` and `WashPondState`.
+Put `SizeGridSpec`, `ConditioningStage`, `StreamComposition` and the §15 `StrippingPhaseTag` in
+`fquarry-core::contract`. `fquarry-tally` can persist and decode parcel state through that contract with no
+plant dependency. Plant alone evaluates transformations. Persist `ProcessRegime`, `JointSlate`, `CampaignPlan`,
+`CampaignDualCertificate` and `WashPondState`.
 
 ```rust
@@ -764,6 +767,10 @@
     pub effect_key: DomainEffectKey, pub occurred_at: AggTime,
     pub from_node: CustodyNodeId, pub to_node: CustodyNodeId,
+    pub source_parcels: Vec<ParcelRevisionRef>, pub destination_parcels: Vec<ParcelId>,
+    pub site_id: SiteId, pub operation_episode_id: Option<OperationEpisodeId>,
     pub lot_id: LotId, pub origin_entity_id: LegalEntityId,
-    pub as_weighed_wet_st: Qty, pub moisture_claim: ClaimId, pub reconciled_dry_st: ClaimRecord,
+    pub approval_revision_id: Option<ApprovalRevisionId>, pub release_receipt: Option<Digest>,
+    pub as_weighed_wet_st: MeasuredOrAbsent<Qty>, pub moisture_claim: ClaimId,
+    pub reconciled_dry_st: ClaimRecord,
     pub stripping_phase_tag: StrippingPhaseTag, pub normal_capacity_hours: f64,
     pub actual_hours: f64, pub end_use_class: Option<EndUseClass>, pub ticket_ref: Option<ScaleTicketId>,
@@ -789,7 +796,11 @@
   outflow − transfers − disposal = closing` on dry solids and water independently (`≤ max(0.001 kg, 1e-8 × max
   term)`), with `I ≥ 0`; no adjustment may be inserted as a silent plug to clear a residual (INV-P9, ADJ-X5-3).
-- **INV-TALLY-2 (Single consumption across reservation, custody and settlement).** A reservation and its subsequent
-  shipment share one `DomainEffectKey` and debit physical stock exactly once; internal transfers never book as
-  external sales (ADJ-X8-1).
+- **INV-TALLY-2 (Single consumption across reservation, custody and settlement).** Reserve against free stock.
+  On fulfillment, atomically settle the corresponding reserved amount, debit source parcels and credit the
+  destination, with one durable custody event per business effect. Settlement reads custody and applies no stock
+  debit. The common `DomainEffectKey` links distinct lifecycle states. Exact retries return committed receipts.
+  Different payloads attempting an already committed transition conflict (§§13, 33, ADJ-X8-1). Internal transfers
+  never book as external sales. Unweighed legs carry a typed absence for the scale reading. §20 and §25 refuse
+  any scale-based action that needs that absent observation.
 - **INV-TALLY-3 (Identifiable attribution only).** Bias attribution requires full-rank observable Jacobian, posterior
   bias correlation `|corr| ≤ 0.8` and reported `MDB` power; rank-deficient or low-power closures emit bounds or
@@ -813,5 +824,5 @@
 | FQUARRY-REF-850 | 6 | Ticket/belt gap, void, wrong SKU or circular | `fquarry tally audit-tickets --batch ID` |
 | FQUARRY-REF-851 | 4 | Rank deficit, `abs(corr)>0.8` or low MDB | `fquarry evidence rank-measurements --site ID` |
-| FQUARRY-REF-852 | 6 | Gross-error `χ²` or `I≥0` fail (`Conflicted`) | `fquarry inventory inspect-conflict --id ID` |
+| FQUARRY-REF-852 | 6 | Gross-error or constrained fit fails | `fquarry inventory inspect-conflict --conflict ID` |
 | FQUARRY-REF-853 | 3 | Within-noise survey or datum/base mismatch | `fquarry inventory survey-check --survey ID` |
 
@@ -843,5 +854,7 @@
      reference-row lift, moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`), empty-pile `I ≥ 0`
      constrained fit blocking `−491.78 dry st`, shared-bias `ρ = 2/3` joint `χ² = 12.250 (p = 0.0022)` rejection,
-     60-st reservation+shipment single debit (ADJ-X8-1), and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`).
+     and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill it, replay after
+     lost acknowledgement and then settle. Require 40 dry st remaining and one custody event. A stale second
+     reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
   2. *Monte-Carlo calibration & negative control (M1, E226, L12):* across `≥ 200` independent replicates of seeded
      belt-scale drift (+4%) and moisture/density bias, require `85–95%` empirical 90% CI coverage (kill band
~~~

### R1-cod_2-05 — Make lot release a decision on the actual project and shipment cut

ADR-QUAL-01 says the evidence must cover ship time and retain project-level testing. INV-QUAL-1 then accepts only `Qualified`, so a valid conditional approval can never be satisfied. The service and CLI have no project, intended ship time or lot revision. §16's lot allocation and §20's fulfillment (which already calls for actual use/window) therefore cannot share a stable result or handle an expiry/suspension between reserve and loading. Make a release decision inspect exact scope and cited sample lineage and carry it to the §33 commit predicate. The existing standards edition and three-valued guard stay in place. Specify that metrology and lot uncertainty inform the internal risk rule while the applicable criterion and project decide the acceptance protocol. [TxDOT Material Producer List](https://www.txdot.gov/business/resources/materials/material-producer-list.html), accessed 2026-11-28.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -934,7 +934,9 @@
 one crate `fquarry-materials` from M1 (ADJ-P-1, ADJ-X5-7). Model DOT authorization as an effective-dated state
 machine `ApprovalRevision` on `(SiteId, BenchOrDomain, ProductUse, DotAuthority, Program)` with states
-`{Qualified, ConditionalProjectTest, Suspended, Expired, EnvironmentalClearedOnly}` (IW-07). A lot releases to a
-governed use only when BOTH (1) an unexpired, unsuspended `ApprovalRevision` covers the source/program/use at
-ship time AND (2) lot-level assay claims satisfy every required criterion (including `*`-flagged project tests).
+`{Qualified, ConditionalProjectTest, Suspended, Expired, EnvironmentalClearedOnly, DirectoryOnly}` (IW-07). A lot
+releases to a governed use when an effective approval covers the requested site, source, program and use at ship
+time, and lot-level evidence satisfies all applicable criteria. `ConditionalProjectTest` additionally requires the
+matching project, spec revision, lot sampling evidence and each required project test or acceptance receipt.
+Re-run against actual ship time and current hold/approval epoch at fulfillment (§§20, 33).
 Trap non-APL catalogues (ADOT clearance, KYTC Source Book) as `EnvironmentalClearedOnly` / `DirectoryOnly`, never
 `Qualified` (`FQUARRY-REF-116`).
@@ -978,6 +980,9 @@
 redistributing copyrighted ASTM text) keyed by `(method, edition, statistic_basis, level_range)` with nonnegative
 `s_R² − s_r²` and lab-level bias terms. Evaluate specifications with three-valued `SpecCheckOutcome::{Pass, Fail,
-Indeterminate}`: return `Indeterminate` (`FQUARRY-REF-871`) whenever `|x − limit| < 1.96 s_R` or a required
-criterion is absent (e.g., WSDOT `PS-B-344` missing Sand Equivalent). File upstream ask **UA-FSIM-1** for a native
+Indeterminate}`: return `Indeterminate` (`FQUARRY-REF-871`) when required evidence is absent or an internal guard
+band overlaps a limit.
+Take the acceptance protocol from the exact spec/edition and project record. Use `1.96 s_R` only in a registered
+internal screening rule supported by that method's precision data. Model lot sampling uncertainty separately.
+A missing Sand Equivalent remains indeterminate (`PS-B-344`). File upstream ask **UA-FSIM-1** for a native
 `method-precision-v1` profile and `AggregateTestContext` in FrankenSim `matdb`.
 
@@ -1024,6 +1029,11 @@
     pub licence_tier: LicenceTier,
 }
+pub struct QualificationRequest {
+    pub lot: LotId, pub lot_revision: RevisionId, pub spec: ProductSpecId, pub spec_revision: RevisionId,
+    pub product_use: ProductUseId, pub project: Option<CustomerProjectId>,
+    pub ship_at: AggTime, pub evidence_cut: EvidenceCutId,
+}
 pub trait QualificationService {
-    fn evaluate_use(&self, lot: LotId, spec: ProductSpecId, cut: EvidenceCutId) -> Result<SpecCheckOutcome, Refusal>;
+    fn evaluate_use(&self, req: QualificationRequest) -> Result<QualificationReceipt, Refusal>;
     fn preview_blend(&self, inputs: &[(LotId, Qty)], spec: ProductSpecId) -> Result<BlendPreview, Refusal>;
 }
@@ -1032,8 +1042,8 @@
 ### 18.5 Invariants and guards
 
-- **INV-QUAL-1 (Dual source-and-lot gate).** No lot releases to a governed use without BOTH an active `Qualified`
-  `ApprovalRevision` on the exact `(issuer, program, use, valid_interval)` AND passing lot assays covering every
-  required criterion and `*`-flagged project test; `EnvironmentalClearedOnly` / `DirectoryOnly` / `Expired` never
-  pass (INV-P6, E289, E701, E889).
+- **INV-QUAL-1 (Dual source-and-lot gate).** A `QualificationReceipt` binds request, outcome, `ApprovalRevision`,
+  cited assay/acceptance revisions and the earliest expiry. Only `Pass` on the exact dated use can be reserved.
+  Accept active `Qualified` and successfully discharged `ConditionalProjectTest` under ADR-QUAL-01. Recheck the
+  receipt and scoped epochs in §33 before §20 releases stock (INV-P6, E289, E701, E889).
 - **INV-QUAL-2 (Non-additive & physical-basis integrity).** Every blend preview enforces `AdditivityRule`:
   non-additive properties refuse averaging (`FQUARRY-REF-115`), `G_sb,SSD` uses `M_SSD` and obeys
@@ -1063,5 +1073,5 @@
 | FQUARRY-REF-210 | 3 | `aggdb`/`matdb` promoted above `Estimated` (§37) | `fquarry quality evaluate-use --lot ID` |
 | FQUARRY-REF-870 | 3 | Approval expired, suspended, wrong program/absent | `fquarry approvals inspect --site ID` |
-| FQUARRY-REF-871 | 4 | `Indeterminate` (`<1.96 s_R`) or no `*` | `fquarry evidence rank-measurements --site ID` |
+| FQUARRY-REF-871 | 4 | Missing criterion/project test or indeterminate margin | See criterion-specific next action. |
 | FQUARRY-REF-872 | 3 | Card missing program, table, column, edition/`*` | `fquarry aggdb compile-pack --validate` |
 | FQUARRY-REF-873 | 3 | Mixed profile, v2+ `constitutive`, parity fail | `fquarry aggdb compile-pack --check-parity` |
@@ -1070,5 +1080,5 @@
 
 ```text
-fquarry quality evaluate-use --lot ID --spec ID --cut DIGEST --json
+fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME [--project ID] --cut DIGEST --json
 fquarry quality preview-blend --lots ID:QTY,... --spec ID --json
 fquarry approvals list-eligible --spec ID --authority ID --as-of TIME --json
@@ -1079,5 +1089,5 @@
 
 **DESIGN** Envelopes return `SpecCheckOutcome`, `ApprovalRevision` lineage and expiry clocks, per-criterion
-margins vs `1.96 s_R`, `NoClaimFlags` and `next_actions` (e.g., run lab re-test on borderline criterion, route
+margins under the registered criterion rule, `NoClaimFlags` and `next_actions` (e.g., request a project assay, route
 held lot to lower commercial use, or refresh DOT snapshot). In `Sim`, agents route lots, purchase lab assays and
 place holds inside the single §33 hold cell; `Replay` replays historical lot releases; `Shadow` ingests tenant
@@ -1098,4 +1108,7 @@
      and fires `FQUARRY-REF-872` when `agency_catalog_program` is omitted; ADOT environmental clearance and KYTC
      Source Book fire `FQUARRY-REF-116` if mapped to `Qualified`; `KA-AGG-04` reproduces `$3.20M − $1.58M = $1.62M`.
+  3. *Shipment cut:* a conditional-source lot passes with the matching project assay. The same assay on an
+     unrelated project, blended lot revision or missing criterion cannot release it. A suspension effective
+     between planning and fulfillment holds the lot in §33 even if the earlier LP receipt was valid.
 - **TARGET · GATE-MATDB-01 (M0–M1, `aggdb` dual-pack compiler parity, ADJ-X1-1).** Before any bulk authoring,
   compile one lawful positive v3 `material-tsv-v1` pack (e.g., TxDOT `0713409/018`) and one separate v1
@@ -1216,5 +1229,5 @@
 FQUARRY-REF-116 | Cross-method/false-friend swap or non-APL treated as approval, exit 3 | §18.6
 FQUARRY-REF-870 | Source approval expired, suspended, wrong program or absent, exit 3 | §18.6
-FQUARRY-REF-871 | SpecCheck Indeterminate (abs(x-limit) < 1.96 s_R) or missing '*' test, exit 4 | §18.6
+FQUARRY-REF-871 | SpecCheck indeterminate, including absent criterion or project test, exit 4 | §18.6
 FQUARRY-REF-872 | Catalogue card missing program, table, column, edition or '*' flag, exit 3 | §18.6
 FQUARRY-REF-873 | aggdb mixed profile, v2+ constitutive-v1, parity or licence failure, exit 3 | §18.6
~~~

### R1-cod_2-06 — Record endpoint attempts independently of admitted source payloads

An unavailable endpoint cannot supply a content hash, payload URI and validated schema. The current required fields and GATE-DATA-02 make an honest 404 or no-response timeout impossible to store without invented values. Appendix E also conflates groups and concrete endpoints: one QC or BC row has multiple tiers, and §38.8 labels PEDP EJScreen under a T2/T3 group while the endpoint row is T3. Expand catalog group labels into concrete identities before capture and separate receipt coverage from usable-vintage coverage. This gives WP-08/BD-018 an executable exit and lets WP-09 report pending without rewriting its expected roster. Keep the ADJ-X2-4 three statuses and carry thin snapshot references across the ADJ-P-1 wire closure. The typed data-contract objects stay outside the wire crate (§35 INV-SUB-1).

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -200,5 +200,7 @@
 `asupersync` types) and cross-closure envelopes (`FMT-CORPUS-1`) live in `fquarry-wire`. Mirror execution,
 quarantine parsing, differencing audits, and corpus compilation live in `ingest/` (`fquarry-mirror`,
-`fquarry-ingest`).
+`fquarry-ingest`). In the wire manifest, a `CompiledSourceRef` is a thin source, vintage and digest tuple.
+Consumers verify the referenced source and grant manifests before decoding domain records. Wire types use
+std and serde only, under §35 INV-SUB-1.
 
 ```rust
@@ -260,5 +262,5 @@
     pub canonical_url: String,             // Verified endpoint; never ad-hoc mirror
     pub publisher: String,
-    pub status: EndpointStatus,            // Live | ArchivedSubstitute | Unavailable (ADJ-X2-4)
+    pub snapshot_receipt: Digest,         // DataSourceRecord exists only for admitted snapshots
     pub valid_range: (AggTime, AggTime),   // Validity interval (ADJ-X6-1)
     pub first_available_utc: Option<i64>,  // Witnessed availability bound; None => retrospective only
@@ -280,7 +282,16 @@
 // DESIGN — ingest-closure receipts & cross-closure manifest (FMT-CORPUS-1 in fquarry-wire)
 pub struct MirrorReceipt {
-    pub source_id: String, pub status: EndpointStatus, pub retrieved_utc: i64, pub http_status: u16,
-    pub body_canary_ok: bool, pub schema_ok: bool, pub raw_bytes: u64,
+    pub source_id: String, pub requested_url: String, pub attempted_utc: i64,
+    pub http_status: Option<u16>, pub outcome: MirrorOutcome,
+}
+pub enum MirrorOutcome {
+    Live(AdmittedSnapshot),
+    ArchivedSubstitute { original_failure: MirrorFailure, archive: AdmittedSnapshot },
+    Unavailable { reason: MirrorFailure },
+}
+pub struct AdmittedSnapshot {
+    pub retrieved_url: String, pub retrieved_utc: i64, pub raw_bytes: u64,
     pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32], pub cas_uri: String,
+    pub canary_receipt: Digest, pub schema_receipt: Digest,
 }
 pub struct QuarantineReport {
@@ -295,5 +306,6 @@
 pub struct ValidationCorpusManifest {      // FMT-CORPUS-1
     pub corpus_id: String, pub tier: CorpusTier, pub synthetic: bool, // false required in real gates
-    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: [u8; 32],
+    pub sources: Vec<CompiledSourceRef>, pub licence_manifest_sha256: [u8; 32],
+    pub notice_bundle_sha256: [u8; 32],
     pub calibration_sources: Vec<String>, pub holdout_sources: Vec<String>,
     pub compiled_geo_digests: Vec<[u8; 32]>, // FMT-GEO-1 oracle/native artifacts
@@ -415,5 +427,6 @@
 | `doj_ftc.cis` | 14 DOJ/FTC/NAAG complaints & CIS filings (`1999–2026`) | `Live` (DOJ index 403; direct docs live) | `T1` | Historical market fixtures (`E783–E794`); direct document URLs pinned |
 | `net.ntad_usace` | NTAD rail (`302,774` links) & STAA road (`478,999`), USACE `Docks`, `FAF5.7.1` + `FAF6`, `TCEQ APO`, `NC DEMLR` | `Live` (`HIFLD`/`FHWA` `Unavailable`) | `T1`/`T3` | Zero ODbL; body canary defeats JSON `404` & HTML `SERVER ERROR`; dual FAF vintage (E769, E795–E807, E874, E916, E937) |
-| `archive.at_risk` | `PEDP EJScreen` 2024 mirror, `CA DMR All Mines` (CC BY), `CGS MS 52` (T3), `TOARC 2024` (T3) | `ArchivedSubstitute` (`epa.gov/ejscreen` 404) / `Live` | `T2`/`T3` | `FactsOnlyNoRawExport` on `CGS MS 52` & `TOARC`; `PRC §2207(g)` & `TOARC` confidentiality rules attached (E767, E846–E849, E881–E885) |
+| `epa.ejscreen_pedp` | PEDP 2024 EJScreen | `ArchivedSubstitute` | `T3` | Pin archive bytes (E767). |
+| At-risk state and Canadian feeds | See E.3–E.4 | Per endpoint | Per endpoint | Use the exact E.3–E.4 terms. |
 
 **Minimum Validation Corpora (`MVC-0`, `MVC-1`, `MVC-2`, DESIGN; aligned with `P4.md` `ADR-TWIN-05`):**
@@ -443,9 +456,16 @@
 |---|---|---|---|---|
 | `GATE-DATA-01` | Gate (Compliance) | Deterministic (`P(pass\|H_true) = 1.000`, `P(pass\|H_alt) = 0.000`): 0 `T4Banned` ingests; 0 unattributed `T2` exports (incl. Overture Places multi-licence); 0 raw `T3` exports; 0 `< 3`-operation or joint-release subtraction leaks (`90 - 35 - 25 = 30` fixture, `P04-C08`); 0 residual PII tokens; 100% refusal on planted negatives (ODbL merge `251`, CA differencing `252`, missing notice `253`, zero-coerced `W` cell `254`, HTTP 200 `SERVER ERROR` canary `255`, synthetic-in-real-gate `259`, PA `"Total Recycling Corp"` preservation & row drop `261`, missing/tampered CAS `267`, USGS↔MSHA holdout `270`, private rival price `701`). | Blocks M0 exit and every PR until 100% green. | M0 (every PR) |
-| `GATE-DATA-02` | Gate (Mirror) | Deterministic: 100% of `registries/m0_week1_mirror.toml` priority sources carry `fquarry-mirror` receipts with `EndpointStatus` (`Live`, `ArchivedSubstitute`, or `Unavailable`), `content_sha256`, `terms_sha256`, `schema_ok`, `body_canary_ok`, and shared SEC `≤ 10 req/s` multi-worker test passing; 0 silent stand-ins (`ADJ-X2-4`, `P04-C09`). | Blocks M0 calibration start; missing route must be logged `Unavailable` or archived, never substituted silently. | M0 Week 2 |
+| `GATE-DATA-02` | Mirror | Attempt receipt for each pinned endpoint. | Hold affected lanes. | M0 |
 | `GATE-DATA-03` | Gate (Corpus) | Deterministic: `MVC-0` compiles inside `≤ 2` `ingest/` crates with `rows_dropped == 0` (`261`), `FMT-NOTICE-1` verified, ancestor-disjoint splits verified (`270`), day-1 `RL-AGG-01..05` snapshot roster active (`GATE-FCST-01`), and one bounded oracle-lane `FMT-GEO-1` case compiled and read back (`GATE-GEO-04`, `ADJ-X1-7`). | Fix failing parser, dialect, or oracle digest; never bypass quarantine. | M0–M1 |
 | `GATE-LIC-01` | Gate (Rider) | Deterministic per actual build, export, and evaluation workflow (`ADJ-P-9`): `xtask check-licences` verifies pinned `LICENSE` SHA-256 (`32a82e0a5754e72e…`) on every consumed Franken-suite crate (ignoring `Cargo.toml` SPDX) and confirms every active workflow has an admitted `RiderDisposition` (`FMT-RIDER-1`); planted Restricted-Party-hosted evaluation run refuses `FQUARRY-REF-269` (exit 7) while `OPEN-LIC-1` is open. | Blocks any external distribution or Restricted-Party-hosted evaluation run; local scripted/deterministic benchmarks proceed under ordinary licence compliance. | M0 (every PR / release) |
 | `KILL-DATA-LIC` | Kill | Any `T4Banned` (ODbL, paid, competitor private), raw `T3`, or joint-release confidentiality/differencing leak detected in a compiled corpus or export. | Immediately quarantine and tombstone `DataSourceRecord`, revoke/scrub derived artifacts preserving the audit trail, and revert to `T1` `NTAD`/`TIGER`/`3DEP` + anonymized analog inputs (`X2 #105`). | Continuous |
 | `KILL-DATA-EROSION` | Kill | `≥ 2` `MVC-0` core feeds (`MSHA`, `USGS`, `DOT` lettings, or `VA`/`PA`/`OK` returns) go `Unavailable` or freeze across two consecutive release cycles. | Lock Week-1 CAS mirror as immutable baseline, switch affected lanes to archived retrospective mode with changed claim labels (`HindcastOnly`/`ModelledUncalibrated`), and never backfill silently (`X2 #105`). | M0–M4 |
+
+**GATE-DATA-02 controls (M0 Week 2, WP-08/BD-018).** Freeze the concrete endpoint roster before capture.
+Require attempt receipts for all roster entries. For admitted payloads verify CAS, terms, body canary and schema.
+Report attempt coverage and usable-vintage coverage separately. Exercise a live feed, checked archive substitute,
+no-response timeout and HTTP 200 soft failure. An unavailable attempt carries no admitted payload and contributes
+no calibration row. A missing required series holds its calibration or resolver target pending. Verify the shared
+SEC multi-worker budget and the no-stand-in negative (ADJ-X2-4, P04-C09).
 
 - **Bets (HYPOTHESIS):**
@@ -503,4 +523,9 @@
 
 **Binding tier rules on `registries/sources.toml` (`FMT-DATASRC-1`):** (1) One `source_id`, one `LicenceTier`.
+Multi-endpoint catalog and priority rows are display groups. Before scheduling, resolve each to endpoint IDs with
+one publisher, terms receipt, parser and cadence each. Persist the resolved roster in `m0_week1_mirror.toml`.
+Display labels such as `Partial`, `Maint` and `[U]` carry separate coverage annotations. A failed or unverified
+capture is `Unavailable` until bytes pass admission. A banned source can be listed without scheduling a fetch.
+
 (2) `T1PublicDomain` applies only to verified U.S. federal works (`17 U.S.C. §105`) with no third-party rights or
 explicit `CC0` — never inferred from `.gov` (private SEC filings stay `T3`, `P04-C06`). (3) Any state record
~~~

### R1-cod_2-07 — Check access and release on the artifact actually being used

ADR-DATA-01 promises recipient and purpose grants, but `LicenceSet` persists only tier labels and notices. ADR-DATA-02 exposes a read-only mirror mount while F.2 confines raw T3 originals to the mirror account. Filesystem read-only protects integrity and still permits direct copying. The §38.7 export verb can emit a candidate before §33's named human review, and two concurrent candidates can pass against the same history and jointly disclose an operation. Carry grant provenance and check it on every allowed read and onward use. Pin the proposed export, the eligible recipient and the disclosure ledger head in the human approval. The deterministic gate reports registered fixture counts. Its current 1.000/0.000 probabilities have no defined production population. The review rule applies to derived artifacts and to ODbL cases if the optional sidecar is ever admitted. ODbL §§4.3–4.6 govern attribution on a public Produced Work and share-alike/access on its underlying Derivative Database. [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/index.html), accessed 2026-11-28.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -89,5 +89,6 @@
   `LicenceTier` (`T1PublicDomain`, `T2OpenAttribution`, `T3IsolatedOrFactsOnly`, `T4Banned`), a `terms_url` and
   `terms_sha256` captured before first import, and explicit purpose/recipient grants that survive materialization.
-  Derived artifacts carry the monotone `LicenceSet` union of all input tiers and notices; `T4Banned` is absorbing.
+  Carry the union of all source grant references and notices. Permit an operation only when every applicable
+  grant covers its artifact class, authenticated purpose, recipient and access time. `T4Banned` is absorbing.
   `T1` is never inferred from a `.gov` hostname: private SEC filer exhibits remain `T3` (`P04-C06`, `X2 #24`),
   Overture `Places` enforces per-record attribution across `CDLA-Permissive-2.0`, `Apache-2.0` (Foursquare), and
@@ -102,6 +103,7 @@
 - **ADR-DATA-02 — Non-agent `fquarry-mirror` priority capture, endpoint status, body canaries and shared SEC rate
   budget (DESIGN; ADJ-X2-4, P04-C09, E767, E769, E777, E893, E937).** Raw HTTP/SFTP fetching runs solely inside
-  `fquarry-mirror` under a non-agent OS user with read-only mount into agent sandboxes; agent CLI verbs never fetch
-  raw external URLs. The M0 Week-1 mirror manifest tracks a thin priority list where each source carries an explicit
+  `fquarry-mirror` under a non-agent OS user. Raw CAS is private to the mirror and authorized ingest processes.
+  Agent sandboxes mount only purpose-scoped admitted projections. Agent CLI verbs never fetch raw external URLs.
+  The M0 Week-1 mirror manifest tracks a thin priority list where each source carries an explicit
   `EndpointStatus { Live, ArchivedSubstitute, Unavailable }`, schema and retrieval receipts (`MirrorReceipt`), and a
   non-empty `health_body_canary` predicate that defeats HTTP 200 soft-error traps (`FHWA` `SERVER ERROR` HTML,
@@ -253,5 +255,8 @@
 
 #[derive(Clone, Debug, PartialEq, Eq)]
-pub struct LicenceSet { pub tiers: BTreeSet<LicenceTierKey>, pub notices: Vec<NoticeEntry> } // monotone union
+pub struct LicenceSet {
+    pub tiers: BTreeSet<LicenceTierKey>, pub notices: Vec<NoticeEntry>,
+    pub grants: BTreeSet<SourceGrantRef>, // Each binds source/cut, purpose, audience, artifact, expiry and terms.
+}
 
 #[derive(Clone, Debug)]
@@ -272,5 +277,5 @@
     pub unit_native: UnitBasisSpec,        // st | mt | cy | USD/st | USD/mt | index
     pub licence: LicenceTier,
-    pub permitted_purposes: Vec<String>,   // Fetch, Calibrate, Validate, ExportDerived (P04-C15)
+    pub grants: Vec<SourceGrantRef>,      // Authoritative per-artifact, purpose and recipient terms (P04-C15)
     pub confidentiality: ConfidentialityRule,
     pub dialect_id: String,                // registries/dialects.toml (FMT-DIALECT-1)
@@ -384,9 +389,17 @@
 | `fquarry data quarantine` | M0 | agent (`prepare`, Sim/Replay) | `--file <p>`, `--dialect <id>`, `--source <id>`, `--emit-report`, `--check-pii` | Parses through `ImportQuarantineRegion`, strips PII, wraps text in `Untrusted<Text>`, returns `QuarantineReport`. |
 | `fquarry data dialect list` | M0 | agent (`read`, all worlds) | `--source <id>` | Lists registered `FMT-DIALECT-1` rows (encoding, unit/basis, CRS, subtotal rule, PII columns). |
-| `fquarry data export` | M0 | agent (`read`, Reality/Replay) | `--corpus <id>`, `--mode derived-claims-only` | Emits only permitted derived claims/aggregates after `G-DATA-LIC` and `G-DATA-CONF` pass. |
+| `fquarry data export` | M0 | Reality/Replay | `--mode derived-claims-only` | Prepares scoped review (§33). |
 | `fquarry corpus build` | M0 | agent (`prepare`, Sim/Replay) | `--tier mvc-0\|mvc-1\|mvc-2`, `--real-only`, `--out <manifest>` | Compiles staged `ValidationCorpusManifest` (`FMT-CORPUS-1`) under `staging/`; promoted only by `fquarry-mirror`. |
 | `fquarry corpus audit` | M0 | agent (`read`, all worlds) | `--manifest <p>`, `--require-noncircular`, `--check-absences` | Verifies ancestor disjointness (`270`), absence preservation (`254`), `synthetic` bit (`259`), and `FMT-NOTICE-1`. |
 | `fquarry policy rider-status` | M0 | agent (`read`, all worlds) | `--show-open OPEN-LIC-1`, `--workflow <id>` | Reports pinned `LICENSE` SHA-256 digests, active `RiderDisposition` rows, and why a workflow is admitted or refused (`269`). |
 | `fquarry-mirror fetch` | M0 | **non-agent admin** (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--snapshot-lane <RL>` | Fetches live endpoints (shared SEC `≤ 10 req/s` budget), runs body canaries, writes CAS + `MirrorReceipt`, updates `EndpointStatus`. |
+
+`data export --corpus <id> --mode derived-claims-only` stages a scoped projection and returns its review receipt.
+Before external release, verify the named human review against the digest, purpose, recipient, terms and joint
+release history (§33, ADJ-P-8). Atomically journal release admission against the disclosure-history head.
+A stale head requires a fresh joint-release check before bytes become visible. GATE-DATA-01 records positive and
+negative control counts by guard. These finite controls establish behavior on the registered suite. Race two
+individually admissible drafts whose combined release is forbidden. Require at most one admission. Require denied
+raw-T3 reads by the agent OS user and deny a changed recipient on an otherwise valid NOTICE bundle.
 
 **World boundaries:** In `Sim` and `Replay`, agents may inspect catalogs, verify hashes, run quarantine parses into
@@ -442,5 +455,5 @@
 | ID | Type | Threshold / criterion & arithmetic | Fallback / disposition | Milestone |
 |---|---|---|---|---|
-| `GATE-DATA-01` | Gate (Compliance) | Deterministic (`P(pass\|H_true) = 1.000`, `P(pass\|H_alt) = 0.000`): 0 `T4Banned` ingests; 0 unattributed `T2` exports (incl. Overture Places multi-licence); 0 raw `T3` exports; 0 `< 3`-operation or joint-release subtraction leaks (`90 - 35 - 25 = 30` fixture, `P04-C08`); 0 residual PII tokens; 100% refusal on planted negatives (ODbL merge `251`, CA differencing `252`, missing notice `253`, zero-coerced `W` cell `254`, HTTP 200 `SERVER ERROR` canary `255`, synthetic-in-real-gate `259`, PA `"Total Recycling Corp"` preservation & row drop `261`, missing/tampered CAS `267`, USGS↔MSHA holdout `270`, private rival price `701`). | Blocks M0 exit and every PR until 100% green. | M0 (every PR) |
+| `GATE-DATA-01` | Fixture gate | Every registered F.4 control passes. | Block M0 exit and PR on failure. | M0 |
 | `GATE-DATA-02` | Gate (Mirror) | Deterministic: 100% of `registries/m0_week1_mirror.toml` priority sources carry `fquarry-mirror` receipts with `EndpointStatus` (`Live`, `ArchivedSubstitute`, or `Unavailable`), `content_sha256`, `terms_sha256`, `schema_ok`, `body_canary_ok`, and shared SEC `≤ 10 req/s` multi-worker test passing; 0 silent stand-ins (`ADJ-X2-4`, `P04-C09`). | Blocks M0 calibration start; missing route must be logged `Unavailable` or archived, never substituted silently. | M0 Week 2 |
 | `GATE-DATA-03` | Gate (Corpus) | Deterministic: `MVC-0` compiles inside `≤ 2` `ingest/` crates with `rows_dropped == 0` (`261`), `FMT-NOTICE-1` verified, ancestor-disjoint splits verified (`270`), day-1 `RL-AGG-01..05` snapshot roster active (`GATE-FCST-01`), and one bounded oracle-lane `FMT-GEO-1` case compiled and read back (`GATE-GEO-04`, `ADJ-X1-7`). | Fix failing parser, dialect, or oracle digest; never bypass quarantine. | M0–M1 |
@@ -699,5 +712,8 @@
 
 Information classification, use restrictions (purpose, expiry, licence, onward use), and release authorization
-operate as **three separate axes** enforced at fetch, training, and export (`P04-C15`, §33):
+operate as **three separate axes** enforced at fetch, training, and export (`P04-C15`, §33). Under ODbL
+§§4.3–4.6, a public Produced Work carries attribution. Public use from a Derivative Database also triggers
+share-alike and a machine-readable offer of the underlying derivative data or applicable alteration file.
+Apply §38's artifact-specific grant and review checks together with the following confidentiality controls:
 
 1. **California `PRC §2207(g)` & `§2205` statutory secrecy (`E883`, `P04-C08`, `ADJ-X2-5`).** Production,
~~~

### R1-cod_2-08 — Compile lineage and chronology for the actual scored field

A bare list of series-name strings cannot distinguish annual-base dependence from a differently measured or unwitnessed quarterly value. Two distinct IDs with unknown ancestors look disjoint to a set-intersection check. Likewise, a scalar first-available timestamp could be populated from retrieval time even if the source published an early print. Match §29's `ValidationSplit` and §11/§33's `AvailabilityBound`, expected roster and dual chronology tests at the exact outcome cell. Keep ADJ-X6-3/4 distinctions and use retrospective, support-bounded results when lineage or first-disclosure proof is incomplete. This lets WP-08/BD-019 feed WP-09/BD-020 without falsely promoting an M0 capture.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -174,7 +174,9 @@
   ADJ-P-6, ADJ-X6-1, ADJ-X8-3, P02-C08, §11).** For all five §11 monitor lanes (`RL-AGG-01` issuer quarterly,
   `RL-AGG-02` USGS quarterly, `RL-AGG-03` BLS WPU1321, `RL-AGG-04` DOT let items, `RL-AGG-05` MSHA quarterly hours),
-  `fquarry-mirror` archives hashed first-publication snapshots with validity interval, verified first-availability
-  timestamp, and recording time; later revisions (BLS 4-month revisions, USGS quarterly restatements, MSHA weekly
-  rewrites) are logged as separate vintages and never overwrite the initial resolution target. Expected rosters are
+  `fquarry-mirror` archives snapshots with validity interval, §9 `AvailabilityBound` and recording time. The §11
+  resolver joins the exact cell, capture and independent `PublicationWitnessId` to its expected opportunity. It
+  scores only if the intake upper bound precedes both the deadline and earliest qualifying disclosure lower bound.
+  An unknown bound or missed first print leaves the opportunity unresolved or retrospective. Later revisions
+  remain separate vintages and never overwrite the initial resolution target. Expected rosters are
   maintained independently of model submissions (`ADJ-X8-3`). No milestone guarantees powered skill, and no public
   lane supports claims about quarry operating or management skill (`ADJ-P-6`). *Why:* Retroactive publisher updates
@@ -262,5 +264,5 @@
     pub status: EndpointStatus,            // Live | ArchivedSubstitute | Unavailable (ADJ-X2-4)
     pub valid_range: (AggTime, AggTime),   // Validity interval (ADJ-X6-1)
-    pub first_available_utc: Option<i64>,  // Witnessed availability bound; None => retrospective only
+    pub first_available: AvailabilityBound, // §9 bounds. Unwitnessed capture is retrospective only.
     pub retrieved_utc: i64,                // Recording time
     pub content_sha256: [u8; 32],
@@ -269,5 +271,5 @@
     pub vintage_tag: String,               // e.g. "2026-11-27", "MIS-2026Q2", "BRSQC-2026-06-30"
     pub is_observation: bool,
-    pub shares_input_with: Vec<String>,    // Series+vintage lineage (e.g. ["msha.hours@2025"])
+    pub measurement_lineage: Vec<MeasurementLineage>, // Native field, vintage, group and known ancestor edges.
     pub unit_native: UnitBasisSpec,        // st | mt | cy | USD/st | USD/mt | index
     pub licence: LicenceTier,
@@ -276,4 +278,10 @@
     pub dialect_id: String,                // registries/dialects.toml (FMT-DIALECT-1)
     pub health_body_canary: String,        // Defeats HTTP 200 soft-error pages (E937, E769)
+}
+
+// A node is scoped to a frozen source snapshot, native field and applicable support group.
+pub struct MeasurementLineage {
+    pub field: MeasurementNodeRef, pub measurement_group: Option<MeasurementGroupId>,
+    pub shares_input_with: Vec<MeasurementNodeRef>, pub ancestry_complete: bool,
 }
 
@@ -327,7 +335,8 @@
   row with `rows_dropped == 0`, exact row conservation, `Untrusted<Text>` free-text isolation, structural subtotal
   tagging, and preserved unadjudicated duplicate candidates (`G-DATA-QUAR`).
-- **INV-DATA-5 (Non-circular validation lineage).** No calibration input and held-out validation target share a
-  transitive `shares_input_with` ancestor or common measurement group at the scored field and vintage (`INV-P10`,
-  `P4.md` `INV-TWIN-5`, `G-DATA-CIRC`).
+- **INV-DATA-5 (Non-circular validation lineage).** A promoted split proves complete and disjoint transitive
+  ancestor and measurement-group closure for each scored field, vintage and support (§29, INV-P10). An unknown
+  group, unknown ancestor, unresolved reference or dependency cycle cannot prove disjointness. Keep that target
+  exploratory and return the unresolved node or the overlapping path through `G-DATA-CIRC`.
 - **INV-DATA-6 (Honest absences & synthetic partition).** Suppressed (`W`/`x`/`D`) or uncollected cells remain
   typed `Absence` / `Redacted` / `NotObservable`, never 0; `synthetic: true`, `RealEntityAnalog`, and oracle
@@ -343,5 +352,5 @@
 | `G-DATA-MIRROR` | Missing/tampered CAS blob, HTTP 200 soft-error canary fail, shared SEC `> 10 req/s` overrun, or agent write to `mirror/` | Refuse `FQUARRY-REF-255` (exit 5), `267` (exit 8), `301` (§33) |
 | `G-DATA-QUAR` | Unregistered dialect, `rows_dropped > 0`, row-conservation error, or keyword-based `"total"` filter | Refuse `FQUARRY-REF-260` (exit 3), `261` (exit 8) |
-| `G-DATA-CIRC` | Shared `shares_input_with` ancestor between calibration and held-out validation (e.g. USGS↔MSHA) | Refuse `FQUARRY-REF-270` (exit 3; `P4.md` §29.6) |
+| `G-DATA-CIRC` | Shared evidence or an unproved validation split | `FQUARRY-REF-270` (3), §29.6 |
 | `G-DATA-SYNTH` | `synthetic: true`, `RealEntityAnalog`, or oracle `Transferred` artifact in a real gate, or suppressed cell coerced to 0 | Refuse `FQUARRY-REF-254` (exit 3), `259` (exit 8) |
 | `G-LIC-RIDER` | Restricted-Party-hosted evaluation or unapproved distribution while `OPEN-LIC-1` unresolved, or `LICENSE` digest mismatch | Refuse `FQUARRY-REF-269` (exit 7; `P5.md` §34.6) |
@@ -367,5 +376,5 @@
 | `FQUARRY-REF-267` | 8 | Registered mirror file missing or `content_sha256` mismatch in CAS (blocks silent stand-in, E142) | `fquarry data verify --corpus <id>` (`requires_input`: `fquarry-mirror fetch`) |
 | `FQUARRY-REF-269` | 7 | Workflow fails `GATE-LIC-01` under OpenAI/Anthropic suite rider while `OPEN-LIC-1` unresolved (`P5.md` §34.6) | `fquarry policy rider-status --show-open OPEN-LIC-1` |
-| `FQUARRY-REF-270` | 3 | Calibration and held-out validation share a `shares_input_with` ancestor (`ADJ-P-11`, `P4.md` §29.6) | `fquarry corpus audit --require-noncircular` |
+| `FQUARRY-REF-270` | 3 | Validation ancestry overlaps or is unproved | `fquarry corpus audit --require-noncircular` |
 | `FQUARRY-REF-701` | 7 | Non-public competitor price/quote/capacity input detected on upstream or derived provenance (§21, `ADJ-P-8`) | `fquarry market fence-audit --strip-competitor-private` |
 
@@ -457,4 +466,9 @@
     if federal series erode or revise. *Falsifier:* `KILL-DATA-EROSION` or `OPEN-TWIN-3` reveals incompatible units
     and frames across all three benchmark states.
+
+GATE-DATA-03 must include an independent positive state-return split, a USGS annual-base overlap and an unknown
+quarterly ancestry negative for any promoted physical-output split. GATE-FCST-01 covers a slipped release that
+published before forecast intake and an archive recovery missing the first print. Both keep the roster disposition
+and withhold prospective scoring even when hashes and nominal publication dates match (§11; ADJ-X8-3).
 
 ### 38.10 OPEN items
@@ -794,5 +808,5 @@
 FQUARRY-REF-267 | Registered mirror artifact missing or content_sha256 mismatched in CAS (no silent stand-ins), exit 8 | §38.6
 FQUARRY-REF-269 | Build, export or evaluation workflow blocked by suite rider while OPEN-LIC-1 unresolved, exit 7 | §38.6
-FQUARRY-REF-270 | Calibration and held-out validation share a shares_input_with measurement ancestor, exit 3 | §38.6
+FQUARRY-REF-270 | Validation ancestry overlaps or is unproved, exit 3 | §38.6
 GATE-DATA-01 | Deterministic licence, confidentiality, differencing, PII, quarantine, soft-error and circularity controls | §38.9
 GATE-DATA-02 | Week-1 priority mirror capture with EndpointStatus, schema/retrieval receipts and shared SEC limit | §38.9
~~~

### R1-cod_2-09 — Keep VA, PA and OK in publisher tons until the source basis is proved

Appendix E labels PA, VA and OK as `Mt`, which §9 uses for metric tonnes, while §29 and OPEN-TWIN-3 keep publisher `tons` until native unit and moisture basis are verified. E905 reports 103,945,203 source tons. E906–E907 and §29.4 preserve the county-workbook sum of 103,947,203 and the exact 2,000-source-ton difference. E911–E914 and E920–E921 likewise provide no conversion authority in the cited digest. Live reacquisition of the PA statewide PDF was unavailable in this pass, so the publisher-unit interpretation stays [U]. Preserve source-native quantities, case-specific coverage and comparative uncertainty. This keeps the held-out bench from silently introducing a mass-unit error or conflating a subtotal with a permit observation. [PA DEP 2025 statewide summary](https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf).

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -589,7 +589,7 @@
 | **CA** CEQAnet (`ca.ceqanet`) | `https://ceqanet.lci.ca.gov/Project/2025041056` | CA LCI | Project environmental notices + APNs (per-project CSV `<10k`) | Continuous · `Live` | `T3` | `E888` |
-| **PA** DEP Industrial Minerals (`pa.dep_im`) | `https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx` (`.../2025IndustrialMineralsStatewideProductionSummary.pdf`) | PA DEP BMP | Permit × yr (`2012–2025`; 898 rows, `103.95 Mt`, hrs, explosives; non-circular) | Annual (2026-08-21) · `Live` | `T3` | `E905`–`E907`, `P02-C02`, `X2 #1–5` |
+| PA DEP `pa.dep_im` | [PA workbook] · [PA summary] | Permit-year | Annual · Live | T3 | E905–E907 |
 | **PA** DEP Mining GIS (`pa.dep_gis`) | `https://gis.dep.pa.gov/depgisprd/rest/services/DistrictMiningOperations?f=json` · `https://services1.arcgis.com/Nifc7wlHaBPig3Q3/arcgis/rest/services/Industrial_Mineral_Mining_Operations/FeatureServer/0` | PA DEP (DOH re-host) | Historic surface polygons; `4,972` eFACTS points (no active surf. poly) | Ongoing · `Partial` | `T3` | `E908`–`E909` |
-| **VA** Energy DMM Production & Permits (`va.dmm`) | `https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls` · `.../ActivePermits.xls` (`https://energy.virginia.gov/mineral-mining/mineralmining.shtml`) | VA Energy DMM | Permit × yr (`1986–2025`; 422 rows, `68.93 Mt`, hrs, acres; non-circular) | Annual (saved 2026-04-08) · `Live` | `T3` | `E911`–`E914`, `P02-C02` |
+| VA DMM `va.dmm` | [VA production] · [VA permits] | Permit-year | Annual · Live | T3 | E911–E914 |
 | **VA** DMM Commodities GIS (`va.dmm_gis`) | `https://services1.arcgis.com/svR4Fvpv5xPThQN4/arcgis/rest/services/Virginia_Mineral_Mining_Commodities_WFL1/FeatureServer` | VA Energy DMM | Point layers (`68` hardrock, `226` S&G/clay, `74` limestone) | Stale (2023-12-08) · `Live` | `T3` | `E915` |
-| **OK** DOM Production (`ok.dom`) | `https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf` · `.../2020_oklahoma_minerals_production_by_county_product_and_company.pdf` · `https://oklahoma.gov/mines/forms-and-publications/oklahoma-mining-production.html` | OK DOM | County × product / operator (`89.11 Mt` 2025; 2021 rev. & 2024/25 PDFs) | Annual (2026-07/08) · `Live` | `T3` | `E920`–`E921`, `E944`, `P02-C02` |
+| OK DOM `ok.dom` | [OK 2025] · [OK 2020] · [OK index] | County × product | Annual · Live | T3 | E920–E921 |
 | **OK** DOT Aggregate APL (`ok.odot_apl`) | `https://www.odot.org/materials/htm-smap/11068-ALL.html` | OK DOT | Approved source (`~118` rows incl. AR/CO/KS/MO/TX; PLSS, qual. 15–20) | Ongoing · `Live` | `T3` | `E867`, `E922` |
@@ -611,2 +611,23 @@
 | **AZ / NV / UT** Western Permits (`west.az_nv_ut`) | `https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf` · `https://ndep.nv.gov/land/mining/reclamation` · `https://ogm.utah.gov/minerals-program` | ADOT / NDEP / UT DOGM | ADOT env. clearance (May 2025, 403 direct); NV agg. exempt (NAC 519A.045); UT mine map | Ongoing · `Partial`/`Live` | `T3` | `E899` (PART), `E901`–`E903` (VER) |
+
+**PA/VA/OK unit and coverage note (E905–E907, E911–E914, E920–E921, `P4.md` §29.4).** Carry publisher tons
+verbatim until `OPEN-TWIN-3` resolves the mass and moisture basis. PA's 2025 worksheet sums to 103,947,203 source
+tons versus 103,945,203 printed statewide, a 2,000-source-ton discrepancy. Both totals survive with the original
+scope and native units. VA DMM reports 68,927,119 source tons across 422 permit rows in 2025 (E913).
+OK DOM reports 89,110,302 source tons in 2025 (E920). Keep those county margins separate from permit records.
+
+[PA workbook]:
+  https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx
+[PA summary]:
+  https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf
+[VA production]:
+  https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls
+[VA permits]:
+  https://energy.virginia.gov/mineral-mining/documents/DATA/ActivePermits.xls
+[OK 2025]:
+  https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf
+[OK 2020]:
+  https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf
+[OK index]:
+  https://oklahoma.gov/mines/forms-and-publications/oklahoma-mining-production.html
 
~~~

### R1-cod_2-10 — Verify the signed disposition for the exact dependency and access plan

Appendix H calls the disposition signed, but the §38.4 sketch has no signature, access path, clearance validity or exact build identity. A matching LICENSE hash and a free boolean can approve a different recipient or harness than reviewed. There is also pin ambiguity. Read-only `git show` gave the same rider digest at all nine listed commits and the checked release tags, though `frankensqlite v0.5.1` resolves to `545c4ebfd84a3105f634f6ddeac1df51d03381a0`, distinct from `17176dfe4`, and `frankenscipy v0.5.1` to `3056a0dbf7649af593e1787547837eae1bd00edd`, distinct from `f16c708bc`. Verify the actual resolved bytes and per-target closure under §§35–36. Treat ADJ-P-9 as binding. ADJ-X7-8 and §46 WP-18 also put the FA subprocess spike before the M4 book-of-record package, so rider checks must run before the spike's first invocation too.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -301,7 +301,10 @@
 }
 pub struct RiderDisposition {              // FMT-RIDER-1 (GATE-LIC-01)
-    pub crate_pin: String, pub license_sha256: [u8; 32], pub workflow_kind: String,
-    pub actor: String, pub beneficiary: String, pub exposed_artifacts: Vec<String>,
-    pub written_permission_ref: Option<String>, pub admitted: bool,
+    pub workflow: WorkflowRef, pub resolved_dependency_manifest: Digest,
+    pub actors: Vec<PrincipalId>, pub beneficiaries: Vec<PrincipalId>,
+    pub access_plan: Digest, pub artifact_allowlist: Digest,
+    pub validity: TimeInterval, pub revocation_epoch: EpochRef,
+    pub licensor_permission: Option<PermissionReceiptRef>,
+    pub review_signature: SignatureReceiptRef,
 }
 ```
@@ -333,7 +336,9 @@
   typed `Absence` / `Redacted` / `NotObservable`, never 0; `synthetic: true`, `RealEntityAnalog`, and oracle
   `Transferred` artifacts never satisfy a real-data gate (`G-DATA-SYNTH`).
-- **INV-LIC-1 (Rider text & workflow fidelity).** `GATE-LIC-01` validates every consumed Franken-suite dependency
-  against its pinned `LICENSE` text SHA-256 (not `Cargo.toml` SPDX) and admits an evaluation or distribution
-  workflow only with a valid `RiderDisposition` (`ADJ-P-9`, `G-LIC-RIDER`).
+- **INV-LIC-1 (Rider text & workflow fidelity).** `GATE-LIC-01` verifies the resolved per-target closure, lifted
+  files and invoked subprocess pins against their actual `LICENSE` bytes (§§35–36). Verify the disposition
+  signature against the trusted review identity and match the actual workflow, actors, beneficiaries, exposure,
+  access path and current validity before use. A Restricted-Party workflow in scope requires the licensor's
+  express prior written permission. Unknown or changed scope refuses under FQUARRY-REF-269 (ADJ-P-9).
 
 | Guard | Condition blocked | Action & refusal |
@@ -676,4 +681,10 @@
 | Dev-only external oracles (`HiGHS`, `SciPy`, `NetworkX`, `PROJ`, `GDAL`, `PDAL`) | Pinned in `oracle/` | OSI open-source (MIT/BSD/X-MIT `[U]` per oracle lock) | Dev/CI `oracle` closure only (`ADJ-P-2`, `ADJ-X1-7`); never linked into `main`; compiled outputs tagged `Transferred` (`FMT-GEO-1`). | `ADJ-P-2`, `ADJ-X1-7` |
 | Industry standards (`ASTM`, `AASHTO`, DOT test manuals) | Edition-pinned by card | Copyrighted standards documents (`T3 FactsOnly`) | Store method IDs, edition tags, and verified public numerical facts only; zero standard text stored or redistributed (`ADJ-X1-2`, `FQUARRY-REF-264`). | `ADJ-X1-2`, §37 |
+
+Release tags and inspected HEAD revisions are distinct identities even where their root licence digests match.
+Derive the checked pin from the actual resolved closure and record each applicable dependency licence digest.
+Apply the same rule to the M0 FA conformance fixtures and the M1 subprocess spike in WP-18 (ADJ-X7-8), ahead
+of M4 book-of-record integration. In the gate test, mutate one actor, access path or exposed artifact at a time
+under the same dependency digest, and require each stale or out-of-scope disposition to refuse before use.
 
 **Rider clearance rule (`ADR-LIC-01`, `ADJ-P-9`, `P04-C10`):** Splitting processes, calling an API over HTTP, or
~~~

## Checked and fine

The Whiten probe reproduced feed closure with the explicit bypass at 250 and 400 tph and the trapped-class
negative. The X5 replay reproduced Tally's shared-bias rejection, the empty-pile boundary counterexample and the
M2/M3 promotion gate probabilities. Exact arithmetic also reproduced 14.0% washed fines, 18.33% eligible shape,
and the 47-item/month DOT planning sensitivity. The pinned rider bytes matched across all nine inspected sibling
commits. I checked the TxDOT catalogue split and the 57/50/54/64 counts against ADJ R12. The endpoint and native
unit findings use the stated evidence vintages. Live PA PDF reacquisition and broad non-coal blast-rule adoption
remain [U].
