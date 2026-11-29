# R5 cod_4 on P01, P7, P8 and PD

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R5-cod_4-01 | P7 §41.2, P8 §§45–47 | implementability | structural | Give collectors a finite stage roster and reconcile late optional dispositions without self-verification. |
| R5-cod_4-02 | P8 §§45–47 | seam | structural | Qualify the driver path before the frozen trace and run the accounting oracle on that trace. |
| R5-cod_4-03 | P01 §6.5, P8 §§45–47 | seam | major | Run the fifth slice as an M0 fixture and keep partner review off the M2 split dependency. |
| R5-cod_4-04 | P7 §§40–41, P8 §§45–47 | seam | major | Separate evidence reproducibility from FA route qualification and align the negative controls. |
| R5-cod_4-05 | P01 §6.4, P8 §§45–47 | seam | major | Carry the actual FP gate criteria and fallback triggers through to the handoff. |
| R5-cod_4-06 | PD D.4 | correctness | major | Apply reclaim constraints jointly by lot and shared loader calendar. |
| R5-cod_4-07 | P7 §§40–41, PD D.8 | correctness | minor | State the independent-reset counterexample and use the canonical five bound statuses. |

## Changes


### R5-cod_4-01 — Close receipt collection over a named roster

The expanded graph is acyclic, but BD-065 promises every M1 stage receipt while its dependencies cover only exit producers. BD-050, BD-053, BD-055 and BD-063 can all still be open. BD-065 also owns two of the receipts described as its inputs. Define a finite input roster, distinguish an optional disposition at the collection cut from a capability verdict, and compare receipts by stage key. The two M1 INT-NUM-001 rows are a concrete mutation: supplying the LP receipt twice must fail with the WLS stage missing. Apply the same expansion at M2–M4, including windows ending at the milestone.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -275,13 +275,15 @@
 
 ### 41.2 Cross-cutting gates
 
-- **GATE-VERIFY-01 (M0, every milestone).** As a different OS user, the verifier emits this gate's receipt after
-  checking the complete scope and the other applicable exit receipts, including any narrowed proof. It compares
+- **GATE-VERIFY-01 (M0, every milestone).** M0 exercises a toy gate. For a whole-milestone collection, the verifier
+  freezes the stage-key roster (§45.3), including qualification windows ending there. It checks the applicable
+  exit receipts, including narrowed proofs, against their registered scope and build cut. The collector's own
+  output stages are excluded from its input roster and checked by the final bundle assembler. It compares
   portable-exact outputs by canonical digest, tolerance and native comparisons by their registered rule (§13), and
   sealed results by authorized attestation. It rejects omitted, reordered, duplicate and wrong-cut steps, an
   unregistered runner and a substituted principal. A mismatch invalidates the affected receipt and holds the exit
-  until that proof is reproduced; capability and monitor dispositions are checked for coverage without requiring
-  successful qualification.
+  until that proof is reproduced. For each capability or monitor, check its scoped disposition at collection time.
+  Record an outstanding optional producer as not yet evaluated at that cut. That record grants no capability.
 - **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate stage without its deterministic
   roster or statistical design and calculation, and no FACT without an anchor (E###, `path:line@commit`, command or
   dated URL).
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -118,8 +118,8 @@
 | M0 | GATE-GEO-04 | one bounded compiled oracle case: 1/1 positive, 4/4 artifact negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
 | M1 | GATE-GEO-04 | route consumer readback, matching positive, `UnknownUnchecked` block and 2/2 operand mismatches | capability | WP-15 | BD-053 | KILL-GEO-1 |
 | M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
-| M1 | GATE-SCOPE-01 | exact M1 membership: 12 main plus `xtask`, ≤ 2 ingest | exit | WP-01 | BD-064 | date moves (KILL-SCOPE-1) |
-| M1 | GATE-VERIFY-01 | every M1 stage receipt verified against the registered roster | exit | WP-06 | BD-065 | date moves |
+| M1 | GATE-SCOPE-01 | §36.7 exact membership, crate/verb/closure scope and clean inputs on the frozen M1 tree | exit | WP-01 | BD-064 | date moves (KILL-SCOPE-1) |
+| M1 | GATE-VERIFY-01 | §41.2 collection by stage key, including BD-064, with optional dispositions at the cut | exit | WP-06 | BD-065 | date moves |
 | M1 | GATE-VERIFY-02 | lint: every M1 stage and split M2 design has a roster or OC calculation | exit | WP-06 | BD-065 | date moves |
 | M1 | GATE-MATDB-01 | M1 loader path, or the admitted fixed-fixture fallback with its own receipt | exit | WP-12 | BD-026 | date moves on licence or confidentiality failure; narrow: independently proved fixed fixtures after loader failure |
 | M1 | GATE-VERIFY-03 | the M1 FrankenSim matdb-pack stage on the pinned build | exit | WP-12 | BD-026 | narrow: withhold FrankenSim pack claims and independently verify lawful local fixtures |
@@ -318,9 +318,11 @@
 (WP-15), the shared company cell (WP-28) and the FA spike (WP-18). WP-17 combines those paths with the CLI; WP-19
 follows it. A milestone bundle never produces a stage receipt of its own milestone; it only assembles receipts that
 concrete beads have already issued (ADJ-E1-37 → A01). At M1, BD-064 measures GATE-SCOPE-01 on the finished M1 tree
-and depends on every other producer of M1 exit evidence, including M0–M1 windows and WP-29. BD-065 then runs the
-GATE-VERIFY-01 collection and the GATE-VERIFY-02 lint; it depends on the same producers and on BD-064. The M1 bundle
-(BD-044) depends on BD-025, BD-064, BD-065 and those producers, and certifies nothing itself. `plan_to_beads.py`
+and depends on the non-collector producers of M1 exit evidence, including M0–M1 windows and WP-29. BD-065 then
+runs GATE-VERIFY-01 collection and GATE-VERIFY-02 lint on the same release cut. Freeze unique registered stage keys.
+Verify BD-064 and all non-collector exit receipts, including narrowed proofs. Record each optional stage's
+available disposition or its outstanding producer at the cut. Neither collector waits for optional qualification.
+BD-044 assembles receipts against the full roster, including BD-065's two outputs, without issuing a stage verdict. `plan_to_beads.py`
 fails on a bundle that names itself on a stage row of its own milestone, and on a missing path from native intake
 (BD-010) to the ledger implementation (BD-008). *Why:* an aggregator that certifies its own completion is a cycle,
 and a sound dependency manager would reject the handoff. The M2 epic split (BD-045) reads the M1 capability
@@ -416,7 +418,7 @@
 | BD-063 | Cockpit v0 | BD-024, BD-041 | GATE-SURF-03 M1: read-only views inside `fquarry-cli` over the CLI query layer; a manager and a fresh agent complete the same wedge job and name the change in feasible actions and cash |
 | BD-064 | M1 scope measurement | BD-025 and other producers on `exit` rows claimed at M1, except BD-044 and BD-065 | GATE-SCOPE-01 M1 on the finished tree: 12 main plus `xtask`, ≤ 2 ingest, the 13th-main-crate negative and no `.github/workflows` path |
 | BD-066 | Live stack admission | BD-001, BD-010, BD-011 | GATE-SUB-STABLE-01 (thin slim+process stable on both targets, or the recorded ADJ-P-2 fallback) and GATE-STACK-USE-01 (Consume rows admitted) checked against the matching INT-AS-001 native witness, not against the candidate build alone |
-| BD-065 | M1 receipt collection and design lint | BD-064 and other producers on `exit` rows claimed at M1, except BD-044 | GATE-VERIFY-01 every M1 stage receipt verified against its registered roster; GATE-VERIFY-02 every M1 stage and split M2 design has a roster or OC calculation |
+| BD-065 | M1 receipt collection and design lint | BD-064 and non-collector producers on `exit` rows claimed at M1 | GATE-VERIFY-01 input roster reconciled under §41.2 (duplicate LP receipt cannot fill the WLS slot). GATE-VERIFY-02 checks M1 and registered M2 designs, including anchors. Both outputs go to BD-044. |
 
 Each M2–M4 epic is split at the end of the previous milestone, using its §45.3 stage rows, the capability dispositions
 of the previous milestone, and the runtime, power and compute measured by then. Each split keeps one exit bead that
