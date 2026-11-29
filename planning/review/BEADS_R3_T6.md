# Bead polish R3, batch T6: the M2–M4 epics and their provisional children

Agent R3-T6. The batch has 28 beads: BD-045, BD-045.01–.10, BD-046, BD-046.01–.09, BD-047, BD-047.01–.06. Plan:
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`, sha256 prefix `7a189aec8b13b241`.

**Method.** I dumped every bead with `br show`, edited copies in the scratch directory and applied them with
`br update --description-file` / `--acceptance-criteria`. BD-045.06's new item went in with `--add-acceptance`. I then
dumped every bead again and compared all 56 fields with the edited copies: 0 mismatches.

**What did not change.**
- Statuses: 25 children `deferred`, 3 epics `open`. No bead was split, closed, reopened or deleted.
- Dependencies: one edge was added. `br dep cycles` before and after reports no cycles. Every `## Depends on` list
  matches the br dependencies.

**Checks.** Against the current plan:
- Every blockquote line matches the plan text.
- Every child's 5-column stage row matches its 7-column §45.3 row.
- No generated quote line is missing, apart from the known generator artefacts noted under Cross-batch notes.

**Cold-start reading.** The children are split at the end of the previous milestone, so for each child I asked
whether the lead who splits it could do so from the bead alone. Each child carries:
- its §45.3 rows;
- the verbatim gate and kill text;
- a "Set at the split" list, separate from the numbers the plan fixes;
- one `## Ownership` section.

Three "Set at the split" items read receipts that are produced only during the milestone being split. They are fixed
below (BD-045.08, BD-046.05, BD-047.04).

## Edge added

| from | to | plan text that justifies it |
|---|---|---|
| BD-045.03 (fq-bp5) | BD-063 (fq-itg) | §46.2 row WP-22 (plan line 14599), "WP depends on" column: "WP-17, WP-19, WP-28". BD-063 is WP-19's cockpit v0 bead and creates `QueryReadStamp`, which every MCP reply of BD-045.03 carries (INV-SURF-13). No path from BD-044 reaches BD-063. BD-063 depends only on BD-024, BD-041 and BD-059, so the edge cannot close a cycle; `br dep cycles` confirms. |

## Per-bead table

