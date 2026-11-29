# R2 plan review · agy_2 · P3A and P6B

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-agy_2-01 | P3A:§§14,16,18 | correctness | structural | Re-derive `KA-AGG-02`, `04`, `05` and `07` from `DR1` source lines per `ADJ-X2-3`. |
| R2-agy_2-02 | P3A:§18 | seam | structural | Add `selector_index_digest` to `AggdbBundleManifest`, define `QualificationReceipt`, align `GATE-MATDB-01` with §37. |
| R2-agy_2-03 | P3A:§15 | implementability | major | Remove stale singular `domain_id`/`expected_head` from `ExtractionEvent`; add `effect_key` and water credits. |
| R2-agy_2-04 | P3A:§§14–18 | seam | major | Align all `P3A` gates with `P8` §45.3–§47 stages, `GateVerdict::Pass`, and `WP-21` M2 manufactured-sand wash. |
| R2-agy_2-05 | P3A:§§14–18 | ergonomics | major | Register missing `extract sample-fines` verb and align all `P3A` refusal remedies with `§x.7` and `P6A` §37.6. |
| R2-agy_2-06 | P6B:§38 | correctness | structural | Replace forbidden `FQUARRY-REF-701` `--strip-competitor-private` and phantom `data aggregate`; align §38.6/§38.7. |
| R2-agy_2-07 | P6B:§38 | seam | structural | Split `GATE-DATA-03`, `GATE-FCST-01` and `GATE-GEO-04` and align §38.9 with `P8` §45.3–§47 and `ADJ-R1-2/3`. |
| R2-agy_2-08 | P6B:§38, Apps. E–F | seam | major | Fix `DataSourceRecord`/`RiderDisposition` temporal types, `FMT-CORPUS-1` node splits, F.1 pins, and E.3/E.4 tons. |

## Changes

### R2-agy_2-01 — Re-derive `KA-AGG-02`, `04`, `05` and `07` from `DR1` source lines per `ADJ-X2-3`

`ADJ-X2-3` explicitly rules that every `KA-AGG-nn` must be re-derived from its `DR1` source line because
B5 Test 4 substituted mismatched inputs for `KA-01..07` and required `KA-04` to be decided from `DR1:335`
before freezing. `P3A.md` still carries four fabricated B5 formulations into §§14, 16, 18 and
`PART-REGISTERS`:

1. **`KA-AGG-07` (`DR1:338`, "Deepen quarry"):** `P3A` §14.1, §14.8 and `PART-REGISTERS` define it as
   `0.75 cy/st × $5.00/cy = $3.75/st` overburden stripping. `DR1:338` (`R1:386`, `R2:380`, `R7:302`) is
   existing extraction `$9.00/st` vs deeper phase `$11.50/st` (`+$2.50/st` haul/pumping) plus `$25M`
   development over `20 Mst` recoverable (`$1.25/st`), giving `$25M / 20 Mst + $2.50/st = $3.75/st`.
2. **`KA-AGG-02` (`DR1:333`, "Premium aggregate creates unwanted fines"):** `P3A` §16.1 writes `+300k st`
   at `+$4/st` plus `35k st` screenings, which has no conserved feed mass or process loss. `DR1:333`
   (`R1:381`, `R2:168`) is `140k st` extra feed → `100k st` premium (`+$12/st = $1.20M`) + `35k st` fines
   + `5k st` loss (`100 + 35 + 5 = 140`), yielding `$1.13M` at `$2/st` carry or `$0.92M` at `$8/st` disposal.
3. **`KA-AGG-05` (`DR1:336`, "Improve wrong plant component"):** `P3A` §16.1 and `PART-REGISTERS` state
   `+80 tph` upstream. `DR1:336` (`R1:384`) upgrades the primary crusher `600 → 750 tph` (`+150 tph` for
   `$2.0M`) behind a `520 tph` screen on a `500 tph` reliable line, capping gain at `≤ 20 tph × 1,800 h/yr
   = 36,000 st/yr`.
4. **`KA-AGG-04` (`DR1:335`, "Large temporary project"):** `P3A` §18.1, §18.8 and `PART-REGISTERS`
   describe a `15%` DOT spec-rejection scenario whose `$1.58M` expected cost does not follow from `15%` of
   any stated unit cost. `DR1:335` (`R1:383`, `R2:669`) is a `400k st` / 8-month peak-capacity project
   (`80k/mo` peak vs `40k/mo` base spare, `$8/st = $3.20M` gross) less `$0.90M` second-shift fixed cost,
   `$0.60M` extra stockpile/working capital and `20% × $0.40M = $0.08M` idle-delay cost (`$1.58M` total),
   netting `$1.62M`. Re-homing `KA-AGG-04` to §16's campaign-capacity fixtures also matches `P8_lead.md`
   §45.3 (which does not place `KA-AGG-04` inside `GATE-QUAL-01`). All arithmetic verified in `python3 -I`.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -15,8 +15,9 @@
 roughly 85 years at 2025 production (E662) — yet headline years hide permitting, setback, quality and deepening
 constraints (E661, E663). **FACT** Vulcan inventoried $124.6M of production stripping ($0.55/st across 226.8 Mst
 shipped) and paid $128.6M in royalties ($0.57/st company average; roughly $1.54/st on leased tonnage) in FY2025
-(E468, E478, E481, E660). **FACT (fixture)** Overburden stripping at 0.75 cy/st and $5.00/cy adds $3.75/st to cash
-cost (KA-AGG-07, DR1:338). Advancing a deepening program or sterilizing a DOT-qualified bench changes multi-year
+(E468, E478, E481, E660). **FACT (fixture)** Deepening from $9.00/st to $11.50/st (+$2.50/st haul/pumping) plus
+$25M development over 20 Mst recoverable adds $3.75/st pre-discount burden (KA-AGG-07, DR1:338). Advancing a
+deepening program or sterilizing a DOT-qualified bench changes multi-year
 site value by $0.50–$2.50/st PV-equivalent (P01 §2, Table 2).
 
 **FACT** Physical extraction sites and administrative mine IDs are not 1-to-1: in the November 27, 2026 MSHA
@@ -186,7 +187,9 @@
   - **Layer projection fixture:** extract 10 dry st from 100 bank dry st with opening saleable yield 80%. Debit
     10 bank dry st and 8 saleable-equivalent dry st. Revise the remaining yield to 70% and verify that closing
     saleable-equivalent mass is `80 − 8 − 9 = 63 dry st`, with §17 custody accounted for independently.
-  - **KA-AGG-07** (`DR1:338`, B5 Test 4): overburden ratio `0.75 cy/st` × `$5.00/cy` = exactly `$3.75/st`.
+  - **KA-AGG-07** (`DR1:338`, ADJ-X2-3): deepening from `$9.00/st` to `$11.50/st` (`+$2.50/st` haul/pumping)
+    plus `$25M / 20 Mst` development (`$1.25/st`) yields exactly `$3.75/st` pre-discount burden; mutate
+    recoverable tonnage and verify exact response.
   - **G-HALL-4-AGG & rights fixtures:** missing FY-end price basis or spec basis fires `FQUARRY-REF-111`; crossing
     setback or expired lease fires `FQUARRY-REF-801`; opening + revisions − extracted = closing holds to
     `≤ max(0.001 kg, 1e-8 × largest term)` on dry mass.
@@ -424,10 +427,13 @@
 (illustrative 1.0 Mst balance: 33% DOT coarse, 22% intermediate, 21% manufactured sand, 19% base/screenings, 5%
 moisture/loss, E273). FHWA's historical guideline estimates at least 159 Mt (175 Mst) of quarry by-products are
 generated annually in the U.S. (E647), and Martin Marietta carries a $(487)M excess/obsolete allowance against
-$1,378M gross finished goods — 35.3% ($2.45/st) — in FY2025 (P01 §2 Table 1). **FACT (fixture)** Shifting to
-+300k st of #57 stone (+$4/st) while creating 35k st of excess screenings reduces $1.20M gross margin to $1.13M at
-$2/st carry or $0.92M at $8/st disposal (KA-AGG-02, DR1:333); adding +80 tph upstream yields at most +20 tph
-(36,000 st/yr over 1,800 h/yr) when downstream screens bind (KA-AGG-05, DR1:336). Product mix and fines
+$1,378M gross finished goods — 35.3% ($2.45/st) — in FY2025 (P01 §2 Table 1). **FACT (fixture)** Processing
+140k st extra feed into 100k st premium (+$12/st = $1.20M), 35k st fines and 5k st loss cuts net value to $1.13M
+at $2/st carry or $0.92M at $8/st disposal (KA-AGG-02, DR1:333); upgrading a primary crusher 600→750 tph
+(+150 tph for $2.0M) behind a 520 tph screen on a 500 tph line adds ≤20 tph (36,000 st/yr over 1,800 h/yr,
+KA-AGG-05, DR1:336); a 400k st / 8-mo peak project (80k/mo peak vs 40k/mo spare, $8/st = $3.20M) less $0.90M
+second shift, $0.60M staging/WC and 20% × $0.40M delay ($1.58M cost) nets $1.62M (KA-AGG-04, DR1:335).
+Product mix and fines
 monetization are worth $0.25–$1.80/st ($0.5–$3.6M/yr at a 2.0 Mst/yr FA-1 site; P01 Table 2).
 
 **FACT** Yield and availability value depends sharply on bottleneck regime: on a $22/st ASP, $11.33/st cash-gross-
@@ -639,10 +645,13 @@
 | D | 300/250/300/50 | 786.41/1213.59 | 4,631,310.68 | 1,712.6214 | 105.1k ovfl; `μ_b=−1`, `κ_b=5`, `κ_p=3.1869` |
 | E | 400/250/50/300 | 2000.00/0.00 | 4,500,000.00 | `π⁺=0, π⁻=1950` | 100k ovfl; `μ_s=−2`, `κ_s=12` (degenerate) |
 
-  2. *KA-AGG-02, KA-AGG-05 & refuters:* reproduce `$1.13M / $0.92M` screenings drag (`KA-AGG-02`), `36,000 st/yr`
-     screen cap (`KA-AGG-05`), wet/dry rank flip (`$960/$920` → `$840/$900/h`), arrival-order `80 vs 0 dry st`
-     shipment, rank-1 split refusal, Whiten bypass closure (`≤ 1e-12` rel vs dense; trapped class triggers
-     `FQUARRY-REF-831`). Mutate overflow cost in Cases D and E and verify that the net objective responds.
+  2. *KA-AGG-02, KA-AGG-04, KA-AGG-05 & refuters (ADJ-X2-3):* reproduce `KA-AGG-02` (`140k` feed → `100k`
+     premium `@ $12/st` + `35k` fines + `5k` loss → `$1.13M` at `$2/st` / `$0.92M` at `$8/st`, with feed mass
+     closure), `KA-AGG-04` (`DR1:335`: `400k st` `@ $8/st` = `$3.20M` less `$0.90M` 2nd shift, `$0.60M` WC and
+     `20% × $0.40M` delay = `$1.58M` cost → `$1.62M` net; mutate peak delay), `KA-AGG-05` (`600→750 tph`
+     crusher behind `520 tph` screen on `500 tph` line → `≤20 tph × 1,800 h = 36,000 st/yr`), wet/dry rank flip
+     (`$960/$920` → `$840/$900/h`), arrival-order `80 vs 0 dry st`, rank-1 split refusal, and Whiten bypass
+     closure (`≤ 1e-12` rel vs dense; trapped class fires `831`). Mutate overflow cost in Cases D and E.
   3. *FA-3 LP arithmetic and negative water control:* reproduce `$4,704` with `π_H = $428/h, π_water = $3.20/m³`
      and `$4,222.50` with `π_H = $0/h, π_water = $6.7667/m³, π_pond = $17.8333/dry st`. The recipe fixture
      leaves `21.12` and `52.44 m³/h` unaccounted for in Selective and Recovery mode (`x5_b2_audit.py` §2).
@@ -924,10 +933,10 @@
 metro reachability (§30).
 
 **FACT** "Approved aggregate" is not "rock" (DR1:47–49): DOJ merger complaints confirm that metros with many pits
