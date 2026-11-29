# Bead polish R2-1: wire, core and the CLI surface

Agent R2-1, round 2. The plan was read at sha256 `7344bc0c27fd87f8`, with App. I.3 at lines 16022–16169. Every edit
used `br` with `--lock-timeout 60000` and `RUST_LOG=error`. Each bead was re-fetched just before its write, and the
stored text was checked byte-for-byte after it. No status changed (all 14 are still `open`), and no bead was split,
closed or deleted. Scratch copies (`*.orig.*`, `*.r2.*`, `*.final.*` and the `ed_*.py` edit scripts) are in the R2-1
scratch directory.

Checks run on every final text:
- **Quotes.** Blockquotes, fenced Rust and inline quotes were checked against the whitespace-normalized plan. The
  remaining hits are parser false positives on spans that sit between two quotes.
- **Acceptance items.** Each old item was diffed against its new form. None was dropped or weakened: changes are
  additions or line-number refreshes, plus one correctness fix in BD-043.01, explained below.
- **E2e names.** Every script uses the standard spelling, `tests/e2e/bd-<nnn>.sh` or `bd-<nnn>.<kk>.sh`.
- **Length.** No description exceeds 30k characters; the largest is BD-006 at 26.1k.

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-002 (fq-hxk) | correctness / self-containment / outline / tests | The **Exit 2** paragraph now gives FQUARRY-REF-492 and its §12.5 remedies. It previously said no code existed (R1-A P3). The DESIGN roster is replaced by the §34.7 M0 roster, verbatim, plus a concrete ID list. This bead binds the roster IDs in `scope.toml` (the file is BD-001.01's), and each wiring bead writes its own `verbs.toml` rows. M1 rows (BD-042.02's `acct` rows, BD-063's `site cockpit`) stay unbound, pending R2-2 PD2. `geo` and `market fence-audit` stay off M0 (R2-4 PD6/7). The §34.8 quote is fixed, and the L5 close rule replaces the R1-A P1 citation. Added the `crate:fquarry-cli` label and acceptance items for 492, the roster and constant parity. | major |
| BD-003 (fq-117) | correctness / self-containment / tests | Line refs refreshed (§36.4 :11765, §12.4 :1819, §12.6 :1933–1954). The exit table and refusals now say that 492 is emitted by BD-002 and registered by BD-007. The exit-2 example envelope carries 492 with `robot-docs tour`. Owners are named: `exchange` is BD-008's and `fa_intent` is BD-042.02's, pending R2-2 PD3 / R2-3b PD3. | minor |
| BD-004 (fq-csp) | correctness / self-containment / outline / tests | Title updated to the §47 title. The WP-02 row is current. The R1-A C1/P6 "no owner" text is replaced with §47 and §36.4 DESIGN, and the keyed draw boundary is named as BD-036's. Line refs refreshed. Verb wiring is BD-024.02's, with BD-002 doing the scope binding. Added the §47 kernelctl done-when. `WorldRef` now has one owner: this bead defines it, because `EvidenceCut.world` needs it first, and BD-006 re-exports it (acceptance item with duplicate control). | major |
| BD-005 (fq-4qv) | correctness / tests | The ADR-CORE-02 quote is replaced with the current text: half-even to the cent, or a registered authority mode such as the Texas half-up tie. The "no rounding mode" paragraph is rewritten, keeping truncation −$12,510.58 and the KAT-AGG-04 non-tie. The bootstrap-list text is now the plan's. Line refs refreshed. Added rounding known answers and negative controls. | major |
| BD-006 (fq-b7q) | correctness / self-containment / outline / tests | This resolves the round-1 BD-006/BD-040 timing note. BD-006 now carries the §27.4 `DecisionCard` schema (seven groups, verbatim) and `EvidenceValueCriterion` (verbatim) at M0, as DESIGN owner per R2-3b PD3 / R2-5b. INV-DEC-1 and the G-DEC-1 evidence-value checks are enforced at the type level, and downstream types are opaque refs. Owners are named for the §18 types (BD-026/027/027.01/027.02, per R2-5a-2), the §30.4 types (BD-034) and `PreparedEffect`/`DecisionReceipt` (BD-049.01). `WorldRef` is re-exported from BD-004. Verb wiring and the 492 rule updated. Added three acceptance items and an e2e step. | major |
| BD-007 (fq-ue0) | correctness / self-containment / outline / tests | Title updated to the §47 title. Added the `fquarry-core::registry` loader (DESIGN interface, outline step 6, acceptance item). Counts re-derived: 143 codes, 2:2 (492, 501) and 8:24, with the old 141 kept as history. Step 4 binds the constants of BD-004/005/006, compares BD-003's 491, asserts BD-008's six codes and leaves 492 parity to BD-024.03. It explains why there is no BD-002 or BD-008 edge. Exit 2 is now "492 CLI, 501 FA". Line refs refreshed. | major |
| BD-017 (fq-ilj) | correctness / tests | The bootstrap list is now BD-001/003/004/005/006/008/017 plus the clock beads (BD-018 capture, BD-048). The field names are BD-001.01's, not "BD-001 publishes them". ADR-VERIFY-05 line ref refreshed, the ADR-VERIFY-06 quote is made exact, and split-child script names are noted. Added a field-name parity acceptance item. | minor |
| BD-024 (fq-vlq) | correctness / self-containment / deps / tests | Title updated to the §47 title and the WP-07 row is current. The §47 dependencies (BD-009/010/013/048) are now listed as reached through the children. The BD-024.02 row reads BD-048's `forecast_lanes.toml` and does not create it. Added an M0 roster summary and fixed the §34.8 quote. The generator note is no longer a blockquote. Acceptance item 1 now carries the full §47 done-when. | major |
| BD-024.01 (fq-ee5) | self-containment / tests | The exit-2 example (unknown verb, 492, `robot-docs tour`) comes from BD-002's parser. Added a DESIGN exit-class source roster: the plan fixes only 2, 6 and 9; the other six classes have candidate sources limited to reachable routes, are registered before the run, and gaps are reported rather than faked. This bead owns `tests/conformance/js/`, which BD-043.01 and BD-045/046 reuse. | major |
| BD-024.02 (fq-oqo) | correctness / self-containment / deps / tests | The stale "no bead creates `forecast_lanes.toml`" text (R1-A P4) is replaced: BD-048 writes it on Day 1, and this bead reads it through BD-007's loader. BD-048 is listed under dependencies (the edge already existed). The §47 and §34.7 text replaces "no §47 bead" (P5). The §8.6 quote now carries 492. BD-002 binds `scope.toml` and this bead writes `verbs.toml`. BD-020's forecast routes are named. Added the M0 `ReadCutEvidence` ownership gap (new PLAN-DEFECT 1) with a fail-closed `Unknown` rule. | major |
| BD-024.03 (fq-27d) | correctness / self-containment / tests | Fixed the §34.8 quote. Simulate-absent and gym-status-absent now carry 492. An unregistered `robot-docs` argument gets 492, replacing "exit 2 or 533"; 533 is kept only for an INV-SCOPE-1 future ID. This bead extends BD-002's generator for `robot_docs` and completion (ADR-SURF-11), and owns the 492 constant ↔ registry parity check. Added two acceptance items and e2e steps 18–19. | major |
| BD-043 (fq-oh5) | correctness / self-containment / tests | Fixed the §34.8 quote and unquoted the generator note. Added an M1 route-ownership paragraph: `action simulate` is live at M1 (Sim only, 301 elsewhere), and `gym confirm status` is BD-037.01's. Tasks that need routes unwired under R2-2 PD2 are marked blocked at freeze and count as failed. The OC numbers were re-verified unchanged. | major |
| BD-043.01 (fq-h4o) | correctness / deps / tests | R1 error fixed: step 1 and its acceptance item said `action simulate` is absent at M1, but it is an M1 verb (§34.7). It is now tested live. The M1 absence control uses an M2+ verb with 492, and an unwired route is recorded as disabled, never passed. The JavaScript consumer leg of signed-byte parity is restored at M1 (§12.6 "Repeat … signed-byte conformance across M1 CLI"), reusing BD-024.01's fixture. Fixed the §12.4 exit-table quote (492 row, full exit-9 sentence) and the §34.8 quote. Edge to BD-059.01 for `ReadCutEvidence`. | major |
| BD-063 (fq-itg) | self-containment / tests | Ownership stated: this bead creates `registries/service_objectives.toml` and the §34.4 service/cockpit types. `ReadCutEvidence` is BD-059.01's. `RestoreReplayTime` and `StoragePerSiteYear` bind to BD-059's stage-roster workload (R2-2 PD4). `site cockpit`'s `verbs.toml` row is here, and its M1 `scope.toml` binding is pending R2-2 PD2. Added two acceptance items. | minor |

## PLAN-DEFECTs

1. **No M0 owner for read-cut metadata, which the M0 read routes need (major).**
   - Evidence:
     - §13.4 DESIGN (plan lines 2233–2257) defines `ObservationFreshness` and `ReadCutEvidence` and says "Use the
       same read metadata on direct, cached, offline and historical reads".
     - §13.6 (lines 2295, 2301, 2315) has the M0 ledger routes use 238 for "a fresh-purpose read at a stale head".
     - INV-SURF-13 (§34.5) requires every query to carry "its actual scoped committed head or explicit
       unavailability, with observation freshness and lag".
     - §47 BD-024 (line 14614) puts the `ledger` routes at M0.
     - §13.7 (line 2368) labels "Read-cut controls (M1, GATE-LEDGER-03, DESIGN)", and the beads give
       `fquarry-ledger::read_cut` to BD-059.01 (M1).
     - BD-024.02 (M0) cannot reach BD-059.01, and an edge would make an M0 bead wait on M1. BD-009 says
       `ledger verify/replay` "return the read-cut evidence" without owning the type.
   - Proposed fix: add a §13.4 DESIGN sentence: "BD-009 (WP-03, M0) builds `ObservationFreshness`,
     `ReadCutEvidence` and the G-READ-CUT-1 current-decision guard, with the M0 stale-head control (238); BD-059.01
     measures the M1 read-cut controls on them." BD-059.01 already depends on BD-009.
   - Interim (BD-024.02): project what the ledger library reports, and use `Unknown`, never `Current`, where it
     reports nothing. The 238 control stays required.
2. **`WorldRef` has two plausible homes and the wrong build order (minor).**
   - Evidence:
     - §9.4 (lines 1196–1199) has `EvidenceCut { …, world: WorldRef, … }`, which is BD-004's type.
     - §33.4 DESIGN (line 10610) says "`fquarry-core::contract` and `authz` own the authority types". The enum is
       defined at lines 10630–10635.
     - §47 orders BD-004 before BD-006 (line 14596: BD-006 depends on BD-004).
   - Proposed fix: one DESIGN sentence in §9.4 or §33.4: "`WorldRef` is defined with the typed ids in
     `fquarry-core::ids` (BD-004) and re-exported by `contract`."
   - Interim (BD-004, BD-006): applied this way.
3. **§34.8's `action simulate` absence sentence reads as if it applies at every milestone (minor).**
   - Evidence:
     - §34.8 (lines 11326–11328) puts "Verify `action simulate` is absent from the executable registry and direct
       invocation exits 2 … Test `capabilities`, `action simulate` and `gym confirm status` at their admitted
       stages" inside a paragraph that says "Require the same results on every admitted projection at its own
       milestone". It is quoted verbatim into the M1–M3 stage beads (BD-043, BD-045.03/.05, BD-046.02).
     - §34.7 (line 11255) makes `action simulate` an M1 verb, but polish R1 applied the absence check at M1
       (BD-043.01).
   - Proposed fix: begin the sentence with "At M0 (BD-024),", and add "At M1 and later, test `action simulate` live
     in Sim and check absence on a verb registered above the active milestone."
4. **The M0 envelope fixture names sources for only three of its nine exit classes (minor).**
   - Evidence:
     - §12.6 (lines 1934–1935) says "With nine exit classes (0 plus 2–9), verify 9/9 examples through CLI and
       reference wire decoding".
     - §34.4 names the stale-basis and unknown-commit examples only. §12.5 gives exit 2 (492).
     - At BD-024.01's place in the graph, only BD-010's intake route, `action status` and BD-002's parser are
       reachable. Nothing says which route yields exits 0, 3, 4, 5, 7 and 8, or whether fault-injected inputs on
       BD-010's route qualify.
   - Proposed fix: a §12.6 DESIGN sentence: "Each class's example comes from a registered route and input recorded in
     the GATE-SURF-02 roster before the run; fault-injected inputs on the M0 Sim intake route qualify."
   - Interim (BD-024.01): a candidate table.
5. **The `fquarry-core::registry` loader has an owner but no contract (minor).**
   - Evidence:
     - §36.4 DESIGN (line 11792) says "BD-007 (WP-02) the `registry` loader", and §46.2 (line 14465) and §47
       (line 14597) name it.
     - No plan text says what it loads, what it refuses or what it returns. The related text is App. H.1 (line
       15665: "versioned TOML files") and §34.3 (lines 11005 and 11059: "hash the effective version", "Persist the
       generated registry cut").
   - Proposed fix: add to App. H.1: "`fquarry-core::registry` (BD-007) loads each registry strictly (unknown field,
     duplicate key and unsupported version refused) and returns typed rows with the canonical content digest
     recorded in `RegistryCutRef`; generators that precede BD-007 parse their own registry."
   - Interim (BD-007): applied as DESIGN.

### Existing PLAN-DEFECTs this batch relies on (not counted)

- **R2-2 PD2** (no M1 verb roster binding; no owner for the §33.8 cell routes). This gap now also affects BD-002 (M1
  rows stay unbound), BD-043 (the prepare/explain and world/conflict task groups need `desk brief`, `plan check`,
  `action prepare` and `action simulate`; blocked tasks count as failed), BD-043.01 (live `action simulate`) and
  BD-063 (`site cockpit` binding). Additional evidence: GATE-ROBOT-01 cannot pass if a critical task needs an
  unwired route.
- **R2-2 PD3 / R2-3b PD3**: the `fa_intent` owner is cited in BD-003, and the `DecisionCard` schema owner is
  applied in BD-006 as DESIGN.
- **R2-2 PD4**: the BD-059 workload is applied in BD-063.
- **R2-4 PD6 and PD7**: `market fence-audit` and `geo` are kept off the M0 roster in BD-002.
- **R2-5a-2**: the §18 type owners are cited in BD-006.

## Edge justifications

- **Added: fq-h4o → fq-r9h (BD-043.01 → BD-059.01).**
  - Why: §45.3 GATE-SURF-02 M1 (line 14349) requires the "fresh/stale read-cut projection", and step 7 projects §13.4
    `ReadCutEvidence`.
  - BD-059.01 owns `fquarry-ledger::read_cut` at M1, and nothing reached it from BD-043.01.
  - BD-059.01 depends only on BD-008, BD-009 and BD-013, so there is no path back. `br dep cycles` reports none.
  - WP-19 already depends on WP-03 transitively, so no new work-package edge is induced.
- **Checked, already present:** fq-oqo → fq-51t (BD-024.02 → BD-048), named in §47 BD-024's dependencies and H.1
  line 15679 ("written by BD-048 on Day 1; BD-024 reads it"). Now listed in the description.
- **Rejected:**
  - BD-002 → BD-007 would close the WP-01 ↔ WP-02 cycle. BD-024.03, which reaches both, checks the 492 parity
    instead.
  - BD-007 → BD-008 would induce WP-02 → WP-03 against WP-03 → WP-02. BD-008 → BD-007 would deadlock the close order
    through BD-013 (R2-2). BD-007 registers and goldens the six codes, and BD-009 switches the ledger to them.
  - BD-024.02 → BD-059.01 would make an M0 bead wait on M1. Logged as PLAN-DEFECT 1 instead.

## Cross-batch notes

- **BD-009 (fq-or1):**
  - BD-007 step 4 now names BD-009 as the bead that switches `fquarry-ledger`'s BD-008 constants (231/6, 232/8,
    235/5, 267/8, 306/6, 310/9) to the generated `RefusalCode`. BD-009 reaches both BD-007 and BD-008.
  - It is also the proposed M0 owner of `ReadCutEvidence` (PLAN-DEFECT 1), pending the lead.
