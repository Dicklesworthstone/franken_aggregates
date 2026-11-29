# Round 3 · agy_2 · Appendices A, B, C, G, H, I and J

Reviewed `PA_lead.md`, `PB_lead.md`, `PC_lead.md`, `PG_lead.md`, `PH_lead.md`, `PI_lead.md` and `PJ_lead.md` against
the current post-R2/R3 main parts (`P01_lead.md`, `P2.md`–`P8_lead.md`, `GEN_registers.md`), `PLAN_SPINE.md`,
`ADJ_lead_X1-X8.md`, `MOR_CASE.md`, `MOR_CLAIMS.jsonl`, `IDEA_WIZARD_30_5_15.md` and `R6a`/`R8`. Nothing settled in
`I1_lead_PA-PB-PG-PJ.md` or `I2_lead_appendices.md` is re-raised. All arithmetic was recomputed with `python3 -I`.

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R3-agy_2-01 | PA:App. A | seam | major | Fix `ADJ-P-11` home sections (`§12` omits `270`/`303`/`701`) and note `701` retention in `§21`. |
| R3-agy_2-02 | PB:App. B | seam | major | Untangle Idea 26 (`GATE-GEO-04` route oracle vs M3 `GATE-TWIN-06` and Sentinel-2 `[U]` hold) and add M0 `GATE-CAP-01` to Idea 29. |
| R3-agy_2-03 | PC:C.1, C.2, C.4 | correctness | major | Split unmarked partial `C103` (`§32`) and `C095–C096` (`§11`/`ADJ-P-6`) from C.2 item 3; clarify `validate_mor_run.py` and `C036`. |
| R3-agy_2-04 | PG:G.1–G.2 | seam | major | Update `Severance tax` for verified Minn. Stat. §298.75, add `OPEN-PROG-1` to `No-claim flags`, and sync four G.2 contracts with R2/R3. |
| R3-agy_2-05 | PH:H.1 | seam | major | Add four active registries declared in main parts, fix `robot-docs verb <command-path>...`, and clarify `refusals.toml` vs `FMT-ENV-1`. |
| R3-agy_2-06 | PI:I.1–I.2 | seam | major | Restore omitted `§32` (`FQUARRY-REF-606`) on exit-9 recovery and update `490–499`/`500–599` block labels to match I.3. |
| R3-agy_2-07 | PJ:J.2, J.4 | correctness | major | Re-anchor NJ AG `2026-10-22` consent and five counties to `E791; R6a` (absent from `R8`) and align Vulcan `KAT-AGG-14` with `§25.8` and `E468`. |

## Changes

### R3-agy_2-01 — Correct `ADJ-P-11` home sections in Appendix A

The `ADJ-P-11` row in `PA_lead.md` points to `§12, App. I`. Searching `P2.md` (§12) shows zero occurrences of
`FQUARRY-REF-270`, `FQUARRY-REF-303`, `FQUARRY-REF-701` or `ADJ-P-11`. In the actual parts, `FQUARRY-REF-270` is
defined in `§38` (`P6B.md:138, 410, 1008`) and enforced in `§29` (`P4.md:370, 382`) and `§38`; `FQUARRY-REF-303`
(`MandateUnavailable`) is defined in `§33` (`P5.md:897, 1370`); and `ADJ_lead_X1-X8.md` §9 also rules under `ADJ-P-11`
that `FQUARRY-REF-701` keeps its number in the `700` market-wall block (`§21`, `P3B.md:938, 1449`). Re-pointing the
row to `§21, §29, §33, §38, App. I` eliminates a broken cross-reference in the program-ruling index.

~~~diff
--- a/planning/plan_parts/PA_lead.md
+++ b/planning/plan_parts/PA_lead.md
@@ -59,7 +59,7 @@
 | ADJ-P-8 | market wall: one controlled firm per run, ≥ 3 non-own bidders before bid-tab joins, upstream provenance tags, human review of external artefacts | §21, §32 |
 | ADJ-P-9 | licence rider per actual workflow (GATE-LIC-01); Restricted-Party-hosted evaluation fails closed (`FQUARRY-REF-269`, OPEN-LIC-1) | §38 |
 | ADJ-P-10 | five no-claim flags plus a provisional sixth, `competition_law_clearance_claim` | §12 |
-| ADJ-P-11 | circular-validation refusal renumbered 303 → 270 (303 is `MandateUnavailable`) | §12, App. I |
+| ADJ-P-11 | circular-validation refusal renumbered 303 → 270 (303 is `MandateUnavailable`; 701 keeps its number in §21) | §21, §29, §33, §38, App. I |
 | ADJ-P-12 | wedge fidelity: M1 T0 slates and campaign LP; T1 at M2 by promotion; T2 only where timing reverses a decision | §16 |
 
 Review-round rulings (`analyses/ADJ_lead_X1-X8.md` §12):
~~~

### R3-agy_2-02 — Untangle Idea 26 geo/imagery gates and add M0 `GATE-CAP-01` to Idea 29 in Appendix B

Two items in `PB_lead.md`'s Ideas 16–30 summary conflict with the §45.3 stage register and home parts:

