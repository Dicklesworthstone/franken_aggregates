# I1 — lead integration of R1-agy_1 into Appendices A, B, G and J

Review: `planning/review/R1_agy_1_on_PA-PB-PG-PJ.md` (10 changes). Integrator: lead operator. Every cited E-row and
Verification Ledger status was looked up in `MOR_CASE.md`; every ADJ id in `ADJ_lead_X1-X8.md`; every stage, WP and
section in its home part. Derived values were recomputed with `python3 -I -c` (18.18 and 14.19 $/mt; 16.49 and
12.87 $/st; 0.18688, 0.14832 and 0.2083 $/st-mi; 0.2175 gal/st; 7.53× and 6.83×). Backups of the four parts are in
the session scratchpad (`*.pre-r1agy1.md`).

| Change | Decision | What was done or why not |
|---|---|---|
| R1-agy_1-01 J.2 issuer bases | agree (amended) | Applied: segment vs consolidated freight ($1,215.2M vs $1,008.3M, E467/E469), cash vs GAAP GP with the KAT-AGG-14 tons interval (E470/E471), annualized CRH extraction, Arcosa 29.9 + 3.4 split, ✓ on E1018/E1020/E715, E020 removed from the Arcosa row (it is the DR1 NPV row). Amended: the 2025 GAAP $8.66/st is labelled "read from the 10-K, not yet a case row"; the "+2.7 % mix-adjusted" figure and the depletion-years arithmetic were not added because no case row carries them. |
| R1-agy_1-02 J.1 units and cells | agree (amended) | Applied: Bmt/Mmt/$/mt, use split, ✓ on E945/E946/E947, independently rounded Table 5, MIS-implied unit values labelled DERIVATION, the Q2 total 674 Mmt (E740 ✓), and the 43/42/38 cell counts re-anchored from ADJ-P-6 to B5 Test 2 and E974. |
| R1-agy_1-03 J.3/J.5 cost and MSHA anchors | agree (amended) | Applied: E1050 as the truck-haul input with the ex-fuel and late-2026 diesel variants; ATRI 2024 ex-fuel basis (E679 ✓); controller lag and concurrent intervals (E745/E747/E774/E991); operator-hours scope (E727/E983/E984/E990); OPEN-TWIN-3 source-ton caveat and S&G quantiles (B5 Test 1). Amended: the diesel-intensity row keeps ≈ 0.2 gal/st and UNTESTED and states the derivation with its [U] diesel base, rather than promoting a 0.21–0.22 point from an uncited Q3-2025 diesel price. |
| R1-agy_1-04 J.4 merger anchors | agree (amended) | Added DOJ MLM/TXI (E1030, tied to the FA-5 DFW block), DOJ MLM/Bluegrass (E1033) and DOJ 2026 Taiheiyo/Vulcan (E1037/E1038); Summit noted as now QUIKRETE (E774). Dropped "Forsyth lease" and "TxDOT-qualified", which no case row states. |
| R1-agy_1-05 G.2 contradictions | agree | `Cx` confined to the runtime supervisor (ADR-RT-01, INV-RT-1); `fa --json` the one admitted subprocess and `fad` needing its own qualification (P6A §39); five permanent plus one provisional no-claim flag (ADJ-P-10). |
| R1-agy_1-06 G.1 domain definitions | agree | Powder factor, PPV, freight-adjusted ASP, reconciliation and severance tax rewritten to their binding homes; Minnesota's trigger is [U] per ADJ-X7-3. |
| R1-agy_1-07 G.2 system terms | agree (amended) | T0/T1/T2 posture added; ten terms added. Section anchors corrected against the parts: `KernelCtl` is defined in §13 (P2 L829), not §9; `ApprovalRevision` cites §18 only (ADR-QUAL-01 is not its home). |
| R1-agy_1-08 App. A ruling coverage | agree (amended) | Omitted ADJ-X ranges added to the affected rows; DES-B4-8a KILL recorded on H-B4-D; ADJ-P-1…12 table added with each summary checked against ADJ §9. Removed ADJ-P-9 from H-B5-E (the rider is not a wedge ruling) and ADJ-P-10 from H-B4-D (the provisional flag is B7/X4's, already on H-B7-D). |
| R1-agy_1-09 App. A metrics paragraph | agree | "Five headline gate-changing errors (§40.1)"; the FA traps are stated as observed on an unpinned build and to be re-measured at the pin; further verified fixes named; reflowed to ≤ 118 columns. |
| R1-agy_1-10 App. B seams | agree (amended) | ADJ-P-1 consolidation stated once in the intro; IW-12 cites R6's ≥ 47 items/month; IW-14 places fsqlite in the `ingest` closure and `fquarry-mcp` at M2 (WP-22). Ideas 16–30 now carry their stage-register milestones (GATE-BLAST-01 M0 and M1; GATE-MAINT-01 M1, -02 M2; GATE-GEO-04 M0–M1; WP-28 at M1, WP-25 at M3; `fquarry-verify` at M0). The pit-activity extractor keeps §29 at M3. |

**Wholeheartedly agree:** 05, 06, 09. The `Cx` and `fad` glossary rows contradicted binding rulings and would have
misled a fresh implementer.

**Somewhat agree:** 01, 02, 03, 04, 07, 08, 10 — each applied with the unanchored details removed or re-anchored.

**Disagree:** none in substance.
