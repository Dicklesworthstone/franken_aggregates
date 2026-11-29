# Bead polish — round 2, batch 3a

Agent R2-3a. Batch: BD-021 fq-yeo and its 15 battery children BD-021.01 fq-0c6, .02 fq-7el, .03 fq-bm6, .04 fq-t1u,
.05 fq-hbb, .06 fq-caz, .07 fq-tph, .08 fq-cqi, .09 fq-xuq, .10 fq-9sq, .11 fq-93y, .12 fq-87d, .13 fq-rmp,
.14 fq-gwx, .15 fq-qe9.

Plan checked: `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` as it stands after I7. Line references in every bead
were remapped by content to the current plan.

Method:
- Every edit was made on text re-fetched with `br show --json` just before it was applied (all 16 were unchanged
  since my first fetch).
- Text was written back with `br update --description-file`, `--acceptance-criteria` (BD-021.04, .05, .07, .15) or
  `--add-acceptance` (BD-021, .08 ×2, .09, .13), always with `--lock-timeout 60000` and `RUST_LOG=error`.
- Each bead was re-fetched afterwards and compared byte for byte with its draft. No status changed.

## Values recomputed

Every plan-stated or derived expected value in the 15 batteries was recomputed with exact rational arithmetic:
- `python3 -I` with `fractions.Fraction`;
- 50-digit `decimal` for the transcendental cases (`1 − 0.05^(1/n)`, χ² and normal tails);
- one scratch script per battery (`ka_02` … `ka_15`).

All of them reproduce, so no battery has a value defect. Checks that matter downstream:
- **BD-021.06:** the I7 boundary p-value `½·0.417911 + ½·0.720298 = 0.569104`.
- **BD-021.13:** the F07 lexicographic max-fulfilment optimum (70 fulfilled, $1,460, A 50 / B 20, shortage 10), and
  the I7 `g ≤ 10⁻⁴` pair: `100/1,000,000` passes and `101/1,000,000` fails.
- **BD-021.14:**
  - TWIN-A1: +27,000 / −3,000 / −18,000, break-even 29,000, grid 9/1/11, posteriors 22,500 / −13,500.
  - B02: 386,828 / 193,414. B07: $22.80 / $26.20, gap $3.40. B12: 2,000.
- **BD-021.15:**
  - Parts Z, T, S, R, C (63-case pool, 10-digit values).
  - Cutoffs 80/76 and 117/112.
  - KA-AGG-34: `.0278`, giving `0.999309026298`.

## Table

