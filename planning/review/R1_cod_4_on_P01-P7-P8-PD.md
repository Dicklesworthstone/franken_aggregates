# Round 1 review by cod_4

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-cod_4-01 | P8:§45.1, §45.3, §46.1 | implementability | structural | Schedule named gate stages and bind exit, fallback, owner, script and bead. |
| R1-cod_4-02 | P8:§45–§47 | seam | structural | Staff Day 1 independently of Week 1 and close the complete M0 fixture and custody scope. |
| R1-cod_4-03 | P8:§45–§47 | seam | structural | Put effect admission, obligation controls, maintenance and the missing M1 gates on the wedge path. |
| R1-cod_4-04 | P01:§6; P8:§45–§47 | seam | structural | Make the M2–M4 releases evidence-contingent and route the tenant accounting tie-out to book admission. |
| R1-cod_4-05 | P7:§40 | correctness | structural | Verify a registered roster and a trusted execution policy before replaying a producer bundle. |
| R1-cod_4-06 | P7:§40–§41; PD:D.8 | correctness | major | Type statistical designs, spend alpha by request and publish per-case PX denominators. |
| R1-cod_4-07 | P7:§41–§44 | seam | major | Tie pin conformance and program-level kills to the actual admission and fallback rules. |
| R1-cod_4-08 | P01:§1–§2 | correctness | major | Correct cash contribution arithmetic and use audited, basis-specific sensitivities for value. |
| R1-cod_4-09 | P01:§1–§5 | ergonomics | major | Make the worked journeys callable and align the thesis and bets with actual gates and fallbacks. |
| R1-cod_4-10 | PD:D.3–D.4 | correctness | major | Link crusher bypass, joint output, lot allocation, sales and overflow in the mathematical contract. |
| R1-cod_4-11 | PD:D.1–D.2 | correctness | major | Carry survey covariance and calibrate reconciliation at active inventory bounds. |
| R1-cod_4-12 | P7:§41; P8:§47; PD:D.5–D.7 | correctness | major | Pin FHWA table parity, separate book depletion from tax and complete the decision equations. |

## Changes

### R1-cod_4-01 Bind exit criteria to registered gate stages

A first-mention search cannot produce an exit contract. `assemble_plan.py:101–126` takes the first line mentioning
an ID with a milestone. It can pick a cross-reference even when parsing the defining part. §34.8 schedules
GATE-SURF-01 at M0 and M2 and GATE-SURF-02 at every admitted projection. §16.8 splits GATE-PLANT-03 across FA-1
and FA-3. §11 and §32 allow outcome-dependent monitors, and §29 explicitly holds GATE-TWIN-04 pending. Treating
the generated list as mandatory turns a missing public outcome into a blocked milestone. Treating it as a hint
lets a fixture pass stand in for the deployed gate. BD-025/044 currently request every gate to pass with no
stage selector, and BD-045/046/047 are scheduling epics that can close without checking the promised exits.

Key the new records by gate, stage and admitted scope. Test the generator using those examples. A fallback needs
its own independent evidence, so it cannot convert a failed full-scope gate to Pass. Keep mandatory safety and
isolation stages required. Resolve the apparent WP ownership conflict by naming an accountable owner for each
stage and explicitly binding contributors and the deployed entry point.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -3,9 +3,10 @@
 ### 45.1 Doctrine
 
-A milestone is met when every gate it lists returns `Pass` from an independent rerun (GATE-VERIFY-01) and the crate
-and verb allowlists for that milestone hold (GATE-SCOPE-01). Months are TARGET. When the two conflict, scope stays
-fixed and the date slips. A flagship enters through a typed acceptance receipt and stays `pending` while its gates
-are unmet (ADJ-X2-6). A gate that reports `Pending` (its information target not reached) does not block a milestone
-unless the milestone lists it as an exit criterion. It never counts as a pass.
+A milestone receipt binds the exact registered exit scope, its build and independent verdicts (GATE-VERIFY-01),
+and the applicable crate and verb allowlists (GATE-SCOPE-01). Every required exit stage must pass. Months are
+TARGET. Report each flagship and capability separately through a typed acceptance receipt (ADJ-X2-6).
+If a pre-named fallback qualifies, record its own independent receipt and narrow the admitted scope. Retain the
+original stage's verdict and mark that capability Pending or withheld. Move the date if a required stage has
+neither passing evidence nor an admitted fallback. Safety and isolation predicates apply to every admitted path.
 
 ### 45.2 Milestone table
@@ -21,6 +22,11 @@
 ### 45.3 Gates by milestone
 
-Generated from the part registers: each gate is placed at the earliest milestone stated beside it in its defining
-section. A gate listed as `unstated` is a plan defect and must be given a milestone before M0.
+Generate this register from explicit gate-stage rows approved against the defining sections. Each row names its
+GateId, stage, scope, milestone or admission trigger, treatment (required exit, conditional capability or monitor),
+owning WP and bead/epic, verifier entry point and fallback. Repeat GateIds for distinct fixtures, deployments,
+archetypes and targets. GATE-FCST-03 has an information trigger by ruling (ADJ-P-6).
+Lint unknown IDs, gaps in stage/owner/e2e coverage and dependencies on later unlocks. Test repeated gates with
+GATE-SURF-01 (CLI/MCP) and GATE-PLANT-03 (FA-1/FA-3), and verify that pending GATE-TWIN-04 leaves tabular FA-5
+eligible under its own gates. The assembler reads these stage rows directly.
 
 <!-- GEN:GATE-MILESTONES -->
@@ -40,8 +46,9 @@
 ### 46.1 Rules
 
-A work package (WP) has one owning crate or module. It lists what it depends on, which gates it must turn green and
-which e2e script proves it. Each WP ships with unit tests, property and metamorphic tests where its layer calls for
-them (§40.4), and at least one logged e2e script (ADR-VERIFY-05). A WP is not done until its gate bundles pass under
-`fquarry-verify` as a different principal.
+A work package (WP) has one accountable owner. For a multi-module integration, the first listed crate owns its
+receipt and the remaining crates supply stage evidence. Before dispatch, materialize each WP's dependencies,
+gate-stage keys and logged e2e entry points in its handoff. Include unit tests and applicable property and
+metamorphic checks (§40.4, ADR-VERIFY-05). Close a stage only on a scoped `fquarry-verify` receipt from a
+different principal. Record withheld stages explicitly when an independently qualified fallback is used.
 
 ### 46.2 Register
@@ -115,5 +122,5 @@
 | BD-023 | PX battery harness and the first 20 planted exploits with positive controls | BD-012, BD-013 | 0/20 with every positive control firing |
 | BD-024 | `fquarry-cli` robot-docs and envelope verbs | BD-002, BD-007 | M0 envelope fixture for GATE-SURF-02 |
-| BD-025 | M0 milestone bundle | BD-001 … BD-024 | every M0 gate `Pass` under independent rerun |
+| BD-025 | M0 milestone bundle | All registered M0 exit beads | Signed exit-stage receipts and allowlist verdict (§45) |
 | BD-026 | aggdb bundle: v3 material pack + v1 constitutive pack + manifest | BD-019 | FrankenSim loader parity; KILL-PROG-MATDB not fired |
 | BD-027 | `fquarry-materials` methods, specs, qualification, approvals | BD-026 | TxDOT program scopes 57/65 RSLA, 50/65 RSMD, 54/65 RSAI reproduce |
@@ -134,11 +141,11 @@
 | BD-042 | FA bridge spike with `PostSlot` grant tuple and in-gym fold | BD-016, BD-011 | fold matches FA on sampled worlds; `NotBookedInFA` labels |
 | BD-043 | fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of 3 fresh sessions |
-| BD-044 | M1 milestone bundle | BD-025 … BD-043 | every M1 gate `Pass` under independent rerun |
+| BD-044 | M1 milestone bundle | BD-025 and all registered M1 exit beads | Signed exit-stage receipts and allowlist verdict (§45) |
 | BD-045 | M2 epic: twin, FA-1/FA-2 full, Commercial bounds, authority, MCP, T1 promotion, DecisionCard | BD-044 | split into beads at M1 exit from WP-20 … WP-24 |
 | BD-046 | M3 epic: FA-3 wash, spatial FA-5, obligations, TUI, shadow claim | BD-045 | split at M2 exit from WP-25, WP-26 |
 | BD-047 | M4 epic: company tier, FA book of record, capital and M&A | BD-046 | split at M3 exit from WP-27 |
 
-M2–M4 stay epics on purpose. Their bead split depends on M1 measurements (runtime, power, compute). Splitting them
-now would be guessing.
+Split each M2–M4 epic at the previous milestone using the registered gate stages and measured runtime, power and
+compute. Preserve an exit bead depending on all required stage beads, with an independent milestone receipt.
 
 ```PART-REGISTERS
```

### R1-cod_4-02 Start the clocks and assign the M0 fixtures

P01 §6.2, P6B §38.9 and ADJ-P-6 require a Day-1 registered and independently witnessed tape. WP-09 needs
completed WP-03 and WP-08, and BD-020 needs the completed ingest licence bead and replay. That DAG cannot start
the advertised clock on Day 1. Freeze the roster, cut and witness in an admitted day-one manifest, then import
those exact bytes when the production tape is ready. With an unstarted witness or an unavailable source, mark
the opportunity precisely under §11. GATE-DATA-02's Week-2 audit and GATE-DATA-03's structural bench are
distinct from Week-1 capture (P6B §§38.8–38.9). Separate the mirror bootstrap from its production checks.

P3A §§14–18, P3B §§20–22, P3C §§25/26, P5 §33 and P6A §35 also distinguish M0 reference fixtures from
intake/money integrations and later deployed paths. BD-016's six-outcome closure misses §39.7's 128/129,
extra-field, both recovery and summary/close branches. M0 can run reference or bounded test paths using the
existing crates. M1 carries qualified reruns on the wedge. GATE-SUB-STABLE-01 needs both targets with slim+process.
A nightly fallback records the stable failure and scope, as ADJ-P-2 specifies. The new M0 roster bead is an explicit
prerequisite of the tape import. No new early package is required.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -13,5 +13,5 @@
 | Milestone | Month (TARGET) | Theme | Crates added (spine §S9) | Exit criteria | Does not claim |
 |---|---|---|---|---|---|
-| M0 | 3 | a core that refuses correctly, and clocks that started | `xtask`, `fquarry-wire`, `-core`, `-ledger`, `-runtime`, `-sealer`, `-verify`, `-cli`; ingest `fquarry-mirror`, `fquarry-ingest`; dev-only `fquarry-oracles` | stable toolchain and scope; sealer replay and denied-read proof under its own OS user; known-answer batteries incl. KAT-16 at the FA pin; PX 0/20; week-1 mirror; Day-1 forecast tape; envelope and exit-code fixtures | any simulation of a quarry |
+| M0 | 3 | refusal core and evidence clocks | §S9 M0 set (7 main excluding xtask, 2 ingest, dev-only oracle) | Day-1 witnessed roster, Week-1 mirror, staged MVC-0, stable-target and native intake witnesses, both-OS seal, envelope, M0 fixture gates incl. FA pin and PX 0/20 | a deployed quarry simulation |
 | M1 | 6 | the wedge: one signed end-to-end trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main crates) | the trace Tally → T0 slate LP → load reservation → dispatch → receipt → verifier (ADJ-X2-1); Dispatch and Campaign seasons; PX 0/59; baseline discrimination; fresh-agent gate; FA bridge spike | that any policy is better than the baselines in reality |
 | M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | FA-1 and FA-2 full; tabular FA-5 (DFW); Commercial season with pricing bounds; Shadow read-only connectors; T1 promotions behind the ≤ 1/100 gate; MCP projection parity | market power; site-level public estimates as fact |
@@ -51,13 +51,13 @@
 | WP-01 | workspace, toolchain pin, `xtask check-allowlist`, registry generation | `xtask` | — | GATE-SCOPE-01, GATE-SUB-STABLE-01 | M0 |
 | WP-02 | ids, units, time, exact money, refusal, contract types, `NoClaimFlags` | `fquarry-wire`, `fquarry-core` | WP-01 | GATE-CORE-01, GATE-CLAIM-01 | M0 |
-| WP-03 | append-only journal, CAS, witnesses, replay, forecast registry | `fquarry-ledger` | WP-02 | GATE-LEDGER-01 | M0 |
-| WP-04 | asupersync `=0.7.0` admission witness, regions, budgets, subprocess supervision | `fquarry-runtime` | WP-02 | runtime witness (§35) | M0 |
+| WP-03 | CAS, root-last ledger, replay and independent witness controls | `fquarry-ledger` | WP-02 | GATE-LEDGER-01 (fixture), GATE-AUTH-04 | M0 |
+| WP-04 | slim+process native intake: ordinary verb through Cx, LabRuntime, timeout/reap and exact retry | `fquarry-runtime` | WP-02 | INT-AS-001 (native intake, §35) | M0 |
 | WP-05 | sealer under its own OS user; sealed seeds, truth, custody | `fquarry-sealer` | WP-03, WP-04 | GATE-SEAL-01 | M0 |
-| WP-06 | bundles, operating-characteristic scripts, `GateVerdict`, offline verifier | `fquarry-verify` | WP-02, WP-03 | GATE-VERIFY-01, -02, -03 | M0 |
-| WP-07 | generated verbs, envelope, robot-docs, exit codes 0/2–9 | `fquarry-cli` | WP-02 | GATE-SURF-02 (M0 fixture) | M0 |
-| WP-08 | MVC-0 mirror and ingest: priority list, licence tiers, quarantine, endpoint sentinel | `fquarry-mirror`, `fquarry-ingest` | WP-01, WP-03 | GATE-LIC-01 | M0 |
-| WP-09 | Day-1 registered forecast tape on monitor lanes | `fquarry-ledger::forecast_registry` | WP-03, WP-08 | GATE-FCST-01 | M0 |
-| WP-10 | known-answer batteries: KA-AGG, KAT-AGG at the FA pin (KAT-16, KAT-04 both ways), LP Cases D and E, legal payload 24/24, wall 16/16, twin semantics 15/15 | `fquarry-verify::known_answers` | WP-02, WP-06 | GATE-HAUL-01, GATE-WALL-01, GATE-TWIN-01 | M0 |
-| WP-11 | gym harness skeleton and PX battery 0/20 | `fquarry-gym` (module stub in `fquarry-verify` until M1) | WP-05, WP-06 | GATE-GYM-03 (M0) | M0 |
+| WP-06 | bundles, operating characteristics and independent verifier | `fquarry-verify` | WP-02, WP-03 | GATE-VERIFY-01/02; GATE-VERIFY-03 identifies reached pin-fixture stages | M0 |
+| WP-07 | generated verbs, envelope, robot-docs and CLI parity | `fquarry-cli` | WP-02 | GATE-SURF-01 (CLI), GATE-SURF-02 (fixture) | M0 |
+| WP-08 | authorized Week-1 capture; production ingest, MVC-0 VA/PA/OK disjoint bench and bounded geo case | `fquarry-ingest`, mirror; oracle producer | WP-01, WP-03 for adoption | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 | M0 capture and audit; M0–M1 corpus |
+| WP-09 | Day-1 independently witnessed monitor roster and eligible registrations; subsequent exact-byte import | `fquarry-ledger::forecast_registry` | capture independent; WP-03/WP-08 for import | GATE-FCST-01, GATE-AUTH-04 | M0 |
+| WP-10 | reference KA/KAT batteries, LP A–E, wash, legal payload, approvals, wall, twin, logic and retry controls | `fquarry-verify::known_answers` | WP-02, WP-06; lawful source bytes | GATE-ACCT-01, FA-01, CAP-01, DEP-01, BLAST-01, PLANT-01, TALLY-01, QUAL-01, MATDB-01, HAUL-01, DISP-01, WALL-01, MKT-02, LOGI-01/02 and TWIN-01 (each M0 fixture stage) | M0 |
+| WP-11 | generic sealed-replay regression fixtures and PX 0/20 control runner | `fquarry-verify` | WP-05, WP-06 | GATE-GYM-03 (M0 regression) | M0 |
 | WP-12 | aggdb bundle (v3 material + v1 constitutive), methods, specs, qualification, approvals | `fquarry-materials` | WP-02, WP-08 | FrankenSim pack parity (§37) | M1 |
 | WP-13 | custody, nonlinear WLS reconciliation, `CustodyTransferEvent` | `fquarry-tally` | WP-02, WP-03 | Tally gates (§17) | M1 |