1. **Idea 26** writes `lidar, land-cover and imagery pit-activity extractor (one bounded oracle case, GATE-GEO-04,
   M0–M1; §29 at M3)`. In `P2.md` §10.7 (`L481–491`) and `P8_lead.md` §45.3 (`L104–105`), `GATE-GEO-04` (M0 artifact
   `WP-08/BD-052`, M1 routing consumer readback `WP-15/BD-053`) is a **bounded compiled yard/truck-gate route oracle**
   in `§10`, not a LiDAR/land-cover/imagery pit-activity extractor. Independent multi-epoch `3DEP` LiDAR and `Annual
   NLCD` geometry enter as M3 spatial FA-5 parity under `GATE-TWIN-06` (`§30.8`, `WP-25/BD-046`, `P4.md:758`,
   `P8_lead.md:174`) alongside `§29`/`§38.8` structural checks, whereas `Sentinel-2` imagery has unresolved terms
   `[U]` and stays `T3IsolatedOrFactsOnly` under `§38.10`/`§E.1` (`P6B.md:901`). Conflating these misleads an
   implementer on both the M0/M1 `GATE-GEO-04` scope and the licence posture of Sentinel-2.
2. **Idea 29** (`finite-life multi-basis ROIC and M&A stress-tester (§26, M4)`) omits `GATE-CAP-01`, which is an **M0
   exit** (`WP-10/BD-021`, `P8_lead.md:88`, E020 finite-life DCF known answer and day-zero capex mutation), while FA-4
   multi-basis M&A stress (`GATE-CAP-02`, `WP-27/BD-047`, `P8_lead.md:186`) runs at M4. Naming both stages matches
   `§45.3`.

~~~diff
--- a/planning/plan_parts/PB_lead.md
+++ b/planning/plan_parts/PB_lead.md
@@ -33,8 +33,10 @@
 at M2); wash-plant water balance, fines ponds and workable days (§16, FA-3 at M3); read-only shadow counterfactual
 diff harness (§24, M2–M3, tenant-gated); registry-generated robot-first CLI and the fresh-agent gate (§34, M0–M1);
 letting-to-shipment demand pipeline with the installed-bid de-confounder (§11 monitor from M0; §21, §30 at M2); lidar,
-land-cover and imagery pit-activity extractor (one bounded oracle case, GATE-GEO-04, M0–M1; §29 at M3);
-regime-switching regulatory and safety obligation automaton (§23; minimum pack WP-28 at M1, added packs WP-25 at M3;
-ADJ-X8-4); recycled aggregates and fast-entry substitution (§21, §30, M2); finite-life multi-basis ROIC and M&A
-stress-tester (§26, M4); offline auditor verifier and typed discrepancy ledger (§34, §40, App. J; `fquarry-verify` at
-M0, WP-06).
\ No newline at end of file
+land-cover and imagery pit-activity extractor (split: bounded compiled yard/gate route oracle GATE-GEO-04 in §10 at
+M0–M1, WP-08/WP-15; multi-epoch 3DEP/NLCD spatial parity GATE-TWIN-06 in §§29–30 and §38.8 at M3, WP-25; Sentinel-2
+terms [U], held `T3IsolatedOrFactsOnly` under §38.10/§E.1); regime-switching regulatory and safety obligation
+automaton (§23; minimum pack WP-28 at M1, added packs WP-25 at M3; ADJ-X8-4); recycled aggregates and fast-entry
+substitution (§21, §30, M2); finite-life multi-basis ROIC and M&A stress-tester (§26; E020 finite-life DCF exit
+GATE-CAP-01 at M0, WP-10; FA-4 multi-basis M&A stress GATE-CAP-02 at M4, WP-27); offline auditor verifier and typed
+discrepancy ledger (§34, §40, App. J; `fquarry-verify` at M0, WP-06).
\ No newline at end of file
~~~

### R3-agy_2-03 — Fix `C103`/`C095–C096` in C.2, external validator path in C.1, and `C036` range in C.4

Three verified defects remain in `PC_lead.md` after R2:

1. **C.2 item 3 (`L42–43`)** cites `(C003, C080, C085, C094–C096, C103, C117–C118)` without audit-status tags under
   `"This is the plan's claim-ceiling doctrine (§8, §31) and the no-claim flags (§12)."`:
   - In `MOR_CLAIMS.jsonl`, `C103` is **`PARTIALLY_SUPPORTED`** (not `VERIFIED`), making line 42 the only place in
     Appendix C that omits the partial status of a `PARTIALLY_SUPPORTED` claim (contrast items 1 and 2 above).
   - `C103` is a `design_option` for **evaluator-side custody of hidden state and replay data** (`fquarry-sealer`,
     `§32`), not claim-ceiling doctrine or no-claim flags.
   - `C095` specifies immutable public-release forecast targets and deadlines (`§11`), and `C096` proposes USGS MIS
     Table 6 as the primary one-quarter-ahead public test — which the plan explicitly departs from by narrowing MIS
     Table 6 to a **monitor lane** under `ADJ-P-6` (`§11`). Separating `C003, C080, C085, C094, C117–C118 VERIFIED`
     (`§8, §12, §31`), `C095–C096 VERIFIED` (`§11`, noting `ADJ-P-6`), and `C103 PARTIALLY_SUPPORTED` (`§32`) makes
     status, home section and plan departure accurate.
