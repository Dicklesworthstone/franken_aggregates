# Bead polish R1, batch D: gym, agent surface, FA spike, twin controls and M1 collectors

Agent R1-D made every change with `br` (`--lock-timeout 60000`, `RUST_LOG=error`).

**Scratch files.** The working files are in the R1-D scratch directory (`polish/r1_D/`):
- the original, new and pushed bodies of each bead;
- the outlines and acceptance lists;
- the quote replacement files.

**How bodies were checked.** Each push was checked against the body as it was before editing, and read back after
writing. All 26 batch and child beads were then re-read with `br show --json`. Every one has an
`## Implementation outline`, no ` …` truncation, an e2e script item and the `PassSelfVerified` doctrine item.
`br dep cycles` reported no cycles after every edge change. `bv --robot-suggest` gave no hint touching this batch.

**Recomputed values.** All arithmetic quoted in outlines and known answers was recomputed in this round. Anything the
plan does not state is marked DESIGN, including generator bounds for property tests.

## Beads

| bead | changes | one line | severity |
|---|---|---|---|
| BD-036 (fq-vpw) | correctness / self-containment / outline / deps / tests | Fixed the §32.1 truncation. Outline covers the world types, sealed generator, `ExogenousDrawKey`, episode kernel, discovery verbs and REF-604. Added the edge → BD-024 and the labels `crate:fquarry-sealer` and `crate:fquarry-cli`. Concrete tests and e2e. | major |
| BD-037 (fq-ktb) | correctness / self-containment / outline / split / deps / tests | Split into BD-037.01 (sealed confirmation protocol) and BD-037.02 (season environments and the BL-A slate). The parent keeps GATE-GYM-02/04, the history controls, the Dispatch pilot design and KILL-WEDGE-DISC. Fixed the §32.1 truncation and made the §20.8 tail and restricted-mean criteria explicit. Recomputed the power and pilot arithmetic (.807/.31, 433, 238, 13.45/50.8, 12.80/48.36 days, 197). | major |
| BD-037.01 (new, fq-gux) | split | Policy artifacts and the trusted interpreter; request, admission and receipt; the `ClaimFamilyId` index and `α_i` spend; the PX-AGG-22 fixture; REF-601…609; the `gym policy check` and `gym confirm` verbs. Deps BD-036, BD-060. | major |
| BD-037.02 (new, fq-vlk) | split | Dispatch and Campaign environments, the BL-A slate, §32.5 denominators and settlement, and the two-load / ATRI / grade / high-grader / KA-AGG-27 fixtures. Deps BD-037.01, BD-033, BD-035, BD-042.01. | major |
| BD-038 (fq-1an) | correctness / self-containment / outline / tests | Fixed the §32.1 truncation. Outline covers the applicability matrix frozen by route and build, 59 trials per applicable case with matched positives, five foils, the KILL-GYM-7 path and the PX harness in `fquarry-gym::exploits` (§46.2 WP-11). Exact PX-AGG-21/22/23/24 fixtures; the 4.95 % bound recomputed. | major |
| BD-039 (fq-9wx) | correctness / self-containment / outline / deps / tests | Completed the gate text: the generated body quoted only the "Null gate" paragraph. Added the §32.9 null-spend, KA-AGG-34 and detector-arm paragraphs and the §11.7 specs and controls verbatim. Recomputed GATE-GYM-05 (cutoffs 80/76, OCs, .9993090263, .9975/.5831/.9988). Added the edge → BD-020. | major |
| BD-040 (fq-ah3) | correctness / self-containment / outline / tests | Fixed the §32.1 truncation and quoted the missing §27.4/27.5/27.9 text. Outline covers cohort registration, compatible worlds, flips, exact-Bayes and minimax evidence value, the lawful priced step, counting, the fallbacks and the ten frozen inputs for M2. Places the DecisionCard schema in `fquarry-core::contract` (DESIGN, §36.4). EVSI fixtures recomputed ($65, +$15/−$85, 6/7, .24; .38, $1.76M, $4.63M). | major |
| BD-041 (fq-c1m) | correctness / self-containment / outline / split / deps / tests | Split into BD-041.01 (GATE-SEAL-01 M1 production-path witness on both OSs) and BD-041.02 (GATE-LEDGER-02 witness, portable replay and paired innovations). The parent keeps the six-link composition, the sourced KA, the INT-AS-001 wedge stage (1,000/1,000, 0.2991 %), the GATE-CLAIM-01 trace audit, the terminal cut and target replay, and all five receipts. Fixed the §32.1 truncation. | major |
| BD-041.01 (new, fq-7ac) | split | ADR-SEAL-01 topologies; pre-execution rejection (601); denied reads (604); a 6-channel roster × 20 pairs (channels DESIGN, as BD-012); planted disclosure; external coverage (605); Cx timeout and reap, plus lost-ack. Dep BD-037.01. | major |
| BD-041.02 (new, fq-tqy) | split | 1/1 + 4/4 witness controls (REF-233/232); `portable_matches/portable_fixtures = 1` on two targets; paired `ExogenousDrawKey` plus a changed-opportunity control. Deps BD-013, BD-036. | major |
| BD-042 (fq-hmy) | correctness / self-containment / outline / split / deps / tests | Fixed the §39.1 truncation. Completed the GATE-FA-01 quote with the KAT-AGG-16 table, KAT-AGG-19, the M1 exit controls, the capacity DERIVATION and the M2–M4 TARGET. Split into BD-042.01 (fold) and BD-042.02 (native spike). The parent keeps held exact-cent parity, the GATE-FA-01 and GATE-VERIFY-03 receipts, the parity witness to BD-062 and the fallbacks. | major |
| BD-042.01 (new, fq-t1a) | split | Pure-Rust fold over `EconomicEvent` with `NotBookedInFA`; frozen audit worlds and projections; 557,056 posts / 65,733 s against 43,200 CPU-s. Deps BD-005, BD-021.01. | major |
| BD-042.02 (new, fq-5u9) | split | `fa_bridge` at `455fd0fd`: the PostSlot state machine, supervision, recovery and race controls. KAT-AGG-16 rerun (111 rows, 8,168 B; 112 and 128 rows at 8,241 and 9,409 B refused). KAT-AGG-19 local half (125,000/40,000/7,500). 16/17 close tasks; REF-501…508. Deps BD-016, BD-011, BD-005. | major |
| BD-043 (fq-oh5) | self-containment / outline / split / deps / tests | Split off BD-043.01 (the GATE-SURF-02 M1 conformance suite). The parent keeps the GATE-ROBOT-01 fresh-session study: 20 tasks in 5×4 groups, ≤ 10 commands per task, 4 critical tasks (choice DESIGN), GATE-LIC-01 admissibility, deterministic breach checks and the KILL-SURF-ERGO path. It issues both receipts. OC recomputed (.405/.677/.925/.993, .066/.310/.790/.979, .025/.139/.474/.776). | major |
| BD-043.01 (new, fq-h4o) | split | 9/9 exit classes; 5/5 and 6/6 flags; 3/3 envelope; 3/3 exact round trips; 14/14 REF-491 decoder negatives; signed-byte parity; read-cut projection (238); exit-9 recovery on the owning route; transport, remedy and redaction controls. Deps BD-024, BD-041. | major |
| BD-044 (fq-7md) | self-containment / outline / tests | Assembly over the 39 required M1 exit stages, with BD-065's two outputs checked here (§41.2). Self-certification refusal as a negative control (exit 8). Names any narrowed scope. Delivered-capability report against the §45.2 M1 TARGET and its "Does not claim" column. Labels `+crate:fquarry-verify` and `+wp-06`, because the assembly mode lives in `fquarry-verify`, as for BD-025. | minor |
| BD-050 (fq-yvp) | correctness / self-containment / outline / tests | Completed the gate text, which quoted GATE-FCST-02 but not "the family, null-scope and selected-cohort controls below". Added §11.7 family spending, KA-AGG-34, sequential, KA-AGG-37, the DERIVATIONs, §11.5 INV-FCST-2…4, §11.6 verbs and refusals, and §11.7 specs. All arithmetic recomputed (80/76, 117/112, .9611/.8986, .0221/.0066, .920483/.049505, .999309, .952447, 204.55–347.83, 47, 6.76). | major |
| BD-051 (fq-hrj) | correctness / self-containment / outline / split / deps / tests | Fixed 3 truncations: the Depends-on title, the GATE-TWIN-07 tail ("with different persistent future regimes …" through "X6 §§2D/4") and the §28.1 17 CFR §229.1304 citation. Split into BD-051.01 and BD-051.02. The parent keeps both M1 exit receipts, with the KILL-TWIN-1 and GATE-TWIN-07 fallback rules and a `bd-051.sh` integration script. | major |
| BD-051.01 (new, fq-9nk) | split | GATE-TWIN-02 evidence: frozen positive and must-find rosters; recall that counts blocking misses; 0/60 → 4.87 % (recomputed); the KILL-TWIN-1 integrity controls; BD-021.14's 20 fixtures rerun on the production spine; census KAs (4,334/6,029 IDs; 24.43 %/49.15 % portable); REF-450/451. Deps BD-019, BD-021.14. | major |
| BD-051.02 (new, fq-95q) | split | GATE-TWIN-07 evidence: 5 oracle controls, incl. the $10/$0 paired world → `ProposedInfeasible`; KA-AGG-31, `0.95^100 = 0.0059205`; the full KA-AGG-32 boundary table, incl. [3,4], [−3,3] and [−4,4] with and without witnesses; the 9-row derivation; `RegimePathSpec`/`AmbiguitySemantics`; sealer denied read; REF-456/457/458. §31.1 rail KA recomputed (+27,000/−3,000/−18,000; break-even 29,000). Deps BD-036, BD-021.14. | major |
| BD-055 (fq-y8d) | correctness / self-containment / outline / tests | Fixed the §6.1 FA-5 row truncation ("tabular M2, spatial M3, each contingent on its gates"). Outline gives the three M1 slice paths link by link with their owning beads, the `xtask slices` runner and verifier checks (BD-054 layout) and the per-build disposition, and scopes the data-access program out to BD-056. Known answers 23.5 dry st and one 60-st decrement; a negative control per slice. | major |
| BD-060 (fq-ts6) | correctness / self-containment / outline / tests | Fixed the §32.1 truncation. Outline covers the scheme, `CasPublication`, G-COMMITMENT-1, the openings and both OSs. Exact §32.9 controls in the acceptance list. Labels `+sealer`, `+ledger` and `+cli`. | major |
| BD-062 (fq-hcx) | self-containment / outline / tests | Outline: a raw bundle from the BD-041 trace; an independent expectation with no producer classification; six separate fields; the one-to-one `bridge_identity` rule; the KAT-AGG-17 (a)/(b)/(c) verdict table; G-ACCT-5 with REF-439/438/302. Quoted the missing §25.3–25.7 types, guards, refusals and verbs. Oracle placed in `fquarry-verify::oracles` (DESIGN). Label `+crate:fquarry-verify`. | major |
| BD-063 (fq-itg) | correctness / self-containment / outline / tests | Completed the gate text with the missing §34.8 "At M1 v0" paired-job paragraph (60 → 70 dry st, +$20). Quoted §34.3 ADR-SURF-15/16, §34.4 `ServiceMeasure`/`ServiceObjective`/`QueryReadStamp` and the receipts, the §34.5 guards and FP-8. Outline: seven objectives (thresholds DESIGN; the plan gives no numbers), burst and reconnect, freshness (REF-238), the paired job and `CockpitAcceptanceReceipt`. KAs recomputed (p95 8 s; 32 s > 20 s; 3/3; `min(80,70) = 70`; $140 − $120). | major |
| BD-064 (fq-vfy) | self-containment / outline / tests | Outline modelled on BD-067, applied at M1. Exact roster: 7 + 5 = 12 main, ≤ 2 ingest, a dev-only oracle and no M2–M4 package. M1 `MilestoneScope` with 39 exit-stage digests, added here if absent (DESIGN). P1 and N1–N12 with their codes. D1 puts the BD-031 LP INT-NUM-001 receipt in both slots and names the BD-029 WLS slot omitted (exit 8). It commits the bd-064/065/044 drivers before freezing the cut (DESIGN; see PLAN-DEFECT D2). KILL-SCOPE-1. Quotes §36.4–36.6, the §45.2 M1 row and §46.3. | major |
| BD-065 (fq-byo) | self-containment / outline / tests | Tabulates the 37-key M1 input roster and the 11 optional stages, with producer and fallback. The roster is a FACT generated from §45.3: 50 M1 rows (39 exit, 10 capability, 1 monitor) minus BD-065's own 2. Names the 12 narrow rows. Adds the duplicate-slot control and the split-child producer rule: the parent issues the receipt, and a child is accepted only if the trust root registers it as a split (DESIGN). GATE-VERIFY-02 lint via BD-014. Quotes §46.3. | major |

