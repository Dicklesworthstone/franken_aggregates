# FrankenAggregates planning — operator state (for recovery after compaction)

Last updated: 2026-11-28 (operator: lead Claude Code session a475ae4a)

## Goal
Write /Users/jemanuel/projects/franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md using
/planning-workflow, /idea-wizard, /modes-of-reasoning-project-analysis, /brennerbot-with-ntm, modelled on
franken_mining's plan, with franken_forestry (same template, 2026-11-28) as the newest exemplar of the
"bottom-up simulation + gym" pattern. Built on asupersync + franken suite; consume and EXPAND frankensim + matdb;
franken_accounting as book of record. US scope (Canada = data lane + cross-border supply).

## Rules (AGENTS.md)
No deletions without explicit user command; no destructive git/fs; signal only own PIDs; never touch am/cass;
big scratch on $BUILD_SSD; do not disturb sibling repos (other agents active: forestry run may be live in NTM —
never touch its sessions).

## Done
- Model-project study (lead read mining Part 0/I + App B–E, forestry Part 0/I/§6, DR1/DR2/DR prompt, matdb layout).
- Research reports planning/research/ (all 2026-11-28):
  R1 mining architecture + gym pattern (100 KB, 100 rows); R2 mining subsystems → aggregates (101 KB, 95);
  R3 frankensim + matdb expansion (104 KB, 100); R4 FA + aggregates pack (94 KB, 100);
  R5 asupersync + suite inventory (101 KB, 100); R6a US federal data (115 KB, 117);
  R6b state + Canada data (128 KB, 112); R7 methods SOTA + vendors (118 KB, 120);
  R8 US industry structure, geography, anchors (112 KB, 116).

## Key decisions so far (to be ratified in ADRs)
- Prefix `fquarry` (crates fquarry-*, binaries fquarry, fquarryd, fquarry-mcp, fquarry-tui, fquarry-verify,
  sealer fquarry-sealer; refusals FQUARRY-REF-nnn). fa*/fagg* rejected (FA collision; slur reading).
- asupersync =0.7.0 main graph; fsqlite 0.5.1 ingest graph (0.6.x) until it moves; fastmcp 0.14 MCP island;
  FA via `fa --json` subprocess + signed intent outbox; frankensim lift-with-hash + data packs, no cargo dep v1.