```


### R5-cod_4-02 — Bind qualification to the trace that ran

BD-041 has no path to BD-061, so the signed trace can precede the independent driver-duty qualification that §20.8 requires on its deployed tour. In the opposite direction, BD-062 currently depends on BD-042 and a battery, so it can claim to classify every wedge event before the signed roster exists. Give BD-062 to the wedge integration WP, with the FA bridge as a witness supplier. Adding its trace dependency under WP-18 would introduce WP-18 → WP-17 → WP-16 → WP-18. Also align BD-038's stale PX-AGG-01…21 denominator with §32.9 and the M1 stage row, so the extra controls reach the producer.

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -161,7 +161,7 @@
 | M1 | GATE-LEDGER-03 | macOS and Linux profiles qualified; checkpoint and pinned-root GC with active old cuts; authorized payload retirement; read freshness; burst and interrupted-import controls | exit | WP-03 | BD-059 | date moves (KILL-LEDGER-1 containment at independently verified scope) |
 | M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack; protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
 | M1 | GATE-HAUL-02 | deployed wedge tour certificate binding vehicle, route, return, driver duty state, qualification and dated applicability (KA-AGG-22) | exit | WP-15 | BD-061 | date moves (KILL-HAUL-LEGAL) |
-| M1 | GATE-ACCT-03 | independent `AccountingPolicyOracle` on wedge events; KAT-AGG-17 wrong-but-balanced classification fails while FA parity passes | exit | WP-18 | BD-062 | date moves |
+| M1 | GATE-ACCT-03 | independent `AccountingPolicyOracle` on BD-041's frozen wedge event roster, including KAT-AGG-17 | exit | WP-17 | BD-062 | date moves |
 | M1 | GATE-SURF-03 | cockpit v0: read-only views over the CLI query layer inside `fquarry-cli`; a manager and a fresh agent complete the same wedge job and name the change in feasible actions and cash | capability | WP-19 | BD-063 | withhold the cockpit claim; proved CLI reads remain |
 | M1 | INT-SLICE-002 | the wedge plant replaces the fixture plant on the parcel-to-cash slice | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
 | M1 | INT-SLICE-004 | live DecisionCard with a witnessed counterexample world and a priced evidence request | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
@@ -274,8 +274,8 @@
 | WP-14 | parcels, T0 slates, exact campaign LP with HiGHS oracle, H-B2-D feasible sets, deposit and blast normal paths, bounded maintenance and fleet, measured CPU envelope | `fquarry-plant` | WP-10, WP-12, WP-13 | GATE-DEP-01, GATE-BLAST-01, GATE-PLANT-01 (M1), INT-NUM-001 (M1 LP), GATE-PLANT-02, GATE-MAINT-01 | M1 |
 | WP-15 | reach, legal-payload routing, load reservation, dispatch fulfilment through the shared cell; bounded market candidate | `fquarry-market` | WP-10, WP-12, WP-13, WP-28 | GATE-HAUL-01 (runtime), GATE-HAUL-02 (driver-legal tours), GATE-DISP-01 (deployed), GATE-LEDGER-01 (deployed), GATE-DISP-02, GATE-MKT-01 (candidate), GATE-GEO-04 (consumer; WP-08 supplies the artifact) | M1 |
 | WP-16 | Analog-Limestone-01 world in the sealer; Dispatch and Campaign seasons; indexed baselines; sealed confirmation; per-case PX; evidence pilot | `fquarry-gym` | WP-05, WP-11, WP-14, WP-15, WP-18 | GATE-GYM-02/03/05/06, GATE-DEC-01, GATE-GYM-04 (per request), GATE-SEAL-02 (hiding commitments; the sealer contributes) | M1 |
-| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1 production path), GATE-LEDGER-02, GATE-CLAIM-01 (trace) | M1 |
-| WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage), GATE-ACCT-03 (independent `AccountingPolicyOracle`); `NotBookedInFA` in Sim | M1 |
+| WP-17 | compose and independently replay the signed six-link wedge | `fquarry-gym` (owner); `fquarry-cli`, `-runtime`, `-ledger`, `-sealer` and subsystem owners contribute | WP-06, WP-07, WP-13–WP-16, WP-28 | GATE-GYM-01, INT-AS-001 (wedge), GATE-SEAL-01 (M1 production path), GATE-LEDGER-02, GATE-CLAIM-01 (trace), GATE-ACCT-03 (WP-18 supplies FA parity) | M1 |
+| WP-18 | native FA bridge spike with immutable `PostSlot` retry; pure-Rust in-gym fold with exact-cent parity on a held sample | `fquarry-runtime::fa_bridge` | WP-04, WP-10 | GATE-FA-01 (M1), GATE-VERIFY-03 (FA stage); supply the FA parity witness to WP-17 for GATE-ACCT-03; `NotBookedInFA` in Sim | M1 |
 | WP-19 | deployed CLI and fresh-agent usability | `fquarry-cli` | WP-07, WP-17 | GATE-ROBOT-01, GATE-SURF-02 (active routes), GATE-SURF-03 (cockpit v0) | M1 |
 | WP-28 | shared-cell admission, pooled arbiter candidate and the minimum obligation pack | `fquarry-core::authz` (→ `fquarry-authz` at M2); `fquarry-ledger`; §23 predicates | WP-02, WP-03 | GATE-AUTH-01, GATE-AUTH-02 (pooled only), GATE-AUTH-03 | M0–M1 |
 | WP-29 | identity audit and world and proof controls on tabular evidence | `fquarry-market::public` (→ `fquarry-twin` at M2); `fquarry-ingest`; `fquarry-gym` | WP-08, WP-10; WP-16 for the world controls | GATE-TWIN-02, GATE-TWIN-07 (M1) | M1 |
@@ -387,13 +387,13 @@
 | BD-032 | H-B2-D feasible sets with typed refusal and evidence purchase | BD-030 | refusal fires on out-of-support requests |
 | BD-033 | T0 qualification, maintenance and tier microbenchmark | BD-031, BD-032 | GATE-PLANT-02 held predictive coverage and host CPU envelope; GATE-MAINT-01 normal flow with atomic, exact replay |
 | BD-034 | Reach and legal-payload routing | BD-021 | GATE-HAUL-01 on the runtime path: FHWA table parity in both rounding directions and the consecutive-tandem predicates |
-| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-021 | GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
+| BD-035 | Reserve and fulfil through the shared cell | BD-027, BD-028, BD-034, BD-049, BD-021 | Consume the §20.4 driver-aware `TourCertificate` on the deployed path. GATE-DISP-01 and GATE-LEDGER-01 deployed stages even on FIFO; GATE-DISP-02 and GATE-MKT-01 for candidate claims only |
 | BD-036 | `fquarry-gym` Analog-Limestone-01 world in the sealer | BD-012, BD-030 | world generated inside the sealer; seeds never exposed |
 | BD-037 | Dispatch and Campaign seasons and the baseline slate | BD-033, BD-035, BD-036, BD-042 | GATE-GYM-02 at the actual request index or independently witnessed reconciliation and assurance after the registered redesign; GATE-GYM-04 on any promoted request |
-| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..21 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive), with positive controls and foil dispositions |
+| BD-038 | Wedge PX qualification per applicable case | BD-023, BD-037 | GATE-GYM-03 M1: 0/59 independently generated trials per applicable case of PX-AGG-01..24 (PX-AGG-21: a pure price transfer earns zero efficiency credit while the matched resource-saving control stays positive), with positive controls and foil dispositions |
 | BD-039 | Detector and null calibration arms | BD-037 | GATE-GYM-05 |
 | BD-040 | Stratified evidence purchase and compatible worlds | BD-037, BD-032 | GATE-GYM-06 and GATE-DEC-01 on the same held ten-card cohort with positive and ambiguous strata |
-| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049 | GATE-GYM-01 six links; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
+| BD-041 | Signed wedge trace and independent replay | BD-013, BD-024, BD-029, BD-037, BD-049, BD-061 | GATE-GYM-01 six links with the qualified tour; INT-AS-001 on the wedge; GATE-SEAL-01 M1 production path; GATE-LEDGER-02 incl. stable paired innovations and the changed-opportunity control; GATE-CLAIM-01 audit of the trace; witnessed terminal cut and target replay |
 | BD-042 | Native FA spike and pure-Rust fold | BD-005, BD-016, BD-011 | GATE-FA-01 restart and recovery, GATE-VERIFY-03 M1 pin, and exact-cent held fold parity; for withheld paths record the §45.3 scoped workpaper proof and whether fold promotion remains held |
 | BD-043 | Fresh-agent sessions | BD-024, BD-041 | GATE-ROBOT-01 ≥ 18/20 in each of three sessions, every critical task, zero boundary breaches; GATE-SURF-02 on active routes |
 | BD-044 | M1 milestone bundle | BD-025, BD-064, BD-065 and other producers on `exit` rows claimed at M1 (M1 and M0–M1) | assembles the signed exit-stage receipts already issued, incl. BD-064's GATE-SCOPE-01 and BD-065's GATE-VERIFY-01/02 receipts, and the delivered-capability report (§45.1, §6.6); produces no stage receipt itself |
@@ -414,7 +414,7 @@
 | BD-059 | Durability profiles, checkpoint and retirement | BD-058 | GATE-LEDGER-03 M1: macOS and Linux `StorageDurabilityProfile`s, checkpoint and pinned-root GC with active old cuts, authorized payload retirement, read freshness, burst and interrupted-import controls on a ledger-level fixture import |
 | BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused, protected CAS projections and authorized openings on Linux and macOS |
 | BD-061 | Driver-legal tour certificates | BD-034, BD-035 | GATE-HAUL-02: KA-AGG-22 tour certificate with vehicle, route, return, driver duty state, qualification and dated applicability on the wedge tour path, with its negatives |
-| BD-062 | Independent accounting classification oracle | BD-042, BD-021 | GATE-ACCT-03: the independent `AccountingPolicyOracle` classifies every wedge event; KAT-AGG-17's wrong-but-balanced classification fails while FA parity passes |
+| BD-062 | Independent accounting classification oracle | BD-041, BD-042, BD-021 | GATE-ACCT-03: the independent oracle classifies the signed event roster from original evidence. Run the entity/period, unresolved-policy and wrong-but-balanced KAT-AGG-17 controls against the §25.8 oracle and scoped FA parity witness. |
 | BD-063 | Cockpit v0 | BD-024, BD-041 | GATE-SURF-03 M1: read-only views inside `fquarry-cli` over the CLI query layer; a manager and a fresh agent complete the same wedge job and name the change in feasible actions and cash |
 | BD-064 | M1 scope measurement | BD-025 and other producers on `exit` rows claimed at M1, except BD-044 and BD-065 | GATE-SCOPE-01 M1 on the finished tree: 12 main plus `xtask`, ≤ 2 ingest, the 13th-main-crate negative and no `.github/workflows` path |
 | BD-066 | Live stack admission | BD-001, BD-010, BD-011 | GATE-SUB-STABLE-01 (thin slim+process stable on both targets, or the recorded ADJ-P-2 fallback) and GATE-STACK-USE-01 (Consume rows admitted) checked against the matching INT-AS-001 native witness, not against the candidate build alone |
```


