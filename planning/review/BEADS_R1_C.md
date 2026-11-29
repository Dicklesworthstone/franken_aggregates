# Bead polish R1, batch C: M1 physical and operational chain

Agent R1-C (lead) with seven forks, one per plan-section group. Every change was made with `br`. The working files
are in the R1-C scratch directory (`polish/r1_C/`); they hold the original, pre-edit and applied bodies.
`br dep cycles` reports no cycles after every edge change.

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-026 (fq-tl7) | correctness / self-containment / outline / tests | Completed the truncated §37.1 quote. Added the `fquarry-materials::aggdb` scope, the lift registry and `xtask matdb-pack`, verbatim FMT-AGGDB-1 / `AggdbBundleManifest` / `CatalogClaimIdentity` / `LiftRecord` / `AggdbReadReceipt`, a refusal table (872/873/204/210/116/267/259), at-pin fixtures, a 12-step outline, 12 negatives with exit codes, the family-roster 100 % rule and e2e steps. The upstream record is kept separate. | major |
| BD-027 (fq-ns8) | correctness / self-containment / outline / split / deps / tests | Now the integration bead for capability-to-release conversion and the M1 GATE-QUAL-01 stage (items 3–4). Completed the truncated KA-AGG-19 and §18.1 quotes. Exact KA-AGG-19 values (hours 5/6/7/8, 100 dry st, one reservation on retry), shipment-cut negatives, refusals 874/875/870/871. | major |
| BD-027.01 (fq-f7q) | new child | `methods`, `blend`, `specs`: `MixtureLaw`, precision packs, three-valued `SpecCheck`. Reproduces GATE-QUAL-01 item 1 (14.0 %, 4 %, 18.33 %, G_sb,SSD 2.7246 vs G_sb,OD 2.6765) with negatives 115/116/871. | major |
| BD-027.02 (fq-o2u) | new child | `ApprovalRevision` state machine and `evaluate_use` on CAS-pinned DOT bytes: PS-B-344 LA 12 ≤ 30 and Deg 81 ≥ 30; TxDOT 57/50/54 and 64 of 65; `0050317/018` flags; negatives 870/871/872/116/204/210. Lead added the `DepositDomainId` placement note. | major |
| BD-028 (fq-517) | self-containment / outline / deps / tests | Added scope (crate `fquarry-tally` and module `custody`), the verbatim §17.4 types, the ADR-TALLY-01 / ADJ-E1-07 / §33.5 key-derivation text, INV-TALLY-1/2/5 and G-TALLY-4. Owns `ReclaimableInventoryView` and KA-AGG-18. The lead added ownership of `MaterialStateDescriptor` and `StrippingPhaseTag` in `fquarry-core::contract`, quoted verbatim. Specific unit, property, known-answer and negative tests and e2e steps (35 + 25 dry st partials, replay rejected). | major |
| BD-029 (fq-sz0) | correctness / self-containment / outline / deps / tests | The KILL-TALLY-COV quote was a truncated copy of GATE-TALLY-01; both are replaced with the full plan text. Added recon/survey/conflict types, refusals 850–853/117, every refuter number (99,600.3007; χ² 0.355288; 12.790377; MDB 11,467; empty-pile optimum 49798.00499 / 50798.00499 / 0 with objective 0.65618177), the M1 study design (170–190 of 200), and INT-NUM-001 SciPy parity plus the §40.4 V4 `fmine-recon` cross-check. | major |
| BD-030 (fq-zox) | correctness / self-containment / outline / split / deps / tests | The GATE-DEP-01 quote was truncated and KILL-BLAST-FRAG repeated the gate text; both are fixed. Now the integration parent: the five `--mandate` verbs, the chain rights → shot → extraction → ROM parcel → T0 slate → §17, INV-P9 along it, both M1 stage receipts, and a 13-step e2e. | major |
| BD-030.01 (fq-uni) | new child | §14 deposit: verbatim types and invariants, refusals 110/111/801–804, KA-AGG-07/21, royalty 643/1134, layer projection 63 dry st. | major |
| BD-030.02 (fq-dob) | new child | §15 blast: verbatim types, PPV/Ds boundary pairs, KA-AGG-16, fines guard 816, atomic extraction 100 = 90 + 8 + 2, refusals 815 (exit 7)/816/817/818. | major |
| BD-030.03 (fq-efv) | new child | §16 T0 slate: verbatim types, INV-PLANT-1/5, G-PLANT-1/3, refusals 117/830/831, `evaluate-slate --tier t0`, and §16.8 items 5–7 as producer tests. The lead settled guard ownership with BD-032. | major |
| BD-031 (fq-e4j) | correctness / self-containment / outline / deps / tests | The GATE-PLANT-01 quote was truncated at item 1; it now has the Cases A–E table and items 2–8. Quotes ADR-PLANT-02 and the campaign types; FA-3 $428/h and $3.20/m³ before `Money` quantization ($430/h and $0/m³ from cent differences); KA-AGG-17 800/600/400; HiGHS parity made concrete. Now depends on BD-032, BD-030.03 and BD-027.02. | major |
| BD-032 (fq-733) | self-containment / outline / deps / tests | Was a one-line bead. Now carries ADR-PLANT-01, G-PLANT-1/2/3, the H-B2-D robust intersection, the 833 disagreement guard and minimax-regret ranking (hand-derived $40/h vs $60/h from refuter 1), refuters 1/3/4 and item 5 as known answers. Calls BD-030.03's guards and does not reimplement them. | major |
| BD-033 (fq-h2q) | correctness / split / deps / tests | The GATE-MAINT-01 quote was truncated; it now has the 8-control table. Split in two. The parent keeps "Done when", one integration check (maintenance windows cut hours before T0 setting choice, ADR-MAINT-01/04, INV-MAINT-3) and `bd-033.sh`. Receipt items are scoped so each child cites its own stage `Pass`. | major |
| BD-033.01 (fq-byi) | new child | GATE-PLANT-02: 4-SKU T0 trace, 170–190/200 coverage (operating characteristic 0.986963 at p = 0.90, 0.043022 at p = 0.80), CPU s/plant-day, dead-detector control (DESIGN from §7 L12). | major |
| BD-033.02 (fq-jca) | new child | GATE-MAINT-01 in `fquarry-plant::maint`: §19.3–§19.5 verbatim, refusals 430/431/304/305, the 8 controls with arithmetic, safety-hold restart and retry, contractor eligibility, KA-AGG-17 changeovers. | major |
| BD-034 (fq-zol) | correctness / self-containment / outline / deps / tests | Verbatim §20.4 `AxleKind` / `TruckConfig` / `WeightRuleRevision` / `RoadRouteAssessment`, the §10.4 certificate types, refusals 432/453/454/206/207 and the `route check` / `route explain` verbs. All 24 BD-021.09 outcomes must replay on the runtime path ("the same parity"), not only the three FHWA rows; the bridge-closure control was added. | major |
| BD-035 (fq-j8c) | correctness / self-containment / outline / split / deps / tests | Completed the truncated GATE-DISP-01/02 text. Added the §20.4 Rust, a refusal table and exact fixtures (100 → 60 → 35 + 25 → 40 dry st; 306 / exit 6 on a changed payload; 6/6 LEDGER-01 dispositions; cube-out 21.60 wet / 20.304 dry st). The parent keeps GATE-DISP-01, GATE-LEDGER-01 and GATE-HAUL-02 (deployed), on the FIFO path too. | major |
| BD-035.01 (fq-jqz) | new child | GATE-DISP-02 Sim paired service contrast with `EvaluationDesign` / `EstimandAdmission`: 20.00 vs 20.10 min control, n_eff sizing, $50/$71.57/$120 readout, KILL-DISP-SERVICE. | major |
| BD-035.02 (fq-nkn) | new child | GATE-MKT-01 in `fquarry-market::commercial`: $100 cap with two $60 releases, 30-block cohort, Δ lower bound vs $0.05, −$0.2667/st failing case, KA-AGG-24 ($20, −$10, $12, $8), zero credit for a price transfer, KILL-MKT-RESPONSE. | major |
| BD-049 (fq-g0n) | correctness / self-containment / outline / split / deps / tests | Split three ways. Added the missing §23.8 GATE-AUTH-03 home text and completed the truncated §33.1 paragraph. The parent keeps "Done when", the admitted-lane record (pooled only on a GATE-AUTH-02 `Pass` in every stratum, else disjoint or parent) and `bd-049.sh`. Receipt items are scoped to the children. | major |
| BD-049.01 (fq-hon) | new child | GATE-AUTH-01 shared cell: §33.3–§33.8 verbatim, 120 orders (90/30), 8/8 base controls, 80/40/40 → 40/0/40 → 45/5/40, the 20 st duplicate ticket, 0/1,000 with bound 0.299125 %, codes 301–310. | major |
| BD-049.02 (fq-2m0) | new child | GATE-AUTH-02 pooled arbiter capability: two 100-opportunity traces, ≥ 95/100 timely, ≥ 95 % of oracle per stratum, 0/5 rare-stratum control, known answer 320/400 vs 400/400, KILL-AUTH-2. | major |
| BD-049.03 (fq-m6n) | new child | GATE-AUTH-03 minimum obligation pack: §23.3–§23.10 verbatim, 8/8, 6/6 and paired 6/6 controls, repair hold, duty clock, KA-AGG-29 4/4, KILL-AUTH-3. | major |
| BD-053 (fq-y6p) | self-containment / outline / tests | Verbatim §10.4 types and certificate scope rules, the §35.4 readback rule (G-HEAD-1), refusals 206/207/130/259, the `geo show` / `explain` / `verify` verbs (DESIGN), the control table (1/1 positive, `UnknownUnchecked` block, 2/2 operand mismatches) and KILL-GEO-1 recording. | minor |
| BD-059 (fq-rqg) | correctness / self-containment / outline / split / deps / tests | Added the omitted §13.7 "Read-cut controls (M1)" bullet, OPEN-LEDGER-1 and the §13.4 profile / checkpoint / backup / retention text. Fixtures: 2/2 profiles × 7 `StorageFailure` witnesses, a pinned old cut with 0 lost objects, a typed gap after authorized removal. Codes 235/231/232/233 and exit 9; 16-step e2e per OS. | major |
| BD-059.01 (fq-r9h) | new child | Read-cut freshness and interrupted import: 5 min limit, queries at minutes 3 and 8 with 1 min lag, sequences 10, 12, 12 then 11 (2 events / 1 gap → 3 events / 0 gaps), FQUARRY-REF-238. | minor |
| BD-061 (fq-ark) | correctness / self-containment / outline / tests | The KA-AGG-22 definition was missing; it is now verbatim with a labelled derivation (80-min leg, 05:00 + 14 h = 19:00, 660 min = the 11-hour limit). Added the §20.4 duty and tour types, the 49 CFR 395 fact block, refusals 442/443 and `dispatch tour`. This bead cites the duty-and-return-trace `Pass`; BD-035 cites the deployed-path `Pass`. | major |

