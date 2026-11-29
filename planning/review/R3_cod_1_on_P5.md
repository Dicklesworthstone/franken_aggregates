# Round 3 review · cod_1 · P5

## Summary

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-cod_1-01 | P5:§§32.8, 34.8 | seam | major | Apply SA-04 and test `forecast lanes --show-power` under the lane discovery scope. |
| R3-cod_1-02 | P5:§§34.7–34.8 | seam | major | Apply SA-05 and test the executable `claim explain --show-flip` remedy. |
| R3-cod_1-03 | P5:§33.7 | seam | major | Apply SA-11 and complete the optional claim remedy for a missing source cut. |
| R3-cod_1-04 | P5:§§32.9–32.10 | seam | major | Carry the gym stage scopes and fallback treatments into their home table. |
| R3-cod_1-05 | P5:§§32.3, 33.3, 34.3 | implementability | minor | Give all 15 ADRs a one-sentence Why grounded in the decision each protects. |
| R3-cod_1-06 | P5:§34.8 | correctness | major | Show the usability operating characteristic with the mandatory tasks included. |
| R3-cod_1-07 | P5:§§33.9, 34.8 | seam | major | Restore the distinct stage rows and split safety and scope fallbacks. |
| R3-cod_1-08 | P5:§§34.4, 34.8 | seam | major | Carry the exact decimal-string codec into the generated schemas and route tests. |
| R3-cod_1-09 | P5:§§32.1, 32.4, 32.8, 33.4 | seam | major | Distinguish the two capture clocks and consume the exact forecast commitment. |
| R3-cod_1-10 | P5:§32.5 | seam | major | Bind paired replay to the pinned draw-slot map and test changed opportunities. |
| R3-cod_1-11 | P5:§32.10 | correctness | minor | Show the combined decision threshold behind the .830 Pearson illustration. |

## Changes


### R3-cod_1-01 — Expose the forecast power read in the P5 projection

P2 §11.6 uses `--show-power` in its exit-4 FQUARRY-REF-223 remedy (`P2.md:611`) and declares the read at `P2.md:616–618`. The base form in `P5.md:320` and its M0 discovery check omit the option. Add the optional form from the home, with the same lane visibility and an excluded-lane control. This tests discoverability and read scope. It leaves the audited-information trigger in P8 §45.3 and ADJ-P-6 in force.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -318,5 +318,5 @@
 | `fquarry gym verify --receipt <ref>` | Read-only scoped receipt verification. |
 | `fquarry decision inspect --card <ref> --as-of <cut>` | Scoped card, flip margins and next evidence (§27.7). |
-| `fquarry forecast lanes --json` | Reality, scope, roster, available contracts and effective information. |
+| `fquarry forecast lanes [--show-power] --json` | Reality, scoped lanes, contracts and effective information. |
 | `fquarry forecast register --opportunity <id> --dist <file> --baseline <id>` | Reality, witnessed append. |
 | `fquarry forecast resolve --lane <id> --snapshot <digest>` | Reality, authorized resolution and disposition. |
@@ -1165,6 +1165,7 @@
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
 malformed envelope cases. Require the same results on every admitted projection at its own milestone.
-Under the M0 GATE-SURF-01 CLI stage, resolve `fquarry forecast lanes` and
-`fquarry robot-docs verb forecast lanes`. Verify `action simulate` is absent from the executable registry and
+Under the M0 GATE-SURF-01 CLI stage, resolve `fquarry forecast lanes`, `fquarry forecast lanes --show-power`
+and `fquarry robot-docs verb forecast lanes`. Require the same lane visibility with and without power detail.
+Verify `action simulate` is absent from the executable registry and
 direct invocation exits 2 as an unknown verb (BD-002, GATE-SCOPE-01). Test `capabilities`, `action simulate`
 and `gym confirm status` at their admitted stages. Invoke the actual transport and compare each wire reply to
````


### R3-cod_1-02 — Register and execute the claim flip remedy

P2 §8.6's FQUARRY-REF-202 remedy calls `claim explain --ref ID --show-flip` (`P2.md:150,154`). P5 §34.7 (`P5.md:1133`) lists only `--ref`. The optional mode belongs in generated help and argv validation. A permitted and out-of-scope fixture show whether the mode erodes the evidence boundary. P2's settled `claim why`, `--id` and positional aliases remain governed by §8.6.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -1131,5 +1131,5 @@
 | `fquarry robot-docs schemas` | Generated versioned schemas, exit table and examples. |
 | `fquarry doctor --json` | Pins, active closure, parity, source freshness, witness, custody and rider disposition. |
-| `fquarry claim explain --ref <id>` | Cut, lineage and basis of an authorized claim. |
+| `fquarry claim explain --ref <id> [--show-flip]` | Scoped cut, lineage, basis and optional flip margins. |
 | `fquarry-verify bundle --trust <root-ref> <bundle>` | Offline discrepancy and scope attestations. |
 