- **BD-008 (fq-q4m):** no change needed. Its six constants are registered and asserted in BD-007's golden, and no
  edge is added.
- **BD-059.01 (fq-r9h):** BD-043.01 now depends on it for `ReadCutEvidence`. If the lead moves the types to BD-009 at
  M0, BD-059.01 consumes them and keeps the M1 controls.
- **BD-049.01 (fq-hon) and BD-045.03 (fq-bp5):** `WorldRef` is now defined by BD-004 and re-exported by BD-006's
  `fquarry-core::contract`. "Imported from BD-006" still holds as an import path, but the defining bead is BD-004.
  `Charter`, `Mandate` and `ActionIntent` stay BD-006's.
- **BD-040 (fq-ah3), BD-054 (fq-82q), BD-055 (fq-y8d) and BD-045.05 (fq-ryn):**
  - BD-006 now carries the `DecisionCard` schema and `EvidenceValueCriterion` at M0. All four reach BD-006.
  - BD-054 can drop its "owner open" note and its `Pending` stand-in.
  - BD-045.05's R2-6 text attributes the schema and `EvidenceValueCriterion` to BD-040. It should name BD-006.
    BD-040 keeps `MeasurementOperationSpec` and `EvidencePortfolioPlan`.
- **BD-021.07 (fq-tph) and BD-021.08 (fq-cqi):** BD-006 no longer names BD-021.07 as a first consumer of §18 types.
  The M0 batteries use verifier-side copies, and the production owners are BD-026/027/027.01/027.02 at M1 (R2-5a-2).
