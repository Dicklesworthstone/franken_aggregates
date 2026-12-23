## 14. Deposit, geology, rights and reserves state

### 14.1 What it owns and decisions served

**DESIGN** This subsystem owns the physical source domain before fragmentation: mineral rights and leaseholds,
geological horizons, benches, pit facies, optional block overlays, permit envelopes, setbacks, stripping burdens,
and the typed seven-layer reserve bridge linking owned rock to market-absorbable product. A mine planner, regional
geologist or operations VP uses it quarterly and annually to pick the next bench advance, schedule overburden
stripping, decide whether to deepen a pit or pursue an adjacent permit expansion, and track owned-vs-leased reserve
depletion without sterilizing highway-grade stone.

**FACT** U.S. crushed stone is roughly 70% limestone and dolomite, 14% granite, 6% traprock and 3% sandstone or
quartzite (2025 USGS MCS, E394). Major producers report multi-decade headline reserve lives — Vulcan holds 16.6 Bt
of reserves (83% on production-stage properties; 63% owned and 37% leased, E659–E660) and Martin Marietta averages
roughly 85 years at 2025 production (E662) — yet headline years hide permitting, setback, quality and deepening
constraints (E661, E663). **FACT** Vulcan reported $124.6M of FY2025 production-stripping costs included in
inventory produced and $128.6M in royalties (2025 Form 10-K, Item 2 and Note 12, E468, E478, E660, EXT1 P13).
**DERIVATION:** divide by the
company's 226.8 Mst of shipments on the stated perimeter to obtain $0.549/shipped st and $0.567/shipped st,
respectively. The stripping ratio is a shipment-denominator diagnostic. Production unit costing requires matched
produced tons and the proper period. At matched royalty-bearing shipment share `s`, the simplified rate is
$0.567/`s` per royalty-bearing shipped st. `s = .20 / .60` gives $2.835 / $0.945 per st as sensitivity only.
The 37% leased reserve share measures bank stock. Keep royalty minima, credits and contractual charge bases
separate and require matched flows before lease or site calibration. **FACT (fixture)** Deepening from $9.00/st
to $11.50/st (+$2.50/st haul/pumping) plus $25M development over 20 Mst recoverable adds $3.75/st pre-discount
burden (KA-AGG-07, DR1:338). Advancing a
deepening program or sterilizing a DOT-qualified bench changes multi-year
site value by $0.50–$2.50/st PV-equivalent (P01 §2, Table 2).

**FACT** Physical extraction sites and administrative mine IDs are not 1-to-1: in the November 27, 2026 MSHA
snapshot, 1,059/4,334 (24.43%) active or intermittent Stone IDs and 2,963/6,029 (49.15%) SandAndGravel IDs carry
portable-operation flags (E721, E023). Permitting carries material lag and denial risk: North Carolina's DEMLR
mining permit table records 2,424 permits with 743 active, 1,523 released and 8 denied (E916), while California's
CGS Map Sheet 52 (as of 2024-01-01) compares ~8.0 Bt of 50-year demand against ~7.2 Bt of permitted reserves across
24 study areas (E884; cite-only under T3, E885).

### 14.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Bench/face & facies polygons + rights/permit tracks (H-B2-E, ADJ-X5-1) | SURVIVE | Default M0–M1 support (FA-1/3). |
| Block-grid geology as mandatory day-1 substrate (H-B2-B, X5 §4) | KILL | M3 overlay only (`GATE-DEP-02`). |
| 7-layer bridge from a joint feasible schedule (B8 §6.5, ADJ-E1-11) | SURVIVE | Feeds §25 depletion and §26 capex. |
| Admin mine IDs or flat headline years as economic state (H-B6-A, E721, E663) | KILL | Census frame only (§28). |

### 14.3 Decisions

**ADR-DEP-01 · Bench/face and pit-facies support first; block models earn admission at M3.** Model hard-rock
quarries by dated bench polygons, vertical elevations and face domains, and alluvial or glacial sand-and-gravel
pits by depositional facies polygons, carrying lithology, weathering/clay, fracture descriptors, in-situ bank
density basis and sampled test claims on their true sample support. Sparse drill-hole or face assays stay on sample
support; whole-bench projections carry explicit sampling and change-of-support error. Optional 3D block grids map
into benches while conserving extensive bank mass and enter only at M3 when held-out extraction data prove a phase
decision gain after drilling and modelling costs. B2 §6.1, X5 §4, ADJ-X5-1.
*Why:* Bench and facies support keeps advance decisions at the scale justified by the available samples.

**ADR-DEP-02 · Typed seven-layer reserve bridge with explicit `BridgeFormula` and independent depletion tracks.**
Represent mineral state across seven explicit transitions: (1) Owned/Leased Mineral, (2) Geological Resource,
(3) Permitted Reserve, (4) Physically Accessible, (5) Economically Recoverable Feed, (6) Specification-Compliant
Saleable Product, and (7) Market-Absorbable Product (DR1:81–93, E279, B8 §6.5, IW-15). Track mineral title/lease
expiry, royalty terms, permit polygon/depth/rate caps, setbacks, overburden stripping and haul-depth cost curves on
separate masks so no ton is deducted twice. Each transition records its loss-mask or rate provenance and input/output
basis. Preserve independently auditable rights and bank inventories at layers 1–4. Layers 5–7 are conditional
projections of the same dated joint
extraction, processing, qualification and market witness used for §26 capital valuation (ADJ-E1-11, FP-5).
Carry coproducts, co-dependent sites and sources, market/network limits and an enclosure or exactness receipt.
A projection preserves the shared world path and information policy. Classify geology revisions separately
from re-optimization after a demand, route, royalty or operating change. Legacy `BridgeFormula` arithmetic remains
an explicit loss-mask scenario diagnostic: additive fractions use a common opening basis and disjoint masks,
while multiplicative fractions use successive remaining bases. Neither populates layers 5–7 independently.
Layer-5 revisions feed §25 prospective unit-of-production depletion and the scoped §26 impairment trigger.
*Why:* A shared witness preserves blending complements and prevents multiple sites from claiming the same demand.

**DESIGN (ADJ-E1-12).** Admit a lease-rate denominator only on a dated royalty-bearing flow roster matched to
the numerator's perimeter, contract terms and period. Keep mismatched stock/flow ratios as labelled diagnostics.
*Why:* Leased bank reserves supply no identification of the royalty-bearing share of current shipments.

**ADR-DEP-03 · Separate physical site, rights parcel, legal entity and portable `OperationEpisode`.** Bind every
deposit and extraction record to immutable `SiteId`, `LegalEntityId`, `SiteRevisionId` and optional
`OperationEpisodeId` from §28 so a portable crusher spread working sequential hosts never merges two deposits or
double-counts host reserves (E721, X5 §5, ADJ-X6-2). Track owned fee mineral and leased mineral separately by
`TaxPropertyId` (ADJ-X7-9) because royalty cash flow, lease-expiry cutoff and IRC §613 depletion follow legal
property boundaries (§25). Unpermitted adjacent acreage stays an explicit option branch (Layer 1–2 only) until a
dated permit grant promotes it to Layer 3 (E661, B8 §6.5).

### 14.4 Types and interfaces

**DESIGN** Types reside in `fquarry-plant::deposit` (M1) consuming `ClaimRecord`, `Qty`, `SupportSpec`,
`AggTime`, `TemporalStamp` and `Money` from `fquarry-core` (M0, §§8–10, ADJ-P-1). Persisted state objects are
`MineralRightParcel`, `DepositDomainRevision`, `PermitEnvelopeRevision`, `ReserveBridgeSnapshot` and
`StrippingLedgerEntry` in the append-only journal.

**DESIGN (identifier placement).** The bare identifier `DepositDomainId` lives in `fquarry-core::contract`;
`fquarry-plant::deposit` owns the domain revisions and their content. §18.4 persists
`ApprovalRevision.domain_id: Option<DepositDomainId>` in core, and core cannot depend on a domain package (§36).
BD-027.03 (WP-12, M1) adds the identifier, because §18.4's records name it first and BD-030.03 reaches BD-027.03.
The same rule covers the other bare cross-domain ids, each a newtype with identity and canonical encoding only:
- BD-004 (WP-02, M0) adds `RevisionId`, the request identity `OccurrenceId` (§§25.4, 33.4) and the effect keys
  `DomainEffectKey` and `EffectTransitionKey` to `fquarry-core::ids`, `TimeWindow` to `time` and `Pounds` to `units`.
  `fquarry-core::contract` types carry the effect keys and `OccurrenceId`, and BD-008 persists and indexes the effect
  keys in `fquarry-ledger` (§§13.4, 33.4);
- BD-006 (WP-02, M0) adds the §28 identity ids that §14.3 binds, `SiteId`, `LegalEntityId`, `SiteRevisionId` and
  `OperationEpisodeId`. WP-13, WP-14 and the WP-28 obligation pack all use them before §28 has a bead. It also adds
  the references that parallel M1 beads share: `CustodyTransferEventRef`, `SourceEventRef`, `PolicyRef`, `HoldEpoch`,
  `MovementId`, `FeasibleScheduleRef`, `CapacitySlotRef`, `TourCertificateRef`, `ReclaimWitnessRef`,
  `ObligationCaseRef`, `VerifierReceiptId`, `PrincipalRoleRef`, `PartyId` and `QualificationReceiptRef`, with the
  shared closed enum `FreightRole { Principal, Agent }` and the `CarrierRelationship` reference of §§20, 21 and 25,
  and `BasisRef` (§33.4), which its `ActionIntent` carries;
- BD-028 (WP-13, M1) adds the §17.4 custody ids and the opaque references `ApprovalRevisionId`,
  `LotReleaseCertificateRef` and `QualityIncidentRef` to records owned elsewhere;
- BD-036 (WP-16, M1) adds the bare `RegimePathSpecRef` that §§26.4, 27.4, 31.4 and 32.4 carry. BD-051.02 defines the
  `RegimePathSpec` it names (§31.4).

Later beads use these ids and never redefine them.
*Why:* qualification records must name a deposit domain without pulling `fquarry-plant` into core, and each bare
id needs one owner that all of its consumers reach.

```rust
pub enum SourceSupport {
    BenchFace { bench_id: BenchId, elev_band_m: (f64, f64), polygon: GeoPolygonRef },
    PitFacies { facies_id: FaciesId, depth_band_m: (f64, f64), polygon: GeoPolygonRef },
    BlockSet { grid_id: BlockGridId, block_ids: Vec<BlockId>, parent_bench: BenchId },
    InferredSourceDomain { domain_id: DomainId, support_note: SupportSpec },
}
pub enum TenureKind {
    FeeOwned,
    Leased { royalty: UnitRate, min_annual: Money, expires_at: AggTime, assignable: bool },
    OptionToLease { deadline: AggTime, sunk_cost: Money },
}
pub struct MineralRightParcel {
    pub parcel_id: ParcelRightId, pub site_id: SiteId, pub legal_entity_id: LegalEntityId,
    pub tax_property_id: TaxPropertyId, pub tenure: TenureKind, pub boundary: GeoPolygonRef,
    pub max_depth_m: Option<f64>, pub validity: TemporalStamp,
}
pub struct DepositDomainRevision {
    pub domain_id: DepositDomainId, pub site_revision_id: SiteRevisionId, pub support: SourceSupport,
    pub lithology: LithologyClass, pub bank_density_dry: ClaimRecord,
    pub overburden_ratio_cy_per_st: ClaimRecord, pub fracture_and_clay_claims: Vec<ClaimId>,
    pub sample_assay_refs: Vec<ClaimId>, // sample support; projection adds CoS error
    pub remaining_bank_dry_st: ClaimRecord, pub supersedes: Option<RevisionId>,
}
pub enum ReserveLayer {
    OwnedOrLeasedMineral, GeologicalResource, PermittedReserve, PhysicallyAccessible,
    EconomicallyRecoverableFeed, SpecCompliantSaleable, MarketAbsorbable,
}
pub enum BridgeFormula { AdditiveSequential, Multiplicative }
pub struct ReservePriceBasis { // fquarry-core::contract (shared with §§26, 28)
    pub product_category: ProductCategoryId, pub region: RegionId, pub price_per_st: UnitRate,
    pub freight_basis: FreightBasis, pub effective_fy_end: AggTime, pub authority: PriceAuthority,
}
pub enum ReserveRevisionCause { PhysicalResource, RightsOrPermit, JointSchedule }
pub struct JointReserveProjection {
    pub schedule: FeasibleScheduleRef, // same identity as §26 CapitalCandidate
    pub scenario: WorldRef, pub horizon: TimeWindow, pub information: InformationPolicyRef,
    pub sources: Vec<DepositDomainId>, pub coproduct_vector: Vec<ProductProjection>,
    pub network: NetworkRevisionRef,
    pub certification: ProjectionBoundRef, pub revision_cause: ReserveRevisionCause,
}
pub struct RoyaltyBearingFlowBasis {
    pub contract_scope: Vec<ParcelRightId>, pub period: TimeWindow, pub shipments: ClaimId,
    pub royalty_bearing_shipments: ClaimId, pub cash_basis: RoyaltyTermsRef,
}
pub struct ReserveBridgeSnapshot {
    pub snapshot_id: ReserveSnapshotId, pub site_id: SiteId, pub as_of: AggTime,
    pub evidence_cut: EvidenceCutId, pub joint: Option<JointReserveProjection>, // None: layers 1–4 only
    pub price_basis: Vec<ReservePriceBasis>, pub layers: Vec<ReserveLayerEntry>,
    pub owned_vs_leased_split: (Qty, Qty), pub sk1300_summary_review: Option<Sk1300AuditReceiptRef>,
    pub no_claim: NoClaimFlags, // reserve_disclosure_claim = false, geotechnical_signoff = false
}
pub trait DepositService {
    fn project_feed(&self, domain: DepositDomainId, tons_dry: Qty, cut: EvidenceCutId) -> ClaimRecord;
    fn build_reserve_bridge(&self, site: SiteId, req: BridgeRequest) -> Result<ReserveBridgeSnapshot, Refusal>;
    fn match_royalty_basis(&self, expense: ClaimId, basis: RoyaltyBearingFlowBasis) -> Result<UnitRate, Refusal>;
    fn check_sk1300_guard(&self, snap: &ReserveBridgeSnapshot) -> Result<Sk1300AuditReceipt, Refusal>;
}
```

**DESIGN** `ReserveLayerEntry` records opening eligible tons, signed revisions, acquired rights, extracted tons,
divested/expired tons and closing eligible tons on one declared basis (`InSituBankDry`, `RecoverableFeedDry`,
`SaleableDry` or `MarketAbsorbableDry`), with proven/probable transfers conserving the common total and stockpile
inventory carried separately in §17 (B8 §6.5). Extraction precedence graphs tie upper benches, haul ramps,
dewatering sumps and property-line setbacks into Layer 4 (`PhysicallyAccessible`).

### 14.5 Invariants and guards

- **INV-DEP-1 (Independent rights, permit and extraction conservation).** Debit extracted bank dry mass once in
  §15. Each layer reconciles opening + revisions + acquisitions − extraction equivalent − expiries/divestitures
  on its own declared basis. Compute the extraction equivalent by applying the opening-cut layer projection to
  the extracted portion of each still-eligible source parcel. Apply revised masks, yields and demand to the
  remaining parcels and record the resulting difference as a signed revision. Keep §17 custody separate (B8 §6.5).
- **INV-DEP-4 (Common feasible schedule).** Aggregate layers 5–7 from one admitted §26 schedule and one common market
  horizon. Keep layer 5 on feed basis and layers 6–7 on coproduct basis. Shared caps apply across sites,
  routes and years. A rights-only snapshot exposes higher layers as absent, with the missing predicate.
- **G-DEP-2 (Joint witness and calibration basis).** Refuse absent or mismatched schedules when projecting layers
  5–7 (`FQUARRY-REF-803`) and mismatched or non-flow royalty denominators (`FQUARRY-REF-804`).
- **INV-DEP-2 (Support-honest geology).** Sample-level assays retain sample support; projecting a sample onto a
  bench or facies domain attaches change-of-support uncertainty and never promotes `Inferred` rock into
  `PermittedReserve` or `SpecCompliantSaleable` without dated permit and §18 qualification evidence (INV-P2, B2 §6.1).
- **INV-DEP-3 (Legal boundaries are hard constraints).** Unpermitted acreage, expired leaseholds, depth ceilings
  and statutory/zoning setbacks are hard admissibility masks in extraction and reserve bridges, never soft penalties
  (INV-P6, E661).
- **G-HALL-4-AGG (S-K 1300 aggregates reserve guard).** Replaces `franken_mining`'s metal cut-off-grade guard
  (`E232–E233`). Refuses any reserve summary table unless it specifies: (1) specification basis per product category,
  (2) fiscal-year-end regional/divisional `ReservePriceBasis` with freight basis (`17 CFR §229.1302(e)(4)`, E668,
  E487, E658), (3) owned-vs-leased split (E660), (4) the 10% individual-property summary materiality check
  (`§229.1303(b)(3)`, E666–E667), and (5) `NoClaimFlags` with `reserve_disclosure_claim = false` (IW-15, B8 §6.5).
  Bind the check to the same registrant, fiscal year-end and qualified-person summary. Evaluate separate company
  denominators for combined measured-and-indicated resources and combined reserves. A site-only snapshot has
  unknown materiality when that perimeter is absent. Regional and freight bases are program audit fields.
- **G-DEP-1 (Extraction admissibility guard).** Verifies active `MineralRightParcel`, valid `PermitEnvelopeRevision`
  covering polygon and depth, satisfied bench precedence, and `OperationEpisodeId` linkage before admitting any
  extraction event into §15.

### 14.6 Refusals

Recovery argv in §§14–18 uses authorized values from the failed request or cut. For missing values or scope,
return the applicable `robot-docs verb <command-path>` help and name the missing evidence (§34.5).

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-110 | 3 | No `BridgeFormula`, double cut or mixed basis |
| FQUARRY-REF-111 | 3 | `G-HALL-4-AGG` lacks spec, price or 10% check |
| FQUARRY-REF-801 | 3 | Extraction hits permit, depth, setback/lease |
| FQUARRY-REF-802 | 4 | Block claim from bench without block model/CoS |
| FQUARRY-REF-803 | 4 | Missing/mismatched joint schedule for layers 5–7 |
| FQUARRY-REF-804 | 3 | Royalty numerator lacks compatible royalty-bearing flow basis |

Scoped recovery commands

- FQUARRY-REF-110
  `fquarry robot-docs verb deposit build-bridge`
- FQUARRY-REF-111
  `fquarry deposit check-sk1300 --snapshot ID`
- FQUARRY-REF-801
  `fquarry deposit inspect-rights --site ID --as-of TIME`
- FQUARRY-REF-802
  `fquarry deposit project-feed --domain ID --tons-dry QTY --cut DIGEST`

- FQUARRY-REF-803
  `fquarry deposit build-bridge --site ID --price-basis ID`
- FQUARRY-REF-804
  `fquarry robot-docs verb deposit check-royalty-basis`

### 14.7 Verbs

```text
fquarry deposit inspect-rights --site ID --as-of TIME --json
fquarry deposit project-feed --domain ID --tons-dry QTY --cut DIGEST --json
fquarry deposit build-bridge --site ID --price-basis ID [--schedule ID] --json
fquarry deposit check-royalty-basis --expense CLAIM --flow-basis ID --json
fquarry deposit check-sk1300 --snapshot ID --json
fquarry deposit plan-advance --site ID --horizon QUARTERS --mandate ID --json
```

**DESIGN** Every envelope returns the active `SiteRevisionId`, `EvidenceCutId`, joint projection status,
owned/leased split, active bottleneck layer (1–7), `NoClaimFlags` and scoped `next_actions` (e.g., request core
drilling, permit-option valuation in §26, or §18 lab assay). In `Sim`, agents may advance benches and record
stripping within permitted masks under a mandate; `Replay` projects historical cuts; `Shadow` inspects tenant
geological/permit maps read-only and keeps draft advance plans private; `Reality` emits public support-bounded
prior ranges only (e.g., state permit acreage or CGS regional balances) with zero site-reserve disclosure claims.

### 14.8 Gates and kills

