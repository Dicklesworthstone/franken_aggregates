## 38. Public-data lane: sources, mirrors, licence tiers, confidentiality and validation corpora

### 38.1 What it owns and decisions served

The public-data lane owns external source registration, local content-addressed mirroring, endpoint health checks,
licence-tier and confidentiality enforcement, dialect-governed quarantine parsing, measurement-lineage tracking,
Minimum Validation Corpus assembly (`MVC-0`, `MVC-1`, `MVC-2`), and first-publication snapshot capture for the
day-1 real-world monitor tape (`RL-AGG-01..05`, §11; E716–E944, ADJ-P-6). Persisted S0 schema contracts live in
`fquarry-core::data_contract` and cross-closure wire envelopes (`FMT-CORPUS-1`, `FMT-GEO-1`) live in `fquarry-wire`
inside the `main` workspace (`PLAN_SPINE` §S9, ADJ-P-1). All raw fetching, `fsqlite =0.5.1` staging, dialect
quarantine, and corpus compilation live in the isolated `ingest/` closure (`fquarry-mirror` binary under a
non-agent OS account plus `fquarry-ingest`), keeping `fsqlite` out of `main` (INV-P7, ADJ-X2-4). Native spatial
tooling (`fquarry-geo`) is deferred until M2+ earns a qualified use; M0–M1 compile bounded external geometry only
through the dev-only `oracle` lane (`FMT-GEO-1`, ADJ-X1-7, §10), carrying scoped lane-certificate producer evidence
and independent readback verification (§10.4).

Four recurring aggregates decisions depend on this lane, each constrained by what public data actually observe:

1. **Analog world grounding and prior framing (M0–M1; `Analog-Limestone-01`, `ADR-WEDGE-01`).** Operations and
   commercial engineers need realistic rock-durability cards, productivity dispersion, haul/fuel economics, and local
   market geometry to test slate, tally, and dispatch policies without inventing arbitrary numbers. Public sources
   anchor rock tests (`TxDOT` CRSQC/BRSQC, `WSDOT` ASA, `SCDOT` QPL 2, `Iowa` IM T203; E869–E870, E889, E919, E924),
   hauling costs (`ATRI` $2.336/mi all-in, $1.854/mi ex-fuel, $71.57/h ex-fuel in 2024–2025, E675–E679; `EIA` U.S.
   on-highway diesel $5.695/gal on 2026-11-23, +$1.864/gal YoY, E826; industrial electricity 9.52 ¢/kWh in Sep 2026,
   E827), and local market geometry (14 `DOJ`/`FTC`/state-AG matters showing 2–4 qualified local rivals and 100–200 mi
   unit-train yard feeds, E784–E794).
2. **Non-circular twin calibration and structural checks (M0–M3; Part IV §§28–31).** Market analysts and regional
   planners evaluate supply reach, rail/barge terminal economics (break-even ~750,000 st/yr at $3.0M/yr fixed ÷
   $4.00/st margin, KA-AGG-38), and permitting horizons. Because U.S. MSHA reports labor hours rather than stone or
   sand-and-gravel tonnage (30 CFR §50.30, E724–E726) and USGS estimates nonrespondents from MSHA worker hours
   (E735; 25% of 2022 crushed stone and 53% of S&G unspecified-estimated, E738), only independent state returns
   (`PA DEP`, `VA DMM`, `OK DOM`, E905–E914, E920–E921, P02-C02) and multi-epoch `3DEP`/`NLCD` geometry (E748, E754)
   support non-circular checks.
3. **Prospective external monitoring (M0–M4; §11 `RL-AGG-01..05`).** Risk leads and model auditors track real-world
   macro volume, inflation, issuer shipments/ASP, MSHA labor hours, and public DOT aggregate lettings under
   register-before-resolve clocks (INV-P4, ADJ-P-6).
4. **Legal, licensing, confidentiality, and competition-wall compliance (continuous).** Every ingest, join, training
   pack, evaluation run, and external export passes hard type-enforced boundaries covering ODbL 1.0 share-alike
   (E763, E765, P04-C05), copyrighted or internal-use documents (`CGS MS 52`, `TOARC`, `BC Potential`, private SEC
   filings; E849, E858, E885, P04-C06–C07), statutory confidentiality (`CA PRC §2207(g)`, E883, P04-C08, ADJ-X2-5),
   personal contact PII (`FMCSA`, parcels), non-public competitor inputs (`INV-P8`, `FQUARRY-REF-701`), and the
   Franken-suite OpenAI/Anthropic evaluation rider (`E591`, ADJ-P-9, P04-C10).

**Verified 2025–2026 base rates shaping the lane (FACT):**

- **No public federal dataset comprehensively and consistently observes site production, effective capacity,
  transaction prices, economic reserves and customer demand across the industry (`ADJ-E1-23`).** Selected SEC
  Item 1304 (`17 CFR §229.1304`) material individual-property disclosures and Exhibit 96 technical reports supply
  narrower property-support observations (`IssuerPropertyDisclosure`, §28.4) whose selection, measurement basis,
  vintage and independent verification are modeled explicitly without expanding coverage to undisclosed sites or
  equating reported production to effective capacity. For the largest aggregates issuers that observation is mostly
  absent: Vulcan, Martin Marietta, CRH and Amrize state that no individual property is material and file no Exhibit
  96 (E772–E773, E830–E831); among the companies checked only Titan America (Pennsuco, Roanoke) and USLM (lime)
  filed Exhibit 96 (E832; all DIGEST-EXT). Their reserves appear in §229.1303 summary tables by division or state
  group (E665–E666), which enter at that summary support, never at a site. A "not individually material" statement
  is selection evidence stored as a typed absence, never a capture failure. MSHA active/intermittent aggregates IDs
  total 4,334 Stone
  (1,059 portable = 24.43%) and 6,029 Sand & Gravel (2,963 portable = 49.15%) as of 2026-11-27, with only 113 of
  589,105 metal/nonmetal yearly rows carrying non-zero `ANNUAL_COAL_PROD` (0.0192%, a coal field; E717–E721, E726).
  Across `PA DEP` 2025 commercial limestone sites (`n = 123`, ≥10k st, ≥1k h), annual output per reported work-hour
  spans **6.8×** p90/p10 (6.0–41.0 st/h, p50 = 15.3 st/h, `log_sd = 0.76`, in-sample site MedAPE = 39.4%,
  E905–E907, ADJ-X2-2), killing point-estimate site twins (`ANTI-2`). That ratio is an annual labor-productivity
  ratio, not an hourly crusher rate (`1.5 Mst/yr ÷ 15.3 st/h ≈ 98,039 labor-h/yr`, ADJ-X2-2).
- **Public-data rot and soft failures are active.** Verified 2026-11-28: `epa.gov/ejscreen`, `hifld-geoplatform`
  open hub, `txdot .../mpl/brsqc.pdf`, `wa dnr Active_Surface_Mine_Permit_Sites`, `mndot .../aggregate.html`,
  `nysdot .../approved-materials`, and `ohiodnr.gov/industrialminerals` all returned HTTP 404 (E767, E769, E700,
  E893, E928, E942); `fhwa.dot.gov/pavement/aggregates/producers.cfm` returned HTTP 200 with a `SERVER ERROR` body
  (E937); `epa` AIM stormwater data are frozen at 2026-04-23 pending MSGP reissuance (E756, E759); `BLS`
  discontinued industry PPIs 21231/212311/212313/212319 and granite 132101213 after Oct 2025 (E823); `FPDS ezSearch`
  retired 2026-02-24 (E828); `CBP 2024` remained unreleased following Commerce DAO 216-26 (E813–E815).
- **Quarterly macro coverage is narrower than 50 states.** `USGS` Q2 2026 MIS (dated Sep 2026, PDF SHA-256
  `22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68`) publishes 43/50 numeric state cells for crushed
  stone, 42/50 for construction S&G, and 38/50 combined (85 commodity×state cells, not 100; E740, P02-C06).
- **Suite licence pins.** Six checked release tags and nine inspected audit pins share byte-identical
  `LICENSE` bytes. Appendix F.1 records the tag revisions and audit pins separately (SHA-256
  `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`), defining Restricted Parties (OpenAI,
  Anthropic, affiliates, and persons acting for or for the benefit of them) and expressly including benchmarking,
  testing, and incorporation into an `"evaluation harness"` as covered uses (E591, ADJ-R10, P04-C10), even where
  `Cargo.toml` writes `license = "MIT"` (E261, E579).

### 38.2 Verdicts on method

| Candidate | Verdict | Role in §38 (Anchors) |
|---|---|---|
| Full synthetic `FA-1` first, deferring public mirrors to M2+ (`H-B5-A`) | **DOWNGRADE** | Deferred to M2; Week-1 mirroring cannot wait while federal/state endpoints rot (`X2` UPHOLD, `E767`, `E893`). |
| Spatial metro twin (`FA-5`) first from public data (`H-B5-B`) | **KILL** | Killed as wedge; PA 6.8× site spread and ODbL/GIS sinkhole disqualify it (`X2` UPHOLD, `ADJ-X2-2`). Thin tabular source spine kept. |
| Narrow synthetic operational wedge waiting on tenant feeds (`H-B5-C`) | **AMEND** | Core fallback engine with explicit `synthetic: true` provenance and independent mirror/clock (`X2` AMEND). |
| Public-data forecasting lane first to gate the gym (`H-B5-D`) | **KILL** | Killed as blocking gate; macro series lack 24-mo power and public lanes never identify quarry operating skill (`ADJ-P-6`, `P02-C07`). |
| Dual-track `Analog-Limestone-01` + Day-1 `MVC-0` spine (`H-B5-E`) | **ADOPT (AMENDED)** | Adopted as `ADR-WEDGE-01`: ≤2 tabular `ingest/` crates in M0–M1, thin priority mirror with explicit statuses, non-circular `VA/PA/OK` bench, and day-1 monitor tape (`ADJ-X2-1/2/4`, `ADJ-P-6`). |
| Rake MSHA hours to a national point-estimate site inventory (`H-B6-A`) | **KILL** | Baseline comparator only; never a site-tonnage fact (`X6` UPHOLD, `P02-C03`, §29). |
| Binary public/private data flag or `.gov` public-domain inference (`P04-C06/C15`) | **KILL** | Replaced by `T1`–`T4` firewall + purpose/recipient grants (`CGS MS 52`, `TOARC`, and private SEC filings defeat binary rules). |
| Single `≥ 3` row-count check for confidentiality (`B5 §6.2`, `X2 #16`) | **KILL** | Replaced by transitive joint-release differencing check on `mining operations` (`ADJ-X2-5`, `P04-C08`). |
| DOT `RL-AGG-04` as sole guaranteed 24-month powered skill gate (`B5 §3`, `X3`) | **REJECT / AMEND** | Reclassified as `Contract`-measurand monitor lane until item grain, clusters, and `ρ̂` are measured (`ADJ-P-6`, `ADJ-R6`: 341 eff in 24 mo needs ≥47 items/mo at `ρ = 0.05`). |

### 38.3 Decisions

