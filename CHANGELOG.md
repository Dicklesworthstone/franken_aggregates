# Changelog

This file records the history of FrankenAggregates for agents and people who need to know what exists, when it
landed, why it changed and where the evidence lives.

## Scope and method

- **Scope window:** from the owner's deep-research prompt (2026-11-25) to the first public commit (2026-11-29).
- **Sources, in order of trust:**
  1. the operator log [`planning/STATE.md`](planning/STATE.md);
  2. the review and integration logs in [`planning/review/`](planning/review/);
  3. the bead graph in [`.beads/issues.jsonl`](.beads/issues.jsonl);
  4. plan §0.2 ("How this plan was produced").
- **No git history before the first commit.** The whole planning record was imported in one commit
  ([`a597fdf`](https://github.com/Dicklesworthstone/franken_aggregates/commit/a597fdf)), so each entry
  cites the artifact that carries the change, not a commit.
- **No tags or GitHub Releases exist.** Everything below is unreleased. There is no code yet, so there are no
  versions.

## Version Timeline

| Version | Date | Kind | Summary |
|---|---|---|---|
| Unreleased | 2026-11-29 | first public commit [`a597fdf`](https://github.com/Dicklesworthstone/franken_aggregates/commit/a597fdf) (no tag, no Release) | plan, evidence record, review logs and a 140-bead graph |

## Planning timeline

All times are UTC and come from `planning/STATE.md`.

| When | Phase | Artifact |
|---|---|---|
| 2026-11-25 | Owner intent and two deep-research documents (DR1, DR2) | `deep_research_prompt*.md`, `deep-research-results-chatgpt*.md` |
| 2026-11-28 ~18:20–19:15 | Nine research reports, R1–R8 | `planning/research/` |
| 2026-11-28 ~19:26 | Evidence case file (983 ids) and modes-of-reasoning run opened | `MOR_CASE.md`, `.mor/run-20261128T193000Z/` |
| 2026-11-28 19:55–21:20 | Brenner session: B1–B8, X1–X8, ADJ rulings; idea wizard | `planning/brenner/`, `planning/idea_wizard/` |
| 2026-11-28 21:10 | Plan spine and part-writing conventions | `planning/PLAN_SPINE.md`, `planning/plan_parts/MO-PLAN-WRITE.md` |
| 2026-11-28 22:24 | MOR run complete (163 claims, 0 conflicts) | `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` |
| 2026-11-28 22:40 | Review round 1 integrated; first full plan (10,878 lines) | `planning/review/R1_*`, `I1_*` |
| 2026-11-28 23:11–23:45 | Review rounds 2–3 integrated | `planning/review/R2_*`, `R3_*`, `I2_*`, `I3_*` |
| 2026-11-29 ~00:00–00:30 | External deep review adjudicated and integrated (ADJ-E1-01…50) | `planning/review/EXT1_*`, `IE1_*` |
| 2026-11-29 00:53–02:40 | Review rounds 5–6; `AGENTS.md` drafted; plan final at 16,012 lines | `planning/review/R5_*`, `R6_*`, `I5_*`, `I6_*` |
| 2026-11-29 to 16:00 | Beads converted; three polishing rounds with plan integration | `.beads/`, `planning/review/BEADS_R*`, `I7`–`I9`, `R7X_*` |
| 2026-11-29 16:30 | Owner decisions recorded (§44.2) | `planning/plan_parts/P7_lead.md`, `AGENTS.md` |
| 2026-11-29 21:00 | Cross-model check R8X and its integration I10 | `planning/review/R8X_*`, `I10_R8X_integration.md` |

## Research corpus

Nine reports were written on 2026-11-28, each with an evidence table. Together they cover the mining architecture
and gym pattern, mining subsystems mapped to aggregates, FrankenSim and matdb, franken_accounting, the asupersync
suite, U.S. federal data, state and Canadian data, technical methods and vendors, and U.S. industry structure with
its calibration anchors.

**Delivered capability:**
- [`planning/research/R1…R8`](planning/research/) (R6 is split into R6a federal and R6b state and Canada).
- `planning/research/evidence_rows_all.tsv`, holding 959 evidence rows extracted by
  `planning/tools/extract_evidence.py`.

## Evidence case file and modes-of-reasoning analysis

[`MOR_CASE.md`](MOR_CASE.md) is the neutral case file. It has 983 indexed rows, a decision contract, assumptions and
nine pivotal unknowns. An independent Codex pane re-checked a stratified sample of 145 rows: 132 VERIFIED,
7 CORRECTED, 5 PARTIAL and 1 UNVERIFIABLE. It also resolved eight cross-report discrepancies (E017–E024). The
deep-research documents are treated as unverified owner material, and their errors are recorded (E018, E020).

The MOR run used one baseline mapper and four bounded operators: Fermi value levers, statistical identification of
the twin, adversarial gym exploits, and legal and licence obligations. Their output was normalized into 163 claims
in five audit batches. A different pane audited each batch, and synthesis found no genuine conflicts.

**Delivered capability:**
- `MOR_CASE.md`.
- [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl).
- [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md).
- The run directory `.mor/run-20261128T193000Z/` (raw passes, audit inputs, audits and a `final/` snapshot that
  validates).

## Brenner hypothesis session and idea wizard

There were eight design passes: B1 substrate, B2 material state, B3 gym, B4 markets, B5 wedge and data, B6 national
twin, B7 agency and B8 money. Each pass had at least three hypotheses, one of them a forced third alternative, plus
refuter-first tests and executable probe scripts. A different pane then cross-examined each pass (X1–X8). The lead's
adjudication re-ran the decisive premises, and its rulings override the design passes. Two examples:

- **ADJ-P-1…12:** seven main crates at M0 and five more at M1, a stable main graph, one agent-controlled firm per
  run, and a fail-closed licence rider.
- **§10–§11:** H-B2-D resurrected as an M0–M1 co-primary, a live franken_accounting probe, and an in-gym accounting
  fold.

**Delivered capability:**
- [`planning/brenner/analyses/ADJ_lead_X1-X8.md`](planning/brenner/analyses/ADJ_lead_X1-X8.md).
- Probe scripts in `planning/brenner/deliverables/scripts/`.
- [`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`](planning/idea_wizard/IDEA_WIZARD_30_5_15.md) (30 → 5 → 15 ideas,
  generated without sight of the design passes).

## The plan and its tooling

Part writers worked under binding conventions. Each load-bearing statement has a label, FACT, DESIGN, HYPOTHESIS,
TARGET or OPEN, together with its anchor, ADR, test, gate or fail-closed default. The lead integrated the parts, and
`assemble_plan.py` builds the plan from them. The tools grew one check at a time as the reviews found classes of
defect:

- **Registers and ADRs:** register generation and the dangling-id check; ADR rationale length.
- **Exit stages:** lints for the exit-stage register and the fallback grammar, and a check against narrowing a
  non-waivable gate.
- **Inventories and seams:** the registry inventory, and the surface seam audit.
- **Review merges:** a cell-level merge for overlapping reviewer diffs.

Each check has a negative control that is shown to fire.

**Delivered capability:**
- [`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md): 16,488 lines,
  48 sections and 10 appendices, with 164 ADRs, all of whose rationales pass.
- Sources in [`planning/plan_parts/`](planning/plan_parts/).
- Tools in [`planning/tools/`](planning/tools/).

## Review rounds

The parts went through six review rounds by rotating model families, Codex and Gemini, with lead re-checks. Rounds
1–5 found 28, 17, 10, 0 and 2 structural defects. The round-6 cross-family confirmation found 1 more, which added
the M0 collectors BD-067 and BD-068. All of them were integrated. An external
deep review (55 items and eight flagship programs FP-1…FP-8) was adjudicated item by item (ADJ-E1-01…50) and
integrated in place.

Changes that shaped the plan:
- **Exit-stage register (§45.3):** milestone exits are §45.3 stage rows. Every exit fallback is either `narrow:`,
  closing only with its own receipt, or `date moves`. A safety list never closes on a fallback.
- **Five-state `GateVerdict`:** `PassSelfVerified` was kept as the fifth state.
- **Collectors and bundles:** BD-064 and BD-065 collect at M1, BD-067 and BD-068 at M0. Bundles only assemble.
- **Flagship programs FP-1…FP-8:** each enters through its own typed acceptance receipt and stays `Pending` while
  its gates are unmet.

**Delivered capability:** [`planning/review/`](planning/review/), namely `R1_*`–`R6_*`, `I1_*`–`I6_*`, `EXT1_*`, `IE1_*` and
`SEAMS_OPEN.md`.

## Bead graph

The plan was converted into a `br` workspace with prefix `fq`. It has 140 beads: 108 from the plan and 32
polish-split children. 115 are open and 25 are deferred provisional children. There are 582 dependency edges and no
cycles, and `br lint` is clean. Each bead is self-contained, carrying its background, verbatim gate text,
acceptance criteria, unit and e2e tests, and dependencies.

The polishing rounds:
- **R1:** 6 agents; 72 plan defects, integrated as I7.
- **R2:** 8 agents; 32 plan defects, integrated as I8.
- **R3:** 6 agents; 24 plan defects plus 13 cross-model Gemini findings on the I7/I8 changes, integrated as I9.

Doctrine settled in these rounds (§46.3): no exit or collector bead waits on a capability-only bead of its own
milestone. Shared types move to an exit-path owner.

**Delivered capability:**
- [`.beads/issues.jsonl`](.beads/issues.jsonl).
- `planning/review/BEADS_R1_*`–`BEADS_R3_*`, `I7`–`I9` and `R7X_*`.
- Diffs in `planning/review/diffs/`.

## Owner decisions (§44.2)

- **OPEN-NAME-1:** keep the `fquarry-` prefix.
- **OPEN-PROG-3:** ship PlanEvidenceBundle archives and push nothing to sibling repositories.
- **OPEN-LIC-1:** no evaluation hosted by a Restricted Party until the licensor grants it in writing. Permitted
  agents and scripted baselines carry the evaluation in the meantime.
- **OPEN-PROG-1, OPEN-PROG-2 and OPEN-CAP-4:** keep their fail-closed defaults; they need counsel or an operator.

## Cross-model check R8X and integration I10

Two Gemini panes reviewed the I9 plan diff and the 12 M0-critical beads plus BD-049. They returned 26 findings, and
the verified ones were fixed:

- **Capability waits:** M1 exits and collectors no longer wait on the BD-035 capability children. A new check
  derives capability beads from §45.3 and found 12 affected exits.
- **M0 close sequence:**
  - the collection's roster rows now reconcile;
  - each receipt is checked on its own registered build cut (§41.2);
  - BD-067 adds no source after the freeze.
- **Bootstrap:** BD-001.01 has a bootstrap mode, so its allowlist check can pass before the M0 packages exist.
- **Owners:** `OccurrenceId` (BD-004), and `BasisRef` and the §24.4 evaluation types (BD-006).

**Delivered capability:** [`planning/review/I10_R8X_integration.md`](planning/review/I10_R8X_integration.md) and
`planning/review/R8X_*`.

## I10 follow-up: verifier types and the wire boundary (after the first public commit)

Three plan gaps left open by I10 were closed:

- **`RunnerReceipt`:** §40.5 now defines `RunnerReceipt` and `RunnerKind`, owned by BD-013. Its
  `clean_input_manifest` digest is empty inside a `CleanBuildManifest`, which cannot carry its own digest. A
  `VerifyBundle` without that digest is `Ineligible`.
- **`Ineligible` exit:** §40.8 maps `Ineligible` to exit 8, like a failed proof. The envelope's verdict tells the
  two apart.
- **`fquarry-wire` boundary:** §12.4 says `fquarry-wire` builds JCS bytes and signing preimages but never signs or
  verifies. Its only dependency beyond std and serde is `blake3`, for the step-log hash link (BD-017).

**Bead changes:** BD-013, BD-001.01, BD-003 and BD-017 were updated to match. BD-004 and BD-008 now say what they
take from BD-017: the record field names, not the library.

**Delivered capability:** the plan at 16,514 lines, with every check clean, and the "Follow-up" section of
`planning/review/I10_R8X_integration.md`.

## Representative commits

- [`a597fdf`](https://github.com/Dicklesworthstone/franken_aggregates/commit/a597fdf): the first public commit,
  which imports the plan, the evidence record, the review logs and the bead graph.

## Closed workstreams

No beads are closed yet; implementation has not started. The planning workstreams above all closed with logged
integrations: research R1–R8, MOR, Brenner B1–B8 and X1–X8, review rounds R1–R6 with EXT1, bead polish R1–R3,
and R8X with I10. Open work lives in `.beads/issues.jsonl` (`br ready --json`).

## Notes for agents

- **Start here:** `AGENTS.md`, then plan §0.1, then `br ready --json`. The first ready beads are BD-001.01, BD-048
  and BD-018.01.
- **The plan is assembled.** Edit `planning/plan_parts/` and rebuild with `planning/tools/assemble_plan.py`.
- **Citing the plan:** beads cite it by section and verbatim quote. Plan line numbers in bead text are hints that
  drift.
- **Known open item (minor):** about 249 stale plan line citations in bead text. They are covered by the rule
  above. The other I10 minors were settled in the follow-up (see the next section).
- **Do not rerun `planning/tools/apply_beads.py`.** It was a one-time importer.
