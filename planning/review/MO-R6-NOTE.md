# R6 note — steady-state confirmation

Round 6 confirms convergence. Round 5 produced 0 structural changes across the four part batches and 2 in the lead
parts, and all of them are integrated (`planning/review/I5_lead_P01-P7-P8-PD.md`, `planning/review/I5_lead_R5_parts.md`).
Read `planning/review/MO-PLAN-REVIEW.md` first; this note narrows it.

1. **Check that R5 landed.** For each R5 change that touches your parts, confirm the part text now says what the
   integration log says. Name any change that is missing, half-applied, or contradicted elsewhere.
2. **Stage register and beads.** P8 §45.3 rows, §46.2 work packages and §47 beads must agree with the home text on
   milestone, treatment, fallback, WP and bead, and the bead dependencies must let each bead consume what it needs.
   `python3 -I planning/tools/plan_to_beads.py` (run from `planning/`, output under your scratch directory) builds
   the graph and fails on cycles.
3. **Report only what would change an implementation.** Structural and major findings, plus a minor finding only if
   an agent following the text would build the wrong thing. If your parts are sound, a review with zero changes is
   the correct and expected result. Do not pad.

The output name, format and DONE line are those of MO-PLAN-REVIEW with `<R>` = 6.
