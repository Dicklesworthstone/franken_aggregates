# AGENTS.md - FrankenAggregates

> Guidelines for AI coding agents working in this aggregates simulation, twin and gym codebase
> (`franken_aggregates`; crates `fquarry-*`; binaries `fquarry`, `fquarry-sealer`, `fquarry-verify`,
> `fquarry-mirror`, later `fquarry-mcp`, `fquarry-tui` and an optional `fquarryd`).

---

## RULE 0 - THE FUNDAMENTAL OVERRIDE PREROGATIVE

If I tell you to do something, even if it goes against what follows below, YOU MUST LISTEN TO ME. I AM IN
CHARGE, NOT YOU.

---

## RULE 0.1 - VALUE DELIVERY OVER PROCESS: NO PROCESS PORN

FrankenAggregates is early. The first deliverable is M0, "a core that refuses correctly, and clocks that started"
(plan §45.2): the epistemic core, the sealer under its own OS user, the KA-AGG battery, the Week-1 mirror and the
Day-1 forecast tape. Every hour spent on meta-infrastructure is an hour not spent on the code that conserves a
parcel, refuses an unsupported claim, or registers a forecast before it resolves.

**Process is never the product unless the user explicitly asks for process work.** Beads, plans, Agent Mail,
audits, registries, manifests, provenance, logging, CI, harnesses, dashboards and status reports exist only to
support delivery.

### The product/ceremony boundary

Does production code branch on this artifact? If yes, it is product state. If only humans and status reports read
it, it is process, and it may exist only if it names:
1. a concrete consumer;
2. the gate it enforces;
3. the observed defect class that justifies it;
4. its retirement condition.

### The value test

Before doing non-product work, answer all three:
1. What concrete capability, correctness defect or immediate blocker does it address?
2. Is it the smallest direct action that addresses it?
3. Will its likely value exceed its cost right now?

If any answer is unclear, **do not do the work**. Return to implementing the requested functionality.

### Hard scope limits

- **Real code and real tests come in the same unit of work.** Not allowed:
  - faked tests;
  - mocks or fixtures presented as live proof;
  - weakened assertions;
  - hard-coded success paths;
  - `todo!()` or `unimplemented!()` in committed production paths.
- **Refusal discipline.** A typed refusal (`FQUARRY-REF-*`) beats a fabricated or silently clamped number. But
  refusal-only work never closes a bead that promises a positive capability.
- **Reviews stay narrow.** A review request authorizes:
  - reading the relevant code;
  - reproducing concrete defects;
  - the smallest sound fixes and focused regressions.

  It does not authorize redesigning adjacent infrastructure.
- **No bloat.** Never turn a small repair into hundreds of lines of harness, schema, logging or planning without
  explicit approval. Do not build a validator for a validator or a harness for a harness.
- **Registries are data.** A registry gets a schema, a `registry-check` and a golden test, and nothing more.
- **Stay on target.**
  - Do not chase a failure already present on `HEAD` unless it blocks the requested deliverable.
  - Do not spawn an agent swarm for a narrow task.

### Implementation must dominate

Spend the dominant share of effort on working product code and its direct known-answer, property and
integration tests. Prefer an existing test seam over a new framework. Run the narrowest relevant checks while
iterating.

### Mandatory checkpoint and stop rule

At the first sign of scope expansion, state:
- the outcome;
- the files involved and the size of the expansion;
- why it is necessary;
- the smaller alternatives.

If that cannot establish immediate value in a few sentences, ask first. When work has drifted into process porn,
stop, freeze the tree, disclose the state and wait.

---

## RULE NUMBER 1: NO FILE DELETION

**YOU ARE NEVER ALLOWED TO DELETE A FILE WITHOUT EXPRESS PERMISSION.** Even a new file that you yourself
created, such as a test file. You must always ask and receive clear, written permission before deleting a
file or folder of any kind.

---

## Irreversible Git & Filesystem Actions - DO NOT EVER BREAK GLASS

1. **Absolutely forbidden commands:** `git reset --hard`, `git clean -fd`, `rm -rf`, or any command that can
   delete or overwrite code/data, unless the user explicitly provides the exact command and states, in the
   same message, that they understand and want the irreversible consequences.
2. **No guessing:** if there is any uncertainty about what a command might delete or overwrite, stop and ask.
3. **Safer alternatives first:** `git status`, `git diff`, backups, hand-written patches.
4. **Mandatory explicit plan:** even after authorization, restate the command verbatim, list what will be
   affected, and wait for confirmation.
5. **Document the confirmation** in your final response: the authorizing text, the command, the time.

Never stash, revert, overwrite or otherwise disturb another agent's work.

---

## Git Branch: Canonical `main`, Mirrored to `master`

All work happens on `main`. The only other permitted branch is `master`, an exact mirror of `main`.
After publishing `main`, fast-forward both local and remote `master` to the same commit. Never develop on
`master`, force-push it, or discard unique history to make it match; integrate useful work into `main` first.

## RULE 2: NO GIT BRANCHES. NO GIT WORKTREES. EVER.

**Forbidden:**
- feature branches, `git checkout -b`, `git switch -c` and `git worktree add`;
- pushing refs other than `main` and its `master` mirror;
- creating pull requests;
- scratch clones of this repository used to isolate work;
- any tool that creates branches or worktrees as a side effect.

**Instead:**
- commit to `main` when the work is ready, and keep unfinished work in the tree;
- coordinate through Agent Mail reservations and Bead IDs;
- never revert or stash another agent's changes.

## RULE 3: NO GITHUB ACTIONS EVER — USE `/dsr` ONLY

**Forbidden:**
- creating, editing, invoking, or relying on GitHub Actions (`.github/workflows/`, workflow YAML, `gh run`, `gh workflow`) for CI, verification, testing, packaging, releases, or **anything else**;
- proposing GitHub Actions as a build, check, or release mechanism (`GATE-SCOPE-01` also refuses `.github/workflows/` with `FQUARRY-REF-534`, exit 8).

**Instead:**
- **ONLY** ever use `/dsr` (Doodlestein Self-Releaser, local/fleet builds, cross-platform releases, and supply-chain verification) and our RCH worker fleet for builds, checks, and releases.

