# Bead polish R2, batch R2-2

Agent R2-2, round 2, under `planning/review/BEADS-POLISH-MO.md` (including "Round 2 focus").

All edits were made with `br`, with `--lock-timeout 60000` and `RUST_LOG=error`. Each description and acceptance
rewrite started from a `br show --json` fetch, was edited in a scratch file and was written back with
`--description-file`, `--acceptance-criteria` or `--add-acceptance`. Plan line numbers below refer to the current
`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`, which includes I7.

**Checks after the edits:**
- Every blockquote in the 16 beads was re-checked against the current plan, sentence by sentence and as contiguous
  text. The one remaining flag is an intentional `[...]` elision in BD-058.
- Every fenced Rust line was re-checked against the plan.
- No text was lost apart from the intended replacements (word-level diff of the original dump against the final one).
- `br dep cycles`: no cycles.
- No bead's status changed.

## Per-bead changes

| bead | changes | one line | severity |
|---|---|---|---|
| BD-008 (fq-q4m) | correctness / self-containment / tests | Correctness: the 267 row now states the §13.6 rule for 232 vs 267 instead of pointing at the R1-A defect, and the AC negative control matches it. Ownership: the bead owns `fquarry-wire::exchange` (the FMT-EXCHANGE-1 DTO, as BD-003 assigns it) and gets the `crate:fquarry-wire` label. Codes: typed refusal constants until BD-007 binds them. Two AC added. | major |
| BD-009 (fq-or1) | correctness / deps / self-containment | Quote: the §33.9 obligation-negatives text now matches I7 (§23.8's six cases). Deps: edge to BD-007 for the codes it raises. Ownership: `InterpretationRef` and `ReplayBudgetRef` are defined here; `InterpretationSpec` and `ReplayBudget` are BD-058's. The `kernelctl` owner is now cited from §36.4 instead of R1-A P6. | major |
| BD-010 (fq-wyu) | correctness / self-containment / tests | Verbs: the bead owns and wires both §34.7 M0 rows, the intake verb and `action status --occurrence ID`; BD-002 binds them in `scope.toml`. FQUARRY-REF-492 is named on the exit-2 negative. "R1-A P1" is replaced by the §47 L5 rule. One AC added. | major |
| BD-011 (fq-f23) | correctness / tests | FQUARRY-REF-532 (exit 5) now covers a deadline or cancellation abort proven before effect (I7 §35.6). This is applied in the classification table, the note under it, the register line, the AC and the `cancel-pre` e2e step. The L5 reference is fixed. | major |
| BD-012 (fq-2su) | correctness / self-containment / tests | Added `## At a glance` (52.6k chars). Both "Seal." quotes and the exploit-denominator quote now match I7: 601, six channels, 120 pairs, the BD-023 applicability freeze and 608. "Register a code (DESIGN)" is replaced by FQUARRY-REF-601, noting that its M1 remedy gives no executable template at M0 (§34.4). The channel and 601 AC are now exact. | major |
| BD-042 (fq-hmy) | deps | The child dependency table now shows the R2-2 edges and the owner of each type. | minor |
| BD-042.01 (fq-t1a) | correctness / deps / tests | Deps: edge to BD-049.01, the owner of `EconomicEvent`. Ownership: `CloseCell` is owned here (`CloseDisposition` left not-closed, DESIGN), and `SeveranceTrigger` is left to BD-021.01. Removed: "adds them if they are not yet there". Rounding: the half-even default is quoted from ADR-CORE-02, with a tie test. Two AC added. | major |
| BD-042.02 (fq-5u9) | deps / self-containment / tests | Added `## At a glance` (37.7k). Deps: edge to BD-042.01 for `CloseCell.expected_effects`. Ownership: `fquarry-wire::fa_intent`, the `PostSlot` types and the FA types, with the `crate:fquarry-wire` label. Verbs: the bead registers and wires the four §39.6 `acct` routes (DESIGN). One AC added. | major |
| BD-049 (fq-g0n) | correctness / tests | The §33.9 obligation quote now matches I7. The composed e2e steps are renamed `tests/e2e/bd-049.0k.sh`. Two lines the bead wrote itself are no longer formatted as plan quotes. | minor |
| BD-049.01 (fq-hon) | self-containment / correctness / tests | Added `## At a glance` (32.6k). Ownership is now explicit. The bead consumes BD-006's `WorldRef`, `Charter`, `Mandate` and `ActionIntent` and BD-009's `WitnessCheckpoint`. It builds `PreparedEffect`, `DecisionReceipt`, `BasisRef`, the tokens and the reducer, and it defines `EconomicEvent` for the outbox. Routes: library only; `action status` is BD-010's. E2e renamed `bd-049.01.sh`. The unit-test AC is narrowed to the types the bead owns. One AC added. | major |
| BD-049.02 (fq-2m0) | deps / self-containment / tests | Deps: edge to BD-014, the stage-design registry. The bead now states how design work splits between BD-014 (registry and entry) and this bead (trace and strata content). E2e renamed `bd-049.02.sh`. The AC now requires that the GATE-VERIFY-02 lint passes on the entry. | major |
| BD-049.03 (fq-m6n) | correctness / tests | The §33.9 obligation quote now matches I7. E2e renamed `bd-049.03.sh` in the scope, the outline and the AC. | minor |
| BD-058 (fq-oxn) | correctness / tests | B4: the row, the §13.7 quote and the AC now give FQUARRY-REF-104 (exit 3) for `i128::MAX + 1`, never the quota's 237. Added a note that BD-007 and BD-013 are upstream through BD-009. | major |
| BD-059 (fq-rqg) | correctness / self-containment / tests | The bead now registers its own measurement workload in its stage roster, recording host, build, scope and starting ledger size. This is in the scope, fixtures, outline and AC. The reason: BD-063 owns `service_objectives.toml` and is downstream (PLAN-DEFECT 4). | minor |
| BD-059.01 (fq-r9h) | tests / self-containment | E2e renamed `bd-059.01.sh`. The service registry is noted as BD-063's, downstream and not read. The burst and long-history fixtures are registered in the bead's own roster. | minor |
| BD-066 (fq-ohm) | correctness / tests | `StackUseRecord.plan_evidence_bundle` is now `Option<Digest>`, with the §35.4 GATE-VERIFY-04 DESIGN quoted. Item 5 and the §35.7 quote carry the I7 required/optional row classification; the quote had been missing those sentences. Renamed `ftui` to `frankentui` (M3; package `ftui`). The L5 reference is fixed. One AC added (admission with the field `None`). | major |

**Round 2 focus, item 3 (split children).** The three BD-049 children still issue their own stage receipts, as
R1-C designed. Each child maps one-to-one to a distinct §45.3 stage row (GATE-AUTH-01, -02 and -03; plan
lines 14234–14437), so the receipt for each row sits with the only bead that produces its evidence. The parent keeps
the integration work: the admitted-lane record, the composed `tests/e2e/bd-049.sh` and the lane receipt. BD-042 and
BD-059 already keep the integration and the receipts in the parent.

## PLAN-DEFECTs

1. **`EconomicEvent` has no owner bead, and its producer and consumers sit in different work packages.**
   - Evidence:
     - §25.4 says "Persist `EconomicEvent`, …" but names no WP (lines 7063 and 7071–7082).
     - The §33.5 step 5 shared-cell outbox "carries linked `EconomicEvent` records for the local Sim fold"
       (lines 10743–10745). That outbox belongs to WP-28, M0–M1 (line 14483).
     - The fold consumes it: ADR-ACCT-21 (line 13021), WP-18, M1 (line 14481).
     - §23's `ObligationRecord.finance: Option<EconomicEventRef>` (line 6477) is BD-049.03's.
     - WP-18's dependencies (WP-04 and WP-10, line 14481) do not include WP-28.
   - Interim (R2-2, DESIGN):
     - BD-049.01 defines the type in `fquarry-core::contract`.
     - New edge BD-042.01 → BD-049.01. In §46.2 terms this induces WP-18 → WP-28.
     - `CloseCell` (lines 7090–7096) is owned by BD-042.01, and `CloseDisposition` has no variants in the plan.
   - Proposed fix:
     - Name the owner in §25.4 or §33.4: "BD-049 (WP-28) defines `EconomicEvent` in `fquarry-core::contract` for the
       §33.5 outbox; WP-18 consumes it; BD-042 owns `CloseCell`."
     - Add WP-28 to WP-18's "WP depends on" (line 14481) and BD-049 to BD-042's §47 row (line 14632).
     - Alternatively, move the type to an M0 core bead (BD-006) and leave both as consumers.
   - Also: define the `CloseDisposition` variants.
2. **No M1 verb roster, and no owner for the M1 routes.**
   - Evidence:
     - §34.7 (lines 11263–11271) gives only the M0 roster: "BD-002 registers the roster, the named beads wire the
       routes".
     - No plan text names the bead that binds M1 verbs in `registries/scope.toml`.
     - No plan text names the bead that wires the §33.8 cell routes `desk brief`, `plan show`, `plan check`,
       `action prepare` and `action simulate` (lines 10861–10871). `desk brief` and `plan check` are the next actions of
       FQUARRY-REF-303 and FQUARRY-REF-304 (§33.7).
     - No plan text names the bead that wires the §39.6 `acct status|reconcile|close|verify` routes
       (lines 13172–13200).
     - No bead in the workspace claims these routes. BD-049.01 exposes only the library.
   - Interim (R2-2, DESIGN): BD-042.02 adds and wires the four `acct` rows, at milestone M1. BD-049.01 states that it
     is library only.
   - Proposed fix: add an M1 roster DESIGN paragraph to §34.7 that says:
     - BD-002 binds the M1 roster at the M1 cut, or names the bead that does;
     - BD-042 (WP-18) wires the §39.6 `acct` routes;
     - BD-035 (WP-15, the dispatch path on the cell), or BD-043 for the CLI, wires the §33.8 cell routes.
3. **FMT-FAINTENT-1 is needed at M0 but its owner is an M1 work package.**
   - Evidence:
     - INT-SLICE-002, an M0 capability of WP-30/BD-054 (lines 740 and 14308), ends in "cash on the FA outbox". BD-054
       writes an FMT-FAINTENT-1 intent through `fquarry-wire::fa_intent`.
     - FMT-FAINTENT-1 is §39.4's "thin `fquarry-wire::fa_intent` contract" (line 13059), owned by WP-18 (M1,
       line 14481).
     - WP-30's dependencies (line 14493) exclude WP-18, and BD-054 reaches neither BD-016 nor BD-042.02.
     - An edge BD-054 → BD-042.02 would put an M1 bead upstream of an M0 capability.
   - Interim (R2-2, DESIGN): BD-042.02 owns `fa_intent`. BD-003 assigns the module to "its first FA bead".
   - Proposed fix, either of:
     - assign a v1 `fquarry-wire::fa_intent` to an M0 bead upstream of BD-054 (for example BD-016, WP-10, plus the
       edge BD-054 → BD-016), with BD-042.02 extending it;
     - state in §6.5 or §39.4 that the M0 slice writes a local outbox record without the FMT-FAINTENT-1 wire contract.