-frequently hold only 2–4 DOT-qualified suppliers for a given highway specification (E784–E794). **FACT (fixture)**
-In `KA-AGG-04` (DR1:335, B5 Test 4; inputs verified against source before freeze per ADJ-X2-3), chasing +400k st
-of +$8/st premium DOT volume ($3.20M gross) under a 15% rejection probability incurs $1.58M expected rejection,
-rework and demurrage cost, cutting net value to $1.62M.
+frequently hold only 2–4 DOT-qualified suppliers for a given highway specification (E784–E794). Peak temporary
+project economics (`KA-AGG-04`, `DR1:335`: 400k st, shift/staging/delay cost `$1.58M`, net `$1.62M`) are
+anchored on their source capacity inputs in §16 (`ADJ-X2-3`), while §18 gates spec eligibility and lot release
+on dated DOT approval and assay fixtures (`GATE-QUAL-01`).
 
 **FACT (DOT catalogue identity — L21).** State DOT ratings are program-, table- and edition-scoped:
 - *TxDOT AQMP (`Tex-499-A`):* June 30, 2026 `CRSQC` (SHA-256 `79906cfa...`, 204 rows) and `BRSQC` (SHA-256
@@ -1149,7 +1158,7 @@
      missing Sand Equivalent; TxDOT June 2026 `CRSQC`/`BRSQC` Tables 1–9 fixture reproduces exact `57/65` RSLA,
      `50/65` RSMD, `54/65` RSAI and `64/65` any-field differences, preserves `0050317/018` per-property `*` flags,
      and fires `FQUARRY-REF-872` when `agency_catalog_program` is omitted; ADOT environmental clearance and KYTC
-     Source Book fire `FQUARRY-REF-116` if mapped to `Qualified`; `KA-AGG-04` reproduces `$3.20M − $1.58M = $1.62M`.
+     Source Book fire `FQUARRY-REF-116` if mapped to `Qualified`.
   3. *Shipment cut:* a conditional-source lot passes with the matching project assay. The same assay on an
      unrelated project, blended lot revision or missing criterion cannot release it. A suspension effective
      between planning and fulfillment holds the lot in §33 even if the earlier LP receipt was valid.
@@ -1189,7 +1198,7 @@
 FQUARRY-REF-111 | G-HALL-4-AGG reserve summary requirement unsatisfied, exit 3 | §14.6
 FQUARRY-REF-801 | Extraction or advance crosses permit, depth, setback or expired lease, exit 3 | §14.6
 FQUARRY-REF-802 | Selective block claim from bench support without block model/CoS, exit 4 | §14.6
-KA-AGG-07 | Overburden stripping burden 0.75 cy/st x $5.00/cy = $3.75/st (DR1:338) | §14.8
+KA-AGG-07 | Deepen quarry burden $25M/20 Mst + ($11.50-$9.00)/st = $3.75/st (DR1:338) | §14.8
 KA-AGG-14 | 7-layer reserve bridge 255 Mst additive 178.50 vs mult 186.78 Mst (DR1:89) | §14.8
 GATE-DEP-01 | Deterministic KA-AGG-07/14, G-HALL-4-AGG, rights and mass-closure controls | §14.8
 GATE-DEP-02 | M3 held-out phase-decision value gate for optional 3D block overlay | §14.8
@@ -1228,8 +1237,9 @@
 FQUARRY-REF-831 | Whiten/screen trapped class, cavity/moisture cap or non-convergence, exit 3 | §16.6
 FQUARRY-REF-832 | Wash recipe breaches water/discharge cap or unknown pond headroom, exit 3 | §16.6
 FQUARRY-REF-833 | Campaign LP infeasible, uncertified or admissible models disagree, exit 4 | §16.6
-KA-AGG-02 | Co-product slate screenings drag $1.20M -> $1.13M / $0.92M (DR1:333) | §16.8
-KA-AGG-05 | Plant bottleneck +80 tph capped at +20 tph = 36,000 st/yr (DR1:336) | §16.8
+KA-AGG-02 | 140k feed -> 100k prem + 35k fines + 5k loss: $1.20M -> $1.13M/$0.92M (DR1:333) | §16.8
+KA-AGG-04 | Temporary 400k st peak project: $3.20M - $1.58M shift/WC/delay = $1.62M (DR1:335) | §16.8
+KA-AGG-05 | Crusher 600->750 tph behind 520 tph screen (500 line) = 36,000 st/yr (DR1:336) | §16.8
 GATE-PLANT-01 | M0 oracle fixtures and M1 T0/LP parity, including overflow and open-wash negatives | §16.8
 GATE-PLANT-02 | M1 wedge T0 trace, 90% coverage [170,190]/200 and 12-P-core CPU benchmark | §16.8
 GATE-PLANT-03 | M2 FA-1 / M3 FA-3 promotion <= 1/100 misses per archetype + paired regret/CPU | §16.8
@@ -1274,8 +1284,7 @@
 FQUARRY-REF-871 | SpecCheck indeterminate, including absent criterion or project test, exit 4 | §18.6
 FQUARRY-REF-872 | Catalogue card missing program, table, column, edition or '*' flag, exit 3 | §18.6
 FQUARRY-REF-873 | aggdb mixed profile, v2+ constitutive-v1, parity or licence failure, exit 3 | §18.6
-KA-AGG-04 | DOT spec rejection risk $3.20M - $1.58M = $1.62M net (DR1:335) | §18.8
-GATE-QUAL-01 | M0-M1 blend/basis, WSDOT PS-B-344, TxDOT 57/50/54/65, non-APL and KA-AGG-04 | §18.8
+GATE-QUAL-01 | M0-M1 blend/basis, WSDOT PS-B-344, TxDOT 57/50/54/65, non-APL and shipment cut | §18.8
 KILL-QUAL-UPSTREAM | Keep aggdb local-only if upstream FrankenSim rights or parity fail | §18.8
 OPEN-QUAL-1 | Licensed ASTM precision tables & state-DOT T-FACTS scope (fail-closed: local) | §18.9
 OPEN-QUAL-2 | Site non-additive blend calibration (fail-closed: refuse averaging 115) | §18.9
~~~

### R2-agy_2-02 — Complete `AggdbBundleManifest`, define `QualificationReceipt`, and align `GATE-MATDB-01` with §37

Round 1 integrated `R1-cod_2-09` into `P6A.md` §37.4 and §37.7, requiring a canonical selector index keyed
by full `CatalogClaimIdentity` + property bound into `AggdbBundleManifest`, plus a two-program swap test
on identical `(producer, material, property)` in `GATE-MATDB-01`, while explicitly deferring the matching
`§18` struct update. Three §18.4/§18.8 seams remain broken:

1. `AggdbBundleManifest` (§18.4) still omits `selector_index_digest`, `source_root_digest`, `compiler_pin`,
   `edition` and `rights` required by `P6A` §37.4; `G-QUAL-3` (§18.5) and `GATE-MATDB-01` (§18.8) omit the
   selector index, the two-program swapped-claim negative, the `2/2` independent builds, and `P8` §45.3's
   two exit stages (`M0 exit WP-10/BD-021`, `M1 exit WP-12/BD-026` with fixed-fixture fallback receipt,
   kill `KILL-PROG-MATDB`, `ADJ-R1-2/3`).
2. `QualificationReceipt` is returned by `QualificationService::evaluate_use` (§18.4), referenced in
   `INV-QUAL-1` (§18.5), and embedded directly in `P4.md` §29 (`qualification: QualificationReceipt`), yet
   never defined as a struct in §18.4.
3. `CatalogClaimIdentity`, `ApprovalRevision` and `QualificationRequest` use `AggTime` (a Sim event-queue
   logical tick `{ tick, phase, sequence }` in `P2` §9.4) and undefined `TimeInterval`, instead of `P2`
   §9.4's real-world `ObservationTime` and `HalfOpenInterval`.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -1047,7 +1047,7 @@
     pub issuer: AuthorityId, pub agency_catalog_program: ProgramKey,
     pub table_id: String, pub column_id: String, pub method_edition: MethodEditionId,
     pub producer_code: String, pub material_code: String, // string IDs; preserve leading zeros
-    pub published_at: AggTime, pub valid_until: Option<AggTime>,
+    pub published_at: ObservationTime, pub valid_until: Option<ObservationTime>,
     pub project_testing_flagged: bool, // per-property '*' flag
 }
 pub enum ApprovalState {
@@ -1056,7 +1056,7 @@
 pub struct ApprovalRevision {
     pub revision_id: ApprovalRevisionId, pub site_id: SiteId, pub domain_id: Option<DepositDomainId>,
     pub catalog_id: CatalogClaimIdentity, pub product_use: ProductUseId, pub state: ApprovalState,
-    pub effective: TimeInterval, pub source_snapshot: SourceSnapshotId,
+    pub effective: HalfOpenInterval, pub source_snapshot: SourceSnapshotId,
     pub supersedes: Option<ApprovalRevisionId>,
 }
 pub enum SpecCheckOutcome {
@@ -1065,15 +1065,21 @@
     Indeterminate { gaps: Vec<CriterionGap>, recommended_test: MethodEditionId },
 }
 pub struct AggdbBundleManifest {
-    pub bundle_id: BundleId, pub material_pack_v3_digest: Digest,
+    pub bundle_id: BundleId, pub source_root_digest: Digest, pub material_pack_v3_digest: Digest,
     pub constitutive_pack_v1_digest: Option<Digest>, // separate v1 constitutive-v1 (ADJ-X1-1)
-    pub compiler_semantics_version: u32, pub usage_receipt_blake3: [u8; 32], // full 32 bytes
-    pub licence_tier: LicenceTier,
+    pub selector_index_digest: Digest,               // canonical CatalogClaimIdentity+property index (§37.4)
+    pub compiler_pin: SourcePin, pub compiler_semantics_version: u32, pub edition: EditionId,
+    pub usage_receipt_blake3: [u8; 32], pub licence_tier: LicenceTier, pub rights: UseScopeRef,
 }
 pub struct QualificationRequest {
     pub lot: LotId, pub lot_revision: RevisionId, pub spec: ProductSpecId, pub spec_revision: RevisionId,
     pub product_use: ProductUseId, pub project: Option<CustomerProjectId>,
-    pub ship_at: AggTime, pub evidence_cut: EvidenceCutId,
+    pub ship_at: ObservationTime, pub evidence_cut: EvidenceCutId,
+}
+pub struct QualificationReceipt { // persisted in fquarry-core::contract; consumed by §18, §20, §29
+    pub receipt_digest: Digest, pub request: QualificationRequest, pub outcome: SpecCheckOutcome,
+    pub approval_revision: ApprovalRevisionId, pub cited_assays: Vec<RevisionId>,
+    pub earliest_expiry: ObservationTime, pub no_claim: NoClaimFlags,
 }
 pub trait QualificationService {
     fn evaluate_use(&self, req: QualificationRequest) -> Result<QualificationReceipt, Refusal>;
@@ -1102,8 +1108,8 @@
 - **G-QUAL-2 (Blend additivity & false-friend guard).** Inspects property keys, method editions, `ShapeBasis`,
   `SgNumeratorBasis` and sieve alignment before computing any blend (`FQUARRY-REF-115` / `116`).
 - **G-QUAL-3 (Pack format & catalogue identity guard).** Verifies `AggdbBundleManifest` separation (v3 material
-  + v1 constitutive), `xtask matdb-pack` parity, full `CatalogClaimIdentity` and licence tier before admitting
-  any pack (`FQUARRY-REF-872` / `873`).
+  + v1 constitutive), canonical `selector_index_digest` binding (rejecting duplicate/ambiguous keys, missing
+  selectors or dangling/swapped claim IDs; §37.4), `xtask matdb-pack` parity and rights (`FQUARRY-REF-872/873`).
 
 ### 18.6 Refusals
 
@@ -1153,11 +1159,13 @@
   3. *Shipment cut:* a conditional-source lot passes with the matching project assay. The same assay on an
      unrelated project, blended lot revision or missing criterion cannot release it. A suspension effective
      between planning and fulfillment holds the lot in §33 even if the earlier LP receipt was valid.
-- **TARGET · GATE-MATDB-01 (M0–M1, `aggdb` dual-pack compiler parity, ADJ-X1-1).** Before any bulk authoring,
-  compile one lawful positive v3 `material-tsv-v1` pack (e.g., TxDOT `0713409/018`) and one separate v1
-  `constitutive-v1` pack under pinned `xtask matdb-pack` (semantics v13), read back byte-identical claim IDs,
-  values, units and 32-byte BLAKE3 usage receipts, and prove negative fixtures fail (`v3 + constitutive-v1` →
-  `FQUARRY-REF-873`, wrong-program / missing-axis → `872`, numeric CoTE → `204`, `Validated` promotion → `210`).
+- **TARGET · GATE-MATDB-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-026`; kill `KILL-PROG-MATDB`, §37.7).**
+  At M0, before bulk authoring, build 2/2 independent packs (lawful v3 `material-tsv-v1` + v1 `constitutive-v1`
+  under pinned `xtask matdb-pack` semantics v13), bind `selector_index_digest` across two programs on identical
+  producer/material/property (refusing a swapped claim mapping), read back byte-identical IDs, values, units and
+  32-byte BLAKE3 usage receipts, and fail 5/5 negatives (mixed profile → `873`, wrong program or missing
+  selector → `872`, numeric CoTE → `204`, `Validated` promotion → `210`). At M1 (`WP-12/BD-026`), verify the M1
+  loader path or an admitted fixed-fixture fallback with its own receipt (`ADJ-R1-2/3`, `GateVerdict::Pass`).
 - **KILL-QUAL-UPSTREAM.** If upstream FrankenSim rights, redistribution terms or maintainer acceptance block the
   `data/aggdb/upstream/` feeder, keep `aggdb` strictly local in `data/aggdb/local/` (resurrected `H-B1-C` local
   subcase, ADJ-X1-1) without blocking M1 `Analog-Limestone-01` or M2 DOT qualified-supply graphs.
~~~

### R2-agy_2-03 — Clean up `ExtractionEvent` after R1 multi-source debits and add `effect_key` and water credits

Round 1 (`R1-cod_2-02`) added `source_debits: Vec<ExtractionSourceDebit>` (each carrying its own
`(domain_id, expected_revision, bank_dry_st, bank_water_st, material_role)`) and updated `INV-BLAST-1` to
require atomic multi-domain debits under one `DomainEffectKey` plus named water-only movements (`INV-P9`).
However, `ExtractionEvent` (§15.4) still retains the pre-R1 singular `domain_id: DepositDomainId` and
`expected_head: RevisionId`, creating an ambiguous dual source of truth on multi-domain clay/host-rock
extractions, while omitting both `effect_key: DomainEffectKey` (needed for idempotent retry in `§15.8`
item 3) and a typed `water_movements` field for dewatering/runoff water balance. Replace the stale
singular domain fields with `effect_key` + `expected_site_head: JournalDigest` and add `WaterMovementCredit`.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -310,10 +310,10 @@
     FaciesPriorOnly { domain_id: DepositDomainId },
 }
 pub struct ExtractionEvent {
-    pub event_id: ExtractionEventId, pub domain_id: DepositDomainId, pub expected_head: RevisionId,
+    pub event_id: ExtractionEventId, pub effect_key: DomainEffectKey, pub expected_site_head: JournalDigest,
     pub shot_id: Option<ShotId>, pub occurred_at: AggTime, pub source_debits: Vec<ExtractionSourceDebit>,
-    pub rom_parcel_id: ParcelId,
-    pub oversize_parcel_id: Option<ParcelId>, pub waste_spoil_parcel_id: Option<ParcelId>,
+    pub rom_parcel_id: ParcelId, pub oversize_parcel_id: Option<ParcelId>,
+    pub waste_spoil_parcel_id: Option<ParcelId>, pub water_movements: Vec<WaterMovementCredit>,
     pub rom_psd_evidence: FragmentationEvidence, pub stripping_phase_tag: StrippingPhaseTag,
     pub direct_drill_blast_cost: Money, pub oversize_hammer_hours: ClaimRecord,
     pub no_claim: NoClaimFlags, // geotechnical_signoff = false, regulatory_compliance_claim = false
@@ -323,6 +323,7 @@
     pub domain_id: DepositDomainId, pub expected_revision: RevisionId,
     pub bank_dry_st: Qty, pub bank_water_st: Qty, pub material_role: ExtractionMaterialRole,
 }
+pub struct WaterMovementCredit { pub sink_or_node: CustodyNodeId, pub water_st: Qty }
 pub trait ExtractionService {
     fn check_blast_limits(&self, prop: &BlastDesignProposal) -> Result<BlastLimitCertificate, Refusal>;
     fn record_extraction(&self, ev: ExtractionEvent, cut: EvidenceCutId) -> Result<ParcelId, Refusal>;
~~~

### R2-agy_2-04 — Align all `P3A` gates with `P8` §45.3–§47 stages, `GateVerdict::Pass`, and `WP-21` M2 wash

Auditing every `P3A` gate against `P8_lead.md` §45.3–§47 and new rulings `ADJ-R1-2` and `ADJ-R1-3` reveals
five stage/owner mismatches and one milestone contradiction:

1. **M2 manufactured-sand wash contradiction (`WP-21` vs `ADR-WASH-01` / `OPEN-WASH-1`):** `P8_lead.md`
   §46.2 (`WP-21`, M2) explicitly requires *"a T0-qualified manufactured-sand recipe with closed water and
   fines constraints in `fquarry-plant`"*, whereas `P3A` §16.3 (`ADR-WASH-01`), §16.8 (`GATE-PLANT-01`) and
   §16.9 (`OPEN-WASH-1`) defer all wash modeling, water-closure fixtures and bathymetry decisions to M3
   `WP-25`. Reconcile §16 so `WP-21` (M2) delivers the single T0 manufactured-sand recipe with closed water
   and fines inside `fquarry-plant::wash` before `WP-25` (M3) splits `fquarry-wash` for full FA-3.
2. **Undifferentiated `(M0–M1)` blocks violating `ADJ-R1-2`:** `GATE-DEP-01`, `GATE-BLAST-01`,
   `GATE-TALLY-01` and `GATE-QUAL-01` lack explicit separation of their `M0 exit` (`WP-10/BD-021`) and
   `M1 exit` (`WP-14/BD-030`, `WP-13/BD-029`, `WP-12/BD-027`) stages and WP/BD owners.
3. **Unmarked `capability` vs `exit` stages (`ADJ-R1-2`):** `GATE-DEP-02` (`M3 capability`, `WP-25/BD-046`),
   `GATE-PLANT-02` (`M1 exit`, `WP-14/BD-033`, `KILL-PLANT-PROMOTE`), and `GATE-PLANT-03` (`M2 FA-1`
   capability `WP-23/BD-045`; `M3 FA-3` capability `WP-25/BD-046`; independent FA-3 water closure keeps its
   own disposition per `P7` §42.3) do not state their `P8` §45.3 stage class, WP/BD, or kill linkage.
4. **Cross-gate leakage in `GATE-BLAST-01` and `GATE-TALLY-01`:** `GATE-BLAST-01` item 3 still says
   `Verify KA-AGG-07` (`KA-AGG-07` is `DR1:338` deepening owned by `GATE-DEP-01` §14.8, not `P8` L73), and
   `GATE-TALLY-01` item 3 bundles the 6-link signed wedge trace (`GATE-GYM-01`, `WP-17/BD-041`) into
   `WP-13/BD-029`.
5. **Verifier independence (`ADJ-R1-3`):** Bind every stage explicitly to verifier `GateVerdict::Pass`
   rather than producer `PassSelfVerified`.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -177,8 +177,9 @@
 
 ### 14.8 Gates and kills
 
-- **TARGET · GATE-DEP-01 (M0–M1, deterministic known answers & conservation).** Must reproduce bit-identically on
-  x86_64 and arm64:
+- **TARGET · GATE-DEP-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-030`; `ADJ-R1-2/3`).** M0 verifies
+  bit-identical known answers and mass-closure controls on x86_64/arm64; M1 verifies deposit and rights
+  predicates on the normal `fquarry-plant` path (each stage closes only on verifier `GateVerdict::Pass`):
   - **KA-AGG-14** (`DR1:89`, B5 Test 4): from 255.0 Mst gross in-place with sequential losses −10%, −8%, −5%, −4%,
     −3%, `BridgeFormula::AdditiveSequential` yields exactly `255.0 × 0.70 = 178.50 Mst` and
     `BridgeFormula::Multiplicative` yields `255.0 × 0.90 × 0.92 × 0.95 × 0.96 × 0.97 = 186.7828896 Mst`
