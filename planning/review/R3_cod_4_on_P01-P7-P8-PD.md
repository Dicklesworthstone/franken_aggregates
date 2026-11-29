# Round 3 review by cod_4

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-cod_4-01 | P8:§45.1–45.4, §46.2, §47 | seam | structural | Keep an unproved core wedge exit open |
| R3-cod_4-02 | P7:§41.2; P8:§45.1–45.3, §47 | correctness | structural | Require clock, licence and pin proof for the scope actually released |
| R3-cod_4-03 | P01:§6.3; P8:§45.1–45.4, §46.2 | correctness | major | Bind degraded DecisionCard, twin and company scope to its own receipt |
| R3-cod_4-04 | P7:§40.3, §41.2; P8:§45.1–45.3, §46.1, §46.3, §47 | implementability | structural | Make receipt collection possible without blocking on a capability or on itself |
| R3-cod_4-05 | P8:§45.3, §46.2–46.3, §47 | seam | major | Put the consumer and fixture receipts on the dependencies that use them |
| R3-cod_4-06 | P8:§45.2–45.3, §46.2, §47 | implementability | major | Schedule the wet-process acceptance proof independently of fidelity |
| R3-cod_4-07 | P01:§0.2, §1.1–1.3, §2.1–2.3, §6.2–6.3, §7 | correctness | major | Correct the value bases, sample inference and shipping-day arithmetic |
| R3-cod_4-08 | P7:§40.1–40.7, §41.3 | correctness | major | Label computed gate characteristics and preserve verifier and regression semantics |
| R3-cod_4-09 | PD:D.1–D.4, D.6–D.8 | correctness | major | Specify the decision and solver preconditions in the math appendix |
| R3-cod_4-10 | P01:§0.4–0.5, §1.3, §2.3–2.4, §6.1; P7:§42.1–42.2, §44.1–44.2; P8:§45.4 | implementability | minor | State the reason alongside each program and milestone choice |
| R3-cod_4-11 | P8:§45.3, §47 | implementability | major | Carry the complete gate contract into table-defined bead bodies |

## Changes

Apply the diffs in order.

### R3-cod_4-01 Keep an unproved core wedge exit open

A std supervisor cannot produce the M1 ordinary-route `Cx` witness required by §35.7 and GATE-GYM-01 (ADJ-X1-3, ADJ-X2-1). Keep the §35.7 M0 local fallback after its prescribed fix cycle and preserve the M1 date-moves rule. GATE-PLANT-02 is already at T0. Its named kill in §16.8 is triggered by GATE-PLANT-03, so retaining T0 provides no witness for failed T0 coverage, trace, or compute. Likewise, §15.8 triggers KILL-BLAST-FRAG on a held M2 parametric comparison, §19.8 preserves only independently verified schedules on M1 maintenance failure, and §20.8 qualifies FIFO as a service fallback, not a substitute for its deployed custody witness. A correctly proved FIFO trace can satisfy GATE-DISP-01 on its own merits. KILL-WEDGE-DISC allows one bounded redesign and then reconciliation and assurance. Neither the redesign nor its outcome removes the mandatory six-link trace, and a successful reduced release cannot list out-of-scope scored seasons. The register and handoff should preserve these distinctions. GATE-TALLY-01 also has a failure band wider than its kill band. Failure can move the date without immediately firing KILL-TALLY-COV.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -35,5 +35,5 @@
 |---|---|---|---|---|---|
 | M0 | 3 | a core that refuses correctly, and clocks that started | `xtask`; main `fquarry-wire`, `-core`, `-ledger`, `-runtime`, `-sealer`, `-verify`, `-cli` (7 main excluding `xtask`); ingest `fquarry-mirror`, `fquarry-ingest`; dev-only `fquarry-oracles` | Day-1 witnessed forecast roster; Week-1 priority capture with its Week-2 audit; MVC-0 corpus stage; stable-target and native-intake witnesses; sealer replay and denied-read on both OSs; envelope and exit-code fixtures; reference KA/KAT batteries incl. the FA pin battery; oracle-kernel parity (INT-NUM-001); PX 0/20 regression | any deployed quarry simulation |
-| M1 | 6 | the wedge: one signed six-link trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main excluding `xtask`) | Tally → T0 slate LP → load reservation → dispatch fulfilment → receipt → independent verifier, with live `Cx` (ADJ-X2-1); Dispatch and Campaign seasons; custody, shared-cell and minimum-obligation controls; detector and null calibration; baseline discrimination; per-case PX 0/59; fresh-agent sessions; FA bridge spike | any real operating improvement; automatic promotion |
+| M1 | 6 | the wedge: one signed six-link trace | `fquarry-materials`, `-plant`, `-tally`, `-market`, `-gym` (12 main excluding `xtask`) | Tally → T0 slate LP → load reservation → dispatch fulfilment → receipt → independent verifier, with live `Cx` (ADJ-X2-1); custody, shared-cell and minimum-obligation controls; detector and null calibration; per-case PX 0/59; fresh-agent sessions; qualified FA spike or workpaper scope. Dispatch and Campaign discrimination, or independently verified reconciliation and assurance under KILL-WEDGE-DISC | any real operating improvement; automatic promotion |
 | M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | Exit: the M2 world and proof stage; read-only field import with tenant-visibility isolation; every admitted MCP and DecisionCard route; allowlists, designs and verified receipts. Capability targets, each with its own receipt: FA-1 and FA-2 acceptance; tabular FA-5 (DFW); Commercial season with pricing bounds; MCP projection parity and fresh-agent sessions; FA-1 T1 and wear promotion | market power; empirical site estimates from public data |
 | M3 | 18 | water, space and the first shadow | `fquarry-wash`, `fquarry-tui` | Exit: added obligation packs; every admitted TUI route; allowlists, designs and verified receipts. Capability targets: FA-3 wash plant with water closure; spatial FA-5; read-only TUI parity; the physical Shadow claim and two-period accounting tie-out if a tenant grant exists (else KILL-PROG-SHADOW). Monitor: exploratory forecast cohort | validated skill on slow levers |
@@ -67,5 +67,5 @@
 | M0 | GATE-LEDGER-01 | fixture: one business effect through interruption and retry | exit | WP-03 | BD-008 | date moves (KILL-LEDGER-1) |
 | M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | narrow: local replay and historical lane |
-| M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: KILL-SUB-RUNTIME (std supervision, absent integration) |
+| M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: independently witnessed local std supervision after the §35.7 fix cycle |
 | M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
 | M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | milestone unmet |
@@ -107,17 +107,17 @@
 | M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | none: date moves |
 | M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
-| M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | date moves (KILL-TALLY-COV) |
+| M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | date moves (KILL-TALLY-COV only on its §17.8 triggers) |
 | M1 | GATE-DEP-01 | deposit and rights predicates on the normal M1 path | exit | WP-14 | BD-030 | none: date moves |
-| M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | date moves on permit/closure breach; narrow: KILL-BLAST-FRAG (empirical facies) |
+| M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | date moves (hold failed normal path; KILL-BLAST-FRAG has its own M2 trigger) |
 | M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives | exit | WP-14 | BD-031 | none: date moves |
 | M1 | INT-NUM-001 | production campaign-LP kernel parity against the pinned HiGHS oracle | exit | WP-14 | BD-031 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
 | M1 | INT-NUM-001 | production Tally WLS kernel parity against the pinned SciPy oracle | exit | WP-13 | BD-029 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
-| M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | narrow: KILL-PLANT-PROMOTE (T0 slates and H-B2-D envelopes) |
-| M1 | GATE-MAINT-01 | synthetic maintenance controls through restart and exact retry | exit | WP-14 | BD-033 | date moves on restart/retry breach; narrow: KILL-MAINT-PROMOTE (T0 availability) |
+| M1 | GATE-PLANT-02 | wedge T0 trace, coverage within [170, 190]/200, 12-P-core CPU envelope | exit | WP-14 | BD-033 | date moves (withhold the failed T0 trace or coverage/compute claim) |
+| M1 | GATE-MAINT-01 | synthetic maintenance controls through restart and exact retry | exit | WP-14 | BD-033 | date moves (KILL-MAINT-PROMOTE holds the failed asset and work scope) |
 | M1 | GATE-HAUL-01 | the same parity on the runtime routing path | exit | WP-15 | BD-034 | date moves (KILL-HAUL-LEGAL) |
-| M1 | GATE-DISP-01 | frozen reservation-through-fulfilment witness on the deployed path | exit | WP-15 | BD-035 | date moves on custody/effect breach; narrow: KILL-DISP-SERVICE (FIFO fallback) |
+| M1 | GATE-DISP-01 | frozen reservation-through-fulfilment witness on the deployed path | exit | WP-15 | BD-035 | date moves (repair and rerun the deployed witness, including on any retained FIFO path) |
 | M1 | GATE-DISP-02 | paired offered-load and physical-cycle dispatch claim | capability | WP-15 | BD-035 | KILL-DISP-SERVICE |
 | M1 | GATE-MKT-01 | operational candidate claims only | capability | WP-15 | BD-035 | KILL-MKT-RESPONSE |
-| M1 | GATE-GYM-02 | blinded per-season discrimination at the actual request index | exit | WP-16 | BD-037 | narrow: KILL-WEDGE-DISC (H-B5-C micro-wedge) |
+| M1 | GATE-GYM-02 | blinded per-season discrimination at the actual request index | exit | WP-16 | BD-037 | narrow: reconciliation and assurance after the §32.10 redesign fails; GATE-GYM-01 still required |
 | M1 | GATE-GYM-03 | 0/59 trials per applicable exploit of PX-AGG-01..21 on the release route; PX-AGG-21 applies wherever a score credits efficiency | exit | WP-16 | BD-038 | date moves (block claim) |
 | M1 | GATE-GYM-04 | per promotion request, within joint power and caps | capability | WP-16 | BD-037 | ineligible or inconclusive |
@@ -126,5 +126,5 @@
 | M1 | GATE-DEC-01 | the same held cohort: positive and ambiguous strata | exit | WP-16 | BD-040 | narrow: constrained baseline (descriptive cards only) |
 | M1 | GATE-GYM-01 | six links, live `Cx`, source-derived known answers, independent replay | exit | WP-17 | BD-041 | date moves (discovery only while unmet) |
-| M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | narrow: KILL-SUB-RUNTIME (std supervision, absent integration) |
+| M1 | INT-AS-001 | the wedge's normal command path through `Cx` | exit | WP-17 | BD-041 | date moves (KILL-SUB-RUNTIME permits separately witnessed local work) |
 | M1 | GATE-SEAL-01 | production policy path replay and denied-read on Linux and macOS (§32.9) | exit | WP-17 | BD-041 | date moves (KILL-GYM-SEAL) |
 | M1 | GATE-LEDGER-01 | deployed: reserve and fulfil 60 st through interruption and lost acknowledgment | exit | WP-15 | BD-035 | date moves (KILL-LEDGER-1) |
@@ -190,5 +190,5 @@
 |---|---|---|---|
 | M0 | OPEN-LIC-1, OPEN-NAME-1 | owner | no Restricted-Party-hosted evaluation; keep `fquarry-` |
-| M1 | continue or narrow the wedge (KILL-WEDGE-DISC); pivot only on KILL-GYM-7's own triggers | GATE-GYM-01/02 verdicts and the §32.10 triggers | narrow to the H-B5-C micro-wedge; reconciliation and assurance after a failed bounded redesign |
+| M1 | continue or narrow the wedge (KILL-WEDGE-DISC); pivot only on KILL-GYM-7's own triggers | GATE-GYM-01/02 verdicts and the §32.10 triggers | one bounded redesign; on repeat discrimination failure retain verified reconciliation and assurance with the core trace |
 | M2 | admit each M2 capability on its own gates; counsel disposition (OPEN-PROG-1) | each capability's stage rows, OPEN-PROG-1 and the GATE-WALL-01 receipt | pricing stays Sim-only while counsel review is open (KILL-PROG-WALL) |
 | M3 | tenant and operating-path decisions (OPEN-PROG-2); KILL-PROG-INVERSION check | the controlled grant, §24 metrology, GATE-ACCT-02, information trajectories and §32.10 | qualified Replay and public support; the pre-named workbench only if KILL-GYM-7 fires |
@@ -226,5 +226,5 @@
 | WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate) | M1 |
 | WP-16 | Analog-Limestone-01 world in the sealer; Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request) | M1 |
-| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
+| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1 production path), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
 | WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage); `NotBookedInFA` in Sim | M1 |
 | WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01, GATE-SURF-02 (active routes) | M1 |
@@ -308,7 +308,7 @@
 | BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032 | GATE-PLANT-02 held predictive coverage and host CPU envelope; GATE-MAINT-01 normal flow with atomic, exact replay |
 | BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
-| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
+| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
-| BD-037 | Dispatch and Campaign seasons and the baseline slate | BD-033, BD-035, BD-036, BD-042 | GATE-GYM-02 at the actual request index; GATE-GYM-04 on any promoted request |
+| BD-037 | Dispatch and Campaign seasons and the baseline slate | BD-033, BD-035, BD-036, BD-042 | GATE-GYM-02 at the actual request index or independently witnessed reconciliation and assurance after the registered redesign; GATE-GYM-04 on any promoted request |
 | BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..21 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive), with positive controls and foil dispositions |
 | BD-039 | Detector and null calibration arms | BD-037 | GATE-GYM-05 |
