# Round 3 integration · cod_2 · P2

Applied four proposals in full and three in part. The P2 seam ledger has no open rows. SA-05 was already
closed by the P5 integrator, who registered and checked `claim explain --show-flip`. P2 uses that form.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R3-agy_2-01 | partial | Made the Day-1 commitment ledger-independent, with distinct byte manifests for distribution, baseline and inputs. BD-020 verifies the unchanged witness before attaching the import cut. Current P8 requires the full M0 exit. A verified missed-opportunity disposition can account for a due row while its forecast remains withheld. |
| R3-agy_2-02 | partial | Added `DirectedLaneId`, per-scope certificate collections and dated inapplicability witnesses. Used the current M0 artifact and M1 route-readback capability rows instead of the reviewed M0–M1 window. A well-formed stale restriction uses incomplete-proof exit 4. |
| R3-agy_2-03 | agree | Specified the two-field ratio codec, checked unsigned-magnitude reduction, wire exit 8 versus domain exit 3, three round trips and 14 exact-number negatives. Aligned the repeats and the WP-24 fallback with P8. |
| R3-agy_2-04 | agree | Added the counted-population type and explicit double-count refusal versus degraded alias result. Bound GATE-CLAIM-01 and GATE-CORE-01 to their exit stages and cited BD-005 as the companion money check. |
| R3-agy_2-05 | agree | Enforced the frozen comparator at intake and scoring, distinguished the registered omission fallback from a pending whole-cohort score, and labeled the M1 capability and the two monitors. |
| R3-agy_2-06 | partial | Typed the exogenous key and namespace, kept M1 open while target parity is pending, and clarified both ledger exits. Current P8 makes a GATE-AUTH-04 failure move the M0 date. Independently qualified local replay and history may continue. |
| R3-agy_2-07 | agree | Added a concise rationale to each of the 18 ADR paragraphs identified by the review. The three existing rationales were retained. |

- **Wholeheartedly agree** — R3-agy_2-03, -04, -05, -07.
- **Somewhat agree** — R3-agy_2-01, -02, -06.
- **Disagree** — None.

## P8 rows requested

None. The current §45.3 rows cover the two GATE-GEO-04 capabilities, the full GATE-FCST-01 and
GATE-AUTH-04 exits, and the WP-24 split between non-waivable failures and decision-evidence shortfall.
The exact decoder roster sits under the M0 GATE-SURF-02 row's existing decoder controls.

## Seams forwarded

- P5 §33.9 still lists a narrowed GATE-AUTH-04 exit. Update the milestone disposition to `date moves`
  and retain independently qualified local replay and history as containment.
- P6B §38.9 still lists the earlier Day-1 forecast fallback and single geography capability window.
  Its forecast exit needs every due row verified on the original tape. Its geography references should
  distinguish WP-08 / BD-052 at M0 from WP-15 / BD-053 at M1.
- P3C §27.8 describes the WP-24 fallback for service failures other than scope escapes. Align with the
  current §45.3 row. Envelope, effect and scope failures move the date. Only a decision-evidence shortfall
  can admit independently verified descriptive views.

## Verification

- Recomputed 50 st, 48 st and the 73 st double count, as well as 21.77243376 metric tonnes for 24 dry
  short tons. Recomputed comparator improvements −.12 and +.33 and the omission mean −.10. Exact
  binomial sums reproduced cutoffs 80/76 at the .05 boundary and 117/112 in the .07 sensitivity.
- The isolated reference decoder accepted 3/3 positive fixtures and rejected 14/14 numeric mutations.
  Confirmed that signed-minimum magnitude fits the unsigned type used for the GCD.
  [Rust `i128::unsigned_abs`](https://doc.rust-lang.org/std/primitive.i128.html#method.unsigned_abs).
- An illustrative manifest check confirmed that changing a post-import ledger head leaves the commitment
  stable while mutating bound bytes or the opportunity changes it. A separate key model confirmed that
  inserting a policy event leaves an exogenous draw key unchanged. The existing B7 agency probe passed.
- Register generation reported 740 IDs across 19 parts with zero problems. Draft and strict assembly
  found all 48 sections and 10 appendices. P2 retains all 99 register IDs and meets the 118-column limit.
- The surface audit returned zero P2 findings. The plan-wide run returned exit 3 with five findings,
  all sourced from P3B uses.
