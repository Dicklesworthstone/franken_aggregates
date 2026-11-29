# Round 2 · cod_4 · Appendices A, B, C, G, H, I and J

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R2-cod_4-01 | A, B | seam | major | Carry the round-1 rulings into the indexes. |
| R2-cod_4-02 | C:C.4 | correctness | major | Carry audit status and design assumptions with the figures. |
| R2-cod_4-03 | C:C.2–C.6 | seam | major | Point MOR recommendations to the actual scope and gate owners. |
| R2-cod_4-04 | C:C.6 | implementability | major | Link the transfer fixture and anchor the rejected NPV arithmetic. |
| R2-cod_4-05 | G:G.1–G.2 | seam | major | Align high-use definitions with their qualification and authority contracts. |
| R2-cod_4-06 | H:H.1–H.3 | seam | major | Replace the unregistered reader and clarify the register generators. |
| R2-cod_4-07 | I:I.1–I.2 | correctness | major | Follow the wire contract and generated refusal ownership. |
| R2-cod_4-08 | J:J.1, J.3, J.5 | correctness | major | Tie scenario calibration to evidence grades and exact inputs. |
| R2-cod_4-09 | J:J.2 | correctness | major | Qualify issuer rounding intervals and keep disclosure perimeters exact. |
| R2-cod_4-10 | J:J.4 | correctness | major | Separate filed remedies from completed transactions. |

## Changes

### R2-cod_4-01 — Index the binding round-1 rulings

Appendix B still calls FHWA table parity truncation. ADJ-R1-1 corrects ADJ-X4-1 and R9. The exact formula
gives 42,750 lb at three axles and 9 ft, which maps to 42,500 lb, and 55,333⅓ lb at four axles and 20 ft,
which maps to 55,500 lb. Blanket truncation fails the second case. §20.8 and both GATE-HAUL-01 rows in §45.3
specify the corrected rule. Appendix A's ruling index stops at the program rulings. Add §12's three current
rulings so readers can resolve the conflict and find the stage and verdict contracts. For IW-12,
ADJ-P-6 sets the monitor mandate and ADJ-P-7 supplies tail and block conventions.

~~~diff
--- a/planning/plan_parts/PA_lead.md
+++ b/planning/plan_parts/PA_lead.md
@@ -23,5 +23,5 @@
 | H-B3-D | bb-2hk | registered public forecasts as the management scoreboard | DOWNGRADE | X3 AMEND | monitor lanes only; no operating-skill claim; X3's "sole powered DOT lane" rejected on R6 (ADJ-P-6, ADJ-P-7) |
 | H-B3-E | bb-uz2 | qualify DecisionCards only where plausible worlds agree | SURVIVE (amended) | X3 AMEND | ADOPTED with minimax regret / gated EVSI split (ADJ-X3-2) |
-| H-B4-A | bb-fg5 | qualified nearest delivered cost and fixed prices | DOWNGRADE | X4 UPHOLD | baseline after bridge-formula parity (ADJ-X4-1) |
+| H-B4-A | bb-fg5 | fixed-price qualified delivered cost | DOWNGRADE | X4 UPHOLD | baseline (ADJ-X4-1, ADJ-R1-1) |
 | H-B4-B | bb-93z | capacitated delivered-cost allocation as market clearing | DOWNGRADE | X4 AMEND | solver rules ADJ-X4-2 |
 | H-B4-C | bb-3mt | fit structural local demand and equilibrium from public data | KILL | X4 UPHOLD | KILL |
@@ -63,4 +63,12 @@
 | ADJ-P-12 | wedge fidelity: M1 T0 slates and campaign LP; T1 at M2 by promotion; T2 only where timing reverses a decision | §16 |
 