@@ -91,5 +91,5 @@
 | Bead | Title | Depends on | Done when |
 |---|---|---|---|
-| BD-001 | Workspace skeleton, stable toolchain pin, `xtask check-allowlist` | — | allowlist check fails on a 13th main crate; GATE-SUB-STABLE-01 green |
+| BD-001 | Toolchain, target graph, crate and verb allowlists | — | §36 exact membership, thin slim+process stable on both targets or recorded ADJ-P-2 fallback; 13th-member negative at the M1 ceiling |
 | BD-002 | `registries/verbs.toml` and generated CLI verb table | BD-001 | regeneration is byte-stable; unknown verb exits 2 |
 | BD-003 | `fquarry-wire` envelope, `NoClaimFlags` (six false-only flags) | BD-001 | the flags are zero-sized and cannot be set true; envelope fixture 9/9 exit classes |
@@ -99,20 +99,20 @@
 | BD-007 | `fquarry-core::refusal` codes and next-command hints | BD-006 | every registered FQUARRY-REF code has a fixture with its exit code |
 | BD-008 | `fquarry-ledger` journal, CAS and domain effect keys | BD-006 | one business effect through interruption and retry (GATE-LEDGER-01) |
-| BD-009 | `fquarry-ledger::witness` and replay | BD-008 | named-target replay parity |
-| BD-010 | `fquarry-runtime` asupersync `=0.7.0` admission and live `Cx` call site | BD-003 | runtime witness bundle passes on the build host |
-| BD-011 | `fquarry-runtime::supervise` subprocess supervision with budgets and cancellation | BD-010 | cancel/timeout fixtures exit 9 with outcome-unknown semantics |
-| BD-012 | `fquarry-sealer` own package, binary and OS user | BD-009, BD-010 | positive sealed replay + denied-read witness (GATE-SEAL-01) |
+| BD-009 | Witness and replay | BD-008 | GATE-AUTH-04 independent roster, terminal/time and resolver negatives; scoped replay |
+| BD-010 | Native intake through ordinary Cx command | BD-003 | §35 INT-AS-001 native and lab evidence with root-last and one durable event through exact retry |
+| BD-011 | Subprocess supervision, budget and cancellation | BD-010 | Native timeout/reap; proven pre-commit abort and post-commit unknown/recovery distinguished (§§12, 35) |
+| BD-012 | Sealer, dedicated OS principal | BD-009, BD-010, BD-011 | GATE-SEAL-01 positive replay and denied-read under the actual Linux UID and macOS daemon layouts |
 | BD-013 | `fquarry-verify` bundle format and offline rerun | BD-008 | GATE-VERIFY-01 on a toy gate as a different OS user |
 | BD-014 | operating-characteristic scripts (`tools/oc/`) | BD-013 | every gate row has an OC record (GATE-VERIFY-02 lint) |
 | BD-015 | pin-build conformance harness for FA, FrankenSim, suite | BD-013, BD-011 | `UNPINNED` builds are marked ineligible; pinned FA build digest recorded |
-| BD-016 | KAT-16 FA fixtures (111/112 rows, `region`, self-review, grant tuple, lost-ack) | BD-015 | all six outcomes reproduce at the pin (GATE-VERIFY-03) |
+| BD-016 | FA pin fixtures | BD-015 | Full M0 GATE-FA-01 roster from §39.7, observed bytes, typed outcomes, exact effect counts and artifacts at the pin |
 | BD-017 | e2e logging library: one JSONL record per step | BD-013 | a missing step fails the bundle with exit 8 |
-| BD-018 | `fquarry-mirror` non-agent account, CAS snapshots, endpoint sentinel | BD-008 | priority list mirrored with live/archived-substitute/unavailable status |
-| BD-019 | `fquarry-ingest` licence tiers, quarantine, confidentiality checks | BD-018 | GATE-LIC-01; tier violations refused |
-| BD-020 | Day-1 forecast tape on monitor lanes | BD-009, BD-019 | GATE-FCST-01 positive and negative chronology tests |
-| BD-021 | KA-AGG domain battery (legal payload, LP Cases D/E, twin semantics) | BD-006, BD-013 | GATE-HAUL-01 24/24; GATE-TWIN-01 15/15 |
+| BD-018 | Week-1 priority capture and corpus receipt | Capture independent; BD-008 for adoption | Week-2 GATE-DATA-02 audit: each endpoint has its own status/receipt, no silent stand-in |
+| BD-019 | Ingest, licence disposition, quarantine and MVC-0 | BD-018 | GATE-LIC-01, GATE-DATA-01; stage GATE-DATA-03 and GATE-GEO-04 bench, disjoint ancestors and bounded geo readback |
+| BD-020 | Import and verify Day-1 monitor tape | BD-048, BD-009, BD-019 | Signed source/witness manifest imported byte-for-byte; GATE-FCST-01 roster, chronology and disposition controls |
+| BD-021 | M0 KA/KAT and oracles | BD-006, BD-013; approved source cuts | All WP-10 reference stages except FA pin (BD-016) and wall (BD-022) have independent expected values and a recorded run |
 | BD-022 | competition-wall boundary fixtures | BD-006, BD-013 | GATE-WALL-01 16/16 |
 | BD-023 | PX battery harness and the first 20 planted exploits with positive controls | BD-012, BD-013 | 0/20 with every positive control firing |
-| BD-024 | `fquarry-cli` robot-docs and envelope verbs | BD-002, BD-007 | M0 envelope fixture for GATE-SURF-02 |
+| BD-024 | CLI forms and remedy validation | BD-002, BD-007 | GATE-SURF-01 (CLI), GATE-SURF-02 (9/9 exits, active false flags and 3/3 malformed envelopes) |
 | BD-025 | M0 milestone bundle | BD-001 … BD-024 | every M0 gate `Pass` under independent rerun |
 | BD-026 | aggdb bundle: v3 material pack + v1 constitutive pack + manifest | BD-019 | FrankenSim loader parity; KILL-PROG-MATDB not fired |
@@ -142,4 +142,8 @@
 now would be guessing.
 
+| Bead | Title | Depends on | Done when |
+|---|---|---|---|
+| BD-048 | Launch the Day-1 witnessed forecast roster | — | Independent cut/roster and eligible commitments or source dispositions recorded before outcomes exist (§11) |
+
 ```PART-REGISTERS
 # P8 defines work packages and beads only; gates and kills it cites are defined in their sections.
```

### R1-cod_4-03 Close the M1 wedge through the company cell

§16.8 defines PLANT-01 as M0 references, PLANT-02 as the M1 T0 trace/coverage/host benchmark, and PLANT-03 as later
promotion. WP-14 and WP-23 shift the first two stages one milestone late. P2 §13 and P5 §33 require lost-ack,
joint-stock/slot, obligation and witness controls on the normal M1 action path. WP-22 otherwise appears to start
authority at M2. §19 uses maintenance and wear in Campaign; §27 and §32 require the same stratified evidence pilot
(GATE-DEC-01 and GYM-06); §28 starts identity recall in M1; §11 qualifies the forecast monitor in M1. None has a
schedulable runner in current P8. Claim-level confirmation (GYM-04) also needs the actual request's evidence, and
0/59 is a per-case draw count rather than a total of 59 different scenarios. An M0 FA pin fixture does not exercise
the M1 normal bridge entry point or establish the fold's agreed cents.

Put the shared cell and minimum obligations in the permitted M1 modules, and let the same runners supply paired
stage receipts where the tests overlap. Give WP-17 the integration claim, avoid requiring it to certify itself and
keep claim-level statistical promotion conditional. The §46.3 graph is precedence evidence only. There are no
durations or shared resource bounds from which to infer a critical path, and WP-19 plus the milestone receipt
follow WP-17. The candidate pooled arbiter can fail closed to disjoint/parent admission (ADJ-X8-2).

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -14,5 +14,5 @@
 |---|---|---|---|---|---|
 | M0 | 3 | a core that refuses correctly, and clocks that started | `xtask`, `fquarry-wire`, `-core`, `-ledger`, `-runtime`, `-sealer`, `-verify`, `-cli`; ingest `fquarry-mirror`, `fquarry-ingest`; dev-only `fquarry-oracles` | stable toolchain and scope; sealer replay and denied-read proof under its own OS user; known-answer batteries incl. KAT-16 at the FA pin; PX 0/20; week-1 mirror; Day-1 forecast tape; envelope and exit-code fixtures | any simulation of a quarry |
-| M1 | 6 | the wedge: one signed end-to-end trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main crates) | the trace Tally → T0 slate LP → load reservation → dispatch → receipt → verifier (ADJ-X2-1); Dispatch and Campaign seasons; PX 0/59; baseline discrimination; fresh-agent gate; FA bridge spike | that any policy is better than the baselines in reality |
+| M1 | 6 | signed six-link wedge | §S9 M1 set (12 main excluding xtask) | Tally → T0 LP → reservation → fulfilment → receipt → verifier with live Cx; Dispatch/Campaign, custody and authority controls, calibration/null, baseline discrimination, per-case PX, robot-docs and FA spike | real operating improvement or automatic promotion |
 | M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | FA-1 and FA-2 full; tabular FA-5 (DFW); Commercial season with pricing bounds; Shadow read-only connectors; T1 promotions behind the ≤ 1/100 gate; MCP projection parity | market power; site-level public estimates as fact |
 | M3 | 18 | water, space and the first shadow | `fquarry-wash`, `fquarry-tui` | FA-3 wash plant with water closure; spatial FA-5; obligation packs; first physical shadow claim if a tenant grant exists (else KILL-PROG-SHADOW) | improvement on slow levers |
@@ -61,11 +61,13 @@
 | WP-11 | gym harness skeleton and PX battery 0/20 | `fquarry-gym` (module stub in `fquarry-verify` until M1) | WP-05, WP-06 | GATE-GYM-03 (M0) | M0 |