- **TARGET · GATE-DEP-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-030`; `ADJ-R1-2/3`).** M0 verifies
  bit-identical known answers and mass-closure controls on x86_64/arm64; M1 verifies deposit and rights
  predicates on the normal `fquarry-plant` path (each stage closes only on verifier `GateVerdict::Pass`;
  `date moves`, no narrowing fallback, §§45.1, 45.3):
  - **Legacy scenario arithmetic** (`DR1:89`, B5 Test 4): from 255.0 Mst gross in-place with loss fractions
    10%, 8%, 5%, 4%, 3%, `BridgeFormula::AdditiveSequential` yields exactly `255.0 × 0.70 = 178.50 Mst` and
    `BridgeFormula::Multiplicative` yields `255.0 × 0.90 × 0.92 × 0.95 × 0.96 × 0.97 = 186.7828896 Mst`
    (`186.78 Mst`, `73.25%`). Omitting `formula` or reapplying a consumed mask triggers `FQUARRY-REF-110`.
  - **KA-AGG-21** (synthetic joint bridge, ADJ-E1-11). Equal 50 dry st sources at 5% and 20% C117 fines
    each miss a 10–15% band. A 100 dry st blend measures 12.5% in the stipulated extensive-law fixture.
    With one 100 dry st market cap, two otherwise qualified sites offering 100 dry st each absorb at most
    100 dry st in total. Removing the complement eliminates that blend's 100 dry st yield. Raising an admitted
    royalty by $1/dry st eliminates a projected 100 dry st feed tranche at $0.50/dry st incremental margin
    without changing its 100 bank dry st. Reconcile acquired/divested rights once on the same horizon and
    require the §26 schedule identity to match. M0 replays the fixture. M1 verifies the shared witness type
    on the normal path, before the full capital evaluator is available.
  - **Royalty basis control:** `128.6 / 226.8 = 643/1134 USD/shipped st` on the stated FY2025 basis. Mutate
    the matched flow share to 37% leased reserves and require refusal. Preserve the stated rounded sensitivities.
  - **Layer projection fixture:** extract 10 dry st from 100 bank dry st with opening saleable yield 80%. Debit
    10 bank dry st and 8 saleable-equivalent dry st. Revise the remaining yield to 70% and verify that closing
    saleable-equivalent mass is `80 − 8 − 9 = 63 dry st`, with §17 custody accounted for independently.
  - **KA-AGG-07** (`DR1:338`, ADJ-X2-3): deepening from `$9.00/st` to `$11.50/st` (`+$2.50/st` haul/pumping)
    plus `$25M / 20 Mst` development (`$1.25/st`) yields exactly `$3.75/st` pre-discount burden; mutate
    recoverable tonnage and verify exact response.
  - **G-HALL-4-AGG & rights fixtures:** missing FY-end price basis or spec basis fires `FQUARRY-REF-111`; crossing
    setback or expired lease fires `FQUARRY-REF-801`. Exact bank debits and custody quanta close independently.
- **TARGET · GATE-DEP-02 (M3 capability `WP-25/BD-046`; kill `KILL-DEP-BLOCK`).** Compare face/facies-only
  support against a candidate 3D block realization on held-out bench/facies data through the same extraction
  planner. Admit the overlay only on a pre-registered gain in net value or rejection robustness after drilling
  and modelling costs (`GateVerdict::Pass`; capability failure keeps M3 exit intact, `ADJ-R1-2/3`, B2 §6.7).
- **KILL-DEP-BLOCK.** If `GATE-DEP-02` fails or drilling/assay density does not support sub-bench variance, keep
  `BenchFace` / `PitFacies` as sole production support and refuse selective block claims (`FQUARRY-REF-802`).

### 14.9 OPEN

| ID | Owner | Due | Fail-closed default |
|---|---|---|---|
| OPEN-DEP-1 | Geology lead | M2 | Core-to-bench CoS stays wide prior band; selective block claims refused. |
| OPEN-DEP-2 | Permitting lead | M2 | Unpermitted acreage barred from Layer 3; permit priors carry ±20% bias band. |

### 14.10 What it does not claim

This subsystem does not emit SEC S-K 1300 disclosures, Qualified Person Technical Report Summaries, legal title
opinions, or geotechnical slope-stability sign-offs (`reserve_disclosure_claim = false`, `geotechnical_signoff =
false`, NONGOAL-6). Public reserve numbers or regional demand-vs-supply reports never certify site-level reserves
or dated market-absorbable life.

## 15. Drill, blast and extraction

### 15.1 What it owns and decisions served

**DESIGN** This subsystem owns the transition from in-situ bank rock or alluvial deposit (§14) into run-of-mine
(ROM) muckpiles and pit-haul feed delivered to the primary crusher or wash hopper (§16). It governs overburden
stripping execution, drill-pattern and delay-timing design, regulatory vibration/airblast/flyrock screening,
post-blast fragmentation distributions (including oversize boulder rehandling and fines generation), bench
extraction events, dilution tracking, and the creation of traceable ROM `MaterialParcel`s. A quarry superintendent,
blasting engineer or pit foreman uses it weekly to size shots and delay decks, daily to blend faces into the
primary jaw, and quarterly to separate development from production stripping without blowing community PPV limits
or starving the primary crusher.

**FACT** Blasting couples upstream drill-and-blast spend directly to downstream crushing, hammering and fines
yield: widening a drill pattern lowers drilling and explosives cost but increases secondary hydraulic-hammering,
loading and primary-crushing cost (Metso CSH5 Table 1, E637). In the Pennsylvania DEP 2025 industrial-minerals
dataset (`n = 139` hard-rock/limestone mines), reported annual explosives intensity spans `p25 / p50 / p75 =
0.517 / 0.650 / 0.924 lb/st` of reported annual production (B5 §0, ADJ-X5-6). Because that ratio divides annual
explosives by annual reported production rather than shot-by-shot blasted tons, it serves strictly as a weak
conditional prior for `Analog-Limestone-01`, never as a site-calibrated powder factor (ADJ-X2-2, ADJ-X5-6).

**FACT** Federal surface coal mining rules supply a synthetic reference instrument (`30 CFR §816.67`, E607–E610):
PPV caps `1.25 / 1.00 / 0.75 in/s` (`0–300 / 301–5,000 / >5,000 ft`), scaled-distance `Ds = 50 / 55 / 65` with
`W = (D / Ds)²` over any rolling 8-ms period, airblast `134 / 133 / 129 dB` peak (`0.1 / 2 / 6 Hz` flat)
or `105 dBC` slow, and separate flyrock limits for receptor half-distance, the permit boundary and the controlled
area. Part 816 governs surface coal mining
and supplies no default obligation for non-coal aggregate quarries; broad state/local adoption remains `[U]`.
**DESIGN** Actual quarry applicability requires a dated jurisdictional or permit instrument under §23.

**FACT** Across
12 limestone-quarry blasts, uncalibrated Kuz–Ram over-predicted median fragment size `X50` by `32.6–39.9%` versus
WipFrag image analysis and required recalibrating the rock-mass factor from `0.06` to `0.0383`, while optical image
analysis itself systematically censors fine fractions (Tosun et al. 2014, E612–E613, X5 audit #14). Kuz–Ram's
systematic under-prediction of fines (`E616 [U]`), the Swebrec three-parameter tail extension (`E617 [U]`), USBM
RI 8507 damage thresholds (`E611 [U]`) and vendor secondary-breakage ROI claims (`E706 [U]`) are treated as
unverified model families or excluded vendor marketing, never default site inputs.

### 15.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Post-blast ROM + Swebrec + hidden rock factor (B2, ADJ-X5-6) | SURVIVE | Default ROM handoff; fines sample req. |
| Uncalibrated Kuz–Ram as transferable predictor (Tosun 2014, E612–E616) | KILL | Sealed generator family only. |
| Dated instrument limits on vibration, airblast and flyrock (ADJ-X5-6) | SURVIVE | Hard filter; never priced. |
| Facies ROM sampling for unblasted S&G pits (B2 §6.2, FA-3) | SURVIVE | Direct dragline/dredge branch (M3). |

### 15.3 Decisions

**ADR-BLAST-01 · Start plant intake from a post-fragmentation ROM parcel; keep rock factor unobserved.** Model the
interface between extraction and the plant (§16) as a conserved ROM `MaterialParcel` carrying a size-class dry mass
histogram, moisture, oversize-boulder share, and extraction cost receipt. Fit a bounded Swebrec curve only to
independently sampled size fractions, and treat the Kuz–Ram rock factor `A` (`E615`) as deposit-dependent and
unobserved until paired shot logs and sieved samples exist. Optical muckpile images alone cannot identify the
minus-75 µm or minus-4.75 mm fines tail; any image-derived ROM distribution must carry an explicit coarse-censoring
flag and an independently sampled fines tail before entering plant or wash-pond decisions. B2 §6.2, ADJ-X5-6.

**ADR-BLAST-02 · Bind the adopted rule and its evidence before evaluating blast limits.** The dated §23 instrument
selects a typed `BlastRuleMethod` and its authorized alternatives (ADJ-E1-04). Bind the timing/charge record
and interval uncertainty to a derived window maximum under that method. Match each airblast limit to its cutoff,
weighting, response, calibration and any required approval. Preserve PPV and frequency per axis. Check the three
applicable flyrock geometries independently, plus the §14 masks and Part 56 bench-readiness checks
(30 CFR §§56.9300, 56.23000, E605). Keep measured results, predictions and governing criteria separate.
For Sim cost comparisons, charge-window limits and total powder factor are distinct controls. Cost and
fragmentation responses are conditional on the admitted timing, decking and pattern model (X5 §3.5).
*Why:* The selected instrument determines which evidence can support compliance screening and which alternative
method is authorized.

**ADR-BLAST-03 · Record extraction, dilution, oversize rehandle and `stripping_phase_tag` in one ledger.** Every
shot or pit-excavation event debits each contributing deposit revision once and splits material
into plant-ready ROM, oversize requiring hydraulic-breaker rehandling, and waste/overburden sent to a named spoil
or reclamation sink, and tags stripping activity as `DevelopmentStripping` or `ProductionStripping` (`ASC 930`,
KAT-AGG-05, B8, ADJ-X5-7). Dilution from weathered caprock or clay seams is logged explicitly as a separate origin
stream inside the ROM parcel so downstream wash-pond loading (§16) and clay-cleanliness checks (§18) see the true
entrained fines.
*Why:* one debit per contributing revision keeps extraction, rehandle and spoil from double-counting the deposit, and
visible dilution keeps wash and clay checks on real fines.

### 15.4 Types and interfaces

**DESIGN** Lives in `fquarry-plant::blast` (M1), sharing `SourceSupport`, `DepositDomainId` (§14), `SiteRevisionId`
and `OperationEpisodeId` (§28), placing `StrippingPhaseTag` in `fquarry-core::contract` (§16.4), and emitting
`MaterialParcel`s consumed by §16 and persisted in §17. Persisted records are `BlastDesignProposal`,
`BlastLimitCertificate`, `ExtractionEvent` and `StrippingEvent`. `WaterQuanta` lives in `fquarry-plant::blast` with
`WaterMovementCredit` (BD-030.02), and its quantum must equal the `CustodyMass.quantum` of the custody record it
credits. *Why:* a water credit and the custody water term then compare as integers, without rounding.

```rust
pub struct BlastReceptor {
    pub receptor_id: ReceptorId, pub location: GeoPointRef, pub distance_ft: f64, pub kind: ReceptorKind,
}
pub enum BlastRuleMethod {
    ScaledDistance { criterion: ScaledDistanceCriterionRef, window: ChargeWindowRuleRef },
    MeasuredPpv { limits: AxisPpvCriteriaRef },
    FrequencyCriterion { limits: FrequencyCriteriaRef },
    AuthorizedAlternative { base: InstrumentMethodRef, model: PpvAttenuationId, approval: MethodAuthorizationRef },
}
pub struct ChargeWindowCertificate {
    pub timing_charge_record: TimingChargeRecordRef, pub timing_uncertainty: UncertaintySpecRef,
    pub method: ChargeWindowRuleRef, pub upper_max_charge: Qty, pub witness_window: TimeWindow,
    pub calculation: ProofRef,
}
pub struct AirblastMeasurementBasis {
    pub low_frequency_cutoff_hz: ExactRatio, pub weighting: AcousticWeighting,
    pub response: InstrumentResponse, pub calibration: CalibrationRef,
}
pub struct AxisVibrationEvidence {
    pub axis: VibrationAxis, pub peak_velocity: ClaimRecord, pub frequency: MeasuredOrAbsent<ClaimId>,
    pub trace: InstrumentTraceRef, pub calibration: CalibrationRef,
}
pub struct BlastLimitCertificate {
    pub instrument: InstrumentRevisionId, pub method: BlastRuleMethod, pub cut: EvidenceCutId,
    pub validity: TemporalStamp, pub source: DepositDomainId, pub episode: Option<OperationEpisodeId>,
    pub charge_window: Option<ChargeWindowCertificate>, pub receptors: Vec<ReceptorLimitCheck>,
    pub controlled_area: GeoPolygonRef, pub permit_boundary: GeoPolygonRef, pub flyrock: FlyrockDisposition,
    pub method_authorization: Option<MethodAuthorizationRef>, pub no_claim: NoClaimFlags,
}
pub struct FlyrockDisposition {
    pub footprint: OperationalFootprintRef, pub receptor_half_distance: LimitDisposition,
    pub permit_boundary: LimitDisposition, pub controlled_area: LimitDisposition,
}
pub struct ReceptorLimitCheck {
    pub receptor: ReceptorId, pub vibration_axes: Vec<AxisVibrationEvidence>,
    pub airblast_basis: AirblastMeasurementBasis, pub airblast_result: Option<ClaimId>,
    pub prediction: Option<PhysicalBoundRef>, pub criterion: InstrumentCriterionRef,
    pub result: LimitDisposition,
}
pub struct BlastDesignProposal {
    pub shot_id: ShotId, pub domain_id: DepositDomainId, pub site_revision_id: SiteRevisionId,
    pub episode_id: Option<OperationEpisodeId>, pub timing_charge_record: TimingChargeRecordRef,
    pub receptors: Vec<BlastReceptor>, pub instrument: InstrumentRevisionId,
    pub controlled_area: GeoPolygonRef, pub predicted_footprint: Option<GeoPolygonRef>,
}
pub enum StrippingPhaseTag { DevelopmentStripping, ProductionStripping, ReclamationRehandle }
pub enum FragmentationEvidence {
    SievedBulkSample { sample_id: SampleId, fines_tested: bool },
    OpticalWithFinesSample { image_id: ImageId, fines_sample_id: SampleId, cutoff_mm: f64 },
    OpticalOnlyCensored { image_id: ImageId, cutoff_mm: f64 }, // refused for fines-sensitive use
    FaciesPriorOnly { domain_id: DepositDomainId },
}
pub struct ExtractionEvent {
    pub event_id: ExtractionEventId, pub effect_key: DomainEffectKey, pub expected_site_head: JournalDigest,
    pub shot_id: Option<ShotId>, pub occurred_at: AggTime, pub source_debits: Vec<ExtractionSourceDebit>,
    pub rom_parcel_id: ParcelId, pub oversize_parcel_id: Option<ParcelId>,
    pub waste_spoil_parcel_id: Option<ParcelId>, pub water_movements: Vec<WaterMovementCredit>,
    pub rom_psd_evidence: FragmentationEvidence, pub stripping_phase_tag: StrippingPhaseTag,
    pub direct_drill_blast_cost: Money, pub oversize_hammer_hours: ClaimRecord,
    pub no_claim: NoClaimFlags, // geotechnical_signoff = false, regulatory_compliance_claim = false
}
pub enum ExtractionMaterialRole { HostRock, ClayDilution, Overburden }
pub struct ExtractionSourceDebit {
    pub domain_id: DepositDomainId, pub expected_revision: RevisionId,
    pub exact_debit: CustodyMass, pub material_role: ExtractionMaterialRole,
}
pub struct WaterQuanta { // exact water count on the quantum of the matching §17.4 CustodyMass
    pub quantum: MassQuantumSpecId, pub water: u128,
}
pub struct WaterMovementCredit {
    pub movement: MovementId, pub sink_or_node: CustodyNodeId, pub exact_water: WaterQuanta,
}
pub trait ExtractionService {
    fn check_blast_limits(&self, prop: &BlastDesignProposal) -> Result<BlastLimitCertificate, Refusal>;
    fn record_extraction(&self, ev: ExtractionEvent, cut: EvidenceCutId) -> Result<ParcelId, Refusal>;
}
```

The governing instrument identifies the required method and observations for each receptor. A certified rolling
maximum covers every window consistent with the timing record and its admitted uncertainty. A measured trace
may support a dated assessment when the instrument permits it. Prospective upper bounds have their own support
and use. Preserve separate readiness dispositions when measured evidence is still pending.

Resolve `expected_site_head` against §33's prepared effect and §13's commit fence. Per-domain expected
revisions stay on the debit roster. A water-only credit links a unique movement, measured water and its
named receiving node. Reconcile that credit against the complete source water and parcel destinations
under the same effect before publication. A retry reuses the original effect and occurrence identity.

### 15.5 Invariants and guards

- **INV-BLAST-1 (Strict extraction mass balance).** Sum the unique source debits by dry solids and water, and
  balance each sum against ROM, oversize and spoil plus any named water-only movement under INV-P9. A clay role
  tags a subset of bank dry mass or a separately debited source. Verify all source revisions and §14 masks, then
  commit all debits and parcel credits atomically under one domain effect key (§33, ADJ-X8-1).
- **INV-BLAST-2 (Hard vibration, airblast and flyrock envelope).** A Sim effect requires every applicable hard
  limit to pass under the dated method, on the exact proposal and evidence cut (INV-P6). Curves/trace results
  require their own use-specific support. A fitted curve carries zero method authorization.
- **INV-BLAST-3 (Fines-tail honesty).** Optical-only fragmentation (`OpticalOnlyCensored`) never substitutes for
  an independently sampled minus-75 µm or minus-4.75 mm fines distribution in plant slate, wash-pond or spec
  decisions (B2 §6.2, E612–E617).
- **G-BLAST-1 (Dated instrument and readiness).** Verify §14/§23 scope and time, the selected method and approval,
  requisite per-axis PPV/frequency, method-compatible airblast and each applicable flyrock geometry. A mismatched
  basis or an unsupported limit yields no positive assessment (`FQUARRY-REF-815` / `818`).
  The coal reference is synthetic only.
- **G-BLAST-2 (Image-censoring fines guard).** Inspects `FragmentationEvidence` before ROM parcels feed T1
  crushing, wash-plant pond sizing (§16) or cleanliness checks (§18); refuses censored-only tails and names the
  required sieve/washed-fines sample in `next_actions`.

### 15.6 Refusals

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-815 | 7 | Shot exceeds PPV, `W=(D/Ds)²`, airblast/flyrock |
| FQUARRY-REF-816 | 4 | Image-only ROM lacks fines sample or out of box |
| FQUARRY-REF-817 | 6 | Bench precedence, double debit or stale head |
| FQUARRY-REF-818 | 4 | Missing timing, matching measurement basis or method authorization |

Scoped recovery commands

- FQUARRY-REF-815
  `fquarry blast check-limits --proposal ID --explain`
- FQUARRY-REF-816
  `fquarry extract sample-fines --parcel ID --method METHOD --expect-head DIGEST --mandate ID`
- FQUARRY-REF-817
  `fquarry deposit inspect-rights --site ID --as-of TIME`

- FQUARRY-REF-818
  `fquarry blast check-limits --proposal ID --explain`

### 15.7 Verbs

```text
fquarry blast design --domain ID --timing-record ID --instrument ID --json
fquarry blast check-limits --proposal ID --explain --json
fquarry extract record-shot --proposal ID --expect-head DIGEST --mandate ID --json
fquarry extract record-strip --domain ID --volume-bcy QTY --phase dev|prod|reclaim --mandate ID --json
fquarry extract sample-fines --parcel ID --method C117|C136 --expect-head DIGEST --mandate ID --json
fquarry extract load-rom --parcel ID --target-hopper ID --tons-dry QTY --mandate ID --json
```

**DESIGN** Envelopes return the `BlastLimitCertificate` (per-receptor method, evidence basis and disposition),
`FragmentationEvidence` status, ROM `ParcelId`, oversize/waste splits, `stripping_phase_tag` and `next_actions`
(e.g., obtain compatible monitoring evidence, instrument approval or a bulk fines sieve sample). In `Sim`, agents
record shots, stripping and ROM transfers under a mandate. A Sim fines request uses the required method,
parcel revision, authorized budget and current head through §33. An exact retry preserves the original
sample and debit. When purchase is unavailable, return the evidence requirement. `Replay` replays historical
extraction events. `Shadow`
ingests read-only shot logs, drill/explosive tickets and seismograph CSVs without authorizing shots; `Reality`
exposes only public priors (e.g., PA DEP explosives distribution, never site blast designs).

### 15.8 Gates and kills

- **TARGET · GATE-BLAST-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-030`; kill `KILL-BLAST-FRAG`).** M0
  verifies deterministic instrument and extraction controls. M1 runs the typed method and fragmentation challenge
  on the normal path. Either stage requires independent `GateVerdict::Pass` (`date moves`, §§45.1, 45.3).
  The empirical facies containment rule has its own M2 trigger. Fixtures:
  1. *Reference instrument (30 CFR §816.67) boundary tests:* at `D = 250 ft` (`Ds = 50`), `W = 25.0 lb` passes and
     `W = 25.1 lb` triggers `FQUARRY-REF-815` (exit 7); at `D = 550 ft` (`Ds = 55`), `W = 100.0 lb` passes and
     `100.1 lb` refuses; at `D = 6,500 ft` (`Ds = 65`), `W = 10,000 lb` passes and `10,001 lb` refuses; airblast
     `135 dB` at 0.1 Hz and flyrock exceeding `0.5 × D_dwelling` both trigger `FQUARRY-REF-815`.
  2. **KA-AGG-16** (synthetic record, ADJ-E1-04): each of two readings is 60% of the fixture limit.
     At a 4 ms separation their common rolling 8 ms maximum is 120% and fails. A separated, fully witnessed
     pair passes at 60%. Mutate interval uncertainty across the shared-window boundary and require the upper
     witness. Equal dB values on flat peak and dBC slow bases are incomparable. An unapproved fitted curve
     cannot replace the registered criterion. A controlled-area protrusion fails despite passing the other two
     flyrock checks. Include wrong-date/wrong-instrument refusals and a correctly authorized alternative.
     Codes (G-BLAST-1): an exceeded limit, including the 120% window and the protrusion, is `FQUARRY-REF-815`
     (exit 7); a missing timing record, unmatched measurement basis, unapproved curve or wrong-date or
     wrong-instrument revision is `FQUARRY-REF-818` (exit 4).
  3. *Same-median / different-fines challenge pair* (B2 §6.2): two ROM parcels with identical `X50 = 180 mm` but
     `4%` vs `14%` minus-4.75 mm fines must yield distinct primary-scalping, screening and wash-pond outcomes;
     submitting `OpticalOnlyCensored` without a fines sample triggers `FQUARRY-REF-816`.
  4. *Extraction conservation & retry:* a synthetic event debits 100 bank dry st including 5 dry st of clay and
     credits 90 dry st ROM, 8 dry st oversize and 2 dry st spoil. Balance source and destination water separately.
     Move the clay to a second domain and require its debit in the same commit. Refuse a stale second revision
     before any debit and replay an exact retry under `effect_key` without another debit (§13). Verify the
     tagged PA prior (`KA-AGG-07` deepening burden is verified in `GATE-DEP-01` §14.8). A commit that omits the
     second domain's debit refuses with `FQUARRY-REF-117` (exit 3, unclosed mass under INV-BLAST-1), and the
     stale second revision with `FQUARRY-REF-817` (exit 6).
- **KILL-BLAST-FRAG.** If calibrated Swebrec/Kuz–Ram fragmentation models fail to beat empirical facies ROM priors
  on held-out primary-crusher throughput, oversize rehandle and fines yield in M2 shadow/sealed tests, retire
  parametric blast-to-PSD prediction to an optional stress generator and keep empirical facies ROM envelopes plus
  costed trial-shot measurement purchase (`H-B2-D`).

### 15.9 OPEN

| ID | Owner | Due | Fail-closed default |
|---|---|---|---|
| OPEN-BLAST-1 | Mining lead | M2 | Unknown instrument or site evidence holds affected real-site decisions. |
| OPEN-BLAST-2 | Plant lead | M2 | Powder-factor→fines stays prior range; image-only ROM refused for fines. |

