# R3 — agy_1 review of P3B

Reviewed file: `planning/plan_parts/P3B.md` (§§19–22: maintenance/wear/energy/fleet, load-out/scale/dispatch/haul,
markets/demand/pricing/commercial + competition wall, logistics reach FA-2). Rounds 1–2
(`planning/review/R1_agy_2_on_P2-P3B.md`, `I1_cod_1_P3B.md`, `R2_cod_1_on_P3B.md`, `I2_agy_2_P3B.md`) and all
rulings in `planning/brenner/analyses/ADJ_lead_X1-X8.md` (including `ADJ-R1-1..3`) were respected and not
re-proposed. Every numeric figure and operating characteristic was recomputed with `python3 -I`, all ten P3B
gates (16 stage rows) were checked against `planning/plan_parts/P8_lead.md` §§45.1/45.3 and §§46–47, all 16 ADRs
were audited for explicit rationales, and `python3 -I planning/tools/audit_surface.py` was verified cleanly on a
patched scratch copy (0 P3B findings, 0 lines > 118 columns).

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-agy_1-01 | P3B:§19.6, §20.6, §21.6, §22.6 | ergonomics | major | Fix all five `audit_surface.py` findings in P3B (missing `--as-of`/`--window`/`--baseline`/`--candidate` remedy flags and `FQUARRY-REF-310` exit-9 drift). |
| R3-agy_1-02 | P3B:§19.8, §20.8, §21.8, §22.8 | seam | major | Align all ten P3B gates and kills with `P8` §§45.1/45.3 `date moves` vs `narrow:` exit fallbacks, `WP-10/BD-022` on `GATE-WALL-01`, `ADJ-R1-2/3` and M2 `PX-AGG-21`. |
| R3-agy_1-03 | P3B:§20.3–20.5, §20.8 | seam | structural | Propagate §33/§17 `EffectTransitionKey` across dispatch fulfillment (`TripTrace`, `INV-DISP-2`, M1 `GATE-DISP-01`) so multi-trip partial releases commit without colliding on `DomainEffectKey`. |
| R3-agy_1-04 | P3B:§19.7, §20.4, §20.7–20.8, §21.4, §21.7, §22.4, §22.7 | seam | major | Bind scoped `FMT-GEO-1` lane-certificate operand checks (`P3B:387, 1073`, `GATE-HAUL-01`), §17.4 `CustodyBinProjection`, §§9.4/12.4 exact decimal-string codec, and `PX-AGG-21` separation. |
| R3-agy_1-05 | P3B:§19.3, §20.3, §21.3, §22.3 | implementability | minor | Add concise one-sentence `*Why:*` rationales to the 13 P3B ADRs lacking a complete explicit rationale (`ADR-MAINT-01..03`, `ADR-HAUL-01..02`, `ADR-MKT-01..02, 04`, `ADR-WALL-01`, `ADR-LOGI-01..04`). |

## Changes

### R3-agy_1-01 — Fix all five `audit_surface.py` findings in P3B

Running `python3 -I planning/tools/audit_surface.py` reports five live major findings located in `P3B.md` (also
tracked as open rows `SA-12`, `SA-13`, `SA-14`, `SA-15`, `SA-22` in `planning/review/SEAMS_OPEN.md`):
1. `P3B.md:194–195` (`FQUARRY-REF-430`, `FQUARRY-REF-431`): remedy `` `fquarry maintenance inspect --asset ID` ``
   omits `--as-of TIME` required by home verb `§19.7` (`P3B.md:205`).
2. `P3B.md:514` (`FQUARRY-REF-310`, exit 9): trigger `"Unsettled effect outcome (§33)"` drifts from `P5.md`
   `CommitStatusUnavailable` (exit 9 is commit-status uncertainty after a possible Sim commit; an independently
   known unsettled transaction remains in its normal settlement state, never exit 9).
3. `P3B.md:883` (`FQUARRY-REF-703`): remedy `` `fquarry market cost-floor --offer ID` `` omits `--window WINDOW`
   required by home verb `§21.7` (`P3B.md:898`).
4. `P3B.md:885` (`FQUARRY-REF-705`): remedy `` `fquarry market compare-actions --explain` `` omits
   `--baseline ID --candidate ID --as-of TIME` required by home verb `§21.7` (`P3B.md:897`). Moving §21.6's
   recovery templates into a `Scoped recovery commands` list beneath the 3-column refusal table (matching `P3A`
   §§14.6–18.6 and `P6B` §38.6) keeps every line within 118 columns while passing `audit_surface.py`.
5. `P3B.md:1219` (`FQUARRY-REF-434`): remedy `` `fquarry logistics lane --id ID` `` omits `--as-of TIME` required
   by home verb `§22.7` (`P3B.md:1227`).

Applying this diff eliminates all five `P3B.md` findings from `audit_surface.py` (verified on a scratch copy).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -191,8 +191,8 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-430 | 4 | Unmatched condition, meter or denominator | `fquarry maintenance inspect --asset ID` |
-| FQUARRY-REF-431 | 3 | Wear limit, bad window or missing parts | `fquarry maintenance inspect --asset ID` |
+| FQUARRY-REF-430 | 4 | Unmatched condition or meter basis | `fquarry maintenance inspect --asset ID --as-of TIME` |
+| FQUARRY-REF-431 | 3 | Wear limit, bad window or no parts | `fquarry maintenance inspect --asset ID --as-of TIME` |
 | FQUARRY-REF-304 | 6 | Shared crew, bay or equipment slot exhausted (§33) | `fquarry plan check --ref ID` |
 | FQUARRY-REF-305 | 7 | Safety lockout, MSHA or permit hold (§23/§33) | `fquarry obligation explain --case ID` |
 
@@ -511,8 +511,10 @@
 | FQUARRY-REF-433 | 4 | Missing haul term or payer for cash analysis | `fquarry dispatch cycle --trip ID` |
 | FQUARRY-REF-453 | 4 | A segment, use or service is unresolved (§30) | `fquarry route explain --lane ID` |
 | FQUARRY-REF-304 | 6 | Joint stock or slot exhausted (§33) | `fquarry plan check --ref ID` |
-| FQUARRY-REF-310 | 9 | Unsettled effect outcome (§33) | `fquarry action status --occurrence ID` |
-
+| FQUARRY-REF-310 | 9 | Sim commit status unavailable (§33) | `fquarry action status --occurrence ID` |
+
+`FQUARRY-REF-310` (exit 9) covers unknown commit disposition after a possible Sim commit; an independently
+known unsettled transaction stays in its normal settlement state (§§12, 33).
 Use `FQUARRY-REF-306` for conflicting domain-key replay, and `FQUARRY-REF-305` when obligation evidence is
 required. A refused movement can return the applicable rule and alternate candidate routes within scope.
 
@@ -876,15 +878,32 @@
 
 ### 21.6 Refusals
 
