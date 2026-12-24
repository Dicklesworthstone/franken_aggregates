## 40. Verification doctrine

### 40.1 What it owns and decisions served

Verification decides whether a claim, gate or release may change state: carry the label VERIFIED, unlock a crate at
its milestone, promote a policy, appear on a DecisionCard, or ship. It never decides whether a policy is good for a
company; a passing battery is necessary, never sufficient, and a score confers no authority (ADJ-P-4).

Base facts that shaped the doctrine:

- FACT. During planning, cross-examination and recomputation found five arithmetic or protocol errors that would
  have changed gates: the DOT-lane volume, a market sign test, the bridge formula, the `0/72 × 2` promotion gate, and
  the FA grant-tuple and lost-ack traps (Appendix A; `planning/brenner/analyses/ADJ_lead_X1-X8.md`). Authors who
  checked their own work missed all five.
- FACT. The FA observations behind KAT-AGG-16 came from `franken_accounting/target/debug/fa`, built from a working
  tree that differs from the pin `455fd0fd` (ADJ-X7-1). Qualification needs an independently witnessed build
  of the exact pinned commit and its binary digest (§39).
- FACT. The build host has 36 logical CPUs, 12 performance + 24 efficiency (`sysctl`, 2026-11-28), shared with other
  agents. Verification budgets are stated for that host (ADJ-X5-5).
- DESIGN (sibling pins resolve from archives, ADR-VERIFY-07, OPEN-PROG-3). A premise checked against the FrankenSim
  pin `1db0c116997d5a8fcbd06483c1ecb48b9de44578` or the FA pin `455fd0fd5f3a4b512f54685e96249924362e4385` is
  reproducible from the bundled archives of §40.3, each identified by its full commit. No check relies on a remote
  branch that contains a pin: branches move, and an external reviewer could not resolve either pin from the public
  locators (EXT1 A03). The manifest-capable FA commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9` does not descend
  from the FA pin, so KAT-AGG-19's native manifest half applies only once a manifest-capable pin is admitted; its
  local roster half runs at the pin (§39.7).

### 40.2 Verdicts on method

| Candidate | Verdict | Role |
|---|---|---|
| Producer certifies its own gate | KILL | none; the producing principal may explain, never rule (MOR protocol; App. A) |
| Independent rerun by `fquarry-verify` from a pinned bundle | ADOPTED | the only source of a qualifying `Pass` (ADR-VERIFY-01) |
| Fixed-count gates published without operating characteristics | KILL | `0/72 × 2` would kill a 99 %-accurate rule 76.5 % of the time (ADJ-X5-2) |
| Fixed regression rosters, and per-case zero-failure draws | ADOPTED | deterministic KA coverage; per-case PX stages (ADJ-X3-4) |
| One-sided α spending by request, α_i = 0.05/[i(i+1)] | ADOPTED | intersection-union with a registered cap in the 5–7 range per M1 request (ADJ-X3-1) |
| Registered e-process | ADOPTED as an alternative | promotion monitoring with continuous looks (ADJ-X5-2) |
| Mainstream tools (HiGHS, GDAL, mining crates, FA) | ADOPTED as oracles only | oracle closure (ADJ-P-2; H-B1-E stays killed) |
| Static grep as proof of runtime behaviour | REJECTED | runtime, reachability and performance need a focused execution |
| A different OS user as proof of independence | NARROWED | supplies independent custody only; recomputation, implementation and measurement are separate claims (ADR-VERIFY-06) |
| A hosted CI service as the runner | REJECTED | builds run on `rch` workers and releases through `dsr`; no GitHub Actions workflows (ADR-VERIFY-08) |

### 40.3 Decisions

- **ADR-VERIFY-01 — independent rerun against an independent definition.** A gate verdict is the output of
  `fquarry-verify` on a bundle, checked against a verifier-owned trust root (§34.7). For each registered gate stage
  that root binds the scope, the **expected roster** of steps and cases, the terminal position, the comparison rule,
  the runner digest and the allowed typed arguments. The verifier checks authenticated principals, witness chronology
  and coverage. It then runs only the registered entry point, under a different OS user with scoped rights. From
  M0 it uses a clean immutable source tree whose manifest names every compile-time input: generated code,
  environment values, build scripts and proc macros, toolchain, dependency checksums and the feature union. An
  equivalent immutable snapshot can replace a fresh checkout when its digest is proved (ADJ-E1-41). The sealer
  returns scoped attestations without releasing truth (§32). *Why:* the five
  planning errors above were caught only by someone other than the author. A rerun that trusts the producer's own
  step list can be defeated by omitting a required case and hashing the shorter bundle.
- **ADR-VERIFY-02 — register the gate design.** A statistical gate names its sampling unit, dependence,
  hypotheses, tail, threshold, allocated error and pass probabilities at stated alternatives, computed by a pinned
  script. A deterministic gate names its complete expected roster and its mutated controls. *Why:* a threshold
  without its operating characteristic hides its error rates (the `0/72 × 2` gate looked strict yet mostly measured
  luck), and a fixed regression battery and a rate estimated from random draws justify different decisions.
- **ADR-VERIFY-03 — pin builds.** Conformance against sibling suite crates, FrankenSim and franken_accounting runs
  only on builds of the pinned commits, with the binary digest recorded in the bundle. Anything else is exploration,
  labelled `UNPINNED`, and never counts toward a gate. *Why:* the FA working tree already differs from its pin.
- **ADR-VERIFY-04 — fixtures carry their proof scope.** Deterministic protocol controls with independently
  derived expected values prove the contract they name (envelopes, refusals, effects; §§12, 32–34). Sealed draws
  name their generator and misspecification family. Empirical gates use eligible pinned public bytes
  (`registries/sources.toml`) or approved held tenant data. Stand-ins never enter an empirical denominator (ANTI-4).
  *Why:* an invented outcome can prove a parser property while leaving field performance untested.
- **ADR-VERIFY-05 — logged end-to-end scripts.** Every e2e script writes one JSONL record per step: `run_id`, `step`,
  `world`, `command`, argv digest, exit code, refusal code, duration in ms, and output digests. The log is part of the
  bundle. Bootstrap steps use a standalone writer with the same schema and are checked independently under §47.
  If the log does not cover every declared step, the bundle fails (exit 8). *Why:* a missing step can conceal a
  missing control or a side effect.
- **ADR-VERIFY-06 — name the independence claimed.** Every receipt declares which of four properties it claims,
  each with its own evidence:
  - independent custody (a separate principal and storage);
  - independent recomputation (a rerun from pinned inputs);
  - independent implementation (an oracle derived without the producer's code);
  - independent empirical measurement (an observation not produced by the system under test).
  A UID change supplies custody only. The offline verifier keeps a small documented trusted code base. Its critical
  arithmetic and encoding tests are specified independently, and it uses audited admitted Rust primitives rather
  than hand-written cryptography. *Why:* one shared defective helper can make a producer and its "independent"
  check agree; permission separation alone cannot catch that.
- **ADR-VERIFY-07 — a reproducible plan evidence bundle.** A `PlanEvidenceBundle` is released with the plan and with
  every milestone report. It holds:
  - the plan digest and full commit ids;
  - git bundles or source archives of any pin no remote contains;
  - blob digests, `Cargo.lock` files, feature unions and toolchains;
  - source receipts, research and probe scripts, `MOR_CASE.md` with its verification ledger, the registries and
    the assembler;
  - the known-answer artifacts.
  Each load-bearing premise is tagged with an `EvidenceStatus` (§40.5). A missing source is an explicit unresolved
  premise. Current HEAD is never substituted for historical evidence. *Why:* a reader who cannot resolve a pin
  cannot audit the claims checked against it, and the plan's own FA working-tree lesson says the same.
- **ADR-VERIFY-08 — the verification runner.** "The verification runner" means `rch` build workers for compilation
  and tests and `dsr` for release builds, invoked by repository scripts. No GitHub Actions workflow is created. The
  allowlist check fails on any `.github/workflows` path (GATE-SCOPE-01). Each receipt names the runner, host and
  toolchain digest. Source repositories may still be hosted on GitHub. *Why:* runner identity is part of
  execution provenance, and the owner's builds already run on `rch` and `dsr`.

### 40.4 Verification layers

| Layer | What it checks | Instruments | From |
|---|---|---|---|
| V0 build and scope | stable toolchain in main, crate and verb allowlists, clean immutable inputs, runner identity, no `.github/workflows` | `xtask check-allowlist` (GATE-SCOPE-01), GATE-SUB-STABLE-01, GATE-VERIFY-04 | M0 |
| V1 units and properties | wet/dry, short ton/tonne, FOB/delivered, exact money, calendar cuts | in-tree property generators | M0 |
| V2 known answers | domain (KA-AGG) and accounting/tax (KAT-AGG) answers derivable by hand | fixture files with derivations | M0 |
| V3 metamorphic | answers stable under unit rescaling, ticket reordering, lot splitting, wet↔dry round trip, time-zone shift; mass conserved (INV-P9) | relation tests | M0 |
| V4 oracles | LP vs HiGHS; books vs `fa` at pin; matdb pack vs FrankenSim loader; Tally WLS vs SciPy (INT-NUM-001); mining `fmine-recon` as a cross-check only on linear dry-tonne cases within its 128-observation / 64-constraint cap (BD-029; §17.1) | oracle closure | M0–M1 |
| V5 planted exploits and foils | PX-AGG battery with positive controls | 20 named regressions without escapes at M0; 0/59 per applicable case from M1 | M0 |
| V6 end-to-end | the wedge trace and each verb path, with JSONL logs | `tests/e2e/` scripts (DESIGN) | M1 |
| V7 sealed confirmation | frozen policies in sealed seasons | GATE-SEAL-01, GATE-GYM-04 | M1–M2 |
| V8 independent rerun | every gate verdict | `fquarry-verify` | M0 |
| V9 shadow conformance | twin of record vs a tenant's read-only exports | tenant-gated (OPEN-AUTH-2) | M2–M3 |
| V10 evaluation design | every evaluation names its `EvaluationDesign`; a causal receipt binds assignment, adherence, interference, carryover and analysis scope | GATE-STUDY-01, GATE-FIELD-01 (§24) | M2–M3 |
| V11 durability and recovery | barrier fault injection, ENOSPC, restore to a witnessed head, checkpoint and GC with old cuts | GATE-LEDGER-03 (§13) | M0–M1 |

Each layer catches a different kind of error. V2 catches wrong formulas. V3 catches wrong reasoning that still gets
the known answers right. V4 catches the formula and the implementation agreeing with each other while both are wrong.
V5 tests the registered failure paths, their denominators and positive controls. V8 checks coverage independently of
the producer. V10 keeps a correlation from being reported as an effect. V11 keeps a correct journal from losing its
guarantees to the storage stack underneath it.

### 40.5 Types and interfaces

DESIGN. The verifier is a separate binary with no write access to the ledger. It reads bundles and emits verdicts.

```rust
pub struct VerifyBundle {
    pub bundle_id: Digest,            // BLAKE3 over the versioned canonical payload, excluding id and signature
    pub gate: GateId,                 // e.g. GATE-GYM-03
    pub registered_stage: Digest,     // the verifier resolves scope, roster, comparison rule and runner from this
    pub coverage_witness: Digest,     // independent expected roster, time bounds, signed terminal position
    pub pins: PinSet,                 // toolchain, suite, FrankenSim, FA commit + binary digests
    pub inputs: Vec<PinnedInput>,     // source digests or scoped sealed handles
    pub steps: Vec<StepRecord>,       // checked against the independently registered roster
    pub outputs: Vec<OutputDigest>,
    pub producer: PrincipalId,        // authenticated signature over bundle_id and purpose; ≠ verifier
    pub independence: Vec<IndependenceClaim>, // ADR-VERIFY-06; each with its own evidence ref
    pub runner: RunnerReceipt,        // rch worker or dsr host, toolchain digest, clean-input manifest digest
}