| bead | changes | one line | severity |
|---|---|---|---|
| BD-021 (fq-yeo) | correctness / tests / deps | The GATE-VERIFY-04 quote is now I7's "all 15 BD-021 M0 batteries", KA/KAT ids plus the non-KA cases (§45.3 :14306). The R1 "stages with no KA/KAT id" PLAN-DEFECT is marked resolved by I7 (§41.2 :13735–13746, "six M0 battery stages unreproduced"). "The combined battery re-runs on one build" was presented as plan text; it is the generator's, and the plan says "The parent closes after its children" (§47 :14574–14575). Refs remapped (14095→14306; register 13415–13464→13614–13696). Added an R2-3a dependency-changes section, with the no-edge-to-BD-014 rule, and an AC for non-KA rerun coverage with a removed-roster negative. Roster table checked: 17 KA + 16 KAT, each id owned by exactly one child. | major |
| BD-021.01 (fq-0c6) | correctness / self-containment / deps | Added `## At a glance` (43.7k chars). Added I7's rule that inputs come from the same-numbered R4 §3.10 KAT unless the row states them. The KAT-AGG-01 TX tie is now $20.625 → $20.63, where half-even's $20.62 fails. ~35 stale refs remapped. Ownership note: the fixture model is verifier-local. Added the BD-007 edge. | major |
| BD-021.02 (fq-7el) | correctness / deps | §26.8 refs 7664–7674 → 7788–7798. Added the BD-007 edge, and a downstream line saying GATE-VERIFY-04 now reruns "GATE-CAP-01's E020 answer". E020 DCF values reproduce. | minor |
| BD-021.03 (fq-bm6) | correctness / deps | §14.8 refs remapped (2625–2649 → 2646–2671, etc.). Added a BD-007 line: outline item 4 cites `registries/refusals.toml` without naming its owner. Added a downstream line for the KA-AGG-07/21 rerun. | minor |
| BD-021.04 (fq-t1u) | correctness / tests / deps | Quoted the I7 G-BLAST-1 codes: an exceeded limit, including the 120% window and protrusion, is 815/7; a missing timing record or wrong basis/curve/revision is 818/4; the omitted second-domain debit is 117/3; a stale revision is 817/6; 816 stays M1. The AC was rewritten to match. Refs remapped; BD-007 edge and downstream line added. | major |
| BD-021.05 (fq-hbb) | correctness / self-containment / tests / deps | Added `## At a glance` (34.3k chars). Refs remapped (stage partition :3408–3409; §45.3 :14292/14325). AC: refuter refusals (833/4), M1 scope of fixtures 4, 5 and 8 (BD-031), and the duality/concavity property tests. BD-007 edge added. LP Cases A–E and the mutations reproduce. | major |
| BD-021.06 (fq-caz) | correctness / deps | Round 1's OPEN boundary p-value is now the I7 χ̄² law `½χ²₁ + ½χ²₂`, giving p = 0.569104 (weights DESIGN; value DERIVATION, reproduced), with a seeded Monte-Carlo replication registered. §17 refs remapped; BD-007 edge and downstream line added. | major |
| BD-021.07 (fq-tph) | correctness / self-containment / deps / tests | WSDOT `ss.pdf` §9-03.8(1) is placed under App. E `wa.wsdot`/`dot.lettings`. The §18.4 types are fixture-local mirrors: no M0 bead builds them (R2-5a-2), and their M1 owners are BD-027.01, BD-027.02 and BD-026. Added the BD-019 edge for CAS adoption and the T3 `FactsOnlyNoRawExport` tier that item 2 needs. AC rewritten (mirror item; e2e step 1 resolves sources from CAS). | major |
| BD-021.08 (fq-cqi) | correctness / self-containment / tests | I7 GATE-MATDB-01, with refs remapped to :4322–4343 and :12103–12137:<br>- the positive pack is the project-authored synthetic set whose own `redistribution` record is `permitted` (E316);<br>- the M0 readback is the runner's §37.4 read at the pinned build, not the M1 `fquarry-materials` reader;<br>- the swapped-mapping control sits outside the 5/5.<br>`AggdbBundleManifest`, `CatalogClaimIdentity` and `AggdbReadReceipt` are mirrors (owner BD-026). Two ACs added. BD-007 is reached through BD-015. | major |
| BD-021.09 (fq-xuq) | correctness / tests / deps | I7 §20.8 registration rule: each category at least once, with the four anchors HAUL-01 (42,750 → 42,500), HAUL-03 (55,333⅓ → 55,500), HAUL-07 (68,000 consecutive tandem) and HAUL-02 (one-pound false-legal). Added as an AC. BD-007 edge and downstream line added. | major |
| BD-021.10 (fq-9sq) | correctness / deps | The three KA-AGG-12/13 mutation dispositions are now the plan's (§20.8 :5212–5215, "registered by BD-021"), not DESIGN; the 25 st values stay DERIVATION. The M1 split is restated (BD-035/BD-041). BD-007 edge added. | minor |
| BD-021.11 (fq-93y) | correctness / deps | Expired source A → 870/3 with B alone at $25.60/st, and exhausted slot → 304/6 with no firm ranking, are now the plan's (§21.8 :5823–5825). The unbound-slot reading stays DESIGN. Refs remapped; BD-007 edge added. | minor |
| BD-021.12 (fq-87d) | correctness / deps | The I7 cap quantities and throughput-mutation values are quoted as the plan's "DESIGN fixture values" this bead registers. ~18 refs remapped (§22.8 :6226–6261, KILL-LOGI-FIRM :6298, PX-AGG-18 :10218). BD-007 edge and downstream line added. | minor |
| BD-021.13 (fq-rmp) | correctness / tests / deps | I7 §22.8 content:<br>- the B4-name mapping;<br>- trust-root registration of each family's inputs, integer flows, cent objective and refusal code;<br>- gap `g` reported for every family, with the `g ≤ 10⁻⁴` boundary pair.<br>Gap AC added; the R1 PLAN-DEFECT is recorded as answered; refs remapped (:6263–6301). BD-007 edge and downstream line added. | major |
| BD-021.14 (fq-gwx) | correctness / self-containment / deps | Quoted the I7 §28.8 20-case roster paragraph verbatim (:8506–8511): TWIN-B01…B12, A1…A3, P1…P5 = 15 + 5. Replaced the stale "OPEN — not stated in the plan" sentence. Added `## At a glance` (37.2k chars), naming consumers BD-051.01/.02. 39 stale refs remapped. BD-007 edge added; noted that no edge runs to BD-014. | major |
| BD-021.15 (fq-qe9) | correctness / tests / deps | Both R1 OPENs replaced by I7 §35.7, quoted verbatim (:11665–11678): the `h-rayon-roster.toml` freeze, and output-class tolerances (exact equality; LP ≤ 1e-7; SciPy float rounds to the printed figure, so 0.551135 allows ≤ 1e-6; BLAKE3 for threads). Added the Part P narrowing rule for a failed result/refusal/draw control, the downstream rerun line and 40 remapped refs. AC items 2 and Part P rewritten. BD-007 edge added. | major |

