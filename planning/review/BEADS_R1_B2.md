# Bead polish R1, batch B2: M0 batteries, wall, PX, slices, collectors and bundle

Agent R1-B2 (lead), with forks F1–F6 on the BD-021 batteries:
- F1: .01–.02
- F2: .03–.05
- F3: .06–.08
- F4: .09–.11
- F5: .12–.13
- F6: .14–.15

The lead did the BD-021 parent, BD-022, BD-023, BD-054, the collectors BD-067 and BD-068 (with the new split child BD-068.01) and the M0 bundle BD-025.

**Method**
- Every change was made with `br`, using `RUST_LOG=error` and `--lock-timeout 60000`, and full rewrites also used `--if-unchanged`.
- Every write was read back. The stored description and acceptance text were compared byte for byte with the scratch file, and all matched.
- `br dep cycles` reported no cycles after every edge change.
- No status changed, nothing was closed, reopened or deleted, no AC item was ticked, and no title or prerequisites field was edited.
- Every acceptance item is a single line, so `acceptance_items` equals the number of `- [ ]` lines on all 23 beads. `br` parses only an item's first line.
- The working files are in the R1-B2 scratch directory (`polish/r1_B2/`):
  - `orig/`: the original JSON;
  - `work/`: each edited body;
  - `F1/`–`F6/`: the exact-arithmetic check scripts, run with `python3 -I`. All of them pass.

**What each battery now carries**
- The complete home-section gate text. Every truncated `…` quote is fixed, including "[STB …" and "[17 CFR …".
- A known-answer section in which every expected value is exact (an `ExactRatio` or integer minor units). Each value comes with the arithmetic that derives it and its plan or source anchor.
- The negative and mutated controls, with their refusal codes and exits.
- An implementation outline using these DESIGN paths:
  - `crates/fquarry-verify/src/known_answers/<module>.rs`;
  - `crates/fquarry-verify/fixtures/known_answers/<gate-id>/<case-id>.toml`;
  - a trust-root `Deterministic { expected_roster, mutated_controls }` registration;
  - the M1 bead that later reproduces the fixtures.
- Specific unit, property (with generator domain) and e2e acceptance items. The e2e records carry the §40.3 fields plus `inputs_digest`, `case_id`, `expected_digest` and `receipt_id`.

