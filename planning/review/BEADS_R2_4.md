# Bead polish R2, batch R2-4 (data, mirror, forecast, market, twin)

Agent R2-4, round 2, under `planning/review/BEADS-POLISH-MO.md` (including "Round 2 focus").

All edits were made with `br`, with `--lock-timeout 60000` and `RUST_LOG=error`. Each description and acceptance
rewrite started from a fresh `br show --json` fetch. Every replaced string had to match exactly once, or the write was
refused. The edit was made in a scratch file and written back with `--description-file`, `--acceptance-criteria` or
`--add-acceptance`, then re-fetched and compared byte for byte. No bead was closed, reopened or re-statused (all 20
stayed `open`). No bead was deleted and no file was removed. Plan line numbers refer to the current
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`, which includes I7.

**Checks after the edits:**
- Every URL in the 20 beads was compared with the plan: all appear verbatim (App. E, §38.8 or F.1). No URL was added
  except ones copied from the same App. E cell.
- The e2e names now all follow `tests/e2e/bd-<nnn>.sh` / `bd-<nnn>.<kk>.sh`. The only bad names were
  `bd-035-01.sh` and `bd-035-02.sh`, both renamed.
- Eight beads are over about 30k characters: BD-018.01, BD-019, BD-019.02, BD-019.03, BD-020, BD-034, BD-035 and
  BD-035.02 (BD-034, BD-019.03 and BD-035.02 crossed 30k with this round's additions). Each now opens with
  `## At a glance` (4–6 lines), inserted under the title. No existing text was moved or dropped.