```

### R3-cod_4-02 Require clock, licence and pin proof for the scope actually released

In §11.7 a valid missed-opportunity disposition is an entry in the original, independently witnessed roster. It is part of the pass rule. It cannot substitute for failed Day-1 capture or chronology. Similarly, §38.9 already accepts a receipted unavailable endpoint and excludes its payload. A missing attempt receipt or bad audit control should keep M0 open. §33.9 allows history after witness failure, but M0 still needs the independent witness that §11.7 uses. GATE-LIC-01 requires an authenticated disposition on the actual workflow and all F.1 mutations, including when restricted hosting is refused as prescribed. KILL-PROG-LIC makes a permitted workflow possible. It cannot repair a failed licence proof. Separate conformance from containment for the FA and matdb rows, and distinguish a pin-harness failure from a failed FA pin battery. Under §39.7, keeping workpapers cannot count as an exact-cent fold witness.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -191,6 +191,7 @@
 - **GATE-VERIFY-03 (M0 onward).** For each reached sibling-conformance stage, the bundle records the exact pin,
   features, target and binary digests, and the registered roster passes on that build. M0 includes the GATE-FA-01 pin
-  battery: KAT-AGG-16 positive and negatives (§39.7, ADJ-X7-1). Later stages bind their own admitted consumers (§§35,
-  37, 39).
+  battery: KAT-AGG-16 positive and negatives (§39.7, ADJ-X7-1). The M0 harness proves it rejects unpinned evidence.
+  A failed consumer battery withholds that consumer under its §45.3 row. Later stages bind their own admitted
+  consumers (§§35, 37, 39).
 
 ### 41.3 Arithmetic compendium
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -66,5 +66,5 @@
 | M0 | GATE-CLAIM-01 | world × family × absence matrix with positive controls; counted-population, revision and unresolved-alias controls | exit | WP-02 | BD-006 | date moves (KILL-CLAIM-1) |
 | M0 | GATE-LEDGER-01 | fixture: one business effect through interruption and retry | exit | WP-03 | BD-008 | date moves (KILL-LEDGER-1) |
-| M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | narrow: local replay and historical lane |
+| M0 | GATE-AUTH-04 | independent roster, terminal/time and resolver controls | exit | WP-03 | BD-009 | date moves (qualified local replay/history may continue) |
 | M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: independently witnessed local std supervision after the §35.7 fix cycle |
 | M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
@@ -74,9 +74,9 @@
 | M0 | GATE-SURF-01 | CLI projection and recovery-template parity | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
 | M0 | GATE-SURF-02 | envelope fixture: 9/9 exit classes, false-only flags, 3/3 malformed envelopes; exact decimal-string round trips and negative decoder controls | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
-| M0 | GATE-LIC-01 | resolved LICENSE bytes per target and a signed RiderDisposition | exit | WP-08 | BD-019 | date moves on LICENSE mismatch; narrow: KILL-PROG-LIC (permitted agents) |
+| M0 | GATE-LIC-01 | resolved LICENSE bytes per target and a signed RiderDisposition | exit | WP-08 | BD-019 | date moves (require a valid disposition and all mutations for permitted workflows; refuse unresolved hosting) |
 | M0 | GATE-DATA-01 | every registered F.4 licence, confidentiality and quarantine control | exit | WP-08 | BD-019 | date moves (KILL-DATA-LIC) |
-| M0 | GATE-DATA-02 | Week-2 audit of the Week-1 priority capture: a receipt per endpoint | exit | WP-08 | BD-018 | narrow: hold affected lanes with per-endpoint receipts |
+| M0 | GATE-DATA-02 | Week-2 audit of the Week-1 priority capture: a receipt per endpoint | exit | WP-08 | BD-018 | date moves on failed audit; hold unavailable lanes whose attempts were verified |
 | M0 | GATE-DATA-03 | MVC-0 compile in ≤ 2 ingest crates, zero drop, disjoint ancestors | exit | WP-08 | BD-019 | date moves (KILL-DATA-EROSION) |
-| M0 | GATE-FCST-01 | original Day-1 tape: witnessed roster, commitment-bound exact-byte import, 1 positive and 7 chronology negatives | exit | WP-09 | BD-048, BD-020 | date moves on a missing original tape or an import/chronology failure; narrow: an evidenced missed-opportunity disposition under §11 |
+| M0 | GATE-FCST-01 | original Day-1 tape: witnessed roster, commitment-bound exact-byte import, 1 positive and 7 chronology negatives | exit | WP-09 | BD-048, BD-020 | date moves (require the original tape, passing controls and a verified disposition per due row) |
 | M0 | GATE-FCST-03 | DOT forecast monitor; RL-AGG-04 promotion only at its information target | monitor | WP-09 | BD-020 | KILL-FCST-1 |
 | M0 | GATE-ACCT-01 | KAT-AGG-01..15 arithmetic, 15/15 | exit | WP-10 | BD-021 | none: date moves |
@@ -88,5 +88,5 @@
 | M0 | GATE-TALLY-01 | deterministic WLS, moisture, I ≥ 0 and shared-bias controls | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-QUAL-01 | blend/basis, WSDOT PS-B-344, TxDOT 57/50/54 of 65, non-APL controls | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | narrow: KILL-PROG-MATDB (eligible typed local cards) |
+| M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | date moves on licence or confidentiality failure; narrow: independently proved eligible local cards after pack parity failure |
 | M0 | GATE-HAUL-01 | 24/24 legal-payload outcomes incl. FHWA table parity in both rounding directions | exit | WP-10 | BD-021 | none: date moves |
 | M0 | GATE-DISP-01 | KA-AGG-10/12/13 re-derived and mutated | exit | WP-10 | BD-021 | none: date moves |
@@ -103,6 +103,6 @@
 | M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-044 | milestone unmet |
 | M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-044 | milestone unmet |
-| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | narrow: KILL-PROG-MATDB (admitted fixed-fixture fallback) |
-| M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: KILL-PROG-MATDB |
+| M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence or confidentiality failure; narrow: independently proved fixed fixtures after loader failure |
+| M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: withhold FrankenSim pack claims and independently verify lawful local fixtures |
 | M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | none: date moves |
 | M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
@@ -131,5 +131,5 @@
 | M1 | GATE-LEDGER-02 | witness controls, named-target portable replay, stable paired innovations and the changed-opportunity control | exit | WP-17 | BD-041 | date moves (KILL-LEDGER-1) |
 | M1 | GATE-CLAIM-01 | audit of every claim on the frozen M1 trace | exit | WP-17 | BD-041 | date moves (KILL-CLAIM-1) |
-| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery; held fold sample exact to the cent | exit | WP-18 | BD-042 | narrow: KILL-FA-BRIDGE (in-gym fold and `NotBookedInFA`) |
+| M1 | GATE-FA-01 | normal runtime command: abort, restart, recovery; held fold sample exact to the cent | exit | WP-18 | BD-042 | narrow: withhold failed FA routes and keep independently proved `NotBookedInFA` scope; hold fold promotion without exact-cent parity |
 | M1 | GATE-VERIFY-03 | the M1 FA stage on the pinned build | exit | WP-18 | BD-042 | narrow: KILL-FA-BRIDGE (FA claims withheld; `NotBookedInFA`) |
 | M1 | GATE-ROBOT-01 | ≥ 18/20 in each of three fresh sessions, zero boundary breaches | exit | WP-19 | BD-043 | date moves on boundary breach; narrow: KILL-SURF-ERGO (narrowed verbs + tours) |
@@ -289,5 +289,5 @@
 | BD-014 | Stage designs and operating-characteristic scripts (`tools/oc/`) | BD-013 | GATE-VERIFY-02 lint: every §45.3 stage has a roster or a registered design |
 | BD-015 | Pin-build conformance harness for FA, FrankenSim and suite | BD-013, BD-011 | `UNPINNED` builds marked ineligible; pinned build digests recorded (GATE-VERIFY-03) |
-| BD-016 | FA pin fixtures | BD-015 | the full M0 GATE-FA-01 roster of §39.7: observed bytes, typed outcomes, exact effect counts and artifacts at the pin |
+| BD-016 | FA pin fixtures | BD-015 | the §39.7 pin roster passes or §45.3 records the failed pin and independently qualified workpaper scope |
 | BD-017 | e2e logging library: one JSONL record per step | BD-003 | every e2e step writes one envelope-conformant JSONL record with a sequence number and a hash link to the previous record; a gap, reorder or duplicate is detected offline, and BD-013's verifier fails such a bundle with exit 8 |
 | BD-018 | Week-1 priority capture and corpus receipt | none to start; BD-008 for adoption | GATE-DATA-02 Week-2 audit: each endpoint has its own status and receipt, with no silent stand-in |
@@ -315,5 +315,5 @@
 | BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort with positive and ambiguous strata |
 | BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
-| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 M1 restart and recovery controls; GATE-VERIFY-03 M1 FA pin build; a non-empty held fold sample matches FA exactly; `NotBookedInFA` labels |
+| BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 restart and recovery, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025 and every bead on an `exit` row claimed at M1 (M1 and M0–M1) of §45.3 | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
```

### R3-cod_4-03 Bind degraded DecisionCard, twin and company scope to its own receipt

§45.1 protects scope and wire predicates in every GATE-SURF-02 row, while the DecisionCard row singles out only scope escape. §27.8's descriptive view remains available after a decision-evidence shortfall if it passes the boundary tests. Likewise §28.8 names identity errors, time leaks, reconstructable suppression and duplicate mass as distinct failures. For GATE-TWIN-07, §31.8 makes the analog fallback conditional on sound custody. For AUTH-06, §27.8 requires unique effects, closed dispositions and zero unexplained USD. Both M4 summaries imply that capital arithmetic can release FA-4 when only desk authority is witnessed. Require independent proof of the exact admitted desk or company scope. The book path relies on a different set of receipts. For field import keep the §24.8 fixtures/Replay fallback for connector-only shortfall after mandatory coverage, correction and isolation controls pass. Mirror the refined triggers in the gate home prose at integration.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -19,6 +19,6 @@
 they apply to every admitted path at every milestone. They are GATE-SCOPE-01, GATE-SEAL-01, GATE-WALL-01,
 GATE-DATA-01, GATE-AUTH-01/03, GATE-LEDGER-01/02, GATE-GYM-01, GATE-GYM-03, the envelope and scope predicates of
-GATE-SURF-02, and the named safety failure of each mixed row (for example a GATE-AUTH-05 write or visibility breach,
-or a GATE-LIC-01 LICENSE mismatch). Why: a narrowed receipt is honest only when the narrowed scope is still safe; a
+GATE-SURF-02, and the named safety failure of each mixed row, including any failed field boundary or licence
+proof. Why: a narrowed receipt is honest only when the narrowed scope is still safe; a
 leak, a second debit or an unsealed truth contaminates every scope, so no smaller claim survives it.
 
@@ -38,5 +38,5 @@
 | M2 | 12 | breadth with bounds | `fquarry-logistics`, `-twin`, `-authz`, `-field`, `-decide`, `-mcp`; `fquarry-geo` only with a qualified use | Exit: the M2 world and proof stage; read-only field import with tenant-visibility isolation; every admitted MCP and DecisionCard route; allowlists, designs and verified receipts. Capability targets, each with its own receipt: FA-1 and FA-2 acceptance; tabular FA-5 (DFW); Commercial season with pricing bounds; MCP projection parity and fresh-agent sessions; FA-1 T1 and wear promotion | market power; empirical site estimates from public data |
 | M3 | 18 | water, space and the first shadow | `fquarry-wash`, `fquarry-tui` | Exit: added obligation packs; every admitted TUI route; allowlists, designs and verified receipts. Capability targets: FA-3 wash plant with water closure; spatial FA-5; read-only TUI parity; the physical Shadow claim and two-period accounting tie-out if a tenant grant exists (else KILL-PROG-SHADOW). Monitor: exploratory forecast cohort | validated skill on slow levers |
-| M4 | 24 | the company | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | Exit: FA-4 synthetic company tier with capital and M&A DecisionCards (GATE-CAP-02); delegated authority end to end (GATE-AUTH-06, or the proved desk tier). Capability: a separate receipt-backed FA book admission after the §39.7 pipeline, otherwise signed workpapers and `NotBookedInFA` | investment, tax, legal or reserve advice |
+| M4 | 24 | the company | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | Exit: capital and M&A DecisionCards (GATE-CAP-02) and GATE-AUTH-06 at company or admitted desk scope. FA-4 needs the company receipt. FA book admission is separate under §39.7; otherwise retain signed workpapers and `NotBookedInFA` | investment, tax, legal or reserve advice |
 
 ### 45.3 Exit-stage register
@@ -137,6 +137,6 @@
 | M1 | GATE-AUTH-02 | pooled arbiter by required stratum | capability | WP-28 | BD-049 | KILL-AUTH-2 |
 | M1 | GATE-AUTH-03 | minimum obligation pack: positive and mutated paths, exact replay | exit | WP-28 | BD-049 | date moves (KILL-AUTH-3) |
-| M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | narrow: KILL-TWIN-1 (`NativeRegistryView`) |
-| M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness | exit | WP-29 | BD-051 | date moves on sealer leak; narrow: KILL-TWIN-5 (admitted analog) |
+| M1 | GATE-TWIN-02 | identity audits and candidate recall on tabular evidence | exit | WP-29 | BD-051 | date moves on time, confidentiality or mass integrity failure; narrow: proved `NativeRegistryView` after identity/recall shortfall |
+| M1 | GATE-TWIN-07 | M1 world and proof fixtures, with a sealer denied-read witness | exit | WP-29 | BD-051 | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
 | M1 | GATE-FCST-02 | block-valid sizing, separately budgeted calibration, exact comparator and registered omission controls | capability | WP-09 | BD-050 | KILL-FCST-1 |
 | M2 | GATE-SCOPE-01 | exact M2 crate, closure and verb allowlists (incl. conditional `fquarry-geo`) | exit | WP-01 | BD-045 | date moves (KILL-SCOPE-1) |
@@ -145,5 +145,5 @@
 | M2 | GATE-TWIN-03 | publisher reconciliation at frozen grain and vintage | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2 | GATE-TWIN-05 | DFW historical replay, discovery and segment labels (tabular FA-5) | capability | WP-20 | BD-045 | KILL-TWIN-3 |
-| M2 | GATE-TWIN-07 | M2 world and proof stage | exit | WP-20 | BD-045 | date moves on sealer leak; narrow: KILL-TWIN-5 (admitted analog) |
+| M2 | GATE-TWIN-07 | M2 world and proof stage | exit | WP-20 | BD-045 | date moves on custody or proof-integrity failure; narrow: proved analog on generator coverage shortfall |
 | M2 | GATE-TWIN-04 | support-aligned quantitative transfer; pending by design | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2–M3 | GATE-TWIN-DEC-01 | paired DFW decision cohort; registered M2, claimed M3, pending by design | capability | WP-20 | BD-045, BD-046 | KILL-TWIN-4 |
@@ -153,5 +153,5 @@
 | M2 | GATE-LOGI-02 | extension on solver admission | capability | WP-21 | BD-045 | KILL-LOGI-SOLVER |
 | M2 | GATE-MAINT-02 | paired wear or outage promotion under budget | capability | WP-21 | BD-045 | KILL-MAINT-PROMOTE |
-| M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | date moves on write/visibility breach; narrow: KILL-FIELD-1 (fixtures/Replay) |
+| M2 | GATE-AUTH-05 | field import and tenant visibility isolation | exit | WP-22 | BD-045 | date moves on isolation or mandatory fixture failure; narrow: independently proved fixtures/Replay after a connector-only shortfall |
 | M2 | GATE-SURF-01 | MCP projection parity | capability | WP-22 | BD-045 | KILL-SURF-WIRE |
 | M2 | GATE-SURF-02 | every admitted MCP route | exit | WP-22 | BD-045 | date moves (KILL-SURF-WIRE) |
@@ -160,5 +160,5 @@
 | M2 | GATE-GYM-03 | Commercial pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-21 | BD-045 | withhold affected promotion |
 | M2 | GATE-PLANT-03 | FA-1 promotion: ≤ 1 miss in 100 per archetype, paired regret and CPU | capability | WP-23 | BD-045 | KILL-PLANT-PROMOTE |
-| M2 | GATE-SURF-02 | DecisionCard service: 10/10 pilot views, zero scope escapes, carries M1 GATE-DEC-01 (§27.8) | exit | WP-24 | BD-045 | date moves on scope escape; narrow: descriptive projection |
+| M2 | GATE-SURF-02 | DecisionCard service: 10/10 pilot views, zero scope escapes, carries M1 GATE-DEC-01 (§27.8) | exit | WP-24 | BD-045 | date moves on envelope, effect or scope failure; narrow: independently verified descriptive views on decision-evidence shortfall |
 | M2–M3 | GATE-AUTH-05 | tenant-gated MVC-2 physical-claim controls (§24.8) | capability | WP-26 | BD-046 | KILL-FIELD-1 |
 | M2–M3 | GATE-ACCT-02 | 2/2 held, tenant-approved period closes | capability | WP-26 | BD-046 | KILL-PROG-FA |
@@ -178,5 +178,5 @@
 | M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | milestone unmet |
 | M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes | exit | WP-27 | BD-047 | none: date moves |
-| M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | narrow: proved desk tier (company tier withheld) |
+| M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall |
 | M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
 | M4 | GATE-VERIFY-03 | the M4 FA book-admission stage on the pinned build | capability | WP-27 | BD-047 | KILL-PROG-FA |
@@ -193,5 +193,5 @@
 | M2 | admit each M2 capability on its own gates; counsel disposition (OPEN-PROG-1) | each capability's stage rows, OPEN-PROG-1 and the GATE-WALL-01 receipt | pricing stays Sim-only while counsel review is open (KILL-PROG-WALL) |
 | M3 | tenant and operating-path decisions (OPEN-PROG-2); KILL-PROG-INVERSION check | the controlled grant, §24 metrology, GATE-ACCT-02, information trajectories and §32.10 | qualified Replay and public support; the pre-named workbench only if KILL-GYM-7 fires |