The protocol boundaries the gym and agent beads now state exactly:
- the sealed-truth boundaries in BD-036, BD-037.01, BD-041.01 and BD-060: denied reads, channel rosters,
  pre-execution rejection and hiding commitments;
- the fresh-agent session protocol in BD-043, and the CLI conformance suite in BD-043.01;
- the twin-side sealed generator and its denied-read witness in BD-051.02.

## Dependency changes

The counts below are net of reversals within this round. Two operations are not counted:
- BD-037.02 → BD-042 was added, then retargeted to BD-042.01 (counted as → BD-042.01);
- BD-037 → BD-042 was removed, then restored.

### Added edges (31)

- **BD-036 → BD-024.** The §32.8 `gym tasks` and discovery verbs and the REF-604 next action are generated by BD-024's
  CLI forms (§34 generated verbs).
- **BD-039 → BD-020.** §11.7 (plan:1660–1688) says "Every monitor and null gate binds the following specs". The
  GATE-FCST-03 M0 DOT monitor with its registered null family is BD-020's. §32.9 (plan:10107) binds §11.7's specs.
- **Split edges** (the parent depends on each child): BD-037 → BD-037.01 and → BD-037.02; BD-041 → BD-041.01 and →
  BD-041.02; BD-042 → BD-042.01 and → BD-042.02; BD-043 → BD-043.01; BD-051 → BD-051.01 and → BD-051.02.