## Lead reconciliation (after the forks)

- **BD-049 consumers retargeted to its children,** so none of them waits on the GATE-AUTH-02 pooled-arbiter
  capability:
  - BD-027 → BD-049.01;
  - BD-030 → BD-049.01;
  - BD-035.02 → BD-049.01;
  - BD-033.02 → BD-049.01 + BD-049.03;
  - BD-035 → BD-049.01 + BD-049.03.

  Text basis:
  - §33.4 (plan:10485): "WP-15/BD-035 builds the dispatch path on that boundary";
  - §20.4 (plan:4931): "Conditions changing at admission require recheck under §§23 and 33";
  - the BD-021 precedent (plan:14347): "A dependency on BD-021 points at the child of the same gate family".

  BD-041 (outside the batch) correctly stays on the BD-049 parent, because it needs the admitted lane.
- **The plant chain no longer waits on the deposit and blast M1 receipts or on the shared cell:**
  - BD-031 and BD-032 → BD-030.03 instead of the BD-030 parent. The LP and H-B2-D use only `ProcessRegime`,
    `JointSlate` and `NumericalConservationAccount` (§16.4, plan:3116–3120, 3161).
  - BD-030.03 → BD-027.01 instead of the BD-027 parent ("spec gates from §18", plan:3118).
  - BD-030.01 → BD-027.01 + BD-027.02 instead of the parent: KA-AGG-21 C117 blend (plan:2633–2634); INV-DEP-2,
    "dated permit and §18 qualification evidence" (plan:2557–2559).
  - BD-031 → BD-027.02 for `elig(j)` (plan:3027).
  - The BD-030 and BD-033 parents keep their §47 edges. BD-036 (outside the batch) stays on the BD-030 parent.
