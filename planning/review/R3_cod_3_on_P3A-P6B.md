# Round 3 review of P3A and P6B (cod_3)

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-cod_3-01 | P3A:§16.4, §16.8 | correctness | major | Certify LP sensitivities from exact objectives before rounding to cents. |
| R3-cod_3-02 | P3A:§17.3, §17.8 | correctness | major | Fit raw observations to conserved latent states and check the constrained empty-pile optimum. |
| R3-cod_3-03 | P3A:§17.3–17.5, §17.8 | seam | structural | Use the §33 transition key for each custody event so a reservation can accept distinct partials. |
| R3-cod_3-04 | P6B:§38.8, §E.2, §F.2, §F.4 | correctness | major | Resolve mixed merger documents individually and keep unresolved Sentinel-2 terms at T3. |
| R3-cod_3-05 | P3A:§14.3, §16.3, §17.3, §18.3 | implementability | minor | State four ADR rationales directly. |

## Changes

### R3-cod_3-01

§16.4 exposes the campaign objective as `Money`, which §9.4 stores in integer minor units. §16.8 requires
a sensitivity check that those cents cannot support. The independent rational reference in
`x5_b2_audit.py` §§1–2 uses a 0.001 native-unit increment for FA-3. For the normal-day objective of $4,704,
adding 0.001 h gives $4,704.428 and adding 0.001 m³ gives $4,704.0032. Recomputing from cent amounts
in `python3 -I -c` gives $430/h and $0/m³ against the expected $428/h and $3.20/m³. Even a correct
production solver could fail when the verifier can only replay the published projection. Persist the
exact witness on the existing M0–M1 solver path and verify it on the same LP with each registered RHS
perturbation. Keep the current `Money` and `UnitRate` interfaces for downstream users. The M2+ PDLP
repair admission stays under §16.5.

````diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -597,8 +597,14 @@
     pub plus_usd_per_unit: UnitRate, pub minus_usd_per_unit: UnitRate, // Case E: $0 vs $1,950/h
     pub valid_range: (f64, f64), pub is_degenerate: bool,
 }