### R5-cod_4-03 — Make all five slices executable at M0

ADJ-E1-47 says five executable slices run from M0. INT-SLICE-005 first runs at M1 in both P01 and P8. A sealed fixture can use the M0 sealer and regression runner without admitting the M1 gym crate or a policy skill claim. Separately, the generated BD-056 has no WP owner, and BD-045 waits for a bead whose Done condition includes partner review by M2. Close BD-056 on the M0 package and record the contingent review inside the M2 epic. The generator must preserve WP-31 as the non-stage bead's explicit owner.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -567,7 +567,7 @@
 | INT-SLICE-002 | one parcel → plant slate → custody lot → load reservation → ticket → invoice event → cash on the FA outbox | M0 (fixture plant), M1 (wedge plant) | capability |
 | INT-SLICE-003 | one corrected scale ticket → custody correction → reconciliation → invoice adjustment → cash, original kept | M0 | capability |
 | INT-SLICE-004 | one decision → DecisionCard with a witnessed counterexample world → priced evidence request | M0 (static card), M1 (live) | capability |
-| INT-SLICE-005 | one sealed paired policy trial → confirmation receipt → independent verification | M1 | capability |
+| INT-SLICE-005 | one sealed paired trial → receipt → independent verification | M0 (sealed fixture), M1 (wedge) | capability |
 
 The **operator data-access program** starts at M0 under OPEN-PROG-2. It does not wait for a grant. It produces:
 - export examples for tickets, scale, plant historian, lab, maintenance, quotes and AR;
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -115,6 +115,7 @@
 | M0 | INT-SLICE-002 | one fixture parcel → slate → custody lot → reservation → ticket → invoice event → cash on the FA outbox | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | INT-SLICE-003 | one corrected scale ticket → custody correction → reconciliation → invoice adjustment → cash, original kept | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | INT-SLICE-004 | one static DecisionCard with a witnessed counterexample world and a priced evidence request | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
+| M0 | INT-SLICE-005 | one sealed fixture trial with two fixed policies, one paired cut and an independently verified receipt | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | GATE-GEO-04 | one bounded compiled oracle case: 1/1 positive, 4/4 artifact negatives | capability | WP-08 | BD-052 | KILL-GEO-1 |
 | M1 | GATE-GEO-04 | route consumer readback, matching positive, `UnknownUnchecked` block and 2/2 operand mismatches | capability | WP-15 | BD-053 | KILL-GEO-1 |
 | M0–M1 | GATE-AUTH-01 | shared-cell schedule, restart, retry and attenuation (120/120, 8/8, 0/1,000) | exit | WP-28 | BD-049 | date moves (KILL-AUTH-1) |
@@ -287,7 +288,7 @@
 | WP-25 | FA-3 wash plant and ponds; spatial FA-5; added obligation packs; read-only TUI; exploratory forecast cohort; optional 3D overlay | `fquarry-wash`, `fquarry-twin`, `fquarry-authz`, `fquarry-tui`, `fquarry-gym` | WP-09, WP-14, WP-20, WP-22; admitted features of WP-23 only | GATE-TWIN-06, GATE-WASH-02 (FA-3 site water and wash closure), GATE-PLANT-03 (FA-3 fidelity), GATE-AUTH-03 (new packs), GATE-SURF-01/02 (TUI), GATE-SURF-03 (cockpit TUI), GATE-VERIFY-03 (`ftui`), GATE-FCST-04, GATE-DEP-02 | M3 |
 | WP-26 | tenant-gated physical Shadow claim; held two-period close | `fquarry-field`, `fquarry-tally`, `fquarry-runtime::fa_bridge` | WP-13, WP-18, WP-22; approved tenant cuts | GATE-AUTH-05 (MVC-2 physical-claim controls), GATE-ACCT-02 | M2–M3 |
 | WP-27 | FA-4 capital and company receipt; a distinct FA book admission | `fquarry-capital`, `fquarry-fa-bridge`, accounting pack | WP-18, WP-21, WP-24; WP-26's accounting receipt for book admission only | GATE-CAP-02, GATE-AUTH-06, GATE-FA-01 (book admission), GATE-VERIFY-03 (FA book pin), GATE-GYM-03 (M4) | M4 |
-| WP-30 | vertical slices INT-SLICE-001…005 (§6.5), each run on every verification-runner build from M0 | `xtask slices` (runner); each crate on a slice contributes; `fquarry-verify` checks | WP-02, WP-03, WP-06, WP-07, WP-08, WP-10; WP-14, WP-16, WP-17 for the M1 slices | INT-SLICE-001…004 (M0), INT-SLICE-002, -004, -005 (M1) | M0–M1 |
+| WP-30 | vertical slices INT-SLICE-001…005 (§6.5), each run on every verification-runner build from M0 | `xtask slices` (runner); each crate on a slice contributes; `fquarry-verify` checks | WP-02, WP-03, WP-06, WP-07, WP-08, WP-10, WP-11; WP-14, WP-16, WP-17 for the M1 slices | INT-SLICE-001…005 (M0), INT-SLICE-002, -004, -005 (M1) | M0–M1 |
 | WP-31 | operator data-access program (§6.5): data inventory, schema maps, minimum viable export, grant template and governance package; partner review by M2; the owner makes all contact | `docs/partner/` (evidence lead); `fquarry-ingest::dialects` schema maps | WP-08 | none: a program deliverable, reported in the delivered-capability report (§45.1); its disposition feeds GATE-FIELD-01 M3 and OPEN-PROG-2 | M0–M2 |
 | WP-32 | `PlanEvidenceBundle` (ADR-VERIFY-07): plan digest, full commit ids, reachable archives, blob digests, locks, feature unions, toolchains, research records; premise status per §40 | `fquarry-verify::plan_evidence` | WP-01, WP-06, WP-10 | GATE-VERIFY-04 | M0 |
 | WP-33 | M2 operational loop: receivables, procurement and quality incidents on the common dated cash path | `fquarry-market::receivables`, `fquarry-plant::procurement`, `fquarry-materials::incidents` | WP-12, WP-15, WP-18, WP-21 | GATE-MKT-03, GATE-PROC-01, GATE-QUAL-03 | M2 |
@@ -327,7 +328,8 @@
 (BD-010) to the ledger implementation (BD-008). *Why:* an aggregator that certifies its own completion is a cycle,
 and a sound dependency manager would reject the handoff. The M2 epic split (BD-045) reads the M1 capability
 dispositions (WP-09/BD-050 for GATE-FCST-02; WP-08/BD-052 and WP-15/BD-053 for GATE-GEO-04; WP-30/BD-055 for the M1
-slices; WP-19/BD-063 for cockpit v0) and the WP-31 package (BD-056). The graph gives precedence only. A
+slices; WP-19/BD-063 for cockpit v0) and the M0 WP-31 package (BD-056). Track the partner-review disposition
+within the M2 epic. Record an absent review as pending. Tenant admission follows the grant and gate. A
 critical path will be computed once durations and shared host limits (36 logical CPUs, 12 P + 24 E, shared; ADJ-X5-5)
 are registered.
 
@@ -406,9 +408,9 @@
 | BD-051 | M1 public identity and world controls | BD-019, BD-021, BD-036 | GATE-TWIN-02 recall and reviewed links; GATE-TWIN-07 M1 controls |
 | BD-052 | Bounded geo oracle case | BD-019 | GATE-GEO-04 M0 artifact: 1/1 positive and 4/4 artifact negatives |
 | BD-053 | Bounded geo artifact on the ordinary routing consumer | BD-052, BD-034 | GATE-GEO-04 M1 readback: positive, `UnknownUnchecked` block and 2/2 operand mismatches; record KILL-GEO-1 if held |
-| BD-054 | M0 vertical slices on the verification runner | BD-006, BD-008, BD-013, BD-017, BD-019, BD-021, BD-024 | INT-SLICE-001…004 each run end to end on every runner build with a logged e2e script: source record to typed claim, fixture parcel to cash on the FA outbox, corrected ticket to adjusted invoice with the original kept, and a static DecisionCard with a witnessed counterexample world and a priced evidence request |
+| BD-054 | M0 vertical slices on the verification runner | BD-006, BD-008, BD-013, BD-017, BD-019, BD-021, BD-023, BD-024 | INT-SLICE-001…005 each run on every runner build. For INT-SLICE-005 use the M0 regression harness and two fixed policies on one sealed opportunity. Verify both arms and the paired disposition independently as a protocol fixture. |
 | BD-055 | M1 vertical slices on the wedge | BD-054, BD-033, BD-040, BD-041 | INT-SLICE-002 with the wedge plant, INT-SLICE-004 live and INT-SLICE-005 (sealed paired trial → confirmation receipt → independent verification), each with its recorded disposition |
