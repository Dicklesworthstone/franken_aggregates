# Bead polish R3, batch T1: M0 bootstrap through the first batteries

This pass covered the 23 beads of segment T1, in implementation order: BD-001.01, BD-001.02, BD-001, BD-003, BD-005,
BD-017, BD-002, BD-004, BD-006, BD-007, BD-008, BD-010, BD-011, BD-013, BD-009, BD-012, BD-015, BD-016, BD-018.01,
BD-018, BD-021.01, BD-021.02 and BD-021.03.

For each bead the pass did four things:
- folded the history sections into the sections they amend, then removed them;
- removed provenance notes (R1-A, R2-n, I7, I8, "polish R…") and stale raw plan line numbers, keeping § anchors, ids
  and `part:line` anchors into other files;
- ran a cold-start read;
- checked that everything `Depends on` says the bead receives comes from an earlier bead.

How each change was checked:
- Every write went through `br update … --lock-timeout 60000` with `RUST_LOG=error`, from a fetched-and-edited
  scratch file, and was read back and compared (exact match).
- At the end all 23 live beads were re-read and compared with the pushed text (23/23 equal). No status changed: all
  23 are still `open`.
- Every blockquote sentence and quoted table row in the 23 beads was checked as verbatim against the current plan.
  The three stale quotes found (§38.8 `doj_ftc.cis` row, the §38.8 group table, the §46.3 BD-018 sentence) were
  refreshed.
- Each bead now has exactly one `## Ownership` section.
- No dependency edge was added or removed; `br dep cycles` reports no cycles.

## Beads

