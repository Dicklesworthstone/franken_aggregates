# Bead polish R1, batch A: M0 substrate and runtime

Agent R1-A (lead) with three forks: core (BD-004–BD-007), ledger (BD-008, BD-009, BD-058) and runtime (BD-010, BD-011,
BD-012, BD-066). The lead did BD-001, BD-002, BD-003, BD-017 and BD-024, plus the cross-cluster fixes (BD-005 deps,
BD-004 `kernelctl`, BD-009 owner note, BD-012 receipt sentence). Every change was made with `br`, using `--lock-timeout 60000` and
`--if-unchanged` on full rewrites, and every write was read back. The working files are in the R1-A scratch directory
(`polish/r1_A/`). It holds the original JSON (`BD-nnn.orig.json`), each pre-edit and applied body and the child texts.
`br dep cycles` reported no cycles after every edge change. No status changed, and nothing was closed, reopened or deleted.

Every bead now has a `## Scope: what to build` (or equivalent) section and an `## Implementation outline` with
§ references. Each one quotes the plan's Rust definitions verbatim and labels anything the plan does not state as DESIGN.
Acceptance lists name the unit tests, the property tests with their generator domains, the exact known answers and
negatives, and the `tests/e2e/<bead>.sh` steps with their per-record fields. Each list keeps the doctrine items:
`PassSelfVerified`, independent receipts, and smoke logs for bootstrap beads.

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-001 (fq-3hw) | self-containment / outline / split / tests | Split into BD-001.01 (scope tooling) and BD-001.02 (candidate stack graph and build). The parent keeps the integration criteria: one `CleanBuildManifest` for both checks, the same resolved graph, and a complete hand-off set for BD-066. It also keeps its smoke log (`bd-001.sh`, 5 steps). The original Done-when item is kept verbatim. | major |
| BD-001.01 (fq-i8u) | new child | Workspace, closure exclusions and stable `rust-toolchain.toml` (OPEN-SUB-1; recorded fallback `nightly-2026-08-31`). `registries/scope.toml` (M0 `MilestoneScope`: 7 main + `xtask`, ≤ 2 ingest, oracle dev-only). `xtask check-allowlist` (G-SCOPE-1/2). Verbatim `MilestoneScope`/`CleanBuildManifest`/`ScopeCheckEvidence`. FQUARRY-REF-534 (exit 8). The frozen §36.7 suite: 1/1 positive and 12/12 negatives, listed individually. It fixes the snake_case §40.3 field names for all smoke logs. | major |
| BD-001.02 (fq-9fw) | new child | `franken-stack.lock` with verbatim `SourcePin`/`StackUseRecord`/`Posture`, the M0 rows with `admission_witness: None`, and full-commit resolution for the short plan pins (P2). `xtask check-stack-use` (G-SUB-1). Per-target `TargetGraph`. Thin slim + process candidate builds on `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` via `rch`; nightly only where stable fails. FQUARRY-REF-530 (exit 8). Six negatives. Matched to what BD-066 reads. | major |
| BD-002 (fq-hxk) | self-containment / outline / deps / tests | Verbatim `VerbSpec` and §34.4 row fields; ADR-SURF-11 milestone gating; `xtask gen-verbs [--check]` (DESIGN name) generating the `fquarry-cli` `verbs` module byte-stably; scope join and effective-version hash. `action simulate` absent at M0 and exits 2. Exit-2 envelope without a code (P3). Unwired rows absent or REF-533. Ten-run env-varied byte-stability property and an 8-step e2e. P1 sentence. Edge → BD-017. | major |
| BD-003 (fq-117) | self-containment / outline / tests | Scope (`fquarry-wire` `envelope`/`noclaim`, plus `exact`/`canonical` as DESIGN). Verbatim §12.4 block (`NoClaimFlags`, `Envelope<T>`, `RefusalView`, `NextAction`, `SignedJsonPayload`). Exit table, guards, and the §12.6 fixtures with exact values: 3/3 round trips, 14/14 FQUARRY-REF-491 including the derived overflow strings, and the 6 parity values. Strict-JSON negatives, full-range i128/u128 property tests with boundary weighting, an L14 lint with a planted literal, and a 9-step smoke log. | major |
| BD-004 (fq-csp) | correctness / self-containment / outline / deps / tests | (core fork) Adds `fquarry-core::time` and `ids` (C1); fixtures 25 st = 24 + 1, 21.77243376 t exactly, ASP $17/$22/−$1/−$280,000, 2/2 REF-102 at exit 3, 4/4 DST/late/superseded time cuts. Edge → BD-005. (lead) Adds the `kernelctl` types verbatim with the `DeterminismClass` table and an acceptance item (P6). | major |
| BD-005 (fq-4qv) | correctness / self-containment / outline / deps / tests | (core fork) `ExactRatio`, `Money`, `UnitRate`; KAT-AGG-04 −20,680,000/1653 → −1,251,059 minor units against the literal −1,251,046 (C3). Now a bootstrap bead with a standalone smoke log, since BD-004 → BD-005 makes it a strict ancestor of BD-013 (C2). (lead) Its BD-017 edge was added and then removed, and the Depends-on line records why. | major |
| BD-006 (fq-b7q) | correctness / self-containment / outline / tests | (core fork) `fquarry-core::contract` types verbatim. All GATE-CLAIM-01 controls: the world × family × absence matrix; 25 + 25 = 50 st; a linked 23-st revision giving 48 st; the 73-st double count refused; revision and unresolved-alias controls. | major |
| BD-007 (fq-ue0) | self-containment / outline / tests | (core fork) `registries/refusals.toml` with all 141 codes and their exits (2:1, 3:35, 4:39, 5:4, 6:15, 7:21, 8:23, 9:3). One fixture per code. Binds the typed constants emitted by BD-004/005/006. P1 sentence. | major |
| BD-008 (fq-q4m) | self-containment / outline / tests | (ledger fork) Journal, CAS and effect-key types verbatim. GATE-LEDGER-01 fixture of 60 st with six dispositions, plus the 20-st counterexample. 232/267 precedence noted (L1). | major |
| BD-009 (fq-or1) | correctness / self-containment / outline / deps / tests | (ledger fork) Truncated quote fixed. 14/14 GATE-AUTH-04 roster. Edge → BD-013. (lead) Owner note now points to BD-004 `kernelctl` (P6). | major |
| BD-010 (fq-wyu) | self-containment / outline / deps / tests | (runtime fork) INT-AS-001 split table; `RuntimeWitness`/`KernelCtl` verbatim; 1,000/1,000 LabRuntime seed pairs with the derived zero-miss bound ≈ 0.2991 %; lost-ack path gives one 60-st decrement; REF-306/310/530. Implements `fquarry action status --occurrence ID`. Edges → BD-002 and BD-007. P1 sentence. | major |
| BD-011 (fq-f23) | self-containment / outline / tests | (runtime fork) Worker region, budgets and cancellation. Proven pre-commit abort (REF-532, exit 5) distinguished from a possible post-commit outcome (REF-310, exit 9); RT-3 recorded. P1 sentence. | major |
| BD-012 (fq-2su) | correctness / self-containment / outline / tests | (runtime fork) Truncated quote fixed (plan line 9391); sealer principal, channels and GATE-SEAL-01 controls; not split. (lead) The receipt sentence is corrected, since BD-013 is now upstream through BD-009 → BD-013. | major |
| BD-017 (fq-ilj) | correctness / self-containment / outline / tests | Truncated §40.1 quote completed (§39.7, EXT1 A03, OPEN-PROG-3, ADR-VERIFY-07). Scope: `fquarry-wire::steplog` and `xtask e2e-log` (DESIGN), the record schema with `seq`/`prev`, a BLAKE3 hash link with a genesis digest, the roster, and an offline checker with 7 typed `LogDefect`s. The checker is never linked into BD-013 (ADR-VERIFY-06). Adds n ∈ 1..=64 single-mutation property tests, 7 negatives on a 4-step roster, and a 10-step smoke log. BD-013 demonstrates exit 8 (clarified). | major |
| BD-024 (fq-vlq) | self-containment / outline / split / deps / tests | Split into BD-024.01, .02 and .03. The parent keeps both M0 stage receipts (GATE-SURF-01 CLI, GATE-SURF-02 fixture), runs all three children on one binary and registry digest, has a 7-step `bd-024.sh`, and keeps the original items verbatim. | major |
| BD-024.01 (fq-ee5) | new child | `fquarry-cli` `envelope` renderer and the §12.6 M0 fixture through the shipped CLI, quoted in full. 9/9 exit classes with the paired stale (306/302) and unknown (310) examples on BD-010's Sim route. 5/5 (6/6) flag mutations, 3/3 malformed, 3/3 round trips, 14/14 REF-491. 6/6 signed-byte parity across Rust, the JS consumer and `fquarry-verify`. Exit-9 recovery, with wrong-route and substituted-identity negatives. 12-step e2e. Edges → BD-002, BD-010, BD-013. | major |
| BD-024.02 (fq-oqo) | new child | M0 read routes quoted verbatim. Claim: show, explain [--show-flip], trace, absence, the `claim why` alias, and exit 2 on a duplicate reference. Unit: `unit explain`. Time: `time cut`. Ledger: show, trace, verify, replay, with REF-232/238. `forecast lanes [--show-power]` over a new `registries/forecast_lanes.toml` with RL-AGG-01..05 (DESIGN; P4, P5). Remedy reachability for the §8.6/§9.6/§13.6 tables. Edges → .01, BD-007, BD-009. | major |
| BD-024.03 (fq-27d) | new child | The §34.7 entry points: triage, next, capabilities, doctor. Generated robot-docs: tour, verb, refusal, schemas. The G-NEXT-1 validator (INV-SURF-3 quoted) and the `refusals.toml` ↔ `verbs.toml` remedy join. The full GATE-SURF-01 M0 CLI stage text and its controls. 17-step e2e. Edge → .02. | major |
| BD-058 (fq-oxn) | correctness / self-containment / outline / deps / tests | (ledger fork) Added the missing "Version and progress controls" bullet. 15-row matrix. Edge → BD-009. | major |
| BD-066 (fq-ohm) | self-containment / outline / tests | (runtime fork) GATE-SUB-STABLE-01 and GATE-STACK-USE-01 as live admission against the INT-AS-001 witness. Verbatim §35.4 types. The M0 Consume rows with their fallbacks. The ADJ-P-2 nightly path, kept distinct from KILL-SUB-RUNTIME. REF-530/531. Required/optional classification read from each row's `fallback` (RT-2). P1 sentence. | major |

