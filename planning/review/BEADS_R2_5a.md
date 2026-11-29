# BEADS R2 5a: materials, tally and plant (M1 wedge front half)

Round 2 polish under `planning/review/BEADS-POLISH-MO.md`, including its Round 2 focus. Batch: BD-026, BD-027,
BD-027.01, BD-027.02, BD-028, BD-029, BD-030, BD-030.01, BD-030.02, BD-030.03, BD-031, BD-032, BD-033, BD-033.01 and
BD-033.02. All text was read with `br show <id> --json`, edited by scripts in the scratch directory and written back
with `br update --description-file` / `--acceptance-criteria` (`RUST_LOG=error`, `--lock-timeout 60000`). Every
added `>` quote line and Rust code-block line was machine-checked against the plan as it stands after I7 (0
misses). A re-fetch just before writing showed no concurrent edits. A re-fetch after writing matched the drafts byte
for byte; status (`open`) and labels are unchanged on all 15.

## Per-bead changes

| bead | changes | one line | severity |
|---|---|---|---|
| BD-026 (`fq-tl7`) | correctness / self-containment / outline / tests | Adds a lift-row table: Philox+det/dd/eft owned here at the full FrankenSim commit `1db0c116997d5a8fcbd06483c1ecb48b9de44578`, consumer BD-036; `fs-ivl`+eft, hashing, evidence and predicates as candidates; `volcert` at mining `f3134cb295a874e7118b36f50a57fecc2605e91e`, consumer BD-029; networkx simplex at `16d42659c99c5dca6112ca64de8dd6a3c0365a6f`, owned by its §22 consumer. A prefix-only pin is rejected with FQUARRY-REF-530 / exit 8 (§35.6 row; DESIGN mapping). The `LiftRecord` sketch gets `plan_evidence_bundle: Option<Digest>`, and the lift scope and GATE-MATDB-01 quotes are updated to the post-I7 plan. Names this bead the first production owner of `AggdbBundleManifest` and `CatalogClaimIdentity`, updates the WP-12 deps, adds a lift-registry criterion and an At a glance (34.6k chars). | major |
| BD-027 (`fq-ns8`) | self-containment / correctness / outline | One owner per §18.4 type: this bead creates `ProductionCapabilityCertificate`, `LotReleaseCertificate`, `CapabilityRequest`, `ReleaseRequest` (shapes DESIGN) and the `QualificationService` trait, and names the owner of every other type. The stale PLAN-DEFECT bullet is replaced by the I7 §18.3 text placing `ConditionalPromise`, `FutureSupplyBasis` and `AssayRequirement` in `fquarry-core::contract`. WP-12 deps updated; outline item 1 rewritten. | major |
| BD-027.01 (`fq-f7q`) | deps / self-containment / tests | Edge to BD-028 added, because `preview_blend` takes `LotId` and WP-12 now lists WP-13. Names this bead the owner of the §18.4 spec and method types and of the bare `DepositDomainId` (§14.4). E2e script renamed `bd-027-01.sh` → `bd-027.01.sh`; WP-12 deps updated. | major |
| BD-027.02 (`fq-o2u`) | correctness / self-containment / tests | Names this bead the owner of `ApprovalState`, `ApprovalRevision`, `QualificationRequest` and `QualificationReceipt`, with `DepositDomainId` now owned by BD-027.01. Adds the T3 `FactsOnly` licence control (FQUARRY-REF-264, exit 7; §18.8, §38.8 `txdot.rsqc`) to both text and acceptance criteria. E2e script renamed to `bd-027.02.sh`; WP-12 deps updated. | major |
| BD-028 (`fq-517`) | self-containment / tests | Creates each bare id exactly once in `fquarry-core::contract`: the custody ids (`LotId` … `EquipmentId`, `EndUseClass`), the §28 identity ids (`SiteId`, `LegalEntityId`, `SiteRevisionId`, `OperationEpisodeId`) and the cross-domain refs (`ApprovalRevisionId`, `LotReleaseCertificateRef`, `QualityIncidentRef`, `HoldEpoch` as an opaque value). Adds a criterion requiring one definition per id with a round-trip test, extends the consumer list, and adds an At a glance (31.2k chars). | major |
| BD-029 (`fq-sz0`) | correctness / self-containment / deps / tests | GATE-TALLY-01 quote updated to the I7 constrained null: `χ̄² = ½χ²₁ + ½χ²₂`, `p = ½·0.417911 + ½·0.720298 = 0.569104`, a pass at α = 0.01 (arithmetic re-checked), now in fixture 5 and the AC. The verbatim §17.4 `SurveySurfaceReceipt` replaces a paraphrase. §40.4 V4 is restated: SciPy is the oracle and `fmine-recon` is a cross-check only at the full mining commit. Adds the §35.7 DESIGN tolerances and `h-rayon-roster.toml` to the AC. Edge to BD-052 added for the FMT-GEO-1 types. Adds an At a glance (44.7k chars). | major |
| BD-030 (`fq-zox`) | correctness / tests | WP-14 row updated to I7: calendar replay scope, WP-28 dep. GATE-BLAST-01 quote updated with the I7 codes. 818/4 now covers an unapproved curve and a wrong-date or wrong-instrument revision (previously "no positive assessment"). New 117/3 negative and e2e case for an extraction commit that omits the second domain's debit. | major |
| BD-030.01 (`fq-uni`) | correctness / self-containment / tests | WP-14 row updated. The `DepositDomainId` bullet now names BD-027.01 as its owner, ending the "whichever lands first" ambiguity, and names BD-028 for the §28 ids. E2e script renamed to `bd-030.01.sh`. | minor |
| BD-030.02 (`fq-dob`) | correctness / self-containment / tests | WP-14 row and GATE-BLAST-01 quote updated. Adds the §15.8 item 2 code sentence (815/7, 818/4) and the item 4 omitted-debit case (117/3) to fixtures, the refusal table and the AC. `StrippingPhaseTag` now has one owner (BD-028), removing "if BD-028 has not placed it, this bead does". E2e script renamed to `bd-030.02.sh`. | major |
| BD-030.03 (`fq-efv`) | correctness / self-containment / tests | WP-14 row updated. `SiteRevisionId` is now cited as a §28 id. Bare-id owners named (BD-027.01, BD-028; both direct deps), removing the conditional "add only the bare id newtype". E2e script renamed to `bd-030.03.sh`. | minor |
| BD-031 (`fq-e4j`) | correctness / self-containment / outline / tests | The stale "lead decides the home" paragraph is replaced by I7 INV-PLANT-4: this bead builds `fquarry-plant::campaign::calendar` and creates the §22.4 `PhysicalCalendarReceipt` in `fquarry-core::contract` (verbatim struct added). `CampaignPlan.calendar_check` is now `PhysicalCalendarReceiptRef`. ADR-PLANT-02, INV-PLANT-4 and GATE-PLANT-01 quotes updated to I7: Stages sentence, rank-1 split 833/4, open wash 117/3. §35.7 tolerances added. New AC item for the M1 roster, held on PLAN-DEFECT R2-5a-4. Adds an At a glance (46.4k chars). | major |
| BD-032 (`fq-733`) | correctness / tests | Refuter 3 now uses the code I7 fixed, `FQUARRY-REF-833` (exit 4), in place of "the code fixed by the BD-021.05 fixture", in the text, the known-answer and negative AC and e2e step 8. WP-14 row updated. | major |
| BD-033 (`fq-h2q`) | correctness / self-containment | WP-14 row updated and GATE-PLANT-02 quote updated with the I7 tier sentences (T1/T2 `Pending`, never 0 s; only T0 makes a decision claim at M1). The integration check now requires the T0 trace and the maintenance windows to cite the same `PhysicalCalendarReceipt`. The child dependency summary now names BD-027, BD-049.01 and BD-049.03. | minor |
| BD-033.01 (`fq-byi`) | correctness / tests | GATE-PLANT-02 quote updated to I7, and the open "see PLAN-DEFECT on which tiers exist" note is replaced by the plan's tier rule. "BD-030 (T0 slates)" corrected to BD-030.03. WP-14 scope updated. E2e script renamed to `bd-033.01.sh`. | minor |
| BD-033.02 (`fq-jca`) | deps / correctness / tests | Edge to BD-027 added for the qualification-hold stock-cover control. "§22.4 calendar validator" is identified as BD-031's `campaign::calendar` issuing `PhysicalCalendarReceipt`, and the KA-AGG-17 AC now cites it. Corrected the false claim that BD-027 is reached through BD-031. WP-14 scope updated. E2e script renamed to `bd-033.02.sh`. | major |