---

## Project Truth Sources

- `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` is the technical constitution: architecture, claims, invariants,
  gates, milestones, crates, work packages (§46) and beads (§47). It is about 16,000 lines. Find the sections a
  task needs with `grep -n '^## '` and read those; do not read it end to end.
- `planning/PLAN_SPINE.md` holds the binding conventions: names (§S1), labels (§S2), ID families and areas (§S3),
  the crate atlas (§S9), refusal blocks and exit codes (§S10) and the program invariants INV-P1…INV-P10 (§S11).
- `MOR_CASE.md` is the evidence register (983 indexed rows). Its Verification Ledger overrides the row text where
  it says CORRECTED or PARTIAL. `planning/brenner/analyses/ADJ_lead_X1-X8.md` holds the lead's rulings (`ADJ-…`),
  which override the design passes B1–B8 (§0.2).
- The rest of the record is cited by anchor: `planning/research/` (nine reports, R1…R8), `planning/brenner/`,
  `planning/idea_wizard/`, `.mor/run-20261128T193000Z/` with `MOR_CLAIMS.jsonl`, and `planning/review/`.
- DR1 and DR2 (`deep-research-results-chatgpt*.md`) are unverified owner documents with recorded errors (E018, E020).
- Once they exist, `registries/*.toml` (Appendix H.1) are the single source for verbs, refusals, sources, dialects,
  scope, lifts, rider dispositions, the power register and service objectives. Each crate has a `CONTRACT.md`.

When this file and the plan disagree on a technical rule, the plan wins; flag the discrepancy.

---

## FrankenAggregates - This Project

FrankenAggregates is a bottom-up simulation system and gym for U.S. construction aggregates: crushed stone and
construction sand and gravel. It adds a national and metro twin built from free public data, and an agent-operable
layer that can later shadow real aggregates companies read-only (§0.1).

| Component (§1.4) | What it does | Home |
|---|---|---|
| Bottom-up simulator | deposit → blast → slates → stockpiles → quality → haul → market → books | Part III |
| National and metro twin | one public evidence spine; national roll-up and metro (DFW first) views | Part IV |
| Gym | sealed worlds, frozen policies, paired confirmation, planted exploits, a forecast tape | §32 |
| Agent-operable layer | one envelope over four worlds, mandates and admission, robot-first CLI | §§33–34 |
| Operator learning | tenant-private calibration, operator-run studies, evidence procurement | §§24, 27 |
| Joint design and capital | slates, plant topology, schedule, logistics and capital on one cash ledger | §§16, 26 |
| Decision cockpit | human views over the same query layer the agent uses | §34 |
| Substrate | asupersync and the franken suite, FrankenSim lifted, franken_accounting out of process | Part VI |

The simulator conserves dry mass and water on six clocks: Event, Hour, Day, Week, Quarter and Year (§9.4). The gym
has five season kinds: Dispatch, Campaign, Commercial, Reserve and Franchise (§32.4). There are four worlds
(ADR-AUTH-01, §33):
- **Sim** is the only world that commits modelled business effects, and only under a mandate.
- **Replay** reconstructs an immutable recorded cut, read-only.
- **Shadow** serves an approved tenant's read-only observations and private drafts.
- **Reality** serves licensed public analysis and scoped forecast registration.

A signature, score or world change never widens the world. A score confers zero side-effect authority (ADJ-P-4).
Flagships FA-1…FA-5 (§6.1) and programs FP-1…FP-8 (§6.4) each enter through their own typed acceptance receipt and
stay `Pending` while their gates are unmet.

### What this project is NOT (plan §1.5, §5)

- Not a controller. No actuator to a real plant, scale, fleet, dispatch, quoting, banking, filing or securities
  system exists in any build (NONGOAL-1, INV-P3). People implement every treatment.
- No legal, tax, engineering, appraisal or investment advice (NONGOAL-2).
- Not competitor intelligence (INV-P8, NONGOAL-3). The `DealCleanRoom` stays disabled until OPEN-CAP-4.
- No reserve or resource disclosure, qualified-person sign-off or geotechnical sign-off (NONGOAL-6).
- Not a complete national map: coverage is claimed per support with its denominator (NONGOAL-7).
- No Canadian operations (NONGOAL-4); no industrial sand, frac sand, dimension stone, cement or lime (NONGOAL-5).
- Not a general ledger: franken_accounting is the book of record, reached only as a subprocess (§39).
- Not safe by refusal: a policy that declines every profitable feasible action fails GATE-GYM-07 (ANTI-6).
- No lines-of-code budgets (NONGOAL-8). The anti-goals ANTI-1…ANTI-7 must be impossible or loudly refused.

---

## THE CLAIMS - NEVER CONFLATE THEM (plan §1.3, §24.8, §40.10)

Every evaluation names its `EvaluationDesign` (ADR-STUDY-01). Each kind of claim has its own evidence and ceiling.

| Claim | Evidence | Ceiling |
|---|---|---|
| Simulator paired contrast | Sealed Sim worlds and a frozen policy | The simulator only; `ModelConditional` |
| Observational concordance | One tenant's read-only Shadow exports | Observed decision and outcome; not causal |
| Operator-run study | A trial or qualified quasi-experiment | Its narrow effect; broad skill stays `Pending` |
| Public monitor lane | Reality forecast tape, `RL-AGG-01..05` | Its stated releases; never operating skill |
| Verification verdict | Independent `fquarry-verify` rerun | The declared bundle and pins; never sufficient |
| Booked money | A verified FA receipt at the pin | One effect at a named cut; a Sim fold is `NotBookedInFA` |

Sources: §32.12, §33.11, §24.8 (FP-2), §38.11 (ADJ-P-6), §40.1, §39.5 (INV-ACCT-4). Also never conflate:
- **Measurand families** (§8.4): `World` (custody weight), `Contract` (pay quantity, DOT eligibility) and
  `Counterfactual` (extra shift output). One number under another observation operator is another claim.