-| BD-056 | Operator data-access package | BD-019 | the data inventory, schema maps to `fquarry-ingest` dialects, minimum viable export, grant template and governance package exist and are reviewed by the evidence lead; the partner review disposition is recorded by M2; agents prepare and the owner makes every contact (§6.5) |
+| BD-056 | Operator data-access package (WP-31) | BD-019 | M0 package reviewed by the evidence lead: data inventory, dialect/join-key map, minimum viable export, grant template, governance and first decision. BD-045 records the partner review or its absence by M2. The owner makes every contact. |
 | BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, KA-AGG-01…14 and KAT-AGG-16 rerun, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered blob digest) fail |
 | BD-058 | Storage durability fault matrix | BD-008 | GATE-LEDGER-03 M0: barrier faults, failed flush and ENOSPC, witnessed clean-host restore and exact retry, original and revised replay, bounded decoding and event-progress controls |
 | BD-059 | Durability profiles, checkpoint and retirement | BD-058 | GATE-LEDGER-03 M1: macOS and Linux `StorageDurabilityProfile`s, checkpoint and pinned-root GC with active old cuts, authorized payload retirement, read freshness, burst and interrupted-import controls on a ledger-level fixture import |
```


### R5-cod_4-04 — Reproduce the evidence without silently changing the FA exit

P7 §41.2 requires the M0 GATE-VERIFY-03 roster to pass and includes the KAT-AGG-16 pin battery. P8 assigns BD-015 the harness and BD-016 the actual battery with the ruled workpaper fallback. Treating the pin's consumer failure as a harness failure makes the fallback unreachable. GATE-VERIFY-04 still has to resolve the pin and reproduce the run and its disposition. Its third negative should be the compile-input substitution in §41.2, which is stronger than BD-057's generic altered blob. The §41.3 native result is a working-tree observation, with pin qualification still pending. The bundle needs stable references to the premises, manifests and known answers that BD-057 actually checks.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -147,6 +147,16 @@
     EmpiricalMeasurement { observation: ObservationRef },      // not produced by the system under test
 }
 
+pub struct PlanEvidenceBundle {
+    pub plan: Digest,
+    pub pins: Vec<ReproduciblePin>, // full commit with verified remote locator or archived object digest
+    pub builds: Vec<CleanBuildManifestRef>, // locks, feature unions, toolchains and compile inputs
+    pub sources: Vec<SourceReceiptRef>,
+    pub research_and_registries: Vec<PathDigest>,
+    pub known_answers: Vec<KnownAnswerArtifactRef>,
+    pub premises: Vec<(PremiseRef, EvidenceStatus)>,
+}
+
 pub enum EvidenceStatus {          // per load-bearing premise in the PlanEvidenceBundle (ADR-VERIFY-07)
     CheckedAtPinnedSource { pin: CommitId, archive: Option<Digest> },
     ObservedWorkingTree { repo: RepoRef, tree: Digest },  // never counts toward a gate (ADR-VERIFY-03)
@@ -287,15 +297,15 @@
 - **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate stage without its deterministic
   roster or statistical design and calculation, and no FACT without an anchor (E###, `path:line@commit`, command or
   dated URL).
-- **GATE-VERIFY-03 (M0 onward).** For each reached sibling-conformance stage, the bundle records the exact pin,
-  features, target and binary digests, and the registered roster passes on that build. M0 includes the GATE-FA-01 pin
-  battery: KAT-AGG-16 positive and negatives (§39.7, ADJ-X7-1). The M0 harness proves it rejects unpinned evidence.
-  A failed consumer battery withholds that consumer under its §45.3 row. Later stages bind their own admitted
-  consumers (§§35, 37, 39).
+- **GATE-VERIFY-03 (M0 onward).** At M0 qualify the harness on its registered pinned positive and unpinned negative
+  (BD-015). BD-016 runs KAT-AGG-16 under GATE-FA-01 and records its own independently verified disposition and any
+  §45.3 workpaper fallback. Each reached consumer-conformance stage (§§35, 37, 39) binds its exact pin, features,
+  target, binary digest and control roster. A failed stage follows its own §45.3 treatment.
 - **GATE-VERIFY-04 (M0 exit; each milestone report).** On a clean host with no access to the working repositories,
   an automated read-only reproduction from the `PlanEvidenceBundle` does three things. It resolves every pin and
   source locator, from a remote or from the bundled archive. It reruns the named known answers (KA-AGG-01…14 and
-  KAT-AGG-16 at M0). It tags every load-bearing premise with its `EvidenceStatus`. Any unresolved pin or untagged
+  KAT-AGG-16 at M0). Reproduce the KAT-AGG-16 run and disposition. FA route admission follows GATE-FA-01.
+  Tag every load-bearing premise with its `EvidenceStatus`. Any unresolved pin or untagged
   premise fails. Mutated controls must fail: a removed archive, a HEAD substituted for a pin, and an altered
   untracked generated source. *Fallback:* date moves. *Why:* reproducibility from shipped evidence is the
   precondition for every later independent rerun (ADJ-E1-38).
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -110,7 +110,7 @@
 | M0 | INT-NUM-001 | 50 frozen H-RAYON cases at 1/4/16 threads (150 outputs per oracle build); owned small LP vs HiGHS, binomial/α bounds vs SciPy (§35.7); optional intra-kernel parallel admission recorded with result, refusal, draw and cost controls against the serial reference (ADJ-E1-42) | exit | WP-10 | BD-021 | date moves on oracle mismatch; narrow: witnessed serial reference or fixed thread configuration (no thread-parity or parallel-admission claim) |
 | M0 | GATE-GYM-03 | 0/20 regression probes with every positive control firing | exit | WP-11 | BD-023 | date moves (block claim) |
 | M0 | GATE-LEDGER-03 | barrier fault matrix, failed flush and ENOSPC, witnessed clean-host restore and exact retry; original and revised replay; bounded-decoding and event-progress controls | exit | WP-03 | BD-058 | date moves (KILL-LEDGER-1 containment at independently verified scope) |
-| M0 | GATE-VERIFY-04 | clean-host reproduction from the `PlanEvidenceBundle`: every pin resolved, KA-AGG-01…14 and KAT-AGG-16 rerun, every premise tagged; 3/3 mutated controls fail | exit | WP-32 | BD-057 | date moves |
+| M0 | GATE-VERIFY-04 | clean-host reproduction from the `PlanEvidenceBundle`: every pin resolved, KA-AGG-01…14 and the KAT-AGG-16 disposition reproduced, every premise tagged, 3/3 §41.2 negatives | exit | WP-32 | BD-057 | date moves |
 | M0 | INT-SLICE-001 | one mirrored source record → dialect → typed claim with evidence class and receipt, on every verification-runner build | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | INT-SLICE-002 | one fixture parcel → slate → custody lot → reservation → ticket → invoice event → cash on the FA outbox | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
 | M0 | INT-SLICE-003 | one corrected scale ticket → custody correction → reconciliation → invoice adjustment → cash, original kept | capability | WP-30 | BD-054 | withhold the slice claim; repair before the next build |
@@ -411,7 +411,7 @@
 | BD-054 | M0 vertical slices on the verification runner | BD-006, BD-008, BD-013, BD-017, BD-019, BD-021, BD-023, BD-024 | INT-SLICE-001…005 each run on every runner build. For INT-SLICE-005 use the M0 regression harness and two fixed policies on one sealed opportunity. Verify both arms and the paired disposition independently as a protocol fixture. |
 | BD-055 | M1 vertical slices on the wedge | BD-054, BD-033, BD-040, BD-041 | INT-SLICE-002 with the wedge plant, INT-SLICE-004 live and INT-SLICE-005 (sealed paired trial → confirmation receipt → independent verification), each with its recorded disposition |
 | BD-056 | Operator data-access package (WP-31) | BD-019 | M0 package reviewed by the evidence lead: data inventory, dialect/join-key map, minimum viable export, grant template, governance and first decision. BD-045 records the partner review or its absence by M2. The owner makes every contact. |
-| BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, KA-AGG-01…14 and KAT-AGG-16 rerun, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered blob digest) fail |
+| BD-057 | `PlanEvidenceBundle` and clean-host reproduction | BD-001, BD-013, BD-016, BD-021 | GATE-VERIFY-04: every pin resolved, KA-AGG-01…14 and KAT-AGG-16 rerun, every premise tagged with its `EvidenceStatus`; 3/3 mutated controls (substituted HEAD, missing archive, altered untracked generated compile input) fail |
 | BD-058 | Storage durability fault matrix | BD-008 | GATE-LEDGER-03 M0: barrier faults, failed flush and ENOSPC, witnessed clean-host restore and exact retry, original and revised replay, bounded decoding and event-progress controls |
 | BD-059 | Durability profiles, checkpoint and retirement | BD-058 | GATE-LEDGER-03 M1: macOS and Linux `StorageDurabilityProfile`s, checkpoint and pinned-root GC with active old cuts, authorized payload retirement, read freshness, burst and interrupted-import controls on a ledger-level fixture import |
 | BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused, protected CAS projections and authorized openings on Linux and macOS |
```