## Wedge hand-off check (Tally → T0 slate LP → load reservation)

| hand-off | producer (owner) | consumer | reachability after R2-5a |
|---|---|---|---|
| bare custody, §28 and cross-domain ids | BD-028 | BD-027.01/.02, BD-027, BD-029, BD-030.0x, BD-031 | all reach BD-028 (BD-027.01 by the new edge; BD-030.01 through BD-027.01) |
| `DepositDomainId` | BD-027.01 | BD-027.02, BD-030.01–.03 | direct or through BD-027.01 |
| `CatalogClaimIdentity`, `AggdbBundleManifest`, lift registry | BD-026 | BD-027.01/.02, BD-036 | BD-036 → BD-030 → BD-030.03 → BD-027.01 → BD-026 |
| `ReconciliationReceipt` / `ReconciliationConflict` | BD-029 | BD-041 | unchanged |
| `SurveySurfaceReceipt` FMT-GEO-1 geometry | BD-052 | BD-029 | new edge BD-029 → BD-052 |
| `elig(j)` / `ApprovalState` | BD-027.02 | BD-031 | direct |
| `JointSlate`, `NumericalConservationAccount` | BD-030.03 | BD-031, BD-032 | direct |
| H-B2-D admissible set, 833 guard | BD-032 | BD-031 | direct |
| `CampaignPlan`, `DirectionalDual`, `PhysicalCalendarReceipt` | BD-031 | BD-033.01, BD-033.02 | direct |
| `LotReleaseCertificate` with `hold_epoch` | BD-027 | BD-033.02 | new edge BD-033.02 → BD-027 |

