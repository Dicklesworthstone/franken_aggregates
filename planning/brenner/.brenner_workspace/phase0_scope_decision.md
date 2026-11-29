# Phase 0 Scope Decision — RS-20261128-how-should-frankenaggregates-b

**Created at:** 2026-11-28T19:51:30Z
**Workspace:** /Users/jemanuel/projects/franken_aggregates/planning/brenner
**Question or target:** How should FrankenAggregates be architected as a bottom-up U.S. construction-aggregates simulation, national twin and agent gym on asupersync, the franken suite, FrankenSim and franken_accounting
**Mode:** fresh-question
**Roster:** squad
**Model mix:** cod:3,agy:2
**Robot mode:** on
**Coordination:** ntm-inbox
**Resume from:** (fresh start)

## Roster

(Filled in during Phase 2 by dispatch_onboarding step. Updated here as roster_changes occur.)

## Skill inventory

See `phase0_skill_inventory.json` for installed/missing helper skills + active fallbacks.

## Phase plan

Standard 10-phase loop per references/PHASES.md, adjusted for mode:
- All 10 phases

## Roster changes log

(Append entries here when panes are killed, restarted, or re-roled mid-session.)

## Fallbacks active

(Auto-populated from phase0_skill_inventory.json fallbacks_active.)

## Roster (actual, 2026-11-28T19:55Z)

tmux session `franken_aggregates--brenner` (`ntm spawn franken_aggregates --label brenner --cod=4 --agy=2 --no-user`):
pane 0 cod_1 B2 deposit/plant/product; pane 1 cod_2 B3 gym; pane 2 cod_3 B4 markets/pricing/logistics;
pane 3 cod_4 MOR_CASE verification ledger; pane 4 agy_1 B1 substrate/FrankenSim/naming; pane 5 agy_2 B5 wedge/data/pre-mortem.
Wave 2 (B6 national twin, B7 agency/surface/obligations, B8 money) to panes as they free up.
No Claude panes: the Claude account hit its weekly limit at ~19:45Z (a lead subagent got HTTP 429 "resets Dec 4").
Model families present: Codex (GPT-6.2-Sol xhigh), Gemini (Gemini 4 Neon xhigh); lead operator is Claude.

## Fallbacks active

- Coordination: ntm-inbox + bead assignees; Agent Mail project registration timed out at spawn; panes told not to use mail.
- Pipeline: manual marching-order dispatch (`ntm send --pane`), as in the forestry/chemistry precedent; no pipeline run id.
- Phase 1 falsifiers (a) and (b) pre-checked by the operator: neither fires (intake/question_of_record.md).