Anything the plan does not state is labelled DESIGN, and no number was invented.

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-021 (fq-yeo) | correctness / self-containment / tests | Full titles for the 14 truncated child titles in "Depends on" and "Child beads". Adds a known-answer roster table: each of KA-AGG-01..08, 10, 12..16, 18, 21, 38 (17 ids) and KAT-AGG-01..15, 18 (16 ids) maps to exactly one child, with the verbatim §40.9 statements and the stated KA-AGG-06/07/08/38 arithmetic. Names the six stages with no KA/KAT id, lists the R1-B2 child edge changes with reasons, and states the parent's integration run (DESIGN). The acceptance list grows from 5 to 9 items: all 15 children closed with receipts listed by stage key; a combined rerun from one `CleanBuildManifest` on one `rch` build; the union roster verified by a different principal; the id-to-child mapping; parent-only tests; an 18-step e2e. | major |
| BD-021.01 (fq-0c6) | correctness / self-containment / outline / tests | (F1) Complete §25.8 text. All 16 KAT cases are exact, from R4 §3.10, B8 §3.4, X7 and ADJ rulings, for example TX $20.625 → $20.63, KAT-14 interval 997070/4397–102734/453 and KAT-18 9,900/353.55/−0.283. 24 acceptance items. | major |
| BD-021.02 (fq-7el) | correctness / self-containment / outline / tests | (F1) E020 DCF year-cash vector, $104.07M / $109.85M / $114.07M exact and in cents, $119.85M diagnostic, DESIGN mutations $107.15M / $104.98M, terminal-vs-rail diagnostic with FQUARRY-REF-440 (exit 4). 11 acceptance items. | major |
| BD-021.03 (fq-bm6) | correctness / self-containment / outline / tests | (F2) GATE-DEP-01 quote completed. Six M0 cases are exact: 357/2 and 58369653/312500 Mst; KA-AGG-21 12.5%/100/0 dry st; 643/1134 USD/st; 80 − 8 − 9 = 63; KA-AGG-07 $3.75/st with tonnage mutation 5/2 + 25/R. Negatives REF-110/111/801/803/804. | major |
| BD-021.04 (fq-t1u) | correctness / self-containment / outline / deps / tests | (F2) Exact blast boundaries (25 / 100 / 10,000 lb; 135 vs 134 dB; 0.5 × D), the KA-AGG-16 120% window, and extraction 100 = 90 + 8 + 2. Fixture 3 is marked BD-030's (M1). BD-005 edge removed. | major |
| BD-021.05 (fq-hbb) | correctness / self-containment / outline / tests | (F2) Complete §16.8 text. LP Cases A–E are exact (objective, hours, duals, κ, μ), with KA-AGG-02/04/05/14 and the global-conservation and slate controls. The M0/M1 fixture partition gives 4, 5 and 8 to BD-031. | major |
| BD-021.06 (fq-caz) | correctness / self-containment / outline / tests | (F3) 13 exact Tally cases: χ² 125,000/351,827; MDB_80 11,467; empty-pile objective 59,204/90,225 = 0.65618177…; KA-AGG-18 with 3 mutations; custody quanta. 19 acceptance items. | major |
| BD-021.07 (fq-tph) | correctness / self-containment / outline / deps / tests | (F3) QUAL-01…13 exact: C117 7/50, SE refused (115), G_sb 91/34 and 46,319/17,000, and TxDOT 57/50/54/64 of 65 (the naive 57/50/55 must fail). BD-005 edge removed. 20 acceptance items. | major |
| BD-021.08 (fq-cqi) | correctness / self-containment / outline / deps / tests | (F3) The dual pack is built twice with byte-identical readback. Negatives N1–N5 (873/872/872/204/210) plus a separate swapped-mapping control I1 (872, date moves). The narrow fallback applies only to pack parity. BD-005 edge removed and BD-015 edge added. | major |
| BD-021.09 (fq-xuq) | correctness / self-containment / outline / deps / tests | (F4) DESIGN 24-case roster HAUL-01…24, including FHWA rounding 42,750 → 42,500 and 55,333⅓ → 55,500, 25 wet = 23.50 dry + 1.50 water, and cube-out −13.60%, each with codes and exits. BD-005 edge removed. | major |
| BD-021.10 (fq-9sq) | correctness / self-containment / outline / tests | (F4) KA-AGG-12 275/56, 1265/168, 715/56 → $4.91/$7.53/$12.77; KA-AGG-13 $20/load, $0.80/st; KA-AGG-10 $880k/$200k/$480k net, 2.5 yr, break-even capture 5/11. | major |
| BD-021.11 (fq-93y) | self-containment / outline / tests | (F4) KA-AGG-01 618/25 = $24.72 vs 128/5 = $25.60; KA-AGG-03 $5.00M / $5.34M / $4.54M; DESIGN mutation outcomes (REF-870/3, REF-304/6). | major |
| BD-021.12 (fq-87d) | correctness / self-containment / outline / tests | (F5) Complete GATE-LOGI-01 text and STB link. KA-AGG-06 12 + 1.20 + 8 + 3.20 + 6 = $30.40/st vs $35 and $28 (deltas $4.60 / $2.40). KA-AGG-08 +$3/st invariant across transfer prices. KA-AGG-38 $3M ÷ $4 = 750,000 st/yr, −$600k / $0 / +$600k. Basis negatives REF-102/104 (exit 3). | major |
| BD-021.13 (fq-rmp) | correctness / self-containment / outline / tests | (F5) 12 families F01–F12 with exact enumerated answers, for example capacity $1,690, g = 3/8, g = 23/175, the 10⁻⁴ boundary and the $1 floor, and overflow 80 × 2⁵⁷ in i128. Sourced instances are used where they exist, and DESIGN mutations elsewhere. 19 acceptance items. | major |
| BD-021.14 (fq-gwx) | correctness / self-containment / outline / tests | (F6) "[17 CFR …" link fixed. 20 controls B01–B12, A1–A3 and P1–P5 with exact values (A1 +27,000/−3,000/−18,000, break-even 29,000; B12 2,000 = 128,800 − 126,800) and codes 450/451/452/270/252/254/870. 18 acceptance items. | major |
| BD-021.15 (fq-qe9) | correctness / self-containment / outline / tests | (F6) The 50 × 3 = 150-output thread test, a 63-case plan-anchored oracle pool, comparison rules per output class (LP ≤ 1e-7; rationals exact), ADJ-E1-42 controls, REF-531/4 and REF-530/8. Keeps the edges to .05 and .06. 18 acceptance items. | major |
| BD-022 (fq-a51) | correctness / self-containment / outline / deps / tests | Removes the duplicated KILL-WALL-LEAK text. Adds a DESIGN 16-fixture roster W01–W16 covering every channel and case kind, plus P1–P4 and C1–C4, with codes and exits (701/702/704/706/462). Three-bidder boundary (2 non-own suppressed, 3 admitted, differencing suppressed), INV-WALL-1 empty deltas, provenance taint (ADJ-P-8), `competition_law_clearance_claim: false`. Edge → BD-019. 17 acceptance items. | major |
| BD-023 (fq-z4r) | correctness / self-containment / outline / deps / tests | Full PX-AGG-01..20 roster with adverse witness, expected response, detector and positive control. M0 applicability is frozen per build as `exercised` or `disabled` (§32.9, line 10035; a disabled class refuses, DESIGN FQUARRY-REF-608 exit 8), and PX-AGG-07/17/18 must be exercised. The claim is regression coverage only (0.139108 at n = 20 for reference; 0/59 is BD-038). Edge → BD-005. 17 acceptance items. | major |
| BD-054 (fq-82q) | correctness / self-containment / outline / tests | INT-SLICE-001…005 at M0, with DESIGN fixtures reusing plan numbers: 25 st as weighed at 4% water = 24 dry + 1 water, × $18.00/st = $450.00; corrected ticket 50 → 48 st with 73 refused (REF-101), −$36.00, net $864.00; KA-AGG-26 card $200/$110/$90; FIFO 45 vs ready-first 20 truck-minutes (−25). Capability treatment: BD-068 records the disposition at the cut and it never blocks the exit. 12 acceptance items. | major |
| BD-067 (fq-7hj) | correctness / self-containment / outline / deps / tests | Closure without circularity: freeze the release cut (source-tree and `CleanBuildManifest` digests) after every producer and BD-068.01, then measure, run the controls and close on its own independent `fquarry-verify` `Pass`. BD-068 re-verifies that receipt and BD-025 assembles it. Adds the exact expected membership (7 named main packages, `xtask` uncounted; ≤ 2 named ingest; dev-only oracle), the verb-scope rule (scope.toml ∩ verbs.toml, REF-533/4), the verbatim §36.4 types, and a control table P1, N1–N12 (REF-534/8, or a manifest-digest change for N9/N10) plus D1, the M0 duplicate-stage-id instance (DESIGN). Adds KILL-SCOPE-1 handling. Edge → BD-068.01. 16 acceptance items. | major |
| BD-068 (fq-nt6) | correctness / self-containment / outline / deps / tests | Says which receipts it issues and which it only verifies. It issues the bootstrap stage receipts by rerunning the registered entry points of GATE-CORE-01 (BD-004, plus BD-005's KAT-AGG-04), GATE-CLAIM-01 and GATE-LEDGER-01, plus BD-005's receipt. It checks the smoke logs of BD-001, .01, .02, 003, 004, 005, 006, 008, 017, 018.01 and 048. It re-verifies every other receipt, BD-067's included. It closes on its signed collection receipt, which BD-025 checks as its assembly precondition (§41.2). Adds the full M0 roster table (stage → treatment → producer → receipt source), the six `narrow:` rows, the optional dispositions and the never-on-a-fallback stages. Runs on BD-067's cut and adds no source. Edge → BD-068.01. 13 acceptance items. | major |
| BD-068.01 (fq-ia2) | split (new child) | "M0 whole-milestone collection and milestone-bundle assembly mode in `fquarry-verify`". It holds the code and driver scripts (`tests/e2e/bd-068.sh`, `bd-025.sh`) that BD-068 and BD-025 run. They land before BD-067 freezes the cut, so all three collectors work on one cut. Covers: roster freezing from the trust root; receipt checks (principal, signature, stage digest, cut, runner, `IndependenceClaim`); the bootstrap path; §45.1 treatments read from the trust root; optional dispositions; the assembly check. The verbatim §41.2, §45.1 and §40.5 text is included. Tests on synthetic rosters cover omitted, reordered, duplicate, wrong-cut, duplicate-stage-id, unregistered-runner, substituted-principal and self-in-roster negatives. Labels m0, wp-06, crate:fquarry-verify, polish-split; P0 task. Depends on BD-013 and BD-014. 17 acceptance items. | major |
| BD-025 (fq-s3o) | correctness / self-containment / outline / tests | Assembly only (§46.3 lines 14311–14312 and 14316–14317). The precondition checks BD-068's collection receipt (signature, roster digest against `MilestoneScope.required_exit_stages`, cut against BD-067's cut). Then exactly one accepted or admitted-narrowed receipt must exist per required stage on one cut. The output is the §45.1 four-part milestone receipt plus the §6.6 delivered-capability report, compared against the §45.2 M0 TARGET (INT-SLICE-001…003; WP-31 exists). The report records BD-054 and BD-056 state at the cut and never waits. Issues no stage verdict and adds no source. 10 acceptance items. | major |