### 15.10 What it does not claim

This subsystem does not produce certified blast plans, blaster-in-charge sign-offs, seismograph compliance filings,
or geotechnical bench-stability certifications (`geotechnical_signoff = false`, `regulatory_compliance_claim =
false`, `execution_authorized = false`). PA DEP annual explosives ratios are weak conditional priors, never
site-calibrated shot recipes.

## 16. The plant: crushing, screening, washing, co-product slates and fidelity tiers

### 16.1 What it owns and decisions served

**DESIGN** This subsystem owns the transformation of ROM feed (§15) into coupled co-product streams, rejects,
fines slurries and resource draw across crushing, scalping, screening, VSI shaping and washing circuits, together
with the campaign LP that prices constrained plant hours and co-product imbalances. A plant manager, regional ops
VP or commercial desk uses it daily to pick closed-side settings (CSS), screen deck setups, VSI/re-crushing runs
and wash recipes; weekly to schedule multi-window campaigns against stockpile cover (§17), maintenance windows
(§19) and demand caps (§21); and seasonally to build winter stock without choking fines ponds or piling up
unsaleable screenings.

**FACT** Crushing and screening never make one SKU at a time: every setting emits a coupled co-product vector
(DR1:111–118, E273 reports an illustrative 1.0 Mst feed, with 33% DOT coarse, 22% intermediate,
21% manufactured sand, 19% base/screenings and 5% labelled “moisture/loss”). Treat it as an ambiguous reported
example. Admission requires separately closed dry solids and water with named destinations.
FHWA's historical guideline estimates at least 159 Mt (175 Mst) of U.S. quarry by-products annually (E647).
Martin Marietta's FY2025 period-end $487M excess/obsolete allowance is 35.3% of $1,378M gross finished goods.
The $2.45/st stock-to-annual-flow ratio (P01 §2 Table 1) is a diagnostic. Obtain matched disposal flow and cost
before selecting a recurring marginal disposal rate. **FACT (fixture)** Processing
140k st extra feed into 100k st premium (+$12/st = $1.20M), 35k st fines and 5k st loss cuts net value to $1.13M
at $2/st carry or $0.92M at $8/st disposal (KA-AGG-02, DR1:333); upgrading a primary crusher 600→750 tph
(+150 tph for $2.0M) behind a 520 tph screen on a 500 tph line adds ≤20 tph (36,000 st/yr over 1,800 h/yr,
KA-AGG-05, DR1:336); a 400k st / 8-mo peak project (80k/mo peak vs 40k/mo spare, $8/st = $3.20M) less $0.90M
second shift, $0.60M staging/WC and 20% × $0.40M delay ($1.58M cost) nets $1.62M (KA-AGG-04, DR1:335).
The 80k st/month peak lasts three months. Product mix and fines monetization are worth $0.25–$1.80/st
($0.5–$3.6M/yr at a 2.0 Mst/yr FA-1 site; P01 Table 2).

