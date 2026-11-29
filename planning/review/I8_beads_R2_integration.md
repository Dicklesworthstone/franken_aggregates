# I8 — integration of the beads R2 PLAN-DEFECTs and cross-batch notes

Inputs: `planning/review/BEADS_R2_{1,2,3a,3b,4,5a,5b,6}.md`. The PLAN-DEFECT lists hold 32 entries (R2-1 5, R2-2 4,
R2-3a 2, R2-3b 3, R2-4 8, R2-5a 4, R2-5b 4, R2-6 2). Two pairs are duplicates (R2-2-3 with the `fa_intent` half of
R2-3b-3; R2-4-8 with R2-5b-3), so the defects form the 30 rows below. The cross-batch sections hold 60 bullets. Three
are not notes (R2-4 and R2-5a "outside this batch" bullets, R2-5b "checked and no longer needed"), which leaves 57
notes, N1–N57 in log order. Each entry was checked against the plan parts and against the live beads
(`br show <id> --json`). Conventions follow `I7_beads_R1_plan_defects.md`.

- **Plan edits.** These are in `planning/plan_parts` only: P01_lead, P2, P3A, P3B, P3C, P4, P5, P6A, P6B, P7_lead,
  P8_lead and PH_lead. PI_lead was not changed, because no new refusal code was needed: every fix reuses an existing
  code (238, 492, 608, 701/702/704, 130/206/207) or the M0 roster route `fquarry robot-docs refusal <code>`. Plan text
  cites no review log or PLAN-DEFECT id. Each new decision has one *Why:* (P3C and P5 use their standalone **Why.**
  paragraph style).