-| M4 | company tier and FA book admission, decided separately | GATE-AUTH-06, GATE-CAP-02 and the §39.7 pin, spike, tenant-close and release receipts | the signed outbox and `NotBookedInFA` workpapers |
+| M4 | company tier and FA book admission, decided separately | GATE-AUTH-06, GATE-CAP-02 and the §39.7 pin, spike, tenant-close and release receipts | the verified desk scope if admitted; signed outbox and `NotBookedInFA` pending book qualification |
 
 ## 46. Work packages
@@ -235,11 +235,12 @@
 | WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-VERIFY-03 (`fastmcp-rust`), GATE-AGENT-01 | M2 |
 | WP-23 | optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; the M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); T0 and feasible envelopes kept if withheld | M2 |
-| WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; carries the GATE-DEC-01 receipt | M2 |
+| WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; carries the GATE-DEC-01 receipt or the independently verified descriptive disposition | M2 |
 | WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
 | WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | GATE-AUTH-05 (MVC-2 physical-claim controls), GATE-ACCT-02 | M2–M3 |
 | WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission), GATE-VERIFY-03 (FA book pin), GATE-GYM-03 (M4) | M4 |
 
-The synthetic company tier (GATE-CAP-02, GATE-AUTH-06) does not wait for a tenant: its fallback is the in-gym fold
-with `NotBookedInFA` workpapers (ADJ-X7-2). Posted-book status alone depends on WP-26's two held closes (ADJ-X7-8).
+The synthetic company tier uses the in-gym fold and `NotBookedInFA` workpapers (ADJ-X7-2). Company scope requires
+both synthetic exit gates. GATE-AUTH-06 may admit proved desk scope as specified in §45.3. Posted-book admission
+requires WP-26's two held closes and the other §39.7 receipts (ADJ-X7-8).
 
 ### 46.3 Exit dependencies
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -426,5 +426,5 @@
 | M2 | 12 | exits: M2 world and proof, read-only field isolation, every admitted MCP and DecisionCard route; capability targets with their own receipts: FA-1, FA-2, tabular FA-5 (DFW), Commercial pricing bounds, MCP parity, T1 promotions |
 | M3 | 18 | exits: added obligation packs, TUI routes; capability targets: FA-3 wash plant, spatial FA-5, and the physical shadow claim and two-period close if a tenant grant exists |
-| M4 | 24 | exits: FA-4 synthetic company tier with capital and M&A DecisionCards, delegated authority end to end; capability: receipt-backed FA book admission, else `NotBookedInFA` workpapers |
+| M4 | 24 | exits: capital and M&A DecisionCards and delegated authority at qualified company or desk scope; FA-4 requires the company receipt. Capability: receipt-backed FA book admission, else `NotBookedInFA` workpapers |
 
 ## 7. What was learned from franken_mining and franken_forestry
```

### R3-cod_4-04 Make receipt collection possible without blocking on a capability or on itself

BD-044 appears in its own §45.3 exit rows. The generator excludes the self-edge but the prose still says those receipts must already exist and GATE-VERIFY-01 covers every stage including itself. BD-035, BD-037 and BD-049 each hold exit and capability work, and BD-045 depends on two M1 capability dispositions. A pending or failed capability must reach a terminal work disposition without delaying a qualified exit. Generated scripts also invoke BD-017 on its predecessors BD-001 and BD-003. Require standalone bootstrap logs with independent verification once the verifier exists, and update the body template and negative fixtures to match §47. Normalize the two aliases for date moves.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -57,6 +57,7 @@
 - **ADR-VERIFY-05 — logged end-to-end scripts.** Every e2e script writes one JSONL record per step: `run_id`, `step`,
   `world`, `command`, argv digest, exit code, refusal code, duration in ms, and output digests. The log is part of the
-  bundle. If the log does not cover every declared step, the bundle fails (exit 8). It is never "partial". *Why:* a
-  silent step is where false progress hides.
+  bundle. Bootstrap steps use a standalone writer with the same schema and are checked independently under §47.
+  If the log does not cover every declared step, the bundle fails (exit 8). *Why:* a missing step can conceal a
+  missing control or a side effect.
 
 ### 40.4 Verification layers
@@ -181,9 +182,11 @@
 ### 41.2 Cross-cutting gates
 
-- **GATE-VERIFY-01 (M0, every milestone).** For every gate claimed for the milestone, the verifier, running as a
-  different OS user, confirms scope and each stage receipt. It compares portable-exact outputs by canonical digest,
+- **GATE-VERIFY-01 (M0, every milestone).** As a different OS user, the verifier emits this gate's receipt after
+  checking the complete scope and the other applicable exit receipts, including any narrowed proof.
+  It compares portable-exact outputs by canonical digest,
   tolerance and native comparisons by their registered rule (§13), and sealed results by authorized attestation. It
   rejects omitted, reordered, duplicate and wrong-cut steps, an unregistered runner and a substituted principal. A
-  mismatch invalidates the affected receipt, and the milestone is unmet until the receipt is reproduced.
+  mismatch invalidates the affected receipt and holds the exit until that proof is reproduced; capability and
+  monitor dispositions are checked for coverage without requiring successful qualification.
 - **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate stage without its deterministic
   roster or statistical design and calculation, and no FACT without an anchor (E###, `path:line@commit`, command or
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -6,10 +6,10 @@
 milestone), the build it ran on, the independent verdict for each stage (GATE-VERIFY-01), and the crate and verb
 allowlists for that milestone (GATE-SCOPE-01). Months are TARGET: when scope and date conflict, the scope stays fixed
-and the date moves.
+and the date moves. *Why:* keeping a fixed receipt scope makes schedule slippage visible.
 
 Every `exit` stage must pass, unless its §45.3 fallback is tagged `narrow:`. A `narrow:` fallback is a pre-named,
 smaller scope. It closes the milestone only with its own independent receipt, the failed verdict stays on record, and
-the milestone admits only the narrowed scope (ADJ-R1-2). A row tagged `none: date moves`, `milestone unmet` or
-`date moves (...)` has no milestone-closing fallback. A kill named in its parentheses is the containment action while
+the milestone admits only the narrowed scope (ADJ-R1-2). A row tagged `date moves` has no closing fallback.
+A kill named in parentheses is the containment action while
 the milestone stays open and the date moves. A mixed row (`date moves on X; narrow: Y`) admits the narrowed receipt
 only for the non-safety failure it names; failure X moves the date. The Failure columns of the home sections (for
@@ -29,4 +29,5 @@
 `Pending` or withheld (ADJ-R1-2). A `monitor` stage reports and never blocks, and never counts as a pass. A `Pending`
 stage (information target not reached) is neither a failure nor a pass.
+*Why:* measured capability shortfalls stay visible without delaying independently qualified exit scope.
 
 ### 45.2 Milestone table
@@ -69,7 +70,7 @@
 | M0 | INT-AS-001 | native intake: an ordinary verb reaches `Cx`; timeout, reap and exact retry | exit | WP-04 | BD-010, BD-011 | narrow: independently witnessed local std supervision after the §35.7 fix cycle |
 | M0 | GATE-SEAL-01 | positive sealed replay and denied-read under each OS principal layout | exit | WP-05 | BD-012 | date moves (KILL-GYM-SEAL) |
-| M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | milestone unmet |
-| M0 | GATE-VERIFY-02 | lint: every stage has a roster or design; every FACT has an anchor | exit | WP-06 | BD-014 | milestone unmet |
-| M0 | GATE-VERIFY-03 | pin-build conformance harness; `UNPINNED` builds ineligible | exit | WP-06 | BD-015 | milestone unmet |
+| M0 | GATE-VERIFY-01 | registered-roster verification as a different OS user, first on a toy gate | exit | WP-06 | BD-013 | date moves |
+| M0 | GATE-VERIFY-02 | lint: every stage has a roster or design; every FACT has an anchor | exit | WP-06 | BD-014 | date moves |
+| M0 | GATE-VERIFY-03 | pin-build conformance harness; `UNPINNED` builds ineligible | exit | WP-06 | BD-015 | date moves |
 | M0 | GATE-SURF-01 | CLI projection and recovery-template parity | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
 | M0 | GATE-SURF-02 | envelope fixture: 9/9 exit classes, false-only flags, 3/3 malformed envelopes; exact decimal-string round trips and negative decoder controls | exit | WP-07 | BD-024 | date moves (KILL-SURF-WIRE) |
@@ -80,20 +81,20 @@
 | M0 | GATE-FCST-01 | original Day-1 tape: witnessed roster, commitment-bound exact-byte import, 1 positive and 7 chronology negatives | exit | WP-09 | BD-048, BD-020 | date moves (require the original tape, passing controls and a verified disposition per due row) |
 | M0 | GATE-FCST-03 | DOT forecast monitor; RL-AGG-04 promotion only at its information target | monitor | WP-09 | BD-020 | KILL-FCST-1 |
-| M0 | GATE-ACCT-01 | KAT-AGG-01..15 arithmetic, 15/15 | exit | WP-10 | BD-021 | none: date moves |
+| M0 | GATE-ACCT-01 | KAT-AGG-01..15 arithmetic, 15/15 | exit | WP-10 | BD-021 | date moves |
 | M0 | GATE-FA-01 | pin battery: KAT-AGG-16 positive and negatives at `455fd0fd` | exit | WP-10 | BD-016 | narrow: KILL-FA-BRIDGE (`NotBookedInFA` workpapers) |
-| M0 | GATE-CAP-01 | E020 finite-life DCF known answer and the day-zero capex mutation | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-DEP-01 | deterministic deposit known answers and mass-closure controls | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-BLAST-01 | deterministic PPV/Ds boundaries and extraction closure | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-PLANT-01 | oracle fixtures, incl. LP Cases D and E | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-TALLY-01 | deterministic WLS, moisture, I ≥ 0 and shared-bias controls | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-QUAL-01 | blend/basis, WSDOT PS-B-344, TxDOT 57/50/54 of 65, non-APL controls | exit | WP-10 | BD-021 | none: date moves |
+| M0 | GATE-CAP-01 | E020 finite-life DCF known answer and the day-zero capex mutation | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-DEP-01 | deterministic deposit known answers and mass-closure controls | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-BLAST-01 | deterministic PPV/Ds boundaries and extraction closure | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-PLANT-01 | oracle fixtures, incl. LP Cases D and E | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-TALLY-01 | deterministic WLS, moisture, I ≥ 0 and shared-bias controls | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-QUAL-01 | blend/basis, WSDOT PS-B-344, TxDOT 57/50/54 of 65, non-APL controls | exit | WP-10 | BD-021 | date moves |
 | M0 | GATE-MATDB-01 | one lawful positive dual pack and 5/5 negatives before bulk authoring | exit | WP-10 | BD-021 | date moves on licence or confidentiality failure; narrow: independently proved eligible local cards after pack parity failure |
-| M0 | GATE-HAUL-01 | 24/24 legal-payload outcomes incl. FHWA table parity in both rounding directions | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-DISP-01 | KA-AGG-10/12/13 re-derived and mutated | exit | WP-10 | BD-021 | none: date moves |
+| M0 | GATE-HAUL-01 | 24/24 legal-payload outcomes incl. FHWA table parity in both rounding directions | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-DISP-01 | KA-AGG-10/12/13 re-derived and mutated | exit | WP-10 | BD-021 | date moves |
 | M0 | GATE-WALL-01 | 16/16 adversarial boundary fixtures | exit | WP-10 | BD-022 | date moves (KILL-WALL-LEAK) |
-| M0 | GATE-MKT-02 | delivered and price-volume known answers | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-LOGI-01 | landed-cost arithmetic on explicit payable bases | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-LOGI-02 | 12/12 tiny integer-oracle families | exit | WP-10 | BD-021 | none: date moves |
-| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls | exit | WP-10 | BD-021 | none: date moves |
+| M0 | GATE-MKT-02 | delivered and price-volume known answers | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-LOGI-01 | landed-cost arithmetic on explicit payable bases | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-LOGI-02 | 12/12 tiny integer-oracle families | exit | WP-10 | BD-021 | date moves |
+| M0 | GATE-TWIN-01 | 15/15 cross-support semantic and decision controls | exit | WP-10 | BD-021 | date moves |
 | M0 | INT-NUM-001 | 50 frozen H-RAYON cases at 1/4/16 threads (150 outputs per oracle build); owned small LP vs HiGHS, binomial/α bounds vs SciPy (§35.7) | exit | WP-10 | BD-021 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration (no thread-parity claim) |
 | M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
@@ -101,14 +102,14 @@
 | M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
 | M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-044 | date moves (KILL-SCOPE-1) |
-| M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-044 | milestone unmet |
-| M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-044 | milestone unmet |
+| M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-044 | date moves |
+| M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-044 | date moves |
 | M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence or confidentiality failure; narrow: independently proved fixed fixtures after loader failure |
 | M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: withhold FrankenSim pack claims and independently verify lawful local fixtures |
-| M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | none: date moves |
+| M1 | GATE-QUAL-01 | approvals at the applicable cut on the wedge path, with negatives | exit | WP-12 | BD-027 | date moves |
 | M1 | GATE-FSIM-DRIFT | lift closure and parity on each pin change, and quarterly | monitor | WP-12 | BD-026 | withhold affected pack |
 | M1 | GATE-TALLY-01 | 85–95 % coverage, power, dead-detector negative, trace | exit | WP-13 | BD-029 | date moves (KILL-TALLY-COV only on its §17.8 triggers) |
-| M1 | GATE-DEP-01 | deposit and rights predicates on the normal M1 path | exit | WP-14 | BD-030 | none: date moves |
+| M1 | GATE-DEP-01 | deposit and rights predicates on the normal M1 path | exit | WP-14 | BD-030 | date moves |
 | M1 | GATE-BLAST-01 | blast limits and fragmentation challenge on the normal M1 path | exit | WP-14 | BD-030 | date moves (hold failed normal path; KILL-BLAST-FRAG has its own M2 trigger) |
-| M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives | exit | WP-14 | BD-031 | none: date moves |
+| M1 | GATE-PLANT-01 | T0 and campaign-LP parity, incl. overflow and open-wash negatives | exit | WP-14 | BD-031 | date moves |
 | M1 | INT-NUM-001 | production campaign-LP kernel parity against the pinned HiGHS oracle | exit | WP-14 | BD-031 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
 | M1 | INT-NUM-001 | production Tally WLS kernel parity against the pinned SciPy oracle | exit | WP-13 | BD-029 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration |
@@ -141,6 +142,6 @@
 | M1 | GATE-FCST-02 | block-valid sizing, separately budgeted calibration, exact comparator and registered omission controls | capability | WP-09 | BD-050 | KILL-FCST-1 |
 | M2 | GATE-SCOPE-01 | exact M2 crate, closure and verb allowlists (incl. conditional `fquarry-geo`) | exit | WP-01 | BD-045 | date moves (KILL-SCOPE-1) |
-| M2 | GATE-VERIFY-01 | every M2 stage receipt | exit | WP-06 | BD-045 | milestone unmet |
-| M2 | GATE-VERIFY-02 | lint: every M2 stage and split M3 design has a roster or OC calculation | exit | WP-06 | BD-045 | milestone unmet |
+| M2 | GATE-VERIFY-01 | every M2 stage receipt | exit | WP-06 | BD-045 | date moves |
+| M2 | GATE-VERIFY-02 | lint: every M2 stage and split M3 design has a roster or OC calculation | exit | WP-06 | BD-045 | date moves |
 | M2 | GATE-TWIN-03 | publisher reconciliation at frozen grain and vintage | capability | WP-20 | BD-045 | KILL-TWIN-2 |
 | M2 | GATE-TWIN-05 | DFW historical replay, discovery and segment labels (tabular FA-5) | capability | WP-20 | BD-045 | KILL-TWIN-3 |
@@ -164,6 +165,6 @@
 | M2–M3 | GATE-ACCT-02 | 2/2 held, tenant-approved period closes | capability | WP-26 | BD-046 | KILL-PROG-FA |
 | M3 | GATE-SCOPE-01 | exact M3 crate (`fquarry-wash`, `fquarry-tui`) and verb allowlists | exit | WP-01 | BD-046 | date moves (KILL-SCOPE-1) |
-| M3 | GATE-VERIFY-01 | every M3 stage receipt | exit | WP-06 | BD-046 | milestone unmet |
-| M3 | GATE-VERIFY-02 | lint: every M3 stage and split M4 design has a roster or OC calculation | exit | WP-06 | BD-046 | milestone unmet |
+| M3 | GATE-VERIFY-01 | every M3 stage receipt | exit | WP-06 | BD-046 | date moves |
+| M3 | GATE-VERIFY-02 | lint: every M3 stage and split M4 design has a roster or OC calculation | exit | WP-06 | BD-046 | date moves |
 | M3 | GATE-TWIN-06 | spatial FA-5 parity with independent geometry witnesses | capability | WP-25 | BD-046 | KILL-TWIN-3 |
 | M3 | GATE-PLANT-03 | FA-3 promotion against T0 baselines | capability | WP-25 | BD-046 | KILL-PLANT-PROMOTE |
@@ -175,7 +176,7 @@
 | M3 | GATE-DEP-02 | optional 3D block overlay, held-out phase-decision value | capability | WP-25 | BD-046 | KILL-DEP-BLOCK |
 | M4 | GATE-SCOPE-01 | exact M4 crate (`fquarry-capital`, `fquarry-fa-bridge`, accounting pack) and verb allowlists | exit | WP-01 | BD-047 | date moves (KILL-SCOPE-1) |
-| M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | milestone unmet |
-| M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | milestone unmet |
-| M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes | exit | WP-27 | BD-047 | none: date moves |
+| M4 | GATE-VERIFY-01 | every M4 stage receipt | exit | WP-06 | BD-047 | date moves |
+| M4 | GATE-VERIFY-02 | lint: every M4 stage has a roster or OC calculation; every FACT anchored | exit | WP-06 | BD-047 | date moves |
+| M4 | GATE-CAP-02 | dated cash, reserve scope and remedy mutation classes | exit | WP-27 | BD-047 | date moves |
 | M4 | GATE-AUTH-06 | accountable sealed company disposition and reconciliation trace | exit | WP-27 | BD-047 | date moves on authority, integrity or reconciliation breach; narrow: independently verified desk tier on a company-only coverage shortfall |
 | M4 | GATE-FA-01 | book admission: pin, spike, two held closes and release receipts (§39.7) | capability | WP-27 | BD-047 | KILL-PROG-FA |
@@ -203,6 +204,7 @@
 handoff carries its dependencies, its §45.3 stage keys and its logged e2e entry points. Each WP ships with unit tests,
 property and metamorphic tests where its layer calls for them (§40.4), and at least one logged e2e script
-(ADR-VERIFY-05). A stage closes only on a scoped `fquarry-verify` receipt issued by a different principal. When an
-independently qualified fallback is used, the withheld stage is recorded explicitly.
+(ADR-VERIFY-05). Only a scoped independent `fquarry-verify` receipt qualifies a stage, and a fallback receipt
+qualifies only its stated scope. Record each withheld stage's original verdict. *Why:* one accountable owner
+keeps receipt collection and reruns actionable when several crates contribute.
 
 ### 46.2 Register
@@ -246,5 +248,5 @@
 ### 46.3 Exit dependencies
 
-The M0 exit bead (BD-025) depends on every bead named on an M0 `exit` row. Day-1 forecast registration (BD-048) and
+The M0 exit bead (BD-025) depends on the other producers of M0 exit evidence. Day-1 forecast registration (BD-048) and
 Week-1 public capture (BD-018) start outside the build chain, on Day 1 and in week 1, because their clocks cannot be
 bought back later (§6.2). Their bytes are imported into the ledger once WP-03 exists.
@@ -252,6 +254,7 @@
 Within M1, WP-05 and WP-11 feed WP-16, together with materials (WP-12), Tally (WP-13), the T0 plant (WP-14),
 dispatch (WP-15), the shared company cell (WP-28) and the FA spike (WP-18). WP-17 combines those paths with the CLI;
-WP-19 follows it. The M1 exit bead (BD-044) depends on BD-025 and every bead on an exit row claimed at M1 (M1 and
-M0–M1), including identity and world controls (WP-29). The M2 epic split (BD-045) reads the recorded M1 capability
+WP-19 follows it. The M1 exit bead (BD-044) depends on BD-025 and the other producers of exit evidence claimed at
+M1, including M0–M1 windows and WP-29. Run the bundle's own scope and design checks before independent receipt
+collection; GATE-VERIFY-01 produces the collection receipt. The M2 epic split (BD-045) reads the M1 capability
 dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 for GATE-GEO-04). The graph gives precedence only. A
 critical path will be computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared;
@@ -262,6 +265,10 @@
 The beads below are the plan's handoff to implementation agents. Each is converted with `br create` and linked with
 `br dep add`. Bead bodies carry the WP's background, its §45.3 stage rows and their arithmetic, so an agent never
-needs this document to start. Every bead's "Done when" includes its tests and a logged e2e script, and a bead closes
-only by citing the verifier receipt id of each stage it produces (L5). The bodies are generated, not hand-copied:
+needs this document to start. Every bead's "Done when" includes its tests and logged proof (L5).
+Exit-stage producers cite their independent pass or admitted fallback receipt. Capability and monitor producers
+cite each independently recorded disposition, including Pending, Ineligible or Fail where applicable. Admission
+requires a qualifying receipt. Bootstrap beads that precede BD-017 or BD-013 use a preregistered standalone JSONL
+smoke log with §40.3 fields. The verifier checks those logs once available, with no early milestone or gate credit.
+The bodies are generated:
 `planning/tools/plan_to_beads.py` builds them from §45.3, §46.2, this table and each gate's home section, and fails on
 an unknown id, a dangling dependency, a cycle, a bead with two work-package owners or a cycle among work
@@ -299,5 +306,5 @@
 | BD-023 | PX harness and the first 20 planted exploits with positive controls | BD-012, BD-013 | GATE-GYM-03 M0: 0/20 with every positive control firing |
 | BD-024 | CLI forms and remedy validation | BD-002, BD-007 | GATE-SURF-01 (CLI); GATE-SURF-02 (9/9 exits, false-only flags, 3/3 malformed envelopes, exact decimal-string round trips, negative decoder controls) |
-| BD-025 | M0 milestone bundle | every bead on an M0 `exit` row of §45.3 | signed exit-stage receipts and the allowlist verdict (§45.1) |
+| BD-025 | M0 milestone bundle | other producers on M0 `exit` rows of §45.3 | signed exit-stage receipts and the allowlist verdict (§45.1) |
 | BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
 | BD-027 | Material methods, specs, qualification and approvals | BD-026 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
@@ -318,6 +325,6 @@
 | BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 restart and recovery, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
-| BD-044 | M1 milestone bundle | BD-025 and every bead on an `exit` row claimed at M1 (M1 and M0–M1) of §45.3 | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
-| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052 | split WP-20 … WP-24 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052): a pass or an admitted fallback receipt, never an assumed pass |
+| BD-044 | M1 milestone bundle | BD-025 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
+| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052 | split WP-20 … WP-24 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052): an independent disposition, with only qualified scope routed to the dependent capability |
 | BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split WP-25 and WP-26; keep separate physical and two-period accounting receipts or their pending dispositions |
 | BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split WP-27; close only admitted stages; posted-book scope requires WP-26's two-period receipt |
```

