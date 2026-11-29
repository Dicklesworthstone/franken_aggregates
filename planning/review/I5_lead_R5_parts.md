# I5 — lead integration of the R5 part reviews (cc_1 … cc_4)

Inputs: `R5_cc_1_on_P6A-P6B.md` (9 changes), `R5_cc_2_on_P3A-P3B.md` (5), `R5_cc_3_on_P5-P2.md` (7) and
`R5_cc_4_on_P3C-P4.md` (11). Reviewers were fresh Claude contexts that had not written or integrated these parts. All
32 changes: 0 structural, 10 major, 22 minor. Diffs applied with `merge_review_diff.py` in the order cc_2 → cc_3 →
cc_1 → cc_4; the hunks it could not place (same-id table rows and pure insertions) were applied by hand.

| Change | Decision | Notes |
|---|---|---|
| R5-cc_1-01 | agree | KAT-AGG-19 split into a local roster half that runs at `455fd0fd` (BD-016, BD-042) and a native half `Ineligible` until a manifest-capable pin; equal-gross swap fixture (172,500 both ways, checked); re-pin reruns KAT-AGG-16. P6A, P7 §40.1, P8 rows and beads. |
| R5-cc_1-02 | agree | P6B now names FQUARRY-REF-460/462 in INV-DATA-2, G-DATA-CONF, the refusal table, recovery list, GATE-DATA-01 and F.4; tombstone propagation bound to P2 §13.4. This was a seam row marked done in IE1 that had not landed. |
| R5-cc_1-03 | agree | §229.1303 summary tables for the large issuers, Ex.96 only where filed (TTAM, USLM); typed `NoneIndividuallyMaterial` selection; `SourceObservationClass` defined; P4 `PropertySelectionScope` and `IssuerDisclosureSelection`. |
| R5-cc_1-04 | agree | KA-AGG-33 exact fixture (2.0 % vs 20.0 %, checked) and seven lineage controls; P4 variant renamed `SharedSamplingUnit`. |
| R5-cc_1-05 | agree | Statutory floors are constants; a row that supplies a floor fails strict decoding. |
| R5-cc_1-06 | agree | Rider failure on a local model route is 269; 535 covers broker, endpoint and canary. P6A, P5. |
| R5-cc_1-07 | agree | GATE-SCOPE-01 lists 12/12 numbered negatives; P8 M0 row carries the count. |
| R5-cc_1-08 | agree | GATE-MATDB-01 date-moving classes are licence, confidentiality, custody or integrity in P6A and P8. |
| R5-cc_1-09 | agree | Two broken P6A sentences repaired; PH H.1 `lifts.toml` home is §37. |
| R5-cc_2-01 | agree | BD-061 depends on BD-034 only; BD-035 depends on BD-061 and carries the deployed stage; GATE-HAUL-02 row names both beads. No cycle (generator check). |
| R5-cc_2-02 | agree | WP/BD on the six E1 gate headings in P3A/P3B; GATE-PLANT-04 fallback completed. |
| R5-cc_2-03 | agree | P3A GATE-MATDB-01 points at the §37.7 classes (consistent with cc_1-08). |
| R5-cc_2-04 | agree | INV-QUAL-5 names §20.4's `ConditionalPromise`. |
| R5-cc_2-05 | agree | INV-DISP-5 cites §24.5 INV-STUDY-2 and G-STUDY-2. |
| R5-cc_3-01 | agree | Public commitment context is menu-invariant; exact length enters the preimage only; unequal-length PX-AGG-24 pair; G-COMMITMENT-1 recomputes contexts; `CasPublication` holds `PublicHidingCommitment` (no M0→M1 back-edge); `SealedOpening` replaced. |
| R5-cc_3-02 | agree | P5 §33.9 restates the §45.3 mixed fallbacks for GATE-AUTH-05/06. |
| R5-cc_3-03 | agree | New M4 GATE-GYM-03 inference-route stage (PX-AGG-01..25, WP-37/BD-047); BD-038 and BD-041 depend on BD-060. |
| R5-cc_3-04 | agree (preferred fix) | Weather episode runs at M2 on the GATE-WASH-02 witness; eleven M2 episodes. |
| R5-cc_3-05 | agree | BD-063 depends on BD-059; GATE-LEDGER-03 M1 uses registered fixtures, not a field workload. |
| R5-cc_3-06 | agree | WP/BD on the E1 gate lines in P5 and P2 (same-id rows placed by hand). |
| R5-cc_3-07 | agree | `EvaluationEvidence` on the season and research receipts (by hand); KA-AGG-28 cited to §18.8/§21.8; `ReceiptRef`. |
| R5-cc_4-01 | agree | INV-STUDY-2 keeps the universal design/evidence match and requires exactly one frozen protocol (`EstimandAdmission`, `ConfirmationRequest` or `ComparisonSpec`). |
| R5-cc_4-02 | agree | GATE-ACCT-03 back to its ruled M1 scope; `bridge_identity` defined; liquidity fixture moved to the M2 GATE-MKT-03/PROC-01 side with actual/365 annual compounding stated ($90,781.91, checked by the reviewer). |
| R5-cc_4-03 | agree | Ordered nine-row `BoundDisposition` derivation table with boundary cases; KA-AGG-32 uses `ExactPhysicalScope`. |
| R5-cc_4-04 | agree | GATE-CAP-02 clean-room controls follow OPEN-CAP-4's state; the gate never requires admitting a room. |
| R5-cc_4-05 | duplicate | Same fix as R5-cc_2-05. |
| R5-cc_4-06 | agree | E1 gate homes in P3C name WP/BD and the P7 program kills; KA-AGG-29 4/4; P8 GATE-AUTH-03 row names KA-AGG-29. |
| R5-cc_4-07 | agree | G-ACCT-5 refuses 439 (exit 8) or 438 (exit 4) with remedies. |
| R5-cc_4-08 | agree | G-CAP-4 checks reserve schedule and regime-path identity (refusal 440). |
| R5-cc_4-09 | agree (merged by hand) | `DisclosedReserveResourceTable` as a filed claim; the §28 control sentence merges cc_1-03's division-support clause and this reserve-table clause. |
| R5-cc_4-10 | agree, count adjusted | GATE-TWIN-01 counts its property-support controls: 5/5, not 4/4, because cc_1-03 adds the `NoneIndividuallyMaterial` control beside cc_4-09's reserve-table control. |
| R5-cc_4-11 | agree | §27 card, plan and capital reads project `ReadCutEvidence`; stale support refuses 302 on dependent admission. |