-| Code | Exit | Trigger | Next command |
-|---|---:|---|---|
-| FQUARRY-REF-701 | 7 | Private competitor signal | `fquarry market fence-audit --lineage ID --show-provenance` |
-| FQUARRY-REF-702 | 7 | Joint pricing, tracking, training or signaling | `fquarry market scope --json` |
-| FQUARRY-REF-703 | 3 | Sim quote below admitted own-side floor | `fquarry market cost-floor --offer ID` |
-| FQUARRY-REF-704 | 7 | Real quote, bid or customer-specific price prescription | `fquarry market scope --json` |
-| FQUARRY-REF-705 | 4 | Unsupported response or share claim | `fquarry market compare-actions --explain` |
-| FQUARRY-REF-706 | 7 | Suppression or lineage failure | `fquarry robot-docs refusal FQUARRY-REF-706` |
-| FQUARRY-REF-304 | 6 | Shared buyer cap exhausted (§33) | `fquarry plan check --ref ID` |
+| Code | Exit | Trigger |
+|---|---:|---|
+| FQUARRY-REF-701 | 7 | Private competitor signal |
+| FQUARRY-REF-702 | 7 | Joint pricing, tracking, training or signaling |
+| FQUARRY-REF-703 | 3 | Sim quote below admitted own-side floor |
+| FQUARRY-REF-704 | 7 | Real quote, bid or customer-specific price prescription |
+| FQUARRY-REF-705 | 4 | Unsupported response or share claim |
+| FQUARRY-REF-706 | 7 | Suppression or lineage failure |
+| FQUARRY-REF-304 | 6 | Shared buyer cap exhausted (§33) |
+
+Scoped recovery commands
+
+- FQUARRY-REF-701
+  `fquarry market fence-audit --lineage ID --show-provenance`
+- FQUARRY-REF-702
+  `fquarry market scope --json`
+- FQUARRY-REF-703
+  `fquarry market cost-floor --offer ID --window WINDOW`
+- FQUARRY-REF-704
+  `fquarry market scope --json`
+- FQUARRY-REF-705
+  `fquarry market compare-actions --baseline ID --candidate ID --as-of TIME --explain`
+- FQUARRY-REF-706
+  `fquarry robot-docs refusal FQUARRY-REF-706`
+- FQUARRY-REF-304
+  `fquarry plan check --ref ID`
 
 For legitimate response comparisons, an `Indeterminate` result with bounds is success at the evidence
 grade under §12. Refuse a stronger claim or prohibited data path. Outputs on both paths preserve privacy.
@@ -1216,7 +1235,7 @@
 
 | Code | Exit | Trigger | Next command |
 |---|---:|---|---|
-| FQUARRY-REF-434 | 4 | Unproved right, handling or headroom | `fquarry logistics lane --id ID` |
+| FQUARRY-REF-434 | 4 | Unproved right, handling or headroom | `fquarry logistics lane --id ID --as-of TIME` |
 | FQUARRY-REF-435 | 8 | Independent allocation certificate fails | `fquarry allocate explain --receipt ID` |
 | FQUARRY-REF-455 | 4 | Missing supported supply or demand bounds (§30) | `fquarry allocate explain --receipt ID` |
 | FQUARRY-REF-304 | 6 | Batch or terminal slot is spent (§33) | `fquarry plan check --ref ID` |