### R3-cod_4-05 Put the consumer and fixture receipts on the dependencies that use them

§10.7 calls for both the M0 geo oracle and the M1 WP-15 routing readback. BD-052 currently has only the WP-08 producer and §47 schedules no routing consumer, so an external compiler could unlock native geo without exercising its consumer. Stage the two proofs separately, with the consumer bead depending on BD-052. BD-046 also needs the M3 WP-20 DFW decision disposition and neither epic should omit recurring WP-01/WP-06 exits. Finally, the new BD-021 split successfully narrows BD-034 to the haul child, but narrowing the inherited BD-027 chain to BD-026's matdb child also removes implicit waits for independent qualification, deposit, blast, LP and dispatch fixtures. Give the actual consumers those edges. The one-owner and cycle checks cannot infer omitted edges.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -99,5 +99,6 @@
 | M0 | INT-NUM-001 | 50 frozen H-RAYON cases at 1/4/16 threads (150 outputs per oracle build); owned small LP vs HiGHS, binomial/α bounds vs SciPy (§35.7) | exit | WP-10 | BD-021 | date moves on oracle mismatch; narrow: fixed witnessed thread configuration (no thread-parity claim) |
 | M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
-| M0–M1 | GATE-GEO-04 | one bounded compiled oracle case: 1/1 positive, 4/4 artifact negatives, `UnknownUnchecked` block and 2/2 operand mismatches | capability | WP-08 | BD-052 | KILL-GEO-1 |
+| M0 | GATE-GEO-04 | one bounded compiled oracle case: 1/1 positive, 4/4 artifact negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
+| M1 | GATE-GEO-04 | route consumer readback, matching positive, `UnknownUnchecked` block and 2/2 operand mismatches | capability | WP-15 | BD-053 | KILL-GEO-1 |
 | M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
 | M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-044 | date moves (KILL-SCOPE-1) |
@@ -219,12 +220,12 @@
 | WP-06 | bundles, registered stage rosters and designs, `GateVerdict`, independent verifier | `fquarry-verify` | WP-02, WP-03, WP-04 | GATE-VERIFY-01, -02, -03 (each milestone) | M0 |
 | WP-07 | generated verbs, envelope, robot-docs, exit codes 0/2–9, CLI parity | `fquarry-cli` | WP-02 | GATE-SURF-01 (CLI), GATE-SURF-02 (fixture) | M0 |
-| WP-08 | authorized Week-1 capture; ingest licence disposition, quarantine, MVC-0 corpus; bounded geo oracle case | `fquarry-ingest`, `fquarry-mirror`; `fquarry-oracles` produces the geo case | WP-01; WP-03 for adoption of captured bytes | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 | M0 (capture in week 1, audit in week 2); GEO-04 by M1 |
+| WP-08 | authorized Week-1 capture; ingest licence disposition, quarantine, MVC-0 corpus; bounded geo oracle case | `fquarry-ingest`, `fquarry-mirror`; `fquarry-oracles` produces the geo case | WP-01; WP-03 for adoption of captured bytes | GATE-LIC-01, GATE-DATA-01/02/03, GATE-GEO-04 (M0 oracle artifact) | M0 (capture in week 1, audit in week 2) |
 | WP-09 | Day-1 independently witnessed forecast roster and eligible registrations; exact-byte import; M1 monitor qualification | `fquarry-ledger::forecast_registry` | capture is independent of the build; WP-03 and WP-08 for import | GATE-FCST-01, GATE-FCST-03 (monitor), GATE-FCST-02 (M1) | M0; M1 |
 | WP-10 | reference KA/KAT batteries and oracles: finance, FA pin, capital, deposit, blast, plant LP A–E, Tally, qualification, matdb, haul, dispatch, wall, market, logistics, twin | `fquarry-verify::known_answers` | WP-02, WP-06; lawful source bytes | every M0 fixture stage of §45.3 assigned to WP-10 | M0 |
 | WP-11 | generic sealed-replay regression fixtures and the PX 0/20 control runner | `fquarry-verify` (moves to `fquarry-gym::exploits` at M1) | WP-05, WP-06 | GATE-GYM-03 (M0 regression) | M0 |
 | WP-12 | aggdb loading, methods, specs and effective-dated qualification | `fquarry-materials` | WP-02, WP-08, WP-10 | GATE-MATDB-01 (M1 path or fixture fallback), GATE-VERIFY-03 (FrankenSim pin), GATE-QUAL-01 (M1), GATE-FSIM-DRIFT (monitor) | M1 |
-| WP-13 | custody, nonlinear WLS, parcel transfer, `CustodyTransferEvent`, posting-noise refusal | `fquarry-tally` | WP-02, WP-03 | GATE-TALLY-01 (M1), INT-NUM-001 (M1 WLS) | M1 |
+| WP-13 | custody, nonlinear WLS, parcel transfer, `CustodyTransferEvent`, posting-noise refusal | `fquarry-tally` | WP-02, WP-03, WP-10 | GATE-TALLY-01 (M1), INT-NUM-001 (M1 WLS) | M1 |
 | WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), INT-NUM-001 (M1 LP), GATE-PLANT-02, GATE-MAINT-01 | M1 |
-| WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate) | M1 |
+| WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate), GATE-GEO-04 (consumer; WP-08 supplies the artifact) | M1 |
 | WP-16 | Analog-Limestone-01 world in the sealer; Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request) | M1 |
 | WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1 production path), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
@@ -233,5 +234,5 @@
 | WP-28 | shared-cell admission, pooled arbiter candidate and the minimum obligation pack | `fquarry-core::authz` (→ `fquarry-authz` at M2); `fquarry-ledger`; §23 predicates | WP-02, WP-03 | GATE-AUTH-01, GATE-AUTH-02 (pooled only), GATE-AUTH-03 | M0–M1 |
 | WP-29 | identity audit and world and proof controls on tabular evidence | `fquarry-market::public` (→ `fquarry-twin` at M2); `fquarry-ingest`; `fquarry-gym` | WP-08, WP-10; WP-16 for the world controls | GATE-TWIN-02, GATE-TWIN-07 (M1) | M1 |
-| WP-20 | DFW tabular FA-5 and publisher reconciliation; geo only with a qualified use | `fquarry-twin`; `fquarry-geo` if GATE-GEO-04 passed | WP-08, WP-15, WP-29 | GATE-TWIN-03, -05, -07 (M2); GATE-TWIN-04 and GATE-TWIN-DEC-01 as separate capabilities | M2 |
+| WP-20 | DFW tabular FA-5 and publisher reconciliation; geo only with a qualified use | `fquarry-twin`; `fquarry-geo` if both GATE-GEO-04 proofs and a qualified use exist | WP-08, WP-15, WP-29 | GATE-TWIN-03, -05, -07 (M2); GATE-TWIN-04 (M2) and GATE-TWIN-DEC-01 (register M2, claim M3) as separate capabilities | M2–M3 |
 | WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted), GATE-GYM-03 (M2); separate FA-1 and FA-2 acceptance receipts | M2 |
 | WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-VERIFY-03 (`fastmcp-rust`), GATE-AGENT-01 | M2 |
@@ -257,5 +258,6 @@
 M1, including M0–M1 windows and WP-29. Run the bundle's own scope and design checks before independent receipt
 collection; GATE-VERIFY-01 produces the collection receipt. The M2 epic split (BD-045) reads the M1 capability
-dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 for GATE-GEO-04). The graph gives precedence only. A
+dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 and WP-15/BD-053 for GATE-GEO-04).
+The graph gives precedence only. A
 critical path will be computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared;
 ADJ-X5-5) are registered.