## Dependency changes and the plan text behind each edge

All 19 net edges below were added; one more edge was added and later removed. None were removed net. Plan lines refer
to `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`.

| edge (dependent → dependency) | br | justification |
|---|---|---|
| BD-002 → BD-017 | fq-hxk → fq-ilj | §47 line 14341: only "Bootstrap beads that precede BD-017 or BD-013 use a preregistered standalone JSONL smoke log". BD-002 is neither, so its e2e log uses the BD-017 library. |
| BD-005 → BD-017 (added, then removed) | fq-4qv → fq-ilj | Added on the same reasoning as BD-002. Removed once BD-004 → BD-005 made BD-005 a strict ancestor of BD-013, so it writes the standalone log (line 14341). Net zero. |
| BD-004 → BD-005 | fq-csp → fq-4qv | §9.7 line 1273: GATE-CORE-01 "BD-005 pairs the exact KAT-AGG-04 money check". BD-004's ASP fixture prices tons with `UnitRate`/`ExactRatio` from BD-005. |
| BD-009 → BD-013 | fq-or1 → fq-n16 | §33.5 line 10679, ADR-LEDGER-03 line 1994, GATE-AUTH-04 line 10797: the witness check runs in `fquarry-verify` against independently provisioned roots. |
| BD-058 → BD-009 | fq-oxn → fq-or1 | §13.7 lines 2335 and 2344 and §13.4 line 2163: the M0 stage restores a clean host "to the independently witnessed head" and replays a signed archive. |
| BD-010 → BD-002 | fq-wyu → fq-hxk | §35.7 line 11488: the fixture runs "through an ordinary registered command", that is, a `VerbSpec` row (§34.4). |
| BD-010 → BD-007 | fq-wyu → fq-ue0 | BD-010 emits FQUARRY-REF-306, -310 and -530 with registered next actions (§12.5 line 1916, §13.6 lines 2287–2288, §35.6 line 11446). |
| BD-001 → BD-001.01, BD-001 → BD-001.02 | fq-3hw → fq-i8u, fq-9fw | Split parent waits on its children. Split justified by §46.3 line 14307 ("BD-001 scaffolds `xtask`, allowlist checks and the candidate graph/build for BD-066") and §46.2 line 14253 (two separately verified stages). |
| BD-001.02 → BD-001.01 | fq-9fw → fq-i8u | The candidate builds run in the workspace and toolchain from .01 and are captured by its `CleanBuildManifest` (§36.4). |
| BD-024 → BD-024.01/.02/.03 | fq-vlq → fq-ee5, fq-oqo, fq-27d | Split parent waits on its children. The two stages share only the renderer (§45.3 lines 14068–14069). |
| BD-024.01 → BD-002 | fq-ee5 → fq-hxk | Inherits the parent's §47 edge (line 14377): the renderer extends the generated entry point. |
| BD-024.01 → BD-010 | fq-ee5 → fq-wyu | §34.4 lines 11008–11012: "Generate the stale-basis and unknown-commit examples through the shipped CLI … On an enabled Sim route and with receipt-read scope … The exit-9 example uses its owning route's status verb". BD-010 is the only M0 Sim route emitting 306/310 and serving `action status`. |
| BD-024.01 → BD-013 | fq-ee5 → fq-n16 | §12.6 line 1935: "verification parity across Rust, a JavaScript MCP codec consumer fixture and the independent verifier". BD-013 also issues the stage receipts. |
| BD-024.02 → BD-024.01 | fq-oqo → fq-ee5 | Routes render through the .01 envelope renderer (§34.4). |
| BD-024.02 → BD-007 | fq-oqo → fq-ue0 | Inherits the parent's §47 edge (line 14377): remedies come from `registries/refusals.toml`. |
| BD-024.02 → BD-009 | fq-oqo → fq-or1 | §13.6 lines 2281–2282 and 2297–2298: the REF-232/233 remedies `ledger verify --head HEAD` and `ledger replay --receipt ID --explain` read BD-009's witness and scoped replay. |
| BD-024.03 → BD-024.02 | fq-27d → fq-oqo | §34.8 lines 11179–11184: the GATE-SURF-01 M0 controls resolve `forecast lanes` and execute the REF-202 remedy `claim explain --ref <id> --show-flip`, both built in .02. |