-| WP-12 | aggdb bundle (v3 material + v1 constitutive), methods, specs, qualification, approvals | `fquarry-materials` | WP-02, WP-08 | FrankenSim pack parity (§37) | M1 |
-| WP-13 | custody, nonlinear WLS reconciliation, `CustodyTransferEvent` | `fquarry-tally` | WP-02, WP-03 | Tally gates (§17) | M1 |
-| WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, microbenchmark | `fquarry-plant` | WP-12, WP-13 | GATE-PLANT-01 (§16) | M1 |
-| WP-15 | reach, legal-payload routing, load reservation, dispatch | `fquarry-market` | WP-02, WP-10 | GATE-DISP-01 | M1 |
-| WP-16 | Analog-Limestone-01 world; Dispatch and Campaign seasons; baselines; sealed confirmation; PX 0/59 | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15 | GATE-GYM-01, -02, -05, -06 | M1 |
-| WP-17 | the signed wedge trace | integration | WP-06, WP-13, WP-14, WP-15, WP-16 | GATE-GYM-01 | M1 |
-| WP-18 | FA bridge spike: subprocess fixtures, `PostSlot` grant tuple, in-gym fold `NotBookedInFA` | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-VERIFY-03 (FA set) | M1 |
-| WP-19 | fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01 | M1 |
+| WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10 | GATE-MATDB-01 and GATE-QUAL-01 on the M1 path or qualified local fallback | M1 |
+| WP-13 | custody, nonlinear WLS, parcel transfer and posting-noise refusal | `fquarry-tally` | WP-02, WP-03 | GATE-TALLY-01 (M1 coverage and trace) | M1 |
+| WP-14 | T0 campaigns, bounded maintenance/fleet, H-B2-D and measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01/BLAST-01 (normal paths), PLANT-02, MAINT-01 | M1 |
+| WP-15 | reachable legal payload, reservations, dispatch and bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-DISP-01 (deployed), DISP-02 and MKT-01 (candidate claims only) | M1 |
+| WP-16 | admitted Analog-Limestone-01 seasons, indexed baselines, confirmation and per-case PX | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, DEC-01 evidence pilot; GYM-04 per promotion | M1 |
+| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym`, CLI/runtime/ledger/sealer and subsystem owners | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, LEDGER-01/02 (deployed), CLAIM-01 (trace), TALLY-01 and INT-AS-001 (wedge) | M1 |
+| WP-18 | native FA bridge spike with immutable PostSlot retry; held fold parity in exact cents | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1 stage), GATE-VERIFY-03; `NotBookedInFA` in Sim | M1 |
+| WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01, GATE-SURF-02 (active routes) | M1 |
+| WP-28 | shared-cell admission and minimum obligation predicates | `fquarry-core::authz`, ledger; §23 predicates | WP-02, WP-03 | GATE-AUTH-01/03, GATE-AUTH-02 for pooled admission | M1 |
+| WP-29 | identity audit and proof/world controls on tabular evidence | `fquarry-market::public`, ingest and gym | WP-08, WP-10; WP-16 for world controls | GATE-TWIN-02 (M1), GATE-TWIN-07 (M1 stage) | M1 |
 | WP-20 | twin spine and DFW tabular FA-5; geo only with a qualified use | `fquarry-twin`, `fquarry-geo` | WP-08, WP-15 | GATE-TWIN-02 … -05 | M2 |
 | WP-21 | FA-1 and FA-2 full; rail-yard logistics; Commercial season with bounds | `fquarry-logistics`, `fquarry-market::commercial` | WP-16, WP-20 | GATE-MKT-01, -02, GATE-LOGI-01, -02 | M2 |
@@ -77,9 +79,10 @@
 | WP-27 | FA-4 company tier: capital and M&A cards, FA book of record, accounting and tax pack | `fquarry-capital`, `fquarry-fa-bridge` | WP-18, WP-21, WP-24 | GATE-AUTH-06, §25–§27 gates | M4 |
 
-### 46.3 Critical path
+### 46.3 Exit dependencies
 
-WP-01 → WP-02 → WP-03 → WP-05 → WP-11 → WP-16 → WP-17 (M1 exit). WP-04 runs in parallel with WP-03 and feeds the
-sealer. WP-12 → WP-14 is the longest domain chain inside M1. WP-08 and WP-09 start in week 1 because their clocks
-cannot be bought back later (§6.2).
+WP-05 and WP-11 feed WP-16 alongside materials, Tally, T0 plant, dispatch, the shared company cell and the FA
+spike. WP-17 combines those paths and the CLI; WP-19 follows it. The M1 exit bead also requires the M1 identity,
+evidence and forecast-monitor stages. Compute the critical path after registering durations and shared host
+limits. Day-1 forecast registration and Week-1 public capture start outside the build dependency chain (§6.2).
 
 ## 47. Bead table
@@ -116,22 +119,25 @@
 | BD-024 | `fquarry-cli` robot-docs and envelope verbs | BD-002, BD-007 | M0 envelope fixture for GATE-SURF-02 |
 | BD-025 | M0 milestone bundle | BD-001 … BD-024 | every M0 gate `Pass` under independent rerun |
-| BD-026 | aggdb bundle: v3 material pack + v1 constitutive pack + manifest | BD-019 | FrankenSim loader parity; KILL-PROG-MATDB not fired |
-| BD-027 | `fquarry-materials` methods, specs, qualification, approvals | BD-026 | TxDOT program scopes 57/65 RSLA, 50/65 RSMD, 54/65 RSAI reproduce |
+| BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or admitted fixed-fixture fallback; upstream admission recorded independently |
+| BD-027 | Material methods, specs, qualification and approvals | BD-026 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54/64 of 65 and required negative controls |
 | BD-028 | `fquarry-tally` custody and `CustodyTransferEvent` | BD-008, BD-004 | paired (wet_st, dry_st) on every transfer |
-| BD-029 | nonlinear WLS reconciliation with shared bias and I ≥ 0 | BD-028 | empty-pile and shared-bias fixtures pass (ADJ-X5-3) |
+| BD-029 | Nonlinear WLS with full covariance and I ≥ 0 | BD-028 | GATE-TALLY-01 deterministic and M1 empirical coverage/power controls, dead-detector negative, no plugs |
 | BD-030 | `fquarry-plant` parcels and T0 slates | BD-027, BD-028 | mass conservation on dry solids + water (INV-P9) |
 | BD-031 | exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030 | Cases D and E; one-sided duals at degeneracy |
 | BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030 | refusal fires on out-of-support requests |
-| BD-033 | plant tier microbenchmark gate on the build host | BD-031 | CPU s per plant-day per tier recorded (ADJ-X5-5) |
+| BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032 | PLANT-02 held predictive coverage and host CPU envelope; MAINT-01 normal flow with atomic, exact replay |
 | BD-034 | `fquarry-market` reach and legal-payload routing | BD-021 | bridge-formula parity incl. table truncation |
-| BD-035 | load reservation and dispatch | BD-034, BD-008 | GATE-DISP-01 |
+| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages; DISP-02 for paired dispatch claims |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
-| BD-037 | Dispatch and Campaign seasons with baselines | BD-036, BD-031, BD-035 | GATE-GYM-02 discrimination within power budget |
-| BD-038 | PX battery to 59 cases | BD-023, BD-037 | 0/59 per case with positive controls |
+| BD-037 | Dispatch and Campaign seasons and baseline slate | BD-033, BD-036, BD-035, BD-042 | GATE-GYM-02 at actual request index; GATE-GYM-04 on any promoted request |
+| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03: 0/59 independently generated trials per case with positives and foil dispositions |
 | BD-039 | detector and null calibration arms | BD-037 | GATE-GYM-05 |
-| BD-040 | evidence-purchase actions and compatible-world checks | BD-037, BD-032 | GATE-GYM-06 |
-| BD-041 | the signed wedge trace | BD-029, BD-031, BD-035, BD-037, BD-013 | GATE-GYM-01: six links, live `Cx`, independent verifier |
-| BD-042 | FA bridge spike with `PostSlot` grant tuple and in-gym fold | BD-016, BD-011 | fold matches FA on sampled worlds; `NotBookedInFA` labels |
-| BD-043 | fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of 3 fresh sessions |
+| BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort and positive and ambiguous strata |
+| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; qualified seal, Cx, audit of claims, witnessed terminal cut and target replay |
+| BD-042 | Native FA spike and pure-Rust fold | BD-016, BD-011 | M1 GATE-FA-01 restart/recovery controls; nonempty held fold sample matches FA exactly; `NotBookedInFA` |
+| BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥18/20 in each of three sessions, all critical tasks and zero boundary breaches |
+| BD-049 | M1 joint cell and obligation admission | BD-006, BD-008, BD-009 | AUTH-01/03 controls; AUTH-02 by stratum for pooled claims, else verified disjoint or parent lane |
+| BD-050 | M1 monitor qualification | BD-020 | GATE-FCST-02 reserved lifetime calibration and registered blocks; descriptive on failure |
+| BD-051 | M1 public identity and world controls | BD-019, BD-021, BD-036 | GATE-TWIN-02 recall and reviewed links; M1-stage GATE-TWIN-07 controls |
 | BD-044 | M1 milestone bundle | BD-025 … BD-043 | every M1 gate `Pass` under independent rerun |
 | BD-045 | M2 epic: twin, FA-1/FA-2 full, Commercial bounds, authority, MCP, T1 promotion, DecisionCard | BD-044 | split into beads at M1 exit from WP-20 … WP-24 |
```

### R1-cod_4-04 Route later admissions to their evidence and preserve the narrower releases

P6A §39.7 and P3C §25.8 both require two tenant-approved held closes in M2–M3, before M4 book admission
(ADJ-X7-8). WP-26 covers only physical metrology and WP-27 can bypass WP-26 altogether. Conversely, making
the synthetic company tier wait for a tenant grant would erase the ruled fold fallback. Keep the synthetic
company receipt and the FA posted-money admission separately addressable, with tenant-accounting evidence
an explicit dependency of the latter. P3C §23.8 already needs a minimum obligation pack in M1; M3 adds further
packs. P3A §16.8 places FA-3 promotion against T0 baselines at M3. A failed FA-1 Whiten promotion at M2 does
not disprove FA-3 wash water closure. DFW tabular qualification is distinct from the pending transfer and
DFW decision cohort (P4 §§29–31, ADJ-X6-5). Section 32 admits only a bounded experimental M3 forecast cohort
and holds Franchise score promotion under its terminal-mark kill.

P01/§45 advertise full FA-1/2 at M2. Preserve that target (ADJ-X2-6), and name which surfaces support it. In
particular, the FA-1 manufactured-sand path needs a T0 qualified recipe and closed water/fines constraints
inside the M2 plant module before claiming that configuration. Keep the dynamic pond/wash crate at M3. For
FA-2, bridge the yard's custody transfers to scoped simulated costs at M2, with book status decided at M4.
A single staged epic handoff can enumerate these receipts without inventing later study sizes.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -15,7 +15,7 @@
 | M0 | 3 | a core that refuses correctly, and clocks that started | `xtask`, `fquarry-wire`, `-core`, `-ledger`, `-runtime`, `-sealer`, `-verify`, `-cli`; ingest `fquarry-mirror`, `fquarry-ingest`; dev-only `fquarry-oracles` | stable toolchain and scope; sealer replay and denied-read proof under its own OS user; known-answer batteries incl. KAT-16 at the FA pin; PX 0/20; week-1 mirror; Day-1 forecast tape; envelope and exit-code fixtures | any simulation of a quarry |
 | M1 | 6 | the wedge: one signed end-to-end trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main crates) | the trace Tally → T0 slate LP → load reservation → dispatch → receipt → verifier (ADJ-X2-1); Dispatch and Campaign seasons; PX 0/59; baseline discrimination; fresh-agent gate; FA bridge spike | that any policy is better than the baselines in reality |
-| M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | FA-1 and FA-2 full; tabular FA-5 (DFW); Commercial season with pricing bounds; Shadow read-only connectors; T1 promotions behind the ≤ 1/100 gate; MCP projection parity | market power; site-level public estimates as fact |
-| M3 | 18 | water, space and the first shadow | `fquarry-wash`, `fquarry-tui` | FA-3 wash plant with water closure; spatial FA-5; obligation packs; first physical shadow claim if a tenant grant exists (else KILL-PROG-SHADOW) | improvement on slow levers |
-| M4 | 24 | the company | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | FA-4 company tier; FA book of record; capital and M&A DecisionCards; delegated authority end to end (GATE-AUTH-06) | investment, tax, legal or reserve advice |
+| M2 | 12 | bounded FA-1/2 and tabular DFW | §S9 M2 unlocks | Full-scope FA-1/2 and tabular FA-5 acceptance targets; Commercial, Shadow connector, MCP and DecisionCard paths on their gates; conditional FA-1 T1 and wear promotion | market power or empirical site estimates from public data |
+| M3 | 18 | FA-3, spatial DFW and eligible Shadow | §S9 M3 unlocks | FA-3 water closure and spatial FA-5 targets, expanded obligation packs and read-only TUI; conditional physical Shadow and two-period accounting tie-out; exploratory forecast cohort | validated slow-lever skill |
+| M4 | 24 | company tier | §S9 M4 unlocks | FA-4 and capital/M&A cards; GATE-AUTH-06; separate receipt-backed FA book admission after §39.7 pipeline; otherwise signed workpapers and simulated company only | investment, tax, legal or reserve advice |
 
 ### 45.3 Gates by milestone
@@ -31,8 +31,8 @@
 |---|---|---|---|
 | M0 | OPEN-LIC-1, OPEN-NAME-1 | owner | no Restricted-Party-hosted evaluation; keep `fquarry-` |
-| M1 | continue, narrow (KILL-WEDGE-DISC) or pivot (KILL-GYM-7) | GATE-GYM-01/02 verdicts | narrow the wedge to the H-B5-C micro-wedge |
-| M2 | counsel review (OPEN-PROG-1); unlock M2 crates | GATE-WALL-01, GATE-MKT-01 | pricing stays Sim-only |
-| M3 | tenant (OPEN-PROG-2); KILL-PROG-INVERSION check | shadow designs and information trajectories | Replay-only claims; slow levers stay card context |
-| M4 | FA book of record; company tier | GATE-VERIFY-03 history, GATE-AUTH-06 | `NotBookedInFA` workpapers |
+| M1 | Continue or narrow the wedge under KILL-WEDGE-DISC | GATE-GYM-01/02 and §32.10 triggers | Reconciliation and assurance after failed bounded redesign |
+| M2 | Admit M2 capabilities; counsel disposition | each capability's own gates, OPEN-PROG-1 and GATE-WALL-01 | Pricing stays Sim-only while counsel review is open |
+| M3 | Tenant and operating-path decisions | controlled grant, §24 metrology, GATE-ACCT-02, KILL-PROG-INVERSION and §32.10 | Qualified Replay/public support and the pre-named workbench when KILL-GYM-7 fires |
+| M4 | Company and FA book admissions | GATE-AUTH-06 and the §39.7 pin, spike, tenant close and release receipts | Signed outbox and `NotBookedInFA` workpapers |
 
 ## 46. Work packages
@@ -68,12 +68,12 @@
 | WP-18 | FA bridge spike: subprocess fixtures, `PostSlot` grant tuple, in-gym fold `NotBookedInFA` | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-VERIFY-03 (FA set) | M1 |
 | WP-19 | fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01 | M1 |
-| WP-20 | twin spine and DFW tabular FA-5; geo only with a qualified use | `fquarry-twin`, `fquarry-geo` | WP-08, WP-15 | GATE-TWIN-02 … -05 | M2 |
-| WP-21 | FA-1 and FA-2 full; rail-yard logistics; Commercial season with bounds | `fquarry-logistics`, `fquarry-market::commercial` | WP-16, WP-20 | GATE-MKT-01, -02, GATE-LOGI-01, -02 | M2 |
-| WP-22 | authority, field connectors (read-only), MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-07, WP-17 | GATE-AUTH-05, GATE-SURF-01, GATE-AGENT-01 | M2 |
-| WP-23 | T1 promotion (Whiten, screens) behind the ≤ 1/100 gate | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16 | GATE-PLANT-02, -03 | M2 |
-| WP-24 | unified DecisionCard; exact-Bayes EVSI; flip margins | `fquarry-decide` | WP-16, WP-18 | §27 gates | M2 |
-| WP-25 | FA-3 wash plant and water closure; spatial FA-5; obligation packs; TUI | `fquarry-wash`, `fquarry-twin`, `fquarry-tui` | WP-20, WP-22, WP-23 | GATE-TWIN-06, §16 and §23 gates | M3 |
-| WP-26 | first physical shadow claim (tenant-gated) | `fquarry-field`, `fquarry-tally` | WP-13, WP-22 | shadow gates (§24) | M3 |
-| WP-27 | FA-4 company tier: capital and M&A cards, FA book of record, accounting and tax pack | `fquarry-capital`, `fquarry-fa-bridge` | WP-18, WP-21, WP-24 | GATE-AUTH-06, §25–§27 gates | M4 |
+| WP-20 | DFW tabular FA-5 and publisher reconciliation; qualified geo only | `fquarry-twin`, conditional `fquarry-geo` | WP-08, WP-15, WP-29 | GATE-TWIN-03/05 and M2-stage TWIN-07; TWIN-04 transfer and TWIN-DEC-01 decision promotion separately | M2 |
+| WP-21 | FA-1/2 acceptance; Commercial, rail/yard, bounded wash recipe, model internal transfers and elimination | `fquarry-logistics`, market/plant/gym/runtime | WP-16, WP-18, WP-20, WP-24; WP-23 by admitted feature | GATE-MKT-01/02 (applicable stages), LOGI-01/02, MAINT-02 if promoted; separate FA-1/2 receipts | M2 |
+| WP-22 | authz split, field read-only admission and MCP projection | `fquarry-authz`, field/MCP | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (deployed paths), GATE-AGENT-01 | M2 |
+| WP-23 | Optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); retain T0/feasible envelope if withheld | M2 |
+| WP-24 | Unified DecisionCard, exact-Bayes EVSI and flip margins | `fquarry-decide` | WP-16, WP-18; M1 pilot GATE-DEC-01 | §27 schema/authority and pilot receipts through the M2 surface | M2 |
+| WP-25 | FA-3 wash/pond, spatial FA-5, added obligations, read-only TUI, exploratory study | `fquarry-wash`, twin/core/TUI/gym | WP-14, WP-20, WP-22; only applicable admitted features of WP-23 | GATE-TWIN-06, PLANT-03 (FA-3 promotion), AUTH-03 (new packs), SURF-01/02 (admitted TUI), FCST-04 (exploratory), DEP-02 (optional overlay) | M3 |
+| WP-26 | Tenant-gated physical Shadow claim and held two-period close | `fquarry-field`, tally and runtime FA module | WP-13, WP-18, WP-22; approved tenant cuts | §24 physical claim controls; GATE-ACCT-02 (2/2 separately held closes) | M2–M3 |
+| WP-27 | FA-4 capital/company receipt; distinct book admission | `fquarry-capital`, FA bridge and accounting pack | WP-18, WP-21, WP-24; WP-26 accounting receipt for book admission | CAP-02, AUTH-06, §39.7 release receipts plus prior FA/ACCT stages; workpapers fallback | M4 |
 
 ### 46.3 Critical path
@@ -135,7 +135,7 @@
 | BD-043 | fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of 3 fresh sessions |
 | BD-044 | M1 milestone bundle | BD-025 … BD-043 | every M1 gate `Pass` under independent rerun |
