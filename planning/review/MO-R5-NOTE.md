# R5 note — reviewing the E1-integrated plan

Round 5 follows the integration of an external deep review (E1). Read `planning/review/MO-PLAN-REVIEW.md` first; this
note adds four things.

1. **Check the E1 integration of your parts.** Read ADJ §13 (ADJ-E1-01 … -50) in
   `planning/brenner/analyses/ADJ_lead_X1-X8.md` and the row for your parts in `planning/review/EXT1_ASSIGN.md`.
   For each ruling assigned there, say whether the part now implements it concretely: typed contract, invariant,
   guard or refusal with its exit code, gate with milestone and §45.3 row, known answer with exact arithmetic,
   *Why:* line. Recompute every new fixture with `python3 -I -c`. Flag any place where an extension is presented
   as already demonstrated. The integrator's report is `planning/review/IE1_<pane>_<part>.md`, but judge the part text,
   not the report.
2. **Seams.** Every row under "E1 seams" in `planning/review/SEAMS_OPEN.md` is now applied (`done (I5_lead)`; the
   change log is the "E1 seam pass" section of `planning/review/I5_lead_P01-P7-P8-PD.md`). Check that the rows for
   your parts landed correctly in the part text, and flag any seam the list misses. Do not re-propose an applied row.
3. **Stage register.** P8 §45.3 rows and §47 beads for your gates must match the home text: milestone, treatment,
   fallback, WP and bead. Name both sides of any mismatch.
4. **Steady state.** This round also tests whether the plan has converged. Grade severity honestly. If a part is
   sound, a short review with few or no changes is the correct result. Do not pad.

The output name, format and DONE line are those of MO-PLAN-REVIEW with `<R>` = 5.