| bead | changes | one line | severity |
|---|---|---|---|
| BD-045 | outline / self-containment | Added `## Ownership`. Creates: the split record, the §45.4 M2 decision record (OPEN-PROG-1 with the GATE-WALL-01 receipt, or Sim-only pricing under KILL-PROG-WALL), the tracked WP-31 disposition, the milestone receipt and the §6.6 report; issues no stage receipt. Consumes: the M1 dispositions, BD-022, the collector receipts, BD-068.01 and BD-017, each with its path. Step 4 gains the §46.3 rule: a rejected collector receipt holds the exit and the collection reruns on the same cut. | minor |
| BD-045.01 | correctness / self-containment / tests | Folded the I8 section and `Ownership (R2)` into the outline and Ownership. `AllocationObjectiveRef` and the networkx `LiftRecord` are created here; `AllocationReceipt` is BD-045.02's (§30.4). Step 4 uses BD-051.02's §31.4 types, moved unchanged. Added the BD-026 and BD-024.01 paths. The AC now separates fixtures created here (-452..-455) from reruns (-456..-458, -270) and tests that `objective_scope` binds `AllocationObjectiveRef`. | major |
| BD-045.02 | correctness / self-containment / tests | Folded the I8 section and Ownership. This bead owns `AllocationReceipt` and `CommercialSettlementFacts` (DESIGN); the fence audit is BD-035.02's (§34.7, §21.6). The T1 "Set at the split" item used to read a BD-045.04 disposition that cannot exist at the M2 split. It now adds the edge BD-045.02 → BD-045.04 only if a T1 feature is admitted, otherwise the recipe is T0 only (§46.2 WP-21). Updated the §32.9 quote. The AC separates created fixtures from reruns and adds two unit tests. | major |
| BD-045.03 | deps / correctness / tests | Added the edge to BD-063 (above). Folded I8 and Ownership: `WorldRef` is BD-004's, re-exported by BD-006, and BD-024.01's `tests/conformance/js/` harness is extended with the MCP routes. The §34.8 quote now splits M0 from M1. The AC separates created fixtures from reruns and adds a `WorldRef` single-definition test. | major |
| BD-045.04 | correctness / tests | Folded I8: the §16.8 Whiten bypass-closure recheck now runs here under GATE-PLANT-03 M2, against BD-021.05's expected values. The KA-AGG-14 quote is current. Added the BD-021.05 path, and e2e step 2 now runs the recheck. | major |
| BD-045.05 | correctness / tests | Folded I8 and Ownership. This bead builds `CompanyDecisionService`, the `ReoptMode` dispatch and `PlanLineAssessment`. It serves, never redefines, the BD-006, BD-040 and BD-036 types and BD-009's `ReadCutEvidence`. Updated the §34.8 quote. The AC marks the reruns of BD-049.01 and BD-051.02 fixtures and adds a no-second-definition test. | major |
| BD-045.06 | self-containment / tests | Added the missing §25 side of its own rows GATE-MKT-03 and GATE-PROC-01: the §25.8 TARGET and the §25.4 `LiquidityCommitmentLedger` are quoted verbatim, with a new outline step 4. The ledger owner is DESIGN (the plan assigns the §25 side to `WP-33 / BD-045`); its module is set at the split. New AC item: the discounting fixture, $90,781.91 PV, $5,781.91 net, $10,000.00 COD (arithmetic rechecked), with its negative controls. Ownership renamed. | major |
| BD-045.07 | outline | Ownership heading folded into one current section. No other change needed. | minor |
| BD-045.08 | split / tests | "Set at the split" chose episodes from M2 receipts that do not exist at the M2 split. Now all eleven M2 episodes are frozen, and a missing prerequisite records `Pending` ("Missing episode evidence is Pending", §45.3). The AC marks -603/-604/-608 as reruns of BD-037.01 and BD-038 fixtures. Ownership renamed. | major |
| BD-045.09 | outline | Ownership renamed. The "(R2 rule)" note is replaced by its §46.3 anchor. | minor |
| BD-045.10 | correctness / outline | Updated the §41.2 GATE-VERIFY-02 quote to the current milestone-scoped lint text. Step 4 states the closure: the collector closes on its own signed receipt, the epic's assembly check is the independent check (§41.2 excludes a collector's outputs from its own roster), and a rejection reruns on the same cut. Ownership renamed. | minor |
| BD-046 | correctness / outline / self-containment | The WP-25 line now matches §46.2 (adds WP-21). Added `## Ownership` (split record, §45.4 M3 decision record, milestone receipt; consumes, each with its path) and the §46.3 rerun rule. | minor |
| BD-046.01 | tests | Ownership renamed. The AC marks -456..-458 as BD-051.02's fixtures, rerun on the M3 comparison path. | minor |
| BD-046.02 | correctness / self-containment / tests | Folded the I8 section and the "R2 edge", "R2 correction" and "PLAN-DEFECT R2-6-2" notes. The BD-045.02 edge now cites §46.2 WP-25 directly. The BD-024.01 signed-byte fixtures moved into outline step 5 and the AC. Uses now names every refusal owner with its path: -117 BD-031, -832 BD-045.02, -305 BD-049.03, -307 BD-049.01, -802 BD-030.01. The AC says none of these fixtures is created here. | major |
| BD-046.03 | correctness / tests | Ownership renamed. "See the R2-6 log" is replaced by the current fact: BD-042.02 registers all four `acct` verbs, and BD-062 adds the §25.7 oracle behaviour without registering them again. The AC names each fixture's owner. | minor |
| BD-046.04 | tests | Ownership renamed. -460/-461 are BD-045.07's fixtures and -307 is BD-049.01's; the path is added. | minor |
| BD-046.05 | split / tests | "Set at the split" read the M3 WP-25 and WP-34 receipts at the M3 split. Now it reads the BD-045.08 receipt and the M2 WP-34 disposition; a missing M3 receipt records `Pending`, and no episode leaves the twelve-episode roster. The AC marks the BD-037.01 and BD-038 reruns. | major |
| BD-046.06 | tests | Ownership renamed. -115 is BD-027.01's fixture; the path is added. | minor |
| BD-046.07 | correctness / tests | Uses said `LocalModelWorkerSpec` and -535 came from BD-011, but BD-011 states both are out of its scope ("an M3/M4 GATE-GYM-08 concern", §35.7). This bead now creates them (DESIGN) on BD-011's runtime worker region, with the §35.4 broker confinement. Added the -269 path (BD-019.01). The AC names each fixture's owner. | major |
| BD-046.08 | outline | Ownership renamed. | minor |
| BD-046.09 | correctness / outline | Updated the §41.2 quote, renamed Ownership, and added the closure and rerun rule (as in BD-045.10). | minor |
| BD-047 | correctness / self-containment / outline | Quoted KILL-PROG-STUDY (§42.2) under the M4 decision point, since this decision runs its check. Removed "added to the plan in I7". Added `## Ownership` and the §46.3 rerun rule. | minor |
| BD-047.01 | tests | Ownership and "Read next" renamed. The AC marks -501..-508 as reruns of BD-042.02's native FA fixtures; -440/-462 are created here. | minor |
| BD-047.02 | tests | Ownership renamed. -877 is BD-046.06's fixture and -115 is BD-027.01's; paths are added. | minor |
| BD-047.03 | correctness / tests | Ownership and "Read next" renamed. Uses listed -603..608, while the AC tests -601/-602/-269/-535/-609. Each owner is now named: BD-046.07, BD-019.01 and BD-037.01. -610 is created here. | minor |
| BD-047.04 | split / tests | "Set at the split" read WP-27 receipts, which are produced during M4. It now reads the WP-25 and WP-33 receipts and the WP-27 scope the split registers; BD-047.01's cash and reserve receipts are read when GATE-CAP-03 runs (§46.2 WP-38). The -834 topology fixture and -835 are created here; -440 is BD-047.01's and -117 is BD-031's. | major |
| BD-047.05 | outline | Ownership renamed. | minor |
| BD-047.06 | correctness / outline | Updated the §41.2 quote, renamed Ownership, and added the closure and rerun rule (as in BD-045.10). | minor |