- **Guard ownership.** F3 and F4 both claimed the G-PLANT-1 and G-PLANT-3 guards and the
  `EquipmentOperatingEnvelope` types.
  - BD-030.03 (built first) owns the types and the per-request guards (830/831).
  - BD-032 owns the H-B2-D layer: robust intersection, 833, ranking, and the evidence route behind 830. It calls the
    guards and does not reimplement them.
  - Both bodies now say so.
- **Shared contract types.** BD-028 now creates `MaterialStateDescriptor` and `StrippingPhaseTag` in
  `fquarry-core::contract` (plan:3137–3143, 2802; §16.4 plan:3120). Before this, BD-030.02 and BD-030.03 said only
  "if BD-028 has not added it".
- **Receipt scoping.** In BD-033, BD-035 and BD-049, the parent and a child both cited the same stage receipt.
  - Each parent's receipt item now names which child cites which row, and forbids reusing a child's close reason
    (§7 L5).
  - This follows the BD-021 precedent and the marching orders: the parent keeps the receipts it issues.
- **Verifier edges** BD-028, BD-049, BD-059 → BD-013, added before the forks ran. Only `fquarry-verify` issues
  `Pass` (ADR-VERIFY-01, plan:13196), and exit-stage producers cite their independent pass (§47, plan:14338).
  None of the three reached BD-013 before.