## PLAN-DEFECT list

The lead's defects come first (P1–P8), then the forks' (C = core, L = ledger, RT = runtime). The lead fixes the plan and
the affected beads together; the beads already carry the DESIGN choices named here.

- **P1. Non-bootstrap beads must cite a BD-013 receipt but have no path to BD-013.** §47 line 14338 says every bead's
  "Done when" includes logged proof (L5), and exit-stage producers "cite their independent pass". §40.5 line 13320
  says `PassSelfVerified` leaves the gate open. But the §47 rows for BD-002 (line 14355), BD-007 (14360), BD-010
  (14363), BD-011 (14364) and BD-066 (14418) reach no BD-013 ancestor (BD-013 depends only on BD-008, line 14366). The
  beads now say code and tests may land first, but the bead stays open until the receipt exists. *Fix:* state this
  rule once in §47, or add BD-013 to those rows.
- **P2. Pins in short form while full commits are required.** INV-SUB-4 (line 11425) requires "a reachable full
  commit", and AGENTS.md line 312 requires "full 40-hex commits". The plan gives `franken_mining@f3134cb2` (lines
  1782, 3521; AGENTS.md line 309) and the networkx Lift `16d42659c` (lines 5868, 8879, 11333) in short form. BD-001.02
  resolves them read-only from the sibling repos. *Fix:* write the full 40-hex commits in §35.4 and AGENTS.md.