## Dependency edges added (3; `br dep cycles` clean after each)

1. `fq-f7q → fq-517` (BD-027.01 → BD-028). §46.2 WP-12 row (I7): "WP-02, WP-08, WP-10; WP-13 and WP-28 for
   reclaimable custody and the §33 lot hold". §18.4 trait: `preview_blend(&self, inputs: &[(LotId, Qty)], …)`, and
   `QualificationRequest.lot: LotId`. BD-028 owns `LotId`.
2. `fq-jca → fq-ns8` (BD-033.02 → BD-027). ADR-MAINT-01: "Draw stock cover from §17 by usable SKU, lot, expiration
   and release window". §19.8: "Replay the stock-cover control with a qualification hold on the 200 dry st. No
   offered load may spend held stock." The §18.4 `LotReleaseCertificate` (BD-027) carries `hold_epoch`. The plan's
   §47 BD-031 row depends on BD-027, so BD-033 reached it in the plan graph. R1 retargeted BD-031 to BD-027.02, which
   dropped that path.
3. `fq-sz0 → fq-x81` (BD-029 → BD-052). §17.4: `pub geometry: GeoArtifactId, // FMT-GEO-1 artifact carrying the
   survey enclosure (§10.4)`. §37.4 (plan line 12022–12023): "Until its `LiftRecord` passes parity, §17 consumes
   compiled FMT-GEO-1 survey enclosures (`CompiledGeoArtifact.surveys`)". BD-052 owns the §10.4 FMT-GEO-1 types
   (polish R2-4).

No edges removed.

## PLAN-DEFECT