- **Incident, no effect.** One loop of mine ran `br update` with an empty id, because zsh does not word-split
  `set -- $p`. br fell back to the last-touched bead, fq-ilj (BD-017, outside the batch), and refused the empty-value
  write. BD-017 was not changed by R1-C: its 03:15:21Z update is another agent's polish (description 5,652 → 10,508
  chars), recorded in `.beads/.br_history` before my call.

## Edges (net, against the pre-R1 graph)

### Split wiring (13)

Each parent depends on each of its children:
- BD-027 → .01, .02;
- BD-030 → .01, .02, .03;
- BD-033 → .01, .02;
- BD-035 → .01, .02;
- BD-049 → .01, .02, .03;
- BD-059 → .01.

### Other added edges (56)

Each edge with the plan text that justifies it:

- **BD-027**
  - → BD-028: the conversion claims "actual reclaimable quanta" (plan:3965); INV-QUAL-5 (plan:4114).
  - → BD-049.01: "one atomic §33 transition" (plan:3964); "the single §33 hold cell" (plan:4200); "holds the lot in
    §33" (plan:4225).
- **BD-027.01**
  - → BD-026 and → BD-021.07: moved from the parent.
- **BD-027.02**
  - → BD-026 and → BD-021.07: moved from the parent.
  - → BD-027.01: `evaluate_use` wraps `SpecCheckOutcome` (plan:4040–4042).
- **BD-028**
  - → BD-002: the §17.7 verbs (plan:3758–3768) become `verbs.toml` rows (plan:14355).
  - → BD-007: the §17.6 codes need refusal fixtures (plan:3731–3756, 14360).
  - → BD-013: lead edge, see above.
- **BD-029**
  - → BD-014: ADR-VERIFY-02 requires a registered OC script for the M1 coverage/power design (plan:13212–13216, 14367).