-| BD-045 | M2 epic: twin, FA-1/FA-2 full, Commercial bounds, authority, MCP, T1 promotion, DecisionCard | BD-044 | split into beads at M1 exit from WP-20 … WP-24 |
-| BD-046 | M3 epic: FA-3 wash, spatial FA-5, obligations, TUI, shadow claim | BD-045 | split at M2 exit from WP-25, WP-26 |
-| BD-047 | M4 epic: company tier, FA book of record, capital and M&A | BD-046 | split at M3 exit from WP-27 |
+| BD-045 | M2 epic: tabular FA-5, FA-1/2, Commercial, field, MCP and DecisionCards | BD-044 | Split WP-20–WP-24 and eligible WP-26 into stage beads with separately scoped admissions (§45) |
+| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI and conditional Shadow evidence | BD-045 | Split WP-25 and WP-26; retain separate physical and two-period accounting receipts or their pending dispositions |
+| BD-047 | M4 epic: company, capital and scoped FA book admission | BD-046 | Split WP-27 and close only admitted stages; require WP-26's two-period receipt for posted-book scope |
 
 M2–M4 stay epics on purpose. Their bead split depends on M1 measurements (runtime, power, compute). Splitting them
```
```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -368,9 +368,9 @@
 | Flagship | Scope | Decisions it must support | First full milestone |
 |---|---|---|---|
-| FA-1 metro-fringe hard-rock quarry | one truck-served limestone or granite quarry, ≈ 1–3 Mst/yr, three-stage plant, manufactured-sand wash, rivals within 15–40 mi, DOT-approved sources, scale house, contract haulers, 20-year reserve, pending expansion permit | settings and campaigns, mix, stockpiles, quotes and increases, dispatch, maintenance, stripping, the expansion permit | M2 |
-| FA-2 regional network with a rail yard | several sources plus a rail-served yard into a deficit metro 100–200 mi away; unit trains, yard inventory, catchment boundary, internal transfers to owned ready-mix and asphalt | network sourcing, yard inventory, rail terms, transfer pricing and elimination | M2 |
+| FA-1 metro-fringe hard-rock quarry | Truck-served hard-rock quarry, three-stage plant, manufactured-sand path, approvals, scale/haul, reserves and expansion permit | Campaign, inventory, dispatch, maintenance, stripping, permit constraints and commercial bounds. An admitted wet recipe has separate water/fines closure. | M2 acceptance target |
+| FA-2 regional network with a rail yard | Several sources and a rail-served yard in a deficit metro; unit trains, yard inventory and owned downstream customers | Network sourcing, yard inventory, rail terms and internal legs through simulated settlement and elimination. Book admission follows §39. | M2 acceptance target |
 | FA-3 sand-and-gravel wash plant | glacial or alluvial pit, variable gradation, wash water, fines ponds, reclamation, seasonal northern operation | wash settings, pond headroom, seasonal stock build, concrete-sand qualification | M3 |
 | FA-4 aggregates company | multi-region company with M&A, permitting, capital allocation, financing, vertical integration, accounting and tax, S-K 1300, competition-law constraints | capital and deal comparisons, consolidated books, delegated authority | M4 |
-| FA-5 metro market twin | every qualified source serving one metro (DFW first), demand cells, qualified reach, multimodal lanes, balance and bounds | who can serve what, where the balance binds, which observation would resolve a decision | tabular M2, spatial M3 |
+| FA-5 metro market twin | Frozen DFW candidate roster with eligible, unresolved and omitted coverage disclosed | Qualified reach, demand cells, multimodal balance and bounds at admitted support | M2 tabular; M3 spatial, each contingent |
 
 Promotion to a flagship milestone is evidence-contingent, not date-guaranteed (ADJ-X2-6): each flagship enters
```

### R1-cod_4-05 Verify against a definition independent of the producer

§40 trusts the producer's command vector, claimed identity and declared step list. Omitting a control and hashing
the shorter bundle defeats this contract, even under a second account. Hashing a canonical encoding including
bundle_id is circular. §13.7 and ADJ-X8-3 require an independent expected roster and terminal position. Bind those
to §34.7's separate trust root along with allowed entry points, typed arguments and authenticated principals.
Compare outputs by the declared determinism class (§13), accounting for volatile diagnostics and sealed receipts.
The verifier can check a scoped attestation and invoke authorized replay without getting access to truth.

The public-source-or-sealed fixture rule also excludes the deterministic protocol fixtures actually required in
§§12, 32–34 and 47. Use independent expected values and proof-scope labels. Match the commands to §§32 and 34.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -9,11 +9,8 @@
 Base facts that shaped the doctrine:
 
-- FACT. During planning, cross-examination and recomputation found five arithmetic or protocol errors that would
-  have changed gates: the DOT-lane volume, a market sign test, the bridge formula, the `0/72 × 2` promotion gate, and
-  the FA grant-tuple and lost-ack traps (Appendix A; `planning/brenner/analyses/ADJ_lead_X1-X8.md`). Authors who
-  checked their own work missed all five.
-- FACT. The existing `franken_accounting/target/debug/fa` was built from a working tree that differs from the pin
-  `455fd0fd` (`git -C ../franken_accounting status --short` lists 36 changed paths, 2026-11-28). A test against an
-  unpinned build is a test of something else (ADJ-X7, §11).
+- FACT. Refuters expose errors in clustered volume, market sign tests, bridge-table arithmetic, promotion power
+  and recovery of FA postings (App. A and §41.3).
+- FACT. The FA observations used for KAT-16 came from a working-tree binary (ADJ-X7-1). Qualification at
+  `455fd0fd` requires an independently witnessed build of that pin (§39).
 - FACT. The build host has 36 logical CPUs, 12 performance + 24 efficiency (`sysctl`, 2026-11-28), shared with other
   agents. Verification budgets are stated for that host (ADJ-X5-5).
@@ -34,8 +31,9 @@
 ### 40.3 Decisions
 
-- **ADR-VERIFY-01 — independent rerun.** A gate verdict is the output of `fquarry-verify` run on a bundle: inputs by
-  digest, the exact commands, outputs by digest and the step log. It runs as a different OS user from the producer;
-  from M2 it also runs on a clean checkout. *Why:* the five planning errors above were caught only by someone other
-  than the author. Rerunning is cheap next to a wrong gate that unlocks a crate or promotes a policy.
+- **ADR-VERIFY-01 — independent rerun.** A verifier-owned trust root (§34.7) binds the registered stage, scope,
+  expected roster, terminal position, comparison rule, runner digest and allowed typed argv. Verify the
+  authenticated principals, witness chronology and coverage. Run only the registered entry point under a
+  different OS user with scoped rights; from M2 use a clean checkout. The sealer returns scoped attestations
+  without releasing truth (§32). *Why:* a valid payload can omit a required case or change the declared runner.
 - **ADR-VERIFY-02 — operating characteristics on every threshold.** Every pass/fail rule is published with its
   probability of passing at a stated acceptable rate and at a stated unacceptable rate, computed by a committed
@@ -45,8 +43,8 @@
   only on builds of the pinned commits, with the binary digest recorded in the bundle. Anything else is exploration,
   labelled `UNPINNED`, and never counts toward a gate. *Why:* the FA working tree already differs from its pin.
-- **ADR-VERIFY-04 — source-derived fixtures.** Every fixture used toward a real gate comes either from a pinned
-  public source (digest in `registries/sources.toml`) or from a sealed generator with a declared misspecification
-  family. Stand-ins are labelled and cannot count (ANTI-4). *Why:* a fixture shaped by the implementer encodes the
-  implementer's beliefs.
+- **ADR-VERIFY-04 — fixtures carry their proof scope.** Registered deterministic controls with independent
+  expected values prove the named contract. Sealed draws name their generator and family. Empirical gates
+  use eligible pinned public bytes or approved held tenant data. ANTI-4 excludes stand-ins from empirical
+  denominators. *Why:* an invented outcome can prove a parser property while leaving field performance unresolved.
 - **ADR-VERIFY-05 — logged end-to-end scripts.** Every e2e script writes one JSONL record per step: `run_id`,
   `step`, `world`, `command`, argv digest, exit code, refusal code, duration in ms, and output digests. The log is part
@@ -71,5 +69,5 @@
 Each layer catches a different kind of error. V2 catches wrong formulas. V3 catches wrong reasoning that still gets
 the known answers right. V4 catches the formula and the implementation agreeing with each other while both are wrong.
-V5 checks that the gym can be cheated only where the planted exploits say it can. V8 catches the producer.
+V5 tests registered failure paths, denominators and positive controls. V8 independently verifies coverage.
 
 ### 40.5 Types and interfaces
@@ -79,11 +77,13 @@
 ```rust
 pub struct VerifyBundle {
-    pub bundle_id: Digest,            // BLAKE3 over the canonical bundle bytes
-    pub gate: GateId,                 // e.g. GATE-GYM-03
-    pub pins: PinSet,                 // toolchain, suite, FrankenSim, FA commit + binary digests
-    pub inputs: Vec<PinnedInput>,     // source digests or sealed-generator handles
-    pub steps: Vec<StepRecord>,       // one per declared step, from the JSONL log
+    pub bundle_id: Digest,            // BLAKE3 over versioned canonical payload excluding id and signature
+    pub gate: GateId,
+    pub registered_stage: Digest,     // verifier resolves scope, roster, comparison rule and runner
+    pub coverage_witness: Digest,     // independent expected roster, time bounds, signed terminal position
+    pub pins: PinSet,
+    pub inputs: Vec<PinnedInput>,     // source digests or scoped sealed handles
+    pub steps: Vec<StepRecord>,       // checked against independently registered roster
     pub outputs: Vec<OutputDigest>,
-    pub producer: PrincipalId,        // must differ from the verifying principal
+    pub producer: PrincipalId,        // authenticated signature over bundle_id and purpose
 }
 
@@ -106,5 +106,6 @@
 
 - **INV-VERIFY-1.** No gate verdict is issued by the principal that produced the bundle.
-- **INV-VERIFY-2.** A bundle missing any declared step record is `Fail`, never partial credit.
+- **INV-VERIFY-2.** A missing, duplicate, extra or wrong-cut step fails the claimed run's coverage. An independently
+  witnessed information shortfall has a distinct `Pending` disposition (exit 4).
 - **INV-VERIFY-3.** Every threshold in the gate register has an `OperatingCharacteristic` with a committed script.
 - **INV-VERIFY-4.** Conformance verdicts against sibling repositories come only from pinned builds.
@@ -133,11 +134,9 @@
 | Verb | What the agent gets | Exit |
 |---|---|---|
-| `fquarry verify <bundle>` | verdict, operating characteristic, first failure, `next_actions` | 0 pass · 8 fail · 4 pending · 5 I/O |
-| `fquarry gate show <GATE-ID>` | measurand, threshold, OC, inputs, milestone, fallback kill | 0 |
-| `fquarry gate status --milestone M1` | every gate for the milestone with its latest verdict and bundle id | 0 · 4 if any pending |
-| `fquarry bundle explain <bundle>` | the step log as a table, with missing steps highlighted | 0 · 8 |
-
-Agents may run verification in any world (Sim, Replay, Shadow). They may not write a verdict, re-label a claim or edit
-a bundle. Each refusal names the command that would legitimately produce the missing evidence.
+| `fquarry-verify bundle --trust <root-ref> <bundle>` | Coverage, discrepancy and scoped attestation | 0 pass · 4 pending · 5 I/O · 7 denied · 8 invalid/failed proof |
+| `fquarry gym verify --receipt <ref>` | Authorized receipt and commitments (§32) | §12 envelope and refusal map |
+
+Agents inspect receipts within the applicable world and grants (§§32–34). Sealed or tenant reruns use an
+independently authorized principal and the admitted boundary. Refusals give a scoped authorized `next_actions` item.
 
 ### 40.9 Known answers and planted exploits
@@ -162,6 +161,8 @@
 ### 41.2 Cross-cutting gates
 
-- **GATE-VERIFY-01 (M0, every milestone).** Rerunning `fquarry-verify` as a different OS user reproduces the
-  verdict and output digests of every gate claimed for the milestone. On any mismatch the milestone is unmet.
+- **GATE-VERIFY-01 (M0, every milestone).** Verify scope and each claimed stage receipt using exact canonical
+  digests for portable-exact outputs, registered rules for tolerance/native comparisons (§13) and authorized
+  sealer attestations. Reject omitted, reordered, duplicate and wrong-cut steps, an unregistered runner and a
+  substituted principal. A mismatch invalidates the affected receipt.
 - **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate row without an operating
   characteristic or a cited probe script, and no FACT without an anchor (E###, `path:line@commit`, command or dated
@@ -306,5 +307,5 @@
 ADR-VERIFY-05 | e2e scripts log one JSONL record per step; incomplete log fails the bundle | §40.3
 INV-VERIFY-1 | no verdict issued by the producing principal | §40.6
-INV-VERIFY-2 | missing step record means Fail, never partial | §40.6
+INV-VERIFY-2 | compare claimed gate runs to the independently registered coverage roster | §40.6
 INV-VERIFY-3 | every threshold has an operating characteristic with committed script | §40.6
 INV-VERIFY-4 | sibling conformance verdicts only from pinned builds | §40.6
```

### R1-cod_4-06 Use the registered statistical unit and request index

§32.9 gives GATE-GYM-03 a per-case denominator and positive/foil controls. A heterogeneous battery cannot estimate
a population escape rate. The current OC struct cannot represent a deterministic roster, nested usability
criteria (§34.8), clustered paired power or an intersection of required stresses. ADJ-X3-1 allocates alpha by
request, with 5–7 required stresses inside M1 requests. In the intersection-union test each required component
uses that request's level. Joint power and CAL reruns have their own registered arithmetic. The original table
squares probabilities without naming independent panels.

Independent Python matches .1391083 and .0495076 for 20 and 59 independent draws, plant joint probabilities
.8284234 and .0013750 under independence, and 339.69 versus 341.82 effective DOT items at 46 versus 47/month.
At 250 loads/day, the design effect applied to 238 loads yields 12.8044/48.3616 days. For 197 loads it yields
10.5986/40.0304. §40 should identify which alpha and tail generated each, and label them sensitivities.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -26,6 +26,6 @@
 | Independent rerun by `fquarry-verify` from a pinned bundle | ADOPTED | the only source of a gate verdict (ADR-VERIFY-01) |
 | Fixed-count gates published without operating characteristics | KILL | `0/72 × 2` would kill a 99 %-accurate rule 76.5 % of the time (ADJ-X5-2) |
-| Zero-failure batteries sized by the one-sided bound | ADOPTED | PX and KA batteries (ADJ-X3-4) |
-| Sequential one-sided α spending, α_i = 0.05/[i(i+1)] | ADOPTED | stress families, k ≤ 5–7 (ADJ-X3-1) |
+| Fixed regression rosters and representative zero-failure draws | ADOPTED | Deterministic KA coverage and distinct per-case PX stages (ADJ-X3-4) |
+| One-sided α spending by request, α_i = 0.05/[i(i+1)] | ADOPTED | Joint power across up to 5–7 required stresses in an M1 request (ADJ-X3-1) |
 | Registered e-process | ADOPTED as an alternative | promotion monitoring with continuous looks (ADJ-X5-2) |
 | Mainstream tools (HiGHS, GDAL, mining crates, FA) | ADOPTED as oracles only | oracle closure (ADJ-P-2; H-B1-E stays killed) |
@@ -38,8 +38,8 @@
   from M2 it also runs on a clean checkout. *Why:* the five planning errors above were caught only by someone other
   than the author. Rerunning is cheap next to a wrong gate that unlocks a crate or promotes a policy.
-- **ADR-VERIFY-02 — operating characteristics on every threshold.** Every pass/fail rule is published with its
-  probability of passing at a stated acceptable rate and at a stated unacceptable rate, computed by a committed
-  script. *Why:* a threshold without an operating characteristic hides its own error rates; the `0/72 × 2` gate
-  looked strict yet mostly measured luck.
+- **ADR-VERIFY-02 — register the gate design.** A statistical gate names sampling unit, dependence, hypotheses,
+  tail, threshold, allocated error and pass probabilities at stated alternatives via a pinned calculation.
+  A deterministic gate names its complete expected roster and mutated controls.
+  *Why:* a fixed-battery count and a rate estimated from draws justify different decisions.
 - **ADR-VERIFY-03 — pin builds.** Conformance against sibling suite crates, FrankenSim and franken_accounting runs
   only on builds of the pinned commits, with the binary digest recorded in the bundle. Anything else is exploration,
@@ -95,9 +95,7 @@
 }
 
-pub struct OperatingCharacteristic {
-    pub n: u32, pub max_failures: u32,
-    pub good_rate: Ratio, pub p_pass_at_good: Ratio,
-    pub bad_rate: Ratio,  pub p_pass_at_bad: Ratio,
-    pub script: PathDigest,           // committed script that computed both probabilities
+pub enum OperatingCharacteristic {
+    Deterministic { expected_roster: Digest },
+    Statistical { registered_design: Digest, power_calculation: PathDigest },
 }
 ```
@@ -107,5 +105,5 @@
 - **INV-VERIFY-1.** No gate verdict is issued by the principal that produced the bundle.
 - **INV-VERIFY-2.** A bundle missing any declared step record is `Fail`, never partial credit.
-- **INV-VERIFY-3.** Every threshold in the gate register has an `OperatingCharacteristic` with a committed script.
+- **INV-VERIFY-3.** Every gate stage has a pinned deterministic roster or statistical design and calculation.
 - **INV-VERIFY-4.** Conformance verdicts against sibling repositories come only from pinned builds.
 - **INV-VERIFY-5.** A verdict never raises a claim's label above its evidence support (INV-P10).
@@ -116,14 +114,15 @@
 and will be re-homed under `tools/oc/`):
 