-pub struct CampaignLpSolution {
-    pub plan_id: CampaignPlanId, pub horizon_windows: Vec<TimeWindow>,
+pub struct ExactCampaignLpWitness {
+    pub lp_input_digest: Digest,
+    pub objective_usd: ExactRatio, // whole USD before Money quantization
+    pub primal: Vec<ExactRatio>, // canonical variable order of the pinned LP
+}
+pub struct CampaignLpSolution {
+    pub plan_id: CampaignPlanId, pub horizon_windows: Vec<TimeWindow>,
+    pub exact_witness: Option<ExactCampaignLpWitness>, // required for the exact LP path
     pub setting_hours: Vec<(RegimeId, WindowId, f64)>,
     pub lot_to_sku_flows_dry_st: Vec<(LotId, SkuId, WindowId, f64)>, // q_{l->j,k}; no double-sell
     pub overflow_disposal_dry_st: Vec<(LotId, WindowId, f64)>, pub objective_usd: Money,
@@ -686,9 +692,12 @@
 
 - **TARGET · GATE-PLANT-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-031`; `ADJ-R1-2/3`).** M0 runs the
   oracle fixtures offline. M1 requires parity on the production T0 and campaign path (`GateVerdict::Pass`).
-  Use `B2_refuters.py`, `x5_b2_audit.py` and `b1_whiten_circuit_test.py` for these fixtures. Check `≤ 1e-7`
-  LP residual and
-  finite differences within `$0.01/h` or `$0.01/dry st` of the dual. Open physical balances fail closure.
+  Use `B2_refuters.py`, `x5_b2_audit.py` and `b1_whiten_circuit_test.py` for these fixtures. Check LP residual
+  `≤ 1e-7`. Recompute the unrounded objective from each exact primal and its pinned LP inputs. Hold prices
+  and the money basis fixed across the base and RHS-perturbed solves. For RHS `b`, compare `(V(b+δ)−V(b))/δ`
+  and `(V(b)−V(b−δ))/δ` with the registered directions, including both in Case E. Use one native RHS unit
+  in Cases A–E and `δ = 0.001` in FA-3. Require errors at most `$0.01` per native unit (h, dry st or m³).
+  Quantize to `Money` for display and monetary interfaces after certification. Open physical balances fail closure.
   1. *R2 §2.17 LP Cases A–C + X5 Cases D–E (ADJ-X5-4):*
 
 | Case | Caps kst (p/i/s/b) | Hours (c/VSI) | Obj (USD) | `π_H` ($/h) | Binding duals ($/dry st) |
````

### R3-cod_3-02

§17.3 calls wet-mass, moisture and survey conversions exact linear constraints even though their raw
readings can disagree and their observation equations are nonlinear. The linear inventory balance
applies to latent masses. The existing empty-pile test can accept a fitter that clips the unconstrained
stock of −491.77556 dry st to zero. The resulting imbalance is still −491.77556 dry st. With
opening 1,000 dry st fixed and `I₁ = 0`, the fitted quantities satisfy `S − P = 1,000`.
The observed difference is 1,800, so the minimum moves the observations by 800 dry st in total,
weighted by their stated variances. With `python3 -I -c` and exact fractions I get production
49,798.00499, shipments 50,798.00499 and objective `800²/(1000²+50²)+200²/1500² = 0.65618177`.
The existing M0 control can assert those values. This makes the ADJ-X5-3 requirement operational
while keeping the previously verified unconstrained and shared-bias controls.

````diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -818,11 +818,14 @@
 export (scale tickets + belt scale, e.g., Command Alkon read-only CSV/JSON), never an ERP balance dump (ADJ-X8-5).
 
 **ADR-TALLY-03 · Nonlinear (Jacobian) WLS with full shared-bias covariance, dynamic sizing and `I ≥ 0` boundary
-testing.** Reconcile raw observations — wet scale-house mass `M_wet`, belt totalizers, moisture fractions `w`,
-surveyed volumes `V` and sampled dry/wet bulk densities `ρ` — through nonlinear Gauss-Newton/Jacobian WLS against
-exact linear conservation of dry solids (`M_dry = M_wet(1 − w) = V · ρ_dry`) and water (`M_water = M_wet · w`),
-retaining full off-diagonal shared-bias covariance across SKUs sharing a scale, moisture sample or survey datum
-(ADJ-X5-3). Lift mining's 128/64 limits on day 1 via dynamic dense/sparse Cholesky as tested code (never
+testing.** Keep raw wet scale readings, belt totalizers, moisture fractions, survey volumes and density samples
+fixed as observations `y`. Fit latent dry mass `d`, water mass `u` and applicable densities by minimizing
+`(y − h(z))ᵀΣ⁻¹(y − h(z))` with a constrained Jacobian solver. On matched support, `h(z)` predicts wet mass
+`d+u`, wet-basis moisture `u/(d+u)` where defined, and survey volume `d/ρ_dry` or `(d+u)/ρ_wet` on the
+registered density basis. Enforce exact node balances on the latent dry and water flows and stocks separately.
+Retain off-diagonal shared-bias covariance across SKUs sharing a scale, moisture sample or survey datum
+(ADJ-X5-3). For singular covariance, invert on its supported subspace and require zero residual in null
+directions. Lift mining's 128/64 limits on day 1 via dynamic dense/sparse Cholesky as tested code (never
 re-derived silently). Enforce non-negativity (`I ≥ 0`) natively in the constrained solver paired with a calibrated
 `χ̄²` / Monte-Carlo boundary test so routine empty bins never reconcile to negative tons (`−491.78 dry st`) or
 trigger false-alarm investigations (ADJ-X5-3).
@@ -963,8 +966,11 @@
      replay (`99,600.3007 / 92,001.5036 / 7,598.7971 dry st`, `χ² = 0.355288, p = 0.551135`),
      injected 12,000 dry st gross error
      (`χ² = 12.790377, p = 0.000348`, `MDB_80 = 11,467 dry st`, `2.46%` power at 2,000 dry st), rank-1→rank-2
-     reference-row lift, moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`), empty-pile `I ≥ 0`
-     constrained fit blocking `−491.78 dry st`, shared-bias `ρ = 2/3` joint `χ² = 12.250 (p = 0.0022)` rejection,
+     reference-row lift, and moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`). On the
+     §17.1 empty-pile fixture, require the constrained optimum in dry st `(P, S, I₁) = (49798.00499,
+     50798.00499, 0)` to within `0.01 dry st`, exact latent conservation at solver tolerance, and WLS objective
+     `0.65618177` within `1e-6`. Calibrate boundary significance with the registered constrained null.
+     Require shared-bias `ρ = 2/3` joint `χ² = 12.250 (p = 0.0022)` rejection,
      and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill it, replay after
      lost acknowledgement and then settle. Require 40 dry st remaining and one custody event. A stale second
      reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
````

### R3-cod_3-03

§13.4 permits distinct authorized fulfillment transitions against one reservation. §33.5 binds custody
transitions to authoritative ticket event and revision and reduces downstream consequences once per transition.
§17.4 stores only a `DomainEffectKey` and §17.5 demands one custody row per business effect. On a single
60-st release/leg with authorized 35-st and 25-st fulfillments, a uniqueness constraint on the effect key
will reject the second shipment. Using occurrence identity to allow the second shipment would also admit
a retry with a fresh occurrence ID. §20 dispatch and §25 accounting consume the §17 custody record.
Persist the existing §33 transition identity alongside the effect key so each consumer can distinguish a
second authorized delivery from a repeat of evidence already applied. Keep the single-fulfillment R1
fixture and add its split control under the same stage.

````diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -800,8 +800,9 @@
 
 **ADR-TALLY-01 · Append-only `MaterialParcel` custody ledger and single B2→B4→B8 `CustodyTransferEvent`.** Every
 physical movement (extraction → ROM → plant → pile layer → railcar/yard → truck load-out → internal plant or
-external sale) appends an immutable `CustodyTransferEvent` referencing parent parcels and domain effect key
-(ADJ-X8-1). To close wet-basis billing, freight and severance taxes against dry-basis physical conservation, idle-
-capacity absorption (`KAT-AGG-03`) and stripping/lot elimination (`KAT-AGG-05/11/12`), every transfer carries paired
+external sale) appends an immutable `CustodyTransferEvent` referencing parent parcels, its domain effect key
+and its authorized §33 custody transition (ADJ-X8-1). To close wet-basis billing, freight and severance taxes
+against dry-basis physical conservation, idle-capacity absorption (`KAT-AGG-03`) and stripping/lot elimination
+(`KAT-AGG-05/11/12`), every transfer carries paired
 `as_weighed_wet_st`, `moisture_claim`, `reconciled_dry_st`, `lot_id`, `origin_entity_id`, `stripping_phase_tag`,
 `normal_capacity_hours` and `actual_hours`, bound to `(SiteId, LegalEntityId, CustodyNodeId, OperationEpisodeId,
@@ -861,7 +862,7 @@
     pub composition: StreamComposition, pub release_state: CustodyReleaseState,
 }
 pub struct CustodyTransferEvent { // single B2 -> B4 -> B8 hand-off (ADJ-X5-7, ADJ-P-5)
-    pub effect_key: DomainEffectKey, pub occurred_at: AggTime,
+    pub effect_key: DomainEffectKey, pub transition_key: EffectTransitionKey, pub occurred_at: AggTime,
     pub from_node: CustodyNodeId, pub to_node: CustodyNodeId,
     pub source_parcels: Vec<ParcelRevisionRef>, pub destination_parcels: Vec<ParcelId>,
     pub site_id: SiteId, pub operation_episode_id: Option<OperationEpisodeId>,
@@ -894,11 +895,13 @@
   term)`), with `I ≥ 0`; no adjustment may be inserted as a silent plug to clear a residual (INV-P9, ADJ-X5-3).
 - **INV-TALLY-2 (Single consumption across reservation, custody and settlement).** Reserve against free stock.
   On fulfillment, atomically settle the corresponding reserved amount, debit source parcels and credit the
-  destination, with one durable custody event per business effect. Settlement reads custody and applies no stock
-  debit. The common `DomainEffectKey` links distinct lifecycle states. Exact retries return committed receipts.
-  Different payloads attempting an already committed transition conflict (§§13, 33, ADJ-X8-1). Internal transfers
-  never book as external sales. Unweighed legs carry a typed absence for the scale reading. §20 and §25 refuse
-  any scale-based action that needs that absent observation.
+  destination, with one durable custody event per authorized `EffectTransitionKey`. Derive it under §33 from the
+  effect, custody phase and authoritative ticket event and revision, or durable movement event for an unweighed
+  leg. A distinct authorized partial consumes only its portion of the outstanding reservation. Settlement reads
+  custody and applies no stock debit. The common `DomainEffectKey` links the reservation and its transitions.
+  Exact retries return committed receipts and payload changes at a committed transition conflict (§§13, 33,
+  ADJ-X8-1). Internal transfers never book as external sales. Unweighed legs carry a typed absence for the scale
+  reading. §20 and §25 refuse any scale-based action that needs that absent observation.
 - **INV-TALLY-3 (Identifiable attribution only).** Bias attribution requires full-rank observable Jacobian, posterior
   bias correlation `|corr| ≤ 0.8` and reported `MDB` power; rank-deficient or low-power closures emit bounds or
   `ProvisionalLowRedundancy`, never pinpoint blame (B2 §6.4, E225).
@@ -965,9 +968,12 @@
      (`χ² = 12.790377, p = 0.000348`, `MDB_80 = 11,467 dry st`, `2.46%` power at 2,000 dry st), rank-1→rank-2
      reference-row lift, moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`), empty-pile `I ≥ 0`
      constrained fit blocking `−491.78 dry st`, shared-bias `ρ = 2/3` joint `χ² = 12.250 (p = 0.0022)` rejection,