**FACT** Yield and availability value depends sharply on bottleneck regime: on a $22/st ASP, $11.33/st cash-gross-
profit U.S. metro quarry, +1% plant-limited yield adds ~$0.225/st (+2.0% CGP) and +1 pp availability (75%→76%)
adds ~$0.227/st (+2.0% CGP) — qualifying Metso CSH5 §6's thin-margin +5.2% / +4.3% headline multipliers (E630–E631,
P01-C02) — while in market-limited periods extra runtime earns zero revenue and saves only ~$0.07–$0.08/st in feed
or overtime. **FACT** OEM physics confirm stage- and moisture-sensitive slates: typical `F80/P80` reduction ratios
are jaw 3–5, gyratory 6–8, secondary cone 3–4, tertiary cone 2–3.5, VSI 1.5–2 rock-on-rock (E618–E619); Metso scopes
cone feed guidance by application. CSH5's named example recommends 0% −5 mm and ≤3% moisture (E620,
EXT1 P02). CSH5 documents 4–16 mm granite flakiness jumping from 14.0% tertiary-only
to 29.3% mixed-stage (CSH5 p. 6-14, E624, X5 audit #12), and derates screen capacity by moisture factor `L = 1.0
(≤3%) / 0.85 (3–5%) / 0.7 (6–8%)` and deck factor `D = 1.0 / 0.9 / 0.8 / 0.7` (CSH5 p. 4-14, E626–E629). Whiten's
1972 quarry study notes two 100-ton surge bins allowed "an hour or more" off steady state (X5 audit #13), and
Asbjörnsson 2015 models dynamic wear, segmented conveyors and bins (E642).

**FACT (refuters & compute).** Synthetic refuters (`B2_refuters.py`, `x5_b2_audit.py`) establish four physical
laws: (1) wet vs dry feed flips optimal setting rank ($960 vs $920/h → $840 vs $900/h); (2) arrival order changes
shipments from 80 to 0 dry st and overflow from 0 to 20 dry st under identical daily totals; (3) an uninstrumented
split hides 0 vs 40 dry st/h circulating load behind identical external totals; and (4) near-mesh moisture blinding
inside a [2%, 4%] T0 box spikes circulating load from 59.1% to 122.1%, hits a 680 tph cavity ceiling, derates
fresh feed from 400 to 306.2 tph and flips setting A ($3,065.33 → $2,130.58/h) below B ($2,750/h) (X5 §3.1).
Reusing FrankenSim's `ClosedGrindingCircuit` directly as a Whiten crusher drops 28.2799% (70.6997/250 tph) and
21.3351% (85.3403/400 tph) of mass at the omitted bypass `(I − C)f`, whereas adding explicit bypass restores parity
to `≤ 2.84e-14 tph` (`b1_whiten_circuit_test.py`, R11, L22). On the reference workstation (`sysctl`: 12 performance
+ 24 efficiency cores shared, E011), a paired 4,096-world × 60-day campaign takes 38.8 min (12 P-cores, 5% T2),
160.7 min (shared 8 workers, 12 h/15 s T2), 682.7 min (100% T2), 233.1 min (FA-2, 6 sites) and 776.9 min (FA-4,
20 sites) (`x5_b2_audit.py` §7, ADJ-X5-5).

### 16.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Site-wide fixed yield matrix per setting (H-B2-A, X5 §4) | KILL | Fixed-regime control baseline only. |
| Daily steady PBM as universal plant state (H-B2-B, X5 §4) | KILL | Fails arrival order; steady windows only. |
| Universal unit-by-unit dynamic T2 daily (H-B2-C, X5 §4) | KILL | 682.7 min/run; targeted stress oracle only. |
| Feasible sets + refusal + evidence + parcels (H-B2-D, ADJ-X5-1) | RESURRECT | **M0–M1 co-primary** with T0 slates. |
| Parcels + T0 slates + auto T0→T1→T2 promotion (H-B2-E, ADJ-P-12) | DOWNGRADE | T0 now; auto-promote at M2/M3 only. |
| Direct drop-in FrankenSim `ClosedGrindingCircuit` (H-B1-B, R11) | KILL | Drops 21–28% mass; oracle escape only. |

### 16.3 Decisions

**ADR-PLANT-01 · Co-primary M0–M1 posture: conserved parcels, T0 regime-conditioned slates and H-B2-D refusal.**
In M0–M1 (`Analog-Limestone-01`, ADR-WEDGE-01), represent plant transformation by versioned `ProcessRegime` cards
conditioned on feed domain, moisture class, equipment configuration and wear state, evaluated over ordered sub-day
windows when shipment deadlines or bin buffers bind. Whenever an intervention spans an unobserved cell or bounded
models overlap on action rank, apply `H-B2-D`: restrict actions to the robust feasible intersection, refuse an
unsupported point optimum (`FQUARRY-REF-830` / `833`), and rank the next distinguishing measurement (paired feed/
product sieve sample, belt calibration or trial campaign) by minimax-regret reduction (ADJ-X5-1, ADJ-P-12).
*Why:* a point optimum over an unobserved cell is a guess; the robust intersection and the next measurement are what
the evidence supports.

**ADR-PLANT-02 · Lot-indexed Campaign LP with explicit dual families and std-only exact small LP in M0–M1.** Index
stockpile inventory by physical lot `I_{l,k}` rather than 1-to-1 by SKU, linked to market sales through nonnegative
bipartite allocation variables `q_{l→j,k}`. Require `Σ_j q_{l→j,k} ≤ min(free_physical(l,k), reclaimable(l,k))`
and `sales_{j,k} = Σ_{l ∈ elig(j)} q_{l→j,k}`. One qualified `#57` pile can serve `DOT_57` and `Comm_57` without
double-selling or artificial
pre-splitting (X5 §3.3, ADJ-X5-4). Report three distinct dual families cleanly: constrained-resource hour dual
`π_H` (`$/h`), demand-cap dual `κ_j` (`$/dry st`), and product-balance supply dual `μ_j` (`$/dry st`, negative when
overflow disposal binds), plus exact one-sided directional duals `(π⁺, π⁻)` at primal degeneracy (Case E:
`π_H⁺ = $0/h ≠ π_H⁻ = $1,950/h`). Run a std-only exact small LP solver in `main` for M0–M1 (oracled by HiGHS
in `oracle`), keeping `fsci-opt` (nightly `portable_simd` + Rayon) out of `main` (ADJ-P-2, ADJ-X5-4); admit
sparse PDLP at M2+ only with primal repair and an independent feasibility certificate (ADJ-X4-2). Enumerate
small legal sequences at M1 and allocate LP hours inside each. Bind the chosen initial mode, transition order,
resource occupancy, minimum runs and transient disposition; §22 independently replays the dated sequence
(ADJ-E1-06) and issues the §22.4 `PhysicalCalendarReceipt` (INV-PLANT-4 names the M1 replay module).
Interactions across reclaim faces use the §17 schedule and shared loader caps, beyond the per-lot bounds.
Preserve a verified feasible incumbent and a relaxation bound on timeout. Tag duals `Relaxation` or
`FixedAdmittedSequence` with a sequence reference. Discrete mode changes require re-evaluation.
*Why:* A balanced fractional LP can spend hours or loader access that the emitted schedule cannot use.

**ADR-PLANT-03 · Candidate M2 T1 Whiten with explicit bypass and order.** In external ascending aperture order,
strictly larger daughter bins have zero mass: `B[i,j] = 0 for i > j`, with parent columns summing to one over
named bins, pan and overflow. With diagonal `C`, solve `x = Cf + CBx` by back substitution from the largest
bin, or record a permutation to decreasing diameter, solve the lower-triangular system and map outputs back
(ADJ-E1-01, ADJ-X1-6). Keep `p = (I−C)f + (I−C)Bx = Tf` with explicit fresh-feed bypass and
`T = (I−C)(I−BC)⁻¹`. Diagonal screen returns preserve triangularity in the chosen order for the fixed
`(I−R_s T) f_crusher = f_fresh` solve. Iterate only for supported load/moisture-dependent coefficients
(X5 §3.5). Detect a forced trapped class before division; an isolated, unforced trapped class takes zero
throughput and an explicit diagnostic. Require finite nonnegative feed and breakage coefficients and `0 ≤ C ≤ 1`.
Bind the grid, canonical class keys and solve order to the receipt. Keep Karra screen response within its support.
*Why:* Solver order determines external mass closure and individual bins even in the smallest circuit.

**DESIGN (ADJ-E1-02).** Select an `EquipmentOperatingEnvelope` by manufacturer/model, chamber/liner, throw,
speed, CSS, feed curve, free moisture, clay response and mode. Mechanical limits and supported empirical limits
can refuse an operating point on their stated support. An edition/application vendor recommendation constrains
a labelled scenario. Missing model-specific evidence returns scenario bounds and an evidence request. Bind a
CSS adjustment transition to the machine's admitted empty-cavity or under-load contract.
*Why:* A handbook example cannot establish the admissible feed or transition for another machine.

**DESIGN (ADJ-E1-09).** Carry a `MaterialStateDescriptor` through each shared stream and update measured or
estimated state independently of conditioning provenance. Keep size-class shape/texture, material fractions
and absorbed, free-surface and slurry water with supported exchange laws. Represent unknown states explicitly.
T0 mode envelopes may bound effects without manufacturing measurements.
*Why:* Equal PSD, wet mass or last-stage labels can hide different payload-equivalent processing behavior.

**ADR-PLANT-04 · Evidence-gated fidelity promotion and 12-P-core compute discipline.** Automatic T0→T1→T2 promotion
activates only at M2 (`FA-1`) and M3 (`FA-3`) via an explicit `PromotionOperator` combining: (1) a circulating-load
and moisture-blinding headroom bound (`CL_upper` vs cavity ceiling) for T0→T1, and (2) a parameterized arrival-burst
envelope `[α_peak, t_peak]` plus outage/wash-pond headroom margin for T0/T1→T2 (X5 §3.1). State all compute budgets
on the actual shared 12-P-core host with a load factor; confine T2 dynamic stepping to single-site `Dispatch` and
`Campaign` stress episodes, never multi-site `FA-2`/`FA-4` sweeps (ADJ-X5-5).
*Why:* promoting fidelity only on measured headroom spends compute on the episodes where T1 or T2 can change a
decision.

**ADR-WASH-01 · Coupled site water and treatment (M2 FA-1, M3 FA-3).** Retain closed washing (`fquarry-plant::wash`,
splitting to `fquarry-wash` at M3). Admit one bounded site network around the M2 T0 wet recipe and extend
mode-by-mode at M3. Route rainfall/runoff, groundwater/dewatering, pit sumps, clean and process water, pumps,
dust use, product drainage, recycle and discharge on the same scenario path as extraction and dispatch.
Resolve stage–storage by node, pump curves/windows/outages and energy, segregation/bypasses, evaporation,
seepage and dated withdrawal/discharge at the instrument's measuring point (§23). Use bounded structural
inflow scenarios for unknown hydrogeology and apply seasonal operating limits. Track actual withdrawals,
dewatering and internal circulation separately. Wash chemistry, suspended fines by size/mineral class,
effective area, loading, bypass, settling and clarifier/press cycles govern admitted recycle rate and quality.
Retain sludge and cake in named destinations, carrying consolidation, rehandle and residual chemistry.
Flocculant use has a dated specification, cost and residual disposition (ADJ-E1-05).
*Why:* A closed recipe can still overflow a sump or return water too dirty to reuse.

**DESIGN (FP-5, plant side).** Enumerate a small versioned topology/sequence family first. Include screening
and recirculation, storage and reclaim routing, dry classification, shaping, washing, filtration and pump
redundancy. Each candidate returns a verified `FeasibleScheduleRef` with qualified coproduct vectors,
energy/water/wear/labor use, commissioning downtime, crew, permit and procurement requirements, and timed
external cash inputs. Evaluate common scenarios and information policies with §26. Return an independently
feasible incumbent and bound, or an unresolved comparison, when the search budget expires.
*Why:* An upstream crusher upgrade can lose to a cheaper change elsewhere in the flowsheet.

**DESIGN (ADJ-E1-10).** Use registered exact integer mass quanta at custody. Maintain a signed numerical account
for each physics component/path/episode and a non-cancelling total excursion budget. Meter bias and sampling
uncertainty are Claim evidence. Solver residuals close at the custody boundary using a verified conservative
mapping against exact incoming mass and named physical streams.
*Why:* Event-local tolerances allow repeated small residuals to accumulate into fictitious stock.

**DESIGN (ADJ-E1-12).** Preserve E273 as a reported slate example. Before fitting a slate, require a dry basis,
a named destination for every dry component and a separate water balance.
*Why:* A combined moisture/loss entry cannot identify a dry yield or a water movement.

**DESIGN (FP-7).** Model recycled intake from dated source/project history and composition sampling through
incoming custody, accept/decline or hold, sorting, metal recovery, residue disposal and retained stock. Preserve
dry components and water through crushing, wash treatment, rework, blending and outbound qualification.
Compare processing now, staging, approved backhaul and separation choices. Carry uncertainty into qualification
and liability. Link gate fees, purchases, treatment, disposal and product sales as distinct cash effects.
*Why:* An attractive intake fee can reverse after supported contamination, disposal and downstream obligations.

### 16.4 Types and interfaces

**DESIGN** Lives in `fquarry-plant` (`slate`, `campaign`, `whiten`, `screen`, `wash`; `wash` splits to
`fquarry-wash` at M3 per ADJ-P-1). Consumes `ClaimRecord`, `Qty`, `AggTime`, `Money` and `UnitRate` from
`fquarry-core` (§§8–9), asset availability from §19 (`WorkWindow`), lot stock from §17 and spec gates from §18.
Put `SizeGridSpec`, `ConditioningStage`, `StreamComposition`, `MaterialStateDescriptor`, exact custody mass,
shared references and §15's `StrippingPhaseTag` in `fquarry-core::contract`. Tally decodes material state without
a plant dependency. `StreamComposition` is the numerical prediction view. Plant alone evaluates transformations.
Persist `ProcessRegime`, `JointSlate`, `CampaignPlan`, `CampaignDualCertificate`, `WashPondState` and the
witness records below.

```rust
pub struct SizeGridSpec {
    pub grid_id: SizeGridId, pub apertures_mm: Vec<f64>, pub method_edition: MethodEditionId,
} // 28–32 cuts: 0.075 mm..ROM + pan + overflow, strictly ascending
pub enum ConditioningStage {
    UnprocessedRom, PrimaryJaw, PrimaryGyratory, SecondaryCone, TertiaryCone, VsiRockOnRock, VsiAnvil, WashScrew,
}
pub struct StreamComposition {
    pub grid_id: SizeGridId,
    pub dry_mass_by_bin_and_stage: Vec<(u16, ConditioningStage, f64)>, // dry kg; last processing stage
    pub state: MaterialStateDescriptor,
}
pub struct MaterialStateDescriptor {
    pub shape_texture_by_class: Vec<(SizeClassId, KnownOrUnknown<ShapeTextureStatsRef>)>,
    pub material_fractions: KnownOrUnknown<ComponentFractionRef>,
    pub absorbed_water: KnownOrUnknown<ClaimId>, pub free_water: KnownOrUnknown<ClaimId>,
    pub slurry_water: KnownOrUnknown<ClaimId>, pub total_water: ClaimId,
    pub exchange_law: Option<WaterExchangeLawRef>, pub support: SupportSpec,
}
pub enum OperatingLimitKind { MechanicalHard, SupportedEmpirical, VendorRecommendation }
pub struct EquipmentOperatingEnvelope {
    pub equipment: EquipmentModelRef, pub settings: ChamberLinerThrowSpeedCssRef,
    pub feed: FeedCurveMoistureClayRef, pub mode: ModeId, pub support: SupportSpec,
    pub limit: OperatingLimitKind, pub source_edition: SourceRevisionRef, pub css_change: CssTransitionRef,
}
pub enum WhitenSolveOrder {
    AscendingBackSubstitution,
    DecreasingDiameter { external_to_solver: Vec<usize>, permutation_digest: Digest },
}
pub struct NumericalConservationAccount {
    pub component: MassComponentId, pub path: MaterialPathId, pub episode: OperationEpisodeId,
    pub signed_residual_kg: ExactRatio, pub absolute_residual_sum_kg: ExactRatio,
    pub episode_bound_kg: ExactRatio, pub steps: Vec<NumericalBalanceStepRef>,
    pub custody_closure: Option<ExactMassAllocationRef>,
}
pub struct ProcessRegime {
    pub regime_id: RegimeId, pub site_revision_id: SiteRevisionId, pub feed_domain: DepositDomainId,
    pub css_mm: Vec<(EquipmentId, f64)>, pub deck_config: ScreenConfigId,
    pub moisture_box_wt_frac: (f64, f64), pub wear_state_ref: RevisionId,
    pub cl_headroom_margin: f64, pub demonstrated_support: SupportSpec,
    pub equipment_envelopes: Vec<EquipmentOperatingEnvelopeRef>,
}
pub struct JointSlate {
    pub slate_id: SlateId, pub regime_id: RegimeId, pub tier: FidelityTier, // T0|T1|T2
    pub fresh_feed_dry_tph: ClaimRecord, pub product_streams: Vec<(LotTemplateId, StreamComposition)>,
    pub reject_and_fines_sinks: Vec<(SinkId, StreamComposition)>,
    pub utilities_per_hr: UtilityDraw, pub conservation: Vec<NumericalConservationAccountRef>,
}
pub enum CampaignDualScope { Relaxation { lp: Digest }, FixedAdmittedSequence { schedule: FeasibleScheduleRef } }
pub struct ModeTransitionAutomaton {
    pub initial_mode: ModeId, pub initial_state: RevisionId, pub edges: Vec<ModeTransition>,
    pub minimum_run: Vec<(ModeId, Duration)>,
}
pub struct ModeTransition {
    pub from: ModeId, pub to: ModeId, pub occupancy: Vec<ResourceDuration>,
    pub prerequisite: TransitionConditionRef, pub transient_destination: TransientDispositionRef,
}
pub struct CampaignPlan {
    pub lp: CampaignLpSolution, pub schedule: FeasibleScheduleRef, pub initial_mode: ModeId,
    pub work_and_transitions: Vec<CampaignWorkWindow>, pub reclaim: Vec<ReclaimableInventoryViewRef>,
    pub calendar_check: PhysicalCalendarReceiptRef, pub future_capacity: Vec<CapacitySlotRef>, // §22.4 receipt
}
pub struct FutureCapacitySlot {
    pub slot: CapacitySlotId, pub schedule: FeasibleScheduleRef, pub window: TimeWindow,
    pub lot_template: LotTemplateId, pub supported_maximum: CustodyMass, pub required_lab: Vec<WorkWindowRef>,
}
pub struct PlantTopologyCandidate {
    pub flowsheet: FlowsheetRevisionRef, pub commission: Vec<WorkWindowRef>, pub dependencies: Vec<ProjectId>,
    pub procurement: Vec<ProcurementCommitmentRef>, pub world_path: WorldRef,
}
pub struct CircularFeedIntake {
    pub input: ParcelRevisionRef, pub source_project: SourceProjectHistoryRef, pub source_right: UseScopeRef,
    pub incoming_custody: CustodyTransferRef, pub composition_contamination: AssaySupportRef,
    pub disposition: IntakeDisposition, pub dated_limits: ContaminantCriteriaRef, pub cut: EvidenceCutId,
}
pub struct CircularTreatmentWitness {
    pub intake: CircularFeedIntakeRef, pub schedule: FeasibleScheduleRef,
    pub recovered_products_metals_and_rejects: Vec<ParcelRevisionRef>,
    pub retained: Vec<ParcelRevisionRef>, pub disposal_custody: Vec<CustodyTransferRef>,
    pub use_requalification: Vec<LotReleaseCertificateRef>, pub water_treatment: Option<WashTreatmentEnvelopeRef>,
    pub effects: Vec<DomainEffectKey>, pub resource_use: UtilityDrawRef, pub incident: Option<QualityIncidentRef>,
}
pub struct PlantTopologyWitness {
    pub candidate: PlantTopologyCandidate, pub plan: CampaignPlan,
    pub resources: UtilityDrawRef, pub coproducts: QualifiedSlateRef, pub cash_inputs: CashTrajectoryRef,
    pub comparison_bound: Option<BoundReceiptRef>,
}
pub struct DirectionalDual {
    pub constraint_id: ConstraintKey, pub basis_kind: DualKind, // PiH|Kappa|Mu|Water|Pond
    pub scope: CampaignDualScope,
    pub plus_usd_per_unit: UnitRate, pub minus_usd_per_unit: UnitRate, // Case E: $0 vs $1,950/h
    pub valid_range: (f64, f64), pub is_degenerate: bool,
}
pub struct ExactCampaignLpWitness {
    pub lp_input_digest: Digest,
    pub objective_usd: ExactRatio, // whole USD before Money quantization (§§9.4, 12.4 decimal-string codec)
    pub primal: Vec<ExactRatio>, // canonical variable order of the pinned LP
}
pub struct CampaignLpSolution {
    pub plan_id: CampaignPlanId, pub horizon_windows: Vec<TimeWindow>,
    pub exact_witness: Option<ExactCampaignLpWitness>, // required for the exact LP path
    pub setting_hours: Vec<(RegimeId, WindowId, f64)>,
    pub lot_to_sku_flows_dry_st: Vec<(LotId, SkuId, WindowId, f64)>, // q_{l->j,k}; no double-sell
    pub overflow_disposal_dry_st: Vec<(LotId, WindowId, f64)>, pub objective_usd: Money,
    pub primal_dual_residual: f64, pub duals: Vec<DirectionalDual>,
    pub normal_capacity_hours: f64, pub actual_planned_hours: f64, // forwarded to §17/§25
}
pub struct WhitenCrusherSolution {
    pub bypass_tph: Vec<f64>, pub breakage_feed_tph: Vec<f64>, pub product_tph: Vec<f64>,
    pub circulating_load_ratio: f64, pub unforced_trapped: Vec<SizeClassId>, pub order: WhitenSolveOrder,
}
pub struct SiteWaterNetwork {
    pub site: SiteRevisionId, pub nodes: Vec<StageStorageNode>, pub catchments: Vec<CatchmentRef>,
    pub routing: Vec<SegregatedWaterLink>, pub pumps: Vec<(PumpCurveRef, WorkWindowRef)>,
    pub weather_path: WorldRef, pub structural_inflow: StructuralScenarioRef,
    pub evaporation_seepage: WaterLossEnvelopeRef, pub permissions: Vec<DatedWaterPermissionRef>,
}
pub struct StageStorageNode {
    pub node: WaterNodeId, pub role: WaterNodeRole, // sump, pond, store or outfall
    pub stage_storage: StageStorageCurveRef, pub state: WaterNodeStateRef,
}
pub struct SegregatedWaterLink {
    pub from: WaterNodeId, pub to: WaterNodeId, pub stream: SiteWaterFlowKind,
    pub capacity: ClaimId, pub measurement: Option<MeterRef>,
}
pub enum SiteWaterFlowKind { Runoff, Dewatering, Withdrawal, ProcessReturn, CleanBypass, Discharge }
pub struct WashPondState {
    pub pond_id: PondId, pub working_water_m3: ClaimRecord, pub settled_fines_dry_st: ClaimRecord,
    pub settled_density_dry_st_per_m3: ClaimRecord, pub remaining_headroom_m3: ClaimRecord,
    pub suspended_fines: Vec<(FinesClassId, ClaimId)>, pub clarified_return_quality: WaterQualityClaimRef,
    pub balance: NumericalConservationAccountRef,
}
pub struct WashTreatmentEnvelope {
    pub support: SupportSpec, pub effective_area: ClaimId, pub loading: HydraulicLoadRange,
    pub settling_partition: FinesPartitionRef, pub short_circuit: BypassResponseRef,
    pub return_limits: WaterQualityLimitRef, pub flocculant: Option<ReagentDoseCostAndResidualRef>,
    pub cycles: Vec<FilterOrThickenerCycleRef>, pub sludge_consolidation_rehandle: SludgeHandlingRef,
}
```

### 16.5 Invariants and guards

- **INV-PLANT-1 (Exact custody and bounded numerical conservation).** Each transform closes separate dry-solids
  and water accounts before exact custody promotion (INV-P9, ADJ-E1-10). For each component, bound both signed
  closure and the sum of absolute step residuals on the entire episode, across branches, merges and parallel
  paths. Carry accounts through subdivisions, retries and circulation. A nonzero float residual may be reported,
  but an admitted exact allocation balances all destinations against existing input quanta. An unclosed or
  unallocable output stays outside sellable stock (`FQUARRY-REF-117`).
- **INV-PLANT-2 (Dual stock bounds and physical release).** Sum allocations over all SKUs on a lot, hold epoch
  and cut. Respect physical free quanta and the §17 reclaim schedule. A physical flow also needs §18 release
  eligibility. Future slot allocations are conditional capacity only and convert under §18 once eligible.
- **INV-PLANT-3 (Exact dual labelling and bounded validity).** `π_H`, `κ_j` and `μ_j` carry typed `DualKind` tags,
  valid perturbation ranges and directional `(π⁺, π⁻)` derivatives whenever degenerate; no downstream quote (§21)
  or outage screen (§19) may read a single unverified shadow price outside its basis range.
- **INV-PLANT-4 (Sequence admission).** Every executable campaign binds an initial configuration and a feasible
  path through the automaton. Reserve transition and operating occupancy of equipment, crew, loaders and lab
  slots, including transient material destinations. An independent calendar check consumes the exact witness.
  It issues the §22.4 `PhysicalCalendarReceipt`, whose type lives in `fquarry-core::contract` because plant and
  market both consume it. At M1, WP-14/BD-031 builds that replay as `fquarry-plant::campaign::calendar`, a module
  that reads only the original inputs, the emitted witness and the schedule, never solver internals; from M2 the
  §22 validator in `fquarry-logistics` issues it for modal schedules (DESIGN). *Why:* GATE-PLANT-01 M1 and
  GATE-MAINT-01 are WP-14 stages, WP-14 does not depend on the WP-15 `fquarry-market::logistics` module, and one
  receipt name keeps both paths checkable by the same verifier.
- **INV-PLANT-5 (State and provenance).** Stage labels track provenance. Every state-dependent inference uses the
  supported shape, material and water descriptor or reports the uncertainty and the evidence needed.
- **INV-PLANT-6 (Topology comparability).** Check plant schedules at one information cut, common world path and
  horizon, then pass their dated constraints and cash inputs to §26. Shared caps and commitments count once.
- **INV-PLANT-7 (Circular custody and qualification).** Every recovered, retained or rejected output retains
  genealogy and custody. Scope release to the recovered lot and proposed use. Bind economic effects to verified
  quantities, contract remedies and approvals.
- **INV-WASH-1 (Site water and treatment).** Close component masses and independently satisfy node headroom,
  permission bounds, qualified return quality and hydraulic/cycle limits on the same path. Meter groundwater,
  withdrawal and recirculation separately. Unknown or stale constraints block or conservatively derate the mode.
- **G-PLANT-1 (Regime validity box & blinding headroom guard).** Refuses T0 extrapolation outside demonstrated
  `(feed_domain, moisture_box, wear_state, cl_headroom_margin)` (`FQUARRY-REF-830`), routing to `H-B2-D` evidence
  ranking or (at M2+) T1/T2 promotion.
- **G-PLANT-2 (LP certificate & disagreement guard).** Verifies primal/dual feasibility and complementarity gap
  `≤ 1e-7` (M0–M1 exact LP) or independent primal repair (M2+ PDLP); emits `FQUARRY-REF-833` when candidate worlds
  disagree on feasible action rank (`DECISION_INDETERMINATE`).
- **G-PLANT-3 (Equipment and state support).** Evaluate hard and witnessed empirical limits on their declared
  support. Out-of-support results expose scenarios and a measurement request (`FQUARRY-REF-830`).
  A physical refusal requires a witnessed mechanical or empirical boundary (`FQUARRY-REF-831`).
- **G-PLANT-4 (Sequence and topology witness).** Block executable allocations from a failed or missing replay
  (`FQUARRY-REF-834`). On timeout use only the retained verified feasible incumbent, with unresolved gap.
- **G-WASH-1 (Water-network and treatment admission).** Check ordered headroom, pump availability and
  withdrawal/discharge permissions. Check clarifier loading, treatment cycle and recycle quality before releasing
  wash capacity (`FQUARRY-REF-832`).

- **G-PLANT-5 (Circular intake).** Hold intake or recovered lots on missing contaminant coverage, source rights
  or destination support (`FQUARRY-REF-835`). Later evidence updates the incident on its own cut.

### 16.6 Refusals

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-117 | 3 | Created mass, neg stock, double-sell or water |
| FQUARRY-REF-830 | 4 | Feed, moisture, wear or CL outside regime |
| FQUARRY-REF-831 | 3 | Trapped class, cavity/moisture or solver fail |
| FQUARRY-REF-832 | 3 | Site water or treatment limit breached, absent or stale |
| FQUARRY-REF-833 | 4 | LP infeasible, uncertified or disagreement |
| FQUARRY-REF-834 | 4 | Missing/failed campaign calendar or topology witness |
| FQUARRY-REF-835 | 4 | Circular intake lacks contaminant evidence, rights or destination |

Scoped recovery commands

- FQUARRY-REF-117
  `fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier TIER`
- FQUARRY-REF-830
  `fquarry evidence rank-measurements --site ID --decision campaign --budget USD`
- FQUARRY-REF-831
  `fquarry plant compare-tiers --regime ID --explain`
- FQUARRY-REF-832
  `fquarry plant wash-balance --site ID --recipe ID --window FROM..TO`
- FQUARRY-REF-833
  `fquarry campaign explain-constraint --plan ID --constraint KEY`

- FQUARRY-REF-834
  `fquarry campaign inspect-sequence --plan ID --explain`

- FQUARRY-REF-835
  `fquarry plant inspect-circular-intake --intake ID --explain`

### 16.7 Verbs

```text
fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier t0|t1|t2 --json
fquarry plant compare-tiers --regime ID [--window FROM..TO] --explain --json
fquarry campaign plan --site ID --horizon WINDOWS --price-deck ID --cut DIGEST --json
fquarry campaign explain-constraint --plan ID --constraint KEY --json
fquarry campaign inspect-sequence --plan ID --explain --json
fquarry plant compare-topologies --site ID --candidates ID --cut DIGEST --json
fquarry plant inspect-circular-intake --intake ID --explain --json
fquarry plant wash-balance --site ID --recipe ID --window FROM..TO [--scenario ID] --json
fquarry evidence rank-measurements --site ID --decision campaign|tally|quality --budget USD --json
```

**DESIGN (measurement ranking).** BD-032 (WP-14) wires `evidence rank-measurements` with all three `--decision` kinds
at M1. `campaign` ranks the ADR-PLANT-01 distinguishing measurements by minimax-regret reduction. `tally` ranks the
measurements that clear a G-TALLY-2 rank deficit or low MDB on BD-029's `ReconciliationReceipt`. `quality` ranks the
`recommended_test` of each `SpecCheckOutcome::Indeterminate` gap from BD-027.01's spec checks. *Why:* the M1 remedies
of `FQUARRY-REF-851` and `FQUARRY-REF-871` name this route (INV-SURF-11), so each kind needs a provider that the
route's bead reaches.

**DESIGN** Envelopes return `JointSlate`, the LP relaxation and admitted `CampaignPlan`, labelled `DirectionalDual`s,
separate future capacity and reclaim readouts, active hard limits, water/treatment witnesses, tier and
CPU-cost receipts, `DECISION_INDETERMINATE` flip margins when models overlap, and `next_actions` naming the exact
distinguishing measurement (e.g., wet-feed sample, screen efficiency check, pond bathymetry). In `Sim`, agents
select regimes and commit campaign schedules under a mandate; `Replay` replays historical plant cuts; `Shadow`
reads PLC/belt-scale/SCADA exports and computes advisory slates/duals with zero PLC or crusher actuation
(`execution_authorized = false`); `Reality` exposes public archetype slates only, refusing site-specific shift
yields or marginal plant-hour claims without local operating data.

### 16.8 Gates and kills

- **TARGET · GATE-PLANT-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-14/BD-031`; `ADJ-R1-2/3`).** M0 runs the
  oracle fixtures offline. M1 requires parity on the production T0 and campaign path (`GateVerdict::Pass`;
  `date moves`, no narrowing fallback at either stage, §§45.1, 45.3).
  Use `B2_refuters.py`, `x5_b2_audit.py` and `b1_whiten_circuit_test.py` for these fixtures. Check LP residual
  `≤ 1e-7`. Recompute the unrounded objective from each exact primal and its pinned LP inputs. Hold prices
  and the money basis fixed across the base and RHS-perturbed solves. For RHS `b`, compare `(V(b+δ)−V(b))/δ`
  and `(V(b)−V(b−δ))/δ` with the registered directions, including both in Case E. Use one native RHS unit
  in Cases A–E and `δ = 0.001` in FA-3. Require errors at most `$0.01` per native unit (h, dry st or m³).
  Quantize to `Money` for display and monetary interfaces after certification. Open physical balances fail closure.
  Stages (§45.3): fixtures 1, 2, 3, 6 and 7 run offline at M0 (BD-021). Fixtures 1, 2, 6 and 7 run again on the
  production path at M1 (BD-031), fixture 2 without its Whiten bypass closure. Fixtures 4 (KA-AGG-17), 5
  (equipment and state) and 8 (FA-3, `δ = 0.001`) are M1 only. Fixture 3 (KA-AGG-14) and the Whiten bypass
  closure are rechecked under GATE-PLANT-03 on the M2 T1 `whiten` candidate (WP-23, §45.3).
  *Why:* the production path has no Whiten circuit before M2 (ADR-PLANT-03; §36.4 lists `whiten` at M2), so the
  M0 offline oracle carries both checks until the M2 candidate exists.
  1. *R2 §2.17 LP Cases A–C + X5 Cases D–E (ADJ-X5-4):*

| Case | Caps kst (p/i/s/b) | Hours (c/VSI) | Obj (USD) | `π_H` ($/h) | Binding duals ($/dry st) |
|---|---|---:|---:|---:|---|
| A | 300/250/150/300 | 1230.77/457.88 | 4,607,692.31 | 0.00 | `κ_p=10.9231`, `κ_s=8.8718` |
| B | 300/250/300/300 | 786.41/1213.59 | 5,156,796.12 | 1,763.5922 | `κ_p=5.4320`, `μ_p=6.5680` |
| C | unconstrained | 2000.00/0.00 | 5,700,000.00 | 2,850.0000 | `κ=0`, `μ_j=c_j` |
| D | 300/250/300/50 | 786.41/1213.59 | 4,631,310.68 | 1,712.6214 | 105.1k ovfl; `μ_b=−1`, `κ_b=5`, `κ_p=3.1869` |
| E | 400/250/50/300 | 2000.00/0.00 | 4,500,000.00 | `π⁺=0, π⁻=1950` | 100k ovfl; `μ_s=−2`, `κ_s=12` (degenerate) |

  2. *KA-AGG-02, KA-AGG-04, KA-AGG-05 & refuters (ADJ-X2-3):* reproduce `KA-AGG-02` (`140k` feed → `100k`
     premium `@ $12/st` + `35k` fines + `5k` loss → `$1.13M` at `$2/st` / `$0.92M` at `$8/st`, with feed mass
     closure), `KA-AGG-04` (`DR1:335`: `400k st` `@ $8/st` = `$3.20M` less `$0.90M` 2nd shift, `$0.60M` WC and
     `20% × $0.40M` delay = `$1.58M` cost → `$1.62M` net; mutate peak delay), `KA-AGG-05` (`600→750 tph`
     crusher behind `520 tph` screen on `500 tph` line → `≤20 tph × 1,800 h = 36,000 st/yr`), wet/dry rank flip
     (`$960/$920` → `$840/$900/h`), arrival-order `80 vs 0 dry st`, rank-1 split refusal, and Whiten bypass
     closure (`≤ 1e-12` rel vs dense; trapped class fires `831`). Mutate overflow cost in Cases D and E.
     The rank-1 split (one combined 20 dry st reading admits 20/0 or 5/15 dry st, B2:70; §16.1 refuter 3 hides
     0 or 40 dry st/h circulating load) refuses identification with `FQUARRY-REF-833` (exit 4), the H-B2-D code
     for admissible models that disagree (ADR-PLANT-01).
  3. **KA-AGG-14** (ascending [fine, coarse], synthetic dry st/h, ADJ-E1-01).
     `B=[[1,1/2],[0,1/2]], C=diag(1/4,4/5), f=(0,100)`. Require `x=(200/9,400/3)`, bypass `(0,20)`,
     `p=(200/3,100/3)`, breakage-zone total `1400/9` and load ratio `14/9` on fresh feed. The wrong
     forward recurrence emits `250/3` and fails closure at `100`. Compare an independent dense oracle, both orders
     and shuffled input class IDs after canonical mapping. `C=0` returns pure bypass. An isolated trapped
     fine with `C_fine=1` and positive force refuses; with zero force it carries zero throughput.
     Recheck under GATE-PLANT-03 at M2; the M1 production stage does not rerun this fixture.
  4. **KA-AGG-17** (M1 synthetic schedule, ADJ-E1-06): 8 h, 100 dry st/h in A and B, 400 dry st demand each,
     initial A. Relaxed: 800 dry st. The 2 h A–B transition leaves 600 dry st with both modes. A–B–A with
     two 2 h transitions leaves 400 dry st. Verify minimum campaigns, transient destination and plant, crew,
     loader and lab occupancy. On timeout retain the verified feasible 600 dry st and 800 dry st bound.
  5. *Equipment and state:* the same synthetic 2% fines feed passes an admitted 3% application, fails an
     empirical 1% envelope and remains a scenario with vendor-only guidance. At 100 dry st/h in a 4 h shift,
     a 1 h empty-cavity adjustment leaves 300 dry st; a supported no-downtime transition allows 400 dry st.
     At equal PSD and VSI provenance, eligible D4791 flagged mass 8/40 vs 12/40 gives 20% vs 30%; an admitted
     same-stage reprocessing step can make that change. At 100 dry st plus 10 st water, partitions of 2/8 vs
     8/2 absorbed/free give equal 110 wet st but differ under a 5 st free-water cap. Check `Unknown`.
  6. *Exact conservation:* the old 0.01 kg local allowance at a 1,000,000 kg term would accept
     `100,000 × 0.009 kg = 900 kg` of attempted drift. Fail the global account or exact promotion (PX-AGG-23).
     Subdivisions, zero-net cycles, reordered independent transfers and retries preserve exact dry and water
     quanta. Opposite signs cannot cancel the excursion budget. Widen metrology uncertainty and require zero
     custody or cash gain.
  7. *Reported slate:* named dry outputs total 950,000 st. Reject “moisture/loss”. A stipulated dry 1,000,000 st
     control requires a named 50,000 dry st destination and independent water closure. Keep E273 diagnostic.
  8. *FA-3 LP arithmetic and negative water control:* reproduce `$4,704` with `π_H = $428/h, π_water = $3.20/m³`
     and `$4,222.50` with `π_H = $0/h, π_water = $6.7667/m³, π_pond = $17.8333/dry st`. The recipe fixture
     leaves `21.12` and `52.44 m³/h` unaccounted for in Selective and Recovery mode (`x5_b2_audit.py` §2).
     Require refusal of both open balances (`FQUARRY-REF-117`, exit 3: unclosed water).
- **TARGET · GATE-WASH-02 (M2 FA-1 site-water capability `WP-21/BD-045`; M3 FA-3 capability `WP-25/BD-046`).**
  Require independent
  `GateVerdict::Pass` on one bounded M2 site and T0 wet recipe, then M3 mode-by-mode site and treatment proof.
  Preserve independent dry-solids/water closure, pond, fines and permit controls at each stage. Withhold the
  affected wet capability and full archetype acceptance on failure. Keep these receipts independent of fidelity
  promotion. **KA-AGG-20** (synthetic site and treatment, ADJ-E1-05):
  1. `0.05 m × 100,000 m² × 0.8 = 4,000 m³` runoff exceeds 2,000 m³ headroom by 2,000 m³ at zero net
     process draw. Added storage of 2,500 m³ leaves 500 m³ headroom on the same storm. At $300 incremental cost
     and $600 retained margin, event cash improves $300. An outage removing a scheduled 2,500 m³ pump transfer
     can block access without debiting bank reserves. A 100 dry st parcel with 10 st water drains 2 st to a
     named node, leaving 108 wet st and 100 dry st. Share the storm path with §§19–23.
  2. Equal 2,000 m³ pond states with equal settled mass receive 10 m³/h and 12 kg/h suspended fines. The fast case
     settles 8 kg/h and returns 4/10 = 0.4 kg/m³, below a synthetic 0.5 kg/m³ cap. The slow case settles 4 kg/h
     and returns 8/10 = 0.8 kg/m³. Refuse or derate the latter. Both close at 12 kg/h. For M3, vary clay,
     loading, short-circuiting and flocculant support. A press cycle with 12 kg dry solids and 10 kg water yields
     12 kg cake solids, 2 kg cake water and 8 kg filtrate, and zero throughput during cleaning. Exercise open
     water, bad return quality and invalid permission refusals.
- **TARGET · GATE-PLANT-02 (M1 exit `WP-14/BD-033`; `date moves`).** Qualify the M1
  `Analog-Limestone-01` 4-SKU T0 trace (ADJ-X2-1), 90% joint slate-region coverage within `170–190` out of
  `200` independent episodes (`P(pass | p=0.90) = 0.986963`, `P(pass | p=0.80) = 0.043022`,
  `x5_b2_audit.py` §8), and CPU s/plant-day per tier on the 12-P-core host (ADJ-X5-5). Require independent
  `GateVerdict::Pass`. On failure, withhold the failed trace or coverage/compute claim and move the date
  (§§45.1, 45.3). The full signed wedge exits under GATE-GYM-01 (§32). At M1 the tier envelope measures T0 on
  the qualified trace, and T1 and T2 only on registered single-site `Dispatch` or `Campaign` stress episodes
  where an implementation exists (T2 as the stress oracle, T1 as the M2 candidate; ADR-PLANT-04). A tier without
  one is recorded `Pending`, never 0 s. Only T0 earns a decision claim at M1; the T1 and T2 figures feed the M2
  cap (OPEN-PLANT-2) and KILL-PLANT-T1's budget (DESIGN). *Why:* promotion is an M2/M3 decision, so M1 needs the
  cost of each tier on the shared host, not a fidelity claim for tiers it does not run.
- **TARGET · GATE-PLANT-03 (M2 FA-1 capability `WP-23/BD-045`; M3 FA-3 capability `WP-25/BD-046`; kill
  `KILL-PLANT-PROMOTE`).** Replaces B2's `0/72 × 2` gate (ADJ-X5-2): allow **≤ 1 unflagged reversal in 100
  independent stress episodes per archetype** (per-archetype `P(pass | p_miss = 0.5%) = 0.9102`, joint `0.8284`;
  `P(pass | p_miss = 5%) = 0.0371`, joint `0.0014`, `x5_b2_audit.py` §3) or a registered e-process, plus `≥ 80%`
  routine actionable coverage, zero hard-limit regressions, lower paired regret than T0 after compute/measurement
  costs (`$100/day` P0 synthetic), and paired wall time within the 12-P-core cap (`ADJ-R1-2/3`; independent FA-3
  water closure keeps its own disposition per §42.3). When plant or Tally coverage supports a promotion, cite the
  §11 selection, economic-stratum, loss-tail and width support it was measured on, and keep §8.4's distinction
  between a marginal interval and joint coverage of jointly uncertain state (ADJ-E1-14, ADJ-E1-20).
- **TARGET · GATE-PLANT-04 (M4 circular-materials capability `WP-38/BD-047`, FP-7).** Require independent passing
  receipts.
  Synthetic 100 dry st intake: 70 product + 5 recovered metal + 25 rejects. Cash at $200 gate receipts,
  $210 product receipts, $50 metal receipts, $250 processing and $300 disposal is −$90. The cleaner
  90 product + 5 metal + 5 rejects earns $200 + $270 + $50 − $250 − $60 = $210. Report water, energy, recovered
  output and disposal separately. Trace a mixed recovered lot in §18.8 and retain its original release.
  Withhold FP-7 on a missing source, capacity, treatment, custody, qualification or remedy receipt; recycled feed
  then stays a substitution parameter (§45.3).
- **FP-5 plant controls for §26 GATE-CAP-03 (M4 capability).** In the KA-AGG-05 setting, a crusher upgrade
  costs $2.0M to reach 520 dry st/h behind the screen. A stipulated $0.4M screening/storage alternative
  reaching the same 520 with the existing crusher saves $1.6M under equal remaining cash and resource use.
  Pair the KA-AGG-20 water gain with a treatment-limited slate: 100 dry st releases only with both capacity
  and clarified-return bounds, otherwise zero. Pass the common schedule witness to §26 for shared demand,
  terminal/source complements and the portfolio comparison.
- **KILL-PLANT-PROMOTE.** If `GATE-PLANT-03` exceeds `1/100` misses, loses paired regret, or overruns the 12-P-core
  budget, retire automatic promotion in that lane and stay on `H-B2-D` empirical feasible envelopes + declared T0
  regime cards; re-admit only on a fresh untouched suite after a documented operator change.
- **KILL-PLANT-T1.** If owned `WhitenCrusherSolver` + Karra screen T1 fails to produce a supported decision or
  feasibility flip within its M2 compute budget (`ADJ-X1-6`), demote T1 to oracle-only stress generation.

### 16.9 OPEN

| ID | Owner | Due | Fail-closed default |
|---|---|---|---|
| OPEN-PLANT-1 | Plant lead | M2 | Site crusher `K1..K3`, Karra & shape cards stay priors until sampled. |
| OPEN-PLANT-2 | Perf lead | M1 | Measured 12-P-core CPU s/day sets M2 cap; T2 stays single-site stress only. |
| OPEN-WASH-1 | Wash lead | M2/M3 | Unknown/stale pond bathymetry/density blocks M2 T0 sand & M3 FA-3 (`832`). |

### 16.10 What it does not claim

This subsystem does not issue PLC setpoints, crusher automation commands, OEM warranty capacity guarantees, or
site-calibrated yield claims from public catalogs (`execution_authorized = false`). Mass closure across a circuit
never proves mechanical cavity capacity, screen blinding immunity, or product specification compliance (§18).

## 17. Stockpiles, custody and Tally reconciliation

### 17.1 What it owns and decisions served

**DESIGN** This subsystem owns physical material custody from ROM hopper through surge bins, layered stockpiles,
in-transit railcars/barges and distribution yards (§22), together with Tally — the categorical scale-ticket auditor
and four-way mass, volumetric and moisture reconciliation engine. A quarry superintendent, scale-house lead,
plant controller or dispatcher uses it daily to verify free saleable lot inventory before admitting orders (§20),
catch scale-ticket billing and compliance leakage, and monthly/quarterly to reconcile certified truck tickets,
belt scales, moisture assays and drone/LiDAR volumetric surveys without booking silent "shrinkage plugs."

**FACT** Inventory custody is a direct balance-sheet and cash-flow exposure: audited net working capital is
$6.78/st at Vulcan ($1,537.5M; 68.9 FIFO DIO) and $7.11/st at Martin Marietta ($1,412.0M; 92.3 net DIO after a
$(487)M excess/obsolete inventory allowance — 35.3% of gross finished goods; P01 Table 1). Deterministic scale-
ticket leakage auditing (wrong SKU, missing fuel/detention/minimum-load fees, missing IRC §613 end-use tags)
targets ~0.2% of billed revenue (~$200k/yr per $100M, DR1:342, IW-04), while working-capital discipline yields
$0.06–$0.51/st recurring carry/rehandle savings plus $0.70–$1.75/st one-time cash release (P01 Table 2).
P01 names the FY2025 Forms 10-K and their pages:
`.mor/run-20261128T193000Z/raw/P01-FQ-value-levers.md:49@a597fdf` (Table 1),
`.mor/run-20261128T193000Z/raw/P01-FQ-value-levers.md:71@a597fdf` (Table 2).

**FACT** Physical measurement streams have distinct error structures and regulatory scopes: NIST Handbook 44
governs `2.20 Scales` separately from `2.21 Belt-Conveyor Scale Systems` (B2 §6.4, X5 audit #17), while volume
times an assumed bulk density is not a weight observation (E274, DR1:124). Drone survey vendors claim 1–3 cm
vertical and 97–99% volumetric accuracy (E698; coal-pile UAV-vs-TLS study −0.87% to −1.50%, E699 [U]), yet with
independent 1.5% volume SD and 5.0% dry bulk-density SD, total dry-mass relative SD is `5.2202%` first-order
(`5.2207%` exact, `x5_b2_audit.py` §8) — bulk density, not photogrammetry, dominates dry-mass uncertainty.

**FACT (reconciliation refuters & code).** Replaying R2:594–606 (100,000 ± 1,500 produced, 92,000 ± 92 shipped,
6,000 ± 3,000 pile delta, dry st) gives 2,000 dry st closure, reconciled `99,600.3007 / 92,001.5036 / 7,598.7971`
dry st, `χ² = 0.355288` (`df = 1`, `p = 0.551135`) and `12.790377` (`p = 0.000348`) under an injected 12,000 dry st
bias; two-sided `α = 0.01` power is only `2.46%` at 2,000 dry st and reaches 80% at `MDB_80 = 11,467 dry st`, while
12 repeated rows proportional to `[1, −1]` stay rank-1 for two bias terms (`B2_refuters.py`). Four X5 refuters
(`x5_b2_audit.py` §5) sharpen the design: (1) converting 96,000 wet st tickets (`σ_scale = 0.1%`) at `w = 4.17%`
with `σ_w = 0.8 pp` inflates `σ(S_dry)` **8.41×** (`92 → 773.5 dry st`) and ticket adjustment **67.2×** (`1.50 →
100.99 dry st`); (2) a near-empty pile (`I_0 = 1,000`, `P = 49,000 ± 1,000`, `S = 50,800 ± 50`, survey `I_1 = 200 ±
1,500`) passes unconstrained `χ² = 0.3075` (`p = 0.5792`) yet outputs **`I_1_hat = −491.78 dry st`**; (3) under
shared bias (`ρ = 2/3, |r| = 3,500, df = 2`), per-SKU block-diagonal WLS passes (`χ² = 4.083, p = 0.1298`) where
true joint WLS rejects (`χ² = 12.250, p = 0.0022`); and (4) `franken_mining@f3134cb2` hard-caps `128` observations
/ `64` constraints in `fmine-numerics/src/reconciliation.rs:28–29` (exceeded by 30 SKUs in one period) and fixes
`[dry_tonnes, contained_metal]` + `GRAMS_PER_TROY_OZ` in `fmine-recon/src/stockpile.rs:17–47`, while
`fmine-numerics/src/reconciliation/nonlinear.rs` already demonstrates Gauss-Newton nonlinear likelihood under
linear extensive conservation (E238–E242, X5 §3.4).

### 17.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| ERP book stock with "shrinkage plug" (INV-P9, DR1:124) | KILL | Prohibited; unresolved closure → conflict. |
| Independent pre-converted dry-mass linear WLS (B2 §3.6, X5 §3.4) | KILL | Drops moisture cov (`8.41×`); replaced. |
| Per-SKU block-diagonal WLS (B5 §6.1, ADJ-X5-3) | KILL | Misses shared bias (`p=.13` vs `.0022`). |
| Pre-audit + nonlinear WLS + full cov + `I≥0` (ADJ-X5-3, IW-04) | SURVIVE | Core M1 `fquarry-tally`; lifts 128/64. |

### 17.3 Decisions

**ADR-TALLY-01 · Append-only `MaterialParcel` custody ledger and single B2→B4→B8 `CustodyTransferEvent`.** Every
physical movement (extraction → ROM → plant → pile layer → railcar/yard → truck load-out → internal plant or
external sale) appends an immutable `CustodyTransferEvent` referencing parent parcels, its domain effect key
and its authorized §33 custody transition (ADJ-X8-1). To close wet-basis billing, freight and severance taxes
against dry-basis physical conservation, idle-capacity absorption (`KAT-AGG-03`) and stripping/lot elimination
(`KAT-AGG-05/11/12`), every transfer carries paired
`as_weighed_wet_st`, `moisture_claim`, `reconciled_dry_st`, `lot_id`, `origin_entity_id`, `stripping_phase_tag`,
`normal_capacity_hours` and `actual_hours`, bound to `(SiteId, LegalEntityId, CustodyNodeId, OperationEpisodeId,
ApprovalRevisionId)` (ADJ-X5-7, ADJ-P-5). Reservation, custody transfer and financial settlement are distinct
states so a 60-st order promise and shipment consume the same 60 st once (ADJ-X8-1). Rail and barge terminals
(FA-2) are ordinary `CustodyNodeId`s conserving originating lots across in-transit moisture change.

**ADR-TALLY-02 · Categorical scale-ticket and belt-scale pre-audit before numerical WLS.** Audit raw field feeds
before running any statistical smoother: check sequence gaps, void/reissue lineage, gross/tare/net arithmetic,
clock alignment, unit/moisture tags, product-code mismatches, internal transfers misclassified as external sales,
missing detention/fuel/minimum-load fees, legal-payload breaches (§20) and missing IRC §613 `end_use_class`
(§25; B2 §6.4, IW-04, ADJ-X8-5). Enforce a circular-meter guard (`G-TALLY-1`) refusing precision claims whenever a
single belt scale supplies both production and stockpile delta. The first field adapter is an independent metrology
export (scale tickets + belt scale, e.g., Command Alkon read-only CSV/JSON), never an ERP balance dump (ADJ-X8-5).
*Why:* Categorical checks preserve transaction identity and the independence assumptions the statistical fit needs.

**ADR-TALLY-03 · Nonlinear (Jacobian) WLS with full shared-bias covariance, dynamic sizing and `I ≥ 0` boundary
testing.** Keep raw wet scale readings, belt totalizers, moisture fractions, survey volumes and density samples
fixed as observations `y`. Fit latent dry mass `d`, water mass `u` and applicable densities by minimizing
`(y − h(z))ᵀΣ⁻¹(y − h(z))` with a constrained Jacobian solver. On matched support, `h(z)` predicts wet mass
`d+u`, wet-basis moisture `u/(d+u)` where defined, and survey volume `d/ρ_dry` or `(d+u)/ρ_wet` on the
registered density basis. Enforce exact node balances on the latent dry and water flows and stocks separately.
Retain off-diagonal shared-bias covariance across SKUs sharing a scale, moisture sample or survey datum
(ADJ-X5-3). For singular covariance, invert on its supported subspace and require zero residual in null
directions. Lift mining's 128/64 limits on day 1 via dynamic dense/sparse Cholesky as tested code (never
re-derived silently). Enforce non-negativity (`I ≥ 0`) natively in the constrained solver paired with a calibrated
`χ̄²` / Monte-Carlo boundary test so routine empty bins never reconcile to negative tons (`−491.78 dry st`) or
trigger false-alarm investigations (ADJ-X5-3).

**ADR-TALLY-04 · Reconciliation, residual attribution and survey posting.** Keep sealed parcel truth,
raw observations, estimated balances and posted values distinct (B2 §6.1, ADJ-E1-29). Preserve full correlated
WLS and the conflict path for failed gross-error or identifiability checks. Register repeated signed residuals
on common metrology support, with dependence in the monitor. `ResidualAttributionGate` examines the observed
discrepancy, rank, residual/power contract and independent causal evidence before naming a physical loss,
bias or fraud. `SurveyPostingGate` admits §25 intents for supported physical corrections or independently
approved, policy-supported estimate revisions. Preserve original observations, the old and new estimate
methods, evidence/support/uncertainty, controller review, value basis and proper accounting period. A residual
alone creates no plug or named loss. Alpha affects attribution testing only (Clause 8).
*Why:* A measurement can improve the estimated closing balance while leaving a loss cause unresolved.

**DESIGN (ADJ-E1-07).** Derive `ReclaimableInventoryView` from ordered pile revisions, live/dead storage, face and
layer access, permitted method, loader geometry/rate/windows, holds and feasible rehandle destinations.
At T0 use declared conservative access fractions, with bounded alternatives for unsupported geometry.
Record deposition segregation and the actual reclaimed parcel's contamination/mixture ancestry.
Re-evaluate its lot revision under §18. Forward the time-indexed view to both campaign and dispatch.
*Why:* Counting a buried lot as immediately available can strand a dispatch or conceal a blend change.

### 17.4 Types and interfaces

**DESIGN** Lives in `fquarry-tally` (`custody`, `recon`, `survey`, `conflict`; M1, ADJ-P-1), consuming
`fquarry-core` units/claims/time (§§8–9), §10 compiled survey geometry (FMT-GEO-1 survey enclosures), and §28
identity edges. Persisted records are `MaterialParcel`, `PileLayer`, `CustodyTransferEvent`,
`SurveySurfaceReceipt`, `ReconciliationReceipt` and `ReconciliationConflict`.

**DESIGN (survey input).** A `SurveySurfaceReceipt` is a typed M1 observation: one survey of one pile revision
against a named base surface, read from a compiled FMT-GEO-1 enclosure. Its volume is a claim with uncertainty
and never a weight observation; reconciliation predicts it from latent mass on a registered density basis
(ADR-TALLY-03). The mining
`fmine-geom::volcert` closed-mesh volume (FACT: R2A-052, `fmine-geom/src/lib.rs:15–16@f3134cb2`) is a lift
candidate only; it enters through a `LiftRecord` in `registries/lifts.toml` (§37.4) and, until admitted, the
compiled enclosure's volume is the only input. *Why:* a survey volume names its datum, base and producer, or a
datum mismatch cannot be refused (G-TALLY-3).

```rust
pub struct SurveySurfaceReceipt {
    pub survey_id: SurveyId, pub pile: PileRevisionRef, pub base_surface: SurfaceRevisionRef,
    pub geometry: GeoArtifactId, // FMT-GEO-1 artifact carrying the survey enclosure (§10.4)
    pub crs_horizontal: CrsRef, pub crs_vertical: Option<VerticalDatumRef>, pub acquired: TemporalStamp,
    pub volume: ClaimRecord, // m³ or yd³ on its declared support, with uncertainty (§8)
    pub producer: GeoProducerRef, pub method: MethodEditionId, pub cut: EvidenceCutId,
}
```

```rust
pub enum DepositionMethod {
    ConicalFixedStacker, RadialStackerLayered, TruckDumpedLift, BinChuteDraw, RailDumpHopper,
}
pub struct ReclaimableInventoryView {
    pub pile: PileRevisionRef, pub cut: EvidenceCutId, pub hold_epoch: HoldEpoch,
    pub window: TimeWindow, pub methods: Vec<ReclaimMethodRef>, pub faces: Vec<FaceLayerAccess>,
    pub loader_limits: Vec<LoaderGeometryRateWindow>, pub feasible_rehandles: Vec<RehandleWitness>,
}
pub struct FaceLayerAccess {
    pub face: FaceId, pub layer: LayerId, pub path: AccessPathRef, pub parcel: ParcelRevisionRef,
    pub reclaimable: CustodyMass, pub support: SupportSpec, pub disposition: AccessDisposition,
}
pub struct RehandleWitness {
    pub blocking_layer: LayerId, pub destination: CustodyNodeId, pub approved_window: TimeWindow,
    pub loader: EquipmentId, pub occupancy: Duration, pub exact_transfer: CustodyMass,
}
pub struct CustodyMass {
    pub quantum: MassQuantumSpecId,
    pub dry_by_component: Vec<(MassComponentId, u128)>,
    pub water: u128,
}
pub struct SignedCustodyMass {
    pub quantum: MassQuantumSpecId, pub dry_by_component: Vec<(MassComponentId, i128)>, pub water: i128,
}
pub struct PileLayer {
    pub layer_id: LayerId, pub parcel_id: ParcelId, pub deposited_at: AggTime,
    pub deposition_method: DepositionMethod, pub exact_mass: CustodyMass,
    pub segregation_psd_variance: ClaimRecord, pub approval_revision_id: Option<ApprovalRevisionId>,
}
pub struct MaterialParcel {
    pub parcel_id: ParcelId, pub lot_id: LotId, pub site_id: SiteId,
    pub legal_entity_id: LegalEntityId, pub custody_node_id: CustodyNodeId,
    pub episode_id: Option<OperationEpisodeId>, pub parents: Vec<ParcelId>,
    pub support: SupportSpec, pub dry_mass_st: ClaimRecord, pub water_mass_st: ClaimRecord,
    pub exact_mass: CustodyMass, pub material_state: MaterialStateDescriptor,
    pub release_state: CustodyReleaseState,
}
pub struct CustodyTransferEvent { // single B2 -> B4 -> B8 hand-off (ADJ-X5-7, ADJ-P-5)
    pub effect_key: DomainEffectKey, pub transition_key: EffectTransitionKey, pub occurred_at: AggTime,
    pub from_node: CustodyNodeId, pub to_node: CustodyNodeId,
    pub source_parcels: Vec<ParcelRevisionRef>, pub destination_parcels: Vec<ParcelId>,
    pub site_id: SiteId, pub operation_episode_id: Option<OperationEpisodeId>,
    pub lot_id: LotId, pub origin_entity_id: LegalEntityId,
    pub approval_revision_id: Option<ApprovalRevisionId>,
    pub as_weighed_wet_st: MeasuredOrAbsent<Qty>, pub moisture_claim: ClaimId,
    pub reconciled_dry_st: ClaimRecord, pub transferred: CustodyMass,
    pub incident: Option<QualityIncidentRef>, pub release: Option<LotReleaseCertificateRef>,
    pub stripping_phase_tag: StrippingPhaseTag, pub normal_capacity_hours: f64,
    pub actual_hours: f64, pub end_use_class: Option<EndUseClass>, pub ticket_ref: Option<ScaleTicketId>,
}
pub struct OrderedCustodyDelta {
    pub occurred_at: AggTime, pub transition_key: EffectTransitionKey, pub lot_id: LotId,
    pub kind: CustodyMovementKind, // Unload | Reclaim | Hold | Release | Loss
    pub exact_delta: SignedCustodyMass, pub simultaneous_evidence: Option<Digest>,
}
pub struct CustodyBinProjection { // keyed by CustodyProjectionId; consumed by §22.4 TerminalCell::on_hand
    pub projection_id: CustodyProjectionId, pub node_id: CustodyNodeId, pub window: TimeWindow,
    pub ordered_events: Vec<OrderedCustodyDelta>, pub held_dry_st: Qty, pub held_water_st: Qty,
    pub peak_occupancy_dry_st: Qty, pub bulk_density_claim: Option<ClaimId>,
}
pub enum AttributionDisposition { Unresolved, AnomalyUnattributed, Supported(AttributionEvidenceRef) }
pub enum SurveyPostingBasis {
    SupportedCorrection(PhysicalCorrectionRef),
    ControllerApprovedEstimateRevision(EstimateRevisionRef),
}
pub struct ResidualAttributionGate {
    pub residual_history: ResidualMonitorRef, pub diagnostic_rule: MonitorSpecRef,
    pub evidence: EvidenceCutId, pub disposition: AttributionDisposition,
}
pub struct SurveyPostingGate {
    pub cut: EvidenceCutId, pub period: AccountingPeriod, pub intent_basis: Option<SurveyPostingBasis>,
    pub quantity_estimation: QuantityEstimateDisposition, pub physical_attribution: AttributionDisposition,
    pub valuation: ValuationDisposition, pub recognition: RecognitionDisposition, pub posting: PostingDisposition,
    pub estimate_history: EstimateRevisionChainRef, pub controller_policy: AccountingPolicyRef,
}
pub enum ReconStatus { Reconciled, ProvisionalLowRedundancy, Conflicted }
pub struct ReconciliationReceipt {
    pub receipt_id: ReconReceiptId, pub site_id: SiteId, pub window: TimeWindow,
    pub status: ReconStatus, pub raw_obs_count: usize, pub constraint_count: usize,
    pub rank: usize, pub dof: usize, pub global_chi2: f64, pub boundary_p_value: f64,
    pub mdb_by_bias_mode: Vec<(BiasModeId, Qty)>, pub power_at_material_bias: f64,
    pub covariance_revision: RevisionId, pub attribution: ResidualAttributionGate,
    pub posting_assessment: SurveyPostingGate,
    pub conflicts: Vec<ConflictId>, pub evidence_hashes: Vec<Digest>,
}
pub trait TallyService {
    fn audit_tickets(&self, batch: TicketBatchRef, cut: EvidenceCutId) -> Result<TicketAuditReport, Refusal>;
    fn reconcile_window(&self, req: ReconRequest) -> Result<ReconciliationReceipt, Refusal>;
}
```

### 17.5 Invariants and guards

- **INV-TALLY-1 (Exact dry-solids and water custody, zero plug).** Use checked integer arithmetic in
  registered canonical mass quanta per component. Record unit/quantum provenance and use §12.4 decimal strings.
  Source and destination sums agree exactly under subdivision, reorder and retry. The numerical conservation
  account in §16.5 closes before custody promotion, with no material or economic credit for residuals (INV-P9).
  Meter and survey observations may remain fractional claims. Estimates and accounting dispositions cannot
  mint stock. A separately supported custody correction follows the ordinary dated effect and exact balances.
  `CustodyBinProjection` (`CustodyProjectionId`) exposes ordered intra-window unload/reclaim sequencing, peak
  occupancy including held lots (`CustodyReleaseState`), and compatible bulk-density evidence so §22.4 terminal
  bin caps enforce event-order occupancy rather than window-closing stock alone (missing density or unproved
  simultaneous handling holds the batch).
- **INV-TALLY-2 (Single consumption across reservation, custody and settlement).** Reserve against free stock.
  On fulfillment, atomically settle the corresponding reserved amount, debit source parcels and credit the
  destination, with one durable custody event per authorized `EffectTransitionKey`. Derive it under §33 from the
  effect, custody phase and authoritative ticket event and revision, or durable movement event for an unweighed
  leg. A distinct authorized partial consumes only its portion of the outstanding reservation. Settlement reads
  custody and applies no stock debit. The common `DomainEffectKey` links the reservation and its transitions.
  Exact retries return committed receipts and payload changes at a committed transition conflict (§§13, 33,
  ADJ-X8-1). Internal transfers never book as external sales. Unweighed legs carry a typed absence for the scale
  reading. §20 and §25 refuse any scale-based action that needs that absent observation.
- **INV-TALLY-3 (Identifiable attribution only).** Bias attribution requires full-rank observable Jacobian, posterior
  bias correlation `|corr| ≤ 0.8` and reported `MDB` power; rank-deficient or low-power closures emit bounds or
  `ProvisionalLowRedundancy`, never pinpoint blame (B2 §6.4, E225).
- **INV-TALLY-4 (Estimate, attribution and accounting separation).** Propagate raw moisture and density
  covariance through the Jacobian. A noise-only or significant-but-unidentified residual creates no named loss
  or automatic journal entry. Under a fixed evidence cut and accounting policy, changing alpha alone yields
  identical accounting intent and balances. Policy-supported estimates preserve uncertainty and their revision chain.
- **INV-TALLY-5 (Reclaim bounds).** Reclaimable quantity cannot exceed exact free physical quantity. Shared
  loader, rehandle and destination occupancy are reserved once at the selected cut. Holds and access changes
  invalidate stale views. A mixed reclaimed parcel creates new lineage and requires lot re-evaluation.
- **G-TALLY-1 (Categorical pre-audit & circular-meter guard).** Blocks numerical reconciliation on unresolved
  ticket sequence gaps, duplicate/void errors, wrong-SKU/internal-sale miscodes or circular single-meter topologies
  (`FQUARRY-REF-850`).
- **G-TALLY-2 (Identifiability & covariance rank guard).** Checks augmented Jacobian rank, covariance PSD validity
  and bias correlation before attribution (`FQUARRY-REF-851`).
- **G-TALLY-3 (Survey evidence and posting admission).** Verify compatible CRS, datum and base (§10). Admit
  the supported correction or controller-approved estimate workflow under §25's policy. Refuse a raw residual
  plug, absent authorization or mismatched datum (`FQUARRY-REF-853`). The attribution gate decides the loss cause.
- **G-TALLY-4 (Reclaim witness).** Require an attainable path and dated loader/rehandle schedule under present
  revisions and holds before a lot contributes to immediate supply (`FQUARRY-REF-854`).

### 17.6 Refusals

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-117 | 3 | Manufactured mass, negative stock or unclosed bal |
| FQUARRY-REF-850 | 6 | Ticket/belt gap, void, wrong SKU or circular |
| FQUARRY-REF-851 | 4 | Rank deficit, `abs(corr)>0.8` or low MDB |
| FQUARRY-REF-852 | 6 | Gross-error `χ²` or `I≥0` fail (`Conflicted`) |
| FQUARRY-REF-853 | 3 | Unsupported residual posting, missing approved basis or datum/base mismatch |
| FQUARRY-REF-854 | 4 | Reclaim route, loader, destination or current hold evidence missing |

Scoped recovery commands

- FQUARRY-REF-117
  `fquarry inventory reconcile --site ID --window FROM..TO --alpha ALPHA`
- FQUARRY-REF-850
  `fquarry tally audit-tickets --batch ID --explain`
- FQUARRY-REF-851
  `fquarry evidence rank-measurements --site ID --decision tally --budget USD`
- FQUARRY-REF-852
  `fquarry inventory inspect-conflict --conflict ID`
- FQUARRY-REF-853
  `fquarry inventory survey-check --survey ID --base-rev ID`

- FQUARRY-REF-854
  `fquarry inventory inspect-reclaim --pile ID --window FROM..TO --cut DIGEST`

### 17.7 Verbs

```text
fquarry tally ingest-tickets --site ID --batch PATH --adapter command-alkon|csv --json
fquarry tally audit-tickets --batch ID --explain --json
fquarry inventory reconcile --site ID --window FROM..TO --alpha ALPHA --json
fquarry inventory inspect-conflict --conflict ID --json
fquarry inventory transfer --event-file PATH --expect-head DIGEST --mandate ID --json
fquarry inventory survey-check --survey ID --base-rev ID --json
fquarry inventory inspect-reclaim --pile ID --window FROM..TO --cut DIGEST --json
```

**DESIGN** Envelopes return `ReconciliationReceipt` (status, rank, `χ²`, constrained boundary `p`, MDB by bias
mode, attribution and posting dispositions), reclaim view, transfer digests, ticket audit and `next_actions`
(e.g., request independent check-weighing, paired bulk-density sample, or ticket correction draft). In `Sim`,
agents commit transfers against exact admitted custody under a mandate. `Replay` re-runs receipts deterministically.
`Shadow` ingests read-only tenant scale tickets, belt logs and survey TINs, producing private `TicketAuditReport`
and `PreparedEffect` correction drafts without touching scale-house OT or ERP; `Reality` never invents site
stockpiles from public data.

### 17.8 Gates and kills

- **TARGET · GATE-TALLY-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-13/BD-029`; `date moves (KILL-TALLY-COV)`).** Each
  stage requires independent verifier `GateVerdict::Pass` (`ADJ-R1-2/3`); M0 has no narrowing fallback (`none: date
  moves`), and M1 moves the date while `KILL-TALLY-COV` contains attribution (§§45.1, 45.3):
  1. *M0 exit deterministic fixtures (`WP-10/BD-021`, `B2_refuters.py`, `x5_b2_audit.py` §5):* reproduce R2 linear
     replay (`99,600.3007 / 92,001.5036 / 7,598.7971 dry st`, `χ² = 0.355288, p = 0.551135`),
     injected 12,000 dry st gross error
     (`χ² = 12.790377, p = 0.000348`, `MDB_80 = 11,467 dry st`, `2.46%` power at 2,000 dry st), rank-1→rank-2
     reference-row lift, and moisture-covariance `8.41×` ticket SD inflation (`92 → 773.5 dry st`). On the
     §17.1 empty-pile fixture, require the constrained optimum in dry st
     `(P, S, I₁) = (49798.00499, 50798.00499, 0)` to within `0.01 dry st`, conserved latent balances, an exact
     promotion control and WLS objective `0.65618177` within `1e-6`. Calibrate boundary significance with the
     registered constrained null: with one active non-negativity bound and one balance, the null is
     `χ̄² = ½χ²₁ + ½χ²₂` (exact weights for a single linear inequality, DESIGN under ADR-TALLY-03). DERIVATION:
     `p = ½·P(χ²₁ > 0.65618177) + ½·P(χ²₂ > 0.65618177) = ½·0.417911 + ½·0.720298 = 0.569104`, a pass at
     `α = 0.01`, so the empty bin raises no gross-error alarm. A seeded Monte-Carlo replication registered by
     BD-021 agrees within its registered binomial error.
     Require shared-bias `ρ = 2/3` joint `χ² = 12.250 (p = 0.0022)` rejection and refuse an unsupported
     residual posting (`FQUARRY-REF-853`). Reserve 60 of 100 dry st, fulfill, retry after lost acknowledgment
     and settle. Require 40 dry st remaining and one custody event. Also split the
     same 60-st reservation into 35 and 25 dry st under one effect key and two authorized custody transitions.
     Require residual reservations of 25 and 0 dry st, two durable custody events after retrying the second,
     40 dry st remaining after settlement and zero extra stock debits on retry or settlement. A stale second
     reservation and a changed-payload fulfillment both conflict. An unweighed internal leg preserves absence.
  2. **KA-AGG-18** (synthetic reclaim). Bury 100 dry st of qualified material under 50 dry st with a separate
     destination. At 50 dry st/h and a 1 h horizon, clear 50 and deliver zero buried stock. At 3 h with the
     destination and loader admitted, reclaim 100 after clearing 50. Verify 150 total conserved dry st plus
     matching water and lineage. Mutate the rehandle destination, hold epoch or segregation assumption.
  3. *Estimate and attribution control (Clause 8):* under the stipulated Gaussian model, independent
     10,000 ± 500 dry st and 9,800 ± 500 dry st (SDs) give `(10,000 + 9,800)/2 = 9,900 dry st`
     with variance `500²/2 = 125,000 dry st²`. A controller-approved policy can select that estimate,
     retaining both input claims and prior estimate, with zero physical-loss debit. A residual of −200 st,
     or a significant unexplained residual, cannot alone support theft or a plug. Hold evidence/policy fixed
     while varying alpha and expect identical book intent. Accumulate ten −20 dry st observations as
     −200 dry st in the signed monitor without posting them. Keep KAT-AGG-04's supported correction.
  4. *M1 exit calibration, negative control & trace (`WP-13/BD-029`, E226, L12):* across `≥ 200` independent
     replicates of seeded belt-scale drift (+4%) and moisture/density bias, require `85–95%` empirical 90% interval
     coverage (kill band `80–97%`), `≥ 80%` detection power at the predeclared material bias, `0` silent plugs, a
     **dead-detector negative control** proving failure when gross-error testing is disabled, and the Tally
     custody/reconciliation trace (the full 6-link signed wedge trace exits under `GATE-GYM-01`, `WP-17/BD-041`).