## Dependency changes and the plan text behind each edge

| edge | br | justification |
|---|---|---|
| + BD-022 → BD-019 | fq-a51 → fq-6oz | The M0 wall runs on the ingest licence and confidentiality contracts. The GATE-DATA-01 M0 row (line 14071) holds "`ConfidentialityPredicateSet` conjunction, `DealCleanRoom` and own-transaction" controls from BD-019. The market `Fence` is M1 (`fquarry-market`, line 11607). |
| + BD-023 → BD-005 | fq-z4r → fq-4qv | PX-AGG-18 "Change transfers or presentation. Same physical and tax basis gives same external value" (line 10083) needs exact money at M0, and so do the PX-AGG-06, -09 and -20 witnesses. BD-023's §47 dependencies are BD-012 and BD-013 (line 14376). Since R1-A's BD-004 → BD-005 edge, BD-005 is also reached transitively through BD-013. The direct edge records direct consumption, and the bead text says so. |
| + BD-021.08 → BD-015 | fq-cqi → fq-yr8 | "under pinned `xtask matdb-pack` semantics v13" (§18.8), and "build both component packs twice from the pinned inputs" (§37.7, line 11927). BD-015 records the "pinned build digests (GATE-VERIFY-03)" (line 14368). |
| − BD-021.04 → BD-005 | fq-t1u → fq-4qv | GATE-BLAST-01 M0 asserts only ft, lb, ms, dB, in/s and mass quanta, and no fixture holds money. Units come from BD-004 through BD-006. |
| − BD-021.07 → BD-005 | fq-tph → fq-4qv | No GATE-QUAL-01 M0 fixture holds money. |
| − BD-021.08 → BD-005 | fq-cqi → fq-4qv | No GATE-MATDB-01 M0 fixture holds money. |
| − BD-021.09 → BD-005 | fq-xuq → fq-4qv | GATE-HAUL-01 outcomes are lb, st and feasibility classes (§20.8, lines 5081–5085). |
| + BD-068.01 → BD-013 | fq-ia2 → fq-n16 | Collection extends BD-013's bundle format, trust root and registered rosters (§41.2: "At M0, BD-013 qualifies the harness on a toy gate; every milestone [...] then runs whole-milestone collection"). |
| + BD-068.01 → BD-014 | fq-ia2 → fq-rez | Each stage is checked against its registered roster or design (GATE-VERIFY-02, BD-014). |
| + BD-068 → BD-068.01 | fq-nt6 → fq-ia2 | Split: BD-068 runs this code. |
| + BD-067 → BD-068.01 | fq-7hj → fq-ia2 | BD-067 measures "the finished M0 tree" (line 14308), and collection "rejects [...] wrong-cut steps" (line 13525). The code BD-068 and BD-025 run must already be in the measured cut. The M1 analogue runs "on the same release cut" (line 14319). BD-067's D1 control also runs this assembly check. |

