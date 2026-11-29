# Marching order: Phase 5 cross-examination (X1–X8)

Session `RS-20261128-how-should-frankenaggregates-b`. Workspace
`/Users/jemanuel/projects/franken_aggregates/planning/brenner`. Coordination: ntm-inbox (no Agent Mail; never repair
it). Operators: † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split, ⊞ Scale-Check. You are the **attacker** of another
pane's pass, preferably from a different model family. The adjudicator is the lead operator (Claude), who re-checks
decisive premises.

| ID | Attacker | Target (author family) | Output |
|---|---|---|---|
| X1 | Codex | `analyses/B1_substrate_consumption_and_frankensim.md` (Gemini) | `analyses/X1_<pane>_on_B1.md` |
| X2 | Codex | `analyses/B5_wedge_data_premortem.md` (Gemini) | `analyses/X2_<pane>_on_B5.md` |
| X3 | Gemini | `analyses/B3_gym.md` (Codex) | `analyses/X3_<pane>_on_B3.md` |
| X4 | Gemini | `analyses/B4_markets_pricing_logistics.md` (Codex) | `analyses/X4_<pane>_on_B4.md` |
| X5 | Gemini | `analyses/B2_deposit_plant_product_state.md` (Codex) | `analyses/X5_<pane>_on_B2.md` |
| X6 | Codex (not the author) | `analyses/B6_national_metro_twin.md` (Codex) | `analyses/X6_<pane>_on_B6.md` |
| X7 | Gemini | `analyses/B8_money_capital_reserves.md` (Codex) | `analyses/X7_<pane>_on_B8.md` |
| X8 | Codex (not the author) | `analyses/B7_agency_assurance_surface.md` (Codex) | `analyses/X8_<pane>_on_B7.md` |

## Procedure

1. Read the target pass end to end, plus `intake/question_of_record.md` and
   `/Users/jemanuel/projects/franken_aggregates/MOR_CASE.md` (including its Verification Ledger). Read the other B passes
   (`analyses/B*.md`) enough to check consistency, but attack only your target.
2. **Locator audit.** Sample at least 12 of the target's FACT claims, favouring load-bearing ones. Open each cited
   `path:line`, command, probe script or URL and record VERIFIED / WRONG (with what the source says) / UNVERIFIABLE.
   Re-run any cheap command or probe script the target reports (probe scripts live in `deliverables/scripts/`; run
   Python with `python3 -I`). Never accept a number you have not reproduced or traced.
3. **Attack every SURVIVE verdict and every recommended design element.** Fire its falsifier with evidence, find a
   counter-example in code, data or a sibling plan, or show a hidden assumption that, if false, reverses it. A failed
   attack is a valid result: say so plainly.
4. **Check the KILL verdicts.** Was anything killed on weak grounds that deserves resurrection?
5. **Check integration against the other passes.** Known seams to test (add others you find):
   - crate map: B1 proposes 12 main crates through M1 (`fquarry-wire/core/claim/materials/ledger/plant/tally/market/gym/
     runtime/cli/verify`); B5 proposes M0 7 + M1 5 (`core/contract/ledger/runtime/sealer/verify/cli` then
     `recon/plant/market/world/gym`) and makes the sealer a crate; B2 and B4 propose modules
     (`contract/material, deposit, plant, inventory/recon, campaign`; `market::{qualification,demand,allocation}`,
     `logistics`, `dispatch`, `commercial`). Which boundary set is coherent, and is any crate unjustified at M0?
   - toolchain: B1 puts `main/` on `nightly-2026-08-31` while stating zero `#![feature]` in `fquarry-*` — what forces
     nightly (check asupersync 0.7.0's and the suite's `rust-toolchain`/features at the pins)?
   - real-world forecast lane: B3 leads with USGS state × commodity releases and BLS WPU1321; B5 says no national lane
     powers a skill claim within 24 months and only state DOT letting awards (installed-bid `Contract` measurand) can —
     yet installed bid prices are not quarry prices (MOR_CASE Part H). Which lane is decision-relevant and powered?
   - power arithmetic: B3 says 13/49 shipping days for FA-1 dispatch; B5 says 12.8–48.4; B5 raises the validity
     cohort to N = 12; R1/B3/B5 disagree on effective resolutions per year.
   - fidelity: B2's T0/T1/T2 tiers and promotion rule vs B1's own `WhitenCrusherSolver` in `fquarry-plant` vs B5's
     M1 plant scope.
   - identity: B4 binds source, site, lot, gate, legal entity and customer project as separate identities; B6's site
     spine and entity resolution must agree.
   - authority: B3's `PolicyArtifact`/`ConfirmationRequest`/`DecisionCard` vs B7's mandates, action classes and
     plan-of-record — the same objects or two?
   - money: B2 hands conserved physical quantities to B8; B4 models freight billing vs carrier cost; B8's freight
     presentation and inventory costing must consume them without double counting.
   - empirical claims to reproduce: B1's Whiten-on-`ClosedGrindingCircuit` mass error (21.3–28.3%) and TxDOT CRSQC vs
     BRSQC divergence (57/65 keys); B5's PA DEP productivity spread (limestone p90/p10 6.8×) and 85 uncensored USGS
     cells; B4's FA-1 ceilings ($240k / $600k / $360k per year); B2's LP duals ($0 / $1,763.59 / $2,850 per hour).
6. **Disposition table**, one row per target hypothesis or design element: ID | target verdict | your disposition
   (UPHOLD / DOWNGRADE / KILL / AMEND / RESURRECT) | decisive evidence | what the plan should do. Then list
   **decisive premises the adjudicator must check**, at most 8, each phrased as one cheap check.
7. Update the beads you dispositioned (from this workspace directory): append to the description with
   `br update <id> --description="<old description>\ncross_exam: X<n> <disposition> <one line>"`. On lock errors wait
   20 s and retry twice; if still failing, record dispositions only in your file.

## Rules

- All sibling repos and FrankenSim are read-only. Write only your X file, bead updates and probe scripts under
  `deliverables/scripts/`. Never delete any file. Do not run cargo builds (the build host is heavily loaded).
- No filler or praise. Target 15–35 KB. Invented citations are a hard failure; mark anything unverified **[U]**.
- When done, print exactly: `PASS X<n> DONE analyses/<file>`.