@@ -190,10 +191,10 @@
   - **G-HALL-4-AGG & rights fixtures:** missing FY-end price basis or spec basis fires `FQUARRY-REF-111`; crossing
     setback or expired lease fires `FQUARRY-REF-801`; opening + revisions − extracted = closing holds to
     `≤ max(0.001 kg, 1e-8 × largest term)` on dry mass.
-- **TARGET · GATE-DEP-02 (M3, optional block model admission).** Compare face/facies-only support against a
-  candidate 3D block realization on held-out bench/facies data through the same extraction planner. Admit the block
-  overlay only if it delivers a pre-registered gain in net value or quality-rejection robustness after drilling and
-  modelling costs on a decision fixed before training (B2 §6.7, X5 §4).
+- **TARGET · GATE-DEP-02 (M3 capability `WP-25/BD-046`; kill `KILL-DEP-BLOCK`).** Compare face/facies-only
+  support against a candidate 3D block realization on held-out bench/facies data through the same extraction
+  planner. Admit the overlay only on a pre-registered gain in net value or rejection robustness after drilling
+  and modelling costs (`GateVerdict::Pass`; capability failure keeps M3 exit intact, `ADJ-R1-2/3`, B2 §6.7).
 - **KILL-DEP-BLOCK.** If `GATE-DEP-02` fails or drilling/assay density does not support sub-bench variance, keep
   `BenchFace` / `PitFacies` as sole production support and refuse selective block claims (`FQUARRY-REF-802`).
 
@@ -377,7 +378,9 @@
 
 ### 15.8 Gates and kills
 
-- **TARGET · GATE-BLAST-01 (M0–M1, blast limits, fragmentation challenge & conservation).** Deterministic fixtures:
+- **TARGET · GATE-BLAST-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-030`; kill `KILL-BLAST-FRAG`).** M0
+  verifies deterministic PPV/`Ds` boundaries and extraction closure; M1 runs limits and fragmentation challenge
+  on the normal path (`ADJ-R1-2/3`, verifier `GateVerdict::Pass`). Fixtures:
   1. *Reference instrument (30 CFR §816.67) boundary tests:* at `D = 250 ft` (`Ds = 50`), `W = 25.0 lb` passes and
      `W = 25.1 lb` triggers `FQUARRY-REF-815` (exit 7); at `D = 550 ft` (`Ds = 55`), `W = 100.0 lb` passes and
      `100.1 lb` refuses; at `D = 6,500 ft` (`Ds = 65`), `W = 10,000 lb` passes and `10,001 lb` refuses; airblast
@@ -388,7 +391,8 @@
   3. *Extraction conservation & retry:* a synthetic event debits 100 bank dry st including 5 dry st of clay and
      credits 90 dry st ROM, 8 dry st oversize and 2 dry st spoil. Balance source and destination water separately.
      Move the clay to a second domain and require its debit in the same commit. Refuse a stale second revision
-     before any debit and replay an exact retry without another debit (§13). Verify KA-AGG-07 and tagged PA prior.
+     before any debit and replay an exact retry under `effect_key` without another debit (§13). Verify the
+     tagged PA prior (`KA-AGG-07` deepening burden is verified in `GATE-DEP-01` §14.8).
 - **KILL-BLAST-FRAG.** If calibrated Swebrec/Kuz–Ram fragmentation models fail to beat empirical facies ROM priors
   on held-out primary-crusher throughput, oversize rehandle and fines yield in M2 shadow/sealed tests, retire
   parametric blast-to-PSD prediction to an optional stress generator and keep empirical facies ROM envelopes plus
@@ -504,9 +508,11 @@
 on the actual shared 12-P-core host with a load factor; confine T2 dynamic stepping to single-site `Dispatch` and
 `Campaign` stress episodes, never multi-site `FA-2`/`FA-4` sweeps (ADJ-X5-5).
 
-**ADR-WASH-01 · Closed water and settled-fines pond state for FA-3 (M3).** Place washing (`wet screen`, Plitt
-hydrocyclone classification, sand dewatering screws, thickener/filter press and settling ponds) in
-`fquarry-plant::wash` (split to `fquarry-wash` at M3, ADJ-P-1). Conserve dry solids and water independently across
+**ADR-WASH-01 · Closed water and settled-fines pond state (M2 T0 sand `WP-21`; M3 FA-3 `WP-25`).** Place
+washing (`wet screen`, Plitt hydrocyclone classification, sand dewatering screws, thickener/filter press and
+settling ponds) in `fquarry-plant::wash` — starting at M2 (`WP-21`) with a single T0-qualified manufactured-sand
+recipe under closed water and fines constraints, then splitting to `fquarry-wash` at M3 (`WP-25`, ADJ-P-1) for
+full FA-3 campaign optimization. Conserve dry solids and water independently across
 feed moisture, make-up water, clarified recycle, product retained moisture, pond sludge water, evaporation, seepage
 and permitted discharge (X5 §3.3). Track pond working volume, settled-solids dry mass and bulk consolidation density
 as hard constraints in the Campaign LP; unknown or conflicted headroom excludes affected wash actions (INV-P6).
@@ -624,9 +630,11 @@
 
 ### 16.8 Gates and kills
 
-- **TARGET · GATE-PLANT-01 (M0 oracle fixtures; M1 T0 and campaign parity).** WP-10/BD-021 run the M0 controls
-  offline. WP-14/BD-031 require parity for the production T0 and campaign path at M1. Whiten product admission
-  remains in WP-23 at M2 and wash admission in WP-25 at M3. Use `B2_refuters.py`, `x5_b2_audit.py` and
+- **TARGET · GATE-PLANT-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-031`; `ADJ-R1-2/3`).** M0 runs the
+  oracle fixtures offline; M1 requires parity on the production T0 and campaign path (`GateVerdict::Pass`). M2
+  `WP-21` admits one T0 manufactured-sand recipe with closed water/fines in `fquarry-plant::wash`; Whiten
+  promotion stays in `WP-23` (M2) and full FA-3 wash split in `WP-25` (M3). Use `B2_refuters.py`,
+  `x5_b2_audit.py` and
   `b1_whiten_circuit_test.py` for the corresponding fixtures. The fixture LP checks `≤ 1e-7` residual and
   finite differences within `$0.01/h` or `$0.01/dry st` of the dual. Open physical balances fail closure.
   1. *R2 §2.17 LP Cases A–C + X5 Cases D–E (ADJ-X5-4):*
