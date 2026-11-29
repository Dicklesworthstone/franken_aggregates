# Bead polish R3, batch T2: the M0 batteries, ingest, the stage-design lint and the first M1 owners

This pass covered the 23 beads of segment T2, in implementation order: BD-021.04, BD-021.05, BD-021.06, BD-021.08,
BD-021.09, BD-021.10, BD-021.11, BD-021.12, BD-021.13, BD-021.14, BD-021.15, BD-023, BD-024.01, BD-019.01, BD-019.02,
BD-019.03, BD-019, BD-021.07, BD-021, BD-022, BD-014, BD-026 and BD-028.

For each bead the pass did six things:
- folded the history sections (`## Plan updates from the R1 PLAN-DEFECT integration (I7…)`, `## Plan updates from the
  R2 integration (I8…)`, the "Child dependency changes in polish round …" sections and the R2 ownership heading) into
  the sections they amend, then removed them;
- removed provenance notes (polish R1/R2-n, "edge added R2-3a", I7/I8, R1-B2, R1-C, "PLAN-DEFECT R2-5a-n", round-1
  split notes, references to scratch scripts), keeping § anchors, registered ids (ADJ-R1-n and the like) and
  `part:line` anchors;
- added one `## Ownership` section (creates / consumes from which bead / does not create);
- remapped every stale full-plan line anchor to the current plan, using a line map from the pre-I8 plan. Backtick
  anchors, bare table numbers and anchors split across a line were mapped by hand and checked against the line text;
- ran a cold-start read (which file, type, value and refusal; what closes the bead) and fixed what the bead could not
  answer from the plan;
- checked that everything under `Depends on` is produced by an earlier bead and is reached through a live edge.

How each change was checked:
- Every write went through `br update … --lock-timeout 60000` with `RUST_LOG=error`, from a fetched-and-edited copy
  in the scratch directory (edits applied as exact unique replacements, never retyped). Each write was read back
  and compared byte for byte; every one matched.
- At the end all 23 live beads were re-read: 23/23 changed, 23/23 have exactly one `## Ownership` section, no history
  heading or provenance marker remains (the only `R1-n` strings left are the plan ids ADJ-R1-1/2/3), and no status
  changed (all 23 are still `open`).
- Every blockquote paragraph in the 23 beads was checked as verbatim against the current plan (whitespace-normalised;
  pieces between `[...]` elisions checked separately). Seven stale or truncated quotes were replaced with current
  text: §32.9 Exploit denominators (BD-023), §12.6 M0 fixture (BD-024.01), App. F.1 (BD-019.01, BD-026), §18.4 DESIGN
  (BD-021.07), GATE-PLANT-01 (BD-021.05), §41.2 GATE-VERIFY-02 (BD-014). The quoted §17.5 block in BD-028 skipped
  five invariants without an elision mark, so `[...]` markers were added.
- Two dependency edges were added (below); `br dep cycles` reports no cycles. No edge was removed.

## Beads