pub enum IndependenceClaim {
    Custody { principal: PrincipalId, storage: StorageRef },
    Recomputation { pinned_inputs: Digest },
    Implementation { oracle: OracleRef, derivation: Digest },   // derived without the producer's code
    EmpiricalMeasurement { observation: ObservationRef },      // not produced by the system under test
}

pub struct PlanEvidenceBundle {     // ADR-VERIFY-07; reproduced by GATE-VERIFY-04
    pub plan: Digest,
    pub pins: Vec<ReproduciblePin>, // full commit with verified remote locator or archived object digest
    pub builds: Vec<CleanBuildManifestRef>, // locks, feature unions, toolchains and compile inputs
    pub sources: Vec<SourceReceiptRef>,
    pub research_and_registries: Vec<PathDigest>,
    pub known_answers: Vec<KnownAnswerArtifactRef>,
    pub premises: Vec<(PremiseRef, EvidenceStatus)>,
}

pub enum EvidenceStatus {          // per load-bearing premise in the PlanEvidenceBundle (ADR-VERIFY-07)
    CheckedAtPinnedSource { pin: CommitId, archive: Option<Digest> },
    ObservedWorkingTree { repo: RepoRef, tree: Digest },  // never counts toward a gate (ADR-VERIFY-03)
    ReportedInCompanion { doc: PathDigest },
    NotReproducedHere { why: String },
}