@@ -1170,5 +1170,7 @@
 and `gym confirm status` at their admitted stages. Invoke the actual transport and compare each wire reply to
 the canonical CLI fixture under the same role and cut. Parse displayed recovery argv at the receiving boundary.
-For stale or unknown outcomes use the original identity until authoritative status permits fresh preparation.
+For the §8.6 FQUARRY-REF-202 remedy, execute `fquarry claim explain --ref <id> --show-flip` on an admitted
+reference and require an opaque denial on a hidden reference. For stale or unknown outcomes use the original
+identity until authoritative status permits fresh preparation.
 Exercise reduced privilege and disabled routes so the output contains only permitted remedies. Add scoped
 redaction, evidence, reply and process-failure controls for each enabled route.
````


### R3-cod_1-03 — Bind P5 refusal guidance to usable scoped argv

FQUARRY-REF-303 in `P5.md:858` omits the dated cut required by §33.8 (`P5.md:875`). The independent P3C row at `P3C.md:1127` is queued for its own integrator. The FQUARRY-REF-309 row at `P5.md:864` also advertises `claim explain` without giving its reference grammar. P3C §23.7 (`P3C.md:183–185`) already specifies when that secondary action can be offered. Emit authorized parameters through `next_actions`, and keep the primary doctor command usable without a claim reference.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -856,5 +856,5 @@
 | FQUARRY-REF-301 `WorldEffectDenied` | 7 | `fquarry robot-docs verb action prepare`. |
 | FQUARRY-REF-302 `StaleBasis` | 6 | `fquarry action status --occurrence <id>`. Refresh if absent. |
-| FQUARRY-REF-303 `MandateUnavailable` | 7 | `fquarry desk brief` for the charter and permitted escalation. |
+| FQUARRY-REF-303 `MandateUnavailable` | 7 | `fquarry desk brief --as-of <cut>` for scoped escalation. |
 | FQUARRY-REF-304 `SharedResourceUnavailable` | 6 | `fquarry plan check --ref <ref>` for scoped shortfall/fallback. |
 | FQUARRY-REF-305 `ObligationEvidenceRequired` | 7 | `fquarry obligation explain --case <ref>` or a redacted brief. |
@@ -862,5 +862,5 @@
 | FQUARRY-REF-307 `ScopeUnavailable` | 7 | `fquarry robot-docs tour` without disclosing inaccessible references. |
 | FQUARRY-REF-308 `ForecastUnwitnessedOrLate` | 8 | `fquarry forecast lanes` for eligible lanes and cutoffs. |
-| FQUARRY-REF-309 `SourceCutUnavailable` | 4 | `fquarry doctor --json` and permitted `claim explain`. |
+| FQUARRY-REF-309 `SourceCutUnavailable` | 4 | `fquarry doctor --json` for source coverage and basis. |
 | FQUARRY-REF-310 `CommitStatusUnavailable` | 9 | `fquarry action status --occurrence <id>` on the same cell. |
 
@@ -868,4 +868,6 @@
 uncertain Sim-local commit, distinct from a computable `Indeterminate` comparison. Refusals are
 scope-safe and keep permitted `next_actions` even where the underlying reason cannot be disclosed.
+For FQUARRY-REF-303 bind the brief to the authorized decision cut. Omit its argv if no cut can be supplied.
+For FQUARRY-REF-309, add `fquarry claim explain --ref <id>` only when the refusal includes a visible claim reference.
 
 ### 33.8 Verbs and what an agent sees
````


### R3-cod_1-04 — Carry the exit-stage treatments into the gym home

P5 §32.9 already has the new M1 seal row with the right WP-17/BD-041 pair. P8 §45.3 (`P8_lead.md:70,129,311`) requires separate fixture and production witnesses on the two OS layouts and moves either date on failure. A passing M0 fixture cannot close the M1 production stage. In the same home table, GATE-GYM-02 and -06 may narrow under separate receipts, while -01, the two -03 exits and -05 keep the date open. Add the M2 and M4 GATE-GYM-03 capability rows from `P8_lead.md:160,183`; their failure withholds the route. §45.1 and ADJ-R1-2/3 govern receipts and verdicts throughout. The remaining P8 seam is §46's WP-17 done-gate list (`P8_lead.md:228`), which omits GATE-SEAL-01 (M1) even though §45.3 and BD-041 assign it there. The P8 integrator should add that stage to WP-17's done-gate cell.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -338,13 +338,15 @@
 | Gate | Stage | Requirement | Failure |
 |---|---|---|---|
