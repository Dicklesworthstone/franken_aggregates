# BEADS R2 6: M2–M4 epics and their provisional children

Batch: BD-045 (fq-mfe), BD-046 (fq-twd), BD-047 (fq-14e) and their 25 provisional children.

**How the edits were made**
- Every edit went through `br update … --lock-timeout 60000` under `RUST_LOG=error`.
- Each text was fetched with `br show --json` into the scratch directory and edited there by script. Before writing,
  the live bead was checked against the fetched text, and after writing the stored text was read back. All 28 beads
  matched their edited files.
- No bead was split, closed, reopened or deleted, and no status changed: the 25 children stay `deferred` and the
  three epics stay `open`.
- Scratch files: `<scratchpad>/polish/r2_6/`, with `orig/`, `new/` (quotes refreshed) and `final/`. The scripts there
  are `quotes.py`, `requote.py`, `refs.py`, `edits.py` and `apply.py`.

**Checks on the final texts**
- **Quotes.** Every `>` quote paragraph and quoted table row matches the current plan as a normalized substring. The
  only lines that did not were three bead-note lines (BD-045.03 ×2, BD-046.02 ×1), which are now de-quoted.
- **Codes.** Every refusal-code/exit pair outside quotes matches the App. I.3 catalogue. Each code named under
  "Uses" in an Ownership section appears in the named owner bead's text, and each code under "Creates" in the
  bead's own text.
- **Stage rows.** All 64 M2/M3/M4 rows of §45.3 are carried, each with the plan's treatment and fallback. Only
  GATE-TWIN-DEC-01 sits on two beads, BD-045.01 and BD-046.01, which is the §45.3 shared-row case.
- **Numbers.** Every number in a "Set at the split" list occurs in the plan. No list fixes a study size: each size
  is still "set at the split", and the numbers marked fixed are the plan's own.
- **No lost text.** Every original line is either unchanged or replaced only by the edits listed below (quote
  refreshes and in-place rewordings). Every acceptance item survives at the same strength.
- **E2e names.** All 28 beads already used `tests/e2e/bd-<nnn>[.<kk>].sh`.
- **Dependency cycles.** `br dep cycles` reported no cycles after the edge was added.

**Applied to many beads**
- **(Q) Quote refresh.** Quoted plan text that had gone stale after I7 and the fork's cross-part edits was replaced
  from the current plan:
  - §32.9 Seal: FQUARRY-REF-601 (exit 8), six channels, 6 × 20 = 120 pairs.
  - §32.9 Exploit denominators: BD-023 freezes M0 applicability; disabled classes get 608.
  - §33.9: §23.8's six adversarial cases.
  - §34.8: `action simulate` exits 2 with FQUARRY-REF-492.
  - §36.7 GATE-SCOPE-01: the M0 duplicate-slot control.
  - §18.3: the `ss.pdf` anchor.
  - §21.8: GATE-MKT-01's M2 Commercial route, and GATE-MKT-02's 870/304 outcomes.
  - §22.8: GATE-LOGI-01's cap and throughput fixture values, and GATE-LOGI-02's B4 twelve families.
  - §45.4: the M4 row with the KILL-PROG-STUDY check.
- **(O) Ownership section.** A new `## Ownership (R2)` section names what the bead creates and what it uses, with the
  owner bead and the dependency path to it. The outline is kept as it was, and the section says that a used
  artifact is never re-created.
- **(E) Epic acceptance.** In the M2 children, the "Epic acceptance this child serves" line, and BD-045's first
  acceptance item, now carry the current §47 BD-045 text: "the M1 slices via BD-055 and cockpit v0 via BD-063".