pub enum GateVerdict {
    Pass { oc: OperatingCharacteristic, independent_rerun: ReceiptRef }, // issued only by fquarry-verify
    PassSelfVerified { evidence: Digest },    // producer's own passing check; the gate stays open (L5)
    Fail { first_failure: StepId, reason: VerifyFailure },
    Pending { missing: Vec<EvidenceNeed> },   // information target not reached; never reads as a pass
    Ineligible { why: Ineligibility },        // e.g. UNPINNED build, stand-in fixture, same principal
}

pub enum OperatingCharacteristic {
    Deterministic { expected_roster: Digest, mutated_controls: Digest },
    Statistical {
        registered_design: Digest,    // unit, dependence, hypotheses, tail, allocated α, request index
        p_pass_at_good: Ratio, p_pass_at_bad: Ratio,
        power_calculation: PathDigest, // pinned script that computed both probabilities
    },
}
```

**DESIGN (`EvidenceStatus` owner).** BD-015 (WP-06, M0) defines `EvidenceStatus` in `fquarry-verify::plan_evidence`,
because its pinned-build records need the type first. BD-057 adds `PlanEvidenceBundle` and `ReproduciblePin` on it.
The `xtask` lock writer (BD-001.02) precedes the verifier and keeps a mirror with the same four variants, and BD-015's
lock decoder refuses any other variant. *Why:* BD-001.02 and BD-015 use the type at M0, before WP-32's BD-057 exists.

**DESIGN (`RunnerReceipt` owner and fields).** BD-013 defines `RunnerReceipt` in `fquarry-verify` with the other
§40.5 types. The `xtask` `CleanBuildManifest` (BD-001.01) writes the same JSON shape before the verifier exists, and
BD-013's decoder refuses any other shape.

```rust
pub struct RunnerReceipt {                    // INV-VERIFY-7
    pub kind: RunnerKind,
    pub host: String,                         // the registered rch worker or dsr host
    pub toolchain: ToolchainDigest,
    pub clean_input_manifest: Option<Digest>, // Some in a VerifyBundle; None inside a CleanBuildManifest
}