-| GATE-SEAL-01 | M0 exit, WP-05/BD-012 | Replay and denied-read per OS. Zero disclosures. | KILL-GYM-SEAL |
-| GATE-SEAL-01 | M1 exit, WP-17/BD-041 | The same on the M1 production policy path, Linux and macOS. | KILL-GYM-SEAL |
-| GATE-GYM-01 | M1 exit, WP-17/BD-041 | Six trace links, ordinary `Cx` path and source-derived KA. | Discovery only; date moves |
-| GATE-GYM-02 | M1 exit, WP-16/BD-037 | Blinded BL-A6 (Dispatch) and BL-A4 (Campaign) vs BL-A2. | KILL-WEDGE-DISC |
-| GATE-GYM-03 | M0 exit, WP-11/BD-023 | 0/20 regression probes for PX-AGG-01..20. | Block claim |
-| GATE-GYM-03 | M1 exit, WP-16/BD-038 | 0/59 per applicable exploit from PX-AGG-01..21. | Block claim |
+| GATE-SEAL-01 | M0 exit, WP-05/BD-012 | Fixture replay and denied-read per OS. | date moves (KILL-GYM-SEAL) |
+| GATE-SEAL-01 | M1 exit, WP-17/BD-041 | Production replay and denied-read on both OSs. | date moves (KILL-GYM-SEAL) |
+| GATE-GYM-01 | M1 exit, WP-17/BD-041 | Six links, live `Cx`, sourced KA and replay. | date moves (discovery only) |
+| GATE-GYM-02 | M1 exit, WP-16/BD-037 | Blinded per-season discrimination at actual index. | narrow: KILL-WEDGE-DISC |
+| GATE-GYM-03 | M0 exit, WP-11/BD-023 | 0/20 escapes with all positive controls firing. | date moves (block claim) |
+| GATE-GYM-03 | M1 exit, WP-16/BD-038 | 0/59 per applicable exploit, PX-AGG-01..21. | date moves (block claim) |
+| GATE-GYM-03 | M2 capability, WP-21/BD-045 | Commercial pricing/efficiency, same 0/59. | Withhold promotion |
+| GATE-GYM-03 | M4 capability, WP-27/BD-047 | Company/Franchise pricing/efficiency, same 0/59. | Withhold promotion |
 | GATE-GYM-04 | M1 capability, WP-16/BD-037 | Per request, hard gates and power. | Ineligible or inconclusive |
-| GATE-GYM-05 | M1 exit, WP-16/BD-039 | Both detector arms, null controls and lifetime spend. | KILL-CAL-1 |
-| GATE-GYM-06 | M1 exit, WP-16/BD-040 | 10 shared cards, ≥3 ambiguous resolved. | Baseline |
+| GATE-GYM-05 | M1 exit, WP-16/BD-039 | Detector arms, null controls, lifetime spend. | date moves (KILL-CAL-1) |
+| GATE-GYM-06 | M1 exit, WP-16/BD-040 | 10 cards, ≥3 ambiguous resolved with priced evidence. | narrow: baseline |
 | GATE-FCST-03 | M0 monitor, WP-09/BD-020 | RL-AGG-04 skill claim awaits audited information. | KILL-FCST-1 |
 | GATE-FCST-04 | M3 monitor, WP-25/BD-046 | Exploratory cohort, 12 independent policies. | KILL-VALIDITY-1 |
@@ -355,5 +357,7 @@
 The M0 DOT monitor sets no date for a skill claim (ADJ-P-6).
 
-**Seal.** Qualify the M0 custody fixture and repeat on the M1 production policy path on Linux and macOS.
+**Seal.** WP-05/BD-012 qualifies the M0 custody fixture. WP-17/BD-041 supplies a separate independent witness on
+both Linux and macOS for the M1 production policy path. Each stage requires positive replay, denied-read and
+zero disclosures. On failure stop affected promotion under KILL-GYM-SEAL and keep that milestone exit open.
 Exercise a positive action and receipt, and reject artifacts requesting host imports or unregistered
 interpreter or schema digests before execution. Check actual process identities, file and IPC reach, inherited
@@ -451,6 +455,7 @@
 (ADJ-X3-1, ADJ-X2-6, X3 [A2]).
 
-**Baseline discrimination.** For each GATE-GYM-02 season freeze the endpoint, margin, information set and
-expected directions. Require blinded discrimination and the expected favorable and adverse control responses
+**Baseline discrimination.** Compare BL-A6 (Dispatch) and BL-A4 (Campaign) against BL-A2 on their respective
+seasons. For each GATE-GYM-02 season freeze the endpoint, margin, information set and expected directions.
+Require blinded discrimination and the expected favorable and adverse control responses
 with ≤200 independent blocks and ≥80% planned power at the assigned index. The single-contrast approximation
 above needs 433 blocks at index 10 for δ=.20, so that design is ineligible. For Dispatch test withheld and late
@@ -505,6 +510,6 @@
 - **KILL-GYM-SEAL.** A leak, broken boundary or material receipt omission stops affected promotions.
   Invalidate affected evidence, retire exposed packs and require fresh proof. Keep unaffected public discovery.
-- **KILL-WEDGE-DISC.** One redesign on fresh held worlds after failed discrimination within budget. If still
-  failed, retain reconciliation and assurance as the wedge.
+- **KILL-WEDGE-DISC.** A failure can narrow to the H-B5-C micro-wedge under its own independent receipt.
+  Permit one redesign on fresh held worlds within budget. If still failed, retain reconciliation and assurance.
 - **KILL-GYM-FAM.** A credible supported family member reversing a material claim or violating a necessary
   constraint stops promotion on that envelope. Retain scoped discovery and a DecisionCard with the witness.
