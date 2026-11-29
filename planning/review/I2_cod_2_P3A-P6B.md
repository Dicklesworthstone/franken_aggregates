# Round 2 integration · cod_2 · P3A and P6B

Reviewed `R2_agy_2_on_P3A-P6B.md` against the adjudications and the §45.3 stage register. Applied 6 changes in
full and 2 in part. Rejected 0.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R2-agy_2-01 | agree | Re-derived KA-AGG-02/04/05/07 from DR1. Moved the peak-project fixture to §16.8 and updated its register row and §18 reference. |
| R2-agy_2-02 | agree | Bound selector, sources, and compiler provenance and specified the qualification receipt. Required the cross-program swap control within the existing wrong-program refusal class. |
| R2-agy_2-03 | agree | Bound extraction to the existing site fence, per-domain heads, and a retry effect key. Included destination-specific water credits in the atomic event. |
| R2-agy_2-04 | partial | Aligned the existing stage claims and separated plant from end-to-end wedge qualification. Kept the M2 recipe as a WP-21 target pending its §45.3 capability row and independent receipt. |
| R2-agy_2-05 | agree | Registered the `extract sample-fines` command with method, authority, cut, and head. Aligned refusal recovery commands with the local verb definitions and flagged the §37.6 seam below. |
| R2-agy_2-06 | agree | Removed the competitor-private stripping remedy and the unsupported aggregate verb. Used §21 provenance audit and registered §38.7 commands with matching arguments. |
| R2-agy_2-07 | agree | Separated the M0 corpus exit, M0 day-one forecast tape, and M0–M1 geography capability. Preserved each stage's owner, independent verification, and refusal or fallback. |
| R2-agy_2-08 | partial | Applied typed clocks, corpus lineage separation, pin verification, and the NY and Ohio corrections. Used the LCA table's explicit net tons and U.S.-port scope in place of the proposed unresolved unit. |

- **Wholeheartedly agree:** R2-agy_2-01, -02, -03, -05, -06, -07.
- **Somewhat agree:** R2-agy_2-04, -08.
- **Disagree:** None.

## P8 rows requested

Replace the M0 MATDB row so the existing five-class denominator and the added wrong-program control are explicit.

```markdown
| M0 | GATE-MATDB-01 | lawful positive dual pack and 5/5 negative classes including cross-program selector-swap control before bulk authoring | exit | WP-10 | BD-021 | KILL-PROG-MATDB |
```

Add the M2 wash capability row for the bounded WP-21 recipe already listed in §46.2.

```markdown
| M2 | GATE-PLANT-01 | one T0 manufactured-sand recipe, independent water/fines closure, bounded pond/permit and open-balance refusal | capability | WP-21 | BD-045 | retain qualified dry T0 and hold affected wash |
```

## Verification

- Recomputed the DR1 fixtures with `python3 -I -c`. KA-AGG-02 closes 140,000 st of feed and yields
  $1.13M with carry or $0.92M with disposal. KA-AGG-04 nets $1.62M on 400,000 st after $1.58M of costs.
  KA-AGG-05 is capped at 20 tph of additional sustained production, or 36,000 st/yr at 1,800 h.
  KA-AGG-07 adds $3.75/st before discounting. Also recomputed the changed reserve and qualification arithmetic.
- Executed `planning/brenner/deliverables/scripts/x5_b2_audit.py` read-only through `python3 -I -c` and reran
  `B2_refuters.py`. LP objectives A–E were $4,607,692.31, $5,156,796.12, $5,700,000.00, $4,631,310.68, and
  $4,500,000.00. Case E has one-sided hour duals of $0 and $1,950/h. FA-3 normal and post-rain objectives were
  $4,704.00 and $4,222.50, with balances open by 21.12 and 52.44 m³/h. Verified the reported duals and WLS controls.
- Recomputed the binomial probabilities directly. The `170–190/200` coverage test passes with probabilities
  0.986963 and 0.043022 at true coverage of 0.90 and 0.80. The `≤1/100` miss rule gives per-archetype
  probabilities 0.910178 and 0.037081 at miss rates of 0.005 and 0.05. Squaring for two independent
  archetypes gives 0.828423 and 0.001375, respectively.
- Reparsed the pinned TxDOT PDFs with `pdftotext` and `python3 -I -c`. On 65 shared producer/material keys,
  CRSQC vs BRSQC Tables 1–9 differ on 57 RSLA, 50 RSMD, 54 RSAI, and 64 on any of those fields.
  `0050317/018` preserves HMA `31*` and ST `36*` alongside the concrete rating `12`.
- Verified the six release tags and nine inspected revision references using read-only `git -C` and SHA-256.
  The 15 references resolve to 14 distinct repository/commit pairs, all with the F.1 root licence digest.
- The NY archive accounts for the 30 points left after excluding A and R under the combined Q/E statuses.
  Ohio's industrial-mineral table reports 67,199,822 limestone/dolomite tons and 33,248,864 sand/gravel tons.
  The table gives the unit as “tons,” so E.3 keeps its native basis unresolved. [ODNR Table 1](https://dam.assets.ohio.gov/image/upload/ohiodnr.gov/documents/geology/IM1_2020_Wright_2021.pdf)
- LCA's October 2026 release reports 2,951,990 net tons from U.S. ports. Its missing Canadian-port series dates
  to April 2026. [LCA October 2026 table](https://lcaships.com/wp-content/uploads/2026/11/lime1026.pdf)
- `python3 -I planning/tools/gen_registers.py planning/plan_parts` regenerated 740 IDs across 19 parts with
  zero problems. Both `python3 -I planning/tools/assemble_plan.py --draft --check` and
  `python3 -I planning/tools/assemble_plan.py --check` found 48 sections and 10 appendices with none missing.

## Remaining seams

- P2 §10.7 cites GATE-DATA-03 alongside the geography oracle route. Treat that citation as corpus evidence.
  GATE-GEO-04 owns the capability verdict and M1 consumer parity.
- P6A §37.6 shows a shortened `quality evaluate-use` remedy. The command in P3A §18.7 requires the ship time
  and evidence cut in addition to lot and specification.
- P3A meets the 118-column limit. P6B still has 176 over-width lines in existing tabular layouts and literal
  URLs, including updated catalog entries. The integration preserves complete source locators and table fields.