- **P3. No core refusal code for usage errors (exit 2).** Line 15749 maps exit 2 to "usage or invalid input (e.g.
  FQUARRY-REF-501)". But REF-501 is FA's code (line 12982; Appendix I line 15862 "FA caller input or usage failure").
  Meanwhile §8.6 line 1074 ("Supplying the reference more than once exits 2") and §34.8 line 11182 ("direct invocation
  exits 2 as an unknown verb") need a core exit-2 reply. BD-002 emits an exit-2 envelope with no code. *Fix:* register
  a core usage code in §12.5 and Appendix I, or state that exit-2 envelopes carry no refusal.
- **P4. `registries/forecast_lanes.toml` has no owner bead.** Appendix H.1 line 15432 defines it (§§11, 34), §34.4
  line 11001 has verb rows reference it, and §34.8 line 11179 requires `fquarry forecast lanes` at M0. No §47 bead
  creates it, and the lanes are defined only in prose (§11.4 lines 1567–1580). BD-024.02 creates it with RL-AGG-01..05
  (DESIGN). *Fix:* name the creating bead in §47.
- **P5. No bead wires the M0 domain read verbs into the CLI.** The domain beads BD-004 (line 14357), BD-006 (14359),
  BD-008 and BD-009 precede BD-002 and wire no route. Yet the §8.6 (lines 1058–1079), §9.6 (1256–1271), §13.6
  (2276–2305) and §11.6 (1639–1656) refusal tables name read routes as next actions. INV-SURF-11 (§34.5) requires each
  one to be reachable, and GATE-SURF-01 M0 (lines 11179–11184) executes them. BD-024.02 now does this (DESIGN). *Fix:*
  extend BD-024's §47 title and Done-when to cover the M0 read routes.
- **P6. `fquarry-core::kernelctl` has no owner bead.** Line 2054 marks `KernelCtl` `// fquarry-core::kernelctl`, and
  line 11622 lists `kernelctl`, `data_contract` and `registry` among the core modules. But §46.2 line 14254 (WP-02
  scope) and §47 assign none of them. BD-006 (`ClaimNode.determinism`, line 913), BD-009 (`ReplayReceipt.class`, line
  2045) and BD-010 (ADR-RT-01, line 11283) all consume the types. R1-A assigned the types to BD-004 (DESIGN). The keyed
  Philox draw boundary (lines 2096–2101) still has no owner. *Fix:* add `kernelctl` to WP-02 and BD-004's §47 row,
  name the bead for the draw boundary, and assign `data_contract` and `registry`.
- **P7. The plan has no M0 verb roster.** ADR-SCOPE-02 (line 11569) binds verb IDs to milestones in
  `registries/scope.toml`, and GATE-SCOPE-01 M0 (line 14055) checks "verb scope". But the plan gives only the coarse
  §34.7 line 11119 ("Use M0 for core triage/evidence/forecast and scoped receipt foundations") and no list of M0 verb
  IDs. BD-002 and BD-001.01 use a DESIGN roster: the §34.7 entry points, plus routes added by the beads that wire them.
  *Fix:* list the M0 verb IDs in §34.7 or §36.4.
- **P8. The §47 dependency column omits edges the gate text requires.** These are the edges added above: BD-024 needs
  BD-010 (line 11010) and BD-013 (line 1935) but lists only BD-002 and BD-007 (line 14377). BD-004 needs BD-005 (line
  1273). BD-009 needs BD-013 (line 10679). BD-058 needs BD-009 (line 2335). BD-010 needs BD-002 (line 11488) and BD-007.
  *Fix:* update the §47 rows so generated beads carry these edges.
- **C1. No bead owns `fquarry-core::time` or `ids`.** §46.2 line 14254 lists "ids, units, time, exact money" under
  WP-02, and line 11622 lists the modules. BD-004 now builds them. *Fix:* retitle BD-004 in §47 as units, time and ids,
  with deps BD-003, BD-005 and BD-017.
- **C2. BD-005 is missing from the bootstrap lists.** BD-004 → BD-005 makes BD-005 a strict ancestor of BD-013, but the
  lists at lines 14310, 14065 and 14421 name only BD-001/003/004/006/008/017. *Fix:* add BD-005 to all three lists.
- **C3. No rounding mode is named.** Line 1156 requires "one specified rounding", and line 7026 "one policy rounding
  step". Neither names the mode, so KAT-AGG-04's −20,680,000/1653 gives −1,251,059 minor units under any common rule,
  while the plan's literal is −1,251,046. *Fix:* name the rounding mode and correct the literal.
- **L1. REF-232 and REF-267 overlap.** REF-232 (line 2281) is "Digest, signature, frame or lineage invalid", and REF-267
  (line 12495) is "CAS artifact missing or content hash mismatches". Both are exit 8, and a body-hash mismatch matches
  both. *Fix:* state the precedence.
- **L2. No refusal code for replay overflow.** Line 2349 requires a "separate overflow control `i128::MAX + 1`" but
  names no refusal code. *Fix:* register the code.
- **RT-1. Two producer beads on one INT-AS-001 stage key.** The M0 INT-AS-001 row lists "BD-010, BD-011" (line
  14062; §35.7 line 11466). One stage key cannot have two receipts without a split rule. *Fix:* give each bead its own
  stage key or scope.
- **RT-2. Required and optional Consume rows are not classified.** "A required Consume failure moves the date. Optional
  failed or missing rows stay candidate" (line 11477), but the M0 rows (lines 11324–11338) and KILL-SUB-RUNTIME (lines
  11517–11520) never say which rows are required. BD-066 reads the class from each row's `fallback`. *Fix:* mark each
  row in §35.4.