1. **R2-5a-1. App. F.1 FrankenSim row still shows a prefix pin.**
   - Evidence: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:15401` shows `frankensim` at `1db0c11699`. F.1's own rule
     (lines 15409–15414) says lift records store the full commit, because "an 8- or 9-hex prefix is not a durable
     identity". Only the networkx and mining rows carry 40-hex commits.
   - Fix: put `1db0c116997d5a8fcbd06483c1ecb48b9de44578` (§40, line 13369) in the F.1 row.
   - BD-026 already stores the full commit and treats the short forms as display text.
2. **R2-5a-2. "M0" contract types with no M0 owner.**
   - Evidence: §18.4 (line 4060) says "Contract types live in `fquarry-core::contract` (M0)", and §37.4 (line 11968)
     says "`fquarry-core::contract` owns the shared M0 types (§18)". No M0 bead builds them: BD-006 lists §18 records
     outside its scope, and BD-021.08 is a std-only battery.
   - Fix: a §36.4 or §18.4 DESIGN sentence naming the M1 owners:
     - BD-026: `CatalogClaimIdentity`, `AggdbBundleManifest`;
     - BD-027.01: spec and method types;
     - BD-027.02: approvals, `QualificationRequest/Receipt`;
     - BD-027: certificates, requests, the trait, and the §20.4 promise types.
   - Alternatively, drop "(M0)". The beads now carry this assignment as DESIGN.
3. **R2-5a-3. No owner for cross-domain bare ids.**
   - Evidence:
     - §14.3 (line 2480) binds records to "`SiteId`, `LegalEntityId`, `SiteRevisionId` and optional
       `OperationEpisodeId` from §28", but §28 has no M1 bead.
     - §14.4 (line 2497), "Whichever M1 bead lands first (BD-027 or BD-030) adds the identifier", leaves two possible
       owners even though BD-030 depends on BD-027.
     - `HoldEpoch` is used by §17.4 (line 3664) and §18.4 (line 4125), but WP-13 does not depend on WP-28 (§33).
   - Fix: a DESIGN rule naming:
     - BD-028 for the §17.4 custody ids, the §28 identity ids and opaque cross-domain refs;
     - BD-027.01 for `DepositDomainId`, replacing "whichever lands first".
   - The beads now follow this rule.
4. **R2-5a-4. GATE-PLANT-01 M1 roster includes Whiten fixtures with no M1 production module.**
   - Evidence: the I7 Stages sentence (line 3408) re-runs fixtures 1, 2, 3, 6 and 7 "on the production path at M1
     (BD-031)". However:
     - fixture 3 is KA-AGG-14, the Whiten circuit, and says "Recheck under GATE-PLANT-03 at M2" (line 3436);
     - fixture 2 includes the Whiten bypass closure;
     - ADR-PLANT-03 (line 3069) makes Whiten a candidate M2 T1 solver (WP-23);
     - the §45.3 M1 row (line 14325) does not name KA-AGG-14, while the M0 row (line 14292) does.
   - Fix: either list fixture 3 and the Whiten closure as M0 plus the M2 recheck only, or name their M1 production
     path.
   - BD-031 records the conflict and does not claim the M1 receipt until the lead rules.

## Cross-batch notes

- **BD-021.08:** its text attributes `CatalogClaimIdentity` and `AggdbBundleManifest` to BD-006. BD-006 lists them
  outside its scope; the production owner is BD-026 at M1 (R2-5a-2). The M0 battery should read the wire bytes
  independently and not cite BD-006 as their owner.
- **BD-006:** its "first M0 consumer BD-021.07" phrasing for §18 types conflicts with the above.
- **BD-036:** should name BD-026 as owner of the `fs-rand` Philox `LiftRecord` and `registries/lifts.toml`. It
  already reaches BD-026 transitively.
- **BD-052:** its "Owned here" list should name the bare `GeoArtifactId`, `GeoProducerRef`, `CrsRef` and
  `VerticalDatumRef`. Its `SupportSpec` and `CompiledGeoArtifact` carry them, and BD-029 now relies on that.
- **BD-049.01:** owns `HoldEpoch` semantics in the §33 cell; BD-028 adds only the opaque value. Please cite BD-028
  for the bare type.
- **BD-034, BD-035 or BD-045.02 (the §22 consumer):** whichever bead consumes the networkx simplex lift must own its
  `LiftRecord`. BD-026 lists it as "owned by its §22 consumer".
- **BD-035 and the M2 §22 beads (BD-045.02):** should cite `PhysicalCalendarReceipt` as created by BD-031 in
  `fquarry-core::contract`. BD-035 does not currently reach BD-031; add the edge if it consumes the receipt.
- **BD-031 → BD-027 (lead decision):** R1-C retargeted BD-031 to BD-027.02, so BD-031 no longer reaches BD-027.
  INV-PLANT-2's "convert under §18 once eligible" may need `LotReleaseCertificate`. This is left unchanged here because
  it reverses a lead decision.
- **Round-1 notes on BD-006/BD-040 DecisionCard timing and on BD-068.01's milestone parameter:** outside this batch.

BEADS R2 5a DONE beads=15 changed=15 split_children=0 edges_added=3 edges_removed=0 plan_defects=4
