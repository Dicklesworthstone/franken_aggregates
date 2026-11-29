# Round 1 integration of P3B by cod_1

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R1-agy_2-07 | partial | Added demand intervals, tariff lookback, CSS reset and screen changeover, and separated asset infeasibility (431/3), shared contention (304/6) and obligation holds (305/7). The $12,000 and $7,500 bills are the peak-only control. The ratchet control bills $9,600 in the following 500 kW month after the stipulated 800 kW peak at 80%. M1 follows WP-14/BD-033 and M2 promotion follows WP-21/BD-045. |
| R1-agy_2-08 | partial | Added axle-group geometry, deployed axle state, seasonal postings, cube-out, and trim/reweigh with one reservation and custody conversion. Froze cohorts before scheduling. The 10-min advantage is the overall estimand, with P90 and on-time-in-full protection within each active cohort. Verified 21.60 wet st and 20.304 dry st on the synthetic cube-out case. The 126- and 32-load sizing sensitivities are normal approximations. |
| R1-agy_2-09 | agree | Removed field stripping. Reject prohibited inputs before persistence, withhold an entire affected derivative and offer an authorized read-only lineage view or scope-safe help. |
| R1-agy_2-10 | agree | Added acceptance and price-lock windows, escalation, fuel terms and credit evidence. Used audited MOR anchors within their adjudicated scope. Recomputed the boundary shift from 30.3191 to 28.9894 mi and the conditional annual deltas of +$152,632 and −$275,115. |
| R1-agy_2-11 | partial | Added equipment control, term-specific placement and charge events, and return availability at origin. The STB record supports private-car storage and notice-dependent constructive placement. A full yard alone proves no charge. Terminal fines redistribution preserves dry mass and affected uses require §18 evidence. |
| R1-agy_2-12 | partial | Kept the deterministic stages as M0 exits under WP-10/BD-021. The deployed dispatch witness is the M1 exit. At M2 the own forecast is a monitor and the logistics replay and solver extension are capability stages. ADJ-R1-2 supersedes the review’s earliest-tag premise. |

- **Wholeheartedly agree.** R1-agy_2-09 and R1-agy_2-10 close the lineage and commercial reproducibility gaps.
- **Somewhat agree.** R1-agy_2-07, -08, -11 and -12 carry forward the core revisions with the tariff, cohort, contract and stage corrections above.
- **Disagree.** No review change was rejected wholesale.

ADJ-R1-1 is explicit in §20.4 and GATE-HAUL-01. The FHWA rows give 42,750 → 42,500 lb at 3 axles
and 9 ft, and 55,333⅓ → 55,500 lb at 4 axles and 20 ft. The qualifying consecutive-tandem control
retains 68,000 lb at 36 ft versus 66,000 lb from the raw formula. Both rounding directions are required
on the M0 fixture and M1 runtime paths. All ten P3B gates match the milestone stages in §45.3.
ADJ-R1-3 leaves stage credit with an independent `Pass`. [FHWA Bridge Table](https://ops.fhwa.dot.gov/FREIGHT/publications/brdg_frm_wghts/bridge_formula_all.pdf) ·
[23 CFR 658.17(e)](https://www.ecfr.gov/current/title-23/section-658.17) ·
[CoServ demand basis](https://www.coserv.com/help/understanding-your-bill/) ·
[STB demurrage policy](https://www.govinfo.gov/content/pkg/FR-2020-05-06/pdf/2020-09682.pdf)

**Integration seams.**

- §38.6 in P6B still lists `--strip-competitor-private` for FQUARRY-REF-701. Its owner should mirror the §21.6–§21.7 lineage or scope remedy.
- The §S9 and §36.4 module inventories omit `fquarry-plant::maint`. P8 already assigns the bounded M1 path and M2 promotion to WP-14 and WP-21. The inventories need the existing-crate module reflected.
- §20.8 retains the existing 299-family M2+ audit for wider haul claims. §45.3 schedules only M0 and M1 GATE-HAUL-01 exits. The wider audit has no distinct stage row and supplies evidence only for expanded haul coverage.

Verification used exact arithmetic for the payload, tariff, corridor and known-answer controls. The register generator returned `problems=0`. The draft assembly check returned 48 sections, 10 appendices, and no missing entries. Every P3B line is within 118 columns.