- **BD-037.01**
  - → BD-036: world, kernel and sealer.
  - → BD-060: §32.9 "Commit the canonical request digest, spend, private panel assignment with hiding commitment …
    before the first held run"; `Receipt.transcript_commitment: WorldCommitment`.
- **BD-037.02**
  - → BD-037.01: comparators are frozen `PolicyArtifact`s under the trusted interpreter. §32.5 requires the "same
    admissible information, guard and budget envelope as the candidate".
  - → BD-033 and → BD-035: moved from the parent.
  - → BD-042.01: settlement needs only the fold (§32.5, plan:9824).
- **BD-041.01 → BD-037.01.** §32.9 Seal names the "M1 production policy path"; that interpreter, admission and release
  path is BD-037.01's.
- **BD-041.02**
  - → BD-013: the portable-fixture registry and the independent rerun.
  - → BD-036: `ExogenousDrawKey` keying in `fquarry-sealer::seeds` (§13.4, plan:2096).
- **BD-042.01**
  - → BD-005: money.
  - → BD-021.01: the fold reproduces the KAT-AGG-01…15 fixtures.
- **BD-042.02 → BD-016, → BD-011 and → BD-005:** moved from the parent.
- **BD-043.01**
  - → BD-024: the M0 envelope fixture is repeated at M1 (§12.6, plan:1925).
  - → BD-041: the active M1 routes on the wedge.