Kept, with reasons recorded in each child:
- BD-005 stays on .01, .02, .03, .05, .06, .10, .11, .12, .13, .14 and .15, all of which hold money fixtures.
- BD-006 and BD-013 stay on all children.
- .15 → .05 stays (the LP Cases A–E are the owned-LP cases), and .15 → .06 stays (SciPy parity of the Tally bounds).
- BD-025 reaches BD-068.01 through BD-067 and BD-068.

## PLAN-DEFECT list

Lead (R1-B2):

1. **GATE-WALL-01's 16 fixtures are not enumerated.**
   - Evidence: line 5684 says "Freeze 16 adversarial boundary fixtures" and names channels and case kinds only. B4 §6.8 (`planning/brenner/analyses/B4_markets_pricing_logistics.md:509`) adds kinds but no list. ADR-VERIFY-02 requires a complete expected roster.
   - Fix: list the 16 with their expected dispositions in §21.8, or say the trust root registers them. BD-022's W01–W16 is a ready proposal.
2. **(minor) GATE-GYM-03 M0 applicability per probe is unstated.**
   - Evidence: line 10035 says "Freeze applicability by route and build [...] typed refusals for disabled classes". But M0 has no gym, plant, Tally or market crate (lines 11605–11609), and the row at line 14093 asks for "0/20 [...] with every positive control firing". Neither text says which probes are exercised at M0, nor which refusal code marks a disabled class.
   - Fix: tag each PX-AGG-01..20 as exercised or disabled at M0, and name the code. BD-023 uses DESIGN REF-608 (exit 8) and must exercise PX-AGG-07/17/18.