@@ -646,19 +654,20 @@
   3. *FA-3 LP arithmetic and negative water control:* reproduce `$4,704` with `π_H = $428/h, π_water = $3.20/m³`
      and `$4,222.50` with `π_H = $0/h, π_water = $6.7667/m³, π_pond = $17.8333/dry st`. The recipe fixture
      leaves `21.12` and `52.44 m³/h` unaccounted for in Selective and Recovery mode (`x5_b2_audit.py` §2).
-     Require refusal of both open balances. WP-25 supplies a separate mode-by-mode water closure fixture before
-     FA-3 admission, with every stream and state change declared and no residual sink.
-- **TARGET · GATE-PLANT-02 (M1, wedge T0 trace, predictive coverage & microbenchmark).** Close the signed M1
+     Require refusal of both open balances. `WP-21` (M2) supplies the closed water/fines fixture for the T0
+     manufactured-sand recipe; `WP-25` (M3) supplies full mode-by-mode FA-3 water closure with no residual sink.
+- **TARGET · GATE-PLANT-02 (M1 exit `WP-14/BD-033`; kill `KILL-PLANT-PROMOTE`).** Close the signed M1
   `Analog-Limestone-01` 4-SKU T0 trace (ADJ-X2-1); freeze a 90% joint predictive slate region achieving `170–190`
   covered out of `200` independent episodes (`P(pass | p=0.90) = 0.986963`, `P(pass | p=0.80) = 0.043022`,
   `x5_b2_audit.py` §8); and measure actual CPU s/plant-day per tier on the 12-P-core host to lock the M2 compute
-  envelope (ADJ-X5-5).
-- **TARGET · GATE-PLANT-03 (M2 FA-1 / M3 FA-3, T0→T1→T2 promotion & paired regret).** Replaces B2's `0/72 × 2`
-  gate (ADJ-X5-2): allow **≤ 1 unflagged reversal in 100 independent stress episodes per archetype** (per-archetype
-  `P(pass | p_miss = 0.5%) = 0.9102`, joint `0.8284`; `P(pass | p_miss = 5%) = 0.0371`, joint `0.0014`,
-  `x5_b2_audit.py` §3) or a registered e-process, plus `≥ 80%` routine actionable coverage, zero hard-limit
-  regressions, lower paired regret than T0 after compute/measurement costs (margin `$100/day` P0 synthetic), and
-  paired wall time within the host 12-P-core cap. `FA-1` gates at M2; `FA-3` gates at M3.
+  envelope (ADJ-X5-5, `GateVerdict::Pass`).
+- **TARGET · GATE-PLANT-03 (M2 FA-1 capability `WP-23/BD-045`; M3 FA-3 capability `WP-25/BD-046`; kill
+  `KILL-PLANT-PROMOTE`).** Replaces B2's `0/72 × 2` gate (ADJ-X5-2): allow **≤ 1 unflagged reversal in 100
+  independent stress episodes per archetype** (per-archetype `P(pass | p_miss = 0.5%) = 0.9102`, joint `0.8284`;
+  `P(pass | p_miss = 5%) = 0.0371`, joint `0.0014`, `x5_b2_audit.py` §3) or a registered e-process, plus `≥ 80%`
+  routine actionable coverage, zero hard-limit regressions, lower paired regret than T0 after compute/measurement
+  costs (`$100/day` P0 synthetic), and paired wall time within the 12-P-core cap (`ADJ-R1-2/3`; independent FA-3
+  water closure keeps its own disposition per §42.3).
 - **KILL-PLANT-PROMOTE.** If `GATE-PLANT-03` exceeds `1/100` misses, loses paired regret, or overruns the 12-P-core
   budget, retire automatic promotion in that lane and stay on `H-B2-D` empirical feasible envelopes + declared T0
   regime cards; re-admit only on a fresh untouched suite after a documented operator change.
@@ -671,7 +680,7 @@
 |---|---|---|---|
 | OPEN-PLANT-1 | Plant lead | M2 | Site crusher `K1..K3`, Karra & shape cards stay priors until sampled. |
 | OPEN-PLANT-2 | Perf lead | M1 | Measured 12-P-core CPU s/day sets M2 cap; T2 stays single-site stress only. |
-| OPEN-WASH-1 | Wash lead | M3 | Unknown/stale pond bathymetry or settled density blocks wash campaigns (`832`). |
+| OPEN-WASH-1 | Wash lead | M2/M3 | Unknown/stale pond bathymetry/density blocks M2 T0 sand & M3 FA-3 (`832`). |
 
 ### 16.10 What it does not claim
 
@@ -877,8 +886,10 @@
 
 ### 17.8 Gates and kills
 
-- **TARGET · GATE-TALLY-01 (M0–M1, reconciliation known answers, coverage, power & wedge trace).**
-  1. *Deterministic fixtures (`B2_refuters.py`, `x5_b2_audit.py` §5):* reproduce R2 linear replay (`99,600.3007 /
+- **TARGET · GATE-TALLY-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-13/BD-029`; kill `KILL-TALLY-COV`).** Each
+  stage requires independent verifier `GateVerdict::Pass` (`ADJ-R1-2/3`):
+  1. *M0 exit deterministic fixtures (`WP-10/BD-021`, `B2_refuters.py`, `x5_b2_audit.py` §5):* reproduce R2 linear
+     replay (`99,600.3007 /
      92,001.5036 / 7,598.7971 dry st`, `χ² = 0.355288, p = 0.551135`), injected 12,000 dry st gross error
      (`χ² = 12.790377, p = 0.000348`, `MDB_80 = 11,467 dry st`, `2.46%` power at 2,000 dry st), rank-1→rank-2
      reference-row lift, moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`), empty-pile `I ≥ 0`
@@ -886,13 +897,11 @@
      and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill it, replay after
      lost acknowledgement and then settle. Require 40 dry st remaining and one custody event. A stale second
      reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
-  2. *Monte-Carlo calibration & negative control (M1, E226, L12):* across `≥ 200` independent replicates of seeded
-     belt-scale drift (+4%) and moisture/density bias, require `85–95%` empirical 90% CI coverage (kill band
-     `80–97%`), `≥ 80%` detection power at the predeclared material bias, `0` silent plugs, and a **dead-detector
-     negative control** proving the gate fails if gross-error testing is disabled.
-  3. *M1 wedge exit (ADJ-X2-1):* one frozen, signed end-to-end trace — Tally reconciliation → T0 slate LP →
-     feasible load reservation → dispatch fulfilment → receipt → independent verifier — through `fquarry-sealer`
-     with a live `Cx` call site.
+  2. *M1 exit calibration, negative control & trace (`WP-13/BD-029`, E226, L12):* across `≥ 200` independent
+     replicates of seeded belt-scale drift (+4%) and moisture/density bias, require `85–95%` empirical 90% CI
+     coverage (kill band `80–97%`), `≥ 80%` detection power at the predeclared material bias, `0` silent plugs, a
+     **dead-detector negative control** proving failure when gross-error testing is disabled, and the Tally
+     custody/reconciliation trace (the full 6-link signed wedge trace exits under `GATE-GYM-01`, `WP-17/BD-041`).
 - **KILL-TALLY-COV.** If empirical 90% CI coverage falls outside `80–97%` after one documented covariance fix cycle
   or the dead-detector negative control passes spuriously, disable automated bias attribution, hold affected piles
   at residual-only `Conflicted` intervals, and block clean accounting close on those SKUs until requalified.
@@ -1140,7 +1149,8 @@
 
 ### 18.8 Gates and kills
 
-- **TARGET · GATE-QUAL-01 (M0–M1, qualification known answers & refuters).** Deterministic controls:
+- **TARGET · GATE-QUAL-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-027`; `ADJ-R1-2/3`).** M0 runs items 1–2
+  offline; M1 runs item 3 effective-dated approvals on the wedge path (`GateVerdict::Pass`). Controls:
   1. *Blend & basis fixtures (`B2_refuters.py`, `x5_b2_audit.py` §6):* C117 fines `60@20% + 40@5% = 14.0%`, shape
      `40@25% + 20@5% = 18.33%`, `G_sb,SSD = 2.7246` (vs `G_sb,OD = 2.6765`); averaging LA/soundness/Micro-Deval/ASR
      or swapping `C131↔C535` / `Na↔Mg` / `C1260→C1293` / D4791 mass↔count fires `FQUARRY-REF-115` or `116`.
@@ -1215,7 +1225,7 @@
 ADR-PLANT-02 | Lot-indexed Campaign LP, explicit pi_H/kappa/mu + directional duals, std exact LP | §16.3
 ADR-PLANT-03 | Candidate M2 T1 owned Whiten with bypass, triangular loop, Karra and stage shape | §16.3
 ADR-PLANT-04 | Evidence-gated T0->T1->T2 promotion operator and 12-P-core single-site T2 cap | §16.3
-ADR-WASH-01 | Closed wash-water and settled-fines pond state for FA-3 at M3 (fquarry-wash) | §16.3
+ADR-WASH-01 | Closed wash-water/pond state: M2 T0 sand (WP-21) and M3 FA-3 fquarry-wash (WP-25) | §16.3
 INV-PLANT-1 | Dry solids and water conserved across slates, Whiten, screens and wash steps | §16.5
 INV-PLANT-2 | Lot-shared q_{l->j,k} exclusivity and §18 eligibility before any SKU flow | §16.5
 INV-PLANT-3 | Typed pi_H/kappa/mu duals with validity ranges and directional degenerate bounds | §16.5
~~~

### R2-agy_2-05 — Register `extract sample-fines` and align all `P3A` refusal remedies with `§x.7` and `P6A` §37.6

`P6A` §36.5 `G-SCOPE-1` and §36.7 `GATE-SCOPE-01` explicitly parse every executable refusal remedy at its
admitted milestone and include an unparseable refusal remedy as a required CI negative control. In `P3A`:

1. **Phantom verb:** `FQUARRY-REF-816` (§15.6) routes to `fquarry extract sample-fines --parcel ID`, which
   appears in zero verb tables across all 19 plan parts even though §15.7 prose states agents purchase fines
   samples in `Sim`. Register `fquarry extract sample-fines --parcel ID --method C117|C136 --expect-head
   DIGEST --mandate ID --json` in §15.7 and update `FQUARRY-REF-816`.
2. **Cross-part drift against `P6A` §37.6:** §18.6 omits `--property KEY` on `FQUARRY-REF-116`, `--raw-only`
   on `FQUARRY-REF-204`, `--spec ID` on `FQUARRY-REF-210`, `--manifest PATH` on `FQUARRY-REF-872/873`, and
   `--explain` on `FQUARRY-REF-831`, while §18.7 omits `--property`, `--list-methods`, `--raw-only` on
   `aggdb query` and `--validate` on `aggdb compile-pack`.
3. **Missing required flags on local remedies:** §§14.6–18.6 omit required flags declared in §§14.7–18.7
   (`--formula`/`--price-basis`, `--as-of`, `--tons-dry`/`--cut`, `--feed-parcel`/`--tier`, `--decision`/
   `--budget`, `--recipe`/`--window`, `--constraint`, `--alpha`, `--base-rev`, `--lots ID:QTY,...`/`--spec`,
   `--ship-at`/`--cut`, `--authority`/`--as-of`), and §16.7 restricts `--decision` to `campaign` while §17.6
   and §18.6 also invoke `evidence rank-measurements`. Updating §§14.6–18.7 makes all 24 `P3A` refusal
   remedies parseable under `G-SCOPE-1`.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -153,10 +153,10 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-110 | 3 | No `BridgeFormula`, double cut or mixed basis | `fquarry deposit build-bridge --site ID` |