- **BD-030**
  - → BD-049.01: the `--mandate` verbs (plan:2613, 2888–2891); `expected_site_head` against §33's prepared effect
    (plan:2837); INV-BLAST-1 "(§33, ADJ-X8-1)" (plan:2847).
- **BD-030.01**
  - → BD-021.03: moved from the parent.
  - → BD-027.01 and → BD-027.02: lead retarget, see above.
- **BD-030.02**
  - → BD-030.01: blast debits deposit revisions (G-DEP-1, plan:2571).
  - → BD-021.04: moved from the parent.
  - → BD-028: parcels are "persisted in §17" (§15.4).
- **BD-030.03**
  - → BD-028: `MaterialParcel` and `CustodyMass` (§9.4, plan:1173).
  - → BD-027.01: lead retarget, see above.
- **BD-031**
  - → BD-032: the LP's admissible actions come from H-B2-D (ADR-PLANT-01, plan:3014–3021). The M1 stage runs the
    G-PLANT-2/3 controls (plan:3295–3300, 3390, 3403, 14114).
  - → BD-030.03 and → BD-027.02: lead edges, see above.
- **BD-032**
  - → BD-021.05: its refuter fixtures are the M0 GATE-PLANT-01 oracle fixtures (plan:3386–3391; ADR-VERIFY-04).
  - → BD-030.03: lead retarget, see above.
- **BD-033.01**
  - → BD-031: moved from the parent.
  - → BD-036: GATE-PLANT-02 needs "200 independent episodes" of Analog-Limestone-01 (plan:3437–3440), and BD-036
    generates that world in the sealer (plan:14389).
- **BD-033.02**
  - → BD-031: moved; ADR-MAINT-04 consumes the §16 mode automaton (plan:4348–4351, 4606).
  - → BD-049.01 and → BD-049.03: work-window §23 activity and worker eligibility (plan:4417–4418); the §33 recheck
    (plan:4458); REF-305/304 (plan:4599–4600); contractor eligibility (plan:4606–4608); KA-AGG-29(d)
    (plan:6481–6487).
- **BD-034**
  - → BD-002: the §20.7 `route check` / `route explain` verbs (plan:5056–5057) on the runtime path (plan:14119).
  - → BD-007: runtime refusals (plan:5020, 5034, 5041, 1406–1407).
- **BD-035**
  - → BD-049.01 and → BD-049.03: lead retarget, see above.
- **BD-035.01**
  - → BD-021.10: the M0 KA-AGG-10/12/13 basis for the cash readout (plan:5116–5124, 5169).
  - → BD-002: verbs (plan:5061).
  - → BD-007: refusal fixtures (plan:14360).
- **BD-035.02**
  - → BD-002: verbs (plan:5663).
  - → BD-007: refusal fixtures (plan:14360).
  - → BD-021.11: moved from the parent.
  - → BD-022: ADR-WALL-01 intake constructors (plan:5308).
  - → BD-028: exposure moves through custody events (plan:5511).
  - → BD-049.01: the chargeable amount is reserved in the §33 cell (plan:5505–5506).
- **BD-049**
  - → BD-013: lead edge, see above.
- **BD-049.01**
  - → BD-006, → BD-008 and → BD-009: moved from the parent.
  - → BD-007: §33.7 refusals with scoped `next_actions` (plan:10707–10726).
  - → BD-013: the verifier receipt.
- **BD-049.02**
  - → BD-049.01: uses the cell reducer (§33.5 step 3).
- **BD-049.03**
  - → BD-049.01: uses the cell reducer (§23.8, plan:6465).
- **BD-059**
  - → BD-009: `anchor: WitnessCheckpointRef` and replay against a witnessed head (plan:2117, 2164).
  - → BD-013: lead edge, see above.
- **BD-059.01**
  - → BD-008: the committed head.
  - → BD-009: `evaluated_at: WitnessedReadTime` (plan:2231).
  - → BD-013: the verifier receipt.

### Removed edges (13)