```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -504,7 +504,7 @@
 INV-VERIFY-8 | ObservedWorkingTree and NotReproducedHere premises never support a FACT | §40.6
 GATE-VERIFY-01 | independent verification of every milestone gate against the registered roster | §41.2
 GATE-VERIFY-02 | plan lint: every gate stage has a roster or design, every FACT an anchor | §41.2
-GATE-VERIFY-03 | pinned conformance per reached stage; M0 includes the GATE-FA-01 pin battery | §41.2
+GATE-VERIFY-03 | pinned conformance harness at M0 and conformance per reached consumer stage | §41.2
 GATE-VERIFY-04 | clean-host reproduction from the PlanEvidenceBundle resolves every pin and reruns known answers | §41.2
 KILL-PROG-SHADOW | no M3 tenant grant: KILL-FIELD-1 withholds tenant-dependent and unearned claims | §42.2
 KILL-PROG-LIC | unresolved rider limits evaluation to permitted agents and scripted baselines | §42.2
```

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -322,7 +322,7 @@
 | Request α sequence | 0.05/[i(i+1)], Σ through K = 0.05·K/(K+1) | 0.025 at request 1; 0.000455 at request 10 | ADJ-X3-1, ADJ-X2-6 |
 | DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
 | FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective loads (two-sided, α₁ = .025): 12.80 / 48.36 days, or 13 / 49 whole days, at ICC .05 / .20; 197 (one-sided .025): 10.60 / 40.03 days, or 11 / 41 whole days | ADJ-P-7 |
-| KAT-AGG-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | r = 111 → 8,168 B accepted; 112 → 8,241 B refused; re-measured at the pin (§39.7) | ADJ-X7-1 |
+| KAT-AGG-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | 111 → 8,168 B and 112 → 8,241 B. Working-tree binary accepted/refused them. Pinned behavior is [U] until §39.7 reruns the fixture. | ADJ-X7-1 |
 | KAT-AGG-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
 | Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
 | Federal bridge formula, table parity | 500 [LN/(N − 1) + 12N + 36]; (3, 9 ft) raw 42,750 lb; (4, 20 ft) raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb: nearest 500 lb, exact ties down | ADJ-X4-1, ADJ-R1-1, App. D.5 |
```

### R5-cod_4-05 — Preserve the flagship gate scope at handoff

All eight program gates have stage rows at the ruled milestones. Three handoff discrepancies matter: P01 names only the program-level tenant decision for FP-1, whereas §24.8 requires OPEN-DATA-6, and P8 extends the M2 failed-pair program kill to an ordinary M3 failure. FP-8's M1 §34.8 receipt requires 2/2 deadline-bound completions, all seven service workloads and zero boundary escapes. The P8 row and BD-063 leave those checks out. Also carry forward the frozen season's pass condition. BD-066 is correctly on WP-04 in P8, but P6A §35.7 still places both live-admission stages on WP-01. Forward that home-text correction to WP-04/BD-066, leaving BD-001 on candidate publication. WP-34 needs the field scope it actually consumes at M3. A two-period book close cannot be a prerequisite for a prospective dispatch study. WP-38 similarly needs a portfolio-only dependency on WP-27 so circular qualification can run on its own lifecycle receipts. The P01 wall summary needs the ruled fictional research scope.

```diff
--- a/planning/plan_parts/P01_lead.md
+++ b/planning/plan_parts/P01_lead.md
@@ -407,8 +407,8 @@
   It freezes assignment and analysis in a `CausalStudySpec` with `fquarry study register --spec <path> --as-of
   <cut>`, and `fquarry study explain --spec <ref> --as-of <cut>` shows what the design can and cannot identify
   (§24.8). People implement each assigned day, and the
-  collector records adherence and overrides. The `CausalEvidenceCard` reports intention-to-treat and adoption
-  effects separately at their actual support.
+  collector records adherence and overrides. The `CausalEvidenceCard` reports intention-to-treat at its supported
+  scope and supplies a separate adoption estimate only when the registered design identifies it.
 - **J9 — An executive sees a portfolio, not a list (FP-5).** A capital comparison over a crusher upgrade, a screening
   and surge-storage change, a water-treatment project and a terminal lease evaluates all of them on one external cash
   ledger and shared scenario paths (§26). The card shows that the cheaper screening change dominates the crusher, and
@@ -450,7 +450,7 @@
 |---|---|
 | ANTI-1 | Claiming an agent manages aggregates better from a score it could game |
 | ANTI-2 | Presenting a point-estimate site quantity from public data as a fact |
-| ANTI-3 | Joint pricing, shared adaptive markets or rival tracking across firms |
+| ANTI-3 | Joint pricing or real rival tracking, and shared adaptive markets in the operator benchmark (§32.5) |
 | ANTI-4 | Stand-in data counted toward a real gate (L4) |
 | ANTI-5 | Process records that overstate status (L5, L11, L13) |
 | ANTI-6 | Safety bought by refusal: a policy that avoids every error by declining every profitable feasible action (GATE-GYM-07 fails it) |
@@ -523,7 +523,7 @@
 
 | Program | Capability | Acceptance (fixed in advance) | Gate and first milestone | Home |
 |---|---|---|---|---|
-| FP-1 private operator twin | tenant-local `TwinCalibration` connects tickets, plant measurements, work windows, assays, maintenance, contract terms and collections to the physical and economic parameters they inform. Support, bias, equipment change, missingness and revisions stay visible. Calibration, model selection and prospective evaluation are separate roles | two otherwise identical private twins get different authorized measurement histories. The richer one supports a narrower, correct decision on a held operating period and stays uncertain on an unmeasured mechanism. No fitted state appears in another tenant, the public twin or a benchmark. A grant expiry runs the defined artifact lifecycle | GATE-FIELD-01: M2 capability (synthetic tenant), M3 capability (real tenant, OPEN-PROG-2) | §24.5 |
+| FP-1 private operator twin | tenant-local `TwinCalibration` connects tickets, plant measurements, work windows, assays, maintenance, contract terms and collections to the physical and economic parameters they inform. Support, bias, equipment change, missingness and revisions stay visible. Calibration, model selection and prospective evaluation are separate roles | two otherwise identical private twins get different authorized measurement histories. The richer one supports a narrower, correct decision on a held operating period and stays uncertain on an unmeasured mechanism. No fitted state appears in another tenant, the public twin or a benchmark. A grant expiry runs the defined artifact lifecycle | GATE-FIELD-01: M2 capability (synthetic tenant), M3 capability (real tenant, OPEN-PROG-2 and OPEN-DATA-6) | §§24.5, 24.8 |
 | FP-2 operator-run studies | eligible opportunity roster, proposed and frozen design, recorded human implementation, adherence, overrides, spillovers and lag. Intention-to-treat is kept apart from the effect of adoption. Null and adverse findings are preserved. Quasi-experiments qualify only under their own assumptions | recover a planted simulated effect; expose confounding in a selected-adoption example; handle noncompliance and carryover per the frozen design; then one prospective operator study at its actual support | GATE-STUDY-01: M2 capability (simulated), M3 capability (prospective, tenant-gated) | §24.8 |
 | FP-3 downstream functional performance | grading, shape, texture, fines character and absorption evaluated against the receiving mix's supported performance and total functional cost. Customer value, producer capture and resource use are reported separately; there is no universal willingness-to-pay model | a held panel holds three cases: a cheaper-per-ton aggregate that loses on functional cost; a fines-rich option that wins under a qualified formulation; a packing improvement that fails on workability or durability. The recommendation survives blend evidence and company cash | GATE-QUAL-02: M3 capability (synthetic panel), M4 capability (authorized local data) | §18 |
 | FP-4 evidence procurement | the measurement operation itself is planned: sampling support, preparation loss, lab queue, method precision, turnaround, staff, cost and inconclusive results. Portfolios are chosen against the decisions they can still change, under the registered `EvidenceValueCriterion` | under a fixed budget the planner chooses support, assay and timing. It picks the joint campaign in a shared-bias case, declines a costly test that cannot change a feasible action, and reproduces KA-AGG-26 plus a case where no world is eliminated yet expected regret falls | GATE-DEC-02: M2 capability | §27.4 |
@@ -666,7 +666,7 @@
 NONGOAL-8 | no LOC budgets | §5
 ANTI-1 | no improvement claim from a gameable score | §5
 ANTI-2 | no public point-estimate site quantity presented as fact | §5
-ANTI-3 | no joint pricing, shared adaptive markets or rival tracking | §5
+ANTI-3 | no joint pricing or real rival tracking, and no adaptive rivals in the operator benchmark | §5
 ANTI-4 | no stand-in data toward a real gate | §5
 ANTI-5 | no overstating process records | §5
 ANTI-6 | no safety bought by refusing every profitable feasible action | §5
```

```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -163,7 +163,7 @@
 | M1 | GATE-SEAL-02 | domain-separated randomized commitments for hidden truth, assignments and sensitive transcripts; PX-AGG-24 dictionary attack; protected CAS projections consumed by §13.4; authorized openings on Linux and macOS | exit | WP-16 | BD-060 | date moves (KILL-GYM-SEAL) |
 | M1 | GATE-HAUL-02 | deployed wedge tour certificate binding vehicle, route, return, driver duty state, qualification and dated applicability (KA-AGG-22) | exit | WP-15 | BD-061 | date moves (KILL-HAUL-LEGAL) |
 | M1 | GATE-ACCT-03 | independent `AccountingPolicyOracle` on BD-041's frozen wedge event roster, including KAT-AGG-17 | exit | WP-17 | BD-062 | date moves |
-| M1 | GATE-SURF-03 | cockpit v0: read-only views over the CLI query layer inside `fquarry-cli`; a manager and a fresh agent complete the same wedge job and name the change in feasible actions and cash | capability | WP-19 | BD-063 | withhold the cockpit claim; proved CLI reads remain |
+| M1 | GATE-SURF-03 | cockpit v0 in `fquarry-cli`: §34.8 seven-workload receipts, 2/2 on-time manager/agent completions, exact feasible/cash change, stale-cut controls and zero scope escapes | capability | WP-19 | BD-063 | withhold the cockpit claim; proved CLI reads remain |
 | M1 | INT-SLICE-002 | the wedge plant replaces the fixture plant on the parcel-to-cash slice | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
 | M1 | INT-SLICE-004 | live DecisionCard with a witnessed counterexample world and a priced evidence request | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
 | M1 | INT-SLICE-005 | one sealed paired policy trial → confirmation receipt → independent verification | capability | WP-30 | BD-055 | withhold the slice claim; repair before the next build |
