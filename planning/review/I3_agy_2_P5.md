# Round 3 integration for P5 (agy_2)

Review integrated: `planning/review/R3_cod_1_on_P5.md` (11 changes) plus all 7 open P5 rows in `planning/review/SEAMS_OPEN.md`. Part modified: `planning/plan_parts/P5.md` only. Rulings `ADJ-X1..X8`, `ADJ-P-1..12` and `ADJ-R1-1..3` verified in force.

| Change | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| R3-cod_1-01 | agree | Added optional `[--show-power]` to §32.8's `fquarry forecast lanes` projection and tested visibility parity with/without `--show-power` under M0 `GATE-SURF-01` (§34.8). Clears `SA-04`. |
| R3-cod_1-02 | agree | Added optional `[--show-flip]` to §34.7's `fquarry claim explain` row and added the §8.6 `FQUARRY-REF-202` executable remedy and opaque hidden-reference control to §34.8. Clears `SA-05`. |
| R3-cod_1-03 | agree | Updated §33.7 `FQUARRY-REF-303` to `fquarry desk brief --as-of <cut>`, tightened `FQUARRY-REF-309` to `fquarry doctor --json`, and added scoped prose below the table for optional cut omission and visible-reference `claim explain --ref <id>` (matching `P3C` §23.7). Clears `SA-11`. |
| R3-cod_1-04 | agree | Aligned §32.9's gym gate table with `P8_lead.md` §45.3 (`date moves` vs `narrow:` fallbacks, separate M0/M1 `GATE-SEAL-01` witnesses, M2/M4 `GATE-GYM-03` capability rows), preserved BL-A6/BL-A4 vs BL-A2 in `Baseline discrimination`, and aligned `KILL-WEDGE-DISC` (§32.10) to the `H-B5-C` micro-wedge narrowing receipt. |
| R3-cod_1-05 | agree | Added concise, decision-grounded one-sentence `**Why.**` rationales to all 15 P5 ADRs (`ADR-GYM-01..04`, `ADR-SEAL-01`, `ADR-AUTH-01..06`, `ADR-SURF-11..14`). |
| R3-cod_1-06 | agree | Independently recomputed `p^4 × P(Bin(16,p)≥14)` cubed at `p = .85/.90/.95/.98` → `.025/.139/.474/.776` (1-session `.2930/.5178/.7795/.9190`) via `python3 -I` and added the four-critical-task sensitivity to §34.8 `GATE-ROBOT-01`. |
| R3-cod_1-07 | agree | Aligned §33.9 and §34.8 gate tables with `P8_lead.md` §45.3, adding M2–M3 tenant-gated `GATE-AUTH-05` (`WP-26/BD-046`), the mixed M2 `GATE-AUTH-05` exit rule, M2 `WP-24/BD-045` DecisionCard `GATE-SURF-02` exit, and mixed safety-vs-usability/completeness fallbacks for `GATE-ROBOT-01` and DecisionCard `GATE-SURF-02`. |
| R3-cod_1-08 | agree | Applied §34.4 and §34.8 exact decimal-string codec requirements (`2^53+1`, `i128::MIN`, `1/u128::MAX`, negative decoder controls) and added the matching `FMT-ENV-1` projection sentence at §34.4 (`P5.md:1074` seam row) so all three `SEAMS_OPEN.md` sites (`:1036`, `:1074`, `:1164`) are covered. |
| R3-cod_1-09 | agree | Separated Week-1 priority mirror (§38) from Day-1 witnessed forecast tape (§11) in §32.1; bound commitment-bearing `ForecastRegistration` (§32.4), `--baseline` assertion + `FQUARRY-REF-221` (exit 6) (§32.8), `§11` registered omission treatment (§32.10), and `WP-09/BD-048, BD-020` Day-1 import/recomputation (§33.4). |
| R3-cod_1-10 | agree | Updated §32.5 paired replay to consume `§13.4`'s pinned RNG revision and five-tuple key/counter mapping (`realization`, `process`, `entity`, `stable scenario opportunity`, `draw slot`) with separated policy randomness and `GATE-LEDGER-02` (`§13.7, BD-041`) inserted-action and changed-opportunity controls. |
| R3-cod_1-11 | agree | Independently verified `tanh(Φ⁻¹(.95)/√9) = .4992334` and `B5 §6.6` (`r_req = max(.50, .499) = .50`, yielding power `.8299539 ≈ .830` at true `ρ = .70`, vs `.8307285` without the `.50` floor) via `python3 -I`; clarified the combined threshold in §32.10. |

## Wholeheartedly agree