````


### R3-cod_1-05 — State the reason for every architecture decision

The 15 registered ADRs are present, but most paragraphs specify the mechanism without an explicit reason. The added sentences identify the decision failure each ADR prevents. They preserve the existing alternatives, technical details and citations. ADR-FCST-01 and ADR-FCST-02 are cited here and owned by P2 §11.3.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -60,4 +60,6 @@
 receipt projection (ADJ-P-4, P03-C09).
 
+**Why.** Freezing both policy and protocol prevents feedback from held worlds from changing the comparison.
+
 **ADR-GYM-02 — Schedule virtual events and dated closes.** Every decision clock sees one delayed observation
 cut. Commit coupled actions under preexisting mandates (§33). An outage may create an Event slot and an
@@ -65,8 +67,13 @@
 clock. Reporting partitions leave dated cash, service and obligations invariant (B3 §6.2, IW-01).
 
+**Why.** One event order prevents a different reporting partition from changing who can act or when cash settles.
+
 **ADR-GYM-03 — Check requirements before value.** Product eligibility, service, permit, safety, solvency
 and wall failures precede physical service and dated external cash. Track required staging with the order
 and carrier. Price registered outstanding inventory, reserves and liabilities. If supported terminal
 variants cross feasibility or the claimed margin, hold promotion (ADJ-X3-5, ADJ-X3-6, P03-C02–C07).
+
+**Why.** Checking feasibility first prevents a policy from gaining score by dropping service or carrying unpaid
+obligations.
 
 **ADR-GYM-04 — Compare choices across supported worlds.** A site decision needs a stable comparison under
@@ -75,4 +82,7 @@
 and representativeness. Report minimax regret without a prior. EVSI requires a registered prior interval
 and diagnostic accuracy. Otherwise emit `EvsiIndeterminate` (ADJ-X3-2, P00-C03, P03-C08).
+
+**Why.** The same visible evidence can fit worlds that reverse the decision, so the card identifies what would
+separate them.
 
 **ADR-SEAL-01 — Give truth custody to a distinct operator.** A dedicated `fquarry-sealer` OS user owns
@@ -86,4 +96,6 @@
 subject to GATE-LIC-01, which also governs model-authored artifacts on the actual evaluation workflow.
 An independent authorized auditor can replay within sealed custody (IW-01, IW-30, ADJ-P-1, ADJ-X3-7).
+
+**Why.** Independent custody keeps the policy from reading held outcomes while allowing an authorized replay.
 
 At M0 the sealer qualifies a bounded synthetic custody fixture (WP-05, WP-11). At M1 the sealer and discovery
@@ -592,4 +604,6 @@
 human action through incumbent systems. A signature cannot widen the world (INV-P3, IW-11, ADJ-P-4).
 
+**Why.** A modeled permission or private draft must never open an external effect route.
+
 **ADR-AUTH-02 — Attenuate dated authority down the hierarchy.** A scenario board grants the CEO under a
 `Charter`. The CEO grants regions, regions allocate dated plant/yard/rail rights, and plants delegate scoped
@@ -598,4 +612,7 @@
 every ancestor, including effective time, scope and cumulative exposure. Check bindings durably at release.
 Unfilled signatory roles cause deferral or a registered authorized baseline (IW-11, ADJ-P-4).
+
+**Why.** Charging ancestor exposure jointly prevents individually valid desk mandates from overrunning the shared
+limit.
 
 **ADR-AUTH-03 — Admit coupled business effects in one cell.** Mandates authorize intent. The domain derives
@@ -607,4 +624,6 @@
 (ADJ-X8-1, ADJ-X8-2).
 
+**Why.** A joint fence prevents two locally admissible requests from consuming the same stock, slot or authority.
+
 **ADR-AUTH-04 — Attach obligations to applicable instruments.** The decision cites validity and knowledge
 time, operator/permittee, site, footprint, asset, jurisdiction, instrument version and affected mode. Water
@@ -613,4 +632,7 @@
 trigger recheck of pending decisions and preserve the prior known-at view (§23, ADJ-X8-4).
 
+**Why.** Instrument-level identity keeps coexisting limits intact and prevents a later amendment from rewriting a
+prior decision.
+
 **ADR-AUTH-05 — Scope data grants and review releases.** Approved metrology exports enter via an isolated
 collector and quarantine, then a minimized tenant projection. Bind purpose, owner, retention, visibility
@@ -618,4 +640,6 @@
 and potential MNPI pending human classification. Check the joined release including derived outputs. External
 publication uses an eligible source manifest and named reviewer (ADJ-X2-5, ADJ-X8-5, ADJ-P-8).
+
+**Why.** Two individually admissible aggregates can disclose restricted activity when a recipient combines them.
 
 **ADR-AUTH-06 — Witness coverage, timing and accountable effects independently.** Freeze the opportunity
