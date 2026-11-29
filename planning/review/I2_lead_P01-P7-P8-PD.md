# I2 — lead integration of R2-agy_1 into P01, P7, P8 and PD (plus P2, P3A, P5, PA seams)

Review: `planning/review/R2_agy_1_on_P01-P7-P8-PD.md` (6 changes). Integrator: lead operator. Premises were
checked against the home sections (P2 §13.7, P3A §16.7, P3C §§24.8, 27.8, P5 §§32.8–32.9, P6A §§35.7, 36.4,
P7 §41.2), `GEN_registers.md` and `MOR_CLAIMS.jsonl` (C037, C040). Backups: session scratchpad `*.pre-r2agy1.md`.
The three P8 diffs overlap on the same table, so they were merged cell by cell with the new
`planning/tools/merge_review_diff.py` (0 misses), then amended by hand.

| Change | Decision | What was done or why not |
|---|---|---|
| R2-agy_1-01 exit fallbacks | agree (amended) | Every non-`none` exit fallback in §45.3 is tagged `narrow:` or `date moves (…)`; mixed rows name which failure narrows and which moves the date. §45.1 rewritten: a `narrow:` receipt closes a milestone only with its own independent receipt and the failed verdict kept; mixed rows are defined; home Failure columns name containment. The safety list keeps GATE-AUTH-05's write/visibility breach and GATE-LIC-01's LICENSE mismatch (the review had dropped both) and adds a one-line Why. P5 §32.9's GATE-GYM-01 cell now says "Discovery only; date moves". |
| R2-agy_1-02 missing stages | agree (amended) | Staged INT-NUM-001, GATE-SEAL-01 M1, GATE-AUTH-05 M2–M3 (WP-26), the WP-24 DecisionCard route, GATE-SCOPE-01 M2–M4, GATE-VERIFY-02 M1–M4 and GATE-VERIFY-03 M1–M4; GATE-TWIN-DEC-01 now BD-045, BD-046. Amended INT-NUM-001: P6A §35.7 names a fallback (on divergence keep a fixed witnessed thread configuration), so its rows are mixed rather than `none`; the M1 stage is split between the LP owner (WP-14/BD-031) and the WLS owner (WP-13/BD-029), because a single BD-031 row would leave WLS parity unowned. Added the M1 seal row to P5 §32.9's table. |
| R2-agy_1-03 WP graph | agree | GATE-LEDGER-01 (deployed) moves to WP-15 (BD-035 had two owners); BD-017 is WP-02 in §46.2 and in `plan_to_beads.py`; WP-06 depends on WP-04; BD-019 depends on BD-008; WP-25 uses `fquarry-authz` and depends on WP-09; §46.3 matches §47; done-when cells name their gates. P2 §13.7's sentence now says WP-15/BD-035, composed by WP-17. |
| R2-agy_1-04 J1/J2 verbs | agree | J1 names `gym confirm status` and `gym confirm receipt` (P5 §32.8 L316–317). J2 keeps `plant evaluate-slate` for one regime on one parcel and adds `campaign plan` for the LP and its one-sided duals (P3A §16.7 L669–671). Applied by hand: the J1–J6 rewrap had moved the anchors. |
| R2-agy_1-05 P01 facts | agree (amended) | Energy row now $0.03–$0.25/st = $0.06–$0.50M/yr with the exact corners (C037). C040's basis stated inline, including "fixed spend and mix unchanged" from the claim text. ADR-NAME-01 → OPEN-NAME-1. §6.3 realigned; §45.2's own Exit-criteria column had the same defect (M2–M4 flagships listed as exits), so it now separates exits, capability targets and monitors to match §45.3. |
| R2-agy_1-06 IDs | agree (extended) | ADJ-X5 → ADJ-X1-6 in PD D.3. KAT-04/16 → KAT-AGG-04/16 in P7 and P8, and also in PA (KAT-16) and P3A (KAT-03, KAT-05, KAT-05/11/12), which the review did not scan. P3A received only the ID substitutions, without a reflow, because cod_3 is reviewing it. |

Also applied in this pass: cod_4's six "P8 rows requested" from `I2_cod_4_P2.md` (GATE-CLAIM-01, GATE-SURF-02,
GATE-FCST-01, GATE-GEO-04, GATE-LEDGER-02, GATE-FCST-02 scopes and BD-006/020/024/041/050/052 done-when cells).

**Tooling.**
- `plan_to_beads.py` now fails on a bead owned by several work packages and on a cycle in the induced WP graph. It
  notes any induced WP edge that the §46.2 Depends-on column does not imply transitively. Current result: 52 beads,
  125 stage rows, 124 edges, no WP cycles, no multi-owner beads, no undeclared WP edges.
- `assemble_plan.py` now lints INT stages as well as GATE stages. As a negative control, a scratch copy without the
  INT-NUM-001 rows reports "STAGE missing for registered INT-NUM-001".

**Wholeheartedly agree:** 03, 04, 06. The WP cycles, the J2 verb mismatch and the broken ruling id were real
defects.

**Somewhat agree:** 01, 02, 05. The diagnosis was right each time. The diffs needed the mixed-row definition, the
INT-NUM-001 fallback and WLS owner, and the same fix in §45.2.

**Disagree:** none.