+Round-1 rulings (`analyses/ADJ_lead_X1-X8.md` §12):
+
+| Ruling | Summary | Where |
+|---|---|---|
+| ADJ-R1-1 | FHWA rounds to nearest 500 lb with ties down. The tandem exception stands. | §20.8 |
+| ADJ-R1-2 | Gate-stage rows govern exits. An admitted fallback narrows scope and preserves the verdict. | §45.3 |
+| ADJ-R1-3 | A producer's `PassSelfVerified` leaves the stage open. Only verifier `Pass` counts. | §§40.5, 45.3 |
+
 Session metrics. 37 hypotheses; 15 killed, 12 downgraded, 10 survived amended by the passes; cross-exam then
 resurrected two (H-B1-C's local-first subcase; H-B2-D as the M0–M1 co-primary posture), downgraded three survivors
--- a/planning/plan_parts/PB_lead.md
+++ b/planning/plan_parts/PB_lead.md
@@ -18,8 +18,8 @@
 | IW-08 | Aggregates accounting and tax pack plus digest-pinned `fa` subprocess bridge | ADOPTED | §25, §39 | ADJ-X7-1…9 (grant tuple, two accounting paths, severance trigger) |
 | IW-09 | Method-keyed aggdb, FrankenSim TSV pack compiler, ASTM precision grammar, licence allowlist | ADOPTED with format change | §18, §37 | ADJ-X1-1 (v3 material + v1 constitutive bundle); precision never lot uncertainty |
-| IW-10 | True-cycle delivered-cost routing, scale/loader queueing, state legal-payload engine | ADOPTED | §20 | ADJ-X4-1 (FHWA table truncation, 23 CFR 658.17(e)), ADJ-X3-6 (physical estimand) |
+| IW-10 | Cycle-cost routing, queues and legal payload | ADOPTED | §20 | ADJ-R1-1 (table), ADJ-X3-6 (minutes) |
 | IW-11 | Delegated-authority chain, ZST no-claim flags, read-only prepared-effect ledger | ADOPTED (mandates attenuate; flags ZST) | §33 | ADJ-P-4, ADJ-P-10, ADJ-X8-1 (domain effect keys) |
-| IW-12 | Registered public-lane forecast ledger with pooled power | ADOPTED as monitor lanes; no promised skill milestone | §11, §32, §38 | ADJ-P-6 (R6: ≥ 47 qualifying items/month at ρ = .05 before a DOT lane can be powered), ADJ-P-7 (rejects "pooled power within 12–18 months") |
+| IW-12 | Public forecast ledger | ADOPTED as monitors | §§11, 32, 38 | ADJ-P-6 (power), ADJ-P-7 (design) |
-| IW-13 | Milestone-locked scope allowlist and independent-rerun `GateVerdict` | ADOPTED | §36, §40 | ADJ-P-1 (7 + 5 crates) |
+| IW-13 | Scope allowlist and independent `GateVerdict` | ADOPTED | §§36, 40, 45.3 | ADJ-P-1, ADJ-R1-2/3 |
 | IW-14 | Single-closure asupersync 0.7.0, MCP island, suite-rider legal gate | ADOPTED with changes | §35, §36, §38 | ADJ-P-2 (stable main; fsci in oracle), ADJ-P-3 (fsqlite isolated in the `ingest` closure; `fquarry-mcp` is an M2 island, WP-22), ADJ-P-9 (rider fail-closed, GATE-LIC-01) |
 | IW-15 | Seven-layer reserve bridge, S-K 1300 aggregates guard, empirical permitting real options | ADOPTED (bridge, guard); permitting options as DecisionCard inputs with typed priors | §14, §26 | ADJ-X7-7 (layer-5 revisions to depletion and impairment) |
~~~

### R2-cod_4-02 — Label scoped derivations and partially supported inputs

C062 and C063 are PARTIALLY_SUPPORTED. The assumed $22/st and $10.50/st at 2 Mst/yr give $11.50/st
and $23.0M/yr by arithmetic. C059 verifies an issuer disclosure on a different support, and C046 verifies the
annuity arithmetic. C036 concerns working capital in §2.2. C049 and C053 are also PARTIALLY_SUPPORTED.
The design in §41.3 uses 238 effective loads and yields 12.80 and 48.36 fractional days, or 13 and 49 whole
shipping days. §2.3 still says 13–48 while pointing to 48.36. Keep the original MOR finding's status and use
the plan's registered design arithmetic in C.4. C087–C090 distinguish 152 raw annual combined-state outcomes
if the mask persists from the 2.2–21.6 covariance sensitivity. C119 and C120 likewise have explicit assumptions.

~~~diff
--- a/planning/plan_parts/PC_lead.md
+++ b/planning/plan_parts/PC_lead.md
@@ -52,5 +52,7 @@
 | R007 TOARC 2024 as citation-only | C143 (verified) | §38 source lanes | excluded from default training and redistribution until terms are documented |
 
-### C.4 Verified findings that set numbers or structure in the plan
+### C.4 Audited findings that set numbers or structure in the plan
+
+Claims below are VERIFIED unless marked partial. A verified derivation inherits its stated assumptions.
 
 | Finding | Claims | Where it binds |
@@ -60,10 +62,16 @@
 | Resolved asupersync versions differ across the suite pins (0.5.0, 0.6.2, 0.7.0) | C013 | `fquarry-runtime` as sole 0.7.0 owner; INT-AS-001 (§35) |
 | FA external-detail CLI allows entity and party, not site/product | C014 | `PostSlot` grant tuple and lineage manifest (§39, ADJ-X7-1) |
-| Unit economics: $11.50/st and $23.0M/yr cash GP on the scenario pair; PV $6.14 / $8.51 / $9.43 per annual st | C036, C046, C059, C062, C063 | §2.1 |
-| Information horizons: 13–48 dispatch days; 106–288 days metered energy; multi-year for slow levers | C049–C053 | §2.3 inversion table; KILL-PROG-INVERSION |
-| Fourteen 5 % looks give a 51.23 % family error; α_i = 0.05/[i(i+1)] bounds it at 5 % | C119, C120 | §41.3 request-indexed α spending (ADJ-X3-1) |
+| Synthetic cash GP is $11.50/st and $23.0M/yr at the assumed 2 Mst/yr. | C062–C063 (partial) | §2.1 |
+| $1/st at 10% yields $6.14/$8.51/$9.43 per annual st over 10/20/30 yr. | C046; C059 issuer basis | §2.1 |
+| One-time working capital release and financing equivalent at 9%. | C036 | §2.2 |
+| Conditional dispatch pilot: 12.80/48.36 shipping days, or 13/49 whole days. | C049 (partial) | §§2.3, 41.3 |
+| Conditional horizons for energy, pricing, long-horizon levers and outages. | C050–C052, C053 (partial) | §2.3 |
+| 14 independent exact-level 5% true-null looks give 51.23% family error. | C119 | §41.3 |
+| Per-request conditional error control and α spending cap one family's error at 5%. | C120 | §§32.9, 41.3 |
 | 0/20 IID trials leaves a 13.91 % one-sided upper bound | C127 | M0 PX is regression coverage only (GATE-GYM-03) |
 | MSHA's production field is coal; USGS estimates use MSHA hours, so level agreement can reflect overlap | C011, C069–C071 | §38 independence rules; §29 |
-| USGS MIS masks leave about 2.2–21.6 effective state observations per year; the release vintage alone can reverse a forecast rank; host wall-clock time does not prove submission chronology | C087–C090, C124, C125 | GATE-FCST-01/02/03: witnessed chronology, registered vintage, block-aware sizing (§11) |
+| The combined MIS mask gives up to 152 raw annual outcomes if it persists. | C087–C088 | §§11, 31.7 |
+| Assumed covariance gives 2.2–21.6 annual effective outcomes. | C089–C090 | GATE-FCST-02 (§11) |
+| Vintage can reverse forecast ranks. Host time lacks independent chronology. | C124–C125 | GATE-FCST-01 (§11) |
 | The licence rider covers hosting and evaluation-harness use by Restricted Parties | C016, C149, C150 | OPEN-LIC-1, GATE-LIC-01 |
 | Source terms depend on artefact and use; count floors do not stop reconstruction | C136, C142, C145 | §38 licence tiers and differencing controls (KILL-DATA-LIC) |
~~~

### R2-cod_4-03 — Distinguish the MOR recommendation from the adopted gate

The MOR report's R001 proposes one full authorized site close with a common handling of mass, service, cash
and receivables. The plan has a scoped metrology pilot in §24.8 and a separate two-period accounting capability
in §25.8 (GATE-ACCT-02). §45.3 and WP-26 support both scopes. Treating that combined close as the first Shadow
gate makes §24's narrower acceptance ambiguous. C014 verifies the entity/party allowlist and review policy;
C015 records direct site/product refusal and unresolved lineage recovery. In C.6, §2.2 actually uses C028,
C032, C034 and C038. C047 and C048's unsupported ranges stay in the ledger. C135's governing decision is the
exclusion of live quoting (§21), with a future owner change and legal review required to reconsider scope.

~~~diff
--- a/planning/plan_parts/PC_lead.md
+++ b/planning/plan_parts/PC_lead.md
@@ -28,13 +28,14 @@
 1. **One reconciled loop before breadth** (R001; C056, C057 PARTIALLY_SUPPORTED). The plan's M1 exit is one frozen,
    signed six-link trace on the synthetic `Analog-Limestone-01` (§6.2, ADJ-X2-1). FA-1 is an acceptance target, not a
-   date promise (§45.1). The analysis adds one point the plan adopts: where an authorized real site period becomes
-   available, the first real gate is reconciliation of dry mass, qualified service and cash plus receivables at one
-   common cutoff. A narrower ticket-and-clock replay is accepted only at its checked endpoints (§24, WP-26,
-   KILL-PROG-SHADOW).
+   date promise (§45.1). R001 proposes a full authorized site close with dry mass, qualified service, cash and
+   open receivables at one cutoff. WP-26 admits scoped physical replay on the §24.8 evidence and a separate
+   two-period cash tie-out under GATE-ACCT-02 (§25.8). A narrower ticket-and-clock replay supports its witnessed
+   endpoints. Tenant expansion remains gated by KILL-PROG-SHADOW.
 2. **The intended stack, behind qualified interfaces** (C007, C013–C015 VERIFIED). Mining's flow and stock roles,
    FrankenSim's steady circuit solve and matdb's quantity conventions are reuse candidates within their
    demonstrated scopes (§§35, 37). Shared runtime use is conditional on the locked package graph and a
    capability-bearing round trip (INT-AS-001). The FA subledger is a reviewed gross posting boundary whose external
-   detail allows entity and party but refused direct site/product fields (C014; §39, GATE-FA-01).
+   detail allows entity and party (C014). Direct site/product fields refused in the scoped audit (C015).
+   Production lineage and pinned runtime admission remain gated under §39 and GATE-FA-01.
 3. **Each result carries only the authority its evidence supports** (C003, C080, C085, C094–C096, C103, C117–C118).
    This is the plan's claim-ceiling doctrine (§8, §31) and the no-claim flags (§12).
@@ -44,11 +45,11 @@
 | MOR recommendation | Claims (status) | Plan home | How the plan adopts it |
 |---|---|---|---|
-| R001 qualify one reversible first loop | C056, C057 (partial) | §6.2, §24, §45 | M1 synthetic trace; real-site reconciliation as the first Shadow gate; narrower replay accepted at its endpoints only |
-| R002 qualify the score through the real admitted path | C054, C128 (partial) | §32, §40, GATE-GYM-01/03 | normal entry point, matched positive and adverse controls, frozen baseline; negative-control counts carry no statistical meaning without a sampling design (per-case PX, ADR-VERIFY-02) |
+| R001: one reversible loop | C056, C057 (partial) | §6.2, §§24–25, §45 | M1 Sim trace; separate Shadow receipts |
+| R002: normal admitted path | C054, C128 (partial) | §§32, 40 | Matched controls and frozen baseline |
 | R003 portfolio decisions after cash closure | C055 (partial), C058 (verified) | §§25–27, FA-4 at M4, KILL-FRANCHISE-1 | terminal, capital, M&A and multi-year pricing stay scenario-conditional until a common operating and capital ledger closes |
-| R004 public twin at defensible grains | C080, C083, C085, C086 (verified) | §§28–31, §38, App. J | grain-by-grain evidence, origin production kept distinct from delivered flow, EDGAR at issuer basis, DOT catalogues for dated eligibility (GATE-TWIN-03/05) |
+| R004: grain limits | C080, C083, C085, C086 (verified) | §§18, 28–31, 38; App. J | Dated use and native grain |
 | R005 commercial authority inside scope | C133 (partial) | §21, GATE-WALL-01, FQUARRY-REF-701…706 | fictional pricing in Sim; retrospective use of one company's own exports; real pricing prescriptions and nonpublic rival inputs refused; counsel review reopens scope (OPEN-PROG-1, KILL-PROG-WALL) |
 | R006 local verification while evaluator arrangements clear | C152 (partial) | §38, GATE-LIC-01, OPEN-LIC-1 | owner-run local scripted M0/M1 verification; covered external evaluation refused until disposition (FQUARRY-REF-269, KILL-PROG-LIC) |
-| R007 TOARC 2024 as citation-only | C143 (verified) | §38 source lanes | excluded from default training and redistribution until terms are documented |
+| R007: TOARC 2024 citation-only | C143 (verified) | §38, OPEN-DATA-2 | Hold training and exports pending terms |
 
 ### C.4 Verified findings that set numbers or structure in the plan
@@ -86,10 +87,9 @@
   when the extra costs start. The plan uses the corrected $104.07M known answer under GATE-CAP-01 (§26, App. J) and
   requires an explicit dated schedule.
-- **NON_MATERIAL — C135.** Robinson–Patman applicability is outside the current scope while real pricing stays out
-  of scope. §21 keeps it dormant behind counsel review.
-- **HYPOTHESIS, not admitted for test — C028, C032, C034, C038, C047, C048.** Lever ranges for pricing, stripping and
-  wear, the cross-lever rank, and the "major clock" shares are discretionary scenario inputs with no cheap
-  discriminating test. The plan uses them only as labelled sensitivities (§2.2 shows each status) and never ranks
-  levers from them.
+- **NON_MATERIAL — C135.** The current §21 scope excludes live quotes and sales. A future scope change and
+  counsel review would be prerequisites to reopening the claim.
+- **HYPOTHESIS, no bounded test admitted — C028, C032, C034, C038, C047, C048.** §2.2 carries conditional
+  pricing, stripping and wear sensitivities and avoids a universal cross-lever rank (C028, C032, C034, C038).
+  C047 and C048's major-clock shares remain ledger context.
 - **HYPOTHESIS admitted for a bounded test — C123 (H001).** A gym score could credit a pure price transfer from buyers
   to sellers as operating efficiency. In a C122 fixture, $4,000 moves from buyers to sellers at fixed resources,
~~~

### R2-cod_4-04 — Link the transfer control and preserve its evidence boundary

C122 verifies a conditional transfer identity: 1,000 fulfilled st, $12/st resource cost, and $18/st versus
$22/st prices give $6,000 versus $10,000 seller contribution. C123 is HYPOTHESIS, with one evaluated seat,
independently frozen rivals, paired shocks and balanced or stratified seats. §32.9 now registers PX-AGG-21
as the synthetic control. Reference that ID and retain C123's open portability claim and unrun outcome.
C042 stays rejected. At 10%, advancing the $25M outlay increases PV cost by $3.1904M.
The $10.2092M and $9.5711M figures include that acceleration plus the three $5M years. E020 and E184
anchor the base case used in §26.8. E478 describes stripping accounting and supplies no cash calendar.

~~~diff
--- a/planning/plan_parts/PC_lead.md
+++ b/planning/plan_parts/PC_lead.md
@@ -81,9 +81,8 @@
 ### C.6 Rejected, set aside and tail claims
 
-- **REJECTED — C042.** An illustrative "≈ $11.9M PV loss from advancing the quarry deepening by three years" has no
-  reproducible schedule. Recomputed with the stated $10M day-zero outlay, the base is $104.07M. Advancing $25M from
-  year 10 to year 7 adds $3.19M of PV cost, and three discounted years of $5M give $10.21M or $9.57M depending on
-  when the extra costs start. The plan uses the corrected $104.07M known answer under GATE-CAP-01 (§26, App. J) and
-  requires an explicit dated schedule.
+- **REJECTED — C042.** The ≈ $11.9M loss claim lacks a reproducible schedule. E020 and E184 support the
+  $104.07M base with the $10M day-zero outlay. At 10%, moving $25M from year 10 to year 7 raises PV cost by
+  $3.19M. With three extra $5M years, total PV loss is $10.21M starting in year 7 or $9.57M starting in year 8.
+  GATE-CAP-01 uses the corrected base case with dated flows (§26.8, App. J.5).
 - **NON_MATERIAL — C135.** Robinson–Patman applicability is outside the current scope while real pricing stays out
   of scope. §21 keeps it dormant behind counsel review.
@@ -92,17 +91,15 @@
   discriminating test. The plan uses them only as labelled sensitivities (§2.2 shows each status) and never ranks
   levers from them.
-- **HYPOTHESIS admitted for a bounded test — C123 (H001).** A gym score could credit a pure price transfer from buyers
-  to sellers as operating efficiency. In a C122 fixture, $4,000 moves from buyers to sellers at fixed resources,
-  fulfilled tons and service.
-  - *Test:* one synthetic fixture that pairs the transfer with a genuine resource-saving positive control on common
-    eligible opportunities, recording buyer and seller outcomes. A fixed-price, fixed-opportunity arm is the
-    reference.
-  - *Promote* only the scoped synthetic estimand, and only if the transfer earns zero efficiency credit while the
-    genuine improvement stays positive at unchanged service across the tested strata.
-  - *Retire* on a rank reversal, or if the panel cannot tell the controls apart.
-  - DESIGN. The test belongs in the gym's planted-exploit battery (§32.9) as a transfer-versus-efficiency control. It
-    is carried to plan-review round 2 for P5. Company cash and efficiency stay separately labelled measurands, so an
-    agent maximising company value is not credited with system efficiency it did not create. Until the test runs, it
-    makes no real-world or portability claim.
+- **HYPOTHESIS admitted for a bounded test — C123 (H001).** In C122, 1,000 fulfilled st at $12/st resource cost
+  and unchanged service gives $6,000 or $10,000 seller contribution at $18/st or $22/st. Buyer outlay rises
+  $4,000. The verified arithmetic supplies the transfer control.
+  - *Test:* pair it with a genuine resource-saving control on common feasible opportunities. Use one simulated
+    submitted seat, independently frozen rivals, paired demand/cost shocks and balanced or stratified seats.
+    Keep a fixed-price reference. Record service, resources, buyer outlay and seller cash separately.
+  - *Promote* the scoped efficiency measure only if a pure transfer earns zero efficiency credit and the
+    resource-saving arm stays positive at unchanged service across the tested strata.
+  - *Retire* on a rank reversal or a panel that cannot distinguish the controls.
+  - DESIGN. PX-AGG-21 (§32.9, GATE-GYM-03) registers the synthetic control. The result remains pending.
+    The broader C123 rival-panel hypothesis remains open, including any portability claim.
 
 ### C.7 Not yet audited
~~~

### R2-cod_4-05 — Make the glossary safe to use as a lookup

§§14 and 18 distinguish reserve from resource and dated source approval from qualification of a shipment lot.
§30's 75–100-car range belongs to the TXI replay in E1031, with no fleet-wide inference. §§32–33 give Reality
scoped public analysis and witnessed forecast intake, and admit private Shadow drafts. A PreparedEffect
can enter the authorized Sim path through action simulate. §33 now fences each phase/revision transition
under the business effect and keeps the occurrence for request recovery. An exit-4 refusal can retain
admitted results (§12). These are operational distinctions an agent needs when it starts in the glossary.

~~~diff
--- a/planning/plan_parts/PG_lead.md
+++ b/planning/plan_parts/PG_lead.md
@@ -31,5 +31,5 @@
 | Bulk specific gravity (SSD), absorption | density and water uptake properties used in mix design; G_sb,SSD uses M_SSD in its numerator (ADJ-X5-6) |
 | Flat and elongated (ASTM D4791) | particle-shape limits, reported on a mass or count basis |
-| Source approval | a DOT's admission of a source (often a ledge or a product) for its work; it expires and is re-tested |
+| Source approval | Dated DOT source/use status. A shipment also needs passing lot/project evidence (§18). |
 | Letting | a DOT's opening of contract bids; installed-bid item prices are not FOB aggregate prices (E872–E873) |
 | FOB / delivered | price at the plant gate / price including freight to the job |
@@ -39,8 +39,8 @@
 | Scale house, scale ticket, load-out | the weighing point, its per-load record, and the act of loading trucks |
 | Yard / terminal | a distribution point fed by rail, barge or ship from a distant quarry |
-| Unit train | a train carrying one commodity between one origin and one destination; aggregates yards take 75–100 cars (E1031) |
+| Unit train | One commodity between endpoints. The TXI replay uses 75–100-car trains (E1031). |
 | Stockpile survey | volumetric measurement (often drone or LiDAR) converted to tons through bulk density and moisture |
 | Reconciliation | a weighted least-squares estimate of stock that joins tickets, belt scales, moisture, bulk density and surveys with their shared-bias covariance, holds inventory ≥ 0 and never plugs a difference (§17, ADJ-X5-3) |
-| Reserves, resources | estimates of economically mineable rock under S-K 1300 when a registrant discloses them; this plan never makes a reserve-disclosure claim |
+| Resources, reserves | Distinct evidence layers. Reserves require modifying factors and economics (§14). |
 | QP | the qualified person under S-K 1300 |
 | Depletion | cost recovery of the mineral property as tons are produced or sold (cost or statutory percentage method) |
@@ -53,5 +53,5 @@
 | Term | Meaning |
 |---|---|
-| Sim, Replay, Shadow, Reality | worlds: synthetic; recorded history; read-only alongside a real operation; real effects (never written by this program) |
+| Sim, Replay, Shadow, Reality | Modeled effects, reconstruction, tenant drafts, public analysis and tape (§33). |
 | Sealer, sealed truth | the separate process and OS user that holds world seeds, hidden parameters and scorer secrets |
 | Misspecification family | the declared set of ways a sealed world may differ from the model under test |
@@ -62,5 +62,5 @@
 | Charter, Mandate, PlanOfRecord | the authority chain: who may decide what, delegated and attenuated, and the adopted plan |
 | Envelope, `next_actions` | the common response wrapper and the commands that lead from a result or refusal |
-| Refusal | a typed, coded non-result with an exit code and a remedy (App. I) |
+| Refusal | Typed outcome with an exit code, scoped explanation and any permitted recovery (App. I). |
 | No-claim flags | zero-sized, always-false markers that a release can never assert: five permanent (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification) and one provisional pending counsel review (competition-law clearance; ADJ-P-10, OPEN-SURF-1) |
 | Tally | the custody and reconciliation subsystem |
@@ -72,6 +72,8 @@
 | EvidenceCut | the valid-time, first-availability and recorded-journal cutoffs, with a completeness witness, that a result was computed under; it prevents retrospective leakage (§9) |
 | KernelCtl | the deterministic control handle (domain time, calendar, keyed randomness, budget, tie-break) passed to pure domain kernels in place of `Cx` (§13, §35) |
-| DomainEffectKey, OccurrenceId | the business identity of a stock, slot or obligation transition, on which admission keys, versus the identity of one request or attempt (§33, ADJ-X8-1) |
-| PreparedEffect | a read-only draft of a proposed operational effect with its delta, basis and validity; it has no execution path (§33) |
+| DomainEffectKey | Stable identity of one business consumption across authorized phases (§33). |
+| EffectTransitionKey | Domain effect, phase and authoritative event/revision identity (§33). |
+| OccurrenceId | Exact request identity for retry and status lookup (§33). |
+| PreparedEffect | Preview of a proposed delta. Only the authorized Sim route can commit it (§33). |
 | CustodyTransferEvent | the single B2 → B4 → B8 hand-off carrying wet tons, moisture and dry tons with lot and origin (§17, ADJ-X5-7) |
 | SurveyPostingGate | the rule that a stockpile-survey discrepancy inside measurement noise cannot alter the financial books (§17, ADJ-X7-9) |
~~~

### R2-cod_4-06 — Keep Appendix H a pointer to canonical registries

The assembler expands H.2–5 from PART-REGISTERS and agrees with GEN_registers.md on 12 formats, 12 asks,
103 invariants and 73 guards. H.1 currently sends a reader to an unregistered registry-show verb and assigns
snapshot digests to the source declaration, although §38.4 puts them in admitted snapshot receipts. It
also omits the linked refusal and action-class registries from §34.4. Preserve the working placeholders,
point readers to registered inspection routes and separate the documentation generator from runtime
registry tooling. H.3 should reflect ADJ-R1-2: an unanswered upstream ask can withhold scope when the
fallback lacks its own stage evidence.

~~~diff
--- a/planning/plan_parts/PH_lead.md
+++ b/planning/plan_parts/PH_lead.md
@@ -3,16 +3,22 @@
 ### H.1 Registries
 
-Registries are versioned TOML files under `registries/`. They are the single source from which code, documentation
-and checks are generated. A registry change is a reviewed commit, and `xtask` regenerates everything derived from it
-byte-stably. Agents read registries through `fquarry registry show <name>`. They never edit them.
+The planned versioned registries feed the admitted surfaces. Use `fquarry robot-docs schemas`,
+`fquarry robot-docs verb <command-path>...` and `fquarry robot-docs refusal <id>` for scoped contracts (§34.7).
+Registry changes use review and regeneration. The tables in H.2–H.5 and I.3 come from the part registers
+via `planning/tools/assemble_plan.py`. `GEN_registers.md` is their consolidated audit view.
 
 | Registry | Holds | Generates or feeds | Format | Defined in |
 |---|---|---|---|---|
-| `registries/verbs.toml` | every `fquarry <noun> <verb>`, flags, worlds, exit codes, refusal codes, `next_actions` templates | CLI verb table, robot-docs, MCP projection | FMT-VERBS-1 | §34 |
-| `registries/sources.toml` | every public data source: URL, publisher, grain, cadence, licence tier, digest of the last mirrored snapshot | mirror schedule, licence lint, App. E | FMT-DATASRC-1 | §38 |
-| `registries/dialects.toml` | per-source parse contracts: columns, units, basis, CRS, PII strip, structural subtotals | ingest adapters | FMT-DIALECT-1 | §38 |
+| `registries/verbs.toml` | Complete argv paths, flags, worlds and remedies | CLI, docs, MCP | FMT-VERBS-1 | §34 |
+| `registries/refusals.toml` | Typed refusals and retry rules | Wire and robot-docs | FMT-ENV-1 | §§12, 34 |
+| `registries/action_classes.toml` | Action class and capability bindings | Admission, verbs | — | §§33–34 |
+| `registries/sources.toml` | Source declarations and use terms | Mirror, rights checks | FMT-DATASRC-1 | §38 |
+| `registries/dialects.toml` | Columns, bases, CRS, privacy and subtotal rules | Ingest | FMT-DIALECT-1 | §38 |
 | `registries/scope.toml` | milestone-locked crate, module and verb allowlists | `xtask check-allowlist` (GATE-SCOPE-01) | — | §36 |
 | `registries/lifts.toml` | code lifted from sibling repositories, with source commit and licence | lift checks | — | §36 |
-| `registries/rider_dispositions.toml` | signed rider dispositions tied to the pinned LICENSE digest | GATE-LIC-01 | FMT-RIDER-1 | §38 |
+| `registries/rider_dispositions.toml` | Signed workflow dispositions | GATE-LIC-01 | FMT-RIDER-1 | §38 |
+
+Snapshot byte digests belong to the admitted snapshot referenced by its mirror receipt (§38.4). Measurand
+families and conversion evidence follow the typed contracts in §§8–9.
 
 ### H.2 Formats
@@ -22,6 +28,6 @@
 ### H.3 Upstream asks
 
-Each ask names the owning repository, the exact change requested and the fallback if the owner declines. A declined
-ask never blocks a milestone; the fallback is pre-named.
+Each ask names the repository, requested change and fallback. Admitting a fallback requires its own scoped
+receipt. An exit stage still needs passing evidence or an admitted fallback (§§45.1, 45.3, ADJ-R1-2).
 
 <!-- GEN:UA -->
~~~

### R2-cod_4-07 — Preserve the typed refusal and exact recovery path

FMT-ENV-1 in §12.4 puts exit and next_actions on Envelope and the code, kind, bounded why, visible
scope/evidence, reason, retry, hint and docs on RefusalView. Exit 4 can carry useful admitted claims.
FQUARRY-REF-501 uses exit 2. Exit 9 applies to uncertain effects and calls for the owning route's scoped
status query with the original identity. An epistemic Indeterminate has exit 0 or 4. The manually
maintained owning-sections column conflicts with GEN_registers.md, for example §11 owns 221–223, §13 owns
231–233 and §35/36 own 530–534. All 112 generated codes match the current part registers. Keep the
generated table and make I.1–I.2 pointers to the wire and allocation contracts.

~~~diff
--- a/planning/plan_parts/PI_lead.md
+++ b/planning/plan_parts/PI_lead.md
@@ -3,25 +3,16 @@
 ### I.1 Grammar
 
-A refusal is a first-class result, not an error. Every refusal envelope carries `code` (`FQUARRY-REF-nnn`), `exit`
-(spine §S10: 3 domain law, 4 degraded, 5 foundation I/O, 6 conflict or stale, 7 safety or authorization, 8
-verification failure, 9 outcome unknown; never 1), a one-line `why`, the evidence that triggered it, and
-`next_actions`: the commands that would legitimately produce what is missing. An agent that receives a refusal should
-never be able to get the same effect by rewording the request. A refusal fixture in `fquarry-verify::known_answers`
-checks every code (BD-007).
+FMT-ENV-1 (§12.4) carries the exit and scoped `next_actions` on the envelope. A `RefusalView` carries
+code, kind, bounded why, visible scope and evidence, structured reason, retry class, optional hint and docs.
+The current verb registry, scope and receiving guard govern each suggested command (§34). An exit-4 result
+can include admitted claims. Exit 9 denotes possible durable effect and offers an owning-route status query
+on the original occurrence, request or FA slot when permitted (§§12, 32, 33, 39). A complete or partial
+`Indeterminate` uses exit 0 or 4. See §12.4 for exits 0 and 2–9, including FA usage mapping in §39.6.
+BD-007 requires a fixture for each registered code and exit.
 
 ### I.2 Blocks
 
-| Block | Meaning | Owning sections |
-|---|---|---|
-| 100–199 | domain law and semantics | §8–§10, §14–§27 |
-| 200–249 | evidence, provenance, staleness, claim support | §8, §14, §35–§38 |
-| 250–299 | data lane: licence, confidentiality, quarantine, mirrors (270 = circular validation) | §10, §28–§31, §38 |
-| 300–399 | authority, mandate, worlds, admission, walls, separation of duties, release | §19–§27, §33 |
-| 400–489 | claim limits | §14–§31 |
-| 490–499 | Part II no-claim wording guards | §12 |
-| 500–599 | integration (FA bridge 501–529) | §25, §33, §39 |
-| 600–699 | gym | §32 |
-| 700–799 | market wall and commercial (701 keeps its number) | §21, §30, §32 |
-| 800–899 | deposit, plant, product and quality | §14–§22 |
+Spine §S10 allocates the blocks. The generated catalogue's **Defined in** column points to each actual owner.
+Shared uses and context-specific remedies stay in the owning section and the scoped registry projection.
 
 ### I.3 Catalogue
~~~

### R2-cod_4-08 — Make the sensitivity inputs reproducible

The resource-use categories in E733/E950 sum to 95%, leaving an approximately 5% residual. For MIS S&G,
E946 gives $13.1B/923 Mmt, or $12.87555/st before display rounding. Convert before rounding to $12.88/st.
C087 supplies the 43/42/38 mask counts for six quarterly columns. E974 describes the combined mask.
E1045/E1046 supply the diesel prices missing from the haul row. With E1050 and a 25-st payload,
twice the mile rate divided by 25 gives $0.18688/st-mi all-in or $0.14832 ex-fuel. Scaling the fuel
component by 5.695/3.660 gives $0.20832/st-mi as a scenario. E1052 is EXTERNAL-UNVERIFIED and E1057
UNTESTED. E907 records the PA input columns and B5 Test 1 supplies the derived quantiles, in publisher
source tons. Carry those evidence grades and restrictions into fixture admission.

~~~diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -4,6 +4,8 @@
 measurand, basis, perimeter and period. They calibrate **only at their reported grain** (L7, ADJ-X6-4): a company's
 average price or cost per ton is never a site's, and a reported figure is never silently converted to another basis.
-`DIGEST-EXT` rows are digests of external sources recorded in MOR_CASE; rows the Verification Ledger re-checked are
-marked ✓. Every anchor used in a gate or fixture is pinned by source digest in `registries/sources.toml`.
+Use the evidence grade in MOR_CASE. A ✓ marks a rechecked item. Corrected and partial findings carry the
+Verification Ledger's scope. Before a gate uses an anchor, its fixture manifest must bind the admitted source
+or audited derivation, metric basis and input digests. OPEN, UNTESTED and EXTERNAL-UNVERIFIED rows serve as
+labelled diagnostics or scenario inputs within their admitted scope.
 
 ### J.1 National totals (USGS)
@@ -11,5 +13,6 @@
 | Anchor | Value | Basis and caveat | E |
 |---|---|---|---|
-| Crushed stone production 2025 | ≈ 1.5 Bmt, ≈ $27B | MCS 2026 estimate (2025e); uses 72 % construction aggregate, 17 % cement, 6 % lime, 5 % agricultural and other | E733 ✓, E948 ✓, E950 ✓ |
+| Crushed stone 2025 | ≈1.5 Bmt, ≈$27B | MCS 2026 estimate | E733 ✓, E948 ✓ |
+| Stone uses 2025 | 72% construction, 17% cement, 6% lime | ≈5% residual by subtraction | E733 ✓, E950 ✓ |
 | Crushed stone 2025 (MIS) | 1,480 Mmt, $26.9B | quarterly-series annual; MIS dollar values projected from 2024 MYB | E945 ✓, E959 |
 | Construction S&G 2025 | 870 Mmt, $12.6B (MCS) vs 923 Mmt, $13.1B (MIS) | two estimates, different methods (gap 53 Mmt, 6.1 %); never mixed | E017 ✓, E946 ✓, E949 ✓ |
@@ -16,7 +19,11 @@
 | Construction aggregates 2025 | 2,400 Mmt, $40.0B | MIS Table 5, independently rounded (1,480 + 923 = 2,403) | E947 ✓ |
-| Unit values 2025 | MCS (2025e): stone $18.50/mt, S&G $14.50/mt; MIS-implied DERIVATION: stone $18.18/mt ($16.49/st), S&G $14.19/mt ($12.87/st) | FOB plant, all products, metric tonnes (1 mt = 1.10231 st); MCS and MIS never mixed | E953 ✓, E954 ✓, E945 ✓, E946 ✓ |
+| 2025 MCS unit values | Stone $18.50/mt; S&G $14.50/mt | Estimated, FOB plant | E953 ✓, E954 ✓ |
+| 2025 MIS unit values | Stone $18.18/mt ($16.49/st); S&G $14.19/mt ($12.88/st) | Implied, FOB | E945 ✓, E946 ✓ |
 | Operations | ≈ 3,500 quarries, ≈ 6,500 pits; > 180 and > 200 yards | MCS counts; 2023 page: 3,531 quarries, 389 yards; 6,324 pits, 319 yards | E951 ✓, E952 ✓, E736 ✓ |
 | Concentration | 397 operations ≥ 1 Mmt ≈ 50.5 % of crushed stone; 15 ≥ 5 Mmt ≈ 7.3 % | MYB 2023 | E962, E963 |
-| Q2 2026 | crushed stone 413 Mmt (+6.8 %); S&G 261 Mmt (+4.0 %); total 674 Mmt (+5.7 %) | MIS quarterly, voluntary limited sample; 43 stone, 42 S&G and 38 combined uncensored state cells (parsed from the workbook) | E740 ✓, E957, E958, E974; B5 Test 2 |
+| Q2 2026 | 413/261/674 Mmt (+6.8%/+4.0%/+5.7%) | Stone/S&G/total, MIS | E740 ✓, E957–E958 |
+
+In the six quarterly quantity columns, 43 stone, 42 S&G and 38 combined state cells are numeric. The MIS
+uses a limited voluntary panel and preserves survey absences (C087, E740, E974).
 
 ### J.2 Company disclosures (exact metric named)
@@ -52,9 +59,14 @@
 |---|---|---|---|
 | On-highway diesel | 2025 average $3.660/gal; Sept 2026 average $6.291/gal; 2026-11-23 U.S. $5.695, Gulf Coast $5.294, California $7.436 | EIA retail, on-highway (off-road differs by tax) | E1045, E1046 |
-| Truck haul | ≈ $0.19/st-mi one-way at 25 st payload with empty return (ex-fuel $0.15; ≈ $0.21 with fuel repriced to late-2026 diesel) | DERIVATION from ATRI 2025-data line-haul cost ($2.336/mi all-in, $1.854/mi ex-fuel); dump-truck work is time-dominated, so §20 prices hours | E1050, E1051 |
+| Truck haul scenario | $0.187/st-mi all-in; $0.148 ex-fuel; $0.208 repriced | 25 st, empty return | E1050–E1051 |
 | Truck haul (secondary) | $0.15–$0.25 per ton-mile one-way | DR2, unverified | E1052 |
-| Truck-hour cost for queue valuation | $50 / $71.57 (ATRI 2024, excluding fuel; $90.89 with fuel) / $120 per hour sensitivity | registered sensitivity, never one rate; fuel priced separately | E679 ✓; ADJ-X3-6, ADJ-X4-4 |
+| Queue sensitivity | $50/$71.57/$120 per truck-hour | Declare each fuel and payer basis | E679 ✓, ADJ-X3-6 |
 | Vulcan-implied diesel intensity | ≈ 0.2 gal/st (DERIVATION: the ≈ 4-point diesel share of the +7 % cash-cost rise on ≈ $10.18/st, over a ≈ $1.9/gal diesel rise [U]) | UNTESTED; test against EIA 2025 monthly and 10-K gallons | E1006, E1057 |
 | Asphalt paving mixture PPI | Oct 2026 +7.8 % year on year | BLS PCU324121324121 | E1044 |
+
+For line haul, apply `2 × rate/25` to $2.336/mi all-in and $1.854/mi ex-fuel (E1050). The repriced case
+scales the $0.482/mi fuel component by the U.S. $5.695/$3.660 per-gallon ratio from E1045–E1046. For queueing,
+ATRI's $71.57/hour excludes fuel and $90.89/hour includes it. §20 prices time and actual payer capture
+(E679, ADJ-X3-6, ADJ-X4-4).
 
 ### J.4 Market-definition anchors (merger enforcement)
@@ -83,5 +95,9 @@
 | Hours concentration | top 10 % of IDs hold 53.4 % (Stone) and 51.7–51.8 % (S&G) of hours; median 13,929 h (Stone), 4,081 h (S&G) | 2025 operator hours, contractors excluded; Stone includes cement, lime and dimension stone; S&G includes frac sand | E727, E728, E983, E984, E990 |
 | Stone-hours shares | Vulcan 8.0 %, MLM 7.4 %, CRH 6.9 %, Heidelberg 5.0 % | 2025, over all Stone-canvass operator hours (146.6 M h, incl. cement 27.7, lime 7.7, dimension 11.8 M h) | E727, E989 |
-| PA productivity | p10/p50/p90 source tons per reported work-hour: limestone/dolomite 6.0 / 15.3 / 41.0 (6.8×, n = 123); S&G 3.8 / 11.6 / 28.6 (7.5×, n = 113) | labour productivity on annual output, not a plant rate; publisher source tons [U] until OPEN-TWIN-3 | B5; ADJ-X2-2; OPEN-TWIN-3 |
-| PA explosives | hard rock/limestone p25/p50/p75 = 0.517 / 0.650 / 0.924 lb per source ton (n = 139) | per annual reported production; weak prior; publisher source tons [U] until OPEN-TWIN-3 | B5; ADJ-X5-6; OPEN-TWIN-3 |
-| DR1 example quarry NPV | $104.07M with day-zero development ($109.85M with land recovery; $114.07M is a diagnostic omitting the outlay) | DR1:343 recomputed | E020 ✓ |
+| PA 2025 limestone/dolomite | 6.0/15.3/41.0 source tons/work-hour | p10/p50/p90; n=123, 6.8× | B5 Test 1 |
+| PA 2025 S&G | 3.8/11.6/28.6 source tons/work-hour | p10/p50/p90; n=113, 7.5× | B5 Test 1 |
+| PA 2025 hard rock/limestone | 0.517/0.650/0.924 lb/source ton | p25/p50/p75; n=139 | B5 Test 1 |
+| DR1 quarry NPV | $104.07M base; $109.85M with land; $114.07M omitting initial spend | DERIVATION | E020 ✓, E184 |
+
+B5 Test 1 derives the PA ratios from E907. Labour productivity is an annual ratio. The annual explosives ratio
+is a weak prior. Publisher source tons remain unresolved under OPEN-TWIN-3 (ADJ-X2-2, ADJ-X5-6).
~~~

### R2-cod_4-09 — Distinguish rounded consistency from issuer measurement

E470–E471 and B8's KAT-AGG-14 use fixed printed numerators. The (226.764, 226.781] Mst display is a
rounded consistency witness under joint ASP, gross-profit and cash-GP constraints. It cannot recover
exact shipments from the cash-GP ratio alone. E022 verifies the Q3 GAAP/cash GP and FY2023 cash GP.
FY2025 GAAP $8.66/st is in audited C059. E469 and E467 reproduce $5.3580/st and $4.4458/st on 226.8 Mst,
at different perimeters. E1024 supports Arcosa's totals; the production split comes from R8 §2.1.2.
E715 verifies Knife River's internal use and E1025 records sales. The sold-volume inclusion is [U]
on those rows.

~~~diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -26,7 +26,9 @@
 | Vulcan Materials | 2025 production 227.7 Mst; shipments 226.8 Mst | short tons, aggregates segment | E994, E1002 |
 | | freight-adjusted ASP 2025 $21.98/st (2024 $21.08; 2023 $19.02); Q3-2026 $22.84/st | freight-adjusted (excludes freight and delivery revenue) | E1000, E1004 |
-| | cash gross profit 2025 $11.33/st ($2,568.3M; rounded inputs give $11.32/st, so unrounded tons lie in (226.764, 226.781] Mst, KAT-AGG-14); GAAP gross profit 2025 $8.66/st; Q3-2026 cash GP $11.95/st, GAAP GP $9.46/st | cash GP vs GAAP GP are distinct series (DR2 also used $9.46 for a 2023 cash GP); the $8.66 GAAP figure is read from the 10-K and is not yet a case row | E470, E471, E1001, E1005, E022 ✓ |
+| Vulcan | FY2025 cash GP $11.33/st ($2,568.3M) | Aggregates | E470, E1001 |
+| Vulcan | FY2025 GAAP GP $8.66/st | Audited issuer claim | C059 |
+| Vulcan | Q3 2026 cash GP $11.95/st and GAAP GP $9.46/st | Distinct series | E1005, E022 ✓ |
 | | Q3-2026 freight-adjusted cash cost $10.89/st (+7 %, +3 % ex-diesel) | per shipped ton | E1006 |
-| | 2025 freight and delivery revenue: Aggregates segment $1,215.2M (= $5.36/st); consolidated $1,008.3M (= $4.45/st) | DERIVATION on 226.8 Mst; the segment figure includes intersegment and remote-site freight eliminated in consolidation | E467, E469, E1002 |
+| Vulcan | 2025 freight: segment $1,215.2M, consolidated $1,008.3M | Distinct perimeters | E467, E469 |
 | | ~80 % truck direct, ~15 % via rail/water yards, < 5 % direct rail/water | shipment mode share | E996 |
 | | railcar ≈ 4–5 truckloads; barge ≈ 65; vessel ≈ 2,500 | conveyance equivalence | E997 |
@@ -39,11 +41,20 @@
 | | Bahamas contract of affreightment expires 2026; Nova Scotia 2027 (take-or-pay) | logistics contracts | E1013 |
 | CRH | U.S. 736 quarries and pits; annualized extraction 204.5 Mst (2025); U.S. reserves 18,344 Mst (81 % hard rock) | annualized extraction (Item 2), not shipments | E1022, E1023 |
-| | Americas annualised aggregates volume 231.1 Mst incl. internal use | includes internal use | E1021 |
-| | Arcosa acquisition completed 2026-10-23, $150/share, EV ≈ $8.5B; Arcosa survives as a subsidiary of CRH Americas (merger subsidiary merged into Arcosa) | entity event | E021, E197 ✓, E775 (corrected), E1020 ✓ |
-| Arcosa (pre-close) | 2025 production 33.3 Mst (29.9 natural aggregates + 3.4 specialty materials, U.S. and Canada); ≈ 42 Mst shipped incl. specialty and asphalt (> 80 % natural and recycled aggregates) | production vs shipments; different product scopes | E1024 |
-| Knife River | 208 active aggregates sites; 32.5 Mst sold (2025); ≈ 35 % internal use | sold incl. internal | E715 ✓, E1025 |
+| CRH | 2025 Americas annualised aggregate volume 231.1 Mst | Includes internal use | E1021 |
+| CRH | Arcosa close 2026-10-23: $150 per eligible share; ≈$8.5B EV | Entity event | E775, E197 ✓, E1020 ✓ |
+| Arcosa | 2025 production 33.3 Mst; ≈42 Mst shipments incl. specialty and asphalt | Different scopes | E1024 |
+| Knife River | 208 active sites; 32.5 Mst sold in 2025 | ≈35% internal use reported separately | E715 ✓, E1025 |
 | | 2025 ASP incl. freight: crushed stone $21.55/st, S&G $14.39/st | includes freight | E1026 |
 | Granite Construction | 2025 aggregates production 22.8 Mst; reserve price assumption $5–$40/st | production | E1028 |
 | Amrize | 467 aggregates operations; reserves from 376 pits and quarries; "tons" basis unresolved | OPEN: metric vs short | E1027, E1059 |
+
+The Vulcan freight figures divided by 226.8 Mst give $5.36/st at segment scope and $4.45/st consolidated
+(E467–E469). FY2025 cash GP on rounded inputs is $11.32/st. With the printed numerators fixed,
+KAT-AGG-14's joint constraints give a consistency interval of about (226.764, 226.781] Mst (E471, B8).
+Deployment carries each numerator's rounding interval. E022 also verifies FY2023 cash GP of $9.46/st.
+
+Arcosa survived as a wholly owned subsidiary of CRH Americas (E021, E775 corrected). R8 §2.1.2 traces
+29.9 Mst natural aggregates and 3.4 Mst specialty to the 2025 U.S./Canada production table in S9 Item 2.
+The shipments mix reported there is >80% natural and recycled aggregates (E1024, R8 §2.1.2).
 
 ### J.3 Cost anchors
~~~

### R2-cod_4-10 — Preserve the dated remedy status in the market fixture

R8 S22 identifies the five New Jersey plants in a proposed consent judgment filed October 20.
E1039's short digest says “divested”, while the filing supplies the proposed remedy and no asset
transfer date. §26 needs disposition evidence before a modeled ownership or capacity change is
anchored to a real transaction. Pounding Mill's >80% is the historical WVDOT-qualified aggregate
share in the four named counties (E1034, R8 S21). The fixture needs that product basis.

~~~diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -65,13 +65,14 @@
 | DOJ Vulcan / Florida Rock | Atlanta (submarkets), Chattanooga, South Hampton Roads | E1032 |
 | DOJ MLM / Bluegrass (2018) | Forsyth / North Fulton GA and Washington County MD; Beaver Creek quarry divested | E1033 |
-| DOJ CRH / Pounding Mill | four West Virginia counties; > 80 % share; Pounding Mill quarry → Salem Stone | E1034 |
+| DOJ CRH / Pounding Mill | >80% WVDOT-qualified share, four WV counties. Quarry remedy: Salem Stone. | E1034 |
 | DOJ Vulcan / Aggregates USA | Knoxville, Tri-Cities, Abingdon → Blue Water Industries | E1035 |
 | DOJ 2026 Taiheiyo (CalPortland) / Vulcan | San Diego ready-mix: delivery window ≈ 90 minutes, often ≈ 30 minutes of driving; three plants → Holliday Rock | E1037, E1038 |
 | DOJ 2026 CRH (APAC-TN) / Standard | Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | E1036 |
 | FTC CRH / Ash Grove | Omaha S&G → Martin Marietta; Johnson County KS quarries → Summit (now QUIKRETE) | E1040, E774 |
-| NJ AG v. CRH and Arcosa (D.N.J. 2:26-cv-13625, filed 2026-10-20) | five HMA plants divested | E1039 |
+| NJ AG v. CRH/Arcosa | Five HMA plants in proposed remedy, filed 2026-10-20 | E1039, R8 S22 |
 
-These are scenario fixtures and boundary tests for qualified reach (§30), never statements about current market
-power (P04-C02).
+These are dated scenario fixtures for qualified reach (§30, P04-C02). The New Jersey filing is
+D.N.J. 2:26-cv-13625. Before using any remedy as an asset transfer in §26, verify entry, closing and the
+assets, liabilities and rights that moved. Use a filed proposal as a conditional scenario.
 
 ### J.5 Structural anchors from state files and MSHA
~~~

## Checked and fine

Appendix A's 37 hypothesis rows reproduce the 15/12/10 original verdict totals. Appendix B has 15 expanded ideas and
the folded or deferred set; its §45.3 milestones for the cited blast, maintenance and geo stages match. Appendix G's
runtime-only `Cx` and qualified `fa --json` boundary agree with §§35 and 39. I checked C's 76 canonical claims,
its direct E024 anchor, the 158 distinct E references linked by those claims and all its named plan homes. Eight
claims appear in the ledger without being enumerated in the selective report. Final validation passed with 0
errors and 0 warnings, and the three final snapshots match the published files. I checked J's 52 calibration
entries and 89 distinct E anchors, including applicable Verification Ledger corrections. H's four generated
families and I's refusal table match GEN_registers.md. Strict assembly passed with 48 sections and 10 appendices.