| bead | changes (correctness / self-containment / outline / split / deps / tests / none) | one line | severity (major / minor) |
|---|---|---|---|
| BD-001.01 (fq-i8u) | correctness / self-containment | Provenance note removed. DESIGN note added: the `MilestoneScope`/`CleanBuildManifest`/`ScopeCheckEvidence` types are xtask-local. `ControlResult` given a DESIGN shape. Outline step 2 no longer says `scope.toml` holds "the M0 verb IDs", which are BD-002's rows. Noted that `required_exit_stages` has no writer (PLAN-DEFECT R3-T1-1). Ownership section added. | minor |
| BD-001.02 (fq-9fw) | correctness / self-containment / tests | Folded the I7 section: full App. F.1 commits (mining `f3134cb2…`, networkx lift `16d42659…`) and the quoted §35.4 DESIGN on `plan_evidence_bundle: Option` (None until BD-057; no edge to BD-057). Added the §35.7 row class (asupersync required; franken-kernel/evidence/decision and fsqlite optional) to the description and the AC. Ownership section added. | minor |
| BD-001 (fq-3hw) | self-containment | "(split child, R1-A)" provenance removed. Ownership section added: the parent owns only `tests/e2e/bd-001.sh` and the integration evidence. | minor |
| BD-003 (fq-117) | correctness / self-containment / outline / tests | Folded the I8 section. `fa_intent` v1 (`FaIntentEnvelope`, `PostSlotKey`, §39.4 DESIGN, quoted) is now owned here, with an outline step and its file, and the superseded "not in this bead … BD-042.02" clause is gone. `WorldRef` quotes §33.4. The AC "numeric (non-string) amount" item was wrong (§39.4 has no amount field) and now tests the exact counter `generation` as a JSON number token. Ownership section added. | major |
| BD-005 (fq-4qv) | correctness / self-containment | Folded the I7 section. Removed R1-A/R2-1/I7 provenance and about 15 stale line numbers; the description and the AC had cited two different stale lines for one §25.4 rule. States that this bead creates the `fquarry-core` package: it is the first core bead, and BD-017 lives in `fquarry-wire`. Ownership section added. | minor |
| BD-017 (fq-ilj) | correctness / self-containment | R2-1 provenance and 5 stale line numbers removed. Ownership states that this bead owns the `StepRecord` DTO in `fquarry-wire::steplog`, and that BD-013 checks the records with its own implementation and never links `check_log`. The AC self-reference "precedes BD-017" fixed. | minor |
| BD-002 (fq-hxk) | correctness / self-containment / tests | Folded the I7 and I8 sections. The M1 roster is now the §34.7 DESIGN with its named owners. The off-roster `geo` and `market` remedies name `fquarry robot-docs refusal <code>` at M0 (§10.6, §21.6 DESIGN). Removed the stale "plan states no M1 roster / pending lead". Fixed double ownership: BD-024.02 writes `claim explain`, and the `fquarry-verify bundle` row is BD-002's. +1 AC (row ownership); a joined AC item split back into two. | major |
| BD-004 (fq-csp) | correctness / self-containment | Provenance and about 10 stale line numbers removed. `WorldRef` quotes §33.4 DESIGN. The AC e2e parenthetical said "precedes BD-017", but the bead depends on BD-017; it now says the bead logs standalone because it precedes BD-013 (§47 intro). Ownership section added. | minor |
| BD-006 (fq-b7q) | correctness / self-containment / outline | Folded the I8 section. DecisionCard schema quotes §27.4 DESIGN. The §28 identity ids (§14.4 DESIGN) are now in scope and outline step 6. The §18 owners cite §18.4 DESIGN. `DepositDomainId` and the custody ids listed as not built here. AC e2e parenthetical corrected as in BD-004. Ownership section added. | minor |
| BD-007 (fq-ue0) | correctness / self-containment | Folded the I7 and I8 sections. The loader contract now quotes App. H.1 "DESIGN (registry loader)". §34.3 corrected to §34.4. Round-2 consumers named. Removed the sha and line history from the description and the AC. Re-derived the golden from App. I.3: 143 codes; for the 20 rows (301–310, 601–610) whose I.3 statement names no exit, the exits come from the §33.7 and §32.7 tables. Exits 2:2, 3:35, 4:39, 5:4, 6:15, 7:21, 8:24, 9:3, matching the bead. Ownership section added. | minor |
| BD-008 (fq-q4m) | correctness / self-containment | Folded the I7 section; the 232/267 precedence was already in the table. Removed the "Polished in R1-A … line numbers at the generator sha" note and about 20 stale line numbers. The bead said BD-007 "binds" its constants; now BD-007 registers and goldens the six rows and BD-009 switches them. AC e2e parenthetical corrected. Ownership section added. | minor |
| BD-010 (fq-wyu) | correctness / self-containment / outline | Folded the I8 section: quoted the §12.6 exit-class example DESIGN, with fixture inputs for exits 3/4/5/7/8 in outline step 7, and the §45.3 sub-roster DESIGN. The bead said "Create `fquarry-runtime`"; the package skeleton and pinned `Cargo.toml` are BD-001.02's (its DESIGN), so this bead writes the source and adds only path dependencies. `KernelCtl` owner named (BD-004). R1-A dependency provenance removed. Ownership section added. | minor |
| BD-011 (fq-f23) | self-containment | Folded the I7 section; 532 for a deadline or cancellation abort was already in the table. "(I7)" and 4 stale line numbers removed. Candidate graph owner is BD-001.02. Depends-on now says what arrives through BD-010. Ownership section added. | minor |
| BD-013 (fq-n16) | correctness / self-containment / tests | Cold start: states that this stage's receipt is the verifier's own toy-gate `Pass` run as the verifier OS user, and that BD-068 re-verifies it (§46.3). `StepRecord` is BD-017's schema; the verifier checks it itself and never links `check_log` (+1 AC). The verb row is BD-002's, and the binary does not use `fquarry-cli`'s generated parser (§34.4; DESIGN). Ownership section added. | minor |
| BD-009 (fq-or1) | correctness / self-containment / outline / tests | Folded the I8 section. Added the `read_cut` module with `ObservationFreshness`/`ReadCutEvidence` (§13.4, verbatim), the quoted §13.4 "DESIGN (read-cut owner)", the read-cut rules, INV-LEDGER-7/G-READ-CUT-1, the FQUARRY-REF-238 row and outline steps 5–6. The BD-008 refusal-constant switch is now in scope (+1 AC). R1-A/R2-2/I7 provenance and about 14 stale line numbers removed. Ownership section added. | minor |
| BD-012 (fq-2su) | self-containment / tests | Folded the I7 section; 601 and the six channels were already in the body. I7/R1-A provenance and 4 stale line numbers removed. Depends-on lists what arrives transitively. +1 AC for `crates/fquarry-sealer/CONTRACT.md`, which was missing (AGENTS.md: each crate has one). Ownership section added. | minor |
| BD-015 (fq-yr8) | correctness / self-containment / tests | The I7 "Plan update" paragraph is replaced by the quoted §35.4 DESIGN. Ownership clash fixed: the bead said it "writes" `StackUseRecord`s, but §35.4 says "BD-001.02 writes the M0 lock". It now reads the lock rows with its own decoder, records pinned builds in the bundle `PinSet` and writes no lock row (+1 AC: lock byte-identical). `EvidenceStatus` belongs to BD-057, which is downstream, so a verifier-local four-variant enum serves in the interim (PLAN-DEFECT R3-T1-3). Ownership section added. | major |
| BD-016 (fq-wic) | correctness / self-containment / outline / tests | Folded the I7 section (App. F.1 licence ordering, quoted; GATE-LIC-01 is BD-019.01's) and the I8 section. Outline step 5 names the stand-in owners: BD-042.01, BD-042.02 and BD-003. BD-003 is already upstream, so "waits for" was wrong; the bead still mirrors locally. Full FA commit stored. +2 AC (full commit; no production-type import). Ownership section added. | minor |
| BD-018.01 (fq-hks) | correctness / self-containment / tests | Folded the I8 section. §38.4 now defines `MirrorFailure`: added verbatim and the PLAN-DEFECT note dropped. Stale verbatim §38.8 quotes refreshed: the group-table header, `MinesProdQuarterly` only, the PA 2012–2024 `Unavailable` rule, the `doj_ftc.cis` case records from the FTC index and the `doj_ftc.cis` priority row. App. E.1 "Abbreviated URLs (DESIGN)" quoted, with the `txdot.bids` expansion derivation (+AC). The §46.3 quote refreshed. Round-1, R2-4, I7 and R1-B1 provenance removed. The ownership paragraph moved to a `## Ownership` section. | major |
| BD-018 (fq-9v7) | correctness / self-containment | Folded the I7 section; BD-068 now checks the standalone clock log (§46.3, §47 quoted). Removed the "Scope after the round-1 split" heading and the "Polish R2-4 replaced … see the I7 section" note. Refreshed the stale verbatim `doj_ftc.cis` row and the §46.3 quote ("the capture part of BD-018"). `MirrorFailure` added to the verbatim §38.4 block. Ownership section added. | minor |
| BD-021.01 (fq-0c6) | correctness / self-containment | Folded the I8 section into outline step 3. It quotes §25.4 "DESIGN (type owners)" and replaces the stale text saying `SeveranceTrigger` had no owner (BD-042.01 owns it). Converted about 33 stale `:NNNN` plan-line anchors to §25.8, §25.4 or §39.8. R2-3a/R1-B2/R2 provenance removed. Ownership section added. | minor |
| BD-021.02 (fq-7el) | self-containment | R2-3a/I7 provenance and 4 stale plan-line anchors removed (§26.8; §45.3's GATE-VERIFY-04 row names the E020 answer). Re-derived every value with exact rationals: 104.0691662, 109.8523155, 114.0691662, 119.8523155, 107.15 and 104.98; EAA 0.7258 and 0.5692 (+27.5 %). All match. Ownership section added. | minor |
| BD-021.03 (fq-bm6) | correctness / self-containment | R2-3a provenance and about 9 stale `plan:NNNN` anchors converted to §14.8, §14.1, §41.2 or §45.3. Contradiction fixed: Depends-on said the fixtures freeze FQUARRY-REF-802, but no M0 control uses it (outline and AC list 110/111/801/803/804); 802 is raised by BD-030.01 at M1 and by KILL-DEP-BLOCK. Re-derived the bridge, royalty and burden values; all match. Ownership section added. | minor |

## PLAN-DEFECT list

1. **R3-T1-1: no writer for `MilestoneScope.required_exit_stages`.**
   - Evidence: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:11916` (§36.4, `required_exit_stages: Vec<Digest>, //
     §40.5 registered_stage, one per §45.3 exit row in this scope`). No plan sentence or §47 row names the bead that
     writes these entries into `registries/scope.toml`. BD-025's roster check and BD-068.01 read them. BD-001.01
     builds the type and BD-002 binds verbs.
   - Effect: the field may stay empty, and nothing in the plan makes that fail closed.
   - Proposed fix: name the writer in §36.4 or §46.3. BD-068.01 is the natural owner, since it holds the M0 roster of
     the §45.3 exit rows; BD-014 (stage-design lint) is the alternative. State that an empty list fails GATE-SCOPE-01.
2. **R3-T1-2: AGENTS.md contradicts §34.7 on M0 verb registration.**
   - Evidence: `AGENTS.md:370–371`: "Each bead that wires a route writes its own `registries/verbs.toml` row and its
     milestone binding in `registries/scope.toml` (§34.7); BD-002 owns only the schema and the generated parser."
     `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:11342` (§34.7 M0 DESIGN): "BD-002 registers the roster, the named
     beads wire the routes, and GATE-SCOPE-01 checks it." At M0, BD-002 binds every roster verb in `scope.toml`; the
     AGENTS.md rule matches only the M1 roster DESIGN.
   - Proposed fix: qualify the AGENTS.md sentence as "From M1, each bead that wires a route …; at M0 BD-002 registers
     the §34.7 roster."
3. **R3-T1-3: `EvidenceStatus` has no M0 owner.**
   - Evidence: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:11603–11607` (§35.4 `SourcePin.evidence_status:
     EvidenceStatus`) is used at M0 by BD-001.02 (lock rows) and BD-015 (pinned builds).
     `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:13618` (§40.5 `pub enum EvidenceStatus`) lives with
     `PlanEvidenceBundle` in WP-32's `fquarry-verify::plan_evidence` (`:14607`), which BD-057 builds. BD-057 is
     downstream of both (BD-057 ← BD-016 ← BD-015).
   - Current workaround: BD-001.02 keeps an xtask-local copy and BD-015 a verifier-local four-variant enum (DESIGN,
     marked OPEN in BD-015).
   - Proposed fix: §40.5 or §36.4 names BD-015 as the builder of `EvidenceStatus` in `fquarry-verify::plan_evidence`.
     BD-057 then adds `PlanEvidenceBundle` and `ReproduciblePin` on it, and xtask keeps a mirror checked by a golden.
4. **R3-T1-4: the step-log library has no named module.**
   - Evidence: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:11860` (§36.4: `fquarry-wire` is "std+serde
     `envelope`, `exchange`, `noclaim` and `fa_intent`") and `:14722` (§47 BD-017 row) name no home for BD-017's
     e2e logging library. BD-017 places it in `fquarry-wire::steplog` (DESIGN).
   - Proposed fix: add `steplog` to the §36.4 `fquarry-wire` row, or name the module in the §47 BD-017 row.

## Cross-batch notes

- **BD-042.02 (fq-5u9, `fa_bridge`):**
  - Its at-a-glance line still says it "Builds … `fquarry-wire::fa_intent` (FMT-FAINTENT-1)".
  - Its AC item "Ownership and routes" says `PostSlotKey` is "defined in `fquarry-runtime::fa_bridge`" (checked live
    at the end of this batch).
  - §39.4 DESIGN and §36.4 DESIGN ("BD-003 (WP-02) builds the v1 `fquarry-wire::fa_intent` DTOs") give
    `FaIntentEnvelope` and `PostSlotKey` v1 to BD-003. Its own line 52 already says so.
  - Fix: reword line 7 and the AC to "consumes BD-003's v1 DTOs; builds `PostSlot`, `PostSlotState` and
    `VerifiedFaReceipt`".
- **BD-057 (fq-34p):**
  - Replace BD-015's verifier-local four-variant evidence-status enum with the shared `EvidenceStatus` in
    `fquarry-verify::plan_evidence`.
  - Add a check that BD-015's `PinSet` records and BD-001.02's lock rows use only the four §40.5 variants (see
    PLAN-DEFECT R3-T1-3).
- **BD-025 / BD-068.01 / BD-014:** whichever bead the lead names for `required_exit_stages` (PLAN-DEFECT R3-T1-1)
  needs the write in its scope and AC.
- **BD-024.01 (fq-ee5), check only:** BD-010 now commits to fault-injection inputs on its intake route for exits 3
  (102), 4 (309), 5 (235), 7 (301) and 8 (232). It reports a class the route cannot produce as a roster gap. BD-024.01's
  roster can cite those inputs by fixture id.

## Summary

BEADS R3 T1 DONE beads=23 changed=23 split_children=0 edges_added=0 edges_removed=0 plan_defects=4
history_sections_folded=18