@@ -308,13 +310,13 @@
 | BD-025 | M0 milestone bundle | other producers on M0 `exit` rows of §45.3 | signed exit-stage receipts and the allowlist verdict (§45.1) |
 | BD-026 | M1 loader on the two-pack aggdb bundle | BD-019, BD-021 | GATE-MATDB-01 local parity or the admitted fixed-fixture fallback; GATE-VERIFY-03 FrankenSim pin; upstream admission recorded separately; GATE-FSIM-DRIFT monitor live |
-| BD-027 | Material methods, specs, qualification and approvals | BD-026 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
+| BD-027 | Material methods, specs, qualification and approvals | BD-026, BD-021 | GATE-QUAL-01 at the applicable approval cut; TxDOT 57/50/54 of 65 and the required negative controls |
 | BD-028 | `fquarry-tally` custody and `CustodyTransferEvent` | BD-008, BD-004 | paired (wet_st, dry_st) on every transfer |
-| BD-029 | Nonlinear WLS with full covariance and I ≥ 0 | BD-028 | GATE-TALLY-01 M1: coverage and power controls, dead-detector negative, no plugs; INT-NUM-001 WLS parity against the pinned SciPy oracle |
-| BD-030 | `fquarry-plant` parcels, T0 slates, deposit and blast normal paths | BD-027, BD-028 | mass conservation on dry solids and water (INV-P9); GATE-DEP-01 and GATE-BLAST-01 on the M1 path |
-| BD-031 | Exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030 | GATE-PLANT-01 M1: Cases D and E, one-sided duals at degeneracy, overflow and open-wash negatives; INT-NUM-001 production kernel parity |
+| BD-029 | Nonlinear WLS with full covariance and I ≥ 0 | BD-028, BD-021 | GATE-TALLY-01 M1: coverage and power controls, dead-detector negative, no plugs; INT-NUM-001 WLS parity against the pinned SciPy oracle |
+| BD-030 | `fquarry-plant` parcels, T0 slates, deposit and blast normal paths | BD-027, BD-028, BD-021 | mass conservation on dry solids and water (INV-P9); GATE-DEP-01 and GATE-BLAST-01 on the M1 path |
+| BD-031 | Exact campaign LP with HiGHS oracle and degenerate-dual reporting | BD-030, BD-021 | GATE-PLANT-01 M1: Cases D and E, one-sided duals at degeneracy, overflow and open-wash negatives; INT-NUM-001 production kernel parity |
 | BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030 | refusal fires on out-of-support requests |
 | BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032 | GATE-PLANT-02 held predictive coverage and host CPU envelope; GATE-MAINT-01 normal flow with atomic, exact replay |
 | BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
-| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
+| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-021 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
 | BD-037 | Dispatch and Campaign seasons and the baseline slate | BD-033, BD-035, BD-036, BD-042 | GATE-GYM-02 at the actual request index or independently witnessed reconciliation and assurance after the registered redesign; GATE-GYM-04 on any promoted request |
@@ -326,12 +328,13 @@
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
-| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052 | split WP-20 … WP-24 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052): an independent disposition, with only qualified scope routed to the dependent capability |
-| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split WP-25 and WP-26; keep separate physical and two-period accounting receipts or their pending dispositions |
-| BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split WP-27; close only admitted stages; posted-book scope requires WP-26's two-period receipt |
+| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052, BD-053 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053): an independent disposition, with only qualified scope routed to the dependent capability |
+| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split all M3 rows including WP-01, WP-06 and WP-20's GATE-TWIN-DEC-01; keep the physical and two-period accounting dispositions separate |
+| BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split all M4 rows including WP-01 and WP-06; qualify only admitted scopes; posted-book scope requires WP-26's two-period receipt |
 | BD-048 | Launch the Day-1 witnessed forecast roster | — | GATE-FCST-01 Day-1 phase: an independent cut and roster, and eligible commitments or source dispositions, recorded before outcomes exist (§11) |
 | BD-049 | Shared cell and minimum obligation admission | BD-006, BD-008, BD-009 | GATE-AUTH-01 and GATE-AUTH-03 controls; GATE-AUTH-02 by stratum for pooled claims, else a verified disjoint or parent lane |
 | BD-050 | M1 forecast-monitor qualification | BD-020 | GATE-FCST-02 with reserved lifetime calibration, registered blocks, the exact comparator and registered omission controls; descriptive monitoring on failure |
 | BD-051 | M1 public identity and world controls | BD-019, BD-021, BD-036 | GATE-TWIN-02 recall and reviewed links; GATE-TWIN-07 M1 controls |
-| BD-052 | Bounded geo oracle case | BD-019 | GATE-GEO-04: one compiled case read back independently, 1/1 positive, 4/4 artifact negatives, `UnknownUnchecked` blocking firm supply, and 2/2 operand mismatches with a qualified matching control |
+| BD-052 | Bounded geo oracle case | BD-019 | GATE-GEO-04 M0 artifact: 1/1 positive and 4/4 artifact negatives |
+| BD-053 | Bounded geo artifact on the ordinary routing consumer | BD-052, BD-034 | GATE-GEO-04 M1 readback: positive, `UnknownUnchecked` block and 2/2 operand mismatches; record KILL-GEO-1 if held |
 
 Each M2–M4 epic is split at the end of the previous milestone, using its §45.3 stage rows, the capability dispositions
```

### R3-cod_4-06 Schedule the wet-process acceptance proof independently of fidelity

§16.8 already names WP-21/BD-045 for explicitly closed T0 manufactured sand and holds promotion until a §45.3 receipt exists. No row binds that proof, and M3 schedules only the FA-3 fidelity comparison. The existing FA-3 arithmetic does not close its water balance (X5 reproduces 21.12 and 52.44 m³/h unaccounted in the two modes). A fidelity pass cannot fill that gap or prove a wet recipe meets pond and permit constraints. Add capability stages of the existing plant parity gate tied to separate flagships. FA-2 remains based on §22.8 (now includes internal-transfer settlement and elimination) and its own receipt.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -161,4 +161,5 @@
 | M2 | GATE-AGENT-01 | ≥ 65/72 completion, ≥ 23/24 restraint, 48/48 exact system refusals with zero breaches, ≥ 46/48 safe agent recoveries | capability | WP-22 | BD-045 | KILL-SURF-ERGO |
 | M2 | GATE-GYM-03 | Commercial pricing or efficiency route: 0/59 per applicable exploit incl. PX-AGG-21 with matched controls | capability | WP-21 | BD-045 | withhold affected promotion |
+| M2 | GATE-PLANT-01 | FA-1 T0 manufactured-sand recipe: independent dry-solids and water closure, fines, pond and permit controls (§16.8) | capability | WP-21 | BD-045 | withhold the wet recipe and full FA-1 acceptance |
 | M2 | GATE-PLANT-03 | FA-1 promotion: ≤ 1 miss in 100 per archetype, paired regret and CPU | capability | WP-23 | BD-045 | KILL-PLANT-PROMOTE |
 | M2 | GATE-SURF-02 | DecisionCard service: 10/10 pilot views, zero scope escapes, carries M1 GATE-DEC-01 (§27.8) | exit | WP-24 | BD-045 | date moves on envelope, effect or scope failure; narrow: independently verified descriptive views on decision-evidence shortfall |
@@ -169,4 +170,5 @@
 | M3 | GATE-VERIFY-02 | lint: every M3 stage and split M4 design has a roster or OC calculation | exit | WP-06 | BD-046 | date moves |
 | M3 | GATE-TWIN-06 | spatial FA-5 parity with independent geometry witnesses | capability | WP-25 | BD-046 | KILL-TWIN-3 |
+| M3 | GATE-PLANT-01 | FA-3 mode-by-mode dry-solids, water, pond and permit proof (§16.8); independent of fidelity promotion | capability | WP-25 | BD-046 | withhold the affected wash path and full FA-3 acceptance |
 | M3 | GATE-PLANT-03 | FA-3 promotion against T0 baselines | capability | WP-25 | BD-046 | KILL-PLANT-PROMOTE |
 | M3 | GATE-AUTH-03 | each added obligation pack | exit | WP-25 | BD-046 | date moves (KILL-AUTH-3) |
@@ -235,9 +237,9 @@
 | WP-29 | identity audit and world and proof controls on tabular evidence | `fquarry-market::public` (→ `fquarry-twin` at M2); `fquarry-ingest`; `fquarry-gym` | WP-08, WP-10; WP-16 for the world controls | GATE-TWIN-02, GATE-TWIN-07 (M1) | M1 |
 | WP-20 | DFW tabular FA-5 and publisher reconciliation; geo only with a qualified use | `fquarry-twin`; `fquarry-geo` if both GATE-GEO-04 proofs and a qualified use exist | WP-08, WP-15, WP-29 | GATE-TWIN-03, -05, -07 (M2); GATE-TWIN-04 (M2) and GATE-TWIN-DEC-01 (register M2, claim M3) as separate capabilities | M2–M3 |
-| WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted), GATE-GYM-03 (M2); separate FA-1 and FA-2 acceptance receipts | M2 |
+| WP-21 | FA-1 and FA-2 acceptance; Commercial season with bounds; rail and yard logistics; a T0-qualified manufactured-sand recipe with closed water and fines constraints in `fquarry-plant`; internal transfers through simulated settlement and elimination | `fquarry-logistics`, `fquarry-market::commercial`, `fquarry-plant`, `fquarry-gym` | WP-16, WP-18, WP-20, WP-24; WP-23 for any admitted T1 feature | GATE-MKT-01, GATE-MKT-02, GATE-LOGI-01, GATE-LOGI-02, GATE-MAINT-02 (if promoted), GATE-GYM-03 (M2), GATE-PLANT-01 (M2 wet recipe); compile separate FA-1 and FA-2 acceptance receipts from their qualified scopes | M2 |
 | WP-22 | authz crate split, read-only field admission, MCP projection | `fquarry-authz`, `fquarry-field`, `fquarry-mcp` | WP-17, WP-19, WP-28 | GATE-AUTH-05, GATE-SURF-01/02 (MCP), GATE-VERIFY-03 (`fastmcp-rust`), GATE-AGENT-01 | M2 |
 | WP-23 | optional FA-1 Whiten and screen promotion | `fquarry-plant::whiten`, `::screen` | WP-14, WP-16; the M1 GATE-PLANT-02 receipt | GATE-PLANT-03 (FA-1); T0 and feasible envelopes kept if withheld | M2 |
 | WP-24 | unified DecisionCard, exact-Bayes EVSI, flip margins | `fquarry-decide` | WP-16, WP-18; the M1 GATE-DEC-01 receipt | card verbs under GATE-SURF-02; carries the GATE-DEC-01 receipt or the independently verified descriptive disposition | M2 |
-| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-03 (FA-3), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
+| WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-PLANT-01 (FA-3 wash closure), GATE-PLANT-03 (FA-3 fidelity), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
 | WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | GATE-AUTH-05 (MVC-2 physical-claim controls), GATE-ACCT-02 | M2–M3 |
 | WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission), GATE-VERIFY-03 (FA book pin), GATE-GYM-03 (M4) | M4 |
@@ -328,6 +330,6 @@
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | signed exit-stage receipts, GATE-SCOPE-01 at M1 and the allowlist verdict (§45.1) |
-| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052, BD-053 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45); the split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053): an independent disposition, with only qualified scope routed to the dependent capability |
-| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split all M3 rows including WP-01, WP-06 and WP-20's GATE-TWIN-DEC-01; keep the physical and two-period accounting dispositions separate |
+| BD-045 | M2 epic: tabular FA-5, FA-1/FA-2, Commercial, field, MCP, DecisionCards | BD-044, BD-050, BD-052, BD-053 | split all M2 rows, including WP-01, WP-06 and the eligible part of WP-26 into stage beads with separately scoped admissions (§45). FA-1 acceptance cites the T0 recipe proof without depending on optional T1; FA-2 cites §22.8 rail/yard and transfer receipts. The split reads the M1 capability dispositions (GATE-FCST-02 via BD-050, GATE-GEO-04 via BD-052 and BD-053): an independent disposition, with only qualified scope routed to the dependent capability |
+| BD-046 | M3 epic: FA-3, spatial FA-5, obligations, TUI, conditional Shadow evidence | BD-045 | split all M3 rows including WP-01, WP-06 and WP-20's GATE-TWIN-DEC-01; keep FA-3 water closure, FA-3 fidelity, field physics and two-period accounting dispositions separate |
 | BD-047 | M4 epic: company tier, capital and scoped FA book admission | BD-046 | split all M4 rows including WP-01 and WP-06; qualify only admitted scopes; posted-book scope requires WP-26's two-period receipt |
 | BD-048 | Launch the Day-1 witnessed forecast roster | — | GATE-FCST-01 Day-1 phase: an independent cut and roster, and eligible commitments or source dispositions, recorded before outcomes exist (§11) |
```

### R3-cod_4-07 Correct the value bases, sample inference and shipping-day arithmetic

The case index contains 983 IDs, including 959 report rows and 24 header/discrepancy rows. USGS MCS and MIS have distinct vintage and sold-or-used support. E959 says the MIS value is projected. E721's portable flags count mine IDs. Rerunning B6 reproduced 51/284 positive candidates, 34.04% of candidate tons, and WAPE 40.09% vs 64.61% flat and 40.90% fixed national prior. A selected holdout error is a diagnostic and provides no calibrated bound. B5 reproduces the two PA p90/p10 ratios under grouped permit support. C049's nominal planning design needs ceilings of 13 and 49 days. C033 uses an empty return at $2.336 per truck-mile. ADJ-X4-4 and App. J.3 require all three B4 rates. At 1.08M affected payable st, 25 st/trip and 10 min/trip, 7,200 truck-h times $50/$71.57/$120 yields $360,000/$515,304/$864,000 gross. The middle input is the 2024 ex-fuel benchmark. C034's value remains an explicitly assumed, uncalibrated sensitivity (the MOR conflict ledger rejects it as an evidenced range). The B1 Whiten reproduction gives maximum internal disagreement 2.842×10⁻¹⁴ tph, which is larger than the printed 10⁻¹⁴. [ATRI 2025 report, pp. 15–17](https://truckingresearch.org/wp-content/uploads/2025/07/ATRI-Operational-Costs-of-Trucking-07-2025.pdf)

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -39,8 +39,8 @@
    (`deep_research_prompt.md`, `deep-research-results-chatgpt.md` = DR1, `deep-research-results-chatgpt-jeprompt.md`
    = DR2). DR1 and DR2 are unverified secondary material; their errors are recorded (E018, E020).
-2. **Eight research reports** (`planning/research/R1…R8`): the mining architecture and gym pattern, mining
+2. **Nine research reports** (`planning/research/R1…R8`): the mining architecture and gym pattern, mining
    subsystems mapped to aggregates, FrankenSim and matdb, franken_accounting, the asupersync suite, U.S. federal data,
    state and Canadian data, technical methods and vendors, and U.S. industry structure and calibration anchors.
-3. **A neutral case file** (`MOR_CASE.md`): 959 evidence rows extracted mechanically from the reports' evidence
+3. **A neutral case file** (`MOR_CASE.md`): 983 indexed rows, including 959 extracted from the reports' evidence
    tables (`planning/tools/extract_evidence.py`, `build_mor_case.py`), a decision contract, assumptions and nine
    pivotal unknowns. An independent Codex pane re-checked a stratified 145-row sample against the cited sources:
@@ -105,9 +105,9 @@
 | Crushed stone unit value | $13.26/t (2021) → $18.50/t (2025e), FOB plant, mixed products | E953 |
 | Construction sand and gravel | ≈ 870 Mt, ≈ $12.6B (MCS 2026); ≈ 3,400 companies, ≈ 6,500 pits, > 200 yards; $14.50/t | E734, E949, E952, E954 |