- **(F) Refusal fixtures.** The acceptance item "a fixture per refusal with its exit code" now reads "a trigger
  fixture per refusal this bead emits … (BD-007 owns each code's registry-row and envelope fixture)", following
  BD-007: "Each code's trigger condition is tested by its owning bead". This touched 21 beads.
- **(G) At a glance.** The six beads now over 30,000 characters gained an `## At a glance` section: BD-045.01,
  BD-045.02, BD-045.03, BD-046.02, BD-047.01 and BD-047.03.

| bead | changes | one line | severity |
|---|---|---|---|
| BD-045 | correctness | The "Inputs from M1" quote began mid-sentence ("is a cycle, …"); it now starts at "The M2 epic split". Acceptance item 1 now matches the current §47 done-when (E). Outline step 2 names the §45.3 shared-row rule for GATE-TWIN-DEC-01. | minor |
| BD-045.01 | correctness / self-containment / tests | (O): the §31.4 twin types and the verbs `twin world-seed`, `twin bound` and 456–458 belong to BD-051.02 and move into this crate unchanged; the identity verbs belong to BD-051.01; `corpus audit`/270 belong to BD-019.03. `AllocationReceipt` stays with BD-045.02 (PLAN-DEFECT R2-6-1). The §45.3 shared-row rule is quoted for GATE-TWIN-DEC-01, with a registration sub-roster acceptance item. (E), (F), (G). | major |
| BD-045.02 | correctness / self-containment / tests | (Q) ×7. (O): this bead creates `fquarry-logistics`, the `fquarry-plant::wash` module (which BD-046.02 later splits) and `wash-balance`. It uses BD-035.02's commercial types and its `cost-floor`/`compare-actions` verbs, `PhysicalCalendarReceipt` (BD-031) and `maintenance inspect` (BD-033.02). (E), (F), (G). | major |
| BD-045.03 | correctness / self-containment / tests | (Q) ×2. Two bead notes de-quoted. (O): this bead creates `fquarry-authz` by moving BD-049.01..03's `fquarry-core::authz`, and creates `fquarry-field` (`FieldCoverage`, the field verbs, 436/437) and `fquarry-mcp`. It uses the BD-006/BD-049.01 authority types, BD-002, BD-003, BD-024.02 and BD-063. (E), (F), (G). | major |
| BD-045.04 | self-containment | (O): this bead creates `whiten`/`screen`. `ProcessRegime` and `EquipmentOperatingEnvelope` belong to BD-030.03; `evaluate-slate` (BD-030.03) and `compare-tiers` (BD-033.01) are extended, not re-created. (E). | minor |
| BD-045.05 | correctness / self-containment / tests | (Q) ×1. (O): the `DecisionCard` schema and `EvidenceValueCriterion`/`MeasurementOperationSpec`/`EvidencePortfolioPlan` belong to BD-040 in `fquarry-core::contract`, which this bead serves from `fquarry-decide`. `decision inspect` is BD-040's registry entry. This bead creates `evidence design`, `CompanyDecisionService`, `ReoptMode` and `PlanLineAssessment`. (E), (F). | major |
| BD-045.06 | self-containment / tests | (Q) ×1. (O): `ReverseCustodyPlan` and `logistics returns` belong to BD-045.02. This bead creates the receivables, procurement and incidents modules, `quality inspect-incident` among them. (E), (F). | minor |
| BD-045.07 | self-containment / tests | (O): the evaluation types belong to BD-035.01. This bead adds the calibration and study modules to the crates of BD-045.03 and BD-045.05. (E), (F). | minor |
| BD-045.08 | self-containment / tests | (O): this bead creates `fquarry-gym::season`. It uses `WorldCommitment` (BD-060) and `gym verify` (BD-037.01). (E), (F). | minor |
| BD-045.09 | correctness / self-containment / tests | (Q): GATE-SCOPE-01 now quotes the M0 duplicate-slot sentence. (O): this bead uses BD-068.01's milestone-parameterised modes. New acceptance item: commit the M2 collector and bundle driver scripts before measuring (§46.3 DESIGN, BD-064 precedent). (E), (F). | minor |
| BD-045.10 | self-containment / tests | (O). New acceptance item: collection uses BD-068.01's modes with the milestone set to M2, and this bead adds no source after the measurement. (E). | minor |
| BD-046 | none | It matches the plan: quotes current, row map complete, dependencies right. | — |
| BD-046.01 | self-containment / tests | (O): the comparison types and `twin bound` belong to BD-051.02, moved by BD-045.01. The shared-row rule and a claim sub-roster acceptance item were added. (F). | minor |
| BD-046.02 | correctness / deps / self-containment / tests | (Q) ×4 and one bead note de-quoted. The double ownership of the site-water types is resolved: BD-045.02 creates them in `fquarry-plant::wash`, and this bead splits the module into `fquarry-wash` (§16.4 ADJ-P-1). New edge to BD-045.02. Outline step 1 is corrected: GATE-WASH-02 M2 and GATE-PLANT-03 M2 were not reachable through BD-045. New acceptance item for split parity. (O), (F), (G). | major |
| BD-046.03 | correctness / self-containment / tests | (Q) ×1. Double ownership resolved: the field types and verbs belong to BD-045.03; `CloseCell`/`EconomicEvent` to BD-042.01; the oracle types and 438/439 to BD-062; the `acct` verbs to BD-042.02. This bead keeps only `EstimateRevisionRecord` (DESIGN). (O), (F). | major |
| BD-046.04 | self-containment / tests | (O): the calibration and study artifacts belong to BD-045.07. (F). | minor |
| BD-046.05 | self-containment / tests | (O): this bead extends BD-045.08's season module and manifest. (F). | minor |
| BD-046.06 | correctness / self-containment / tests | (Q) ×1. (O): this bead creates `downstream` and `compare-mixes` (BD-027 defers both to WP-36). (F). | minor |
| BD-046.07 | self-containment / tests | (O): `GymPolicyRef::Inference`/609 and `gym policy check` belong to BD-037.01; `LocalModelWorkerSpec`/535 to BD-011; `rider-status`/269 to BD-019.01. This bead creates the broker and `InferencePolicyArtifact`. (F). | minor |
| BD-046.08 | correctness / self-containment / tests | (Q): the GATE-SCOPE-01 sentence. (O). New acceptance item: commit the M3 driver scripts before measuring. (F). | minor |
| BD-046.09 | self-containment / tests | (O). New acceptance item: collection uses BD-068.01's modes with the milestone set to M3. | minor |
| BD-047 | correctness | (Q): the §45.4 M4 row now carries the KILL-PROG-STUDY check that I7 added. Outline step 3 runs that check on the BD-046.04 M3 disposition. | minor |
| BD-047.01 | correctness / self-containment / tests | (Q) ×3. (O): the `acct` verbs belong to BD-042.02; 501–508 to BD-016 (M0) and BD-042.02 (M1); the authority types to BD-006/BD-049.01. This bead creates `fquarry-capital` (including `CapitalCandidate`, per BD-021.02), `fquarry-fa-bridge` and the accounting pack. (F), (G). | major |
| BD-047.02 | correctness / self-containment / tests | (Q) ×1. (O): this bead extends BD-046.06's module. (F). | minor |
| BD-047.03 | correctness / self-containment / tests | (Q) ×2. (O): this bead creates `fquarry-gym::research` and 610, and extends BD-046.07's inference module. (F), (G). | minor |
| BD-047.04 | self-containment / tests | (O): this bead adds `capital::portfolio` to BD-047.01's crate, and creates `plant::topology` and `plant::circular`. (F). | minor |
| BD-047.05 | correctness / self-containment / tests | (Q): the GATE-SCOPE-01 sentence. (O). New acceptance item: commit the M4 driver scripts before measuring. (F). | minor |
| BD-047.06 | self-containment / tests | (O). New acceptance item: collection uses BD-068.01's modes with the milestone set to M4. | minor |

## Dependency change

- **Added** `br dep add fq-5kq fq-7t1`, so BD-046.02 (M3 WP-25) now depends on BD-045.02 (M2 WP-21).
  - **Justification:** ADR-WASH-01 (plan line 3103) says "Retain closed washing (`fquarry-plant::wash`, splitting to
    `fquarry-wash` at M3). Admit one bounded site network around the M2 T0 wet recipe and extend mode-by-mode at M3".
    §16.4 (line 3143) says "`wash` splits to `fquarry-wash` at M3 per ADJ-P-1".
  - **Why the edge is needed:** BD-046.02 moves and extends code and the M2 GATE-WASH-02 witness that BD-045.02 owns.
    Before the edge, BD-046.02 reached BD-045.02 by no path: BD-045 waits only on its exit-row children and
    collectors.
  - **Result:** `br dep cycles` reports no cycles. See PLAN-DEFECT R2-6-2.