```

### R3-agy_1-02 — Align all ten P3B gates and kills with `P8` §§45.1/45.3 exit fallbacks and M2 `PX-AGG-21`

`P8_lead.md` §§45.1 and 45.3 now tag every `exit` fallback explicitly as `date moves` (no milestone-closing
fallback; any named kill is containment while the milestone stays open) or `narrow:` (a pre-named smaller scope
closing only with its own independent receipt while the failed verdict stays on record, `ADJ-R1-2/3`). Cross-checking
all 16 `P3B` stage rows in `P8_lead.md` §45.3 found two direct conflicts and five omissions:
1. **`KILL-MAINT-PROMOTE` conflict (`§19.8` L258–262 vs `P8` §45.3 L116):** `P8` tags M1 `GATE-MAINT-01` as
   `date moves on restart/retry breach; narrow: KILL-MAINT-PROMOTE (T0 availability)`. `P3B.md:258–259` currently
   allows narrowed schedules after a failed M1 release or exact-replay control, violating `P8` §45.1.
2. **`KILL-DISP-SERVICE` conflict (`§20.8` L595–597 vs `P8` §45.3 L118):** `P8` tags M1 `GATE-DISP-01` as
   `date moves on custody/effect breach; narrow: KILL-DISP-SERVICE (FIFO fallback)`. `P3B.md:595–597` currently
   folds `"or shared admission fails under retry"` into the FIFO fallback, violating `P8` §45.1.
3. **`GATE-WALL-01` (`§21.8` L918, L966 vs `P8` §45.3 L93):** omits `exit`, `WP-10 / BD-022`, `date moves
   (KILL-WALL-LEAK)` (explicit safety gate in `P8` §45.1 L19), and `GateVerdict::Pass`.
4. **Remaining M0/M1 exit tags (`§20.8` `GATE-HAUL-01`, `§21.8` `GATE-MKT-02`, `§22.8` `GATE-LOGI-01/02`):**
   each omits `none: date moves` at M0 (`WP-10/BD-021`) and `date moves (KILL-HAUL-LEGAL)` at M1 (`WP-15/BD-034`),
   plus independent `GateVerdict::Pass` (`ADJ-R1-3`).
5. **M2 `PX-AGG-21` link on `GATE-MKT-01` (`§21.8` L926 vs `P8` §45.3 L160):** `P8` §45.3 stages M2 `GATE-GYM-03`
   under `WP-21 / BD-045` for Commercial pricing/efficiency routes (`0/59` per applicable exploit incl. `PX-AGG-21`
   with matched controls, §32.9). Cross-linking it in `GATE-MKT-01` keeps WP-21's commercial acceptance criteria
   complete.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -217,9 +217,10 @@
 
 ### 19.8 Gates and kills
 
-**TARGET · GATE-MAINT-01 (M1 exit, WP-14 / BD-033).** Evaluate the synthetic controls at the declared fixture
-cut. Require exact time/cash accounting on declared fixed-point bases, mass conservation at each event
-and zero invalid admissions. Run the normal Sim entry point after restart and exact retry.
+**TARGET · GATE-MAINT-01 (M1 exit, WP-14 / BD-033; `ADJ-R1-2/3`).** Evaluate the synthetic controls at the
+declared fixture cut (`GateVerdict::Pass`). Require exact time/cash accounting on declared fixed-point bases,
+mass conservation at each event and zero invalid admissions. Run the normal Sim entry point after restart and
+exact retry (`date moves` on restart/retry breach; `narrow: KILL-MAINT-PROMOTE` for T0 availability, §§45.1, 45.3).
 
 | Control | Independent expected result |
 |---|---|
@@ -255,11 +256,12 @@
 Include per-plant-day CPU and the observed load factor. Target T2 only on single-site Dispatch/Campaign
 stress and bounded Shadow replay. B2 §6.6, ADJ-X1-6, ADJ-X5-1/2/5.
 
-**KILL-MAINT-PROMOTE** A failed M1 release or exact-replay control holds the affected asset and work
-scope pending a verified rerun. Use only independently proved unaffected or narrowed schedules.
-If the M2 richer card loses the witnessed flip or exceeds its budget, retain the proved T0 availability
-and cover schedule with existing hard holds. Carry unresolved windows as range-valued alternatives.
-Record the failed stage and any separately verified fallback under §45.3 (ADJ-R1-2/3).
+**KILL-MAINT-PROMOTE** On M1 `GATE-MAINT-01`, a restart, retry or hold-release breach holds the affected
+asset and moves the M1 date (`date moves`; no narrowed exit). Only a non-safety availability shortfall admits
+`narrow: KILL-MAINT-PROMOTE` (T0 availability) via its own independent receipt, leaving the failed verdict on
+record (§§45.1, 45.3). If the M2 `GATE-MAINT-02` capability loses the witnessed flip or exceeds its budget,
+retain proved T0 availability and cover with existing hard holds, keeping unresolved windows range-valued
+(ADJ-R1-2/3).
 
 ### 19.9 OPEN
 
@@ -535,7 +537,9 @@
 
 ### 20.8 Gates and kills
 
-**TARGET · GATE-HAUL-01 (M0 and M1 exits).** M0 (WP-10 / BD-021) requires 24/24 fixed feasibility outcomes
+**TARGET · GATE-HAUL-01 (M0 exit `WP-10/BD-021`, `none: date moves`; M1 exit `WP-15/BD-034`, `date moves
+(KILL-HAUL-LEGAL)`).** Each stage closes only on independent `GateVerdict::Pass` with no narrowing fallback
+(§§45.1, 45.3, ADJ-R1-2/3). M0 (WP-10 / BD-021) requires 24/24 fixed feasibility outcomes
 across axle/bridge parity, grandfather/permit scope, postings, last-mile turns, one-way return, lot release
 and unavailable service. Exercise both FHWA rounding directions. The 3-axle, 9-ft tie goes down from
 42,750 to 42,500 lb, and the 4-axle, 20-ft row goes up from 55,333⅓ to 55,500 lb. Include the 68,000 lb
@@ -552,9 +556,10 @@
 Milestone exits follow §45.3.
 B4 §6.8, X4 §2.4.
 
-**TARGET · GATE-DISP-01 (M0 fixture exit and M1 deployed exit).** Re-derive and mutate KA-AGG-10,
-KA-AGG-12 and KA-AGG-13 on the source basis at M0 (WP-10 / BD-021, ADJ-X2-3).
-Run the deployed reservation-through-fulfilment witness at M1 (WP-15 / BD-035).
+**TARGET · GATE-DISP-01 (M0 exit `WP-10/BD-021`, `none: date moves`; M1 exit `WP-15/BD-035`, `date moves` on
+custody/effect breach or `narrow: KILL-DISP-SERVICE`).** Each stage closes only on independent `GateVerdict::Pass`
+(§§45.1, 45.3, ADJ-R1-2/3). Re-derive and mutate KA-AGG-10, KA-AGG-12 and KA-AGG-13 on the source basis at M0
+(WP-10 / BD-021, ADJ-X2-3). Run the deployed reservation-through-fulfilment witness at M1 (WP-15 / BD-035).
 For KA-AGG-12, `(2d/35 mph + 0.5 h) × $110/h ÷ 24 st` at `d = 10/20/40 mi`
 gives $4.91/$7.53/$12.77 per payable st for the synthetic trip. KA-AGG-13 is `10/60 × 120 / 25 = $0.80/st`
 gross wait cost. With a fixed-rate carrier and unchanged loads/terms its producer savings is $0. Re-price
@@ -591,10 +596,12 @@
 denominators and payer evidence. At the cash readout retain $50/$71.57/$120 per truck-h sensitivities
 (E679, ADJ-X3-6, ADJ-X4-4). Service or power shortfalls keep the claimed capability pending or failed.
 
-**KILL-HAUL-LEGAL** A false-legal route suspends the affected regime. Fall back to a candidate map with
-the failed rule and a verified manual fixture list. **KILL-DISP-SERVICE** If waiting is displaced, service
-deteriorates beyond the registered limit or shared admission fails under retry, retain feasible
-FIFO/nearest-ready and the §33 disjoint or parent fallback for affected classes.
+**KILL-HAUL-LEGAL** A false-legal route suspends the affected regime as containment while M1 stays open
+(`date moves`, §§45.1, 45.3). Fall back to a candidate map with the failed rule and a verified manual fixture
+list. **KILL-DISP-SERVICE** A custody, effect or shared-admission retry breach moves the M1 date (`date moves`;
+never closed on a FIFO fallback, §§45.1, 45.3). If non-safety waiting is displaced or service deteriorates beyond
+the registered limit, `narrow: KILL-DISP-SERVICE` admits feasible FIFO/nearest-ready and the §33 disjoint or
+parent fallback via its own independent receipt, leaving the failed verdict on record (ADJ-R1-2/3).
 
 ### 20.9 OPEN
 
@@ -915,7 +922,9 @@
 
 ### 21.8 Gates and kills
 
-**TARGET · GATE-WALL-01 (M0).** Freeze 16 adversarial boundary fixtures and require 16/16 correct
+**TARGET · GATE-WALL-01 (M0 exit `WP-10/BD-022`, `date moves (KILL-WALL-LEAK)`).** Safety gate with no
+narrowing fallback; closes only on independent `GateVerdict::Pass` (§§45.1, 45.3, ADJ-R1-2/3). Freeze 16
+adversarial boundary fixtures and require 16/16 correct
 refusals or safe redactions, covering direct API, connector, derived joins, training, inference,
 MCP and export/receipt. Include hidden identities, brokered signals, shared embeddings, aggregates
 differencing, downstream order-book leakage, three-bidder boundary and rotation/signaling cases.
@@ -923,8 +932,11 @@
 fixtures for own retrospective use, cleared public context and fictional Sim quoting. PX-AGG-19 remains
 under the separate §32 registered denominators. B4 §§6.6/6.8, ADJ-X2-5, ADJ-P-8, C133.
 
-**TARGET · GATE-MKT-01 (M1 candidate and M2 per-lane capability).** WP-15 / BD-035 owns the M1 candidate.
-WP-21 / BD-045 owns the M2 lane receipts. In the M1 synthetic candidate, two same-clock $60 firm
+**TARGET · GATE-MKT-01 (M1 `capability` `WP-15/BD-035`; M2 `capability` `WP-21/BD-045`; fallback
+`KILL-MKT-RESPONSE`).** Each capability closes only on independent `GateVerdict::Pass` (§45.3, ADJ-R1-2/3); M2
+commercial pricing or efficiency routes also pass M2 `GATE-GYM-03` (`WP-21/BD-045`, `0/59` per applicable exploit
+incl. `PX-AGG-21` transfer-vs-efficiency with matched controls, §32.9). In the M1 synthetic candidate, two
+same-clock $60 firm
 releases against a $100 buyer cap and $30 opening exposure cannot both commit in full. Admit
 one $60 release on the registered priority with $90 closing exposure. Partial shipment, invoice cut
 and exact retry preserve that exposure until a supported amount is discharged. Freeze a cohort of 30
@@ -941,7 +953,9 @@
 on that aggregate loss. Report lower bound, actual power and stratum denominators. ADJ-X4-3 R7,
 ADJ-P-7, X4 §2.1, GATE-TWIN-DEC-01 for the different DFW cohort.
 
-**TARGET · GATE-MKT-02 (M0 fixture exit and M2 own forecast monitor).** M0 (WP-10 / BD-021) verifies
+**TARGET · GATE-MKT-02 (M0 exit `WP-10/BD-021`, `none: date moves`; M2 `monitor` `WP-21/BD-045`,
+`KILL-MKT-8Q`).** M0 closes only on independent `GateVerdict::Pass` with no narrowing fallback (§§45.1, 45.3,
+ADJ-R1-2/3) and verifies
 KA-AGG-01 and KA-AGG-03 on explicit payable short-ton assumptions. KA-AGG-01 (DR1:332) gives
 `18 + 120×1.40/25 = $24.72/st` and
 `16 + 120×2.00/25 = $25.60/st` at the same use. Mutate source expiry and truck slot binding.
@@ -964,7 +978,8 @@
 conditional demand bands. ADJ-P-6, ADJ-X4 R7, X4 §§2.4, 6.
 
 **KILL-WALL-LEAK** One prohibited channel reaching commercial input, a downstream desk or an external
-release disables the affected feature path. Fall back to the isolated fictional gym and permitted
+release disables the affected feature path as containment while the affected exit stays open (`date moves`,
+§§45.1, 45.3). Fall back to the isolated fictional gym and permitted
 own historical readouts after the relevant intake/export proof. **KILL-MKT-RESPONSE** Failed economic
 or coverage qualification retains the cost-floor/feasibility service, comparator policy and bounded
 above-floor abstention. ADJ-X4-3, ADJ-P-8.
@@ -1239,8 +1254,10 @@
 
 ### 22.8 Gates and kills
 
-**TARGET · GATE-LOGI-01 (M0 arithmetic exit and M2 FA-2 capability).** Freeze DR1 conditional
-scenarios on explicit payable short-ton assumptions at M0 (WP-10 / BD-021).
+**TARGET · GATE-LOGI-01 (M0 exit `WP-10/BD-021`, `none: date moves`; M2 `capability` `WP-21/BD-045`,
+fallback `KILL-LOGI-FIRM`).** Each stage closes only on independent `GateVerdict::Pass` with no M0 narrowing
+fallback (§§45.1, 45.3, ADJ-R1-2/3). Freeze DR1 conditional scenarios on explicit payable short-ton assumptions
+at M0 (WP-10 / BD-021).
 For KA-AGG-06 (DR1:337), reproduce source components
 `12 + 1.20 + 8 + 3.20 + 6 = $30.40/st` versus `12 + 23 = $35/st` direct truck and $28/st local.
 Then cap the local source and verify rail takes only feasible residual. For KA-AGG-08 (DR1:340),
@@ -1268,8 +1285,10 @@
 One $200 carrier payment enters cash only at settlement. Replay receipt and payment cuts and exact retry,
 with unchanged lot ancestry and the `NotBookedInFA` disposition (§25, KAT-AGG-11).
 
-**TARGET · GATE-LOGI-02 (M0 oracle exit and M2 solver capability).** Run 12/12 fixed tiny oracle families
-at M0 (WP-10 / BD-021) for signed balances, ties, capacity, co-products, storage, batch, shortage, scales,
+**TARGET · GATE-LOGI-02 (M0 exit `WP-10/BD-021`, `none: date moves`; M2 `capability` `WP-21/BD-045`,
+fallback `KILL-LOGI-SOLVER`).** Each stage closes only on independent `GateVerdict::Pass` with no M0 narrowing
+fallback (§§45.1, 45.3, ADJ-R1-2/3). Run 12/12 fixed tiny oracle families at M0 (WP-10 / BD-021) for signed
+balances, ties, capacity, co-products, storage, batch, shortage, scales,
 objective, infeasible routes, overflow and unbounded inputs. Compare exact integer solutions and checked
 costs. At M2 (WP-21 / BD-045), extend the certification on `fquarry-logistics` solver admission.
 For dense scaling see `planning/brenner/deliverables/scripts/x4_b4_audit.py` §8
```

