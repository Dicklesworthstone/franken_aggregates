# E1 integration report · cod_4 · P2

| Item | Decision (agree/partial/disagree) | What was done or why not |
|---|---|---|
| I01 | agree | §11 binds lifetime spending to `ClaimFamilyId`, including calibration validation under its registered claim and error event. The independent roster retains abandoned admissions, exact retries and changed policy, alias, author, checkpoint, comparator and analysis controls. The 100-request control checks .920483 reset risk against .049505 total reserved spend. |
| I02 (types) | agree | §8.4 preserves full-set and paired-policy proof and adds `NumericalProofReceipt`, `CoverageContract`, `SetCoverageReceipt` and explicit failure composition. §8.7 contrasts 100 marginal intervals with simultaneous allocation and tests changing an exact constraint to an estimated one. |
| I07 (types) | agree | §8.4 gives `BoundReceipt` orthogonal feasibility, direction, materiality, coverage and proof fields. The type contract retains positive direction for [1,4] at m=3. The fixture covers 28 endpoint pairs plus gap, reversal and infeasibility cases. |
| I03 | agree | §11.7 keeps the exact-binomial cutoffs and adds `NullFamilySpec`, `AlarmEventSpec` and an e-process proof contract. KA-AGG-34 and the sequential controls distinguish pooled, regime, full-family and repeated-look claims. |
| I04 | agree | §8 replaces the exclusive term with one validated `UncertaintySpecRef` carrying joint support, shared latents, structural alternatives and residual uncertainty. `DecisionBoundary` provides derived flip views. KA-AGG-36 covers coupled and uncoupled costs and shared tails. |
| I05 | agree | INV-CLAIM-1 uses the replacement text. §8.4 keeps full provenance, numerical influence, restrictions and execution authority separate and validates dependence, support and measurement identity. Controls cover common-input cancellation, independent and replicated sensors, and restricted ancestry. |
| I10 | agree | §11.4 freezes selection, benefit range, constraints, protected strata, tail and width. §11.7 KA-AGG-37 exercises the 90/100 overall and 0/10 selected cases, held positive, adaptive-subgroup holdout and width control. |
| A04 | agree | The existing decimal strings, range, reduced ratios, exactness fixtures and basic duplicate-key rejection already met much of the request. §12.4 pins RFC 8785 JCS with a versioned, purpose-bound payload, strict preparse rejection and exact POSIX nanosecond timestamps. §12.6 adds Rust, JavaScript MCP codec and verifier parity. |
| A05 | agree | §13 retains fenced, root-last publication and exact effect retry. It specifies per-backend durability profiles, ACK barriers, failure and restore behavior, checkpoints, pinned-root collection and authorized payload retirement. GATE-LEDGER-03 stages these at M0 and M1. |
| A06 | agree | §13 restricts deterministic CAS identifiers and uses the sealer's randomized, scoped commitment shape for protected content. It covers head, manifest, cache and diagnostic projections. §32.9 owns GATE-SEAL-02 and PX-AGG-24. |
| A08 | agree | §13 keeps the serial reference and cross-world concurrency. Optional intra-kernel parallel admission requires fixed partitions and reduction trees, an accumulator proof, canonical result and refusal parity, and measured improvement under INT-NUM-001. |
| A09 | agree | §13 binds immutable source events, pure upcasts, named projections and archived readers. Budget and progress contracts cover decode, traversal, arithmetic, iterations and same-timestamp transitions. GATE-LEDGER-03 checks original/revised interpretations and preservation of head and logical time at refusal. |
| A12 | agree | §§12–13 expose the actual committed head, freshness, processing lag and source coverage for reads, including cache and offline paths. Controls exercise an aging cached cut and interrupted ticket export with sequence-gap recovery. §34 owns workload objectives. |
| Clause 4 (types) | agree | §8.4 distinguishes declared-set proof from target coverage, records the combined failure guarantee, and retains the strongest supported status on every axis. §31.4 consumes this shared contract. |
| Clause 5 | agree | The validated uncertainty root preserves dependency structure. Applicable confidentiality predicates compose by conjunction and survive cancellation unless a scoped release authorizes disclosure. §38 owns predicate definitions. |
| Clause 10 | agree | §§12–13 bind exact transport, signed bytes, acknowledged durability, restore, old cuts, retention and protected commitments. New time and wire fixtures extend the existing exact-number checks. |

## P8 rows requested