+| FQUARRY-REF-110 | 3 | No `BridgeFormula`, double cut or mixed basis | `fquarry deposit build-bridge --site ID --formula multiplicative --price-basis ID` |
 | FQUARRY-REF-111 | 3 | `G-HALL-4-AGG` lacks spec, price or 10% check | `fquarry deposit check-sk1300 --snapshot ID` |
-| FQUARRY-REF-801 | 3 | Extraction hits permit, depth, setback/lease | `fquarry deposit inspect-rights --site ID` |
-| FQUARRY-REF-802 | 4 | Block claim from bench without block model/CoS | `fquarry deposit project-feed --domain ID` |
+| FQUARRY-REF-801 | 3 | Extraction hits permit, depth, setback/lease | `fquarry deposit inspect-rights --site ID --as-of TIME` |
+| FQUARRY-REF-802 | 4 | Block claim from bench without block model/CoS | `fquarry deposit project-feed --domain ID --tons-dry QTY --cut DIGEST` |
 
 ### 14.7 Verbs
 
@@ -354,9 +354,9 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-815 | 7 | Shot exceeds PPV, `W=(D/Ds)²`, airblast/flyrock | `fquarry blast check-limits --proposal ID` |
-| FQUARRY-REF-816 | 4 | Image-only ROM lacks fines sample or out of box | `fquarry extract sample-fines --parcel ID` |
-| FQUARRY-REF-817 | 6 | Bench precedence, double debit or stale head | `fquarry deposit inspect-rights --site ID` |
+| FQUARRY-REF-815 | 7 | Shot exceeds PPV, `W=(D/Ds)²`, airblast/flyrock | `fquarry blast check-limits --proposal ID --explain` |
+| FQUARRY-REF-816 | 4 | Image-only ROM lacks fines sample or out of box | `fquarry extract sample-fines --parcel ID --method C117 --expect-head DIGEST --mandate ID` |
+| FQUARRY-REF-817 | 6 | Bench precedence, double debit or stale head | `fquarry deposit inspect-rights --site ID --as-of TIME` |
 
 ### 15.7 Verbs
 
@@ -365,6 +365,7 @@
 fquarry blast check-limits --proposal ID --explain --json
 fquarry extract record-shot --proposal ID --expect-head DIGEST --mandate ID --json
 fquarry extract record-strip --domain ID --volume-bcy QTY --phase dev|prod|reclaim --mandate ID --json
+fquarry extract sample-fines --parcel ID --method C117|C136 --expect-head DIGEST --mandate ID --json
 fquarry extract load-rom --parcel ID --target-hopper ID --tons-dry QTY --mandate ID --json
 ```
 
@@ -597,21 +598,21 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-117 | 3 | Created mass, neg stock, double-sell or water | `fquarry plant evaluate-slate --regime ID` |
-| FQUARRY-REF-830 | 4 | Feed, moisture, wear or CL outside regime | `fquarry evidence rank-measurements --site ID` |
-| FQUARRY-REF-831 | 3 | Trapped class, cavity/moisture or solver fail | `fquarry plant compare-tiers --regime ID` |
-| FQUARRY-REF-832 | 3 | Wash draw/fines breach permit or unknown headroom | `fquarry plant wash-balance --site ID` |
-| FQUARRY-REF-833 | 4 | LP infeasible, uncertified or disagreement | `fquarry campaign explain-constraint --plan ID` |
+| FQUARRY-REF-117 | 3 | Created mass, neg stock, double-sell or water | `fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier t0` |
+| FQUARRY-REF-830 | 4 | Feed, moisture, wear or CL outside regime | `fquarry evidence rank-measurements --site ID --decision campaign --budget USD` |
+| FQUARRY-REF-831 | 3 | Trapped class, cavity/moisture or solver fail | `fquarry plant compare-tiers --regime ID --explain` |
+| FQUARRY-REF-832 | 3 | Wash draw/fines breach permit or unknown headroom | `fquarry plant wash-balance --site ID --recipe ID --window FROM..TO` |
+| FQUARRY-REF-833 | 4 | LP infeasible, uncertified or disagreement | `fquarry campaign explain-constraint --plan ID --constraint KEY` |
 
 ### 16.7 Verbs
 
 ```text
 fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier t0|t1|t2 --json
-fquarry plant compare-tiers --regime ID --window FROM..TO --explain --json
+fquarry plant compare-tiers --regime ID [--window FROM..TO] --explain --json
 fquarry campaign plan --site ID --horizon WINDOWS --price-deck ID --cut DIGEST --json
 fquarry campaign explain-constraint --plan ID --constraint KEY --json
 fquarry plant wash-balance --site ID --recipe ID --window FROM..TO --json
-fquarry evidence rank-measurements --site ID --decision campaign --budget USD --json
+fquarry evidence rank-measurements --site ID --decision campaign|tally|quality --budget USD --json
 ```
 
 **DESIGN** Envelopes return `JointSlate`, `CampaignLpSolution`, `DirectionalDual`s, active hard limits, tier and
@@ -850,11 +851,11 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-117 | 3 | Manufactured mass, negative stock or unclosed bal | `fquarry inventory reconcile --site ID` |
-| FQUARRY-REF-850 | 6 | Ticket/belt gap, void, wrong SKU or circular | `fquarry tally audit-tickets --batch ID` |
-| FQUARRY-REF-851 | 4 | Rank deficit, `abs(corr)>0.8` or low MDB | `fquarry evidence rank-measurements --site ID` |
+| FQUARRY-REF-117 | 3 | Manufactured mass, negative stock or unclosed bal | `fquarry inventory reconcile --site ID --window FROM..TO --alpha 0.01` |
+| FQUARRY-REF-850 | 6 | Ticket/belt gap, void, wrong SKU or circular | `fquarry tally audit-tickets --batch ID --explain` |
+| FQUARRY-REF-851 | 4 | Rank deficit, `abs(corr)>0.8` or low MDB | `fquarry evidence rank-measurements --site ID --decision tally --budget USD` |
 | FQUARRY-REF-852 | 6 | Gross-error `χ²` or `I≥0` fail (`Conflicted`) | `fquarry inventory inspect-conflict --conflict ID` |
-| FQUARRY-REF-853 | 3 | Within-noise survey or datum/base mismatch | `fquarry inventory survey-check --survey ID` |
+| FQUARRY-REF-853 | 3 | Within-noise survey or datum/base mismatch | `fquarry inventory survey-check --survey ID --base-rev ID` |
 
 ### 17.7 Verbs
 
@@ -1109,14 +1110,14 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-115 | 3 | Non-additive avg (`LA`/`C88`/`ASR`) or SG/D4791 | `fquarry quality preview-blend --lots IDS` |
-| FQUARRY-REF-116 | 3 | Cross-method/false-friend swap or non-APL approval | `fquarry aggdb query --list-methods` |
-| FQUARRY-REF-204 | 3 | Numeric CoTE before unit verified (`OPEN-MATDB-1`) | `fquarry aggdb query --property cote` |
-| FQUARRY-REF-210 | 3 | `aggdb`/`matdb` promoted above `Estimated` (§37) | `fquarry quality evaluate-use --lot ID` |
-| FQUARRY-REF-870 | 3 | Approval expired, suspended, wrong program/absent | `fquarry approvals inspect --site ID` |
-| FQUARRY-REF-871 | 4 | Missing criterion/project test or indeterminate margin | `fquarry evidence rank-measurements --site ID` |
-| FQUARRY-REF-872 | 3 | Card missing program, table, column, edition/`*` | `fquarry aggdb compile-pack --validate` |
-| FQUARRY-REF-873 | 3 | Mixed profile, v2+ `constitutive`, parity fail | `fquarry aggdb compile-pack --check-parity` |
+| FQUARRY-REF-115 | 3 | Non-additive avg (`LA`/`C88`/`ASR`) or SG/D4791 | `fquarry quality preview-blend --lots ID:QTY,... --spec ID` |
+| FQUARRY-REF-116 | 3 | Cross-method/false-friend swap or non-APL approval | `fquarry aggdb query --property KEY --list-methods` |
+| FQUARRY-REF-204 | 3 | Numeric CoTE before unit verified (`OPEN-MATDB-1`) | `fquarry aggdb query --property cote --raw-only` |
+| FQUARRY-REF-210 | 3 | `aggdb`/`matdb` promoted above `Estimated` (§37) | `fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME --cut DIGEST` |
+| FQUARRY-REF-870 | 3 | Approval expired, suspended, wrong program/absent | `fquarry approvals inspect --site ID --authority ID --as-of TIME` |
+| FQUARRY-REF-871 | 4 | Missing criterion/project test or indeterminate margin | `fquarry evidence rank-measurements --site ID --decision quality --budget USD` |
+| FQUARRY-REF-872 | 3 | Card missing program, table, column, edition/`*` | `fquarry aggdb compile-pack --manifest PATH --validate` |
+| FQUARRY-REF-873 | 3 | Mixed profile, v2+ `constitutive`, parity fail | `fquarry aggdb compile-pack --manifest PATH --check-parity` |
 
 ### 18.7 Verbs
 
@@ -1125,8 +1126,9 @@
 fquarry quality preview-blend --lots ID:QTY,... --spec ID --json
 fquarry approvals list-eligible --spec ID --authority ID --as-of TIME --json
 fquarry approvals inspect --site ID --authority ID --as-of TIME --json
-fquarry aggdb compile-pack --manifest PATH --check-parity --json
+fquarry aggdb compile-pack --manifest PATH (--validate|--check-parity) --json
 fquarry aggdb query --producer CODE --material CODE --program KEY --json
+fquarry aggdb query --property KEY (--list-methods|--raw-only) --json
 ```
 
 **DESIGN** Envelopes return `SpecCheckOutcome`, `ApprovalRevision` lineage and expiry clocks, per-criterion
~~~

### R2-agy_2-06 — Fix forbidden `FQUARRY-REF-701` `--strip-competitor-private`, phantom `data aggregate`, and §38.6/§38.7 flags

Two severe command errors and five flag mismatches in `P6B` §38.6 violate `INV-P8`/`ADJ-P-8` and fail
`G-SCOPE-1` / `GATE-SCOPE-01`:

1. **Antitrust-wall contradiction on `FQUARRY-REF-701`:** §38.6 still gives `fquarry market fence-audit
   --strip-competitor-private`, which directly contradicts `ADJ-P-8`, `P6B`'s own `ADR-DATA-03` and Appendix
   F.3 (*"verified on upstream and derived provenance tags, never field-name scrubbing"*), and `P3B.md` §21.6
   (`fquarry market fence-audit --lineage ID --show-provenance`).
2. **Phantom verb on `FQUARRY-REF-252`:** §38.6 emits `fquarry data aggregate --rule <rule>
   --check-joint-diff --rollup <grain>`, but `fquarry data aggregate` is not defined in §38.7 or anywhere
   else in the plan. §38.7's `fquarry data license-check` already runs `G-DATA-CONF` including joint-release
   differencing; routing `252` to `fquarry data license-check --corpus <id> --check-joint-diff` keeps the
   remedy read-safe, M0-admitted and parseable without minting a redundant verb.
3. **Five §38.6↔§38.7 flag mismatches:** `FQUARRY-REF-251` passes `--source <id>` to `data license-check`
   (missing from §38.7); `255` passes `--source <id> --show-status` to `data catalog` (missing from §38.7);
   `259` omits `--out <manifest>` on `corpus build`; `261` and `265` omit `--file <p> --dialect <id>` on
   `data quarantine`; and `270` omits `--manifest <path>` on `corpus audit`.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -387,19 +387,19 @@
 | Code | Exit | Trigger condition | Next command / recovery hint |
 |---|---:|---|---|
 | `FQUARRY-REF-251` | 7 | `T4Banned` source (OSM/Overture-Base ODbL, paid series, confidential waybill) in ingest or derived export | `fquarry data license-check --source <id> --show-clean-alternative` |
-| `FQUARRY-REF-252` | 7 | Statutory/group confidentiality floor (`CA PRC §2207(g)` `< 3` mining operations, `TOARC` `< 3` clients/`< 2` reporting) or joint-release differencing leak | `fquarry data aggregate --rule <rule> --check-joint-diff --rollup <grain>` |
+| `FQUARRY-REF-252` | 7 | Statutory/group confidentiality floor (`CA PRC §2207(g)` `< 3` mining operations, `TOARC` `< 3` clients/`< 2` reporting) or joint-release differencing leak | `fquarry data license-check --corpus <id> --check-joint-diff` |
 | `FQUARRY-REF-253` | 7 | `T2OpenAttribution` export missing `FMT-NOTICE-1` bundle (incl. per-record Overture Places licences) or `terms_sha256` | `fquarry data notice --corpus <id> --write-notices` |
 | `FQUARRY-REF-254` | 3 | Suppressed (`W`/`x`/`D`) or uncollected cell coerced to numeric zero | `fquarry corpus audit --manifest <path> --check-absences` |
 | `FQUARRY-REF-255` | 5 | Mirror endpoint unavailable, shared SEC Fair Access rate-limited, or `health_body_canary` failed on HTTP 200 | `fquarry data catalog --source <id> --show-status` (`requires_input`: `fquarry-mirror`) |