### R3-agy_1-03 — Propagate §33/§17 `EffectTransitionKey` across dispatch fulfillment

`P2` §13.4 (`JournalFrame::transition: Option<EffectTransitionKey>`), `P5` §33.5 (`PreparedEffect::transition_key:
EffectTransitionKey`), and `P3A` §17.4–§17.8 (`CustodyTransferEvent::transition_key: EffectTransitionKey`,
integrated in R3 from `R3-cod_3-03`) distinguish a reservation's `DomainEffectKey` from each authorized custody
transition (`EffectTransitionKey`, derived from effect key, custody phase and authoritative ticket event/revision).
`P3B` §20 currently binds only `DomainEffectKey` on `DispatchReservation` and omits `EffectTransitionKey` from
`ADR-DISP-02`, the §20.4 `CustodyTransferEvent` hand-off, `TripTrace`, `INV-DISP-2`, and M1 `GATE-DISP-01`.

In real quarry dispatch, a single firm release (e.g., `60 dry st`) routinely ships across multiple truckloads
(e.g., `35 + 25 dry st` or two 25-st loads plus a trim load). Without propagating `EffectTransitionKey` from
`fquarry dispatch fulfill` through `TripTrace` into §17's `CustodyTransferEvent`, either the second partial load
collides on the reservation's `DomainEffectKey` or retry deduplication breaks under a fresh occurrence ID. Adding
`custody_transitions: Vec<EffectTransitionKey>` to `TripTrace`, updating `ADR-DISP-02` and `INV-DISP-2`, and
mirroring §17.8's `35 + 25 dry st` split + lost-ack retry + changed-payload conflict control in M1 `GATE-DISP-01`
closes this structural seam end to end.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -313,11 +313,13 @@
 failures. B4 §6.5, ADJ-X3-6, ADJ-X8-5, PX-AGG-08.
 
 **ADR-DISP-02 · Reserve once against one site/company cut.** Admission checks the coupled lot, stock, slot,
-route and downstream hold for a given firm release. Use the domain effect key, expected head and
-same-clock batch of §33. Reservation encumbers a portion of a lot. Shipment converts the encumbrance
-to custody outflow, with a residual or release explicitly settled. Settlement consumes the accepted delivery
-evidence with no additional mass debit. The reservation version and its expiry prevent two desks from
-selling the same last truckload. ADJ-X8-1/2, ADJ-P-4/5, INV-P9.
+route and downstream hold for a given firm release. Use the `DomainEffectKey`, per-transition
+`EffectTransitionKey` (for distinct authorized partial trips or ticket revisions), expected head and
+same-clock batch of §33. Reservation encumbers a portion of a lot. Each authorized shipment converts only its
+accepted net mass from the encumbrance to custody outflow, leaving any remaining residual explicitly open until
+fulfilled or released. Settlement consumes the accepted delivery evidence with no additional mass debit. The
+reservation version and its expiry prevent two desks from selling the same last truckload. ADJ-X8-1/2,
+ADJ-P-4/5, INV-P9.
 
 **ADR-HAUL-01 · Read legal payload by vehicle and segment.** Evaluate axle spacing and weights, all required
 consecutive groups (from adjacent inter-axle spacings), axle kinds (steer, fixed, steerable lift/tag),
@@ -341,8 +343,9 @@
 **DESIGN.** Use `fquarry-market::dispatch` and `routing`. §17 remains custody authority and §18 is the only
 qualification owner. Persist the rule/vehicle revisions, capacity cuts, immutable scale observations and
 releases, reservation and event chains, and certificate inputs. The single physical/accounting hand-off is