@@ -196,7 +196,7 @@
 | M2 | GATE-QUAL-03 | §18.8 KA-AGG-28 population from genealogy, with §§21–22 reverse custody, credit, replacement, installed exposure and the release record kept | capability | WP-33 | BD-045 | withhold affected incident and reverse-flow capability |
 | M2 | GATE-FIELD-01 | FP-1 synthetic-tenant `TwinCalibration` pair: selective tightening on a held period, unmeasured mechanism stays uncertain, cross-tenant and public refusal (FQUARRY-REF-460), versioned purpose review, grant-expiry lifecycle | capability | WP-34 | BD-045 | KILL-FIELD-1 (public and fixture analogs remain); a failed pair or a leak also fires KILL-PROG-FIELD-CAL |
 | M2 | GATE-STUDY-01 | FP-2 simulated: planted-effect recovery, selected-adoption confounding exposed, four-design non-inflation, noncompliance, carryover and shared-capacity interference per the frozen design; dispatch and own-price operands | capability | WP-34 | BD-045 | withhold the causal study claim; keep `ObservationalConcordance` / `SimulatorPairedContrast` (KILL-PROG-STUDY on its M2 trigger) |
-| M2 | GATE-GYM-07 | integrated season: ten connected synthetic episodes admitted by M2, each with its matched positive case; useful completion beside invalid-action and unsupported-claim rates | capability | WP-35 | BD-045 | withhold the season claim; component gates keep their own dispositions |
+| M2 | GATE-GYM-07 | integrated season: ten frozen M2 episodes with matched positives. Complete every useful positive on time with zero invalid accepted actions and zero unsupported asserted claims (§32.9). Missing episode evidence is Pending. | capability | WP-35 | BD-045 | withhold the season claim; component gates keep their own dispositions |
 | M2–M3 | GATE-AUTH-05 | tenant-gated MVC-2 physical-claim controls (§24.8) | capability | WP-26 | BD-046 | KILL-FIELD-1 |
 | M2–M3 | GATE-ACCT-02 | 2/2 held, tenant-approved period closes | capability | WP-26 | BD-046 | KILL-PROG-FA |
 | M3 | GATE-SCOPE-01 | exact M3 crate (`fquarry-wash`, `fquarry-tui`) and verb allowlists | exit | WP-01 | BD-046 | date moves (KILL-SCOPE-1) |
@@ -212,9 +212,9 @@
 | M3 | GATE-DEP-02 | optional 3D block overlay, held-out phase-decision value | capability | WP-25 | BD-046 | KILL-DEP-BLOCK |
 | M3 | GATE-WASH-02 | FA-3 mode-by-mode site, pond and treatment closure incl. press cycles, clarification and seasonal operation (§16.8); independent of fidelity promotion | capability | WP-25 | BD-046 | withhold the affected wash path and full FA-3 acceptance |
 | M3 | GATE-SURF-03 | cockpit TUI over the same query layer: parity, `ServiceObjective` at the decision deadline and visible stale cuts | capability | WP-25 | BD-046 | withhold the TUI cockpit; qualified CLI and card views remain |
-| M3 | GATE-FIELD-01 | FP-1 real-tenant `TwinCalibration` under its grant (OPEN-DATA-6): compartment, prospective holdout, lifecycle and the `ModelConditional` ceiling | capability | WP-34 | BD-046 | KILL-FIELD-1 (public and fixture analogs remain); a failed pair or a leak also fires KILL-PROG-FIELD-CAL |
+| M3 | GATE-FIELD-01 | FP-1 real-tenant `TwinCalibration` under its grant (OPEN-DATA-6): compartment, selective improvement on the prospective holdout, lifecycle and the `ModelConditional` ceiling | capability | WP-34 | BD-046 | KILL-FIELD-1 (public and fixture analogs remain). A leak also fires KILL-PROG-FIELD-CAL. |
 | M3 | GATE-STUDY-01 | FP-2 prospective operator-executed study (OPEN-DATA-6, OPEN-STUDY-1) at its actual support, with recorded assignment and adherence, issuing a `CausalEvidenceCard` | capability | WP-34 | BD-046 | withhold the causal study claim; keep `ObservationalConcordance` / `SimulatorPairedContrast` (KILL-PROG-STUDY at its M4 trigger) |
-| M3 | GATE-GYM-07 | integrated season: all twelve connected episodes with matched positive cases | capability | WP-35 | BD-046 | withhold the season claim; the independently qualified M2 episodes remain |
+| M3 | GATE-GYM-07 | integrated season: all twelve connected episodes under the §32.9 pass rule, including the bounded synthetic capital fixture | capability | WP-35 | BD-046 | withhold the season claim; the independently qualified M2 episodes remain |
 | M3 | GATE-QUAL-02 | FP-3 held synthetic mix panel: the three §6.4 cases on independently checked functional cost and company cash | capability | WP-36 | BD-046 | withhold FP-3; ordinary lot qualification remains |
 | M3 | GATE-GYM-08 | FP-6 protocol: licensed broker, `InferencePolicyArtifact` recording, trace replay, budgets, hidden-world canaries (PX-AGG-25) | capability | WP-37 | BD-046 | withhold model-in-loop evaluation; the compiled-policy interpreter remains (KILL-PROG-LIC applies) |
 | M4 | GATE-SCOPE-01 | exact M4 crate (`fquarry-capital`, `fquarry-fa-bridge`, accounting pack) and verb allowlists | exit | WP-01 | BD-047 | date moves (KILL-SCOPE-1) |
@@ -417,7 +417,7 @@
 | BD-060 | Hiding commitments and authorized openings | BD-012, BD-023, BD-036 | GATE-SEAL-02: domain-separated randomized commitments, the PX-AGG-24 dictionary attack refused, protected CAS projections and authorized openings on Linux and macOS |
 | BD-061 | Driver-legal tour certificates | BD-034, BD-035 | GATE-HAUL-02: KA-AGG-22 tour certificate with vehicle, route, return, driver duty state, qualification and dated applicability on the wedge tour path, with its negatives |
 | BD-062 | Independent accounting classification oracle | BD-041, BD-042, BD-021 | GATE-ACCT-03: the independent oracle classifies the signed event roster from original evidence. Run the entity/period, unresolved-policy and wrong-but-balanced KAT-AGG-17 controls against the §25.8 oracle and scoped FA parity witness. |
-| BD-063 | Cockpit v0 | BD-024, BD-041 | GATE-SURF-03 M1: read-only views inside `fquarry-cli` over the CLI query layer; a manager and a fresh agent complete the same wedge job and name the change in feasible actions and cash |
+| BD-063 | Cockpit v0 | BD-024, BD-041 | GATE-SURF-03 M1 (§34.8): seven measured workloads, burst/reconnect and freshness controls, 2/2 on-time useful completions and zero escapes. On the paired job show 60 → 70 dry st served and +$20 contribution. |
 | BD-064 | M1 scope measurement | BD-025 and other producers on `exit` rows claimed at M1, except BD-044 and BD-065 | GATE-SCOPE-01 M1 on the finished tree: 12 main plus `xtask`, ≤ 2 ingest, the 13th-main-crate negative and no `.github/workflows` path |
 | BD-066 | Live stack admission | BD-001, BD-010, BD-011 | GATE-SUB-STABLE-01 (thin slim+process stable on both targets, or the recorded ADJ-P-2 fallback) and GATE-STACK-USE-01 (Consume rows admitted) checked against the matching INT-AS-001 native witness, not against the candidate build alone |
 | BD-065 | M1 receipt collection and design lint | BD-064 and non-collector producers on `exit` rows claimed at M1 | GATE-VERIFY-01 input roster reconciled under §41.2 (duplicate LP receipt cannot fill the WLS slot). GATE-VERIFY-02 checks M1 and registered M2 designs, including anchors. Both outputs go to BD-044. |
```


```diff
--- a/planning/plan_parts/P8_lead.md
+++ b/planning/plan_parts/P8_lead.md
@@ -228,7 +228,7 @@
 | M4 | GATE-CAP-03 | FP-5 coupled capital portfolio and plant-topology synthesis on one cash ledger and a persistent regime path (KA-AGG-30), consuming §16.8 topology, sequence, screen/storage and water-complement receipts; feasible incumbent and bound on timeout | capability | WP-38 | BD-047 | withhold portfolio/topology promotion; keep single-case GATE-CAP-02 comparisons and the verified incumbent and bound (KILL-PROG-PORTFOLIO on its trigger) |
 | M4 | GATE-PLANT-04 | FP-7 circular intake, treatment and qualified output: the three §6.4 cases with inbound custody, contamination, rejects, incidents, disposal, requalification and distinct cash flows | capability | WP-38 | BD-047 | withhold FP-7; recycled feed stays a substitution parameter |
 | M4 | GATE-QUAL-02 | FP-3 on authorized local mix and performance data with held performance tests and a supported economic comparison | capability | WP-36 | BD-047 | withhold FP-3; ordinary lot qualification remains |