| bead | changes (correctness / self-containment / outline / split / deps / tests / none) | one line | severity (major / minor) |
|---|---|---|---|
| BD-021.04 (fq-t1u) | correctness / self-containment / tests | `CustodyMass` was credited to BD-006/BD-004. It is §17.4 `fquarry-tally::custody` (BD-028, M1), so the battery now defines verifier-local mirrors of it and of the undefined `WaterQuanta` (PLAN-DEFECT R3-T2-1). The BD-005 drop is cited to §47; the BD-017 reach is stated; BD-030.02 is named as the M1 normal-path rerun of fixtures 1, 2 and 4. Two provenance notes removed, 11 anchors remapped, Ownership added, one AC added. | major |
| BD-021.05 (fq-hbb) | correctness / self-containment / outline / tests | Folded the I8 section. Replaced the stale GATE-PLANT-01 quote. The M1 production rerun is fixtures 1, 2 (without the Whiten bypass closure), 6 and 7; fixture 3 (KA-AGG-14) and the bypass closure wait for GATE-PLANT-03 on the M2 `whiten` candidate, so this M0 receipt runs them in full. §16.4/§17.4 types are mirrors. Ownership added, 2 AC added, anchors remapped. | major |
| BD-021.06 (fq-caz) | self-containment | Removed 2 provenance notes (TALLY-05 OPEN/I7 history; "polish I7" in the AC). Ownership added; anchors remapped, including the "plan NNNN" forms. | minor |
| BD-021.08 (fq-cqi) | correctness / self-containment | Folded the I8 section into Depends on and the outline: the §18 contract types land at M1 with the owners §18.4 names (BD-026, BD-027.01, BD-027.02, BD-027), and this battery checks the wire bytes with verifier-local mirrors. Removed 9 provenance notes. Ownership added; anchors remapped (3 by hand). | major |
| BD-021.09 (fq-xuq) | self-containment | Removed 7 provenance notes (I7/R1/R2 history in the roster status, the BD-005 and BD-014 notes, AC 13). §20.4 promise types marked as mirrors (BD-027 owns them at M1). Ownership added; anchors remapped. | minor |
| BD-021.10 (fq-9sq) | self-containment | Removed 3 provenance notes. Ownership added; anchors remapped (one by hand). | minor |
| BD-021.11 (fq-93y) | self-containment | Removed 3 provenance notes. Ownership added; anchors remapped. | minor |
| BD-021.12 (fq-87d) | self-containment | Removed 4 provenance notes, including a reference to a scratch script. Ownership added; anchors remapped. | minor |
| BD-021.13 (fq-rmp) | correctness / self-containment / tests | Folded the I8 section into outline step 3: BD-045.01 (M2) owns the networkx simplex `LiftRecord` row in BD-026's registry. BD-021.12 and BD-021.13 both claimed `known_answers/logi.rs`; this bead's module is now `logi_int.rs` (DESIGN), so each file has one owner (AC updated). Removed 9 provenance notes. Ownership added; anchors remapped. | major |
| BD-021.14 (fq-gwx) | self-containment | Folded the I7 section (the roster rule was already in the body; the Gettysburg source-ton note moved into the roster paragraph). Removed 5 provenance notes. Ownership added; anchors remapped. | minor |
| BD-021.15 (fq-qe9) | self-containment | Folded the I7 section; roster, tolerance and Part P were already in the body through the §35.7 quote. Removed 9 provenance notes. Ownership added (the `fquarry-oracles` runner, `int_num.rs`); the BD-001 reach for the oracle crate is stated. Anchors remapped. | minor |
| BD-023 (fq-z4r) | correctness / self-containment / tests | Replaced the stale §32.9 "Exploit denominators" quote: I8 added the from-M1 per-route applicability freeze and its *Why*. `CustodyMass` was credited to BD-004; it is now a verifier-local mirror (BD-028 owns it at M1). Removed 4 provenance notes. Ownership added (`fquarry-verify::scores` as this bead's DESIGN module); 5 backtick anchors remapped by hand; AC 13 adjusted. | major |
| BD-024.01 (fq-ee5) | correctness / self-containment / deps | Replaced the stale §12.6 M0 fixture quote (the exit-class roster DESIGN and its *Why*). Folded the I8 section into "Exit-class sources". The reach was wrong: BD-002 does not reach BD-003, and BD-003 comes through BD-010. The exit 3/4/5/7/8 sources now cite BD-010's fault-injection fixture inputs by fixture id, matching BD-010's AC. Removed 4 provenance notes. Ownership added. | major |
| BD-019.01 (fq-eig) | correctness / self-containment / deps / tests | Replaced the stale App. F.1 quote: rows now carry full 40-hex commits, and the rule is "an 8-, 9- or 10-hex prefix is not a durable identity". Folded the I7 section into outline step 2. BD-024.01 (a live edge) was missing from Depends on. Ownership added: `RiderDisposition` goes in `fquarry-core/src/data_contract/rider.rs` (DESIGN), with the rule for BD-019.02's module, and the xtask resolver is DESIGN. AC 2 anchors and the AC 15 prefix rule updated. | major |
| BD-019.02 (fq-qmc) | correctness / self-containment / deps / tests | Folded the I8 section into At a glance, the remedy list and the verb routes. At M0, 701/702/704 name `fquarry robot-docs refusal <code>`; `market fence-audit` and `market scope` are M1 routes of BD-035.02 (§21.6 DESIGN). The stale "open plan defect" is gone. Added the edge to BD-024.03 (robot-docs) and listed BD-024.01 under Depends on. Removed 5 provenance notes. Ownership added; AC 15 anchor remapped. | major |
| BD-019.03 (fq-qiq) | self-containment / deps | Removed 6 provenance notes (round-1 split, moved-from-parent, the polish R2-4 quote note and heading, I7/R1-B1 #4, "edge added"). BD-024.01 (a live edge) listed under Depends on; BD-018.01 reach noted. The R2 Ownership section completed with Consumes and Does not create. | minor |
| BD-019 (fq-6oz) | correctness / self-containment | Folded the I8 section: consumers (BD-021.07 and others) into Ownership; the 701 M0 remedy into the verb routes; the §47 semicolon edge "BD-024 for the envelope renderer of its §38.6 routes" into Depends on and At a glance. Removed 3 provenance notes. Ownership added. | minor |
| BD-021.07 (fq-tph) | correctness / self-containment | Folded the I8 section into outline item 1 and quoted §18.4 DESIGN (M1 owners; M0 batteries use verifier-local mirrors). Removed the stale "(M0)" quote, which contradicted the M1 owners, and the PLAN-DEFECT R2-5a-2 note, plus 3 more provenance notes. BD-005 drop cited to §47. Ownership added; anchors remapped (9 by hand, including bare App. E rows). | major |
| BD-021 (fq-yeo) | self-containment / deps | Folded 3 history sections (the R1-B2 and R2-3a child-dependency changes and I8) into one "Dependency structure of the children" section with the §47 quotes. Removed the round-1/I7 PLAN-DEFECT provenance in the roster mapping. Ownership added (`combined.rs` DESIGN; the `known_answers/mod.rs` rule); anchors remapped; AC 10 provenance removed. | minor |
| BD-022 (fq-a51) | correctness / self-containment / deps / tests | Folded the I8 section. The stale "hint text only" wording is replaced with §21.6 DESIGN: at M0, 701/702/704 name `fquarry robot-docs refusal <code>`. Added the edge to BD-024.03. The intake classifier is a verifier-local mirror (production type `fquarry-market::commercial`, M1). Removed 3 provenance notes. Ownership added; 8 backtick anchors remapped; AC 18 provenance removed. | major |
| BD-014 (fq-rez) | correctness / self-containment / deps / tests | The GATE-VERIFY-02 quote was cut off; it now carries I8's M0 scope sentences and *Why*. Folded the I8 section into the lint-scope paragraph and Depends on: the BD-021/BD-022/BD-023 edges were live but missing from the text. AC 1, 2 and 5(a) required a design for every §45.3 stage key, which contradicts §41.2 (later keys need only a producer slot and design milestone); fixed. Stale "until the lead resolves" PLAN-DEFECT and 3 provenance notes removed. Ownership added (DESIGN `tools/oc/plan_lint.py`); 6 backtick anchors remapped. | major |
| BD-026 (fq-tl7) | correctness / self-containment | Folded the I7 and I8 sections. `plan_evidence_bundle: Option<Digest>` (None until BD-057; no edge) went into the lift paragraph; the networkx `LiftRecord` owner (DESIGN: BD-045.01, its first consumer under §30.4) went into the lift table; §18.4's M1 owners are quoted in Scope, replacing "`fquarry-core::contract` (M0)". The F.1 quote is updated ("8-, 9- or 10-hex"), and the outline's parity step names the full FrankenSim commit. Removed 6 provenance notes. Ownership added (the bead creates the `fquarry-materials` crate); AC 15 provenance removed. | minor |
| BD-028 (fq-517) | correctness / self-containment / deps / tests | Folded the I8 section. The Scope bullet still created the §28 identity ids, but §14.4 DESIGN (quoted) gives them to BD-006; they are now imported from BD-006, and At a glance and AC 9 are corrected to match. The §17.5 quote skipped INV-TALLY-3/4 and G-TALLY-1 to 3 without an elision; `[...]` added. `MaterialStateDescriptor`/`StrippingPhaseTag` anchors remapped (3196–3202, 2855). The BD-006/BD-017 reach is stated. Removed 7 provenance notes. Ownership added. | major |

## Dependency edges added

- `fq-a51` (BD-022) → `fq-27d` (BD-024.03), and `fq-qmc` (BD-019.02) → `fq-27d`. Justification: §21.6 "DESIGN (remedy
  milestones)" (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:5782–5785`): "The M0 controls that emit 701, 702 and 704
  are BD-019.02's ingest wall checks and BD-022's GATE-WALL-01 fixtures. At M0 those refusals name `fquarry robot-docs
  refusal <code>`, an M0 roster route … *Why:* a remedy must reach a registered route at the milestone that emits its
  refusal (INV-SURF-11)." Both beads' AC run that route in their e2e, and BD-024.03 owns `robot-docs refusal`. `br dep
  cycles`: no cycles. The §47 rows do not list this edge (PLAN-DEFECT R3-T2-2).

## PLAN-DEFECT list

1. **R3-T2-1: `WaterQuanta` is used but never defined.**
   - Evidence: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:2877` (§15.4 `WaterMovementCredit { … pub exact_water:
     WaterQuanta, … }`). No other line defines or owns `WaterQuanta`. The exact water quantum elsewhere is
     `CustodyMass.water: u128` on a `MassQuantumSpecId` (§17.4, `fquarry-tally::custody`, BD-028).
   - Effect: BD-030.02 (`fquarry-plant::blast`, M1) has no type to build, and BD-021.04's M0 battery has to invent
     its mirror (now DESIGN: an integer water-quantum count on the same `MassQuantumSpecId`).
   - Proposed fix: in §15.4, replace `WaterQuanta` with `CustodyMass`, or define `pub struct WaterQuanta { pub
     quantum: MassQuantumSpecId, pub water: u128 }` and name its owner (BD-028 in `fquarry-core::contract`, next to
     the custody ids, since BD-030.02 reaches BD-028).
2. **R3-T2-2: the §47 rows of BD-022 and BD-019, and the WP-10 row, omit the robot-docs remedy edge.**
   - Evidence: §21.6 DESIGN (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:5782–5785`) makes `fquarry robot-docs
     refusal <code>` the M0 remedy of the 701/702/704 refusals that BD-019.02 and BD-022 emit. But §47 BD-022
     (`:14727`, "BD-006, BD-013, BD-019") and §46.2 WP-10 (`:14585`, "WP-02, WP-06; WP-08 …") do not reach WP-07
     (BD-024, whose child BD-024.03 owns robot-docs). §47 BD-019 (`:14724`) names BD-024 only "for the envelope
     renderer of its §38.6 routes".
   - Effect: without the edges added in this batch, BD-022 and BD-019.02 could close with a remedy route that does
     not exist yet, which INV-SURF-11 forbids.
   - Proposed fix: add "BD-024 for the robot-docs remedy route of 701/702/704 (§21.6)" after the semicolon in the §47
     BD-022 row, and extend the BD-019 row's semicolon clause to "BD-024 for the envelope renderer of its §38.6 routes
     and the robot-docs remedy route (§21.6)". Per the §47 intro, semicolon edges add no WP edge, so §46.2 can stay
     as is.

## Cross-batch notes

- **BD-024.03 (fq-27d, robot-docs):** it now has two new consumers, BD-022 and BD-019.02 (edges above). Its Ownership
  / consumed-by list should name them. Its AC should cover `fquarry robot-docs refusal 701`, `702` and `704`
  returning the registered rows at M0.
- **BD-035.02 (market fence-audit / scope):** §21.6 DESIGN makes it the single owner of the M1 routes `market
  fence-audit` and `market scope`. BD-019.02 and BD-022 now name them as M1 remedies only, so BD-035.02 should state
  that it owns them and register the 701/702/704 remedy text that applies from M1.
- **BD-001 / BD-001.02 (xtask):** BD-019.01 adds an `xtask check-rider` subcommand (DESIGN). If BD-001 keeps a closed
  list of xtask subcommands, it should allow this one. BD-026 likewise adds `xtask check-lifts` and `xtask
  check-lift-drift` (§37.4).
- **BD-018.01 (FMT-DATASRC-1 writer):** BD-019.02 decodes what BD-018.01 writes; both should cite the same FMT-DATASRC-1
  fixture bytes.
- **BD-045.01 (fq-1p3, deferred):** BD-021.13 and BD-026 now say that BD-045.01 owns the networkx simplex `LiftRecord`
  row in BD-026's `registries/lifts.toml` (DESIGN: §30.4 reuses the `16d42659c` lift first, and BD-045.02 reaches
  BD-045.01). Its scope should list that row. This is a note only; the bead stays deferred.
- **BD-068.01 / BD-025 (PLAN-DEFECT R3-T1-1, `MilestoneScope.required_exit_stages`):** BD-014 does not write that
  field. If the lead names BD-014 as the writer, BD-014 needs a scope line and an AC; nothing was added here ahead of
  that decision.
- **BD-029 (fq-sz0):** BD-028 now marks INV-TALLY-3, INV-TALLY-4 and G-TALLY-1 to G-TALLY-3 as BD-029's. Check that
  BD-029's scope claims all five.
- **BD-031 (fq-e4j):** BD-021.05 now says the M1 production rerun covers fixtures 1, 2 (without the Whiten bypass
  closure), 6 and 7, and that fixture 3 waits for GATE-PLANT-03 at M2. BD-031 should match.
- **BD-030.02 (fq-dob):** BD-021.04 names it as the M1 normal-path rerun of fixtures 1, 2 and 4. It needs a
  `WaterQuanta` resolution (R3-T2-1).
- **BD-027.01 / BD-027.02 / BD-027 (check only):** BD-021.07, BD-021.08 and BD-026 now quote §18.4 DESIGN for the M1
  owners of the §18 types. Check that none of those three beads still says the types are `fquarry-core::contract`
  "(M0)" or are built by BD-006.
- **BD-049.03 (check only):** BD-028 no longer defines `SiteId`; `ObligationScope.site: SiteId` comes from BD-006
  (§14.4 DESIGN), which batch T1 already folded into BD-006.

## Summary

BEADS R3 T2 DONE beads=23 changed=23 split_children=0 edges_added=2 edges_removed=0 plan_defects=2
history_sections_folded=19

History sections folded, by bead:
- one I8 section each: BD-021.05, BD-021.08, BD-021.13, BD-024.01, BD-019.02, BD-019, BD-021.07, BD-022, BD-014 and
  BD-028;
- one I7 section each: BD-021.14, BD-021.15 and BD-019.01;
- BD-026: two (I7 and I8);
- BD-021: three (R1-B2, R2-3a and I8);
- BD-019.03: one (the R2 ownership heading).