2. **C.1 (`L21`)** cites bare `` `validate_mor_run.py --phase final` `` directly after repo-relative
   `planning/tools/merge_mor_audits.py` (`L14`), implying the script lives in this repo. No `validate_mor_run.py`
   exists in `franken_aggregates`; it is the external MOR skill validator whose 0-error / 0-warning pass is logged in
   `.mor/run-20261128T193000Z/NORMALIZER_NOTES.md` (`L107`).
3. **C.4 (`L71`, `C036`)** omits both the stipulated assumption (`stipulated 10–25 % reduction from FY2025 NWC
   proxies`) and the verified annual financing range (`$0.061–$0.160/st/yr` at 9 %; `0.09 × 0.678 = 0.06102`,
   `0.09 × 1.778 = 0.16002`), violating C.4's intro rule that stated assumptions travel with each number and lagging
   `P01_lead.md` §2.2 (`$0.06–$0.16/st/yr`).

~~~diff
--- a/planning/plan_parts/PC_lead.md
+++ b/planning/plan_parts/PC_lead.md
@@ -18,7 +18,8 @@
 - FACT. The conflict screen found **no genuine conflicts** among the 163 records: every candidate pair differed in
   question, scope, horizon or assumption, or was one-sided (`.mor/run-20261128T193000Z/CONFLICTS.md`). The tail
   screen admitted **one** hypothesis for a bounded test (C.6).
-- FACT. `validate_mor_run.py --phase final` reports 0 errors and 0 warnings. The exact final artefacts are
+- FACT. The external MOR skill validator (`validate_mor_run.py --phase final`, outside this repository; logged in
+  `.mor/run-20261128T193000Z/NORMALIZER_NOTES.md`) reported 0 errors and 0 warnings. The exact final artefacts are
   snapshotted under `.mor/run-20261128T193000Z/final/`.
 - Confidence in this appendix comes from source fidelity, the validity of each inference and independent evidence
   paths, never from how many passes agreed.
@@ -39,8 +40,10 @@
    detail admits entity and party dimensions (C014); in the scoped audit, direct site/product dimensions were refused
    and other routes to site/product lineage remain open (C015). Production lineage and pinned runtime admission stay
    gated under §39 and GATE-FA-01.
-3. **Each result carries only the authority its evidence supports** (C003, C080, C085, C094–C096, C103, C117–C118).
-   This is the plan's claim-ceiling doctrine (§8, §31) and the no-claim flags (§12).
+3. **Each result carries only the authority its evidence supports** (C003, C080, C085, C094, C117–C118 VERIFIED).
+   This is the plan's claim-ceiling doctrine (§8, §31) and the no-claim flags (§12). Immutable forecast intake and
+   vintage resolution (C095–C096 VERIFIED) live in §11, where ADJ-P-6 narrows C096's MIS Table 6 panel to a monitor
+   lane; evaluator-side custody of hidden state (C103 PARTIALLY_SUPPORTED) lives in `fquarry-sealer` (§32).
 
 ### C.3 Audited recommendations and their homes
 
@@ -68,7 +71,7 @@
 | Synthetic scenario cash GP of $11.50/st and $23.0M/yr at an assumed $22/st ASP, $10.50/st cash cost and 2 Mst/yr | C062, C063 (partial) | §2.1 (scenario inputs, never a site estimate) |
 | $1/st/yr at 10 % is worth $6.14 / $8.51 / $9.43 per annual st over 10 / 20 / 30 years | C046 | §2.1 |
 | The issuer basis behind the scenario pair (Vulcan FY2025 $21.98 ASP, $11.33 cash GP, $8.66 GAAP GP per st) | C059 | §2.1, App. J.2 |
-| A 10–25 % working-capital reduction is a one-time release ($0.678–$1.778 per annual st) plus a 9 % financing equivalent | C036 | §2.2 |
+| A stipulated 10–25 % reduction from FY2025 NWC proxies gives a $0.678–$1.778/st one-time release and $0.061–$0.160/st/yr financing equivalent at 9 % | C036 | §2.2 |
 | Dispatch pilot: 12.80 / 48.36 fractional shipping days at ICC .05 / .20, i.e. 13 / 49 whole days, under the stated FA-1 assumptions | C049 (partial; the claim rounds to 13–48) | §2.3, §41.3 |
 | Conditional horizons for metered energy, pricing, long-horizon levers and outages | C050–C052, C053 (partial) | §2.3 inversion table; KILL-PROG-INVERSION |
 | Fourteen independent exact-level 5 % true-null looks give a 51.23 % family error | C119 | §41.3 |
~~~

### R3-agy_2-04 — Reconcile Appendix G glossary definitions with post-R2/R3 `P2`, `P3A`, `P3C` and `P7`

Six rows of `PG_lead.md` contradict or lag post-R2/R3 canonical contracts in the main parts:

1. **`Severance tax` (`L48`)** still marks Minnesota's statutory trigger `[U] until the M0 tax-pack source check`.
   `P3C.md` §25.3 (`L603–623`) verified primary statute `Minn. Stat. §298.75 subd. 2(a)` and `subd. 1(d)`
   (`revisor.mn.gov/statutes/cite/298.75`, accessed 2026-11-28): the ordinary operator base is excavated quantity
   triggered at the first of removal from the extraction site (including contiguous operator stockpiling property) or
   sale, with a separate qualifying in-state stockpile branch (first of stockpile sale, removal or use); actual county
   imposition, importer/multimodal apportionment and production-pack freeze stay scoped/OPEN.
2. **`No-claim flags` (`L65`)** states `"one provisional pending counsel review (competition-law clearance; ADJ-P-10,
   OPEN-SURF-1)"`. `OPEN-SURF-1` (`P2.md:864`, `§12.6`) is the M0 surface-owner schema ratification; the
   competition-law counsel review is **`OPEN-PROG-1`** (`P7_lead.md:330`, `§44.2`, M2, owner + counsel). Both belong
   in the row.
3. **Four G.2 contracts** miss R2/R3 refinements that agents rely on when reading the glossary:
   - `Envelope, next_actions` (`L63`): add `FMT-ENV-1` and canonical decimal-string serialization for exact
     `i128`/`u128` money and quantity components (`P2.md:793`, `§12.4`).
   - `Qualified reach` (`L70`): add `ScopedLaneCertificate` (`physical`, `legal`, `eligible`, `operable`) bound to
     operands and evidence cut (`P2.md:417–421`, `§10.4`, `§30`).
   - `Support, Measurand` (`L71`): add **counted population** (distinct from spatial/time grain; additive rollups
     require disjoint counted populations or an explicit allocation, `P2.md:54, 143`, `§8`).
   - `CustodyTransferEvent` (`L78`): align with `P3A.md:885–895` (`§17.4`, `ADJ-X5-7`, `ADJ-P-5`), which carries
     `DomainEffectKey`, `EffectTransitionKey`, origin legal entity, stripping phase and normal/actual capacity hours.

~~~diff
--- a/planning/plan_parts/PG_lead.md
+++ b/planning/plan_parts/PG_lead.md
@@ -45,7 +45,7 @@
 | QP | the qualified person under S-K 1300 |
 | Depletion | cost recovery of the mineral property as tons are produced or sold (cost or statutory percentage method) |
 | ARO | asset retirement obligation: the present value of required reclamation |
-| Severance tax | a state tax on extracted or removed material; its trigger is typed (`SeveranceTrigger`) and differs by state (Minnesota: transport from site or sale, whichever first, [U] until the M0 tax-pack source check; ADJ-X7-3, §25) |
+| Severance tax | a state tax on extracted or removed material; its trigger is typed (`SeveranceTrigger`) and differs by state (Minnesota ordinary operator base under verified Minn. Stat. §298.75 subd. 2(a)/1(d): excavated quantity triggered at the first of removal from the extraction site, including contiguous operator stockpiling property, or sale, with a separate qualifying in-state stockpile branch; actual county imposition, importer/multimodal apportionment and production-pack freeze stay scoped/OPEN; ADJ-X7-3, §25.3) |
 | MSHA mine ID, controller | MSHA's identifier for a mine or portable operation and the entity recorded as controlling it |
 
 ### G.2 System vocabulary
@@ -60,22 +60,22 @@
 | Receipt | the record of one evaluation, signed by the sealer |
 | DecisionCard | one schema for a decision: options, minimax regret, flip margins, evidence and value of information, `WorldRef`, no-claim flags, authority reference |
 | Charter, Mandate, PlanOfRecord | the authority chain: who may decide what, delegated and attenuated, and the adopted plan |
-| Envelope, `next_actions` | the common response wrapper and the commands that lead from a result or refusal |
+| Envelope, `next_actions` | the common FMT-ENV-1 response wrapper (encoding exact `i128`/`u128` money and quantity components as canonical decimal strings, §12.4) and the scoped commands that lead from a result or refusal |
 | Refusal | a typed, coded outcome with an exit code, a bounded explanation, its visible scope and any permitted recovery (App. I); an exit-4 result can still carry admitted claims |
-| No-claim flags | zero-sized, always-false markers that a release can never assert: five permanent (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification) and one provisional pending counsel review (competition-law clearance; ADJ-P-10, OPEN-SURF-1) |
+| No-claim flags | zero-sized, always-false markers that a release can never assert: five permanent (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification) and one provisional pending M0 schema ratification (OPEN-SURF-1, §12.6) and M2 competition-law counsel review (competition-law clearance; ADJ-P-10, OPEN-PROG-1, §44.2) |
 | Tally | the custody and reconciliation subsystem |
 | Parcel | a support-typed quantity of material with its properties and their uncertainty |
 | T0 / T1 / T2 | plant fidelity tiers: regime-conditioned slates, paired at M0–M1 with H-B2-D empirical feasible sets (ADJ-X5-1) / unit models (Whiten crusher, screens), M2 by gated promotion / dynamic bins, ponds and outages, only where timing reverses a decision (ADJ-P-12) |
 | Monitor lane | a registered public forecast series scored as it resolves; it supports no operating-skill claim (ADJ-P-6) |
