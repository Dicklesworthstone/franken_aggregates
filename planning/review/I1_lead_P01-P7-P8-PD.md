# I1 — lead integration of R1-cod_4 into P01, P7, P8 and PD

Review: `planning/review/R1_cod_4_on_P01-P7-P8-PD.md` (12 changes). Integrator: lead operator. Every numeric premise
was recomputed with `python3 -I -c`, and every ID, verb and flag was grepped in its home part and in
`GEN_registers.md`. After integration, `gen_registers.py` reports `problems=0`. `assemble_plan.py --draft --check`
passes, and its only missing appendix is C.

| Change | Decision | What was done or why not |
|---|---|---|
| R1-cod_4-01 exit criteria bound to gate stages | agree | §45.1 doctrine rewritten: exit, capability and monitor treatments; a fallback narrows scope through its own receipt and never converts a failure. §45.3 is now a hand-authored exit-stage register: 103 rows; 70 of 70 registered gates staged; WP, bead and fallback on every row. `assemble_plan.py` reads it directly and lints unknown ids, treatments, WPs and beads, unstaged gates, and stages claimed later than the defining text. A mutated-copy negative test caught all seven planted defects. §46.1 names one accountable owner per WP. BD-025 and BD-044 bind the exit rows. Recorded as ADJ-R1-2. |
| R1-cod_4-02 Day-1 clocks and M0 fixtures | agree (adapted) | Day-1 roster bead BD-048 starts outside the build chain; BD-020 imports its exact bytes. The Week-1 capture (BD-018) is separate from its Week-2 GATE-DATA-02 audit. WP-03/04/06–11 and BD-001, BD-009–BD-012, BD-016, BD-018–BD-021 and BD-024 adopted. The M0 row keeps the explicit crate list instead of a pointer to §S9. |
| R1-cod_4-03 M1 wedge through the company cell | partial | WP-12–WP-19, WP-28 (shared cell and obligations, in `fquarry-core::authz`) and WP-29 (identity and world controls in `fquarry-market::public`) adopted, with BD-026–BD-043 and BD-049–BD-051. §46.3 now states precedence only. Adapted: GATE-FCST-02 is a `capability` with the KILL-FCST-1 descriptive fallback, not an exit. GATE-GEO-04, an M0–M1 window, got its own bead (BD-052) so that the M0 bead BD-019 does not carry it. |
| R1-cod_4-04 later admissions and narrower releases | partial | M2–M4 rows, decision points, WP-20–WP-27 and the epic split rules adopted. The synthetic company tier stays independent of the tenant; posted-book scope depends on WP-26. In P01 §6.1 the acceptance-target, water/fines closure and FA-2 book-status wording was adopted, but the concrete flagship scope (≈ 1–3 Mst/yr, rivals within 15–40 mi, 100–200 mi lane, 20-year reserve), which the diff dropped, was kept. |
| R1-cod_4-05 verify against an independent definition | agree | ADR-VERIFY-01 binds a verifier-owned trust root (§34.7): expected roster, terminal position, comparison rule, runner digest, typed argv. ADR-VERIFY-04 gives proof-scope labels for deterministic controls. `VerifyBundle` gained `registered_stage` and `coverage_witness`. INV-VERIFY-2 distinguishes a gap (Fail) from a witnessed information shortfall (Pending). The verbs table matches P5 (`fquarry-verify bundle --trust`, `fquarry gym verify --receipt`). Kept: the five-errors FACT, which is anchored to App. A, and the FA working-tree FACT, re-anchored to ADJ-X7-1. |
| R1-cod_4-06 registered statistical unit and request index | agree | ADR-VERIFY-02 registers each gate's design. `OperatingCharacteristic` is now an enum (Deterministic / Statistical, keeping the two pass probabilities). PX bounds are per case. α is spent by request, with an intersection-union test across stresses. The clustered-design premises are stated. Compendium rows and PD D.8 updated. Recomputed: 0.000455 at request 10; 197·13.45/250 = 10.60 and 238·50.8/250 = 48.36 days; 339.7 effective items at 46/month. |
| R1-cod_4-07 fallback at the point of failure | agree | GATE-VERIFY-03 runs per reached stage. KILL-PROG-FA invokes KILL-FA-BRIDGE immediately. KILL-PROG-MATDB distinguishes loader failure from upstream refusal. KILL-PROG-SHADOW narrows through KILL-FIELD-1 and keeps public ceilings. The cascade row for KILL-PLANT-PROMOTE is scoped to the affected archetype. The KAT-16 row is labelled sizing, to be re-measured at the pin. |
| R1-cod_4-08 unit economics and inversion | agree | Applied before this log: P01 §1.1, §2.1–§2.3 corrected to the audited C027–C067 claims. The over-hedged inversion wording was rejected because audited C049–C053 support the horizons. |
| R1-cod_4-09 callable journeys and fallback contracts | partial | J1–J6 rewritten to the home verbs (P3A, P3B, P4, P5), all grepped. J2 adds the `--ship-at` flag that `quality evaluate-use` requires, which the diff omitted. BET-1/2/3/5/6/7/8, GOAL-4/8, the wet-payload fixture (25 wet st at 6 % = 23.5 dry st, P3B §20.3) and L5 adopted. **Rejected:** removing `PassSelfVerified`. P5 §32.9 and P6A §36 use it as a state, so ADJ-R1-3 adds it to P7's `GateVerdict` instead (five states, only `Pass` counts). |
| R1-cod_4-10 material flow and single lot allocation | agree | D.3 uses the visible fresh-feed bypass form. Equivalence to (I − C)(I − BC)⁻¹ f was verified by the push-through identity. Kept the FrankenSim mass-loss fact the diff dropped. D.4 allocates each stream once through shares, with explicit overflow/disposal, lot balances and separate duals. Case D/E semantics are unchanged. |
| R1-cod_4-11 covariance through density and bounded WLS | agree | D.1 carries Cov(V, ρ). Recomputed: 5.2202 %, 5.2207 %, 6.0208 % at ρ = .60. D.2 uses a constrained step with no clipping, a rank-aware linear form and a calibrated boundary statistic. The p ≈ 0.0022 vs 0.13 fixture is stated as evidence for full covariance only. |
| R1-cod_4-12 bridge-table parity and economic bases | agree | D.5 haul in hours with payable mass and separate freight bases. Bridge table: nearest 500 lb, ties down, recomputed: (3, 9) 42,750 → 42,500; (4, 20) 55,333⅓ → 55,500. The 658.17(e) exception is stated per tandem. D.6 gains a feasibility-first regret, P(H\|−), net EVSI and the r = 0 EAA limit. D.7 separates book units of production from the 26 CFR 1.611-2(a) tax computation. P7 rows and BD-034 updated. The "rulings challenged" item was accepted as ADJ-R1-1. |

**Wholeheartedly agree:** 01, 05, 06, 07, 08, 10, 11, 12. The stage register (01) and the independent verifier
definition (05) are the most important: without them a milestone could close on a fixture that stands in for the
deployed gate, or on a bundle that omits a case.

**Somewhat agree:** 02 (the crate names stay explicit), 03 (FCST-02 is a capability; GEO-04 got its own bead), 04 (the
flagship scope details stay), 09 (J2's flag fixed).

**Disagree:** the part of 09 that removes `PassSelfVerified` (ADJ-R1-3).

**Seams forwarded to other integrators:**

- P6A §36 `enum GateVerdict` lacks `Ineligible`; align with P7 §40.5 and ADJ-R1-3.
- P3B §20.8 GATE-HAUL-01 should name both FHWA rounding directions (ADJ-R1-1).