@@ -625,4 +649,6 @@
 bound. Public evidence replay covers disclosed inputs. Privileged outcome replay requires independent sealed
 access or a separately approved retired-world opening (ADJ-X8-3, IW-30).
+
+**Why.** A valid chain cannot show that the reporter captured every due event or committed before first disclosure.
 
 ### 33.4 Types, worlds and class interfaces
@@ -1007,4 +1033,7 @@
 projection lists (IW-13, IW-24, ADJ-P-3).
 
+**Why.** A shared schema and edition keep help, the executable parser and refusal remedies aligned at each
+milestone.
+
 **ADR-SURF-12 — Give agents a bounded first read and valid recovery.** Start with triage and relevant
 capabilities, then evidence, plan, preparation and permitted action. Refusals identify the specific
@@ -1014,4 +1043,7 @@
 or tool metadata (B7 §6.6, X8 §2).
 
+**Why.** A scoped executable remedy lets the agent recover within its grant without guessing arguments or retrying
+a commit.
+
 Apply §12 and `FMT-ENV-1` across worlds with a closed, typed
 disposition and evidence scope. A durable Sim receipt has `CommittedSim`. A private draft has
@@ -1026,4 +1058,6 @@
 inherit §33 admission and §35 feature/pin rules (ADJ-P-1, ADJ-P-3, X8).
 
+**Why.** Reusing the admission boundary keeps an extra transport from gaining permissions that the CLI would deny.
+
 **ADR-SURF-14 — Make the verifier independent and offline.** `fquarry-verify` verifies canonical payloads,
 provenance, typed unit/vintage/perimeter differences, authorized openings and source arithmetic using
@@ -1031,4 +1065,6 @@
 reconstructs a covered result without a network, author configuration, serving cache or sealer secrets
 (§§13, 33, IW-30). Truth-dependent replay uses the separately authorized sealed lane.
+
+**Why.** Independent inputs let a verifier detect omissions that the serving system's own artifacts could conceal.
 
 ### 34.4 Types and interfaces
````


### R3-cod_1-06 — Compute the usability probability with its critical-task constraint

`P5.md:1176–1182` and P8 §47 BD-043 require four named critical tasks AND ≥18/20 in each of three sessions. P5 gives the threshold-only sensitivity, so it can understate the likely pilot failure rate even in its simple iid model. Conditional on all four critical tasks passing, a session still needs ≥14 of the remaining 16. `p^4 × P[Bin(16,p)≥14]` gives .7795 at p=.95, and cubing gives .4737, compared with .7902 for the threshold alone. These values keep the registered thresholds and the deterministic zero-breach condition intact.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -1179,6 +1179,8 @@
 For iid task outcomes, sum `C(20,k)p^k(1−p)^(20−k)` over `k=18..20`. At task accuracies .85, .90, .95
 and .98, single-session pass probabilities are .405, .677, .925 and .993. For three independent sessions
-the corresponding probabilities are .066, .310, .790 and .979. These sensitivities cover the ≥18/20
-threshold. Report the critical-task and boundary checks separately (`b7_agency_refuters.py:168–173`).
+the corresponding probabilities are .066, .310, .790 and .979 for the ≥18/20 threshold alone.
+Including all four critical tasks, a session passes with `p^4 × P(Bin(16,p)≥14)` under the same iid model.
+The three-session probabilities at those four rates are .025, .139, .474 and .776. Report both observed criteria
+and the deterministic boundary checks separately (`b7_agency_refuters.py:168–173`).
 
 Freeze M2 templates, cases and role grants before intake. Include clock/units, stale/unknown retry,
````


### R3-cod_1-07 — Mirror the distinct authority and surface stages

The home tables omit P8's tenant-gated M2–M3 GATE-AUTH-05 capability and M2 DecisionCard GATE-SURF-02 exit (`P8_lead.md:162–163`, P3C §§24.8, 27.8). The tenant capability has a different WP and bead, and the card stage has its own scorecard and safety fallback. In addition, the terse kill names obscure the mixed fallback on a boundary breach versus a failed usability or completeness criterion. Carry the exact stage treatment and conditional consequences from P8 §§45.1, 45.3. GATE-SURF-01 at M2/M3 remains a capability rather than an exit.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -894,11 +894,15 @@
 | Gate | Stage | TARGET | Failure |
 |---|---|---|---|
-| GATE-AUTH-01 | M0–M1 exit, WP-28/BD-049 | 120/120 schedules, 8/8 controls, 0/1,000 restart faults. | KILL-AUTH-1 |
+| GATE-AUTH-01 | M0–M1 exit, WP-28/BD-049 | 120/120 orders, 8/8 controls, 0/1,000 faults. | date moves (KILL-AUTH-1) |
 | GATE-AUTH-02 | M1 capability, WP-28/BD-049 | Both 100-opportunity traces and all registered strata. | KILL-AUTH-2 |