4. **The workload BD-059 must "measure at" can only be registered after BD-059.**
   - Evidence:
     - §13.7 M1 says "Measure replay and restore lag at the registered workload" (line 2358).
     - The registry is `registries/service_objectives.toml` (§34 DESIGN, line 11161; App. H.1, line 15688).
     - BD-063 registers the seven `ServiceObjective`s (GATE-SURF-03), and BD-063 depends on BD-059 (§47,
       line 14653). An edge BD-059 → BD-063 would be a cycle.
   - Interim (R2-2, DESIGN): BD-059 registers its measurement workload in its own stage roster, recording host,
     build, scope and starting ledger size. BD-063 binds `RestoreReplayTime` and `StoragePerSiteYear` to it.
   - Proposed fix: §13.7 M1 reads "at a registered synthetic workload that BD-059 records in its stage roster; §34's
     service registry later adopts it."

## Edge justifications

`br dep cycles` was run after every addition, and each run reported no cycles. No edges were removed.

1. **fq-or1 → fq-ue0 (BD-009 → BD-007).**
   - Why: BD-007 owns "`fquarry-core::refusal` codes and next-command hints" (§47, line 14597; §36.4, line 11792).
     BD-009 raises FQUARRY-REF-233, 232, 308, 222 and 309 (§13.6, lines 2289–2298; §33.7).
   - No cycle or deadlock: BD-007 depends only on BD-006. It closes once BD-013 has issued its receipt (§47 L5,
     lines 14565–14567), and BD-013 is already upstream of BD-009.
   - Coverage: the same path now brings BD-007 within reach of BD-058, BD-059, BD-059.01 and BD-012.
   - BD-008 gets no such edge. BD-013 depends on BD-008, so BD-008 → BD-007 would deadlock; BD-008 uses typed
     constants instead.