-- **Zero-failure batteries.** With 0 failures in n independent cases, the one-sided 95 % upper bound on the failure
-  rate is 1 − 0.05^(1/n): n = 20 → 13.91 %; 59 → 4.95 %; 72 → 4.08 %; 100 → 2.95 %; 299 → 1.00 %. The PX battery uses
-  0/20 at M0 (it proves the harness works) and 0/59 from M1 (≤ 5 % residual exploit rate) (ADJ-X3-4).
-- **Small-failure gates.** "≤ 1 miss in 100 per archetype" passes a 0.5 %-miss rule with P = 0.910 per archetype
-  (0.828 for two jointly). It passes a 5 %-miss rule with P = 0.037 (0.0014 jointly) (ADJ-X5-2).
-- **α spending.** For stress i = 1…k the one-sided level is α_i = 0.05/[i(i+1)]: 0.025, 0.00833, 0.00417, 0.0025,
-  0.00167, 0.00119, 0.00089. The sum is 0.05·k/(k+1): 0.0417 at k = 5 and 0.0438 at k = 7. The sequence is
-  registered before any look (ADJ-X3-1).
-- **Clustered designs.** The effective sample is N/[1 + (m − 1)ρ]. Twenty-four months of 47 items per month at
-  ρ = .05 give 1,128/3.30 = 341.8, which is why the DOT lane needs ≥ 47 qualifying items per month (ADJ-P-6).
+- **Zero-failure batteries.** In n independent representative draws for one case, the one-sided 95 % upper bound
+  is 1 − 0.05^(1/n). This is 13.91 % at n = 20 and 4.95 % at n = 59. M0 reports 0/20 as regression coverage.
+  M1+ reports 0/59 per applicable PX case with positive controls and foil dispositions (§32.9, ADJ-X3-4).
+- **Small-failure gates.** Per archetype, ≤ 1 miss in 100 passes with probability 0.910 at 0.5 % true misses and
+  0.037 at 5 %. For two independent panels, joint probabilities are 0.828 and 0.0014 (ADJ-X5-2).
+- **α spending.** Superiority request i uses α_i = 0.05/[i(i+1)] in its intersection-union decision across
+  required stresses. Size joint power and caps at that request index. K requests spend 0.05 K/(K+1) in total.
+  Calibration reruns draw from the reserved lifetime budget (ADJ-X2-6, ADJ-X3-1).
+- **Clustered designs.** For independent equal clusters of size m and exchangeable within-cluster ICC ρ,
+  N_eff = N/[1 + (m − 1)ρ]. The DOT sensitivity is 1,128/3.30 = 341.8 at 47 items/month for 24 months and ρ=.05.
+  Register the actual grain, dependence and information trajectory under §11 (ADJ-P-6).
 - **Blocks and tails.** Inference runs on day or shared-shock blocks with carryover handling. Each lane registers one
   tail (ADJ-P-7). A design whose information trajectory has not reached its target reports `Pending`.
@@ -164,7 +163,6 @@
 - **GATE-VERIFY-01 (M0, every milestone).** Rerunning `fquarry-verify` as a different OS user reproduces the
   verdict and output digests of every gate claimed for the milestone. On any mismatch the milestone is unmet.
-- **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate row without an operating
-  characteristic or a cited probe script, and no FACT without an anchor (E###, `path:line@commit`, command or dated
-  URL).
+- **GATE-VERIFY-02 (before M0 and at each milestone).** Lint every stage for its deterministic roster or
+  statistical design and calculation, and every FACT for its E###, `path:line@commit`, command or dated URL.
 - **GATE-VERIFY-03 (M0).** The suite, FrankenSim and FA conformance fixtures pass on builds of the pinned commits,
   with binary digests in the bundle. For FA these are the KAT-16 positive and negatives listed in §41.3 (ADJ-X7-1).
@@ -174,12 +172,12 @@
 | Threshold | Arithmetic | Result | Anchor |
 |---|---|---|---|
-| PX battery, M0 | 1 − 0.05^(1/20) | ≤ 13.91 % exploit rate at 95 % | ADJ-X3-4 |
-| PX battery, M1+ | 1 − 0.05^(1/59) | ≤ 4.95 % | ADJ-X3-4 |
+| PX battery, M0 | 1 − 0.05^(1/20) | 13.91 % per case under independent representative sampling; M0 is regression | ADJ-X3-4 |
+| PX battery, M1+ | 1 − 0.05^(1/59) | 4.95 % upper bound per case under qualified sampling | ADJ-X3-4 |
 | Plant promotion per archetype | P(X ≤ 1 \| n = 100, p) | 0.910 at p = .005; 0.736 at .01; 0.403 at .02; 0.037 at .05 | ADJ-X5-2 |
-| Same, two archetypes jointly | square of the above | 0.828; 0.541; 0.163; 0.0014 | ADJ-X5-2 |
-| Rejected `0/72 × 2` | (1 − p)^144 | joint pass 0.486 at .005; 0.235 at .01 | ADJ-X5-2 |
-| Stress α sequence | 0.05/[i(i+1)], Σ = 0.05·k/(k+1) | 0.0417 (k = 5); 0.0438 (k = 7) | ADJ-X3-1 |
+| Same, two independent panels | product of the two probabilities | 0.828; 0.541; 0.163; 0.0014 at the listed rates | ADJ-X5-2 |
+| Rejected `0/72 × 2` | (1 − p)^144 for independent draws | joint pass 0.486 at .005; 0.235 at .01 | ADJ-X5-2 |
+| Request α sequence | 0.05/[i(i+1)], Σ through K = 0.05 K/(K+1) | 0.025 at request 1; 0.000455 at request 10 | ADJ-X2-6, ADJ-X3-1 |
 | DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
-| FA-1 dispatch pilot | registered design | 12.80 / 48.36 shipping days at ICC .05 / .20 | ADJ-P-7 |
+| FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective (two-sided .025): 12.80/48.36 days at ICC .05/.20; 197 effective (one-sided .025): 10.60/40.03 days | ADJ-P-7 |
 | KAT-16 external subledger | 65 + 73 r bytes ≤ 8,192 | r = 111 → 8,168 B accepted; 112 → 8,241 refused | ADJ-X7-1 |
 | KAT-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
```
```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -72,8 +72,10 @@
 ### D.8 Statistics for gates
 
-- Zero failures in n: the one-sided 95 % upper bound is 1 − 0.05^(1/n).
-- Binomial operating characteristic: P(X ≤ c | n, p) = Σ_{i ≤ c} C(n, i) pⁱ (1 − p)^(n − i).
-- α spending: α_i = 0.05/[i(i + 1)], with Σ_{i ≤ k} α_i = 0.05 k/(k + 1).
-- Clustered effective sample size: N / [1 + (m − 1) ρ].
-- Paired block designs: inference on day or shared-shock blocks, with variance from block differences and
-  carryover handled by washout or by modelling it (ADJ-P-7).
+- For n independent Bernoulli draws with failure rate p, P(X ≤ c) = Σ_{i=0}^c C(n,i) pⁱ (1 − p)^(n − i).
+  With zero failures, the one-sided 95 % upper bound is 1 − 0.05^(1/n). Apply by case and draw family.
+- For superiority request i, α_i = 0.05/[i(i+1)]; total through K requests is 0.05 K/(K+1). Requiring every
+  stress to clear is an intersection-union test. Register joint power at the actual index (§32).
+- For independent equal clusters of size m with exchangeable within-cluster ICC ρ, N_eff = N/[1 + (m − 1)ρ].
+  Use the registered block model when those premises fail.
+- Paired block inference uses day or shared-shock differences. Freeze the estimand, tail and carryover model
+  or washout design before observing outcomes (ADJ-P-7).
```

### R1-cod_4-07 Apply each fallback at the point of failure

§42.2 waits for a second FA failure. §39.7 freezes an affected posting path immediately on duplicate effects,
unknown completeness, broken separation of duties or failed conformance. Define GATE-VERIFY-03 as the pin
overlay per reached stage. ADJ-X7-1/8 requires the M0 FA fixture on the pin; the current arithmetic is an expected
byte count alongside measurements on a different worker. Loader failure and upstream refusal need different
fallbacks. P3A §18.8 and P6A §37.7 allow typed local cards or analog fixtures when a pack is unavailable, and
upstream refusal can retain already qualified local packs. Missing tenant evidence by M3 limits the physical
Shadow scope while §§11, 32 and 38 preserve public observations and prospective monitors.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -167,6 +167,7 @@
   characteristic or a cited probe script, and no FACT without an anchor (E###, `path:line@commit`, command or dated
   URL).
-- **GATE-VERIFY-03 (M0).** The suite, FrankenSim and FA conformance fixtures pass on builds of the pinned commits,
-  with binary digests in the bundle. For FA these are the KAT-16 positive and negatives listed in §41.3 (ADJ-X7-1).
+- **GATE-VERIFY-03 (M0 onward).** For each reached sibling conformance stage, record exact pin, features,
+  target and binary digests and pass the registered roster on that build. M0 includes the GATE-FA-01 pin battery
+  (§39.7, ADJ-X7-1). Later stages bind their own admitted consumers (§§35, 37, 39).
 
 ### 41.3 Arithmetic compendium
@@ -182,5 +183,5 @@
 | DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
 | FA-1 dispatch pilot | registered design | 12.80 / 48.36 shipping days at ICC .05 / .20 | ADJ-P-7 |
-| KAT-16 external subledger | 65 + 73 r bytes ≤ 8,192 | r = 111 → 8,168 B accepted; 112 → 8,241 refused | ADJ-X7-1 |
+| KAT-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | 111 → 8,168 B; 112 → 8,241 B; measure bytes and outcomes at the pin (§39.7) | ADJ-X7-1 |
 | KAT-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
 | Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
@@ -204,17 +205,17 @@
 ### 42.2 Program kills
 
-- **KILL-PROG-SHADOW.** *Fires when* no tenant has granted read-only exports for a first physical shadow claim by
-  the end of M3 (BET-7; OPEN-AUTH-2). *Fallback:* all real-world performance claims are withdrawn. The product stays
-  a Sim/Replay gym, a public-data twin and a decision workbench (KILL-GYM-7). ANTI-1 forbids any improvement claim
-  without shadow evidence.
+- **KILL-PROG-SHADOW.** Invoke §24's KILL-FIELD-1 if the required read-only tenant grant is absent at M3
+  (BET-7). Withhold the tenant-dependent physical claim and unearned operating-improvement claims. Keep qualified
+  Sim/Replay, public observations and registered public monitors at their existing ceilings. Apply KILL-GYM-7 on
+  its own triggers (§32.10).
 - **KILL-PROG-LIC.** *Fires when* OPEN-LIC-1 is unresolved or answered "no" at an evaluation run. *Fallback:* the gym
   evaluates only scripted baselines and agents whose hosting the rider permits (ADJ-P-9; FQUARRY-REF-269). The
   harness, worlds and verification stay unchanged.
-- **KILL-PROG-FA.** *Fires when* GATE-VERIFY-03's FA fixtures fail on the pin build twice. *Fallback:* the
-  pure-Rust in-gym fold plus deterministic workpapers, labelled `NotBookedInFA`. FA book-of-record status waits for
-  an upstream fix through an upstream ask (ADJ-X7-2; H-B8-C).
-- **KILL-PROG-MATDB.** *Fires when* the aggregates pack fails FrankenSim loader parity, or the format owner declines
-  the upstream ask. *Fallback:* the aggdb bundle stays local-first in FrankenSim formats (ADJ-X1-1, the resurrected
-  H-B1-C subcase), and no upstream claim is made.
+- **KILL-PROG-FA.** Invoke KILL-FA-BRIDGE immediately for an implicated posting or release path (§39.7). Keep the
+  signed outbox, last verified read cut and the gym fold with `NotBookedInFA` workpapers. Re-admit after pin
+  qualification, slot disposition and the later release evidence (§39, ADJ-X7-2/8).
+- **KILL-PROG-MATDB.** If GATE-MATDB-01 fails loader parity, withhold the pack and use eligible typed local cards
+  or fixed analog fixtures (§§18, 37). If only upstream rights or acceptance fail, KILL-QUAL-UPSTREAM retains the
+  independently qualified local pack and withholds upstream distribution (ADJ-X1-1).
 - **KILL-PROG-WALL.** *Fires when* any pricing or market feature would reach Shadow before competition-law counsel
   review (OPEN-PROG-1), or when any wall breach test fails. *Fallback:* pricing stays Sim-only with bounds and
@@ -232,5 +233,5 @@
 | KILL-PROG-SHADOW | BET-7; GOAL-7 becomes Replay-only; Part III "worth $/st" figures stay ranges |
 | KILL-PROG-FA | GOAL-8 to workpapers; the company tier (§27) reports `NotBookedInFA` |
-| KILL-PLANT-PROMOTE | the plant stays T0 slates + H-B2-D feasible sets; FA-3 water closure deferred |
+| KILL-PLANT-PROMOTE | The affected archetype retains T0/feasible envelopes; independently qualified FA-3 water closure keeps its own disposition |
 | KILL-GYM-7 | GOAL-2 to a workbench; no policy promotion claims |
 | KILL-PROG-WALL | §21 pricing to bounds; FA-5 rivals stay frozen synthetic policies |
@@ -312,9 +313,9 @@
 GATE-VERIFY-01 | independent rerun reproduces every milestone gate verdict and digests | §41.2
 GATE-VERIFY-02 | plan lint: every gate has OC or probe, every FACT an anchor | §41.2
-GATE-VERIFY-03 | suite, FrankenSim and FA conformance fixtures pass at pinned builds (KAT-16 set) | §41.2
-KILL-PROG-SHADOW | no tenant export by end of M3 withdraws real-world claims; Sim/Replay workbench remains | §42.2
+GATE-VERIFY-03 | pinned conformance per reached stage; M0 includes the §39.7 FA pin battery | §41.2
+KILL-PROG-SHADOW | missing M3 tenant grant withholds tenant-dependent physical claims | §42.2
 KILL-PROG-LIC | unresolved rider limits evaluation to permitted agents and scripted baselines | §42.2
-KILL-PROG-FA | FA pin fixtures fail twice: in-gym fold + workpapers, NotBookedInFA | §42.2
-KILL-PROG-MATDB | pack parity or upstream refusal keeps aggdb local-first | §42.2
+KILL-PROG-FA | invoke KILL-FA-BRIDGE; signed outbox and NotBookedInFA workpapers | §42.2
+KILL-PROG-MATDB | failed parity withholds pack; upstream refusal retains eligible local pack | §42.2
 KILL-PROG-WALL | pricing near Shadow before counsel or wall breach: Sim-only bounds, projection removed | §42.2
 KILL-PROG-INVERSION | no fast physical lever reaches its information target by M3: slow levers stay card context | §42.2
```