- **KILL-TALLY-COV.** If empirical 90% interval coverage remains outside `80–97%` after one documented covariance
  fix or the dead-detector control passes spuriously, disable automated attribution. Hold affected piles at
  residual-only `Conflicted` intervals and withhold clean Tally-backed close until requalified. Any separately
  supported accounting estimate still requires its own §25 workflow.

### 17.9 OPEN

| ID | Owner | Due | Fail-closed default |
|---|---|---|---|
| OPEN-TALLY-1 | Metrology lead | M2 | Sensor errors use wide priors; bias blame refused if MDB power < 80%. |
| OPEN-TALLY-2 | Field ops lead | M2 | Cone segregation uses wide bounds until toe-vs-face sieve samples exist. |

### 17.10 What it does not claim

Tally does not certify legal-for-trade scale calibration (NIST Handbook 44 inspections remain with weights-and-
measures authorities), audit physical inventory under GAAP/PCAOB standards, or modify scale-house/ERP records
(`regulatory_compliance_claim = false`, `execution_authorized = false`). A low `χ²` statistic with poor MDB power
never proves absence of theft or scale drift.

## 18. Quality, specifications and source approvals

### 18.1 What it owns and decisions served

**DESIGN** This subsystem is the single owner of material qualification, test-method semantics, specification
checking, blend-additivity law, state DOT source-approval state machines (`ApprovalRevision`), and the local
aggregates materials database (`aggdb`). A QC manager, materials engineer, dispatcher or commercial desk uses it
daily to test whether a physical lot (§17) can legally release against a DOT or commercial specification, weekly
to evaluate candidate blends and detect borderline drift inside lab reproducibility bands before shipping a
failing load, and semi-annually to track expiring source approvals and screen highway-grade eligibility in M&A or
metro reachability (§30).