2. **fq-t1a → fq-hon (BD-042.01 → BD-049.01).**
   - Why: "The outbox carries linked `EconomicEvent` records for the local Sim fold" (§33.5 step 5, lines 10743–10745),
     and ADR-ACCT-21 says "Put the gym fold over the same `EconomicEvent` stream" (line 13021).
   - BD-049.01 owns the outbox and now the type. This edge induces the WP-18 → WP-28 dependency raised in
     PLAN-DEFECT 1.
3. **fq-5u9 → fq-t1a (BD-042.02 → BD-042.01).**
   - Why: KAT-AGG-19's local roster half compares against "§25's `CloseCell.expected_effects`" (§39.7, quoted in the
     bead). `CloseCell` (§25.4, lines 7090–7096) is owned by the fold child.
   - The parent's held parity already joins the two children.
4. **fq-2m0 → fq-rez (BD-049.02 → BD-014).**
   - Why: GATE-VERIFY-02 says "every §45.3 stage has a roster or a registered design" (§47 BD-014 row, line 14604;
     §41.1; ADR-VERIFY-02). GATE-AUTH-02 needs its traces, strata and denominators predeclared before freezing (§33.9).
   - BD-014 owns the design registry and depends only on BD-013. No path runs from BD-014 to BD-049.02.