-| Qualified reach | which sources can lawfully and physically serve a demand cell with an approved product |
-| Support, Measurand | the typed spatial and temporal grain of a quantity, and its family (`World`, `Contract`, `Counterfactual`); together they bound which claims and conversions are admissible (§§8, 10) |
+| Qualified reach | which sources can lawfully and physically serve a demand cell with an approved product, witnessed by scoped lane certificates (`ScopedLaneCertificate`: `physical`, `legal`, `eligible`, `operable`) bound to operands and evidence cut (§10.4, §30) |
+| Support, Measurand | the typed spatial grain, temporal grain and counted population of a quantity, and its family (`World`, `Contract`, `Counterfactual`); additive rollups require disjoint counted populations or an explicit allocation (§§8, 10) |
 | EvidenceCut | the valid-time, first-availability and recorded-journal cutoffs, with a completeness witness, that a result was computed under; it prevents retrospective leakage (§9) |
 | KernelCtl | the deterministic control handle (domain time, calendar, keyed randomness, budget, tie-break) passed to pure domain kernels in place of `Cx` (§13, §35) |
 | DomainEffectKey | the stable business identity of one consumption of stock, slot or obligation across its authorized phases; admission keys on it (§33, ADJ-X8-1) |
 | EffectTransitionKey | the domain effect plus phase and authoritative event or revision identity, which fences each transition (§33) |
 | OccurrenceId | the exact identity of one request, used for retry and status lookup (§33) |
 | PreparedEffect | a preview of a proposed effect with its delta, basis and validity; only the authorized Sim route (`action simulate`) can commit one, and no route reaches a real actuator (§33) |
-| CustodyTransferEvent | the single B2 → B4 → B8 hand-off carrying wet tons, moisture and dry tons with lot and origin (§17, ADJ-X5-7) |
+| CustodyTransferEvent | the single B2 → B4 → B8 hand-off carrying `DomainEffectKey`, `EffectTransitionKey`, lot, origin legal entity, wet tons, moisture, reconciled dry tons, stripping phase and normal/actual capacity hours (§17.4, ADJ-X5-7, ADJ-P-5) |
 | SurveyPostingGate | the rule that a stockpile-survey discrepancy inside measurement noise cannot alter the financial books (§17, ADJ-X7-9) |
 | ApprovalRevision | an effective-dated revision of a DOT source approval, distinct from per-lot test results (§18) |
 | PostSlot | the fenced FA bridge slot that freezes payload bytes, idempotency key and the original grant tuple across retries (§39, ADJ-X7-1) |
~~~

### R3-agy_2-05 — Complete Appendix H.1 active registries and align `robot-docs verb` syntax with `§34.7`

Three seams separate `PH_lead.md` H.1 from `P01_lead.md`, `P5.md` and `P6B.md`:

1. **Four active registries are missing from H.1.** R2 (`R2-cod_4-06`) added `refusals.toml` and `action_classes.toml`
   from `P5.md:1128` (`§34.4`) but missed `forecast_lanes.toml` and `witness_policy.toml` on the very next line
   (`P5.md:1129`). In addition, `P6B.md:338, 501, 653` (`§38.4`, `§38.8`) persists `registries/m0_week1_mirror.toml`
   (`FMT-DATASRC-1`, resolved M0 Week-1 priority endpoint roster), and `P01_lead.md:456` (`§7.2`, Lesson L8) declares
   `power_register.toml` for per-gate `n_req`, MDE, `ρ`, tail and projected date (`§41.3`). Adding all four makes H.1
   a complete inventory of the plan's TOML registries.
2. **CLI route syntax (`L8`).** H.1 writes `` `fquarry robot-docs verb <command-path>` ``, omitting the variadic
   ellipsis in `P5.md:1189` (`§34.7`), which defines `` `fquarry robot-docs verb <command-path>...` `` for multi-token
   argv paths such as `fquarry robot-docs verb forecast lanes` and `fquarry robot-docs verb action prepare`.
3. **`refusals.toml` Format column (`L15`).** `FMT-ENV-1` (`P2.md` §12.4, `GEN_registers.md`) is the wire response
   envelope schema (`fquarry.envelope.v1`), not the TOML registry file schema; moving `FMT-ENV-1` to the *Generates or
   feeds* column (`wire refusals (FMT-ENV-1)`) and placing `—` in *Format* removes a type conflation.

~~~diff
--- a/planning/plan_parts/PH_lead.md
+++ b/planning/plan_parts/PH_lead.md
@@ -5,20 +5,24 @@
 Registries are versioned TOML files under `registries/`. They are the single source from which code, documentation and
 checks are generated. A registry change is a reviewed commit, and `xtask` regenerates everything derived from it
 byte-stably. Agents read the scoped contracts through the registered routes `fquarry robot-docs schemas`,