### R1-cod_4-08 Use an audited, internally consistent value basis

P01 §2 reproduces the pre-audit value table. $22.00 minus $10.50 is $11.50 per shipment st, or $23.0M
at 2.0M st/yr (C062–C063). The $6.50–$8.50/st sustaining FCF band needs its own cost and cash assumptions.
The old table describes assumptions as execution percentiles; audited C027–C037 document many unsupported
corners. Use the auditable basis-bearing sensitivities and show why scopes, cash horizons and service regimes
matter before ranking. C046 gives $8.51356/st present value on the 20-year stated basis, conditional on
year-end recurring flows and no reversal of a compared release. C064 limits the proposed Shadow horizons
to planning sensitivities. A read-only export can establish observed performance and measurement validity.
An improvement claim still needs a registered comparative design with support. §1.1's price-ceiling and
long-haul statements similarly promote a conditional model to a general fact (§§20–22).

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -114,8 +114,7 @@
 Three structural facts shape everything below.
 
-1. **Aggregates are heavy and cheap, so markets are local.** Delivered cost rises with each truck mile; the
-   nearest qualified source sets a ceiling on everyone else's price in its catchment. Long-haul supply exists only
-   where rail or water cuts the per-ton-mile cost (FA-2's rail yard into a deficit metro). Market definitions in
-   federal merger cases are local for this reason (MOR_CASE Parts G and I).
+1. **Haul economics make many markets local.** Delivered cost rises with modeled truck distance. At the same use
+   and commercial cut, a qualified alternative with available capacity provides a delivered-cost comparator.
+   Rail or water can expand feasible reach when terminal and dray legs fit (§§20–22; MOR_CASE Parts G and I).
 2. **One crusher setting makes many products at once.** A plant produces a joint slate of sizes, fines and rejects;
    pushing one product pushes the others. The money is in selling the slate, not one SKU (B2, IW-02).
@@ -206,59 +205,51 @@
 vs cash gross, shipped vs produced, and FOB vs delivered are different measurands; the plan never mixes them (§9).
 
-DERIVATION (P01, audit pending; inputs shown there): a central FA-1-type site of 2.0 Mst/yr at ≈ $22/st
-freight-adjusted ASP and ≈ $10.50/st cash cost earns ≈ $11.30/st cash gross profit, ≈ $22.6M/yr; sustaining
-free cash flow before tax ≈ $6.50–$8.50/st. At 10 % and 20 years, $1.00/st/yr of recurring pre-tax cash is worth
-≈ $8.51/st of present value, while a one-time $1.00/st working-capital release is worth $1.00/st: recurring levers
-carry a 6–10× present-value multiplier over one-time ones.
+DERIVATION (synthetic FA-1 planning case, C062–C063). At 2.0 Mst of annual shipments, assumed freight-adjusted
+ASP of $22.00/st less assumed cash cost of $10.50/st gives $11.50 per shipped st and $23.0M/yr cash gross profit.
+The separate sustaining pre-tax FCF sensitivity of $6.50–$8.50/st ($13–$17M/yr) requires an explicit SG&A,
+sustaining capex and working-capital bridge. At 10 % nominal and 20 year-end payments, $1 per annual shipment st
+of recurring cash has $8.51/st present value. A permanent $1/st release at time zero has $1/st PV (C046).
 
 ### 2.2 The levers, ranged
 
-DERIVATION (P01 Table 2; ranges are p50 → p75/p90 execution deltas, not elimination of cost lines; non-double-counting
-rules applied; to be replaced by audited `C###` rows at integration):
-
-| Lever | Clock | FA-1 site, 2 Mst/yr ($/yr) | Large producer, ≈ 225 Mst/yr ($/yr) | Dominant term |
-|---|---|---|---|---|
-| Capital allocation and M&A | Year+ | $0.2–2.1M (capex/debottleneck only) | $90–720M run-rate after 5 years | ROIC spread on multi-billion annual deployment |
-| Pricing discipline and increase realisation | Day/Year | $0.3–6.6M | $60–530M | sustained realisation compounding; asymmetric to local elasticity |
-| Product mix and fines monetisation | Hour/Week | $0.3–5.4M | $50–430M | moving feed from screenings to qualified coarse and washed sand |
-| Plant yield and availability | Hour/Week | $0.2–5.3M | $40–420M | large only when plant-limited; 3–4× smaller when market-limited |
-| Logistics reach via rail/water yards | Quarter/Year | $0 (truck-only) or $1.5–16M with a yard | $60–385M | state FOB spreads net of rail/barge and terminal fixed cost |
-| Stripping and reserve sequencing | Quarter/Year | $0.1–2.3M cash; $1–5M/yr PV-equivalent | $20–180M cash; $110–560M PV-eq. | premature deepening and sterilised qualified benches |
-| Haul and freight | Day/Quarter | $0.2–3.0M | $30–240M | source assignment, legal payload, carrier terms (often pass-through) |
-| Maintenance and wear (direct) | Week/Quarter | $0.1–2.0M | $20–155M | planned vs emergency; liner life |
-| Dispatch and load-out queue | Event/Hour | $0.05–1.35M | $10–110M | minutes × producer-arranged share × carrier capture |
-| Working capital and inventory | Week/Month | $0.1–1.0M carry; one-time $1.4–3.5M | $14–112M carry; one-time $155–400M | one-time release; real leak is unsaleable fines |
-| Energy (diesel + electricity) | Hour/Day | $0.03–0.75M | $6–60M | small share of cost; controllable part < $0.25/st |
-
-Caveats that bind the plan. These ranges are a Fermi decomposition from audited unit economics and assumed execution
-deltas; the ranking of the middle rows depends on the truck-hour rate (at $120/h the queue lever in B4's fixture is
-$864k/yr and outranks a $0.50/st price increase; at $50/h it is $360k, ADJ-X4-4), on whether the plant or the market
-binds (B2), and on local demand response, which public data cannot identify (H-B4-C). The plan therefore never
-states a lever ranking from one rate or one regime; it states the regime in which a ranking holds.
+DESIGN. The audited planning cases below set sensitivity inputs for a synthetic FA-1 site with 2.0 Mst annual
+shipments and an illustrative large producer with 225 Mst. Cash, stock releases and unit contribution
+keep their own time and volume bases. Section 26 compares candidates on a common dated external-cash basis.
+
+| Lever | Basis and conditional sensitivity | Anchor |
+|---|---|---|
+| Capital allocation | $0.30–$1.40M/yr site and $90–$675M/yr large producer at the stated hypothetical return and exposure | C027 |
+| Pricing | $0.60–$4.40M/yr site and $67.5–$495M/yr large producer before any demand, mix or cost response | C028, C040 |
+| Mix and fines | Moving 2–8 percentage points of feed at a $7–$18/st net spread gives $0.14–$1.44 per feed st | C029 |
+| Plant yield and availability | Site sensitivity $1.60–$3.50M/yr plant-limited or $0.30–$0.80M/yr market-limited | C030 |
+| Rail/water reach | $67.5–$360M/yr at 225 Mst with assumed $2–$8/st on 15–20 % of shipments | C031 |
+| Stripping and reserves | Register cash timing and affected recoverable tons before comparing the candidates | C032, E020 |
+| Haul, dispatch and load-out | Use eligible service, elapsed time and actual producer capture. At $50/$120 per truck-hour the B4 queue fixture gives $360k/$864k per year | C033, C035, C045, C067, ADJ-X4-4 |
+| Direct wear and energy | Site scenarios $0.20–$1.30M/yr direct wear and $0.06–$0.50M/yr energy at the stated exposure | C034, C037 |
+| Working capital | $0.678–$1.778 per annual shipment st as a one-time release and $0.061–$0.160/st as its 9 % annual financing equivalent | C036 |
+
+Evaluate candidate gains together on the same shipment and cost basis to catch overlaps among yield, mix, wear,
+availability and haul. Register demand response and corridor-volume coupling before ranking a price change
+against a queue change (C038, C065, ADJ-X4-4).
 
 ### 2.3 The value–measurability inversion
 
-DERIVATION (P01 Table 3, P02, B3, B5): **the levers worth the most are the ones a real-world read-only shadow can
-measure least.**
-
-| Lever | Sealed gym | Real-world shadow (partner read-only exports) | Shadow horizon to a powered claim |
-|---|---|---|---|
-| Dispatch and load-out | high | high for minutes, medium for cash | ≈ 13–49 shipping days at one FA-1 site (ADJ-P-7) |
-| Energy intensity | high | high (meters, fuel tickets) | ≈ 0.4–1.2 site-years |
-| Working capital | high | high for DSO/DIO, medium for stock mass | 1–2 quarters; ≥ 4 survey cycles for stock bias |
-| Product mix and fines | high | medium (counterfactual settings need trials) | 3–12 months of paired campaigns |
-| Plant availability, rare outages | high | low | ≈ 58 site-years for major outages at one site |
-| Pricing (annual lists) | medium–high | low to unmeasurable | 8–33 years at a large producer; > 50 at one site |
-| Stripping and reserves | medium | unmeasurable in 1–3 years | 5–15+ years |
-| Capital allocation and M&A | low–medium | unmeasurable statistically | decades |
+HYPOTHESIS (C064). A read-only Shadow can measure selected fast physical outcomes on a useful decision horizon.
+Whether it can support a paired effect claim depends on the comparator, retained support and information reached.
+
+| Lever | Shadow reads | Requirement for comparative evidence |
+|---|---|---|
+| Dispatch and load-out | Offered-load service, minutes/load and wait shifted outside the gate | 12.80/48.36 shipping days in the two-sided pilot sensitivity at ICC .05/.20; register the actual block design (§41.3, ADJ-P-7) |
+| Energy, mix and routine availability | Meter windows, qualified output, campaigns and downtime | Match feed/rock, calendar and binding constraints; register a physical contrast |
+| Quantity and working capital | Counts, inventory cuts, reconciliation constraints and AR/AP | Specify independent metrology, coverage and calendar; confirm a transfer before claiming a release |
+| Rare outages, price increases, reserves and M&A | Observed histories, costs and dated scenario inputs | Use supported scenario bounds and measured information; causal horizons are [U] until a design qualifies (§24, C064) |
 
 Three design consequences follow and recur throughout the plan.
 
-1. **The gym is the only laboratory for slow levers.** It must be built to score long-horizon policies honestly —
-   terminal marks at net realisable value, reserve and obligation state carried to the end, terminal-mark dominance
-   detected (KILL-FRANCHISE-1) — or it will reward liquidation dressed as skill (§32).
-2. **Real-world claims are confined to fast levers.** The first shadow claims are physical (minutes per load,
-   kWh/st, survey bias), at one site, with a registered design (§24, §33). No real-world claim about pricing,
-   reserves or capital skill is admitted on the plan's horizon (ADJ-P-6).
+1. **The gym exercises slow levers under declared assumptions.** Record reserve, stock, maintenance and obligation
+   continuation on the declared basis. Franchise terminal marks stay DecisionCard context until the registered
+   flip and sensitivity rules qualify scoring (§32, ADJ-X3-5, KILL-FRANCHISE-1).
+2. **First Shadow claims are scoped physical outcomes.** Minutes per load, kWh/st and survey bias each need
+   their own registered cut, comparator and information threshold for a comparative claim (§§24, 33).
 3. **The north-star metrics are layered, not a single score**: (a) hard-requirement breaches (must be zero), (b)
    consolidated cash on the true basis, (c) terminal value at NRV with reserves and obligations, (d) regret against
```

### R1-cod_4-09 Use callable journeys and the actual refusal and fallback contracts

J1 uses nonexistent gym policy freeze and gym confirm forms. J2 omits the feed/regime IDs and conflates
slate evaluation with lot eligibility; J4 and J5 name flags/routes missing from their homes. Use the normal
verbs in P3A §§16–18, P3B §21, P3C §26, P4 §30 and P5 §§32/34 so the first agent can reproduce each journey.
The prototype load envelope in §6.2 confuses the wet weighed truck payload with stock's modeled dry quantity.
P3B §20.3 gives the explicit 25 wet st, 6 % example. The lot and weather bounds should not require public
cross-firm data or introduce a false certification.

The BET-2 fallback calls for T1 by default when the evidence gate fails, which reverses §16.8's actual
kill. BET-1 should stop the affected promotion on a supported reversal or escaped control. BET-3 must allow
the information-backed pending and workbench paths in §31.8. BET-7 cannot demote public observations when
the tenant path misses M3. GOAL-4/8 need the registered IDs. Verification's four verdicts in §40.5 also provide
no PassSelfVerified state; retain the lesson about producer evidence without adding an alias state.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -79,5 +79,5 @@
 class and provenance on its claims; and a fresh agent can use it from `fquarry robot-docs` alone. Anything less is
 "exists", "scaffolded" or "planned", and the plan, the docs and every status report say which. A gate verdict is
-`Pass` only after an independent re-run; `PassSelfVerified` is a distinct state (L5, L13).
+`Pass` only after an independent re-run. Producer checks attach evidence and carry no independent verdict (L5, L13).
 
 ### 0.5 Change control and plan-size discipline
@@ -281,12 +281,12 @@
 | Bet | Statement | Falsifier (kills or narrows it) | Fallback |
 |---|---|---|---|
-| BET-1 | A sealed gym over a misspecification family can rank aggregates policies honestly where a shadow cannot (§2.3) | a planted exploit escapes the battery (0/59 at M1+), or rank reversals across family members exceed the registered tolerance on the KA battery (KILL-GYM-SEAL, KILL-GYM-FAM) | discovery-only gym, no confirmation claims |
-| BET-2 | Support-typed material parcels with joint slates are sufficient state for site decisions at T0; higher fidelity is promoted only on a supported flip (B2) | a consequential decision reversal missed by T0 on the stress battery, or manufactured mass (KILL-PLANT-PROMOTE, INV-P9) | promote the affected lane to T1 by default |
-| BET-3 | Public data bound metro balances and qualified reach tightly enough to be decision-useful for some questions (B6, D-downgraded) | the frozen DFW cohort yields fewer actionable cards than its registered floor (GATE-TWIN-DEC-01) | publish bounds as research only; no decision surface |
+| BET-1 | Sealed gym ranks policies over admitted model families | Failed per-case GATE-GYM-03 or a material reversal in a supported family (KILL-GYM-SEAL, KILL-GYM-FAM) | Withhold affected promotion; scoped discovery or a card with the witness |
+| BET-2 | T0 joint slates and support-typed parcels suffice on their envelope | Held feasibility/rank reversal or failed budget/coverage, §§16–17 | KILL-PLANT-PROMOTE retains T0/empirical feasible sets; refuse the unsupported action and price the distinguishing evidence |
+| BET-3 | Tabular DFW can bound some decisions | GATE-TWIN-DEC-01 errors, inadequate actionable cohort or information shortfall (§31.8) | StructuralMetroWorkbench on KILL-TWIN-4; hold empirical claim pending while its design remains reachable |
 | BET-4 | Consuming asupersync `=0.7.0` for real (one `Cx`, LabRuntime determinism) is cheaper than a home-grown runtime (B1) | INT-AS-001 fails after one fix cycle (KILL-SUB-RUNTIME) | std daemon fallback, recorded as absent integration |
-| BET-5 | An aggregates materials pack in FrankenSim's own formats expands matdb usefully and can be fed upstream (B1, ADJ-X1-1) | the bundle (v3 material + v1 constitutive) cannot be compiled and read back, or the maintainer declines the feeder (GATE-MATDB-01) | local-only aggdb, downstream cards |
-| BET-6 | A fresh agent can run the wedge from `fquarry robot-docs` alone (B7, IW-24) | GATE-AGENT-01 / ROBOT-01 fail after one surface revision (KILL-SURF-ERGO) | narrow the verb set; guided tours |
-| BET-7 | A tenant will grant read-only exports for a first physical shadow claim within the plan horizon (B5 MVC-2) | no tenant grant by M3 (KILL-FIELD-1) | ModelConditional ceiling (L3 max) for all claims |
-| BET-8 | franken_accounting via `fa --json` subprocess is a workable book of record (B8) | FA-01 conformance fails at the pin (KILL-FA-BRIDGE) | signed local outbox and workpapers; no "posted" status |
+| BET-5 | Lawful aggregates packs can expand matdb and feed upstream | GATE-MATDB-01 parity failure or KILL-QUAL-UPSTREAM (§18) | Withhold incompatible packs; use eligible local cards. A qualified local pack stays local if the feeder is declined. |
+| BET-6 | A fresh agent can run the wedge from robot-docs | GATE-ROBOT-01 at M1, GATE-AGENT-01 at M2 (KILL-SURF-ERGO) | Disable an escaped route immediately; narrow and guide after the bounded usability repair |
+| BET-7 | Tenant grants read-only exports for a first physical Shadow claim | No grant by M3 (KILL-FIELD-1) | Scoped Sim/Replay and public workbench at their existing evidence ceilings |
+| BET-8 | Pinned FA subprocess supports receipt-backed book status | GATE-FA-01 posting/protocol failure or missing book admission evidence (§39) | KILL-FA-BRIDGE preserves signed outbox, scoped reads and NotBookedInFA workpapers |
 
 ## 4. Readers, users and worked journeys
@@ -305,25 +305,21 @@
 ### 4.2 Worked journeys (DESIGN; verbs are defined in their home sections)
 
-- **J1 — A fresh agent runs the wedge.** `fquarry robot-docs tour` → `fquarry gym tasks` → `fquarry gym discover
-  --task FA1-dispatch-01` (a discovery world, interactive) → proposes a policy → `fquarry gym policy freeze` →
-  `fquarry gym confirm --policy <digest> --request <spec>` → receives a sealed, scheduled receipt with paired regret
-  against the baseline slate, the hard-requirement record and the α spent. It never sees a confirmation seed (§32).
-- **J2 — A plant agent changes a crusher setting.** In Sim, `fquarry plant evaluate-slate --css 1.25in` returns the
-  joint slate (products, fines, rejects, tph, energy), the active constraints and their duals (for example
-  $1,763.59 per plant-hour when the plant binds in B2's fixture), and a refusal if it tries to ship a DOT-premium
-  product from a lot whose qualification evidence is missing (FQUARRY-REF-8xx, §18).
-- **J3 — A commercial agent is asked to raise a price.** `fquarry market compare-actions` returns feasibility, the
-  delivered-cost floor and the next-best qualified source's ceiling, and an above-floor price change as bounds with
-  `Indeterminate` sign and the observation that would resolve it (H-B4-D2). Supplying a rival's private price list
-  is refused with FQUARRY-REF-701 (exit 7).
-- **J4 — A controller reconciles a stockpile.** `fquarry inventory reconcile --period 2027-03` combines tickets, belt
-  scale and a drone survey on dry mass and water, reports measurement covariance, power and rank, and leaves an
-  unidentified split as a persisted conflict instead of a plug (§17).
-- **J5 — A twin user asks who can serve a DFW concrete job.** `fquarry twin reach --metro DFW --use
-  TxDOT-concrete-coarse` returns candidate sources with relation grades, as-of approvals, gate and route evidence
-  per leg, an outside/unknown bucket and no false certification (§30).
-- **J6 — An executive compares a rail yard with a greenfield quarry.** `fquarry capital compare` returns a
-  DecisionCard: dated incremental external cash for each candidate and for safe no-action, the evidence each choice
-  rests on, the regret across compatible worlds and the cheapest study that would flip the ranking (§26, §27).
+- **J1 — Run the wedge.** Open `fquarry robot-docs tour` and `fquarry gym tasks --world sim --json`. In Sim run
+  `fquarry gym discover --task <id> --fixture <id>` and `fquarry gym policy check --artifact <ref> --task <id>`.
+  Obtain the public design with `fquarry gym confirm plan --task <id>`. Prepare the typed request and submit with
+  `fquarry gym confirm submit --request <ref>`. Read its status and released receipt using §32's separate commands.
+- **J2 — Compare a crusher regime.** In Sim, `fquarry plant evaluate-slate --regime <id> --feed-parcel <id>
+  --tier t0 --json` shows the joint slate and active constraints. Before reservation, inspect eligibility using
+  `fquarry quality evaluate-use --lot <id> --spec <id> --cut <digest> --json`. Invalid approval refuses release
+  (FQUARRY-REF-870). Missing in-scope measurement keeps eligibility indeterminate (871).
+- **J3 — Investigate a price change.** In the admitted scope, run `fquarry market compare-actions --baseline <id>
+  --candidate <id> --as-of <time> --explain --json`. The card gives a cost floor, eligible alternatives and
+  any observation needed to resolve the bound. A private rival signal triggers FQUARRY-REF-701 (exit 7).
+- **J4 — Reconcile a pile.** `fquarry inventory reconcile --site <id> --window <from>..<to> --alpha 0.01 --json`
+  reports reconciled dry mass and water, covariance, power and rank. An unidentified split stays a conflict (§17).
+- **J5 — Check eligible DFW suppliers.** `fquarry twin coverage --metro DFW --product <id> --use <id>
+  --as-of <date> --known-at <instant>` returns candidate coverage, labels and scoped route/eligibility evidence.
+- **J6 — Compare a yard with a quarry.** `fquarry capital compare --set <ref> --as-of <cut> --explain` returns
+  the alternatives' dated external cash, safe fallback, regret, and the evidence that would change the action.
 
 A complete envelope (schema `fquarry.envelope.v1`) carries the verb, world, as-of basis, data, claims with evidence
@@ -337,9 +333,9 @@
 | GOAL-2 | A gym that scores agent policies without being gamed, across a misspecification family | GATE-SEAL-01, PX battery, confirmation receipts |
 | GOAL-3 | A national and metro twin whose every claim stays at its evidence support | twin gates §41; no false certification |
-| GOAL-4 | An agent surface a fresh agent can use from robot-docs alone, with typed refusals | GATE-AGENT-01, ROBOT-01 |
+| GOAL-4 | An agent surface a fresh agent can use from robot-docs alone, with typed refusals | GATE-ROBOT-01 at M1, GATE-AGENT-01 at M2 |
 | GOAL-5 | Real consumption of asupersync and the franken suite, and a FrankenSim/matdb expansion for aggregates | INT-AS-001, GATE-MATDB-01 |
 | GOAL-6 | A public-data lane with mirrors, licence tiers and confidentiality enforced | GATE-DATA-01/02 |
 | GOAL-7 | A read-only path to shadow real companies, with registered physical claims first | MVC-2, KILL-FIELD-1 |
-| GOAL-8 | Accounting and tax through franken_accounting as book of record | FA-01, KAT-AGG battery |
+| GOAL-8 | Scoped FA book of record and accounting/tax workpapers | GATE-FA-01, GATE-ACCT-01/02 and §39.7 admission |
 
 | ID | Non-goal (out of scope on this plan's horizon) |
@@ -383,7 +379,7 @@
 - **Track 1 — `Analog-Limestone-01`.** A synthetic, explicitly labelled, publicly parameterised limestone
   micro-quarry with four SKUs (premium DOT coarse, intermediate stone, manufactured sand, base/screenings), specified
-  as a joint plant / labour / dispatch envelope (plant hours, staffing, payload 24–25 st, dry basis) rather than from
-  a labour-productivity ratio. Public metrology (TxDOT rock-test catalogues with program scope, PA/VA/OK permit-level
-  output and explosives, federal haul and fuel costs, merger-case market geometry) supplies **weak conditional
+  as a joint plant/labour/dispatch envelope. The dispatch fixture declares weighed wet payload, tare and
+  moisture and computes dry tons separately (§20). Public metrology (program-scoped TxDOT rock tests, PA/VA/OK
+  output, federal haul/fuel costs and merger-case geometry) supplies **weak conditional
   priors**, never calibrated site truth. Its exit at M1 is **one frozen, signed end-to-end trace**: Tally
   reconciliation → T0 slate LP → feasible load reservation → dispatch fulfilment → receipt → independent verifier,
@@ -423,5 +419,5 @@
 | L3 consume for real | asupersync only transitive; zero `asupersync::` call sites in `fmine-*` at its pin | INT-AS-001 witness: a normal command reaches `Cx`, exactly one durable event through retry (ADJ-X1-3) |
 | L4 no stand-in data | a stand-in workbook and silent fallback | typed lanes `Synthetic/Public/Tenant`; synthetic never counts toward a real gate; a missing file exits 5 |
-| L5 process records must not overstate | 87 beads closed in 12 s with one reason; an integration PASS with no external crate | `PassSelfVerified` ≠ `Pass`; bead closure needs a verifier receipt id |
+| L5 process records must represent the evidence | 87 beads closed in 12 s with one reason; integration PASS with no external crate | Producer evidence has no independent gate verdict. Bead closes bind the verifier receipt. |
 | L6 keep history out of the plan | long audit appendices | current design only; history in `planning/` |
 | L7 issuer-neutral public lane | lane built around one issuer | lanes per measurand family across issuers, with M&A membership rules (Arcosa into CRH, E021) |
```

### R1-cod_4-10 Close the material flow and allocate each lot only once

The D.4 equation sets q for each eligible lot to the entire SKU output, then puts undefined q and x terms into
inventory. With two lots representing one 100 dry-st SKU stream, it can create 200 dry st. Sales x_j,t also
appear in the objective with no equality tying them to custody. Explicit production shares, lot-to-SKU flows,
approved outlets and in-window availability prevent the mass and revenue bugs. Include a paid overflow/disposal
branch so Case D can express a negative marginal value and Case E can express the two one-sided hour slopes.
Carry the additive blend predicate only where §18 permits it. D.3's transfer form is an equivalent oracle,
but the implementation in §16.3 requires visible fresh-feed bypass, ordered bins and a trapped-class refusal.

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -27,22 +27,32 @@
 ### D.3 Crushing and screening
 
-- Standard (Whiten crusher model). With feed size vector f, classification diagonal C (the probability that a size
-  is broken) and breakage matrix B (the distribution of fragments), the product is p = (I − C)(I − B C)⁻¹ f.
-  DESIGN: T1 only (ADJ-P-12). The FrankenSim adapter's 28.28 % / 21.34 % mass loss means FrankenSim's
-  `ClosedGrindingCircuit` is not used for this (ADJ-X5, B1).
-- DESIGN (T0). Slate s_k(θ) is the vector of product fractions for regime k at setting θ, with its uncertainty. The
-  products are q_{j,k} = s_{j,k} F_k, where F_k is the feed tons in regime k.
+- Standard (Whiten crusher model). Let f be fresh dry feed by size bin, C the diagonal breakage-probability
+  matrix and B the mass-conserving column distribution of broken particles. On the admitted bin ordering solve
+  x = C f + C B x for the breakage-zone feed. Discharge p = (I − C) f + (I − C) B x. The first term is the
+  fresh-feed bypass. The oracle is p = (I − C)(I − B C)⁻¹ f. Refuse trapped or out-of-envelope classes (§16).
+  DESIGN: candidate T1 at M2 (ADJ-P-12, ADJ-X1-6). Test mass at the adapter boundary.
+- DESIGN (T0). A regime k and setting θ give per-dry-feed fractions s_{j,k}(θ) for the joint slate. Output
+  q_{j,k} = s_{j,k} F_k in dry st. Include fines, rejects and losses as explicit destinations. Track water
+  separately and keep qualified-product demand out of the physical yield equation (§§16–18).
 
 ### D.4 Campaign LP
 
-DESIGN. Over campaigns k, products j, lots l and periods t:
+DESIGN. Index campaigns k, output classes j, lots l, sale SKUs a and ordered periods t. h_{k,t} is plant time in
+hours, r_k is dry st/h, and F_{k,t} = r_k h_{k,t} is dry feed. Require Σ_k h_{k,t} ≤ H_t.
+Set q_{j,k,t} = s_{j,k} F_{k,t}; map output once to provenance-compatible lots with registered nonnegative shares
+a_{l,j,k,t} summing to one over l for each stream. Then q_{l,k,t} = Σ_j a_{l,j,k,t} q_{j,k,t}.
 
-- maximise Σ_t Σ_j p_j x_{j,t} − Σ_t Σ_k c_k h_{k,t}
-- subject to production q_{l→j,k,t} = s_{j,k} F_{k,t}, plant hours Σ_k h_{k,t} ≤ H_t, F_{k,t} = r_k h_{k,t},
-  inventory I_{l,t+1} = I_{l,t} + Σ_k q_{l,k,t} − Σ_j x_{l→j,t}, specifications (blend limits on gradation and
-  quality per SKU), and demand x_{j,t} ≤ D_{j,t}. All variables are ≥ 0.
+Use nonnegative x_{l→a,t} for dry st shipped to sale SKU a and z_{l,t} for dry st sent to an explicit overflow
+or disposal node. Enforce x_{a,t} = Σ_l x_{l→a,t} ≤ D_{a,t}. Require Σ_a x_{l→a,t} + z_{l,t} ≤ stock released
+for lot l by the relevant cut, including only production available by that cut. Carry physical lot balances
+I_{l,t+1} = I_{l,t} + Σ_k q_{l,k,t} − Σ_a x_{l→a,t} − z_{l,t} ≥ 0. Reconcile all other transfers and water at the
+custody boundary. A lot can serve multiple SKUs from its one balance. Apply §18 method and approval predicates
+to each use. Additive blend bounds are linear only on compatible measured material and basis.
 
-The dual on plant hours, π_H, prices a marginal plant-hour. At degeneracy the plan reports the one-sided duals π_H⁺
-and π_H⁻ (Case E: $0 and $1,950 per hour), never a single number (ADJ-X5-4). Case D tests a negative base value.
+Maximise Σ_{t,a} p_{a,t} x_{a,t} − Σ_{t,k} c_{k,t} h_{k,t} − Σ_{t,l} d_{l,t} z_{l,t} over eligible actions.
+p and d are shipment contribution before plant and disposal costs, and disposal cost, respectively, in $/dry st.
+c is incremental campaign cost in $/h. Register terminal lot values and capacity where used (§16).
+Report separate demand-cap and supply-balance duals in $/dry st and the hour dual in $/h. Case D uses negative
+overflow value. Case E tests right/left changes in the hour cap, π_H⁺ = $0/h and π_H⁻ = $1,950/h (ADJ-X5-4).
 
 ### D.5 Haul and delivered cost
```

### R1-cod_4-11 Carry covariance through density and bounded WLS

The survey expression assumes independence but §17 couples errors through shared scale/density assumptions.
With relative SDs .015 and .05, isolated Python reproduces 5.2202% first order and 5.2207% exactly under
independence. With illustrative correlation +.60 the first-order SD becomes 6.0208%. A solver that applies
D.2's unconstrained update and clamps negative stock can silently break closure; the fit needs a real
nonnegative constrained step. A correct chi-square reference for the regular Gaussian linear problem cannot
be reused at active inequalities just because the local Jacobian has the same rank. §17.4 already carries
boundary p-value and rank in the receipt. Calibrate that configuration with registered boundary controls.
In X5's regular two-SKU fixture the opposite-sign residual tests at 0.0021875 with covariance, versus
0.1298122 with the off-diagonal removed. That is evidence for full covariance, not for attributing the
discrepancy to a uniquely identified scale.

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -11,17 +11,22 @@
 - DESIGN. Conservation (INV-P9) holds on dry solids and on water separately: for every node and period,
   Σ in − Σ out − ΔI = 0 for each of the two components.
-- Standard. Survey tons: M = V · ρ_bulk. To first order the relative SD is √(σ_V²/V² + σ_ρ²/ρ²). The X5 fixture
-  gives 5.2202 % first-order and 5.2207 % exact.
+- Standard. Survey mass M = V ρ_bulk, using matching volume and bulk-density support and moisture basis.
+  First-order Var(M) = ρ_bulk² σ_V² + V² σ_ρ² + 2 V ρ_bulk Cov(V, ρ_bulk). Under independence, the exact
+  product variance adds σ_V² σ_ρ² to the first two terms. X5's 1.5 % volume and 5 % density relative SDs
+  give 5.2202 % first-order and 5.2207 % exact relative SD under independence (X5 §8).
 
 ### D.2 Stockpile reconciliation
 
-- Standard (linear data reconciliation). Given measurements m with covariance Σ and linear constraints A m̂ = 0:
-  m̂ = m − Σ Aᵀ (A Σ Aᵀ)⁻¹ A m. The statistic r = (A m)ᵀ (A Σ Aᵀ)⁻¹ (A m) is χ² with rank(A) degrees of freedom
-  when the model holds, and it is the gross-error test.
-- DESIGN (ADJ-X5-3). The quantities actually measured (wet mass, moisture, volume, density) enter non-linearly
-  through M_dry = M_wet (1 − w) and M = V ρ. The solver iterates Gauss–Newton on the constraint Jacobian H:
-  m̂ ← m − Σ Hᵀ (H Σ Hᵀ)⁻¹ [h(m̂) + H (m − m̂)]. Inventories are bounded below (I ≥ 0), and the boundary is tested.
-  Shared biases (one scale, one density assumption) sit in Σ's off-diagonal blocks; dropping them misses the bias
-  the fixture plants (p = 0.0022).
+- Standard (linear, Gaussian, regular). For measurements m with covariance Σ and constraints A m̂ = 0, let
+  S = A Σ Aᵀ and drop redundant constraint rows or use a rank-aware inverse on the estimable subspace.
+  Then m̂ = m − Σ Aᵀ S⁻¹ A m. The residual quadratic (A m)ᵀ S⁻¹ (A m) is χ² with rank(S) degrees of freedom
+  under the stated centered Gaussian model. Report rank and unidentified modes (§17).
+- DESIGN (ADJ-X5-3). Minimize (z − m)ᵀ Σ⁻¹ (z − m) subject to h(z) = 0 and I(z) ≥ 0 using full shared-bias
+  covariance. h contains the wet/moisture and volume/density transformations. At iterate z₀, solve the
+  constrained weighted least-squares step with h(z₀) + H(z − z₀) = 0, H the constraint Jacobian. Recheck
+  primal closure on dry solids and water and the inventory bound; clipping a negative component breaks closure.
+  Return a conflict for unresolved rank, support or convergence under §17. Calibrate a boundary statistic under
+  the registered constrained generator, with operating characteristics and a dead-detector control (§17.8).
+  The X5 opposite-sign shared-covariance fixture gives p ≈ 0.0022 under its regular two-dimensional model.
 
 ### D.3 Crushing and screening
```

### R1-cod_4-12 Use published bridge-table parity and explicit economic bases

The 42,750 lb raw result and 42,500 lb FHWA row are correct. Blanket truncation, implied by §41.3, §47 BD-034
and R9's shorthand, gives the wrong answer when the formula is closer to the larger bracket. For four axles
at 20 ft isolated Python gives 166000/3 lb (55,333⅓); FHWA's row is 55,500 lb. Footnote 1 explicitly
rounds exact ties down. GATE-HAUL-01 should exercise both. Section 658.17(e) allows 34,000 lb on each
consecutive tandem when the outer distance is at least 36 ft, subject to the rest of the applicable limits.
Both fixtures are table/group parity, not road certification. [FHWA table and footnote, accessed 2026-11-28](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/bridge_formula_all_rev.pdf)
[23 CFR §658.17, accessed 2026-11-28](https://www.ecfr.gov/current/title-23/section-658.17)

D.7 currently gives a start-of-period book rate the name of a federal tax calculation. Section 25 already
requires a separate schedule; §1.611-2(a)(1)–(3) uses mineral units sold under the taxpayer's method and a
remaining-unit denominator including eligible unsold inventory. Produced-but-unsold material can have book
depletion and zero taxable units sold in that cut. D.6 should evaluate both test outcomes, retain the
safety-feasible option set and register cost/lag and the prior interval. Strict robust sign tests remain in
§31 for directional public claims. ADJ-X7-6 replaces universal dominance as the general ranking rule only.
[26 CFR §1.611-2, accessed 2026-11-28](https://www.ecfr.gov/current/title-26/section-1.611-2)

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -48,25 +48,40 @@
 ### D.5 Haul and delivered cost
 
-- Standard. Cycle time T = t_load + t_queue + 2d / v̄ + t_dump. The cost per delivered ton is C_hr · T / payload, so
-  delivered price = FOB + C_hr · T / payload. Truck-hour cost is a registered sensitivity (App. J.3), never one rate.
-- Standard (federal bridge formula). W = 500 [L N / (N − 1) + 12 N + 36] lb, where L is the outer axle spacing in ft
-  and N the number of axles. N = 3 and L = 9 ft give 42,750 lb, which FHWA's table truncates to 42,500 lb.
-  23 CFR 658.17(e) allows 68,000 lb on two tandems at 36 ft (formula: 66,000 lb) (ADJ-X4-1).
+- Standard (symmetric truck case). T_hours = t_load + t_queue + 2d/v̄ + t_dump, with d in one-way miles, v̄ in
+  mph and each other term in hours. Cost per payable st is C_hr T_hours / payable_st. Add producer freight cost
+  to the FOB comparator on the same price basis. Keep quoted customer freight and observed carrier cost separate.
+  Actual asymmetric routes use their own loaded and return times and payable mass (§§20–21).
+- Standard (federal Interstate group weight). W_raw = 500 [LN/(N − 1) + 12N + 36] lb, with N consecutive axles
+  and L outer spacing in ft. Use dated agency table rows for §20 parity. FHWA rounds to the nearest 500 lb,
+  ties down: (3, 9 ft) raw 42,750 → 42,500 lb; (4, 20 ft) raw 55,333⅓ → 55,500 lb. Under 23 CFR 658.17(e),
+  at a span of at least 36 ft two consecutive tandems may each carry 34,000 lb. The raw (4, 36 ft) case is
+  66,000 lb. Check other groups, gross, restrictions and exception predicates independently (ADJ-X4-1).
 
 ### D.6 Decisions under uncertainty
 
-- DESIGN (ADJ-X7-6). For options a and worlds s with value V(a, s): regret R(a, s) = max_b V(b, s) − V(a, s). The
-  card reports min_a max_s R(a, s), plus each option's flip margin, the smallest change in a named input that
-  changes the minimax choice. Strict dominance (min_s Δ_s > 0) is not used: it paralyses.
-- Standard (exact Bayes for a binary test). P(+) = sens·π + (1 − spec)(1 − π) and P(H | +) = sens·π / P(+). EVSI =
-  Σ_signal P(signal) max_a E[V | a, signal] − max_a E[V | a]. Omitting P(+) gave +36.4 % error at π = 0.30 (ADJ-X7-5).
-- Standard. NPV = Σ_t CF_t / (1 + r)^t. Equivalent annual amount EAA = NPV · r / [1 − (1 + r)^−n]. Unequal-life
-  options are compared by EAA or on a common replacement cycle, with closure cash included.
+- DESIGN (ADJ-X7-6). After applying hard feasibility and authority predicates, compute R(a,s) = max_b V(b,s)
+  − V(a,s) over feasible alternatives on the same cut, cash basis and horizon. Show argmin_a max_s R(a,s),
+  each option's regret and its break-even change in named inputs. Keep a feasible safe alternative or refuse
+  when feasibility is unresolved. Section 31 still requires certified sign margins for directional public claims.
+- Standard (binary test). For prior π=P(H), P(+)=sens·π+(1−spec)(1−π), P(−)=1−P(+). For positive-probability
+  signals P(H|+)=sens·π/P(+) and P(H|−)=(1−sens)·π/P(−). Gross EVSI is
+  Σ_s P(s) max_a E[V(a)|s] − max_a E[V(a)] over admissible action-time policies. Report net value after test
+  cost and lag separately. Register the prior interval and test accuracy or return `EvsiIndeterminate`
+  (ADJ-X3-2, ADJ-X7-5).
+- Standard. For dated external cash in common periods, NPV = Σ_t CF_t/(1+r)^t. For n years of a replicable
+  alternative, EAA = NPV·r/[1−(1+r)^−n], with limit NPV/n at r=0. Use comparable repeatability and end conditions
+  or a common horizon with replacement and closure cash (§26).
 
 ### D.7 Depletion and reserves
 
-- Standard (cost depletion, units of production). Depletion_t = (adjusted basis at period start / estimated
-  recoverable tons at period start) × tons recovered (or sold, where the tax rule requires it) in period t. A
-  Layer-5 (economic) reserve revision changes the denominator prospectively (ADJ-X7-7).
+- DESIGN (book units-of-production). Apply the approved property/asset book basis divided by opening recoverable
+  units to the approved production numerator. Carry production cost through inventory to sale or disposition.
+  A supported Layer-5 reserve change updates the book rate prospectively and can trigger §26 impairment review
+  (ADJ-X7-7, §25).
+- FACT (U.S. federal cost depletion, 26 CFR 1.611-2(a)(1)–(3), accessed 2026-11-28). For a mineral property,
+  divide its depletion basis for the taxable year by end-year recoverable units including recovered unsold
+  units plus taxable-year units sold. Multiply by that year's units sold under the taxpayer's accounting
+  method, excluding units previously allowed or allowable. Section 25's tax pack keeps its own units, property
+  and dates, with separate percentage-depletion and other tax-rule gates.
 
 ### D.8 Statistics for gates
```
```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -185,6 +185,6 @@
 | KAT-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
 | Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
-| Federal bridge formula, N = 3, L = 9 ft | 500 [LN/(N − 1) + 12N + 36] | 42,750 lb; FHWA table truncates to 42,500 lb | ADJ-X4-1 |
-| Same, N = 4, L = 36 ft | 500 [48 + 48 + 36] | 66,000 lb; 23 CFR 658.17(e) allows 68,000 lb for two tandems | ADJ-X4-1 |
+| Federal bridge formula | (3, 9 ft): raw 42,750 lb; (4, 20 ft): raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb respectively (nearest 500 lb, ties down) | ADJ-X4-1, App. D.5 |
+| Consecutive tandem exception, N = 4, L = 36 ft | 500 [48 + 48 + 36] | Raw 66,000 lb; §658.17(e) permits 34,000 lb per tandem subject to scope and predicates | ADJ-X4-1, App. D.5 |
 | Plant tier compute, single site | measured stress table | 38.8 min paired on 12 P-cores; 160.7 min under load | ADJ-X5-5 |
 
```
```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -124,5 +124,5 @@
 | BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030 | refusal fires on out-of-support requests |
 | BD-033 | plant tier microbenchmark gate on the build host | BD-031 | CPU s per plant-day per tier recorded (ADJ-X5-5) |
-| BD-034 | `fquarry-market` reach and legal-payload routing | BD-021 | bridge-formula parity incl. table truncation |
+| BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path, with FHWA table parity in both rounding directions and consecutive-tandem predicates |
 | BD-035 | load reservation and dispatch | BD-034, BD-008 | GATE-DISP-01 |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
```

## Rulings challenged

ADJ R9 and ADJ-X4-1's shorthand “truncate” needs a narrow correction if read as flooring every raw result. The
42,500 lb three-axle fixture and 68,000 lb tandem exception stand. The four-axle, 20 ft table cell is 55,500 lb
on a raw 55,333⅓ lb, and footnote 1 identifies halfway cases as the downward tie rule. R1-cod_4-12 retains
the ruling's published-table parity requirement and makes this counterexample explicit.
[FHWA Bridge Formula Weights, table and footnote 1](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/bridge_formula_all_rev.pdf)

## Checked and fine

Checked §0.4's seven requirements against the spine, the M0/M1 package counts of seven and twelve excluding
`xtask`, the six-link M1 trace against ADJ-X2-1, the 1 st = 0.90718474 t conversion, wet/dry mass conservation
and 24 + 1 = 25 st example, the KAT-04 outputs −$12,510.59 and −$12,510.46, and the 557,056-call FA sizing.
The USGS 870/923 million metric-ton difference is supported by E017/E734/E946. The pin build's native results
remain [U] in this review. All 16 diffs passed individual applicability checks against the original four parts
and composed in memory with no overlapping edits. The 29 WP and 51 bead rows had no cycles in their explicit
dependency references. The four plan-part files were unchanged.
