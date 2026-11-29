# Round 2 integration log · agy_2 · P3B

Integrated `planning/review/R2_cod_1_on_P3B.md` (8 changes) into `planning/plan_parts/P3B.md`. All arithmetic
was independently recomputed with `python3 -I`, `30 CFR §56.14105` was verified against eCFR, all stage claims
were verified against `planning/plan_parts/P8_lead.md` §45.3–§47 and `ADJ-R1-1..3`, and `gen_registers.py` +
`assemble_plan.py --check` ran clean (`problems=0`, `0` lines `> 118` cols in `P3B.md`).

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R2-cod_1-01 | agree | Added `WorkCompleted(WorkCompletionRef)` to `AssetEvent` (§19.4), added the `30 CFR §56.14105` repair/test-release contract (eCFR-verified), added the open-hold repair + restart + zero-production test-window control to `GATE-MAINT-01` (§19.8), updated `KILL-MAINT-PROMOTE` for M1 hold-on-failure vs M2 T0 fallback (`ADJ-R1-2/3`), and synced `KILL-MAINT-PROMOTE` in `PART-REGISTERS`. |
| R2-cod_1-02 | agree | Added `itinerary: DatedTraversalWitnessRef` and `lot_qualification: Option<QualificationReceiptRef>` to `RoadRouteAssessment` (§20.4), tightened timed/turn-dependent routing, straddling-window and cache-key rules (§20.4), and added the 08:00→08:25-after-08:20-closure itinerary control to M1 `GATE-HAUL-01` (§20.8) while keeping `ADJ-R1-1` intact. |
| R2-cod_1-03 | agree | Defined restricted time to service `min(T, H)` on the full offered roster in §20.4 and updated `GATE-DISP-02` (§20.8) with the verified 100-offer `H = 1,020 min` falsifier (baseline `20.00 min` vs dropping policy `20.10 min`, exposing the `10.00 min` completed-only illusion). |
| R2-cod_1-04 | agree | Bound shared buyer credit exposure into the §33 company cell across `commitment → shipped-unbilled → open receivable → discharge` (§21.4), added `FQUARRY-REF-304` (`Shared buyer cap exhausted (§33)`, matching §§19.6/20.6/22.6 formatting) to §21.6, and added the verified `$100` cap / `$30` opening / two `$60` firm-release control (`$90` closing, `$150` joint blocked) to M1 `GATE-MKT-01` (§21.8). |
| R2-cod_1-05 | agree | Added independent-roster maturity cut, common-outcome paired Brier extrema over missing outcomes, directional-claim suppression when intervals span zero, and the verified two-case `.90` vs `.50` control (`−0.24` resolved-only, `[−0.24, +0.16]` full-roster) to M2 monitor `GATE-MKT-02` (§21.8). |
| R2-cod_1-06 | agree | Added ordered unload/reclaim bin peak-occupancy enforcement and held-lot/bulk-density rules to §22.4 and replaced the M2 `GATE-LOGI-01` 80-car train fixture (§22.8) with the verified two-wave `4,000 + 4,000 dry st` vs `7,000-dry-st` bin peak-breach (`+1,000` peak vs `7,000` closing) and inter-wave reclaim controls. |
| R2-cod_1-07 | agree | Fixed `INV-LOGI-3` (§22.5) so §22 stages custody-linked §25 economic effects reconciled in the M2 Sim fold as `NotBookedInFA` (with §39 governing posted books), and added the verified `$12 + $2` inbound-freight M2 transfer control (`$840` COGS, `$560` retained stock, `$200` carrier cash at settlement, invariant across `$15` vs `$25` internal markup) to `GATE-LOGI-01` (§22.8). |
| R2-cod_1-08 | agree | Added `objective_scope: AllocationObjectiveRef` to `AllocationReceipt` (§22.4), bound continuous/discrete gap bounds `L` and `U_int − L` to identical service/candidate scope with §30 `G-TWIN-3` exclusion proofs (§22.4), and added the verified two-lane `$5/st` (`$500`) vs `$8/st` (`$800`) subset-bound falsifier to M2 `GATE-LOGI-02` (§22.8). |

## Assessment

- **Wholeheartedly agree with (`R2-cod_1-01` through `R2-cod_1-08`):** Every one of the eight changes caught a
  real correctness or cross-subsystem seam gap, backed by clean counterexamples whose arithmetic verified
  exactly in `python3 -I` (`20.00` vs `20.10 min`; `$30 + $60 = $90 ≤ $100` vs `$150`; `−0.24` vs
  `[−0.24, +0.16]`; `8,000` peak vs `7,000` closing; `$840 + $560 = $1,400` and `$200` carrier cash; `$500`
  vs `$800`). `R2-cod_1-01` (`30 CFR §56.14105` repair/test/release separation + M1/M2 `KILL-MAINT-PROMOTE`
  fix), `R2-cod_1-02` (dated itinerary witnesses and route cache keys), `R2-cod_1-04` (joint §33 credit
  debited across the full release-to-settlement lifecycle), and `R2-cod_1-07` (`NotBookedInFA` Sim fold for
  M2 FA-2 internal transfers) closed genuine structural gaps cleanly within existing work packages.
