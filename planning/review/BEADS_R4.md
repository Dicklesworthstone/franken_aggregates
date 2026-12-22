# Bead polish round 4: reality check of 2026-12-22

Reviewer: JadeGlacier (Claude Opus 5.6). Checked commit: `d5a849b`. Findings and reasons are in
`REALITY_CHECK_2026-12-22.md`. This file logs what each round changed. All bead edits were made with `br`. Nothing here is an
independent receipt.

## Result

| Measure | Before | After |
|---|---|---|
| Beads | 141 | 161 |
| Open beads with nothing blocking them | 1 (BD-018.01) | 14 |
| Longest serial chain to M0 exit (BD-025) | 22 | 18 |
| Longest serial chain to the wedge (BD-041) | 27 | 20 |
| Longest serial chain to M1 exit (BD-044) | 32 | 25 |
| Dependency cycles | 0 | 0 |

"Before" for the chains includes the first ten beads of this review. No milestone exit lost a requirement.

## New beads

| Bead | Why it exists |
|---|---|
| BD-001.03, BD-001.04 | One exact Rust version; `main` passes its own checks |
| BD-006.01, BD-008.01 | Missing contract types and ledger evidence. Both can start now; they were hidden behind a parent's receipt |
| BD-018.03, BD-018.04 | Per-run mirror manifest, anchored daily (deferred at first, open since the owner decided); sources blocked by a terms page |
| BD-019.04 to BD-019.08 | Found by running real files: MSHA quoting, PA workbook, PDF tables, stored rows and claims, JSON-table route |
| BD-027.03, BD-032.01, BD-035.03 | Libraries that a consumer needs without the rest of the parent |
| BD-055.01 | First quarry run, at depth 13. The finished slices (BD-055) are at 21 |
| BD-068.02 | e2e scripts run, and record the exit they observed |
| BD-048.01 | Outside time proof, daily manifest, witness service. A signed time was never compared with any proof |
| BD-019.09 | What withheld cells and missing meters still give away. The one-line rule misses leaks |
| BD-010.01 | Every schedule of the intake program. The harness only required more than one order |
| BD-037.03 | A ceiling no policy can beat. BL-A7 had no definition |

## Ambition rounds on the plan document

1. First draft: findings and one bead per gap.
2. Rewrite in place: a row for each goal, anti-goal and M0 exit stage; real files run through the pipeline; the critical path
   read edge by edge; rounding and withheld-cell limits on table checks; conservation proved on the T0 card instead of sampled.
3. Rewrite in place: the compile failure, two more edges on the M0 path, the edges tested and kept, corrected counts.
4. With `alien-artifact-coding` and `alien-graveyard`: six method cards, each tied to a failure found in the code or beads, and the owner decisions.
5. An attempt to break round 4. Block headers replaced the randomness beacon, the withheld-cell audit now measures ranges, the public log was added,
   and two ideas were dropped. Result: four new beads and 17 amended ones.

## Refinement rounds

| Round | Method | Found and changed |
|---|---|---|
| 1 | Script over all beads: text against edges, tests, e2e, labels, milestones, priorities | 15 edges missing from bead text; BD-019.06 was P1 while three P0 beads waited for it; two beads without a dependency section; BD-012 and BD-022 waited for a receipt on a help command that already works |
| 2 | The M1 critical path, edge by edge | One more candidate, BD-031 on BD-027.02. Removing it saves nothing and loses a real input. Kept |
| 3 | Script: refusal exits and verbs against the registries, script files against the tree | No wrong exit code in any bead. 7 M0 beads name a script that nobody has written; now listed in BD-068.02 |
| 4 | Manual read of the closing chain and the wedge beads; first remote test result | `gate_geo_04_case.rs` does not compile, so the verifier crate's tests never start. Added to BD-001.04; noted on BD-052 |
| 5 | Script: every cited chain "A → B" against the graph, and every type against the bead that builds it | `TripTrace`, `TripId`, `OfferedLoadId` and `ReservationId` were built only in a capability child that no exit bead may wait for. Split out as BD-035.03. Three beads claimed or credited the wrong owner for the §24.4 evaluation types. Four stale chains corrected |
| 6 | All four scripts again | Nothing left to change before the new ambition rounds |
| 7 | AGENTS.md against the new beads | Two M0 beads lacked the receipt rule for beads without a BD-013 edge. The witness service needed a stated, narrow exception to the web-access rule |
| 8 | Full read of the five new or rewritten beads | Three design faults: the ceiling check could never fire; 24 hours of notice is too short with daily manifests; the release history had no audit method. New check of the last one: 250 tables, 0 disagreements |
| 9 | Reachability of every new input; plan lines changed today against every quote in every bead | BD-036, BD-037.02 and BD-056 still quoted replaced plan text. The first two would have drawn worlds before the freeze |
| 10 | Scripts, cycles, lint, `bv`, quotes and longest chains again | Nothing to change. 0 cycles, 0 lint warnings, 0 outdated quotes; chains still 18, 20 and 25 |

Left as they are, on purpose:

- BD-045, BD-046 and BD-047 are open while their children are deferred. The rolling-wave plan splits them at each milestone.
- 17 children are not awaited by their parent. They are capability or follow-on children (§46.3).
- BD-019.06 does not wait for BD-019.09. Until the audit is used, it publishes only cells that the source printed.
- BD-024.03 mentions refusal code 999. It is a planted control.
- BD-055 is not awaited by the M1 exit. §45.3 registers its three slices as capabilities.

## Mistakes in this review, corrected

- The first bead set told every M0 script to use the shared step logger. Seven bootstrap beads must use their own.
- BD-019.06 first ignored that one withheld cell can be computed from its line total.
- A draft of BD-001.04 said `check-rider admit` refuses the lock file. Only `resolve` does.
- The plan document said ten identity types were missing. It is eight.
- §8 of the plan document lists the mistakes found in ambition rounds 4 and 5 and in refinement rounds 7 to 9.