-`fquarry robot-docs verb <command-path>` and `fquarry robot-docs refusal <code>` (§34.7), and never edit registries.
-In this plan, the tables in H.2–H.5 and I.3 are generated from the part registers by
+`fquarry robot-docs verb <command-path>...` and `fquarry robot-docs refusal <code>` (§34.7), and never edit
+registries. In this plan, the tables in H.2–H.5 and I.3 are generated from the part registers by
 `planning/tools/assemble_plan.py`; `planning/plan_parts/GEN_registers.md` is the consolidated audit view.
 
 | Registry | Holds | Generates or feeds | Format | Defined in |
 |---|---|---|---|---|
 | `registries/verbs.toml` | every `fquarry <noun> <verb>`, flags, worlds, exit codes, refusal codes, `next_actions` templates | CLI verb table, robot-docs, MCP projection | FMT-VERBS-1 | §34 |
-| `registries/refusals.toml` | every typed refusal: code, kind, exit, retry class, remedy and docs | wire refusals, robot-docs, App. I | FMT-ENV-1 | §§12, 34 |
+| `registries/refusals.toml` | every typed refusal: code, kind, exit, retry class, remedy and docs | wire refusals (FMT-ENV-1), robot-docs, App. I | — | §§12, 34 |
 | `registries/action_classes.toml` | action classes and their capability and mandate bindings | admission, verb registry | — | §§33–34 |
+| `registries/forecast_lanes.toml` | registered public-release forecast lanes, targets, cutoffs and vintage rules | forecast intake, verb registry, monitor lanes | — | §§11, 34 |
+| `registries/witness_policy.toml` | witness-completeness and verification policy bindings per route | admission, verb registry, verifier checks | — | §34 |
 | `registries/sources.toml` | every public data source: URL, publisher, grain, cadence, licence tier and use terms | mirror schedule, licence lint, App. E | FMT-DATASRC-1 | §38 |
+| `registries/m0_week1_mirror.toml` | resolved M0 Week-1 priority mirror endpoint roster (one publisher, terms receipt, parser and cadence per ID) | Week-1 mirror schedule, MVC-0 corpus | FMT-DATASRC-1 | §38 |
 | `registries/dialects.toml` | per-source parse contracts: columns, units, basis, CRS, PII strip, structural subtotals | ingest adapters | FMT-DIALECT-1 | §38 |
 | `registries/scope.toml` | milestone-locked crate, module and verb allowlists | `xtask check-allowlist` (GATE-SCOPE-01) | — | §36 |
 | `registries/lifts.toml` | code lifted from sibling repositories, with source commit and licence | lift checks | — | §36 |
 | `registries/rider_dispositions.toml` | signed rider dispositions tied to the pinned LICENSE digest | GATE-LIC-01 | FMT-RIDER-1 | §38 |
+| `registries/power_register.toml` | per-gate sample size (`n_req`), MDE, `ρ`, registered tail and projected date (Lesson L8) | gate arithmetic and sizing checks | — | §§7.2, 41.3 |
 
 ### H.2 Formats
~~~

### R3-agy_2-06 — Restore omitted `§32` on exit-9 recovery and update `490–499`/`500–599` blocks in Appendix I

Two seams in `PI_lead.md` disagree with `P2.md`, `P5.md`, `P6A.md` and Appendix I's own generated catalogue (`I.3`):

1. **I.1 exit-9 owning sections (`L11`).** Line 11 states that the exit-9 remedy is the owning route's status query on
   `the original occurrence, request or FA slot (§§12, 33, 39)`. The three registered exit-9 codes in
   `GEN_registers.md` are `FQUARRY-REF-310` (`§33.7`, Sim commit `occurrence`), **`FQUARRY-REF-606` (`§32.7`,
   `P5.md:312, 1312`, gym confirmation `request`)** and `FQUARRY-REF-508` (`§39.6`, FA `slot`). `§32` was dropped
   during R2 integration even though `request` remained in the sentence. Restoring `(§§12, 32, 33, 39)` closes the gap
   while leaving the `never 1` guard wording untouched for `audit_surface.py`.
2. **I.2 block descriptions (`L28–29`).** Block `490–499` still reads `Part II no-claim wording guards`, contradicting
   `I.3` directly below where `FQUARRY-REF-491` (`§12.5`, `P2.md:839, 1137`) covers `"Invalid envelope, exact number,
   status or flag, exit 8"`. Similarly, block `500–599` reads `integration (FA bridge 501–529)`, omitting `530–534`
   (runtime `§35.6` and suite/scope `§36.6` refusals present in `I.3`) and the workers/oracles/MCP scope allocated by
   `PLAN_SPINE.md` §S10.

~~~diff
--- a/planning/plan_parts/PI_lead.md
+++ b/planning/plan_parts/PI_lead.md
@@ -8,7 +8,7 @@
 0 success, 2 usage or invalid input (e.g. FQUARRY-REF-501), 3 domain law, 4 degraded, 5 foundation I/O, 6 conflict
 or stale, 7 safety or authorization, 8 verification failure, 9 outcome unknown; never 1. An exit-4 result can still
 carry admitted claims, and an epistemic `Indeterminate` is exit 0 or 4. Exit 9 means a durable effect may exist: the