- **BD-010 (fq-wyu):** BD-024.01's exit-class roster lists DESIGN candidates on BD-010's intake route:
  - exit 3: payload missing its basis (102);
  - exit 4: incomplete source cut (309);
  - exit 5: injected pre-publication I/O fault (235);
  - exit 7: non-Sim world (301);
  - exit 8: tampered frame (232).

  If BD-010's route cannot produce one of these, BD-024.01 records a gap. BD-010 may want to state which error
  paths its route exposes.
- **BD-001.01 (fq-i8u):** BD-002 now writes the M0 verb-roster rows into `registries/scope.toml`, while BD-001.01
  keeps the file, its schema and the package entries. BD-002's acceptance item checks that those entries are
  byte-identical after its edit.
- **BD-045 and BD-046 children:** reuse BD-024.01's `tests/conformance/js/` for their signed-byte repeats.

## Round-2 focus checklist

- **I7 items in this batch:**
  - REF-492 is applied in BD-002, -003, -006, -007, -024, -024.01/.02/.03, -043, -043.01 and -063.
  - REF-239 and the 143/2:2/8:24 counts are in BD-007.
  - Half-even rounding is in BD-005.
  - The bootstrap list and clock beads are in BD-005 and BD-017.
  - The M0 verb roster is in BD-002, BD-024 and BD-024.02/.03.
  - The new §47 titles are applied to BD-004, BD-007 and BD-024.
  - None of these beads cites the reused codes 104 (beyond BD-005's own row), 601, 608 or 532, nor GATE-VERIFY-04,
    INT-NUM-001, `h-rayon-roster.toml`, TWIN-01 or the Week-1 table.
- **Round-1 cross-batch note:** BD-006/BD-040 DecisionCard timing is resolved in BD-006. The BD-068.01 milestone
  parameter is outside this batch.

BEADS R2 R2-1 DONE beads=14 changed=14 split_children=0 edges_added=1 edges_removed=0 plan_defects=5