-§17's `CustodyTransferEvent` with as-weighed wet st, moisture claim, reconciled dry st, lot and origin entity,
-stripping phase, and normal and actual capacity hours. Keep qualification types in `fquarry-core::contract`
+§17's `CustodyTransferEvent` with `effect_key`, `transition_key: EffectTransitionKey` (§§17.4, 33.5),
+as-weighed wet st, moisture claim, reconciled dry st, lot and origin entity, stripping phase, and normal and
+actual capacity hours. Keep qualification types in `fquarry-core::contract`
 and consult `fquarry-materials` for the decision. ADJ-X5-7. Sketches omit wire metadata (§13).
 
 ```rust
@@ -422,6 +425,7 @@
     stage_events: Vec<StageEventRef>,
     raw_tickets: Vec<TicketRevisionId>,
     custody: Vec<MovementId>,
+    custody_transitions: Vec<EffectTransitionKey>, // §33/§17 per-fulfillment key; allows distinct partials
     proof_of_delivery: Option<DeliveryRef>,
     disposition: DeliveryDisposition,
 }
@@ -491,7 +495,11 @@
 - **INV-DISP-1** Gross, tare and net share equipment, event and ticket-lifecycle evidence. A reissue keeps
   the predecessor and applies one delta through §17. Quality holds block release and preserve raw observations.
 - **INV-DISP-2** Timed reservations, fulfilled custody and invoiced settlement have distinct state. Reserving
-  and fulfilling the same 60 st encumbers then spends 60 st total. Earmarks and capacity share the §33 head.
+  and fulfilling the same 60 st encumbers then spends 60 st total. Each authorized fulfillment trip carries its
+  own §33 `EffectTransitionKey` derived from the reservation's `DomainEffectKey`, custody phase and authoritative
+  ticket event/revision so distinct partial loads consume only their portion of the residual reservation while
+  exact retries return committed receipts and changed payloads conflict (`FQUARRY-REF-306`, §§13.4, 17.5, 33.5).
+  Earmarks and capacity share the §33 head.
 - **INV-DISP-3** Score the offered cohort from first required wait. A deferred, rejected, diverted or
   abandoned load remains in the offered denominator. Freeze `DispatchCohort` before scheduling. Classify
   affiliates first, then external customer pickup and producer-arranged hauling. Keep payer and title
@@ -564,9 +572,12 @@
 `$1.20M / $0.48M/yr = 2.5 yr`. At zero carrier capture the recurring net is −$0.40M/yr and payback
 fails. Keep off-site staging in the cohort.
 Require exact custody closure and one durable event through lost acknowledgement on the M1 signed trace
-from Tally through slate reservation and dispatch fulfilment, `Cx` and independent replay. Include a
-cube-out case and a gross exception followed by trim-back and accepted reweigh. Require one offered load,
-both readings and one custody conversion, with zero release before reweigh. ADJ-X1-3, ADJ-X2-1, ADJ-X8-1,
+from Tally through slate reservation and dispatch fulfilment, `Cx` and independent replay. Also split a 60-st
+reservation across two authorized trips (`35 + 25 dry st`) under one `DomainEffectKey` and two §33
+`EffectTransitionKey`s, replaying the second trip after lost acknowledgement; require residuals of 25 and 0 dry
+st, two durable custody events, zero double-debit and conflict (`FQUARRY-REF-306`) on changed payload (§17.8).
+Include a cube-out case and a gross exception followed by trim-back and accepted reweigh. Require one offered
+load, both readings and one custody conversion, with zero release before reweigh. ADJ-X1-3, ADJ-X2-1, ADJ-X8-1,
 INT-AS-001.
 
 **TARGET · GATE-DISP-02 (M1 capability, WP-15 / BD-035).** On paired day/shared-shock blocks compare a
```

### R3-agy_1-04 — Bind scoped `FMT-GEO-1` lane certificates, `CustodyBinProjection`, exact JSON codec and `PX-AGG-21`