## Tool changes

- `gen_registers.py` now fails on a cited registry ID that no PART-REGISTERS block or the spine defines (cc_4's
  recommendation). Negative control: reintroducing INV-STUDY-1/G-STUDY-1 in a scratch copy gives two DANGLING
  problems and exit 8. P6B's citation of franken_mining's own `RISK-17` is now written as a foreign reference.
- `check_adr_rationale.py` reads a *Why* paragraph that directly follows an ADR and treats a heading-defined ADR's
  section as its block; 14 genuine gaps were then labelled in P2, P3A and P3B (164/164 ADRs carry a rationale).
- `plan_to_beads.py` quotes the §6.5 program text into BD-054…056 and §40.5 into BD-057 (`EXTRA_SUBSECTIONS`).
- Known limit (cc_3-02): `audit_fallbacks.py` does not compare a mixed §45.3 row's triggers with the home text.

## Checks

registers problems=0 (incl. the dangling check); assemble exit 0, 15,998 lines; audit_surface 0 (453 commands);
audit_fallbacks 0 (93 exit stages); ADR rationale 164/164; beads=81 stage_rows=164 wps=38 edges=293, no cycles.
Plan file rewritten.

## Convergence

Structural findings per round: R1 28, R2 17, R3 10, R4 0, R5 2 (lead parts, from the E1 wave) and 0 across all four
part batches. R5's remaining findings were seam bookkeeping and precision. The parts are at steady state; one
cross-family confirmation pass on the lead parts follows (R6).

INTEGRATE R5 DONE parts applied=31 partial=0 rejected=0 duplicate=1