3. **(minor) The M0 duplicate-stage-id bundle control has no M0 instance.**
   - Evidence: the §36.7 home text gives only the M1 instance: "supply one of the two M1 INT-NUM-001 production receipts in both slots" (line 11715). The M0 rows (lines 14055 and 14420) name "the duplicate-stage-id bundle control".
   - Fix: state the M0 instance. BD-067 uses DESIGN: the GATE-PLANT-01 receipt in both the GATE-PLANT-01 and GATE-TALLY-01 slots, with GATE-TALLY-01 held as omitted. This mirrors BD-065's "duplicate LP receipt cannot fill the WLS slot" (line 14419).
4. **The M0 collection and assembly code has no home before the measured cut.**
   - Evidence: BD-067 measures the finished tree, and then BD-068 runs and BD-025 assembles (lines 14307–14312). Collection rejects wrong-cut steps (line 13525), and the milestone receipt binds "the build it ran on" (lines 13986–13988). BD-013 qualifies only a toy gate (line 14366). The BD-068 and BD-025 rows (lines 14421 and 14378) name no code. Code written in BD-068 or BD-025 would change the tree after BD-067 measured it.
   - Fix: add a §47 row for the collection and assembly mode, ordered before BD-067. This is now BD-068.01, and BD-067, BD-068 and BD-025 run on one frozen cut.
5. **(minor) The plan does not say what BD-068 cites to close.**
   - Evidence: "Exit-stage producers cite their independent pass" (lines 14338–14339). But "The collector's own output stages are excluded from its input roster and checked by the final bundle assembler" (lines 13522–13523), and the assembler (BD-025) runs after BD-068.
   - Fix: state that a collector closes on its signed collection receipt, that the assembler's check is its independent check, and that on failure the exit holds and the collection reruns. BD-068 and BD-025 now say this.