- **Considered, not added:** BD-046.02 → BD-045.04. WP-25 says "admitted features of WP-23 only", after the ";", and
  WP-23 is optional. A blocking edge would hold FA-3 on an optional package. BD-046.02 now reads that disposition at
  the M3 split.
- **Removed:** none.

## PLAN-DEFECT

1. **R2-6-1: `AllocationReceipt` has its home in WP-21, but WP-20 consumes it first.** Minor.
   - **Evidence:**
     - The type is defined in §22.4 (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:6070`), which is WP-21's
       logistics.
     - §30.4 (`:9015`) says "Bind `BalanceReceipt::objective_scope` to the §22.4 `AllocationReceipt` objective". This
       is WP-20's tabular FA-5 balance.
     - In §46.2, WP-21 depends on WP-20 (`:14486`), so the consumer precedes the owner, and an edge from WP-20 to
       WP-21 would be a cycle.
     - Round 1 had both BD-045.01 and BD-045.02 listing the type.
   - **Bead handling (DESIGN, provisional):** BD-045.02 owns the type. BD-045.01 binds only through
     `AllocationObjectiveRef`.
   - **Proposed fix, either of:**
     - (a) state in §30.4 that the M2 tabular balance binds `AllocationObjectiveRef` and that WP-21 issues the
       `AllocationReceipt`;
     - (b) move `AllocationReceipt` into `fquarry-core::contract`, owned by WP-20. BD-031 already uses this pattern
       for `PhysicalCalendarReceipt`.
2. **R2-6-2: WP-25's dependency list omits WP-21.** Minor.
   - **Evidence:**
     - The §46.2 WP-25 row (`:14490`) lists "WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only".
     - WP-25's `fquarry-wash` is the M3 split of `fquarry-plant::wash`, which WP-21 builds at M2 (`:14486`
       "manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`"; ADR-WASH-01 `:3103`;
       §16.4 `:3143`).
   - **Proposed fix:** add "WP-21 for the `fquarry-plant::wash` module and the M2 site-water witness" to WP-25's
     Depends-on column. The bead edge above already matches this.