## Cross-batch notes

- **BD-007 (fq-ue0):**
  - Step 4 and its binding AC should also bind BD-008's typed constants: 231/exit 6, 232/8, 235/5, 267/8, 306/6 and
    310/9. BD-008 cannot depend on BD-007 (deadlock through BD-013).
  - BD-009's codes now come through the generated `RefusalCode`.
- **BD-003 (fq-117):** its "Not in this bead" line can now name the owners. `exchange` is BD-008's, as BD-008 now
  states. `fa_intent` is BD-042.02's, pending PLAN-DEFECT 3.
- **BD-054 (fq-82q):** INT-SLICE-002 writes an FMT-FAINTENT-1 intent at M0 without reaching the owner of
  `fa_intent`. Resolve with PLAN-DEFECT 3.
- **BD-006 (fq-b7q):**
  - It stays the owner of `WorldRef`, `Charter`, `Mandate` and `ActionIntent`, which BD-049.01 now consumes
    explicitly.
  - Its sentence "so `PreparedEffect` and `DecisionReceipt` (§33.4) are completed there" should name BD-049.01, as
    BD-035 already does.
- **BD-016 (fq-wic):** its KAT-AGG-19 harness defines local stand-in types "until BD-042 and §25's types exist". Those
  owners are now BD-042.01 (`CloseCell`) and BD-042.02 (`FaPopulationManifestEval`).
- **BD-063 (fq-itg):** it should bind `RestoreReplayTime` and `StoragePerSiteYear` to the workload BD-059 registers
  in its stage roster (PLAN-DEFECT 4).
- **BD-002 (fq-hxk):** BD-042.02 now adds four M1 `acct` rows to `verbs.toml`. Their M1 binding in `scope.toml` has no
  owner (PLAN-DEFECT 2).
- **BD-035 (fq-j8c):** it already reaches BD-049.01, the new owner of `EconomicEvent`. It is the natural owner of the
  §33.8 cell routes on the dispatch path if the lead adopts PLAN-DEFECT 2's proposal.

BEADS R2 R2-2 DONE beads=16 changed=16 split_children=0 edges_added=4 edges_removed=0 plan_defects=4