-remedy is the owning route's status query on the original occurrence, request or FA slot (§§12, 33, 39), never a
+remedy is the owning route's status query on the original occurrence, request or FA slot (§§12, 32, 33, 39), never a
 blind retry. Each suggested command is governed by the current verb registry, scope and receiving guard (§34). An
 agent that receives a refusal should never be able to get the same effect by rewording the request. BD-007 requires
 a fixture for every registered code and its exit.
@@ -25,8 +25,8 @@
 | 250–299 | data lane: licence, confidentiality, quarantine, mirrors (270 = circular validation) |
 | 300–399 | authority, mandate, worlds, admission, walls, separation of duties, release |
 | 400–489 | claim limits |
-| 490–499 | Part II no-claim wording guards |
-| 500–599 | integration (FA bridge 501–529) |
+| 490–499 | Part II no-claim wording guards (490) and envelope, exact-number, status and flag validation (491) |
+| 500–599 | integration: FA bridge (501–529), runtime and suite/scope (530–534), workers, oracles and MCP |
 | 600–699 | gym |
 | 700–799 | market wall and commercial (701 keeps its number) |
 | 800–899 | deposit, plant, product and quality |
~~~

### R3-agy_2-07 — Re-anchor J.4 NJ AG sources to `E791; R6a` and align J.2 Vulcan `KAT-AGG-14` with `§25.8` and `E468`

Two factual/citation discrepancies remain in `PJ_lead.md`:

1. **J.4 NJ AG v. CRH and Arcosa (`L74`).** The row reports `consent approved 2026-10-22` and `NJDOT-approved HMA in
   five counties; five HMA plants to be divested, acquirer TBD` citing `E1039; R8`. Checking `MOR_CASE.md:2380`
   (`E1039`) and `R8_us_industry_structure_geography_and_anchors.md:506` shows that **neither `E1039` nor `R8`
   contains the `2026-10-22` consent-approval date or the five-county NJDOT-approved HMA market** (`R8:506` lists only
   `filed 2026-10-20`, `Central New Jersey`, `Hot-mix asphalt`, and the five plant names). The actual sources for
   those facts are **`E791`** (`MOR_CASE.md:2118`, naming Mercer, Hunterdon, Somerset, Middlesex and Monmouth counties
   and NJDOT-approved HMA) and **`R6a`** (`planning/research/R6a_us_federal_public_data.md:541`,
   `approved 2026-10-22`, `acquirer TBD`). Citing `E791, E1039; R6a, R8` (and listing the five named counties) makes
   every claim in the row traceable to its real source.
2. **J.2 Vulcan shipments and `KAT-AGG-14` interval (`L28, L30`).** Line 28 cites only `E994, E1002` for 2025
   shipments (`226.8 Mst`), where `E1002` is a derived freight-revenue row rather than the primary 10-K shipment and
   freight-adjusted revenue row **`E468`** (`$4,985.4M; $21.98/t on 226.8M t`). On line 30, `PJ_lead.md` quotes only
   the fixed-numerator interval `(226.764, 226.781] Mst` (`4985.4 / 21.985 = 226.763703`, `2568.3 / 11.325 =
   226.781457`) and notes that deployment carries numerator rounding, without quoting `§25.8`'s numerator-rounded band
   `226.761428–226.785872 Mst` (`(4985.4 − 0.05) / 21.985 = 226.761428`, `(2568.3 + 0.05) / 11.325 = 226.785872`,
   `P3C.md:760`) or citing `E468`. Adding `E468` and both bounds eliminates any apparent mismatch between Appendix J
   and `§25.8`.

~~~diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -25,9 +25,9 @@
 
 | Company | Anchor | Metric basis | E |
 |---|---|---|---|
-| Vulcan Materials | 2025 production 227.7 Mst; shipments 226.8 Mst | short tons, aggregates segment | E994, E1002 |
+| Vulcan Materials | 2025 production 227.7 Mst; shipments 226.8 Mst | short tons, aggregates segment | E468, E994, E1002 |
 | | freight-adjusted ASP 2025 $21.98/st (2024 $21.08; 2023 $19.02); Q3-2026 $22.84/st | freight-adjusted (excludes freight and delivery revenue) | E1000, E1004 |