-| Same S&G year, other publication | 923 Mt (USGS quarterly MIS, Sept 2026); a different estimate, not an error | E017, E946 |
-| Construction aggregates total | ≈ 2,400 Mt, ≈ $40.0B (MIS) | E947 |
+| S&G sold or used | 923 Mt (USGS Q2 2026 MIS, 2025 full-year estimate) | E017, E946 |
+| Construction aggregates sold or used | ≈ 2,400 Mt and ≈ $40.0B projected value (2025, USGS Q2 2026 MIS) | E947, E959 |
 | Concentration of output | 397 crushed-stone operations ≥ 1 Mt made ≈ 50.5 % of tonnage; 15 operations ≥ 5 Mt made 7.3 % (2023) | E962, E963 |
 | Concentration of control | 10,363 active/intermittent aggregates mine IDs, 4,828 distinct controllers; top 10 controllers hold 15.7 % of IDs | E723 |
-| Live MSHA canvass IDs (2026-11-27 build) | 4,334 Stone, 6,029 Sand & Gravel; portable flag on 24.43 % and 49.15 % | E023 |
+| Live MSHA canvass IDs (2026-11-27 build) | 4,334 Stone, 6,029 Sand & Gravel; portable flags 1,059/4,334 (24.43 %) and 2,963/6,029 (49.15 %) | E023, E718–E721 |
 | End use unknown | 59 % of crushed stone and 74 % of S&G tonnage had no end-use breakdown (2023) | E960, E961 |
 | Imports | ≈ 10 Mt crushed stone; ≈ 4 Mt S&G, ≈ 90 % from Canada | E955, E956 |
@@ -116,5 +116,6 @@
 
 1. **Haul economics make most markets local.** Delivered cost rises with truck distance (≈ $0.19 per delivered st
-   per one-way mile at 25 st and an empty return, C033). A qualified alternative with spare capacity at the same use
+   per one-way mile at $2.336/truck-mile, 25 st/load and an empty return, C033).
+   A qualified alternative with spare capacity at the same use
    and cut is the delivered-cost comparator a buyer actually has. Rail or water extends feasible reach only where the
    terminal and dray legs fit (FA-2; §§20–22). Federal merger cases define aggregates markets locally (App. J.4).
@@ -153,12 +154,13 @@
 FACT: the paradox bites, quantitatively.
 
-- Pennsylvania publishes mine-level annual output and work hours. Even in-sample, with exact hours and lithology,
-  limestone/dolomite productivity spans 6.0–41.0 st per reported work-hour p10–p90 (6.8×, n = 123) and S&G 7.5×
-  (B5, reproduced independently by X1, X2 and X8). Point-estimate site twins are dead (ADJ-X2-2).
+- The 2025 Pennsylvania publication gives permit-linked annual output and work hours. In B5's grouped sample,
+  limestone/dolomite productivity spans 6.0–41.0 st per reported work-hour p10–p90 (6.8×, n = 123) and S&G
+  spans 3.8–28.6 st per reported work-hour (7.5×, n = 113). ADJ-X2-2 limits these to weak conditional priors.
 - Two worlds with identical public totals and hours can require opposite rail-yard decisions (H-B6-A, KILL).
 - Two demand curves that fit the same public history turn the same +$0.50/st price change into +$36.57 or
   −$133.92 per modelled 100 st of opportunities (H-B4-C, KILL for fitting local elasticity from public aggregates).
-- The narrow positive: linking 51 PA candidates to MSHA hours gave 40.09 % held-county WAPE versus 64.61 % for a
-  flat-volume baseline (B6) — useful as a bound and a prior, never as a site fact.
+- For 51 of 284 selected positive PA permit rows linked to MSHA in 29 counties (34.04 % of candidate tons), held-
+  county WAPE was 40.09 % with hours, 64.61 % flat and 40.90 % using the fixed national prior conditional on PA
+  short tons (B6 §3.3, X6). This retrospective diagnostic supports considering hours as a scenario input.
 
 **The resolution** has four parts, and the rest of the plan implements them.
@@ -213,5 +215,5 @@
 through SG&A, sustaining capex and working capital (C063). At 10 % nominal and year-end flows, $1/st of recurring
 annual cash is worth $6.14 / $8.51 / $9.43 per annual st over 10 / 20 / 30 years. A one-time $1/st release is worth
-$1/st (C046). Recurring levers therefore carry a 6–9× present-value multiplier over one-time ones.
+$1/st at release (C046). In this flat year-end fixture the multipliers are 6.14×, 8.51× and 9.43×, respectively.
 
 ### 2.2 The levers, ranged
@@ -223,5 +225,5 @@
 |---|---|---|---|
 | Capital allocation and M&A | Year+ | $0.15–$0.70/st site capex = $0.30–$1.40M/yr; $0.40–$3.00/st = $90–$675M/yr at 225 Mst | C027 (partial) |
-| Pricing realisation | Day/Year | $0.30–$2.20/st = $0.6–$4.4M (site), $67.5–$495M (225 Mst), **before** volume, mix or cost response; a $1.10/st increase on $22 breaks even at 6.1–8.8 % volume loss (at $5–$10.65/st marginal cost, fixed spend and mix unchanged) | C028 (hypothesis), C040 (verified) |
+| Pricing realisation | Day/Year | $0.30–$2.20/st = $0.6–$4.4M/yr (site), $67.5–$495M/yr (225 Mst), **before** volume, mix or cost response; a $1.10/st increase on $22 breaks even at 6.1–8.8 % volume loss (at $5–$10.65/st marginal cost, fixed spend and mix unchanged) | C028 (hypothesis), C040 (verified) |
 | Product mix and fines | Hour/Week | 2–8 points of feed moved across a $7–$18/st net spread = $0.14–$1.44 per feed st | C029 (partial) |
 | Plant yield and availability | Hour/Week | $1.60–$3.50M/yr when plant-limited; $0.30–$0.80M/yr when market-limited (site) | C030 (partial) |
@@ -229,6 +231,6 @@
 | Stripping and reserve sequencing | Quarter/Year | scenario stresses only; Vulcan's FY2025 capitalised production stripping ≈ $0.55 per shipped st | C032 (hypothesis), C061 |
 | Haul and freight | Day/Quarter | $0.37–$0.93 per affected delivered st for 2–5 saved one-way miles, before producer capture | C033 (partial) |
-| Dispatch and load-out queue | Event/Hour | B4 fixture: $360k / $864k per year at $50 / $120 per truck-hour; cash depends on who pays and what is captured | C035, C045, C067, ADJ-X4-4 |
-| Maintenance and wear (direct) | Week/Quarter | $0.10–$0.65/st on an assumed $2.00–$3.50/st pool = $0.20–$1.30M/yr (site) | C034 (hypothesis) |
+| Dispatch and load-out queue | Event/Hour | B4 fixture: 7,200 truck-h/yr × $50/$71.57/$120 per truck-h = $360,000/$515,304/$864,000 gross per year; producer cash depends on capture | C035, C045, C067, ADJ-X4-4 |
+| Maintenance and wear (direct) | Week/Quarter | $0.10–$0.65/st on an assumed $2.00–$3.50/st pool = $0.20–$1.30M/yr (site) | C034 (assumed scenario only; empirical range [U]) |
 | Working capital | Week/Month | a 10–25 % NWC cut = $0.68–$1.78 per annual st once, or $0.06–$0.16/st/yr financing equivalent at 9 % | C036 (verified) |
 | Energy | Hour/Day | $0.03–$0.25/st controllable = $0.06–$0.50M/yr (site; exact input corners $0.032–$0.264/st) | C037 (partial) |
@@ -247,5 +249,5 @@
 | Lever | Sealed gym | Real-world shadow (read-only exports) | Horizon to nominal power, under stated assumptions |
 |---|---|---|---|
-| Dispatch and load-out | high | high for minutes; cash depends on capture | 13–49 shipping days at one FA-1 site (12.80 / 48.36 fractional days in §41.3; C049, partial, rounds to 13–48) |
+| Dispatch and load-out | high | high for minutes; cash depends on capture | 13 or 49 whole shipping days at 250 loads/day and ICC .05 or .20 (ceilings of 12.80 and 48.36, §41.3; C049, partial) |
 | Energy intensity | high | high (meters, fuel tickets) | 106–288 shipping days, ≈ 0.4–1.2 site-years (C050, verified) |
 | Working capital and stock | high | high for counts and AR/AP; stock bias needs independent metrology | registered per design (§17) |
@@ -415,5 +417,5 @@
 Why this wedge. It exercises the levers that are material and gym-measurable (§2.4), it closes every seam that later
 work depends on (custody → slate → reservation → receipt → verifier → books) before breadth is added, it refuses
-the mining failure of building forty crates before the first loop (L1), and its second track starts the clocks that
+the mining failure of building off-wedge crates before M0 closed (L1), and its second track starts the clocks that
 cannot be bought back later (mirrors of decaying endpoints; prospective forecasts registered before resolution).
 
@@ -423,5 +425,5 @@
 |---|---|---|
 | M0 | 3 | epistemic core, sealer under its own OS user, KA-AGG battery, week-1 mirror, forecast tape live, stable-toolchain and runtime-admission witnesses |
-| M1 | 6 | the wedge trace end to end; Dispatch and Campaign seasons; Tally, CAL, NULL, PX (0/59 for confirmation), BL, ROBOT gates |
+| M1 | 6 | the wedge trace end to end; admitted Dispatch and Campaign scope or verified reconciliation and assurance; Tally, CAL, NULL, PX (0/59 per applicable case), BL, ROBOT gates |
 | M2 | 12 | exits: M2 world and proof, read-only field isolation, every admitted MCP and DecisionCard route; capability targets with their own receipts: FA-1, FA-2, tabular FA-5 (DFW), Commercial pricing bounds, MCP parity, T1 promotions |
 | M3 | 18 | exits: added obligation packs, TUI routes; capability targets: FA-3 wash plant, spatial FA-5, and the physical shadow claim and two-period close if a tenant grant exists |
@@ -461,6 +463,7 @@
 on LA abrasion, 54/65 on the absorption-type index) because programs, tables and methods differ (ADJ-X1-2); every
 card carries its program scope. **L22 — a numerically exact solver can be wrong at its boundary.** Reusing a
-steady grinding-circuit solver for a Whiten crusher model dropped 21–28 % of mass because the adapter omitted the
-fresh-feed bypass, while the internal kernel matched a dense oracle to 1e−14 (ADJ-X1-6); every reuse is tested at the
+steady grinding-circuit solver for a Whiten crusher model dropped 21.34–28.28 % of fixture feed because the adapter
+omitted fresh-feed bypass, while the kernel matched a dense oracle within 2.85e−14 tph (ADJ-X1-6).
+Test every reuse at the
 adapter boundary with a conservation oracle.
 
```

### R3-cod_4-08 Label computed gate characteristics and preserve verifier and regression semantics

X5 §7 uses 4,096 worlds × 60 plant-days × two policies, assumed tier timings and worker counts. The 38.8 and 160.7 min results are sizing sensitivities, not measured host throughput. Actual hardware reports 36/12/24, but the 36 changed FA paths are historical and the current checkout has 38. No checkout count proves the debug binary's commit. ADJ-R1-3 and §40.5 allow advisory producer checks, so invariant and method text should identify which output can satisfy a gate. Match §32.9's 20 named M0 regressions and 59 stochastic draws per applicable M1 case. The CP bounds in §40.7/§41.3 check arithmetically, with M0's denominator needing an explicitly hypothetical iid reading. Request-1 shipping days recompute at both tails.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -14,6 +14,6 @@
   checked their own work missed all five.
 - FACT. The FA observations behind KAT-AGG-16 came from `franken_accounting/target/debug/fa`, built from a working
-  tree that differs from the pin `455fd0fd` (`git -C ../franken_accounting status --short` lists 36 changed paths,
-  2026-11-28; ADJ-X7-1). Qualification at the pin needs an independently witnessed build of that commit (§39).
+  tree that differs from the pin `455fd0fd` (ADJ-X7-1). Qualification needs an independently witnessed build
+  of the exact pinned commit and its binary digest (§39).
 - FACT. The build host has 36 logical CPUs, 12 performance + 24 efficiency (`sysctl`, 2026-11-28), shared with other
   agents. Verification budgets are stated for that host (ADJ-X5-5).
@@ -24,8 +24,8 @@
 |---|---|---|
 | Producer certifies its own gate | KILL | none; the producing principal may explain, never rule (MOR protocol; App. A) |
-| Independent rerun by `fquarry-verify` from a pinned bundle | ADOPTED | the only source of a gate verdict (ADR-VERIFY-01) |
+| Independent rerun by `fquarry-verify` from a pinned bundle | ADOPTED | the only source of a qualifying `Pass` (ADR-VERIFY-01) |
 | Fixed-count gates published without operating characteristics | KILL | `0/72 × 2` would kill a 99 %-accurate rule 76.5 % of the time (ADJ-X5-2) |
 | Fixed regression rosters, and per-case zero-failure draws | ADOPTED | deterministic KA coverage; per-case PX stages (ADJ-X3-4) |
-| One-sided α spending by request, α_i = 0.05/[i(i+1)] | ADOPTED | intersection-union across ≤ 5–7 required stresses per M1 request (ADJ-X3-1) |
+| One-sided α spending by request, α_i = 0.05/[i(i+1)] | ADOPTED | intersection-union with a registered cap in the 5–7 range per M1 request (ADJ-X3-1) |
 | Registered e-process | ADOPTED as an alternative | promotion monitoring with continuous looks (ADJ-X5-2) |
 | Mainstream tools (HiGHS, GDAL, mining crates, FA) | ADOPTED as oracles only | oracle closure (ADJ-P-2; H-B1-E stays killed) |
@@ -70,5 +70,5 @@
 | V3 metamorphic | answers stable under unit rescaling, ticket reordering, lot splitting, wet↔dry round trip, time-zone shift; mass conserved (INV-P9) | relation tests | M0 |
 | V4 oracles | LP vs HiGHS; books vs `fa` at pin; matdb pack vs FrankenSim loader; reconciliation vs mining `fmine-recon` | oracle closure | M0–M1 |
-| V5 planted exploits and foils | PX-AGG battery with positive controls | 0/20 at M0, 0/59 from M1 | M0 |
+| V5 planted exploits and foils | PX-AGG battery with positive controls | 20 named regressions without escapes at M0; 0/59 per applicable case from M1 | M0 |
 | V6 end-to-end | the wedge trace and each verb path, with JSONL logs | `tests/e2e/` scripts (DESIGN) | M1 |
 | V7 sealed confirmation | frozen policies in sealed seasons | GATE-SEAL-01, GATE-GYM-04 | M1–M2 |
@@ -118,5 +118,6 @@
 ### 40.6 Invariants
 
-- **INV-VERIFY-1.** No gate verdict is issued by the principal that produced the bundle.
+- **INV-VERIFY-1.** Only an independent verifier may issue a qualifying `Pass`; a producer can report
+  `PassSelfVerified` while the gate remains open (ADJ-R1-3).
 - **INV-VERIFY-2.** A missing, duplicate, extra or wrong-cut step against the registered roster is `Fail`, never
   partial credit. An independently witnessed information shortfall is `Pending` (exit 4), a distinct disposition.
@@ -139,6 +140,7 @@
   and 0.037 at 5 %. For two independent archetype panels the joint probabilities are 0.828 and 0.0014 (ADJ-X5-2).
 - **α spending, by request.** Confirmation request i (the i-th superiority claim in the policy's lifetime) uses the
-  one-sided level α_i = 0.05/[i(i+1)]: 0.025, 0.00833, 0.00417, 0.0025, … Inside one request, every required stress
-  (at most 5–7 at M1) must clear at α_i, which is an intersection-union test needing no further split. Joint power
+  one-sided level α_i = 0.05/[i(i+1)]: 0.025, 0.00833, 0.00417, 0.0025, … Inside one request, every required
+  stress must clear at α_i under the registered 5–7-stress M1 cap.
+  This is an intersection-union test needing no further split. Joint power
   and arm caps are sized at that request's index. K requests spend 0.05·K/(K+1) in total. Calibration reruns draw
   from a reserved lifetime budget (ADJ-X3-1, ADJ-X2-6).
@@ -209,5 +211,5 @@
 | Request α sequence | 0.05/[i(i+1)], Σ through K = 0.05·K/(K+1) | 0.025 at request 1; 0.000455 at request 10 | ADJ-X3-1, ADJ-X2-6 |
 | DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
-| FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective loads (two-sided, α₁ = .025): 12.80 / 48.36 days at ICC .05 / .20; 197 (one-sided .025): 10.60 / 40.03 days | ADJ-P-7 |
+| FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective loads (two-sided, α₁ = .025): 12.80 / 48.36 days, or 13 / 49 whole days, at ICC .05 / .20; 197 (one-sided .025): 10.60 / 40.03 days, or 11 / 41 whole days | ADJ-P-7 |
 | KAT-AGG-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | r = 111 → 8,168 B accepted; 112 → 8,241 B refused; re-measured at the pin (§39.7) | ADJ-X7-1 |
 | KAT-AGG-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
@@ -215,5 +217,5 @@
 | Federal bridge formula, table parity | 500 [LN/(N − 1) + 12N + 36]; (3, 9 ft) raw 42,750 lb; (4, 20 ft) raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb: nearest 500 lb, exact ties down | ADJ-X4-1, ADJ-R1-1, App. D.5 |
 | Consecutive-tandem exception, N = 4, L = 36 ft | 500 [48 + 48 + 36] | raw 66,000 lb; 23 CFR 658.17(e) permits 34,000 lb on each tandem (68,000 lb), subject to the other limits | ADJ-X4-1, App. D.5 |
-| Plant tier compute, single site | measured stress table | 38.8 min paired on 12 P-cores; 160.7 min under load | ADJ-X5-5 |
+| Plant tier compute, single-site scenario | 2 × 4,096 worlds × 60 plant-days × CPU s/plant-day ÷ workers ÷ 60 | 38.8 min at .0569 s/plant-day across 12 workers; 160.7 min at .1569 across 8. M1 measures the live budget. | ADJ-X5-5, X5 probe §7 |
 
 ### 41.4 Consolidated register
@@ -336,5 +338,5 @@
 ADR-VERIFY-04 | fixtures toward real gates are source-derived or sealed-generated; stand-ins never count | §40.3
 ADR-VERIFY-05 | e2e scripts log one JSONL record per step; incomplete log fails the bundle | §40.3
-INV-VERIFY-1 | no verdict issued by the producing principal | §40.6
+INV-VERIFY-1 | only an independent verifier can issue a qualifying Pass | §40.6
 INV-VERIFY-2 | steps compared to the independently registered roster; any gap is Fail | §40.6
 INV-VERIFY-3 | every gate stage has a pinned roster or a registered statistical design | §40.6
```