-| GATE-AUTH-03 | M1 exit, WP-28/BD-049 | Minimum pack positives, mutations and exact replay. | KILL-AUTH-3 |
-| GATE-AUTH-03 | M3 exit, WP-25/BD-046 | Added packs, positives, mutations and exact replay. | KILL-AUTH-3 |
-| GATE-AUTH-04 | M0 exit, WP-03/BD-009 | Roster, time, terminal and resolver controls. | Local replay and history |
-| GATE-AUTH-05 | M2 exit, WP-22/BD-045 | Zero outbound effects in 20 cells and 1,000 paired reads. | KILL-FIELD-1 |
-| GATE-AUTH-06 | M4 exit, WP-27/BD-047 | All outcomes closed, unique effects, zero unexplained USD. | Desk tier |
+| GATE-AUTH-03 | M1 exit, WP-28/BD-049 | Minimum pack controls and exact replay. | date moves (KILL-AUTH-3) |
+| GATE-AUTH-03 | M3 exit, WP-25/BD-046 | Added pack controls and exact replay. | date moves (KILL-AUTH-3) |
+| GATE-AUTH-04 | M0 exit, WP-03/BD-009 | Roster, time, terminal and resolver. | narrow: local replay/history |
+| GATE-AUTH-05 | M2 exit, WP-22/BD-045 | 0/20 outbound effects, 1,000 paired reads. | Mixed, see below. |
+| GATE-AUTH-05 | M2–M3 capability, WP-26/BD-046 | Tenant-gated MVC-2 physical-claim controls. | KILL-FIELD-1 |
+| GATE-AUTH-06 | M4 exit, WP-27/BD-047 | Closed outcomes, unique effects, zero unexplained USD. | narrow: desk tier |
+
+For the M2 GATE-AUTH-05 exit, a write or visibility breach moves the date. Other failures narrow under
+KILL-FIELD-1 to independently verified fixtures/Replay. The tenant-gated capability has its own receipt (§24.8).
 
 **Acceptance details.** Run 5! = 120 base orders of two requests, a retry, a hold and an unrelated update.
@@ -1153,13 +1157,18 @@
 | Gate | Stage | TARGET | Failure |
 |---|---|---|---|
-| GATE-ROBOT-01 | M1 exit, WP-19/BD-043 | ≥18/20 in each of 3 fresh sessions. | KILL-SURF-ERGO |
+| GATE-ROBOT-01 | M1 exit, WP-19/BD-043 | ≥18/20 × 3, all critical tasks, zero breaches. | See below. |
 | GATE-AGENT-01 | M2 capability, WP-22/BD-045 | Completion, restraint, refusals and recovery. | KILL-SURF-ERGO |
-| GATE-SURF-01 | M0 exit, WP-07/BD-024 | CLI parity and executable recovery templates. | KILL-SURF-WIRE |
+| GATE-SURF-01 | M0 exit, WP-07/BD-024 | CLI and recovery-template parity. | date moves (KILL-SURF-WIRE) |
 | GATE-SURF-01 | M2 capability, WP-22/BD-045 | Admitted MCP projection parity. | KILL-SURF-WIRE |
 | GATE-SURF-01 | M3 capability, WP-25/BD-046 | Read-only TUI projection parity. | KILL-SURF-WIRE |
-| GATE-SURF-02 | M0 exit, WP-07/BD-024 | Envelope fixture (§12). | KILL-SURF-WIRE |
-| GATE-SURF-02 | M1 exit, WP-19/BD-043 | Every active M1 route. | KILL-SURF-WIRE |
-| GATE-SURF-02 | M2 exit, WP-22/BD-045 | Every admitted MCP route. | KILL-SURF-WIRE |
-| GATE-SURF-02 | M3 exit, WP-25/BD-046 | Every admitted TUI route. | KILL-SURF-WIRE |
+| GATE-SURF-02 | M0 exit, WP-07/BD-024 | Envelope fixture (§12). | date moves (KILL-SURF-WIRE) |
+| GATE-SURF-02 | M1 exit, WP-19/BD-043 | Every active M1 route. | date moves (KILL-SURF-WIRE) |
+| GATE-SURF-02 | M2 exit, WP-22/BD-045 | Every admitted MCP route. | date moves (KILL-SURF-WIRE) |
+| GATE-SURF-02 | M2 exit, WP-24/BD-045 | 10/10 card views, M1 GATE-DEC-01 receipt, zero scope escapes. | See below. |
+| GATE-SURF-02 | M3 exit, WP-25/BD-046 | Every admitted TUI route. | date moves (KILL-SURF-WIRE) |
+
+A GATE-ROBOT-01 boundary breach moves the date. A failure confined to usability can narrow to independently
+verified verbs and tours under KILL-SURF-ERGO. A DecisionCard scope escape moves the date. A failure confined
+to card completeness can narrow to the independently verified descriptive projection (§27.8, §45.3).
 
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
````


### R3-cod_1-08 — Carry the exact integer contract into generated wire projections