-| `FQUARRY-REF-259` | 8 | `synthetic: true`, `RealEntityAnalog`, or oracle-lane `Transferred` artifact submitted to real-data gate | `fquarry corpus build --tier mvc-0 --real-only` |
+| `FQUARRY-REF-259` | 8 | `synthetic: true`, `RealEntityAnalog`, or oracle-lane `Transferred` artifact submitted to real-data gate | `fquarry corpus build --tier mvc-0 --real-only --out <manifest>` |
 | `FQUARRY-REF-260` | 3 | Inbound file lacks a registered `registries/dialects.toml` row (`FMT-DIALECT-1`) | `fquarry data dialect list --source <id>` |
-| `FQUARRY-REF-261` | 8 | Quarantine conservation violated (`rows_dropped > 0`) or unadjudicated PA subtotal/duplicate error | `fquarry data quarantine --source <id> --emit-report` |
+| `FQUARRY-REF-261` | 8 | Quarantine conservation violated (`rows_dropped > 0`) or unadjudicated PA subtotal/duplicate error | `fquarry data quarantine --file <p> --dialect <id> --source <id> --emit-report` |
 | `FQUARRY-REF-264` | 7 | Attempt to export raw bytes or expressive tables from `T3IsolatedOrFactsOnly` (`CGS MS 52`, `TOARC`, `BC Potential`, SEC text, ASTM/AASHTO) | `fquarry data export --corpus <id> --mode derived-claims-only` |
-| `FQUARRY-REF-265` | 7 | Residual PII token (`FMCSA` personal contacts, parcel owner name/address) survived quarantine | `fquarry data quarantine --source <id> --check-pii` |
+| `FQUARRY-REF-265` | 7 | Residual PII token (`FMCSA` personal contacts, parcel owner name/address) survived quarantine | `fquarry data quarantine --file <p> --dialect <id> --source <id> --check-pii` |
 | `FQUARRY-REF-267` | 8 | Registered mirror file missing or `content_sha256` mismatch in CAS (blocks silent stand-in, E142) | `fquarry data verify --corpus <id>` (`requires_input`: `fquarry-mirror fetch`) |
 | `FQUARRY-REF-269` | 7 | Workflow fails `GATE-LIC-01` under OpenAI/Anthropic suite rider while `OPEN-LIC-1` unresolved (`P5.md` §34.6) | `fquarry policy rider-status --show-open OPEN-LIC-1` |
-| `FQUARRY-REF-270` | 3 | Validation ancestry overlaps or is unproved | `fquarry corpus audit --require-noncircular` |
-| `FQUARRY-REF-701` | 7 | Non-public competitor price/quote/capacity input detected on upstream or derived provenance (§21, `ADJ-P-8`) | `fquarry market fence-audit --strip-competitor-private` |
+| `FQUARRY-REF-270` | 3 | Validation ancestry overlaps or is unproved | `fquarry corpus audit --manifest <path> --require-noncircular` |
+| `FQUARRY-REF-701` | 7 | Non-public competitor price/quote/capacity input detected on upstream or derived provenance (§21, `ADJ-P-8`) | `fquarry market fence-audit --lineage ID --show-provenance` |
 
 ### 38.7 Agent surface and verbs
 
@@ -409,9 +409,9 @@
 
 | Verb / Binary | Milestone | Role / World | Key flags | What an agent sees / returns |
 |---|---|---|---|---|
-| `fquarry data catalog` | M0 | agent (`read`, all worlds) | `--region`, `--tier`, `--status`, `--proxy-for <paid>` | Filtered `registries/sources.toml` rows with `EndpointStatus`, `LicenceTier`, `shares_input_with`, and paywall proxy caps. |
+| `fquarry data catalog` | M0 | agent (`read`, all worlds) | `--source <id>`, `--region`, `--tier`, `--status`, `--show-status`, `--proxy-for <paid>` | Filtered `registries/sources.toml` rows with `EndpointStatus`, `LicenceTier`, `shares_input_with`, and paywall proxy caps. |
 | `fquarry data verify` | M0 | agent (`read`, all worlds) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256` and `terms_sha256`; `--perturb-check` tests 1-byte tamper and missing-blob refusal (`267`). |
-| `fquarry data license-check` | M0 | agent (`read`, all worlds) | `--corpus <id>`, `--export-path <p>`, `--show-clean-alternative` | Runs `G-DATA-LIC`, `G-DATA-CONF` (incl. joint-release differencing), `G-DATA-SYNTH`, and PII scan; emits receipt or `251..265`. |
+| `fquarry data license-check` | M0 | agent (`read`, all worlds) | `--corpus <id>`, `--source <id>`, `--export-path <p>`, `--check-joint-diff`, `--show-clean-alternative` | Runs `G-DATA-LIC`, `G-DATA-CONF` (incl. joint-release differencing), `G-DATA-SYNTH`, and PII scan; emits receipt or `251..265`. |
 | `fquarry data notice` | M0 | agent (`read`, all worlds) | `--corpus <id>`, `--write-notices` | Emits deterministic `FMT-NOTICE-1` `NOTICE.txt` + JSON attribution map across all `T2` inputs and record-level licences. |
 | `fquarry data quarantine` | M0 | agent (`prepare`, Sim/Replay) | `--file <p>`, `--dialect <id>`, `--source <id>`, `--emit-report`, `--check-pii` | Parses through `ImportQuarantineRegion`, strips PII, wraps text in `Untrusted<Text>`, returns `QuarantineReport`. |
 | `fquarry data dialect list` | M0 | agent (`read`, all worlds) | `--source <id>` | Lists registered `FMT-DIALECT-1` rows (encoding, unit/basis, CRS, subtotal rule, PII columns). |
~~~

### R2-agy_2-07 — Split `GATE-DATA-03`, `GATE-FCST-01` and `GATE-GEO-04` and align §38.9 with `P8` §45.3–§47 and `ADJ-R1-2/3`

`P6B` §38.9 and `PART-REGISTERS` conflict with `P8_lead.md` §45.3–§47 and `ADJ-R1-2`:

1. **`GATE-DATA-03` conflates three distinct `P8` §45.3 rows with different milestones, stage classes and
   owners:** §38.9 marks `GATE-DATA-03` as `M0–M1` and embeds both `GATE-FCST-01` (which `P8` §45.3 puts on
   `WP-09 / BD-048, BD-020` as a separate `M0 exit` gate owned by §11) and `GATE-GEO-04` (which `P8` §45.3
   puts on `WP-08 / BD-052` as an **`M0–M1 capability`** gate with kill `KILL-GEO-1`, owned by §10). Under
   `ADJ-R1-2`, `GATE-DATA-03` is strictly `M0 exit` (`WP-08 / BD-019`, kill `KILL-DATA-EROSION`) for `MVC-0`
   compilation, zero-drop quarantine, `FMT-NOTICE-1`, and disjoint validation ancestry — keeping `GATE-GEO-04`
   inside `GATE-DATA-03` would either wrongly block M0 exit on a capability gate or blur M0 exit to M1.
2. **Missing `WP/BD`, stage class, `KILL-PROG-LIC`, and `ADJ-R1-3`:** `GATE-DATA-01` (`WP-08/BD-019`,
   `KILL-DATA-LIC`), `GATE-DATA-02` (`WP-08/BD-018`), and `GATE-LIC-01` (`WP-08/BD-019`, `KILL-PROG-LIC`,
   `P7` §42.2) omit their `P8` §45.3 stage class, WP/BD linkage, and the `ADJ-R1-3` rule that only
   independent `fquarry-verify` `GateVerdict::Pass` closes a stage.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -477,17 +477,23 @@
 
 ### 38.9 Gates, kills and bets
 
-| ID | Type | Threshold / criterion & arithmetic | Fallback / disposition | Milestone |
+| ID | Stage (`P8` §45.3) | Threshold / criterion & WP/BD owner | Fallback / kill | Milestone |
 |---|---|---|---|---|
-| `GATE-DATA-01` | Fixture gate | Every registered F.4 control passes. | Block M0 exit and PR on failure. | M0 |
-| `GATE-DATA-02` | Mirror | Attempt receipt for each pinned endpoint. | Hold affected lanes. | M0 |
-| `GATE-DATA-03` | Gate (Corpus) | Deterministic: `MVC-0` compiles inside `≤ 2` `ingest/` crates with `rows_dropped == 0` (`261`), `FMT-NOTICE-1` verified, ancestor-disjoint splits verified (`270`), day-1 `RL-AGG-01..05` snapshot roster active (`GATE-FCST-01`), and one bounded oracle-lane `FMT-GEO-1` case compiled and read back (`GATE-GEO-04`, `ADJ-X1-7`). | Fix failing parser, dialect, or oracle digest; never bypass quarantine. | M0–M1 |
-| `GATE-LIC-01` | Gate (Rider) | Per-workflow resolved `LICENSE` bytes + signed `RiderDisposition` + F.1 mutation controls (`ADJ-P-9`). | Block distribution/Restricted-Party run (`269`). | M0 |
+| `GATE-DATA-01` | `exit` (`WP-08/BD-019`) | Every registered F.4 licence, confidentiality, PII, quarantine and circularity control passes. | `KILL-DATA-LIC`; block M0 exit and PR. | M0 |
+| `GATE-DATA-02` | `exit` (`WP-08/BD-018`) | Week-2 audit of Week-1 capture: attempt receipt per endpoint; schema/canary/SEC checks. | Hold affected lanes. | M0 |
+| `GATE-DATA-03` | `exit` (`WP-08/BD-019`) | `MVC-0` compiles in `≤ 2` `ingest/` crates with `rows_dropped == 0` (`261`), `FMT-NOTICE-1` and disjoint ancestors (`270`). | `KILL-DATA-EROSION`; never bypass quarantine. | M0 |
+| `GATE-LIC-01` | `exit` (`WP-08/BD-019`) | Per-target resolved `LICENSE` bytes + signed `RiderDisposition` + F.1 single-field mutation controls (`ADJ-P-9`). | `KILL-PROG-LIC`; block Restricted-Party run (`269`). | M0 |
+| `GATE-GEO-04` (§10) | `capability` (`WP-08/BD-052`) | One bounded oracle-lane `FMT-GEO-1` case independently read back: 1/1 positive and 4/4 negatives (`ADJ-X1-7`). | `KILL-GEO-1`; tabular-only fallback. | M0–M1 |
+| `GATE-FCST-01` (§11) | `exit` (`WP-09/BD-048,BD-020`) | Day-1 witnessed `RL-AGG-01..05` roster, exact-byte import and chronology negatives (`ADJ-X8-3`). | Mark opportunity under §11. | M0 |
 | `KILL-DATA-LIC` | Kill | Any `T4Banned` (ODbL, paid, competitor private), raw `T3`, or joint-release confidentiality/differencing leak detected in a compiled corpus or export. | Immediately quarantine and tombstone `DataSourceRecord`, revoke/scrub derived artifacts preserving the audit trail, and revert to `T1` `NTAD`/`TIGER`/`3DEP` + anonymized analog inputs (`X2 #105`). | Continuous |
 | `KILL-DATA-EROSION` | Kill | `≥ 2` `MVC-0` core feeds (`MSHA`, `USGS`, `DOT` lettings, or `VA`/`PA`/`OK` returns) go `Unavailable` or freeze across two consecutive release cycles. | Lock Week-1 CAS mirror as immutable baseline, switch affected lanes to archived retrospective mode with changed claim labels (`HindcastOnly`/`ModelledUncalibrated`), and never backfill silently (`X2 #105`). | M0–M4 |
 