- **ADR-DATA-01 — Four-tier licence firewall (`T1`–`T4`), `LicenceSet` union and per-record attribution (DESIGN;
  E763, E765, E849, E858, E885, P04-C05–C07, P04-C15, X2 #17/#24).** Every registered source carries exactly one
  `LicenceTier` (`T1PublicDomain`, `T2OpenAttribution`, `T3IsolatedOrFactsOnly`, `T4Banned`), a `terms_url` and
  `terms_sha256` captured before first import, and explicit purpose/recipient grants that survive materialization.
  Carry the union of all source grant references and notices. Permit an operation only when every applicable
  grant covers its artifact class, authenticated purpose, recipient and access time. `T4Banned` is absorbing.
  `T1` is never inferred from a `.gov` hostname: private SEC filer exhibits remain `T3` (`P04-C06`, `X2 #24`),
  Overture `Places` enforces per-record attribution across `CDLA-Permissive-2.0`, `Apache-2.0` (Foursquare), and
  `CC0` (AllThePlaces) at the pinned release (`X2 #17`), `CGS MS 52` (`"All rights reserved"`, E885), `TOARC 2024`
  (`"For internal use only"`, E849), and `BC Potential` (`"Access Only"`, E858) stay `T3` citation/facts-only, and
  `OSM` / `Overture` Base/Buildings/Transportation (`ODbL 1.0`) are `T4Banned` in core and redistributable exports
  unless cleared at the database and Produced Work boundary (`P04-C05`, `OPEN-DATA-1`). *Why:* One contaminated
  ODbL derivative or copied copyrighted table invalidates redistribution of the entire corpus, while per-record
  multi-licence provenance prevents under-attributing `T2` bundles (`FQUARRY-REF-251/253/264`). *Rejected:* Binary
  public/private flags; encoding Overture Places as CDLA-only; putting SEC filings in `T1` and `T3` simultaneously.

- **ADR-DATA-02 — Non-agent `fquarry-mirror` priority capture, endpoint status, body canaries and shared SEC rate
  budget (DESIGN; ADJ-X2-4, P04-C09, E767, E769, E777, E893, E937).** Raw HTTP/SFTP fetching runs solely inside
  `fquarry-mirror` under a non-agent OS user. Raw CAS is private to the mirror and authorized ingest processes.
  Agent sandboxes mount only purpose-scoped admitted projections. Agent CLI verbs never fetch raw external URLs.
  The M0 Week-1 mirror manifest tracks a thin priority list where each source carries an explicit
  `EndpointStatus { Live, ArchivedSubstitute, Unavailable }`, schema and retrieval receipts (`MirrorReceipt`), and a
  non-empty `health_body_canary` predicate that defeats HTTP 200 soft-error traps (`FHWA` `SERVER ERROR` HTML,
  `HIFLD` JSON `"status":404`, E769, E937). All `SEC EDGAR` workers share one durable token bucket capped at
  `≤ 10 req/s` across the entire service user with an owner-configured `User-Agent` contact string, preferring
  nightly `companyfacts.zip` and `submissions.zip` bulk archives before targeted exhibit pulls (`E776–E777`,
  `P04-C09`). *Why:* Uncoordinated workers double the SEC ceiling, status-code checks miss HTML error pages, and
  agent-writable mirrors break prospective time integrity (`INV-P4`). *Rejected:* Agent-executed fetches; blind
  Week-1 capture of 404 routes without status semantics; per-worker SEC rate limiters.

- **ADR-DATA-03 — Compositional confidentiality conjunctions (`ConfidentialityPredicateSet`), joint-release
  differencing, PII stripping, clean-room diligence and provenance-tag competition wall (DESIGN; ADJ-X2-5, ADJ-P-8,
  ADJ-E1-17, ADJ-E1-24, P04-C03/C08, X2 #15–16, E848, E883).** Replace any single scalar confidentiality enum with
  a canonical conjunction `ConfidentialityPredicateSet`: every applicable predicate carries its typed restriction,
  support, applicability, authority and release context at column/record grain with a conservative artifact summary.
  Joining two inputs takes the set union of their predicates; satisfying one predicate never discharges another, and
  narrowing a restriction requires an explicit versioned scope/authority revision rather than switching an enum
  variant (`ADJ-E1-17`). Confidentiality checks run per artifact and transitively across joint releases,
  complementary totals, and changed snapshots. California SMARA annual-report outputs enforce `PRC §2207(g)` /
  `§2205` on **mining operations** (`≥ 3` operations plus combining lead agencies where needed to block reasonable
  inference, never conflated with permits or operators), and any export ingesting protected cells runs a
  subtraction/differencing audit that rejects complementary groups capable of isolating a single operation (e.g.,
  published group of three = 90 minus two known 35 and 25 yields 30, `P04-C08`, `FQUARRY-REF-252`). `TOARC`'s
  distinct municipal rule (`≥ 3` clients with `≥ 2` reporting tonnage, E848) is stored as its own typed predicate,
  never equated to California's. Quarantine strips personal contact fields (`FMCSA` Company Census, parcel owner
  names/addresses) and runs a residual dictionary scan (`FQUARRY-REF-265`). Outside an admitted transaction clean
  room (`DealCleanRoom`, §26.4; disabled by default pending counsel disposition `OPEN-CAP-4` at M4, `NONGOAL-3`,
  `ADJ-E1-24`), non-public competitor data are blocked by `Fence` (`FQUARRY-REF-701`, §21) on upstream and derived
  provenance tags, never by field-name scrubbing (`ADJ-P-8`). An own invoice or signed supply contract with a
  counterparty that also competes is an own-authorized transaction fact for its stated purpose, classified by object
  and purpose rather than counterparty industry alone (`ADJ-E1-24`). *Why:* A single enum cannot represent
  co-occurring restrictions (such as `TenantOperatorOnly` + `PiiStripRequired` or agency suppression + statutory
  count floors), a count floor alone fails subtraction across nested releases, and stripping column names cannot hide
  tainted competitor provenance. *Rejected:* Scalar `ConfidentialityRule` enum; ordinal "strictest wins" replacement;
  standalone `min_ops >= 3` row filter; equating TOARC clients with California operations; field-name-only antitrust
  checks.

- **ADR-DATA-04 — Typed `LineageRole` measurement lineage separating circular estimation from ordinary shared
  structure (DESIGN; ADJ-P-11, ADJ-X6-3/4, ADJ-E1-21, P02-C01–C02, X2 #24, E735, E740, `P4.md` `ADR-TWIN-05`).**
  Every series record declares `measurement_group` and typed `LineageEdge` relations (`LineageRole::{
  ExactArithmeticDependency, EstimatorInput, SharedMeasurementError, SharedSamplingUnit, CommonPhysicalDriver,
  MetadataOnly }`) by exact **series and vintage**. Annual `USGS` stone/S&G totals carry `EstimatorInput` edges to
  `msha.hours` (nonrespondent imputation from MSHA hours, E735); quarterly `USGS MIS` levels inherit that annual-base
  dependency through the OMB 1028-0062 cutoff panel (~65 companies, ~40% share scaling the annual census, `P02-C01`),
  while within-vintage quarterly growth is tagged separately and untraced cell ancestry stays `[U]` (`OPEN-TWIN-5`,
  `X2 #24`). Evaluate lineage against the declared evaluation purpose and score support: `ExactArithmeticDependency`
  or `EstimatorInput` into the claimed target still disqualifies an independent physical-validation test
  (`FQUARRY-REF-270`, exit 3; moved from 303 per `ADJ-P-11`), routing physical-output checks to separately collected
  state returns (`VA DMM`, `PA DEP`, `OK DOM`; E905–E914, E920–E921, `P02-C02`) and independent `3DEP`/`NLCD`
  geometry. `SharedMeasurementError` and `SharedSamplingUnit` trigger blocked inference or covariance grouping.
  `CommonPhysicalDriver` (e.g., independent belt and truck scales at one site) and `MetadataOnly` (e.g., coordinate
  joins) do not automatically establish either independence or circularity. A separately witnessed residual
  (`Y = X + Z` scored on `Y − X = Z` vs `Z_hat`, `KA-AGG-33`) may carry its own narrower validation contract once
  both the subtraction and the independence of `Z` are witnessed (`ADJ-E1-21`). Unproved or incomplete lineage
  remains unproved; typing never grants permission to assume independence. *Why:* Validating an MSHA-hours model on
  USGS state levels measures circular consistency rather than physical accuracy, while untyped `shares_input_with`
  edges conflated circular estimation with shared physical sites, reporting shocks and witnessed residual learning.
  *Rejected:* Treating USGS state totals as an independent MSHA holdout; untyped boolean ancestor rejection that
  refuses valid witnessed residuals or treats same-site independent meters as circular.

- **ADR-DATA-05 — Dialect-governed quarantine parsing, zero-drop row conservation, workbook structural subtotal/
  duplicate controls and zero silent stand-ins (DESIGN; E142, E905–E907, X2 #1–3, `P4.md` §29.4).** Every external
  file enters `ImportQuarantineRegion` under a registered `registries/dialects.toml` row (`FMT-DIALECT-1`) pinning
  encoding (e.g., MSHA latin-1 pipe-delimited CRLF where headers diverge from definition files, E725), native unit and
  mass/price basis (`st` vs `mt`, `cy`, `$/st`), coordinate datum/precision, and free-text `Untrusted<Text>`
  isolation. `QuarantineReport` enforces exact conservation
  `rows_in == rows_accepted + rows_quarantined + rows_excluded` with `rows_dropped == 0` (`FQUARRY-REF-261`).
  Subtotals are detected by workbook row structure — never by substring matching `"total"` (which falsely drops PA's
  Fullerton Slag Bank permit held by `Total Recycling Corp`, `P4.md` §29.4) — and multi-permit duplicate candidates
  (e.g., PA Gettysburg Quarry / Gettysburg Quarry North both at `193,414` source tons / `9,761 h`, plus Potter
  County's 2,000-ton row-vs-summary delta of `103,947,203` vs `103,945,203` source tons, `P4.md` §29.4, `X2 #1–3`) are
  preserved unadjudicated alongside both totals until explicitly reconciled. Missing or hash-mismatched CAS files
  always refuse (`FQUARRY-REF-267`, exit 8), never falling back to in-code stand-ins (`E142`, `ANTI-4`). *Why:* Silent
  row drops, keyword subtotal bugs, and exit-0 stand-ins corrupt denominators without leaving audit trails.
  *Rejected:* Header guessing; silent row skipping; substring `"total"` filters; auto-collapsing rounded duplicate
  keys across different minerals (`X2 #3`).

- **ADR-DATA-06 — Three-tier Minimum Validation Corpora (`MVC-0`, `MVC-1`, `MVC-2`), strict synthetic partition and
  source-specific paywall ceilings (DESIGN; ADJ-X1-7, ADJ-X2-4/6, X2 #85, `P4.md` `ADR-TWIN-05`).** Corpora progress
  from `MVC-0` (M0–M1 tabular priority mirrors + `KA-AGG-01..15` + non-circular `VA`/`PA`/`OK` structural bench +
  day-1 tape), to `MVC-1` (M2–M3 multimodal networks `NTAD`/`USACE`/`FAF`/`PUWS`/`URCS`, `EPA`, `Census`,
  `3DEP`/`NLCD`/`SGMC`/`SSURGO`, `CA`/`ON`/`BC`/`NPRI` regional/boundary feeds), to contingent private `MVC-2`
  (M3–M4 cooperating producer read-only tickets, belt scales, drone surveys, LIMS, and quotes behind tenant walls).
  Every manifest carries an unremovable `synthetic: bool`; `synthetic == true`, `RealEntityAnalog`, and M0–M1
  oracle-lane `Transferred` geometry (`FMT-GEO-1`) are refused by any real-data gate (`FQUARRY-REF-259`, exit 8).
  Each paywalled series maps to a specific free proxy with its own support-specific epistemic ceiling rather than a
  blanket `±30%` uncertainty band (`X2 #85`). *Why:* Clean tiering starts non-recoverable mirrors and clocks in
  Week 1 without pulling GIS or private-tenant blockers into M0, while forbidding synthetic laundering. *Rejected:*
  Single undifferentiated data dump; blanket `±30%` proxy error bands; native GIS in M0–M1.

- **ADR-DATA-07 — Bitemporal first-publication snapshots and revision logging for day-1 monitor lanes (DESIGN;
  ADJ-P-6, ADJ-X6-1, ADJ-X8-3, P02-C08, §11).** For all five §11 monitor lanes (`RL-AGG-01` issuer quarterly,
  `RL-AGG-02` USGS quarterly, `RL-AGG-03` BLS WPU1321, `RL-AGG-04` DOT let items, `RL-AGG-05` MSHA quarterly hours),
  `fquarry-mirror` archives snapshots with validity interval, §9 `AvailabilityBound` and recording time. The §11
  resolver joins the exact cell, capture and independent `PublicationWitnessId` to its expected opportunity. It
  scores only if the intake upper bound precedes both the deadline and earliest qualifying disclosure lower bound.
  An unknown bound or missed first print leaves the opportunity unresolved or retrospective. Later revisions
  remain separate vintages and never overwrite the initial resolution target. Expected rosters are
  maintained independently of model submissions (`ADJ-X8-3`). No milestone guarantees powered skill, and no public
  lane supports claims about quarry operating or management skill (`ADJ-P-6`). *Why:* Retroactive publisher updates
  can invert forecast score signs (`§11.4`), and separating data capture from §11 power inference prevents schedule
  over-promising. *Rejected:* Live-URL scoring; treating `RL-AGG-04` installed bids as FOB prices or a dated M18
  skill guarantee (`ADJ-P-6`, `ADJ-R6`).

- **ADR-LIC-01 — Workflow-scoped OpenAI/Anthropic suite licence rider gate (DESIGN; ADJ-P-9, ADJ-R10, E591,
  P04-C10).** Because all consumed Franken-suite crates share the verbatim OpenAI/Anthropic Rider (`LICENSE:12–44`,
  SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`), `GATE-LIC-01` evaluates compliance
  per actual build, export, and evaluation workflow against the actual actor, beneficiary, artifacts exposed, and
  access path (`FMT-RIDER-1`), inspecting pinned `LICENSE` text digests rather than `Cargo.toml` SPDX tags (E261,
  E579). While `OPEN-LIC-1` (owner = licensor, deadline M0) remains unresolved, the fail-closed default refuses any
  evaluation run invoking Restricted-Party-hosted models (OpenAI, Anthropic, affiliates) or external harness access
  (`FQUARRY-REF-269`, exit 7); owner-run local deterministic/scripted baselines remain admissible. Process splitting
  or API wrapping alone does not resolve the rider (`ADJ-P-9`, `P04-C10`). *Why:* Manifest SPDX labels hide the
  rider and an empty distribution allowlist alone does not govern execution or evaluation-harness access. *Rejected:*
  Checking only `Cargo.toml` `license` fields; assuming subprocess boundaries clear evaluation runs.

### 38.4 Types and interfaces

Persisted S0 schemas live in `fquarry-core::data_contract` (`#![forbid(unsafe_code)]`, zero `fsqlite` or
`asupersync` types) and cross-closure envelopes (`FMT-CORPUS-1`) live in `fquarry-wire`. Mirror execution,
quarantine parsing, differencing audits, and corpus compilation live in `ingest/` (`fquarry-mirror`,
`fquarry-ingest`). In the wire manifest, a `CompiledSourceRef` is a thin source, vintage and digest tuple.
Consumers verify the referenced source and grant manifests before decoding domain records. Wire types use
std and serde only, under §35 INV-SUB-1.

```rust
// DESIGN — persisted S0 schemas in fquarry-core::data_contract (FMT-DATASRC-1, FMT-NOTICE-1, FMT-RIDER-1)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LicenceTier {
    /// T1: Verified U.S. federal work (17 U.S.C. §105, no third-party rights) or CC0.
    T1PublicDomain,
    /// T2: Open attribution/permissive (CC BY 4.0, OGL-CA/ON/BC/AB, StatCan Open,
    /// CDLA-Permissive-2.0, Apache-2.0); export requires deterministic FMT-NOTICE-1 bundle.
    T2OpenAttribution { licence_id: String, required_notice: String, change_note: bool },
    /// T3: Public records without explicit reuse licence, copyrighted/internal-use reports
    /// (CGS MS 52, TOARC, BC Potential), private SEC filings, ASTM/AASHTO facts, oracle lane.
    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize },
    /// T4: Banned from ingest/core/derived DBs (ODbL derived DBs, paid series, confidential waybills).
    T4Banned { reason: BanReason },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LicenceTierKey { T1, T2, T3, T4 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary { FactsOnlyNoRawExport, SubprocessOnly, OracleLaneTransferred }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BanReason {
    ShareAlikeDatabaseTaint,     // OSM ODbL (E763), Overture Base/Buildings/Transport (E765)
    PaidProprietarySeries,       // Dodge, ConstructConnect, Fastmarkets, Regrid, AggFlow, Bruno
    StatutoryConfidentiality,    // CA PRC §2207(g) <3-operation / differencing recovery (E883)
    AntitrustCompetitorData,     // Non-public competitor price/quote/capacity input (INV-P8)
    AccessOnlyOrInternalUseRaw,  // Raw redistribution of TOARC (E849), CGS MS 52 (E885), BC Potential
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointStatus { Live, ArchivedSubstitute, Unavailable }

pub const CA_PRC_2207G_MIN_OPERATIONS: u8 = 3; // E883; statutory constant, never a record field
pub const TOARC_MIN_CLIENTS: u8 = 3;           // E848
pub const TOARC_MIN_REPORTING: u8 = 2;         // E848

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConfidentialityPredicateKind {
    CaPrc2207g { lead_agency_grouping: LeadAgencyGroupingRef }, // floor is the constant; differencing always runs
    ToarcMunicipal { grouping: ToarcGroupingRuleRef },          // proximity, then historical grouping (E848)
    AgencySuppression { code: String },                                       // USGS "W", NRCan "x", QCEW/CBP
    PiiStripRequired,                                                         // FMCSA contacts, parcel owners
    TenantOperatorOnly { tenant_id: TenantId, compartment: CompartmentId },   // MVC-2 Shadow / TwinCalibration
    DealCleanRoom { clean_room: DealCleanRoomRef },                           // §26.4; disabled until OPEN-CAP-4
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConfidentialityPredicate { // ADJ-E1-17 (I06): never an ordinal "strictest wins"
    pub kind: ConfidentialityPredicateKind,
    pub support: SupportScopeRef,
    pub applicability: PredicateScopeRef,      // column, record or artifact scope
    pub authority: AuthorityInstrumentRef,
    pub release_context: ReleaseContextRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfidentialityPredicateSet {       // canonical conjunction; join = set union (ADJ-E1-17)
    pub artifact_summary: BTreeSet<ConfidentialityPredicate>,
    pub scoped_predicates: BTreeMap<ColumnOrRecordLocator, BTreeSet<ConfidentialityPredicate>>,
    pub revision_witness: Option<Digest>,      // narrowing requires explicit versioned scope/authority revision
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeEntry {
    pub source_id: String, pub record_licence_id: String, pub attribution_text: String,
    pub terms_url: String, pub change_note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceSet {
    pub tiers: BTreeSet<LicenceTierKey>, pub notices: Vec<NoticeEntry>,
    pub grants: BTreeSet<SourceGrantRef>, // Each binds source/cut, purpose, audience, artifact, expiry and terms.
}

#[derive(Clone, Debug)]
pub struct DataSourceRecord {
    pub source_id: String,                 // e.g. "msha.mines", "txdot.crsqc", "sec.edgar_sk1304"
    pub canonical_url: String,             // Verified endpoint; never ad-hoc mirror
    pub publisher: String,
    pub snapshot_receipt: Digest,          // DataSourceRecord exists only for admitted snapshots
    pub valid_range: HalfOpenInterval,     // §9 real-world validity interval (not Sim AggTime; ADJ-X6-1)
    pub first_available: AvailabilityBound, // §9 bounds. Unwitnessed capture is retrospective only.
    pub retrieved_utc: ObservationTime,    // Capture time; the receipt binds journal position.
    pub content_sha256: [u8; 32],
    pub terms_url: String,
    pub terms_sha256: [u8; 32],            // Terms snapshot before first import (P04-C15)
    pub vintage_tag: String,               // e.g. "2026-11-27", "MIS-2026Q2", "BRSQC-2026-06-30"
    pub is_observation: bool,
    pub observation_class: SourceObservationClass, // incl. §28.4 IssuerPropertyDisclosure (S-K 1304, ADJ-E1-23)
    pub measurement_lineage: Vec<MeasurementLineage>, // Native field, vintage, group and typed LineageRole edges.
    pub unit_native: UnitBasisSpec,        // st | mt | source_ton_unverified | cy | USD/st | USD/mt | index
    pub licence: LicenceTier,
    pub grants: Vec<SourceGrantRef>,       // Authoritative per-artifact, purpose and recipient terms (P04-C15)
    pub confidentiality: ConfidentialityPredicateSet, // canonical predicate conjunction (ADJ-E1-17)
    pub dialect_id: String,                // registries/dialects.toml (FMT-DIALECT-1)
    pub health_body_canary: String,        // Defeats HTTP 200 soft-error pages (E937, E769)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceObservationClass { // ADJ-E1-23; the class never widens the source's own support
    PublisherSeries,           // agency or state statistic at its published support
    IssuerCompanyMetric,       // 10-K/10-Q company or segment metric at its exact basis (E018)
    IssuerSummaryReserveTable, // §229.1303 table by division or state group (E665); never a site
    IssuerPropertyDisclosure,  // §229.1304 property table or Ex.96 at property support (§28.4)
    IssuerSelectionStatement,  // the filing's material-property selection, incl. "none material" (§28.4)
    ContractMeasurand,         // DOT installed-bid items (RL-AGG-04); never an FOB price
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineageRole { // ADJ-E1-21 (I11)
    ExactArithmeticDependency, // disqualifies independent target validation (FQUARRY-REF-270)
    EstimatorInput,            // disqualifies independent target validation (e.g. MSHA -> USGS)
    SharedMeasurementError,    // triggers covariance / blocked inference
    SharedSamplingUnit,        // same site, permit, respondent or reporting unit in both splits: block grouping
    CommonPhysicalDriver,      // same physical site/process; neither auto-independent nor auto-circular
    MetadataOnly,              // e.g. coordinate/ID join; non-circular if score target is independent
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineageEdge {
    pub target: MeasurementNodeRef, pub role: LineageRole, pub witness: Option<Digest>,
}

// A node is scoped to a frozen source snapshot, native field and applicable support group.
pub struct MeasurementLineage {
    pub field: MeasurementNodeRef, pub measurement_group: Option<MeasurementGroupId>,
    pub edges: Vec<LineageEdge>, pub residual_witness: Option<ResidualDecompositionRef>, // KA-AGG-33 (Y = X + Z)
    pub ancestry_complete: bool, // false => unproved; typing never implies independence
}

// DESIGN — ingest-closure receipts & cross-closure manifest (FMT-CORPUS-1 in fquarry-wire)
pub struct MirrorReceipt {
    pub source_id: String, pub requested_url: String, pub attempted_utc: i64,
    pub http_status: Option<u16>, pub outcome: MirrorOutcome,
}
pub enum MirrorOutcome {
    Live(AdmittedSnapshot),
    ArchivedSubstitute { original_failure: MirrorFailure, archive: AdmittedSnapshot },
    Unavailable { reason: MirrorFailure },
}
pub enum MirrorFailure { // one variant per E.1 `Unavailable` cause and GATE-DATA-02 outcome
    NotFound, Blocked, TooLarge, SoftError, Timeout, OtherStatus(u16), TermsUnverified,
}
pub struct AdmittedSnapshot {
    pub retrieved_url: String, pub retrieved_utc: i64, pub raw_bytes: u64,
    pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32], pub cas_uri: String,
    pub canary_receipt: Digest, pub schema_receipt: Digest,
}
pub struct QuarantineReport {
    pub source_id: String, pub dialect_id: String, pub rows_in: u64,
    pub rows_accepted: u64, pub rows_quarantined: u64, pub rows_excluded: u64,
    pub rows_dropped: u64,                 // MUST be 0; rows_in == accepted + quarantined + excluded
    pub structural_subtotals_tagged: u64,  // Never keyword-matched on "total" (P4 §29.4)
    pub duplicate_candidates_flagged: u64, // Preserved unadjudicated until reviewed (X2 #3)
    pub pii_tokens_detected: u64,          // >0 after strip => FQUARRY-REF-265
    pub quarantine_sha256: [u8; 32],
}
pub struct ValidationCorpusManifest {      // FMT-CORPUS-1
    pub corpus_id: String, pub tier: CorpusTier, pub synthetic: bool, // false required in real gates
    pub sources: Vec<CompiledSourceRef>, pub licence_manifest_sha256: [u8; 32],
    pub grants_digest: Digest, pub notice_bundle_sha256: [u8; 32],
    pub calibration_nodes: Vec<MeasurementNodeRef>, pub holdout_nodes: Vec<MeasurementNodeRef>,
    pub lineage_proof: Option<Digest>,     // required for promoted disjointness (INV-DATA-5)
    pub compiled_geo_digests: Vec<[u8; 32]>, // scoped FMT-GEO-1 producer artifacts (§10.4)
    pub manifest_sha256: [u8; 32],
}
pub struct RiderDisposition {              // FMT-RIDER-1 (GATE-LIC-01)
    pub workflow: WorkflowRef, pub resolved_dependency_manifest: Digest,
    pub actors: Vec<PrincipalId>, pub beneficiaries: Vec<PrincipalId>,
    pub access_plan: Digest, pub artifact_allowlist: Digest,
    pub validity: HalfOpenInterval, pub revocation_epoch: EpochRef,
    pub licensor_permission: Option<PermissionReceiptRef>,
    pub review_signature: SignatureReceiptRef,
}
```

**Persisted formats and canonical registry paths (DESIGN; `ADJ-E1-37`):** `FMT-DATASRC-1` (`DataSourceRecord` +
`MirrorReceipt` in `registries/sources.toml` and `registries/m0_week1_mirror.toml`), `FMT-CORPUS-1`
(`ValidationCorpusManifest` crossing `ingest/` → `main` via `fquarry-wire`), `FMT-NOTICE-1` (deterministic
per-export `NOTICE.txt` + JSON record-level attribution map), `FMT-DIALECT-1` (`registries/dialects.toml`
column/unit/basis/CRS/PII/subtotal contract), and `FMT-RIDER-1` (`registries/rider_dispositions.toml` workflow
clearance inventory). Every operative registry is addressed by its canonical repository-relative path under
`registries/` and indexed in Appendix H.1; plan assembly fails on any unregistered `registries/*.toml` path or
bare registry basename (`ADJ-E1-37`).

At the FMT-CORPUS-1 boundary, verify the grants digest against the transitive source-grant roster for the
requested operation, and verify the canonical `ConfidentialityPredicateSet` conjunction across all joined inputs
(`ADJ-E1-17`). Verify the lineage proof against both node sets, their field/vintage/support, declared evaluation
purpose, typed `LineageRole` edges and closure of measurement groups and ancestors (`ADJ-E1-21`). A missing or
unresolved proof keeps the affected split exploratory. For each entry in `compiled_geo_digests`, verify the §10.4
producer manifest, scoped lane-certificate witnesses, exact operands and independent readback digest
(`FQUARRY-REF-207` on broken witness/scope; `FQUARRY-REF-206` on unproved operands).
Keep `source_ton_unverified` as a native basis. Numeric conversion requires a verified source unit.

### 38.5 Invariants and guards

- **INV-DATA-1 (Monotone rights & confidentiality predicate conjunction).** Every derived dataset, compiled corpus,
  and export inherits the `LicenceSet` union (tiers, notices, and source grants) and the set union of all input
  `ConfidentialityPredicateSet` predicates (per-column/record plus artifact summary, commutative in join order;
  `ADJ-E1-17`); every read and onward use must satisfy every applicable grant and predicate concurrently (satisfying
  one predicate never discharges another), `T4Banned` is absorbing, and `T2` exports require a matching
  `FMT-NOTICE-1` digest (`G-DATA-LIC`, `G-DATA-CONF`).
- **INV-DATA-2 (Joint-release differencing, PII silence & clean-room isolation).** Every applicable predicate in
  `ConfidentialityPredicateSet` holds across single exports, joint/nested releases, complementary totals, and
  sequential snapshots (`ADJ-X2-5`, `ADJ-E1-17`, `P04-C08`); residual PII scans confirm zero surviving contact or
  owner tokens, and any admitted `DealCleanRoom` (`§26.4`, disabled until `OPEN-CAP-4`) stays isolated from
  operational pricing, training and public exports (`FQUARRY-REF-462`); a `TwinCalibration` derivative never
  reaches another tenant, a public recipient or a public generator (`FQUARRY-REF-460`). A cancelled, withdrawn or
  expired input keeps its predicates on every derivative until an authorized retirement records a P2 §13.4
  `RetentionTombstone`; retirement removes payload, never a predicate (`G-DATA-CONF`, `ADJ-E1-22/24`).
- **INV-DATA-3 (Non-agent mirror custody & zero stand-ins).** Only `fquarry-mirror` writes to `mirror/` and
  first-publication resolver snapshots; every read checks `content_sha256` and `terms_sha256` with zero silent
  fallback (`INV-P4`, `E142`, `G-DATA-MIRROR`).
- **INV-DATA-4 (Row-conserving dialect quarantine).** Every inbound file parses under a registered `FMT-DIALECT-1`
  row with `rows_dropped == 0`, exact row conservation, `Untrusted<Text>` free-text isolation, structural subtotal
  tagging, and preserved unadjudicated duplicate candidates (`G-DATA-QUAR`).
- **INV-DATA-5 (Typed non-circular validation lineage).** A promoted split declares its evaluation purpose and score
  support and proves complete `LineageRole`-typed ancestor and measurement-group closure for each scored field,
  vintage and support (§29, INV-P10, ADJ-E1-21). Any `ExactArithmeticDependency` or `EstimatorInput` edge into the
  claimed target disqualifies an independent physical-validation test (`FQUARRY-REF-270`); `SharedMeasurementError`
  and `SharedSamplingUnit` require blocked/grouped inference; a separately witnessed residual (`Y = X + Z` scored on
  `Y − X = Z` vs `Z_hat`, `KA-AGG-33`) may carry its own narrower validation contract. An unknown group, unknown
  ancestor, unresolved reference or dependency cycle cannot prove disjointness — keep that target exploratory and
  return the unresolved node or overlapping path through `G-DATA-CIRC`.
- **INV-DATA-6 (Honest absences & synthetic partition).** Suppressed (`W`/`x`/`D`) or uncollected cells remain
  typed `Absence` / `Redacted` / `NotObservable`, never 0; `synthetic: true`, `RealEntityAnalog`, and oracle
  `Transferred` artifacts never satisfy a real-data gate (`G-DATA-SYNTH`).
- **INV-LIC-1 (Rider text & workflow fidelity).** `GATE-LIC-01` verifies the resolved per-target closure, lifted
  files and invoked subprocess pins against their actual `LICENSE` bytes (§§35–36). Verify the disposition
  signature against the trusted review identity and match the actual workflow, actors, beneficiaries, exposure,
  access path and current validity before use. A Restricted-Party workflow in scope requires the licensor's
  express prior written permission. Unknown or changed scope refuses under FQUARRY-REF-269 (ADJ-P-9).

| Guard | Condition blocked | Action & refusal |
|---|---|---|
| `G-DATA-LIC` | `T4Banned`, raw `T3`, missing `FMT-NOTICE-1`/`terms_sha256` or uncovered grant | `FQUARRY-REF-251`/`253`/`264` (7) |
| `G-DATA-CONF` | `< 3`-operation CA disclosure, complementary-total differencing recovery, TOARC `< 3`/`< 2` breach, residual PII, non-public competitor provenance, or a `TwinCalibration` or `DealCleanRoom` compartment escape | Refuse `FQUARRY-REF-252`, `265`, `701` (§21), `460` (§24.6), `462` (§26.6) (exit 7) |
| `G-DATA-MIRROR` | Missing/tampered CAS blob, HTTP 200 soft-error canary fail, shared SEC `> 10 req/s` overrun, or agent write to `mirror/` | Refuse `FQUARRY-REF-255` (exit 5), `267` (exit 8), `301` (§33) |
| `G-DATA-QUAR` | Unregistered dialect, `rows_dropped > 0`, row-conservation error, or keyword-based `"total"` filter | Refuse `FQUARRY-REF-260` (exit 3), `261` (exit 8) |
| `G-DATA-CIRC` | Shared evidence or an unproved validation split | `FQUARRY-REF-270` (3), §29.6 |
| `G-DATA-SYNTH` | `synthetic: true`, `RealEntityAnalog`, or oracle `Transferred` artifact in a real gate, or suppressed cell coerced to 0 | Refuse `FQUARRY-REF-254` (exit 3), `259` (exit 8) |
| `G-LIC-RIDER` | Restricted-Party-hosted evaluation or unapproved distribution while `OPEN-LIC-1` unresolved, or `LICENSE` digest mismatch | Refuse `FQUARRY-REF-269` (exit 7; `P5.md` §34.6) |

### 38.6 Refusals

Data-lane block `250–299` (`PLAN_SPINE` §S10, `ADJ-P-11`); `FQUARRY-REF-701` (§21), `FQUARRY-REF-460` (§24.6) and
`FQUARRY-REF-462` (§26.6) are owned elsewhere and enforced jointly by `G-DATA-CONF`; a compartment escape returns its
owner's code, never `252`. Every `fix_cmd` is executable by the caller's role; admin steps emit `requires_input`
naming `fquarry-mirror` or the licensor. Bind recovery arguments to the authorized request. If context or access is
missing, show scoped verb help or an evidence requirement.

| Code | Exit | Trigger |
|---|---:|---|
| `FQUARRY-REF-251` | 7 | Banned source enters ingest or derived export. |
| `FQUARRY-REF-252` | 7 | Confidentiality floor or joint-release differencing fails. |
| `FQUARRY-REF-253` | 7 | T2 export lacks matching notice, attribution or terms digest. |
| `FQUARRY-REF-254` | 3 | Suppressed or uncollected cell treated as zero. |
| `FQUARRY-REF-255` | 5 | Endpoint, SEC budget or body canary unavailable. |
| `FQUARRY-REF-259` | 8 | Synthetic, analog or oracle substitute offered to a real-data gate. |
| `FQUARRY-REF-260` | 3 | Inbound file has no registered dialect. |
| `FQUARRY-REF-261` | 8 | Quarantine loses rows or has unresolved subtotal or duplicate handling. |
| `FQUARRY-REF-264` | 7 | Raw or expressive T3 export. |
| `FQUARRY-REF-265` | 7 | Personal information survived quarantine. |
| `FQUARRY-REF-267` | 8 | CAS artifact missing or content hash mismatches (registered source, corpus or data-lane artifact; a ledger, journal or exchange object takes `232`, §13.6). |
| `FQUARRY-REF-269` | 7 | Workflow lacks rider approval under OPEN-LIC-1. |
| `FQUARRY-REF-270` | 3 | Overlapping or unproved validation ancestry. |
| `FQUARRY-REF-701` | 7 | Upstream or derived competitor-private signal. |
| `FQUARRY-REF-460` | 7 | `TwinCalibration` derivative bound for another tenant, a public recipient or generator (§24.6). |
| `FQUARRY-REF-462` | 7 | `DealCleanRoom` disabled or expired, or recipient outside clean-room scope (§26.6). |

Scoped recovery commands

- FQUARRY-REF-251
  `fquarry data license-check --source <id> --show-clean-alternative`
- FQUARRY-REF-252
  `fquarry data license-check --corpus <id> --check-joint-diff`
- FQUARRY-REF-253
  `fquarry data notice --corpus <id> --write-notices`
- FQUARRY-REF-254
  `fquarry corpus audit --manifest <path> --check-absences`
- FQUARRY-REF-255
  `fquarry data catalog --source <id> --show-status` (`requires_input`: `fquarry-mirror`)
- FQUARRY-REF-259
  `fquarry corpus build --tier mvc-0 --real-only --out <manifest>`
- FQUARRY-REF-260
  `fquarry data dialect list --source <id>`
- FQUARRY-REF-261
  `fquarry data quarantine --file <p> --dialect <id> --source <id> --emit-report`
- FQUARRY-REF-264
  `fquarry data export --corpus <id> --mode derived-claims-only`
- FQUARRY-REF-265
  `fquarry data quarantine --file <p> --dialect <id> --source <id> --check-pii`
- FQUARRY-REF-267
  `fquarry data verify --corpus <id>` (`requires_input`: `fquarry-mirror fetch`)
- FQUARRY-REF-269
  `fquarry policy rider-status --show-open OPEN-LIC-1`
- FQUARRY-REF-270
  `fquarry corpus audit --manifest <path> --require-noncircular`
- FQUARRY-REF-701
  `fquarry market fence-audit --lineage ID --show-provenance` from M1; at M0
  `fquarry robot-docs refusal FQUARRY-REF-701` (§21.6)
- FQUARRY-REF-460
  `fquarry robot-docs refusal FQUARRY-REF-460`
- FQUARRY-REF-462
  `fquarry robot-docs refusal FQUARRY-REF-462`

### 38.7 Agent surface and verbs

Data-lane replies use `FMT-ENV-1` (§12), encode exact integer quantity, money and rational-ratio components via
the §§9.4 and 12.4 decimal-string codec, and populate six provenance fields (`synthetic`, `mvc_tier`,
`licence_ceiling`, `confidentiality_join`, `notice_digest`, `coverage_gaps`). Raw network fetch stays strictly
outside the agent CLI in `fquarry-mirror` (`ADJ-X2-4`).

All routes below start at M0 within their registered scope. For read-only inspection in authorized worlds:

```text
fquarry data catalog [--source <id>] [--region <r>] [--tier <tier>] [--status <status>]
fquarry data catalog --source <id> --show-status
fquarry data catalog --proxy-for <paid>
fquarry data verify --corpus <id> [--perturb-check]
fquarry data license-check --source <id> [--show-clean-alternative]
fquarry data license-check --corpus <id> [--export-path <p>] [--check-joint-diff] [--show-clean-alternative]
fquarry data dialect list --source <id>
fquarry corpus audit --manifest <p> [--require-noncircular] [--check-absences]
fquarry policy rider-status [--show-open OPEN-LIC-1] [--workflow <id>]
```

Catalog results expose endpoint, tier, lineage and proxy limits. Verify checks content and terms hashes.
The perturbation option tests one-byte tamper and missing blobs (`267`). License checking reports applicable
rights and guard outcomes. The joint-differencing flag requests details and leaves all required checks active.
Corpus audit verifies split ancestry (`270`), absences (`254`), synthetic partition (`259`) and FMT-NOTICE-1.
Rider status reports pinned licence digests and signed workflow dispositions.

Scoped staging and the non-agent capture route:

```text
fquarry data notice --corpus <id> --write-notices
fquarry data quarantine --file <p> --dialect <id> --source <id> [--emit-report] [--check-pii]
fquarry corpus build --tier mvc-0|mvc-1|mvc-2 [--real-only] --out <manifest>
fquarry data export --corpus <id> --mode derived-claims-only
fquarry-mirror fetch --manifest <toml> --source <id> --snapshot-lane <RL>
```

Quarantine and corpus preparation run in authorized Sim/Replay scope. Quarantine returns a conservation report
with untrusted text and reviewed PII stripping. The corpus command stages FMT-CORPUS-1 for mirror admission
under the requested tier and grant. Notice generation stages NOTICE.txt and the attribution map for T2 inputs.
The Reality/Replay export route stages a review under §33. Only the mirror principal fetches, runs body canaries,
writes CAS and capture receipts, and updates endpoint status. Keep the shared SEC budget and exclude
`fquarry-mirror fetch` from MCP.

`data export --corpus <id> --mode derived-claims-only` stages a scoped projection and returns its review receipt.
Before external release, verify the named human review against the digest, purpose, recipient, terms and joint
release history (§33, ADJ-P-8). Atomically journal release admission against the disclosure-history head. A stale
head requires a fresh joint-release check before bytes become visible.

**World boundaries and confidentiality compartments (`ADJ-E1-22`, `ADJ-E1-24`, Clause 9):** World kind (`Sim`,
`Replay`, `Shadow`, `Reality`) and confidentiality compartment (`TenantOperatorOnly`, `TwinCalibration`,
`DealCleanRoom`) are **separate axes**: `Sim` means counterfactual and model-conditional, not automatically public.
In `Sim` and `Replay`, agents may inspect catalogs, verify hashes, run quarantine parses into `staging/`, and
compile public corpora for analog or replay runs; public analog generators remain strictly public-only. Under an
admitted tenant-local **`TwinCalibration`** purpose (`§24.5`, `FP-1`, `GATE-FIELD-01` M2 synthetic / M3 real tenant
capability, `ADJ-E1-22`), a restricted simulator compartment may calibrate on that tenant's authorized `MVC-2`
evidence (binding tenant, source grant, permitted model family, calibration vs evaluation role, output recipients
and expiry); fitted parameters, embeddings, simulation seeds and results remain restricted derivatives under
`TenantOperatorOnly` with zero public release or cross-tenant reuse by default, and any purpose change requires
versioned independent review. In `Shadow`, tenant private metrology (`MVC-2`) stays isolated under
`TenantOperatorOnly` with zero cross-tenant pooling or external export. An admitted M&A **`DealCleanRoom`**
(`§26.4`, disabled by default pending counsel disposition `OPEN-CAP-4` at M4, `ADJ-E1-24`) confines target
diligence data to independent identity, process and storage with reviewed aggregated underwriting outputs only and
zero access by commercial pricing, model training or public exports. In `Reality`, agents see admitted public
corpora and scoped forecast registrations (`§11`), and may never invoke `fquarry-mirror`, modify `mirror/`, bypass
`T4Banned`/`FQUARRY-REF-269`, or elevate `synthetic: true` artifacts into real gates.

### 38.8 Priority mirrors, validation corpora (MVC-0/1/2) and paywall proxy ceilings

**M0 Week-1 Thin Priority Mirror Set (`registries/m0_week1_mirror.toml`, DESIGN; statuses verified 2026-11-28,
ADJ-X2-4):** Only verified priority feeds enter Week-1 capture; broken legacy routes carry explicit `Unavailable`
or `ArchivedSubstitute` records rather than silent skips.

| `source_id` | Endpoint family (exact URLs in App. E) | Status (2026-11-28) | Tier | Canary & guard rule |
|---|---|---|---|---|
| `msha.core` | MSHA `Mines`, `ControllerOperatorHistory`, `MinesProdQuarterly/Yearly` | `Live` | `T1` | Header `MINE_ID` present; latin-1 pipe; coal prod ignored (E716–E726) |
| `usgs.mis_ts` | USGS Q2 2026 MIS XLSX/PDF + `Aggregates Time Series 1971–2023` + MCS 2026 | `Live` | `T1` | `T2` 43 numeric states; `EstimatorInput` lineage edge to `msha.hours` on annual/base (E733–E740, P02-C01, ADJ-E1-21) |
| `pa.dep_im` | PA DEP `2025IndustrialMineralsMines_ListedbyCounty.xlsx` + `2012–2024` + summary | `Live` | `T3` | Structural subtotal tag (not `"total"` match); preserve 2k-t Potter delta & dup candidates (E905–E907, `P4.md` §29.4) |
| `va.dmm_prod` | VA DMM `Production.xls` (`1986–2025`, saved 2026-04-08) + `ActivePermits.xls` | `Live` | `T3` | BIFF8 OLE2 parse; preserve native source tons (`OPEN-TWIN-3`, E911–E914) |
| `ok.dom_prod` | OK DOM 2025 summary/tables, 2024 operator, 2021 revised & 2020 company PDFs | `Live` | `T3` | Keep county margins separate from permit rows (E920–E921, P02-C02) |
| `txdot.rsqc` | TxDOT `concrete-` & `bituminous-rated-source-quality-catalog.pdf` (2026-06-30) | `Live` (`brsqc.pdf` `Unavailable` 404) | `T3` | Mandatory `agency_catalog_program` axis (ADJ-X1-2); CoTE numeric refused (`204`); `FactsOnly` (E390, E700, E869–E870) |
| `dot.lettings` | WSDOT `ASA` + `UBA`, ODOT-OR bid ZIPs (`2021–2026`), TxDOT 42-day bid dashboards | `Live` | `T3` | `Contract` installed-bid measurand only; separate letting/award/pub clocks (`ADJ-P-6`, E872–E873, E889–E895) |
| `bls.eia_macro` | BLS `WPU1321`, `PCU212312`, `PCU212321`, `QCEW`, `OEWS`; EIA PADD diesel & EPM 5.6.A | `Live` (`212313`/`212319` `Unavailable`) | `T1` | Reject discontinued PPI IDs; diesel freshness `< 14 d` (E822–E827) |
| `sec.edgar_agg` | EDGAR bulk `companyfacts.zip`/`submissions.zip` + targeted 10-K/Q/Ex.95 + §229.1303 summary reserve tables (`VMC,MLM,CRH,KNF,EXP,AMRZ`) + Item 1304 / Ex.96 where filed (Titan America Pennsuco, Roanoke; E832) | `Live` | `T3` | Shared `≤ 10 req/s` token bucket + declared `User-Agent`; freeze metric basis and disclosure support (division/state-group summary vs property; `IssuerPropertyDisclosure`, `17 CFR §§229.1303–1304`, `ADJ-E1-23`, `E018`, E665–E666, E772–E782, E830–E832, `P04-C06/C09`); a missing Ex.96 under a "not individually material" statement is a typed absence, never `Unavailable` |
| `doj_ftc.cis` | 14 DOJ/FTC/NAAG cases (ten document URLs in App. E; the four FTC matters from the FTC index) | `Live` (DOJ index 403) | `T1` / `T3` | Market fixtures (`E783–E794`) |
| `net.ntad_usace` | NTAD rail (`302,774` links) & STAA road (`478,999`), USACE `Docks`, `FAF5.7.1` + `FAF6`, `TCEQ APO`, `NC DEMLR` | `Live` (`HIFLD`/`FHWA` `Unavailable`) | `T1`/`T3` | Zero ODbL; body canary defeats JSON `404` & HTML `SERVER ERROR`; dual FAF vintage (E769, E795–E807, E874, E916, E937) |
| `epa.ejscreen_pedp` | PEDP 2024 EJScreen | `ArchivedSubstitute` | `T3` | Pin archive bytes (E767). |
| At-risk state and Canadian feeds | See E.3–E.4 | Per endpoint | Per endpoint | Use the exact E.3–E.4 terms. |

The `doj_ftc.cis` priority group resolves through the merger-case display group in §E.2. Derive the tier
for each pinned document from its own terms and authorship.

**Group-to-endpoint resolution (DESIGN; E.1 rule (1)).** Each display group above captures the App. E endpoints
below. A member with no exact App. E URL is resolved from its named index page when the roster freezes, and the
frozen roster records the resolved URL or an `Unavailable` record. A member with no named index page stays
`Unavailable`, and no URL is built from another file's name. *Why:* the capture roster binds endpoint ids,
and a display group name alone cannot be fetched or audited.

| Display group | App. E endpoint ids | Members resolved at roster freeze |
|---|---|---|
| `msha.core` | `msha.index`, `msha.mines`, `msha.ctrl_hist`, `msha.hours` | `MinesProdQuarterly`, from `msha.index` (`MinesProdYearly.zip` is `msha.hours`) |
| `usgs.mis_ts` | `usgs.mis_conagg`, `usgs.agg_ts`, `usgs.mcs_stone`, `usgs.mcs_sg` | Q2 2026 MIS XLSX, from the USGS hub |
| `pa.dep_im` | `pa.dep_im` | the `2012–2024` workbooks: `Unavailable` until a URL read from a PA DEP page has its own receipt |
| `va.dmm_prod` | `va.dmm` | none |
| `ok.dom_prod` | `ok.dom` | the 2024 operator and 2021 revised PDFs, from the OK DOM index |
| `txdot.rsqc` | `txdot.crsqc`, `txdot.brsqc` | none; legacy `brsqc.pdf` stays `Unavailable` |
| `dot.lettings` | `wa.wsdot`, `or.odot_dogami`, `txdot.bids` | none |
| `bls.eia_macro` | `bls.ppi`, `bls.qcew`, `bls.oews`, `eia.diesel`, `eia.power` | none |
| `sec.edgar_agg` | `sec.edgar` | `companyfacts.zip` and `submissions.zip`, from EDGAR |
| `doj_ftc.cis` | `doj_ftc.cases` | the four FTC case records without an App. E URL (C-4131, C-4014, C-4519, Docket 9402), from the FTC `cases-proceedings` index |
| `net.ntad_usace` | `dot.ntad`, `usace.water`, `dot.faf5_6`, `tceq.apo`, `nc.deq_dot` | the STAA road layer, from `dot.ntad` |
| `epa.ejscreen_pedp` | `epa.ejscreen_pedp` | none |

**Minimum Validation Corpora (`MVC-0`, `MVC-1`, `MVC-2`, DESIGN; aligned with `P4.md` `ADR-TWIN-05`):**

| Corpus (Milestone) | Pinned Sources (0 `T4Banned`) | Calibration vs Held-Out Validation Split | Epistemic Ceiling |
|---|---|---|---|
| **`MVC-0`** (M0 corpus stage) | Week-1 priority mirror (`msha.core`, `usgs.mis_ts`, `pa.dep_im`, `va.dmm_prod`, `ok.dom_prod`, `txdot.rsqc`, `dot.lettings`, `bls.eia_macro`, `sec.edgar_agg`, `doj_ftc.cis`, with `TCEQ APO` and `NC DEMLR` from `net.ntad_usace`) plus `sc.scdot_qpl2`, `ia.dot_t203` and `atri.costs` (`T3`, facts only), which are not Week-1 captures, `KA-AGG-01..15`, with an optional bounded geo artifact at the separate GATE-GEO-04 stage. | Separate static fixture certification (`KA-AGG-01..15`), retrospective structural check (VA development / protected PA & OK transfer blocks, with 2025 already-inspected files held as retrospective pilot per `P4.md` §29.3), and prospective day-1 monitor tape (`RL-AGG-01..05`). Zero USGS↔MSHA overlap (`FQUARRY-REF-270`). | `L3 max` (`ModelConditional` in Sim; `RealLane` monitors on prospective tape; zero operating-skill claim). |
| **`MVC-1`** (M2–M3) | Adds `NTAD`, `USACE` (`Docks`/`Locks`/`WCSC`), `FAF5.7.1` + `FAF6`, `2022 CFS PUMS`, `STB` (`PUWS`/`URCS`/`R-1`), `EPA` (`FRS`/`ECHO`/`NEI 2023`), `Census` (`BPS`/`PEP`/`CBP`/`EC22`/`AIES`/`VIUS`), `3DEP` 1 m lidar epochs, `Annual NLCD` 1.2, `SGMC`, `SSURGO`, `NOAA` (`GHCN`/`Storms`), `FEMA NFHL`, `BLM` (`MLRS`/`PLS`), `CA` (`DMR`/`APP`/`MS 52` T3/`MLC`/`CEQAnet`), `ON` (`ARA`/`TOARC` T3), `BC` (`NoW`), `QC` (`SIGÉOM`), `NPRI` (`≥ 500 kt` lower bound), `LCA` Great Lakes. | Calibrates DFW pilot (`§30`) and national publisher reconciliation (`GATE-TWIN-03`); holds out spatial tiles/later `3DEP`/`NLCD` epochs for footprint/activity (never point tonnage without mass evidence, `P02-C05`), historical `DOJ`/`FTC` markets (`B10`), and blind Denison discovery (`ADJ-X6-6`). | `L3 max` (`HindcastOnly` on backtests; `Pending` on cross-state transfer until `GATE-TWIN-04` blocks exist). |
| **`MVC-2`** (M2–M4, contingent) | Optional cooperating operator read-only metrology (`Command Alkon`/scale tickets + belt scales first per `ADJ-X8-5`, `Propeller` surveys, lab LIMS, own-firm quote logs) under `TenantOperatorOnly` (plus admitted tenant-local `TwinCalibration`, §24.5, `FP-1`, `ADJ-E1-22`); zero cross-tenant pooling or public leakage. | Paired physical mass/moisture/survey reconciliation, plant PSD calibration, and evaluations tagged by explicit `EvaluationDesign` (`SimulatorPairedContrast`, `ObservationalConcordance`, `OperatorRandomizedTrial`, `QualifiedQuasiExperiment`; §24.8, `FP-2`, `GATE-STUDY-01`, `ADJ-E1-31`); narrow real-world estimands require `EstimandAdmission` + `CausalStudySpec` (`13` / `49` shipping days at ICC 0.05/0.20, two-sided `α_1 = 0.025`, remain planning sensitivities until a study design is qualified). | Observational exports earn scoped concordance only; `L4 Validated` operational causal claims require an authorized operator-run study with recorded assignment and adherence (`CausalEvidenceCard`, `NONGOAL-1` holds); program succeeds honestly at `L3` if `OPEN-DATA-6` declines. |

**Paywalled-Only Series, Free Public Proxies and Source-Specific Epistemic Ceilings (DESIGN; `X2 #85`, `X2 #113`):**

| Paywalled / Restricted Series (`T4Banned`) | Free Public Proxy (`MVC-0`/`MVC-1`) | Source-Specific Open-Data Ceiling (No Blanket `±30%`) |
|---|---|---|
| **Dodge / ConstructConnect** (private starts, bid pipelines) | `Census BPS` county permits (E821), `VIP` spend (E820), `USAspending` (E828), state DOT letting pipelines (`TxDOT` 42-day, `WSDOT UBA`, `ODOT-OR`, E872, E891, E895) | Tracks public DOT project timing and residential permits; private nonresidential starts and timing remain unvalidated (`ModelledUncalibrated` / `Indeterminate` on project-level volume). |
| **Command Alkon / Libra / Tread / HaulHub** (tickets, queues) | Synthetic `Analog-Limestone-01` load/queue model (`ATRI` E675–E679, `VIUS` E810) until `MVC-2` metrology export (`ADJ-X8-5`) | `ModelConditional` (`L3 max`) in Sim; zero free U.S./Canadian public ticket or queue streams. |
| **Propeller / DroneDeploy / Stockpile Reports** (SKU volumes) | Multi-epoch `3DEP` 1 m lidar (E748), `Annual NLCD` 1.2 (E754), `NAIP`/`Sentinel-2` | Dated footprint and macro pit-change detection (`Derived`); SKU-level monthly stockpile tonnage remains `ModelConditional` without density/mass reconciliation (`P02-C05`). |
| **Fastmarkets / S&P / Private Price Decks** (local FOB quotes) | `USGS` state unit values (E966–E968), `2022 EC` product unit values (E816), `BLS WPU1321`/`212312`/`212321` (E822), `SEC` issuer ASPs (E018, E781), DOT installed bids (`RL-AGG-04`) | State/index trends calibrated at publisher support; private site FOB prices remain `Indeterminate` (DOT Item 247 installed bids bundle freight/placement/margin and yield no general FOB bound, `X2 #56`, `ADJ-P-6`). |
| **AggFlow / Metso Bruno / JKSimMet** (plant simulators) | Published Whiten/Karra/Kuz-Ram/Swebrec models (`§16`), `TxDOT`/`WSDOT`/`SCDOT`/`Iowa` rock tests, `PA DEP` explosives per annual ton (weak analog prior only, `X2 #5`) | `ModelledUncalibrated` / `Estimated` (`L2–L3`) until paired belt-scale and sieve calibration (`MVC-2`). |
| **Confidential STB Waybill & Private Rail/Barge Tariffs** | `STB PUWS 2024` lanes (45–50% full geography, 2/3 revenue masked, E800–E801), `STB URCS 2024` (E802), `USACE WCSC`/`Locks`/`Docks` (E803, E807), `LCA` Great Lakes (E863) | `URCS` models rail variable cost (not private contract tariffs); actual barge freight rates remain `Indeterminate` (`USDA AMS` grain-barge proxy is sensitivity-only, `OPEN-DATA-4`, `X2 #113`). |
| **Regrid / CoreLogic** (national parcels) & private royalties | Free state parcel layers (`WI V12` E935, `WA 2026` E894, partial `TX StratMap` E878, `CO` E904), `BLM PLS` FY2025 (`$1.77/cy`, E770), `SEC` 10-K royalty totals | State-specific parcel coverage only (national parcels `NotObservable`); private lease/royalty schedules remain `Assumed` / `Indeterminate`. |
| **ASTM / AASHTO Standards Text** | Method IDs, public DOT test ratings (`TxDOT`, `WSDOT`, `SCDOT`, `Iowa`), and method-precision facts (`T3 FactsOnly`) | Method-keyed `Estimated` cards (`§37`, ADJ-X1-2); zero copyrighted standard text stored or redistributed. |

### 38.9 Gates, kills and bets

| Gate | Stage and owner | Failure response (§45.3) |
|---|---|---|
| GATE-DATA-01 | M0 exit, WP-08 / BD-019 | `date moves (KILL-DATA-LIC)` |
| GATE-DATA-02 | M0 exit, WP-08 / BD-018 | `date moves on failed audit; hold unavailable lanes whose attempts were verified` |
| GATE-DATA-03 | M0 exit, WP-08 / BD-019 | `date moves (KILL-DATA-EROSION)` |
| GATE-LIC-01 | M0 exit, WP-08 / BD-019 | `date moves (require a valid disposition and all mutations for permitted workflows; refuse unresolved hosting)` |
| GATE-GEO-04 (§10) | M0 artifact capability (WP-08 / BD-052); M1 readback capability (WP-15 / BD-053) | `KILL-GEO-1` (tabular fallback) |
| GATE-FCST-01 (§11) | M0 exit, WP-09 / BD-048, BD-020 | `date moves (require the original tape, passing controls and a verified disposition per due row)` |

GATE-DATA-03 compiles MVC-0 within the two-crate ingest ceiling and requires zero dropped rows, valid
FMT-NOTICE-1 and proved `LineageRole`-typed validation ancestry (`INV-DATA-5`, `KA-AGG-33`). GATE-LIC-01 requires
resolved per-target licence bytes, signed RiderDisposition and the F.1 single-field mutations on the actual
workflow (ADJ-P-9).

- **KILL-DATA-LIC.** On banned, raw T3, private competitor (outside an admitted `DealCleanRoom`), or reconstructable
  confidential material, quarantine and tombstone the source record and revoke disallowed derivatives while
  preserving audit history. Fall back to eligible NTAD, TIGER, 3DEP or admitted synthetic inputs (X2 #105).
- **KILL-DATA-EROSION (M0–M4).** If two or more MVC-0 core feeds go unavailable or freeze across two consecutive
  release cycles, lock the Week-1 CAS mirror as the retrospective baseline. Label the affected scopes
  `HindcastOnly` or `ModelledUncalibrated` and report missing vintages explicitly (X2 #105).

An independent `fquarry-verify` `GateVerdict::Pass` closes each qualifying stage. `PassSelfVerified`
records producer evidence with the stage still open. §45.3 controls exit and capability treatment (ADJ-R1-2/3).

**GATE-DATA-01 controls (M0 exit, `WP-08/BD-019`, every verification-runner build).** Record positive and negative
control counts by guard over the finite registered F.4 suite (zero `T4Banned` ingests, zero unattributed `T2`
exports, zero raw `T3` exports, zero confidentiality or differencing leaks, zero residual PII, and 100% refusal on
planted negatives). Include the `ADJ-E1-17` predicate-conjunction controls: (1) an input carrying both
`TenantOperatorOnly` and `PiiStripRequired` remains blocked from public release after PII is stripped; (2) an input
carrying both `AgencySuppression` and `CaPrc2207g` remains blocked even when `≥ 3` operations are present; (3)
joining two inputs in either order produces the identical canonical `ConfidentialityPredicateSet`; (4) narrowing
any predicate without an explicit versioned scope/authority revision refuses (`FQUARRY-REF-252`); and (5) a
`registries/sources.toml` row that supplies its own count floor or a differencing switch fails strict decoding
(`FQUARRY-REF-252`). Include
the `ADJ-E1-24` clean-room controls (`DealCleanRoom` disabled until `OPEN-CAP-4`; with an admitted target fixture,
clean-room reviewer valuation succeeds while commercial pricing, training and public exports receive denied
projections (`FQUARRY-REF-462`), withdrawn transactions revoke access, and an own invoice with a competing
counterparty passes as an
own transaction fact) and the `ADJ-E1-22` tenant-compartment controls (`TwinCalibration` succeeds inside its
granted tenant compartment while identical requests for another tenant, a public recipient or a public generator
refuse with `FQUARRY-REF-460`, the code §24's GATE-FIELD-01 asserts). Race two individually admissible drafts whose
combined release is forbidden and require at most one
admission. Require denied raw-T3 reads by the agent OS user and deny a changed recipient on an otherwise valid
`FMT-NOTICE-1` bundle.

**GATE-DATA-02 controls (M0 Week 2, WP-08/BD-018).** Freeze the concrete endpoint roster before capture.
Require attempt receipts for all roster entries. For admitted payloads verify CAS, terms, body canary and schema.
Report attempt coverage and usable-vintage coverage separately. Exercise a live feed, checked archive substitute,
no-response timeout and HTTP 200 soft failure. An unavailable attempt carries no admitted payload and contributes
no calibration row. A missing required series holds its calibration or resolver target pending. Verify the shared
SEC multi-worker budget and the no-stand-in negative (`ADJ-X2-4`, `P04-C09`).

**KA-AGG-33 (Typed measurement lineage and witnessed residual `Y = X + Z`; `ADJ-E1-21`).** Exercise seven lineage
dispositions, one or more per `LineageRole`, under `INV-DATA-5` and `GATE-DATA-03`: (1) `USGS` annual/base ↔ `MSHA`
hours (`EstimatorInput`) refuses as circular (`FQUARRY-REF-270`, exit 3); (2) independent belt-scale and truck-scale
measurements at the same quarry (`CommonPhysicalDriver`) do not automatically certify either circularity or
independence without their own evaluation contract; (3) copied production reports across two agencies
(`ExactArithmeticDependency`) refuse independent validation (`270`); (4) a metadata-only coordinate join
(`MetadataOnly`) does not disqualify an independent physical score; (5) for `Y = X + Z` where `X` is observed and `Z`
is independently measured later, `Y_hat = X + Z_hat` refuses full-process validation of `Y` (`270`), while scoring the
witnessed residual `Y − X = Z` against `Z_hat` succeeds under its narrower witnessed-residual contract. Fixture
(synthetic; state × year; thousand source tons): `X = 900`, `Z = 100`, `Y = 1,000`, `Z_hat = 80`, so `Y_hat = 980`.
The refused full-`Y` score shows 20/1,000 = 2.0 % error and the admitted residual score 20/100 = 20.0 %: scoring `Y`
would credit the model with the 900 it never predicted and understate its error tenfold. (6) `SharedSamplingUnit`:
PA's Gettysburg Quarry and Gettysburg Quarry North permit rows repeat one site's `193,414` source tons / `9,761 h`
(E907, ADR-DATA-05). A row-level split that puts one row in calibration and the other in the holdout refuses (`270`);
the same split blocked on the site's `measurement_group` passes. (7) `SharedMeasurementError`: a synthetic state
return and a tenant shipment series computed from the same scale-ticket stream share that scale's calibration error;
scoring them as independent replicates refuses (`270`), and the same comparison with both in one measurement group and
their covariance carried passes. Unproved ancestry remains unproved (`270` on any promoted split).

**Separate corpus, chronology and geography controls (§45.3).** `GATE-DATA-03` (`M0 exit`, `WP-08/BD-019`,
`date moves (KILL-DATA-EROSION)`) includes an independent positive state-return split, `KA-AGG-33`'s seven
typed-lineage controls (preserving the USGS annual-base overlap negative) and an unknown quarterly ancestry negative
for any promoted physical-output split. `GATE-FCST-01` (`M0 exit`, `WP-09/BD-048, BD-020`, owned by §11) requires the
independently witnessed original Day-1 capture, commitment-bound exact-byte import, `1/1` positive plus `7/7`
chronology/commitment negatives (§11.7's late intake, valid time proof over different inputs or another opportunity,
pre-capture omission, a slipped release published before forecast intake, wrong revision and future ancestor), and a
verified disposition per due row as part of the pass rule (`§11.7`, `§§45.1, 45.3`, `ADJ-X8-3`). An archive recovery
missing the first print is a separate registered disposition control outside the `7/7`: the opportunity stays
unresolved or retrospective and its score is withheld (ADR-DATA-07). `GATE-GEO-04` (owned by §10, split into two §45.3
capability stages: M0 artifact capability `WP-08/BD-052` and M1 routing-consumer readback capability `WP-15/BD-053`)
verifies one bounded oracle-lane `FMT-GEO-1` case with scoped producer evidence (`1/1` positive, `4/4` artifact
negatives at M0) and independent M1 consumer readback (`UnknownUnchecked` blocking firm supply and `2/2`
scoped-certificate operand mismatches with a qualified matching control at M1). Both §10 capability receipts are
separate from the M0 `GATE-DATA-03` exit (`ADJ-R1-2`).

- **Bets (HYPOTHESIS):**
  - **BET-DATA-1 (M0–M1):** Priority tabular `MVC-0` feeds (`MSHA`, `USGS`, `PA/VA/OK`, `TxDOT`/`WSDOT`/`ODOT`,
    `BLS`/`EIA`, `EDGAR`, `DOJ`/`FTC`) mirror and parse cleanly inside `≤ 2` `ingest/` crates with zero ODbL taint
    and zero native GIS sprawl. *Falsifier:* `GATE-DATA-01/02/03` fail or ingest scope breaches M0–M1 cap.
  - **BET-DATA-2 (M2–M3):** Separately collected state returns (`VA DMM`, `PA DEP`, `OK DOM`, plus `OR DOGAMI` if
    recovered under `OPEN-DATA-5`) and multi-epoch `3DEP`/`NLCD` sustain non-circular twin structural checks even
    if federal series erode or revise. *Falsifier:* `KILL-DATA-EROSION` or `OPEN-TWIN-3` reveals incompatible units
    and frames across all three benchmark states.

### 38.10 OPEN items

(Twin transfer, PA/VA/OK unit basis, USGS panel ancestry, and DOT lane power are owned in `OPEN-TWIN-3..5` [§29]
and `OPEN-FCST-1..2` [§11]; reused here without duplication.)

| ID | Question | Owner | Deadline | Deciding evidence | Fail-closed default |
|---|---|---|---|---|---|
| `OPEN-LIC-1` | Does the Franken-suite OpenAI/Anthropic Rider (`E591`, `LICENSE:12–44`) permit evaluating Restricted-Party-hosted models (OpenAI, Anthropic) in the gym or external harness access? (`ADJ-P-9`, `P5.md` §34.6) | Licensor / Owner | M0 (Month 3) | Express prior written permission naming actors, workflows, and artifacts (`FMT-RIDER-1`), or rider amendment. | Such evaluation runs are **not admitted** (`FQUARRY-REF-269`, exit 7); only owner-run local deterministic/scripted benchmarks execute. |
| `OPEN-DATA-1` | Is an optional, separately licensed `ODbL 1.0` overlay sidecar permitted for OSM quarry polygons/gates, or does the project remain 100% ODbL-free? (`P04-C05`, `X2 #113`) | Owner / Counsel | M1 (Month 6) | Written ODbL §§4.3–4.6 classification covering Produced Work vs Derivative Database boundaries for exact output artifacts. | 100% ODbL-free (`T4Banned` in core and all derived exports; use `NTAD`/`TIGER`/`3DEP`/`NLCD` + `T2` Overture Places). |
| `OPEN-DATA-2` | Will TOARC clarify reuse terms for its `"For internal use only"` 2024 PDF (E849) and BC clarify `"Access Only"` Aggregate Potential Maps (E858)? (`P04-C07`) | Data Lead | M1 (Month 6) | Written publisher licence statement hashed into `terms_sha256`. | Hold both at `T3` citation-only; exclude raw PDFs and reconstructed municipal tables from default training packs and exports (`264`). |
| `OPEN-DATA-3` | Organizational Census API key vs bulk-only files (E814), CBP 2024 / DAO 216-26 release (E815), `FAF5`↔`FAF6` zone crosswalk (E796), and 2026 SNBI JSON schema (E808). | Data Lead | M1 (Month 6) | Archived bulk download receipts, official FAF6 crosswalk, and first 2026 SNBI JSON pull. | Use bulk `www2.census.gov` files (CBP 2023 pinned), dual-vintage `FAF5.7.1`/`FAF6`, and legacy NBI crosswalk with hybrid flag. |
| `OPEN-DATA-4` | Free public barge freight-rate series for aggregates and full CY2024/CY2025 USACE WCSC O-D publication (E804, `X2 #113`). | Data Lead | M2 (Month 12) | Official USACE WCSC release receipt or verified public tariff source. | Actual barge rates remain `Indeterminate`; `USDA AMS` grain-barge proxy `[U]` allowed as labelled sensitivity only. |
| `OPEN-DATA-5` | Recovery of 403/404/unrendered state sources: FDOT MAC (`403`, E931), OR DOGAMI permit production (E896), PA active surface GIS (E908), WisDOT `225-aggrpt.pdf` (`> 10 MB`, E938), GDOT/VDOT/MnDOT/NYSDOT/IL/LA/MD/MI/NJ/TN lists (E936, E942). | Data Lead | M2 (Month 12) | Verified public portal URLs, browser-free retrieval receipts, and `terms_sha256`. | Keep each marked `Unavailable` or `[U]` in `registries/sources.toml`; omit from certified reachability without fabricated coverage (`ANTI-4`, `NONGOAL-7`). |
| `OPEN-DATA-6` | Whether a cooperating aggregates operator signs a read-only `MVC-2` Shadow agreement (scale tickets + belt scales first, `ADJ-X8-5`, `BET-7`) and optional tenant-local `TwinCalibration` / `CausalStudySpec` scope (`ADJ-E1-22`, `ADJ-E1-31`). | Owner | M2–M3 (Month 18) | Signed read-only tenant data agreement + `TenantOperatorOnly` isolation check (and separate study/calibration grant if elected). | Trigger `KILL-FIELD-1` at M3; keep all operational claims capped honestly at `L3` (`ModelConditional`). |

(`OPEN-CAP-4` in §26.9 owns the M4 counsel disposition required before any `DealCleanRoom` compartment activates;
default disabled, `ADJ-E1-24`.)

### 38.11 What it does not claim

- **No legal, licensing, or antitrust advice (`NONGOAL-2`).** `LicenceTier`, `ConfidentialityPredicateSet`,
  `FMT-RIDER-1`, and Appendix F enforce conservative engineering guardrails; external distribution, `OPEN-LIC-1`,
  `OPEN-CAP-4` (transaction clean room), ODbL product classification (`OPEN-DATA-1`), and real commercial pricing
  require owner and legal counsel clearance.
- **No paid-data parity or complete national coverage (`NONGOAL-7`).** Free proxies do not replicate Dodge,
  Command Alkon, Propeller, Fastmarkets, AggFlow, Regrid, or confidential STB waybills; unverified states remain
  explicitly `Unavailable` or `[U]`.
- **No point-estimate site tonnage or private FOB prices (`ANTI-2`).** Public labor hours yield ~7× site dispersion
  (ADJ-X2-2), and DOT installed bids (`RL-AGG-04`) never calibrate private quarry FOB prices (`ADJ-P-6`).
- **No general quarry operating-skill claims from public lanes or observational exports (`ADJ-P-6`, `ADJ-E1-31`).**
  Day-1 public tapes monitor macro, issuer, labor, and public-contract series, and read-only Shadow exports support
  observational concordance only; narrow operational causal claims require an admitted `EstimandAdmission` and
  authorized operator-run study under `EvaluationDesign` (`GATE-STUDY-01`, `CausalEvidenceCard`, §24.8).

---

## Appendix E — Public-data catalog (U.S. federal, state and Canadian sources)

### E.1 Catalog conventions, status codes and binding tier rules

Every source row below records its canonical **URL** (verbatim from `MOR_CASE.md` Parts G–H, Verification
Ledger, `R6a`/`R6b`, `P02`, or `P04`; accessed 2026-11-28 unless noted; zero invented URLs), **Publisher**,
**Grain**, **Cadence / status**, **Licence tier** (`T1`–`T4`, §38.3–38.4), and verifying **MOR_CASE `E###`**
(with Verification Ledger `VERIFIED` / `CORRECTED` / `PARTIAL` / `UNVERIFIABLE` outcomes applied directly).

**Status codes:** `Live` (HTTP 200 and content verified 2026-11-28), `ArchivedSubstitute` (official endpoint gone,
archived mirror verified), `Partial` (endpoint live or web-readable with caveat/403/unverified metadata), `Maint`
(scheduled maintenance window 2026-11-28), `Unavailable` (404, 403 block, >10 MB fetch fail, or HTTP 200 soft
error), `[U]` (external-unverified secondary/search locator), `Banned` (`T4Banned`).

**Abbreviated URLs (DESIGN).** A parenthesised `.../x` in a URL cell names a sibling endpoint. It stands for the full
URL in the same cell with as many trailing path segments replaced as `x` has. The frozen roster records each expanded
URL with its own receipt, or `Unavailable` when the expansion does not resolve. *Why:* a fetcher needs a full URL, and
a fixed expansion rule keeps the catalog from inventing one.

**Binding tier rules on `registries/sources.toml` (`FMT-DATASRC-1`):** (1) One `source_id`, one `LicenceTier`.
Multi-endpoint catalog and priority rows are display groups. Before scheduling, resolve each to endpoint IDs with
one publisher, terms receipt, parser and cadence each. Persist the resolved roster in
`registries/m0_week1_mirror.toml` (indexed in Appendix H.1; `ADJ-E1-37`). Display labels such as `Partial`, `Maint`
and `[U]` carry separate coverage annotations. A failed or unverified capture is `Unavailable` until bytes pass
admission. A banned source can be listed without scheduling a fetch.

(2) `T1PublicDomain` applies only to verified U.S. federal works (`17 U.S.C. §105`) with no third-party rights or
explicit `CC0` — never inferred from `.gov` (private SEC filings stay `T3`, `P04-C06`). (3) Any state record
without explicit open reuse text, any copyrighted or internal-use report (`CGS MS 52`, `TOARC`, `BC Potential`),
and any `[U]` source defaults to `T3IsolatedOrFactsOnly`. (4) `T2OpenAttribution` requires `FMT-NOTICE-1` at
record granularity (incl. Overture Places `CDLA-Permissive-2.0` / `Apache-2.0` / `CC0`, `X2 #17`). (5) `OSM` and
`Overture` Base/Buildings/Transportation (`ODbL 1.0`) and all paid series are `T4Banned` in core/derived DBs.

### E.2 U.S. federal and national public data

| Source (`source_id`) | URL (verified 2026-11-28) | Publisher | Grain | Cadence / status | Tier | MOR_CASE |
|---|---|---|---|---|---|---|
| MSHA Open Data Index (`msha.index`) | `https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp` | USDOL MSHA | Dataset catalog | Weekly Fri PM · `Live` | `T1` | `E716` (VER), `E282` |
| MSHA Mines (`msha.mines`) | `https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip` | USDOL MSHA | Mine ID (`92,143` rows; `4,334` Stone, `6,029` S&G active/int.) | Weekly Fri (2026-11-27) · `Live` | `T1` | `E717`–`E723` (VER), `E023` |
| MSHA Controller/Operator History (`msha.ctrl_hist`) | `https://arlweb.msha.gov/OpenGovernmentData/DataSets/ControllerOperatorHistory.zip` | USDOL MSHA | Mine × entity interval (`170,606` rows; `85,294` agg.) | Weekly Fri · `Live` | `T1` | `E744`–`E747` |
| MSHA Employment/Prod Yearly & Quarterly (`msha.hours`) | `https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip` (`.../MineSProdYearly_Definition_File.txt`) | USDOL MSHA | Mine × subunit × yr/qtr (coal prod only; 30 CFR §50.30) | Weekly / qtrly (+~8 wk) · `Live` | `T1` | `E724`–`E731` (VER), `E282` |
| USGS MCS 2026 Crushed Stone (`usgs.mcs_stone`) | `https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-stone-crushed.pdf` | USGS NMIC | National annual (`1.5 Bt`, `$27B`, `$18.50/mt`, 2025e) | Annual (Jan) · `Live` | `T1` | `E272`, `E394`, `E733`, `E948`–`E953` (VER) |
| USGS MCS 2026 Construction S&G (`usgs.mcs_sg`) | `https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-sand-gravel.pdf` | USGS NMIC | National annual (`870 Mt`, `$12.6B`, `$14.50/mt`, 2025e) | Annual (Jan) · `Live` | `T1` | `E732`, `E734`, `E949`–`E954` (VER), `E017` |
| USGS Aggregates Time Series (`usgs.agg_ts`) | `https://www.usgs.gov/media/files/usgs-aggregates-time-series-data-state-type-and-end-use` | USGS NMIC | State × type/use × yr (`1971–2023`; MSHA-imputed nonresp.) | Annual (2025-04-03) · `Live` | `T1` | `E190`, `E283`, `E735`–`E738` (VER) |
| USGS Quarterly MIS ConAgg (`usgs.mis_conagg`) | `https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf` (hub `https://www.usgs.gov/centers/national-minerals-information-center/crushed-stone-statistics-and-information`) | USGS NMIC | State × commodity × qtr (`43` stone, `42` S&G, `38` comb.; Q2 2026) | Quarterly (+~3 mo) · `Live` | `T1` | `E739`–`E741`, `E945`–`E947`, `E966`–`E976` (VER), `P02-C01/C06` |
| USGS Legacy Mine-Plant (`usgs.mineplant_2003`) | `https://mrdata.usgs.gov/mineplant/` | USGS | Point snapshot (`6,785` sites active 2003) | Static (2011) · `Live` | `T1` | `E742` |
| USGS Mines/Smelters/Refineries 2026 (`usgs.msr_2026`) | `https://www.usgs.gov/data/mines-smelters-refineries-and-recycling-facilities-united-states` | USGS | Facility (`>800` sites, critical-minerals focus; agg. OPEN) | Irregular (2026-08-19) · `Live` | `T1` | `E743` |
| USGS MRDS (`usgs.mrds`) | `https://mrdata.usgs.gov/mrds/` | USGS | Historic deposit points (`23 MB` CSV; ceased 2011) | Frozen (2022-08-23) · `Live` | `T1` | `E749` |
| USGS 3DEP Elevation (`usgs.3dep`) | `https://www.usgs.gov/3d-elevation-program` | USGS | National 1 m DEM / QL2 lidar baseline (complete 2026-09-30) | Project epochs · `Live` | `T1` | `E748` |
| USGS SGMC Geology (`usgs.sgmc`) | `https://mrdata.usgs.gov/geology/state/` | USGS | CONUS lithology polygons (Horton 2017 v1.1, `1:100k–1M`) | Static · `Live` | `T1` | `E750` |
| USGS Annual NLCD 1.2 (`usgs.nlcd`) | `https://www.usgs.gov/centers/eros/science/annual-national-land-cover-database` | USGS EROS | CONUS 30 m annual land cover (`1985–present`, Class 31 barren) | Annual · `Live` | `T1` | `E754` |
| USDA NRCS SSURGO SDA (`usda.ssurgo`) | `https://sdmdataaccess.sc.egov.usda.gov/Tabular/post.rest` | USDA NRCS | Soil map-unit/component (`Sand`/`Gravel`/`Roadfill`/`Caliche`) | Annual (2026-10-26) · `Live` | `T1` | `E751`–`E753` |
| EPA FRS Combined (`epa.frs`) | `https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip` (`.../state_combined_ri.zip`) | U.S. EPA | Facility × program (`1.37 GB`; no MSHA linkage) | Monthly/weekly (2026-11-04) · `Live` | `T1` | `E755`, `E757`–`E758` |
| EPA ECHO Downloads (`epa.echo`) | `https://echo.epa.gov/tools/data-downloads` | U.S. EPA | Facility (`392 MB` Exporter, ICIS-NPDES, ICIS-Air; AIM frozen) | Weekly (2026-11-20) · `Live` | `T1` | `E756` |
| EPA MSGP Stormwater (`epa.msgp`) | `https://www.epa.gov/npdes/stormwater-discharges-industrial-activities` | U.S. EPA | Non-delegated Sector J NOIs (2021 permit admin. continued) | Frozen (2026-02-28 exp.) · `Partial` | `T1` | `E759`, `P04-C13` |
| EPA 2023 NEI (`epa.nei`) | `https://www.epa.gov/air-emissions-inventories/national-emissions-inventory-nei` | U.S. EPA | Point-source air facility (NAICS 2123/327320/324121) | Triennial (2023 rel. 2026-03) · `Live` | `T1` | `E766` |
| PEDP EJScreen Mirror (`epa.ejscreen_pedp`) | `https://pedp-ejscreen.azurewebsites.net/` | PEDP (EPA 2024 mirror) | Census block-group EJ indices (epa.gov/ejscreen 404) | Archived 2024 · `ArchivedSubstitute` | `T3` | `E767` |
| Census CBP / ZBP (`census.cbp`) | `https://www2.census.gov/programs-surveys/cbp/datasets/2023/` (portal `https://www.census.gov/programs-surveys/cbp.html`) | U.S. Census | County/ZIP × 6-digit NAICS (2023 latest; API key required) | Annual (2024 delayed) · `Live` | `T1` | `E813`–`E815`, `E817` |
| Census 2022 Economic Census (`census.ec22`) | `https://www2.census.gov/programs-surveys/economic-census/data/2022/sector00/EC2200NAPCSINDPRD.zip` | U.S. Census | National/state NAPCS products (short tons & cy) | Quinquennial (2026-04-23) · `Live` | `T1` | `E816`, `E818` |
| Census AIES 2024 (`census.aies`) | `https://www2.census.gov/programs-surveys/aies/data/2024/` | U.S. Census | National 6-digit / state 4-digit NAICS (`327320` `$51.31B`) | Annual (2026-09-03) · `Live` | `T1` | `E819` |
| Census Construction Spending VIP (`census.vip`) | `https://www.census.gov/construction/c30/pdf/release.pdf` | U.S. Census | National monthly SAAR (`$2,186.1B` total, `$149.2B` hwy) | Monthly (2026-11-02) · `Live` | `T1` | `E820` |
| Census Building Permits BPS (`census.bps`) | `https://www2.census.gov/econ/bps/County/` | U.S. Census | County × month (`co2610c.txt` Oct 2026; annual 2025) | Monthly (2026-11-25) · `Live` | `T1` | `E821` |
| Census Population Estimates (`census.pep`) | `https://www2.census.gov/programs-surveys/popest/tables/2020-2025/state/totals/NST-EST2025-POP.xlsx` | U.S. Census | State/county annual population (`341,784,857` U.S. 2025) | Annual (Vintage 2025) · `Live` | `T1` | `E976` (VER) |
| Census 2022 CFS & PUMS (`census.cfs22`) | `https://www2.census.gov/programs-surveys/cfs/datasets/2022/cfs_2022_pums_users_guide.pdf` (sched `https://www.census.gov/programs-surveys/cfs/updates/upcoming-releases2025.html`) | U.S. Census / BTS | 329 subareas; PUMS `37.58M` shipments (2-digit SCTG, GC dist) | Quinquennial (2026-01-28) · `Live` | `T1` | `E797`–`E798` |
| Census 2021 VIUS PUF (`census.vius21`) | `https://api.census.gov/data/2021/viuspuf/variables.json` | U.S. Census / DOT | Vehicle record (`BTYPE=12` dump, `PRIMPROD=32/35`) | Periodic (2021) · `Live` | `T1` | `E810` |
| USITC HTS Schedule (`usitc.hts`) | `https://hts.usitc.gov/reststop/search?keyword=2517` | USITC | 10-digit HTS (`2517.10.00.20` limestone, `2505.90` sand; mt) | Continuous · `Live` | `T1` | `E812` |
| BLS PPI API (`bls.ppi`) | `https://api.bls.gov/publicAPI/v1/timeseries/data/` (notice `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm`) | USDOL BLS | National monthly (`WPU1321` 562.372, `WPU057303` 643.175; 4-mo rev) | Monthly (Oct 2026p) · `Live` | `T1` | `E822`–`E823`, `P02-C08` |
| BLS QCEW API (`bls.qcew`) | `https://data.bls.gov/cew/data/api/2026/1/industry/212312.csv` | USDOL BLS | County × 6-digit NAICS (estab. counts survive suppression) | Quarterly (2026 Q1) · `Live` | `T1` | `E824` |
| BLS OEWS API (`bls.oews`) | `https://api.bls.gov/publicAPI/v1/timeseries/data/` (`OEUN000000021230053303201/04`) | USDOL BLS | National/area × NAICS × SOC (May 2025 driver `$56,070`) | Annual (May 2025) · `Live` | `T1` | `E825` |
| EIA On-Highway Diesel (`eia.diesel`) | `https://www.eia.gov/petroleum/gasdiesel/` | U.S. EIA | Weekly retail diesel by PADD (`$5.695/gal` U.S., 2026-11-23) | Weekly (Mon) · `Live` | `T1` | `E826` |
| EIA Electric Power Monthly & 861 (`eia.power`) | `https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a` (`https://www.eia.gov/electricity/data/eia861/`) | U.S. EIA | State industrial `¢/kWh` (`9.52 ¢` Sep 2026); utility annual (2025) | Monthly / annual · `Live` | `T1` | `E827` |
| FAF5.7.1 & FAF6 (`dot.faf5_6`) | `https://faf.ornl.gov/faf5/dtt_total.aspx` · `https://rosap.ntl.bts.gov/view/dot/92758` · `https://faf.ornl.gov/faf6/data/FAF6%20User%20Guide.pdf` | FHWA / BTS / ORNL | O-D × mode × SCTG 11/12 (`132` FAF5 / `134` FAF6 zones) | Annual / 5-yr (2026-07-31) · `Live` | `T1` | `E795`–`E796` |
| NTAD Rail & Highway Networks (`dot.ntad`) | `https://services.arcgis.com/xOi1kZaI0eWDREZv/ArcGIS/rest/services/NTAD_North_American_Rail_Network_Lines/FeatureServer/0` (hub `https://geodata.bts.gov/`) | USDOT BTS | Rail links (`302,774`, 2026-10-20), STAA roads (`478,999`), NHFN | Quarterly · `Live` | `T1` (CC0) | `E805`–`E806` |
| FHWA SNBI / NBI Bridges (`dot.snbi`) | `https://www.fhwa.dot.gov/bridge/snbi/snbi_march_2022_publication.pdf` | USDOT FHWA | Bridge postings/load ratings (`B.PS.01`, `B.LR.01–08`; 2026 hybrid) | Annual (first SNBI 2026-03-15) · `Live` | `T1` | `E808`, `E811` |
| FHWA NHCCI 2.0 (`dot.nhcci`) | `https://data.transportation.gov/api/views/r94d-n4f9/rows.csv?accessType=DOWNLOAD` | USDOT FHWA | National quarterly highway cost index (`3.1348` Q1 2026) | Quarterly (2026-09-09) · `Live` | `T1` | `E809` |
| DHS HIFLD Secure (`dhs.hifld_secure`) | `https://www.dhs.gov/gmo/hifld` | DHS GMO | Restricted infrastructure GIS (requires GII account + DUA via Login.gov) | Ongoing (2025-09-04) · `Partial` | `T4` (DUA-gated) | `E768` |
| STB Public Use Waybill Sample (`stb.puws`) | `https://www.stb.gov/reports-data/waybill/` (`https://www.stb.gov/wp-content/uploads/2024-STB-Waybill-Reference-Guide.pdf`) | STB | Sampled rail carload (`2024` latest; 2/3 rev masked; 3-FSAC rule) | Annual (2025 404) · `Live` | `T1` | `E799`–`E801` |
| STB URCS & R-1 Reports (`stb.urcs`) | `https://www.stb.gov/reports-data/uniform-rail-costing-system/` | STB | Class I variable cost worktables (`2024`) & R-1 financials (`2025`) | Annual · `Live` | `T1` | `E802` |
| USACE Docks & WCSC (`usace.water`) | `https://services7.arcgis.com/n1YM8pTrFmm7L4hs/ArcGIS/rest/services/Docks/FeatureServer/0` · `https://ndc.ops.usace.army.mil/wcsc/webpub/data/year/2024/region/1/location/398/report/fiveYearCargoReport.json` | USACE NDC | `~12k` docks (2026-11-19); port cargo grp `43` (CY24 O-D partial) | Continuous / annual · `Partial` | `T1` | `E803`–`E804`, `E807` |
| NOAA Storm Events (`noaa.storms`) | `https://www.ncei.noaa.gov/pub/data/swdi/stormevents/csvfiles/` | NOAA NCEI | County/zone storm event CSVs (`d2026_c20261119.csv.gz`) | Monthly · `Live` | `T1` | `E771` |
| BLM Public Land Stats & MLRS (`blm.minerals`) | `https://www.blm.gov/sites/default/files/docs/2026-08/BLM-Public-Land-Statistics-2025.pdf` · `https://nlsdbpubgis.blm.gov/arcgishub/rest/services/HUB/BLM_Natl_MLRS_Mineral_Materials/FeatureServer` | USDOI BLM | State × material FY2025 (`15.75M cy`, `$27.81M`); MLRS GIS | Annual / ongoing (2026-10-19) · `Live` | `T1` | `E770`, `E939` |
| USAspending Awards API (`usaspending.awards`) | `https://api.usaspending.gov/api/v2/search/spending_by_award/` | U.S. Treasury | Federal contract/grant award (keyless; replaces retired FPDS) | Daily · `Live` | `T1` | `E828` |
| SEC EDGAR APIs & Filings (`sec.edgar`) | `https://www.sec.gov/search-filings/edgar-application-programming-interfaces` (`https://efts.sec.gov/LATEST/search-index`; rule `https://www.ecfr.gov/current/title-17/section-229.1304`) | SEC / private filers | Issuer 10-K/10-Q/8-K/Ex.95, §229.1303 summary reserve tables by division or state group, and Item 1304 property tables/Ex.96 where filed (TTAM, USLM; E832) (`IssuerPropertyDisclosure`, §28.4; `≤10 req/s` + User-Agent; VMC/MLM/CRH/KNF/EXP/AMRZ/ACA/SUM/USLM/TTAM) | Nightly bulk / continuous · `Live` | `T3` (filer copyright, `P04-C06`) | `E018`, `E197`–`E198`, `E772`–`E782`, `E829`–`E832`, `E665`–`E666`, `E1018`–`E1020`, `E775` (CORR), `ADJ-E1-23` |
| DOJ / FTC / NAAG Merger Cases (`doj_ftc.cases`) | `https://www.ftc.gov/legal-library/browse/cases-proceedings` · `https://www.justice.gov/d9/atr/case-documents/attachments/1999/05/26/2492.pdf` · `https://www.justice.gov/atr/case/us-v-cemex-and-rinker-group-ltd` · `https://www.justice.gov/atr/case/us-and-state-maryland-v-martin-marietta-materials-inc-et-al` · `https://www.justice.gov/atr/case/us-v-vulcan-materials-co-and-florida-rock-industries-inc` · `https://www.justice.gov/atr/case-document/file/502356/dl` · `https://www.govinfo.gov/content/pkg/FR-2018-01-16/html/2018-00578.htm` · `https://www.govinfo.gov/content/pkg/FR-2018-07-02/html/2018-14192.htm` · `https://www.ftc.gov/system/files/documents/cases/1710230_crh_plc_analysis.pdf` · `https://www.justice.gov/atr/media/1453206/dl` · `https://www.naag.org/wp-content/uploads/2026/11/NJ-Asphalt-Complaint.pdf` | DOJ / FTC / NAAG | Matter-level market & remedy records (14 cases, 1999–2026) | Event-driven (DOJ index 403) · `Live` | `T1` (federal) / `T3` (state AG) | `E783`–`E794` |
| ATRI Trucking Operational Costs (`atri.costs`) | `https://truckingresearch.org/wp-content/uploads/2025/07/ATRI-Operational-Costs-of-Trucking-07-2025.pdf` (`https://truckingresearch.org/2026/07/new-atri-report-details-accelerating-costs-and-low-profitability-despite-cuts/`) | ATRI | National trucking cost per mile & hour (`$2.336/mi`, `$71.57/h` ex-fuel) | Annual (Jul 2025/2026) · `Live` | `T3` (facts-only) | `E675`–`E679` (VER) |
| Overture Maps Places (`overture.places`) | `https://stac.overturemaps.org/catalog.json` (terms `https://docs.overturemaps.org/attribution/`) | Overture Maps | POI features (`2026-11-18.0` v2.0.0; multi-licence per record!) | Monthly (next 2026-12-16) · `Live` | `T2` (CDLA-2.0 / Apache-2.0 / CC0, `X2 #17`) | `E764`–`E765` |
| OpenStreetMap & Overture Base/Bldgs/Trans (`osm.odbl`) | `https://overpass-api.de/api/interpreter` · `https://taginfo.openstreetmap.org/api/4/tag/stats?key=landuse&value=quarry` | OSM / Overture | `19,032` U.S. quarry polygons; `24,361/27,648` GNIS nodes | Continuous / monthly · `Live` | `T4` (ODbL 1.0 in core DBs; `OPEN-DATA-1`) | `E760`–`E763`, `E765`, `P04-C05` |

Resolve federal and state merger-case documents separately. The NJ AG complaint (E791) is `T3` under
§F.2. Apply `T1` only to verified federal works without third-party rights. A case landing page can link
documents with different tiers.

*Additional `R6a` federal feeds verified in research prose without a dedicated `MOR_CASE` `E###` row (promote into
`registries/sources.toml` upon M0 Week-1 mirror receipt):* FHWA HPMS 2024
(`https://data.transportation.gov/api/views/42um-tgh5.json`,
`T1`), FMCSA Company Census (`https://data.transportation.gov/api/views/az4n-8mr2/columns.json`, `T1` with mandatory
`PiiStripRequired` on personal contact columns), USACE Locks (`https://ndc.ops.usace.army.mil/ords/f?p=108:1::::::`,
`T1`), NOAA GHCN-Daily (`https://www.ncei.noaa.gov/pub/data/ghcn/daily/`, `T1`), FEMA NFHL
(`https://hazards.fema.gov/arcgis/rest/services/public/NFHL/MapServer`, `T1`), and BOEM Marine Minerals
(`https://mmis.boem.gov/`, `T1`, coastal fill only).

### E.3 U.S. state public data

| State / ID | URL (verified 2026-11-28) | Publisher | Grain | Cadence / status | Tier | MOR_CASE |
|---|---|---|---|---|---|---|
| **TX** BRSQC (`txdot.brsqc`) | `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/bituminous-rated-source-quality-catalog.pdf` | TxDOT MTD | Source × material ratings (`RSSHM/RSSST/RSSMS`, `RSLA`, `RSMD`, `RSAI`) | Semiannual (2026-06-30) · `Live` | `T3` | `E289`, `E390` (PART), `E701`, `E869` |
| **TX** CRSQC & MPL (`txdot.crsqc`) | `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/concrete-rated-source-quality-catalog.pdf` (`https://www.txdot.gov/business/resources/materials/material-producer-list.html`) | TxDOT MTD | Source × material (`204` rows; `RSSM`, `CoTE` ref `204`; MX/AR/LA/NM/OK/CO) | Semiannual (2026-06-30) · `Live` | `T3` | `E390` (PART), `E700` (VER), `E870`–`E871` |
| **TX** Bid Items & Tabs (`txdot.bids`) | `https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html` (`.../bid-tabulations-dashboard.html`) | TxDOT | Project × letting × item (24-mo rolling; 42d unoff / 21d off) | Daily 06:00 / hourly · `Live` | `T3` | `E872`–`E873` |
| **TX** TCEQ APO & Crushers (`tceq.apo`) | `https://data.texas.gov/api/views/9ixa-7k3m.json` · `https://www.tceq.texas.gov/goto/apo` · `https://www.tceq.texas.gov/permitting/air/newsourcereview/mechanical/permcrush.html` | TCEQ | Registered site (`1,077` active; RN/CN, coords, disturbed ac; std permit ≤200 tph) | Annual renewal (2026-11-27) · `Live` | `T3` | `E874`–`E876`, `P04-C14` |
| **TX** StratMap Parcels (`txgio.parcels`) | `https://www.geographic.texas.gov/stratmap/land-parcels.html` | TxGIO | Parcel polygons (partial counties; no explicit licence) | Annual attempt (2025) · `Live` | `T3` (`PiiStrip`) | `E878` |
| **CA** Caltrans APP (`caltrans.app`) | `https://mets.dot.ca.gov/aml/AggregatePrequalificationProgram.php?print=yes` | Caltrans | Prequalified source (`40` sources incl. CA/MX; ≤1-yr expiry) | Continuous (2026-11-23) · `Live` | `T3` | `E864`, `E879` |
| **CA** Contract Cost Data (`caltrans.bids`) | `https://sv08data.dot.ca.gov/contractcost/` | Caltrans | Bid items (`3,476,161` rows 1993–2026; UI query only, no CSV) | Biweekly (2026-11-03) · `Partial` | `T3` | `E880` |
| **CA** DMR All Mines (`ca.dmr_mines`) | `https://gis.conservation.ca.gov/server/rest/services/MOL/MOLMinesNoAB/MapServer/0` (`https://catalog.data.gov/dataset/dmr-all-mines`) | CA DOC DMR | Mine point (`1,976` rows; `1,079` S&G; SMARA ID, acres, bond) | Ongoing (2026-11-16) · `Live` | `T2` (CC BY) | `E881`, `P04-C06` |
| **CA** AB 3098 & PRC §2207(g) (`ca.smara_law`) | `https://filerequest.conservation.ca.gov/RequestFile/79092` · `https://california.public.law/codes/public_resources_code_section_2207` | CA SMGB / Statute | State-sale eligibility (e-mail request); statutory `≥3` mining-op secrecy | Ongoing · `Partial` | `T3` (`CaPrc2207g`) | `E882`–`E883`, `P04-C08` |
| **CA** CGS Map Sheet 52, MLC & B-233 (`ca.cgs`) | `https://www.conservation.ca.gov/cgs/Documents/Publications/Map-Sheets/MS_052-Aggregate-Sustainability-2026-Supplement-a11y.pdf` · `https://gis.conservation.ca.gov/server/rest/services/CGS/IW_MineralResourcesProgram/MapServer` · `https://www.conservation.ca.gov/cgs/minerals/mineral-production` | CA CGS | 24 P-C study areas (`8.0 Bt` 50-yr demand vs `7.2 Bt` reserves); B-233 (2023) | ~6-yr (2026 ed.) / annual · `Live` | `T3` (**All rights reserved**) | `E884`–`E887`, `P04-C06` |
| **CA** CEQAnet (`ca.ceqanet`) | `https://ceqanet.lci.ca.gov/Project/2025041056` | CA LCI | Project environmental notices + APNs (per-project CSV `<10k`) | Continuous · `Live` | `T3` | `E888` |
| PA (`pa.dep_im`) | [PA workbook] · [PA summary] | PA DEP | Permit-yr (note) | Annual · Live | `T3` | `E905`–`E907` |
| **PA** DEP Mining GIS (`pa.dep_gis`) | `https://gis.dep.pa.gov/depgisprd/rest/services/DistrictMiningOperations?f=json` · `https://services1.arcgis.com/Nifc7wlHaBPig3Q3/arcgis/rest/services/Industrial_Mineral_Mining_Operations/FeatureServer/0` | PA DEP (DOH re-host) | Historic surface polygons; `4,972` eFACTS points (no active surf. poly) | Ongoing · `Partial` | `T3` | `E908`–`E909` |
| VA (`va.dmm`) | [VA prod] · [VA permits] · [VA hub] | VA DMM | Permit-yr (note) | Annual · Live | `T3` | `E911`–`E914` |
| **VA** DMM Commodities GIS (`va.dmm_gis`) | `https://services1.arcgis.com/svR4Fvpv5xPThQN4/arcgis/rest/services/Virginia_Mineral_Mining_Commodities_WFL1/FeatureServer` | VA Energy DMM | Point layers (`68` hardrock, `226` S&G/clay, `74` limestone) | Stale (2023-12-08) · `Live` | `T3` | `E915` |
| OK (`ok.dom`) | [OK 2025] · [OK 2020] · [OK index] | OK DOM | County×prod (note) | Annual · Live | `T3` | `E920`–`E921` |
| **OK** DOT Aggregate APL (`ok.odot_apl`) | `https://www.odot.org/materials/htm-smap/11068-ALL.html` | OK DOT | Approved source (`~118` rows incl. AR/CO/KS/MO/TX; PLSS, qual. 15–20) | Ongoing · `Live` | `T3` | `E867`, `E922` |
| **WA** WSDOT ASA & UBA (`wa.wsdot`) | `https://data.wsdot.wa.gov/arcgis/rest/services/Shared/GeotechData/FeatureServer/2` · `https://www.wsdot.wa.gov/biz/mats/ASA/ASAReport.cfm?prefix=B&pit_no=344` · `https://wsdot.wa.gov/engineering-standards/design-topics/engineering-applications/unit-bid-analysis` | WSDOT | `8,307` pits (`368` active; LA/ASR/expiry); UBA top-3 bidders Excel; Standard Specifications M 41-10 (`https://www.wsdot.wa.gov/publications/manuals/fulltext/m41-10/ss.pdf`, §9-03.8(1) for §§18.1, 18.8; locator from B2:512, not fetched in this plan) | Continuous / at award · `Live` | `T3` | `E889`–`E891`; B2:512 |
| **WA** WGS DDS-31 & Parcels 2026 (`wa.geo`) | `https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Aggregate_Resources/MapServer` · `https://services.arcgis.com/jsIt88o09Q0r1j8h/ArcGIS/rest/services/Current_Parcels/FeatureServer/0` | WA WGS / WaTech | Aggregate resource sites/areas (v3.0 Jul 2026); statewide parcels | Periodic / annual (Apr 2026) · `Live` | `T3` (`PiiStrip`) | `E892`, `E894` |
| **OR** ODOT Bid Data & DOGAMI (`or.odot_dogami`) | `https://www.oregon.gov/odot/business/pages/average_bid_item_prices.aspx` · `https://www.oregon.gov/dogami/mlrr/Pages/surfacemining-report.aspx` | ODOT / DOGAMI | Yearly bid ZIPs (`2021–2026`); Div. 30 production (13-mo lag, unrendered) | Monthly/annual (2026-09-16) · `Live`/`Partial` | `T3` | `E895`–`E896`, `X2 #9` |
| **NC** DEMLR Permits & NCDOT (`nc.deq_dot`) | `https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/NC_Mining_Permits/FeatureServer/0` · `https://xfer.services.ncdot.gov/gisdot/Metadata/MaterialsTest/NC%20Materials%20Supplier%20Facilities.pdf` · `https://apps.ncdot.gov/vendor/ApprovedProducts/Producer.aspx` | NC DEQ / NCDOT | `2,424` permits (`743` active, hearing/denial dates); HiCAMS next-day GIS | Ongoing (2026-01-28) / daily · `Live` | `T3` | `E916`–`E918` |
| **SC** SCDOT QPL 2 (`sc.scdot_qpl2`) | `https://info2.scdot.org/Materials/QualProd/2%20QPL.pdf` | SCDOT | `126` coarse sources (SC/NC/GA/VA + yards; LA, SG, abs., soundness) | Periodic (2026-09-30) · `Live` | `T3` | `E866`, `E919` |
| **IA** Iowa DOT IM T203 & Map (`ia.dot_t203`) | `https://maple.iowadot.gov/files/t203.pdf` · `https://services.arcgis.com/XORNS2fPFySPlBgy/arcgis/rest/services/Iowa_Aggregate_Source_Map_V6_WFL1/FeatureServer` | Iowa DOT / ISU | `697` A-numbers (durability 2/3/3i, friction 1–5, transloads) | Periodic (2026-11-04) · `Live` | `T3` | `E924`, `E943` |
| **IN** INDOT CAPP (`in.indot_capp`) | `https://www.in.gov/indot/doing-business-with-indot/files/apl03.pdf` | INDOT | `176` certified producers (`149` IN + KY/OH/IL/MI) | Periodic (2026-04-13) · `Live` | `T3` | `E865`, `E923` |
| **KY** KYTC Aggregate Source Book (`ky.kytc`) | `https://Transportation.ky.gov/Materials/Documents/AggregateSourceBook.pdf` | KYTC | District × type incl. redistribution yards (explicitly NOT approved list) | Periodic (2026-09-14) · `Live` | `T3` | `E925` |
| **MO** DNR LRIS Mines (`mo.dnr_lris`) | `https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0` (`.../MO_LRIS_Effective_Mine_Boundaries/FeatureServer/0`) | MO DNR / MSDIS | `737` site points & `1,473` permit polygons (incl. 211 in-stream) | Ongoing (2026-11-02) · `Live` | `T3` | `E926` |
| **NY** NYSDEC Mines (`ny.dec_mines`) | `https://services6.arcgis.com/DZHaqZm9cxOD4CWM/arcgis/rest/services/Permitted_and_Reclaimed_Mines/FeatureServer/0` | NYSDEC | `5,050` points (`1,632` A, `3,388` R, `30` Q/E; `4,107` S&G) | Ongoing (2026-11-28) · `Live` | `T3` | `E927` |
| **OH** ODNR Report & ODOT Suppliers (`oh.dnr_dot`) | `https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf` · `https://www.dot.state.oh.us/Divisions/ConstructionMgt/Materials/Pages/CertifiedSuppliers.aspx` | ODNR / ODOT | 2020 estimated production: `67,199,822` limestone/dolomite and `33,248,864` S&G in source tons `[U]`; CMS | Annual (2024 `[U]`) / ongoing · `Live` | `T3` | `E928`–`E930` |
| **WI** Statewide Parcels V12 (`wi.parcels`) | `https://www.sco.wisc.edu/parcels/data/` | WI SCO | `~3.56M` statewide parcels (`1.6 GB`; V13 due 2027-06-30) | Annual (2026) · `Live` | `T3` (`PiiStrip`) | `E935` |
| **MN** DNR ARMP (`mn.dnr_armp`) | `https://www.dnr.state.mn.us/lands_minerals/aggregate_maps/index.html` | MN DNR | County aggregate resource GIS + PDF (`24` counties complete) | Patchy (2025-07-22 latest) · `Live` | `T3` | `E934` |
| **FL** FDEP Map & Lake Belt Statute (`fl.dep_lb`) | `https://floridadep.gov/water/mining-mitigation` · `http://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0300-0399/0373/Sections/0373.41492.html` | FDEP / FL Leg. | Mine web map (ERP split); Lake Belt `5¢/t` fee statute (FDOT MAC 403) | Ongoing · `Partial` | `T3` | `E931`–`E933` |
| **CO** CDOT Cost Book & Parcels (`co.cdot_geo`) | `https://www.codot.gov/business/eema/costdatabook` · `https://gis.colorado.gov/Public/rest/services/Address_and_Parcel/Colorado_Public_Parcels/MapServer/0` | CDOT / CO OIT | Annual bid-cost PDFs (`2022–2026`); parcel layer (coverage `[U]`; DRMS 403) | Annual / ongoing · `Live`/`Partial` | `T3` (`PiiStrip`) | `E897`–`E898`, `E904` (PART) |
| **AZ / NV / UT** Western Permits (`west.az_nv_ut`) | `https://azdot.gov/sites/default/files/2024-07/ClearedMSList.pdf` · `https://ndep.nv.gov/land/mining/reclamation` · `https://ogm.utah.gov/minerals-program` | ADOT / NDEP / UT DOGM | ADOT env. clearance (May 2025, 403 direct); NV agg. exempt (NAC 519A.045); UT mine map | Ongoing · `Partial`/`Live` | `T3` | `E899` (PART), `E901`–`E903` (VER) |

**PA/VA/OK unit and coverage note (E905–E907, E911–E914, E920–E921, E944, `P02-C02`, `X2 #1–5`, `P4.md` §29.4).**
Carry publisher tons verbatim (`[U]` unit basis) until `OPEN-TWIN-3` resolves the mass and moisture basis. PA
(`2012–2025`, dated `2026-08-21`, 898 rows) sums to `103,947,203` source tons in the 2025 county worksheet versus
`103,945,203` printed statewide, a `2,000`-source-ton discrepancy; both totals survive with original scope and
native units. VA DMM (`1986–2025`, saved `2026-04-08`) reports `68,927,119` source tons across 422 permit rows in
2025 (`E913`). OK DOM (`2020–2025`, dated `2026-07/08`) reports `89,110,302` source tons in 2025 (`E920`); keep
county margins separate from permit records.

[PA workbook]:
  https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx
[PA summary]:
  https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsStatewideProductionSummary.pdf
[VA prod]:
  https://energy.virginia.gov/mineral-mining/documents/DATA/Production.xls
[VA permits]:
  https://energy.virginia.gov/mineral-mining/documents/DATA/ActivePermits.xls
[VA hub]:
  https://energy.virginia.gov/mineral-mining/mineralmining.shtml
[OK 2025]:
  https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2025%20Production%20Summary%207.9.26.pdf
[OK 2020]:
  https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf
[OK index]:
  https://oklahoma.gov/mines/forms-and-publications/oklahoma-mining-production.html

**Unverified / blocked state gaps (`OPEN-DATA-5`):** No verified downloadable aggregate source URL was recovered
on 2026-11-28 for **AL, GA** (GDOT hub `[U]` `https://dot.ga.gov/GDOT/pages/QPL.aspx`, E936), **IL, LA, MD, MI,
NJ, TN**, **PennDOT Bulletin 14**
(`https://www.pa.gov/agencies/penndot/programs-and-doing-business/construction/construction-bulletins-and-publication-information.html`
unrendered, E910), **ASMI AZ** (403, E900 `UNVERIFIABLE`), **UT LIR parcels** (`[U]`
`https://services1.arcgis.com/99lidPhWCzftIe9K/ArcGIS/rest/services/Parcels_Utah_LIR/FeatureServer`, E941), or
**WisDOT `225-aggrpt.pdf`** (`> 10 MB`, E938). These stay explicitly `Unavailable` / `[U]` (`NONGOAL-7`).

### E.4 Canadian federal, provincial and cross-border boundary sources

Canada is strictly a public-data and cross-border supply-boundary lane (`NONGOAL-4`, `E833`–`E868`).

| Source (`source_id`) | URL (verified 2026-11-28) | Publisher | Grain | Cadence / status | Tier | MOR_CASE |
|---|---|---|---|---|---|---|
| **CA-Fed** ECCC NPRI Bulk & Notice (`ca.npri`) | `https://open.canada.ca/data/en/dataset/40e01423-7728-429c-ac9d-2954385ccdfb` · `https://www.canada.ca/en/environment-climate-change/services/national-pollutant-release-inventory/report/pits-quarries-guide.html` · `https://gazette.gc.ca/rp-pr/p1/2025/2025-03-08/html/sup1-eng.html` | ECCC | Facility (`124` agg.-NAICS 2024–25; `≥500 kt` + substance trigger; NO tonnage col!) | Annual (`1993–2025`, mod 2026-11-26) · `Live` | `T2` (OGL-Canada) | `E833` (CORR), `E834`–`E838` (VER) |
| **CA-Fed** StatCan / NRCan Mineral Prod (`ca.nrcan_prod`) | `https://www150.statcan.gc.ca/n1/daily-quotidien/260225/dq260225f-eng.htm` · `https://sead.nrcan-rncan.gc.ca/prod-prod/ann-ann-eng.aspx` | StatCan / NRCan | Province × commodity (`2025p`: `238.79 Mt` S&G, `147.03 Mt` stone; `"x"` supp.) | Annual (2026-02-25; TV 403) · `Live` | `T2` (OGL-Canada / StatCan Open) | `E839`–`E842` (VER) |
| **ON** MNR Aggregate Sites Active (`on.mnr_ara`) | `https://ws.lioservices.lrc.gov.on.ca/arcgis2/rest/services/LIO_OPEN_DATA/LIO_Open05/MapServer/17` (`https://open.canada.ca/data/dataset/69b95513-a28a-4d0c-b70c-483ea17882f3`) | Ontario MNR | `5,582` active polygons (`ALPS_ID`, `MAX_TONNAGE` ceiling, water table; excl. MTO) | Ongoing · `Live` | `T2` (OGL-Ontario) | `E843`–`E845` (VER) |
| **ON** TOARC Production Stats (`on.toarc`) | `https://toarc.com/production-statistics/` · `https://toarc.com/wp-content/uploads/2026/02/Stats_-2024_-Final.pdf` | TOARC | Municipality × yr (`1998–2025p`; `161.3 Mt` 2024; `≥3` clients / `≥2` rpt) | Annual (2026-02) · `Live` | `T3` (**"For internal use only"**; `OPEN-DATA-2`) | `E846`–`E849` (VER), `P04-C07` |
| **QC** SIGÉOM Granulats & GESTIM (`qc.mrnf`) | `https://www.donneesquebec.ca/recherche/api/3/action/package_show?id=sable-et-gravier` · `https://gestim.mines.gouv.qc.ca/` | Québec MRNF | Sand/gravel site CSV/GPKG & Crown leases | Ongoing (maint. to 2026-11-30) · `Maint` | `T2` (CC BY 4.0) / `T3` (GESTIM) | `E851`, `E854` |
| **QC** Municipal Quarry Duties (`qc.duties`) | `https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2026-68583` · `https://www.quebec.ca/nouvelles/actualites/details/montants-applicables-au-calcul-des-droits-municipaux-relatifs-a-lexploitation-dune-carriere-ou-dune-sabliere-pour-lannee-2027-72130` | Québec MAMH | Statutory per-tonne levy (`C$0.71/mt` 2026; `C$0.73/mt` 2027) | Annual Gazette · `Live` | `T3` (facts-only) | `E852`, `E853` (VER) |
| **BC** NoW Permitted Mine Areas (`bc.now_pma`) | `https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=notice-of-work-now-permitted-mine-areas-regional-mine-public` · `https://openmaps.gov.bc.ca/geo/pub/wfs?service=WFS&version=2.0.0&request=DescribeFeatureType&typeName=WHSE_MINERAL_TENURE.HSP_NOTICE_OF_WORK_PA_POLY_SV` | BC Gov | `2,262` polygons (`PROPOSED/ADJUSTED_ANNUAL_MAX_TONNAGE`, ha; incomplete) | Ongoing (2026-11-28) · `Live` | `T2` (OGL-BC) | `E856`–`E857` |
| **BC** Annual Prod & Potential Maps (`bc.prod_pot`) | `https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=bc-annual-construction-aggregate-production-from-1930-onwards` · `https://catalogue.data.gov.bc.ca/api/3/action/package_show?id=aggregate-resource-potential-maps` | BC EMLI / BCGS | Provincial `1930–2019` CSV; resource potential polygons | Static (`2023-08`) · `Live` | `T2` (OGL-BC) / `T3` (**"Access Only"**) | `E855`, `E858` (VER) |
| **AB** Task Force & CAPL (`ab.agg`) | `https://open.alberta.ca/api/3/action/package_show?id=sand-and-gravel-task-force-final-report` · `https://open.alberta.ca/api/3/action/package_search?q=sand%20gravel%20aggregate` | Alberta EPA | Policy report (Dec 2025) & AR 263/2005 levy regulation | Static / periodic (2026-10-07) · `Live` | `T2` (OGL-Alberta) | `E859`–`E860` |
| **Cross-border** LCA Great Lakes (`xborder.lca`) | `https://lcaships.com/cargo-reports-october-2026-limestone-from-ports-text-tabular-copy-2/` | Lake Carriers' Assoc. | Oct 2026 U.S. ports, `2,951,990` net tons ([LCA table]); Canadian ports unavailable | Monthly · `Live` | `T3` (facts-only) | `E863` |
| **Cross-border** BC Export & MX Calica (`xborder.bc_mx`) | `https://vulcanmaterials.com/construction-materials/facilities/orca-quarry` · `https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB/19/1` · `https://icsid.worldbank.org/cases/case-database/case-detail?CaseNo=ARB%2F26%2F44` | Vulcan / ICSID / MLM 10-Q | Orca BC→CA (`[U]`), MLM Vancouver BC acq. (2026-02-23), Calica closed base case | Event-driven (2026-11-23/24) · `Live` | `T3` (facts-only) | `E019`, `E861` (VER), `E862`, `E868` (VER) |

[LCA table]: https://lcaships.com/wp-content/uploads/2026/11/lime1026.pdf

The LCA table labels its basis net tons. Canadian ports stopped reporting in April 2026. Carry that coverage
gap and the native basis before making a like-for-like comparison or mass conversion (E863, [LCA table]).

### E.5 Banned (`T4Banned`), retired and degraded endpoint register

| Endpoint / Family | Verified status / reason (2026-11-28) | Tier & refusal | Approved clean substitute | MOR_CASE |
|---|---|---|---|---|
| **OSM** (`landuse=quarry`, roads), **Overture Base/Buildings/Transport**, **MS USBuildingFootprints** | `ODbL 1.0` share-alike on Derived Databases and Produced Works made therefrom (`P04-C05`) | `T4` (`FQUARRY-REF-251`) | `T1` `NTAD`, `TIGER/Line`, `3DEP`, `Annual NLCD`, `T2` Overture `Places` (`OPEN-DATA-1`) | `E763`, `E765` |
| **Paid commercial series** (Dodge, ConstructConnect, Command Alkon/Propeller third-party, Fastmarkets, S&P, Regrid, CoreLogic, AggFlow, Bruno, JKSimMet, confidential STB Waybill) | Proprietary licence / non-public commercial or statutory restriction | `T4` (`FQUARRY-REF-251`) | Source-specific free proxies in §38.8 (`L3 max`) or tenant-owned `MVC-2` | §38.8, `E800` |
| **Non-public competitor prices, quotes, capacities** | Competition-law wall outside an admitted transaction clean room (`INV-P8`, `NONGOAL-3`, `ADJ-E1-24`, `P04-C01/C03`) | `T4` (`FQUARRY-REF-701`) | Own-tenant historical records (Shadow), synthetic analog firms (Sim), or M4 `DealCleanRoom` after `OPEN-CAP-4` | `ADJ-P-8`, `ADJ-E1-24`, `P04-C03` |
| `https://www.epa.gov/ejscreen` · `https://hifld-geoplatform.opendata.arcgis.com/` · `https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Active_Surface_Mine_Permit_Sites/MapServer/0` · `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/brsqc.pdf` · `https://www.dot.state.mn.us/materials/aggregate.html` · `https://www.dot.ny.gov/divisions/engineering/technical-services/materials-bureau/approved-materials` | **HTTP 404** (or ArcGIS Hub JSON `"status":404`) | `Unavailable` (`FQUARRY-REF-255`) | `PEDP` EJScreen (`ArchivedSubstitute`), origin agencies (`NTAD`/`USGS`/`EPA`), renamed TxDOT `bituminous-rated-source-quality-catalog.pdf`, WA WGS `DDS-31` | `E700`, `E767`, `E769`, `E893`, `E942` |
| `https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm` | **HTTP 200 soft error** (`SERVER ERROR` HTML body) | `Unavailable` (`FQUARRY-REF-255`) | Direct state agency registry (`registries/sources.toml`), never FHWA links page | `E937` |
| `https://mac.fdot.gov/smoreports` · `https://drms.colorado.gov/data` · `https://asmi.az.gov/sites/default/files/documents/files/Approved%20Reclamation%20Plans%202017%20ASMI%20Website.pdf` · `https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610002201` · `https://www.ontario.ca/files/2024-10/mnr-pd-executive-summary-aggregate-supply-demand-study-fr-2024-10-17-v2.pdf` | **HTTP 403** to automated fetch (plus `E899` ADOT direct 403) | `Unavailable` / `Partial` (`OPEN-DATA-5`) | NRCan `sead.nrcan-rncan.gc.ca` for StatCan tables; manual/browser capture logged via `fquarry-mirror` | `E842`, `E850`, `E898`–`E900`, `E931` |
| **BLS PPIs `21231`/`212311`/`212313`/`212319`/`132101213`** & **FPDS ezSearch** | Discontinued Oct 2025 (`BLS`) / decommissioned 2026-02-24 (`FPDS`) | `Unavailable` | `WPU1321`, `PCU212312`, `PCU212321`; `USAspending` API (`E828`) | `E823`, `E828` |

---

## Appendix F — Licensing and confidentiality register

### F.1 Software, crate, oracle and standard licence register

All nine inspected Franken-suite sibling repositories carry byte-identical root `LICENSE` files (`LICENSE:12–44`,
`SHA-256 32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`, FACT verified 2026-11-28, `P04-C10`,
`E591`, `ADJ-R10`): **`MIT License (with OpenAI/Anthropic Rider)`**. Lines 18–39 deny all rights to Restricted
Parties (OpenAI, Anthropic, affiliates, and any person or entity acting for, for the benefit of, or under their
direction) absent the licensor's express prior written permission, and define covered `"use"` to include
executing, hosting, benchmarking, testing, and incorporating the software or derivative works into an
`"evaluation harness"`. Manifest SPDX metadata cannot be trusted as the licence text (`Cargo.toml` reads
`license = "MIT"` on `frankenscipy` `E579` and `franken_mining` `E261` over the rider `LICENSE`).

| Component / Group | Pinned Commit / Version | Verified Licence (FACT unless `[U]`) | Posture & Boundary Rule | Anchors / Open |
|---|---|---|---|---|
| `asupersync` (`main` sole runtime) | tag `v0.7.0` (`d6364ac47`); audit `22b64e628` | `MIT + OpenAI/Anthropic Rider` (`LICENSE:12–44`, SHA-256 `32a82e0a…`) | Consumed in `fquarry-runtime` only; `GATE-LIC-01` checks workflow actor, beneficiary, and access (`ADJ-P-9`). | `E496`, `E591`, `OPEN-LIC-1` |
| `frankensqlite` (`fsqlite`, `ingest` closure) | tag `v0.5.1` (`545c4ebfd`); audit `17176dfe4` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `ingest/` closure (never in `main`, `INV-P7`, `ADJ-P-3`); same rider gate. | `E519`–`E525`, `P04-C10` |
| `fastmcp-rust` (`mcp` closure, M2) | tag `v0.14.0` (`83e918637`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Isolated in `mcp/` closure (`asupersync =0.6.2` skew, `E526`); same rider gate. | `E526`, `P04-C10` |
| `frankentui` (`tui`, M3) | tag `v0.11.1` (`271440471`); audit `0cfce8dde` | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Read-only console at M3; check effective feature union (`ADJ-P-3`, §35.4). | `E530`, `P04-C10` |
| `franken_networkx` (`fnx` lift / oracle) | lift `16d42659c99c5dca6112ca64de8dd6a3c0365a6f` (`16d42659c`); oracle tag `v0.4.1` (`9b566128f`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Lifted as complete dependency closure at exact pin/hash (`ADJ-R4`, `ADJ-X1-5`, `ADJ-X4-2`); retains rider. | `E557`–`E560`, `P04-C10` |
| `frankenscipy` (`fsci-*`, `oracle` closure) | tag `v0.5.1` (`3056a0dbf`); audit `f16c708bc` (`0.5.2`) | `MIT + OpenAI/Anthropic Rider` (`Cargo.toml` says `MIT`, `E579`!) | Confined to dev-only `oracle` closure (`portable_simd` nightly, `ADJ-R1`, `ADJ-P-2`); `G-LIC-RIDER` ignores SPDX. | `E577`–`E579`, `P04-C10` |
| `frankensim` (leaf lifts + `xtask matdb-pack` runner) | `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (`1db0c11699`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Never linked in v1 (`INV-P7`); lifts registered as full closures (`fs-ivl` + `fs_math::eft`, `ADJ-X1-5`); `matdb_pack` enforces `redistribution == permitted` (`E316`). | `E316`, `E580`–`E584`, `P04-C10` |
| `franken_accounting` (`fa` subprocess, M0/M1/M4) | `455fd0fd5f3a4b512f54685e96249924362e4385` (`455fd0fd`) | `MIT + OpenAI/Anthropic Rider` (byte-identical SHA-256) | Strictly out-of-process `fa --json`: M0 fixtures, M1 spike `WP-18`, M4 book of record (`INV-P7`, `ADJ-P-5`, `ADJ-X7-8`); retains rider. | `E398`, `E404`, `E548`–`E556`, `P04-C10` |
| `franken_mining` (pattern/lifts reference) | `f3134cb295a874e7118b36f50a57fecc2605e91e` (`f3134cb2`) | `MIT + OpenAI/Anthropic Rider` (`Cargo.toml` says `MIT`, `E261`!) | Pattern and audited lifts (franken_mining's own `RISK-17`, carried forward into `OPEN-LIC-1`, `E262`, `E540`). | `E261`–`E262`, `E540`, `P04-C10` |
| Dev-only external oracles (`HiGHS`, `SciPy`, `NetworkX`, `PROJ`, `GDAL`, `PDAL`) | Pinned in `oracle/` | OSI open-source (MIT/BSD/X-MIT `[U]` per oracle lock) | Verification-runner `oracle` closure only (`rch` workers; `dsr` for releases; no GitHub Actions, `ADJ-E1-48`, `ADJ-P-2`, `ADJ-X1-7`); never linked into `main`; compiled outputs tagged `Transferred` (`FMT-GEO-1`). | `ADJ-P-2`, `ADJ-X1-7`, `ADJ-E1-48` |
| Industry standards (`ASTM`, `AASHTO`, DOT test manuals) | Edition-pinned by card | Copyrighted standards documents (`T3 FactsOnly`) | Store method IDs, edition tags, and verified public numerical facts only; zero standard text stored or redistributed (`ADJ-X1-2`, `FQUARRY-REF-264`). | `ADJ-X1-2`, §37 |

Release tags and inspected HEAD revisions are distinct identities even where their root licence digests match
(e.g., `frankensqlite v0.5.1` `545c4ebfd…` vs `17176dfe4`; `frankenscipy v0.5.1` `3056a0dbf…` vs `f16c708bc`).
Derive the checked pin from the actual resolved closure and record each applicable dependency licence digest.
The `franken_networkx` lift, `frankensim`, `franken_accounting` and `franken_mining` rows carry full 40-hex
commits. Their short forms elsewhere in the plan abbreviate these commits, and a lift record or `PlanEvidenceBundle`
stores the full commit (FACT: `franken_networkx` remote-tracking ref log, read 2026-11-28;
`planning/research/R3_frankensim_matdb_and_aggregates_expansion.md:4`; the FrankenSim and FA commits by
`git cat-file -t`, 2026-11-28, §40.1). *Why:* GATE-VERIFY-04 must resolve every pin on a clean host, and an 8-, 9-
or 10-hex prefix is not a durable identity.
Apply the same rule to the M0 FA conformance fixtures and the M1 subprocess spike in `WP-18` (`ADJ-X7-8`), ahead
of M4 book-of-record integration. In the gate test, mutate one actor, access path or exposed artifact at a time
under the same dependency digest, and require each stale or out-of-scope disposition to refuse before use.
Before GATE-LIC-01 closes, BD-016 may run the M0 FA fixtures only as owner-run local deterministic runs, which the
rider default below admits. GATE-LIC-01 (BD-019) then re-checks that FA workflow's actor, access and exposed
artifacts, and a refused or stale disposition withdraws the fixture receipts. *Why:* INV-LIC-1 requires a verified
disposition before use, and ordering the FA pin after the whole M0 ingest gate would serialize two independent
batteries.

**Rider clearance rule (`ADR-LIC-01`, `ADJ-P-9`, `P04-C10`):** Splitting processes, calling an API over HTTP, or
shipping an empty `distribution_targets.toml` (not a project registry; rejected workaround noted in App. H.1) does
not resolve actor, benefit, derivative status, or harness incorporation under lines 18–39. Until the licensor signs
an express written disposition (`OPEN-LIC-1`, deadline M0), `GATE-LIC-01` admits owner-run local deterministic or
scripted evaluations and refuses any Restricted-Party-hosted model evaluation or external harness access
(`FQUARRY-REF-269`, exit 7).

### F.2 Data licence tier matrix and `FMT-NOTICE-1` requirements

Every Appendix E source maps to one `LicenceTier` per `source_id` enforced by `G-DATA-LIC` and `GATE-DATA-01`.
Free download never implies reuse permission, and `.gov` hosting never implies `17 U.S.C. §105` public domain
(`P04-C06`, `P04-C15`). Every ingest captures `terms_url` and `terms_sha256` before first import.

| Tier | Dataset Families (per-source rows: App. E.2–E.5) | Permitted Use & Export Rule | Mandatory Control / `FMT-NOTICE-1` |
|---|---|---|---|
| **`T1PublicDomain`** | Verified U.S. federal works (`17 U.S.C. §105`) and `CC0`: `MSHA`, `USGS`, `EPA`, `Census`, `BLS`, `EIA`, `NTAD` (CC0), `FAF`, `SNBI`, `NHCCI`, `STB` (`PUWS`/`URCS`), `USACE`, `NOAA`, `BLM`, `USAspending`, federal `DOJ`/`FTC` filings. | Redistributable verbatim subject to `ConfidentialityPredicateSet` (strip `FMCSA` PII, preserve `USGS` `"W"` and `CBP`/`QCEW` suppressions, `G-DATA-CONF`). | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; attach typed `LineageRole` edges (`FQUARRY-REF-270`, `ADJ-E1-21`). |
| **`T2OpenAttribution`** | See source terms below | Export with valid notices and grants | `FQUARRY-REF-253` (7) |
| **`T3IsolatedOrFactsOnly`** | (a) State public records without stated open reuse licence (`TxDOT`, `PA DEP`, `VA DMM`, `OK DOM`, `WSDOT`, `ODOT`, `SCDOT`, `Iowa`, `NC`, `MO`, `NY`, `OH`, `MN`, `FL`, `CO`, `AZ`, `UT`, `TCEQ`, `TxGIO`, `WA`/`WI` parcels); (b) copyrighted/internal-use/access-only reports (`CGS MS 52` `"All rights reserved"` E885, `TOARC 2024` `"For internal use only"` E849, `BC Potential` `"Access Only"` E858); (c) private `SEC EDGAR` filings (`10-K/Q/8-K/Ex.95`, Item 1304 property tables & Ex.96, private filer copyright, `P04-C06`, `ADJ-E1-23`); (d) `ATRI`, `LCA`, `PEDP` mirror, `ASTM`/`AASHTO` precision facts; (e) M0–M1 oracle `FMT-GEO-1` (`Transferred`). | **Zero raw redistribution** of PDFs, expressive tables, maps, or bulk filings (`FQUARRY-REF-264`, exit 7). Store raw CAS mirrors privately under `fquarry-mirror`; export only cleared numeric `Claim`s, factual citations with units/dates/support, or anonymized analog parameters (`max_verbatim_bytes` capped). | `IsolationBoundary::{FactsOnlyNoRawExport, SubprocessOnly, OracleLaneTransferred}`; shared SEC Fair Access `≤ 10 req/s` + `User-Agent` across all workers (`E777`, `P04-C09`); `TOARC` & `BC Potential` held citation-only pending `OPEN-DATA-2`. |
| **`T4Banned`** | `OSM` (`landuse=quarry`, roads), `Overture` Base/Buildings/Transportation, `MS USBuildingFootprints` (`ODbL 1.0`, E763, E765); paid commercial decks (`Dodge`, `ConstructConnect`, `Command Alkon`/`Propeller` third-party, `Fastmarkets`, `Regrid`, `AggFlow`, `Bruno`, `JKSimMet`); confidential STB Waybill; DHS HIFLD Secure (DUA-gated, E768); non-public competitor data outside an admitted M4 `DealCleanRoom` (`OPEN-CAP-4`, `ADJ-E1-24`). | **Zero ingest into core or redistributable derived DBs.** Under `ODbL 1.0 §§4.3–4.6`, public use of a Derivative Database — or of a Produced Work made from a Derivative Database even without downloading the DB — triggers share-alike and a machine-readable offer (`P04-C05`). | Hard-refused at constructor (`FQUARRY-REF-251` / `701`, exit 7); clean `T1`/`T2` alternative (`NTAD`/`TIGER`/`3DEP`/`NLCD`/Overture `Places`) emitted in `fix_cmd`. Optional isolated ODbL sidecar gated on `OPEN-DATA-1`. |

`T2OpenAttribution` examples include CA DMR All Mines (CC BY, E881), ON MNR ARA (OGL-ON, E843),
BC NoW PMA and 1930–2019 (OGL-BC, E855–E856), QC SIGÉOM (CC BY 4.0, E851), Canada NPRI
(OGL-Canada, E836), StatCan/NRCan (per-endpoint terms in §E.4, E839–E842), AB Task Force
(OGL-AB, E859), and Overture Places (per-record CDLA-Permissive-2.0, Apache-2.0 or CC0, E765, X2 #17).
Require a deterministic `FMT-NOTICE-1` covering every input in the `LicenceSet` union with attribution,
licence URL and change indication where required. Missing, stale or incomplete notices, including
missing per-record Overture Places licences, refuse under `FQUARRY-REF-253`.

The §38.8 Sentinel-2 proxy has unresolved terms ([U]) and stays `T3IsolatedOrFactsOnly` under §E.1.
Verify the exact release terms before assigning an open tier or using it in a redistributable artifact.

### F.3 Statutory confidentiality, differencing, PII, clean-room and competition-law walls

Information classification, use restrictions (purpose, expiry, licence, onward use), and release authorization
operate as **three separate axes** enforced at fetch, training, and export (`P04-C15`, §33). Confidentiality rules
compose as a canonical **`ConfidentialityPredicateSet`** conjunction (`§38.4`, `ADJ-E1-17`): every applicable
predicate is evaluated concurrently against recipient, purpose and joint release history; joining inputs takes the
commutative set union of predicates; satisfying one predicate never discharges another (e.g., stripping PII from a
`TenantOperatorOnly` export does not authorize public release, and satisfying `CaPrc2207g`'s `≥ 3`-operation floor
does not override `AgencySuppression`); and narrowing a predicate requires an explicit versioned scope/authority
revision. Under ODbL §§4.3–4.6, a public Produced Work carries attribution. Public use from a Derivative Database
also triggers share-alike and a machine-readable offer of the underlying derivative data or applicable alteration
file. Apply §38's artifact-specific grant and review checks together with the following confidentiality controls:

1. **California `PRC §2207(g)` & `§2205` statutory secrecy (`E883`, `P04-C08`, `ADJ-X2-5`).** Production,
   reserves, and depletion data from SMARA annual reports are confidential; statistical releases require `≥ 3`
   **mining operations** (never equated to permits or operators) and must combine a lead agency with `≥ 2` other
   lead agencies whenever publication would permit reasonable inference about an identifiable operation. Because a
   single count floor is defeated by subtraction across nested or paired releases (synthetic counterexample:
   published 3-operation total `90` minus two independently known same-scope operations `35` and `25` recovers
   `30`, `P04-C08`), `G-DATA-CONF` checks complementary totals, sequential snapshots, and derived joins jointly and
   refuses any breach (`FQUARRY-REF-252`, exit 7).
2. **TOARC municipal confidentiality (`E848`, `X2 #15`).** TOARC Table 2 requires `≥ 3` clients with `≥ 2`
   reporting tonnage per lower-tier municipality, otherwise grouping by geographic proximity or historical
   grouping. Stored as its own typed `ConfidentialityPredicateKind::ToarcMunicipal`, separate from California's
   statute, while raw tables remain blocked at `T3` (`OPEN-DATA-2`).
3. **Statistical agency suppression & masking (`E737`, `E800–E801`, `E817`, `E824`, `E840`).** `USGS` `"W"`,
   `NRCan`/`StatCan` `"x"`, `Census CBP` noise/omission, `BLS QCEW` non-disclosed rows (`684/697` county 212312
   cells), and `STB PUWS` three-FSAC / contract-revenue masking stay typed `Absence` / `Redacted` (`FQUARRY-REF-254`);
   reconstructing suppressed cells from complementary margins is refused (`FQUARRY-REF-252`).
4. **Personal contact & parcel PII (`FMCSA`, state parcels).** `ImportQuarantineRegion` drops personal contact
   columns (`FMCSA` Census) and parcel owner names/addresses (`TX StratMap`, `WA 2026`, `WI V12`, `CO`), holding
   raw tokens (`≥ 3` chars) in memory only during parse to run a residual scan over all emitted fields
   (`FQUARRY-REF-265`, exit 7).
5. **Competition-law wall and M&A transaction clean room (`INV-P8`, `NONGOAL-3`, `ADJ-P-8`, `ADJ-X3-3`, `ADJ-X4-5`,
   `ADJ-E1-24`, `P04-C01–C04`, `ADJ-P-10`).** Under Sherman Act §1 (`15 U.S.C. §1`), common software or coordinated
   sensitive-input sharing can mediate concerted conduct even without explicit agreement; DOJ RealPage filings
   (`§§ IV–V`) and the 2024 FTC/DOJ withdrawal of the 2000 collaboration guidelines confirm there is no automatic
   aggregation, age, or neutral-intermediary safe harbor (`P04-C01`). Clayton Act §7 (`15 U.S.C. §18`) market
   screens remain descriptive local product × buyer × path bounds, never legal clearance (`P04-C02`), and
   Robinson–Patman §2(a) (`15 U.S.C. §13`) stays dormant unless real commercial differentiated sales enter future
   scope (`P04-C04`). FrankenAggregates therefore enforces seven hard controls: (i) zero non-public competitor data
   in any store outside an admitted transaction clean room (`FQUARRY-REF-701` verified on upstream and derived
   provenance tags, never field-name scrubbing, `ADJ-P-8`, `NONGOAL-3`); (ii) **one agent-controlled firm per
   operator-benchmark gym run** with frozen synthetic rivals (`ADJ-X3-3`; fictional multi-firm research stays
   isolated in §32's `SyntheticMultiFirmResearch` lane under `ADJ-E1-45`); (iii) `≥ 3` non-own bidders per
   item-letting cell for DOT bid-tab pricing context (`ADJ-X4-5`) plus vertical-integration firewall (`FA-4`);
   (iv) simulated pricing and `Shadow` separated into distinct capabilities (`Shadow` allows retrospective
   own-company analysis only, zero live quote/bid prescriptions, zero cross-tenant model/data reuse, `P04-C03`);
   (v) human publication review for any external artifact (`ADJ-P-8`); (vi) `P04-C01–C04` support **retaining**
   the provisional sixth `NoClaimFlags` field `competition_law_clearance_claim: false` (`ADJ-P-10`; final schema
   lock `OPEN-SURF-1`, §12); and (vii) **`DealCleanRoom` diligence predicate** (`§26.4`, `ADJ-E1-24`, disabled by
   default until counsel disposition `OPEN-CAP-4` at M4): binds transaction ID, authorized source right, permitted
   task, membership approval excluding competitive pricing/planning personnel or agents, independent identity,
   process and storage, reviewed aggregated underwriting outputs only, expiry and disposal/retention rule. Withdrawn
   or expired deals revoke access and bar derivative re-entry; deal closing never merges operating authority before
   the admitted dated control transition. An own invoice or signed supply contract with a counterparty that also
   competes is classified by object and purpose as an own-authorized transaction fact, not automatically barred as a
   rival strategy signal (`ADJ-E1-24`).
6. **Tenant `MVC-2` Shadow wall, `TwinCalibration` compartment & sealed-truth custody (`INV-P1`, `INV-P3`,
   `ADJ-E1-22`).** World kind and confidentiality compartment are separate axes: private operator exports stay under
   `TenantOperatorOnly` isolation, and an admitted tenant-local `TwinCalibration` compartment (`§24.5`, `FP-1`) keeps
   data, fitted parameters, embeddings, seeds and results restricted to that tenant with zero public-generator or
   cross-tenant reuse; held-out selections and world seeds remain confined to `fquarry-sealer` under its own OS user
   (`GATE-SEAL-01`, §32–§33).

### F.4 Compliance verification matrix

| Compliance Domain | Enforcing Guard | Refusal Code(s) | Verification Gate & Planted Negative Control | Cadence |
|---|---|---|---|---|
| `T4Banned` / ODbL / paid series | `G-DATA-LIC` | `FQUARRY-REF-251` (7) | `GATE-DATA-01`: seeded OSM polygon merge and paid-series ingest must refuse | Every run |
| `T2` attribution & grant scope | `G-DATA-LIC` | `FQUARRY-REF-253` (7) | `GATE-DATA-01`: omit `FMT-NOTICE-1` or `Apache-2.0` notice; deny changed recipient on valid notice | Every run |
| `T3` raw export, OS wall & SEC/canary | `G-DATA-LIC`, `G-DATA-MIRROR` | `FQUARRY-REF-264` (7), `255` (5) | `GATE-DATA-01`/`02`: raw `CGS MS 52`/`TOARC` export & agent raw-T3 read fail; SEC `≤10/s`; HTTP 200 canary | Every run / M0 |
| Statutory confidentiality, predicate conjunction & race | `G-DATA-CONF` | `FQUARRY-REF-252` (7) | `GATE-DATA-01`: `90-35-25=30` CA diff, `<3`/`<2` TOARC, concurrent joint-release race (≤1 admitted), `TenantOperatorOnly`+`PiiStripRequired` post-strip hold, `AgencySuppression`+`≥3` hold, order-invariant join (`ADJ-E1-17`) | Every run |
| PII stripping & suppression honesty | `G-DATA-CONF`, `G-DATA-SYNTH` | `FQUARRY-REF-265` (7), `254` (3) | `GATE-DATA-01`: planted FMCSA phone/parcel owner token and zero-coerced `W` cell must refuse | Every run |
| Quarantine conservation & zero stand-ins | `G-DATA-QUAR`, `G-DATA-MIRROR` | `FQUARRY-REF-260` (3), `261`/`267` (8) | `GATE-DATA-01`/`02`/`03`: PA `"Total Recycling Corp"` preserved, 1-row drop refuses, 1-byte tamper/missing CAS refuses | Every run / M0 |
| Typed non-circularity (`KA-AGG-33`) & synthetic partition | `G-DATA-CIRC`, `G-DATA-SYNTH` | `FQUARRY-REF-270` (3), `259` (8) | `GATE-DATA-01`/`03`: USGS↔MSHA overlap, copied reports & full-`Y` score refuse (`270`); witnessed residual `Y−X=Z` & metadata-only join admitted per contract (`KA-AGG-33`, `ADJ-E1-21`); `synthetic: true` refuses (`259`) | Every run / M0 |
| Competition wall (`INV-P8`), `DealCleanRoom` & `TwinCalibration` | `G-DATA-CONF`, `Fence` (§21) | `FQUARRY-REF-701` (7), `460` (7), `462` (7) | `GATE-DATA-01`, §21, §24, §26: rival private quote refuses (`701`); `DealCleanRoom` disabled until `OPEN-CAP-4` and blocks pricing/training/public exports (`462`) while own-invoice passes (`ADJ-E1-24`); `TwinCalibration` blocks cross-tenant/public reuse (`460`, `ADJ-E1-22`) | Every run |
| Franken-suite licence rider (`E591`) | `G-LIC-RIDER` | `FQUARRY-REF-269` (7) | `GATE-LIC-01`: resolved `LICENSE` bytes, Restricted-Party refusal & single-field disposition mutation | Every run / release |

As an additional `GATE-DATA-01` T3 control, resolve the §E.2 New Jersey AG complaint (E791) and require
`FQUARRY-REF-264` on raw export despite the federal documents in its display group.

```PART-REGISTERS
ADR-DATA-01 | Four-tier licence firewall (T1-T4), LicenceSet union and per-record FMT-NOTICE-1 attribution | §38.3
ADR-DATA-02 | Non-agent priority capture, endpoint status, body canaries and shared SEC budget | §38.3
ADR-DATA-03 | Compositional ConfidentialityPredicateSet conjunction, joint-release differencing, PII, clean-room diligence and provenance wall | §38.3
ADR-DATA-04 | Typed LineageRole measurement lineage separating circular estimation from shared structure and witnessed residuals | §38.3
ADR-DATA-05 | Dialect quarantine, row conservation, subtotal and duplicate rules, zero stand-ins | §38.3
ADR-DATA-06 | MVC-0/1/2 validation corpora, synthetic partition and source-specific proxy limits | §38.3
ADR-DATA-07 | Bitemporal first-publication snapshots and revisions for monitor lanes RL-AGG-01..05 | §38.3
ADR-LIC-01 | Workflow-scoped OpenAI/Anthropic suite licence rider gate evaluated from pinned LICENSE SHA-256 | §38.3
INV-DATA-1 | Derived artifacts inherit LicenceSet union and ConfidentialityPredicateSet conjunction; T4Banned is absorbing | §38.5
INV-DATA-2 | Every ConfidentialityPredicateSet rule holds across joint releases, differencing, PII scans and DealCleanRoom walls | §38.5
INV-DATA-3 | Only non-agent fquarry-mirror writes mirrors/snapshots; missing or tampered CAS bytes fail closed | §38.5
INV-DATA-4 | Zero dropped rows and structural subtotal and duplicate preservation under FMT-DIALECT-1 | §38.5
INV-DATA-5 | Promoted validation splits declare purpose/support and prove complete LineageRole-typed ancestor and group closure | §38.5
INV-DATA-6 | Suppressed cells stay typed absences; synthetic and oracle Transferred artifacts fail real gates | §38.5
INV-LIC-1 | Resolved per-target/lift/subprocess LICENSE bytes and signed RiderDisposition verified before use | §38.5
G-DATA-LIC | Blocks T4Banned, raw T3 redistribution, unattributed T2 exports and uncovered source grants | §38.5
G-DATA-CONF | Blocks <3-operation/differencing leaks, TOARC breaches, residual PII, private competitor tags and clean-room escapes | §38.5
G-DATA-MIRROR | Blocks missing or tampered blobs, soft errors, SEC overrun and agent mirror writes | §38.5
G-DATA-QUAR | Blocks unregistered dialects, row-conservation errors and keyword-based subtotal stripping | §38.5
G-DATA-CIRC | Blocks circular or unproved LineageRole validation ancestry and measurement groups | §38.5
G-DATA-SYNTH | Blocks synthetic, analog or oracle-transferred inputs in real gates and coerced absences | §38.5
G-LIC-RIDER | Verifies resolved LICENSE bytes and signed disposition on actual workflows | §38.5
FMT-DATASRC-1 | Versioned DataSourceRecord and MirrorReceipt schema in registries/sources.toml and registries/m0_week1_mirror.toml | §38.4
FMT-CORPUS-1 | Versioned ValidationCorpusManifest crossing ingest closure to main via fquarry-wire | §38.4
FMT-NOTICE-1 | Deterministic per-export NOTICE.txt and record-level JSON attribution bundle for T2 inputs | §38.4
FMT-DIALECT-1 | Registered column, unit, basis, CRS, PII-strip and structural subtotal parse contract | §38.4
FMT-RIDER-1 | Signed RiderDisposition inventory binding pinned LICENSE SHA-256 to cleared workflow actors | §38.4
FQUARRY-REF-251 | Banned source in ingest or derivative, exit 7 | §38.6
FQUARRY-REF-252 | Confidentiality floor or joint-release differencing fails, exit 7 | §38.6
FQUARRY-REF-253 | T2OpenAttribution export missing FMT-NOTICE-1 attribution or terms_sha256, exit 7 | §38.6
FQUARRY-REF-254 | Suppressed (W/x/D) or uncollected cell coerced to numeric zero, exit 3 | §38.6
FQUARRY-REF-255 | Mirror endpoint unavailable, shared SEC rate-limited or failed HTTP 200 body canary, exit 5 | §38.6
FQUARRY-REF-259 | Synthetic, analog or oracle-transferred input in real gate, exit 8 | §38.6
FQUARRY-REF-260 | Inbound external file lacks a registered FMT-DIALECT-1 dialect row, exit 3 | §38.6
FQUARRY-REF-261 | Quarantine loses rows or leaves invalid subtotal or duplicate treatment, exit 8 | §38.6
FQUARRY-REF-264 | Raw bytes or expressive tables exported from T3IsolatedOrFactsOnly source, exit 7 | §38.6
FQUARRY-REF-265 | Residual personal information in quarantine, exit 7 | §38.6
FQUARRY-REF-267 | Registered CAS artifact missing or hash mismatched, exit 8 | §38.6
FQUARRY-REF-269 | Workflow lacks required rider approval under OPEN-LIC-1, exit 7 | §38.6
FQUARRY-REF-270 | Validation ancestry overlaps or is unproved, exit 3 | §38.6
KA-AGG-33 | Typed measurement lineage dispositions and witnessed residual Y = X + Z validation contract | §38.9
GATE-DATA-01 | Registered F.4 licence, confidentiality/conjunction/race, clean-room, raw-T3 wall, PII, quarantine and circularity | §38.9
GATE-DATA-02 | M0 priority mirror attempt receipts, admitted payload checks, coverage split and SEC limit | §38.9
GATE-DATA-03 | M0 exit (WP-08/BD-019): MVC-0 in <=2 ingest crates, zero-drop, FMT-NOTICE-1, typed lineage (KA-AGG-33) | §38.9
GATE-LIC-01 | Resolved per-target LICENSE bytes, signed RiderDisposition and single-field mutation controls | §38.9
KILL-DATA-LIC | Quarantine blocked sources and revoke inadmissible derivatives with audit history | §38.9
KILL-DATA-EROSION | Loss of two core feeds retains immutable archive and retrospective claim status | §38.9
BET-DATA-1 | Compile priority MVC-0 feeds in at most two ingest crates without ODbL taint or native GIS | §38.9
BET-DATA-2 | Non-circular VA/PA/OK returns plus 3DEP/NLCD sustain independent checks as federal feeds churn | §38.9
OPEN-LIC-1 | Obtain licensor decision on Restricted-Party-hosted evaluation (licensor, M0) | §38.10
OPEN-DATA-1 | Classify rights and containment for isolated ODbL sidecar (Owner/Counsel, M1) | §38.10
OPEN-DATA-2 | Verify TOARC and BC Access Only reuse terms (Data Lead, M1) | §38.10
OPEN-DATA-3 | Verify Census, FAF crosswalk and SNBI availability (Data Lead, M1) | §38.10
OPEN-DATA-4 | Verify public barge rates and WCSC origin–destination coverage (Data Lead, M2) | §38.10
OPEN-DATA-5 | Recover blocked or unrendered state feeds (Data Lead, M2) | §38.10
OPEN-DATA-6 | Obtain tenant-scoped grant for read-only private metrology (Owner, M2–M3) | §38.10
```