- Moved to the children:
  - BD-027 → BD-026 and → BD-021.07;
  - BD-030 → BD-021.03 and → BD-021.04;
  - BD-035 → BD-021.11;
  - BD-049 → BD-006, → BD-008 and → BD-009.
- Reached through the children: BD-033 → BD-031 and → BD-032.
- Retargeted to a child:
  - BD-031 → BD-030 and BD-032 → BD-030 (now to BD-030.03);
  - BD-035 → BD-049 (now to BD-049.01 + BD-049.03).

Edges that forks added and the lead then retargeted within this round are not counted: BD-027, BD-030, BD-033.02
and BD-035.02 → BD-049, and BD-030.01 and BD-030.03 → BD-027.

`bv --robot-suggest` gave one dependency hint in the batch, fq-733 → fq-zox. That is the edge retargeted to
BD-030.03 on purpose, so no action was taken.

## PLAN-DEFECT list

1. **`DepositDomainId` crate placement (lead).**
   - Evidence: §14.4 places deposit types in `fquarry-plant::deposit` (COMPREHENSIVE_PLAN…md:2474). §18.4 places
     contract types, and persists `ApprovalRevision`, in `fquarry-core::contract` (:3989). `ApprovalRevision` has
     `domain_id: Option<DepositDomainId>` (:4017). Core cannot depend on plant: "Domain packages share interfaces
     through core" (:11635–11637).
   - Fix: put `DepositDomainId` (and `SiteId`/`SiteRevisionId` if shared) in `fquarry-core::contract`.
   - Beads: BD-027.02, BD-030.01 and BD-030.03 carry this as DESIGN.
2. **§47 rows omit BD-013 (lead).**
   - Evidence: the BD-028 (:14381), BD-049 (:14402) and BD-059 (:14412) rows do not reach BD-013, although their
     exit rows or "Done when" need an independent `fquarry-verify` receipt (ADR-VERIFY-01 :13196; §47 :14338).
   - Fix: add BD-013 to these rows, or state in §47 that every receipt-citing bead depends on BD-013.
3. **`LiftRecord` needs a `PlanEvidenceBundle` digest, but BD-026 does not depend on BD-057 (F1).**
   - Evidence: the field `plan_evidence_bundle: Digest` (:11829); INV-SUB-4 (:11425); the §47 BD-026 row (:14379).
     Under the OPEN-PROG-3 default (archives), a lift record cannot close.
   - Fix: add BD-057 to BD-026, or make the field `Option<Digest>` and fill it only when the pin resolves through the
     archive.
   - No edge was added, because BD-057 waits on the whole BD-021 parent.
4. **`ConditionalPromise` ownership (F1).**
   - Evidence: §18.3 (:3960) assigns it to §20.4 (:4815), yet KA-AGG-19 (:4226) is BD-027's stage (:14109), and
     BD-035, the §20 owner, depends on BD-027 (:14384).
   - Fix: place `ConditionalPromise`, `FutureSupplyBasis` and `AssayRequirement` in `fquarry-core::contract`, built
     first by BD-027 and consumed by BD-035.
5. **Which oracle checks the WLS kernel (F2).**
   - Evidence: §40.4 V4 names `fmine-recon` (:13260); §35.7 (:11498) and §45.3 (:14116) name only SciPy; no bead owns
     the `fmine-recon` comparison, which is capped at 128/64 and `[dry_tonnes, contained_metal]` (:3521–3523).
   - Fix: SciPy is the INT-NUM-001 oracle, and `fmine-recon` is a V4 cross-check owned by BD-029 on supported linear
     dry-tonne cases (or drop it from V4).
   - BD-029 currently requires the cross-check.
6. **Survey inputs undefined (F2).**
   - Evidence: §17.4 (:3593) names a "`volcert` lift" that no lift register mentions; `SurveySurfaceReceipt` (:3594)
     is never defined.
   - Fix: register the lift under §37, or define `SurveySurfaceReceipt` as a typed M1 observation.
