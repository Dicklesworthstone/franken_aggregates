# Round 2 integration · cod_2 · P3C

Applied five proposals in full and two in part. Closed all six P3C rows in `SEAMS_OPEN.md`.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R2-agy_2-01 | partial | Applied the stage assignments, independent verdicts, and §45.1 fallback rules. Kept the tenant pilot in GATE-AUTH-05 as its own M2–M3 capability per current P8. Made the WP-24 DecisionCard projection a distinct M2 GATE-SURF-02 exit. Paired FA with the registered pin-conformance stages and kept the M4 company and book claims separate. |
| R2-agy_2-02 | agree | Distinguished ordinary `PostEntry` dimensions from the six-field feed-detail schema, supplied both CDTFA examples, and moved `EconomicEvent::effective` to `ObservationTime`. |
| R2-agy_2-03 | agree | Carried one exposure through the §21.4 and §33 lifecycle. Bound the WP-21 FA-2 transfer and settlement roster to the Sim fold and KAT-AGG-11. |
| R2-agy_2-04 | agree | Added the scoped machinery repair hold and a separate return-to-service predicate. Typed the due time as `ObservationTime` and added the repair control outside the existing fixed denominators. |
| R2-agy_2-05 | partial | Supplied executable refusal argv, including the full current §31.7 selectors and a pinned-cut default for `decision inspect`. The added SA-09 seam requires an explicit `acct close --as-of` cut and fresh resolution before remedy generation for stale preparations. |
| R2-agy_2-06 | agree | Added the eight ADR rationales covering shared limits, effect identity, fold throughput and conformance, margin elimination, tax inputs, comparable project cash, retained networks, and desk/company qualification. |
| R2-agy_2-07 | agree | Aligned §26.4 to §14.5's separate registrant denominators, same fiscal year-end and qualified-person summary, and unknown summary materiality on unsupported site-only evidence. |

- **Wholeheartedly agree** — R2-agy_2-02, -03, -04, -06, -07.
- **Somewhat agree** — R2-agy_2-01, -05.
- **Disagree** — None.

## P8 rows requested

None. P8 §45.3 already registers GATE-AUTH-05 stage 3 at M2–M3 (WP-26 / BD-046) and the DecisionCard
service at M2 under GATE-SURF-02 (WP-24 / BD-045). The other P3C stages fit the existing rows and §45.1.

## Seams forwarded

- P4 §§31.6–31.7, SA-18. Give the information-cut and proof-gap readouts explicit home signatures or
  retain the full-selector forms P3C emits. All bound computations keep the case, baseline, loss budget
  and known-at selectors.
- P5 §33.8, SA-11. Pass `--as-of <cut>` in the `desk brief` remedy. §33.9 can record the separate
  tenant GATE-AUTH-05 stage 3 and the mixed M2 exit rule. §34.8 can add the WP-24 GATE-SURF-02
  DecisionCard exit beside the existing WP-22 MCP exit.
- P6A §39.6, SA-09. Pass the authorized evidence cut in the 502 close remedy. §39.7's prior-gate language
  should continue to require separately qualifying pin, spike, tenant-close, and release receipts for M4
  book status. An M0 or M1 narrowed workpaper receipt proves only its own scope.

## Seam closure and verification

- SA-09 and SA-11 now include explicit authorized cuts. The accounting recovery path resolves a fresh cut
  for a stale preparation. All five P3C response projections bind the §§9.4 and 12.4 exact decimal-string
  codec. The remaining three seam rows are implemented in §§23.3–23.8 and §§25.4–25.8.
- Verified the repair and test exception, the $900 / $100 / $110 tax measures, and the separate 10%
  summary denominators against primary sources.
  [30 CFR §56.14105](https://www.ecfr.gov/current/title-30/section-56.14105),
  [CDTFA Regulation 1628](https://cdtfa.ca.gov/lawguides/vol1/sutr/1628.html),
  [17 CFR §229.1303](https://www.govinfo.gov/content/pkg/CFR-2025-title17-vol3/pdf/CFR-2025-title17-vol3-sec229-1303.pdf).
- Verified the feed-detail whitelist in `crates/fa-cli/src/external_subledger.rs@455fd0fd`. Recomputed
  8,168 / 8,241 / 9,409 canonical bytes for 111 / 112 / 128 minimal rows against the 8,192 B cap.
  The historical X7 binary results remain diagnostics. Runtime conformance at the pin is a target.
- Ran `b8_money_checks.py`, the arithmetic portion of `x7_agy2_b8_audit.py`, and fresh isolated Python
  checks for the tax measures, obligation deadline, company cap, and FA-2 transfer fixture. Both transfer
  prices give $840 external COGS, $560 retained stock and one $200 carrier settlement.
- Register generation returned 0 problems for 740 IDs across 19 parts. Draft and strict assembly found all
  48 sections and 10 appendices. P3C preserves its register IDs and meets the 118-column limit.
- `python3 -I planning/tools/audit_surface.py` found zero P3C use-site findings. The plan-wide run returned
  exit 3 with 22 findings in other parts, including the P6A remedy that cites the P3C command contract.