P2 §12.4 specifies checked exact decimal strings, and §12.6 and P8 §45.3/BD-024 already require explicit round-trip and decoder fixtures (`P2.md:742–748,799–801`; `P8_lead.md:75,294`). P5's current transport gate gives only those earlier exit and flag counts. A JSON number can round `2^53+1` to `2^53` before receipt checking, and a parser might silently accept a forged `-0` or an overflowing value. Give the code generator and receiving decoders the §12 contract and replay the existing fixtures on each admitted transport. This does not change the FA subprocess schema.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -1036,6 +1036,8 @@
 **DESIGN.** Persist the generated registry cut, canonical receipt/claim manifests and offline package
 records. Envelopes are projections. `fquarry-wire` owns `FMT-ENV-1` and `NoClaimFlags`, `fquarry-cli`
-owns renderer and parser, and `fquarry-verify` owns independent verification. `FMT-VERBS-1` describes the
-versioned registry fields and generated contract. Selected fields follow.
+owns renderer and parser, and `fquarry-verify` owns independent verification. Generate CLI, MCP and other
+admitted JSON schemas using §12.4's checked decimal strings for exact integer money and quantity components.
+Preserve units and scale, and apply §9.4's reduced-ratio rules. `FMT-VERBS-1` describes the versioned registry
+fields and generated contract. Selected fields follow.
 
 ```rust
@@ -1164,5 +1166,7 @@
 
 Run §12's M0 conformance fixture on 9/9 exit classes, all five or six false-flag mutations, and 3/3
-malformed envelope cases. Require the same results on every admitted projection at its own milestone.
+malformed envelope cases. Also round-trip `2^53+1`, `i128::MIN` and `1/u128::MAX` exactly under the §12.4 codec.
+Run the canonical-decoder negatives for invalid decimal strings, numeric tokens and overflow. Require the same
+results on every admitted projection at its own milestone.
 Under the M0 GATE-SURF-01 CLI stage, resolve `fquarry forecast lanes` and
 `fquarry robot-docs verb forecast lanes`. Verify `action simulate` is absent from the executable registry and
````


### R3-cod_1-09 — Carry the original forecast commitment across intake and replay

P5 §32.1 currently reads as if the mirror and the forecast tape both start Day 1. The spine §S7.7 assigns Week 1 to the priority mirror and Day 1 to the independently witnessed forecast tape. P2 §11.4, §11.6 and §11.7 bind the original bytes and exact comparator to a verified commitment before timing is checked. Carry that contract into the WP-09 handoff, the P5 registration projection and its authority path (`P2.md:545–555,611–614,625–632`; `P8_lead.md:81,220,290`). At the surface, `--baseline` asserts the design's pinned baseline. Letting the caller choose a new one could change a score on the same forecast and outcome.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -32,6 +32,6 @@
 envelopes. Annual labour productivity is a weak prior distinct from plant rate. At M1 use T0 regime slates
 and campaign LP. A frozen trace must cross Tally, slate, load reservation, dispatch fulfilment, signed
-receipt and independent verification before adding a decision path. Day-1 mirror and forecast tape operate
-on an independent schedule (§38, ADJ-P-6).
+receipt and independent verification before adding a decision path. Keep the Week-1 priority mirror (§38)
+and Day-1 independently witnessed forecast tape (§11) on their own schedules (ADJ-X2-4, ADJ-P-6).
 
 ### 32.2 Verdicts on method
@@ -99,7 +99,7 @@
 **DESIGN.** Persist schema-versioned `TaskSpec`, `PolicyArtifact`, `ConfirmationRequest`,
 `ConfirmationAdmission`, `Receipt`, private `WorldSpec` and scoped `WorldCommitment` through §13 journal
-and CAS. Reuse §11's `ForecastRegistration` and `ResolutionReceipt` in `fquarry-ledger::forecast_registry`
-and §27's single `DecisionCard` schema. Exchange binds purpose, length, source access, parent head, cutoff
-and producer. Selected persisted fields follow.
+and CAS. Reuse §11's commitment-bearing `ForecastRegistration` and `ResolutionReceipt` in
+`fquarry-ledger::forecast_registry` and §27's single `DecisionCard` schema. Exchange binds purpose, length,
+source access, parent head, cutoff and producer. Selected persisted fields follow.
 
 ```rust
@@ -319,9 +319,11 @@
 | `fquarry decision inspect --card <ref> --as-of <cut>` | Scoped card, flip margins and next evidence (§27.7). |
 | `fquarry forecast lanes --json` | Reality, scope, roster, available contracts and effective information. |
-| `fquarry forecast register --opportunity <id> --dist <file> --baseline <id>` | Reality, witnessed append. |
+| `fquarry forecast register --opportunity <id> --dist <file> --baseline <id>` | Reality, exact baseline assertion. |
 | `fquarry forecast resolve --lane <id> --snapshot <digest>` | Reality, authorized resolution and disposition. |
 | `fquarry forecast score --lane <id> --author <id>` | Reality/Replay, first-vintage score or labelled hindcast. |
 
 Return scoped evidence cut, outcome/denominator, permitted `next_actions` and typed refusal when applicable.