Four cross-part contracts settled in `P2`, `P3A`, `P3C`, `P5` and `P6B` are not yet wired into `P3B`:
1. **Scoped `FMT-GEO-1` lane certificates (`SEAMS_OPEN.md` row from `I2_cod_4_P2`, `P3B:387, 1073`):** `P2` §10.4
   `ScopedLaneCertificate`, `INV-GEO-3`, and `GATE-GEO-04` (`P2.md:459`, naming `WP-15`'s routing consumer) require
   `RoadRouteAssessment::assessment_refs` (§20.4) and `LaneLeg::assessments` (§22.4) to verify scope-matched
   `FMT-GEO-1` certificates over exact operands (loaded/empty vehicle revision, product/use, approval/lot
   qualification, direction, window and cut), withholding firm supply on `UnknownUnchecked` or operand mismatch
   (`FQUARRY-REF-206`, exit 4) and refusing broken witnesses (`FQUARRY-REF-207`, exit 8), exercised on M1
   `GATE-HAUL-01` (`WP-15/BD-034`).
2. **`CustodyBinProjection` seam (§22.4 `L1091, L1162`):** `P3A` §17.4 now defines `CustodyBinProjection` keyed by
   `CustodyProjectionId` specifically for `TerminalCell::on_hand` (`I2_agy_2_P3B` seam closed in `I3_agy_1`). Naming
   `CustodyBinProjection` directly in §22.4 makes both sides of the §17↔§22 bin-cap contract exact.
3. **Exact decimal-string codec (`P2` §§9.4, 12.4):** `P3B` emits `Money` (`i128`), `Qty`, and `ExactRatio`
   (`axle_spacings_ft`, `tire_widths_in`, `UnitRate`) on CLI/MCP envelopes across §§19.7, 20.7, 21.7, and 22.7;
   binding them to the §§9.4 and 12.4 decimal-string codec aligns `P3B` with `P2`, `P3C`, `P5`, and `P6B`.
4. **Transfer-versus-efficiency separation (`PX-AGG-21`, `C122–C123`, `§32.8`):** Explicitly keeping buyer-to-seller
   price transfers at fixed service/resources separate from physical resource-saving operating efficiency in §21.4
   matches §32.8's `PX-AGG-21` contract alongside existing `PX-AGG-06/07` links.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -209,8 +209,9 @@
 fquarry maintenance schedule --proposal ID --expect-head DIGEST --mandate ID --json
 ```
 
-Envelope data includes asset revision, meter boundaries, stock-cover cut, the active constraints, candidate
-windows and cash interval. `next_actions` requests a meter interval, inspection, part receipt or matched
+Envelope data uses `FMT-ENV-1` (encoding exact `Money`/`Qty`/`ExactRatio` components via the §§9.4 and 12.4
+decimal-string codec) and includes asset revision, meter boundaries, stock-cover cut, the active constraints,
+candidate windows and cash interval. `next_actions` requests a meter interval, inspection, part receipt or matched
 scale cut. Sim alone can schedule an admitted modeled work effect under the company cell. Replay projects
 the committed journal. Shadow compares authorized tenant work histories and keeps any draft private.
 Reality returns permitted public sensitivity and archetype comparisons. See §§12–13, 33–34.
@@ -384,7 +385,7 @@
     payable_capacity: Claim<Qty>,
     dry_capacity: Claim<DryShortTons>,
     bottleneck: Option<RouteRestrictionRef>,
-    assessment_refs: ReachAssessmentRefs,
+    assessment_refs: ReachAssessmentRefs, // scoped FMT-GEO-1 lane certificates matched to exact operands (§10.4)
     time_and_cost: Claim<CycleRange>,
 }
 
@@ -442,9 +443,13 @@
 against their own dated §30 witnesses. A window that straddles a restriction stays conditional until
 the traversal is bounded to a lawful interval. Use §18's exact lot, project/use, spec and cut receipt
 where the action needs qualified flow. Bind departure window, load and deployment revision, direction,
-destination use and witness cuts into the route cache. Conditions changing at admission require recheck
-under §§23 and 33. A proved feasible path may survive an unresolved cheaper candidate. Give a least-cost
-claim only with compatible bounds on omitted candidates. B4 §6.4, INV-TWIN-6, G-TWIN-3.
+destination use and witness cuts into the route cache. Before converting a lane into a firm assessment, verify
+`assessment_refs` against §10.4 `FMT-GEO-1` `ScopedLaneCertificate` evidence whose scope matches the exact
+loaded/empty vehicle revision, product/use, approval/lot qualification, direction, window and world cut
+(`INV-GEO-3`); withhold firm supply on `UnknownUnchecked` or operand mismatch (`FQUARRY-REF-206`, exit 4) and
+refuse broken witness/scope (`FQUARRY-REF-207`, exit 8). Conditions changing at admission require recheck under
+§§23 and 33. A proved feasible path may survive an unresolved cheaper candidate. Give a least-cost claim only
+with compatible bounds on omitted candidates. B4 §6.4, INV-TWIN-6, G-TWIN-3.
 
 **FACT and fixture boundary.** The ordinary federal Interstate limits are 20,000 lb for a single axle,
 34,000 lb for a tandem and 80,000 lb overall, with bridge group limits and exceptions. For table parity,
@@ -527,8 +532,10 @@
 fquarry dispatch fulfill --reservation ID --trip ID --expect-head DIGEST --mandate ID --json
 ```
 
-The envelope carries the available, reserved and released stock cut, payer, cycle tail, route rule and
-qualification revisions, next expiry and first failing stage. `next_actions` returns the conflicting
+The `FMT-ENV-1` envelope encodes exact `Money`, `Qty` and `ExactRatio` (`axle_spacings_ft`, `tire_widths_in`,
+`UnitRate`) components via the §§9.4 and 12.4 decimal-string codec and carries the available, reserved and
+released stock cut, payer, cycle tail, route rule and qualification revisions, next expiry and first failing
+stage. `next_actions` returns the conflicting
 slot, alternative legal truck, needed posting, eligible lot, term or outcome query. Mandated Sim effects
 use the same admission path as §33. Replay is a dated projection. Shadow checks tenant trips and drafts
 without real releases. Reality returns public candidate or evidenced route status with no execution authority.
@@ -542,8 +549,10 @@
 consecutive-tandem exception and a one-pound false-legal mutation at a binding limit. M1 (WP-15 / BD-034)
 repeats parity and the exception predicates on the runtime route path. On the same route cut, a synthetic
 08:00 dispatch reaches a bridge at 08:25 after its 08:20 closure begins. Reject that itinerary, preserve
-a verified detour and its separate empty return, and re-evaluate on a changed departure or load.
-ADJ-X4-1, ADJ-R1-1/2.
+a verified detour and its separate empty return, and re-evaluate on a changed departure or load. When consuming
+an admitted `FMT-GEO-1` artifact (`GATE-GEO-04`, §10.7), verify that retaining path certificates while changing
+vehicle revision or product/use withholds firm supply (`FQUARRY-REF-206`, 2/2 operand mismatches) while the
+matching control stays qualified. ADJ-X4-1, ADJ-R1-1/2.
 
 For a wider M2+ restriction-scope claim, require 0 false approvals in 299 independently chosen
 eligible-to-check restriction/route/date families. `1−0.05^(1/299) = 0.00997` is the one-sided 95% upper
@@ -824,7 +833,9 @@
 quantity, a freight charge changed from included to separately displayed preserves outlay when all other
 terms hold. Carry realised ASP by actual contract and ton basis. Bridge change using a fixed ordering
 with exact telescoping reconciliation of comparable product price, mix, grade, geography, freight and
-perimeter/M&A. Show the chosen ordering and attribution interaction. B4 §6.2, E1018, PX-AGG-06/07.
+perimeter/M&A. Keep pure buyer-to-seller price transfers at fixed service and resource inputs strictly separate
+from physical resource-saving operating efficiency (`PX-AGG-21`, §32.8, C122–C123). Show the chosen ordering and
+attribution interaction. B4 §6.2, E1018, PX-AGG-06/07.
 
 **DESIGN · FA-1 illustrative year at the B4 §6.7 cut.** Assumptions are 2.00 M dry st annual feed, 1.80 M
 saleable st initially shipped (same payable basis), 1.20 M st repricable, 1.08 M seller-hauled st and
@@ -902,7 +913,8 @@
 fquarry market quote --synthetic --opportunity ID --expect-head DIGEST --mandate ID --json
 ```
 
-The comparison envelope carries basis, firm commitments, bounded alternative and displacement, response
+The `FMT-ENV-1` comparison envelope encodes exact `Money`, `Qty` and `UnitRate` components via the §§9.4 and
+12.4 decimal-string codec and carries basis, firm commitments, bounded alternative and displacement, response
 interval, missing/censored counts, candidate/control IDs and `next_actions` for the cheapest permitted
 resolving observation. In Sim a mandate can submit a fictional quote or contract event to §33. Replay
 reports from the dated cut. Shadow permits internal retrospective authorized own analysis and scope-safe
@@ -1070,7 +1082,7 @@
     destination: GateId,
     mode: TransportMode,
     equipment: EquipmentRevisionId,
-    assessments: ReachAssessmentRefs,
+    assessments: ReachAssessmentRefs, // scoped FMT-GEO-1 lane certificates matched to exact operands (§10.4)
     right: Option<TransportRightId>,
     service_window: TimeWindow,
     tariff: Option<TariffRevisionId>,
@@ -1088,7 +1100,7 @@
     product: ProductId,
     lot: LotId,
     bin: StorageCellId,
-    on_hand: CustodyProjectionId,
+    on_hand: CustodyProjectionId, // §17.4 CustodyBinProjection (ordered unload/reclaim, held occupancy, density)
     available_from: AggTime,
     handling_evidence: Option<HandlingAssessmentRef>,
     yard_qualification: Option<UseAssessmentId>,
@@ -1142,8 +1154,11 @@
 | Terminal | Dedicated quality/stock cells, unload and reclaim, truck slots, working stock, losses and holds. |
 | Final dray | §20 round trip at the real yard gate with current slot, product and receiver acceptance. |
 
-An import leg retains its border, rights and evidence cut and gets scenario shocks for closure or service
-interruptions. For each affected unit or contract-defined batch, retain dated evidence of any applicable
+Each `LaneLeg::assessments` entry binds scope-matched §10.4 `FMT-GEO-1` `ScopedLaneCertificate` evidence over
+the exact equipment revision, product/use, approval/lot qualification, mode, service window and cut before firm
+fulfilment (`INV-GEO-3`, `FQUARRY-REF-206`/`207`). An import leg retains its border, rights and evidence cut and
+gets scenario shocks for closure or service interruptions. For each affected unit or contract-defined batch,
+retain dated evidence of any applicable
 constructive-placement notice, order-in, actual placement, empty release, pickup and return available at
 origin. The charge terms bind revision, payer, triggering events, calendar, free time/laytime, credits,
 exclusions and override authority. Rail demurrage and private-car storage follow the admitted terms.
@@ -1159,8 +1174,9 @@
 
 For each terminal cell and event interval, `closing = opening + accepted arrivals − shipments − measured loss`
 on dry solids and water. A sealed simulated loss or measured spill has a named sink, never a balancing plug.
-Enforce the bin's occupancy cap after each ordered unload and reclaim event. Convert parcel mass to a
-volume-based cap using compatible bulk-density evidence. Held lots occupy capacity. Credit reclaim
+Enforce the bin's occupancy cap after each ordered unload and reclaim event from §17.4's
+`CustodyBinProjection` (`CustodyProjectionId`). Convert parcel mass to a volume-based cap using compatible
+bulk-density evidence. Held lots occupy capacity. Credit reclaim
 before the next unload only when §17 custody, §18 eligibility, §20 truck-out and §23 holds allow
 that movement in the same staged schedule. Count simultaneous unload and reclaim as one transition
 only where the handling mode proves they can occur together. Missing support holds the affected batch.
@@ -1231,8 +1247,9 @@
 fquarry logistics reserve --batch ID --slot ID --expect-head DIGEST --mandate ID --json
 ```
 
-Return staged cost, lot-release and mode certificates, headroom by resource, decision margin, outside
-supply, explicit shortage and `next_actions` with decisive right, load window or evidence. Sim admits
+Envelopes (`FMT-ENV-1`) encode exact `Money`, `Qty` and `ExactRatio` components via the §§9.4 and 12.4
+decimal-string codec and return staged cost, lot-release and mode certificates, headroom by resource, decision
+margin, outside supply, explicit shortage and `next_actions` with decisive right, load window or evidence. Sim admits
 a modeled reservation within authority followed by the same custody kernel. Replay preserves original
 dates. Shadow supports tenant history and private scenarios only. Reality has public candidate surfaces
 and independently evidenced assessments. Carrier bookings and terminal systems have no execution path.
```

### R3-agy_1-05 — Add concise one-sentence `*Why:*` rationales to 13 P3B ADRs

Auditing all 16 ADRs owned by `P3B.md` showed that three already state a clear explicit rationale in their
decision paragraph (`ADR-DISP-01` L312–313, `ADR-DISP-02` L319–320, `ADR-MKT-03` L663–664), while the remaining
13 (`ADR-MAINT-01`, `02`, `03`, `ADR-HAUL-01`, `02`, `ADR-MKT-01`, `02`, `04`, `ADR-WALL-01`, `ADR-LOGI-01`,
`02`, `03`, `04`) describe rules without a complete explicit one-sentence rationale. Adding one concise `*Why:*`
sentence to each makes every `P3B` ADR self-justifying for implementing agents while keeping all lines ≤ 118
columns.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -39,6 +39,8 @@
 several recipes at once. Include mobile loader and internal truck availability when the stock is present
 but cannot reach the crusher or the load-out slot. Schedule the remaining resources jointly. B2 §§6.1,
 6.5, ADJ-P-12, ADJ-X5-1, IW-21.
+*Why:* Decoupling maintenance from slates, stock cover and mobile loaders hides stranded stock and overstates
+feasible plant runtime.
 
 **ADR-MAINT-02 · Measure wear and bind it to settings.** A versioned condition card covers lithology,
 abrasive exposure, feed size and moisture, CSS or aperture, speed and maintenance history. Begin with
@@ -48,6 +50,8 @@
 through a new slate revision and coupled `WorkWindow`. An Archard calculation can challenge a local fit in
 the oracle lane, subject to §37 lift and rights checks. Physical consumption, condition and risk keep their
 own units. B2 §6.2, X5 §3, E642, E362, IW-21.
+*Why:* Unmeasured or generic wear rates hide CSS drift and deck-changeover downtime that shift yields, fines
+and power draw.
 
 **ADR-MAINT-03 · Meter a resource once at its boundary.** Match motor, auxiliary and pump integration windows
 to fresh feed and saleable output. Mark inclusive submeter trees before aggregation. Track electrical energy
@@ -58,6 +62,8 @@
 decisions, bind loaded and empty travel to pit, road grade and equipment duty, then expose queue, hands-on
 workload, reliability and duty costs. An owned highway truck uses the §20 contract-cost branch after the
 pit boundary. B2 §§6.2, 6.5, R2 fleet/reliability survey, ADJ-P-5.
+*Why:* Boundary metering prevents double-counting inclusive submeters and keeps pit duty, tariff ratchets and
+highway haulage on auditable cost bases.
 
 ### 19.4 Types and interfaces
 
@@ -327,6 +333,8 @@
 use and window (§18). Use §10's compiled geography contract and preserve §30's physical, legal, eligible
 and operable assessments. A candidate nearest gate can fail any check. ADJ-X1-7, ADJ-X4-1, INV-TWIN-6,
 IW-07, IW-10.
+*Why:* A single gross-weight limit or nearest-gate distance falsely certifies overweight axle groups, posted
+bridges or unqualified lots.
 
 **ADR-HAUL-02 · Price actual cycles on the contract basis.** Use the vehicle and lane-specific loaded and
 empty mile rates, cycle/idle hours, detention resets, tolls and load minima where charged. A bundled rate
@@ -335,6 +343,8 @@
 through an evidenced paid-hour reduction, genuine incremental fulfilled order, displaced hire or rate
 change. Keep customer outlay, own cash and carrier effects visible with their own payer basis. B4 §§6.2,
 6.4–6.5, P01 §2, ADJ-X4-4/6.
+*Why:* Valuing saved queue minutes at an assumed truck-hour rate on fixed-rate hauls invents producer cash that
+contracts never capture.
 
 ### 20.4 Types and interfaces
 
@@ -649,6 +659,8 @@
 yard and outside-option limits and makes shortage explicit. Own decisions compare only admitted one-company
 alternatives with fixed commitments, cash terms and evidence. Prevent a modeled cost to serve or allocation
 dual from becoming an observed transaction price. B4 §§6.1, 6.4, ADJ-X4-1/2, INV-TWIN-6/7.
+*Why:* Keeping reachability, conditional fulfilment and own-firm choices distinct stops shadow prices or public
+topology from posing as transaction prices or firm authority.
 
 **ADR-MKT-02 · Start demand from schedules and vintages.** Form bounded destination × end use × product
 × time cells, using published activity at its actual support, provenance and availability. Bridge
@@ -656,6 +668,8 @@
 drawing consumption scenarios. Projects retain permitting, letting, award, work and receipt time as
 separate events. Treat spatial downscaling, released volume and the lag from activity to tickets as
 separate assumptions with independent validation by level. B4 §6.3, E714, E740, ADJ-X6-1/3/5, IW-25.
+*Why:* State sold-or-used totals lag project releases and hide trade and downscaling error, so mixing levels
+corrupts demand calibration.
 
 **ADR-MKT-03 · Keep quote terms, shipping and cash attached to the opportunity.** A project quote and
 annual price schedule each carry distinct quote acceptance expiry and multi-year shipment price-lock
@@ -676,6 +690,8 @@
 on the compatible set under §27. Report EVSI only with registered priors and test accuracy. Synthetic policies
 can exercise competing buyer models. Shadow handles own historical realization and private retrospective
 analysis. ADJ-X4-3, ADJ-X3-2, ADJ-X7-5/6, ADJ-P-4, C133–C134.
+*Why:* Observational win/loss logs suffer from selection and unobserved rival quotes, so point elasticities
+without own-price variation risk value-destroying price cuts.
 
 **ADR-WALL-01 · Preserve provenance across all commercial data flows.** Input constructors require
 authorized purpose, tenant and complete provenance. Screen before persistence, features, training,
@@ -685,6 +701,8 @@
 downstream desk. To serve both branches, the company arbiter consumes only the minimum obligation and
 capacity facts it needs. Human publication review is scoped to the artifact. C129–C130, C133, C163,
 ADJ-X4-5, ADJ-P-8, INV-P8, IW-05.
+*Why:* Field stripping cannot sanitize tainted competitor provenance or downstream order-book leaks, so intake
+and lineage screening are required to uphold INV-P8.
 
 ### 21.4 Types and interfaces
 
@@ -1027,6 +1045,8 @@
 interchange, destination, quantity, equipment and validity. Apply expiry to the promised service cut.
 Preserve unobserved cross-boundary alternatives when coverage is incomplete. ADJ-X1-7, ADJ-X6-5/6,
 INV-TWIN-6, G-TWIN-3.
+*Why:* Public rail and dock maps show physical adjacency without proving carrier service, interchange rights or
+active yard handling.
 
 **ADR-LOGI-02 · Model stock and timed batch occupancy at the yard.** A train or tow consumes a receiving
 window, available equipment, unloading capacity, storage and blocked tracks or berths while in progress.
@@ -1037,6 +1057,8 @@
 Release dry solids and water with §17 custody movements and §18 use approval. Recheck terminal
 lot evidence where handling can alter fines or segregation. Preserve origin and lot through
 transload and link paired internal-transfer receipts. B4 §6.4, ADJ-X8-1, ADJ-P-5.
+*Why:* Unit-train and barge batches create intra-window bin peaks, equipment-turn delays and demurrage triggers
+that period-end balances hide.
 
 **ADR-LOGI-03 · Price service and commitment on their own bases.** Compare gate or opportunity cost,
 origin handling, line haul, equipment hire/turn, switching, demurrage, unload, loss, storage, working
@@ -1045,6 +1067,8 @@
 full average landed cost can still serve a marginal order within current commitments. Score a long-term
 commitment relative to feasible released alternatives using incremental cash from §26. B4 §§6.2/6.4,
 E672–E674, P01 §2, ADJ-X4-6.
+*Why:* Folding sunk minima, working capital and variable haul into one average rate misprices marginal yard
+loads and long-term leases.
 
 **ADR-LOGI-04 · Admit solvers by structure and independent verification.** Lift integer network simplex
 `network_simplex_int.rs @ 16d42659c` through §35 for pure integer signed-node-balance cases. Use a capped
@@ -1054,6 +1078,8 @@
 Report continuous relaxation gap, discrete load/schedule gap and actual feasibility separately. A feasible
 heuristic can survive with an honest bound. Solver failure leaves the candidate and shortage evidence
 visible. ADJ-X1-5, ADJ-X4-2 R4, ADJ-X5-4, B4 §6.4.
+*Why:* Dense LPs exceed memory on 30-day multi-SKU schedules (~5.1 GiB), while unverified heuristics or subset
+bounds can certify infeasible or suboptimal plans.
 
 ### 22.4 Types and interfaces
 
```

## Rulings challenged

None. `ADJ-R1-1..3`, `ADJ-P-1..12`, `ADJ-X3-3/6`, `ADJ-X4-1..6`, `ADJ-X5-1..7`, `ADJ-X6-1..6`, `ADJ-X7-2/5/6/9`,
and `ADJ-X8-1..5` were checked against `python3 -I` recomputations and `MOR_CASE.md` anchors and all hold.

## Checked and fine

- **All arithmetic in `P3B.md` recomputed with `python3 -I` (all exact):**
  - §19.8 `GATE-MAINT-01`: `9,600/4,000 = 2.40`, `9,600/3,800 = 2.5263 kWh/dry st`; usage cash
    `9,600 × $0.10 + 600 × $1 + 0.04 × $20,000 = $2,360/day`; demand `800 × $15 = $12,000`, `500 × $15 = $7,500`,
    80% ratchet `max(500, 0.8 × 800) = 640 kW → $9,600`. `GATE-MAINT-02`: `[(1 − p)^100 + 100p(1 − p)^99]^2`
    equals `0.8284` at `p = 0.005` and `0.001375` (`0.0014`) at `p = 0.05`.
  - §20.1/§20.4: ATRI `2 × $2.336 / 25 = $0.18688 → $0.187/st` per one-way mi; FHWA `W = 500(LN/(N−1) + 12N + 36)`
    gives `(3, 9 ft) = 42,750 → 42,500 lb` (tie down), `(4, 20 ft) = 55,333⅓ → 55,500 lb` (up), `(4, 36 ft) =
    66,000 lb` vs `68,000 lb` tandem exception (`23 CFR 658.17(e)`); payload `(80,000 − 30,000)/2,000 = 25` wet st
    → `23.50` dry st + `1.50` water at 6% moisture; cube-out `16 × 1.35 = 21.60` wet st → `20.304` dry st
    (`−13.60%`).
  - §20.8: `1 − 0.05^(1/299) = 0.009969 → 0.00997`; `KA-AGG-12` (`(2d/35 + 0.5) × 110 / 24`) = `$4.91 / $7.53 /
    $12.77` at `10/20/40 mi`; `KA-AGG-13` `10/60 × 120 / 25 = $0.80/st`; `KA-AGG-10` `5M × 40% / 25 = 80,000`
    loads/yr, `$0.88M + $0.20M − $0.60M = $0.48M/yr` (`2.5 yr` payback; zero-capture `−$0.40M/yr`); `GATE-DISP-02`
    restricted mean `20.00` vs `20.10 min`, `2-min` at `$120/h` / `25 st` / `$0.80` SD → `δ = 0.20`, two-sided
    `α₁ = 0.025` `n_eff = 238` (`12.80 / 48.36` days at `m = 250`), one-sided `n_eff = 197` (`10.60 / 40.03` at
    `m = 250`, `10.93 / 40.31` at `m = 172.8`), `δ = 0.25` `n_eff = 126` (`6.99 / 25.78` and `6.78 / 25.60`),
    `δ = 0.50` `n_eff = 32` (`1.78 / 6.55` and `1.72 / 6.50`).
  - §21.4/§21.8: `E714` lane-mile `2,268.44 st`; FA-1 yield `2.0M × 1% × $12 = $240,000/yr` (`800` trips),
    reprice `$600,000/yr` at 0% / `−$420,000/yr` at 10% / break-even `5.8824%`, queue `7,200` truck-h/yr →
    `$360,000 / $515,304 / $864,000/yr` at `$50 / $71.57 / $120`; corridor `x₀ = 30.3191 mi → x₁ = 28.9894 mi`,
    linear `4.3860% → $152,632/yr`, circular `8.5796% → −$275,115/yr`; `GATE-MKT-01` `($2 − $10)/30 = −$0.2667/st`,
    `$30 + $60 = $90 ≤ $100` vs `$150`; `KA-AGG-01` `$24.72` vs `$25.60`; `KA-AGG-03` `$5M / $5.34M / $4.54M`;
    Brier control `−.24` and `[−.24, +.16]`; `P(Bin(8, .60) ≥ 6) = .3154`.
  - §22.8: `KA-AGG-06` `$30.40` vs `$35` vs `$28`; `KA-AGG-08` `+$3/st`; `KA-AGG-15` `$3M / $4 = 750,000 st/yr`;
    80-car train `8,000` peak vs `7,000` closing; M2 transfer `$840` COGS, `$560` stock, `$200` carrier cash;
    `GATE-LOGI-02` `1e-4 × $1M = $100` and `$500` vs `$800` subset bound.
- **Anchors, ADRs, IDs and line widths:** All cited `MOR_CASE.md` rows (`E265`, `E362`, `E642`, `E672–E685`,
  `E714`, `E811`, `E827`, `E953–E954`, `E1018`, `E1030–E1031`, `E1045–E1047`) match their Verification Ledger
  outcomes; `ADR-DISP-01`, `ADR-DISP-02` and `ADR-MKT-03` already carry explicit rationales; all `P3B` IDs resolve
  in `GEN_registers.md` (`INV-P6/P8/P9` are spine program invariants); all 1,392 lines in `P3B.md` (and all lines
  after applying all five diffs sequentially) stay strictly `≤ 118` columns.