**History sections folded (31).**
- Six `## Plan updates from the R2 integration (I8, …)` sections: BD-045.01–.05 and BD-046.02.
- 25 `## Ownership (R2)` sections, each now `## Ownership`, opening "Each artifact has one creating bead."
- The provenance notes were removed: "R2 edge", "R2 correction", "PLAN-DEFECT R2-6-2", "see the R2-6 log",
  "(R2 rule)", "added to the plan in I7", and the "Read next … Ownership (R2)" lines.
- Plan anchors were kept.

## PLAN-DEFECT

1. **Minor: §41.2 GATE-VERIFY-02 *Why* fixes the M3 and M4 designs at the M2 split.**
   - **Evidence.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:13840–13841`
     (`planning/plan_parts/P7_lead.md:303–304`) says: "*Why:* M1 producers register their rosters during M1, and the
     M2–M4 designs are fixed only at the M2 split (§46.3), so an M0 lint cannot require them."
   - **Conflict.** §47 (plan line 14775) says: "Each M2–M4 epic is split at the end of the previous milestone".
     So the M3 designs are fixed at the M3 split (end of M2), and the M4 designs at the M4 split (end of M3).
   - **Proposed fix.** "…and the M2–M4 designs are fixed only at their own milestone splits (M2 at the end of M1, M3
     at the end of M2, M4 at the end of M3; §46.3, §47), so an M0 lint cannot require them."
   - **Beads.** BD-045.10, BD-046.09 and BD-047.06 quote the current text verbatim. Their outlines and "Set at the
     split" items already state the per-split timing, so none of them changes when the plan is fixed.

## Cross-batch notes

1. **BD-035.02:** please confirm whether the cash-branch controls of KA-AGG-24 need §21.4
   `CommercialSettlementFacts` at M1.
   - BD-035.02 is the only M1 bead to check; no other bead mentions the type.
   - If they do, BD-035.02 should create the type, and BD-045.02's Creates entry (DESIGN) becomes a Uses entry.
2. **BD-011:** it says local model workers (`LocalModelWorkerSpec`, FQUARRY-REF-535) are out of its scope.
   - BD-046.07 now creates them (DESIGN).
   - If the lead would rather `fquarry-runtime` (BD-011) hold the type, move it there and turn BD-046.07's entry into
     a Uses entry.
3. **BD-031:** it lists FQUARRY-REF-835 among its refusal codes but has no route that emits it.
   - BD-047.04 now creates the -835 trigger fixture with `fquarry-plant::circular`.
   - Please make sure BD-031 does not also claim the fixture.
4. **Generator header:** every bead says "generated from plan sha256 `1a73b10584a079dd`", but the current plan is
   `7a189aec8b13b241`.
   - I left the header alone because it is a workspace-wide convention.
   - The lead should refresh it, or drop it, the same way in every bead.
5. **`planning/tools/plan_to_beads.py`, `WPDEPS["WP-25"]`:** it still lacks WP-21 (already logged in I8).
6. **`planning/tools/plan_to_beads.py`, WP-22 → WP-19:** it does not induce this dependency to BD-063.
   - The edge now exists in br.
   - If the generator is rerun, the edge needs to be induced there too, or it will be lost.
7. **Stale quotes in other batches:** four quote passages fixed here probably recur in other batches' beads. These
   are any bead that quotes GATE-GYM-03 (§32.9), GATE-SURF-01/02 (§34.8), GATE-VERIFY-02 (§41.2) or KA-AGG-14 (§16.8).
   - §32.9: the from-M1 applicability DESIGN sentence.
   - §34.8: the M0/M1 split of `action simulate`.
   - §41.2: the milestone-scoped lint.
   - KA-AGG-14: the recheck now runs under GATE-PLANT-03 M2.
8. **Generator artefacts:** gencheck flags lines that the generator itself gets wrong; the polished beads hold the
   correct text. They are:
   - a GATE-AUTH-05 TARGET block extracted under KILL-FIELD-1 (BD-045.07, BD-046.03, BD-046.04);
   - the "Defined by a row of the §34.8 table" pointer lines (BD-045.03, BD-046.02).

BEADS R3 T6 DONE beads=28 changed=28 split_children=0 edges_added=1 edges_removed=0 plan_defects=1 history_sections_folded=31