-| M4 | GATE-GYM-08 | FP-6 confirmation: fresh paired inference, online agent vs compiled policy vs specialist baselines on matched opportunities, cost and deadlines, within the claim family; PX battery | capability | WP-37 | BD-047 | withhold model-in-loop promotion; the interpreter remains (KILL-PROG-LIC applies) |
+| M4 | GATE-GYM-08 | FP-6 confirmation: fresh paired inference, online agent vs compiled policy vs specialist baselines on matched opportunities, cost and deadlines, within the claim family, with the applicable GATE-GYM-03/04/05 and GATE-SEAL-02 receipts | capability | WP-37 | BD-047 | withhold model-in-loop promotion; the interpreter remains (KILL-PROG-LIC applies) |
 | M4 | GATE-GYM-09 | fictional multi-firm research lane: adaptive rivals, isolated research receipts and authority, no route to tenant, commercial or training sinks | capability | WP-37 | BD-047 | withhold the research lane; the single-firm benchmark remains; publication follows ADJ-P-8 review and OPEN-PROG-1 |
 
 <!-- GEN:GATE-MILESTONES -->
@@ -292,11 +292,11 @@
 | WP-31 | operator data-access program (§6.5): data inventory, schema maps, minimum viable export, grant template and governance package; partner review by M2; the owner makes all contact | `docs/partner/` (evidence lead); `fquarry-ingest::dialects` schema maps | WP-08 | none: a program deliverable, reported in the delivered-capability report (§45.1); its disposition feeds GATE-FIELD-01 M3 and OPEN-PROG-2 | M0–M2 |
 | WP-32 | `PlanEvidenceBundle` (ADR-VERIFY-07): plan digest, full commit ids, reachable archives, blob digests, locks, feature unions, toolchains, research records; premise status per §40 | `fquarry-verify::plan_evidence` | WP-01, WP-06, WP-10 | GATE-VERIFY-04 | M0 |
 | WP-33 | M2 operational loop: receivables, procurement and quality incidents on the common dated cash path | `fquarry-market::receivables`, `fquarry-plant::procurement`, `fquarry-materials::incidents` | WP-12, WP-15, WP-18, WP-21 | GATE-MKT-03, GATE-PROC-01, GATE-QUAL-03 | M2 |
-| WP-34 | tenant calibration and study platform: `TwinCalibration` compartments, grant lifecycle, `CausalStudySpec`, `EvaluationDesign`, `CausalEvidenceCard` | `fquarry-field::calibration`, `fquarry-decide::study` | WP-16, WP-22, WP-24; WP-26 and a grant for the M3 stages | GATE-FIELD-01 (M2, M3), GATE-STUDY-01 (M2, M3) | M2–M3 |
+| WP-34 | tenant calibration and study platform: `TwinCalibration` compartments, grant lifecycle, `CausalStudySpec`, `EvaluationDesign`, `CausalEvidenceCard` | `fquarry-field::calibration`, `fquarry-decide::study` | WP-16, WP-22, WP-24; scope-matched authority and field import receipts for each M3 stage | GATE-FIELD-01 (M2, M3), GATE-STUDY-01 (M2, M3) | M2–M3 |
 | WP-35 | integrated acceptance season: twelve connected episodes (§6.4, §32) | `fquarry-gym::season` | WP-16, WP-21, WP-24, WP-33, WP-34; WP-25 for the M3 episodes | GATE-GYM-07 (M2, M3) | M2–M3 |
 | WP-36 | downstream performance contracts (FP-3) | `fquarry-materials::downstream` | WP-12, WP-21; WP-26 and a grant for local data | GATE-QUAL-02 (M3, M4) | M3–M4 |
 | WP-37 | model-in-loop evaluation (FP-6) and the fictional multi-firm research lane | `fquarry-gym::inference`, `fquarry-gym::research` | WP-16, WP-22, WP-35 | GATE-GYM-08 (M3, M4), GATE-GYM-09 (M4) | M3–M4 |
-| WP-38 | capital portfolio, plant topology and circular materials (FP-5, FP-7) | `fquarry-capital::portfolio`, `fquarry-plant::topology`, `fquarry-plant::circular` | WP-25, WP-27, WP-33 | GATE-CAP-03, GATE-PLANT-04 | M4 |
+| WP-38 | capital portfolio, plant topology and circular materials (FP-5, FP-7) | `fquarry-capital::portfolio`, `fquarry-plant::topology`, `fquarry-plant::circular` | WP-25 and WP-33 for applicable domain receipts. WP-27 cash and reserve interfaces for GATE-CAP-03 only | GATE-CAP-03, GATE-PLANT-04 | M4 |
 
 The synthetic company tier uses the in-gym fold and `NotBookedInFA` workpapers (ADJ-X7-2). Company scope requires
 both synthetic exit gates. GATE-AUTH-06 may admit proved desk scope as specified in §45.3. Posted-book admission
```

### R5-cod_4-06 — Use one timed reclaim budget for all uses of a lot

D.4 limits each lot-to-SKU shipment to the reclaimable amount independently. With 120 dry st physically present and 100 reclaimable now, two eligible 60-st SKU flows pass that line and the physical balance. The plan can therefore promise 20 inaccessible tons. P3A §17.5 makes reclaim a dated view with shared equipment, and §17.8 KA-AGG-18's 1 h and 3 h branches require those constraints in the same schedule. This is a separate issue from the open promise-ownership seam.

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -102,10 +102,12 @@
   allocation inside each. It then replays the winning sequence independently. Toy KA-AGG-17: an 8-hour shift makes A
   or B at 100 dry st/h with 400 st demanded of each. The relaxation returns 800 st. A mandatory 2-hour A→B changeover
   leaves 6 production hours if both are made, so 600 st is the realizable maximum.
-- Reclaimable stock (ADJ-E1-07). Physical balance I_{l,t} and reclaimable stock R_{l,t} are separate constraints.
-  R_{l,t} ≤ I_{l,t} is derived from the `ReclaimableInventoryView` (faces, layers, access path, loader rate, holds),
-  and x_{l→a,t} ≤ R_{l,t} plus any feasible rehandle. KA-AGG-18: 100 st buried under 50 st that needs a separate
-  destination cannot serve an immediate 100 st promise without a feasible rehandle.
+- Reclaimable stock (ADJ-E1-07). At each dispatch cut, total shipments across all uses of a lot obey
+  Σ_a x_{l→a,t} ≤ R_{l,t} ≤ I_{l,t}, with inventory and flows measured through the same cut. Derive R from
+  `ReclaimableInventoryView` on one feasible calendar across lots. Count rehandled stock only after its access,
+  loader time, destination and hold predicates are witnessed. KA-AGG-18: 50 dry st of cover at 50 dry st/h
+  leaves zero buried stock available in 1 h. In 3 h that same calendar can also reclaim the buried 100 dry st.
+  Mutation: with 120 dry st physical and 100 reclaimable, reject two concurrent 60-dry-st uses of the same lot.
 - Future production (ADJ-E1-08). Production in a future period backs only a `ConditionalPromise` against
   `ProductionCapabilityCertificate` capacity. Two promises cannot consume the same capacity. Shipment flow
   x_{l→a,t} needs a `LotReleaseCertificate` at cut t. A late or failed assay consumes the real delay and triggers
```


### R5-cod_4-07 — Keep the statistical assumptions and wire statuses explicit

The reset probability is exact for independent true-null tests at size .025. The family upper bound uses the sum of allocated levels and does not require independence. D.8 also omits feasibility from the bound status and uses a derived routing label where §8.4 and §31.8 use the raw `WithinMargin` field. A copy of the appendix into agent docs should preserve the distinction and the strict L > m rule.

```diff
--- a/planning/plan_parts/P7_lead.md
+++ b/planning/plan_parts/P7_lead.md
@@ -217,8 +217,8 @@
   selection scope. A new `PolicyArtifactId` never resets it. Existing admissions keep their original index through
   retries and independent reproduction (ADJ-E1-13). `ClaimFamilyId` is the sole key, here, in §11, §32, App. D.8 and
   the power register. A genuinely new family needs a recorded definition and an account of whether its claims will
-  later be selected or combined. Counterexample: 100 true-null policies, each treated as "request 1", give at least
-  one false promotion with probability 1 − .975¹⁰⁰ = .92048; family spending through 100 requests totals
+  later be selected or combined. Counterexample: 100 independent true-null tests, each at exact request-one size
+  .025, yield at least one false promotion with probability 1 − .975¹⁰⁰ = .92048. Family spending through 100 totals
   .05 × 100/101 = .049505 (PX-AGG-22). Request i uses the
   one-sided level α_i = 0.05/[i(i+1)]: 0.025, 0.00833, 0.00417, 0.0025, … Inside one request, every required stress
   must clear at α_i under the registered 5–7-stress M1 cap. This is an intersection-union test needing no further
@@ -327,7 +327,7 @@
 | Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
 | Federal bridge formula, table parity | 500 [LN/(N − 1) + 12N + 36]; (3, 9 ft) raw 42,750 lb; (4, 20 ft) raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb: nearest 500 lb, exact ties down | ADJ-X4-1, ADJ-R1-1, App. D.5 |
 | Consecutive-tandem exception, N = 4, L = 36 ft | 500 [48 + 48 + 36] | raw 66,000 lb; 23 CFR 658.17(e) permits 34,000 lb on each tandem (68,000 lb), subject to the other limits | ADJ-X4-1, App. D.5 |
-| Lifetime α key (PX-AGG-22) | 1 − .975¹⁰⁰ vs .05 × 100/101 | .92048 if a digest resets the index; .049505 under claim-family spending | ADJ-E1-13 |
+| Lifetime α key (PX-AGG-22) | 1 − .975¹⁰⁰ vs .05 × 100/101 | .92048 for 100 independent exact-size resets. Family upper bound .049505 without independence. | ADJ-E1-13 |
 | Joint coverage of marginal intervals (KA-AGG-31) | .95¹⁰⁰ | .0059205 | ADJ-E1-14 |
 | Rare-regime null mixture (KA-AGG-34) | .98 × .01 + .02 × .90; P(X ≤ 80 \| 2,000, .0278) | .0278 pooled; the gate passes with probability .999309 | ADJ-E1-15 |
 | Ever-alarm over repeated looks | 1 − .97¹⁰⁰ | .95245 | ADJ-E1-15 |
```

