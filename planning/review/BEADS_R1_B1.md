# Bead polish R1, batch B1: M0 verifier, pin harness and public data

Agent R1-B1. Batch: BD-013, BD-014, BD-015, BD-016, BD-018, BD-019, BD-020, BD-048, BD-052, BD-056, BD-057, plus the
children split from them. Every change was made with `br`, with `RUST_LOG=error` and `--lock-timeout 60000` on every
write. Each body was edited from the text fetched by `br show --json`, and plan quotes were cut from the plan file by
line range rather than retyped. Every write was read back and compared byte for byte with its scratch file. The
working files (originals, applied bodies, child texts and builder scripts) are in the R1-B1 scratch directory
(`polish/r1_B1/`). `br dep cycles` reported no cycles after every edge change. No status changed, and nothing was
closed, reopened or deleted.

Every bead now has an `## Implementation outline` with § references. Each quotes the plan's Rust definitions verbatim
where the plan gives them and labels anything the plan does not state as DESIGN. All " …" truncations from the
generator are replaced with the full plan text. The remaining `…` characters are the plan's own abbreviations of
hashes or paths, and each bead that contains one says so. Each acceptance list names its unit tests, its property
tests with their generator domains, its exact known answers and negatives, and its `tests/e2e/<bead>.sh` steps with
their per-record fields (§40.3 plus inputs digest, refusal code, exit code and receipt id). Each list keeps the
doctrine items: `PassSelfVerified`, independent receipts, and smoke logs for beads that come before the verifier
(BD-018.01, BD-048).

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-013 (fq-n16) | correctness / self-containment / outline / tests | Fixed the §40.1 truncation. Added scope and interfaces: the crate (PLAN_SPINE:206), the §40.5 types, ADR-VERIFY-01/05/06/08, the comparison rules and §13.4 determinism classes, INV-VERIFY-1..8, the §40.8 verb and exits, and REF-232/233 (mapping marked DESIGN). Added the wrong-cut, extra-step, unregistered-runner and substituted-principal negatives (Fail, exit 8), same principal → Ineligible, Pending (exit 4), exits 5 and 7, four properties, a toy-gate known answer, offline with no ledger write, and the e2e fields. | major |
| BD-014 (fq-rez) | correctness / self-containment / outline / tests | Fixed the truncation. Added "What this bead builds": stage designs, `registries/power_register.toml`, the `tools/oc/` re-home, and the lint with the anchor forms from the plan's label table. Added known answers checked with `python3 -I`, lint negatives and the e2e. A stage-row count the plan does not fix was not stated. | major |
| BD-015 (fq-yr8) | correctness / self-containment / outline / tests | Fixed two truncations (§40.1 and §39.1). Added the pins table (FA `455fd0fd`, FrankenSim, `f32c64a6`, suite crate versions), the OPEN-PROG-3 default, verbatim `SourcePin`/`StackUseRecord`/`Posture`, ADR-VERIFY-03 and REF-530/531/532/507. Tests: a pinned positive, an unpinned negative (`franken_accounting/target/debug/fa`), consumer binding, unit, property and e2e. | major |
| BD-016 (fq-wic) | correctness / self-containment / outline / tests | Fixed the truncation. Added §39.7 verbatim: the FACTs, the KAT-AGG-16 table and the KAT-AGG-19 controls. The `fa-journal/…/manifest.rs` ellipsis is noted as the plan's own. Also added KILL-FA-BRIDGE, the §39.4 worker interface, the TRUNK rule (`crates/fa-journal/src/plan.rs:584–624@455fd0fd`) and REF-501..508. ACs give every KAT-AGG-16 case its exact values, add the TRUNK negative, and cover KAT-AGG-19 controls 1–4 and 6 with the native half Ineligible. | major |
| BD-018 (fq-9v7) | correctness / self-containment / outline / split / deps / tests | Fixed the §38.1 truncation. Split the Week-1 capture into BD-018.01, which needs no other bead and must start in week 1. The parent keeps the GATE-DATA-02 stage receipt: the frozen roster is the expected roster, with a verifier control table, four mutated-bundle negatives, the coverage split and the "hold unavailable lanes" fallback. New edges to BD-018.01 and BD-013. | major |
| BD-018.01 (fq-hks) | new child | Resolves every §38.8 priority group into App. E endpoint ids with verbatim URLs, cadence, status and tier. Notes where App. E has no exact URL, so the endpoint is resolved from the named index page at roster freeze and is never invented. Adds the App. E.5 404, soft-200, 403 and discontinued lists, the at-risk E.3–E.4 feeds, ADR-DATA-02/07, INV-DATA-3, `G-DATA-MIRROR` and the `MirrorReceipt` types. ACs: four exercised outcomes (FHWA `SERVER ERROR`, HIFLD `"status":404`), no stand-in (REF-259), a ≤ 10 req/s SEC bucket across 4 workers and a restart, the owner-configured User-Agent that agents never set, REF-301 (exit 7), REF-267, and a standalone smoke log. | major |
| BD-019 (fq-6oz) | correctness / self-containment / outline / split / deps / tests | Fixed the §38.1 truncation. Split into the rider gate, the rights and confidentiality contract, and the corpus pipeline. The parent keeps the three stage receipts and the integration: one registered GATE-DATA-01 suite across all owners (including BD-018.01's SEC and canary rows), the §38.4 FMT-CORPUS-1 boundary checks on the compiled MVC-0, and rider admission of the producing workflows. The BD-008 edge moved to BD-019.03. New edges to the three children and BD-013. | major |
| BD-019.01 (fq-eig) | new child | GATE-LIC-01. ADR-LIC-01, INV-LIC-1, `G-LIC-RIDER`, App. F.1 verbatim, FMT-RIDER-1 `RiderDisposition` and OPEN-LIC-1. The known answer is LICENSE SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509`. ACs: SPDX-over-rider negatives (E261, E579); subprocess, HTTP and empty-allowlist wrappers still refuse REF-269 (exit 7); one single-field F.1 mutation per field; disposition signatures from a fixture key only. | major |
| BD-019.02 (fq-qmc) | new child | `fquarry-core::data_contract` rights types verbatim, plus ADR-DATA-01/03, INV-DATA-1/2, `G-DATA-LIC` and `G-DATA-CONF`, and App. E.1, F.2 and F.3. ACs: OSM and paid-series REF-251; notice and changed-recipient REF-253; raw `CGS MS 52`, TOARC and E791 NJ AG REF-264; CA differencing 90 − 35 − 25 = 30 → REF-252; TOARC < 3 / < 2; all five ADJ-E1-17 conjunction controls; the two-draft race (at most one admitted); REF-701, REF-460 and REF-462 with the own-invoice positive; join-algebra properties. | major |
| BD-019.03 (fq-qiq) | new child | ADR-DATA-04/05/06, INV-DATA-3..6, the lineage and corpus types, MVC-0, KA-AGG-33 and the PA/VA/OK note. ACs: CAS adoption of the verified Week-1 payloads with tamper and missing-blob REF-267; dialect quarantine with zero drop; the `Total Recycling Corp` row preserved; Gettysburg 193,414 t / 9,761 h; PA 103,947,203 vs 103,945,203; VA 68,927,119 over 422 rows; OK 89,110,302; REF-265 and REF-254; the seven KA-AGG-33 dispositions (2.0 % vs 20.0 %); REF-259; and `fquarry corpus build --tier mvc-0 --real-only`. | major |
| BD-020 (fq-fys) | correctness / self-containment / outline / tests | Fixed the §32.1 truncation. Relabelled the §32.9 block as reference only. Added `ForecastRegistration`/`ResolutionReceipt`, the import procedure, the ADR-DATA-07 resolution, the P1/N1–N8 controls table (N1–N3 REF-308 and N4–N7 REF-222, all exit 8; N8 archive missing the first print is reported separately, DESIGN), and GATE-FCST-03 DOT sizing (204.55–260.87 at month 18; 272.73–347.83 at month 24; 47 items/month). | major |
| BD-048 (fq-51t) | self-containment / outline / tests | Day-1 phase scoping per §46.3, ADR-FCST-01/02, RL-AGG-01..05 in `registries/forecast_lanes.toml`, `ForecastCommitment`, the E136 host-clock FACT, dispositions and OPEN-FCST-1. ACs: both strict time inequalities and a standalone smoke log. The shared GATE-FCST-01 receipt is issued through BD-020, which cites the verifier Pass. | major |
| BD-052 (fq-x81) | self-containment / outline / tests | Scope note, P1/N1–N4 table (REF-130 exit 3, REF-207 exit 8 twice, REF-206 exit 4), the FMT-GEO-1 types, the ADR-GEO-02 producer (`fquarry-oracles`, PROJ/GDAL/PDAL), INV-GEO-2/3, three properties and the e2e. | major |
| BD-056 (fq-18e) | self-containment / outline / tests | Item-by-item package table (the union of §6.5 and WP-31), ADR-DATA-05 dialects, rules (no personal data, owner makes contact, OPEN-PROG-2, the §46.3 BD-045 disposition), and dialect conservation unit and property tests. | minor |
| BD-057 (fq-34p) | correctness / self-containment / outline / tests | Fixed the truncation. Added ADR-VERIFY-07 verbatim, INV-VERIFY-8, the pins table, OPEN-PROG-3, the reproduction scope, the clean-host bundle contents list, known answers and the e2e. | major |

## Dependency changes and the plan text behind each edge

Added (15):

| edge | justification |
|---|---|
| BD-018 → BD-018.01 | split rule ("make the parent wait for each child"); the child carries the capture |
| BD-018 → BD-013 | §47 line 14338: "Exit-stage producers cite their independent pass or admitted fallback receipt"; §38.9 line 12673: "An independent `fquarry-verify` `GateVerdict::Pass` closes each qualifying stage"; ADR-VERIFY-01. BD-013 reaches BD-008, which covers the §47 "BD-008 for adoption" note |
| BD-019 → BD-019.01, BD-019.02, BD-019.03 | split rule |
| BD-019 → BD-013 | same text as BD-018 → BD-013; the parent issues the three stage receipts. This also gives BD-052 and BD-056 (which depend on BD-019) a path to the verifier |
| BD-019.01 → BD-007 | REF-269 and its §38.6 remedy come from `registries/refusals.toml` ("every typed refusal: code, kind, exit, retry class, remedy and docs", App. H.1 line 15430), which BD-007 builds |
| BD-019.01 → BD-013 | L5 (§47 line 14338, "Every bead's 'Done when' includes its tests and logged proof"); the GATE-LIC-01 evidence is a verifier roster (ADR-VERIFY-01); BD-013 reaches BD-001 (the resolved closure, `franken-stack.lock`) |
| BD-019.02 → BD-007 | REF-251/252/253/264/701/460/462 and remedies (§38.6; App. H.1 line 15430) |
| BD-019.02 → BD-013 | L5 and ADR-VERIFY-01; reaches BD-008 for §38.7 "Atomically journal release admission against the disclosure-history head" (the race control) |
| BD-019.03 → BD-019.02 | the FMT-CORPUS-1 manifest carries the `LicenceSet`, grants digest, notice bundle and predicate set BD-019.02 defines (§38.4) |
| BD-019.03 → BD-018 | §38.8 MVC-0 row: pinned sources are the "Week-1 priority mirror"; §47 BD-019 "captured bytes adopted into CAS"; only verified attempts are adopted (GATE-DATA-02) |
| BD-019.03 → BD-008 | moved from the parent: §47 BD-019 "BD-008, BD-018 ... captured bytes adopted into CAS" |
| BD-019.03 → BD-007 | REF-254/259/260/261/265/267/270 and remedies (§38.6; App. H.1 line 15430) |
| BD-019.03 → BD-013 | L5 and ADR-VERIFY-01 |

Removed (1):

| edge | justification |
|---|---|
| BD-019 → BD-008 | moved to BD-019.03, the only part that does CAS adoption (split rule: "move to the children any parent dependencies that only they need"). BD-019 still reaches BD-008 through BD-019.03 and BD-013 |

Considered and not added: BD-016 → BD-005 and BD-057 → BD-014, because both are already reached transitively or not
needed; BD-016 → BD-019.01, which is logged as PLAN-DEFECT 7 instead; BD-013 → BD-007, because the verifier's REF-232/233
mapping is DESIGN and the plan keeps the verifier minimal.

## PLAN-DEFECT list

1. **M0 exit producers with no path to the verifier.** §47 gives BD-018 "none to start; BD-008 for adoption" (line
   14371) and BD-019 "BD-008, BD-018" (line 14372). Yet both issue `exit` stage receipts that must cite an independent
   `fquarry-verify` Pass (§47 line 14338; §38.9 line 12673). BD-052 and BD-056 inherit the gap through BD-019.
   *Fix:* add BD-013 to the BD-019 row, and give BD-018 a capture part with no dependency plus a receipt part that
   depends on BD-013, as done here.
2. **"BD-008 for adoption" sits on the wrong bead.** The BD-018 row (line 14371) lists BD-008 for adoption. The
   adoption criterion "captured bytes adopted into CAS" is BD-019's (line 14372), and §46.3 (lines 14306–14307) only
   says "Their bytes are imported into the ledger once WP-03 exists". *Fix:* drop the note from BD-018, or name the
   bead that imports the bytes.
3. **§38.8 display-group ids do not match the App. E endpoint ids, and some group members have no URL.** The groups
   `msha.core`, `usgs.mis_ts`, `va.dmm_prod`, `ok.dom_prod`, `txdot.rsqc`, `dot.lettings`, `bls.eia_macro`,
   `sec.edgar_agg`, `doj_ftc.cis` and `net.ntad_usace` (lines 12612–12624) differ from the App. E.2–E.3 ids
   (`msha.mines`, `msha.ctrl_hist`, `msha.hours`, `usgs.mis_conagg`, `va.dmm`, `ok.dom`, `txdot.crsqc`, `txdot.brsqc`,
   `wa.wsdot`, …). E.1 rule (1) (lines 14953–14958) requires that resolution but gives no mapping. App. E has no exact
   URL for MSHA `MinesProdQuarterly`, the USGS Q2 2026 MIS XLSX, the PA 2012–2024 workbooks, the OK 2024 and 2021 PDFs,
   the EDGAR `companyfacts.zip` and `submissions.zip`, or the STAA road layer. *Fix:* add a group → endpoint table with
   the missing URLs, or mark those members "resolve at roster freeze". BD-018.01 now carries such a table.
4. **The MVC-0 row and the Week-1 priority table disagree.** The MVC-0 row (line 12633) lists `SCDOT QPL 2`,
   `Iowa IM T203` and `ATRI` under "Week-1 priority mirror", but the priority table (lines 12610–12624) does not.
   ATRI is `T3 (facts-only)` in App. E.2. *Fix:* add the three to the priority table, or reword the MVC-0 cell as
   "Week-1 priority mirror plus".
5. **The GATE-FCST-01 seven negatives differ between §11.7 and §38.9.** §11.7 (lines 1693–1695) lists late intake,
   different inputs, different opportunity, pre-capture omission, early publication, wrong revision and future
   ancestor. §38.9 (lines 12730–12732) has "archive recovery missing the first print" in place of late intake. *Fix:*
   reconcile to one list, or make it eight. BD-020 runs N8 separately and labels it DESIGN.
6. **BD-068's bootstrap list is incomplete.** The list "BD-001/003/004/006/008/017" (§46.3 line 14310; §45.3 line
   14065) omits BD-018 (now BD-018.01) and BD-048. Both precede BD-013 and close on standalone smoke logs (§47 line
   14341). *Fix:* add them.
7. **The rider gate is not ordered before the FA fixtures.** INV-LIC-1 (lines 12459–12463) requires the
   `RiderDisposition` to be verified "before use". F.1 (line 15173) applies the rule "to the M0 FA conformance
   fixtures". Yet BD-016 depends only on BD-015 (line 14369), with no ordering against GATE-LIC-01 (BD-019). The F.1
   rider clearance rule (lines 15177–15182) admits owner-run local deterministic runs, so the fixtures can run under
   the default. *Fix:* say so, and have GATE-LIC-01 re-check the FA workflow; or add BD-019 (now BD-019.01) to BD-016.
8. **The BD-019 row omits BD-007.** §47 BD-019 (line 14372) does not list BD-007, although its guards emit
   FQUARRY-REF-251..270 and the §38.6 remedies, which come from `registries/refusals.toml` (App. H.1 line 15430,
   built by BD-007). *Fix:* add BD-007. The three BD-019 children now depend on it.

BEADS R1 B1 DONE beads=11 changed=11 split_children=4 edges_added=15 edges_removed=1 plan_defects=8