| milestone | gate | stage and scope | exit/capability/monitor | fallback |
|---|---|---|---|---|
| M0 | GATE-CLAIM-01 | Add validated roots, joint uncertainty KA-AGG-36, derivation/influence, confidentiality and paired bound/coverage controls to the existing standalone claim battery | exit | date moves (KILL-CLAIM-1) |
| M1 | GATE-CLAIM-01 | Audit all signed-wedge decision claims for one validated root and correct influence, release and any applicable bound proof | exit | date moves (KILL-CLAIM-1) |
| M1 | GATE-FCST-02 | Block-valid sizing, family roster/retry, null-scope KA-AGG-34, sequential scope and selected-cohort KA-AGG-37 alongside comparator and omission controls | capability | KILL-FCST-1, descriptive scores |
| M0 | GATE-FCST-03 | DOT monitor with registered null/alarm event and horizon. Qualification remains information-triggered | monitor | KILL-FCST-1 |
| M3 | GATE-FCST-04 | Exploratory matched cohort with registered null/alarm scope for any inferential alarm | monitor | KILL-VALIDITY-1 |
| M0 | GATE-SURF-02 | Add exact timestamps, canonical signed-byte parity and strict JSON rejection to the envelope fixture | exit | date moves (KILL-SURF-WIRE) |
| M1 | GATE-SURF-02 | CLI routes include exact/signed codec conformance and fresh/stale read-cut projection | exit | date moves (KILL-SURF-WIRE) |
| M2 | GATE-SURF-02 | MCP routes preserve exact/signed bytes and committed-head, freshness and lag disclosures | exit | date moves (KILL-SURF-WIRE) |
| M2 | GATE-SURF-02 | DecisionCard routes preserve scope, bound statuses, exact/signed transport and read-cut freshness | exit | date moves on envelope, effect or scope failure. narrow: independently verified descriptive views on decision-evidence shortfall |
| M3 | GATE-SURF-02 | TUI routes preserve exact/signed transport and visible committed-head freshness | exit | date moves (KILL-SURF-WIRE) |
| M0 | GATE-LEDGER-03 | Barrier fault matrix, failed flush and ENOSPC, witnessed clean-host restore and exact retry. Include original/revised replay and bounded lifecycle controls | exit | date moves (KILL-LEDGER-1 containment at independently verified scope) |
| M1 | GATE-LEDGER-03 | Qualify macOS and Linux profiles, checkpoint/GC with active old cuts, authorized retirement and read freshness, burst and interrupted import controls | exit | date moves (KILL-LEDGER-1 containment at independently verified scope) |
| M0 | INT-NUM-001 | Retain required oracle parity and record optional parallel admission on 1/4/16 threads across both targets with result, refusal, draw and measured cost controls | exit | date moves on oracle mismatch. Independently witnessed serial reference for optional parallel shortfall |
| M1 | GATE-SEAL-02 | P5-owned exit consumed by §13.4. Verify protected CAS projections and authorized openings on both platforms | exit | date moves (KILL-GYM-SEAL) |

## Seams forwarded

- **P4 §§29.8, 31.4–31.8 and PD:** “Construct the shared §8.4 `BoundReceipt` with both proof receipts and all five status fields. Derive `BoundDisposition` for routing. Preserve positive direction on [1,4] at m=3 and require L>m for material superiority. Keep variant enumeration separate from target coverage. Register selection support for transfer and promotion.”
- **P5 §§32, 34:** “Use the §11 canonical `ClaimFamilyId` and atomically record spent admissions before held feedback. Bind every monitor and null gate to `NullFamilySpec` and `AlarmEventSpec`. Consume the selected-cohort controls for promotion, and enforce §13's typed same-timestamp fault at the Sim event-queue boundary.”
- **P5 §32.4 and P4 §31.4:** “Use the sealer-owned `WorldCommitment` for public hidden truth, holdout assignments and sensitive transcripts. Apply the §13 CAS projection guard to public links, head and parent references, status, traces and diagnostics. Feed the PX-AGG-24 opening and projection controls into GATE-SEAL-02.”
- **P3C §§24, 27 and P5 §34:** “Project §13 `ReadCutEvidence` on every query result. Reuse it as the basis of `QueryReadStamp` and the `ServiceObjective` receipt. Distinguish per-source observation age from processing lag. Reconcile authenticated exports and sequence gaps with original ticket identities during reconnect. Use the §8 uncertainty root and decision boundary in card views.”
- **P3A §§16–17:** “Reference §11's selection, economic-stratum, loss-tail and width support when plant and Tally coverage is used for promotion. Reuse the §8 coverage distinction for claims about jointly uncertain state.”
- **P6A §§35.7, 36, 39:** “Reuse §13 durability and bounded-reader contracts at the runtime and exchange seams. Exercise optional 1/4/16-thread admission under INT-NUM-001 against the witnessed serial reference. Preserve §12 exact decimal strings and signed-byte rules on admitted wire/projection schemas.”
- **P6B §38 and F:** “Expose the scoped `ConfidentialityPredicateSet` for §8's evidence relations. Propagate the conjunction through cancelled inputs and grant-bound derivatives. Record permitted tombstone metadata and retained replay scope for authorized payload retirement.”
- **P7, PD, PH and PI:** “Carry the ADJ-E1-13 replacement into §40.7 and App. D.8. Adopt `ClaimFamilyId` as the sole lifetime spend key in the forecast and confirmation registry schemas. Register §11 alarm scope and §34 service objectives. Regenerate the refusal and format projections from the part registers.”
- **P01, PG and spine:** “Replace the old `UuTerm` contract example and schema name with `UncertaintySpecRef`. Use the §8 uncertainty, coverage and influence vocabulary in the glossary.”

## Checks

- `gen_registers.py planning/plan_parts --out /dev/stdout` exited 0 with zero register problems. Used stdout to keep this pane's writes limited to P2 and this handoff.
- `assemble_plan.py --draft --check` exited 0 with 48 sections and 10 appendices. The ledger stage note is addressed by the two requested GATE-LEDGER-03 rows. Other E1 stage notes were also present in the shared draft.
- `audit_surface.py` exited 0 with zero findings on the final shared snapshot.
- `audit_fallbacks.py planning/plan_parts` exited 3 on the final shared snapshot, with zero P2 findings and six elsewhere. Three findings are missing P8 rows for GATE-HAUL-02, GATE-ACCT-03 and GATE-SEAL-02. Three are P6B fallback mismatches.
- Exact rational arithmetic reproduced the mixture CDF .9993090263, reset risk .9204827101, spend .0495049505, ever-alarm risk .9524474921 and whole-set coverage .0059205292 versus .9512175302. Verified the P2 line cap and removed-use checks. Runtime capabilities and native storage profiles remain qualification targets.