+For `forecast register`, `--baseline` asserts the design's pinned scoring baseline (§11.4). A different
+baseline returns FQUARRY-REF-221 (exit 6). Use the commitment-bound intake witness for a prospective append.
 Sim can commit synthetic action under its mandate. Replay reconstructs pinned effects without adding business
 effects. Shadow can compare authorized records and private drafts. Reality exposes public analysis and scoped
@@ -632,5 +634,7 @@
 fenced execution boundary. At M0, WP-02/WP-03 define authority and witness types and exercise synthetic
 transitions. WP-03/BD-009 owns the M0 GATE-AUTH-04 exit. WP-09/BD-020 uses the witness contract for
-GATE-FCST-01. WP-28/BD-049 owns GATE-AUTH-01 across M0–M1, the M1 minimum obligation pack exit
+GATE-FCST-01. Import the independently captured Day-1 bytes and roster with the commitment and its independent
+intake witness. Recompute the commitment before judging chronology (§11.7). WP-28/BD-049 owns GATE-AUTH-01 across
+M0–M1, the M1 minimum obligation pack exit
 (GATE-AUTH-03) and the M1 pooled arbiter capability (GATE-AUTH-02). If pooled arbitration is withheld,
 a separately verified disjoint or parent lane can serve the signed wedge under KILL-AUTH-2.
````


### R3-cod_1-10 — Use the pinned draw-slot mapping for paired comparisons

P5 §32.5 pins stable entity/opportunity and time, but leaves draw-slot identity implicit. Two arms could share the first draw and then diverge on the second if an unrelated action consumes a stateful RNG draw. P2 §§13.4, 13.7 and P8 §45.3/BD-041 already define pinned process and draw-slot keys and the inserted-event and changed-opportunity controls (`P2.md:913–919,966–976`; `P8_lead.md:131,311`). Explicitly consume that mapping in the gym and refer readers to its owned acceptance test.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -209,6 +209,8 @@
 intake. Publish the menu. Hold out sites, as-of vintages, linked weather/market blocks and mechanisms.
 `CorrectlySpecified` denotes the generator control. Use probability weights only with independent support.
-Key matched exogenous draws to world, shock, stable entity/opportunity and time. Endogenous responses
-follow arm state. Changing an action's order or count preserves matched exogenous draws.
+Key matched exogenous draws with §13.4's pinned RNG revision and key/counter mapping, including the sealed
+realization, registered process, entity, stable scenario opportunity and draw slot. Keep policy randomness
+separate. Endogenous responses follow arm state. Under GATE-LEDGER-02, an unrelated inserted action preserves
+each matched innovation. A changed scenario opportunity must derive a different key (§13.7, BD-041).
 
 | World family | Departure | Separating observation |
````


### R3-cod_1-11 — Show the effective threshold for the Pearson illustration

B5 §6.6's exploratory calculation uses the greater of the registered .50 correlation hurdle and the one-sided lower-bound threshold. `tanh(Φ⁻¹(.95)/√9)=.4992334`. At true Pearson .70, the .5000 hurdle gives .8299539, which rounds to .830. Using .4992334 alone gives .8307285. The clarification makes the displayed number reproducible and leaves ADJ-X2-6's exploratory ceiling intact.

````diff
--- a/planning/plan_parts/P5.md
+++ b/planning/plan_parts/P5.md
@@ -497,6 +497,7 @@
 
 A matched-forecast exploratory cohort reports its declared statistic and author/task dependence. B5's
-.830 at 12 agents and true correlation .70 is a Pearson Fisher-z illustration, with lower-bound
-threshold `tanh(1.6449/√(12−3))≈.499`. Rank power and operating skill are outside that arithmetic
+.830 at 12 agents and true correlation .70 is a Pearson Fisher-z illustration. Its decision threshold is
+`max(.50, tanh(1.6449/√(12−3)))=.50` using the one-sided lower-bound cutoff of about .499. Rank power and
+operating skill are outside that arithmetic
 (ADJ-X2-6, X2). Validate a new matched-forecast study against its own powered independent design.
 
````

## Checked and fine

Recomputed the queue, grade, marks, EVSI, PX, detector and null, dispatch, forecast, authority, custody and
agent-gate arithmetic with `python3 -I -c`. The displayed results reproduce on their stated inputs. The
published rates and USGS masks tie to the dated E679 ledger and P02-C06 source count. Fixed fixture counts
and gate minima remain design targets. The refusal exits match §S10 and the generated register, and the
five-state verdict matches ADJ-R1-3. All 11 diffs apply individually and together in dry checks. The patched
scratch copy clears the three queued P5 argv seams. The remaining linked findings originate in P3B and P6A.
[Numerical reproducer](/Volumes/SANDISK_SSD/tmp/franken_aggregates_review/cod_1/R3_P5_numeric_checks.py)