- **Independence properties** (ADR-VERIFY-06): custody, recomputation, implementation and empirical measurement,
  each with its own evidence. A different OS user supplies custody only.
- **Parity and correctness.** Bridge and fold parity never certify accounting policy (ADR-ACCT-21, KAT-AGG-17).
  Algebraic parity qualifies only the circuit math (§37.7). A proof over a declared set says nothing about whether
  the set holds the truth (§40.7).
- **Public totals and sites.** A public-twin claim never exceeds its evidence support, and state fit never promotes
  a site claim (INV-P10, ANTI-2). Agreement with USGS can be agreement with the same MSHA hours (E735, ADR-DATA-04).
- **Gate states** (§40.5): `Pass` (only from `fquarry-verify` on an independent rerun), `PassSelfVerified` (a
  producer's own check; the gate stays open), `Fail`, `Pending` (never a pass) and `Ineligible`.

---

## Evidence Labels And Honesty Rules

Every load-bearing statement in docs, commit messages and reports carries a label (§0.1, spine §S2):

| Label | Meaning | Required companion |
|---|---|---|
| **FACT** | Verified | An anchor: `E###`, `path:line@commit`, a command, or a URL with access date |
| **DESIGN** | Proposed by the plan | The decision id (`ADR-…`) and a one-paragraph why |
| **HYPOTHESIS** | Testable, untested | The test, its cost and what would kill it |
| **TARGET** | A measurable goal | The gate that measures it |
| **OPEN** | Unresolved | Owner, deadline milestone and a fail-closed default |
| **[U]** | Source not verified locally | Context, never proof |

A computed number shows its inputs as a DERIVATION (spine §S2). In code, evidence classes run from `Measured` to
`Assertion`, calibration is a separate status, and knowledge states and absence classes A0–A4 are typed (§8.4).

1. **Never regenerate an expected value from the candidate.** Expected values are derived independently of the
   implementation (ADR-VERIFY-04, BD-021). A mismatch is a defect until proven otherwise.
2. **Register before resolve (INV-P4).** A forecast is registered before its resolution data exist, under an
   independent time witness. Host wall-clock time does not prove chronology (§11).
3. **No naked numbers (INV-P2).** Every number carries units, support, basis, as-of time and evidence class.
4. **Refuse, never clamp or plug.** A reconciliation never closes with a plug (INV-P9). Ton, moisture, freight
   and price bases never convert implicitly (ADR-CORE-01, G-BASIS-1). A refusal propagates except through a
   registered fallback (INV-CLAIM-3). A suppressed or uncollected cell stays a typed absence, never 0 (INV-DATA-6).
5. **Evidence never upgrades through derivation (INV-CLAIM-1).** FrankenSim answers keep the `Estimated` ceiling
   (§37.5). Synthetic output carries `synthetic: true`.
6. **Report failures as failures.** A missing, duplicate or wrong-cut step is `Fail`, never partial credit
   (INV-VERIFY-2). Anything short of §0.4 "Implemented" is "exists", "scaffolded" or "planned".
7. **Working trees are not evidence.** `ObservedWorkingTree` and `NotReproducedHere` premises never support FACT
   (INV-VERIFY-8). An `UNPINNED` build never counts toward a gate (ADR-VERIFY-03).

---

## Data, Confidentiality And Privacy

- **Typed lanes** `Synthetic`, `Public` and `Tenant` (§7 L4). Every manifest carries an unremovable
  `synthetic: bool`. Synthetic, `RealEntityAnalog` and oracle `Transferred` artifacts never satisfy a real-data
  gate (FQUARRY-REF-259, ANTI-4). `Analog-Limestone-01` is synthetic and labelled so.
- **No stand-ins.** A missing input exits 5 (foundation I/O); a missing or hash-mismatched registered CAS artifact
  refuses with FQUARRY-REF-267, exit 8 (§7 L4, §38.6). Neither ever falls back to a stand-in.
- **Mirror custody (ADR-DATA-02, INV-DATA-3).** Raw fetching runs only inside `fquarry-mirror` under a non-agent OS
  user. Raw CAS is private to the mirror and authorized ingest. Agent CLI verbs never fetch raw external URLs, and
  only `fquarry-mirror` writes to `mirror/`. Keep raw mirror bytes and tenant data out of git and out of rch syncs.
- **Licence tiers (ADR-DATA-01, Appendix F.2).** Each source has exactly one tier:
  - `T1PublicDomain`: verified U.S. federal works and CC0;
  - `T2OpenAttribution`: exports need a matching `FMT-NOTICE-1` (FQUARRY-REF-253);
  - `T3IsolatedOrFactsOnly`: citation and facts only, no raw export (FQUARRY-REF-264);
  - `T4Banned`: absorbing.

  Capture `terms_url` and `terms_sha256` before first import. Never infer T1 from a `.gov` host: private SEC filer
  exhibits are T3. ODbL layers (OSM, Overture) are T4 unless OPEN-DATA-1 clears them. Derivatives inherit the
  `LicenceSet` union (INV-DATA-1). Standards (ASTM, AASHTO) supply method IDs, editions and public numbers only.
- **Suite licence rider (ADR-LIC-01, OPEN-LIC-1).** Every Franken-suite `LICENSE` carries the OpenAI/Anthropic
  Rider. Check the pinned `LICENSE` bytes, never the `Cargo.toml` SPDX field. Until the licensor decides OPEN-LIC-1
  (M0), no gym or harness run may invoke a Restricted-Party-hosted model (FQUARRY-REF-269, exit 7). Owner-run local
  deterministic or scripted baselines remain admissible. Splitting processes or wrapping an API does not clear it.
- **Confidentiality (ADR-DATA-03).** Restrictions compose as a `ConfidentialityPredicateSet` conjunction;
  satisfying one never discharges another. Joint releases get a differencing audit, and California SMARA outputs
  need at least 3 mining operations (FQUARRY-REF-252). Quarantine strips personal contact fields and runs a
  residual scan (FQUARRY-REF-265). Listed-operator non-public data stay restricted and potential MNPI until a
  human classifies them (ADR-AUTH-05).
- **Tenant data.** The private corpus `MVC-2` needs a signed read-only grant (OPEN-DATA-6, OPEN-PROG-2). A fitted
  `TwinCalibration` never reaches another tenant, the public twin or a public benchmark (ANTI-7, FQUARRY-REF-460).
- **Personal data never enters the repository**: not in fixtures, docs, examples or commit messages.
- **The competition wall (§21, INV-P8, ADJ-P-8).**
  - No non-public competitor data enters any store (FQUARRY-REF-701). Taint is screened by provenance before
    persistence, never by field-name scrubbing.
  - No joint pricing, rival tracking, signalling or bid rotation (FQUARRY-REF-702, G-WALL-2).
  - An operator-benchmark run has one agent-controlled firm; rivals are frozen synthetic policies (INV-WALL-2).
  - Bid-tab pricing joins need at least 3 distinct non-own bidders per item-letting cell (G-WALL-1).
  - Legal constraints are constraints, never priced (INV-P6). No real quote or customer price (FQUARRY-REF-704).
    Pricing stays Sim-only during counsel review (OPEN-PROG-1); external artifacts need human review (OPEN-WALL-1).

---

## Pins

| Item | Pin and posture (plan §35.4, Appendix F.1) |
|---|---|
| asupersync | `=0.7.0` Consume candidate, `main` only, owned by `fquarry-runtime`; one package id per target |
| Features | `slim-runtime-profile` and `process`, defaults off; `sqlite` and `simd-intrinsics` stay out |
| Other closures | `fsqlite =0.5.1` (ingest); `fastmcp-rust =0.14.0` (mcp, M2); `ftui =0.11.1` (M3) |
| Suite crates | `franken-kernel`, `franken-evidence`, `franken-decision` `=0.7.0` candidates |
| Toolchain | Stable on `main` (GATE-SUB-STABLE-01); recorded M0 fallback `nightly-2026-08-31` |
| Targets | `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu` |
| FrankenSim | `1db0c116997d5a8fcbd06483c1ecb48b9de44578`: Lift, Data and Oracle; never linked |
| franken_accounting | `455fd0fd5f3a4b512f54685e96249924362e4385`: Worker posture; never linked |
| franken_mining | Lift and Pattern at `f3134cb295a874e7118b36f50a57fecc2605e91e` |
| franken_networkx | Simplex lift at `16d42659c99c5dca6112ca64de8dd6a3c0365a6f`; Oracle `=0.4.1` (dev-only) |
| Lock | `franken-stack.lock`: one `StackUseRecord` per admitted use, full 40-hex commits |

How FA is reached (§39, ADR-ACCT-24):
- Only as the subprocess `fa --json` at the pin, through `FMT-FAINTENT-1`. No FA crate exists in any closure.
- M0 runs the KAT battery at the pin, M1 a native spike in `fquarry-runtime::fa_bridge`, M2–M3 a tenant-gated
  Shadow comparison. M4 unlocks `fquarry-fa-bridge` and book status after independent admission.
- FA's own exit table is translated at the bridge (FQUARRY-REF-501…508). An unknown outcome after a possible send
  (exit 9) is resolved with `fquarry acct reconcile --slot ID --json`, never with a fresh posting key.
- The `target/debug/fa` binary behind the planning observations differs from `455fd0fd` (ADJ-E1-38), and the FA
  working tree differs from its pin (ADR-VERIFY-03). Pinned-build qualification is pending on the runner (§39).

No remote branch contains the FrankenSim or FA pin. OPEN-PROG-3 (owner, M0) decides between pushing them and
shipping `PlanEvidenceBundle` archives; the default is archives. Agents never push or edit sibling repositories.
Moving a pin reopens the affected rows, and old fixtures stay receipts for their original pin (INV-SUB-3).

---

## Toolchain, Unsafe Code And Lints

- `main` targets stable Rust; a nightly-only dependency needs its own ADR and pin (ADR-SUB-03). The plan names no
  stable release or edition: OPEN-SUB-1 (runtime lead, M0) resolves the stable graph and build.
- `fquarry-core::data_contract` is `#![forbid(unsafe_code)]` (§38.4). The plan sets no workspace-wide unsafe
  rule, so do not add `unsafe` anywhere without explicit owner approval.
- The plan sets no clippy profile. A lint bans the no-claim flag names as string literals outside the generated
  module (§7 L14). The offline verifier uses audited Rust primitives, never hand-written cryptography (§36.4).
- Determinism is a product feature (§13.4). INV-P5: same inputs, build and determinism class, identical outputs.
  - kernels are pure functions of typed inputs and `KernelCtl`, with pinned Philox key/counter mapping;
  - shared innovations are keyed by `ExogenousDrawKey`, never by call order; policy randomness has its own namespace;
  - fixed reductions and tie-breakers; the serial `max_threads = 1` kernel is the reference;
  - a parallel kernel needs a `ParallelKernelAdmission` with 1/4/16-thread parity (INT-NUM-001);
  - classes are `Exact`, `BitwisePortable`, `DeterministicPerIsa` and `ThreadVariant` (exploration only).

### Dependency Policy (plan §35, §36)

- **Closures.** `main`, `ingest`, `mcp` and `oracle` each have their own lock and toolchain. A closure is created
  only when an admitted consumer needs it (ADR-SUB-02). They share only `fquarry-wire` and `exchange/` files.
- **Never linked.** One asupersync package id in `main`; FrankenSim and franken_accounting are never linked
  (INV-P7). `main` has no FA, FrankenSim or `fsqlite` edge (INV-SUB-1).
- **One `Cx`.** Only `fquarry-runtime` holds `asupersync::Cx` call sites (ADR-RT-01, INV-RT-1). Kernels never see
  a `Cx`, a host I/O handle or worker types.
- **Direction.** Drivers depend on domain interfaces, and those depend on core. `fquarry-wire` has no core or
  runtime edge. Packages never call back into the driver for I/O or sealed truth. No back-edges (G-SCOPE-1).
- **Oracles only.** HiGHS, SciPy, NetworkX, PROJ, GDAL, PDAL, `frankenscipy =0.5.1` and `franken_networkx =0.4.1`
  run in the dev-only `oracle` closure (§40.2). `frankensearch` and `frankengraphdb` are not admitted.
- **Use records.** Every parser and numerical dependency needs a use record in its closure. `xtask
  check-stack-use` checks package identity, the full feature union, normal use sites and banned edges (G-SUB-1).
- **Lifts.** Lift whole leaf-file closures with rights, provenance and parity (ADR-SUB-04), registered in
  `registries/lifts.toml` and checked by `xtask check-lifts`.

If you need to violate a rule, stop and redesign the API.

---

## Workspace Crates

Modules come first. Each is written with its future crate boundary and its own contract section, so a split at
its unlock milestone is mechanical (ADR-SCOPE-01). `registries/scope.toml` binds packages and verbs to the
milestone (ADR-SCOPE-02). At M0, BD-002 registers the §34.7 M0 roster and its `scope.toml` bindings, and the named
beads wire the routes. From M1, each bead that wires a route writes its own `registries/verbs.toml` row and its
milestone binding in `registries/scope.toml` (§34.7). BD-002 owns the schema and the generated parser. A capability
route (`geo` by BD-053, `site cockpit` by BD-063) binds only with its own admitted capability receipt, and no exit or
collector bead waits on a capability bead (§34.7, §46.3). No crate outside the atlas (§36.4) without explicit user
approval.

- **main, M0 (7):** `fquarry-wire`, `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, `fquarry-sealer`,
  `fquarry-verify`, `fquarry-cli`; plus `xtask`, which is not counted.
- **main, M1 (+5):** `fquarry-materials`, `fquarry-plant`, `fquarry-tally`, `fquarry-market`, `fquarry-gym`.
- **ingest, M0:** `fquarry-mirror` (binary) and `fquarry-ingest`. **oracle, M0:** `fquarry-oracles` (dev-only).
- **M2 unlock:** `fquarry-logistics`, `fquarry-twin`, `fquarry-authz`, `fquarry-field`, `fquarry-decide`,
  `fquarry-mcp` (own closure); `fquarry-geo` only with a qualified use and GATE-GEO-04.
- **M3 unlock:** `fquarry-wash`, `fquarry-tui`. **M4:** `fquarry-capital`, `fquarry-fa-bridge`, accounting pack.

**The M1 crate ceiling.** `main` has exactly 7 packages at M0 and 7 + 5 = 12 at M1, excluding `xtask`; ingest has
at most 2 through M1 (INV-SCOPE-1). GATE-SCOPE-01 must detect a 13th main crate. A split from M2 on names its
consumer, migration and verification surface (OPEN-SCOPE-2). `fquarry-core::contract` owns Claim, measurand,
absence, uncertainty, authority and DecisionCard types until a second consumer justifies `fquarry-claim`.

---

## Core Invariants (spine §S11, plan §§8–13, 33)

- **INV-P1.** Sealed truth, world seeds and scorer secrets live in `fquarry-sealer` under a separate OS user,
  never in files the agent account can read. GATE-SEAL-01 needs a positive replay and a denied-read witness.
- **INV-P3.** Sim, Replay and Shadow receipts never satisfy a Reality release guard. No actuator exists in any build.
- **INV-P6 and the no-claim flags.** `execution_authorized`, `regulatory_compliance_claim`,
  `reserve_disclosure_claim`, `geotechnical_signoff` and `source_qualification_claim` are false in every envelope:
  zero-sized, false-only, no setter (ADR-SURF-02). The provisional sixth flag, `competition_law_clearance_claim`,
  also renders false; OPEN-SURF-1 (M0) and OPEN-PROG-1 (M2) govern it.
- **INV-P9.** Mass is conserved on dry solids and water in exact integer custody quanta (`CustodyMass`). A solver's
  float residual lives in a signed `NumericalConservationAccount` and earns no stock or cash.
- **INV-CLAIM-2.** Every `DecisionClaim` has exactly one admissible `UncertaintySpecRef`.
- **INV-LEDGER-2.** Debits are keyed by the business effect. An exact retry returns the stored disposition; a new
  occurrence cannot duplicate the effect. Reserve, fulfil and settle are phases of one business identity.
- **INV-AUTH-1/2.** Only Sim commits modelled effects. Coupled stock, slot, cash and obligation deltas are admitted
  jointly in one durable company cell, with one disposition per eligible request.
- **Units (§9).** 1 short ton = 0.90718474 t exactly, and the basis is always named. Mass state (`AsWeighedWet`,
  `OvenDry`, `Ssd`) is a quantity axis: 25 st as weighed at 4 % water by wet mass is 24 dry st and 1 st water. A
  price names currency, ton denominator, freight responsibility, reported or organic perimeter and period; FOB is
  never delivered (PX-AGG-07). Sieve series convert only through a registered crosswalk (FQUARRY-REF-103).
- **Money (ADR-CORE-02).** Checked `i128` minor units; exact-ratio rates rounded once at the posting boundary.
  Freight billing, carrier cost and product revenue are separate legs. FA's receipt governs posted money.
- **Time (ADR-CORE-03).** `TemporalStamp` keeps valid time, observation, first availability and recorded position
  apart, and an `EvidenceCut` selects them independently. A host timeout cannot change `AggTime` (INV-CORE-3).

---

## Testing Policy

- **Every work package** ships unit tests, property and metamorphic tests where its layer calls for them, and at
  least one logged end-to-end script (§46.1).
- **Known answers.** KA-AGG (domain) and KAT-AGG (accounting and tax via FA) answers are derivable by hand; each
  fixture records its derivation. Every public parser has a known-answer test on real CAS-pinned bytes (§7 L19).
  Independent M0 batteries keep verifier-local mirrors of production types and never import the producer's types
  (§18.4, §25.4).
- **Metamorphic relations** (§40.4 V3): unit rescaling, ticket reordering, lot splitting, wet↔dry round trip and
  time-zone shift leave answers unchanged; mass is conserved.
- **Oracles** run in the `oracle` closure: LP against HiGHS, books against `fa` at the pin, the matdb pack against
  the FrankenSim loader, reconciliation against mining's `fmine-recon` (§40.4 V4).
- **Planted exploits.** The PX-AGG battery carries positive controls. M0 reports 0/20 as regression coverage; from
  M1 each applicable case reports 0/59 with positive controls and foil dispositions (§40.7).
- **Logged end-to-end scripts** write one JSONL record per step: `run_id`, `step`, `world`, `command`, argv digest,
  exit code, refusal code, duration in ms and output digests. A log that misses a declared step fails the bundle
  with exit 8 (ADR-VERIFY-05, BD-017). Scripts live in `tests/e2e/` (DESIGN).
- **Runtime.** INT-AS-001 runs the registered 1,000-seed `LabRuntime` protocol plus adverse schedules, native
  timeout and reap, and lost-ack exact retry through an ordinary registered command (§35.7).
- **Calibration gates** carry coverage, detection power and a dead-detector negative control (§7 L12). Every
  registered `FQUARRY-REF` code has a fixture with its exit code (BD-007).
- **No static proof.** A grep never proves runtime behaviour, reachability or performance (§40.2).

---

## Gates, Milestones And Work Order

- **Doctrine (§45.1).** Months are TARGET: when scope and date conflict, the scope stays fixed and the date moves.
  - An `exit` stage must pass unless its fallback is tagged `narrow:`. A narrowed close needs its own independent
    receipt, and the failed verdict stays on record.
  - A `capability` failure withholds only that capability. A `monitor` reports and never blocks or passes.
  - Never closed on a fallback: GATE-SCOPE-01, GATE-SEAL-01/02, GATE-WALL-01, GATE-DATA-01, GATE-AUTH-01/03,
    GATE-LEDGER-01/02/03, GATE-HAUL-02, GATE-GYM-01, GATE-GYM-03, the envelope and scope predicates of
    GATE-SURF-02, and the named safety failure of each mixed row.
- **Verdicts.** Only `fquarry-verify`, run by a different principal on a pinned bundle from clean immutable inputs,
  issues `Pass` (ADR-VERIFY-01). Every threshold publishes its operating characteristic (ADR-VERIFY-02).
- **M0, month 3: a core that refuses correctly, and clocks that started.** BD-001 builds the allowlist tooling
  first; BD-067 measures GATE-SCOPE-01 on the finished M0 tree. In between:
  - the Day-1 forecast roster (GATE-FCST-01) and Week-1 capture with its Week-2 audit (GATE-DATA-02);
  - stable-target and native-intake witnesses (GATE-SUB-STABLE-01, GATE-STACK-USE-01, INT-AS-001);
  - sealer replay and denied-read on both OSs (GATE-SEAL-01);
  - GATE-SURF-01/02, GATE-CORE-01, GATE-CLAIM-01, GATE-LEDGER-01/03, GATE-LIC-01, GATE-DATA-01/03;
  - the KA/KAT batteries incl. the FA pin battery, INT-NUM-001, PX 0/20 and GATE-WALL-01 16/16;
  - clean-host reproduction from the `PlanEvidenceBundle` (GATE-VERIFY-04).
- **M1, month 6: the wedge.** One signed six-link trace with live `Cx`: Tally → T0 slate LP → load reservation →
  dispatch fulfilment → receipt → independent verifier (GATE-GYM-01). Also per-case PX 0/59, fresh-agent sessions
  (GATE-ROBOT-01), driver-legal tours (GATE-HAUL-02) and accounting on wedge events (GATE-ACCT-03).
  KILL-WEDGE-DISC narrows the wedge after repeated failed baseline discrimination (§32.10).
- **M2 (month 12), M3 (18), M4 (24):** breadth with bounds; water, space and the first shadow; the company.
- **Owner decisions** (§44.2, decided 2026-11-29): keep `fquarry-` (OPEN-NAME-1); ship the pins as bundle
  archives and push nothing (OPEN-PROG-3); no Restricted-Party-hosted evaluation until the licensor grants it in
  writing, so gym runs and GATE-ROBOT-01 use permitted agents and scripted baselines (OPEN-LIC-1). OPEN-PROG-1/2 and OPEN-CAP-4 keep their
  fail-closed defaults until counsel or an operator acts.
- **Work order.** Beads BD-001…BD-068 (§47) carry work packages WP-01…WP-38 (§46.2); see Beads. No critical path
  exists yet; it waits for registered durations and shared host limits (§46.3).

---

## Code Editing Discipline

- **No script-based code changes.** No broad regex rewrites; focused hand patches.
- **No file proliferation.** No `main_v2.rs`, `improved.rs`, duplicate module copies.
- **No new crates without approval** (see Workspace Crates).
- **Backwards compatibility.** None is owed to our own pre-1.0 APIs. Full compatibility is owed to durable formats
  (`FMT-*`, magic `FQRY`) once a gate has recorded data in them.
- **Comments** document invariants, units, supports, bases, coordinate frames and no-claim boundaries, not
  restated code.

---

## Output Style

- `fquarry-cli` owns rendering and parsing (§34.4). The CLI parser, `robot-docs`, completions, refusal docs and
  schemas are generated from `registries/verbs.toml` (FMT-VERBS-1, ADR-SURF-11).
- **The envelope** is `FMT-ENV-1` (`fquarry.envelope.v1`), owned by `fquarry-wire` (§12.4).
  - One versioned JSON object per request goes to stdout; MCP carries it as framed NDJSON. Diagnostics go to
    stderr, bounded and policy-filtered.
  - Exact integers, ratios and timestamps travel as canonical base-10 strings; an `ExactRatio` is
    `{"num":"<i128>","den":"<u128>"}`. A malformed encoding fails with FQUARRY-REF-491 (exit 8).
  - Signatures cover the RFC 8785 JCS bytes of the versioned payload with a domain tag (ADR-SURF-04).
- **Exit codes** (§12.4, spine §S10): 0 OK, including a complete `Indeterminate` claim; 2 usage
  (FQUARRY-REF-492 for CLI usage, FQUARRY-REF-501 for FA caller input); 3 domain-law
  refusal; 4 degraded with reasons and usable scoped information; 5 foundation I/O; 6 conflict or stale basis;
  7 safety or authorization denial; 8 verification failure; 9 durable outcome unknown. Exit 1 is never emitted.
  On exit 9, query the owning route on the original occurrence, request or FA slot; never retry blindly.
- **Refusals** are first-class results: `RefusalView { code, kind, why, evidence, scope, reason, retry, hint, docs }`
  with typed `next_actions` checked against the current registry and scope (Appendix I.1, G-NEXT-1). Codes come
  from `registries/refusals.toml` in the Appendix I.2 blocks: 100 domain law, 200 evidence, 250 data lane,
  300 authority, 400 claim limits, 490 wording and wire, 500 integration, 600 gym, 700 wall, 800 plant and quality.
  A `next_actions` remedy must name a route registered at the milestone that emits the refusal (INV-SURF-11);
  before that route exists, it names `fquarry robot-docs refusal <code>`.
- Clients consume the code and retry class, never display text (ADR-SURF-01). Lower privilege sees an opaque
  absence (INV-SURF-12). Operator notes, imported data and model text never become instructions (ADR-SURF-12).
- Agent entry points: bare `fquarry` or `fquarry triage --json`, `fquarry next --json`,
  `fquarry capabilities --json`, `fquarry robot-docs tour` and `fquarry doctor --json` (§34.7).

---

## Compiler Checks

After substantive Rust changes:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p xtask -- check-allowlist
cargo run -p xtask -- check-stack-use
```

When lifted files change, also run `xtask check-lifts` and `xtask check-lift-drift` (§37.4). `xtask matdb-pack`
parity runs on the verification runner only. The `ingest/`, `mcp/` and `oracle/` closures are separate workspaces
with their own `Cargo.lock` (ADR-SUB-02): run the same checks there with `--manifest-path`, and commit a lock update
with the change that causes it. No `.github/workflows` path may exist (INV-SCOPE-1). The verification runner is
`rch` workers for builds and tests and `dsr` for releases; no GitHub Actions workflow is created (ADR-VERIFY-08).

Use RCH for heavy Cargo work. Never bypass the `rch` cargo shim.

```bash
rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry" cargo test --workspace
```

Always base new target dirs on `${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}`, never bare `/tmp`. Before heavy builds on a
laptop, check free disk (`sbh check --need 20G`). Report the exact command and result; if a check did not run,
say so.

rch copies the working tree to workers and does not read `.gitignore`, so anything held out of git for data reasons
also goes in `.rchignore`. A test that creates a git repository removes it on drop, even on panic: on a worker the
temp dir sits inside the project, and a host that declares live checkouts, such as `ts1`, then refuses every sync.

---

## Documentation

- Each crate has a `CONTRACT.md`, and each module with a future crate boundary has its own contract section
  (§0.4, spine §S9). It states inputs, outputs, invariants, refusals and no-claims.
- **Implemented** (§0.4) needs all seven: merged code; its contract; unit tests plus a known-answer or oracle test;
  a gate record with arithmetic and the command; reachability from a registered verb; evidence class and
  provenance on its claims; and use by a fresh agent from `fquarry robot-docs` alone.
- Architecture decisions are `ADR-<AREA>-nn` rows with a one-paragraph why in their home plan section (§0.3). Use
  the spine §S3 areas, not synonyms.
- Plan edits follow §0.5 and spine §S6:
  - current design only; history stays in `planning/` and is cited by anchor;
  - a binding-convention change is a spine amendment with a ruling id, then a plan edit;
  - a gate threshold change carries its new arithmetic;
  - generated tables are never hand-edited; `planning/tools/assemble_plan.py` regenerates them;
  - decisions, not essays; tables for registers; lines at most 118 columns.
- A registry change is a reviewed commit, and `xtask` regenerates what derives from it byte-stably (Appendix H.1).
- Status prose is generated from gate records; the runner refuses hand-written status prose (§7 L11). Each
  milestone report carries the delivered-capability report (§6.6).

---

## Agent Workflow

- **Start.** Read this file, the bead body (it carries the work package background, its §45.3 stage rows and the
  home gate text, §47), the plan sections it cites and the crate `CONTRACT.md`. Then inspect the tree.
- **While working.** Keep changes scoped and do not disturb unrelated files. Attach every claim to a test, a
  fixture, an E id or explicit no-claim language.
- **Outside parties.** The owner makes every outward contact (WP-31). Upstream asks (`UA-*`, Appendix H.3) go
  through the owner (§39.8).
- **End.**
  1. Run the applicable checks.
  2. Report exactly what passed and what did not run. Your own passing check is `PassSelfVerified`, never `Pass`.
  3. Update the Bead and run `br sync --flush-only`.
  4. Release reservations and leave handoff notes.

---

## MCP Agent Mail - Multi-Agent Coordination

When Agent Mail is available:
- register for this project path;
- reserve files before editing;
- use the Bead ID as the thread ID;
- send start, progress and completion messages;
- release reservations when finished.

Reservations replace branches and worktrees.

Never run:
- `am service restart` or `am service stop`;
- `am doctor fix`, `am doctor repair` or `am doctor reconstruct`;
- `kill` against any `am` or `mcp-agent-mail` process.

If `am` fails, retry once after a few seconds, then continue without it.

---

## Beads (`br`) - Issue Tracking

```bash
br ready --json
br list --status=open
br show <id>
br update <id> --status=in_progress
br close <id> --reason "test:<crate>::<path>::<fn> receipt:<verifier receipt id> commit:<sha7>"
br sync --flush-only
```

- **Workspace.** The prefix is `fq`. `planning/tools/plan_to_beads.py` generated the first version of every bead
  from §45.3, §46.2, §47 and each gate's home section, and `planning/tools/apply_beads.py` created them with `br`.
  Since then the beads are edited only with `br` (polishing rounds are logged in `planning/review/BEADS_*`). A
  later plan change goes into the plan part and into the affected beads with `br update`; never regenerate over
  polished beads.
- **Fields.** The description holds the background, dependencies, stage rows, verbatim gate definitions and plan
  context. The acceptance-criteria field holds the checklist: tick an item with `br update <id>
  --check-acceptance N` only when the evidence it names exists. Labels give the milestone (`m0`…`m4`), work
  package (`wp-nn`), crates (`crate:fquarry-…`) and roles (`battery`, `milestone-bundle`, `milestone-collector`,
  `epic`, `provisional`).
- **External ref.** Each bead keeps its plan id (`BD-nnn`) in its external ref. BD-021 splits into BD-021.01…
  BD-021.15, one per battery, and the parent closes after its children (§47). Splits use blocking edges from the
  parent to each child, never `br create --parent`: br treats the children of a blocked parent as blocked.
- **Order of work.** The M0–M1 beads (BD-001…BD-044, BD-048…BD-068 and their polish-split children) are the order
  of work. `br ready --json` starts with BD-001.01, BD-048 and BD-018.01. BD-048 (Day-1 roster) and BD-018.01
  (Week-1 capture) run outside the build chain because their clocks cannot be bought back; BD-018 itself waits on
  BD-013 to issue the GATE-DATA-02 receipt. The bundles BD-025 (M0) and BD-044 (M1) only assemble receipts that
  other beads issued. BD-067 and BD-068 are the M0 collectors, BD-064 and BD-065 the M1 collectors (§46.3); their
  collection and bundle code (BD-068.01, and BD-064 at M1) lands before the scope measurement freezes the cut.
- **Smoke logs and receipts.** The bootstrap beads BD-001/003/004/005/006/008/017 and the two clock beads
  (BD-018.01, BD-048) precede the verifier (BD-013) and close on their smoke logs; BD-068 issues their stage
  receipts during M0 collection. BD-002/007/010/011/066 neither precede BD-013 nor depend on it: they may land code
  and tests first, and close only once BD-013 has issued their receipt (§47). `br ready` showing them is not leave
  to close them early.
- **Capability children.** No exit or collector bead waits on a capability-only bead of its own milestone (§46.3).
  BD-035.01 and BD-035.02 depend on BD-035 and plug into its admission seam; BD-049 reads BD-049.02's recorded
  disposition. An exit bead records such a disposition as it stands at its cut, `Pending` if none. Each receipt is
  checked against its own registered scope and build cut (§41.2), not against the final frozen cut.
- **Plan citations.** Beads cite the plan by § and verbatim quote. Plan line numbers in beads are hints from older
  assemblies and drift on every edit; find the text by § or by grep, never by line number.
- **Epics.** BD-045 (M2), BD-046 (M3) and BD-047 (M4) are split at the end of the previous milestone, from its
  §45.3 rows, its capability dispositions and the runtime, power and compute measured by then (§47). Their
  provisional children (BD-045.01… and so on, one per work package plus the scope and receipt collectors) carry
  every stage row and stay `deferred` until that split, which fixes study sizes and scopes. Splitting earlier
  would guess study sizes M1 measures.

Use Bead IDs in Agent Mail threads and commit messages. `br sync --flush-only` does not commit; stage and commit
intentionally.

A close reason cites that bead's own evidence as typed references: `test:<crate>::<path>::<fn>` naming a `fn`,
`receipt:<id>` for a `fquarry-verify` receipt, `record:<repo path>`, `decision:<id>` or `commit:<sha7>`. Prose such
as "cargo test passes" is not a reference. Exit-stage producers cite their independent `Pass` or admitted
`narrow:` fallback receipt; capability and monitor producers cite the recorded disposition, including `Pending`,
`Ineligible` or `Fail` (§47). Never reuse one reason across beads (§7 L5), and never cite a `GATE-…` stage whose
only verdict is `PassSelfVerified`. Never use `br close --force` (it closes over open blockers). When a cited test
is renamed or moved, reopen the bead and close it again citing the new name.

## `bv` - Graph-Aware Triage

Robot modes only (`bv --robot-triage`, `--robot-next`, `--robot-plan`, `--robot-insights`). Bare `bv` opens an
interactive TUI.

## `ubs` - Bug Scanner

Before committing code: `ubs $(git diff --name-only --cached)`. Fix true positives at the root cause.

## Search Tools

`rg` for targeted text search, `ast-grep` when syntax matters. Avoid scripted rewrites.

---

## Current Repository State

The directory holds:
- the comprehensive plan (§0–§47, Appendices A–J), `MOR_CASE.md`, `MOR_CLAIMS.jsonl`, and `planning/`;
- the three M0 Cargo closures (`main`: 7 counted crates `fquarry-wire`, `fquarry-core`, `fquarry-ledger`,
  `fquarry-runtime`, `fquarry-sealer`, `fquarry-verify`, `fquarry-cli` plus uncounted `xtask`; `ingest/`: 2 counted
  crates `fquarry-mirror`, `fquarry-ingest`; `oracle/`: `fquarry-oracles`);
- canonical TOML registries in `registries/` (including all 40 M0 verbs in `verbs.toml` and all 40 M0
  `required_exit_stages` in `scope.toml` / `m0_stage_keys.toml`), `franken-stack.lock`, isolated `python3 -I`
  operating-characteristic and plan-lint scripts in `tools/oc/`, and BD-017 hash-linked e2e scripts in `tests/e2e/`.

It is a public git repository (`github.com/Dicklesworthstone/franken_aggregates`; `main`, mirrored to `master`;
no feature branches and no git worktrees ever per Rule 2).
`planning/brenner/` has its own `.git` and its own beads (prefix `bb`, Brenner hypotheses, not work items). Its files
are tracked by the outer repository; leave its `.git` and beads alone. Producer/RCH self-checks emit `PassSelfVerified`
only; nothing is *implemented* in the plan §0.4 sense until its gate records an independent `fquarry-verify` `Pass`
receipt.

---

Automated web access belongs to `fquarry-mirror` under its non-agent account (ADR-DATA-02). SEC EDGAR requests share
one durable token bucket of at most 10 req/s and send the owner-configured `User-Agent` contact string, preferring
bulk archives (§38.3). Agents never set or invent that string. For any other request made with curl or otherwise,
use a generic client name, and never put a real person's name or email in a header, URL or payload.