6. **(minor) The GATE-VERIFY-04 rerun roster covers only KA/KAT ids.**
   - Evidence: lines 14095 and 14410 list "KA-AGG-01..08, 10, 12..16, 18, 21, 38; KAT-AGG-01..15, 18". So the clean-host reproduction omits six M0 BD-021 stages: GATE-CAP-01 (E020), GATE-MATDB-01, GATE-HAUL-01, GATE-LOGI-02, GATE-TWIN-01 and INT-NUM-001. It also omits the non-KA cases of the other batteries (LP Cases D/E, FHWA parity). ADR-VERIFY-07 says the bundle holds "the known-answer artifacts" (line 13242).
   - Fix: rerun "every BD-021 M0 battery receipt", or state the exclusion and its reason.

F1 (BD-021.01–.02):

7. **(minor) The TX authority-rounding known answer is not in the plan.**
   - Evidence: §25.8 row KAT-AGG-01 (line 7218) requires it. The value ($20.625 → $20.63; half-even $20.62 is wrong) appears only in `planning/brenner/analyses/B8_money_capital_reserves.md:339` and in X7 §1 row 10.
   - Fix: add the tie case to §25.8 after lines 7235–7240.
8. **(minor) The §25.8 register cites only B8 §3.4.**
   - Evidence: lines 7219–7230. Most KAT inputs live only in `planning/research/R4_franken_accounting_and_aggregates_pack.md:824–929`.
   - Fix: cite R4 §3.10 in each row, or add an input column.

F2 (BD-021.03–.05):

9. **(minor) §16.8 does not tag its eight fixtures by stage.**
   - Evidence: lines 3366–3367 versus §45.3 lines 14081 and 14114.
   - Fix: tag fixtures 1, 2, 3, 6 and 7 as M0 + M1, and fixtures 4, 5 and 8 as M1.
10. **(minor) §16.8 fixture 2's "rank-1 split refusal" names no code.**
    - Evidence: line 3390. ADR-PLANT-01 (lines 3014–3020) offers 830 or 833.
    - Fix: name FQUARRY-REF-833.
11. **(minor) §15.8 GATE-BLAST-01 negatives lack codes.**
    - Evidence: lines 2914–2919 and 2925. G-BLAST-1 (lines 2854–2856) gives "815 / 818" unassigned.
    - Fix: map the exceedances to 815 (exit 7), the basis, timing and instrument cases to 818 (exit 4), and the unbalanced debit to 117 or 817.

F3 (BD-021.06–.08):

12. **The GATE-TALLY-01 boundary null has no expected value.**
    - Evidence: line 3790, and the fixture at lines 3517–3519.
    - Fix: register the χ̄² weights or a seeded Monte Carlo design and the expected p-value.
13. **GATE-MATDB-01 grouping and treatment conflict.**
    - Evidence: §18.8 (lines 4255–4256) counts the swapped mapping among the 5/5. §37.7 (lines 11930–11931) runs it as a separate control.
    - Fix: "5/5 plus the separate swapped-claim-mapping integrity control (872, date moves)".
14. **The GATE-MATDB-01 M0 positive pack has no named content or rights.**
    - Evidence: line 11927, lines 11810–11811, E316 and OPEN-QUAL-1 (line 4272).
    - Fix: name the M0 record set, or move T-FACTS clearance to M0.
15. **The M0 "local reader" is undefined.**
    - Evidence: line 11928 requires it, but lines 3989–3991 and 11796 put the reader in M1 `fquarry-materials`.
    - Fix: name the M0 readback path.
16. **WSDOT `ss.pdf` is not registered.**
    - Evidence: line 4217 needs it. App. E `wa.wsdot` (line 15056) does not list it.
    - Fix: add the URL and an E-row.

F4 (BD-021.09–.11):

17. **GATE-HAUL-01 has no enumerated 24-case roster.**
    - Evidence: lines 5081–5085 give five numeric anchors. ADR-VERIFY-02 is at line 13207, and B4 (lines 507 and 515) lists different categories.
    - Fix: add the roster. BD-021.09's HAUL-01…24 is a proposal.
18. **(minor) The expected outcomes of mutated controls are unstated.**
    - Evidence: lines 5723 and 5117.
    - Fix: state each mutation's disposition in §20.8 and §21.8.

F5 (BD-021.12–.13):