- **BD-051.01**
  - → BD-019: the ingest spine (WP-08).
  - → BD-021.14: its 20 GATE-TWIN-01 fixtures are rerun on the production spine. BD-021.14's own outline says the
    production spine and `fquarry-market::public` "later reproduce these fixtures in BD-051".
- **BD-051.02**
  - → BD-036: the sealer and world compilation (WP-16).
  - → BD-021.14: the verifier-side §31.4 `BoundDisposition` reference model.

### Removed edges (9), all moved to the children

- BD-037 → BD-033, → BD-035 and → BD-036.
- BD-042 → BD-005, → BD-016 and → BD-011.
- BD-051 → BD-019, → BD-021.14 and → BD-036.

**Kept edges.**
- BD-037 keeps → BD-042 as the plan's §47 edge: §32.5 says "For any WP-16 cash promotion, require §39's sampled
  parity against pinned FA", and GATE-GYM-04 is at the parent.
- No BD-041 or BD-043 plan dependency was child-only, so they kept all of theirs.
- The M1 collectors and the bundle (BD-064, BD-065, BD-044) keep their plan edges to the split parents. The parents
  depend on their children and still issue the stage receipts, so no new collector edge is needed.

## Cross-batch notes (no action taken outside batch D)

1. **BD-006 (fq-b7q) and the DecisionCard schema.** BD-006 says the §27 DecisionCard arrives at M2 (WP-24). But M1
   GATE-DEC-01 (BD-040) needs the schema, and §36.4 (plan:11613) puts it in `fquarry-core::contract` "during the early
   milestones". BD-040 now adds the schema as its first consumer (DESIGN). The owner of BD-006 may want to align its
   note.