- `193,414 t` no longer appears in any batch bead. It is now "`193,414` source tons" (I7, R1-B2 #25).
- `br dep cycles` reports no cycles, checked after every edge.

**Round-2 focus items checked and found not applicable to this batch:** none of these beads cite REF-239/104/532/608
or `h-rayon-roster.toml`. Their only REF-601/608 mention is BD-020's verbatim §32.9 block. None cites half-even
rounding, INT-NUM-001 or GATE-VERIFY-04's 15-battery rerun. The REF-492 and M0 verb roster items are applied below.
TWIN-01's 20-case roster is applied to BD-051.01. The Week-1 group-to-endpoint table is applied to BD-018.01.

## Per-bead changes

| bead | changes | one line | severity |
|---|---|---|---|
| BD-018 (fq-9v7) | correctness | Replaced the superseded §47 note "none to start; BD-008 for adoption" in the deps section with the current §47 and §46.3 text. CAS adoption is BD-019's. | minor |
| BD-018.01 (fq-hks) | correctness / self-containment / outline / tests | Added At a glance and the verbatim §38.8 group-to-endpoint table with the resolution rules (no pattern-built URLs, `.../` URLs, doj_ftc). Relabelled `sc.scdot_qpl2`/`ia.dot_t203`/`atri.costs` as "MVC-0, not Week-1" with the current MVC-0 cell. Named the OK DOM index and the `dot.ntad` STAA source. Stated type ownership (mirror types here; `data_contract` types BD-019.02's; bytes are the contract) and DESIGN `MirrorFailure` variants. Close text now says BD-068 verifies the clock log. +2 acceptance items. | major |
| BD-019 (fq-6oz) | correctness / self-containment | Added At a glance. Replaced the stale §38.9 GATE-FCST-01 sentence (2×) with the current 7/7 list plus the separate archive-recovery control. KA-AGG-33 (6) now reads "source tons". Quoted the current §47 deps. Added a "Verb routes" section that assigns each §38.6 route to one child (§34.7). | major |
| BD-019.01 (fq-eig) | correctness / deps / tests | Current §47 quote. F.1 table and paragraph refreshed (full 40-hex networkx and mining commits, BD-016 owner-run FA paragraph). Acceptance pins now full commits, with the FrankenSim and FA full commits from §35.1. Wires `policy rider-status` through BD-024.01. +2 acceptance items (prefix-only pin refused; REF-269 remedy reachable). | major |
| BD-019.02 (fq-qmc) | correctness / self-containment / deps / tests | Added At a glance and the current §47 quote. Owns `registries/sources.toml` (schema, strict decoder, registry-check, golden) and the `data_contract` types, and must decode BD-018.01's bytes unchanged. Wires `data license-check/notice/export` through BD-024.01. Recorded the REF-701 remedy-roster defect. +2 acceptance items. | major |
| BD-019.03 (fq-qiq) | correctness / self-containment / outline / deps / tests | Added At a glance. Completed the truncated §38.9 "Separate corpus" quote and replaced the stale MVC-0 cell. `193,414` source tons (3×, desc and acceptance). Owns `registries/dialects.toml` and FMT-CORPUS-1, and adds `DataSourceRecord` rows to `sources.toml`. Fetches the three non-Week-1 MVC-0 sources via `fquarry-mirror fetch`. Wires six `data`/`corpus` routes through BD-024.01. Outline step 9 added. +2 acceptance items. | major |
| BD-020 (fq-fys) | correctness / self-containment / outline / deps / tests | Added At a glance. Replaced the GATE-FCST-01 quote with the current §11.7 text, and N8 is now plan text outside the 7/7. Its receipt covers its own sub-roster (§45.3); BD-068 issues BD-048's. Wires the §11.6 routes except `forecast lanes` (BD-024.02). Owns the §11.7 alarm specs, `ClaimFamilySpec` and the exact-binomial cutoff helper (one owner for BD-039/BD-050/BD-037.01). +3 acceptance items (helper KATs 80/76 and 117/112, sub-roster, remedies). | major |
| BD-034 (fq-zol) | self-containment / deps / tests | Added At a glance. Now owns the §30.4 dated traversal types (no other bead builds them) and consumes BD-052's FMT-GEO-1 certificate types through a type-only edge. GATE-GEO-04's disposition does not gate HAUL-01. +1 acceptance item. | major |
| BD-035 (fq-j8c) | correctness / self-containment | Added At a glance. Resolved the open "BD-029 if reclaim lands there" note (BD-028 owns reclaim types). Sequencing notes now quote §20.8 (BD-041 composes the trace) and §21.8 (M1 economic claim `Pending`, BD-065 records it). | minor |
| BD-035.01 (fq-jqz) | tests / self-containment | Renamed the e2e script to `tests/e2e/bd-035.01.sh` (3×). Made it the one owner of `EvaluationDesign`/`EvaluationEvidence`/`EstimandAdmission` (the old "add them here if absent" rule is gone). +1 acceptance item. | minor |
| BD-035.02 (fq-nkn) | correctness / deps / tests | Renamed the e2e script to `tests/e2e/bd-035.02.sh` (3×). Takes the shared evaluation types from BD-035.01 (new edge), replacing "or are added here first". GATE-MKT-01 quote and sequencing note now quote the current §21.8 (0/59 on the M2 Commercial route; M1 claim `Pending`; BD-065). Added At a glance (crossed 30k). +2 acceptance items. | major |
| BD-048 (fq-51t) | correctness / self-containment / tests | Under the §45.3 shared-row rule BD-068 now issues its sub-roster receipt; the old text said "through BD-020". Replaced the stale §46.3 quote. Now owns `registries/forecast_lanes.toml` (schema, 5 rows, golden test, standalone check, since it precedes BD-007). +1 acceptance item. | major |
| BD-050 (fq-yvp) | self-containment / tests | Removed the two-owner rules ("whichever of this bead and BD-037.01 lands first"; helper "shared with BD-039"). It now consumes BD-020's types and helper. Routes are BD-020's and BD-024.02's, and it adds no verb rows. +1 acceptance item. | minor |
| BD-051 (fq-hrj) | none | Checked against §28.8/§31.8 and its children; no change needed. | minor |
| BD-051.01 (fq-9nk) | correctness / tests | Step 7 now names the frozen 20-case GATE-TWIN-01 roster (TWIN-B01…B12, A1…A3, P1…P5; §28.8 DESIGN). +1 acceptance item: missing, extra or reordered ids fail. | minor |
| BD-051.02 (fq-95q) | none | KA-AGG-31/32 values, GATE-TWIN-07 quote and e2e name checked; no change needed. | minor |
| BD-052 (fq-x81) | correctness / self-containment / tests | `geo` is off the §34.7 M0 roster, so the reader's show/explain/verify are now library operations and BD-053 owns the CLI routes. Made it the owner of the FMT-GEO-1 DTOs and §10.4 types; DESIGN puts the reader std-only in `fquarry-wire::exchange`. Acceptance asserts REF-492 at M0. Recorded the remedy defect. | major |
| BD-053 (fq-y6p) | self-containment / tests | Removed "unless an earlier bead registered them". It now owns the `geo show/explain/verify` routes and their M1 rows. +1 acceptance item (M1 envelopes and exits; REF-492 under M0 scope). | minor |
| BD-056 (fq-18e) | self-containment | Named the owners it adds rows to (BD-019.03's `dialects.toml` and its `data dialect list`/`quarantine` routes). | minor |
| BD-061 (fq-ark) | correctness / tests | Expired qualifying evidence is now plan text (§20.8, I7): REF-443/3, with 442/4 only when the revision is absent. Updated the fixture row, the quoted block and the acceptance negative (which had said "code per the recorded PLAN-DEFECT resolution"). | minor |

## Edges added (6) and removed (0)

| edge | br | justification (plan text) |
|---|---|---|
| BD-019.01 → BD-024.01 | fq-eig → fq-ee5 | §34.7 (:11263–11269): "the `data`, `corpus` and `policy rider-status` routes of §38.6 (BD-019) … BD-002 registers the roster, the named beads wire the routes". BD-019 reached neither BD-002 nor the FMT-ENV-1 renderer. BD-024.01 is the CLI envelope renderer and depends on BD-002. `policy rider-status` is the REF-269 remedy (INV-SURF-11, :11270). |
| BD-019.02 → BD-024.01 | fq-qmc → fq-ee5 | Same §34.7 text. It wires `data license-check/notice/export`, the remedies for REF-251/252/253/264 (§38.6 :12684–12711). |
| BD-019.03 → BD-024.01 | fq-qiq → fq-ee5 | Same §34.7 text. It wires `data catalog/verify/dialect list/quarantine` and `corpus build/audit`. `corpus audit` is the REF-270 remedy. |
| BD-020 → BD-024.02 | fq-fys → fq-oqo | §34.7: "`forecast lanes` (BD-024), the other `forecast` routes of §11.6 (BD-020)". BD-020's REF-223 remedy is `fquarry forecast lanes --show-power` (§11.6), which BD-024.02 wires, and BD-024.02 → BD-024.01 brings the renderer too. BD-024.02's other deps (BD-007, BD-009, BD-048) were already in BD-020's closure. |
| BD-034 → BD-052 | fq-zol → fq-x81 | §10.4: `CompiledGeoArtifact` is FMT-GEO-1 "with its leaf wire DTOs owned by `fquarry-wire::exchange`". BD-052 defines them at M0 (its outline step 1), and BD-034's certificate gate consumes `CertificateState`/`ScopedLaneCertificate`/`DirectedLane` (§20.4 "verify every required predicate … against §10.4 `FMT-GEO-1` `ScopedLaneCertificate` evidence"). This is a type edge only. §10.7 "WP-15's GATE-HAUL-01 exit remains separately required" still holds, because a capability bead closes on its recorded disposition, pass or fail. |
| BD-035.02 → BD-035.01 | fq-nkn → fq-jqz | §24.4: "Shared evaluation types consumed at M1 (`EvaluationDesign`, `EvaluationEvidence` and `EstimandAdmission`; §§20, 31–32) live in `fquarry-core::contract`". BD-035.01 builds them first (GATE-DISP-02), and BD-035.02's above-floor cohort needs "admitted estimand, evaluation design" (§21.8). One owner. |

## PLAN-DEFECTs

1. **`MinesProdQuarterly/Yearly` listed as resolved at freeze, but Yearly has an exact URL (minor).**
   - Evidence: §38.8 group table, :12816 (`` `MinesProdQuarterly/Yearly`, from `msha.index` ``), and App. E `msha.hours`, :15211, which gives `…/DataSets/MinesProdYearly.zip`.
   - Fix: change the cell to "`MinesProdQuarterly`, from `msha.index`".
   - BD-018.01 applies this reading.
2. **PA `2012–2024` workbooks have no named index page (minor).**
   - Evidence: §38.8 DESIGN, :12810: "A member with no exact App. E URL is resolved from its named index page". The `pa.dep_im` row, :12818, names no index page, and App. E gives only the 2025 files.
   - Fix: name the PA DEP index page that lists the annual reports, or state that these years are frozen `Unavailable` until a URL is read from a PA DEP page with its own receipt.
   - BD-018.01 applies the latter as DESIGN and forbids building URLs from the 2025 file names.
3. **`doj_ftc.cis` says 14 documents, but App. E gives seven document URLs plus an index (minor).**
   - Evidence: §38.8 :12801 "14 DOJ/FTC/NAAG documents"; App. E `doj_ftc.cases` :15254 "14 cases, 1999–2026", with seven document URLs plus the FTC `cases-proceedings` index ("DOJ index 403"); the group table :12825 says "none" to resolve.
   - Fix: list all 14 documents in App. E, or set the group-table cell to "the other case records, from the FTC `cases-proceedings` index".
   - BD-018.01 uses the latter as DESIGN, with `Unavailable` as the fallback.
4. **App. E URLs abbreviated with `.../` cannot be fetched (minor).**
   - Evidence: `txdot.bids` :15278 (`.../bid-tabulations-dashboard.html`); the same pattern appears in `mo.dnr_lris` :15301, `epa.frs` :15223 and others.
   - Fix: write the full URLs, or state in E.1 that an abbreviated URL is resolved at freeze from the full URL in the same cell.
   - BD-018.01 applies the latter as DESIGN.
5. **`MirrorFailure` is used but never defined (minor).**
   - Evidence: §38.4 :12552–12553 (`ArchivedSubstitute { original_failure: MirrorFailure, … }`, `Unavailable { reason: MirrorFailure }`). The type has no definition anywhere in the plan.
   - Fix: define it in §38.4, one variant per E.1 `Unavailable` cause and GATE-DATA-02 outcome.
   - BD-018.01 carries DESIGN variants: `NotFound`, `Blocked`, `TooLarge`, `SoftError`, `Timeout`, `OtherStatus(u16)` and `TermsUnverified`.
6. **The FQUARRY-REF-701 remedy is unreachable at M0, and the plan gives two different remedies (major).**
   - Evidence: §38.6 :12711 and §21.6 :5723 give `fquarry market fence-audit --lineage ID --show-provenance`; §24.6 :6883 gives `fquarry robot-docs refusal FQUARRY-REF-701`.
   - REF-701 is emitted at M0 by GATE-DATA-01 (F.4 :15531, BD-019.02) and by GATE-WALL-01 (BD-022, :5781).
   - The §34.7 M0 roster (:11263–11269) does not hold `market fence-audit`, so the remedy exits 2 with REF-492, which contradicts INV-SURF-11 (:11270).
   - Fix: make `fquarry robot-docs refusal FQUARRY-REF-701` the M0 remedy in §38.6 and §21.6, and keep `market fence-audit` from M1. Or add `market fence-audit` to the M0 roster with its owner.
7. **The GATE-GEO-04 M0 refusal remedies are unreachable at M0 (major).**
   - Evidence: the §10.6 table :1406–1408 gives `fquarry geo explain --artifact ID [--show-gaps]` and `fquarry geo verify --artifact ID` for REF-130/206/207, which the M0 artifact stage emits (§10.7, §38.9 :12932–12934).
   - `geo` is not on the §34.7 M0 roster (:11263–11269), so INV-SURF-11 (:11270) is not met.
   - Fix: add read-only `geo show/explain/verify` to the M0 roster (owner BD-052), or route the M0 codes to `fquarry robot-docs refusal <id>` until M1.
   - DESIGN applied: BD-052 builds only library operations, and BD-053 owns the M1 routes.
8. **No owner is named for the §11.7 alarm specs, `ClaimFamilySpec` or the exact-binomial cutoff helper (minor).**
   - Evidence: §11.4 :1503 lists the `forecast_registry` module's types without `ClaimFamilySpec` (:1529), `NullScope`/`NullFamilySpec`/`AlarmEventSpec`/`EProcessSpec` or the cutoff rule ("largest `a` with `P(Bin(2000,p_bad)≤a)≤α_j`", §32.9 and §11.7).
   - BD-037.01 and BD-050 each said "whichever lands first"; BD-039 and BD-050 each planned the helper.
   - Fix: add these to the §11.4 ownership sentence, with BD-020 as owner. The GATE-FCST-03 M0 monitor binds them first, and BD-039 and BD-050 already reach BD-020.
   - Applied as DESIGN in BD-020 and BD-050. BD-037.01 and BD-039 need cross-batch edits (below).

## Cross-batch notes

- **BD-037.01 (fq-gux), cross-batch fix needed.**
  - Its body says "`SpendEntry` is BD-020's; `ClaimFamilySpec` is added by whichever of this bead and BD-050 lands first (DESIGN)", but BD-037.01 does not reach BD-020 (checked; no cycle either way).
  - Proposed: delete the "whichever lands first" clause and say BD-020 owns `ClaimFamilySpec` beside `SpendEntry`.
  - Proposed: add `br dep add fq-gux fq-fys`. BD-020 does not reach BD-037.01, so the edge makes no cycle.
- **BD-039 (fq-9wx).**
  - Its line "Put the exact-binomial cutoff helper next to these types so BD-050's GATE-FCST-02 monitor reuses it" should say the helper, `ClaimFamilySpec` and the §11.7 specs are BD-020's and are consumed here. BD-039 already reaches BD-020.
  - Its acceptance KATs (80 at α = 1/40, 76 at α = 1/120) stay as call-site checks.
- **BD-024.02 (fq-oqo).** The body still says "DESIGN: this bead creates its schema and the five lanes defined in §11", but its I7 note, §46.3 and App. H.1 make BD-048 the writer, and BD-048 now owns the file. Delete the stale sentence; BD-024.02 only reads the file.
- **BD-065 (fq-byo).** §21.8 (:5799–5800): "the M1 candidate's economic claim stays `Pending` until BD-038's `PX-AGG-21` receipt exists, and BD-065 records that state at the M1 cut (DESIGN)". BD-065's text mentions neither PX-AGG-21 nor BD-035.02. Add an acceptance item for recording that state.
- **BD-022 (fq-a51).** Its M0 GATE-WALL-01 fixtures emit REF-701, whose §21.6 remedy is `fquarry market fence-audit`, which is not on the M0 roster (PLAN-DEFECT 6). Its owner should track the lead's decision.
- **BD-002 (fq-hxk).** No change is asked of BD-002. For the roster record:
  - `geo` and `market` routes stay off M0 (PLAN-DEFECTs 6 and 7).
  - The route owners for §38.6 are now one child each (BD-019 "Verb routes"). BD-024.02 owns `forecast lanes`, and BD-020 owns the other §11.6 `forecast` routes.
- **Round-1 cross-batch notes named in the marching orders:** BD-006/BD-040 DecisionCard timing and the BD-068.01 milestone parameter. Neither bead is in R2-4, and this batch adds nothing to either. BD-068's role here is only as the issuer of the BD-048 sub-roster receipt and the verifier of the BD-018.01 clock log, which §§45.3 and 46.3 already state.

BEADS R2 R2-4 DONE beads=20 changed=18 split_children=0 edges_added=6 edges_removed=0 plan_defects=8