- Sealer is a separate process/OS user (mining's seal is a developer guard only — R1).
- matdb: FrankenAggregates authors first aggregate test-property packs (TxDOT AQMP first tranche; WSDOT, SCDOT,
  Iowa T203); ASTM precision as method-precision claims; local sealed `aggdb` with parity via xtask matdb-pack.
- Supply spine = MSHA Mines file (4,334 stone + 6,029 S&G active/intermittent); portable plants = movable capacity;
  SEC EX-95 MSHA-ID lists = ~1,350 attested ownership labels; VA/PA/OK tonnage = independent validation.
- Known DR corrections: DR1 depleting-quarry NPV is $104.07M (not ~$114M); MLM Q3-26 reported ASP $22.41
  (organic $23.48); silica rule stayed (8th Cir. 2025-04-11; MSHA proposed rewrite 2026-11-10).
- OPEN for owner: licence rider ("evaluation harness") vs gym evaluating Anthropic/OpenAI agents (RISK-17 analog).

## Next (procedure mirrors franken_forestry STATE.md)
1. Load skills; MOR Phase 0–1: MOR_CASE.md (E### rows) from R1–R8 evidence tables.
2. Brenner design investigation B1..B7 (+ cross-exam X, ADJ) — NTM squad if available, else subagent panes.
3. Idea wizard 30→5→15.
4. MOR passes + claim audit.
5. PLAN_SPINE.md → plan parts (planning/plan_parts/) → assemble COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md.
6. Review round(s) → integrate.

## Status log
- 2026-11-28 ~13:20 local: session start; AGENTS.md read; model study; R1–R8 dispatched (9 agents).
- 2026-11-28 ~14:15 local: all 9 reports landed.
- 2026-11-28 ~14:26 local: skills loaded (planning-workflow, modes-of-reasoning, brennerbot-with-ntm, idea-wizard).
  MOR RUN_ID 20261128T193000Z. MOR_CASE.md built at project root (E001–E024 lead header; E101–E1059 from R1–R8
  evidence rows via planning/tools/extract_evidence.py + build_mor_case.py; idmap planning/mor_case_parts/MOR_CASE.idmap.tsv;
  MOR_CASE.idmap.v0.tsv is a stale first build, ignore). Verification Ledger section still empty.
- ~14:45 local: verification subagent died on Claude weekly limit ("resets Dec 4 at 5am"); no ledger written.
  PIVOT: Claude subagents unavailable. Remaining multi-agent work goes to an NTM session franken_aggregates--brenner
  with Codex + Gemini panes. Lead does integration. Owner decides any Claude account switch (caam) — not the lead.
- ~14:55 local (19:55Z): Brenner workspace planning/brenner bootstrapped (beads prefix bb; session RS-20261128-how-should-frankenaggregates-b).
  intake/question_of_record.md (FA-1..FA-5), intake/MO-PASS-B1-B8.md, intake/MO-VERIFY-MOR-CASE.md written.
  NTM session franken_aggregates--brenner: p0 cod_1 B2, p1 cod_2 B3, p2 cod_3 B4, p3 cod_4 VERIFY, p4 agy_1 B1, p5 agy_2 B5.
  Codex weekly 59% left at dispatch. Wave 2 queued: B6 twin, B7 agency/obligations, B8 money; idea wizard; MOR passes; cross-exams.
  MOR run dir .mor/run-20261128T193000Z/ created.
- 20:12Z wave 1 DONE: B1 (agy_1, 81 KB), B2 (cod_1, 71 KB), B3 (cod_2, 82 KB), B4 (cod_3, 69 KB), B5 (agy_2, 79 KB);
  VERIFICATION_LEDGER.md (cod_4: 145 rows, 132 VERIFIED / 7 CORRECTED / 5 PARTIAL / 1 UNVERIFIABLE) folded into MOR_CASE.md.
- 20:14Z wave 2 dispatched (codex panes reset with /new, gemini with /clear): cod_1 B6, cod_2 B8, cod_3 B7, cod_4 P00-BASELINE,
  agy_1 idea wizard, agy_2 P01-FQ-value-levers. Queued: P02 SB twin-identification, P03 ADV gym exploits, P04 ETH
  competition-law/licences (planning/mor/MO-MOR-PASSES.md); cross-exams X1–X8 (intake/MO-X-cross-exam.md).
- Early verdicts (to ratify): prefix fquarry-; 4 closures (main asupersync =0.7.0, ingest fsqlite, mcp fastmcp, oracle);
  FA out-of-process; frankensim never linked v1 (lift leaf files, aggdb TSV parity); B2 support-typed material parcels +
  slates + T0/T1/T2 fidelity; B3 ConfirmationRequest/PolicyArtifact + six clocks/five seasons + market wall; B4 qualified
  reachability + constrained fulfillment + own-site decisions; B5 wedge Analog-Limestone-01 dual track + MVC-0 mirror,
  PA DEP productivity spread 6.8x kills point-estimate site twins.
- 20:33Z wave 2 DONE: B6 (cod_1 74 KB), B7 (cod_3 68 KB), B8 (cod_2 82 KB), P00 (13 KB), P01 (61 KB), P02 (30 KB), idea wizard (87 KB).
  Wave 3 dispatched: X1 cod_1→B1, X2 cod_2→B5, X6 cod_3→B6, X8 cod_4→B7, X3 agy_1→B3, X4 agy_2→B4.
  Queued: X5 agy→B2, X7 agy→B8, P03-ADV, P04-ETH (fresh panes), then ADJ (lead), normalizer, audits.
- 20:50Z X1/X2/X3/X4/X6/X8 DONE (32–36 KB each). Dispatched X5 agy_1→B2, X7 agy_2→B8, P03 cod_1, P04 cod_2.
- 21:10Z Lead wrote PLAN_SPINE.md (v0.2), plan_parts/MO-PLAN-WRITE.md, brenner/analyses/ADJ_lead_X1-X8.md
  (12 premises re-checked; program rulings ADJ-P-1..12: 7+5 crates, stable main with fsci in oracle, monitor
  forecast lanes with DOT as Contract monitor, one agent-controlled firm per run, rider fail-closed, 303→270).
  Plan writers started: P4 (twin) cod_3, P5 (gym/agency/surface) cod_4. Queued: P2, P3A (after X5), P3B, P3C and
  P6A (after X7), P6B; lead writes P01, P7, P8 and appendices; MOR normalizer after P03/P04.
- 21:20Z X5, X7 DONE; ADJ §10–§11 appended (H-B2-D RESURRECT as M0–M1 co-primary; promotion gate ≤1/100 per
  archetype; nonlinear WLS; host = 12 P + 24 E cores; FA live probe reproduced: 111-row cap, region not location,
  grant-tuple trap, lost-ack across rotation; pure-Rust in-gym accounting fold; KAT-04 both ways). P4 DONE (1,007
  lines, cod_3). Dispatched P3B cod_3, P6B agy_2, P3A agy_1. Running: normalizer cod_1, P2 cod_2, P5 cod_4.
  Lead wrote P01_lead.md (481 lines), PA_lead.md, tools/gen_registers.py, tools/assemble_plan.py (draft OK).
  Queued: P3C, P6A (next free panes); lead P7, P8, appendices B, C, D, G, H, I, J; MOR audits after normalizer.
- 21:35Z MOR normalizer DONE (163 claims, 5 batches). MOR_CASE.md gained Source Access and a generated Evidence
  Index (983 ids; planning/tools/add_mor_index.py; evidence rows byte-identical); normalized phase validates with 0
  errors. Raw authors: P00 cod_4, P01 agy_2, P02 cod_4, P03 cod_1, P04 cod_2. Blinded inputs in .mor/run-.../audit_inputs/.
  Audits: A->cod_1, C->cod_3, D->agy_2; queued B->agy_1 (after P3A), E->cod_1 (after A).
  Parts DONE: P2 920, P3B 1194, P4 1007, P5 1221, P6B 812; running P3A agy_1, P3C cod_2, P6A cod_4.
  Lead wrote P7_lead (40-44), PB_lead (App B), PJ_lead (App J); PA_lead complete.
- 22:24Z MOR run COMPLETE: synthesis DONE (cod_3; conflicts=0, tail admitted C123), report 198 lines at repo root,
  final/ snapshot validates (--phase final: 0 errors, 0 warnings). Lead wrote PC_lead.md (Appendix C).
  Review round 1: all six reviews DONE (R1_cod_2 P3A-P6B, R1_cod_4 P01-P7-P8-PD, R1_cod_1 P5, R1_agy_2 P2-P3B,
  R1_cod_2 P4-P6A, R1_cod_1 P3C). Integrations DONE: P3A+P6B agy_1 (10/0/0; LP Cases D/E re-verified by rerunning
  x5_b2_audit.py: D $4,631,310.68, E $4,500,000.00), P5 cod_4 (5/4/0), lead P01/P7/P8/PD
  (review/I1_lead_P01-P7-P8-PD.md). Rulings ADJ-R1-1..3 added (ADJ §12: bridge-table rounding nearest 500 lb ties
  down; milestone exits are §45.3 stage rows; PassSelfVerified kept as a fifth GateVerdict state).
  P8 rewritten: §45.3 exit-stage register (103 rows, 70/70 gates staged), WP-28/29, BD-048..052;
  assemble_plan.py now lints the stage register (negative test passes). Full non-draft assemble --check passes
  (48 sections, 10 appendices, 10,528 lines).
  Running: integrations P2 cod_3, P3B cod_1, P4 cod_4, P6A agy_2, P3C cod_2; review of PA/PB/PG/PJ agy_1.
  Next: write the plan after integrations; round 2 reviews rotating model families; C123 transfer-vs-efficiency
  control to P5 §32.9 in round 2; beads after steady state.
- 22:40Z Review round 1 COMPLETE: all integrations DONE (P2 cod_3 3/3/0, P3B cod_1 2/4/0, P3C cod_2 7/2/0, P4 cod_4
  6/0/0, P6A agy_2 5/1/0 incl. five-state GateVerdict); lead integrated R1-agy_1 into App. A/B/G/J
  (review/I1_lead_PA-PB-PG-PJ.md, 10 changes, unanchored details dropped). Seams closed: P6A GateVerdict, P3B
  bridge rounding, P5 card reader -> `fquarry decision inspect` (P3C §27.7). Plan WRITTEN (non-draft):
  COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md 10,878 lines, 48 sections + 10 appendices, registers problems=0.
  Round 2 (families rotated): DONE R2 agy_1 on P5 (7 changes; PX-AGG-21 transfer-vs-efficiency control from C123).
  Running: R2 agy_2 P3A+P6B, cod_3 P2, cod_1 P3B, cod_4 appendices A-J, agy_1 P01/P7/P8/PD; I2 cod_2 P5.
  Queued for Gemini: R2 of P3C and P4+P6A. Codex weekly quota ~28%.
- 22:55Z Bead pipeline READY (not yet applied to a real workspace): tools/plan_to_beads.py builds 52 self-contained
  bodies (stage rows, verbatim gate/kill text, home-section context, done-when, L5 close rule) + manifest; fails on
  unknown ids, dangling deps, cycles. tools/apply_beads.py creates via br --description-file, idempotent id map.
  Scratch trial (scratchpad/beads_trial_*): 52 beads, 123 edges, bv cycles=[], br ready = BD-001, BD-018, BD-048.
  Generator found and lead fixed in P8 §47: BD-005 and BD-017 had no consumers (BD-021/BD-042 now need money;
  BD-017 moved before BD-004/BD-010); BD-045 now waits on M1 capability dispositions (BD-050, BD-052).
  P8 stage rows from I2_cod_2_P5 applied (PX-AGG-21 at M1/M2/M4; GATE-AGENT-01 split 48/48 system vs ≥46/48 agent
  recovery; OCs recomputed). tools/reflow.py added. Running: I2 agy_2 P3B, I2 cod_2 P3A+P6B, R2 cod_3 P2,
  R2 cod_4 appendices, R2 agy_1 lead parts, R2 cod_1 surface seam audit. Queued Gemini: R2 P3C, P4+P6A.
- 23:11Z R2 lead parts integrated (review/I2_lead_P01-P7-P8-PD.md): §45.1 doctrine now tags every exit fallback
  `narrow:` (closes only with its own receipt, failed verdict kept) or `date moves (...)`, with mixed rows defined
  and a safety list that never closes on a fallback; staged INT-NUM-001 (M0; M1 split LP/WLS owners), GATE-SEAL-01
  M1, GATE-AUTH-05 M2–M3, WP-24 DecisionCard route, GATE-SCOPE-01 M2–M4, GATE-VERIFY-02/03 per milestone; fixed 5
  induced WP cycles (BD-017→WP-02, LEDGER-01 deployed→WP-15, WP-06 deps WP-04), BD-019→BD-008; §45.2 and §6.3
  now separate exits from capability targets; J2 split into plant evaluate-slate + campaign plan. cod_4's six P8
  row requests applied. Tools: merge_review_diff.py (cell-level merge of overlapping reviewer diffs);
  plan_to_beads.py fails on multi-owner beads and WP cycles; assemble_plan.py lints INT stages (negative control
  passes). Checks: problems=0; 48 sections, 10 appendices, 11,354 lines; beads=52 stage_rows=125 edges=124.
  Seam ledger review/SEAMS_OPEN.md (22 surface-audit findings + forwarded seams, per part); MO-PLAN-INTEGRATE now
  requires applying it and a clean audit_surface.py. Plan file rewritten.
  Running: I2 cod_2 P3C (+ P3C seams), R2 agy_1 P4+P6A, R3 cod_3 P3A+P6B, R3 cod_4 lead parts, R3 cod_1 P5,
  R3 agy_2 P2. Codex weekly quota ~21%.
- 23:45Z R3 lead parts integrated (review/I3_lead_P01-P7-P8-PD.md, 11/0/0, 04 extended). GATE-GEO-04 split into
  M0 artifact (BD-052) and M1 routing readback (new BD-053). GATE-PLANT-01 gets M2 wet-recipe and M3 FA-3
  wash-closure capability stages. Consumers now depend on their own BD-021 batteries. `none: date moves` became
  `date moves`.
  Tooling:
  - merge_review_diff honours `+++ b/<file>`.
  - reflow --ragged.
  - assemble_plan lints exit-fallback grammar and narrowing of a §45.1 non-waivable gate (negative control fired).
  - plan_to_beads quotes the full home gate subsection for 23 table-defined gates, has content probes (BD-043
    §34.8, BD-041 §32.9), writes done-when lines by treatment and adds bootstrap standalone logs
    (BD-001/003/004/006/008/017).
  Checks: problems=0, 11,824 lines, beads=68 stage_rows=128 edges=198. Plan file rewritten.
  New SEAMS rows: P3C §24.8/§27.8 ×3, P4 §28.8/§31.8 ×2, P6B GEO-04 split.
  Arrived: I3 cod_2 P2 (4/3/0), I3 agy_2 P5 (11/0/0), R3 cod_1 P3C (8; 1 structural), R3 agy_1 P3B (5; 1 structural).
  Running: I3 agy_1 P3C, I3 cod_2 P3B, R3 agy_2 appendices, R3 cod_4 P4+P6A, R4 cod_1 P2.
  Idle: cod_3 (holding to save quota). Codex weekly quota ~15%.
- ~23:50Z–00:00Z R3 integrations landed (I3 agy_1 P3C, I3 cod_2 P3B, R3 agy_2 appendices, R3 cod_4 P4+P6A, R4 cod_1 P2).
  Owner supplied an EXTERNAL deep review (another model; saved as review/EXT1_deep_review.md, treated as data) and
  directed that ALL of it be reflected in place. Lead adjudicated it: ADJ §13 ADJ-E1-01..50 (premises recomputed;
  A04 already closed); spine v0.4 (FP-1..FP-8 flagship programs; areas PROC, STUDY). review/EXT1_ASSIGN.md fixed
  ids and assignments: P3A cod_3, P3B cod_2, P3C+P4 agy_1, P2 cod_4, P5 cod_1, P6A+P6B agy_2; lead the rest.
- 00:30Z (Nov 29) E1 integration COMPLETE. Part reports IE1_*.md (applied 16/23/12/17/13/18/14/11; 1 partial).
  Lead (review/IE1_lead_P01-P7-P8-PD-appendices.md): P01 §§1–6 (coverage statement, FP table §6.4, INT-SLICE §6.5,
  delivered capability §6.6, BET/GOAL 9–11, J7–J9), P7 (ADR-VERIFY-06/07/08, GATE-VERIFY-04, program kills
  FIELD-CAL/STUDY/PORTFOLIO, RISK-09/08, OPEN-PROG-3, full pin ids), P8 (§45.1 non-waivable + delivered-capability
  report; §45.2 capability column; §45.3 161 rows / 93 exit stages; WP-30..38; BD-054..066; A01 fix: collectors
  BD-064 scope / BD-065 verify, bundle only assembles; BD-010 → BD-008), PD D.1–D.8, PG, PH H.1, PJ royalty.
  Also merged R3-agy_2-01..07 (appendices) and R4-cod_1-01/02 (P2: claim containment at decision boundary;
  exit-9 owning-route recovery).
  Tools: plan_to_beads fails on bundle self-edge + required path (negative controls fired); assemble_plan registry
  inventory check (H.1; negative controls fired; "Not registries" exempt by path too).
  Checks: registers problems=0 (961 ids); assemble --check exit 0, 15,731 lines; audit_surface 0; audit_fallbacks 0
  (93 exit stages); beads=81 edges=286 no cycles. Plan file WRITTEN.
  SEAMS_OPEN: 35 E1 rows (33 open for R5 integrators). Codex weekly quota 8%; Claude subagents still at weekly limit.
  Next: R5 review of the E1-integrated parts (Gemini-heavy; Codex sparingly), integrate, steady-state check,
  then beads into a real workspace (br init --prefix fq; apply_beads.py) and bv polish; owner report.


- 2026-11-29T00:53Z R5 lead review (cod_4) integrated: I5_lead applied=7. All 32 open E1 seams applied by the
  lead (SEAMS_OPEN has no open E1 rows). All checks green; plan rewritten (15,818 lines). Next: R5 reviews of P2–P6B
  by Gemini after its quota resets (~01:52Z); Codex weekly quota exhausted.

- 2026-11-29T01:55Z R5 part reviews by fresh Claude subagents (cc_1..cc_4; new account): 32 changes, 0 structural,
  10 major. Integrated (I5_lead_R5_parts: applied 31, duplicate 1). Tools: dangling-ID check in gen_registers,
  ADR-rationale check fixed (164/164), program-package text quoted into BD-054..057. All checks green; plan rewritten
  (15,998 lines). Convergence: structural per round 28/17/10/0/2→0. R6 confirmation dispatched to Gemini: agy_1 on
  P01-P7-P8-PD, agy_2 on P3C-P4. Next: integrate R6, then beads into a real br workspace.
- 2026-11-29T02:40Z R6 cross-family confirmation (Gemini agy_1, agy_2): 9 changes (1 structural: M0 collectors
  BD-067/BD-068), all integrated (I6_lead_R6). AGENTS.md drafted (661 lines). Plan final at 16,012 lines; all tools
  green; beads=83, edges=340. Next: bead conversion into a real `br` workspace (prefix fq) and polishing rounds.
- 2026-11-29T16:00Z Beads converted and polished. Workspace `.beads/` (prefix fq): 140 beads (108 from the plan + 32
  polish-split children; 115 open, 25 deferred provisional), no cycles, lint 0. Three polishing rounds, each followed
  by plan integration: R1 (6 agents, 72 plan defects → I7), R2 (8 agents, 32 → I8), R3 (6 agents, 24 plus 13
  cross-model Gemini findings on the I7/I8 plan changes → I9). Logs: `planning/review/BEADS_R{1,2,3}_*`, `I7`–`I9`,
  `R7X_*`. Beads carry one current truth (history sections folded, provenance notes removed, one Ownership section
  each). Lead checks after I9: quote audit 4 non-matching fragments of 11,428 (3 quote the ADJ rulings file, 1 parser
  artifact); four unmarked elisions fixed (BD-001, BD-031, BD-034, BD-062); BD-049 no longer waits on its capability
  child BD-049.02 (§46.3), with BD-049 → BD-014 added, so no M0/M1 collector, bundle or exit bead reaches an optional
  capability bead. Round 4 (convergence) was not run at the owner's request to save tokens. Open: the I9 plan diff
  (`planning/review/diffs/I9_plan_parts.diff`) has no cross-model review yet (Gemini quota resets in ~92 h; Codex 0%).
  Plan sha16 `32b8acc67263853c`, 16,467 lines. Next: implementation from `br ready` (BD-001.01, BD-048, BD-018.01).
- 2026-11-29T16:30Z Owner decisions delegated to the lead and recorded in §44.2 (P7_lead) and AGENTS.md:
  OPEN-NAME-1 keep `fquarry-`; OPEN-PROG-3 bundle archives, push nothing; OPEN-LIC-1 no Restricted-Party-hosted
  evaluation through M1 (permitted agents and scripted baselines; reconsider at M1; written permission stays the
  licensor's own act). OPEN-PROG-1/2 and OPEN-CAP-4 keep defaults (need counsel or an operator). No bead text changes:
  every affected bead already implements these defaults. Gemini rotation unavailable (no caam Gemini profiles); the
  I9 diff review waits for quota (~92 h) or an owner-added Gemini login.
- 2026-11-29T21:00Z R8X cross-model review after the owner swapped Gemini accounts (panes 4–5 restarted, agy relaunched).
  agy_1 reviewed the I9 plan diff (5 findings), agy_2 the M0-critical beads (21 rows). I10 integrated the verified ones
  (`planning/review/I10_R8X_integration.md`): M1 exits no longer wait on the BD-035 capability children; M0 close
  sequence fixed (roster rows, own-cut checks, BD-067 adds no source); type owners for `OccurrenceId`, `BasisRef` and
  the §24.4 evaluation types; BD-001.01 bootstrap mode. 140 beads, no cycles, lint 0, capability violations 0.
- 2026-11-29T22:40Z Repository published (github.com/Dicklesworthstone/franken_aggregates). Follow-up to I10:
  §40.5 defines `RunnerReceipt`/`RunnerKind` (BD-013), §40.8 maps `Ineligible` to exit 8, §12.4 fixes the
  `fquarry-wire` boundary (preimages only; `blake3` the one extra dependency, via BD-017). Beads BD-013, BD-001.01,
  BD-003, BD-017, BD-004 and BD-008 updated. Plan 16,514 lines; all checks green. Stale line citations stay
  (AGENTS rule).