- **Bead edits.** All bead changes went through br, with `RUST_LOG=error` and `--lock-timeout 60000`:
  - each text was fetched into the scratch directory and edited there;
  - it was written back with `br update <id> --description-file <file>` or
    `--acceptance-criteria "$(cat <file>)"`;
  - each bead got a `## Plan updates from the R2 integration (I8, 2026-11-29)` section, and new AC items were
    appended;
  - 21 stale lines in 13 beads were corrected in place. Each one named an owner or an open PLAN-DEFECT that the plan
    fix has now settled, and the corrected line keeps the original meaning and history ("resolved in I8", "was
    open");
  - no text became shorter and no status was changed.

  Every write was re-read. Its stored text equals the edited file and its status is unchanged. A final pass over all
  66 beads re-checked text, length and status (0 mismatches).
- **Edges added (3).** Each was checked for a cycle first (reachability on a fresh snapshot), and `br dep cycles` was
  run after each one ("No dependency cycles detected" each time):
  - `br dep add fq-hon fq-ee5` (BD-049.01 → BD-024.01): the M1 cell routes render through BD-024.01, which also
    reaches BD-002's parser;
  - `br dep add fq-5u9 fq-ee5` (BD-042.02 → BD-024.01): renderer for the four §39.6 `acct` routes;
  - `br dep add fq-95q fq-9nk` (BD-051.02 → BD-051.01): `twin replay` now has one owner, BD-051.01.
- **Not changed or run.** `plan_to_beads.py` was not changed (see "Generator table"), and `apply_beads.py` was not
  run.

## Decisions

Counted per PLAN-DEFECT id (32): 29 agree, 3 partial, 0 reject.

| id(s) and source log | decision | plan fix (part:§) | beads updated |
|---|---|---|---|
| R2-1-1 (BEADS_R2_1: no M0 owner for read-cut metadata) | agree: the M0 ledger routes return the metadata, and only an M0 bead can build it without an M0 → M1 wait | P2:§13.4 new "DESIGN (read-cut owner)": BD-009 builds `ObservationFreshness`, `ReadCutEvidence` and the G-READ-CUT-1 guard; M0 routes return them and their 238 control; `objective` stays `None` until BD-063; BD-059.01 measures the M1 controls; *Why*. P8:§47 BD-009 row: done-when names them | BD-009, BD-024.02, BD-059.01, BD-043.01, BD-063, BD-045.05 |
| R2-1-2 (BEADS_R2_1: two homes for `WorldRef`) | agree: one definition in `ids`, re-exported by `contract`; the envelope carries the wire projection | P5:§33.4 DESIGN with *Why* | BD-003, BD-006, BD-049.01, BD-045.03 (BD-004 already defines it) |
| R2-1-3 (BEADS_R2_1: §34.8 absence sentence reads as every milestone) | agree | P5:§34.8: absence check at M0 (BD-024); from M1 `action simulate` is tested live and absence is checked on a verb above the active milestone | BD-024, BD-002 |
| R2-1-4 (BEADS_R2_1: M0 envelope fixture names sources for three of nine classes) | agree: the roster must be fixed before the run | P2:§12.6 GATE-SURF-02 M0 bullet: DESIGN example sources from a pre-registered route and input, BD-010 fault-injected intake qualifies; *Why* | BD-010, BD-024.01, BD-024 |
| R2-1-5 (BEADS_R2_1: registry loader has an owner but no contract) | agree | PH:H.1 new "DESIGN (registry loader)": strict load, refuses unknown field, duplicate key, unsupported version; typed rows; digest in `RegistryCutRef`; pre-BD-007 generators parse their own; *Why* (§34.4) | BD-007 |
| R2-2-1 (BEADS_R2_2: `EconomicEvent` has no owner) | partial: owners fixed as proposed; the plan does not invent `CloseDisposition` variants; BD-042.01 registers them in its stage roster | P3C:§25.4 new "DESIGN (type owners)" + **Why.** (BD-049.01 `EconomicEvent`; BD-042.01 `CloseCell`, `CloseDisposition`, `SeveranceTrigger`; BD-021.01 mirrors; BD-046.03; BD-062). P8:§46.2 WP-18 + WP-28; §47 BD-042 row + BD-049 | BD-049.01, BD-042.01, BD-042, BD-021.01, BD-016 |
| R2-2-2 (BEADS_R2_2: no M1 verb roster and no M1 route owners) | partial: roster added, but each wiring bead binds its own rows, and the cell routes go to BD-049.01 (whose home section is §33.8), not BD-035/BD-043 as R2-2 suggested | P5:§34.7 new "DESIGN (M1 verb roster, ADR-SCOPE-02)" naming eight owners, the home-section rule, BD-002's `action simulate` row and BD-064's check, *Why*; PH:H.1 scope row; P8:§46.2 WP-18, WP-28 (+WP-07); §47 BD-042, BD-049 rows (+BD-024) | BD-002, BD-049.01, BD-049.03, BD-042.02, BD-035.02, BD-053, BD-051.01, BD-051.02, BD-063, BD-064, BD-043, BD-043.01, BD-035; edges BD-049.01 → BD-024.01, BD-042.02 → BD-024.01 |
| R2-2-3, R2-3b-3 (BEADS_R2_2 and BEADS_R2_3b: no M0 owner for `fa_intent` or the `DecisionCard` schema) | agree: the v1 wire DTOs go to BD-003, the `fquarry-wire` bead, which BD-054 already reaches (the earliest acyclic owner, rather than the BD-016 example); the schema and `EvidenceValueCriterion` go to BD-006 | P6A:§39.4 DESIGN (BD-003 DTOs; BD-042.02 `fa_bridge` types) with *Why*; §36.4 module-owner DESIGN; P3C:§27.4 DESIGN (BD-006 schema and criterion; BD-040; BD-036) + **Why.** | BD-003, BD-006, BD-054, BD-042.02, BD-040, BD-055, BD-045.05, BD-016 |
| R2-2-4 (BEADS_R2_2: workload registered only after BD-059) | agree | P2:§13.7 GATE-LEDGER-03 M1 DESIGN: BD-059 records a synthetic workload in its roster; BD-063 binds the two objectives to it; *Why* | BD-059, BD-063 |
| R2-3a-1 (BEADS_R2_3a: WP-10 and §47 omit BD-019 for DOT real bytes) | agree | P8:§46.2 WP-10 WP-08 clause; §47 child sentence (GATE-QUAL-01 battery on BD-019's CAS adoption, §18.8) | BD-019, BD-021 |
| R2-3a-2 (BEADS_R2_3a: §47 BD-021 omits BD-007) | agree | P8:§47 BD-021 row + BD-007 | BD-021, BD-007 |
| R2-3b-1 (BEADS_R2_3b: GATE-VERIFY-02 M0 lint scope) | agree: later designs are fixed only at the splits (§46.3) | P7:§41.2 M0 scope sentence with *Why*; P8:§45.3 M0 row; §47 BD-014 done-when | BD-014 (stage row updated in place) |
| R2-3b-2 (BEADS_R2_3b: BD-014 deps omit roster producers) | agree | P8:§47 BD-014 row: "BD-013; BD-021, BD-022 and BD-023 (their registered rosters …)" after the semicolon; §47 intro sentence on why these sit after ";" | BD-014, BD-021 |
| R2-4-1 (BEADS_R2_4: `MinesProdQuarterly/Yearly`) | agree | P6B:§38.8 group table `msha.core` | BD-018.01 |
| R2-4-2 (BEADS_R2_4: PA 2012–2024 workbooks) | agree, the `Unavailable` option | P6B:§38.8 `pa.dep_im` cell; group-to-endpoint DESIGN: no named index page stays `Unavailable`, no URL built from another file's name | BD-018.01 |
| R2-4-3 (BEADS_R2_4: `doj_ftc.cis` count) | agree, the index option | P6B:§38.8 priority cell (14 cases, seven URLs in App. E) and group cell (FTC `cases-proceedings` index) | BD-018.01 |
| R2-4-4 (BEADS_R2_4: abbreviated App. E URLs) | agree | P6B:App E.1 new "Abbreviated URLs (DESIGN)" with *Why* | BD-018.01 |
| R2-4-5 (BEADS_R2_4: `MirrorFailure` undefined) | agree | P6B:§38.4 `pub enum MirrorFailure { NotFound, Blocked, TooLarge, SoftError, Timeout, OtherStatus(u16), TermsUnverified }` | BD-018.01 |
| R2-4-6 (BEADS_R2_4: REF-701 remedy unreachable at M0, two remedies) | agree, extended to 702 and 704: the same M0 controls emit them | P3B:§21.6 new "DESIGN (remedy milestones)" with *Why*; P6B:§38.6 701 entry (M1 form plus M0 `robot-docs refusal`) | BD-019.02, BD-022, BD-019, BD-035.02, BD-002 |
| R2-4-7 (BEADS_R2_4: GATE-GEO-04 M0 remedies unreachable) | agree | P2:§10.6 remedy cells for 130/206/207 ("From M1 `fquarry geo …`; at M0 `fquarry robot-docs refusal …`"); new "DESIGN (remedy milestones)" (BD-053 wires and binds at M1) with *Why* | BD-052, BD-053, BD-002 |
| R2-4-8, R2-5b-3 (BEADS_R2_4 and BEADS_R2_5b: no owner for §11.7 specs, `ClaimFamilySpec`, cutoff helper, `SelectionCalibrationSupport`) | agree: BD-020 is upstream of every consumer | P2:§11.4 DESIGN: `forecast_registry` also owns the types and the exact-binomial helper (largest `a` with `P(Bin(n, p_bad) ≤ a) ≤ α_j`, `α_j = .05/[j(j+1)]`); BD-020 builds them; BD-050, BD-039, BD-037.01 consume; *Why* | BD-020, BD-039, BD-050, BD-037.01 |
| R2-5a-1 (BEADS_R2_5a: F.1 FrankenSim prefix pin) | agree, extended to the FA row, which had the same prefix-only form | P6B:App F.1 rows (`1db0c116997d5a8fcbd06483c1ecb48b9de44578`, `455fd0fd5f3a4b512f54685e96249924362e4385`) and rule sentence (four full-commit rows, FACT `git cat-file -t`, 2026-11-28); P6A:§35.4 rows | BD-026, BD-016, BD-042.02 |
| R2-5a-2 (BEADS_R2_5a: "M0" contract types with no M0 owner) | agree, both options: "(M0)" dropped and the M1 owners named | P3A:§18.4 DESIGN (BD-026, BD-027.01, BD-027.02, BD-027; M0 batteries keep verifier-local mirrors) with *Why*; P6A:§37.4, §36.4 | BD-021.07, BD-021.08, BD-026, BD-027, BD-027.01, BD-027.02 |
| R2-5a-3 (BEADS_R2_5a: no owner for cross-domain bare ids) | partial: the §28 identity ids go to BD-006 (M0), not BD-028, because BD-049.03's `ObligationScope.site` cannot reach BD-028 without a new WP-28 → WP-13 edge; custody ids and opaque refs stay with BD-028; `DepositDomainId` with BD-027.01 | P3A:§14.4 identifier-placement DESIGN (three owner bullets, "Later beads use these ids and never redefine them") with *Why* | BD-006, BD-028, BD-027.02, BD-030.01, BD-030.02, BD-030.03, BD-049.03, BD-049.01 |
| R2-5a-4 (BEADS_R2_5a: GATE-PLANT-01 M1 roster includes Whiten fixtures) | agree: no Whiten circuit before M2 | P3A:§16.8 Stages (fixtures 1, 2, 6, 7 rerun at M1, fixture 2 without the bypass closure; fixture 3 and the closure recheck under GATE-PLANT-03 at M2) with *Why*; fixture 3 note; P8:§45.3 M2 GATE-PLANT-03 row | BD-031, BD-021.05, BD-045.04 (stage row updated in place) |
| R2-5b-1 (BEADS_R2_5b: wedge "receipt" link has no type) | agree | P01:§6.2 DESIGN: the §33.4 `DecisionReceipt` of the fulfilment occurrence, with *Why* | BD-041 |
| R2-5b-2 (BEADS_R2_5b: `AmbiguitySemantics`, `ReoptMode` unowned) | agree | P6A:§36.4 module-owner DESIGN; P3C:§27.4 DESIGN (BD-036) | BD-036, BD-045.05, BD-037.02, BD-051.02 |
| R2-5b-4 (BEADS_R2_5b: disabled-class refusal stated for M0 only) | agree | P5:§32.9: from M1 the qualifying bead freezes applicability in BD-013's trust root (BD-038 for the confirmation route), and 608 applies again; *Why* | BD-038 |
| R2-6-1 (BEADS_R2_6: `AllocationReceipt` home vs first consumer) | agree, option (a) | P4:§30.4: `BalanceReceipt::objective_scope` binds an `AllocationObjectiveRef`; WP-21 owns and issues the receipt; *Why*. P3B:§22.4 owner sentence | BD-045.01, BD-045.02 |
| R2-6-2 (BEADS_R2_6: WP-25 omits WP-21) | agree | P8:§46.2 WP-25 (+WP-21 for `fquarry-plant::wash` and the M2 site-water witness) | BD-046.02, BD-045.02 |

### Dependency alignment (§46.2, §47, §45.3)

These keep §45.3, §46.2 and §47 consistent with each other and with the round-2 br edges. Deps before ";" induce WP
edges; deps after it do not.

- §47 rows gained deps for br edges that round 2 had already added: BD-029 and BD-034 (+BD-052), BD-033 (+BD-027),
  BD-037 (+BD-020), BD-043 (+BD-059), and BD-009 (+BD-007).
- BD-019 and BD-020 name BD-024 after the semicolon (the renderer for the §38.6 routes; the `forecast lanes` remedy
  route), because WP-08 → WP-07 and WP-09 → WP-07 would close a WP cycle. BD-014's roster producers sit after the
  semicolon for the same reason (WP-10 and WP-11 depend on WP-06). The §47 intro now explains this, and each of
  these is still a workspace dependency.
- §45.3 shared-row DESIGN: "GATE-HAUL-02 at M1 splits into BD-061's runtime-route certificate issue and BD-035's
  deployed consumption" (from R2-3b note N27).
- Comparing §47 with br (children collapsed to parents) shows only collector fan-in and two older items. BD-018's
  cell names BD-019 as an adopter, not a dep. BD-033 → BD-032 is reached transitively through BD-031.

## Cross-batch notes

Applied 32, skipped 25.

| note and source | applied / skipped and why | bead |
|---|---|---|
| N1 BEADS_R2_1: BD-009 should own the read-cut types | applied, with the plan fix R2-1-1 | BD-009 |
| N2 BEADS_R2_1: BD-008 no change needed | skipped: nothing asked | — |
| N3 BEADS_R2_1: BD-059.01 drops the types if they move to BD-009 | applied: scope line corrected, I8 note, no-second-definition AC | BD-059.01 |
| N4 BEADS_R2_1: `WorldRef` is BD-004's, re-exported | applied | BD-049.01, BD-045.03 |
| N5 BEADS_R2_1: DecisionCard owner for BD-040/054/055/045.05 | applied (BD-006 named; BD-054's `Pending` dropped) | BD-040, BD-054, BD-055, BD-045.05 |
| N6 BEADS_R2_1: BD-021.07/.08 no longer named first consumers | skipped: already applied (verifier-side copies stated) | — |
| N7 BEADS_R2_1: BD-010 exposes the exit-class error paths | applied: I8 note listing the five classes; AC item | BD-010 |
| N8 BEADS_R2_1: BD-001.01 scope.toml rows written by BD-002 | skipped: already applied | — |
| N9 BEADS_R2_1: BD-045/046 children reuse `tests/conformance/js/` | applied as notes | BD-045.01, BD-045.03, BD-045.05, BD-046.02 |
| N10 BEADS_R2_2: BD-007 binds BD-008's six constants | applied in the only acyclic form: BD-007 registers and asserts them, BD-009 switches the binding | BD-007 |
| N11 BEADS_R2_2: BD-003 "Not in this bead" names owners | applied: BD-003 now owns v1 `fa_intent`; `exchange` stays BD-008's | BD-003 |
| N12 BEADS_R2_2: BD-054 INT-SLICE-002 intent owner | applied: BD-003; `Pending` dropped | BD-054 |
| N13 BEADS_R2_2: BD-006 `WorldRef` and `PreparedEffect` wording | applied in part: `WorldRef` is a re-export; the `PreparedEffect` wording was already fixed | BD-006 |
| N14 BEADS_R2_2: BD-016 stand-ins wait on BD-042 types | applied: owners BD-042.01, BD-042.02 and BD-003 named | BD-016 |
| N15 BEADS_R2_2: BD-063 binds to BD-059's workload | skipped: already applied (the plan fix R2-2-4 note was added anyway) | — |
| N16 BEADS_R2_2: BD-002 M1 `acct` binding has no owner | applied: wiring beads write their own M1 bindings (§34.7) | BD-002 |
| N17 BEADS_R2_2: BD-035 as natural owner of the cell routes | skipped: contradicts the plan, where §34.7 gives the §33.8 routes to BD-049.01; BD-035 got a note saying so | — |
| N18 BEADS_R2_3a: BD-007 gained 13 dependents | applied: consumer list | BD-007 |
| N19 BEADS_R2_3a: BD-019 consumer list adds GATE-QUAL-01 fixtures | applied | BD-019 |
| N20 BEADS_R2_3a: BD-051.02 → BD-021.14 edge added by another agent | skipped: informational | — |
| N21 BEADS_R2_3a: `SeveranceTrigger` has no production owner | applied: BD-042.01 owns it (§25.4); its "not built here" line corrected | BD-042.01 |
| N22 BEADS_R2_3a: BD-042.01 reproduces BD-021.01 fixtures | applied | BD-042.01, BD-021.01 |
| N23 BEADS_R2_3a: BD-006 "first M0 consumer BD-021.07" | skipped: already applied (the phrase is gone) | — |
| N24 BEADS_R2_3a: confirm `EstimateRevisionRecord` is BD-046.03's | skipped: already applied, and §25.4 now says so | — |
| N25 BEADS_R2_3b: BD-002 writes the M0 roster | skipped: already applied | — |
| N26 BEADS_R2_3b: BD-048 and BD-020 GATE-FCST-01 | skipped: already applied | — |
| N27 BEADS_R2_3b: BD-010/011 and BD-061/035 describe their sub-rosters | applied: §45.3 shared-row text for GATE-HAUL-02; notes and an AC on BD-035; BD-010's INT-AS-001 sub-roster; BD-011 already did | BD-061, BD-035, BD-010 |
| N28 BEADS_R2_3b: no edge from BD-021 or its children to BD-014 | applied as a note | BD-021 |
| N29 BEADS_R2_3b: BD-003, BD-042.02, BD-006, BD-040 on PLAN-DEFECT 3 | applied, with the plan fix R2-3b-3 | BD-003, BD-042.02, BD-006, BD-040 |
| N30 BEADS_R2_3b: BD-018.01 and BD-048 clock beads | skipped: already applied | — |
| N31 BEADS_R2_4: BD-037.01 cross-batch fix | skipped: already applied (the plan fix note was added anyway) | — |
| N32 BEADS_R2_4: BD-039 helper consumed from BD-020 | applied: "sits next to these types" clarified | BD-039 |
| N33 BEADS_R2_4: BD-024.02 "five lanes" sentence | skipped: already removed | — |
| N34 BEADS_R2_4: BD-065 records PX-AGG-21 `Pending` | applied: note and AC | BD-065 |
| N35 BEADS_R2_4: BD-022 tracks the REF-701 decision | applied, with the plan fix R2-4-6 | BD-022 |
| N36 BEADS_R2_4: BD-002 roster record | skipped: nothing asked | — |
| N37 BEADS_R2_5a: BD-021.08 attributes §18 types to BD-006 | skipped: already applied (BD-026 named) | — |
| N38 BEADS_R2_5a: BD-006 "first M0 consumer" | skipped: duplicate of N23, already applied | — |
| N39 BEADS_R2_5a: BD-036 names BD-026 for the Philox `LiftRecord` | skipped: already applied | — |
| N40 BEADS_R2_5a: BD-052 "Owned here" adds the bare geo ids | applied | BD-052 |
| N41 BEADS_R2_5a: BD-049.01 cites BD-028 for bare `HoldEpoch` | applied | BD-049.01 |
| N42 BEADS_R2_5a: owner of the networkx simplex `LiftRecord` | applied: BD-045.01, the first production use (§30.4 reuses the `16d42659c` lift) | BD-045.01, BD-026, BD-045.02, BD-021.13 |
| N43 BEADS_R2_5a: `PhysicalCalendarReceipt` cited as BD-031's | skipped: BD-045.02 already cites it, and BD-035 does not consume it, so it needs no edge | — |
| N44 BEADS_R2_5a: BD-031 → BD-027 (lead decision) | applied: no edge, because the LP reads `elig(j)` from BD-027.02 and BD-027's KA-AGG-19 performs the conversion; note added | BD-031 |
| N45 BEADS_R2_5b: BD-006 carries the schema and criterion | skipped: duplicate of N5/N29 | — |
| N46 BEADS_R2_5b: BD-054 drops `Pending` | skipped: duplicate of N12 | — |
| N47 BEADS_R2_5b: BD-020 adds `SelectionCalibrationSupport` | applied: note and AC | BD-020 |
| N48 BEADS_R2_5b: BD-045.05 does not create `ReoptMode` | applied: Creates/Uses lines corrected in place | BD-045.05 |
| N49 BEADS_R2_5b: BD-051.02 cites BD-036 | applied | BD-051.02 |
| N50 BEADS_R2_5b: BD-046.03 accounting types | skipped: already applied | — |
| N51 BEADS_R2_5b: BD-068.01 milestone parameter | skipped: nothing asked | — |
| N52 BEADS_R2_6: one owner for `twin replay` | applied: BD-051.01; edge BD-051.02 → BD-051.01 | BD-051.01, BD-051.02 |
| N53 BEADS_R2_6: `acct verify/close` listed by BD-042.02 and BD-062 | skipped: already applied (BD-062 does not register them again) | — |
| N54 BEADS_R2_6: BD-035.02 e2e name | skipped: already applied (`bd-035.02.sh`) | — |
| N55 BEADS_R2_6: one owner for `market fence-audit` | applied: BD-035.02 (§34.7); M0 remedies via `robot-docs refusal` | BD-035.02, BD-022, BD-019.02, BD-019, BD-045.02 |
| N56 BEADS_R2_6: BD-037.02 `ReceivableClaim` at M1 | applied: the clause is inactive at M1, since no owner exists before BD-045.06 at M2 and step 5 is conditional; note and AC | BD-037.02 |
| N57 BEADS_R2_6: `EstimateRevisionRecord` owner | skipped: already applied | — |

## Tool results

All were run from `planning/` with `python3 -I`, after the last plan edit:

- `tools/gen_registers.py plan_parts`: parts=19, ids=965, **problems=0**, exit 0.
- `tools/plan_to_beads.py plan_parts <scratch>/gen`: **exit 0**; beads=108, stage_rows=165, wps=38, edges=470,
  sinks_besides_BD-047=[]. Notes: induced WP edges not declared in §46.2: WP-22→WP-31 (BD-045.03→BD-056) and
  WP-24→WP-19 (BD-045.05→BD-063). Both were present before I8 and are unchanged.
- `tools/audit_fallbacks.py plan_parts`: exit_stages=93, **findings=0**.
- `tools/audit_surface.py --parts plan_parts`: commands=462, refusal_entries=764, exit_mentions=657, **findings=0**,
  structural=0, major=0.
- `tools/check_adr_rationale.py plan_parts`: ADRs=164, **flagged=0**.
- `tools/reflow.py <part> --check` on the 13 parts touched or checked: the flagged-block counts equal the pre-I8
  baseline (P01_lead 2, P3A 9, P3C 2, P4 5, P6A 1, P6B 3; P2, P3B, P5, P7_lead, P8_lead, PH_lead and PI_lead 0). A
  line-level check of every added or changed prose line found none over 118 columns and none with an odd backtick
  count. The flagged blocks are older and untouched.
- `tools/assemble_plan.py`: sections=48, appendices=10, missing=[], lines=16390, written to
  `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`.
- `br dep cycles`: "No dependency cycles detected" after each of the three edges, and again at the end.

### Generator table (logged, not changed)

`plan_to_beads.py` `WPDEPS["WP-25"]` is `["WP-09", "WP-14", "WP-20", "WP-22"]`. It lacks the WP-21 that §46.2 now
names (R2-6-2). The generator still exits 0: the table only adds M2–M4 parent edges, and the workspace edge
BD-046.02 → BD-045.02 already exists in br. The rule was "make only the smallest fix if it fails", so the table was
left alone. Add `"WP-21"` the next time the tool is edited. No other hard-coded table needed a change. WP-10, WP-18
and WP-28 are M0–M1 and are parsed from §46.2.

## Beads updated (66)

BD-002, BD-003, BD-006, BD-007, BD-009, BD-010, BD-014, BD-016, BD-018.01, BD-019, BD-019.02, BD-020, BD-021,
BD-021.01, BD-021.05, BD-021.07, BD-021.08, BD-021.13, BD-022, BD-024, BD-024.01, BD-024.02, BD-026, BD-027,
BD-027.01, BD-027.02, BD-028, BD-030.01, BD-030.02, BD-030.03, BD-031, BD-035, BD-035.02, BD-036, BD-037.01,
BD-037.02, BD-038, BD-039, BD-040, BD-041, BD-042, BD-042.01, BD-042.02, BD-043, BD-043.01, BD-045.01, BD-045.02,
BD-045.03, BD-045.04, BD-045.05, BD-046.02, BD-049.01, BD-049.03, BD-050, BD-051.01, BD-051.02, BD-052, BD-053,
BD-054, BD-055, BD-059, BD-059.01, BD-061, BD-063, BD-064, BD-065.

In-place corrections, all stale owner or open-defect wording (21 lines):

- BD-006: the §47 sentence;
- BD-014: the §45.3 M0 GATE-VERIFY-02 row;
- BD-031: the "Open" line and the GATE-PLANT-01 M1 AC;
- BD-042.01: the `SeveranceTrigger` line;
- BD-042.02: the `fa_intent` owner;
- BD-043.01: the read-cut owner (2 lines);
- BD-045.04: the §45.3 GATE-PLANT-03 row;
- BD-045.05: the Creates and Uses lines;
- BD-049.01: the cell-route gap;
- BD-054: the two "open" headings;
- BD-059.01: the scope line;
- BD-063: the read-cut owner, the `scope.toml` gap and the `site cockpit` AC.

## AGENTS.md changes recommended (not made)

- **Workspace Crates** (the `registries/scope.toml` sentence): add "Each bead that wires a route writes its
  `registries/verbs.toml` row and its milestone binding in `registries/scope.toml` (§34.7); BD-002 owns only the
  schema and the generated parser." This matters because the round-2 batches stalled on exactly this question.
- **Output Style → Refusals**: add "A `next_actions` remedy must name a route registered at the milestone that emits
  the refusal (INV-SURF-11). Before that route exists, name `fquarry robot-docs refusal <code>` (§10.6, §21.6)."
- **Testing Policy**: add "Independent M0 batteries keep verifier-local mirrors of production types and
  never import the producer's types (§18.4, §25.4)."
- No pin change is needed. AGENTS.md already carries the full FrankenSim and FA commits, which App. F.1 now matches.

INTEGRATE BEADS-R2 DONE accepted=29 partial=3 rejected=0 notes_applied=32 notes_skipped=25 beads_updated=66