7. **WP-14 omits WP-28 (F3).**
   - Evidence: §46.2 (:14266) and §47 BD-030 (:14383) omit WP-28/BD-049, yet the deposit and extract verbs take
     `--mandate` (:2613, :2888–2891), `expected_site_head` resolves against §33 (:2837), and INV-BLAST-1 commits
     under §33 (:2847).
   - Fix: add WP-28 to WP-14 and BD-049 to the BD-030 row, or state that the M1 plant path commits without §33
     admission.
8. **No owner for the M1 independent calendar replay (F4).**
   - Evidence: §16.3 (:3036); `IndependentCalendarReceiptRef` (:3185) vs `PhysicalCalendarReceipt` (:5957), with
     logistics in `fquarry-market` (:5885). The GATE-PLANT-01 M1 row needs it (:14114), and so does §19.8 (:4606).
     WP-14 and WP-15 (:14266–14267) omit it.
   - Fix: assign it to WP-14/BD-031 (or WP-15/BD-034) and use one receipt name.
   - BD-031 builds it as DESIGN `campaign::calendar`.
9. **GATE-PLANT-02 tiers at M1 (F4).**
   - Evidence: "CPU s/plant-day per tier" (:3440), but T1 is Candidate M2 (:3042) and T2 is stress-only (:3071–3072).
   - Fix: say which tiers are measured at M1.
10. **Two GATE-PLANT-01 controls have no refusal code (F4).**
    - Evidence: the "rank-1 split refusal" (:3390) and "refusal of both open balances" (:3419).
    - Fix: name the codes. The beads use the BD-021.05 fixture code and DESIGN 117.
11. **KA-AGG-22 expired qualification has no refusal (F5).**
    - Evidence: "A driver with expired qualifying evidence cannot serve" (:5112); REF-442 (exit 4, :5037) and
      REF-443 (exit 3, :5038).
    - Fix: REF-443 for a supported expiry and REF-442 only when the revision is absent. BD-061 carries this as DESIGN.
12. **GATE-DISP-01 M1 trace ownership (F6).**
    - Evidence: "on the M1 signed trace from Tally through slate reservation" (:5126) is BD-041's trace, and BD-041
      depends on BD-035 (:14390). BD-035 has no plant or LP dependency.
    - Fix: BD-035 proves the deployed segment (custody → reservation → fulfilment → receipt) on the ordinary `Cx`
      route, and BD-041 composes the signed trace. BD-035 carries this as DESIGN.
13. **GATE-MKT-01 M1 needs BD-038's PX-AGG-21 0/59 receipt, which would be a cycle (F6).**
    - Evidence: :5701 with :10043–10045; BD-038 → BD-037 → BD-035 (:14390–14391).
    - Fix: restrict the sentence to the M2 Commercial route, or state that the M1 economic claim stays `Pending`
      until BD-038's receipt (BD-065 records it at the cut). BD-035.02 applies the second option.
14. **Adversarial-case count (F7).**
    - Evidence: §33.9 lists five additions (:10792); §23.8 requires six, adding operator change under MSGP
      (:6470–6474).
    - Fix: align §33.9 with §23.8.
15. **§47 BD-059 omits BD-009 (F7).**
    - Evidence: :14412 vs §13.4 (:2117, :2164).
    - Fix: add BD-009 to the row.
16. **§47 BD-049 omits BD-007 (F7).**
    - Evidence: :14402 vs §33.7 refusals with scoped `next_actions` (:10707–10726).
    - Fix: add BD-007 to the row.

## Notes for other batches and the lead

- **BD-058** (outside the batch): its M0 witnessed clean-host restore probably needs BD-009, the same reason as
  defect 15.
- **No M0 owner for `registries/lifts.toml` and `xtask check-lifts`.** Only BD-026 owns them, but §35.3 (:11283)
  needs a pinned Philox key/counter mapping in `KernelCtl` from M0. Check whether an M0 bead needs the lift registry
  earlier.

BEADS R1 C DONE beads=14 changed=14 split_children=13 edges_added=69 edges_removed=13 plan_defects=16