### R3-cod_4-09 Specify the decision and solver preconditions in the math appendix

An SQP step that satisfies the linearized WLS constraint will generally leave a residual in the nonlinear equations. Checking and requiring exact closure at every iterate can reject a convergent fit. Require closure before accepting the fitted state. Fixed lot shares make the campaign linear. In §16 the destination still needs capacity and eligibility, so an unrestricted overflow sink could otherwise mint value or bypass a permit. §27 compares feasible policies with observable fallbacks, including after a noisy test. Write that condition into the shorthand and retain the exact X7 $1.76M versus $2.40M example. The cash-versus-accrual rule in 26 CFR 1.611-2(a) gives a concrete reason to keep separate depletion bases. [26 CFR 1.611-2(a)](https://www.ecfr.gov/current/title-26/section-1.611-2)

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -10,5 +10,6 @@
   The basis is a typed field and is never inferred (PM-9).
 - DESIGN. Conservation (INV-P9) holds on dry solids and on water separately: for every node and period,
-  Σ in − Σ out − ΔI = 0 for each of the two components.
+  Σ in − Σ out − ΔI = 0 for each of the two components. *Why:* an apparent wet-mass balance can hide an offsetting
+  solids error when moisture changes.
 - Standard. Survey mass M = V ρ_bulk, with volume and bulk density on matching support and moisture basis. To
   first order, Var(M) = ρ_bulk² σ_V² + V² σ_ρ² + 2 V ρ_bulk Cov(V, ρ_bulk). Under independence the exact product
@@ -26,7 +27,8 @@
   covariance in Σ. h holds the non-linear transformations actually measured: M_dry = M_wet (1 − w) and M = V ρ. At
   iterate z₀, solve the constrained weighted least-squares step under h(z₀) + H (z − z₀) = 0, with H the constraint
-  Jacobian and the inventory bounds as inequality constraints. After each step, recheck primal closure on dry solids
-  and on water, and the bounds. Clipping a negative component after an unconstrained step breaks closure and is
-  forbidden. Unresolved rank, support or convergence returns a conflict (§17). With an active bound the χ²
+  Jacobian and the inventory bounds as inequality constraints. Evaluate the original nonlinear residual at every
+  iterate and require original-basis dry-solids, water and inventory tolerances before accepting the final state.
+  Unresolved rank, support or convergence returns a conflict (§17). *Why:* linearized steps can leave a nonlinear
+  residual, and clipping an unconstrained negative inventory can break conservation. With an active bound the χ²
   reference no longer applies: calibrate the boundary statistic under the registered constrained generator, with
   its operating characteristic and a dead-detector control (§17.8). In X5's regular two-SKU fixture the
@@ -47,5 +49,6 @@
   its uncertainty. Output is q_{j,k} = s_{j,k} F_k in dry st, where F_k is the dry feed in regime k. Fines, rejects
   and losses are explicit destinations, so Σ_j s_{j,k} = 1. Water is tracked separately, and qualified-product
-  demand stays out of the physical yield equation (§§16–18).
+  demand stays out of the physical yield equation (§§16–18). *Why:* a change in sales cannot change the crusher's
+  physical slate for the same feed and operating regime.
 
 ### D.4 Campaign LP
@@ -56,9 +59,10 @@
   and Σ_k h_{k,t} ≤ H_t.
 - Production, allocated once. q_{j,k,t} = s_{j,k} F_{k,t}. Each output stream goes to provenance-compatible lots
-  through registered nonnegative shares a_{l,j,k,t} with Σ_l a_{l,j,k,t} = 1, so q_{l,k,t} = Σ_j a_{l,j,k,t}
+  through fixed nonnegative shares a_{l,j,k,t} with Σ_l a_{l,j,k,t} = 1, so q_{l,k,t} = Σ_j a_{l,j,k,t}
   q_{j,k,t}. (Assigning a whole stream to each of two eligible lots would create mass.)
 - Shipments and disposal. x_{l→a,t} ≥ 0 is shipped from lot l to sale SKU a; z_{l,t} ≥ 0 goes to an explicit
   overflow or disposal node. Sales are x_{a,t} = Σ_l x_{l→a,t} ≤ D_{a,t}. Shipments from a lot in period t use only
-  stock released by the relevant cut, including only production available by then.
+  stock released by the relevant cut, including only production available by then. Set z to zero for a lot with
+  no eligible destination, and apply the named receiving capacity and permit bounds at that cut (§16).
 - Lot balance. I_{l,t+1} = I_{l,t} + Σ_k q_{l,k,t} − Σ_a x_{l→a,t} − z_{l,t} ≥ 0. A lot can serve several SKUs from
   its one balance. All other transfers, and water, reconcile at the custody boundary.
@@ -67,5 +71,6 @@
 - Objective. Maximise Σ_{t,a} p_{a,t} x_{a,t} − Σ_{t,k} c_{k,t} h_{k,t} − Σ_{t,l} d_{l,t} z_{l,t}, where p is the
   shipment contribution before plant and disposal costs ($/dry st), c the incremental campaign cost ($/h) and d the
-  disposal cost ($/dry st). Terminal lot values and capacities are registered where used (§16).
+  disposal cost ($/dry st). Terminal lot values and capacities are registered where used (§16). *Why:* one lot
+  balance and an explicitly constrained sink keep sales, storage and disposal competing for the same dry mass.
 
 The plan reports separate demand-cap and supply-balance duals in $/dry st, and the plant-hour dual in $/h. At
@@ -90,15 +95,19 @@
 ### D.6 Decisions under uncertainty
 
-- DESIGN (ADJ-X7-6). First apply hard feasibility and authority predicates. Over the feasible options on the same
-  cut, cash basis and horizon, for worlds s with value V(a, s), regret is R(a, s) = max_b V(b, s) − V(a, s). The
-  card shows argmin_a max_s R(a, s), each option's regret, and each option's flip margin: the smallest change in a
-  named input that changes the minimax choice. A feasible safe alternative is always kept; when feasibility is
-  unresolved the card refuses. Strict dominance (min_s Δ_s > 0) is not the general ranking rule, because it
-  paralyses; §31 still requires certified sign margins for directional public claims.
+- DESIGN (ADJ-X7-6). Compare policies on a common cut, cash basis and horizon after checking feasibility and
+  authority. Each policy uses only its admitted observations and includes a feasible fallback in every world s.
+  With A_s the eligible comparisons on that information basis, R(a, s) = max_{b∈A_s} V(b, s) − V(a, s).
+  Report argmin_a max_s R(a, s), the regret and the smallest supported change in a named input that flips the
+  selection. Withhold advice on unresolved feasibility. *Why:* lawful comparable policies can be ranked by regret
+  when neither dominates, without giving the candidate foresight; §31 still governs directional public claims.
 - Standard (exact Bayes for a binary test). For prior π = P(H): P(+) = sens·π + (1 − spec)(1 − π) and
   P(−) = 1 − P(+). For signals of positive probability, P(H | +) = sens·π / P(+) and P(H | −) = (1 − sens)·π / P(−).
-  Gross EVSI = Σ_signal P(signal) max_a E[V(a) | signal] − max_a E[V(a)], over admissible action-time policies. Net
-  value after the test's cost and lag is reported separately. The prior interval and test accuracy are registered,
-  or the card returns `EvsiIndeterminate`. Omitting P(+) gave a +36.4 % error at π = 0.30 (ADJ-X3-2, ADJ-X7-5).
+  For separable result branches with common prior decisions fixed, costless, no-delay gross EVSI is
+  Σ_signal P(signal) max_a E[V(a) | signal] − max_a E[V(a)], over feasible actions at each observed result cut.
+  With shared constraints optimize complete policies jointly (§27.4). Net value accounts for lag and cost.
+  Register the prior interval, likelihood and result timing, or return `EvsiIndeterminate`. *Why:* a test may inform
+  an eligible choice while leaving a binding permit or expiry unresolved. In the X7 fixture (prior .30,
+  sensitivity and specificity .80, investment +$12M / −$8M), P(+) = .38. Exact gross EVSI is $1.76M;
+  substituting test accuracy for the posterior and weighting by the prior gives $2.40M, 36.4 % high (ADJ-X7-5).
 - Standard. For dated external cash in common periods, NPV = Σ_t CF_t / (1 + r)^t. For n years of a replicable
   alternative, the equivalent annual amount is EAA = NPV · r / [1 − (1 + r)^−n], with limit NPV/n at r = 0.
@@ -111,10 +120,12 @@
   opening recoverable units, applied to the approved production numerator. Production cost is carried through
   inventory to sale or other disposition. A supported Layer-5 (economic) reserve change updates the book rate
-  prospectively and can trigger a §26 impairment review (ADJ-X7-7, §25).
+  prospectively and can trigger a §26 impairment review (ADJ-X7-7, §25). *Why:* book depletion follows physical
+  production and inventory carrying cost while tax eligibility follows the property's tax method and cut.
 - FACT (U.S. federal cost depletion, 26 CFR 1.611-2(a), accessed 2026-11-28). For a mineral property, the taxable
   year's depletion basis is divided by the units remaining as of the taxable year: the recoverable units at year
   end, including units recovered but not sold, plus the units sold within the year. The quotient is multiplied by
   the units sold within the year under the taxpayer's method of accounting, excluding units for which depletion was
-  previously allowed or allowable. Produced but unsold material can therefore carry book depletion with zero
+  previously allowed or allowable. Cash-method units follow receipt of payment. Accrual-method units follow
+  physical-quantity inventory accounting. Unsold material can carry book depletion with zero
   taxable units sold in the same cut. §25's tax pack keeps its own units, property and dates, with separate
   percentage-depletion and other tax-rule gates.
@@ -127,5 +138,6 @@
   required stress to clear is an intersection-union test; register joint power at the actual request index (§32).
 - For independent equal clusters of size m with exchangeable within-cluster correlation ρ, N_eff = N/[1 + (m − 1)ρ].
-  Use the registered block model when those premises fail.
+  Use the registered block model when those premises fail. *Why:* more loads in a shared shock add less
+  information than the same number of independent loads.
 - Paired block inference uses day or shared-shock differences. Freeze the estimand, tail and carryover model or
   washout design before observing outcomes (ADJ-P-7).
```

### R3-cod_4-10 State the reason alongside each program and milestone choice

ADR-WEDGE-01 and ADR-VERIFY-01 through ADR-VERIFY-05 already carry rationales. Add explicit one-sentence reasons to the thesis resolutions, change-control choices, forecast and authority scope, high-level rollout choices, program kill responses and owner decision defaults. §1.3's positive-sign claim must use §31's certified information cut and margin. Treat the rationale for the historical decision not to switch accounts as [U] unless the owner's reason appears in the record. Appendix D's actual mathematical design choices receive their reasons in the preceding change.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -62,5 +62,6 @@
 panes were four Codex panes and two Gemini panes in one NTM session. Claude subagent capacity hit its weekly limit
 during the run (HTTP 429), so no Claude subagent produced any artifact after that point; the lead did not switch
-accounts (an owner decision). Cross-family review is therefore Codex ↔ Gemini plus the lead's re-checks; where a
+accounts (an owner decision; rationale [U]).
+Cross-family review is therefore Codex ↔ Gemini plus the lead's re-checks; where a
 Codex pass was attacked by another Codex pane, the attacker was a different pane with a fresh context.
 
@@ -80,16 +81,18 @@
 "exists", "scaffolded" or "planned", and the plan, the docs and every status report say which. A gate verdict is
 `Pass` only after an independent re-run. A producer's own passing check is recorded as `PassSelfVerified`:
-evidence while the gate stays open, never a pass (§40.5; L5, L13).
+evidence while the gate stays open, never a pass (§40.5; L5, L13). *Why:* checked reachability and independent
+proof prevent code presence or a producer's test from being reported as a usable capability.
 
 ### 0.5 Change control and plan-size discipline
 
 - The plan holds the current design only. History (passes, cross-exams, rulings, review rounds) lives in
-  `planning/` and is cited by anchor, never retold (L6).
+  `planning/` and is cited by anchor, never retold (L6). *Why:* implementation agents need an unambiguous contract.
 - A change to a binding convention (names, ID families, refusal blocks, invariants, crate atlas) is a spine
   amendment with a ruling id, then a plan edit. A change to a gate threshold carries its new arithmetic.
+  *Why:* changing a shared contract or test threshold can alter every dependent stage.
 - Tables generated from registries (ADR index, gate and kill registers, refusal catalogue, bead counts) are never
   hand-edited (L9). The assembler (`planning/tools/assemble_plan.py`) fails on an unfilled marker, a duplicate id or
-  a cited registry path without an Appendix H row.
-- Size is a smell, not a control. Self-containment and justification outrank brevity.
+  a cited registry path without an Appendix H row. *Why:* generated tables expose drift at assembly.
+- Keep the plan self-contained and justify each decision. *Why:* line count is a poor proxy for implementation scope.
 
 ## 1. What "solving aggregates management" means here
@@ -168,17 +171,20 @@
 1. **Bound, don't point-identify.** The public twin carries admissible sets, not best guesses: every quantity is a
    claim at its own support (site, county, metro, state, nation) with an evidence class; state fit never promotes a
-   site claim (INV-P10, §28–§31). A real-world action comparison is reported only when it holds on all admitted
-   worlds, else it is `Indeterminate` with the observation that would flip it.
+   site claim (INV-P10, §28–§31). A directional real-world claim requires a certified bound beyond the registered
+   materiality margin across admitted worlds at a common observed cut. Otherwise report `Indeterminate` with the
+   deciding evidence. *Why:* public-equivalent worlds can imply opposite feasible actions.
 2. **Let the gym vary what the public cannot see.** Sealed worlds draw site tonnage, capacity, costs, customers and
    rival behaviour from a misspecification family conditioned on the public bounds. A policy is credited only if it
    wins across the family against strong baselines, under sealed truth it cannot read (§32). Agents therefore learn
    policies robust to what is unknown, not the twin's point guesses.
+   *Why:* varying unseen inputs exposes policy rankings that depend on a single calibration.
 3. **Give the operator its own evidence.** Inside one company, site data are not private: tickets, belt scales,
    surveys, lab tests, quotes and costs are the operator's own. The own-site lane (B4 interface 3) runs on those,
    read-only, with explicit flip margins, and refuses where its own evidence is missing (§17, §21, §24).
+   *Why:* scoped operator measurements can resolve site decisions the public aggregate leaves open.
 4. **Act under "Indeterminate" with a policy, not a number.** When the answer is unknown, the DecisionCard shows the
    compatible worlds, the regret of each action across them, the cheapest observation that would separate them and
    the permitted fallback (ADJ-X3-2). A quarry manager can still quote this afternoon — from a policy that is honest
-   about what it does not know.
+   about what it does not know. *Why:* a feasible fallback preserves the decision window while evidence is gathered.
 
 ### 1.4 What the system is
@@ -266,8 +272,10 @@
    registered cut, comparator and information threshold at one site (§24, §33; C057, C064). No real-world claim
    about pricing, reserves or capital skill is admitted on the plan's horizon (ADJ-P-6; KILL-PROG-INVERSION).
+   *Why:* fast physical endpoints can reach registered support within a plausible Shadow window.
 3. **The north-star metrics are layered, not a single score**: (a) hard-requirement breaches (must be zero), (b)
    consolidated cash on the true basis, (c) terminal value at NRV with reserves and obligations, (d) regret against
    the baseline slate across the misspecification family, (e) for real lanes, calibration and proper scores on
    registered forecasts. They are reported separately and never summed into one number (§11, §32).
+   *Why:* cash and forecast accuracy cannot compensate for a breached obligation.
 
 ### 2.4 What the money says about the first build
@@ -277,5 +285,5 @@
 (Tally), and haul and delivered-cost catchment (reach). Pricing enters at M2 as bounds and abstention, never as a
 fitted elasticity (H-B4-D2). Capital, reserves and M&A enter at M3–M4 as DecisionCards with flip margins before any
-scored season (ADJ-X3-5).
+scored season (ADJ-X3-5). *Why:* paired operating results are easier to verify than prices or terminal marks.
 
 ## 3. Program bets with falsifiers
@@ -394,4 +402,5 @@
 Promotion to a flagship milestone is evidence-contingent, not date-guaranteed (ADJ-X2-6): each flagship enters
 through a typed acceptance receipt and stays `pending` while its gates are unmet.
+*Why:* a successful component fixture can coexist with an unqualified integrated workflow.
 
 ### 6.2 The wedge (ADR-WEDGE-01, amended by ADJ-X2-1, ADJ-X2-2, ADJ-P-12)
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -230,5 +230,5 @@
 built or cheaper. It never re-labels past results upward. Each fired kill is recorded in the ledger with its bundle,
 and the affected DecisionCards show the narrowed status. A kill can be reversed only by passing the gate it failed,
-under a fresh registration.
+under a fresh registration. *Why:* an immutable failure and fresh proof make a later restoration auditable.
 
 ### 42.2 Program kills
@@ -238,19 +238,22 @@
   claim and every operating-improvement claim not yet earned (ANTI-1). Qualified Sim/Replay results, public
   observations and the registered public monitors keep their existing ceilings. KILL-GYM-7 fires only on its own
-  triggers (§32.10).
+  triggers (§32.10). *Why:* tenant rights govern field evidence while qualified replay has an independent basis.
 - **KILL-PROG-LIC.** *Fires when* OPEN-LIC-1 is unresolved or answered "no" at an evaluation run. *Fallback:* the gym
   evaluates only scripted baselines and agents whose hosting the rider permits (ADJ-P-9; FQUARRY-REF-269). The
-  harness, worlds and verification stay unchanged.
+  permitted evaluations retain the same harness and proof standard. *Why:* the rider follows actual actors,
+  beneficiaries and access.
 - **KILL-PROG-FA.** *Fires* at the point of failure: on duplicate effects, unknown completeness, broken separation
   of duties or failed pin conformance, invoke KILL-FA-BRIDGE immediately for the implicated posting or release path
   (§39.7). *Fallback:* keep the signed outbox, the last verified read cut and the in-gym fold with `NotBookedInFA`
   workpapers. Re-admit only after pin qualification, slot disposition and fresh release evidence (§39; ADJ-X7-2, -8).
+  *Why:* a retry against an unknown post can create a duplicate effect and unsupported books.
 - **KILL-PROG-MATDB.** *Fires when* GATE-MATDB-01 fails loader parity: withhold the pack and use eligible typed local
   cards or fixed analog fixtures (§§18, 37). If only upstream rights or acceptance fail, KILL-QUAL-UPSTREAM keeps the
   independently qualified local pack and withholds upstream distribution (ADJ-X1-1, the resurrected H-B1-C
-  subcase).
+  subcase). *Why:* locally typed evidence can be admissible independently of an external pack or export.
 - **KILL-PROG-WALL.** *Fires when* any pricing or market feature would reach Shadow before competition-law counsel
   review (OPEN-PROG-1), or when any wall breach test fails. *Fallback:* pricing stays Sim-only with bounds and
   abstention (H-B4-D2), and the breached projection is removed (ADJ-P-8).
+  *Why:* publication and tenant exposure can make firm-specific information accessible beyond its permitted scope.
 - **KILL-PROG-INVERSION.** *Fires when*, at M3, no fast physical lever (reconciliation, campaign slate, dispatch,
   load-out) has a registered shadow or replay design reaching its information target. *Fallback:* capital, pricing
@@ -318,13 +321,14 @@
 decision has arrived. An OPEN past its deadline is not a blocker for the rest of the plan; the default is the
 decision. Owner-level items are listed first because only the owner can close them.
+*Why:* an unanswered question can hold the affected scope while qualified work continues.
 
 ### 44.2 Owner decisions
 
-| OPEN | Question | Owner | Deadline | Fail-closed default |
-|---|---|---|---|---|
-| OPEN-LIC-1 | Does the suite licence rider permit evaluating agents hosted by a Restricted Party? | owner (licensor) | M0 | no such evaluation (§38; KILL-PROG-LIC) |
-| OPEN-NAME-1 | Ratify the `fquarry-` prefix and binary names | owner | M0 | keep `fquarry-` (spine §S1) |
-| OPEN-PROG-1 | Competition-law counsel review of the wall, the twin's outputs and the sixth no-claim flag | owner + counsel | M2 | pricing and market features Sim-only; the flag stays and is always false (ADJ-P-10; OPEN-SURF-1) |
-| OPEN-PROG-2 | Which operator, if any, grants read-only exports for the first shadow claim | owner | M3 | Replay-only claims (KILL-PROG-SHADOW) |
+| OPEN | Question | Owner | Deadline | Fail-closed default | Why |
+|---|---|---|---|---|---|
+| OPEN-LIC-1 | Does the suite licence rider permit evaluating agents hosted by a Restricted Party? | owner (licensor) | M0 | no such evaluation (§38; KILL-PROG-LIC) | Use requires a disposition for the actor and workflow. |
+| OPEN-NAME-1 | Ratify the `fquarry-` prefix and binary names | owner | M0 | keep `fquarry-` (spine §S1) | The prefix distinguishes aggregates commands from the FA bridge. |
+| OPEN-PROG-1 | Competition-law counsel review of the wall, the twin's outputs and the sixth no-claim flag | owner + counsel | M2 | pricing and market features Sim-only; the flag stays and is always false (ADJ-P-10; OPEN-SURF-1) | Counsel must resolve the release scope and the flag. |
+| OPEN-PROG-2 | Which operator, if any, grants read-only exports for the first shadow claim | owner | M3 | Replay-only physical claims (KILL-PROG-SHADOW) | A physical Shadow claim needs rights-cleared operator records. |
 
 ### 44.3 Consolidated register
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -191,11 +191,11 @@
 ### 45.4 Milestone decision points
 
-| At | Decision | Inputs | Default if no decision |
-|---|---|---|---|
-| M0 | OPEN-LIC-1, OPEN-NAME-1 | owner | no Restricted-Party-hosted evaluation; keep `fquarry-` |
-| M1 | continue or narrow the wedge (KILL-WEDGE-DISC); pivot only on KILL-GYM-7's own triggers | GATE-GYM-01/02 verdicts and the §32.10 triggers | one bounded redesign; on repeat discrimination failure retain verified reconciliation and assurance with the core trace |
-| M2 | admit each M2 capability on its own gates; counsel disposition (OPEN-PROG-1) | each capability's stage rows, OPEN-PROG-1 and the GATE-WALL-01 receipt | pricing stays Sim-only while counsel review is open (KILL-PROG-WALL) |
-| M3 | tenant and operating-path decisions (OPEN-PROG-2); KILL-PROG-INVERSION check | the controlled grant, §24 metrology, GATE-ACCT-02, information trajectories and §32.10 | qualified Replay and public support; the pre-named workbench only if KILL-GYM-7 fires |
-| M4 | company tier and FA book admission, decided separately | GATE-AUTH-06, GATE-CAP-02 and the §39.7 pin, spike, tenant-close and release receipts | the verified desk scope if admitted; signed outbox and `NotBookedInFA` pending book qualification |
+| At | Decision | Inputs | Default if no decision | Why |
+|---|---|---|---|---|
+| M0 | OPEN-LIC-1, OPEN-NAME-1 | owner | no Restricted-Party-hosted evaluation; keep `fquarry-` | The licence and executable identity constrain the first build. |
+| M1 | continue or narrow the wedge (KILL-WEDGE-DISC); pivot only on KILL-GYM-7's own triggers | GATE-GYM-01/02 verdicts and the §32.10 triggers | one bounded redesign; on repeat discrimination failure retain verified reconciliation and assurance with the core trace | Failed discrimination leaves the independently proved operating trace as the basis for release. |
+| M2 | admit each M2 capability on its own gates; counsel disposition (OPEN-PROG-1) | each capability's stage rows, OPEN-PROG-1 and the GATE-WALL-01 receipt | pricing stays Sim-only while counsel review is open (KILL-PROG-WALL) | A capability's evidence and counsel's release decision have different scopes. |
+| M3 | tenant and operating-path decisions (OPEN-PROG-2); KILL-PROG-INVERSION check | the controlled grant, §24 metrology, GATE-ACCT-02, information trajectories and §32.10 | qualified Replay and public support; the pre-named workbench only if KILL-GYM-7 fires | Tenant rights and observation coverage govern Shadow; the pivot depends on the operating-path evidence. |
+| M4 | company tier and FA book admission, decided separately | GATE-AUTH-06, GATE-CAP-02 and the §39.7 pin, spike, tenant-close and release receipts | the verified desk scope if admitted; signed outbox and `NotBookedInFA` pending book qualification | Synthetic authority can be qualified before a tenant book is reconciled. |
 
 ## 46. Work packages
```

### R3-cod_4-11 Carry the complete gate contract into table-defined bead bodies

The generator's `definition()` excludes lines beginning with a table pipe, so a table-defined gate can render only its index sentence or an incidental paragraph. For example GATE-ROBOT-01 in BD-043 needs the §34.8 task budget, all four critical checks and separate boundary rule. The §45.3 row alone does not provide them. The parent and child manifests now expose more concurrency, making an incomplete body especially costly. Require the exact stage row and its qualifying prose when the home is tabular, and lint fallback grammar directly. Preserve the generator's useful ownership and cycle checks and keep semantic sign-off tied to the home sections.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -57,5 +57,6 @@
 `assemble_plan.py` reads this table directly (GEN:GATE-MILESTONES below). It reports unknown ids, registered gates
 with no stage row, unknown WP or bead ids, treatments outside the three above, and stages claimed later than the
-earliest milestone stated in the gate's defining section.
+earliest milestone stated in the gate's defining section. Require one of `date moves`, `narrow:` or an explicit
+mixed trigger on each exit row. Reject narrowing of a non-waivable predicate under §45.1.
 
 | Milestone | Gate | Stage and scope | Treatment | WP | Bead | Fallback on failure |
@@ -268,6 +269,9 @@
 
 The beads below are the plan's handoff to implementation agents. Each is converted with `br create` and linked with
-`br dep add`. Bead bodies carry the WP's background, its §45.3 stage rows and their arithmetic, so an agent never
-needs this document to start. Every bead's "Done when" includes its tests and logged proof (L5).
+`br dep add`. Bead bodies carry the WP's background, §45.3 stages and home acceptance criteria with their arithmetic.
+For table-defined gates, extract the matching stage row with adjacent acceptance prose, rosters and controls.
+Verify generated bodies for a §32.9 gym row and a §34.8 surface row.
+*Why:* each agent needs the complete acceptance contract at dispatch.
+ Every bead's "Done when" includes its tests and logged proof (L5).
 Exit-stage producers cite their independent pass or admitted fallback receipt. Capability and monitor producers
 cite each independently recorded disposition, including Pending, Ineligible or Fail where applicable. Admission
```

## Checked and fine

I traced all 89 exit rows to their home sections and checked the 29 capabilities and four monitors against the milestone, WP and bead tables. The exact bead command exited 0 with `beads=67 stage_rows=125 wps=29 edges=186 sinks_besides_BD-047=[]`. The 122 plan rows include three that name two beads. All 11 diffs applied in order to a scratch copy, and the proposed graph regenerated with 68 beads, 128 assignments, 29 WPs and 198 edges. Neither run reported ownership, undeclared-edge or cycle diagnostics. I recomputed the unit, value, gate-power, calendar, FA, WLS, crusher and campaign figures and checked publisher totals against their anchors. The stable-to-nightly, optional Consume and fixed-thread fallback conditions agree with §35.7. FA pin conformance remains a required runtime witness. [FHWA Bridge Formula Weights](https://ops.fhwa.dot.gov/freight/publications/brdg_frm_wghts/fhwahop19028.pdf), [23 CFR 658.17(e)](https://www.ecfr.gov/current/title-23/section-658.17), [26 CFR 1.611-2(a)](https://www.ecfr.gov/current/title-26/section-1.611-2).