- **Somewhat agree with:** None. (Minor integration normalizations: synced `KILL-MAINT-PROMOTE` in
  `P3B` `PART-REGISTERS` to match §19.8, placed `(§33)` in the trigger column of §21.6's `FQUARRY-REF-304`
  row to match §§19.6/20.6/22.6, and adapted around the inner code fence in `R2-cod_1-02`'s diff.)
- **Disagree with:** None.

## P8 rows requested

None. All 10 `P3B` gates (`GATE-MAINT-01/02`, `GATE-HAUL-01`, `GATE-DISP-01/02`, `GATE-WALL-01`,
`GATE-MKT-01/02`, `GATE-LOGI-01/02`) agree with their 16 existing stage rows in `planning/plan_parts/P8_lead.md`
§45.3 in milestone, class (`exit`, `capability`, `monitor`), WP, BD, and kill rule:

- `R2-cod_1-01` fits M1 `exit` `GATE-MAINT-01` (`WP-14 / BD-033`, `KILL-MAINT-PROMOTE`) and M2 `capability`
  `GATE-MAINT-02` (`WP-21 / BD-045`, `KILL-MAINT-PROMOTE`), reconciling `KILL-MAINT-PROMOTE` across both rows.
- `R2-cod_1-02` fits M1 `exit` `GATE-HAUL-01` (`WP-15 / BD-034`, `KILL-HAUL-LEGAL`).
- `R2-cod_1-03` fits M1 `capability` `GATE-DISP-02` (`WP-15 / BD-035`, `KILL-DISP-SERVICE`).
- `R2-cod_1-04` fits M1 `capability` `GATE-MKT-01` (`WP-15 / BD-035`, `KILL-MKT-RESPONSE`).
- `R2-cod_1-05` fits M2 `monitor` `GATE-MKT-02` (`WP-21 / BD-045`, `KILL-MKT-8Q`).
- `R2-cod_1-06` and `R2-cod_1-07` fit M2 `capability` `GATE-LOGI-01` (`WP-21 / BD-045`, `KILL-LOGI-FIRM`;
  `WP-21` in §46.2 already specifies simulated settlement and elimination of internal transfers at M2).
- `R2-cod_1-08` fits M2 `capability` `GATE-LOGI-02` (`WP-21 / BD-045`, `KILL-LOGI-SOLVER`) without altering
  M0's 12/12 `WP-10 / BD-021` oracle denominator.

## Seams forwarded

- **To `P3A` (§18.4):** Define `pub struct QualificationReceipt` (and its reference ID `QualificationReceiptRef`)
  in `fquarry-core::contract` (§18.4 currently names `QualificationReceipt` in `QualificationService::evaluate_use`
  and `INV-QUAL-1` without a struct definition; `P3B` §20.4 `RoadRouteAssessment::lot_qualification` from
  `R2-cod_1-02` and `P4` §30.4 `QualifiedLotUseWitness::qualification` both consume it).
- **To `P3A` (§17.4–§17.5):** Ensure `CustodyProjectionId` / `MaterialParcel` exposes ordered intra-window
  unload/reclaim sequencing and held-lot occupancy alongside compatible bulk-density evidence so `P3B` §22.4
  (`R2-cod_1-06`) can enforce terminal bin peak-occupancy caps without window-closing blind spots.
- **To `P3C` (§23.1, §23.3):** Add `30 CFR §56.14105` (surface MNM repair lockout and narrowly scoped
  motion-required adjustment/testing protection) to the §23 Surface MNM safety pack and `ObligationCase`
  return-to-service predicates referenced by `P3B` §19.4 (`R2-cod_1-01`).
- **To `P3C` (§25.4, §25.8):**
  1. Align §25.4 (`Contract, cutoff and credit`) with `P3B` §21.4 (`R2-cod_1-04`) so the release-and-slice
     exposure lineage transitions cleanly across `commitment → shipped-unbilled → open receivable → discharge`
     (accounted payment, approved credit, or cancellation) without double-counting or premature credit release.
  2. Confirm the §25 M2 Sim fold (`NotBookedInFA`) consumes `P3B` §22.5/§22.8's custody-linked FA-2 internal-
     transfer event roster (eligible inbound freight `$2/st`, paired internal receivable/payable elimination,
     `$840` consolidated COGS, `$560` retained stock, and separate `$200` carrier cash settlement) at `WP-21`
     using `KAT-AGG-11`'s lot-following invariant without depending on M4 `GATE-FA-01` (`R2-cod_1-07`).
- **To `P4` (§30.4, §30.5):**
  1. Extend `LaneAssessment` (§30.4) to carry dated per-leg traversal and handoff witnesses (including
     straddling-window restriction handling) matching `P3B` §20.4 `RoadRouteAssessment::itinerary` (`R2-cod_1-02`).
  2. Extend `INV-TWIN-7` (§30.5) so yard stock/in-transit reconciliation respects ordered intra-window bin
     peak-occupancy caps (`R2-cod_1-06`).
  3. Add an explicit `AllocationObjectiveRef` / full-scope service-and-candidate scope binding to
     `BalanceReceipt` (§30.4) matching `P3B` §22.4 `AllocationReceipt::objective_scope`, preventing subset-graph
     lower bounds from certifying whole-metro optimality (`R2-cod_1-08`).

## Verification

- `python3 -I` recomputed every numeric control in `R2_cod_1_on_P3B.md` (FHWA `(3, 9) 42,750 → 42,500 lb` and
  `(4, 20) 55,333⅓ → 55,500 lb`; `20.00` vs `20.10 min` restricted mean; `$30 + $60 = $90` vs `$150`;
  `−0.24` vs `[−0.24, +0.16]` Brier bounds; `8,000` peak vs `7,000` closing; `$840 / $560 / $200` transfer
  consolidation; `$500` vs `$800` allocation scope).
- `python3 -I planning/tools/gen_registers.py planning/plan_parts` → `parts=19 ids=740 problems=0`.
- `python3 -I planning/tools/assemble_plan.py --check` → `sections=48 appendices=10 missing=[] missing_app=[]`.
- Line-length check on `planning/plan_parts/P3B.md`: `1,392` lines, `0` lines `> 118` columns.