**FACT** "Approved aggregate" is not "rock" (DR1:47–49): DOJ merger complaints confirm that metros with many pits
frequently hold only 2–4 DOT-qualified suppliers for a given highway specification (E784–E794). Peak temporary
project economics (`KA-AGG-04`, `DR1:335`: 400k st, shift/staging/delay cost `$1.58M`, net `$1.62M`) are
anchored on their source capacity inputs in §16 (`ADJ-X2-3`), while §18 gates spec eligibility and lot release
on dated DOT approval and assay fixtures (`GATE-QUAL-01`).

**FACT (DOT catalogue identity — L21).** State DOT ratings are program-, table- and edition-scoped (E384, E387,
E390, ADJ-X1-2, and the rows that each item cites):
- *TxDOT AQMP (`Tex-499-A`):* June 30, 2026 `CRSQC` (SHA-256 `79906cfa...`, 205 rows: the 204 of E389 and one whose
  producer code has six digits) and `BRSQC` (SHA-256 `67a9735a...`, 127 rows: 122 in Tables 1–9, 3 in Table 10, 2
  in Table 11) sample rated sources at least twice yearly and expressly retain project-level QA for unrated
  requirements and `*`-flagged cells (E289, E384–E389, E700–E701). `BRSQC` splits soundness into
  `RSSHM / RSSST / RSSMS` while `CRSQC` prints `RSSM` (E390 PARTIAL), and `CRSQC` contains an erratum on `FA-RSAI`
  (E387). Joining the full concrete `CRSQC` to `BRSQC` (hot-mix and surface treatment) Tables 1–9 on
  `(producer_code, material_code)` gives 65 matched keys: **57/65 differ on RSLA, 50/65 on RSMD, 54/65 on RSAI,
  and 64/65 differ on at least one** (R12 corrected, ADJ-X1-2, X1 §1). Key `0050317/018` carries `31*` HMA and `36*`
  ST soundness versus `12` concrete, proving per-property project flags. `CRSQC` omits the CoTE reporting unit;
  `Tex-428-A` measures **concrete** specimens in `10⁻⁶ in./in./°F`, never raw rock directly (X1 §1, ADJ-X1-2).