pub enum RunnerKind { RchWorker, DsrHost }    // never a hosted CI runner (zero .github/workflows)
```

A `VerifyBundle` whose runner names no manifest digest is `Ineligible` (INV-VERIFY-7). *Why:* every receipt must
name its runner and clean-input manifest, but a manifest cannot carry its own digest.

### 40.6 Invariants

- **INV-VERIFY-1.** Only an independent verifier may issue a qualifying `Pass`; a producer can report
  `PassSelfVerified` while the gate remains open (ADJ-R1-3).
- **INV-VERIFY-2.** A missing, duplicate, extra or wrong-cut step against the registered roster is `Fail`, never
  partial credit. An independently witnessed information shortfall is `Pending` (exit 4), a distinct disposition.
- **INV-VERIFY-3.** Every gate stage has a pinned deterministic roster or a registered statistical design with its
  calculation.
- **INV-VERIFY-4.** Conformance verdicts against sibling repositories come only from pinned builds.
- **INV-VERIFY-5.** A verdict never raises a claim's label above its evidence support (INV-P10).
- **INV-VERIFY-6.** A receipt states which independence properties it claims (ADR-VERIFY-06). A claim of
  independent measurement or implementation without matching evidence is `Ineligible`.
- **INV-VERIFY-7.** Every gate receipt names its runner, host, toolchain digest and clean-input manifest. A build from
  a tree with untracked or environment-dependent inputs outside that manifest is refused or gets a new manifest.
  It never inherits the old one.
- **INV-VERIFY-8.** Every load-bearing premise carries an `EvidenceStatus`. `ObservedWorkingTree` and
  `NotReproducedHere` premises never support a FACT label.

### 40.7 Statistical conventions

FACT (`python3 -I tools/oc/oc_suite.py --check` recomputes the probabilities, α levels and effective sizes below;
the planning scripts behind them are in `planning/brenner/deliverables/scripts/`):

- **Zero-failure batteries.** In n independent representative draws for one PX case, the one-sided 95 % upper
  bound on that case's escape rate is 1 − 0.05^(1/n): 13.91 % at n = 20; 4.95 % at 59; 4.08 % at 72; 2.95 % at 100;
  1.00 % at 299. M0 reports 0/20 as regression coverage: it proves the harness and controls work. From M1 each
  applicable PX case reports 0/59 with its positive controls and foil dispositions (§32.9, ADJ-X3-4). A
  heterogeneous battery of different exploits estimates no population rate; the bound is per case.
- **Small-failure gates.** Per archetype, "≤ 1 miss in 100" passes with probability 0.910 at a 0.5 % true miss rate
  and 0.037 at 5 %. For two independent archetype panels the joint probabilities are 0.828 and 0.0014 (ADJ-X5-2).
- **α spending, by claim family.** Confirmation index i counts the i-th inferential request in the registered claim
  family's lifetime. That includes changed policies, analyses, samples, users and aliases within the family's
  selection scope. A new `PolicyArtifactId` never resets it. Existing admissions keep their original index through
  retries and independent reproduction (ADJ-E1-13). `ClaimFamilyId` is the sole key, here, in §11, §32, App. D.8 and
  the power register. A genuinely new family needs a recorded definition and an account of whether its claims will
  later be selected or combined. Counterexample: 100 independent true-null tests, each at exact request-one size
  .025, yield at least one false promotion with probability 1 − .975¹⁰⁰ = .92048. Family spending through 100 totals
  .05 × 100/101 = .049505 (PX-AGG-22). Request i uses the
  one-sided level α_i = 0.05/[i(i+1)]: 0.025, 0.00833, 0.00417, 0.0025, … Inside one request, every required stress
  must clear at α_i under the registered 5–7-stress M1 cap. This is an intersection-union test needing no further
  split. Joint power and arm caps are sized at that request's index. K requests spend 0.05·K/(K+1) in total.
  Calibration reruns draw from a reserved lifetime budget (ADJ-X3-1, ADJ-X2-6).
- **Clustered designs.** For independent equal clusters of size m with exchangeable within-cluster correlation ρ,
  N_eff = N/[1 + (m − 1)ρ]. Twenty-four months of 47 items per month at ρ = .05 give 1,128/3.30 = 341.8 (46 per
  month give 339.7), which is why the DOT lane needs ≥ 47 qualifying items per month (ADJ-P-6). The registered
  design replaces this sensitivity once the lane's grain and dependence are measured (§11).
- **Blocks and tails.** Inference runs on day or shared-shock blocks with carryover handling. Each lane registers one
  tail (ADJ-P-7). A design whose information trajectory has not reached its target reports `Pending`.
- **Null scope.** A pooled null panel certifies the alarm rate averaged under its generator, nothing more (ADJ-E1-15).
  Every null or monitor gate registers a `NullFamilySpec`, an `AlarmEventSpec` and one scope:
  - `AverageUnderGenerator`;
  - `UniformOverRegisteredRegimes` (all-required per-regime validation with joint power planned);
  - `UniformOverNullFamily` (needs a least-favourable argument, a verified envelope or an analytic
    sequential-validity result).
  Counterexample: 98 % of null worlds from a regime alarming at .01 and 2 % from one alarming at .90 pool to .0278.
  "≤ 80 alarms in 2,000 worlds" then passes with probability .999309 while the rare regime is badly miscalibrated
  (KA-AGG-34). Repeated looks need the registered alarm contract: a 3 % per-update chance over 100 independent
  updates is an ever-alarm probability of 1 − .97¹⁰⁰ = .95245. A registered e-process records its filtration, null
  class, construction and the proof that the stopped value has expectation ≤ 1 under every admitted null.
- **Coverage composition.** A numerical proof over a declared set says nothing about whether the set contains the
  truth (ADJ-E1-14). One hundred independent marginal 95 % intervals intersect to a joint coverage of
  .95¹⁰⁰ = .0059205 (KA-AGG-31). A whole-world coverage claim therefore needs a simultaneous construction, an
  explicit allocation, a validated joint model or an honest `ConditionalOnly`. Its `SetCoverageReceipt` lists every
  decision sharing the budget. A selection test that also spends α composes conservatively as α + β.
- **Selection-aware calibration.** Calibration supports name the action-selection rule, the protected economic
  strata and the tail. Results are reported on the full roster and on the frozen policy's selected cohort, with a
  width control (ADJ-E1-20, KA-AGG-37). No unrestricted conditional-coverage promise is made.

### 40.8 Agent surface

| Verb | What the agent gets | Exit |
|---|---|---|
| `fquarry-verify bundle --trust <root-ref> <bundle>` | coverage, discrepancies against the registered roster, scoped attestation, first failure | 0 pass · 4 pending · 5 I/O · 7 denied · 8 failed proof |
| `fquarry-verify journal --trust <root-ref> --expect <file> --expect-digest <hex> <bundle>` | the journal's history replayed against a pinned expectation; with pinned inputs also its forecast scores or its resource arithmetic (BD-009); never a gate `Pass` | 0 replayed · 2 usage · 4 first vintage not archived · 5 I/O · 7 denied · 8 failed replay |
| `fquarry gym verify --receipt <ref>` | an authorized gym receipt and its commitments (§32) | §12 envelope and refusal map |

**DESIGN (`Ineligible` exit).** `fquarry-verify bundle` exits 8 on `Ineligible` as on a failed proof, and the
envelope's `GateVerdict` tells the two apart. *Why:* exit 8 means "regenerate a qualified artifact" (§12), which is
the remedy for an ineligible receipt; exit 4 stays reserved for a witnessed information shortfall (INV-VERIFY-2).

Agents may inspect receipts in any world their grants allow (§§32–34). Sealed or tenant reruns use an independently
authorized principal inside the admitted boundary. Agents may not write a verdict, re-label a claim or edit a bundle.
Each refusal names the scoped, authorized command that would legitimately produce the missing evidence.

### 40.9 Known answers and planted exploits

<!-- GEN:KA -->

### 40.10 What verification does not claim

A passing battery does not show that a policy improves a real company. That takes a qualified `EvaluationDesign`
(§24.8): observational Shadow concordance on fast physical levers, or an operator-run study at its own support. A
simulator paired contrast is evidence about the simulator. A passing battery does not show that a sealed world
resembles any real quarry beyond its admitted misspecification family. A pass at one pin set says nothing about the
next. An exact numerical proof over a declared set is conditional on the set until a `SetCoverageReceipt` is
admitted.

## 41. Gate register with arithmetic

### 41.1 Gate grammar

Every gate states: the milestone; the measurand at its support; the threshold with its operating characteristic or a
cited probe script; the bundle path; the verifier command; and the pre-named kill or fallback. Parts define their
area gates (§8–§39). This section defines the cross-cutting verification gates and the arithmetic compendium, and
consolidates the register.

### 41.2 Cross-cutting gates

- **GATE-VERIFY-01 (M0, every milestone).** At M0, BD-013 qualifies the harness on a toy gate; every milestone (M0
  via BD-068, M1 via BD-065, M2–M4 splits) then runs whole-milestone collection. The verifier freezes the stage-key
  roster (§45.3), including qualification windows ending there, and checks the applicable exit receipts, including
  narrowed proofs and M0 bootstrap logs/stages, against their registered scope and build cut. The collector's own
  output stages are excluded from its input roster and checked by the final bundle assembler. It compares
  portable-exact outputs by canonical digest, tolerance and native comparisons by their registered rule (§13), and
  sealed results by authorized attestation. It rejects omitted, reordered, duplicate and wrong-cut steps, an
  unregistered runner and a substituted principal. A mismatch invalidates the affected receipt and holds the exit
  until that proof is reproduced. For each capability or monitor, check its scoped disposition at collection time.
  Record an outstanding optional producer as not yet evaluated at that cut. That record grants no capability.
- **GATE-VERIFY-02 (before M0 and at each milestone).** The plan lint finds no gate stage without its deterministic
  roster or statistical design and calculation, and no FACT without an anchor (E###, `path:line@commit`, command or
  dated URL). The lint covers the stages of the milestone it runs at. At M0 (BD-014), every M0 stage has a roster or
  design, and every later stage key is registered with its producer and the milestone at which its design is fixed.
  *Why:* M1 producers register their rosters during M1, and each M2–M4 milestone's designs are fixed only at its
  own split at the end of the previous milestone (§47), so an M0 lint cannot require them.
- **GATE-VERIFY-03 (M0 onward).** At M0 qualify the harness on its registered pinned positive and unpinned negative
  (BD-015). BD-016 runs KAT-AGG-16 under GATE-FA-01 and records its own independently verified disposition and any
  §45.3 workpaper fallback. Each reached consumer-conformance stage (§§35, 37, 39) binds its exact pin, features,
  target, binary digest and control roster. A failed stage follows its own §45.3 treatment.
- **GATE-VERIFY-04 (M0 exit; each milestone report).** On a clean host with no access to the working repositories,
  an automated read-only reproduction from the `PlanEvidenceBundle` does three things. It resolves every pin and
  source locator, from a remote or from the bundled archive. It reruns all 15 BD-021 M0 batteries against their
  registered expected values: the known answers KA-AGG-01..08, 10, 12..16, 18, 21, 38 and KAT-AGG-01..15, 18, and
  the non-KA cases (GATE-CAP-01's E020 answer, LP Cases D and E, and the GATE-MATDB-01, GATE-HAUL-01, GATE-LOGI-02,
  GATE-TWIN-01 and INT-NUM-001 rosters). It also reproduces BD-016's GATE-FA-01 run and disposition
  (KAT-AGG-16, KAT-AGG-19 local roster half and native `Ineligible` status); FA route admission follows
  GATE-FA-01. Tag every load-bearing premise with its `EvidenceStatus`. Any unresolved pin or untagged premise
  fails. Mutated controls must fail: a removed archive, a HEAD substituted for a pin, and an altered untracked
  generated source. *Fallback:* date moves. *Why:* reproducibility from shipped evidence is the precondition for
  every later independent rerun (ADJ-E1-38). ADR-VERIFY-07 ships every known-answer artifact, and a rerun of the
  KA/KAT ids alone would leave six M0 battery stages unreproduced.

### 41.3 Arithmetic compendium

| Threshold | Arithmetic | Result | Anchor |
|---|---|---|---|
| PX battery, M0 | 1 − 0.05^(1/20) | 13.91 % per case under representative sampling; M0 is regression coverage | ADJ-X3-4 |
| PX battery, M1+ | 1 − 0.05^(1/59) | 4.95 % upper bound per applicable case | ADJ-X3-4 |
| Plant promotion per archetype | P(X ≤ 1 \| n = 100, p) | 0.910 at p = .005; 0.736 at .01; 0.403 at .02; 0.037 at .05 | ADJ-X5-2 |
| Same, two independent archetype panels | product of the two | 0.828; 0.541; 0.163; 0.0014 | ADJ-X5-2 |
| Rejected `0/72 × 2` | (1 − p)^144, independent draws | joint pass 0.486 at .005; 0.235 at .01 | ADJ-X5-2 |
| Request α sequence | 0.05/[i(i+1)], Σ through K = 0.05·K/(K+1) | 0.025 at request 1; 0.000455 at request 10 | ADJ-X3-1, ADJ-X2-6 |
| DOT contract lane | 24 × 47 / (1 + 46 × 0.05) | 341.8 effective items | ADJ-P-6 |
| FA-1 dispatch pilot | n_eff × [1 + 249 × ICC] / 250 loads per shipping day | 238 effective loads (two-sided, α₁ = .025): 12.80 / 48.36 days, or 13 / 49 whole days, at ICC .05 / .20; 197 (one-sided .025): 10.60 / 40.03 days, or 11 / 41 whole days | ADJ-P-7 |
| KAT-AGG-16 minimal feed sizing | 65 + 73 r bytes vs 8,192 B | 111 → 8,168 B and 112 → 8,241 B. Working-tree binary accepted/refused them. Pinned behavior is [U] until §39.7 reruns the fixture. | ADJ-X7-1 |
| KAT-AGG-04 depletion chain | 22,000/1,653 × (−940) vs 13.309 × (−940) | −$12,510.59 exact; −$12,510.46 literal | ADJ-X7-4 |
| Gym accounting via FA subprocess | 4,096 × 2 × 68 calls × 0.118 s | 557,056 calls, 65,733 CPU-s (hence the in-gym fold) | ADJ-X7-2 |
| Federal bridge formula, table parity | 500 [LN/(N − 1) + 12N + 36]; (3, 9 ft) raw 42,750 lb; (4, 20 ft) raw 55,333⅓ lb | FHWA table 42,500 lb and 55,500 lb: nearest 500 lb, exact ties down | ADJ-X4-1, ADJ-R1-1, App. D.5 |
| Consecutive-tandem exception, N = 4, L = 36 ft | 500 [48 + 48 + 36] | raw 66,000 lb; 23 CFR 658.17(e) permits 34,000 lb on each tandem (68,000 lb), subject to the other limits | ADJ-X4-1, App. D.5 |
| Lifetime α key (PX-AGG-22) | 1 − .975¹⁰⁰ vs .05 × 100/101 | .92048 for 100 independent exact-size resets. Family upper bound .049505 without independence. | ADJ-E1-13 |
| Joint coverage of marginal intervals (KA-AGG-31) | .95¹⁰⁰ | .0059205 | ADJ-E1-14 |
| Rare-regime null mixture (KA-AGG-34) | .98 × .01 + .02 × .90; P(X ≤ 80 \| 2,000, .0278) | .0278 pooled; the gate passes with probability .999309 | ADJ-E1-15 |
| Ever-alarm over repeated looks | 1 − .97¹⁰⁰ | .95245 | ADJ-E1-15 |
| Prior-free evidence value (KA-AGG-26) | act on +$200 (H) or −$1,200 (L), fallback $0; symmetric 95 % test costing $50 | deterministic: regrets $10/$60, worst $60 + $50 = $110 vs $200 untested. Randomized: untested acts with probability 1/7, regret $171.4286; tested acts with probability .8 on a positive, regret $48 + $50 = $98, a $73.4286 improvement | ADJ-E1-18 |
| Crusher two-bin fixture (KA-AGG-14) | B = [[1, ½], [0, ½]], C = diag(¼, ⅘), f = (0, 100) | p = (200/3, 100/3), total 100; reversed recurrence 250/3 | ADJ-E1-01 |
| Plant tier compute, single-site scenario | 2 × 4,096 worlds × 60 plant-days × CPU s/plant-day ÷ workers ÷ 60 | 38.8 min at .0569 s/plant-day across 12 workers; 160.7 min at .1569 across 8. M1 measures the live budget. | ADJ-X5-5, X5 probe §7 |

### 41.4 Consolidated register

<!-- GEN:GATES -->

## 42. Kill criteria and fallbacks

### 42.1 Doctrine

A kill fires on a named observation, never on a mood. A kill shrinks scope or claims to a fallback that is already
built or cheaper. It never re-labels past results upward. Each fired kill is recorded in the ledger with its bundle,
and the affected DecisionCards show the narrowed status. A kill can be reversed only by passing the gate it failed,
under a fresh registration. *Why:* an immutable failure and fresh proof make a later restoration auditable.

### 42.2 Program kills

- **KILL-PROG-SHADOW.** *Fires when* no tenant has granted read-only exports for a first physical shadow claim by
  the end of M3 (BET-7; OPEN-AUTH-2). *Fallback:* invoke KILL-FIELD-1 (§24): withhold the tenant-dependent physical
  claim and every operating-improvement claim not yet earned (ANTI-1). Qualified Sim/Replay results, public
  observations and the registered public monitors keep their existing ceilings. KILL-GYM-7 fires only on its own
  triggers (§32.10). *Why:* tenant rights govern field evidence while qualified replay has an independent basis.
- **KILL-PROG-LIC.** *Fires when* OPEN-LIC-1 is unresolved or answered "no" at an evaluation run. *Fallback:* the gym
  evaluates only scripted baselines and agents whose hosting the rider permits (ADJ-P-9; FQUARRY-REF-269). The
  permitted evaluations retain the same harness and proof standard. *Why:* the rider follows actual actors,
  beneficiaries and access.
- **KILL-PROG-FA.** *Fires* at the point of failure: on duplicate effects, unknown completeness, broken separation
  of duties or failed pin conformance, invoke KILL-FA-BRIDGE immediately for the implicated posting or release path
  (§39.7). *Fallback:* keep the signed outbox, the last verified read cut and the in-gym fold with `NotBookedInFA`
  workpapers. Re-admit only after pin qualification, slot disposition and fresh release evidence (§39; ADJ-X7-2, -8).
  *Why:* a retry against an unknown post can create a duplicate effect and unsupported books.
- **KILL-PROG-MATDB.** *Fires when* GATE-MATDB-01 fails loader parity: withhold the pack and use eligible typed local
  cards or fixed analog fixtures (§§18, 37). If only upstream rights or acceptance fail, KILL-QUAL-UPSTREAM keeps the
  independently qualified local pack and withholds upstream distribution (ADJ-X1-1, the resurrected H-B1-C
  subcase). *Why:* locally typed evidence can be admissible independently of an external pack or export.
- **KILL-PROG-WALL.** *Fires when* any pricing or market feature would reach Shadow before competition-law counsel
  review (OPEN-PROG-1), or when any wall breach test fails. *Fallback:* pricing stays Sim-only with bounds and
  abstention (H-B4-D2), and the breached projection is removed (ADJ-P-8). *Why:* publication and tenant exposure can
  make firm-specific information accessible beyond its permitted scope.
- **KILL-PROG-INVERSION.** *Fires when*, at M3, no fast physical lever (reconciliation, campaign slate, dispatch,
  load-out) has a registered shadow or replay design reaching its information target. *Fallback:* capital, pricing
  and M&A modules stay DecisionCard context only. Program effort moves to the fast levers. *Why:* the levers worth
  the most are the hardest to measure (§2); without a measurable fast lever the program would be optimising what it
  cannot check.

- **KILL-PROG-FIELD-CAL.** *Fires when* the GATE-FIELD-01 M2 synthetic-tenant pair fails: the richer twin is not
  narrower and correct on the held period, or it claims support for an unmeasured mechanism. It also fires on any
  fitted derivative found outside its tenant compartment (BET-9, FP-1). *Fallback:* the tenant twin stays on public
  priors, and tenant evidence enters only as scoped own-site receipts (§24). A leak additionally triggers the
  §38.7 incident path and the disposal of every derivative of the affected grant. This is the program consequence;
  the gate's own fallback is KILL-FIELD-1 (§24.8), which withholds calibration promotion and keeps public and fixture
  analogs, and both are named on the §45.3 rows. *Why:* a private twin that leaks or overfits is worse than none.
- **KILL-PROG-STUDY.** *Fires when* GATE-STUDY-01 at M2 cannot recover the planted simulated effect or expose the
  planted confounding, or when no prospective operator study reaches its information target by M4 (BET-10, FP-2).
  *Fallback:* simulator contrasts and observational concordance only; every real-world effect claim stays
  `Pending`, and KILL-PROG-INVERSION's scope is unchanged. *Why:* a study platform that cannot pass its own planted
  controls would certify artefacts.
- **KILL-PROG-PORTFOLIO.** *Fires when*, on the admitted M4 GATE-CAP-03 panel, joint search never changes the chosen
  action beyond the materiality margin. It also fires when the search cannot return a feasible incumbent and its
  bound inside the decision deadline (BET-11, FP-5). *Fallback:* independent DecisionCards carrying registered
  pairwise interaction flags. Joint search stays a research lane. *Why:* complexity must earn decisions.

KILL-PROG-INVERSION is narrowed by ADJ-E1-31. It keeps general pricing, reserve and capital *skill* claims as
DecisionCard context. A narrow estimand admitted through `EstimandAdmission` (§24.8) is governed by its own
design and gate, not by this kill.

### 42.3 Cascades

| If this fires | It also narrows |
|---|---|
| KILL-PROG-SHADOW | BET-7; GOAL-7 becomes Replay-only; Part III "worth $/st" figures stay ranges |
| KILL-PROG-FA | GOAL-8 to workpapers; the company tier (§27) reports `NotBookedInFA` |
| KILL-PLANT-PROMOTE | the affected archetype stays on T0 slates + H-B2-D feasible sets; an independently qualified FA-3 water closure keeps its own disposition |
| KILL-GYM-7 | GOAL-2 to a workbench; no policy promotion claims |
| KILL-PROG-WALL | §21 pricing to bounds; FA-5 rivals stay frozen synthetic policies |
| KILL-PROG-FIELD-CAL | BET-9; GOAL-9's twin half; FP-1 stays `Pending`; FP-8 cards show public-prior support only |
| KILL-PROG-STUDY | BET-10; GOAL-9's study half; FP-2 stays `Pending`; GATE-DISP-02 and own-price claims stay design-only |
| KILL-PROG-PORTFOLIO | BET-11; GOAL-10's capital half; FP-5 to independent cards; FP-7 keeps its own lifecycle gate |

### 42.4 Consolidated register

<!-- GEN:KILLS -->

## 43. Pre-mortem and risk register

### 43.1 Pre-mortem: it is M4 and the program failed — why?

| PM | Failure story | Early signal | Mitigation | Gate or kill |
|---|---|---|---|---|
| PM-1 | The gym became the product and scored levers nobody can check in reality | promotion talk about pricing or M&A before any shadow claim | layered north stars; real claims only on fast physical levers | KILL-PROG-INVERSION |
| PM-2 | No operator ever shared data | M2 passes without a tenant conversation | read-only export spec early; tenant-free Replay value | KILL-PROG-SHADOW |
| PM-3 | The public twin was read as evidence of market power | twin output quoted as shares or markets | the wall, the sixth flag, counsel review, no current-market-power statements (App. J.4) | KILL-PROG-WALL |
| PM-4 | Pins drifted and conformance tested a different program | `UNPINNED` bundles appear in gate evidence | pin builds; digests in every bundle | GATE-VERIFY-03 |
| PM-5 | Scope sprawled into many crates before anything worked | crate count or verbs above the allowlist | milestone-locked allowlists | GATE-SCOPE-01 |
| PM-6 | Gates passed on underpowered designs | gates published without operating characteristics | OC on every threshold; `Pending` status | GATE-VERIFY-02 |
| PM-7 | The data lane rotted or changed licence | dead URLs (two FHWA pages already return errors, ADJ-X5-6) | content-addressed mirror, endpoint sentinel, licence tiers | GATE-LIC-01 |
| PM-8 | Agents learned to game the gym | rising scores with flat sealed confirmation | OS-isolated sealer; PX battery; held confirmation | GATE-SEAL-01, GATE-GYM-03 |
| PM-9 | Domain units were silently wrong | ASP mixed across bases; short and metric tons mixed (Amrize basis is still OPEN, App. J) | typed units and bases; KA battery; App. J grain rule | GATE-CORE-01 |
| PM-10 | Regulation was misread | a statute digest without a primary-source anchor (e.g. MN §298.75 trigger) | `SeveranceTrigger`; [U] until source-checked | §23, §25 gates |
| PM-11 | The build stalled for lack of agent capacity or compute | weekly quotas low; shared host saturated | paced dispatch; budgets per host; small M0 | §45 milestone slack |
| PM-12 | Owner decisions never came | OPEN items past their deadline milestone | fail-closed defaults for each OPEN | §44 |
| PM-13 | The system was safe because it refused everything | invalid-action rate near zero with useful completion near zero | useful completion scored beside error rates; positive episodes for each refusal path | GATE-GYM-07 |
| PM-14 | The private twin was never fed, or it leaked | no `TwinCalibration` admission by M3; a fitted parameter found in a public artifact | data-access program from M0; compartment predicates; restricted-derivative lineage | KILL-PROG-FIELD-CAL |
| PM-15 | Nobody could reproduce the plan | an external reviewer cannot resolve a pin | `PlanEvidenceBundle` with archives; clean-host reproduction | GATE-VERIFY-04 |
| PM-16 | A storage fault silently broke replay | restore-to-witnessed-head drill skipped | `StorageDurabilityProfile`; barrier fault injection | GATE-LEDGER-03 |

### 43.2 Risk register

| RISK | Risk | L | I | Signal | Mitigation | Owner |
|---|---|---|---|---|---|---|
| RISK-01 | FA working tree and pin diverge further; recorded protocol traps change | M | M | KAT-AGG-16 drift on rebuild | pin builds; upstream asks; in-gym fold | lead |
| RISK-02 | asupersync 0.7.0 behaviour differs from its documentation under the wedge load | M | H | runtime witness failure | live witness at M0; §35 postures | lead |
| RISK-03 | Public endpoints change format or vanish | H | M | sentinel digest change | mirrors, quarantine, last-good snapshot | data lane |
| RISK-04 | A licence tier is misclassified and a restricted source enters a published artefact | L | H | licence lint failure | tiered licences; App. F register | data lane |
| RISK-05 | Competition-law review is delayed | M | M | OPEN-PROG-1 past M2 | pricing stays Sim-only | owner |
| RISK-06 | Statistical gates stay `Pending` for years at public-data volume | H | M | information trajectory below target | monitor lanes only; no promised skill (ADJ-P-6) | lead |
| RISK-07 | The shared host is too small for multi-site T2 stress | M | M | > 160 min paired campaigns | T2 single-site only; microbenchmark gate (ADJ-X5-5) | lead |
| RISK-08 | Agent model drift changes gym baselines between registrations | M | M | baseline re-run differs | frozen policies; pinned model ids in bundles; an online model's observed fingerprint is recorded in its `InferencePolicyArtifact`, and a changed fingerprint is a new policy version in the same `ClaimFamilyId` that spends from the family budget and carries the rider (§32, ADJ-E1-44) | lead |
| RISK-09 | Confidential tenant data leaks into sealed worlds or public outputs | L | H | provenance lint failure | confidentiality predicate sets; no tenant data in public or cross-tenant generators; tenant-local `TwinCalibration` only in its compartment (ADJ-E1-22) | data lane |
| RISK-10 | Owner identity or name conflicts appear on crates.io after M0 | L | L | name taken | OPEN-NAME-1 default | owner |
| RISK-11 | A deal clean room leaks into ordinary operations or the public twin | L | H | clean-room predicate found on an operational artifact | disabled until OPEN-CAP-4; separate identity, process and storage; reviewed outputs only (ADJ-E1-24) | owner + counsel |
| RISK-12 | A hosted model endpoint changes behaviour under an unchanged name | H | M | service fingerprint change | `InferencePolicyArtifact` fingerprint; a new policy version in the same claim family (ADJ-E1-44) | lead |
| RISK-13 | Unpinned pins become unreachable for good | M | M | GATE-VERIFY-04 cannot resolve a pin | bundle archives; OPEN-PROG-3 | owner |

### 43.3 Consolidated register

<!-- GEN:RISKS -->

## 44. OPEN register

### 44.1 Rules

Every OPEN names an owner, a deadline milestone and a fail-closed default that applies on that milestone if no
decision has arrived. An OPEN past its deadline is not a blocker for the rest of the plan; the default is the
decision. Owner-level items are listed first because only the owner can close them.
*Why:* an unanswered question can hold the affected scope while qualified work continues.

**DESIGN (named leads).** A named lead (decision, evidence, geo, dispatch or any other) is a role that the owner
assigns to a person or, by the owner's order of 2026-12-22, to an agent as Evidence Lead. An agent in that role never
reviews work it wrote, and its note says that an agent did the review. The plan and the beads record a lead by role,
never by name. A lead review is a dated note that names the role and cites the digest of the reviewed artifact, and a
bead that closes on a review (BD-056) cites that note. *Why:* a review that closes a bead needs a record that the
verifier can check.

### 44.2 Owner decisions

| OPEN | Question | Owner | Deadline | Fail-closed default | Why |
|---|---|---|---|---|---|
| OPEN-LIC-1 | Does the suite licence rider permit evaluating agents hosted by a Restricted Party? | owner (licensor) | M0 | no such evaluation (§38; KILL-PROG-LIC) | Use requires a disposition for the actor and workflow. |
| OPEN-NAME-1 | Ratify the `fquarry-` prefix and binary names | owner | M0 | keep `fquarry-` (spine §S1) | The prefix distinguishes aggregates commands from the FA bridge. |
| OPEN-PROG-1 | Competition-law counsel review of the wall, the twin's outputs and the sixth no-claim flag | owner + counsel | M2 | pricing and market features Sim-only; the flag stays and is always false (ADJ-P-10; OPEN-SURF-1) | Counsel must resolve the release scope and the flag. |
| OPEN-PROG-2 | Which operator, if any, grants read-only exports for the first shadow claim | owner | M3 | Replay-only physical claims (KILL-PROG-SHADOW) | A physical Shadow claim needs rights-cleared operator records. |
| OPEN-PROG-3 | Push the FrankenSim `1db0c11699` and FA `455fd0fd` pin commits to their remotes, or ship them only as bundle archives | owner | M0 | bundle archives in the `PlanEvidenceBundle`; nothing is pushed (ADR-VERIFY-07) | Pushing sibling repositories is the owner's act; archives make premises reproducible either way. |
| OPEN-CAP-4 | Counsel disposition of the transaction clean room (`DealCleanRoom`, §26) | owner + counsel | M4 | clean room disabled; M&A stays public screening plus own facts (NONGOAL-3) | Non-public target data need counsel-approved rules and separation. |

**DESIGN (owner decisions, 2026-11-29; `planning/STATE.md`).** The owner delegated these decisions to the planning
lead, who took them as follows; each keeps or confirms the fail-closed default above.
- **OPEN-NAME-1, decided:** keep `fquarry-` and the binary names. *Why:* a rename now costs every bead, registry and
  doc string and buys nothing; RISK-10 stays the trigger for a later rename.
- **OPEN-PROG-3, decided:** ship the FrankenSim and FA pins as `PlanEvidenceBundle` archives; push nothing. *Why:* it
  touches no sibling repository or remote, reproduces offline on a clean host (GATE-VERIFY-04), and a later push
  leaves archived receipts valid.
- **OPEN-LIC-1, decided:** no Restricted-Party-hosted evaluation. Gym and harness runs use permitted
  agents (owner-run local models or non-Restricted-Party hosts) and scripted baselines (KILL-PROG-LIC), and
  GATE-ROBOT-01's fresh-agent sessions run on a permitted agent. *Why:* no M0 or M1 gate needs a Restricted-Party
  model, so the default costs nothing now. The decision-maker is itself a Restricted-Party model, so any written
  permission stays the licensor's own act, and the default holds at every milestone until the licensor grants one.
- **OPEN-PROG-1, OPEN-PROG-2 and OPEN-CAP-4 stay open with their defaults.** Each needs counsel or an operator's
  grant, which the owner must obtain; pricing stays Sim-only, Shadow physical claims stay Replay-only, and the clean
  room stays disabled.

### 44.3 Consolidated register

<!-- GEN:OPEN -->

```PART-REGISTERS
ADR-VERIFY-01 | gate verdicts only from fquarry-verify rerun on a pinned bundle by a different principal | §40.3
ADR-VERIFY-02 | every pass/fail threshold published with its operating characteristic and script | §40.3
ADR-VERIFY-03 | conformance against sibling repositories only on pinned builds; otherwise UNPINNED | §40.3
ADR-VERIFY-04 | fixtures toward real gates are source-derived or sealed-generated; stand-ins never count | §40.3
ADR-VERIFY-05 | e2e scripts log one JSONL record per step; incomplete log fails the bundle | §40.3
INV-VERIFY-1 | only an independent verifier can issue a qualifying Pass | §40.6
INV-VERIFY-2 | steps compared to the independently registered roster; any gap is Fail | §40.6
INV-VERIFY-3 | every gate stage has a pinned roster or a registered statistical design | §40.6
INV-VERIFY-4 | sibling conformance verdicts only from pinned builds | §40.6
INV-VERIFY-5 | a verdict never raises a label above evidence support | §40.6
ADR-VERIFY-06 | every receipt names which of custody, recomputation, implementation, measurement independence it claims | §40.3
ADR-VERIFY-07 | PlanEvidenceBundle with archives of unreachable pins and EvidenceStatus per premise | §40.3
ADR-VERIFY-08 | verification runner is rch workers and dsr releases; no GitHub Actions workflows | §40.3
INV-VERIFY-6 | independence claims need matching evidence or the receipt is Ineligible | §40.6
INV-VERIFY-7 | receipts name runner, host, toolchain and clean-input manifest | §40.6
INV-VERIFY-8 | ObservedWorkingTree and NotReproducedHere premises never support a FACT | §40.6
GATE-VERIFY-01 | independent verification of every milestone gate against the registered roster | §41.2
GATE-VERIFY-02 | plan lint: every gate stage has a roster or design, every FACT an anchor | §41.2
GATE-VERIFY-03 | pinned conformance harness at M0 and conformance per reached consumer stage | §41.2
GATE-VERIFY-04 | clean-host reproduction from the PlanEvidenceBundle resolves every pin and reruns known answers | §41.2
KILL-PROG-SHADOW | no M3 tenant grant: KILL-FIELD-1 withholds tenant-dependent and unearned claims | §42.2
KILL-PROG-LIC | unresolved rider limits evaluation to permitted agents and scripted baselines | §42.2
KILL-PROG-FA | invoke KILL-FA-BRIDGE at the failure; signed outbox and NotBookedInFA workpapers | §42.2
KILL-PROG-MATDB | failed parity withholds the pack; upstream refusal keeps the qualified local pack | §42.2
KILL-PROG-WALL | pricing near Shadow before counsel or wall breach: Sim-only bounds, projection removed | §42.2
KILL-PROG-INVERSION | no fast physical lever reaches its information target by M3: general slow-lever skill claims stay card context | §42.2
KILL-PROG-FIELD-CAL | failed synthetic-tenant calibration pair or a leaked derivative: twin stays on public priors | §42.2
KILL-PROG-STUDY | failed planted-effect recovery or no prospective study by M4: effect claims stay Pending | §42.2
KILL-PROG-PORTFOLIO | joint search never changes the action or misses its deadline: independent cards with flags | §42.2
PM-1 | gym scored levers nobody can check in reality | §43.1
PM-2 | no operator shared data | §43.1
PM-3 | public twin read as market-power evidence | §43.1
PM-4 | pins drifted; conformance tested a different program | §43.1
PM-5 | scope sprawl before anything worked | §43.1
PM-6 | gates passed on underpowered designs | §43.1
PM-7 | data lane rotted or changed licence | §43.1
PM-8 | agents gamed the gym | §43.1
PM-9 | domain units silently wrong | §43.1
PM-10 | regulation misread | §43.1
PM-11 | build stalled for agent capacity or compute | §43.1
PM-12 | owner decisions never came | §43.1
PM-13 | safety bought by refusing everything | §43.1
PM-14 | private twin never fed, or it leaked | §43.1
PM-15 | nobody could reproduce the plan | §43.1
PM-16 | storage fault silently broke replay | §43.1
RISK-01 | FA working tree and pin diverge further | §43.2
RISK-02 | asupersync 0.7.0 behaviour differs under wedge load | §43.2
RISK-03 | public endpoints change or vanish | §43.2
RISK-04 | licence tier misclassified into a published artefact | §43.2
RISK-05 | competition-law review delayed | §43.2
RISK-06 | statistical gates stay Pending at public-data volume | §43.2
RISK-07 | shared host too small for multi-site T2 | §43.2
RISK-08 | agent model drift between registrations | §43.2
RISK-09 | confidential tenant data leaks into worlds or outputs | §43.2
RISK-10 | crate name conflict after M0 | §43.2
RISK-11 | deal clean room leaks into operations or the public twin | §43.2
RISK-12 | hosted model endpoint changes behaviour under an unchanged name | §43.2
RISK-13 | unpushed pins become unreachable | §43.2
OPEN-NAME-1 | ratify fquarry- prefix (owner, M0, default keep fquarry-) | §44.2
OPEN-PROG-1 | competition-law counsel review of wall, twin outputs, sixth flag (owner+counsel, M2, Sim-only) | §44.2
OPEN-PROG-2 | operator granting read-only exports for first shadow claim (owner, M3, Replay-only) | §44.2
OPEN-PROG-3 | push the unpushed FrankenSim and FA pins or ship bundle archives (owner, M0, archives) | §44.2
```