2. **BD-068.01 (fq-ia2) is reused at M1.** BD-064, BD-065 and BD-044 run its collection and assembly modes with
   `--milestone M1`. The modes must therefore take the milestone as a parameter, which BD-068.01 step 1 ("for a
   milestone") already implies.
3. **Stage receipts after a split.** BD-065 states the rule: for a stage row whose producer bead was split, the receipt
   stays under the parent. A child receipt is accepted only when the trust root registers the child as a split of the
   row's producer. Other batches that let a child issue a receipt need that registration.

## PLAN-DEFECT list

1. **D1. G-COMMITMENT-1 refusals have no registered code.**
   - Evidence: the menu refusal and the length-class overflow have no registered FQUARRY-REF code. The plan says
     "pad the canonical body to a registered length class and refuse publication"
     (COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:2193). INV-LEDGER-5 / G-COMMITMENT-1 "refuses publication on any
     difference" (:2265–2267). §32.9 says "G-COMMITMENT-1 refuses a menu whose recomputed public contexts differ"
     (:10027). None names a code or exit.
   - Proposed fix: register one code, in the 230 ledger block or the 600 gym block, with exit 8 and next action
     `fquarry gym verify --receipt <ref>`. Until then, BD-060 says to register a code in `registries/refusals.toml`
     with the lead before use, and never to reuse an unrelated code.
2. **D2. No bead owns the M1 collection and assembly drivers.**
   - Evidence: §46.3 (:14317–14322) has BD-064 measure GATE-SCOPE-01 on the finished M1 tree, and has BD-065 and
     BD-044 run on "the same release cut". At M0, polish created BD-068.01 to land the BD-068 and BD-025 drivers
     before BD-067 froze the cut. The plan names no owner for the M1 drivers (`tests/e2e/bd-065.sh` and
     `tests/e2e/bd-044.sh`). Whichever of BD-065 or BD-044 commits its own driver changes the cut, so BD-064 would
     have to measure again.
   - Proposed fix: add to the §46.3 M1 paragraph that "the measurement bead commits the collection and assembly
     drivers, milestone-parameterised from the M0 tooling, before freezing the cut, so the collectors and the bundle
     add no source". BD-064 now does this (DESIGN).

BEADS R1 D DONE beads=17 changed=17 split_children=9 edges_added=31 edges_removed=9 plan_defects=2