- *WSDOT, SCDOT & multi-state sources:* WSDOT 2026 `ss.pdf §9-03.8(1)` (Standard Specifications M 41-10, B2:512;
  App. E `wa.wsdot`) sets HMA wear `≤ 30%` LA (500 rev),
  degradation `≥ 30` (wearing) / `≥ 20` (non-wearing) and Sand Equivalent `≥ 45`; dated report `PS-B-344` lists
  `LA 12`, `Deg 81`, HMA Wearing Course approved, Riprap **expired `2026-08-20`**, ASR `0.52` (14-day) / `0.034`
  (1-yr) and omits Sand Equivalent — proving per-use expiries and incomplete-criterion checks (E889, X5 audit
  #16). SCDOT QPL 2 (2026-09-30, 126 SCDOT numbers across SC/NC/GA/VA, E866, E919, X5 audit #17) reports LA
  (gradings B, C), absorption, three specific gravities, 5-cycle soundness (3 cuts) and Sand Equivalent. Caltrans
  APP (40 sources, `≤ 1 yr` expiry, E879), NCDOT HiCAMS (E917), INDOT CAPP (E923) and Iowa IM T203 (E924) extend
  cross-border reach. By contrast, ADOT's environmental clearance list (E899 PARTIAL) and KYTC's Aggregate Source
  Book (E925) are NOT approved products lists.

**FACT (methods, blends & FrankenSim `matdb`).** ASTM C136/C136M points to C117 for washed `<75 µm` fines (X5
audit #15), and FHWA T 5040.37 puts recycled concrete aggregate (RCA) specific gravity 5–10% lower and absorption
higher than virgin stone (E395). Older ASTM C33/C1293/C131/D6928/AASHTO T380 limits and precision figures stay
`[U]` (E392–E393, E702–E705) until verified against licensed editions. On blend arithmetic (`B2_refuters.py`,
`x5_b2_audit.py` §6): 60 dry st at 20% C117 fines + 40 dry st at 5% yields `14.0%`, while eligible shape fractions
of 40 dry st at 25% + 20 dry st at 5% yield `11/60 = 18.33%`; for specific gravity, `G_sb,SSD` requires `M_SSD` in
its numerator (`2.7246`), whereas `M_OD` divided by bulk displacement yields `G_sb,OD` (`2.6765`) and OD-weighted
harmonic gives wrong `2.7235` (ADJ-X5-6). FrankenSim `seed-v1` (`1db0c11699`) holds 873 packs and 6,397 claims
(97.20% `unstated` uncertainty, E297–E300 CORRECTED), zero ASTM/AASHTO aggregate test keys (E304; one
method-unspecified Jining granite pack E264 CORRECTED, E308), compiler semantics v13 (E319), and
`matdb_pack.rs:1485–1512` refuses mixed source profiles and any v2+ manifest with `constitutive-v1` (R3, ADJ-X1-1).

### 18.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Flat ratings without `agency_catalog_program` or `*` (L21, R12) | KILL | Corrupts 64/65 TxDOT keys; bind ID. |
| Mass-weighted avg of LA, soundness, Micro-Deval, ASR (E204–E205) | KILL | Refused (`FQUARRY-REF-115`); blend test. |
| Single v3 + `constitutive-v1` `aggdb` pack (B1, R3, ADJ-X1-1) | KILL | Ship paired v3 material + v1 const. |
| Dual gate + local `aggdb` + precision + 3-way check (ADJ-X1-1/2) | SURVIVE | M0 `contract`; M1 `materials`. |

### 18.3 Decisions

**ADR-QUAL-01 · Separate source-approval state machine and lot-assay gate; single ownership.** Keep qualification
types in `fquarry-core::contract`, landing at M1 with the §18.4 owners, and all qualification, method, spec, approval
and `aggdb` logic inside one crate `fquarry-materials` from M1 (ADJ-P-1, ADJ-X5-7). Model DOT authorization as an
effective-dated state machine `ApprovalRevision` on `(SiteId, BenchOrDomain, ProductUse, DotAuthority, Program)` with
states `{Qualified, ConditionalProjectTest, Suspended, Expired, EnvironmentalClearedOnly, DirectoryOnly}` (IW-07). A
lot releases to a governed use when an effective approval covers the requested site, source, program and use at ship
time, and lot-level evidence satisfies all applicable criteria. `ConditionalProjectTest` additionally requires the
matching project, spec revision, lot sampling evidence and each required project test or acceptance receipt. Re-run
against actual ship time and current hold/approval epoch at fulfillment (§§20, 33).
Trap non-APL catalogues (ADOT clearance, KYTC Source Book) as `EnvironmentalClearedOnly` / `DirectoryOnly`, never
`Qualified` (`FQUARRY-REF-116`).
*Why:* An approval establishes eligibility at source scope, while lot evidence establishes shipment conformance.

**ADR-QUAL-02 · Strict property additivity, physical-basis and false-friend law.** Enforce seven method-bound
aggregation classes across every blend preview and `SpecCheck` (B2 §6.3, ADJ-X5-6):
1. *Dry solids, water & matching-bin dry sieve mass:* extensive addition on declared sieve alignment; cumulative
   percent passing is monotone non-decreasing with aperture.
2. *Measured washed fines and clay mass:* add actual component mass on compatible dry denominators and support.
   Keep ASTM C117 `<75 µm` fines distinct from dry C136 sieve. Sand Equivalent (a sediment-height ratio),
   plasticity, MBV and organic response default to non-additive, as do other response indices.
3. *Moisture:* add water and dry solids separately; derive wet-basis `w/(w+d)` or dry-basis `w/d` with sample time,
   keeping free surface water, absorbed water and slurry water distinct.
4. *Shape (flakiness, ASTM D4791 flat/elongated):* add flagged quantity and eligible denominator separately under
   identical ratio (`2:1 / 3:1 / 5:1`), size grouping and explicit `ShapeBasis::{Mass, Count}` (ADJ-X5-6).
5. *Specific gravity & absorption (C127/C128):* sum displacements on compatible particle-gravity basis; **`G_sb,SSD`
   uses `M_SSD` in its numerator** and `G_sb,OD` uses `M_OD`, obeying `G_sb,SSD = G_sb,OD (1 + A)` and
   `G_sb,OD ≤ G_sb,SSD ≤ G_sa`; particle SG never substitutes for loose bulk stockpile density (§17).
6. *Non-additive durability (`LA C131/C535`, `C88` Na/Mg soundness, `D6928` Micro-Deval, `T279` polish, `C1260/
   C1293` ASR, `C586` ACR):* refuse mass-weighted averaging for acceptance (`FQUARRY-REF-115`); allow calibrated
   blend response only inside a witnessed envelope or require a representative blend test.
7. *False-friend & cross-method ban:* refuse `C131↔C535`, `Na2SO4↔MgSO4`, `C1260→C1293`, `D2419↔MBV`,
   ball-mill `Wi↔crushing Wi`, crystal density `↔` rock SG, `PlasticityIndex::NonPlastic` coerced to `0`, and
   method-unspecified granite cards (`FQUARRY-REF-116`, B1 §6.4).
Each property key registers a method-specific `MixtureLaw`. Admit a representative blend test or an independent
response model whose support covers specimen preparation, denominator, materials, blend fractions and interactions.
Where dated acceptance requires testing, predictions inform design only (Clause 2).
*Why:* A matching method or a property category does not establish an additive mixture law.

**ADR-QUAL-03 · Program-scoped catalogue identity and dual-pack `aggdb` bundle.** Every TxDOT or state-DOT card in
`aggdb` carries mandatory `CatalogClaimIdentity`: issuer, `agency_catalog_program`, table, column, method edition,
string producer and material codes, publication/validity dates and per-property project flag (`*`) (ADJ-X1-2).
Ship `aggdb` as a genuine `frankensim.matdb-manifest.v3` (`material-tsv-v1`) pack **plus** a separate v1
(`constitutive-v1`) pack for empirical correlations (Whiten, Karra, Bond `Ai`, PPV), linked by an
`AggdbBundleManifest` (ADJ-X1-1, R3). Local-first packs under `data/aggdb/local/` carry full 32-byte BLAKE3 usage
receipts (fixing `fs-matdb`'s 8-byte display truncation, B1 §6.4) and run immediately in M0–M1; upstream-eligible
packs under `data/aggdb/upstream/` follow a separate owner-routed feeder path under T1/T2/T3 licence gates without
ever writing to `frankensim/data/matdb` directly (E381, ADJ-X1-1). Refuse numeric CoTE calculation until its unit
is verified (`OPEN-MATDB-1`, `FQUARRY-REF-204`), and cap any claim derived from `aggdb`/`matdb` at `Estimated`
(`FQUARRY-REF-210`).
*Why:* the same producer and material code means different tests under different DOT programs, and a pack that
loses the program or the per-property flag would let a soundness value approved for HMA qualify concrete.

**ADR-QUAL-04 · Method-precision packs and three-valued `SpecCheck`.** Because `matdb_pack.rs` admits only scalar
confidence intervals in claim `uncertainty`, never pack ASTM repeatability (`s_r`), reproducibility (`s_R`) or
`d2s` into a test claim's uncertainty record, and never treat method precision as lot uncertainty (ADJ-X1-2, B1
§6.4). Author dedicated downstream `MethodPrecisionPack`s (`data/aggdb/local/`, citing public syntheses, never
redistributing copyrighted ASTM text) keyed by `(method, edition, statistic_basis, level_range)` with nonnegative
`s_R² − s_r²` and lab-level bias terms. Evaluate specifications with three-valued `SpecCheckOutcome::{Pass, Fail,
Indeterminate}`: return `Indeterminate` (`FQUARRY-REF-871`) when required evidence is absent or an internal guard
band overlaps a limit. Take the acceptance protocol from the exact spec/edition and project record. Use `1.96 s_R`
only in a registered internal screening rule supported by that method's precision data. Model lot sampling
uncertainty separately. A missing Sand Equivalent remains indeterminate (`PS-B-344`). File upstream ask
**UA-FSIM-1** for a native `method-precision-v1` profile and `AggregateTestContext` in FrankenSim `matdb`.

**DESIGN (ADJ-E1-08, Clause 6).** A `ProductionCapabilityCertificate` establishes supported source/process
capability for a product and use on an admitted schedule. §20.4 owns the `ConditionalPromise` that §22 consumes.
`ConditionalPromise`, `FutureSupplyBasis` and `AssayRequirement` are contract types in `fquarry-core::contract`:
BD-027 lands them at M1 and BD-035 consumes them (DESIGN). *Why:* `fquarry-materials` and `fquarry-market` both
read the promise, and neither domain package may depend on the other (§36).
A manufactured promise carries the `ProductionCapabilityCertificateRef`, the `FeasibleScheduleRef` and the
encumbered slot (`FutureSupplyBasis::Manufactured`), on the same KA-AGG-18/19 cuts. It binds reserved capacity,
operating sequence, assay and acceptance lead times, expiry and a feasible fallback. An actual lot receives a
`LotReleaseCertificate` after checking dated approval, exact lot revision, eligible use and current holds.
Each object binds the same business-effect identity. Convert future capacity into a physical reservation with
one atomic §33 transition consuming the slot and claiming actual reclaimable quanta. Pending, late or failed
assays confer zero shipment authority. Trigger the recorded fallback at its own cut and preserve prior evidence.
Immediate eligible stock follows the ordinary reservation path.
*Why:* Capacity commitment and shipment release require different evidence at different times.

**DESIGN (ADJ-E1-28, B06).** Start a `QualityIncident` from an assay correction, contamination, durability finding
or approval suspension. Walk actual split, blend and custody edges over the affected dates. Track suspected,
supported and excluded populations by lot revision, shipment, remaining stock, recipient and project. Use
§33 holds. Distinguish installed exposure, returnable material, rework and disposal. Append returned custody,
replacement, credits, claims and insurance as new events while preserving the original release. Later tests
update the same incident. Issue authorized workpapers for human review and retain the no-actuator boundary.
*Why:* New evidence can change usable inventory and obligations after shipment.

**DESIGN (ADJ-E1-33, FP-3).** Use an authorized, purpose-limited test pack to evaluate aggregate gradation,
shape, texture, fines and absorption jointly with a receiving mix. Start with concrete, then qualify asphalt or
stabilized base at their own support. Compare cost per accepted functional unit, such as a cubic metre of
concrete under named fresh and hardened requirements. Include binder, water, admixture, transport, handling
and rejection. Report customer value, producer external cash and physical service, material, energy and
lifecycle consequences independently. Qualify candidate sibling solvers through §37's typed exchange seams.
*Why:* A cheaper aggregate can increase the supported cost of accepted concrete.

### 18.4 Types and interfaces

**DESIGN** Contract types live in `fquarry-core::contract` and evaluators/readers in `fquarry-materials`
(`aggdb`, `methods`, `specs`, `qualification`, `approvals`, `blend`; M1, ADJ-P-1). Persisted records are
`ApprovalRevision`, `LotAssayRecord`, `ProductSpec`, `MethodPrecisionPack` and `AggdbBundleManifest`.
The contract types land at M1 with their first producers. BD-026 adds `CatalogClaimIdentity` and
`AggdbBundleManifest`, BD-027.03 the spec, mixture and lot-assay types, and BD-027.01 the method and precision-pack types. BD-027.02 adds `ApprovalState`, `ApprovalRevision`,
`QualificationRequest` and `QualificationReceipt`. BD-027 adds the certificates, the requests, the
`QualificationService` trait and the §20.4 promise types. The M0 batteries (BD-021.07, BD-021.08) check the wire
bytes with verifier-local mirrors. *Why:* no M0 bead produces these records, and an independent battery must not
share the producer's types.

```rust
pub enum ShapeBasis { Mass, Count } // ASTM D4791 explicit basis (ADJ-X5-6)
pub enum MixtureLaw {
    ExtensiveComponentMass { component: MassComponentId, denominator: DenominatorBasis },
    RatioWithEligibleDenominator { basis: ShapeBasis },
    DisplacementHarmonicSg { numerator_basis: SgNumeratorBasis }, // OvenDry | Ssd
    NonAdditive { admitted_response: Option<BlendResponseModelRef> },
    CategoricalApproval,
}
pub struct PropertyMixtureContract {
    pub property: PropertyKey, pub method_edition: MethodEditionId, pub law: MixtureLaw,
    pub support: SupportSpec, pub evidence: Vec<ClaimId>,
}
pub struct CatalogClaimIdentity {
    pub issuer: AuthorityId, pub agency_catalog_program: ProgramKey,
    pub table_id: String, pub column_id: String, pub method_edition: MethodEditionId,
    pub producer_code: String, pub material_code: String, // string IDs; preserve leading zeros
    pub published_at: ObservationTime, pub valid_until: Option<ObservationTime>,
    pub project_testing_flagged: bool, // per-property '*' flag
}
pub enum ApprovalState {
    Qualified, ConditionalProjectTest, Suspended, Expired, EnvironmentalClearedOnly, DirectoryOnly,
}
pub struct ApprovalRevision {
    pub revision_id: ApprovalRevisionId, pub site_id: SiteId, pub domain_id: Option<DepositDomainId>,
    pub catalog_id: CatalogClaimIdentity, pub product_use: ProductUseId, pub state: ApprovalState,
    pub effective: HalfOpenInterval, pub source_snapshot: SourceSnapshotId,
    pub supersedes: Option<ApprovalRevisionId>,
}
pub enum SpecCheckOutcome {
    Pass { margin_by_criterion: Vec<(CriterionId, f64)> },
    Fail { breached: Vec<CriterionBreach> },
    Indeterminate { gaps: Vec<CriterionGap>, recommended_test: MethodEditionId },
}
pub struct AggdbBundleManifest {
    pub bundle_id: BundleId, pub source_root_digest: Digest, pub material_pack_v3_digest: Digest,
    pub constitutive_pack_v1_digest: Digest, // separate v1 constitutive-v1 (ADJ-X1-1)
    pub selector_index_digest: Digest,               // canonical CatalogClaimIdentity+property index (§37.4)
    pub compiler_pin: SourcePin, pub compiler_binary: Digest,
    pub compiler_semantics_version: u32, pub edition: EditionId,
    pub usage_receipt_blake3: [u8; 32], pub licence_tier: LicenceTier, pub rights: UseScopeRef,
}
pub struct QualificationRequest {
    pub lot: LotId, pub lot_revision: RevisionId, pub spec: ProductSpecId, pub spec_revision: RevisionId,
    pub product_use: ProductUseId, pub project: Option<CustomerProjectId>,
    pub ship_at: ObservationTime, pub evidence_cut: EvidenceCutId,
}
pub struct QualificationReceipt { // persisted in fquarry-core::contract; consumed by §§18, 20, 30
    pub receipt_digest: Digest, pub request: QualificationRequest, pub outcome: SpecCheckOutcome,
    pub approval_revision: Option<ApprovalRevisionId>, pub cited_assays: Vec<RevisionId>,
    pub cited_acceptances: Vec<RevisionId>, pub valid_window: Option<HalfOpenInterval>,
    pub no_claim: NoClaimFlags,
}
pub struct ProductionCapabilityCertificate {
    pub capability: CapabilityId, pub effect: DomainEffectKey, pub schedule: FeasibleScheduleRef,
    pub sources_and_process: SupportedRegimeRosterRef, pub product_use: ProductUseId,
    pub project: Option<CustomerProjectId>, pub spec_revision: RevisionId, pub cut: EvidenceCutId,
    pub eligible_slots: Vec<CapacitySlotRef>, pub validity: HalfOpenInterval, pub no_claim: NoClaimFlags,
}
pub struct LotReleaseCertificate {
    pub effect: DomainEffectKey, pub qualification: QualificationReceiptRef, pub parcel: ParcelRevisionRef,
    pub product_use: ProductUseId, pub hold_epoch: HoldEpoch, pub valid_window: HalfOpenInterval,
    pub cut: EvidenceCutId, pub converted_promise: Option<ConditionalPromiseRef>, pub no_claim: NoClaimFlags,
}
pub enum PopulationDisposition { Suspected, Supported, Excluded }
pub struct AffectedPopulation {
    pub genealogy: ParcelGraphRevisionRef, pub time_support: TimeWindow,
    pub members: Vec<AffectedParcelOrShipment>, pub cut: EvidenceCutId,
}
pub struct AffectedParcelOrShipment {
    pub parcel: ParcelRevisionRef, pub original_release: Option<LotReleaseCertificateRef>,
    pub shipment: Option<ShipmentRef>, pub recipient_project: Option<CustomerProjectId>,
    pub mass: CustodyMass, pub location_status: InstalledReturnableOrRetained,
    pub disposition: PopulationDisposition, pub evidence: Vec<ClaimId>,
}
pub struct QualityIncident {
    pub incident: IncidentId, pub trigger: ClaimId, pub population: AffectedPopulation,
    pub prior_revision: Option<RevisionId>, pub remedies: Vec<IncidentRemedyEventRef>,
    pub installed_exposure: Option<ContingentObligationRef>, pub use_scope: UseScopeRef,
}
pub struct DownstreamPerformanceContract {
    pub authorized_mix_pack: LocalMixTestPackRef, pub use_scope: UseScopeRef,
    pub support: SupportSpec, pub slate: JointSlateRef, pub recipe: ReceivingMixRevisionRef,
    pub functional_unit: FunctionalUnitRef, pub required_tests: Vec<MethodEditionId>,
    pub evaluation_panel: HeldPanelRef, pub uncertainty: UncertaintySpecRef, pub grant_expiry: AggTime,
}
pub struct DownstreamPerformanceReceipt {
    pub contract: DownstreamPerformanceContractRef, pub performance: Vec<CriterionDisposition>,
    pub customer_cost: FunctionalCostClaimRef, pub producer_cash: ExternalCashClaimRef,
    pub resource_and_service: Vec<ClaimId>, pub pareto_comparison: ComparisonReceiptRef,
    pub no_claim: NoClaimFlags,
}
pub trait QualificationService {
    fn evaluate_use(&self, req: QualificationRequest) -> Result<QualificationReceipt, Refusal>;
    fn issue_capability(&self, input: CapabilityRequest) -> Result<ProductionCapabilityCertificate, Refusal>;
    fn verify_release(&self, input: ReleaseRequest) -> Result<LotReleaseCertificate, Refusal>;
    fn preview_blend(&self, inputs: &[(LotId, Qty)], spec: ProductSpecId) -> Result<BlendPreview, Refusal>;
}
```

Map simulated shipment time to `ObservationTime` through the registered SiteCalendar and world cut (§9).
A receipt can represent absent approval or unresolved validity. Release requires a passing receipt bound to
the exact approval revision and a proved eligibility window through shipment.

### 18.5 Invariants and guards

- **INV-QUAL-1 (Dual source-and-lot gate).** A `QualificationReceipt` binds request, outcome, `ApprovalRevision`,
  cited assay/acceptance revisions and earliest expiry. A physical reservation requires `Pass` on the exact
  dated use, bound in a `LotReleaseCertificate`. Future conditional capacity stays separate.
  Accept active `Qualified` and successfully discharged `ConditionalProjectTest` under ADR-QUAL-01. Recheck the
  receipt and scoped epochs in §33 before §20 releases stock (INV-P6, E289, E701, E889).
- **INV-QUAL-2 (Non-additive & physical-basis integrity).** Every blend preview enforces its `MixtureLaw`:
  non-additive properties refuse averaging (`FQUARRY-REF-115`), `G_sb,SSD` uses `M_SSD` and obeys
  `G_sb,OD ≤ G_sb,SSD ≤ G_sa`, passing curves stay monotone non-decreasing, and false-friend/cross-method swaps
  refuse (`FQUARRY-REF-116`).
- **INV-QUAL-3 (Program-scoped identity & `Estimated` ceiling).** Every catalogue card binds full
  `CatalogClaimIdentity` (`agency_catalog_program` mandatory); method precision stays separate from lot
  uncertainty; no `aggdb`/`matdb` value promotes above `Estimated` (`FQUARRY-REF-210`) or uses unverified CoTE
  units (`FQUARRY-REF-204`).
- **INV-QUAL-4 (Zero source-qualification assertion).** Every envelope and receipt carries ZST `NoClaimFlags`
  with `source_qualification_claim = false` and `regulatory_compliance_claim = false` (INV-P6, ADJ-P-10).
- **INV-QUAL-5 (Single capacity-to-custody conversion).** Bind §20.4's `ConditionalPromise` to a unique capacity
  debit and §33 effect through release/retry. Late or failed assays trigger the fallback. Present stock,
  approval and hold checks apply to conversion and fulfillment.
- **INV-QUAL-6 (Incident integrity).** Count each affected parcel fragment or shipment once in its population.
  Preserve original releases and later evidence. Return and rework close exact dry and water balances.
  Claims, credits, replacement and recoveries use distinct transitions under the authorized remedy.
- **INV-QUAL-7 (Performance support).** Bind required tests, functional unit, cost perimeter, uncertainty and
  held panel. Report customer value, producer cash and resource use independently. Require ordinary lot and
  project evidence for shipment release.
- **G-QUAL-1 (Source + lot gate and conversion).** Check approval, lot assays and project flags before
  physical allocation. Check slot exclusivity and the promise/effect/cut binding (`FQUARRY-REF-870`, `871`,
  `874` or `875`).
- **G-QUAL-2 (Blend additivity & false-friend guard).** Inspects property keys, method editions, `ShapeBasis`,
  `SgNumeratorBasis` and sieve alignment before computing any blend (`FQUARRY-REF-115` / `116`).
- **G-QUAL-3 (Pack format & catalogue identity guard).** Verifies `AggdbBundleManifest` separation (v3 material
  + v1 constitutive), canonical `selector_index_digest` binding (rejecting duplicate/ambiguous keys, missing
  selectors or dangling/swapped claim IDs; §37.4), `xtask matdb-pack` parity and rights (`FQUARRY-REF-872/873`).

- **G-QUAL-4 (Incident population).** Trace the revision-exact mixed genealogy over its time support. Expose
  missing edges and withhold a complete disposition (`FQUARRY-REF-876`).
- **G-QUAL-5 (Mix support).** Require a purpose/recipient grant, local support and acceptance tests for the
  requested comparison. Check expiry and authorized egress (`FQUARRY-REF-877`).

### 18.6 Refusals

| Code | Exit | Trigger |
|---|---:|---|
| FQUARRY-REF-115 | 3 | Non-additive avg (`LA`/`C88`/`ASR`) or SG/D4791 |
| FQUARRY-REF-116 | 3 | Cross-method/false-friend swap or non-APL approval |
| FQUARRY-REF-204 | 3 | Numeric CoTE before unit verified (`OPEN-MATDB-1`) |
| FQUARRY-REF-210 | 3 | `aggdb`/`matdb` promoted above `Estimated` (§37) |
| FQUARRY-REF-870 | 3 | Approval expired, suspended, wrong program/absent |
| FQUARRY-REF-871 | 4 | Missing criterion/project test or indeterminate margin |
| FQUARRY-REF-872 | 3 | Card missing program, table, column, edition/`*` |
| FQUARRY-REF-873 | 3 | Mixed profile, v2+ `constitutive`, parity fail |
| FQUARRY-REF-874 | 4 | Capability conditional, assay late/failed or lot unreleasable |
| FQUARRY-REF-875 | 6 | Capacity already committed, stale effect or conversion conflict |
| FQUARRY-REF-876 | 4 | Incident genealogy incomplete on the requested cut |
| FQUARRY-REF-877 | 4 | Mix-use grant, local test support or performance evidence insufficient |

Scoped recovery commands

- FQUARRY-REF-115
  `fquarry quality preview-blend --lots ID:QTY,... --spec ID`
- FQUARRY-REF-116
  `fquarry aggdb query --property KEY --list-methods`
- FQUARRY-REF-204
  `fquarry aggdb query --property cote --raw-only`
- FQUARRY-REF-210
  `fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME --cut DIGEST`
- FQUARRY-REF-870
  `fquarry approvals inspect --site ID --authority ID --as-of TIME`
- FQUARRY-REF-871
  `fquarry evidence rank-measurements --site ID --decision quality --budget USD`
- FQUARRY-REF-872
  `fquarry aggdb compile-pack --manifest PATH --validate`
- FQUARRY-REF-873
  `fquarry aggdb compile-pack --manifest PATH --check-parity`

- FQUARRY-REF-874 / FQUARRY-REF-875
  `fquarry quality inspect-capability --capability ID --cut DIGEST`
- FQUARRY-REF-876
  `fquarry quality inspect-incident --incident ID --cut DIGEST`
- FQUARRY-REF-877
  `fquarry quality compare-mixes --contract ID --cut DIGEST`

### 18.7 Verbs

```text
fquarry quality evaluate-use --lot ID --spec ID --ship-at TIME [--project ID] --cut DIGEST --json
fquarry quality preview-blend --lots ID:QTY,... --spec ID --json
fquarry quality inspect-capability --capability ID --cut DIGEST --json
fquarry quality inspect-incident --incident ID --cut DIGEST --json
fquarry quality compare-mixes --contract ID --cut DIGEST --json
fquarry approvals list-eligible --spec ID --authority ID --as-of TIME --json
fquarry approvals inspect --site ID --authority ID --as-of TIME --json
fquarry aggdb compile-pack --manifest PATH (--validate|--check-parity) --json
fquarry aggdb query --producer CODE --material CODE --program KEY --json
fquarry aggdb query --property KEY (--list-methods|--raw-only) --json
```

**DESIGN** Envelopes return `SpecCheckOutcome`, `ApprovalRevision` lineage and expiry clocks, per-criterion
margins, capability and release readouts, affected populations, purpose-bound mix comparisons, `NoClaimFlags`
and criterion-specific `next_actions` (e.g., request
a project assay, run lab re-test on borderline criterion, route held lot to lower commercial use, or refresh DOT
snapshot). In `Sim`, agents route lots, purchase lab assays and
place holds inside the single §33 hold cell; `Replay` replays historical lot releases; `Shadow` ingests tenant
LIMS CSVs and DOT snapshots read-only without certifying compliance; `Reality` serves public DOT catalogue
queries and reachability inputs (§30) at exact catalogue support, never inferring lot conformance from source
ratings.

### 18.8 Gates and kills

- **TARGET · GATE-QUAL-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-027`; `ADJ-R1-2/3`).** M0 runs items 1–2
  offline; M1 runs items 3–4 on dated approvals and promise conversion (`GateVerdict::Pass`; `date moves`,
  no narrowing fallback at either stage, §§45.1, 45.3). Controls:
  1. **KA-AGG-15** (synthetic) and basis controls (`B2_refuters.py`, `x5_b2_audit.py` §6): 60 dry st at 20% and
     40 at 5% gives `(12+2)/100 = 14.0%` C117 fines. Sand Equivalent 30/60 on the same blend must refuse the
     implied average of 42 and request a supported response or a blend test. Measured clay mass of 3 + 1 dry st
     gives 4% on the same denominator. PI, MBV and organic responses have no additive fallback.
     Preserve shape `40@25% + 20@5% = 18.33%` and `G_sb,SSD = 2.7246` (vs `G_sb,OD = 2.6765`).
     Averaging LA/soundness/Micro-Deval/ASR
     or swapping `C131↔C535` / `Na↔Mg` / `C1260→C1293` / D4791 mass↔count fires `FQUARRY-REF-115` or `116`.
  2. *DOT real-bytes fixtures:* WSDOT `PS-B-344` vs `ss.pdf §9-03.8(1)` passes LA (`12 ≤ 30`) and Deg (`81 ≥ 30`),
     refuses expired Riprap (`2026-08-20`, `FQUARRY-REF-870`), and returns `Indeterminate` (`FQUARRY-REF-871`) on
     missing Sand Equivalent; TxDOT June 2026 `CRSQC`/`BRSQC` Tables 1–9 fixture reproduces exact `57/65` RSLA,
     `50/65` RSMD, `54/65` RSAI and `64/65` any-field differences, preserves `0050317/018` per-property `*` flags,
     and fires `FQUARRY-REF-872` when `agency_catalog_program` is omitted; ADOT environmental clearance and KYTC
     Source Book fire `FQUARRY-REF-116` if mapped to `Qualified`.
  3. *Shipment cut:* a conditional-source lot passes with the matching project assay. The same assay on an
     unrelated project, blended lot revision or missing criterion cannot release it. A suspension effective
     between planning and fulfillment holds the lot in §33 even if the earlier LP receipt was valid.
  4. **KA-AGG-19** (M1 synthetic, ADJ-E1-08). Reserve one 100 dry st future slot. A second 100 dry st promise
     conflicts. With assay at hour 5, project acceptance at 6 and promise expiry at 7, convert exactly
     100 dry st after both pass if present reclaim and holds agree. Before hour 6, conditional supply is
     100 dry st and release zero. An hour-8 or failed assay activates the recorded fallback at its actual cut.
     Verify one physical reservation on retry and immediate reservation of eligible on-hand stock.
- **TARGET · GATE-QUAL-02 (M3 synthetic-panel capability `WP-36/BD-046`; M4 authorized-local-data capability
  `WP-36/BD-047`, FP-3).**
  Require independent verifier `GateVerdict::Pass` for each stage. On a held synthetic panel per accepted
  concrete m³, A uses 1 st at $12 plus $44 remaining cost. B uses 1 st at $16 plus $36 remaining cost.
  With matched passing performance, B saves $4/m³ ($52 vs $56). An admitted fines-rich variant at $50/m³
  saves $6 if its held fresh and hardened tests pass. An apparently better-packed $48/m³ candidate with
  slump 70 mm vs a 75 mm minimum fails. Include a hardened-durability negative and test an unsupported
  arithmetic-only blend. Show Pareto results and separate producer cash and water, material and energy
  use. At M4 require authorized local data and held physical tests on the stated use. Withhold FP-3 on
  absent supported acceptance or a qualified economic comparison. Ordinary lot qualification continues.
- **TARGET · GATE-QUAL-03 (M2 quality-incident capability `WP-33/BD-045`).** Independently replay **KA-AGG-28**
  on a synthetic
  recovered source revision. Split a 40 dry st suspect input 20/20 into 50/70 dry st blends. Trace 120 dry st (70
  shipped = 30 + 40 and 50 held = 20 + 30). Exclude a separate clean 20 dry st lot. Return 10 of the 70 shipped,
  leaving 60 dry st of installed exposure. Rework the return to 8 requalified + 2 disposed dry st with separate water
  closure. A $50 credit against a $300 original sale leaves $250. Account for a 10 dry st replacement separately, with
  zero repeated revenue reversal on retries. Preserve the original release and carry unresolved installed obligations
  into the continuation mark. A qualified exculpatory test revises the same incident and resolves its eligible holds
  without rewriting observed events. Withhold affected incident and reverse-flow capability if the trace or remedy
  fails.
- **TARGET · GATE-MATDB-01 (M0 exit `WP-10/BD-021`; M1 exit `WP-12/BD-026`; `date moves` on the §37.7 date-moving
  classes, `narrow: KILL-PROG-MATDB` after pack-parity or loader failure, §37.7).**
  At M0, before bulk authoring, build 2/2 independent packs (lawful v3 `material-tsv-v1` + v1 `constitutive-v1`
  under pinned `xtask matdb-pack` semantics v13), bind `selector_index_digest` across two programs on identical
  producer/material/property (refusing a swapped claim mapping), read back byte-identical IDs, values, units and
  32-byte BLAKE3 usage receipts. Require 5/5 negative classes: mixed profile (`873`), wrong program (`872`),
  missing selector (`872`), numeric CoTE (`204`) and `Validated` promotion (`210`), plus the separate
  swapped-claim-mapping integrity control (`872`), whose failure moves the date (§37.7).
  The M0 positive pack is a project-authored synthetic record set (`synthetic = true`) whose own `redistribution`
  record is `permitted` (E316) with its own use evidence (§38); BD-021 registers it in the trust root before the
  stage runs (ADR-VERIFY-02, GATE-VERIFY-02 via BD-014). DOT facts replace it only after OPEN-QUAL-1 clears the
  T-FACTS scope. At M0 the readback is the verification runner's §37.4 read of the compiled native claims at the
  pinned build; the `fquarry-materials` reader is the M1 loader path (DESIGN). *Why:* TxDOT bytes are T3
  `FactsOnly` until OPEN-QUAL-1 clears, and `fquarry-materials` is an M1 package (§18.4).
  On M0 pack-parity failure, `narrow: KILL-PROG-MATDB` admits eligible typed local cards only via its own
  independent receipt; a failure in a §37.7 date-moving class keeps the M0 exit open (§45.3);
  at M1 (`WP-12/BD-026`), verify the loader path or the independently admitted fixed-fixture fallback
  (`narrow: KILL-PROG-MATDB`), preserving the original gate verdict and binding the fallback receipt
  (§§45.1, 45.3, `ADJ-R1-2/3`).
- **KILL-QUAL-UPSTREAM.** If upstream FrankenSim rights, redistribution terms or maintainer acceptance block the
  `data/aggdb/upstream/` feeder, keep `aggdb` strictly local in `data/aggdb/local/` (resurrected `H-B1-C` local
  subcase, ADJ-X1-1) without blocking M1 `Analog-Limestone-01` or M2 DOT qualified-supply graphs.

### 18.9 OPEN

| ID | Owner | Due | Fail-closed default |
|---|---|---|---|
| OPEN-MATDB-1 | Materials lead | M0 | Confirm TxDOT CoTE unit (`Tex-428-A`, §37); refuse numeric CoTE (`204`). |
| OPEN-QUAL-1 | Materials/legal | M1 | Verify licensed ASTM precision & DOT `T-FACTS`; keep precision packs local. |
| OPEN-QUAL-2 | Materials lead | M2 | Non-additive blend transfer refused (`115`) until blend test receipts exist. |

### 18.10 What it does not claim

This subsystem does not issue DOT source approvals, laboratory accreditation, ASTM/AASHTO compliance certificates,
or project material sign-offs (`source_qualification_claim = false`, `regulatory_compliance_claim = false`,
NONGOAL-2). Public DOT ratings never certify an individual shipment or substitute for project-level QA testing.

```PART-REGISTERS
ADR-DEP-01 | Bench/face and pit-facies support first; optional block models earn M3 admission | §14.3
ADR-DEP-02 | Exact bank tracks and joint-schedule reserve layers 5–7; diagnostic legacy formulas | §14.3
ADR-DEP-03 | Separate physical site, mineral rights, legal entity and portable OperationEpisode | §14.3
INV-DEP-1 | Debit bank once in §15; reconcile each reserve layer on its declared basis without double cuts | §14.5
INV-DEP-2 | Sample assays keep sample support; bench projections carry CoS uncertainty | §14.5
INV-DEP-3 | Permit polygons, depth limits, setbacks and lease expiries are hard masks | §14.5
INV-DEP-4 | Layers 5–7 project the common dated joint schedule on their declared bases | §14.5
G-HALL-4-AGG | S-K 1300 aggregates reserve guard: spec, FY price, tenure, 10% check, no-claim | §14.5
G-DEP-1 | Verify active rights, permit mask, precedence and episode before extraction | §14.5
G-DEP-2 | Check joint schedule support and matched royalty-flow denominator | §14.5
FQUARRY-REF-110 | Missing BridgeFormula, double deduction or mixed layer basis, exit 3 | §14.6
FQUARRY-REF-111 | G-HALL-4-AGG reserve summary requirement unsatisfied, exit 3 | §14.6
FQUARRY-REF-801 | Extraction or advance crosses permit, depth, setback or expired lease, exit 3 | §14.6
FQUARRY-REF-802 | Selective block claim from bench support without block model/CoS, exit 4 | §14.6
FQUARRY-REF-803 | Missing or mismatched joint schedule for reserve layers 5–7, exit 4 | §14.6
FQUARRY-REF-804 | Royalty numerator lacks compatible royalty-bearing flow basis, exit 3 | §14.6
KA-AGG-07 | Deepen quarry burden $25M/20 Mst + ($11.50-$9.00)/st = $3.75/st (DR1:338) | §14.8
KA-AGG-21 | Joint reserve bridge checks blend complements, shared demand and distinct bank revisions | §14.8
GATE-DEP-01 | M0–M1 KA-AGG-07/21, matched royalty basis, S-K 1300 guard and exact source/custody closure | §14.8
GATE-DEP-02 | M3 held-out phase-decision value gate for optional 3D block overlay | §14.8
KILL-DEP-BLOCK | Retain bench/facies support and refuse block claims if GATE-DEP-02 fails | §14.8
OPEN-DEP-1 | Core-to-bench change-of-support variance bands (fail-closed: wide prior) | §14.9
OPEN-DEP-2 | Permitting option priors and survivor-bias bounds (fail-closed: out of Layer 3) | §14.9
ADR-BLAST-01 | Post-fragmentation ROM parcel with bounded Swebrec tail and hidden rock factor | §15.3
ADR-BLAST-02 | Dated §23 blast-instrument limits (PPV/Ds, airblast, flyrock) and Part 56 safety as hard gates | §15.3
ADR-BLAST-03 | Single extraction ledger for dilution, oversize rehandle and stripping phase | §15.3
INV-BLAST-1 | Typed source debits balance every dry-solids and water credit once per effect | §15.5
INV-BLAST-2 | Hard PPV/Ds, airblast and flyrock limits enforced on every shot proposal | §15.5
INV-BLAST-3 | Optical-only fragmentation never supplies fines tails for plant/wash decisions | §15.5
G-BLAST-1 | Dated §23 blast-instrument receptor PPV/Ds/airblast/flyrock and permit-mask gate | §15.5
G-BLAST-2 | Refuse censored optical-only ROM fragmentation when fines tail matters | §15.5
FQUARRY-REF-815 | Blast proposal breaches PPV, W=(D/Ds)^2, airblast or flyrock limit, exit 7 | §15.6
FQUARRY-REF-816 | Censored optical-only ROM without fines sample or out-of-box rock factor, exit 4 | §15.6
FQUARRY-REF-817 | Extraction breaks precedence, double-debits reserve or stale head, exit 6 | §15.6
FQUARRY-REF-818 | Missing matching blast timing, measurement basis or method authorization, exit 4 | §15.6
KA-AGG-16 | Rolling window, evidence-basis and controlled-area blast instrument controls | §15.8
GATE-BLAST-01 | M0–M1 typed limit methods, rolling windows, fragmentation and extraction closure | §15.8
KILL-BLAST-FRAG | Fall back to empirical facies ROM envelopes if parametric blasting fails | §15.8
OPEN-BLAST-1 | Dated blast instrument and site monitoring evidence (fail-closed: actual-site decision held) | §15.9
OPEN-BLAST-2 | Powder-factor-to-ROM-fines transfer (fail-closed: prior ranges, no optical tail) | §15.9
ADR-PLANT-01 | M0-M1 co-primary: conserved parcels, T0 slates, H-B2-D refusal and sub-day windows | §16.3
ADR-PLANT-02 | Lot-indexed exact LP inside admitted mode sequences with scoped directional duals | §16.3
ADR-PLANT-03 | M2 Whiten with bypass, ascending external classes and certified solve order | §16.3
ADR-PLANT-04 | Evidence-gated T0->T1->T2 promotion operator and 12-P-core single-site T2 cap | §16.3
ADR-WASH-01 | Coupled site-water network and treatment envelope for M2 FA-1 and M3 FA-3 | §16.3
INV-PLANT-1 | Close the bounded signed numerical account before exact dry and water custody | §16.5
INV-PLANT-2 | Physical allocations obey shared lot, reclaim and release; future slots stay conditional | §16.5
INV-PLANT-3 | Typed pi_H/kappa/mu duals with validity ranges and directional degenerate bounds | §16.5
INV-WASH-1 | Closed component accounts plus site storage, permissions and treatment bounds | §16.5
G-PLANT-1 | Regime validity box and circulating-load blinding-headroom guard | §16.5
G-PLANT-2 | LP residual/repair certification and DECISION_INDETERMINATE disagreement guard | §16.5
G-WASH-1 | Admit water headroom, dated permits, loading, treatment cycles and recycle quality together | §16.5
FQUARRY-REF-117 | Manufactured mass, negative stock, double-sold lot or unclosed water, exit 3 | §16.6
FQUARRY-REF-830 | Feed, moisture, wear or circulating load outside ProcessRegime box, exit 4 | §16.6
FQUARRY-REF-831 | Whiten/screen trapped class, cavity/moisture cap or non-convergence, exit 3 | §16.6
FQUARRY-REF-832 | Wash recipe breaches water/discharge cap or unknown pond headroom, exit 3 | §16.6
FQUARRY-REF-833 | Campaign LP infeasible, uncertified or admissible models disagree, exit 4 | §16.6
KA-AGG-02 | 140k feed -> 100k prem + 35k fines + 5k loss: $1.20M -> $1.13M/$0.92M (DR1:333) | §16.8
KA-AGG-04 | Temporary 400k st peak project: $3.20M - $1.58M shift/WC/delay = $1.62M (DR1:335) | §16.8
KA-AGG-05 | Crusher 600->750 tph behind 520 tph screen (500 line) = 36,000 st/yr (DR1:336) | §16.8
GATE-PLANT-01 | M0 oracle fixtures and M1 T0/LP parity, including overflow and open-wash negatives | §16.8
GATE-PLANT-02 | M1 wedge T0 trace, 90% coverage [170,190]/200 and 12-P-core CPU benchmark | §16.8
GATE-PLANT-03 | M2 FA-1 / M3 FA-3 promotion <= 1/100 misses per archetype + paired regret/CPU | §16.8
KILL-PLANT-PROMOTE | Revert to H-B2-D feasible envelopes + T0 slates on promotion/budget fail | §16.8
KILL-PLANT-T1 | Demote owned Whiten/Karra T1 to oracle-only if no M2 decision/feasibility flip | §16.8
OPEN-PLANT-1 | Site crusher K1..K3, Karra and stage-shape fits (fail-closed: prior intervals) | §16.9
OPEN-PLANT-2 | Measured 12-P-core CPU s/plant-day (fail-closed: T2 single-site stress only) | §16.9
OPEN-WASH-1 | Site water, treatment and pond evidence (fail-closed: refuse affected wash path) | §16.9
INV-PLANT-4 | Executable campaigns bind an independently replayed feasible sequence | §16.5
INV-PLANT-5 | Material descriptors and state updates are separate from provenance | §16.5
INV-PLANT-6 | Topology schedules share cut, scenario, horizon and commitment caps | §16.5
INV-PLANT-7 | Circular intake, recovery and disposition retain mass, lineage and use evidence | §16.5
G-PLANT-3 | Check operating-envelope authority, method and supported material state | §16.5
G-PLANT-4 | Require the exact campaign and topology calendar witness | §16.5
G-PLANT-5 | Circular feed needs dated intake, contaminant and destination support | §16.5
FQUARRY-REF-834 | Missing or failed sequence or topology calendar witness, exit 4 | §16.6
FQUARRY-REF-835 | Circular intake lacks contaminant, source-right or destination evidence, exit 4 | §16.6
KA-AGG-14 | Ascending Whiten exact two-bin order, bypass, trapped classes and dense oracle | §16.8
KA-AGG-17 | Mode transition leaves 600 of 800 relaxed dry st in the synthetic 8 h shift | §16.8
KA-AGG-20 | Exact storm headroom, clarification and press-cycle water and solids controls | §16.8
GATE-WASH-02 | M2 FA-1 site water and M3 FA-3 water network and clarification capabilities | §16.8
GATE-PLANT-04 | M4 FP-7 intake, recovery, release, reverse custody and cash capability | §16.8
ADR-TALLY-01 | Append-only MaterialParcel ledger and single B2->B4->B8 CustodyTransferEvent | §17.3
ADR-TALLY-02 | Categorical scale-ticket and belt-scale pre-audit before numerical WLS | §17.3
ADR-TALLY-03 | Raw-measurement nonlinear WLS, full shared-bias cov, lifted 128/64 and I >= 0 | §17.3
ADR-TALLY-04 | Separate residual attribution, survey estimates and posting; retain no-plug reconciliation | §17.3
INV-TALLY-1 | Exact independent dry and water custody closure and strict zero-plug law | §17.5
INV-TALLY-2 | Single consumption per EffectTransitionKey across reservation, partials, custody and settlement | §17.5
INV-TALLY-3 | Identifiable bias attribution only (abs(corr) <= 0.8, full rank, MDB power shown) | §17.5
INV-TALLY-4 | Raw covariance plus independent estimate, attribution and accounting dispositions | §17.5
G-TALLY-1 | Categorical ticket/belt pre-audit and circular single-meter refusal guard | §17.5
G-TALLY-2 | Augmented Jacobian rank, PSD covariance and bias-correlation guard | §17.5
G-TALLY-3 | Survey datum consistency and supported correction or estimate intent; refuse residual plugs | §17.5
FQUARRY-REF-850 | Categorical ticket/belt gap, void, wrong SKU or circular meter, exit 6 | §17.6
FQUARRY-REF-851 | WLS rank deficit, confounded bias (abs(corr) > 0.8) or low MDB power, exit 4 | §17.6
FQUARRY-REF-852 | Gross-error chi2 or I >= 0 boundary failure (Conflicted), exit 6 | §17.6
FQUARRY-REF-853 | Unsupported residual posting, missing approved basis or survey datum mismatch, exit 3 | §17.6
FQUARRY-REF-854 | Missing feasible reclaim route, loader, destination or hold evidence, exit 4 | §17.6
INV-TALLY-5 | Reclaimable dry and water quanta respect physical stock and dated access | §17.5
G-TALLY-4 | Validate dated reclaim route, loader, destinations and hold state | §17.5
KA-AGG-18 | Buried 100 st has zero immediate reclaim without feasible 50 st rehandle | §17.8
GATE-TALLY-01 | M0-M1 WLS/moisture/I>=0/shared-bias controls, 85-95% cov, dead-detector, trace | §17.8
KILL-TALLY-COV | Disable bias attribution on <80% or >97% coverage or failed dead-detector | §17.8
OPEN-TALLY-1 | Site belt/survey/density covariances (fail-closed: conservative priors) | §17.9
OPEN-TALLY-2 | Deposition-method cone segregation variance (fail-closed: conservative bounds) | §17.9
ADR-QUAL-01 | Separate ApprovalRevision state machine and lot-assay gate (fquarry-materials) | §18.3
ADR-QUAL-02 | Seven property additivity rules (G_sb,SSD uses M_SSD, D4791 basis, no LA avg) | §18.3
ADR-QUAL-03 | Program-scoped DOT identity and dual-pack aggdb (v3 material + v1 constitutive) | §18.3
ADR-QUAL-04 | Downstream ASTM method-precision packs and 3-valued SpecCheck | §18.3
INV-QUAL-1 | Dual source-approval and lot-assay gate; non-APL/expired lists never pass | §18.5
INV-QUAL-2 | Non-additive blend refusal, physical SG/shape bases and false-friend ban | §18.5
INV-QUAL-3 | Mandatory agency_catalog_program, precision separation and Estimated ceiling | §18.5
INV-QUAL-4 | Zero source_qualification_claim and regulatory_compliance_claim via ZST flags | §18.5
G-QUAL-1 | Dual source + lot release gate and non-APL trap (ADOT/KYTC) | §18.5
G-QUAL-2 | Blend additivity, denominator compatibility and false-friend guard | §18.5
G-QUAL-3 | Dual-pack aggdb format, parity, catalogue identity and licence-tier guard | §18.5
FQUARRY-REF-115 | Non-additive property averaged or G_sb,SSD/D4791/C117 basis mismatch, exit 3 | §18.6
FQUARRY-REF-116 | Cross-method/false-friend swap or non-APL treated as approval, exit 3 | §18.6
FQUARRY-REF-870 | Source approval expired, suspended, wrong program or absent, exit 3 | §18.6
FQUARRY-REF-871 | SpecCheck indeterminate, including absent criterion or project test, exit 4 | §18.6
FQUARRY-REF-872 | Catalogue card missing program, table, column, edition or '*' flag, exit 3 | §18.6
FQUARRY-REF-873 | aggdb mixed profile, v2+ constitutive-v1, parity or licence failure, exit 3 | §18.6
GATE-QUAL-01 | M0–M1 blend laws, catalogue negatives, dated release and promise conversion | §18.8
INV-QUAL-5 | Future capacity converts once under one effect and exact lot release | §18.5
INV-QUAL-6 | Preserve populations, original releases and distinct conserved remedies | §18.5
INV-QUAL-7 | Grant-bound mix performance and separate customer, producer and resource outcomes | §18.5
G-QUAL-4 | Require complete scoped incident genealogy or expose gaps | §18.5
G-QUAL-5 | Require authorized local mix support and performance tests | §18.5
FQUARRY-REF-874 | Pending/late/failed assay or unreleasable lot, exit 4 | §18.6
FQUARRY-REF-875 | Capacity committed, stale effect or conversion conflict, exit 6 | §18.6
FQUARRY-REF-876 | Incomplete incident genealogy on the requested cut, exit 4 | §18.6
FQUARRY-REF-877 | Mix-use grant, local support or performance evidence insufficient, exit 4 | §18.6
KA-AGG-15 | C117 60/40 gives 14%; Sand Equivalent refuses; distinguish actual clay mass | §18.8
KA-AGG-19 | Future slot, pending and late assay, physical conversion and immediate-stock controls | §18.8
KA-AGG-28 | Incident traces two blends, excluded stock, reverse custody and remedies | §18.8
GATE-QUAL-02 | M3 synthetic and M4 authorized local downstream functional performance | §18.8
GATE-QUAL-03 | M2 incident population, reverse custody, replacement, credit and installed exposure | §18.8
KILL-QUAL-UPSTREAM | Keep aggdb local-only if upstream FrankenSim rights or parity fail | §18.8
OPEN-QUAL-1 | Licensed ASTM precision tables & state-DOT T-FACTS scope (fail-closed: local) | §18.9
OPEN-QUAL-2 | Site non-additive blend calibration (fail-closed: refuse averaging 115) | §18.9
```
