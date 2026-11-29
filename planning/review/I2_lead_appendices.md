# I2 — lead integration of R2-cod_4 into Appendices A, B, C, G, H, I and J (and P01 §2.3)

Review: `planning/review/R2_cod_4_on_appendices.md` (10 changes). Integrator: lead operator. Every claim status and
text was read from `MOR_CLAIMS.jsonl`; every E-row from `MOR_CASE.md`; the NJ, Pounding Mill and Arcosa details from
`planning/research/R8_us_industry_structure_geography_and_anchors.md`; every section, verb and type from its home
part. Backups: session scratchpad `*.pre-r2cod4.md`.

Integration rule for this round: adopt each correction, but keep the detail of a row where the review's diff
compressed it (for example, IW-12's R6 threshold, the J.3 haul derivation inputs, the J.2 Vulcan series).

| Change | Decision | What was done or why not |
|---|---|---|
| R2-cod_4-01 A/B round-1 rulings | agree (amended) | ADJ-R1-1…3 table added to App. A with the bridge-table figures; H-B4-A and IW-10 now cite ADJ-X4-1 "as corrected by ADJ-R1-1" (nearest 500 lb, ties down), replacing the stale "truncation"; IW-13 cites §45.3 and ADJ-R1-2/3. Kept IW-10/12/13's descriptive text instead of the shortened rows. |
| R2-cod_4-02 C.4 statuses | agree | Verified in the ledger: C036 is working capital, not unit economics; C049, C053, C062, C063 are PARTIALLY_SUPPORTED. C.4 now carries status and assumptions per row, the 172/168/152 raw ceilings (C088) separately from the 21.6/6.8/2.2 covariance sensitivity (C089–C090), and C119/C120 separately. The 12.80/48.36 fractional days are 13/49 whole days; P01 §2.3 corrected from "13–48" to "13–49" with the claim's own rounding noted. |
| R2-cod_4-03 C.2/C.3/C.6 owners | agree (amended) | R001 is now stated as the MOR proposal and its two scoped WP-26 receipts (§24.8 physical replay; GATE-ACCT-02 two-period tie-out, §25.8). C014 (entity/party admitted) and C015 (site/product refused, lineage routes open) split. R004 adds §18; R007 adds OPEN-DATA-2. C135 restated from the claim text (live quotes and sales excluded; a future mandate and counsel review would reopen it). |
| R2-cod_4-04 C.6 C042 and C123 | agree | C042 restated from the claim: $104.07M base (E020, E184), $3.19M from advancing the capex, $10.21M total with costs from the capex year or $9.57M from the year after. C123's test design now names the C123 panel elements and PX-AGG-21 (§32.9, GATE-GYM-03 from M1); result pending, portability open. |
| R2-cod_4-05 G glossary | agree (amended) | Source approval (dated, plus lot/project evidence), unit train (TXI case only, not fleet-wide), resources vs reserves (§14), worlds (from P5 §34.7's text), refusal (exit 4 can carry admitted claims), DomainEffectKey / EffectTransitionKey / OccurrenceId split (P5 §33), PreparedEffect (only `action simulate` in Sim commits). Kept full sentences rather than the shortened definitions. |
| R2-cod_4-06 H pointers | agree | `fquarry registry show` is not a registered verb; H.1 now points to `robot-docs schemas/verb/refusal` (§34.7) and names the plan's generator and audit view. Added `refusals.toml` and `action_classes.toml` (P5 §34.4 L1070). Snapshot digests removed from `sources.toml` (they belong to snapshot receipts, §38.4). H.3 reconciled with ADJ-R1-2. |
| R2-cod_4-07 I grammar and blocks | agree (amended) | I.1 rewritten to FMT-ENV-1's actual Envelope/RefusalView split (P2 §12.4 L677–690), adding exit 2 (e.g. FQUARRY-REF-501), the exit-4, Indeterminate and exit-9 semantics. Kept the rewording rule. I.2 keeps the block/meaning table but drops the hand-kept "owning sections" column, which contradicted the generated **Defined in** column. |
| R2-cod_4-08 J sensitivity inputs | agree (amended) | Evidence-grade and fixture-manifest rule added to the J intro. E733 gives only 72/17/6, so the remainder is "≈ 5 % residual by subtraction". Corrected a lead error: MIS-implied S&G is $12.88/st (12.8756), not $12.87. Haul row now shows 0.187/0.148/0.208 with E1045/E1046 as the diesel inputs; E1052 labelled EXTERNAL-UNVERIFIED; PA rows cite E907 inputs and B5 Test 1. Kept rows unsplit. |
| R2-cod_4-09 J.2 rounding and perimeters | agree | The (226.764, 226.781] Mst interval is labelled a consistency witness under KAT-AGG-14's joint constraints, not a measured tonnage; $8.66 GAAP GP now cites audited C059 instead of "not yet a case row"; Arcosa split sourced to R8; Knife River's sold-volume inclusion marked [U]. |
| R2-cod_4-10 J.4 remedy status | agree (amended) | R8 shows the NJ consent approved 2026-10-22 with the acquirer TBD, so the row says "to be divested", not "divested" (E1039's digest overstates). Pounding Mill gains its WVDOT-qualified basis, the four counties and the vertical theory. Added the §26 rule: verify entry, closing and what moved before modelling a remedy as an asset transfer. |

**Wholeheartedly agree:** 02, 04, 06, 07, 09, 10. The C036 mis-citation and the "13–48" rounding were real errors;
the Appendix I exit grammar omitted exit 2 and contradicted the generated owners.

**Somewhat agree:** 01, 03, 05, 08: right corrections, but the diffs dropped useful detail, which was kept.

**Disagree:** none.

Tooling note: `planning/tools/reflow.py` now keeps inline code spans unbroken and rewraps any block with a split
span; P01's J1–J6 commands were rewrapped so each command sits on one line.