- **01, 02, 03:** Cleanly resolved all three P5 surface-audit findings (`SA-04`, `SA-05`, `SA-11`) plus the incomplete `FQUARRY-REF-309` secondary remedy without breaking any home verb contract.
- **04, 07:** Brought every §32.9, §33.9 and §34.8 gate stage and mixed-fallback distinction into exact lockstep with `P8_lead.md` §§45.1, 45.3.
- **05:** Gave all 15 P5 ADRs crisp, non-tautological one-sentence rationales.
- **06, 11:** Both statistical recalculations were exact and fixed real reproducibility gaps (`GATE-ROBOT-01` joint critical-task pass rate `.474` vs `.790` at `p = .95`; `B5 §6.6` `max(.50, .499) = .50` floor explaining `.830`).
- **08, 09, 10:** Closed every P2→P5 forwarded seam cleanly (`exact decimal-string codec`, `forecast commitment / Day-1 capture / --baseline`, `paired draw-slot replay`).

## Somewhat agree

- None. (Two minor completions were folded in cleanly while applying `08` and `09`: covering the `:1074` `FMT-ENV-1` projection paragraph named in `SEAMS_OPEN.md` row 4, naming `BD-048` alongside `BD-020` at §33.4, and noting §11's registered omission treatment at §32.10.)

## Disagree

- None.

## SEAMS_OPEN.md rows closed

All 7 open rows under `## P5` (plus the P5-side `SA-05` pointer under `## P2`) were applied and marked `done (I3_agy_2)` in `planning/review/SEAMS_OPEN.md`:

1. `SA-04` (`forecast lanes [--show-power] --json` in §32.8 and M0 `GATE-SURF-01` parity check in §34.8).
2. `SA-05` (`claim explain --ref <id> [--show-flip]` in §34.7 and `FQUARRY-REF-202` test in §34.8; P2-side pointer also marked `done (I3_agy_2, fixed in P5)`).
3. `SA-11` (`FQUARRY-REF-303` remedy `fquarry desk brief --as-of <cut>` in §33.7).
4. Exact envelope codec across §34.4 (`:1036`, `:1074` projection) and §34.8 (`:1164` conformance fixture).
5. Forecast intake (`ForecastRegistration` commitment in §32.4, `--baseline` assertion + `FQUARRY-REF-221` in §32.8, §11 omission treatment in §32.10, `WP-09/BD-048, BD-020` Day-1 handoff in §33.4).
6. Paired replay (§32.5 pinned draw-slot mapping and `GATE-LEDGER-02` controls).
7. `GATE-AUTH-05` stage 3 (`WP-26/BD-046`) + mixed M2 exit in §33.9, and `WP-24/BD-045` DecisionCard `GATE-SURF-02` exit in §34.8.

## P8 rows requested

No new §45.3 stage rows are needed — every P5 stage row in `P8_lead.md` §45.3 already matches. One §46.2 WP-register sync is requested:

| Row in P8_lead.md | Requested change |
|---|---|
| `P8_lead.md:228` · §46.2 `WP-17` Stages cell | Add `GATE-SEAL-01 (M1)` alongside `GATE-GYM-01, INT-AS-001 (wedge), GATE-LEDGER-02, GATE-CLAIM-01 (trace)` so §46.2 agrees with §45.3 (`P8_lead.md:129`) and §47 (`BD-041`, `P8_lead.md:311`). |

## Seams forwarded

- None newly opened. The only remaining `audit_surface.py` finding referencing `P5.md` is `SA-22` (`FQUARRY-REF-310` meaning drift in `P3B.md:514` against the authoritative `P5.md:904, 1377` contract), which is already open under `## P3B` in `planning/review/SEAMS_OPEN.md`.

## Verification

- **Arithmetic (`python3 -I`):** Verified `R3-cod_1-06` (`p^4 × P(Bin(16,p)≥14)` cubed = `.025165 / .138852 / .473700 / .776073` at `p = .85/.90/.95/.98`) and `R3-cod_1-11` (`tanh(Φ⁻¹(.95)/√9) = .4992334`, `max(.50, .499) = .50` → power `.8299539 ≈ .830` at `ρ = .70`, matching `B5_wedge_data_premortem.md:339,350`).
- **Line width:** `P5.md` = `1,412` lines, max `118` columns, `0` lines `> 118`.
- **Registers:** `python3 -I planning/tools/gen_registers.py planning/plan_parts` → `rc=0`, `parts=19 ids=740`, `problems=0`.
- **Assembly:** `python3 -I planning/tools/assemble_plan.py --draft --check` and `--check` → both `rc=0` (`sections=48 appendices=10 missing=[] missing_app=[]`).
- **Surface audit:** `python3 -I planning/tools/audit_surface.py` → `0` findings located in `P5.md` (only 5 `P3B.md` findings remain in the repo).