Other checks:
- **E2e names:** all already `tests/e2e/bd-021.NN.sh`, with `tests/e2e/bd-021.sh` for the parent.
- **Labels:** all children carry `m0`, `wp-10`, `crate:fquarry-verify` and `battery`. They are generator children
  (§47 :14574, "the generator emits one child bead per stage row"), not polishing splits, so `polish-split` does not
  apply.
- **Work split:** each child owns one stage row, and the parent keeps the combined rerun and the receipts.

## Dependency edges added (14; `br dep cycles` after each: no cycles)

| edge | justification |
|---|---|
| fq-tph → fq-6oz (BD-021.07 → BD-019) | GATE-QUAL-01 item 2 "*DOT real-bytes fixtures*" (§18.8 :4288–4292) reads TxDOT/WSDOT bytes. BD-019 "captured bytes adopted into CAS" (§47 :14609), and App. F puts them under T3 (`T3IsolatedOrFactsOnly`, :15441). BD-019's closure reaches neither BD-021 nor BD-014. |
| fq-0c6, fq-7el, fq-bm6, fq-t1u, fq-hbb, fq-caz, fq-xuq, fq-9sq, fq-93y, fq-87d, fq-rmp, fq-gwx, fq-qe9 → fq-ue0 (BD-021.01–.06, .09–.15 → BD-007) | BD-007 owns "`fquarry-core::refusal` codes … the `fquarry-core::registry` loader" and its done-when is "every registered FQUARRY-REF code has a fixture with its exit code" (§47 :14597; WP-02 row :14465). Every battery freezes expected FQUARRY-REF codes with exits that the verifier compares against the registered rows, and none reached BD-007 before. BD-007 depends only on BD-006. BD-021.08 already reaches BD-007 through BD-015, and BD-021.07 now reaches it through BD-019. |

No edge was removed. After the change:
- every batch bead reaches BD-007 (closures over a fresh `br dep list` dump);
- none reaches BD-014, which R2-3b made a dependent of BD-021.

## PLAN-DEFECT list

1. **§46.2 WP-10 and §47 BD-021 omit BD-019 for the GATE-QUAL-01 real-bytes fixtures.**
   - *What the plan says:*
     - WP-10 depends on "WP-02, WP-06; WP-08 for the wall's ingest licence and confidentiality contracts (BD-022);
       lawful source bytes" (:14473).
     - §47 BD-021 depends on "BD-005, BD-006, BD-013; approved source cuts" (:14611).
   - *Why that is not enough:* GATE-QUAL-01 item 2 needs TxDOT CRSQC/BRSQC and WSDOT bytes (§18.8 :4288–4292). BD-019
     adopts those bytes into CAS (:14609) under the T3 facts-only tier (:15441).
   - *Proposed fix:*
     - WP-10's WP-08 clause: "… (BD-022), and for the GATE-QUAL-01 DOT real-bytes fixtures (BD-019)".
     - §47 child sentence (:14578–14580): "The GATE-QUAL-01 battery also waits on BD-019's CAS adoption."
   - R2-3a added the edge BD-021.07 → BD-019.
2. **§47 BD-021 omits BD-007.**
   - *What the plan says:* the BD-021 row lists "BD-005, BD-006, BD-013" (:14611). WP-10 depends on WP-02, whose
     refusal codes and registry loader are BD-007's (:14465).
   - *Why that is not enough:* every battery freezes FQUARRY-REF codes and exits.
   - *Proposed fix:* add BD-007 to the §47 BD-021 row, or state in the §47 child sentence that each battery waits on
     BD-007.
   - R2-3a added the 13 child edges.

## Cross-batch notes

- **BD-007 (fq-ue0):** it gained 13 dependents (BD-021.01–.06, .09–.15). If its body lists consumers, its owner
  should add them.
- **BD-019 (fq-6oz):** it gained BD-021.07 as a dependent. Its consumer list should name GATE-QUAL-01's real-bytes
  fixtures.
- **BD-051.02 → BD-021.14:** another agent added this edge during round 2. BD-021.14's At a glance now names BD-051.01
  and BD-051.02 as consumers.
- **`SeveranceTrigger`:** no bead owns the production type. BD-042.01 says it does not build it, and BD-021.01's copy
  is verifier-local. The owner of BD-042 should name one (or log a PLAN-DEFECT).
- **BD-042.01:** it relies on the BD-021.01 fixture model. It should reproduce those fixtures without redefining their
  expected values, as BD-062 does.
- **BD-006:** "first M0 consumer BD-021.07" conflicts with R2-5a. BD-006 does not build the §18 qualification types,
  and BD-021.07 mirrors them fixture-locally (PLAN-DEFECT R2-5a-2).
- **R2-6:** please confirm that `EstimateRevisionRecord` belongs to BD-046.03. BD-021.01 models it and the other §25.4
  policy types (`SeveranceTrigger`, `EstimateDisposition`) as fixture inputs and outputs only, and does not create
  the production types.

BEADS R2 3a DONE beads=16 changed=16 split_children=0 edges_added=14 edges_removed=0 plan_defects=2