-**GATE-DATA-01 controls (M0, every PR).** Record positive and negative control counts by guard over the finite
-registered F.4 suite (zero `T4Banned` ingests, zero unattributed `T2` exports, zero raw `T3` exports, zero
+Each stage closes only on independent `fquarry-verify` `GateVerdict::Pass` (never `PassSelfVerified`;
+`ADJ-R1-2/3`).
+
+**GATE-DATA-01 controls (M0 exit, `WP-08/BD-019`, every PR).** Record positive and negative control counts by
+guard over the finite registered F.4 suite (zero `T4Banned` ingests, zero unattributed `T2` exports, zero raw
+`T3` exports, zero
 confidentiality or differencing leaks, zero residual PII, and 100% refusal on planted negatives). Race two
 individually admissible drafts whose combined release is forbidden and require at most one admission. Require
 denied raw-T3 reads by the agent OS user and deny a changed recipient on an otherwise valid `FMT-NOTICE-1` bundle.
@@ -499,11 +505,14 @@
 no calibration row. A missing required series holds its calibration or resolver target pending. Verify the shared
 SEC multi-worker budget and the no-stand-in negative (`ADJ-X2-4`, `P04-C09`).
 
-**GATE-DATA-03 & GATE-FCST-01 lineage/chronology controls (M0–M1).** `GATE-DATA-03` includes an independent
-positive state-return split, a USGS annual-base overlap negative and an unknown quarterly ancestry negative for
-any promoted physical-output split. `GATE-FCST-01` covers a slipped release published before forecast intake and
-an archive recovery missing the first print; both keep the roster disposition and withhold prospective scoring
-even when hashes and nominal publication dates match (§11; `ADJ-X8-3`).
+**GATE-DATA-03, GATE-FCST-01 & GATE-GEO-04 controls (`P8` §45.3).** `GATE-DATA-03` (`M0 exit`, `WP-08/BD-019`)
+includes an independent positive state-return split, a USGS annual-base overlap negative and an unknown
+quarterly ancestry negative for any promoted physical-output split. `GATE-FCST-01` (`M0 exit`, `WP-09/BD-048,
+BD-020`, owned by §11) covers a slipped release published before forecast intake and an archive recovery missing
+the first print; both keep the roster disposition and withhold prospective scoring even when hashes and nominal
+publication dates match (§11; `ADJ-X8-3`). `GATE-GEO-04` (`M0–M1 capability`, `WP-08/BD-052`, owned by §10)
+verifies one bounded oracle-lane `FMT-GEO-1` case independently (`1/1` positive, `4/4` negatives) without
+blocking M0 exit on `GATE-DATA-03` (`ADJ-R1-2`).
 
 - **Bets (HYPOTHESIS):**
   - **BET-DATA-1 (M0–M1):** Priority tabular `MVC-0` feeds (`MSHA`, `USGS`, `PA/VA/OK`, `TxDOT`/`WSDOT`/`ODOT`,
@@ -893,7 +902,7 @@
 FQUARRY-REF-270 | Validation ancestry overlaps or is unproved, exit 3 | §38.6
 GATE-DATA-01 | Registered F.4 licence, confidentiality/race, raw-T3 wall, PII, quarantine and circularity | §38.9
 GATE-DATA-02 | M0 priority mirror attempt receipts, admitted payload checks, coverage split and SEC limit | §38.9
-GATE-DATA-03 | MVC-0 compilation in <=2 ingest crates, zero-drop conservation, FMT-NOTICE-1 and oracle FMT-GEO-1 | §38.9
+GATE-DATA-03 | M0 exit (WP-08/BD-019): MVC-0 in <=2 ingest crates, zero-drop, FMT-NOTICE-1, disjoint ancestors | §38.9
 GATE-LIC-01 | Resolved per-target LICENSE bytes, signed RiderDisposition and single-field mutation controls | §38.9
 KILL-DATA-LIC | Any T4Banned, ODbL, raw T3 or differencing leak quarantines/tombstones source and scrubs exports | §38.9
 KILL-DATA-EROSION | Loss/freeze of >=2 MVC-0 core feeds locks immutable CAS baseline and downgrades claim labels | §38.9
~~~

### R2-agy_2-08 — Fix `DataSourceRecord`/`RiderDisposition` temporal types, `FMT-CORPUS-1` node splits, F.1 pins, and E.3/E.4 tons

Four smaller-surface seam and factual inconsistencies survive in `P6B` after Round 1:

1. **Temporal type mismatch with `P2` §9.4:** `DataSourceRecord` (§38.4) types `valid_range` as
   `(AggTime, AggTime)` — but `P2` §9.4 defines `AggTime { tick, phase, sequence }` as the Sim event-queue
   clock, not a real-world calendar validity window for public feeds — and `RiderDisposition` uses undefined
   `TimeInterval`. Align both to `P2` §9.4's `HalfOpenInterval` and `ObservationTime`, and add
   `source_ton_unverified` to `UnitBasisSpec` to support `OPEN-TWIN-3` verbatim source tons.
2. **Half-migrated `FMT-CORPUS-1` lineage seam:** Round 1 (`R1-cod_2-08`) upgraded `DataSourceRecord` and
   `INV-DATA-5` from source-level strings to field/vintage/support `MeasurementNodeRef` and added per-grant
   controls (`INV-DATA-1`), yet `ValidationCorpusManifest` (`FMT-CORPUS-1`) still carries plain source
   strings `calibration_sources: Vec<String>` / `holdout_sources: Vec<String>` with no `lineage_proof` or
   `grants_digest`. Upgrade `ValidationCorpusManifest` to `MeasurementNodeRef` + digests so `INV-DATA-1`
   and `INV-DATA-5` are actually checkable across the `ingest/` → `main` wire boundary.
3. **Sibling tag-vs-audit commit conflation in §38.1 and Appendix F.1:** Read-only `git rev-parse` and
   `git show <ref>:LICENSE` across the local sibling repos verify all 6 release tags and 9 audited commits
   share byte-identical `LICENSE` SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`,
   but the F.1 table cells still conflate tag versions with different audit commits (`asupersync v0.7.0` =
   `d6364ac47` vs audit `22b64e628`; `frankensqlite v0.5.1` = `545c4ebfd` vs `17176dfe4`; `frankentui
   v0.11.1` = `271440471` vs `0cfce8dde`; `frankenscipy v0.5.1` = `3056a0dbf` vs `f16c708bc` `0.5.2`).
   List both release tag commit and inspected audit commit explicitly in F.1 and §38.1.
4. **Remaining unverified `Mt` labels and status sum in Appendix E.3/E.4:** Applying `R1-cod_2-09`'s
   native-ton rule consistently, `OH` ODNR (`E928`: `67,199,822` stone / `33,248,864` S&G source tons) and
   `LCA` Great Lakes (`E863`: `2.95M` tons Oct 2026) lack verified metric-tonne authority in `MOR_CASE` /
   `R6b` and should be labelled `source tons [U]` rather than metric `Mt` (preventing a `9.3%` short/metric
   error); and `NY` NYSDEC (`E927`, `R6b:807`) should note the `30` `Q`/`E` status rows so `1,632 + 3,388 +
   30 = 5,050` closes cleanly.

~~~diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -60,9 +60,10 @@
   `22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68`) publishes 43/50 numeric state cells for crushed
   stone, 42/50 for construction S&G, and 38/50 combined (85 commodity×state cells, not 100; E740, P02-C06).
 - **The suite licence rider is uniform across consumed siblings.** All nine inspected sibling `LICENSE` files
-  (`asupersync@22b64e628`, `frankensqlite@17176dfe4`, `fastmcp_rust@83e91863`, `frankentui@0cfce8dd`,
-  `franken_networkx@16d42659c`, `frankenscipy@f16c708bc`, `frankensim@1db0c11699`, `franken_accounting@455fd0fd`,
-  `franken_mining@f3134cb2`) are byte-identical (SHA-256
+  (audit commits `asupersync@22b64e628`, `frankensqlite@17176dfe4`, `fastmcp_rust@83e918637`,
+  `frankentui@0cfce8dde`, `franken_networkx@16d42659c`, `frankenscipy@f16c708bc`, `frankensim@1db0c11699`,
+  `franken_accounting@455fd0fd`, `franken_mining@f3134cb2`, plus release tags `v0.7.0=d6364ac47`,
+  `v0.5.1=545c4ebfd`, `v0.11.1=271440471`, `v0.4.1=9b566128f`, `v0.5.1=3056a0dbf`) are byte-identical (SHA-256
   `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`), defining Restricted Parties (OpenAI,
   Anthropic, affiliates, and persons acting for or for the benefit of them) and expressly including benchmarking,
   testing, and incorporation into an `"evaluation harness"` as covered uses (E591, ADJ-R10, P04-C10), even where
@@ -269,16 +270,16 @@
     pub canonical_url: String,             // Verified endpoint; never ad-hoc mirror
     pub publisher: String,
     pub snapshot_receipt: Digest,          // DataSourceRecord exists only for admitted snapshots
-    pub valid_range: (AggTime, AggTime),   // Validity interval (ADJ-X6-1)
+    pub valid_range: HalfOpenInterval,     // §9 real-world validity interval (not Sim AggTime; ADJ-X6-1)
     pub first_available: AvailabilityBound, // §9 bounds. Unwitnessed capture is retrospective only.
-    pub retrieved_utc: i64,                // Recording time
+    pub retrieved_utc: ObservationTime,    // Recording timestamp (§9)
     pub content_sha256: [u8; 32],
     pub terms_url: String,
     pub terms_sha256: [u8; 32],            // Terms snapshot before first import (P04-C15)
     pub vintage_tag: String,               // e.g. "2026-11-27", "MIS-2026Q2", "BRSQC-2026-06-30"
     pub is_observation: bool,
     pub measurement_lineage: Vec<MeasurementLineage>, // Native field, vintage, group and known ancestor edges.
-    pub unit_native: UnitBasisSpec,        // st | mt | cy | USD/st | USD/mt | index
+    pub unit_native: UnitBasisSpec,        // st | mt | source_ton_unverified | cy | USD/st | USD/mt | index
     pub licence: LicenceTier,
     pub grants: Vec<SourceGrantRef>,       // Authoritative per-artifact, purpose and recipient terms (P04-C15)
     pub confidentiality: ConfidentialityRule,
@@ -319,8 +320,9 @@
 pub struct ValidationCorpusManifest {      // FMT-CORPUS-1
     pub corpus_id: String, pub tier: CorpusTier, pub synthetic: bool, // false required in real gates
     pub sources: Vec<CompiledSourceRef>, pub licence_manifest_sha256: [u8; 32],
-    pub notice_bundle_sha256: [u8; 32],
-    pub calibration_sources: Vec<String>, pub holdout_sources: Vec<String>,
+    pub grants_digest: Digest, pub notice_bundle_sha256: [u8; 32],
+    pub calibration_nodes: Vec<MeasurementNodeRef>, pub holdout_nodes: Vec<MeasurementNodeRef>,
+    pub lineage_proof: Digest,             // proves disjoint field/vintage/group closure (INV-DATA-5)
     pub compiled_geo_digests: Vec<[u8; 32]>, // FMT-GEO-1 oracle/native artifacts
     pub manifest_sha256: [u8; 32],
 }
@@ -328,7 +330,7 @@
     pub workflow: WorkflowRef, pub resolved_dependency_manifest: Digest,
     pub actors: Vec<PrincipalId>, pub beneficiaries: Vec<PrincipalId>,
     pub access_plan: Digest, pub artifact_allowlist: Digest,
-    pub validity: TimeInterval, pub revocation_epoch: EpochRef,
+    pub validity: HalfOpenInterval, pub revocation_epoch: EpochRef,
     pub licensor_permission: Option<PermissionReceiptRef>,
     pub review_signature: SignatureReceiptRef,
 }
@@ -664,8 +666,8 @@
 | **IN** INDOT CAPP (`in.indot_capp`) | `https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf` | INDOT | `176` certified producers (`149` IN + KY/OH/IL/MI) | Periodic (2026-04-13) · `Live` | `T3` | `E865`, `E923` |
 | **KY** KYTC Aggregate Source Book (`ky.kytc`) | `https://Transportation.ky.gov/Materials/Documents/AggregateSourceBook.pdf` | KYTC | District × type incl. redistribution yards (explicitly NOT approved list) | Periodic (2026-09-14) · `Live` | `T3` | `E925` |
 | **MO** DNR LRIS Mines (`mo.dnr_lris`) | `https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0` (`.../MO_LRIS_Effective_Mine_Boundaries/FeatureServer/0`) | MO DNR / MSDIS | `737` site points & `1,473` permit polygons (incl. 211 in-stream) | Ongoing (2026-11-02) · `Live` | `T3` | `E926` |
-| **NY** NYSDEC Mines (`ny.dec_mines`) | `https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0` | NYSDEC | `5,050` points (`1,632` active, `3,388` reclaimed; `4,107` S&G) | Ongoing (2026-11-28) · `Live` | `T3` | `E927` |
-| **OH** ODNR Report & ODOT Suppliers (`oh.dnr_dot`) | `https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf` · `https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx` | ODNR / ODOT | County × use estimates (`67.2 Mt` stone, `33.2 Mt` S&G 2020); CMS link | Annual (2024 `[U]`) / ongoing · `Live` | `T3` | `E928`–`E930` |
+| **NY** NYSDEC Mines (`ny.dec_mines`) | `https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0` | NYSDEC | `5,050` points (`1,632` A, `3,388` R, `30` Q/E; `4,107` S&G) | Ongoing (2026-11-28) · `Live` | `T3` | `E927` |
+| **OH** ODNR Report & ODOT Suppliers (`oh.dnr_dot`) | `https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf` · `https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx` | ODNR / ODOT | County × use estimates (`67.20M` stone, `33.25M` S&G source tons `[U]` 2020); CMS | Annual (2024 `[U]`) / ongoing · `Live` | `T3` | `E928`–`E930` |
 | **WI** Statewide Parcels V12 (`wi.parcels`) | `https://www.sco.wisc.edu/parcels/data/` | WI SCO | `~3.56M` statewide parcels (`1.6 GB`; V13 due 2027-06-30) | Annual (2026) · `Live` | `T3` (`PiiStrip`) | `E935` |
 | **MN** DNR ARMP (`mn.dnr_armp`) | `https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/index.html` | MN DNR | County aggregate resource GIS + PDF (`24` counties complete) | Patchy (2025-07-22 latest) · `Live` | `T3` | `E934` |
 | **FL** FDEP Map & Lake Belt Statute (`fl.dep_lb`) | `https://floridadep.gov/water/mining-mitigation` · `http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0300-0399/0373/Sections/0373.41492.html` | FDEP / FL Leg. | Mine web map (ERP split); Lake Belt `5¢/t` fee statute (FDOT MAC 403) | Ongoing · `Partial` | `T3` | `E931`–`E933` |
@@ -719,7 +721,7 @@
 | **BC** NoW Permitted Mine Areas (`bc.now_pma`) | `https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=notice-of-work-now-permitted-mine-areas-regional-mine-public` · `https://openmaps.gov.bc.ca/geo/pub/wfs?service=WFS&version=2.0.0&request=DescribeFeatureType&typeName=WHSE_MINERAL_TENURE.HSP_NOTICE_OF_WORK_PA_POLY_SV` | BC Gov | `2,262` polygons (`PROPOSED/ADJUSTED_ANNUAL_MAX_TONNAGE`, ha; incomplete) | Ongoing (2026-11-28) · `Live` | `T2` (OGL-BC) | `E856`–`E857` |
 | **BC** Annual Prod & Potential Maps (`bc.prod_pot`) | `https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=bc-annual-construction-aggregate-production-from-1930-onwards` · `...id=aggregate-resource-potential-maps` | BC EMLI / BCGS | Provincial `1930–2019` CSV; resource potential polygons | Static (`2023-08`) · `Live` | `T2` (OGL-BC) / `T3` (**"Access Only"**) | `E855`, `E858` (VER) |
 | **AB** Task Force & CAPL (`ab.agg`) | `https://open.alberta.ca/api/3/action/package_show?id=sand-and-gravel-task-force-final-report` · `https://open.alberta.ca/api/3/action/package_search?q=sand%20gravel%20aggregate` | Alberta EPA | Policy report (Dec 2025) & AR 263/2005 levy regulation | Static / periodic (2026-10-07) · `Live` | `T2` (OGL-Alberta) | `E859`–`E860` |
-| **Cross-border** LCA Great Lakes (`xborder.lca`) | `https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/` | Lake Carriers' Assoc. | Monthly U.S. Great Lakes limestone ship tonnage (`2.95 Mt` Oct 2026) | Monthly · `Live` | `T3` (facts-only) | `E863` |
+| **Cross-border** LCA Great Lakes (`xborder.lca`) | `https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/` | Lake Carriers' Assoc. | Monthly U.S. Great Lakes limestone tonnage (`2.95M` source tons `[U]` Oct 2026) | Monthly · `Live` | `T3` (facts-only) | `E863` |
 | **Cross-border** BC Export & MX Calica (`xborder.bc_mx`) | `https://vulcanmaterials.com/construction-materials/facilities/orca-quarry` · `https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1` (`...ARB%2F26%2F44`) | Vulcan / ICSID / MLM 10-Q | Orca BC→CA (`[U]`), MLM Vancouver BC acq. (2026-02-23), Calica closed base case | Event-driven (2026-11-23/24) · `Live` | `T3` (facts-only) | `E019`, `E861` (VER), `E862`, `E868` (VER) |
 
 ### E.5 Banned (`T4Banned`), retired and degraded endpoint register
@@ -751,12 +753,12 @@
 
 | Component / Group | Pinned Commit / Version | Verified Licence (FACT unless `[U]`) | Posture & Boundary Rule | Anchors / Open |
 |---|---|---|---|---|
-| `asupersync` (`main` sole runtime) | `=0.7.0` (`22b64e628`) | `MIT + OpenAI/Anthropic Rider` (`LICENSE:12–44`, SHA-256 `32a82e0a…`) | Consumed in `fquarry-runtime` only; `GATE-LIC-01` checks workflow actor, beneficiary, and access (`ADJ-P-9`). | `E496`, `E591`, `OPEN-LIC-1` |
-| `frankensqlite` (`fsqlite`, `ingest` closure) | `=0.5.1` (`17176dfe4` HEAD) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `ingest/` closure (never in `main`, `INV-P7`, `ADJ-P-3`); same rider gate. | `E519`–`E525`, `P04-C10` |
-| `fastmcp-rust` (`mcp` closure, M2) | `=0.14.0` (`83e91863`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `mcp/` closure (`asupersync =0.6.2` skew, `E526`); same rider gate. | `E526`, `P04-C10` |
-| `frankentui` (`tui`, M3) | `0cfce8dd` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Read-only console at M3; check effective feature union (`ADJ-P-3`). | `E530`, `P04-C10` |
-| `franken_networkx` (`fnx` lift) | `16d42659c` (`network_simplex_int.rs`, NOT `v0.4.1`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Lifted as complete dependency closure at exact pin/hash (`ADJ-R4`, `ADJ-X1-5`, `ADJ-X4-2`); retains rider. | `E557`–`E560`, `P04-C10` |
-| `frankenscipy` (`fsci-*`, `oracle` closure) | `v0.5.1` (`f16c708bc` HEAD `0.5.2`) | `MIT + OpenAI/Anthropic Rider` (`Cargo.toml` says `MIT`, `E579`!) | Confined to dev-only `oracle` closure (`portable_simd` nightly, `ADJ-R1`, `ADJ-P-2`); `G-LIC-RIDER` ignores SPDX. | `E577`–`E579`, `P04-C10` |
+| `asupersync` (`main` sole runtime) | tag `v0.7.0` (`d6364ac47`); audit `22b64e628` | `MIT + OpenAI/Anthropic Rider` (`LICENSE:12–44`, SHA-256 `32a82e0a…`) | Consumed in `fquarry-runtime` only; `GATE-LIC-01` checks workflow actor, beneficiary, and access (`ADJ-P-9`). | `E496`, `E591`, `OPEN-LIC-1` |
+| `frankensqlite` (`fsqlite`, `ingest` closure) | tag `v0.5.1` (`545c4ebfd`); audit `17176dfe4` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `ingest/` closure (never in `main`, `INV-P7`, `ADJ-P-3`); same rider gate. | `E519`–`E525`, `P04-C10` |
+| `fastmcp-rust` (`mcp` closure, M2) | tag `v0.14.0` (`83e918637`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `mcp/` closure (`asupersync =0.6.2` skew, `E526`); same rider gate. | `E526`, `P04-C10` |
+| `frankentui` (`tui`, M3) | tag `v0.11.1` (`271440471`); audit `0cfce8dde` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Read-only console at M3; check effective feature union (`ADJ-P-3`, §35.4). | `E530`, `P04-C10` |
+| `franken_networkx` (`fnx` lift / oracle) | lift `16d42659c`; oracle tag `v0.4.1` (`9b566128f`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Lifted as complete dependency closure at exact pin/hash (`ADJ-R4`, `ADJ-X1-5`, `ADJ-X4-2`); retains rider. | `E557`–`E560`, `P04-C10` |
+| `frankenscipy` (`fsci-*`, `oracle` closure) | tag `v0.5.1` (`3056a0dbf`); audit `f16c708bc` (`0.5.2`) | `MIT + OpenAI/Anthropic Rider` (`Cargo.toml` says `MIT`, `E579`!) | Confined to dev-only `oracle` closure (`portable_simd` nightly, `ADJ-R1`, `ADJ-P-2`); `G-LIC-RIDER` ignores SPDX. | `E577`–`E579`, `P04-C10` |
 | `frankensim` (leaf lifts + `xtask matdb-pack` CI) | `1db0c11699` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Never linked in v1 (`INV-P7`); lifts registered as full closures (`fs-ivl` + `fs_math::eft`, `ADJ-X1-5`); `matdb_pack` enforces `redistribution == permitted` (`E316`). | `E316`, `E580`–`E584`, `P04-C10` |
 | `franken_accounting` (`fa` subprocess, M0/M1/M4) | `455fd0fd` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Strictly out-of-process `fa --json`: M0 fixtures, M1 spike `WP-18`, M4 book of record (`INV-P7`, `ADJ-P-5`, `ADJ-X7-8`); retains rider. | `E398`, `E404`, `E548`–`E556`, `P04-C10` |
 | `franken_mining` (pattern/lifts reference) | `f3134cb2` | `MIT + OpenAI/Anthropic Rider` (`Cargo.toml` says `MIT`, `E261`!) | Pattern and audited lifts (`RISK-17` carried forward into `OPEN-LIC-1`, `E262`, `E540`). | `E261`–`E262`, `E540`, `P04-C10` |
~~~

## Rulings challenged

None. All adjudicated rulings (`ADJ-X1..X8`, `ADJ-P-1..12`, `ADJ-R1-1..3`) are upheld; changes
`R2-agy_2-01`, `02`, `04`, `06`, and `07` enforce `ADJ-X2-3`, `ADJ-P-8`, `ADJ-R1-2`, and `ADJ-R1-3`
against remaining drift in `P3A.md` and `P6B.md`.

## Checked and fine

Recomputed in `python3 -I` and verified by running `B2_refuters.py`, `x5_b2_audit.py`, and
`b1_whiten_circuit_test.py`: `KA-AGG-14` additive `178.50 Mst` vs multiplicative `186.7828896 Mst`
(`73.25%`); §14.8 layer-projection fixture `80 − 8 − 9 = 63 dry st`; §15.8 `30 CFR §816.67` scaled-distance
thresholds (`25 / 100 / 10,000 lb`); §16.8 LP Cases A–E (`$4,607,692.31`, `$5,156,796.12`, `$5,700,000.00`,
`$4,631,310.68`, `$4,500,000.00` and directional duals `π⁺ = 0, π⁻ = $1,950/h`), FA-3 normal/post-rain LPs
(`$4,704.00`, `$4,222.50`) and open-water discrepancies (`21.12` / `52.44 m³/h`); Whiten bypass closure
(`70.699661/250`, `85.340289/400`, max err `≤ 2.842e−14`); `GATE-PLANT-02` binomial coverage
`P([170,190]/200 | 0.90) = 0.986963` (`0.043022` at `0.80`) and `GATE-PLANT-03` `≤ 1/100` pass rates
(`0.9102` / `0.8284` at `0.5%`, `0.0371` / `0.0014` at `5%`); §17.8 Tally WLS (`99,600.3007 / 92,001.5036 /
7,598.7971`, `χ² = 0.355288`, injected `12.790377`, `MDB_80 = 11,467 dry st`, `2.46%` power at `2,000`,
`8.41×` / `67.2×` moisture covariance inflation, `−491.78 dry st` negative-stock refuter, `ρ = 2/3` joint
`χ² = 12.250`); §18.8 blends (`14.0%`, `18.33%`, `G_sb,SSD = 2.7246` vs `G_sb,OD = 2.6765`); and `P6B`
ratios (`113/589,105 = 0.0192%`, `1,059/4,334 = 24.43%`, `2,963/6,029 = 49.15%`, `487/1,378 = 35.34%`,
`684/697 = 98.13%`, `PA` `103,947,203 − 103,945,203 = 2,000`, `BLM` `$27,813,250 / 15,754,983 = $1.77/cy`,
`6,218/6,397 = 97.20%`, and `TxDOT` `57/50/54/64 of 65`). All `86` `P3A` and `232` `P6B` `E###` anchors
resolve in `MOR_CASE.md`, all `[PA ...]` / `[VA ...]` / `[OK ...]` reference links in `P6B` match their
definitions, and all Round 1 fixes (`R1-cod_2-01..10`) are intact and were not re-proposed.