## Cross-batch notes (not changed here)

- **BD-051.01 and BD-051.02.** Both list `fquarry twin replay --manifest <digest>` as a verb they build. Pick one
  owner; §31.7 suggests BD-051.02, since 458's remedy is `twin replay`.
- **BD-042.02 and BD-062.** Both list `fquarry acct verify` and `fquarry acct close`. BD-042.02 (§39.6) looks like
  the owner, with BD-062 as a consumer.
- **BD-035.02.** Its e2e script is spelled `tests/e2e/bd-035-02.sh`; it should be `tests/e2e/bd-035.02.sh`.
- **`fquarry market fence-audit`.** BD-022, BD-019.02 and BD-035.02 each name it with no single owner. Name one.
- **BD-037.02 (M1).** It applies a continuation mark on `ReceivableClaim`. That type's §21.4 receivables module is
  WP-33's, built at M2 by BD-045.06, so either the M1 use needs its own minimal record or it should be deferred.
- **`EstimateRevisionRecord`.** BD-021.01 uses only a verifier-side fixture copy at M0. BD-046.03 now creates the
  production type (DESIGN). If an M1 tally bead needs it, that bead should own it instead.

BEADS R2 6 DONE beads=28 changed=27 split_children=0 edges_added=1 edges_removed=0 plan_defects=2