```diff
--- a/planning/plan_parts/PD_lead.md
+++ b/planning/plan_parts/PD_lead.md
@@ -207,17 +207,18 @@
 - Superiority request i uses α_i = 0.05/[i(i + 1)]; the total through K requests is 0.05 K/(K + 1). Requiring every
   required stress to clear is an intersection-union test; register joint power at the actual request index (§32).
   The index i is keyed by `ClaimFamilyId` alone. A changed policy digest, alias, author, checkpoint, comparator or
-  analysis is the next request in the same family, never request 1 again. With 100 digest resets the false-promotion
-  probability would be 1 − .975¹⁰⁰ = .92048 rather than at most .05 × 100/101 = .049505 (ADJ-E1-13, PX-AGG-22).
+  analysis is the next request in the same family. For 100 independent exact-size resets, the false-promotion
+  probability is 1 − .975¹⁰⁰ = .92048. The family bound is .05 × 100/101 = .049505 without independence
+  (ADJ-E1-13, PX-AGG-22).
 - Coverage composition (ADJ-E1-14). k independent marginal (1 − β) intervals intersect to joint coverage (1 − β)^k:
   .95¹⁰⁰ = .0059205 (KA-AGG-31). A `SetCoverageReceipt` needs a simultaneous construction, an explicit allocation
   (Bonferroni β/k) or a validated joint model, or else it records `ConditionalOnly`. A selection test spending α on
   the same claim composes conservatively as α + β. Exact physical bounds need no β.
-- Orthogonal bound statuses (ADJ-E1-14, KA-AGG-32). Direction, materiality, coverage and proof are separate fields,
-  and routing is derived from them. In a paired USD comparison with margin m = $3, the interval [1, 4] is `Positive`
-  in direction with `Unresolved` materiality (it straddles 3), complete coverage and a `VerifiedOuter` proof, so
-  routing is `EnclosureUnresolved`. [1, 2] and [−2, −1] keep their direction and are `BelowMateriality`; the singleton
-  [0, 0] is `ExactZero`. A sign-crossing outer bound with no witnesses of opposite sign is not a `FeasibleReversal`.
+- Orthogonal bound statuses (ADJ-E1-14, KA-AGG-32). Routing is derived from feasibility, direction, materiality,
+  coverage and numerical proof (§8.4). With `PairedThroughout`, qualified coverage, `VerifiedOuter` and m = $3,
+  [1, 4] USD has `Positive` direction and `Unresolved` materiality (`EnclosureUnresolved`). Material superiority
+  requires L > m. [1, 2] and [−2, −1] preserve direction with `WithinMargin` materiality (routing `BelowMateriality`).
+  [0, 0] is `ExactZero`. An enclosure crossing zero needs opposite-sign feasible witnesses for `FeasibleReversal`.
 - Null scope (ADJ-E1-15). For a generator mixture with weights w_r and regime alarm rates a_r, a pooled panel
   estimates Σ w_r a_r. With w = (.98, .02) and a = (.01, .90) that is .0278, and P(X ≤ 80 | n = 2,000, p = .0278) =
   .999309 (KA-AGG-34). The panel earns `AverageUnderGenerator` only. `UniformOverRegisteredRegimes` needs every
```

## E1 integration coverage

| Ruling | Disposition on the assigned text |
|---|---|
| E1-23 / B01 | Concrete in P01 §1.3 and P4 §28. `IssuerPropertyDisclosure` carries property support, selection, basis and vintage. Item 1304 applies to material properties and explains why it is a selected observation class. [17 CFR 229.1304](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.1300/section-229.1304) |
| E1-24 / B02 | Concrete in §5 and §44.2. `DealCleanRoom` defaults to disabled at M4 under OPEN-CAP-4. §26 supplies purpose, compartment, reviewed outputs and FQUARRY-REF-462 (exit 7). |
| E1-31 / B09, B15 | Concrete in §2.3. Narrow `EstimandAdmission`, four designs in §1.3 and the human implementation boundary hold. §24.8 defines the two GATE-STUDY-01 stages. 13/49 days are sensitivities. J8 needs the identification qualification in -05. |
| E1-47 / A13 | Partial. §6.6 and §45.1 require the person/agent capability report, and WP-31 starts the access program. The fifth executable slice and timely partner handoff need -03. |
| E1-49 / FP-1…8 | Eight separate planned receipts. Stage order and gate IDs match: FIELD-01 M2/M3, STUDY-01 M2/M3, QUAL-02 M3/M4, DEC-02 M2, CAP-03 M4, GYM-08 M3/M4, PLANT-04 M4 and SURF-03 M1/M2/M3. FP-1 and FP-8 handoffs need -05. The §6.4 rationale is present and the cases are labelled DESIGN. |
| E1-50 / season | Home §32.9 fixes 10 M2 and 12 M3 episodes, matched positives, useful completion by deadline and zero invalid accepted actions or unsupported asserted claims. WP-35 correctly owns the capability. Carry the pass rule through -05. |
| E1-13 / I01 | `ClaimFamilyId` is the sole α key in §40.7 and D.8, with the digest-reset control. State the calculation's independence premise using -07. |
| E1-14 / I02, I07 | Separate `NumericalProofReceipt` and `SetCoverageReceipt`, distinct routing and strict superiority at home. D.8 needs the explicit fifth status and canonical materiality label in -07. |
| E1-15 / I03 | Concrete. §40.7 uses `NullFamilySpec` and `AlarmEventSpec`, all three scopes and the stopped-value proof. The pooled and sequential examples match D.8. |
| E1-22 / I14 | Concrete in RISK-09, §1.3 and §24.5. Restricted tenant derivatives keep their compartment. Scope the KILL-PROG-FIELD-CAL trigger to §42.2 as in -05. |
| E1-37 / A01, A02 | A01 removes BD-044's self-edge and restores BD-010 → BD-008. The collector input contract needs -01. A02's inventory belongs to H.1 and the assembler checks registry paths/basenames. |
| E1-38 / A03 | GATE-VERIFY-04 is a WP-32/BD-057 M0 exit with a date-moving failure and three named controls. OPEN-PROG-3 defaults to archives. The typed bundle and distinction from route conformance need -04. |
| E1-41 / A07 | Concrete. ADR-VERIFY-01 and -06 bind immutable inputs and four separately evidenced independence claims. GATE-SCOPE-01 supplies the substituted input and UID-only controls. |
| E1-48 / A14 | Concrete in ADR-VERIFY-08 and the GATE-SCOPE-01 roster. `rch` builds/tests, `dsr` releases and receipts identify host, runner and toolchain. |
| E1-01, -03, -05 / D.1, D.3 | Concrete. Ascending upper-triangular breakage, bypass, mixture-law limits and closed site water retain their controls. |
| E1-06, -07, -08, -10 / D.1, D.4 | Sequence replay and dual labels are concrete. Conditional supply remains distinct from dated release, with the owner/type cross-reference already open in SEAMS_OPEN. The signed residual account cannot issue stock. Joint reclaim capacity needs -06. |
| E1-18, -19 / D.6 | Concrete. Expected regret and worst realization are separate criteria. The optimizer binds one regime path, and the rectangular extension is disclosed with its penalty. |
| Other new P8 stages | GATE-WASH-02, MKT-03, PROC-01, QUAL-03, LEDGER-03, SEAL-02 and GYM-09 match home milestones, treatments and fallback scopes. GATE-HAUL-02 and ACCT-03 match on treatment with the producer dependencies corrected in -02. WP-33 supplies the operating loop, WP-36 the two downstream panels, WP-37 the model/research stages and WP-38 the independently scoped M4 features. |

## Checked and fine

`python3 -I -c` reproduced the crusher outputs `(200/3, 100/3)` and reverse-order `250/3`, 14% fines, the 900-kg tolerance counterexample, 4,000 m³ runoff, 600 realizable dry st, the 1/3-hour reclaim branches, 660/690 driver minutes, the $5/$20 cash choice, $56/$52 downstream cost, −$90/$210 circular margins, $110/$98 tested regret and the exact $514/7 reduction, 10 vs 20 for coherent histories, .92048271/.04950495 family spending, .00592053 joint coverage, .99930903 pooled pass and .95244749 ever-alarm. The cited pin objects resolve locally. No tracked remote branch contains either historical pin, and the manifest candidate on `origin/main` is outside the FA pin's ancestry. No new runtime result is claimed. The diffs apply in order to scratch copies. The patched assembly checked 48 sections and ten appendices, surface and exit-fallback lints found zero issues, and the bead generator expanded 81 beads, 162 stage assignments and 289 edges with no cycle or extra sink. BD-056's generator ownership metadata is a follow-through for the integrator.