-     and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill it, replay after
-     lost acknowledgement and then settle. Require 40 dry st remaining and one custody event. A stale second
-     reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
+     and `SurveyPostingGate` noise refusal (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill it, replay after
+     lost acknowledgement and then settle. Require 40 dry st remaining and one custody event. Also split the
+     same 60-st reservation into 35 and 25 dry st under one effect key and two authorized custody transitions.
+     Require residual reservations of 25 and 0 dry st, two durable custody events after retrying the second,
+     40 dry st remaining after settlement and zero extra stock debits on retry or settlement. A stale second
+     reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
   2. *M1 exit calibration, negative control & trace (`WP-13/BD-029`, E226, L12):* across `≥ 200` independent
      replicates of seeded belt-scale drift (+4%) and moisture/density bias, require `85–95%` empirical 90% CI
      coverage (kill band `80–97%`), `≥ 80%` detection power at the predeclared material bias, `0` silent plugs, a
````

### R3-cod_3-04

The §38.8 Week-1 roster calls all 14 DOJ/FTC/NAAG documents `T1`. Appendix E.2 already splits them
between federal `T1` and state `T3`, and Appendix F.2 grants the federal category only to verified
federal works. The New Jersey AG complaint served by NAAG (E791) is a concrete counterexample to
copying the roster tier into endpoint records. Such a copy could bypass the T3 raw-export control.
Make the display-group join explicit and exercise a raw E791 export in the existing F.4 suite.

Two other headings can lead a registry author to the wrong terms receipt. F.2 puts the `[U]` Sentinel-2
candidate at `T2` even though E.1 defaults unresolved terms to `T3`. F.2 also assigns the NPRI OGL-Canada
label to the whole StatCan/NRCan group even though E.4 distinguishes OGL-Canada from StatCan Open.
Use the existing exact-source rules and pinned terms status for both.

````diff
--- a/planning/plan_parts/P6B.md
+++ b/planning/plan_parts/P6B.md
@@ -508,6 +508,6 @@
 | `dot.lettings` | WSDOT `ASA` + `UBA`, ODOT-OR bid ZIPs (`2021–2026`), TxDOT 42-day bid dashboards | `Live` | `T3` | `Contract` installed-bid measurand only; separate letting/award/pub clocks (`ADJ-P-6`, E872–E873, E889–E895) |
 | `bls.eia_macro` | BLS `WPU1321`, `PCU212312`, `PCU212321`, `QCEW`, `OEWS`; EIA PADD diesel & EPM 5.6.A | `Live` (`212313`/`212319` `Unavailable`) | `T1` | Reject discontinued PPI IDs; diesel freshness `< 14 d` (E822–E827) |
 | `sec.edgar_agg` | EDGAR bulk `companyfacts.zip`/`submissions.zip` + targeted 10-K/Q/Ex.95 (`VMC,MLM,CRH,KNF,EXP,AMRZ`) | `Live` | `T3` | Shared `≤ 10 req/s` token bucket + declared `User-Agent`; freeze metric basis (`E018`, `P04-C06/C09`, E772–E782) |
-| `doj_ftc.cis` | 14 DOJ/FTC/NAAG complaints & CIS filings (`1999–2026`) | `Live` (DOJ index 403; direct docs live) | `T1` | Historical market fixtures (`E783–E794`); direct document URLs pinned |
+| `doj_ftc.cis` | 14 DOJ/FTC/NAAG documents | `Live` (DOJ index 403) | `T1` / `T3` | Market fixtures (`E783–E794`) |
 | `net.ntad_usace` | NTAD rail (`302,774` links) & STAA road (`478,999`), USACE `Docks`, `FAF5.7.1` + `FAF6`, `TCEQ APO`, `NC DEMLR` | `Live` (`HIFLD`/`FHWA` `Unavailable`) | `T1`/`T3` | Zero ODbL; body canary defeats JSON `404` & HTML `SERVER ERROR`; dual FAF vintage (E769, E795–E807, E874, E916, E937) |
 | `epa.ejscreen_pedp` | PEDP 2024 EJScreen | `ArchivedSubstitute` | `T3` | Pin archive bytes (E767). |
@@ -514,4 +514,7 @@
-| At-risk state and Canadian feeds | See E.3–E.4 | Per endpoint | Per endpoint | Use the exact E.3–E.4 terms. |
+| At-risk state and Canadian feeds | See E.3–E.4 | Per endpoint | Per endpoint | Use the exact E.3–E.4 terms. |
+
+The `doj_ftc.cis` priority group resolves through the merger-case display group in §E.2. Derive the tier
+for each pinned document from its own terms and authorship.
 
 **Minimum Validation Corpora (`MVC-0`, `MVC-1`, `MVC-2`, DESIGN; aligned with `P4.md` `ADR-TWIN-05`):**
 
@@ -703,7 +706,11 @@
 | Overture Maps Places (`overture.places`) | `https://stac.overturemaps.org/catalog.json` (terms `https://docs.overturemaps.org/attribution/`) | Overture Maps | POI features (`2026-11-18.0` v2.0.0; multi-licence per record!) | Monthly (next 2026-12-16) · `Live` | `T2` (CDLA-2.0 / Apache-2.0 / CC0, `X2 #17`) | `E764`–`E765` |
 | OpenStreetMap & Overture Base/Bldgs/Trans (`osm.odbl`) | `https://overpass-api.de/api/interpreter` · `https://taginfo.openstreetmap.org/api/4/tag/stats?key=landuse&value=quarry` | OSM / Overture | `19,032` U.S. quarry polygons; `24,361/27,648` GNIS nodes | Continuous / monthly · `Live` | `T4` (ODbL 1.0 in core DBs; `OPEN-DATA-1`) | `E760`–`E763`, `E765`, `P04-C05` |
 
-*Additional `R6a` federal feeds verified in research prose without a dedicated `MOR_CASE` `E###` row (promote into
+Resolve federal and state merger-case documents separately. The NJ AG complaint (E791) is `T3` under
+§F.2. Apply `T1` only to verified federal works without third-party rights. A case landing page can link
+documents with different tiers.
+
+*Additional `R6a` federal feeds verified in research prose without a dedicated `MOR_CASE` `E###` row (promote into
 `sources.toml` upon M0 Week-1 mirror receipt):* FHWA HPMS 2024
 (`https://data.transportation.gov/api/views/42um-tgh5.json`,
 `T1`), FMCSA Company Census (`https://data.transportation.gov/api/views/az4n-8mr2/columns.json`, `T1` with mandatory
@@ -869,7 +876,7 @@
 | Tier | Dataset Families (per-source rows: App. E.2–E.5) | Permitted Use & Export Rule | Mandatory Control / `FMT-NOTICE-1` |
 |---|---|---|---|
 | **`T1PublicDomain`** | Verified U.S. federal works (`17 U.S.C. §105`) and `CC0`: `MSHA`, `USGS`, `EPA`, `Census`, `BLS`, `EIA`, `NTAD` (CC0), `FAF`, `SNBI`, `NHCCI`, `STB` (`PUWS`/`URCS`), `USACE`, `NOAA`, `BLM`, `USAspending`, federal `DOJ`/`FTC` filings. | Redistributable verbatim subject to `ConfidentialityRule` (strip `FMCSA` PII, preserve `USGS` `"W"` and `CBP`/`QCEW` suppressions, `G-DATA-CONF`). | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; attach `shares_input_with` lineage (`FQUARRY-REF-270`). |
-| **`T2OpenAttribution`** | `CA DMR All Mines` (`CC BY`, E881), `ON MNR ARA` (`OGL-ON`, E843), `BC NoW PMA` & `1930–2019` (`OGL-BC`, E855–E856), `QC SIGÉOM` (`CC BY 4.0`, E851), `Canada NPRI` & `StatCan`/`NRCan` (`OGL-Canada`, E836, E839), `AB Task Force` (`OGL-AB`, E859), `Overture Places` (per-record `CDLA-Permissive-2.0` / `Apache-2.0` / `CC0`, E765, `X2 #17`), `Sentinel-2` (`Copernicus` `[U]`). | Redistributable **only** with a deterministic `FMT-NOTICE-1` bundle covering every input in the `LicenceSet` union (source attribution, licence URL, change indication where required). | Refuse export (`FQUARRY-REF-253`, exit 7) if `notice_bundle_sha256` is missing, stale, or omits per-record Overture `Places` licences (`X2 #17`). |
+| **`T2OpenAttribution`** | See source terms below | Export with valid notices and grants | `FQUARRY-REF-253` (7) |
 | **`T3IsolatedOrFactsOnly`** | (a) State public records without stated open reuse licence (`TxDOT`, `PA DEP`, `VA DMM`, `OK DOM`, `WSDOT`, `ODOT`, `SCDOT`, `Iowa`, `NC`, `MO`, `NY`, `OH`, `MN`, `FL`, `CO`, `AZ`, `UT`, `TCEQ`, `TxGIO`, `WA`/`WI` parcels); (b) copyrighted/internal-use/access-only reports (`CGS MS 52` `"All rights reserved"` E885, `TOARC 2024` `"For internal use only"` E849, `BC Potential` `"Access Only"` E858); (c) private `SEC EDGAR` filings (`10-K/Q/8-K/Ex.95`, private filer copyright, `P04-C06`); (d) `ATRI`, `LCA`, `PEDP` mirror, `ASTM`/`AASHTO` precision facts; (e) M0–M1 oracle `FMT-GEO-1` (`Transferred`). | **Zero raw redistribution** of PDFs, expressive tables, maps, or bulk filings (`FQUARRY-REF-264`, exit 7). Store raw CAS mirrors privately under `fquarry-mirror`; export only cleared numeric `Claim`s, factual citations with units/dates/support, or anonymized analog parameters (`max_verbatim_bytes` capped). | `IsolationBoundary::{FactsOnlyNoRawExport, SubprocessOnly, OracleLaneTransferred}`; shared SEC Fair Access `≤ 10 req/s` + `User-Agent` across all workers (`E777`, `P04-C09`); `TOARC` & `BC Potential` held citation-only pending `OPEN-DATA-2`. |
 | **`T4Banned`** | `OSM` (`landuse=quarry`, roads), `Overture` Base/Buildings/Transportation, `MS USBuildingFootprints` (`ODbL 1.0`, E763, E765); paid commercial decks (`Dodge`, `ConstructConnect`, `Command Alkon`/`Propeller` third-party, `Fastmarkets`, `Regrid`, `AggFlow`, `Bruno`, `JKSimMet`); confidential STB Waybill; DHS HIFLD Secure (DUA-gated, E768); non-public competitor data. | **Zero ingest into core or redistributable derived DBs.** Under `ODbL 1.0 §§4.3–4.6`, public use of a Derivative Database — or of a Produced Work made from a Derivative Database even without downloading the DB — triggers share-alike and a machine-readable offer (`P04-C05`). | Hard-refused at constructor (`FQUARRY-REF-251` / `701`, exit 7); clean `T1`/`T2` alternative (`NTAD`/`TIGER`/`3DEP`/`NLCD`/Overture `Places`) emitted in `fix_cmd`. Optional isolated ODbL sidecar gated on `OPEN-DATA-1`. |
 
@@ -876,4 +883,15 @@
-### F.3 Statutory confidentiality, differencing, PII and competition-law walls
+`T2OpenAttribution` examples include CA DMR All Mines (CC BY, E881), ON MNR ARA (OGL-ON, E843),
+BC NoW PMA and 1930–2019 (OGL-BC, E855–E856), QC SIGÉOM (CC BY 4.0, E851), Canada NPRI
+(OGL-Canada, E836), StatCan/NRCan (per-endpoint terms in §E.4, E839–E842), AB Task Force
+(OGL-AB, E859), and Overture Places (per-record CDLA-Permissive-2.0, Apache-2.0 or CC0, E765, X2 #17).
+Require a deterministic `FMT-NOTICE-1` covering every input in the `LicenceSet` union with attribution,
+licence URL and change indication where required. Missing, stale or incomplete notices, including
+missing per-record Overture Places licences, refuse under `FQUARRY-REF-253`.
+
+The §38.8 Sentinel-2 proxy has unresolved terms ([U]) and stays `T3IsolatedOrFactsOnly` under §E.1.
+Verify the exact release terms before assigning an open tier or using it in a redistributable artifact.
+
+### F.3 Statutory confidentiality, differencing, PII and competition-law walls
 
 Information classification, use restrictions (purpose, expiry, licence, onward use), and release authorization
 operate as **three separate axes** enforced at fetch, training, and export (`P04-C15`, §33). Under ODbL
@@ -932,7 +950,10 @@
 | Quarantine conservation & zero stand-ins | `G-DATA-QUAR`, `G-DATA-MIRROR` | `FQUARRY-REF-260` (3), `261`/`267` (8) | `GATE-DATA-01`/`02`/`03`: PA `"Total Recycling Corp"` preserved, 1-row drop refuses, 1-byte tamper/missing CAS refuses | Every PR / M0 |
 | Non-circularity & synthetic partition | `G-DATA-CIRC`, `G-DATA-SYNTH` | `FQUARRY-REF-270` (3), `259` (8) | `GATE-DATA-01`/`03`: USGS↔MSHA overlap & unknown quarterly ancestry refuse (`270`); `synthetic: true` refuses (`259`) | Every PR / M0 |
 | Competition wall (`INV-P8`) | `G-DATA-CONF`, `Fence` (§21) | `FQUARRY-REF-701` (7) | `GATE-DATA-01` & §21: rival private quote on derived tag refuses; multi-firm live gym seat refused (`ADJ-X3-3`) | Every PR |
-| Franken-suite licence rider (`E591`) | `G-LIC-RIDER` | `FQUARRY-REF-269` (7) | `GATE-LIC-01`: resolved `LICENSE` bytes, Restricted-Party refusal & single-field disposition mutation | Every PR / release |
+| Franken-suite licence rider (`E591`) | `G-LIC-RIDER` | `FQUARRY-REF-269` (7) | `GATE-LIC-01`: resolved `LICENSE` bytes, Restricted-Party refusal & single-field disposition mutation | Every PR / release |
+
+As an additional `GATE-DATA-01` T3 control, resolve the §E.2 New Jersey AG complaint (E791) and require
+`FQUARRY-REF-264` on raw export despite the federal documents in its display group.
 
 ```PART-REGISTERS
 ADR-DATA-01 | Four-tier licence firewall (T1-T4), LicenceSet union and per-record FMT-NOTICE-1 attribution | §38.3
````

### R3-cod_3-05

I checked all 27 ADRs against their decision paragraphs and method verdicts. All eight in P6B give
an explicit rationale. Four of the 19 in P3A would benefit from an explicit reason for the chosen
default, independent resource accounts, the ordering of the checks or the authorization split.
These sentences explain the existing acceptance criteria.

````diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -44,7 +44,8 @@
 density basis and sampled test claims on their true sample support. Sparse drill-hole or face assays stay on sample
 support; whole-bench projections carry explicit sampling and change-of-support error. Optional 3D block grids map
 into benches while conserving extensive bank mass and enter only at M3 when held-out extraction data prove a phase
-decision gain after drilling and modelling costs. B2 §6.1, X5 §4, ADJ-X5-1.
+decision gain after drilling and modelling costs. B2 §6.1, X5 §4, ADJ-X5-1.
+*Why:* Bench and facies support keeps advance decisions at the scale justified by the available samples.
 
 **ADR-DEP-02 · Typed seven-layer reserve bridge with explicit `BridgeFormula` and independent depletion tracks.**
 Represent mineral state across seven explicit transitions: (1) Owned/Leased Mineral, (2) Geological Resource,
@@ -556,7 +557,8 @@
 full FA-3 campaign optimization. Conserve dry solids and water independently across
 feed moisture, make-up water, clarified recycle, product retained moisture, pond sludge water, evaporation, seepage
 and permitted discharge (X5 §3.3). Track pond working volume, settled-solids dry mass and bulk consolidation density
-as hard constraints in the Campaign LP; unknown or conflicted headroom excludes affected wash actions (INV-P6).
+as hard constraints in the Campaign LP; unknown or conflicted headroom excludes affected wash actions (INV-P6).
+*Why:* Separate balances keep recycled water from counting as fresh supply and expose pond headroom before scheduling.
 
 ### 16.4 Types and interfaces
 
@@ -815,7 +817,8 @@
 missing detention/fuel/minimum-load fees, legal-payload breaches (§20) and missing IRC §613 `end_use_class`
 (§25; B2 §6.4, IW-04, ADJ-X8-5). Enforce a circular-meter guard (`G-TALLY-1`) refusing precision claims whenever a
 single belt scale supplies both production and stockpile delta. The first field adapter is an independent metrology
-export (scale tickets + belt scale, e.g., Command Alkon read-only CSV/JSON), never an ERP balance dump (ADJ-X8-5).
+export (scale tickets + belt scale, e.g., Command Alkon read-only CSV/JSON), never an ERP balance dump (ADJ-X8-5).
+*Why:* Categorical checks preserve transaction identity and the independence assumptions the statistical fit needs.
 
 **ADR-TALLY-03 · Nonlinear (Jacobian) WLS with full shared-bias covariance, dynamic sizing and `I ≥ 0` boundary
 testing.** Reconcile raw observations — wet scale-house mass `M_wet`, belt totalizers, moisture fractions `w`,
@@ -1062,7 +1065,8 @@
 matching project, spec revision, lot sampling evidence and each required project test or acceptance receipt.
 Re-run against actual ship time and current hold/approval epoch at fulfillment (§§20, 33).
 Trap non-APL catalogues (ADOT clearance, KYTC Source Book) as `EnvironmentalClearedOnly` / `DirectoryOnly`, never
-`Qualified` (`FQUARRY-REF-116`).
+`Qualified` (`FQUARRY-REF-116`).
+*Why:* An approval establishes eligibility at source scope, while lot evidence establishes shipment conformance.
 
 **ADR-QUAL-02 · Strict property additivity, physical-basis and false-friend law.** Enforce seven method-bound
 aggregation classes across every blend preview and `SpecCheck` (B2 §6.3, ADJ-X5-6):
````

## Rulings challenged

None.

## Checked and fine

The read-only `python3 -I planning/brenner/deliverables/scripts/x5_b2_audit.py` rerun reproduced LP Cases A–E,
both FA-3 optima, both open-water negative controls, the regular WLS fit, the shared-bias rejection, and the
coverage and promotion operating characteristics. The cited stage and WP/BD assignments agree with §45.3
and §§46–47. The WP-21 wash recipe remains pending a stage and independent receipt. I also checked the
registered dispatch/qualification seam, TxDOT program key, mirror-state separation and first-publication
clocks against their consumers. The assigned parts were inspected read-only.