- **RT-3. No code for a pre-publication deadline abort.** The §35.6 table (lines 11447–11448) has REF-531 (exit 4,
  before dispatch) and REF-532 (exit 5, worker I/O before a possible effect), but no code for a deadline abort proven
  before publication. *Fix:* register one or extend 532.
- **RT-4. The GATE-SEAL-01 channels are not listed.** Line 10017 requires "20 observationally equivalent pairs per
  channel", and line 13209 requires a complete expected roster, but neither enumerates the channels. *Fix:* list them.
- **RT-5. No code for rejecting a host import.** The §32.7 refusal table (lines 9918–9934) has no code for a rejected
  host import into the sealed world. *Fix:* register one.

## Cross-cluster notes for the lead

- Whether BD-008's and BD-009's typed codes (231–238) match `registries/refusals.toml` (BD-007, a sibling, not an
  ancestor) is checked end to end in BD-024.02 (REF-232 exit 8, REF-238 exit 4).
- BD-001.01 fixes the §40.3 JSONL field names used by every bootstrap smoke log and by BD-017: `run_id`, `step`,
  `world`, `command`, `argv_digest`, `exit_code`, `refusal_code`, `duration_ms`, `output_digests`, plus `detail`.

BEADS R1 A DONE beads=16 changed=16 split_children=5 edges_added=20 edges_removed=1 plan_defects=18