-| | cash gross profit 2025 $11.33/st ($2,568.3M; rounded inputs give $11.32/st, so unrounded tons lie in (226.764, 226.781] Mst under KAT-AGG-14's joint constraints with the printed numerators fixed, a consistency witness, not a measured tonnage); GAAP gross profit 2025 $8.66/st; Q3-2026 cash GP $11.95/st, GAAP GP $9.46/st | cash GP vs GAAP GP are distinct series (FY2023 cash GP was also $9.46/st); deployment carries each numerator's rounding interval | E470, E471, E1001, E1005, E022 ✓, C059 |
+| | cash gross profit 2025 $11.33/st ($2,568.3M; rounded inputs give $11.32/st, so unrounded tons lie in (226.764, 226.781] Mst under KAT-AGG-14 with printed numerators fixed, widening to 226.761428–226.785872 Mst at ±$0.05M numerator and ±$0.005/st per-ton rounding in §25.8 — a consistency witness, not a measured tonnage); GAAP gross profit 2025 $8.66/st; Q3-2026 cash GP $11.95/st, GAAP GP $9.46/st | cash GP vs GAAP GP are distinct series (FY2023 cash GP was also $9.46/st); deployment carries each numerator's rounding interval | E468, E470, E471, E1001, E1005, E022 ✓, C059 |
 | | Q3-2026 freight-adjusted cash cost $10.89/st (+7 %, +3 % ex-diesel) | per shipped ton | E1006 |
 | | 2025 freight and delivery revenue: Aggregates segment $1,215.2M (= $5.36/st); consolidated $1,008.3M (= $4.45/st) | DERIVATION on 226.8 Mst; the segment figure includes intersegment and remote-site freight eliminated in consolidation | E467, E469, E1002 |
 | | ~80 % truck direct, ~15 % via rail/water yards, < 5 % direct rail/water | shipment mode share | E996 |
@@ -71,7 +71,7 @@
 | DOJ 2026 Taiheiyo (CalPortland) / Vulcan | San Diego ready-mix: delivery window ≈ 90 minutes, often ≈ 30 minutes of driving; three plants → Holliday Rock | E1037, E1038 |
 | DOJ 2026 CRH (APAC-TN) / Standard | Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | E1036 |
 | FTC CRH / Ash Grove | Omaha S&G → Martin Marietta; Johnson County KS quarries → Summit (now QUIKRETE) | E1040, E774 |
-| NJ AG v. CRH and Arcosa (D.N.J. 2:26-cv-13625, filed 2026-10-20, consent approved 2026-10-22) | NJDOT-approved HMA in five counties; five HMA plants to be divested, acquirer TBD (no completed transfer on record) | E1039; R8 |
+| NJ AG v. CRH and Arcosa (D.N.J. 2:26-cv-13625, filed 2026-10-20, consent approved 2026-10-22) | NJDOT-approved HMA in five counties (Mercer, Hunterdon, Somerset, Middlesex, Monmouth); five HMA plants to be divested, acquirer TBD (no completed transfer on record) | E791, E1039; R6a, R8 |
 
 These are dated scenario fixtures and boundary tests for qualified reach (§30), never statements about current
 market power (P04-C02). Before §26 models a remedy as an ownership or capacity change, verify the entry, the closing
~~~

## Rulings challenged

None. All twelve `ADJ-P-1…12` program rulings and all three `ADJ-R1-1…3` round-1 rulings are consistent with the
primary evidence; `R3-agy_2-01` fixes only `PA_lead.md`'s index pointer for `ADJ-P-11`, not the ruling itself.

## Checked and fine

Verified in full and found accurate across all seven appendices: all 37 Brenner hypothesis rows (`15 KILL`, `12
DOWNGRADE`, `10 SURVIVE (amended)`), bead IDs (`bb-***`) and `ADJ-*` ruling symmetries against `ADJ_lead_X1-X8.md` and
`planning/brenner/.beads/issues.jsonl`; `PB_lead.md`'s 15 `IW-01…15` rows and remaining Ideas 16–30 milestone/WP
mappings (`WP-06`, `WP-22`, `WP-25`, `WP-26`, `WP-28`, `GATE-BLAST-01`, `GATE-DEC-01`, `GATE-MAINT-01/02`,
`GATE-PLANT-03`, `PX-AGG-21` from M1 in `GATE-GYM-03`); `PC_lead.md`'s C.1 ledger totals (`163` claims: `101 VERIFIED,
53 PARTIALLY_SUPPORTED, 7 HYPOTHESIS, 1 REJECTED, 1 NON_MATERIAL`; `63/37/30/14/13/4/2` types), every remaining `C###`
status across C.3–C.6, and all recomputed arithmetic (`$11.50/st`, `$23.0M/yr`, 10 % annuities `6.14/8.51/9.43`,
`12.80/48.36` → `13/49` days, `51.23 %`, `13.91 %`, MIS `172/168/152` and `21.6/6.8/2.2`, `C042` `+$3.19M` / `$10.21M`
/ `$9.57M`, `C122` `+$4,000`); `PH_lead.md` H.2–H.5 and `PI_lead.md` I.3 generator markers (`FMT`, `UA`, `INV`,
`GUARDS`, `REFUSALS` — all 112 refusal codes map inside I.2's block ranges); and `PJ_lead.md`'s remaining J.1–J.5
`E###` citations, Verification Ledger `✓` ticks (`E023 ✓` carries `24.43 %` and `49.15 %` in the VL), unit conversions
(`1 mt = 1.10231 st`; MIS stone `$18.18/mt` / `$16.49/st`, S&G `$14.19/mt` / `$12.88/st`), S&G gap (`53 Mmt`,
`6.1 %`), Vulcan freight (`$5.36/st` seg, `$4.45/st` cons), Arcosa (`29.9 + 3.4 = 33.3 Mst`), haul rates (`$0.187` /
`$0.148` / `$0.208/st-mi`), MSHA counts (`4,334 + 6,029 = 10,363`), PA ratios (`6.8×` / `7.5×`) and zero broken `§N.M`
section refs or unregistered plan IDs across `PA_lead.md`–`PJ_lead.md`.