19. **GATE-LOGI-02's 12 M0 families have no inputs, expected values or codes.**
    - Evidence: §22.8 lines 6154–6157, against B4 §6.8:508's different list.
    - Fix: register the 12 fixtures, and map the B4 list to the plan list.
20. **(minor) The g ≤ 10⁻⁴ rule appears only in the M2 text.**
    - Evidence: line 6160, against lines 6055–6061 and B4 §6.8.
    - Fix: say whether M0 reports g and tests the boundary.
21. **(minor) Two KA mutations have no stated quantities.**
    - Evidence: KA-AGG-06's "cap the local source" and KA-AGG-38's throughput mutation (lines 6127 and 6130).
    - Fix: state the quantities, or record them as fixture-design choices.

F6 (BD-021.14–.15):

22. **INT-NUM-001's 50 H-RAYON cases are never listed.**
    - Evidence: lines 11495–11497 and B1:374.
    - Fix: list the 50 ids, or name the registry file.
23. **There is no tolerance for the binomial/α-vs-SciPy comparisons.**
    - Evidence: only the LP ≤ 1e-7 tolerance exists (lines 3295–3297), and §35.7 (lines 11495–11500) gives no value.
    - Fix: state the output classes and a tolerance for each.
24. **The GATE-TWIN-01 controls lack inputs and codes.**
    - Evidence: lines 8370–8380. Inputs exist only for A1, A3, B02, B07, B09/A2 and B12.
    - Fix: add a fixture roster to §28.8.
25. **(minor) The PA unit label is inconsistent.**
    - Evidence: "193,414 t" at lines 12179 and 12718, against "source tons" at line 8530 and `source_ton_unverified` at line 12424.
    - Fix: write "source tons".
26. **(minor) ADJ-E1-42's result, refusal, draw and cost controls have no expected outcomes.**
    - Evidence: lines 14092 and 11501–11507.
    - Fix: map the controls to predicates, and state the no-proposal disposition ("serial reference retained").

Already logged by other batches. They are not counted here, but they affect B2:
- R1-A P1: BD-010, BD-011 and BD-066 have no path to BD-013, so they stay open until their receipts exist. They are on BD-068's roster as verify-only.
- R1-A C2 and R1-B1 #6: the bootstrap list "BD-001/003/004/006/008/017" (lines 14065, 14310 and 14421) omits BD-005, BD-018.01 and BD-048. BD-068 and BD-068.01 now check all of them, and the list is read from the trust root.

## Notes for the coordinator

- **Graph facts behind the collector design.**
  - The strict ancestors of BD-013 are BD-001 (and .01, .02), BD-003, BD-004, BD-005, BD-006, BD-008 and BD-017.
  - The other smoke-log beads are BD-018.01 and BD-048.
  - GATE-DATA-02 is issued through BD-018, which depends on BD-013. GATE-FCST-01 is issued through BD-020.
- **Optional producers are not waited on.** BD-052, BD-054, BD-056 and BD-020's monitor have no edge into BD-068 or BD-025. Their state at the cut is recorded, per §46.3 "without waiting for optional qualification" and §45.1 "The report is evidence, not an extra gate".
- **Candidate edge, not added:** BD-021.07 → BD-019 and/or BD-018. The DOT real bytes come from the Week-1 mirror, and the §47 row lists only "approved source cuts".
- **Naming notes.**
  - B5 calls the yard break-even "KA-AGG-15". The plan registers it as KA-AGG-38 (line 13446), and the bead uses the plan id.
  - KA-AGG-17 (M1, BD-031), KA-AGG-20 (M2/M3), KAT-AGG-16/19 (BD-016) and KAT-AGG-17 (BD-062) are not M0 BD-021 answers.
- **Fields left as they were.**
  - The br titles of BD-021.03, .05, .06, .07, .12, .14 and .15 still end in "…". Each H1 carries the full stage text, and the parent's lists now show full titles.
  - "approved source cuts" remains in the prerequisites field and is not duplicated into the acceptance list.

BEADS R1 B2 DONE beads=22 changed=22 split_children=1 edges_added=7 edges_removed=4 plan_defects=26
